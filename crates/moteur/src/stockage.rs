//! Les stockages des bâtiments (D546) : chacun reçoit les objets qui lui sont destinés (robots,
//! personnel, tourelles, minerai…), jusqu'à sa capacité. L'Entrepôt prend tout ; le Quai et le
//! Spatioport n'en ont pas.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::Donnees;
use crate::etat::{EtatBase, EPSILON};
use crate::types::IdBatiment;

/// Ce qu'un bâtiment contient, et combien il peut en contenir.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Stockage {
    /// Objet → quantité (kg si vrac, sinon unités).
    pub contenu: BTreeMap<String, f64>,
    pub poids_kg: f64,
    pub capacite_kg: f64,
}

/// Capacité du stockage d'un bâtiment à son niveau actuel (0 : il n'en a pas).
pub fn capacite_kg(d: &Donnees, etat: &EtatBase, id: IdBatiment) -> f64 {
    let niveau = etat.niveau(id);
    match id {
        IdBatiment::Entrepot => d.production.entrepot.capacite_kg(niveau),
        IdBatiment::Centrale => d.centrale.capacite_stock_kg(niveau),
        _ => d
            .batiments
            .fiche(id)
            .stockage_kg(&d.batiments.regles, niveau),
    }
}

/// Ce que contient un bâtiment.
pub fn contenu(d: &Donnees, etat: &EtatBase, id: IdBatiment) -> BTreeMap<String, f64> {
    let mut contenu = BTreeMap::new();
    let mut mettre = |objet: String, quantite: f64| {
        if quantite > EPSILON {
            *contenu.entry(objet).or_insert(0.0) += quantite;
        }
    };
    match id {
        IdBatiment::Entrepot => {
            for (objet, quantite) in &etat.entrepot {
                if d.objet(objet).is_some_and(|o| o.categorie != "machine") {
                    mettre(objet.clone(), *quantite);
                }
            }
        }
        IdBatiment::Centrale => {
            for (combustible, kg) in &etat.centrale.stock {
                mettre(combustible.nom().to_string(), *kg);
            }
        }
        IdBatiment::Commandement => {
            let c = &etat.commandement;
            if c.ia {
                mettre("hexatag".into(), 1.0);
            }
            for &g in &c.personnel {
                let objet = if g == 0 {
                    "humain".into()
                } else {
                    format!("androide_{g}")
                };
                mettre(objet, 1.0);
            }
            for &g in &c.baies {
                mettre(format!("baie_{g}"), 1.0);
            }
            for &g in &c.maintenance {
                mettre(format!("robx_{g}"), 1.0);
            }
        }
        IdBatiment::Foreuse => {
            for &g in &etat.foreuse.robots {
                mettre(format!("robx_{g}"), 1.0);
            }
            mettre(d.production.foreuse.objet.clone(), etat.foreuse.stock);
        }
        IdBatiment::Raffinerie => {
            let r = &d.production.raffinerie;
            mettre(r.entree.clone(), etat.stock(&r.charge));
        }
        IdBatiment::Perimetre => {
            for &g in &etat.tourelles {
                mettre(format!("tourelle_{g}"), 1.0);
            }
        }
        _ => {}
    }
    contenu
}

/// Le stockage d'un bâtiment ; aucun s'il n'en a pas.
pub fn stockage(d: &Donnees, etat: &EtatBase, id: IdBatiment) -> Option<Stockage> {
    let capacite_kg = capacite_kg(d, etat, id);
    if capacite_kg <= 0.0 {
        return None;
    }
    let contenu = contenu(d, etat, id);
    let poids_kg = contenu.iter().map(|(o, q)| q * d.poids_kg(o)).sum();
    Some(Stockage {
        contenu,
        poids_kg,
        capacite_kg,
    })
}

/// Place encore libre dans le stockage d'un bâtiment, en kg.
pub fn place_kg(d: &Donnees, etat: &EtatBase, id: IdBatiment) -> f64 {
    stockage(d, etat, id).map_or(0.0, |s| (s.capacite_kg - s.poids_kg).max(0.0))
}

/// Refuse si le bâtiment contient plus que son stockage ne permet.
pub fn verifier(d: &Donnees, etat: &EtatBase, id: IdBatiment) -> Result<(), Refus> {
    match stockage(d, etat, id) {
        Some(s) if s.poids_kg > s.capacite_kg + 1e-6 => Err(Refus::StockagePlein),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    #[test]
    fn chaque_batiment_a_son_stockage_sauf_le_quai_et_le_spatioport() {
        let d = donnees();
        let etat = EtatBase::neuve(0);
        for id in IdBatiment::TOUS {
            let attendu = !matches!(id, IdBatiment::Quai | IdBatiment::Spatioport);
            assert_eq!(stockage(d, &etat, id).is_some(), attendu, "{id:?}");
        }
        // Base neuve : 2 humains (160 kg) et une baie (100 kg) au Commandement.
        let c = stockage(d, &etat, IdBatiment::Commandement).unwrap();
        assert!((c.poids_kg - 260.0).abs() < 1e-9);
        assert!(c.capacite_kg >= 500.0);
    }

    #[test]
    fn le_minerai_charge_compte_pour_la_raffinerie_pas_pour_l_entrepot() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.ajouter("minerai_charge", 300.0);
        let r = stockage(d, &etat, IdBatiment::Raffinerie).unwrap();
        assert!((r.poids_kg - 300.0).abs() < 1e-9);
        let e = stockage(d, &etat, IdBatiment::Entrepot).unwrap();
        assert!(!e.contenu.contains_key("minerai_charge"));
        assert!((e.poids_kg - etat.poids_entrepot_kg(d)).abs() < 1e-9);
    }
}
