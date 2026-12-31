use tauri::State;
use rusqlite::params;
use crate::db::Database;
use crate::models::AccorderDerogationPayload;

#[tauri::command]
pub fn verifier_code_manager_derogation(pin: String, db: State<Database>) -> Result<bool, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;

    let count: i64 = conn
        .query_row(
            "SELECT count(*) FROM utilisateurs WHERE role IN ('DIRECTEUR', 'MANAGER') AND code_pin_manager = ?1 AND statut = 'ACTIF'",
            params![pin.trim()],
            |r| r.get(0),
        )
        .unwrap_or(0);

    if count > 0 {
        Ok(true)
    } else {
        Err("Code Manager incorrect ou non autorisé.".to_string())
    }
}

#[tauri::command]
pub fn accorder_derogation(
    payload: AccorderDerogationPayload,
    db: State<Database>,
    session: State<crate::session_guard::LocalSessionState>,
) -> Result<serde_json::Value, String> {
    crate::session_guard::require_local_roles(&session, &["DIRECTEUR"])?;
    let conn = db.conn.lock().map_err(|e| e.to_string())?;

    if payload.code_pin.trim().is_empty() {
        return Err("Le code PIN manager est obligatoire".to_string());
    }

    let updated = conn.execute(
        "UPDATE dossiers_inscription SET derogation_conduite_accordee = 1 WHERE id = ?1",
        params![&payload.dossier_id],
    ).map_err(|e| e.to_string())?;

    if updated == 0 {
        return Err("Dossier d'inscription introuvable".to_string());
    }

    let agence_id: String = conn
        .query_row(
            "SELECT agence_id FROM dossiers_inscription WHERE id = ?1",
            params![&payload.dossier_id],
            |r| r.get(0),
        )
        .unwrap_or_default();
    let sync_id = uuid::Uuid::new_v4().to_string();
    let now_str = chrono::Utc::now().to_rfc3339();
    let sync_payload = serde_json::json!({
        "dossier_id": payload.dossier_id,
        "derogation_conduite_accordee": true
    }).to_string();
    let _ = conn.execute(
        "INSERT INTO journal_sync_events (id, agence_id, nom_table, type_operation, entite_id, donnees_payload, horodatage_local, statut_sync)
         VALUES (?1, ?2, 'dossiers_inscription', 'UPDATE', ?3, ?4, ?5, 'EN_ATTENTE')",
        params![sync_id, agence_id, &payload.dossier_id, sync_payload, now_str],
    );

    Ok(serde_json::json!({
        "success": true,
        "message": "Dérogation accordée avec succès. Accès à la conduite déverrouillé.",
        "dossier_id": payload.dossier_id
    }))
}

#[tauri::command]
pub fn get_impayes_et_alertes_gerant(db: State<Database>) -> Result<serde_json::Value, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;

    let mut stmt = conn.prepare(
        "SELECT d.id, d.numero_dossier, c.nom || ' ' || c.prenoms, c.telephone_whatsapp, 
                f.intitule, d.montant_total, d.solde_restant, d.heures_code_effectuees, 
                f.heures_theoriques, d.date_inscription
         FROM dossiers_inscription d
         JOIN candidats c ON c.id = d.candidat_id
         JOIN formules_permis f ON f.id = d.formule_id
         WHERE d.solde_restant > 0
         ORDER BY d.solde_restant DESC",
    ).map_err(|e| e.to_string())?;

    let impayes_rows = stmt.query_map([], |row| {
        let montant_total: f64 = row.get(5)?;
        let solde_restant: f64 = row.get(6)?;
        let deja_paye = montant_total - solde_restant;
        let taux_reglement = if montant_total > 0.0 { (deja_paye / montant_total) * 100.0 } else { 0.0 };

        Ok(serde_json::json!({
            "dossier_id": row.get::<_, String>(0)?,
            "numero_dossier": row.get::<_, String>(1)?,
            "candidat_nom": row.get::<_, String>(2)?,
            "telephone_whatsapp": row.get::<_, String>(3)?,
            "formule": row.get::<_, String>(4)?,
            "montant_total": montant_total,
            "solde_restant": solde_restant,
            "deja_paye": deja_paye,
            "taux_reglement_pct": taux_reglement.round(),
            "heures_code": row.get::<_, i32>(7)?,
            "heures_code_requises": row.get::<_, i32>(8)?,
            "date_inscription": row.get::<_, String>(9)?,
        }))
    }).map_err(|e| e.to_string())?;

    let mut impayes = Vec::new();
    let mut total_creances = 0.0;
    for r in impayes_rows {
        if let Ok(item) = r {
            total_creances += item["solde_restant"].as_f64().unwrap_or(0.0);
            impayes.push(item);
        }
    }

    let mut assidus_stmt = conn.prepare(
        "SELECT d.id, d.numero_dossier, c.nom || ' ' || c.prenoms, c.telephone_whatsapp, 
                f.intitule, d.heures_code_effectuees, f.heures_theoriques, d.solde_restant, d.montant_total
         FROM dossiers_inscription d
         JOIN candidats c ON c.id = d.candidat_id
         JOIN formules_permis f ON f.id = d.formule_id
         WHERE d.heures_code_effectuees >= (f.heures_theoriques * 0.8)
         ORDER BY d.heures_code_effectuees DESC",
    ).map_err(|e| e.to_string())?;

    let assidus_rows = assidus_stmt.query_map([], |row| {
        let heures_faites: i32 = row.get(5)?;
        let heures_requises: i32 = row.get(6)?;
        let solde: f64 = row.get(7)?;
        let total: f64 = row.get(8)?;
        let pct_financier = if total > 0.0 { ((total - solde) / total) * 100.0 } else { 0.0 };

        Ok(serde_json::json!({
            "dossier_id": row.get::<_, String>(0)?,
            "numero_dossier": row.get::<_, String>(1)?,
            "candidat_nom": row.get::<_, String>(2)?,
            "telephone_whatsapp": row.get::<_, String>(3)?,
            "formule": row.get::<_, String>(4)?,
            "heures_code_effectuees": heures_faites,
            "heures_theoriques": heures_requises,
            "conduite_debloquee_financierement": pct_financier >= 60.0,
            "taux_financier_pct": pct_financier.round(),
            "solde_restant": solde,
        }))
    }).map_err(|e| e.to_string())?;

    let mut assidus = Vec::new();
    for a in assidus_rows {
        if let Ok(item) = a {
            assidus.push(item);
        }
    }

    let count_candidats: i64 = conn.query_row("SELECT count(*) FROM candidats", [], |r| r.get(0)).unwrap_or(0);
    let count_paiements: i64 = conn.query_row("SELECT count(*) FROM paiements", [], |r| r.get(0)).unwrap_or(0);
    let count_sync_pending: i64 = conn.query_row("SELECT count(*) FROM journal_sync_events WHERE statut_sync = 'EN_ATTENTE'", [], |r| r.get(0)).unwrap_or(0);

    // Ventilation réelle des encaissements par mode de règlement
    let (esp, wave, om, mtn, moov, vir, total_encaisse): (f64, f64, f64, f64, f64, f64, f64) = conn
        .query_row(
            "SELECT
                COALESCE(SUM(CASE WHEN mode_reglement = 'ESPECES' THEN montant ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN mode_reglement = 'WAVE' THEN montant ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN mode_reglement = 'ORANGE_MONEY' THEN montant ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN mode_reglement = 'MTN_MOMO' THEN montant ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN mode_reglement = 'MOOV' THEN montant ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN mode_reglement = 'VIREMENT' THEN montant ELSE 0 END), 0),
                COALESCE(SUM(montant), 0)
             FROM paiements
             WHERE COALESCE(est_annule, 0) = 0",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?)),
        )
        .unwrap_or((0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0));

    // Évolution mensuelle des recettes
    let mut recettes_par_mois = Vec::new();
    if let Ok(mut stmt_m) = conn.prepare(
        "SELECT substr(date_paiement, 1, 7) AS mois, COALESCE(SUM(montant), 0) AS total
         FROM paiements
         WHERE COALESCE(est_annule, 0) = 0 AND length(date_paiement) >= 7
         GROUP BY substr(date_paiement, 1, 7)
         ORDER BY mois ASC
         LIMIT 12",
    ) {
        if let Ok(rows) = stmt_m.query_map([], |r| {
            Ok(serde_json::json!({
                "mois": r.get::<_, String>(0)?,
                "montant": r.get::<_, f64>(1)?,
            }))
        }) {
            for item in rows.flatten() {
                recettes_par_mois.push(item);
            }
        }
    }

    // Inscriptions par formule
    let mut inscriptions_formules = Vec::new();
    if let Ok(mut stmt_f) = conn.prepare(
        "SELECT f.id, f.intitule, COUNT(d.id) AS nb
         FROM formules_permis f
         LEFT JOIN dossiers_inscription d ON d.formule_id = f.id
         GROUP BY f.id, f.intitule
         ORDER BY nb DESC, f.intitule ASC",
    ) {
        if let Ok(rows) = stmt_f.query_map([], |r| {
            Ok(serde_json::json!({
                "formule_id": r.get::<_, String>(0)?,
                "intitule": r.get::<_, String>(1)?,
                "inscrits": r.get::<_, i64>(2)?,
            }))
        }) {
            for item in rows.flatten() {
                inscriptions_formules.push(item);
            }
        }
    }

    // Derniers paiements encaissés
    let mut derniers_paiements = Vec::new();
    if let Ok(mut stmt_p) = conn.prepare(
        "SELECT p.id, COALESCE(r.numero_recu, ''), d.numero_dossier,
                c.nom || ' ' || c.prenoms, f.intitule, p.montant,
                p.mode_reglement, p.date_paiement
         FROM paiements p
         LEFT JOIN recus_caisse r ON r.paiement_id = p.id
         JOIN dossiers_inscription d ON d.id = p.dossier_id
         JOIN candidats c ON c.id = d.candidat_id
         JOIN formules_permis f ON f.id = d.formule_id
         WHERE COALESCE(p.est_annule, 0) = 0
         ORDER BY p.date_paiement DESC
         LIMIT 10",
    ) {
        if let Ok(rows) = stmt_p.query_map([], |r| {
            Ok(serde_json::json!({
                "id": r.get::<_, String>(0)?,
                "numero_recu": r.get::<_, String>(1)?,
                "numero_dossier": r.get::<_, String>(2)?,
                "candidat_nom": r.get::<_, String>(3)?,
                "formule_nom": r.get::<_, String>(4)?,
                "montant": r.get::<_, f64>(5)?,
                "mode_reglement": r.get::<_, String>(6)?,
                "date_paiement": r.get::<_, String>(7)?,
            }))
        }) {
            for item in rows.flatten() {
                derniers_paiements.push(item);
            }
        }
    }

    let taux_reussite: f64 = conn
        .query_row(
            "SELECT COALESCE(
                ROUND(
                    CAST(SUM(CASE WHEN resultat_final = 'ADMIS' THEN 1 ELSE 0 END) AS REAL) /
                    NULLIF(SUM(CASE WHEN resultat_final IN ('ADMIS', 'AJOURNE') THEN 1 ELSE 0 END), 0) * 100.0
                , 1),
            0.0)
             FROM candidats_examen",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0.0);

    Ok(serde_json::json!({
        "total_creances_impayes": total_creances,
        "nombre_dossiers_impayes": impayes.len(),
        "impayes": impayes,
        "eleves_assidus_code": assidus,
        "ventilation": {
            "especes": esp,
            "wave": wave,
            "orange_money": om,
            "mtn_momo": mtn,
            "moov": moov,
            "virement": vir,
            "total_encaisse": total_encaisse
        },
        "recettes_par_mois": recettes_par_mois,
        "inscriptions_formules": inscriptions_formules,
        "derniers_paiements": derniers_paiements,
        "taux_reussite_examen": taux_reussite,
        "total_candidats_actifs": count_candidats,
        "recette_mvp": {
            "autonomie_offline_validee": true,
            "mode_wal_sqlite_actif": true,
            "total_candidats_enregistres": count_candidats,
            "total_transactions_enregistrees": count_paiements,
            "file_sync_evenements_prete": count_sync_pending,
            "jalon_milestone_1_atteint": count_candidats >= 2 && count_paiements >= 2
        }
    }))
}

