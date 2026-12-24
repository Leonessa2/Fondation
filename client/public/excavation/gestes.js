// Les outils de pose : matrices de trois lignes de quatre, rotations, et un membre à deux os.
import { norme, croix } from './moteur.js';
export const PI = Math.PI, cl = (v, a, b) => Math.max(a, Math.min(b, v)), mel = (a, b, t) => a + (b - a) * t, lis = (a, b, x) => { const t = cl((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); }, h1 = (i, k = 0) => { const v = Math.sin(i * 127.1 + k * 311.7 + 7.3) * 43758.5453; return v - Math.floor(v); };
export const pose = (x, y, z, ax = 0, ay = 0, az = 0, s = 1) => { const a = Math.cos(ay), b = Math.sin(ay), c = Math.cos(az), d = Math.sin(az), e = Math.cos(ax), f = Math.sin(ax); return [a * c * s, (-a * d * e + b * f) * s, (a * d * f + b * e) * s, x, d * s, c * e * s, -c * f * s, y, -b * c * s, (b * d * e + a * f) * s, (-b * d * f + a * e) * s, z]; };
export const base = (u, v, w, p, s = 1) => [u[0] * s, v[0] * s, w[0] * s, p[0], u[1] * s, v[1] * s, w[1] * s, p[1], u[2] * s, v[2] * s, w[2] * s, p[2]];
export const fois = (A, B) => { const o = new Array(12); for (let i = 0; i < 3; i++) for (let j = 0; j < 4; j++) o[i * 4 + j] = A[i * 4] * B[j] + A[i * 4 + 1] * B[4 + j] + A[i * 4 + 2] * B[8 + j] + (j === 3 ? A[i * 4 + 3] : 0); return o; }, point = (A, p) => [0, 1, 2].map((i) => A[i * 4] * p[0] + A[i * 4 + 1] * p[1] + A[i * 4 + 2] * p[2] + A[i * 4 + 3]);
/** Une échelle par axe, avant la pose. */
export const etire = (A, x, y, z) => A.map((v, i) => (i % 4 === 0 ? v * x : i % 4 === 1 ? v * y : i % 4 === 2 ? v * z : v));
export const quat = (x, y, z, a) => { const s = Math.sin(a / 2); return [x * s, y * s, z * s, Math.cos(a / 2)]; }, qm = (a, b) => [a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1], a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0], a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3], a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2]];
export const moins = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]], plus = (a, b, k = 1) => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k], dist = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]), vers = (a, b, k) => a.map((v, i) => v + (b[i] - v) * k);
/** Où plie un membre de S à T, os de longueurs a et b ; il plie vers `pole`. */
export function coude(S, T, a, b, pole) { const v = moins(T, S), l = Math.hypot(...v) || 1e-4, D = cl(l, Math.abs(a - b) + 1e-3, a + b - 1e-3), e = v.map((q) => q / l), c = (a * a + D * D - b * b) / (2 * a * D), s = Math.sqrt(Math.max(0, 1 - c * c)), k = pole[0] * e[0] + pole[1] * e[1] + pole[2] * e[2], p = norme([pole[0] - e[0] * k, pole[1] - e[1] * k, pole[2] - e[2] * k]); return [0, 1, 2].map((i) => S[i] + e[i] * a * c + p[i] * a * s); }
/** Un rail : K = [[heure, …valeurs]], des passages que l'on relie sans jamais changer brusquement de vitesse. */
export function rail(K, t) {
  const n = K.length - 1; let i = 0; while (i < n - 1 && t > K[i + 1][0]) i++; const A = K[i], B = K[i + 1], h = B[0] - A[0], u = cl((t - A[0]) / h, 0, 1), u2 = u * u, u3 = u2 * u, a = K[i - 1], b = K[i + 2];
  return A.slice(1).map((p, k) => { const q = B[k + 1], d = (q - p) / h, da = a ? (p - a[k + 1]) / (A[0] - a[0]) : d, db = b ? (b[k + 1] - q) / (b[0] - B[0]) : d, pente = (v, w, l, m) => (v * m + w * l) / (l + m), s = a ? pente(da, d, A[0] - a[0], h) : d, e = b ? pente(d, db, h, b[0] - B[0]) : d; return (2 * u3 - 3 * u2 + 1) * p + (u3 - 2 * u2 + u) * h * s + (3 * u2 - 2 * u3) * q + (u3 - u2) * h * e; });
}
/** Un ressort : o = [valeur, élan] rejoint `but` à f battements par seconde ; z sous 1, il dépasse et revient. Toujours stable. */
export function ressort(o, but, f, z, dt) { const w = 2 * PI * f, a = 1 + 2 * dt * z * w, b = dt * w * w, q = 1 / (a + dt * b), x = o[0], v = o[1]; o[0] = (a * x + dt * v + dt * b * but) * q; o[1] = (v + b * (but - x)) * q; return o[0]; }
/** Un os de A vers B : x le long de l'os, y au plus près de `haut`. */
export function os(A, B, s, haut = [0, 1, 0.001]) { const u = norme(moins(B, A)); let w = croix(u, haut); if (Math.hypot(...w) < 0.03) w = croix(u, [0.6, 0.2, 0.77]); w = norme(w); return base(u, croix(w, u), w, A, s); }
