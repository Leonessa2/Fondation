//! D1165 (lot T8) : le registre de l'État (D1154), lisible dans le panneau d'essai (/admin) et par les colons de la
//! ligue Logistic (D1164 : « visible par la logistique et admin »). Une page de lignes filtrées, les plus récentes en
//! tête, et le bilan de la Capitale : son stock tenu contre ce que le registre y a fait entrer et sortir.

use std::collections::BTreeMap;

use axum::extract::{Query, State};
use axum::Json;
use moteur::registre::CAPITALE;
use moteur::types::Ligue;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::bases::{lire_etat, maintenant_ms, temps_reglable};
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Au plus ces lignes par page.
const LIGNES_MAX: i64 = 300;
/// La fenêtre par défaut, et la plus longue (heures réelles).
const HEURES_DEFAUT: i64 = 24;
const HEURES_MAX: i64 = 24 * 30;

/// Une ligne du registre de l'État.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct LigneRegistreEtat {
    #[ts(type = "number")]
    pub instant: i64,
    pub objet: String,
    pub quantite: f64,
    pub de: String,
    pub vers: String,
    /// La cause du moteur (`fabrication_sortie`, `chargement`…).
    pub cause: String,
    pub reference: Option<String>,
}

/// Le registre de l'État d'une planète, filtré.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct RegistreEtat {
    pub planete: String,
    pub lignes: Vec<LigneRegistreEtat>,
    /// Il y en avait plus que la page n'en montre.
    pub coupe: bool,
    /// Le bilan de la Capitale : pour chaque objet, son stock tenu moins ce que le registre y a fait entrer et sortir.
    /// 0 partout : rien n'est apparu ni n'a disparu sans ligne.
    pub ecarts: BTreeMap<String, f64>,
    /// Les causes et les objets présents, pour les filtres.
    pub causes: Vec<String>,
    pub objets: Vec<String>,
}

#[derive(Deserialize)]
pub struct FiltreRegistre {
    pub objet: Option<String>,
    /// Un lieu (`capitale`, `gare:3`, `train:2`…) : ses entrées et ses sorties.
    pub lieu: Option<String>,
    pub cause: Option<String>,
    pub heures: Option<i64>,
}

/// Qui peut lire le registre (D1164) : un compte du panneau d'essai, ou un colon de la ligue Logistic.
pub(crate) fn peut_lire(admin: bool, ligue: Option<Ligue>) -> bool {
    admin || ligue == Some(Ligue::Logistic)
}

/// `GET /api/capitale/registre` — le registre de l'État de sa planète.
pub async fn registre(
    State(etat): State<Etat>,
    connecte: Connecte,
    Query(filtre): Query<FiltreRegistre>,
) -> Resultat<Json<RegistreEtat>> {
    let mut connexion = etat.base.acquire().await?;
    let (planete, texte): (String, String) =
        sqlx::query_as("select planete, etat::text from bases where compte_id = $1")
            .bind(connecte.compte_id)
            .fetch_optional(&mut *connexion)
            .await?
            .ok_or(ErreurApi::Introuvable)?;
    let base = lire_etat(&texte)?;
    if !peut_lire(temps_reglable(&etat, &connecte), base.ligue) {
        return Err(ErreurApi::Refuse("registre réservé à la ligue Logistic"));
    }
    let maintenant = maintenant_ms().div_euclid(1000);
    let heures = filtre.heures.unwrap_or(HEURES_DEFAUT).clamp(1, HEURES_MAX);
    let vide = |s: &Option<String>| s.as_deref().filter(|v| !v.is_empty()).map(str::to_string);
    type Ligne = (i64, String, f64, String, String, String, Option<String>);
    let mut lignes: Vec<Ligne> = sqlx::query_as(
        "select instant, objet, quantite, de, vers, cause, reference from etat_registre \
         where planete = $1 and instant >= $2 \
         and ($3::text is null or objet = $3) \
         and ($4::text is null or de = $4 or vers = $4) \
         and ($5::text is null or cause = $5) \
         order by instant desc, id desc limit $6",
    )
    .bind(&planete)
    .bind(maintenant - heures * 3600)
    .bind(vide(&filtre.objet))
    .bind(vide(&filtre.lieu))
    .bind(vide(&filtre.cause))
    .bind(LIGNES_MAX + 1)
    .fetch_all(&mut *connexion)
    .await?;
    let coupe = lignes.len() as i64 > LIGNES_MAX;
    lignes.truncate(LIGNES_MAX as usize);
    // Le bilan de la Capitale, sur tout le registre (pas seulement la fenêtre).
    let entrees: Vec<(String, f64)> = sqlx::query_as(
        "select objet, sum(case when vers = $2 then quantite else 0 end) \
         - sum(case when de = $2 then quantite else 0 end) \
         from etat_registre where planete = $1 and (vers = $2 or de = $2) group by objet",
    )
    .bind(&planete)
    .bind(CAPITALE)
    .fetch_all(&mut *connexion)
    .await?;
    let reseau = crate::trains_etat::lire(&mut connexion, &planete, maintenant, false).await?;
    let tenu = reseau.stocks.get(CAPITALE).cloned().unwrap_or_default();
    let mut ecarts = BTreeMap::new();
    for (objet, net) in &entrees {
        ecarts.insert(objet.clone(), tenu.get(objet).copied().unwrap_or(0.0) - net);
    }
    for (objet, q) in &tenu {
        ecarts.entry(objet.clone()).or_insert(*q);
    }
    let causes: Vec<String> = sqlx::query_scalar(
        "select distinct cause from etat_registre where planete = $1 order by cause",
    )
    .bind(&planete)
    .fetch_all(&mut *connexion)
    .await?;
    let objets: Vec<String> = sqlx::query_scalar(
        "select distinct objet from etat_registre where planete = $1 order by objet",
    )
    .bind(&planete)
    .fetch_all(&mut *connexion)
    .await?;
    Ok(Json(RegistreEtat {
        planete,
        lignes: lignes
            .into_iter()
            .map(
                |(instant, objet, quantite, de, vers, cause, reference)| LigneRegistreEtat {
                    instant,
                    objet,
                    quantite,
                    de,
                    vers,
                    cause,
                    reference,
                },
            )
            .collect(),
        coupe,
        ecarts,
        causes,
        objets,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_registre_est_pour_l_admin_et_la_ligue_logistic() {
        assert!(peut_lire(true, None));
        assert!(peut_lire(false, Some(Ligue::Logistic)));
        assert!(!peut_lire(false, Some(Ligue::Worker)));
        assert!(!peut_lire(false, None));
    }
}
