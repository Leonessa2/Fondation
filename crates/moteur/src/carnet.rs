//! Le carnet de colonie (D1361, D1362) : après la prise en main, trois voies au choix (produire, explorer, défendre).
//! Chaque but atteint vaut une aide au développement de la Capitale, une seule fois. Les buts et les aides sont dans
//! `donnees/carnet.toml`. PROVISOIRE (Q-PEM9).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::Donnees;
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::journal::{noter, Evenement};
use crate::types::IdBatiment;

/// Une voie du carnet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum VoieCarnet {
    Produire,
    Explorer,
    Defendre,
}

/// Ce qu'un but compte dans la base.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum MesureCarnet {
    NiveauExcavation,
    VentesTx,
    Recycleur,
    Fonderie,
    Courrier,
    Vehicules,
    Trouvailles,
    Missions,
    NiveauPerimetre,
    VaguesRepoussees,
    Tourelles,
    CouveesDetruites,
    /// D1520 : les pièces et équipements sortis du Chantier et de la Façonneuse (D802).
    PiecesFabriquees,
    /// D1520 : le niveau du Commandement ; il ouvre les ligues (D614).
    NiveauCommandement,
    /// D1520 : membre d'une ligue.
    Ligue,
    /// Ses étoiles aux épreuves de ligue (D1549).
    Etoiles,
    /// D1588 : les étapes faites de la quête de la toxine.
    Toxine,
}

/// Un but du carnet et son aide.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ButCarnet {
    pub id: String,
    pub voie: VoieCarnet,
    pub mesure: MesureCarnet,
    pub cible: f64,
    #[ts(type = "number")]
    pub tx: i64,
    #[serde(default)]
    pub objets: BTreeMap<String, f64>,
}

/// Contenu de `donnees/carnet.toml`.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FichierCarnet {
    pub montee: ReglesMontee,
    #[serde(rename = "but")]
    pub buts: Vec<ButCarnet>,
}

/// D1368 : contre un nouveau joueur, les hordes partent plus petites et montent jusqu'à la règle normale.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesMontee {
    /// La taille des hordes à la sortie de la prise en main, en part de la règle normale.
    pub part_debut: f64,
    /// Secondes pour monter à la règle normale.
    #[ts(type = "number")]
    pub duree_s: i64,
}

/// Où en est la base sur une mesure.
pub fn mesurer(etat: &EtatBase, mesure: MesureCarnet) -> f64 {
    let oui = |vrai: bool| if vrai { 1.0 } else { 0.0 };
    match mesure {
        MesureCarnet::NiveauExcavation => f64::from(etat.niveau(IdBatiment::Foreuse)),
        MesureCarnet::VentesTx => etat.ventes_tx,
        MesureCarnet::Recycleur => oui(etat.installes.contains(&IdBatiment::Recycleur)),
        MesureCarnet::Fonderie => oui(etat.installes.contains(&IdBatiment::Fonderie)),
        MesureCarnet::Courrier => oui(etat.missions_faites.iter().any(|m| m == "courrier_urgent")),
        MesureCarnet::Vehicules => etat.hangar.len() as f64,
        MesureCarnet::Trouvailles => f64::from(etat.trouvailles),
        MesureCarnet::Missions => etat.missions_faites.len() as f64,
        MesureCarnet::NiveauPerimetre => f64::from(etat.niveau(IdBatiment::Perimetre)),
        // La horde de démonstration de la prise en main ne compte pas.
        MesureCarnet::VaguesRepoussees => etat
            .combats
            .iter()
            .filter(|c| {
                c.defense
                    .as_ref()
                    .is_some_and(|x| x.repoussee && !x.tutoriel)
            })
            .count() as f64,
        MesureCarnet::Tourelles => etat.tourelles.len() as f64,
        MesureCarnet::CouveesDetruites => {
            etat.combats.iter().filter(|c| c.ruche_detruite).count() as f64
        }
        MesureCarnet::PiecesFabriquees => etat.pieces_fabriquees,
        MesureCarnet::NiveauCommandement => f64::from(etat.niveau(IdBatiment::Commandement)),
        MesureCarnet::Ligue => oui(etat.ligue.is_some()),
        MesureCarnet::Etoiles => f64::from(etat.etoiles_ligue),
        MesureCarnet::Toxine => crate::toxine::etapes_faites(etat.donnees(), etat) as f64,
    }
}

/// Verse l'aide de chaque but atteint et pas encore aidé ; le Canal Radio l'annonce.
pub fn aider(d: &Donnees, etat: &mut EtatBase, instant: i64) {
    if etat.tutoriel < TUTO_LIBRE {
        return;
    }
    for but in &d.carnet.buts {
        if etat.carnet.contains(&but.id) || mesurer(etat, but.mesure) < but.cible {
            continue;
        }
        etat.carnet.push(but.id.clone());
        crate::tresor::devoir(etat, "aide_capitale", but.tx);
        for (objet, quantite) in &but.objets {
            etat.ajouter(objet, *quantite);
        }
        noter(
            etat,
            instant,
            Evenement::AideDeveloppement {
                but: but.id.clone(),
                tx: but.tx,
                objets: but.objets.clone(),
            },
        );
    }
}

/// D1588 : la prise en main finie, l'Essaim connaît la base : les hordes de chaque jour (D1368) se comptent de cet instant. La
/// première horde du jeu libre ne vient plus toute seule : le joueur va la réveiller (`toxine`), ou il attend celle du jour.
pub fn ouvrir_les_attaques(etat: &mut EtatBase, instant: i64) {
    if !etat.premiere_horde && etat.tutoriel >= TUTO_LIBRE {
        etat.premiere_horde = true;
        etat.premiere_horde_le = Some(instant);
    }
}

/// D1368 : la part de la taille normale d'une horde contre cette base : `part_debut` à la sortie de la prise en main, 1 après
/// la montée.
pub fn part_horde(d: &Donnees, etat: &EtatBase, instant: i64) -> f64 {
    let r = &d.carnet.montee;
    let Some(debut) = etat.premiere_horde_le else {
        return 1.0;
    };
    let monte = ((instant - debut) as f64 / r.duree_s.max(1) as f64).clamp(0.0, 1.0);
    r.part_debut + (1.0 - r.part_debut) * monte
}

/// D1364 : les trois trouvailles des débuts : leur sorte, et leur distance à la base en unités, à vol d'oiseau (15, 26 et
/// 39 km : 45 s, 80 s et 2 min du Fox de la prise en main, sans détour).
const TROUVAILLES_DEBUT: [(&str, f64); 3] =
    [("epave", 150.0), ("cristaux", 260.0), ("conteneur", 390.0)];
/// Elles attendent le joueur trois jours.
const TROUVAILLES_DUREE_S: i64 = 259_200;

/// Pose une fois trois trouvailles autour de la base, dans trois directions, chacune au bout d'une vraie route.
pub fn premieres_trouvailles(d: &Donnees, etat: &mut EtatBase, instant: i64) {
    use crate::trajets;
    if etat.premieres_trouvailles || etat.tutoriel < TUTO_LIBRE {
        return;
    }
    etat.premieres_trouvailles = true;
    let base = etat.position(d);
    let terrain = d.terrain(instant);
    let niveau = etat.niveau(IdBatiment::Commandement);
    let depart = f64::from(etat.emplacement % 16) / 16.0;
    for (i, (sorte, loin)) in TROUVAILLES_DEBUT.iter().enumerate() {
        let Some(fiche) = d.flottes.sortes_interet.iter().find(|s| s.id == *sorte) else {
            continue;
        };
        // Seize directions à partir de la sienne, puis plus près : la première au bout d'une route sans grand détour.
        let trouve = [1.0, 0.75, 0.5].iter().find_map(|k| {
            (0..16).find_map(|j| {
                let tour = depart + i as f64 / 3.0 + f64::from(j) / 16.0;
                let a = tour * std::f64::consts::TAU;
                let p =
                    trajets::ramener([base[0] + k * loin * a.cos(), base[1] + k * loin * a.sin()]);
                let libre = etat
                    .points_interet
                    .iter()
                    .all(|x| trajets::distance(x.point, p) > 0.5 * loin);
                (libre && trajets::praticable(p, terrain))
                    .then(|| trajets::chercher(base, p, &[], 0.0, terrain))
                    .flatten()
                    .filter(|c| trajets::longueur(c) < 2.0 * loin)
                    .map(|_| p)
            })
        });
        let Some(point) = trouve else { continue };
        // Pas de liquide : un Fox au réservoir plein ne pourrait pas ramasser la trouvaille. Des lingots, qui servent dès
        // le niveau 3.
        let mut contenu = crate::interet::contenu_adapte(d, fiche, niveau);
        let avant = contenu.len();
        contenu.retain(|objet, _| !d.liquide(objet));
        if contenu.len() < avant {
            contenu.insert("lingot_fer".into(), 3.0);
        }
        etat.points_interet_vus += 1;
        etat.points_interet.push(crate::interet::PointInteret {
            numero: etat.points_interet_vus,
            sorte: (*sorte).to_string(),
            point,
            equipier: String::new(),
            expire: instant + TROUVAILLES_DUREE_S,
            repere: instant,
            contenu,
            tempete: None,
            prive: true,
            quete: None,
            course: None,
            entame: None,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    #[test]
    fn les_buts_du_carnet_se_tiennent() {
        let d = donnees();
        for (v, n) in [
            (VoieCarnet::Produire, 8),
            (VoieCarnet::Explorer, 7),
            (VoieCarnet::Defendre, 7),
        ] {
            assert_eq!(d.carnet.buts.iter().filter(|b| b.voie == v).count(), n);
        }
        // D1520 : deux buts sur la même mesure : le second demande plus que le premier.
        for (i, b) in d.carnet.buts.iter().enumerate() {
            assert!(d.carnet.buts[..i]
                .iter()
                .all(|a| a.mesure != b.mesure || a.cible < b.cible));
        }
        for (i, b) in d.carnet.buts.iter().enumerate() {
            assert!(b.cible > 0.0);
            // D1588 : la quête de la toxine n'est pas payée.
            assert_eq!(b.tx > 0, b.mesure != MesureCarnet::Toxine, "{}", b.id);
            assert!(d.carnet.buts[..i].iter().all(|a| a.id != b.id));
            for objet in b.objets.keys() {
                assert!(d.objet(objet).is_some(), "{objet}");
            }
        }
    }

    /// D1520 : les pièces, le Commandement et la ligue comptent pour le carnet, et sont payés une fois.
    #[test]
    fn la_suite_du_carnet_se_mesure() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        for m in [MesureCarnet::PiecesFabriquees, MesureCarnet::Ligue] {
            assert_eq!(mesurer(&etat, m), 0.0);
        }
        etat.pieces_fabriquees = 10.0;
        etat.ligue = Some(crate::types::Ligue::Trader);
        aider(d, &mut etat, 0);
        for id in ["pieces", "ligue"] {
            assert_eq!(etat.carnet.iter().filter(|b| *b == id).count(), 1, "{id}");
        }
    }

    /// D1368 : la taille des hordes monte depuis la sortie de la prise en main (D1588 : plus de horde toute seule).
    #[test]
    fn les_hordes_montent_apres_la_prise_en_main() {
        let d = donnees();
        let r = &d.carnet.montee;
        let (mut etat, t) = crate::actions::prise_en_main_jouee("teide", 1_797_206_400).unwrap();
        assert_eq!(part_horde(d, &etat, t), 1.0);
        let t = t + 60;
        crate::temps::avancer_avec(d, &mut etat, t);
        ouvrir_les_attaques(&mut etat, t);
        ouvrir_les_attaques(&mut etat, t + 60);
        assert!(etat.vague.is_none());
        let debut = etat.premiere_horde_le.unwrap();
        assert_eq!(debut, t);
        assert!((part_horde(d, &etat, debut) - r.part_debut).abs() < 1e-9);
        assert!((part_horde(d, &etat, debut + r.duree_s) - 1.0).abs() < 1e-9);
    }

    /// D1364 : depuis chacun des 80 emplacements des trois planètes, trois trouvailles à portée du Fox, qui les ramasse.
    #[test]
    fn chaque_base_a_ses_trois_trouvailles() {
        use crate::actions::{jouer_avec, Action};
        for planete in crate::donnees::PLANETES_OUVERTES {
            let d = crate::donnees::donnees_de(planete);
            let (mut depart, t) =
                crate::actions::prise_en_main_jouee(planete, 1_797_206_400).unwrap();
            jouer_avec(d, &mut depart, &Action::PasserTutoriel, t).unwrap();
            for e in &d.carte.emplacements {
                let mut etat = depart.clone();
                etat.emplacement = e.lieu;
                etat.flottes[0].position = e.point;
                premieres_trouvailles(d, &mut etat, t);
                let points = etat.points_interet.clone();
                assert_eq!(points.len(), 3, "{planete} {}", e.lieu);
                for p in &points {
                    let r = crate::flottes::trajet_ou_refus(d, &etat, 0, p.point, t).unwrap();
                    assert!(
                        r.arrivee - t < 420,
                        "{planete} {} {}",
                        e.lieu,
                        r.arrivee - t
                    );
                    assert!(!p.public(d, t + 86_400));
                    etat.flottes[0].position = p.point;
                    let prendre = Action::RecupererInteret {
                        flotte: 0,
                        numero: p.numero,
                    };
                    jouer_avec(d, &mut etat, &prendre, t).unwrap();
                    etat.flottes[0].position = e.point;
                }
                assert_eq!(etat.trouvailles, 3);
                premieres_trouvailles(d, &mut etat, t);
                assert!(etat.points_interet.is_empty(), "une seule fois");
            }
        }
    }

    /// D1362 : l'aide se verse une fois, pas pendant la prise en main, et reste acquise si la mesure redescend.
    #[test]
    fn l_aide_se_verse_une_seule_fois() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = TUTO_LIBRE - 1;
        etat.ventes_tx = 1000.0;
        aider(d, &mut etat, 10);
        assert!(etat.carnet.is_empty());
        etat.tutoriel = TUTO_LIBRE;
        let avant = etat.tx;
        aider(d, &mut etat, 20);
        assert!(etat.carnet.contains(&"ventes".to_string()));
        crate::tresor::tout_regler(&mut etat);
        assert!(etat.tx > avant);
        let (tx, n) = (etat.tx, etat.carnet.len());
        etat.ventes_tx = 0.0;
        aider(d, &mut etat, 30);
        assert_eq!((etat.tx, etat.carnet.len()), (tx, n));
    }
}
