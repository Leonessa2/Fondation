use super::*;
use crate::donnees::donnees;

/// D1183 (Q-K211, Q-K276) : une ligne sauvegardée tourne en même temps que la principale ; elle ajoute ses MW et
/// son CPU (selon ses machines), passe avant les robots de l'Excavation, s'arrête une fois sa commande faite, et
/// ralentit si le CPU manque.
#[test]
fn deux_lignes_de_la_faconneuse_tournent_en_meme_temps() {
    let d = donnees();
    let mut etat = EtatBase::neuve(T0);
    etat.tutoriel = TUTO_LIBRE;
    if !etat.installes.contains(&IdBatiment::Faconneuse) {
        etat.installes.push(IdBatiment::Faconneuse);
    }
    etat.batiments
        .get_mut(&IdBatiment::Faconneuse)
        .unwrap()
        .niveau = 10;
    for m in &d.faconneuse_lignes.machine {
        etat.ajouter(&format!("machine_{}", m.id), 20.0);
    }
    etat.commandement.personnel.extend([0, 0, 0]);
    etat.foreuse.robots = vec![1; 6];
    // Une Centrale qui tourne (comme la base active des tests du temps), des bâtiments en état.
    for b in etat.batiments.values_mut() {
        b.integrite = 100.0;
    }
    etat.batiments
        .get_mut(&IdBatiment::Centrale)
        .unwrap()
        .niveau = 1;
    etat.centrale.lignes[0] = crate::etat::Ligne::simple(1, 1, 1);

    let barres = crate::faconneuse::exemple("barres_g1").unwrap();
    crate::faconneuse::sauvegarder(d, &mut etat, 0, &barres).unwrap();
    crate::faconneuse::sauvegarder(d, &mut etat, 1, &barres).unwrap();
    etat.ajouter(&cle_dans(IdBatiment::Faconneuse, "lingot_fer"), 100_000.0);
    jouer(
        &mut etat,
        &Action::ChoisirRecette {
            batiment: IdBatiment::Faconneuse,
            recette: Some("ligne:0".into()),
            quantite: None,
        },
        T0,
    )
    .unwrap();
    let avant = crate::bilan::calculer(&etat);
    // La principale ne tourne pas une seconde fois ; une ligne pas sauvegardée non plus.
    let tourner = |ligne, quantite| Action::FaireTournerLigne {
        ligne,
        marche: true,
        quantite,
    };
    assert_eq!(
        jouer(&mut etat.clone(), &tourner(0, None), T0),
        Err(Refus::DemandeInvalide)
    );
    assert_eq!(
        jouer(&mut etat.clone(), &tourner(1, Some(0)), T0),
        Err(Refus::QuantiteInvalide)
    );
    assert_eq!(
        jouer(&mut etat.clone(), &tourner(2, None), T0),
        Err(Refus::RecetteInconnue)
    );
    jouer(&mut etat, &tourner(1, Some(10)), T0).unwrap();
    let l = crate::faconneuse::ligne(&etat, "ligne:1").unwrap().clone();
    let cpu = crate::faconneuse::cpu_ligne(&d.faconneuse_lignes, &l);
    assert!(cpu >= 1);
    let b = crate::bilan::calculer(&etat);
    assert_eq!(b.lignes_paralleles.len(), 1);
    assert_eq!(b.lignes_paralleles[0].cpu, cpu);
    assert!(b.lignes_paralleles[0].machine.debit_h > 0.0);
    let mw = |b: &crate::bilan::Bilan| b.consommation_mw[&IdBatiment::Faconneuse];
    assert!((mw(&b) - mw(&avant) - l.mesures.mw).abs() < 1e-9);
    assert_eq!(b.cpu_utilise.min(b.cpu_total), b.cpu_utilise);
    assert!(b.robots_actifs + cpu >= avant.robots_actifs);
    // Sa commande faite, elle ne prend plus ni CPU ni MW.
    crate::temps::avancer(&mut etat, T0 + 24 * 3600);
    let cle = crate::faconneuse::cle_commande_ligne("ligne:1");
    assert!(etat.stock(&cle) <= 1e-9);
    let fin = crate::bilan::calculer(&etat);
    assert_eq!(fin.lignes_paralleles[0].cpu, 0);
    assert_eq!(
        fin.lignes_paralleles[0].machine.frein,
        Some(crate::bilan::Frein::CommandeFinie)
    );
    // Sans CPU libre, elle ralentit : la colonie est dans le rouge.
    let mut rouge = etat.clone();
    jouer(&mut rouge, &tourner(1, None), T0 + 24 * 3600).unwrap();
    rouge.commandement.personnel.clear();
    rouge.commandement.baies.clear();
    assert!(crate::faconneuse::part_cpu(d, &rouge) < 1.0);
    let b = crate::bilan::calculer(&rouge);
    // D1475 : les robots, eux, tournent toujours.
    assert_eq!(b.robots_actifs as usize, rouge.foreuse.robots.len());
    assert_eq!(
        b.lignes_paralleles[0].machine.frein,
        Some(crate::bilan::Frein::SansCpu)
    );
    // Choisie comme principale, elle ne tourne plus en parallèle.
    jouer(
        &mut rouge,
        &Action::ChoisirRecette {
            batiment: IdBatiment::Faconneuse,
            recette: Some("ligne:1".into()),
            quantite: None,
        },
        T0,
    )
    .unwrap();
    assert!(rouge.faconneuse_paralleles.is_empty());
}

const T0: i64 = 1_000_000;

fn base() -> EtatBase {
    EtatBase::neuve(T0)
}

/// D973 : le châssis décide des familles de tourelles et des plaques de blindage ; la plaque la plus lourde donne
/// l'armure, et ses points le blindage.
#[test]
fn le_chassis_decide_des_tourelles_et_des_plaques() {
    let d = donnees();
    let mut etat = base();
    etat.tutoriel = TUTO_LIBRE;
    let mut flotte = flottes::Flotte::vide(etat.position(d));
    flotte
        .vaisseaux
        .push(flottes::Vaisseau::d_usine(d, "buggy"));
    let n = etat.flottes.len();
    etat.flottes.push(flotte);
    let monter = |etat: &mut EtatBase, objet: &str| {
        etat.flottes[n].soute.insert(objet.into(), 1.0);
        let r = jouer(
            etat,
            &Action::MonterEquipement {
                flotte: n,
                position: 0,
                objet: objet.into(),
            },
            T0,
        );
        etat.flottes[n].soute.remove(objet);
        r
    };
    monter(&mut etat, "veh_structure").unwrap();
    monter(&mut etat, "veh_combat").unwrap();
    // Le Buggy (Intercepteur) : plaques légères, tourelles Perçante et Normale.
    assert_eq!(
        monter(&mut etat, "blindage_lourde"),
        Err(Refus::ChassisIncompatible)
    );
    assert_eq!(
        monter(&mut etat, "tourelle_siege_1"),
        Err(Refus::ChassisIncompatible)
    );
    monter(&mut etat, "tourelle_percante_1").unwrap();
    let buggy = &etat.flottes[n].vaisseaux[0];
    assert_eq!(
        buggy.armure_et_plaques(d),
        (crate::armes::Armure::Legere, 0.0)
    );
    monter(&mut etat, "blindage_legere").unwrap();
    let buggy = &etat.flottes[n].vaisseaux[0];
    assert_eq!(
        buggy.armure_et_plaques(d),
        (crate::armes::Armure::Legere, 15.0)
    );
    // Un Maraudeur (armure lourde de type) qui porte une plaque moyenne devient moyen.
    let mut m = flottes::Vaisseau::d_usine(d, "maraudeur");
    m.equipements.push("veh_structure".into());
    m.ranger(d, "blindage_moyenne").unwrap();
    assert_eq!(
        m.armure_et_plaques(d),
        (crate::armes::Armure::Moyenne, 30.0)
    );
    assert!(!m.porte(d, "blindage_legere"));
}

/// D968 : un objet passe du stockage d'un véhicule à celui d'un autre de la même flotte, sans la soute.
#[test]
fn un_contenu_passe_d_un_vehicule_a_l_autre() {
    let d = donnees();
    let mut etat = base();
    etat.tutoriel = TUTO_LIBRE;
    let mut flotte = flottes::Flotte::vide(etat.position(d));
    for _ in 0..2 {
        flotte
            .vaisseaux
            .push(flottes::Vaisseau::d_usine(d, "buggy"));
    }
    let n = etat.flottes.len();
    etat.flottes.push(flotte);
    let (equipement, objet) = etat.flottes[n].vaisseaux[0]
        .contenus
        .iter()
        .find_map(|(e, c)| c.keys().next().map(|o| (e.clone(), o.clone())))
        .expect("un équipement d'usine porte quelque chose");
    let compte = |etat: &EtatBase, v: usize| {
        etat.flottes[n].vaisseaux[v]
            .contenus
            .get(&equipement)
            .and_then(|c| c.get(&objet))
            .copied()
            .unwrap_or(0.0)
    };
    // Le second véhicule a une place libre.
    etat.flottes[n].vaisseaux[1]
        .sortir(&equipement, &objet)
        .unwrap();
    let (a, b) = (compte(&etat, 0), compte(&etat, 1));
    let passer = |de: usize, vers: usize| Action::TransfererContenu {
        flotte: n,
        position: de,
        equipement: equipement.clone(),
        objet: objet.clone(),
        vers,
    };
    assert_eq!(
        jouer(&mut etat, &passer(0, 0), T0),
        Err(Refus::DemandeInvalide)
    );
    assert_eq!(
        jouer(&mut etat, &passer(0, 5), T0),
        Err(Refus::EmplacementInconnu)
    );
    jouer(&mut etat, &passer(0, 1), T0).unwrap();
    assert_eq!((compte(&etat, 0), compte(&etat, 1)), (a - 1.0, b + 1.0));
    assert!(etat.flottes[n].soute.is_empty());
    // Jusqu'à ce que le stockage d'arrivée soit plein ou celui de départ vide : rien ne se perd ni ne se crée.
    let refus = loop {
        if let Err(refus) = jouer(&mut etat, &passer(0, 1), T0) {
            break refus;
        }
    };
    assert!(
        matches!(refus, Refus::StockagePlein | Refus::ObjetAbsent),
        "{refus:?}"
    );
    assert!((compte(&etat, 0) + compte(&etat, 1) - (a + b)).abs() < 1e-9);
}

#[test]
fn premiere_amelioration_puis_recharge() {
    let mut etat = base();
    let action = Action::Ameliorer {
        batiment: IdBatiment::Centrale,
    };
    jouer(&mut etat, &action, T0).expect("permise");
    assert_eq!(etat.niveau(IdBatiment::Centrale), 1);
    // D1313 : le niveau 1 à 20 % de ses 300 TX.
    assert_eq!(etat.tx, 5000 - 60);
    // Recharge vers le niveau 1 : 1 min 30 (D854).
    assert_eq!(
        jouer(&mut etat, &action, T0 + 89),
        Err(Refus::RechargeEnCours)
    );
    // Vers le niveau 2 : D1313, 50 % de 354 TX, sans lingot.
    jouer(&mut etat, &action, T0 + 90).expect("permise");
    assert_eq!(etat.niveau(IdBatiment::Centrale), 2);
    assert_eq!(etat.tx, 5000 - 60 - 177);
    // Vers le niveau 3 : un lingot de fer (D1148 : 16 kg), que la base n'a pas encore.
    let apres = T0 + 90 + 816;
    assert_eq!(
        jouer(&mut etat, &action, apres),
        Err(Refus::MateriauxInsuffisants)
    );
    etat.ajouter("lingot_fer", 1.0);
    jouer(&mut etat, &action, apres).expect("permise");
    assert_eq!(etat.niveau(IdBatiment::Centrale), 3);
    assert_eq!(etat.stock("lingot_fer"), 0.0);
}

/// D854 : le Chantier niveau 10 accélère de 10 % : attente ÷ 1,1.
#[test]
fn le_chantier_accelere_les_ameliorations() {
    let d = donnees();
    let mut etat = base();
    etat.tutoriel = TUTO_LIBRE;
    let sans = peut_ameliorer(d, &etat, IdBatiment::Centrale, T0)
        .unwrap()
        .recharge_s;
    assert_eq!(sans, 90);
    etat.batiments
        .get_mut(&IdBatiment::Chantier)
        .unwrap()
        .niveau = 10;
    let avec = peut_ameliorer(d, &etat, IdBatiment::Centrale, T0)
        .map(|c| c.recharge_s)
        .unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(avec, (90.0_f64 / 1.1).round() as i64);
}

#[test]
fn le_cpu_limite_les_ameliorations() {
    let mut etat = base();
    etat.tx = 1_000_000;
    // 2 humains = 6 CPU : six bâtiments au niveau 1, pas un de plus.
    etat.commandement.baies.clear();
    let six = [
        IdBatiment::Centrale,
        IdBatiment::Entrepot,
        IdBatiment::Foreuse,
        IdBatiment::Raffinerie,
        IdBatiment::Fonderie,
        IdBatiment::Recycleur,
    ];
    for batiment in six {
        jouer(&mut etat, &Action::Ameliorer { batiment }, T0).expect("permise");
    }
    assert_eq!(
        jouer(
            &mut etat,
            &Action::Ameliorer {
                batiment: IdBatiment::Quai
            },
            T0
        ),
        Err(Refus::CpuInsuffisant)
    );
    // Le Commandement n'occupe pas de CPU.
    jouer(
        &mut etat,
        &Action::Ameliorer {
            batiment: IdBatiment::Commandement,
        },
        T0,
    )
    .expect("permise");
}

/// D578 : au niveau 3, chaque étage a deux emplacements. D911 : une ligne Gen I (1 pompe, 2 chaudières, 2 turbines),
/// à pleine charge : 40 m³ d'eau pour 80 de chaudières, 88 t de vapeur, 44 par turbine, 86 MW nets.
#[test]
fn monter_une_ligne_en_etages() {
    let d = donnees();
    let delai = d.centrale.installation_s;
    let centrale = IdBatiment::Centrale;
    let mut etat = base();
    etat.batiments.get_mut(&centrale).unwrap().niveau = 3;
    ajuster_emplacements(d, &mut etat);
    assert_eq!(d.centrale.emplacements_etage(3), 2);
    for objet in ["pompe_1", "chaudiere_1", "turbine_1"] {
        etat.ajouter(objet, 1.0);
    }
    let poser = |piece, place| Action::PoserEquipement {
        ligne: 0,
        piece,
        place,
        generation: 1,
    };
    // Pas de troisième emplacement au niveau 3.
    assert_eq!(
        jouer(&mut etat, &poser(Piece::Chaudiere, 2), T0),
        Err(Refus::EmplacementInconnu)
    );
    let mut quand = T0;
    for action in [
        poser(Piece::Pompe, 0),
        poser(Piece::Chaudiere, 1),
        poser(Piece::Turbine, 1),
    ] {
        jouer(&mut etat, &action, quand).unwrap();
        quand += delai;
    }
    assert_eq!(etat.centrale.lignes[0].chaudieres, vec![Some(1), Some(1)]);
    // La pompe remplacée est rangée à l'Entrepôt (D317).
    assert_eq!(etat.stock("pompe_1"), 2.0);
    let bilan = bilan::calculer(&etat);
    assert!(
        (bilan.centrale.net_mw - 86.0).abs() < 1e-9,
        "{}",
        bilan.centrale.net_mw
    );
    // Au niveau 2, un seul emplacement par étage : les secondes pièces empêchent de redescendre.
    let retrograder = Action::Retrograder { batiment: centrale };
    assert_eq!(
        jouer(&mut etat, &retrograder, quand),
        Err(Refus::EmplacementsOccupes)
    );
    for piece in [Piece::Chaudiere, Piece::Turbine] {
        let retirer = Action::RetirerEquipement {
            ligne: 0,
            piece,
            place: 1,
        };
        jouer(&mut etat, &retirer, quand).unwrap();
        quand += delai;
    }
    assert_eq!(etat.centrale.lignes[0].turbines, vec![Some(1)]);
    jouer(&mut etat, &retrograder, quand).unwrap();
}

/// D916 : la nappe de surface pour commencer ; les plus profondes attendent une recherche.
#[test]
fn choisir_la_nappe() {
    let mut etat = base();
    assert_eq!(etat.centrale.lignes[0].nappe, 0);
    let choisir = |nappe| Action::ChoisirNappe { ligne: 0, nappe };
    assert_eq!(
        jouer(&mut etat, &choisir(1), T0),
        Err(Refus::RechercheRequise)
    );
    assert_eq!(
        jouer(&mut etat, &choisir(9), T0),
        Err(Refus::DemandeInvalide)
    );
    jouer(&mut etat, &choisir(0), T0).unwrap();
    let ailleurs = Action::ChoisirNappe { ligne: 5, nappe: 0 };
    assert_eq!(
        jouer(&mut etat, &ailleurs, T0),
        Err(Refus::EmplacementInconnu)
    );
    // D917 : après un changement, la nappe ne se change pas de nouveau avant la fin du délai.
    let delai = donnees().centrale.delai_nappe_s;
    etat.centrale.lignes[0].nappe = 1;
    jouer(&mut etat, &choisir(0), T0).unwrap();
    assert_eq!(etat.centrale.lignes[0].nappe_fin, T0 + delai);
    etat.centrale.lignes[0].nappe = 1;
    assert_eq!(
        jouer(&mut etat, &choisir(0), T0 + delai - 1),
        Err(Refus::ReglageVerrouille)
    );
    jouer(&mut etat, &choisir(0), T0 + delai).unwrap();
    // D917 : l'abonnement eau d'une ligne s'active et se désactive.
    let couper = |coupe| Action::CouperAbonnementEau { ligne: 0, coupe };
    jouer(&mut etat, &couper(true), T0).unwrap();
    assert!(etat.centrale.lignes[0].abo_eau_coupe);
    // D932 : puis 5 min de blocage avant de le réactiver.
    let apres = donnees().centrale.delai_abonnement_s;
    assert_eq!(apres, 300);
    assert_eq!(
        jouer(&mut etat, &couper(false), T0 + apres - 1),
        Err(Refus::ReglageVerrouille)
    );
    jouer(&mut etat, &couper(false), T0 + apres).unwrap();
    assert!(!etat.centrale.lignes[0].abo_eau_coupe);
}

/// D911 (Preda : « départ en Gen I, supprime d'origine ») : la ligne de départ est Gen I ; une pièce Gen I se
/// pose dès le niveau 0 (la remplacée va à l'Entrepôt), une Gen II demande le niveau 8.
#[test]
fn la_ligne_de_depart_est_gen_1() {
    let mut etat = base();
    let ligne = &etat.centrale.lignes[0];
    assert_eq!(
        (
            ligne.pompes.clone(),
            ligne.chaudieres.clone(),
            ligne.turbines.clone()
        ),
        (vec![Some(1)], vec![Some(1)], vec![Some(1)])
    );
    let poser = |generation| Action::PoserEquipement {
        ligne: 0,
        piece: Piece::Pompe,
        place: 0,
        generation,
    };
    jouer(&mut etat, &poser(1), T0).unwrap();
    assert_eq!(etat.stock("pompe_1"), 1.0);
    etat.ajouter("pompe_2", 1.0);
    let apres = T0 + donnees().centrale.installation_s;
    assert_eq!(
        jouer(&mut etat, &poser(2), apres),
        Err(Refus::GenerationTropHaute)
    );
}

/// PLAN-RUST §8 : un second réglage avant 5 min est refusé.
#[test]
fn verrou_de_puissance() {
    let mut etat = base();
    let regler = |charge_pct| Action::ReglerPuissance {
        mode: Mode::Manuel,
        charge_pct,
    };
    jouer(&mut etat, &regler(70), T0).unwrap();
    assert_eq!(etat.centrale.charge_pct, 70);
    assert_eq!(
        jouer(&mut etat, &regler(90), T0 + 299),
        Err(Refus::ReglageVerrouille)
    );
    jouer(&mut etat, &regler(90), T0 + 300).unwrap();
    assert_eq!(
        jouer(&mut etat, &regler(151), T0 + 900),
        Err(Refus::DemandeInvalide)
    );
    assert_eq!(
        jouer(
            &mut etat,
            &Action::ReglerPuissance {
                mode: Mode::Auto,
                charge_pct: 100
            },
            T0 + 900
        ),
        Err(Refus::RegulateurRequis)
    );
}

/// D598 : une flotte qui vole saute vers Aliare avec son carburant, vend sa téidite au cours
/// étranger en escale, puis rentre se poser à la base. Orvande est hors de portée.
/// D630 : une flotte arrêtée à Port-Sélène vend sa soute à Sellr, au cours du jour, taxe déduite ;
/// le carburant reste, et une flotte loin de toute Métropole ne vend rien.
#[test]
fn la_vitesse_suit_l_etat_la_charge_et_le_carburant() {
    let d = donnees();
    let mut etat = base();
    etat.tutoriel = TUTO_LIBRE;
    let mut flotte = Flotte::vide(etat.position(d));
    flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
    etat.flottes.push(flotte);
    let n = etat.flottes.len() - 1;
    let but = d.carte.villes["port_selene"];
    // D1129 : le trajet se mesure le réservoir plein (à sec, elle ne part pas).
    let duree = |etat: &EtatBase| {
        let mut e = etat.clone();
        e.flottes[n]
            .soute
            .entry("carburant".into())
            .or_insert(1000.0);
        let t = flottes::preparer(d, &e, n, but, T0).unwrap();
        (t.arrivee - t.depart) as f64
    };
    let normale = duree(&etat);
    // À 100 % de dégâts, elle tombe au plancher.
    etat.flottes[n].vaisseaux[0].degats_pct = 100.0;
    let abimee = duree(&etat);
    let plancher = d.flottes.vitesse.plancher_pct / 100.0;
    assert!(
        (abimee * plancher - normale).abs() <= 2.0,
        "{abimee} {normale}"
    );
    etat.flottes[n].vaisseaux[0].degats_pct = 0.0;
    // D1129 : sans carburant, la flotte ne part pas ; avec, à sa vitesse, et il se brûle au départ.
    assert!(!etat.flottes[n].soute.contains_key("carburant"));
    let aller = Action::Deplacer {
        flotte: n,
        x: but[0],
        y: but[1],
    };
    assert_eq!(jouer(&mut etat.clone(), &aller, T0), Err(Refus::ASec));
    etat.flottes[n].soute.insert("carburant".into(), 1000.0);
    let pleine = duree(&etat);
    assert!((pleine - normale).abs() <= 2.0, "{pleine} {normale}");
    jouer(
        &mut etat,
        &Action::Deplacer {
            flotte: n,
            x: but[0],
            y: but[1],
        },
        T0,
    )
    .unwrap();
    let brule = 1000.0 - etat.flottes[n].soute["carburant"];
    assert!(brule > 0.0);
    // Arrêtée en route, le carburant pas encore brûlé revient dans la soute.
    let trajet = etat.flottes[n].trajet.clone().unwrap();
    let milieu = (trajet.depart + trajet.arrivee) / 2;
    jouer(&mut etat, &Action::Arreter { flotte: n }, milieu).unwrap();
    let rendu = etat.flottes[n].soute["carburant"] - (1000.0 - brule);
    assert!((rendu - brule / 2.0).abs() < brule * 0.1, "{rendu} {brule}");
    // Le réservoir vide, loin de la base : elle ne peut plus rentrer ; le remorquage la ramène.
    etat.flottes[n].soute.remove("carburant");
    assert!(flottes::preparer(d, &etat, n, etat.position(d), milieu).is_none());
    let tx = etat.tx;
    jouer(&mut etat, &Action::Remorquer { flotte: n }, milieu + 10).unwrap();
    assert_eq!(etat.tx, tx - d.flottes.regles.remorquage_tx);
    assert!(etat.flottes[n].est_a(d, etat.position(d)));
}

/// D1152 : répartir le chargement fait aller la flotte à la vitesse de son plus lent la plus haute possible : un
/// véhicule abîmé porte moins, un neuf davantage. D1424 : sans lui, un seul véhicule porte tout et ralentit les autres.
#[test]
fn repartir_le_chargement_accelere_la_flotte() {
    let d = donnees();
    let mut etat = base();
    etat.tutoriel = TUTO_LIBRE;
    let mut flotte = Flotte::vide(etat.position(d));
    flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
    flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
    let max = flotte.soute_max_kg(d);
    flotte.soute.insert("minerai_brut".into(), max * 0.5);
    etat.flottes.push(flotte);
    let n = etat.flottes.len() - 1;
    let v = |e: &EtatBase| e.flottes[n].vitesse_route_kmh(d);
    etat.flottes[n].repartir = false;
    let pareil = v(&etat);
    jouer(
        &mut etat,
        &Action::RepartirChargement {
            flotte: n,
            actif: true,
        },
        T0,
    )
    .unwrap();
    assert!(v(&etat) > pareil + 1e-6, "{} {pareil}", v(&etat));
    etat.flottes[n].vaisseaux[0].degats_pct = 60.0;
    let reparti = v(&etat);
    etat.flottes[n].repartir = false;
    let a_parts_egales = v(&etat);
    assert!(
        reparti > a_parts_egales + 1e-6,
        "{reparti} {a_parts_egales}"
    );
}

/// D1318, D1438 : surchargée, avec ou sans répartition, la flotte va à la même vitesse (jamais à l'arrêt).
#[test]
fn surchargee_et_repartie_elle_va_a_la_meme_vitesse() {
    let d = donnees();
    let mut etat = base();
    etat.tutoriel = TUTO_LIBRE;
    let mut flotte = Flotte::vide(etat.position(d));
    flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
    let max = flotte.soute_max_kg(d);
    flotte.soute.insert("ferraille".into(), max * 1.45);
    flotte.soute.insert("carburant".into(), 1000.0);
    etat.flottes.push(flotte);
    let n = etat.flottes.len() - 1;
    let sans = etat.flottes[n].vitesse_route_kmh(d);
    etat.flottes[n].repartir = true;
    let avec = etat.flottes[n].vitesse_route_kmh(d);
    assert!(sans > 0.0 && (avec - sans).abs() < 1e-6, "{avec} {sans}");
    let t = flottes::preparer(d, &etat, n, d.carte.villes["port_selene"], T0).unwrap();
    assert!(t.arrivee > T0 + 60, "{}", t.arrivee - T0);
}

/// D1151 : seuls les véhicules terrans brûlent du carburant : une escouade de Prédaciens marche, réservoir vide ; un
/// trajet recalculé en route compte le carburant pris pour l'ancien (un réservoir juste assez plein suffit).
#[test]
fn le_carburant_des_vehicules_seulement() {
    let d = donnees();
    let mut etat = base();
    etat.tutoriel = TUTO_LIBRE;
    let mut a_pied = Flotte::vide(etat.position(d));
    a_pied
        .vaisseaux
        .push(Vaisseau::d_usine(d, crate::combat::ESCOUADE));
    etat.flottes.push(a_pied);
    let n = etat.flottes.len() - 1;
    let but = d.carte.villes["port_selene"];
    assert!(flottes::preparer(d, &etat, n, but, T0).is_some());
    // Un Buggy avec juste le carburant du trajet : recalculé à mi-chemin, il repart.
    let mut flotte = Flotte::vide(etat.position(d));
    flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
    etat.flottes.push(flotte);
    let b = etat.flottes.len() - 1;
    etat.flottes[b].soute.insert("carburant".into(), 1000.0);
    let t = flottes::preparer(d, &etat, b, but, T0).unwrap();
    let juste = t.carburant.as_ref().unwrap().kg;
    etat.flottes[b]
        .soute
        .insert("carburant".into(), juste + 0.01);
    let t = flottes::preparer(d, &etat, b, but, T0).unwrap();
    etat.flottes[b].partir(t.clone(), T0);
    // Au départ, le réservoir est presque vide : seul le calcul qui rend le carburant pris le voit assez plein.
    assert!(flottes::preparer(d, &etat, b, but, T0).is_none());
    assert!(flottes::preparer_en_route(d, &etat, b, but, T0).is_some());
    let milieu = (t.depart + t.arrivee) / 2;
    // Le refus d'un ordre dit « à sec » quand seul le carburant manque.
    etat.flottes[b].trajet = None;
    etat.flottes[b].soute.remove("carburant");
    assert_eq!(
        flottes::trajet_ou_refus(d, &etat, b, but, milieu).err(),
        Some(Refus::ASec)
    );
}

/// D2035 : le retour d'un joueur : un Stockeur qui vole (Moteur A8) porte un Extracteur qui roule (Moteur M4). La flotte vole ;
/// chaque refus dit sa vraie raison, et une flotte en panne loin de la base se fait remorquer.
#[test]
fn une_flotte_qui_vole_dit_pourquoi_elle_ne_part_pas() {
    let d = donnees();
    let mut etat = base();
    etat.tutoriel = TUTO_LIBRE;
    let mut flotte = Flotte::vide(etat.position(d));
    flotte.vaisseaux.push(Vaisseau::d_usine(d, "cargo"));
    flotte.vaisseaux.push(Vaisseau::d_usine(d, "extracteur"));
    flotte.soute.insert("carburant".into(), 500.0);
    etat.flottes.push(flotte);
    let n = etat.flottes.len() - 1;
    let loin = d.carte.villes["port_selene"];
    assert!(etat.flottes[n].vole(d));
    let route = flottes::trajet_ou_refus(d, &etat, n, loin, T0).unwrap();
    let kg = route.carburant.unwrap().kg;
    // Un peu de carburant, pas assez : c'est le carburant, pas la terre.
    etat.flottes[n].soute.insert("carburant".into(), kg / 2.0);
    assert_eq!(
        flottes::trajet_ou_refus(d, &etat, n, loin, T0).err(),
        Some(Refus::ASec)
    );
    // Trop de véhicules au sol pour un seul Stockeur : elle roule, et la pleine mer l'arrête.
    etat.flottes[n].soute.insert("carburant".into(), 500.0);
    etat.flottes[n]
        .vaisseaux
        .push(Vaisseau::d_usine(d, "extracteur"));
    assert!(!etat.flottes[n].vole(d));
    let terrain = etat.terrain(d, T0);
    let mer = (0..480)
        .flat_map(|x| (0..300).map(move |y| [f64::from(x) * 10.0 + 5.0, f64::from(y) * 10.0 + 5.0]))
        .find(|p| !crate::trajets::praticable(*p, terrain))
        .unwrap();
    assert_eq!(
        flottes::trajet_ou_refus(d, &etat, n, mer, T0).err(),
        Some(Refus::TropAPorter)
    );
    etat.flottes[n].vaisseaux.pop();
    // Le Propulseur vide, loin de la base : son moteur manque ; le remorquage la ramène.
    etat.flottes[n].position = loin;
    let remorquer = Action::Remorquer { flotte: n };
    etat.tx = 100_000;
    assert_eq!(jouer(&mut etat, &remorquer, T0), Err(Refus::PasPrise));
    etat.flottes[n].vaisseaux[0]
        .contenus
        .get_mut("veh_turbine")
        .unwrap()
        .clear();
    assert_eq!(
        flottes::trajet_ou_refus(d, &etat, n, etat.position(d), T0).err(),
        Some(Refus::VehiculeIncomplet)
    );
    jouer(&mut etat, &remorquer, T0).unwrap();
    assert!(etat.flottes[n].est_a(d, etat.position(d)));
    // Le Moteur A8 se range dans le Propulseur, et elle repart.
    etat.flottes[n].soute.insert("moteur_z8".into(), 1.0);
    let monter = Action::MonterEquipement {
        flotte: n,
        position: 0,
        objet: "moteur_z8".into(),
    };
    jouer(&mut etat, &monter, T0).unwrap();
    assert_eq!(
        etat.flottes[n].vaisseaux[0].contenus["veh_turbine"]["moteur_z8"],
        1.0
    );
    assert!(flottes::trajet_ou_refus(d, &etat, n, loin, T0).is_ok());
}

/// D976 : la Cuve de l'Entrepôt (les liquides) et le Réservoir des flottes.
#[test]
fn la_cuve_et_le_reservoir() {
    let d = donnees();
    let mut etat = base();
    etat.tutoriel = TUTO_LIBRE;
    let mut flotte = Flotte::vide(etat.position(d));
    flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
    flotte.soute.insert("ferraille".into(), 10.0);
    flotte.soute.insert("carburant".into(), 30.0);
    etat.flottes.push(flotte);
    let n = etat.flottes.len() - 1;
    // Les liquides ne comptent pas dans la soute, mais dans le Réservoir.
    let f = &etat.flottes[n];
    assert_eq!(f.fret_kg(d), 10.0 * d.poids_kg("ferraille"));
    assert_eq!(f.liquides_kg(d), 30.0);
    assert_eq!(f.reservoir_max_kg(d), 500.0);
    // Décharger laisse le carburant au Réservoir ; le vider l'envoie à la base.
    jouer(&mut etat, &Action::Decharger { flotte: n }, T0).unwrap();
    assert_eq!(etat.flottes[n].soute.get("carburant"), Some(&30.0));
    assert!(!etat.flottes[n].soute.contains_key("ferraille"));
    // Remplir à la Cuve : jusqu'à la contenance du Réservoir.
    etat.ajouter("carburant", 1000.0);
    let avant = etat.stock("carburant");
    jouer(&mut etat, &Action::RemplirReservoir { flotte: n }, T0).unwrap();
    assert_eq!(etat.flottes[n].soute["carburant"], 500.0);
    assert_eq!(etat.stock("carburant"), avant - 470.0);
    assert_eq!(
        jouer(&mut etat, &Action::RemplirReservoir { flotte: n }, T0),
        Err(Refus::ReservoirPlein)
    );
    // La Cuve n'a qu'une ligne au départ : un deuxième liquide ne rentre pas.
    assert_eq!(etat.liquides_entrepot(d).len(), 1);
    etat.ajouter("eau", 10.0);
    assert_eq!(verifier_entrepot(d, &etat), Err(Refus::CuvePleine));
    etat.ajouter("eau", -10.0);
    // Ni plus que sa contenance.
    let niveau = etat.niveau(IdBatiment::Entrepot);
    etat.ajouter("carburant", d.production.entrepot.cuve_kg(niveau));
    assert_eq!(verifier_entrepot(d, &etat), Err(Refus::CuvePleine));
    assert_eq!(
        place_commande(d, &etat, &[("carburant", 1.0)]),
        Err(Refus::CuvePleine)
    );
}

#[test]
fn la_soute_se_vend_en_metropole() {
    let d = donnees();
    let mut etat = base();
    etat.tutoriel = TUTO_LIBRE;
    let mut flotte = Flotte::vide(etat.position(d));
    flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
    flotte.soute.insert("teidite".into(), 100.0);
    flotte.soute.insert("carburant".into(), 20.0);
    etat.flottes.push(flotte);
    let n = etat.flottes.len() - 1;
    let vendre = Action::VendreEscale { flotte: n };
    assert_eq!(jouer(&mut etat, &vendre, T0), Err(Refus::PasSurPlace));
    etat.flottes[n].position = d.carte.villes["port_selene"];
    let avant = etat.tx;
    let prix = d.rachat("teidite", "sellr").unwrap()
        * cours_du_jour(d, &etat, "port_selene", "teidite", T0);
    let brut = (100.0 * prix + 1e-9).floor() as i64;
    jouer(&mut etat, &vendre, T0).unwrap();
    assert_eq!(
        etat.tx - avant,
        brut - brut * d.metropole.regles.taxe_pct / 100
    );
    assert!(!etat.flottes[n].soute.contains_key("teidite"));
    assert_eq!(etat.flottes[n].soute["carburant"], 20.0);
    assert_eq!(jouer(&mut etat, &vendre, T0), Err(Refus::PasRachete));
}

/// D695, D299 : un instant de marée suivi d'un changement de marée dans la même saison, et un point du
/// gué que la mer recouvre à ce changement.
fn gue(d: &Donnees) -> (i64, i64, Point) {
    let mut basse = T0;
    while crate::saisons::saison(basse) != crate::saisons::saison(crate::marees::fin_maree(basse)) {
        basse += 3_600;
    }
    let haute = crate::marees::fin_maree(basse);
    let (a, b) = (d.terrain(basse), d.terrain(haute));
    let point = (0..480 * 300)
        .map(|i| {
            [
                f64::from(i % 480) * 10.0 + 5.0,
                f64::from(i / 480) * 10.0 + 5.0,
            ]
        })
        .find(|&p| trajets::praticable(p, a) && !trajets::praticable(p, b))
        .expect("la mer recouvre des gués");
    (basse, haute, point)
}

/// D695 : la mer monte et prend la flotte au sol arrêtée sur un gué (pas F1, qui survole, D637) ; elle attend la marée suivante ou
/// se fait remorquer jusqu'à la base.
#[test]
fn la_maree_prend_la_flotte_sur_un_gue() {
    let d = donnees();
    let (basse, haute, point) = gue(d);
    let mut etat = EtatBase::neuve(basse);
    etat.tutoriel = TUTO_FINI;
    let mut flotte = Flotte::vide(point);
    flotte.vaisseaux.push(Vaisseau::d_usine(d, "maraudeur"));
    etat.flottes.push(flotte);
    let n = etat.flottes.len() - 1;
    assert_eq!(
        etat.flottes[n].prise_par_la_maree(d, etat.tutoriel, &[], basse),
        None
    );
    let apres = haute + 60;
    // Libérée au premier changement de marée où sa case redevient praticable (D299).
    let liberation = etat.flottes[n]
        .prise_par_la_maree(d, etat.tutoriel, &[], apres)
        .expect("prise par la marée");
    assert!(liberation >= crate::marees::fin_maree(apres));
    assert!(trajets::praticable(point, d.terrain(liberation)));
    assert!(!trajets::praticable(point, d.terrain(liberation - 1)));
    // Pendant la prise en main, la marée ne prend personne.
    assert_eq!(
        etat.flottes[n].prise_par_la_maree(d, TUTO_LIBRE - 1, &[], apres),
        None
    );
    crate::temps::avancer_avec(d, &mut etat, apres);
    assert!(etat.journal.iter().any(|m| m.quoi
        == crate::journal::Evenement::PriseParLaMaree {
            flotte: n,
            liberation,
        }));
    let base = etat.position(d);
    let partir = Action::Deplacer {
        flotte: n,
        x: base[0],
        y: base[1],
    };
    assert_eq!(
        jouer(&mut etat, &partir, apres),
        Err(Refus::PriseParLaMaree)
    );
    // Le remorquage : payant, jusqu'à la base.
    let remorquer = Action::Remorquer { flotte: n };
    let prix = d.flottes.regles.remorquage_tx;
    etat.tx = prix - 1;
    assert_eq!(
        jouer(&mut etat, &remorquer, apres),
        Err(Refus::TxInsuffisants)
    );
    etat.tx = prix;
    jouer(&mut etat, &remorquer, apres).unwrap();
    assert_eq!(etat.tx, 0);
    assert_eq!(etat.flottes[n].position, base);
    assert_eq!(
        etat.flottes[n].prise_par_la_maree(d, etat.tutoriel, &[], apres),
        None
    );
    assert_eq!(jouer(&mut etat, &remorquer, apres), Err(Refus::PasPrise));
}

/// D299 : à chaque changement de marée en route, la suite du trajet se recalcule sur la nouvelle carte : la
/// route ne passe jamais sous l'eau (sauf si la mer l'a coupée, D695), et des trajets changent de chemin.
#[test]
fn la_maree_recalcule_les_trajets() {
    let d = donnees();
    let (_, change, _) = gue(d);
    let depart = change - 120;
    let mut etat = EtatBase::neuve(depart);
    etat.tutoriel = TUTO_FINI;
    let base = etat.position(d);
    let mut flotte = Flotte::vide(base);
    // D1129 : à sec, une flotte ne part pas.
    flotte.soute.insert("carburant".into(), 200.0);
    flotte.vaisseaux.push(Vaisseau::d_usine(d, "maraudeur"));
    etat.flottes.push(flotte);
    let n = etat.flottes.len() - 1;
    let actifs = crate::dangers::actifs_sans(d, &etat.feux_eteints, depart);
    let obstacles = crate::dangers::obstacles(d, &actifs, false);
    let (mut recalcules, mut essais) = (0, 0);
    for e in d.carte.emplacements.iter().step_by(5) {
        let Some(t) = flottes::preparer(d, &etat, n, e.point, depart) else {
            continue;
        };
        essais += 1;
        let fin = t.fin().unwrap_or(t.arrivee);
        let mut c = crate::marees::fin_maree(depart);
        while c < fin && t.maree.is_none() {
            let terrain = d.terrain(c);
            let total = trajets::longueur(&t.points);
            let mut x = t.parcouru(c as f64);
            while x < total {
                let p = trajets::point_a(&t.points, x);
                // (Une ligne droite du chemin lissé peut frôler le coin d'une case : 1 u de marge.)
                let au_sec = [
                    [0.0, 0.0],
                    [1.0, 1.0],
                    [-1.0, 1.0],
                    [1.0, -1.0],
                    [-1.0, -1.0],
                ]
                .iter()
                .any(|e| trajets::praticable([p[0] + e[0], p[1] + e[1]], terrain));
                assert!(au_sec, "lieu {} : sous l'eau en {p:?}", e.lieu);
                x += 5.0;
            }
            c = crate::marees::fin_maree(c);
        }
        let premier =
            trajets::chercher_autour(base, e.point, &obstacles, d.terrain(depart)).unwrap();
        if t.points != premier {
            recalcules += 1;
        }
    }
    assert!(essais > 5 && recalcules > 0, "{recalcules} sur {essais}");
}

/// D942 : un barrage qui cède en route fait repartir les flottes au sol déjà lancées, d'où elles sont, sur la
/// nouvelle carte et avec la même mission.
#[test]
fn un_barrage_qui_cede_refait_les_trajets_en_route() {
    let d = donnees();
    let depart = 2_000_000;
    let mut etat = EtatBase::neuve(depart);
    etat.tutoriel = TUTO_FINI;
    let base = etat.position(d);
    let buts: Vec<_> = d
        .carte
        .emplacements
        .iter()
        .step_by(3)
        .map(|e| e.point)
        .collect();
    for _ in &buts {
        let mut flotte = Flotte::vide(base);
        // D1129 : à sec, une flotte ne part pas.
        flotte.soute.insert("carburant".into(), 200.0);
        flotte.vaisseaux.push(Vaisseau::d_usine(d, "maraudeur"));
        etat.flottes.push(flotte);
    }
    let mut lances = Vec::new();
    for (n, but) in buts.iter().enumerate() {
        if let Some(mut t) = flottes::preparer(d, &etat, n, *but, depart) {
            t.attaque = Some(7);
            etat.flottes[n].partir(t, depart);
            lances.push(n);
        }
    }
    let avant: Vec<_> = etat.flottes.iter().map(|f| f.trajet.clone()).collect();
    let cede = depart + 600;
    etat.ruptures = (1..=trajets::barrages(d.rang_planete()))
        .map(|barrage| crate::marees::Rupture {
            barrage,
            debut: cede,
            fin: cede + 10_000_000,
        })
        .collect();
    flottes::barrages_en_route(d, &mut etat, &[]);
    let mut refaits = 0;
    for &n in &lances {
        let ancien = avant[n].as_ref().unwrap();
        let Some(t) = etat.flottes[n].trajet.as_ref() else {
            continue;
        };
        if t.points == ancien.points || ancien.fin().is_some_and(|f| f <= cede) {
            continue;
        }
        refaits += 1;
        assert_eq!((t.depart, t.attaque), (cede, Some(7)));
        let la = trajets::point_a(&ancien.points, ancien.parcouru(cede as f64));
        assert!(trajets::distance([t.points[0][0], t.points[0][1]], la) < 1.0);
    }
    assert!(refaits > 0, "{} trajets lancés", lances.len());
}

/// D695 : la mer change en chemin ; la flotte qui roule sur le gué y reste prise (aucun autre chemin ne la
/// sort de l'eau), et une attaque prévue au bout n'a pas lieu.
#[test]
fn la_maree_coupe_la_route() {
    let d = donnees();
    let (_, haute, point) = gue(d);
    let mut trajet = flottes::Trajet {
        points: vec![
            [point[0], point[1], 0.0],
            [point[0] + 100.0, point[1], 100.0],
        ],
        depart: haute - 1,
        arrivee: haute + 99,
        barrage: None,
        attaque: Some(0),
        front: None,
        vers: Vec::new(),
        equipe: Vec::new(),
        elan: None,
        elans: Vec::new(),
        marche_u: 0.0,
        dangers: Vec::new(),
        carburant: None,
        maree: None,
    };
    crate::flottes::suivre_la_maree(d, &[], &mut trajet, |_, _, _| None);
    assert_eq!(trajet.maree, Some(haute));
    let b = trajet.barrage.expect("la route est coupée");
    assert!(b <= 1.0 + 1e-9, "prise là où elle est : {b}");
    assert_eq!(trajet.fin(), Some(haute));
    // Elle s'arrête là, prise dans l'eau : pas de combat, la route coupée au Canal Radio.
    let mut etat = EtatBase::neuve(haute - 1);
    etat.tutoriel = TUTO_FINI;
    let mut flotte = Flotte::vide(point);
    flotte.vaisseaux.push(Vaisseau::d_usine(d, "maraudeur"));
    flotte.trajet = Some(trajet);
    etat.flottes.push(flotte);
    let n = etat.flottes.len() - 1;
    crate::temps::avancer_avec(d, &mut etat, haute + 200);
    assert!(etat.flottes[n].trajet.is_none());
    assert!(etat.combats.is_empty());
    assert!(etat.journal.iter().any(|m| m.quoi
        == crate::journal::Evenement::RouteCoupee {
            flotte: n,
            prise: true
        }));
    assert!(etat.flottes[n]
        .prise_par_la_maree(d, etat.tutoriel, &[], haute + 200)
        .is_some());
    // Une route qui ne croise pas de changement de marée n'est pas coupée.
    let mut courte = flottes::Trajet {
        points: vec![
            [point[0], point[1], 0.0],
            [point[0] + 100.0, point[1], 100.0],
        ],
        depart: haute + 10,
        arrivee: haute + 110,
        barrage: None,
        attaque: None,
        front: None,
        vers: Vec::new(),
        equipe: Vec::new(),
        elan: None,
        elans: Vec::new(),
        marche_u: 0.0,
        dangers: Vec::new(),
        carburant: None,
        maree: None,
    };
    crate::flottes::suivre_la_maree(d, &[], &mut courte, |_, _, _| None);
    assert_eq!(courte.maree, None);
}

/// D636 : les survivants d'un appel de détresse restent à bord à la base, et la Métropole paie
/// une prime pour chacun.
#[test]
fn les_survivants_se_deposent_en_metropole() {
    let d = donnees();
    let mut etat = base();
    etat.tutoriel = TUTO_LIBRE;
    let mut flotte = Flotte::vide(etat.position(d));
    flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
    flotte.soute.insert("survivant".into(), 4.0);
    flotte.soute.insert("ferraille".into(), 10.0);
    etat.flottes.push(flotte);
    let n = etat.flottes.len() - 1;
    let deposer = Action::DeposerSurvivants { flotte: n };
    assert_eq!(jouer(&mut etat, &deposer, T0), Err(Refus::PasSurPlace));
    jouer(&mut etat, &Action::Decharger { flotte: n }, T0).unwrap();
    assert_eq!(etat.flottes[n].soute.get("survivant"), Some(&4.0));
    assert!(!etat.flottes[n].soute.contains_key("ferraille"));
    etat.flottes[n].position = d.carte.villes["port_selene"];
    let avant = etat.tx;
    jouer(&mut etat, &deposer, T0).unwrap();
    crate::tresor::tout_regler(&mut etat);
    assert_eq!(etat.tx - avant, 4 * d.evenements.regles.prime_survivant_tx);
    assert!(etat.flottes[n].soute.is_empty());
    assert_eq!(jouer(&mut etat, &deposer, T0), Err(Refus::EmplacementVide));
    // D1178 : la Capitale les reçoit aussi.
    etat.flottes[n].soute.insert("survivant".into(), 2.0);
    etat.flottes[n].position = d.carte.capitale;
    let avant = etat.tx;
    jouer(&mut etat, &deposer, T0).unwrap();
    crate::tresor::tout_regler(&mut etat);
    assert_eq!(etat.tx - avant, 2 * d.evenements.regles.prime_survivant_tx);
    // D1778 : les Résidences aussi.
    let residences: Vec<_> = crate::infrastructures::residences(d).collect();
    assert_eq!(residences.len(), 3);
    for lieu in residences {
        etat.flottes[n].soute.insert("survivant".into(), 1.0);
        etat.flottes[n].position = lieu;
        jouer(&mut etat, &deposer, T0).unwrap();
    }
}

/// D2074 : des survivants gardés trop longtemps sont repris par l'État ; ceux d'une ancienne partie ont leur délai entier à partir
/// de maintenant.
#[test]
fn les_survivants_ne_restent_pas_a_bord_pour_toujours() {
    let d = donnees();
    let mut etat = base();
    etat.tutoriel = TUTO_LIBRE;
    etat.calcule_le = T0;
    let mut flotte = Flotte::vide(etat.position(d));
    flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
    flotte.soute.insert("survivant".into(), 3.0);
    flotte.soute.insert("ferraille".into(), 5.0);
    etat.flottes = vec![flotte];
    let delai = d.evenements.regles.delai_survivants_s;
    crate::temps::avancer_avec(d, &mut etat, T0 + 1);
    let avant = etat.flottes[0].survivants_avant.unwrap();
    assert!((T0 + delai..=T0 + 1 + delai).contains(&avant));
    crate::temps::avancer_avec(d, &mut etat, avant - 1);
    assert_eq!(etat.flottes[0].soute.get("survivant"), Some(&3.0));
    crate::temps::avancer_avec(d, &mut etat, avant + 1);
    assert_eq!(etat.flottes[0].soute.get("survivant"), None);
    assert_eq!(etat.flottes[0].soute["ferraille"], 5.0);
    assert_eq!(etat.flottes[0].survivants_avant, None);
    assert!(etat.journal.iter().any(|m| matches!(
        m.quoi,
        crate::journal::Evenement::SurvivantsRepris {
            flotte: 0,
            nombre: 3
        }
    )));
}

/// D1775 (Preda, 25/12 : « le quai des véhicules détermine à quelle vitesse on charge / décharge ») : charger prend le temps
/// du Quai, un départ donné entre-temps attend la fin, et un Quai amélioré va plus vite.
#[test]
fn le_quai_d_un_vehicule_charge_a_sa_vitesse() {
    let d = donnees();
    let mut etat = base();
    etat.tutoriel = TUTO_LIBRE;
    etat.tx = 100_000;
    let mut flotte = Flotte::vide(etat.position(d));
    flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
    flotte.soute.insert("carburant".into(), 40.0);
    etat.flottes = vec![flotte];
    etat.ajouter("ferraille", 1_000.0);
    let charger = Action::ChargerSoute {
        flotte: 0,
        objet: "ferraille".into(),
        quantite: 250.0,
        position: None,
    };
    let debit = d.flottes.regles.quai_kg_s;
    let passe = (250.0 / debit).ceil() as i64;
    jouer(&mut etat, &charger, T0).unwrap();
    assert_eq!(etat.flottes[0].fin_du_quai(), T0 + passe);
    // Le suivant passe derrière.
    jouer(&mut etat, &charger, T0).unwrap();
    assert_eq!(etat.flottes[0].fin_du_quai(), T0 + 2 * passe);
    let but = [etat.position(d)[0] + 20.0, etat.position(d)[1]];
    if let Some(t) = flottes::preparer(d, &etat, 0, but, T0) {
        assert_eq!(t.depart, T0 + 2 * passe);
    }
    let apres = T0 + 2 * passe;
    let mieux = Action::AmeliorerEquipement {
        flotte: 0,
        position: 0,
        equipement: flottes::QUAI.into(),
    };
    jouer(&mut etat, &mieux, apres).unwrap();
    assert!(etat.flottes[0].vaisseaux[0].quai_kg_s(d) > debit);
    jouer(&mut etat, &Action::Decharger { flotte: 0 }, apres).unwrap();
    assert!(etat.flottes[0].fin_du_quai() < apres + 2 * passe);
    assert!(etat.flottes[0].fin_du_quai() > apres);
}

/// D1171 (Preda, 17/12, Q-K239 : « les vaisseaux de combat doivent pouvoir faire l'aller-retour avec une marge pour
/// attaquer une colonie ») : le réservoir de bord d'un vaisseau de combat tient l'aller (saut et approche) et le retour
/// du plus long saut, avec un quart de marge au moins.
#[test]
fn un_vaisseau_de_combat_fait_l_aller_retour_du_plus_long_saut() {
    let d = donnees();
    let s = &d.flottes.saut;
    let plus_long = s.plus_long_h();
    // Par véhicule qui vole : l'aller (saut et approche), puis le retour.
    let heures = plus_long * 2.0 + s.approche_s as f64 / 3600.0;
    let besoin = heures * s.carburant_kg_h;
    for id in [
        "maraudeur",
        "chasseur",
        "bombardier",
        "furtif",
        "porte_vaisseaux",
        "destroyer",
        "cuirasse",
        "eclaireur",
    ] {
        let fiche = d.flottes.vaisseau(id).unwrap();
        assert!(
            fiche.reservoir_kg >= 1.25 * besoin,
            "{id} : {} < 1,25 × {besoin}",
            fiche.reservoir_kg
        );
    }
}

#[test]
fn le_saut_vers_aliare() {
    let d = donnees();
    let mut etat = base();
    etat.tutoriel = TUTO_LIBRE;
    let ici = etat.position(d);
    let mut flotte = Flotte::vide(ici);
    flotte.vaisseaux.push(Vaisseau::d_usine(d, "chasseur"));
    flotte.soute.insert("teidite".into(), 100.0);
    etat.flottes.push(flotte);
    let n = etat.flottes.len() - 1;
    let sauter = |ville: &str| Action::Sauter {
        flotte: n,
        ville: ville.into(),
        zone: None,
    };
    assert_eq!(
        jouer(&mut etat, &sauter("cendrelune"), T0),
        Err(Refus::CarburantInsuffisant)
    );
    assert_eq!(
        jouer(&mut etat, &sauter("salinor"), T0),
        Err(Refus::HorsDePortee)
    );
    // Une heure de saut au moins dans chaque sens (et le vol d'approche) : 39 kg ne suffisent pas.
    etat.flottes[n].soute.insert("carburant".into(), 39.0);
    assert_eq!(
        jouer(&mut etat, &sauter("cendrelune"), T0),
        Err(Refus::CarburantInsuffisant)
    );
    etat.flottes[n].soute.insert("carburant".into(), 450.0);
    jouer(&mut etat, &sauter("cendrelune"), T0).unwrap();
    // 100 kg de téidite, pas de canon : 20 + 10 × 0,1 = 21 % de risque (D599), si les Superviseurs la
    // repèrent pendant l'approche (D844). Ici, on passe.
    let saut = etat.flottes[n].saut.clone().unwrap();
    let atterrissage = flottes::point_d_arrivee(d, "cendrelune", T0, n).unwrap();
    let repere = approche_reperee(
        d,
        "cendrelune",
        atterrissage,
        (saut.arrivee, T0 + n as i64),
        1.0,
    );
    assert_eq!(saut.alerte, repere);
    assert!(!saut.retour);
    assert_eq!(saut.zone, None);
    // D852 : elle se pose au hasard sur la terre ferme d'Aliare, toujours au même point pour ce départ ; un
    // autre départ, ailleurs.
    let aliare = crate::donnees::donnees_de("aliare");
    assert!(trajets::praticable(atterrissage, aliare.terrain(T0)));
    assert_eq!(
        flottes::point_d_arrivee(d, "cendrelune", T0, n),
        Some(atterrissage)
    );
    let points: Vec<_> = (0..20)
        .filter_map(|k| flottes::point_d_arrivee(d, "cendrelune", T0 + k * 3600, n))
        .collect();
    assert!(points
        .iter()
        .all(|&p| trajets::praticable(p, aliare.terrain(T0))));
    assert!(points
        .iter()
        .any(|&p| trajets::distance(p, atterrissage) > 1000.0));
    let risque = if repere { 21.0 } else { 0.0 };
    assert!(
        (saut.risque_pct - risque).abs() < 1e-9,
        "{}",
        saut.risque_pct
    );
    // D844, D326 : chaque point d'arrivée a sa route ; selon les graines, une partie des approches passe.
    let passees = (0..100)
        .filter(|&g| {
            let p = flottes::point_d_arrivee(d, "cendrelune", g * 3600, 0).unwrap();
            !approche_reperee(d, "cendrelune", p, (saut.arrivee, g), 1.0)
        })
        .count();
    assert!(
        (1..100).contains(&passees),
        "{passees} approches passées sur 100"
    );
    // D1174 (Q-K84) : tout en Furtif, les Superviseurs la repèrent aussi, mais très rarement.
    let facteur = d.flottes.saut.furtif_reperage_pct / 100.0;
    assert!(facteur > 0.0 && facteur <= 0.1);
    let furtives = (0..100)
        .filter(|&g| {
            let p = flottes::point_d_arrivee(d, "cendrelune", g * 3600, 0).unwrap();
            !approche_reperee(d, "cendrelune", p, (saut.arrivee, g), facteur)
        })
        .count();
    assert!(
        furtives > passees && furtives >= 90,
        "{furtives} / {passees}"
    );
    etat.flottes[n].saut.as_mut().unwrap().risque_pct = 0.0;
    let duree = saut.arrivee - T0 - d.flottes.saut.charge_s - d.flottes.saut.approche_s;
    assert!((3600..=3 * 3600).contains(&duree), "{duree}");
    // D1152 : le saut et le vol d'approche.
    let brule = (d.flottes.saut.carburant_kg_h * (duree + d.flottes.saut.approche_s) as f64
        / 3600.0)
        .ceil();
    assert_eq!(etat.flottes[n].soute["carburant"], 450.0 - brule);
    // En plein saut : ni vente, ni déplacement, ni déchargement à la base.
    let vendre = Action::VendreEscale { flotte: n };
    assert_eq!(jouer(&mut etat, &vendre, T0 + 60), Err(Refus::PasSurPlace));
    let aller = Action::Deplacer {
        flotte: n,
        x: ici[0] + 50.0,
        y: ici[1],
    };
    assert_eq!(jouer(&mut etat, &aller, T0 + 60), Err(Refus::FlotteEnRoute));
    // En escale : 100 kg à 7,5 TX, le cours baissant à mesure que le stock monte (D287) :
    // 7,5 × 10 t × ln(10,1 / 10) = 746 TX, moins 20 % de taxe ; le carburant reste à bord.
    let tx = etat.tx;
    jouer(&mut etat, &vendre, saut.arrivee).unwrap();
    assert_eq!(etat.tx, tx + 746 - 149);
    assert_eq!(etat.ventes_exotiques.len(), 1);
    assert!(!etat.flottes[n].soute.contains_key("teidite"));
    assert!(etat.flottes[n].soute.contains_key("carburant"));
    assert_eq!(
        jouer(&mut etat, &vendre, saut.arrivee),
        Err(Refus::PasRachete)
    );
    // D600 : en escale, on charge du carburant au cours de la ville.
    let carburant = etat.flottes[n].soute["carburant"];
    let tx = etat.tx;
    let plein = Action::AcheterSurPlace {
        flotte: n,
        objet: "carburant".into(),
        quantite: 10.0,
    };
    jouer(&mut etat, &plein, saut.arrivee).unwrap();
    assert_eq!(etat.flottes[n].soute["carburant"], carburant + 10.0);
    assert!(etat.tx < tx);
    let vue = crate::vue::construire(&etat, saut.arrivee);
    assert!(vue.cours.iter().any(|c| c.ville == "cendrelune"));
    // Le retour : la flotte se pose à la base.
    jouer(&mut etat, &Action::RentrerSaut { flotte: n }, saut.arrivee).unwrap();
    let retour = etat.flottes[n].saut.clone().unwrap();
    assert!(retour.retour);
    temps::avancer(&mut etat, retour.arrivee);
    assert!(etat.flottes[n].saut.is_none());
    assert!(etat.flottes[n].est_a(d, ici));
    // Tout en Furtif : l'alerte seulement si les Superviseurs la repèrent, très rarement (D1174) ; un Buggy seul ne
    // saute pas.
    let mut furtif = Flotte::vide(ici);
    furtif.vaisseaux.push(Vaisseau::d_usine(d, "furtif"));
    furtif.soute.insert("teidite".into(), 10.0);
    furtif.soute.insert("carburant".into(), 800.0);
    etat.flottes[n] = furtif;
    jouer(&mut etat, &sauter("givremont"), retour.arrivee).unwrap();
    let saut = etat.flottes[n].saut.clone().unwrap();
    let p = flottes::point_d_arrivee(d, "givremont", retour.arrivee, n).unwrap();
    let vue_furtif = approche_reperee(
        d,
        "givremont",
        p,
        (saut.arrivee, retour.arrivee + n as i64),
        etat.flottes[n].facteur_reperage(d),
    );
    assert_eq!(saut.alerte, vue_furtif);
    assert_eq!(saut.risque_pct > 0.0, vue_furtif);
    let mut buggy = Flotte::vide(ici);
    buggy.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
    buggy.soute.insert("carburant".into(), 200.0);
    etat.flottes[n] = buggy;
    assert_eq!(
        jouer(&mut etat, &sauter("cendrelune"), retour.arrivee),
        Err(Refus::NeVolePas)
    );
}

/// D599 : à l'approche, les bots interceptent la flotte qui donne l'alerte : soute perdue,
/// retour forcé à la base. Le tirage ne change pas d'une lecture à l'autre.
#[test]
fn l_interception_a_l_approche() {
    let d = donnees();
    let mut etat = base();
    etat.tutoriel = TUTO_LIBRE;
    let ici = etat.position(d);
    let mut flotte = Flotte::vide(ici);
    flotte.vaisseaux.push(Vaisseau::d_usine(d, "chasseur"));
    flotte.soute.insert("teidite".into(), 3000.0);
    flotte.soute.insert("carburant".into(), 1000.0);
    // 3 t : 20 + 30 = 50 % ; 7 t : plafond de 80 %.
    assert!((flotte.risque_interception(d, "aliare") - 50.0).abs() < 1e-9);
    flotte.soute.insert("teidite".into(), 7000.0);
    assert!((flotte.risque_interception(d, "aliare") - 80.0).abs() < 1e-9);
    // Sur sa propre planète, pas d'alerte.
    assert_eq!(flotte.risque_interception(d, "teide"), 0.0);
    flotte.soute.insert("teidite".into(), 1000.0);
    etat.flottes.push(flotte);
    let n = etat.flottes.len() - 1;
    let sauter = Action::Sauter {
        flotte: n,
        ville: "ferrocq".into(),
        zone: None,
    };
    jouer(&mut etat, &sauter, T0).unwrap();
    let saut = etat.flottes[n].saut.clone().unwrap();
    assert_eq!(
        flottes::tirage(saut.depart, &saut.ville, n),
        flottes::tirage(saut.depart, &saut.ville, n)
    );
    etat.flottes[n].saut.as_mut().unwrap().risque_pct = 100.0;
    temps::avancer(&mut etat, saut.arrivee);
    let f = &etat.flottes[n];
    let retour = f.saut.clone().unwrap();
    assert!(retour.retour && f.soute.is_empty());
    let perte = &f.interception.as_ref().unwrap().perte;
    assert_eq!(perte["teidite"], 1000.0);
    assert_eq!(
        jouer(&mut etat, &Action::VendreEscale { flotte: n }, saut.arrivee),
        Err(Refus::PasSurPlace)
    );
    temps::avancer(&mut etat, retour.arrivee);
    assert!(etat.flottes[n].saut.is_none() && etat.flottes[n].est_a(d, ici));
    assert!(etat.flottes[n].interception.is_some());
}

/// D603, D604 : attaquer une ruche, puis réparer les véhicules à la base.
#[test]
fn attaquer_une_ruche_puis_reparer() {
    let d = donnees();
    let mut etat = base();
    etat.tutoriel = TUTO_LIBRE;
    etat.tx = 10_000;
    let ruche = d.carte.ruches[0];
    let mut flotte = Flotte::vide(ruche);
    flotte.soute.insert("munitions_magique".into(), 1_000.0);
    for _ in 0..3 {
        let mut v = Vaisseau::d_usine(d, "buggy");
        v.equipements.push("veh_combat".into());
        v.contenus.insert(
            "veh_combat".into(),
            [(crate::armes::VIEUX_STOCK.to_string(), 2.0)].into(),
        );
        flotte.vaisseaux.push(v);
    }
    etat.flottes.push(flotte);
    let n = etat.flottes.len() - 1;
    let attaquer = |ruche| Action::Attaquer { flotte: n, ruche };
    // Pas à la bonne ruche.
    assert_eq!(jouer(&mut etat, &attaquer(1), T0), Err(Refus::PasSurPlace));
    // D1125 : une couvée demande plusieurs flottes ; trois Buggys seuls ne l'abattent pas.
    let mut seul = etat.clone();
    jouer(&mut seul, &attaquer(0), T0).unwrap();
    assert!(!seul.combats.last().unwrap().ruche_detruite);
    assert_eq!(seul.faits_armes.unwrap().victoires, 0);
    // Déjà presque abattue par d'autres colons (sa santé est partagée, D682), ils l'achèvent.
    etat.couvees.insert(
        0,
        crate::combat::Couvee {
            nee_le: T0,
            sante: 0.01,
            point: None,
            essaim: None,
            gestion: None,
            garde: None,
            tourelles: None,
            detruite: false,
        },
    );
    jouer(&mut etat, &attaquer(0), T0).unwrap();
    let combat = etat.combats.last().unwrap().clone();
    // D1436 : une ruche abattue est une victoire au dossier.
    assert_eq!(etat.faits_armes.unwrap().victoires, 1);
    assert!(
        combat.ruche_detruite,
        "3 véhicules armés achèvent une ruche entamée"
    );
    assert_eq!(etat.ruches_detruites.get(&0), Some(&T0));
    assert_eq!(
        jouer(&mut etat, &attaquer(0), T0 + 60),
        Err(Refus::RucheDetruite)
    );
    let degats: f64 = etat.flottes[n].vaisseaux.iter().map(|v| v.degats_pct).sum();
    assert!(degats > 0.0);
    // Réparer : seulement à la base, 3 TX par point.
    let reparer = Action::ReparerVehicules { flotte: n };
    assert_eq!(jouer(&mut etat, &reparer, T0), Err(Refus::PasSurPlace));
    etat.flottes[n].position = etat.position(d);
    let avant = etat.tx;
    jouer(&mut etat, &reparer, T0).unwrap();
    assert_eq!(avant - etat.tx, (degats * 3.0 - 1e-9).ceil() as i64);
    assert!(etat.flottes[n]
        .vaisseaux
        .iter()
        .all(|v| v.degats_pct == 0.0));
    assert_eq!(jouer(&mut etat, &reparer, T0), Err(Refus::RienAReparer));
    // Une flotte sans arme ne se bat pas.
    etat.flottes.push(Flotte::vide(d.carte.ruches[1]));
    let m = etat.flottes.len() - 1;
    etat.flottes[m]
        .vaisseaux
        .push(Vaisseau::d_usine(d, "buggy"));
    assert_eq!(
        jouer(
            &mut etat,
            &Action::Attaquer {
                flotte: m,
                ruche: 1
            },
            T0
        ),
        Err(Refus::SansArme)
    );
}

/// D861, D862 : une flotte part ravitailler un bastion elle-même, livre en arrivant (dans la limite du dépôt) ;
/// une autre passe par le Superviseur le plus proche, paie l'acheminement, et le convoi emporte sa soute.
#[test]
fn aller_ravitailler_un_bastion() {
    use crate::front::Voie;
    let d = donnees();
    let mut etat = base();
    etat.tutoriel = TUTO_LIBRE;
    let ici = etat.position(d);
    let mut proches: Vec<usize> = (0..d.carte.bastions.len()).collect();
    proches.sort_by(|&a, &b| {
        crate::trajets::distance(d.carte.bastions[a].point, ici)
            .total_cmp(&crate::trajets::distance(d.carte.bastions[b].point, ici))
    });
    for _ in 0..2 {
        let mut flotte = Flotte::vide(ici);
        flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        flotte.soute.insert("munitions_normale".into(), 1830.0);
        flotte.soute.insert("carburant".into(), 465.0);
        etat.flottes.push(flotte);
    }
    let n = etat.flottes.len() - 2;
    let vide = Flotte::vide(ici);
    etat.flottes.push(vide);
    assert_eq!(
        jouer(
            &mut etat,
            &Action::AllerRavitailler {
                flotte: n + 2,
                bastion: proches[0],
                voie: Voie::Moi
            },
            T0
        ),
        Err(Refus::EmplacementVide)
    );
    let moi = Action::AllerRavitailler {
        flotte: n,
        bastion: proches[0],
        voie: Voie::Moi,
    };
    jouer(&mut etat, &moi, T0).unwrap();
    let arrivee = etat.flottes[n].trajet.as_ref().unwrap().arrivee;
    etat.arriver(d, arrivee + 30);
    let l = etat
        .livraisons_bastions
        .last()
        .expect("livré à l'arrivée")
        .clone();
    // Le dépôt part à 60 % : il reste 1600 kg de place en munitions, 800 en carburant.
    assert_eq!(
        (l.bastion, l.voie, l.arrivee),
        (proches[0], Voie::Moi, arrivee)
    );
    // D976 : la flotte a brûlé un peu du carburant de sa soute en route ; D1436 : elle garde celui de son retour.
    assert_eq!(l.munitions_kg, 1600.0);
    assert!(
        l.carburant_kg > 259.0 && l.carburant_kg < 260.0,
        "{}",
        l.carburant_kg
    );
    // La moitié de la valeur : 1600 × 0,6 / 2 + 259,4 × 0,3 / 2.
    assert_eq!((l.prime_tx, l.civisme, l.acheminement_tx), (518, 11, 0));
    assert_eq!(etat.flottes[n].soute.get("munitions_normale"), Some(&230.0));
    assert_eq!(
        etat.flottes[n].soute.get("carburant").copied(),
        Some(d.front.reserve_retour_kg)
    );
    // Sur place, le dépôt est plein en munitions et il ne reste que le carburant du retour.
    assert_eq!(
        jouer(
            &mut etat,
            &Action::RavitaillerBastion {
                flotte: n,
                bastion: proches[0]
            },
            arrivee + 60
        ),
        Err(Refus::DepotPlein)
    );
    // Par le Superviseur : le lot va de Superviseur en Superviseur (D864) ; D1173 : la Capitale paie l'acheminement.
    let confort = Action::AllerRavitailler {
        flotte: n + 1,
        bastion: proches[1],
        voie: Voie::Superviseur,
    };
    jouer(&mut etat, &confort, T0).unwrap();
    let arrivee = etat.flottes[n + 1].trajet.as_ref().unwrap().arrivee;
    let tx = etat.tx;
    etat.arriver(d, arrivee + 30);
    let l = etat.livraisons_bastions.last().unwrap().clone();
    assert_eq!((l.bastion, l.voie), (proches[1], Voie::Superviseur));
    assert!(l.arrivee > arrivee);
    assert!(l.superviseur.is_some());
    assert_eq!((l.prime_tx, l.civisme), (518, 11));
    assert!(l.acheminement_tx > 0);
    assert_eq!(etat.tx, tx);
    assert_eq!(
        crate::front::part_capitale(&d.front, l.acheminement_tx),
        l.acheminement_tx
    );
}

/// D1127 : une flotte armée à la Capitale infestée se bat contre la horde en soutien sur elle ; ailleurs, refusé.
#[test]
fn desinfecter_une_structure() {
    let d = donnees();
    let mut etat = base();
    etat.tutoriel = TUTO_LIBRE;
    let lieu = crate::superviseurs::structures(d)
        .into_iter()
        .find(|(id, _)| id == crate::superviseurs::CAPITALE)
        .unwrap()
        .1;
    let mut flotte = Flotte::vide(lieu);
    for _ in 0..6 {
        let mut v = Vaisseau::d_usine(d, "buggy");
        v.contenus
            .get_mut("veh_poste")
            .unwrap()
            .insert("androide_1".into(), 1.0);
        v.contenus
            .get_mut("veh_generateur")
            .unwrap()
            .insert("cellule_energie".into(), 3.0);
        v.equipements.push("veh_combat".into());
        v.contenus.insert(
            "veh_combat".into(),
            [(crate::armes::objet("percante", 2), 2.0)].into(),
        );
        flotte.vaisseaux.push(v);
    }
    crate::combat::armer_essai(d, &mut flotte);
    etat.flottes.push(flotte);
    let n = etat.flottes.len() - 1;
    let id = crate::superviseurs::CAPITALE;
    // Pas sur place : refusé.
    let mut ailleurs = etat.clone();
    ailleurs.flottes[n].position = d.carte.bastions[0].point;
    assert_eq!(
        crate::superviseurs::desinfecter(d, &mut ailleurs, n, id, T0, 100.0),
        Err(Refus::PasSurPlace)
    );
    // Sur place : un vrai combat ; la flotte en garde les dégâts, et le journal le dit.
    let (enleve, gagne) = crate::superviseurs::desinfecter(d, &mut etat, n, id, T0, 100.0).unwrap();
    assert!(etat.flottes[n].vaisseaux.iter().any(|v| v.degats_pct > 0.0));
    // D1181 : elle enlève une part de l'infection ; tout, si elle gagne.
    assert!(enleve > 0.0 && enleve <= 100.0, "{enleve}");
    assert_eq!(gagne, (enleve - 100.0).abs() < 1e-9);
    assert!(etat.journal.iter().any(|m| matches!(
        &m.quoi,
        crate::journal::Evenement::Desinfection { structure, manque, .. }
            if structure == id && *manque == !gagne
    )));
}

/// D862 : un bastion infecté se nettoie avec une flotte armée assez forte ; un bastion sain, non. D1113 : un vrai
/// combat contre l'infection ; perdu, la flotte garde ses dégâts et le journal le dit.
#[test]
fn nettoyer_un_bastion_infecte() {
    let d = donnees();
    let mut etat = base();
    etat.tutoriel = TUTO_LIBRE;
    let lieu = d.carte.bastions[0].point;
    let mut flotte = Flotte::vide(lieu);
    for _ in 0..3 {
        let mut v = Vaisseau::d_usine(d, "buggy");
        v.contenus
            .get_mut("veh_poste")
            .unwrap()
            .insert("androide_1".into(), 1.0);
        v.contenus
            .get_mut("veh_generateur")
            .unwrap()
            .insert("cellule_energie".into(), 3.0);
        v.equipements.push("veh_combat".into());
        v.contenus.insert(
            "veh_combat".into(),
            [(crate::armes::objet("percante", 2), 2.0)].into(),
        );
        flotte.vaisseaux.push(v);
    }
    crate::combat::armer_essai(d, &mut flotte);
    etat.flottes.push(flotte);
    let n = etat.flottes.len() - 1;
    let nettoyer = Action::NettoyerBastion {
        flotte: n,
        bastion: 0,
    };
    assert_eq!(jouer(&mut etat, &nettoyer, T0), Err(Refus::BastionSain));
    let mut tombe = crate::front::EtatBastion::neuf(&d.front, T0);
    crate::front::subir(&mut tombe, 200.0, T0);
    etat.bastions.insert(0, tombe);
    // Un Buggy armé, déjà bien abîmé, ne fait pas le poids contre l'infection : le combat est perdu, ses dégâts gardés.
    let mut seul = etat.clone();
    seul.flottes[n].vaisseaux.truncate(1);
    seul.flottes[n].vaisseaux[0].degats_pct = 90.0;
    jouer(&mut seul, &nettoyer, T0 + 10).unwrap();
    assert!(!seul.livraisons_bastions.iter().any(|l| l.nettoyage));
    assert!(seul.flottes[n]
        .vaisseaux
        .iter()
        .all(|v| v.degats_pct > 90.0));
    assert!(seul.journal.iter().any(|m| matches!(
        m.quoi,
        crate::journal::Evenement::Nettoyage { manque: true, .. }
    )));
    // Six la nettoient.
    let renfort = etat.flottes[n].vaisseaux.clone();
    etat.flottes[n].vaisseaux.extend(renfort);
    jouer(&mut etat, &nettoyer, T0 + 10).unwrap();
    let l = etat.livraisons_bastions.last().unwrap();
    assert!(l.nettoyage);
    assert_eq!(l.civisme, d.front.nettoyage_civisme);
    assert!(etat.flottes[n].vaisseaux.iter().any(|v| v.degats_pct > 0.0));
    // Nettoyé : il n'y a plus rien à nettoyer, il attend ses plaques.
    assert_eq!(
        jouer(&mut etat, &nettoyer, T0 + 20),
        Err(Refus::BastionSain)
    );
}

/// D606 : envoyer une flotte attaquer une ruche ; le combat a lieu à l'arrivée.
#[test]
fn aller_attaquer_une_ruche() {
    let d = donnees();
    let mut etat = base();
    etat.tutoriel = TUTO_LIBRE;
    let mut flotte = Flotte::vide(etat.position(d));
    // D1129 : à sec, une flotte ne part pas (D1796 : un demi-kilo par km et par véhicule).
    flotte.soute.insert("carburant".into(), 1_000.0);
    for _ in 0..3 {
        let mut v = Vaisseau::d_usine(d, "buggy");
        // Un androïde de plus au poste de bord : de quoi piloter les tourelles.
        v.contenus
            .get_mut("veh_poste")
            .unwrap()
            .insert("androide_1".into(), 1.0);
        // Et une cellule d'énergie de plus pour les alimenter.
        v.contenus
            .get_mut("veh_generateur")
            .unwrap()
            .insert("cellule_energie".into(), 3.0);
        v.equipements.push("veh_combat".into());
        v.contenus.insert(
            "veh_combat".into(),
            [(crate::armes::VIEUX_STOCK.to_string(), 2.0)].into(),
        );
        flotte.vaisseaux.push(v);
    }
    crate::combat::armer_essai(d, &mut flotte);
    etat.flottes.push(flotte);
    let n = etat.flottes.len() - 1;
    let aller = Action::AllerAttaquer {
        flotte: n,
        ruche: 0,
    };
    jouer(&mut etat, &aller, T0).unwrap();
    let arrivee = etat.flottes[n].trajet.as_ref().unwrap().arrivee;
    assert_eq!(etat.flottes[n].trajet.as_ref().unwrap().attaque, Some(0));
    // En route : pas encore de combat.
    etat.arriver(d, arrivee - 1);
    assert!(etat.combats.is_empty());
    etat.arriver(d, arrivee + 30);
    let combat = etat
        .combats
        .last()
        .expect("le combat a eu lieu à l'arrivée");
    assert_eq!(
        (combat.instant, combat.ruche, combat.flotte),
        (arrivee, 0, n)
    );
    // Le Canal Radio le raconte, à l'heure du combat (D610) ; les badges gagnés viennent après (D1748).
    let badge = |m: &&crate::journal::Message| {
        !matches!(m.quoi, crate::journal::Evenement::HautFait { .. })
    };
    let raconte = etat.journal.iter().rev().find(badge).unwrap();
    assert_eq!(raconte.instant, arrivee);
    assert!(matches!(
        raconte.quoi,
        crate::journal::Evenement::Combat { ruche: 0, .. }
    ));
    assert!(etat.flottes[n].trajet.is_none());
    // Ruche détruite : on ne peut plus y aller l'attaquer avant qu'elle repousse.
    if combat.ruche_detruite {
        assert_eq!(
            jouer(&mut etat, &aller, arrivee + 60),
            Err(Refus::RucheDetruite)
        );
    }
}

/// D601 : acheter l'aliarium en escale, le rapporter, peut-être repéré par les Superviseurs.
#[test]
fn la_contrebande_au_retour() {
    let d = donnees();
    let mut etat = base();
    etat.tutoriel = TUTO_LIBRE;
    etat.tx = 10_000;
    let ici = etat.position(d);
    // Elle part de Port-Sélène : sur Teide, pas de téidite à acheter.
    let mut flotte = Flotte::vide(d.carte.villes["port_selene"]);
    flotte.vaisseaux.push(Vaisseau::d_usine(d, "chasseur"));
    flotte.soute.insert("carburant".into(), 1000.0);
    etat.flottes.push(flotte);
    let n = etat.flottes.len() - 1;
    let acheter = |objet: &str| Action::AcheterSurPlace {
        flotte: n,
        objet: objet.into(),
        quantite: 40.0,
    };
    // Sur Teide, pas d'exotique à acheter : seulement en escale, chez sa planète.
    assert_eq!(
        jouer(&mut etat, &acheter("teidite"), T0),
        Err(Refus::PasEnVente)
    );
    let sauter = Action::Sauter {
        flotte: n,
        ville: "ferrocq".into(),
        zone: None,
    };
    jouer(&mut etat, &sauter, T0).unwrap();
    let aller = etat.flottes[n].saut.clone().unwrap();
    temps::avancer(&mut etat, aller.arrivee);
    let avant = etat.tx;
    jouer(&mut etat, &acheter("aliarium"), aller.arrivee).unwrap();
    assert_eq!(avant - etat.tx, 100);
    assert_eq!(
        jouer(&mut etat, &acheter("celeanium"), aller.arrivee),
        Err(Refus::PasEnVente)
    );
    jouer(&mut etat, &Action::RentrerSaut { flotte: n }, aller.arrivee).unwrap();
    let retour = etat.flottes[n].saut.clone().unwrap();
    temps::avancer(&mut etat, retour.arrivee);
    let f = &etat.flottes[n];
    assert!(f.saut.is_none() && f.est_a(d, ici));
    assert_eq!(f.soute["aliarium"], 40.0);
    // Sur Teide, le Sellr la rachète au prix d'ailleurs (D287) ; pas sa propre téidite.
    assert_eq!(d.rachat_etranger("sellr", "aliarium"), Some(7.5));
    assert_eq!(d.rachat_etranger("orebay", "teidite"), None);
    // D1128, D1788 : CoyoTech, qui vend les pompes et les chaudières, ne les reprend pas.
    assert_eq!(d.rachat("pompe_1", "coyotech"), None);
    assert_eq!(d.rachat("chaudiere_1", "coyotech"), None);
    // Vendu sans cours du jour, au stock de la Métropole (D287) : 7,5 × 10 t × ln(10,04 / 10) = 299 TX bruts.
    etat.ajouter("aliarium", 40.0);
    let vente = Action::Vendre {
        compagnie: "sellr".into(),
        objet: "aliarium".into(),
        quantite: 40.0,
    };
    let avant = etat.ventes_tx;
    jouer(&mut etat, &vente, retour.arrivee).unwrap();
    assert_eq!(etat.commandes.last().unwrap().brut_tx, 299);
    // D801 : le volume des ventes, pour le classement des Traders.
    assert!((etat.ventes_tx - avant - 299.0).abs() < 1e-9);
}

/// D540, D1530 : pas de surcadence pendant la prise en main ; elle s'ouvre avec le jeu libre.
#[test]
fn pas_de_surcadence_pendant_la_prise_en_main() {
    let mut etat = base();
    let regler = |charge_pct| Action::ReglerPuissance {
        mode: Mode::Manuel,
        charge_pct,
    };
    etat.tutoriel = TUTO_REGLER_CHARGE;
    assert_eq!(
        jouer(&mut etat, &regler(105), T0),
        Err(Refus::DemandeInvalide)
    );
    etat.tutoriel = TUTO_LIBRE;
    jouer(&mut etat, &regler(105), T0).unwrap();
}

#[test]
fn regulateur_et_mode_auto() {
    let mut etat = base();
    etat.ajouter("regulateur", 1.0);
    jouer(
        &mut etat,
        &Action::PoserOutil {
            emplacement: 0,
            outil: Outil::Regulateur,
        },
        T0,
    )
    .unwrap();
    jouer(
        &mut etat,
        &Action::ReglerPuissance {
            mode: Mode::Auto,
            charge_pct: 100,
        },
        T0,
    )
    .unwrap();
    assert_eq!(etat.centrale.mode, Mode::Auto);
    // Retirer le Régulateur ramène en MANUEL, à la charge du moment (D911 : la ligne Gen I couvre la base
    // neuve à mi-charge).
    jouer(&mut etat, &Action::RetirerOutil { emplacement: 0 }, T0 + 10).unwrap();
    assert_eq!(etat.centrale.mode, Mode::Manuel);
    assert!(etat.centrale.charge_pct < 100);
    assert_eq!(etat.stock("regulateur"), 1.0);
}

#[test]
fn combustible_entre_entrepot_et_centrale() {
    let mut etat = base();
    // Stock déjà plein : on peut dépasser jusqu'à 130 %, pas plus.
    let cap = crate::donnees::donnees()
        .centrale
        .capacite_stock_kg(etat.niveau(IdBatiment::Centrale));
    etat.centrale.stock.insert(Combustible::Charbon, cap);
    etat.ajouter("charbon", 0.5 * cap);
    jouer(
        &mut etat,
        &Action::AjouterCombustible {
            combustible: Combustible::Charbon,
            kg: 0.5 * cap,
        },
        T0,
    )
    .unwrap();
    assert!((etat.centrale.stock_de(Combustible::Charbon) - 1.3 * cap).abs() < 1e-6);
    assert!((etat.stock("charbon") - 0.2 * cap).abs() < 1e-6);
    assert_eq!(
        jouer(
            &mut etat,
            &Action::AjouterCombustible {
                combustible: Combustible::Charbon,
                kg: 1.0
            },
            T0
        ),
        Err(Refus::StockPlein)
    );
    jouer(
        &mut etat,
        &Action::RetirerCombustible {
            combustible: Combustible::Charbon,
        },
        T0,
    )
    .unwrap();
    assert!((etat.stock("charbon") - 1.5 * cap).abs() < 1e-6);
}

/// D1307 : le carburant acheté arrive à la Cuve, pas à la Centrale.
#[test]
fn le_carburant_commande_arrive_a_la_cuve() {
    let d = &prix_de_base();
    let mut etat = base();
    etat.tx = 100_000;
    etat.centrale.stock.clear();
    let achat = Action::Acheter {
        objet: "carburant".into(),
        quantite: 100.0,
        ville: None,
    };
    jouer_avec(d, &mut etat, &achat, T0).unwrap();
    let arrivee = etat.commandes[0].arrivee;
    temps::avancer(&mut etat, arrivee + 1);
    assert!(etat.commandes.is_empty());
    assert!(
        (etat.stock("carburant") - 100.0).abs() < 1e-6,
        "{:?}",
        etat.entrepot
    );
    assert_eq!(etat.centrale.stock_de(Combustible::Carburant), 0.0);
}

#[test]
fn acheter_et_vendre() {
    let d = &prix_de_base();
    let jouer = |etat: &mut EtatBase, action: &Action, t: i64| jouer_avec(d, etat, action, t);
    let mut etat = base();
    jouer(
        &mut etat,
        &Action::Acheter {
            objet: "robx_1".into(),
            quantite: 2.0,
            ville: None,
        },
        T0,
    )
    .unwrap();
    assert_eq!(etat.tx, 5000 - 800);
    // D553 : l'achat arrive par cargo, depuis la Métropole favorite ; il occupe un Quai.
    assert_eq!(etat.stock("robx_1"), 0.0);
    assert!(etat.commandes[0].achat);
    assert_eq!(etat.commandes[0].compagnie, "coop_miniere");
    assert_eq!(etat.commandes[0].arrivee - T0, 90);
    let encore = Action::Acheter {
        objet: "robx_1".into(),
        quantite: 1.0,
        ville: None,
    };
    assert_eq!(jouer(&mut etat, &encore, T0 + 10), Err(Refus::QuaisOccupes));
    temps::avancer(&mut etat, T0 + 90);
    assert_eq!(etat.stock("robx_1"), 2.0);
    assert!(etat.commandes.is_empty());
    etat.ajouter("minerai_charge", 50.0);
    assert_eq!(
        jouer(
            &mut etat,
            &Action::Acheter {
                objet: "robx_1".into(),
                quantite: 1.5,
                ville: None,
            },
            T0
        ),
        Err(Refus::QuantiteInvalide)
    );
    assert_eq!(
        jouer(
            &mut etat,
            &Action::Acheter {
                objet: "ferrite".into(),
                quantite: 10.0,
                ville: None,
            },
            T0
        ),
        Err(Refus::PasEnVente)
    );
    // Une heure plus tard, la Raffinerie en a sorti 20 kg de téidite (40 %, D282), rachetés 1,5 TX le kg (D286).
    // On vide d'abord son stockage vers l'Entrepôt (D572).
    jouer(
        &mut etat,
        &Action::Vider {
            batiment: IdBatiment::Raffinerie,
            partie: None,
            objet: None,
        },
        T0 + 3600,
    )
    .unwrap();
    jouer(
        &mut etat,
        &Action::Vendre {
            objet: "teidite".into(),
            compagnie: "sellr".into(),
            quantite: 20.0,
        },
        T0 + 3600,
    )
    .unwrap();
    // Le cargo de Sellr est en route : 30 TX bruts, 6 de taxe (20 %), 20 de course : 4 nets.
    assert_eq!(etat.tx, 5000 - 800);
    assert_eq!(etat.commandes.len(), 1);
    assert_eq!(etat.commandes[0].brut_tx, 30);
    assert_eq!(etat.commandes[0].taxe_tx, 6);
    assert_eq!(etat.commandes[0].net_tx, 4);
    assert_eq!(
        jouer(
            &mut etat,
            &Action::Vendre {
                objet: "teidite".into(),
                compagnie: "sellr".into(),
                quantite: 1.0
            },
            T0 + 3600
        ),
        Err(Refus::ObjetAbsent)
    );
    // Chaque Métropole a son cours, sa course et son trajet (D539).
    let vendre = |compagnie: &str| Action::Vendre {
        objet: "minerai_brut".into(),
        compagnie: compagnie.into(),
        quantite: 1000.0,
    };
    for (compagnie, brut, course, trajet) in [
        ("sellr", 500, 20, 90),
        ("orebay", 520, 25, 300),
        ("cashcaillou", 550, 30, 480),
    ] {
        let mut essai = base();
        essai.ajouter("minerai_brut", 1000.0);
        jouer(&mut essai, &vendre(compagnie), T0).unwrap();
        let c = &essai.commandes[0];
        assert_eq!((c.brut_tx, c.course_tx), (brut, course));
        assert_eq!(c.arrivee - c.depart, trajet);
    }
    assert_eq!(
        jouer(&mut etat, &vendre("total"), T0 + 3600),
        Err(Refus::PasRachete)
    );
    // Et une seule s'ouvre d'un clic.
    let favorite = |ville: &str| Action::ChoisirMetropole {
        ville: ville.into(),
    };
    jouer(&mut etat, &favorite("hautbourg"), T0 + 3600).unwrap();
    assert_eq!(etat.metropole, "hautbourg");
    assert_eq!(
        jouer(&mut etat, &favorite("paris"), T0 + 3600),
        Err(Refus::DemandeInvalide)
    );
}

/// D553 : un combustible acheté arrive par cargo, avec sa livraison. D1435 : il va à l'Entrepôt, jamais droit dans
/// la Centrale, même si elle a de la place.
#[test]
fn un_combustible_achete_arrive_a_l_entrepot() {
    let d = &prix_de_base();
    let jouer = |etat: &mut EtatBase, action: &Action, t: i64| jouer_avec(d, etat, action, t);
    let mut etat = base();
    // D1311 : la Centrale a 800 kg de place.
    etat.centrale.stock.insert(
        Combustible::Charbon,
        d.centrale.capacite_stock_kg(0) - 800.0,
    );
    let acheter = |quantite| Action::Acheter {
        objet: "charbon".into(),
        quantite,
        ville: None,
    };
    jouer(&mut etat, &acheter(1000.0), T0).unwrap();
    // 100 TX de charbon, 15 de livraison.
    assert_eq!(etat.tx, 5000 - 115);
    assert_eq!(
        (etat.commandes[0].brut_tx, etat.commandes[0].course_tx),
        (100, 15)
    );
    assert_eq!(etat.stock("charbon"), 0.0);
    let avant = etat.centrale.stock_total_kg();
    temps::avancer(&mut etat, T0 + 90);
    assert!(etat.centrale.stock_total_kg() <= avant);
    assert_eq!(etat.stock("charbon"), 1000.0);
    // Acheté à Val-Nadir : le cargo en vient, il met 8 minutes.
    let mut loin = base();
    let achat = Action::Acheter {
        objet: "charbon".into(),
        quantite: 100.0,
        ville: Some("val_nadir".into()),
    };
    jouer(&mut loin, &achat, T0).unwrap();
    assert_eq!(loin.commandes[0].arrivee - T0, 480);
    // La place des achats en route est gardée à l'Entrepôt.
    let mut plein = base();
    let limite = d.production.entrepot.capacite_kg(0) * 1.3;
    plein.ajouter("minerai_brut", limite - plein.poids_entrepot_kg(d) - 500.0);
    plein.batiments.get_mut(&IdBatiment::Quai).unwrap().niveau = 1;
    jouer(&mut plein, &acheter(400.0), T0).unwrap();
    assert_eq!(
        jouer(&mut plein, &acheter(400.0), T0),
        Err(Refus::EntrepotPlein)
    );
}

/// D554 : un contrat avec un acheteur supprime la course de ses cargos pendant 7 jours ;
/// le prolonger ajoute 7 jours à la fin.
#[test]
fn un_contrat_supprime_la_course() {
    let d = &prix_de_base();
    let jouer = |etat: &mut EtatBase, action: &Action, t: i64| jouer_avec(d, etat, action, t);
    let mut etat = base();
    etat.ajouter("minerai_brut", 3000.0);
    let vendre = |quantite| Action::Vendre {
        objet: "minerai_brut".into(),
        compagnie: "sellr".into(),
        quantite,
    };
    let contrat = |compagnie: &str| Action::SouscrireContrat {
        compagnie: compagnie.into(),
    };
    assert_eq!(
        jouer(&mut etat, &contrat("agency"), T0),
        Err(Refus::DemandeInvalide)
    );
    // D1435 : les contrats s'ouvrent au grade Major ; celui qui court se renouvelle sans.
    assert_eq!(
        jouer(&mut etat, &contrat("sellr"), T0),
        Err(Refus::GradeRequis)
    );
    let recrue = etat.batiments.clone();
    for b in etat.batiments.values_mut() {
        b.niveau = b.niveau.max(6);
    }
    assert_eq!(crate::vue::grade(&etat), crate::vue::Grade::Major);
    jouer(&mut etat, &contrat("sellr"), T0).unwrap();
    etat.batiments = recrue;
    assert_eq!(etat.tx, 5000 - 150);
    assert!(etat.contrat_actif("sellr", T0));
    jouer(&mut etat, &vendre(1000.0), T0).unwrap();
    assert_eq!(etat.commandes[0].course_tx, 0);
    assert_eq!(etat.commandes[0].net_tx, 400);
    // D1191 : il ne se prolonge qu'à l'approche de sa fin.
    assert_eq!(
        jouer(&mut etat, &contrat("sellr"), T0 + 100),
        Err(Refus::RenouvellementTropTot)
    );
    jouer(&mut etat, &contrat("sellr"), T0 + 6 * 86_400).unwrap();
    assert_eq!(etat.contrats["sellr"], T0 + 14 * 86_400);
    // À la fin du contrat, la course revient.
    let apres = T0 + 14 * 86_400;
    jouer(&mut etat, &vendre(1000.0), apres).unwrap();
    assert_eq!(etat.commandes.last().unwrap().course_tx, 20);
    let mut pauvre = base();
    pauvre.tx = 100;
    for b in pauvre.batiments.values_mut() {
        b.niveau = b.niveau.max(6);
    }
    assert_eq!(
        jouer(&mut pauvre, &contrat("cashcaillou"), T0),
        Err(Refus::TxInsuffisants)
    );
}

/// D584 : on adhère à une ligue en jeu libre ; les cadeaux une fois par compte et par ligue ; on
/// ne change qu'une fois tous les 7 jours. Un Trader paie moins de course, un Worker fabrique plus vite.
#[test]
fn les_ligues() {
    let d = donnees();
    let rejoindre = |ligue| Action::RejoindreLigue { ligue };
    let mut etat = base();
    // D614 : pas avant la moitié du jeu.
    assert_eq!(
        jouer(&mut etat, &rejoindre(Ligue::Trader), T0),
        Err(Refus::LiguePasEncore)
    );
    let mi_jeu = |e: &mut EtatBase| {
        e.batiments
            .get_mut(&IdBatiment::Commandement)
            .unwrap()
            .niveau = d.ligues.niveau_commandement
    };
    mi_jeu(&mut etat);
    let cargos = etat.stock("cargo");
    jouer(&mut etat, &rejoindre(Ligue::Trader), T0).unwrap();
    assert_eq!(etat.ligue, Some(Ligue::Trader));
    assert_eq!(etat.stock("cargo"), cargos + 1.0);
    assert_eq!(
        jouer(&mut etat, &rejoindre(Ligue::Trader), T0),
        Err(Refus::DemandeInvalide)
    );
    assert_eq!(
        jouer(&mut etat, &rejoindre(Ligue::Worker), T0 + 86_400),
        Err(Refus::LigueTropTot)
    );
    // Un Trader : la course de Sellr (20 TX) baisse de 15 %.
    etat.ajouter("minerai_brut", 1000.0);
    let vendre = Action::Vendre {
        objet: "minerai_brut".into(),
        compagnie: "sellr".into(),
        quantite: 1000.0,
    };
    jouer(&mut etat, &vendre, T0).unwrap();
    assert_eq!(etat.commandes[0].course_tx, 17);
    // Sept jours plus tard : Worker, deux ROBX v2, et des machines plus rapides.
    let robots = etat.stock("robx_2");
    let avant = bilan::calculer_avec(d, &etat).machines[&IdBatiment::Fonderie].capacite_h;
    let semaine = T0 + 7 * 86_400;
    jouer(&mut etat, &rejoindre(Ligue::Worker), semaine).unwrap();
    assert_eq!(etat.stock("robx_2"), robots + 2.0);
    let apres = bilan::calculer_avec(d, &etat).machines[&IdBatiment::Fonderie].capacite_h;
    assert!(
        avant > 0.0 && (apres / avant - 1.1).abs() < 1e-9,
        "{avant} {apres}"
    );
    // Revenir chez les Traders : pas un second Cargo.
    let cargos = etat.stock("cargo");
    jouer(&mut etat, &rejoindre(Ligue::Trader), semaine + 7 * 86_400).unwrap();
    assert_eq!(etat.stock("cargo"), cargos);
    // Pas de ligue pendant la prise en main.
    let mut debut = base();
    debut.tutoriel = TUTO_VENDRE_MINERAI;
    assert!(jouer(&mut debut, &rejoindre(Ligue::Raider), T0).is_err());
    assert_eq!(debut.ligue, None);
    // D593, D1815 : un Raider et un Support reçoivent chacun un Chasseur, un Logistic un Ravitailleur, une seule fois.
    let mut raider = base();
    mi_jeu(&mut raider);
    let chasseurs = raider.stock("chasseur");
    jouer(&mut raider, &rejoindre(Ligue::Raider), T0).unwrap();
    assert_eq!(raider.stock("chasseur"), chasseurs + 1.0);
    jouer(&mut raider, &rejoindre(Ligue::Support), semaine).unwrap();
    assert_eq!(raider.stock("chasseur"), chasseurs + 2.0);
    let ravitailleurs = raider.stock("ravitailleur");
    jouer(
        &mut raider,
        &rejoindre(Ligue::Logistic),
        semaine + 7 * 86_400,
    )
    .unwrap();
    assert_eq!(raider.stock("ravitailleur"), ravitailleurs + 1.0);
    jouer(
        &mut raider,
        &rejoindre(Ligue::Raider),
        semaine + 14 * 86_400,
    )
    .unwrap();
    assert_eq!(raider.stock("chasseur"), chasseurs + 2.0);
}

/// Les données du jeu sans cours du jour ni taxe sur les combustibles : les prix de base (D582).
fn prix_de_base() -> Donnees {
    let mut d = donnees().clone();
    d.metropole.cours.amplitude_pct = 0.0;
    d.metropole.regles.taxe_combustible_pct = 0;
    d
}

/// D582 : chaque Métropole a son cours du jour pour les combustibles et les matières premières ;
/// il glisse doucement, reste dans l'amplitude, et vaut 1 pendant la prise en main. Les
/// combustibles achetés aux enseignes paient la taxe de l'Imperium, livrés ou non.
#[test]
fn le_cours_du_jour_et_la_taxe_carburant() {
    let d = donnees();
    let amplitude = d.metropole.cours.amplitude_pct / 100.0;
    let mut ecarts = 0;
    for ville in &d.metropole.villes {
        for heure in 0..200 {
            let t = T0 + heure * 3600;
            let c = d.cours(&ville.id, "carburant", t);
            assert!((c - 1.0).abs() <= amplitude + 1e-9, "{c}");
            // Pas de saut : une minute plus tard, presque le même cours.
            assert!((d.cours(&ville.id, "carburant", t + 60) - c).abs() <= 0.002);
            if (c - d.cours("port_selene", "carburant", t)).abs() > 0.01 {
                ecarts += 1;
            }
        }
    }
    // Les villes n'ont pas le même cours : de quoi acheter ici et revendre là.
    assert!(ecarts > 100, "{ecarts}");
    assert_ne!(
        d.cours("port_selene", "charbon", T0),
        d.cours("port_selene", "charbon", T0 + 86_400)
    );
    // Ce qui n'est pas une matière première garde son prix.
    assert_eq!(d.cours("port_selene", "pompe_1", T0), 1.0);

    // Du charbon acheté livré à Hautbourg : cours de la ville, taxe, livraison.
    let mut etat = base();
    let regles = &d.metropole.regles;
    jouer(
        &mut etat,
        &Action::Acheter {
            objet: "charbon".into(),
            quantite: 1000.0,
            ville: Some("hautbourg".into()),
        },
        T0,
    )
    .unwrap();
    let montant = prix_achat(1000.0, 0.1 * d.cours("hautbourg", "charbon", T0));
    let taxe = montant * regles.taxe_combustible_pct / 100;
    assert!(taxe > 0);
    let c = &etat.commandes[0];
    assert_eq!(
        (c.brut_tx, c.taxe_tx, c.course_tx),
        (montant, taxe, regles.livraison_tx)
    );
    assert_eq!(etat.tx, 5000 - montant - taxe - regles.livraison_tx);
    // Le minerai vendu à Sellr : au cours de Port-Sélène.
    let mut vente = base();
    vente.ajouter("minerai_brut", 1000.0);
    jouer(
        &mut vente,
        &Action::Vendre {
            objet: "minerai_brut".into(),
            compagnie: "sellr".into(),
            quantite: 1000.0,
        },
        T0,
    )
    .unwrap();
    let attendu = (1000.0 * (0.5 * d.cours("port_selene", "minerai_brut", T0)) + 1e-9).floor();
    assert_eq!(vente.commandes[0].brut_tx, attendu as i64);
    // La vue donne les cours de chaque ville, et rien pendant la prise en main.
    let vue = crate::vue::construire(&etat, T0);
    assert!(vue
        .cours
        .iter()
        .any(|c| c.ville == "val_nadir" && c.objet == "carburant"));
    let mut debut = base();
    debut.tutoriel = TUTO_VENDRE_MINERAI;
    assert_eq!(
        cours_du_jour(d, &debut, "port_selene", "carburant", T0),
        1.0
    );
    assert_eq!(taxe_combustible(d, &debut, 100), 0);
    assert!(crate::vue::construire(&debut, T0).cours.is_empty());
}

fn articles(liste: &[(&str, f64)]) -> Vec<Materiau> {
    liste
        .iter()
        .map(|&(objet, quantite)| Materiau {
            objet: objet.into(),
            quantite,
        })
        .collect()
}

/// D571 : un lot part en un seul cargo ; une course, la taxe sur le total, un seul arrondi.
#[test]
fn un_lot_de_vente_en_un_cargo() {
    let d = &prix_de_base();
    let jouer = |etat: &mut EtatBase, action: &Action, t: i64| jouer_avec(d, etat, action, t);
    let mut etat = base();
    etat.ajouter("ferrite", 60.0);
    etat.ajouter("cuprite", 38.0);
    etat.ajouter("teidite", 15.0);
    let lot = |liste: &[(&str, f64)]| Action::VendreLot {
        compagnie: "sellr".into(),
        articles: articles(liste),
    };
    // Un objet que Sellr ne rachète pas : rien ne part.
    assert_eq!(
        jouer(&mut etat, &lot(&[("ferrite", 60.0), ("charbon", 1.0)]), T0),
        Err(Refus::PasRachete)
    );
    assert_eq!(etat.stock("ferrite"), 60.0);
    // Deux fois le même objet, ou un lot vide : demande invalide.
    for liste in [&[("ferrite", 10.0), ("ferrite", 10.0)][..], &[][..]] {
        assert_eq!(
            jouer(&mut etat, &lot(liste), T0),
            Err(Refus::DemandeInvalide)
        );
    }
    let tout = [("ferrite", 60.0), ("cuprite", 38.0), ("teidite", 15.0)];
    jouer(&mut etat, &lot(&tout), T0).unwrap();
    assert_eq!(etat.commandes.len(), 1);
    let c = &etat.commandes[0];
    // 60 + 60,8 + 22,5 (téidite à 1,5, D286) = 143,3 → 143 TX ; taxe 20 % → 28 ; une course → 20.
    assert_eq!(
        (c.brut_tx, c.taxe_tx, c.course_tx, c.net_tx),
        (143, 28, 20, 95)
    );
    assert_eq!(c.articles().len(), 3);
    assert_eq!(
        etat.stock("ferrite") + etat.stock("cuprite") + etat.stock("teidite"),
        0.0
    );
    let arrivee = c.arrivee;
    temps::avancer_avec(d, &mut etat, arrivee);
    assert_eq!(etat.tx, 5000 + 95);
    assert!(etat.commandes.is_empty());
    // Pendant la prise en main, pas de lot.
    let mut debut = base();
    debut.tutoriel = TUTO_VENDRE_MINERAI;
    debut.ajouter("minerai_brut", 10.0);
    assert_eq!(
        jouer(&mut debut, &lot(&[("minerai_brut", 10.0)]), T0),
        Err(Refus::DemandeInvalide)
    );
}

/// D574 : le panier d'une enseigne, payé à la commande, arrive en un seul cargo ; la livraison
/// d'un combustible est comptée une fois.
#[test]
fn un_panier_en_un_cargo() {
    let d = &prix_de_base();
    let jouer = |etat: &mut EtatBase, action: &Action, t: i64| jouer_avec(d, etat, action, t);
    let mut etat = base();
    let panier = |compagnie: &str, liste: &[(&str, f64)]| Action::CommanderPanier {
        compagnie: compagnie.into(),
        articles: articles(liste),
        ville: None,
    };
    // Le charbon ne se vend pas chez CoyoTech.
    assert_eq!(
        jouer(
            &mut etat,
            &panier("coyotech", &[("pompe_1", 1.0), ("charbon", 100.0)]),
            T0
        ),
        Err(Refus::PasEnVente)
    );
    let ligne = [("pompe_1", 1.0), ("chaudiere_1", 1.0), ("turbine_1", 1.0)];
    let avant: Vec<f64> = ligne.iter().map(|(objet, _)| etat.stock(objet)).collect();
    // D1788 : les équipements de la Centrale sont chez CoyoTech, plus chez Agency.
    assert_eq!(
        jouer(&mut etat, &panier("agency", &ligne), T0),
        Err(Refus::PasEnVente)
    );
    jouer(&mut etat, &panier("coyotech", &ligne), T0).unwrap();
    assert_eq!(etat.tx, 5000 - 1100);
    assert_eq!(etat.commandes.len(), 1);
    let arrivee = etat.commandes[0].arrivee;
    temps::avancer_avec(d, &mut etat, arrivee);
    for ((objet, _), avant) in ligne.iter().zip(avant) {
        assert_eq!(etat.stock(objet), avant + 1.0, "{objet}");
    }
    // LePlein : charbon et carburant, une seule livraison.
    let livraison = d.metropole.regles.livraison_tx;
    let avant = etat.tx;
    jouer(
        &mut etat,
        &panier("total", &[("charbon", 200.0), ("carburant", 100.0)]),
        T0 + 1000,
    )
    .unwrap();
    assert_eq!(avant - etat.tx, 20 + 30 + livraison);
    assert_eq!(etat.commandes[0].course_tx, livraison);
    // Plus de Quai libre : refusé, et rien n'est payé.
    let avant = etat.tx;
    assert_eq!(
        jouer(
            &mut etat,
            &panier("coyotech", &[("pompe_1", 1.0)]),
            T0 + 1000
        ),
        Err(Refus::QuaisOccupes)
    );
    assert_eq!(etat.tx, avant);
}

/// Le panier contrôle la ligue et les recrues, comme l'achat à l'unité.
#[test]
fn le_panier_ne_contourne_ni_la_ligue_ni_la_caserne() {
    let d = donnees();
    let mut etat = base();
    etat.tutoriel = TUTO_LIBRE;
    etat.ligue = None;
    etat.tx = 100_000_000;
    let panier = |a: &crate::donnees::Article| Action::CommanderPanier {
        compagnie: a.compagnie.clone(),
        articles: vec![Materiau {
            objet: a.objet.clone(),
            quantite: 1.0,
        }],
        ville: None,
    };
    let vendus = || d.metropole.articles.iter().filter(|a| a.achat.is_some());
    let reserve = vendus().find(|a| a.ligue.is_some()).unwrap();
    assert_eq!(
        jouer(&mut etat, &panier(reserve), T0),
        Err(Refus::ReserveLigue)
    );
    let unite = vendus()
        .find(|a| a.ligue.is_none() && crate::caserne::demande_recrues(d, &a.objet))
        .unwrap();
    etat.entrepot.remove(&crate::caserne::cle());
    assert_eq!(
        jouer(&mut etat, &panier(unite), T0),
        Err(Refus::RecruesManquantes)
    );
    assert_eq!(etat.tx, 100_000_000);
}

#[test]
fn robots_et_places() {
    let mut etat = base();
    etat.ajouter("robx_1", 10.0);
    // D1557 : une place, déjà prise. Un lot qui ne tient pas en entier ne pose rien.
    let poser = Action::PoserRobot { generation: 1 };
    let deux = Action::Lot {
        actions: vec![poser.clone(); 2],
    };
    assert_eq!(jouer(&mut etat, &poser, T0), Err(Refus::PlusDePlace));
    jouer(&mut etat, &Action::RetirerRobot { position: 0 }, T0).unwrap();
    assert_eq!(jouer(&mut etat, &deux, T0), Err(Refus::PlusDePlace));
    assert!(etat.foreuse.robots.is_empty());
    jouer(&mut etat, &poser, T0).unwrap();
    assert_eq!(etat.foreuse.robots.len(), 1);
    assert_eq!(etat.stock("robx_1"), 10.0);
    // Une place de plus tous les dix niveaux.
    let foreuse = &donnees().production.foreuse;
    assert_eq!(
        [0, 1, 9, 10, 25, 100].map(|n| foreuse.places_robots(n)),
        [1, 1, 1, 2, 3, 11]
    );
}

/// D1558, D2001 : l'équipe de maintenance répare d'elle-même, et ne prend la place d'aucun équipement.
#[test]
fn la_maintenance_du_chantier_a_sa_ligne() {
    let mut etat = base();
    etat.tutoriel = TUTO_FINI;
    etat.ajouter("robx_1", 5.0);
    etat.ajouter("presse", 2.0);
    let id = IdBatiment::Chantier;
    let presse = Action::PoserModule {
        batiment: id,
        objet: "presse".into(),
    };
    jouer(&mut etat, &presse, T0).unwrap();
    let affecter = Action::AffecterMaintenance { generation: None };
    for _ in 0..3 {
        jouer(&mut etat, &affecter, T0).unwrap();
    }
    assert_eq!(jouer(&mut etat, &affecter, T0), Err(Refus::PlusDePlace));
    assert!(etat.module_pose(id, "presse"));
    // Sans ordre : 60 points par heure, et 20 pour la base seule.
    etat.degats_pct = 80.0;
    temps::avancer(&mut etat, T0 + 1800);
    assert!((etat.degats_pct - 40.0).abs() < 1e-6, "{}", etat.degats_pct);
    assert_eq!(etat.commandement.maintenance.len(), 3);
}

/// D1475 : à quai, un véhicule se range au Spatioport ou laisse sa place à un autre ; ce qui ne tient plus à bord va à
/// l'Entrepôt. Les véhicules en flotte ne prennent plus de place au hangar.
#[test]
fn varier_sa_flotte_au_spatioport() {
    let d = donnees();
    let mut etat = base();
    etat.tutoriel = TUTO_FINI;
    etat.entrepot.clear();
    etat.flottes = vec![Flotte::vide(etat.position(d))];
    etat.flottes[0]
        .vaisseaux
        .push(Vaisseau::d_usine(d, "buggy"));
    etat.flottes[0].soute = [("carburant".to_string(), 50.0), ("plaque".into(), 3.0)].into();
    etat.hangar = vec![Vaisseau::d_usine(d, "cargo"), Vaisseau::d_usine(d, "buggy")];
    let echanger = |hangar| Action::EchangerVaisseau {
        flotte: 0,
        position: 0,
        hangar,
    };
    assert_eq!(
        jouer(&mut etat, &echanger(2), T0),
        Err(Refus::EmplacementVide)
    );
    let rendre = Action::RendreVaisseau {
        flotte: 0,
        position: 0,
    };
    // Deux places, deux véhicules rangés : on échange, on ne range pas de plus.
    assert_eq!(jouer(&mut etat, &rendre, T0), Err(Refus::PlusDePlace));
    jouer(&mut etat, &echanger(0), T0).unwrap();
    assert_eq!(etat.flottes[0].vaisseaux[0].modele, "cargo");
    assert_eq!(etat.hangar[0].modele, "buggy");
    assert!(etat.hangar[0].soute.is_empty());
    etat.hangar.pop();
    jouer(&mut etat, &rendre, T0).unwrap();
    assert!(etat.flottes[0].vaisseaux.is_empty() && etat.flottes[0].soute.is_empty());
    assert_eq!((etat.stock("carburant"), etat.stock("plaque")), (50.0, 3.0));
    // En route, rien ne s'échange.
    etat.flottes[0].vaisseaux.push(etat.hangar[0].clone());
    etat.flottes[0].position = [1.0, 1.0];
    assert_eq!(jouer(&mut etat, &echanger(0), T0), Err(Refus::PasSurPlace));
}

/// D1475 : une place du Commandement reçoit un opérateur ou une baie de calcul, qui donne du CPU.
#[test]
fn une_baie_prend_une_place_du_commandement() {
    let mut etat = base();
    etat.commandement.personnel.clear();
    etat.commandement.baies.clear();
    let avant = bilan::cpu_total(donnees(), &etat);
    etat.ajouter("baie_1", 5.0);
    let poser = Action::PoserBaie { generation: 1 };
    for _ in 0..3 {
        jouer(&mut etat, &poser, T0).unwrap();
    }
    assert_eq!(bilan::cpu_total(donnees(), &etat), avant + 9);
    assert_eq!(jouer(&mut etat, &poser, T0), Err(Refus::PlusDePlace));
    etat.ajouter("androide_1", 1.0);
    let androide = Action::PoserAndroide { generation: 1 };
    assert_eq!(jouer(&mut etat, &androide, T0), Err(Refus::PlusDePlace));
    jouer(&mut etat, &Action::RetirerBaie { position: 0 }, T0).unwrap();
    jouer(&mut etat, &androide, T0).unwrap();
}

/// D536, D537 : un vaisseau est actif au Spatioport (2 places, +1 tous les 10 niveaux), inactif à l'Entrepôt.
#[test]
fn le_hangar_du_spatioport() {
    let d = donnees();
    let activer = |objet: &str| Action::ActiverVaisseau {
        objet: objet.into(),
    };
    let mut etat = base();
    etat.ajouter("buggy", 3.0);
    jouer(&mut etat, &activer("buggy"), T0).unwrap();
    jouer(&mut etat, &activer("buggy"), T0).unwrap();
    let carcasse = Vaisseau::carcasse("buggy");
    assert_eq!(etat.hangar, vec![carcasse.clone(), carcasse]);
    assert_eq!(etat.stock("buggy"), 1.0);
    // Plein : le troisième reste à l'Entrepôt. Et seul un vaisseau entre au hangar.
    assert_eq!(
        jouer(&mut etat, &activer("buggy"), T0),
        Err(Refus::PlusDePlace)
    );
    assert_eq!(
        jouer(&mut etat, &activer("charbon"), T0),
        Err(Refus::DemandeInvalide)
    );
    // Désactiver : retour à l'Entrepôt, si son poids y tient.
    let desactiver = Action::DesactiverVaisseau { position: 0 };
    jouer(&mut etat, &desactiver, T0).unwrap();
    assert_eq!((etat.hangar.len(), etat.stock("buggy")), (1, 2.0));
    let mut plein = etat.clone();
    plein.ajouter("minerai_brut", 1e6);
    assert_eq!(
        jouer(&mut plein, &desactiver, T0),
        Err(Refus::EntrepotPlein)
    );
    jouer(&mut etat, &activer("buggy"), T0).unwrap();

    let niveau = |etat: &mut EtatBase, n| {
        etat.batiments
            .get_mut(&IdBatiment::Spatioport)
            .unwrap()
            .niveau = n;
    };
    niveau(&mut etat, 9);
    assert_eq!(places_hangar(d, &etat), 2);
    assert_eq!(d.production.spatioport.flottes(9), 2);
    niveau(&mut etat, 10);
    assert_eq!(places_hangar(d, &etat), 3);
    assert_eq!(d.production.spatioport.flottes(10), 3);
    jouer(&mut etat, &activer("buggy"), T0).unwrap();
    // Trois vaisseaux : impossible de redescendre au niveau 9.
    let retrograder = Action::Retrograder {
        batiment: IdBatiment::Spatioport,
    };
    assert_eq!(
        jouer(&mut etat, &retrograder, T0),
        Err(Refus::EmplacementsOccupes)
    );
}

/// D537 : après un changement d'équipement, la ligne attend avant le suivant ; pas les autres lignes.
#[test]
fn delai_d_installation() {
    let delai = donnees().centrale.installation_s;
    let mut etat = base();
    etat.batiments
        .get_mut(&IdBatiment::Centrale)
        .unwrap()
        .niveau = 5;
    ajuster_emplacements(donnees(), &mut etat);
    etat.ajouter("pompe_1", 2.0);
    let poser = |ligne| Action::PoserEquipement {
        ligne,
        piece: Piece::Pompe,
        place: 0,
        generation: 1,
    };
    jouer(&mut etat, &poser(0), T0).unwrap();
    let retirer = Action::RetirerEquipement {
        ligne: 0,
        piece: Piece::Turbine,
        place: 0,
    };
    assert_eq!(
        jouer(&mut etat, &retirer, T0 + delai - 1),
        Err(Refus::InstallationEnCours)
    );
    jouer(&mut etat, &poser(1), T0).unwrap();
    jouer(&mut etat, &retirer, T0 + delai).unwrap();
}

/// D537 : une ligne peut avoir son propre ordre de combustibles, ou suivre les réglages généraux.
#[test]
fn combustibles_par_ligne() {
    let mut etat = base();
    let regler = |ordre| Action::CombustiblesLigne { ligne: 0, ordre };
    let mut ordre = Combustible::TOUS.to_vec();
    ordre.reverse();
    jouer(&mut etat, &regler(Some(ordre.clone())), T0).unwrap();
    assert_eq!(etat.centrale.lignes[0].priorites, Some(ordre));
    assert_eq!(
        jouer(&mut etat, &regler(Some(vec![Combustible::Charbon])), T0),
        Err(Refus::DemandeInvalide)
    );
    jouer(&mut etat, &regler(None), T0).unwrap();
    assert_eq!(etat.centrale.lignes[0].priorites, None);
}

#[test]
fn retrogradation() {
    let mut etat = base();
    let centrale = IdBatiment::Centrale;
    assert_eq!(
        jouer(&mut etat, &Action::Retrograder { batiment: centrale }, T0),
        Err(Refus::NiveauMin)
    );
    jouer(&mut etat, &Action::Ameliorer { batiment: centrale }, T0).unwrap();
    jouer(
        &mut etat,
        &Action::PoserEquipement {
            ligne: 0,
            piece: Piece::Pompe,
            place: 0,
            generation: 1,
        },
        T0,
    )
    .unwrap();
    // D911 : une pompe Gen I est acceptée au niveau 0 : la Centrale peut redescendre.
    jouer(
        &mut etat,
        &Action::Retrograder { batiment: centrale },
        T0 + 90,
    )
    .unwrap();
    assert_eq!(etat.niveau(centrale), 0);
    // 80 % des 60 TX du niveau 1 (D1313 : 20 % de 300) sont rendus.
    crate::tresor::tout_regler(&mut etat);
    assert_eq!(etat.tx, 5000 - 60 + 48);
}

#[test]
fn une_action_refusee_ne_change_rien_sauf_le_temps() {
    let mut etat = base();
    let mut temoin = base();
    temps::avancer(&mut temoin, T0 + 500);
    let refus = jouer(
        &mut etat,
        &Action::Vendre {
            objet: "ferrite".into(),
            compagnie: "sellr".into(),
            quantite: 1e6,
        },
        T0 + 500,
    );
    assert_eq!(refus, Err(Refus::ObjetAbsent));
    assert_eq!(etat, temoin);
}

#[test]
fn les_actions_voyagent_en_json() {
    let texte = r#"{"type":"poser_equipement","ligne":0,"piece":"chaudiere","generation":1}"#;
    let action: Action = serde_json::from_str(texte).unwrap();
    assert_eq!(
        action,
        Action::PoserEquipement {
            ligne: 0,
            piece: Piece::Chaudiere,
            place: 0,
            generation: 1
        }
    );
    assert_eq!(Refus::TxInsuffisants.code(), "tx_insuffisants");
}

/// D529 à D531 : la prise en main, de l'Hexatag au Spatioport.
#[test]
fn la_prise_en_main_se_joue_de_bout_en_bout() {
    let mut etat = EtatBase::arrivee(0);
    let visiter = |lieu| Action::Visiter { lieu };
    let relancer = |batiment| Action::Relancer { batiment };
    let vendre = |compagnie: &str, quantite| Action::Vendre {
        objet: "minerai_brut".into(),
        compagnie: compagnie.into(),
        quantite,
    };
    let retaper = Action::Ameliorer {
        batiment: IdBatiment::Foreuse,
    };
    let trois = |action: Action| Action::Lot {
        actions: vec![action; 3],
    };
    // Rien n'est permis avant l'heure ; ouvrir une page au mauvais moment ne change rien.
    assert_eq!(
        jouer(&mut etat, &vendre("cashcaillou", 300.0), 1),
        Err(Refus::DemandeInvalide)
    );
    assert_eq!(
        jouer(&mut etat, &Action::AllumerCentrale, 1),
        Err(Refus::DemandeInvalide)
    );
    jouer(&mut etat, &visiter(LieuVisite::Radio), 1).unwrap();
    assert_eq!(etat.tutoriel, TUTO_TRANSFERER_IA);

    jouer(&mut etat, &Action::TransfererIa, 2).unwrap();
    assert_eq!(etat.stock("hexatag"), 0.0);
    assert!(etat.commandement.ia);
    assert_eq!(bilan::cpu_total(donnees(), &etat), 9);
    jouer(&mut etat, &visiter(LieuVisite::Centrale), 3).unwrap();
    jouer(&mut etat, &Action::AllumerCentrale, 4).unwrap();
    assert!(!etat.centrale_eteinte());
    assert_eq!(etat.centrale.charge_pct, 50);
    // D1360 : tout repart d'un seul geste, le Commandement, le Quai et l'Entrepôt compris (D2005 : sans l'ouvrir).
    assert_eq!(etat.tutoriel, TUTO_OUVRIR_METROPOLE);
    assert!(etat.connecte(IdBatiment::Quai));
    assert!(etat.connecte(IdBatiment::Entrepot));
    jouer(&mut etat, &visiter(LieuVisite::Metropole), 7).unwrap();
    // L'IA ne connaît que la Métropole la plus éloignée.
    assert_eq!(etat.metropole, "val_nadir");
    assert_eq!(
        jouer(&mut etat, &vendre("sellr", 300.0), 10),
        Err(Refus::DemandeInvalide)
    );
    jouer(&mut etat, &vendre("cashcaillou", 300.0), 10).unwrap();
    assert_eq!(etat.tutoriel, TUTO_OUVRIR_RADIO);
    jouer(&mut etat, &visiter(LieuVisite::Radio), 11).unwrap();
    assert_eq!(etat.tutoriel, TUTO_FERMER_RADIO);

    // Le cargo n'arrive pas à l'heure mais quand le scénario le dit : à la fermeture du canal.
    crate::temps::avancer(&mut etat, 5000);
    assert_eq!(etat.tx, 0);
    assert_eq!(etat.commandes.len(), 1);
    // 165 annoncés, 24 rabotés par le pilote (qualité, cours), 28 de taxe, 30 de course.
    jouer(&mut etat, &visiter(LieuVisite::RadioFermee), 5001).unwrap();
    assert_eq!(etat.tx, 83);
    assert_eq!(etat.tutoriel, TUTO_COMMANDER_REPAIR);

    // Tout juste de quoi payer 74 points de réparation.
    let repair = |points| Action::CommanderRepair { points };
    assert_eq!(
        jouer(&mut etat, &repair(80), 5002),
        Err(Refus::TxInsuffisants)
    );
    jouer(&mut etat, &repair(74), 5002).unwrap();
    // D750 : 82,88 TX arrondis au TX inférieur.
    assert_eq!(etat.tx, 1);
    assert_eq!(etat.tutoriel, TUTO_RELANCER_FOREUSE);
    let poser = Action::PoserRobot { generation: 1 };
    assert_eq!(jouer(&mut etat, &poser, 5003), Err(Refus::DemandeInvalide));
    assert_eq!(etat.degats_pct, 99.0);
    // D2090 : la Vis de forage tourne seule, aucun robot ne se pose ; Repair arrive : 99 − 74 = 25 % de dégâts.
    jouer(&mut etat, &relancer(IdBatiment::Foreuse), 5003).unwrap();
    assert_eq!(etat.degats_pct, 25.0);
    assert_eq!(etat.integrite(IdBatiment::Entrepot), 100.0);
    // D2005 : plus de stockage à vider.
    // Deux robots feront l'équipe de maintenance ; le troisième attend la première mine.
    assert_eq!(etat.tutoriel, TUTO_AFFECTER_MAINTENANCE);
    assert_eq!(etat.stock("robx_1"), 3.0);
    assert_eq!(jouer(&mut etat, &poser, 5008), Err(Refus::DemandeInvalide));
    jouer(
        &mut etat,
        &Action::Lot {
            actions: vec![Action::AffecterMaintenance { generation: None }; 2],
        },
        5009,
    )
    .unwrap();
    assert_eq!(etat.commandement.maintenance.len(), 2);
    assert_eq!(etat.tutoriel, TUTO_REPARER_BASE);
    jouer(&mut etat, &Action::ReparerBase, 5010).unwrap();
    // D2005 : la nuée, puis le bâtiment à retaper, sans deuxième vente. La Métropole voisine est la favorite.
    assert_eq!(etat.tutoriel, TUTO_RETAPER);
    assert_eq!(etat.metropole, "port_selene");

    // Retaper : le premier niveau ne coûte rien.
    jouer(&mut etat, &retaper, 5012).unwrap();
    assert_eq!(etat.niveau(IdBatiment::Foreuse), 1);
    // Pas de recharge : elle se termine à l'instant même.
    assert_eq!(etat.batiments[&IdBatiment::Foreuse].fin_recharge, 5012);
    assert_eq!(etat.tx, 1);
    assert_eq!(etat.tutoriel, TUTO_REGLER_CHARGE);
    let charge = Action::ReglerPuissance {
        mode: Mode::Manuel,
        charge_pct: 75,
    };
    jouer(&mut etat, &charge, 5013).unwrap();
    assert_eq!(etat.tutoriel, TUTO_OUVRIR_ANNONCES);

    // Les annonces de missions, puis la carte (D541).
    let suivre = |mission: &str| Action::SuivreMission {
        mission: mission.into(),
    };
    assert_eq!(
        jouer(&mut etat, &suivre("courrier_urgent"), 5015),
        Err(Refus::DemandeInvalide)
    );
    jouer(&mut etat, &suivre("caisses_perdues"), 5015).unwrap();
    assert_eq!(etat.tutoriel, TUTO_OUVRIR_PLANETE);
    jouer(&mut etat, &visiter(LieuVisite::Planete), 5016).unwrap();
    jouer(&mut etat, &visiter(LieuVisite::RepereMission), 5017).unwrap();
    assert_eq!(etat.tutoriel, TUTO_ACTIVER_SPATIOPORT);

    // L'équipe de maintenance répare : 2 robots × 20 points par heure (D880), 25 % en 38 min.
    crate::temps::avancer(&mut etat, 5010 + 900);
    assert!((etat.degats_pct - 15.0).abs() < 0.05, "{}", etat.degats_pct);

    // D544 : le Buggy, la première flotte, la mission.
    let mut t = 10_000;
    assert!(etat.connecte(IdBatiment::Spatioport));
    jouer(&mut etat, &relancer(IdBatiment::Spatioport), t).unwrap();
    assert_eq!(
        etat.hangar[0].equipements,
        vec!["veh_poste", "veh_quai", "veh_cuve"]
    );
    let former = Action::FormerFlotte {
        flotte: 0,
        position: 0,
    };
    jouer(&mut etat, &former, t).unwrap();
    assert!(etat.hangar.is_empty());
    // D545 : on remonte le Buggy, pièce par pièce, par sa soute.
    assert_eq!(etat.tutoriel, TUTO_CHARGER_PIECES);
    let d = donnees();
    assert!(flottes::preparer(d, &etat, 0, d.carte.base, t).is_none());
    // Générateur, moteur, deux cellules d'énergie, un Moteur M4 (D546, D840).
    let avant_chargement = etat.clone();
    while etat.tutoriel == TUTO_CHARGER_PIECES {
        let geste = geste_attendu(d, &etat);
        jouer(&mut etat, &geste, t).unwrap();
    }
    assert_eq!(etat.tutoriel, TUTO_MONTER);
    // D2019 : les Bâtiments-Véhicule ne pèsent rien ; restent les deux cellules et le moteur.
    assert_eq!(etat.flottes[0].soute_kg(d), 200.0);
    // D1430 : le Quai charge un véhicule précis (D1424) ; la prise en main avance pareil.
    let mut precis = avant_chargement;
    while precis.tutoriel == TUTO_CHARGER_PIECES {
        let Action::ChargerSoute { objet, .. } = geste_attendu(d, &precis) else {
            panic!("{}", precis.tutoriel)
        };
        let geste = Action::ChargerSoute {
            flotte: 0,
            objet,
            quantite: 1.0,
            position: Some(0),
        };
        jouer(&mut precis, &geste, t).unwrap();
    }
    assert_eq!(precis.tutoriel, TUTO_MONTER);
    // Une base restée bloquée là repart à sa mise à jour.
    precis.tutoriel = TUTO_CHARGER_PIECES;
    precis.mettre_a_jour();
    assert_eq!(precis.tutoriel, TUTO_MONTER);
    // Le générateur sans ses cellules ne donne rien.
    let monter = |objet: &str| Action::MonterEquipement {
        flotte: 0,
        position: 0,
        objet: objet.into(),
    };
    assert_eq!(
        jouer(&mut etat, &monter("cellule_energie"), t),
        Err(Refus::DemandeInvalide)
    );
    jouer(&mut etat, &monter("veh_generateur"), t).unwrap();
    assert!(jouer(&mut etat, &monter("veh_generateur"), t).is_err());
    jouer(&mut etat, &monter("veh_moteur"), t).unwrap();
    // D840 : une seule propulsion.
    etat.flottes[0].soute.insert("veh_turbine".into(), 1.0);
    assert_eq!(
        jouer(&mut etat, &monter("veh_turbine"), t),
        Err(Refus::PropulsionMontee)
    );
    etat.flottes[0].soute.remove("veh_turbine");
    assert!(!etat.flottes[0].vaisseaux[0].vole(d));
    // D2027 : sans son Moteur M4, il est incomplet, cellules ou pas.
    jouer(&mut etat, &monter("cellule_energie"), t).unwrap();
    jouer(&mut etat, &monter("cellule_energie"), t).unwrap();
    assert_eq!(
        etat.flottes[0].depart_possible(d),
        Err(Refus::VehiculeIncomplet)
    );
    assert_eq!(etat.tutoriel, TUTO_MONTER);
    jouer(&mut etat, &monter("moteur_m4"), t).unwrap();
    let buggy = &etat.flottes[0].vaisseaux[0];
    assert_eq!(buggy.apports(d).cpu, 6);
    assert!((buggy.apports(d).mw - 12.0).abs() < 1e-9);
    assert!((buggy.masse_kg(d) - 1405.0).abs() < 1e-9);
    assert!(etat.flottes[0].soute.is_empty());
    assert_eq!(etat.tutoriel, TUTO_ALLER_MISSION);
    let aller = |[x, y]: Point| Action::Deplacer { flotte: 0, x, y };
    let caisses = d.mission("caisses_perdues").unwrap();
    assert_eq!(
        jouer(&mut etat, &aller(caisses.livraison), t),
        Err(Refus::DemandeInvalide)
    );
    jouer(&mut etat, &aller(caisses.retrait), t).unwrap();
    assert_eq!(etat.tutoriel, TUTO_EN_ROUTE_MISSION);
    let duree = etat.flottes[0].trajet.as_ref().unwrap().arrivee - t;
    assert!((4..60).contains(&duree), "{duree} s");
    t += duree;
    let recuperer = Action::Recuperer { flotte: 0 };
    assert!(jouer(&mut etat, &recuperer, t - 1).is_err());
    jouer(&mut etat, &recuperer, t).unwrap();
    jouer(&mut etat, &aller(caisses.livraison), t).unwrap();

    // Une horde barre la route : le Buggy ne l'atteint jamais, même si le joueur attend.
    let horde = etat.horde.unwrap();
    assert_eq!(etat.tutoriel, TUTO_ARRETER);
    t += 100_000;
    jouer(&mut etat, &Action::Arreter { flotte: 0 }, t).unwrap();
    let rayon = d.flottes.regles.rayon_horde_u;
    assert!(trajets::distance(etat.flottes[0].position, horde) > rayon);
    jouer(&mut etat, &aller(caisses.livraison), t).unwrap();
    t = etat.flottes[0].trajet.as_ref().unwrap().arrivee;
    temps::avancer(&mut etat, t);
    assert_eq!(etat.tutoriel, TUTO_LIVRER);
    jouer(&mut etat, &Action::Livrer { flotte: 0 }, t).unwrap();
    assert_eq!(etat.tx, 1 + 140);
    assert_eq!(etat.mission, None);

    // Du carburant de Total dans la soute : pas de livraison à payer.
    let acheter = |quantite| Action::AcheterSurPlace {
        flotte: 0,
        objet: "carburant".into(),
        quantite,
    };
    assert_eq!(
        jouer(&mut etat, &acheter(501.0), t),
        Err(Refus::TxInsuffisants)
    );
    jouer(&mut etat, &acheter(300.0), t).unwrap();
    assert_eq!(etat.tx, 141 - 90);
    jouer(&mut etat, &aller(d.carte.base), t).unwrap();

    // Pendant le retour : la base est réparée ; l'équipe reste au Chantier (D1558).
    assert_eq!(etat.degats_pct, 0.0);
    assert_eq!(etat.commandement.maintenance.len(), 2);
    assert!(etat.foreuse.robots.is_empty());
    assert_eq!(etat.stock("robx_1"), 1.0);
    // D1369 : le temps du retour, la Raffinerie.
    assert_eq!(etat.tutoriel, TUTO_RAFFINER);
    let charger = Action::ChargerRaffinerie { kg: 150.0 };
    jouer(&mut etat, &charger, t).unwrap();
    assert!((etat.stock("teidite") - 60.0).abs() < 1e-9);
    assert!((etat.stock("scories") - 67.2).abs() < 1e-9);
    assert_eq!(etat.tutoriel, TUTO_DECHARGER);
    let decharger = Action::Decharger { flotte: 0 };
    assert_eq!(jouer(&mut etat, &decharger, t), Err(Refus::FlotteEnRoute));
    t += 300;
    jouer(&mut etat, &decharger, t).unwrap();
    assert!(etat.centrale.stock_de(Combustible::Carburant) > 250.0);

    // Le Périmètre, la horde, puis le crédit de la Capitale (D1369).
    jouer(&mut etat, &relancer(IdBatiment::Perimetre), t).unwrap();
    let tourelle = Action::PoserTourelle {
        objet: crate::armes::VIEUX_STOCK.into(),
        ligne: None,
    };
    jouer(&mut etat, &trois(tourelle), t).unwrap();
    assert_eq!(etat.horde, None);
    assert_eq!(etat.tutoriel, TUTO_CREDIT);
    let bilan = bilan::calculer(&etat);
    assert!(bilan.alimentation_prioritaire > 0.999);
    jouer(&mut etat, &Action::EmprunterDepart, t).unwrap();
    // D855 : le Recycleur n'est plus dans la prise en main ; il s'achète en kit à la Capitale.
    assert_eq!(etat.tutoriel, TUTO_LIBRE);
    assert!(!etat.relie(IdBatiment::Recycleur));
    // D1354 : la horde attaque peu après la pose des tourelles, et les tourelles la repoussent.
    let vague = etat.vague.clone().expect("la horde du tutoriel arrive");
    assert!(
        !vague.unites.is_empty() && vague.unites.iter().all(|(_, n)| *n <= HORDE_TUTO_PAR_SORTE)
    );
    let mut apres = etat.clone();
    temps::avancer(&mut apres, vague.arrivee + 5);
    assert!(apres.vague.is_none());
    let combat = apres.combats.last().expect("la horde a frappé");
    let defense = combat.defense.as_ref().expect("une défense de la base");
    assert!(
        defense.repoussee,
        "les tourelles repoussent la horde du tutoriel"
    );
    assert!(defense.tutoriel);
    assert!(apres.degats_pct < 5.0, "{}", apres.degats_pct);

    // Ensuite on marque la mission qu'on veut, sauf celle déjà faite.
    assert_eq!(
        jouer(&mut etat, &suivre("caisses_perdues"), t),
        Err(Refus::MissionDejaFaite)
    );
    // D1347 : une mission pas encore jouable (niveau 2 et plus) ne se marque pas.
    assert_eq!(
        jouer(&mut etat, &suivre("pieces_superviseur"), t),
        Err(Refus::MissionTropDure)
    );
    jouer(&mut etat, &suivre("courrier_urgent"), t).unwrap();
    // D545 : un véhicule désossé ne part plus ; ses pièces sont dans la soute, puis à l'Entrepôt.
    let demonter = Action::DemonterEquipement {
        flotte: 0,
        position: 0,
        objet: "veh_moteur".into(),
    };
    jouer(&mut etat, &demonter, t).unwrap();
    assert_eq!(
        jouer(&mut etat, &aller(caisses.livraison), t),
        Err(Refus::VehiculeIncomplet)
    );
    // D840 : la même structure vole avec un Propulseur à la place du Moteur, puis se démonte encore.
    assert_eq!(etat.flottes[0].vaisseaux[0].domaine(d), None);
    etat.flottes[0].soute.insert("veh_turbine".into(), 1.0);
    jouer(&mut etat, &monter("veh_turbine"), t).unwrap();
    assert!(etat.flottes[0].vaisseaux[0].vole(d));
    let demonter_propulseur = Action::DemonterEquipement {
        flotte: 0,
        position: 0,
        objet: "veh_turbine".into(),
    };
    jouer(&mut etat, &demonter_propulseur, t).unwrap();
    etat.flottes[0].soute.remove("veh_turbine");
    jouer(&mut etat, &decharger, t).unwrap();
    assert_eq!(etat.stock("veh_moteur"), 1.0);
    // La Raffinerie ne prend que ce qu'on lui donne.
    assert_eq!(
        bilan::calculer(&etat).machines[&IdBatiment::Raffinerie].debit_h,
        0.0
    );
}

/// D1345 : le Canal Radio se montre sans s’ouvrir ; « Compris » fait poser le cargo comme le canal refermé.
#[test]
fn le_canal_radio_se_montre_sans_aller_retour() {
    let mut etat = EtatBase::arrivee(0);
    etat.tutoriel = TUTO_TRANSFERER_IA;
    let mut t = 1;
    while etat.tutoriel < TUTO_OUVRIR_RADIO {
        let action = geste_attendu(donnees(), &etat);
        jouer(&mut etat, &action, t).unwrap();
        t += 1;
    }
    assert_eq!(etat.tutoriel, TUTO_OUVRIR_RADIO);
    jouer(
        &mut etat,
        &Action::Visiter {
            lieu: LieuVisite::RadioFermee,
        },
        t,
    )
    .unwrap();
    assert_eq!(etat.tutoriel, TUTO_COMMANDER_REPAIR);
    assert_eq!(etat.tx, 83);
}

/// D2005 : une partie arrêtée à une étape retirée (l'Entrepôt, le stockage à vider, la deuxième vente) va au bout.
#[test]
fn une_partie_arretee_a_une_etape_retiree_va_au_bout() {
    let d = donnees();
    for ancienne in [TUTO_OUVRIR_ENTREPOT, TUTO_VIDER_FOREUSE, TUTO_REVENDRE] {
        let mut etat = EtatBase::arrivee(0);
        let mut t = 1;
        while etat.tutoriel < ancienne {
            let geste = geste_attendu(d, &etat);
            jouer(&mut etat, &geste, t).unwrap();
            if etat.tutoriel > ancienne {
                etat.tutoriel = ancienne;
                if ancienne == TUTO_VIDER_FOREUSE {
                    etat.foreuse.stock = d.depart.arrivee.revente_minerai;
                } else if ancienne == TUTO_REVENDRE {
                    etat.ajouter("minerai_brut", d.depart.arrivee.revente_minerai);
                }
            }
            t += 1;
        }
        assert_eq!(etat.tutoriel, ancienne);
        prise_en_main_par(&mut etat, t, 0, &mut |e, a, t| jouer(e, a, t)).unwrap();
        assert_eq!(etat.tutoriel, TUTO_LIBRE, "{ancienne}");
    }
}

/// D859 : plus la base est grosse, plus Repair coûte et dure.
#[test]
fn repair_coute_et_dure_selon_le_niveau_de_la_base() {
    let d = donnees();
    assert_eq!(prix_repair(d, 0, 100), 112);
    assert_eq!(prix_repair(d, 10, 100), 112);
    assert_eq!(prix_repair(d, 110, 100), 224);
    assert_eq!(duree_repair(d, 0, 100), 3600);
    assert_eq!(duree_repair(d, 110, 100), 7200);
    // Une base de niveau 110 hors prise en main : le cargo arrive après son trajet et les travaux.
    let t = 1_000_000;
    let mut etat = EtatBase::neuve(t);
    etat.tutoriel = TUTO_FINI;
    for b in etat.batiments.values_mut() {
        b.niveau = 0;
    }
    for (b, n) in etat.batiments.values_mut().zip([50, 50, 10]) {
        b.niveau = n;
    }
    assert_eq!(etat.niveau_base(), 110);
    etat.degats_pct = 50.0;
    etat.tx = 1000;
    jouer(&mut etat, &Action::CommanderRepair { points: 50 }, t).unwrap();
    assert_eq!(etat.tx, 1000 - 112);
    let c = etat.commandes.last().unwrap();
    assert_eq!(c.arrivee - t, d.ville_de("repair").delai_s + 3600);
}

/// D1161 : un besoin du jour de la Capitale se livre en entier ; payé comme une vente, plus la prime du Trésor
/// (dans la limite de sa caisse) ; le premier qui le livre le remporte.
#[test]
fn un_besoin_de_la_capitale_se_livre() {
    let d = donnees();
    let t = crate::saisons::PRINTEMPS_0 + 2 * crate::saisons::SEMAINE_S + 12 * 3600;
    let periode = crate::commandes_metropoles::semaine(d, t);
    let debut = crate::commandes_metropoles::debut(d, periode);
    let besoin = crate::decideur_etat::BesoinCapitale {
        id: format!("besoin-{periode}-teide-plaque"),
        objet: "plaque".into(),
        quantite: 40.0,
        prix_tx: 6.0,
        prime_tx: 3.0,
        debut,
        fin: debut + d.metropole.commandes.periode_s,
    };
    let livrer = Action::LivrerBesoin {
        objet: "plaque".into(),
    };
    let mut etat = EtatBase::neuve(t);
    etat.tutoriel = TUTO_LIBRE;
    assert_eq!(jouer(&mut etat, &livrer, t), Err(Refus::CommandeFermee));
    etat.besoins_capitale = vec![besoin.clone()];
    etat.ajouter("plaque", 39.0);
    assert_eq!(jouer(&mut etat, &livrer, t), Err(Refus::ObjetAbsent));
    etat.ajouter("plaque", 1.0);
    etat.caisse.tresor_tx = 100;
    let tx = etat.tx;
    jouer(&mut etat, &livrer, t).unwrap();
    // La caisse ne couvre que 100 des 120 TX de prime ; la vente, elle, est payée à l'arrivée du cargo.
    assert_eq!(etat.tx - tx, 100);
    assert_eq!(etat.caisse.verse_tx, 100);
    let cargo = etat.commandes.last().unwrap();
    assert_eq!(cargo.brut_tx, 240);
    assert_eq!(cargo.compagnie, "capitale");
    assert_eq!(etat.livraisons.len(), 1);
    assert_eq!(etat.livraisons[0].commande, besoin.id);
    // Remporté : fermé pour tout le monde ; et plus rien le jour suivant.
    let mut autre = EtatBase::neuve(t);
    autre.tutoriel = TUTO_LIBRE;
    autre.besoins_capitale = vec![besoin.clone()];
    autre.ajouter("plaque", 40.0);
    autre.commandes_livrees.insert(besoin.id.clone(), 40.0);
    assert_eq!(jouer(&mut autre, &livrer, t), Err(Refus::CommandeFermee));
    autre.commandes_livrees.clear();
    assert_eq!(
        jouer(&mut autre, &livrer, besoin.fin),
        Err(Refus::CommandeFermee)
    );
}

/// D750, D751 : la commande du jour de la Capitale se livre en entier, dans un seul cargo ; le premier qui
/// la livre la remporte.
#[test]
fn une_commande_de_la_capitale_se_livre() {
    let d = donnees();
    let t = crate::saisons::PRINTEMPS_0 + 2 * crate::saisons::SEMAINE_S + 12 * 3600;
    let mut etat = EtatBase::neuve(t);
    let commandes = crate::commandes_metropoles::de_la_planete_de(d, &etat.metropole, t);
    assert_eq!(commandes.len(), 3);
    let c = commandes[0].clone();
    let livrer = Action::LivrerCommandeDuJour;
    etat.tutoriel = 0;
    assert_eq!(jouer(&mut etat, &livrer, t), Err(Refus::DemandeInvalide));
    etat.tutoriel = TUTO_LIBRE;
    // Il manque un minerai : rien ne part.
    for k in &commandes[..2] {
        etat.ajouter(&k.objet, k.quantite_kg);
    }
    assert_eq!(jouer(&mut etat, &livrer, t), Err(Refus::ObjetAbsent));
    etat.ajouter(&commandes[2].objet, commandes[2].quantite_kg + 7.0);
    // Capitale sabotée : plus de livraison.
    etat.structures_hs
        .insert(crate::superviseurs::CAPITALE.to_string());
    assert_eq!(
        jouer(&mut etat, &livrer, t),
        Err(Refus::StructureHorsService)
    );
    etat.structures_hs.clear();
    jouer(&mut etat, &livrer, t).unwrap();
    assert!((etat.stock(&commandes[2].objet) - 7.0).abs() < 1e-6);
    assert_eq!(etat.livraisons.len(), 3);
    let cargo = etat.commandes.last().unwrap();
    let valeur: f64 = commandes.iter().map(|k| k.quantite_kg * k.prix_tx_kg).sum();
    assert_eq!(cargo.brut_tx, (valeur + 1e-9).floor() as i64);
    assert_eq!(cargo.compagnie, "capitale");
    // Remportée : fermée pour tout le monde.
    let mut autre = EtatBase::neuve(t);
    autre.tutoriel = TUTO_LIBRE;
    for k in &commandes {
        autre.ajouter(&k.objet, k.quantite_kg);
    }
    autre.commandes_livrees.insert(c.id.clone(), c.quantite_kg);
    assert_eq!(jouer(&mut autre, &livrer, t), Err(Refus::CommandeFermee));
    etat.commandes_livrees.clear();
    for k in &commandes {
        etat.commandes_livrees.insert(k.id.clone(), k.quantite_kg);
    }
    // Le Canal Radio annonce la publication (chaque jour, D750), puis la commande remportée.
    etat.journal.clear();
    crate::commandes_metropoles::annoncer(d, &mut etat, t - d.metropole.commandes.periode_s, t);
    assert!(etat
        .journal
        .iter()
        .any(|m| matches!(m.quoi, crate::journal::Evenement::CommandesPubliees { .. })));
    assert!(
        etat.journal
            .iter()
            .filter(|m| matches!(&m.quoi, crate::journal::Evenement::CommandeRemplie { .. }))
            .count()
            == 1
    );
    let avant = etat.journal.len();
    crate::commandes_metropoles::annoncer(d, &mut etat, t, t + 60);
    assert_eq!(etat.journal.len(), avant);
}

/// D547 : les équipements d'un véhicule et sa soute s'améliorent, à la base, en TX.
/// D548 : chaque ligne de l'Excavation choisit sa source : le sous-sol, ou un
/// des deux gisements de la base (D279), jamais une autre roche.
#[test]
fn une_ligne_de_la_mine_change_de_source() {
    // D1107 : les 21 roches des gisements sont retirées en attendant la nouvelle carte de Preda : une base n'a
    // plus de gisement, et seule le sous-sol s'ouvre à ses lignes.
    let mut etat = base();
    etat.tutoriel = TUTO_LIBRE;
    etat.poser_gisements();
    assert!(etat.foreuse.gisements.is_empty());
    let choisir = |ligne, source: &str| Action::ChoisirSource {
        ligne,
        source: source.into(),
        profondeur: None,
    };
    assert_eq!(
        jouer(&mut etat, &choisir(0, "roche_brute"), T0),
        Err(Refus::SourceFermee)
    );
    assert_eq!(
        jouer(&mut etat, &choisir(5, "sous_sol"), T0),
        Err(Refus::EmplacementInconnu)
    );
    // Reprendre la source déjà choisie ne change rien et ne lance pas d'attente.
    jouer(&mut etat, &choisir(0, "sous_sol"), T0).unwrap();
    assert!(etat.foreuse.changements.is_empty());
    assert_eq!(
        jouer(&mut etat, &choisir(0, "mine_fer"), T0),
        Err(Refus::DemandeInvalide)
    );
}

/// D552 : le Recycleur broie d'abord ce qu'on lui donne (son stockage, pas l'Entrepôt), puis, en
/// automatique, les scories de l'Entrepôt. Il en récupère 10 % en ferraille.
#[test]
fn le_recycleur_broie_ce_qu_on_lui_donne_puis_l_entrepot() {
    let d = donnees();
    let mut etat = base();
    // D911 : la ligne Gen I brûle son charbon en quelques heures ; pour 300 h sans ravitailler, une ligne qui
    // tourne sans combustible (la règle d'origine, D535, reste dans le moteur).
    etat.centrale.lignes[0] = Ligne::simple(0, 0, 0);
    etat.recycleur.auto = false;
    etat.ajouter("scories", 1000.0);
    let poids = etat.poids_entrepot_kg(d);
    jouer(&mut etat, &Action::ChargerRecycleur { kg: 300.0 }, T0).unwrap();
    assert_eq!(etat.stock("scories"), 700.0);
    assert_eq!(etat.stock("scories_chargees"), 300.0);
    assert!((etat.poids_entrepot_kg(d) - (poids - 300.0)).abs() < 1e-6);
    let r = stockage::stockage(d, &etat, IdBatiment::Recycleur).unwrap();
    assert!((r.poids_kg - 300.0).abs() < 1e-9);
    // Pas plus que la place du stockage (2 t au niveau 0).
    etat.ajouter("scories", 5000.0);
    jouer(&mut etat, &Action::ChargerRecycleur { kg: 5000.0 }, T0).unwrap();
    assert!((etat.stock("scories_chargees") - 2000.0).abs() < 1e-9);
    assert_eq!(
        jouer(&mut etat, &Action::ChargerRecycleur { kg: 10.0 }, T0),
        Err(Refus::StockagePlein)
    );
    let scories = etat.stock("scories");
    // À la main : seules les scories données sont broyées.
    temps::avancer(&mut etat, T0 + 100 * 3600);
    assert!(etat.stock("scories_chargees") < 1e-6);
    assert!((etat.stock("scories") - scories).abs() < 1e-6);
    // La ferraille sort dans son stockage (D572).
    let ferraille = cle_dans(IdBatiment::Recycleur, "ferraille");
    assert!((etat.stock(&ferraille) - 2000.0 * 0.1).abs() < 1e-6);
    // En automatique, il se sert dans l'Entrepôt : il lui faut le bras chargeur (D572).
    let t = T0 + 100 * 3600;
    let auto = Action::RecyclageAuto { actif: true };
    assert_eq!(jouer(&mut etat, &auto, t), Err(Refus::ModuleRequis));
    let bras = Action::PoserModule {
        batiment: IdBatiment::Recycleur,
        objet: "bras_chargeur".into(),
    };
    assert_eq!(jouer(&mut etat, &bras, t), Err(Refus::ObjetAbsent));
    etat.ajouter("bras_chargeur", 1.0);
    jouer(&mut etat, &bras, t).unwrap();
    jouer(&mut etat, &auto, t).unwrap();
    assert!(bilan::calculer(&etat).machines[&IdBatiment::Recycleur].debit_h > 0.0);
    temps::avancer(&mut etat, T0 + 300 * 3600);
    assert!(etat.stock("scories") < 1e-6);
    assert!((etat.stock(&ferraille) - (2000.0 + scories) * 0.1).abs() < 1e-6);
    // Vider : la ferraille rejoint l'Entrepôt.
    jouer(
        &mut etat,
        &Action::Vider {
            batiment: IdBatiment::Recycleur,
            partie: None,
            objet: None,
        },
        T0 + 300 * 3600,
    )
    .unwrap();
    assert_eq!(etat.stock(&ferraille), 0.0);
    assert!((etat.stock("ferraille") - (2000.0 + scories) * 0.1).abs() < 1e-6);
}

/// D572 : la Raffinerie traite ce qu'on charge dans son stockage, sans menu, et garde ce qui
/// en sort jusqu'à ce qu'on la vide.
#[test]
fn la_raffinerie_suit_sa_file() {
    // D1100 : chaque chargement prend la fin de la file ; la ligne traite la première ; le joueur la réordonne.
    let d = donnees();
    let mut etat = base();
    etat.tutoriel = TUTO_FINI;
    etat.ajouter("minerai_brut", 100.0);
    etat.ajouter("roche_brute", 100.0);
    let charger = |objet: &str| Action::Charger {
        batiment: IdBatiment::Raffinerie,
        objet: objet.into(),
        quantite: 100.0,
    };
    jouer(&mut etat, &charger("minerai_brut"), T0).unwrap();
    jouer(&mut etat, &charger("roche_brute"), T0).unwrap();
    assert_eq!(
        file_raffinerie(d, &etat),
        vec!["minerai_brut", "roche_brute"]
    );
    let dans = |etat: &EtatBase, o: &str| etat.stock(&cle_dans(IdBatiment::Raffinerie, o));
    temps::avancer(&mut etat, T0 + 600);
    assert!(dans(&etat, "minerai_brut") < 100.0);
    assert_eq!(dans(&etat, "roche_brute"), 100.0);
    let monter = Action::OrdonnerRaffinerie {
        objet: "roche_brute".into(),
        rang: 0,
    };
    jouer(&mut etat, &monter, T0 + 600).unwrap();
    assert_eq!(
        file_raffinerie(d, &etat),
        vec!["roche_brute", "minerai_brut"]
    );
    let minerai = dans(&etat, "minerai_brut");
    temps::avancer(&mut etat, T0 + 1200);
    assert!(dans(&etat, "roche_brute") < 100.0);
    assert!((dans(&etat, "minerai_brut") - minerai).abs() < 1e-9);
    let absente = Action::OrdonnerRaffinerie {
        objet: "calcaire".into(),
        rang: 0,
    };
    assert_eq!(
        jouer(&mut etat, &absente, T0 + 1200),
        Err(Refus::ObjetAbsent)
    );
}

#[test]
fn la_raffinerie_prend_tout_le_minerai_d_un_coup() {
    // D1105 : toutes les roches de l'Entrepôt, dans la file, jusqu'à ce que le stockage soit plein.
    let d = donnees();
    let mut etat = base();
    etat.tutoriel = TUTO_FINI;
    assert_eq!(
        jouer(&mut etat, &Action::ChargerMinerai, T0),
        Err(Refus::ObjetAbsent)
    );
    etat.ajouter("roche_brute", 60.0);
    etat.ajouter("minerai_brut", 50.0);
    etat.ajouter("charbon", 10.0);
    jouer(&mut etat, &Action::ChargerMinerai, T0).unwrap();
    assert_eq!(file_raffinerie(d, &etat), vec!["roche_brute"]);
    assert!(etat.stock("roche_brute") <= EPSILON);
    // Ce qui n'est pas une roche reste à l'Entrepôt.
    assert_eq!(etat.stock("charbon"), 10.0);
    assert_eq!(etat.stock("minerai_brut"), 50.0);
    // Stockage plein : ce qui ne rentre pas reste à l'Entrepôt.
    etat.ajouter("roche_brute", 1e9);
    jouer(&mut etat, &Action::ChargerMinerai, T0).unwrap();
    assert!(etat.stock("roche_brute") > 0.0);
    assert_eq!(
        jouer(&mut etat, &Action::ChargerMinerai, T0),
        Err(Refus::StockagePlein)
    );
}

#[test]
fn la_raffinerie_traite_ce_qu_on_lui_charge() {
    let mut etat = base();
    etat.tutoriel = TUTO_FINI;
    etat.ajouter("roche_brute", 100.0);
    let charger = |objet: &str, quantite: f64| Action::Charger {
        batiment: IdBatiment::Raffinerie,
        objet: objet.into(),
        quantite,
    };
    assert_eq!(
        jouer(&mut etat, &charger("lingot_fer", 1.0), T0),
        Err(Refus::ObjetRefuse)
    );
    jouer(&mut etat, &charger("roche_brute", 100.0), T0).unwrap();
    assert_eq!(etat.stock("roche_brute"), 0.0);
    let r = stockage::stockage(donnees(), &etat, IdBatiment::Raffinerie).unwrap();
    assert!((r.contenu["roche_brute"] - 100.0).abs() < 1e-9);
    temps::avancer(&mut etat, T0 + 10 * 3600);
    assert!(etat.stock(&cle_dans(IdBatiment::Raffinerie, "roche_brute")) < 1e-6);
    let sorti: f64 = etat
        .entrepot
        .iter()
        .filter(|(cle, _)| objet_dans(IdBatiment::Raffinerie, cle).is_some())
        .map(|(_, q)| q)
        .sum();
    assert!(sorti > 0.0);
    jouer(
        &mut etat,
        &Action::Vider {
            batiment: IdBatiment::Raffinerie,
            partie: None,
            objet: None,
        },
        T0 + 10 * 3600,
    )
    .unwrap();
    assert!(etat
        .entrepot
        .keys()
        .all(|cle| objet_dans(IdBatiment::Raffinerie, cle).is_none()));
}

/// D628 : le plan du Fusionneur est gardé par le jeu ; un plan impossible est refusé.
#[test]
fn le_plan_du_fusionneur_est_garde() {
    let mut etat = base();
    etat.tutoriel = TUTO_FINI;
    let plan = |o: &str| Action::ChoisirPlanFusion { objet: o.into() };
    jouer(&mut etat, &plan("pompe_1"), T0).unwrap();
    assert_eq!(etat.plan_fusion.as_deref(), Some("pompe_1"));
    // D1630 : la Gen V est la dernière ; un androïde s'arrête à la Gen II.
    assert_eq!(
        jouer(&mut etat, &plan("pompe_5"), T0),
        Err(Refus::GenerationTropHaute)
    );
    assert_eq!(
        jouer(&mut etat, &plan("androide_2"), T0),
        Err(Refus::ObjetRefuse)
    );
    assert_eq!(
        jouer(&mut etat, &plan("plaque"), T0),
        Err(Refus::ObjetRefuse)
    );
    assert_eq!(etat.plan_fusion.as_deref(), Some("pompe_1"));
}

/// D572, D1605 : cinq pompes Gen I donnent une pompe Gen II ; D1630 : puis trois donnent la suivante.
#[test]
fn le_fusionneur_combine_cinq_equipements() {
    let mut etat = base();
    etat.tutoriel = TUTO_FINI;
    etat.ajouter("pompe_1", 10.0);
    let charger = Action::Charger {
        batiment: IdBatiment::Fusionneur,
        objet: "pompe_1".into(),
        quantite: 10.0,
    };
    jouer(&mut etat, &charger, T0).unwrap();
    let fusion = |objet: &str, fois| Action::Fusionner {
        objet: objet.into(),
        fois,
    };
    assert_eq!(
        jouer(&mut etat, &fusion("pompe_1", 3), T0),
        Err(Refus::MateriauxInsuffisants)
    );
    jouer(&mut etat, &fusion("pompe_1", 2), T0).unwrap();
    let dans = |o: &str| etat.stock(&cle_dans(IdBatiment::Fusionneur, o));
    assert_eq!(dans("pompe_2"), 2.0);
    assert_eq!(dans("pompe_1"), 0.0);
    assert_eq!(
        jouer(&mut etat, &fusion("pompe_2", 1), T0),
        Err(Refus::MateriauxInsuffisants)
    );
    etat.ajouter(&cle_dans(IdBatiment::Fusionneur, "pompe_2"), 1.0);
    jouer(&mut etat, &fusion("pompe_2", 1), T0).unwrap();
    let dans = |o: &str| etat.stock(&cle_dans(IdBatiment::Fusionneur, o));
    assert_eq!((dans("pompe_2"), dans("pompe_3")), (0.0, 1.0));
    assert_eq!(
        jouer(&mut etat, &fusion("pompe_5", 1), T0),
        Err(Refus::GenerationTropHaute)
    );
}

/// D1630 : sur un Commandement ou une Excavation pleins, un meilleur équipement prend la place du plus ancien, même
/// quand tous les processeurs servent ; un moins bon est refusé, un robot loué reste.
#[test]
fn un_meilleur_equipement_prend_la_place_du_plus_ancien() {
    let d = donnees();
    let mut etat = base();
    etat.tutoriel = TUTO_FINI;
    etat.commandement.personnel.clear();
    let places = places_commandement_libres(d, &etat) + etat.commandement.baies.len();
    etat.commandement.baies = vec![2; places];
    etat.commandement.baies[1] = 1;
    for g in [1, 3] {
        etat.ajouter(&format!("baie_{g}"), 1.0);
    }
    let baie = |generation| Action::PoserBaie { generation };
    assert_eq!(
        jouer(&mut etat, &baie(1), T0),
        Err(Refus::PlusDePlace),
        "pas mieux que ce qui est posé"
    );
    jouer(&mut etat, &baie(3), T0).unwrap();
    assert_eq!(etat.commandement.baies.len(), places);
    assert_eq!(etat.commandement.baies[1], 3);
    assert_eq!(etat.stock("baie_1"), 2.0);

    let places = d
        .production
        .foreuse
        .places_robots(etat.niveau(IdBatiment::Foreuse));
    etat.foreuse.robots = vec![1; places];
    etat.locations = vec![crate::locations::Location {
        loue: crate::locations::Loue::Robot { generation: 1 },
        nombre: places as u32 - 1,
        fin: T0 + 86_400,
    }];
    etat.ajouter("robx_4", 2.0);
    let robot = Action::PoserRobot { generation: 4 };
    jouer(&mut etat, &robot, T0).unwrap();
    assert_eq!(etat.stock("robx_1"), 1.0);
    assert_eq!(jouer(&mut etat, &robot, T0), Err(Refus::PlusDePlace));
    assert_eq!(etat.foreuse.robots.len(), places);
}

/// D572 : avec la presse, le Chantier fabrique des pièces.
#[test]
fn la_presse_du_chantier_fabrique_des_pieces() {
    let mut etat = base();
    etat.tutoriel = TUTO_FINI;
    let commande = Action::ChoisirRecette {
        batiment: IdBatiment::Chantier,
        recette: Some("pompe_1".into()),
        quantite: Some(2),
    };
    assert_eq!(jouer(&mut etat, &commande, T0), Err(Refus::ModuleRequis));
    etat.ajouter("presse", 1.0);
    jouer(
        &mut etat,
        &Action::PoserModule {
            batiment: IdBatiment::Chantier,
            objet: "presse".into(),
        },
        T0,
    )
    .unwrap();
    jouer(&mut etat, &commande, T0).unwrap();
    let chantier = |o: &str| cle_dans(IdBatiment::Chantier, o);
    etat.ajouter(&chantier("plaque"), 40.0);
    etat.ajouter(&chantier("fil"), 20.0);
    temps::avancer(&mut etat, T0 + 10 * 3600);
    assert!((etat.stock(&chantier("pompe_1")) - 2.0).abs() < 1e-6);
    assert!((etat.stock(&chantier("plaque")) - 36.0).abs() < 1e-6);
    // D802 : les deux pompes comptent pour le classement des Workers, pas les plaques consommées.
    assert!((etat.pieces_fabriquees - 2.0).abs() < 1e-6);
}

#[test]
fn un_equipement_de_vehicule_s_ameliore() {
    let d = donnees();
    let mut etat = base();
    etat.tutoriel = TUTO_FINI;
    if etat.flottes.is_empty() {
        etat.flottes.push(Flotte::vide(etat.position(d)));
    }
    etat.flottes[0]
        .vaisseaux
        .push(Vaisseau::d_usine(d, "buggy"));
    etat.tx = 1000;
    let up = |e: &str| Action::AmeliorerEquipement {
        flotte: 0,
        position: 0,
        equipement: e.into(),
    };
    let soute = etat.flottes[0].soute_max_kg(d);
    jouer(&mut etat, &up("soute"), T0).unwrap();
    assert_eq!(etat.tx, 880);
    assert!((etat.flottes[0].soute_max_kg(d) - soute * 1.12).abs() < 1e-6);
    let stockage = etat.flottes[0].vaisseaux[0].stockage_kg(d, "veh_generateur");
    jouer(&mut etat, &up("veh_generateur"), T0).unwrap();
    let buggy = &etat.flottes[0].vaisseaux[0];
    assert_eq!(buggy.niveau(d, "veh_generateur"), 2);
    assert!((buggy.stockage_kg(d, "veh_generateur") - stockage * 1.12).abs() < 1e-6);
    assert_eq!(buggy.cout_amelioration(d, "veh_generateur"), 192);
    assert_eq!(
        jouer(&mut etat, &up("veh_combat"), T0),
        Err(Refus::ObjetAbsent)
    );
    // D969 : une recharge avant la suivante (1 min vers le niveau 2, sans Chantier plus rapide).
    assert_eq!(
        jouer(&mut etat, &up("soute"), T0),
        Err(Refus::RechargeEnCours)
    );
    let fin = etat.flottes[0].vaisseaux[0].recharges["soute"];
    assert!(fin > T0 && fin <= T0 + 60, "{}", fin - T0);
    etat.tx = 10;
    assert_eq!(
        jouer(&mut etat, &up("soute"), fin),
        Err(Refus::TxInsuffisants)
    );
    // D979 : l'Atelier des véhicules, au niveau 10, raccourcit la recharge (le Chantier ne compte plus).
    let recharge = |etat: &mut EtatBase, quand: i64| {
        etat.tx = 100_000;
        jouer(etat, &up("veh_moteur"), quand).unwrap();
        etat.flottes[0].vaisseaux[0].recharges["veh_moteur"] - quand
    };
    let mut sans = etat.clone();
    sans.batiments
        .get_mut(&IdBatiment::Chantier)
        .unwrap()
        .niveau = 20;
    sans.batiments
        .get_mut(&IdBatiment::Spatioport)
        .unwrap()
        .niveau = 0;
    let lent = recharge(&mut sans, fin);
    let mut avec = etat.clone();
    avec.batiments
        .get_mut(&IdBatiment::Spatioport)
        .unwrap()
        .niveau = 10;
    let rapide = recharge(&mut avec, fin);
    let vitesse = 1.0 + 10.0 * d.batiments.regles.atelier_vitesse_par_niveau;
    assert!(
        ((lent as f64) / vitesse - rapide as f64).abs() <= 1.0,
        "{lent} {rapide}"
    );
}

/// D123, D545 : une flotte roule ou vole ; les véhicules terrestres volent en soute, ou pas du tout.
#[test]
fn pas_de_flotte_mixte() {
    // D840 : le Cargo vole (Propulseur d'usine) et embarque un véhicule ; le Buggy roule.
    let d = donnees();
    let possible = |modeles: &[&str]| {
        let vaisseaux: Vec<_> = modeles.iter().map(|m| Vaisseau::d_usine(d, m)).collect();
        flottes::melange_possible(d, &vaisseaux)
    };
    assert!(possible(&["buggy", "buggy"]));
    assert!(possible(&["cargo", "buggy"]));
    assert!(!possible(&["cargo", "buggy", "buggy"]));
}

/// D541 : la reprise à mi-parcours rend la base qu'on aurait en jouant.
#[test]
fn la_reprise_a_mi_parcours() {
    let etat = mi_parcours("teide", T0).unwrap();
    assert_eq!(etat.tutoriel, TUTO_REGLER_CHARGE);
    assert_eq!(etat.tx, 1);
    assert_eq!(etat.degats_pct, 25.0);
    assert_eq!(etat.niveau(IdBatiment::Foreuse), 1);
    assert_eq!(etat.commandement.maintenance.len(), 2);
    assert!(etat.commandement.ia && etat.commandement.reparation);
    assert_eq!(etat.metropole, "port_selene");
    assert_eq!(etat.centrale.charge_pct, 50);
    assert!(etat.commandes.is_empty());
}

/// D538 : quoi que le joueur clique, et quel que soit le temps qu'il prend, la prise en main
/// peut toujours se finir.
#[test]
fn aucun_clic_ne_bloque_la_prise_en_main() {
    let visites = [
        LieuVisite::Centrale,
        LieuVisite::Entrepot,
        LieuVisite::Metropole,
        LieuVisite::Radio,
        LieuVisite::RadioFermee,
        LieuVisite::Planete,
        LieuVisite::RepereMission,
    ];
    let mut clics: Vec<Action> = visites.map(|lieu| Action::Visiter { lieu }).to_vec();
    for &batiment in IdBatiment::TOUS.iter() {
        clics.push(Action::Relancer { batiment });
        clics.push(Action::Ameliorer { batiment });
        clics.push(Action::Retrograder { batiment });
    }
    for piece in Piece::TOUTES {
        clics.push(Action::RetirerEquipement {
            ligne: 0,
            piece,
            place: 0,
        });
    }
    for objet in ["minerai_brut", "robx_1", "charbon"] {
        for quantite in [1.0, 50.0, 200.0] {
            let objet = objet.to_string();
            for compagnie in ["sellr", "cashcaillou"] {
                clics.push(Action::Vendre {
                    objet: objet.clone(),
                    compagnie: compagnie.into(),
                    quantite,
                });
            }
            clics.push(Action::Acheter {
                objet,
                quantite,
                ville: None,
            });
        }
    }
    for ville in ["port_selene", "val_nadir"] {
        clics.push(Action::ChoisirMetropole {
            ville: ville.into(),
        });
    }
    for mission in &donnees().missions.missions {
        clics.push(Action::SuivreMission {
            mission: mission.id.clone(),
        });
    }
    for charge_pct in [0, 50, 100, 150] {
        clics.push(Action::ReglerPuissance {
            mode: Mode::Manuel,
            charge_pct,
        });
    }
    clics.extend([
        Action::TransfererIa,
        Action::AllumerCentrale,
        Action::CommanderRepair { points: 1 },
        Action::PoserRobot { generation: 1 },
        Action::RetirerRobot { position: 0 },
        Action::ViderForeuse,
        Action::AffecterMaintenance { generation: None },
        Action::RetirerMaintenance,
        Action::ReparerBase,
        Action::RetirerCombustible {
            combustible: Combustible::Charbon,
        },
        Action::RetirerAndroide { position: 0 },
        Action::FormerFlotte {
            flotte: 0,
            position: 0,
        },
        Action::RendreVaisseau {
            flotte: 0,
            position: 0,
        },
        Action::ChargerSoute {
            flotte: 0,
            objet: "veh_turbine".into(),
            quantite: 1.0,
            position: None,
        },
        Action::MonterEquipement {
            flotte: 0,
            position: 0,
            objet: "veh_generateur".into(),
        },
        Action::DemonterEquipement {
            flotte: 0,
            position: 0,
            objet: "veh_poste".into(),
        },
        Action::Arreter { flotte: 0 },
        Action::Recuperer { flotte: 0 },
        Action::Livrer { flotte: 0 },
        Action::Decharger { flotte: 0 },
        Action::AcheterSurPlace {
            flotte: 0,
            objet: "carburant".into(),
            quantite: 1.0,
        },
        Action::PoserTourelle {
            objet: crate::armes::VIEUX_STOCK.into(),
            ligne: None,
        },
        Action::RetirerTourelle { position: 0 },
        Action::ChargerRaffinerie { kg: 1.0 },
        Action::ChargerRecycleur { kg: 1.0 },
        Action::RecyclageAuto { actif: false },
        Action::RecyclageAuto { actif: true },
    ]);
    let m = donnees().mission("caisses_perdues").unwrap();
    for [x, y] in [m.retrait, m.livraison, donnees().carte.base, [0.0, 0.0]] {
        clics.push(Action::Deplacer { flotte: 0, x, y });
    }

    let mut hasard = 12345_u64;
    let mut tirer = |max: usize| {
        hasard = hasard
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((hasard >> 33) as usize) % max
    };
    for partie in 0..150 {
        let mut etat = EtatBase::arrivee(0);
        let mut quand = 1;
        let mut gestes = 0;
        while etat.tutoriel < TUTO_LIBRE {
            for _ in 0..tirer(12) {
                quand += [1, 60, 7200][tirer(3)];
                let _ = jouer(&mut etat, &clics[tirer(clics.len())], quand);
            }
            // Les trajets se terminent avec le temps.
            if matches!(
                etat.tutoriel,
                TUTO_EN_ROUTE_MISSION | TUTO_EN_ROUTE_VILLE | TUTO_DECHARGER
            ) {
                quand += 120;
                temps::avancer(&mut etat, quand);
            }
            if etat.tutoriel < TUTO_LIBRE {
                let etape = etat.tutoriel;
                let geste = geste_attendu(donnees(), &etat);
                let fait = jouer(&mut etat, &geste, quand);
                assert!(fait.is_ok(), "partie {partie}, étape {etape} : {fait:?}");
            }
            gestes += 1;
            assert!(
                gestes < 100,
                "partie {partie} bloquée à l'étape {}",
                etat.tutoriel
            );
        }
    }
}

/// D1369 : l'ordre des étapes de la fin a changé : une partie arrêtée au milieu va quand même au bout.
#[test]
fn une_prise_en_main_commencee_avant_d1369_se_termine() {
    // 38 : l'équipe encore au Chantier ; 39 : les robots à remettre ; 40 à 43 : le crédit déjà pris ou non.
    for etape in 38..=43 {
        for pret in [false, true] {
            let mut etat = EtatBase::arrivee(0);
            let mut quand = 1;
            while etat.tutoriel < TUTO_RENTRER {
                if matches!(etat.tutoriel, TUTO_EN_ROUTE_MISSION | TUTO_EN_ROUTE_VILLE) {
                    quand += 120;
                    temps::avancer(&mut etat, quand);
                }
                let geste = geste_attendu(donnees(), &etat);
                jouer(&mut etat, &geste, quand).unwrap();
            }
            let retour = geste_attendu(donnees(), &etat);
            jouer(&mut etat, &retour, quand).unwrap();
            quand += 300;
            temps::avancer(&mut etat, quand);
            if etape >= TUTO_POSER_TOURELLES {
                etat.ajouter(crate::armes::VIEUX_STOCK, 3.0);
            }
            etat.tutoriel = etape;
            etat.pret_depart = pret;
            let reste = etat.stock("minerai_brut");
            etat.ajouter("minerai_brut", -reste);
            let ouvrir = Action::Visiter {
                lieu: LieuVisite::Planete,
            };
            jouer(&mut etat, &ouvrir, quand).unwrap();
            for _ in 0..12 {
                if etat.tutoriel >= TUTO_LIBRE {
                    break;
                }
                let geste = geste_attendu(donnees(), &etat);
                let _ = jouer(&mut etat, &geste, quand);
                let _ = jouer(&mut etat, &ouvrir, quand);
            }
            assert_eq!(etat.tutoriel, TUTO_LIBRE, "étape {etape}, crédit {pret}");
            assert!(etat.pret_depart);
        }
    }
}

/// D1530 : la prise en main finie, plus rien ne reste débranché : le Labo est relié, la Centrale peut surcadencer.
#[test]
fn la_prise_en_main_finie_ouvre_tout() {
    let (mut etat, t) = prise_en_main_jouee("teide", 1_797_206_400).expect("jouée");
    assert_eq!(etat.tutoriel, TUTO_LIBRE);
    for b in &donnees().batiments.batiments {
        assert_eq!(etat.relie(b.id), b.objet.is_none(), "{:?}", b.id);
    }
    assert!(etat.recycleur.auto);
    let pousser = Action::ReglerPuissance {
        mode: Mode::Manuel,
        charge_pct: 110,
    };
    jouer(&mut etat, &pousser, t + 3600).unwrap();
}

/// D2089 : la base d'un débutant, telle que la prise en main la laisse, vide le premier terrier d'une traite, et son robot
/// prend la mine.
#[test]
fn un_debutant_vide_le_premier_terrier() {
    for depart in [1_797_206_400, 1_797_300_000, 1_797_500_000] {
        let (mut etat, mut t) = prise_en_main_jouee("teide", depart).expect("jouée");
        t += 60;
        crate::temps::avancer(&mut etat, t);
        let poser = Action::PoserRobot { generation: 1 };
        assert_eq!(jouer(&mut etat, &poser, t), Err(Refus::Terrier));
        for vague in 1..=3 {
            let reveiller = Action::Tranchees {
                ordre: OrdreTranchees::Reveiller,
            };
            jouer(&mut etat, &reveiller, t).unwrap();
            let s = etat.tranchees.sortie.as_ref().unwrap();
            assert!(s.tenue && s.degats_pct < 1.0, "vague {vague} : {s:?}");
        }
        jouer(&mut etat, &poser, t).unwrap();
        assert_eq!(etat.foreuse.robots, vec![1]);
    }
}

/// D1531 : passer la prise en main, à n'importe quelle étape, laisse la même base que la finir.
#[test]
fn passer_la_prise_en_main_vaut_la_finir() {
    let d = donnees();
    let depart = 1_797_206_400;
    let (jouee, _) = prise_en_main_jouee("teide", depart).expect("jouée");
    let mut etat = EtatBase::arrivee_avec(d, depart);
    let mut quand = depart;
    let mut vues = std::collections::BTreeSet::new();
    while etat.tutoriel < TUTO_LIBRE {
        if vues.insert(etat.tutoriel) {
            let etape = etat.tutoriel;
            let mut p = etat.clone();
            jouer(&mut p, &Action::PasserTutoriel, quand).unwrap();
            assert_eq!(p.tutoriel, TUTO_FINI);
            assert_eq!(p.foreuse.robots, jouee.foreuse.robots, "étape {etape}");
            assert_eq!(p.tourelles, jouee.tourelles, "étape {etape}");
            assert_eq!(p.degats_pct, 0.0, "étape {etape}");
            assert_eq!(p.centrale.charge_pct, 75, "étape {etape}");
            assert!(p.pret_depart && p.prets.len() == 1, "étape {etape}");
            assert!(p.tx >= jouee.tx - 1, "étape {etape} : {} TX", p.tx);
            assert!(p.batiments.values().any(|b| b.niveau > 0), "étape {etape}");
            let fox = &p.flottes[0].vaisseaux[0];
            let modele = &jouee.flottes[0].vaisseaux[0];
            let mut pieces = fox.equipements.clone();
            pieces.sort();
            let mut attendues = modele.equipements.clone();
            attendues.sort();
            assert_eq!(pieces, attendues, "étape {etape}");
            assert_eq!(fox.contenus, modele.contenus, "étape {etape}");
            let b = bilan::calculer(&p);
            assert!(b.alimentation > 0.999, "étape {etape} : {}", b.alimentation);
        }
        let geste = geste_attendu(d, &etat);
        if jouer(&mut etat, &geste, quand).is_err() {
            quand += 20;
            temps::avancer(&mut etat, quand);
        }
    }
    assert!(vues.len() > 30);
}

/// D684 : la prise en main se joue aussi sur Aliare et sur Celean, avec leurs Métropoles.
#[test]
fn la_prise_en_main_se_joue_sur_les_autres_planetes() {
    for planete in ["aliare", "celean"] {
        let d = crate::donnees::donnees_de(planete);
        let mut etat = EtatBase::arrivee_sur(planete, 0);
        assert_eq!(etat.planete, planete);
        assert_eq!(etat.metropole, d.ville_eloignee().id);
        let mut quand = 1;
        let mut gestes = 0;
        while etat.tutoriel < TUTO_LIBRE {
            if matches!(
                etat.tutoriel,
                TUTO_EN_ROUTE_MISSION | TUTO_EN_ROUTE_VILLE | TUTO_DECHARGER
            ) {
                quand += 120;
                temps::avancer(&mut etat, quand);
            }
            let etape = etat.tutoriel;
            let geste = geste_attendu(d, &etat);
            let fait = jouer(&mut etat, &geste, quand);
            assert!(fait.is_ok(), "{planete}, étape {etape} : {fait:?}");
            gestes += 1;
            assert!(
                gestes < 200,
                "{planete} bloquée à l'étape {}",
                etat.tutoriel
            );
        }
    }
}

/// D855 : 12 places, les préinstallés y comptent ; un kit s'installe depuis l'Entrepôt, se désinstalle au
/// niveau 0 ; un préinstallé ne se désinstalle pas ; la Façonneuse est réservée aux Workers.
#[test]
fn les_batiments_en_kit_s_installent_dans_les_places() {
    let d = donnees();
    let mut etat = EtatBase::arrivee(T0);
    etat.tutoriel = TUTO_FINI;
    etat.tx = 100_000;
    assert!(!etat.relie(IdBatiment::Fonderie));
    assert_eq!(etat.places_batiments(d), (9, 12));
    assert_eq!(
        jouer(
            &mut etat,
            &Action::InstallerBatiment {
                objet: "kit_fonderie".into()
            },
            T0
        ),
        Err(Refus::ObjetAbsent)
    );
    for kit in [
        "kit_fonderie",
        "kit_recycleur",
        "kit_faconneuse",
        "kit_fusionneur",
    ] {
        etat.ajouter(kit, 1.0);
    }
    for kit in ["kit_fonderie", "kit_recycleur", "kit_faconneuse"] {
        jouer(
            &mut etat,
            &Action::InstallerBatiment { objet: kit.into() },
            T0,
        )
        .unwrap();
    }
    assert!(etat.relie(IdBatiment::Fonderie) && etat.relie(IdBatiment::Recycleur));
    assert_eq!(etat.places_batiments(d), (12, 12));
    assert_eq!(
        jouer(
            &mut etat,
            &Action::InstallerBatiment {
                objet: "kit_fusionneur".into()
            },
            T0
        ),
        Err(Refus::PlusDePlace)
    );
    assert_eq!(
        jouer(
            &mut etat,
            &Action::DesinstallerBatiment {
                batiment: IdBatiment::Raffinerie
            },
            T0
        ),
        Err(Refus::PasInstallable)
    );
    // Au niveau 1, la Fonderie ne se désinstalle pas.
    etat.batiments
        .get_mut(&IdBatiment::Fonderie)
        .unwrap()
        .niveau = 1;
    let enlever = Action::DesinstallerBatiment {
        batiment: IdBatiment::Fonderie,
    };
    assert_eq!(jouer(&mut etat, &enlever, T0), Err(Refus::NiveauPasZero));
    etat.batiments
        .get_mut(&IdBatiment::Fonderie)
        .unwrap()
        .niveau = 0;
    jouer(&mut etat, &enlever, T0).unwrap();
    assert!(!etat.relie(IdBatiment::Fonderie));
    assert_eq!(etat.stock("kit_fonderie"), 1.0);
    jouer(
        &mut etat,
        &Action::InstallerBatiment {
            objet: "kit_fusionneur".into(),
        },
        T0,
    )
    .unwrap();
    // Le Commandement au niveau 10 ouvre une place de plus.
    etat.batiments
        .get_mut(&IdBatiment::Commandement)
        .unwrap()
        .niveau = 10;
    assert_eq!(etat.places_batiments(d), (12, 13));
    // La Façonneuse est un bâtiment de ligue : son kit est réservé aux Workers.
    let acheter = Action::Acheter {
        objet: "kit_faconneuse".into(),
        quantite: 1.0,
        ville: None,
    };
    assert_eq!(jouer(&mut etat, &acheter, T0), Err(Refus::ReserveLigue));
    etat.ligue = Some(crate::types::Ligue::Worker);
    jouer(&mut etat, &acheter, T0).unwrap();
    assert_eq!(etat.commandes[0].objet, "kit_faconneuse");
}

/// D1149 : l'Assembleuse assemble les recettes de la maquette : un circuit = une plaque, deux câbles bleus, deux vis.
#[test]
fn l_assembleuse_assemble_un_circuit() {
    let d = crate::donnees::donnees();
    let mut etat = base();
    // D1475 : sans plan qui s'en serve, une matière reste à l'Entrepôt.
    etat.ajouter("plaque", 1.0);
    let sans_plan = Action::Charger {
        batiment: IdBatiment::Assembleuse,
        objet: "plaque".into(),
        quantite: 1.0,
    };
    assert_eq!(jouer(&mut etat, &sans_plan, T0), Err(Refus::PlanRequis));
    etat.ajouter("plaque", -1.0);
    jouer(
        &mut etat,
        &Action::ChoisirRecette {
            batiment: IdBatiment::Assembleuse,
            recette: Some("circuit".into()),
            quantite: Some(8),
        },
        T0,
    )
    .unwrap();
    for (objet, q) in [("plaque", 2.0), ("cable_b", 4.0), ("vis", 4.0)] {
        etat.ajouter(objet, q);
        jouer(
            &mut etat,
            &Action::Charger {
                batiment: IdBatiment::Assembleuse,
                objet: objet.into(),
                quantite: q,
            },
            T0,
        )
        .unwrap();
    }
    temps::avancer_avec(d, &mut etat, T0 + 4 * 3600);
    let dans = |o: &str| etat.stock(&crate::etat::cle_dans(IdBatiment::Assembleuse, o));
    // D1602 : quatre circuits par plaque.
    assert!((dans("circuit") - 8.0).abs() < 1e-6, "{}", dans("circuit"));
    assert!(dans("plaque") < 1e-6 && dans("vis") < 1e-6);
}

/// D1176 (Preda, 17/12, Q-K226 : « les moules se fabriquent au Constructeur ») : le Constructeur fait un moule disque
/// comme un atelier ; l'Assembleuse ne fait plus de moules. D1187 : pour un Worker seulement.
#[test]
fn le_constructeur_fait_les_moules() {
    let d = crate::donnees::donnees();
    let mut etat = base();
    if !etat.installe(IdBatiment::Constructeur) {
        etat.installes.push(IdBatiment::Constructeur);
    }
    assert!(!d
        .production
        .assembleuse
        .recettes
        .iter()
        .any(|r| r.sortie.starts_with("moule_")));
    let recette = d
        .production
        .constructeur
        .recettes
        .iter()
        .find(|r| r.id == "moule_disque")
        .unwrap();
    // D1187 (Q-K271) : les moules, aux Workers seulement.
    let commande = Action::ChoisirRecette {
        batiment: IdBatiment::Constructeur,
        recette: Some("moule_disque".into()),
        quantite: Some(1),
    };
    assert_eq!(
        jouer(&mut etat.clone(), &commande, T0),
        Err(Refus::LigueRequise)
    );
    etat.ligue = Some(crate::types::Ligue::Worker);
    jouer(
        &mut etat,
        &Action::ChoisirRecette {
            batiment: IdBatiment::Constructeur,
            recette: Some("moule_disque".into()),
            quantite: Some(1),
        },
        T0,
    )
    .unwrap();
    for i in &recette.entrees {
        etat.ajouter(&i.objet, i.quantite);
        jouer(
            &mut etat,
            &Action::Charger {
                batiment: IdBatiment::Constructeur,
                objet: i.objet.clone(),
                quantite: i.quantite,
            },
            T0,
        )
        .unwrap();
    }
    temps::avancer_avec(d, &mut etat, T0 + 4 * 3600);
    let dans = |o: &str| etat.stock(&crate::etat::cle_dans(IdBatiment::Constructeur, o));
    assert!(
        (dans("moule_disque") - 1.0).abs() < 1e-6,
        "{}",
        dans("moule_disque")
    );
}

/// D862 : les munitions, par les Workers seulement ; D1149 : à l'Assembleuse.
#[test]
fn les_munitions_aux_workers() {
    let mut etat = base();
    let choisir = Action::ChoisirRecette {
        batiment: IdBatiment::Assembleuse,
        recette: Some("munitions_percante".into()),
        quantite: None,
    };
    assert_eq!(jouer(&mut etat, &choisir, T0), Err(Refus::LigueRequise));
    etat.ligue = Some(crate::types::Ligue::Worker);
    jouer(&mut etat, &choisir, T0).unwrap();
    assert_eq!(
        etat.assembleuse.recette.as_deref(),
        Some("munitions_percante")
    );
}
