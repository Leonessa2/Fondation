//! Les joueurs décrits dans `profils.toml` : quand ils se connectent, et comment ils jouent.

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Profils {
    pub joueur: Vec<Profil>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Profil {
    pub nom: String,
    pub description: String,
    /// Heures de connexion (heure de Paris), chaque jour où le joueur vient.
    pub heures: Vec<f64>,
    /// Un jour sur N.
    #[serde(default = "un")]
    pub tous_les: u32,
    /// Heures du samedi et du dimanche ; vide : comme en semaine (et le joueur vient chaque jour du week-end).
    #[serde(default)]
    pub week_end: Vec<f64>,
    #[serde(default)]
    pub ecart_min: f64,
    #[serde(default)]
    pub confort: bool,
    /// D1592 (Preda, 23/12 : « les joueurs ne vont pas augmenter tous leurs bâtiments, ils vont se focaliser ») : à quel jeu il
    /// joue : « Normal » (sans ligue), ou le nom de sa ligue. Les résultats se lisent par type, jamais mélangés.
    #[serde(default = "normal", rename = "type")]
    pub genre: String,
    /// Les bâtiments dont il s'occupe : montés ensemble, le plus bas d'abord.
    #[serde(default)]
    pub priorite: Vec<String>,
    /// Les bâtiments qu'il laisse : montés seulement quand ils bloquent vraiment la base, et jamais au-delà de la moitié du
    /// niveau de ceux dont il s'occupe.
    #[serde(default)]
    pub neglige: Vec<String>,
    /// Sort le Buggy avec Savanah à chaque connexion (s'il est reposé), pour chercher des points d'intérêt.
    #[serde(default)]
    pub explore: bool,
    /// Durée d'une sortie, en minutes réelles.
    #[serde(default = "vingt")]
    pub exploration_min: f64,
    /// Après une vague perdue, remplace une vieille tourelle par une tourelle T-Magique (ex-UV) de génération I (800 TX).
    #[serde(default)]
    pub defense: bool,
    /// D1319 : sa planète (sinon celle de --planete).
    #[serde(default)]
    pub planete: Option<String>,
    /// D1319 : Major, il raide les colons des autres planètes (src/raids.rs).
    #[serde(default)]
    pub pillard: bool,
    /// D1550 : la ligue qu'il rejoint dès que la Chambre de Commerce l'accepte.
    #[serde(default)]
    pub ligue: Option<moteur::types::Ligue>,
}

fn normal() -> String {
    "Normal".into()
}

fn un() -> u32 {
    1
}

fn vingt() -> f64 {
    20.0
}
