// D1719 (Preda : « il y a des lasers qui traversent des murs, c'est pas réaliste ») : la matière d'un ouvrage. Une carte de la hauteur de ses toits,
// lue sur les triangles de son modèle ; un tir la suit pas à pas et s'arrête au premier mur, ou à la membrane du bouclier s'il vient du dehors.
import { dedans, situe } from './cinema-bouclier.js';
const NB = 192, DEMI = 1.62, CASE = (2 * DEMI) / NB, VIDE = -9, CARTES = new Map();
/** La hauteur des toits d'un modèle, dans sa propre échelle. Ce qui est mince comme un mât ou un câble n'y est pas : un tir passe à côté. */
export function matiere(nom, mo, bulle) {
  let T = CARTES.get(nom); if (T) return T; const { V, I } = mo.src, P = V.buffer ? new Int16Array(V.buffer, V.byteOffset, V.byteLength >> 1) : new Int16Array(V), f = mo.dem / 32767, [mx, my, mz] = mo.mil, B = new Float32Array(NB * NB).fill(VIDE);
  for (let t = 0; t < I.length; t += 3) { const a = I[t] * 10, b = I[t + 1] * 10, c = I[t + 2] * 10, x = P[a] * f + mx, y = P[a + 1] * f + my, z = P[a + 2] * f + mz, bx = P[b] * f + mx - x, by = P[b + 1] * f + my - y, bz = P[b + 2] * f + mz - z, cx = P[c] * f + mx - x, cy = P[c + 1] * f + my - y, cz = P[c + 2] * f + mz - z;
    const n = Math.min(300, Math.ceil(Math.sqrt(Math.max(bx * bx + bz * bz, cx * cx + cz * cz, (bx - cx) ** 2 + (bz - cz) ** 2)) / (CASE * .7)) || 1); for (let i = 0; i <= n; i++) for (let j = 0; j <= n - i; j++) { const u = i / n, v = j / n, q = ((x + bx * u + cx * v + DEMI) / CASE) | 0, w = ((z + bz * u + cz * v + DEMI) / CASE) | 0, h = y + by * u + cy * v; if (q >= 0 && w >= 0 && q < NB && w < NB && B[w * NB + q] < h) B[w * NB + q] = h; } }
  const E = new Float32Array(NB * NB).fill(VIDE); T = new Float32Array(NB * NB).fill(VIDE); for (let j = 0; j < NB - 1; j++) for (let i = 0; i < NB - 1; i++) { const k = j * NB + i; E[k] = Math.min(B[k], B[k + 1], B[k + NB], B[k + NB + 1]); } // d'abord rogner d'une case, puis rendre : le mince disparaît, le reste garde sa taille
  for (let j = 1; j < NB; j++) for (let i = 1; i < NB; i++) { const k = j * NB + i; T[k] = Math.max(E[k], E[k - 1], E[k - NB], E[k - NB - 1]); }
  if (bulle) for (let j = 0; j < NB; j++) for (let i = 0; i < NB; i++) { const x = (i + .5) * CASE - DEMI, z = (j + .5) * CASE - DEMI, q = bulle.r * bulle.r - x * x - z * z; if (q > 0) T[j * NB + i] = Math.max(T[j * NB + i], bulle.y + Math.sqrt(q)); } // la bulle de verre de la colonie, tendue entre des arêtes trop minces pour compter
  CARTES.set(nom, T); return T;
}
/** La hauteur d'un toit au-dessus d'un point du champ de bataille, sans les mâts. */
export function hautDe(T, s, x, z) { const c = Math.cos(s.a), n = Math.sin(s.a), X = (x - s.x) / s.k, Z = (z - s.z) / s.k, i = ((X * c - Z * n + DEMI) / CASE) | 0, j = ((X * n + Z * c + DEMI) / CASE) | 0; return i < 0 || j < 0 || i >= NB || j >= NB ? -99 : s.y + T[j * NB + i] * s.k; }
/** L'obstacle entre deux points du champ de bataille, ou rien. s : l'ouvrage ; T : sa carte ; dome : le tir vient d'en face, la membrane l'arrête ;
 *  sol : la hauteur du terrain ; arc : la flèche d'un tir en cloche ; tot : la part du trajet où l'on ne regarde pas (la bouche du canon). */
export function obstacle(a, b, { s, T, dome, sol, arc = 0, garde = .30, breche, vise }) {
  const X = b[0] - a[0], Y = b[1] - a[1], Z = b[2] - a[2], L = Math.hypot(X, Y, Z) || 1e-3, P = (u) => [a[0] + X * u, a[1] + Y * u + (arc ? Math.sin(u * Math.PI) * arc : 0), a[2] + Z * u], c = s ? Math.cos(s.a) : 1, n = s ? Math.sin(s.a) : 0;
  const mur = (p) => { if (!T || p[1] > s.y + s.k * 2.2) return 0; const x = (p[0] - s.x) / s.k, z = (p[2] - s.z) / s.k, lx = x * c - z * n, lz = x * n + z * c, i = ((lx + DEMI) / CASE) | 0, j = ((lz + DEMI) / CASE) | 0; if (lx < -DEMI || lz < -DEMI || i >= NB || j >= NB || (breche && lz > .25 && lz < .75)) return 0; return p[1] < s.y + (T[j * NB + i] + (arc ? .034 : vise ? .012 : -.006)) * s.k; }; // D1725 : un obus en cloche compte le parapet, trop mince pour la carte ; D1736 : un tir qui vise l'ouvrage s'arrête à la première marche qu'il racle
  const D = (p) => dedans((p[0] - s.x) / s.bouclier, (p[1] - s.y + .1) / s.bouclier, (p[2] - s.z) / s.bouclier, s.forme), champ = dome && s && !D(a);
  const quoi = (p, u, s3 = 1) => (champ && D(p) ? 'dome' : u * L > garde && mur(p) ? 'mur' : s3 && sol && u * L > 1.2 && (1 - u) * L > .9 && sol(p[0], p[2]) > p[1] + .06 ? 'sol' : null), N = Math.ceil(L / .12);
  for (let k = 1; k <= N; k++) { const q = quoi(P(k / N), k / N, k % 3 === 0); if (!q) continue; let g = (k - (q === 'sol' ? 3 : 1)) / N, h = k / N; for (let i = 0; i < 5; i++) { const m = (g + h) / 2; if (quoi(P(m), m) === q) h = m; else g = m; } const p = P(g); return { p, u: g, q, n: q === 'dome' ? situe((p[0] - s.x) / s.bouclier, (p[1] - s.y + .1) / s.bouclier, (p[2] - s.z) / s.bouclier, s.forme)[1] : null }; }
  return null;
}
