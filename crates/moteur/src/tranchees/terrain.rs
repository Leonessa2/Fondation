//! Le terrain : des tuiles hexagonales que l'on creuse une ou deux à la fois autour de la colonie. Six tranchées en partent ;
//! elles se rejoignent, se percent, et font un labyrinthe. La jumelle de `defense/js/terrain.js`.

use std::cell::OnceCell;
use std::sync::OnceLock;

use super::calcul::{atan2, cos, dix, hypot, racine10, sin, Alea, PI};

pub const P: f64 = 3.95;
pub const RAYON: i32 = 54;
pub const GX: i32 = 2 * RAYON + 1;
pub const NB: usize = (GX * GX) as usize;
pub const ROUTE: f64 = 0.90;
/// Le bord du dehors de l'anneau.
pub const DOUVE_A: f64 = 7.75;
pub const BASE_X: f64 = 0.0;
pub const BASE_Z: f64 = 1.0;
pub const BASE_R: f64 = 5.04;
pub const DOME: f64 = 6.95;
pub const H: f64 = P / 2.0;
const AX: [(i32, i32); 6] = [(1, 0), (0, 1), (-1, 1), (-1, 0), (0, -1), (1, -1)];
/// L'ennemi garde toujours au moins ce nombre d'arrivées : on peut en raccorder, jamais tout fermer.
pub const AXES: usize = 3;
/// L'ennemi se montre à tant de tuiles d'un front.
pub const LARGE: i32 = 6;
/// Pas plus de vingt-quatre du même piège.
pub const MAX_PIEGE: usize = 24;

fn num(q: i32, r: i32) -> i32 {
    if q.abs().max(r.abs()).max((q + r).abs()) > RAYON {
        -1
    } else {
        (r + RAYON) * GX + q + RAYON
    }
}
fn qr(c: usize) -> (i32, i32) {
    (c as i32 % GX - RAYON, c as i32 / GX - RAYON)
}
pub fn valide(c: usize) -> bool {
    let (q, r) = qr(c);
    c < NB && num(q, r) == c as i32
}
/// À combien de tuiles de la colonie est une case.
pub fn anneau(c: usize) -> i32 {
    let (q, r) = qr(c);
    q.abs().max(r.abs()).max((q + r).abs())
}
fn dz() -> f64 {
    P * 3f64.sqrt() / 2.0
}
pub fn mil(c: usize) -> (f64, f64) {
    let (q, r) = qr(c);
    (
        BASE_X + P * (q as f64 + r as f64 / 2.0),
        BASE_Z + dz() * r as f64,
    )
}
pub fn cel(x: f64, z: f64) -> i32 {
    use super::calcul::rond;
    let r = (z - BASE_Z) / dz();
    let q = (x - BASE_X) / P - r / 2.0;
    let s = -q - r;
    let (mut a, mut b, c) = (rond(q), rond(r), rond(s));
    let (dq, dr, ds) = ((a - q).abs(), (b - r).abs(), (c - s).abs());
    if dq > dr && dq > ds {
        a = -b - c;
    } else if dr > ds {
        b = -a - c;
    }
    num(a as i32, b as i32)
}

struct Fixe {
    vois: Vec<i32>,
    /// Ce que chaque case a de particulier : 1 un rocher, 2 la colonie, 3 hors du terrain, 4 l'anneau, 5 la terre pleine.
    sol: Vec<u8>,
    dir: [(f64, f64); 6],
    norm: [(f64, f64); 6],
    paires: Vec<Vec<Trait>>,
    place: Vec<Option<(f64, f64)>>,
    douves: Vec<usize>,
    portes: [usize; 6],
}
/// Le milieu d'une tranchée entre deux côtés : une droite (son sens), ou un arc (son centre et son rayon).
#[derive(Debug, Clone, Copy)]
enum Trait {
    Droit(f64, f64),
    Arc(f64, f64, f64),
}
fn cote(a: usize, b: usize) -> usize {
    let d = a.abs_diff(b) % 6;
    d.min(6 - d)
}
fn rond_de(dir: &[(f64, f64); 6], a: usize, b: usize) -> (f64, f64, f64) {
    let (x, z) = (dir[a].0 + dir[b].0, dir[a].1 + dir[b].1);
    let k = H / (1.0 + dir[a].0 * dir[b].0 + dir[a].1 * dir[b].1);
    (
        x * k,
        z * k,
        hypot(x * k - dir[a].0 * H, z * k - dir[a].1 * H),
    )
}
fn tire(a: i32, b: i32) -> f64 {
    let hors = |t: i32, n: u32| ((t as u32) >> n) as i32;
    let n = a as i64 * 374761393 + b as i64 * 668265263 + 97;
    let mut t = (n as i32).wrapping_mul(0x5bd1e995);
    t = (t ^ hors(t, 15)).wrapping_mul(1274126177);
    ((t ^ hors(t, 13)) as u32) as f64 / 4294967296.0
}
fn loin_de(paires: &[Trait], u: f64, v: f64) -> f64 {
    let mut d = 9f64;
    for p in paires {
        d = d.min(match *p {
            Trait::Droit(a, b) => (u * b - v * a).abs(),
            Trait::Arc(x, z, r) => (hypot(u - x, v - z) - r).abs(),
        });
    }
    d
}
fn fixe() -> &'static Fixe {
    static F: OnceLock<Fixe> = OnceLock::new();
    F.get_or_init(|| {
        let dir: [(f64, f64); 6] =
            std::array::from_fn(|k| (cos(k as f64 * PI / 3.0), sin(k as f64 * PI / 3.0)));
        let norm: [(f64, f64); 6] = std::array::from_fn(|k| {
            (
                cos((k as f64 + 0.5) * PI / 3.0),
                sin((k as f64 + 0.5) * PI / 3.0),
            )
        });
        let mut vois = vec![-1; NB * 6];
        let mut sol = vec![0u8; NB];
        let mut douves = Vec::new();
        for c in 0..NB {
            if !valide(c) {
                sol[c] = 3;
                continue;
            }
            let (q, r) = qr(c);
            for d in 0..6 {
                vois[c * 6 + d] = num(q + AX[d].0, r + AX[d].1);
            }
            sol[c] = match anneau(c) {
                0 | 1 => 2,
                2 => {
                    douves.push(c);
                    4
                }
                _ => 0,
            };
        }
        // Les rochers : toujours les mêmes, par petits amas ; jamais près de la colonie, ni sur les six lignes droites.
        let mut met = |q: i32, r: i32| {
            let c = num(q, r);
            if c >= 0 && anneau(c as usize) > 4 && q != 0 && r != 0 && q + r != 0 {
                sol[c as usize] = 1;
            }
        };
        for c in 0..NB {
            if !valide(c) {
                continue;
            }
            let (q, r) = qr(c);
            if tire(q, r) > 0.018 {
                continue;
            }
            met(q, r);
            for (k, a) in AX.iter().enumerate() {
                let k = k as i32;
                if tire(q * 7 + k, r * 5 - k) < 0.30 {
                    met(q + a.0, r + a.1);
                }
            }
        }
        let portes = std::array::from_fn(|k| num(AX[k].0 * 3, AX[k].1 * 3) as usize);
        for (c, s) in sol.iter_mut().enumerate() {
            if *s != 3 && anneau(c) == 3 {
                *s = if portes.contains(&c) { 0 } else { 5 };
            }
        }
        let paires: Vec<Vec<Trait>> = (0..64usize)
            .map(|m| {
                let mut r = Vec::new();
                for a in 0..6 {
                    for b in a + 1..6 {
                        if (m >> a) & 1 == 1 && (m >> b) & 1 == 1 {
                            r.push(if cote(a, b) == 3 {
                                Trait::Droit(dir[a].0, dir[a].1)
                            } else {
                                let (x, z, q) = rond_de(&dir, a, b);
                                Trait::Arc(x, z, q)
                            });
                        }
                    }
                }
                r
            })
            .collect();
        let bordure = |u: f64, v: f64| {
            let mut b = 9f64;
            for d in &dir {
                b = b.min(H - u * d.0 - v * d.1);
            }
            b
        };
        let mille = |v: f64| super::calcul::rond(v * 1000.0) / 1000.0;
        let place = (0..64usize)
            .map(|m| {
                let (mut b, mut s) = ((0.0, 0.0), -9f64);
                for i in 0..48 {
                    let mut l = 0.4;
                    while l < 2.0 {
                        let a = i as f64 * PI / 24.0;
                        let (u, v) = (cos(a) * l, sin(a) * l);
                        let n =
                            (loin_de(&paires[m], u, v) - ROUTE - 0.60).min(bordure(u, v) - 0.40);
                        if n > s + 1e-6 {
                            s = n;
                            b = (u, v);
                        }
                        l += 0.06;
                    }
                }
                // Un carrefour trop large n'a plus de bord où monter une tourelle.
                (s >= -0.42).then(|| (mille(b.0), mille(b.1)))
            })
            .collect();
        Fixe {
            vois,
            sol,
            dir,
            norm,
            paires,
            place,
            douves,
            portes,
        }
    })
}
pub fn voisine(c: usize, d: usize) -> i32 {
    fixe().vois[c * 6 + d]
}
pub fn dir(k: usize) -> (f64, f64) {
    fixe().dir[k]
}
pub fn portes() -> [usize; 6] {
    fixe().portes
}
/// À quelle distance du milieu passe l'hexagone arrondi qui contient le point (x, z), compté depuis la colonie.
pub fn hexa(x: f64, z: f64) -> f64 {
    let (mut s, mut m) = (0.0, 0f64);
    for (a, b) in fixe().norm {
        let d = x * a + z * b;
        if d > 0.0 {
            s += dix(d);
            m = m.max(d);
        }
    }
    racine10(s, m * 1.2)
}
/// Un carrefour : plus d'un passage dans la tuile.
fn carrefour(m: u8) -> bool {
    fixe().paires[m as usize].len() > 1
}

/// Ce qui occupe une tuile en plus de sa tranchée.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Ouvrage {
    #[default]
    Rien,
    Poste,
    Depot,
    Bunker,
}
impl Ouvrage {
    pub fn nom(self) -> &'static str {
        match self {
            Ouvrage::Rien => "",
            Ouvrage::Poste => "poste",
            Ouvrage::Depot => "depot",
            Ouvrage::Bunker => "bunker",
        }
    }
    pub fn lu(s: &str) -> Option<Self> {
        Some(match s {
            "" => Ouvrage::Rien,
            "poste" => Ouvrage::Poste,
            "depot" => Ouvrage::Depot,
            "bunker" => Ouvrage::Bunker,
            _ => return None,
        })
    }
}

/// Les dix-huit pièges, dans l'ordre de l'écran.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Sorte {
    Goudron,
    Pics,
    Feu,
    Gel,
    Acide,
    Catapulte,
    Machoires,
    Baril,
    Leurre,
    Barricade,
    Belier,
    Broyeur,
    Cloture,
    Dards,
    Spores,
    Pilon,
    Fleau,
    Laser,
}
use Sorte::*;
pub const SORTES: [(Sorte, &str); 18] = [
    (Goudron, "goudron"),
    (Pics, "pics"),
    (Feu, "feu"),
    (Gel, "gel"),
    (Acide, "acide"),
    (Catapulte, "catapulte"),
    (Machoires, "machoires"),
    (Baril, "baril"),
    (Leurre, "leurre"),
    (Barricade, "barricade"),
    (Belier, "belier"),
    (Broyeur, "broyeur"),
    (Cloture, "cloture"),
    (Dards, "dards"),
    (Spores, "spores"),
    (Pilon, "pilon"),
    (Fleau, "fleau"),
    (Laser, "laser"),
];
impl Sorte {
    pub fn lue(s: &str) -> Option<Self> {
        SORTES.iter().find(|q| q.1 == s).map(|q| q.0)
    }
    pub fn nom(self) -> &'static str {
        SORTES[self as usize].1
    }
    /// Où il se monte : au fond, dans une paroi, ou au-dessus.
    pub fn lieu(self) -> Lieu {
        match self {
            Belier | Broyeur | Cloture | Dards | Spores => Lieu::Paroi,
            Pilon | Fleau | Laser => Lieu::Haut,
            _ => Lieu::Fond,
        }
    }
}
/// Un piège et sa génération (1 à 3). « pics », « pics2 », « pics3 ».
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Piege {
    pub k: Sorte,
    pub n: u8,
}
impl Piege {
    pub fn lu(s: &str) -> Option<Self> {
        let (nom, n) = match s.as_bytes().last() {
            Some(b'2') => (&s[..s.len() - 1], 2),
            Some(b'3') => (&s[..s.len() - 1], 3),
            _ => (s, 1),
        };
        let k = SORTES.iter().find(|q| q.1 == nom)?.0;
        (n == 1 || k != Barricade).then_some(Piege { k, n })
    }
    pub fn cle(self) -> String {
        if self.n > 1 {
            format!("{}{}", self.k.nom(), self.n)
        } else {
            self.k.nom().to_string()
        }
    }
}
/// Les quatre places d'une tuile : le fond, la paroi en face de la tourelle, l'autre paroi, au-dessus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Lieu {
    Fond,
    Paroi,
    Autre,
    Haut,
}
pub const LIEUX: [(Lieu, &str); 4] = [
    (Lieu::Fond, "f"),
    (Lieu::Paroi, "p"),
    (Lieu::Autre, "g"),
    (Lieu::Haut, "h"),
];
impl Lieu {
    pub fn nom(self) -> &'static str {
        LIEUX[self as usize].1
    }
    pub fn lu(s: &str) -> Option<Self> {
        LIEUX.iter().find(|l| l.1 == s).map(|l| l.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Tuile {
    /// Les côtés ouverts, un bit chacun ; 0 : pas de tranchée.
    pub m: u8,
    pub o: Ouvrage,
    /// Dans l'ordre de `LIEUX`.
    pub pieges: [Option<Piege>; 4],
}
impl Tuile {
    pub fn neuve(m: u8, o: Ouvrage) -> Self {
        Tuile {
            m,
            o,
            ..Default::default()
        }
    }
    /// L'emplacement de tourelle : au bord de la tranchée, là où il reste le plus de place.
    pub fn tourelle(&self) -> Option<(f64, f64)> {
        match self.o {
            Ouvrage::Depot | Ouvrage::Bunker => None,
            _ if self.m == 0 => Some((0.0, 0.0)),
            _ => fixe().place[self.m as usize],
        }
    }
    pub fn a(&self, l: Lieu) -> Option<Piege> {
        self.pieges[l as usize]
    }
    fn fermee(&self) -> bool {
        self.a(Lieu::Fond).is_some_and(|p| p.k == Barricade)
    }
    fn ouverte(&self, k: usize) -> bool {
        (self.m >> k) & 1 == 1
    }
    /// Une tranchée simple, d'un côté à un autre ; sinon c'est un carrefour.
    pub fn simple(&self) -> bool {
        self.m != 0 && fixe().paires[self.m as usize].len() == 1
    }
    /// Deux parois où fixer un piège, sauf un virage trop serré.
    pub fn deux(&self) -> bool {
        self.simple()
            && match fixe().paires[self.m as usize][0] {
                Trait::Droit(..) => true,
                Trait::Arc(_, _, r) => r >= H * 1.1,
            }
    }
}

const fn v(l: &[u8]) -> u8 {
    let (mut m, mut i) = (0, 0);
    while i < l.len() {
        m |= 1 << l[i];
        i += 1;
    }
    m
}
/// Une pièce : une ou deux tuiles. Chaque tuile : (q, r, côtés ouverts, ouvrage). poids : au tirage. lot : tant de fois la même.
pub struct Piece {
    pub id: &'static str,
    pub tuiles: &'static [(i32, i32, u8, Ouvrage)],
    pub poids: f64,
    pub lot: u32,
}
const fn piece(
    id: &'static str,
    tuiles: &'static [(i32, i32, u8, Ouvrage)],
    poids: f64,
    lot: u32,
) -> Piece {
    Piece {
        id,
        tuiles,
        poids,
        lot,
    }
}
use Ouvrage::{Bunker, Depot, Poste, Rien};
pub const PIECES: [Piece; 14] = [
    piece("droite", &[(0, 0, v(&[0, 3]), Rien)], 6.0, 20),
    piece(
        "longue",
        &[(0, 0, v(&[0, 3]), Rien), (1, 0, v(&[0, 3]), Rien)],
        5.0,
        14,
    ),
    piece("virage", &[(0, 0, v(&[3, 1]), Rien)], 7.0, 12),
    piece(
        "lacet",
        &[(0, 0, v(&[3, 1]), Rien), (0, 1, v(&[4, 0]), Rien)],
        6.0,
        10,
    ),
    piece("epingle", &[(0, 0, v(&[3, 2]), Rien)], 5.0, 5),
    piece(
        "boucle",
        &[(0, 0, v(&[3, 1]), Rien), (0, 1, v(&[4, 2]), Rien)],
        6.0,
        8,
    ),
    piece(
        "zigzag",
        &[(0, 0, v(&[3, 2]), Rien), (-1, 1, v(&[5, 0]), Rien)],
        5.0,
        8,
    ),
    piece("fourche", &[(0, 0, v(&[3, 1, 5]), Rien)], 5.0, 4),
    piece("branche", &[(0, 0, v(&[0, 3, 1]), Rien)], 5.0, 4),
    piece("croix", &[(0, 0, v(&[0, 3, 1, 4]), Rien)], 4.0, 3),
    piece("poste", &[(0, 0, 0, Poste)], 3.0, 3),
    piece(
        "garde",
        &[(0, 0, v(&[3, 1]), Rien), (1, -1, 0, Poste)],
        3.0,
        3,
    ),
    piece("depot", &[(0, 0, 0, Depot)], 3.0, 1),
    piece("bunker", &[(0, 0, 0, Bunker)], 0.0, 1),
];
/// Les pièces qui vont droit, et celles qui tournent : la main garde toujours une de chaque.
pub const DROITES: [&str; 2] = ["longue", "droite"];
pub const COURBES: [&str; 5] = ["virage", "lacet", "boucle", "zigzag", "epingle"];
pub fn piece_de(id: &str) -> Option<&'static Piece> {
    PIECES.iter().find(|p| p.id == id)
}
/// Une tuile de pièce : (q, r, côtés, ouvrage).
pub type Tournee = Vec<(i32, i32, u8, Ouvrage)>;
/// La pièce tournée de r sixièmes de tour.
pub fn tournee(p: &Piece, r: u8) -> Tournee {
    p.tuiles
        .iter()
        .map(|&(mut q, mut s, mut m, o)| {
            for _ in 0..r {
                (q, s) = (-s, q + s);
                m = ((m << 1) | (m >> 5)) & 63;
            }
            (q, s, m, o)
        })
        .collect()
}

/// Ce que deviendrait le terrain si l'on posait une pièce : ses tuiles, et celles qu'elle perce.
#[derive(Debug, Clone)]
pub struct Plan {
    pub neuf: Vec<(usize, Tuile)>,
    pub perce: Vec<(usize, u8)>,
    pub suit: u32,
    pub liens: u32,
}
/// Un bout de tranchée ouvert sur la terre.
#[derive(Debug, Clone, Copy)]
pub struct Bout {
    pub c: usize,
    pub k: usize,
    pub v: i32,
    pub x: f64,
    pub z: f64,
}
/// Pour chaque tuile de tranchée, sa distance à l'anneau et le côté qui y mène.
#[derive(Debug, Clone)]
pub struct Champ {
    pub d: Vec<f64>,
    pub v: Vec<i8>,
}
#[derive(Debug, Default)]
pub struct Terrain {
    pub d: Vec<Option<Tuile>>,
    /// Ce qui est tombé sur chaque tuile : l'Essaim évite un peu là où il est mort.
    pub m: Vec<f32>,
    /// Ce que chaque case a de particulier, comme [`Fixe::sol`] ; 6 : D2089, la mine d'une ligne de l'Excavation.
    sol: Vec<u8>,
    dehors: OnceCell<Vec<bool>>,
    bouts: OnceCell<Vec<Bout>>,
    champ: OnceCell<Champ>,
}
impl Clone for Terrain {
    fn clone(&self) -> Self {
        Terrain {
            d: self.d.clone(),
            m: self.m.clone(),
            sol: self.sol.clone(),
            ..Default::default()
        }
    }
}
impl Terrain {
    /// Le terrain tel qu'une colonie le trouve : six tranchées de départ.
    pub fn neuf() -> Self {
        let mut t = Self::vide();
        let droite = piece_de("droite").unwrap();
        for (k, c) in fixe().portes.into_iter().enumerate() {
            t.d[c] = Some(Tuile::neuve(tournee(droite, k as u8)[0].2, Rien));
        }
        t
    }
    pub fn vide() -> Self {
        Terrain {
            d: vec![None; NB],
            m: vec![0.0; NB],
            sol: fixe().sol.clone(),
            ..Default::default()
        }
    }
    /// D2089 : ces cases portent une mine : elles ne se creusent pas.
    pub fn mines(mut self, l: impl IntoIterator<Item = usize>) -> Self {
        for c in l {
            if c < NB && self.d[c].is_none() {
                self.sol[c] = 6;
            }
        }
        self.change();
        self
    }
    /// Le terrain vient de changer : ce que l'on en avait déduit ne vaut plus.
    pub fn change(&mut self) {
        self.dehors = OnceCell::new();
        self.bouts = OnceCell::new();
        self.champ = OnceCell::new();
    }
    /// D2089 : une mine peut s'y trouver : de la terre intacte, ou la terre pleine au pied de la colonie, hors des lignes droites.
    pub fn minable(&self, c: usize) -> bool {
        let (q, r) = qr(c);
        self.d[c].is_none() && matches!(self.sol[c], 0 | 5) && q != 0 && r != 0 && q + r != 0
    }
    fn tuile(&self, c: i32) -> Option<&Tuile> {
        if c < 0 {
            None
        } else {
            self.d[c as usize].as_ref()
        }
    }
    fn libre(&self, c: i32) -> bool {
        c >= 0 && self.d[c as usize].is_none() && self.sol[c as usize] == 0
    }
    /// La case est de la terre qu'on n'a pas creusée et qu'on pourrait creuser.
    pub fn creusable(&self, c: usize) -> bool {
        self.libre(c as i32)
    }
    /// La terre que l'ennemi peut atteindre à pied depuis le large, si `plus` était creusé aussi.
    fn terre(&self, plus: &[(usize, Tuile)]) -> Vec<bool> {
        let pris = |c: usize| self.d[c].is_some() || plus.iter().any(|q| q.0 == c);
        let sol = &self.sol;
        let h = (0..NB).filter(|&c| pris(c)).map(anneau).max().unwrap_or(0);
        let but = RAYON.min(h + 1);
        let mut e = vec![false; NB];
        let mut q = Vec::new();
        for c in 0..NB {
            if sol[c] == 0 && anneau(c) >= but && !pris(c) {
                e[c] = true;
                if anneau(c) == but {
                    q.push(c);
                }
            }
        }
        let mut i = 0;
        while i < q.len() {
            for k in 0..6 {
                let v = voisine(q[i], k);
                if v < 0 || e[v as usize] || sol[v as usize] != 0 || pris(v as usize) {
                    continue;
                }
                e[v as usize] = true;
                q.push(v as usize);
            }
            i += 1;
        }
        e
    }
    pub fn dehors(&self) -> &Vec<bool> {
        self.dehors.get_or_init(|| self.terre(&[]))
    }
    /// Ce que deviendrait le terrain si l'on posait la pièce en c. Une tranchée qui en touche une autre par un bout s'y ouvre.
    /// Rien si c'est interdit.
    pub fn plan(&self, l: &Tournee, c: usize) -> Option<Plan> {
        let (q0, r0) = qr(c);
        let sol = &self.sol;
        let mut neuf: Vec<(usize, Tuile)> = Vec::new();
        for &(q, r, m, o) in l {
            let n = num(q0 + q, r0 + r);
            if n < 0 || sol[n as usize] != 0 || self.d[n as usize].is_some() {
                return None;
            }
            neuf.push((n as usize, Tuile::neuve(m, o)));
        }
        let mut perce: Vec<(usize, u8)> = Vec::new();
        let mut de: Vec<i32> = Vec::new();
        let (mut route, mut touche, mut suit, mut liens) = (false, false, 0, 0);
        for i in 0..neuf.len() {
            let (q, s) = neuf[i];
            let mut m = s.m;
            route |= s.m != 0;
            for k in 0..6 {
                let v = voisine(q, k);
                let (a, dos) = (s.ouverte(k), (k + 3) % 6);
                if let Some(t) = neuf.iter().find(|n| n.0 as i32 == v) {
                    if t.1.ouverte(dos) != a {
                        return None;
                    }
                    continue;
                }
                if let Some(w) = self.tuile(v) {
                    touche = true;
                    let o = w.ouverte(dos);
                    if (a && w.m == 0) || (o && s.m == 0) {
                        return None;
                    }
                    if !a && !o {
                        continue;
                    }
                    if a && o {
                        suit += 1;
                    } else {
                        liens += 1;
                        if o {
                            m |= 1 << k;
                        } else {
                            // Une rampe ne se perce pas.
                            if w.fermee() || anneau(v as usize) == 3 {
                                return None;
                            }
                            match perce.iter_mut().find(|p| p.0 as i32 == v) {
                                Some(p) => p.1 |= 1 << dos,
                                None => perce.push((v as usize, w.m | (1 << dos))),
                            }
                        }
                    }
                    de.push(v);
                    continue;
                }
                if v >= 0 && sol[v as usize] == 4 {
                    touche = true;
                    if a {
                        liens += 1;
                        de.push(-1);
                    }
                    continue;
                }
                if a && v >= 0 && sol[v as usize] != 0 {
                    return None;
                }
            }
            neuf[i].1.m = m;
        }
        if if route { de.is_empty() } else { !touche } {
            return None;
        }
        if route && self.barre() {
            let d = &self.champ().d;
            if !de.iter().any(|&v| v < 0 || d[v as usize] < 1e8) {
                return None;
            }
        }
        // Combien d'arrivées resterait-il ? Si la pièce ne sépare rien autour d'elle, la terre libre ne change pas.
        let apres;
        let e = if self.coupe(&neuf) {
            apres = self.terre(&neuf);
            &apres
        } else {
            self.dehors()
        };
        let est_neuf = |v: i32| neuf.iter().any(|n| n.0 as i32 == v);
        let mut n = self
            .bouts()
            .iter()
            .filter(|f| !est_neuf(f.v) && (f.v < 0 || e[f.v as usize]))
            .count();
        for (q, s) in &neuf {
            for k in 0..6 {
                if s.ouverte(k) {
                    let v = voisine(*q, k);
                    if v < 0 || (e[v as usize] && !est_neuf(v) && self.d[v as usize].is_none()) {
                        n += 1;
                    }
                }
            }
        }
        (n >= AXES).then_some(Plan {
            neuf,
            perce,
            suit,
            liens,
        })
    }
    /// Ces cases, une fois prises, séparent-elles la terre libre en plusieurs morceaux ? On ne regarde qu'autour.
    fn coupe(&self, n: &[(usize, Tuile)]) -> bool {
        let mut l: Vec<i32> = Vec::new();
        for (q, _) in n {
            for k in 0..6 {
                let v = voisine(*q, k);
                if self.libre(v) && !n.iter().any(|t| t.0 as i32 == v) && !l.contains(&v) {
                    l.push(v);
                }
            }
        }
        if l.len() < 2 {
            return false;
        }
        let mut vu = vec![l.pop().unwrap()];
        let mut i = 0;
        while i < vu.len() {
            for k in 0..6 {
                let v = voisine(vu[i] as usize, k);
                if let Some(j) = l.iter().position(|&q| q == v) {
                    vu.push(l.remove(j));
                }
            }
            i += 1;
        }
        !l.is_empty()
    }
    /// Creuse. Un mur percé perd ses pièges de paroi : ils sont rendus.
    pub fn pose(&mut self, l: &Tournee, c: usize) -> Option<Vec<Piege>> {
        let p = self.plan(l, c)?;
        let mut rendus = Vec::new();
        for (q, t) in p.neuf {
            self.d[q] = Some(t);
        }
        for (q, m) in p.perce {
            let t = self.d[q].as_mut().unwrap();
            t.m = m;
            if carrefour(m) {
                for i in 1..4 {
                    rendus.extend(t.pieges[i].take());
                }
            }
        }
        self.change();
        Some(rendus)
    }
    /// La pièce peut-elle se poser quelque part ?
    pub fn posable(&self, p: &Piece) -> bool {
        if self.trouve(p, |_| true) {
            return true;
        }
        // Il ne manque qu'une tuile entre deux tranchées : la longue se raccourcit pour les joindre.
        p.id == "longue" && self.trouve(piece_de("droite").unwrap(), |q| q.suit + q.liens > 1)
    }
    fn trouve(&self, p: &Piece, bon: impl Fn(&Plan) -> bool) -> bool {
        let route = p.tuiles.iter().any(|q| q.2 != 0);
        let (mut b, mut bord): (Vec<(usize, i32)>, Vec<i32>) = (Vec::new(), Vec::new());
        let mut vu = vec![false; NB];
        let mut note = |v: i32| {
            if !vu[v as usize] {
                vu[v as usize] = true;
                bord.push(v);
            }
        };
        for c in 0..NB {
            if let Some(q) = &self.d[c] {
                for i in 0..6 {
                    let v = voisine(c, i);
                    if self.libre(v) {
                        if q.m != 0 {
                            b.push((i, v));
                        }
                        note(v);
                    }
                }
            }
        }
        for r in 0..6 {
            let l = tournee(p, r);
            let mut e: Vec<i32> = Vec::new();
            if route {
                for &(i, v) in &b {
                    let (q, s) = qr(v as usize);
                    for t in &l {
                        if (t.2 >> ((i + 3) % 6)) & 1 == 1 {
                            e.push(num(q - t.0, s - t.1));
                        }
                    }
                }
                e.sort_unstable();
                e.dedup();
            } else {
                e.clone_from(&bord);
            }
            if e.iter()
                .any(|&c| c >= 0 && self.plan(&l, c as usize).is_some_and(|q| bon(&q)))
            {
                return true;
            }
        }
        false
    }
    /// Chaque bout de tranchée ouvert sur la terre.
    pub fn bouts(&self) -> &Vec<Bout> {
        self.bouts.get_or_init(|| {
            let mut f = Vec::new();
            for c in 0..NB {
                let Some(q) = &self.d[c] else { continue };
                for k in 0..6 {
                    if !q.ouverte(k) {
                        continue;
                    }
                    let v = voisine(c, k);
                    if v >= 0 && (self.d[v as usize].is_some() || self.sol[v as usize] == 4) {
                        continue;
                    }
                    let (x, z) = mil(c);
                    let (a, b) = dir(k);
                    f.push(Bout {
                        c,
                        k,
                        v,
                        x: x + a * H,
                        z: z + b * H,
                    });
                }
            }
            f
        })
    }
    fn large(&self) -> impl Iterator<Item = &Bout> {
        let e = self.dehors();
        self.bouts()
            .iter()
            .filter(move |f| f.v < 0 || e[f.v as usize])
    }
    /// Les fronts : les bouts que l'on atteint du large et qui mènent à la colonie. L'ennemi arrive par là.
    pub fn fronts(&self) -> Vec<Bout> {
        let v = &self.champ().v;
        self.large().filter(|f| v[f.c] >= 0).copied().collect()
    }
    /// Reste-t-il un chemin de chaque front à l'anneau, si la tuile x est fermée ?
    fn mene(&self, x: i32) -> bool {
        let mut vu = vec![false; NB];
        let mut q = Vec::new();
        let passe = |de: usize, k: usize, vu: &mut Vec<bool>, q: &mut Vec<usize>| {
            let v = voisine(de, k);
            if let Some(t) = self.tuile(v) {
                if v != x && !vu[v as usize] && !t.fermee() && t.ouverte((k + 3) % 6) {
                    vu[v as usize] = true;
                    q.push(v as usize);
                }
            }
        };
        for &c in &fixe().douves {
            for k in 0..6 {
                passe(c, k, &mut vu, &mut q);
            }
        }
        let mut i = 0;
        while i < q.len() {
            let c = q[i];
            let t = self.d[c].unwrap();
            for k in 0..6 {
                if t.ouverte(k) {
                    passe(c, k, &mut vu, &mut q);
                }
            }
            i += 1;
        }
        let ok = self.large().all(|f| vu[f.c]);
        ok
    }
    /// Une barricade ne ferme une tuile que s'il reste un autre passage.
    pub fn fermable(&self, c: usize) -> bool {
        self.d[c].is_some_and(|q| q.m != 0) && self.mene(c as i32)
    }
    fn barre(&self) -> bool {
        self.d.iter().flatten().any(Tuile::fermee)
    }
    /// Par où l'on arrive à un front : les dernières tuiles de terre avant lui, en venant du large.
    pub fn approche(&self, f: &Bout) -> Vec<usize> {
        let v0 = voisine(f.c, f.k);
        if v0 < 0 {
            return Vec::new();
        }
        let but = RAYON.min(anneau(v0 as usize) + LARGE);
        let mut de = vec![-2; NB];
        de[v0 as usize] = -1;
        let mut q = vec![v0 as usize];
        let (mut fin, mut m) = (v0 as usize, -1);
        let mut i = 0;
        while i < q.len() && i < 4000 {
            let c = q[i];
            if anneau(c) > m {
                m = anneau(c);
                fin = c;
            }
            if m >= but {
                break;
            }
            for j in [0, 1, 5, 2, 4, 3] {
                let v = voisine(c, (f.k + j) % 6);
                if v < 0 || de[v as usize] != -2 || !self.libre(v) {
                    continue;
                }
                de[v as usize] = c as i32;
                q.push(v as usize);
            }
            i += 1;
        }
        let mut r = vec![fin];
        while de[*r.last().unwrap()] >= 0 {
            r.push(de[*r.last().unwrap()] as usize);
        }
        r
    }
    /// Le champ le plus court, gardé en mémoire tant que le terrain ne change pas.
    pub fn champ(&self) -> &Champ {
        self.champ.get_or_init(|| self.champ_de(false, None))
    }
    /// sens : l'Essaim évite un peu là où il est tombé. w : ce que l'on fait peser en plus sur une tuile.
    pub fn champ_de(&self, sens: bool, w: Option<&[f32]>) -> Champ {
        let mut d = vec![1e9; NB];
        let mut vs = vec![-1i8; NB];
        let mut f: Vec<usize> = Vec::new();
        let plus = |v: usize| w.map_or(0.0, |w| w[v] as f64);
        for &c in &fixe().douves {
            for k in 0..6 {
                let v = voisine(c, k);
                let dos = (k + 3) % 6;
                let Some(q) = self.tuile(v) else { continue };
                let v = v as usize;
                if q.fermee() || !q.ouverte(dos) {
                    continue;
                }
                let n = 1.0 + plus(v);
                if n < d[v] {
                    d[v] = n;
                    vs[v] = dos as i8;
                    if !f.contains(&v) {
                        f.push(v);
                    }
                }
            }
        }
        while !f.is_empty() {
            let mut i = 0;
            for j in 1..f.len() {
                if d[f[j]] < d[f[i]] {
                    i = j;
                }
            }
            let c = f.remove(i);
            let t = self.d[c].unwrap();
            for k in 0..6 {
                if !t.ouverte(k) {
                    continue;
                }
                let v = voisine(c, k);
                let dos = (k + 3) % 6;
                let Some(q) = self.tuile(v) else { continue };
                let v = v as usize;
                if q.fermee() || !q.ouverte(dos) {
                    continue;
                }
                let n = d[c]
                    + 1.0
                    + if sens {
                        0.8f64.min(self.m[v] as f64 * 0.012)
                    } else {
                        0.0
                    }
                    + plus(v);
                if n < d[v] - 1e-6 {
                    d[v] = n;
                    vs[v] = dos as i8;
                    if !f.contains(&v) {
                        f.push(v);
                    }
                }
            }
        }
        Champ { d, v: vs }
    }
    /// Dans un labyrinthe, une partie de la horde prend un autre passage : jusqu'à deux détours, s'ils ne sont pas bien plus longs.
    pub fn detours(&self, f: &Bout, r: &Chemin, a_: &[usize]) -> Vec<Chemin> {
        if !r.cases.iter().any(|&c| carrefour(self.d[c].unwrap().m)) {
            return Vec::new();
        }
        let mut w = vec![0f32; NB];
        let mut l: Vec<Chemin> = Vec::new();
        for i in 0..2 {
            let de = if i == 0 { r } else { &l[i - 1] };
            for &c in &de.cases {
                w[c] = (w[c] as f64 + 1.2) as f32;
            }
            let a = self.route_par(Entree::Front(*f), &self.champ_de(true, Some(&w)), a_);
            let vu = |c: &usize| r.cases.contains(c) || l.iter().any(|q| q.cases.contains(c));
            if a.l > r.l * 1.5 + 8.0 || a.cases.iter().filter(|c| !vu(c)).count() < 3 {
                break;
            }
            l.push(a);
        }
        l
    }
    /// D2089 : par où sortent les bêtes d'un terrier : chaque bout de tranchée qu'elles gagnent à pied, le plus proche d'abord, et
    /// les tuiles de terre qui y mènent. Enfermées entre des tranchées sans bout de leur côté, elles percent la paroi de celle
    /// dont la route est la plus longue.
    pub fn sorties(&self, mine: usize) -> Vec<(Entree, Vec<usize>)> {
        let mut de = vec![-2i32; NB];
        let mut pas = vec![0i32; NB];
        de[mine] = -1;
        let mut q = vec![mine];
        let mut i = 0;
        while i < q.len() {
            for k in 0..6 {
                let v = voisine(q[i], k);
                if v < 0 || de[v as usize] != -2 || !self.libre(v) {
                    continue;
                }
                de[v as usize] = q[i] as i32;
                pas[v as usize] = pas[q[i]] + 1;
                q.push(v as usize);
            }
            i += 1;
        }
        let ch = self.champ();
        let mut l: Vec<&Bout> = self
            .bouts()
            .iter()
            .filter(|f| f.v >= 0 && de[f.v as usize] != -2 && ch.v[f.c] >= 0)
            .collect();
        l.sort_by_key(|f| (pas[f.v as usize], f.c, f.k));
        if !l.is_empty() {
            return l
                .into_iter()
                .map(|f| {
                    let mut a = vec![f.v as usize];
                    while de[*a.last().unwrap()] >= 0 {
                        a.push(de[*a.last().unwrap()] as usize);
                    }
                    a.reverse();
                    (Entree::Front(*f), a)
                })
                .collect();
        }
        let mut b: Option<usize> = None;
        for &c in &q {
            for k in 0..6 {
                let v = voisine(c, k);
                let Some(t) = self.tuile(v) else { continue };
                let v = v as usize;
                if t.m == 0 || ch.v[v] < 0 {
                    continue;
                }
                if b.is_none_or(|b| ch.d[v] > ch.d[b] || (ch.d[v] == ch.d[b] && v < b)) {
                    b = Some(v);
                }
            }
        }
        b.map(|c| (Entree::Galerie(c), Vec::new()))
            .into_iter()
            .collect()
    }
    /// La route complète d'une entrée jusqu'au bouclier.
    pub fn route(&self, f: Entree, ch: &Champ) -> Chemin {
        let a = match &f {
            Entree::Front(f) => self.approche(f),
            Entree::Galerie(_) => Vec::new(),
        };
        self.route_par(f, ch, &a)
    }
    /// La même, par ces tuiles de terre avant la tranchée.
    pub fn route_par(&self, f: Entree, ch: &Champ, a_: &[usize]) -> Chemin {
        let fx = fixe();
        let mut pas: Vec<Pas> = Vec::new();
        let mut l: Vec<usize> = Vec::new();
        let suit = |pas: &mut Vec<Pas>, l: &mut Vec<usize>, mut c: usize, mut e: usize| {
            for _ in 0..NB {
                let s = ch.v[c] as usize;
                arc(pas, c, e, s, false);
                l.push(c);
                let n = voisine(c, s);
                if n < 0 || fx.sol[n as usize] != 0 {
                    break;
                }
                e = (s + 3) % 6;
                c = n as usize;
            }
        };
        match f {
            Entree::Front(f) => {
                if a_.is_empty() {
                    let (x, z) = mil(f.c);
                    let (u, v) = dir(f.k);
                    pas.push((x + u * (H + 5.0), z + v * (H + 5.0), f.c, true));
                } else {
                    let mut a = usize::MAX;
                    for (i, &c) in a_.iter().enumerate() {
                        let n = *a_.get(i + 1).unwrap_or(&f.c);
                        let b = (0..6).find(|&b| voisine(c, b) == n as i32).unwrap_or(0);
                        if a == usize::MAX {
                            a = (b + 3) % 6;
                        }
                        if a != b {
                            arc(&mut pas, c, a, b, true);
                        }
                        a = (b + 3) % 6;
                    }
                }
                suit(&mut pas, &mut l, f.c, f.k);
            }
            Entree::Galerie(c) => {
                let s = ch.v[c] as usize;
                let (x, z) = mil(c);
                let t = self.d[c].unwrap();
                let o = milieu(t.m, t.tourelle());
                let (bx, bz) = (x + dir(s).0 * H, z + dir(s).1 * H);
                for i in 0..9 {
                    let u = i as f64 / 8.0;
                    pas.push((mel(x + o.u, bx, u), mel(z + o.v, bz, u), c, false));
                }
                l.push(c);
                let n = voisine(c, s);
                if n >= 0 && fx.sol[n as usize] == 0 {
                    suit(&mut pas, &mut l, n as usize, (s + 3) % 6);
                }
            }
        }
        // De la tranchée à l'anneau, puis au bouclier par le plus court.
        let c = *l.last().unwrap();
        let s = ch.v[c] as usize;
        let (x, z) = mil(c);
        let (dx, dz) = dir(s);
        let (x, z) = (x + dx * H, z + dz * H);
        let a = atan2(z - BASE_Z, x - BASE_X);
        let lo = hypot(x - BASE_X, z - BASE_Z) - DOME;
        let k = 1.6f64.min(lo * 0.6);
        let (u, v) = (x + dx * k, z + dz * k);
        let (x1, z1) = (BASE_X + cos(a) * DOME, BASE_Z + sin(a) * DOME);
        for i in 1..=12 {
            let t = i as f64 / 12.0;
            let r = 1.0 - t;
            pas.push((
                x * r * r + 2.0 * u * r * t + x1 * t * t,
                z * r * r + 2.0 * v * r * t + z1 * t * t,
                c,
                true,
            ));
        }
        Chemin::neuf(&pas, l)
    }

    /* ---------------------------------------------------------------- les pièges */
    /// Où irait le piège dans la tuile c. autre : la paroi montrée est celle de la tourelle.
    pub fn ou(&self, p: Piege, c: usize, autre: bool) -> Lieu {
        let l = p.k.lieu();
        let q = self.d[c].unwrap_or_default();
        if l == Lieu::Paroi
            && autre
            && p.k != Cloture
            && q.a(Lieu::Paroi).is_none_or(|v| v.k != Cloture)
            && q.deux()
        {
            Lieu::Autre
        } else {
            l
        }
    }
    /// Ce qui occupe déjà la place : il faut d'abord le démonter, sauf si l'on pose le même en mieux.
    pub fn occupe(&self, p: Piege, c: usize, autre: bool) -> bool {
        let q = self.d[c].unwrap_or_default();
        let pris = |l: Lieu| q.a(l).is_some_and(|v| !(v.k == p.k && p.n > v.n));
        if p.k == Cloture {
            pris(Lieu::Paroi) || pris(Lieu::Autre)
        } else {
            pris(self.ou(p, c, autre))
        }
    }
    pub fn combien(&self, k: Sorte) -> usize {
        self.d
            .iter()
            .flatten()
            .flat_map(|q| q.pieges.iter().flatten())
            .filter(|p| p.k == k)
            .count()
    }
    /// Le piège va-t-il dans la tuile c ? Un seul par place, jamais sur une rampe.
    pub fn accepte(&self, p: Piege, c: usize, autre: bool) -> bool {
        let Some(q) = self.d.get(c).copied().flatten().filter(|q| q.m != 0) else {
            return false;
        };
        let lieu = p.k.lieu();
        if anneau(c) == 3
            || self.occupe(p, c, autre)
            || (lieu != Lieu::Fond && !q.simple())
            || (lieu == Lieu::Haut && !q.deux())
            || (p.k == Barricade && !self.fermable(c))
        {
            return false;
        }
        q.a(self.ou(p, c, autre)).is_some() || self.combien(p.k) < MAX_PIEGE
    }
    /// Pose ou retire ; rend ce qui s'y trouvait.
    pub fn met(&mut self, c: usize, l: Lieu, p: Option<Piege>) -> Option<Piege> {
        let q = self.d.get_mut(c)?.as_mut()?;
        let v = std::mem::replace(&mut q.pieges[l as usize], p);
        self.change();
        v
    }
    /// Tous les pièges posés : leur place, le sens de la tranchée, et la paroi où ils sont fixés.
    pub fn pieges(&self) -> Vec<Place> {
        let mut r = Vec::new();
        for (c, q) in self.d.iter().enumerate() {
            let Some(q) = q.filter(|q| q.m != 0) else {
                continue;
            };
            for (l, _) in LIEUX {
                let Some(p) = q.a(l) else { continue };
                let o = milieu(q.m, q.tourelle());
                let (x, z) = mil(c);
                let s = if l == Lieu::Autre { -1.0 } else { 1.0 };
                r.push(Place {
                    c,
                    p,
                    ou: l,
                    x: x + o.u,
                    z: z + o.v,
                    dx: o.c,
                    dz: o.s,
                    nx: o.nx * s,
                    nz: o.nz * s,
                });
            }
        }
        r
    }
}
#[derive(Debug, Clone, Copy)]
pub enum Entree {
    Front(Bout),
    /// Une galerie, qui s'ouvre au milieu d'une tuile.
    Galerie(usize),
}
/// Un piège posé.
#[derive(Debug, Clone, Copy)]
pub struct Place {
    pub c: usize,
    pub p: Piege,
    pub ou: Lieu,
    pub x: f64,
    pub z: f64,
    pub dx: f64,
    pub dz: f64,
    pub nx: f64,
    pub nz: f64,
}
/// Le milieu de la tranchée d'une tuile (u, v), son sens (c, s), et la paroi où se fixe un piège (nx, nz).
pub struct Milieu {
    pub u: f64,
    pub v: f64,
    pub c: f64,
    pub s: f64,
    pub nx: f64,
    pub nz: f64,
}
pub fn milieu(m: u8, e: Option<(f64, f64)>) -> Milieu {
    let l = &fixe().paires[m as usize];
    let mut o = Milieu {
        u: 0.0,
        v: 0.0,
        c: 1.0,
        s: 0.0,
        nx: 0.0,
        nz: 0.0,
    };
    let Some(p) = l
        .iter()
        .find(|q| matches!(q, Trait::Droit(..)))
        .or(l.first())
    else {
        return o;
    };
    if l.len() > 1 {
        if let Trait::Droit(a, b) = *p {
            (o.c, o.s) = (a, b);
        }
        (o.nx, o.nz) = (-o.s, o.c);
        return o;
    }
    let mut serre = false;
    match *p {
        Trait::Droit(a, b) => (o.c, o.s) = (a, b),
        Trait::Arc(x, z, r) => {
            let l = hypot(x, z);
            let k = (l - r) / l;
            (o.u, o.v) = (x * k, z * k);
            (o.c, o.s) = (-z / l, x / l);
            serre = r < H * 1.1;
        }
    }
    let g = match e {
        Some((a, b)) if (a - o.u) * -o.s + (b - o.v) * o.c <= 0.0 => 1.0,
        _ => -1.0,
    };
    let f = if serre { -g } else { g };
    (o.nx, o.nz) = (-o.s * f, o.c * f);
    o
}
fn mel(a: f64, b: f64, u: f64) -> f64 {
    a + (b - a) * u
}
type Pas = (f64, f64, usize, bool);
/// Le trajet dans une tuile, du côté a au côté b : tout droit, ou un arc.
fn arc(r: &mut Vec<Pas>, c: usize, a: usize, b: usize, w: bool) {
    let (x, z) = mil(c);
    let d = &fixe().dir;
    let n = 14;
    if cote(a, b) == 3 {
        for i in 0..=n {
            let t = H * (1.0 - 2.0 * i as f64 / n as f64);
            r.push((x + d[a].0 * t, z + d[a].1 * t, c, w));
        }
        return;
    }
    let (cx, cz, q) = rond_de(d, a, b);
    let t0 = atan2(d[a].1 * H - cz, d[a].0 * H - cx);
    let mut s = atan2(d[b].1 * H - cz, d[b].0 * H - cx) - t0;
    s -= super::calcul::rond(s / 6.283185) * 6.283185;
    for i in 0..=n {
        let t = t0 + s * i as f64 / n as f64;
        r.push((x + cx + cos(t) * q, z + cz + sin(t) * q, c, w));
    }
}
/// Une ligne que l'on suit : tant de cases depuis le départ donne le point, le sens et le virage.
#[derive(Debug, Clone)]
pub struct Chemin {
    pub cases: Vec<usize>,
    pub x: Vec<f64>,
    pub z: Vec<f64>,
    pub w: Vec<bool>,
    pub a: Vec<f32>,
    pub s: Vec<f32>,
    pub k: Vec<f32>,
    pub n: usize,
    pub l: f64,
    /// Où commence la tranchée.
    pub d0: f64,
}
#[derive(Debug, Clone, Copy, Default)]
pub struct Point {
    pub i: usize,
    pub x: f64,
    pub z: f64,
    pub t: f64,
    pub k: f64,
    pub w: bool,
}
impl Chemin {
    fn neuf(pas: &[Pas], cases: Vec<usize>) -> Self {
        let (mut x, mut z, mut w) = (vec![pas[0].0], vec![pas[0].1], vec![pas[0].3]);
        for &(px, pz, _, pw) in pas {
            let (x0, z0) = (*x.last().unwrap(), *z.last().unwrap());
            let (dx, dz) = (px - x0, pz - z0);
            let l = hypot(dx, dz);
            if l < 1e-3 {
                continue;
            }
            let k = 1f64.max((l / 0.3).ceil());
            for i in 1..=k as usize {
                x.push(x0 + dx * i as f64 / k);
                z.push(z0 + dz * i as f64 / k);
                w.push(pw);
            }
            if hypot(px - BASE_X, pz - BASE_Z) < DOME + 0.12 {
                break;
            }
        }
        let n = x.len();
        let (mut a, mut s, mut k) = (vec![0f32; n], vec![0f32; n], vec![0f32; n]);
        for i in 0..n {
            let (p, q) = (i.saturating_sub(1), (i + 1).min(n - 1));
            a[i] = atan2(z[q] - z[p], x[q] - x[p]) as f32;
            if i > 0 {
                s[i] = (s[i - 1] as f64 + hypot(x[i] - x[i - 1], z[i] - z[i - 1])) as f32;
            }
        }
        for i in 1..n {
            let d = super::calcul::tourne(a[i] as f64 - a[i - 1] as f64);
            a[i] = (a[i - 1] as f64 + d) as f32;
        }
        for i in 0..n {
            let (p, q) = (i.saturating_sub(2), (i + 2).min(n - 1));
            let l = s[q] as f64 - s[p] as f64;
            k[i] = ((a[q] as f64 - a[p] as f64) / if l == 0.0 { 1.0 } else { l }) as f32;
        }
        let i = (0..n - 1).find(|&i| !w[i]).unwrap_or(n - 1);
        Chemin {
            cases,
            l: s[n - 1] as f64,
            d0: s[i] as f64,
            x,
            z,
            w,
            a,
            s,
            k,
            n,
        }
    }
    fn i(&self, s: f64, g: Option<usize>) -> usize {
        let l = &self.s;
        match g {
            Some(g) if l[g] as f64 <= s + 2.0 => {
                let mut i = g;
                while i > 0 && l[i] as f64 > s {
                    i -= 1;
                }
                while i < self.n - 2 && (l[i + 1] as f64) < s {
                    i += 1;
                }
                i
            }
            _ => {
                let (mut a, mut b) = (0i64, self.n as i64 - 2);
                while a < b {
                    let m = (a + b + 1) >> 1;
                    if (l[m as usize] as f64) < s {
                        a = m;
                    } else {
                        b = m - 1;
                    }
                }
                a as usize
            }
        }
    }
    /// Le point à la distance s, décalé de lat sur la droite.
    pub fn point(&self, s: f64, lat: f64, g: Option<usize>) -> Point {
        let i = self.i(s, g);
        let a = self.s[i] as f64;
        let l = self.s[i + 1] as f64 - a;
        let u = (-20f64).max(1f64.min((s - a) / if l == 0.0 { 1.0 } else { l }));
        let (a0, a1) = (self.a[i] as f64, self.a[i + 1] as f64);
        let t = a0 + (a1 - a0) * 0f64.max(u);
        let (c, n) = (cos(t), sin(t));
        Point {
            i,
            x: self.x[i] + (self.x[i + 1] - self.x[i]) * u - n * lat,
            z: self.z[i] + (self.z[i + 1] - self.z[i]) * u + c * lat,
            t,
            k: self.k[i] as f64,
            w: self.w[i],
        }
    }
}

/// Le tirage des trois pièces : toujours le même pour la même graine, et chacune peut se poser.
pub fn main(t: &Terrain, graine: i64, sauf: &[&str]) -> Vec<&'static str> {
    let mut r = Alea::neuf(graine * 7919 + 13);
    let mut m: Vec<&'static str> = Vec::new();
    for e in 0..60 {
        if m.len() >= 3 {
            break;
        }
        let l: Vec<&Piece> = PIECES
            .iter()
            .filter(|p| p.poids > 0.0 && !sauf.contains(&p.id) && !m.contains(&p.id))
            .collect();
        let Some(mut k) = l.first().copied() else {
            break;
        };
        let mut u = r.tire() * l.iter().map(|p| p.poids).sum::<f64>();
        for q in &l {
            u -= q.poids;
            if u < 0.0 {
                k = q;
                break;
            }
        }
        if t.posable(k) {
            m.push(k.id);
        } else if e > 40 {
            break;
        }
    }
    m
}
