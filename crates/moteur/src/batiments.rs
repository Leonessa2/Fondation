//! Règles communes des bâtiments (BIBLE §5.4.1, D301) : coût et recharge des améliorations.
//!
//! Les fiches des bâtiments sont dans `donnees/batiments.toml` ; l'énergie est dans
//! [`crate::energie`], la production dans [`crate::bilan`], le temps dans [`crate::temps`].

use crate::calcul::{arrondi, puissance};
use crate::donnees;

/// Coût en TX de l'amélioration **vers** le niveau `niveau_vise` (1 à 100) : `B × 1,18^(n−1)`, puis × 1,05 par niveau
/// au-delà du 30 (D1631), arrondi au TX le plus proche ; D1313 : les premiers niveaux à une part de ce prix
/// (`remise_premiers_niveaux`).
///
/// `base_tx` est le « B » propre au bâtiment. Renvoie `None` si le niveau est hors limites.
pub fn cout_amelioration(base_tx: f64, niveau_vise: u32) -> Option<u64> {
    cout(base_tx, niveau_vise, true)
}

/// D1313 : le prix plein d'un niveau, sans la remise des premiers niveaux (les points de classement, D687).
pub fn cout_plein(base_tx: f64, niveau_vise: u32) -> Option<u64> {
    cout(base_tx, niveau_vise, false)
}

fn cout(base_tx: f64, niveau_vise: u32, avec_remise: bool) -> Option<u64> {
    let regles = &donnees::batiments().regles;
    if niveau_vise < 1 || niveau_vise > regles.niveau_max || base_tx.is_nan() || base_tx < 0.0 {
        return None;
    }
    let remise = match regles
        .remise_premiers_niveaux
        .get((niveau_vise - 1) as usize)
    {
        Some(&r) if avec_remise => r,
        _ => 1.0,
    };
    let doux = niveau_vise.saturating_sub(regles.niveau_doux);
    Some(arrondi(
        base_tx
            * puissance(regles.croissance_cout, niveau_vise - 1 - doux)
            * puissance(regles.croissance_cout_douce, doux)
            * remise,
    ))
}

/// Temps de recharge, en secondes, après l'amélioration **vers** le niveau `niveau_vise` (D854) : la table
/// de Preda (`recharges_s`), puis `recharge_au_dela_s` de plus par niveau au-delà, × multiplicateur du
/// bâtiment, arrondi à la seconde.
///
/// Renvoie `None` si le niveau est hors limites.
pub fn recharge_secondes(niveau_vise: u32, multiplicateur: f64) -> Option<u64> {
    let regles = &donnees::batiments().regles;
    if niveau_vise < 1
        || niveau_vise > regles.niveau_max
        || multiplicateur.is_nan()
        || multiplicateur < 0.0
    {
        return None;
    }
    let table = &regles.recharges_s;
    let rang = (niveau_vise - 1) as usize;
    let base = match table.get(rang) {
        Some(s) => *s,
        None => {
            let dernier = table.last().copied().unwrap_or(0.0);
            dernier + (rang + 1 - table.len()) as f64 * regles.recharge_au_dela_s
        }
    };
    Some(arrondi(base * multiplicateur))
}

/// TX rendus quand on rétrograde depuis le niveau `niveau_actuel` : 80 % du coût de ce niveau.
pub fn remboursement_retrogradation(base_tx: f64, niveau_actuel: u32) -> Option<u64> {
    let regles = &donnees::batiments().regles;
    let cout = cout_amelioration(base_tx, niveau_actuel)?;
    Some(arrondi(cout as f64 * regles.part_retrogradation))
}
