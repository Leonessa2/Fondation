//! Le moteur de Fondation exposé au navigateur (WebAssembly).
//!
//! Ce fichier ne contient **aucune règle** : il ne fait que passer les appels au crate `moteur`.
//! Les objets voyagent en texte JSON (mêmes types que l'API : `client/src/types/`).
//! Une demande illisible renvoie une chaîne vide.

use moteur::etat::EtatBase;
use wasm_bindgen::prelude::*;

/// D1900 : au chargement, le moteur reçoit les chiffres du jeu, déjà lus par la construction (`build.rs`).
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
pub fn demarrer() {
    macro_rules! paquet {
        ($nom:literal) => {
            include_bytes!(concat!(env!("OUT_DIR"), "/", $nom, ".bin"))
        };
    }
    moteur::donnees::fournir([
        paquet!("donnees"),
        paquet!("carte_aliare"),
        paquet!("carte_celean"),
        paquet!("barrages"),
        paquet!("places"),
    ]);
}

/// Version du moteur chargé dans le navigateur (à comparer à celle du serveur).
#[wasm_bindgen]
pub fn version_moteur() -> String {
    moteur::VERSION.to_string()
}

/// Tous les chiffres du jeu (`donnees/*.toml`) vus d'une planète ouverte aux colons (D684), au
/// format `Donnees` : sa carte, ses Métropoles, ses missions. Planète inconnue : Teide.
#[wasm_bindgen]
pub fn catalogue(planete: &str) -> String {
    serde_json::to_string(moteur::donnees::donnees_de(planete)).unwrap_or_default()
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

/// Le trajet que ferait une flotte si elle partait maintenant vers ce point de la carte (`Trajet`).
/// Chaîne vide si l'endroit est inaccessible.
#[wasm_bindgen]
pub fn trajet_flotte(etat_json: &str, flotte: u32, x: f64, y: f64, maintenant: f64) -> String {
    let Ok(etat) = serde_json::from_str::<EtatBase>(etat_json) else {
        return String::new();
    };
    let d = etat.donnees();
    let but = [x, y];
    moteur::flottes::preparer(d, &etat, flotte as usize, but, maintenant as i64)
        .and_then(|trajet| serde_json::to_string(&trajet).ok())
        .unwrap_or_default()
}

/// Le prix total le plus bas et le plus haut d'une annonce au Comptoir (`[number, number]`) ; vide : il ne s'y vend pas.
#[wasm_bindgen]
pub fn bornes_comptoir(planete: &str, objet: &str, quantite: f64) -> String {
    let d = moteur::donnees::donnees_de(planete);
    moteur::comptoir::bornes(d, objet, quantite)
        .and_then(|b| serde_json::to_string(&b).ok())
        .unwrap_or_default()
}

/// D2054 : le prix le plus bas et le plus haut d'une unité à l'étal d'une station (`cours` : ce qu'un TX de la planète vaut
/// dans sa monnaie).
#[wasm_bindgen]
pub fn bornes_etal(planete: &str, objet: &str, cours: f64) -> String {
    let d = moteur::donnees::donnees_de(planete);
    moteur::comptoir::bornes_unite(d, objet, cours)
        .and_then(|b| serde_json::to_string(&b).ok())
        .unwrap_or_default()
}

/// D2035 : pourquoi cette flotte n'a pas de trajet vers ce point (`Refus`).
#[wasm_bindgen]
pub fn refus_trajet(etat_json: &str, flotte: u32, x: f64, y: f64, maintenant: f64) -> String {
    let Ok(etat) = serde_json::from_str::<EtatBase>(etat_json) else {
        return String::new();
    };
    let refus = moteur::flottes::raison_du_refus(
        etat.donnees(),
        &etat,
        flotte as usize,
        [x, y],
        maintenant as i64,
    );
    serde_json::to_string(&refus).unwrap_or_default()
}

/// D1462 : le carburant de ce trajet, du retour et du plein le plus proche (`BilanCarburant`) ; chaîne vide sans moteur ou
/// pendant la prise en main.
#[wasm_bindgen]
pub fn bilan_carburant(etat_json: &str, flotte: u32, x: f64, y: f64, maintenant: f64) -> String {
    let Ok(etat) = serde_json::from_str::<EtatBase>(etat_json) else {
        return String::new();
    };
    let d = etat.donnees();
    moteur::flottes::bilan_carburant(d, &etat, flotte as usize, [x, y], maintenant as i64)
        .and_then(|b| serde_json::to_string(&b).ok())
        .unwrap_or_default()
}

/// D1458 : les cases que les barrages rompus inondent (1 octet par case : 1 lente, 2 fermée) ; vide s'ils tiennent.
#[wasm_bindgen]
pub fn cases_crue(etat_json: &str, maintenant: f64) -> Vec<u8> {
    let Ok(etat) = serde_json::from_str::<EtatBase>(etat_json) else {
        return Vec::new();
    };
    moteur::trajets::crue(etat.terrain(etat.donnees(), maintenant as i64))
}

/// D966 : les cases de la carte qu'une flotte au sol peut atteindre (1 octet par case, 480 × 300) ; vide pour une
/// flotte qui vole : l'écran « Se déplacer » grise le reste.
#[wasm_bindgen]
pub fn cases_atteignables(etat_json: &str, flotte: u32, maintenant: f64) -> Vec<u8> {
    let Ok(etat) = serde_json::from_str::<EtatBase>(etat_json) else {
        return Vec::new();
    };
    moteur::flottes::cases_atteignables(etat.donnees(), &etat, flotte as usize, maintenant as i64)
        .unwrap_or_default()
}

/// D1432 : l'estimation de l'attaque d'une ruche par cette flotte (`Estimation`), jouée à blanc par les règles du combat.
/// Chaîne vide si la ruche est déjà détruite.
#[wasm_bindgen]
pub fn estimer_attaque(etat_json: &str, flotte: u32, ruche: u32, maintenant: f64) -> String {
    let Ok(etat) = serde_json::from_str::<EtatBase>(etat_json) else {
        return String::new();
    };
    let d = etat.donnees();
    moteur::combat::estimer(d, &etat, flotte as usize, ruche as usize, maintenant as i64)
        .and_then(|e| serde_json::to_string(&e).ok())
        .unwrap_or_default()
}

/// D1437 : les chances de la base contre sa vague annoncée (`EstimationVague`) ; chaîne vide sans vague. L'interface peut
/// modifier une copie de l'état : « et avec cinq gardes ? ».
#[wasm_bindgen]
pub fn estimer_vague(etat_json: &str) -> String {
    let Ok(etat) = serde_json::from_str::<EtatBase>(etat_json) else {
        return String::new();
    };
    moteur::combat::estimer_vague(etat.donnees(), &etat)
        .and_then(|e| serde_json::to_string(&e).ok())
        .unwrap_or_default()
}

/// D2061 : tout ce que montre l'écran de la défense (`EcranDefense`) ; chaîne vide pendant la prise en main.
#[wasm_bindgen]
pub fn ecran_defense(etat_json: &str) -> String {
    let Ok(etat) = serde_json::from_str::<EtatBase>(etat_json) else {
        return String::new();
    };
    moteur::tranchees::assaut::ecran(etat.donnees(), &etat)
        .and_then(|e| serde_json::to_string(&e).ok())
        .unwrap_or_default()
}

/// D1606 : les fusions d'un kit de véhicule avec ce que la base possède (`FusionKits[]`, du niveau 2 au plus haut).
#[wasm_bindgen]
pub fn fusions_kit(etat_json: &str, kit: &str) -> String {
    let Ok(etat) = serde_json::from_str::<EtatBase>(etat_json) else {
        return "[]".into();
    };
    serde_json::to_string(&moteur::kits::table(etat.donnees(), &etat, kit)).unwrap_or_default()
}

/// D1628 : un plan de montage du Constructeur, déroulé dans le temps (`Deroule`, plan : `PlanMontage`).
#[wasm_bindgen]
pub fn derouler_montage(recette: &str, plan_json: &str) -> String {
    serde_json::from_str(plan_json)
        .ok()
        .and_then(|p| moteur::montages::derouler(moteur::donnees::donnees(), recette, &p))
        .and_then(|x| serde_json::to_string(&x).ok())
        .unwrap_or_default()
}

/// D1628 : le plan que l'écran ouvre d'abord pour cet objet (`PlanMontage`) : le sien, sinon celui de sa famille.
#[wasm_bindgen]
pub fn proposer_montage(etat_json: &str, recette: &str) -> String {
    serde_json::from_str::<EtatBase>(etat_json)
        .ok()
        .map(|etat| moteur::montages::proposer(etat.donnees(), &etat, recette))
        .and_then(|p| serde_json::to_string(&p).ok())
        .unwrap_or_default()
}

/// D1628 : les plans de la base : objet → [temps en part du montage d'usine, étoiles].
#[wasm_bindgen]
pub fn plans_montage(etat_json: &str) -> String {
    serde_json::from_str::<EtatBase>(etat_json)
        .ok()
        .map(|etat| moteur::montages::resume(etat.donnees(), &etat))
        .and_then(|r| serde_json::to_string(&r).ok())
        .unwrap_or_default()
}

/// D1632 : l'atelier des bras pour cette recette de l'Assembleuse (`AtelierBras`) ; vide : rien à programmer.
#[wasm_bindgen]
pub fn atelier_bras(etat_json: &str, recette: &str) -> String {
    serde_json::from_str::<EtatBase>(etat_json)
        .ok()
        .and_then(|etat| moteur::programmes::ouvrir(etat.donnees(), &etat, recette))
        .and_then(|x| serde_json::to_string(&x).ok())
        .unwrap_or_default()
}

/// D1632 : les recettes de l'Assembleuse qui se programment (le composite n'a qu'une pièce : rien à monter).
#[wasm_bindgen]
pub fn programmables(etat_json: &str) -> String {
    serde_json::from_str::<EtatBase>(etat_json)
        .ok()
        .map(|etat| moteur::programmes::programmables(etat.donnees()))
        .and_then(|r| serde_json::to_string(&r).ok())
        .unwrap_or_default()
}

/// D1632 : les programmes de la base : recette → [temps en part du montage d'usine, étoiles].
#[wasm_bindgen]
pub fn programmes(etat_json: &str) -> String {
    serde_json::from_str::<EtatBase>(etat_json)
        .ok()
        .map(|etat| moteur::programmes::resume(etat.donnees(), &etat))
        .and_then(|r| serde_json::to_string(&r).ok())
        .unwrap_or_default()
}

/// D1617 : ce que la vente laisse à l'Entrepôt : objet → quantité attendue par les ateliers et par les compagnies.
#[wasm_bindgen]
pub fn reserve_ateliers(etat_json: &str) -> String {
    serde_json::from_str::<EtatBase>(etat_json)
        .ok()
        .map(|etat| moteur::chaine::reserve(etat.donnees(), &etat))
        .and_then(|r| serde_json::to_string(&r).ok())
        .unwrap_or_default()
}

/// D1624 : combien de lignes du sous-sol gagneraient à changer de profondeur.
#[wasm_bindgen]
pub fn lignes_a_repartir(etat_json: &str, maintenant: f64) -> u32 {
    serde_json::from_str::<EtatBase>(etat_json).map_or(0, |etat| {
        moteur::recherches::repartition(etat.donnees(), &etat, maintenant as i64).len() as u32
    })
}

/// D1618 : ce que cet atelier attend et que plus rien ne prépare (`Ingredient[]`).
#[wasm_bindgen]
pub fn attendu_par(etat_json: &str, batiment: &str) -> String {
    let Ok(etat) = serde_json::from_str::<EtatBase>(etat_json) else {
        return String::new();
    };
    serde_json::from_value(serde_json::Value::String(batiment.into()))
        .ok()
        .map(|b| moteur::chaine::attendu_par(etat.donnees(), &etat, b))
        .and_then(|x| serde_json::to_string(&x).ok())
        .unwrap_or_default()
}

/// D1613 : ce qu'il faut préparer, atelier par atelier, pour cette commande (`Chaine`). Chaîne vide si l'atelier ne la fait pas.
#[wasm_bindgen]
pub fn chaine_atelier(etat_json: &str, batiment: &str, recette: &str, quantite: u32) -> String {
    let Ok(etat) = serde_json::from_str::<EtatBase>(etat_json) else {
        return String::new();
    };
    serde_json::from_value(serde_json::Value::String(batiment.into()))
        .ok()
        .and_then(|b| moteur::chaine::prevoir(etat.donnees(), &etat, b, recette, quantite).ok())
        .and_then(|c| serde_json::to_string(&c).ok())
        .unwrap_or_default()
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

/// Les commandes en cours de la Capitale de la planète de cette ville (`CommandeVille[]`, D289, D839). Liste vide
/// pour une ville inconnue.
#[wasm_bindgen]
pub fn commandes_ville(ville: &str, maintenant: f64) -> String {
    let d = moteur::donnees::PLANETES_OUVERTES
        .iter()
        .map(|p| moteur::donnees::donnees_de(p))
        .find(|d| d.ville(ville).is_some())
        .unwrap_or_else(moteur::donnees::donnees);
    let liste = moteur::commandes_metropoles::de_la_planete_de(d, ville, maintenant as i64);
    serde_json::to_string(&liste).unwrap_or_default()
}

/// Les prix du jour d'une Métropole, de n'importe quelle planète (`PrixMarche[]`, D585), avec les
/// stocks d'exotique des Métropoles (`Record<string, StockExotique>` en JSON, D287).
/// Liste vide pour une ville inconnue.
#[wasm_bindgen]
pub fn marche_ville(ville: &str, maintenant: f64, stocks: &str) -> String {
    let stocks: moteur::exotique::Stocks = serde_json::from_str(stocks).unwrap_or_default();
    // La planète qui tient cette ville parmi celles ouvertes aux colons (D684), sinon Teide.
    let d = moteur::donnees::PLANETES_OUVERTES
        .iter()
        .map(|p| moteur::donnees::donnees_de(p))
        .find(|d| d.ville(ville).is_some())
        .unwrap_or_else(moteur::donnees::donnees);
    serde_json::to_string(&moteur::vue::marche(d, ville, maintenant as i64, &stocks))
        .unwrap_or_default()
}

/// D1112 : le résumé de combat d'une structure (`ResumeCombat`) : sa sorte (`colonie`, `couvee`, `bastion`,
/// `superviseur`, `metropole`, `capitale`, `marche_noir`), son niveau, ses tourelles (liste JSON ; vide : celles de sa
/// fiche) et son état. Chaîne vide pour une sorte inconnue.
#[wasm_bindgen]
pub fn resume_structure(
    planete: &str,
    sorte: &str,
    niveau: u32,
    tourelles_json: &str,
    etat_pct: f64,
) -> String {
    let tourelles: Vec<String> = serde_json::from_str(tourelles_json).unwrap_or_default();
    let d = moteur::donnees::donnees_de(planete);
    moteur::structures::resume(d, sorte, niveau, &tourelles, etat_pct)
        .and_then(|r| serde_json::to_string(&r).ok())
        .unwrap_or_default()
}

/// D1112 : le niveau d'une couvée comme structure (la somme des niveaux de ses bâtiments).
#[wasm_bindgen]
pub fn niveau_couvee(planete: &str, niveau: u32) -> u32 {
    moteur::couvees::niveau_structure(moteur::donnees::donnees_de(planete), niveau as usize)
}

/// D1112 : les bâtiments d'État dont la somme des niveaux fait celui d'une structure (liste JSON).
#[wasm_bindgen]
pub fn batiments_structure(planete: &str, sorte: &str) -> String {
    let d = moteur::donnees::donnees_de(planete);
    serde_json::to_string(&moteur::batiments_etat::batiments_de(d, sorte)).unwrap_or_default()
}

/// D1112 : le résumé de combat d'un véhicule (`Vaisseau` → `ResumeCombat`), le même que celui des structures.
#[wasm_bindgen]
pub fn resume_vehicule(planete: &str, vaisseau_json: &str) -> String {
    let Ok(v) = serde_json::from_str::<moteur::flottes::Vaisseau>(vaisseau_json) else {
        return String::new();
    };
    let d = moteur::donnees::donnees_de(planete);
    serde_json::to_string(&moteur::structures::resume_vehicule(d, &v)).unwrap_or_default()
}

/// D1859 : ce que donnerait cette tournée du train (`GesteTournee[]` → `EssaiTournee`), ou pourquoi elle ne part pas.
#[wasm_bindgen]
pub fn essayer_tournee(etat_json: &str, gestes_json: &str, maintenant: f64) -> String {
    let (Ok(etat), Ok(gestes)) = (
        serde_json::from_str::<EtatBase>(etat_json),
        serde_json::from_str::<Vec<moteur::tournees::GesteTournee>>(gestes_json),
    ) else {
        return String::new();
    };
    let essai = moteur::tournees::essayer(&etat, &gestes, maintenant as i64);
    serde_json::to_string(&essai).unwrap_or_default()
}

/// D1859 : la ligne régulière : les gestes des premières demandes du carnet, l'une après l'autre (`GesteTournee[]`).
#[wasm_bindgen]
pub fn ligne_reguliere(etat_json: &str) -> String {
    let Ok(etat) = serde_json::from_str::<EtatBase>(etat_json) else {
        return String::new();
    };
    let Some(train) = etat.train.as_ref() else {
        return "[]".into();
    };
    let gestes = moteur::tournees::reguliere(etat.donnees(), train, &etat.carnet_fret.demandes);
    serde_json::to_string(&gestes).unwrap_or_default()
}

/// D1549 : l'épreuve de la semaine d'une ligue (`EpreuveSemaine`). Vide si la ligue n'existe pas.
#[wasm_bindgen]
pub fn epreuve_ligue(ligue: &str, maintenant: f64) -> String {
    serde_json::from_value(serde_json::Value::String(ligue.into()))
        .ok()
        .and_then(|l| {
            let semaine = moteur::effort::semaine(maintenant as i64);
            serde_json::to_string(&*moteur::epreuves_ligue::epreuve(l, semaine)).ok()
        })
        .unwrap_or_default()
}

/// D1549 : ce que vaut une réponse à cette épreuve, même incomplète (`Jugement`). Vide si elle ne se lit pas.
#[wasm_bindgen]
pub fn juger_epreuve(ligue: &str, maintenant: f64, reponse_json: &str) -> String {
    let (Ok(l), Ok(reponse)) = (
        serde_json::from_value(serde_json::Value::String(ligue.into())),
        serde_json::from_str(reponse_json),
    ) else {
        return String::new();
    };
    let semaine = moteur::effort::semaine(maintenant as i64);
    moteur::epreuves_ligue::juger(l, semaine, &reponse)
        .ok()
        .and_then(|j| serde_json::to_string(&j).ok())
        .unwrap_or_default()
}
