//! Banc de mesure (Raider, Support) : ce que coûte l'assaut d'une couvée, flotte par flotte. Rien n'est vérifié ici.
//! `cargo test -p moteur --test banc_raider -- --ignored --nocapture`.
use std::cmp::Reverse;
use std::collections::BinaryHeap;

use moteur::trajets;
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
                        maraude: false,
                        mission: None,
                        base: None,
                        vers_moi: false,
                        retour: false,
                        depart: instant - 5_000,
                        arrivee: instant + 5_000,
                        chemin: vec![[1000.0, 1000.0, 0.0], [1100.0, 1000.0, 100.0]],
                    }];
                    moteur::rencontres::jouer(
                        d,
                        &mut etat,
                        (instant, 0, 0, moteur::maraudes::Pas::Attrape),
                    );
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

const CASE_U: f64 = 10.0;

fn milieu(x: usize, y: usize) -> moteur::donnees::Point {
    [(x as f64 + 0.5) * CASE_U, (y as f64 + 0.5) * CASE_U]
}

/// Le chemin le moins coûteux de case en case : sa longueur, et `poids` fois ce qui en est vu. Rend ses points de passage.
fn chercher(
    depuis: moteur::donnees::Point,
    vers: moteur::donnees::Point,
    vues: &[u8],
    poids: f64,
) -> Vec<moteur::donnees::Point> {
    let (l, h) = trajets::taille();
    let (cx, cy) = ((l / CASE_U) as i64, (h / CASE_U) as i64);
    let case = |p: moteur::donnees::Point| {
        let p = trajets::ramener(p);
        (((p[1] / CASE_U) as i64).min(cy - 1) * cx + ((p[0] / CASE_U) as i64).min(cx - 1)) as usize
    };
    let (depart, arrivee) = (case(depuis), case(vers));
    let prix = |i: usize| 1.0 + poids * f64::from(vues[i]) / 15.0;
    let mut cout = vec![u64::MAX; vues.len()];
    let mut vient = vec![usize::MAX; vues.len()];
    let mut file = BinaryHeap::new();
    cout[depart] = 0;
    file.push(Reverse((0u64, depart)));
    while let Some(Reverse((c, i))) = file.pop() {
        if i == arrivee {
            break;
        }
        if c > cout[i] {
            continue;
        }
        let (x, y) = (i as i64 % cx, i as i64 / cx);
        for (dx, dy) in [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ] {
            let j = ((y + dy).rem_euclid(cy) * cx + (x + dx).rem_euclid(cx)) as usize;
            let pas = if dx != 0 && dy != 0 { 1414.0 } else { 1000.0 };
            let neuf = c + (pas * (prix(i) + prix(j)) / 2.0) as u64;
            if neuf < cout[j] {
                cout[j] = neuf;
                vient[j] = i;
                file.push(Reverse((neuf, j)));
            }
        }
    }
    let mut points = Vec::new();
    let mut i = vient[arrivee];
    while i != usize::MAX && i != depart {
        points.push(milieu((i as i64 % cx) as usize, (i as i64 / cx) as usize));
        i = vient[i];
    }
    points.reverse();
    lisser(depuis, vers, points, &|p| prix(case(p)))
}

/// Garde le moins de points possible sans que la route coûte plus cher.
fn lisser(
    depuis: moteur::donnees::Point,
    vers: moteur::donnees::Point,
    points: Vec<moteur::donnees::Point>,
    prix: &dyn Fn(moteur::donnees::Point) -> f64,
) -> Vec<moteur::donnees::Point> {
    const FENETRE: usize = 160;
    let mut tous = vec![depuis];
    tous.extend(points);
    tous.push(vers);
    let segment = |a: moteur::donnees::Point, b: moteur::donnees::Point| -> f64 {
        let [dx, dy] = trajets::ecart(a, b);
        let longueur = dx.hypot(dy);
        let n = (longueur / (CASE_U / 2.0)).ceil().max(1.0);
        (0..=n as usize)
            .map(|k| {
                let t = k as f64 / n;
                prix([a[0] + dx * t, a[1] + dy * t])
            })
            .sum::<f64>()
            / (n + 1.0)
            * longueur
    };
    let mut cumul = vec![0.0];
    for deux in tous.windows(2) {
        cumul.push(cumul[cumul.len() - 1] + segment(deux[0], deux[1]));
    }
    let mut gardes = Vec::new();
    let mut i = 0;
    while i + 1 < tous.len() {
        let bout = (i + FENETRE).min(tous.len() - 1);
        let j = (i + 2..=bout)
            .rev()
            .step_by(3)
            .find(|&j| segment(tous[i], tous[j]) <= (cumul[j] - cumul[i]) * 1.01 + 1e-6)
            .unwrap_or(i + 1);
        if j + 1 < tous.len() {
            let p = trajets::ramener(tous[j]);
            gardes.push([(p[0] * 10.0).round() / 10.0, (p[1] * 10.0).round() / 10.0]);
        }
        i = j;
    }
    gardes
}

/// La route que tracerait un bon joueur qui voit toute la carte : huit étapes au plus, et pas plus de deux fois et demie la ligne
/// droite.
fn bon_joueur(
    regards: &moteur::routes::Regards,
    vues: &[u8],
    depuis: moteur::donnees::Point,
    vers: moteur::donnees::Point,
) -> Vec<moteur::donnees::Point> {
    let chance =
        |e: &[moteur::donnees::Point]| regards.risque(depuis, e, vers, &|_| true).chance_pct;
    let longueur = |e: &[moteur::donnees::Point]| {
        let raid = moteur::raids::RaidEnRoute {
            point: vers,
            detour: e.to_vec(),
            ..moteur::raids::RaidEnRoute::vide()
        };
        trajets::longueur(&raid.chemin(depuis))
    };
    let max = longueur(&[]) * 2.5;
    let mut mieux: Vec<moteur::donnees::Point> = Vec::new();
    for poids in [12.0, 5.0, 2.0, 1.0] {
        let mut e = chercher(depuis, vers, vues, poids);
        while e.len() > 8 {
            let k = (0..e.len())
                .min_by(|&a, &b| {
                    let sans = |k: usize| {
                        let mut x = e.clone();
                        x.remove(k);
                        chance(&x)
                    };
                    sans(a).total_cmp(&sans(b))
                })
                .unwrap();
            e.remove(k);
        }
        if longueur(&e) <= max && chance(&e) < chance(&mieux) - 1e-9 {
            mieux = e;
        }
    }
    mieux
}

/// D1839 : ce que des radars plus puissants changent : la part des raids bien tracés qu'une plateforme voit, et celle
/// qu'un intercepteur, parti d'une colonie de la planète, rattrape avant la cible.
#[test]
#[ignore = "banc de mesure"]
fn la_portee_des_radars_du_support() {
    use moteur::donnees::{donnees_de, Point};
    use moteur::raids::RaidEnRoute;
    use moteur::routes::Regards;
    use moteur::trajets;
    for planete in ["teide", "aliare", "celean"] {
        let ici = donnees_de(planete);
        let regards = Regards::nouveau(ici, &ici.flottes.combat.sabotage, &[], true, 1_797_206_400);
        let vues = moteur::veille::cases(&regards, &|_| true);
        let colonies: Vec<Point> = ici
            .carte
            .emplacements
            .iter()
            .step_by(7)
            .map(|e| e.point)
            .collect();
        let villes: Vec<Point> = ici.carte.villes.values().copied().collect();
        // Chaque route : ses points tous les 10 u, et où elle en est (0 à 1).
        let mut routes: Vec<Vec<Point>> = Vec::new();
        let (mut vus_sup, mut droits, mut longueurs) = (0.0, 0.0, 0.0);
        for (k, but) in colonies.iter().enumerate() {
            let ville = villes[k % villes.len()];
            let etapes = bon_joueur(&regards, &vues, ville, *but);
            vus_sup += regards.risque(ville, &etapes, *but, &|_| true).chance_pct;
            droits += regards.risque(ville, &[], *but, &|_| true).chance_pct;
            let raid = RaidEnRoute {
                point: *but,
                detour: etapes,
                ..RaidEnRoute::vide()
            };
            let chemin = raid.chemin(ville);
            let l = trajets::longueur(&chemin);
            longueurs += l;
            let n = (l / 10.0).ceil().max(1.0) as usize;
            routes.push(
                (0..=n)
                    .map(|i| trajets::ramener(trajets::point_a(&chemin, l * i as f64 / n as f64)))
                    .collect(),
            );
        }
        println!(
            "== {planete} : {} raids, {:.0} u de moyenne, repérés par un Superviseur : {:.0} % tout droit, {:.0} % bien tracés",
            routes.len(),
            longueurs / routes.len() as f64,
            droits / routes.len() as f64,
            vus_sup / routes.len() as f64
        );
        // Les places possibles d'une plateforme : là où les Superviseurs ne voient rien.
        let aveugles: Vec<Point> = (0..60)
            .flat_map(|x| (0..38).map(move |y| [x as f64 * 80.0 + 40.0, y as f64 * 79.0 + 20.0]))
            .filter(|p| {
                !moteur::superviseurs::detecte(
                    ici,
                    &ici.flottes.combat.sabotage,
                    *p,
                    true,
                    1_797_206_400,
                    &[],
                    &[],
                )
            })
            .collect();
        for (nom, base) in [("Gen I", 150.0), ("Gen II", 300.0)] {
            for x in [1.0, 1.25, 1.5, 1.75, 2.0] {
                let rayon = base * x;
                // Pour chaque place, où chaque route entre dans son rayon.
                let entre: Vec<Vec<Option<usize>>> = aveugles
                    .iter()
                    .map(|p| {
                        routes
                            .iter()
                            .map(|r| r.iter().position(|q| trajets::distance(*p, *q) <= rayon))
                            .collect()
                    })
                    .collect();
                // La part des raids vus par ces postes, et celle qu'un intercepteur aussi rapide que le pillard, parti d'une
                // colonie à moins de 90 km de la cible, rattrape.
                let mesure = |postes: &[usize]| -> (f64, f64) {
                    let (mut vus, mut pris) = (0, 0);
                    for (n, r) in routes.iter().enumerate() {
                        let Some(k) = postes.iter().filter_map(|&p| entre[p][n]).min() else {
                            continue;
                        };
                        vus += 1;
                        let but = r[r.len() - 1];
                        let ok = colonies.iter().any(|c| {
                            let loin = trajets::distance(*c, but);
                            loin > 1.0
                                && loin < 900.0
                                && (k + 1..r.len())
                                    .any(|j| trajets::distance(*c, r[j]) <= (j - k) as f64 * 10.0)
                        });
                        pris += i32::from(ok);
                    }
                    let n = routes.len() as f64;
                    (100.0 * f64::from(vus) / n, 100.0 * f64::from(pris) / n)
                };
                let mut hasard = (0.0, 0.0);
                let essais = 40;
                for e in 0..essais {
                    let postes: Vec<usize> = (0..3)
                        .map(|k| (e * 7_919 + k * 104_729 + 13) % aveugles.len())
                        .collect();
                    let m = mesure(&postes);
                    hasard = (hasard.0 + m.0, hasard.1 + m.1);
                }
                let mut postes: Vec<usize> = Vec::new();
                let mut suite = Vec::new();
                for _ in 0..9 {
                    let mieux = (0..aveugles.len())
                        .max_by_key(|&p| {
                            (0..routes.len())
                                .filter(|&n| {
                                    entre[p][n].is_some()
                                        || postes.iter().any(|&z| entre[z][n].is_some())
                                })
                                .count()
                        })
                        .unwrap();
                    postes.push(mieux);
                    if [1, 3, 9].contains(&postes.len()) {
                        let m = mesure(&postes);
                        suite.push(format!("{} → {:.0} % ({:.0} %)", postes.len(), m.0, m.1));
                    }
                }
                println!(
                    "  {nom} ×{x:.2} ({rayon:.0} u) : 3 au hasard {:.0} % ({:.0} % rattrapables) ; au mieux {}",
                    hasard.0 / f64::from(essais as u32),
                    hasard.1 / f64::from(essais as u32),
                    suite.join(" ; ")
                );
            }
        }
        // Ce que montre un détecteur depuis une escale : la part des colonies à sa portée, et celle de leur route.
        for portee in [500.0, 700.0, 900.0, 1_200.0, 1_400.0, 1_800.0] {
            let (mut buts, mut part) = (0, 0.0);
            for r in &routes {
                buts += usize::from(trajets::distance(r[0], *r.last().unwrap()) <= portee);
                part += r
                    .iter()
                    .filter(|q| trajets::distance(r[0], **q) <= portee)
                    .count() as f64
                    / r.len() as f64;
            }
            println!(
                "  détecteur {portee:.0} u : {:.0} % des cibles, {:.0} % des routes",
                100.0 * f64::from(buts as u32) / routes.len() as f64,
                100.0 * part / routes.len() as f64
            );
        }
    }
}

/// D1842 : ce que gagne un Raider qui trace bien sa route, au sol et en vol, selon la distance où un Superviseur a sa chance
/// entière.
#[test]
#[ignore = "banc de mesure"]
fn ce_que_vaut_un_bon_trace() {
    use moteur::donnees::donnees_de;
    for pleine in [0.0, 300.0, 600.0, 900.0, 1_200.0] {
        for vole in [false, true] {
            let (mut n, mut droits, mut traces, mut rallonge) = (0.0, 0.0, 0.0, 0.0);
            for planete in ["teide", "aliare", "celean"] {
                let ici = donnees_de(planete);
                let mut radar = ici.flottes.combat.sabotage.clone();
                radar.pleine_vue_u = pleine;
                let r = moteur::routes::Regards::nouveau(ici, &radar, &[], vole, 1_797_206_400);
                let vues = moteur::veille::cases(&r, &|_| true);
                let villes: Vec<_> = ici.carte.villes.values().copied().collect();
                for (k, e) in ici.carte.emplacements.iter().step_by(9).enumerate() {
                    // La Métropole la plus proche : là où un Raider pose sa flotte.
                    let ville = *villes
                        .iter()
                        .min_by(|a, b| {
                            trajets::distance(**a, e.point)
                                .total_cmp(&trajets::distance(**b, e.point))
                        })
                        .unwrap();
                    let _ = k;
                    let etapes = bon_joueur(&r, &vues, ville, e.point);
                    let long = |etapes: Vec<moteur::donnees::Point>| {
                        let raid = moteur::raids::RaidEnRoute {
                            point: e.point,
                            detour: etapes,
                            ..moteur::raids::RaidEnRoute::vide()
                        };
                        trajets::longueur(&raid.chemin(ville))
                    };
                    n += 1.0;
                    droits += r.risque(ville, &[], e.point, &|_| true).chance_pct;
                    traces += r.risque(ville, &etapes, e.point, &|_| true).chance_pct;
                    rallonge += long(etapes) / long(Vec::new());
                }
            }
            println!(
                "pleine vue {pleine:>5} u, {} : {:.0} % tout droit, {:.0} % bien tracé, route × {:.2}",
                if vole { "en vol" } else { "au sol" },
                droits / n,
                traces / n,
                rallonge / n
            );
        }
    }
}
