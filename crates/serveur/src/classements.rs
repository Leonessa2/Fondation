//! Les classements de la Capitale (D801, maquette « Capitale · Classements ») : sept classements, par
//! planète ou pour tout le système. Seulement ce que le jeu compte vraiment : les points des colons, les
//! raids réussis, le volume des ventes (compté depuis le 07/12/2026), le civisme des chantiers
//! planétaires et les Flag Points de l'Effort de Guerre. Les pièces fabriquées et les heures de
//! couverture ne sont pas encore comptées : leurs classements restent vides (Q-K80).

use std::collections::HashMap;

use axum::extract::{Query, State};
use axum::Json;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Quel classement, et sur quelle portée : une planète, ou « systeme ».
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct DemandeClassements {
    pub sorte: String,
    pub portee: String,
}

/// Une ligne d'un classement de la Capitale.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct LigneCapitale {
    pub rang: u32,
    pub pseudo: String,
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ligue: Option<String>,
    pub planete: String,
    pub valeur: f64,
    pub moi: bool,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct ClassementsCapitale {
    pub sorte: String,
    pub portee: String,
    /// Faux si le jeu ne compte pas encore ce classement.
    pub compte: bool,
    /// Les 50 premiers, et le joueur s'il est plus loin.
    pub lignes: Vec<LigneCapitale>,
}

/// Les classements et la ligue qu'ils retiennent (comme la maquette : Raiders, Traders, Workers,
/// Supports ne classent que les colons de leur ligue).
const SORTES: [(&str, Option<&str>); 7] = [
    ("colons", None),
    ("raiders", Some("raider")),
    ("traders", Some("trader")),
    ("workers", Some("worker")),
    ("supports", Some("support")),
    ("civisme", None),
    ("drapeaux", None),
];

/// Une base pour les classements : id, compte, pseudo, planète, ligue, points, volume des ventes.
type LigneBase = (Uuid, Uuid, String, String, Option<String>, i64, Option<f64>);

/// `GET /api/classements?sorte=…&portee=…` — un classement de la Capitale (D801).
pub async fn classements(
    State(etat): State<Etat>,
    connecte: Connecte,
    Query(demande): Query<DemandeClassements>,
) -> Resultat<Json<ClassementsCapitale>> {
    let Some(&(sorte, ligue)) = SORTES.iter().find(|s| s.0 == demande.sorte) else {
        return Err(ErreurApi::Invalide("sorte"));
    };
    let portee = demande.portee.as_str();
    if portee != "systeme" && !moteur::donnees::PLANETES_OUVERTES.contains(&portee) {
        return Err(ErreurApi::Invalide("portee"));
    }
    let compte = !matches!(sorte, "workers" | "supports");
    let mut connexion = etat.base.acquire().await?;
    let bases: Vec<LigneBase> = sqlx::query_as(
        "select b.id, b.compte_id, c.pseudo, b.planete, b.etat->>'ligue', b.points, \
           (b.etat->>'ventes_tx')::float8 \
         from bases b join comptes c on c.id = b.compte_id",
    )
    .fetch_all(&mut *connexion)
    .await?;
    let par_base: HashMap<Uuid, f64> = match sorte {
        "raiders" => sqlx::query_as::<_, (Uuid, i64)>(
            "select attaquant, count(*) from raids where resolu and (pille_kg > 0 or tombee) \
             group by attaquant",
        )
        .fetch_all(&mut *connexion)
        .await?
        .into_iter()
        .map(|(id, n)| (id, n as f64))
        .collect(),
        "civisme" => sqlx::query_as::<_, (Uuid, i64)>(
            "select base_id, sum(points)::bigint from chantier_dons group by base_id",
        )
        .fetch_all(&mut *connexion)
        .await?
        .into_iter()
        .map(|(id, n)| (id, n as f64))
        .collect(),
        "drapeaux" => sqlx::query_as::<_, (Uuid, i64)>(
            "select detenteur, count(*) from drapeaux \
             where semaine < $1 and flotte is null and colon <> detenteur group by detenteur",
        )
        .bind(crate::effort::semaine_reelle())
        .fetch_all(&mut *connexion)
        .await?
        .into_iter()
        .map(|(id, n)| (id, n as f64))
        .collect(),
        _ => HashMap::new(),
    };
    let mut lignes: Vec<(f64, LigneCapitale)> = Vec::new();
    if compte {
        for (id, compte_id, pseudo, planete, sa_ligue, points, ventes) in bases {
            if portee != "systeme" && planete != portee {
                continue;
            }
            if ligue.is_some() && sa_ligue.as_deref() != ligue {
                continue;
            }
            let valeur = match sorte {
                "colons" => points as f64,
                "traders" => ventes.unwrap_or(0.0),
                _ => par_base.get(&id).copied().unwrap_or(0.0),
            };
            lignes.push((
                valeur,
                LigneCapitale {
                    rang: 0,
                    pseudo,
                    ligue: sa_ligue,
                    planete,
                    valeur,
                    moi: compte_id == connecte.compte_id,
                },
            ));
        }
    }
    lignes.sort_by(|a, b| {
        b.0.total_cmp(&a.0)
            .then_with(|| a.1.pseudo.cmp(&b.1.pseudo))
    });
    // Rang à égalité : le même pour la même valeur.
    let mut precedent: Option<(f64, u32)> = None;
    for (i, (v, l)) in lignes.iter_mut().enumerate() {
        let rang = match precedent {
            Some((p, r)) if (p - *v).abs() < 1e-9 => r,
            _ => i as u32 + 1,
        };
        l.rang = rang;
        precedent = Some((*v, rang));
    }
    Ok(Json(ClassementsCapitale {
        sorte: sorte.to_string(),
        portee: portee.to_string(),
        compte,
        lignes: lignes
            .into_iter()
            .map(|(_, l)| l)
            .filter(|l| l.rang <= 50 || l.moi)
            .collect(),
    }))
}
