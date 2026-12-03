//! Le moteur de Fondation exposé au navigateur (WebAssembly).
//!
//! Ce fichier ne contient **aucune règle** : il ne fait que passer les appels au crate `moteur`.
//! Les objets voyagent en texte JSON (mêmes types que l'API : `client/src/types/`).
//! Une demande illisible renvoie une chaîne vide.

use moteur::etat::EtatBase;
use wasm_bindgen::prelude::*;

/// Version du moteur chargé dans le navigateur (à comparer à celle du serveur).
#[wasm_bindgen]
pub fn version_moteur() -> String {
    moteur::VERSION.to_string()
}

/// Tous les chiffres du jeu (`donnees/*.toml`), au format `Donnees`.
#[wasm_bindgen]
pub fn catalogue() -> String {
    serde_json::to_string(moteur::donnees::donnees()).unwrap_or_default()
}

/// La vue complète d'une base à l'instant `maintenant` (secondes) : `EtatBase` → `VueBase`.
/// L'état est avancé dans le temps par les vraies règles ; rien n'est envoyé au serveur.
#[wasm_bindgen]
pub fn vue_base(etat_json: &str, maintenant: f64) -> String {
    let Ok(etat) = serde_json::from_str::<EtatBase>(etat_json) else {
        return String::new();
    };
    let vue = moteur::vue::construire(&etat, maintenant as i64);
    serde_json::to_string(&vue).unwrap_or_default()
}

/// Le bilan d'une base telle quelle (sans avancer le temps) : sert aux aperçus
/// « si je règle la charge à 70 %… » — l'interface modifie une copie de l'état et demande le bilan.
#[wasm_bindgen]
pub fn bilan_base(etat_json: &str) -> String {
    let Ok(etat) = serde_json::from_str::<EtatBase>(etat_json) else {
        return String::new();
    };
    serde_json::to_string(&moteur::bilan::calculer(&etat)).unwrap_or_default()
}
