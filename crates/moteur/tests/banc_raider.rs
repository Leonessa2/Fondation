//! Banc de mesure (Raider, Support) : ce que coûte l'assaut d'une couvée, flotte par flotte. Rien n'est vérifié ici.
//! `cargo test -p moteur --test banc_raider -- --ignored --nocapture`.
use std::collections::BTreeMap;

use moteur::donnees::{donnees, Donnees};
use moteur::etat::EtatBase;
use moteur::flottes::{Flotte, Vaisseau};

fn prix(d: &Donnees, o: &str) -> f64 {
    d.metropole
        .articles
        .iter()
        .find(|a| a.objet == o)
        .and_then(|a| a.achat)
        .unwrap_or(0.0)
}

/// Le véhicule monté, armé de la meilleure famille qu'il porte, et son prix.
fn monter(d: &Donnees, modele: &str, famille: &str, gen: u32) -> (Vaisseau, f64) {
    let mut v = Vaisseau::d_usine(d, modele);
    let mut cout = prix(d, modele);
    if modele == "predaciens" {
        return (v, cout);
    }
    v.equipements.push("veh_combat".into());
    v.equipements.push("veh_structure".into());
    cout += prix(d, "veh_combat") + prix(d, "veh_structure");
    for f in [famille] {
        let t = format!("tourelle_{f}_{gen}");
        if v.porte(d, &t) {
            v.contenus
                .insert("veh_combat".into(), BTreeMap::from([(t.clone(), 1.0)]));
            cout += prix(d, &t);
            break;
        }
    }
    (v, cout)
}

fn flotte(modele: &Flotte, v: &Vaisseau, n: usize) -> Flotte {
    let mut f = modele.clone();
    f.vaisseaux = vec![v.clone(); n];
    f.soute = BTreeMap::new();
    for m in ["normale", "percante", "siege", "magique", "chaos"] {
        f.soute.insert(format!("munitions_{m}"), 5_000.0);
    }
    f
}

#[test]
#[ignore = "banc de mesure"]
fn assaut_d_une_couvee() {
    let d = donnees();
    let (base, t) = moteur::actions::prise_en_main_jouee("teide", 1_797_206_400).unwrap();
    let base: EtatBase = base;
    let modele = &base.flottes[0];
    let rep = d.flottes.combat.reparation_tx_par_point;
    println!("réparation {rep} TX/point");
    for (m, fam, gen) in [
        ("predaciens", "", 0),
        ("maraudeur", "siege", 1),
        ("chasseur", "siege", 1),
        ("chasseur", "chaos", 1),
        ("bombardier", "siege", 1),
        ("bombardier", "siege", 2),
        ("destroyer", "siege", 1),
        ("cuirasse", "siege", 1),
    ] {
        let (v, cout) = monter(d, m, fam, gen);
        println!(
            "== {m} {fam} gen {gen} : {cout:.0} TX, armé {}, {:?}",
            v.arme(d),
            v.contenus.get("veh_combat")
        );
        for niveau in [5usize, 10, 15, 20, 25] {
            let gardes = moteur::couvees::hordes_max(d, niveau);
            let mut dit = false;
            for n in [1usize, 2, 3, 4, 6, 8, 12, 16, 24] {
                let f = flotte(modele, &v, n);
                let (mut g, mut deg, mut perdus, mut salves, mut reste) = (0, 0.0, 0.0, 0, 0.0);
                let essais = 12;
                for k in 0..essais {
                    let c = moteur::combat::jouer(
                        d,
                        &f,
                        0,
                        k as usize,
                        niveau,
                        1.0,
                        gardes,
                        t + k * 7_919,
                    );
                    g += usize::from(c.ruche_detruite);
                    salves += c.salves.len();
                    let fin = c.sante.last().unwrap();
                    for (u, h) in c.unites.iter().zip(fin) {
                        if u.genre == "ruche" {
                            reste += h * 100.0;
                        }
                        if u.vaisseau.is_some() {
                            deg += (1.0 - h) * 100.0;
                            perdus += f64::from(u8::from(*h <= 0.0));
                        }
                    }
                }
                let e = essais as f64;
                let pct = 100.0 * g as f64 / e;
                if pct >= 70.0 || n == 24 || n == 4 || n == 12 {
                    println!(
                        "  couvée {niveau:>2} ({gardes} hordes chez elle) : {n:>2} véhicules ({:.0} TX) → {pct:.0} % de victoires, {:.0} points à réparer = {:.0} TX, {:.1} hors service, {} salves, couvée à {:.0} %",
                        cout * n as f64, deg / e, deg / e * rep, perdus / e, salves / essais as usize, reste / e
                    );
                    dit = pct >= 70.0;
                }
                if dit {
                    break;
                }
            }
        }
    }
}

/// Les couvées telles qu'elles sont vraiment sur la carte au cinquième jour : jeunes, peu gardées.
#[test]
#[ignore = "banc de mesure"]
fn assaut_d_une_jeune_couvee() {
    let d = donnees();
    let (base, t) = moteur::actions::prise_en_main_jouee("teide", 1_797_206_400).unwrap();
    let modele = &base.flottes[0];
    for (niveau, garde, tours) in [(5usize, 3.0, 1usize), (10, 8.0, 3), (20, 5.0, 5)] {
        for (m, fam, gen) in [
            ("buggy", "percante", 1),
            ("chasseur", "normale", 1),
            ("bombardier", "siege", 1),
            ("cuirasse", "siege", 1),
        ] {
            let (v, cout) = monter(d, m, fam, gen);
            for n in [1usize, 2, 4, 8] {
                let f = flotte(modele, &v, n);
                let (mut deg, mut reste, mut perdus) = (0.0, 0.0, 0.0);
                let essais = 12;
                for k in 0..essais {
                    let c = moteur::combat::jouer_defendue(
                        d,
                        &f,
                        (0, k as usize, niveau),
                        1.0,
                        (1, Some(garde), Some(tours)),
                        t + k * 7_919,
                    );
                    let fin = c.sante.last().unwrap();
                    for (u, h) in c.unites.iter().zip(fin) {
                        if u.genre == "ruche" {
                            reste += h * 100.0;
                        }
                        if u.vaisseau.is_some() {
                            deg += (1.0 - h) * 100.0;
                            perdus += f64::from(u8::from(*h <= 0.0));
                        }
                    }
                }
                let e = essais as f64;
                println!("couvée {niveau} (garde {garde}, {tours} tourelle) · {n} {m} {fam} ({:.0} TX) : couvée à {:.0} %, réparation {:.0} TX, {:.1} hors service", cout * n as f64, reste / e, deg / e * 3.0, perdus / e);
            }
        }
    }
}

/// Un raid sur une colonie : ce qu'il faut pour la mettre sous 25 %, et ce qu'on emporte.
#[test]
#[ignore = "banc de mesure"]
fn raid_sur_une_colonie() {
    let (base, t) = moteur::actions::prise_en_main_jouee("teide", 1_797_206_400).unwrap();
    let ici = base.donnees();
    for (niveau, tours) in [(5u32, 3usize), (10, 6), (15, 10)] {
        let mut cible = base.clone();
        for b in cible.batiments.values_mut() {
            b.niveau = niveau;
        }
        cible.tourelles = vec!["tourelle_normale_1".to_string(); tours];
        cible.ajouter("perimetre:munitions_normale", 3_000.0);
        cible.ajouter("minerai_brut", 4_000.0);
        cible.flottes.clear();
        for (m, fam) in [
            ("chasseur", "normale"),
            ("bombardier", "siege"),
            ("cuirasse", "siege"),
        ] {
            let (v, cout) = monter(ici, m, fam, 1);
            for n in [2usize, 4, 8, 16] {
                let mut f = flotte(&base.flottes[0], &v, n);
                f.soute.retain(|_, q| {
                    *q = 60.0;
                    true
                });
                let (mut apres, mut pille, mut deg) = (0.0, 0.0, 0.0);
                for k in 0..8 {
                    let c = moteur::raids::jouer(
                        ici,
                        &f,
                        0,
                        &cible,
                        moteur::raids::minerai_stocke_kg(ici, &cible) * 0.25,
                        t + k * 7_919,
                        &[],
                        15.0,
                    );
                    let x = c.raid.as_ref().unwrap();
                    apres += x.base_apres_pct;
                    pille += moteur::raids::kg_pille(ici, &x.pille).max(0.0);
                    let fin = c.sante.last().unwrap();
                    deg += c
                        .unites
                        .iter()
                        .zip(fin)
                        .filter(|(u, _)| u.vaisseau.is_some())
                        .map(|(_, h)| (1.0 - h) * 100.0)
                        .sum::<f64>();
                }
                println!("base niv. {niveau} ({} au total), {tours} tourelles · {n} {m} ({:.0} TX) : base à {:.0} %, pillé {:.0} kg, réparation {:.0} TX", cible.niveau_base(), cout * n as f64, apres / 8.0, pille / 8.0, deg / 8.0 * 3.0);
            }
        }
    }
}

/// Couper la route d'une horde en marche : ce qu'une flotte tue avant de tomber ou de vaincre, ce que cela lui coûte.
#[test]
#[ignore = "banc de mesure"]
fn chasse_d_une_horde() {
    use moteur::hordes::Horde;
    let d = donnees();
    let (base, t) = moteur::actions::prise_en_main_jouee("teide", 1_797_206_400).unwrap();
    let echelle = d.front.hordes.echelle_bastion;
    println!("échelle contre un bastion : × {echelle}");
    for (niveau, fois) in [
        (5usize, 1.0f64),
        (10, 1.0),
        (20, 1.0),
        (5, echelle),
        (20, echelle),
    ] {
        let unites: Vec<(String, usize)> = moteur::hordes::unites(d, niveau, false)
            .into_iter()
            .map(|(g, n)| (g, (n as f64 * fois).round() as usize))
            .collect();
        let total: usize = unites.iter().map(|u| u.1).sum();
        println!("horde de niveau {niveau} × {fois} : {total} unités {unites:?}");
        for (m, fam) in [
            ("chasseur", "normale"),
            ("maraudeur", "percante"),
            ("bombardier", "siege"),
            ("cuirasse", "siege"),
        ] {
            let (v, cout) = monter(d, m, fam, 1);
            for n in [1usize, 2, 4, 8] {
                let (mut tuees, mut bio, mut points, mut tombees) = (0usize, 0.0, 0.0, 0);
                for k in 0..4i64 {
                    let instant = t + 5_000 + k * 7_919;
                    let mut etat = base.clone();
                    let mut f = flotte(&base.flottes[0], &v, n);
                    f.soute.retain(|_, q| {
                        *q = 100.0 * n as f64;
                        true
                    });
                    f.position = [1050.0, 1000.0];
                    f.horde = Some(7);
                    etat.flottes = vec![f];
                    etat.hordes = vec![Horde {
                        id: 7,
                        ruche: 0,
                        aerienne: false,
                        unites: unites.clone(),
                        bastion: Some(0),
                        superviseur: None,
                        infra: None,
                        essaimage: None,
                        base: None,
                        vers_moi: false,
                        retour: false,
                        depart: instant - 5_000,
                        arrivee: instant + 5_000,
                        chemin: vec![[1000.0, 1000.0, 0.0], [1100.0, 1000.0, 100.0]],
                    }];
                    moteur::rencontres::jouer(d, &mut etat, (instant, 0, 0));
                    let r = etat.rencontres.last().unwrap();
                    tuees += total - r.restent.iter().map(|u| u.1).sum::<usize>();
                    let c = etat.combats.iter().find(|c| c.horde.is_some()).unwrap();
                    bio += moteur::restes::biomasse_kg(d, c, moteur::combat::Camp::Defenseur);
                    tombees += usize::from(c.flotte_detruite);
                    points += c
                        .unites
                        .iter()
                        .zip(c.sante.last().unwrap())
                        .filter(|(u, _)| u.vaisseau.is_some())
                        .map(|(_, h)| (1.0 - h) * 100.0)
                        .sum::<f64>();
                }
                println!(
                    "  {n} {m} ({:.0} TX) : {:.0} tuées, {:.0} kg de biomasse, réparation {:.0} TX, flotte perdue {tombees}/4",
                    cout * n as f64, tuees as f64 / 4.0, bio / 4.0, points / 4.0 * d.flottes.combat.reparation_tx_par_point
                );
            }
        }
    }
}

/// D1813 : ce que vaut le soutien d'un bastion attaqué, par taille de flotte : points d'état épargnés, bêtes de plus
/// tombées, prime de la Capitale, réparation des véhicules. Un bastion sans munitions (il en manque) et un bastion plein.
#[test]
#[ignore = "banc de mesure"]
fn soutien_d_un_bastion() {
    let d = donnees();
    let r = &d.front;
    let (base, t) = moteur::actions::prise_en_main_jouee("teide", 1_797_206_400).unwrap();
    let modele = &base.flottes[0];
    let rep = d.flottes.combat.reparation_tx_par_point;
    let cible = moteur::front::cible_infra(d, &moteur::batiments_etat::Niveaux::new(), 0).unwrap();
    for (nom, munitions) in [("sec", 0.0), ("plein", r.munitions_kg)] {
        for niveau in [1usize, 3, 5, 8] {
            let horde =
                moteur::hordes::contre_bastion(d, &moteur::hordes::unites(d, niveau, false));
            for (m, fam, gen) in [("bombardier", "siege", 1), ("cuirasse", "normale", 1)] {
                let (v, cout) = monter(d, m, fam, gen);
                let mut ligne = String::new();
                for n in [2usize, 4, 8, 16] {
                    let (mut points, mut betes, mut tx, mut soin) = (0.0, 0.0, 0.0, 0.0);
                    let essais = 4;
                    for k in 0..essais {
                        let mut b = moteur::front::EtatBastion::neuf(r, 0);
                        b.munitions_kg = munitions;
                        let quand = t + k * 7_919;
                        let sans = moteur::hordes::combat_bastion(
                            d,
                            r,
                            &mut b.clone(),
                            &horde,
                            &cible,
                            quand,
                        );
                        let mut aidee = cible.clone();
                        aidee.soutiens = vec![flotte(modele, &v, n)];
                        let avec =
                            moteur::hordes::combat_bastion(d, r, &mut b, &horde, &aidee, quand);
                        points += sans.0 - avec.0;
                        betes += sans.2 as f64 - avec.2 as f64;
                        tx += moteur::metiers::prime_soutien(
                            d,
                            0.0,
                            moteur::metiers::apport_soutien((avec.0, avec.2), (sans.0, sans.2)),
                        );
                        soin += avec.1[0]
                            .iter()
                            .map(|&(_, h)| (1.0 - h) * 100.0)
                            .sum::<f64>()
                            * rep;
                    }
                    let e = essais as f64;
                    ligne += &format!(
                        " | {n} : {:.1} pt, {:.0} bêtes, {:.0} TX, soin {:.0}",
                        points / e,
                        betes / e,
                        tx / e,
                        soin / e
                    );
                }
                println!(
                    "{nom} horde niv {niveau} ({} bêtes) {m} ({cout:.0} TX){ligne}",
                    moteur::hordes::total(&horde)
                );
            }
        }
    }
}
