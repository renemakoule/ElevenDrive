package database

import (
	"context"
	"database/sql"
	"fmt"
	"time"

	"github.com/google/uuid"
	_ "github.com/lib/pq"
)

// DB enveloppe la connexion PostgreSQL.
type DB struct {
	*sql.DB
}

// Connect établit et configure le pool de connexions vers PostgreSQL (Neon ou local).
func Connect(databaseURL string) (*DB, error) {
	db, err := sql.Open("postgres", databaseURL)
	if err != nil {
		return nil, fmt.Errorf("erreur lors de l'initialisation du driver postgres: %w", err)
	}

	// Configuration du pool de connexions
	db.SetMaxOpenConns(25)
	db.SetMaxIdleConns(10)
	db.SetConnMaxLifetime(5 * time.Minute)
	db.SetConnMaxIdleTime(2 * time.Minute)

	// Vérification de la disponibilité de la base avec un timeout
	ctx, cancel := context.WithTimeout(context.Background(), 10*time.Second)
	defer cancel()

	if err := db.PingContext(ctx); err != nil {
		return nil, fmt.Errorf("impossible d'établir la connexion avec la base de données: %w", err)
	}

	wrapped := &DB{db}
	wrapped.EnsureRuntimeMigrations(ctx)
	return wrapped, nil
}

// EnsureRuntimeMigrations garantit la présence des colonnes/tables récentes sans casser le schéma existant.
func (db *DB) EnsureRuntimeMigrations(ctx context.Context) {
	_, _ = db.ExecContext(ctx, `ALTER TABLE dossiers_inscription ADD COLUMN IF NOT EXISTS date_echeance_paiement DATE`)
	_, _ = db.ExecContext(ctx, `ALTER TABLE notifications_systeme ADD COLUMN IF NOT EXISTS agence_id UUID`)
	_, _ = db.ExecContext(ctx, `
		CREATE TABLE IF NOT EXISTS push_subscriptions (
			id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
			auto_ecole_id UUID,
			agence_id UUID,
			user_id UUID,
			role VARCHAR(40) NOT NULL,
			endpoint TEXT NOT NULL UNIQUE,
			p256dh TEXT NOT NULL,
			auth TEXT NOT NULL,
			created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
			updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
		)
	`)
	_, _ = db.ExecContext(ctx, `ALTER TABLE push_subscriptions ALTER COLUMN auto_ecole_id DROP NOT NULL`)
	_, _ = db.ExecContext(ctx, `ALTER TABLE push_subscriptions ALTER COLUMN user_id DROP NOT NULL`)
	_, _ = db.ExecContext(ctx, `ALTER TABLE push_subscriptions ADD COLUMN IF NOT EXISTS agence_id UUID`)
	_, _ = db.ExecContext(ctx, `CREATE INDEX IF NOT EXISTS idx_push_subs_school ON push_subscriptions(auto_ecole_id)`)
	_, _ = db.ExecContext(ctx, `ALTER TABLE auto_ecoles ALTER COLUMN logo_url TYPE TEXT`)
	_, _ = db.ExecContext(ctx, `ALTER TABLE utilisateurs ADD COLUMN IF NOT EXISTS photo_url TEXT`)
	_, _ = db.ExecContext(ctx, `ALTER TABLE reseau_support_tickets ADD COLUMN IF NOT EXISTS reponse_admin TEXT`)
	_, _ = db.ExecContext(ctx, `ALTER TABLE reseau_support_tickets ADD COLUMN IF NOT EXISTS repondu_par VARCHAR(255)`)
	_, _ = db.ExecContext(ctx, `ALTER TABLE reseau_support_tickets ADD COLUMN IF NOT EXISTS date_reponse TIMESTAMPTZ`)
}

// WithTenantTx exécute une fonction transactionnelle en injectant l'isolation Row-Level Security (RLS)
func (db *DB) WithTenantTx(ctx context.Context, autoEcoleID string, fn func(tx *sql.Tx) error) error {
	tx, err := db.BeginTx(ctx, nil)
	if err != nil {
		return fmt.Errorf("erreur démarrage transaction: %w", err)
	}
	defer tx.Rollback()

	if autoEcoleID != "" {
		if _, err := uuid.Parse(autoEcoleID); err != nil {
			return fmt.Errorf("identifiant auto_ecole_id invalide pour RLS: %w", err)
		}
		// Injection paramétrée sécurisée (anti-injection SQL) pour les politiques RLS PostgreSQL
		if _, err := tx.ExecContext(ctx, "SELECT set_config('app.current_auto_ecole_id', $1, true)", autoEcoleID); err != nil {
			return fmt.Errorf("erreur configuration RLS: %w", err)
		}
	}

	if err := fn(tx); err != nil {
		return err
	}

	return tx.Commit()
}
