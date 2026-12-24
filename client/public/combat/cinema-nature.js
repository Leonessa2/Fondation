// D1466 : ce qui pousse. Des touffes que le vent couche, et sur la nappe de l'Essaim des tentacules et des grappes d'œufs.
// Même format que les autres modèles (voir cinema-atelier.js), avec une couleur par sommet. Matière 20 : herbe.
import { cross, hasard, nrm, sub } from './cinema-atelier.js';

class Maille {
  constructor() { this.S = []; this.I = []; }
  s(p, n, c, m, lu = 0, ao = 1) { this.S.push([p, n, c, m, lu, ao]); return this.S.length - 1; }
  /** Un tube le long de points P, de rayons R, à n côtés. */
  tube(P, R, n, c, m, lu) { const L = P.map((p, j) => { const d = nrm(sub(P[Math.min(P.length - 1, j + 1)], P[Math.max(0, j - 1)])), u = nrm(cross(d, Math.abs(d[0]) > .9 ? [0, 0, 1] : [1, 0, 0])), v = cross(d, u); return Array.from({ length: n + 1 }, (_, i) => { const a = (i / n) * Math.PI * 2, q = u.map((x, k) => x * Math.cos(a) + v[k] * Math.sin(a)); return this.s(p.map((x, k) => x + q[k] * R[j]), q, c(j / (P.length - 1)), m, lu, .35 + .65 * Math.min(1, j / 2)); }); }); for (let j = 0; j < P.length - 1; j++) for (let i = 0; i < n; i++) this.I.push(L[j][i], L[j][i + 1], L[j + 1][i + 1], L[j][i], L[j + 1][i + 1], L[j + 1][i]); return this; }
  boule(o, r, c, m, lu, n = 10) { const A = []; for (let j = 0; j <= n / 2; j++) for (let i = 0; i <= n; i++) { const a = (i / n) * Math.PI * 2, e = (j / (n / 2)) * Math.PI, q = [Math.sin(e) * Math.cos(a), Math.cos(e), Math.sin(e) * Math.sin(a)]; A.push(this.s(o.map((x, k) => x + q[k] * r[k]), nrm(q.map((x, k) => x / r[k])), c(1 - j / (n / 2)), m, lu, .5 + .5 * (q[1] * .5 + .5))); } for (let j = 0; j < n / 2; j++) for (let i = 0; i < n; i++) { const k = j * (n + 1) + i; this.I.push(A[k], A[k + 1], A[k + n + 1], A[k + 1], A[k + n + 2], A[k + n + 1]); } return this; }
  fini(loin) { let m = 0; for (const [p] of this.S) m = Math.max(m, ...p.map(Math.abs)); const dem = m * 1.001, V = new ArrayBuffer(this.S.length * 20), d = new DataView(V); this.S.forEach(([p, n, c, ma, lu, ao], i) => { const o = i * 20; for (let j = 0; j < 3; j++) { d.setInt16(o + j * 2, Math.round((p[j] / dem) * 32767), true); d.setInt8(o + 8 + j, Math.round(n[j] * 127)); d.setUint8(o + 12 + j, Math.round(Math.sqrt(Math.min(1, Math.max(0, c[j]))) * 255)); } d.setUint8(o + 6, Math.round(lu * 255)); d.setInt8(o + 11, Math.round(127 * ao)); d.setUint8(o + 15, ma); }); return { V, I: new Uint32Array(this.I), mil: [0, 0, 0], dem, loin }; }
}
const mel = (a, b, t) => a.map((v, i) => v + (b[i] - v) * t);
/** Une touffe d'herbe rêche : des brins effilés qui retombent. */
export function touffe(g = 3, n = 30) {
  const m = new Maille(), r = hasard(g);
  for (let i = 0; i < n; i++) { const a = r() * 6.283, b = .05 + r() * .30, h = .45 + r() * .55, pl = .18 + r() * .55, la = .016 + r() * .014, u = [Math.cos(a), Math.sin(a)], o = [u[0] * b * .55, u[1] * b * .55], t = [-u[1], u[0]], c0 = [.10, .092, .040], c1 = mel([.52, .44, .20], [.27, .33, .11], r()), J = 4, q = [];
    for (let j = 0; j <= J; j++) { const s = j / J, x = o[0] + u[0] * pl * s * s, z = o[1] + u[1] * pl * s * s, y = h * (s - .32 * s * s * pl) - .03, w = la * (1 - s * .92), c = mel(c0, c1, Math.min(1, s * 1.5)), no = nrm([u[0] * .35, 1, u[1] * .35]); q.push([m.s([x - t[0] * w, y, z - t[1] * w], no, c, 20, 0, .3 + .7 * s), m.s([x + t[0] * w, y, z + t[1] * w], no, c, 20, 0, .3 + .7 * s)]); }
    for (let j = 0; j < J; j++) m.I.push(q[j][0], q[j][1], q[j + 1][1], q[j][0], q[j + 1][1], q[j + 1][0]); }
  return m.fini(24);
}
/** D1732 : un buisson sec : des rameaux tordus depuis une souche basse, des bouquets de petites feuilles au bout. */
export function buisson(g = 3) {
  const m = new Maille(), r = hasard(g), feuille = (o, d, l, c, ao) => { const t = nrm(cross(d, [r() - .5, r() + .2, r() - .5])), w = l * .30, e = o.map((v, i) => v + d[i] * l), q = o.map((v, i) => v + d[i] * l * .5), n = nrm([o[0] * .8 + d[0] * .3, .7 + o[1], o[2] * .8 + d[2] * .3]); const A = m.s(o, n, c.map((v) => v * .7), 20, 0, ao), B = m.s(q.map((v, i) => v + t[i] * w), n, c, 20, 0, ao), C = m.s(q.map((v, i) => v - t[i] * w), n, c, 20, 0, ao), D = m.s(e, n, c.map((v) => v * 1.15), 20, 0, ao); m.I.push(A, B, D, A, D, C); };
  for (let i = 0; i < 26; i++) { const a = r() * 6.283, el = .25 + r() * 1.05, l = .50 + r() * .42, u = [Math.cos(a) * Math.cos(el), Math.sin(el), Math.sin(a) * Math.cos(el)], P = []; let o = [Math.cos(a) * .05, -.05, Math.sin(a) * .05]; for (let j = 0; j <= 4; j++) { P.push(o); o = o.map((v, k) => v + (u[k] + (r() - .5) * .55) * l * .25); }
    const n = nrm([u[0], .6, u[2]]), t = nrm(cross(u, [0, 1, 0])), q = P.map((p, j) => { const w = .016 * (1 - j * .19), c = [.115, .085, .058].map((v) => v * (.6 + j * .16)); return [m.s(p.map((v, k) => v - t[k] * w), n, c, 20, 0, .3 + j * .16), m.s(p.map((v, k) => v + t[k] * w), n, c, 20, 0, .3 + j * .16)]; }); for (let j = 0; j < 4; j++) m.I.push(q[j][0], q[j][1], q[j + 1][1], q[j][0], q[j + 1][1], q[j + 1][0]);
    const teinte = mel([.24, .235, .10], [.36, .30, .15], r()); for (let j = 0; j < 15; j++) { const b = 1 + r() * 3, k = Math.min(3, b | 0), f = b - k, p = P[k].map((v, i) => v + (P[k + 1][i] - v) * f), d = nrm([u[0] * .6 + r() - .5, .35 + r() * .8, u[2] * .6 + r() - .5]); feuille(p, d, .07 + r() * .075, teinte.map((v) => v * (.75 + r() * .5)), .35 + .65 * Math.min(1, Math.hypot(...p) * 1.4)); } }
  return m.fini(24);
}
/** Des tentacules, qui ondulent au-dessus du mucus. */
export function polype(g = 7) {
  const m = new Maille(), r = hasard(g); for (let i = 0; i < 7; i++) { const a = r() * 6.283, h = .45 + r() * .55, p = .10 + r() * .35, b = .03 + r() * .16, P = [], R = []; for (let j = 0; j <= 7; j++) { const s = j / 7; P.push([Math.cos(a) * (b + p * s * s) + .05 * Math.sin(s * 7 + i), h * s - .04, Math.sin(a) * (b + p * s * s) + .05 * Math.cos(s * 6 + i)]); R.push((.050 + .02 * r()) * (1 - s * .72) * (s < .02 ? 1.7 : 1)); }
    m.tube(P, R, 7, (s) => mel([.050, .018, .026], [.26, .085, .085], s), 0, 0); const o = P[7]; m.boule(o, [.035, .045, .035].map((v) => v * (.7 + r() * .7)), () => [.30, .10, .06], 3, .9, 8); }
  return m.fini(22);
}
/** Une grappe d'œufs à demi pris dans la chair. */
export function oeufs(g = 11) {
  const m = new Maille(), r = hasard(g); for (let i = 0; i < 6; i++) { const a = i * 2.4, d = i ? .22 + r() * .30 : 0, k = .20 + r() * .16, o = [Math.cos(a) * d, k * .55, Math.sin(a) * d]; m.boule(o, [k * .80, k * 1.15, k * .80], () => [.30, .10, .06], 3, .55, 14); for (let j = 0; j < 5; j++) { const b = j * 1.257 + i, q = (y, e) => [o[0] + Math.cos(b) * k * e, y, o[2] + Math.sin(b) * k * e]; m.tube([q(-.05, 1.35), q(k * .35, .98), q(k * .95, .86), q(k * 1.45, .52)], [k * .22, k * .16, k * .10, k * .02], 6, (s) => mel([.045, .018, .024], [.22, .075, .070], s), 0, 0); } }
  return m.fini(40);
}
