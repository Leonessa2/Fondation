// La roche de Teide : cailloux et blocs à facettes, les mêmes à l'Excavation (qui les abat) et à la Raffinerie (qui les broie).
import { v3 } from './forge.js';
import { hasard } from './gestes.js';

const affiner = ({ S, Q }) => { const m = new Map(), T = [...S], R = [], mil = (a, b) => { const k = a < b ? a * 9999 + b : b * 9999 + a; if (!m.has(k)) { m.set(k, T.length); T.push(v3.nrm(v3.add(T[a], T[b]))); } return m.get(k); }; for (const [a, b, c] of Q) { const x = mil(a, b), y = mil(b, c), z = mil(c, a); R.push([a, x, z], [b, y, x], [c, z, y], [x, y, z]); } return { S: T, Q: R }; };
const ICO = (() => {
  const p = (1 + Math.sqrt(5)) / 2, S = [[-1, p, 0], [1, p, 0], [-1, -p, 0], [1, -p, 0], [0, -1, p], [0, 1, p], [0, -1, -p], [0, 1, -p], [p, 0, -1], [p, 0, 1], [-p, 0, -1], [-p, 0, 1]].map(v3.nrm);
  return affiner({ S, Q: [[0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8], [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1]] });
})();
const ICO2 = affiner(ICO);
const facettes = (G, P, Q) => { for (const [a, b, c] of Q) { const n = v3.nrm(v3.cross(v3.sub(P[b], P[a]), v3.sub(P[c], P[a]))); G.tri(G.sommet(P[a], n, 0), G.sommet(P[b], n, 0), G.sommet(P[c], n, 0)); } return G; };

/** Un caillou à facettes : rayon, graine, aplatissement. */
export function roche(G, r, graine, plat = [1, 0.8, 0.9]) {
  const q = hasard(graine * 7 + 13), coupes = Array.from({ length: 7 }, () => [v3.nrm([q() - 0.5, q() - 0.5, q() - 0.5]), 0.66 + 0.24 * q()]);
  const P = ICO.S.map((s) => { let k = 1; for (const [n, d] of coupes) { const u = v3.dot(s, n); if (u > 0.05) k = Math.min(k, d / u); } k *= 0.95 + 0.10 * q(); return [s[0] * k * r * plat[0], s[1] * k * r * plat[1], s[2] * k * r * plat[2]]; });
  return facettes(G, P, ICO.Q);
}
/** Un bloc taillé par des plans [normale, distance au centre] : ceux de ses voisins, et des éclats partis. Rend ses points. */
export function bloc(G, plans, graine, ech = [1, 1, 1], brut = 0.05) {
  const q = hasard(graine * 11 + 5), P = ICO2.S.map((s0) => { const s = v3.nrm([s0[0] * ech[0], s0[1] * ech[1], s0[2] * ech[2]]); let k = 9; for (const [n, d] of plans) { const u = v3.dot(s, n); if (u > 0.02) k = Math.min(k, d / u); } return v3.mul(s, k * (1 - brut * q())); });
  facettes(G, P, ICO2.Q); return P;
}
