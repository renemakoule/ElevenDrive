use rusqlite::{params, Transaction};
use serde_json::Value;
use std::collections::HashSet;

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(|x| x.as_str()).unwrap_or("")
}

fn opt<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(|x| x.as_str()).filter(|x| !x.is_empty())
}

fn f64_v(v: &Value, key: &str) -> f64 {
    v.get(key).and_then(|x| x.as_f64()).unwrap_or(0.0)
}

fn opt_f64(v: &Value, key: &str) -> Option<f64> {
    v.get(key).and_then(|x| x.as_f64())
}

pub struct ExtraPullCounts {
    pub utilisateurs: i64,
    pub sessions_caisse: i64,
    pub seances_code: i64,
    pub seances_conduite: i64,
    pub sessions_examen: i64,
    pub candidats_examen: i64,
    pub ignores: i64,
}

pub fn appliquer_tables_secondaires(
    tx: &Transaction,
    snapshot: &Value,
    pending_ids: &HashSet<String>,
) -> ExtraPullCounts {
    let mut counts = ExtraPullCounts {
        utilisateurs: 0,
        sessions_caisse: 0,
        seances_code: 0,
        seances_conduite: 0,
        sessions_examen: 0,
        candidats_examen: 0,
        ignores: 0,
    };

    if let Some(users) = snapshot.get("utilisateurs").and_then(|v| v.as_array()) {
        for u in users {
            let id = s(u, "id");
            if id.is_empty() {
                continue;
            }
            if pending_ids.contains(id) {
                counts.ignores += 1;
                continue;
            }
            let res = tx.execute(
                "INSERT INTO utilisateurs (id, auto_ecole_id, agence_id, nom, prenoms, telephone, role, code_pin_manager, statut)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
                 ON CONFLICT(id) DO UPDATE SET
                   nom = excluded.nom,
                   prenoms = excluded.prenoms,
                   telephone = excluded.telephone,
                   role = excluded.role,
                   code_pin_manager = excluded.code_pin_manager,
                   statut = excluded.statut",
                params![
                    id,
                    s(u, "auto_ecole_id"),
                    s(u, "agence_id"),
                    s(u, "nom"),
                    s(u, "prenoms"),
                    s(u, "telephone"),
                    s(u, "role"),
                    opt(u, "code_pin_manager"),
                    s(u, "statut"),
                ],
            );
            if res.is_ok() {
                counts.utilisateurs += 1;
            }
        }
    }

    if let Some(sessions) = snapshot.get("sessions_caisse").and_then(|v| v.as_array()) {
        for sc in sessions {
            let id = s(sc, "id");
            if id.is_empty() {
                continue;
            }
            if pending_ids.contains(id) {
                counts.ignores += 1;
                continue;
            }
            let res = tx.execute(
                "INSERT INTO sessions_caisse (id, agence_id, caissier_id, date_ouverture, date_fermeture, fond_de_caisse, total_especes_theorique, total_especes_compte, ecart_caisse, statut, observations)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
                 ON CONFLICT(id) DO UPDATE SET
                   date_fermeture = excluded.date_fermeture,
                   total_especes_theorique = excluded.total_especes_theorique,
                   total_especes_compte = excluded.total_especes_compte,
                   ecart_caisse = excluded.ecart_caisse,
                   statut = excluded.statut,
                   observations = excluded.observations",
                params![
                    id,
                    s(sc, "agence_id"),
                    s(sc, "caissier_id"),
                    s(sc, "date_ouverture"),
                    opt(sc, "date_fermeture"),
                    f64_v(sc, "fond_de_caisse"),
                    f64_v(sc, "total_especes_theorique"),
                    opt_f64(sc, "total_especes_compte"),
                    opt_f64(sc, "ecart_caisse"),
                    s(sc, "statut"),
                    opt(sc, "observations"),
                ],
            );
            if res.is_ok() {
                counts.sessions_caisse += 1;
            }
        }
    }

    if let Some(seances) = snapshot.get("seances_code").and_then(|v| v.as_array()) {
        for sc in seances {
            let id = s(sc, "id");
            if id.is_empty() {
                continue;
            }
            if pending_ids.contains(id) {
                counts.ignores += 1;
                continue;
            }
            let res = tx.execute(
                "INSERT INTO seances_code (id, auto_ecole_id, agence_id, date_seance, heure_debut, heure_fin, theme_traite, formateur_nom, moniteur_id, type_seance, lien_visio, mot_de_passe_visio, statut_seance, statut)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?13)
                 ON CONFLICT(id) DO UPDATE SET
                   date_seance = excluded.date_seance,
                   heure_debut = excluded.heure_debut,
                   heure_fin = excluded.heure_fin,
                   theme_traite = excluded.theme_traite,
                   formateur_nom = excluded.formateur_nom,
                   lien_visio = excluded.lien_visio,
                   statut_seance = excluded.statut_seance,
                   statut = excluded.statut",
                params![
                    id,
                    s(sc, "auto_ecole_id"),
                    s(sc, "agence_id"),
                    s(sc, "date_seance"),
                    s(sc, "heure_debut"),
                    s(sc, "heure_fin"),
                    s(sc, "theme_traite"),
                    s(sc, "formateur_nom"),
                    opt(sc, "moniteur_id"),
                    s(sc, "type_seance"),
                    opt(sc, "lien_visio"),
                    opt(sc, "mot_de_passe_visio"),
                    s(sc, "statut_seance"),
                ],
            );
            if res.is_ok() {
                counts.seances_code += 1;
            }
        }
    }

    if let Some(ex_sessions) = snapshot.get("sessions_examen").and_then(|v| v.as_array()) {
        for se in ex_sessions {
            let id = s(se, "id");
            if id.is_empty() {
                continue;
            }
            if pending_ids.contains(id) {
                counts.ignores += 1;
                continue;
            }
            let res = tx.execute(
                "INSERT INTO sessions_examen (id, auto_ecole_id, agence_id, code_session, date_examen, centre_examen, categorie_permis, statut_session, inspecteur_nom)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
                 ON CONFLICT(id) DO UPDATE SET
                   date_examen = excluded.date_examen,
                   centre_examen = excluded.centre_examen,
                   statut_session = excluded.statut_session,
                   inspecteur_nom = excluded.inspecteur_nom",
                params![
                    id,
                    s(se, "auto_ecole_id"),
                    s(se, "agence_id"),
                    s(se, "code_session"),
                    s(se, "date_examen"),
                    s(se, "centre_examen"),
                    s(se, "categorie_permis"),
                    s(se, "statut_session"),
                    opt(se, "inspecteur_nom"),
                ],
            );
            if res.is_ok() {
                counts.sessions_examen += 1;
            }
        }
    }

    if let Some(ce_list) = snapshot.get("candidats_examen").and_then(|v| v.as_array()) {
        for ce in ce_list {
            let id = s(ce, "id");
            if id.is_empty() {
                continue;
            }
            if pending_ids.contains(id) {
                counts.ignores += 1;
                continue;
            }
            let res = tx.execute(
                "INSERT INTO candidats_examen (id, session_examen_id, dossier_id, candidat_id, numero_table, resultat_code, resultat_conduite, resultat_final)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                 ON CONFLICT(id) DO UPDATE SET
                   numero_table = excluded.numero_table,
                   resultat_code = excluded.resultat_code,
                   resultat_conduite = excluded.resultat_conduite,
                   resultat_final = excluded.resultat_final",
                params![
                    id,
                    s(ce, "session_examen_id"),
                    s(ce, "dossier_id"),
                    s(ce, "candidat_id"),
                    opt(ce, "numero_table"),
                    s(ce, "resultat_code"),
                    s(ce, "resultat_conduite"),
                    s(ce, "resultat_final"),
                ],
            );
            if res.is_ok() {
                counts.candidats_examen += 1;
            }
        }
    }

    if let Some(sc_conduite) = snapshot.get("seances_conduite").and_then(|v| v.as_array()) {
        for sc in sc_conduite {
            let id = s(sc, "id");
            if id.is_empty() {
                continue;
            }
            if pending_ids.contains(id) {
                counts.ignores += 1;
                continue;
            }
            let comp_str = sc
                .get("competences_travaillees")
                .map(|v| v.to_string())
                .unwrap_or_else(|| "[]".to_string());
            let veh_km = sc.get("vehicule_km").and_then(|x| x.as_i64()).unwrap_or(0);
            let duree = sc.get("duree_minutes").and_then(|x| x.as_i64()).unwrap_or(60);
            let h_eff = sc.get("heures_deja_effectuees").and_then(|x| x.as_i64()).unwrap_or(0);
            let h_tot = sc.get("heures_forfait_total").and_then(|x| x.as_i64()).unwrap_or(20);

            let res = tx.execute(
                "INSERT INTO seances_conduite (
                    id, auto_ecole_id, agence_id, dossier_id, candidat_id, candidat_nom,
                    telephone_whatsapp, photo_url, formule_nom, moniteur_id, moniteur_nom,
                    vehicule_id, vehicule_immatriculation, vehicule_modele, vehicule_km,
                    date_seance, heure_debut, heure_fin, duree_minutes, statut,
                    heures_deja_effectuees, heures_forfait_total, competences_travaillees,
                    commentaire_moniteur, signature_eleve_url
                 ) VALUES (
                    ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15,
                    ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25
                 )
                 ON CONFLICT(id) DO UPDATE SET
                   statut = excluded.statut,
                   moniteur_id = excluded.moniteur_id,
                   moniteur_nom = excluded.moniteur_nom,
                   vehicule_id = excluded.vehicule_id,
                   vehicule_immatriculation = excluded.vehicule_immatriculation,
                   vehicule_modele = excluded.vehicule_modele,
                   vehicule_km = excluded.vehicule_km,
                   date_seance = excluded.date_seance,
                   heure_debut = excluded.heure_debut,
                   heure_fin = excluded.heure_fin,
                   duree_minutes = excluded.duree_minutes,
                   heures_deja_effectuees = excluded.heures_deja_effectuees,
                   competences_travaillees = excluded.competences_travaillees,
                   commentaire_moniteur = excluded.commentaire_moniteur,
                   signature_eleve_url = excluded.signature_eleve_url",
                params![
                    id,
                    s(sc, "auto_ecole_id"),
                    s(sc, "agence_id"),
                    s(sc, "dossier_id"),
                    opt(sc, "candidat_id"),
                    opt(sc, "candidat_nom"),
                    opt(sc, "telephone_whatsapp"),
                    opt(sc, "photo_url"),
                    opt(sc, "formule_nom"),
                    opt(sc, "moniteur_id"),
                    opt(sc, "moniteur_nom"),
                    opt(sc, "vehicule_id"),
                    opt(sc, "vehicule_immatriculation"),
                    opt(sc, "vehicule_modele"),
                    veh_km,
                    s(sc, "date_seance"),
                    s(sc, "heure_debut"),
                    s(sc, "heure_fin"),
                    duree,
                    s(sc, "statut"),
                    h_eff,
                    h_tot,
                    comp_str,
                    opt(sc, "commentaire_moniteur"),
                    opt(sc, "signature_eleve_url"),
                ],
            );
            if res.is_ok() {
                counts.seances_conduite += 1;
            }
        }
    }

    if let Some(pres_list) = snapshot.get("presences_code").and_then(|v| v.as_array()) {
        for pc in pres_list {
            let id = s(pc, "id");
            let seance_id = s(pc, "seance_id");
            let cand_id = s(pc, "candidat_id");
            let dos_id = s(pc, "dossier_id");
            if id.is_empty() || seance_id.is_empty() || cand_id.is_empty() || dos_id.is_empty() {
                continue;
            }
            let est_pres = match pc.get("est_present") {
                Some(Value::Bool(b)) => if *b { 1 } else { 0 },
                Some(Value::Number(n)) => n.as_i64().unwrap_or(1),
                _ => 1,
            };
            let score = pc.get("score_test").and_then(|x| x.as_i64());
            let _ = tx.execute(
                "INSERT INTO presences_code (id, seance_id, candidat_id, dossier_id, heure_pointage, score_test, est_present)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT(id) DO UPDATE SET
                   score_test = excluded.score_test,
                   est_present = excluded.est_present",
                params![id, seance_id, cand_id, dos_id, s(pc, "heure_pointage"), score, est_pres],
            );
        }
    }

    if let Some(ep_list) = snapshot.get("epreuves_pdf").and_then(|v| v.as_array()) {
        for ep in ep_list {
            let id = s(ep, "id");
            if id.is_empty() {
                continue;
            }
            let avec_corr = match ep.get("avec_corrige") {
                Some(Value::Bool(b)) => if *b { 1 } else { 0 },
                _ => 1,
            };
            let _ = tx.execute(
                "INSERT INTO epreuves_pdf (id, titre, categorie_permis, description, annee, session, duree_minutes, nombre_questions, avec_corrige, fichier_nom, fichier_taille, fichier_data, ajoute_par, telechargements, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)
                 ON CONFLICT(id) DO UPDATE SET
                   titre = excluded.titre,
                   categorie_permis = excluded.categorie_permis,
                   description = excluded.description,
                   telechargements = excluded.telechargements",
                params![
                    id,
                    s(ep, "titre"),
                    s(ep, "categorie_permis"),
                    opt(ep, "description"),
                    ep.get("annee").and_then(|x| x.as_i64()).unwrap_or(2026),
                    opt(ep, "session"),
                    ep.get("duree_minutes").and_then(|x| x.as_i64()).unwrap_or(45),
                    ep.get("nombre_questions").and_then(|x| x.as_i64()).unwrap_or(40),
                    avec_corr,
                    s(ep, "fichier_nom"),
                    opt(ep, "fichier_taille"),
                    s(ep, "fichier_data"),
                    opt(ep, "ajoute_par"),
                    ep.get("telechargements_count").and_then(|x| x.as_i64()).unwrap_or(0),
                    s(ep, "created_at"),
                ],
            );
        }
    }

    if let Some(tut_list) = snapshot.get("tutoriels_video").and_then(|v| v.as_array()) {
        for tut in tut_list {
            let id = s(tut, "id");
            if id.is_empty() {
                continue;
            }
            let _ = tx.execute(
                "INSERT INTO tutoriels_video (id, titre, categorie_permis, description, url_video, plateforme, duree_minutes, miniature_url, vues_count, ajoute_par, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
                 ON CONFLICT(id) DO UPDATE SET
                   titre = excluded.titre,
                   categorie_permis = excluded.categorie_permis,
                   url_video = excluded.url_video,
                   vues_count = excluded.vues_count",
                params![
                    id,
                    s(tut, "titre"),
                    s(tut, "categorie_permis"),
                    opt(tut, "description"),
                    s(tut, "url_video"),
                    s(tut, "plateforme"),
                    tut.get("duree_minutes").and_then(|x| x.as_i64()).unwrap_or(5),
                    opt(tut, "miniature_url"),
                    tut.get("vues_count").and_then(|x| x.as_i64()).unwrap_or(0),
                    opt(tut, "ajoute_par"),
                    s(tut, "created_at"),
                ],
            );
        }
    }

    if let Some(sup_list) = snapshot.get("supports_cours").and_then(|v| v.as_array()) {
        for sup in sup_list {
            let id = s(sup, "id");
            if id.is_empty() {
                continue;
            }
            let _ = tx.execute(
                "INSERT INTO supports_cours (id, titre, categorie_permis, description, type_support, fichier_nom, fichier_taille, fichier_data, url_externe, ajoute_par, telechargements, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
                 ON CONFLICT(id) DO UPDATE SET
                   titre = excluded.titre,
                   categorie_permis = excluded.categorie_permis,
                   telechargements = excluded.telechargements",
                params![
                    id,
                    s(sup, "titre"),
                    s(sup, "categorie_permis"),
                    opt(sup, "description"),
                    s(sup, "type_support"),
                    opt(sup, "fichier_nom"),
                    opt(sup, "fichier_taille"),
                    opt(sup, "fichier_data"),
                    opt(sup, "url_externe"),
                    opt(sup, "ajoute_par"),
                    sup.get("telechargements_count").and_then(|x| x.as_i64()).unwrap_or(0),
                    s(sup, "created_at"),
                ],
            );
        }
    }

    counts
}

