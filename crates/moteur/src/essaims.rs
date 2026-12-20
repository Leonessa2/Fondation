//! Les Essaims d'une planète et la seule mauvaise fin (D847, Jonathan, 08/12 : « je valide pour plusieurs essaims par
//! planète, et colonisation seule bad end dans laquelle le joueur ne peut plus jouer et a perdu »).
//!
//! - Chaque planète a son Essaim. Une couvée appartient à un Essaim : celles de la carte et des nids à l'Essaim de la
//!   planète, celles d'une invasion à l'Essaim venu d'ailleurs. Deux couvées d'Essaims différents assez proches se
//!   combattent : chacune use l'autre ([`rivalite`]).
//! - Les structures d'État (Superviseurs, Métropoles, Capitale) ne sont jamais détruites : l'Essaim les **prend**. Une
//!   structure est menacée quand le bastion qui la garde (le plus proche) est infecté, ou quand une structure voisine est
//!   déjà prise (la contamination continue). Menacée assez longtemps, elle est prise : hors service. Dès que la menace
//!   cesse (bastion nettoyé, voisine reprise), elle est reprise ([`avancer_prises`]).
//! - **Colonisation totale** : tous les bastions infectés et toutes les structures prises. La planète est perdue : ses
//!   colons ne peuvent plus jouer, et son Essaim débarque sur les autres planètes ([`invasion`]).
//!
//! Le serveur tient tout cela pour la planète entière (comme les bastions) ; ce module n'a que le calcul. Les chiffres
//! sont dans le bloc `[essaims]` de `front.toml`. PROVISOIRE (Q-K117).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::{Donnees, Point};
use crate::front::EtatBastion;
use crate::superviseurs::structures;
use crate::trajets::distance;

/// Un Essaim (bloc `[[essaims.liste]]` de `front.toml`).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheEssaim {
    pub id: String,
    pub nom: String,
    /// Sa couleur sur la carte (couvées, structures prises).
    pub couleur: String,
    /// Sa planète d'origine.
    pub planete: String,
    /// D902 : ses reines (Couveuse), qui pondent les larves de cet Essaim.
    pub reine: String,
}

/// Les règles des Essaims (bloc `[essaims]` de `front.toml`). PROVISOIRE (Q-K117).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesEssaims {
    /// Deux couvées d'Essaims différents à moins de cette distance se combattent…
    pub rivalite_u: f64,
    /// … et chacune ôte tant de santé (sur 1) par heure à l'autre.
    pub rivalite_h: f64,
    /// Une structure menacée depuis tant de secondes (temps réel) est prise.
    #[ts(type = "number")]
    pub prise_s: i64,
    /// Une structure prise menace les structures à moins de cette distance.
    pub contagion_u: f64,
    /// Une planète perdue : son Essaim pose tant de couvées sur chacune des autres planètes…
    pub invasion_couvees: usize,
    /// … chacune à cette distance d'une couvée de l'Essaim local (elles se combattent d'emblée).
    pub invasion_ecart_u: f64,
    pub liste: Vec<FicheEssaim>,
    /// D1322 (lot L3) : une planète perdue, son Essaim emporte cette part de ses unités vers les autres planètes, et une
    /// reine par couvée d'invasion (au plus celles qu'il a) ; sans reine ni unité, pas d'invasion.
    #[serde(default = "moitie")]
    pub invasion_part: f64,
}

fn moitie() -> f64 {
    0.5
}

/// Le suivi d'une structure d'État par le serveur : menacée depuis, prise depuis.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SuiviStructure {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub menacee_depuis: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub prise_le: Option<i64>,
}

/// Une planète perdue : quand, et par quel Essaim.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlanetePerdue {
    pub planete: String,
    #[ts(type = "number")]
    pub perdue_le: i64,
    pub essaim: String,
}

/// L'Essaim né sur cette planète.
pub fn natif<'a>(d: &'a Donnees, planete: &str) -> Option<&'a FicheEssaim> {
    d.front.essaims.liste.iter().find(|e| e.planete == planete)
}

/// Un Essaim d'après son identifiant.
pub fn fiche<'a>(d: &'a Donnees, id: &str) -> Option<&'a FicheEssaim> {
    d.front.essaims.liste.iter().find(|e| e.id == id)
}

/// Le bastion qui garde un point : le plus proche (son rang, à partir de 0).
pub fn gardien(d: &Donnees, point: Point) -> Option<usize> {
    d.carte
        .bastions
        .iter()
        .enumerate()
        .min_by(|a, b| distance(a.1.point, point).total_cmp(&distance(b.1.point, point)))
        .map(|(rang, _)| rang)
}

/// Les structures d'État menacées (dans l'ordre de [`structures`]) : leur gardien est infecté (la source), ou une
/// structure prise, reliée à une source par une chaîne de structures prises à moins de `contagion_u` l'une de
/// l'autre, est à moins de `contagion_u`. Sans source, plus rien n'est menacé : tout se reprend.
pub fn menacees(
    d: &Donnees,
    bastions: &BTreeMap<usize, EtatBastion>,
    suivis: &BTreeMap<String, SuiviStructure>,
) -> Vec<bool> {
    let r = &d.front.essaims;
    let liste = structures(d);
    let source: Vec<bool> = liste
        .iter()
        .map(|(_, point)| {
            gardien(d, *point)
                .and_then(|rang| bastions.get(&rang))
                .is_some_and(EtatBastion::infecte)
        })
        .collect();
    let prise: Vec<bool> = liste
        .iter()
        .map(|(id, _)| suivis.get(id).is_some_and(|s| s.prise_le.is_some()))
        .collect();
    let proches = |i: usize, j: usize| i != j && distance(liste[i].1, liste[j].1) <= r.contagion_u;
    // Les structures prises reliées à une source, de proche en proche.
    let mut reliee: Vec<bool> = (0..liste.len()).map(|i| prise[i] && source[i]).collect();
    let mut file: Vec<usize> = (0..liste.len()).filter(|&i| reliee[i]).collect();
    while let Some(i) = file.pop() {
        for j in 0..liste.len() {
            if prise[j] && !reliee[j] && proches(i, j) {
                reliee[j] = true;
                file.push(j);
            }
        }
    }
    (0..liste.len())
        .map(|i| source[i] || (0..liste.len()).any(|j| reliee[j] && proches(i, j)))
        .collect()
}

/// Avance la menace et les prises jusqu'à `instant` ; renvoie les structures prises et reprises à ce passage.
pub fn avancer_prises(
    d: &Donnees,
    bastions: &BTreeMap<usize, EtatBastion>,
    suivis: &mut BTreeMap<String, SuiviStructure>,
    instant: i64,
) -> (Vec<String>, Vec<String>) {
    let r = &d.front.essaims;
    let menace = menacees(d, bastions, suivis);
    let (mut prises, mut reprises) = (Vec::new(), Vec::new());
    for ((id, _), menacee) in structures(d).into_iter().zip(menace) {
        let s = suivis.entry(id.clone()).or_default();
        if menacee {
            let depuis = *s.menacee_depuis.get_or_insert(instant);
            if s.prise_le.is_none() && instant - depuis >= r.prise_s {
                s.prise_le = Some(depuis + r.prise_s);
                prises.push(id);
            }
        } else {
            if s.prise_le.is_some() {
                reprises.push(id);
            }
            *s = SuiviStructure::default();
        }
    }
    suivis.retain(|_, s| *s != SuiviStructure::default());
    (prises, reprises)
}

/// Les structures prises.
pub fn prises(suivis: &BTreeMap<String, SuiviStructure>) -> BTreeSet<String> {
    suivis
        .iter()
        .filter(|(_, s)| s.prise_le.is_some())
        .map(|(id, _)| id.clone())
        .collect()
}

/// Colonisation totale : la planète a des bastions, tous infectés, et toutes ses structures d'État sont prises.
pub fn colonisee(
    d: &Donnees,
    bastions: &BTreeMap<usize, EtatBastion>,
    suivis: &BTreeMap<String, SuiviStructure>,
) -> bool {
    !d.carte.bastions.is_empty()
        && (0..d.carte.bastions.len())
            .all(|rang| bastions.get(&rang).is_some_and(EtatBastion::infecte))
        && structures(d)
            .iter()
            .all(|(id, _)| suivis.get(id).is_some_and(|s| s.prise_le.is_some()))
}

/// Une couvée vue par la rivalité : son rang, sa place, son Essaim.
#[derive(Debug, Clone)]
pub struct CouveeEssaim {
    pub ruche: usize,
    pub point: Point,
    pub essaim: String,
}

/// La santé (sur 1) que chaque couvée perd en `duree_s` secondes, usée par les couvées des autres Essaims assez
/// proches. Une couvée seule de son Essaim, ou entourée des siennes, ne perd rien.
pub fn rivalite(d: &Donnees, couvees: &[CouveeEssaim], duree_s: i64) -> BTreeMap<usize, f64> {
    let r = &d.front.essaims;
    let mut usure = BTreeMap::new();
    if duree_s <= 0 {
        return usure;
    }
    let heures = duree_s as f64 / 3600.0;
    for a in couvees {
        let ennemies = couvees
            .iter()
            .filter(|b| b.essaim != a.essaim && distance(a.point, b.point) <= r.rivalite_u)
            .count();
        if ennemies > 0 {
            usure.insert(a.ruche, r.rivalite_h * heures * ennemies as f64);
        }
    }
    usure
}

/// Le premier rang des couvées d'invasion sur une planète : après les ruches de la carte et celles des nids
/// (`ruche_du_nid` prend moins d'un million de rangs).
pub fn rang_invasion(d_cible: &Donnees, essaim: usize, k: usize) -> usize {
    d_cible.carte.ruches.len() + 1_000_000 + essaim * 1_000 + k
}

/// Où débarque un Essaim venu d'ailleurs sur la planète `d_cible` : `invasion_couvees` places, chacune à
/// `invasion_ecart_u` d'une ruche de la carte, réparties sur toute la carte (le même résultat pour tous).
pub fn invasion(d_cible: &Donnees, regles: &ReglesEssaims) -> Vec<Point> {
    let ruches = &d_cible.carte.ruches;
    let n = regles.invasion_couvees.min(ruches.len());
    (0..n)
        .map(|k| {
            let p = ruches[k * ruches.len() / n.max(1)];
            [p[0] + regles.invasion_ecart_u, p[1]]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::{donnees_de, PLANETES_OUVERTES};

    fn bastions_sains(d: &Donnees) -> BTreeMap<usize, EtatBastion> {
        (0..d.carte.bastions.len())
            .map(|rang| (rang, EtatBastion::neuf(&d.front, 0)))
            .collect()
    }

    fn tomber(b: &mut EtatBastion) {
        b.etat_pct = 0.0;
        b.tombe_le = Some(0);
    }

    #[test]
    fn chaque_planete_a_son_essaim() {
        for planete in PLANETES_OUVERTES {
            let d = donnees_de(planete);
            assert!(natif(d, planete).is_some(), "{planete} sans Essaim");
        }
    }

    #[test]
    fn rien_n_est_menace_tant_que_les_bastions_tiennent() {
        for planete in PLANETES_OUVERTES {
            let d = donnees_de(planete);
            let mut suivis = BTreeMap::new();
            let (prises, _) = avancer_prises(d, &bastions_sains(d), &mut suivis, 10_000_000);
            assert!(
                prises.is_empty() && suivis.is_empty(),
                "{planete} : {prises:?}"
            );
        }
    }

    #[test]
    fn un_gardien_tombe_la_structure_est_prise_puis_reprise() {
        let d = donnees_de("teide");
        if d.carte.bastions.is_empty() {
            return;
        }
        let r = &d.front.essaims;
        let (id, point) = structures(d)[0].clone();
        let garde = gardien(d, point).unwrap();
        let mut bastions = bastions_sains(d);
        tomber(bastions.get_mut(&garde).unwrap());
        let mut suivis = BTreeMap::new();
        let (prises, _) = avancer_prises(d, &bastions, &mut suivis, 1_000);
        assert!(prises.is_empty(), "pas avant le délai");
        assert_eq!(suivis[&id].menacee_depuis, Some(1_000));
        let (prises, _) = avancer_prises(d, &bastions, &mut suivis, 1_000 + r.prise_s);
        assert!(prises.contains(&id));
        assert!(self::prises(&suivis).contains(&id));
        // Nettoyé : la menace cesse, la structure est reprise (sauf si une voisine prise la menace encore).
        bastions.get_mut(&garde).unwrap().nettoye_le = Some(2_000);
        let mut repris = false;
        for t in 0..structures(d).len() as i64 + 2 {
            let (_, reprises) =
                avancer_prises(d, &bastions, &mut suivis, 10_000 + r.prise_s * (t + 2));
            repris |= reprises.contains(&id);
        }
        assert!(repris && suivis.is_empty(), "{suivis:?}");
    }

    #[test]
    fn tout_tombe_la_planete_est_colonisee() {
        let d = donnees_de("teide");
        if d.carte.bastions.is_empty() {
            return;
        }
        let r = &d.front.essaims;
        let mut bastions = bastions_sains(d);
        for b in bastions.values_mut() {
            tomber(b);
        }
        let mut suivis = BTreeMap::new();
        assert!(!colonisee(d, &bastions, &suivis));
        // La contamination gagne de proche en proche ; à chaque passage, ce qui est menacé depuis assez longtemps tombe.
        let mut t = 0;
        for _ in 0..(structures(d).len() * 2 + 2) {
            avancer_prises(d, &bastions, &mut suivis, t);
            t += r.prise_s;
        }
        assert!(
            colonisee(d, &bastions, &suivis),
            "{} prises sur {}",
            prises(&suivis).len(),
            structures(d).len()
        );
    }

    #[test]
    fn deux_essaims_proches_s_usent() {
        let d = donnees_de("teide");
        let r = &d.front.essaims;
        let a = CouveeEssaim {
            ruche: 0,
            point: [0.0, 0.0],
            essaim: "a".into(),
        };
        let b = CouveeEssaim {
            ruche: 1,
            point: [r.rivalite_u / 2.0, 0.0],
            essaim: "b".into(),
        };
        let c = CouveeEssaim {
            ruche: 2,
            point: [r.rivalite_u * 3.0, 0.0],
            essaim: "b".into(),
        };
        let usure = rivalite(d, &[a, b, c], 3600);
        assert!((usure[&0] - r.rivalite_h).abs() < 1e-9);
        assert!((usure[&1] - r.rivalite_h).abs() < 1e-9);
        assert!(!usure.contains_key(&2), "trop loin");
    }

    #[test]
    fn une_invasion_debarque_pres_des_couvees_locales() {
        for planete in PLANETES_OUVERTES {
            let d = donnees_de(planete);
            let points = invasion(d, &d.front.essaims);
            assert_eq!(
                points.len(),
                d.front.essaims.invasion_couvees.min(d.carte.ruches.len())
            );
            for p in points {
                let proche = d
                    .carte
                    .ruches
                    .iter()
                    .map(|&q| distance(p, q))
                    .fold(f64::INFINITY, f64::min);
                assert!(
                    proche <= d.front.essaims.rivalite_u,
                    "{planete} : invasion trop loin"
                );
            }
        }
    }
}
