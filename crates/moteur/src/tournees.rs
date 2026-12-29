//! D1859 (Preda, 24/12, Q-K361 : « oui » au plan du Logistic, `docs/PLAN-TRADER-LOGISTIC.md` § 4) : les tournées du train.
//!
//! **Le carnet de l'État** : des demandes de fret attendent toujours le Logistic, même seul sur sa planète. Une part vient
//! des vrais besoins de l'État ([`besoins`]) : des plaques pour un Superviseur, une matière qui manque à la Capitale, un
//! exotique dont une Métropole est pleine et une autre vide ; livrées, elles changent ces stocks. Les autres sont les
//! marchandises des Métropoles.
//!
//! **La tournée** : il charge plusieurs demandes à la fois et décide de l'ordre des arrêts. Les wagons se suivent dans l'ordre
//! où il les charge : on décroche la queue du train en un instant, un wagon plus loin demande une manœuvre par wagon à écarter.
//! Chaque demande a son délai, compté depuis le départ : à l'heure, la prime ; en retard, la moitié. Le train suit les gares
//! des Superviseurs ([`crate::lignes::route`]) : une ligne coupée fait un détour, chaque gare a son péage.
//!
//! La voie facile, la **ligne régulière** ([`reguliere`]) : trois demandes l'une après l'autre.
//!
//! Tout se calcule ici, pour l'écran ([`planifier`]) comme pour le serveur ([`partir`]). PROVISOIRE (Q-K363) : les chiffres de
//! `ligues.toml [tournees]`, mesurés avec `simuler --logistic`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::Donnees;
use crate::etat::EtatBase;
use crate::fret::{self, Train};
use crate::lignes;
use crate::registre::{self, Cause, Mouvement, CAPITALE};
use crate::superviseurs::{metropole, rang_vise};
use crate::trains_etat::{Bilan, Inscription, ReseauEtat};
use crate::trajets::distance;
use crate::types::{IdBatiment, Ligue};

const PLAQUE: &str = "plaque";

/// `ligues.toml [tournees]`.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesTournees {
    /// Les demandes que garde le carnet, et une de plus tous ces niveaux de la Gare.
    pub carnet: usize,
    pub carnet_tous_les: u32,
    /// Au plus tant de demandes dans une tournée, et dans une ligne régulière.
    pub demandes_max: usize,
    pub reguliere: usize,
    /// La paie d'une demande : `fixe_tx` + `km_tx` par km (au plus court) et par wagon.
    pub fixe_tx: f64,
    pub km_tx: f64,
    /// En plus à l'heure, en moins en retard (%).
    pub ponctuel_pct: f64,
    pub retard_pct: f64,
    /// Un arrêt en gare, et la manœuvre par wagon à écarter (secondes).
    #[ts(type = "number")]
    pub arret_s: i64,
    #[ts(type = "number")]
    pub manoeuvre_s: i64,
    /// Sans assez de carburant pour le tronçon, il le finit quand même, tant de fois plus lentement.
    pub a_sec_x: f64,
    /// Le délai d'une demande : (`delai_s` + son trajet direct) × un nombre tiré entre ces deux-là.
    #[ts(type = "number")]
    pub delai_s: i64,
    pub delai_min: f64,
    pub delai_max: f64,
    /// La part des demandes tirées des vrais besoins de l'État, quand il en a.
    pub besoin_part: f64,
    /// Un pilleur n'emporte pas plus, en valeur, que cette part de la paie perdue.
    pub pille_part: f64,
    /// Au plus tant de besoins de la même marchandise dans un carnet.
    pub pareilles: usize,
    /// Un Superviseur veut tant de fois sa réserve de plaques.
    pub reserve_x: f64,
    /// La Capitale demande ce qui passe sous ce % de sa réserve.
    pub capitale_pct: f64,
    /// L'écart d'exotique entre deux Métropoles qui vaut un voyage (kg).
    pub exotique_kg: f64,
    #[serde(rename = "palier")]
    pub paliers: Vec<PalierTournees>,
    #[serde(rename = "marchandise")]
    pub marchandises: Vec<MarchandiseFret>,
}

/// Ce que donne le niveau de la Gare : les demandes par jour (entre deux paliers, en proportion) et les wagons de la plus
/// grosse.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct PalierTournees {
    pub niveau: u32,
    pub par_jour: f64,
    pub wagons: u32,
}

/// Une marchandise des Métropoles : ce qu'en porte un wagon (kg), et si un Superviseur en demande.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct MarchandiseFret {
    pub objet: String,
    pub wagon_kg: f64,
    #[serde(default)]
    pub superviseur: bool,
}

/// Pourquoi l'État demande ce transport.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum MotifFret {
    /// Des plaques pour réparer un Superviseur abîmé.
    Reparation,
    /// Des plaques d'avance pour un Superviseur.
    Reserve,
    /// Ce qui manque à la Capitale.
    Capitale,
    /// Un exotique, d'une Métropole pleine vers une vide.
    Exotique,
    /// Les marchandises des Métropoles : la livraison ne change aucun stock de l'État.
    Commerce,
}

impl MotifFret {
    fn plaques(self) -> bool {
        matches!(self, MotifFret::Reparation | MotifFret::Reserve)
    }
}

/// Un vrai besoin de l'État, à cet instant.
#[derive(Debug, Clone, PartialEq)]
pub struct BesoinFret {
    pub motif: MotifFret,
    pub de: String,
    pub vers: String,
    pub objet: String,
    pub quantite: f64,
}

impl BesoinFret {
    /// Cette demande y répond-elle encore ?
    fn vaut_pour(&self, x: &DemandeTournee) -> bool {
        (self.motif == x.motif || self.motif.plaques() && x.motif.plaques())
            && self.vers == x.vers
            && self.objet == x.objet
            && self.quantite >= x.quantite * 0.5
    }
}

/// Une demande du carnet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DemandeTournee {
    pub id: u32,
    pub motif: MotifFret,
    pub de: String,
    pub vers: String,
    pub objet: String,
    pub quantite: f64,
    /// Les wagons entiers qu'elle prend.
    pub wagons: u32,
    /// Son délai, compté depuis le départ du train (secondes).
    #[ts(type = "number")]
    pub delai_s: i64,
    /// Sa paie, sans prime ni retard.
    #[ts(type = "number")]
    pub paie_tx: i64,
}

/// Le carnet d'un Logistic. Le serveur le complète quand il ouvre sa Gare ([`completer`]).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CarnetFret {
    pub demandes: Vec<DemandeTournee>,
    /// Jusqu'où les demandes sont venues ; 0 : jamais ouvert.
    #[ts(type = "number")]
    pub le: i64,
    /// Quand vient la suivante.
    #[serde(default)]
    #[ts(type = "number")]
    pub suivante_le: i64,
    pub prochain: u32,
    pub graine: u32,
    /// Les Superviseurs qui n'ont plus aucune ligne ouverte, par rang, quand le serveur l'a complété.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub coupes: Vec<usize>,
}

/// Un geste de la tournée : charger une demande à sa gare de départ, ou la livrer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GesteTournee {
    pub demande: u32,
    pub livrer: bool,
}

/// Un arrêt du train. Les heures sont comptées depuis le départ (secondes).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EtapeTournee {
    pub gare: String,
    #[ts(type = "number")]
    pub arrivee: i64,
    #[ts(type = "number")]
    pub depart: i64,
    /// À sec en y venant.
    #[serde(default)]
    pub a_sec: bool,
    /// Les Superviseurs passés pour y venir, par rang, le sien compris.
    pub route: Vec<usize>,
    pub livrees: Vec<u32>,
    pub chargees: Vec<u32>,
    /// Les wagons écartés pour livrer.
    pub ecartes: u32,
    /// Le train en repartant : la demande de chaque wagon chargé, de la motrice à la queue.
    pub wagons: Vec<u32>,
}

/// Une livraison prévue : son heure (depuis le départ), et ce qu'elle paie.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LivraisonTournee {
    pub demande: u32,
    #[ts(type = "number")]
    pub le: i64,
    pub a_l_heure: bool,
    #[ts(type = "number")]
    pub paie_tx: i64,
    /// Payée.
    #[serde(default)]
    pub faite: bool,
}

/// Ce que donnerait une tournée.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlanTournee {
    pub etapes: Vec<EtapeTournee>,
    pub livraisons: Vec<LivraisonTournee>,
    #[ts(type = "number")]
    pub duree_s: i64,
    #[ts(type = "number")]
    pub paie_tx: i64,
    #[ts(type = "number")]
    pub peage_tx: i64,
    /// Le carburant acheté en route, et ce qui reste à bord à la fin.
    #[ts(type = "number")]
    pub carburant_tx: i64,
    pub reservoir_kg: f64,
    /// Les Superviseurs dont le péage est dû, par rang, dans l'ordre.
    pub peages: Vec<usize>,
}

impl PlanTournee {
    pub fn net_tx(&self) -> i64 {
        self.paie_tx - self.peage_tx - self.carburant_tx
    }
}

/// La tournée en cours.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Tournee {
    #[ts(type = "number")]
    pub depart: i64,
    #[ts(type = "number")]
    pub fin: i64,
    /// La gare d'où il est parti.
    pub origine: String,
    pub etapes: Vec<EtapeTournee>,
    pub demandes: Vec<DemandeTournee>,
    pub livraisons: Vec<LivraisonTournee>,
    /// Pillé en route à cet instant : ce qui était à bord est perdu.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub pille_le: Option<i64>,
    /// D1862 : la flotte du Support qui l'escorte ; sa part est déjà ôtée de la paie des livraisons.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub escorte: Option<crate::escortes::EscorteTournee>,
}

/// Une marchandise de l'État dans le train d'un colon, tenue par le réseau de la planète jusqu'à son arrivée.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FretColon {
    pub colon: String,
    pub vers: String,
    pub objet: String,
    pub quantite: f64,
    pub arrive_le: i64,
    /// Le train est pillé à cet instant, avant d'arriver.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pille_le: Option<i64>,
}

/// Un nombre de 0 à 1, le même pour la même graine et le même rang.
fn hasard(graine: u32, rang: &mut u32) -> f64 {
    *rang += 1;
    let mut x = (u64::from(graine) << 32) ^ u64::from(*rang).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^= x >> 31;
    (x >> 11) as f64 / (1u64 << 53) as f64
}

fn choix<T>(liste: &[T], x: f64) -> Option<&T> {
    liste.get(((x * liste.len() as f64) as usize).min(liste.len().saturating_sub(1)))
}

/// Une gare, et ce qu'on y fait : les demandes chargées (faux) ou livrées (vrai).
type Arret<'a> = (&'a str, Vec<(&'a DemandeTournee, bool)>);

impl ReglesTournees {
    /// Les demandes qu'apporte une journée, la Gare à ce niveau.
    pub fn par_jour(&self, niveau: u32) -> f64 {
        let mut avant: Option<&PalierTournees> = None;
        for p in &self.paliers {
            if niveau <= p.niveau {
                return avant.map_or(p.par_jour, |a| {
                    let part =
                        f64::from(niveau - a.niveau) / f64::from(p.niveau - a.niveau).max(1.0);
                    a.par_jour + (p.par_jour - a.par_jour) * part
                });
            }
            avant = Some(p);
        }
        avant.map_or(0.0, |p| p.par_jour)
    }

    /// Les wagons de la plus grosse demande.
    pub fn wagons(&self, niveau: u32) -> u32 {
        self.paliers
            .iter()
            .filter(|p| p.niveau <= niveau.max(1))
            .map(|p| p.wagons)
            .max()
            .unwrap_or(1)
    }

    /// Les demandes que garde le carnet.
    pub fn places(&self, niveau: u32) -> usize {
        self.carnet + (niveau / self.carnet_tous_les.max(1)) as usize
    }
}

/// Les vrais besoins de l'État. `etats` : l'état (%) de chaque Superviseur, par rang ; `exotiques` : le stock des Métropoles.
/// Ce qui est déjà en route, dans ses trains ou dans ceux des colons, ne se demande pas deux fois ; la Capitale garde les
/// plaques de ses bastions.
pub fn besoins(
    d: &Donnees,
    res: &ReseauEtat,
    etats: &[f64],
    exotiques: &crate::exotique::Stocks,
    instant: i64,
) -> Vec<BesoinFret> {
    let r = &d.ligues.tournees;
    let capitale = &d.capitale.ateliers_capitale;
    let reserves = &res.production.capitale.besoins;
    let mut liste = Vec::new();
    let en_route = |vers: &str, objet: &str| -> f64 {
        let trains: f64 = res
            .envois
            .iter()
            .filter(|e| e.vers == vers && e.bastion.is_none() && e.ville.is_none())
            .filter_map(|e| e.contenu.get(objet))
            .sum();
        let colons: f64 = res
            .fret
            .iter()
            .filter(|f| f.vers == vers && f.objet == objet && f.pille_le.is_none())
            .map(|f| f.quantite)
            .sum();
        trains + colons
    };
    // Les plaques des Superviseurs, les plus abîmés d'abord.
    let garde = reserves.plaques_bastions_h * capitale.reserve_min_h;
    let mut dispo = (res.stock(CAPITALE, PLAQUE) - garde).max(0.0);
    let regles = &d.flottes.combat.sabotage;
    let mut rangs: Vec<usize> = (0..d.carte.superviseurs.len()).collect();
    let pct = |k: usize| etats.get(k).copied().unwrap_or(100.0);
    rangs.sort_by(|&a, &b| pct(a).total_cmp(&pct(b)));
    for k in rangs {
        let gare = registre::gare(k);
        let manque = (100.0 - pct(k)).max(0.0);
        let voulu = (r.reserve_x * regles.plaques_reserve_pct + manque) * regles.plaques_par_pct
            - res.stock(&gare, PLAQUE)
            - en_route(&gare, PLAQUE);
        let q = voulu.min(dispo).floor();
        if q < 10.0 {
            continue;
        }
        dispo -= q;
        liste.push(BesoinFret {
            motif: if manque >= 1.0 {
                MotifFret::Reparation
            } else {
                MotifFret::Reserve
            },
            de: CAPITALE.to_string(),
            vers: crate::superviseurs::cible(k),
            objet: PLAQUE.to_string(),
            quantite: q,
        });
    }
    // Ce qui manque à la Capitale, acheté par elle aux Métropoles.
    let villes: Vec<String> = d.carte.villes.keys().map(|v| metropole(v)).collect();
    for (i, (objet, voulu)) in crate::capitale_production::reserves(d, reserves, capitale.reserve_h)
        .into_iter()
        .filter(|(o, q)| *q > 0.0 && d.capitale.ateliers_capitale.besoins.prix.contains_key(o))
        .enumerate()
    {
        let seuil = voulu * r.capitale_pct / 100.0;
        let manque = seuil - res.stock(CAPITALE, &objet).max(0.0) - en_route(CAPITALE, &objet);
        let q = manque.floor();
        if q * d.poids_kg(&objet) < 500.0 {
            continue;
        }
        if let Some(de) = villes.get(i % villes.len().max(1)) {
            liste.push(BesoinFret {
                motif: MotifFret::Capitale,
                de: de.clone(),
                vers: CAPITALE.to_string(),
                objet,
                quantite: q,
            });
        }
    }
    // L'exotique d'une Métropole pleine vers une vide.
    for p in &d.metropole.planetes {
        let mut stocks: Vec<(f64, &String)> = d
            .carte
            .villes
            .keys()
            .map(|v| {
                (
                    crate::exotique::stock(d, exotiques, v, &p.exotique, instant),
                    v,
                )
            })
            .collect();
        stocks.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (Some(vide), Some(pleine)) = (stocks.first(), stocks.last()) else {
            continue;
        };
        let ecart = pleine.0 - vide.0;
        if ecart < r.exotique_kg {
            continue;
        }
        liste.push(BesoinFret {
            motif: MotifFret::Exotique,
            de: metropole(pleine.1),
            vers: metropole(vide.1),
            objet: p.exotique.clone(),
            quantite: (ecart / 2.0 / d.poids_kg(&p.exotique).max(1e-9)).floor(),
        });
    }
    liste
}

/// Complète le carnet jusqu'à `instant` : les demandes dont le besoin a disparu s'en vont et sont remplacées ; il en vient de
/// nouvelles, au rythme du niveau de la Gare ; le carnet plein, la plus ancienne laisse sa place. `coupes` : les Superviseurs
/// sans aucune ligne ouverte.
pub fn completer(
    d: &Donnees,
    etat: &mut EtatBase,
    besoins: &[BesoinFret],
    coupes: &[usize],
    instant: i64,
) {
    if etat.ligue != Some(Ligue::Logistic) || !etat.installes.contains(&IdBatiment::Gare) {
        return;
    }
    let r = &d.ligues.tournees;
    let niveau = etat.niveau(IdBatiment::Gare).max(1);
    let places = r.places(niveau);
    let mut c = std::mem::take(&mut etat.carnet_fret);
    c.coupes = coupes.to_vec();
    let avant = c.demandes.len();
    c.demandes
        .retain(|x| x.motif == MotifFret::Commerce || besoins.iter().any(|b| b.vaut_pour(x)));
    let mut neuves = avant - c.demandes.len();
    let pas = (86_400.0 / r.par_jour(niveau).max(0.01)).round().max(1.0) as i64;
    if c.le <= 0 {
        let p = etat.position(d);
        c.graine = (instant as u32) ^ ((p[0] * 10.0) as u32).rotate_left(16) ^ (p[1] * 10.0) as u32;
        c.le = instant;
        neuves = places;
    } else {
        let venues = (instant - c.le).max(0) / pas;
        c.le += venues * pas;
        neuves += (venues as usize).min(places);
    }
    for _ in 0..neuves {
        if let Some(x) = nouvelle(d, &mut c, besoins, r.wagons(niveau)) {
            c.demandes.push(x);
        }
    }
    let trop = c.demandes.len().saturating_sub(places);
    c.demandes.drain(..trop);
    c.suivante_le = c.le + pas;
    etat.carnet_fret = c;
}

fn nouvelle(
    d: &Donnees,
    c: &mut CarnetFret,
    besoins: &[BesoinFret],
    wagons_max: u32,
) -> Option<DemandeTournee> {
    let r = &d.ligues.tournees;
    c.prochain += 1;
    let graine = c.graine ^ c.prochain.wrapping_mul(0x9e37_79b1);
    let mut rang = 0;
    let mut tirer = || hasard(graine, &mut rang);
    let libres: Vec<&BesoinFret> = besoins
        .iter()
        .filter(|b| {
            let memes = c.demandes.iter().filter(|x| x.objet == b.objet);
            memes.clone().count() < r.pareilles && !memes.clone().any(|x| x.vers == b.vers)
        })
        .collect();
    let (motif, de, vers, objet, quantite, wagons) =
        if tirer() < r.besoin_part && !libres.is_empty() {
            // Les plus pressés viennent en tête : on tire plutôt parmi eux.
            let x = tirer();
            let b = choix(&libres, x * x)?;
            let kg = d.poids_kg(&b.objet).max(1e-9);
            let porte = f64::from(wagons_max) * d.ligues.train.wagon_kg;
            let q = b.quantite.min((porte / kg).floor());
            let w = ((q * kg / d.ligues.train.wagon_kg).ceil() as u32).max(1);
            (b.motif, b.de.clone(), b.vers.clone(), b.objet.clone(), q, w)
        } else {
            let villes: Vec<String> = d.carte.villes.keys().map(|v| metropole(v)).collect();
            let de = if tirer() < 0.4 {
                CAPITALE.to_string()
            } else {
                choix(&villes, tirer())?.clone()
            };
            let superviseur = tirer() >= 0.25;
            let vers = if superviseur {
                let n = d.carte.superviseurs.len();
                crate::superviseurs::cible(((tirer() * n as f64) as usize).min(n.checked_sub(1)?))
            } else {
                let autres: Vec<&String> = villes.iter().filter(|v| **v != de).collect();
                (*choix(&autres, tirer())?).clone()
            };
            let possibles: Vec<&MarchandiseFret> = r
                .marchandises
                .iter()
                .filter(|m| m.superviseur || !superviseur)
                .collect();
            let m = choix(&possibles, tirer())?;
            let w = 1 + ((tirer() * f64::from(wagons_max)) as u32).min(wagons_max.max(1) - 1);
            let q = (f64::from(w) * m.wagon_kg / d.poids_kg(&m.objet).max(1e-9)).floor();
            (MotifFret::Commerce, de, vers, m.objet.clone(), q, w)
        };
    let km = fret::km_ligne(d, &de, &vers);
    let direct = fret::duree_s(d, &de, &vers);
    let large = r.delai_min + (r.delai_max - r.delai_min) * tirer();
    Some(DemandeTournee {
        id: c.prochain,
        motif,
        paie_tx: (r.fixe_tx + r.km_tx * km * f64::from(wagons)).round() as i64,
        delai_s: (((r.delai_s + direct) as f64 * large) / 60.0).round() as i64 * 60,
        de,
        vers,
        objet,
        quantite,
        wagons,
    })
}

/// Le chemin d'une gare à l'autre par les Superviseurs ouverts : ceux qu'il passe, celui d'où il part excepté, et ses km. Un
/// Superviseur coupé ne se traverse pas, mais on y livre : c'est même lui qui attend ses plaques.
fn chemin(d: &Donnees, coupes: &[usize], de: &str, vers: &str) -> Option<(Vec<usize>, f64)> {
    let (depart, arrivee) = (rang_vise(de), rang_vise(vers));
    let ouvert = |k: usize| !coupes.contains(&k) || Some(k) == depart || Some(k) == arrivee;
    let route = lignes::route(d, &d.ligues.lignes, de, vers, &ouvert)?;
    let mut ici = fret::point(d, de)?;
    let mut u = 0.0;
    for p in route
        .iter()
        .filter_map(|&k| d.carte.superviseurs.get(k).copied())
        .chain(fret::point(d, vers))
    {
        u += distance(ici, p);
        ici = p;
    }
    let passes = route.into_iter().filter(|k| Some(*k) != depart).collect();
    Some((
        passes,
        u * d.ligues.train.detour * d.flottes.regles.km_par_u,
    ))
}

fn secondes(kmh: f64, km: f64) -> i64 {
    let km_s = kmh * crate::calendrier::JEU_PAR_REEL / 3600.0;
    if km_s <= 0.0 {
        return 0;
    }
    (km / km_s).ceil() as i64
}

/// Les gestes qui se suivent à la même gare font un seul arrêt.
fn arrets<'a>(
    demandes: &'a [DemandeTournee],
    gestes: &[GesteTournee],
) -> Result<Vec<Arret<'a>>, Refus> {
    let mut liste: Vec<(&str, Vec<(&DemandeTournee, bool)>)> = Vec::new();
    for g in gestes {
        let x = demandes
            .iter()
            .find(|x| x.id == g.demande)
            .ok_or(Refus::EnvoiParti)?;
        let gare = if g.livrer { &x.vers } else { &x.de };
        match liste.last_mut() {
            Some((ici, faits)) if ici == gare => faits.push((x, g.livrer)),
            _ => liste.push((gare, vec![(x, g.livrer)])),
        }
    }
    Ok(liste)
}

/// Ce que donnerait cette tournée, le train partant de sa gare. `coupes` : les Superviseurs dont toutes les lignes sont coupées.
/// À chaque arrêt, on livre d'abord, la queue du train en premier ; puis on charge, dans l'ordre des gestes.
pub fn planifier(
    d: &Donnees,
    train: &Train,
    demandes: &[DemandeTournee],
    gestes: &[GesteTournee],
    coupes: &[usize],
    abonne: bool,
) -> Result<PlanTournee, Refus> {
    let r = &d.ligues.tournees;
    let rt = &d.ligues.train;
    let mut plan = PlanTournee::default();
    let mut ici = train.gare.as_str();
    let mut t = 0;
    let mut wagons: Vec<u32> = Vec::new();
    let mut livrees: Vec<u32> = Vec::new();
    let mut poids = 0.0;
    let mut bord = train.carburant(d).min(rt.reservoir_kg);
    let mut achat = 0.0;
    let mut plein = |gare: &str, bord: &mut f64| {
        if fret::est_metropole(gare) {
            achat += (rt.reservoir_kg - *bord).max(0.0);
            *bord = rt.reservoir_kg;
        }
    };
    plein(ici, &mut bord);
    for (gare, faits) in arrets(demandes, gestes)? {
        let mut route = Vec::new();
        let mut a_sec = false;
        if gare != ici {
            let (passes, km) = chemin(d, coupes, ici, gare).ok_or(Refus::LigneCoupee)?;
            let brule = (km * rt.carburant_kg_km).ceil();
            a_sec = bord + 1e-6 < brule;
            let kmh = fret::vitesse_kmh(d, train, poids);
            t += secondes(if a_sec { kmh / r.a_sec_x } else { kmh }, km);
            bord = (bord - brule).max(0.0);
            plein(gare, &mut bord);
            plan.peages.extend(&passes);
            route = passes;
            ici = gare;
        }
        let mut etape = EtapeTournee {
            gare: gare.to_string(),
            arrivee: t,
            depart: t,
            a_sec,
            route,
            livrees: Vec::new(),
            chargees: Vec::new(),
            ecartes: 0,
            wagons: Vec::new(),
        };
        t += r.arret_s;
        // On livre d'abord, le wagon de queue en premier.
        let queue = |x: &DemandeTournee, wagons: &[u32]| wagons.iter().rposition(|w| *w == x.id);
        let mut a_livrer: Vec<&DemandeTournee> =
            faits.iter().filter(|f| f.1).map(|f| f.0).collect();
        a_livrer.sort_by_key(|x| std::cmp::Reverse(queue(x, &wagons)));
        for x in a_livrer {
            let dernier = queue(x, &wagons).ok_or(Refus::DemandeInvalide)?;
            let ecartes = (wagons.len() - 1 - dernier) as u32;
            etape.ecartes += ecartes;
            t += r.manoeuvre_s * i64::from(ecartes);
            wagons.retain(|w| *w != x.id);
            livrees.push(x.id);
            etape.livrees.push(x.id);
            poids -= fret::poids_kg(d, &x.objet, x.quantite);
            let a_l_heure = t <= x.delai_s;
            let pct = if a_l_heure {
                r.ponctuel_pct
            } else {
                -r.retard_pct
            };
            let paie_tx = (x.paie_tx as f64 * (1.0 + pct / 100.0)).round() as i64;
            plan.paie_tx += paie_tx;
            plan.livraisons.push(LivraisonTournee {
                demande: x.id,
                le: t,
                a_l_heure,
                paie_tx,
                faite: false,
            });
        }
        for (x, _) in faits.iter().filter(|f| !f.1) {
            if wagons.contains(&x.id) || livrees.contains(&x.id) {
                return Err(Refus::DemandeInvalide);
            }
            wagons.extend(std::iter::repeat_n(x.id, x.wagons as usize));
            etape.chargees.push(x.id);
            poids += fret::poids_kg(d, &x.objet, x.quantite);
        }
        if wagons.len() > train.wagons as usize {
            return Err(Refus::TropLourd);
        }
        etape.depart = t;
        etape.wagons.clone_from(&wagons);
        plan.etapes.push(etape);
    }
    if !wagons.is_empty() {
        return Err(Refus::DemandeInvalide);
    }
    plan.duree_s = t;
    plan.peage_tx = lignes::peage(&d.ligues.lignes, &plan.peages, abonne, false);
    plan.carburant_tx = (achat * crate::front::prix(d, "carburant")).ceil() as i64;
    plan.reservoir_kg = bord;
    Ok(plan)
}

/// La ligne régulière : les premières demandes du carnet qui tiennent dans le train, l'une après l'autre.
pub fn reguliere(d: &Donnees, train: &Train, demandes: &[DemandeTournee]) -> Vec<GesteTournee> {
    demandes
        .iter()
        .filter(|x| x.wagons <= train.wagons)
        .take(d.ligues.tournees.reguliere)
        .flat_map(|x| {
            [false, true].map(|livrer| GesteTournee {
                demande: x.id,
                livrer,
            })
        })
        .collect()
}

/// Le train part en tournée : péages et carburant payés, les demandes quittent le carnet. Rend le plan ; la tournée est dans
/// `etat.tournee`, et le serveur prend les marchandises de l'État avec [`charger`].
pub fn partir(
    d: &Donnees,
    etat: &mut EtatBase,
    gestes: &[GesteTournee],
    coupes: &[usize],
    instant: i64,
) -> Result<PlanTournee, Refus> {
    fret::logistic(etat)?;
    if gestes.is_empty() {
        return Err(Refus::DemandeInvalide);
    }
    if gestes.len() > 2 * d.ligues.tournees.demandes_max {
        return Err(Refus::QuantiteInvalide);
    }
    let train = etat.train.as_ref().ok_or(Refus::TrainAbsent)?;
    if train.libre_a > instant || etat.tournee.is_some() {
        return Err(Refus::TrainOccupe);
    }
    let abonne = etat.abonnement_lignes > instant;
    let plan = planifier(d, train, &etat.carnet_fret.demandes, gestes, coupes, abonne)?;
    let frais = plan.peage_tx + plan.carburant_tx;
    if etat.tx < frais {
        return Err(Refus::TxInsuffisants);
    }
    etat.tx -= frais;
    let prises: Vec<u32> = plan.livraisons.iter().map(|l| l.demande).collect();
    let (demandes, restent) = std::mem::take(&mut etat.carnet_fret.demandes)
        .into_iter()
        .partition(|x| prises.contains(&x.id));
    etat.carnet_fret.demandes = restent;
    let fin = instant + plan.duree_s;
    if let Some(train) = etat.train.as_mut() {
        etat.tournee = Some(Tournee {
            depart: instant,
            fin,
            origine: train.gare.clone(),
            etapes: plan.etapes.clone(),
            demandes,
            livraisons: plan.livraisons.clone(),
            pille_le: None,
            escorte: None,
        });
        if let Some(e) = plan.etapes.last() {
            train.gare.clone_from(&e.gare);
        }
        train.libre_a = fin;
        train.carburant_kg = Some(plan.reservoir_kg);
    }
    Ok(plan)
}

/// Fait avancer la tournée : chaque livraison paie à son heure ; finie, elle passe au journal.
pub fn avancer(etat: &mut EtatBase, maintenant: i64) {
    let Some(mut t) = etat.tournee.take() else {
        return;
    };
    let d = etat.donnees();
    let perdue = |l: &LivraisonTournee| t.pille_le.is_some_and(|p| t.depart + l.le > p);
    for l in t
        .livraisons
        .iter_mut()
        .filter(|l| !l.faite && t.depart + l.le <= maintenant)
    {
        if t.pille_le.is_some_and(|p| t.depart + l.le > p) {
            continue;
        }
        l.faite = true;
        etat.livraisons_train += 1;
        etat.tx += l.paie_tx;
        crate::transactions::relever(etat, t.depart + l.le, "tournee", None);
        let demande = t.demandes.iter().find(|x| x.id == l.demande);
        if let Some(x) = demande.filter(|x| x.motif == MotifFret::Exotique) {
            // La Métropole vide reçoit son exotique : le serveur l'ajoute à son stock.
            etat.ventes_exotiques.push(crate::exotique::VenteExotique {
                ville: x.vers.trim_start_matches("metropole:").to_string(),
                exotique: x.objet.clone(),
                kg: x.quantite * d.poids_kg(&x.objet),
            });
        }
    }
    if maintenant < t.fin {
        etat.tournee = Some(t);
        return;
    }
    let faites = || t.livraisons.iter().filter(|l| l.faite);
    let note = crate::journal::Evenement::TourneeFinie {
        livrees: faites().count() as u32,
        a_l_heure: faites().filter(|l| l.a_l_heure).count() as u32,
        perdues: t.livraisons.iter().filter(|l| perdue(l)).count() as u32,
        paie_tx: faites().map(|l| l.paie_tx).sum(),
    };
    crate::journal::noter(etat, t.fin, note);
}

/// Un tronçon de la tournée : la gare quittée, la suivante, le départ, l'arrivée, et ce que porte le train.
type Troncon<'a> = (&'a str, &'a str, i64, i64, BTreeMap<String, f64>);

impl Tournee {
    /// Le tronçon que roule le train à l'instant `t` (ou le prochain, s'il est en gare) : de quelle gare, vers laquelle, son
    /// départ, son arrivée, et ce qu'il porte. Aucun s'il est vide, pillé ou arrivé.
    pub fn troncon(&self, t: i64) -> Option<Troncon<'_>> {
        if self.pille_le.is_some() {
            return None;
        }
        let paire = self
            .etapes
            .windows(2)
            .find(|p| self.depart + p[1].arrivee > t)?;
        let mut contenu = BTreeMap::new();
        for x in &self.demandes {
            if paire[0].wagons.contains(&x.id) {
                *contenu.entry(x.objet.clone()).or_insert(0.0) += x.quantite;
            }
        }
        if contenu.is_empty() || self.depart + paire[0].arrivee > t {
            return None;
        }
        Some((
            &paire[0].gare,
            &paire[1].gare,
            self.depart + paire[0].depart,
            self.depart + paire[1].arrivee,
            contenu,
        ))
    }

    /// Les lignes que le train occupe : (Superviseur, début, fin).
    pub fn occupations(&self) -> Vec<(usize, i64, i64)> {
        let mut avant = self.depart;
        let mut liste = Vec::new();
        for e in &self.etapes {
            let fin = self.depart + e.arrivee;
            liste.extend(e.route.iter().map(|&k| (k, avant, fin)));
            avant = self.depart + e.depart;
        }
        liste
    }
}

/// Ce qu'un pilleur peut emporter de ce que porte le train : au plus `pille_part` de la paie que le Logistic y perd, le plus cher
/// d'abord. Les marchandises sont à l'État et valent bien plus que le transport : sans cette borne, un complice d'une autre
/// planète les lui prendrait pour presque rien. Ce qui n'a pas de prix ne se prend pas.
pub fn butin(
    d: &Donnees,
    tournee: &Tournee,
    contenu: &BTreeMap<String, f64>,
) -> BTreeMap<String, f64> {
    let perdue: i64 = tournee
        .livraisons
        .iter()
        .filter(|l| !l.faite)
        .map(|l| l.paie_tx)
        .sum();
    let mut reste = perdue as f64 * d.ligues.tournees.pille_part;
    let prix = |objet: &str| {
        d.metropole
            .articles
            .iter()
            .filter(|a| a.objet == objet)
            .flat_map(|a| [a.achat, a.vente, a.valeur])
            .flatten()
            .fold(0.0, f64::max)
    };
    let mut par_prix: Vec<(f64, &String, f64)> = contenu
        .iter()
        .map(|(o, q)| (prix(o), o, *q))
        .filter(|x| x.0 > 0.0)
        .collect();
    par_prix.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut pris = BTreeMap::new();
    for (prix, objet, quantite) in par_prix {
        let n = quantite.min((reste / prix).floor());
        if n >= 1.0 {
            reste -= n * prix;
            pris.insert(objet.clone(), n);
        }
    }
    pris
}

/// Le lieu du registre d'un train de colon : ni source ni stock tenu.
fn lieu(colon: &str) -> String {
    format!("tournee:{colon}")
}

/// Le lieu de l'État d'une gare : celui de son stock.
fn stock_de(gare: &str) -> String {
    rang_vise(gare).map_or_else(|| gare.to_string(), registre::gare)
}

/// Prend à l'État les marchandises de la tournée qui commence : les plaques quittent le stock de la Capitale au départ, et le
/// réseau tient chaque livraison jusqu'à son heure.
pub fn charger(res: &mut ReseauEtat, colon: &str, tournee: &Tournee) -> Vec<Inscription> {
    let mut lignes = Vec::new();
    for x in &tournee.demandes {
        let Some(l) = tournee.livraisons.iter().find(|l| l.demande == x.id) else {
            continue;
        };
        let mut quantite = x.quantite;
        if x.motif.plaques() {
            quantite = quantite.min(res.stock(CAPITALE, &x.objet).max(0.0));
            res.ajouter(CAPITALE, &x.objet, -quantite);
            lignes.push(Inscription {
                instant: tournee.depart,
                mouvement: Mouvement::new(
                    &x.objet,
                    quantite,
                    CAPITALE.to_string(),
                    lieu(colon),
                    Cause::Chargement,
                ),
            });
        } else if x.motif != MotifFret::Capitale {
            continue;
        }
        res.fret.push(FretColon {
            colon: colon.to_string(),
            vers: stock_de(&x.vers),
            objet: x.objet.clone(),
            quantite,
            arrive_le: tournee.depart + l.le,
            pille_le: None,
        });
    }
    lignes
}

/// L'exotique que cette tournée emporte : la Métropole pleine en a d'autant moins.
pub fn exotiques(d: &Donnees, tournee: &Tournee) -> Vec<crate::exotique::VenteExotique> {
    tournee
        .demandes
        .iter()
        .filter(|x| x.motif == MotifFret::Exotique)
        .map(|x| crate::exotique::VenteExotique {
            ville: x.de.trim_start_matches("metropole:").to_string(),
            exotique: x.objet.clone(),
            kg: -x.quantite * d.poids_kg(&x.objet),
        })
        .collect()
}

/// Les marchandises arrivées à l'instant `t` entrent dans leur stock ; celles d'un train pillé en sortent.
pub(crate) fn decharger(res: &mut ReseauEtat, t: i64, bilan: &mut Bilan) {
    let (arrivees, restent) = std::mem::take(&mut res.fret)
        .into_iter()
        .partition(|f| f.arrive_le <= t);
    res.fret = restent;
    let arrivees: Vec<FretColon> = arrivees;
    for f in arrivees {
        let (le, vers, cause) = match f.pille_le {
            Some(le) => (le, registre::PILLAGE.to_string(), Cause::Pillage),
            None => {
                res.ajouter(&f.vers, &f.objet, f.quantite);
                (f.arrive_le, f.vers.clone(), Cause::Dechargement)
            }
        };
        bilan.inscrire(
            le,
            Mouvement::new(&f.objet, f.quantite, lieu(&f.colon), vers, cause),
        );
    }
}

/// Le train de ce colon tombera à l'instant `le` : ce qu'il devait livrer ensuite est perdu pour l'État. `None` : son pilleur
/// n'y arrivera pas (D957).
pub fn perdre(res: &mut ReseauEtat, colon: &str, le: Option<i64>) {
    for f in res.fret.iter_mut().filter(|f| f.colon == colon) {
        f.pille_le = le.filter(|le| f.arrive_le > *le);
    }
}

/// Ce que l'écran montre d'une tournée qu'il compose : ce qu'elle donnerait, ou pourquoi elle ne part pas.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EssaiTournee {
    #[ts(optional)]
    pub plan: Option<PlanTournee>,
    #[ts(optional)]
    pub refus: Option<String>,
}

/// Essaie cette tournée avec le carnet et le train de ce colon ; ne change rien.
pub fn essayer(etat: &EtatBase, gestes: &[GesteTournee], instant: i64) -> EssaiTournee {
    let c = &etat.carnet_fret;
    let essai = etat.train.as_ref().ok_or(Refus::TrainAbsent).and_then(|t| {
        let abonne = etat.abonnement_lignes > instant;
        planifier(etat.donnees(), t, &c.demandes, gestes, &c.coupes, abonne)
    });
    match essai {
        Ok(plan) => EssaiTournee {
            plan: Some(plan),
            refus: None,
        },
        Err(r) => EssaiTournee {
            plan: None,
            refus: Some(r.code()),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::{donnees, donnees_de, PLANETES_OUVERTES};
    use crate::etat::TUTO_LIBRE;

    const T0: i64 = 1_800_000_000;

    fn logisticien(d: &Donnees, wagons: u32) -> EtatBase {
        let mut etat = EtatBase::neuve(T0);
        etat.tutoriel = TUTO_LIBRE;
        etat.ligue = Some(Ligue::Logistic);
        etat.tx = 5_000;
        etat.ajouter("locomotive", 1.0);
        etat.ajouter("wagon", f64::from(wagons));
        fret::mettre_en_service(d, &mut etat, wagons, T0).unwrap();
        etat
    }

    fn demande(id: u32, de: &str, vers: &str, wagons: u32) -> DemandeTournee {
        DemandeTournee {
            id,
            motif: MotifFret::Commerce,
            de: de.into(),
            vers: vers.into(),
            objet: "vis".into(),
            quantite: 100.0,
            wagons,
            delai_s: 36_000,
            paie_tx: 200,
        }
    }

    fn g(demande: u32, livrer: bool) -> GesteTournee {
        GesteTournee { demande, livrer }
    }

    #[test]
    fn toutes_les_gares_se_rejoignent() {
        for p in PLANETES_OUVERTES {
            let d = donnees_de(p);
            let gares = fret::gares(d);
            for (a, _) in &gares {
                for (b, _) in &gares {
                    assert!(chemin(d, &[], a, b).is_some(), "{p} {a} {b}");
                }
            }
        }
    }

    #[test]
    fn le_carnet_est_toujours_plein() {
        let d = donnees();
        let r = &d.ligues.tournees;
        let mut etat = logisticien(d, 3);
        completer(d, &mut etat, &[], &[], T0);
        assert_eq!(etat.carnet_fret.demandes.len(), r.places(1));
        for x in &etat.carnet_fret.demandes {
            assert!(x.wagons <= r.wagons(1) && x.quantite >= 1.0 && x.de != x.vers);
            let kg = x.quantite * d.poids_kg(&x.objet);
            assert!(kg <= f64::from(x.wagons) * d.ligues.train.wagon_kg + 1e-6);
            assert!(x.paie_tx > 0 && x.delai_s > fret::duree_s(d, &x.de, &x.vers));
        }
        // Une journée plus tard, les anciennes ont laissé leur place, pas plus vite que le rythme du niveau.
        let avant = etat.carnet_fret.clone();
        completer(d, &mut etat, &[], &[], T0 + 86_400);
        let neuves = etat.carnet_fret.prochain - avant.prochain;
        assert_eq!(f64::from(neuves), r.par_jour(1));
        assert_eq!(etat.carnet_fret.demandes.len(), r.places(1));
        // Le même instant, deux fois : rien ne change.
        let c = etat.carnet_fret.clone();
        completer(d, &mut etat, &[], &[], T0 + 86_400);
        assert_eq!(etat.carnet_fret, c);
    }

    #[test]
    fn un_besoin_disparu_quitte_le_carnet() {
        let d = donnees();
        let mut etat = logisticien(d, 3);
        let b: Vec<BesoinFret> = (0..6)
            .map(|k| BesoinFret {
                motif: MotifFret::Reparation,
                de: CAPITALE.into(),
                vers: crate::superviseurs::cible(k),
                objet: PLAQUE.into(),
                quantite: 120.0,
            })
            .collect();
        completer(d, &mut etat, &b, &[], T0);
        let reels = |e: &EtatBase| {
            e.carnet_fret
                .demandes
                .iter()
                .filter(|x| x.motif == MotifFret::Reparation)
                .count()
        };
        // Au plus trois fois la même marchandise : le carnet reste varié.
        assert!((1..=d.ligues.tournees.pareilles).contains(&reels(&etat)));
        assert!(etat
            .carnet_fret
            .demandes
            .iter()
            .filter(|x| x.motif == MotifFret::Reparation)
            .all(|x| x.wagons == 1 && x.quantite == 120.0));
        completer(d, &mut etat, &[], &[], T0 + 1);
        assert_eq!(reels(&etat), 0);
        assert_eq!(etat.carnet_fret.demandes.len(), d.ligues.tournees.places(1));
    }

    #[test]
    fn l_ordre_des_wagons_compte() {
        let d = donnees();
        let r = &d.ligues.tournees;
        let etat = logisticien(d, 3);
        let mut train = etat.train.clone().unwrap();
        train.gare = CAPITALE.into();
        let x = [
            demande(1, CAPITALE, "superviseur:0", 2),
            demande(2, CAPITALE, "superviseur:0", 1),
            demande(3, CAPITALE, "superviseur:1", 1),
        ];
        // Le premier chargé est contre la motrice : le livrer d'abord écarte celui qui le suit.
        let mal = [g(1, false), g(3, false), g(1, true), g(3, true)];
        let bien = [g(3, false), g(1, false), g(1, true), g(3, true)];
        let plan = |gestes: &[GesteTournee]| planifier(d, &train, &x, gestes, &[], false);
        let (a, b) = (plan(&mal).unwrap(), plan(&bien).unwrap());
        assert_eq!((a.etapes[1].ecartes, b.etapes[1].ecartes), (1, 0));
        assert_eq!(a.duree_s - b.duree_s, r.manoeuvre_s);
        assert_eq!(a.etapes[1].wagons, vec![3]);
        assert_eq!(a.paie_tx, b.paie_tx);
        // Deux livraisons à la même gare : la queue d'abord, sans manœuvre.
        let deux = plan(&[g(1, false), g(2, false), g(1, true), g(2, true)]).unwrap();
        assert_eq!(deux.etapes.len(), 2);
        assert_eq!(deux.etapes[1].ecartes, 0);
        // Quatre wagons dans un train de trois.
        assert_eq!(
            plan(&[
                g(1, false),
                g(2, false),
                g(3, false),
                g(1, true),
                g(2, true),
                g(3, true)
            ]),
            Err(Refus::TropLourd)
        );
        // Livrer avant de charger, charger deux fois, oublier de livrer.
        for faux in [
            vec![g(1, true), g(1, false)],
            vec![g(1, false), g(1, false), g(1, true)],
            vec![g(1, false)],
        ] {
            assert_eq!(plan(&faux), Err(Refus::DemandeInvalide));
        }
    }

    #[test]
    fn a_l_heure_la_prime_en_retard_la_moitie() {
        let d = donnees();
        let r = &d.ligues.tournees;
        let train = logisticien(d, 3).train.unwrap();
        let mut x = demande(1, CAPITALE, "superviseur:0", 1);
        let gestes = [g(1, false), g(1, true)];
        let a = planifier(d, &train, &[x.clone()], &gestes, &[], false).unwrap();
        assert!(a.livraisons[0].a_l_heure);
        assert_eq!(
            a.paie_tx,
            (200.0 * (1.0 + r.ponctuel_pct / 100.0)).round() as i64
        );
        x.delai_s = a.livraisons[0].le - 1;
        let b = planifier(d, &train, &[x], &gestes, &[], false).unwrap();
        assert!(!b.livraisons[0].a_l_heure);
        assert_eq!(
            b.paie_tx,
            (200.0 * (1.0 - r.retard_pct / 100.0)).round() as i64
        );
        // Un abonné ne paie pas de péage.
        assert_eq!(a.peage_tx, a.peages.len() as i64 * d.ligues.lignes.peage_tx);
    }

    /// Loin d'une Métropole et le réservoir vide, il n'est jamais bloqué : il roule plus lentement, jusqu'au prochain plein.
    #[test]
    fn a_sec_il_roule_au_ralenti() {
        let d = donnees();
        let mut train = logisticien(d, 3).train.unwrap();
        train.gare = "superviseur:0".into();
        let x = [demande(1, "superviseur:0", "superviseur:1", 1)];
        let gestes = [g(1, false), g(1, true)];
        let a = planifier(d, &train, &x, &gestes, &[], false).unwrap();
        train.carburant_kg = Some(0.0);
        let b = planifier(d, &train, &x, &gestes, &[], false).unwrap();
        assert!(!a.etapes[1].a_sec && b.etapes[1].a_sec);
        let route = a.etapes[1].arrivee - a.etapes[0].depart;
        let lente = b.etapes[1].arrivee - b.etapes[0].depart;
        assert!((lente as f64 / route as f64 - d.ligues.tournees.a_sec_x).abs() < 0.05);
        assert_eq!((b.reservoir_kg, b.carburant_tx), (0.0, 0));
    }

    #[test]
    fn une_ligne_coupee_fait_un_detour_mais_se_livre() {
        let d = donnees();
        let gares = fret::gares(d);
        let mut vu = false;
        for (a, _) in &gares {
            for (b, _) in &gares {
                let (route, km) = chemin(d, &[], a, b).unwrap();
                let Some(&k) = route.first().filter(|_| route.len() > 1) else {
                    continue;
                };
                if let Some((autre, plus)) = chemin(d, &[k], a, b) {
                    assert!(!autre.contains(&k) && plus >= km - 1e-6);
                    vu = true;
                }
                // Le Superviseur coupé se livre quand même.
                assert!(chemin(d, &[k], a, &crate::superviseurs::cible(k)).is_some());
            }
        }
        assert!(vu);
    }

    #[test]
    fn la_tournee_paie_a_chaque_livraison() {
        let d = donnees();
        let mut etat = logisticien(d, 3);
        etat.carnet_fret.demandes = vec![
            demande(1, CAPITALE, "superviseur:0", 1),
            demande(2, CAPITALE, "superviseur:1", 1),
            demande(3, CAPITALE, "superviseur:2", 1),
        ];
        etat.carnet_fret.le = T0;
        let gestes = [g(2, false), g(1, false), g(1, true), g(2, true)];
        assert_eq!(
            partir(d, &mut etat, &[g(9, false)], &[], T0),
            Err(Refus::EnvoiParti)
        );
        let plan = partir(d, &mut etat, &gestes, &[], T0).unwrap();
        assert_eq!(etat.tx, 5_000 - plan.peage_tx - plan.carburant_tx);
        assert_eq!(etat.carnet_fret.demandes.len(), 1);
        assert_eq!(
            partir(d, &mut etat, &gestes, &[], T0),
            Err(Refus::TrainOccupe)
        );
        let apres = etat.tx;
        // En route, chargé : il est visible, avec ce qu'il porte.
        let t = etat.tournee.clone().unwrap();
        let e = &t.etapes;
        let milieu = T0 + (e[0].depart + e[1].arrivee) / 2;
        let (de, vers, _, _, contenu) = t.troncon(milieu).unwrap();
        assert_eq!((de, vers), (CAPITALE, "superviseur:0"));
        assert_eq!(contenu["vis"], 200.0);
        assert!(t.occupations().iter().all(|&(_, a, b)| a < b));
        avancer(&mut etat, T0 + plan.livraisons[0].le);
        assert_eq!(etat.tx, apres + plan.livraisons[0].paie_tx);
        avancer(&mut etat, T0 + plan.livraisons[0].le);
        assert_eq!(etat.tx, apres + plan.livraisons[0].paie_tx);
        avancer(&mut etat, T0 + plan.duree_s);
        assert_eq!(etat.tx, apres + plan.paie_tx);
        assert!(etat.tournee.is_none());
        assert_eq!(etat.train.as_ref().unwrap().gare, "superviseur:1");
    }

    /// Un complice d'une autre planète ne tire jamais du train autant que le Logistic y perd.
    #[test]
    fn un_complice_perd_toujours() {
        let d = donnees();
        let livraison = |demande, paie_tx, faite| LivraisonTournee {
            demande,
            le: T0 + 100,
            a_l_heure: true,
            paie_tx,
            faite,
        };
        let t = Tournee {
            livraisons: vec![
                livraison(1, 200, true),
                livraison(2, 300, false),
                livraison(3, 500, false),
            ],
            ..Tournee::default()
        };
        let contenu: BTreeMap<String, f64> = [
            ("plaque".to_string(), 40.0),
            ("eau".to_string(), 18_000.0),
            ("robot_ouvrier".to_string(), 90.0),
        ]
        .into();
        let pris = butin(d, &t, &contenu);
        let valeur: f64 = pris.iter().map(|(o, q)| q * crate::front::prix(d, o)).sum();
        let borne = 800.0 * d.ligues.tournees.pille_part;
        assert!(!pris.is_empty() && valeur <= borne, "{pris:?} {valeur}");
        assert!(valeur > borne * 0.9, "{pris:?} {valeur}");
    }

    #[test]
    fn pille_il_perd_ce_qui_reste_a_bord() {
        let d = donnees();
        let mut etat = logisticien(d, 3);
        etat.carnet_fret.demandes = vec![
            demande(1, CAPITALE, "superviseur:0", 1),
            demande(2, CAPITALE, "superviseur:1", 1),
        ];
        let gestes = [g(2, false), g(1, false), g(1, true), g(2, true)];
        let plan = partir(d, &mut etat, &gestes, &[], T0).unwrap();
        let apres = etat.tx;
        etat.tournee.as_mut().unwrap().pille_le = Some(T0 + plan.livraisons[0].le + 5);
        assert!(etat.tournee.as_ref().unwrap().troncon(T0 + 1).is_none());
        avancer(&mut etat, T0 + 100_000);
        assert_eq!(etat.tx, apres + plan.livraisons[0].paie_tx);
        assert!(etat.tournee.is_none());
    }

    #[test]
    fn la_ligne_reguliere_enchaine_trois_demandes() {
        let d = donnees();
        let train = logisticien(d, 2).train.unwrap();
        let x: Vec<DemandeTournee> = (1..=5)
            .map(|i| demande(i, CAPITALE, "superviseur:0", if i == 1 { 3 } else { 1 }))
            .collect();
        let gestes = reguliere(d, &train, &x);
        let ids: Vec<u32> = gestes.iter().map(|g| g.demande).collect();
        // La première ne tient pas dans deux wagons.
        assert_eq!(ids, vec![2, 2, 3, 3, 4, 4]);
        assert!(planifier(d, &train, &x, &gestes, &[], false).is_ok());
    }

    /// Les plaques quittent la Capitale au départ, entrent à la gare à l'heure de la livraison ; le registre le dit.
    #[test]
    fn les_plaques_de_l_etat_changent_de_stock() {
        let d = donnees();
        let mut res = ReseauEtat::neuf(&d.front.logistique, T0);
        res.ajouter(CAPITALE, PLAQUE, 1_000.0);
        let mut etats = vec![100.0; d.carte.superviseurs.len()];
        etats[4] = 30.0;
        let b = besoins(d, &res, &etats, &BTreeMap::new(), T0);
        // Le plus abîmé d'abord ; la Capitale n'en promet pas plus qu'elle n'en a.
        assert_eq!(b[0].vers, "superviseur:4");
        assert_eq!(b[0].motif, MotifFret::Reparation);
        let promis: f64 = b
            .iter()
            .filter(|x| x.objet == PLAQUE)
            .map(|x| x.quantite)
            .sum();
        assert!(promis <= 1_000.0 + 1e-6);
        let mut etat = logisticien(d, 3);
        etat.carnet_fret.demandes = vec![DemandeTournee {
            motif: MotifFret::Reparation,
            objet: PLAQUE.into(),
            quantite: b[0].quantite,
            ..demande(1, CAPITALE, "superviseur:4", 1)
        }];
        // Coupé, il se livre quand même.
        let plan = partir(d, &mut etat, &[g(1, false), g(1, true)], &[4], T0).unwrap();
        let tournee = etat.tournee.clone().unwrap();
        let mut lignes = charger(&mut res, "x", &tournee);
        assert_eq!(res.stock(CAPITALE, PLAQUE), 1_000.0 - b[0].quantite);
        // En route, on ne le redemande pas.
        let encore = besoins(d, &res, &etats, &BTreeMap::new(), T0);
        assert!(encore.iter().all(|x| x.vers != "superviseur:4"));
        let mut bilan = Bilan::default();
        decharger(&mut res, T0 + plan.livraisons[0].le - 1, &mut bilan);
        assert_eq!(res.stock("gare:4", PLAQUE), 0.0);
        decharger(&mut res, T0 + plan.livraisons[0].le, &mut bilan);
        assert_eq!(res.stock("gare:4", PLAQUE), b[0].quantite);
        lignes.extend(bilan.registre);
        let tenus = registre::bilan(lignes.iter().map(|l| &l.mouvement));
        assert_eq!(tenus[&("gare:4".into(), PLAQUE.into())], b[0].quantite);
        // Pillé, rien n'arrive.
        let mut autre = ReseauEtat::neuf(&d.front.logistique, T0);
        autre.ajouter(CAPITALE, PLAQUE, 1_000.0);
        charger(&mut autre, "x", &tournee);
        let sauve = {
            let mut res = autre.clone();
            perdre(&mut res, "x", Some(T0 + 1));
            perdre(&mut res, "x", None);
            res
        };
        assert_eq!(sauve.fret, autre.fret);
        perdre(&mut autre, "x", Some(T0 + 1));
        let mut bilan = Bilan::default();
        decharger(&mut autre, T0 + 100_000, &mut bilan);
        assert_eq!(autre.stock("gare:4", PLAQUE), 0.0);
        assert_eq!(bilan.registre[0].mouvement.cause, Cause::Pillage);
    }

    #[test]
    fn le_niveau_apporte_plus_de_demandes() {
        let r = &donnees().ligues.tournees;
        let mut avant = 0.0;
        for n in 1..=100 {
            assert!(r.par_jour(n) >= avant);
            avant = r.par_jour(n);
        }
        // Pleins jusqu'au niveau 10, puis moins vite.
        assert!(r.par_jour(10) - r.par_jour(1) > 2.0 * (r.par_jour(20) - r.par_jour(10)));
        assert!(r.wagons(1) < r.wagons(100));
    }
}
