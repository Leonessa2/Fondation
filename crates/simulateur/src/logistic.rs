//! `simuler --logistic` : D1859, ce que rapportent par jour les tournées du train, avec le vrai carnet et le vrai calcul du
//! moteur. L'habile cherche l'ordre de ses arrêts comme on le fait à l'écran, sans jamais livrer en retard ; à côté, la ligne
//! régulière et celui qui charge tout au hasard.
//!
//! Le même Logistic joue dans la simulation normale, dès qu'il a sa Gare et son train ([`jouer`]).

use moteur::donnees::{donnees_de, Donnees, PLANETES_OUVERTES};
use moteur::etat::{EtatBase, EtatBatiment, TUTO_LIBRE};
use moteur::fret;
use moteur::tournees::{self, BesoinFret, GesteTournee, MotifFret, PlanTournee};
use moteur::types::{IdBatiment, Ligue};

use crate::{DEBUT, JOUR};

#[derive(Clone, Copy, PartialEq)]
enum Facon {
    Habile,
    Reguliere,
    Hasard,
}

fn hasard(graine: &mut u64) -> f64 {
    *graine ^= *graine << 13;
    *graine ^= *graine >> 7;
    *graine ^= *graine << 17;
    (*graine >> 11) as f64 / (1u64 << 53) as f64
}

fn plan(etat: &EtatBase, gestes: &[GesteTournee], t: i64) -> Option<PlanTournee> {
    tournees::essayer(etat, gestes, t).plan
}

/// Ce que vaut une tournée : son gain, et le carburant qui reste à bord.
fn valeur(d: &Donnees, p: &PlanTournee) -> i64 {
    p.net_tx() + (p.reservoir_kg * moteur::front::prix(d, "carburant")) as i64
}

/// Une demande après l'autre, à la place qui rapporte le plus ; aucune qui mettrait la tournée en retard, sauf la première s'il
/// n'y a que ça.
fn habile(d: &Donnees, etat: &EtatBase, t: i64) -> Vec<GesteTournee> {
    let mut gestes: Vec<GesteTournee> = Vec::new();
    let bord = etat.train.as_ref().map_or(0.0, |x| x.carburant(d));
    let mut vaut = (bord * moteur::front::prix(d, "carburant")) as i64;
    let mut restent: Vec<u32> = etat.carnet_fret.demandes.iter().map(|x| x.id).collect();
    while gestes.len() < 2 * d.ligues.tournees.demandes_max {
        let mut mieux: Option<(i64, i64, Vec<GesteTournee>)> = None;
        for &demande in &restent {
            for a in 0..=gestes.len() {
                for b in a..=gestes.len() {
                    let mut essai = gestes.clone();
                    let livrer = GesteTournee {
                        demande,
                        livrer: true,
                    };
                    essai.insert(b, livrer);
                    essai.insert(
                        a,
                        GesteTournee {
                            demande,
                            livrer: false,
                        },
                    );
                    let Some(p) = plan(etat, &essai, t) else {
                        continue;
                    };
                    if !gestes.is_empty() && p.livraisons.iter().any(|l| !l.a_l_heure) {
                        continue;
                    }
                    let note = (valeur(d, &p), -p.duree_s);
                    if mieux.as_ref().is_none_or(|m| note > (m.0, m.1)) {
                        mieux = Some((note.0, note.1, essai));
                    }
                }
            }
        }
        let Some((net, _, essai)) = mieux.filter(|m| m.0 > vaut) else {
            break;
        };
        vaut = net;
        gestes = essai;
        restent.retain(|r| !gestes.iter().any(|g| g.demande == *r));
    }
    gestes
}

/// Il charge ce qui tient, au hasard, puis livre dans l'ordre où il a chargé.
fn au_hasard(d: &Donnees, etat: &EtatBase, graine: &mut u64) -> Vec<GesteTournee> {
    let wagons = etat.train.as_ref().map_or(0, |t| t.wagons);
    let mut restent: Vec<_> = etat.carnet_fret.demandes.iter().collect();
    let mut pris = Vec::new();
    let mut w = 0;
    while !restent.is_empty() && pris.len() < d.ligues.tournees.demandes_max {
        let x = restent.remove((hasard(graine) * restent.len() as f64) as usize);
        if w + x.wagons <= wagons {
            w += x.wagons;
            pris.push(x.id);
        }
    }
    [false, true]
        .iter()
        .flat_map(|&livrer| {
            pris.iter()
                .map(move |&demande| GesteTournee { demande, livrer })
        })
        .collect()
}

/// Les besoins de l'État un jour ordinaire : quelques Superviseurs abîmés, une réserve basse à la Capitale.
fn besoins(d: &Donnees, graine: &mut u64) -> Vec<BesoinFret> {
    let n = d.carte.superviseurs.len();
    let mut liste: Vec<BesoinFret> = (0..n)
        .filter(|_| hasard(graine) < 0.2)
        .map(|k| BesoinFret {
            motif: MotifFret::Reparation,
            de: moteur::registre::CAPITALE.into(),
            vers: moteur::superviseurs::cible(k),
            objet: "plaque".into(),
            quantite: 40.0,
        })
        .collect();
    if let Some(v) = d.carte.villes.keys().next() {
        liste.push(BesoinFret {
            motif: MotifFret::Capitale,
            de: moteur::superviseurs::metropole(v),
            vers: moteur::registre::CAPITALE.into(),
            objet: "lingot_fer".into(),
            quantite: 2_000.0,
        });
    }
    liste
}

/// Une tournée tout de suite, si le train est libre. Rend sa durée (0 : rien à faire).
fn partir(
    d: &Donnees,
    etat: &mut EtatBase,
    facon: Facon,
    graine: &mut u64,
    t: i64,
) -> Option<PlanTournee> {
    let gestes = match facon {
        Facon::Habile => habile(d, etat, t),
        Facon::Hasard => au_hasard(d, etat, graine),
        Facon::Reguliere => {
            tournees::reguliere(d, etat.train.as_ref()?, &etat.carnet_fret.demandes)
        }
    };
    if gestes.is_empty() {
        return None;
    }
    tournees::partir(d, etat, &gestes, &[], t).ok()
}

/// Le Logistic de la simulation normale : à chaque passage, sa meilleure tournée.
pub fn jouer(d: &Donnees, etat: &mut EtatBase, t: i64) {
    if etat.ligue != Some(Ligue::Logistic)
        || !etat.installes.contains(&IdBatiment::Gare)
        || etat.train.as_ref().is_none_or(|x| x.libre_a > t)
    {
        return;
    }
    tournees::completer(d, etat, &[], &[], t);
    let mut graine = t as u64 | 1;
    partir(d, etat, Facon::Habile, &mut graine, t);
}

/// D1860 : ce qu'il achète pour un convoi, au prix du marché.
fn achats(d: &Donnees, b: &moteur::depannages::BesoinsDepannage) -> (f64, i64) {
    let plaques = (b.points / d.metiers.logistic.depannage.points_par_plaque).ceil();
    let prix = plaques * moteur::front::prix(d, "plaque")
        + b.carburant * moteur::front::prix(d, "carburant");
    (plaques, prix.ceil() as i64)
}

/// D1860 : le Logistic remet en route les convois de l'État en panne : il achète ce qu'il faut et une flotte l'y porte (la route
/// n'est pas comptée).
pub fn depanner(d: &Donnees, etat: &mut EtatBase, t: i64) {
    for c in moteur::pannes::actifs(d, etat, t) {
        let (plaques, prix) = achats(d, &c.besoins);
        if etat.tx < prix || etat.flottes.iter().all(|f| f.vaisseaux.is_empty()) {
            continue;
        }
        let mut f = moteur::flottes::Flotte::vide(c.point);
        f.vaisseaux
            .push(moteur::flottes::Vaisseau::d_usine(d, "buggy"));
        f.soute.insert("plaque".into(), plaques);
        f.soute.insert("carburant".into(), c.besoins.carburant);
        etat.flottes.push(f);
        if moteur::pannes::depanner(d, etat, etat.flottes.len() - 1, c.id, t).is_ok() {
            etat.tx -= prix;
        }
        etat.flottes.pop();
    }
}

fn logisticien(d: &Donnees, niveau: u32, wagons: u32, abonne: bool) -> EtatBase {
    let mut etat = EtatBase::neuve_avec(d, DEBUT);
    etat.tutoriel = TUTO_LIBRE;
    etat.ligue = Some(Ligue::Logistic);
    etat.installes.push(IdBatiment::Gare);
    let modele = EtatBatiment {
        niveau,
        ..etat.batiments[&IdBatiment::Commandement].clone()
    };
    etat.batiments.insert(IdBatiment::Gare, modele);
    etat.tx = 100_000;
    etat.ajouter("locomotive", 1.0);
    etat.ajouter("wagon", f64::from(wagons));
    let _ = fret::mettre_en_service(d, &mut etat, wagons, DEBUT);
    if abonne {
        etat.abonnement_lignes = i64::MAX;
    }
    etat
}

#[derive(Default, Clone, Copy)]
struct Bilan {
    tx: f64,
    livrees: f64,
    a_l_heure: f64,
    tournees: f64,
    duree_s: f64,
    frais: f64,
}

/// `jours` journées de `passages` connexions, chacune d'une heure au plus : le train repart dès qu'il est rentré.
fn mesurer(
    planete: &str,
    (niveau, wagons, abonne): (u32, u32, bool),
    facon: Facon,
    passages: i64,
    jours: i64,
) -> Bilan {
    let d = donnees_de(planete);
    let mut etat = logisticien(d, niveau, wagons, abonne);
    let mut graine = 0x5eed_u64 + u64::from(niveau) * 977;
    let mut b = Bilan::default();
    let debut = etat.tx;
    for j in 0..jours {
        let besoins = besoins(d, &mut graine);
        for p in 0..passages {
            let arrive = DEBUT + j * JOUR + (p + 1) * JOUR / (passages + 1);
            let mut t = arrive;
            while t < arrive + 3_600 {
                tournees::avancer(&mut etat, t);
                tournees::completer(d, &mut etat, &besoins, &[], t);
                let Some(plan) = partir(d, &mut etat, facon, &mut graine, t) else {
                    if std::env::var("POURQUOI").is_ok() && facon == Facon::Habile && passages == 3
                    {
                        let bord = etat.train.as_ref().map_or(0.0, |x| x.carburant(d));
                        let raisons: Vec<String> = etat
                            .carnet_fret
                            .demandes
                            .iter()
                            .map(|x| {
                                let g = [false, true].map(|livrer| GesteTournee {
                                    demande: x.id,
                                    livrer,
                                });
                                let e = tournees::essayer(&etat, &g, t);
                                match e.plan {
                                    Some(p) => format!(
                                        "{}{}",
                                        p.net_tx(),
                                        if p.livraisons[0].a_l_heure { "" } else { "r" }
                                    ),
                                    None => e.refus.unwrap_or_default(),
                                }
                            })
                            .collect();
                        println!(
                            "{planete} n{niveau} j{j} p{p} bord {bord:.0} gare {} : {raisons:?}",
                            etat.train.as_ref().map_or("", |x| x.gare.as_str())
                        );
                    }
                    break;
                };
                b.tournees += 1.0;
                b.duree_s += plan.duree_s as f64;
                b.livrees += plan.livraisons.len() as f64;
                b.a_l_heure += plan.livraisons.iter().filter(|l| l.a_l_heure).count() as f64;
                b.frais += (plan.peage_tx + plan.carburant_tx) as f64;
                t += plan.duree_s + 30;
            }
        }
    }
    tournees::avancer(&mut etat, i64::MAX);
    let n = jours as f64;
    b.tx = (etat.tx - debut) as f64 / n;
    if abonne {
        b.tx -= d.ligues.lignes.abonnement_tx as f64 / d.ligues.lignes.abonnement_jours;
    }
    b.a_l_heure = 100.0 * b.a_l_heure / b.livrees.max(1.0);
    b.duree_s /= b.tournees.max(1.0);
    b.livrees /= n;
    b.tournees /= n;
    b.frais /= n;
    b
}

/// D1860 : ce que laissent les convois en panne, matériel acheté au marché, et le trajet jusqu'à eux.
fn pannes() {
    println!("Convois en panne : par jour, moyenne des trois planètes (30 jours).");
    for niveau in [1, 10, 30, 100] {
        let (mut vus, mut net, mut loin) = (0.0, 0.0, 0.0);
        for p in PLANETES_OUVERTES {
            let d = donnees_de(p);
            let etat = logisticien(d, niveau, 3, false);
            let mut connus = std::collections::BTreeSet::new();
            for h in 0..30 * 12 {
                for c in moteur::pannes::actifs(d, &etat, DEBUT + h * 7_200) {
                    if connus.insert(c.id) {
                        vus += 1.0;
                        net += (c.besoins.tx - achats(d, &c.besoins).1) as f64;
                        loin += moteur::trajets::distance(etat.position(d), c.point) / 10.0;
                    }
                }
            }
        }
        let j = 30.0 * PLANETES_OUVERTES.len() as f64;
        println!(
            "  niveau {niveau:>3} : {:.1} convois, {:.0} TX de gain, à {:.0} km",
            vus / j,
            net / j,
            loin / f64::max(vus, 1.0)
        );
    }
}

/// Le train d'un Logistic à ce niveau de Gare, et s'il est abonné aux lignes.
const TRAINS: [(u32, u32, bool); 7] = [
    (1, 3, false),
    (5, 4, false),
    (10, 6, false),
    (20, 8, false),
    (30, 8, false),
    (50, 8, false),
    (100, 8, false),
];

pub fn tableau(_: &Donnees) {
    pannes();
    const JOURS: i64 = 12;
    println!("Logistic : TX par jour, moyenne des trois planètes, trois connexions par jour ({JOURS} jours).");
    println!(
        "{:>7} {:>7} | {:>7} {:>9} {:>8} | {:>6} {:>7} {:>8} {:>6} | {:>7} {:>7}",
        "niveau",
        "wagons",
        "habile",
        "régulière",
        "hasard",
        "livr.",
        "à l'h.",
        "tournées",
        "min",
        "1 conn.",
        "6 conn."
    );
    let lignes: Vec<_> = std::thread::scope(|s| {
        let taches: Vec<_> = TRAINS
            .iter()
            .map(|&train| {
                s.spawn(move || {
                    let moyenne = |facon: Facon, passages: i64| {
                        let tous: Vec<Bilan> = PLANETES_OUVERTES
                            .iter()
                            .map(|p| mesurer(p, train, facon, passages, JOURS))
                            .collect();
                        let m = |f: fn(&Bilan) -> f64| {
                            tous.iter().map(f).sum::<f64>() / tous.len() as f64
                        };
                        Bilan {
                            tx: m(|b| b.tx),
                            livrees: m(|b| b.livrees),
                            a_l_heure: m(|b| b.a_l_heure),
                            tournees: m(|b| b.tournees),
                            duree_s: m(|b| b.duree_s),
                            frais: m(|b| b.frais),
                        }
                    };
                    (
                        train,
                        moyenne(Facon::Habile, 3),
                        moyenne(Facon::Reguliere, 3),
                        moyenne(Facon::Hasard, 3),
                        moyenne(Facon::Habile, 1),
                        moyenne(Facon::Habile, 6),
                    )
                })
            })
            .collect();
        taches.into_iter().filter_map(|t| t.join().ok()).collect()
    });
    for ((niveau, wagons, _), h, r, x, un, six) in lignes {
        println!(
            "{niveau:>7} {wagons:>7} | {:>7.0} {:>9.0} {:>8.0} | {:>6.1} {:>6.0}% {:>8.1} {:>6.1} | {:>7.0} {:>7.0}  (frais {:.0}, hasard à l'heure {:.0} %)",
            h.tx, r.tx, x.tx, h.livrees, h.a_l_heure, h.tournees, h.duree_s / 60.0, un.tx, six.tx, h.frais, x.a_l_heure
        );
    }
}
