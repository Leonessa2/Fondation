//! D1600 : d'où vient chaque objet, et à quoi il sert. Le graphe complet de la fabrication, tiré des données : il garantit
//! (tests) qu'un Worker peut tout faire à partir de la roche, des trouvailles de ses flottes et de ses machines, et que
//! rien de ce qu'il fait n'est sans usage.

use std::collections::{BTreeMap, BTreeSet};

use crate::donnees::{Donnees, Ingredient, RecetteFaconneuse};
use crate::types::{IdBatiment, Ligue};

/// Une façon d'obtenir un objet.
#[derive(Debug, Clone, PartialEq)]
pub enum Voie {
    /// La roche que l'Excavation remonte.
    Excavation,
    /// Un bâtiment le fait, à partir de ces matières ; `rendu` : ce qu'il en sort pour ces quantités.
    Fabrique {
        batiment: IdBatiment,
        recette: String,
        entrees: Vec<Ingredient>,
        rendu: f64,
        ligue: Option<Ligue>,
    },
    /// Une enseigne le vend.
    Enseigne {
        compagnie: String,
        prix_tx: f64,
        ligue: Option<Ligue>,
    },
    /// Le camp du marché noir le vend.
    MarcheNoir { prix_tx: f64 },
    /// Une flotte le ramasse sur la carte (épave, conteneur, trésor, camp…).
    Trouvaille { source: String },
    /// Un lieu de la carte le vend (mine, ferme, raffinerie…).
    Lieu { id: String, prix_tx: f64 },
    /// Offert à l'adhésion à une ligue.
    Cadeau { ligue: Ligue },
}

fn recettes(d: &Donnees) -> Vec<(IdBatiment, &RecetteFaconneuse)> {
    let p = &d.production;
    p.assembleuse
        .recettes
        .iter()
        .map(|r| (IdBatiment::Assembleuse, r))
        .chain(
            p.constructeur
                .recettes
                .iter()
                .map(|r| (IdBatiment::Constructeur, r)),
        )
        .chain(
            p.chantier
                .recettes
                .iter()
                .map(|r| (IdBatiment::Chantier, r)),
        )
        .collect()
}

/// Toutes les façons d'obtenir chaque objet.
pub fn voies(d: &Donnees) -> BTreeMap<String, Vec<Voie>> {
    let p = &d.production;
    let mut v: BTreeMap<String, Vec<Voie>> = BTreeMap::new();
    let mut mettre = |objet: &str, voie: Voie| v.entry(objet.to_string()).or_default().push(voie);
    let un = |objet: &str, quantite: f64| Ingredient {
        objet: objet.to_string(),
        quantite,
    };
    for n in &p.foreuse.profondeur.sous_sol {
        for roche in n.roches.keys() {
            mettre(roche, Voie::Excavation);
        }
    }
    for r in d.roches.roches.iter().filter(|r| r.sous_sol > 0.0) {
        for s in &r.sorties {
            mettre(
                &s.objet,
                Voie::Fabrique {
                    batiment: IdBatiment::Raffinerie,
                    recette: r.id.clone(),
                    entrees: vec![un(&r.id, 1.0)],
                    rendu: s.part,
                    ligue: None,
                },
            );
        }
    }
    for m in &p.raffinerie.matieres {
        for s in &m.sorties {
            mettre(
                &s.objet,
                Voie::Fabrique {
                    batiment: IdBatiment::Raffinerie,
                    recette: m.entree.clone(),
                    entrees: vec![un(&m.entree, 1.0)],
                    rendu: s.part,
                    ligue: None,
                },
            );
        }
    }
    for r in &p.fonderie.recettes {
        mettre(
            &r.sortie,
            Voie::Fabrique {
                batiment: IdBatiment::Fonderie,
                recette: r.id.clone(),
                entrees: vec![un(&r.entree, p.fonderie.kg(r))],
                rendu: 1.0,
                ligue: None,
            },
        );
    }
    let cat = &d.faconneuse_lignes;
    for piece in &cat.piece {
        for metal in &piece.metaux {
            mettre(
                &piece.id,
                Voie::Fabrique {
                    batiment: IdBatiment::Faconneuse,
                    recette: piece.id.clone(),
                    entrees: vec![un(&crate::faconneuse::coulee(&piece.moule, metal), 1.0)],
                    // Sans perte : tous les cubes de la coulée dans des pièces.
                    rendu: f64::from(cat.cubes_coulee) / cat.cubes(&piece.id).max(1) as f64,
                    ligue: Some(Ligue::Worker),
                },
            );
        }
    }
    for (batiment, r) in recettes(d) {
        let ligue = d
            .batiments
            .fiche(batiment)
            .objet
            .as_ref()
            .and_then(|kit| d.article(kit))
            .and_then(|a| a.ligue)
            .or(r.ligue);
        mettre(
            &r.sortie,
            Voie::Fabrique {
                batiment,
                recette: r.id.clone(),
                entrees: r.entrees.clone(),
                rendu: r.quantite,
                ligue,
            },
        );
    }
    for s in &p.recycleur.sorties {
        mettre(
            &s.objet,
            Voie::Fabrique {
                batiment: IdBatiment::Recycleur,
                recette: p.recycleur.objet.clone(),
                entrees: vec![un(&p.recycleur.objet, 1.0)],
                rendu: s.part,
                ligue: None,
            },
        );
    }
    for a in &d.metropole.articles {
        if let Some(prix_tx) = a.achat {
            mettre(
                &a.objet,
                Voie::Enseigne {
                    compagnie: a.compagnie.clone(),
                    prix_tx,
                    ligue: a.ligue,
                },
            );
        }
    }
    for a in &d.marche_noir.articles {
        mettre(&a.objet, Voie::MarcheNoir { prix_tx: a.prix_tx });
    }
    for l in &d.butins.lignes {
        for s in &l.sources {
            mettre(&l.objet, Voie::Trouvaille { source: s.clone() });
        }
    }
    for s in &d.flottes.sortes_interet {
        for objet in s.contenu.keys().chain(s.rares.keys()) {
            mettre(
                objet,
                Voie::Trouvaille {
                    source: s.id.clone(),
                },
            );
        }
    }
    for e in &d.evenements.sortes {
        for objet in e.contenu.keys().chain(&e.au_choix) {
            mettre(
                objet,
                Voie::Trouvaille {
                    source: e.id.clone(),
                },
            );
        }
    }
    for m in &d.capitale.mines {
        for a in &m.article {
            mettre(
                &a.objet,
                Voie::Lieu {
                    id: m.id.clone(),
                    prix_tx: a.prix_tx,
                },
            );
        }
    }
    for l in &d.ligues.ligues {
        for c in &l.cadeaux {
            mettre(&c.objet, Voie::Cadeau { ligue: l.id });
        }
    }
    v
}

/// Ce que chaque objet sert à fabriquer : bâtiment et objet fait.
pub fn usages(d: &Donnees) -> BTreeMap<String, BTreeSet<(IdBatiment, String)>> {
    let mut u: BTreeMap<String, BTreeSet<(IdBatiment, String)>> = BTreeMap::new();
    for (objet, liste) in voies(d) {
        for voie in liste {
            if let Voie::Fabrique {
                batiment, entrees, ..
            } = voie
            {
                for e in entrees {
                    u.entry(e.objet)
                        .or_default()
                        .insert((batiment, objet.clone()));
                }
            }
        }
    }
    u
}

/// Où commence la recherche de ce qu'un colon peut avoir.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Depart {
    /// Il achète aux enseignes et au marché noir.
    pub achats: bool,
    /// Ses flottes ramassent ce qu'il y a sur la carte.
    pub trouvailles: bool,
}

/// Tout ce qu'un Worker peut finir par avoir : sa mine, les machines de départ de la Façonneuse, ce qu'il achète ou trouve
/// (selon `depart`), et tout ce que ses bâtiments en font, de proche en proche. Une pièce demande un chemin dont il a
/// toutes les machines, et le moule de sa coulée.
pub fn atteignables(d: &Donnees, depart: Depart) -> BTreeSet<String> {
    let cat = &d.faconneuse_lignes;
    let v = voies(d);
    let mut a: BTreeSet<String> = cat
        .stock
        .get("debutant")
        .into_iter()
        .flatten()
        .filter(|(_, n)| **n > 0)
        .map(|(m, _)| format!("machine_{m}"))
        .collect();
    a.insert("machine_poubelle".into());
    a.insert("moule_lingot".into());
    // La Poubelle et le lingot n'ont pas d'objet : tout le monde les a.
    let a_la_piece = |a: &BTreeSet<String>, piece: &str| {
        cat.piece(piece).is_some_and(|p| {
            p.chemin.iter().any(|c| {
                let moule = c.moule.as_deref().unwrap_or(&p.moule);
                a.contains(&format!("moule_{moule}"))
                    && c.machines
                        .iter()
                        .all(|m| a.contains(&format!("machine_{m}")))
            })
        })
    };
    loop {
        let avant = a.len();
        for (objet, liste) in &v {
            if a.contains(objet) {
                continue;
            }
            let ouvert = liste.iter().any(|voie| match voie {
                Voie::Excavation => true,
                Voie::Enseigne { ligue, .. } => {
                    depart.achats && ligue.is_none_or(|l| l == Ligue::Worker)
                }
                Voie::MarcheNoir { .. } | Voie::Lieu { .. } => depart.achats,
                Voie::Trouvaille { .. } => depart.trouvailles,
                Voie::Cadeau { ligue } => *ligue == Ligue::Worker,
                Voie::Fabrique {
                    batiment,
                    entrees,
                    ligue,
                    ..
                } => {
                    ligue.is_none_or(|l| l == Ligue::Worker)
                        && entrees.iter().all(|e| a.contains(&e.objet))
                        && (*batiment != IdBatiment::Faconneuse || a_la_piece(&a, objet))
                }
            });
            if ouvert {
                a.insert(objet.clone());
            }
        }
        // D1630 : le Fusionneur fait une génération avec plusieurs de la précédente.
        for o in &d.objets.objets {
            let fusion = crate::actions::generation_de(&o.id).is_some_and(|(racine, g)| {
                g > 1
                    && g <= d.production.fusionneur.generation_max
                    && a.contains(&format!("{racine}_{}", g - 1))
            });
            if fusion {
                a.insert(o.id.clone());
            }
        }
        if a.len() == avant {
            return a;
        }
    }
}

/// Le meilleur rachat d'un objet dans une Métropole, en TX.
pub fn rachat(d: &Donnees, objet: &str) -> f64 {
    d.metropole
        .articles
        .iter()
        .filter(|a| a.objet == objet)
        .filter_map(|a| a.vente)
        .fold(0.0, f64::max)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::{donnees, donnees_de, PLANETES_OUVERTES};

    /// Ce que personne ne fabrique, et c'est voulu.
    const JAMAIS_FABRIQUES: &[&str] = &[
        // À l'État seul, ou donné par le jeu.
        "tourelle_garnison",
        "escouade",
        "predaciens",
        "hexatag",
        "locomotive", // D951 : remplacée par le châssis et le moteur rail.
        "colis",
        // Offert avec le premier chantier de profondeur (D1651).
        "mecha_polyvalent",
        // Un trophée : la charge vient du contrebandier ou du Constructeur.
        "nucleaire",
    ];

    const FABRIQUES: &[&str] = &[
        "equipement",
        "outil",
        "robot",
        "baie",
        "vehicule",
        "vaisseau",
        "defense",
        "munition",
        "module",
        "train",
        "kit",
        "kit_vehicule",
        "ligne",
        "piece",
        "mecha",
    ];

    /// D1600 (Preda, 22/12 : « que tout soit possiblement créable, ce qui nécessite des recettes, des composants ») : sur
    /// chaque planète, tout ce qui se fabrique dans la vie a une recette qu'un Worker peut suivre jusqu'au bout.
    #[test]
    fn un_worker_peut_tout_fabriquer() {
        for planete in PLANETES_OUVERTES {
            let d = donnees_de(planete);
            let v = voies(d);
            let sans: Vec<&str> = d
                .objets
                .objets
                .iter()
                .filter(|o| FABRIQUES.contains(&o.categorie.as_str()))
                .map(|o| o.id.as_str())
                .filter(|o| !JAMAIS_FABRIQUES.contains(o) && !o.starts_with("kit_atelier"))
                .filter(|o| {
                    // Une Gen. 2 se fusionne ; une « _0 » est du vieux matériel d'avant la colonie.
                    let fusion = o.ends_with("_2")
                        || o.ends_with("_0")
                        || lire_kit(o).is_some_and(|n| n > 1);
                    !fusion
                        && !v.get(*o).into_iter().flatten().any(|voie| {
                            matches!(voie, Voie::Fabrique { ligue, .. }
                                if ligue.is_none_or(|l| l == Ligue::Worker))
                        })
                })
                .collect();
            assert!(sans.is_empty(), "{planete} : sans recette : {sans:?}");
        }
    }

    fn lire_kit(objet: &str) -> Option<u32> {
        objet.rsplit_once("_n")?.1.parse().ok()
    }

    /// Aucune impasse : en achetant ce que les enseignes vendent, chaque recette se fait ; en n'achetant rien, avec ce que
    /// ses flottes ramènent, aussi.
    #[test]
    fn aucune_impasse_dans_la_chaine() {
        for planete in PLANETES_OUVERTES {
            let d = donnees_de(planete);
            for depart in [
                Depart {
                    achats: true,
                    trouvailles: false,
                },
                Depart {
                    achats: false,
                    trouvailles: true,
                },
            ] {
                let a = atteignables(d, depart);
                let bloquees: Vec<String> = recettes(d)
                    .into_iter()
                    .filter(|(b, r)| {
                        // Le plan du châssis de train se trouve, ou s'offre aux Logistic : il ne s'achète pas.
                        *b != IdBatiment::Chantier
                            && !r.id.starts_with("plan_")
                            && !(depart.achats && r.id == "chassis_train")
                            && !a.contains(&r.sortie)
                    })
                    .map(|(_, r)| {
                        let manque: Vec<&str> = r
                            .entrees
                            .iter()
                            .map(|e| e.objet.as_str())
                            .filter(|o| !a.contains(*o))
                            .collect();
                        format!("{} ← {}", r.id, manque.join(" + "))
                    })
                    .collect();
                let pieces: Vec<&str> = d
                    .faconneuse_lignes
                    .piece
                    .iter()
                    .map(|p| p.id.as_str())
                    .filter(|p| !a.contains(*p))
                    .collect();
                assert!(
                    bloquees.is_empty() && pieces.is_empty(),
                    "{planete} {depart:?} : pièces {pieces:?} ; recettes {bloquees:#?}"
                );
            }
        }
    }

    /// Rien de ce qu'un Worker tire de sa mine ou de ses lignes n'est sans emploi.
    #[test]
    fn chaque_matiere_sert() {
        let d = donnees();
        let u = usages(d);
        let mut matieres: Vec<String> = d
            .roches
            .roches
            .iter()
            .filter(|r| r.sous_sol > 0.0)
            .flat_map(|r| r.sorties.iter().map(|s| s.objet.clone()))
            .collect();
        matieres.extend(d.faconneuse_lignes.piece.iter().map(|p| p.id.clone()));
        matieres.extend(["ferraille", "titane", "lithium", "uranium"].map(String::from));
        for p in &d.faconneuse_lignes.piece {
            for m in &p.metaux {
                matieres.push(crate::faconneuse::debris(m));
            }
        }
        matieres.extend(
            d.production
                .assembleuse
                .recettes
                .iter()
                .filter(|r| r.rayon.as_deref() == Some("composants"))
                .map(|r| r.sortie.clone()),
        );
        let oisives: Vec<&String> = matieres.iter().filter(|m| !u.contains_key(*m)).collect();
        assert!(oisives.is_empty(), "sans usage : {oisives:?}");
    }

    /// Travailler rapporte (ce qu'on fait se revend plus que ses matières), et fabriquer coûte moins qu'acheter ; mais
    /// acheter les matières en boutique pour revendre l'objet fait toujours perdre : pas d'argent gratuit.
    #[test]
    fn travailler_rapporte_sans_argent_gratuit() {
        let d = donnees();
        let v = voies(d);
        let achat = |o: &str| {
            v.get(o)
                .into_iter()
                .flatten()
                .filter_map(|voie| match voie {
                    Voie::Enseigne { prix_tx, .. }
                    | Voie::MarcheNoir { prix_tx }
                    | Voie::Lieu { prix_tx, .. } => Some(*prix_tx),
                    _ => None,
                })
                .fold(f64::INFINITY, f64::min)
        };
        let mut erreurs = Vec::new();
        // Ce que coûte un objet à qui n'a que des TX : l'acheter, ou acheter ses matières et le faire.
        let mut cout: BTreeMap<String, f64> = v
            .keys()
            .map(|o| (o.clone(), achat(o)))
            .filter(|(_, p)| p.is_finite())
            .collect();
        for _ in 0..12 {
            for (o, liste) in &v {
                for voie in liste {
                    let Voie::Fabrique {
                        batiment,
                        recette,
                        entrees,
                        rendu,
                        ..
                    } = voie
                    else {
                        continue;
                    };
                    // D1634 : au mieux, trois étoiles au programme de l'Assembleuse.
                    let programme = *batiment == IdBatiment::Assembleuse
                        && crate::programmes::modele(d, recette).is_some();
                    let plus = d.programmes.regles.objets_en_plus_pct[2] / 100.0;
                    let rendu = rendu * if programme { 1.0 + plus } else { 1.0 };
                    let total: Option<f64> = entrees
                        .iter()
                        .map(|e| cout.get(&e.objet).map(|c| c * e.quantite))
                        .sum();
                    // Une roche donne tous ses minerais à la fois : pas de prix par minerai.
                    if entrees.iter().any(|e| {
                        d.objet(&e.objet)
                            .is_some_and(|f| f.categorie == "roche" || f.id == "minerai_brut")
                    }) {
                        continue;
                    }
                    if let Some(total) = total {
                        let c = cout.entry(o.clone()).or_insert(f64::INFINITY);
                        *c = c.min(total / rendu);
                    }
                }
            }
        }
        for (batiment, r) in recettes(d) {
            if batiment == IdBatiment::Chantier || r.id.starts_with("plan_") {
                continue;
            }
            let matieres: f64 = r
                .entrees
                .iter()
                .map(|e| rachat(d, &e.objet) * e.quantite)
                .sum::<f64>()
                / r.quantite;
            let vente = rachat(d, &r.sortie);
            let prix = achat(&r.sortie);
            if vente > 0.0 && vente < matieres * 0.99 {
                erreurs.push(format!(
                    "{} : {matieres:.0} de matières, revendu {vente:.0}",
                    r.id
                ));
            }
            if prix.is_finite() && matieres > prix * 0.8 {
                erreurs.push(format!(
                    "{} : {matieres:.1} de matières, {prix:.1} en boutique",
                    r.id
                ));
            }
        }
        for (o, c) in &cout {
            if rachat(d, o) > c * 0.999 {
                erreurs.push(format!("{o} : coûte {c:.1}, se revend {:.1}", rachat(d, o)));
            }
        }
        assert!(erreurs.is_empty(), "{erreurs:#?}");
    }

    /// Un atelier tient, au niveau que la recette demande, de quoi en faire au moins une.
    #[test]
    fn chaque_recette_tient_dans_son_atelier() {
        let d = donnees();
        for (batiment, r) in recettes(d) {
            let poids = |o: &str, q: f64| d.poids_kg(o) * q;
            let entree: f64 = r.entrees.iter().map(|e| poids(&e.objet, e.quantite)).sum();
            let place = d
                .batiments
                .fiche(batiment)
                .stockage_kg(&d.batiments.regles, r.niveau.unwrap_or(0));
            assert!(entree <= place, "{} : {entree} kg pour {place}", r.id);
            let sortie = poids(&r.sortie, r.quantite);
            assert!(sortie <= place, "{} : sort {sortie} kg pour {place}", r.id);
        }
    }

    /// L'état des lieux, à lire : `cargo test -p moteur --lib fabrication::tests::releve -- --nocapture --ignored`.
    #[test]
    #[ignore = "un relevé à lire, pas une vérification"]
    fn releve() {
        let d = donnees();
        let v = voies(d);
        let u = usages(d);
        for o in &d.objets.objets {
            let sources: Vec<String> = v
                .get(&o.id)
                .into_iter()
                .flatten()
                .map(|s| match s {
                    Voie::Excavation => "EXCAVATION".into(),
                    Voie::Fabrique { batiment, .. } => {
                        format!("{}*", crate::etat::cle_dans(*batiment, ""))
                    }
                    Voie::Enseigne {
                        compagnie, prix_tx, ..
                    } => format!("{compagnie}:{prix_tx}"),
                    Voie::MarcheNoir { prix_tx } => format!("noir:{prix_tx}"),
                    Voie::Trouvaille { source } => format!("~{source}"),
                    Voie::Lieu { id, .. } => format!("@{id}"),
                    Voie::Cadeau { .. } => "cadeau".into(),
                })
                .collect();
            let vente = d
                .metropole
                .articles
                .iter()
                .filter(|a| a.objet == o.id)
                .filter_map(|a| a.vente)
                .fold(0.0, f64::max);
            println!(
                "{}|{}|{}|{}|{}|{}",
                o.categorie,
                o.id,
                o.poids_kg,
                sources.join(" "),
                u.get(&o.id).map_or(0, |s| s.len()),
                vente
            );
        }
    }
}
