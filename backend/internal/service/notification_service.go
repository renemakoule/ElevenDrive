package service

import (
	"context"
	"encoding/json"
	"fmt"
	"math"
	"strings"
	"time"

	"autoschool/backend/internal/models"
	"autoschool/backend/internal/realtime"
	"autoschool/backend/internal/repository"
	webpush "github.com/SherClockHolmes/webpush-go"
)

type NotificationService struct {
	repo            *repository.NotificationRepository
	schoolRepo      *repository.SchoolRepository
	vapidPublicKey  string
	vapidPrivateKey string
	vapidSubject    string
}

func NewNotificationService(repo *repository.NotificationRepository) *NotificationService {
	return &NotificationService{repo: repo}
}

// SetVAPIDConfig configure les clés VAPID pour l'envoi de Web Push en arrière-plan (app fermée).
func (s *NotificationService) SetVAPIDConfig(pub, priv, subject string) {
	s.vapidPublicKey = strings.TrimSpace(pub)
	s.vapidPrivateKey = strings.TrimSpace(priv)
	s.vapidSubject = strings.TrimSpace(subject)
	if s.vapidSubject == "" {
		s.vapidSubject = "mailto:admin@elevendrive.com"
	}
}

func (s *NotificationService) GetVAPIDPublicKey() string {
	return s.vapidPublicKey
}

func (s *NotificationService) SavePushSubscription(ctx context.Context, sub repository.PushSubscriptionItem) error {
	return s.repo.UpsertPushSubscription(ctx, sub)
}

// SetSchoolRepository injecte le dépôt des auto-écoles pour la surveillance des licences et abonnements
func (s *NotificationService) SetSchoolRepository(schoolRepo *repository.SchoolRepository) {
	s.schoolRepo = schoolRepo
}

// CheckSubscriptionAlert vérifie la période d'essai ou d'abonnement et émet une alerte automatique si expiration proche ou échue
func (s *NotificationService) CheckSubscriptionAlert(ctx context.Context, autoEcoleID string) {
	if s.schoolRepo == nil || strings.TrimSpace(autoEcoleID) == "" {
		return
	}

	school, err := s.schoolRepo.GetByID(ctx, autoEcoleID)
	if err != nil || school == nil || school.DateExpirationLicence == nil {
		return
	}

	hoursUntil := time.Until(*school.DateExpirationLicence).Hours()
	daysRemaining := int(math.Ceil(hoursUntil / 24.0))

	roleDirecteur := models.RoleDirecteur

	// 1. Période d'essai ou licence totalement expirée (jours <= 0)
	if daysRemaining <= 0 {
		hasRecent, _ := s.repo.HasRecentNotification(ctx, autoEcoleID, "abonnement", "critical", 24)
		if !hasRecent {
			titre := "⛔ Période d'essai expirée"
			msg := fmt.Sprintf("Votre période d'essai gratuit de 30 jours pour %s est arrivée à expiration. Votre guichet et vos agences sont temporairement restreints. Cliquez sur 'Bon Plan' pour choisir une formule et réactiver immédiatement votre établissement.", school.NomCommercial)
			_, _ = s.NotifyAndBroadcast(ctx, &models.CreateNotificationInput{
				AutoEcoleID: &autoEcoleID,
				RoleCible:   &roleDirecteur,
				Titre:       titre,
				Message:     msg,
				Type:        "critical",
				Module:      "abonnement",
				Metadata: map[string]interface{}{
					"days_remaining": 0,
					"status":         "EXPIRED",
					"school_id":      school.ID,
				},
			})
		}
		return
	}

	// 2. Alerte d'expiration imminente (J-5 à J-1)
	if daysRemaining <= 5 {
		hasRecent, _ := s.repo.HasRecentNotification(ctx, autoEcoleID, "abonnement", "warning", 24)
		if !hasRecent {
			titre := fmt.Sprintf("⚠️ Période d'essai : J-%d avant expiration", daysRemaining)
			if daysRemaining == 1 {
				titre = "⚠️ Dernier jour de votre période d'essai gratuit !"
			}
			msg := fmt.Sprintf("Votre période d'essai gratuit de 30 jours pour %s se termine dans %d jour(s). Pensez à renouveler votre licence via le bouton 'Bon Plan' pour continuer vos opérations guichet sans coupure.", school.NomCommercial, daysRemaining)
			_, _ = s.NotifyAndBroadcast(ctx, &models.CreateNotificationInput{
				AutoEcoleID: &autoEcoleID,
				RoleCible:   &roleDirecteur,
				Titre:       titre,
				Message:     msg,
				Type:        "warning",
				Module:      "abonnement",
				Metadata: map[string]interface{}{
					"days_remaining": daysRemaining,
					"status":         "EXPIRING_SOON",
					"school_id":      school.ID,
				},
			})
		}
	}
}

// NotifyAndBroadcast enregistre la notification en base PostgreSQL et la diffuse instantanément par WebSocket
func (s *NotificationService) NotifyAndBroadcast(ctx context.Context, input *models.CreateNotificationInput) (*models.SystemNotification, error) {
	input.Titre = strings.TrimSpace(input.Titre)
	input.Message = strings.TrimSpace(input.Message)
	if input.Type == "" {
		input.Type = "info"
	}
	if input.Module == "" {
		input.Module = "systeme"
	}

	// 1. Sauvegarde persistante dans PostgreSQL
	notif, err := s.repo.CreateNotification(ctx, input)
	if err != nil {
		return nil, err
	}

	// 2. Diffusion WebSocket temps réel ciblée
	roleCible := ""
	if input.RoleCible != nil {
		roleCible = strings.ToLower(strings.TrimSpace(*input.RoleCible))
	}

	if roleCible == "super_admin" {
		realtime.BroadcastToSuperAdmin("NOTIFICATION_NEW", notif)
	} else if input.UserID != nil && strings.TrimSpace(*input.UserID) != "" && input.AutoEcoleID != nil {
		realtime.BroadcastToUser(*input.AutoEcoleID, *input.UserID, "NOTIFICATION_NEW", notif)
	} else if input.AutoEcoleID != nil && strings.TrimSpace(*input.AutoEcoleID) != "" {
		if roleCible != "" && roleCible != "all" {
			realtime.BroadcastToRole(*input.AutoEcoleID, roleCible, "NOTIFICATION_NEW", notif)
		} else {
			realtime.Broadcast(*input.AutoEcoleID, "NOTIFICATION_NEW", notif)
		}
	} else {
		realtime.BroadcastGlobal("NOTIFICATION_NEW", notif)
	}

	// 3. Diffusion Web Push VAPID en arrière-plan (notifie avec sonnerie système même application fermée)
	if s.vapidPublicKey != "" && s.vapidPrivateKey != "" {
		go s.dispatchWebPush(input, notif)
	}

	return notif, nil
}

func (s *NotificationService) dispatchWebPush(input *models.CreateNotificationInput, notif *models.SystemNotification) {
	ctx, cancel := context.WithTimeout(context.Background(), 10*time.Second)
	defer cancel()

	schoolID := ""
	if input.AutoEcoleID != nil {
		schoolID = strings.TrimSpace(*input.AutoEcoleID)
	}
	agenceID := ""
	if input.AgenceID != nil {
		agenceID = strings.TrimSpace(*input.AgenceID)
	}
	userID := ""
	if input.UserID != nil {
		userID = strings.TrimSpace(*input.UserID)
	}
	roleCible := ""
	if input.RoleCible != nil {
		roleCible = strings.TrimSpace(*input.RoleCible)
	}

	subs, err := s.repo.GetPushSubscriptions(ctx, schoolID, agenceID, userID, roleCible)
	if err != nil || len(subs) == 0 {
		return
	}

	payloadBytes, _ := json.Marshal(map[string]interface{}{
		"title":  notif.Titre,
		"body":   notif.Message,
		"type":   notif.Type,
		"module": notif.Module,
		"id":     notif.ID,
	})

	for _, sub := range subs {
		resp, err := webpush.SendNotification(payloadBytes, &webpush.Subscription{
			Endpoint: sub.Endpoint,
			Keys: webpush.Keys{
				P256dh: sub.P256dh,
				Auth:   sub.Auth,
			},
		}, &webpush.Options{
			Subscriber:      s.vapidSubject,
			VAPIDPublicKey:  s.vapidPublicKey,
			VAPIDPrivateKey: s.vapidPrivateKey,
			TTL:             86400,
			Urgency:         webpush.UrgencyHigh,
		})
		if err == nil && resp != nil {
			_ = resp.Body.Close()
			if resp.StatusCode == 404 || resp.StatusCode == 410 {
				s.repo.DeletePushSubscriptionByEndpoint(ctx, sub.Endpoint)
			}
		}
	}
}

// LogAudit enregistre une action d'audit en base de données
func (s *NotificationService) LogAudit(ctx context.Context, log *models.SystemAuditLog) error {
	return s.repo.LogAudit(ctx, log)
}

// ResolveUserByDossierID retrouve l'utilisateur et l'agence d'un dossier candidat.
func (s *NotificationService) ResolveUserByDossierID(ctx context.Context, autoEcoleID, dossierID string) (string, string) {
	return s.repo.ResolveUserByDossierID(ctx, autoEcoleID, dossierID)
}

// GetUserNotifications renvoie la liste et le compteur des notifications non lues
func (s *NotificationService) GetUserNotifications(
	ctx context.Context,
	autoEcoleID string,
	agenceID string,
	userID string,
	role string,
	limit int,
	unreadOnly bool,
) ([]models.SystemNotification, int, error) {
	// Vérification proactive et silencieuse de l'expiration d'abonnement et des échéances de paiement
	if autoEcoleID != "" && models.NormalizeRole(role) != models.RoleSuperAdmin {
		s.CheckSubscriptionAlert(ctx, autoEcoleID)
		s.CheckPaymentDueReminders(ctx, autoEcoleID)
	}

	return s.repo.GetNotificationsForUser(ctx, autoEcoleID, agenceID, userID, role, limit, unreadOnly)
}

// CheckPaymentDueReminders vérifie les échéances de paiement (avant J-3..J-1, le jour J, et après échéance) et notifie l'élève.
func (s *NotificationService) CheckPaymentDueReminders(ctx context.Context, autoEcoleID string) {
	items, err := s.repo.GetDossiersEcheancePaiement(ctx, autoEcoleID)
	if err != nil || len(items) == 0 {
		return
	}
	roleEleve := models.RoleEleve
	for _, it := range items {
		schoolID := it.AutoEcoleID
		var notifType, titre, msg, stage string
		if it.DaysRemaining > 0 {
			stage = "BEFORE_DUE"
			notifType = "warning"
			titre = fmt.Sprintf("Rappel d'échéance de paiement (J-%d)", it.DaysRemaining)
			msg = fmt.Sprintf("Dossier %s (%s) : votre échéance de paiement arrive dans %d jour(s) (%s). Solde restant : %.0f FCFA.", it.NumeroDossier, it.CandidatNom, it.DaysRemaining, it.DateEcheance, it.SoldeRestant)
		} else if it.DaysRemaining == 0 {
			stage = "ON_DUE_DATE"
			notifType = "warning"
			titre = "Échéance de paiement aujourd'hui"
			msg = fmt.Sprintf("Dossier %s (%s) : l'échéance de votre paiement est fixée à aujourd'hui (%s). Solde restant : %.0f FCFA.", it.NumeroDossier, it.CandidatNom, it.DateEcheance, it.SoldeRestant)
		} else {
			stage = "OVERDUE"
			notifType = "critical"
			titre = "Échéance de paiement dépassée"
			msg = fmt.Sprintf("Dossier %s (%s) : votre paiement est en retard de %d jour(s) (échéance : %s). Solde restant : %.0f FCFA. Veuillez régulariser au guichet.", it.NumeroDossier, it.CandidatNom, -it.DaysRemaining, it.DateEcheance, it.SoldeRestant)
		}

		hasRecent, _ := s.repo.HasRecentNotification(ctx, schoolID, "echeance_"+it.DossierID+"_"+stage, notifType, 24)
		if hasRecent {
			continue
		}
		var agPtr, userPtr, rolePtr *string
		if it.AgenceID != "" {
			ag := it.AgenceID
			agPtr = &ag
		}
		if it.UserID != "" {
			u := it.UserID
			userPtr = &u
		} else {
			rEleve := roleEleve
			rolePtr = &rEleve
		}
		_, _ = s.NotifyAndBroadcast(ctx, &models.CreateNotificationInput{
			AutoEcoleID: &schoolID,
			AgenceID:    agPtr,
			UserID:      userPtr,
			RoleCible:   rolePtr,
			Titre:       titre,
			Message:     msg,
			Type:        notifType,
			Module:      "echeance_" + it.DossierID + "_" + stage,
			Metadata: map[string]interface{}{
				"dossier_id":     it.DossierID,
				"numero_dossier": it.NumeroDossier,
				"solde_restant":  it.SoldeRestant,
				"date_echeance":  it.DateEcheance,
				"days_remaining": it.DaysRemaining,
				"stage":          stage,
			},
		})
	}
}

// MarkAsRead passe une notification à l'état lu
func (s *NotificationService) MarkAsRead(ctx context.Context, id, autoEcoleID, role string) error {
	return s.repo.MarkAsRead(ctx, id, autoEcoleID, role)
}

// MarkAllAsRead passe toutes les notifications de l'utilisateur à l'état lu
func (s *NotificationService) MarkAllAsRead(ctx context.Context, autoEcoleID, userID, role string) error {
	return s.repo.MarkAllAsRead(ctx, autoEcoleID, userID, role)
}

// GetAuditLogs récupère les logs d'audit filtrés
func (s *NotificationService) GetAuditLogs(ctx context.Context, autoEcoleID string, limit int) ([]models.SystemAuditLog, error) {
	return s.repo.GetAuditLogs(ctx, autoEcoleID, limit)
}
