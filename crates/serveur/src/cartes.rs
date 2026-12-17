//! D1118 : les cartes des 12 planètes rendues au K421 par la conversation Cartes, lues en calques (sol, forêt, mucus,
//! eau) à trois résolutions (K421, K42, fond). Le serveur ne les sert que si `CARTES_DOSSIER` est posé : sur le PC, le
//! dossier des rendus, monté en lecture seule (rien n'est copié dans le dépôt). Sans lui, le client garde les images
//! embarquées d'avant. L'hébergement des tuiles (environ 5 Go) reste à décider avec Jonathan.
//!
//! Rangement d'une planète (message des Cartes du 16/12) : `<dossier>/<planète>/<sous-dossier>/` avec
//! `sol|foret|mucus/<saison>/<r>_<c>.webp`, `eau/<saison>_<A|mi|B>/<r>_<c>.webp` (8 × 16 tuiles, `.vide` pour une tuile
//! vide), `k42/<calque>/<état>/<r>_<c>.webp` (4 × 8, une tuile vide manque) et `fond/<calque>/<planète>_<état>.webp`.
//! Une planète n'est servie que si son rendu est fini (fichier `FINI`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path as Chemin, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use axum::extract::{Path, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;
use ts_rs::TS;

use crate::erreurs::{ErreurApi, Resultat};
use crate::etat::Etat;

/// Les quatre calques, dans l'ordre où ils se superposent.
pub const CALQUES: [&str; 4] = ["sol", "foret", "mucus", "eau"];
const SAISONS: [&str; 4] = ["printemps", "ete", "automne", "hiver"];
const MAREES: [&str; 3] = ["A", "mi", "B"];
/// Les tuiles K421 (8 × 16) et K42 (4 × 8).
const K421: (usize, usize) = (8, 16);
const K42: (usize, usize) = (4, 8);

/// Ce que le client peut demander : pour chaque planète finie, les tuiles présentes.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct ManifesteCartes {
    pub planetes: BTreeMap<String, TuilesPlanete>,
    /// D1152 : le sous-dossier des tuiles dans chaque planète, pour un manifeste posé avec les cartes hébergées
    /// ailleurs (`<planète>/k421/sol/ete/0_3.webp`) ; absent quand le serveur les sert lui-même.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub sous_dossier: Option<String>,
}

/// Les tuiles présentes d'une planète.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct TuilesPlanete {
    /// Pour chaque dossier (« sol/ete », « eau/ete_A », « k42/foret/hiver »), une lettre par tuile, rangée par rangée :
    /// « 1 » présente, « 0 » vide (rien à dessiner).
    pub presentes: BTreeMap<String, String>,
    /// Les fonds présents (« sol/ete », « eau/ete_A »).
    pub fonds: Vec<String>,
}

/// Les états d'un calque : les quatre saisons, et pour l'eau les douze états (saison et marée).
fn etats(calque: &str) -> Vec<String> {
    if calque == "eau" {
        SAISONS
            .iter()
            .flat_map(|s| MAREES.iter().map(move |m| format!("{s}_{m}")))
            .collect()
    } else {
        SAISONS.iter().map(|s| (*s).to_string()).collect()
    }
}

/// Les noms de fichiers d'un dossier, lus d'un coup (un dossier monté depuis Windows est lent fichier par fichier).
fn noms(dossier: &Chemin) -> BTreeSet<String> {
    std::fs::read_dir(dossier)
        .map(|entrees| {
            entrees
                .filter_map(|e| e.ok()?.file_name().into_string().ok())
                .collect()
        })
        .unwrap_or_default()
}

/// Les tuiles d'un dossier, rangée par rangée.
fn grille(dossier: &Chemin, (rangees, colonnes): (usize, usize)) -> String {
    let presents = noms(dossier);
    (0..rangees)
        .flat_map(|r| (0..colonnes).map(move |c| (r, c)))
        .map(|(r, c)| {
            if presents.contains(&format!("{r}_{c}.webp")) {
                '1'
            } else {
                '0'
            }
        })
        .collect()
}

/// Lit le rangement d'une planète finie.
fn lire_planete(racine: &Chemin, planete: &str) -> TuilesPlanete {
    let mut presentes = BTreeMap::new();
    let mut fonds = Vec::new();
    for calque in CALQUES {
        let dans_le_fond = noms(&racine.join("fond").join(calque));
        for etat in etats(calque) {
            let cle = format!("{calque}/{etat}");
            presentes.insert(cle.clone(), grille(&racine.join(&cle), K421));
            presentes.insert(
                format!("k42/{cle}"),
                grille(&racine.join("k42").join(&cle), K42),
            );
            if dans_le_fond.contains(&format!("{planete}_{etat}.webp")) {
                fonds.push(cle);
            }
        }
    }
    TuilesPlanete { presentes, fonds }
}

/// Le manifeste de tout le dossier : les planètes du jeu dont le rendu est fini.
pub fn lire_manifeste(dossier: &Chemin, sous_dossier: &str) -> ManifesteCartes {
    let planetes = moteur::donnees::PLANETES
        .iter()
        .filter_map(|&planete| {
            let racine = dossier.join(planete).join(sous_dossier);
            racine
                .join("FINI")
                .is_file()
                .then(|| (planete.to_string(), lire_planete(&racine, planete)))
        })
        .collect();
    ManifesteCartes {
        planetes,
        sous_dossier: None,
    }
}

/// Le dossier des cartes, s'il est posé.
fn dossier(etat: &Etat) -> Resultat<(PathBuf, String)> {
    let dossier = etat
        .config
        .cartes_dossier
        .clone()
        .ok_or(ErreurApi::Introuvable)?;
    Ok((dossier, etat.config.cartes_sous_dossier.clone()))
}

/// Le manifeste lu, gardé 10 minutes : les Cartes reprennent encore des tuiles.
static LU: Mutex<Option<(Instant, Arc<ManifesteCartes>)>> = Mutex::new(None);
const GARDE: Duration = Duration::from_secs(600);

/// `GET /cartes/manifeste.json` — les tuiles présentes ; introuvable sans `CARTES_DOSSIER`. D1152 : avec
/// `CARTES_ADRESSE`, renvoie au manifeste des cartes hébergées (le navigateur y suit, et prend les tuiles là-bas).
pub async fn manifeste(State(etat): State<Etat>) -> Resultat<Response> {
    if let Some(adresse) = &etat.config.cartes_adresse {
        return Ok(
            axum::response::Redirect::temporary(&format!("{adresse}/manifeste.json"))
                .into_response(),
        );
    }
    let (dossier, sous_dossier) = dossier(&etat)?;
    let garde = LU.lock().unwrap_or_else(PoisonError::into_inner).clone();
    if let Some((_, manifeste)) = garde.filter(|(quand, _)| quand.elapsed() < GARDE) {
        return Ok(Json(manifeste).into_response());
    }
    let manifeste = tokio::task::spawn_blocking(move || lire_manifeste(&dossier, &sous_dossier))
        .await
        .map_err(|_| ErreurApi::Introuvable)?;
    let manifeste = Arc::new(manifeste);
    *LU.lock().unwrap_or_else(PoisonError::into_inner) = Some((Instant::now(), manifeste.clone()));
    Ok(Json(manifeste).into_response())
}

/// D1152 : le manifeste à poser avec les cartes hébergées (`fondation manifeste-cartes <dossier> [sous-dossier]`) : le
/// même, avec le sous-dossier des tuiles.
pub fn manifeste_a_poser(dossier: &Chemin, sous_dossier: &str) -> String {
    let mut manifeste = lire_manifeste(dossier, sous_dossier);
    manifeste.sous_dossier = Some(sous_dossier.to_string());
    serde_json::to_string(&manifeste).unwrap_or_default()
}

/// Vrai pour un chemin de tuile sain : des noms faits de lettres, chiffres et « _ », le dernier en `.webp`.
fn chemin_sain(chemin: &str) -> bool {
    let morceaux: Vec<&str> = chemin.split('/').collect();
    let Some((dernier, dossiers)) = morceaux.split_last() else {
        return false;
    };
    let nom = |m: &str| {
        !m.is_empty() && m.len() <= 40 && m.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    };
    (1..=3).contains(&dossiers.len())
        && dossiers.iter().all(|m| nom(m))
        && dernier.strip_suffix(".webp").is_some_and(nom)
}

/// `GET /cartes/{planète}/{chemin}` — une tuile ou un fond (`sol/ete/0_3.webp`, `k42/eau/ete_A/1_2.webp`,
/// `fond/mucus/teide_hiver.webp`).
pub async fn tuile(
    State(etat): State<Etat>,
    Path((planete, chemin)): Path<(String, String)>,
) -> Resultat<Response> {
    let (dossier, sous_dossier) = dossier(&etat)?;
    if !moteur::donnees::PLANETES.contains(&planete.as_str()) || !chemin_sain(&chemin) {
        return Err(ErreurApi::Introuvable);
    }
    let fichier = dossier.join(&planete).join(sous_dossier).join(&chemin);
    let octets = tokio::fs::read(&fichier)
        .await
        .map_err(|_| ErreurApi::Introuvable)?;
    Ok((
        StatusCode::OK,
        [(header::CONTENT_TYPE, "image/webp")],
        octets,
    )
        .into_response())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seuls_les_chemins_de_tuiles_passent() {
        assert!(chemin_sain("sol/ete/0_3.webp"));
        assert!(chemin_sain("k42/eau/ete_A/1_2.webp"));
        assert!(chemin_sain("fond/mucus/teide_hiver.webp"));
        assert!(!chemin_sain("../FINI"));
        assert!(!chemin_sain("sol/../../x.webp"));
        assert!(!chemin_sain("sol/ete/0_3.vide"));
        assert!(!chemin_sain("0_3.webp"));
        assert!(!chemin_sain("a/b/c/d/0_3.webp"));
        assert!(!chemin_sain("sol//0_3.webp"));
    }

    #[test]
    fn douze_etats_pour_l_eau_quatre_sinon() {
        assert_eq!(etats("eau").len(), 12);
        assert_eq!(etats("eau")[1], "printemps_mi");
        assert_eq!(etats("sol"), ["printemps", "ete", "automne", "hiver"]);
    }

    #[test]
    fn une_planete_sans_fini_n_est_pas_servie() {
        let racine = std::env::temp_dir().join(format!("cartes-{}", std::process::id()));
        let tuiles = racine.join("teide/k421/sol/ete");
        std::fs::create_dir_all(&tuiles).unwrap();
        std::fs::write(tuiles.join("0_1.webp"), b"x").unwrap();
        assert!(lire_manifeste(&racine, "k421").planetes.is_empty());
        std::fs::write(racine.join("teide/k421/FINI"), b"").unwrap();
        let manifeste = lire_manifeste(&racine, "k421");
        let teide = &manifeste.planetes["teide"];
        assert_eq!(teide.presentes["sol/ete"].len(), 128);
        assert!(teide.presentes["sol/ete"].starts_with("01000"));
        assert_eq!(teide.presentes["k42/eau/ete_A"].len(), 32);
        assert!(teide.fonds.is_empty());
        std::fs::remove_dir_all(&racine).unwrap();
    }
}
