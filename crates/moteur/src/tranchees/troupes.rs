//! Ce que la colonie met en ligne : à pied, en véhicule, en l'air. Chaque engin se poste seul : sur une voie, sur l'anneau,
//! derrière le bouclier, ou dans un bunker. La jumelle de `defense/js/troupes.js`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::bataille::{Ennemi, Troupe, TROUPES};
use super::calcul::*;
use super::terrain::*;

/// La famille d'un tir.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Famille {
    Normale,
    Percante,
    Siege,
    Magique,
    Chaos,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Genre {
    Pied,
    Sol,
    Air,
}
/// Un tir : ses dégâts, sa cadence, sa portée.
#[derive(Debug, Clone, Copy)]
pub struct Tir {
    pub g: Famille,
    pub dg: f64,
    pub cad: f64,
    pub portee: f64,
    /// Zéro : aucun.
    pub min: f64,
    pub zone: f64,
    pub max: usize,
}
const fn tir(g: Famille, dg: f64, cad: f64, portee: f64) -> Tir {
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
#[derive(Debug, Clone, Copy)]
pub struct Flaque {
    pub r: f64,
    pub dure: f64,
    pub dps: f64,
}
/// Une sorte de troupe et ce qu'elle a de propre.
#[derive(Debug, Clone, Copy)]
pub struct Unite {
    pub id: &'static str,
    pub genre: Genre,
    pub hommes: bool,
    pub tir: Tir,
    /// En siège, sur une voie.
    pub siege: Option<Tir>,
    /// La cadence d'une gatling lancée ; zéro : aucune.
    pub vite: f64,
    pub flaque: Option<Flaque>,
    pub soigne: bool,
    pub phare: f64,
    /// Ses coups contre ce qui vole ; zéro : ordinaires.
    pub chasse: f64,
    /// Ne tire que sur ce qui est au sol.
    pub sol: bool,
    pub v: f64,
    pub pv: f64,
}
const fn unite(id: &'static str, genre: Genre, tir: Tir, v: f64, pv: f64) -> Unite {
    Unite {
        id,
        genre,
        hommes: false,
        tir,
        siege: None,
        vite: 0.0,
        flaque: None,
        soigne: false,
        phare: 0.0,
        chasse: 0.0,
        sol: false,
        v,
        pv,
    }
}
use Famille::*;
pub const UNITES: [Unite; 8] = [
    Unite {
        hommes: true,
        ..unite(
            "predaciens",
            Genre::Pied,
            tir(Normale, 8.0, 0.5, 4.3),
            1.0,
            260.0,
        )
    },
    Unite {
        vite: 0.24,
        ..unite(
            "buggy",
            Genre::Sol,
            tir(Percante, 4.5, 0.62, 4.8),
            1.7,
            300.0,
        )
    },
    Unite {
        flaque: Some(Flaque {
            r: 1.15,
            dure: 5.0,
            dps: 9.0,
        }),
        ..unite(
            "maraudeur",
            Genre::Sol,
            tir(Magique, 14.0, 2.6, 5.2),
            1.0,
            520.0,
        )
    },
    Unite {
        siege: Some(Tir {
            min: 2.6,
            zone: 1.15,
            max: 5,
            ..tir(Siege, 30.0, 2.7, 8.6)
        }),
        ..unite(
            "destroyer",
            Genre::Sol,
            tir(Percante, 24.0, 1.35, 5.4),
            1.2,
            520.0,
        )
    },
    Unite {
        soigne: true,
        ..unite(
            "reparateur",
            Genre::Sol,
            tir(Normale, 0.0, 1.0, 0.0),
            1.3,
            420.0,
        )
    },
    Unite {
        phare: 5.0,
        ..unite(
            "eclaireur",
            Genre::Air,
            tir(Normale, 7.0, 0.8, 4.2),
            3.2,
            130.0,
        )
    },
    Unite {
        chasse: 2.2,
        ..unite(
            "chasseur",
            Genre::Air,
            tir(Normale, 16.0, 0.6, 4.2),
            3.8,
            150.0,
        )
    },
    Unite {
        sol: true,
        ..unite(
            "bombardier",
            Genre::Air,
            Tir {
                zone: 1.35,
                max: 7,
                ..tir(Siege, 34.0, 2.1, 1.5)
            },
            2.6,
            320.0,
        )
    },
];
/// Ce que répare le Réparateur : portée entre engins, points par seconde, portée vers un bunker, points par seconde.
pub const SOIGNE: (f64, f64, f64, f64) = (5.0, 16.0, 9.0, 5.0);

/// Où se tient une troupe : une voie (0 à 5), l'anneau, sous le bouclier, ou dans le bunker d'une case.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Poste {
    Voie(u8),
    Anneau,
    #[default]
    Base,
    Bunker(usize),
}
impl Poste {
    pub fn lu(s: &str) -> Option<Self> {
        match s {
            "anneau" => Some(Poste::Anneau),
            "base" => Some(Poste::Base),
            _ => match s.split_at_checked(1)? {
                ("v", n) => n.parse().ok().filter(|&n| n < 6).map(Poste::Voie),
                ("k", c) => c.parse().ok().filter(|&c| c < NB).map(Poste::Bunker),
                _ => None,
            },
        }
    }
    pub fn cle(self) -> String {
        match self {
            Poste::Voie(k) => format!("v{k}"),
            Poste::Anneau => "anneau".into(),
            Poste::Base => "base".into(),
            Poste::Bunker(c) => format!("k{c}"),
        }
    }
    /// Ce qui est posté hors du bouclier peut être pris pour cible.
    pub fn expose(self) -> bool {
        matches!(self, Poste::Voie(_) | Poste::Anneau)
    }
}
/// Seuls ceux qui sont à pied tiennent un bunker.
pub fn peut_tenir(u: &Unite, p: Poste) -> bool {
    !matches!(p, Poste::Bunker(_)) || u.hommes
}
pub fn voie(k: usize) -> f64 {
    tourne(k as f64 * PI / 3.0)
}
/// Où l'on tourne en l'air : le centre, le rayon de la ronde, et jusqu'où l'on poursuit.
pub fn ronde(p: Poste) -> (f64, f64, f64, f64) {
    match p {
        Poste::Voie(k) => {
            let a = voie(k as usize);
            (BASE_X + cos(a) * 9.5, BASE_Z + sin(a) * 9.5, 2.6, 8.5)
        }
        Poste::Anneau => (BASE_X, BASE_Z, 8.6, 13.0),
        _ => (BASE_X, BASE_Z, 3.3, 0.0),
    }
}
/// Une troupe de la colonie, telle qu'elle est engagée.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Engage {
    /// Son numéro, qui ne change pas d'une attaque à l'autre.
    pub id: usize,
    /// Son rang dans `UNITES`.
    pub s: usize,
    pub poste: Poste,
    /// D2084 : ce que valent ses points et ses coups, un véhicule de série valant 1.
    pub x: (f64, f64),
}
/// Une troupe pendant la bataille.
#[derive(Debug, Clone)]
pub struct Ami {
    pub u: Engage,
    pub air: bool,
    pub x: f64,
    pub z: f64,
    pub vx: f64,
    pub vz: f64,
    pub cap: f64,
    pub pv: f64,
    pub pv0: f64,
    pub rech: f64,
    pub tues: u32,
    pub ch: f64,
    pub perdu: Option<f64>,
    pub nb: u32,
    /// Le bunker où elle se tient, et son tir du moment.
    pub dedans: Option<usize>,
    pub tir: Tir,
    pub cible: Option<usize>,
    th: f64,
    r: f64,
    vth: f64,
    neuf: bool,
    abri: bool,
    j: f64,
    t: f64,
    rompt: f64,
}
impl Ami {
    pub fn s(&self) -> &'static Unite {
        &UNITES[self.u.s]
    }
}
/// Ce que retiennent les deux files, celle de l'anneau et celle de la base, et la menace du moment.
#[derive(Debug, Clone, Default)]
pub struct Files {
    anneau: Option<(f64, f64)>,
    base: Option<(f64, f64)>,
    menace: Option<usize>,
}
const R_ANNEAU: f64 = 7.30;
const R_PASSE: f64 = 6.45;
const R_BASE: f64 = 5.78;

pub fn leve(l: &[Engage], lieu: &dyn Fn(usize) -> (f64, f64), air: bool) -> Vec<Ami> {
    let mut a: Vec<Ami> = Vec::new();
    for u in l {
        let s = &UNITES[u.s];
        let vole = s.genre == Genre::Air;
        if vole && !air {
            continue;
        }
        a.push(Ami {
            u: *u,
            air: vole,
            x: 0.0,
            z: 0.0,
            vx: 0.0,
            vz: 0.0,
            cap: u.id as f64 * 2.1,
            pv: s.pv * u.x.0,
            pv0: s.pv * u.x.0,
            rech: 0.3 + (u.id % 5) as f64 * 0.21,
            tues: 0,
            ch: 0.0,
            perdu: None,
            nb: 0,
            dedans: None,
            tir: s.tir,
            cible: None,
            th: 0.0,
            r: 0.0,
            vth: 0.0,
            neuf: true,
            abri: false,
            j: (u.id % 3) as f64,
            t: 0.0,
            rompt: 0.0,
        });
    }
    mene(&mut a, 0.0, None, 1.0, 1.0, &mut Files::default(), lieu);
    a
}
/// Fait avancer tout le monde de dt. v : les ennemis en vie, ou rien.
pub fn mene(
    a: &mut [Ami],
    dt: f64,
    v: Option<(&[Ennemi], &[usize])>,
    k_sol: f64,
    k_air: f64,
    e: &mut Files,
    lieu: &dyn Fn(usize) -> (f64, f64),
) {
    // Les groupes, dans l'ordre où ils apparaissent.
    let mut g: Vec<(Poste, Vec<usize>)> = Vec::new();
    for (i, w) in a.iter().enumerate() {
        if w.pv <= 0.0 {
            continue;
        }
        match g.iter_mut().find(|q| q.0 == w.u.poste) {
            Some(q) => q.1.push(i),
            None => g.push((w.u.poste, vec![i])),
        }
    }
    let mut menace = None;
    let mut m = 14f64;
    if let Some((en, l)) = v {
        for &i in l {
            let q = &en[i];
            if q.s().air {
                continue;
            }
            let d = hypot(q.x - BASE_X, q.z - BASE_Z) - if e.menace == Some(i) { 1.5 } else { 0.0 };
            if d < m {
                m = d;
                menace = Some(i);
            }
        }
    }
    e.menace = menace;
    let vers = menace.map(|i| {
        let q = &v.unwrap().0[i];
        atan2(q.z - BASE_Z, q.x - BASE_X)
    });
    let tenues: Vec<f64> = g
        .iter()
        .filter_map(|(p, l)| match p {
            Poste::Voie(k) if l.iter().any(|&i| !a[i].air) => Some(voie(*k as usize)),
            _ => None,
        })
        .collect();
    for (p, l) in &g {
        let sol: Vec<usize> = l.iter().copied().filter(|&i| !a[i].air).collect();
        let n = sol.len();
        let mut file = None;
        if matches!(p, Poste::Anneau | Poste::Base) {
            let place = if *p == Poste::Base {
                &mut e.base
            } else {
                &mut e.anneau
            };
            let f = place.get_or_insert((if *p == Poste::Base { 1.571 } else { -1.571 }, 0.0));
            match vers {
                Some(a) if dt != 0.0 => {
                    let d = tourne(a - f.0);
                    let veut = if d.abs() < 0.05 {
                        0.0
                    } else {
                        borne(d * 1.4, -0.17, 0.17) * k_sol
                    };
                    f.1 += borne(veut - f.1, -0.25 * dt, 0.25 * dt);
                }
                _ => f.1 *= exp(-dt * 3.0),
            }
            f.0 += f.1 * dt;
            file = Some(*f);
        }
        for (i, &j) in sol.iter().enumerate() {
            let w = &mut a[j];
            let (x0, z0) = (w.x, w.z);
            if let Poste::Bunker(c) = *p {
                (w.x, w.z) = lieu(c);
                (w.vx, w.vz) = (0.0, 0.0);
                w.abri = true;
                w.neuf = false;
                continue;
            }
            if w.abri {
                w.abri = false;
                w.neuf = true;
            }
            let q = i as f64 - (n as f64 - 1.0) / 2.0;
            let r0 = if *p == Poste::Base { R_BASE } else { R_ANNEAU };
            let but = match (file, p) {
                (Some(f), _) => f.0 + q * 1.30 / r0,
                (None, Poste::Voie(k)) => voie(*k as usize) + q * 1.28 / r0,
                _ => 0.0,
            };
            let d = tourne(but - w.th);
            let mut r = r0;
            if w.neuf {
                w.th = tourne(but);
                w.vth = 0.0;
            } else if let (true, Some(f)) = (d.abs() < 0.02, file) {
                w.th = but;
                w.vth = f.1;
            } else {
                let mx = w.s().v * k_sol / r0;
                let v = if d.abs() < 0.008 {
                    0.0
                } else {
                    borne(d * 1.6, -mx, mx)
                        + match file {
                            Some(f) if d.abs() < 0.3 => f.1,
                            _ => 0.0,
                        }
                };
                w.vth += borne(v - w.vth, -0.5 * dt, 0.5 * dt);
                let pas = w.vth * dt;
                w.th += if pas.abs() > d.abs() && pas * d > 0.0 {
                    d
                } else {
                    pas
                };
            }
            if *p != Poste::Base && (file.is_some() || d.abs() > 0.5) {
                for a in &tenues {
                    let l = tourne(w.th - a).abs() * r0;
                    if l < 2.9 {
                        r = r.min(R_PASSE + (r0 - R_PASSE) * borne(l - 1.9, 0.0, 1.0));
                    }
                }
            }
            let dr = r - if w.r == 0.0 { r } else { w.r };
            w.r = if w.neuf {
                r
            } else {
                w.r + borne(
                    dr,
                    -0.75 * w.vth.abs() * r0 * dt - 0.02 * dt,
                    0.75 * w.vth.abs() * r0 * dt + 0.02 * dt,
                )
            };
            w.x = BASE_X + cos(w.th) * w.r;
            w.z = BASE_Z + sin(w.th) * w.r;
            if w.neuf || dt == 0.0 {
                (w.vx, w.vz) = (0.0, 0.0);
            } else {
                w.vx = (w.x - x0) / dt;
                w.vz = (w.z - z0) / dt;
            }
            w.neuf = false;
        }
        for &i in l {
            if a[i].air {
                vole(&mut a[i], dt, v, k_air, ronde(*p));
            }
        }
    }
    // Deux appareils ne volent jamais l'un dans l'autre.
    if dt == 0.0 {
        return;
    }
    let l: Vec<usize> = (0..a.len())
        .filter(|&i| a[i].air && a[i].pv > 0.0)
        .collect();
    for i in 0..l.len() {
        for j in i + 1..l.len() {
            let (p, q) = (l[i], l[j]);
            let (mut x, mut z) = (a[p].x - a[q].x, a[p].z - a[q].z);
            let vrai = hypot(x, z);
            let mut d = vrai;
            if d > 1.5 {
                continue;
            }
            if d < 0.05 {
                x = -sin(a[p].cap);
                z = cos(a[p].cap);
                d = 1.0;
            }
            let f = 2.6f64.min((1.5 - vrai) * 2.6) * dt / d;
            a[p].x += x * f;
            a[p].z += z * f;
            a[q].x -= x * f;
            a[q].z -= z * f;
            let cote = |cap: f64| {
                let s = signe(-sin(cap) * x + cos(cap) * z);
                if s == 0.0 {
                    1.0
                } else {
                    s
                }
            };
            a[p].cap += cote(a[p].cap) * 0.7 * dt;
            a[q].cap -= cote(a[q].cap) * 0.7 * dt;
        }
    }
}
/// En l'air : la ronde, et la chasse quand quelque chose passe à portée du poste.
fn vole(
    w: &mut Ami,
    dt: f64,
    v: Option<(&[Ennemi], &[usize])>,
    k_air: f64,
    (cx, cz, cr, zone): (f64, f64, f64, f64),
) {
    let s = w.s();
    if w.neuf {
        let h = w.u.id as f64 * 2.4;
        w.x = cx + cos(h) * cr;
        w.z = cz + sin(h) * cr;
        w.cap = h + 1.571;
        w.neuf = false;
    }
    let mut b: Option<(f64, f64)> = None;
    let mut m = 1e9;
    if let Some((en, l)) = v.filter(|_| zone != 0.0) {
        for &i in l {
            let e = &en[i];
            let t: &Troupe = &TROUPES[e.g];
            if t.air && s.sol {
                continue;
            }
            if hypot(e.x - cx, e.z - cz) > zone {
                continue;
            }
            let d = hypot(e.x - w.x, e.z - w.z)
                + if t.air || s.sol { 0.0 } else { 5.0 }
                + (e.alea * 3.0 + w.j) % 3.0;
            if d < m {
                m = d;
                b = Some((e.x, e.z));
            }
        }
    }
    let l = hypot(cx - w.x, cz - w.z);
    w.t += dt;
    let but = match b {
        Some((x, z)) if l < zone + 2.0 => {
            if hypot(x - w.x, z - w.z) < if s.sol { 0.5 } else { 1.4 } {
                w.rompt = w.t + 1.1;
            }
            if w.t < w.rompt {
                w.cap + 0.3
            } else {
                atan2(z - w.z, x - w.x)
            }
        }
        _ => atan2(w.z - cz, w.x - cx) + 1.571 + borne((l - cr) * 0.8, -1.0, 1.2),
    };
    w.cap += borne(tourne(but - w.cap), -2.4 * dt, 2.4 * dt);
    let v = s.v * k_air * if zone != 0.0 || s.sol { 1.0 } else { 0.8 };
    w.vx = cos(w.cap) * v;
    w.vz = sin(w.cap) * v;
    w.x += w.vx * dt;
    w.z += w.vz * dt;
}

/// Les bunkers. n : 1 ouvert, 2 couvert, 3 enterré.
pub const BUNKER_PV: f64 = 420.0;
/// Enterré, on ne le voit plus tant qu'il est au-dessus de cette part.
pub const BUNKER_CACHE: f64 = 50.0;
/// Ce que gagnent les coups de ceux qui tirent posés sur son rebord.
pub const BUNKER_APPUI: [f64; 4] = [1.0, 1.3, 1.6, 1.9];
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EtatBunker {
    pub c: usize,
    pub n: u8,
    /// De 0 à 100.
    pub etat: f64,
}
