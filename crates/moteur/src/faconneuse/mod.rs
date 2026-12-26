//! D1124 (lot 20 ; Preda, 16/12 : la Façonneuse passe au jeu) : les lignes programmables de la Façonneuse, portées de
//! la maquette v27 de l'Atelier d'idées (`maquettes/atelier-idees/ingenierie/moteur.js`, D335 à D398).
//!
//! Le joueur pose des machines sur un plateau ; une coulée de 16 cubes monte par l'entrée à chaque cadence, les machines
//! la coupent, la tournent, l'empilent, la pressent, la mettent en forme ou la peignent, et la sortie ne prend que la
//! pièce voulue. Le test passe 12 coulées ; la ligne sauvegardée fixe ce que la production rend, perd et coûte.
//! Ce moteur rejoue un montage à l'identique de la maquette (`exemples.json` : les 22 montages et ce qu'elle en tire).

pub mod forme;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::{Donnees, RecetteFaconneuse};
use forme::{Bilan, Cube, Forme, Geo};

// ───────────────────────── Les données (donnees/faconneuse.toml) ─────────────────────────

/// Le catalogue des lignes de la Façonneuse : machines et réglages, matrices, moules, pièces, stocks de départ.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct CatalogueFaconneuse {
    /// Les coulées passées au test d'une ligne.
    pub coulees_test: u32,
    /// Les cubes d'une coulée (D387).
    pub cubes_coulee: u32,
    pub machine: Vec<MachineLigne>,
    pub matrice: Vec<MatriceFormeuse>,
    pub moule: Vec<MouleFonderie>,
    pub piece: Vec<PieceLigne>,
    /// Les machines de départ (`debutant`, `equipe`), par sorte ; la Poubelle est illimitée.
    #[ts(type = "Record<string, Record<string, number>>")]
    pub stock: BTreeMap<String, BTreeMap<String, u32>>,
}

/// Une machine (D388) : peu de machines, beaucoup de réglages.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct MachineLigne {
    pub id: String,
    pub nom: String,
    pub famille: String,
    pub gen: u8,
    pub mw: f64,
    pub cout: u32,
    /// Les cycles de son geste.
    pub temps: u32,
    pub energie: u32,
    /// 2 : elle prend deux cases (la Coupeuse Gen. 2).
    pub largeur: u8,
    /// Elle se pose sur la voie des tapis (tapis rapide, pont, aiguilleurs).
    #[serde(default)]
    pub tapis: bool,
    /// Elle a un côté choisi (gauche ou droite).
    #[serde(default)]
    pub cote: bool,
    /// Elle a une sortie rejet (D398).
    #[serde(default)]
    pub rejet: bool,
    /// Ce qui dépasse sort toujours (Formeuse Gen. 2).
    #[serde(default)]
    pub reste: bool,
    /// Elle se nourrit d'un bain par un côté (Peintre).
    #[serde(default)]
    pub bain: bool,
    /// Elle porte des bains, pas des pièces (pompe, tuyau, mélangeur).
    #[serde(default)]
    pub fluide: bool,
    #[serde(default)]
    pub vite: u8,
    pub role: String,
    #[serde(default)]
    pub reglage: Vec<ReglageMachine>,
}

/// Un réglage d'une machine.
#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct ReglageMachine {
    pub id: String,
    pub nom: String,
    pub court: String,
    /// La moitié gardée (Coupeuse) : `EST` ou `NORD`.
    #[serde(default)]
    #[ts(optional)]
    pub moitie: Option<String>,
    /// Tourner de tant de huitièmes de tour.
    #[serde(default)]
    #[ts(optional)]
    pub huitiemes: Option<i32>,
    /// Marier `long` (bout à bout) ou `large` (côte à côte).
    #[serde(default)]
    #[ts(optional)]
    pub marier: Option<String>,
    #[serde(default)]
    #[ts(optional)]
    pub matrice: Option<String>,
    /// La Presse : `largeur` ou `longueur`.
    #[serde(default)]
    #[ts(optional)]
    pub axe: Option<String>,
    /// La teinte d'une pompe.
    #[serde(default)]
    #[ts(optional)]
    pub teinte: Option<String>,
    #[serde(default)]
    pub rond: bool,
    #[serde(default)]
    pub centre: bool,
    #[serde(default)]
    pub depile: bool,
    #[serde(default)]
    pub deux: bool,
    #[serde(default)]
    pub tenons: bool,
    #[serde(default)]
    pub tout: bool,
    #[serde(default)]
    pub email: bool,
    #[serde(default)]
    pub tri: bool,
    #[serde(default)]
    pub echange: bool,
    pub role: String,
}

/// Une matrice de la Formeuse (D389, D394) : une empreinte de tant de cubes, sur le plateau d'un moule, qui fait une pièce.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct MatriceFormeuse {
    pub id: String,
    pub cubes: usize,
    pub moule: String,
    pub piece: String,
}

/// Un moule de la Fonderie (D386, D393) : 16 cubes chacun.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct MouleFonderie {
    pub id: String,
    pub nom: String,
    pub geo: String,
    pub dims: String,
    /// La coulée qu'il donne (code d'une pièce).
    pub code: String,
    pub role: String,
}

/// Une pièce que la sortie d'une ligne peut prendre (D394 : une pièce optimale par moule).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct PieceLigne {
    pub id: String,
    pub nom: String,
    pub un: String,
    pub dims: String,
    pub geo: String,
    /// Sa forme de référence (code canonique).
    pub code: String,
    pub des: String,
    pub metaux: Vec<String>,
    pub moule: String,
    #[serde(default)]
    pub bains: Vec<String>,
    /// Le temps de base d'une pièce, en secondes réelles (D356, PROVISOIRE Q-ING26).
    pub base_s: f64,
    #[serde(default)]
    pub chemin: Vec<CheminPiece>,
}

/// Une façon connue de faire une pièce, et le montage d'exemple qui la montre.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct CheminPiece {
    pub machines: Vec<String>,
    pub exemple: String,
    #[serde(default)]
    #[ts(optional)]
    pub moule: Option<String>,
    pub texte: String,
}

impl CatalogueFaconneuse {
    pub fn machine(&self, id: &str) -> Option<&MachineLigne> {
        self.machine.iter().find(|m| m.id == id)
    }
    pub fn piece(&self, id: &str) -> Option<&PieceLigne> {
        self.piece.iter().find(|p| p.id == id)
    }
    pub fn moule(&self, id: &str) -> Option<&MouleFonderie> {
        self.moule.iter().find(|m| m.id == id)
    }
    fn moule_ou_lingot(&self, id: &str) -> &MouleFonderie {
        self.moule(id)
            .or_else(|| self.moule("lingot"))
            .expect("le moule lingot")
    }
    fn geo_de(&self, pl: &str) -> Geo {
        Geo::de(&self.moule_ou_lingot(pl).geo)
    }
    /// Les cubes de métal d'une pièce.
    pub fn cubes(&self, piece: &str) -> usize {
        self.piece(piece)
            .map_or(0, |p| forme::nb_metal(&forme::lire(&p.code)))
    }
}

// ───────────────────────── Le montage ─────────────────────────

/// Une case posée sur le plateau d'une ligne : la machine `k`, tournée vers `d` (0 est, 1 sud, 2 ouest, 3 nord), son
/// réglage `r`, son côté `s` (`g` ou `d`) ; `de` : la seconde case d'une machine large, qui renvoie à la première.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CaseLigne {
    pub x: i32,
    pub y: i32,
    pub k: String,
    pub d: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub r: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub s: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub de: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EntreeLigne {
    pub x: i32,
    pub y: i32,
    pub d: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PointLigne {
    pub x: i32,
    pub y: i32,
}

/// Le plateau d'une ligne : ses dimensions, son entrée, sa sortie, et ses cases dans l'ordre où elles ont été posées
/// (l'ordre compte : il règle qui passe d'abord).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlanLigne {
    pub largeur: i32,
    pub hauteur: i32,
    pub entree: EntreeLigne,
    pub sortie: PointLigne,
    pub grille: Vec<CaseLigne>,
}

/// Un montage complet : le plateau, la pièce voulue à la sortie, le moule et le métal de l'entrée (D353, D367).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MontageLigne {
    pub plan: PlanLigne,
    pub piece: String,
    pub moule: String,
    pub metal: String,
}

/// Ce que le test d'un montage donne (comme `fMesures` de la maquette).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MesuresLigne {
    /// Les coulées du test sont toutes passées et la ligne s'est vidée.
    pub fini: bool,
    /// La raison de l'arrêt, si elle s'est arrêtée.
    #[ts(optional)]
    pub raison: Option<String>,
    pub cycles: u32,
    pub coulees: u32,
    /// Les pièces livrées à la sortie.
    #[ts(type = "Record<string, number>")]
    pub produits: BTreeMap<String, u32>,
    /// Les cubes de métal perdus (débris).
    pub cubes_perdus: u32,
    /// La part du métal perdue (0 à 1).
    pub perte: f64,
    pub cases: u32,
    pub mw: f64,
    pub cout: u32,
    pub energie: u32,
    /// L'émail brisé.
    pub brises: u32,
}

impl MesuresLigne {
    /// Conforme : elle a fini et livré au moins une pièce (« Sauvegarder » s'allume).
    pub fn conforme(&self) -> bool {
        self.fini && self.produits.values().any(|&n| n > 0)
    }
}

const DX: [i32; 4] = [1, 0, -1, 0];
const DY: [i32; 4] = [0, 1, 0, -1];
/// La cadence de l'entrée : une coulée tous les 4 cycles.
const CADENCE: u32 = 4;

type Cle = (i32, i32);

fn cle_de(texte: &str) -> Option<Cle> {
    let (x, y) = texte.split_once(',')?;
    Some((x.parse().ok()?, y.parse().ok()?))
}

/// Ce qu'il y a sur une case du plateau.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Sur<'a> {
    Hors,
    Sol,
    Entree(u8),
    Sortie,
    Machine(&'a CaseLigne),
}

impl Sur<'_> {
    fn k(&self) -> &str {
        match self {
            Sur::Hors => "hors",
            Sur::Sol => "sol",
            Sur::Entree(_) => "entree",
            Sur::Sortie => "sortie",
            Sur::Machine(c) => &c.k,
        }
    }
}

/// Une machine et son réglage (`mode` de la maquette).
#[derive(Clone, Copy)]
struct Mode<'a> {
    m: Option<&'a MachineLigne>,
    r: Option<&'a ReglageMachine>,
}

impl<'a> Mode<'a> {
    fn de(cat: &'a CatalogueFaconneuse, c: &CaseLigne) -> Mode<'a> {
        let m = cat.machine(&c.k);
        let r = m.and_then(|m| {
            if m.reglage.is_empty() {
                None
            } else {
                c.r.as_deref()
                    .and_then(|r| m.reglage.iter().find(|x| x.id == r))
                    .or_else(|| m.reglage.first())
            }
        });
        Mode { m, r }
    }
    fn r(&self) -> &'a ReglageMachine {
        static RIEN: std::sync::OnceLock<ReglageMachine> = std::sync::OnceLock::new();
        self.r
            .unwrap_or_else(|| RIEN.get_or_init(ReglageMachine::default))
    }
    fn nom(&self) -> String {
        self.r
            .map(|r| r.nom.clone())
            .or_else(|| self.m.map(|m| m.nom.clone()))
            .unwrap_or_default()
    }
    fn reste(&self) -> bool {
        self.m.is_some_and(|m| m.reste)
    }
    fn bain(&self) -> bool {
        self.m.is_some_and(|m| m.bain)
    }
    fn largeur(&self) -> u8 {
        self.m.map_or(1, |m| m.largeur)
    }
    fn temps(&self) -> i32 {
        self.m.map_or(0, |m| m.temps as i32)
    }
    fn energie(&self) -> u32 {
        self.m.map_or(0, |m| m.energie)
    }
}

fn famille<'a>(cat: &'a CatalogueFaconneuse, k: &'a str) -> &'a str {
    cat.machine(k).map_or(k, |m| m.famille.as_str())
}
fn sur_tapis(cat: &CatalogueFaconneuse, k: &str) -> bool {
    k == "tapis" || cat.machine(k).is_some_and(|m| m.tapis)
}
fn est_fluide(cat: &CatalogueFaconneuse, k: &str) -> bool {
    cat.machine(k).is_some_and(|m| m.fluide)
}
fn est_aig(cat: &CatalogueFaconneuse, k: &str) -> bool {
    famille(cat, k) == "aiguilleur"
}
fn gauche(c: &CaseLigne) -> bool {
    c.s.as_deref() == Some("g")
}
/// Le côté choisi d'une machine.
fn cote(c: &CaseLigne) -> u8 {
    (c.d + if gauche(c) { 3 } else { 1 }) % 4
}
/// D398 : le côté de la sortie rejet (l'autre côté pour l'Empileuse qui dépile : le haut part déjà sur le sien).
fn rej(cat: &CatalogueFaconneuse, c: &CaseLigne) -> u8 {
    if Mode::de(cat, c).r().depile {
        (c.d + if gauche(c) { 1 } else { 3 }) % 4
    } else {
        cote(c)
    }
}
/// La seconde case d'une machine large : sur sa droite.
fn sec(x: i32, y: i32, d: u8) -> Cle {
    let r = ((d + 1) % 4) as usize;
    (x + DX[r], y + DY[r])
}

/// Le plateau, avec ses cases rangées par position.
struct Plateau<'a> {
    plan: &'a PlanLigne,
    par_cle: HashMap<Cle, usize>,
}

impl<'a> Plateau<'a> {
    fn new(plan: &'a PlanLigne) -> Self {
        let mut par_cle = HashMap::new();
        for (n, c) in plan.grille.iter().enumerate() {
            par_cle.insert((c.x, c.y), n);
        }
        Plateau { plan, par_cle }
    }
    fn grille(&self, k: Cle) -> Option<&'a CaseLigne> {
        self.par_cle.get(&k).map(|&n| &self.plan.grille[n])
    }
    fn case(&self, x: i32, y: i32) -> Sur<'a> {
        let p = self.plan;
        if x < 0 || y < 0 || x >= p.largeur || y >= p.hauteur {
            return Sur::Hors;
        }
        if x == p.sortie.x && y == p.sortie.y {
            return Sur::Sortie;
        }
        if x == p.entree.x && y == p.entree.y {
            return Sur::Entree(p.entree.d);
        }
        self.grille((x, y)).map_or(Sur::Sol, Sur::Machine)
    }
    /// La case maîtresse d'une case (la première d'une machine large).
    fn maitre(&self, c: &'a CaseLigne) -> (&'a CaseLigne, Cle) {
        match c.de.as_deref().and_then(cle_de) {
            Some(k) => (self.grille(k).unwrap_or(c), k),
            None => (c, (c.x, c.y)),
        }
    }
}

/// Une pièce en route sur la ligne.
#[derive(Debug, Clone)]
struct Piece {
    id: u32,
    f: Forme,
    /// Le métal.
    m: String,
    /// Le moule (sa géométrie).
    pl: String,
    x: i32,
    y: i32,
    /// Sa voie sur un pont.
    dir: u8,
    /// Le cycle où elle a déjà fait un pas sur un tapis rapide.
    saut: Option<u32>,
}

#[derive(Debug, Clone)]
struct Sortie {
    o: Piece,
    x: i32,
    y: i32,
    d: u8,
}

#[derive(Debug, Clone, Default)]
struct EtatMachine {
    entree: Option<Piece>,
    attente: Option<Piece>,
    pret: bool,
    t: i32,
    sorties: Vec<Sortie>,
    sauve: Option<Piece>,
    sauve_metal: usize,
}

/// La clé d'une pièce posée : une case, ou une voie d'un pont (1 : est-ouest, 2 : nord-sud).
type CleObjet = (i32, i32, u8);

/// Les pièces posées, dans l'ordre où elles l'ont été (comme un objet de JavaScript).
#[derive(Default)]
struct Objets(Vec<(CleObjet, Piece)>);

impl Objets {
    fn get(&self, k: CleObjet) -> Option<&Piece> {
        self.0.iter().find(|(c, _)| *c == k).map(|(_, p)| p)
    }
    fn has(&self, k: CleObjet) -> bool {
        self.get(k).is_some()
    }
    fn set(&mut self, k: CleObjet, p: Piece) {
        match self.0.iter_mut().find(|(c, _)| *c == k) {
            Some(e) => e.1 = p,
            None => self.0.push((k, p)),
        }
    }
    fn take(&mut self, k: CleObjet) -> Option<Piece> {
        let n = self.0.iter().position(|(c, _)| *c == k)?;
        Some(self.0.remove(n).1)
    }
}

fn voie_pont(x: i32, y: i32, d: u8) -> CleObjet {
    (x, y, if d % 2 == 1 { 2 } else { 1 })
}

/// Ce que pense une case d'une pièce qui arrive.
#[derive(Debug, Clone, PartialEq)]
enum Avis {
    Ok,
    Occupe,
    Refus(String),
}

/// Les bains : la teinte que reçoit chaque Peintre, et les problèmes du réseau.
struct Bains {
    machine: HashMap<Cle, u8>,
    pb: Vec<String>,
}

fn teinte_nom(t: u8) -> &'static str {
    match t {
        b'r' => "rouge",
        b'g' => "vert",
        b'b' => "bleu",
        b'c' => "cyan",
        b'm' => "magenta",
        b'y' => "jaune",
        b'w' => "blanc",
        b'k' => "noir",
        _ => "brut",
    }
}

fn art(k: &str) -> &'static str {
    match k {
        "presse" => "la presse",
        "formeuse" | "formeuse2" => "la formeuse",
        "coupeuse" | "coupeuse2" => "la coupeuse",
        "tourneuse" | "tourneuse2" => "la tourneuse",
        "empileuse" | "empileuse2" => "l’empileuse",
        "peintre" | "peintre2" => "le peintre",
        "poubelle" => "la poubelle",
        "aiguilleur" | "aiguilleur2" => "l’aiguilleur",
        "pompe" => "la pompe",
        "tuyau" => "un tuyau",
        "melangeur" => "le mélangeur",
        _ => "la machine",
    }
}

fn maj1(t: &str) -> String {
    let mut c = t.chars();
    match c.next() {
        Some(p) => p.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// Le nom d'une pièce en route (pour les refus).
fn nom_forme(cat: &CatalogueFaconneuse, f: &Forme, pl: &str) -> String {
    let moule = cat.moule_ou_lingot(pl);
    let g = Geo::de(&moule.geo);
    let n = forme::canon(f, g);
    if let Some(p) = cat
        .piece
        .iter()
        .find(|p| Geo::de(&p.geo) == g && p.code == n)
    {
        return format!("{} ({})", p.un, p.dims);
    }
    if n == forme::canon(&forme::lire(&moule.code), g) {
        return if moule.id == "lingot" {
            "un lingot (4 × 2 × 2)".into()
        } else {
            format!("un {} brut", moule.nom.to_lowercase())
        };
    }
    if g == Geo::Rect {
        let b = forme::boite(f);
        let evide = if forme::nb_parts(f) < b.a * b.b * b.c {
            " évidé"
        } else {
            ""
        };
        return format!("un bloc {} × {} × {}{evide}", b.a, b.b, b.c);
    }
    let s: HashSet<usize> = f
        .iter()
        .flat_map(|l| {
            l.iter()
                .enumerate()
                .filter(|(_, p)| p.is_some())
                .map(|(i, _)| i)
        })
        .collect();
    let nom = moule.nom.to_lowercase();
    let de = if nom.starts_with(['a', 'e', 'é', 'è', 'i', 'o', 'u', 'h']) {
        "d’"
    } else {
        "de "
    };
    format!(
        "un morceau {de}{nom} ({} secteur{} × {})",
        s.len(),
        if s.len() > 1 { "s" } else { "" },
        f.len()
    )
}

/// La simulation d'une ligne (comme `fDepart` / `fPas` de la maquette).
struct Simulation<'a> {
    cat: &'a CatalogueFaconneuse,
    pl: Plateau<'a>,
    piece: &'a PieceLigne,
    moule: &'a str,
    metal: &'a str,
    tick: u32,
    ids: u32,
    objets: Objets,
    /// Les machines, dans l'ordre du plateau.
    machines: Vec<(Cle, EtatMachine)>,
    boucles: HashMap<Cle, HashSet<Cle>>,
    aig: HashMap<CleObjet, bool>,
    bains: Bains,
    lingots: u32,
    prod: u32,
    chute: usize,
    brises: usize,
    energie: u32,
    fini: bool,
    bloque: bool,
    raison: Option<String>,
    calme: u32,
    max: u32,
}

impl<'a> Simulation<'a> {
    fn new(cat: &'a CatalogueFaconneuse, montage: &'a MontageLigne) -> Option<Self> {
        let piece = cat.piece(&montage.piece)?;
        let pl = Plateau::new(&montage.plan);
        let machines = montage
            .plan
            .grille
            .iter()
            .filter(|c| {
                !sur_tapis(cat, &c.k)
                    && c.k != "poubelle"
                    && c.de.is_none()
                    && !est_fluide(cat, &c.k)
            })
            .map(|c| ((c.x, c.y), EtatMachine::default()))
            .collect();
        let mut s = Simulation {
            cat,
            pl,
            piece,
            moule: &montage.moule,
            metal: &montage.metal,
            tick: 0,
            ids: 0,
            objets: Objets::default(),
            machines,
            boucles: HashMap::new(),
            aig: HashMap::new(),
            bains: Bains {
                machine: HashMap::new(),
                pb: Vec::new(),
            },
            lingots: 0,
            prod: 0,
            chute: 0,
            brises: 0,
            energie: 0,
            fini: false,
            bloque: false,
            raison: None,
            calme: 0,
            max: cat.coulees_test,
        };
        s.boucles = s.calculer_boucles();
        s.bains = s.calculer_bains();
        let verif = s.verifier();
        if let Some(p) = verif.into_iter().next() {
            s.bloque = true;
            s.raison = Some(p);
        }
        Some(s)
    }

    fn machine(&self, k: Cle) -> Option<&EtatMachine> {
        self.machines.iter().find(|(c, _)| *c == k).map(|(_, m)| m)
    }
    fn machine_mut(&mut self, k: Cle) -> Option<&mut EtatMachine> {
        self.machines
            .iter_mut()
            .find(|(c, _)| *c == k)
            .map(|(_, m)| m)
    }

    fn geo(&self, o: &Piece) -> Geo {
        self.cat.geo_de(&o.pl)
    }
    fn nom_obj(&self, o: &Piece) -> String {
        nom_forme(self.cat, &o.f, &o.pl)
    }
    fn meme_forme(&self, o: &Piece) -> bool {
        let g = Geo::de(&self.piece.geo);
        self.geo(o) == g && forme::canon(&o.f, g) == self.piece.code
    }

    /// D398 : la sortie rejet de la machine en `k` donne-t-elle sur quelque chose ?
    fn rejet_branche(&self, k: Cle, c: &CaseLigne) -> bool {
        if !self.cat.machine(&c.k).is_some_and(|m| m.rejet) {
            return false;
        }
        let r = rej(self.cat, c) as usize;
        !matches!(self.pl.case(k.0 + DX[r], k.1 + DY[r]), Sur::Sol | Sur::Hors)
    }

    fn refus_matrice(&self, md: &Mode, o: &Piece, g: Geo) -> Option<String> {
        let id = md.r().matrice.as_deref()?;
        let x = self.cat.matrice.iter().find(|m| m.id == id)?;
        let cm = self.cat.piece(&x.piece)?;
        let nom = md.nom().to_lowercase();
        let gc = Geo::de(&cm.geo);
        if gc != g {
            return Some(format!(
                "la {nom} ne prend qu’une pièce {}",
                if gc == Geo::Rond {
                    "ronde"
                } else {
                    "du lingot"
                }
            ));
        }
        let mut f = forme::lire(&cm.code);
        if gc == Geo::Rect {
            f = forme::centrer(&f);
        }
        let (voulu, recu) = (forme::dims(&f, g), forme::dims(&o.f, g));
        let txt = |d: &[usize]| {
            if g == Geo::Rond {
                format!("{} étage{}", d[0], if d[0] > 1 { "s" } else { "" })
            } else {
                d.iter()
                    .map(|n| n.to_string())
                    .collect::<Vec<_>>()
                    .join(" × ")
            }
        };
        if voulu != recu {
            return Some(format!(
                "la {nom} ne prend qu’une pièce de {} (reçue : {})",
                txt(&voulu),
                txt(&recu)
            ));
        }
        let n = forme::nb_metal(&o.f);
        if n < x.cubes {
            return Some(format!(
                "il manque des cubes : la {nom} en demande {}, il n’y en a que {n}",
                x.cubes
            ));
        }
        None
    }

    /// Ce qu'une machine pense d'une pièce : `None` si elle la prend, sinon la raison du refus.
    fn refus(&self, c: &CaseLigne, o: &Piece, m: Option<&EtatMachine>) -> Option<String> {
        let md = Mode::de(self.cat, c);
        let r = md.r();
        let g = self.geo(o);
        if famille(self.cat, &c.k) == "tourneuse" {
            if r.rond && g != Geo::Rond {
                return Some(format!("la tourneuse refuse {} : une pièce du lingot ne tourne que d’un demi-tour (règle-la sur « Demi-tour »)", self.nom_obj(o)));
            }
            if r.centre && g != Geo::Rect {
                return Some(format!(
                    "la tourneuse refuse {} : elle ne recentre que les pièces du lingot",
                    self.nom_obj(o)
                ));
            }
        }
        if r.axe.is_some() && g != Geo::Rect {
            return Some(format!(
                "la presse refuse {} : elle n’écrase que les pièces du lingot",
                self.nom_obj(o)
            ));
        }
        if r.axe.is_some() && o.f.len() < 2 {
            return Some(format!(
                "la presse refuse {} : un seul étage, rien à écraser",
                self.nom_obj(o)
            ));
        }
        if r.marier.is_some() && g != Geo::Rect {
            return Some(format!(
                "l’empileuse refuse {} : on ne marie que des pièces du lingot",
                self.nom_obj(o)
            ));
        }
        if r.matrice.is_some() {
            if let Some(t) = self.refus_matrice(&md, o, g) {
                return Some(format!("la formeuse refuse {} : {t}", self.nom_obj(o)));
            }
        }
        let tenue = m.and_then(|m| m.entree.as_ref().or(m.attente.as_ref()));
        if r.echange {
            if let Some(q) = tenue {
                if self.geo(q) != g {
                    return Some(format!(
                        "{} refuse {} : on ne mêle pas une pièce ronde et une pièce du lingot",
                        maj1(art(&c.k)),
                        self.nom_obj(o)
                    ));
                }
            }
        }
        if r.deux {
            if let Some(q) = tenue {
                if self.geo(q) != g || forme::canon(&q.f, g) != forme::canon(&o.f, g) || q.m != o.m
                {
                    return Some(format!(
                        "{} refuse {} : elle garde {} et n’accumule que des pièces identiques",
                        maj1(art(&c.k)),
                        self.nom_obj(o),
                        self.nom_obj(q)
                    ));
                }
            }
        }
        None
    }

    /// Une boucle chargée : une pièce y est posée, ou une de ses machines travaille.
    fn boucle_chargee(&self, set: &HashSet<Cle>) -> bool {
        set.iter().any(|&(x, y)| {
            self.objets.has((x, y, 0))
                || self.objets.has((x, y, 1))
                || self.objets.has((x, y, 2))
                || self.machine((x, y)).is_some_and(|m| {
                    m.entree.is_some() || m.attente.is_some() || !m.sorties.is_empty()
                })
        })
    }

    /// Ce que pense la case (x, y) d'une pièce `o` qui arrive en allant vers `d` (`None` : la vérification du montage).
    fn avis(&self, x: i32, y: i32, d: u8, o: Option<&Piece>, en_jeu: bool) -> Avis {
        let c = self.pl.case(x, y);
        let c = match c {
            Sur::Hors | Sur::Sol => return Avis::Refus("ne donne sur rien".into()),
            Sur::Entree(_) => return Avis::Refus("donne sur l’entrée".into()),
            Sur::Sortie => {
                return match o {
                    None => Avis::Ok,
                    Some(o) if self.meme_forme(o) => Avis::Ok,
                    Some(o) => Avis::Refus(format!(
                        "la sortie refuse {} : elle ne prend que {}",
                        self.nom_obj(o),
                        self.piece.des
                    )),
                };
            }
            Sur::Machine(c) => c,
        };
        if c.k == "poubelle" {
            return Avis::Ok;
        }
        if est_fluide(self.cat, &c.k) {
            return Avis::Refus(format!(
                "donne sur {} (les bains ne prennent pas de pièces)",
                art(&c.k)
            ));
        }
        if c.k == "pont" {
            return if en_jeu && self.objets.has(voie_pont(x, y, d)) {
                Avis::Occupe
            } else {
                Avis::Ok
            };
        }
        if sur_tapis(self.cat, &c.k) {
            if c.d == (d + 2) % 4 {
                let quoi = match c.k.as_str() {
                    "tapis" => "d’un tapis",
                    "tapis2" => "d’un tapis rapide",
                    _ => "d’un aiguilleur",
                };
                return Avis::Refus(format!("donne sur l’avant {quoi}"));
            }
            if en_jeu && self.objets.has((x, y, 0)) {
                return Avis::Occupe;
            }
            if let (Some(b), Some(_), true) = (self.boucles.get(&(x, y)), o, en_jeu) {
                let mut ks = (x - DX[d as usize], y - DY[d as usize]);
                if let Some(q) = self.pl.grille(ks) {
                    if let Some(k) = q.de.as_deref().and_then(cle_de) {
                        ks = k;
                    }
                }
                if !b.contains(&ks) && self.boucle_chargee(b) {
                    return Avis::Occupe;
                }
            }
            return Avis::Ok;
        }
        let (cm, km) = self.pl.maitre(c);
        let md = Mode::de(self.cat, cm);
        let m = if en_jeu { self.machine(km) } else { None };
        if c.de.is_some() && !md.r().echange {
            return Avis::Refus(format!(
                "donne sur la deuxième case de {}, qui ne prend que par sa première case",
                art(&cm.k)
            ));
        }
        if d != cm.d {
            return Avis::Refus(format!(
                "entre par le côté ou l’avant de {}, qui ne prend que par l’arrière",
                art(&cm.k)
            ));
        }
        if let Some(o) = o {
            if let Some(r) = self.refus(cm, o, m) {
                if !self.rejet_branche(km, cm) {
                    return Avis::Refus(r);
                }
                return if m.is_some_and(|m| !m.sorties.is_empty()) {
                    Avis::Occupe
                } else {
                    Avis::Ok
                };
            }
        }
        let Some(m) = m else { return Avis::Ok };
        if m.pret || !m.sorties.is_empty() {
            return Avis::Occupe;
        }
        let r = md.r();
        if r.deux {
            return if m.entree.is_some() && m.attente.is_some() {
                Avis::Occupe
            } else {
                Avis::Ok
            };
        }
        if r.echange {
            let pris = if c.de.is_some() {
                m.attente.is_some()
            } else {
                m.entree.is_some()
            };
            return if pris { Avis::Occupe } else { Avis::Ok };
        }
        if m.entree.is_some() {
            Avis::Occupe
        } else {
            Avis::Ok
        }
    }

    /// Les directions par lesquelles une case rend des pièces.
    fn sorties_case(&self, x: i32, y: i32) -> Vec<u8> {
        let c = match self.pl.case(x, y) {
            Sur::Machine(c) => c,
            _ => return Vec::new(),
        };
        if c.k == "tapis" {
            return vec![c.d];
        }
        if c.k == "pont" {
            return (0..4u8)
                .filter(|&d| {
                    !matches!(
                        self.pl.case(x - DX[d as usize], y - DY[d as usize]),
                        Sur::Sol | Sur::Hors | Sur::Sortie
                    )
                })
                .collect();
        }
        if est_aig(self.cat, &c.k) {
            return vec![c.d, cote(c)];
        }
        if sur_tapis(self.cat, &c.k) {
            return vec![c.d];
        }
        if self.cat.machine(&c.k).is_none() || c.k == "poubelle" || est_fluide(self.cat, &c.k) {
            return Vec::new();
        }
        let md = Mode::de(self.cat, c);
        if c.de.is_none() && (md.r().depile || md.reste()) {
            return vec![c.d, cote(c)];
        }
        vec![c.d]
    }

    /// La vérification du montage avant le test : chaque sortie donne sur quelque chose qui peut prendre ; les bains
    /// arrivent.
    fn verifier(&self) -> Vec<String> {
        let mut pb = Vec::new();
        let mut voir = |x: i32, y: i32, d: u8, qui: &str| {
            if let Avis::Refus(r) =
                self.avis(x + DX[d as usize], y + DY[d as usize], d, None, false)
            {
                pb.push(format!("{qui} {r}."));
            }
        };
        let e = self.pl.plan.entree;
        voir(e.x, e.y, e.d, "L’entrée");
        for c in &self.pl.plan.grille {
            if c.k == "poubelle" || c.k == "pont" || est_fluide(self.cat, &c.k) {
                continue;
            }
            let (x, y) = (c.x, c.y);
            let cg = if gauche(c) { "gauche" } else { "droite" };
            let md = Mode::de(self.cat, c);
            if c.k == "tapis" {
                voir(x, y, c.d, "Un tapis");
            } else if est_aig(self.cat, &c.k) {
                voir(x, y, c.d, "L’aiguilleur (tout droit)");
                voir(x, y, cote(c), &format!("L’aiguilleur (sur sa {cg})"));
            } else if c.k == "tapis2" {
                voir(x, y, c.d, "Un tapis rapide");
            } else if let Some(de) = c.de.as_deref().and_then(cle_de) {
                let k = self.pl.grille(de).map_or("", |q| q.k.as_str());
                voir(x, y, c.d, &format!("La deuxième sortie de {}", art(k)));
            } else if md.reste() {
                voir(x, y, c.d, "La formeuse (la forme, devant)");
                voir(
                    x,
                    y,
                    cote(c),
                    &format!("La formeuse (le reste, sur sa {cg})"),
                );
            } else if md.r().depile {
                voir(x, y, c.d, "L’empileuse (le bas, devant)");
                voir(
                    x,
                    y,
                    cote(c),
                    &format!("L’empileuse (le reste, sur sa {cg})"),
                );
            } else if md.largeur() == 2 {
                voir(x, y, c.d, &format!("La première sortie de {}", art(&c.k)));
            } else {
                voir(x, y, c.d, &maj1(art(&c.k)));
            }
        }
        pb.extend(self.bains.pb.iter().cloned());
        pb
    }

    /// Les bains : réseaux de tuyaux et de pompes, mélangeurs, et le bain de chaque Peintre.
    fn calculer_bains(&self) -> Bains {
        let grille = &self.pl.plan.grille;
        let est = |k: Cle| {
            self.pl
                .grille(k)
                .is_some_and(|c| c.k == "tuyau" || c.k == "pompe")
        };
        let mut res: HashMap<Cle, usize> = HashMap::new();
        let mut lst: Vec<(Vec<Cle>, Vec<u8>)> = Vec::new();
        for c in grille {
            let k = (c.x, c.y);
            if !est(k) || res.contains_key(&k) {
                continue;
            }
            let id = lst.len();
            let mut cases = Vec::new();
            let mut pile = vec![k];
            res.insert(k, id);
            while let Some(q) = pile.pop() {
                cases.push(q);
                for d in 0..4 {
                    let n = (q.0 + DX[d], q.1 + DY[d]);
                    if est(n) && !res.contains_key(&n) {
                        res.insert(n, id);
                        pile.push(n);
                    }
                }
            }
            lst.push((cases, Vec::new()));
        }
        for (cases, teintes) in lst.iter_mut() {
            for &q in cases.iter() {
                if let Some(c) = self.pl.grille(q).filter(|c| c.k == "pompe") {
                    let t = Mode::de(self.cat, c)
                        .r()
                        .teinte
                        .as_deref()
                        .and_then(|t| t.bytes().next())
                        .unwrap_or(b'u');
                    if !teintes.contains(&t) {
                        teintes.push(t);
                    }
                }
            }
        }
        let mut mel: HashMap<Cle, Option<u8>> = HashMap::new();
        let arrive = |x: i32,
                      y: i32,
                      vers: Cle,
                      lst: &Vec<(Vec<Cle>, Vec<u8>)>,
                      mel: &HashMap<Cle, Option<u8>>|
         -> Option<u8> {
            let n = (x, y);
            let c = self.pl.grille(n)?;
            if est(n) {
                let t = &lst[res[&n]].1;
                return if t.len() == 1 { Some(t[0]) } else { None };
            }
            let d = c.d as usize;
            if c.k == "melangeur" && x + DX[d] == vers.0 && y + DY[d] == vers.1 {
                return mel.get(&n).copied().flatten();
            }
            None
        };
        for _ in 0..8 {
            let mut ch = false;
            for c in grille {
                if c.k != "melangeur" {
                    continue;
                }
                let (x, y) = (c.x, c.y);
                let (g, dr) = (((c.d + 3) % 4) as usize, ((c.d + 1) % 4) as usize);
                let a = arrive(x + DX[g], y + DY[g], (x, y), &lst, &mel);
                let b = arrive(x + DX[dr], y + DY[dr], (x, y), &lst, &mel);
                let t = match (a, b) {
                    (Some(a), Some(b)) => forme::melange(a, b),
                    _ => None,
                };
                if t != mel.get(&(x, y)).copied().flatten() {
                    mel.insert((x, y), t);
                    ch = true;
                }
                let f = (x + DX[c.d as usize], y + DY[c.d as usize]);
                if let Some(t) = t {
                    if est(f) && !lst[res[&f]].1.contains(&t) {
                        lst[res[&f]].1.push(t);
                        ch = true;
                    }
                }
            }
            if !ch {
                break;
            }
        }
        let mut pb = Vec::new();
        for (_, t) in &lst {
            if t.len() > 1 {
                pb.push(format!(
                    "Deux bains différents ({}) se mêlent dans les mêmes tuyaux : sépare-les, ou passe par un Mélangeur.",
                    t.iter().map(|&q| teinte_nom(q)).collect::<Vec<_>>().join(" et ")
                ));
            }
        }
        let mut machine = HashMap::new();
        for c in grille {
            let (x, y) = (c.x, c.y);
            if c.k == "melangeur" {
                match mel.get(&(x, y)).copied().flatten() {
                    None => pb.push(
                        "Le mélangeur n’a pas ses deux bains : il en prend un par chaque côté."
                            .into(),
                    ),
                    Some(_) => {
                        let f = (x + DX[c.d as usize], y + DY[c.d as usize]);
                        let peintre = matches!(self.pl.case(f.0, f.1), Sur::Machine(q) if self.cat.machine(&q.k).is_some_and(|m| m.bain));
                        if !est(f) && !peintre {
                            pb.push("Le mélangeur ne donne sur rien : mets un tuyau ou un Peintre devant lui.".into());
                        }
                    }
                }
            }
            if !self.cat.machine(&c.k).is_some_and(|m| m.bain) || c.de.is_some() {
                continue;
            }
            let mut ts: Vec<u8> = Vec::new();
            for s in [((c.d + 1) % 4) as usize, ((c.d + 3) % 4) as usize] {
                if let Some(t) = arrive(x + DX[s], y + DY[s], (x, y), &lst, &mel) {
                    if !ts.contains(&t) {
                        ts.push(t);
                    }
                }
            }
            if ts.len() == 1 {
                machine.insert((x, y), ts[0]);
            } else if ts.is_empty() {
                pb.push("Le peintre n’a pas de bain : relie un de ses côtés à une Pompe par des tuyaux.".into());
            } else {
                pb.push(
                    "Le peintre reçoit deux bains différents par ses côtés : un seul à la fois."
                        .into(),
                );
            }
        }
        Bains { machine, pb }
    }

    /// Les boucles : un tapis de jonction nourri par une boucle qui revient sur lui la sert d'abord.
    fn calculer_boucles(&self) -> HashMap<Cle, HashSet<Cle>> {
        let nourrit = |u: Cle, v: Cle| {
            self.sorties_case(u.0, u.1)
                .iter()
                .any(|&d| u.0 + DX[d as usize] == v.0 && u.1 + DY[d as usize] == v.1)
        };
        let mut b = HashMap::new();
        let e = self.pl.plan.entree;
        for t in &self.pl.plan.grille {
            if !sur_tapis(self.cat, &t.k) || t.k == "pont" {
                continue;
            }
            let kt = (t.x, t.y);
            let mut feeders = Vec::new();
            for d in 0..4 {
                let n = (t.x + DX[d], t.y + DY[d]);
                if self.pl.grille(n).is_some() && nourrit(n, kt) {
                    feeders.push(n);
                }
            }
            let par_entree = e.x + DX[e.d as usize] == t.x && e.y + DY[e.d as usize] == t.y;
            if feeders.len() + usize::from(par_entree) < 2 {
                continue;
            }
            let aval: Vec<Cle> = self
                .sorties_case(t.x, t.y)
                .iter()
                .map(|&d| (t.x + DX[d as usize], t.y + DY[d as usize]))
                .collect();
            let mut tout = HashSet::new();
            for &kn in &feeders {
                let mut set = HashSet::from([kn]);
                let mut pile = vec![kn];
                while set.len() < 80 {
                    let Some((x, y)) = pile.pop() else { break };
                    for d in 0..4 {
                        let ku = (x + DX[d], y + DY[d]);
                        if ku == kt
                            || set.contains(&ku)
                            || self.pl.grille(ku).is_none()
                            || !nourrit(ku, (x, y))
                        {
                            continue;
                        }
                        set.insert(ku);
                        pile.push(ku);
                    }
                }
                if aval.iter().any(|k| set.contains(k)) {
                    for k in set {
                        tout.insert(k);
                        if let Some(de) = self
                            .pl
                            .grille(k)
                            .and_then(|q| q.de.as_deref())
                            .and_then(cle_de)
                        {
                            tout.insert(de);
                        }
                    }
                }
            }
            if !tout.is_empty() {
                b.insert(kt, tout);
            }
        }
        b
    }

    fn arret(&mut self, o: &Piece, txt: &str) {
        if self.bloque {
            return;
        }
        self.bloque = true;
        self.raison = Some(if txt.contains("refuse") {
            format!("{}.", maj1(txt))
        } else {
            format!(
                "{} ne peut pas avancer : la case suivante {txt}.",
                maj1(&self.nom_obj(o))
            )
        });
    }

    fn perdre(&mut self, o: &Piece) {
        self.chute += forme::nb_metal(&o.f);
    }

    /// Une pièce arrive sur la case (x, y) en allant vers `d`.
    fn pose(&mut self, mut o: Piece, x: i32, y: i32, d: u8) {
        o.x = x;
        o.y = y;
        let c = match self.pl.case(x, y) {
            Sur::Sortie => {
                self.prod += 1;
                return;
            }
            Sur::Machine(c) => c,
            _ => return,
        };
        if c.k == "pont" {
            o.dir = d;
            self.objets.set(voie_pont(x, y, d), o);
            return;
        }
        if c.k == "poubelle" {
            self.perdre(&o);
            return;
        }
        if sur_tapis(self.cat, &c.k) {
            self.objets.set((x, y, 0), o);
            return;
        }
        let (cm, km) = self.pl.maitre(c);
        let md = Mode::de(self.cat, cm);
        if self.refus(cm, &o, self.machine(km)).is_some() {
            // D398 : au rejet.
            let r = rej(self.cat, cm);
            let (ox, oy) = (o.x, o.y);
            if let Some(m) = self.machine_mut(km) {
                m.sorties.push(Sortie {
                    o,
                    x: ox,
                    y: oy,
                    d: r,
                });
            }
            return;
        }
        let r = md.r();
        let temps = md.temps();
        let de = c.de.is_some();
        let Some(m) = self.machine_mut(km) else {
            return;
        };
        if r.deux {
            if m.entree.is_none() {
                m.entree = Some(o);
            } else {
                m.attente = Some(o);
            }
        } else if r.echange {
            if de {
                m.attente = Some(o);
            } else {
                m.entree = Some(o);
            }
        } else {
            m.entree = Some(o);
        }
        if !(r.deux || r.echange) || (m.entree.is_some() && m.attente.is_some()) {
            m.pret = true;
            m.t = temps;
        }
    }

    /// Le geste d'une machine sur la pièce qu'elle tient.
    fn traite(&mut self, k: Cle) {
        let Some(c) = self.pl.grille(k) else { return };
        let cat = self.cat;
        let md = Mode::de(cat, c);
        let r = md.r();
        let (x, y, d) = (c.x, c.y, c.d);
        let rejet_branche = self.rejet_branche(k, c);
        let rej_d = rej(cat, c);
        let teinte_bain = self.bains.machine.get(&k).copied().unwrap_or(b'u');
        let Some(m) = self.machine_mut(k) else { return };
        let Some(mut o) = m.entree.take() else { return };
        m.pret = false;
        m.attente = None;
        let sauve = m.sauve.take();
        let sauve_metal = std::mem::take(&mut m.sauve_metal);
        let g = cat.geo_de(&o.pl);
        let mut b = Bilan::default();
        let avant = forme::nb_metal(&o.f);
        let mut rogne = 0;
        let mut sorties: Vec<Sortie> = Vec::new();
        let mut ids = self.ids;
        let mut nouvelle = |f: Forme, o: &Piece, sx: i32, sy: i32| {
            ids += 1;
            Piece {
                id: ids,
                f,
                m: o.m.clone(),
                pl: o.pl.clone(),
                x: sx,
                y: sy,
                dir: 0,
                saut: None,
            }
        };
        let sortir = |sorties: &mut Vec<Sortie>, ob: Piece, sx: i32, sy: i32, dd: u8| {
            if !ob.f.is_empty() {
                sorties.push(Sortie {
                    o: ob,
                    x: sx,
                    y: sy,
                    d: dd,
                });
            }
        };
        if let Some(a_nom) = r.moitie.as_deref() {
            let a = g.moitie(a_nom);
            let bb: Vec<usize> = (0..g.n()).filter(|i| !a.contains(i)).collect();
            let l = forme::fendre(&o.f, &mut b, &a, g);
            if md.largeur() == 2 {
                let s = sec(x, y, d);
                let w = nouvelle(
                    forme::gravite(forme::moitie(&l, &bb), &mut b, g),
                    &o,
                    s.0,
                    s.1,
                );
                o.f = forme::gravite(forme::moitie(&l, &a), &mut b, g);
                sortir(&mut sorties, o, x, y, d);
                sortir(&mut sorties, w, s.0, s.1, d);
            } else {
                let perdue = forme::moitie(&l, &bb);
                o.f = forme::gravite(forme::moitie(&l, &a), &mut b, g);
                let modele = o.clone();
                sortir(&mut sorties, o, x, y, d);
                if rejet_branche {
                    let w = nouvelle(forme::gravite(perdue, &mut b, g), &modele, x, y);
                    sortir(&mut sorties, w, x, y, rej_d);
                } else {
                    rogne = forme::nb_metal(&perdue);
                    self.chute += rogne;
                }
            }
        } else if r.echange {
            let s = sec(x, y, d);
            let Some(mut q) = sauve else { return };
            let e = g.moitie("EST");
            let pa = forme::fendre(&o.f, &mut b, &e, g);
            let pb = forme::fendre(&q.f, &mut b, &e, g);
            let mut mix = |p: &Forme, qq: &Forme| {
                let n = p.len().max(qq.len());
                let mut l = Vec::new();
                for z in 0..n {
                    let ep = p.get(z).cloned().unwrap_or_else(|| forme::vide(g));
                    let eq = qq.get(z).cloned().unwrap_or_else(|| forme::vide(g));
                    l.push(
                        (0..g.n())
                            .map(|i| if e.contains(&i) { ep[i] } else { eq[i] })
                            .collect(),
                    );
                }
                forme::gravite(l, &mut b, g)
            };
            o.f = mix(&pa, &pb);
            q.f = mix(&pb, &pa);
            q.x = s.0;
            q.y = s.1;
            sortir(&mut sorties, o, x, y, d);
            sortir(&mut sorties, q, s.0, s.1, d);
        } else if famille(cat, &c.k) == "tourneuse" {
            if r.centre {
                o.f = forme::centrer(&o.f);
            } else {
                o.f = forme::tourner(&o.f, r.huitiemes.unwrap_or(0), g);
            }
            sortir(&mut sorties, o, x, y, d);
        } else if r.depile {
            let haut: Forme = o.f.iter().skip(1).cloned().collect();
            let w = nouvelle(forme::gravite(haut, &mut b, g), &o, x, y);
            o.f.truncate(1);
            sortir(&mut sorties, o, x, y, d);
            sortir(&mut sorties, w, x, y, cote(c));
        } else if let Some(axe) = r.marier.as_deref() {
            let Some(q) = sauve else { return };
            let l = forme::marier(&o.f, &q.f, axe);
            o.f = forme::gravite(l, &mut b, g);
            sortir(&mut sorties, o, x, y, d);
        } else if let Some(axe) = r.axe.as_deref() {
            o.f = forme::gravite(forme::presser(&o.f, axe), &mut b, g);
            sortir(&mut sorties, o, x, y, d);
        } else if r.deux {
            let Some(haut) = sauve else { return };
            let mut l = o.f.clone();
            l.push(forme::vide(g));
            l.extend(haut.f.iter().cloned());
            o.f = forme::plafond(forme::gravite(l, &mut b, g), &mut b, g);
            sortir(&mut sorties, o, x, y, d);
        } else if r.tenons {
            let bas: forme::Etage = match o.f.first() {
                Some(e) => e.iter().map(|p| p.map(|_| Cube::tenon())).collect(),
                None => forme::vide(g),
            };
            let mut l = vec![bas];
            l.extend(o.f.iter().cloned());
            o.f = forme::gravite(forme::plafond(l, &mut b, g), &mut b, g);
            sortir(&mut sorties, o, x, y, d);
        } else if let Some(id) = r.matrice.as_deref() {
            let Some(xm) = cat.matrice.iter().find(|m| m.id == id) else {
                return;
            };
            let Some(cm) = cat.piece(&xm.piece) else {
                return;
            };
            let gc = Geo::de(&cm.geo);
            let meme_g = gc == g;
            let mut l = o.f.clone();
            let mut f = forme::lire(&cm.code);
            if gc == Geo::Rect {
                f = forme::centrer(&f);
            }
            let mut n = xm.cubes;
            let mut col: Option<u8> = None;
            let mut mixte = false;
            let mut sorte: Option<u8> = None;
            let mut prendre = |l: &mut Forme, z: usize, i: usize| {
                let p = l.get(z).and_then(|e| e.get(i)).copied().flatten();
                if n == 0 || !forme::est_metal(p) {
                    return;
                }
                let p = p.expect("du métal");
                match col {
                    None => col = Some(p.c),
                    Some(c0) if c0 != p.c => mixte = true,
                    _ => {}
                }
                if sorte.is_none() {
                    sorte = Some(p.t);
                }
                l[z][i] = None;
                n -= 1;
            };
            if meme_g {
                for (z, e) in f.iter().enumerate() {
                    for (i, q) in e.iter().enumerate() {
                        if forme::est_metal(*q) {
                            prendre(&mut l, z, i);
                        }
                    }
                }
            }
            for z in (0..l.len()).rev() {
                for i in 0..l[z].len() {
                    prendre(&mut l, z, i);
                }
            }
            for e in f.iter_mut() {
                for p in e.iter_mut().flatten() {
                    if p.t != b'P' && p.t != b'c' {
                        if let Some(t) = sorte {
                            p.t = t;
                        }
                        if let Some(c0) = col.filter(|&c0| c0 != b'u' && !mixte) {
                            p.c = c0;
                        }
                    }
                }
            }
            let mut w = nouvelle(f, &o, x, y);
            if !meme_g {
                w.pl = xm.moule.clone();
            }
            let reste = forme::gravite(l, &mut b, g);
            sortir(&mut sorties, w, x, y, d);
            if md.reste() || rejet_branche {
                o.f = reste;
                sortir(&mut sorties, o, x, y, rej_d);
            } else {
                rogne = forme::nb_metal(&reste);
                self.chute += rogne;
            }
        } else if md.bain() {
            let t = teinte_bain;
            let mut l = o.f.clone();
            if r.email {
                for e in l.iter_mut() {
                    for p in e.iter_mut() {
                        if p.is_none_or(|q| q.t == b'P') {
                            *p = Some(Cube { t: b'c', c: t });
                        }
                    }
                }
            } else if r.tout {
                for e in l.iter_mut() {
                    for p in e.iter_mut().flatten() {
                        if p.t != b'P' && p.t != b'c' {
                            p.c = t;
                        }
                    }
                }
            } else if let Some(e) = l.last_mut() {
                for p in e.iter_mut().flatten() {
                    if p.t != b'P' && p.t != b'c' {
                        p.c = t;
                    }
                }
            }
            o.f = l;
            sortir(&mut sorties, o, x, y, d);
        }
        self.ids = ids;
        self.energie += md.energie();
        // Ce qui disparaît en route (étages en trop, chutes de la gravité) est perdu.
        let apres: usize = sorties.iter().map(|s| forme::nb_metal(&s.o.f)).sum();
        let perdu = (avant + sauve_metal) as isize - apres as isize - rogne as isize;
        if perdu > 0 {
            self.chute += perdu as usize;
        }
        self.brises += b.brises;
        if let Some(m) = self.machine_mut(k) {
            m.sorties.extend(sorties);
        }
    }

    /// Un cycle de la ligne.
    fn pas(&mut self) {
        if self.fini || self.bloque {
            return;
        }
        self.tick += 1;
        let mut bouge = false;
        // 1. Les machines travaillent.
        for n in 0..self.machines.len() {
            let k = self.machines[n].0;
            let m = &mut self.machines[n].1;
            if m.pret && m.sorties.is_empty() {
                m.t -= 1;
                bouge = true;
                if m.t <= 0 {
                    m.sauve_metal = m.attente.as_ref().map_or(0, |a| forme::nb_metal(&a.f));
                    m.sauve = m.attente.take();
                    self.traite(k);
                }
            }
        }
        // 2. Tout ce qui peut avancer avance (plusieurs passes : une file entière avance d'un coup) ; un refus arrête
        // la ligne.
        let mut fait: HashSet<u32> = HashSet::new();
        let e = self.pl.plan.entree;
        let ke0: CleObjet = (e.x, e.y, 0);
        let mut encore = true;
        let mut passe = 0;
        while encore && passe < 99 && !self.bloque {
            passe += 1;
            encore = false;
            let mut cles: Vec<CleObjet> = self.objets.0.iter().map(|(c, _)| *c).collect();
            cles.sort_by_key(|&c| c == ke0);
            for k in cles {
                let Some(o) = self.objets.get(k).cloned() else {
                    continue;
                };
                if fait.contains(&o.id) {
                    continue;
                }
                let c = self.pl.case(o.x, o.y);
                let (ck, cd, case) = match c {
                    Sur::Machine(c) => (c.k.as_str(), c.d, Some(c)),
                    Sur::Entree(d) => ("entree", d, None),
                    _ => (c.k(), 0, None),
                };
                let tri =
                    ck == "aiguilleur2" && case.is_some_and(|c| Mode::de(self.cat, c).r().tri);
                let cote_c = case.map_or(0, cote);
                let mut d = if tri && !self.meme_forme(&o) {
                    cote_c
                } else {
                    cd
                };
                let alterne = est_aig(self.cat, ck) && !tri;
                if alterne && self.aig.get(&k).copied().unwrap_or(false) {
                    d = cote_c;
                }
                if ck == "pont" {
                    d = o.dir;
                }
                let (mut nx, mut ny) = (o.x + DX[d as usize], o.y + DY[d as usize]);
                let mut av = self.avis(nx, ny, d, Some(&o), true);
                if alterne && av == Avis::Occupe {
                    let d2 = if d == cd { cote_c } else { cd };
                    let a2 = self.avis(
                        o.x + DX[d2 as usize],
                        o.y + DY[d2 as usize],
                        d2,
                        Some(&o),
                        true,
                    );
                    if a2 == Avis::Ok {
                        d = d2;
                        nx = o.x + DX[d as usize];
                        ny = o.y + DY[d as usize];
                        av = a2;
                    }
                }
                match av {
                    Avis::Ok => {
                        if alterne {
                            self.aig.insert(k, d == cd);
                        }
                        let Some(mut o) = self.objets.take(k) else {
                            continue;
                        };
                        if ck == "tapis2" && o.saut != Some(self.tick) {
                            o.saut = Some(self.tick);
                        } else {
                            fait.insert(o.id);
                        }
                        self.pose(o, nx, ny, d);
                        encore = true;
                        bouge = true;
                    }
                    Avis::Occupe => {}
                    Avis::Refus(r) => self.arret(&o, &r),
                }
            }
            for n in 0..self.machines.len() {
                let mut i = 0;
                while i < self.machines[n].1.sorties.len() {
                    let s = self.machines[n].1.sorties[i].clone();
                    if fait.contains(&s.o.id) {
                        i += 1;
                        continue;
                    }
                    let (nx, ny) = (s.x + DX[s.d as usize], s.y + DY[s.d as usize]);
                    match self.avis(nx, ny, s.d, Some(&s.o), true) {
                        Avis::Ok => {
                            self.machines[n].1.sorties.remove(i);
                            fait.insert(s.o.id);
                            self.pose(s.o, nx, ny, s.d);
                            encore = true;
                            bouge = true;
                        }
                        Avis::Occupe => i += 1,
                        Avis::Refus(r) => {
                            self.arret(&s.o, &r);
                            i += 1;
                        }
                    }
                }
            }
        }
        if self.bloque {
            return;
        }
        // 3. Une coulée monte par le sas de l'entrée.
        if self.tick % CADENCE == 1 && !self.objets.has(ke0) && self.lingots < self.max {
            let moule = self.cat.moule_ou_lingot(self.moule);
            self.ids += 1;
            let o = Piece {
                id: self.ids,
                f: forme::lire(&moule.code),
                m: self.metal.to_string(),
                pl: moule.id.clone(),
                x: e.x,
                y: e.y,
                dir: 0,
                saut: None,
            };
            self.objets.set(ke0, o);
            self.lingots += 1;
            bouge = true;
        }
        // 4. Les coulées du test sont toutes passées et la ligne est vide ? Ce qui attend encore sur une Empileuse est un
        // reste.
        let vide = self.objets.0.is_empty()
            && self
                .machines
                .iter()
                .all(|(_, m)| !m.pret && m.sorties.is_empty());
        if self.lingots >= self.max && vide {
            let mut restes = 0;
            for (_, m) in self.machines.iter_mut() {
                for q in [m.entree.take(), m.attente.take()].into_iter().flatten() {
                    restes += forme::nb_metal(&q.f);
                }
            }
            self.chute += restes;
            self.fini = true;
            return;
        }
        let charge = !self.objets.0.is_empty()
            || self
                .machines
                .iter()
                .any(|(_, m)| m.pret || !m.sorties.is_empty());
        self.calme = if bouge || !charge { 0 } else { self.calme + 1 };
        if self.calme > 12 {
            self.bloque = true;
            let tri = self
                .pl
                .plan
                .grille
                .iter()
                .any(|c| c.k == "aiguilleur2" && Mode::de(self.cat, c).r().tri);
            self.raison = Some(if tri {
                "La ligne n’avance plus : la boucle de l’aiguilleur qui trie est pleine. Allonge la boucle ou ralentis l’entrée.".into()
            } else {
                "La ligne n’avance plus : les pièces tournent en rond ou s’attendent.".into()
            });
        }
    }
}

/// Les mesures du plateau seul : cases, MW et coût de montage.
pub fn mesures_plan(cat: &CatalogueFaconneuse, plan: &PlanLigne) -> (u32, f64, u32) {
    let mut cout = 0;
    let mut mw = 0.0;
    for c in &plan.grille {
        if c.de.is_none() {
            if let Some(m) = cat.machine(&c.k) {
                cout += m.cout;
                mw += m.mw;
            }
        }
    }
    (plan.grille.len() as u32, (mw * 10.0).round() / 10.0, cout)
}

/// D1124 : le test d'un montage : les coulées du test, cycle par cycle, jusqu'à ce que la ligne se vide ou s'arrête.
/// `None` : une pièce ou un moule inconnus.
pub fn tester(cat: &CatalogueFaconneuse, montage: &MontageLigne) -> Option<MesuresLigne> {
    let mut s = Simulation::new(cat, montage)?;
    for _ in 0..6000 {
        if s.fini || s.bloque {
            break;
        }
        s.pas();
    }
    let (cases, mw, cout) = mesures_plan(cat, &montage.plan);
    let pieces = s.prod as usize * cat.cubes(&montage.piece);
    let total = pieces + s.chute;
    let mut produits = BTreeMap::new();
    if s.prod > 0 {
        produits.insert(montage.piece.clone(), s.prod);
    }
    Some(MesuresLigne {
        fini: s.fini,
        raison: s.raison,
        cycles: s.tick,
        coulees: s.lingots,
        produits,
        cubes_perdus: s.chute as u32,
        perte: if total > 0 {
            s.chute as f64 / total as f64
        } else {
            0.0
        },
        cases,
        mw,
        cout,
        energie: s.energie,
        brises: s.brises as u32,
    })
}

// ───────────────────────── Dans le jeu ─────────────────────────

/// D1124 : une ligne sauvegardée : son montage, et ce que son test a donné (la production le reprend).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LigneSauvee {
    pub montage: MontageLigne,
    pub mesures: MesuresLigne,
}

/// L'identifiant de la recette d'une ligne de la Façonneuse : `ligne:0` pour la première.
pub const PREFIXE: &str = "ligne:";

/// D339, D341 : une ligne tous les 10 niveaux (niveau 1 : une ligne), 11 au plus.
pub fn nb_lignes(niveau: u32) -> usize {
    (1 + niveau / 10).min(11) as usize
}

/// Le rang de la ligne d'une recette `ligne:N`.
pub fn numero(recette: &str) -> Option<usize> {
    recette.strip_prefix(PREFIXE)?.parse().ok()
}

/// La ligne sauvegardée d'une recette `ligne:N`.
pub fn ligne<'a>(etat: &'a crate::etat::EtatBase, recette: &str) -> Option<&'a LigneSauvee> {
    etat.lignes_faconneuse.get(numero(recette)?)?.as_ref()
}

/// Les débris d'un métal (D344, D359) : les cubes perdus, en kg. D1601 : un cube pèse 1 kg (une coulée en fait 16, D1148).
pub fn debris(metal: &str) -> String {
    format!("debris_{metal}")
}

/// Le lingot d'un métal, qu'une coulée prend (PROVISOIRE Q-K210 : une coulée de 16 cubes = un lingot).
pub fn lingot(metal: &str) -> String {
    format!("lingot_{metal}")
}

/// D1144 : la coulée d'un moule dans un métal, telle que la Fonderie la sort : le lingot (`lingot_fer`) ou une coulée de
/// forme (`coulee_disque_fer`). Une coulée fait toujours 16 cubes, 1 kg.
pub fn coulee(moule: &str, metal: &str) -> String {
    if moule == "lingot" {
        lingot(metal)
    } else {
        format!("coulee_{moule}_{metal}")
    }
}

/// Le moule et le métal d'une coulée (`lingot_fer` : lingot, fer ; `coulee_disque_cuivre` : disque, cuivre).
pub fn moule_et_metal(objet: &str) -> Option<(&str, &str)> {
    if let Some(metal) = objet.strip_prefix("lingot_") {
        return Some(("lingot", metal));
    }
    objet.strip_prefix("coulee_")?.rsplit_once('_')
}

/// D1124 : les coulées que prennent les lignes de la Façonneuse : celles des métaux de ses pièces ; D1144 : dans
/// n'importe quel moule.
pub fn lingot_accepte(d: &Donnees, objet: &str) -> bool {
    moule_et_metal(objet).is_some_and(|(moule, m)| {
        d.faconneuse_lignes.moule(moule).is_some()
            && d.faconneuse_lignes
                .piece
                .iter()
                .any(|p| p.metaux.iter().any(|x| x == m))
    })
}

/// D1144 (Preda, 16/12 : « la Fonderie doit me donner un moyen de sélectionner le type de forme qu'elle doit produire
/// en sortie (si lingot, disque, etc.) ») : pour chaque recette de lingot, une recette par autre moule (disque, carré,
/// étoile, moulin), et l'objet de sa coulée (le même poids que le lingot). D1785 : repris aux mêmes enseignes, au même prix.
pub fn deployer_coulees(d: &mut Donnees) {
    let moules: Vec<String> = d
        .faconneuse_lignes
        .moule
        .iter()
        .map(|m| m.id.clone())
        .filter(|m| m != "lingot")
        .collect();
    let bases: Vec<_> = d.production.fonderie.recettes.clone();
    let travaille = |cat: &CatalogueFaconneuse, metal: &str| {
        cat.piece
            .iter()
            .any(|p| p.metaux.iter().any(|m| m == metal))
    };
    // D1601 : pas la refonte (en lingots seulement) ; D1609 : l'alliage aussi, pour les pièces de structure.
    for r in bases.iter().filter(|r| r.id == r.sortie) {
        let Some(metal) = r.sortie.strip_prefix("lingot_") else {
            continue;
        };
        if !travaille(&d.faconneuse_lignes, metal) {
            continue;
        }
        let Some(fiche) = d.objet(&r.sortie).cloned() else {
            continue;
        };
        let reprises: Vec<_> = d
            .metropole
            .articles
            .iter()
            .filter(|a| a.objet == r.sortie && a.vente.is_some())
            .cloned()
            .collect();
        for moule in &moules {
            let id = coulee(moule, metal);
            d.metropole
                .articles
                .extend(reprises.iter().map(|a| crate::donnees::Article {
                    objet: id.clone(),
                    achat: None,
                    ..a.clone()
                }));
            d.production
                .fonderie
                .recettes
                .push(crate::donnees::RecetteFonderie {
                    id: id.clone(),
                    entree: r.entree.clone(),
                    sortie: id.clone(),
                    moule: Some(moule.clone()),
                    kg: r.kg,
                    dechets: r.dechets,
                });
            d.objets.objets.push(crate::donnees::FicheObjet {
                id,
                ..fiche.clone()
            });
        }
    }
}

/// D1124 : la recette que suit la Façonneuse pour une ligne sauvegardée : une coulée (un lingot) donne les pièces de la
/// ligne, et ses cubes perdus partent en débris.
pub fn recette(d: &Donnees, etat: &crate::etat::EtatBase, id: &str) -> Option<RecetteFaconneuse> {
    Some(recette_de(d, id, ligne(etat, id)?))
}

fn recette_de(d: &Donnees, id: &str, l: &LigneSauvee) -> RecetteFaconneuse {
    let m = &l.mesures;
    let coulees = f64::from(m.coulees.max(1));
    let pieces: u32 = m.produits.values().sum();
    let mut dechets = Vec::new();
    if m.cubes_perdus > 0 {
        dechets.push(crate::donnees::Ingredient {
            objet: debris(&l.montage.metal),
            quantite: f64::from(m.cubes_perdus) / coulees * kg_par_cube(d, &l.montage.metal),
        });
    }
    RecetteFaconneuse {
        id: id.to_string(),
        sortie: l.montage.piece.clone(),
        quantite: f64::from(pieces) / coulees,
        entrees: vec![crate::donnees::Ingredient {
            objet: coulee(&l.montage.moule, &l.montage.metal),
            quantite: 1.0,
        }],
        module: None,
        ligue: None,
        dechets,
        duree: None,
        niveau: None,
        rayon: None,
    }
}

/// D1601 : ce que pèse un cube : une coulée (un lingot de 16 kg) en fait `cubes_coulee`.
pub fn kg_par_cube(d: &Donnees, metal: &str) -> f64 {
    d.objet(&lingot(metal)).map_or(16.0, |o| o.poids_kg)
        / f64::from(d.faconneuse_lignes.cubes_coulee.max(1))
}

/// D356 : le temps d'une coulée, en secondes : `base_s` de la pièce × (1 + cases / 100) ÷ la vitesse du niveau (D1626),
/// pour chaque pièce qu'elle donne.
pub fn temps_coulee_s(d: &Donnees, etat: &crate::etat::EtatBase, l: &LigneSauvee) -> f64 {
    let base = d
        .faconneuse_lignes
        .piece(&l.montage.piece)
        .map_or(10.0, |p| p.base_s);
    let m = &l.mesures;
    let pieces = f64::from(m.produits.values().sum::<u32>()) / f64::from(m.coulees.max(1));
    let niveau = etat.niveau(crate::types::IdBatiment::Faconneuse);
    (base * (1.0 + f64::from(m.cases) / 100.0) / vitesse_niveau(d, niveau) * pieces).max(0.1)
}

/// D1626 : la vitesse d'une ligne du colon à ce niveau : 1 au niveau 1, + `par_niveau` à chaque niveau, comme les autres
/// ateliers (avant, D356 : une demi-part sur cent, qu'aucun colon ne voyait passer).
pub fn vitesse_niveau(d: &Donnees, niveau: u32) -> f64 {
    d.production
        .niveaux
        .debit(1.0, d.production.faconneuse.par_niveau, niveau.max(1))
}

/// D356 : ce que le niveau ôte au temps d'une coulée des lignes d'État (Capitale, Métropoles ; le colon : `vitesse_niveau`), 1 − (n − 1) / 200 jusqu'au niveau 50 (0,755). D1153 (Preda :
/// « adapte la Façonneuse pour qu'elle puisse fonctionner jusqu'au level 500 sans négatif ») : au-delà, le gain continue
/// en ralentissant, × √(50 / n) : 0,534 au niveau 100, 0,239 au niveau 500 ; jamais nul ni négatif.
pub fn facteur_niveau(niveau: u32) -> f64 {
    let n = f64::from(niveau.max(1));
    if n <= 50.0 {
        1.0 - (n - 1.0) / 200.0
    } else {
        (1.0 - 49.0 / 200.0) * (50.0 / n).sqrt()
    }
}

/// D1183 (Preda, 18/12, Q-K276 : « la consommation d'une ligne en CPU, en MW et en durée dépend de sa configuration
/// (nombre de machines, quantité à produire…) ») ; D1185 (Q-K281 : « le CPU et les MW sont utilisés pour chaque machine
/// qu'on utilise dans la config : une ligne peut coûter 5 CPU et 5 MW, et cela durant tout le temps de craft ») : le CPU
/// d'une ligne qui produit, la principale comme les autres : 1 par machine qui travaille. Les convoyeurs (tapis, pont,
/// tuyau) et la Poubelle ne comptent pas (PROVISOIRE, Q-K282). Ses MW sont ceux de toutes ses machines (son test), sa
/// durée celle de ses coulées (D356) fois la quantité commandée.
pub fn cpu_ligne(cat: &CatalogueFaconneuse, l: &LigneSauvee) -> u32 {
    machines_posees(&l.montage.plan)
        .iter()
        .filter(|(k, _)| compte_cpu(cat, k))
        .map(|(_, n)| n)
        .sum()
}

/// D1185 : une machine qui travaille (pas un convoyeur ni la Poubelle) prend 1 CPU.
pub fn compte_cpu(cat: &CatalogueFaconneuse, id: &str) -> bool {
    cat.machine
        .iter()
        .find(|m| m.id == id)
        .is_some_and(|m| m.famille != "tapis" && m.famille != "poubelle" && m.id != "tuyau")
}

/// D1185 : la ligne principale, si elle produit (une ligne sauvegardée, sa commande pas encore faite).
pub fn principale(etat: &crate::etat::EtatBase) -> Option<&LigneSauvee> {
    let f = &etat.faconneuse;
    let reste = etat.stock(&crate::etat::cle_commande(
        crate::types::IdBatiment::Faconneuse,
    ));
    if f.quantite.is_some() && reste <= 1e-9 {
        return None;
    }
    f.recette.as_deref().and_then(|r| ligne(etat, r))
}

/// D1183 : le compteur de ce qui reste à faire d'une ligne en parallèle (`ligne:N`).
pub fn cle_commande_ligne(recette: &str) -> String {
    format!(
        "{}:#commande:{recette}",
        crate::types::IdBatiment::Faconneuse.cle()
    )
}

/// D1183 : les lignes qui tournent en même temps que la principale, avec leur ligne sauvegardée ; celles dont la
/// commande est faite ne tournent plus.
pub fn paralleles(
    etat: &crate::etat::EtatBase,
) -> impl Iterator<Item = (&crate::etat::EtatRecette, &LigneSauvee)> {
    etat.faconneuse_paralleles.iter().filter_map(move |m| {
        let id = m.recette.as_deref()?;
        let l = ligne(etat, id)?;
        if m.quantite.is_some() && etat.stock(&cle_commande_ligne(id)) <= 1e-9 {
            return None;
        }
        Some((m, l))
    })
}

/// D1185 : le CPU de toutes les lignes qui produisent, la principale comprise.
pub fn cpu_lignes(d: &Donnees, etat: &crate::etat::EtatBase) -> u32 {
    let cat = &d.faconneuse_lignes;
    principale(etat).map_or(0, |l| cpu_ligne(cat, l))
        + paralleles(etat)
            .map(|(_, l)| cpu_ligne(cat, l))
            .sum::<u32>()
}

/// D1183 (Q-K211 : « la colonie peut passer dans le rouge, ce qui ralentit la fabrication et les autres bâtiments ») : la
/// part de leur rythme que tiennent les lignes avec le CPU laissé par les bâtiments (1 : assez ; moins : dans le rouge,
/// elles ralentissent et les robots de l'Excavation n'ont plus de CPU). D1185 : toutes les lignes, la principale comprise.
pub fn part_cpu(d: &Donnees, etat: &crate::etat::EtatBase) -> f64 {
    let besoin = cpu_lignes(d, etat);
    if besoin == 0 {
        return 1.0;
    }
    let libre = crate::bilan::cpu_total(d, etat).saturating_sub(crate::bilan::cpu_utilise(d, etat));
    (f64::from(libre) / f64::from(besoin)).min(1.0)
}

/// D1124 : la puissance des machines de la ligne que la Façonneuse fait tourner (aucune : 0). D1183 : et celle des
/// lignes qui tournent en même temps.
pub fn mw(etat: &crate::etat::EtatBase) -> f64 {
    mw_principale(etat) + paralleles(etat).map(|(_, l)| l.mesures.mw).sum::<f64>()
}

fn mw_principale(etat: &crate::etat::EtatBase) -> f64 {
    principale(etat).map_or(0.0, |l| l.mesures.mw)
}

/// D1124 : les machines que possède le colon, par sorte : le stock de départ (PROVISOIRE Q-K210 : celui du débutant pour
/// tous) et les machines rangées à l'Entrepôt (`machine_<sorte>`). La Poubelle n'en a pas besoin.
pub fn stock_machines(d: &Donnees, etat: &crate::etat::EtatBase) -> BTreeMap<String, u32> {
    let cat = &d.faconneuse_lignes;
    let depart = cat.stock.get("debutant");
    cat.machine
        .iter()
        .filter(|m| m.id != "poubelle")
        .map(|m| {
            let n = depart.and_then(|s| s.get(&m.id)).copied().unwrap_or(0)
                + etat.stock(&format!("machine_{}", m.id)).floor().max(0.0) as u32;
            (m.id.clone(), n)
        })
        .collect()
}

/// Les machines posées sur un plateau, par sorte (la seconde case d'une machine large ne compte pas).
pub fn machines_posees(plan: &PlanLigne) -> BTreeMap<String, u32> {
    let mut n = BTreeMap::new();
    for c in plan.grille.iter().filter(|c| c.de.is_none()) {
        *n.entry(c.k.clone()).or_insert(0) += 1;
    }
    n
}

/// D1148 : le moule du poste de coulée `i` de la Fonderie : celui qu'on y a choisi, sinon celui de l'entrée de la ligne `i`
/// sauvegardée, sinon le lingot.
pub fn moule_poste(etat: &crate::etat::EtatBase, i: usize) -> String {
    etat.moules_postes
        .get(i)
        .filter(|m| !m.is_empty())
        .cloned()
        .or_else(|| {
            etat.lignes_faconneuse
                .get(i)
                .and_then(|l| l.as_ref())
                .map(|l| l.montage.moule.clone())
        })
        .unwrap_or_else(|| "lingot".into())
}

/// D1148 : choisir le moule d'un poste de coulée (un par ligne possible de la Façonneuse, au plus 11) ; il faut avoir ce
/// moule.
pub fn choisir_moule_poste(
    d: &Donnees,
    etat: &mut crate::etat::EtatBase,
    poste: usize,
    moule: &str,
) -> Result<(), crate::actions::Refus> {
    if poste >= 11 || d.faconneuse_lignes.moule(moule).is_none() {
        return Err(crate::actions::Refus::DemandeInvalide);
    }
    if !moule_possede(etat, moule) {
        return Err(crate::actions::Refus::ObjetAbsent);
    }
    if etat.moules_postes.len() <= poste {
        etat.moules_postes.resize(poste + 1, String::new());
    }
    etat.moules_postes[poste] = moule.to_string();
    Ok(())
}

/// Le moule est-il au colon ? Le lingot, toujours ; les autres, rangés à l'Entrepôt (`moule_<forme>`, PROVISOIRE
/// Q-K210).
pub fn moule_possede(etat: &crate::etat::EtatBase, moule: &str) -> bool {
    moule == "lingot" || etat.stock(&format!("moule_{moule}")) >= 1.0
}

/// Les montages d'exemple de la maquette (`exemples.json`), avec leur identifiant. D1902 : lus une seule fois.
pub fn exemples() -> &'static [(String, MontageLigne)] {
    #[derive(Deserialize)]
    struct Ex {
        id: String,
        #[serde(flatten)]
        montage: MontageLigne,
    }
    static LUS: OnceLock<Vec<(String, MontageLigne)>> = OnceLock::new();
    LUS.get_or_init(|| {
        let liste: Vec<Ex> =
            serde_json::from_str(include_str!("exemples.json")).unwrap_or_default();
        liste.into_iter().map(|e| (e.id, e.montage)).collect()
    })
}

/// Celui-ci : le tuto « Barres · Gen. 1 » est `barres_g1` (D343).
pub fn exemple(id: &str) -> Option<MontageLigne> {
    exemple_lu(id).cloned()
}

fn exemple_lu(id: &str) -> Option<&'static MontageLigne> {
    exemples().iter().find(|(e, _)| e == id).map(|e| &e.1)
}

/// D1124 : sauvegarder le montage de la ligne `n` (D342) : il doit être conforme au test (12 coulées), avec les machines
/// que le colon possède (une machine posée sur une ligne ne sert pas aux autres, D349) et un moule qu'il a.
pub fn sauvegarder(
    d: &Donnees,
    etat: &mut crate::etat::EtatBase,
    n: usize,
    montage: &MontageLigne,
) -> Result<(), crate::actions::Refus> {
    use crate::actions::Refus;
    let niveau = etat.niveau(crate::types::IdBatiment::Faconneuse);
    if niveau == 0 || n >= nb_lignes(niveau) {
        return Err(Refus::DemandeInvalide);
    }
    let sauvee = valider(d, etat, montage, Some(n))?;
    if etat.lignes_faconneuse.len() <= n {
        etat.lignes_faconneuse.resize(n + 1, None);
    }
    etat.lignes_faconneuse[n] = Some(sauvee.clone());
    // D1610 : le carnet garde le dernier plan sauvegardé de chaque pièce.
    etat.plans_faconneuse.insert(montage.piece.clone(), sauvee);
    Ok(())
}

/// D1610 : mettre au carnet le plan d'une pièce, sans toucher aux lignes : celle qui produit garde le sien.
pub fn sauvegarder_plan(
    d: &Donnees,
    etat: &mut crate::etat::EtatBase,
    montage: &MontageLigne,
) -> Result<(), crate::actions::Refus> {
    if etat.niveau(crate::types::IdBatiment::Faconneuse) == 0 {
        return Err(crate::actions::Refus::DemandeInvalide);
    }
    let sauvee = valider(d, etat, montage, None)?;
    etat.plans_faconneuse.insert(montage.piece.clone(), sauvee);
    Ok(())
}

/// Le test d'un montage (12 coulées), sans regarder ce que le colon possède : il est conforme, ou refusé.
pub fn prototype(
    d: &Donnees,
    montage: &MontageLigne,
) -> Result<MesuresLigne, crate::actions::Refus> {
    use crate::actions::Refus;
    let cat = &d.faconneuse_lignes;
    let p = &montage.plan;
    if p.largeur <= 0 || p.hauteur <= 0 || p.largeur > 40 || p.hauteur > 40 || p.grille.len() > 600
    {
        return Err(Refus::DemandeInvalide);
    }
    let piece = cat.piece(&montage.piece).ok_or(Refus::RecetteInconnue)?;
    if !piece.metaux.contains(&montage.metal) || cat.moule(&montage.moule).is_none() {
        return Err(Refus::DemandeInvalide);
    }
    if p.grille.iter().any(|c| cat.machine(&c.k).is_none()) {
        return Err(Refus::DemandeInvalide);
    }
    let mesures = tester(cat, montage).ok_or(Refus::DemandeInvalide)?;
    if !mesures.conforme() {
        return Err(Refus::LigneNonConforme);
    }
    Ok(mesures)
}

/// Le montage passe le test (12 coulées), avec un moule et des machines du colon. Pour une ligne (`n`), les machines posées
/// sur les autres ne comptent pas (D349) ; pour le carnet, toutes celles du colon.
fn valider(
    d: &Donnees,
    etat: &crate::etat::EtatBase,
    montage: &MontageLigne,
    n: Option<usize>,
) -> Result<LigneSauvee, crate::actions::Refus> {
    use crate::actions::Refus;
    let p = &montage.plan;
    if !moule_possede(etat, &montage.moule) {
        return Err(Refus::ObjetAbsent);
    }
    let stock = stock_machines(d, etat);
    let mut posees = machines_posees(p);
    for (i, autre) in etat.lignes_faconneuse.iter().enumerate() {
        if n.is_none_or(|n| i == n) {
            continue;
        }
        if let Some(l) = autre {
            for (k, q) in machines_posees(&l.montage.plan) {
                *posees.entry(k).or_insert(0) += q;
            }
        }
    }
    for (k, q) in &posees {
        if k != "poubelle" && *q > stock.get(k).copied().unwrap_or(0) {
            return Err(Refus::MateriauxInsuffisants);
        }
    }
    let mesures = prototype(d, montage)?;
    Ok(LigneSauvee {
        montage: montage.clone(),
        mesures,
    })
}

/// D1610 : le plan du carnet pour cette pièce, dans ce métal.
fn plan_du_carnet(
    d: &Donnees,
    etat: &crate::etat::EtatBase,
    piece: &str,
    metal: &str,
) -> Result<LigneSauvee, crate::actions::Refus> {
    use crate::actions::Refus;
    let fiche = d
        .faconneuse_lignes
        .piece(piece)
        .ok_or(Refus::RecetteInconnue)?;
    if !fiche.metaux.iter().any(|m| m == metal) {
        return Err(Refus::DemandeInvalide);
    }
    let mut plan = etat
        .plans_faconneuse
        .get(piece)
        .cloned()
        .ok_or(Refus::PlanManquant)?;
    plan.montage.metal = metal.to_string();
    Ok(plan)
}

/// D1610 : ce que donne le plan du carnet pour une coulée.
pub fn recette_du_carnet(
    d: &Donnees,
    etat: &crate::etat::EtatBase,
    piece: &str,
    metal: &str,
) -> Option<RecetteFaconneuse> {
    let plan = plan_du_carnet(d, etat, piece, metal).ok()?;
    Some(recette_de(d, &format!("{piece}:{metal}"), &plan))
}

/// D1616 : ce que donne une coulée de chaque métal pour cette pièce, si la base sait la faire : le plan du carnet, sinon un
/// montage d'exemple dont elle a le moule et les machines.
pub fn fiches_piece(
    d: &Donnees,
    etat: &crate::etat::EtatBase,
    p: &PieceLigne,
) -> Vec<RecetteFaconneuse> {
    let plan = etat.plans_faconneuse.get(&p.id).cloned().or_else(|| {
        let stock = stock_machines(d, etat);
        p.chemin.iter().find_map(|c| {
            let montage = exemple_lu(&c.exemple)?;
            let machines = machines_posees(&montage.plan);
            let possible = montage.piece == p.id
                && moule_possede(etat, &montage.moule)
                && machines
                    .iter()
                    .all(|(k, n)| k == "poubelle" || stock.get(k).is_some_and(|s| s >= n));
            let mesures = possible.then(|| tester(&d.faconneuse_lignes, montage))??;
            mesures.conforme().then(|| LigneSauvee {
                montage: montage.clone(),
                mesures,
            })
        })
    });
    let Some(mut plan) = plan else {
        return Vec::new();
    };
    p.metaux
        .iter()
        .map(|metal| {
            plan.montage.metal = metal.clone();
            recette_de(d, &format!("{}:{metal}", p.id), &plan)
        })
        .collect()
}

/// Les rangs des lignes qui produisent.
fn en_marche(etat: &crate::etat::EtatBase) -> Vec<usize> {
    let principale = principale(etat)
        .and(etat.faconneuse.recette.as_deref())
        .and_then(numero);
    principale
        .into_iter()
        .chain(paralleles(etat).filter_map(|(m, _)| numero(m.recette.as_deref()?)))
        .collect()
}

/// D1613 : ce que les lignes ont promis : la pièce, ce qu'il en reste à faire. Les coulées des lignes parallèles sont prises au
/// lancement ; celles de la principale sont peut-être encore à venir.
pub fn promises(d: &Donnees, etat: &crate::etat::EtatBase) -> Vec<(RecetteFaconneuse, f64, bool)> {
    let mut liste = Vec::new();
    let reste = etat.stock(&crate::etat::cle_commande(
        crate::types::IdBatiment::Faconneuse,
    ));
    if let (Some(l), Some(id), Some(_)) = (
        principale(etat),
        etat.faconneuse.recette.as_deref(),
        etat.faconneuse.quantite,
    ) {
        if reste > 1e-9 {
            liste.push((recette_de(d, id, l), reste, true));
        }
    }
    for (m, l) in paralleles(etat) {
        let (Some(id), Some(_)) = (m.recette.as_deref(), m.quantite) else {
            continue;
        };
        let mut r = recette_de(d, id, l);
        r.entrees.clear();
        liste.push((r, etat.stock(&cle_commande_ligne(id)), true));
    }
    liste
}

/// D1610 : le plan, son moule et ses machines sont-ils au colon ?
pub fn plan_permis(
    d: &Donnees,
    etat: &crate::etat::EtatBase,
    piece: &str,
    metal: &str,
) -> Result<(), crate::actions::Refus> {
    use crate::actions::Refus;
    let plan = plan_du_carnet(d, etat, piece, metal)?;
    if !moule_possede(etat, &plan.montage.moule) {
        return Err(Refus::ObjetAbsent);
    }
    let stock = stock_machines(d, etat);
    let manque = machines_posees(&plan.montage.plan)
        .into_iter()
        .any(|(k, q)| k != "poubelle" && q > stock.get(&k).copied().unwrap_or(0));
    if manque {
        return Err(Refus::MachinesManquantes);
    }
    Ok(())
}

/// D1610 : relance une pièce du carnet : sur une ligne libre s'il y en a une, sinon à la place de la principale. Les coulées
/// viennent de l'Entrepôt ; les lignes au repos rendent leurs machines si le plan en a besoin.
pub fn lancer_du_carnet(
    d: &Donnees,
    etat: &mut crate::etat::EtatBase,
    piece: &str,
    metal: &str,
    quantite: u32,
    fait: f64,
    maintenant: i64,
) -> Result<(), crate::actions::Refus> {
    use crate::actions::{jouer_dans, Action, Refus};
    let batiment = crate::types::IdBatiment::Faconneuse;
    plan_permis(d, etat, piece, metal)?;
    let plan = plan_du_carnet(d, etat, piece, metal)?;
    let marche = en_marche(etat);
    let prise = |i: usize| etat.lignes_faconneuse.get(i).and_then(Option::as_ref);
    let n = (0..nb_lignes(etat.niveau(batiment)))
        .filter(|i| !marche.contains(i))
        .min_by_key(|&i| match prise(i) {
            Some(l) if l.montage.piece == piece => 0,
            None => 1,
            Some(_) => 2,
        })
        .or_else(|| etat.faconneuse.recette.as_deref().and_then(numero))
        .unwrap_or(0);
    // Les machines : celles des lignes qui produisent ne bougent pas.
    let stock = stock_machines(d, etat);
    let demandees = machines_posees(&plan.montage.plan);
    let sur = |i: usize, k: &str| {
        prise(i).map_or(0, |l| {
            machines_posees(&l.montage.plan)
                .get(k)
                .copied()
                .unwrap_or(0)
        })
    };
    let mut a_demonter = std::collections::BTreeSet::new();
    for (k, q) in demandees.iter().filter(|(k, _)| k.as_str() != "poubelle") {
        let possedees = stock.get(k).copied().unwrap_or(0);
        let occupees: u32 = marche.iter().filter(|&&i| i != n).map(|&i| sur(i, k)).sum();
        if q + occupees > possedees {
            return Err(Refus::MachinesManquantes);
        }
        let mut libres = possedees - occupees - q;
        for i in (0..etat.lignes_faconneuse.len()).filter(|i| *i != n && !marche.contains(i)) {
            let posees = sur(i, k);
            if posees > libres {
                a_demonter.insert(i);
            } else {
                libres -= posees;
            }
        }
    }
    for i in a_demonter {
        etat.lignes_faconneuse[i] = None;
    }
    if etat.lignes_faconneuse.len() <= n {
        etat.lignes_faconneuse.resize(n + 1, None);
    }
    etat.lignes_faconneuse[n] = Some(plan);
    let id = format!("{PREFIXE}{n}");
    let principale_libre =
        principale(etat).is_none() || etat.faconneuse.recette.as_deref() == Some(id.as_str());
    let action = if principale_libre {
        Action::ChoisirRecette {
            batiment,
            recette: Some(id.clone()),
            quantite: Some(quantite),
        }
    } else {
        Action::FaireTournerLigne {
            ligne: n as u8,
            marche: true,
            quantite: Some(quantite),
        }
    };
    jouer_dans(d, etat, &action, maintenant)?;
    if fait > 0.0 {
        let cle = if principale_libre {
            crate::etat::cle_commande(batiment)
        } else {
            cle_commande_ligne(&id)
        };
        etat.ajouter(&cle, -fait);
    }
    rendre_les_coulees(d, etat);
    charger_ligne(d, etat, &id);
    // Une coulée au moins, ou la fin d'une coulée entamée.
    let prete = coulees_a_passer(etat).iter().any(|(l, objet, reste)| {
        let dedans = etat.stock(&crate::etat::cle_dans(batiment, objet));
        *l == id && dedans >= reste.min(1.0) - 1e-9
    });
    if !prete {
        return Err(Refus::MateriauxInsuffisants);
    }
    Ok(())
}

/// Les coulées qu'il reste à passer sur chaque ligne qui produit : (la recette, sa coulée, combien).
fn coulees_a_passer(etat: &crate::etat::EtatBase) -> Vec<(String, String, f64)> {
    let batiment = crate::types::IdBatiment::Faconneuse;
    let compte = |id: &str, l: &LigneSauvee, quantite: Option<u32>, cle: &str| {
        let m = &l.mesures;
        let par = f64::from(m.produits.values().sum::<u32>()) / f64::from(m.coulees.max(1));
        let reste = match quantite {
            Some(_) => (etat.stock(cle) / par.max(1e-9)).max(0.0),
            None => f64::INFINITY,
        };
        (
            id.to_string(),
            coulee(&l.montage.moule, &l.montage.metal),
            reste,
        )
    };
    let f = &etat.faconneuse;
    principale(etat)
        .and_then(|l| {
            let id = f.recette.as_deref()?;
            Some(compte(
                id,
                l,
                f.quantite,
                &crate::etat::cle_commande(batiment),
            ))
        })
        .into_iter()
        .chain(paralleles(etat).filter_map(|(m, l)| {
            let id = m.recette.as_deref()?;
            Some(compte(id, l, m.quantite, &cle_commande_ligne(id)))
        }))
        .collect()
}

/// Les coulées chargées qu'aucune ligne ne prend plus reviennent à l'Entrepôt.
fn rendre_les_coulees(d: &Donnees, etat: &mut crate::etat::EtatBase) {
    let batiment = crate::types::IdBatiment::Faconneuse;
    let prises = coulees_a_passer(etat);
    let inutiles: Vec<String> = etat
        .entrepot
        .keys()
        .filter_map(|cle| crate::etat::objet_dans(batiment, cle).map(str::to_string))
        .filter(|o| lingot_accepte(d, o) && !prises.iter().any(|(_, c, _)| c == o))
        .collect();
    for objet in inutiles {
        crate::ateliers::rendre(etat, batiment, &objet);
    }
}

/// Les coulées que les lignes en marche prendront encore à l'Entrepôt : (la coulée, combien).
pub(crate) fn coulees_attendues(
    etat: &crate::etat::EtatBase,
) -> std::collections::BTreeMap<String, f64> {
    let batiment = crate::types::IdBatiment::Faconneuse;
    let mut attendues = std::collections::BTreeMap::new();
    for (_, objet, reste) in coulees_a_passer(etat) {
        if reste.is_finite() {
            *attendues.entry(objet).or_insert(0.0) += reste;
        }
    }
    for (objet, q) in &mut attendues {
        let dedans = etat.stock(&crate::etat::cle_dans(batiment, objet));
        *q = (*q - dedans).max(0.0);
    }
    attendues
}

/// Met à l'Entrée ce qui manque de coulées à cette ligne (et aux autres qui prennent les mêmes), autant qu'il y en a et
/// qu'il y tient. Deux lignes qui se partagent une coulée en prennent chacune une part : la fin d'une commande se contente
/// du reste.
fn charger_ligne(d: &Donnees, etat: &mut crate::etat::EtatBase, id: &str) {
    let batiment = crate::types::IdBatiment::Faconneuse;
    let lignes = coulees_a_passer(etat);
    let Some(objet) = lignes
        .iter()
        .find(|(l, _, _)| l == id)
        .map(|(_, c, _)| c.clone())
    else {
        return;
    };
    let voulues: f64 = lignes
        .iter()
        .filter(|(_, c, _)| *c == objet)
        .map(|(_, _, n)| n)
        .sum();
    let cle = crate::etat::cle_dans(batiment, &objet);
    let tient = (crate::stockage::place_kg(d, etat, batiment) / d.poids_kg(&objet).max(1e-9)
        + 1e-9)
        .floor();
    let manque = voulues - etat.stock(&cle);
    let mut q = (manque - 1e-9)
        .ceil()
        .min((etat.stock(&objet) + 1e-9).floor())
        .min(tient);
    if q < 1.0 && tient >= 1.0 && manque > 1e-6 && manque <= etat.stock(&objet) + 1e-9 {
        q = manque.min(etat.stock(&objet));
    }
    if q > 0.0 {
        etat.ajouter(&objet, -q);
        etat.ajouter(&cle, q);
    }
}

/// D1610 : une ligne qui produit n'a plus de coulée à l'Entrée.
pub fn a_vide(etat: &crate::etat::EtatBase) -> bool {
    let batiment = crate::types::IdBatiment::Faconneuse;
    coulees_a_passer(etat)
        .iter()
        .any(|(_, c, _)| etat.stock(&crate::etat::cle_dans(batiment, c)) <= 1e-6)
}

/// D1610, D1614 : remet des coulées à chaque commande qui n'en a plus ; avec le Bras chargeur, aussi aux lignes qui tournent
/// sans fin.
pub fn recharger(d: &Donnees, etat: &mut crate::etat::EtatBase, sans_fin: bool) {
    let batiment = crate::types::IdBatiment::Faconneuse;
    for (id, c, reste) in coulees_a_passer(etat) {
        if (sans_fin || reste.is_finite())
            && etat.stock(&crate::etat::cle_dans(batiment, &c)) <= 1e-6
        {
            charger_ligne(d, etat, &id);
        }
    }
}

/// D1614 : reste-t-il une ligne qui ne produit rien ?
pub fn ligne_libre(etat: &crate::etat::EtatBase) -> bool {
    en_marche(etat).len() < nb_lignes(etat.niveau(crate::types::IdBatiment::Faconneuse))
}

/// D1614 : arrête les lignes du carnet qui n'ont plus de coulées : (la pièce et son métal, ce qu'il en restait à faire).
pub fn ceder(d: &Donnees, etat: &mut crate::etat::EtatBase) -> Vec<(String, f64)> {
    let batiment = crate::types::IdBatiment::Faconneuse;
    let vides: Vec<String> = coulees_a_passer(etat)
        .into_iter()
        .filter(|(_, c, reste)| {
            reste.is_finite() && etat.stock(&crate::etat::cle_dans(batiment, c)) <= 1e-6
        })
        .map(|(id, _, _)| id)
        .collect();
    let mut rendues = Vec::new();
    for id in vides {
        let Some(l) = ligne(etat, &id) else { continue };
        let (piece, metal) = (l.montage.piece.clone(), l.montage.metal.clone());
        // Une ligne réglée à la main, hors du carnet, garde sa commande.
        if plan_du_carnet(d, etat, &piece, &metal).ok().as_ref() != Some(l) {
            continue;
        }
        let principale = etat.faconneuse.recette.as_deref() == Some(id.as_str());
        let cle = if principale {
            crate::etat::cle_commande(batiment)
        } else {
            cle_commande_ligne(&id)
        };
        rendues.push((format!("{piece}:{metal}"), etat.stock(&cle)));
        etat.entrepot.remove(&cle);
        if principale {
            etat.faconneuse.recette = None;
            etat.faconneuse.quantite = None;
        } else {
            etat.faconneuse_paralleles
                .retain(|m| m.recette.as_deref() != Some(id.as_str()));
        }
    }
    rendues
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D1153 : le facteur de niveau reste celui de D356 jusqu'au niveau 50, puis baisse encore sans jamais devenir nul
    /// ni négatif, jusqu'au niveau 500 de la Capitale.
    #[test]
    fn le_facteur_de_niveau_tient_jusqu_au_niveau_500() {
        assert!((facteur_niveau(1) - 1.0).abs() < 1e-12);
        assert!((facteur_niveau(21) - 0.9).abs() < 1e-12);
        assert!((facteur_niveau(50) - 0.755).abs() < 1e-12);
        assert!((facteur_niveau(51) - 0.755 * (50.0_f64 / 51.0).sqrt()).abs() < 1e-12);
        let mut avant = facteur_niveau(1);
        for n in 2..=500 {
            let f = facteur_niveau(n);
            assert!(f > 0.0 && f < avant, "niveau {n} : {f}");
            avant = f;
        }
        assert!((facteur_niveau(500) - 0.755 * 0.1_f64.sqrt()).abs() < 1e-12);
    }

    /// D1185 (Q-K281) : 1 CPU par machine qui travaille ; ni les convoyeurs (tapis, pont, tuyau) ni la Poubelle.
    #[test]
    fn le_cpu_d_une_ligne_compte_ses_machines() {
        let cat = catalogue();
        let cpu = |id: &str| {
            let montage = exemple(id).unwrap();
            let mesures = tester(&cat, &montage).unwrap();
            cpu_ligne(&cat, &LigneSauvee { montage, mesures })
        };
        assert_eq!(cpu("barres_g1"), 2);
        assert_eq!(cpu("vis_g1"), 6);
        assert_eq!(cpu("cables_bleus"), 4);
    }

    fn catalogue() -> CatalogueFaconneuse {
        toml::from_str(include_str!("../../../../donnees/faconneuse.toml"))
            .expect("faconneuse.toml")
    }

    #[derive(Deserialize)]
    struct Attendu {
        fini: bool,
        cycles: u32,
        produits: BTreeMap<String, u32>,
        perte: f64,
        cubes_perdus: u32,
        cases: u32,
        mw: f64,
    }

    #[derive(Deserialize)]
    struct Exemple {
        id: String,
        piece: String,
        moule: String,
        metal: String,
        plan: PlanLigne,
        attendu: Attendu,
    }

    /// D1124 : le moteur rejoue les 22 montages de la maquette v27 et retrouve ce qu'elle en tire
    /// (`outils/reference-v27.json`).
    #[test]
    fn les_montages_de_la_maquette_donnent_la_reference() {
        let cat = catalogue();
        let exemples: Vec<Exemple> =
            serde_json::from_str(include_str!("exemples.json")).expect("exemples.json");
        assert_eq!(exemples.len(), 22);
        let mut ecarts = Vec::new();
        for e in exemples {
            let montage = MontageLigne {
                plan: e.plan,
                piece: e.piece,
                moule: e.moule,
                metal: e.metal,
            };
            let m = tester(&cat, &montage).expect("pièce connue");
            let a = &e.attendu;
            let ok = m.fini == a.fini
                && m.cycles == a.cycles
                && m.produits == a.produits
                && (m.perte - a.perte).abs() < 1e-9
                && m.cubes_perdus == a.cubes_perdus
                && m.cases == a.cases
                && (m.mw - a.mw).abs() < 1e-9;
            if !ok {
                ecarts.push(format!(
                    "{} : fini {} cycles {} produits {:?} perte {} perdus {} cases {} mw {} ({:?}) ; attendu fini {} cycles {} produits {:?} perte {} perdus {} cases {} mw {}",
                    e.id, m.fini, m.cycles, m.produits, m.perte, m.cubes_perdus, m.cases, m.mw, m.raison,
                    a.fini, a.cycles, a.produits, a.perte, a.cubes_perdus, a.cases, a.mw
                ));
            }
        }
        assert!(ecarts.is_empty(), "{}", ecarts.join("\n"));
    }

    /// D1144 : la Fonderie coule dans le moule choisi, si le colon l'a ; la ligne prend la coulée de son moule.
    #[test]
    fn la_fonderie_coule_dans_le_moule_choisi() {
        use crate::actions::{jouer, Action, Refus};
        use crate::etat::{EtatBase, TUTO_LIBRE};
        use crate::types::IdBatiment;
        let d = crate::donnees::donnees();
        // 3 métaux (fer, cuivre, D1609 alliage) × 4 autres moules = 12 recettes de plus, chacune avec son objet.
        let f = &d.production.fonderie.recettes;
        assert_eq!(f.iter().filter(|r| r.moule.is_some()).count(), 12);
        assert!(f
            .iter()
            .any(|r| r.id == "coulee_disque_fer" && r.entree == "ferrite"));
        assert!(d
            .objet("coulee_moulin_cuivre")
            .is_some_and(|o| !o.vrac && o.poids_kg == 16.0));
        assert_eq!(coulee("lingot", "fer"), "lingot_fer");
        assert_eq!(
            moule_et_metal("coulee_etoile_cuivre"),
            Some(("etoile", "cuivre"))
        );
        assert!(lingot_accepte(d, "coulee_disque_fer") && lingot_accepte(d, "lingot_cuivre"));
        assert!(!lingot_accepte(d, "coulee_ovale_fer"));
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = TUTO_LIBRE;
        let choisir = |recette: &str| Action::ChoisirRecette {
            batiment: IdBatiment::Fonderie,
            recette: Some(recette.into()),
            quantite: Some(5),
        };
        assert_eq!(
            jouer(&mut etat, &choisir("coulee_disque_fer"), 0),
            Err(Refus::ObjetAbsent)
        );
        jouer(&mut etat, &choisir("lingot_fer"), 0).unwrap();
        etat.ajouter("moule_disque", 1.0);
        jouer(&mut etat, &choisir("coulee_disque_fer"), 0).unwrap();
        assert_eq!(etat.fonderie.recette.as_deref(), Some("coulee_disque_fer"));
        // D1148 : le moule d'un poste ; sans choix, le lingot.
        let poste = |p: u8, m: &str| Action::ChoisirMoulePoste {
            poste: p,
            moule: m.into(),
        };
        assert_eq!(moule_poste(&etat, 2), "lingot");
        assert_eq!(
            jouer(&mut etat, &poste(2, "etoile"), 0),
            Err(Refus::ObjetAbsent)
        );
        assert_eq!(
            jouer(&mut etat, &poste(2, "ovale"), 0),
            Err(Refus::DemandeInvalide)
        );
        jouer(&mut etat, &poste(2, "disque"), 0).unwrap();
        assert_eq!(moule_poste(&etat, 2), "disque");
        assert_eq!(moule_poste(&etat, 0), "lingot");
    }

    /// D1124 : la ligne du tuto se sauvegarde avec les machines du débutant, puis produit : une coulée (un lingot de fer)
    /// donne deux barres et un demi-lingot de débris, et la Façonneuse tire les MW de ses machines.
    #[test]
    fn une_ligne_sauvegardee_produit() {
        use crate::etat::{cle_dans, EtatBase, TUTO_LIBRE};
        use crate::types::IdBatiment;
        let d = crate::donnees::donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = TUTO_LIBRE;
        if !etat.installes.contains(&IdBatiment::Faconneuse) {
            etat.installes.push(IdBatiment::Faconneuse);
        }
        if let Some(b) = etat.batiments.get_mut(&IdBatiment::Faconneuse) {
            b.niveau = b.niveau.max(1);
        }
        let barres = exemple("barres_g1").expect("exemple du tuto");
        // Une ligne de trop : le niveau 1 n'en a qu'une.
        assert_eq!(
            sauvegarder(d, &mut etat, 1, &barres),
            Err(crate::actions::Refus::DemandeInvalide)
        );
        // Sans sortie : pas conforme.
        let mut vide = barres.clone();
        vide.plan.grille.clear();
        assert_eq!(
            sauvegarder(d, &mut etat, 0, &vide),
            Err(crate::actions::Refus::LigneNonConforme)
        );
        // Une machine que le débutant n'a pas.
        let mut riche = barres.clone();
        riche.plan.grille[0].k = "coupeuse2".into();
        assert_eq!(
            sauvegarder(d, &mut etat, 0, &riche),
            Err(crate::actions::Refus::MateriauxInsuffisants)
        );
        sauvegarder(d, &mut etat, 0, &barres).expect("la ligne du tuto");
        let r = recette(d, &etat, "ligne:0").expect("la recette de la ligne");
        assert_eq!(r.sortie, "barre");
        assert!((r.quantite - 2.0).abs() < 1e-9, "{}", r.quantite);
        // D1601 : les débris se pèsent : huit cubes d'un kilo.
        assert!((r.dechets[0].quantite - 8.0).abs() < 1e-9);
        crate::actions::jouer(
            &mut etat,
            &crate::actions::Action::ChoisirRecette {
                batiment: IdBatiment::Faconneuse,
                recette: Some("ligne:0".into()),
                quantite: None,
            },
            0,
        )
        .expect("produire avec la ligne");
        etat.ajouter(&cle_dans(IdBatiment::Faconneuse, "lingot_fer"), 100.0);
        let bilan = crate::bilan::calculer_avec(d, &etat);
        let m = &bilan.machines[&IdBatiment::Faconneuse];
        // 21 s par coulée au niveau 1 (2 barres × 10 s × 1,05) : 171 coulées par heure.
        assert!(
            (m.capacite_h - 3600.0 / 21.0).abs() < 1e-6,
            "{}",
            m.capacite_h
        );
        let mw = etat.lignes_faconneuse[0].as_ref().unwrap().mesures.mw;
        assert!(
            (bilan.consommation_mw[&IdBatiment::Faconneuse]
                - crate::bilan::consommation_batiment_mw(d, IdBatiment::Faconneuse, 1)
                - mw)
                .abs()
                < 1e-9
        );
        // Une fois chaude, deux barres et un demi-lingot de débris par lingot.
        crate::temps::avancer(&mut etat, 3 * 3600);
        let avant = (
            etat.stock(&cle_dans(IdBatiment::Faconneuse, "lingot_fer")),
            etat.stock(&cle_dans(IdBatiment::Faconneuse, "barre")),
            etat.stock(&cle_dans(IdBatiment::Faconneuse, "debris_fer")),
        );
        crate::temps::avancer(&mut etat, 3 * 3600 + 60);
        let pris = avant.0 - etat.stock(&cle_dans(IdBatiment::Faconneuse, "lingot_fer"));
        if pris > 1e-6 {
            let barres = etat.stock(&cle_dans(IdBatiment::Faconneuse, "barre")) - avant.1;
            let debris = etat.stock(&cle_dans(IdBatiment::Faconneuse, "debris_fer")) - avant.2;
            assert!((debris / pris - 8.0).abs() < 1e-6, "{debris} / {pris}");
            assert!(barres / pris <= 2.0 + 1e-6, "{barres} / {pris}");
        }
    }

    /// Une ligne qui ne donne sur rien s'arrête dès la vérification, avec sa raison.
    #[test]
    fn un_montage_vide_s_arrete() {
        let cat = catalogue();
        let montage = MontageLigne {
            plan: PlanLigne {
                largeur: 15,
                hauteur: 14,
                entree: EntreeLigne { x: 0, y: 7, d: 0 },
                sortie: PointLigne { x: 14, y: 7 },
                grille: Vec::new(),
            },
            piece: "barre".into(),
            moule: "lingot".into(),
            metal: "fer".into(),
        };
        let m = tester(&cat, &montage).unwrap();
        assert!(!m.fini && !m.conforme());
        assert!(m.raison.unwrap().contains("ne donne sur rien"));
    }
}
