// Chantier : on répare la muraille de la colonie, la nuit. Un portique sur chenilles, à cheval sur le mur, mord le panneau de blindage éventré et l'arrache de ses rainures ;
// par la brèche on voit la plaine qui brûle. Un panneau neuf descend, tombe dans les rainures et s'y encastre ; deux bras et deux ROBX le soudent, sa rampe s'allume, puis l'engin avance
// jusqu'à la brèche suivante. À gauche le mur est réparé, à droite il attend. Cycle de 16 s : l'engin reste au milieu de l'image, c'est la colonie qui défile d'une travée ; chaque travée
// est donc celle d'à côté, un cycle plus tôt ou plus tard, et la boucle se referme seule.
import { Forge, mat, v3 } from './forge.js';
import { peindreSol, brasRobot } from './hall.js';
import { cl, doux, etincelles, fumees, hasard, mix, ph, souple } from './gestes.js';
import { roche } from './roche.js';
import { coulee } from './embleme.js';
import { M as M0, MATIERES } from './matieres.js';
import { deplier } from './plis.js';
import { ROBX } from './robx.js';
import { TOURELLE } from './tourelle.js';
import { HORDE } from './horde.js';

// la table commune est pleine : la muraille prend, pour cette scène seule, la place des aliments de la Cuisine. Ses travées portent la même marque (elles défilent), que le moteur
// tient pour neuve : leur usure est donc réglée plus fort. [couleur, rugosité], [métal, usure, motif, réglage]
const PROPRES = { soupe: ['mbeton', [0.175, 0.182, 0.192, 0.55], [0.1, 2.6, 2, 0]], fruit: ['mnuit', [0.062, 0.088, 0.122, 0.42], [0.1, 2.6, 2, 0]], verdure: ['mambre', [0.62, 0.25, 0.020, 0.44], [0, 2.7, 2, 0]], racine: ['dalle', [0.082, 0.088, 0.098, 0.56], [0.1, 1.9, 2, 0]], vert: ['braiseb', [1.0, 0.20, 0.03, 0.4], [0, 0, 5, 1.0]], pleurote: ['suie', [0.020, 0.018, 0.017, 0.80], [0.2, 1.2, 2, 0]] };
const M = { ...M0 }, TABLE = { B: MATIERES.B.slice(), P: MATIERES.P.slice() }; for (const [k, [n, b, p]] of Object.entries(PROPRES)) { M[n] = M0[k]; TABLE.B.set(b, M0[k] * 4); TABLE.P.set(p, M0[k] * 4); }

const T = 16, TAU = 2 * Math.PI, BETA = 0.24, L0 = mat.ry(-BETA), W = (x, y, z) => mat.pt(L0, [x, y, z]), I = mat.pos(0, 0, 0), HORS = mat.mul(mat.pos(0, -30, 0), mat.ech(0, 0, 0)); // le mur : x le long, z vers la colonie
const P = 5.8, H = 3.0, OUV = 2.35, KS = [-2, -1, 0, 1, 2, 3, 4], SOL = -0.7; // une travée ; hauteur du mur ; demi-ouverture entre deux piliers ; les travées dessinées ; la plaine
const MORD = 1.35, RIPE = 2.9, CHUTE = 6.2, HAUT = 1.55, CHOC = CHUTE + Math.sqrt(HAUT / 7), LACHE = 11.7, SOUDE = [7.7, 10.6], SOUDB = [8.3, 11.2], ALLUME = 12.0, ROULE = [13.3, 15.8];
const tremble = (t, t0, f, a) => (t < t0 ? 0 : Math.exp(-(t - t0) * f) * Math.sin((t - t0) * a)), avance = (t) => P * souple(ph(t, ...ROULE)), XK = (k, t) => k * P - avance(t);
const coups = [[1.75, 0.035], [2.2, 0.05], [2.6, 0.07]], tire = (t) => { let y = 0; for (const [a, d] of coups) y += d * doux((t - a) / 0.07); return y; };
const KT = 0.62, BOUT = [1.28, 0.66, 0.105], LOIN = [[0.9, -26, 1], [2.3, 14, 0.7], [3.0, -8, 1.3], [5.2, 30, 0.9], [6.1, -18, 0.8], [8.4, 4, 1.1], [9.7, 38, 1], [11.2, -30, 1.2], [12.5, 10, 0.8], [14.1, -12, 1], [15.0, 22, 1.2]];
const NR = 16, LR = 0.33, RR = 0.150, PASR = (4 * LR + TAU * RR) / NR; // les chenilles des ROBX
const VUE = [0.115, 0.02], RECUL = 14, CIBLE = [1.7, 1.85, 0.4], ECH = 0.0142;
/** Où est la tête du portique : zéro quand elle tient un panneau à sa place. */
const tete = (t) => (t < MORD ? 6 * (1 - souple(ph(t, 0.05, 1.25))) : t < RIPE ? tire(t) + 0.006 * Math.sin(t * 90) * ph(t, 1.6, 2.6) : t < 4.1 ? tire(RIPE) + 6 * ph(t, RIPE, 3.75) ** 1.7 : t < CHUTE ? mix(6, HAUT, souple(ph(t, 4.15, 5.7))) : t < CHOC ? HAUT - 7 * (t - CHUTE) ** 2 : t < LACHE ? 0.05 * Math.abs(tremble(t, CHOC, 9, 26)) : 6 * souple(ph(t, LACHE + 0.2, 13.1)));
const secousse = (t) => 0.045 * tremble(t, CHOC, 6, 44) + 0.018 * tremble(t, RIPE, 5, 40) + 0.010 * tremble(t, MORD, 8, 50);

// ── les ROBX, les mêmes qu'à l'Excavation
const PEAU = { 5: M.nuit, 6: M.canon, 7: M.neon, 8: M.verre, 9: M.ambre, 10: M.noir, 13: M.blindage, 14: M.orange, 15: M.laiton, 22: M.danger }, lus = {};
function sculpte(G, nom) { const { S, I: K } = (lus[nom] ??= (() => { const o = deplier(ROBX[nom]), { S, I } = o; for (let i = 0; i < I.length; i += 3) { const [a, b, c] = [S[I[i]], S[I[i + 1]], S[I[i + 2]]], n = v3.cross(v3.sub(b[0], a[0]), v3.sub(c[0], a[0])); for (const p of [a, b, c]) p[1] = v3.add(p[1], n); } return o; })()), N = S.map(([p, n, m, e]) => { G.en(PEAU[m] ?? M.acier); return G.sommet(p, n, e * 0.9); }); for (let i = 0; i < K.length; i += 3) G.tri(N[K[i]], N[K[i + 1]], N[K[i + 2]]); }
/** La tourelle de défense du jeu, celle du replay ; canons vers x. */
const PT = { 5: M.blindage, 6: M.canon, 7: M.neon, 8: M.verre, 9: M.nuit, 13: M.clair, 15: M.acier, 22: M.danger }, vus = {};
function tourelle(G, nom, k) { const o = (vus[nom] ??= (() => { const d = deplier(TOURELLE[nom]), { S, I } = d; for (let i = 0; i < I.length; i += 3) { const [a, b, c] = [S[I[i]], S[I[i + 1]], S[I[i + 2]]], n = v3.cross(v3.sub(b[0], a[0]), v3.sub(c[0], a[0])); for (const p of [a, b, c]) p[1] = v3.add(p[1], n); } return d; })()), N = o.S.map(([p, n, m, e]) => { G.en(PT[m] ?? M.acier); return G.sommet(v3.mul(p, k), v3.nrm(n), e * 0.9); }); for (let i = 0; i < o.I.length; i += 3) G.tri(N[o.I[i]], N[o.I[i + 1]], N[o.I[i + 2]]); }
const os = (A, B) => { const X = v3.nrm(v3.sub(B, A)); let Z = v3.cross(X, [0, 1, 0.001]); if (v3.len(Z) < 0.03) Z = v3.cross(X, [0.6, 0.2, 0.77]); Z = v3.nrm(Z); return mat.base(X, v3.cross(Z, X), Z, A); };
function coude(S, B, a, b, pole) { const v = v3.sub(B, S), l = v3.len(v) || 1e-4, D = Math.max(Math.abs(a - b) + 1e-3, Math.min(a + b - 1e-3, l)), e = v3.mul(v, 1 / l), c = (a * a + D * D - b * b) / (2 * a * D), s = Math.sqrt(Math.max(0, 1 - c * c)), p = v3.nrm(v3.sub(pole, v3.mul(e, v3.dot(pole, e)))); return v3.add(S, v3.add(v3.mul(e, a * c), v3.mul(p, a * s))); }

// ── la horde : elle vient de l'horizon jusqu'au pied du mur, où le barrage la fauche. Tout y dépend de l'âge : une bête de la rangée suivante est la même, un cycle plus tard,
// et l'engin a avancé d'une travée entre-temps ; la boucle se referme donc seule.
const FOULEES = 22, TB1 = 1.45, LG = FOULEES * 1.31 * TB1, NRG = 6, NCH = 4, ZMORT = -21, HB = SOL + 1.5; // foulées par cycle, taille des Grouillants, chemin par cycle, rangées par cycle, cycles de marche
const TITANS = [{ x: 1, td: 4.6, zm: -62, cap: -0.75, s: 5.2 }, { x: -22, td: 10.4, zm: -70, cap: 0.80, s: 5.0 }, { x: 38, td: 14.0, zm: -66, cap: -0.70, s: 5.4 }, { x: -58, td: 7.0, zm: -78, cap: 0.75, s: 5.6 }], NTI = 4, PASB = 4; // le pas du Béhémoth : quatre foulées par cycle
const PEAUB = [M.bpeau, M.bchitine, M.bcorne, M.bglande, M.braiseb, M.bpeau, M.bglande, M.suie];
function bete(G, { m, e, i, p, g }, sur, ech = 1, O = [0, 0, 0], cap = 0) { // `g` : l'os que suit chaque point ; sans lui, une pose figée
  const n = i.length / 3, c = Math.cos(cap) * ech, s = Math.sin(cap) * ech, P0 = m.map((_, v) => { const [x, y, z] = [p[v * 3], p[v * 3 + 1], p[v * 3 + 2]]; return [O[0] + x * c + z * s, O[1] + y * ech, O[2] - x * s + z * c]; }), FN = [], par = m.map(() => []);
  for (let t = 0; t < n; t++) { const [a, b, d] = [0, 1, 2].map((k) => P0[i[t * 3 + k]]); FN.push(v3.cross(v3.sub(b, a), v3.sub(d, a))); for (let k = 0; k < 3; k++) par[i[t * 3 + k]].push(t); }
  const U = FN.map((f) => v3.nrm(f)), vu = new Map(); for (let t = 0; t < n; t++) { const q = [0, 1, 2].map((k) => { const v = i[t * 3 + k]; let N = [0, 0, 0]; for (const o of par[v]) if (v3.dot(U[o], U[t]) > 0.15) N = v3.add(N, FN[o]); N = v3.nrm(N); const cle = v + '/' + N.map((x) => Math.round(x * 9)); if (!vu.has(cle)) { if (g) sur(g[v]); G.en(PEAUB[m[v]] ?? M.bpeau); vu.set(cle, G.sommet(P0[v], N, e[v] / 63)); } return vu.get(cle); }); G.tri(...q); }
}
/** La pose d'un os entre deux images de son mouvement ; u en images. */
const image = (K, n, k, u, boucle) => { const L = K.length, a = boucle ? ((Math.floor(u) % L) + L) % L : Math.min(L - 1, Math.floor(u)), b = boucle ? (a + 1) % L : Math.min(L - 1, a + 1), f = u - Math.floor(u), A = K[a], B = K[b], o = k * 12, m = new Array(12); for (let i = 0; i < 12; i++) m[i] = A[o + i] + (B[o + i] - A[o + i]) * f; return m; };
const N90D = Math.PI / 2, DEPOT = 5.6;
const BARRAGE = (() => { const q = hasard(99), L = []; for (let r = 0; r < NRG; r++) for (let i = 0; i < 4; i++) L.push([((r + 1) * T) / NRG - 0.45 + 0.5 * q(), -7 + 7.5 * i + 5 * q(), ZMORT + 1 + 4 * q()]); return L; })();
/** Ce que l'œil voit de la plaine : par-dessus le mur, par la travée ouverte, par les trous des panneaux suivants. */
const OEIL = (() => { const [a, b] = VUE, A = [-Math.sin(b) * Math.cos(a), -Math.sin(a), -Math.cos(b) * Math.cos(a)], o = v3.sub(W(...CIBLE), v3.mul(A, RECUL)), c = Math.cos(BETA), s = Math.sin(BETA); return [o[0] * c - o[2] * -s, o[1], o[0] * -s + o[2] * c]; })();
const visible = (x, y, z, t) => { const u = OEIL[2] / (OEIL[2] - z), xw = mix(OEIL[0], x, u), yw = mix(OEIL[1], y, u); if (xw < -11 || xw > 13) return false; return yw > H - 0.02 || (t > RIPE && t < CHOC + 0.1 && Math.abs(xw) < OUV + 0.1) || [0, 1, 2].some((k) => Math.hypot((xw - XK(k, t) - CX) / 1.75, (yw - CY) / 1.35) < 1); };

// ── le panneau éventré : une tôle épaisse que l'explosion a percée ; ses lèvres sont retroussées vers nous
const CX = 0.12, CY = 1.55, NT = 168;
const LEVRE = (() => { const q = hasard(77), D = []; let a = 0; while (a < TAU - 0.2) { const l = 0.34 + 0.78 * q() ** 1.5; D.push([a, l, 0.25 + 0.75 * q(), 0.35 + 0.9 * q(), 0.3 + 0.4 * q()]); a += l; } const f = TAU / a; return Array.from({ length: NT }, (_, i) => { const th = (i / NT) * TAU, d = D.find(([s, l]) => th >= s * f && th < (s + l) * f) || D[0], u = (th - d[0] * f) / (d[1] * f), dent = (u < d[4] ? u / d[4] : (1 - u) / (1 - d[4])) ** 0.8 * d[2]; return { th, dent, r: 1.20 - 0.50 * dent + 0.06 * q() + 0.10 * Math.sin(th * 2 + 1), c: d[3], n: 0.10 * Math.sin(th * 5) + 0.07 * Math.sin(th * 11 + 2) + 0.05 * (q() - 0.5) }; }); })();
function tole(G, z0, ech, retrousse, ep, choix, braise) {
  const q = hasard(31), NS = 13, br = Array.from({ length: NT * (NS + 1) }, () => q() - 0.5), P3 = (i, j) => { const l = LEVRE[i % NT], c = Math.cos(l.th), s = Math.sin(l.th), u = (j / NS) ** 1.6, hx = CX + c * 1.28 * l.r * ech, hy = CY + s * 0.98 * l.r * ech, kx = c > 0 ? (2.50 - CX) / c : (-2.50 - CX) / c, ky = s > 0 ? (2.96 - CY) / s : (0.04 - CY) / s, k = Math.min(Math.abs(kx || 1e9), Math.abs(ky || 1e9)), bx = CX + c * k, by = CY + s * k;
    const x = mix(hx, bx, u), y = mix(hy, by, u), d = Math.hypot(x - hx, y - hy), pli = br[(i % NT) * (NS + 1) + j], bord = 1 - doux((u - 0.8) / 0.2); return { n: l.n * 2.2, p: [x + c * 0.16 * retrousse * l.dent * Math.exp(-d / 0.3), y + s * 0.14 * retrousse * l.dent * Math.exp(-d / 0.3), z0 + bord * (retrousse * (0.12 + 0.70 * l.dent * l.c) * Math.exp(-d / 0.24) + 0.16 * retrousse * Math.exp(-((d / 0.8) ** 2)) + pli * 0.13 * Math.exp(-d / 0.7) * Math.min(1, j))], d, pli }; };
  const V = []; for (let i = 0; i < NT; i++) { V.push([]); for (let j = 0; j <= NS; j++) V[i].push(P3(i, j)); }
  const face = (A, e) => { const n = v3.cross(v3.sub(A[1], A[0]), v3.sub(A[2], A[0])); if (v3.len(n) < 1e-9) return; const N = v3.nrm(n), s = A.map((p, k) => G.sommet(p, N, e[k])); G.tri(...s); };
  if (braise) { G.en(M.chaud); for (let i = 0; i < NT; i++) { const a = V[i], b = V[(i + 1) % NT], g = (o, w) => v3.add(v3.mix(o[0].p, o[1].p, w), [0, 0, 0.008]); const A = [g(a, -0.03), g(a, 0.9 + a[1].pli), g(b, 0.9 + b[1].pli), g(b, -0.03)]; face([A[0], A[1], A[2]], [0, 0, 0]); face([A[0], A[2], A[3]], [0, 0, 0]); } return; }
  for (let i = 0; i < NT; i++) { const a = V[i], b = V[(i + 1) % NT], ar = (o) => v3.add(o.p, [0, 0, -ep]); for (let j = 0; j < NS; j++) { const Q = [a[j], a[j + 1], b[j + 1], b[j]], e = Q.map((o) => Math.exp(-o.d / 0.12) * 0.9), d = Q[0].d + Q[0].n + Q[0].pli * 0.10; G.en(choix(d)); face([Q[0].p, Q[1].p, Q[2].p], [e[0], e[1], e[2]]); face([Q[0].p, Q[2].p, Q[3].p], [e[0], e[2], e[3]]); if (j < 8) { G.en(M.canon); face([ar(Q[0]), ar(Q[2]), ar(Q[1])], [0, 0, 0]); face([ar(Q[0]), ar(Q[3]), ar(Q[2])], [0, 0, 0]); } }
    G.en(M.acier); face([a[0].p, b[0].p, ar(b[0])], [1, 1, 1]); face([a[0].p, ar(b[0]), ar(a[0])], [1, 1, 1]); }
}
const deux2 = [-1, 1], oreilles = (G, m) => { for (const x of [-1.25, 1.25]) { G.en(m).boite([x, H + 0.13, 0], [0.24, 0.15, 0.10], 0.03); G.en(M.acier).cyl([x, H + 0.16, 0], 0.085, 0.13, { axe: 'z', seg: 24 }); } };
function epave(G) {
  tole(G, 0.24, 1, 1, 0.05, (d) => (d < 0.06 ? M.canon : d < 0.34 ? M.suie : d < 0.52 ? M.rouille : M.mbeton)); tole(G, -0.12, 0.86, 0.35, 0.04, (d) => (d < 0.9 ? M.suie : M.canon));
  // le cadre tient encore, ses nervures sont rompues
  G.en(M.mnuit); for (const s of [-1, 1]) { G.boite([s * 2.42, H / 2, 0], [0.12, H / 2 - 0.01, 0.27], 0.03); G.boite([0, s < 0 ? 0.13 : H - 0.13, 0], [2.32, 0.12, 0.28], 0.03); }
  for (const [x, y, l, r] of [[-1.95, 0.95, 0.42, 0.10], [-1.98, 2.10, 0.40, -0.12], [2.02, 1.10, 0.36, -0.14], [2.0, 2.25, 0.38, 0.09]]) G.en(M.mambre).dans([x, y, 0.33], [0, x < 0 ? -0.25 : 0.25, r], () => G.boite([0, 0, 0], [l, 0.075, 0.05], 0.02));
  G.en(M.acier); for (const s of [-1, 1]) for (let i = 0; i < 6; i++) G.vis([s * 2.42, 0.3 + i * 0.48, 0.27], 0.032, 'z'); oreilles(G, M.mambre);
}
/** Le panneau neuf : un bloc de blindage, son cadre, ses nervures, sa rampe éteinte. Zéro : au pied, au milieu. */
function neuf(G) {
  G.en(M.blindage).boite([0, H / 2, 0], [2.52, H / 2 - 0.01, 0.20], 0.04); G.en(M.clair).boite([0, 1.22, 0.215], [1.92, 0.86, 0.055], 0.05); G.en(M.nuit); for (const s of [-1, 1]) { G.boite([s * 2.20, H / 2, 0.215], [0.13, H / 2 - 0.06, 0.05], 0.03); G.boite([0, s < 0 ? 0.17 : H - 0.17, 0.215], [2.04, 0.12, 0.05], 0.03); }
  for (const x of [-1.28, 0, 1.28]) G.en(M.blindage).boite([x, 1.22, 0.285], [0.115, 0.84, 0.045], 0.035); for (const [x, y, h, m] of [[-0.64, 1.22, 0.78, M.blindage], [0.64, 1.50, 0.50, M.blindage], [0.64, 0.68, 0.24, M.nuit]]) { G.en(m).boite([x, y, 0.275], [0.46, h, 0.034], 0.06); for (const a of deux2) for (const b of deux2) G.en(M.acier).vis([x + a * 0.37, y + b * (h - 0.09), 0.309], 0.022, 'z'); } G.en(M.ouies).boite([1.62, 0.80, 0.272], [0.17, 0.26, 0.010], 0.006); G.en(M.ambre).boite([-1.62, 0.60, 0.274], [0.17, 0.055, 0.016], 0.012).boite([-1.62, 0.78, 0.274], [0.17, 0.055, 0.016], 0.012);
  G.en(M.canon).boite([0, 2.40, 0.215], [2.02, 0.155, 0.04], 0.025); G.en(M.acier); for (const s of [-1, 1]) for (let i = 0; i < 6; i++) G.vis([s * 2.20, 0.3 + i * 0.48, 0.265], 0.032, 'z'); for (let i = 0; i < 8; i++) G.vis([-1.82 + i * 0.52, 0.17, 0.265], 0.026, 'z'); for (const x of [-1.28, 0, 1.28]) for (const y of [0.50, 1.94]) G.vis([x, y, 0.33], 0.030, 'z');
  G.en(M.clair).boite([0, H + 0.005, 0], [2.0, 0.02, 0.15], 0.012); oreilles(G, M.ambre);
}

/** Le ciel : une nuit de guerre, peinte une fois. L'horizon rougeoie, la fumée monte des feux lointains. */
function ciel() {
  const L = 1396, H2 = 404, c = document.createElement('canvas'); c.width = L; c.height = H2; const x = c.getContext('2d'), q = hasard(4242), hz = H2 / 2 - (VUE[0] * RECUL) / ECH, lin = (y0, y1, st) => { const g = x.createLinearGradient(0, y0, 0, y1); st.forEach(([a, b]) => g.addColorStop(a, b)); return g; };
  x.fillStyle = lin(0, hz + 4, [[0, 'rgb(13,17,28)'], [0.45, 'rgb(34,31,40)'], [0.8, 'rgb(98,56,40)'], [1, 'rgb(176,92,44)']]); x.fillRect(0, 0, L, H2);
  const tache = (cx, cy, rx, ry, col, a) => { x.save(); x.translate(cx, cy); x.scale(rx, ry); const g = x.createRadialGradient(0, 0, 0, 0, 0, 1); g.addColorStop(0, `rgba(${col},${a})`); g.addColorStop(1, `rgba(${col},0)`); x.fillStyle = g; x.fillRect(-1, -1, 2, 2); x.restore(); };
  for (const [cx, w, a] of [[250, 210, 0.55], [640, 300, 0.75], [1010, 190, 0.60], [1290, 180, 0.5]]) { tache(cx, hz, w, 46, '255,150,60', a); tache(cx, hz + 2, w * 0.35, 16, '255,215,140', a); }
  // les fumées : des colonnes penchées par le vent, puis un plafond de nuages éclairé par-dessous
  for (const [cx, k] of [[215, 1], [590, 1.35], [700, 0.9], [985, 1.15], [1255, 1]]) for (let i = 0; i < 150; i++) { const u = q(), h = u * hz * 1.25, w = (5 + 40 * u) * k; tache(cx + 70 * u * u * k + (q() - 0.5) * w * 1.5, hz - h, w * (0.5 + 0.6 * q()), w * (0.35 + 0.4 * q()), q() < 0.30 * (1 - u) ? '205,104,52' : '17,14,19', 0.24); }
  for (let i = 0; i < 260; i++) { const y = q() * hz * 0.75; tache(q() * L, y, 50 + 130 * q(), 5 + 16 * q(), q() < 0.25 + 0.4 * (y / hz) ? '150,82,52' : '16,17,25', 0.13); }
  { const d = document.createElement('canvas'); d.width = L; d.height = H2; const y = d.getContext('2d'); y.filter = 'blur(2.5px)'; y.drawImage(c, 0, 0); x.drawImage(d, 8, 8, L - 16, H2 - 16, 0, 0, L, H2); } // la trame des dégradés empilés se verrait
  // deux lignes de crêtes
  for (const [b, amp, col, f] of [[13, 15, 'rgb(74,44,38)', 0.011], [4, 9, 'rgb(38,26,27)', 0.023]]) { x.fillStyle = col; x.beginPath(); x.moveTo(0, H2); for (let i = 0; i <= L; i += 3) x.lineTo(i, hz + 3 - b * 0.4 - amp * (0.5 + 0.32 * Math.sin(i * f + b) + 0.22 * Math.sin(i * f * 2.7 + 1) + 0.10 * Math.sin(i * f * 7.3) + 0.05 * Math.sin(i * f * 17))); x.lineTo(L, H2); x.fill(); }
  x.fillStyle = lin(hz, H2, [[0, 'rgb(92,58,42)'], [0.18, 'rgb(70,48,38)'], [1, 'rgb(44,33,30)']]); x.fillRect(0, hz + 2, L, H2); return c;
}

export function chantier() {
  const F = new Forge(), G = new Forge(); let np = 1; const noms = {}, N = (n) => (noms[n] ??= np++), X = { axe: 'x' }, Z = { axe: 'z' }, deux = [-1, 1];
  F.m = L0; F.sur(0);

  // ── une travée de la colonie : le pilier de droite, le seuil, les dalles, la plaine ; toutes pareilles, elles défilent
  const cote = (G2, x, fn) => G2.dans(mat.base([0, 0, 1], [0, 1, 0], [-1, 0, 0], [x, 0, 0]), fn); // un profil (z, y) étiré le long du mur
  const relief = (x, z) => { const a = (TAU * x) / P; return 0.10 * Math.sin(a + z * 0.9) + 0.07 * Math.sin(2 * a - z * 1.7 + 1) + 0.045 * Math.sin(5 * a + z * 3.1) + 0.03 * Math.sin(9 * a - z * 5.3 + 2) + 0.12 * Math.sin(z * 0.6 + 1); };
  function travee(k) {
    const g = G.sur(N('mu' + k)).marque(40), xp = P / 2;
    g.en(M.mbeton).boite([xp, H / 2 + 0.06, 0.42], [0.55, H / 2 + 0.06, 0.08], 0.03); cote(g, xp, () => { g.en(M.mbeton).profil([[-0.80, SOL], [-0.34, SOL], [-0.34, H + 0.12], [-0.80, H + 0.12]], 0.55, 0.05); g.profil([[0.48, 0], [1.42, 0], [1.42, 0.34], [0.80, 1.55], [0.80, H + 0.12], [0.48, H + 0.12]], 0.31, 0.05); }); g.en(M.mnuit).boite([xp, H / 2, 0], [0.31, H / 2 + 0.05, 0.36], 0.02);
    // la coiffe du pilier, son chaperon jaune, son feu
    g.en(M.mnuit).boite([xp, H + 0.20, 0], [0.31, 0.12, 0.60], 0.03); for (const z of deux) { g.en(M.mnuit).boite([xp, H + 0.22, z * 0.64], [0.62, 0.11, 0.255], 0.05); g.en(M.mambre).boite([xp, H + 0.34, z * 0.62], [0.46, 0.030, 0.18], 0.02); } g.en(M.canon).cyl([xp, H + 0.40, 0.62], 0.11, 0.05, { seg: 28 }); for (const a of deux) for (const b of deux) g.en(M.acier).vis([xp + a * 0.50, H + 0.33, b * 0.76], 0.030);
    // le devant du pilier : la gaine, la rampe, les glissières jaunes
    g.en(M.mnuit).boite([xp, 2.28, 0.815], [0.235, 0.62, 0.03], 0.02); g.en(M.canon).boite([xp, 2.28, 0.85], [0.085, 0.52, 0.016], 0.01); for (const y of [1.76, 2.80]) for (const a of deux) g.en(M.acier).vis([xp + a * 0.18, y, 0.845], 0.022, 'z'); for (const s of deux) { g.en(M.mambre).boite([xp + s * 0.465, 1.55, 0.505], [0.045, 1.46, 0.014], 0.010); }
    g.en(M.mambre).dans([xp, 0.93, 1.115], [-0.47, 0, 0], () => g.boite([0, 0, 0.02], [0.25, 0.07, 0.02], 0.012)); g.en(M.acier); for (const a of deux) g.vis([xp + a * 0.22, 0.17, 1.42], 0.040, 'z');
    // le seuil entre les piliers, avec sa rainure
    g.en(M.mnuit).boite([0, -0.10, 0.52], [OUV, 0.12, 0.17], 0.03).boite([0, -0.10, -0.52], [OUV, 0.12, 0.17], 0.03); g.en(M.canon).boite([0, -0.16, 0], [2.6, 0.13, 0.34], 0.01);
    // les dalles, la bande de roulement, le caniveau
    const q = hasard(9); for (let i = 0; i < 4; i++) for (let j = 0; j < 7; j++) { const w = P / 8 - 0.012, z0 = 0.72 + j * 1.45; if (j === 2) continue; g.en(M.dalle).pave([-P / 2 + (i + 0.5) * (P / 4), -0.09 - 0.006 * q(), z0 + 0.70], [w, 0.09, 0.690], 0.014); }
    for (let i = 0; i < 8; i++) g.en(M.dalle).pave([-P / 2 + (i + 0.5) * (P / 8), -0.085, 0.72 + 2.9 + 0.70], [P / 16 - 0.010, 0.09, 0.690], 0.014); g.en(M.canon).boite([0, -0.14, 0.72 + 5], [P / 2, 0.10, 5], 0.001);
    g.en(M.noir); for (const [x, z, r] of [[-1.7, 1.9, 0.3]]) g.cyl([x, 0.002, z], r, 0.003, { seg: 28 }); g.en(M.grille).cyl([-1.7, 0.006, 1.9], 0.26, 0.004, { seg: 28 });
    if (k < 4) { const w = G.sur(N('ts' + k)).marque(50); w.en(M.mnuit).boite([0, 0.02, 0], [0.46, 0.07, 0.46], 0.03); w.dans([0, 0.09, 0], () => tourelle(w, 'socle', KT)); tourelle(G.sur(N('tt' + k)).marque(51), 'tete', KT); }
    const f = G.sur(N('fe' + k)).marque(42); f.en(M.orange).cyl([xp, H + 0.50, 0.62], 0.075, 0.055, { seg: 24 }); const r = G.sur(N('ra' + k)).marque(42); r.en(M.neon).boite([xp, 2.28, 0.868], [0.030, 0.46, 0.006], 0.004);
    // la plaine, dehors
    const t = G.sur(N('pl' + k)).marque(43); { const nx = 46, nz = 60, V = [], e = 0.03; t.en(M.terre); for (let j = 0; j <= nz; j++) for (let i = 0; i <= nx; i++) { const x = -P / 2 + (P * i) / nx, z = -0.7 - 36 * (j / nz) ** 2, h = relief(x, z), a = (relief(x + e, z) - h) / e, b = (relief(x, z + e) - h) / e, br = cl(1.3 - Math.hypot(x - 0.3, z + 2.6) / 1.5) + cl(1.1 - Math.hypot(x + 1.9, z + 6.3) / 1.2); V.push(t.sommet([x, SOL + h - (i === 0 || i === nx ? 0 : 0), z], v3.nrm([-a, 1, -b]), cl(br))); }
      for (let j = 0; j < nz; j++) for (let i = 0; i < nx; i++) { const a = j * (nx + 1) + i; t.quad(V[a], V[a + 1], V[a + nx + 2], V[a + nx + 1]); }
      for (const [x, z, r] of [[1.6, -3.6, 0.2], [-1.3, -3.4, 1.1], [0.4, -8.2, 2.3], [2.1, -7.4, 0.7], [-0.6, -13, 1.4], [1.9, -18, 0.2]]) t.dans([x, SOL + relief(x, z) + 0.24, z], [0.2, r, 0.3], () => { for (const o of [[0, 0, 0.78], [0, 1.57, 0.78], [0.78, 0.8, 0]]) t.dans([0, 0, 0], o, () => { t.en(M.rouille).boite([0, 0, 0.035], [0.52, 0.050, 0.013], 0.006).boite([0, 0.035, 0], [0.52, 0.013, 0.050], 0.006); }); });
      const q2 = hasard(5); for (let i = 0; i < 46; i++) { const x = (q2() - 0.5) * (P - 0.8), z = -1.6 - q2() * 10, s = 0.05 + (i < 12 ? 0.34 : 0.11) * q2() ** 2; t.en(M.terre).dans([x, SOL + relief(x, z) + s * 0.25, z], [0, q2() * 6, 0], () => roche(t, s, 400 + i, [1.3, 0.75, 1])); } }
  }
  for (const k of KS) { travee(k); if (k <= 0) { neuf(G.sur(N('ne' + k)).marque(41)); G.sur(N('ri' + k)).marque(42).en(M.neon).boite([0, 2.40, 0.262], [1.86, 0.040, 0.008], 0.005); }
    if (k >= 0) { epave(G.sur(N('ep' + k)).marque(44)); tole(G.sur(N('br' + k)).marque(45), 0.24, 1, 1, 0.05, null, true); }
    // les cordons de soudure, posés tronçon par tronçon
    if (k <= 0) { for (const s of [0, 1]) for (let i = 0; i < 16; i++) G.sur(N('so' + k + '/' + s + '/' + i)).marque(46).en(M.chaud).boite([0, 0, 0], [0.034 + 0.006 * ((i * 7) % 3), H / 32 + 0.004, 0.030], 0.014); for (let i = 0; i < 20; i++) G.sur(N('sb' + k + '/' + i)).marque(46).en(M.chaud).boite([0, 0, 0], [OUV / 20 + 0.004, 0.030, 0.030 + 0.005 * ((i * 5) % 3)], 0.014); } }
  // ── la horde : des rangées de Grouillants, quatre poses de course ; les Béhémoths, dont chaque os est une pièce
  { const q = hasard(2207), R = Array.from({ length: NRG }, () => Array.from({ length: 150 }, () => ({ x: -75 + 170 * q(), z: -(LG / NRG) * q(), s: 0.75 + 0.5 * q() ** 2, c: (q() - 0.5) * 0.7, f: Math.floor(q() * 4) }))), h = LG / NRG;
    for (let n = 0; n < NCH; n++) for (let r = 0; r < NRG; r++) { const g = R[r].filter((b) => { for (let t = 0; t <= T; t += 0.4) { const z = ZMORT - (n * NRG + r) * h + (t / T) * LG; if (z > ZMORT + h) break; if (visible(b.x + n * P - avance(t), HB, z + b.z, t)) return true; } return false; });
      for (let p = 0; p < 4; p++) { if (n > 1 && p % 2) continue; const s = G.sur(N('hg' + n + '/' + r + '/' + p)).marque(52); for (const b of g) bete(s, { ...(n > 1 ? HORDE.loin : HORDE.petit), p: (n ? HORDE.loin : HORDE.petit).p[(p + b.f) % 4] }, null, TB1 * b.s, [b.x, 0, b.z], -Math.PI / 2 + b.c); } }
  }
  TITANS.forEach((_, i) => { for (let n = 0; n < NTI; n++) { G.marque(53); bete(G, HORDE.titan, (k) => G.sur(N('ti' + i + n + '/' + k))); } });
  // ── le ravitaillement : un drone pose une caisse d'obus au pied de chaque tourelle ; les piliers de gauche ont déjà la leur
  const caisse = (g) => { g.en(M.blindage).boite([0, 0.13, 0], [0.155, 0.125, 0.165], 0.02); g.en(M.mambre).boite([0, 0.13, 0], [0.160, 0.030, 0.170], 0.008); g.en(M.canon).boite([0, 0.262, 0], [0.13, 0.012, 0.13], 0.006); g.en(M.acier).boite([0, 0.285, 0], [0.05, 0.022, 0.018], 0.006); };
  for (const k of KS) if (k <= 1) caisse(G.sur(N('cs' + k)).marque(41)); caisse(G.sur(N('csd')).marque(41));
  { const g = G.sur(N('dr')).marque(54); g.en(M.nuit).boite([0, 0.02, 0], [0.30, 0.085, 0.19], 0.05); g.en(M.ambre).boite([0.02, 0.115, 0], [0.20, 0.03, 0.13], 0.02); g.en(M.canon).boite([0.29, -0.01, 0], [0.05, 0.05, 0.09], 0.02); g.en(M.neon).boite([0.335, 0.0, 0], [0.008, 0.016, 0.055], 0.004); for (const s of deux) g.en(M.canon).boite([0, -0.10, s * 0.13], [0.16, 0.02, 0.018], 0.006);
    for (const a of deux) for (const b of deux) { g.en(M.acier).dans([a * 0.31, 0.04, b * 0.26], [0, a * b * -0.72, 0], () => g.boite([0, 0, 0], [0.16, 0.022, 0.035], 0.008)); g.en(M.canon).bague([a * 0.43, 0.06, b * 0.40], 0.215, 0.05, 0.022, { seg: 36 }).cyl([a * 0.43, 0.045, b * 0.40], 0.045, 0.045, { seg: 20 }); }
    for (let i = 0; i < 4; i++) { const h = G.sur(N('dh' + i)).marque(54); h.en(M.acier); for (const r of [0, 1]) h.dans([0, 0, 0], [0.16, r * N90D, 0], () => h.boite([0, 0, 0], [0.185, 0.004, 0.022], 0.002)); } const h = G.sur(N('dg')).marque(54); h.en(M.acier); for (const s of deux) h.boite([0, 0.06, s * 0.185], [0.05, 0.10, 0.010], 0.004); h.en(M.canon).boite([0, 0.17, 0], [0.06, 0.014, 0.195], 0.006); }
  const DEBRIS = Array.from({ length: 14 }, (_, i) => { const q = hasard(300 + i * 17), l = LEVRE[Math.floor(q() * NT)]; const g = G.sur(N('db' + i)).marque(47); g.en(i % 3 ? M.canon : M.rouille).profil([[-0.16, -0.05], [0.02, -0.12], [0.17, -0.02], [0.06, 0.11], [-0.10, 0.08]].map(([a, b]) => [a * (0.6 + q()), b * (0.6 + q())]), 0.022, 0.008); return { p: [CX + Math.cos(l.th) * 1.3, CY + Math.sin(l.th) * 0.9, 0.05], v: [(q() - 0.5) * 1.6, 0.4 + 1.8 * q(), -0.5 - 1.1 * q()], w: [q() * 9, q() * 9, q() * 9], t0: RIPE + 0.02 + 0.30 * q() }; });

  // ── le portique, à cheval sur le mur : fixe à l'image ; quatre jambes sur chenilles
  const XJ = 3.95, ZJ = 2.75, PASC = P / 26, RC = 0.28, NC = 30, AC = (NC * PASC - TAU * RC) / 4, ZCH = 2.55, XCH = 3.72, PONT = 0.70;
  for (const s of deux) {
    // le train de chenilles de devant : châssis, galets, jupe, pont
    F.dans([s * XCH, 0, ZCH], () => { F.en(M.canon).boite([0, 0.31, 0], [AC + 0.02, 0.15, 0.30], 0.04); for (const a of deux) F.en(M.acier).cyl([a * AC, 0.31, 0], RC - 0.045, 0.34, { ...Z, seg: 36 }).couronne([a * AC, 0.31, 0.34], 0.15, 8, 0.022, 'z'); for (let i = -2; i <= 2; i++) F.en(M.canon).cyl([i * 0.42, 0.17, 0], 0.105, 0.33, { ...Z, seg: 24 });
      F.en(M.ambre).boite([0, 0.36, 0.40], [AC - 0.24, 0.10, 0.035], 0.02); F.en(M.nuit).boite([0, PONT - 0.045, -0.05], [AC + 0.20, 0.045, 0.62], 0.02); F.en(M.danger).boite([0, PONT - 0.045, 0.578], [AC + 0.17, 0.035, 0.010], 0.004); F.en(M.grille).boite([0, PONT + 0.004, -0.05], [AC + 0.10, 0.006, 0.52], 0.003); });
    for (const z of [ZJ, -2.7]) { // la jambe : un caisson, ses goussets, sa rampe ; elle sort du cadre par le haut
      const y0 = z > 0 ? PONT : SOL, h = (9 - y0) / 2, y = y0 + h; F.dans([s * XJ, 0, z], () => { F.en(M.ambre).boite([0, y, 0], [0.27, h, 0.24], 0.05); F.en(M.nuit).boite([0, y + 0.2, 0.245], [0.155, h - 0.5, 0.014], 0.01); F.en(M.nuit).boite([-s * 0.272, y + 0.2, 0], [0.012, h - 0.5, 0.13], 0.008); for (let i = 0; i < 9; i++) { F.en(M.ambre).boite([0, y0 + 0.75 + i * 0.95, 0.255], [0.20, 0.055, 0.022], 0.012); for (const a of deux) F.en(M.acier).vis([a * 0.215, y0 + 0.42 + i * 0.95, 0.24], 0.024, 'z'); }
        F.en(M.canon).boite([0, y0 + 0.10, 0], [0.42, 0.10, 0.36], 0.04); for (const a of deux) { F.en(M.ambre).dans([a * 0.28, y0 + 0.18, 0], () => F.profil([[0, 0], [a * 0.14, 0], [0, 0.42]], 0.05, 0.012)); for (const b of deux) F.en(M.acier).vis([a * 0.34, y0 + 0.20, b * 0.28], 0.036); }
        if (z > 0) { F.en(M.neon).boite([-s * 0.290, 2.5, 0.0], [0.006, 1.15, 0.030], 0.004); } }); }
    F.en(M.ambre).boite([s * XJ, 7.6, 0], [0.30, 0.34, 3.1], 0.05);
  }
  F.en(M.ambre).boite([0, 8.2, 0], [4.4, 0.40, 0.55], 0.06);
  // le groupe hydraulique, accroché à la jambe de droite ; il porte la fleur de lys
  F.dans([XJ + 0.02, 2.02, ZJ + 0.50], () => { F.en(M.blindage).boite([0, 0, 0], [0.56, 0.50, 0.26], 0.05); F.en(M.nuit).boite([0, 0.53, 0], [0.50, 0.04, 0.22], 0.02); F.en(M.canon).cyl([-0.28, 0.66, -0.02], 0.10, 0.10, { seg: 28 }).cyl([0.05, 0.63, -0.02], 0.10, 0.07, { seg: 28 }); F.en(M.ambre).boite([0, -0.43, 0.262], [0.46, 0.035, 0.010], 0.006); F.en(M.ouies).boite([0.30, 0.02, 0.262], [0.17, 0.30, 0.008], 0.004); for (const a of deux) for (const b of deux) F.en(M.acier).vis([a * 0.49, b * 0.41 + 0.02, 0.26], 0.020, 'z'); coulee(F, [-0.20, 0.03, 0.262], 0.32, M.clair); });
  // les projecteurs du portique, sur les jambes de devant
  for (const s of deux) F.dans([s * (XJ - 0.42), 3.55, ZJ + 0.05], [0.35, s * -0.5, 0], () => { F.en(M.canon).boite([s * 0.16, 0, 0], [0.10, 0.04, 0.05], 0.015); F.en(M.nuit).boite([0, 0, 0], [0.17, 0.12, 0.10], 0.03); F.en(M.neon).boite([0, 0, -0.105], [0.135, 0.085, 0.006], 0.004); });
  F.en(M.sol); F.quad(...[[-30, 30], [30, 30], [30, -30], [-30, -30]].map(([x, z]) => F.sommet([x, -4, z], [0, 1, 0], 0)));
  // les patins des chenilles
  for (const s of [0, 1]) for (let i = 0; i < NC; i++) G.sur(N('pa' + s + '/' + i)).marque(48).en(M.canon).pave([0, 0.022, 0], [PASC / 2 - 0.008, 0.024, 0.36], 0.008).en(M.acier).pave([0, 0.056, 0], [0.022, 0.016, 0.35], 0.006);
  const patin = (s, i, d) => { const l = 2 * AC, c = Math.PI * RC, tot = 2 * (l + c); let u = (((i * PASC + d) % tot) + tot) % tot, x, y, a; if (u < l) { x = -AC + u; y = RC; a = 0; } else if (u < l + c) { const b = (u - l) / RC; x = AC + RC * Math.sin(b); y = RC * Math.cos(b); a = -b; } else if (u < 2 * l + c) { x = AC - (u - l - c); y = -RC; a = Math.PI; } else { const b = (u - 2 * l - c) / RC; x = -AC - RC * Math.sin(b); y = -RC * Math.cos(b); a = -Math.PI - b; } return mat.mul(mat.pos((s ? 1 : -1) * XCH + x, 0.345 + y, ZCH), mat.rz(a)); };

  // ── la tête de levage : une poutre entre deux colonnes de vérin, deux mâchoires qui mordent les oreilles du panneau. Zéro : le dessus du panneau.
  { const g = G.sur(N('te')); g.en(M.ambre).boite([0, 0.86, 0], [2.02, 0.21, 0.27], 0.06); g.en(M.nuit).boite([0, 0.86, 0.275], [1.80, 0.115, 0.015], 0.01); for (let i = 0; i < 7; i++) g.en(M.ambre).boite([-1.5 + i * 0.5, 0.86, 0.285], [0.045, 0.13, 0.018], 0.01); g.en(M.danger).boite([0, 0.665, 0.20], [1.98, 0.022, 0.075], 0.008);
    for (const x of [-1.25, 1.25]) { g.en(M.poli).cyl([x, 4.2, 0], 0.145, 3.2, { seg: 32 }); g.en(M.canon).cyl([x, 1.14, 0], 0.27, 0.09, { seg: 36 }); g.en(M.acier).couronne([x, 1.22, 0], 0.215, 8, 0.024); g.en(M.canon).boite([x, 0.58, 0], [0.32, 0.11, 0.24], 0.03); g.en(M.acier).cyl([x, 0.50, 0], 0.055, 0.31, { ...Z, seg: 20 }); } g.en(M.canon).cyl([0, 1.16, 0], 0.20, 0.13, { seg: 32 }).cyl([0, 4.2, 0], 0.12, 3.1, { seg: 28 }); }
  for (const a of [0, 1]) for (const b of [0, 1]) { const g = G.sur(N('mo' + a + b)).marque(49), s = b ? 1 : -1; g.en(M.acier).dans(mat.base([0, 0, 1], [0, 1, 0], [-1, 0, 0], [0, 0, 0]), () => g.profil([[-0.05, 0.06], [0.05, 0.06], [s * 0.10 + 0.035, -0.18], [s * 0.05 + 0.03, -0.46], [s * 0.05 - 0.05, -0.46], [s * 0.10 - 0.055, -0.18]], 0.26, 0.014)); }

  // ── les bras soudeurs, debout sur le pont des chenilles
  const monte = mat.pos(0, PONT, 0), BR = deux.map((s, i) => { const b = W(s * 2.62, 0, 2.38); let f; const F2 = F.m; F.m = monte; F.tuyau = () => F; /* le câble de sol du bras d'atelier sortirait du pont */ f = brasRobot(F, G, N, 'br' + i, b, { L1: 1.35, L2: 1.25, H: 0.85 }); F.m = F2; delete F.tuyau; return f; });
  for (const i of [0, 1]) { const g = G.sur(N('to' + i)); g.en(M.canon).cyl([0, 0, 0.17], 0.075, 0.11, { ...Z, seg: 24 }).en(M.ambre).bague([0, 0, 0.20], 0.082, 0.05, 0.025, { ...Z, seg: 24 }).en(M.cuivre).tour([0, 0, 0], [[0.022, -0.02], [0.034, 0.0], [0.050, 0.08]], { ...Z, seg: 20, ch: 0.004 }); g.en(M.acier).boite([0, 0.02, 0.29], [0.05, 0.05, 0.05], 0.015); }

  // ── les ROBX, trois équipes : deux à la brèche, deux à la suivante, un qui finit le panneau posé
  for (let i = 0; i < 5; i++) { const g = (n, f) => sculpte(G.sur(N(n)), f); g('rc' + i, 'robxCorps'); for (const s of [0, 1]) { g('rb' + i + s, 'robxBras'); g('ra' + i + s, 'robxAvant'); g('rm' + i + s, 'robxMors'); } g('rp' + i, 'robxPince');
    const h = G.sur(N('rt' + i)); h.en(M.canon).cyl([0.20, 0, 0], 0.075, 0.18, { ...X, seg: 24 }).en(M.ambre).cyl([0.40, 0, 0], 0.060, 0.05, { ...X, seg: 24 }).en(M.acier).cyl([0.53, 0, 0], 0.030, 0.10, { ...X, seg: 18 }).en(M.cuivre).tour([0, 0, 0], [[0.036, 0.60], [0.036, 0.66], [0.020, 0.72]], { ...X, seg: 18, ch: 0.004 }); }
  // leurs chenilles : des crampons qui courent autour de la bande
  for (let i = 0; i < 5; i++) for (const c of [0, 1]) for (let n = 0; n < NR; n++) G.sur(N('rk' + i + c + '/' + n)).marque(60 + i).en(M.acier).pave([0, 0.006, 0], [0.026, 0.011, 0.125], 0.004);
  if (np > 1020) throw new Error('trop de pièces : ' + np);

  const FROID = [0.80, 0.90, 1], ARC = [0.66, 0.82, 1], FEU = [1, 0.46, 0.13], cle = { dir: [-0.36, 0.78, 0.52], col: [2.4, 2.7, 3.2] }, teinte = [0.012, 0.018, 0.030], brume = [0.030, 0.007], flaques = new Float32Array(24);
  // la torche d'un montant : elle descend de haut en bas, avec de petits retours
  const COUPE = [0.60, 2.10], YT = (t) => t < 4 ? mix(H - 0.2, 0.25, ph(t, ...COUPE)) : mix(H - 0.08, 0.10, ph(t, ...SOUDE)), torche = (s, t) => { const u = t < 4 ? souple(ph(t, 0, 0.55)) * (1 - souple(ph(t, 2.15, 2.85))) : souple(ph(t, 6.95, 7.65)) * (1 - souple(ph(t, 10.66, 11.5))), v = 0.012 * Math.sin(t * 13 + s); return { p: v3.mix([s * 2.10, 2.15, 1.45], [s * (OUV - 0.06), YT(t) + v, 0.37], u), u, feu: (t > SOUDE[0] && t < SOUDE[1]) || (t > COUPE[0] && t < COUPE[1]) ? 1 : 0 }; };
  // Les trajets des ROBX, dans le repère du portique : ils pivotent sur place, puis roulent droit devant eux ou en arrière, jamais de côté. ['t', début, fin, cap] pivote (sans cap :
  // vers la marche suivante), ['v', début, fin, x, z, sens] roule. Pendant que le portique avance, chacun regarde le long du mur et suit la colonie d'une travée, à son heure.
  // 0 et 1 : la brèche. Ils l'arrosent, reculent quand la tôle cède, vont meuler la rainure pendant qu'elle est ouverte, reculent avant la pose, soudent le pied. 2 et 3, à droite : ils
  // éteignent et préparent la brèche suivante. 4, à gauche : il ponce les soudures du panneau posé.
  const N90 = Math.PI / 2, ROBOTS = [
    { x: -1.25, z: 2.70, r: [13.3, 15.8], el: -0.30, A: [['t', 0.0, 0.40, 1.20], ['t', 0.70, 1.30, 1.75], ['t', 1.55, 2.15, 1.25], ['v', 2.35, 2.95, -1.42, 3.10, -1], ['t', 3.0, 3.3], ['v', 3.3, 4.05, -1.05, 1.62, 1], ['t', 4.2, 4.75, 1.95], ['t', 4.85, 5.3], ['v', 5.3, 6.05, -1.42, 2.75, -1], ['t', 6.45, 6.8], ['v', 6.8, 7.65, -1.45, 1.44, 1], ['t', 7.65, 8.15, 0], ['v', 8.3, 11.2, -0.12, 1.44, 1, 1], ['t', 11.3, 11.7], ['v', 11.7, 12.6, -1.25, 2.70, -1], ['t', 12.6, 13.2, 0]] },
    { x: 0.62, z: 2.70, r: [13.5, 15.9], el: 0.45, A: [['t', 0.1, 0.55, 1.90], ['t', 0.85, 1.40, 1.35], ['t', 1.60, 2.10, 1.80], ['v', 2.45, 3.05, 0.76, 3.10, -1], ['t', 3.1, 3.4], ['v', 3.4, 4.15, 0.90, 1.62, 1], ['t', 4.35, 4.9, 1.10], ['t', 5.0, 5.35], ['v', 5.35, 6.08, 0.62, 2.75, -1], ['t', 6.55, 6.9], ['v', 6.9, 7.7, 0.42, 1.44, 1], ['t', 7.7, 8.2, 0], ['v', 8.3, 11.2, 1.38, 1.44, 1, 1], ['t', 11.35, 11.8], ['v', 11.8, 12.75, 0.62, 2.70, -1], ['t', 12.75, 13.35, 0]] },
    { x: 6.35, z: 2.25, r: [13.3, 15.4], el: 0.1, A: [['t', 0, 0.5, 1.15], ['t', 1.0, 1.7, 1.95], ['t', 2.1, 2.8, 1.30], ['v', 3.2, 3.9, 6.2, 1.80, 1], ['t', 4.1, 4.7, 1.0], ['t', 5.1, 5.9, 2.0], ['t', 6.2, 6.9, 1.35], ['t', 7.3, 8.0, 1.85], ['t', 8.4, 8.7], ['v', 8.7, 9.6, 6.75, 2.55, -1], ['t', 9.7, 10.2, 1.7], ['t', 10.6, 11.2, 1.2], ['t', 11.5, 11.9], ['v', 11.9, 12.4, 6.35, 2.25, 1], ['t', 12.4, 12.85, 0]] },
    { x: 8.05, z: 2.75, r: [12.95, 15.2], el: 0.35, A: [['t', 15.45, 15.9, 1.35], ['v', 0.1, 0.8, 8.18, 2.35, 1], ['t', 0.9, 1.2, 1.5], ['t', 4.4, 4.8], ['v', 4.8, 5.6, 7.80, 2.95, -1], ['t', 5.7, 6.1], ['v', 6.1, 6.9, 8.30, 2.30, 1], ['t', 6.9, 7.3, 1.45], ['t', 11.6, 11.9], ['v', 11.9, 12.6, 8.05, 2.75, -1], ['t', 12.6, 12.95, 0]] },
    { x: -7.35, z: 2.10, r: [13.6, 15.7], el: -0.35, A: [['t', 0.1, 0.4], ['v', 0.4, 1.1, -7.0, 1.62, 1], ['t', 1.1, 1.5, 0], ['v', 1.7, 5.6, -6.15, 1.62, 1, 1], ['v', 6.0, 7.0, -7.0, 1.62, -1], ['v', 7.6, 11.4, -6.2, 1.62, 1, 1], ['t', 11.5, 11.8], ['v', 11.8, 12.9, -7.35, 2.10, -1], ['t', 12.9, 13.4, 0]] },
  ];
  // tout est compté une fois, d'avance : la place, le cap, le chemin des chenilles ; il tombe sur un nombre entier de crampons par cycle
  const PAS_T = 480, SUIVI = ROBOTS.map((o) => { const K = []; let x = o.x, z = o.z, cap = 0; const L2 = o.A.map((a) => a.slice()).sort((a, b) => a[1] - b[1]); const vers = (a) => Math.atan2(-(a[4] - zz), a[3] - xx) + (a[5] < 0 ? Math.PI : 0); let xx = x, zz = z;
    // le cap au départ est celui qu'a laissé la fin du cycle
    for (const a of L2) if (a[0] === 't' && a[1] > o.r[1]) cap = a[3];
    L2.forEach((a, i) => { if (a[0] === 't') { let c = a[3]; if (c === undefined) { const s = L2.slice(i + 1).find((b) => b[0] === 'v'); c = vers(s); while (c - cap > Math.PI) c -= TAU; while (c - cap < -Math.PI) c += TAU; } if (a[1] > o.r[1]) { K.push({ t0: a[1], t1: a[2], c0: 0, c1: c }); return; } K.push({ t0: a[1], t1: a[2], c0: cap, c1: c }); cap = c; } else { K.push({ t0: a[1], t1: a[2], x0: xx, z0: zz, x1: a[3], z1: a[4], f: a[6] }); xx = a[3]; zz = a[4]; } });
    const c0 = L2.filter((a) => a[0] === 't' && a[1] > o.r[1]).map((a) => a[3])[0] || 0, lieu = (t) => { let X = o.x, Z = o.z, C = c0; for (const k of K) { if (t < k.t0) continue; const u = k.f ? ph(t, k.t0, k.t1) : doux(ph(t, k.t0, k.t1)); if (k.c1 !== undefined) C = mix(k.c0, k.c1, u); else { X = mix(k.x0, k.x1, u); Z = mix(k.z0, k.z1, u); } } const w = ph(t, ...o.r), sien = P * souple(w) + o.el * Math.sin(Math.PI * w) ** 2; return { x: X + sien - avance(t), z: Z, cap: C, s: sien }; };
    const n = T * PAS_T / 4, D = new Float64Array(n + 1); let q = lieu(0); for (let i = 1; i <= n; i++) { const w = lieu((i / n) * T), c = (q.cap + w.cap) / 2; D[i] = D[i - 1] + (w.x + avance((i / n) * T) - q.x - avance(((i - 1) / n) * T)) * Math.cos(c) - (w.z - q.z) * Math.sin(c); q = w; } const reste = Math.round(D[n] / PASR) * PASR - D[n];
    return (t) => { const r = lieu(t), i = Math.min(n - 1e-6, (t / T) * n), j = Math.floor(i); return { ...r, d: mix(D[j], D[j + 1], i - j) + (reste * r.s) / P }; }; }), NRB = ROBOTS.length, marche = (i, t) => SUIVI[i](t);
  // ce que fait l'outil de chacun : [début, fin, genre, cible dans le repère du portique] ; 0 il arrose, 1 il meule, 2 il soude
  const face = (i, t, l, y, z = -0.47) => { const m = marche(i, t), c = Math.cos(m.cap), s = Math.sin(m.cap); return [m.x + l * c + z * s, y, m.z - l * s + z * c]; };
  const TACHES = [
    [[0.35, 2.35, 0, (t) => face(0, t, 1.42, 1.02)], [4.05, 5.25, 1, (t) => [mix(-1.75, -0.75, 0.5 - 0.5 * Math.cos((TAU * (t - 4.05)) / 1.2)), 0.03, 0.52]], [...SOUDB, 2, (t) => [XB(0, t), 0.09, 0.36]]],
    [[0.50, 2.40, 0, (t) => face(1, t, 1.42, 1.02)], [4.15, 5.30, 1, (t) => [mix(0.45, 1.55, 0.5 - 0.5 * Math.cos((TAU * (t - 4.15)) / 1.15)), 0.03, 0.52]], [...SOUDB, 2, (t) => [XB(1, t), 0.09, 0.36]]],
    [[0.40, 3.0, 0, (t) => face(2, t, 1.42, 1.0 + 0.10 * Math.sin(t * 2.1))], [4.0, 8.2, 0, (t) => face(2, t, 1.42, 1.05 + 0.12 * Math.sin(t * 1.7))], [9.8, 11.4, 0, (t) => face(2, t, 1.42, 1.05)]],
    [[1.30, 4.30, 1, (t) => [8.48, 0.19, 1.50]], [7.4, 11.5, 1, (t) => [8.48 + 0.44 * souple(ph(t, 9.2, 9.6)), 0.19, 1.50]]],
    [[1.8, 5.5, 1, (t) => [marche(4, t).x + 0.72, 0.34 + 0.24 * Math.sin((TAU * (t - 1.8)) / 1.2), 0.42]], [7.7, 11.3, 1, (t) => [marche(4, t).x + 0.72, 1.20 + 0.25 * Math.sin((TAU * (t - 7.7)) / 1.1), 0.42]]],
  ];
  const crampon = (n, d) => { const l = 2 * LR, c = Math.PI * RR, tot = 2 * (l + c); let u = (((n * PASR + d) % tot) + tot) % tot, x, y, a; if (u < l) { x = -LR + u; y = RR; a = 0; } else if (u < l + c) { const b = (u - l) / RR; x = LR + RR * Math.sin(b); y = RR * Math.cos(b); a = -b; } else if (u < 2 * l + c) { x = LR - (u - l - c); y = -RR; a = Math.PI; } else { const b = (u - 2 * l - c) / RR; x = -LR - RR * Math.sin(b); y = -RR * Math.cos(b); a = -Math.PI - b; } return [x, y + 0.15, a]; };
  // la torche d'un ROBX : du milieu vers son côté
  const XB = (i, t) => (i ? mix(0, 2.08, ph(t, ...SOUDB)) : mix(-2.08, -0.04, ph(t, ...SOUDB)));
  const bat = (t, i) => 0.62 + 0.38 * Math.abs(Math.sin(t * 61 + i * 2) * Math.sin(t * 37 + i)); // l'arc qui crépite
  const etatT = (k, t) => t - k * T; // la travée k vit un cycle plus tard (à droite) ou plus tôt (à gauche)
  const feuEp = (a) => 0.36 * (1 - 0.55 * ph(a, -15.5, -4)) + 0.05 * Math.sin((TAU * 5 * a) / T) + 0.04 * Math.sin((TAU * 13 * a) / T + 1);

  function pose(s, E) {
    const t = s, q = secousse(t), yh = tete(t), choc = Math.exp(-Math.max(0, t - CHOC) * 7) * (t >= CHOC ? 1 : 0), vide = t > RIPE && t < CHOC ? ph(t, RIPE, RIPE + 0.4) * (1 - 0.8 * ph(t, 5.2, CHOC)) : 0, MO = (m) => mat.mul(L0, m);
    for (const k of KS) { const x = XK(k, t), a = etatT(k, t), B = MO(mat.pos(x, k === 0 ? q : q * 0.5, 0)), p = (n, m, v) => E.met(N(n), m ? MO(mat.mul(mat.pos(x, q, 0), m)) : HORS, v); E.met(N('mu' + k), B).met(N('pl' + k), MO(mat.pos(x, 0, 0))).met(N('fe' + k), B, [0.10 + 1.3 * Math.max(0, Math.sin((TAU * 8 * t) / T)) ** 6]).met(N('ra' + k), B, [0.62]);
      if (k >= 0) { const la = a < 4.05, y = a < MORD ? 0 : tete(a), v = a > MORD && a < RIPE ? 0.004 * Math.sin(a * 83) * ph(a, 1.5, 2.8) : 0; p('ep' + k, la ? mat.pos(v, y, 0) : null); p('br' + k, la ? mat.pos(v, y, 0) : null, [feuEp(a) + 0.15 * vide]); }
      if (k <= 0) { p('ne' + k, a > 4.05 ? mat.pos(0, a < LACHE ? tete(a) : 0, 0) : null); const on = ph(a, ALLUME, ALLUME + 0.08) * (a > ALLUME + 0.14 && a < ALLUME + 0.24 ? 0.15 : 1); p('ri' + k, a > 4.05 ? mat.pos(0, a < LACHE ? tete(a) : 0, 0) : null, [0.02 + 0.80 * on]);
        for (const d of [0, 1]) for (let i = 0; i < 16; i++) { const y = H * (1 - (i + 0.5) / 16), u = a - mix(...SOUDE, cl((H - 0.08 - y) / (H - 0.18))); p('so' + k + '/' + d + '/' + i, u > 0 ? mat.pos((d ? 1 : -1) * (OUV - 0.015), y, 0.30) : null, [1.12 * Math.exp(-u / 1.15)]); }
        for (let i = 0; i < 20; i++) { const xb = -OUV + ((i + 0.5) * OUV) / 10, u = a - mix(...SOUDB, cl(xb > 0 ? xb / 2.08 : (xb + 2.08) / 2.04)); p('sb' + k + '/' + i, u > 0 ? mat.pos(xb, 0.045, 0.31) : null, [1.12 * Math.exp(-u / 1.15)]); } } }
    // les tourelles veillent et tirent : tout dépend de l'âge de la travée, la boucle se referme seule
    for (const k of KS) { if (k > 3) continue; const a = etatT(k, t) + 200, xt = XK(k, t) + P / 2, P0 = mat.pos(xt, H + 0.40, -0.30), vise = 0.34 * Math.sin(a * 0.83) + 0.22 * Math.sin(a * 0.37 + 1), M2 = mat.mul(P0, mat.mul(mat.pos(0, 0.09, 0), mat.ry(Math.PI / 2 + vise))); E.met(N('ts' + k), MO(P0));
      const rafale = Math.sin(Math.floor(a / 1.3) * 7.13 + 2) > 0.05, c = (a * 5) % 1, recul = rafale ? 0.06 * Math.exp(-c * 6) : 0; E.met(N('tt' + k), MO(mat.mul(M2, mat.pos(-recul, 0, 0))));
      if (rafale) { const Q = MO(M2), z = Math.floor(a * 5) % 2 ? 1 : -1, b = [BOUT[0] * KT, BOUT[1] * KT, z * BOUT[2] * KT], o = mat.pt(Q, b), e = Math.exp(-c * 9); E.halo(o, 0.85, [1, 0.66, 0.30], 1.1 * e); E.halo(o, 0.26, [1, 0.90, 0.7], 3.5 * e); const l = 1.5 + 46 * c; E.trait(mat.pt(Q, [b[0] + l, b[1] + l * 0.045, b[2]]), mat.pt(Q, [b[0] + l + 2.6, b[1] + (l + 2.6) * 0.045, b[2]]), 0.050, [1, 0.62, 0.25], 2.4 * (1 - c)); } }
    // le drone : il arrive du fond de la colonie, descend sur le pilier, lâche sa caisse et repart
    { const xk = XK(1, t) + P / 2 - 0.33, yk = H + 0.33, s1 = souple(ph(t, 1.2, 4.3)), s2 = souple(ph(t, 4.2, DEPOT - 0.15)), s3 = doux(ph(t, DEPOT + 0.35, 6.6)), s4 = ph(t, 6.3, 9.2) ** 2, o = [xk + 7.5 * (1 - s1) - 9 * s4, yk + 0.42 + 0.95 * (1 - s2) + 0.85 * s3 + 1.6 * (1 - s1) + 2.6 * s4 + 0.02 * Math.sin(t * 3.1), 0.62 + 2.6 * (1 - s1) + 1.2 * s4], la = t > 1.1 && t < 9.2, cap = Math.PI * (1 - 0) - 0.5 * s1 * (1 - s4), D3 = mat.mul(mat.pos(...o), mat.mul(mat.ry(cap), mat.mul(mat.rz(-0.22 * Math.sin(Math.PI * s1) - 0.30 * cl(s4 * 4)), mat.rx(0.03 * Math.sin(t * 2.3))))), d = (n, m, v) => E.met(N(n), la ? MO(m ? mat.mul(D3, m) : D3) : HORS, v);
      d('dr', null, [0.8]); [[1, 1], [1, -1], [-1, 1], [-1, -1]].forEach(([a, b], i) => d('dh' + i, mat.mul(mat.pos(a * 0.43, 0.10, b * 0.40), mat.ry(a * b * t * 41 + i)))); d('dg', mat.pos(0, -0.30, 0)); E.met(N('csd'), la && t < DEPOT ? MO(mat.mul(D3, mat.pos(0, -0.42, 0))) : HORS); for (const k of KS) if (k <= 1) E.met(N('cs' + k), t >= DEPOT || k < 1 ? MO(mat.mul(mat.pos(XK(k, t) + P / 2 - 0.33, yk, 0.62), mat.ry(Math.PI - 0.5))) : HORS); if (la) E.halo(mat.pt(MO(D3), [0.36, 0, 0]), 0.22, FROID, 0.8); }
    // au loin, des obus tombent : la lueur, puis plus rien
    for (const [t0, x, f2] of LOIN) { const u = (t - t0 + T) % T; if (u < 1.4) { const o = [x, 1.5, -95], e = u < 0.05 ? u / 0.05 : Math.exp(-(u - 0.05) * 3.6); E.halo(o, 15 * f2, [1, 0.50, 0.20], 0.65 * e); E.halo(o, 4.5 * f2, [1, 0.82, 0.55], 1.6 * e); } }
    // la horde avance ; chaque rangée qui touche la ligne de feu disparaît dans l'explosion
    const h = LG / NRG; for (let n = 0; n < NCH; n++) for (let r = 0; r < NRG; r++) { const z = ZMORT - (n * NRG + r) * h + (t / T) * LG, vit = z < ZMORT + h, po = Math.floor((t / T) * FOULEES * 4) % 4; for (let p = 0; p < 4; p++) if (n < 2 || !(p % 2)) E.met(N('hg' + n + '/' + r + '/' + p), vit && p === (n > 1 ? po & 2 : po) ? MO(mat.pos(n * P - avance(t), SOL - 0.05 - (n === NCH - 1 ? 2.6 * (1 - doux(t / 6)) : 0), z)) : HORS, [0, 0, 0, 1]); }
    // le barrage : une salve sur la rangée de tête, à chaque fois qu'elle atteint la ligne de feu
    for (const [t0, x, z] of BARRAGE) { const u = (t - t0 + T) % T; if (u < 1.3) { const o = W(x - avance(t) + avance(t0) - (t < t0 ? P : 0), SOL + 0.9, z), e = u < 0.04 ? u / 0.04 : Math.exp(-(u - 0.04) * 5); E.halo(o, 4.6, [1, 0.48, 0.18], 0.9 * e); E.halo(o, 1.5, [1, 0.86, 0.6], 3.2 * e); } }
    TITANS.forEach((b, i) => { const Cm = HORDE.titan.c.marche, Cd = HORDE.titan.c.mort, v = (0.74 * PASB * b.s) / T; for (let n = 0; n < NTI; n++) { let a = t - b.td - (n - 1) * T; const mort = Math.max(0, a), d = Math.min(0, a) * v, z = b.zm + d * Math.cos(b.cap), x = b.x + d * -Math.sin(b.cap) + (n - 1) * P - avance(t) + avance(b.td), bas = 0.9 * mort > 5 ? ((0.9 * mort - 5) / 6) * 5 : n === NTI - 1 ? 1.9 * b.s * (1 - doux(t / 7)) : 0, B = MO(mat.mul(mat.pos(x, SOL - bas, z), mat.mul(mat.ry(-Math.PI / 2 - b.cap), mat.ech(b.s, b.s, b.s)))), fini = mort > 13 || n > NTI; for (let k = 0; k < HORDE.titan.n; k++) E.met(N('ti' + i + n + '/' + k), fini ? HORS : mat.mul(B, mort ? image(Cd, 0, k, mort * 7, false) : image(Cm, 0, k, (a / T) * PASB * 16, true)), [0, 0, 0, 1]); } });
    DEBRIS.forEach((d, i) => { const u = t - d.t0; E.met(N('db' + i), u < 0 || u > 1.3 ? HORS : MO(mat.mul(mat.pos(d.p[0] + d.v[0] * u, d.p[1] + 0.5 + d.v[1] * u - 4.9 * u * u, d.p[2] - 0.35 + d.v[2] * u), mat.mul(mat.ry(d.w[0] * u), mat.rx(d.w[1] * u))))); });
    // la tête et ses mâchoires
    const pr = t < MORD ? 1 - ph(t, MORD - 0.12, MORD) ** 2 : t < 3.95 ? 0 : t < 4.05 ? 1 : t < LACHE ? 0 : souple(ph(t, LACHE, LACHE + 0.22)) * (1 - 0), Te = mat.pos(0, H + yh + q, 0); E.met(N('te'), MO(Te)); for (const a of [0, 1]) for (const b of [0, 1]) E.met(N('mo' + a + b), MO(mat.mul(Te, mat.mul(mat.pos(a ? 1.25 : -1.25, 0.50, (b ? 1 : -1) * 0.145), mat.rx((b ? -1 : 1) * 0.42 * pr)))));
    for (const sd of [0, 1]) for (let i = 0; i < NC; i++) E.met(N('pa' + sd + '/' + i), MO(patin(sd, i, avance(t))));
    // les bras
    const haut = { met(k, m, v) { E.met(k, mat.mul(mat.pos(0, PONT, 0), m), v); return this; } }; deux.forEach((s2, i) => { const o = torche(s2, t), nz = v3.nrm([-s2 * 0.55, 0.30, 1]), zb = mat.dir(L0, nz), xb = v3.nrm(v3.cross([0, 1, 0], zb)), pt = W(...o.p), po = v3.add(pt, v3.mul(zb, 0.34)); BR[i](haut, [po[0], po[1] - PONT, po[2]]); E.met(N('to' + i), mat.base(xb, v3.cross(zb, xb), zb, pt));
      if (o.feu) { const f = bat(t, i); E.halo(pt, 0.70, ARC, 0.8 * f); E.halo(pt, 0.20, [1, 1, 1], 6 * f); E.halo(pt, 0.8, ARC, 1.8 * f, 1); E.lampe(v3.add(pt, mat.dir(L0, [-s2 * 0.15, 0, 0.50])), 4.6, ARC, 9 * f, 0.4); } });
    // les ROBX : en retrait pendant la pose, au pied du panneau pour souder, puis en route avec le portique
    const R0 = (n, m) => E.met(N(n), MO(m));
    for (let i = 0; i < NRB; i++) { const { x, z, cap, d: df } = marche(i, t), v0 = marche(i, Math.max(0, t - 0.06)).d, v1 = marche(i, Math.min(T, t + 0.06)).d, acc = cl(Math.abs(v1 - 2 * df + v0) * 14) * Math.sign(v1 - 2 * df + v0), vit = cl(Math.abs(v1 - v0) * 4), rec = (i < 2 ? 0.05 : 0.02) * tremble(t, CHOC, 5, 30), SB = mat.mul(mat.pos(x, 0.022, z), mat.ry(cap)), S = mat.mul(SB, mat.mul(mat.pos(0, Math.abs(rec) * 0.6 + 0.005 * vit * Math.sin(df * 44), 0), mat.rz(-rec + 0.035 * acc))), A = (o) => mat.pt(S, o), Sh = A([0.02, 0.97, -0.47]), Sp = A([0.02, 0.97, 0.47]);
      for (const c of [0, 1]) { const sg = c ? 1 : -1, dd = df + sg * 0.345 * cap; for (let n = 0; n < NR; n++) { const [cx, cy, ca] = crampon(n, dd); R0('rk' + i + c + '/' + n, mat.mul(SB, mat.mul(mat.pos(cx, cy, sg * 0.345), mat.rz(ca)))); } }
      // la main va d'une tâche à l'autre : elle s'en approche dès qu'il y est, elle s'en écarte dès qu'il a fini
      let Q = A([0.80 + 0.03 * Math.sin((TAU * 3 * t) / T + i), 0.98 + 0.03 * Math.sin((TAU * 5 * t) / T + i * 2), -0.47]), fait = null; for (const [a, b, g, ou] of TACHES[i]) { const ex = souple(ph(t, a - 0.35, a)) * (1 - souple(ph(t, b, b + 0.35))); if (ex <= 0) continue; const c = ou(cl((t - a) / (b - a)) * (b - a) + a), h = A([0.55, 0.75, -0.75]); Q = v3.add(v3.mix(Q, c, ex), v3.mul(v3.sub(h, v3.mix(Q, c, 0.5)), g ? 0.35 * Math.sin(Math.PI * ex) : 0)); if (t >= a && t <= b) fait = g; }
      const e = v3.nrm(v3.sub(Q, Sh)), Ge = v3.sub(Q, v3.mul(e, 0.74)), C = coude(Sh, Ge, 0.40, 0.36, [-0.2, 1, 0.1]), R = (n, m) => E.met(N(n), MO(m), [0.28]);
      R('rc' + i, S); R('rb' + i + 0, os(Sh, C)); R('ra' + i + 0, os(C, Ge)); R('rt' + i, os(Ge, Q)); const B = A([0.62 + 0.03 * Math.sin((TAU * 5 * t) / T + i), 0.66 + 0.04 * Math.sin((TAU * 4 * t) / T + i * 2), 0.26]), w = v3.sub(B, Sp), lw = v3.len(w), g = v3.mul(w, 1 / lw), Hh = v3.add(Sp, v3.mul(g, Math.max(0.36, Math.min(lw - 0.30, 0.755)))), c = coude(Sp, Hh, 0.40, 0.36, [0.1, -1, 0.3]), k = os(Hh, v3.add(Hh, g)); R('rb' + i + 1, os(Sp, c)); R('ra' + i + 1, os(c, Hh)); R('rp' + i, k); for (const d of [0, 1]) R('rm' + i + d, mat.mul(k, mat.mul(mat.pos(0.06, 0, (d ? 1 : -1) * 0.19), mat.ry((d ? -1 : 1) * -0.14))));
      if (fait === 2) { const f = bat(t, i + 5), p = W(...Q); E.halo(p, 0.55, ARC, 1.1 * f); E.halo(p, 0.20, [1, 1, 1], 6 * f); } else if (fait === 1) { const f = bat(t, i + 5), p = W(...Q); E.halo(p, 0.34, [1, 0.62, 0.25], 1.3 * f); E.halo(p, 0.12, [1, 0.9, 0.7], 4 * f); } }
    if (t > SOUDB[0] && t < SOUDB[1]) E.lampe(W(0, 0.35, 0.85), 3.6, ARC, 5.5 * bat(t, 9), 0.2);

    // la lumière : lune froide, projecteurs du portique, l'incendie derrière le mur
    for (let i = 0; i < 3; i++) { cle.col[i] = [2.4, 2.7, 3.2][i] * (1 - 0.35 * choc); teinte[i] = [0.012, 0.018, 0.030][i] + [0.10, 0.045, 0.015][i] * vide * 0.4; }
    const xz = (x, z) => { const o = W(x, 0, z); return [o[0], o[2]]; }; flaques.set([...xz(0, 0.6), 3.6, 1.25, ...xz(-5.6, 0.8), 3.4, 0.62, ...xz(6.0, 0.8), 3.2, 0.42, ...xz(0, 3.6), 3.0, 0.5, ...xz(1, -6), 9, 0.30, 0.07, 0, 0, 0]);
    const vf = 0.85 + 0.15 * Math.sin((TAU * 31 * t) / T) * Math.sin((TAU * 19 * t) / T + 1); for (const k of [0, 1, 2]) { const x = XK(k, t); E.lampe(W(x + 0.2, 1.0, -2.6), 6.5, FEU, (17 * (1 - 0.55 * doux(ph(x, 0, P))) * (1 - doux(ph(x, 7, 11))) + (k ? 0 : 15 * vide)) * vf * (k ? 1 : 1 - ph(t, CHOC, 12.5)), 0.5); }
    E.lampe(W(0, 3.7, 3.2), 5.6, FROID, 11 * (1 - 0.4 * choc), 0); E.lampe(W(-5.8, 3.4, 2.6), 5.2, FROID, 6.5, 0); E.lampe(W(4.9, 2.6, 4.2), 3.6, FROID, 5, 0); for (const s2 of deux) E.halo(W(s2 * (XJ - 0.42), 3.53, ZJ - 0.06), 0.4, FROID, 0.55);
    if (choc > 0.02) E.lampe(W(0, 0.6, 1.0), 6, [1, 0.72, 0.42], 26 * choc, 0.2);
    // les feux dans la plaine
    for (const k of KS) for (const [dx, z, h, l] of [[0.5, -2.7, 1.5, 0.42], [-0.1, -2.9, 1.0, 0.34], [0.95, -3.0, 0.8, 0.28], [-1.9, -6.2, 1.3, 0.40], [-1.5, -6.4, 0.8, 0.30]]) { const x = XK(k, t) + dx; if (x < -9 || x > 13) continue; const o = W(x, SOL + 0.02, z); E.trait(o, [o[0], o[1] + h * (0.85 + 0.15 * vf), o[2]], l, [1, 0.78, 0.55], 2.0, 4); }
  }

  // ── fumées, poussières, étincelles
  const POUDRE = [0.50, 0.47, 0.45], SUIE = [0.105, 0.085, 0.075], ROUX = [0.46, 0.36, 0.30], bouffees = [], gerbes = [], L = (p) => W(...p), D = (p) => mat.dir(L0, p);
  for (const [t0, x, z] of BARRAGE) { bouffees.push({ t0, t1: t0 + 0.12, n: 16, o: (t, r) => L([x + (r() - 0.5) * 1.6, SOL + 0.3 + r() * 0.8, z + (r() - 0.5)]), v: (t, r) => D([(r() - 0.5) * 4, 1.5 + 4.5 * r(), (r() - 0.5) * 2]), vie: 2.2, r0: 0.5, r1: 2.3, monte: 0.5, frein: 1.8, col: [0.20, 0.13, 0.10], a: 0.55 }); gerbes.push({ t0, t1: t0 + 0.04, n: 40, vie: 1.1, taille: 2.4, force: 1.4, trainee: 0.06, o: () => L([x, SOL + 0.4, z]), v: (t, r) => D([(r() - 0.5) * 11, 3 + 8 * r(), (r() - 0.5) * 6]) }); }
  // l'incendie fume derrière chaque brèche, celle du milieu jusqu'à la pose
  for (const [k, t0, t1, n] of [[0, 0, RIPE, 44], [0, RIPE, CHOC, 12], [1, 0, T, 100], [2, 0, T, 50]]) bouffees.push({ t0, t1, n, o: (t, r) => L([XK(k, t) + 0.4 + (r() - 0.5) * 1.3, SOL + 0.8 + r() * 0.5, -2.8 + (r() - 0.5) * 0.8]), v: (t, r) => [0.25 + 0.3 * r(), 0.9 + 0.6 * r(), 0.1], vie: 4.2, r0: 0.35, r1: 1.5, monte: 0.45, frein: 1.2, col: [0.17, 0.12, 0.10], a: 0.42 });
  for (const [k, t0, t1, n] of [[0, 0, RIPE, 26], [1, 0, T, 110]]) bouffees.push({ t0, t1, n, o: (t, r) => { const a = r() * TAU; return L([XK(k, t) + CX + Math.cos(a) * 1.15, CY + Math.sin(a) * 0.85, 0.4]); }, v: (t, r) => [0.1, 0.35 + 0.3 * r(), 0.12], vie: 2.4, r0: 0.05, r1: 0.42, monte: 0.30, frein: 1.4, col: SUIE, a: 0.32 });
  // le panneau cède : poussière et étincelles le long des rainures
  for (const s of deux) { for (const [a] of coups) gerbes.push({ t0: a, t1: a + 0.07, n: 34, vie: 0.7, taille: 0.8, force: 1.1, trainee: 0.035, o: (t, r) => L([s * 2.36, 0.3 + 2.6 * r(), 0.42]), v: (t, r) => D([-s * (0.5 + 2.4 * r()), 0.4 + 2.2 * r(), 1.2 + 2.2 * r()]) });
    gerbes.push({ t0: RIPE, t1: 3.45, n: 230, vie: 0.95, taille: 1.0, force: 1.2, trainee: 0.045, o: (t, r) => L([s * 2.36, 0.2 + 2.8 * r(), 0.42]), v: (t, r) => D([-s * (0.4 + 2.8 * r()), 1.4 + 4.2 * r(), 0.8 + 2.4 * r()]) }, { t0: CHUTE + 0.10, t1: CHOC, n: 110, vie: 0.6, taille: 0.9, force: 1.2, trainee: 0.04, o: (t, r) => L([s * 2.36, 0.6 + 2.4 * r(), 0.42]), v: (t, r) => D([-s * (0.4 + 2.2 * r()), 1 + 2.5 * r(), 0.8 + 2.2 * r()]) });
    bouffees.push({ t0: RIPE, t1: 3.5, n: 46, o: (t, r) => L([s * (2.2 + 0.2 * r()), 0.2 + 2.8 * r(), 0.45]), v: (t, r) => D([-s * 0.8 * r(), 0.5 + r(), 0.6 + 0.8 * r()]), vie: 2.0, r0: 0.10, r1: 0.62, monte: 0.10, frein: 2.4, col: POUDRE, a: 0.13 }); }
  bouffees.push({ t0: RIPE, t1: RIPE + 0.35, n: 60, o: (t, r) => L([(r() - 0.5) * 4.2, 0.15 + 0.2 * r(), 0.4]), v: (t, r) => D([(r() - 0.5) * 1.6, 0.6 * r(), 1.0 + 1.6 * r()]), vie: 2.2, r0: 0.12, r1: 0.70, monte: 0.12, frein: 2.4, col: ROUX, a: 0.13 });
  // le choc : un anneau de poussière chassé du seuil
  bouffees.push({ t0: CHOC, t1: CHOC + 0.10, n: 210, o: (t, r) => L([(r() - 0.5) * 4.9, 0.06 + 0.1 * r(), 0.55 + 0.2 * r()]), v: (t, r) => D([(r() - 0.5) * 3.2, 0.35 + 1.1 * r(), 2.2 + 4.6 * r()]), vie: 2.8, r0: 0.16, r1: 1.15, monte: 0.10, frein: 2.5, col: POUDRE, a: 0.34 }, { t0: CHOC, t1: CHOC + 0.08, n: 60, o: (t, r) => L([(r() < 0.5 ? -1 : 1) * (2.35 + 0.1 * r()), 0.4 + 2.6 * r(), 0.45]), v: (t, r) => D([(r() - 0.5) * 2, 0.8 * r(), 1.4 + 1.8 * r()]), vie: 1.7, r0: 0.08, r1: 0.55, monte: 0.08, frein: 2.8, col: POUDRE, a: 0.30 });
  gerbes.push({ t0: CHOC, t1: CHOC + 0.05, n: 320, vie: 1.05, taille: 1.0, force: 1.35, trainee: 0.05, o: (t, r) => L([(r() - 0.5) * 4.8, 0.08, 0.40]), v: (t, r) => D([(r() - 0.5) * 7, 1.2 + 5.2 * r(), 1.2 + 4.6 * r()]) });
  // les soudures
  for (const s of deux) gerbes.push({ t0: COUPE[0], t1: COUPE[1], n: 360, vie: 1.2, taille: 0.95, force: 1.6, trainee: 0.034, o: (t) => L(torche(s, t).p), v: (t, r) => { const w = r() * TAU, a = 0.4 + 2.4 * r(); return D([a * Math.cos(w) - s * 0.5, 0.4 + 2.0 * r(), 0.5 + Math.abs(a * Math.sin(w))]); } });
  for (const s of deux) { gerbes.push({ t0: SOUDE[0], t1: SOUDE[1], n: 1100, vie: 1.2, taille: 0.95, force: 1.6, trainee: 0.034, o: (t) => L(torche(s, t).p), v: (t, r) => { const w = r() * TAU, a = 0.4 + 2.4 * r(); return D([a * Math.cos(w) - s * 0.5, 0.6 + 2.4 * r(), 0.5 + Math.abs(a * Math.sin(w))]); } }); bouffees.push({ t0: SOUDE[0], t1: SOUDE[1] + 0.3, n: 60, o: (t) => L(torche(s, Math.min(t, SOUDE[1])).p), v: (t, r) => D([(r() - 0.5) * 0.3, 0.5, 0.25]), vie: 1.9, r0: 0.05, r1: 0.42, monte: 0.40, frein: 1.8, col: [0.42, 0.50, 0.62], a: 0.13 }); }
  for (const i of [0, 1]) gerbes.push({ t0: SOUDB[0], t1: SOUDB[1], n: 520, vie: 0.9, taille: 0.75, force: 1.4, trainee: 0.028, o: (t) => L([XB(i, t), 0.09, 0.37]), v: (t, r) => D([(r() - 0.5) * 3.2, 0.8 + 2.4 * r(), 0.5 + 2.4 * r()]) });
  for (let i = 0; i < NRB; i++) { const [a, b] = ROBOTS[i].r; bouffees.push({ t0: a + 0.4, t1: b - 0.2, n: 26, o: (t, r) => { const m = marche(i, t); return L([m.x - 0.50, 0.04, m.z + (r() < 0.5 ? -1 : 1) * 0.35]); }, v: (t, r) => D([-1.2 - 0.8 * r(), 0.25 * r(), (r() - 0.5) * 0.5]), vie: 1.3, r0: 0.04, r1: 0.28, monte: 0.05, frein: 2.4, col: POUDRE, a: 0.09 });
    // la mousse des extincteurs ; les étincelles de la meule
    for (const [a2, b2, g, ou] of TACHES[i]) { if (g === 0) bouffees.push({ t0: a2, t1: b2, n: Math.round(70 * (b2 - a2)), o: (t) => L(ou(t)), v: (t, r) => { const c = marche(i, t).cap + (r() - 0.5) * 0.16, k = 7.5 + 2 * r(); return D([k * Math.cos(c), 0.9 + 0.7 * (r() - 0.5), -k * Math.sin(c)]); }, vie: 0.85, r0: 0.025, r1: 0.42, monte: 0.02, frein: 3.2, col: [0.74, 0.80, 0.86], a: 0.34 });
      if (g === 1) gerbes.push({ t0: a2, t1: b2, n: Math.round(150 * (b2 - a2)), vie: 0.55, taille: 0.7, force: 1.3, trainee: 0.030, o: (t) => L(ou(t)), v: (t, r) => D([1.2 + 3.2 * r(), 0.5 + 1.9 * r(), 0.3 + 1.3 * r()]) }); } }
  // l'engin roule
  for (const s of deux) bouffees.push({ t0: ROULE[0] + 0.5, t1: ROULE[1] - 0.2, n: 40, o: (t, r) => L([s * XCH - 1.4 - 0.2 * r(), 0.06, ZCH + (r() - 0.5) * 0.7]), v: (t, r) => D([-1.4 - r(), 0.3 * r(), (r() - 0.3) * 0.6]), vie: 1.6, r0: 0.06, r1: 0.42, monte: 0.06, frein: 2.4, col: POUDRE, a: 0.09 });

  const sol = peindreSol({ rect: [-4, -4, 8, 8], zones: [], caniveaux: [], traces: [] });
  return { T, matieres: TABLE, vue: VUE, recul: RECUL, decor: ciel(), cible: W(...CIBLE), ech: ECH, noms, fixe: F.fini(), mobile: G.fini(), sol, neon: [2.3, -60, 0], cle, brume, voile: 0.42, hautReflet: 4, boite: [-14, 20, 9, -16, 9], teinte, expo: 1.1, flaques, etincelles: etincelles(T, gerbes, () => 0), fumees: fumees(T, bouffees), pose };
}
