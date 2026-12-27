// Quai : le port spatial de la colonie, au couchant, dans son enceinte. Un cargo géant descend par-dessus la muraille, bascule ses propulseurs, se pose dans son souffle ;
// sa proue s'abat et devient rampe : les conteneurs roulent hors de la soute, un bras mécanique les saisit et les pose sur un pont élévateur qui descend sous la colonie, pendant qu'un second
// bras charge ceux qu'un autre pont a montés. Puis la proue se referme et il repart. Quatre aires rondes de tailles et de hauteurs différentes, chacune à son rythme.
// Cycle de 36 s. C'est la première scène en vraie perspective (`recul`) : ce qui est loin est petit, l'horizon est à sa place, au-dessus de la muraille du fond.
import { Forge, mat, v3 } from './forge.js';
import { peindreSol } from './hall.js';
import { cl, doux, etincelles, fumees, hasard, mix, ph, souple } from './gestes.js';
import { coulee } from './embleme.js';
import { M as M0, MATIERES } from './matieres.js';
import { deplier } from './plis.js';
import { TOURELLE } from './tourelle.js';

// le port travaille dehors depuis des années : ses peintures ont leur propre usure (motif 29), et les pièces mobiles la leur. [usure, taille des plaques]
const M = { ...M0 }, TABLE = { B: MATIERES.B.slice(), P: MATIERES.P.slice() }, use = (i, u, k) => { TABLE.P[i * 4 + 1] = u; TABLE.P[i * 4 + 2] = 29; TABLE.P[i * 4 + 3] = k; };
for (const [n, u, k] of [['nuit', 0.80, 1], ['blindage', 0.85, 1], ['ambre', 0.90, 1.5], ['clair', 0.85, 1.4], ['rouille', 0.9, 1.6], ['coque', 0.50, 0.8]]) use(M0[n], u, k);
const T = 36, TAU = 2 * Math.PI, I = mat.pos(0, 0, 0), HORS = mat.mul(mat.pos(0, -60, 0), mat.ech(0, 0, 0));
const amorti = (t, t0, f, a) => (t < t0 ? 0 : Math.exp(-(t - t0) * f) * Math.sin((t - t0) * a)), tour = (t, m) => ((t % m) + m) % m;
/** L'œil : hauteur du regard, côté ; le paysage est peint avec le même (outils/decor.html). */
export const VUE = [0.0505, 0], CIBLE = [5.4, 2.38, 0], ECH = 0.0191, RECUL = 20;
// la place de la fleur de lys, le long du rempart
const PLYS = 16.2;
// les temps d'une aire
const POSE = 7.4, OUVRE = [8.0, 9.9], FERME = [24.1, 25.7], PART = 26.0, LOIN = 34.6;
// le cargo, à l'échelle 1 : soute (demi-largeur, hauteur, demi-longueur), plancher, flancs, toit, proue
const WI = 1.22, HI = 1.62, ZS = 3.6, YP = 0.62, ZN = ZS + 0.55, LP = 1.92;
/** Les aires : place, rayon, cap, échelle du cargo, décalage, d'où il vient et où il repart (direction au loin), nombre de conteneurs par sens, leur échelle, taille des bras, et de quel côté de la proue (-1 à sa droite) ils sortent, puis entrent. */
const LB = 2.3, HB = 0.86, HP = 0.34, PRISE = 11.4, BAT = 4.2, LACHE = 2.0; // le bras : longueur de ses deux membres, hauteurs de l'épaule et du poignet ; première prise, battement, temps jusqu'à la pose
const AIRES = [
  { o: [3.4, 1.4, -8.6], R: 9, a: 0.55, k: 1.3, dt: 0, vient: [11, 16, -170], va: [14, 18, -160], n: 3, kc: 1.7, kb: 1.32, cotes: [1, -1] },
  { o: [17.5, 2.4, -25], R: 4.43, a: -1.0, k: 0.64, dt: 13, vient: [40, 18, -150], va: [70, 28, -120], n: 3, kc: 0.98, kb: 0.66, cotes: [1] },
  { o: [13, 3.4, -40], R: 3.6, a: -1.3, k: 0.52, dt: 25, vient: [-4, 24, -140], va: [-20, 24, -140], n: 3, kc: 0.82, kb: 0.54, cotes: [1] },
  { o: [21.6, 0.95, -8.6], R: 4.15, a: -0.9, k: 0.60, dt: 21.5, vient: [24, 16, -110], va: [50, 24, -100], n: 3, kc: 0.92, kb: 0.62, cotes: [1] },
].map((q) => ({ ...q, P: mat.mul(mat.pos(...q.o), mat.ry(q.a)), rec: 0.92 * q.k, m: q.k / 1.3, hc: 0.54 * q.kc, pas: 1.16 * q.kc + 0.12, S0: [1.03 * q.kc + 0.06, 0.60 * q.kc + 0.05], rl: q.R + 0.10 + 0.60 * q.kc }));
const TOUR = [-1.12, -3.20], LR = 1.95; // la rampe courbe de la grande aire : du pied au sommet (angle depuis la proue), largeur

// l'enceinte : le rempart de gauche file vers le fond, le mur du fond ferme le port sous l'horizon, le troisième revient vers nous ; x le long du mur, z vers le port
const pan = (A, B) => { const l = Math.hypot(B[0] - A[0], B[1] - A[1]), X = [(B[0] - A[0]) / l, 0, (B[1] - A[1]) / l]; return { l, M: mat.base(X, [0, 1, 0], v3.cross(X, [0, 1, 0]), [A[0], 0, A[1]]) }; };
const MB = [-5, -34], COIN = [46, -64], P1 = pan([-12, 6], MB), P2 = pan([-3, -37], COIN), P3 = pan(COIN, [60, -14]), MUR = P1.M, ML = P1.l, HM = 4.5;

/** Un conteneur, posé sur y = 0, le long sur z ; `t` : sa livrée. */
function conteneur(G, t, loin = false) {
  const [x, y, z] = [0.29, 0.27, 0.58], paroi = [M.clair, M.nuit, M.ambre, M.rouille, M.blindage][t], cadre = [M.nuit, M.blindage, M.nuit, M.nuit, M.ambre][t];
  if (loin) return G.dans([0, y, 0], () => { G.en(paroi).pave([0, 0, 0], [x - 0.022, y - 0.018, z - 0.018], 0.006); for (const a of [-0.36, -0.12, 0.12, 0.36]) for (const s of [-1, 1]) G.pave([s * (x - 0.018), 0, a], [0.012, y - 0.055, 0.060], 0.006); G.en(cadre); for (const a of [-1, 1]) for (const b of [-1, 1]) G.pave([a * (x - 0.026), 0, b * (z - 0.026)], [0.026, y, 0.026], 0.008); for (const a of [-1, 1]) G.pave([a * (x - 0.018), y - 0.022, 0], [0.018, 0.022, z - 0.05], 0.006).pave([0, y - 0.022, a * (z - 0.018)], [x - 0.05, 0.022, 0.018], 0.006); });
  G.dans([0, y, 0], () => {
    G.en(paroi).pave([0, 0, 0], [x - 0.022, y - 0.018, z - 0.018], 0.006); for (let k = 0; k < 7; k++) { const a = -0.45 + k * 0.15; for (const s of [-1, 1]) G.pave([s * (x - 0.018), 0, a], [0.012, y - 0.055, 0.040], 0.006); G.pave([0, y - 0.014, a], [x - 0.055, 0.009, 0.040], 0.005); }
    G.en(cadre); for (const a of [-1, 1]) { for (const b of [-1, 1]) G.pave([a * (x - 0.026), 0, b * (z - 0.026)], [0.026, y, 0.026], 0.008); for (const c of [-1, 1]) { G.pave([a * (x - 0.018), c * (y - 0.022), 0], [0.018, 0.022, z - 0.05], 0.006); G.pave([0, c * (y - 0.022), a * (z - 0.018)], [x - 0.05, 0.022, 0.018], 0.006); } }
    for (const a of [-0.13, -0.04, 0.05, 0.14]) G.en(M.poli).pave([a, 0, z + 0.004], [0.006, 0.20, 0.006], 0.002);
  });
}
/** Une coque tendue entre des sections [z, contour], à facettes, fermée aux deux bouts. */
function loft(G, L, e = 0.35) {
  const n = L[0][1].length, P = L.map(([z, c]) => c.map(([x, y]) => [x, y, z])), face = (A) => { const c = v3.cross(v3.sub(A[2], A[0]), v3.sub(A[A.length - 1], A[1])); if (v3.len(c) < 1e-7) return; const N = v3.nrm(c), S = A.map((p) => G.sommet(p, N, e)); for (let i = 1; i < A.length - 1; i++) G.tri(S[0], S[i], S[i + 1]); };
  for (let s = 0; s < P.length - 1; s++) for (let i = 0; i < n; i++) { const j = (i + 1) % n; face([P[s][i], P[s][j], P[s + 1][j], P[s + 1][i]]); } face(P[P.length - 1]); face(P[0].slice().reverse());
}
const barre = (G, x0, x1, c) => { let a = 0; const p = c.map(([z, y]) => [-z, y]); p.forEach(([x, y], i) => { const [u, v] = p[(i + 1) % p.length]; a += x * v - u * y; }); if (a < 0) p.reverse(); G.dans([0, 0, 0], [0, Math.PI / 2, 0], () => loft(G, [[x0, p], [x1, p]], 0.1)); };
const oct = (w, y0, y1, c) => [[-w + c, y0], [w - c, y0], [w, y0 + c], [w, y1 - c], [w - c, y1], [-w + c, y1], [-w, y1 - c], [-w, y0 + c]];
/** Une peau lisse : `f(u, v)` donne le point, `mat(u, v)` la matière d'une maille, `c(u, v)` un point du dedans (pour orienter) ; `off` la décolle : filets, vitres, bandes peintes. */
function nappe(G, U, V, f, choix, c, off = 0) {
  const e = 1e-3, bo = (x, L) => Math.min(L[L.length - 1] - 2 * e, Math.max(L[0] + 2 * e, x)), S = U.map((u) => V.map((v) => { const a = bo(u, U), b = bo(v, V), q = f(a, b); let N = v3.cross(v3.sub(f(a + e, b), f(a - e, b)), v3.sub(f(a, b + e), f(a, b - e))); N = v3.nrm(N); const d = v3.sub(q, c(a, b)); if (N[0] * d[0] + N[1] * d[1] + N[2] * d[2] < 0) N = v3.mul(N, -1); return { p: off ? v3.add(f(u, v), v3.mul(N, off)) : f(u, v), N }; }));
  for (let i = 0; i < U.length - 1; i++) for (let j = 0; j < V.length - 1; j++) { const m = choix((U[i] + U[i + 1]) / 2, (V[j] + V[j + 1]) / 2); if (!m) continue; let L = [S[i][j], S[i][j + 1], S[i + 1][j + 1], S[i + 1][j]]; const n = v3.cross(v3.sub(L[2].p, L[0].p), v3.sub(L[3].p, L[1].p)), N = L[0].N; if (n[0] * N[0] + n[1] * N[1] + n[2] * N[2] < 0) L = L.reverse(); G.en(m); G.quad(...L.map((o) => G.sommet(o.p, o.N, 0))); }
}
const suite = (a, b, n) => Array.from({ length: n + 1 }, (_, i) => a + ((b - a) * i) / n);
/** Une courbe douce par des points [x, y]. */
const courbe = (P) => (x) => { let i = 0; while (i < P.length - 2 && x > P[i + 1][0]) i++; const p = (k) => P[Math.max(0, Math.min(P.length - 1, k))], pen = (k) => (p(k + 1)[1] - p(k - 1)[1]) / (p(k + 1)[0] - p(k - 1)[0] || 1), [a, b] = [P[i], P[i + 1]], h = b[0] - a[0], t = Math.min(1, Math.max(0, (x - a[0]) / h)); return a[1] * (2 * t ** 3 - 3 * t * t + 1) + pen(i) * h * (t ** 3 - 2 * t * t + t) + b[1] * (3 * t * t - 2 * t ** 3) + pen(i + 1) * h * (t ** 3 - t * t); };
/** Une aile : de l'emplanture au saumon, { p : le bord d'attaque, c : la corde (vers -z), e : l'épaisseur } ; `T` : le sens de l'épaisseur. */
function aile(G, A, B, T, choix, off = 0) {
  const ep = (w) => 2.97 * Math.sqrt(w) - 1.26 * w - 3.52 * w * w + 2.84 * w ** 3 - 1.03 * w ** 4, f = (u, v) => { const w = v * v, c = mix(A.c, B.c, u), h = (Math.sign(v) * ep(w) * mix(A.e, B.e, u)) / 2; return v3.add(v3.add(v3.mix(A.p, B.p, u), [0, 0, -c * w]), v3.mul(T, h)); };
  nappe(G, suite(0, 1, 8), suite(-1, 1, 24), f, choix, (u, v) => v3.add(v3.mix(A.p, B.p, u), [0, 0, -mix(A.c, B.c, u) * 0.4]), off); const n = suite(-1, 1, 24).map((v) => f(1, v)); G.en(M.nuit); const N = v3.nrm(v3.sub(B.p, A.p)), o = f(1, 0.6), ct = G.sommet([B.p[0], B.p[1], o[2]], N, 0); for (let i = 0; i < n.length - 1; i++) { const a = G.sommet(n[i], N, 0), b = G.sommet(n[i + 1], N, 0); if (v3.cross(v3.sub(n[i], [B.p[0], B.p[1], o[2]]), v3.sub(n[i + 1], n[i])).reduce((x, y, k) => x + y * N[k], 0) > 0) G.tri(ct, a, b); else G.tri(ct, b, a); }
}
const NAC = [[3.12, 1.92, 2.30], [-3.12, 1.92, 2.30], [3.24, 1.92, -2.75], [-3.24, 1.92, -2.75]], PIEDS = [2.7, 0, -2.7].flatMap((z) => [[1.62, z], [-1.62, z]]);

/** Le cargo géant, proue vers z, soute vraiment creuse. Zéro : au sol, sous le milieu de la soute. */
function cargo(H) {
  const zq = -ZS - 0.1, cz = (zq + ZN) / 2, hz = (ZN - zq) / 2, deux = [-1, 1];
  // la soute : plancher à rouleaux, membrures, plafond, fond ; ses rampes de lumière
  H.en(M.canon).pave([0, YP - 0.10, cz], [WI + 0.1, 0.095, hz], 0.01); H.en(M.acier); for (let z = zq + 0.3; z < ZN - 0.05; z += 0.30) for (const s of deux) H.pave([s * 0.55, YP - 0.003, z], [0.40, 0.009, 0.045], 0.004); H.en(M.ambre); for (const x of [-0.04, 0.04]) H.pave([x, YP + 0.002, cz], [0.012, 0.005, hz - 0.1], 0.002);
  for (const s of deux) { H.en(M.nuit).pave([s * (WI + 0.03), YP + HI / 2, cz], [0.03, HI / 2, hz], 0.005); for (let z = zq + 0.5; z < ZN; z += 0.95) { H.en(M.blindage).pave([s * (WI - 0.03), YP + HI / 2, z], [0.045, HI / 2, 0.07], 0.012); H.en(M.neon).pave([s * (WI - 0.012), YP + HI * 0.80, z + 0.47], [0.010, 0.030, 0.30], 0.004); H.en(M.canon).pave([s * (WI - 0.008), YP + HI * 0.34, z + 0.47], [0.012, 0.26, 0.34], 0.01); } H.en(M.neon).pave([s * 0.62, YP + HI - 0.03, cz], [0.045, 0.012, hz - 0.2], 0.004); }
  H.en(M.blindage).pave([0, YP + HI + 0.05, cz], [WI + 0.06, 0.05, hz], 0.01); H.en(M.nuit).pave([0, YP + HI / 2, zq - 0.04], [WI + 0.05, HI / 2 + 0.05, 0.05], 0.01); H.en(M.ouies).pave([0, YP + HI * 0.6, zq + 0.016], [0.7, 0.32, 0.008], 0.004);
  // ── la coque : une seule peau tendue, du nez vitré à la poupe relevée ; à chaque z, demi-largeur, épaule, dos, ventre
  const lar = courbe([[-6.4, 0.42], [-5.4, 1.14], [-4.3, 1.70], [-3, 1.99], [0, 2.10], [2.4, 2.04], [4.2, 1.80]]), epa = courbe([[-6.4, 2.62], [-4, 2.44], [0, 2.42], [3, 2.58], [4.2, 2.84], [5.4, 2.80], [6.2, 2.76]]), dos = courbe([[-6.4, 2.92], [-5, 3.16], [-3, 3.42], [0, 3.55], [2.6, 3.72], [3.6, 3.78], [4.2, 3.74]]), ven = courbe([[-6.4, 2.30], [-5.3, 1.45], [-4.4, 0.78], [-3.7, 0.47], [-2.6, 0.38], [0, 0.36], [3, 0.38], [4.2, 0.46]]), PI2 = Math.PI / 2, NZ = 4.2, NB = 6.05;
  const dans = (z) => [0, 2.0, z], peau = (s) => (z, a) => { const c = Math.max(0, Math.cos(a)), b = Math.sin(a), n = a > 0 ? 2.5 : 4.4 + 1.8 * cl((z - 2) / 2.2), w = lar(z), y0 = epa(z); return [s * w * c ** (2 / n), a > 0 ? y0 + (dos(z) - y0) * b ** (2 / n) : y0 - (y0 - ven(z)) * (-b) ** (2 / n), z]; };
  const nez = (s) => (z, a) => { const u = (z - NZ) / (NB - NZ), fin = Math.sqrt(Math.max(0, 1 - cl((u - 0.90) / 0.10) ** 2)), w = 1.80 - 0.62 * u ** 1.25 - 0.16 * cl((u - 0.82) / 0.18) ** 2.2, c = Math.max(0, Math.cos(a)), b = Math.sin(a), n = 2.5 + 1.1 * cl(u * 2), y0 = epa(z), h = (0.90 - 0.74 * u ** 1.12) * fin, q = (y0 - 2.58) * (1 - 0.45 * u) * fin; return [s * w * c ** (2 / n), a > 0 ? y0 + h * b ** (2 / n) : y0 - q * (-b) ** (2 / 3), z]; };
  const Zc = [...suite(-6.4, -3.2, 14), ...suite(-3.0, 2.9, 14), 3.10, 3.46, 3.62, 3.8, 4.0, 4.12, NZ], Ac = [-PI2, -1.35, -1.12, -0.95, -0.82, -0.70, -0.58, -0.46, -0.3, -0.15, 0, 0.14, 0.28, 0.42, 0.56, 0.70, 0.84, 0.98, 1.10, 1.24, 1.40, PI2], Zn = suite(0, 1, 26).map((u) => NZ + (NB - NZ) * (1 - (1 - u) ** 1.9)), filet = (f, z, a0, a1, m = M.noir, l = 0.011) => nappe(H, [z - l, z, z + l], suite(a0, a1, 16), f, () => m, dans, 0.004), lisse = (f, a, z0, z1, m = M.noir, l = 0.010, o = 0.004) => nappe(H, suite(z0, z1, 14), [a - l, a, a + l], f, () => m, dans, o), plage = (f, z0, z1, a0, a1, m, o = 0.006, n = 8) => nappe(H, suite(z0, z1, n), suite(a0, a1, n), f, () => m, dans, o);
  for (const s of deux) { const f = peau(s), g = nez(s);
    nappe(H, Zc, Ac, f, (z, a) => (a < -0.58 ? M.nuit : z > 3.10 && z < 3.46 ? M.ambre : a > 0.70 && z < 3.1 ? M.blindage : M.clair), dans);
    nappe(H, Zn, Ac, g, (z, a) => (a < 0 ? M.nuit : z > 5.62 ? M.blindage : M.clair), (z) => [0, epa(z) + 0.05, z - 0.3]);
    // la verrière : un bandeau de verre d'une joue à l'autre, ses montants fins ; deux hublots de côté
    const vz0 = 4.62, vz1 = 5.36, va = 0.62; nappe(H, suite(vz0, vz1, 10), suite(va, PI2, 14), g, () => M.verre, dans, 0.008); for (const a of [va, 0.96, 1.26]) lisse(g, a, vz0, vz1, M.blindage, 0.028, 0.020); for (const z of [vz0, vz1]) filet(g, z, va, PI2, M.blindage, 0.034); plage(g, 4.34, 4.58, 0.30, 0.52, M.verre, 0.008, 4); filet(g, 5.62, 0, PI2); plage(g, 5.70, 5.80, 0.55, 0.90, M.neon, 0.006, 3);
    // les filets de tôlerie, rares et longs ; les hublots de coursive ; la grande ouïe du flanc
    for (const z of [-4.6, -2.9, -0.4, 1.9]) filet(f, z, -0.58, PI2, M.noir, 0.013); for (const [z, a, b] of [[-3.7, 0.02, 0.70], [-1.7, -0.58, 0.02], [-1.6, 0.70, 1.24], [0.75, 0.02, 0.70], [0.9, 0.70, 1.24], [2.45, -0.58, 0.02], [3.80, -0.46, 0.70]]) filet(f, z, a, b, M.noir, 0.009); lisse(f, 0.70, -5.6, 3.1, M.ambre, 0.012); for (const [a, z0, z1] of [[0.40, -2.9, -0.4], [-0.30, -4.6, -2.9], [0.36, 0.75, 1.9], [1.24, -2.9, 1.9]]) lisse(f, a, z0, z1, M.noir, 0.008); for (const [z0, z1, a0, a1, m] of [[-3.55, -3.1, 0.10, 0.34, M.blindage], [1.98, 2.36, -0.48, -0.10, M.blindage], [-4.4, -3.9, -0.2, -0.05, M.nuit]]) plage(f, z0, z1, a0, a1, m, 0.012, 4); lisse(f, 0.02, -4.6, 3.05); lisse(f, -0.58, -6.2, 4.15, M.ambre, 0.012); filet(g, 4.24, 0, PI2); lisse(g, 0.02, 4.24, 5.85, M.ambre, 0.03); lisse(g, 0.62, 5.36, 5.62);
    for (const z of [2.25, 2.55, 2.85]) plage(f, z - 0.09, z + 0.09, 0.14, 0.24, M.neon, 0.006, 3); plage(f, -2.55, -0.75, -0.42, -0.16, M.ouies, 0.007); plage(f, 0.10, 1.40, -0.44, -0.05, M.blindage, 0.007); for (const [z, a, b] of [[0.10, -0.44, -0.05], [1.40, -0.44, -0.05]]) filet(f, z, a, b); lisse(f, -0.44, 0.1, 1.4); lisse(f, -0.05, 0.1, 1.4); plage(f, 0.62, 0.88, -0.27, -0.21, M.ambre, 0.012, 3); plage(f, 3.66, 3.96, -0.50, -0.20, M.danger, 0.006, 5);
    // la face de la bouche : de la peau au cadre de la porte
    { const V = suite(-PI2, 0, 24).map((a) => f(NZ, a)), N1 = [0, 0, 1], q = V.map(([x, y]) => [s * Math.min(Math.abs(x), WI + 0.03), Math.min(Math.max(y, YP - 0.10), 2.62), NZ]); H.en(M.blindage); for (let j = 0; j < 24; j++) { const L = [V[j], V[j + 1], q[j + 1], q[j]]; H.quad(...(s > 0 ? L : L.reverse()).map((p) => H.sommet(p, N1, 0.1))); } }
    H.en(M.neon).pave([s * 1.51, 1.62, NZ + 0.012], [0.032, 0.46, 0.012], 0.008); H.en(M.ambre).pave([s * (WI + 0.03), YP + 0.92, NZ + 0.014], [0.026, 0.96, 0.022], 0.006); H.en(M.usine).cyl([s * (WI + 0.10), 0.62, NZ + 0.05], 0.075, 0.07, { axe: 'x', seg: 16 });
    // le réacteur principal : un fuseau dégagé de la coque, porté par un mât profilé ; son entrée d'air, sa tuyère
    const X = s * 2.98, Y = 3.34, tr = (z, P, m, o = {}) => H.en(m).tour([X, Y, z], P, { axe: 'z', seg: 40, ch: 0, ...o }); tr(0, [[0.40, -5.95], [0.47, -5.5], [0.53, -4.8], [0.565, -3.9], [0.575, -2.9], [0.565, -2.1], [0.545, -1.55]], M.blindage); tr(0, [[0.545, -1.55], [0.535, -1.28], [0.51, -1.16], [0.475, -1.14], [0.445, -1.21], [0.43, -1.45], [0.42, -2.0]], M.usine); H.en(M.noir).cyl([X, Y, -1.95], 0.43, 0.01, { axe: 'z', seg: 32 }); tr(-1.95, [[0.16, 0], [0.15, 0.22], [0.10, 0.42], [0, 0.52]], M.usine, { seg: 24 }); for (let i = 0; i < 14; i++) H.en(M.acier).dans([X, Y, -1.88], [0, 0, (i * TAU) / 14], () => H.pave([0.30, 0, 0], [0.145, 0.035, 0.008], 0.003));
    H.en(M.ambre).bague([X, Y, -4.45], 0.560, 0.50, 0.08, { axe: 'z', seg: 40 }); H.en(M.noir).bague([X, Y, -2.15], 0.571, 0.53, 0.010, { axe: 'z', seg: 40 }).bague([X, Y, -3.55], 0.578, 0.53, 0.010, { axe: 'z', seg: 40 }); for (let i = 0; i < 5; i++) H.en(M.canon).dans([X, Y, -2.5 - i * 0.19], [0, 0, s > 0 ? 0.62 : Math.PI - 0.62], () => H.pave([0.572, 0, 0], [0.016, 0.16, 0.045], 0.005)); H.en(M.nuit).bague([X, Y, -5.96], 0.430, 0.33, 0.06, { axe: 'z', seg: 36 }); tr(-6.0, [[0.22, 0.10], [0.325, -0.34], [0.35, -0.34], [0.40, -0.02]], M.canon); H.en(M.four).cyl([X, Y, -6.02], 0.25, 0.01, { axe: 'z', seg: 28 }); for (let i = 0; i < 16; i++) H.en(M.usine).dans([X, Y, -6.18], [0, 0, (i * TAU) / 16], () => H.pave([0.385, 0, 0], [0.012, 0.028, 0.14], 0.005));
    // le mât : une lame épaisse, ses deux ferrures, son carénage au pied
    aile(H, { p: [s * 1.30, 3.02, -1.75], c: 2.85, e: 0.40 }, { p: [s * 2.72, 3.32, -2.25], c: 2.10, e: 0.30 }, [0, 1, 0], (u) => (u > 0.93 || u < 0.05 ? M.nuit : M.clair)); for (const z of [-2.75, -3.75]) H.en(M.usine).dans([s * 2.50, 3.27, z], [0, 0, s * 0.21], () => H.boite([0, 0, 0], [0.15, 0.17, 0.085], 0.03)); H.en(M.neon).pave([s * 2.35, 3.24, -2.10], [0.10, 0.018, 0.02], 0.005);
    // l'empennage en V, planté dans le dos ; les ailes courtes qui portent les propulseurs
    const pf = (r) => (u) => (u > r ? M.ambre : M.clair); { const A = { p: [s * 0.62, 3.20, -3.30], c: 2.30, e: 0.24 }, B = { p: [s * 1.62, 5.15, -5.05], c: 1.05, e: 0.11 }, D = v3.nrm(v3.sub(B.p, A.p)), Tn = v3.nrm([D[1], -D[0], 0]); aile(H, A, B, Tn, pf(0.80)); H.en(M.rouge).cyl([s * 1.62, 5.17, -5.6], 0.03, 0.03, { seg: 10 }); }
    aile(H, { p: [s * 1.75, 2.02, 3.02], c: 1.75, e: 0.42 }, { p: [s * 2.66, 1.93, 2.72], c: 0.92, e: 0.24 }, [0, 1, 0], pf(2)); aile(H, { p: [s * 1.70, 2.10, -0.85], c: 3.0, e: 0.48 }, { p: [s * 2.66, 1.93, -2.22], c: 1.10, e: 0.24 }, [0, 1, 0], pf(2)); }
  // le dos : l'échine, l'antenne, le dôme ; les phares du menton ; l'éclairage de la rampe
  H.en(M.nuit).boite([0, 3.55, -1.0], [0.26, 0.10, 1.9], 0.06); H.en(M.ouies).pave([0, 3.652, -1.5], [0.18, 0.006, 0.9], 0.003); H.en(M.coque).tour([0, 3.58, 2.1], [[0.30, 0], [0.28, 0.10], [0.17, 0.20], [0, 0.24]], { seg: 28, ch: 0 }); H.en(M.acier).cyl([0.30, 3.98, 1.25], 0.013, 0.42, { seg: 8 }); H.en(M.rouge).cyl([0.30, 4.42, 1.25], 0.028, 0.022, { seg: 10 });
  H.en(M.blindage).pave([0, (YP + HI + 2.62) / 2 + 0.01, NZ - 0.06], [WI + 0.03, 0.19, 0.05], 0.01); H.en(M.ambre).pave([0, YP + HI + 0.035, NZ + 0.002], [WI + 0.05, 0.026, 0.02], 0.006); H.en(M.canon).boite([0, 2.60, 4.95], [0.46, 0.035, 0.16], 0.02); H.en(M.neon); for (const x of [-0.30, -0.10, 0.10, 0.30]) H.pave([x, 2.562, 4.98], [0.075, 0.008, 0.09], 0.004); H.pave([0, 2.565, 4.50], [0.80, 0.010, 0.03], 0.004);
  H.en(M.nuit).boite([0, 0.34, -0.3], [0.60, 0.07, 2.7], 0.05);
}
/** Un propulseur : une soufflante carénée, lisse ; il souffle vers -y, il bascule autour de x. */
function propulseur(H, s) {
  H.en(M.clair).tour([0, 0, 0], [[0.53, -0.10], [0.55, 0.18], [0.535, 0.42]], { seg: 44, ch: 0 }); H.en(M.blindage).tour([0, 0, 0], [[0.40, -0.52], [0.475, -0.34], [0.53, -0.10]], { seg: 44, ch: 0 }); H.en(M.canon).tour([0, 0, 0], [[0.535, 0.42], [0.515, 0.56], [0.48, 0.62], [0.44, 0.60], [0.42, 0.50], [0.41, 0.30]], { seg: 44, ch: 0 }); H.en(M.ambre).bague([0, 0.30, 0], 0.557, 0.50, 0.035, { seg: 44 }); H.en(M.noir).bague([0, -0.16, 0], 0.528, 0.48, 0.010, { seg: 44 });
  H.en(M.noir).cyl([0, 0.32, 0], 0.42, 0.01, { seg: 30 }); H.en(M.usine).tour([0, 0.33, 0], [[0.14, 0], [0.13, 0.10], [0.07, 0.20], [0, 0.23]], { seg: 22, ch: 0 }); for (let i = 0; i < 12; i++) H.en(M.acier).dans([0, 0.38, 0], [0, (i * TAU) / 12, 0], () => H.pave([0.27, 0, 0], [0.14, 0.008, 0.04], 0.003));
  H.en(M.canon).tour([0, 0, 0], [[0.27, -0.56], [0.33, -0.74], [0.355, -0.74], [0.41, -0.50]], { seg: 40, ch: 0 }); H.en(M.four).cyl([0, -0.60, 0], 0.29, 0.012, { seg: 28 }); for (let i = 0; i < 14; i++) H.en(M.usine).dans([0, 0, 0], [0, (i * TAU) / 14, 0], () => H.pave([0.395, -0.62, 0], [0.010, 0.09, 0.028], 0.004));
  H.en(M.nuit).cyl([-s * 0.53, 0, 0], 0.20, 0.07, { axe: 'x', seg: 28 });
}

/** La proue : une porte blindée qui s'abat et devient rampe. Charnière à l'origine, couchée vers z ; son dessous est la face du cargo fermé. */
function proue(H) {
  H.en(M.nuit).boite([0, -0.075, LP / 2], [WI - 0.01, 0.050, LP / 2 - 0.01], 0.02); H.en(M.canon).pave([0, -0.012, LP / 2], [WI - 0.05, 0.012, LP / 2 - 0.05], 0.004); H.en(M.acier); for (let z = 0.18; z < LP - 0.1; z += 0.135) for (const s of [-1, 1]) H.pave([s * 0.55, 0.004, z], [0.44, 0.010, 0.022], 0.003); H.en(M.ambre); for (const s of [-1, 1]) H.pave([s * (WI - 0.045), 0.026, LP / 2], [0.040, 0.034, LP / 2 - 0.02], 0.008); H.en(M.danger).pave([0, 0.002, LP - 0.07], [WI - 0.1, 0.007, 0.05], 0.003); H.en(M.acier).cyl([0, -0.06, 0], 0.07, WI - 0.02, { axe: 'x', seg: 18 });
  // la face extérieure : une seule tôle, deux filets, un seuil ambre
  H.en(M.clair).boite([0, -0.140, 0.86], [1.17, 0.030, 0.80], 0.03); H.en(M.blindage); for (const z of [0.42, 1.22]) H.boite([0, -0.172, z], [0.96, 0.020, 0.26], 0.03); H.en(M.nuit); for (const x of [-0.42, 0.42]) H.boite([x, -0.185, 0.82], [0.055, 0.030, 0.72], 0.02); H.en(M.ambre).boite([0, -0.140, 1.78], [1.17, 0.030, 0.10], 0.02); H.en(M.usine); for (const x of [-1.02, 1.02]) H.cyl([x, -0.165, 1.52], 0.05, 0.02, { seg: 14 });
}

/** La tourelle de défense du jeu (celle du replay) : son socle, ou sa tête qui pivote ; canons vers x. */
const PEAU = { 5: M.blindage, 6: M.canon, 7: M.neon, 8: M.verre, 9: M.nuit, 13: M.clair, 15: M.acier, 22: M.danger }, lus = {};
function tourelle(G, nom, k) {
  const o = (lus[nom] ??= (() => { const d = deplier(TOURELLE[nom]), { S, I: K } = d; for (let i = 0; i < K.length; i += 3) { const [a, b, c] = [S[K[i]], S[K[i + 1]], S[K[i + 2]]], n = v3.cross(v3.sub(b[0], a[0]), v3.sub(c[0], a[0])); for (const p of [a, b, c]) p[1] = v3.add(p[1], n); } return d; })());
  const N = o.S.map(([p, n, m, e]) => { G.en(PEAU[m] ?? M.acier); return G.sommet(v3.mul(p, k), v3.nrm(n), e * 0.9); }); for (let i = 0; i < o.I.length; i += 3) G.tri(N[o.I[i]], N[o.I[i + 1]], N[o.I[i + 2]]);
}

// ── le bras mécanique : socle fixe, tourelle, deux membres, poignet et sa pince ; à l'échelle 1, l'épaule à HB
function brasSocle(F) { F.en(M.canon).tour([0, 0, 0], [[0.86, 0], [0.86, 0.08], [0.66, 0.17], [0.60, 0.26]], { seg: 40 }); F.en(M.danger).bague([0, 0.045, 0], 0.875, 0.80, 0.030, { seg: 40 }); F.en(M.acier); for (let i = 0; i < 12; i++) { const a = (i * TAU) / 12; F.vis([0.76 * Math.cos(a), 0.125, 0.76 * Math.sin(a)], 0.035); } }
function brasTour(G) {
  G.en(M.blindage).tour([0, 0, 0], [[0, 0.26], [0.58, 0.26], [0.58, 0.40], [0.50, 0.46], [0, 0.46]], { seg: 40 }); G.en(M.neon).bague([0, 0.33, 0], 0.586, 0.55, 0.014, { seg: 40 });
  for (const s of [-1, 1]) G.en(M.ambre).dans([s * 0.31, 0, 0], [0, -Math.PI / 2, 0], () => G.profil([[-0.44, 0.44], [0.40, 0.44], [0.28, 0.92], [0.13, 1.10], [-0.13, 1.10], [-0.28, 0.92]], 0.065, 0.03));
  G.en(M.nuit).boite([0, 0.68, -0.60], [0.36, 0.23, 0.20], 0.06); G.en(M.ouies).pave([0, 0.68, -0.805], [0.24, 0.13, 0.008], 0.004); G.en(M.canon).cyl([0, HB, 0], 0.20, 0.44, { axe: 'x', seg: 26 }); G.en(M.usine).cyl([0, HB, 0], 0.12, 0.47, { axe: 'x', seg: 22 });
}
function brasBas(G) {
  loft(G.en(M.ambre), [[0.05, oct(0.22, -0.27, 0.27, 0.08)], [0.60, oct(0.23, -0.36, 0.36, 0.10)], [LB - 0.10, oct(0.19, -0.21, 0.21, 0.06)]]); G.en(M.canon).cyl([0, 0, 0], 0.27, 0.23, { axe: 'x', seg: 28 }).cyl([0, 0, LB], 0.22, 0.27, { axe: 'x', seg: 26 }); G.en(M.usine).cyl([0, 0, LB], 0.12, 0.30, { axe: 'x', seg: 20 });
  for (const s of [-1, 1]) { G.en(M.blindage).pave([s * 0.222, 0, 0.98], [0.024, 0.17, 0.56], 0.01); G.en(M.nuit).pave([s * 0.243, 0, 0.98], [0.010, 0.09, 0.42], 0.004); } G.en(M.usine).cyl([0, -0.41, 0.80], 0.075, 0.42, { axe: 'z', seg: 16 }); G.en(M.poli).cyl([0, -0.38, 1.45], 0.042, 0.36, { axe: 'z', seg: 14 }); G.en(M.canon).pave([0, -0.30, 1.80], [0.07, 0.12, 0.07], 0.015).pave([0, -0.38, 0.42], [0.08, 0.08, 0.08], 0.015);
}
function brasHaut(G) {
  G.en(M.nuit).boite([0, 0.02, -0.30], [0.17, 0.20, 0.26], 0.05); G.en(M.ouies).pave([0, 0.02, -0.565], [0.11, 0.12, 0.008], 0.004); loft(G.en(M.ambre), [[0.0, oct(0.20, -0.24, 0.24, 0.07)], [0.45, oct(0.19, -0.23, 0.23, 0.07)], [LB - 0.08, oct(0.12, -0.12, 0.12, 0.04)]]); G.en(M.blindage).pave([0, 0.225, 0.62], [0.12, 0.035, 0.40], 0.012); G.en(M.canon).cyl([0, 0, LB], 0.14, 0.17, { axe: 'x', seg: 22 }); G.en(M.usine).cyl([0, 0, LB], 0.08, 0.19, { axe: 'x', seg: 18 });
}
/** La pince : origine au dessus du conteneur, prise par les quatre coins. */
function pince(G, kc) {
  const x = 0.29 * kc, z = 0.58 * kc; G.en(M.canon).cyl([0, 0.20, 0], 0.075, 0.15, { seg: 20 }); G.en(M.blindage).pave([0, 0.075, 0], [0.13, 0.045, 0.20], 0.015); for (const s of [-1, 1]) G.en(M.nuit).pave([s * x * 0.55, 0.035, 0], [0.032, 0.030, z], 0.008);
  for (const s of [-1, 1]) { G.en(M.nuit).pave([0, 0.035, s * (z - 0.05)], [x, 0.030, 0.045], 0.008); for (const u of [-1, 1]) G.en(M.ambre).pave([u * (x + 0.012), -0.015, s * (z - 0.07)], [0.014, 0.065, 0.055], 0.005); } G.en(M.neon).pave([0, 0.075, 0.205], [0.08, 0.016, 0.006], 0.003).pave([0, 0.075, -0.205], [0.08, 0.016, 0.006], 0.003);
}
/** Un repère posé sur un trajet : le centre à la distance d, z vers l'avant. */
const cadre = (R, d, e = 0.30) => { const a = R.a(d + e), b = R.a(d - e), Z = v3.nrm(v3.sub(a, b)), X = v3.nrm(v3.cross([0, 1, 0], Z)); return mat.base(X, v3.cross(Z, X), Z, v3.mix(a, b, 0.5)); };
/** Une route : les points d'une ligne brisée, coins arrondis, décalée sur sa droite ; donne la place à la distance d. */
function route(P, dec, rm = 1.7) {
  const Q = []; P.forEach((p, i) => { if (!i || i === P.length - 1) return Q.push(p); const a = P[i - 1], b = P[i + 1], u = v3.sub(a, p), w = v3.sub(b, p), r = Math.min(rm, v3.len(u) * 0.45, v3.len(w) * 0.45), A = v3.add(p, v3.mul(v3.nrm(u), r)), B = v3.add(p, v3.mul(v3.nrm(w), r)); for (let k = 0; k <= 8; k++) { const t = k / 8; Q.push(v3.mix(v3.mix(A, p, t), v3.mix(p, B, t), t)); } });
  const N = Q.map((p, i) => { const d = v3.sub(Q[Math.min(Q.length - 1, i + 1)], Q[Math.max(0, i - 1)]), l = Math.hypot(d[0], d[2]) || 1; return [p[0] - (d[2] / l) * dec, p[1], p[2] + (d[0] / l) * dec]; }), S = [0]; for (let i = 1; i < N.length; i++) S.push(S[i - 1] + v3.len(v3.sub(N[i], N[i - 1])));
  return { l: S[S.length - 1], a: (d) => { let i = 1; while (i < S.length - 1 && S[i] < d) i++; return v3.mix(N[i - 1], N[i], (d - S[i - 1]) / Math.max(1e-6, S[i] - S[i - 1])); } };
}

export function quai() {
  const F = new Forge(), G = new Forge(); let np = 1; const noms = {}, N = (n) => (noms[n] ??= np++); F.sur(0); const q0 = hasard(4417);

  // ── l'esplanade, d'un mur à l'autre
  const libreSol = (x, z) => !AIRES.some((q) => Math.hypot(x - q.o[0], z - q.o[2]) < q.R * 0.5), pave = (x0, x1, z0, z1, c) => { for (let x = x0; x < x1; x += c) for (let z = z0; z < z1; z += c) if (libreSol(x + c / 2, z + c / 2)) F.quad(...[[x, z + c], [x + c, z + c], [x + c, z], [x, z]].map(([a, b]) => F.sommet([a, 0, b], [0, 1, 0], 0))); };
  F.en(M.sol); pave(-14, 35, -23.1, 11, 0.7); pave(-14, 58, -65.1, -23.1, 2.1); pave(35, 58.1, -23.1, -14, 2.1);

  // ── le rempart : une muraille en talus, ses contreforts, ses créneaux, ses portes, ses pièces
  const PG = 1.35, HG = 2.0, AFFUTS = [];
  const rempart = (Mu, ML, HM, PORTES, affuts) => F.dans(Mu, () => {
    const mur = (a, b, y0 = 0) => { const zf = (y) => 0.62 - 0.11 * y, A = (x) => [[x, y0, zf(y0)], [x, HM, zf(HM)]], [p, r] = A(a), [s, t] = A(b), Nn = v3.nrm([0, 0.11, 1]); F.en(M.nuit).quad(...[p, s, t, r].map((v) => F.sommet(v, Nn, 0.1))); if (y0 > 0) F.quad(...[[a, y0, -3.5], [b, y0, -3.5], [b, y0, zf(y0)], [a, y0, zf(y0)]].map((v) => F.sommet(v, [0, -1, 0], 0.1))); };
    let x = -2; for (const p of PORTES) { mur(x, p - PG); mur(p - PG, p + PG, HG); x = p + PG; } mur(x, ML + 0.5);
    // assises : la corniche, le bandeau lumineux, le pied
    F.en(M.nuit).pave([ML / 2, HM - 0.02, -0.30], [ML / 2 + 1, 0.22, 0.62], 0.04); F.en(M.ambre).pave([ML / 2, HM - 0.30, 0.10], [ML / 2 + 1, 0.05, 0.07], 0.012); F.en(M.neon).pave([ML / 2, HM - 0.46, 0.125], [ML / 2 + 1, 0.022, 0.012], 0.004); F.en(M.canon).pave([ML / 2, HM * 0.60, 0.29], [ML / 2 + 1, 0.10, 0.04], 0.01);
    for (let b = -1; b < ML; b += 1.7) { if (PORTES.some((p) => Math.abs(b - p) < PG + 0.55)) continue; F.en(M.nuit).dans([b, 0, 0], () => { barre(F, -0.20, 0.20, [[-0.1, 0], [1.10, 0], [0.98, 1.4], [0.24, HM - 0.55], [-0.1, HM - 0.55]]); }); }
    for (let b = -0.15; b < ML; b += 1.7) { if (PORTES.some((p) => Math.abs(b - p) < PG + 0.7)) continue; for (const [y, h, m] of [[1.32, 1.05, M.blindage], [3.60, 0.42, M.nuit]]) F.dans([b, y, 0.66 - 0.11 * y], [-0.11, 0, 0], () => { F.en(m).pave([0, 0, 0], [0.56, h, 0.05], 0.03); if (Mu !== P1.M || b > 22) return; F.en(M.acier); for (const u of [-1, 1]) for (const w of [-1, 1]) F.vis([u * 0.47, w * (h - 0.10), 0.05], 0.028, 'z'); }); F.en(M.neon).pave([b, 2.94, 0.40], [0.30, 0.020, 0.012], 0.004); }
    // les créneaux du Périmètre, et le chemin de ronde
    F.en(M.canon).pave([ML / 2, HM + 0.15, -2.1], [ML / 2 + 1, 0.05, 1.5], 0.02); for (let c = -1.4; c < ML; c += 5.1) { barre(F.en(M.blindage), c - 2.42, c + 2.42, [[-0.42, HM + 0.1], [0.26, HM + 0.1], [0.02, HM + 0.74], [-0.42, HM + 0.74]]); }
    // les portes : un porche blindé, une galerie éclairée qui rentre dans la colonie
    for (const p of PORTES) { for (const s of [-1, 1]) { F.en(M.blindage).boite([p + s * (PG + 0.34), HG / 2 + 0.32, 0.62], [0.36, HG / 2 + 0.36, 0.62], 0.06); F.en(M.danger).pave([p + s * (PG + 0.34), 0.42, 1.245], [0.30, 0.36, 0.008], 0.004); F.en(M.neon).pave([p + s * (PG + 0.012), HG * 0.58, 0.62], [0.010, 0.62, 0.045], 0.004); F.en(M.nuit).pave([p + s * (PG + 0.05), HG / 2, -1.9], [0.05, HG / 2, 2.0], 0.01); for (const z of [-0.8, -2.2]) F.en(M.neon).pave([p + s * (PG - 0.005), HG * 0.72, z], [0.010, 0.05, 0.42], 0.004); }
      F.en(M.blindage).boite([p, HG + 0.46, 0.66], [PG + 0.72, 0.42, 0.66], 0.08); F.en(M.ambre).pave([p, HG + 0.085, 1.31], [PG, 0.045, 0.02], 0.006); F.en(M.vert); for (const s of [-1, 1]) F.pave([p + s * 0.9, HG + 0.50, 1.325], [0.16, 0.07, 0.010], 0.005); F.en(M.sol).quad(...[[p - PG, 0.004, 1.2], [p + PG, 0.004, 1.2], [p + PG, 0.004, -3.9], [p - PG, 0.004, -3.9]].map((v) => F.sommet(v, [0, 1, 0], 0))); F.en(M.noir).pave([p, HG / 2, -3.95], [PG, HG / 2, 0.04], 0.01); }
    // les tours d'affût : un massif blindé au-dessus du parapet, et la tourelle de défense du jeu
    for (const [c, y] of affuts) { F.en(M.nuit).boite([c, HM + 0.42, -1.15], [1.35, 0.52, 1.45], 0.10, [0.92, 0.90]); F.en(M.canon).pave([c, HM + 0.96, -1.15], [1.12, 0.04, 1.20], 0.02); F.en(M.neon).pave([c, HM + 0.62, 0.262], [0.80, 0.022, 0.012], 0.004); F.en(M.ambre).pave([c, HM + 0.10, 0.315], [1.20, 0.03, 0.012], 0.006); const P = mat.mul(Mu, mat.pos(c, HM + 0.98, -1.15)); F.dans([c, HM + 0.98, -1.15], () => tourelle(F, 'socle', KT)); AFFUTS.push([P, y]); }
  });
  const KT = 2.0; rempart(P1.M, P1.l, HM, [16.2, 26.4, 35.5], [[11.6, 1.25], [21.3, 1.05], [31.0, 1.35]]); rempart(P2.M, P2.l, 4.7, [], [[12, 0.45], [25, 2.65], [38, 0.40]]); rempart(P3.M, P3.l, 4.7, [], [[13, 0.5]]);
  // ── le grand bastion, au bout du rempart, et sa tour de contrôle
  const bastion = (x, z, haut) => F.dans([x, 0, z], () => {
    const oc = (r) => [...Array(8).keys()].map((i) => [r * Math.cos((i + 0.5) * TAU / 8), r * Math.sin((i + 0.5) * TAU / 8)]);
    F.en(M.blindage).tour([0, 0, 0], [[4.9, -0.4], [4.1, 6.6], [4.5, 7.1], [4.5, 7.9], [4.0, 8.1], [0, 8.1]], { seg: 8, ch: 0.06 }); F.en(M.ambre).tour([0, 0, 0], [[4.52, 7.36], [4.56, 7.36], [4.56, 7.52], [4.52, 7.52]], { seg: 8 }); F.en(M.neon).tour([0, 0, 0], [[4.16, 6.42], [4.19, 6.42], [4.19, 6.50], [4.16, 6.50]], { seg: 8 });
    F.en(M.nuit).tour([0, 8.1, 0], [[3.95, 0], [3.75, 0.62], [3.45, 0.62], [3.45, 0]], { seg: 8, ch: 0.04 });
    if (!haut) { AFFUTS.push([mat.pos(x, 8.1, z), 0.6]); F.dans([0, 8.1, 0], () => tourelle(F, 'socle', KT)); return; }
    // la tour : un fût, une vigie vitrée, ses antennes
    F.en(M.nuit).tour([0, 8.1, 0], [[1.7, 0], [1.25, 1.2], [1.05, 5.6], [1.9, 6.6], [0, 6.6]], { seg: 12, ch: 0.04 }); F.en(M.neon).bague([0, 11.2, 0], 1.20, 1.0, 0.03, { seg: 24 }).bague([0, 12.6, 0], 1.15, 0.95, 0.03, { seg: 24 }); F.en(M.vitre).tour([0, 14.7, 0], [[1.86, 0], [2.10, 0.85], [0, 0.85]], { seg: 12, ch: 0 }); F.en(M.neon).tour([0, 14.68, 0], [[1.90, 0], [1.93, 0], [1.93, 0.05], [1.90, 0.05]], { seg: 12 }); F.en(M.blindage).tour([0, 15.55, 0], [[2.3, 0], [2.3, 0.22], [1.2, 0.62], [0, 0.62]], { seg: 12, ch: 0.04 }); F.en(M.acier).cyl([0, 17.4, 0], 0.05, 1.3, { seg: 8 }).cyl([0.7, 16.8, 0.2], 0.03, 0.8, { seg: 8 }); F.en(M.rouge).cyl([0, 18.75, 0], 0.09, 0.07, { seg: 10 });
  });
  bastion(MB[0] - 0.6, MB[1] - 2.2, true); bastion(COIN[0] + 0.6, COIN[1] - 0.6, false);
  AFFUTS.forEach((a, i) => tourelle(G.sur(N('to' + i)), 'tete', KT));

  // ── les aires : un disque sur pylône, son balisage, sa rampe
  AIRES.forEach((q, i) => {
    q.baie = (c) => mat.mul(mat.ry(c * 0.62), mat.pos(0, 0, q.rl)); const { R, k } = q, n = 72, h = q.o[1]; F.m = q.P; const P = (r, t, y = 0) => [r * Math.cos(t), y, r * Math.sin(t)], an = (a, b, m, y = 0) => { F.en(m); for (let j = 0; j < n; j++) { const t = (j * TAU) / n, u = ((j + 1) * TAU) / n; F.quad(...[P(a, t, y), P(b, t, y), P(b, u, y), P(a, u, y)].reverse().map((p) => F.sommet(p, [0, 1, 0], 0))); } };
    an(0.001, R * 0.30, M.nuit); an(R * 0.30, R * 0.72, M.nuit); an(R * 0.72, R * 0.985, M.blindage);
    const e = 0.34 * Math.sqrt(k), rp = R * (h > 1.5 ? 0.60 : 0.80), y0 = -h;
    F.en(M.blindage).tour([0, 0, 0], [[rp, Math.max(y0, -e - R * 0.16)], [R * 0.94, -e], [R, -e * 0.7], [R, -0.02], [R * 0.985, 0]], { seg: 72 }); F.en(M.ambre).bague([0, -0.05, 0], R + 0.02, R - 0.04, 0.03, { seg: 72 }); F.en(M.neon).bague([0, -e * 0.70 - 0.02, 0], R * 0.995, R * 0.95, 0.02, { seg: 72 });
    F.en(M.canon).tour([0, 0, 0], [[rp * 1.06, y0], [rp * 0.90, -e - R * 0.10]], { seg: 40 }); if (h > 1.5) { F.en(M.blindage); for (let j = 0; j < 10; j++) F.dans([0, 0, 0], [0, (j * TAU) / 10, 0], () => F.pave([rp * 0.98, y0 / 2, 0], [0.10, -y0 / 2, 0.16], 0.03)); F.en(M.neon); for (const y of [-h * 0.62]) F.bague([0, y, 0], rp * 1.03, rp * 0.9, 0.03, { seg: 40 }); }
    // les cercles et le H des pilotes, face au cargo
    an(R * 0.700, R * 0.722, M.ambre, 0.006); an(R * 0.945, R * 0.962, M.clair, 0.006); F.en(M.clair); for (const s of [-1, 1]) F.pave([s * R * 0.16, 0.005, 0], [R * 0.030, 0.005, R * 0.25], 0.002); F.pave([0, 0.005, 0], [R * 0.14, 0.005, R * 0.030], 0.002);
    for (let j = 0; j < 48; j++) { if (j % 12 > 7) continue; const t = (j * TAU) / 48; F.dans([0, 0, 0], [0, -t, 0], () => F.dans([R * 0.835, 0.005, 0], [0, 0.6, 0], () => F.en(M.ambre).pave([0, 0, 0], [R * 0.055, 0.005, R * 0.017], 0.002))); }
    for (let j = 0; j < 28; j++) { const t = ((j + 0.5) * TAU) / 28 + Math.PI / 2; if (Math.abs(tour(t - Math.PI / 2 + Math.PI, TAU) - Math.PI) < 1.25 / R) continue; const p = P(R * 0.975, t); F.en(M.canon).cyl([p[0], 0.05, p[2]], 0.07, 0.05, { seg: 12 }); G.m = q.P; G.sur(N('fv' + i)).en(M.vert).cyl([p[0], 0.12, p[2]], 0.045, 0.025, { seg: 10 }); G.sur(N('fo' + i + (j % 4))).en(M.orange).cyl([p[0], 0.125, p[2]], 0.040, 0.026, { seg: 10 }); G.m = I; }
    // les ponts élévateurs, comme sur un porte-avions : une baie au ras de l'aire, sa margelle rayée, son puits éclairé qui descend sous la colonie
    for (const c of q.cotes) F.dans(q.baie(c), () => { const [a, b] = q.S0, w = 0.26 * q.kc, d = e * 1.15, k = q.kc; for (const s of [-1, 1]) { F.en(M.blindage).boite([s * (a + w / 2), 0.02 - d / 2, 0], [w / 2, d / 2, b + w], 0.035).boite([0, 0.02 - d / 2, s * (b + w / 2)], [a, d / 2, w / 2], 0.02); F.en(M.danger).pave([s * (a + w * 0.30), 0.024, 0], [w * 0.20, 0.006, b + w * 0.5], 0.003).pave([0, 0.024, s * (b + w * 0.30)], [a + w * 0.1, 0.006, w * 0.20], 0.003); F.en(M.ambre).pave([s * (a + w), -0.03, 0], [0.02, 0.03, b + w - 0.04], 0.006); F.en(M.neon).pave([s * (a + w + 0.004), 0.02 - d * 0.78, 0], [0.008, 0.02, b + w - 0.06], 0.003);
        F.en(M.canon).boite([s * (a + 0.07), (-d - h) / 2, 0], [0.07, (h - d) / 2 + 0.03, b + 0.14], 0.01).boite([0, (-d - h) / 2, s * (b + 0.07)], [a, (h - d) / 2 + 0.03, 0.07], 0.01); F.en(M.neon); for (const y of [0.10, 0.52]) F.pave([s * (a - 0.004), -y * k, 0], [0.006, 0.020 * k, b * 0.92], 0.003).pave([0, -y * k, s * (b - 0.004)], [a * 0.94, 0.020 * k, 0.006], 0.003);
        F.en(M.blindage); for (const u of [-0.8, 0, 0.8]) F.pave([u * a, (-d - h) / 2, s * (b + 0.17)], [0.10 * k, (h - d) / 2 + 0.03, 0.07], 0.02); for (const u of [-1, 1]) F.boite([s * (a + 0.12), (-d - h) / 2, u * (b + 0.12)], [0.13 * k, (h - d) / 2 + 0.03, 0.13 * k], 0.04); }
      F.en(M.ambre).pave([0, -0.03, b + w], [a + w - 0.04, 0.03, 0.02], 0.006); F.en(M.neon).pave([0, 0.02 - d * 0.78, b + w + 0.004], [a + w - 0.06, 0.02, 0.008], 0.003); F.en(M.noir).pave([0, -h + 0.02, 0], [a, 0.02, b], 0.005); });
    // les chemins de rouleaux au pied de la proue, encastrés dans le pont
    for (const x of i ? [0] : [-0.76, 0.76]) { const z0 = -q.rec + (ZN + LP) * k, lg = 0.62 * q.kc, xk = i ? 0 : x; F.en(M.canon).pave([xk, 0.006, z0 + lg], [0.33 * q.kc, 0.006, lg], 0.003); F.en(M.acier); for (let z = z0 + 0.08; z < z0 + 2 * lg - 0.04; z += 0.15 * q.kc) F.pave([xk, 0.016, z], [0.29 * q.kc, 0.010, 0.028 * q.kc], 0.004); F.en(M.ambre); for (const s of [-1, 1]) F.pave([xk + s * 0.33 * q.kc, 0.02, z0 + lg], [0.018, 0.02, lg], 0.004); }
    if (i) return;
    // la rampe d'accès : une chaussée qui monte en demi-tour le long de l'aire, son mur, ses parapets, ses feux
    const nr = 60, r0 = R + 0.10, r1 = r0 + LR, Pr = (r, t, dy = 0) => { const u = (t - TOUR[0]) / (TOUR[1] - TOUR[0]); return [r * Math.sin(t), -h + h * cl(u) + dy, r * Math.cos(t)]; }, qd = (L, N1) => F.quad(...L.map((p, w) => F.sommet(p, N1 ?? [Math.sin(L[w][3] ?? 0), 0, 0], 0.15)));
    for (let j = 0; j < nr; j++) { const t0 = mix(TOUR[1], TOUR[0], j / nr), t1 = mix(TOUR[1], TOUR[0], (j + 1) / nr), tm = (t0 + t1) / 2, ex = [Math.sin(tm), 0, Math.cos(tm)], lg = (r) => (r * (t1 - t0)) / 2;
      F.en(M.noir); F.quad(...[Pr(r0, t0), Pr(r1, t0), Pr(r1, t1), Pr(r0, t1)].map((p) => F.sommet([p[0], p[1] + 0.012, p[2]], [0, 1, 0], 0)));
      F.en(M.nuit); F.quad(...[[...Pr(r1, t0)], [...Pr(r1, t0)], [...Pr(r1, t1)], [...Pr(r1, t1)]].map((p, w) => F.sommet([p[0], w === 1 || w === 2 ? -h - 0.02 : p[1], p[2]].map((v) => v), ex, 0)).reverse());
      F.dans(mat.mul(mat.pos(...Pr(1, tm).map((v, w) => (w === 1 ? v : 0))), mat.ry(tm)), () => { const pe = [Math.atan2((h * (t1 - t0)) / (TOUR[1] - TOUR[0]), lg(r1) * 2), 0, 0]; for (const [r, bord] of [[r0 + 0.05, 0], [r1 - 0.03, 1]]) { if (!bord && j < 9) continue; F.dans([0, 0.10, r], [0, 0, -Math.atan2((h * (t1 - t0)) / (TOUR[1] - TOUR[0]), lg(r) * 2) * -1], () => { F.en(M.blindage).pave([0, 0.02, 0], [lg(r) + 0.012, 0.17, 0.075], 0.02); F.en(M.ambre).pave([0, 0.197, 0], [lg(r) + 0.008, 0.010, 0.045], 0.003); F.en(M.neon).pave([0, 0.07, bord ? -0.078 : 0.078], [lg(r) * 0.98, 0.016, 0.004], 0.002); if (bord) F.en(M.neon).pave([0, -0.075, 0.078], [lg(r) * 0.98, 0.018, 0.004], 0.002); }); }
        if (j % 2 === 0) F.dans([0, 0.018, (r0 + r1) / 2], () => F.en(M.ambre).pave([0, 0, 0], [lg(10) * 0.7, 0.004, 0.022], 0.002)); if (j % 5 === 2) F.en(M.blindage).pave([0, (-h - Pr(1, tm)[1]) / 2, r1 + 0.05], [0.13, (Pr(1, tm)[1] + h) / 2 + 0.05, 0.09], 0.02); }); }
    { const p0 = Pr(r0, TOUR[1]), p1 = Pr(r1, TOUR[1]); F.en(M.nuit).dans(mat.mul(mat.pos(0, 0, 0), mat.ry(TOUR[1])), () => F.pave([-0.06, -h / 2, (r0 + r1) / 2], [0.06, h / 2 + 0.10, LR / 2], 0.02)); }
  }); F.m = I;

  // ── le port vit : piles, hangars, réservoirs, mâts de lumière
  const pile = (x, z, a, n, m, hm, g) => F.dans(mat.mul(mat.pos(x, 0, z), mat.mul(mat.ry(a), mat.ech(g, g, g))), () => { for (let i = 0; i < n; i++) for (let k = 0; k < m; k++) { const h = 1 + Math.floor(q0() * hm); for (let j = 0; j < h; j++) F.dans([i * 0.62, j * 0.545, k * 1.22], () => conteneur(F, Math.floor(q0() * 5), z < -4)); } });
  pile(-4, -24.5, 0, 6, 2, 3, 1.35); pile(-3.4, -29.5, 0, 5, 2, 3, 1.35); pile(25, -26, 0.3, 6, 2, 3, 1.35); pile(25.5, -17.5, 0.2, 4, 2, 3, 1.35); pile(18.2, 1.5, 0.22, 3, 1, 2, 1.7);
  const mat1 = (x, z, h, a) => F.dans([x, 0, z], [0, a, 0], () => { F.en(M.canon).pave([0, 0.14, 0], [0.28, 0.14, 0.28], 0.04); F.en(M.blindage).tour([0, 0, 0], [[0.13, 0.2], [0.07, h]], { seg: 10 }); F.en(M.nuit).pave([0, h, 0.1], [0.72, 0.10, 0.10], 0.02); F.en(M.neon); for (const u of [-0.5, -0.17, 0.17, 0.5]) F.pave([u, h - 0.02, 0.205], [0.12, 0.045, 0.01], 0.006); F.en(M.rouge).cyl([0, h + 0.16, 0], 0.035, 0.03, { seg: 8 }); }), MATS = [[-9.0, -9.6, 4.6, 1.1], [14.6, -15.6, 5.0, -0.8], [7.4, -31, 5.0, -1.1]]; for (const m of MATS) mat1(...m);
  for (const [x, z, r, h] of [[26.4, -6.6, 1.3, 2.6], [29.3, -7.4, 1.3, 2.6], [27.6, -10, 1.1, 2.2]]) { F.en(M.clair).tour([x, 0, z], [[r, 0.2], [r, h], [r * 0.7, h + 0.30], [0, h + 0.42]], { seg: 40, ch: 0.03 }); F.en(M.ambre).bague([x, h * 0.72, z], r + 0.012, r - 0.02, 0.07, { seg: 40 }); F.en(M.canon).bague([x, 0.16, z], r + 0.12, r - 0.1, 0.16, { seg: 40 }).bague([x, h * 0.42, z], r + 0.03, r - 0.02, 0.03, { seg: 40 }); }
  // la fleur de lys, coulée dans le blindage du rempart
  F.dans(MUR, () => F.dans([PLYS, 3.58, 0.62 - 0.11 * 3.58], [-0.11, 0, 0], () => coulee(F, [0, 0, 0.012], 0.80, M.fonte)));

  // ── les trajets : de la soute au bas de la rampe et l'inverse ; les bras, et l'ascenseur que chacun sert
  AIRES.forEach((q, i) => {
    const W = (x, y, z) => mat.pt(q.P, [x, y, z]), k = q.k, zr = -q.rec, vx = i ? 0 : 0.76, y = YP * k + 0.012; q.zr = zr; q.th = Math.asin(YP / LP); const zb = zr + (ZN + LP * Math.cos(q.th)) * k, rail = (x) => [W(x, y, zr - ZS * k), W(x, y, zr + ZN * k), W(x, 0.035, zb), W(x, 0.035, zb + 1.3 * q.kc + 0.2)];
    q.S = route(rail(q.cotes[0] * vx), 0, 0.25); q.I = route(rail(-q.cotes[0] * vx).reverse(), 0, 0.25); q.dp = (ZS + ZN) * k + LP * k + 0.62 * q.kc - 0.02; q.di = q.I.l - q.dp; q.cale = q.dp - 2 * ZS * k + 0.58 * q.kc + 0.06;
    q.B = q.cotes.map((c, u) => { const lift = (y, j = 1) => mat.mul(mat.mul(q.P, q.baie(c)), mat.pos((j - 1) * 0.68 * q.kc, y, 0)), a = { b: W(c * 4.35 * q.m, 0, 5.45 * q.m), lift, entre: u === 1 }; a.de = (j) => (u ? lift(0.012, j) : cadre(q.S, q.dp)); a.vers = (j) => (u ? cadre(q.I, q.di) : lift(0.012, j)); return a; });
    // chaque prise se décrit autour du bras : angle, distance, hauteur, puis cap et pente du conteneur
    for (const a of q.B) { const st = (Q) => { const p = mat.pt(Q, [0, q.hc, 0]), d = v3.sub(p, a.b); return { t: Math.atan2(d[0], d[2]), r: Math.hypot(d[0], d[2]), y: d[1], c: Math.atan2(Q[6], Q[8]), p: -Math.asin(Q[7]) }; }, tourne = (x) => { while (x > Math.PI) x -= TAU; while (x < -Math.PI) x += TAU; return x; };
      a.G = Array.from({ length: q.n }, (_, j) => { const g = { A: st(a.de(j)), Z: st(a.vers(j)) }; g.Z.t = g.A.t + tourne(g.Z.t - g.A.t); let dc = tourne(g.Z.c - g.A.c); g.inv = Math.abs(dc) > Math.PI / 2; if (g.inv) { dc = tourne(dc + Math.PI); g.Z.p *= -1; } g.Z.c = g.A.c + dc; return g; }); const L = a.entre ? a.G[1].A : a.G[1].Z; a.P = { ...L, r: LB * q.kb * 1.72, y: 0.95 * q.kb + 0.1, p: 0 }; F.dans(a.b, () => F.dans(mat.ech(q.kb, q.kb, q.kb), () => brasSocle(F))); }
  });

  // ── les pièces mobiles
  AIRES.forEach((q, i) => { const e = mat.ech(q.k, q.k, q.k), fait = (n, m, f) => { const H = G.sur(N(n + i)).marque(m); H.dans(e, () => f(H)); };
    fait('na', 50 + i, cargo); fait('po', 60 + i, proue); NAC.forEach(([x], j) => fait('pr' + j + '-', 70 + j, (H) => propulseur(H, Math.sign(x))));
    fait('pi', 0, (H) => { for (const [x, z] of PIEDS) { const s = Math.sign(x); H.en(M.poli).cyl([x, 0.46, z], 0.080, 0.42, { seg: 16 }); H.en(M.usine).cyl([x, 0.64, z], 0.125, 0.20, { seg: 18 }); H.en(M.canon).boite([x, 0.055, z], [0.27, 0.045, 0.36], 0.02).pave([x, 0.13, z], [0.13, 0.05, 0.17], 0.02); H.en(M.ambre).pave([x, 0.104, z + 0.27], [0.20, 0.008, 0.05], 0.004).pave([x, 0.104, z - 0.27], [0.20, 0.008, 0.05], 0.004); H.en(M.acier).tuyau([[x - s * 0.06, 0.20, z + 0.13], [x - s * 0.30, 0.52, z + 0.13]], 0.030, { seg: 8 }).tuyau([[x - s * 0.06, 0.20, z - 0.13], [x - s * 0.30, 0.52, z - 0.13]], 0.030, { seg: 8 }); } });
    const boite = (n, t) => G.sur(N(n)).marque(20 + (t % 9)).dans(mat.ech(q.kc, q.kc, q.kc), () => conteneur(G, t % 5)), kb = mat.ech(q.kb, q.kb, q.kb); for (let j = 0; j < q.n; j++) { boite('cs' + j + '-' + i, j * 3 + i + 2); if (!i) boite('ce' + j, j * 2 + 1); }
    q.B.forEach((a, u) => { const f = (n, fn, e = kb) => { const H = G.sur(N(n + u + '-' + i)).marque(80 + u); H.dans(e, () => fn(H)); }; f('bt', brasTour); f('bb', brasBas); f('bh', brasHaut); f('bp', (H) => pince(H, q.kc), I); f('lf', (H) => { const [a, b] = q.S0; H.en(M.canon).pave([0, -0.05, 0], [a - 0.015, 0.05, b - 0.015], 0.012); H.en(M.acier); for (let z = -b + 0.10; z < b - 0.05; z += 0.13 * q.kc) H.pave([0, 0.002, z], [a * 0.82, 0.007, 0.022 * q.kc], 0.003); H.en(M.ambre); for (const s of [-1, 1]) H.pave([s * (a - 0.045), 0.004, 0], [0.018, 0.006, b - 0.05], 0.003); H.en(M.poli); for (const s of [-1, 1]) H.cyl([0, -0.9, s * b * 0.6], 0.09 * q.kc, 0.85, { seg: 14 }); }, I); }); });
  // l'esplanade a vécu : traces de pneus, huile, suie des tuyères, dalles rapiécées et fendues
  const usee = (x, mat) => { const r = hasard(7301), T3 = (c, a) => `rgba(${mat ? '236,128,0' : c},${a})`, n = (a, b) => a + (b - a) * r(); x.setLineDash([]); x.lineCap = 'round';
    for (let i = 0; i < 46; i++) { const l = n(0.7, 2.6), h = n(0.7, 2.2); x.fillStyle = T3(r() < 0.6 ? '20,22,26' : '150,140,128', n(0.22, 0.50)); x.fillRect(Math.round(n(-13, 34)), Math.round(n(-14, 9)), l, h); }
    for (let i = 0; i < 90; i++) { const a = n(-13, 34), b = n(-18, 10), d = n(0.25, 1.5), g = x.createRadialGradient(a, b, 0, a, b, d); g.addColorStop(0, T3(r() < 0.7 ? '8,8,10' : '110,52,22', n(0.6, 0.95))); g.addColorStop(0.6, T3('10,9,9', 0.22)); g.addColorStop(1, T3('10,9,9', 0)); x.fillStyle = g; x.fillRect(a - d, b - d, 2 * d, 2 * d); }
    for (let i = 0; i < 26; i++) { const a = n(-12, 30), b = n(1.5, 9), t = n(-0.35, 0.35), l = n(4, 13), c = n(-2.2, 2.2); for (const s of [-0.42, 0.42]) { x.strokeStyle = T3('4,4,5', n(0.65, 0.95)); x.lineWidth = n(0.09, 0.17); x.beginPath(); x.moveTo(a, b + s); x.quadraticCurveTo(a + l / 2, b + s + c, a + l, b + s + t * l); x.stroke(); } }
    for (let i = 0; i < 40; i++) { let a = n(-13, 34), b = n(-12, 9), t = n(0, TAU); x.strokeStyle = T3('6,6,8', 0.8); x.lineWidth = n(0.015, 0.035); x.beginPath(); x.moveTo(a, b); for (let k = 0; k < 7; k++) { t += n(-0.8, 0.8); a += Math.cos(t) * n(0.12, 0.4); b += Math.sin(t) * n(0.12, 0.4); x.lineTo(a, b); } x.stroke(); } };
  const sol = (() => { const RL = [-14, -53, 58, 64], S = peindreSol({ rect: [0, 0, 23, 24], zones: [], caniveaux: [[0, 7.2, 23, 0.12]], traces: [] }), K = 44, vers = (de, marques) => { const c = document.createElement('canvas'); c.width = RL[2] * K; c.height = RL[3] * K; const x = c.getContext('2d'); for (const u of [0, 23, 46]) for (const v of [-8, 16, 40]) x.drawImage(de, u * K, v * K, 23 * K, 24 * K); x.scale(K, K); x.translate(-RL[0], -RL[1]);
      // la chaussée : bitume lissé par les roues, bords jaunes, axe clair
      const rm = AIRES[0].R + 0.1 + LR / 2, pied = mat.pt(AIRES[0].P, [rm * Math.sin(TOUR[0]), 0, rm * Math.cos(TOUR[0])]), trace = (w, st) => { x.lineWidth = w; x.strokeStyle = st; x.setLineDash([]); x.beginPath(); x.moveTo(pied[0], pied[2]); x.bezierCurveTo(pied[0] + 1.5, pied[2] + 0.75, pied[0] + 1.6, 4.4, pied[0] - 2, 4.9); x.lineTo(-14, 5.2); x.stroke(); };
      { x.setTransform(1, 0, 0, 1, 0, 0); if (marques) { x.globalCompositeOperation = 'multiply'; x.fillStyle = 'rgb(118,128,148)'; x.fillRect(0, 0, c.width, c.height); x.globalCompositeOperation = 'source-over'; } x.scale(K, K); x.translate(-RL[0], -RL[1]); }
      usee(x, !marques); if (marques) { trace(2.14, 'rgba(182,138,30,.75)'); trace(2.0, 'rgb(27,30,34)'); } else trace(2.2, 'rgba(66,128,255,.6)'); return c; }; return { couleur: vers(S.couleur, true), props: vers(S.props, false), rect: RL }; })();

  // ── la vie
  const FROID = [0.72, 0.86, 1], BLANC = [1, 0.95, 0.86], CHAUD = [1, 0.56, 0.24], BLEU = [0.45, 0.66, 1], cle = { dir: [0.66, 0.27, -0.62], col: [8.2, 4.5, 2.4] }, teinte = [0.110, 0.088, 0.110], flaques = new Float32Array(24);
  function vol(q, s, t) {
    if (s >= LOIN) return null; const va = s < PART, k = q.k, sg = (va ? q.vient : q.va)[0] > 0 ? 1 : -1;
    // au loin il file droit ; il freine, propulseurs basculés, et descend à la verticale les derniers mètres
    const u = va ? 1 - ph(s, 0, 5.4) : ph(s, PART + 1.9, LOIN), d = (va ? u ** 2.6 : u ** 2.7) + 1.7 * u ** 9, L = va ? q.vient : q.va, haut = 1.55 * (va ? 1 - souple(ph(s, 4.0, POSE)) : souple(ph(s, PART, PART + 2.6))) * k, mo = L[1] * d ** 0.55, air = va ? cl((POSE - s) / 0.5) : ph(s, PART - 0.6, PART + 0.3);
    const bas = -0.13 * k * amorti(s, POSE, 3.4, 8), ber = 0.05 * k * air * Math.sin((TAU * 9 * t) / T + q.a * 3), capL = Math.atan2(va ? -L[0] : L[0], va ? -L[2] : L[2]); let dc = capL - q.a; while (dc > Math.PI) dc -= TAU; while (dc < -Math.PI) dc += TAU; const cap = q.a + dc * (va ? doux(ph(d, 0.0, 0.10)) : doux(ph(s, PART + 1.7, PART + 5.2)));
    const tang = va ? -0.15 * Math.sin(Math.PI * cl(ph(s, 2.4, 5.8))) : 0.16 * doux(ph(s, PART + 2.4, PART + 4.4)), roul = 0.010 * air * Math.sin((TAU * 7 * t) / T + q.a) + (va ? 0 : 0.20 * Math.sin(Math.PI * ph(s, PART + 1.0, PART + 4.8)) * -Math.sign(dc));
    const O = mat.mul(mat.pos(q.o[0] + L[0] * d, q.o[1] + mo + haut + ber, q.o[2] + L[2] * d), mat.mul(mat.ry(cap), mat.mul(mat.rx(tang), mat.mul(mat.rz(roul), mat.pos(0, 0, q.zr)))));
    return { O, bas, d, air, haut: haut + mo, pousse: air * (va ? 0.5 + 0.5 * ph(s, 2.6, 4.8) : 1 - 0.4 * ph(s, PART + 3.6, LOIN)), croise: va ? cl(d * 9) : cl((s - PART - 2.6) / 1.4), bascule: va ? 1.25 * doux(ph(d, 0.015, 0.16)) : 1.25 * doux(ph(s, PART + 2.6, PART + 5.2)), sorti: va ? souple(ph(s, 3.4, 5.2)) : 1 - souple(ph(s, PART + 1.0, PART + 2.6)) };
  }
  /** Un bras à l'instant s de son aire : il prend, lève, pivote, pose, revient. Rend le repère de sa pince. */
  const passe = (a, b, u, h) => { const w = souple(ph(u, 0.25, 0.88)), m = (c) => mix(a[c], b[c], w); return { t: m('t'), r: m('r'), y: m('y') + h * souple(ph(u, 0, 0.40)) * (1 - souple(ph(u, 0.60, 1))), c: m('c'), p: a.p * (1 - doux(ph(u, 0, 0.3))) + b.p * doux(ph(u, 0.7, 1)) }; };
  function bras(E, q, a, n, s) {
    const e = (s - PRISE) / BAT, j = Math.floor(e), g = a.G[Math.max(0, Math.min(q.n - 1, j))], g1 = a.G[Math.max(0, Math.min(q.n - 1, j + 1))], x = (e - j) * BAT, h = 0.35 + 0.62 * q.kb; let c;
    if (j < 0) c = passe(a.P, g.A, ph(s, PRISE - 2.8, PRISE - 0.05), 0.5 * q.kb); else if (j >= q.n) c = a.P; else if (x < LACHE) c = passe(g.A, g.Z, ph(x, 0.14, LACHE - 0.06), h); else c = j === q.n - 1 ? passe(g.Z, a.P, ph(x, LACHE + 0.12, BAT), 0.4 * q.kb) : passe(g.Z, g1.A, ph(x, LACHE + 0.12, BAT - 0.04), h * 0.8);
    const k = q.kb, Pi = mat.mul(mat.pos(a.b[0] + Math.sin(c.t) * c.r, a.b[1] + c.y, a.b[2] + Math.cos(c.t) * c.r), mat.mul(mat.ry(c.c), mat.rx(c.p))), w = v3.sub(mat.pt(Pi, [0, HP, 0]), a.b), To = mat.mul(mat.pos(...a.b), mat.ry(Math.atan2(w[0], w[2]))), r = Math.hypot(w[0], w[2]), y = w[1] - HB * k, L = LB * k, d = Math.min(1.998 * L, Math.hypot(r, y)), e1 = Math.atan2(y, r) + Math.acos(d / (2 * L)), cx = L * Math.cos(e1), cy = L * Math.sin(e1);
    E.met(N('bt' + n), To).met(N('bb' + n), mat.mul(To, mat.mul(mat.pos(0, HB * k, 0), mat.rx(-e1)))).met(N('bh' + n), mat.mul(To, mat.mul(mat.pos(0, HB * k + cy, cx), mat.rx(-Math.atan2(y - cy, r - cx))))).met(N('bp' + n), Pi); return Pi;
  }
  function pose(t, E) {
    AIRES.forEach((q, i) => {
      const s = tour(t - q.dt, T), k = q.k, v = vol(q, s, t), vu = ph(s, 0, 1.4) * (1 - ph(s, LOIN - 1.4, LOIN)),  e = v ? mat.mul(v.O, mat.pos(0, v.bas, 0)) : HORS;
      E.met(N('na' + i), e, [0.15 + 2.2 * (v ? v.croise : 0)]).met(N('pi' + i), v ? mat.mul(v.O, mat.pos(0, 0.52 * k * (1 - v.sorti), 0)) : HORS);
      // la proue s'abat, touche, et se relève
      const ou = s < 16 ? souple(ph(s, ...OUVRE)) : 1 - souple(ph(s, ...FERME)), th = mix(-Math.PI / 2, q.th, ou) - 0.02 * amorti(s, OUVRE[1], 6, 34); E.met(N('po' + i), v ? mat.mul(e, mat.mul(mat.pos(0, YP * k, ZN * k), mat.rx(th))) : HORS);
      // les propulseurs, et leur souffle
      NAC.forEach((p, j) => { const n = N('pr' + j + '-' + i); if (!v) return E.met(n, HORS); const B = mat.mul(e, mat.mul(mat.pos(p[0] * k, p[1] * k, p[2] * k), mat.rx(v.bascule))); E.met(n, B, [0.10 + 1.6 * v.pousse]); if (v.pousse < 0.02) return;
        const o = mat.pt(B, [0, -0.66 * k, 0]), D = mat.dir(B, [0, -1, 0]), lg = Math.min(2.6 * k, v.d > 0.02 ? 99 : (o[1] - q.o[1]) + 0.1) * (0.94 + 0.06 * Math.sin((TAU * 241 * t) / T + j * 2)); if (i < 2 || j < 2) { E.trait(o, v3.add(o, v3.mul(D, lg)), 0.34 * k, BLEU, 2.4 * v.pousse, 3); E.trait(o, v3.add(o, v3.mul(D, lg * 0.6)), 0.20 * k, [0.86, 0.94, 1], 2.6 * v.pousse, 3); } E.halo(o, (0.9 + 3 * v.d) * k, BLEU, 0.8 * v.pousse * vu); });
      // les conteneurs, les bras, les ascenseurs
      const av = (x) => { let c = 0; for (let j = 0; j < q.n; j++) c += souple(ph(x, PRISE + j * BAT + 1.0, PRISE + j * BAT + 2.6)); return c; }, demi = (a, j, Q) => (a.G[j].inv ? mat.mul(Q, mat.ry(Math.PI)) : Q), fond = -q.hc - 0.14 * q.kc;
      q.B.forEach((a, u) => { const n = u + '-' + i, Pi = bras(E, q, a, n, s), sous = mat.mul(Pi, mat.pos(0, -q.hc, 0)); const y = fond * (a.entre ? (s < 15 ? 1 - souple(ph(s, 2.6, 6.0)) : souple(ph(s, 26.6, 29.0))) : souple(ph(s, 22.6, 25.2)) - souple(ph(s, 30.0, 32.6))); E.met(N('lf' + n), a.lift(y));
        for (let j = 0; j < q.n; j++) { const g = PRISE + j * BAT;
          if (!a.entre) E.met(N('cs' + j + '-' + i), s < POSE + 0.4 || s > 25.3 ? HORS : s < g + 0.12 ? cadre(q.S, q.dp - q.cale * (1 - souple(ph(s, 9.5, 11.2))) - (j - av(s)) * q.pas) : s < g + LACHE + 0.04 ? sous : demi(a, j, a.lift(y + 0.012, j)));
          else E.met(N('ce' + j), s < 1 || s > FERME[1] + 0.2 ? HORS : s < g + 0.12 ? a.lift(y + 0.012, j) : s < g + LACHE + 0.04 ? sous : demi(a, j, cadre(q.I, mix(q.di, q.I.l - 0.58 * q.kc - 0.06 - j * q.pas, doux(ph(s, g + LACHE + 0.15, g + LACHE + 2.2)))))); }
        if (!i) E.lampe(mat.pt(a.lift(-0.55), [0, 0, 0]), 3.2, FROID, 5 + 7 * cl(-y), 0); });
      // les feux de l'aire : verts quand elle est libre, orange et tournants quand un cargo est là
      const libre = ph(s, LOIN, LOIN + 0.6) * (1 - ph(s, T - 0.6, T)), allume = ph(s, 0, 0.6) * (1 - ph(s, LOIN - 0.6, LOIN)), vient = s < POSE + 0.6 || (s > PART - 1.6 && s < PART + 3); E.met(N('fv' + i), I, [0.03 + 0.9 * libre]); for (let j = 0; j < 4; j++) { const c = tour(1.5 * t - j / 4, 1); E.met(N('fo' + i + j), I, [0.03 + 1.3 * allume * (vient ? Math.exp(-c * 4) : 0.35)]); }
      if (!v) return;
      if (v.croise > 0.02) { const o = mat.pt(e, [0, 3.1 * k, (-ZS - 2.8) * k]), ar = mat.dir(e, [0, 0, -1]); for (const x of [-2.98 * k, 2.98 * k]) { const o = mat.pt(e, [x, 3.34 * k, (-ZS - 2.7) * k]); E.trait(o, v3.add(o, v3.mul(ar, 4.2 * k)), 0.5 * k, [1, 0.66, 0.38], 1.5 * v.croise, 3); } E.halo(o, (1.6 + 4 * v.d) * k, CHAUD, 0.9 * v.croise * vu); }
      const nz = mat.pt(e, [0, 2.55 * k, 5.1 * k]); if (v.air > 0.02) E.halo(nz, (0.7 + 3 * v.d) * k, BLANC, 0.6 * v.air * vu);
      if (i === 0) { const g = v.pousse; if (g > 0.05) for (const [x, y, z] of [NAC[0], NAC[1]]) E.lampe(mat.pt(e, [x * 0.9, y - 1.3, z]), 6.5, BLEU, 26 * g * cl(1 - v.d * 14), 0.05);
        if (ou > 0.02) { E.lampe(mat.pt(e, [0, 1.7, ZS - 0.5]), 4.6, BLANC, 15 * ou, 0.05); E.lampe(mat.pt(e, [0, 1.5, 0]), 3.6, BLANC, 9 * ou, 0); } }
    });
    AFFUTS.forEach(([P, y], i) => E.met(N('to' + i), mat.mul(P, mat.ry(y + 0.24 * Math.sin((TAU * (1 + (i % 2)) * t) / T + i * 1.9)))));
    { const p = mat.pt(MUR, [16.2, 1.6, 1.9]), p2 = mat.pt(MUR, [26.4, 1.6, 2.2]); E.lampe(p, 5.5, BLANC, 20, 0.04); E.lampe(p2, 5.0, BLANC, 16, 0.03); E.lampe([-6.0, 4.6, 1.2], 8.0, FROID, 20, 0); E.lampe([8.2, 4.6, 2.6], 8.5, BLANC, 22, 0); }
    for (const [x, z, h, a] of MATS) E.halo([x + Math.sin(a) * 0.25, h, z + Math.cos(a) * 0.25], 0.7, FROID, 0.16);
    flaques.set([0, 0, 90, 1]);
  }

  // ── la poussière et la vapeur chassées par le souffle, les étincelles des patins
  const VAP = [0.66, 0.46, 0.36], FRO = [0.52, 0.54, 0.62], pl = (r) => (r() - 0.5) * 2, bouffees = [], gerbes = [], fen = (q, a, b, x) => { const t0 = tour(q.dt + a, T); bouffees.push({ t0, t1: t0 + b - a, ...x }); };
  AIRES.forEach((q, i) => { const k = q.k, nb = (n) => Math.round(n * (i ? 0.35 : 1)), rond = (t, r) => { const p = NAC[Math.floor(r() * 4)]; return mat.pt(q.P, [p[0] * k + pl(r) * 0.3 * k, 0.1, p[2] * k + q.zr + pl(r) * 0.3 * k]); }, chasse = (a, b, h) => (t, r) => { const w = r() * TAU, u = (a + b * r()) * k; return [u * Math.cos(w), h * r() * k, u * Math.sin(w)]; };
    // le souffle frappe l'aire : une nappe rapide au ras du sol, puis le bourrelet qui roule vers le bord et s'enroule ; à l'arrivée il forcit à mesure que le cargo descend
    const sortie = (a, b, h) => (t, r) => { const w = r() * TAU, u = (a + b * r()) * k; return [u * Math.cos(w), h * r() * k, u * Math.sin(w)]; };
    for (const [de, a, f] of [[5.0, POSE - 0.9, 0.6], [6.0, POSE + 0.15, 1], [PART - 0.2, PART + 1.9, 1.15]]) {
      fen(q, de, a, { n: nb(110 * f), o: rond, v: sortie(7.5, 3.5, 0.15), vie: 1.0, r0: 0.12 * k, r1: 0.75 * k, monte: 0.05, frein: 1.5, col: VAP, a: 0.55 });
      fen(q, de + 0.15, a + 0.2, { n: nb(150 * f), o: rond, v: sortie(6.2, 1.8, 0.35), vie: 2.5, r0: 0.22 * k, r1: 1.35 * k, monte: 0.30, frein: 1.35, col: VAP, a: 0.50 });
    }
    // la vapeur des vérins : quatre jets secs, de côté, quand le train s'écrase
    for (const w of [0, 1, 4, 5]) { const [x, z] = PIEDS[w], D = mat.dir(q.P, [Math.sign(x), 0, 0]); fen(q, POSE + 0.05, POSE + 0.95, { n: nb(44), o: () => mat.pt(q.P, [x * 1.12 * k, 0.55 * k, z * k + q.zr]), v: (t, r) => { const u = (3.0 + 7.5 * r()) * k; return [D[0] * u + pl(r) * 0.5 * k, (0.35 * pl(r) - 0.3) * k, D[2] * u + pl(r) * 0.5 * k]; }, vie: 0.75, r0: 0.05 * k, r1: 0.52 * k, monte: 0.25, frein: 2.6, col: FRO, a: 0.42 }); }
    if (i < 2) { const t0 = tour(q.dt + POSE, T); gerbes.push({ t0, t1: t0 + 0.08, n: i ? 40 : 120, vie: 0.7, taille: 1.1, force: 1, trainee: 0.035, o: (t, r) => { const [x, z] = PIEDS[Math.floor(r() * 6)]; return mat.pt(q.P, [x * k, 0.05, z * k + q.zr]); }, v: (t, r) => [pl(r) * 3.6 * k, 0.8 + 2 * r(), pl(r) * 3.6 * k] }); } });
  if (np > 1020) throw new Error('trop de pièces : ' + np);
  return { T, matieres: TABLE, noms, vue: VUE, recul: RECUL, decor: quai.decor, cible: CIBLE, ech: ECH, fixe: F.fini(), mobile: G.fini(), sol, neon: [2.3, -900, 0], froid: [0.13, 0.18, 0.30], cle, brume: [0, 0.0015], voile: 0.055, hautReflet: 5, boite: [-15, 26, 9, -24, 9], penombre: 0.10, rayonAO: 0.42, teinte, expo: 1.0, flaques, etincelles: etincelles(T, gerbes, (x, z) => { for (const q of AIRES) if (Math.hypot(x - q.o[0], z - q.o[2]) < q.R) return q.o[1]; return 0; }), fumees: fumees(T, bouffees), pose };
}
/** Le paysage, à charger avant la scène ; sans lui, le fond reste noir. */
export async function paysage() { try { const i = new Image(); i.src = new URL('./decor-quai.webp', import.meta.url).href; await i.decode(); quai.decor = i; } catch { quai.decor = null; } return quai; }
