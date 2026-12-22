//! `simuler --worker [--jours 30]` : un Worker établi, sur sa seule chaîne de fabrication. La même base, la même roche, et
//! plusieurs façons de jouer : vendre ses minerais, vendre ce qu'il fabrique, viser un kit de haut niveau. La base est tenue
//! en état et alimentée (ce n'est pas ce qu'on mesure) ; tout le reste passe par les vraies actions du jeu.

use std::collections::BTreeMap;

use moteur::actions::{jouer_avec, Action, Materiau};
use moteur::bilan;
use moteur::chaine;
use moteur::donnees::Donnees;
use moteur::etat::{EtatBase, Ligne, TUTO_LIBRE};
use moteur::faconneuse;
use moteur::kits;
use moteur::temps::avancer_avec;
use moteur::types::{Combustible, IdBatiment, Ligue};

use crate::DEBUT;

const HEURE: i64 = 3600;
const ATELIERS: [IdBatiment; 4] = [
    IdBatiment::Fonderie,
    IdBatiment::Faconneuse,
    IdBatiment::Assembleuse,
    IdBatiment::Constructeur,
];

/// Le vendeur garde cette réserve de chaque minerai, et vend le reste.
const RESERVE_KG: f64 = 600.0;

#[derive(Clone, Copy, PartialEq)]
enum But {
    /// Vend ses minerais.
    Mineur,
    /// À chaque passage, lance ce qui rapporte le plus de l'heure, et vend ce qui est fini.
    Vendeur,
    /// Ne fait que des kits de soute, et les réunit.
    Kits,
    /// D1616 : les commandes du jour d'abord, puis comme le vendeur.
    Commandes,
}

struct Essai {
    nom: &'static str,
    but: But,
    bras: bool,
    /// Les heures de connexion, dans la journée.
    heures: &'static [i64],
}

fn base(d: &Donnees, niveau: u32, bras: bool) -> EtatBase {
    let mut e = EtatBase::neuve_avec(d, DEBUT);
    e.tutoriel = TUTO_LIBRE;
    e.ligue = Some(Ligue::Worker);
    for b in IdBatiment::TOUS {
        if !e.installes.contains(&b)
            && (ATELIERS.contains(&b)
                || matches!(
                    b,
                    IdBatiment::Raffinerie | IdBatiment::Fusionneur | IdBatiment::Foreuse
                ))
        {
            e.installes.push(b);
        }
        if let Some(x) = e.batiments.get_mut(&b) {
            x.niveau = niveau;
        }
    }
    for b in [IdBatiment::Commandement, IdBatiment::Centrale] {
        e.batiments.get_mut(&b).unwrap().niveau = 30;
    }
    let etage = d.centrale.emplacements_etage(30);
    e.centrale.lignes = (0..8)
        .map(|_| {
            let mut l: Ligne = e.centrale.lignes[0].clone();
            l.pompes = vec![Some(2); etage];
            l.chaudieres = vec![Some(2); etage];
            l.turbines = vec![Some(2); etage];
            l
        })
        .collect();
    e.commandement.personnel = vec![2; 40];
    let robots = d.production.foreuse.places_robots(niveau);
    e.foreuse.robots = vec![1; robots];
    // Le carnet complet : le casse-tête est déjà résolu.
    for m in &d.faconneuse_lignes.machine {
        e.ajouter(&format!("machine_{}", m.id), 12.0);
    }
    for m in &d.faconneuse_lignes.moule {
        e.ajouter(&format!("moule_{}", m.id), 1.0);
    }
    for c in d.faconneuse_lignes.piece.iter().flat_map(|p| &p.chemin) {
        if let Some(m) = faconneuse::exemple(&c.exemple) {
            let _ = faconneuse::sauvegarder_plan(d, &mut e, &m);
        }
    }
    if bras {
        for b in ATELIERS.into_iter().chain([IdBatiment::Raffinerie]) {
            e.ajouter("bras_chargeur", 1.0);
            let pose = Action::PoserModule {
                batiment: b,
                objet: "bras_chargeur".into(),
            };
            jouer_avec(d, &mut e, &pose, DEBUT).unwrap_or_else(|r| panic!("bras {b:?} : {r:?}"));
        }
    }
    e.tx = 0;
    e
}

/// Ce qui n'est pas mesuré : l'usure, le courant, l'air et l'eau.
fn entretenir(d: &Donnees, e: &mut EtatBase) {
    for x in e.batiments.values_mut() {
        x.integrite = 100.0;
    }
    e.vague = None;
    let cap = bilan::calculer_avec(d, e).capacite_combustible_kg;
    e.centrale.stock = [(Combustible::Biomasse, cap)].into();
}

struct Compte {
    gestes: u32,
    ventes: f64,
    lances: BTreeMap<String, u32>,
    livrees: u32,
}

fn agir(d: &Donnees, e: &mut EtatBase, a: Action, t: i64, c: &mut Compte) -> bool {
    let trace = std::env::var("SIM_PROMIS").is_ok();
    let avant = trace.then(|| chaine::disponible(d, e));
    let ok = jouer_avec(d, e, &a, t).is_ok();
    if let Some(avant) = avant {
        // Une commande privée de ce qui lui était promis ne finirait jamais.
        for (o, q) in chaine::disponible(d, e) {
            let q0 = avant.get(&o).copied().unwrap_or(0.0);
            if q < -0.5 && q < q0 - 0.5 {
                eprintln!("promis en moins : {o} {q0:.1} → {q:.1} par {a:?}");
            }
        }
    }
    c.gestes += u32::from(ok);
    ok
}

fn vendre(d: &Donnees, e: &mut EtatBase, t: i64, c: &mut Compte, choix: impl Fn(&str) -> bool) {
    // Ce que les commandes attendent ne se vend pas.
    let libre = chaine::disponible(d, e);
    let garde = |o: &str| {
        let liste = &e.commandes_jour.liste;
        let a = liste.iter().find(|x| x.objet == o && !x.livree);
        let commande = a.map_or(0.0, |x| f64::from(x.quantite));
        if d.roches
            .roches
            .iter()
            .flat_map(|r| &r.sorties)
            .any(|s| s.objet == o)
        {
            RESERVE_KG
        } else {
            commande
        }
    };
    let articles: Vec<Materiau> = e
        .entrepot
        .iter()
        .filter(|(o, q)| **q >= 1.0 && choix(o) && d.rachat(o, "sellr").is_some())
        .map(|(o, q)| Materiau {
            objet: o.clone(),
            quantite: (q.min(libre.get(o).copied().unwrap_or(0.0)) - garde(o)).floor(),
        })
        .filter(|a| a.quantite >= 1.0)
        .collect();
    if articles.is_empty() {
        return;
    }
    // L'argent arrive avec la livraison : on compte la valeur du lot.
    let valeur: f64 = articles
        .iter()
        .map(|a| a.quantite * d.rachat(&a.objet, "sellr").unwrap_or(0.0))
        .sum();
    let compagnie = "sellr".to_string();
    if agir(
        d,
        e,
        Action::VendreLot {
            compagnie,
            articles,
        },
        t,
        c,
    ) {
        c.ventes += valeur;
    }
}

/// Ce qui se fabrique avec ce qu'on a, et sa valeur par heure d'atelier.
fn meilleurs(d: &Donnees, e: &EtatBase) -> Vec<(f64, IdBatiment, String, String)> {
    let mut liste = Vec::new();
    for b in [IdBatiment::Constructeur, IdBatiment::Assembleuse] {
        let (recettes, par_h) = match b {
            IdBatiment::Assembleuse => (
                &d.production.assembleuse.recettes,
                d.production.assembleuse.base_par_h,
            ),
            _ => (
                &d.production.constructeur.recettes,
                d.production.constructeur.base_par_h,
            ),
        };
        for r in recettes {
            let Some(prix) = d.rachat(&r.sortie, "sellr") else {
                continue;
            };
            let Ok(ch) = chaine::prevoir(d, e, b, &r.id, r.quantite as u32) else {
                continue;
            };
            if !ch.matieres.is_empty() || !ch.a_monter.is_empty() || !ch.files_pleines.is_empty() {
                continue;
            }
            let h = r.duree.unwrap_or(1.0) / par_h;
            liste.push((
                prix * r.quantite / h.max(0.05),
                b,
                r.id.clone(),
                r.sortie.clone(),
            ));
        }
    }
    liste.sort_by(|a, b| b.0.total_cmp(&a.0));
    liste
}

fn passer(d: &Donnees, e: &mut EtatBase, essai: &Essai, t: i64, c: &mut Compte) {
    use IdBatiment::*;
    let vider = |batiment, partie| Action::Vider { batiment, partie };
    agir(d, e, vider(Foreuse, None), t, c);
    if !essai.bras {
        for b in ATELIERS.into_iter().chain([Raffinerie]) {
            agir(d, e, vider(b, Some(moteur::stockage::Partie::Sortie)), t, c);
        }
        let place = moteur::stockage::place_kg(d, e, Raffinerie).floor();
        let quantite = e.stock("roche_brute").floor().min(place);
        let objet = "roche_brute".into();
        if quantite >= 1.0 {
            let a = Action::Charger {
                batiment: Raffinerie,
                objet,
                quantite,
            };
            agir(d, e, a, t, c);
        }
    }
    let minerais: Vec<String> = d
        .roches
        .roches
        .iter()
        .flat_map(|r| r.sorties.iter().map(|s| s.objet.clone()))
        .collect();
    if essai.but == But::Commandes {
        honorer(d, e, t, c);
    }
    match essai.but {
        But::Mineur => vendre(d, e, t, c, |o| minerais.iter().any(|m| m == o)),
        But::Vendeur | But::Commandes => {
            let finis: Vec<String> = c.lances.keys().cloned().collect();
            vendre(d, e, t, c, |o| finis.iter().any(|f| f == o));
            // Les minerais dont il n'a pas l'usage : ce qui dépasse une réserve.
            let trop: Vec<String> = minerais
                .iter()
                .filter(|m| e.stock(m) > RESERVE_KG)
                .cloned()
                .collect();
            vendre(d, e, t, c, |o| trop.iter().any(|m| m == o));
            // Trois produits par passage, de quoi occuper l'atelier jusqu'au prochain.
            let mut lances = 0;
            for (_, b, recette, sortie) in meilleurs(d, e) {
                if lances == 3 {
                    break;
                }
                let r = moteur::ateliers::recettes(d, b)
                    .iter()
                    .find(|r| r.id == recette)
                    .unwrap();
                let mut quantite = (r.quantite * 12.0) as u32;
                while quantite >= r.quantite as u32 {
                    let possible = chaine::prevoir(d, e, b, &recette, quantite)
                        .is_ok_and(|x| x.matieres.is_empty() && x.files_pleines.is_empty());
                    let recette = recette.clone();
                    if possible
                        && agir(
                            d,
                            e,
                            Action::LancerChaine {
                                batiment: b,
                                recette,
                                quantite,
                            },
                            t,
                            c,
                        )
                    {
                        *c.lances.entry(sortie.clone()).or_default() += quantite;
                        lances += 1;
                        break;
                    }
                    quantite /= 2;
                }
            }
        }
        But::Kits => {
            let recette = "kit_soute_n1".to_string();
            for quantite in [24, 12, 6, 3, 1] {
                let possible = chaine::prevoir(d, e, Constructeur, &recette, quantite)
                    .is_ok_and(|x| x.matieres.is_empty() && x.files_pleines.is_empty());
                if possible {
                    let a = Action::LancerChaine {
                        batiment: Constructeur,
                        recette,
                        quantite,
                    };
                    if agir(d, e, a, t, c) {
                        *c.lances.entry("kit_soute_n1".into()).or_default() += quantite;
                    }
                    break;
                }
            }
        }
    }
}

/// Livre les commandes du jour qui sont prêtes, et lance ce qui manque aux autres.
fn honorer(d: &Donnees, e: &mut EtatBase, t: i64, c: &mut Compte) {
    for x in e.commandes_jour.liste.clone() {
        if x.livree {
            continue;
        }
        if agir(
            d,
            e,
            Action::LivrerCommandeJour {
                objet: x.objet.clone(),
            },
            t,
            c,
        ) {
            c.ventes += x.prix_tx as f64;
            c.livrees += 1;
            continue;
        }
        let promis = chaine::disponible(d, e)
            .get(&x.objet)
            .copied()
            .unwrap_or(0.0);
        let manque = (f64::from(x.quantite) - promis - 1e-6).ceil();
        if manque < 1.0 {
            continue;
        }
        let recettes: Vec<String> = match x.batiment {
            IdBatiment::Faconneuse => d
                .faconneuse_lignes
                .piece(&x.objet)
                .map(|p| p.metaux.iter().map(|m| format!("{}:{m}", p.id)).collect())
                .unwrap_or_default(),
            b => moteur::ateliers::recettes(d, b)
                .iter()
                .filter(|r| r.sortie == x.objet)
                .map(|r| r.id.clone())
                .collect(),
        };
        for recette in recettes {
            let a = Action::LancerChaine {
                batiment: x.batiment,
                recette,
                quantite: manque as u32,
            };
            if agir(d, e, a, t, c) {
                break;
            }
        }
    }
}

pub fn tableau(d: &Donnees, jours: i64) {
    let essais = [
        Essai {
            nom: "Mineur · 3 passages",
            but: But::Mineur,
            bras: false,
            heures: &[8, 13, 21],
        },
        Essai {
            nom: "Vendeur · 3 passages · bras",
            but: But::Vendeur,
            bras: true,
            heures: &[8, 13, 21],
        },
        Essai {
            nom: "Vendeur · 3 passages",
            but: But::Vendeur,
            bras: false,
            heures: &[8, 13, 21],
        },
        Essai {
            nom: "Vendeur · 1 passage · bras",
            but: But::Vendeur,
            bras: true,
            heures: &[20],
        },
        Essai {
            nom: "Commandes · 3 passages · bras",
            but: But::Commandes,
            bras: true,
            heures: &[8, 13, 21],
        },
        Essai {
            nom: "Commandes · 2 passages",
            but: But::Commandes,
            bras: false,
            heures: &[12, 21],
        },
        Essai {
            nom: "Kits · 3 passages · bras",
            but: But::Kits,
            bras: true,
            heures: &[8, 13, 21],
        },
        Essai {
            nom: "Kits · 1 passage",
            but: But::Kits,
            bras: false,
            heures: &[20],
        },
    ];
    std::thread::scope(|s| {
        let liste: Vec<_> = [5, 10, 20]
            .into_iter()
            .flat_map(|n| essais.iter().map(move |x| (n, x)))
            .map(|(n, x)| s.spawn(move || mesurer(d, n, x, jours)))
            .collect();
        for l in liste {
            println!("{}", l.join().unwrap());
        }
    });
    for niveau in [1, 5] {
        println!("{}", debuter(d, niveau, jours));
    }
}

/// Ce qui manque au colon pour monter ce plan : machines et moule.
fn manque_au_plan(d: &Donnees, e: &EtatBase, m: &faconneuse::MontageLigne) -> Vec<(String, u32)> {
    let stock = faconneuse::stock_machines(d, e);
    let mut manque: Vec<(String, u32)> = faconneuse::machines_posees(&m.plan)
        .into_iter()
        .filter(|(k, _)| k != "poubelle")
        .filter_map(|(k, q)| {
            let n = q.saturating_sub(stock.get(&k).copied().unwrap_or(0));
            (n > 0).then(|| (format!("machine_{k}"), n))
        })
        .collect();
    if !faconneuse::moule_possede(e, &m.moule) {
        manque.push((format!("moule_{}", m.moule), 1));
    }
    manque
}

/// Le vendeur d'un objet, le moins cher.
fn vendeur(d: &Donnees, objet: &str) -> Option<(String, f64)> {
    d.metropole
        .articles
        .iter()
        .filter(|a| a.objet == objet)
        .filter_map(|a| Some((a.compagnie.clone(), a.achat?)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// Acheter, si l'argent suffit (tout est livré avant le passage suivant).
fn acheter(d: &Donnees, e: &mut EtatBase, objet: &str, n: u32, t: i64, c: &mut Compte) -> bool {
    let quantite = f64::from(n);
    let Some((compagnie, _)) = vendeur(d, objet) else {
        return false;
    };
    let articles = vec![Materiau {
        objet: objet.into(),
        quantite,
    }];
    let a = Action::CommanderPanier {
        compagnie,
        articles,
        ville: None,
    };
    agir(d, e, a, t, c)
}

/// Acheter une machine, ou la fabriquer ; les pièces qu'il ne sait pas encore faire s'achètent. `false` : hors de portée.
fn se_procurer(d: &Donnees, e: &mut EtatBase, objet: &str, n: u32, t: i64, c: &mut Compte) -> bool {
    if vendeur(d, objet).is_some() {
        acheter(d, e, objet, n, t, c);
        // Pas assez d'argent : il économise.
        return true;
    }
    let promis = chaine::disponible(d, e).get(objet).copied().unwrap_or(0.0);
    if promis >= f64::from(n) {
        return true;
    }
    let lancer = Action::LancerChaine {
        batiment: IdBatiment::Constructeur,
        recette: objet.into(),
        quantite: n,
    };
    if agir(d, e, lancer, t, c) {
        return true;
    }
    // La chaîne dit ce qui s'achète tout fait.
    let Ok(prevue) = chaine::prevoir(d, e, IdBatiment::Constructeur, objet, n) else {
        return false;
    };
    let mut achete = !prevue.a_acheter.is_empty();
    for x in &prevue.a_acheter {
        achete &= acheter(d, e, &x.objet, x.quantite as u32, t, c);
    }
    achete
}

/// Améliore l'atelier le plus bas ; ses matériaux se fabriquent, ou s'achètent.
fn ameliorer(d: &Donnees, e: &mut EtatBase, t: i64, c: &mut Compte) {
    let mut bas: Vec<IdBatiment> = [IdBatiment::Raffinerie]
        .into_iter()
        .chain(ATELIERS)
        .collect();
    bas.sort_by_key(|b| e.niveau(*b));
    for batiment in &bas {
        let batiment = *batiment;
        if agir(d, e, Action::Ameliorer { batiment }, t, c) {
            return;
        }
    }
    let vise = e.niveau(bas[0]) + 1;
    let Some(cout) = moteur::actions::cout_amelioration(d, bas[0], vise) else {
        return;
    };
    if e.tx < cout.tx {
        return;
    }
    for m in &cout.materiaux {
        let promis = chaine::disponible(d, e)
            .get(&m.objet)
            .copied()
            .unwrap_or(0.0);
        let manque = (m.quantite - promis).ceil();
        if manque < 1.0 {
            continue;
        }
        let quantite = manque as u32;
        let voies = [
            (IdBatiment::Fonderie, m.objet.clone()),
            (IdBatiment::Faconneuse, format!("{}:fer", m.objet)),
            (IdBatiment::Faconneuse, format!("{}:cuivre", m.objet)),
        ];
        let lance = voies.into_iter().any(|(batiment, recette)| {
            let a = Action::LancerChaine {
                batiment,
                recette,
                quantite,
            };
            agir(d, e, a, t, c)
        });
        if !lance {
            acheter(d, e, &m.objet, quantite, t, c);
        }
    }
}

/// Un Worker qui vient de poser ses ateliers : aucune machine de plus que celles du départ, aucun plan. À chaque passage, il
/// monte ce qu'il peut, achète ou fabrique ce qui manque au plan le moins cher, puis sert les compagnies.
fn debuter(d: &Donnees, niveau: u32, jours: i64) -> String {
    let mut e = base(d, niveau, false);
    e.entrepot
        .retain(|o, _| !o.starts_with("machine_") && !o.starts_with("moule_"));
    e.plans_faconneuse.clear();
    e.tx = 1_500;
    let mut c = Compte {
        gestes: 0,
        ventes: 0.0,
        lances: BTreeMap::new(),
        livrees: 0,
    };
    let essai = Essai {
        nom: "Débutant",
        but: But::Commandes,
        bras: false,
        heures: &[8, 13, 21],
    };
    let plans: Vec<faconneuse::MontageLigne> = d
        .faconneuse_lignes
        .piece
        .iter()
        .flat_map(|p| &p.chemin)
        .filter_map(|x| faconneuse::exemple(&x.exemple))
        .collect();
    let mut appris: Vec<(String, i64)> = Vec::new();
    let mut semaines = vec![0.0];
    for h in 0..jours * 24 {
        let t = DEBUT + h * HEURE;
        avancer_avec(d, &mut e, t);
        if h % 6 == 0 {
            entretenir(d, &mut e);
        }
        if h % 168 == 0 && h > 0 {
            semaines.push(c.ventes);
        }
        if !essai.heures.contains(&(h % 24)) {
            continue;
        }
        for m in &plans {
            if !e.plans_faconneuse.contains_key(&m.piece)
                && faconneuse::sauvegarder_plan(d, &mut e, m).is_ok()
            {
                appris.push((m.piece.clone(), h / 24 + 1));
            }
        }
        if std::env::var("SIM_TRACE").is_ok() && h % 24 == 21 && h / 24 % 3 == 0 {
            for b in ATELIERS {
                let file: Vec<String> = moteur::ateliers::promises(d, &e, b)
                    .into_iter()
                    .map(|(r, q, en_cours)| {
                        format!("{}{q:.0} {}", if en_cours { "▶" } else { "" }, r.id)
                    })
                    .collect();
                eprintln!("n{niveau} j{} {b:?} {file:?}", h / 24 + 1);
            }
            let minerais: Vec<String> = [
                "ferrite",
                "cuprite",
                "bauxite",
                "scories",
                "circuit",
                "faisceau",
                "roche_brute",
            ]
            .iter()
            .map(|o| format!("{o} {:.0}", e.stock(o)))
            .collect();
            let ici = |b| {
                moteur::ateliers::promises(d, &e, b)
                    .into_iter()
                    .map(move |(r, q, _)| (b, r, q))
            };
            for (b, r, q) in ici(IdBatiment::Assembleuse).chain(ici(IdBatiment::Constructeur)) {
                let x: Vec<String> = r
                    .entrees
                    .iter()
                    .map(|x| {
                        let dedans = e.stock(&moteur::etat::cle_dans(b, &x.objet));
                        format!(
                            "{} {:.0}+{dedans:.0}/{:.0}",
                            x.objet,
                            e.stock(&x.objet),
                            q * x.quantite / r.quantite
                        )
                    })
                    .collect();
                eprintln!("   {} : {}", r.id, x.join(" "));
            }
            eprintln!("   {} TX · {}", e.tx, minerais.join(" "));
        }
        // Le plan suivant : le moins cher de ceux qu'il sait compléter.
        let prix = |(o, n): &(String, u32)| f64::from(*n) * vendeur(d, o).map_or(700.0, |(_, p)| p);
        let mut suivants: Vec<Vec<(String, u32)>> = plans
            .iter()
            .filter(|m| !e.plans_faconneuse.contains_key(&m.piece))
            .map(|m| manque_au_plan(d, &e, m))
            .collect();
        suivants.sort_by(|a, b| {
            let (a, b): (f64, f64) = (a.iter().map(prix).sum(), b.iter().map(prix).sum());
            a.total_cmp(&b)
        });
        for manque in suivants {
            let mut avance = true;
            for (objet, n) in &manque {
                avance &= se_procurer(d, &mut e, objet, *n, t, &mut c);
            }
            if std::env::var("SIM_TRACE").is_ok() && h % 72 == 21 {
                eprintln!(
                    "plan n{niveau} j{} {avance} {manque:?} {} TX",
                    h / 24 + 1,
                    e.tx
                );
            }
            if avance {
                break;
            }
        }
        // Apprendre d'abord, puis grandir, puis gagner sa journée.
        ameliorer(d, &mut e, t, &mut c);
        passer(d, &mut e, &essai, t, &mut c);
    }
    semaines.push(c.ventes);
    let gains: Vec<String> = semaines
        .windows(2)
        .map(|x| format!("{:.0}", (x[1] - x[0]) / 7.0))
        .collect();
    let liste: Vec<String> = appris.iter().map(|(p, j)| format!("{p} j{j}")).collect();
    let jamais: Vec<&str> = d
        .faconneuse_lignes
        .piece
        .iter()
        .map(|p| p.id.as_str())
        .filter(|p| !e.plans_faconneuse.contains_key(*p))
        .collect();
    format!(
        "n{niveau:<2} Débutant : {} TX/j par semaine · {} commandes · {} TX en main · Raffinerie {}, Façonneuse {}\n     plans : {}\n     jamais : {}",
        gains.join(" / "),
        c.livrees,
        e.tx,
        e.niveau(IdBatiment::Raffinerie),
        e.niveau(IdBatiment::Faconneuse),
        liste.join(", "),
        jamais.join(", ")
    )
}

fn mesurer(d: &Donnees, niveau: u32, essai: &Essai, jours: i64) -> String {
    let mut e = base(d, niveau, essai.bras);
    let mut c = Compte {
        gestes: 0,
        ventes: 0.0,
        lances: BTreeMap::new(),
        livrees: 0,
    };
    let mut travail: BTreeMap<IdBatiment, u32> = BTreeMap::new();
    let mut paliers: Vec<(u32, i64)> = Vec::new();
    let mut releves = 0;
    let mut mw = (0.0, 0.0);
    for h in 0..jours * 24 {
        let t = DEBUT + h * HEURE;
        avancer_avec(d, &mut e, t);
        if h % 6 == 0 {
            entretenir(d, &mut e);
        }
        if std::env::var("SIM_TRACE").is_ok() && essai.but == But::Commandes && h % 24 == 10 {
            // La veille, juste avant le renouvellement : ce qui n'est pas livré, et ce qui lui manquait.
            let t = e.calcule_le;
            for x in e.commandes_jour.liste.iter() {
                let q = f64::from(x.quantite) - e.stock(&x.objet);
                if x.livree || x.fin > t + 3600 {
                    continue;
                }
                eprintln!(
                    "n{niveau} {} jour {} {} × {} {} TX · manque {q:.0}",
                    essai.nom,
                    h / 24,
                    x.quantite,
                    x.objet,
                    x.prix_tx
                );
            }
        }
        if essai.heures.contains(&(h % 24)) {
            passer(d, &mut e, essai, t, &mut c);
        }
        let b = bilan::calculer_avec(d, &e);
        mw = (b.centrale.net_mw, b.demande_mw);
        releves += 1;
        for id in ATELIERS
            .into_iter()
            .chain([IdBatiment::Raffinerie, IdBatiment::Foreuse])
        {
            let tourne = b.machines.get(&id).is_some_and(|m| m.debit_h > 0.0);
            *travail.entry(id).or_default() += u32::from(tourne);
        }
        if essai.but == But::Kits {
            // Le plus haut kit que la base saurait fondre avec tout ce qu'elle a fait.
            let points: u32 = (1..=30)
                .map(|n| kits::unites(n) * e.stock(&kits::objet("kit_soute", n)) as u32)
                .sum();
            for n in [3, 5, 10, 15, 20, 30] {
                if points >= n * (n + 1) / 2 && !paliers.iter().any(|p| p.0 == n) {
                    paliers.push((n, h / 24 + 1));
                }
            }
        }
    }
    if std::env::var("SIM_TRACE").is_ok() {
        // Où en est chaque atelier à la fin, et ce qui l'empêche de continuer.
        for b in ATELIERS {
            let m = match b {
                IdBatiment::Fonderie => &e.fonderie,
                IdBatiment::Faconneuse => &e.faconneuse,
                IdBatiment::Assembleuse => &e.assembleuse,
                _ => &e.constructeur,
            };
            let refus: Vec<String> = m
                .suite
                .iter()
                .map(|c| {
                    let a = Action::LancerAtelier {
                        batiment: b,
                        recette: c.recette.clone(),
                        quantite: c.quantite,
                        ensuite: false,
                    };
                    let t = e.calcule_le;
                    let r = jouer_avec(d, &mut e.clone(), &a, t);
                    format!("{} × {} : {:?}", c.quantite, c.recette, r.err())
                })
                .collect();
            eprintln!(
                "n{niveau} {} {b:?} : {:?} {:?} · file {refus:?}",
                essai.nom, m.recette, m.quantite
            );
        }
    }
    let mut reste: Vec<(String, f64)> = e
        .entrepot
        .iter()
        .filter(|(o, _)| !o.contains(':') && !o.starts_with("machine_") && !o.starts_with("moule_"))
        .map(|(o, q)| (o.clone(), q * d.poids_kg(o)))
        .collect();
    reste.sort_by(|a, b| b.1.total_cmp(&a.1));
    let pct = |b: IdBatiment| {
        100.0 * f64::from(travail.get(&b).copied().unwrap_or(0)) / f64::from(releves)
    };
    let mut faits: Vec<(&String, &u32)> = c.lances.iter().collect();
    faits.sort_by(|a, b| b.1.cmp(a.1));
    format!(
        "n{niveau:<2} {:<30} {:>7.0} TX/j · {:>4.1} gestes/j · {} commandes · travail Exc {:.0} Raf {:.0} Fond {:.0} Faç {:.0} Ass {:.0} Con {:.0} % · {:.0}/{:.0} MW{}\n     reste (kg) {}\n     faits {}",
        essai.nom,
        c.ventes / jours as f64,
        f64::from(c.gestes) / jours as f64,
        c.livrees,
        pct(IdBatiment::Foreuse),
        pct(IdBatiment::Raffinerie),
        pct(IdBatiment::Fonderie),
        pct(IdBatiment::Faconneuse),
        pct(IdBatiment::Assembleuse),
        pct(IdBatiment::Constructeur),
        mw.1,
        mw.0,
        if paliers.is_empty() {
            String::new()
        } else {
            format!(
                " · kits : {}",
                paliers
                    .iter()
                    .map(|(n, j)| format!("niv. {n} au jour {j}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        },
        reste
            .iter()
            .take(6)
            .map(|(o, q)| format!("{o} {q:.0}"))
            .collect::<Vec<_>>()
            .join(" · "),
        faits
            .iter()
            .take(9)
            .map(|(o, q)| format!("{q} {o}"))
            .collect::<Vec<_>>()
            .join(" · "),
    )
}
