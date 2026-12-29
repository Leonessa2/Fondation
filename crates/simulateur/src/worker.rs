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
use moteur::montages;
use moteur::programmes;
use moteur::speciales;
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
    /// D1630 : vend ses minerais en trop, et met son argent et ses ateliers dans de meilleures baies de calcul.
    Processeurs,
}

struct Essai {
    nom: &'static str,
    but: But,
    bras: bool,
    /// Les heures de connexion, dans la journée.
    heures: &'static [i64],
}

fn base(d: &Donnees, niveau: u32, bras: bool, generation_max: u8) -> EtatBase {
    let mut e = EtatBase::neuve_avec(d, DEBUT);
    e.tutoriel = TUTO_LIBRE;
    e.ligue = Some(Ligue::Worker);
    // SIM_GRAINE=1, 2… : d'autres commandes de compagnies, pour ne pas juger sur une seule partie.
    if let Some(g) = std::env::var("SIM_GRAINE")
        .ok()
        .and_then(|g| g.parse::<u32>().ok())
    {
        e.emplacement = g;
    }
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
    let robots = d.production.foreuse.places_robots(niveau);
    e.foreuse.robots = vec![1; robots];
    // Le Commandement aussi suit la base, avec un peu d'avance : à son niveau s'il suffit, plus haut sinon ; ses baies, de
    // la génération que la base sait faire (D1630 : III au niveau 10, IV au 20, V au 30). SIM_GEN=2 : la Gen II partout.
    e.commandement.ia = true;
    e.commandement.personnel.clear();
    let plafond = std::env::var("SIM_GEN")
        .ok()
        .and_then(|g| g.parse::<u8>().ok())
        .unwrap_or(5)
        .min(generation_max);
    let generation = (2 + niveau / 10).min(5).min(u32::from(plafond)) as u8;
    let max = d.batiments.regles.niveau_max;
    // Vers le niveau 50, la Gen II ne suffit plus, même au Commandement le plus haut : il a déjà la suivante.
    'commandement: for generation in generation..=5 {
        for n in (niveau.max(10)..=max).step_by(2) {
            e.batiments
                .get_mut(&IdBatiment::Commandement)
                .unwrap()
                .niveau = n;
            let places = d.production.commandement.places(n);
            for g in 2..=generation {
                e.commandement.baies = vec![g; places];
                let b = bilan::calculer_avec(d, &e);
                if b.cpu_total >= b.cpu_utilise + 3 + niveau / 4 {
                    break 'commandement;
                }
            }
        }
    }
    // La Centrale suit la base de la même façon.
    let modele: Ligne = e.centrale.lignes[0].clone();
    for n in (niveau.max(10)..=max).step_by(2) {
        e.batiments.get_mut(&IdBatiment::Centrale).unwrap().niveau = n;
        let etage = d.centrale.emplacements_etage(n);
        let g = d.centrale.generation_max(n).min(plafond);
        let mut l = modele.clone();
        l.pompes = vec![Some(g); etage];
        l.chaudieres = vec![Some(g); etage];
        l.turbines = vec![Some(g); etage];
        e.centrale.lignes = vec![l; d.centrale.lignes(n)];
        entretenir(d, &mut e);
        let b = bilan::calculer_avec(d, &e);
        if b.centrale.net_mw > b.demande_mw * 1.1 {
            break;
        }
    }
    // D1624 : un colon de ce niveau a ouvert de quoi occuper ses robots.
    for r in [
        "sous_sol_100m",
        "sous_sol_200m",
        "sous_sol_350m",
        "sous_sol_500m",
        "sous_sol_700m",
        "sous_sol_1000m",
    ] {
        let b = bilan::calculer_avec(d, &e);
        let frein = b.machines[&IdBatiment::Foreuse].frein;
        if frein != Some(bilan::Frein::Plafond) || std::env::var("SIM_50M").is_ok() {
            break;
        }
        e.recherches.insert(r.into());
        let _ = jouer_avec(d, &mut e, &Action::RepartirProfondeurs, DEBUT);
        e.foreuse.changements.clear();
    }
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
    if std::env::var("SIM_TRACE").is_ok() {
        let b = bilan::calculer_avec(d, &e);
        eprintln!(
            "base n{niveau} : CPU {}/{} (Commandement {}, Gen {}), Centrale {} (Gen {:?}, {:.0}/{:.0} MW), Excavation {:?}, {:?}",
            b.cpu_utilise,
            b.cpu_total,
            e.niveau(IdBatiment::Commandement),
            e.commandement.baies[0],
            e.niveau(IdBatiment::Centrale),
            e.centrale.lignes[0].pompes[0],
            b.demande_mw,
            b.centrale.net_mw,
            b.machines[&IdBatiment::Foreuse],
            e.recherches
        );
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
    /// Ce qu'ont payé les commandes spéciales (D1636), à part des ventes.
    speciales: i64,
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
        .filter(|(o, q)| **q >= 1.0 && choix(o) && d.valeur(o).is_some())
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
    for (compagnie, articles) in par_compagnie(d, articles) {
        let valeur: f64 = articles
            .iter()
            .map(|a| a.quantite * repris(d, &a.objet))
            .sum();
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
}

/// D1798 : ce qu'en donne celui qui le reprend : Sellr au prix plein, la casse le quart.
pub fn repris(d: &Donnees, objet: &str) -> f64 {
    d.repreneur(objet)
        .and_then(|c| d.rachat(objet, c))
        .unwrap_or(0.0)
}

/// D1770, D1785, D1798 : Sellr prend le minerai et les coulées de la Fonderie ; le reste va à la casse ; un lot chacune, le plus gros d'abord.
pub fn par_compagnie(d: &Donnees, articles: Vec<Materiau>) -> Vec<(String, Vec<Materiau>)> {
    let mut lots: BTreeMap<String, Vec<Materiau>> = BTreeMap::new();
    for a in articles {
        if let Some(c) = d.repreneur(&a.objet) {
            lots.entry(c.to_string()).or_default().push(a);
        }
    }
    let vaut = |l: &[Materiau]| -> f64 { l.iter().map(|a| a.quantite * repris(d, &a.objet)).sum() };
    let mut lots: Vec<_> = lots.into_iter().collect();
    lots.sort_by(|a, b| vaut(&b.1).total_cmp(&vaut(&a.1)));
    lots
}

/// Ce qui se fabrique avec ce qu'on a, et sa valeur par heure d'atelier.
fn meilleurs(d: &Donnees, e: &EtatBase) -> Vec<(f64, IdBatiment, String, String, f64)> {
    let mut liste = Vec::new();
    let machines = bilan::calculer_avec(d, e).machines;
    for b in [IdBatiment::Constructeur, IdBatiment::Assembleuse] {
        // La cadence du bilan est celle de ce qu'il monte : on la ramène à un assemblage ordinaire (D1628 : avec son plan).
        let temps = |r: &moteur::donnees::RecetteFaconneuse| match b {
            IdBatiment::Constructeur => r.temps() * montages::part(d, e, &r.id),
            _ => r.temps() * programmes::part(d, e, &r.id),
        };
        let machine = match b {
            IdBatiment::Constructeur => &e.constructeur,
            _ => &e.assembleuse,
        };
        let recettes = moteur::ateliers::recettes(d, b);
        let choisie = recettes
            .iter()
            .find(|r| Some(&r.id) == machine.recette.as_ref());
        let par_h = machines.get(&b).map_or(0.0, |m| m.capacite_h) * choisie.map_or(1.0, temps);
        let par_h = par_h.max(1.0);
        for r in recettes {
            // D1798 : il ne fabrique pour vendre que ce qui rapporte plus que son minerai chez Sellr.
            let Some(minerais) = chaine::minerais_pris(d, e, b, r, 1.0) else {
                continue;
            };
            let brut: f64 = minerais.iter().map(|(o, (kg, _))| kg * repris(d, o)).sum();
            let prix = repris(d, &r.sortie) - brut / r.quantite;
            if prix <= 0.0 {
                continue;
            }
            let Ok(ch) = chaine::prevoir(d, e, b, &r.id, r.quantite as u32) else {
                continue;
            };
            if !ch.matieres.is_empty() || !ch.a_monter.is_empty() || !ch.files_pleines.is_empty() {
                continue;
            }
            let h = temps(r) / par_h;
            // D1634 : son programme en donne un peu plus.
            let plus = match b {
                IdBatiment::Assembleuse => programmes::en_plus(d, e, &r.id),
                _ => 0.0,
            };
            liste.push((
                prix * r.quantite * (1.0 + plus) / h.max(0.05),
                b,
                r.id.clone(),
                r.sortie.clone(),
                h,
            ));
        }
    }
    liste.sort_by(|a, b| b.0.total_cmp(&a.0));
    liste
}

/// D1628 : le plan de montage de ce qu'il va lancer, une fois par objet. `SIM_SANS_PLAN` : le montage d'usine.
fn planifier(d: &Donnees, e: &mut EtatBase, recette: &str, t: i64, c: &mut Compte) {
    if e.plans_montage.contains_key(recette) || std::env::var("SIM_SANS_PLAN").is_ok() {
        return;
    }
    let nb = montages::bras(d, e.niveau(IdBatiment::Constructeur));
    let plan = montages::meilleur(d, recette, nb).1;
    let recette = recette.to_string();
    agir(d, e, Action::SauvegarderMontage { recette, plan }, t, c);
}

/// D1632 : le programme à deux bras de tout ce que l'Assembleuse aura à faire pour cette commande, une fois par objet.
/// `SIM_SANS_PROGRAMME` : le montage d'usine.
fn programmer(
    d: &Donnees,
    e: &mut EtatBase,
    batiment: IdBatiment,
    recette: &str,
    t: i64,
    c: &mut Compte,
) {
    if std::env::var("SIM_SANS_PROGRAMME").is_ok() {
        return;
    }
    let Ok(x) = chaine::prevoir(d, e, batiment, recette, 1) else {
        return;
    };
    for etape in x.etapes {
        if etape.batiment != IdBatiment::Assembleuse || e.programmes.contains_key(&etape.recette) {
            continue;
        }
        let Some(modele) = programmes::modele(d, &etape.recette) else {
            continue;
        };
        let programme = programmes::a_deux_bras(d, &modele);
        let recette = etape.recette;
        agir(
            d,
            e,
            Action::SauvegarderProgramme { recette, programme },
            t,
            c,
        );
    }
}

fn passer(d: &Donnees, e: &mut EtatBase, essai: &Essai, t: i64, c: &mut Compte) {
    use IdBatiment::*;
    let vider = |batiment, partie| Action::Vider {
        batiment,
        partie,
        objet: None,
    };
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
        if essai.bras {
            rendre_speciales(d, e, t, c);
        }
    }
    match essai.but {
        But::Mineur => vendre(d, e, t, c, |o| minerais.iter().any(|m| m == o)),
        // Une baie de plus avale des tonnes de minerai : il en garde davantage, sans boucher son Entrepôt.
        But::Processeurs => {
            let capacite = d.production.entrepot.capacite_kg(e.niveau(Entrepot));
            let garde = (0.03 * capacite).clamp(RESERVE_KG, 12_000.0);
            let trop: Vec<String> = minerais
                .iter()
                .filter(|m| e.stock(m) > garde)
                .cloned()
                .collect();
            vendre(d, e, t, c, |o| trop.iter().any(|m| m == o));
            calculer_mieux(d, e, t, c);
        }
        But::Vendeur | But::Commandes => {
            let finis: Vec<String> = c.lances.keys().cloned().collect();
            vendre(d, e, t, c, |o| finis.iter().any(|f| f == o));
            // Les minerais dont il n'a pas l'usage : ce qui dépasse une réserve, et ce que ses commandes attendent.
            let promis = match essai.but {
                But::Commandes => pour_commandes(d, e),
                _ => BTreeMap::new(),
            };
            let trop: Vec<String> = minerais
                .iter()
                .filter(|m| e.stock(m) > RESERVE_KG + promis.get(*m).copied().unwrap_or(0.0))
                .cloned()
                .chain(
                    (e.stock("roche_brute")
                        > 0.3 * d.production.entrepot.capacite_kg(e.niveau(Entrepot)))
                    .then(|| "roche_brute".into()),
                )
                .collect();
            vendre(d, e, t, c, |o| trop.iter().any(|m| m == o));
            // Trois produits par passage, de quoi occuper l'atelier jusqu'au prochain.
            let mut lances = 0;
            let absence = 24.0 / essai.heures.len() as f64;
            for (_, b, recette, sortie, h) in meilleurs(d, e) {
                if lances == 3 {
                    break;
                }
                if b == Constructeur {
                    planifier(d, e, &recette, t, c);
                }
                programmer(d, e, b, &recette, t, c);
                let r = moteur::ateliers::recettes(d, b)
                    .iter()
                    .find(|r| r.id == recette)
                    .unwrap();
                // Ce qu'il attend déjà ne se relance pas.
                if moteur::ateliers::promises(d, e, b)
                    .iter()
                    .any(|(x, _, _)| x.id == recette)
                {
                    continue;
                }
                // De quoi occuper l'atelier un tiers de l'absence, trois fois, sans remplir l'Entrepôt de pièces.
                let poids = |o: &str| d.objet(o).map_or(1.0, |x| x.poids_kg);
                let pese: f64 = r.entrees.iter().map(|m| m.quantite * poids(&m.objet)).sum();
                let place = 0.2 * d.production.entrepot.capacite_kg(e.niveau(Entrepot));
                let lots = (absence / 3.0 / h.max(0.01)).min(place / pese.max(1.0));
                let lots = lots.clamp(1.0, 300.0).ceil();
                let mut quantite = (r.quantite * lots) as u32;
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
            planifier(d, e, &recette, t, c);
            programmer(d, e, Constructeur, &recette, t, c);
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

/// D1630 : ses baies de calcul montent d'une génération à la fois ; celles qu'il remplace servent aux suivantes.
fn calculer_mieux(d: &Donnees, e: &mut EtatBase, t: i64, c: &mut Compte) {
    for generation in (3..=5).rev() {
        while e.stock(&format!("baie_{generation}")) >= 1.0
            && agir(d, e, Action::PoserBaie { generation }, t, c)
        {
            *c.lances.entry(format!("baie_{generation}")).or_default() += 1;
        }
    }
    let basse = e.commandement.baies.iter().copied().min().unwrap_or(1);
    let vise = (basse + 1).clamp(3, 5);
    let recette = format!("baie_{vise}");
    planifier(d, e, &recette, t, c);
    programmer(d, e, IdBatiment::Constructeur, &recette, t, c);
    for quantite in [3, 2, 1] {
        let promis = moteur::ateliers::promises(d, e, IdBatiment::Constructeur);
        if promis.iter().any(|(r, _, _)| r.id == recette) {
            return;
        }
        let Ok(x) = chaine::prevoir(d, e, IdBatiment::Constructeur, &recette, quantite) else {
            return;
        };
        let prix: Option<f64> = x
            .matieres
            .iter()
            .map(|m| Some(vendeur(d, &m.objet)?.1 * m.quantite.ceil()))
            .sum();
        if std::env::var("SIM_PROCESSEURS").is_ok() {
            println!(
                "{recette} × {quantite} : {:?} TX sur {}, matières {:?}, à monter {:?}, files {:?}",
                prix, e.tx, x.matieres, x.a_monter, x.files_pleines
            );
        }
        if !x.files_pleines.is_empty() || prix.is_none_or(|p| p > e.tx as f64) {
            continue;
        }
        for m in &x.matieres {
            acheter(d, e, &m.objet, m.quantite.ceil() as u32, t, c);
        }
        let a = Action::LancerChaine {
            batiment: IdBatiment::Constructeur,
            recette: recette.clone(),
            quantite,
        };
        if agir(d, e, a, t, c) {
            return;
        }
    }
}

/// D1636 : celui qui prend le temps de repenser ses montages : trois étoiles à chaque commande spéciale, le plus qu'on
/// puisse en tirer. Les prototypes sont ceux des essais du moteur ; au Constructeur, le meilleur plan qu'il trouve.
fn rendre_speciales(d: &Donnees, e: &mut EtatBase, t: i64, c: &mut Compte) {
    #[derive(serde::Deserialize)]
    struct Preuve {
        commande: String,
        prototype: speciales::Prototype,
    }
    for x in e.speciales.liste.clone() {
        let Some(f) = speciales::fiche(d, &x.id).filter(|_| x.etoiles == 0) else {
            continue;
        };
        let prototype = if f.batiment == IdBatiment::Constructeur {
            let bras = f.bras.unwrap_or(2) as usize;
            let plan = montages::meilleur(d, &f.recette, bras).1;
            speciales::Prototype::Plan { plan }
        } else {
            let liste: Vec<Preuve> =
                serde_json::from_str(include_str!("../../moteur/src/speciales_preuves.json"))
                    .expect("des preuves");
            match liste.into_iter().find(|p| p.commande == x.id) {
                Some(p) => p.prototype,
                None => continue,
            }
        };
        let (avant, commande) = (e.tx, x.id);
        if agir(
            d,
            e,
            Action::RendreSpeciale {
                commande,
                prototype,
            },
            t,
            c,
        ) {
            c.speciales += e.tx - avant;
        }
    }
}

/// Livre les commandes du jour qui sont prêtes, et lance ce qui manque aux autres.
/// Les minerais que ses commandes du jour attendent encore.
fn pour_commandes(d: &Donnees, e: &EtatBase) -> BTreeMap<String, f64> {
    let mut promis = BTreeMap::new();
    for x in e.commandes_jour.liste.iter().filter(|x| !x.livree) {
        let recettes = moteur::ateliers::recettes(d, x.batiment);
        let Some(r) = recettes.iter().find(|r| r.sortie == x.objet) else {
            continue;
        };
        let lots = f64::from(x.quantite) / r.quantite;
        for (o, (kg, _)) in chaine::minerais_pris(d, e, x.batiment, r, lots).unwrap_or_default() {
            *promis.entry(o).or_insert(0.0) += kg;
        }
    }
    promis
}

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
            if x.batiment == IdBatiment::Constructeur {
                planifier(d, e, &recette, t, c);
            }
            programmer(d, e, x.batiment, &recette, t, c);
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
        Essai {
            nom: "Processeurs · 3 passages · bras",
            but: But::Processeurs,
            bras: true,
            heures: &[8, 13, 21],
        },
    ];
    // SIM_BASES=30,50,100 : ces niveaux de base-là.
    let bases: Vec<u32> = std::env::var("SIM_BASES")
        .map(|s| s.split(',').filter_map(|n| n.trim().parse().ok()).collect())
        .unwrap_or_else(|_| vec![5, 10, 20, 30]);
    std::thread::scope(|s| {
        let debutants: Vec<_> = [1, 5]
            .into_iter()
            .filter(|_| std::env::var("SIM_SEUL").is_err())
            .map(|n| s.spawn(move || debuter(d, n, jours)))
            .collect();
        let liste: Vec<_> = bases
            .iter()
            .flat_map(|n| essais.iter().map(move |x| (*n, x)))
            // SIM_SEUL=Commandes : ces joueurs-là seulement.
            .filter(|(_, x)| std::env::var("SIM_SEUL").map_or(true, |s| x.nom.contains(&s)))
            .map(|(n, x)| s.spawn(move || mesurer(d, n, x, jours)))
            .collect();
        for l in liste {
            println!("{}", l.join().unwrap());
        }
        for l in debutants {
            println!("{}", l.join().unwrap());
        }
    });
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

/// D1624 : des robots plein l'Excavation, et la recherche suivante quand elle bute sur son plafond.
fn creuser(d: &Donnees, e: &mut EtatBase, t: i64, c: &mut Compte) {
    // D1651 : pendant le chantier d'un étage, il descend avec son mécha.
    crate::excavation::equiper(d, e, |e, action| agir(d, e, action, t, c));
    crate::excavation::descendre(d, e, |e, action| agir(d, e, action, t, c));
    while e.stock("robx_1") >= 1.0 && agir(d, e, Action::PoserRobot { generation: 1 }, t, c) {}
    let places = d
        .production
        .foreuse
        .places_robots(e.niveau(IdBatiment::Foreuse));
    let plafond = |e: &EtatBase| {
        let b = bilan::calculer_avec(d, e);
        b.machines[&IdBatiment::Foreuse].frein == Some(bilan::Frein::Plafond)
    };
    if !plafond(e) {
        if e.foreuse.robots.len() < places {
            let n = (places - e.foreuse.robots.len()) as u32;
            se_procurer(d, e, "robx_1", n.min(6), t, c);
        }
        return;
    }
    if !moteur::recherches::repartition(d, e, t).is_empty() {
        agir(d, e, Action::RepartirProfondeurs, t, c);
        return;
    }
    if e.recherche.is_some() {
        return;
    }
    let suivante = d.production.recherche.iter().find(|r| {
        r.id.starts_with("sous_sol")
            && !e.recherches.contains(&r.id)
            && moteur::recherches::faite(e, r.avant.as_deref())
    });
    let Some(f) = suivante else { return };
    if e.tx < f.prix_tx + moteur::recherches::prix_ouvriers(d, e, f) {
        return;
    }
    let mut pret = true;
    for m in &f.materiaux {
        let promis = chaine::disponible(d, e)
            .get(&m.objet)
            .copied()
            .unwrap_or(0.0);
        let manque = (m.quantite - promis).ceil();
        if manque > 0.0 {
            pret = false;
            let quantite = manque as u32;
            let lance = [IdBatiment::Assembleuse, IdBatiment::Constructeur]
                .into_iter()
                .any(|batiment| {
                    let recette = m.objet.clone();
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
    if pret {
        let recherche = f.id.clone();
        let acheter = true;
        agir(d, e, Action::Rechercher { recherche, acheter }, t, c);
    }
}

/// Le Commandement et la Centrale du débutant suivent sa base : des baies de calcul, des étages de chaudières, puis le niveau
/// suivant. `false` : la base ne peut pas grandir sans eux.
fn soutenir(d: &Donnees, e: &mut EtatBase, t: i64, c: &mut Compte) -> bool {
    let b = bilan::calculer_avec(d, e);
    let monter = |e: &mut EtatBase, c: &mut Compte, batiment| {
        if !agir(d, e, Action::Ameliorer { batiment }, t, c)
            && !e.preparations.iter().any(|p| p.batiment == batiment)
        {
            agir(d, e, Action::PreparerAmelioration { batiment }, t, c);
        }
    };
    if std::env::var("SIM_NIVEAUX").is_ok() {
        eprintln!(
            "soutien j{} CPU {}/{} · {:.0}/{:.0} MW · Commandement {} Centrale {} · {} TX · prep {:?}",
            (t - DEBUT) / 86_400 + 1,
            b.cpu_utilise,
            b.cpu_total,
            b.demande_mw,
            b.centrale.net_mw,
            e.niveau(IdBatiment::Commandement),
            e.niveau(IdBatiment::Centrale),
            e.tx,
            e.preparations.iter().map(|p| (p.batiment, &p.mis)).collect::<Vec<_>>()
        );
    }
    let mut suit = true;
    if b.cpu_total < b.cpu_utilise + 3 {
        suit = false;
        let pose = Action::PoserBaie { generation: 1 };
        let places = d
            .production
            .commandement
            .places(e.niveau(IdBatiment::Commandement));
        if places > e.commandement.personnel.len() + e.commandement.baies.len() {
            if !agir(d, e, pose, t, c) {
                acheter(d, e, "baie_1", 1, t, c);
            }
        } else if let (Some(i), true) = (
            e.commandement.baies.iter().position(|g| *g == 1),
            e.tx > 5_000,
        ) {
            // Cinq baies Gen I (600 TX) fusionnées en une Gen II, à la place d'une Gen I : + 3 CPU.
            e.commandement.baies[i] = 2;
            e.tx -= 3_000;
            c.gestes += 4;
        } else {
            monter(e, c, IdBatiment::Commandement);
        }
    }
    if b.centrale.net_mw < b.demande_mw * 1.1 + 5.0 {
        suit = false;
        let n = e.niveau(IdBatiment::Centrale);
        let etage = d.centrale.emplacements_etage(n);
        let mut lignes = e.centrale.lignes.clone();
        let vide = lignes.iter().position(|l| l.pompes.len() < etage);
        match vide {
            Some(i) if e.tx >= 1_100 => {
                lignes[i].pompes.push(Some(1));
                lignes[i].chaudieres.push(Some(1));
                lignes[i].turbines.push(Some(1));
                e.centrale.lignes = lignes;
                e.tx -= 1_100;
                c.gestes += 3;
            }
            Some(_) => {}
            None if lignes.len() < d.centrale.lignes(n) => {
                let mut l = lignes[0].clone();
                for x in [&mut l.pompes, &mut l.chaudieres, &mut l.turbines] {
                    x.clear();
                }
                e.centrale.lignes.push(l);
            }
            None => monter(e, c, IdBatiment::Centrale),
        }
    }
    suit
}

/// Améliore l'atelier le plus bas ; ses matériaux se fabriquent, ou s'achètent.
fn ameliorer(d: &Donnees, e: &mut EtatBase, t: i64, c: &mut Compte) {
    let mut bas: Vec<IdBatiment> = [IdBatiment::Foreuse, IdBatiment::Raffinerie]
        .into_iter()
        .chain(ATELIERS)
        .collect();
    bas.sort_by_key(|b| e.niveau(*b));
    for batiment in &bas {
        let batiment = *batiment;
        if std::env::var("SIM_NIVEAUX").is_ok() {
            let a = Action::Ameliorer { batiment };
            let refus = jouer_avec(d, &mut e.clone(), &a, t).err();
            let jour = (t - DEBUT) / 86_400 + 1;
            eprintln!(
                "j{jour} {batiment:?} n{} {refus:?} {} TX",
                e.niveau(batiment),
                e.tx
            );
        }
        if agir(d, e, Action::Ameliorer { batiment }, t, c) {
            return;
        }
    }
    // D1625 : les matériaux des prochains niveaux se mettent de côté ; les ateliers font ce qui manque.
    for batiment in bas {
        let preparee = e.preparations.iter().any(|p| p.batiment == batiment);
        if !preparee {
            agir(d, e, Action::PreparerAmelioration { batiment }, t, c);
        }
    }
}

/// Un Worker qui vient de poser ses ateliers : aucune machine de plus que celles du départ, aucun plan. À chaque passage, il
/// monte ce qu'il peut, achète ou fabrique ce qui manque au plan le moins cher, puis sert les compagnies.
fn debuter(d: &Donnees, niveau: u32, jours: i64) -> String {
    let mut e = base(d, niveau, false, 5);
    e.entrepot
        .retain(|o, _| !o.starts_with("machine_") && !o.starts_with("moule_"));
    e.plans_faconneuse.clear();
    e.recherches.clear();
    e.foreuse.profondeurs.clear();
    // Il n'a monté que sa chaîne : le reste de la base est encore au niveau 0.
    for (b, x) in e.batiments.iter_mut() {
        x.niveau = match b {
            IdBatiment::Foreuse | IdBatiment::Raffinerie | IdBatiment::Entrepot => niveau,
            IdBatiment::Labo | IdBatiment::Chantier => 1,
            b if ATELIERS.contains(b) => niveau,
            _ => 0,
        };
    }
    // Son Commandement et sa Centrale sont ceux de son niveau, en Gen I.
    let (mut lignes, cent) = (e.centrale.lignes.clone(), d.centrale.clone());
    let appui = niveau.max(3);
    for b in [IdBatiment::Commandement, IdBatiment::Centrale] {
        e.batiments.get_mut(&b).unwrap().niveau = appui;
    }
    lignes.truncate(cent.lignes(appui));
    for l in &mut lignes {
        for x in [&mut l.pompes, &mut l.chaudieres, &mut l.turbines] {
            *x = vec![Some(1); cent.emplacements_etage(appui)];
        }
    }
    e.centrale.lignes = lignes;
    // L'Opérateur, transféré pendant la prise en main.
    e.commandement.ia = true;
    e.commandement.personnel.clear();
    e.commandement.baies = vec![1; d.production.commandement.places(appui)];
    e.foreuse.robots.truncate(6);
    e.tx = 1_500;
    let mut c = Compte {
        gestes: 0,
        ventes: 0.0,
        lances: BTreeMap::new(),
        livrees: 0,
        speciales: 0,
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
    let mut creuse: Vec<String> = Vec::new();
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
        for r in &e.recherches {
            let m = r.trim_start_matches("sous_sol_");
            if !creuse.iter().any(|x| x.starts_with(m)) {
                creuse.push(format!("{m} j{}", h / 24 + 1));
            }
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
        // D1618 : ce que plus rien ne prépare se refait d'un geste.
        if !chaine::a_refaire(d, &e).etapes.is_empty() {
            agir(d, &mut e, Action::CompleterChaine, t, &mut c);
        }
        // Apprendre d'abord, puis grandir, puis gagner sa journée.
        if soutenir(d, &mut e, t, &mut c) {
            creuser(d, &mut e, t, &mut c);
            ameliorer(d, &mut e, t, &mut c);
        }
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
        "n{niveau:<2} Débutant : {} TX/j par semaine · {} commandes · spéciales {} TX en tout · {} TX en main · Excavation {} ({} robots, {}), Raffinerie {}, Façonneuse {}\n     plans : {}\n     jamais : {}",
        gains.join(" / "),
        c.livrees,
        c.speciales,
        e.tx,
        e.niveau(IdBatiment::Foreuse),
        e.foreuse.robots.len(),
        creuse.join(", "),
        e.niveau(IdBatiment::Raffinerie),
        e.niveau(IdBatiment::Faconneuse),
        liste.join(", "),
        jamais.join(", ")
    )
}

fn mesurer(d: &Donnees, niveau: u32, essai: &Essai, jours: i64) -> String {
    // Celui-là part de la Gen II : il fait les suivantes.
    let generation_max = if essai.but == But::Processeurs { 2 } else { 5 };
    let mut e = base(d, niveau, essai.bras, generation_max);
    let mut c = Compte {
        gestes: 0,
        ventes: 0.0,
        lances: BTreeMap::new(),
        livrees: 0,
        speciales: 0,
    };
    let mut trous: Vec<String> = Vec::new();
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
        if std::env::var("SIM_PROMIS").is_ok() {
            // Ce qui se perd tout seul, entre deux passages.
            let trou: Vec<String> = chaine::a_refaire(d, &e)
                .etapes
                .iter()
                .map(|x| format!("{} {}", x.quantite, x.recette))
                .collect();
            if !trou.is_empty() && trou != trous {
                let files: Vec<String> = ATELIERS
                    .into_iter()
                    .flat_map(|b| moteur::ateliers::promises(d, &e, b))
                    .map(|(r, q, en_cours)| {
                        format!("{}{q:.3} {}", if en_cours { "▶" } else { "" }, r.id)
                    })
                    .collect();
                let negatifs: Vec<String> = chaine::disponible(d, &e)
                    .into_iter()
                    .filter(|(_, q)| *q < -1e-6)
                    .map(|(o, q)| {
                        let dedans: Vec<String> = ATELIERS
                            .into_iter()
                            .map(|b| format!("{:.2}", e.stock(&moteur::etat::cle_dans(b, &o))))
                            .collect();
                        format!(
                            "{o} {q:.3} (stock {:.2}, dedans {})",
                            e.stock(&o),
                            dedans.join("/")
                        )
                    })
                    .collect();
                eprintln!(
                    "n{niveau} {} j{} {} h : {negatifs:?} · {files:?}",
                    essai.nom,
                    h / 24,
                    h % 24
                );
            }
            trous = trou;
        }
        if essai.heures.contains(&(h % 24)) {
            // D1618 : ce que plus rien ne prépare se refait d'un geste.
            if !chaine::a_refaire(d, &e).etapes.is_empty() {
                agir(d, &mut e, Action::CompleterChaine, t, &mut c);
            }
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
        if essai.but == But::Processeurs {
            // Le jour de sa première baie de chaque génération, puis du jour où toutes y sont.
            let baies = &e.commandement.baies;
            for g in 3..=5_u8 {
                for (n, fait) in [
                    (u32::from(g), baies.iter().any(|x| *x >= g)),
                    (u32::from(g) * 10, baies.iter().all(|x| *x >= g)),
                ] {
                    if fait && !paliers.iter().any(|p| p.0 == n) {
                        paliers.push((n, h / 24 + 1));
                    }
                }
            }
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
        let machines = bilan::calculer_avec(d, &e).machines;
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
                    let manque: Vec<String> = moteur::ateliers::recettes(d, b)
                        .iter()
                        .find(|r| r.id == c.recette)
                        .map(|r| {
                            r.entrees
                                .iter()
                                .map(|m| {
                                    format!("{} {}/{}", m.objet, e.stock(&m.objet), m.quantite)
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    format!("{} × {} : {:?} {manque:?}", c.quantite, c.recette, r.err())
                })
                .collect();
            eprintln!(
                "n{niveau} {} {b:?} : {:?} {:?} · {:?} · file {refus:?}",
                essai.nom,
                m.recette,
                m.quantite,
                machines.get(&b)
            );
        }
    }
    if std::env::var("SIM_TRACE").is_ok() {
        let x = chaine::a_refaire(d, &e);
        let r = chaine::completer(d, &mut e.clone(), e.calcule_le);
        eprintln!("n{niveau} {} à refaire {x:?} : {r:?}", essai.nom);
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
        "n{niveau:<2} {:<30} {:>7.0} TX/j · {:>4.1} gestes/j · {} commandes · spéciales {:.0} TX/j · travail Exc {:.0} Raf {:.0} Fond {:.0} Faç {:.0} Ass {:.0} Con {:.0} % · {:.0}/{:.0} MW{}\n     reste (kg) {}\n     faits {}",
        essai.nom,
        c.ventes / jours as f64,
        f64::from(c.gestes) / jours as f64,
        c.livrees,
        c.speciales as f64 / jours as f64,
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
                " · {}",
                paliers
                    .iter()
                    .map(|(n, j)| match essai.but {
                        But::Processeurs if *n >= 10 => format!("toutes en Gen {} au jour {j}", n / 10),
                        But::Processeurs => format!("Gen {n} au jour {j}"),
                        _ => format!("niv. {n} au jour {j}"),
                    })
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
