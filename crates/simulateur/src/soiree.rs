//! `simuler --soiree 4` : des joueurs acharnés, tous différents (`soiree.toml`), sans ligue, connectés sans interruption pendant
//! quelques heures, prise en main comprise. Chacun fait le tour de sa base toutes les `pause_min` minutes. Toutes les demi-heures,
//! sa base est mesurée, puis le chercheur de failles (`failles.rs`) essaie tous les gestes du jeu sur une copie.
//!
//! Le moteur ne connaît qu'une base à la fois : ce que le serveur tient entre les joueurs (colis, dépôts, tchat, front commun)
//! n'est pas joué ici.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use moteur::actions::{jouer_avec, prise_en_main_choisie, Action};
use moteur::donnees::Donnees;
use moteur::temps::avancer_avec;
use serde_json::{json, Value};

use crate::failles::{self, Mots, Releve};
use crate::joueur::Joueur;
use crate::mesure::Suivi;
use crate::profils::Profil;
use crate::DEBUT;

/// 20 h à Paris.
const HEURE: i64 = 19 * 3600;
const PAS_MESURE: i64 = 1800;

#[allow(clippy::too_many_arguments)]
fn une_partie(
    d: &Donnees,
    planete: &str,
    profil: &Profil,
    rang: usize,
    heures: f64,
    mots: &Mots,
    gestes: &[failles::Geste],
    suites: u32,
) -> (Value, Releve, BTreeMap<String, u32>) {
    let debut = DEBUT + HEURE + (profil.retard_min * 60.0) as i64;
    let fin = debut + (heures * 3600.0) as i64;
    let (mut etat, fin_tuto) = prise_en_main_choisie(planete, debut, profil.depart)
        .unwrap_or_else(|r| crate::arreter(&format!("prise en main : {r:?}")));
    jouer_avec(d, &mut etat, &Action::PasserTutoriel, fin_tuto)
        .unwrap_or_else(|r| crate::arreter(&format!("prise en main : {r:?}")));
    // Chacun à son emplacement de la carte.
    if !d.carte.emplacements.is_empty() {
        let e = &d.carte.emplacements[rang % d.carte.emplacements.len()];
        etat.emplacement = e.lieu;
        for f in &mut etat.flottes {
            f.position = e.point;
        }
    }
    let mut joueur = Joueur::nouveau(profil.clone(), rang as u64);
    joueur.tour_min = Some(profil.pause_min);
    let mut suivi = Suivi::nouveau();
    let mut releve = Releve::default();
    let mut serie: Vec<Value> = Vec::new();
    let mut mesure = debut + PAS_MESURE;
    let mut t = fin_tuto;
    // Le temps passé dehors (Buggy, cargos attendus) pendant ses tours.
    let mut dehors = 0;
    while t < fin {
        avancer_avec(d, &mut etat, t);
        while mesure <= t {
            if std::env::var("SIM_FOND").is_ok_and(|n| n == profil.nom) {
                montrer_le_fer(d, &etat, (mesure - debut) / 60);
            }
            serie.push(json!({
                "min": (mesure - debut) / 60,
                "tx": etat.tx,
                "niveau": etat.niveau_base(),
                "points": moteur::vue::points(&etat),
                "ventes": etat.ventes_tx,
                "fortune": failles::fortune(d, &etat, mots).round(),
            }));
            let graine = 0x9E37_79B9_7F4A_7C15 ^ ((rang as u64 + 1) << 32) ^ mesure as u64;
            releve.joindre(failles::chercher(
                d,
                &etat,
                t,
                mots,
                gestes,
                (suites, graine),
            ));
            mesure += PAS_MESURE;
        }
        let apres = joueur.jouer(d, &mut etat, t, &mut suivi);
        etat.vu_le = apres;
        suivi.mesurer(d, &etat, apres, debut, true);
        dehors += apres - t;
        t = apres + (profil.pause_min * 60.0) as i64;
    }
    avancer_avec(d, &mut etat, t.max(fin));
    // Le plus long moment sans une seule décision.
    let mut heures_d: Vec<i64> = vec![fin_tuto];
    heures_d.extend(suivi.decisions.iter().copied().filter(|x| *x <= fin));
    heures_d.push(fin);
    heures_d.sort_unstable();
    let trous: Vec<(i64, i64)> = heures_d
        .windows(2)
        .map(|w| (w[1] - w[0], w[0] - debut))
        .collect();
    let long = trous.iter().copied().max().unwrap_or_default();
    let vide: i64 = trous.iter().map(|x| x.0).filter(|x| *x > 900).sum();
    let bilan = json!({
        "nom": profil.nom,
        "planete": planete,
        "pause_min": profil.pause_min,
        "reserve_tx": profil.reserve_tx,
        "prise_en_main_min": (fin_tuto - debut) as f64 / 60.0,
        "tx": etat.tx,
        "niveau": etat.niveau_base(),
        "commandement": etat.niveau(moteur::types::IdBatiment::Commandement),
        "points": moteur::vue::points(&etat),
        "ventes": etat.ventes_tx.round(),
        "fortune": failles::fortune(d, &etat, mots).round(),
        "tours": suivi.connexions,
        "decisions": heures_d.len() - 2,
        "trou_max_min": long.0 / 60,
        "trou_a_min": long.1 / 60,
        "vide_min": vide / 60,
        "dehors_min": dehors / 60,
        "trouvailles": joueur.trouvailles,
        "vagues": suivi.vagues,
        "vagues_perdues": suivi.vagues_perdues,
        "degats_pct": etat.degats_pct.round(),
        "carnet": joueur.buts.iter().map(|(b, x)| (b.clone(), (x - debut) / 60)).collect::<BTreeMap<_, _>>(),
        "carnet_total": d.carnet.buts.len(),
        "jalons_min": suivi.jalons.iter().map(|(k, j)| (k.clone(), (j * 1440.0).round())).collect::<BTreeMap<_, _>>(),
        "blocages": suivi.blocages,
        "refus": suivi.refus,
        "gestes": suivi.gestes,
        "batiments": etat.batiments.iter().map(|(k, b)| (format!("{k:?}"), b.niveau)).collect::<BTreeMap<_, _>>(),
        "serie": serie,
    });
    (bilan, releve, suivi.gestes)
}

pub fn jouer(
    planetes: &BTreeMap<String, Donnees>,
    defaut: &str,
    profils: &[Profil],
    heures: f64,
    sortie: &Path,
) {
    // SIM_FAILLES : suites de gestes essayées à chaque demi-heure de chaque joueur (0 : pas de chercheur).
    let suites: u32 = std::env::var("SIM_FAILLES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(20);
    let gestes = failles::gestes();
    let mots: BTreeMap<&str, Mots> = planetes
        .iter()
        .map(|(n, d)| (n.as_str(), Mots::lire(d)))
        .collect();
    // Les plantages essayés exprès ne s'écrivent pas à l'écran.
    std::panic::set_hook(Box::new(|_| {}));
    let suivant = std::sync::atomic::AtomicUsize::new(0);
    let rendus = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| (n.get() / 2).max(1)) {
            let (suivant, rendus, gestes, mots) = (&suivant, &rendus, &gestes, &mots);
            std::thread::Builder::new()
                .stack_size(64 << 20)
                .spawn_scoped(s, move || loop {
                    let i = suivant.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(p) = profils.get(i) else { break };
                    let nom = p.planete.as_deref().unwrap_or(defaut);
                    let r = une_partie(
                        &planetes[nom],
                        nom,
                        p,
                        i,
                        heures,
                        &mots[nom],
                        gestes,
                        suites,
                    );
                    rendus.lock().expect("rendus").push((i, r));
                })
                .expect("fil");
        }
    });
    let mut rendus = rendus.into_inner().expect("rendus");
    rendus.sort_by_key(|(i, _)| *i);
    if rendus.len() < profils.len() {
        crate::arreter("une partie s'est arrêtée sur une erreur du jeu");
    }
    let mut total = Releve::default();
    let mut faits: BTreeSet<String> = BTreeSet::new();
    let mut bilans = Vec::new();
    println!("joueur                     planète  tuto  niv Cmd     TX  ventes  fortune  déc. trou  à   vide dehors carnet");
    for (_, (b, r, g)) in rendus {
        println!(
            "{:<26} {:<7} {:>5.0} {:>4} {:>3} {:>6} {:>7} {:>8} {:>5} {:>4} {:>4} {:>4} {:>5}  {}/{}",
            b["nom"].as_str().unwrap_or(""),
            b["planete"].as_str().unwrap_or(""),
            b["prise_en_main_min"].as_f64().unwrap_or(0.0),
            b["niveau"],
            b["commandement"],
            b["tx"],
            b["ventes"].as_f64().unwrap_or(0.0),
            b["fortune"].as_f64().unwrap_or(0.0),
            b["decisions"],
            b["trou_max_min"],
            b["trou_a_min"],
            b["vide_min"],
            b["dehors_min"],
            b["carnet"].as_object().map_or(0, |c| c.len()),
            b["carnet_total"],
        );
        total.joindre(r);
        faits.extend(g.into_keys());
        bilans.push(b);
    }
    let noms: BTreeSet<&str> = gestes.iter().map(|g| g.nom.as_str()).collect();
    let jamais_tentes: Vec<&&str> = noms
        .iter()
        .filter(|n| !total.tentes.contains(**n))
        .collect();
    let oublies: Vec<&String> = total
        .acceptes
        .keys()
        .filter(|n| !faits.contains(*n))
        .collect();
    println!(
        "\nGestes du jeu : {} · faits par les joueurs : {} · acceptés au chercheur : {} · essais : {}",
        noms.len(),
        faits.len(),
        total.acceptes.len(),
        total.essais
    );
    println!("Possibles, mais jamais faits par les joueurs : {oublies:?}");
    println!("Jamais essayés : {jamais_tentes:?}");
    println!("\nPLANTAGES");
    for (g, (n, x)) in &total.plantages {
        println!("  {g} ×{n} : {x}");
    }
    println!("IMPOSSIBLES");
    for (g, (n, x)) in &total.impossibles {
        println!("  {g} ×{n} : {x}");
    }
    println!("VALEUR CRÉÉE (à relire : un cadeau prévu en fait partie)");
    for (g, (n, v, x)) in &total.gains {
        println!("  {g} ×{n}, jusqu'à {v:.0} TX : {x}");
    }
    let rapport = json!({
        "heures": heures,
        "joueurs": bilans,
        "gestes": noms.len(),
        "gestes_faits": faits,
        "gestes_possibles": total.acceptes,
        "essais": total.essais,
        "plantages": total.plantages,
        "impossibles": total.impossibles,
        "gains": total.gains,
    });
    std::fs::create_dir_all(sortie)
        .and_then(|()| {
            std::fs::write(
                sortie.join("soiree.json"),
                serde_json::to_string_pretty(&rapport).expect("json"),
            )
        })
        .unwrap_or_else(|e| crate::arreter(&format!("{}: {e}", sortie.display())));
}

/// SIM_FOND=<nom> : à chaque demi-heure, ce qui coule dans sa chaîne du fer.
fn montrer_le_fer(d: &Donnees, etat: &moteur::etat::EtatBase, minute: i64) {
    use moteur::types::IdBatiment::{Fonderie, Foreuse, Raffinerie};
    let b = moteur::bilan::calculer_avec(d, etat);
    for id in [Foreuse, Raffinerie, Fonderie] {
        eprintln!("{minute} {id:?} {:?}", b.machines.get(&id));
    }
    eprintln!(
        "{minute} robots {:?} cpu {}/{} · {:.0}/{:.0} MW · ferrite {:.1} lingots {:.1} roche {:.0} · raffinerie {:?} · fonderie {:?}",
        etat.foreuse.robots,
        b.cpu_utilise,
        b.cpu_total,
        b.demande_mw,
        b.centrale.net_mw,
        etat.stock("ferrite"),
        etat.stock("lingot_fer"),
        etat.stock("roche_brute"),
        etat.raffinerie,
        etat.fonderie
    );
}
