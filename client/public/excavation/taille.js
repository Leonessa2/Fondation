// La roche taillée : un maillage à facettes, dans l'esprit d'un décor low-poly. Chaque face est plane et porte une seule couleur ; la mine est rangée par blocs de 8 × 8 cases, refaits seulement quand on y creuse.
import { L, H, SOL, AXE, ETAGES, PUITS, CALE } from './regles.js';
/** Sous chaque cale, la roche est décaissée d'un tiers de case : le sas y prend place, sans rocher par-dessus. */
const SEUILS = new Set(ETAGES.map((e) => (e.sol + CALE) * 2));
export const TB = 8, OCTETS = 24;
/** Les paliers d'une paroi, de la coupe au fond le plus loin. Toute profondeur de case en fait partie. */
const PALIERS = [0, 0.95, 1.95, 2.9, 4.1, 5.3, 6.45, 8];
const hz = (i, j, k) => { let h = Math.imul(i + 401, 374761393) ^ Math.imul(j + 977, 668265263) ^ Math.imul(k + 31, 1274126177); h = Math.imul(h ^ (h >>> 13), 1103515245); return ((h ^ (h >>> 16)) >>> 0) / 4294967296; };
/** Couleurs à plat, par sorte : trois tons de couche, puis le dessus poussiéreux. 0 tuf, 1 roche, 2 basalte, 3 dalle. */
const TONS = [
  [[0.430, 0.190, 0.088], [0.500, 0.245, 0.120], [0.360, 0.140, 0.072], [0.620, 0.370, 0.205]],
  [[0.205, 0.185, 0.235], [0.255, 0.225, 0.270], [0.160, 0.148, 0.200], [0.390, 0.330, 0.330]],
  [[0.078, 0.105, 0.165], [0.100, 0.135, 0.205], [0.058, 0.078, 0.128], [0.180, 0.215, 0.285]],
  [[0.050, 0.055, 0.078], [0.062, 0.070, 0.096], [0.040, 0.044, 0.064], [0.110, 0.115, 0.145]]];
const couche = (x, y) => { const v = y + 1.5 * Math.sin(x * 0.11 + 1.3) + 0.8 * Math.sin(x * 0.27 + y * 0.05), b = Math.floor(v / 1.9); return Math.floor(hz(b, 7, 3) * 3); };
/** De grandes plaques inclinées : plusieurs triangles voisins restent dans le même plan. */
function plaque(i, j) { const T = 3.1, u = i / T, v = j / T, a = Math.floor(u), b = Math.floor(v); let m = 9, X = 0, Y = 0, A = 0, B = 0; for (let q = -1; q <= 1; q++) for (let p = -1; p <= 1; p++) { const x = a + p + 0.15 + 0.7 * hz(a + p, b + q, 11), y = b + q + 0.15 + 0.7 * hz(a + p, b + q, 12), d = (x - u) ** 2 + (y - v) ** 2; if (d < m) { m = d; X = x; Y = y; A = a + p; B = b + q; } } return (hz(A, B, 13) - 0.62) * 0.62 + (u - X) * (hz(A, B, 14) - 0.5) * 0.55 + (v - Y) * (hz(A, B, 15) - 0.5) * 0.55; }
/** Ce qui ne dépend que de la place ne se calcule qu'une fois. */
const PLA = new Map(), plaqueM = (i, j) => { const c = i * 4096 + j; let v = PLA.get(c); if (v === undefined) PLA.set(c, (v = plaque(i, j))); return v; }, c8 = (x) => { const v = Math.round(Math.sqrt(x) * 255); return v < 0 ? 0 : v > 255 ? 255 : v; }, NK = PALIERS.length, COTE = TB * 2 + 3;
/** Le brouillon, le même d'un bloc à l'autre : rien n'est créé pendant qu'on creuse. */
const LIBRE = COTE * COTE * NK * 4, memoP = new Float64Array(LIBRE + 4 * 96), memoV = new Uint8Array(COTE * COTE * NK); let bro = new ArrayBuffer(6000 * 3 * OCTETS), bF = new Float32Array(bro), bN = new Int8Array(bro), bU = new Uint8Array(bro);
/** Un bloc de roche. prof(x, y) : profondeur du vide, 0 si plein ; sorte(x, y) ; decor : ce qui y a poussé ou y est tombé. Rend les sommets, trois par facette, sans indices. */
let TEINTE = null;
export function tailler(bx, by, prof, sorte, decor = null) {
  memoV.fill(0); let v = 0; const i0 = bx * TB * 2 - 1, j0 = by * TB * 2 - 1, M = memoP;
  /** Le sommet (i, j) de la grille des demi-cases, au palier k : le même pour toutes les facettes qui s'y touchent. */
  const som = (i, j, k) => {
    const c = ((j - j0) * COTE + (i - i0)) * NK + k, o4 = c * 4; if (memoV[c]) return o4; memoV[c] = 1; const z = PALIERS[k], a = (i - 1) >> 1, b = i >> 1, e = (j - 1) >> 1, f = j >> 1, d0 = prof(a, e), d1 = prof(b, e), d2 = prof(a, f), d3 = prof(b, f), pl = (d, y) => (y < SOL ? 1 : z === 0 ? (d === 0 ? 1 : 0) : d < z - 0.01 ? 1 : 0), q0 = pl(d0, e), q1 = pl(d1, e), q2 = pl(d2, f), q3 = pl(d3, f), n = q0 + q1 + q2 + q3, r1 = hz(i, j, k * 3 + 1), r2 = hz(i, j, k * 3 + 2), r3 = hz(i, j, k * 3 + 3), salle = Math.max(d0, d1, d2, d3) > 4 && !(decor?.galerie(a, e) || decor?.galerie(b, e) || decor?.galerie(a, f) || decor?.galerie(b, f)), am = salle ? 0.3 : 1;
    let x = i / 2, y = j / 2, p, o; if (n === 4 || n === 0) { x += (r1 - 0.5) * 0.40 * am; y += (r2 - 0.5) * 0.40 * am; }
    else { const nx = (q1 + q3 - q0 - q2) / 2, ny = (q2 + q3 - q0 - q1) / 2, bas = ny > 0 && nx === 0; x += (r1 - 0.5) * (nx ? 0.26 : 0.36) * am; y += bas ? (r2 - 0.35) * 0.10 * am : (r2 - 0.5) * (ny ? 0.28 : 0.36) * am; if (n === 1) { x += (q1 + q3 ? 1 : -1) * 0.20 * am; y += (q2 + q3 ? 1 : -1) * 0.20 * am; } else if (n === 3) { x += (q0 && q2 ? 1 : -1) * 0.22 * am; y += (q0 && q1 ? 1 : -1) * 0.22 * am; } }
    if (k === 0) { /* un minerai est serti dans un creux de la roche */ const creux = n === 4 && i & 1 && j & 1 && decor?.serti((i - 1) / 2, (j - 1) / 2); p = creux ? plaqueM(i, j) - 0.46 : n === 4 ? plaqueM(i, j) : -(0.16 + 0.42 * r3) * (salle ? 0.6 : 1); o = creux ? 0.45 : n === 4 ? 1 : 0.96; } else { const fond = d0 === z || d1 === z || d2 === z || d3 === z; p = -z + (fond ? (n ? 0.42 * am + (r3 - 0.5) * 0.3 * am : salle ? -0.12 * r3 : (r3 - 0.5) * 0.7) : (r3 - 0.5) * 0.46 * am); const t = Math.min(1, z / 2.9); o = n === 0 ? 0.86 : 0.94 + (0.46 - 0.94) * t; }
    if (SEUILS.has(j) && i >= PUITS[0] * 2 && i <= PUITS[1] * 2 + 2) y = j / 2 + 0.36 + (r2 - 0.5) * 0.06; if (j <= SOL * 2) y = SOL; M[o4] = x - AXE; M[o4 + 1] = SOL - y; M[o4 + 2] = p; M[o4 + 3] = o; return o4;
  };
  const point = (P, nx, ny, nz, r, g, b, h, cx, cy, q) => { const o = v * OCTETS, f = v * 6; bF[f] = M[P]; bF[f + 1] = M[P + 1]; bF[f + 2] = M[P + 2]; bN[o + 12] = nx; bN[o + 13] = ny; bN[o + 14] = nz; bN[o + 15] = M[P + 3] * 127; bU[o + 16] = r; bU[o + 17] = g; bU[o + 18] = b; bU[o + 19] = h; bU[o + 20] = cx; bU[o + 21] = cy; bU[o + 22] = q; bU[o + 23] = 0; v++; };
  /** Une facette. (vx, vy, vz) : vers où elle regarde ; (cx, cy) : la case qu'elle habille ; g : 0 coupe, 1 paroi, 2 fond. */
  const tri = (A, B, C, vx, vy, vz, cx, cy, g, so) => {
    const X0 = M[A], Y0 = M[A + 1], Z0 = M[A + 2], X1 = M[B], Y1 = M[B + 1], Z1 = M[B + 2], X2 = M[C], Y2 = M[C + 1], Z2 = M[C + 2], ax = X1 - X0, ay = Y1 - Y0, az = Z1 - Z0, ex = X2 - X0, ey = Y2 - Y0, ez = Z2 - Z0; let nx = ay * ez - az * ey, ny = az * ex - ax * ez, nz = ax * ey - ay * ex; const l = Math.sqrt(nx * nx + ny * ny + nz * nz); if (l < 1e-6) return; nx /= l; ny /= l; nz /= l; const tourne = nx * vx + ny * vy + nz * vz < 0; if (tourne) { nx = -nx; ny = -ny; nz = -nz; }
    const mx = (tourne ? X0 + X2 + X1 : X0 + X1 + X2) / 3 + AXE, my = SOL - (tourne ? Y0 + Y2 + Y1 : Y0 + Y1 + Y2) / 3, h = hz(Math.round(mx * 9), Math.round(my * 9), Math.round((tourne ? Z0 + Z2 + Z1 : Z0 + Z1 + Z2) * 5)), P = TONS[g === 1 && so === 3 ? 3 : sorte(Math.floor(mx + (hz(Math.round(mx * 2), Math.round(my * 2), 5) - 0.5) * 0.9), Math.floor(my + (hz(Math.round(mx * 2), Math.round(my * 2), 6) - 0.5) * 0.9))], a = TEINTE ?? P[couche(mx, my)], d = TEINTE ? a : P[3], t = Math.max(0, Math.min(1, (ny - 0.35) / 0.5)) * (g === 0 ? 0.5 : 0.75), w = (0.95 + 0.10 * h) * (g === 2 ? 0.86 : 1) * (decor && Z0 < -3.4 && decor.galerie(cx, cy) ? Math.max(0.10, 1 + ((Z0 + Z1 + Z2) / 3 + 3.2) * 0.30) : 1);
    if ((v + 3) * OCTETS > bro.byteLength) { const B2 = new ArrayBuffer(bro.byteLength * 2), U2 = new Uint8Array(B2); U2.set(bU); bro = B2; bU = U2; bN = new Int8Array(B2); bF = new Float32Array(B2); }
    const r = c8((a[0] + (d[0] - a[0]) * t) * w), ve = c8((a[1] + (d[1] - a[1]) * t) * w), b = c8((a[2] + (d[2] - a[2]) * t) * w), gg = decor && g > 0 && Math.min(Z0, Z1, Z2) < -3.6 && decor.galerie(cx, cy) ? 4 : g, H8 = h * 255, X = Math.max(0, Math.min(255, cx + 64)), Yc = Math.min(255, cy); nx *= 127; ny *= 127; nz *= 127; point(A, nx, ny, nz, r, ve, b, H8, X, Yc, gg); point(tourne ? C : B, nx, ny, nz, r, ve, b, H8, X, Yc, gg); point(tourne ? B : C, nx, ny, nz, r, ve, b, H8, X, Yc, gg);
  };
  const quad = (A, B, C, D, h, vx, vy, vz, cx, cy, g, so) => { if (h < 0.5) { tri(A, B, C, vx, vy, vz, cx, cy, g, so); tri(A, C, D, vx, vy, vz, cx, cy, g, so); } else { tri(A, B, D, vx, vy, vz, cx, cy, g, so); tri(B, C, D, vx, vy, vz, cx, cy, g, so); } };
  const rang = (z) => { for (let k = 0; k < NK; k++) if (Math.abs(PALIERS[k] - z) < 0.02) return k; return 3; };
  for (let y = Math.max(SOL, by * TB); y < (by + 1) * TB; y++) for (let x = bx * TB; x < (bx + 1) * TB; x++) {
    const d = prof(x, y), k = rang(d), so = sorte(x, y); for (let q = 0; q < 2; q++) for (let p = 0; p < 2; p++) { const i = x * 2 + p, j = y * 2 + q; quad(som(i, j, k), som(i + 1, j, k), som(i + 1, j + 1, k), som(i, j + 1, k), hz(i, j, 90 + k), 0, 0, 1, x, y, d ? 2 : 0, so); }
    // les parois : entre deux cases de profondeurs différentes, à droite puis dessous
    for (let w = 0; w < 2; w++) { const ex = w ? 0 : 1, ey = w, d2 = prof(x + ex, y + ey); if (d2 === d) continue; const k2 = rang(d2), a = Math.min(k, k2), b = Math.max(k, k2), s = d < d2 ? 1 : -1, cx = d < d2 ? x : x + ex, cy = d < d2 ? y : y + ey, sc = sorte(cx, cy); for (let q = 0; q < 2; q++) { const i = ex ? x * 2 + 2 : x * 2 + q, j = ex ? y * 2 + q : y * 2 + 2, i2 = ex ? i : i + 1, j2 = ex ? j + 1 : j; for (let n = a; n < b; n++) quad(som(i, j, n), som(i2, j2, n), som(i2, j2, n + 1), som(i, j, n + 1), hz(i, j, 60 + n), ex * s, -ey * s, 0, cx, cy, 1, sc); } }
  }
  if (decor) for (let y = Math.max(SOL, by * TB); y < (by + 1) * TB; y++) for (let x = bx * TB; x < (bx + 1) * TB; x++) if (prof(x, y)) decor.pousse(x, y, prof, sorte, outils(x, y));
  TEINTE = null; return { V: new Uint8Array(bro, 0, v * OCTETS), n: v };
  /** De quoi poser une forme taillée dans la case (x, y) : un tube à facettes P = [[x, y, z, rayon, écrasement]] et sa couleur. */
  function outils(cx, cy) {
    return (P, n, { t = null, g = 2, graine = 1, jeu = 0.30, bas = 0.62, fin = 1 } = {}) => {
      TEINTE = t; const N = P.length, U = P.map((p, j) => { const a = P[Math.max(0, j - 1)], b = P[Math.min(N - 1, j + 1)], u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]], l = Math.hypot(...u) || 1; return u.map((v) => v / l); });
      const pose = (k, X, Y, Z, o) => { const q = LIBRE + k * 4; M[q] = X - AXE; M[q + 1] = SOL - Y; M[q + 2] = Z; M[q + 3] = o; return q; };
      for (let j = 0; j < N; j++) { const [X, Y, Z, r, e = 1] = P[j], u = U[j], r1 = Math.abs(u[2]) > 0.8 ? [1, 0, 0] : [0, 0, 1]; let v1 = [u[1] * r1[2] - u[2] * r1[1], u[2] * r1[0] - u[0] * r1[2], u[0] * r1[1] - u[1] * r1[0]]; const l = Math.hypot(...v1); v1 = v1.map((q) => q / l); const w1 = [u[1] * v1[2] - u[2] * v1[1], u[2] * v1[0] - u[0] * v1[2], u[0] * v1[1] - u[1] * v1[0]]; for (let i = 0; i < n; i++) { const a = ((i + (j & 1) * 0.5 + (hz(i + graine, j, 41) - 0.5) * jeu) / n) * Math.PI * 2, q = r * (1 + (hz(i, j + graine, 42) - 0.5) * jeu), c = Math.cos(a) * q, s = Math.sin(a) * q * e; pose(j * n + i, X + v1[0] * c + w1[0] * s, Y + v1[1] * c + w1[1] * s, Z + v1[2] * c + w1[2] * s, bas + (0.96 - bas) * (j / (N - 1))); } }
      const S = (j, i) => LIBRE + (j * n + (i % n)) * 4; for (let j = 0; j < N - 1; j++) for (let i = 0; i < n; i++) { const m = [(P[j][0] + P[j + 1][0]) / 2 - AXE, SOL - (P[j][1] + P[j + 1][1]) / 2, (P[j][2] + P[j + 1][2]) / 2], k = i + (j & 1), f = (A, B, C) => tri(A, B, C, (M[A] + M[B] + M[C]) / 3 - m[0], (M[A + 1] + M[B + 1] + M[C + 1]) / 3 - m[1], (M[A + 2] + M[B + 2] + M[C + 2]) / 3 - m[2], cx, cy, g, sorte(cx, cy)); f(S(j, i), S(j, i + 1), S(j + 1, k)); f(S(j + 1, k), S(j + 1, k + 1), S(j, i + 1)); }
      if (fin) { const [X, Y, Z, r] = P[N - 1], u = U[N - 1], c = pose(N * n, X + u[0] * r * 0.4, Y + u[1] * r * 0.4, Z + u[2] * r * 0.4, 0.96); for (let i = 0; i < n; i++) tri(S(N - 1, i), S(N - 1, i + 1), c, u[0], -u[1], u[2], cx, cy, g, sorte(cx, cy)); } TEINTE = null;
    };
  }
}
