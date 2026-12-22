//! Tests chiffrés tirés de la BIBLE §5.4.1 (repères de recharge et de coût).

use moteur::batiments::{
    cout_amelioration, cout_plein, recharge_secondes, remboursement_retrogradation,
};

/// Recharge en minutes (arrondie) après l'amélioration vers le niveau `n`, multiplicateur ×1.
fn recharge_min(n: u32) -> u64 {
    (recharge_secondes(n, 1.0).unwrap() as f64 / 60.0).round() as u64
}

/// D854 : la table de Preda (08/12), puis 3 h 09 de plus par niveau après le 31.
#[test]
fn reperes_de_recharge_de_preda() {
    let s = |h: u64, m: u64, sec: u64| Some(h * 3600 + m * 60 + sec);
    assert_eq!(recharge_secondes(1, 1.0), s(0, 1, 30));
    assert_eq!(recharge_secondes(2, 1.0), s(0, 13, 36));
    // D856 : les niveaux 4 et 5 adoucis.
    assert_eq!(recharge_secondes(4, 1.0), s(1, 30, 0));
    assert_eq!(recharge_secondes(5, 1.0), s(3, 0, 0));
    assert_eq!(recharge_secondes(6, 1.0), s(5, 48, 0));
    assert_eq!(recharge_secondes(7, 1.0), s(10, 59, 45));
    assert_eq!(recharge_secondes(10, 1.0), s(15, 42, 29));
    assert_eq!(recharge_secondes(11, 1.0), s(34, 39, 0));
    assert_eq!(recharge_secondes(20, 1.0), s(63, 0, 0));
    assert_eq!(recharge_secondes(31, 1.0), s(97, 39, 0));
    assert_eq!(recharge_secondes(32, 1.0), s(100, 48, 0));
    assert_eq!(recharge_min(50), (97 * 60 + 39) + 19 * 189);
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
    // D1313 : le prix plein ; le joueur paie 20 % du niveau 1 et 50 % du niveau 2.
    assert_eq!(cout_plein(1000.0, 1), Some(1000));
    assert_eq!(cout_amelioration(1000.0, 1), Some(200));
    assert_eq!(cout_amelioration(1000.0, 2), Some(590));
    assert_eq!(cout_amelioration(1000.0, 10), Some(4435));
    let x20 = cout_amelioration(1000.0, 20).unwrap();
    assert!((23_000..=23_500).contains(&x20), "niv 20 = {x20}");
    let x30 = cout_amelioration(1000.0, 30).unwrap();
    assert!((119_000..=123_000).contains(&x30), "niv 30 = {x30}");
    // D1631 : + 5 % par niveau au-delà du 30 (× 3 300 au niveau 50 avant), jusqu'au niveau 100.
    let x50 = cout_amelioration(1000.0, 50).unwrap();
    assert!((320_000..=325_000).contains(&x50), "niv 50 = {x50}");
    let x100 = cout_amelioration(1000.0, 100).unwrap();
    assert!((3_650_000..=3_750_000).contains(&x100), "niv 100 = {x100}");
}

#[test]
fn retrograder_rend_80_pour_cent() {
    // D1313 : 80 % de ce qu'il a payé (20 % du prix plein au niveau 1).
    assert_eq!(remboursement_retrogradation(1000.0, 1), Some(160));
    assert_eq!(remboursement_retrogradation(1000.0, 10), Some(3548));
}

#[test]
fn niveaux_hors_limites_refuses() {
    assert_eq!(cout_amelioration(1000.0, 0), None);
    assert_eq!(cout_amelioration(1000.0, 101), None);
    assert_eq!(recharge_secondes(0, 1.0), None);
    assert_eq!(recharge_secondes(101, 1.0), None);
    assert_eq!(cout_amelioration(-1.0, 5), None);
}
