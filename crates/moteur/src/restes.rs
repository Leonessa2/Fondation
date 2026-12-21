//! D1426 (Preda, 21/12 : « une horde tuée laisse de la biomasse ; une flotte qui attaque notre colonie et qui subit des
//! dégâts donne des débris métalliques à la base ») : ce qu'un combat laisse au vainqueur.
//! - Chaque unité de l'Essaim tuée en route ou devant la base laisse sa biomasse, selon sa classe : dans la soute de la
//!   flotte, ou à l'Entrepôt de la base.
//! - Chaque point d'état perdu par un véhicule qui raide une base y laisse des débris de fer et de cuivre, selon la masse
//!   du véhicule : à l'Entrepôt de la base attaquée.
//!
//! Ce qui ne tient pas dans la place libre est perdu.

use std::collections::BTreeMap;

use crate::combat::{Camp, Combat};
use crate::donnees::Donnees;
use crate::etat::EtatBase;
use crate::flottes::{Flotte, Vaisseau};
use crate::types::IdBatiment;

pub const BIOMASSE: &str = "biomasse";

/// La biomasse des unités de l'Essaim de ce camp, tombées pendant le combat (kg entiers).
pub fn biomasse_kg(d: &Donnees, combat: &Combat, camp: Camp) -> f64 {
    let r = &d.front.hordes.biomasse_kg;
    let (Some(debut), Some(fin)) = (combat.sante.first(), combat.sante.last()) else {
        return 0.0;
    };
    combat
        .unites
        .iter()
        .enumerate()
        .filter(|(j, u)| {
            u.camp == camp
                && u.vaisseau.is_none()
                && debut.get(*j).is_some_and(|&s| s > 1e-9)
                && fin.get(*j).is_some_and(|&s| s <= 1e-9)
        })
        .filter_map(|(_, u)| crate::hordes::classe(d, &u.genre))
        .filter_map(|c| r.get(&c))
        .sum::<f64>()
        .floor()
}

/// Les débris d'un véhicule passé de `avant` à `apres` (états de 0 à 1) ; une unité à pied n'en laisse pas.
pub fn ajouter_debris(
    d: &Donnees,
    debris: &mut BTreeMap<String, f64>,
    v: &Vaisseau,
    avant: f64,
    apres: f64,
) {
    if v.est_unite(d) {
        return;
    }
    let perdu = v.masse_kg(d) * (avant - apres).max(0.0);
    for (objet, part) in &d.flottes.combat.raid.debris_par_kg {
        *debris.entry(objet.clone()).or_insert(0.0) += perdu * part;
    }
}

/// Met ces restes à l'Entrepôt de la base, dans la place libre ; rend ce qui est entré (kg entiers).
pub fn a_l_entrepot(
    d: &Donnees,
    etat: &mut EtatBase,
    restes: &BTreeMap<String, f64>,
) -> BTreeMap<String, f64> {
    let mut entres = BTreeMap::new();
    let place = crate::stockage::place_kg(d, etat, IdBatiment::Entrepot);
    let total: f64 = restes.iter().map(|(o, q)| q * d.poids_kg(o)).sum();
    let part = if total > place { place / total } else { 1.0 };
    for (objet, q) in restes {
        let q = (q * part).floor();
        if q >= 1.0 {
            etat.ajouter(objet, q);
            entres.insert(objet.clone(), q);
        }
    }
    entres
}

/// Met cette biomasse dans la soute de la flotte, dans la place libre ; rend ce qui est entré.
pub fn en_soute(d: &Donnees, flotte: &mut Flotte, kg: f64) -> f64 {
    let place = (flotte.soute_max_kg(d) - flotte.fret_kg(d)).max(0.0);
    let q = (kg.min(place / d.poids_kg(BIOMASSE).max(1e-9))).floor();
    if q < 1.0 {
        return 0.0;
    }
    *flotte.soute.entry(BIOMASSE.into()).or_insert(0.0) += q;
    q
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    #[test]
    fn des_debris_selon_la_masse_et_l_etat_perdu() {
        let d = donnees();
        let v = Vaisseau::d_usine(d, "buggy");
        let mut moitie = BTreeMap::new();
        ajouter_debris(d, &mut moitie, &v, 1.0, 0.5);
        let mut tout = BTreeMap::new();
        ajouter_debris(d, &mut tout, &v, 1.0, 0.0);
        assert!(moitie["debris_fer"] > 0.0 && moitie["debris_cuivre"] > 0.0);
        assert!((tout["debris_fer"] - 2.0 * moitie["debris_fer"]).abs() < 1e-9);
        // Jamais plus que sa masse.
        assert!(tout.values().sum::<f64>() < v.masse_kg(d));
        let mut rien = BTreeMap::new();
        ajouter_debris(d, &mut rien, &v, 0.5, 0.5);
        assert!(rien.values().all(|q| *q == 0.0));
    }

    /// Une petite horde repoussée devant la base laisse sa biomasse à l'Entrepôt ; rien pendant la prise en main.
    #[test]
    fn une_horde_repoussee_laisse_sa_biomasse() {
        let d = donnees();
        for (tutoriel, attendu) in [(crate::etat::TUTO_LIBRE, true), (0, false)] {
            let mut etat = EtatBase::neuve(0);
            etat.tutoriel = tutoriel;
            etat.entrepot.clear();
            etat.tourelles = vec![crate::armes::VIEUX_STOCK.to_string(); 9];
            etat.ajouter("perimetre:munitions_magique", 900.0);
            let mut vague =
                serde_json::json!({ "ruche": 0, "arrivee": 50, "unites": [["cafard", 2]] });
            vague["aerienne"] = false.into();
            etat.vague = Some(serde_json::from_value(vague).unwrap());
            crate::combat::arrivee_vague(d, &mut etat);
            let defense = etat.combats.last().unwrap().defense.clone().unwrap();
            assert!(defense.repoussee);
            assert_eq!(etat.stock(BIOMASSE) > 0.0, attendu);
            assert_eq!(etat.stock(BIOMASSE), defense.biomasse_kg);
        }
    }

    #[test]
    fn l_entrepot_plein_n_en_prend_pas_plus() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.entrepot.clear();
        let place = crate::stockage::place_kg(d, &etat, IdBatiment::Entrepot);
        let entres = a_l_entrepot(d, &mut etat, &[(BIOMASSE.to_string(), place * 3.0)].into());
        assert!(entres[BIOMASSE] <= place && entres[BIOMASSE] >= place - 1.0);
        assert!(a_l_entrepot(d, &mut etat, &[(BIOMASSE.to_string(), 50.0)].into()).is_empty());
    }
}
