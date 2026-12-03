//! Tests chiffrés tirés de la BIBLE §5.4.1 (repères de recharge et de coût).

use moteur::batiments::{cout_amelioration, recharge_secondes, remboursement_retrogradation};

/// Recharge en minutes (arrondie) après l'amélioration vers le niveau `n`, multiplicateur ×1.
fn recharge_min(n: u32) -> u64 {
    (recharge_secondes(n, 1.0).unwrap() as f64 / 60.0).round() as u64
}

#[test]
fn reperes_de_recharge_de_la_bible() {
    // « niv 5 → 2 min · 10 → 4 min · 15 → 8 min · 20 → 17 min · 25 → 35 min »
    assert_eq!(recharge_secondes(1, 1.0), Some(60));
    assert_eq!(recharge_min(5), 2);
    assert_eq!(recharge_min(10), 4);
    assert_eq!(recharge_min(15), 8);
    assert_eq!(recharge_min(20), 17);
    assert_eq!(recharge_min(25), 35);
    // « 30 → 1 h 15 · 50 → 24 h » (à quelques minutes près)
    let niv30 = recharge_min(30);
    assert!((72..=78).contains(&niv30), "niv 30 = {niv30} min");
    let niv50 = recharge_min(50);
    assert!((1430..=1450).contains(&niv50), "niv 50 = {niv50} min");
}

#[test]
fn le_multiplicateur_du_batiment_allonge_la_recharge() {
    let simple = recharge_secondes(20, 1.0).unwrap();
    let double = recharge_secondes(20, 2.0).unwrap();
    assert!(double.abs_diff(simple * 2) <= 1);
}

#[test]
fn reperes_de_cout_de_la_bible() {
    // « TX = B × 1,18^(n−1) (×4 au niv 10, ×23 au niv 20, ×120 au niv 30, ×3 300 au niv 50) »
    assert_eq!(cout_amelioration(1000.0, 1), Some(1000));
    assert_eq!(cout_amelioration(1000.0, 10), Some(4435));
    let x20 = cout_amelioration(1000.0, 20).unwrap();
    assert!((23_000..=23_500).contains(&x20), "niv 20 = {x20}");
    let x30 = cout_amelioration(1000.0, 30).unwrap();
    assert!((119_000..=123_000).contains(&x30), "niv 30 = {x30}");
    let x50 = cout_amelioration(1000.0, 50).unwrap();
    assert!((3_250_000..=3_400_000).contains(&x50), "niv 50 = {x50}");
}

#[test]
fn retrograder_rend_80_pour_cent() {
    assert_eq!(remboursement_retrogradation(1000.0, 1), Some(800));
    assert_eq!(remboursement_retrogradation(1000.0, 10), Some(3548));
}

#[test]
fn niveaux_hors_limites_refuses() {
    assert_eq!(cout_amelioration(1000.0, 0), None);
    assert_eq!(cout_amelioration(1000.0, 51), None);
    assert_eq!(recharge_secondes(0, 1.0), None);
    assert_eq!(recharge_secondes(51, 1.0), None);
    assert_eq!(cout_amelioration(-1.0, 5), None);
}
