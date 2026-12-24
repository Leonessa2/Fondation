// D1466 : ce qui pousse. Des touffes que le vent couche, et sur la nappe de l'Essaim des crosses, des bouches, des épines, des voiles, des cloques et des grappes d'œufs.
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
/* D1741 : ce qui sort du mucus. Cinq espèces, une silhouette chacune ; elles vivent en colonies (voir la végétation dans cinema.js), pas éparpillées. */
const CHAIR = [[.040, .014, .019], [.205, .070, .062]], CORNE = [[.050, .020, .020], [.520, .400, .270]];
/** Des crosses : de longues tiges qui s'enroulent, une glande au creux de la boucle. */
export function crosse(g = 7) {
  const m = new Maille(), r = hasard(g), n = 3 + ((r() * 3) | 0); for (let i = 0; i < n; i++) { const a = i * 2.4 + r() * .8, h = i ? .34 + r() * .38 : .84, w = (i ? .026 + .012 * r() : .042), b = i ? .05 + r() * .12 : 0, R0 = h * (.20 + .07 * r()), P = [], R = [], J = 20; let x = b, y = -.05, t = 1.45 - (i ? .25 : .10) * r(), l = h / 9;
    for (let j = 0; j <= J; j++) { const s = j / J; P.push([Math.cos(a) * x, y, Math.sin(a) * x]); R.push(w * (1 - .74 * s) * (j ? 1 + .10 * Math.sin(j * 1.9) : 1.9)); if (s > .42) { const q = (s - .42) / .58; t -= (l / R0) * (1.0 + 1.9 * q); l = (h / 9) * (1 - .52 * q); } else t -= .035; x += Math.cos(t) * l; y += Math.sin(t) * l; }
    m.tube(P, R, 7, (s) => mel(CHAIR[0], CHAIR[1], s * s), 0, 0); const o = P[J - 1], k = R0 * .34; m.boule(o, [k, k * 1.1, k], () => [.30, .10, .06], 3, .75, 8); }
  return m.fini(26);
}
/** Des bouches : des cheminées de chair serrées les unes contre les autres, ouvertes en haut. */
export function bouche(g = 7) {
  const m = new Maille(), r = hasard(g), n = 4 + ((r() * 3) | 0); for (let i = 0; i < n; i++) { const a = i * 2.4 + r(), h = i ? .16 + r() ** 1.6 * .46 : .74, d = i ? .15 + .15 * r() : 0, w = (i ? .070 + .070 * r() : .150), pe = i ? .35 + .65 * r() : .28, to = (r() - .5) * 1.4, at = (s) => { const q = d + pe * s * s * h, b = a + to * s * s; return [Math.cos(b) * q, h * (s - .10 * s * s * pe) - .05, Math.sin(b) * q]; };
    const S = [0, .14, .35, .60, .82, .94, 1], K = [1.9, 1.30, .98, 1.02, .78, 1.02, 1.14]; m.tube(S.map(at), K.map((k, j) => k * w * (j < 5 ? .90 + .22 * r() : 1)), 10, (s) => mel(CHAIR[0], [.140, .056, .056], s ** 2.2), 0, 0);
    // l'intérieur : la lèvre se retourne et redescend dans le noir
    const ax = nrm(sub(at(1), at(.94))), u = nrm(cross(ax, Math.abs(ax[0]) > .9 ? [0, 0, 1] : [1, 0, 0])), v = cross(ax, u), an = [[1, 1.14, 1], [1.012, .96, .55], [.95, .80, .16], [.80, .66, .05], [.60, .50, .02]].map(([t, k, l]) => { const p = at(t); return Array.from({ length: 11 }, (_, q) => { const b = (q / 10) * Math.PI * 2, e = u.map((x, n) => x * Math.cos(b) + v[n] * Math.sin(b)); return m.s(p.map((x, n) => x + e[n] * k * w), nrm(e.map((x, n) => (l > .9 ? x : -x) * .7 + ax[n] * (l > .4 ? 1.2 : .3))), [.140 * l, .050 * l, .050 * l], 0, 0, .25 + .75 * l); }); });
    for (let j = 0; j < 4; j++) for (let q = 0; q < 10; q++) m.I.push(an[j][q], an[j][q + 1], an[j + 1][q + 1], an[j][q], an[j + 1][q + 1], an[j + 1][q]);
    const o = at(.60); m.boule(o, [w * .50, w * .16, w * .50], () => [.26, .08, .05], 3, .55, 8); }
  return m.fini(30);
}
/** Des épines : des crocs de corne qui percent la peau, tous penchés du même côté. */
export function epine(g = 7) {
  const m = new Maille(), r = hasard(g), n = 2 + ((r() * 2) | 0); for (let i = 0; i < n; i++) { const h = i ? .30 + r() * .34 : .96, z = i ? (i % 2 ? 1 : -1) * (.13 + .10 * r()) : 0, x = i ? (r() - .5) * .14 : 0, co = .34 + .22 * r(), w = .060 + .075 * h, P = [], R = [], J = 9; for (let j = 0; j <= J; j++) { const s = j / J; P.push([x + co * h * s * s, h * (s - .14 * s * s) * 1.14 - .06, z * (1 + .5 * s)]); R.push(w * Math.pow(1 - s, .82) + .003); }
    m.tube(P, R, 9, (s) => mel(CORNE[0], CORNE[1], Math.max(0, s - .16) ** .9), 2, 0); m.tube([[x - .02, -.06, z], [x, .03, z], [x + .012, .10, z], [x + .02, .145, z]], [w * 2.1, w * 1.75, w * 1.32, w * .95], 9, (s) => mel(CHAIR[0], CHAIR[1], s * .8), 0, 0); }
  return m.fini(26);
}
/** Un voile : une collerette de peau tendue sur des côtes ; le soleil la traverse. */
export function voile(g = 7) {
  const m = new Maille(), r = hasard(g), nc = 8, nr = 5, ou = 1.15 + .35 * r(), p = r() * 6, pt = (i, s) => { const t = (i / nc - .5) * 2, a = t * ou, h = (1 - .44 * t * t) * (.80 + .20 * Math.sin(i * 2.9 + p)) * (1 - .16 * Math.sin((i % 1) * 3.1416)), l = s * h, cr = .52 * l * l + .10 * Math.sin(i * 1.6 + p) * l + .035 * Math.cos(i * 6.283) * s; return [Math.cos(a) * .10 + cr * Math.cos(a * .6), Math.cos(a) * l * .98 - .05, Math.sin(a) * (l * .92 + .05) + cr * .1]; };
  const G = [], U = nc * 4; for (let k = 0; k <= U; k++) { const L = []; for (let j = 0; j <= nr; j++) { const i = k / 4, s = j / nr, A = pt(i, s), B = pt(i + .05, s), C = pt(i, s + .04), nn = nrm(cross(sub(B, A), sub(C, A))), c = mel([.016, .006, .007], [.062, .021, .022], s); L.push([m.s(A.map((v, q) => v + nn[q] * .006), nn, c, 6, 0, .45 + .55 * s), m.s(A.map((v, q) => v - nn[q] * .006), nn.map((v) => -v), c, 6, 0, .45 + .55 * s)]); } G.push(L); }
  for (let k = 0; k < U; k++) for (let j = 0; j < nr; j++) for (const f of [0, 1]) { const a = G[k][j][f], b = G[k + 1][j][f], c = G[k + 1][j + 1][f], d = G[k][j + 1][f]; if (f) m.I.push(a, c, b, a, d, c); else m.I.push(a, b, c, a, c, d); }
  for (let i = 0; i <= nc; i++) m.tube([0, .3, .6, .85, 1.06].map((s) => pt(i, s)), [.030, .022, .016, .011, .003], 5, (s) => mel(CHAIR[0], [.130, .055, .050], s), 0, 0);
  return m.fini(24);
}
/** Des cloques : un tapis bas de bulles inégales, à demi noyées ; les plus grosses luisent un peu. */
export function cloque(g = 7) {
  const m = new Maille(), r = hasard(g); for (let i = 0; i < 13; i++) { const a = i * 2.4 + r() * .7, d = i ? .16 + .085 * i * (.7 + .5 * r()) : 0, k = (i ? .06 + .17 * r() ** 1.8 : .30) * (1 - .25 * d), gl = i && r() < .22; m.boule([Math.cos(a) * d, k * .12, Math.sin(a) * d], [k, k * (.62 + .3 * r()), k * (.85 + .3 * r())], (s) => (gl ? [.30, .10, .06] : mel(CHAIR[0], [.175, .060, .060], Math.max(0, s * 2 - 1))), gl ? 3 : 0, gl ? .45 : 0, i ? 8 : 12); }
  return m.fini(24);
}
/** Une grappe d'œufs à demi pris dans la chair. */
export function oeufs(g = 11) {
  const m = new Maille(), r = hasard(g); for (let i = 0; i < 5 + g % 3; i++) { const a = i * 2.4 + r() * .5, d = i ? .24 + r() * .32 : 0, k = i ? .11 + r() * .19 : .34, o = [Math.cos(a) * d, k * .55, Math.sin(a) * d]; m.boule(o, [k * .80, k * 1.15, k * .80], () => [.30, .10, .06], 3, .55, 14); for (let j = 0; j < 5; j++) { const b = j * 1.257 + i, q = (y, e) => [o[0] + Math.cos(b) * k * e, y, o[2] + Math.sin(b) * k * e]; m.tube([q(-.05, 1.35), q(k * .35, .98), q(k * .95, .86), q(k * 1.45, .52)], [k * .22, k * .16, k * .10, k * .02], 6, (s) => mel([.045, .018, .024], [.22, .075, .070], s), 0, 0); } }
  return m.fini(40);
}
