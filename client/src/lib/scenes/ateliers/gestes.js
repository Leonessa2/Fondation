// Le mouvement : courbes, bras articulés, état d'une image, tampons d'étincelles et de fumées. Tout se calcule d'après l'instant
// du cycle : la dernière image est donc la première, et une image figée est toujours la même.
import { PIECES, mat, v3 } from './forge.js';

export const cl = (u) => Math.max(0, Math.min(1, u));
export const doux = (u) => ((u = cl(u)), u * u * (3 - 2 * u));
/** Plus franc que `doux` : départ et arrivée arrêtés net, sans à-coup. */
export const souple = (u) => ((u = cl(u)), u * u * u * (u * (u * 6 - 15) + 10));
export const mix = (a, b, u) => a + (b - a) * u;
export const ph = (s, a, b) => cl((s - a) / (b - a));
/** Images clés : [[instant, [valeurs]]…]. */
export function cles(K, s, f = doux) { if (s <= K[0][0]) return K[0][1]; for (let i = 1; i < K.length; i++) if (s < K[i][0]) { const u = f((s - K[i - 1][0]) / (K[i][0] - K[i - 1][0])); return K[i - 1][1].map((x, k) => x + (K[i][1][k] - x) * u); } return K[K.length - 1][1]; }
export const hausse = (q, d) => [q[0], q[1] + d, q[2]];

export class Etat {
  constructor() { this.pieces = new Float32Array(16 * PIECES); this.lampes = []; this.lueurs = []; this.chaleurs = []; }
  raz() { this.pieces.fill(0); const p = this.pieces; p[0] = p[5] = p[10] = 1; this.balai = null; this.lampes.length = this.lueurs.length = this.chaleurs.length = 0; }
  /** Place une pièce ; q : [chaleur ou force, défilement, progrès ou largeur, libre]. */
  met(k, m, q) { const p = this.pieces, o = k * 16; for (let c = 0; c < 4; c++) { for (let l = 0; l < 3; l++) p[o + c * 4 + l] = m[c * 3 + l]; p[o + c * 4 + 3] = q ? q[c] || 0 : 0; } return this; }
  /** `air` : part de la lampe visible dans la brume ; zéro pour un projecteur hors champ, qui ne doit pas flotter en boule. */
  lampe(pos, portee, col, force, air = 1) { if (force > 0.001) this.lampes.push([...pos, portee, ...col, force, air]); }
  /** Halo (genre 0) ou éclair en étoile (1). */
  halo(pos, r, col, force, genre = 0) { if (force > 0.002) this.lueurs.push([...pos, r, 0, 0, 0, 0, col[0] * force, col[1] * force, col[2] * force, genre]); }
  /** Trait de lumière (2) ou faisceau qui s'éteint (3), demi-largeur r. */
  trait(a, b, r, col, force, genre = 2) { if (force > 0.002) this.lueurs.push([...a, r, ...b, 0, col[0] * force, col[1] * force, col[2] * force, genre]); }
  chaleur(pos, r, force) { if (force > 0.01) this.chaleurs.push([...pos, r, force]); }
}

/** Coude vers le haut : épaule S, coude E, axe des articulations. */
export function articuler(b, h, L1, L2, W) {
  const S = [b[0], h, b[2]], dx = W[0] - S[0], dz = W[2] - S[2], hz = Math.max(0.01, Math.hypot(dx, dz)), dy = W[1] - S[1], d = Math.max(Math.abs(L1 - L2) + 0.02, Math.min(L1 + L2 - 0.01, Math.hypot(hz, dy)));
  const a = Math.acos(cl(((L1 * L1 + d * d - L2 * L2) / (2 * L1 * d) + 1) / 2) * 2 - 1), t = Math.atan2(dy, hz) + a, X = [dx / hz, 0, dz / hz], Z = [-dz / hz, 0, dx / hz];
  const E = [S[0] + X[0] * L1 * Math.cos(t), S[1] + L1 * Math.sin(t), S[2] + X[2] * L1 * Math.cos(t)]; return { S, E, W, X, Z, d };
}
/** Repère posé en A, dont l'axe X regarde B et dont Z est donné. */
export const vise = (A, B, Z) => { const X = v3.nrm(v3.sub(B, A)); return mat.base(X, v3.cross(Z, X), Z, A); };
/** Le poignet tourne autour de son socle au lieu de filer en ligne droite (D1219) : [angle, distance, hauteur]. */
export const polaire = (b) => ({ de: (W, pres) => { let a = Math.atan2(W[2] - b[2], W[0] - b[0]); if (pres !== undefined) while (a - pres > Math.PI) a -= 2 * Math.PI; if (pres !== undefined) while (a - pres < -Math.PI) a += 2 * Math.PI; return [a, Math.hypot(W[0] - b[0], W[2] - b[2]), W[1]]; }, a: (q) => [b[0] + q[1] * Math.cos(q[0]), q[2], b[2] + q[1] * Math.sin(q[0])] });
/** Images clés en polaire autour d'un socle : le chemin le plus court en angle, d'une clé à la suivante. */
export function clesPolaires(b, K) { const p = polaire(b); let av; const R = K.map(([t, W]) => { const q = p.de(W, av); av = q[0]; return [t, q]; }); return (s, f) => p.a(cles(R, s, f)); }

export const hasard = (g) => () => ((g = (g * 48271) % 2147483647) / 2147483647);

/** Étincelles : bouquets { t0, t1, n, o(t, R), v(t, R), vie, taille, force, trainee }. `appui(x, z)` : hauteur de ce qui est dessous. */
export function etincelles(T, bouquets, appui) {
  const R = hasard(4242), d = []; for (const b of bouquets) for (let i = 0; i < b.n; i++) {
    const t = b.t0 + (b.t1 - b.t0) * ((i + R()) / b.n), o = b.o(t, R), v = b.v(t, R), vie = b.vie * (0.45 + 0.75 * R());
    let y = 0; for (const h of [appui(o[0], o[2]), 0]) { const th = (v[1] + Math.sqrt(Math.max(0, v[1] * v[1] + 19.6 * Math.max(0, o[1] - h)))) / 9.8; if (h > 0 && appui(o[0] + v[0] * th, o[2] + v[2] * th) >= h - 0.02) { y = h; break; } }
    d.push(...o, ((t % T) + T) % T, ...v, Math.min(vie, T * 0.9), y, b.trainee ?? 0.028, (b.taille ?? 1) * (0.7 + 0.6 * R()), (b.force ?? 1) * (0.5 + 0.8 * R())); }
  return new Float32Array(d);
}
/** Fumées : { t0, t1, n, o, v, vie, r0, r1, monte, frein, col, a }. */
export function fumees(T, bouffees) {
  const R = hasard(911), d = []; for (const b of bouffees) for (let i = 0; i < b.n; i++) { const t = b.t0 + (b.t1 - b.t0) * ((i + R()) / b.n), k = b.a ?? 0.3;
    d.push(...b.o(t, R), ((t % T) + T) % T, ...b.v(t, R), Math.min(b.vie * (0.7 + 0.5 * R()), T * 0.95), b.r0, b.r1 * (0.8 + 0.4 * R()), b.monte ?? 0.25, b.frein ?? 2, ...b.col.map((c) => c * k), R()); }
  return new Float32Array(d);
}
