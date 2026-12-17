//! D1157 (Jonathan, 17/12 : « la carte va posséder des infrastructures qui ne livreront pas la Capitale, mais qui
//! agiront sur son état de productivité » ; « ils sont tous une armure, fortifiés ; même système que les
//! Superviseurs ») : l'état des infrastructures de la carte (mines, raffineries pétrolières, usines de munitions,
//! habitations), d'après les attaques qu'elles ont reçues, et leur liste pour les fiches.

use std::collections::BTreeMap;

use axum::extract::{Path, State};
use axum::Json;
use moteur::donnees::donnees_de;
use moteur::superviseurs::Coup;
use serde::Serialize;
use ts_rs::TS;

use crate::bases::maintenant_ms;
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// L'état (en %) de chaque infrastructure attaquable de la planète à l'instant `t` (secondes).
pub(crate) async fn etats(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    t: i64,
) -> Resultat<BTreeMap<String, f64>> {
    let lignes: Vec<(String, i64, f64)> = sqlx::query_as(
        "select infrastructure, extract(epoch from arrivee_le)::bigint, degats from sabotages \
         where planete = $1 and infrastructure is not null and arrivee_le > now() - interval '90 days'",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    let mut coups: BTreeMap<String, Vec<Coup>> = BTreeMap::new();
    for (id, instant, degats_pct) in lignes {
        coups.entry(id).or_default().push(Coup {
            instant,
            degats_pct,
        });
    }
    let reparation = crate::superviseurs::regles().reparation_pct_h;
    Ok(moteur::infrastructures::attaquables(donnees_de(planete))
        .map(|m| {
            let c = coups.get(&m.id).map_or(&[][..], Vec::as_slice);
            (
                m.id.clone(),
                moteur::infrastructures::etat(reparation, c, t),
            )
        })
        .collect())
}

/// Une infrastructure de la carte, pour sa fiche.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct FicheInfrastructure {
    pub id: String,
    /// `mine`, `raffinerie`, `usine_munitions`, `habitation`.
    pub sorte: String,
    pub point: moteur::donnees::Point,
    pub etat_pct: f64,
    /// Les ateliers de la Capitale qu'elle sert, et ce qu'elle leur ôte en ce moment (en %).
    pub ateliers: Vec<String>,
    pub part_pct: f64,
    pub perte_pct: f64,
    /// Ce qu'elle vend, et ce qu'elle en a (kg), à part du stock de la Capitale.
    pub articles: Vec<moteur::infrastructures::ArticleMine>,
    pub stock_kg: Vec<f64>,
    pub stock_max_kg: f64,
    /// Son armure au combat.
    pub resume: Option<moteur::structures::ResumeCombat>,
}

/// `GET /api/infrastructures/{planete}` — les infrastructures d'une planète : état, effet sur la Capitale, stock.
pub async fn infrastructures(
    State(etat): State<Etat>,
    _connecte: Connecte,
    Path(planete): Path<String>,
) -> Resultat<Json<Vec<FicheInfrastructure>>> {
    if !moteur::donnees::PLANETES_OUVERTES.contains(&planete.as_str()) {
        return Err(ErreurApi::Invalide("planete"));
    }
    let mut connexion = etat.base.acquire().await?;
    let t = maintenant_ms().div_euclid(1000);
    let d = donnees_de(&planete);
    let etats = etats(&mut connexion, &planete, t).await?;
    let manques = crate::bases::manques_mines(&mut connexion, &planete).await?;
    let regles = &d.capitale.ateliers_capitale.infrastructures;
    Ok(Json(
        moteur::infrastructures::attaquables(d)
            .filter_map(|m| {
                let point = moteur::infrastructures::point_mine(d, m)?;
                let etat_pct = etats.get(&m.id).copied().unwrap_or(100.0);
                let r = regles.iter().find(|r| r.sorte == m.sorte());
                let part_pct = r.map_or(0.0, |r| r.part_pct);
                let stock_kg = m
                    .article
                    .iter()
                    .map(|a| moteur::infrastructures::disponible(d, &manques, &m.id, &a.objet, t))
                    .collect();
                Some(FicheInfrastructure {
                    id: m.id.clone(),
                    sorte: m.sorte().to_string(),
                    point,
                    etat_pct,
                    ateliers: r.map(|r| r.ateliers.clone()).unwrap_or_default(),
                    part_pct,
                    perte_pct: part_pct * (1.0 - etat_pct / 100.0),
                    articles: m.article.clone(),
                    stock_kg,
                    stock_max_kg: moteur::infrastructures::regles_stock(d, &m.id).max_kg,
                    resume: moteur::structures::resume(
                        d,
                        moteur::structures::INFRASTRUCTURE,
                        moteur::infrastructures::NIVEAU,
                        &[],
                        etat_pct,
                    ),
                })
            })
            .collect(),
    ))
}
