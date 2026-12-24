//! Les badges qui tombent tout seuls (D1740 ; Preda, 24/12, D460 : 88 automatiques, 41 de l'équipe d'animation). Un badge est
//! un haut fait (`capitale.rs`). Les automatiques se gagnent de trois façons :
//! - au moment où le journal note l'événement (`du_journal`, appelé par `journal::noter`) ;
//! - sur un total que la base tient déjà (`a_l_etat`, à chaque écriture du serveur) : sa mesure et ses seuils sont dans
//!   `donnees/capitale.toml`. Un seuil : obtenu ou non. Trois seuils : bronze, argent, or, et le badge change de métal ;
//! - à l'endroit où le serveur seul le sait (le vote d'une loi, le trésor d'une tempête, Prem's, Légende).

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::capitale::accorder_niveau;
use crate::donnees::Donnees;
use crate::etat::EtatBase;
use crate::journal::Evenement;
use crate::types::IdBatiment;

/// Ce qu'un badge compte dans la base.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum MesureBadge {
    Raids,
    Interceptions,
    Vagues,
    Victoires,
    CouvertureH,
    PointsInteret,
    Trouvailles,
    /// Une flotte en escale sur une autre planète.
    Escale,
    /// Une flotte passée par l'Iris.
    Iris,
    Train,
    Pieces,
    /// Les objets différents sortis du Constructeur.
    SortiesConstructeur,
    Gouts,
    /// La part des rations inscrites au livre de recettes (1 : toutes).
    LivreRecettes,
    NiveauCommandement,
    /// Les étoiles de son meilleur programme de l'Assembleuse.
    EtoilesProgramme,
    VentesTx,
    /// Les actions tenues à la Bourse.
    Actions,
    Tx,
    /// Les monnaies étrangères tenues.
    Monnaies,
    /// Les ligues par où il est passé.
    Ligues,
    Reputation,
    /// La part des buts atteints au carnet de colonie (1 : tous).
    Carnet,
    EtoilesLigue,
}

fn part(faits: usize, total: usize) -> f64 {
    if total == 0 {
        0.0
    } else {
        faits as f64 / total as f64
    }
}

/// Où en est la base sur une mesure.
pub fn mesurer(d: &Donnees, etat: &EtatBase, mesure: MesureBadge, instant: i64) -> f64 {
    let armes = etat.faits_armes.unwrap_or_default();
    let sauts = || etat.flottes.iter().filter_map(|f| f.saut.as_ref());
    match mesure {
        MesureBadge::Raids => f64::from(armes.raids),
        MesureBadge::Interceptions => f64::from(armes.interceptions),
        MesureBadge::Vagues => f64::from(armes.vagues),
        MesureBadge::Victoires => f64::from(armes.victoires),
        MesureBadge::CouvertureH => etat.couverture_h,
        MesureBadge::PointsInteret => f64::from(etat.points_interet_vus),
        MesureBadge::Trouvailles => f64::from(etat.trouvailles),
        MesureBadge::Escale => sauts()
            .filter(|s| !s.retour && s.arrivee <= instant)
            .count() as f64,
        MesureBadge::Iris => sauts().filter(|s| s.iris).count() as f64,
        MesureBadge::Train => f64::from(u8::from(etat.train.is_some())),
        MesureBadge::Pieces => etat.pieces_fabriquees,
        // Les paliers de fusion sont aussi dans `sorties_faites` : ils ne sortent pas du Constructeur.
        MesureBadge::SortiesConstructeur => {
            let recettes = &d.production.constructeur.recettes;
            let sorties: BTreeSet<&str> = recettes.iter().map(|r| r.sortie.as_str()).collect();
            let faites = |o: &&str| etat.sorties_faites.contains_key(*o);
            sorties.into_iter().filter(faites).count() as f64
        }
        MesureBadge::Gouts => f64::from(etat.cuisine.gouts),
        MesureBadge::LivreRecettes => {
            let au_livre = |id: &String| etat.cuisine.livre.get(id).is_some_and(|v| !v.is_empty());
            let rations = &d.cuisine.rations;
            part(
                rations.iter().filter(|r| au_livre(&r.id)).count(),
                rations.len(),
            )
        }
        MesureBadge::NiveauCommandement => f64::from(etat.niveau(IdBatiment::Commandement)),
        MesureBadge::EtoilesProgramme => crate::programmes::resume(d, etat)
            .values()
            .map(|(_, etoiles)| f64::from(*etoiles))
            .fold(0.0, f64::max),
        MesureBadge::VentesTx => etat.ventes_tx,
        MesureBadge::Actions => etat
            .portefeuille
            .values()
            .map(|p| f64::from(p.nombre))
            .sum(),
        MesureBadge::Tx => etat.tx as f64,
        MesureBadge::Monnaies => etat.devises.values().filter(|n| **n > 0).count() as f64,
        MesureBadge::Ligues => etat.cadeaux_ligue.len() as f64,
        MesureBadge::Reputation => etat.reputation as f64,
        MesureBadge::Carnet => {
            let buts = &d.carnet.buts;
            part(
                buts.iter().filter(|b| etat.carnet.contains(&b.id)).count(),
                buts.len(),
            )
        }
        MesureBadge::EtoilesLigue => f64::from(etat.etoiles_ligue),
    }
}

/// Décerne les badges dont un seuil est atteint ; rend ceux qui sont nouveaux, ou qui ont changé de métal.
pub fn a_l_etat(d: &Donnees, etat: &mut EtatBase, instant: i64) -> Vec<String> {
    let mut nouveaux = Vec::new();
    for fiche in &d.capitale.hauts_faits {
        let Some(mesure) = fiche.mesure else { continue };
        // Déjà au plus haut : rien à mesurer.
        let tenu = etat.hauts_faits.iter().find(|h| h.id == fiche.id);
        if tenu.is_some_and(|h| h.niveau >= fiche.niveau_max()) {
            continue;
        }
        let valeur = mesurer(d, etat, mesure, instant);
        let atteints = fiche.seuils.iter().filter(|s| valeur >= **s).count() as u8;
        if atteints > 0 && accorder_niveau(d, etat, &fiche.id, atteints, instant) {
            nouveaux.push(fiche.id.clone());
        }
    }
    nouveaux
}

/// Les badges que vaut un événement du journal (deux au plus).
pub fn du_journal(etat: &EtatBase, quoi: &Evenement) -> [Option<&'static str>; 2] {
    let si = |vrai: bool, id: &'static str| vrai.then_some(id);
    let un = |id: &'static str| [Some(id), None];
    match quoi {
        // La guerre.
        Evenement::FrappeMenee { issue, .. } => [
            si(issue.interceptes < issue.tires, "accuse_reception"),
            None,
        ],
        Evenement::FrappeSubie { issue, renfort, .. } => {
            let toute = issue.tires > 0 && issue.interceptes >= issue.tires;
            [si(toute && !renfort, "parapluie"), None]
        }
        Evenement::TrainPille { pille, .. } => [si(*pille, "diligence"), None],
        Evenement::DrapeauxDeposes { n, .. } => [si(*n > 0, "souvenir_de_voyage"), None],
        Evenement::DrapeauVole { .. } => un("ou_est_le_drapeau"),
        // Une autre structure qu'un Superviseur a sa cible.
        Evenement::Sabotage {
            etat_pct,
            riposte_pct,
            cible: None,
            ..
        } => [
            si(*etat_pct == 0, "court_circuit"),
            si(*riposte_pct > 0, "souriez"),
        ],
        Evenement::MinePillee { .. } => un("gouter"),
        Evenement::PrimeBastion { .. } => un("debout_la_garde"),
        Evenement::DemiTour { .. } => un("demi_tour"),
        Evenement::Victoire { .. } => un("defile"),
        // L'Essaim et les vers.
        Evenement::Combat { ruche_detruite, .. } => [si(*ruche_detruite, "apiculteur"), None],
        Evenement::RencontreHorde {
            reste,
            flotte_detruite,
            ..
        } => [
            si(*reste == 0 && !flotte_detruite, "priorite_a_droite"),
            None,
        ],
        Evenement::VagueArretee { .. } => un("annule"),
        Evenement::NidReveille {
            mission,
            repoussee: true,
            ..
        } => [
            Some("tournee_generale"),
            si(mission.as_deref() == Some("toxine_mere"), "fete_des_meres"),
        ],
        Evenement::PrimeDesinfection { .. } => un("grand_menage"),
        Evenement::VerSeme { .. } => un("il_court_toujours"),
        Evenement::VerAttaque { .. } => un("aperitif"),
        // La route.
        Evenement::FeuEteint { .. } => un("pompier"),
        Evenement::ColisDepose { .. } => un("chef_de_gare"),
        Evenement::DepannageRecu { .. } => un("panne_seche"),
        Evenement::DepannageMene { .. } => un("depanneur"),
        Evenement::Affamees { .. } => un("regime_sec"),
        Evenement::Poursuite { semee, .. } => [si(*semee, "retroviseur"), None],
        // L'atelier et le sous-sol.
        Evenement::StockagePresquePlein { batiment, .. } => {
            [si(*batiment == IdBatiment::Entrepot, "grenier_plein"), None]
        }
        Evenement::EtageOuvert { m, .. } => [
            si(*m == 100, "cave_a_vin"),
            si(*m == 1_000, "toucher_le_fond"),
        ],
        Evenement::RechercheFinie { .. } => {
            let recherches = &etat.donnees().production.recherche;
            let toutes = recherches.iter().all(|r| etat.recherches.contains(&r.id));
            [si(toutes, "rat_de_laboratoire"), None]
        }
        Evenement::DenreesPerimees { .. } => un("date_limite"),
        Evenement::FactureReseau { reseau, coupe, .. } => [
            si(*coupe && reseau == "electricite", "dernier_rappel"),
            None,
        ],
        Evenement::Blackout { .. } => un("qui_a_eteint"),
        // Les affaires.
        Evenement::LocationFinie { .. } => un("rendu_propre"),
        Evenement::PretRembourse { preteur, .. } => {
            [si(preteur == "Floresance", "sans_rancune"), None]
        }
        Evenement::LoterieGagnee { rang, .. } => [si(*rang >= 1, "lot_de_consolation"), None],
        Evenement::CasierEfface { .. } => un("page_blanche"),
        // La cité.
        Evenement::CadeauOffert { .. } => un("main_sur_le_coeur"),
        Evenement::CadeauRecu { cadeau, .. } => {
            [si(cadeau == "poupee_maudite", "elle_est_chez_vous"), None]
        }
        Evenement::RationsGarnison { .. } => un("cantinier"),
        Evenement::CivismePlaques { .. } => un("rustine"),
        Evenement::Reinstallee { .. } => un("retour_de_vacances"),
        _ => [None, None],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capitale::{accorder, hauts_faits_auto, retirer, Compteurs, HautFait};
    use crate::donnees::donnees;
    use crate::journal::noter;

    fn niveau(etat: &EtatBase, id: &str) -> Option<u8> {
        let tenu: Vec<&HautFait> = etat.hauts_faits.iter().filter(|h| h.id == id).collect();
        assert!(tenu.len() <= 1, "{id} : un seul badge");
        tenu.first().map(|h| h.niveau)
    }

    /// Le catalogue de Preda : 88 automatiques et 41 de l'équipe, 14 à trois métaux, 16 cachés.
    #[test]
    fn le_catalogue_des_badges_est_complet() {
        let fiches = &donnees().capitale.hauts_faits;
        let ids: BTreeSet<&str> = fiches.iter().map(|f| f.id.as_str()).collect();
        assert_eq!((fiches.len(), ids.len()), (129, 129));
        assert_eq!(fiches.iter().filter(|f| f.equipe).count(), 41);
        assert_eq!(fiches.iter().filter(|f| f.seuils.len() == 3).count(), 14);
        assert_eq!(fiches.iter().filter(|f| f.cache).count(), 16);
        for f in fiches {
            assert_eq!(f.mesure.is_some(), !f.seuils.is_empty(), "{}", f.id);
            assert!(matches!(f.seuils.len(), 0 | 1 | 3), "{}", f.id);
            assert!(f.seuils.windows(2).all(|s| s[0] < s[1]), "{}", f.id);
            assert!(!(f.equipe && (f.auto || f.cache)), "{}", f.id);
        }
    }

    #[test]
    fn un_badge_a_paliers_change_de_metal_sans_se_dedoubler() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.trouvailles = 24;
        assert!(a_l_etat(d, &mut etat, 10).is_empty());
        etat.trouvailles = 25;
        assert_eq!(a_l_etat(d, &mut etat, 20), ["ca_peut_servir"]);
        assert_eq!(niveau(&etat, "ca_peut_servir"), Some(1));
        assert!(a_l_etat(d, &mut etat, 30).is_empty());
        // De bronze à or d'un coup.
        etat.trouvailles = 400;
        assert_eq!(a_l_etat(d, &mut etat, 40), ["ca_peut_servir"]);
        assert_eq!(niveau(&etat, "ca_peut_servir"), Some(3));
        assert_eq!(etat.hauts_faits.len(), 1);
        let annonces: Vec<u8> = etat
            .journal
            .iter()
            .filter_map(|m| match &m.quoi {
                Evenement::HautFait { niveau, .. } => Some(*niveau),
                _ => None,
            })
            .collect();
        assert_eq!(annonces, [1, 3]);
        // Un total qui redescend ne reprend rien.
        etat.trouvailles = 0;
        assert!(a_l_etat(d, &mut etat, 50).is_empty());
        assert_eq!(niveau(&etat, "ca_peut_servir"), Some(3));
    }

    #[test]
    fn l_equipe_donne_un_metal_et_peut_reprendre_un_badge() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        assert!(accorder_niveau(d, &mut etat, "videur", 2, 10));
        assert!(!accorder_niveau(d, &mut etat, "videur", 1, 20));
        assert_eq!(niveau(&etat, "videur"), Some(2));
        // Sans métal : le niveau demandé ne compte pas.
        assert!(accorder_niveau(d, &mut etat, "melon", 3, 30));
        assert_eq!(niveau(&etat, "melon"), Some(0));
        assert!(!accorder(d, &mut etat, "inconnu", 40));
        assert!(retirer(&mut etat, "melon"));
        assert!(!retirer(&mut etat, "melon"));
        assert_eq!(etat.hauts_faits.len(), 1);
    }

    /// Chaque événement donne son badge, et tous ces badges sont au catalogue.
    #[test]
    fn les_evenements_du_journal_donnent_leurs_badges() {
        let d = donnees();
        let sabotage = |etat_pct, riposte_pct, cible: Option<&str>| Evenement::Sabotage {
            flotte: 0,
            superviseur: 0,
            etat_pct,
            riposte_pct,
            cible: cible.map(str::to_string),
        };
        let nid = |mission: &str, repoussee| Evenement::NidReveille {
            mission: Some(mission.into()),
            bastion: None,
            repoussee,
        };
        let facture = |reseau: &str, coupe| Evenement::FactureReseau {
            reseau: reseau.into(),
            conso: 0.0,
            cout_tx: 0,
            rendu_tx: 0,
            avance_tx: 0,
            coupe,
            fin: false,
        };
        let etage = |m| Evenement::EtageOuvert {
            m,
            reste: Default::default(),
        };
        let plein = |batiment| Evenement::StockagePresquePlein {
            batiment,
            pct: 91.0,
        };
        let cadeau = |c: &str| Evenement::CadeauRecu {
            cadeau: c.into(),
            de: "Vera".into(),
        };
        let pret = |p: &str| Evenement::PretRembourse {
            preteur: p.into(),
            capital_tx: 1,
        };
        let train = |pille| Evenement::TrainPille {
            flotte: 0,
            logistic: "Vera".into(),
            pille,
            pille_kg: 0.0,
            flotte_detruite: false,
        };
        let cas: Vec<(Evenement, &[&str])> = vec![
            (sabotage(0, 0, None), &["court_circuit"]),
            (sabotage(0, 12, None), &["court_circuit", "souriez"]),
            (sabotage(40, 0, None), &[]),
            (sabotage(0, 12, Some("metropole:teide_1")), &[]),
            (nid("toxine_dose", true), &["tournee_generale"]),
            (
                nid("toxine_mere", true),
                &["tournee_generale", "fete_des_meres"],
            ),
            (nid("toxine_mere", false), &[]),
            (facture("electricite", true), &["dernier_rappel"]),
            (facture("eau", true), &[]),
            (facture("electricite", false), &[]),
            (etage(100), &["cave_a_vin"]),
            (etage(200), &[]),
            (etage(1_000), &["toucher_le_fond"]),
            (plein(IdBatiment::Entrepot), &["grenier_plein"]),
            (plein(IdBatiment::Foreuse), &[]),
            (cadeau("poupee_maudite"), &["elle_est_chez_vous"]),
            (cadeau("chaton"), &[]),
            (pret("Floresance"), &["sans_rancune"]),
            (pret("Vera"), &[]),
            (train(true), &["diligence"]),
            (train(false), &[]),
            (Evenement::LoterieGagnee { rang: 0, tx: 1 }, &[]),
            (
                Evenement::LoterieGagnee { rang: 2, tx: 1 },
                &["lot_de_consolation"],
            ),
            (Evenement::VerSeme { flotte: 0 }, &["il_court_toujours"]),
            (Evenement::VerAttaque { flotte: 0 }, &["aperitif"]),
            (Evenement::VagueArretee { ruche: 0 }, &["annule"]),
            (Evenement::Equipage, &[]),
        ];
        for (quoi, attendus) in cas {
            let mut etat = EtatBase::neuve(0);
            let nom = format!("{quoi:?}");
            noter(&mut etat, 10, quoi);
            let obtenus: Vec<&str> = etat.hauts_faits.iter().map(|h| h.id.as_str()).collect();
            assert_eq!(obtenus, attendus, "{nom}");
        }
        // Rien ne se perd en route : chaque badge nommé dans `du_journal` existe.
        let source = include_str!("badges.rs");
        let regles = source
            .split("pub fn du_journal")
            .nth(1)
            .and_then(|s| s.split("#[cfg(test)]").next())
            .unwrap();
        let nommes: BTreeSet<&str> = regles
            .split('"')
            .skip(1)
            .step_by(2)
            .filter(|s| !["electricite", "toxine_mere", "poupee_maudite", "Floresance"].contains(s))
            .collect();
        assert_eq!(nommes.len(), 41, "{nommes:?}");
        for id in nommes {
            let fiche = d.capitale.hauts_faits.iter().find(|f| f.id == id);
            assert!(fiche.is_some_and(|f| f.auto), "{id}");
        }
    }

    #[test]
    fn toutes_les_recherches_finies_font_un_rat_de_laboratoire() {
        let recherches = &donnees().production.recherche;
        let mut etat = EtatBase::neuve(0);
        for (i, r) in recherches.iter().enumerate() {
            assert_eq!(niveau(&etat, "rat_de_laboratoire"), None);
            etat.recherches.insert(r.id.clone());
            let finie = Evenement::RechercheFinie {
                recherche: r.id.clone(),
            };
            noter(&mut etat, i as i64, finie);
        }
        assert_eq!(niveau(&etat, "rat_de_laboratoire"), Some(0));
    }

    /// Les badges qui se lisent sur la base : chacun tombe quand sa mesure y est, pas avant.
    #[test]
    fn les_totaux_de_la_base_donnent_leurs_badges() {
        let d = donnees();
        type Geste = fn(&crate::donnees::Donnees, &mut EtatBase);
        let cas: Vec<(&str, Geste)> = vec![
            ("matelas", |_, e| e.tx = 1_000_000),
            ("petite_monnaie", |_, e| {
                e.devises = [("a", 5), ("b", 1), ("c", 2)]
                    .map(|(k, n)| (k.to_string(), n))
                    .into()
            }),
            ("toque", |d, e| {
                for r in &d.cuisine.rations {
                    let version = crate::cuisine::VersionRecette {
                        entrees: Vec::new(),
                        le: 0,
                    };
                    e.cuisine.livre.insert(r.id.clone(), vec![version]);
                }
            }),
            ("premier_de_la_classe", |d, e| {
                e.carnet = d.carnet.buts.iter().map(|b| b.id.clone()).collect()
            }),
            ("touche_a_tout", |_, e| {
                use crate::types::Ligue::*;
                e.cadeaux_ligue = vec![Raider, Trader, Worker, Support, Logistic]
            }),
            ("costume", |_, e| {
                let position = crate::bourse::Position {
                    nombre: 1,
                    cout_tx: 10.0,
                };
                e.portefeuille.insert("teide:sellr".into(), position);
            }),
        ];
        for (id, geste) in cas {
            let mut etat = EtatBase::neuve(0);
            etat.tx = 0;
            assert!(a_l_etat(d, &mut etat, 10).is_empty(), "{id}");
            geste(d, &mut etat);
            assert_eq!(a_l_etat(d, &mut etat, 20), [id]);
        }
    }

    /// Les jours de fête à Paris, les 1 337 kg et les 24 heures d'absence.
    #[test]
    fn les_badges_caches_du_calendrier_et_de_l_absence() {
        let d = donnees();
        // 1 797 206 400 : le 14 décembre 2026 à 0 h UTC.
        let jour = |n: i64, h: i64| 1_797_206_400 + n * 86_400 + h * 3600;
        let obtenus = |reel: i64, absence_s: i64, roche: f64| {
            let mut etat = EtatBase::neuve(0);
            etat.entrepot.insert("roche_brute".into(), roche);
            let compteurs = Compteurs {
                reel,
                absence_s,
                ..Compteurs::default()
            };
            hauts_faits_auto(d, &mut etat, compteurs, 10)
        };
        let vide: [&str; 0] = [];
        assert_eq!(obtenus(jour(9, 12), 0, 0.0), vide);
        // Minuit passé à Paris, encore le 23 à Greenwich.
        assert_eq!(obtenus(jour(9, 23), 0, 0.0), ["pas_de_treve"]);
        assert_eq!(obtenus(jour(11, 12), 0, 0.0), ["pas_de_treve"]);
        assert_eq!(obtenus(jour(12, 12), 0, 0.0), vide);
        assert_eq!(obtenus(jour(18, 12), 0, 0.0), ["bonne_annee"]);
        assert_eq!(obtenus(jour(0, 12), 86_399, 0.0), vide);
        assert_eq!(obtenus(jour(0, 12), 86_400, 0.0), ["grand_air"]);
        assert_eq!(obtenus(jour(0, 12), 0, 1_337.3), ["nombre_1337"]);
        assert_eq!(obtenus(jour(0, 12), 0, 1_338.0), vide);
    }
}
