//! Le moteur de Fondation exposé au navigateur (WebAssembly).
//!
//! Ce fichier ne contient **aucune règle** : il ne fait que passer les appels au crate `moteur`.
//! Les nombres voyagent en `f64` (les nombres de JavaScript) ; `-1` signifie « demande invalide ».

use wasm_bindgen::prelude::*;

/// Version du moteur chargé dans le navigateur (à comparer à celle du serveur).
#[wasm_bindgen]
pub fn version_moteur() -> String {
    moteur::VERSION.to_string()
}

/// Coût en TX de l'amélioration vers `niveau_vise` (B × 1,18^(n−1)). `-1` si invalide.
#[wasm_bindgen]
pub fn cout_amelioration(base_tx: f64, niveau_vise: u32) -> f64 {
    moteur::batiments::cout_amelioration(base_tx, niveau_vise)
        .map(|v| v as f64)
        .unwrap_or(-1.0)
}

/// Recharge en secondes après l'amélioration vers `niveau_vise`. `-1` si invalide.
#[wasm_bindgen]
pub fn recharge_secondes(niveau_vise: u32, multiplicateur: f64) -> f64 {
    moteur::batiments::recharge_secondes(niveau_vise, multiplicateur)
        .map(|v| v as f64)
        .unwrap_or(-1.0)
}
