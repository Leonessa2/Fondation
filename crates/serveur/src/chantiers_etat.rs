//! D1167 (Jonathan, 17/12 : « les infrastructures, Superviseurs, bastions, Métropoles, Capitale ont un bâtiment Chantier
//! qui leur permet de mettre des robots ouvriers dans une ligne pour s'occuper des réparations ») : le Chantier de chaque
//! structure d'État d'une planète, pour leurs pages (D1169 : bastions compris, et les flottes de Réparateurs de chacune).

use axum::extract::{Path, State};
use axum::Json;
use moteur::donnees::donnees_de;
use serde::Serialize;
use ts_rs::TS;

use crate::bases::maintenant_ms;
use crate::comptes::Connecte;
use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// D1169 : un bastion lu pour son Chantier (rang, robots, plaques, état, tombé le).
type LigneBastion = (i32, Option<i32>, f64, f64, Option<i64>);

/// Le Chantier d'une structure d'État : ses robots, les plaques qu'ils peuvent poser, ses vitesses.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct ChantierEtat {
    /// `bastion:3`, `superviseur:2`, `metropole:<ville>`, `capitale`, `infra:<id>`.
    pub id: String,
    pub robots: u32,
    /// Son état en ce moment (en %).
    pub etat_pct: f64,
    /// Les plaques à poser : celles de sa gare (un Superviseur) ou de la Capitale (les autres).
    pub plaques: f64,
    /// Où sont ces plaques (`gare:2`, `capitale`).
    pub source: String,
    pub plaques_par_pct: f64,
    /// Sa réparation seule, et celle de chacun de ses robots (points par heure).
    pub seule_pct_h: f64,
    pub robot_pct_h: f64,
    /// D1169 : les flottes de Réparateurs de l'État envoyées sur place (en route, au travail, sur le retour).
    pub reparateurs: Vec<moteur::reparateurs_etat::FlotteReparatrice>,
}

/// `GET /api/chantiers-etat/{planete}` — le Chantier de chaque structure d'État de la planète.
pub async fn chantiers(
    State(etat): State<Etat>,
    _connecte: Connecte,
    Path(planete): Path<String>,
) -> Resultat<Json<Vec<ChantierEtat>>> {
    if !moteur::donnees::PLANETES_OUVERTES.contains(&planete.as_str()) {
        return Err(ErreurApi::Invalide("planete"));
    }
    let d = donnees_de(&planete);
    let mut connexion = etat.base.acquire().await?;
    let t = maintenant_ms().div_euclid(1000);
    let res = crate::trains_etat::lire(&mut connexion, &planete, t, false).await?;
    let niveaux = crate::front::niveaux_chantiers(&mut connexion, &planete).await?;
    let etats = crate::superviseurs::etats(&mut connexion, &planete, t).await?;
    let etats_infra = crate::infrastructures::etats(&mut connexion, &planete, t).await?;
    let plaques = |lieu: &str| {
        res.stocks
            .get(lieu)
            .and_then(|s| s.get(moteur::infrastructures::PLAQUE))
            .copied()
            .unwrap_or(0.0)
    };
    let c = &d.front.chantier;
    let flottes = |id: &str| -> Vec<moteur::reparateurs_etat::FlotteReparatrice> {
        res.reparateurs
            .iter()
            .filter(|f| f.cible == id)
            .cloned()
            .collect()
    };
    let n = d.carte.superviseurs.len();
    let mut liste: Vec<ChantierEtat> = moteur::superviseurs::structures(d)
        .into_iter()
        .enumerate()
        .map(|(rang, (id, _))| {
            let r = moteur::batiments_etat::regles_structure(d, &niveaux, rang);
            let source = if rang < n {
                moteur::registre::gare(rang)
            } else {
                moteur::registre::CAPITALE.to_string()
            };
            ChantierEtat {
                robots: res.robots_de(d, &id),
                etat_pct: etats.get(rang).map_or(100.0, |e| e.pct),
                plaques: plaques(&source),
                source,
                plaques_par_pct: r.plaques_par_pct,
                seule_pct_h: r.reparation_pct_h,
                robot_pct_h: c.robot_pct_h,
                reparateurs: flottes(&id),
                id,
            }
        })
        .collect();
    let r = &d.capitale.ateliers_capitale.reparation;
    liste.extend(moteur::infrastructures::attaquables(d).map(|m| {
        let id = moteur::infrastructures::cible(&m.id);
        ChantierEtat {
            robots: res.robots_de(d, &id),
            etat_pct: etats_infra.get(&m.id).copied().unwrap_or(100.0),
            plaques: plaques(moteur::registre::CAPITALE),
            source: moteur::registre::CAPITALE.to_string(),
            plaques_par_pct: r.plaques_par_pct,
            seule_pct_h: c.seule_pct_h(),
            robot_pct_h: c.robot_pct_h,
            reparateurs: flottes(&id),
            id,
        }
    }));
    // D1169 : les bastions (leurs robots, leur dépôt, leur état gardés dans la table bastions).
    let rf = moteur::batiments_etat::regles_front(d, &niveaux);
    let bastions: Vec<LigneBastion> = sqlx::query_as(
        "select bastion, robots, plaques, etat_pct, tombe_le from bastions where planete = $1 order by bastion",
    )
    .bind(&planete)
    .fetch_all(&mut *connexion)
    .await?;
    for (k, robots, plaques, etat_pct, tombe_le) in bastions {
        let Ok(k) = usize::try_from(k) else {
            continue;
        };
        let rb = rf.bastion(k);
        let id = format!("bastion:{k}");
        liste.push(ChantierEtat {
            robots: robots
                .and_then(|n| u32::try_from(n).ok())
                .unwrap_or(rb.chantier.robots_depart),
            etat_pct: if tombe_le.is_some() { 0.0 } else { etat_pct },
            plaques,
            source: format!("depot:{k}"),
            plaques_par_pct: rb.plaques_par_pct,
            seule_pct_h: rb.tenue_pct_h,
            robot_pct_h: rb.chantier.robot_pct_h,
            reparateurs: flottes(&id),
            id,
        });
    }
    Ok(Json(liste))
}
