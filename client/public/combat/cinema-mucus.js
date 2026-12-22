// D1483 : le mucus de l'Essaim, une vraie matière posée sur le sol : un bord bombé qui avance en doigts, une peau tendue sur des
// veines, et de gros conduits qui relient la Couvée à chacun de ses organes. Tout est calculé au chargement, rien à télécharger.
// Le même relief sert au dessin, aux pieds des créatures et au pied des bâtiments : personne ne flotte, personne ne s'enfonce.
import { hasard } from './cinema-atelier.js';

const N = 448, L = 36; // cellules par côté, largeur du carré couvert
const lis = (a, b, x) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };
const H = (i, j) => { let n = Math.imul(i, 374761393) ^ Math.imul(j, 668265263); n = Math.imul(n ^ (n >>> 13), 1274126177); return ((n ^ (n >>> 16)) >>> 0) / 4294967296; };
const bruit = (x, y) => { const i = Math.floor(x), j = Math.floor(y); let u = x - i, v = y - j; u = u * u * (3 - 2 * u); v = v * v * (3 - 2 * v); return (H(i, j) * (1 - u) + H(i + 1, j) * u) * (1 - v) + (H(i, j + 1) * (1 - u) + H(i + 1, j + 1) * u) * v; };
const doux = (a, b, k) => { const h = Math.max(k - Math.abs(a - b), 0) / k; return Math.max(a, b) + h * h * k * .25; }; // réunion adoucie (dedans > 0)

export class Mucus {
  /** s : la Couvée (x, z, r) ; sol : le relief nu ; R : rayon de la nappe ; buts : les organes et les tours, { x, z, r }. */
  constructor(s, sol, R, buts, graine = 5) {
    this.x = s.x; this.z = s.z; this.R = R; this.r = s.r; this.recul = 0; this.mort = 0; this.P = L / N; this.x0 = s.x - L / 2; this.z0 = s.z - L / 2;
    const r = hasard(graine * 31 + 9), n = N, P = this.P, D = new Float32Array(n * n), G = new Float32Array(n * n), C = new Float32Array(n * n), A = new Float32Array(n * n), W = new Float32Array(n * n).fill(-9);
    // les conduits : du cœur vers chaque organe, puis d'autres qui filent vers le bord et y deviennent des doigts
    const traits = [], trait = (a0, x1, z1, w0, w1, nd, bord) => { const x0 = s.x + Math.cos(a0) * s.r * .55, z0 = s.z + Math.sin(a0) * s.r * .55, l = Math.hypot(x1 - x0, z1 - z0), nx = -(z1 - z0) / l, nz = (x1 - x0) / l, p = r() * 6.28, am = nd * l * (.8 + .5 * r()), m = Math.max(8, Math.round(l * 1.6)), T = []; for (let i = 0; i <= m; i++) { const t = i / m, e = am * Math.sin(t * Math.PI) * Math.sin(p + t * (4.2 + l * .28)) + .10 * am * Math.sin(p * 3 + t * 21) * Math.sin(t * Math.PI); T.push([x0 + (x1 - x0) * t + nx * e, z0 + (z1 - z0) * t + nz * e, w0 + (w1 - w0) * Math.pow(t, .8), t * l]); } traits.push({ T, bord }); return T; };
    for (const b of buts) { const a = Math.atan2(b.z - s.z, b.x - s.x), k = b.gros ? .30 : .19; trait(a - .16, b.x, b.z, k, k * .62, .055, 0); if (b.gros) trait(a + .22, b.x, b.z, .17, .11, .10, 0); }
    const nb = 19; for (let i = 0; i < nb; i++) { const a = ((i + .7 * (r() - .5)) / nb) * 6.283, l = R * (.86 + .42 * r()), T = trait(a, s.x + Math.cos(a) * l, s.z + Math.sin(a) * l, .13 + .12 * r(), .040, .075, 1); for (let k = 0, q = 1 + ((r() * 2.4) | 0); k < q; k++) { const o = T[(T.length * (.35 + .4 * r())) | 0], b = a + (r() < .5 ? -1 : 1) * (.45 + .5 * r()), m = 2.2 + 3.4 * r(), F = []; for (let j = 0; j < 9; j++) { const t = j / 8; F.push([o[0] + Math.cos(b + Math.sin(t * 3 + i) * .35) * m * t, o[1] + Math.sin(b + Math.sin(t * 3 + i) * .35) * m * t, o[2] * .72 * (1 - .72 * t), o[3] + m * t]); } traits.push({ T: F, bord: 1 }); } }
    for (const { T, bord } of traits) for (let i = 1; i < T.length; i++) { const [ax, az, aw, al] = T[i - 1], [bx, bz, bw, bl] = T[i], vx = bx - ax, vz = bz - az, q = vx * vx + vz * vz || 1e-6, M = 1.25, i0 = Math.max(0, Math.floor((Math.min(ax, bx) - M - this.x0) / P)), i1 = Math.min(n - 1, Math.ceil((Math.max(ax, bx) + M - this.x0) / P)), j0 = Math.max(0, Math.floor((Math.min(az, bz) - M - this.z0) / P)), j1 = Math.min(n - 1, Math.ceil((Math.max(az, bz) + M - this.z0) / P));
      for (let j = j0; j <= j1; j++) for (let k = i0; k <= i1; k++) { const x = this.x0 + (k + .5) * P, z = this.z0 + (j + .5) * P, t = Math.min(1, Math.max(0, ((x - ax) * vx + (z - az) * vz) / q)), e = Math.hypot(x - ax - vx * t, z - az - vz * t), w = aw + (bw - aw) * t, o = j * n + k, c = Math.exp(-((e / w) ** 2) * 1.1); if (c > C[o]) A[o] = al + (bl - al) * t; C[o] = Math.max(C[o], c); G[o] = doux(G[o], w * .92 * Math.exp(-((e / w) ** 2) * 1.0), .05); if (bord) W[o] = Math.max(W[o], w * 1.35 + .16 - e); } }
    // le bord : lobes, doigts, épaisseur
    const tour = (a, f, g) => bruit(Math.cos(a) * f + 40 + g, Math.sin(a) * f + 40);
    for (let j = 0; j < n; j++) for (let k = 0; k < n; k++) { const o = j * n + k, x = this.x0 + (k + .5) * P, z = this.z0 + (j + .5) * P, X = x - s.x, Z = z - s.z, d = Math.hypot(X, Z), a = Math.atan2(Z, X), b = bruit(x * .9 + 7, z * .9), b2 = bruit(x * 2.3, z * 2.3 + 31), Rb = R * (.78 + .20 * tour(a, 1.7, 0) + .12 * tour(a, 4.3, 9) + .035 * (tour(a, 11, 21) - .5)) + (b - .5) * 1.1 + (b2 - .5) * .32; let e = doux(Rb - d, W[o], .55); D[o] = e;
      if (e <= 0) { G[o] = 0; C[o] *= lis(-.3, 0, e); continue; } const u = Math.min(1, e / .34), bom = Math.sqrt(1 - (1 - u) ** 2), pli = bruit(x * .55 + 3, z * .55 + 11);
      G[o] = (.105 * bom + .060 * Math.exp(-(((e - .26) / .20) ** 2)) + .055 * lis(.3, 5, e) + .10 * (pli - .35) * lis(.3, 1.6, e) + .15 * Math.exp(-Math.max(0, d - s.r * .92) / 1.15) * lis(0, .5, e)) + G[o] * Math.min(1, e * 3); }
    const pe = (F, j, k) => F[Math.min(n - 1, Math.max(0, j)) * n + Math.min(n - 1, Math.max(0, k))];
    this.D = D; this.G = G; this.T1 = new Float32Array(n * n * 4); this.T2 = new Float32Array(n * n * 4);
    for (let j = 0; j < n; j++) for (let k = 0; k < n; k++) { const o = j * n + k, q = o * 4; this.T1[q] = D[o]; this.T1[q + 1] = G[o]; this.T1[q + 2] = C[o]; this.T1[q + 3] = A[o]; this.T2[q] = (pe(G, j, k + 1) - pe(G, j, k - 1)) / (2 * P); this.T2[q + 1] = (pe(G, j + 1, k) - pe(G, j - 1, k)) / (2 * P); this.T2[q + 2] = pe(G, j, k + 1) + pe(G, j, k - 1) + pe(G, j + 1, k) + pe(G, j - 1, k) - 4 * G[o]; }
    this.sol = sol;
  }
  lit(F, x, z) { const u = (x - this.x0) / this.P - .5, v = (z - this.z0) / this.P - .5; if (u < 0 || v < 0 || u >= N - 1 || v >= N - 1) return -9; const i = u | 0, j = v | 0, a = u - i, b = v - j, o = j * N + i; return (F[o] * (1 - a) + F[o + 1] * a) * (1 - b) + (F[o + N] * (1 - a) + F[o + N + 1] * a) * b; }
  /** Distance au bord : positive sur le mucus. */
  dedans(x, z) { return this.lit(this.D, x, z) - this.recul; }
  /** Épaisseur du mucus sous un pied. */
  ep(x, z) { if (Math.abs(x - this.x) > L / 2 || Math.abs(z - this.z) > L / 2) return 0; const g = Math.max(0, this.lit(this.G, x, z)); return this.recul ? g * lis(0, .5, this.dedans(x, z)) * (1 - .45 * this.mort) : g; }
  /** Le maillage : un sommet tous les 8 à 16 centimètres, là où il y a du mucus, hors du ventre de la Couvée. */
  maille(fin) {
    const n = fin ? 400 : 210, V = new Float32Array(n * n * 6), I = [], E = new Float32Array(n * n), p = L / (n - 1); for (let j = 0; j < n; j++) for (let i = 0; i < n; i++) { const o = j * n + i, x = this.x0 + i * p, z = this.z0 + j * p; E[o] = this.lit(this.D, Math.min(x, this.x0 + L - this.P), Math.min(z, this.z0 + L - this.P)); if (Math.hypot(x - this.x, z - this.z) < this.r * .45) E[o] = -9; V[o * 6] = x; V[o * 6 + 1] = E[o] > -.75 ? this.sol.h(x, z) : NaN; V[o * 6 + 2] = z; }
    for (let j = 0; j < n; j++) for (let i = 0; i < n; i++) { const o = j * n + i, y = V[o * 6 + 1], v = (a, b) => { const w = V[(Math.min(n - 1, Math.max(0, b)) * n + Math.min(n - 1, Math.max(0, a))) * 6 + 1]; return Number.isNaN(w) ? y : w; }, a = -(v(i + 1, j) - v(i - 1, j)) / (2 * p), b = -(v(i, j + 1) - v(i, j - 1)) / (2 * p), l = 1 / Math.hypot(a, 1, b); V[o * 6 + 3] = a * l || 0; V[o * 6 + 4] = l || 1; V[o * 6 + 5] = b * l || 0; }
    for (let o = 0; o < n * n; o++) if (Number.isNaN(V[o * 6 + 1])) V[o * 6 + 1] = -9;
    for (let j = 1; j < n; j++) for (let i = 1; i < n; i++) { const d = j * n + i; if (Math.min(E[d], E[d - 1], E[d - n], E[d - n - 1]) < -.55 || Math.max(E[d], E[d - 1], E[d - n], E[d - n - 1]) < -.02) continue; I.push(d - n - 1, d - 1, d - n, d - n, d - 1, d); }
    return { V, I: new Uint32Array(I) };
  }
  get uniformes() { return { cadre: [this.x0, this.z0, 1 / L, this.recul], N }; }
}
