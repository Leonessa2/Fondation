// D1463 : le moteur 3D du replay de combat : WebGL2, image en grande plage de lumière, ombres portées, occultation,
// halo, mise au point. Repère : x à droite, y en haut, z vers le bas de la carte ; 1 unité = 9,5 unités de la carte.
import { allege, fermes } from '../../cinema-allege.js';
import { champ } from '../../cinema-champ.js';
import * as P from './cinema-programmes.js';
import * as MA from '../../cinema-matieres.js';
import * as BO from './cinema-bouclier.js';
import { CREUSE_F, CREUSE_V } from './cinema-terrain.js';
import { VERRE_F, VERRE_V, verre } from './cinema-coupole.js';
import { deplie, relief } from '../../cinema-lecture.js';

export const mul4 = (a, b) => { const o = new Float32Array(16); for (let i = 0; i < 4; i++) for (let j = 0; j < 4; j++) o[j * 4 + i] = a[i] * b[j * 4] + a[4 + i] * b[j * 4 + 1] + a[8 + i] * b[j * 4 + 2] + a[12 + i] * b[j * 4 + 3]; return o; };
export function vue(e, c, haut = [0, 1, 0]) {
  const n = norme([e[0] - c[0], e[1] - c[1], e[2] - c[2]]), r = norme(croix(haut, n)), u = croix(n, r);
  return new Float32Array([r[0], u[0], n[0], 0, r[1], u[1], n[1], 0, r[2], u[2], n[2], 0, -scal(r, e), -scal(u, e), -scal(n, e), 1]);
}
export const perspective = (f, a, n, l) => new Float32Array([f / a, 0, 0, 0, 0, f, 0, 0, 0, 0, (l + n) / (n - l), -1, 0, 0, (2 * l * n) / (n - l), 0]);
const ortho = (r, n, l) => new Float32Array([1 / r, 0, 0, 0, 0, 1 / r, 0, 0, 0, 0, -2 / (l - n), 0, 0, 0, -(l + n) / (l - n), 1]);
export const croix = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]], scal = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
export const norme = (a) => { const l = Math.hypot(a[0], a[1], a[2]) || 1; return [a[0] / l, a[1] / l, a[2] / l]; };
function inverse(m) {
  const o = new Float32Array(16), [a, b, c, d, e, f, g, h, i, j, k, l, p, q, r, s] = m;
  const A = a * f - b * e, B = a * g - c * e, C = a * h - d * e, D = b * g - c * f, E = b * h - d * f, F = c * h - d * g, G = i * q - j * p, H = i * r - k * p, I = i * s - l * p, J = j * r - k * q, K = j * s - l * q, L = k * s - l * r, t = 1 / (A * L - B * K + C * J + D * I - E * H + F * G);
  o.set([(f * L - g * K + h * J) * t, (c * K - b * L - d * J) * t, (q * F - r * E + s * D) * t, (k * E - j * F - l * D) * t, (g * I - e * L - h * H) * t, (a * L - c * I + d * H) * t, (r * C - p * F - s * B) * t, (i * F - k * C + l * B) * t, (e * K - f * I + h * G) * t, (b * I - a * K - d * G) * t, (p * E - q * C + s * A) * t, (j * C - i * E - l * A) * t, (f * H - e * J - g * G) * t, (a * J - b * H + c * G) * t, (q * B - p * D - r * A) * t, (i * D - j * B + k * A) * t]);
  return o;
}
// D1909 : les images se déplient à côté du calcul. Données telles quelles à la carte graphique, elles se dépliaient au moment de l'envoi, et tout attendait.
const image = async (src) => { const r = await fetch(src); if (!r.ok) throw Error('image absente : ' + src); return r.blob(); };
const ouvre = (b) => createImageBitmap(b, { colorSpaceConversion: 'none', premultiplyAlpha: 'none' });
const lire = async (src) => { const r = await fetch(src); if (!r.ok) throw Error(src + ' : ' + r.status); return r.arrayBuffer(); };

/** Le relief du lieu : lu une fois, puis interrogé par les unités comme par le dessin. */
const lis_ = (a, b, x) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };
export class Sol {
  /** D1710 : les petites images d'abord ; les grandes viennent ensuite (grand), et prennent leur place entre deux plans. */
  static async charge(id) {
    const s = new Sol(), [b, I] = await Promise.all([lire(`m3/sol_${id}.bin`), Sol.images(id, '_p')]); Object.assign(s, relief(b), I); s.id = id; s.formes = []; s.zero = 0;
    return s;
  }
  static async images(id, t) { const [pres, loin] = await Promise.all(['pres', 'loin'].map((k) => image(`m3/sol_${id}_${k}${t}.webp`).then(ouvre))); return { pres, loin }; }
  async grand() { if (!this.fin_) this.fin_ = Sol.images(this.id, '').then((I) => { this.neuf = I; }); return this.fin_; }
  static lis(D, n, m, x, y) { // B-spline cubique : aucune facette
    x = Math.min(n - 2.001, Math.max(1, x * n - .5)); y = Math.min(m - 2.001, Math.max(1, y * m - .5));
    const i = x | 0, j = y | 0, u = x - i, v = y - j, u1 = 1 - u, v1 = 1 - v, u3 = u * u * u, v3 = v * v * v, a = (u1 * u1 * u1) / 6, b = (3 * u3 - 6 * u * u + 4) / 6, c = (-3 * u3 + 3 * u * u + 3 * u + 1) / 6, d = u3 / 6;
    let k = (j - 1) * n + i - 1, s = ((v1 * v1 * v1) / 6) * (D[k] * a + D[k + 1] * b + D[k + 2] * c + D[k + 3] * d); k += n; s += ((3 * v3 - 6 * v * v + 4) / 6) * (D[k] * a + D[k + 1] * b + D[k + 2] * c + D[k + 3] * d);
    k += n; s += ((-3 * v3 + 3 * v * v + 3 * v + 1) / 6) * (D[k] * a + D[k + 1] * b + D[k + 2] * c + D[k + 3] * d); k += n; s += (v3 / 6) * (D[k] * a + D[k + 1] * b + D[k + 2] * c + D[k + 3] * d);
    return s / 32000;
  }
  /** D1732 : 0 sur la mer, 1 à dix pas de ses rives. Les collines ajoutées au loin s'arrêtent là : la mer reste plate jusqu'à l'horizon. */
  /** D1732 : l'eau en un point, de 0 (à sec) à 1 (au large) : les troupes y pataugent, rien n'y creuse et rien n'y poudroie. */
  gue(x, z) {
    if (this.id === 'aliare' || this.long || this.lac || !this.eau) return 0; const u = Math.min(558, Math.max(0, (x + 70) * 4 - .5)), v = Math.min(398, Math.max(0, (48.5 - z) * 4 - .5)), i = u | 0, j = v | 0, a = u - i, b = v - j, k = j * 560 + i, E = this.eau;
    return lis_(70, 185, (E[k] * (1 - a) + E[k + 1] * a) * (1 - b) + (E[k + 560] * (1 - a) + E[k + 561] * a) * b);
  }
  terres(x, z) {
    if (this.id === 'aliare') return 1; /* une mer de sable */ const n = 140, m = 100; let D = this.cote; if (!D) { D = this.cote = new Float32Array(n * m).fill(99); for (let k = 0; k < D.length; k++) { const q = ((k / n | 0) * 4 + 2) * 560 + (k % n) * 4 + 2; if (this.eau[q] > 100 && Math.abs(this.A[q]) < 400) D[k] = 0; }
      for (const s of [1, -1]) for (let q = 0; q < n * m; q++) { const k = s > 0 ? q : n * m - 1 - q, i = k % n, j = (k / n) | 0, v = (a, b, d) => (i + a < 0 || i + a >= n || j + b < 0 || j + b >= m ? 99 : D[k + b * n + a] + d); D[k] = Math.min(D[k], v(-s, 0, 1), v(0, -s, 1), v(-s, -s, 1.414), v(s, -s, 1.414)); } }
    x = Math.min(n - 1.01, Math.max(0, x + 69.5)); z = Math.min(m - 1.01, Math.max(0, 48 - z)); const i = x | 0, j = z | 0, u = x - i, v = z - j, k = j * n + i, d = (D[k] * (1 - u) + D[k + 1] * u) * (1 - v) + (D[k + n] * (1 - u) + D[k + n + 1] * u) * v; return lis_(1.2, 11, d);
  }
  brut(x, z) {
    const X = x, Z = z; if (this.long) { const m = (((x + 70) % 280) + 280) % 280; x = 70 - Math.abs(m - 140); } else if (Math.abs(x) > 69) x = Math.sign(x) * (138 - Math.abs(x)); if (z > 47.5) z = 95 - z; else if (z < -50.5) z = -101 - z; // au-delà de la carte : le reflet du relief
    let y = Sol.lis(this.A, 560, 400, (x + 70) / 140, (48.5 - z) / 100);
    const a = (x + 26) / 52, c = (17.5 - z) / 33, e = Math.min(a, 1 - a, c, 1 - c);
    if (e > 0) { const t = Math.min(1, e / .06), w = t * t * (3 - 2 * t); y += (Sol.lis(this.B, 520, 330, a, c) - y) * w; }
    const R = this.long ? Math.abs(Z) : Math.hypot(X * .8, Z), l = Math.min(1, Math.max(0, (R - 13) / 34)), d = Math.max(0, R - 40);
    return y * (7.5 + 12 * l * l * (3 - 2 * l)) + (d && Math.min(d, 90) * .075 * (1 + Math.sin(X * .071) * Math.cos(Z * .063 + 1)) * this.terres(x, z));
  }
  /** forme : { x, z, r, bord, h } : un replat (h : hauteur ajoutée, pour l'éperon d'un bastion). */
  forme(f) { let s = 0, n = 0; for (let i = 0; i < 60; i++) { const a = i * 2.4, d = f.r * Math.sqrt(i / 60); s += this.brut(f.x + Math.cos(a) * d, f.z + Math.sin(a) * d); n++; } f.y = s / n + (f.h || 0); this.formes.push(f); return f.y; }
  /** Le barrage : une retenue en amont, un canal en aval. Le point (x, z) dans son repère : X vers l'amont, Z le long du mur. */
  repere(x, z) { const l = this.lac, a = x - l.x, b = z - l.z; return [a * l.ca - b * l.sa, a * l.sa + b * l.ca]; }
  rive(X, Z) { const o = lis_(1.5, 4, X) * (.5 * Math.sin(X * 1.3 + Z * .7) + .35 * Math.sin(Z * 1.9 - X * .8)), a = Math.abs(X - 6.8) - 5.8, b = Math.abs(Z) - 4.2; return Math.hypot(Math.max(a, 0), Math.max(b, 0)) + Math.min(Math.max(a, b), 0) - 3 + o; }
  canal(X, Z, x, z) { const a = Math.abs(X + 2.5) - .7, b = Math.abs(Z + 3) - 2.4, c = Math.hypot(Math.max(a, 0), Math.max(b, 0)) + Math.min(Math.max(a, b), 0); const l = this.lac, u = Math.min(1, Math.max(0, (l.x - 3.6 - x) / 13)), o = l.z - 1.4 - 7.4 * u * u * (3 - 2 * u) + .7 * Math.sin(x * .33) * u; return Math.min(X < -1.9 ? Math.abs(z - o) / Math.hypot(1, 3.4 * u * (1 - u)) - .75 : 99, c); }
  /** Vrai là où rien ne pousse et où aucun rocher ne se pose : l'eau et le mur. */
  mouille(x, z) { if (!this.lac) return false; const [X, Z] = this.repere(x, z); return (X > .3 && this.rive(X, Z) < .35) || this.canal(X, Z, x, z) < .25 || (Math.abs(X) < 3.6 && Math.abs(Z) < 8.8); }
  h(x, z) {
    if (!this.lac) return this.sec(x, z); const l = this.lac, [X, Z] = this.repere(x, z); let y = this.sec(x, z);
    { const v = Math.abs(z - l.z), g = lis_(.5, -2.5, X) * lis_(-62, -44, x); if (g > 0) { const r = l.y - .012 * Math.hypot(x - l.bx, z - l.bz); y += (r + .10 * Math.max(-1, Math.min(1, y - l.y)) - y) * g * lis_(17.5, 12.5, v); y += Math.max(0, l.y + 1.25 * lis_(13, 18, v) - y) * g * lis_(12.5, 15, v) * lis_(34, 22, v); } }
    const c = this.canal(X, Z, x, z); if (c < .35) y -= .22 * lis_(.35, -.15, c);
    const w = 1 - lis_(17, 32, Math.hypot(X - 7, Z)); if (w <= 0) return y; const e = Math.max(0, Math.abs(Z) - 7.6), p = lis_(-Math.min(5, e * 1.1), .6 + Math.min(5, e * .5), X); if (p <= 0) return y;
    const P = l.y + 2.72 + Math.max(-.25, Math.min(1.8, (y - l.y) * .4)) + 1.0 * Math.exp(-(((Math.abs(Z) - 10) / 2.2) ** 2)) * (.7 + .3 * Math.sin(X * .9 + Z)), s = this.rive(X, Z), L = l.y + 2.3; return y + ((s < 0 ? L : L + .03 + (P - L) * lis_(0, 1.8, s)) - y) * p * w;
  }
  /** La voie du train : une bande de terrain adoucie, le long de z. */
  trace(z, a = -70, b = 70) { const n = Math.round(b - a), H = Array.from({ length: n + 1 }, (_, i) => this.sec(i + a, z)); this.voie = { z, a, H: H.map((_, i) => { let s = 0, p = 0; for (let k = -7; k < 8; k++) { const v = H[Math.max(0, Math.min(n, i + k))], w = 8 - Math.abs(k); s += v * w; p += w; } return s / p; }) }; }
  ligne(x) { const H = this.voie.H, u = Math.max(0, Math.min(H.length - 1.01, x - this.voie.a)), i = Math.floor(u); return H[i] + (H[i + 1] - H[i]) * (u - i); }
  sec(x, z) {
    const y = this.terre(x, z), v = this.voie; if (!v) return y; const d = Math.abs(z - v.z), l = this.ligne(x); return y + (l + (y - l) * .35 * lis_(1.2, 5, d) - y) * lis_(13, 1.3, d);
  }
  terre(x, z) {
    let y = this.brut(x, z);
    for (const f of this.formes) { let d = Math.hypot(x - f.x, z - f.z); if (d > f.r + f.bord * 1.6) continue; if (f.h) d += f.bord * .22 * (Math.sin(Math.atan2(z - f.z, x - f.x) * 9) + .6 * Math.sin(Math.atan2(z - f.z, x - f.x) * 23 + 1)); const t = Math.min(1, Math.max(0, (d - f.r) / f.bord)), w = 1 - t * t * (3 - 2 * t); y += (f.y - y) * w; if (f.mur) { const a = Math.atan2(z - f.z, x - f.x), n = .62 + .24 * Math.sin(a * 7 + f.x) + .20 * Math.sin(a * 17 + 2) + .10 * Math.sin(a * 41), e = (d - f.mur) / (d > f.mur ? .62 : .22); /* D1709 : la terre tassée au pied du mur, et nulle part dans la cour */ y += .23 * n * Math.exp(-e * e); } }
    return y;
  }
  /** Un long couloir, pour la course du train : une grille régulière, dessinée par tranches (serrées près de l'œil, lâches au loin). */
  couloir(fin) {
    const pas = fin ? .32 : .44, C = 96, T = Math.ceil((this.long[1] - this.long[0]) / (pas * C)), n = T * C + 1, L = 150, p = 22, m = fin ? 151 : 101, Z = Array.from({ length: m }, (_, i) => { const t = (i / (m - 1)) * 2 - 1; return Math.sign(t) * (Math.abs(t) * p + (L - p) * Math.pow(Math.abs(t), 4.2)); }), H = new Float32Array(n * m), V = new Float32Array(n * m * 6), x0 = this.long[0];
    for (let j = 0; j < m; j++) for (let i = 0; i < n; i++) H[j * n + i] = this.h(x0 + i * pas, Z[j]);
    for (let j = 0; j < m; j++) for (let i = 0; i < n; i++) { const k = j * n + i, i0 = Math.max(0, i - 1), i1 = Math.min(n - 1, i + 1), j0 = Math.max(0, j - 1), j1 = Math.min(m - 1, j + 1), a = -(H[j * n + i1] - H[j * n + i0]) / ((i1 - i0) * pas), b = -(H[j1 * n + i] - H[j0 * n + i]) / (Z[j1] - Z[j0]), l = 1 / Math.hypot(a, 1, b), o = k * 6; V[o] = x0 + i * pas; V[o + 1] = H[k]; V[o + 2] = Z[j]; V[o + 3] = a * l; V[o + 4] = l; V[o + 5] = b * l; }
    const pres = C * (m - 1) * 6, loin = pres / 4, I = new Uint32Array(T * (pres + loin)), parts = []; let q = 0;
    for (let t = 0; t < T; t++) { const P = { x: x0 + (t + .5) * C * pas, o: [] }; for (const e of [1, 4]) { P.o.push(q); for (let j = 0; j < m - 1; j++) for (let i = t * C; i < (t + 1) * C; i += e) { const k = j * n + i; I[q++] = k; I[q++] = k + n; I[q++] = k + e; I[q++] = k + e; I[q++] = k + n; I[q++] = k + n + e; } } parts.push(P); }
    return { V, I, parts, pres, loin, demi: C * pas * .5 };
  }
  maille(fin) {
    if (this.long) return this.couloir(fin);
    const ax = (n, p, L) => Array.from({ length: n + 1 }, (_, i) => { const t = (i / n) * 2 - 1; return Math.sign(t) * (Math.abs(t) * p + (L - p) * Math.pow(Math.abs(t), 4.2)); });
    const dense = (a, b, p, L, n) => { const o = []; for (let i = n; i > 0; i--) o.push(a - (L + a) * Math.pow(i / n, 2.6)); for (let v = a; v < b + p * .5; v += p) o.push(v); const z = o[o.length - 1]; for (let i = 1; i <= n; i++) o.push(z + (L - z) * Math.pow(i / n, 2.6)); return o; }; /* la grille est serrée et régulière là où l'on construit */
    const X = dense(-20.6, 20.6, fin ? .098 : .17, 170, fin ? 56 : 38), Z = dense(-15.1, 17.1, fin ? .098 : .17, 150, fin ? 52 : 36), n = X.length, m = Z.length, H = new Float32Array(n * m), V = new Float32Array(n * m * 6), I = new Uint32Array((n - 1) * (m - 1) * 6);
    for (let j = 0; j < m; j++) for (let i = 0; i < n; i++) H[j * n + i] = this.h(X[i], Z[j]);
    for (let j = 0; j < m; j++) for (let i = 0; i < n; i++) {
      const k = j * n + i, i0 = Math.max(0, i - 1), i1 = Math.min(n - 1, i + 1), j0 = Math.max(0, j - 1), j1 = Math.min(m - 1, j + 1), N = norme([-(H[j * n + i1] - H[j * n + i0]) / (X[i1] - X[i0]), 1, -(H[j1 * n + i] - H[j0 * n + i]) / (Z[j1] - Z[j0])]);
      V.set([X[i], H[k], Z[j], ...N], k * 6);
    }
    let q = 0;
    for (let j = 0; j < m - 1; j++) for (let i = 0; i < n - 1; i++) { const k = j * n + i; I[q++] = k; I[q++] = k + n; I[q++] = k + 1; I[q++] = k + 1; I[q++] = k + n; I[q++] = k + n + 1; }
    return fin ? this.falaises({ V, I, X, Z, n, m }) : { V, I };
  }
  /** D1732 : les parois. Une grille posée à plat n'a que trois points pour descendre une falaise : chaque case raide est redécoupée, et la carte
   *  graphique y taille la roche (voir SOL_V). La longueur de la normale dit de combien (1 : rien) ; au bord des cases redécoupées, rien, et l'arête
   *  reste celle de la grande case : aucun jour. */
  falaises({ V, I, X, Z, n, m }) {
    const K = 4, raide = (k) => 1 - lis_(.62, .83, V[k * 6 + 4]), C = new Uint8Array(n * m), L = [], dans = (v, l) => Math.abs(v) < l; for (let j = 0; j < m - 1; j++) for (let i = 0; i < n - 1; i++) { const k = j * n + i; /* une marche basse ne se creuse pas comme une paroi */ if (dans(X[i], 38) && dans(Z[j], 30) && Math.min(V[k * 6 + 4], V[k * 6 + 10], V[(k + n) * 6 + 4], V[(k + n) * 6 + 10]) < .80) { C[k] = 1; L.push(k); } }
    const taille = (k) => { const i = k % n, j = (k / n) | 0; let a = 99, b = -99; for (let t = -4; t < 5; t += 2) for (let s = -4; s < 5; s += 2) { const q = Math.min(m - 1, Math.max(0, j + t)) * n + Math.min(n - 1, Math.max(0, i + s)), y = V[q * 6 + 1]; if (y < a) a = y; if (y > b) b = y; } return raide(k) * lis_(.12, 1.15, b - a); };
    if (!L.length) return { V, I }; const Q = (K + 1) * (K + 1), v0 = n * m, W = new Float32Array((v0 + L.length * Q) * 6); W.set(V); const J = new Uint32Array(I.length + L.length * (K * K - 1) * 6); let q = 0; for (let k = 0, o = 0; k < n * m && o < I.length; k++) { if (k % n === n - 1) continue; if (!C[k]) for (let e = 0; e < 6; e++) J[q++] = I[o + e]; o += 6; }
    let p = v0; const c = (k) => C[k] || 0;
    for (const k of L) { const i = k % n, j = (k / n) | 0, P = [k, k + 1, k + n, k + n + 1], y = P.map((a) => V[a * 6 + 1]), r = P.map(taille), g = c(k - 1), d = c(k + 1), h = c(k - n), b = c(k + n), coin = [g && h && c(k - n - 1), d && h && c(k - n + 1), g && b && c(k + n - 1), d && b && c(k + n + 1)], de = p;
      for (let t = 0; t <= K; t++) for (let s = 0; s <= K; s++, p++) { const u = s / K, v = t / K, w = [(1 - u) * (1 - v), u * (1 - v), (1 - u) * v, u * v], x = X[i] + (X[i + 1] - X[i]) * u, z = Z[j] + (Z[j + 1] - Z[j]) * v, bs = !s ? g : s === K ? d : 1, bt = !t ? h : t === K ? b : 1, cn = (!s || s === K) && (!t || t === K) ? coin[(s ? 1 : 0) + (t ? 2 : 0)] : 1, lib = bs && bt && cn, N = [3, 4, 5].map((e) => w.reduce((a, f, l) => a + f * V[P[l] * 6 + e], 0)), l = (1 + (lib ? w.reduce((a, f, e) => a + f * r[e], 0) : 0)) / Math.hypot(...N), o = p * 6; W[o] = x; W[o + 1] = bs && bt ? this.h(x, z) : w.reduce((a, f, e) => a + f * y[e], 0); W[o + 2] = z; W[o + 3] = N[0] * l; W[o + 4] = N[1] * l; W[o + 5] = N[2] * l; }
      for (let t = 0; t < K; t++) for (let s = 0; s < K; s++) { const a = de + t * (K + 1) + s; J[q++] = a; J[q++] = a + K + 1; J[q++] = a + 1; J[q++] = a + 1; J[q++] = a + K + 1; J[q++] = a + K + 2; } }
    return { V: W, I: J.subarray(0, q) };
  }
}

const CASES = [1 / 75, 1 / 32];
const MAXI = 2600, PAS = 20; // réels par exemplaire : trois lignes de matrice, l'état, la pose
const NOIR = new Float32Array(32);
const D_OFFICE = { ombre: [P.OMB_V, P.OMB_F], solombre: [P.SOLOMBRE_V, P.OMB_F], sol: [P.SOL_V, P.SOL_F], ciel: [P.PLEIN, P.CIEL], effet: [P.EFF_V, P.EFF_F], recolle: [P.PLEIN, P.RECOLLE_F], prof: [P.PLEIN, P.PROF_F], fond: [P.PLEIN, P.FOND_F], ssao: [P.PLEIN, P.SSAO_F], compo: [P.PLEIN, P.COMPO_F], film: [P.PLEIN, P.FILM_F], bas: [P.PLEIN, P.BAS_F], haut: [P.PLEIN, P.HAUT_F], fin: [P.PLEIN, P.FIN_F], lisse: [P.PLEIN, P.LISSE_F], bruit: [P.PLEIN, P.BRUIT], pente: [P.PLEIN, P.PENTE], pentes: [P.PLEIN, MA.PENTES], trace: [P.TRACE_V, P.TRACE_F], creuse: [CREUSE_V, CREUSE_F] };
const A_LA_DEMANDE = { eau: [P.EAU_V, P.EAU_F], mucus: [P.MUCUS_V, P.MUCUS_F], ombremucus: [P.MUCUS_V, P.OMB_F], verre: [VERRE_V, VERRE_F], bouclier: [BO.BOUCLIER_V, BO.BOUCLIER_F], contour: [BO.CONTOUR_V, BO.CONTOUR_F] };
/** Les images que tous les programmes de matière lisent gardent leur place : on passe d'un programme à l'autre sans rien relier. */
const PLACES = { uBruit: 0, uPenteB: 1, uOmbre: 2, uOmbreF: 3, uDet: 4, uNap: 5, uNapN: 6, uSolH: 7, uOs: 12, uChC: 13, uChL: 14 };
const REPOS = { uRuine: 0, uRuineH: 0, uRigide: 0, uFeu: 0, uSale: 1, uFen: [.02, .02], uAncre: 0, uJoint: 1, uChD: 0, uNum: [0, 0, 0, 0], uNumT: [0, 0, 0, 0], uSouffle: 0, uSouffleF: 0, uDens: 1, uFondu: .20, uTeint: [1, 1, 1], uCamp: [.1, .4, .9], uPeint: [.2, .22, .24], uLueur: [.6, .9, 1] };
export class Moteur {
  /** niveau : la qualité de départ, de 0 (la plus haute) à 4. À partir de 3, l'appareil est petit : images, ombres et modèles légers. */
  lie = null; // D1744 : pendant une image, la texture posée à chaque place, pour ne pas la reposer ; rien en dehors, où d'autres mains les changent
  constructor(canvas, niveau = 0) {
    const g = (this.g = canvas.getContext('webgl2', { antialias: false, alpha: false, powerPreference: 'high-performance', preserveDrawingBuffer: false }));
    if (!g || !g.getExtension('EXT_color_buffer_float')) throw Error('WebGL2 indisponible');
    g.getExtension('OES_texture_float_linear');
    // D1744 : sous Windows, lire les valeurs « par face » (matière, exemplaire) sur le premier coin évite une étape entière à la carte graphique. Les trois
    // coins d'une face portent toujours la même matière : l'image ne change pas.
    const coin = g.getExtension('WEBGL_provoking_vertex'); if (coin) coin.provokingVertexWEBGL(coin.FIRST_VERTEX_CONVENTION_WEBGL);
    this.c = canvas; this.prog = {}; this.modeles = {}; this.niveau = niveau; this.leger = niveau > 2; this.dim = null; this.lots = new Map();
    // D1710 : ce qui sert partout se prépare d'emblée ; le reste (voir A_LA_DEMANDE et les matières), seulement si la scène le montre
    for (const k in D_OFFICE) this.demande(k); for (let k = 0; k < MA.COUCHES; k++) this.demande('hauteur' + k); this.vide = g.createVertexArray();
    this.exemplaires = g.createBuffer(); g.bindBuffer(g.ARRAY_BUFFER, this.exemplaires); g.bufferData(g.ARRAY_BUFFER, MAXI * PAS * 4, g.DYNAMIC_DRAW);
    this.E = new Float32Array(MAXI * PAS);
  }
  compile(k, v, f) { if (this.leger) f = P.allege(f); const g = this.g, sh = (t, s) => { const o = g.createShader(t); g.shaderSource(o, s); g.compileShader(o); return o; }, p = g.createProgram(), a = sh(g.VERTEX_SHADER, v), b = sh(g.FRAGMENT_SHADER, f); g.attachShader(p, a); g.attachShader(p, b); g.linkProgram(p); this.prog[k] = { p, a, b, u: {} }; }
  /** Le programme d'une famille de matières dans cette scène : les ouvrages d'une colonie infestée ont le leur. */
  vrai(k) { return this.infeste && /^machine\|[^0-]/.test(k) ? k + '|m' : k; }
  /** Commande un programme, s'il ne l'est pas déjà : la carte graphique le prépare pendant que le reste se charge. */
  demande(k) { if (this.prog[k]) return; const h = k.match(/^hauteur(\d)$/), l = D_OFFICE[k] || A_LA_DEMANDE[k] || (h ? [P.PLEIN, MA.HAUTEUR.replace('uniform float uK,uT;', `const float uK=${h[1]}.;uniform float uT;`)] : [P.MOD_V, P.matiere(k)]); this.compile(k, ...l); }
  /** Attend et vérifie des programmes (la carte graphique les prépare ensemble). */
  async verifie(noms = Object.keys(this.prog)) { noms = noms.filter((k) => !this.prog[k].ok);
    const g = this.g, x = g.getExtension('KHR_parallel_shader_compile');
    if (x) for (const k of noms) while (!g.getProgramParameter(this.prog[k].p, x.COMPLETION_STATUS_KHR)) await new Promise((r) => setTimeout(r, 15));
    for (const k of noms) this.releve(k);
  }
  releve(k) { this.demande(k); const g = this.g, o = this.prog[k]; if (o.ok) return o; if (!g.getProgramParameter(o.p, g.LINK_STATUS)) throw Error(k + ' : ' + (g.getShaderInfoLog(o.a) || '') + (g.getShaderInfoLog(o.b) || '') + (g.getProgramInfoLog(o.p) || '')); const n = g.getProgramParameter(o.p, g.ACTIVE_UNIFORMS); for (let i = 0; i < n; i++) { const a = g.getActiveUniform(o.p, i); o.u[a.name.replace('[0]', '')] = { l: g.getUniformLocation(o.p, a.name), t: a.type }; }
    // D1727 : chaque image à sa place dès le départ. Restée à 0, une image en volume y croise le bruit, et la carte graphique refuse de dessiner (les Marines d'un combat sans véhicule)
    g.useProgram(o.p); this.nu = k; for (const c in o.u) if (c in PLACES) g.uniform1i(o.u[c].l, PLACES[c]); o.ok = 1; return o; }
  async pret() {
    const g = this.g; await this.verifie([...Object.keys(D_OFFICE), ...Array.from({ length: MA.COUCHES }, (_, k) => 'hauteur' + k)]);
    this.bruit = this.texture(512, 512, g.RGBA8, g.RGBA, g.UNSIGNED_BYTE, null, { filtre: g.LINEAR_MIPMAP_LINEAR, repete: 1 });
    const f = g.createFramebuffer(); g.bindFramebuffer(g.FRAMEBUFFER, f); g.framebufferTexture2D(g.FRAMEBUFFER, g.COLOR_ATTACHMENT0, g.TEXTURE_2D, this.bruit, 0); g.viewport(0, 0, 512, 512); this.plein('bruit', {}); g.bindTexture(g.TEXTURE_2D, this.bruit); g.generateMipmap(g.TEXTURE_2D);
    this.penteB = this.texture(512, 512, g.RGBA16F, g.RGBA, g.HALF_FLOAT, null, { filtre: g.LINEAR_MIPMAP_LINEAR, repete: 1 }); g.framebufferTexture2D(g.FRAMEBUFFER, g.COLOR_ATTACHMENT0, g.TEXTURE_2D, this.penteB, 0); this.plein('pente', { uC: this.bruit }); g.bindTexture(g.TEXTURE_2D, this.penteB); g.generateMipmap(g.TEXTURE_2D); g.deleteFramebuffer(f);
    const an = g.getExtension('EXT_texture_filter_anisotropic'); this.aniso = an; if (an) g.texParameterf(g.TEXTURE_2D, an.TEXTURE_MAX_ANISOTROPY_EXT, 4);
    this.matieres(this.leger ? 512 : 1024); this.terrain = { uSolH: this.bruit, uSolR: [0, 0, 1, 1], uSolZ: -99, uFosse: this.bruit, uFosseR: [999, 999, 1, 1] };
    const N = (this.No = this.leger ? 1024 : 2048); [this.ombre, this.ombreS] = [0, 1].map(() => { const tx = g.createTexture(); g.bindTexture(g.TEXTURE_2D_ARRAY, tx); g.texStorage3D(g.TEXTURE_2D_ARRAY, 1, g.DEPTH_COMPONENT24, N, N, 2);
    for (const [a, b] of [[g.TEXTURE_MIN_FILTER, g.LINEAR], [g.TEXTURE_MAG_FILTER, g.LINEAR], [g.TEXTURE_WRAP_S, g.CLAMP_TO_EDGE], [g.TEXTURE_WRAP_T, g.CLAMP_TO_EDGE], [g.TEXTURE_COMPARE_MODE, g.COMPARE_REF_TO_TEXTURE], [g.TEXTURE_COMPARE_FUNC, g.LEQUAL]]) g.texParameteri(g.TEXTURE_2D_ARRAY, a, b); return tx; }); // la seconde ne garde que l'ombre du décor
    [this.fbO, this.fbS] = [this.ombre, this.ombreS].map((tx) => [0, 1].map((i) => { const b = g.createFramebuffer(); g.bindFramebuffer(g.FRAMEBUFFER, b); g.framebufferTextureLayer(g.FRAMEBUFFER, g.DEPTH_ATTACHMENT, tx, 0, i); g.drawBuffers([g.NONE]); g.readBuffer(g.NONE); return b; }));
    this.effV = g.createBuffer(); this.effA = g.createVertexArray(); g.bindVertexArray(this.effA); g.bindBuffer(g.ARRAY_BUFFER, this.effV); g.bufferData(g.ARRAY_BUFFER, 4000 * 64, g.DYNAMIC_DRAW); for (let i = 0; i < 4; i++) { g.enableVertexAttribArray(i); g.vertexAttribPointer(i, 4, g.FLOAT, false, 64, i * 16); g.vertexAttribDivisor(i, 1); } g.bindVertexArray(null); if (!this.planche) { this.planche = g.createTexture(); g.bindTexture(g.TEXTURE_2D_ARRAY, this.planche); g.texStorage3D(g.TEXTURE_2D_ARRAY, 1, g.RGBA8, 1, 1, 8); }
  }
  texture(w, h, f, e, t, d, { filtre, repete, niveaux } = {}) { if (this.lie) this.lie = []; const g = this.g, x = g.createTexture(); g.bindTexture(g.TEXTURE_2D, x); if (d instanceof ImageBitmap) { g.texImage2D(g.TEXTURE_2D, 0, f, e, t, d); } else g.texImage2D(g.TEXTURE_2D, 0, f, w, h, 0, e, t, d || null); const m = filtre || g.LINEAR; g.texParameteri(g.TEXTURE_2D, g.TEXTURE_MIN_FILTER, m); g.texParameteri(g.TEXTURE_2D, g.TEXTURE_MAG_FILTER, m === g.NEAREST ? m : g.LINEAR); const r = repete === 2 ? g.MIRRORED_REPEAT : repete ? g.REPEAT : g.CLAMP_TO_EDGE; g.texParameteri(g.TEXTURE_2D, g.TEXTURE_WRAP_S, r); g.texParameteri(g.TEXTURE_2D, g.TEXTURE_WRAP_T, r); if (niveaux) { g.generateMipmap(g.TEXTURE_2D); if (this.aniso) g.texParameterf(g.TEXTURE_2D, this.aniso.TEXTURE_MAX_ANISOTROPY_EXT, 8); } return x; }
  /** Les films de feu et de fumée, un par couche. D1710 : une image sans transparence, recomposée par la carte graphique ; une par image du replay, pour ne rien figer. */
  async planches(noms, t) {
    const g = this.g, L = await Promise.all(noms.map((n) => image(`m3/feu_${n}${t}.webp`))); await this.verifie(['film']); let i = await ouvre(L[0]); const T = i.width; if (i.height > g.getParameter(g.MAX_TEXTURE_SIZE)) return;
    const x = g.createTexture(), f = g.createFramebuffer(); g.bindTexture(g.TEXTURE_2D_ARRAY, x); g.texStorage3D(g.TEXTURE_2D_ARRAY, 5, g.RGBA8, T, T, L.length); for (const [c, v] of [[g.TEXTURE_MIN_FILTER, g.LINEAR_MIPMAP_LINEAR], [g.TEXTURE_WRAP_S, g.CLAMP_TO_EDGE], [g.TEXTURE_WRAP_T, g.CLAMP_TO_EDGE]]) g.texParameteri(g.TEXTURE_2D_ARRAY, c, v);
    for (let k = 0; k < L.length; k++) { if (k) i = await ouvre(L[k]); const s = this.texture(0, 0, g.RGB8, g.RGB, g.UNSIGNED_BYTE, i, { filtre: g.NEAREST }); g.bindFramebuffer(g.FRAMEBUFFER, f); g.framebufferTextureLayer(g.FRAMEBUFFER, g.COLOR_ATTACHMENT0, x, 0, k); g.viewport(0, 0, T, T); g.disable(g.DEPTH_TEST); g.disable(g.BLEND); this.plein('film', { uC: s }); g.bindFramebuffer(g.FRAMEBUFFER, null); g.deleteTexture(s); i.close(); }
    g.deleteFramebuffer(f); g.bindTexture(g.TEXTURE_2D_ARRAY, x); g.generateMipmap(g.TEXTURE_2D_ARRAY); if (this.planche) g.deleteTexture(this.planche); this.planche = x;
  }
  /** Les grandes images du sol, une fois reçues, prennent la place des petites. */
  affine(sol) { const g = this.g, I = sol.neuf; if (!I || !sol.t) return; sol.neuf = null; for (const k of ['pres', 'loin']) { g.deleteTexture(sol.t[k]); sol.t[k] = this.imageSol(I[k]); I[k].close(); } this.ts = sol.t; }
  imageSol(i) { const g = this.g; return this.texture(0, 0, g.RGB8, g.RGB, g.UNSIGNED_BYTE, i, { filtre: g.LINEAR_MIPMAP_LINEAR, repete: 2, niveaux: 1 }); }
  lieu(sol, fin, muc) { this.traces(1); this.creuse(null, 1); this.poseMucus(muc, fin); const g = this.g, mai = sol.maille(fin), { V, I } = mai; if (this.sol) { g.deleteBuffer(this.sol.v); g.deleteBuffer(this.sol.i); g.deleteVertexArray(this.sol.a); } const a = g.createVertexArray(), v = g.createBuffer(), i = g.createBuffer(); g.bindVertexArray(a); g.bindBuffer(g.ARRAY_BUFFER, v); g.bufferData(g.ARRAY_BUFFER, V, g.STATIC_DRAW); g.enableVertexAttribArray(0); g.vertexAttribPointer(0, 3, g.FLOAT, false, 24, 0); g.enableVertexAttribArray(1); g.vertexAttribPointer(1, 3, g.FLOAT, false, 24, 12); g.bindBuffer(g.ELEMENT_ARRAY_BUFFER, i); g.bufferData(g.ELEMENT_ARRAY_BUFFER, I, g.STATIC_DRAW); g.bindVertexArray(null); this.sol = { a, v, i, n: I.length, mai: mai.parts && { parts: mai.parts, pres: mai.pres, loin: mai.loin, demi: mai.demi } }; this.long = sol.long;
    if (!sol.t) { g.pixelStorei(g.UNPACK_ALIGNMENT, 1); sol.t = { pres: this.imageSol(sol.pres), loin: this.imageSol(sol.loin),  eau: this.texture(560, 400, g.R8, g.RED, g.UNSIGNED_BYTE, sol.eau, { repete: 2 }) }; g.pixelStorei(g.UNPACK_ALIGNMENT, 4); } this.ts = sol.t; this.reliefSol(sol, muc); }
  /** D1744 : les versions de loin d'un engin, à la suite de ses points. fin : le côté de leurs cases, en part de la demi-taille ; le moteur les choisit quand une case tient dans un pixel. */
  loin(m) { if (m.I.length < 9000 || m.J) return m; const A = new Uint8Array(m.V.buffer || m.V, m.V.byteOffset || 0, m.V.byteLength), L = CASES.map((c) => allege(A, m.I, c)), V = new Uint8Array(A.length + L.reduce((n, l) => n + l.V.length, 0)); V.set(A); let o = A.length; const [K, J] = L.map((l) => { V.set(l.V, o); const d = o / 20; o += l.V.length; const I = l.I.map((i) => i + d); I.dos = fermes(l.V, l.I); return I; }); return { ...m, V, K, J, fin: CASES }; }
  /** Enregistre un modèle : genre 0 rigide, 1 créature à os, 2 véhicule, 4 ville qui s'effondre ; prog : vif ou machine. */
  modele(nom, m, prog, genre, u = {}) { const g = this.g, v = g.createBuffer(), pres = m, V0 = m.V; m = genre === 2 ? this.loin(m) : m; const B = new Uint8Array(m.V.buffer || m.V, m.V.byteOffset || 0, m.V.byteLength), nv = B.length / 20, F = prog === 'machine' ? P.famille(u.uVille) : null, ville = u.uVille ?? (m.air ? -1 : 0), cle = F ? (k) => `machine|${ville}|${k}` : () => (B[15] === 20 ? 'herbe' : 'vif'), fam = F ? (i) => F[B[i * 20 + 15]] : () => 0;
    // D1710 : les triangles rangés par famille de matières ; parts : [programme, premier indice, nombre]
    // D1744 : dans chaque famille, les pièces fermées d'abord (leur dos ne se peint pas), puis les autres, marquées 1
    const range = (I) => { const L = [[], [], [], [], [], []], R = genre === 5 ? null : I.dos || fermes(V0, I); for (let i = 0; i < I.length; i += 3) L[fam(I[i]) * 2 + (R?.[i / 3] ? 0 : 1)].push(I[i], I[i + 1], I[i + 2]); const T = new (nv > 65535 ? Uint32Array : Uint16Array)(I.length), parts = []; let o = 0; L.forEach((l, k) => { if (!l.length) return; T.set(l, o); this.demande(this.vrai(cle(k >> 1))); parts.push([cle(k >> 1), o, l.length, k & 1]); o += l.length; }); T.parts = parts; return T; };
    m.I = range(m.I); if (m.J) m.J = range(m.J); if (m.K) m.K = m.K === m.I ? null : range(m.K); g.bindVertexArray(null); g.bindBuffer(g.ARRAY_BUFFER, v); g.bufferData(g.ARRAY_BUFFER, m.V, g.STATIC_DRAW);
    const va = (I) => { const a = g.createVertexArray(), i = g.createBuffer(); g.bindVertexArray(a); g.bindBuffer(g.ARRAY_BUFFER, v); const A = (k, n, t, no, o) => { g.enableVertexAttribArray(k); g.vertexAttribPointer(k, n, t, no, 20, o); }; A(0, 3, g.SHORT, true, 0); A(1, 1, g.UNSIGNED_BYTE, true, 6); A(2, 4, g.BYTE, true, 8); A(3, 3, g.UNSIGNED_BYTE, true, 12); g.enableVertexAttribArray(4); g.vertexAttribIPointer(4, 4, g.UNSIGNED_BYTE, 20, 15); g.bindBuffer(g.ARRAY_BUFFER, this.exemplaires); for (let k = 0; k < 5; k++) { g.enableVertexAttribArray(5 + k); g.vertexAttribPointer(5 + k, 4, g.FLOAT, false, PAS * 4, k * 16); g.vertexAttribDivisor(5 + k, 1); } g.bindBuffer(g.ELEMENT_ARRAY_BUFFER, i); g.bufferData(g.ELEMENT_ARRAY_BUFFER, I, g.STATIC_DRAW); g.bindVertexArray(null); return { a, n: I.length, t: I instanceof Uint32Array ? g.UNSIGNED_INT : g.UNSIGNED_SHORT, c: I.BYTES_PER_ELEMENT, parts: I.parts }; };
    const o = { nom, prog, genre, mil: m.mil, dem: m.dem, haut: va(m.I), u, piv: m.piv, bouche: m.bouche, canons: m.canons, rampes: m.rampes, feux: m.feux, flamme: m.flamme, fumees: m.fumees, h: m.h, cadre: m.cadre, long: m.long, roues: m.roues, loin: m.loin, air: m.air, grand: m.grand, bas_: m.bas }; o.bas = m.J ? va(m.J) : o.haut; o.moyen = m.K ? va(m.K) : o.haut; if (genre === 4) o.src = { V: m.V, I: m.I, va, fam, cle }; o.U = { uMil: m.mil, uDem: m.dem, uGenre: genre, uEch: m.dem, ...REPOS, uSouffleF: genre === 3 ? 1 : 0, ...u };
    o.fin = m.fin; if ((genre === 4 && ville > 0) || (genre === 2 && V0.byteLength > 60000)) Object.assign(o.U, this.champ({ ...m, V: V0, I: pres.I }, genre === 2)); // D1724 ; D1725 : les engins aussi
    if (m.os) { o.os = m.os; const L = m.os.total; o.tos = this.texture(m.os.n * 3, L, g.RGBA16F, g.RGBA, g.FLOAT, m.F, { filtre: g.NEAREST }); }
    if (m.piv) { o.pivs = new Float32Array(36); m.piv.forEach((p, i) => o.pivs.set(p, i * 3)); o.U.uPiv = o.pivs; }
    this.modeles[nom] = o; return o; }
  /** D1724 : le ciel et les lueurs autour d'un ouvrage, en deux images en volume (voir cinema-champ.js). */
  champ(m, engin) {
    const g = this.g, C = champ(m.V, m.I, m.dem, (this.leger ? 64 : 96) / (engin ? 1.5 : 1)), T = (D, f, e, d) => { const x = g.createTexture(); g.bindTexture(g.TEXTURE_3D, x); g.pixelStorei(g.UNPACK_ALIGNMENT, 1); g.texImage3D(g.TEXTURE_3D, 0, f, ...D, 0, e, g.UNSIGNED_BYTE, d); g.pixelStorei(g.UNPACK_ALIGNMENT, 4); for (const [a, b] of [[g.TEXTURE_MIN_FILTER, g.LINEAR], [g.TEXTURE_MAG_FILTER, g.LINEAR], [g.TEXTURE_WRAP_S, g.CLAMP_TO_EDGE], [g.TEXTURE_WRAP_T, g.CLAMP_TO_EDGE], [g.TEXTURE_WRAP_R, g.CLAMP_TO_EDGE]]) g.texParameteri(g.TEXTURE_3D, a, b); return x; };
    return { uChC: T(C.D, g.R8, g.RED, C.ciel), uChL: T(C.d, g.RGBA8, g.RGBA, C.lueur), uChO: C.o, uChT: C.t, uChD: C.c };
  }
  /** D1497 : un ouvrage qui s'effondre se dessine en neuf fois (le socle et huit blocs). Chacun reçoit la liste de ses seuls
   *  triangles, un peu large : la cassure exacte reste tracée par la matière. Sans cela, chaque bloc redessinait l'ouvrage entier. */
  morcelle(m, c) {
    const { V, I, va, fam, cle } = m.src, B = V.buffer || V, S = new Int16Array(B, V.byteOffset || 0, V.byteLength >> 1), Q8 = new Uint8Array(B, V.byteOffset || 0, V.byteLength), n = V.byteLength / 20 | 0, A = new Float32Array(n), R = new Float32Array(n), Y = new Float32Array(n), q = m.dem / 32767;
    for (let i = 0; i < n; i++) { const x = S[i * 10] * q + m.mil[0], z = S[i * 10 + 2] * q + m.mil[2]; Y[i] = S[i * 10 + 1] * q + m.mil[1]; A[i] = Math.atan2(z, x) / 1.570796; R[i] = Math.hypot(x, z); }
    const P = Array.from({ length: 9 }, () => []), tour = (v) => v - 4 * Math.round(v / 4), met = (L, i) => L.push(I[i], I[i + 1], I[i + 2]);
    for (let i = 0; i < I.length; i += 3) { const a = I[i], b = I[i + 1], d = I[i + 2], y0 = Math.min(Y[a], Y[b], Y[d]), y1 = Math.max(Y[a], Y[b], Y[d]); const roc = Q8[a * 20 + 15] === 28; if (roc || y0 < c * 1.55) met(P[0], i); if (roc || y1 < c * .45) continue; /* D1738 : la falaise à laquelle un camp s'adosse ne tombe pas avec lui */
      const u = tour(A[b] - A[a]), w = tour(A[d] - A[a]), centre = Math.min(R[a], R[b], R[d]) < .06 || Math.abs(u) > 1.2 || Math.abs(w) > 1.2, lo = Math.floor(A[a] + Math.min(0, u, w) - .21), hi = Math.floor(A[a] + Math.max(0, u, w) + .21);
      for (let k = 0; k < 4; k++) { if (!centre) { let dans = 0; for (let s = lo; s <= hi; s++) if ((((s % 4) + 4) % 4) === k) dans = 1; if (!dans) continue; } if (y0 < c * 2.3 * 1.13) met(P[1 + k], i); if (y1 > c * 2.3 * .87) met(P[5 + k], i); } }
    const T = I.constructor, tot = new T(P.reduce((s, L) => s + L.length, 0)), parts = []; let o = 0; for (const L of P) { tot.set(L, o); const q = []; for (let i = 0; i < L.length; ) { const f = fam(L[i]), d = i; while (i < L.length && fam(L[i]) === f) i += 3; q.push([cle(f), o + d, i - d]); } parts.push(q); o += L.length; }
    m.mor = { c, parts, v: va(tot) }; return m.mor; }
  /** Un modèle sculpté. Les petits appareils se contentent de sa forme légère (voir cinema-lecture.js). */
  async charge(nom, prog, genre, u, forme) { const [a, b] = await Promise.all([lire(`m3/${nom}.bin`), forme || this.leger ? null : lire(`m3/${nom}_haut.bin`)]), m = deplie(a, b); return this.modele(nom, forme ? { ...forme(), os: m.os, F: m.F } : m, prog, genre, u); } // forme : un squelette seul, la forme vient d'ailleurs

  dimensionne(w, h) {
    const g = this.g, N = [[1, 4], [.85, 4], [.75, 2], [.6, 2], [.5, 2]][Math.min(4, this.niveau)], s_ = Math.max(N[0], Math.min(1, 320 / Math.min(w, h))), W = Math.round(w * s_), H = Math.round(h * s_); /* le plancher garde les proportions : sur un téléphone, l'image était écrasée et l'appui tombait à côté (D2086) */ if (this.c.width !== w || this.c.height !== h) { this.c.width = w; this.c.height = h; }
    if (this.dim && this.dim.W === W && this.dim.H === H && this.dim.ms === N[1]) return;
    if (this.dim) { this.dim.tx.forEach((t) => g.deleteTexture(t)); this.dim.fb.forEach((f) => g.deleteFramebuffer(f)); this.dim.rb.forEach((r) => g.deleteRenderbuffer(r)); }
    const D = (this.dim = { W, H, ms: Math.min(N[1], g.getParameter(g.MAX_SAMPLES)), tx: [], fb: [], rb: [] });
    const T = (a, b, f, e, t, o) => { const x = this.texture(a, b, f, e, t, null, o); D.tx.push(x); return x; }, FB = (c, z) => { const f = g.createFramebuffer(); g.bindFramebuffer(g.FRAMEBUFFER, f); if (c) g.framebufferTexture2D(g.FRAMEBUFFER, g.COLOR_ATTACHMENT0, g.TEXTURE_2D, c, 0); if (z) g.framebufferTexture2D(g.FRAMEBUFFER, g.DEPTH_ATTACHMENT, g.TEXTURE_2D, z, 0); D.fb.push(f); return f; };
    const HF = [g.RGBA16F, g.RGBA, g.HALF_FLOAT];
    D.c0 = T(W, H, ...HF); D.z0 = T(W, H, g.DEPTH_COMPONENT24, g.DEPTH_COMPONENT, g.UNSIGNED_INT, { filtre: g.NEAREST }); D.f0 = FB(D.c0, D.z0); D.decor = [0, 1].map(() => { const c = T(W, H, ...HF, { filtre: g.NEAREST }), z = T(W, H, g.DEPTH_COMPONENT24, g.DEPTH_COMPONENT, g.UNSIGNED_INT, { filtre: g.NEAREST }); return { c, z, f: FB(c, z) }; }); // D1721 : celui qu'on montre, et celui qui se prépare
    if (D.ms) { const f = g.createFramebuffer(); g.bindFramebuffer(g.FRAMEBUFFER, f); [[g.RGBA16F, g.COLOR_ATTACHMENT0], [g.DEPTH_COMPONENT24, g.DEPTH_ATTACHMENT]].forEach(([q, a]) => { const r = g.createRenderbuffer(); g.bindRenderbuffer(g.RENDERBUFFER, r); g.renderbufferStorageMultisample(g.RENDERBUFFER, D.ms, q, W, H); g.framebufferRenderbuffer(g.FRAMEBUFFER, a, g.RENDERBUFFER, r); D.rb.push(r); }); D.fb.push(f); D.fm = f; }
    D.p = T(W, H, g.R32F, g.RED, g.FLOAT, { filtre: g.NEAREST }); D.fp = FB(D.p); D.w2 = W >> 1; D.h2 = H >> 1; D.ao = T(D.w2, D.h2, g.R8, g.RED, g.UNSIGNED_BYTE); D.fa = FB(D.ao); D.c1 = T(W, H, ...HF); D.f1 = FB(D.c1); D.cf = T(D.w2, D.h2, ...HF); D.ff = FB(D.cf);
    D.b = []; let a = W, b = H; for (let i = 0; i < (this.leger ? 4 : 6); i++) { a = Math.max(2, a >> 1); b = Math.max(2, b >> 1); const t = T(a, b, ...HF), u = T(a, b, ...HF); D.b.push({ a, b, t, f: FB(t), u, v: FB(u) }); }
    g.bindFramebuffer(g.FRAMEBUFFER, null);
  }
  use(k, U) { const g = this.g, o = this.releve(k); g.useProgram(o.p); this.nu = k; o.n = 0; const pose = (c, v) => this.pose(o, c, v); if (this.commun && o.u.uOeil) for (const c in this.commun) pose(c, this.commun[c]); if (o.u.uSolH && this.terrain) for (const c in this.terrain) pose(c, this.terrain[c]); for (const c in U) pose(c, U[c]); }
  pose(o, c, v) { const g = this.g, q = o.u[c]; if (!q || v === undefined) return; if (typeof v === 'number') { if (q.v === v) return; q.v = v; if (q.t === g.INT) g.uniform1i(q.l, v); else g.uniform1f(q.l, v); return; }
    const n4 = v ? v.length : 0; if (n4 > 1 && n4 < 5) { const a = q.v; if (a && a.length === n4 && a[0] === v[0] && a[1] === v[1] && a[2] === v[2] && a[3] === v[3]) return; q.v = n4 === 4 ? [v[0], v[1], v[2], v[3]] : n4 === 3 ? [v[0], v[1], v[2]] : [v[0], v[1]]; } // D1744 : la même valeur ne se renvoie pas
    switch (q.t) { case g.FLOAT: g.uniform1fv(q.l, v); break; case g.INT: g.uniform1i(q.l, v); break; case g.FLOAT_VEC2: g.uniform2fv(q.l, v); break; case g.FLOAT_VEC3: g.uniform3fv(q.l, v); break; case g.FLOAT_VEC4: g.uniform4fv(q.l, v); break; case g.FLOAT_MAT4: g.uniformMatrix4fv(q.l, false, v); break; default: { const n = PLACES[c] ?? 8 + (o.n < 4 ? o.n++ : ++o.n); if (this.lie?.[n] !== v || !v) { if (this.lie) this.lie[n] = v; g.activeTexture(g.TEXTURE0 + n); g.bindTexture(q.t === g.SAMPLER_2D ? g.TEXTURE_2D : q.t === g.SAMPLER_3D ? g.TEXTURE_3D : g.TEXTURE_2D_ARRAY, v); } if (q.v !== n) { q.v = n; g.uniform1i(q.l, n); } } } }
  plein(k, U) { this.use(k, U); this.g.bindVertexArray(this.vide); this.g.drawArrays(this.g.TRIANGLES, 0, 3); }

  /** Ajoute un exemplaire : M trois lignes de matrice, D état (images a et b, mélange, brûlé), E pose (tourelle, canon, roues, recul). */
  ajoute(nom, cle, M, D, E) { let l = this.lots.get(cle); if (!l) this.lots.set(cle, (l = { nom, u: {}, L: [] })); l.L.push([M, D, E]); return l; }
  vide_() { this.lots.clear(); }
  /** quoi : 0 tout, 1 le décor, 2 ce qui bouge. bande : la tranche de l'image à peindre, en hauteur, de -1 à 1. */
  dessineLots(ombre, VP, C, quoi = 0, bande = [-1, 1]) {
    const pix = (Math.hypot(VP[1], VP[5], VP[9]) * (ombre ? this.No : this.dim.H)) / 2 / (ombre ? 2 : this.niveau > 1 ? 1.5 : 1), sx = Math.hypot(VP[0], VP[4], VP[8]), sy = Math.hypot(VP[1], VP[5], VP[9]), g = this.g, nx = Math.hypot(VP[0], VP[4], VP[8]) + 1, ny = Math.hypot(VP[1], VP[5], VP[9]) + 1, [b0, b1] = bande, vus = new Set(); let lot = null, m = null;
    // chaque programme reçoit une fois ce qui est commun à l'image, puis une fois ce qui est propre au lot
    const va = (k) => { k = this.vrai(k); const o = this.prog[k] || (this.demande(k), this.prog[k]); if (!vus.has(k)) { vus.add(k); this.use(k, { uVP: VP }); o.lot = null; } else if (this.nu !== k) { g.useProgram(o.p); this.nu = k; } if (o.lot === lot) return; o.lot = lot; const u = lot.u; for (const c in m.U) this.pose(o, c, u[c] ?? m.U[c]); for (const c in u) if (!(c in m.U)) this.pose(o, c, u[c]); if (o.u.uOs) this.pose(o, 'uOs', m.tos || this.bruit); };
    const envoie = (L, de, n) => { const T = this.E; for (let i = 0, k = 0; i < n; i++, k = i * PAS) { const [M, D, E] = L[de + i]; for (let q = 0; q < 12; q++) T[k + q] = M[q]; for (let q = 0; q < 4; q++) { T[k + 12 + q] = D[q]; T[k + 16 + q] = E[q]; } } g.bindBuffer(g.ARRAY_BUFFER, this.exemplaires); g.bufferData(g.ARRAY_BUFFER, this.E, g.STREAM_DRAW, 0, n * PAS); };
    let dos = false, cache = false; const peint = (v, parts, n) => { g.bindVertexArray(v.a); if (ombre) { const d = parts[0], f = parts[parts.length - 1]; va('ombre'); g.drawElementsInstanced(g.TRIANGLES, f[1] + f[2] - d[1], v.t, d[1] * v.c, n); } else for (const [k, o, c, ouvert] of parts) { va(k); const q = dos && !ouvert; if (q !== cache) { cache = q; if (q) g.enable(g.CULL_FACE); else g.disable(g.CULL_FACE); } g.drawElementsInstanced(g.TRIANGLES, c, v.t, o * v.c, n); } };
    for (const l of this.lots.values()) { m = this.modeles[l.nom]; if (!m || !l.L.length || (quoi && !l.fixe !== (quoi === 2)) || (ombre && l.u.sansOmbre)) continue; lot = l;
      dos = !ombre && m.genre !== 5 && !(l.u.uRuine > 0) && (m.genre === 1 || m.genre === 4 || !l.L.some((e) => (m.genre === 3 ? e[1][1] > 0 : e[1][0] > 9.5))); // ce qui est coupé, percé ou à terre montre son intérieur
      const A = [], K = [], B = [], X = []; for (const e of l.L) { if (m.src && e[1][0] > 59.5) { X.push(e); continue; } const M = e[0], dx = M[3] - C[0], dy = M[7] - C[1], dz = M[11] - C[2], d = Math.sqrt(dx * dx + dy * dy + dz * dz), r = m.dem * 1.8 * Math.sqrt(M[0] * M[0] + M[4] * M[4] + M[8] * M[8]); if (m.loin && d > m.loin * (ombre ? .55 : 1) * (this.niveau > 1 ? .5 : 1)) continue; let w = 1; if (ombre) { if (Math.abs(VP[0] * M[3] + VP[4] * M[7] + VP[8] * M[11] + VP[12]) > 1 + r * sx || Math.abs(VP[1] * M[3] + VP[5] * M[7] + VP[9] * M[11] + VP[13]) > 1 + r * sy) continue; } else { w = VP[3] * M[3] + VP[7] * M[7] + VP[11] * M[11] + VP[15]; if (w < -r) continue; const x = VP[0] * M[3] + VP[4] * M[7] + VP[8] * M[11] + VP[12], y = VP[1] * M[3] + VP[5] * M[7] + VP[9] * M[11] + VP[13]; if (Math.abs(x) - w > r * nx || y - b1 * w > r * ny || b0 * w - y > r * ny) continue; } if (m.fin) { const c = (r / 1.8) * pix / Math.max(w, .05); (c * m.fin[1] < 1 ? B : c * m.fin[0] < 1 ? K : A).push(e); continue; } (ombre || (d > r * 5.5 && !(m.genre !== 1 && d < r * 9)) ? B : d > r * (m.genre === 1 ? 3 : 5) ? K : A).push(e); }
      if (X.length) { const d = dos; dos = false; for (const e of X) { const f = m.mor?.c === e[1][1] ? m.mor : this.morcelle(m, e[1][1]), p = f.parts[Math.round(e[1][0]) - 60]; if (!p.length) continue; envoie([e], 0, 1); peint(f.v, p, 1); } dos = d; }
      if (m.moyen === m.haut) A.push(...K.splice(0)); if (m.bas === m.haut) A.push(...B.splice(0));
      for (const [L, v] of [[A, m.haut], [K, m.moyen], [B, m.bas]]) for (let o = 0; o < L.length; o += MAXI) { const n = Math.min(MAXI, L.length - o); envoie(L, o, n); peint(v, v.parts, n); }
    }
    if (cache) g.disable(g.CULL_FACE);
  }
  /** Les matières fines, cuites une fois : hauteurs puis pentes, avec leurs niveaux de détail. */
  matieres(T) { const g = this.g, h = this.texture(T, T, g.RGBA16F, g.RGBA, g.HALF_FLOAT, null, { filtre: g.NEAREST }), a = g.createTexture(), f = g.createFramebuffer(), niv = Math.log2(T) + 1; g.bindTexture(g.TEXTURE_2D_ARRAY, a); g.texStorage3D(g.TEXTURE_2D_ARRAY, niv, g.RGBA8, T, T, MA.COUCHES); g.bindFramebuffer(g.FRAMEBUFFER, f); g.viewport(0, 0, T, T); for (let k = 0; k < MA.COUCHES; k++) { g.framebufferTexture2D(g.FRAMEBUFFER, g.COLOR_ATTACHMENT0, g.TEXTURE_2D, h, 0); this.plein('hauteur' + k, { uT: T }); g.deleteProgram(this.prog['hauteur' + k].p); delete this.prog['hauteur' + k]; g.framebufferTextureLayer(g.FRAMEBUFFER, g.COLOR_ATTACHMENT0, a, 0, k); this.plein('pentes', { uC: h, uA: MA.AMPLI[k], uT: T }); } g.deleteFramebuffer(f); g.deleteTexture(h); g.bindTexture(g.TEXTURE_2D_ARRAY, a); g.generateMipmap(g.TEXTURE_2D_ARRAY); for (const [c, v] of [[g.TEXTURE_MIN_FILTER, g.LINEAR_MIPMAP_LINEAR], [g.TEXTURE_MAG_FILTER, g.LINEAR], [g.TEXTURE_WRAP_S, g.REPEAT], [g.TEXTURE_WRAP_T, g.REPEAT]]) g.texParameteri(g.TEXTURE_2D_ARRAY, c, v); if (this.aniso) g.texParameterf(g.TEXTURE_2D_ARRAY, this.aniso.TEXTURE_MAX_ANISOTROPY_EXT, 6); this.det = a; }
  /** Dessine le terrain ; un couloir ne montre que les tranches utiles à l'œil. */
  dessineSol(x, ombre) { const g = this.g, s = this.sol, c = s.mai; g.bindVertexArray(s.a); if (!c) { g.drawElements(g.TRIANGLES, s.n, g.UNSIGNED_INT, 0); return; } for (const p of c.parts) { const d = Math.abs(p.x - x) - c.demi; if (d > (ombre ? 45 : 175)) continue; const l = d > 22 ? 1 : 0; g.drawElements(g.TRIANGLES, l ? c.loin : c.pres, g.UNSIGNED_INT, p.o[l] * 4); } }
  /** Le relief en image, pour que les modèles sachent où est le sol. */
  reliefSol(sol, muc) { const g = this.g, G = sol.long, w = G ? 1600 : 640, h = G ? 110 : 440, X = G ? G[0] : -40, Z = -26, L = G ? G[1] - G[0] : 80, l = 55, D = new Float32Array(w * h * 4), z0 = sol.h(0, 0); for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) { const x = X + ((i + .5) / w) * L, z = Z + ((j + .5) / h) * l; D[(j * w + i) * 4] = sol.h(x, z) - z0 + (muc ? muc.ep(x, z) : 0); } if (this.solH) g.deleteTexture(this.solH); this.solH = this.texture(w, h, g.RGBA16F, g.RGBA, g.FLOAT, D); this.terrain = { uSolH: this.solH, uSolR: [X, Z, 1 / L, 1 / l], uSolZ: z0, uFosse: this.ouv, uFosseR: this.trc.R }; }
  /** D1483 : le mucus. Sa carte (distance au bord, épaisseur, conduits), ses pentes, et sa peau posée sur le relief. */
  poseMucus(muc, fin) { const g = this.g; if (this.muc) { for (const t of this.muc.T) g.deleteTexture(t); g.deleteBuffer(this.muc.v); g.deleteBuffer(this.muc.i); g.deleteVertexArray(this.muc.a); } this.muc = null; if (!muc) return; const N = muc.uniformes.N, T = [muc.T1, muc.T2].map((D) => this.texture(N, N, g.RGBA16F, g.RGBA, g.FLOAT, D)), { V, I } = muc.maille(fin), a = g.createVertexArray(), v = g.createBuffer(), i = g.createBuffer(); g.bindVertexArray(a); g.bindBuffer(g.ARRAY_BUFFER, v); g.bufferData(g.ARRAY_BUFFER, V, g.STATIC_DRAW); for (const k of [0, 1]) { g.enableVertexAttribArray(k); g.vertexAttribPointer(k, 3, g.FLOAT, false, 24, k * 12); } g.bindBuffer(g.ELEMENT_ARRAY_BUFFER, i); g.bufferData(g.ELEMENT_ARRAY_BUFFER, I, g.STATIC_DRAW); g.bindVertexArray(null); this.muc = { T, a, v, i, n: I.length, s: muc }; }
  dessineMucus(k, VP, S) { const g = this.g, m = this.muc; if (!m || S.vide || m.s.recul > 50) return; this.use(k, { uVP: VP, uVie: 1 - m.s.mort, uBrul: S.brules, uTrace: this.trc.t, uTraceR: this.trc.R, uNap: m.T[0], uNapC: m.s.uniformes.cadre, uDet: this.det, uBruit: this.bruit, uTps: S.temps }); g.bindVertexArray(m.a); g.drawElements(g.TRIANGLES, m.n, g.UNSIGNED_INT, 0); }
  /** La mémoire du sol : chenilles, pas, sang. Remise à neuf à chaque combat. */
  traces(neuf) { const g = this.g, w = this.leger ? 1536 : 3072, h = w * .625, R = [-26, -15.5, 1 / 52, 1 / 32.5]; if (!this.trc) { this.trc = { t: this.texture(w, h, g.RGBA8, g.RGBA, g.UNSIGNED_BYTE, null), f: g.createFramebuffer(), b: g.createBuffer(), a: g.createVertexArray(), D: new Float32Array(8 * 1500), n: 0, w, h, R }; const c = this.trc; g.bindFramebuffer(g.FRAMEBUFFER, c.f); g.framebufferTexture2D(g.FRAMEBUFFER, g.COLOR_ATTACHMENT0, g.TEXTURE_2D, c.t, 0); g.bindVertexArray(c.a); g.bindBuffer(g.ARRAY_BUFFER, c.b); g.bufferData(g.ARRAY_BUFFER, c.D.byteLength, g.DYNAMIC_DRAW); for (let i = 0; i < 2; i++) { g.enableVertexAttribArray(i); g.vertexAttribPointer(i, 4, g.FLOAT, false, 32, i * 16); g.vertexAttribDivisor(i, 1); } g.bindVertexArray(null); neuf = 1; } const c = this.trc; if (neuf) { c.n = 0; c.vu = undefined; g.bindFramebuffer(g.FRAMEBUFFER, c.f); g.clearColor(0, 0, 0, 0); g.clear(g.COLOR_BUFFER_BIT); g.clearColor(0, 0, 0, 1); } if (!c.n) return; g.bindFramebuffer(g.FRAMEBUFFER, c.f); g.viewport(0, 0, c.w, c.h); g.disable(g.DEPTH_TEST); g.enable(g.BLEND); g.blendEquation(g.MAX); g.blendFunc(g.ONE, g.ONE); this.use('trace', { uTraceR: c.R, uBruit: this.bruit }); g.bindVertexArray(c.a); g.bindBuffer(g.ARRAY_BUFFER, c.b); g.bufferSubData(g.ARRAY_BUFFER, 0, c.D, 0, c.n * 8); g.drawArraysInstanced(g.TRIANGLE_STRIP, 0, 4, c.n); g.blendEquation(g.FUNC_ADD); g.disable(g.BLEND); c.n = 0; }
  /** D1711 : le relief de la bataille, sur la même étendue que les traces. L : les cratères neufs (cinema-terrain.js) ; ils s'ajoutent, rien ne s'efface. */
  creuse(L, neuf) { const g = this.g; if (!this.cra) { const w = this.leger ? 768 : 1344, h = Math.round(w * .625), c = (this.cra = { t: this.texture(w, h, g.RGBA16F, g.RGBA, g.HALF_FLOAT, null), f: g.createFramebuffer(), b: g.createBuffer(), a: g.createVertexArray(), w, h }); g.bindFramebuffer(g.FRAMEBUFFER, c.f); g.framebufferTexture2D(g.FRAMEBUFFER, g.COLOR_ATTACHMENT0, g.TEXTURE_2D, c.t, 0); g.bindVertexArray(c.a); g.bindBuffer(g.ARRAY_BUFFER, c.b); for (let i = 0; i < 2; i++) { g.enableVertexAttribArray(i); g.vertexAttribPointer(i, 4, g.FLOAT, false, 32, i * 16); g.vertexAttribDivisor(i, 1); } g.bindVertexArray(null); neuf = 1; }
    const c = this.cra; if (neuf) { g.bindFramebuffer(g.FRAMEBUFFER, c.f); g.clearColor(0, 0, 0, 0); g.clear(g.COLOR_BUFFER_BIT); g.clearColor(0, 0, 0, 1); } if (!L?.length) return; const X = this.trc.R[0], D = new Float32Array(L.flatMap((q) => (this.long ? [X + ((((q[0] - X) % 52) + 52) % 52), ...q.slice(1)] : q))), n = L.length; L.length = 0;
    g.bindFramebuffer(g.FRAMEBUFFER, c.f); g.viewport(0, 0, c.w, c.h); g.disable(g.DEPTH_TEST); g.disable(g.CULL_FACE); g.enable(g.BLEND); g.blendEquationSeparate(g.FUNC_ADD, g.MAX); g.blendFunc(g.ONE, g.ONE); this.use('creuse', { uTraceR: this.trc.R, uBruit: this.bruit }); g.bindVertexArray(c.a); g.bindBuffer(g.ARRAY_BUFFER, c.b); g.bufferData(g.ARRAY_BUFFER, D, g.DYNAMIC_DRAW); g.drawArraysInstanced(g.TRIANGLE_STRIP, 0, 4, n); g.blendEquation(g.FUNC_ADD); g.disable(g.BLEND); }
  /** Une marque : x, z, angle, phase ; demi-longueur, demi-largeur, genre, force. */
  marque(x, z, a, ph, L, l, k, f) { const c = this.trc; if (!c) return; if (this.long) x = c.R[0] + ((((x - c.R[0]) % 52) + 52) % 52); if (c.n >= 1500) this.traces(); c.D.set([x, z, a, ph, L, l, k, f], c.n++ * 8); }
  /** Course du train : la mémoire du sol tourne sur elle-même ; on efface devant ce qui date du tour d'avant. */
  efface(x) { const g = this.g, c = this.trc; if (!c) return; const a = c.vu ?? x - 1; if (x - a < .5) return; c.vu = x; this.traces(); g.bindFramebuffer(g.FRAMEBUFFER, c.f); g.enable(g.SCISSOR_TEST); g.clearColor(0, 0, 0, 0); const px = c.w / 52, d = Math.min(c.w, Math.ceil((x - a) * px) + 2), u = Math.floor((((x - c.R[0]) % 52 + 52) % 52) * px) - d; g.scissor(Math.max(0, u), 0, u < 0 ? d + u : d, c.h); g.clear(g.COLOR_BUFFER_BIT); if (u < 0) { g.scissor(c.w + u, 0, -u, c.h); g.clear(g.COLOR_BUFFER_BIT); } const q = this.cra; g.bindFramebuffer(g.FRAMEBUFFER, q.f); const e = q.w / 52, l = Math.min(q.w, Math.ceil((x - a) * e) + 2), v = Math.floor((((x - c.R[0]) % 52 + 52) % 52) * e) - l; g.scissor(Math.max(0, v), 0, v < 0 ? l + v : l, q.h); g.clear(g.COLOR_BUFFER_BIT); if (v < 0) { g.scissor(q.w + v, 0, -v, q.h); g.clear(g.COLOR_BUFFER_BIT); } g.disable(g.SCISSOR_TEST); g.clearColor(0, 0, 0, 1); }
  /** La nappe de la crue : une vraie surface d'eau, que le relief perce ; on voit le fond là où elle est mince. */
  nappe(S, VP) { const g = this.g; if (!this.nap) { const n = 230, m = 230, V = new Float32Array(n * m * 2), I = new Uint32Array((n - 1) * (m - 1) * 6); for (let j = 0, q = 0; j < m; j++) for (let i = 0; i < n; i++) { V[(j * n + i) * 2] = -39.5 + (i / (n - 1)) * 54; V[(j * n + i) * 2 + 1] = -25.5 + (j / (m - 1)) * 54; if (i && j) { const d = j * n + i; I.set([d - n - 1, d - 1, d - n, d - n, d - 1, d], q); q += 6; } } const a = g.createVertexArray(); g.bindVertexArray(a); g.bindBuffer(g.ARRAY_BUFFER, g.createBuffer()); g.bufferData(g.ARRAY_BUFFER, V, g.STATIC_DRAW); g.enableVertexAttribArray(0); g.vertexAttribPointer(0, 2, g.FLOAT, false, 8, 0); g.bindBuffer(g.ELEMENT_ARRAY_BUFFER, g.createBuffer()); g.bufferData(g.ELEMENT_ARRAY_BUFFER, I, g.STATIC_DRAW); this.nap = { a, n: I.length }; }
    this.use('eau', { uVP: VP, uLac: S.lac, uCrue: S.crue }); g.bindVertexArray(this.nap.a); g.enable(g.BLEND); g.blendFuncSeparate(g.SRC_ALPHA, g.ONE_MINUS_SRC_ALPHA, g.ZERO, g.ONE); g.drawElements(g.TRIANGLES, this.nap.n, g.UNSIGNED_INT, 0); g.disable(g.BLEND); }
  /** D1499 : le bouclier. Sa face arrière, une copie de l'image (il plie ce qu'on voit à travers lui), puis sa face avant. */
  bouclier(d, VP, Vm, E) {
    const g = this.g, D = this.dim, clef = d.forme ? 'coq2' : 'coq'; if (!this[clef]) { const { V, I } = d.forme ? BO.gaine(d.forme, this.niveau > 2 ? .6 : 1) : BO.coque(this.niveau > 2 ? 18 : 34), a = g.createVertexArray(); g.bindVertexArray(a); g.bindBuffer(g.ARRAY_BUFFER, g.createBuffer()); g.bufferData(g.ARRAY_BUFFER, V, g.STATIC_DRAW); g.enableVertexAttribArray(0); g.vertexAttribPointer(0, 3, g.FLOAT, false, 12, 0); g.bindBuffer(g.ELEMENT_ARRAY_BUFFER, g.createBuffer()); g.bufferData(g.ELEMENT_ARRAY_BUFFER, I, g.STATIC_DRAW); g.bindVertexArray(null); this[clef] = { a, n: I.length }; } const coq = this[clef];
    const U = { uVP: VP, uV: Vm, uProf: D.p, uFond: D.cf, uEcran: E, uC: d.c, uForce: d.force ?? 1, uTombe: d.tombe || 0, uFaille: d.faille || [-.8, .6, 0], ...d.champ.uniformes(d.c[3]), ...(d.forme ? { uProfil: d.forme.T, uForme: [d.forme.s1, d.forme.L / (d.forme.s1 + .07)], uEtages: [0, 1, 2].map((i) => d.forme.E[i] || 0) } : {}) };
    g.enable(g.CULL_FACE); for (const dos of [1, 0]) { if (!dos) { g.bindFramebuffer(g.READ_FRAMEBUFFER, D.f1); g.bindFramebuffer(g.DRAW_FRAMEBUFFER, D.ff); g.blitFramebuffer(0, 0, D.W, D.H, 0, 0, D.w2, D.h2, g.COLOR_BUFFER_BIT, g.LINEAR); g.bindFramebuffer(g.FRAMEBUFFER, D.f1); } g.cullFace(dos ? g.FRONT : g.BACK); this.use(d.forme ? 'contour' : 'bouclier', { ...U, uDos: dos }); g.bindVertexArray(coq.a); g.drawElements(g.TRIANGLES, coq.n, g.UNSIGNED_SHORT, 0); }
    g.disable(g.CULL_FACE); g.cullFace(g.BACK); }
  /** D1709 : la bulle de verre de la colonie, carreau par carreau : sa face arrière d'abord. */
  verriere(d, VP, Vm, E, S) {
    const g = this.g; if (!this.bul) { const { V, n } = verre(), a = g.createVertexArray(); g.bindVertexArray(a); g.bindBuffer(g.ARRAY_BUFFER, g.createBuffer()); g.bufferData(g.ARRAY_BUFFER, V, g.STATIC_DRAW); [0, 1, 2].forEach((k) => { g.enableVertexAttribArray(k); g.vertexAttribPointer(k, 3, g.FLOAT, false, 36, k * 12); }); g.bindVertexArray(null); this.bul = { a, n }; }
    this.use('verre', { uVP: VP, uV: Vm, uProf: this.dim.p, uEcran: E, uC: d.c, uTombe: d.tombe || 0, uTerre: S.terre, uPlein: this.niveau > 2 ? 1 : 0 }); g.bindVertexArray(this.bul.a); g.enable(g.CULL_FACE); for (const f of [g.FRONT, g.BACK]) { g.cullFace(f); g.drawArrays(g.TRIANGLES, 0, this.bul.n); } g.disable(g.CULL_FACE); g.cullFace(g.BACK); }
  /** Une image. S : { cam, temps, ciel, lum, dome, effets, brules, mucus, dalle, terre, flash, fondu }. */
  rendu(S) {
    this.lie = []; const g = this.g, D = this.dim, C = S.cam, asp = D.W / D.H, f = 1 / Math.tan(C.fov / 2), NF = [Math.max(.06, C.map * .012), 520 + C.map * 2.2], Vm = vue(C.oeil, C.vise, C.haut), Pm = perspective(f, asp, ...NF), VP = mul4(Pm, Vm), L = S.ciel;
    // ombres : un cadre serré autour du sujet, un large pour le champ de bataille
    // D1499 : plan fixe (S.fixe : son numéro). Le décor est peint une fois, puis rafraîchi par sixièmes ; à chaque image, on ne redessine que ce qui bouge
    const fx = S.fixe !== undefined && !S.vide && !(S.crue && S.crue[0] > 0), neuf = fx && D.cle !== S.fixe, NB = 6; if (neuf || !fx) D.cle = fx ? S.fixe : null;
    // D1721 : les six tranches forment un décor à part, montré une fois complet ; les cratères et les traces n'y entrent qu'à la première, sinon un cratère apparaissait coupé en deux
    if (fx) D.bande = neuf ? -1 : (D.bande + 1) % NB; const debut = !fx || D.bande < 1;
    const so = L.soleil; let vise = [0, 1].map((i) => { const r = i ? S.large || 34 : Math.max(5, Math.min(13, C.map * 1.15), Math.min(70, C.map * .66)), c = i ? S.milieu : C.sujet, dl = Math.max(90, r * 1.7), V0 = vue([so[0] * dl + c[0], so[1] * dl + c[1], so[2] * dl + c[2]], c), t = (2 * r) / this.No; V0[12] = Math.round(V0[12] / t) * t; V0[13] = Math.round(V0[13] / t) * t; return mul4(ortho(r, r > 50 ? 1 : 10, dl * 2 + 10), V0); }); if (neuf) this.visF = vise; else if (fx) vise = this.visF;
    // petits appareils, vue libre (D2086) : les deux cartes d'ombre se refont à tour de rôle, la proche une image sur deux, la large une sur trois ; chacune garde la matrice qui l'a peinte. Un saut de caméra les refait toutes.
    let refait = [1, 1]; if (this.leger && !fx && !S.vide) { const c = C.sujet, o = this.visO, sa = !o || Math.hypot(c[0] - o.c[0], c[2] - o.c[2]) > Math.max(1, C.map * .12) || Math.abs(C.map - o.d) > o.d * .12; const k = (this.tour = (this.tour || 0) + 1); if (!sa) { refait = [k % 2 === 0, k % 3 === 0]; vise = vise.map((m, i) => (refait[i] ? m : o.v[i])); } if (sa || refait[0]) this.visO = { v: vise, c: [...c], d: C.map }; else o.v = vise; }
    this.commun = null; if (!S.vide && debut) { this.traces(); this.creuse(S.crateres); } this.terrain.uT0 = S.temps; g.enable(g.DEPTH_TEST); g.depthMask(true); g.disable(g.BLEND); g.disable(g.CULL_FACE); g.enable(g.POLYGON_OFFSET_FILL); g.polygonOffset(1.6, 2.5);
    vise.forEach((m, i) => { if ((i && this.niveau > 2 && this.fige) || !refait[i]) return; const N = this.No; g.viewport(0, 0, N, N);
      if (!fx || neuf) { g.bindFramebuffer(g.FRAMEBUFFER, (fx ? this.fbS : this.fbO)[i]); g.clear(g.DEPTH_BUFFER_BIT); this.dessineLots(true, m, C.oeil, fx ? 1 : 0); if (S.vide) return; this.use('solombre', { uVP: m }); this.dessineSol((i ? S.milieu : C.sujet)[0], 1); this.dessineMucus('ombremucus', m, S); }
      if (fx) { g.bindFramebuffer(g.FRAMEBUFFER, this.fbO[i]); g.clear(g.DEPTH_BUFFER_BIT); this.dessineLots(true, m, C.oeil, 2); } }); // jamais de copie d'une carte à l'autre : certaines cartes graphiques la ratent
    g.disable(g.POLYGON_OFFSET_FILL);
    const OM = new Float32Array(32); OM.set(vise[0]); OM.set(vise[1], 16);
    this.commun = { uOeil: C.oeil, uSoleil: so, uSolC: L.solc, uCielH: L.haut, uCielB: L.bas, uCielS: L.terre, uBrume: L.brume, uTps: S.temps, uBruit: this.bruit, uPenteB: this.penteB, uOmbre: this.ombre, uOmbreF: this.ombreS, uDeux: 0, uOmbreM: OM, uLum: S.lum.p, uLumC: S.lum.c, uNuage: L.nuage ?? .55, uTerre: S.terre, uDet: this.det, uMucus: this.muc && !S.vide ? S.mucus : [0, 0, 1, 0], uNap: this.muc ? this.muc.T[0] : this.bruit, uNapN: this.muc ? this.muc.T[1] : this.bruit, uNapC: this.muc ? this.muc.s.uniformes.cadre : [0, 0, 1, 0] };
    const toile = D.fm || D.f0, inv = inverse(VP); let bande = [-1, 1]; g.bindFramebuffer(g.FRAMEBUFFER, toile); g.viewport(0, 0, D.W, D.H);
    if (fx) { const y0 = neuf ? 0 : Math.floor((D.H * D.bande) / NB), y1 = neuf ? D.H : Math.floor((D.H * (D.bande + 1)) / NB); bande = [(y0 / D.H) * 2 - 1, (y1 / D.H) * 2 - 1]; D.zone = [y0, y1]; g.enable(g.SCISSOR_TEST); g.scissor(0, y0, D.W, y1 - y0); Object.assign(this.commun, { uOmbre: this.ombreS, uLum: NOIR }); }
    g.clear(g.COLOR_BUFFER_BIT | g.DEPTH_BUFFER_BIT);
    this.dessineLots(false, VP, C.oeil, fx ? 1 : 0, bande);
    if (!S.vide) { this.use('sol', { uVP: VP, uLoin: this.ts.loin, uPays: this.pays, uCrat: this.cra.t, uDalle: S.dalle, uLac: S.lac || [0, 0, 1, 0], uLacK: S.lacK || [0, 0, 0, 0], uCrue: S.crue || [0, 0, 0, 0], uTrace: this.trc.t, uTraceR: this.trc.R, uTourne: this.long ? 1 : 0, uGrain: S.grain || 1 }); this.dessineSol(C.oeil[0]); this.dessineMucus('mucus', VP, S); this.apresSol?.(VP, S); }
    if (S.crue && S.crue[0] > 0) this.nappe(S, VP);
    g.depthFunc(g.LEQUAL); g.depthMask(false); this.plein('ciel', { uInv: inv, uEtoiles: L.etoiles || 0, uCirrus: L.cirrus ?? 1 }); g.depthMask(true); g.depthFunc(g.LESS);
    if (fx) { const [y0, y1] = D.zone, R = [0, y0, D.W, y1, 0, y0, D.W, y1]; g.bindFramebuffer(g.READ_FRAMEBUFFER, toile); if (neuf) D.vu = 0; g.bindFramebuffer(g.DRAW_FRAMEBUFFER, D.decor[neuf ? 0 : 1 - D.vu].f); g.blitFramebuffer(...R, g.COLOR_BUFFER_BIT, g.NEAREST); g.blitFramebuffer(...R, g.DEPTH_BUFFER_BIT, g.NEAREST); g.disable(g.SCISSOR_TEST); if (D.bande === NB - 1) D.vu = 1 - D.vu;
      Object.assign(this.commun, { uOmbre: this.ombre, uLum: S.lum.p }); g.bindFramebuffer(g.FRAMEBUFFER, toile); g.depthFunc(g.ALWAYS); this.plein('fond', { uC: D.decor[D.vu].c, uZ: D.decor[D.vu].z, uInv: inv }); g.depthFunc(g.LESS); this.commun.uDeux = 1; this.dessineLots(false, VP, C.oeil, 2); }
    g.disable(g.DEPTH_TEST);
    if (D.fm) { g.bindFramebuffer(g.READ_FRAMEBUFFER, D.fm); g.bindFramebuffer(g.DRAW_FRAMEBUFFER, D.f0); g.blitFramebuffer(0, 0, D.W, D.H, 0, 0, D.W, D.H, g.COLOR_BUFFER_BIT, g.NEAREST); g.blitFramebuffer(0, 0, D.W, D.H, 0, 0, D.W, D.H, g.DEPTH_BUFFER_BIT, g.NEAREST); }
    g.bindFramebuffer(g.FRAMEBUFFER, D.fp); this.plein('prof', { uZ: D.z0, uNF: NF });
    const ao = this.niveau < 3 || this.leger ? 1 : 0; if (ao) { g.bindFramebuffer(g.FRAMEBUFFER, D.fa); g.viewport(0, 0, D.w2, D.h2); this.plein('ssao', { uProf: D.p, uProj: [asp / f, 1 / f, 0, 0], uRayon: .42 }); }
    g.bindFramebuffer(g.FRAMEBUFFER, D.f1); g.viewport(0, 0, D.W, D.H); this.plein('compo', { uC: D.c0, uAo: D.ao, uProf: D.p, uOn: ao });
    g.enable(g.BLEND); g.blendFunc(g.ONE, g.ONE_MINUS_SRC_ALPHA); const E = [D.W, D.H];
    for (const d of S.domes) { if (d.champ) { this.bouclier(d, VP, Vm, E); continue; } this.verriere(d, VP, Vm, E, S); }
    if (S.effets.n) { // trois temps : ce qui est derrière les grosses fumées, les fumées (en demi-définition), ce qui passe devant
      const [nA, nB, nC] = S.effets.parts, trace = (de, n, ec) => { if (!n) return; this.use('effet', { uVP: VP, uV: Vm, uProf: D.p, uEcran: ec, uPlanche: this.planche, uSujet: C.map }); g.bindVertexArray(this.effA); g.bindBuffer(g.ARRAY_BUFFER, this.effV); for (let i = 0; i < 4; i++) g.vertexAttribPointer(i, 4, g.FLOAT, false, 64, de * 64 + i * 16); g.drawArraysInstanced(g.TRIANGLE_STRIP, 0, 4, n); };
      g.bindBuffer(g.ARRAY_BUFFER, this.effV); g.bufferSubData(g.ARRAY_BUFFER, 0, S.effets.D, 0, S.effets.n * 16); trace(0, nA, E);
      if (nB) { g.bindFramebuffer(g.FRAMEBUFFER, D.ff); g.viewport(0, 0, D.w2, D.h2); g.clearColor(0, 0, 0, 0); g.clear(g.COLOR_BUFFER_BIT); trace(nA, nB, [D.w2, D.h2]); g.bindFramebuffer(g.FRAMEBUFFER, D.f1); g.viewport(0, 0, D.W, D.H); this.plein('recolle', { uC: D.cf, uProf: D.p }); }
      trace(nA + nB, nC, E); }
    this.apresTout?.(VP, inv, S, D);
    g.disable(g.BLEND);
    let src = D.c1; D.b.forEach((b, i) => { g.bindFramebuffer(g.FRAMEBUFFER, b.f); g.viewport(0, 0, b.a, b.b); this.plein('bas', { uC: src, uSeuil: i ? 0 : 1.5 }); src = b.t; });
    for (let i = D.b.length - 2; i >= 0; i--) { const b = D.b[i]; g.bindFramebuffer(g.FRAMEBUFFER, b.v); g.viewport(0, 0, b.a, b.b); this.plein('haut', { uC: src, uD: b.t, uK: this.leger ? 1.42 : 1.15 }); src = b.u; }
    const q = [so[0] * 1e4, so[1] * 1e4, so[2] * 1e4, 1], w = VP[3] * q[0] + VP[7] * q[1] + VP[11] * q[2] + VP[15], sx = (VP[0] * q[0] + VP[4] * q[1] + VP[8] * q[2] + VP[12]) / w, sy = (VP[1] * q[0] + VP[5] * q[1] + VP[9] * q[2] + VP[13]) / w, vu = w > 0 && Math.abs(sx) < 2 && Math.abs(sy) < 2;
    if (this.leger) { g.bindFramebuffer(g.FRAMEBUFFER, D.f0); g.viewport(0, 0, D.W, D.H); this.plein('lisse', { uC: D.c1, uRes: E }); }
    g.bindFramebuffer(g.FRAMEBUFFER, null); g.viewport(0, 0, this.c.width, this.c.height); this.plein('fin', { uC: this.leger ? D.c0 : D.c1, uBloom: src, uProf: D.p, uTps: S.temps, uMap: C.map, uOuv: this.niveau < 3 ? C.ouv : 0, uFlash: S.flash || 0, uImage: S.image || [0, 0], uZoom: S.zoom || 1, uFondu: S.fondu || 0, uExpo: (L.expo || 1) * (1 - .30 * ((q) => q * q * (3 - 2 * q))(Math.min(1, Math.max(0, (scal(norme([C.vise[0] - C.oeil[0], C.vise[1] - C.oeil[1], C.vise[2] - C.oeil[2]]), L.soleil) - .45) / .45)))), // face au soleil, le diaphragme se ferme
      uRes: E, uSolE: vu ? [sx * .5 + .5, sy * .5 + .5] : [-10, -10], uSolT: L.solc });
    this.lie = null; this.VP = VP; return VP;
  }
}
