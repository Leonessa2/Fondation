//! D1549, D1550 (Preda, 22/12 : « une épreuve de ligue, chaque ligue aurait ses épreuves », en plus de la guerre des drapeaux ; « celle que
//! tu as créée "épreuves de l'Ordre" serait pour les Workers ») : chaque semaine, une épreuve par ligue, la même pour tous ses
//! colons. L'énoncé sort du numéro de la semaine ; les objectifs des trois étoiles sortent d'une recherche complète des réponses
//! possibles, donc ils sont toujours atteignables. Rien ne se joue en direct : le colon prépare sa réponse, le moteur la juge.
//!
//! * Raider : composer une flotte prêtée contre une horde de l'Essaim (les règles du combat, avec son replay) ;
//! * Support : couvrir les postes d'un front avec des radars, des ateliers et des ravitailleurs ;
//! * Trader : une tournée de marchés ; Logistic : le convoi d'un train ;
//! * Worker : une des pièces des épreuves de montage (D1525, `epreuves.rs`).

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex, OnceLock};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::combat::{self, Camp, Cible, Combat, Hasard, UniteCombat};
use crate::donnees::{donnees, Donnees};
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::faconneuse::MontageLigne;
use crate::flottes::Vaisseau;
use crate::types::Ligue;

/// Les ligues, dans l'ordre de l'écran.
pub const LIGUES: [Ligue; 5] = [
    Ligue::Raider,
    Ligue::Trader,
    Ligue::Worker,
    Ligue::Support,
    Ligue::Logistic,
];

// --- Les données -----------------------------------------------------------------------------------------------------

/// Contenu de `donnees/epreuves_ligue.toml`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesEpreuvesLigue {
    /// Chaque étoile gagnée dans la semaine, une fois.
    #[ts(type = "number")]
    pub etoile_tx: i64,
    /// Les étoiles des tant de meilleurs colons de chaque ligue comptent pour leur planète.
    pub meilleurs: usize,
    /// D1550 : ce que reçoit le Trésor public de chaque planète à la clôture, de la première à la dernière.
    #[ts(type = "Array<number>")]
    pub gains_tx: Vec<i64>,
    pub assaut: ReglesAssaut,
    pub couverture: ReglesCouverture,
    pub tournee: ReglesTournee,
    pub convoi: ReglesConvoi,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesAssaut {
    pub vehicules_max: u32,
    pub budget: u32,
    /// La force de la horde, et les genres où elle est tirée.
    pub force: f64,
    pub genres: Vec<GenreHorde>,
    pub passent_pct: (f64, f64),
    #[serde(rename = "vehicule")]
    pub vehicules: Vec<VehiculePrete>,
}

/// Un genre d'unité de l'Essaim, et sa force.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct GenreHorde {
    pub genre: String,
    pub force: f64,
}

/// Un véhicule prêté aux Raiders, et ce qu'il prend sur le budget.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct VehiculePrete {
    pub modele: String,
    pub points: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesCouverture {
    pub colonnes: i32,
    pub rangees: i32,
    pub postes: usize,
    pub rochers: usize,
    pub feux: usize,
    #[serde(rename = "appui")]
    pub appuis: Vec<AppuiPrete>,
}

/// Un appui des Supports et sa portée, en cases.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct AppuiPrete {
    pub sorte: Appui,
    pub portee: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Appui {
    Radar,
    Atelier,
    Ravitailleur,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesTournee {
    pub marches: usize,
    pub etapes_max: usize,
    pub mise_tx: f64,
    pub soute_kg: f64,
    pub km_par_case: f64,
    pub kmh: f64,
    pub risques_pct: f64,
    pub seuil_pct: f64,
    pub marchandises: Vec<Marchandise>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct Marchandise {
    pub objet: String,
    /// Le prix au kilo.
    pub prix: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesConvoi {
    pub gares: usize,
    pub wagons_max: u32,
    pub km_par_case: f64,
    pub kmh: f64,
    /// Ce que pèse la locomotive, en wagons.
    pub locomotive: f64,
    pub carburant_kg_km: f64,
}

// --- L'énoncé de la semaine ------------------------------------------------------------------------------------------

/// Un poste du front : sa case et les appuis qu'il attend.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Poste {
    pub x: i32,
    pub y: i32,
    pub besoins: Vec<Appui>,
}

/// Un marché de la tournée ; le premier est le départ. x et y vont de 0 à 100 et de 0 à 70.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Marche {
    pub x: f64,
    pub y: f64,
    pub vend: Marchandise,
    pub achete: Vec<Marchandise>,
}

/// Une gare du convoi ; la première est la Capitale (aucun wagon à livrer).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Gare {
    pub x: f64,
    pub y: f64,
    pub wagons: u32,
    /// L'heure à ne pas dépasser, depuis le départ.
    pub avant_h: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "genre", rename_all = "snake_case")]
pub enum Enonce {
    Montage {
        piece: String,
    },
    Assaut {
        budget: u32,
        vehicules: Vec<VehiculePrete>,
        vehicules_max: u32,
        /// La horde, par genre.
        ennemis: Vec<(String, usize)>,
    },
    Couverture {
        colonnes: i32,
        rangees: i32,
        base: (i32, i32),
        postes: Vec<Poste>,
        rochers: Vec<(i32, i32)>,
        /// Les cases sous le feu.
        feu: Vec<(i32, i32)>,
        appuis: Vec<AppuiPrete>,
    },
    Tournee {
        lieux: Vec<Marche>,
        /// Les routes dangereuses, par paires de marchés.
        risques: Vec<(usize, usize)>,
        /// Les heures de route d'un marché à l'autre.
        heures: Vec<Vec<f64>>,
        mise_tx: f64,
        soute_kg: f64,
        etapes_max: usize,
        /// Le bénéfice qu'il faut pour réussir.
        gain_min: f64,
    },
    Convoi {
        lieux: Vec<Gare>,
        heures: Vec<Vec<f64>>,
        wagons_max: u32,
    },
}

/// L'épreuve d'une ligue pour une semaine, et les objectifs de ses trois étoiles.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EpreuveSemaine {
    pub ligue: Ligue,
    #[ts(type = "number")]
    pub semaine: i64,
    pub enonce: Enonce,
    pub cibles: [f64; 3],
    /// Vrai : la valeur doit atteindre l'objectif ; faux : ne pas le dépasser.
    pub plus_haut: [bool; 3],
}

// --- La réponse et son jugement --------------------------------------------------------------------------------------

/// Un appui posé sur le front.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Pose {
    pub sorte: Appui,
    pub x: i32,
    pub y: i32,
}

/// Une étape de la tournée : le marché, et s'il y charge sa marchandise. La première est le départ.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Etape {
    pub lieu: usize,
    pub charge: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "genre", rename_all = "snake_case")]
pub enum Reponse {
    Montage {
        montage: Box<MontageLigne>,
    },
    Assaut {
        #[ts(type = "Record<string, number>")]
        flotte: BTreeMap<String, u32>,
    },
    Couverture {
        poses: Vec<Pose>,
    },
    Tournee {
        etapes: Vec<Etape>,
    },
    /// Les gares dans l'ordre ; 0 : le train repasse à la Capitale.
    Convoi {
        arrets: Vec<usize>,
    },
}

/// Où en est la réponse après chaque étape (tournée, convoi).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Pas {
    pub heures: f64,
    /// L'argent en main (tournée), ou le carburant brûlé (convoi).
    pub compte: f64,
    /// Ce que porte la soute en repartant, et combien de kilos ; ou les wagons.
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub objet: Option<String>,
    pub quantite: f64,
    /// Ce que l'étape a rapporté.
    pub vente: f64,
    /// La route était dangereuse, ou la livraison en retard.
    pub alerte: bool,
}

/// Le jugement d'une réponse, même incomplète : ce qu'elle vaut, et si elle réussit l'épreuve.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Jugement {
    pub reussie: bool,
    pub valeurs: [f64; 3],
    pub etoiles: [bool; 3],
    /// Les postes encore sans l'appui qu'ils attendent (couverture).
    pub manque: Vec<(usize, Appui)>,
    pub pas: Vec<Pas>,
    /// Le combat, à revoir en replay (assaut).
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub combat: Option<Box<Combat>>,
}

impl Jugement {
    fn neuf(reussie: bool, valeurs: [f64; 3]) -> Jugement {
        Jugement {
            reussie,
            valeurs,
            etoiles: [false; 3],
            manque: Vec::new(),
            pas: Vec::new(),
            combat: None,
        }
    }
}

/// Ce qu'un colon a fait cette semaine à l'épreuve de sa ligue : sa meilleure valeur pour chaque objectif.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SemaineLigue {
    #[ts(type = "number")]
    pub semaine: i64,
    pub ligue: Ligue,
    pub valeurs: [f64; 3],
    pub etoiles: u32,
    /// Les étoiles déjà payées cette semaine, toutes ligues confondues.
    pub payees: u32,
    /// Sa dernière réponse réussie, pour la reprendre.
    pub reponse: Reponse,
}

// --- Fabriquer l'épreuve ---------------------------------------------------------------------------------------------

/// Un tirage qui ne dépend que de la semaine, de la ligue et de l'essai.
fn des(semaine: i64, ligue: Ligue, essai: usize) -> Hasard {
    Hasard::nouveau(semaine * 7_919 + essai as i64, ligue as usize + 1, 77)
}
fn entier(h: &mut Hasard, n: usize) -> usize {
    ((h.suivant() * n as f64) as usize).min(n.saturating_sub(1))
}
/// Arrondi à une part de l'unité (10 : au dixième) : les heures se lisent et s'ajoutent sans surprise.
fn arrondi(x: f64, parts: f64) -> f64 {
    (x * parts).round() / parts
}

/// L'épreuve de cette ligue, cette semaine. Gardée en mémoire : ses objectifs demandent une recherche.
pub fn epreuve(ligue: Ligue, semaine: i64) -> Arc<EpreuveSemaine> {
    type Cache = Mutex<HashMap<(Ligue, i64), Arc<EpreuveSemaine>>>;
    static CACHE: OnceLock<Cache> = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    let cle = (ligue, semaine);
    if let Some(e) = cache.lock().ok().and_then(|c| c.get(&cle).cloned()) {
        return e;
    }
    let e = Arc::new(fabriquer(donnees(), ligue, semaine));
    if let Ok(mut c) = cache.lock() {
        c.insert(cle, e.clone());
    }
    e
}

fn fabriquer(d: &Donnees, ligue: Ligue, semaine: i64) -> EpreuveSemaine {
    let r = &d.epreuves_ligue;
    let (enonce, cibles, plus_haut) = match ligue {
        Ligue::Worker => {
            let toutes = &d.epreuves.epreuves;
            let f = &toutes[semaine.rem_euclid(toutes.len() as i64) as usize];
            (
                Enonce::Montage {
                    piece: f.piece.clone(),
                },
                [f64::from(f.cycles), f.perte, f64::from(f.cases)],
                [false; 3],
            )
        }
        Ligue::Raider => assaut(d, &r.assaut, semaine),
        Ligue::Support => couverture(&r.couverture, semaine),
        Ligue::Trader => tournee(&r.tournee, semaine),
        Ligue::Logistic => convoi(&r.convoi, semaine),
    };
    EpreuveSemaine {
        ligue,
        semaine,
        enonce,
        cibles,
        plus_haut,
    }
}

type Fabrique = (Enonce, [f64; 3], [bool; 3]);

/// Garde les plus petites valeurs de chaque objectif parmi les réponses qui réussissent.
fn meilleures(mieux: &mut [f64; 3], valeurs: [f64; 3]) {
    for (m, v) in mieux.iter_mut().zip(valeurs) {
        *m = m.min(v);
    }
}

// Raider --------------------------------------------------------------------------------------------------------------

/// Le combat d'une flotte prêtée contre la horde de l'épreuve, en rase campagne, sans météo ; la semaine donne le tirage, le
/// même pour tous.
fn combattre(
    d: &Donnees,
    flotte: &BTreeMap<String, u32>,
    ennemis: &[(String, usize)],
    semaine: i64,
) -> Combat {
    let (mut unites, mut profils) = (Vec::new(), Vec::new());
    let mut modeles = Vec::new();
    for (modele, n) in flotte {
        let mut v = Vaisseau::d_usine(d, modele);
        if !v.arme(d) {
            v.equipements.push("veh_combat".into());
            v.contenus.insert("veh_combat".into(), BTreeMap::new());
        }
        let profil = combat::profil_vehicule(d, &v, &mut BTreeMap::new());
        for _ in 0..*n {
            unites.push(UniteCombat {
                camp: Camp::Assaillant,
                genre: "tank".into(),
                vaisseau: Some(modeles.len()),
                modele: None,
            });
            profils.push(profil.clone());
            modeles.push(modele.clone());
        }
    }
    for (genre, n) in ennemis {
        let profil = combat::profil_essaim(d, genre);
        for _ in 0..*n {
            unites.push(UniteCombat {
                camp: Camp::Defenseur,
                genre: genre.clone(),
                vaisseau: None,
                modele: None,
            });
            profils.push(profil.clone());
        }
    }
    let regle = Cible {
        genre: "",
        gardes: &[],
        gardes_max: 0,
    };
    let pleine = vec![1.0; unites.len()];
    let hasard = Hasard::nouveau(semaine, 0, 0);
    let (sante, salves) = combat::echanger(d, &unites, &profils, pleine, &regle, hasard, None);
    let fin = sante.last().cloned().unwrap_or_default();
    let debout = |camp: Camp| {
        unites
            .iter()
            .zip(&fin)
            .any(|(u, h)| u.camp == camp && *h > 0.0)
    };
    let (flotte_detruite, aneantie) = (!debout(Camp::Assaillant), !debout(Camp::Defenseur));
    Combat {
        instant: semaine,
        ruche: 0,
        niveau: 1,
        flotte: 0,
        unites,
        sante,
        salves,
        ruche_detruite: false,
        lieu: None,
        flotte_detruite,
        defense: None,
        raid: None,
        interception: None,
        train: None,
        horde: Some(crate::rencontres::IssueHorde {
            elle_attaque: false,
            aneantie,
            biomasse_kg: 0.0,
        }),
        structure: None,
        meteo: None,
        modeles: vec![modeles],
    }
}

fn valeurs_assaut(c: &Combat, points: u32) -> (bool, [f64; 3]) {
    let fin = c.sante.last().cloned().unwrap_or_default();
    let perdus = c
        .unites
        .iter()
        .zip(&fin)
        .filter(|(u, h)| u.camp == Camp::Assaillant && **h <= 0.0)
        .count();
    (
        c.horde.as_ref().is_some_and(|h| h.aneantie),
        [c.salves.len() as f64, perdus as f64, f64::from(points)],
    )
}

/// Toutes les flottes d'au plus `budget` points et `places` véhicules.
fn flottes(vehicules: &[VehiculePrete], budget: u32, places: u32) -> Vec<BTreeMap<String, u32>> {
    let Some((v, suite)) = vehicules.split_first() else {
        return vec![BTreeMap::new()];
    };
    (0..=(budget / v.points.max(1)).min(places))
        .flat_map(|n| {
            flottes(suite, budget - n * v.points, places - n)
                .into_iter()
                .map(move |mut f| {
                    if n > 0 {
                        f.insert(v.modele.clone(), n);
                    }
                    f
                })
        })
        .collect()
}

fn points(vehicules: &[VehiculePrete], flotte: &BTreeMap<String, u32>) -> u32 {
    vehicules
        .iter()
        .map(|v| v.points * flotte.get(&v.modele).copied().unwrap_or(0))
        .sum()
}

fn assaut(d: &Donnees, r: &ReglesAssaut, semaine: i64) -> Fabrique {
    let toutes = flottes(&r.vehicules, r.budget, r.vehicules_max);
    // La première horde qui n'est ni imprenable ni trop facile ; à défaut, la plus proche.
    let (_, ennemis, mieux) = (0..12)
        .map(|essai| {
            let ennemis = horde(r, semaine, essai);
            let mut mieux = [f64::INFINITY; 3];
            let mut passent = 0;
            for f in &toutes {
                let c = combattre(d, f, &ennemis, semaine);
                let (reussie, v) = valeurs_assaut(&c, points(&r.vehicules, f));
                if reussie {
                    passent += 1;
                    meilleures(&mut mieux, v);
                }
            }
            let pct = 100.0 * f64::from(passent) / toutes.len() as f64;
            let ecart = if pct <= 0.0 {
                f64::INFINITY
            } else {
                (r.passent_pct.0 - pct).max(pct - r.passent_pct.1).max(0.0)
            };
            (ecart, ennemis, mieux)
        })
        .scan(false, |fini, x| {
            let suite = (!*fini).then_some(());
            *fini |= x.0 <= 0.0;
            suite.map(|()| x)
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .expect("au moins un essai");
    let enonce = Enonce::Assaut {
        budget: r.budget,
        vehicules: r.vehicules.clone(),
        vehicules_max: r.vehicules_max,
        ennemis,
    };
    (enonce, mieux, [false; 3])
}

/// Trois genres de l'Essaim tirés au hasard, à la force voulue.
fn horde(r: &ReglesAssaut, semaine: i64, essai: usize) -> Vec<(String, usize)> {
    let mut h = des(semaine, Ligue::Raider, essai);
    let mut genres: Vec<&GenreHorde> = r.genres.iter().collect();
    let mut reste = r.force;
    let mut ennemis = Vec::new();
    for k in 0..3 {
        let g = genres.swap_remove(entier(&mut h, genres.len()));
        let part = if k == 2 {
            reste
        } else {
            reste * (0.3 + 0.3 * h.suivant())
        };
        let n = (part / g.force).round().max(1.0);
        reste = (reste - n * g.force).max(0.0);
        ennemis.push((g.genre.clone(), n as usize));
    }
    ennemis
}

// Support -------------------------------------------------------------------------------------------------------------

fn cases_entre(a: (i32, i32), b: (i32, i32)) -> i32 {
    (a.0 - b.0).abs() + (a.1 - b.1).abs()
}

fn couverture(r: &ReglesCouverture, semaine: i64) -> Fabrique {
    (0..)
        .find_map(|essai| front(r, semaine, essai))
        .expect("un front se couvre toujours après quelques tirages")
}

/// Un front tiré au hasard ; aucun si un poste ne peut pas être couvert, ou s'il est trop simple.
fn front(r: &ReglesCouverture, semaine: i64, essai: usize) -> Option<Fabrique> {
    let mut h = des(semaine, Ligue::Support, essai);
    let base = (r.colonnes / 2, r.rangees - 1);
    let mut cases: Vec<(i32, i32)> = (0..r.rangees)
        .flat_map(|y| (0..r.colonnes).map(move |x| (x, y)))
        .filter(|c| *c != base)
        .collect();
    let mut postes: Vec<Poste> = Vec::new();
    while postes.len() < r.postes {
        let libres: Vec<(i32, i32)> = cases
            .iter()
            .copied()
            .filter(|c| {
                c.1 < r.rangees - 2 && postes.iter().all(|p| cases_entre((p.x, p.y), *c) > 1)
            })
            .collect();
        if libres.is_empty() {
            return None;
        }
        let (x, y) = libres[entier(&mut h, libres.len())];
        // Chacun attend un appui, un poste sur deux un second ; chaque sorte revient.
        let premier = postes.len() % r.appuis.len();
        let mut besoins = vec![r.appuis[premier].sorte];
        if h.suivant() < 0.6 {
            besoins.push(r.appuis[(premier + 1 + entier(&mut h, 2)) % r.appuis.len()].sorte);
        }
        besoins.sort();
        cases.retain(|c| *c != (x, y));
        postes.push(Poste { x, y, besoins });
    }
    let feu: Vec<(i32, i32)> = cases
        .iter()
        .copied()
        .filter(|c| {
            postes
                .iter()
                .take(r.feux)
                .any(|p| cases_entre((p.x, p.y), *c) == 1)
        })
        .collect();
    let mut rochers = Vec::new();
    for _ in 0..r.rochers {
        rochers.push(cases.swap_remove(entier(&mut h, cases.len())));
    }
    rochers.sort_unstable();
    let feu: Vec<_> = feu.into_iter().filter(|c| !rochers.contains(c)).collect();

    // Chaque sorte d'appui se place sans gêner les autres : le meilleur de chacune fait le meilleur du front.
    let mut cibles = [0.0; 3];
    for a in &r.appuis {
        let siens: Vec<(i32, i32)> = postes
            .iter()
            .filter(|p| p.besoins.contains(&a.sorte))
            .map(|p| (p.x, p.y))
            .collect();
        let couverts: Vec<((i32, i32), usize)> = cases
            .iter()
            .map(|c| {
                let m = siens
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| cases_entre(**p, *c) <= a.portee)
                    .map(|(i, _)| 1 << i)
                    .sum();
                (*c, m)
            })
            .filter(|c| c.1 != 0)
            .collect();
        let cout: [&dyn Fn((i32, i32)) -> i32; 3] =
            [&|_| 1, &|c| i32::from(feu.contains(&c)), &|c| {
                cases_entre(c, base)
            }];
        for (cible, cout) in cibles.iter_mut().zip(cout) {
            let mut mieux = vec![i32::MAX; 1 << siens.len()];
            mieux[0] = 0;
            for m in 0..mieux.len() {
                if mieux[m] == i32::MAX {
                    continue;
                }
                for (c, couvre) in &couverts {
                    let k = m | couvre;
                    mieux[k] = mieux[k].min(mieux[m] + cout(*c));
                }
            }
            match mieux[mieux.len() - 1] {
                i32::MAX => return None,
                x => *cible += f64::from(x),
            }
        }
    }
    // Trop simple : un appui par sorte suffirait.
    if cibles[0] < r.appuis.len() as f64 + 2.0 {
        return None;
    }
    let enonce = Enonce::Couverture {
        colonnes: r.colonnes,
        rangees: r.rangees,
        base,
        postes,
        rochers,
        feu,
        appuis: r.appuis.clone(),
    };
    Some((enonce, cibles, [false; 3]))
}

// Trader et Logistic --------------------------------------------------------------------------------------------------

/// Des lieux bien séparés sur une carte de 100 × 70 ; le premier est le départ, en bas au milieu.
fn lieux(h: &mut Hasard, n: usize) -> Vec<(f64, f64)> {
    let mut l = vec![(50.0, 60.0)];
    let mut ecart = 24.0;
    while l.len() < n + 1 {
        let p = (
            (8.0 + h.suivant() * 84.0).round(),
            (8.0 + h.suivant() * 54.0).round(),
        );
        if l.iter().all(|q| distance(*q, p) >= ecart) {
            l.push(p);
        } else {
            ecart *= 0.99;
        }
    }
    l
}
fn distance(a: (f64, f64), b: (f64, f64)) -> f64 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}
/// Les heures de route entre les lieux, au dixième.
fn heures(l: &[(f64, f64)], km_par_case: f64, kmh: f64) -> Vec<Vec<f64>> {
    l.iter()
        .map(|a| {
            l.iter()
                .map(|b| arrondi(distance(*a, *b) * km_par_case / kmh, 10.0))
                .collect()
        })
        .collect()
}

fn tournee(r: &ReglesTournee, semaine: i64) -> Fabrique {
    let mut h = des(semaine, Ligue::Trader, 0);
    let places = lieux(&mut h, r.marches);
    let n = r.marchandises.len();
    let decalage = entier(&mut h, n);
    let marches: Vec<Marche> = places
        .iter()
        .enumerate()
        .map(|(i, &(x, y))| {
            let vendu = (i + decalage) % n;
            let prix = |k: usize, f: f64| Marchandise {
                objet: r.marchandises[k].objet.clone(),
                prix: arrondi(r.marchandises[k].prix * f, 10.0),
            };
            let vend = prix(vendu, 0.55 + 0.3 * h.suivant());
            let mut achete = Vec::new();
            let premier = entier(&mut h, n);
            for k in (0..n).map(|k| (premier + k) % n).filter(|k| *k != vendu) {
                if achete.len() < 3 {
                    achete.push(prix(k, 1.0 + 0.7 * h.suivant()));
                }
            }
            Marche { x, y, vend, achete }
        })
        .collect();
    let mut risques = Vec::new();
    for a in 0..places.len() {
        for b in a + 1..places.len() {
            if h.suivant() * 100.0 < r.risques_pct {
                risques.push((a, b));
            }
        }
    }
    let mut enonce = Enonce::Tournee {
        lieux: marches,
        risques,
        heures: heures(&places, r.km_par_case, r.kmh),
        mise_tx: r.mise_tx,
        soute_kg: r.soute_kg,
        etapes_max: r.etapes_max,
        gain_min: 0.0,
    };
    // Toutes les tournées : le meilleur bénéfice, puis le plus court et le plus sûr parmi celles qui en rapportent assez.
    let mut toutes: Vec<[f64; 3]> = Vec::new();
    let mut suite = Vec::new();
    parcourir(&mut suite, places.len(), r.etapes_max, &mut |s| {
        for charges in 0..1usize << s.len() {
            let etapes: Vec<Etape> = std::iter::once(&0)
                .chain(s)
                .enumerate()
                .map(|(i, &lieu)| Etape {
                    lieu,
                    charge: charges >> i & 1 == 1,
                })
                .collect();
            if let Some((v, _)) = rouler_tournee(&enonce, &etapes, false) {
                toutes.push(v);
            }
        }
    });
    let max = toutes.iter().map(|v| v[0]).fold(0.0, f64::max);
    let seuil = (max * r.seuil_pct / 100.0 / 10.0).floor() * 10.0;
    let mut mieux = [f64::INFINITY; 3];
    for v in toutes.iter().filter(|v| v[0] >= seuil) {
        meilleures(&mut mieux, *v);
    }
    if let Enonce::Tournee { gain_min, .. } = &mut enonce {
        *gain_min = seuil;
    }
    // Un peu de marge sur le bénéfice et sur les heures : l'étoile ne se joue pas à un tour de roue.
    let cibles = [
        (max * 0.95 / 10.0).floor() * 10.0,
        arrondi(mieux[1] * 1.03, 10.0),
        mieux[2],
    ];
    (enonce, cibles, [true, false, false])
}

/// Appelle `f` pour chaque suite d'au plus `max` lieux différents (sans le départ).
fn parcourir(suite: &mut Vec<usize>, n: usize, max: usize, f: &mut dyn FnMut(&[usize])) {
    if !suite.is_empty() {
        f(suite);
    }
    if suite.len() == max {
        return;
    }
    for l in 1..n {
        if !suite.contains(&l) {
            suite.push(l);
            parcourir(suite, n, max, f);
            suite.pop();
        }
    }
}

/// Ce que donne une tournée : bénéfice, heures et routes dangereuses ; aucune si elle repasse par un marché ou en fait trop.
fn rouler_tournee(e: &Enonce, etapes: &[Etape], detail: bool) -> Option<([f64; 3], Vec<Pas>)> {
    let Enonce::Tournee {
        lieux,
        risques,
        heures,
        mise_tx,
        soute_kg,
        etapes_max,
        ..
    } = e
    else {
        return None;
    };
    let unique = etapes
        .iter()
        .enumerate()
        .all(|(i, s)| s.lieu < lieux.len() && !etapes[..i].iter().any(|a| a.lieu == s.lieu));
    if etapes.first()?.lieu != 0 || etapes.len() > etapes_max + 1 || !unique {
        return None;
    }
    let (mut tx, mut h, mut dangers) = (*mise_tx, 0.0, 0);
    let mut soute: Option<(&str, f64)> = None;
    let mut pas = Vec::new();
    for (i, s) in etapes.iter().enumerate() {
        let m = &lieux[s.lieu];
        let mut alerte = false;
        if i > 0 {
            let de = etapes[i - 1].lieu;
            h += heures[de][s.lieu];
            alerte = risques.contains(&(de.min(s.lieu), de.max(s.lieu)));
            dangers += usize::from(alerte);
        }
        let mut vente = 0.0;
        if let Some((objet, kg)) = soute {
            if let Some(a) = m.achete.iter().find(|a| a.objet == objet) {
                vente = (kg * a.prix).round();
                tx += vente;
                soute = None;
            }
        }
        // La soute ne porte qu'une marchandise à la fois : pleine de ce que personne n'a repris, elle ne charge rien.
        if s.charge && soute.is_none() {
            let kg = (tx / m.vend.prix).floor().min(*soute_kg);
            if kg >= 1.0 {
                tx -= (kg * m.vend.prix).round();
                soute = Some((&m.vend.objet, kg));
            }
        }
        if detail {
            pas.push(Pas {
                heures: arrondi(h, 10.0),
                compte: tx,
                objet: soute.map(|x| x.0.to_string()),
                quantite: soute.map_or(0.0, |x| x.1),
                vente,
                alerte,
            });
        }
    }
    Some(([tx - mise_tx, arrondi(h, 10.0), dangers as f64], pas))
}

fn convoi(r: &ReglesConvoi, semaine: i64) -> Fabrique {
    let mut h = des(semaine, Ligue::Logistic, 0);
    let places = lieux(&mut h, r.gares);
    // De deux à trois voyages : jamais tout en un seul.
    let mut wagons: Vec<u32> = (0..r.gares).map(|_| 1 + entier(&mut h, 3) as u32).collect();
    while wagons.iter().sum::<u32>() <= r.wagons_max + 2 {
        let i = entier(&mut h, r.gares);
        wagons[i] = (wagons[i] + 1).min(3);
    }
    let temps = heures(&places, r.km_par_case, r.kmh);
    let mut gares: Vec<Gare> = places
        .iter()
        .enumerate()
        .map(|(i, &(x, y))| Gare {
            x,
            y,
            wagons: if i == 0 { 0 } else { wagons[i - 1] },
            avant_h: 0.0,
        })
        .collect();
    // Les heures à ne pas dépasser : celles d'une tournée faisable, un peu serrées ou un peu larges.
    let mut ordre: Vec<usize> = (1..=r.gares).collect();
    for i in (1..ordre.len()).rev() {
        ordre.swap(i, entier(&mut h, i + 1));
    }
    let (mut t, mut ou, mut charge) = (0.0, 0, 0);
    for g in ordre {
        if charge + gares[g].wagons > r.wagons_max {
            t += temps[ou][0];
            (ou, charge) = (0, 0);
        }
        t += temps[ou][g];
        ou = g;
        charge += gares[g].wagons;
        gares[g].avant_h = arrondi((t * (0.8 + 0.35 * h.suivant())).max(temps[0][g]), 2.0).max(0.5);
    }
    let enonce = Enonce::Convoi {
        lieux: gares,
        heures: temps,
        wagons_max: r.wagons_max,
    };
    let mut mieux = [f64::INFINITY; 3];
    let mut suite = Vec::new();
    parcourir(&mut suite, places.len(), r.gares, &mut |s| {
        if s.len() < r.gares {
            return;
        }
        for retours in 0..1usize << (s.len() - 1) {
            let mut arrets = Vec::with_capacity(2 * s.len());
            for (i, g) in s.iter().enumerate() {
                if i > 0 && retours >> (i - 1) & 1 == 1 {
                    arrets.push(0);
                }
                arrets.push(*g);
            }
            if let Some((true, v, _)) = rouler_convoi(r, &enonce, &arrets, false) {
                meilleures(&mut mieux, v);
            }
        }
    });
    let cibles = [
        arrondi(mieux[0] * 1.03, 10.0),
        (mieux[1] * 1.03 / 10.0).ceil() * 10.0,
        mieux[2],
    ];
    (enonce, cibles, [false; 3])
}

/// Ce que donne un convoi : s'il a tout livré, ses heures, son carburant et ses retards ; aucun s'il est mal formé.
fn rouler_convoi(
    r: &ReglesConvoi,
    e: &Enonce,
    arrets: &[usize],
    detail: bool,
) -> Option<(bool, [f64; 3], Vec<Pas>)> {
    let Enonce::Convoi {
        lieux,
        heures,
        wagons_max,
    } = e
    else {
        return None;
    };
    if arrets.iter().any(|a| *a >= lieux.len()) || arrets.len() > 2 * lieux.len() {
        return None;
    }
    let livre = |i: usize, g: usize| g == 0 || !arrets[..i].contains(&g);
    if arrets.iter().enumerate().any(|(i, g)| !livre(i, *g)) {
        return None;
    }
    // À chaque départ de la Capitale : juste les wagons des gares visitées avant d'y repasser.
    let a_charger = |i: usize| -> u32 {
        arrets[i..]
            .iter()
            .take_while(|g| **g != 0)
            .map(|g| lieux[*g].wagons)
            .sum()
    };
    let mut wagons = a_charger(0);
    if wagons > *wagons_max {
        return None;
    }
    let (mut ou, mut h, mut kg, mut retards) = (0, 0.0, 0.0, 0);
    let mut pas = Vec::new();
    for (i, &g) in arrets.iter().enumerate() {
        let km = distance((lieux[ou].x, lieux[ou].y), (lieux[g].x, lieux[g].y)) * r.km_par_case;
        h += heures[ou][g];
        kg += km * r.carburant_kg_km * (r.locomotive + f64::from(wagons)) / r.locomotive;
        let retard = g != 0 && h > lieux[g].avant_h + 1e-6;
        if g == 0 {
            wagons = a_charger(i + 1);
            if wagons > *wagons_max {
                return None;
            }
        } else {
            wagons -= lieux[g].wagons;
            retards += usize::from(retard);
        }
        ou = g;
        if detail {
            pas.push(Pas {
                heures: arrondi(h, 10.0),
                compte: kg.round(),
                objet: None,
                quantite: f64::from(wagons),
                vente: 0.0,
                alerte: retard,
            });
        }
    }
    let livrees = (1..lieux.len()).all(|g| arrets.contains(&g));
    Some((livrees, [arrondi(h, 10.0), kg.round(), retards as f64], pas))
}

// --- Juger et présenter ----------------------------------------------------------------------------------------------

/// Juge une réponse à l'épreuve de cette ligue, cette semaine ; une réponse incomplète se juge aussi (pour l'écran).
pub fn juger(ligue: Ligue, semaine: i64, reponse: &Reponse) -> Result<Jugement, Refus> {
    let d = donnees();
    let r = &d.epreuves_ligue;
    let e = epreuve(ligue, semaine);
    let mut j = match (&e.enonce, reponse) {
        (Enonce::Montage { piece }, Reponse::Montage { montage }) => {
            let fiche = d.epreuves.fiche(piece).ok_or(Refus::DemandeInvalide)?;
            let m = crate::epreuves::juger(d, fiche, montage)?;
            Jugement::neuf(true, [f64::from(m.cycles), m.perte, f64::from(m.cases)])
        }
        (
            Enonce::Assaut {
                budget,
                vehicules,
                vehicules_max,
                ennemis,
            },
            Reponse::Assaut { flotte },
        ) => {
            let pts = points(vehicules, flotte);
            if flotte
                .keys()
                .any(|m| !vehicules.iter().any(|v| v.modele == *m))
                || flotte.values().sum::<u32>() > *vehicules_max
                || flotte.values().any(|n| *n > *vehicules_max)
                || pts > *budget
            {
                return Err(Refus::DemandeInvalide);
            }
            let combat = combattre(d, flotte, ennemis, semaine);
            let (reussie, valeurs) = valeurs_assaut(&combat, pts);
            Jugement {
                combat: Some(Box::new(combat)),
                ..Jugement::neuf(reussie, valeurs)
            }
        }
        (Enonce::Couverture { .. }, Reponse::Couverture { poses }) => couvrir(&e.enonce, poses)?,
        (Enonce::Tournee { gain_min, .. }, Reponse::Tournee { etapes }) => {
            let (valeurs, pas) =
                rouler_tournee(&e.enonce, etapes, true).ok_or(Refus::DemandeInvalide)?;
            Jugement {
                pas,
                ..Jugement::neuf(valeurs[0] >= gain_min.max(1.0), valeurs)
            }
        }
        (Enonce::Convoi { .. }, Reponse::Convoi { arrets }) => {
            let (livre, valeurs, pas) =
                rouler_convoi(&r.convoi, &e.enonce, arrets, true).ok_or(Refus::DemandeInvalide)?;
            Jugement {
                pas,
                ..Jugement::neuf(livre, valeurs)
            }
        }
        _ => return Err(Refus::DemandeInvalide),
    };
    if j.reussie {
        j.etoiles = etoiles(&e, &j.valeurs);
    }
    Ok(j)
}

fn couvrir(e: &Enonce, poses: &[Pose]) -> Result<Jugement, Refus> {
    let Enonce::Couverture {
        colonnes,
        rangees,
        base,
        postes,
        rochers,
        feu,
        appuis,
    } = e
    else {
        return Err(Refus::DemandeInvalide);
    };
    let valide = |i: usize, p: &Pose| {
        (0..*colonnes).contains(&p.x)
            && (0..*rangees).contains(&p.y)
            && (p.x, p.y) != *base
            && !rochers.contains(&(p.x, p.y))
            && !postes.iter().any(|q| (q.x, q.y) == (p.x, p.y))
            && !poses[..i].contains(p)
    };
    if poses.iter().enumerate().any(|(i, p)| !valide(i, p)) {
        return Err(Refus::DemandeInvalide);
    }
    let portee = |s: Appui| appuis.iter().find(|a| a.sorte == s).map_or(0, |a| a.portee);
    let manque: Vec<(usize, Appui)> = postes
        .iter()
        .enumerate()
        .flat_map(|(i, p)| p.besoins.iter().map(move |b| (i, p, *b)))
        .filter(|(_, p, b)| {
            !poses
                .iter()
                .any(|q| q.sorte == *b && cases_entre((q.x, q.y), (p.x, p.y)) <= portee(*b))
        })
        .map(|(i, _, b)| (i, b))
        .collect();
    let exposes = poses.iter().filter(|p| feu.contains(&(p.x, p.y))).count();
    let trajet: i32 = poses.iter().map(|p| cases_entre((p.x, p.y), *base)).sum();
    Ok(Jugement {
        reussie: manque.is_empty(),
        manque,
        ..Jugement::neuf(
            true,
            [poses.len() as f64, exposes as f64, f64::from(trajet)],
        )
    })
}

/// Les étoiles que valent ces valeurs.
pub fn etoiles(e: &EpreuveSemaine, valeurs: &[f64; 3]) -> [bool; 3] {
    std::array::from_fn(|i| {
        if e.plus_haut[i] {
            valeurs[i] >= e.cibles[i] - 1e-6
        } else {
            valeurs[i] <= e.cibles[i] + 1e-6
        }
    })
}

/// La semaine du colon, si elle est encore en cours.
pub fn en_cours(etat: &EtatBase, t: i64) -> Option<&SemaineLigue> {
    let s = etat.semaine_ligue.as_ref()?;
    (s.semaine == crate::effort::semaine(t) && Some(s.ligue) == etat.ligue).then_some(s)
}

/// Présente une réponse à l'épreuve de sa ligue : elle doit réussir ; ses étoiles comptent pour sa planète.
pub fn presenter(etat: &mut EtatBase, reponse: &Reponse, t: i64) -> Result<(), Refus> {
    let Some(ligue) = etat.ligue.filter(|_| etat.tutoriel >= TUTO_LIBRE) else {
        return Err(Refus::DemandeInvalide);
    };
    let j = juger(ligue, crate::effort::semaine(t), reponse)?;
    if !j.reussie {
        return Err(Refus::EpreuveManquee);
    }
    noter(etat, reponse.clone(), j.valeurs, t);
    Ok(())
}

/// Garde les meilleures valeurs de la semaine et paie les étoiles nouvelles.
pub(crate) fn noter(etat: &mut EtatBase, reponse: Reponse, valeurs: [f64; 3], t: i64) {
    let Some(ligue) = etat.ligue else {
        return;
    };
    let semaine = crate::effort::semaine(t);
    let e = epreuve(ligue, semaine);
    let avant = etat.semaine_ligue.take().filter(|s| s.semaine == semaine);
    let payees = avant.as_ref().map_or(0, |s| s.payees);
    let valeurs = match avant.filter(|s| s.ligue == ligue) {
        Some(s) => std::array::from_fn(|i| {
            if e.plus_haut[i] {
                valeurs[i].max(s.valeurs[i])
            } else {
                valeurs[i].min(s.valeurs[i])
            }
        }),
        None => valeurs,
    };
    let n = etoiles(&e, &valeurs).iter().filter(|x| **x).count() as u32;
    let nouvelles = n.saturating_sub(payees);
    etat.tx += i64::from(nouvelles) * donnees().epreuves_ligue.etoile_tx;
    etat.etoiles_ligue += nouvelles;
    etat.semaine_ligue = Some(SemaineLigue {
        semaine,
        ligue,
        valeurs,
        etoiles: n,
        payees: payees.max(n),
        reponse,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: i64 = 1_795_392_000 + 9 * 86_400;

    fn colon(ligue: Ligue) -> EtatBase {
        let mut etat = EtatBase::neuve_avec(donnees(), T);
        etat.tutoriel = TUTO_LIBRE;
        etat.ligue = Some(ligue);
        etat
    }

    /// Un an d'épreuves : chaque objectif existe, et l'épreuve n'est ni impossible ni gagnée d'avance.
    #[test]
    fn chaque_semaine_a_une_epreuve_faisable() {
        for semaine in 100..152 {
            for ligue in [
                Ligue::Support,
                Ligue::Trader,
                Ligue::Logistic,
                Ligue::Worker,
            ] {
                let e = epreuve(ligue, semaine);
                assert!(
                    e.cibles.iter().all(|c| c.is_finite()),
                    "{ligue:?} {semaine} {:?}",
                    e.cibles
                );
                match &e.enonce {
                    Enonce::Tournee { gain_min, .. } => {
                        assert!(
                            *gain_min > 0.0 && e.cibles[0] > *gain_min,
                            "{semaine} {:?}",
                            e.cibles
                        );
                    }
                    Enonce::Convoi { .. } => assert!(e.cibles[0] > 0.5 && e.cibles[1] > 0.0),
                    Enonce::Couverture { .. } => assert!((5.0..=10.0).contains(&e.cibles[0])),
                    _ => {}
                }
            }
        }
        for semaine in 100..103 {
            let e = epreuve(Ligue::Raider, semaine);
            assert!(
                e.cibles.iter().all(|c| c.is_finite()),
                "{semaine} {:?}",
                e.cibles
            );
        }
    }

    /// Une réponse vide ou fausse ne passe pas ; une autre ligue non plus.
    #[test]
    fn une_reponse_ne_triche_pas() {
        let semaine = crate::effort::semaine(T);
        let vide = |l| match l {
            Ligue::Raider => Reponse::Assaut {
                flotte: BTreeMap::new(),
            },
            Ligue::Support => Reponse::Couverture { poses: Vec::new() },
            Ligue::Trader => Reponse::Tournee {
                etapes: vec![Etape {
                    lieu: 0,
                    charge: true,
                }],
            },
            _ => Reponse::Convoi { arrets: Vec::new() },
        };
        for l in [
            Ligue::Raider,
            Ligue::Support,
            Ligue::Trader,
            Ligue::Logistic,
        ] {
            assert!(!juger(l, semaine, &vide(l)).unwrap().reussie, "{l:?}");
            assert_eq!(
                presenter(&mut colon(l), &vide(l), T),
                Err(Refus::EpreuveManquee)
            );
            assert!(presenter(&mut colon(Ligue::Worker), &vide(l), T).is_err());
        }
        let trop = Reponse::Assaut {
            flotte: BTreeMap::from([("bombardier".to_string(), 10)]),
        };
        assert_eq!(
            juger(Ligue::Raider, semaine, &trop),
            Err(Refus::DemandeInvalide)
        );
        let deux_fois = Reponse::Convoi {
            arrets: vec![1, 0, 1],
        };
        assert_eq!(
            juger(Ligue::Logistic, semaine, &deux_fois),
            Err(Refus::DemandeInvalide)
        );
        let etapes = vec![
            Etape {
                lieu: 0,
                charge: true,
            },
            Etape {
                lieu: 1,
                charge: true,
            },
            Etape {
                lieu: 1,
                charge: true,
            },
        ];
        assert!(juger(Ligue::Trader, semaine, &Reponse::Tournee { etapes }).is_err());
    }

    /// Les étoiles se paient une fois ; les meilleures valeurs de plusieurs réponses s'ajoutent ; une autre semaine repart de zéro.
    #[test]
    fn les_etoiles_d_une_semaine_se_paient_une_fois() {
        let r = &donnees().epreuves_ligue;
        let mut etat = colon(Ligue::Logistic);
        let semaine = crate::effort::semaine(T);
        // Une gare à la fois : tout est livré, même si c'est long.
        let lent = Reponse::Convoi {
            arrets: vec![1, 0, 2, 0, 3, 0, 4, 0, 5, 0, 6],
        };
        let e = epreuve(Ligue::Logistic, semaine);
        presenter(&mut etat, &lent, T).unwrap();
        let lentes = etat.semaine_ligue.clone().unwrap();
        // Puis le plus rapide des convois, puis le plus sobre.
        let mut suite = Vec::new();
        let mut candidats: Vec<(Vec<usize>, [f64; 3])> = Vec::new();
        parcourir(&mut suite, 7, 6, &mut |s| {
            if s.len() < 6 {
                return;
            }
            for coupe in 1..6 {
                let mut arrets = s.to_vec();
                arrets.insert(coupe, 0);
                if let Some((true, v, _)) = rouler_convoi(&r.convoi, &e.enonce, &arrets, false) {
                    candidats.push((arrets, v));
                }
            }
        });
        for k in 0..3 {
            let (arrets, _) = candidats
                .iter()
                .min_by(|a, b| a.1[k].total_cmp(&b.1[k]))
                .unwrap();
            presenter(
                &mut etat,
                &Reponse::Convoi {
                    arrets: arrets.clone(),
                },
                T,
            )
            .unwrap();
        }
        let s = etat.semaine_ligue.clone().unwrap();
        assert!(
            s.etoiles >= lentes.etoiles && s.etoiles >= 2,
            "{s:?} {:?}",
            e.cibles
        );
        let depart = EtatBase::neuve_avec(donnees(), T).tx;
        assert_eq!(etat.tx, depart + i64::from(s.etoiles) * r.etoile_tx);
        assert_eq!(etat.etoiles_ligue, s.etoiles);
        let tx = etat.tx;
        presenter(&mut etat, &lent, T).unwrap();
        assert_eq!(
            (etat.tx, etat.semaine_ligue.as_ref().unwrap().etoiles),
            (tx, s.etoiles)
        );
        assert!(en_cours(&etat, T).is_some());
        assert!(en_cours(&etat, T + 7 * 86_400).is_none());
    }

    /// Mesure : `cargo test -p moteur --lib -- --ignored --nocapture banc_des_epreuves_de_ligue`.
    #[test]
    #[ignore = "banc de mesure"]
    fn banc_des_epreuves_de_ligue() {
        let d = donnees();
        let r = &d.epreuves_ligue.assaut;
        for semaine in 100..106 {
            let debut = std::time::Instant::now();
            let e = fabriquer(d, Ligue::Raider, semaine);
            let ms = debut.elapsed().as_millis();
            let Enonce::Assaut {
                budget, ennemis, ..
            } = &e.enonce
            else {
                panic!()
            };
            let toutes = flottes(&r.vehicules, *budget, r.vehicules_max);
            let mut passent = 0;
            let mut par_etoiles = [0usize; 4];
            let mut exemples: [Option<BTreeMap<String, u32>>; 3] = Default::default();
            for f in &toutes {
                let (ok, v) =
                    valeurs_assaut(&combattre(d, f, ennemis, semaine), points(&r.vehicules, f));
                if ok {
                    passent += 1;
                    let g = etoiles(&e, &v);
                    par_etoiles[g.iter().filter(|x| **x).count()] += 1;
                    for k in 0..3 {
                        if g[k] && exemples[k].is_none() {
                            exemples[k] = Some(f.clone());
                        }
                    }
                }
            }
            println!("| raider s{semaine} {ms} ms | {ennemis:?} | {} flottes, {passent} passent, étoiles 0-3 {par_etoiles:?} | cibles {:?} | {exemples:?}", toutes.len(), e.cibles);
        }
        for ligue in [Ligue::Support, Ligue::Trader, Ligue::Logistic] {
            for semaine in 100..105 {
                let debut = std::time::Instant::now();
                let e = fabriquer(d, ligue, semaine);
                let seuil = if let Enonce::Tournee {
                    gain_min, risques, ..
                } = &e.enonce
                {
                    format!("min {gain_min} risques {}", risques.len())
                } else {
                    String::new()
                };
                println!(
                    "| {ligue:?} s{semaine} {} ms | cibles {:?} | {seuil}",
                    debut.elapsed().as_millis(),
                    e.cibles
                );
            }
        }
    }
}
