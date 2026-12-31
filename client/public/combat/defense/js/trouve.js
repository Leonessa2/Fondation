// D'où viennent les pièges : une épave à fouiller et trois offres de la boutique à chaque attaque ; seul un Worker les fabrique. Personne ne les a tous.
import { ANNEAU, BASE, NB, cel, enGen, mil, montable, voisine } from './terrain.js'; import { PRIX, valeur } from './chantier.js';
export const OFFRES = 3, prixTX = (k) => Math.round(valeur(k) * .8) * 10;
const de = (g) => () => { g = (g + 0x6d2b79f5) | 0; let t = Math.imul(g ^ (g >>> 15), 1 | g); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; }, tire = (r, L) => L.splice((r() * L.length) | 0, 1)[0];
/** Plus les attaques avancent, plus on trouve des pièges d'une génération supérieure. */
const mieux = (r, k, n) => { const v = r(); return !montable(k) ? k : enGen(k, n > 3 && v < .12 ? 3 : v < .20 + n * .05 ? 2 : 1); };
const libre = (Q, c) => !Q.d[c] && Q.b[c] === 0, bord = (c) => ANNEAU[c] === 2;
/** Le chemin à l'air libre entre une tuile et l'anneau de la colonie, sans traverser ni tranchée ni rocher : des points, ou rien. */
export function dehors(Q, c) { const D = new Map([[c, -1]]), F = [c]; for (let i = 0; i < F.length; i++) { const q = F[i]; if (bord(q)) { const L = []; for (let p = q; p >= 0; p = D.get(p)) L.push(mil(p)); return L; } for (let k = 0; k < 6; k++) { const v = voisine(q, k); if (v >= 0 && !D.has(v) && ANNEAU[v] <= ANNEAU[c] + 2 && (bord(v) || libre(Q, v) || (!Q.d[v] && Q.b[v] === 5))) { D.set(v, q); F.push(v); } } } return null; }
/** Ce que l'attaque n apporte : une épave quelque part autour, et ce que la boutique propose. */
export function trouvailles(Q, C, n, partie = 0) {
  const r = de(n * 7919 + partie * 104729 + 41), K = Object.keys(PRIX), X = []; for (let c = 0; c < NB; c++) if (ANNEAU[c] >= 4 && ANNEAU[c] <= 5 && libre(Q, c) && [0, 1, 2, 3, 4, 5].every((k) => { const v = voisine(c, k); return v >= 0 && libre(Q, v); })) X.push(c);
  C.tour = n; C.of = Array.from({ length: OFFRES }, () => tire(r, K)).map((k) => mieux(r, k, n)); C.ep = null; while (X.length) { const c = tire(r, X), L = dehors(Q, c); if (L) { C.ep = { c, k: n ? mieux(r, Object.keys(PRIX)[(r() * 18) | 0], n) : Object.keys(PRIX)[(r() * 18) | 0], m: ['char', 'fox', 'ravageur'][(r() * 3) | 0], a: r() * 6.28 }; break; } } return C;
}
export const recoit = (C, k) => { C.pi = { ...C.pi, [k]: (C.pi[k] || 0) + 1 }; };
