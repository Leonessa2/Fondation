//! Le stock d'exotique étranger des Métropoles (D287, GISEMENTS §5) : chaque vente d'un exotique venu
//! d'une autre planète l'augmente, la Métropole en écoule 5 % par heure, et le cours suit ce stock :
//! 7,5 × 10 t / (10 t + S) TX/kg, jamais sous 1,5. Sur sa propre planète, l'exotique garde son prix
//! fixe (1,5 TX/kg, D283) et ne compte pas dans le stock.
//!
//! Le stock est partagé par toute la planète : le serveur l'écrit dans l'état avant chaque action et à
//! chaque lecture, et ajoute après l'action ce qu'elle a vendu (`EtatBase::ventes_exotiques`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::Donnees;
use crate::etat::EtatBase;

/// Le stock d'un exotique dans une Métropole : `kg` à l'heure du jeu `le`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StockExotique {
    pub kg: f64,
    #[ts(type = "number")]
    pub le: i64,
}

/// Les stocks d'une planète et des autres, par `ville/exotique` (voir [`cle`]).
pub type Stocks = BTreeMap<String, StockExotique>;

/// Ce qu'une action a vendu à une Métropole d'une autre planète : le serveur l'ajoute au stock.
#[derive(Debug, Clone, PartialEq)]
pub struct VenteExotique {
    pub ville: String,
    pub exotique: String,
    pub kg: f64,
}

/// La clé d'un stock : `ville/exotique`.
pub fn cle(ville: &str, exotique: &str) -> String {
    format!("{ville}/{exotique}")
}

impl StockExotique {
    /// Ce qu'il en reste à l'heure `t` : 5 % de moins chaque heure (D287).
    pub fn a(&self, d: &Donnees, t: i64) -> f64 {
        let heures = (t - self.le).max(0) as f64 / 3600.0;
        let garde = 1.0 - d.metropole.exotique.ecoulement_pct_h / 100.0;
        self.kg * garde.max(0.0).powf(heures)
    }
}

/// Le stock de cet exotique dans cette Métropole à l'heure `t` (0 s'il n'y en a jamais eu).
pub fn stock(d: &Donnees, stocks: &Stocks, ville: &str, exotique: &str, t: i64) -> f64 {
    stocks.get(&cle(ville, exotique)).map_or(0.0, |s| s.a(d, t))
}

/// Vrai si `objet` est l'exotique d'une autre planète que celle de `ville` : il compte dans le stock.
pub fn etranger(d: &Donnees, ville: &str, objet: &str) -> bool {
    let Some(ici) = d.planete_de_ville(ville) else {
        return false;
    };
    ici.exotique != objet && d.metropole.planetes.iter().any(|p| p.exotique == objet)
}

/// Ce que rapportent `q` kg de cet exotique étranger vendus d'un coup à une Métropole qui en a déjà
/// `stock_kg` : la somme des prix de chaque kilo, le stock montant à mesure (le prix d'un gros lot est
/// la moyenne entre avant et après, pas le prix d'avant). Aucun : pas un exotique étranger ici.
pub fn valeur(d: &Donnees, ville: &str, exotique: &str, stock_kg: f64, q: f64) -> Option<f64> {
    if !etranger(d, ville, exotique) {
        return None;
    }
    let r = &d.metropole.exotique;
    let (a, k, plancher) = (r.ailleurs_tx, r.stock_moitie_kg, r.plancher_tx);
    let debut = stock_kg.max(0.0);
    let q = q.max(0.0);
    if q == 0.0 {
        return Some(0.0);
    }
    // Au-delà de ce stock, le prix est au plancher.
    let seuil = if a > plancher {
        k * (a / plancher - 1.0)
    } else {
        0.0
    };
    let fin = debut + q;
    let haut = fin.min(seuil).max(debut);
    let au_dessus = if haut > debut {
        a * k * ((k + haut) / (k + debut)).ln()
    } else {
        0.0
    };
    Some(au_dessus + (fin - haut) * plancher)
}

/// Vend `q` kg d'un exotique étranger à la Métropole `ville` à l'heure `t` : le stock monte, la vente est
/// notée pour le serveur. Rend la valeur (TX, avant taxes) ; aucune si ce n'est pas un exotique étranger.
pub fn vendre(
    d: &Donnees,
    etat: &mut EtatBase,
    ville: &str,
    exotique: &str,
    q: f64,
    t: i64,
) -> Option<f64> {
    let avant = stock(d, &etat.stocks_exotiques, ville, exotique, t);
    let v = valeur(d, ville, exotique, avant, q)?;
    if q > 0.0 {
        etat.stocks_exotiques.insert(
            cle(ville, exotique),
            StockExotique {
                kg: avant + q,
                le: t,
            },
        );
        etat.ventes_exotiques.push(VenteExotique {
            ville: ville.to_string(),
            exotique: exotique.to_string(),
            kg: q,
        });
    }
    Some(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    const HEURE: i64 = 3600;

    /// D287 : 5 % de moins chaque heure ; à moitié en ≈ 14 h (GISEMENTS §5).
    #[test]
    fn le_stock_s_ecoule_de_5_pour_cent_par_heure() {
        let d = donnees();
        let s = StockExotique { kg: 1000.0, le: 0 };
        assert!((s.a(d, HEURE) - 950.0).abs() < 1e-9);
        assert!((s.a(d, 14 * HEURE) / 1000.0 - 0.488).abs() < 0.001);
        assert_eq!(s.a(d, -HEURE), 1000.0);
    }

    /// Le prix d'un lot : la moyenne des prix, du premier au dernier kilo ; le plancher au-delà de 40 t.
    #[test]
    fn un_gros_lot_se_vend_moins_cher_au_kilo() {
        let d = donnees();
        // Port-Sélène est sur Teide : l'aliarium y est étranger, la téidite non.
        assert_eq!(valeur(d, "port_selene", "teidite", 0.0, 100.0), None);
        assert_eq!(valeur(d, "port_selene", "fer", 0.0, 100.0), None);
        let un_kilo = valeur(d, "port_selene", "aliarium", 0.0, 1.0).unwrap();
        assert!((un_kilo - 7.5).abs() < 0.001);
        // 10 t d'un coup, stock vide : 7,5 × 10 t × ln 2 ≈ 51 986 TX, soit ≈ 5,2 TX/kg.
        let lot = valeur(d, "port_selene", "aliarium", 0.0, 10_000.0).unwrap();
        assert!((lot - 75_000.0 * std::f64::consts::LN_2).abs() < 1e-6);
        // Deux moitiés l'une après l'autre : le même total.
        let moitie = valeur(d, "port_selene", "aliarium", 0.0, 5_000.0).unwrap();
        let suite = valeur(d, "port_selene", "aliarium", 5_000.0, 5_000.0).unwrap();
        assert!((moitie + suite - lot).abs() < 1e-6);
        // Au-delà de 40 t de stock, le plancher : 1,5 TX/kg.
        let plein = valeur(d, "port_selene", "aliarium", 50_000.0, 1_000.0).unwrap();
        assert!((plein - 1_500.0).abs() < 1e-9);
        let a_cheval = valeur(d, "port_selene", "aliarium", 39_000.0, 2_000.0).unwrap();
        assert!(
            a_cheval > 3_000.0 && a_cheval < 2_000.0 * 1.53,
            "{a_cheval}"
        );
    }

    /// La vente fait monter le stock et se note pour le serveur.
    #[test]
    fn vendre_fait_monter_le_stock() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        let premier = vendre(d, &mut etat, "port_selene", "aliarium", 1_000.0, 0).unwrap();
        let second = vendre(d, &mut etat, "port_selene", "aliarium", 1_000.0, 0).unwrap();
        assert!(second < premier);
        assert_eq!(etat.ventes_exotiques.len(), 2);
        assert!(
            (stock(d, &etat.stocks_exotiques, "port_selene", "aliarium", 0) - 2_000.0).abs() < 1e-9
        );
        // Une heure plus tard, 5 % de moins.
        let apres = stock(d, &etat.stocks_exotiques, "port_selene", "aliarium", HEURE);
        assert!((apres - 1_900.0).abs() < 1e-9);
        assert_eq!(
            vendre(d, &mut etat, "port_selene", "teidite", 10.0, 0),
            None
        );
    }
}
