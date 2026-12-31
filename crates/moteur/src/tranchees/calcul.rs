//! Les calculs de la bataille, faits seulement de + − × ÷ et de racines : le serveur trouve le même nombre que tous les
//! navigateurs, au bit près. La jumelle de `defense/js/calcul.js` : toute retouche se fait dans les deux.
#![allow(clippy::excessive_precision, clippy::approx_constant)]

pub const PI: f64 = std::f64::consts::PI;
const P1: f64 = 1.57079632673412561417e+00;
const P2: f64 = 6.07710050650619224932e-11;
const DEUX_PI: f64 = 6.36619772367581382433e-01;
const S: [f64; 6] = [
    -1.66666666666666324348e-01,
    8.33333333332248946124e-03,
    -1.98412698298579493134e-04,
    2.75573137070700676789e-06,
    -2.50507602534068634195e-08,
    1.58969099521155010221e-10,
];
const C: [f64; 6] = [
    4.16666666666666019037e-02,
    -1.38888888888741095749e-03,
    2.48015872894767294178e-05,
    -2.75573143513906633035e-07,
    2.08757232129817482790e-09,
    -1.13596475577881948265e-11,
];
const A: [f64; 11] = [
    3.33333333333329318027e-01,
    -1.99999999998764832476e-01,
    1.42857142725034663711e-01,
    -1.11111104054623557880e-01,
    9.09088713343650656196e-02,
    -7.69187620504482999495e-02,
    6.66107313738753120669e-02,
    -5.83357013379057348645e-02,
    4.97687799461593236017e-02,
    -3.65315727442169155270e-02,
    1.62858201153657823623e-02,
];

fn ks(r: f64) -> f64 {
    let z = r * r;
    r + r * z * (S[0] + z * (S[1] + z * (S[2] + z * (S[3] + z * (S[4] + z * S[5])))))
}
fn kc(r: f64) -> f64 {
    let z = r * r;
    1.0 - 0.5 * z + z * z * (C[0] + z * (C[1] + z * (C[2] + z * (C[3] + z * (C[4] + z * C[5])))))
}
fn quart(x: f64, q: f64) -> f64 {
    let n = (x * DEUX_PI + 0.5).floor();
    let r = (x - n * P1) - n * P2;
    let mut k = (n + q) % 4.0;
    if k < 0.0 {
        k += 4.0;
    }
    if k == 0.0 {
        ks(r)
    } else if k == 1.0 {
        kc(r)
    } else if k == 2.0 {
        -ks(r)
    } else {
        -kc(r)
    }
}
pub fn sin(x: f64) -> f64 {
    quart(x, 0.0)
}
pub fn cos(x: f64) -> f64 {
    quart(x, 1.0)
}
fn serie(x: f64) -> f64 {
    let z = x * x;
    let w = z * z;
    x * (z * (A[0] + w * (A[2] + w * (A[4] + w * (A[6] + w * (A[8] + w * A[10])))))
        + w * (A[1] + w * (A[3] + w * (A[5] + w * (A[7] + w * A[9])))))
}
pub fn atan(v: f64) -> f64 {
    let x = if v < 0.0 { -v } else { v };
    let r = if x < 0.4375 {
        x - serie(x)
    } else {
        let (h, t) = if x < 0.6875 {
            (4.63647609000806093515e-01, (2.0 * x - 1.0) / (2.0 + x))
        } else if x < 1.1875 {
            (7.85398163397448278999e-01, (x - 1.0) / (x + 1.0))
        } else if x < 2.4375 {
            (9.82793723247329054082e-01, (x - 1.5) / (1.0 + 1.5 * x))
        } else {
            (1.57079632679489655800, -1.0 / x)
        };
        h - (serie(t) - t)
    };
    if v < 0.0 {
        -r
    } else {
        r
    }
}
pub fn atan2(y: f64, x: f64) -> f64 {
    if x == 0.0 {
        return if y == 0.0 {
            0.0
        } else if y > 0.0 {
            PI / 2.0
        } else {
            -PI / 2.0
        };
    }
    let a = atan(y / x);
    if x > 0.0 {
        a
    } else if y < 0.0 {
        a - PI
    } else {
        a + PI
    }
}
const LN2A: f64 = 6.93147180369123816490e-01;
const LN2B: f64 = 1.90821492927058770002e-10;
const INV: [f64; 13] = [
    1.0,
    1.0,
    1.0 / 2.0,
    1.0 / 6.0,
    1.0 / 24.0,
    1.0 / 120.0,
    1.0 / 720.0,
    1.0 / 5040.0,
    1.0 / 40320.0,
    1.0 / 362880.0,
    1.0 / 3628800.0,
    1.0 / 39916800.0,
    1.0 / 479001600.0,
];
pub fn exp(x: f64) -> f64 {
    if x < -700.0 {
        return 0.0;
    }
    let k = (x / 6.93147180559945286227e-01 + 0.5).floor();
    let r = (x - k * LN2A) - k * LN2B;
    let mut s = INV[12];
    for i in (0..12).rev() {
        s = s * r + INV[i];
    }
    let k = k as i32;
    for _ in 0..k {
        s *= 2.0;
    }
    for _ in k..0 {
        s *= 0.5;
    }
    s
}
pub fn hypot(x: f64, z: f64) -> f64 {
    (x * x + z * z).sqrt()
}
pub fn dix(x: f64) -> f64 {
    let a = x * x;
    let b = a * a;
    b * b * a
}
pub fn racine10(s: f64, haut: f64) -> f64 {
    if s <= 0.0 {
        return 0.0;
    }
    let mut y = haut;
    for _ in 0..9 {
        let a = y * y;
        let b = a * a;
        y = (9.0 * y + s / (b * b * y)) / 10.0;
    }
    y
}
/// `Math.round` : la moitié va toujours vers le haut.
pub fn rond(x: f64) -> f64 {
    let f = x.floor();
    if x - f >= 0.5 {
        f + 1.0
    } else {
        f
    }
}
/// `Math.sign` : zéro reste zéro.
pub fn signe(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        0.0
    }
}
pub fn borne(v: f64, a: f64, b: f64) -> f64 {
    a.max(b.min(v))
}
/// L'angle ramené entre −π et π.
pub fn tourne(d: f64) -> f64 {
    d - rond(d / 6.28319) * 6.28319
}
/// Le hasard de la bataille : la même graine donne toujours la même suite.
#[derive(Debug, Clone)]
pub struct Alea(i32);
impl Alea {
    pub fn neuf(graine: i64) -> Self {
        Alea(graine as i32)
    }
    pub fn tire(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6D2B79F5);
        let g = self.0;
        let hors = |t: i32, n: u32| ((t as u32) >> n) as i32;
        let mut t = (g ^ hors(g, 15)).wrapping_mul(1 | g);
        t = t.wrapping_add((t ^ hors(t, 7)).wrapping_mul(61 | t)) ^ t;
        ((t ^ hors(t, 14)) as u32) as f64 / 4294967296.0
    }
}
