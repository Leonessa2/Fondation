//! D1651 (Preda, 23/12 : « les cases qui restaient à excaver lui sont données en ressource lors de l'accomplissement du
//! chantier » ; « il faut qu'aucune triche soit possible ») : creuser sous la colonie.
//!
//! - Une recherche de profondeur du sous-sol est un chantier sur un étage. Un étage contient un nombre fixe de cubes, le même
//!   pour tout le monde (`donnees/excavation.toml`). Le chantier dure ce que dit la recherche : creuser ne l'écourte pas.
//! - Tant qu'il dure, le joueur peut descendre aux commandes de son mécha et remonter une part de ce contenu plus tôt. À la
//!   fin, tout ce qui reste lui est donné. Le total est le même avec ou sans descente : tricher ne rapporte rien.
//! - Le navigateur joue la descente ; il n'envoie que des numéros de cubes. Le serveur connaît la mine (`donnees/mines.json`),
//!   ne paie chaque cube qu'une fois, et refuse ce que le mécha ne peut ni porter ni arracher en ce temps-là.
//! - Ce qui ne tient pas à l'Entrepôt attend au pied du monte-charge et entre dès qu'il y a de la place : rien ne se perd.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::Donnees;
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::types::IdBatiment;

const MINES: &str = include_str!("../../../donnees/mines.json");
/// Ce que donne un cube sans minerai.
pub const ROCHE: &str = "roche_brute";
/// D1652 : un châssis ou un équipement du mécha, à l'Entrepôt : « mecha_ » et son nom ici.
pub const OBJET: &str = "mecha_";
/// Entre deux remontées, on ne compte pas plus de temps que cela.
const TEMPS_MAX_S: i64 = 3_600;
/// Une remontée n'annonce pas plus de créatures entrées que cela.
const ENTRES_MAX: u32 = 5;

/// `donnees/excavation.toml`.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct CatalogueExcavation {
    /// Le débit de cubes qu'une foreuse de force 1 ne dépasse jamais, et quelques cubes d'avance.
    pub cubes_par_s: f64,
    pub cubes_avance: f64,
    /// Une place de soute tient tant de cubes de roche brute dans la benne.
    pub benne_par_place: u32,
    /// La roche brute n'entre que jusqu'à cette part de l'Entrepôt ; le reste attend au pied du monte-charge.
    pub entrepot_part: f64,
    /// Ce que pèse un cube de chaque minerai, en kg.
    pub kg_minerai: BTreeMap<String, f64>,
    /// Ce que tire une tourelle, et combien par coup.
    pub munition: String,
    pub kg_coup: f64,
    /// Un mécha tout cassé se répare en tant de secondes.
    #[ts(type = "number")]
    pub reparation_s: i64,
    pub niveau_max: u32,
    pub niveau_base_tx: f64,
    pub niveau_croissance: f64,
    #[serde(rename = "etage")]
    pub etages: Vec<FicheEtage>,
    pub chassis: Vec<ChassisMecha>,
    #[serde(rename = "famille")]
    pub familles: Vec<FamilleMecha>,
    #[serde(rename = "equipement")]
    pub equipements: Vec<FicheMecha>,
}

/// Un étage sous la colonie.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheEtage {
    /// Sa profondeur, en mètres.
    pub m: u32,
    /// La recherche qui l'ouvre : son chantier.
    pub recherche: String,
    /// Tout ce qu'il y a à creuser, minerais compris.
    pub cubes: u32,
    pub kg_cube: f64,
    pub minerais: BTreeMap<String, u32>,
    /// Le matériel perdu dans ses cavernes : des équipements du mécha.
    pub caisses: Vec<String>,
    /// Le mécha peut y descendre.
    #[serde(default)]
    pub creuse: bool,
}

/// Un châssis de mécha : comme ceux des véhicules, il décide de ses emplacements libres et de ce qu'il refuse.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ChassisMecha {
    pub id: String,
    pub libres: u32,
    pub vitesse: f64,
    pub forage: f64,
    pub soute: f64,
    pub armure: f64,
    pub refuse: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FamilleMecha {
    pub id: String,
    /// Un emplacement réservé et obligatoire.
    #[serde(default)]
    pub fixe: bool,
    pub par_niveau: f64,
}

/// Un équipement du mécha.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheMecha {
    pub id: String,
    pub famille: String,
    pub generation: u32,
    /// Son effet au niveau 1 (le générateur : les MW qu'il donne).
    pub effet: f64,
    pub mw: f64,
    #[serde(default)]
    pub frein: f64,
    #[serde(default)]
    pub portee: f64,
    #[serde(default)]
    pub cadence: f64,
    #[serde(default)]
    pub vitesse_balle: f64,
    #[serde(default)]
    pub coups: u32,
    #[serde(default)]
    pub laser: bool,
    #[serde(default)]
    pub sonar: bool,
    /// Monté sur le mécha offert.
    #[serde(default)]
    pub depart: bool,
}

/// Ce que la colonie a sous elle.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EtatExcavation {
    /// L'étage en chantier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub etage: Option<EtageEnCours>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub mecha: Option<Mecha>,
    /// Au pied du monte-charge : ce qui attend de la place à l'Entrepôt, en kg.
    #[serde(default)]
    pub attente: BTreeMap<String, f64>,
    /// Le dernier étage fini.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub dernier: Option<BilanEtage>,
}

impl EtatExcavation {
    pub fn vide(&self) -> bool {
        *self == Self::default()
    }
}

/// Un étage en chantier.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EtageEnCours {
    pub m: u32,
    /// D2091 : la ligne de l'Excavation dont on creuse la mine.
    #[serde(default)]
    pub ligne: usize,
    /// Le numéro de sa mine, de 1 à 8.
    pub mine: u32,
    #[ts(type = "number")]
    pub debut: i64,
    /// Les cubes déjà remontés : un bit par cube plein, dans l'ordre de la mine, quatre par lettre.
    pub pris: String,
    pub cubes_pris: u32,
    /// Les caisses déjà remontées.
    #[serde(default)]
    pub caisses: Vec<u32>,
    /// Les cubes que le temps passé en bas permet d'avoir remontés, depuis le début.
    pub permis: f64,
    /// Le mécha est en bas : l'heure de la descente, ou de la dernière remontée.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub descente: Option<i64>,
}

/// Le mécha de la colonie.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Mecha {
    pub chassis: String,
    pub equipements: Vec<EquipementMecha>,
    /// Ses dégâts, de 0 à 100, à l'heure `degats_le` ; ils se réparent avec le temps.
    pub degats: f64,
    #[ts(type = "number")]
    pub degats_le: i64,
    /// Tombé en panne : il ne redescend qu'une fois tout réparé.
    #[serde(default)]
    pub panne: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EquipementMecha {
    pub id: u32,
    pub objet: String,
    pub niveau: u32,
    #[serde(default)]
    pub monte: bool,
}

/// Ce qu'a donné un étage, en kg : par le mécha, puis à la fin du chantier.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BilanEtage {
    pub m: u32,
    #[ts(type = "number")]
    pub fin: i64,
    pub mecha: BTreeMap<String, f64>,
    pub reste: BTreeMap<String, f64>,
}

/// Ce que vaut le mécha tel qu'il est monté.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BilanMecha {
    pub mw: f64,
    pub mw_max: f64,
    pub forage: f64,
    pub soute: u32,
    pub benne: u32,
    pub coups: u32,
    /// Ce que son bras soudeur lui rend, en points par seconde.
    pub soin: f64,
}

#[derive(Deserialize)]
struct MinesEtage {
    m: u32,
    variantes: Vec<String>,
}

/// Une mine : pour chaque case, son minerai (0 : rien, 1 : roche, puis `MINERAIS`).
type Mine = Vec<u8>;
const MINERAIS: [(char, &str); 4] = [
    ('t', "teidite"),
    ('c', "cuprite"),
    ('f', "ferrite"),
    ('i', "titane"),
];

/// « 1288v26r1t… » : des cases en répétitions.
fn deplier(texte: &str) -> Mine {
    let mut cases = Vec::new();
    let mut n = 0_usize;
    for c in texte.chars() {
        if let Some(chiffre) = c.to_digit(10) {
            n = n * 10 + chiffre as usize;
            continue;
        }
        let code = match c {
            'r' => 1,
            _ => MINERAIS
                .iter()
                .position(|(l, _)| *l == c)
                .map_or(0, |k| k as u8 + 2),
        };
        cases.extend(std::iter::repeat_n(code, n));
        n = 0;
    }
    cases
}

fn mines() -> &'static BTreeMap<u32, Vec<Mine>> {
    static LUES: OnceLock<BTreeMap<u32, Vec<Mine>>> = OnceLock::new();
    LUES.get_or_init(|| {
        let etages: Vec<MinesEtage> = serde_json::from_str(MINES).unwrap_or_default();
        etages
            .into_iter()
            .map(|e| (e.m, e.variantes.iter().map(|v| deplier(v)).collect()))
            .collect()
    })
}

/// La mine d'un étage en chantier ; aucune s'il ne se creuse pas.
fn mine(e: &EtageEnCours) -> Option<&'static Mine> {
    mines().get(&e.m)?.get((e.mine as usize).checked_sub(1)?)
}

fn fiche(d: &Donnees, m: u32) -> Option<&FicheEtage> {
    d.excavation.etages.iter().find(|e| e.m == m)
}

/// Les cubes déjà remontés, un par cube plein.
fn lire_pris(pris: &str) -> Vec<bool> {
    pris.chars()
        .filter_map(|c| c.to_digit(16))
        .flat_map(|q| (0..4).map(move |b| q >> b & 1 == 1))
        .collect()
}

fn ecrire_pris(pris: &[bool]) -> String {
    pris.chunks(4)
        .map(|q| {
            let n = q
                .iter()
                .enumerate()
                .map(|(b, p)| u32::from(*p) << b)
                .sum::<u32>();
            char::from_digit(n, 16).unwrap_or('0')
        })
        .collect()
}

/// Ce que donnent tant de cubes de roche et de minerai, en kg.
fn kilos(d: &Donnees, f: &FicheEtage, cubes: &BTreeMap<&str, u32>) -> BTreeMap<String, f64> {
    cubes
        .iter()
        .filter(|(_, n)| **n > 0)
        .map(|(o, n)| {
            let kg = d.excavation.kg_minerai.get(*o).unwrap_or(&f.kg_cube);
            ((*o).to_string(), kg * f64::from(*n))
        })
        .collect()
}

/// Tout ce que contient un étage, en cubes.
fn contenu(f: &FicheEtage) -> BTreeMap<&str, u32> {
    let minerais: u32 = f.minerais.values().sum();
    f.minerais
        .iter()
        .map(|(o, n)| (o.as_str(), *n))
        .chain([(ROCHE, f.cubes.saturating_sub(minerais))])
        .collect()
}

/// Les cubes déjà remontés, par matière.
fn remontes(e: &EtageEnCours) -> BTreeMap<&'static str, u32> {
    let mut total = BTreeMap::new();
    let Some(mine) = mine(e) else { return total };
    let pris = lire_pris(&e.pris);
    for (code, _) in mine
        .iter()
        .filter(|c| **c > 0)
        .zip(pris)
        .filter(|(_, p)| *p)
    {
        *total.entry(matiere(*code)).or_insert(0) += 1;
    }
    total
}

/// Les cubes déjà remontés de l'étage en chantier, par matière : pour la page.
pub fn remonte(etat: &EtatBase) -> BTreeMap<String, u32> {
    let etage = etat.excavation.etage.as_ref();
    etage.map_or_else(BTreeMap::new, |e| {
        remontes(e)
            .into_iter()
            .map(|(o, n)| (o.to_string(), n))
            .collect()
    })
}

/// Les cases des cubes qui restent à prendre dans l'étage en chantier, de haut en bas : pour le simulateur.
pub fn a_prendre(etat: &EtatBase) -> Vec<u32> {
    let Some(e) = etat.excavation.etage.as_ref() else {
        return Vec::new();
    };
    let Some(mine) = mine(e) else {
        return Vec::new();
    };
    (0_u32..)
        .zip(mine)
        .filter(|(_, c)| **c > 0)
        .zip(lire_pris(&e.pris))
        .filter(|(_, pris)| !*pris)
        .map(|((case, _), _)| case)
        .collect()
}

fn matiere(code: u8) -> &'static str {
    match (code as usize).checked_sub(2) {
        Some(k) => MINERAIS[k].1,
        None => ROCHE,
    }
}

// ——— Le mécha ———

fn equipement<'a>(d: &'a Donnees, id: &str) -> Option<&'a FicheMecha> {
    d.excavation.equipements.iter().find(|e| e.id == id)
}

fn famille<'a>(d: &'a Donnees, id: &str) -> Option<&'a FamilleMecha> {
    d.excavation.familles.iter().find(|f| f.id == id)
}

fn chassis<'a>(d: &'a Donnees, mecha: &Mecha) -> Option<&'a ChassisMecha> {
    d.excavation.chassis.iter().find(|c| c.id == mecha.chassis)
}

/// Le mécha offert avec le premier chantier de profondeur : tout en Gen. 1, sans arme.
fn offert(d: &Donnees, instant: i64) -> Mecha {
    Mecha {
        chassis: d
            .excavation
            .chassis
            .first()
            .map(|c| c.id.clone())
            .unwrap_or_default(),
        equipements: d
            .excavation
            .equipements
            .iter()
            .filter(|e| e.depart)
            .zip(1..)
            .map(|(e, id)| EquipementMecha {
                id,
                objet: e.id.clone(),
                niveau: 1,
                monte: true,
            })
            .collect(),
        degats: 0.0,
        degats_le: instant,
        panne: false,
    }
}

impl Mecha {
    /// Ses dégâts à cette heure.
    pub fn degats(&self, d: &Donnees, instant: i64) -> f64 {
        let par_s = 100.0 / d.excavation.reparation_s.max(1) as f64;
        (self.degats - (instant - self.degats_le).max(0) as f64 * par_s).max(0.0)
    }

    /// En panne, il attend d'être tout à fait réparé.
    pub fn en_panne(&self, d: &Donnees, instant: i64) -> bool {
        self.panne && self.degats(d, instant) > 0.0
    }

    pub fn bilan(&self, d: &Donnees) -> BilanMecha {
        let montes: Vec<(&FicheMecha, f64)> = self
            .equipements
            .iter()
            .filter(|e| e.monte)
            .filter_map(|e| {
                let f = equipement(d, &e.objet)?;
                let pas = famille(d, &f.famille)?.par_niveau;
                Some((
                    f,
                    f.effet * (1.0 + pas).powi(e.niveau.saturating_sub(1) as i32),
                ))
            })
            .collect();
        let somme = |id: &str| -> f64 {
            montes
                .iter()
                .filter(|(f, _)| f.famille == id)
                .map(|(_, v)| v)
                .sum()
        };
        let c = chassis(d, self);
        let soute = (c.map_or(0.0, |c| c.soute) + somme("stockage"))
            .round()
            .max(0.0) as u32;
        BilanMecha {
            mw: montes.iter().map(|(f, _)| f.mw).sum(),
            mw_max: somme("generateur"),
            forage: c.map_or(0.0, |c| c.forage) * somme("foreuse"),
            soute,
            benne: soute * d.excavation.benne_par_place,
            coups: montes.iter().map(|(f, _)| f.coups).sum(),
            soin: montes
                .iter()
                .filter(|(f, _)| f.famille == "atelier" && !f.sonar)
                .map(|(_, v)| v)
                .sum(),
        }
    }

    /// En réserve, au niveau 1 ; rend son numéro.
    fn ajouter(&mut self, objet: &str) -> u32 {
        let id = self.equipements.iter().map(|e| e.id).max().unwrap_or(0) + 1;
        self.equipements.push(EquipementMecha {
            id,
            objet: objet.to_string(),
            niveau: 1,
            monte: false,
        });
        id
    }
}

/// Ce que coûte le niveau suivant d'un équipement.
pub fn prix_niveau(d: &Donnees, niveau: u32) -> Option<i64> {
    let r = &d.excavation;
    (niveau < r.niveau_max).then(|| {
        (r.niveau_base_tx * r.niveau_croissance.powi(niveau.saturating_sub(1) as i32)).round()
            as i64
    })
}

/// Monter ou démonter un équipement. `remplace` : celui qui lui laisse sa place, et retourne en réserve.
pub fn monter(
    d: &Donnees,
    etat: &mut EtatBase,
    id: u32,
    oui: bool,
    remplace: Option<u32>,
) -> Result<(), Refus> {
    ranger(etat);
    let mecha = etat.excavation.mecha.as_mut().ok_or(Refus::PasDeMecha)?;
    if let Some(ancien) = remplace {
        placer(d, mecha, ancien, false)?;
    }
    placer(d, mecha, id, oui)
}

/// D1652 : monter un équipement de l'Entrepôt, acheté à la Métropole ou sorti du Constructeur.
pub fn equiper(
    d: &Donnees,
    etat: &mut EtatBase,
    objet: &str,
    remplace: Option<u32>,
) -> Result<(), Refus> {
    let id = objet.strip_prefix(OBJET).ok_or(Refus::DemandeInvalide)?;
    equipement(d, id).ok_or(Refus::DemandeInvalide)?;
    if etat.excavation.mecha.is_none() {
        return Err(Refus::PasDeMecha);
    }
    crate::actions::prendre(etat, objet, 1.0)?;
    let mecha = etat.excavation.mecha.as_mut().ok_or(Refus::PasDeMecha)?;
    let nouveau = mecha.ajouter(id);
    monter(d, etat, nouveau, true, remplace)
}

/// D1652 : passer le mécha sur un autre châssis de l'Entrepôt ; l'ancien y retourne. Ce que le nouveau refuse, ou n'a pas la
/// place de porter, va en réserve.
pub fn changer_chassis(d: &Donnees, etat: &mut EtatBase, objet: &str) -> Result<(), Refus> {
    let id = objet.strip_prefix(OBJET).ok_or(Refus::DemandeInvalide)?;
    let nouveau = d
        .excavation
        .chassis
        .iter()
        .find(|c| c.id == id)
        .ok_or(Refus::DemandeInvalide)?;
    if etat.excavation.mecha.is_none() {
        return Err(Refus::PasDeMecha);
    }
    crate::actions::prendre(etat, objet, 1.0)?;
    ranger(etat);
    let mecha = etat.excavation.mecha.as_mut().ok_or(Refus::PasDeMecha)?;
    let ancien = std::mem::replace(&mut mecha.chassis, id.to_string());
    let mut libres = nouveau.libres;
    for e in mecha.equipements.iter_mut().filter(|e| e.monte) {
        let Some(f) = equipement(d, &e.objet).and_then(|x| famille(d, &x.famille)) else {
            continue;
        };
        if f.fixe {
            continue;
        }
        e.monte = libres > 0 && !nouveau.refuse.contains(&f.id);
        libres -= u32::from(e.monte);
    }
    etat.ajouter(&format!("{OBJET}{ancien}"), 1.0);
    Ok(())
}

/// Une famille obligatoire échange un équipement contre l'autre ; les autres prennent les emplacements libres du châssis.
fn placer(d: &Donnees, mecha: &mut Mecha, id: u32, oui: bool) -> Result<(), Refus> {
    let rang = mecha
        .equipements
        .iter()
        .position(|e| e.id == id)
        .ok_or(Refus::DemandeInvalide)?;
    let f = equipement(d, &mecha.equipements[rang].objet).ok_or(Refus::DemandeInvalide)?;
    let fixe = famille(d, &f.famille).is_some_and(|f| f.fixe);
    let c = chassis(d, mecha).ok_or(Refus::DemandeInvalide)?;
    if mecha.equipements[rang].monte == oui {
        return Ok(());
    }
    if fixe {
        if !oui {
            return Err(Refus::DemandeInvalide);
        }
        for e in &mut mecha.equipements {
            if equipement(d, &e.objet).is_some_and(|x| x.famille == f.famille) {
                e.monte = false;
            }
        }
    } else if oui {
        if c.refuse.contains(&f.famille) {
            return Err(Refus::ChassisIncompatible);
        }
        let libres = mecha.equipements.iter().filter(|e| {
            e.monte
                && equipement(d, &e.objet)
                    .and_then(|x| famille(d, &x.famille))
                    .is_some_and(|x| !x.fixe)
        });
        if libres.count() >= c.libres as usize {
            return Err(Refus::PlusDePlace);
        }
    }
    mecha.equipements[rang].monte = oui;
    let b = mecha.bilan(d);
    if b.mw > b.mw_max + 1e-6 {
        return Err(Refus::MechaSansEnergie);
    }
    Ok(())
}

/// Un niveau de plus à un équipement du mécha.
pub fn ameliorer(d: &Donnees, etat: &mut EtatBase, id: u32) -> Result<(), Refus> {
    ranger(etat);
    let tx = etat.tx;
    let mecha = etat.excavation.mecha.as_mut().ok_or(Refus::PasDeMecha)?;
    let e = mecha
        .equipements
        .iter_mut()
        .find(|e| e.id == id)
        .ok_or(Refus::DemandeInvalide)?;
    let prix = prix_niveau(d, e.niveau).ok_or(Refus::NiveauMax)?;
    if tx < prix {
        return Err(Refus::TxInsuffisants);
    }
    e.niveau += 1;
    etat.tx -= prix;
    Ok(())
}

/// Le mécha remonte vide pour qu'on y travaille : une page fermée en pleine descente ne le laisse pas en bas pour toujours.
fn ranger(etat: &mut EtatBase) {
    if let Some(e) = etat.excavation.etage.as_mut() {
        e.descente = None;
    }
}

// ——— Le chantier ———

/// La recherche en cours ouvre un étage : son contenu est compté, le mécha est offert la première fois. Sans effet si c'est
/// déjà fait ; une recherche lancée avant cette règle y gagne le sien.
pub fn ouvrir_chantier(d: &Donnees, etat: &mut EtatBase, instant: i64) {
    let Some(r) = &etat.recherche else { return };
    let Some(f) = d
        .excavation
        .etages
        .iter()
        .find(|e| e.recherche == crate::recherches::commune(&r.id))
    else {
        return;
    };
    let ligne = crate::recherches::ligne_de(&r.id);
    if etat.tutoriel < TUTO_LIBRE || etat.excavation.etage.is_some() {
        return;
    }
    let variantes = mines().get(&f.m).filter(|_| f.creuse).map_or(1, Vec::len);
    let planete = etat.planete.bytes().map(u64::from).sum::<u64>();
    let rang = (u64::from(etat.emplacement) * 7 + planete + u64::from(f.m / 50) + ligne as u64 * 3)
        as usize;
    etat.excavation.etage = Some(EtageEnCours {
        m: f.m,
        ligne,
        mine: (rang % variantes) as u32 + 1,
        debut: instant,
        pris: if f.creuse {
            ecrire_pris(&vec![false; f.cubes as usize])
        } else {
            String::new()
        },
        cubes_pris: 0,
        caisses: Vec::new(),
        permis: d.excavation.cubes_avance,
        descente: None,
    });
    if f.creuse && etat.excavation.mecha.is_none() {
        etat.excavation.mecha = Some(offert(d, instant));
    }
}

/// La recherche est finie : tout ce que le mécha n'a pas remonté est donné d'un coup.
pub fn solder(d: &Donnees, etat: &mut EtatBase, recherche: &str, instant: i64) {
    let Some(f) = d
        .excavation
        .etages
        .iter()
        .find(|e| e.recherche == crate::recherches::commune(recherche))
    else {
        return;
    };
    let Some(e) = etat.excavation.etage.take_if(|e| e.m == f.m) else {
        return;
    };
    let deja = remontes(&e);
    let mut reste = contenu(f);
    for (o, n) in &deja {
        if let Some(r) = reste.get_mut(o) {
            *r = r.saturating_sub(*n);
        }
    }
    let reste = kilos(d, f, &reste);
    let caisses: Vec<String> = f
        .caisses
        .iter()
        .zip(0_u32..)
        .filter(|(_, k)| !e.caisses.contains(k))
        .map(|(c, _)| c.clone())
        .collect();
    if let Some(mecha) = etat.excavation.mecha.as_mut() {
        for c in &caisses {
            mecha.ajouter(c);
        }
    }
    attendre(etat, &reste);
    etat.excavation.dernier = Some(BilanEtage {
        m: f.m,
        fin: instant,
        mecha: kilos(d, f, &deja),
        reste: reste.clone(),
    });
    crate::journal::noter(
        etat,
        instant,
        crate::journal::Evenement::EtageOuvert { m: f.m, reste },
    );
    verser(d, etat);
}

fn attendre(etat: &mut EtatBase, lot: &BTreeMap<String, f64>) {
    for (o, q) in lot {
        *etat.excavation.attente.entry(o.clone()).or_insert(0.0) += q;
    }
}

/// Ce qui attend au pied du monte-charge entre à l'Entrepôt, dans la place libre ; le minerai d'abord.
pub fn verser(d: &Donnees, etat: &mut EtatBase) {
    if etat.excavation.attente.is_empty() {
        return;
    }
    let mut place = crate::stockage::place_kg(d, etat, IdBatiment::Entrepot);
    let mut attente = std::mem::take(&mut etat.excavation.attente);
    let mut objets: Vec<String> = attente.keys().cloned().collect();
    objets.sort_by_key(|o| o == ROCHE);
    let garde = crate::stockage::capacite_kg(d, etat, IdBatiment::Entrepot)
        * (1.0 - d.excavation.entrepot_part);
    for o in objets {
        let Some(q) = attente.get_mut(&o) else {
            continue;
        };
        if o == ROCHE {
            place = (place - garde).max(0.0);
        }
        let entre = q.min(place / d.poids_kg(&o).max(1e-9));
        if entre <= 0.0 {
            break;
        }
        *q -= entre;
        place -= entre * d.poids_kg(&o);
        etat.ajouter(&o, entre);
        if *q <= 1e-6 {
            attente.remove(&o);
        }
    }
    etat.excavation.attente = attente;
}

/// Prendre les commandes : le mécha descend.
pub fn descendre(d: &Donnees, etat: &mut EtatBase, instant: i64) -> Result<(), Refus> {
    let mecha = etat.excavation.mecha.as_ref().ok_or(Refus::PasDeMecha)?;
    if mecha.en_panne(d, instant) {
        return Err(Refus::MechaEnPanne);
    }
    let e = etat.excavation.etage.as_mut().ok_or(Refus::EtageFini)?;
    if mine(e).is_none() {
        return Err(Refus::EtageFini);
    }
    e.descente = Some(instant);
    Ok(())
}

/// Ce que le mécha rapporte à sa cale.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct Remontee {
    /// Les cases des cubes à bord.
    pub cubes: Vec<u32>,
    /// Les caisses à bord, par leur rang.
    #[serde(default)]
    pub caisses: Vec<u32>,
    /// Les coups tirés depuis la dernière remontée.
    #[serde(default)]
    pub coups: u32,
    /// Les dégâts du mécha, de 0 à 100.
    #[serde(default)]
    pub degats: f64,
    /// Les créatures entrées dans l'étage par le sas : elles abîment la colonie.
    #[serde(default)]
    pub entres: u32,
    /// Il est rangé : le joueur rend la main.
    #[serde(default)]
    pub fini: bool,
}

/// Une remontée. Un cube vide, déjà remonté ou compté deux fois ne donne rien ; plus que la soute, ou plus vite que la
/// foreuse, et tout est refusé. Ce qui n'est pas payé ici reste dû : il sera donné à la fin du chantier.
pub fn remonter(d: &Donnees, etat: &mut EtatBase, r: &Remontee, instant: i64) -> Result<(), Refus> {
    let bilan = etat
        .excavation
        .mecha
        .as_ref()
        .ok_or(Refus::PasDeMecha)?
        .bilan(d);
    let e = etat.excavation.etage.as_mut().ok_or(Refus::EtageFini)?;
    let depuis = e.descente.ok_or(Refus::DemandeInvalide)?;
    let mine = mine(e).ok_or(Refus::EtageFini)?;
    let f = fiche(d, e.m).ok_or(Refus::EtageFini)?;
    if r.cubes.len() > (bilan.soute + bilan.benne) as usize
        || r.caisses.len() > f.caisses.len()
        || !r.degats.is_finite()
    {
        return Err(Refus::DemandeInvalide);
    }
    let secondes = (instant - depuis).clamp(0, TEMPS_MAX_S) as f64;
    e.permis += d.excavation.cubes_par_s * bilan.forage * secondes;

    // Les numéros des cases deviennent des rangs parmi les cubes pleins.
    let mut pris = lire_pris(&e.pris);
    let mut lot: BTreeMap<&str, u32> = BTreeMap::new();
    let mut n = 0;
    if !r.cubes.is_empty() {
        let mut rang = 0;
        let rangs: Vec<Option<usize>> = mine
            .iter()
            .map(|c| {
                (*c > 0).then(|| {
                    rang += 1;
                    rang - 1
                })
            })
            .collect();
        for case in &r.cubes {
            let case = *case as usize;
            let Some(k) = rangs.get(case).copied().flatten() else {
                continue;
            };
            if std::mem::replace(&mut pris[k], true) {
                continue;
            }
            *lot.entry(matiere(mine[case])).or_insert(0) += 1;
            n += 1;
        }
    }
    if f64::from(e.cubes_pris + n) > e.permis {
        return Err(Refus::DemandeInvalide);
    }
    pris.truncate(f.cubes as usize);
    e.pris = ecrire_pris(&pris);
    e.cubes_pris += n;
    e.descente = (!r.fini).then_some(instant);
    let mut trouves = Vec::new();
    for k in &r.caisses {
        if let Some(c) = f.caisses.get(*k as usize) {
            if !e.caisses.contains(k) {
                e.caisses.push(*k);
                trouves.push(c.clone());
            }
        }
    }
    let lot = kilos(d, f, &lot);
    if let Some(mecha) = etat.excavation.mecha.as_mut() {
        for c in &trouves {
            mecha.ajouter(c);
        }
        // Seuls le temps et son bras soudeur le réparent.
        let au_mieux = mecha.degats(d, instant) - bilan.soin * secondes;
        let degats = r.degats.clamp(0.0, 100.0).max(au_mieux);
        mecha.panne = degats >= 100.0 || mecha.en_panne(d, instant);
        mecha.degats = degats;
        mecha.degats_le = instant;
    }
    // Une créature entrée coûte un point de dégâts à la colonie, jamais au-delà de 90 : seule une attaque peut la perdre.
    if r.entres > 0 {
        let apres = etat.degats_pct + f64::from(r.entres.min(ENTRES_MAX));
        etat.degats_pct = apres.min(90.0).max(etat.degats_pct);
    }
    // Les munitions tirées sortent de l'Entrepôt ; le navigateur n'en charge pas plus qu'il n'y en a.
    let tire = f64::from(r.coups) * d.excavation.kg_coup;
    let tire = tire.min(etat.stock(&d.excavation.munition));
    if tire > 0.0 {
        etat.ajouter(&d.excavation.munition.clone(), -tire);
    }
    attendre(etat, &lot);
    verser(d, etat);
    Ok(())
}

/// Pour les essais (panneau d'administration) : le chantier de cet étage commence tout de suite, sans rien payer, comme si les
/// étages d'au-dessus étaient ouverts et celui-ci jamais fait. Les robots d'une recherche interrompue reviennent.
pub fn essayer(d: &Donnees, etat: &mut EtatBase, m: u32, instant: i64) {
    // Un étage fini depuis la dernière sauvegarde donne d'abord son contenu.
    crate::temps::avancer_avec(d, etat, instant);
    let Some(r) =
        fiche(d, m).and_then(|f| d.production.recherche.iter().find(|r| r.id == f.recherche))
    else {
        return;
    };
    if let Some(avant) = etat.recherche.take() {
        for g in avant.robots {
            etat.ajouter(&format!("robx_{g}"), 1.0);
        }
    }
    etat.excavation.etage = None;
    for f in &d.excavation.etages {
        if f.m >= m {
            etat.recherches.remove(&f.recherche);
        } else {
            etat.recherches.insert(f.recherche.clone());
        }
    }
    etat.recherche = Some(crate::recherches::RechercheEnCours {
        id: r.id.clone(),
        fin: instant + crate::recherches::duree(d, etat, r),
        robots: Vec::new(),
    });
    ouvrir_chantier(d, etat, instant);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{jouer_avec, Action};
    use crate::donnees::donnees;

    const T: i64 = 1_797_206_400;
    const HEURE: i64 = 3_600;

    /// Une colonie qui vient de lancer le chantier à −100 m, avec un grand Entrepôt.
    fn colon() -> EtatBase {
        let mut etat = EtatBase::neuve(T);
        etat.tutoriel = TUTO_LIBRE;
        etat.tx = 1_000_000;
        for id in [IdBatiment::Labo, IdBatiment::Chantier, IdBatiment::Entrepot] {
            etat.batiments.get_mut(&id).unwrap().niveau = 60;
        }
        etat.entrepot.clear();
        chercher(&mut etat, 100, T);
        // D2061 : les pièges de départ sont déjà à l'Entrepôt.
        crate::tranchees::chantier::ouvrir(donnees(), &mut etat);
        etat
    }

    fn jouer(etat: &mut EtatBase, action: Action, t: i64) -> Result<(), Refus> {
        jouer_avec(donnees(), etat, &action, t)
    }

    fn chercher(etat: &mut EtatBase, m: u32, t: i64) {
        let recherche = format!("sous_sol_{m}m");
        let f = donnees()
            .production
            .recherche
            .iter()
            .find(|r| r.id == recherche)
            .unwrap();
        for c in &f.materiaux {
            etat.ajouter(&c.objet, c.quantite);
        }
        jouer(
            etat,
            Action::Rechercher {
                recherche,
                acheter: true,
            },
            t,
        )
        .unwrap();
    }

    fn cases(etat: &EtatBase, garde: impl Fn(u8) -> bool) -> Vec<u32> {
        let e = etat.excavation.etage.as_ref().unwrap();
        (0..)
            .zip(mine(e).unwrap())
            .filter(|(_, c)| **c > 0 && garde(**c))
            .map(|(i, _)| i)
            .collect()
    }

    fn rapporter(cubes: &[u32]) -> Remontee {
        Remontee {
            cubes: cubes.to_vec(),
            caisses: Vec::new(),
            coups: 0,
            degats: 0.0,
            entres: 0,
            fini: false,
        }
    }

    fn remonter_a(etat: &mut EtatBase, r: Remontee, t: i64) -> Result<(), Refus> {
        jouer(etat, Action::RemonterMecha { remontee: r }, t)
    }

    /// Ce que l'étage a donné, en tout : à l'Entrepôt ou au pied du monte-charge.
    fn donne(etat: &EtatBase, objet: &str) -> f64 {
        etat.stock(objet) + etat.excavation.attente.get(objet).unwrap_or(&0.0)
    }

    fn fin(etat: &EtatBase) -> i64 {
        etat.recherche.as_ref().unwrap().fin
    }

    /// Le total attendu d'un étage, en kg.
    fn total(m: u32) -> BTreeMap<String, f64> {
        let f = fiche(donnees(), m).unwrap();
        kilos(donnees(), f, &contenu(f))
    }

    #[test]
    fn les_mines_tiennent_ce_que_disent_les_donnees() {
        let d = donnees();
        for f in d.excavation.etages.iter().filter(|f| f.creuse) {
            let variantes = &mines()[&f.m];
            assert_eq!(variantes.len(), 8);
            for v in variantes {
                assert_eq!(v.len(), 46 * 112);
                assert_eq!(v.iter().filter(|c| **c > 0).count(), f.cubes as usize);
                for (o, n) in &f.minerais {
                    let ici = v.iter().filter(|c| **c > 1 && matiere(**c) == o).count();
                    assert_eq!(ici, *n as usize, "{o} à −{} m", f.m);
                }
            }
        }
    }

    #[test]
    fn les_donnees_se_tiennent() {
        let d = donnees();
        let x = &d.excavation;
        for f in &x.etages {
            assert!(d.production.recherche.iter().any(|r| r.id == f.recherche));
            for o in f.minerais.keys() {
                assert!(d.objet(o).is_some() && x.kg_minerai.contains_key(o));
            }
            for c in &f.caisses {
                assert!(equipement(d, c).is_some_and(|e| !e.depart));
            }
        }
        for e in &x.equipements {
            assert!(famille(d, &e.famille).is_some());
        }
        // D1652 : ce qui n'est pas monté sur le mécha offert s'achète à la Métropole et se fabrique au Constructeur ; le
        // châssis offert, une fois changé, reste un objet de l'Entrepôt.
        for o in d.objets.objets.iter().filter(|o| o.categorie == "mecha") {
            let id = o.id.strip_prefix(OBJET).unwrap();
            assert!(equipement(d, id).is_some() || x.chassis.iter().any(|c| c.id == id));
        }
        for c in &x.chassis {
            assert!(d.objet(&format!("{OBJET}{}", c.id)).is_some(), "{}", c.id);
        }
        let en_vente = x.chassis.iter().skip(1).map(|c| &c.id).chain(
            x.equipements
                .iter()
                .filter(|e| e.generation > 1 || !famille(d, &e.famille).unwrap().fixe)
                .map(|e| &e.id),
        );
        for id in en_vente {
            let objet = format!("{OBJET}{id}");
            assert!(d.article(&objet).is_some_and(|a| a.achat.is_some()), "{id}");
            let recettes = &d.production.constructeur.recettes;
            assert!(recettes.iter().any(|r| r.sortie == objet), "{id}");
        }
        assert!(d.objet(&x.munition).is_some());
        let b = offert(d, T).bilan(d);
        assert!(b.mw <= b.mw_max);
        assert_eq!((b.soute, b.benne, b.coups), (15, 240, 0));
        assert!((b.forage - 1.0).abs() < 1e-9);
    }

    #[test]
    fn sans_descendre_tout_est_donne_a_la_fin() {
        let mut etat = colon();
        let f = fin(&etat);
        crate::temps::avancer_avec(donnees(), &mut etat, f - 60);
        assert_eq!(donne(&etat, "teidite"), 0.0);
        crate::temps::avancer_avec(donnees(), &mut etat, f + 60);
        assert!(etat.recherches.contains("sous_sol_100m"));
        assert!(etat.excavation.etage.is_none());
        for (o, q) in total(100) {
            assert_eq!(donne(&etat, &o), q, "{o}");
        }
        // Son matériel perdu est donné aussi, en réserve.
        let mecha = etat.excavation.mecha.as_ref().unwrap();
        assert!(mecha
            .equipements
            .iter()
            .any(|e| e.objet == "tir1" && !e.monte));
        assert_eq!(etat.excavation.dernier.as_ref().unwrap().reste, total(100));
    }

    #[test]
    fn descendre_donne_plus_tot_et_rien_de_plus() {
        let mut etat = colon();
        jouer(&mut etat, Action::DescendreMecha, T + 10).unwrap();
        let tout = cases(&etat, |_| true);
        let mut t = T + 10;
        for lot in tout.chunks(200).take(3) {
            t += 60;
            remonter_a(&mut etat, rapporter(lot), t).unwrap();
        }
        assert_eq!(etat.excavation.etage.as_ref().unwrap().cubes_pris, 600);
        assert!(donne(&etat, ROCHE) > 3_000.0);
        let mut r = rapporter(&[]);
        r.fini = true;
        r.caisses = vec![0];
        remonter_a(&mut etat, r.clone(), t + 5).unwrap();
        // La même caisse, une deuxième fois, ne donne rien.
        jouer(&mut etat, Action::DescendreMecha, t + 6).unwrap();
        remonter_a(&mut etat, r, t + 7).unwrap();
        // Descendre n'a pas écourté le chantier.
        assert!(etat.recherche.is_some());
        let f = fin(&etat);
        crate::temps::avancer_avec(donnees(), &mut etat, f);
        for (o, q) in total(100) {
            assert!((donne(&etat, &o) - q).abs() < 1e-6, "{o}");
        }
        let mecha = etat.excavation.mecha.as_ref().unwrap();
        let tourelles = mecha.equipements.iter().filter(|e| e.objet == "tir1");
        assert_eq!(tourelles.count(), 1);
        // Après la fin, plus rien ne sort de cet étage.
        assert_eq!(
            jouer(&mut etat, Action::DescendreMecha, f + 10),
            Err(Refus::EtageFini)
        );
        assert_eq!(
            remonter_a(&mut etat, rapporter(&tout[..5]), f + 20),
            Err(Refus::EtageFini)
        );
    }

    #[test]
    fn on_ne_triche_pas() {
        let mut etat = colon();
        let tout = cases(&etat, |_| true);
        // Sans être descendu.
        assert_eq!(
            remonter_a(&mut etat, rapporter(&tout[..5]), T + 5),
            Err(Refus::DemandeInvalide)
        );
        jouer(&mut etat, Action::DescendreMecha, T + 10).unwrap();
        // Plus vite que la foreuse, puis plus que la soute.
        assert_eq!(
            remonter_a(&mut etat, rapporter(&tout[..200]), T + 15),
            Err(Refus::DemandeInvalide)
        );
        assert_eq!(
            remonter_a(&mut etat, rapporter(&tout[..256]), T + 3_000),
            Err(Refus::DemandeInvalide)
        );
        assert_eq!(donne(&etat, ROCHE), 0.0);
        // Deux fois le même cube, un cube de vide, un cube hors de la mine : ils ne donnent rien.
        let roche = cases(&etat, |c| c == 1);
        let e = etat.excavation.etage.as_ref().unwrap();
        let vide = mine(e).unwrap().iter().position(|c| *c == 0).unwrap() as u32;
        let faux = [roche[0], roche[0], vide, 99_999, roche[1]];
        remonter_a(&mut etat, rapporter(&faux), T + 60).unwrap();
        assert_eq!(donne(&etat, ROCHE), 12.0);
        remonter_a(&mut etat, rapporter(&faux), T + 90).unwrap();
        assert_eq!(donne(&etat, ROCHE), 12.0);
        // Une caisse qui n'existe pas.
        let mut r = rapporter(&[]);
        r.caisses = vec![7];
        remonter_a(&mut etat, r, T + 100).unwrap();
        let mecha = etat.excavation.mecha.as_ref().unwrap();
        assert!(mecha.equipements.iter().all(|e| e.objet != "tir1"));
        // Se dire réparé ne répare pas.
        let mut r = rapporter(&[]);
        r.degats = 60.0;
        remonter_a(&mut etat, r, T + 110).unwrap();
        remonter_a(&mut etat, rapporter(&[]), T + 120).unwrap();
        let mecha = etat.excavation.mecha.as_ref().unwrap();
        assert!(mecha.degats(donnees(), T + 120) > 59.0);
        // Une créature entrée abîme la colonie, sans jamais la perdre.
        let mut r = rapporter(&[]);
        r.entres = 2;
        remonter_a(&mut etat, r.clone(), T + 130).unwrap();
        assert_eq!(etat.degats_pct, 2.0);
        etat.degats_pct = 95.0;
        remonter_a(&mut etat, r, T + 140).unwrap();
        assert_eq!(etat.degats_pct, 95.0);
    }

    #[test]
    fn en_panne_il_attend_ses_reparations() {
        let mut etat = colon();
        jouer(&mut etat, Action::DescendreMecha, T + 10).unwrap();
        let mut r = rapporter(&[]);
        r.degats = 100.0;
        r.fini = true;
        remonter_a(&mut etat, r, T + 60).unwrap();
        assert_eq!(
            jouer(&mut etat, Action::DescendreMecha, T + 2 * HEURE),
            Err(Refus::MechaEnPanne)
        );
        jouer(&mut etat, Action::DescendreMecha, T + 6 * HEURE).unwrap();
    }

    #[test]
    fn ce_qui_ne_tient_pas_attend_et_entre_ensuite() {
        let mut etat = colon();
        let d = donnees();
        let plein = crate::stockage::place_kg(d, &etat, IdBatiment::Entrepot) - 500.0;
        etat.ajouter("calcaire", plein);
        let f = fin(&etat);
        crate::temps::avancer_avec(d, &mut etat, f);
        let attend: f64 = etat.excavation.attente.values().sum();
        let total: f64 = total(100).values().sum();
        // D2022 : les ROBX achetés pour la recherche rentrent d'abord : ils prennent leur place.
        let robots = crate::recherches::robots_libres(&etat).len() as f64 * d.poids_kg("robx_1");
        assert!((attend - (total - 500.0 + robots)).abs() < 1.0, "{attend}");
        etat.ajouter("calcaire", -plein);
        crate::temps::avancer_avec(d, &mut etat, f + 60);
        assert!(etat.excavation.attente.is_empty());
        assert_eq!(etat.stock("teidite"), 21.0 * 16.0);
    }

    #[test]
    fn la_roche_d_un_etage_ne_remplit_jamais_l_entrepot() {
        let mut etat = colon();
        let d = donnees();
        let capacite = crate::stockage::capacite_kg(d, &etat, IdBatiment::Entrepot);
        let libre = crate::stockage::place_kg(d, &etat, IdBatiment::Entrepot);
        // Deux tonnes avant les 80 % : les minerais entrent, puis la roche s'arrête là.
        etat.ajouter("calcaire", libre - 0.2 * capacite - 2000.0);
        let f = fin(&etat);
        crate::temps::avancer_avec(d, &mut etat, f);
        let place = crate::stockage::place_kg(d, &etat, IdBatiment::Entrepot);
        assert!(
            (place - 0.2 * capacite).abs() < 1.0,
            "{place} sur {capacite}"
        );
        assert_eq!(etat.stock("teidite"), 21.0 * 16.0);
        assert!(etat.excavation.attente[ROCHE] > 0.0);
    }

    #[test]
    fn le_mecha_se_monte_comme_un_vehicule() {
        let mut etat = colon();
        let f = fin(&etat);
        crate::temps::avancer_avec(donnees(), &mut etat, f);
        let mecha = etat.excavation.mecha.as_ref().unwrap();
        let tourelle = mecha
            .equipements
            .iter()
            .find(|e| e.objet == "tir1")
            .unwrap()
            .id;
        let monter = |id, monte| Action::MonterMecha {
            equipement: id,
            monte,
            remplace: None,
        };
        jouer(&mut etat, monter(tourelle, true), f + 1).unwrap();
        let b = etat.excavation.mecha.as_ref().unwrap().bilan(donnees());
        assert_eq!(b.coups, 240);
        assert!(b.mw <= b.mw_max);
        // Le générateur, obligatoire, ne se démonte pas.
        assert_eq!(
            jouer(&mut etat, monter(2, false), f + 2),
            Err(Refus::DemandeInvalide)
        );
        let tx = etat.tx;
        jouer(
            &mut etat,
            Action::AmeliorerMecha {
                equipement: tourelle,
            },
            f + 3,
        )
        .unwrap();
        assert_eq!(etat.tx, tx - 120);
    }

    fn montes(etat: &EtatBase) -> Vec<&str> {
        let mecha = etat.excavation.mecha.as_ref().unwrap();
        mecha
            .equipements
            .iter()
            .filter(|e| e.monte)
            .map(|e| e.objet.as_str())
            .collect()
    }

    /// D1652 : acheté ou fabriqué, un équipement se prend à l'Entrepôt ; celui qu'il remplace va en réserve.
    #[test]
    fn un_equipement_de_l_entrepot_se_monte() {
        let mut etat = colon();
        let equiper = |objet: &str, remplace| Action::EquiperMecha {
            objet: objet.into(),
            remplace,
        };
        assert_eq!(
            jouer(&mut etat, equiper("mecha_gene2", None), T + 1),
            Err(Refus::ObjetAbsent)
        );
        for o in ["mecha_gene2", "mecha_tir2", "mecha_sonar", "mecha_porteur"] {
            etat.ajouter(o, 1.0);
        }
        // Le canon demande plus que la pile à carbure : refusé, il reste à l'Entrepôt.
        assert_eq!(
            jouer(&mut etat, equiper("mecha_tir2", None), T + 2),
            Err(Refus::MechaSansEnergie)
        );
        assert_eq!(etat.stock("mecha_tir2"), 1.0);
        jouer(&mut etat, equiper("mecha_gene2", None), T + 3).unwrap();
        assert!(montes(&etat).contains(&"gene2") && !montes(&etat).contains(&"gene1"));
        assert_eq!(etat.stock("mecha_gene2"), 0.0);
        jouer(&mut etat, equiper("mecha_tir2", None), T + 4).unwrap();
        // Benne, plaques, canon : le Polyvalent est plein, il faut dire ce qui sort.
        assert_eq!(
            jouer(&mut etat, equiper("mecha_sonar", None), T + 5),
            Err(Refus::PlusDePlace)
        );
        let mecha = etat.excavation.mecha.as_ref().unwrap();
        let plaques = mecha.equipements.iter().find(|e| e.objet == "plaque1");
        let plaques = plaques.unwrap().id;
        jouer(&mut etat, equiper("mecha_sonar", Some(plaques)), T + 6).unwrap();
        assert!(montes(&etat).contains(&"sonar") && !montes(&etat).contains(&"plaque1"));
        // Un châssis n'est pas un équipement.
        assert_eq!(
            jouer(&mut etat, equiper("mecha_porteur", None), T + 7),
            Err(Refus::DemandeInvalide)
        );
    }

    /// D1652 : l'ancien châssis retourne à l'Entrepôt, ce que le nouveau refuse va en réserve avec ses niveaux.
    #[test]
    fn le_mecha_change_de_chassis() {
        let mut etat = colon();
        let changer = |objet: &str| Action::ChangerChassis {
            objet: objet.into(),
        };
        assert_eq!(
            jouer(&mut etat, changer("mecha_eclaireur"), T + 1),
            Err(Refus::ObjetAbsent)
        );
        etat.ajouter("mecha_eclaireur", 1.0);
        jouer(&mut etat, Action::AmeliorerMecha { equipement: 6 }, T + 2).unwrap();
        jouer(&mut etat, changer("mecha_eclaireur"), T + 3).unwrap();
        // L'Éclaireur refuse les plaques.
        assert!(!montes(&etat).contains(&"plaque1") && montes(&etat).contains(&"stock1"));
        assert_eq!(etat.stock("mecha_eclaireur"), 0.0);
        assert_eq!(etat.stock("mecha_polyvalent"), 1.0);
        let mecha = etat.excavation.mecha.as_ref().unwrap();
        assert_eq!(mecha.chassis, "eclaireur");
        let plaques = mecha.equipements.iter().find(|e| e.objet == "plaque1");
        assert_eq!(plaques.unwrap().niveau, 2);
        jouer(&mut etat, changer("mecha_polyvalent"), T + 4).unwrap();
        assert_eq!(etat.stock("mecha_eclaireur"), 1.0);
        assert_eq!(
            jouer(&mut etat, changer("mecha_sonar"), T + 5),
            Err(Refus::DemandeInvalide)
        );
    }

    #[test]
    fn le_panneau_d_essai_lance_un_etage() {
        let mut etat = colon();
        essayer(donnees(), &mut etat, 200, T + 60);
        assert!(etat.recherches.contains("sous_sol_100m"));
        assert_eq!(etat.excavation.etage.as_ref().unwrap().m, 200);
        jouer(&mut etat, Action::DescendreMecha, T + 70).unwrap();
        // Le suivant, lancé sans rien faire entre les deux : celui de −200 m a quand même donné son contenu.
        let f = fin(&etat);
        essayer(donnees(), &mut etat, 100, f + 60);
        for (o, q) in total(200) {
            assert_eq!(donne(&etat, &o), q, "{o}");
        }
        assert!(!etat.recherches.contains("sous_sol_200m"));
        assert_eq!(etat.excavation.etage.as_ref().unwrap().m, 100);
    }

    #[test]
    fn une_recherche_d_avant_recoit_son_etage() {
        let mut etat = colon();
        etat.excavation = EtatExcavation::default();
        crate::temps::avancer_avec(donnees(), &mut etat, T + HEURE);
        assert_eq!(etat.excavation.etage.as_ref().unwrap().m, 100);
        assert!(etat.excavation.mecha.is_some());
        // Plus bas que les étages qui se creusent, le chantier donne son contenu sans descente.
        for m in [50, 100, 200] {
            etat.recherches.insert(format!("sous_sol_{m}m"));
        }
        etat.recherche = None;
        etat.excavation.etage = None;
        chercher(&mut etat, 350, T + 2 * HEURE);
        assert_eq!(
            jouer(&mut etat, Action::DescendreMecha, T + 3 * HEURE),
            Err(Refus::EtageFini)
        );
        let f = fin(&etat);
        crate::temps::avancer_avec(donnees(), &mut etat, f);
        for (o, q) in total(350) {
            assert_eq!(donne(&etat, &o), q, "{o}");
        }
    }
}
