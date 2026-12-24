// La sculpture des bêtes : des peaux tendues sur des corps, des membres le long d'une courbe, des plaques qui épousent ce qu'elles couvrent, des pierres.
// Tout est à facettes. Chaque point porte trois valeurs peintes : l'usure de l'arête, la teinte (de l'attache au bout), l'ombre propre.
import { sub, add, cross, nrm } from './cine-atelier.js';
import { PI, cl, mel, h1 } from './gestes.js';
const oct = (v) => (v <= 0 ? 0 : Math.max(2, Math.min(255, Math.round(v * 255))));
/** Un point peint. use, teinte, ombre : de 0 à 1. */
const som = (m, p, mat, use = 0, teinte = 0, ombre = 1) => { const q = m.m ? m.m(p) : p, o = m.os, h = m.haut; m.os = Math.round(cl(teinte, 0, 1) * 255); m.haut = -cl(ombre, 0.01, 1); m.sommet(q[0], q[1], q[2], 0, 1, 0, mat, oct(use)); m.os = o; m.haut = h; return m.n - 1; };
/** Une courbe douce qui passe par tous ses points, quel que soit leur nombre de valeurs. */
export const courbe = (S) => { const n = S.length - 1; return (u) => { u = cl(u, 0, n); const i = Math.min(n - 1, Math.floor(u)), k = u - i, b = S[i], c = S[i + 1], a = S[i - 1] ?? b, d = S[i + 2] ?? c; return b.map((q, j) => 0.5 * (2 * q + (c[j] - a[j]) * k + (2 * a[j] - 5 * q + 4 * c[j] - d[j]) * k * k + (3 * q - a[j] - 3 * c[j] + d[j]) * k * k * k)); }; };
/** Un corps : ses anneaux [x, y, haut, bas, demi-largeur, carrure, z]. Rend le point de sa peau : u le long, a autour (π/2 : le dessus). */
export const corps = (S) => { const C = courbe(S.map((s) => [s[0], s[1], s[2], s[3], s[4], s[5] ?? 2, s[6] ?? 0])), p = (v, e) => Math.sign(v) * Math.pow(Math.abs(v), 2 / e); const F = (u, a, d = 0) => { const [x, y, h, b, w, e, z] = C(u), s = p(Math.sin(a), e), c = p(Math.cos(a), e), q = [x, y + s * (s > 0 ? h : b), z + c * w]; if (!d) return q; const n = F.normale(u, a); return add(q, n, d); }; F.normale = (u, a) => { const t = sub(F(u + 0.04, a), F(u - 0.04, a)), r = sub(F(u, a + 0.04), F(u, a - 0.04)), n = nrm(cross(r, t)), [, y] = C(u), q = F(u, a), o = C(u); return n[1] * (q[1] - y) + n[2] * (q[2] - o[6]) < 0 ? n.map((v) => -v) : n; }; F.n = S.length - 1; return F; };
/** Relie des rangs de points déjà posés : un demi-pas de décalage d'un rang à l'autre, comme un vrai maillage sculpté. */
const coudre = (m, R, n, boucle) => { for (let j = 0; j < R.length - 1; j++) for (let i = 0; i < (boucle ? n : n - 1); i++) { const k = (i + 1) % n, A = R[j], B = R[j + 1]; if (boucle && j & 1) { m.tri(A[i], B[k], B[i]); m.tri(A[i], A[k], B[k]); } else { m.tri(A[i], A[k], B[i]); m.tri(A[k], B[k], B[i]); } } };
const bouche = (m, L, p, mat, t, o) => { const c = som(m, p, mat, 0, t, o); L.forEach((q, i) => m.tri(q, L[(i + 1) % L.length], c)); };
/** Une peau sur un corps. relief(u, a) : une bosse, vers le dehors ; peint(u, a) : [usure, teinte, ombre]. */
export function chair(m, F, [u0, u1, nu], na, mat, { relief, peint, bouts = [1, 1], jeu = 0.10, g = 1 } = {}) {
  const R = []; for (let j = 0; j <= nu; j++) { const L = []; for (let i = 0; i < na; i++) { const b = j > 0 && j < nu ? jeu : 0, u = mel(u0, u1, (j + (h1(i + j * 31, g) - 0.5) * b * 2) / nu), a = ((i + (j & 1 ? 0.5 : 0) + (h1(i + j * 17, g + 3) - 0.5) * jeu * 2) / na) * PI * 2, d = relief ? relief(u, a) : 0, [us, t, o] = peint ? peint(u, a) : [0, 0, 1]; L.push(som(m, F(u, a, d), mat, us, t, o)); } R.push(L); }
  coudre(m, R, na, true); [[0, u0], [nu, u1]].forEach(([j, u], k) => { if (!bouts[k]) return; const c = [0, 1, 2, 3].map((i) => F(u, (i * PI) / 2)).reduce((s, p) => add(s, p, 0.25), [0, 0, 0]), [, t, o] = peint ? peint(u, PI / 2) : [0, 0, 1]; bouche(m, R[j], c, mat, t, o); });
}
/** Un membre le long d'une courbe. P : [x, y, z, rayon, rayon de côté] ; il s'affine jusqu'au dernier point. plat : vers où regarde le petit rayon. */
export function membre(m, P, na, mat, { ns = 3, haut = [0, 1, 0], peint, relief, bout = 1, jeu = 0.06, g = 5 } = {}) {
  const C = courbe(P.map((p) => [p[0], p[1], p[2], p[3], p[4] ?? p[3]])), N = (P.length - 1) * ns, R = []; let h = nrm(haut); for (let j = 0; j <= N; j++) {
    const u = j / ns, p = C(u), t = nrm(sub(C(Math.min(P.length - 1, u + 0.05)), C(Math.max(0, u - 0.05)))), w = nrm(cross(t, h)); h = nrm(cross(w, t)); const L = [], v = j / N;
    for (let i = 0; i < na; i++) { const a = ((i + (j & 1 ? 0.5 : 0) + (h1(i + j * 13, g) - 0.5) * jeu * 2) / na) * PI * 2, k = 1 + (relief ? relief(v, a) : 0), [us, te, o] = peint ? peint(v, a) : [0, v, 1]; L.push(som(m, add(add(p, h, Math.sin(a) * Math.max(0.002, p[3]) * k), w, Math.cos(a) * Math.max(0.002, p[4]) * k), mat, us, te, o)); } R.push(L);
  }
  coudre(m, R, na, true); const [, t0, o0] = peint ? peint(0, 0) : [0, 0, 1]; bouche(m, R[0], P[0], mat, t0, o0); if (bout) { const [, t1, o1] = peint ? peint(1, 0) : [0, 1, 1]; bouche(m, R[N], P[P.length - 1], mat, t1, o1); }
}
/** Une corne ou une griffe : épaisse à la base, en pointe au bout. */
export const griffe = (m, P, r, { na = 5, ns = 2, mat = 3, plat = 1, e = 0.85, haut } = {}) => membre(m, P.map((p, i) => { const k = Math.pow(1 - i / (P.length - 1), e); return [...p, r * k + 0.002, r * k * plat + 0.002]; }), na, mat, { ns, haut, peint: (v) => [0, v, mel(0.55, 1, cl(v * 3, 0, 1))], bout: 0 });
/** Une plaque de cuirasse, posée sur un corps : elle part de l'avant, se relève vers l'arrière, et finit en pointe. */
export function plaque(m, F, { u: [u0, u1], a: [a0, a1], nu = 3, na = 4, lev = [0.010, 0.045], e = 0.035, pointe = 0.25, arete = 0, serre = 0.12, mat = 1, t = [0, 1], bosse = 0, g = 1 }) {
  const R = [], n = na + 1, pt = (j, i, d) => { const v = j / nu, s = i / na, q = 1 - Math.abs(2 * s - 1), am = (a0 + a1) / 2, a = am + (mel(a0, a1, s) - am) * (1 - serre * v * v) + (i > 0 && i < na && j > 0 && j < nu ? (h1(i * 7 + j * 3, g) - 0.5) * 0.16 * (a1 - a0) / na : 0), u = mel(u1, u0, v) - pointe * v * v * Math.pow(q, 0.8) + (j > 0 && j < nu ? (h1(i * 5 + j * 11, g + 1) - 0.5) * 0.2 * (u1 - u0) / nu : 0); return F(u, a, mel(lev[0], lev[1], v * v) + arete * q * (0.35 + 0.65 * v) + bosse * Math.sin(v * PI) * Math.sin(s * PI) + d); };
  for (let j = 0; j <= nu; j++) { const L = []; for (let i = 0; i < n; i++) { const bord = i === 0 || i === na || j === nu; L.push(som(m, pt(j, i, bord ? -e * 0.18 : 0), mat, bord ? 1 : i === na / 2 && arete > 0.012 ? 0.45 : 0, mel(t[0], t[1], j / nu), mel(0.42, 1, cl((j / nu) * 1.7, 0, 1)))); } R.push(L); } coudre(m, R, n, false);
  // le tour : la tranche de la plaque, de l'avant gauche à l'avant droit
  const B = []; for (let j = 0; j <= nu; j++) B.push([j, 0]); for (let i = 1; i <= na; i++) B.push([nu, i]); for (let j = nu - 1; j >= 0; j--) B.push([j, na]); let av = null;
  for (const [j, i] of B) { const c = [som(m, pt(j, i, -e * 0.18), mat, 0.5, 1, 0.8), som(m, pt(j, i, -e), mat, 0, 0.3, 0.45)]; if (av) { m.tri(av[0], c[0], c[1]); m.tri(av[0], c[1], av[1]); } av = c; }
}
/** Une pierre : de larges facettes, jamais ronde. */
export function roc(m, c, [rx, ry, rz], g, mat = 7, { teinte = 0, tour = 0, dalle = 0, veine = 0 } = {}) {
  const R = [], n = 6, J = 4, C = Math.cos(tour), S = Math.sin(tour), P = (x, y, z) => [c[0] + x * C - y * S, c[1] + x * S + y * C, c[2] + z]; for (let j = 0; j <= J; j++) { const b = -PI / 2 + ((j + 0.35) / (J + 0.7)) * PI, L = []; for (let i = 0; i < n; i++) { const a = ((i + (j & 1 ? 0.5 : 0) + (h1(i + j * 9, g) - 0.5) * 0.5) / n) * PI * 2, k = 0.82 + 0.34 * h1(i * 3 + j * 5, g + 2), r = Math.pow(Math.cos(b), dalle ? 0.30 : 0.62) * k, y = Math.sign(Math.sin(b)) * Math.pow(Math.abs(Math.sin(b)), 0.8) * (0.9 + 0.2 * h1(i + j, g + 4)); L.push(som(m, P(Math.cos(a) * r * rx, y * ry, Math.sin(a) * r * rz), mat, j === J || j === J - 1 ? 0.25 * h1(i, g + 6) : 0, veine && j === veine ? 0.5 : teinte, mel(0.45, 1, j / J))); } R.push(L); }
  coudre(m, R, n, true); bouche(m, R[J], P(0, ry * 1.02, 0), mat, teinte, 1); bouche(m, R[0], P(0, -ry, 0), mat, teinte, 0.4);
}
/** Un œil : une bille à facettes, sertie. */
export const oeil = (m, [x, y, z], r, mat = 5) => { const R = []; for (let j = 0; j <= 3; j++) { const b = -PI / 2 + ((j + 0.5) / 4) * PI, L = []; for (let i = 0; i < 6; i++) { const a = ((i + (j & 1 ? 0.5 : 0)) / 6) * PI * 2; L.push(som(m, [x + Math.cos(a) * Math.cos(b) * r, y + Math.sin(b) * r, z + Math.sin(a) * Math.cos(b) * r], mat, 0, j / 3, 1)); } R.push(L); } coudre(m, R, 6, true); bouche(m, R[3], [x, y + r, z], mat, 1, 1); bouche(m, R[0], [x, y - r, z], mat, 0, 1); };
