//! Simulateur d'équilibrage : plusieurs joueurs automatiques jouent leur base pendant des semaines réelles, avec
//! les vraies règles du moteur (`temps::avancer_avec`, `actions::jouer`), et l'outil écrit un rapport HTML et les
//! chiffres en JSON. Rien ne touche au jeu en ligne : tout se passe en mémoire, en quelques secondes.
//!
//! ```text
//! cargo run --release -p simulateur -- [--jours 90] [--planete teide] [--sortie simulation] [--profils fichier.toml]
//! ```
//!
//! Les joueurs sont décrits dans `profils.toml` (à côté de ce fichier) : quand ils se connectent, et ce qu'ils
//! privilégient. Chaque connexion : la base avance jusqu'à l'heure, le joueur fait ce qu'il peut (vendre, acheter,
//! recharger, réparer, améliorer), puis se déconnecte. Une mesure est prise chaque jour à minuit et à chaque connexion.

mod chaine;
mod excavation;
mod failles;
mod joueur;
mod logistic;
mod mesure;
mod metiers;
mod profils;
mod raids;
mod rapport;
mod regles;
mod soiree;
mod trader;
mod tranchees;
mod tricheurs;
mod trouvailles;
mod vagues;
mod vrai;
mod worker;

use std::path::PathBuf;

use moteur::actions::{jouer_avec, prise_en_main_jouee, Action};
use moteur::donnees::donnees_de;
use moteur::temps::avancer_avec;

use crate::joueur::Joueur;
use crate::mesure::Suivi;
use crate::profils::Profils;

/// Lundi 14 décembre 2026, 0 h UTC : le début de la simulation (un début de saison).
pub const DEBUT: i64 = 1_797_206_400;
const JOUR: i64 = 86_400;

struct Options {
    jours: u32,
    planete: String,
    sortie: PathBuf,
    profils: Option<PathBuf>,
    regles: Vec<String>,
    vagues: bool,
    chaine: bool,
    worker: bool,
    metiers: bool,
    trader: bool,
    logistic: bool,
    tricheurs: bool,
    petites: bool,
    placements: bool,
    trouvailles: bool,
    soiree: Option<f64>,
    /// Avec `--soiree` : sur le vrai serveur (src/vrai.rs).
    vrai: bool,
}

fn options() -> Options {
    let mut o = Options {
        jours: 90,
        planete: "teide".into(),
        sortie: PathBuf::from("simulation"),
        profils: None,
        regles: Vec::new(),
        vagues: false,
        chaine: false,
        worker: false,
        metiers: false,
        trader: false,
        logistic: false,
        tricheurs: false,
        petites: false,
        placements: false,
        trouvailles: false,
        soiree: None,
        vrai: false,
    };
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut valeur = || {
            args.next()
                .unwrap_or_else(|| arreter(&format!("{a} : valeur manquante")))
        };
        match a.as_str() {
            "--jours" => {
                o.jours = valeur()
                    .parse()
                    .unwrap_or_else(|_| arreter("--jours : un nombre"))
            }
            "--planete" => o.planete = valeur(),
            "--sortie" => o.sortie = PathBuf::from(valeur()),
            "--profils" => o.profils = Some(PathBuf::from(valeur())),
            "--vagues" => o.vagues = true,
            "--chaine" => o.chaine = true,
            "--worker" => o.worker = true,
            "--metiers" => o.metiers = true,
            "--trader" => o.trader = true,
            "--logistic" => o.logistic = true,
            "--tricheurs" => o.tricheurs = true,
            "--petites" => o.petites = true,
            "--placements" => o.placements = true,
            "--trouvailles" => o.trouvailles = true,
            "--vrai" => o.vrai = true,
            "--soiree" => {
                o.soiree = Some(
                    valeur()
                        .parse()
                        .unwrap_or_else(|_| arreter("--soiree : un nombre d'heures")),
                )
            }
            "--regle" => o.regles.push(valeur()),
            "--aide" | "-h" | "--help" => {
                println!("simuler [--jours 90] [--planete teide] [--sortie simulation] [--profils fichier.toml] [--regle fichier.chemin=valeur]… [--vagues] [--chaine] [--worker] [--metiers] [--trader] [--logistic] [--tricheurs] [--petites] [--placements] [--trouvailles] [--soiree 4 [--vrai]]");
                std::process::exit(0);
            }
            autre => arreter(&format!("option inconnue : {autre}")),
        }
    }
    o
}

fn arreter(message: &str) -> ! {
    eprintln!("simuler : {message}");
    std::process::exit(2);
}

/// D2034 : les Trésors des planètes, communs aux joueurs simulés : ce que l'État encaisse, et les primes qu'il paie.
#[derive(Default)]
struct Tresors {
    caisses: std::collections::BTreeMap<String, i64>,
    recettes: i64,
    primes: std::collections::BTreeMap<String, i64>,
    /// Le plus que l'État ait dû d'un coup à un colon, faute d'argent.
    retard: i64,
}

impl Tresors {
    fn compter(&mut self, etat: &mut moteur::etat::EtatBase, t: i64) {
        for (planete, tx) in std::mem::take(&mut etat.taxes_tresor) {
            *self.caisses.entry(planete).or_default() += tx;
            self.recettes += tx;
        }
        let caisse = self.caisses.entry(etat.planete.clone()).or_default();
        let avant = etat.primes_dues.clone();
        etat.caisse.tresor_tx = *caisse;
        *caisse -= moteur::tresor::regler(etat, t);
        etat.caisse = Default::default();
        for (motif, du) in avant {
            let reste = etat.primes_dues.get(&motif).copied().unwrap_or(0);
            *self.primes.entry(motif).or_default() += du - reste;
        }
        self.retard = self.retard.max(etat.primes_dues.values().sum());
    }

    fn dire(&self, dues: i64, colons: usize, jours: f64) {
        let par = |tx: i64| tx as f64 / jours / colons.max(1) as f64;
        eprintln!(
            "Trésor, par jour et par colon : {:.0} TX de recettes, {:.0} TX de primes · en caisse {:?} · encore dû {dues} TX, au pire {} TX à un colon",
            par(self.recettes),
            par(self.primes.values().sum()),
            self.caisses,
            self.retard
        );
        for (motif, tx) in &self.primes {
            eprintln!("  {motif} : {:.0} TX", par(*tx));
        }
    }
}

/// SIM_FORCE=1 : certains jours, ce que vaut la base contre des hordes de plus en plus fortes (D1588 : pour régler les doses).
fn defense_du_jour(
    d: &moteur::donnees::Donnees,
    etat: &moteur::etat::EtatBase,
    nom: &str,
    jour: i64,
    t: i64,
) {
    const FORCES: [f64; 9] = [0.25, 0.4, 0.6, 0.9, 1.3, 1.8, 2.5, 3.5, 5.0];
    if std::env::var("SIM_FORCE").is_err()
        || ![0, 1, 2, 3, 5, 7, 10, 14, 21, 30, 45, 60, 90].contains(&jour)
    {
        return;
    }
    // Le bouclier est levé quand une horde approche.
    let etat = &{
        let mut e = etat.clone();
        e.bouclier = true;
        e
    };
    // Seize attaques du jour d'affilée, de nids jeunes et vieux : leur taille suit les précédentes (D2061), la base est remise
    // en état entre deux. Les six premières installent la taille, les dix autres comptent.
    let jeune = moteur::couvees::niveau_min();
    let r = &d.tranchees.horde;
    let mut e = etat.clone();
    let mut moral = e.tranchees.moral.unwrap_or(1.0);
    let (mut tenues, mut degats) = (0, 0.0);
    for k in 0..16_i64 {
        e.tranchees.moral = Some(moral);
        let n = [jeune, 3 * jeune, 10 * jeune][k as usize % 3];
        let u = moteur::hordes::unites(d, n, k % 4 == 3);
        let quand = t + k * 7_919;
        let h = moteur::hordes::a_sa_mesure(d, &e, &u, quand);
        let (_, i) = moteur::tranchees::assaut::jouer_horde(d, &e, 0, &h, quand, None);
        let x = if i.tenue { r.tenue_x } else { r.passee_x };
        moral = (moral * x).clamp(r.moral[0], r.moral[1]);
        if k >= 6 {
            tenues += i32::from(i.tenue);
            degats += i.degats / 10.0;
        }
    }
    eprintln!(
        "FORCE {nom} j{jour} base {} · attaques du jour tenues : {tenues} sur 10 · {degats:.1} de dégâts · taille ×{moral:.2} · {} tuiles · {} pièges · {} tourelles{} · Périmètre {} · {} TX",
        etat.niveau_base(),
        etat.tranchees.tuiles.len(),
        etat.tranchees
            .tuiles
            .iter()
            .flat_map(|x| x.split(' ').skip(3))
            .filter(|x| *x != "-")
            .count(),
        etat.tourelles.len(),
        match etat.tranchees.tours.len() {
            0 => String::new(),
            n => format!(", dont {n} en chantier"),
        },
        etat.niveau(moteur::types::IdBatiment::Perimetre),
        etat.tx
    );
    if std::env::var("SIM_FORCE").is_ok_and(|x| x == "jour") {
        return;
    }
    for m in &d.missions.missions {
        let Some(dose) = m.toxine.as_ref().filter(|x| x.force > 0.0) else {
            continue;
        };
        let Some(ruche) = moteur::toxine::choisir(d, etat, dose.nid, t) else {
            continue;
        };
        let chances: Vec<String> = FORCES
            .iter()
            .map(|&force| {
                let mut dose = dose.clone();
                dose.force = force;
                let h = moteur::toxine::horde(d, etat, &dose, (ruche, false), t, usize::MAX);
                let c = moteur::toxine::chances(d, etat, ruche, &h, t);
                format!("{force}:{:.0}", c.repoussee_pct)
            })
            .collect();
        let la_sienne = moteur::toxine::horde(d, etat, dose, (ruche, false), t, usize::MAX);
        eprintln!(
            "FORCE {nom} j{jour} {} · {} tourelles {:?} · {} · sa dose : {la_sienne:?}",
            m.id,
            etat.tourelles.len(),
            etat.tourelles.iter().max(),
            chances.join(" ")
        );
    }
}

fn main() {
    let o = options();
    let profils = match &o.profils {
        Some(chemin) => std::fs::read_to_string(chemin)
            .unwrap_or_else(|e| arreter(&format!("{}: {e}", chemin.display()))),
        None if o.soiree.is_some() => include_str!("../soiree.toml").to_string(),
        None => include_str!("../profils.toml").to_string(),
    };
    let profils: Profils =
        toml::from_str(&profils).unwrap_or_else(|e| arreter(&format!("profils : {e}")));
    // D1319 : chaque planète des joueurs, avec les mêmes --regle.
    let mut planetes: std::collections::BTreeMap<String, moteur::donnees::Donnees> =
        Default::default();
    let mut noms = vec![o.planete.clone()];
    noms.extend(profils.joueur.iter().filter_map(|p| p.planete.clone()));
    for nom in noms {
        if planetes.contains_key(&nom) {
            continue;
        }
        if !moteur::donnees::PLANETES_OUVERTES.contains(&nom.as_str()) {
            arreter(&format!("planète inconnue : {nom}"));
        }
        let mut donnees = donnees_de(&nom).clone();
        for regle in &o.regles {
            regles::appliquer(&mut donnees, regle)
                .unwrap_or_else(|e| arreter(&format!("--regle {e}")));
        }
        planetes.insert(nom, donnees);
    }
    let d = &planetes[&o.planete];
    if let (Some(heures), true) = (o.soiree, o.vrai) {
        vrai::lancer(&planetes, &o.planete, &profils.joueur, heures, &o.sortie);
        return;
    }
    if let Some(heures) = o.soiree {
        soiree::jouer(&planetes, &o.planete, &profils.joueur, heures, &o.sortie);
        return;
    }
    if o.vagues {
        vagues::tableau(d);
        return;
    }
    if o.chaine {
        chaine::tableau(d, &[1, 10]);
        return;
    }
    if o.worker {
        worker::tableau(d, i64::from(o.jours));
        return;
    }
    if o.metiers {
        metiers::tableau(d);
        return;
    }
    if o.tricheurs {
        tricheurs::tableau(d);
        return;
    }
    if o.placements {
        trader::tableau_placements(d);
        return;
    }
    if o.petites {
        trader::tableau_petites(d);
        return;
    }
    if o.logistic {
        logistic::tableau(d);
        return;
    }
    if o.trader {
        trader::tableau(d);
        return;
    }
    if o.trouvailles {
        trouvailles::tableau(d);
        return;
    }
    let fin = DEBUT + i64::from(o.jours) * JOUR;

    let mut joueurs: Vec<raids::Colon> = Vec::new();
    // SIM_SEUL="acharné|Trader" : ces joueurs-là seulement, avec le même hasard ; plusieurs essais tournent ainsi côte à côte
    // (un raid ne touche alors que les joueurs du même essai).
    let seuls = std::env::var("SIM_SEUL").ok();
    let garde = |nom: &str| {
        seuls
            .as_ref()
            .is_none_or(|s| s.split('|').any(|x| nom.contains(x)))
    };
    let choisis = profils.joueur.iter().enumerate();
    for (rang, profil) in choisis.filter(|(_, p)| garde(&p.nom)) {
        // Chaque joueur arrive au début, et passe la prise en main (on ne simule que le jeu libre).
        // La prise en main jouée en entier, comme un joueur pressé (quelques minutes), puis le jeu libre.
        let planete = profil.planete.clone().unwrap_or_else(|| o.planete.clone());
        let (mut etat, fin_tuto) = prise_en_main_jouee(&planete, DEBUT)
            .unwrap_or_else(|r| arreter(&format!("prise en main : {r:?}")));
        jouer_avec(
            &planetes[&planete],
            &mut etat,
            &Action::PasserTutoriel,
            fin_tuto,
        )
        .unwrap_or_else(|r| arreter(&format!("prise en main : {r:?}")));
        // D1364 : SIM_EMPLACEMENT=<lieu> : la base à un vrai emplacement de la carte, au lieu de celui d'essai.
        if let Some(e) = std::env::var("SIM_EMPLACEMENT")
            .ok()
            .and_then(|l| l.parse().ok())
            .and_then(|l| planetes[&planete].emplacement(l))
        {
            etat.emplacement = e.lieu;
            for f in &mut etat.flottes {
                f.position = e.point;
            }
        }
        let joueur = Joueur::nouveau(profil.clone(), rang as u64);
        let suivi = Suivi::nouveau();
        joueurs.push((joueur, etat, suivi, planete));
    }

    // D1319 : les connexions de tous les joueurs dans l'ordre du temps (les raids lient deux bases).
    let mut agenda: Vec<(i64, usize)> = Vec::new();
    for (i, (joueur, _, _, _)) in joueurs.iter_mut().enumerate() {
        agenda.extend(joueur.connexions(DEBUT, fin).into_iter().map(|t| (t, i)));
    }
    agenda.sort_unstable();
    let mut minuits = vec![DEBUT; joueurs.len()];
    let mut libres = vec![DEBUT; joueurs.len()];
    let mut securisee = vec![i64::MIN; joueurs.len()];
    let mut metiers: Vec<metiers::Metier> =
        joueurs.iter().map(|_| metiers::Metier::nouveau()).collect();
    // D1850 : le marché des actions, commun à tous.
    let mut place = trader::Place::ouvrir(&planetes[&o.planete], DEBUT, 1, 1);
    let mut tresors = Tresors::default();
    for (t, i) in agenda {
        {
            let d = &planetes[&joueurs[i].3];
            let (joueur, etat, suivi, _) = &mut joueurs[i];
            let (minuit, libre) = (&mut minuits[i], &mut libres[i]);
            // Encore en sortie de la connexion d'avant.
            if t <= *libre {
                continue;
            }
            // Les mesures de minuit tombées avant cette connexion.
            while *minuit <= t {
                avancer_avec(d, etat, *minuit);
                suivi.mesurer(d, etat, *minuit, DEBUT, false);
                defense_du_jour(
                    d,
                    etat,
                    &joueur.profil.nom,
                    (*minuit - DEBUT) / JOUR,
                    *minuit,
                );
                *minuit += JOUR;
            }
            avancer_avec(d, etat, t);
            tresors.compter(etat, t);
            // D929 : l'Excavation déjà pleine à l'arrivée du joueur (D887) : elle ne fore plus depuis un moment.
            let b = moteur::bilan::calculer_avec(d, etat);
            let pleine = b
                .machines
                .get(&moteur::types::IdBatiment::Foreuse)
                .and_then(|m| m.frein)
                == Some(moteur::bilan::Frein::StockagePlein);
            suivi.excavation_pleine += u32::from(pleine);
            // D930 : une ligne de la Centrale à court de combustible (Q-K139).
            let a_sec = b
                .centrale
                .lignes
                .iter()
                .any(|l| l.chaudieres_a_sec > 0 && l.vapeur_th <= 0.0);
            suivi.centrale_a_sec += u32::from(a_sec);
            metiers::mettre_de_cote(joueur, etat, &mut metiers[i]);
            *libre = joueur.jouer(d, etat, t, suivi);
            // D1180 : comme le serveur à chaque action, la dernière action du colon (7 jours sans rien : abandonnée).
            etat.vu_le = *libre;
            // D1825 : un Raider ou un Support vit aussi de sa flotte.
            metiers::jouer(d, joueur, etat, &mut metiers[i], *libre);
            // D1850 : un Trader vit de sa Bourse.
            trader::jouer(d, etat, &mut place, *libre);
            // D1859 : un Logistic part en tournée.
            logistic::jouer(d, etat, *libre);
            logistic::depanner(d, etat, *libre);
            tresors.compter(etat, *libre);
            suivi.mesurer(d, etat, *libre, DEBUT, true);
        }
        // D1319 : en fin de connexion, le pillard part raider une autre planète ; sa flotte est prise le temps du saut.
        let retour = raids::raider(&planetes, &mut joueurs, i, libres[i], &mut securisee);
        libres[i] = libres[i].max(retour.min(libres[i] + 2 * JOUR));
    }
    let dues = joueurs
        .iter()
        .map(|j| j.1.primes_dues.values().sum::<i64>());
    tresors.dire(dues.sum(), joueurs.len(), o.jours as f64);
    for (i, (joueur, etat, suivi, planete)) in joueurs.iter_mut().enumerate() {
        let d = &planetes[planete.as_str()];
        let mut minuit = minuits[i];
        while minuit <= fin {
            avancer_avec(d, etat, minuit);
            suivi.mesurer(d, etat, minuit, DEBUT, false);
            minuit += JOUR;
        }
        eprintln!(
            "{:<14} niveau de base {:>4} · {:>9} TX · {} connexions · {} épreuve(s), {} médaille(s)",
            joueur.profil.nom,
            etat.niveau_base(),
            etat.tx,
            suivi.connexions,
            etat.epreuves.len(),
            moteur::epreuves::medailles(d, etat)
        );
        let premieres: Vec<String> = joueur
            .premieres
            .iter()
            .map(|(quoi, t)| format!("{quoi} j{:.1}", (*t - DEBUT) as f64 / 86_400.0))
            .collect();
        eprintln!("  premières fois : {}", premieres.join(" · "));
        if etat.installe(moteur::types::IdBatiment::Bourse) {
            place.montrer(d, etat);
            eprintln!(
                "  Bourse niveau {} : {:.0} TX d’actions et d’autres monnaies",
                etat.niveau(moteur::types::IdBatiment::Bourse),
                trader::valeur(d, etat, fin)
            );
        }
        if metiers[i].depense > 0.0 {
            eprintln!("  {}", metiers[i].resume());
        }
        // D1520 : le carnet, but par but, et le jour où chacun est atteint.
        let mut buts: Vec<(i64, &str)> =
            joueur.buts.iter().map(|(b, t)| (*t, b.as_str())).collect();
        buts.sort_unstable();
        let buts: Vec<String> = buts
            .iter()
            .map(|(t, b)| format!("{b} j{:.1}", (*t - DEBUT) as f64 / 86_400.0))
            .collect();
        eprintln!(
            "  carnet {}/{} : {}",
            buts.len(),
            d.carnet.buts.len(),
            buts.join(" · ")
        );
        if std::env::var("SIM_TRACE").is_ok_and(|n| n == joueur.profil.nom) {
            let mut contenu: Vec<(&String, f64)> = etat
                .entrepot
                .iter()
                .map(|(o, q)| (o, q * d.poids_kg(o)))
                .collect();
            contenu.sort_by(|a, b| b.1.total_cmp(&a.1));
            eprintln!("Entrepôt (kg) : {:?}", &contenu[..contenu.len().min(12)]);
            let b = moteur::bilan::calculer_avec(d, etat);
            eprintln!("Centrale : niveau {} · lignes {:?} · stock {:?} · charge {} · net {:.1} MW · demande {:.1}", etat.niveau(moteur::types::IdBatiment::Centrale), etat.centrale.lignes, etat.centrale.stock, etat.centrale.charge_pct, b.centrale.net_mw, b.demande_mw);
            eprintln!(
                "Fonderie : {:?} · machine {:?} · ferrite {:.0} · lingots {:.0}",
                etat.fonderie,
                b.machines.get(&moteur::types::IdBatiment::Fonderie),
                etat.stock("ferrite"),
                etat.stock("lingot_fer")
            );
            eprintln!("Machines : {:?}", b.machines);
            for id in moteur::types::IdBatiment::TOUS {
                eprintln!(
                    "  {id:?} {} → {:?} · coût {:?}",
                    etat.niveau(id),
                    moteur::actions::peut_ameliorer(d, etat, id, fin).map(|c| c.tx),
                    moteur::actions::cout_amelioration(d, id, etat.niveau(id) + 1)
                        .map(|c| c.materiaux)
                );
            }
            eprintln!(
                "Niveaux : {:?}",
                etat.batiments
                    .iter()
                    .map(|(k, v)| (k, v.niveau))
                    .collect::<Vec<_>>()
            );
        }
    }

    std::fs::create_dir_all(&o.sortie)
        .unwrap_or_else(|e| arreter(&format!("{}: {e}", o.sortie.display())));
    let suivis: Vec<(&Joueur, &moteur::etat::EtatBase, &Suivi)> =
        joueurs.iter().map(|(j, e, s, _)| (j, e, s)).collect();
    let json = rapport::donnees(d, &suivis, o.jours, &o.planete, &o.regles);
    let chemin_json = o.sortie.join("simulation.json");
    let chemin_html = o.sortie.join("simulation.html");
    std::fs::write(
        &chemin_json,
        serde_json::to_string_pretty(&json).expect("json"),
    )
    .expect("écriture du json");
    std::fs::write(&chemin_html, rapport::html(&json)).expect("écriture du rapport");
    eprintln!("Rapport : {}", chemin_html.display());
}
