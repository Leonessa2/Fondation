//! D1860 (Preda, 25/12 : « poursuit le développement » du Logistic) : les convois de l'État en panne.
//!
//! Le dépannage (D1814) attendait qu'un voisin appelle. Une à deux fois par jour, un convoi routier des Métropoles tombe en panne
//! sur sa route, pas trop loin de la colonie du Logistic : lui seul reçoit l'appel. Une de ses flottes y porte les plaques et le
//! carburant qu'il lui faut, et l'État paie au tarif du dépannage. Le convoi ne repart qu'entier : rien ne se fait à moitié.
//!
//! Tout se déduit de la base et de l'heure : rien à tenir, sauf les convois déjà repartis. PROVISOIRE (Q-K364) : les chiffres de
//! `metiers.toml [logistic.pannes]`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::depannages::{BesoinsDepannage, Depannage, CARBURANT, PLAQUE};
use crate::donnees::{Donnees, Point};
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::flottes::tirage;
use crate::marees::{Maree, Terrain};
use crate::metiers::est;
use crate::trajets;
use crate::types::{IdBatiment, Ligue};

/// Combien d'endroits on essaie avant de renoncer au convoi.
const ESSAIS: usize = 24;

/// `metiers.toml [logistic.pannes]`.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesPannes {
    /// Une panne par période ; l'appel dure moins qu'elle.
    #[ts(type = "number")]
    pub periode_s: i64,
    #[ts(type = "number")]
    pub duree_s: i64,
    /// Au plus loin de la colonie (unités de carte).
    pub portee_u: f64,
    /// Ce qu'il lui faut varie de tant de part et d'autre (%).
    pub ecart_pct: f64,
    /// Un véhicule du convoi porte au plus tant de points de dégâts.
    pub points_par_vehicule: f64,
    pub palier: Vec<PalierPannes>,
}

/// Ce qu'il faut à un convoi, selon le niveau de la Gare du Logistic.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct PalierPannes {
    pub niveau: u32,
    pub points: f64,
    pub carburant_kg: f64,
}

/// Un convoi de l'État en panne.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ConvoiEnPanne {
    #[ts(type = "number")]
    pub id: i64,
    /// Les Métropoles qu'il relie.
    pub de: String,
    pub vers: String,
    #[ts(type = "[number, number]")]
    pub point: Point,
    #[ts(type = "number")]
    pub fin: i64,
    pub vehicules: usize,
    pub besoins: BesoinsDepannage,
}

impl ConvoiEnPanne {
    /// Son nom, là où un dépannage porte celui d'une base : « convoi:port_selene:val_nadir ».
    pub fn nom(&self) -> String {
        format!("convoi:{}:{}", self.de, self.vers)
    }
}

/// Les convois en panne qu'un Logistic voit à cet instant.
pub fn actifs(d: &Donnees, etat: &EtatBase, instant: i64) -> Vec<ConvoiEnPanne> {
    let r = &d.metiers.logistic.pannes;
    if etat.tutoriel < TUTO_LIBRE || !est(etat, Ligue::Logistic) || r.periode_s <= 0 {
        return Vec::new();
    }
    let k = instant.div_euclid(r.periode_s);
    [k - 1, k]
        .into_iter()
        .filter(|id| !etat.pannes_faites.contains(id))
        .filter_map(|id| convoi(d, etat, id))
        .filter(|c| c.fin - r.duree_s <= instant && instant < c.fin)
        .collect()
}

/// Le convoi de la période `id`, tiré de la place de la base : le même à chaque regard.
fn convoi(d: &Donnees, etat: &EtatBase, id: i64) -> Option<ConvoiEnPanne> {
    let r = &d.metiers.logistic.pannes;
    let base = etat.position(d);
    let cle = format!("panne:{:.0}:{:.0}", base[0], base[1]);
    let tire = |n: usize| tirage(id, &cle, n) / 100.0;
    let debut = id * r.periode_s + (tire(0) * (r.periode_s - r.duree_s).max(0) as f64) as i64;
    let fin = debut + r.duree_s;
    let villes: Vec<(&String, Point)> = d.carte.villes.iter().map(|(v, p)| (v, *p)).collect();
    let n = villes.len();
    if n < 2 {
        return None;
    }
    // Une flotte au sol doit pouvoir y aller tant que dure l'appel, à toute marée.
    let terre = |p: Point| {
        [debut, fin - 1].iter().all(|&t| {
            Maree::TOUTES.iter().all(|&maree| {
                let terrain = Terrain {
                    planete: d.rang_planete(),
                    saison: crate::saisons::saison(t),
                    maree,
                    barrages: 0,
                };
                trajets::praticable(p, terrain) && trajets::atteignable(base, p, terrain)
            })
        })
    };
    // Sur la ligne droite entre deux Métropoles : le premier endroit assez proche, sinon le plus proche.
    let mut choisi: Option<(f64, usize, usize, Point)> = None;
    for e in 0..ESSAIS {
        let i = ((tire(1 + 3 * e) * n as f64) as usize).min(n - 1);
        let j = (i + 1 + ((tire(2 + 3 * e) * (n - 1) as f64) as usize).min(n - 2)) % n;
        let (a, b) = (villes[i].1, villes[j].1);
        let part = 0.1 + 0.8 * tire(3 + 3 * e);
        let vers = trajets::ecart(a, b);
        let p = trajets::ramener([a[0] + vers[0] * part, a[1] + vers[1] * part]);
        let loin = trajets::distance(base, p);
        if choisi.is_some_and(|c| c.0 <= loin) || !terre(p) {
            continue;
        }
        choisi = Some((loin, i, j, p));
        if loin <= r.portee_u {
            break;
        }
    }
    let (_, i, j, point) = choisi?;
    let niveau = etat.niveau(IdBatiment::Gare).max(1);
    let palier = r
        .palier
        .iter()
        .rev()
        .find(|p| p.niveau <= niveau)
        .or(r.palier.first())?;
    let autour = |n: usize| 1.0 + (tire(n) * 2.0 - 1.0) * r.ecart_pct / 100.0;
    let points = (palier.points * autour(100) / 10.0).round() * 10.0;
    let carburant = (palier.carburant_kg * autour(101) / 50.0).round() * 50.0;
    let tarif = &d.metiers.logistic.depannage;
    Some(ConvoiEnPanne {
        id,
        de: villes[i].0.clone(),
        vers: villes[j].0.clone(),
        point,
        fin,
        vehicules: (points / r.points_par_vehicule.max(1.0)).ceil().max(1.0) as usize,
        besoins: BesoinsDepannage {
            points,
            carburant,
            munitions: Default::default(),
            tx: crate::depannages::prix(tarif, points, carburant, 0.0),
        },
    })
}

/// `Action::DepannerConvoi` : la flotte, arrêtée à côté, remet le convoi en route avec ce qu'elle porte ; l'État paie.
pub fn depanner(
    d: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    id: i64,
    instant: i64,
) -> Result<(), Refus> {
    if !est(etat, Ligue::Logistic) {
        return Err(Refus::LigueRequise);
    }
    let c = actifs(d, etat, instant)
        .into_iter()
        .find(|c| c.id == id)
        .ok_or(Refus::DepannageFini)?;
    let flotte = crate::actions::flotte_arretee(etat, numero)?;
    if !flotte.est_a(d, c.point) {
        return Err(Refus::PasSurPlace);
    }
    let plaques = (c.besoins.points / d.metiers.logistic.depannage.points_par_plaque - 1e-9).ceil();
    let porte = |objet: &str| flotte.soute.get(objet).copied().unwrap_or(0.0) + 1e-6;
    if porte(PLAQUE) < plaques || porte(CARBURANT) < c.besoins.carburant {
        return Err(Refus::ConvoiIncomplet);
    }
    crate::depannages::prendre(&mut flotte.soute, PLAQUE, plaques);
    crate::depannages::prendre(&mut flotte.soute, CARBURANT, c.besoins.carburant);
    crate::tresor::devoir(etat, "depannage", c.besoins.tx);
    // Seules la période en cours et celle d'avant se regardent.
    let k = instant.div_euclid(d.metiers.logistic.pannes.periode_s);
    etat.pannes_faites.retain(|&p| p >= k - 1);
    etat.pannes_faites.push(id);
    let note = crate::journal::Evenement::DepannageMene {
        flotte: numero,
        base: c.nom(),
        fait: Depannage {
            points: c.besoins.points,
            plaques,
            carburant: c.besoins.carburant,
            munitions: Default::default(),
            tx: c.besoins.tx,
        },
    };
    crate::journal::noter(etat, instant, note);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees_de;
    use crate::flottes::{Flotte, Vaisseau};

    const T0: i64 = 1_800_000_000;

    fn logistic(planete: &str) -> (&'static Donnees, EtatBase) {
        let d = donnees_de(planete);
        let mut etat = EtatBase::neuve(T0);
        etat.planete = planete.to_string();
        etat.tutoriel = TUTO_LIBRE;
        etat.ligue = Some(Ligue::Logistic);
        (d, etat)
    }

    /// Presque toujours un appel, un ou deux par jour, assez près, toujours sur la terre ferme.
    #[test]
    fn un_a_deux_convois_par_jour() {
        for planete in ["teide", "aliare", "celean"] {
            let (d, etat) = logistic(planete);
            let r = &d.metiers.logistic.pannes;
            let mut vus = std::collections::BTreeMap::new();
            for h in 0..24 * 10 {
                for c in actifs(d, &etat, T0 + h * 3_600) {
                    vus.insert(c.id, c);
                }
            }
            let voulus = 10.0 * 86_400.0 / r.periode_s as f64;
            assert!(vus.len() as f64 >= voulus * 0.8, "{planete} {}", vus.len());
            assert!(vus.len() as f64 <= voulus + 2.0, "{planete} {}", vus.len());
            let proches = vus
                .values()
                .filter(|c| trajets::distance(etat.position(d), c.point) <= r.portee_u)
                .count();
            assert!(proches * 2 >= vus.len(), "{planete} {proches}");
            for c in vus.values() {
                assert!(c.de != c.vers && c.vehicules >= 1 && c.besoins.tx > 0);
            }
        }
    }

    /// Il paie une fois, et seulement s'il repart entier ; le Logistic y gagne, même en achetant ses plaques.
    #[test]
    fn un_convoi_repart_entier_et_paie_une_fois() {
        let (d, mut etat) = logistic("teide");
        let t = (0..48)
            .map(|h| T0 + h * 3_600)
            .find(|&t| !actifs(d, &etat, t).is_empty())
            .unwrap();
        let c = actifs(d, &etat, t).remove(0);
        let mut f = Flotte::vide(c.point);
        f.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        etat.flottes = vec![f];
        assert_eq!(
            depanner(d, &mut etat, 0, c.id, t),
            Err(Refus::ConvoiIncomplet)
        );
        let plaques = (c.besoins.points / 30.0).ceil();
        etat.flottes[0].soute.insert(PLAQUE.into(), plaques);
        etat.flottes[0]
            .soute
            .insert(CARBURANT.into(), c.besoins.carburant);
        let avant = etat.tx;
        depanner(d, &mut etat, 0, c.id, t).unwrap();
        crate::tresor::tout_regler(&mut etat);
        assert_eq!(etat.tx - avant, c.besoins.tx);
        assert!(etat.flottes[0].soute.is_empty());
        let cout = plaques * crate::front::prix(d, PLAQUE)
            + c.besoins.carburant * crate::front::prix(d, CARBURANT);
        assert!(c.besoins.tx as f64 > cout * 1.1, "{} {cout}", c.besoins.tx);
        assert_eq!(
            depanner(d, &mut etat, 0, c.id, t),
            Err(Refus::DepannageFini)
        );
    }

    #[test]
    fn les_autres_ligues_ne_les_voient_pas() {
        let (d, mut etat) = logistic("teide");
        etat.ligue = Some(Ligue::Support);
        assert!((0..48).all(|h| actifs(d, &etat, T0 + h * 3_600).is_empty()));
    }
}
