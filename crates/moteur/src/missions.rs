//! D1364 : les courses de Preum's se jouent près de chez soi. Un bout de course peut être « la Métropole la plus proche »
//! ou « le Superviseur le plus proche » de la base : avant, tous les colons partaient des mêmes lieux, à onze minutes de
//! route en médiane pour la première course. Les lieux ne dépendent que de l'emplacement : ils ne bougent pas en route.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::{Donnees, Mission, Point};
use crate::etat::EtatBase;
use crate::trajets::distance;

/// Un bout de course, choisi pour chaque base.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum LieuCourse {
    /// La Métropole la plus proche de la base.
    Ville,
    /// Le Superviseur le plus proche de la base.
    Superviseur,
    /// Le Superviseur voisin de celui-là.
    SuperviseurVoisin,
    Capitale,
}

/// Les points de `lieux`, du plus proche au plus loin de `de`.
fn par_distance(de: Point, lieux: impl Iterator<Item = Point>) -> Vec<Point> {
    let mut tries: Vec<Point> = lieux.collect();
    tries.sort_by(|a, b| distance(de, *a).total_cmp(&distance(de, *b)));
    tries
}

fn lieu(d: &Donnees, base: Point, l: LieuCourse) -> Point {
    let superviseur = || {
        par_distance(base, d.carte.superviseurs.iter().copied())
            .first()
            .copied()
            .unwrap_or(d.carte.capitale)
    };
    match l {
        LieuCourse::Ville => par_distance(base, d.carte.villes.values().copied())
            .first()
            .copied()
            .unwrap_or(d.carte.capitale),
        LieuCourse::Superviseur => superviseur(),
        LieuCourse::SuperviseurVoisin => {
            let premier = superviseur();
            par_distance(premier, d.carte.superviseurs.iter().copied())
                .get(1)
                .copied()
                .unwrap_or(premier)
        }
        LieuCourse::Capitale => d.carte.capitale,
    }
}

/// La mission, ses deux bouts choisis pour cette base. Rien pour une dose de toxine sans nid où la porter (D1588).
pub fn situer(d: &Donnees, etat: &EtatBase, mission: &Mission, instant: i64) -> Option<Mission> {
    let base = etat.position(d);
    let mut m = mission.clone();
    if let Some(l) = m.de {
        m.retrait = lieu(d, base, l);
    }
    if let Some(l) = m.vers {
        m.livraison = lieu(d, base, l);
    }
    if let Some(dose) = &m.toxine {
        let ruche = crate::toxine::nid(d, etat, dose, instant)?;
        m.livraison = crate::combat::lieu_ruche(d, etat, ruche)?;
    }
    Some(m)
}

/// La mission `id`, située pour cette base.
pub fn trouver(d: &Donnees, etat: &EtatBase, id: &str, instant: i64) -> Option<Mission> {
    d.mission(id).and_then(|m| situer(d, etat, m, instant))
}

/// Toutes les missions, situées pour cette base : celles qu'on peut jouer d'abord, la plus proche en tête. De la quête de la
/// toxine, la dose du moment seulement (et celle qu'une flotte porte).
pub fn toutes(d: &Donnees, etat: &EtatBase, instant: i64) -> Vec<Mission> {
    let base = etat.position(d);
    let du_moment = (etat.tutoriel >= crate::etat::TUTO_LIBRE)
        .then(|| crate::toxine::du_moment(d, etat).map(|m| m.id.as_str()))
        .flatten();
    let portee = |m: &Mission| {
        etat.flottes
            .iter()
            .any(|f| f.mission.as_ref() == Some(&m.id))
    };
    let mut toutes: Vec<Mission> = d
        .missions
        .missions
        .iter()
        .filter(|m| m.toxine.is_none() || du_moment == Some(m.id.as_str()) || portee(m))
        .filter_map(|m| situer(d, etat, m, instant))
        .collect();
    toutes.sort_by(|a, b| {
        let cle = |m: &Mission| {
            (
                m.niveau > d.missions.niveau_jouable,
                distance(base, m.retrait) + distance(m.retrait, m.livraison),
            )
        };
        let (a, b) = (cle(a), cle(b));
        a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))
    });
    toutes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{jouer_avec, prise_en_main_jouee, Action};

    /// D1364 : depuis chacun des 80 emplacements des trois planètes, chaque course a une route, tient dans la soute du Fox,
    /// et la première est à moins de six minutes de la base.
    #[test]
    fn les_courses_sont_a_portee_de_chaque_base() {
        for planete in crate::donnees::PLANETES_OUVERTES {
            let d = crate::donnees::donnees_de(planete);
            let (mut depart, t) = prise_en_main_jouee(planete, 1_797_206_400).unwrap();
            jouer_avec(d, &mut depart, &Action::PasserTutoriel, t).unwrap();
            for e in &d.carte.emplacements {
                let mut etat = depart.clone();
                etat.emplacement = e.lieu;
                let toutes = toutes(d, &etat, t);
                let faciles: Vec<&Mission> = toutes
                    .iter()
                    .filter(|m| m.de.is_some() && m.toxine.is_none())
                    .collect();
                assert_eq!(faciles.len(), 6);
                let mut premiere = i64::MAX;
                for m in faciles {
                    assert!(m.poids_kg <= 400.0 && m.retrait != m.livraison, "{}", m.id);
                    for (de, vers) in [(e.point, m.retrait), (m.retrait, m.livraison)] {
                        etat.flottes[0].position = de;
                        let route = crate::flottes::trajet_ou_refus(d, &etat, 0, vers, t)
                            .unwrap_or_else(|r| panic!("{planete} {} {} : {r:?}", e.lieu, m.id));
                        if de == e.point {
                            premiere = premiere.min(route.arrivee - t);
                        }
                    }
                }
                assert!(premiere < 360, "{planete} {} : {premiere} s", e.lieu);
            }
        }
    }
}
