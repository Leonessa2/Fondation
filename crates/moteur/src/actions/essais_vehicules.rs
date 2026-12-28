//! Essais de la prise en main jouée, des vaisseaux et des déchargements.

use super::*;

mod prise_en_main_du_simulateur {
    /// D871 : le simulateur d'équilibrage joue toute la prise en main ; elle doit aboutir au jeu libre.
    #[test]
    fn la_prise_en_main_se_joue_jusqu_au_bout() {
        let (etat, fin) = super::prise_en_main_jouee("teide", 1_797_206_400).expect("jouée");
        assert_eq!(etat.tutoriel, crate::etat::TUTO_LIBRE);
        assert!(fin > 1_797_206_400);
    }
}

mod sortie_de_prise_en_main {
    /// D1195 : à la sortie de la prise en main, le Fox a son réservoir plein et peut partir.
    #[test]
    fn le_fox_sort_de_la_prise_en_main_le_reservoir_plein() {
        let (etat, _) = super::prise_en_main_jouee("teide", 1_797_206_400).expect("jouée");
        let d = etat.donnees();
        let fox = etat.flottes.first().expect("le Fox");
        assert!(fox.reservoir_max_kg(d) > 0.0);
        assert!(fox.liquides_kg(d) + d.poids_kg("carburant") > fox.reservoir_max_kg(d));
        assert!(fox.carburant_utilisable(d).is_some());
        assert!(fox.debordee(d).is_ok());
    }
}

mod decharger_un_objet {
    use super::*;

    /// D1196 : au Quai, on décharge une quantité choisie : le carburant du Réservoir va à la Cuve (pas à la Centrale), un
    /// objet à l'Entrepôt ; on ne décharge pas plus qu'il n'y a à bord.
    #[test]
    fn on_decharge_une_quantite_choisie_de_la_cuve_a_la_cuve() {
        let (mut etat, t) = prise_en_main_jouee("teide", 1_797_206_400).expect("jouée");
        let d = etat.donnees();
        let a_bord = etat.flottes[0]
            .soute
            .get("carburant")
            .copied()
            .unwrap_or(0.0);
        assert!(a_bord >= 100.0);
        let cuve = etat.stock("carburant");
        let centrale = etat.centrale.stock_total_kg();
        jouer(
            &mut etat,
            &Action::DechargerObjet {
                flotte: 0,
                objet: "carburant".into(),
                quantite: 100.0,
                position: None,
            },
            t,
        )
        .expect("déchargé");
        assert!((etat.stock("carburant") - cuve - 100.0).abs() < 1e-6);
        assert!((etat.centrale.stock_total_kg() - centrale).abs() < 1e-6);
        let reste = etat.flottes[0]
            .soute
            .get("carburant")
            .copied()
            .unwrap_or(0.0);
        assert!((a_bord - 100.0 - reste).abs() < 1e-6);
        // Puis on le recharge, de la Cuve au Réservoir.
        jouer(
            &mut etat,
            &Action::ChargerSoute {
                flotte: 0,
                objet: "carburant".into(),
                quantite: 100.0,
                position: None,
            },
            t,
        )
        .expect("rechargé");
        assert!((etat.flottes[0].soute["carburant"] - a_bord).abs() < 1e-6);
        // Pas plus qu'à bord.
        let trop = Action::DechargerObjet {
            flotte: 0,
            objet: "carburant".into(),
            quantite: a_bord + 1.0,
            position: None,
        };
        assert_eq!(jouer(&mut etat, &trop, t), Err(Refus::ObjetAbsent));
        let _ = d;
    }
}

mod renommer_un_vaisseau {
    use super::*;

    /// D1197 : on renomme un véhicule ; un nom vide lui rend celui de son modèle ; pas plus de 24 caractères.
    #[test]
    fn on_renomme_un_vehicule() {
        let (mut etat, t) = prise_en_main_jouee("teide", 1_797_206_400).expect("jouée");
        let renommer = |nom: &str| Action::RenommerVaisseau {
            flotte: 0,
            position: 0,
            nom: nom.into(),
        };
        jouer(&mut etat, &renommer("  Renard roux "), t).expect("renommé");
        assert_eq!(
            etat.flottes[0].vaisseaux[0].nom.as_deref(),
            Some("Renard roux")
        );
        assert_eq!(
            jouer(&mut etat, &renommer(&"x".repeat(NOM_VAISSEAU_MAX + 1)), t),
            Err(Refus::DemandeInvalide)
        );
        jouer(&mut etat, &renommer(""), t).expect("nom effacé");
        assert_eq!(etat.flottes[0].vaisseaux[0].nom, None);
    }
}

mod raffinerie_lente_sur_les_roches {
    use super::*;

    /// D1197 : la Raffinerie traite une roche brute à `part_roches` de son débit, le minerai brut à plein.
    #[test]
    fn la_roche_brute_se_raffine_lentement() {
        let mesure = |objet: &str| {
            let (mut etat, t) = prise_en_main_jouee("teide", 1_797_206_400).expect("jouée");
            etat.ajouter(objet, 1000.0);
            let charger = Action::Charger {
                batiment: IdBatiment::Raffinerie,
                objet: objet.into(),
                quantite: 1000.0,
            };
            jouer(&mut etat, &charger, t).expect("chargé");
            let cle = cle_dans(IdBatiment::Raffinerie, objet);
            let avant = etat.stock(&cle);
            temps::avancer(&mut etat, t + 3600);
            avant - etat.stock(&cle)
        };
        let d = crate::donnees::donnees_de("teide");
        let roche = mesure("roche_brute");
        let minerai = mesure("minerai_brut");
        assert!(roche > 0.0);
        assert!((roche / minerai - d.production.raffinerie.part_roches).abs() < 0.02);
        // Une tonne de roche brute demande plus d'une demi-journée au niveau d'arrivée.
        assert!(1000.0 / roche > 12.0);
    }
}

mod decharger_en_surcharge {
    use super::*;

    /// D1450 : on décharge toujours, même au-delà de la limite de l'Entrepôt : il passe en surcharge, son état et celui de la
    /// colonie baissent ; le carburant reste dans la Cuve du véhicule.
    #[test]
    fn on_decharge_meme_quand_l_entrepot_deborde() {
        let (mut etat, t) = prise_en_main_jouee("teide", 1_797_206_400).expect("jouée");
        let d = etat.donnees();
        let plein = limite_entrepot_kg(d, &etat) - etat.poids_entrepot_kg(d);
        etat.ajouter("ferraille", (plein / d.poids_kg("ferraille")).floor());
        let avant = crate::bilan::calculer(&etat);
        let essence = etat.flottes[0].liquides_kg(d);
        assert!(essence > 0.0);
        etat.flottes[0].soute.insert("ferraille".into(), 300.0);
        jouer(&mut etat, &Action::Decharger { flotte: 0 }, t).expect("déchargé");
        assert!(etat.poids_entrepot_kg(d) > limite_entrepot_kg(d, &etat));
        assert_eq!(etat.flottes[0].liquides_kg(d), essence);
        let apres = crate::bilan::calculer(&etat);
        assert!(apres.entrepot_surcharge_pct > avant.entrepot_surcharge_pct);
        assert!(apres.etat_base_pct < avant.etat_base_pct);
        // Objet par objet aussi ; un achat, lui, attend de la place.
        etat.flottes[0].soute.insert("ferraille".into(), 10.0);
        let un = Action::DechargerObjet {
            flotte: 0,
            objet: "ferraille".into(),
            quantite: 10.0,
            position: None,
        };
        jouer(&mut etat, &un, t).expect("déchargé");
        assert_eq!(
            place_commande(d, &etat, &[("ferraille", 1.0)]),
            Err(Refus::EntrepotPlein)
        );
    }

    /// D1450 : le carburant est dans la Cuve : sans elle, pas de contenance, et le véhicule ne part pas ; améliorée, elle
    /// contient plus.
    #[test]
    fn la_cuve_porte_le_carburant() {
        let d = crate::donnees::donnees();
        let mut fox = Vaisseau::d_usine(d, "buggy");
        assert!(fox.complet(d));
        assert_eq!(fox.reservoir_max_kg(d), 500.0);
        fox.niveaux.insert(crate::flottes::CUVE.into(), 2);
        assert!(fox.reservoir_max_kg(d) > 500.0);
        fox.equipements.retain(|e| e != crate::flottes::CUVE);
        assert_eq!(fox.reservoir_max_kg(d), 0.0);
        assert!(!fox.complet(d));
    }
}

mod surcharge_au_quai {
    use super::*;

    /// D1197, D1438 : on surcharge la soute jusqu'à une limite ; la flotte part quand même, moins vite ; allégée, elle va
    /// comme pleine.
    #[test]
    fn une_flotte_surchargee_va_moins_vite() {
        let (mut etat, t) = prise_en_main_jouee("teide", 1_797_206_400).expect("jouée");
        let d = etat.donnees();
        let place = etat.flottes[0].soute_max_kg(d) - etat.flottes[0].fret_kg(d);
        let n = (place / d.poids_kg("ferrite")).floor() + 10.0;
        etat.ajouter("ferrite", n);
        let charger = Action::ChargerSoute {
            flotte: 0,
            objet: "ferrite".into(),
            quantite: n,
            position: None,
        };
        jouer(&mut etat, &charger, t).expect("surchargée");
        assert_eq!(etat.flottes[0].surcharge_pct(d), 10.0);
        assert_eq!(etat.flottes[0].depart_possible(d), Ok(()));
        let lente = etat.flottes[0].vitesse_route_kmh(d);
        let alleger = Action::DechargerObjet {
            flotte: 0,
            objet: "ferrite".into(),
            quantite: 10.0,
            position: None,
        };
        jouer(&mut etat, &alleger, t).expect("allégée");
        assert_eq!(etat.flottes[0].surcharge_pct(d), 0.0);
        let pleine = etat.flottes[0].vitesse_route_kmh(d);
        assert!((lente - 0.9 * pleine).abs() < 0.05, "{lente} {pleine}");
        // Au-delà de la limite, refusé.
        let trop =
            etat.flottes[0].soute_max_kg(d) * (2.0 + d.flottes.regles.surcharge_soute_pct / 100.0);
        etat.ajouter("ferrite", trop);
        let charger = Action::ChargerSoute {
            flotte: 0,
            objet: "ferrite".into(),
            quantite: trop.floor(),
            position: None,
        };
        assert_eq!(jouer(&mut etat, &charger, t), Err(Refus::SoutePleine));
    }

    /// D1438 : une flotte pleine ramasse quand même, en surcharge ; le Réservoir ne déborde pas ; puis on jette ce qu'on
    /// veut, à la quantité voulue, sauf ce qui ne se perd jamais.
    #[test]
    fn pleine_elle_ramasse_puis_on_jette() {
        let (mut etat, t) = prise_en_main_jouee("teide", 1_797_206_400).expect("jouée");
        let d = etat.donnees();
        let ici = etat.position(d);
        let loin = [ici[0] + 200.0, ici[1] + 200.0];
        let f = &mut etat.flottes[0];
        f.position = loin;
        let place = f.soute_max_kg(d) - f.fret_kg(d);
        *f.soute.entry("ferrite".into()).or_insert(0.0) += place / d.poids_kg("ferrite");
        let point = |contenu: &[(&str, f64)]| crate::interet::PointInteret {
            prive: false,
            quete: None,
            course: None,
            entame: None,
            numero: 1,
            sorte: "conteneur".into(),
            point: loin,
            equipier: String::new(),
            expire: t + 1_000,
            repere: t,
            contenu: contenu.iter().map(|(o, q)| (o.to_string(), *q)).collect(),
            tempete: None,
        };
        recuperer_dans(
            d,
            &mut etat,
            0,
            &point(&[("teidite", 5.0), ("carburant", 1e6)]),
        )
        .expect("ramassé en surcharge");
        let f = &etat.flottes[0];
        assert!(f.surcharge_pct(d) >= 10.0);
        assert!((f.liquides_kg(d) - f.reservoir_max_kg(d)).abs() < 1e-3);
        assert_eq!(f.depart_possible(d), Ok(()));
        // Rien d'autre que du liquide, Réservoir plein : le point reste là.
        let seul = recuperer_dans(d, &mut etat, 0, &point(&[("carburant", 10.0)]));
        assert_eq!(seul, Err(Refus::ReservoirPlein));
        let jeter = |objet: &str, quantite: f64| Action::JeterObjet {
            flotte: 0,
            objet: objet.into(),
            quantite,
            position: Some(0),
        };
        let avant = etat.flottes[0].soute["ferrite"];
        jouer(&mut etat, &jeter("ferrite", 6.0), t).expect("jeté");
        assert!((etat.flottes[0].soute["ferrite"] - (avant - 6.0)).abs() < 1e-6);
        assert_eq!(etat.flottes[0].surcharge_pct(d), 0.0);
        assert_eq!(
            jouer(&mut etat, &jeter("ferrite", 1e6), t),
            Err(Refus::ObjetAbsent)
        );
        etat.flottes[0].soute.insert("survivant".into(), 1.0);
        assert_eq!(
            jouer(&mut etat, &jeter("survivant", 1.0), t),
            Err(Refus::DemandeInvalide)
        );
    }
}
