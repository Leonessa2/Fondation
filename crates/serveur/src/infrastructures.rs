//! D1157 (Preda, 17/12 : « la carte va posséder des infrastructures qui ne livreront pas la Capitale, mais qui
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

/// D1166 : les coups reçus par chaque infrastructure de la planète jusqu'à `t` (secondes) : les attaques des flottes
/// (sabotages), les hordes de l'Essaim arrivées, les dangers de la planète, et leurs soins (plaques de la Capitale, dons
/// des colons). D1720 : la seconde entamée (`floor`), comme `t` : arrondie au plus proche, un missile arrivé à l'instant
/// ne se voyait pas avant la seconde suivante.
pub(crate) async fn coups(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    t: i64,
) -> Resultat<BTreeMap<String, Vec<Coup>>> {
    let ici = donnees_de(planete);
    noter_hordes(&mut *connexion, planete, t).await?;
    let mut lignes: Vec<(String, i64, f64)> = sqlx::query_as(
        "select infrastructure, floor(extract(epoch from arrivee_le))::bigint, degats from sabotages \
         where planete = $1 and infrastructure is not null and arrivee_le > now() - interval '90 days'",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    lignes.extend(
        sqlx::query_as::<_, (String, i64, f64)>(
            "select infrastructure, instant, degats_pct from coups_infrastructures \
             where planete = $1 and instant > $2",
        )
        .bind(planete)
        .bind(t - 90 * 86_400)
        .fetch_all(&mut *connexion)
        .await?,
    );
    let mut coups: BTreeMap<String, Vec<Coup>> = BTreeMap::new();
    for (id, instant, degats_pct) in lignes {
        coups.entry(id).or_default().push(Coup {
            instant,
            degats_pct,
        });
    }
    // D1166 : les dangers des 30 derniers jours (une infrastructure se répare seule en moins de 20 jours).
    for (id, coup) in moteur::infrastructures::coups_des_dangers(ici, t - 30 * 86_400, t) {
        coups.entry(id).or_default().push(coup);
    }
    Ok(coups)
}

/// D1166 (D1164 : « causé par les zergs ») : les hordes arrivées sur une infrastructure lui ôtent leurs points (un vrai
/// combat, comme contre un Superviseur) ; gardés une fois pour toutes.
async fn noter_hordes(connexion: &mut sqlx::PgConnection, planete: &str, t: i64) -> Resultat<()> {
    let ici = donnees_de(planete);
    let hordes: Vec<(i64, String, i64, String)> = sqlx::query_as(
        "select h.id, h.cible, h.arrivee, h.unites::text from hordes h where h.planete = $1 \
         and h.cible like 'infra:%' and h.arrivee <= $2 and not exists \
         (select 1 from coups_infrastructures c where c.origine = 'horde:' || h.id)",
    )
    .bind(planete)
    .bind(t)
    .fetch_all(&mut *connexion)
    .await?;
    for (id, cible, arrivee, unites) in hordes {
        let Some(infra) = moteur::infrastructures::de_cible(&cible) else {
            continue;
        };
        let Some(combat) = moteur::infrastructures::cible_infra(ici, infra) else {
            continue;
        };
        let unites: Vec<(String, usize)> = serde_json::from_str(&unites).unwrap_or_default();
        let degats = moteur::hordes::degats_superviseur(ici, &unites, &combat, arrivee);
        sqlx::query(
            "insert into coups_infrastructures (planete, infrastructure, instant, degats_pct, origine) \
             values ($1, $2, $3, $4, $5) on conflict (origine) where origine like 'horde:%' do nothing",
        )
        .bind(planete)
        .bind(infra)
        .bind(arrivee)
        .bind(degats)
        .bind(format!("horde:{id}"))
        .execute(&mut *connexion)
        .await?;
    }
    Ok(())
}

/// D1166 : un soin (plaques de la Capitale, ou don d'un colon) gardé pour une infrastructure.
pub(crate) async fn noter_soin(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    infra: &str,
    soin: Coup,
    origine: &str,
    base_id: Option<uuid::Uuid>,
) -> Resultat<()> {
    sqlx::query(
        "insert into coups_infrastructures (planete, infrastructure, instant, degats_pct, origine, base_id) \
         values ($1, $2, $3, $4, $5, $6)",
    )
    .bind(planete)
    .bind(infra)
    .bind(soin.instant)
    .bind(soin.degats_pct)
    .bind(origine)
    .bind(base_id)
    .execute(&mut *connexion)
    .await?;
    Ok(())
}

/// L'état (en %) de chaque infrastructure attaquable de la planète à l'instant `t` (secondes).
pub(crate) async fn etats(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    t: i64,
) -> Resultat<BTreeMap<String, f64>> {
    let coups = coups(&mut *connexion, planete, t).await?;
    let d = donnees_de(planete);
    let r = &d.front.chantier;
    Ok(moteur::infrastructures::attaquables(d)
        .map(|m| {
            let c = coups.get(&m.id).map_or(&[][..], Vec::as_slice);
            (m.id.clone(), moteur::infrastructures::etat(r, c, t))
        })
        // D1458 : les barrages ne se réparent pas seuls.
        .chain((1..=3).map(|n| {
            let id = moteur::barrages::id(n);
            let c = coups.get(&id).map_or(&[][..], Vec::as_slice);
            let pct = moteur::barrages::etat(c, t);
            (id, pct)
        }))
        .collect())
}

/// D1458 : les crues des barrages de la planète, d'après les attaques arrivées et les plaques données (depuis 14 jours :
/// la saison et celle d'avant).
pub(crate) async fn crues(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    t: i64,
) -> Resultat<Vec<moteur::marees::Rupture>> {
    let lignes: Vec<(String, i64, f64)> = sqlx::query_as(
        "select infrastructure, floor(extract(epoch from arrivee_le))::bigint, degats from sabotages \
         where planete = $1 and infrastructure like 'barrage%' and arrivee_le > now() - interval '14 days' \
         and arrivee_le <= now() \
         union all select infrastructure, instant, degats_pct from coups_infrastructures \
         where planete = $1 and infrastructure like 'barrage%' and instant > $2 and instant <= $3",
    )
    .bind(planete)
    .bind(t - 14 * 86_400)
    .bind(t)
    .fetch_all(&mut *connexion)
    .await?;
    Ok((1..=3u8)
        .flat_map(|n| {
            let id = moteur::barrages::id(n);
            let coups: Vec<Coup> = lignes
                .iter()
                .filter(|l| l.0 == id)
                .map(|l| Coup {
                    instant: l.1,
                    degats_pct: l.2,
                })
                .collect();
            moteur::barrages::ruptures(n, &coups, t)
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
    /// D1834 : l'exotique que contient sa roche : tout ce qu'un Raider peut y prendre. Rien ailleurs que dans une mine.
    pub exotique_kg: f64,
    /// Son armure au combat.
    pub resume: Option<moteur::structures::ResumeCombat>,
    /// D1458 : un barrage qui a cédé : la crue dure jusque-là (secondes), au plus tard.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub crue_fin: Option<i64>,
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
    let ruptures = crate::superviseurs::ruptures(&mut connexion, &planete).await?;
    let regles = &d.capitale.ateliers_capitale.infrastructures;
    Ok(Json(
        moteur::infrastructures::attaquables(d)
            .filter_map(|m| {
                let point = moteur::infrastructures::point_mine(d, m)?;
                let etat_pct = etats.get(&m.id).copied().unwrap_or(100.0);
                let r = regles.iter().find(|r| r.sorte == m.sorte());
                let part_pct = r.map_or(0.0, |r| r.part_pct);
                let stock_kg: Vec<f64> = m
                    .article
                    .iter()
                    .map(|a| moteur::infrastructures::disponible(d, &manques, &m.id, &a.objet, t))
                    .collect();
                // Comme `metiers::piller_mine` : la première roche d'une mine.
                let exotique_kg = match (m.sorte(), m.article.first(), stock_kg.first()) {
                    ("mine", Some(roche), Some(kg)) => {
                        kg * moteur::metiers::part_exotique(d, &roche.objet)
                    }
                    _ => 0.0,
                };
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
                    exotique_kg,
                    resume: moteur::structures::resume(
                        d,
                        moteur::structures::INFRASTRUCTURE,
                        moteur::infrastructures::NIVEAU,
                        &[],
                        etat_pct,
                    ),
                    crue_fin: None,
                })
            })
            .chain((1u8..).zip(moteur::barrages::points(d)).map(|(n, &point)| {
                let id = moteur::barrages::id(n);
                let etat_pct = etats.get(&id).copied().unwrap_or(100.0);
                FicheInfrastructure {
                    sorte: moteur::barrages::SORTE.to_string(),
                    point,
                    etat_pct,
                    ateliers: Vec::new(),
                    part_pct: 0.0,
                    perte_pct: 0.0,
                    articles: Vec::new(),
                    stock_kg: Vec::new(),
                    stock_max_kg: 0.0,
                    exotique_kg: 0.0,
                    resume: moteur::structures::resume(
                        d,
                        moteur::structures::INFRASTRUCTURE,
                        moteur::infrastructures::NIVEAU,
                        &[],
                        etat_pct,
                    ),
                    crue_fin: ruptures
                        .iter()
                        .filter(|r| r.barrage == n && r.debut <= t && t < r.fin)
                        .map(|r| r.fin)
                        .max(),
                    id,
                }
            }))
            .collect(),
    ))
}
