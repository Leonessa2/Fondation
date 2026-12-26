// L'emblème de la colonie : une petite fleur de lys taillée en arêtes vives, coulée dans le métal de la machine, ton sur ton. Repère local :
// x à droite, y en haut, z vers l'œil. h : hauteur de la fleur. Un seul emblème par scène, très discret.
import { v3 } from './forge.js';
import { M } from './matieres.js';

// chaque branche : une ligne de crête [x, y, demi-largeur], lissée
const COEUR = [[0, 0.02, 0.036], [0, 0.12, 0.052], [0, 0.26, 0.098], [0, 0.39, 0.116], [0, 0.53, 0.086], [0, 0.64, 0.040], [0, 0.72, 0]];
const PETALE = [[0.060, 0.02, 0.024], [0.082, 0.13, 0.036], [0.140, 0.255, 0.054], [0.235, 0.345, 0.066], [0.338, 0.340, 0.064], [0.408, 0.262, 0.054], [0.402, 0.172, 0.040], [0.345, 0.128, 0.026], [0.300, 0.150, 0.012], [0.296, 0.176, 0]];
const QUEUE = [[0, -0.085, 0.030], [0, -0.17, 0.054], [0, -0.26, 0.040], [0, -0.37, 0]];
const PIED = [[0.052, -0.085, 0.022], [0.082, -0.160, 0.036], [0.140, -0.222, 0.038], [0.204, -0.216, 0.030], [0.236, -0.168, 0.016], [0.226, -0.142, 0]];
const LIEN = [[-0.190, -0.034, 0], [-0.165, -0.034, 0.030], [0, -0.034, 0.036], [0.165, -0.034, 0.030], [0.190, -0.034, 0]];
const lisse = (P, n = 4) => { const s = []; for (let i = 0; i < P.length - 1; i++) { const a = P[Math.max(0, i - 1)], b = P[i], c = P[i + 1], d = P[Math.min(P.length - 1, i + 2)]; for (let k = 0; k < n; k++) { const t = k / n; s.push(b.map((_, j) => 0.5 * (2 * b[j] + (c[j] - a[j]) * t + (2 * a[j] - 5 * b[j] + 4 * c[j] - d[j]) * t * t + (3 * b[j] - a[j] - 3 * c[j] + d[j]) * t ** 3))); } } s.push(P[P.length - 1]); return s.map(([x, y, w]) => [x, y, Math.max(0, w)]); };
const miroir = (P) => P.map(([x, y, w]) => [-x, y, w]);
const BRANCHES = [COEUR, PETALE, miroir(PETALE), QUEUE, PIED, miroir(PIED), LIEN].map((p) => lisse(p));

/** Une branche : deux pans qui montent vers la crête, sur un petit chant droit. g : élargissement ; e : relief ; z : assise. */
function branche(F, P, h, e, z, g, chant) {
  const L = [], C = [], D = []; P.forEach((p, i) => { const a = P[Math.max(0, i - 1)], b = P[Math.min(P.length - 1, i + 1)], t = v3.nrm([b[0] - a[0], b[1] - a[1], 0]), n = [-t[1], t[0]], w = (p[2] + g) * h, x = p[0] * h, y = p[1] * h; L.push([x + n[0] * w, y + n[1] * w, z + chant]); D.push([x - n[0] * w, y - n[1] * w, z + chant]); C.push([x, y, z + chant + e * Math.min(w, 0.09 * h)]); });
  const pan = (a, b, c, d) => { const u = v3.cross(v3.sub(c, a), v3.sub(d, b)), l = v3.len(u); if (l < 1e-12) return; let n = v3.mul(u, 1 / l); if (n[2] < -0.001) { n = v3.mul(n, -1); [b, d] = [d, b]; } const s = [a, b, c, d].map((p) => F.sommet(p, n, 0)); F.quad(...s); };
  for (let i = 0; i < P.length - 1; i++) {
    pan(D[i], D[i + 1], C[i + 1], C[i]); pan(C[i], C[i + 1], L[i + 1], L[i]);
    if (chant > 0) for (const [A, s] of [[D, 1], [L, -1]]) { const a = A[i], b = A[i + 1], n = v3.nrm([s * (b[1] - a[1]), -s * (b[0] - a[0]), 0]), q = [a, b, [b[0], b[1], z], [a[0], a[1], z]].map((p) => F.sommet(p, n, 0)); s > 0 ? F.quad(q[0], q[3], q[2], q[1]) : F.quad(q[0], q[1], q[2], q[3]); }
  }
}
/** La fleur seule, taillée. */
export function fleur(F, h, m = M.laiton, { z = 0, e = 0.62, g = 0, chant = 0.022 } = {}) { F.en(m); for (const p of BRANCHES) branche(F, p, h, e, z, g, chant * h); }
/** Coulée dans la masse : la fleur, du métal même de la pièce, cernée d'un fin sillon. Elle ne se voit que par son relief. */
export function coulee(F, p, h, m) { F.dans(p, () => { fleur(F, h, M.noir, { e: 0.02, g: 0.008, chant: 0.003 }); fleur(F, h, m, { z: 0.003, e: 0.55, chant: 0.012 }); }); }
/** Sur une petite plaque boulonnée au mur : `p` : le milieu de la plaque, sur le mur ; `w` : sa demi-largeur. */
export function plaque(F, p, w, m) { F.dans(p, () => { const h = w * 1.22; F.en(m).boite([0, 0, 0.018], [w, h, 0.018], 0.012); for (const a of [-1, 1]) for (const b of [-1, 1]) F.en(M.acier).vis([a * w * 0.80, b * h * 0.84, 0.036], 0.011, 'z'); coulee(F, [0, w * 0.10, 0.037], w * 1.70, M.clair); }); }
