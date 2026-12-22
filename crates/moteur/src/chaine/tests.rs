use super::*;
use crate::actions::{jouer, Action};
use crate::ateliers::tests::{attendre, chaine as base, poser_bras};
use crate::donnees::donnees;
use crate::faconneuse;
use crate::types::Ligue;

/// Une base de Worker qui a monté la plaque, la barre et la vis, avec des minerais.
fn atelier(minerai: f64) -> EtatBase {
    let d = donnees();
    let mut etat = base(&[
        ("ferrite", minerai),
        ("teidite", minerai),
        ("cuprite", minerai),
        ("calcaire", minerai),
        ("scories", minerai),
    ]);
    for m in ["tourneuse2", "empileuse2", "coupeuse"] {
        etat.ajouter(&format!("machine_{m}"), 4.0);
    }
    for (b, niveau) in [
        (IdBatiment::Commandement, 25),
        (IdBatiment::Entrepot, 20),
        (IdBatiment::Assembleuse, 6),
        (IdBatiment::Constructeur, 6),
    ] {
        etat.batiments.get_mut(&b).unwrap().niveau = niveau;
    }
    // Les lignes et les ateliers demandent du CPU.
    etat.commandement.personnel = vec![1; 6];
    let vis = faconneuse::exemple("vis_g1").unwrap();
    faconneuse::sauvegarder_plan(d, &mut etat, &vis).unwrap();
    etat
}

fn commander(etat: &mut EtatBase, id: &str, n: u32) -> Result<(), Refus> {
    let t = etat.calcule_le;
    jouer(
        etat,
        &Action::LancerChaine {
            batiment: IdBatiment::Constructeur,
            recette: id.into(),
            quantite: n,
        },
        t,
    )
}

/// Un kit de soute, du minerai à l'Entrepôt au kit fini, d'un seul geste.
#[test]
fn un_geste_fait_tout_le_kit() {
    let d = donnees();
    let mut etat = atelier(4000.0);
    let c = prevoir(d, &etat, IdBatiment::Constructeur, "kit_soute_n1", 4).unwrap();
    let ordre: Vec<IdBatiment> = c.etapes.iter().map(|e| e.batiment).collect();
    assert_eq!(ordre.first(), Some(&IdBatiment::Fonderie));
    assert_eq!(ordre.last(), Some(&IdBatiment::Constructeur));
    assert!(c.matieres.is_empty() && c.a_monter.is_empty(), "{c:?}");
    assert!(
        c.sans_bras.contains(&IdBatiment::Faconneuse)
            && !c.sans_bras.contains(&IdBatiment::Constructeur),
        "{c:?}"
    );
    for b in [
        IdBatiment::Faconneuse,
        IdBatiment::Assembleuse,
        IdBatiment::Constructeur,
    ] {
        poser_bras(&mut etat, b);
    }
    commander(&mut etat, "kit_soute_n1", 4).unwrap();
    // Une deuxième commande compte ce que la première a promis.
    commander(&mut etat, "kit_soute_n1", 3).unwrap();
    attendre(&mut etat, 6);
    assert!(
        (etat.stock("kit_soute_n1") - 7.0).abs() < 1e-6,
        "{:?}",
        etat.entrepot
    );
}

/// Ce qui manque se dit : une pièce sans plan arrête la chaîne, un minerai absent la fait attendre.
#[test]
fn la_chaine_dit_ce_qui_manque() {
    let d = donnees();
    let mut etat = atelier(0.0);
    let c = prevoir(d, &etat, IdBatiment::Constructeur, "kit_soute_n1", 1).unwrap();
    assert!(c.matieres.iter().any(|m| m.objet == "calcaire"), "{c:?}");
    commander(&mut etat, "kit_soute_n1", 1).unwrap();
    assert_eq!(etat.constructeur.suite.len(), 1, "elle attend ses matières");
    etat.plans_faconneuse.remove("vis");
    let c = prevoir(d, &etat, IdBatiment::Constructeur, "kit_soute_n1", 1).unwrap();
    assert_eq!(c.a_monter, vec!["vis".to_string()]);
    assert_eq!(
        commander(&mut etat, "kit_soute_n1", 1),
        Err(Refus::PlanManquant)
    );
}

/// Relevé (cargo test -- --ignored --nocapture) : les places de file que demande chaque produit, tout monté.
#[test]
#[ignore]
fn releve_des_files() {
    let d = donnees();
    let mut etat = atelier(1e7);
    etat.ligue = Some(Ligue::Worker);
    for m in &d.faconneuse_lignes.machine {
        etat.ajouter(&format!("machine_{}", m.id), 20.0);
    }
    for m in &d.faconneuse_lignes.moule {
        etat.ajouter(&format!("moule_{}", m.id), 1.0);
    }
    for id in [
        "plaques_presse",
        "plaques_marier",
        "plaques_tranche",
        "barres_g1",
        "barres_g2",
        "fils",
        "vis_g1",
        "vis_g2",
        "disques",
        "demi_g1",
        "demi_g2",
        "helices",
        "cables_bleus",
        "cables_rouges",
        "poutres",
        "engrenages",
        "rouleaux_bleus",
        "rouleaux_rouges",
        "ecrous",
        "croisillons",
        "plaques_rouges",
        "disques_jaunes",
    ] {
        let e = faconneuse::exemple(id).unwrap();
        let _ = faconneuse::sauvegarder_plan(d, &mut etat, &e);
    }
    let montees: Vec<&String> = etat.plans_faconneuse.keys().collect();
    println!("montées : {montees:?}");
    for b in ATELIERS {
        if let Some(x) = etat.batiments.get_mut(&b) {
            x.niveau = 25;
        }
    }
    for b in [IdBatiment::Assembleuse, IdBatiment::Constructeur] {
        for r in ateliers::recettes(d, b) {
            match prevoir(d, &etat, b, &r.id, 1) {
                Ok(c) => {
                    let n = |b: IdBatiment| c.etapes.iter().filter(|e| e.batiment == b).count();
                    println!(
                        "{:26} fonderie {} façonneuse {} assembleuse {} constructeur {} · manque {:?} · à monter {:?}",
                        r.id,
                        n(IdBatiment::Fonderie),
                        n(IdBatiment::Faconneuse),
                        n(IdBatiment::Assembleuse),
                        n(IdBatiment::Constructeur),
                        c.matieres.iter().map(|m| m.objet.as_str()).collect::<Vec<_>>(),
                        c.a_monter
                    );
                }
                Err(e) => println!("{:26} {e:?}", r.id),
            }
        }
    }
}

/// Les débris servent quand ils suffisent ; sinon la chaîne part du minerai, sans réclamer des débris.
#[test]
fn les_debris_ne_se_reclament_pas() {
    let d = donnees();
    let lingots = |debris: f64, plaques: u32| {
        let etat = base(&[("ferrite", 10_000.0), ("debris_fer", debris)]);
        let c = prevoir(d, &etat, IdBatiment::Faconneuse, "plaque:fer", plaques).unwrap();
        assert!(c.matieres.is_empty(), "{c:?}");
        c.etapes[0].recette.clone()
    };
    assert_eq!(lingots(20.0, 10), "lingot_fer");
    // Sans minerai du tout, c'est le minerai qui manque.
    let etat = base(&[("debris_fer", 20.0)]);
    let c = prevoir(d, &etat, IdBatiment::Faconneuse, "plaque:fer", 10).unwrap();
    assert_eq!(c.matieres[0].objet, "ferrite");
    // Assez de débris, pas de minerai : la refonte.
    let etat = base(&[("debris_fer", 2_000.0)]);
    let c = prevoir(d, &etat, IdBatiment::Faconneuse, "plaque:fer", 10).unwrap();
    assert_eq!(c.etapes[0].recette, "refonte_debris_fer");
}

/// D1617 : ce que les ateliers attendent, et ce que les compagnies ont commandé, ne se vend pas par mégarde.
#[test]
fn la_vente_laisse_ce_qui_est_attendu() {
    let d = donnees();
    let mut etat = base(&[("ferrite", 1_000.0)]);
    assert!(reserve(d, &etat).is_empty());
    lancer(d, &mut etat, IdBatiment::Faconneuse, "plaque:fer", 5, 0).unwrap();
    let garde = reserve(d, &etat);
    assert!(garde["lingot_fer"] >= 10.0, "{garde:?}");
    let kg = d.production.fonderie.minerai_par_lingot;
    assert!(
        garde["ferrite"] <= 10.0 * kg && garde["ferrite"] > 0.0,
        "{garde:?}"
    );
    // Une réserve ne compte qu'avec le Bras chargeur qui la refait.
    let mut etat = atelier(1_000.0);
    poser_bras(&mut etat, IdBatiment::Faconneuse);
    ateliers::garder(d, &mut etat, IdBatiment::Faconneuse, "vis:fer", 60, 0).unwrap();
    assert!(reserve(d, &etat)["vis"] >= 60.0);
}

/// D1618 : des pièces promises à une commande partent ailleurs : l'atelier dit ce qui lui manque, et tout se refait d'un geste.
#[test]
fn ce_qui_est_parti_se_refait() {
    let d = donnees();
    let mut etat = atelier(4000.0);
    etat.ajouter("plaque", 100.0);
    commander(&mut etat, "kit_soute_n1", 2).unwrap();
    assert!(a_refaire(d, &etat).etapes.is_empty());
    assert_eq!(completer(d, &mut etat, 0), Err(Refus::DemandeInvalide));
    etat.ajouter("plaque", -100.0);
    let manque = attendu_par(d, &etat, IdBatiment::Constructeur);
    assert_eq!(manque.len(), 1, "{manque:?}");
    assert_eq!(manque[0].objet, "plaque");
    // Une réserve de plaques les refera : rien à signaler.
    let mut garde = etat.clone();
    poser_bras(&mut garde, IdBatiment::Faconneuse);
    ateliers::garder(
        d,
        &mut garde,
        IdBatiment::Faconneuse,
        "plaque:alliage",
        20,
        0,
    )
    .unwrap();
    assert!(attendu_par(d, &garde, IdBatiment::Constructeur).is_empty());
    completer(d, &mut etat, 0).unwrap();
    assert!(a_refaire(d, &etat).etapes.is_empty());
}

/// D1619 : sans plan de vis, le circuit s'achète tout fait : la chaîne le dit.
#[test]
fn ce_qui_s_achete_evite_de_monter() {
    let d = donnees();
    let mut etat = atelier(4000.0);
    etat.plans_faconneuse.remove("vis");
    etat.ajouter("machine_coupeuse", 1.0);
    etat.ajouter("faisceau", 1.0);
    let c = prevoir(d, &etat, IdBatiment::Constructeur, "machine_coupeuse2", 1).unwrap();
    assert!(c.a_monter.contains(&"vis".to_string()), "{c:?}");
    assert_eq!(c.a_acheter.len(), 1, "{c:?}");
    assert_eq!(
        (c.a_acheter[0].objet.as_str(), c.a_acheter[0].quantite),
        ("circuit", 2.0)
    );
    etat.ajouter("circuit", 2.0);
    let c = prevoir(d, &etat, IdBatiment::Constructeur, "machine_coupeuse2", 1).unwrap();
    assert!(c.a_monter.is_empty() && c.a_acheter.is_empty(), "{c:?}");
}

/// D1633 : une chaîne entre entière dans une file où il reste une place ; une file pleine la refuse.
#[test]
fn une_chaine_entre_entiere_dans_la_file() {
    let d = donnees();
    let mut etat = atelier(4000.0);
    let ici = IdBatiment::Faconneuse;
    let vide = prevoir(d, &etat, IdBatiment::Constructeur, "kit_soute_n1", 1).unwrap();
    let pieces = vide.etapes.iter().filter(|e| e.batiment == ici).count();
    assert!(pieces > 1, "{vide:?}");
    // Des commandes qui attendent un minerai que la base n'a pas : la file garde une place, puis plus aucune.
    let places = ateliers::places(d, &etat, ici);
    let attente = |i: usize| crate::ateliers::CommandeAtelier {
        recette: format!("attente_{i}"),
        quantite: 1,
        fait: 0.0,
    };
    etat.faconneuse.suite = (1..places).map(attente).collect();
    commander(&mut etat, "kit_soute_n1", 1).unwrap();
    assert!(etat.faconneuse.suite.len() > places);
    etat.faconneuse.suite = (0..places).map(attente).collect();
    let c = prevoir(d, &etat, IdBatiment::Constructeur, "kit_soute_n1", 9).unwrap();
    assert_eq!(c.files_pleines, [ici]);
    assert_eq!(
        commander(&mut etat, "kit_soute_n1", 9),
        Err(Refus::FilePleine)
    );
}

/// Une chaîne qui avance ne réclame rien : un lot entamé a déjà ses matières (D1633).
#[test]
fn une_chaine_en_cours_ne_reclame_rien() {
    let d = donnees();
    let mut etat = atelier(8000.0);
    for b in [
        IdBatiment::Faconneuse,
        IdBatiment::Assembleuse,
        IdBatiment::Constructeur,
    ] {
        poser_bras(&mut etat, b);
    }
    commander(&mut etat, "kit_soute_n1", 5).unwrap();
    // Six minutes à la fois, trois jours en tout.
    for pas in 0..720 {
        if pas % 240 == 0 {
            let cap = crate::bilan::calculer(&etat).capacite_combustible_kg;
            let stock = &mut etat.centrale.stock;
            stock.insert(crate::types::Combustible::Biomasse, cap * 0.9);
        }
        let t = etat.calcule_le + 360;
        crate::temps::avancer(&mut etat, t);
        let c = a_refaire(d, &etat);
        assert!(
            c.etapes.is_empty() && c.matieres.is_empty(),
            "{c:?} · {:?}",
            etat.constructeur
        );
    }
    assert!(
        etat.stock("kit_soute_n1") >= 5.0 - 1e-6,
        "{:?}",
        etat.entrepot
    );
}
