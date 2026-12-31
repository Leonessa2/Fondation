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

mod equilibre_des_vehicules {
    use super::*;

    /// Un véhicule qui a tout : chaque équipement que son châssis accepte, au niveau donné, plein du plus lourd qu'il prenne.
    fn tout_equipe(d: &Donnees, modele: &str, niveau: u32, pilote: &str) -> Vaisseau {
        let fiche = d.flottes.vaisseau(modele).unwrap();
        let mut v = Vaisseau::carcasse(modele);
        for e in &d.flottes.equipements {
            let refuse = |s: &Vec<String>| !s.iter().any(|m| m == modele);
            let autre = e.propulsion.is_some() && e.propulsion != Some(fiche.usine);
            if !e.unite && !autre && !e.sur.as_ref().is_some_and(refuse) {
                v.equipements.push(e.id.clone());
                v.niveaux.insert(e.id.clone(), niveau);
            }
        }
        v.niveaux.insert(flottes::SOUTE.into(), niveau);
        v.ranger(d, pilote).unwrap();
        for id in v.equipements.clone() {
            let mut objets = d.flottes.equipement(&id).unwrap().accepte.clone();
            objets.retain(|o| id != "veh_poste" && d.objet(o).is_some());
            objets.sort_by(|a, b| d.poids_kg(b).total_cmp(&d.poids_kg(a)));
            for o in objets {
                while v.ranger(d, &o).is_ok() {}
            }
        }
        v
    }

    /// D2019 (Preda, 28/12 : « une fois tous ses bâtiments installés, la configuration globale ne permet pas d'être dans le
    /// vert ») : chaque châssis, tout équipé et chargé à plein, a assez de CPU, de MW et de portance, avec n'importe quel pilote.
    #[test]
    fn tout_equipe_un_vehicule_est_dans_le_vert() {
        let d = crate::donnees::donnees();
        let mut rates = Vec::new();
        for f in d.flottes.vaisseaux.iter().filter(|f| !f.unite) {
            for niveau in [1, 2, 5, 10, 20, 40] {
                for pilote in ["ia_bord", "androide_1", "graham", "baie_1"] {
                    let v = tout_equipe(d, &f.id, niveau, pilote);
                    let mut flotte = Flotte::vide([0.0, 0.0]);
                    flotte.vaisseaux.push(v);
                    let mut charger = |objet: &str, kg: f64| {
                        *flotte.soute.entry(objet.to_string()).or_insert(0.0) += kg;
                    };
                    let v = &flotte.vaisseaux[0];
                    let (fret, poste, cuve) = (
                        v.soute_max_kg(d),
                        v.munitions_max_kg(d),
                        v.reservoir_max_kg(d),
                    );
                    charger("ferraille", fret / d.poids_kg("ferraille"));
                    charger("munitions_normale", poste / d.poids_kg("munitions_normale"));
                    charger("carburant", cuve / d.poids_kg("carburant"));
                    if let Err(e) = flotte.depart_possible(d) {
                        let v = &flotte.vaisseaux[0];
                        rates.push(format!(
                            "{} niveau {niveau} {pilote} : {e:?}, {:.0} kg de carcasse déduite, soulève {:.0}, porte {:.0}",
                            f.id,
                            v.masse_kg(d) - d.poids_kg(&f.id),
                            v.portance_kg(d),
                            fret + poste + cuve
                        ));
                    }
                }
            }
        }
        assert!(rates.is_empty(), "{}", rates.join("\n"));
    }

    /// D2027 (Preda, 29/12, « le chasseur a toujours un problème de charge ») : un Propulseur vide soulève quand même, et ce qui
    /// manque est son moteur ; le niveau du Propulseur fait monter la charge.
    #[test]
    fn un_propulseur_sans_moteur_manque_de_moteur_pas_de_charge() {
        let d = crate::donnees::donnees();
        let mut v = Vaisseau::d_usine(d, "chasseur");
        let soulevee = v.portance_kg(d);
        v.contenus.get_mut("veh_turbine").unwrap().clear();
        assert!((v.portance_kg(d) - soulevee).abs() < 1e-9);
        assert!(v.sans_moteur(d));
        assert_eq!(v.fonctionne(d), Err(Refus::VehiculeIncomplet));
        v.ranger(d, "moteur_z8").unwrap();
        assert_eq!(v.fonctionne(d), Ok(()));
        v.niveaux.insert("veh_turbine".into(), 5);
        assert!(v.portance_kg(d) > soulevee);
        // Sans propulsion du tout, il ne reste que le châssis.
        v.equipements.retain(|e| e != "veh_turbine");
        assert!((v.portance_kg(d) - 200.0).abs() < 1e-9);
    }

    /// D2019 : une baie de calcul pilote aussi un véhicule ; une seule à la fois.
    #[test]
    fn une_baie_de_calcul_pilote() {
        let d = crate::donnees::donnees();
        let mut v = Vaisseau::d_usine(d, "chasseur");
        v.contenus.get_mut("veh_poste").unwrap().clear();
        assert!(v.fonctionne(d).is_err());
        v.ranger(d, "baie_1").unwrap();
        assert_eq!(v.fonctionne(d), Ok(()));
        assert!(v.ranger(d, "baie_2").is_err());
    }
}

mod a_la_base {
    use super::*;

    const T: i64 = 1_797_206_400;

    /// Une flotte de ces modèles à la base, en jeu libre.
    fn colon(modeles: &[&str]) -> EtatBase {
        let d = crate::donnees::donnees();
        let mut etat = EtatBase::neuve(T);
        etat.tutoriel = TUTO_LIBRE;
        etat.commandement.maintenance.clear();
        let mut f = Flotte::vide(etat.position(d));
        for m in modeles {
            f.vaisseaux.push(Vaisseau::d_usine(d, m));
        }
        etat.flottes = vec![f];
        etat
    }

    /// D2016 : à la base, une flotte et le Spatioport se réparent comme la colonie, plus vite avec des ROBX en maintenance ;
    /// ailleurs, non.
    #[test]
    fn les_vehicules_se_reparent_a_la_base() {
        let d = crate::donnees::donnees();
        let c = &d.production.commandement;
        let mut etat = colon(&["buggy"]);
        etat.flottes[0].vaisseaux[0].degats_pct = 90.0;
        let mut hangar = Vaisseau::d_usine(d, "chasseur");
        hangar.degats_pct = 90.0;
        etat.hangar = vec![hangar];
        let mut aidee = etat.clone();
        aidee.commandement.maintenance = vec![1, 1];
        let mut loin = etat.clone();
        loin.flottes[0].position[0] += 500.0;
        for e in [&mut etat, &mut aidee, &mut loin] {
            crate::temps::avancer_avec(d, e, T + 3600);
        }
        let seule = c.reparation_seule_pct_h;
        let degats = |e: &EtatBase| (e.flottes[0].vaisseaux[0].degats_pct, e.hangar[0].degats_pct);
        assert!((degats(&etat).0 - (90.0 - seule)).abs() < 1e-6);
        assert!((degats(&etat).1 - (90.0 - seule)).abs() < 1e-6);
        let vite = 90.0 - seule - 2.0 * c.maintenance_pct_h;
        assert!((degats(&aidee).0 - vite).abs() < 1e-6);
        assert_eq!(degats(&loin).0, 90.0);
    }

    /// D2038 : un châssis nu, ses pièces à l'Entrepôt : un seul geste le monte, l'arme, et fait son plein ; il peut partir.
    /// Sans rien pour lui, le geste ne se propose pas ; un Poste de combat sans tourelle ne se monte pas.
    #[test]
    fn un_seul_geste_monte_et_arme_un_vehicule() {
        let d = crate::donnees::donnees();
        for modele in ["buggy", "chasseur"] {
            let mut etat = colon(&[]);
            etat.flottes[0].vaisseaux = vec![Vaisseau::carcasse(modele)];
            etat.entrepot.clear();
            let geste = Action::EquiperVehicule {
                flotte: 0,
                position: 0,
            };
            assert_eq!(jouer(&mut etat, &geste, T), Err(Refus::ObjetAbsent));
            etat.entrepot.insert("veh_combat".into(), 1.0);
            assert!(pieces_utiles(d, &etat, 0, 0).is_empty());
            for (objet, q) in [
                ("veh_poste", 1.0),
                ("veh_generateur", 1.0),
                ("veh_quai", 1.0),
                ("veh_cuve", 1.0),
                ("veh_turbine", 1.0),
                ("veh_moteur", 1.0),
                ("moteur_z8", 1.0),
                ("moteur_m4", 1.0),
                ("cellule_energie", 3.0),
                ("baie_1", 2.0),
                ("graham", 1.0),
                ("tourelle_normale_1", 2.0),
                ("munitions_normale", 100.0),
            ] {
                etat.entrepot.insert(objet.into(), q);
            }
            jouer(&mut etat, &geste, T).unwrap();
            let v = &etat.flottes[0].vaisseaux[0];
            assert!(v.fonctionne(d).is_ok() && v.arme(d), "{modele} : {v:?}");
            assert_eq!(
                etat.entrepot["graham"], 1.0,
                "un équipier passe après les machines"
            );
            assert!(etat.flottes[0].soute["munitions_normale"] > 0.0);
            assert!(pieces_utiles(d, &etat, 0, 0).is_empty());
        }
    }

    /// D2076 : « Équiper » n'installe jamais un équipier : Savanah montait en silence dans un Chasseur sans CPU, qui se mettait
    /// à repérer des gisements.
    #[test]
    fn equiper_ne_fait_pas_monter_un_equipier() {
        let d = crate::donnees::donnees();
        let mut etat = colon(&[]);
        etat.flottes[0].vaisseaux = vec![Vaisseau::carcasse("chasseur")];
        etat.entrepot.clear();
        for (objet, q) in [
            ("veh_poste", 1.0),
            ("veh_generateur", 1.0),
            ("veh_quai", 1.0),
            ("veh_cuve", 1.0),
            ("veh_turbine", 1.0),
            ("cellule_energie", 3.0),
            ("baie_1", 2.0),
            ("charly", 1.0),
            ("graham", 1.0),
        ] {
            etat.entrepot.insert(objet.into(), q);
        }
        let pieces = pieces_utiles(d, &etat, 0, 0);
        assert!(pieces.contains(&"veh_poste".to_string()));
        assert!(!pieces.iter().any(|o| o == "charly" || o == "graham"));
        let geste = Action::EquiperVehicule {
            flotte: 0,
            position: 0,
        };
        jouer(&mut etat, &geste, T).unwrap();
        assert_eq!(etat.entrepot["charly"], 1.0);
        assert_eq!(etat.entrepot["graham"], 1.0);
    }

    /// D2017, D2018 : le plein complet remplit la Cuve et le Poste de combat ; les munitions n'y prennent pas la place du
    /// Stockage et ne se déchargent pas avec le reste ; une seconde fois, il n'y a rien à faire.
    #[test]
    fn le_plein_complet_remplit_la_cuve_et_le_poste_de_combat() {
        let d = crate::donnees::donnees();
        for repartir in [true, false] {
            let mut etat = colon(&["buggy", "buggy"]);
            etat.flottes[0].repartir = repartir;
            for v in &mut etat.flottes[0].vaisseaux {
                v.equipements.push("veh_combat".into());
                v.ranger(d, "tourelle_normale_1").unwrap();
            }
            etat.ajouter("carburant", 5_000.0);
            etat.ajouter("munitions_normale", 5_000.0);
            etat.ajouter("ferraille", 10.0);
            let plein = Action::RemplirReservoir { flotte: 0 };
            jouer(&mut etat, &plein, T).unwrap();
            let f = &etat.flottes[0];
            assert_eq!(f.liquides_kg(d), f.reservoir_max_kg(d));
            assert_eq!(f.munitions_max_kg(d), 400.0);
            assert_eq!(f.munitions_au_poste_kg(d), 400.0);
            assert!(f.fret_kg(d).abs() < 1e-6);
            assert_eq!(jouer(&mut etat, &plein, T), Err(Refus::ReservoirPlein));
            let charger = Action::ChargerSoute {
                flotte: 0,
                objet: "ferraille".into(),
                quantite: 10.0,
                position: None,
            };
            jouer(&mut etat, &charger, T).unwrap();
            jouer(&mut etat, &Action::Decharger { flotte: 0 }, T).unwrap();
            let f = &etat.flottes[0];
            assert!((f.munitions_au_poste_kg(d) - 400.0).abs() < 1e-6);
            assert!(!f.soute.contains_key("ferraille"));
            assert_eq!(etat.stock("ferraille"), 10.0);
        }
    }

    /// D2017 : une escouade reçoit ses munitions et ses rations, dans la place de son sac.
    #[test]
    fn le_plein_complet_d_une_escouade() {
        let d = crate::donnees::donnees();
        let mut etat = colon(&["predaciens"]);
        let v = &mut etat.flottes[0].vaisseaux[0];
        for o in ["sac_dos_1", "arme_normale_1", "bottes"] {
            let _ = v.ranger(d, o);
        }
        etat.ajouter("munitions_normale", 500.0);
        etat.ajouter("ration", 50.0);
        jouer(&mut etat, &Action::RemplirReservoir { flotte: 0 }, T).unwrap();
        let f = &etat.flottes[0];
        let u = &d.flottes.unites;
        assert!(f.soute["ration"] >= u.plein_rations);
        assert!(f.soute["munitions_normale"] >= u.plein_combats * u.munitions_kg);
        assert!(f.fret_kg(d) <= f.soute_max_kg(d) + 1e-6);
    }
}

mod retirer_une_munition {
    use super::*;

    /// D2024 : au Périmètre, un seul type de munitions s'en va ; les autres restent.
    #[test]
    fn on_retire_un_seul_type_de_munitions() {
        let t = 1_797_206_400;
        let mut etat = EtatBase::neuve(t);
        etat.tutoriel = TUTO_LIBRE;
        for m in [
            "perimetre:munitions_normale",
            "perimetre:munitions_percante",
        ] {
            etat.ajouter(m, 40.0);
        }
        let avant = etat.stock("munitions_percante");
        let retirer = Action::Vider {
            batiment: IdBatiment::Perimetre,
            partie: None,
            objet: Some("munitions_percante".into()),
        };
        jouer(&mut etat, &retirer, t).unwrap();
        assert_eq!(etat.stock("munitions_percante"), avant + 40.0);
        assert_eq!(etat.stock("perimetre:munitions_percante"), 0.0);
        assert_eq!(etat.stock("perimetre:munitions_normale"), 40.0);
        assert_eq!(jouer(&mut etat, &retirer, t), Err(Refus::ObjetAbsent));
    }
}
