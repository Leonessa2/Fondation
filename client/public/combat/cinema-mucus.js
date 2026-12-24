// D1483, refait en D1741 : le mucus de l'Essaim. Une peau tendue sur des racines qui se divisent, plongent et ressortent ; un bord qui, par endroits,
// roule en bourrelet et, ailleurs, s'étire en pellicule et en doigts. Tout est calculé au chargement, rien à télécharger.
// Le même relief sert au dessin, aux pieds des créatures et au pied des bâtiments : personne ne flotte, personne ne s'enfonce.
import { hasard } from './cinema-atelier.js';

const N = 512; // cellules par côté
const lis = (a, b, x) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };
const H = (i, j) => { let n = Math.imul(i, 374761393) ^ Math.imul(j, 668265263); n = Math.imul(n ^ (n >>> 13), 1274126177); return ((n ^ (n >>> 16)) >>> 0) / 4294967296; };
const bruit = (x, y) => { const i = Math.floor(x), j = Math.floor(y); let u = x - i, v = y - j; u = u * u * (3 - 2 * u); v = v * v * (3 - 2 * v); return (H(i, j) * (1 - u) + H(i + 1, j) * u) * (1 - v) + (H(i, j + 1) * (1 - u) + H(i + 1, j + 1) * u) * v; };
const doux = (a, b, k) => { const h = Math.max(k - Math.abs(a - b), 0) / k; return Math.max(a, b) + h * h * k * .25; }; // réunion adoucie (dedans > 0)

const JUPE = Float32Array.from({ length: 70 }, (_, i) => Math.exp(-((i / 50) ** 2))); // la peau que la racine soulève autour d'elle

export class Mucus {
  /** s : la Couvée (x, z, r) ; sol : le relief nu ; R : rayon de la nappe ; buts : les organes et les tours, { x, z, r }. */
  constructor(s, sol, R, buts, graine = 5) {
    const L = this.L = Math.min(36, R * 2.86); // la nappe d'une colonie infestée, plus petite, est d'autant plus fine
    this.x = s.x; this.z = s.z; this.R = R; this.r = s.r; this.recul = 0; this.mort = 0; this.P = L / N; this.x0 = s.x - L / 2; this.z0 = s.z - L / 2;
    const r = hasard(graine * 31 + 9), n = N, P = this.P, D = new Float32Array(n * n), G = new Float32Array(n * n), J = new Float32Array(n * n), C = new Float32Array(n * n), A = new Float32Array(n * n), E = new Float32Array(n * n).fill(4), W = new Float32Array(n * n).fill(-9), G0 = new Float32Array(n * n), K = new Uint16Array(n * n), Q = new Float32Array(n * n); let no = 0;
    const traits = [], noeuds = this.noeuds = [];
    /** Une racine : elle part de (x, z) vers a, épaisse de w, longue de l. Elle enfle, s'amincit, plonge sous la peau et se divise. but : elle finit là. */
    const pousse = (x, z, a, w, l, niv, l0, but) => {
      const pas = Math.min(.32, Math.max(.16, w * 1.6)), m = Math.max(4, Math.round(l / pas)), T = [], p = r() * 6.28, p2 = r() * 6.28, q = r() * 40, amp = niv ? .34 : .20; let suiv = niv ? .5 + r() * .8 : 1.1 + r() * 1.2; const nd = [];
      for (let i = 0; i <= m; i++) { const t = i / m, d = l * t; if (but) { const v = Math.atan2(but.z - z, but.x - x); let e = v - a; e = Math.atan2(Math.sin(e), Math.cos(e)); a += e * Math.min(1, .16 + t * .6); }
        const nw = nd.reduce((v, k) => v + .38 * Math.exp(-(((d - k) / (.10 + w)) ** 2)), 0), gon = 1 + .26 * Math.sin(d * 1.7 + p) * Math.sin(d * .71 + p2) + nw, wi = w * (but ? 1 - .34 * t : (1 - .70 * Math.pow(t, 1.15)) * (1 - .72 * t ** 7)) * gon, enf = niv > 1 ? .9 : .38 + .62 * lis(.22, .52, bruit(d * .42 + q, 3.7 + niv)); T.push([x, z, Math.max(.022, wi), l0 + d, enf]);
        const b = a + (bruit(d * .55 + q, 9.1) - .5) * 2.6 * amp * 2 + Math.sin(d * 2.3 + p) * amp * .55; x += Math.cos(b) * (l / m); z += Math.sin(b) * (l / m);
        if (d > suiv && niv < 3 && t < .90 && wi > .042) { nd.push(d); const c = r() < .5 ? -1 : 1, wf = wi * (.44 + .30 * r()); pousse(x, z, b + c * (.42 + .62 * r()), wf, Math.min(l * (.30 + .34 * r()), 1.4 + wf * 34), niv + 1, l0 + d, null); if (niv === 0 && wi > .13 && r() < .55) noeuds.push({ x, z, r: wi * (1.7 + r()), h: wi * (.40 + .35 * r()), bouche: r() < .6 }); suiv = d + (niv ? .7 + 1.3 * r() : 1.3 + 2.0 * r()); } }
      traits.push({ T, niv, bord: !but }); };
    // les grosses racines vont aux organes et aux tours ; les autres filent vers le bord, de toutes les épaisseurs, jamais deux pareilles
    for (const b of buts) { const a = Math.atan2(b.z - s.z, b.x - s.x), l = Math.hypot(b.x - s.x, b.z - s.z) - s.r * .55, d = (o) => [s.x + Math.cos(a + o) * s.r * .55, s.z + Math.sin(a + o) * s.r * .55, a + o * 1.8]; pousse(...d(-.18), b.gros ? .34 : .20, l * 1.04, 0, 0, b); if (b.gros) pousse(...d(.24), .16, l * 1.10, 1, 0, b); }
    // une colonie qui vient de tomber n'a pas de Couvée : les racines percent un peu partout, fines, sans cœur commun
    const nid = R > 9; if (!nid) for (let i = 0; i < 9; i++) { const a = r() * 6.283, d = R * .62 * Math.sqrt((i + r()) / 9); pousse(s.x + Math.cos(a) * d, s.z + Math.sin(a) * d, r() * 6.283, .05 + .15 * r() ** 1.8, R * (.40 + .45 * r()), 0, 0, null); }
    else for (let i = 0; i < 13; i++) { const nb = 13, a = ((i + .8 * (r() - .5)) / nb) * 6.283; pousse(s.x + Math.cos(a) * s.r * .55, s.z + Math.sin(a) * s.r * .55, a + (r() - .5) * .3, .10 + .25 * r() ** 1.7, R * (.84 + .40 * r()) - s.r * .5, 0, 0, null); }
    for (const { T, niv, bord } of traits) { no++; for (let i = 1; i < T.length; i++) { const [ax, az, aw, al, ah] = T[i - 1], [bx, bz, bw, bl, bh] = T[i], vx = bx - ax, vz = bz - az, q = vx * vx + vz * vz || 1e-6, vl = Math.sqrt(q), M = Math.max(aw, bw) * 4 + .22, i0 = Math.max(0, Math.floor((Math.min(ax, bx) - M - this.x0) / P)), i1 = Math.min(n - 1, Math.ceil((Math.max(ax, bx) + M - this.x0) / P)), j0 = Math.max(0, Math.floor((Math.min(az, bz) - M - this.z0) / P)), j1 = Math.min(n - 1, Math.ceil((Math.max(az, bz) + M - this.z0) / P));
      for (let j = j0; j <= j1; j++) for (let k = i0; k <= i1; k++) { const x = this.x0 + (k + .5) * P, z = this.z0 + (j + .5) * P, t = Math.min(1, Math.max(0, ((x - ax) * vx + (z - az) * vz) / q)), dx = x - ax - vx * t, dz = z - az - vz * t, e = Math.hypot(dx, dz), w = aw + (bw - aw) * t, u = e / w; if (u > 4.6) { if (bord) { const o = j * n + k; W[o] = Math.max(W[o], w * 1.2 + (niv > 1 ? .05 : .11) - e); } continue; } const o = j * n + k, h = ah + (bh - ah) * t, u2 = u * u * 1.32, c = h / (1 + u2 * u2);
        if (u < E[o] && u < 4) { E[o] = u; Q[o] = w * h; A[o] = al + (bl - al) * t; J[o] = ((dx * vz - dz * vx) / vl < 0 ? -1 : 1) * u; } C[o] = Math.max(C[o], c); if (K[o] !== no) { K[o] = no; G0[o] = G[o]; } G[o] = Math.max(G[o], doux(G0[o], w * (.92 * c + (u < 3.4 ? .34 * JUPE[(u * 20) | 0] : 0)), .04)); if (bord) W[o] = Math.max(W[o], w * 1.2 + (niv > 1 ? .05 : .11) - e); } } }
    // des gouttes tombées au-delà du bord, qui prennent toutes seules
    const gouttes = Array.from({ length: 22 }, () => { const a = r() * 6.283, d = R * (.98 + .30 * r()); return [s.x + Math.cos(a) * d, s.z + Math.sin(a) * d, .07 + .26 * r() ** 2.2]; });
    const tour = (a, f, g) => bruit(Math.cos(a) * f + 40 + g, Math.sin(a) * f + 40);
    for (let j = 0; j < n; j++) for (let k = 0; k < n; k++) { const o = j * n + k, x = this.x0 + (k + .5) * P, z = this.z0 + (j + .5) * P, X = x - s.x, Z = z - s.z, d = Math.hypot(X, Z); if (d > R * 1.42) { D[o] = -9; G[o] = C[o] = 0; continue; }
      const a = Math.atan2(Z, X), b = bruit(x * .9 + 7, z * .9), b2 = bruit(x * 2.3, z * 2.3 + 31), Rb = R * (.70 + .30 * tour(a, 1.7, 0) + .16 * tour(a, 4.3, 9) + .05 * (tour(a, 11, 21) - .5)) + (b - .5) * 1.3 + (b2 - .5) * .42; let e = doux(Rb - d, W[o], .30); for (const g of gouttes) { const q = g[2] - Math.hypot(x - g[0], z - g[1]) * (.8 + .4 * b2); if (q > -.3) e = doux(e, q, .12); } D[o] = e;
      if (e <= 0) { G[o] *= 0; C[o] *= lis(-.25, 0, e); continue; }
      // le bord : ici un bourrelet qui roule sur la terre, là une pellicule qui s'épaissit lentement
      const ro = lis(.42, .62, bruit(x * .34 + 71, z * .34)), u = Math.min(1, e / (.24 + .16 * ro)), bom = Math.pow(Math.sin(u * 1.5708), 1.25), pli = bruit(x * .55 + 3, z * .55 + 11), p2 = bruit(x * 1.25 + 5, z * 1.25 + 2);
      const nu = (.012 + .125 * ro) * bom + .10 * ro * u * Math.exp(-(((e - .30) / .17) ** 2)) + .115 * lis(.0, 1.7, e) + .05 * lis(1, 5, e) + (.13 * (pli - .35) + .06 * (p2 - .5)) * lis(.3, 1.8, e) + (nid ? .15 * Math.exp(-Math.max(0, d - s.r * .92) / 1.15) * lis(0, .5, e) : 0); let g = Math.max(.012 * u, nu) + (G[o] + (E[o] < 1.7 && Q[o] > .06 ? .20 * Q[o] * Math.sin(J[o] * 4.4 + A[o] * 2.3 + 1.3 * Math.sin(A[o] * .8)) * Math.exp(-((E[o] / 1.05) ** 4)) : 0)) * Math.pow(lis(0, .30, e), .8);
      for (const q of noeuds) { const v = Math.hypot(x - q.x, z - q.z) / q.r; if (v < 1) { const y = 1 - v * v; g += q.h * y * y - (q.bouche ? q.h * 1.15 * Math.exp(-((v / .20) ** 2)) : 0); } } G[o] = g; }
    const pe = (F, j, k) => F[Math.min(n - 1, Math.max(0, j)) * n + Math.min(n - 1, Math.max(0, k))], ec = (.0804 / P) ** 2; // la courbure se lit comme à l'ancienne finesse
    this.D = D; this.G = G; this.T1 = new Float32Array(n * n * 4); this.T2 = new Float32Array(n * n * 4);
    for (let j = 0; j < n; j++) for (let k = 0; k < n; k++) { const o = j * n + k, q = o * 4; this.T1[q] = D[o]; this.T1[q + 1] = G[o]; this.T1[q + 2] = C[o]; this.T1[q + 3] = A[o]; this.T2[q] = (pe(G, j, k + 1) - pe(G, j, k - 1)) / (2 * P); this.T2[q + 1] = (pe(G, j + 1, k) - pe(G, j - 1, k)) / (2 * P); this.T2[q + 2] = (pe(G, j, k + 1) + pe(G, j, k - 1) + pe(G, j + 1, k) + pe(G, j - 1, k) - 4 * G[o]) * ec; this.T2[q + 3] = E[o] < 4 ? J[o] : 4; }
    this.sol = sol; this.traits = traits; // les racines : ce qui pousse les suit
  }
  lit(F, x, z) { const u = (x - this.x0) / this.P - .5, v = (z - this.z0) / this.P - .5; if (u < 0 || v < 0 || u >= N - 1 || v >= N - 1) return -9; const i = u | 0, j = v | 0, a = u - i, b = v - j, o = j * N + i; return (F[o] * (1 - a) + F[o + 1] * a) * (1 - b) + (F[o + N] * (1 - a) + F[o + N + 1] * a) * b; }
  /** Distance au bord : positive sur le mucus. */
  dedans(x, z) { return this.lit(this.D, x, z) - this.recul; }
  /** Épaisseur du mucus sous un pied. */
  ep(x, z) { if (Math.abs(x - this.x) > this.L / 2 || Math.abs(z - this.z) > this.L / 2) return 0; const g = Math.max(0, this.lit(this.G, x, z)); return this.recul ? g * lis(0, .5, this.dedans(x, z)) * (1 - .45 * this.mort) : g; }
  /** Le maillage : un sommet tous les 5 à 16 centimètres, là où il y a du mucus, hors du ventre de la Couvée. */
  maille(fin) {
    const L = this.L, n = fin ? 420 : 210, V = new Float32Array(n * n * 6), I = [], E = new Float32Array(n * n), p = L / (n - 1); for (let j = 0; j < n; j++) for (let i = 0; i < n; i++) { const o = j * n + i, x = this.x0 + i * p, z = this.z0 + j * p; E[o] = this.lit(this.D, Math.min(x, this.x0 + L - this.P), Math.min(z, this.z0 + L - this.P)); if (Math.hypot(x - this.x, z - this.z) < this.r * .45) E[o] = -9; V[o * 6] = x; V[o * 6 + 1] = E[o] > -.75 ? this.sol.h(x, z) : NaN; V[o * 6 + 2] = z; }
    for (let j = 0; j < n; j++) for (let i = 0; i < n; i++) { const o = j * n + i, y = V[o * 6 + 1], v = (a, b) => { const w = V[(Math.min(n - 1, Math.max(0, b)) * n + Math.min(n - 1, Math.max(0, a))) * 6 + 1]; return Number.isNaN(w) ? y : w; }, a = -(v(i + 1, j) - v(i - 1, j)) / (2 * p), b = -(v(i, j + 1) - v(i, j - 1)) / (2 * p), l = 1 / Math.hypot(a, 1, b); V[o * 6 + 3] = a * l || 0; V[o * 6 + 4] = l || 1; V[o * 6 + 5] = b * l || 0; }
    for (let o = 0; o < n * n; o++) if (Number.isNaN(V[o * 6 + 1])) V[o * 6 + 1] = -9;
    for (let j = 1; j < n; j++) for (let i = 1; i < n; i++) { const d = j * n + i; if (Math.min(E[d], E[d - 1], E[d - n], E[d - n - 1]) < -.55 || Math.max(E[d], E[d - 1], E[d - n], E[d - n - 1]) < -.02) continue; I.push(d - n - 1, d - 1, d - n, d - n, d - 1, d); }
    return { V, I: new Uint32Array(I) };
  }
  get uniformes() { return { cadre: [this.x0, this.z0, 1 / this.L, this.recul], N }; }
}
