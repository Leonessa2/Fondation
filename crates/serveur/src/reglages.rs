//! Les réglages de confort du joueur (D1436), gardés avec son compte : il les retrouve sur tous ses appareils. Ceux qui
//! dépendent de la machine (qualité de la carte, visiophone replié) restent sur l'appareil.

use axum::extract::State;
use axum::Json;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::comptes::{limiter, Connecte, Fait, FAIT, HEURE};
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Une page mise en favori dans le navigateur du jeu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Favori {
    pub chemin: String,
    pub nom: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReglagesCompte {
    /// La taille du texte, en %.
    pub texte: u16,
    /// Les conseils de l'Aide de camp.
    pub conseils: bool,
    /// Les volumes, de 0 à 1.
    pub musique: f64,
    pub effets: f64,
    pub favoris: Vec<Favori>,
    /// Les colons que le joueur fait taire à la radio.
    pub tus: Vec<String>,
    /// D1448 : les heures des combats dont le rapport a été ouvert (la base n'en garde que les derniers).
    #[serde(default)]
    #[ts(type = "Array<number>")]
    pub rapports_lus: Vec<i64>,
}

const FAVORIS_MAX: usize = 50;
const TUS_MAX: usize = 200;
const LUS_MAX: usize = 50;

fn verifier(r: &ReglagesCompte) -> Resultat<()> {
    let court = |s: &str, max: usize| !s.is_empty() && s.chars().count() <= max;
    let bon = [100, 110, 120].contains(&r.texte)
        && [r.musique, r.effets]
            .iter()
            .all(|v| (0.0..=1.0).contains(v))
        && r.favoris.len() <= FAVORIS_MAX
        && r.favoris.iter().all(|f| {
            // Une page du jeu seulement, jamais une autre adresse.
            f.chemin.starts_with('/')
                && !f.chemin.starts_with("//")
                && court(&f.chemin, 200)
                && court(&f.nom, 120)
        })
        && r.rapports_lus.len() <= LUS_MAX
        && r.tus.len() <= TUS_MAX
        && r.tus.iter().all(|p| court(p, 40));
    if bon {
        Ok(())
    } else {
        Err(ErreurApi::Invalide("reglages"))
    }
}

/// `GET /api/reglages` — les réglages du compte ; `null` s'il n'en a pas encore.
pub async fn lire(
    State(etat): State<Etat>,
    connecte: Connecte,
) -> Resultat<Json<Option<ReglagesCompte>>> {
    let lu: Option<serde_json::Value> =
        sqlx::query_scalar("select reglages from comptes where id = $1")
            .bind(connecte.compte_id)
            .fetch_one(&etat.base)
            .await?;
    // Des réglages d'une autre version, illisibles : ceux de l'appareil les remplaceront.
    Ok(Json(lu.and_then(|v| serde_json::from_value(v).ok())))
}

/// `POST /api/reglages` — garde les réglages du compte.
pub async fn garder(
    State(etat): State<Etat>,
    connecte: Connecte,
    Json(reglages): Json<ReglagesCompte>,
) -> Resultat<Json<Fait>> {
    limiter(
        &etat,
        format!("reglages:{}", connecte.compte_id),
        300,
        HEURE,
    )?;
    verifier(&reglages)?;
    sqlx::query("update comptes set reglages = $2::jsonb where id = $1")
        .bind(connecte.compte_id)
        .bind(serde_json::json!(reglages))
        .execute(&etat.base)
        .await?;
    Ok(Json(FAIT))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_favori_reste_dans_le_jeu() {
        let avec = |chemin: &str| ReglagesCompte {
            texte: 110,
            conseils: true,
            musique: 0.5,
            effets: 0.0,
            favoris: vec![Favori {
                chemin: chemin.into(),
                nom: "Quai".into(),
            }],
            rapports_lus: vec![],
            tus: Vec::new(),
        };
        assert!(verifier(&avec("/b/quai")).is_ok());
        assert!(verifier(&avec("//ailleurs.example")).is_err());
        assert!(verifier(&avec("https://ailleurs.example")).is_err());
        let mut fort = avec("/b/quai");
        fort.effets = 1.5;
        assert!(verifier(&fort).is_err());
    }
}
