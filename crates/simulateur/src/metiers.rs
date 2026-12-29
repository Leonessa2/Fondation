//! `simuler --metiers` : D1825 (Preda, 23/12 : « oui, règle les gains »), ce que rapportent par jour les métiers du Raider et du
//! Support, avec les véhicules qu'ils ont vraiment à leur niveau de Spatioport. Comme le banc du Worker, il ne compte que le
//! métier : le minerai de l'Excavation, toute ligue l'a. Les combats, le butin et les primes sont ceux du moteur.
//!
//! Le même métier se joue dans la simulation normale (`jouer`) : le Raider et le Support de `profils.toml` achètent une flotte
//! avec ce que leur base leur laisse, et la font travailler.
//!
//! Simplifications : trois connexions par jour. Depuis que ses attaques roulent, à l'aller (D1827) comme au retour (D1831), un
//! Raider n'en lance qu'une par connexion : il part à l'une, attaque une mine aux deux suivantes, rentre à la quatrième. Un Support laisse sa flotte à un bastion et la remet en état à chaque horde. Les
//! gains suivent sa journée, comme dans le jeu (`Journee`). Ni
//! interception entre joueurs (elle est donnée à part), ni raid sur une colonie, ni missiles.

use std::collections::BTreeMap;

use moteur::donnees::{donnees_de, Donnees};
use moteur::etat::EtatBase;
use moteur::flottes::{Flotte, Vaisseau};
use moteur::types::Ligue;

use crate::joueur::Joueur;
use crate::DEBUT;

const HEURE: i64 = 3600;
/// D'une connexion à la suivante.
const CONNEXION: i64 = 8 * HEURE;
/// Les attaques d'une tournée, une par connexion.
const ATTAQUES: i64 = 2;
/// Les connexions d'une tournée : le départ, ses attaques, le retour.
const TOURNEE: i64 = ATTAQUES + 2;
const TOURNEES_JOUR: f64 = 86_400.0 / (TOURNEE * CONNEXION) as f64;
/// Les munitions qu'emporte chaque véhicule (kg).
const MUNITIONS_KG: f64 = 60.0;
/// Le saut moyen, préparation et approche comprises (secondes) : il se paie en carburant.
const SAUT_S: i64 = 5_400;
/// Le Raider et le Support simulés gardent ces TX pour leur base.
const RESERVE_TX: i64 = 1_500;
/// Un raid se fait avec une petite flotte (Preda, 29/12 : « pas avec un seul vaisseau, mais une petite flotte »).
const PETITE_FLOTTE: usize = 3;
/// Tant qu'il ne l'a pas, la part de ses TX qu'un Raider garde pour elle avant de s'occuper de sa base.
const PART_FLOTTE: f64 = 0.5;
/// La couvée qui presse un bastion en milieu de saison.
const COUVEE: usize = 10;

fn prix(d: &Donnees, objet: &str) -> f64 {
    d.metropole
        .articles
        .iter()
        .find(|a| a.objet == objet)
        .and_then(|a| a.achat)
        .unwrap_or(0.0)
}

fn revente(d: &Donnees, objet: &str) -> f64 {
    d.metropole
        .articles
        .iter()
        .find(|a| a.objet == objet)
        .and_then(|a| a.vente)
        .unwrap_or(0.0)
}

/// Un véhicule armé en Gen I de la famille qui lui va, et son prix.
fn monter(d: &Donnees, modele: &str, contre_l_essaim: bool) -> (Vaisseau, f64) {
    let famille = match modele {
        "bombardier" => "siege",
        "cuirasse" if !contre_l_essaim => "siege",
        _ => "normale",
    };
    let tourelle = format!("tourelle_{famille}_1");
    let mut v = Vaisseau::d_usine(d, modele);
    let mut cout = prix(d, modele) + prix(d, &tourelle);
    for e in ["veh_combat", "veh_structure"] {
        v.equipements.push(e.into());
        cout += prix(d, e);
    }
    v.contenus
        .insert("veh_combat".into(), BTreeMap::from([(tourelle, 1.0)]));
    (v, cout)
}

fn flotte(v: &Vaisseau, n: usize) -> Flotte {
    let mut f = Flotte::vide([0.0, 0.0]);
    f.vaisseaux = vec![v.clone(); n];
    f
}

fn munir(f: &mut Flotte) {
    f.soute.clear();
    let kg = MUNITIONS_KG * f.vaisseaux.len() as f64 / 2.0;
    for m in ["munitions_normale", "munitions_siege"] {
        f.soute.insert(m.into(), kg);
    }
}

/// Les véhicules qu'un colon de cette ligue peut avoir en flotte à ce niveau de Spatioport.
fn vehicules(d: &Donnees, ligue: Ligue, niveau: u32) -> usize {
    let mut etat = EtatBase::neuve_avec(d, DEBUT);
    etat.ligue = Some(ligue);
    moteur::metiers::vehicules_max(d, &etat, d.production.spatioport.places(niveau))
}

/// Le bilan d'une sortie, en TX.
#[derive(Default, Clone, Copy)]
struct Sortie {
    recette: f64,
    soin: f64,
    frais: f64,
}

impl Sortie {
    fn net(&self) -> f64 {
        self.recette - self.soin - self.frais
    }
}

/// Ce qu'il a déjà fait dans la journée : le jour, et les points ou les bêtes.
#[derive(Default)]
struct Journee(i64, f64);

impl Journee {
    /// Ajoute `fait` à l'heure `t` ; rend ce qui était déjà fait ce jour-là.
    fn faire(&mut self, t: i64, fait: f64) -> f64 {
        let jour = moteur::heure::jour(t);
        if self.0 != jour {
            *self = Self(jour, 0.0);
        }
        let deja = self.1;
        self.1 += fait;
        deja
    }
}

/// Une tournée du Raider sur les mines de la planète `ici` : deux attaques au plus (il rentre si sa flotte a perdu la moitié de
/// son état), puis il vend l'exotique chez lui (`stock` : ce que sa Métropole en a déjà) et répare. Sa flotte tombée à 0 %,
/// il perd ce qu'elle portait.
fn tournee(
    d: &Donnees,
    ici: &Donnees,
    f: &mut Flotte,
    (stock, faits): (&mut f64, &mut Journee),
    t: i64,
) -> Sortie {
    let mut s = Sortie::default();
    let mines: Vec<_> = moteur::infrastructures::attaquables(ici)
        .filter(|m| m.sorte() == "mine")
        .collect();
    let Some(planete) = ici.ici() else {
        return s;
    };
    munir(f);
    let n = f.vaisseaux.len() as f64;
    s.frais = n * MUNITIONS_KG * prix(d, "munitions_normale")
        + 2.0 * f.carburant_saut_kg(d, SAUT_S) * prix(d, "carburant");
    let mut kg = 0.0;
    for k in 0..ATTAQUES {
        let quand = t + k * CONNEXION;
        let mine = mines[(quand / HEURE) as usize % mines.len()];
        let Some(cible) = moteur::infrastructures::cible_infra(ici, &mine.id) else {
            break;
        };
        let (ote, santes, _) = moteur::combat::infrastructure(d, f, &cible, (quand, 0));
        for (i, sante) in santes {
            f.vaisseaux[i].degats_pct = (100.0 * (1.0 - sante)).clamp(0.0, 100.0);
        }
        let perdu = f.vaisseaux.iter().map(|v| v.degats_pct).sum::<f64>() / n;
        if perdu >= 99.0 {
            kg = 0.0;
            break;
        }
        let libre = (f.soute_max_kg(d) - f.fret_kg(d) - kg).max(0.0);
        kg += moteur::metiers::butin_mine_kg(d, faits.faire(quand, ote), ote).min(libre);
        if perdu > 50.0 {
            break;
        }
    }
    let ville = d.ici().and_then(|p| p.villes.first());
    s.recette = ville
        .and_then(|v| moteur::exotique::valeur(d, v, &planete.exotique, *stock, kg))
        .unwrap_or(0.0);
    *stock += kg;
    s.soin = reparer(d, f);
    s
}

fn reparer(d: &Donnees, f: &mut Flotte) -> f64 {
    let points: f64 = f.vaisseaux.iter().map(|v| v.degats_pct).sum();
    for v in &mut f.vaisseaux {
        v.degats_pct = 0.0;
    }
    points * d.flottes.combat.reparation_tx_par_point
}

/// Une horde de la couvée `COUVEE` attaque le bastion que garde cette flotte du Support : la prime de la Capitale, qui paie
/// aussi les réparations.
fn garde(d: &Donnees, f: &Flotte, faits: &mut Journee, t: i64) -> Sortie {
    let r = &d.front;
    let rien = moteur::batiments_etat::Niveaux::new();
    let Some(cible) = moteur::front::cible_infra(d, &rien, 0) else {
        return Sortie::default();
    };
    let horde = moteur::hordes::contre_bastion(d, &moteur::hordes::unites(d, COUVEE, false));
    let mut b = moteur::front::EtatBastion::neuf(r, 0);
    b.munitions_kg = r.munitions_kg;
    let sans = moteur::hordes::combat_bastion(d, r, &mut b.clone(), &horde, &cible, t);
    let mut aidee = cible.clone();
    let mut copie = f.clone();
    munir(&mut copie);
    aidee.soutiens = vec![copie];
    let avec = moteur::hordes::combat_bastion(d, r, &mut b, &horde, &aidee, t);
    let apport = moteur::metiers::apport_soutien((avec.0, avec.2), (sans.0, sans.2));
    Sortie {
        recette: moteur::metiers::prime_soutien(d, faits.faire(t, apport.1), apport),
        soin: 0.0,
        frais: f.vaisseaux.len() as f64 * MUNITIONS_KG * prix(d, "munitions_normale"),
    }
}

/// Le Support coupe la route d'un pillard de `n` Bombardiers qui rentre chargé : sa prime, moins ce qui reste à sa charge.
fn interception(d: &Donnees, f: &Flotte, n: usize, t: i64) -> f64 {
    let mut etat = EtatBase::neuve_avec(d, DEBUT);
    etat.ligue = Some(Ligue::Support);
    let mut mien = f.clone();
    munir(&mut mien);
    etat.flottes = vec![mien.clone()];
    let mut pillard = flotte(&monter(d, "bombardier", false).0, n);
    munir(&mut pillard);
    let mut combat = moteur::interceptions::jouer(d, &mien, 0, &pillard, 0, t);
    moteur::metiers::servir(d, &etat, &pillard, true, &mut combat);
    let fin = combat.sante.last().cloned().unwrap_or_default();
    let perdu: f64 = combat
        .unites
        .iter()
        .zip(&fin)
        .filter(|(u, _)| u.camp == moteur::combat::Camp::Assaillant)
        .map(|(_, h)| (1.0 - h) * 100.0)
        .sum();
    combat.interception.map_or(0.0, |i| i.prime_ligue_tx as f64)
        - perdu * d.flottes.combat.reparation_tx_par_point
}

/// D1829 : ce que vaut à l'opération de la semaine une attaque d'un Superviseur par `nr` véhicules, seul puis défendu par `ns`
/// véhicules d'un Support : les points d'état ôtés à la structure, ceux ôtés à l'attaquant, et ses réparations (TX).
fn operation(
    d: &Donnees,
    ici: &Donnees,
    modele: &str,
    (nr, ns): (usize, usize),
    t: i64,
) -> [f64; 5] {
    let rien = moteur::batiments_etat::Niveaux::new();
    let Some(mut cible) = moteur::superviseurs::cible_infra(ici, &rien, t as usize % 3) else {
        return [0.0; 5];
    };
    let mut attaquant = flotte(&monter(d, modele, false).0, nr);
    munir(&mut attaquant);
    let attaque = |cible: &moteur::superviseurs::CibleInfra| {
        let (ote, santes, _) = moteur::combat::infrastructure(d, &attaquant, cible, (t, 0));
        let perdus: f64 = santes.iter().map(|(_, h)| (1.0 - h) * 100.0).sum();
        (ote, perdus)
    };
    let seul = attaque(&cible);
    let mut aide = flotte(&monter(d, modele, false).0, ns);
    munir(&mut aide);
    cible.soutiens = vec![aide];
    let garde = attaque(&cible);
    [seul.0, seul.1, garde.0, garde.1, nr as f64 * 100.0]
}

/// Les hordes que la couvée `COUVEE` envoie par jour au bastion qui l'attire.
fn hordes_par_jour(d: &Donnees, t: i64) -> f64 {
    let nee = t - (COUVEE as i64 - 1) * d.flottes.combat.palier_s;
    86_400.0 * d.front.hordes.cadence_bastion
        / moteur::couvees::remplissage_s(d, nee, 1.0, t).max(1) as f64
}

pub fn tableau(d: &Donnees) {
    const ESSAIS: i64 = 96;
    let ici = donnees_de(if d.planete == "aliare" {
        "teide"
    } else {
        "aliare"
    });
    println!("TX par jour du métier seul, réparations, munitions et carburant payés ; hordes au bastion : {:.2} par jour", hordes_par_jour(d, DEBUT));
    // Un véhicule seul, puis ce que chaque ligue peut avoir à ces niveaux de Spatioport.
    let cas: Vec<(String, (usize, usize), &str)> = std::iter::once(("seul".to_string(), (1, 1)))
        .chain([5u32, 10, 20, 30, 50, 100].map(|n| {
            let places = |l| vehicules(d, l, n);
            (
                format!("n{n}"),
                (places(Ligue::Raider), places(Ligue::Support)),
            )
        }))
        .flat_map(|(nom, n)| ["chasseur", "bombardier", "cuirasse"].map(|m| (nom.clone(), n, m)))
        .collect();
    // Un cas par fil, huit à la fois.
    for groupe in cas.chunks(8) {
        let lignes: Vec<String> = std::thread::scope(|s| {
            let fils: Vec<_> = groupe
                .iter()
                .map(|(nom, n, modele)| s.spawn(move || ligne(d, ici, (nom, *n), modele, ESSAIS)))
                .collect();
            fils.into_iter()
                .map(|f| f.join().unwrap_or_default())
                .collect()
        });
        println!("{}", lignes.join("\n"));
    }
}

/// La journée d'un Raider qui a `nr` véhicules de ce modèle, et celle d'un Support qui en a `ns`.
fn ligne(
    d: &Donnees,
    ici: &Donnees,
    (nom, (nr, ns)): (&str, (usize, usize)),
    modele: &str,
    essais: i64,
) -> String {
    let (v, cout) = monter(d, modele, false);
    let (mut stock, mut faits) = (0.0, Journee::default());
    let mut raider = 0.0;
    let mut soin = 0.0;
    for k in 0..essais {
        let mut f = flotte(&v, nr);
        let s = tournee(
            d,
            ici,
            &mut f,
            (&mut stock, &mut faits),
            DEBUT + k * TOURNEE * CONNEXION,
        );
        ecouler(d, &mut stock, (TOURNEE * CONNEXION / HEURE) as f64);
        raider += s.net() * TOURNEES_JOUR / essais as f64;
        soin += s.soin * TOURNEES_JOUR / essais as f64;
    }
    let (v, _) = monter(d, modele, true);
    let f = flotte(&v, ns);
    let (mut bastion, mut coupe) = (0.0, 0.0);
    let (hordes, mut faits) = (hordes_par_jour(d, DEBUT), Journee::default());
    for k in 0..essais {
        let t = DEBUT + (k as f64 * 86_400.0 / hordes) as i64;
        bastion += garde(d, &f, &mut faits, t).net() * hordes / essais as f64;
        coupe += interception(d, &f, nr, t) / essais as f64;
    }
    let mut o = [0.0; 5];
    for k in 0..essais {
        for (x, y) in o
            .iter_mut()
            .zip(operation(d, ici, modele, (nr, ns), DEBUT + k * 7_201))
        {
            *x += y / essais as f64;
        }
    }
    let operation = format!(
        "\n      opération : seul, il ôte {:.1} points et en perd {:.0} ; face à un Support, il ôte {:.1} points et en perd {:.0} sur {:.0}",
        o[0], o[1], o[2], o[3], o[4]
    );
    format!(
        "{nom:<5} {modele:<11} Raider {nr} ({:>6.0} TX de flotte) : {raider:>6.0} TX/j (réparations {soin:.0}) · Support {ns} : bastion {bastion:>6.0} TX/j, une interception {coupe:>6.0} TX{operation}",
        cout * nr as f64
    )
}

fn ecouler(d: &Donnees, stock: &mut f64, heures: f64) {
    *stock *= (1.0 - d.metropole.exotique.ecoulement_pct_h / 100.0).powf(heures);
}

/// Le métier d'un joueur simulé : sa flotte, à part de celle qui explore, et où il en est.
pub struct Metier {
    flotte: Vec<(String, Vaisseau)>,
    /// Où il en est de sa tournée, en connexions : il rentre à 0.
    etape: i64,
    stock_kg: f64,
    faits: Journee,
    vu: i64,
    hordes: f64,
    pub gagne: f64,
    pub depense: f64,
    /// Les TX mis de côté pour sa première petite flotte.
    caisse: i64,
}

impl Metier {
    pub fn nouveau() -> Self {
        Self {
            flotte: Vec::new(),
            etape: 0,
            stock_kg: 0.0,
            faits: Journee::default(),
            vu: DEBUT,
            hordes: 0.0,
            gagne: 0.0,
            depense: 0.0,
            caisse: 0,
        }
    }

    pub fn resume(&self) -> String {
        let mut par_modele: BTreeMap<&str, usize> = BTreeMap::new();
        for (m, _) in &self.flotte {
            *par_modele.entry(m).or_default() += 1;
        }
        let flotte: Vec<String> = par_modele.iter().map(|(m, n)| format!("{n} {m}")).collect();
        format!(
            "métier {:.0} TX gagnés, flotte {} ({:.0} TX)",
            self.gagne,
            if flotte.is_empty() {
                "aucune".to_string()
            } else {
                flotte.join(" et ")
            },
            self.depense
        )
    }
}

fn est_raider(joueur: &Joueur, etat: &EtatBase) -> bool {
    etat.ligue == Some(Ligue::Raider) && joueur.profil.pillard
}

/// Début de connexion : un Raider sans petite flotte met de côté une part de ses TX avant que sa base ne prenne tout.
pub fn mettre_de_cote(joueur: &Joueur, etat: &mut EtatBase, m: &mut Metier) {
    if est_raider(joueur, etat) && m.flotte.len() < PETITE_FLOTTE {
        let part = ((etat.tx - RESERVE_TX).max(0) as f64 * PART_FLOTTE) as i64;
        etat.tx -= part;
        m.caisse += part;
    }
}

/// Fin de connexion d'un Raider ou d'un Support simulé, à l'heure `t` : il achète un véhicule avec ce que sa base lui laisse,
/// puis sa flotte travaille.
pub fn jouer(d: &Donnees, joueur: &Joueur, etat: &mut EtatBase, m: &mut Metier, t: i64) {
    let ligue = etat.ligue;
    let raider = est_raider(joueur, etat);
    if !(raider || ligue == Some(Ligue::Support)) {
        m.vu = t;
        return;
    }
    let passe_h = (t - m.vu).max(0) as f64 / HEURE as f64;
    m.vu = t;
    ecouler(d, &mut m.stock_kg, passe_h);
    m.hordes += passe_h / 24.0 * hordes_par_jour(d, DEBUT);
    // Une place est au Buggy, qui explore.
    let places = moteur::metiers::vehicules_max(
        d,
        etat,
        d.production
            .spatioport
            .places(etat.niveau(moteur::types::IdBatiment::Spatioport)),
    )
    .saturating_sub(1);
    let mis = std::mem::take(&mut m.caisse);
    etat.tx += mis;
    loop {
        let plein = m.flotte.len() >= places;
        let modele = if plein { "cuirasse" } else { "bombardier" };
        let echange = m.flotte.iter().position(|(o, _)| o == "bombardier");
        let (v, cout) = monter(d, modele, !raider);
        // Le Bombardier qu'il remplace se revend, sans son équipement.
        let net = if plein {
            cout - revente(d, "bombardier")
        } else {
            cout
        };
        if (plein && (echange.is_none() || (raider && places < PETITE_FLOTTE)))
            || places == 0
            || etat.tx < net.ceil() as i64 + RESERVE_TX
        {
            break;
        }
        etat.tx -= net.ceil() as i64;
        m.depense += net;
        match echange.filter(|_| plein) {
            Some(i) => m.flotte[i] = (modele.into(), v),
            None => m.flotte.push((modele.into(), v)),
        }
    }
    if raider && m.flotte.len() < PETITE_FLOTTE {
        m.caisse = mis.min((etat.tx - RESERVE_TX).max(0));
        etat.tx -= m.caisse;
    }
    if m.flotte.is_empty() {
        return;
    }
    let mut f = Flotte::vide([0.0, 0.0]);
    f.vaisseaux = m.flotte.iter().map(|(_, v)| v.clone()).collect();
    let mut gain = 0.0;
    if raider {
        m.etape = (m.etape + 1) % TOURNEE;
        // À moins d'une petite flotte, une mine coûte plus qu'elle ne rend.
        if m.etape == 0 && f.vaisseaux.len() >= PETITE_FLOTTE {
            let ici = donnees_de(if d.planete == "aliare" {
                "teide"
            } else {
                "aliare"
            });
            // Il est rentré : ses attaques datent des deux connexions d'avant.
            let premiere = t - ATTAQUES * CONNEXION;
            gain = tournee(d, ici, &mut f, (&mut m.stock_kg, &mut m.faits), premiere).net();
        }
    } else {
        while m.hordes >= 1.0 {
            m.hordes -= 1.0;
            gain += garde(d, &f, &mut m.faits, t).net();
        }
    }
    m.gagne += gain;
    etat.tx = (etat.tx + gain.floor() as i64).max(0);
}
