//! `simuler --trouvailles` : D1826 (Preda, 23/12), ce que valent les trouvailles de la cartographie et les butins des
//! événements, au niveau du Commandement. D'abord la valeur d'une trouvaille (tout revendu au meilleur prix), puis dix jours
//! de vraies sorties en Buggy : trois connexions par jour, trente minutes chacune, tout ce qui est rapporté est vendu.
//!
//! Simplifications : le Buggy est plein et réparé à chaque départ, et sa base est vidée après
//! chaque vente. Ce qui ne se revend pas (kits, carburant, survivants) compte pour zéro.

use std::collections::BTreeMap;

use moteur::actions::{jouer_avec, prise_en_main_jouee, Action};
use moteur::donnees::Donnees;
use moteur::interet::{contenu_adapte, rares_trouves, SorteInteret};
use moteur::temps::avancer_avec;
use moteur::types::IdBatiment;

use crate::joueur::Joueur;
use crate::profils::Profil;
use crate::DEBUT;

const NIVEAUX: [u32; 9] = [0, 4, 5, 10, 15, 20, 30, 50, 100];
const TIRAGES: i64 = 4_000;
/// La soute d'usine, et celle d'un Buggy qu'on a bien monté (niveau de son équipement).
const SOUTES: [u32; 2] = [1, 30];
const JOURS: i64 = 10;
const CONNEXIONS: [i64; 3] = [8, 13, 20];

/// Le meilleur prix de rachat d'un objet (TX), toutes compagnies confondues ; 0 si personne n'en veut.
fn rachat(d: &Donnees, objet: &str) -> f64 {
    let prix = d.metropole.articles.iter().filter(|a| a.objet == objet);
    prix.filter_map(|a| a.vente).fold(0.0, f64::max)
}

fn valeur(d: &Donnees, contenu: &BTreeMap<String, f64>) -> f64 {
    contenu.iter().map(|(o, q)| q * rachat(d, o)).sum()
}

/// L'objet qui pèse le plus dans cette valeur, avec sa part.
fn premier(d: &Donnees, contenu: &BTreeMap<String, f64>) -> String {
    let total = valeur(d, contenu).max(1e-9);
    contenu
        .iter()
        .map(|(o, q)| (o, q * rachat(d, o) / total * 100.0))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map_or(String::new(), |(o, part)| format!("{o} {part:.0} %"))
}

/// Ce qu'une sorte donne en moyenne à ce niveau : son contenu, ses raretés et la table des butins.
fn moyenne(d: &Donnees, sorte: &SorteInteret, niveau: u32) -> BTreeMap<String, f64> {
    let mut etat = moteur::etat::EtatBase::neuve(0);
    if let Some(b) = etat.batiments.get_mut(&IdBatiment::Commandement) {
        b.niveau = niveau;
    }
    let mut total = contenu_adapte(d, sorte, niveau);
    for g in 0..TIRAGES {
        let mut plus = rares_trouves(sorte, g * 7_919, "banc");
        let table = moteur::butins::tirer(d, &etat, &sorte.id, g * 7_919, "banc");
        moteur::butins::ajouter(&mut plus, table);
        for (objet, q) in plus {
            *total.entry(objet).or_insert(0.0) += q / TIRAGES as f64;
        }
    }
    total
}

/// Dix jours de sorties d'un joueur dont le Commandement est à ce niveau : trouvailles par jour, et ce qu'il rapporte.
fn journees(d: &Donnees, niveau: u32, soute: u32) -> Result<(f64, BTreeMap<String, f64>), String> {
    let (mut etat, t) = prise_en_main_jouee(&d.planete, DEBUT).map_err(|r| format!("{r:?}"))?;
    jouer_avec(d, &mut etat, &Action::PasserTutoriel, t).map_err(|r| format!("{r:?}"))?;
    let profil: Profil = toml::from_str(
        "nom = \"banc\"\ndescription = \"\"\nheures = []\nexplore = true\nexploration_min = 30.0",
    )
    .map_err(|e| e.to_string())?;
    let mut joueur = Joueur::nouveau(profil, u64::from(niveau));
    let base = etat.position(d);
    let depart = etat.entrepot.clone();
    let mut libre = t;
    for jour in 1..=JOURS {
        for h in CONNEXIONS {
            let t = (DEBUT + jour * 86_400 + h * 3_600).max(libre + 60);
            avancer_avec(d, &mut etat, t);
            etat.batiments
                .get_mut(&IdBatiment::Commandement)
                .ok_or("Commandement")?
                .niveau = niveau;
            etat.entrepot.clone_from(&depart);
            etat.points_interet.clear();
            let f = etat.flottes.first_mut().ok_or("pas de flotte")?;
            (f.position, f.trajet) = (base, None);
            f.soute.clear();
            f.soute.insert("carburant".into(), f.reservoir_max_kg(d));
            f.vaisseaux.iter_mut().for_each(|v| v.degats_pct = 0.0);
            // Savanah au poste de Navigation.
            let poste = f.vaisseaux.first_mut().ok_or("pas de véhicule")?;
            poste.niveaux.insert("soute".into(), soute);
            let poste = poste.contenus.entry("veh_poste".into()).or_default();
            poste.insert("charly".into(), 1.0);
            libre = joueur.sortir(d, &mut etat, t);
            // L'Entrepôt trop petit ou le retour trop long : ce qui reste en soute compte aussi.
            for (objet, q) in &etat.flottes[0].soute {
                *joueur.butin.entry(objet.clone()).or_insert(0.0) += q;
            }
        }
    }
    let jours = JOURS as f64;
    let mut butin = joueur.butin;
    butin.retain(|o, _| !d.liquide(o));
    butin.values_mut().for_each(|q| *q /= jours);
    Ok((f64::from(joueur.trouvailles) / jours, butin))
}

pub fn tableau(d: &Donnees) {
    let evenements = d.evenements.sortes.iter().filter(|s| !s.contenu.is_empty());
    let sortes: Vec<SorteInteret> = d
        .flottes
        .sortes_interet
        .iter()
        .cloned()
        .chain(evenements.map(|s| SorteInteret {
            id: s.id.clone(),
            contenu: s.contenu.clone(),
            tempete: false,
            rares: BTreeMap::new(),
            poids: 0.0,
        }))
        .collect();
    println!("Valeur moyenne d'une trouvaille (TX, tout revendu), et l'objet qui y pèse le plus");
    for s in &sortes {
        for n in NIVEAUX {
            let c = moyenne(d, s, n);
            println!(
                "{:<11} n{n:<4} {:>8.0} TX  {}",
                s.id,
                valeur(d, &c),
                premier(d, &c)
            );
        }
    }
    for soute in SOUTES {
        println!("\nSorties en Buggy, soute de niveau {soute} : trois par jour, {JOURS} jours");
        std::thread::scope(|s| {
            let fils = NIVEAUX.map(|n| (n, s.spawn(move || journees(d, n, soute))));
            for (n, fil) in fils {
                match fil.join().unwrap_or_else(|_| Err("arrêt".into())) {
                    Ok((nombre, butin)) => println!(
                        "n{n:<4} {nombre:>5.1} trouvailles/j  {:>8.0} TX/j  {}",
                        valeur(d, &butin),
                        premier(d, &butin)
                    ),
                    Err(e) => println!("n{n:<4} pas mesuré : {e}"),
                }
            }
        });
    }
}
