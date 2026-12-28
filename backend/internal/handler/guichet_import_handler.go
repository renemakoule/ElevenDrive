package handler

import (
	"encoding/json"
	"net/http"
	"strings"

	"autoschool/backend/internal/models"
	"autoschool/backend/internal/realtime"
)

// POST /api/candidats/import
func (h *GuichetHandler) ImporterCandidatsBatch(w http.ResponseWriter, r *http.Request) {
	if r.Method != http.MethodPost {
		Error(w, http.StatusMethodNotAllowed, "Méthode non autorisée")
		return
	}

	claims, agenceID, ok := requireClaimsWithAgence(w, r)
	if !ok {
		return
	}

	var input models.ImporterCandidatsBatchInput
	if err := json.NewDecoder(r.Body).Decode(&input); err != nil {
		Error(w, http.StatusBadRequest, "Corps de requête JSON invalide")
		return
	}

	targetAgenceID := agenceID
	roleNorm := models.NormalizeRole(claims.Role)
	if (roleNorm == models.RoleDirecteur || roleNorm == models.RoleSecretaire) && strings.TrimSpace(input.AgenceID) != "" {
		targetAgenceID = strings.TrimSpace(input.AgenceID)
	}

	result, err := h.guichetService.ImporterCandidatsBatch(
		r.Context(), claims.AutoEcoleID, targetAgenceID, claims.UserID, &input,
	)
	if err != nil {
		Error(w, http.StatusBadRequest, err.Error())
		return
	}

	if result.TotalCrees > 0 {
		realtime.Broadcast(claims.AutoEcoleID, "CANDIDAT_DOSSIER_UPDATED", map[string]interface{}{
			"action":      "BATCH_IMPORTED",
			"total_crees": result.TotalCrees,
		})
	}

	Success(w, http.StatusCreated, result)
}
