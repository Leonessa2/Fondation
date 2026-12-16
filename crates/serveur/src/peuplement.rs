//! Le peuplement des planètes (D1141) : les colons de chaque planète, celles qui accueillent encore, et le système ouvert,
//! pour l'inscription et sa page.

use std::collections::BTreeMap;

use axum::extract::State;
use axum::Json;
use serde::Serialize;
use sqlx::PgPool;
use ts_rs::TS;

use crate::erreurs::Resultat;
use crate::etat::Etat;

/// Les colons installés sur chaque planète (une base par colon).
pub async fn colons(base: &PgPool) -> Resultat<BTreeMap<String, u32>> {
    let lignes: Vec<(String, i64)> =
        sqlx::query_as("select planete, count(*) from bases group by planete")
            .fetch_all(base)
            .await?;
    Ok(lignes
        .into_iter()
        .map(|(p, n)| (p, u32::try_from(n).unwrap_or(u32::MAX)))
        .collect())
}

/// Les planètes où un nouveau colon peut s'installer (D1141) ; vide : le serveur est complet.
pub async fn accueillantes(base: &PgPool) -> Resultat<Vec<String>> {
    let colons = colons(base).await?;
    let r = &moteur::donnees::donnees().metropole.peuplement;
    Ok(r.accueillantes(|p| colons.get(p).copied().unwrap_or(0)))
}

/// Une planète du système ouvert, pour la page d'inscription.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct PlanetePeuplee {
    pub id: String,
    pub colons: u32,
    /// Vrai si un nouveau colon peut s'y installer.
    pub accueille: bool,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct Peuplement {
    /// Le rang du système ouvert (0 : le premier) ; aucun si tous sont pleins.
    pub systeme: Option<u32>,
    pub colons_max: u32,
    /// Les planètes du système ouvert.
    pub planetes: Vec<PlanetePeuplee>,
    /// Vrai si plus aucune planète n'accueille : le système suivant n'est pas encore dans le jeu.
    pub complet: bool,
}

/// `GET /api/peuplement` — les planètes du système ouvert et celles qui accueillent encore (public).
pub async fn peuplement(State(etat): State<Etat>) -> Resultat<Json<Peuplement>> {
    let colons = colons(&etat.base).await?;
    let n = |p: &str| colons.get(p).copied().unwrap_or(0);
    let r = &moteur::donnees::donnees().metropole.peuplement;
    let accueillantes = r.accueillantes(n);
    let systeme = r.systeme_ouvert(n);
    let planetes = systeme
        .map(|s| {
            r.systemes[s]
                .iter()
                .map(|p| PlanetePeuplee {
                    id: p.clone(),
                    colons: n(p),
                    accueille: accueillantes.contains(p),
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(Json(Peuplement {
        systeme: systeme.and_then(|s| u32::try_from(s).ok()),
        colons_max: r.colons_max,
        planetes,
        complet: accueillantes.is_empty(),
    }))
}
