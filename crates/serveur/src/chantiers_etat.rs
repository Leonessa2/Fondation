//! D1167 (Preda, 17/12 : « les infrastructures, Superviseurs, bastions, Métropoles, Capitale ont un bâtiment Chantier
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
    /// D1301 : son Dépôt (les robots qu'il garde sans les installer) et qui le gère (les bastions : leur page).
    pub gestion: moteur::gestion_structures::GestionStructure,
    /// D1304 : le stock d'une ville (son Dépôt, et sa Cuve pour les liquides) : objet → quantité ; vide pour les autres.
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    #[ts(as = "Option<std::collections::BTreeMap<String, f64>>", optional)]
    pub stock: std::collections::BTreeMap<String, f64>,
    /// D1305 : ce qui est en route vers une Métropole (train puis convoi), objet → quantité.
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    #[ts(as = "Option<std::collections::BTreeMap<String, f64>>", optional)]
    pub en_route: std::collections::BTreeMap<String, f64>,
    /// D1305 : ce que tiennent son Dépôt (objets) et sa Cuve (liquides), en kg (une Métropole ; 0 ailleurs).
    #[serde(skip_serializing_if = "est_nul")]
    #[ts(as = "Option<f64>", optional)]
    pub capacite_depot_kg: f64,
    #[serde(skip_serializing_if = "est_nul")]
    #[ts(as = "Option<f64>", optional)]
    pub capacite_cuve_kg: f64,
}

fn est_nul(x: &f64) -> bool {
    *x <= 0.0
}

/// D1304 : ce que garde le stock d'État d'un lieu (les quantités non nulles).
fn stock_de(
    res: &moteur::trains_etat::ReseauEtat,
    lieu: &str,
) -> std::collections::BTreeMap<String, f64> {
    res.stocks
        .get(lieu)
        .map(|s| {
            s.iter()
                .filter(|(_, q)| **q > 1e-6)
                .map(|(o, q)| (o.clone(), *q))
                .collect()
        })
        .unwrap_or_default()
}

/// D1170 : l'état (en %) de chaque structure d'État de la planète, pour une action de réparation : Superviseurs,
/// Métropoles, Capitale, infrastructures (`infra:<id>`) et bastions debout (`bastion:3`).
pub(crate) async fn etats(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    t: i64,
) -> Resultat<std::collections::BTreeMap<String, f64>> {
    let d = donnees_de(planete);
    let mut liste = std::collections::BTreeMap::new();
    let etats = crate::superviseurs::etats(&mut *connexion, planete, t).await?;
    for (rang, (id, _)) in moteur::superviseurs::structures(d).into_iter().enumerate() {
        liste.insert(id, etats.get(rang).map_or(100.0, |e| e.pct));
    }
    for (id, pct) in crate::infrastructures::etats(&mut *connexion, planete, t).await? {
        liste.insert(moteur::infrastructures::cible(&id), pct);
    }
    let bastions: Vec<(i32, f64)> = sqlx::query_as(
        "select bastion, etat_pct from bastions where planete = $1 and tombe_le is null",
    )
    .bind(planete)
    .fetch_all(&mut *connexion)
    .await?;
    for (k, pct) in bastions {
        liste.insert(format!("bastion:{k}"), pct);
    }
    Ok(liste)
}

/// D1170 : les flottes mises au Chantier par le colon (après son action) : ajoutées aux flottes de Réparateurs de la
/// planète ; celles qu'il rappelle s'arrêtent, et ce qui reste dans leur soute lui revient.
pub(crate) async fn engager(
    connexion: &mut sqlx::PgConnection,
    planete: &str,
    (compte, base_id, nom): (uuid::Uuid, uuid::Uuid, &str),
    base: &mut moteur::etat::EtatBase,
    instant: i64,
) -> Resultat<()> {
    let engagements = std::mem::take(&mut base.engagements_chantier);
    let rappels = std::mem::take(&mut base.rappels_chantier);
    if engagements.is_empty() && rappels.is_empty() {
        return Ok(());
    }
    let d = donnees_de(planete);
    let mut res = crate::trains_etat::lire(&mut *connexion, planete, instant, true).await?;
    let colon = moteur::registre::colon(&base_id.to_string());
    let mut lignes = Vec::new();
    let ligne =
        |objet: &str, q: f64, de: String, vers: String, cause| moteur::trains_etat::Inscription {
            instant,
            mouvement: moteur::registre::Mouvement::new(objet, q, de, vers, cause),
        };
    for e in engagements {
        res.prochain_id += 1;
        let f = moteur::reparateurs_etat::FlotteReparatrice {
            id: res.prochain_id,
            cible: e.cible.clone(),
            vaisseaux: e.vaisseaux,
            plaques: e.plaques,
            carburant_kg: e.carburant_kg,
            part_le: instant,
            arrive_le: instant,
            travail_le: instant,
            repart_le: None,
            rentre_le: None,
            posees: 0.0,
            colon: Some(moteur::reparateurs_etat::ColonReparateur {
                compte: compte.to_string(),
                base: base_id.to_string(),
                nom: nom.to_string(),
                flotte: e.flotte,
                carburant: e.carburant.clone(),
            }),
        };
        for (objet, q) in [
            ("plaque", e.plaques),
            (e.carburant.as_str(), e.carburant_kg),
        ] {
            if q > 1e-9 {
                lignes.push(ligne(
                    objet,
                    q,
                    colon.clone(),
                    f.lieu(),
                    moteur::registre::Cause::Chargement,
                ));
            }
        }
        res.reparateurs.push(f);
    }
    for n in rappels {
        let mien = |f: &moteur::reparateurs_etat::FlotteReparatrice| {
            f.colon
                .as_ref()
                .is_some_and(|c| c.compte == compte.to_string() && c.flotte == n)
        };
        let mut bilan = moteur::trains_etat::Bilan::default();
        for f in res.reparateurs.iter_mut().filter(|f| mien(f)) {
            moteur::reparateurs_etat::rappeler(d, f, instant, &mut bilan);
        }
        lignes.extend(bilan.registre);
    }
    lignes.extend(rendre(&mut res, compte, base, instant));
    crate::trains_etat::inscrire(&mut *connexion, planete, &lignes).await?;
    crate::trains_etat::ecrire(&mut *connexion, planete, &res).await?;
    Ok(())
}

/// D1170 : les flottes du colon revenues du Chantier (réparation finie, soute vide, rappelées) : ce qui reste dans leur
/// soute lui revient, elles peuvent repartir.
pub(crate) fn rendre(
    res: &mut moteur::trains_etat::ReseauEtat,
    compte: uuid::Uuid,
    base: &mut moteur::etat::EtatBase,
    instant: i64,
) -> Vec<moteur::trains_etat::Inscription> {
    let (finies, restent): (Vec<_>, Vec<_>) = std::mem::take(&mut res.reparateurs)
        .into_iter()
        .partition(|f| {
            f.repart_le.is_some()
                && f.colon
                    .as_ref()
                    .is_some_and(|c| c.compte == compte.to_string())
        });
    res.reparateurs = restent;
    let mut lignes = Vec::new();
    for f in finies {
        moteur::reparateurs_etat::restituer(base, &f, instant);
        let (carburant, colon) = f.colon.as_ref().map_or_else(
            || ("carburant".to_string(), String::new()),
            |c| (c.carburant.clone(), moteur::registre::colon(&c.base)),
        );
        for (objet, q) in [("plaque", f.plaques), (carburant.as_str(), f.carburant_kg)] {
            if q > 1e-9 {
                lignes.push(moteur::trains_etat::Inscription {
                    instant,
                    mouvement: moteur::registre::Mouvement::new(
                        objet,
                        q,
                        f.lieu(),
                        colon.clone(),
                        moteur::registre::Cause::Dechargement,
                    ),
                });
            }
        }
    }
    lignes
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
    // D1170 : le compte et la base d'un colon ne se montrent pas.
    let flottes = |id: &str| -> Vec<moteur::reparateurs_etat::FlotteReparatrice> {
        res.reparateurs
            .iter()
            .filter(|f| f.cible == id)
            .cloned()
            .map(|mut f| {
                if let Some(c) = f.colon.as_mut() {
                    c.compte.clear();
                    c.base.clear();
                }
                f
            })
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
                gestion: res.gestion(&id),
                stock: if moteur::gestion_structures::est_ville(&id) {
                    stock_de(&res, &id)
                } else {
                    Default::default()
                },
                en_route: res.en_route_vers(&id),
                capacite_depot_kg: if id.starts_with("metropole:") {
                    moteur::gestion_structures::capacites_ville(d, &niveaux, &id).0
                } else {
                    0.0
                },
                capacite_cuve_kg: if id.starts_with("metropole:") {
                    moteur::gestion_structures::capacites_ville(d, &niveaux, &id).1
                } else {
                    0.0
                },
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
            gestion: res.gestion(&id),
            stock: Default::default(),
            en_route: Default::default(),
            capacite_depot_kg: 0.0,
            capacite_cuve_kg: 0.0,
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
            gestion: Default::default(),
            stock: Default::default(),
            en_route: Default::default(),
            capacite_depot_kg: 0.0,
            capacite_cuve_kg: 0.0,
            id,
        });
    }
    Ok(Json(liste))
}
