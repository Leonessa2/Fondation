//! Une attaque contre la colonie, en règles seules : la même entrée donne toujours la même attaque. L'ennemi suit la tranchée
//! que le joueur a creusée ; les insectes la remplissent, les véhicules y roulent en colonne. La jumelle de
//! `defense/js/sim.js` : toute règle changée ici se change là-bas, et les essais de `parite.rs` le vérifient.

use std::rc::Rc;

use super::calcul::*;
use super::terrain::*;
use super::troupes::*;

/// Le temps qu'il fait. vue : jusqu'où une tourelle voit. tir : la part des tirs qui portent.
#[derive(Debug, Clone, Copy)]
pub struct Ciel {
    pub id: &'static str,
    pub vue: f64,
    pub tir: f64,
    pub sol: f64,
    /// Zéro : rien de la colonie ne décolle.
    pub air: f64,
    pub aveugle: bool,
    pub noir: bool,
    pub noie: bool,
    pub sable: bool,
    /// Ce que gagne une clôture électrique.
    pub arc: f64,
}
const CLAIR: Ciel = Ciel {
    id: "clair",
    vue: 99.0,
    tir: 1.0,
    sol: 1.0,
    air: 1.0,
    aveugle: false,
    noir: false,
    noie: false,
    sable: false,
    arc: 1.0,
};
pub const CIELS: [Ciel; 5] = [
    CLAIR,
    Ciel {
        id: "brouillard",
        vue: 6.2,
        tir: 0.85,
        air: 0.9,
        aveugle: true,
        ..CLAIR
    },
    Ciel {
        id: "pluie",
        tir: 0.9,
        sol: 0.85,
        air: 0.9,
        noie: true,
        arc: 1.9,
        ..CLAIR
    },
    Ciel {
        id: "tempete",
        vue: 7.0,
        tir: 0.75,
        sol: 0.75,
        air: 0.0,
        aveugle: true,
        sable: true,
        ..CLAIR
    },
    Ciel {
        id: "eclipse",
        vue: 5.6,
        noir: true,
        ..CLAIR
    },
];
pub fn ciel(id: &str) -> &'static Ciel {
    CIELS.iter().find(|c| c.id == id).unwrap_or(&CIELS[0])
}

/// Les huit côtés du monde, à partir de l'ouest.
pub const COTES: [f64; 8] = [180.0, 240.0, 270.0, 300.0, 0.0, 60.0, 90.0, 120.0];
fn cote_brut(i: usize) -> f64 {
    COTES[i] * PI / 180.0
}
pub fn angle_cote(i: usize) -> f64 {
    tourne(cote_brut(i))
}
fn lieu_cote(i: usize) -> (f64, f64) {
    let a = cote_brut(i);
    (BASE_X + cos(a) * 25.0, BASE_Z + sin(a) * 21.0)
}
/// Le côté du monde où se trouve un point.
pub fn vers_ou(x: f64, z: f64) -> usize {
    let a = atan2(z - BASE_Z, x - BASE_X);
    let (mut b, mut m) = (0, 9.0);
    for i in 0..8 {
        let d = tourne(angle_cote(i) - a).abs();
        if d < m {
            m = d;
            b = i;
        }
    }
    b
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Armure {
    Legere,
    Moyenne,
    Lourde,
}
/// Une créature de l'Essaim ou un engin d'un raid.
#[derive(Debug, Clone, Copy)]
pub struct Troupe {
    pub id: &'static str,
    pub arm: Armure,
    pub pv: f64,
    pub v: f64,
    pub r: f64,
    /// Sa demi-longueur (les véhicules).
    pub long: f64,
    pub coup: f64,
    pub cad: f64,
    /// Zéro : au corps à corps.
    pub portee: f64,
    pub lourd: bool,
    pub air: bool,
    pub char: bool,
    /// Il passe et repasse au lieu de tourner.
    pub passe: bool,
    pub insecte: bool,
    pub poids: f64,
}
const T0: Troupe = Troupe {
    id: "",
    arm: Armure::Legere,
    pv: 0.0,
    v: 0.0,
    r: 0.0,
    long: 0.0,
    coup: 0.0,
    cad: 0.0,
    portee: 0.0,
    lourd: false,
    air: false,
    char: false,
    passe: false,
    insecte: true,
    poids: 0.0,
};
pub const GRU: usize = 0;
pub const CRA: usize = 1;
pub const BEH: usize = 2;
pub const AIL: usize = 3;
pub const BEHA: usize = 4;
pub const CHAR: usize = 6;
pub const FRELON: usize = 9;
pub const MARINE: usize = 10;
pub const MARAUDEUR: usize = 11;
pub const TROUPES: [Troupe; 12] = [
    Troupe {
        id: "gru",
        pv: 52.0,
        v: 1.75,
        r: 0.18,
        coup: 1.1,
        cad: 0.85,
        poids: 1.0,
        ..T0
    },
    Troupe {
        id: "cra",
        pv: 84.0,
        v: 1.25,
        r: 0.26,
        coup: 4.2,
        cad: 2.4,
        portee: 3.2,
        poids: 2.0,
        ..T0
    },
    Troupe {
        id: "beh",
        arm: Armure::Lourde,
        pv: 980.0,
        v: 0.80,
        r: 0.50,
        coup: 20.0,
        cad: 2.6,
        lourd: true,
        poids: 9.0,
        ..T0
    },
    Troupe {
        id: "ail",
        pv: 58.0,
        v: 2.3,
        r: 0.26,
        coup: 1.7,
        cad: 1.4,
        air: true,
        poids: 1.4,
        ..T0
    },
    Troupe {
        id: "beha",
        arm: Armure::Lourde,
        pv: 1500.0,
        v: 1.0,
        r: 0.9,
        coup: 22.0,
        cad: 2.6,
        air: true,
        poids: 16.0,
        ..T0
    },
    Troupe {
        id: "fox",
        pv: 190.0,
        v: 1.9,
        r: 0.34,
        long: 0.50,
        coup: 6.0,
        cad: 1.4,
        portee: 3.4,
        char: true,
        insecte: false,
        poids: 4.0,
        ..T0
    },
    Troupe {
        id: "char",
        arm: Armure::Lourde,
        pv: 460.0,
        v: 1.05,
        r: 0.39,
        long: 0.59,
        coup: 24.0,
        cad: 2.6,
        portee: 4.4,
        char: true,
        insecte: false,
        poids: 9.0,
        ..T0
    },
    Troupe {
        id: "ravageur",
        arm: Armure::Lourde,
        pv: 1100.0,
        v: 0.80,
        r: 0.52,
        long: 0.85,
        coup: 46.0,
        cad: 3.0,
        portee: 5.2,
        char: true,
        insecte: false,
        poids: 18.0,
        ..T0
    },
    Troupe {
        id: "faucon",
        pv: 150.0,
        v: 4.4,
        r: 0.4,
        coup: 5.0,
        cad: 0.7,
        portee: 5.0,
        air: true,
        passe: true,
        insecte: false,
        poids: 4.0,
        ..T0
    },
    Troupe {
        id: "frelon",
        arm: Armure::Moyenne,
        pv: 330.0,
        v: 1.7,
        r: 0.5,
        coup: 26.0,
        cad: 2.8,
        portee: 1.0,
        air: true,
        insecte: false,
        poids: 8.0,
        ..T0
    },
    // D2084 : un homme d'une escouade (elles vont par quatre), et le Maraudeur d'un raid.
    Troupe {
        id: "marine",
        pv: 65.0,
        v: 1.0,
        r: 0.16,
        coup: 2.2,
        cad: 0.9,
        portee: 4.0,
        insecte: false,
        poids: 1.0,
        ..T0
    },
    Troupe {
        id: "maraudeur",
        arm: Armure::Moyenne,
        pv: 420.0,
        v: 1.0,
        r: 0.36,
        long: 0.56,
        coup: 20.0,
        cad: 2.6,
        portee: 4.6,
        char: true,
        insecte: false,
        poids: 8.0,
        ..T0
    },
];
pub fn troupe(id: &str) -> Option<usize> {
    TROUPES.iter().position(|t| t.id == id)
}
/// Les dégâts selon l'armure : la table du jeu (flottes.toml).
pub fn armure(g: Famille, a: Armure) -> f64 {
    const T: [[f64; 3]; 5] = [
        [1.0, 1.5, 1.0],
        [2.0, 0.75, 1.0],
        [1.0, 0.5, 1.0],
        [1.25, 0.75, 2.0],
        [1.0, 1.0, 1.0],
    ];
    T[g as usize][a as usize]
}
pub const FAMILLES: [(Famille, &str); 5] = [
    (Famille::Normale, "normale"),
    (Famille::Percante, "percante"),
    (Famille::Siege, "siege"),
    (Famille::Magique, "magique"),
    (Famille::Chaos, "chaos"),
];
pub fn famille(id: &str) -> Option<Famille> {
    FAMILLES.iter().find(|f| f.1 == id).map(|f| f.0)
}
/// Les tourelles : leur tir, et les coups d'un chargeur.
pub const TIRS: [(Tir, f64); 5] = {
    const fn t(g: Famille, dg: f64, cad: f64, portee: f64) -> Tir {
        Tir {
            g,
            dg,
            cad,
            portee,
            min: 0.0,
            zone: 0.0,
            max: 0,
        }
    }
    [
        (t(Famille::Normale, 22.0, 0.75, 6.6), 44.0),
        (t(Famille::Percante, 33.0, 1.45, 8.4), 26.0),
        (
            Tir {
                min: 3.4,
                zone: 1.1,
                max: 5,
                ..t(Famille::Siege, 30.0, 2.6, 9.0)
            },
            16.0,
        ),
        (t(Famille::Magique, 50.0, 1.9, 6.2), 20.0),
        (t(Famille::Chaos, 30.0, 1.1, 6.2), 32.0),
    ]
};
/// Ce que vaut une tourelle selon sa puissance de production (15, 30, 45…) : la génération II sert de mesure.
pub const PUISSANCE: [f64; 3] = [0.5, 1.0, 1.5];
/// D2080 : la colonie domine le terrain, ses tourelles portent plus loin : à trois (la première ligne), elles couvrent tout le tour.
pub const HAUTEUR: f64 = 1.3;
/// Un chargeur pèse 10 kg. Vide, la tourelle se tait.
pub const CHARGEUR: f64 = 10.0;
pub const RECHARGE: (f64, f64) = (3.2, 4.5);

/// Le module de tir d'une ligne. mun : ce que la ligne brûle ; garde : elle finit sa cible.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Module {
    pub id: &'static str,
    pub tirs: f64,
    pub puis: f64,
    pub recu: f64,
    pub usure: f64,
    pub mun: f64,
    pub garde: bool,
}
const M0: Module = Module {
    id: "",
    tirs: 1.0,
    puis: 1.0,
    recu: 1.0,
    usure: 0.0,
    mun: 1.0,
    garde: false,
};
pub const MODULES: [Module; 5] = [
    M0,
    Module {
        id: "barrage",
        tirs: 2.0,
        puis: 0.52,
        mun: 1.5,
        ..M0
    },
    Module {
        id: "concentre",
        puis: 1.15,
        garde: true,
        ..M0
    },
    Module {
        id: "surcharge",
        puis: 1.3,
        usure: 0.5,
        ..M0
    },
    Module {
        id: "rempart",
        puis: 0.95,
        recu: 0.7,
        ..M0
    },
];
pub fn module(id: &str) -> Module {
    *MODULES.iter().find(|m| m.id == id).unwrap_or(&M0)
}

pub const DUR: f64 = 0.55;
pub const SUITE: f64 = 0.35;
pub const LIEN: f64 = 6.0;
pub const LEURRE_PV: f64 = 650.0;
/// Une attaque est tenue si la colonie en sort avec moins de la moitié des dégâts qu'une attaque peut faire (5 % au plus).
pub const TENUE: f64 = 2.5;
pub const DEGATS_MAX: f64 = 5.0;
const SOUFFLE_VITE: f64 = 0.35;
const SOUFFLE_COUP: f64 = 0.5;
/// Une bête qui court longtemps dans une tranchée s'essouffle, de dix à cinquante tuiles.
fn souffle(tuiles: f64) -> f64 {
    borne((tuiles - 10.0) / 40.0, 0.0, 1.0)
}
/// Ce qu'ajoute une génération de piège : des coups plus forts, un piège plus vite prêt, un effet qui dure.
struct Gen {
    dg: f64,
    cad: f64,
    dure: f64,
    frein: f64,
    vaut: f64,
}
const GEN_P: [Gen; 4] = {
    const UN: Gen = Gen {
        dg: 1.0,
        cad: 1.0,
        dure: 1.0,
        frein: 1.0,
        vaut: 1.0,
    };
    [
        UN,
        UN,
        Gen {
            dg: 1.5,
            cad: 0.88,
            dure: 1.3,
            frein: 0.82,
            vaut: 1.6,
        },
        Gen {
            dg: 2.2,
            cad: 0.76,
            dure: 1.6,
            frein: 0.66,
            vaut: 2.6,
        },
    ]
};
/// La demi-longueur de tranchée que couvre un piège.
fn longueur(k: Sorte) -> f64 {
    use Sorte::*;
    match k {
        Goudron => 1.25,
        Pics | Belier | Pilon => 0.85,
        Feu | Gel => 0.98,
        Broyeur => 0.75,
        Cloture => 0.95,
        Acide | Spores => 1.1,
        Catapulte => 0.8,
        Machoires => 0.6,
        Baril => 0.9,
        Leurre => 1.0,
        Barricade => 0.0,
        Dards => 3.2,
        Fleau => 0.7,
        Laser => 1.2,
    }
}

/// Ce à quoi l'Essaim s'est endurci : une famille de tourelles ou un piège.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dur {
    Tir(Famille),
    Piege(Sorte),
}
impl Dur {
    pub fn lu(s: &str) -> Option<Self> {
        famille(s)
            .map(Dur::Tir)
            .or_else(|| SORTES.iter().find(|q| q.1 == s).map(|q| Dur::Piege(q.0)))
    }
    pub fn nom(self) -> &'static str {
        match self {
            Dur::Tir(f) => FAMILLES[f as usize].1,
            Dur::Piege(k) => k.nom(),
        }
    }
}
/// Où est montée une tourelle : un bastion de la colonie, ou le bord d'une tuile creusée.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PlaceTour {
    Bastion(usize),
    Bord(usize),
}
impl PlaceTour {
    pub fn lu(s: &str) -> Option<Self> {
        let (t, n) = s.split_at_checked(1)?;
        let n = n.parse().ok()?;
        match t {
            "b" if n < ANGLES.len() => Some(PlaceTour::Bastion(n)),
            "d" if n < NB => Some(PlaceTour::Bord(n)),
            _ => None,
        }
    }
    pub fn cle(self) -> String {
        match self {
            PlaceTour::Bastion(i) => format!("b{i}"),
            PlaceTour::Bord(c) => format!("d{c}"),
        }
    }
}
/// Les huit bastions de la colonie.
pub const ANGLES: [f64; 8] = [138.0, 114.0, 66.0, 42.0, -42.0, -66.0, -114.0, -138.0];

/// Ce que la colonie oppose à une attaque.
#[derive(Debug, Clone, Default)]
pub struct Colonie {
    /// Les tourelles, dans l'ordre de leurs lignes : la famille, et ce que vaut leur puissance (1 : 30 de puissance).
    pub parc: Vec<(Famille, f64)>,
    /// Où chacune est montée (son rang dans le parc).
    pub poses: Vec<(PlaceTour, usize)>,
    /// Le module de chaque ligne de trois.
    pub lignes: Vec<Module>,
    pub bouclier: f64,
    /// Les munitions, par famille (kg).
    pub mun: [f64; 5],
    pub dur: Option<Dur>,
    pub unites: Vec<Engage>,
    pub bunkers: Vec<EtatBunker>,
}
impl Default for Module {
    fn default() -> Self {
        M0
    }
}
/// Une tourelle montée.
#[derive(Debug, Clone)]
pub struct Tour {
    /// Son rang dans le parc.
    pub t: usize,
    pub g: Famille,
    pub m: Module,
    pub x: f64,
    pub z: f64,
    pub portee: f64,
    pub dg: f64,
    pub cad: f64,
    pub kg: f64,
    /// Le temps d'un rechargement ; zéro : personne ne la ravitaille.
    pub rav: f64,
    pub rech: f64,
    pub cible: Option<usize>,
    pub ch: f64,
    pub tues: u32,
    att: f64,
}
pub fn tourelles(d: &Colonie, t: &Terrain) -> Vec<Tour> {
    let mut poses = d.poses.clone();
    poses.sort();
    let mut l = Vec::new();
    for (p, rang) in poses {
        let Some(&(g, vaut)) = d.parc.get(rang) else {
            continue;
        };
        let (x, z, haut, rav) = match p {
            PlaceTour::Bastion(i) => {
                let q = ANGLES[i] * PI / 180.0;
                let r = BASE_R * 0.93;
                (BASE_X + cos(q) * r, BASE_Z + sin(q) * r, None, RECHARGE.0)
            }
            PlaceTour::Bord(c) => {
                let Some(q) = &t.d[c] else { continue };
                let Some(e) = q.tourelle() else { continue };
                let (x, z) = mil(c);
                let depot = (0..6).any(|k| {
                    let v = voisine(c, k);
                    v >= 0
                        && t.d[v as usize]
                            .as_ref()
                            .is_some_and(|q| q.o == Ouvrage::Depot)
                });
                (
                    x + e.0,
                    z + e.1,
                    Some(if q.o == Ouvrage::Poste { 2.0 } else { 1.0 }),
                    if depot { RECHARGE.1 } else { 0.0 },
                )
            }
        };
        let m = d.lignes.get(rang / 3).copied().unwrap_or(M0);
        let (s, coups) = &TIRS[g as usize];
        l.push(Tour {
            t: rang,
            g,
            m,
            x,
            z,
            portee: s.portee * haut.map_or(HAUTEUR, |h| 1.0 + 0.15 * h),
            dg: s.dg * vaut * m.puis,
            cad: s.cad / m.tirs,
            kg: (CHARGEUR / coups) * m.mun / m.tirs,
            rav,
            rech: 0.3 + l.len() as f64 * 0.13,
            cible: None,
            ch: 0.0,
            tues: 0,
            att: 0.0,
        });
    }
    l
}

/// Une part d'une attaque : n créatures d'une sorte, à partir de t, étalées sur `dure`.
#[derive(Debug, Clone)]
pub struct Vague {
    pub g: usize,
    pub n: usize,
    pub t: f64,
    pub dure: f64,
    /// Le groupe auquel elle appartient.
    pub ent: usize,
    pub gal: bool,
    pub cote: usize,
    pub route: Option<Rc<Chemin>>,
    pub autres: Vec<Rc<Chemin>>,
    /// D2089 : ce qui vole sort d'ici, et non du bord du ciel.
    pub de: Option<(f64, f64)>,
    /// D2084 : ce que valent les points et les coups de chacun ; vide, tous valent 1.
    pub x: Vec<(f64, f64)>,
}
/// D2084 : un raid se joue pour la base entière : ce qu'un coup lui ôte (en points), ce qui lui reste, et jusqu'où elle tient.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Enjeu {
    pub coup: f64,
    pub etat: f64,
    pub tient: f64,
}
#[derive(Debug, Clone)]
pub struct Attaque {
    pub cuir: f64,
    pub graine: i64,
    pub ciel: &'static Ciel,
    pub raid: bool,
    pub enjeu: Option<Enjeu>,
    pub seisme: Option<f64>,
    pub vagues: Vec<Vague>,
}

/// Une créature pendant la bataille. etat : 0 en marche au loin, 1 en route, 2 à la base, 3 morte.
#[derive(Debug, Clone)]
pub struct Ennemi {
    pub id: usize,
    pub g: usize,
    pub x: f64,
    pub z: f64,
    pub vx: f64,
    pub vz: f64,
    pub pv: f64,
    pub pv0: f64,
    /// Ce que valent ses coups.
    fx: f64,
    pub etat: u8,
    pub alea: f64,
    pub ent: usize,
    pub t0: f64,
    vit: f64,
    a: f64,
    coup: f64,
    rang: f64,
    v: f64,
    lent: f64,
    eng: f64,
    eng_k: f64,
    gele: f64,
    pris: f64,
    fou: f64,
    fou_par: usize,
    jet: f64,
    jv: f64,
    haut: bool,
    ronge: f64,
    mire: f64,
    glu: f64,
    vu: bool,
    prevu: f64,
    las: f64,
    sort: bool,
    cap: f64,
    ca: f64,
    cb: Option<f64>,
    proie: Option<Proie>,
    co: [f64; 18],
    cn: u32,
    r: Option<Rc<Chemin>>,
    pub gal: bool,
    lat: f64,
    voie: f64,
    pub d: f64,
    i: usize,
    vv: Option<f64>,
    tg: Option<f64>,
    sauv: bool,
    th: f64,
    rg: f64,
    wx: f64,
    wz: f64,
    kr: f64,
    kv: f64,
    bloc: f64,
}
impl Ennemi {
    pub fn s(&self) -> &'static Troupe {
        &TROUPES[self.g]
    }
    fn chemin(&self) -> &Rc<Chemin> {
        self.r.as_ref().expect("au sol, une route")
    }
    fn meme(&self, q: &Ennemi) -> bool {
        match (&self.r, &q.r) {
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }
}
/// Ce qui barre la route : un renfort ou un leurre.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Proie {
    Ami(usize),
    Leurre(usize),
}
/// Un piège pendant la bataille.
#[derive(Debug, Clone)]
pub struct Arme {
    pub p: Place,
    feu: f64,
    pret: f64,
    cale: f64,
    pub casse: Option<f64>,
    pub tues: u32,
}
#[derive(Debug, Clone)]
struct Leurre {
    arme: usize,
    x: f64,
    z: f64,
    pv: f64,
    nb: u32,
}
#[derive(Debug, Clone)]
pub struct Bunker {
    pub c: usize,
    pub x: f64,
    pub z: f64,
    pub n: u8,
    pub pv: f64,
    pub pv0: f64,
    l: Vec<(usize, f64)>,
}
#[derive(Debug, Clone, Copy)]
enum Par {
    Tour(usize),
    Ami(usize),
    Piege(usize),
}
#[derive(Debug, Clone)]
struct Obus {
    t: f64,
    w: Par,
    b: usize,
    x: f64,
    z: f64,
    p: f64,
    rate: bool,
    dg: f64,
    zone: f64,
    max: usize,
    flaque: Option<Flaque>,
}
struct Mare {
    x: f64,
    z: f64,
    r: f64,
    dps: f64,
    fin: f64,
    w: Par,
}
struct Epave {
    x: f64,
    z: f64,
    long: f64,
}
struct Vise {
    x: f64,
    z: f64,
    tir: Tir,
    portee: f64,
    cible: Option<usize>,
    garde: bool,
}

pub struct Bataille {
    pub t: f64,
    pub k: Ciel,
    pub e: Vec<Ennemi>,
    pub amis: Vec<Ami>,
    pub bunkers: Vec<Bunker>,
    pub tours: Vec<Tour>,
    pub pg: Vec<Arme>,
    pub fin: f64,
    pub tenue: bool,
    pub tues: usize,
    /// La part de l'attaque abattue, au poids.
    pub part: f64,
    pub arrives: usize,
    pub bou: f64,
    pub degats: f64,
    /// Ce que la Surcharge a coûté, compris dans les dégâts.
    pub usure: f64,
    pub mun: [f64; 5],
    pub brulees: [f64; 5],
    pub tirs: usize,
    pub rates: usize,
    pub combo: u32,
    /// Combien sont tombées sur chaque tuile.
    pub morts: Vec<f32>,
    dur: Option<Dur>,
    raid: bool,
    enjeu: Option<Enjeu>,
    seisme: Option<f64>,
    tremble: bool,
    r: Alea,
    recu: f64,
    leurres: Vec<Leurre>,
    dehors: Vec<Proie>,
    hauts: Vec<usize>,
    flaques: Vec<Mare>,
    obus: Vec<Obus>,
    epaves: Vec<Epave>,
    files: Files,
    poids: f64,
    poids_tues: f64,
    t1: f64,
    tmax: f64,
    tl: Option<f64>,
    tete: Vec<i32>,
    suite: Vec<i32>,
}
/// La grille des voisins : une case d'une unité.
const GRILLE: i64 = 60_000;
fn cle(i: i64, j: i64) -> usize {
    (i * 256 + j + GRILLE).clamp(0, 2 * GRILLE + 60_000 - 1) as usize
}

impl Bataille {
    pub fn neuve(t: &Terrain, d: &Colonie, a: &Attaque) -> Self {
        let k = *a.ciel;
        let mut r = Alea::neuf(if a.graine == 0 { 1 } else { a.graine });
        let mut mun = d.mun;
        let mut tours = tourelles(d, t);
        let (mut recu, mut degats) = (1.0, 0.0);
        for (l, m) in d.lignes.iter().enumerate() {
            if tours.iter().any(|w| w.t / 3 == l) {
                recu *= m.recu;
                degats += m.usure;
            }
        }
        // Chacune part avec son chargeur, partagé entre toutes celles de sa famille quand il en manque.
        for (g, stock) in mun.iter_mut().enumerate() {
            let n = tours.iter().filter(|w| w.g as usize == g).count();
            for (i, w) in tours.iter_mut().filter(|w| w.g as usize == g).enumerate() {
                let q = CHARGEUR.min(*stock / (n - i) as f64);
                w.ch = q;
                *stock -= q;
            }
        }
        let pg: Vec<Arme> = t
            .pieges()
            .into_iter()
            .map(|p| Arme {
                p,
                feu: 0.0,
                pret: 0.0,
                cale: 0.0,
                casse: None,
                tues: 0,
            })
            .collect();
        let leurres = pg
            .iter()
            .enumerate()
            .filter(|(_, f)| f.p.p.k == Sorte::Leurre)
            .map(|(i, f)| Leurre {
                arme: i,
                x: f.p.x,
                z: f.p.z,
                pv: LEURRE_PV * GEN_P[f.p.p.n as usize].dg,
                nb: 0,
            })
            .collect();
        let mut bunkers = Vec::new();
        for c in 0..NB {
            if t.d[c].as_ref().is_some_and(|q| q.o == Ouvrage::Bunker) {
                let b = d
                    .bunkers
                    .iter()
                    .find(|b| b.c == c)
                    .copied()
                    .unwrap_or(EtatBunker {
                        c,
                        n: 1,
                        etat: 100.0,
                    });
                let (x, z) = mil(c);
                bunkers.push(Bunker {
                    c,
                    x,
                    z,
                    n: b.n,
                    pv: BUNKER_PV * b.etat / 100.0,
                    pv0: BUNKER_PV,
                    l: Vec::new(),
                });
            }
        }
        let engages: Vec<Engage> = d
            .unites
            .iter()
            .map(|u| match u.poste {
                Poste::Bunker(c) if !bunkers.iter().any(|b| b.c == c && b.pv > 0.0) => Engage {
                    poste: Poste::Base,
                    ..*u
                },
                _ => *u,
            })
            .collect();
        let mut amis = leve(&engages, &|c| lieu(&bunkers, c), k.air != 0.0);
        for w in &mut amis {
            r.tire();
            if let Poste::Bunker(c) = w.u.poste {
                w.dedans = bunkers.iter().position(|b| b.c == c);
            }
            if let (Some(s), Poste::Voie(_)) = (w.s().siege, w.u.poste) {
                w.tir = s;
            }
        }
        let mut b = Bataille {
            t: 0.0,
            k,
            e: Vec::new(),
            amis,
            bunkers,
            tours,
            pg,
            fin: 0.0,
            tenue: false,
            tues: 0,
            part: 0.0,
            arrives: 0,
            bou: d.bouclier,
            degats,
            usure: degats,
            mun,
            brulees: [0.0; 5],
            tirs: 0,
            rates: 0,
            combo: 0,
            morts: vec![0.0; NB],
            dur: if a.raid { None } else { d.dur },
            raid: a.raid,
            enjeu: a.enjeu,
            seisme: a.seisme,
            tremble: false,
            r,
            recu,
            leurres,
            dehors: Vec::new(),
            hauts: Vec::new(),
            flaques: Vec::new(),
            obus: Vec::new(),
            epaves: Vec::new(),
            files: Files::default(),
            poids: 0.0,
            poids_tues: 0.0,
            t1: 0.0,
            tmax: 190.0,
            tl: None,
            tete: vec![-1; (2 * GRILLE + 60_000) as usize],
            suite: Vec::new(),
        };
        for v in &a.vagues {
            b.leve(v, a.cuir);
        }
        for e in &b.e {
            if let Some(r) = &e.r {
                b.tmax = b.tmax.max(e.t0 + 60.0 + r.l / (e.s().v * b.k.sol * 0.55));
            }
        }
        b.suite = vec![-1; b.e.len()];
        b
    }

    fn leve(&mut self, v: &Vague, cuir: f64) {
        let s = &TROUPES[v.g];
        for i in 0..v.n {
            let (px, fx) = v.x.get(i).copied().unwrap_or((1.0, 1.0));
            let pv = s.pv * cuir * (0.92 + 0.16 * self.r.tire()) * px;
            let vit = s.v
                * if s.char {
                    1.0
                } else {
                    0.90 + 0.20 * self.r.tire()
                };
            let alea = self.r.tire();
            let coup = self.r.tire() * s.cad;
            let (fi, n) = (i as f64, v.n as f64);
            let mut e = Ennemi {
                id: self.e.len(),
                g: v.g,
                x: 0.0,
                z: 0.0,
                vx: 0.0,
                vz: 0.0,
                pv,
                pv0: pv,
                fx,
                etat: 0,
                alea,
                ent: v.ent,
                t0: 0.0,
                vit,
                a: 0.0,
                coup,
                rang: fi / 1f64.max(n - 1.0),
                v: 0.0,
                lent: 0.0,
                eng: 0.0,
                eng_k: 1.0,
                gele: 0.0,
                pris: 0.0,
                fou: 0.0,
                fou_par: 0,
                jet: 0.0,
                jv: 0.0,
                haut: false,
                ronge: 0.0,
                mire: 0.0,
                glu: -9.0,
                vu: false,
                prevu: 0.0,
                las: 0.0,
                sort: false,
                cap: 0.0,
                ca: 0.0,
                cb: None,
                proie: None,
                co: [-1e9; 18],
                cn: 0,
                r: None,
                gal: v.gal,
                lat: 0.0,
                voie: 0.0,
                d: 0.0,
                i: 0,
                vv: None,
                tg: None,
                sauv: false,
                th: 0.0,
                rg: 0.0,
                wx: 0.0,
                wz: 0.0,
                kr: 0.0,
                kv: 0.0,
                bloc: 0.0,
            };
            if s.air {
                // Ce qui vole se moque des tranchées : un large front, d'un sixième du ciel, venu de plus loin.
                let u = self.r.tire();
                let w = self.r.tire();
                if let Some((x, z)) = v.de {
                    e.x = x + cos(u * 6.28319) * w * 1.3;
                    e.z = z + sin(u * 6.28319) * w * 1.3;
                } else {
                    let a = angle_cote(v.cote) + (u - 0.5) * if v.n > 1 { 1.25 } else { 0.5 };
                    let l = 25.0 + w * 7.0;
                    e.x = BASE_X + cos(a) * l;
                    e.z = BASE_Z + sin(a) * l;
                }
                e.t0 = v.t + (fi / n) * v.dure;
                e.a = atan2(-(BASE_Z - e.z), BASE_X - e.x);
                e.cap = -e.a;
            } else {
                let mut r = v.route.clone().expect("au sol, une route");
                if !v.autres.is_empty() && !s.char {
                    let u = self.r.tire();
                    if v.autres.len() > 1 {
                        if u >= 0.5 {
                            r = v.autres[if u < 0.8 { 0 } else { 1 }].clone();
                        }
                    } else if u >= 0.65 {
                        r = v.autres[0].clone();
                    }
                }
                e.lat = if s.char {
                    if s.long > 0.7 {
                        0.0
                    } else if i % 2 == 1 {
                        0.43
                    } else {
                        -0.43
                    }
                } else if s.lourd {
                    (alea - 0.5) * 0.4
                } else {
                    (alea - 0.5) * 1.5
                };
                if s.char {
                    e.v = e.vit;
                }
                e.voie = e.lat;
                e.t0 = v.t
                    + if s.char {
                        (i / if s.long > 0.7 { 1 } else { 2 }) as f64 * (s.long * 3.4 / s.v)
                            + (i % 2) as f64 * 0.5
                    } else {
                        (fi / n) * v.dure
                    };
                let p = r.point(0.0, e.lat, Some(0));
                e.x = p.x;
                e.z = p.z;
                e.a = -p.t;
                e.r = Some(r);
            }
            self.t1 = self.t1.max(e.t0);
            self.poids += s.poids;
            self.e.push(e);
        }
    }

    /// Joue jusqu'au bout.
    pub fn joue(&mut self) {
        while self.fin == 0.0 {
            self.pas(0.05);
        }
    }
    pub fn total(&self) -> usize {
        self.e.len()
    }
    /// Ce qui a le plus tué pendant cette attaque, si cela compte vraiment.
    pub fn endurcit(&self) -> Option<Dur> {
        let mut z: Vec<(Dur, u32)> = Vec::new();
        let l = self
            .pg
            .iter()
            .map(|f| (Dur::Piege(f.p.p.k), f.tues))
            .chain(self.tours.iter().map(|w| (Dur::Tir(w.g), w.tues)));
        for (k, n) in l {
            match z.iter_mut().find(|q| q.0 == k) {
                Some(q) => q.1 += n,
                None => z.push((k, n)),
            }
        }
        z.sort_by(|a, b| b.1.cmp(&a.1));
        z.first()
            .filter(|b| b.1 as f64 >= self.e.len() as f64 * 0.12)
            .map(|b| b.0)
    }

    fn part_en_chemin(&self, i: usize) -> bool {
        let e = &self.e[i];
        if !e.s().char {
            return true;
        }
        !self.e.iter().any(|q| {
            q.s().char
                && (q.etat == 1 || q.etat == 2)
                && if q.meme(e) {
                    (q.lat - e.lat).abs() < 0.5 && q.d < e.s().long + q.s().long + 0.7
                } else {
                    hypot(q.x - e.x, q.z - e.z) < e.s().long + q.s().long + 0.5
                }
        })
    }

    pub fn pas(&mut self, dt: f64) {
        if self.fin != 0.0 {
            return;
        }
        self.t += dt;
        let t = self.t;
        if self.seisme.is_some_and(|s| t >= s) && !self.tremble {
            self.tremble = true;
            for f in &mut self.pg {
                if f.p.p.k.lieu() == Lieu::Paroi {
                    f.pret = t + 9.0;
                    f.cale = t + 9.0;
                }
            }
            for e in &mut self.e {
                if e.etat == 1 && !e.s().air {
                    e.lent = 1.6;
                }
            }
        }
        let (mut v, mut ch) = (Vec::new(), Vec::new());
        for i in 0..self.e.len() {
            if self.e[i].etat == 0 && t >= self.e[i].t0 && self.part_en_chemin(i) {
                self.e[i].etat = 1;
            }
            let e = &self.e[i];
            if e.etat == 1 || e.etat == 2 {
                v.push(i);
                if e.s().char {
                    ch.push(i);
                }
            }
        }
        // Les voisins de chaque case, dans l'ordre des créatures.
        let mut cases = Vec::with_capacity(v.len());
        for &i in v.iter().rev() {
            let e = &self.e[i];
            if !e.s().air {
                let k = cle(e.x.floor() as i64 + 60, e.z.floor() as i64 + 60);
                self.suite[i] = self.tete[k];
                self.tete[k] = i as i32;
                cases.push(k);
            }
        }
        self.dehors.clear();
        self.hauts.clear();
        for (i, w) in self.amis.iter_mut().enumerate() {
            if w.pv > 0.0 && w.u.poste.expose() {
                if w.air {
                    self.hauts.push(i);
                } else {
                    w.nb = 0;
                    self.dehors.push(Proie::Ami(i));
                }
            }
        }
        for (i, w) in self.leurres.iter_mut().enumerate() {
            if w.pv > 0.0 {
                w.nb = 0;
                self.dehors.push(Proie::Leurre(i));
            }
        }
        for &i in &v {
            let e = &self.e[i];
            if e.etat > 2 {
                continue;
            }
            if e.s().air {
                self.vole(i, dt);
            } else if e.s().char {
                self.roule(i, dt, &ch);
            } else {
                self.court(i, dt);
            }
        }
        for k in cases {
            self.tete[k] = -1;
        }
        self.toxique(dt, &v);
        self.lumiere(&v);
        self.obus(&v);
        self.pieges(dt, &v);
        for w in 0..self.tours.len() {
            self.tour(w, dt, &v);
        }
        self.troupes(dt, &v);
        let reste = self.e.iter().any(|e| e.etat < 3);
        if (t > self.t1 && !reste)
            || t > self.tmax
            || (self.raid
                && self.tl.is_some_and(|l| t - l > 60.0)
                && !self.e.iter().any(|e| e.s().char && e.etat < 2))
            || self.degats >= self.enjeu.map_or(DEGATS_MAX, |r| r.etat)
        {
            self.finit();
        }
    }
    fn finit(&mut self) {
        self.fin = self.t;
        for w in &self.tours {
            self.mun[w.g as usize] += w.ch;
        }
        self.part = self.poids_tues / self.poids;
        self.tenue = match self.enjeu {
            Some(r) => self.degats < r.tient,
            None => self.degats - self.usure < TENUE,
        };
    }
    /// L'Éclaireur désigne ce qu'il survole. Dans le noir, on ne tire loin que sur ce qui est éclairé.
    fn lumiere(&mut self, v: &[usize]) {
        for w in &self.amis {
            let phare = w.s().phare;
            if phare != 0.0 && w.pv > 0.0 && w.u.poste != Poste::Base {
                for &i in v {
                    let e = &mut self.e[i];
                    if hypot(w.x - e.x, w.z - e.z) < phare {
                        e.mire = self.t + 0.8;
                    }
                }
            }
        }
        if !self.k.noir {
            return;
        }
        for &i in v {
            let e = &self.e[i];
            let pres = |x: f64, z: f64, l: f64| hypot(x - e.x, z - e.z) < l;
            let vu = self.pg.iter().any(|f| match f.p.p.k {
                Sorte::Feu => pres(f.p.x, f.p.z, 3.6),
                Sorte::Cloture => pres(f.p.x, f.p.z, 2.2),
                _ => false,
            }) || self.amis.iter().any(|w| {
                w.pv > 0.0 && pres(w.x, w.z, if w.u.poste == Poste::Base { 2.6 } else { 3.6 })
            }) || self
                .bunkers
                .iter()
                .any(|b| b.pv > 0.0 && pres(b.x, b.z, 5.0));
            self.e[i].vu = vu;
        }
    }
    fn voit(&self, d: f64, e: &Ennemi) -> bool {
        d <= self.k.vue || (self.k.noir && e.vu) || e.mire > self.t
    }

    /// Ce qui vole : les Ailés et les Bombardiers tournent autour de la base, les Chasseurs passent et repassent.
    fn vole(&mut self, i: usize, dt: f64) {
        let e = &mut self.e[i];
        let s = e.s();
        let (x, z) = (BASE_X - e.x, BASE_Z - e.z);
        let l = pas_nul(hypot(x, z), 1.0);
        let mut v = e.vit * if self.k.air == 0.0 { 0.5 } else { self.k.air };
        let (vx, vz);
        let mut arrive = false;
        if s.passe {
            if if e.sort {
                l > 12.0 + e.alea * 3.0
            } else {
                l < 2.2
            } {
                e.sort = !e.sort;
            }
            let but = atan2(z, x);
            let w = if e.sort {
                if l < 7.0 {
                    0.0
                } else {
                    tourne(but + if e.alea < 0.5 { 1.5 } else { -1.5 } - e.cap) * 0.5
                }
            } else {
                tourne(but + (e.alea - 0.5) * 0.3 - e.cap)
            };
            e.cap += borne(w, -1.7 * dt, 1.7 * dt);
            vx = cos(e.cap);
            vz = sin(e.cap);
            arrive = l < DOME + 4.5 && !e.sort && e.etat == 1;
        } else if l > DOME + 0.9 + e.alea * 0.8 {
            let w = sin(self.t * 0.6 + e.alea * 6.28) * 0.45 * borne((l - 9.0) / 9.0, 0.0, 1.0);
            let (c, n) = (cos(w), sin(w));
            vx = (x * c - z * n) / l;
            vz = (x * n + z * c) / l;
            e.etat = 1;
        } else {
            arrive = e.etat == 1;
            let s = if e.alea < 0.5 { 1.0 } else { -1.0 };
            vx = z / l * s * 0.5;
            vz = -x / l * s * 0.5;
            v *= 0.6;
        }
        let k = 1.0 - exp(-dt * if s.passe { 12.0 } else { 7.0 });
        e.vx += (vx * v - e.vx) * k;
        e.vz += (vz * v - e.vz) * k;
        e.x += e.vx * dt;
        e.z += e.vz * dt;
        e.a = atan2(-e.vz, e.vx);
        e.v = v;
        if arrive {
            self.arrive(i);
        }
        if !self.bunkers.is_empty() {
            self.crache(i, dt);
        }
        if !self.hauts.is_empty() {
            self.e[i].ca -= dt;
            if self.e[i].ca <= 0.0 {
                let e = &self.e[i];
                let w = self
                    .hauts
                    .iter()
                    .copied()
                    .find(|&w| hypot(self.amis[w].x - e.x, self.amis[w].z - e.z) < 2.6);
                if let Some(w) = w {
                    self.e[i].ca = s.cad * (0.9 + 0.3 * self.r.tire());
                    self.blesse(w, s.coup * self.e[i].fx * 1.4);
                }
            }
        }
        if self.e[i].etat == 2 && !self.e[i].sort {
            self.frappe_base(i, dt);
        }
    }
    /// Un coup porté à une unité ; perdue, elle manque à l'attaque suivante.
    fn blesse(&mut self, w: usize, d: f64) {
        let w = &mut self.amis[w];
        w.pv -= d;
        if w.pv <= 0.0 {
            w.perdu = Some(self.t);
        }
    }
    /// Ce qui tire de loin ou vole crache sur un bunker en passant, sans s'arrêter ; trois à la fois au plus.
    fn crache(&mut self, i: usize, dt: f64) {
        let s = self.e[i].s();
        let cb = match self.e[i].cb {
            Some(c) => c,
            None => self.r.tire() * s.cad,
        } - dt;
        self.e[i].cb = Some(cb);
        if cb > 0.0 {
            return;
        }
        let l = s.portee.max(2.6) + 0.5;
        let (id, x, z, t) = (i, self.e[i].x, self.e[i].z, self.t);
        for (j, b) in self.bunkers.iter_mut().enumerate() {
            if b.pv <= 0.0
                || (b.n > 2 && b.pv > b.pv0 * BUNKER_CACHE / 100.0)
                || hypot(b.x - x, b.z - z) > l
            {
                continue;
            }
            b.l.retain(|q| q.1 > t && q.0 != id);
            if b.l.len() > 2 {
                continue;
            }
            self.e[i].cb = Some(s.cad * (0.9 + 0.3 * self.r.tire()));
            b.l.push((id, t + s.cad * 1.3));
            b.pv -= s.coup * self.e[i].fx * 1.25 * if b.n > 1 { 0.4 } else { 1.0 };
            if b.pv <= 0.0 {
                b.pv = 0.0;
                for w in &mut self.amis {
                    if w.dedans == Some(j) && w.pv > 0.0 {
                        w.pv = 0.0;
                        w.perdu = Some(t);
                    }
                }
            }
            return;
        }
    }
    fn arrive(&mut self, i: usize) {
        self.e[i].etat = 2;
        self.arrives += 1;
        self.tl = Some(self.t);
    }
    fn frappe_base(&mut self, i: usize, dt: f64) {
        let e = &mut self.e[i];
        e.coup -= dt;
        if e.coup > 0.0 {
            return;
        }
        let s = e.s();
        e.coup = s.cad * (0.85 + 0.3 * self.r.tire());
        let mut d = s.coup * e.fx * (1.0 - SOUFFLE_COUP * e.las);
        if let Some(r) = self.enjeu {
            // D2084 : un point de bouclier vaut un point de la base.
            let p = d * r.coup;
            let q = self.bou.min(p);
            self.bou -= q;
            d *= 1.0 - q / p.max(1e-9);
        } else if self.bou > 0.0 {
            let q = self.bou.min(d * 0.25);
            self.bou -= q;
            d -= q * 4.0;
        }
        if d > 0.0 {
            // Le bouclier est tombé : ce qui s'abritait derrière se bat à découvert, et prend sa part des coups.
            if self.bou <= 0.0 && self.r.tire() < 0.35 {
                let e = &self.e[i];
                let (mut b, mut m) = (None, 5.0);
                for (j, w) in self.amis.iter().enumerate() {
                    if w.pv > 0.0 && w.u.poste == Poste::Base && (!w.air || s.air) {
                        let l = hypot(w.x - e.x, w.z - e.z);
                        if l < m {
                            m = l;
                            b = Some(j);
                        }
                    }
                }
                if let Some(b) = b {
                    self.blesse(b, d * 1.2);
                    return;
                }
            }
            self.degats = match self.enjeu {
                Some(r) => r.etat.min(self.degats + d * r.coup * self.recu),
                None => DEGATS_MAX.min(self.degats + d * 0.0055 * self.recu),
            };
        }
    }
    fn ou_est(&self, p: Proie) -> (f64, f64, u32) {
        match p {
            Proie::Ami(i) => (self.amis[i].x, self.amis[i].z, self.amis[i].nb),
            Proie::Leurre(i) => (self.leurres[i].x, self.leurres[i].z, self.leurres[i].nb),
        }
    }
    /// Un renfort en travers de la route est une proie : on s'arrête pour lui.
    fn proie(&mut self, i: usize, portee: f64) -> Option<Proie> {
        if self.dehors.is_empty() {
            return None;
        }
        let e = &self.e[i];
        let (mut b, mut m) = (None, portee);
        for &w in &self.dehors {
            let (x, z, nb) = self.ou_est(w);
            let d = hypot(x - e.x, z - e.z);
            if d < m && (nb < 9 || e.proie == Some(w)) {
                m = d;
                b = Some(w);
            }
        }
        match b {
            Some(Proie::Ami(j)) => self.amis[j].nb += 1,
            Some(Proie::Leurre(j)) => self.leurres[j].nb += 1,
            None => {}
        }
        self.e[i].proie = b;
        b
    }
    fn frappe_proie(&mut self, i: usize, w: Proie, dt: f64) {
        let e = &mut self.e[i];
        e.coup -= dt;
        if e.coup > 0.0 {
            return;
        }
        let s = e.s();
        e.coup = s.cad * (0.85 + 0.3 * self.r.tire());
        // Un canon balaie un leurre en quelques obus.
        let d = s.coup
            * e.fx
            * if s.char {
                if matches!(w, Proie::Leurre(_)) {
                    9.0
                } else {
                    1.6
                }
            } else {
                1.9 * (1.0 - SOUFFLE_COUP * e.las)
            };
        match w {
            Proie::Ami(j) => self.blesse(j, d),
            Proie::Leurre(j) => {
                let l = &mut self.leurres[j];
                l.pv -= d;
                if l.pv <= 0.0 {
                    self.pg[l.arme].casse = Some(self.t);
                }
            }
        }
    }

    /// Les insectes : ils remplissent la route, se bousculent, puis se répandent autour du bouclier.
    fn court(&mut self, i: usize, dt: f64) {
        let e = &mut self.e[i];
        let s = e.s();
        if e.etat == 1 {
            let d0 = e.chemin().d0;
            e.las = souffle((e.d - d0) / P);
        }
        let mut v = e.vit * self.k.sol * (1.0 - SOUFFLE_VITE * e.las);
        e.lent = 0f64.max(e.lent - dt);
        if e.lent > 0.0 {
            v *= if s.lourd { 0.72 } else { 0.45 };
        }
        if e.eng > 0.0 {
            e.eng -= dt;
            v *= if s.lourd { 0.7 } else { 0.5 } * e.eng_k;
        }
        if e.gele > 0.0 || e.pris > 0.0 {
            e.gele = 0f64.max(e.gele - dt);
            e.pris = 0f64.max(e.pris - dt);
            v = 0.0;
            e.vv = Some(0.0);
        }
        let (mut ox, mut oz) = (0.0, 0.0);
        let (mut pres, mut pl) = (None, 0.95);
        let e = &self.e[i];
        let fou = e.fou > 0.0;
        let (ci, cj) = (e.x.floor() as i64 + 60, e.z.floor() as i64 + 60);
        for a in ci - 1..=ci + 1 {
            for b in cj - 1..=cj + 1 {
                let mut n = self.tete[cle(a, b)];
                while n >= 0 {
                    let j = n as usize;
                    n = self.suite[j];
                    if j == i {
                        continue;
                    }
                    let q = &self.e[j];
                    let (x, z) = (e.x - q.x, e.z - q.z);
                    let ra = s.r + q.s().r;
                    if !fou && (x.abs() > ra || z.abs() > ra) {
                        continue;
                    }
                    let l = pas_nul(hypot(x, z), 0.01);
                    if fou && l < pl && q.fou <= 0.0 {
                        pl = l;
                        pres = Some(j);
                    }
                    if l < ra {
                        let f = ((ra - l) / ra) * if s.lourd && !q.s().lourd { 0.15 } else { 1.25 };
                        ox += (x / l) * f;
                        oz += (z / l) * f;
                    }
                }
            }
        }
        for &w in &self.dehors {
            let (wx, wz, _) = self.ou_est(w);
            let (x, z) = (e.x - wx, e.z - wz);
            let l = pas_nul(hypot(x, z), 0.01);
            let ra = 0.52 + s.r;
            if l < ra {
                ox += x / l * (ra - l) * 3.0;
                oz += z / l * (ra - l) * 3.0;
            }
        }
        if fou {
            self.e[i].fou -= dt;
            v *= 0.15;
            if let Some(p) = pres {
                let f = self.e[i].fou_par;
                self.pique(f, p, 30.0 * dt);
            }
        }
        let m = hypot(ox, oz);
        if m > 1.3 {
            ox *= 1.3 / m;
            oz *= 1.3 / m;
        }
        let (ax, az) = (self.e[i].x, self.e[i].z);
        if self.e[i].etat == 1 {
            if s.portee != 0.0 && !self.bunkers.is_empty() {
                self.crache(i, dt);
            }
            let portee = if s.portee == 0.0 { 0.85 } else { s.portee };
            if let Some(p) = self.proie(i, portee + s.r + 0.3) {
                v = 0.0;
                self.frappe_proie(i, p, dt);
            }
            let t = self.t;
            let e = &mut self.e[i];
            let v0 = e.vv.unwrap_or(v);
            let mut vv = v0 + (v - v0) * (1.0 - exp(-dt * 7.0));
            if e.jet > 0.0 {
                e.jet -= dt;
                vv = -if e.jv == 0.0 { 6.4 } else { e.jv };
                if e.jet <= 0.0 {
                    e.jv = 0.0;
                    e.haut = false;
                    vv = 0.0;
                }
            }
            e.vv = Some(vv);
            let tg = e.tg.unwrap_or(-e.a);
            let (c, n) = (cos(tg), sin(tg));
            let large = if e.sauv { 1.7 } else { 1.0 };
            e.d += (vv + (ox * c + oz * n) * 2.0) * dt;
            let but = e.voie * large + sin(t * 0.7 + e.alea * 40.0) * 0.16 * large;
            e.lat += (but - e.lat) * 1f64.min(dt * 1.1) + (-ox * n + oz * c) * 2.2 * dt;
            let h = (0.86 - s.r * 0.5) * large;
            e.lat = borne(e.lat, -h, h);
            if e.d < 0.0 {
                e.d = 0.0;
            }
            let r = e.r.clone().expect("au sol, une route");
            let p = r.point(e.d, e.lat, Some(e.i));
            e.i = p.i;
            e.x = p.x;
            e.z = p.z;
            e.tg = Some(p.t);
            e.sauv = p.w;
            let d = hypot(e.x - BASE_X, e.z - BASE_Z);
            if if s.portee != 0.0 {
                d < DOME + s.portee * (0.35 + 0.6 * e.alea)
            } else {
                e.d >= r.l - 0.45 - s.r
            } {
                self.arrive(i);
                let n = self.arrives as f64;
                let e = &mut self.e[i];
                e.th = atan2(e.z - BASE_Z, e.x - BASE_X)
                    + (e.alea - 0.5) * 2.5f64.min(0.5 + n * 0.022);
                e.rg = DOME + s.r + 0.06;
            }
        } else {
            let e = &mut self.e[i];
            let (mut vx, mut vz) = (0.0, 0.0);
            if s.portee != 0.0 {
                v = 0.0;
            } else {
                let (x, z) = (e.x - BASE_X, e.z - BASE_Z);
                let l = pas_nul(hypot(x, z), 1.0);
                let a = atan2(z, x);
                let d = tourne(e.th - a);
                vx = x / l * (e.rg - l) * 2.4 - sin(a) * borne(d * 4.0, -1.0, 1.0);
                vz = z / l * (e.rg - l) * 2.4 + cos(a) * borne(d * 4.0, -1.0, 1.0);
                let q = hypot(vx, vz);
                if q > 1.0 {
                    vx /= q;
                    vz /= q;
                }
                v *= 0.75;
            }
            let k = 1.0 - exp(-dt * 7.0);
            e.wx += (vx * v - e.wx) * k;
            e.wz += (vz * v - e.wz) * k;
            e.x += (e.wx + ox * 2.0) * dt;
            e.z += (e.wz + oz * 2.0) * dt;
            let (x, z) = (e.x - BASE_X, e.z - BASE_Z);
            let l = pas_nul(hypot(x, z), 1.0);
            let q = DOME + s.r * 0.8;
            if l < q {
                e.x = BASE_X + (x / l) * q;
                e.z = BASE_Z + (z / l) * q;
            } else if s.portee == 0.0 {
                // La douve a une paroi : on n'en sort pas.
                let h = hexa(x, z);
                let m = DOUVE_A - s.r * 0.6;
                if h > m {
                    e.x = BASE_X + x * m / h;
                    e.z = BASE_Z + z * m / h;
                }
            }
            self.frappe_base(i, dt);
        }
        let e = &mut self.e[i];
        e.vx = (e.x - ax) / dt;
        e.vz = (e.z - az) / dt;
        e.v = hypot(e.vx, e.vz);
    }

    /// Les véhicules : chacun tient sa voie, garde ses distances, ralentit au virage, contourne une épave.
    fn roule(&mut self, i: usize, dt: f64, ch: &[usize]) {
        let sol = self.k.sol;
        let e = &mut self.e[i];
        let s = e.s();
        let r = e.r.clone().expect("au sol, une route");
        let (c, n) = (cos(e.a), -sin(e.a));
        let dist = hypot(e.x - BASE_X, e.z - BASE_Z);
        let but = DOME + s.portee * (0.30 + 0.52 * e.rang);
        let kk = |j: usize| (r.k[j.min(r.n - 1)] as f64).abs();
        e.kv = kk(e.i).max(kk(e.i + 3)).max(kk(e.i + 6));
        let mut vm = e.vit * sol / (1.0 + e.kr.abs() * 1.1);
        e.lent = 0f64.max(e.lent - dt);
        if e.lent > 0.0 {
            vm *= 0.6;
        }
        if e.eng > 0.0 {
            e.eng -= dt;
            vm *= 0.6 * e.eng_k;
        }
        if e.gele > 0.0 || e.pris > 0.0 {
            e.gele = 0f64.max(e.gele - dt);
            e.pris = 0f64.max(e.pris - dt);
            vm = 0.0;
        }
        if dist <= but || e.d >= r.l - 0.8 {
            vm = 0.0;
        }
        if e.etat == 1 && dist < DOME + s.portee * 0.95 {
            self.arrive(i);
        }
        if self.e[i].etat == 1 && !self.bunkers.is_empty() {
            self.crache(i, dt);
        }
        let pr = self.proie(i, s.portee * 0.95);
        if pr.is_some() {
            vm = 0.0;
        }
        let e = &self.e[i];
        for &j in ch {
            let q = &self.e[j];
            if j == i || q.etat > 2 {
                continue;
            }
            let (x, z) = (q.x - e.x, q.z - e.z);
            let file = q.meme(e);
            let av = if file {
                (q.d - e.d) * borne(1.0 - e.lat * e.kr, 0.5, 1.0)
            } else {
                x * c + z * n
            };
            if !(0.0..=5.0).contains(&av) || (file && av == 0.0 && j > i) {
                continue;
            }
            let serre = file && e.kv.max(q.kv) > 0.2;
            let ecart = if file { q.lat - e.lat } else { -x * n + z * c }.abs();
            let large = (s.r + q.s().r) * 0.92
                + if file {
                    q.s().long * 0.5f64.min(sin(q.a + q.tg.unwrap_or(-q.a)).abs())
                } else {
                    0.0
                };
            if !serre && ecart > large {
                continue;
            }
            let face = if file {
                0.0
            } else {
                -x * cos(q.a) + z * sin(q.a)
            };
            if face > 0.0 && tourne(q.a - e.a).abs() > 0.5 && j > i {
                continue;
            }
            vm = vm.min(
                0f64.max(av - s.long - q.s().long - 0.28 - 0.9 * 0.5f64.min(e.kv.max(q.kv))) * 1.5,
            );
        }
        // Un voisin à sa hauteur : on braque à peine, sinon l'arrière balaie sa voie.
        let flanc = ch.iter().any(|&j| {
            let q = &self.e[j];
            j != i
                && q.etat < 3
                && q.meme(e)
                && (q.d - e.d).abs() < (s.long + q.s().long) * 1.25
                && (q.lat - e.lat).abs() < 1.2
        });
        // Une épave barre la voie : on passe par l'autre.
        let mut voie = e.voie;
        for q in &self.epaves {
            let (x, z) = (q.x - e.x, q.z - e.z);
            let av = x * c + z * n;
            if av < -q.long - s.long || av > 3.4 {
                continue;
            }
            let l = e.lat + (-x * n + z * c);
            if l.abs() > 1.1 {
                continue;
            }
            if (l - voie).abs() < s.r + 0.38 {
                voie = if l > 0.0 {
                    (-0.35f64).min(l - s.r - 0.44)
                } else {
                    0.35f64.max(l + s.r + 0.44)
                };
                vm = vm.min(e.vit * 0.55);
            }
        }
        voie = borne(voie, -0.60, 0.60);
        // Changer de voie se fait quand elle est libre : on lève le pied et on attend son tour, sans monter sur le voisin.
        let mut bloc = e.bloc;
        if (voie - e.lat).abs() > 0.06 && e.bloc <= 5.0 {
            let mut gene = false;
            for &j in ch {
                let q = &self.e[j];
                if j == i || q.etat > 2 || !q.meme(e) {
                    continue;
                }
                let av = q.d - e.d;
                let l = (s.long + q.s().long) * 1.05 + 0.12;
                let w = (s.r + q.s().r) * 0.95;
                if av.abs() > l
                    || (q.lat - voie).abs() > w && (q.lat - e.lat) * (voie - e.lat) <= 0.0
                {
                    continue;
                }
                if signe(q.lat - e.lat) != signe(voie - e.lat) || (q.lat - e.lat).abs() < 0.02 {
                    continue;
                }
                if (q.lat - voie).abs() > w {
                    continue;
                }
                gene = true;
                voie = if signe(voie - e.lat) > 0.0 {
                    voie.min(e.lat.max(q.lat - w))
                } else {
                    voie.max(e.lat.min(q.lat + w))
                };
                vm = if av > -0.1 || q.v < 0.05 {
                    vm.min(0f64.max(q.v - 0.5))
                } else {
                    vm.min(e.vit * 0.3)
                };
            }
            bloc = if gene && e.v < 0.05 {
                e.bloc + dt
            } else if gene {
                e.bloc
            } else {
                0.0
            };
        }
        let e = &mut self.e[i];
        e.bloc = bloc;
        e.v += borne(vm - e.v, -3.2 * dt, 1.1 * dt);
        if e.v < 0.004 {
            e.v = 0.0;
        }
        let th = tourne(-e.a - e.tg.unwrap_or(-e.a));
        e.lat += e.v * sin(th) * dt;
        e.d += e.v * cos(th) * dt / 0.6f64.max(1.0 - e.lat * e.kr);
        let (ax, az) = (e.x, e.z);
        let p = r.point(e.d, e.lat, Some(e.i));
        e.i = p.i;
        e.x = p.x;
        e.z = p.z;
        e.kr = p.k;
        e.tg = Some(p.t);
        e.vx = (e.x - ax) / dt;
        e.vz = (e.z - az) / dt;
        if e.v > 0.03 {
            let b = if flanc { 0.04 } else { 0.5 };
            let cap = -(p.t + atan(borne((voie - e.lat) * 1.5, -b, b)));
            let m = e.v / s.long * 1.25 * dt;
            e.a += borne(tourne(cap - e.a), -m, m);
        }
        if let Some(p) = pr {
            self.frappe_proie(i, p, dt);
        } else if self.e[i].etat == 2 {
            self.frappe_base(i, dt);
        }
    }

    /// Le meilleur ennemi à portée.
    fn vise(&self, o: &Vise, v: &[usize], air: bool, sol: bool) -> Option<usize> {
        let (mut b, mut m) = (None, -1e9);
        for &i in v {
            let e = &self.e[i];
            let s = e.s();
            if sol && s.air {
                continue;
            }
            let d = hypot(e.x - o.x, e.z - o.z);
            if d > o.portee || !self.voit(d, e) || (o.tir.min != 0.0 && d < o.tir.min && !s.air) {
                continue;
            }
            if e.prevu >= e.pv && o.tir.g != Famille::Siege {
                continue;
            }
            let k = armure(o.tir.g, s.arm);
            let mut n = k * 2.0 - d * 0.25
                + if e.etat == 2 { 1.6 } else { 0.0 }
                + if o.cible == Some(i) {
                    if o.garde {
                        50.0
                    } else {
                        0.8
                    }
                } else {
                    0.0
                }
                + if air && s.air { 6.0 } else { 0.0 };
            if o.tir.zone != 0.0 {
                let q = v
                    .iter()
                    .filter(|&&j| {
                        let u = &self.e[j];
                        u.s().air == s.air
                            && (u.x - e.x).abs() < o.tir.zone
                            && (u.z - e.z).abs() < o.tir.zone
                    })
                    .count();
                n += q.min(12) as f64 * 0.7 - if s.air { 6.0 } else { 0.0 };
            }
            if n > m {
                m = n;
                b = Some(i);
            }
        }
        b
    }
    fn tour(&mut self, i: usize, dt: f64, v: &[usize]) {
        let w = &mut self.tours[i];
        let g = w.g as usize;
        // Le chargeur vide : la base et les dépôts le remplacent, tant que la famille a du stock.
        if w.ch < w.kg * 0.99 {
            if w.rav != 0.0 && self.mun[g] > w.kg {
                w.att += dt;
                if w.att >= w.rav {
                    let q = CHARGEUR.min(self.mun[g]);
                    self.mun[g] -= q;
                    w.ch += q;
                    w.att = 0.0;
                    w.rech = 0.2;
                }
            }
            return;
        }
        w.rech -= dt;
        if w.rech > 0.0 {
            return;
        }
        let tir = TIRS[g].0;
        let w = &self.tours[i];
        let b = self.vise(
            &Vise {
                x: w.x,
                z: w.z,
                tir,
                portee: w.portee,
                cible: w.cible,
                garde: w.m.garde,
            },
            v,
            false,
            false,
        );
        let w = &mut self.tours[i];
        w.cible = b;
        let Some(b) = b else {
            w.rech = 0.12;
            return;
        };
        w.rech = w.cad * (0.94 + 0.12 * self.r.tire());
        w.ch -= w.kg;
        self.brulees[g] += w.kg;
        self.tirs += 1;
        let d = hypot(self.e[b].x - w.x, self.e[b].z - w.z);
        let vol = match w.g {
            Famille::Siege => d / 11.0,
            Famille::Chaos => d / 14.0,
            Famille::Normale => d / 26.0,
            _ => 0.06,
        };
        let du = if self.dur == Some(Dur::Tir(w.g)) && self.e[b].s().insecte {
            DUR
        } else {
            1.0
        };
        let dg = w.dg * du;
        self.lance(Par::Tour(i), b, Tir { dg, ..tir }, vol, None);
    }
    fn lance(&mut self, w: Par, b: usize, tir: Tir, vol: f64, flaque: Option<Flaque>) {
        let rate = self.r.tire() > self.k.tir;
        let e = &mut self.e[b];
        let (mut x, mut z) = (e.x + e.vx * vol, e.z + e.vz * vol);
        if rate {
            self.rates += 1;
            let a = self.r.tire() * 6.283;
            x += cos(a) * 1.1;
            z += sin(a) * 1.1;
        }
        let p = tir.dg * armure(tir.g, e.s().arm);
        if !rate {
            e.prevu += p;
        }
        self.obus.push(Obus {
            t: self.t + vol,
            w,
            b,
            x,
            z,
            p,
            rate,
            dg: tir.dg,
            zone: tir.zone,
            max: tir.max,
            flaque,
        });
    }
    fn frappe(&mut self, i: usize, mut d: f64, par: Par) {
        let e = &mut self.e[i];
        let s = e.s();
        if e.etat > 2 {
            return;
        }
        if e.gele > 0.0 {
            d *= 1.6;
        }
        if e.mire > self.t {
            d *= 1.08;
        }
        if e.ronge > self.t {
            d *= if s.lourd || s.char { 1.6 } else { 1.35 };
        }
        e.pv -= d;
        if e.pv > 0.0 {
            return;
        }
        e.etat = 3;
        self.tues += 1;
        self.poids_tues += s.poids;
        match par {
            Par::Tour(j) => self.tours[j].tues += 1,
            Par::Ami(j) => self.amis[j].tues += 1,
            Par::Piege(j) => self.pg[j].tues += 1,
        }
        let c = cel(e.x, e.z);
        if c >= 0 && !s.air {
            self.morts[c as usize] += if s.lourd { 4.0 } else { 1.0 };
        }
        if s.char {
            self.epaves.push(Epave {
                x: e.x,
                z: e.z,
                long: s.long,
            });
        }
    }

    /// Les troupes de la colonie : chacune tient son poste et tire à sa façon.
    fn troupes(&mut self, dt: f64, v: &[usize]) {
        let bk = &self.bunkers;
        mene(
            &mut self.amis,
            dt,
            Some((&self.e, v)),
            self.k.sol,
            self.k.air,
            &mut self.files,
            &|c| lieu(bk, c),
        );
        for i in 0..self.amis.len() {
            let w = &mut self.amis[i];
            if w.pv <= 0.0 {
                continue;
            }
            let s = w.s();
            if s.soigne {
                self.repare(i, dt);
                continue;
            }
            if s.vite != 0.0 {
                w.ch = 0f64.max(w.ch - dt * 0.35);
            }
            w.rech -= dt;
            if w.rech > 0.0 {
                continue;
            }
            let w = &self.amis[i];
            let tir = w.tir;
            let b = self.vise(
                &Vise {
                    x: w.x,
                    z: w.z,
                    tir,
                    portee: tir.portee * if w.dedans.is_some() { 1.25 } else { 1.0 },
                    cible: w.cible,
                    garde: false,
                },
                v,
                w.air,
                s.sol,
            );
            let w = &mut self.amis[i];
            let Some(b) = b else {
                w.rech = 0.15;
                w.cible = None;
                continue;
            };
            let e = &self.e[b];
            if w.air && !s.sol && tourne(atan2(e.z - w.z, e.x - w.x) - w.cap).abs() > 0.85 {
                w.rech = 0.1;
                continue;
            }
            w.cible = Some(b);
            if s.vite != 0.0 {
                w.ch = 1f64.min(w.ch + 0.14);
            }
            w.rech = if s.vite != 0.0 {
                s.tir.cad + (s.vite - s.tir.cad) * w.ch
            } else {
                tir.cad
            } * (0.9 + 0.2 * self.r.tire());
            let d = hypot(e.x - w.x, e.z - w.z);
            let dg = tir.dg
                * w.u.x.1
                * if e.s().air && s.chasse != 0.0 {
                    s.chasse
                } else {
                    1.0
                }
                * w.dedans
                    .map_or(1.0, |b| BUNKER_APPUI[self.bunkers[b].n as usize]);
            let vol = if s.sol {
                0.55
            } else if tir.g == Famille::Siege {
                d / 11.0
            } else if s.flaque.is_some() {
                d / 12.0
            } else {
                d / 24.0
            };
            self.lance(Par::Ami(i), b, Tir { dg, ..tir }, vol, s.flaque);
        }
    }
    /// Le Réparateur : une pièce changée à la fois, sur le plus abîmé de ses voisins, engin ou bunker.
    fn repare(&mut self, i: usize, dt: f64) {
        let w = &mut self.amis[i];
        w.rech -= dt;
        if w.rech > 0.0 {
            return;
        }
        w.rech = 0.5;
        let (x, z) = (w.x, w.z);
        let mut m = 0.97;
        let mut b: Option<(bool, usize)> = None;
        for (j, o) in self.amis.iter().enumerate() {
            if j != i
                && !o.s().hommes
                && !o.air
                && o.pv > 0.0
                && o.pv / o.pv0 < m
                && hypot(o.x - x, o.z - z) < SOIGNE.0
            {
                m = o.pv / o.pv0;
                b = Some((false, j));
            }
        }
        for (j, o) in self.bunkers.iter().enumerate() {
            if o.pv > 0.0 && o.pv / o.pv0 < m && hypot(o.x - x, o.z - z) < SOIGNE.2 {
                m = o.pv / o.pv0;
                b = Some((true, j));
            }
        }
        match b {
            Some((true, j)) => {
                let o = &mut self.bunkers[j];
                o.pv = o.pv0.min(o.pv + SOIGNE.3 * 0.5);
            }
            Some((false, j)) => {
                let o = &mut self.amis[j];
                o.pv = o.pv0.min(o.pv + SOIGNE.1 * 0.5);
            }
            None => {}
        }
    }
    /// Les flaques toxiques : ce qui les traverse brûle, et sa carapace cède mieux.
    fn toxique(&mut self, dt: f64, v: &[usize]) {
        let t = self.t;
        self.flaques.retain(|f| t <= f.fin);
        for j in 0..self.flaques.len() {
            let f = &self.flaques[j];
            let (x, z, r, dps, w) = (f.x, f.z, f.r, f.dps, f.w);
            for &i in v {
                let e = &mut self.e[i];
                if !e.s().air
                    && e.etat < 3
                    && !e.haut
                    && hypot(e.x - x, e.z - z) < r + e.s().r * 0.5
                {
                    e.ronge = e.ronge.max(t + 1.2);
                    self.frappe(i, dps * dt, w);
                }
            }
        }
    }
    /// Ce qui arrive au but.
    fn obus(&mut self, v: &[usize]) {
        let mut j = 0;
        while j < self.obus.len() {
            if self.t < self.obus[j].t {
                j += 1;
                continue;
            }
            let o = self.obus.remove(j);
            if let Some(f) = o.flaque {
                self.flaques.push(Mare {
                    x: o.x,
                    z: o.z,
                    r: f.r,
                    dps: f.dps,
                    fin: self.t + f.dure,
                    w: o.w,
                });
            }
            if o.rate {
                continue;
            }
            let b = &mut self.e[o.b];
            b.prevu = 0f64.max(b.prevu - o.p);
            if o.zone == 0.0 || b.s().air {
                self.frappe(o.b, o.p, o.w);
                continue;
            }
            let mut l: Vec<(f64, usize)> = Vec::new();
            for &i in v {
                let e = &self.e[i];
                let d = hypot(e.x - o.x, e.z - o.z);
                if !e.s().air && e.etat < 3 && d <= o.zone + e.s().r {
                    l.push((d, i));
                }
            }
            l.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (d, i) in l.into_iter().take(o.max) {
                let a = armure(Famille::Siege, self.e[i].s().arm);
                self.frappe(i, o.dg * a * (1.0 - 0.4 * 1f64.min(d / o.zone)), o.w);
            }
        }
    }

    fn pieges(&mut self, dt: f64, v: &[usize]) {
        use Sorte::*;
        let (k, t) = (self.k, self.t);
        for f in 0..self.pg.len() {
            let a = &self.pg[f];
            if a.casse.is_some() || (a.cale != 0.0 && t < a.cale) {
                continue;
            }
            let (p, pret) = (a.p, a.pret);
            let sorte = p.p.k;
            if matches!(sorte, Barricade | Leurre) {
                continue;
            }
            let long = longueur(sorte);
            let g = &GEN_P[p.p.n as usize];
            // Ce qui passe dessus : la créature, son écart à la paroi, son avance.
            let mut l: Vec<(usize, f64, f64)> = Vec::new();
            for &i in v {
                let e = &self.e[i];
                if e.s().air || e.haut {
                    continue;
                }
                let (x, z) = (e.x - p.x, e.z - p.z);
                let a = x * p.dx + z * p.dz;
                let c = x * p.nx + z * p.nz;
                if a.abs() < long + e.s().r * 0.4 && c.abs() < 1.2 {
                    l.push((i, c, a));
                }
            }
            let gros = |b: &Self, i: usize| b.e[i].s().lourd || b.e[i].s().char;
            let poids: f64 = l.iter().map(|q| self.e[q.0].s().poids).sum();
            if sorte == Feu {
                if k.noie {
                    continue;
                }
                if self.pg[f].feu > 0.0 {
                    self.pg[f].feu -= dt;
                    for &(i, ..) in &l {
                        let e = &self.e[i];
                        let d = 46.0
                            * dt
                            * if e.s().char { 0.5 } else { 1.0 }
                            * if t - e.glu < 3.5 { 2.0 } else { 1.0 };
                        self.pique(f, i, d);
                    }
                    if self.pg[f].feu <= 0.0 {
                        self.pg[f].pret = t + 8.0 * g.cad;
                    }
                } else if t >= pret && poids >= 3.0 {
                    self.pg[f].feu = 3.2;
                }
                continue;
            }
            if l.is_empty() {
                continue;
            }
            match sorte {
                Goudron => {
                    if !k.sable {
                        for &(i, ..) in &l {
                            let e = &mut self.e[i];
                            e.eng = 0.12;
                            e.eng_k = g.frein;
                            e.glu = t;
                            self.enchaine(f, i);
                        }
                    }
                    continue;
                }
                Cloture => {
                    for &(i, ..) in &l {
                        self.e[i].lent = 0.35;
                        let c = if self.e[i].s().char { 2.0 } else { 1.0 };
                        self.pique(f, i, 14.0 * k.arc * dt * c);
                    }
                    continue;
                }
                Broyeur => {
                    l.sort_by(|a, b| b.1.total_cmp(&a.1));
                    let mut n = 0;
                    for &(i, c, _) in &l {
                        if n >= 4 {
                            break;
                        }
                        let lourd = gros(self, i);
                        if if lourd { c < -0.1 } else { c < 0.12 } {
                            continue;
                        }
                        if lourd {
                            self.brise(f, i, 130.0);
                            break;
                        }
                        n += 1;
                        self.e[i].lent = 0.2;
                        self.pique(f, i, 115.0 * dt);
                    }
                    continue;
                }
                Acide => {
                    for &(i, ..) in &l {
                        self.e[i].ronge = t + 6.0 * g.dure;
                        self.pique(f, i, 2.0 * dt);
                    }
                    continue;
                }
                Laser => {
                    l.sort_by(|a, b| a.2.abs().total_cmp(&b.2.abs()));
                    for &(i, ..) in l.iter().take(2) {
                        let c = if gros(self, i) { 1.6 } else { 1.0 };
                        self.pique(f, i, 52.0 * dt * c);
                    }
                    continue;
                }
                _ => {}
            }
            if t < pret {
                continue;
            }
            let petits: Vec<usize> = l.iter().map(|q| q.0).filter(|&i| !gros(self, i)).collect();
            let lourds: Vec<usize> = l.iter().map(|q| q.0).filter(|&i| gros(self, i)).collect();
            match sorte {
                Gel if poids >= 3.0 => {
                    self.pg[f].pret = t + 4.5 * g.cad;
                    for &(i, ..) in &l {
                        let s = self.e[i].s();
                        self.e[i].gele = 3.0
                            * g.dure
                            * if s.char {
                                0.5
                            } else if s.lourd {
                                0.8
                            } else {
                                1.0
                            };
                        self.pique(f, i, 26.0);
                    }
                }
                Catapulte => {
                    let q: Vec<usize> = petits
                        .iter()
                        .copied()
                        .filter(|&i| self.e[i].etat == 1)
                        .take(10)
                        .collect();
                    if q.len() < 3 {
                        continue;
                    }
                    self.pg[f].pret = t + 6.5 * g.cad;
                    for i in q {
                        let e = &mut self.e[i];
                        e.jet = 0.9;
                        e.jv = P * 3.1 / 0.9;
                        e.haut = true;
                        self.pique(f, i, 18.0);
                    }
                }
                Machoires => {
                    let q = l
                        .iter()
                        .find(|q| gros(self, q.0) && q.2.abs() < 0.55 && self.e[q.0].pris <= 0.0);
                    if let Some(&(i, ..)) = q {
                        self.pg[f].pret = t + 9.0 * g.cad;
                        self.e[i].pris = 4.0 * g.dure;
                        self.pique(f, i, 420.0);
                    }
                }
                Baril if poids >= 7.0 => {
                    self.pg[f].casse = Some(t);
                    for &i in v {
                        let e = &self.e[i];
                        if e.s().air || e.haut {
                            continue;
                        }
                        let d = hypot(e.x - p.x, e.z - p.z);
                        if d < 2.5 + e.s().r {
                            let c = if gros(self, i) { 320.0 } else { 150.0 };
                            self.pique(f, i, c * (1.0 - 0.5 * 1f64.min(d / 2.5)));
                        }
                    }
                }
                Spores => {
                    let q: Vec<usize> = petits
                        .iter()
                        .copied()
                        .filter(|&i| self.e[i].s().insecte && self.e[i].fou <= 0.0)
                        .take(7)
                        .collect();
                    if q.len() < 4 {
                        continue;
                    }
                    self.pg[f].pret = t + 10.0 * g.cad;
                    for i in q {
                        self.e[i].fou = 5.0 * g.dure;
                        self.e[i].fou_par = f;
                    }
                }
                Dards => {
                    self.pg[f].pret = t + 1.1 * g.cad;
                    l.sort_by(|a, b| a.2.abs().total_cmp(&b.2.abs()));
                    for &(i, ..) in l.iter().take(2) {
                        let c = if armure(Famille::Percante, self.e[i].s().arm) > 1.0 {
                            1.0
                        } else {
                            0.8
                        };
                        self.pique(f, i, 21.0 * c);
                    }
                }
                Pilon if poids >= 3.0 => {
                    self.pg[f].pret = t + 5.0 * g.cad;
                    for i in lourds {
                        self.pique(f, i, 190.0);
                    }
                    for &i in petits.iter().take(12) {
                        self.pique(f, i, 95.0);
                    }
                }
                Fleau => {
                    self.pg[f].pret = t + 1.25 * g.cad;
                    for i in lourds {
                        self.pique(f, i, 64.0);
                    }
                    for &i in petits.iter().take(8) {
                        if self.e[i].etat == 1 {
                            self.e[i].jet = 0.12;
                        }
                        self.pique(f, i, 30.0);
                    }
                }
                Pics => {
                    let q = l
                        .iter()
                        .find(|q| gros(self, q.0) && q.2.abs() < 0.5)
                        .copied();
                    if q.is_none() && l.len() < 2 {
                        continue;
                    }
                    self.pg[f].pret = t + 2.2 * g.cad;
                    if let Some((i, ..)) = q {
                        self.brise(f, i, 70.0);
                        continue;
                    }
                    for &i in petits.iter().take(10) {
                        self.pique(f, i, 44.0);
                    }
                }
                Belier if poids >= 4.0 => {
                    self.pg[f].pret = t + 4.0 * g.cad;
                    let mut n = 0;
                    for &(i, ..) in &l {
                        if gros(self, i) {
                            self.e[i].lent = 1.0;
                            self.pique(f, i, 75.0);
                            continue;
                        }
                        n += 1;
                        if n <= 16 && self.e[i].etat == 1 {
                            self.e[i].jet = 0.26 + self.e[i].alea * 0.16;
                            self.pique(f, i, 48.0);
                        }
                    }
                }
                _ => {}
            }
        }
    }
    /// Les pièges qui ont touché le même ennemi depuis moins de six secondes : chacun après le premier ajoute aux dégâts.
    fn enchaine(&mut self, f: usize, i: usize) -> f64 {
        let e = &mut self.e[i];
        e.co[self.pg[f].p.p.k as usize] = self.t;
        let n = e.co.iter().filter(|&&c| self.t - c < LIEN).count() as u32;
        if n > 2 && n > e.cn {
            e.cn = n;
            self.combo = self.combo.max(n);
        }
        1.0 + SUITE * (n as f64 - 1.0)
    }
    fn pique(&mut self, f: usize, i: usize, d: f64) {
        let p = self.pg[f].p.p;
        let du = if self.dur == Some(Dur::Piege(p.k)) && self.e[i].s().insecte {
            DUR
        } else {
            1.0
        };
        let d = d * GEN_P[p.n as usize].dg * du * self.enchaine(f, i);
        self.frappe(i, d, Par::Piege(f));
    }
    /// Un blindé passe : il prend un gros coup, et le piège est cassé jusqu'à la fin de l'attaque.
    fn brise(&mut self, f: usize, i: usize, d: f64) {
        self.pg[f].casse = Some(self.t);
        self.pique(f, i, d);
    }
}
fn pas_nul(v: f64, sinon: f64) -> f64 {
    if v == 0.0 {
        sinon
    } else {
        v
    }
}
fn lieu(b: &[Bunker], c: usize) -> (f64, f64) {
    b.iter()
        .find(|b| b.c == c)
        .map_or((BASE_X, BASE_Z), |b| (b.x, b.z))
}

// ---------------------------------------------------------------- ce que vaut chaque arrivée

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Porte {
    Front(usize),
    Galerie(usize),
    Ciel(usize),
}
/// Une arrivée possible, et les dégâts qu'y prendrait une créature de chaque sorte avant de toucher la base.
#[derive(Debug, Clone)]
pub struct Arrivee {
    pub id: Porte,
    pub x: f64,
    pub z: f64,
    pub cote: usize,
    /// La route des véhicules, celle des insectes, et leurs détours.
    pub r: Option<Rc<Chemin>>,
    pub rs: Option<Rc<Chemin>>,
    pub ra: Vec<Rc<Chemin>>,
    /// Petit, lourd, char, air.
    pub f: [f64; 4],
    pub las: [f64; 4],
}
fn genre_de(s: &Troupe) -> usize {
    if s.air {
        3
    } else if s.char {
        2
    } else if s.lourd {
        1
    } else {
        0
    }
}
/// Ce que vaut un piège contre un petit, un lourd, un véhicule.
fn vaut(k: Sorte) -> [f64; 3] {
    use Sorte::*;
    match k {
        Goudron => [18.0, 32.0, 28.0],
        Pics => [26.0, 70.0, 45.0],
        Feu => [74.0, 74.0, 38.0],
        Belier => [74.0, 58.0, 30.0],
        Broyeur => [38.0, 130.0, 70.0],
        Cloture => [26.0, 26.0, 50.0],
        Gel => [38.0, 50.0, 42.0],
        Acide => [34.0, 90.0, 60.0],
        Catapulte => [60.0, 0.0, 0.0],
        Machoires => [0.0, 200.0, 120.0],
        Baril => [30.0, 120.0, 90.0],
        Leurre => [50.0, 60.0, 12.0],
        Barricade => [0.0, 0.0, 0.0],
        Dards => [60.0, 70.0, 45.0],
        Spores => [60.0, 0.0, 0.0],
        Pilon => [60.0, 90.0, 60.0],
        Fleau => [66.0, 95.0, 62.0],
        Laser => [66.0, 120.0, 130.0],
    }
}
struct Poids {
    x: f64,
    z: f64,
    r: f64,
    suit: bool,
    l: f64,
    d: f64,
    g: Famille,
    air: bool,
    sol: bool,
    chasse: f64,
}
/// Les arrivées par la tranchée, puis par le ciel.
pub fn forces(t: &Terrain, d: &Colonie, k: &Ciel, gal: bool) -> (Vec<Arrivee>, Vec<Arrivee>) {
    let tours: Vec<Tour> = tourelles(d, t)
        .into_iter()
        .filter(|w| d.mun[w.g as usize] > 0.5)
        .collect();
    let amis: Vec<Poids> = d
        .unites
        .iter()
        .filter(|u| UNITES[u.s].genre != Genre::Air || k.air != 0.0)
        .map(|u| {
            let s = &UNITES[u.s];
            let (v, b) = match u.poste {
                Poste::Voie(k) => (Some(k as usize), None),
                Poste::Bunker(c) => (None, Some(c)),
                _ => (None, None),
            };
            let tir = s.siege.filter(|_| v.is_some()).unwrap_or(s.tir);
            let a = v.map_or(0.0, voie);
            let air = s.genre == Genre::Air;
            let c = ronde(u.poste);
            let (x, z) = match b {
                Some(c) => mil(c),
                None if air => (c.0, c.1),
                None => (BASE_X + cos(a) * 7.3, BASE_Z + sin(a) * 7.3),
            };
            let suit = v.is_none() && b.is_none();
            let appui = b.map_or(1.0, |c| {
                BUNKER_APPUI[d.bunkers.iter().find(|q| q.c == c).map_or(1, |q| q.n) as usize]
            });
            Poids {
                x,
                z,
                r: if !suit {
                    0.0
                } else if u.poste == Poste::Base {
                    if air {
                        3.3
                    } else {
                        5.78
                    }
                } else {
                    7.3
                },
                suit,
                l: if air {
                    (c.3 * 0.75).max(4.0)
                } else {
                    tir.portee * if b.is_some() { 1.25 } else { 1.0 }
                },
                d: (tir.dg * appui) / if s.vite != 0.0 { s.vite } else { tir.cad }
                    * if air { 0.5 } else { 1.0 }
                    * if tir.zone != 0.0 { 2.2 } else { 1.0 }
                    * if s.flaque.is_some() { 2.0 } else { 1.0 }
                    * if suit { 0.7 } else { 1.0 },
                g: tir.g,
                air,
                sol: s.sol,
                chasse: pas_nul(s.chasse, 1.0),
            }
        })
        .collect();
    let pique = |x: f64, z: f64, s: &Troupe, dt: f64| {
        let mut n = 0.0;
        for w in &tours {
            let tir = &TIRS[w.g as usize].0;
            let l = hypot(w.x - x, w.z - z);
            if l > w.portee.min(k.vue) || (tir.min != 0.0 && l < tir.min && !s.air) {
                continue;
            }
            n += (w.dg / w.cad)
                * armure(w.g, s.arm)
                * if tir.zone != 0.0 && !s.air { 2.2 } else { 1.0 }
                * if d.dur == Some(Dur::Tir(w.g)) && s.insecte {
                    DUR
                } else {
                    1.0
                };
        }
        for f in &amis {
            let l = if f.suit {
                (hypot(BASE_X - x, BASE_Z - z) - if f.air { 0.0 } else { f.r }).abs()
            } else {
                hypot(f.x - x, f.z - z)
            };
            if !(f.sol && s.air) && l < f.l {
                n += f.d * armure(f.g, s.arm) * if f.air && s.air { 1.8 * f.chasse } else { 1.0 };
            }
        }
        n * dt * k.tir
    };
    let c0 = t.champ_de(false, None);
    let c1 = t.champ_de(true, None);
    let mut sol = Vec::new();
    let mut ajoute = |id: Porte, x: f64, z: f64, e: Entree| {
        let r = t.route(e, &c0);
        let rs = t.route(e, &c1);
        let ra = match e {
            Entree::Front(f) => t.detours(&f, &rs, &t.approche(&f)),
            _ => Vec::new(),
        };
        let mut a = Arrivee {
            id,
            x,
            z,
            cote: vers_ou(x, z),
            r: None,
            rs: None,
            ra: ra.into_iter().map(Rc::new).collect(),
            f: [0.0; 4],
            las: [0.0; 4],
        };
        for (q, g) in [GRU, BEH, CHAR].into_iter().enumerate() {
            let s = &TROUPES[g];
            let rt = if q == 2 { &r } else { &rs };
            let v = s.v * k.sol;
            let las = |d: f64| {
                if q == 2 {
                    0.0
                } else {
                    souffle((d - rt.d0) / P)
                }
            };
            let mut n = 0.0;
            for i in (0..rt.n).step_by(2) {
                let (x, z) = (rt.x[i], rt.z[i]);
                if q == 2 && hypot(x - BASE_X, z - BASE_Z) < DOME + s.portee * 0.5 {
                    n += pique(x, z, s, 9.0);
                    break;
                }
                let dt = 0.6 / v / (1.0 - SOUFFLE_VITE * las(rt.s[i] as f64));
                n += pique(x, z, s, dt);
            }
            a.las[q] = las(rt.l);
            let mut vues: Vec<usize> = Vec::new();
            for &c in &rt.cases {
                if vues.contains(&c) {
                    continue;
                }
                vues.push(c);
                let Some(tu) = &t.d[c] else { continue };
                let pese = |p: Piege| {
                    vaut(p.k)[q]
                        * if d.dur == Some(Dur::Piege(p.k)) && q != 2 {
                            DUR
                        } else {
                            1.0
                        }
                        * GEN_P[p.n as usize].vaut
                };
                let (f, p, g, h) = (
                    tu.a(Lieu::Fond),
                    tu.a(Lieu::Paroi),
                    tu.a(Lieu::Autre),
                    tu.a(Lieu::Haut),
                );
                if let Some(g) = g {
                    n += pese(g);
                }
                if let Some(h) = h {
                    n += pese(h);
                }
                if let Some(f) = f {
                    n += pese(f)
                        * if (f.k == Sorte::Feu && k.noie) || (f.k == Sorte::Goudron && k.sable) {
                            0.0
                        } else {
                            1.0
                        };
                }
                if let Some(p) = p {
                    n += pese(p) * if p.k == Sorte::Cloture { k.arc } else { 1.0 };
                }
                if f.is_some() && (p.is_some() || g.is_some() || h.is_some()) {
                    n += 12.0;
                }
            }
            a.f[q] = n + if q == 2 {
                0.0
            } else {
                pique(rt.x[rt.n - 1], rt.z[rt.n - 1], s, 4.0)
            };
        }
        a.r = Some(Rc::new(r));
        a.rs = Some(Rc::new(rs));
        sol.push(a);
    };
    for f in t.fronts() {
        ajoute(Porte::Front(f.c * 6 + f.k), f.x, f.z, Entree::Front(f));
    }
    if gal {
        for c in 0..NB {
            if t.d[c].as_ref().is_some_and(|q| q.m != 0) && c0.d[c] >= 2.0 && c0.d[c] < 6.0 {
                let (x, z) = mil(c);
                ajoute(Porte::Galerie(c), x, z, Entree::Galerie(c));
            }
        }
    }
    let s = &TROUPES[FRELON];
    let air = (0..8)
        .map(|i| {
            let (ax, az) = lieu_cote(i);
            let l = hypot(ax - BASE_X, az - BASE_Z);
            let da = l - DOME - 1.0;
            let mut n = 0.0;
            for q in 0..24 {
                let u = (l - da * q as f64 / 24.0) / l;
                n += pique(
                    BASE_X + (ax - BASE_X) * u,
                    BASE_Z + (az - BASE_Z) * u,
                    s,
                    da / 24.0 / s.v,
                );
            }
            let f = n + pique(
                BASE_X + (ax - BASE_X) / l * 7.0,
                BASE_Z + (az - BASE_Z) / l * 7.0,
                s,
                5.0,
            );
            Arrivee {
                id: Porte::Ciel(i),
                x: ax,
                z: az,
                cote: i,
                r: None,
                rs: None,
                ra: Vec::new(),
                f: [0.0, 0.0, 0.0, f],
                las: [0.0; 4],
            }
        })
        .collect();
    (sol, air)
}
/// D2089 : par où passent les bêtes d'un terrier : les trois entrées les plus proches de sa gueule.
pub fn sorties(t: &Terrain, mine: usize) -> Vec<Arrivee> {
    let c0 = t.champ_de(false, None);
    let c1 = t.champ_de(true, None);
    let (x, z) = mil(mine);
    t.sorties(mine)
        .into_iter()
        .take(3)
        .map(|(e, a)| {
            let rs = t.route_par(e, &c1, &a);
            let ra = match &e {
                Entree::Front(f) => t.detours(f, &rs, &a),
                Entree::Galerie(_) => Vec::new(),
            };
            Arrivee {
                id: match e {
                    Entree::Front(f) => Porte::Front(f.c * 6 + f.k),
                    Entree::Galerie(c) => Porte::Galerie(c),
                },
                x,
                z,
                cote: vers_ou(x, z),
                r: Some(Rc::new(t.route_par(e, &c0, &a))),
                rs: Some(Rc::new(rs)),
                ra: ra.into_iter().map(Rc::new).collect(),
                f: [0.0; 4],
                las: [0.0; 4],
            }
        })
        .collect()
}
/// Les chances de chaque arrivée : plus elle a l'air faible, plus elle attire.
pub fn chances(f: &[f64], exclus: &dyn Fn(usize) -> bool) -> Vec<f64> {
    if f.is_empty() {
        return Vec::new();
    }
    let mut l: Vec<f64> = f
        .iter()
        .enumerate()
        .map(|(i, &v)| if exclus(i) { 1e9 } else { v })
        .collect();
    let bas = |l: &[f64]| l.iter().copied().fold(f64::INFINITY, f64::min);
    let mut m = bas(&l);
    if m > 1e8 {
        l = f.to_vec();
        m = bas(&l);
    }
    let moy = pas_nul(f.iter().fold(0.0, |a, b| a + b) / f.len() as f64, 1.0);
    let q: Vec<f64> = l
        .iter()
        .map(|&v| {
            if v > 1e8 {
                0.0
            } else {
                exp(-(v - m) / (moy * 0.16))
            }
        })
        .collect();
    let s = pas_nul(q.iter().fold(0.0, |a, b| a + b), 1.0);
    q.iter().map(|p| p / s).collect()
}
pub fn tire_au(q: &[f64], g: i64) -> usize {
    let mut u = Alea::neuf(g).tire();
    let mut i = 0;
    while i + 1 < q.len() {
        u -= q[i];
        if u < 0.0 {
            break;
        }
        i += 1;
    }
    i
}

/// Un groupe d'une horde : ses créatures (sorte, nombre, départ, durée). gal : il sort d'une galerie creusée sous la tranchée.
#[derive(Debug, Clone, PartialEq)]
pub struct Groupe {
    pub gal: bool,
    pub l: Vec<(usize, usize, f64, f64)>,
    pub x: Vec<Vec<(f64, f64)>>,
}
/// Une attaque annoncée, avant que l'on sache par où elle passe.
#[derive(Debug, Clone)]
pub struct Horde {
    pub cuir: f64,
    pub graine: i64,
    pub ciel: &'static Ciel,
    pub raid: bool,
    pub enjeu: Option<Enjeu>,
    pub seisme: Option<f64>,
    /// Le côté d'où elle vient vraiment : son premier groupe garde ce cap quand une entrée s'y ouvre.
    pub cote: Option<usize>,
    /// D2089 : la case du terrier d'où elle sort.
    pub terrier: Option<usize>,
    pub g: Vec<Groupe>,
}
/// Par où passe chaque groupe : l'ennemi choisit sur ce qu'il a vu la dernière fois (`vu`), et l'on change ensuite pour le
/// surprendre. Rend, pour chaque groupe, l'arrivée d'aujourd'hui.
pub fn annonce(
    a: &Horde,
    vu: &(Vec<Arrivee>, Vec<Arrivee>),
    f: &(Vec<Arrivee>, Vec<Arrivee>),
    partie: i64,
) -> Vec<Arrivee> {
    let mut pris: Vec<Arrivee> = Vec::new();
    let mut l = Vec::new();
    for (i, g) in a.g.iter().enumerate() {
        let air = TROUPES[g.l[0].0].air;
        let choix = |f: &(Vec<Arrivee>, Vec<Arrivee>)| -> Vec<Arrivee> {
            if air {
                return f.1.clone();
            }
            let q: Vec<Arrivee> =
                f.0.iter()
                    .filter(|e| matches!(e.id, Porte::Galerie(_)) == g.gal)
                    .cloned()
                    .collect();
            if q.is_empty() {
                f.0.clone()
            } else {
                q
            }
        };
        let (auj, alors) = (choix(f), choix(vu));
        let mut p = 0.0;
        let mut s = vec![0.0; alors.len()];
        for &(t, n, ..) in &g.l {
            let u = &TROUPES[t];
            let w = (u.poids * n as f64) / u.pv;
            p += w;
            for (e, s) in alors.iter().zip(&mut s) {
                *s += e.f[genre_de(u)] * w;
            }
        }
        let crainte: Vec<f64> = s.iter().map(|v| v / p).collect();
        let hors = |k: usize| {
            pris.iter().any(|p| {
                p.id == alors[k].id
                    || (air
                        && ((p.cote as i64 - alors[k].cote as i64 + 12).rem_euclid(8) - 4).abs()
                            < 2)
            })
        };
        // Le premier groupe suit la route de la horde ; les autres s'écartent vers le côté faible.
        let q = match a.cote.filter(|_| i == 0) {
            Some(c) => {
                let loin =
                    |k: usize| ((c as i64 - alors[k].cote as i64 + 12).rem_euclid(8) - 4).abs();
                let m = (0..alors.len()).map(loin).min().unwrap_or(0);
                chances(&crainte, &|k| loin(k) > m)
            }
            None => chances(&crainte, &hors),
        };
        let kv = tire_au(&q, a.graine * 31 + i as i64 * 7 + partie * 113);
        l.push(auj[proche(&alors[kv], &auj)].clone());
        pris.push(alors[kv].clone());
    }
    l
}
/// L'arrivée d'aujourd'hui qui répond à une arrivée d'alors : la même porte d'abord, sinon la plus proche.
fn proche(v: &Arrivee, l: &[Arrivee]) -> usize {
    let po = |e: &Arrivee| e.r.as_ref().and_then(|r| r.cases.last().copied());
    let (mut b, mut m) = (0, 1e9);
    for (k, e) in l.iter().enumerate() {
        let s = if matches!(e.id, Porte::Ciel(_)) {
            if e.cote == v.cote {
                0.0
            } else {
                9.0
            }
        } else {
            hypot(e.x - v.x, e.z - v.z) + if po(e) == po(v) { 0.0 } else { 12.0 }
        };
        if s < m {
            m = s;
            b = k;
        }
    }
    b
}
/// L'attaque prête à jouer, chaque groupe à son arrivée.
pub fn monte(a: &Horde, choix: &[Arrivee]) -> Attaque {
    let mut vagues = Vec::new();
    for (i, (g, e)) in a.g.iter().zip(choix).enumerate() {
        for (j, &(t, n, depart, dure)) in g.l.iter().enumerate() {
            vagues.push(Vague {
                x: g.x.get(j).cloned().unwrap_or_default(),
                g: t,
                n,
                t: depart,
                dure,
                ent: i,
                gal: matches!(e.id, Porte::Galerie(_)),
                cote: e.cote,
                route: if TROUPES[t].char {
                    e.r.clone()
                } else {
                    e.rs.clone()
                },
                autres: e.ra.clone(),
                de: a.terrier.filter(|_| TROUPES[t].air).map(mil),
            });
        }
    }
    Attaque {
        cuir: a.cuir,
        graine: a.graine,
        ciel: a.ciel,
        raid: a.raid,
        enjeu: a.enjeu,
        seisme: a.seisme,
        vagues,
    }
}
