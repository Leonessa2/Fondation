// Les calculs de la bataille, faits seulement de + − × ÷ et de racines : tout appareil trouve le même nombre, au bit près, et le serveur aussi (crates/moteur/src/tranchees/calcul.rs, à changer en même temps).
export const PI = Math.PI;
const P1 = 1.57079632673412561417e+00, P2 = 6.07710050650619224932e-11, DEUX_PI = 6.36619772367581382433e-01;
const S = [-1.66666666666666324348e-01, 8.33333333332248946124e-03, -1.98412698298579493134e-04, 2.75573137070700676789e-06, -2.50507602534068634195e-08, 1.58969099521155010221e-10];
const C = [4.16666666666666019037e-02, -1.38888888888741095749e-03, 2.48015872894767294178e-05, -2.75573143513906633035e-07, 2.08757232129817482790e-09, -1.13596475577881948265e-11];
const ks = (r) => { const z = r * r; return r + r * z * (S[0] + z * (S[1] + z * (S[2] + z * (S[3] + z * (S[4] + z * S[5]))))); };
const kc = (r) => { const z = r * r; return 1 - .5 * z + z * z * (C[0] + z * (C[1] + z * (C[2] + z * (C[3] + z * (C[4] + z * C[5]))))); };
const quart = (x, q) => { const n = Math.floor(x * DEUX_PI + .5), r = (x - n * P1) - n * P2; let k = (n + q) % 4; if (k < 0) k += 4; return k === 0 ? ks(r) : k === 1 ? kc(r) : k === 2 ? -ks(r) : -kc(r); };
export const sin = (x) => quart(x, 0), cos = (x) => quart(x, 1);
const A = [3.33333333333329318027e-01, -1.99999999998764832476e-01, 1.42857142725034663711e-01, -1.11111104054623557880e-01, 9.09088713343650656196e-02, -7.69187620504482999495e-02, 6.66107313738753120669e-02, -5.83357013379057348645e-02, 4.97687799461593236017e-02, -3.65315727442169155270e-02, 1.62858201153657823623e-02];
const serie = (x) => { const z = x * x, w = z * z; return x * (z * (A[0] + w * (A[2] + w * (A[4] + w * (A[6] + w * (A[8] + w * A[10]))))) + w * (A[1] + w * (A[3] + w * (A[5] + w * (A[7] + w * A[9]))))); };
export const atan = (v) => { const x = v < 0 ? -v : v; let r; if (x < .4375) r = x - serie(x); else { let h, t; if (x < .6875) { h = 4.63647609000806093515e-01; t = (2 * x - 1) / (2 + x); } else if (x < 1.1875) { h = 7.85398163397448278999e-01; t = (x - 1) / (x + 1); } else if (x < 2.4375) { h = 9.82793723247329054082e-01; t = (x - 1.5) / (1 + 1.5 * x); } else { h = 1.57079632679489655800; t = -1 / x; } r = h - (serie(t) - t); } return v < 0 ? -r : r; };
export const atan2 = (y, x) => { if (x === 0) return y === 0 ? 0 : y > 0 ? PI / 2 : -PI / 2; const a = atan(y / x); return x > 0 ? a : y < 0 ? a - PI : a + PI; };
const LN2A = 6.93147180369123816490e-01, LN2B = 1.90821492927058770002e-10, INV = [1, 1, 1 / 2, 1 / 6, 1 / 24, 1 / 120, 1 / 720, 1 / 5040, 1 / 40320, 1 / 362880, 1 / 3628800, 1 / 39916800, 1 / 479001600];
export const exp = (x) => { if (x < -700) return 0; const k = Math.floor(x / 6.93147180559945286227e-01 + .5), r = (x - k * LN2A) - k * LN2B; let s = INV[12]; for (let i = 11; i >= 0; i--) s = s * r + INV[i]; for (let i = 0; i < k; i++) s *= 2; for (let i = 0; i > k; i--) s *= .5; return s; };
export const hypot = (x, z) => Math.sqrt(x * x + z * z);
/** x à la puissance dix, et la racine dixième de s, cherchée à partir d'un nombre plus grand qu'elle. */
export const dix = (x) => { const a = x * x, b = a * a; return b * b * a; };
export const racine10 = (s, haut) => { if (s <= 0) return 0; let y = haut; for (let i = 0; i < 9; i++) { const a = y * y, b = a * a; y = (9 * y + s / (b * b * y)) / 10; } return y; };
