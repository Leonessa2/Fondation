// Labo : le prototype éclaté. Une machine posée sur un rail, en cinq tronçons montés sur chariots. Deux bras écartent les tronçons un à
// un puis les passent au lecteur ; un troisième sort le cœur, que les deux autres éclairent ; puis tout est remonté. Cycle de 22 s.
import { Forge, mat } from './forge.js';
import { brasRobot, mobilier, mur, peindreSol, pupitre } from './hall.js';
import { cles, clesPolaires, fumees, ph, souple } from './gestes.js';
import { coulee } from './embleme.js';
import { M } from './matieres.js';

const T = 22, TAU = 2 * Math.PI, XC = 0.95, Y = 1.16, Z = -0.45, R = 0.60; // centre et axe du prototype, rayon des coques
const YR = 0.42, KN = 0.80, PRISE = KN + 0.215, HAUT = 0.28; // dessus du rail ; bouton de prise au-dessus de l'axe ; du même axe au poignet
const REPOS = [-1.10, -0.575, 0, 0.625, 1.20], ECART = [-1.30, -0.60, 0, 0.60, 1.30]; // place des tronçons fermés, et chemin parcouru
const LEVEE = 0.74;

/** Les cinq tronçons, centrés sur l'axe ; l'emboîtement de chacun disparaît dans le voisin quand la machine est fermée. */
function troncon(G, n) {
  const o = { axe: 'x', seg: 64 }, t = (m, p, q = {}) => G.en(m).tour([0, 0, 0], p, { ...o, ch: 0.014, ...q }), vis = (x, r, k) => { for (let i = 0; i < k; i++) G.dans([x, 0, 0], [(i / k) * TAU, 0, 0], () => G.en(M.acier).pave([0, 0, r], [0.014, 0.014, 0.007], 0.004)); };
  if (n === 0) { // nez : ogive, prise d'air, emboîtement à ailettes
    t(M.email, [[0, -0.43], ...Array.from({ length: 13 }, (_, i) => { const a = (0.08 + (0.92 * i) / 12) * (Math.PI / 2); return [R * Math.sin(a), 0.10 - 0.53 * Math.cos(a)]; }), [R, 0.35], [0.46, 0.35]], { ch: 0.004 }); t(M.nuit, [[0, -0.47], [0.13, -0.46], [0.17, -0.40], [0, -0.38]]); G.en(M.ambre).bague([0.20, 0, 0], R + 0.006, R - 0.04, 0.030, o); vis(0.29, R, 14);
    G.en(M.canon).cyl([0.45, 0, 0], 0.40, 0.11, o); for (let k = 0; k < 20; k++) G.dans([0.45, 0, 0], [(k / 20) * TAU, 0, 0], () => G.en(M.poli).pave([0, 0, 0.43], [0.095, 0.010, 0.045], 0.004)); G.en(M.cyan).bague([0.565, 0, 0], 0.30, 0.27, 0.008, o);
  } else if (n === 1) { // étage à turbine
    G.en(M.blindage).bague([0, 0, 0], R, 0.50, 0.175, o); G.en(M.nuit).bague([0, 0, 0], R + 0.008, R - 0.03, 0.055, o); vis(-0.12, R, 16); vis(0.12, R, 16); G.en(M.acier).cyl([0.02, 0, 0], 0.15, 0.24, o); for (let k = 0; k < 16; k++) G.dans([0.10, 0, 0], [(k / 16) * TAU, 0, 0], () => G.en(M.poli).dans([0, 0, 0.32], [0, 0, 0.6], () => G.pave([0, 0, 0], [0.010, 0.055, 0.175], 0.005)));
  } else if (n === 2) { // cage du cœur : deux flasques, des barres, ouverte sur le dessus
    for (const q of [-1, 1]) { G.en(M.email).bague([q * 0.335, 0, 0], R, 0.34, 0.065, o); G.en(M.nuit).bague([q * 0.335, 0, 0], R + 0.007, R - 0.03, 0.022, o); G.en(M.bobine).cyl([q * 0.50, 0, 0], 0.40, 0.100, o); G.en(M.acier).cyl([q * 0.615, 0, 0], 0.43, 0.016, o).cyl([q * 0.66, 0, 0], 0.16, 0.05, o); G.en(M.canon).boite([q * 0.22, -0.26, 0], [0.030, 0.10, 0.16], 0.015); }
    for (const a of [0.95, 1.75, 2.55, 3.73, 4.53, 5.33]) G.dans([0, 0, 0], [a, 0, 0], () => { G.en(M.ambre).boite([0, 0.54, 0], [0.30, 0.036, 0.036], 0.012); });
  } else if (n === 3) { // étage des bobines
    G.en(M.email).bague([0, 0, 0], R, 0.47, 0.225, o); G.en(M.ambre).bague([-0.12, 0, 0], R + 0.006, R - 0.03, 0.022, o); vis(0.16, R, 14); for (let k = 0; k < 5; k++) G.dans([0.02, 0, 0], [-0.7 + k * 0.42, 0, 0], () => G.en(M.ouies).boite([0, 0, R + 0.002], [0.075, 0.085, 0.008], 0.004));
    for (let k = 0; k < 3; k++) G.en(M.cuivre).tore([0.29 + k * 0.085, 0, 0], 0.36, 0.040, { axe: 'x', seg: 48, n: 10 }); G.en(M.acier).cyl([0.36, 0, 0], 0.30, 0.17, o); for (let k = 0; k < 6; k++) G.dans([0, 0, 0], [(k / 6) * TAU, 0, 0], () => G.en(M.poli).cyl([0.50, 0, 0.20], 0.030, 0.045, { axe: 'x' }));
  } else { // queue : cône et tuyère
    t(M.email, [[0.46, -0.35], [R, -0.35], ...Array.from({ length: 10 }, (_, i) => { const a = (i / 9) * 1.05; return [R * Math.cos(a), -0.08 + 0.38 * Math.sin(a)]; }), [0.27, 0.26]], { ch: 0.006 }); G.en(M.nuit).bague([-0.20, 0, 0], R + 0.007, R - 0.03, 0.050, o); vis(-0.30, R, 14); t(M.canon, [[0.28, 0.20], [0.30, 0.28], [0.44, 0.50], [0.48, 0.60], [0.45, 0.60], [0.40, 0.50], [0.24, 0.28]], { ch: 0.006 }); G.en(M.acier).bague([0.40, 0, 0], 0.402, 0.35, 0.016, o).bague([0.58, 0, 0], 0.492, 0.44, 0.022, o);
  }
}

export function lanceMissiles() {
  const F = new Forge(), G = new Forge(); let np = 1; const noms = {}, N = (n) => (noms[n] ??= np++);
  mur(F, -2.9, { neonY: 2.35, graine: 45, travees: 'cadbaecdab' }); coulee(F, [2.34, 1.44, -2.90], 0.27, M.blindage);

  // ── le rail : banc bas, deux guides polis, cinq témoins en façade
  const A = XC - 3.05, B = XC + 3.25, m = (A + B) / 2, l = (B - A) / 2;
  F.sur(0).en(M.nuit).boite([m, 0.20, Z], [l, 0.17, 0.40], 0.03); F.en(M.acier).boite([m, 0.02, Z], [l + 0.08, 0.02, 0.50], 0.008); F.en(M.blindage).boite([m, 0.375, Z], [l + 0.03, 0.020, 0.44], 0.010); F.en(M.canon).boite([m, 0.397, Z], [l - 0.05, 0.004, 0.12], 0.002); for (const z of [-0.26, 0.26]) F.en(M.poli).boite([m, 0.408, Z + z], [l - 0.04, 0.014, 0.030], 0.005); for (const x of [A + 0.05, B - 0.05]) F.en(M.ambre).boite([x, 0.45, Z], [0.035, 0.055, 0.34], 0.012);
  F.en(M.danger).boite([m, 0.375, Z + 0.441], [l, 0.013, 0.004], 0.002); for (let x = A + 0.45; x < B; x += 0.90) F.en(M.blindage).boite([x, 0.19, Z + 0.402], [0.40, 0.115, 0.008], 0.008);
  for (let k = 0; k < 5; k++) { const x = XC + REPOS[k] + ECART[k]; F.en(M.canon).boite([x, 0.20, Z + 0.412], [0.15, 0.045, 0.008], 0.008); G.sur(N('t' + k)).en(M.cyan).boite([x, 0.20, Z + 0.422], [0.115, 0.018, 0.004], 0.003); }
  // tronçons, chariots et boutons de prise
  for (let k = 0; k < 5; k++) {
    G.sur(N('p' + k)); troncon(G, k); const w = [0.24, 0.13, 0.28, 0.17, 0.24][k], x0 = [0.12, 0, 0, 0, -0.18][k], yb = YR - Y;
    G.en(M.blindage).boite([x0, yb + 0.065, 0], [w, 0.040, 0.34], 0.014); for (const x of [-1, 1]) for (const z of [-0.26, 0.26]) G.en(M.canon).boite([x0 + x * (w - 0.06), yb + 0.020, z], [0.05, 0.026, 0.055], 0.008); G.en(M.ambre).dans([x0, 0, 0], () => { for (const q of [-1, 1]) G.dans([0, 0, 0], [q * 0.42, 0, 0], () => G.boite([0, -R - 0.030, 0], [w * 0.62, 0.038, 0.10], 0.012)); }); G.en(M.nuit).boite([x0, yb + 0.105, 0], [w * 0.55, 0.045, 0.24], 0.014);
    if (k !== 2) G.en(M.acier).boite([x0, R + 0.018, 0], [0.085, 0.024, 0.085], 0.010).cyl([x0, R + 0.075, 0], 0.034, 0.060).en(M.poli).cyl([x0, KN - 0.045, 0], 0.060, 0.045);
  }
  // le cœur : cylindre de lumière entre deux embouts, et sa tige de prise
  G.sur(N('coeur')).en(M.acier).cyl([-0.235, 0, 0], 0.165, 0.040, { axe: 'x' }).cyl([0.235, 0, 0], 0.165, 0.040, { axe: 'x' }).en(M.canon).boite([0, 0.185, 0], [0.24, 0.020, 0.050], 0.010).en(M.acier).cyl([0, 0.46, 0], 0.030, 0.27).en(M.poli).cyl([0, KN - 0.045, 0], 0.060, 0.045); for (let k = 0; k < 6; k++) G.dans([0, 0, 0], [(k / 6) * TAU + 0.5, 0, 0], () => G.en(M.poli).cyl([0, 0.150, 0], 0.012, 0.20, { axe: 'x' }));
  G.sur(N('lumiere')).en(M.cyan).cyl([0, 0, 0], 0.120, 0.195, { axe: 'x', seg: 40 });

  // ── trois bras, socles derrière le rail
  const BASES = [[XC - 1.55, 0, -1.98], [XC, 0, -2.02], [XC + 1.60, 0, -1.98]], bras = BASES.map((b, k) => brasRobot(F, G, N, 'r' + k, b));
  for (let k = 0; k < 3; k++) { G.sur(N('outil' + k)).en(M.canon).cyl([0, -0.155, 0], 0.066, 0.045).en(M.ambre).boite([0, -0.182, 0], [0.13, 0.020, 0.05], 0.010); if (k !== 1) G.en(M.email).boite([0, -0.180, 0.105], [0.115, 0.036, 0.050], 0.014); if (k !== 1) G.sur(N('lec' + k)).en(M.cyan).boite([0, -0.219, 0.105], [0.090, 0.004, 0.014], 0.002); for (const q of [-1, 1]) G.sur(N('d' + k + q)).en(M.acier).boite([q * 0.016, -0.252, 0], [0.018, 0.056, 0.040], 0.007).en(M.noir).boite([-q * 0.006, -0.272, 0], [0.006, 0.030, 0.034], 0.003); }

  pupitre(F, -2.75, 1.35, 0.15); mobilier(F, 'servante', -4.3, -2.2); mobilier(F, 'gaz', 5.9, -2.3); mobilier(F, 'caisses', -5.6, -2.0);

  // ── le ballet. Chaque transport : [tronçon, départ, arrivée, de, vers] ; le bras suit le bouton en ligne droite.
  const PORTE = [[0, 1.3, 2.7, 0, 1], [1, 4.8, 5.8, 0, 1], [1, 14.9, 15.9, 1, 0], [0, 17.8, 19.2, 1, 0]], ecart = (s, k) => { const i = k > 2 ? 4 - k : k; let e = 0; for (const [n, a, b, x, y] of PORTE) if (n === i && s >= a) e = x + (y - x) * souple((s - a) / (b - a)); return e; };
  const X = (k, e) => XC + REPOS[k] + [0.12, 0, 0, 0, -0.18][k] + ECART[k] * e, P = (k, e, h = 0) => [X(k, e), Y + PRISE + h, Z];
  const lateral = (n, j, rep, vise) => { // n : tronçon du bout, j : tronçon voisin ; les deux bras de côté dansent en miroir
    const lit = (k, d, h = 0.20) => [X(k, 1) + d, Y + PRISE + h, Z - 0.10];
    return clesPolaires(BASES[n ? 2 : 0], [[0, rep], [0.75, P(n, 0, HAUT)], [1.1, P(n, 0)], [1.3, P(n, 0)], [2.7, P(n, 1)], [2.95, P(n, 1)], [3.3, P(n, 1, HAUT)], [4.15, P(j, 0, HAUT)], [4.5, P(j, 0)], [4.8, P(j, 0)], [5.8, P(j, 1)], [6.05, P(j, 1)], [6.4, lit(j, -0.10)], [7.5, lit(j, 0.10)], [8.3, lit(n, -0.11)], [9.6, lit(n, 0.11)], [10.5, vise], [13.4, vise], [14.3, P(j, 1, HAUT)], [14.65, P(j, 1)], [14.9, P(j, 1)], [15.9, P(j, 0)], [16.15, P(j, 0)], [16.5, P(j, 0, HAUT)], [17.25, P(n, 1, HAUT)], [17.6, P(n, 1)], [17.8, P(n, 1)], [19.2, P(n, 0)], [19.45, P(n, 0)], [19.8, P(n, 0, HAUT)], [20.7, rep], [T, rep]]); };
  const gA = lateral(0, 1, [XC - 1.75, 2.45, -1.0], [XC - 0.62, 2.62, -0.62]), gB = lateral(4, 3, [XC + 1.80, 2.45, -1.0], [XC + 0.62, 2.62, -0.62]), RC = [XC, 2.72, -1.22];
  const PC = (h) => [XC, Y + PRISE + h, Z], gC = clesPolaires(BASES[1], [[0, RC], [9.3, RC], [10.1, PC(HAUT)], [10.5, PC(0)], [10.75, PC(0)], [11.75, PC(LEVEE)], [13.1, PC(LEVEE)], [14.1, PC(0)], [14.3, PC(0)], [14.6, PC(HAUT)], [15.4, RC], [T, RC]]);
  const prise = (s, L) => { let o = 1; for (const [a, b] of L) o = Math.min(o, 1 - souple((s - a) / 0.18) * (1 - souple((s - b) / 0.18))); return 0.066 + 0.045 * o; }, SERRE = [[1.11, 2.74], [4.52, 5.84], [14.68, 15.94], [17.61, 19.24]];

  const sol = peindreSol({ rect: [-10, -2.9, 20, 7.2], zones: [[A - 0.22, Z - 0.72, 2 * l + 0.44, 1.42, true]], caniveaux: [[-9, 1.95, 18, 0.16]], traces: [[-7, 2.7, 9, 2.9, 0.16]] });
  const FROID = [0.86, 0.93, 1], CYAN = [0.22, 0.72, 1.0], fen = (s, a, b, d = 0.3) => ph(s, a, a + d) * (1 - ph(s, b - d, b));
  const LUS = [9.4, 7.3, 12.8, 7.3, 9.4]; // instant où chaque tronçon est lu : son témoin s'allume
  function pose(s, E) {
    const vif = fen(s, 11.3, 13.2, 0.4), fin = fen(s, 19.5, 21.8, 0.6), pouls = 0.9 + 0.1 * Math.sin(TAU * 11 * (s / T));
    for (let k = 0; k < 5; k++) { E.met(N('p' + k), mat.pos(XC + REPOS[k] + ECART[k] * ecart(s, k), Y, Z)); E.met(N('t' + k), mat.pos(0, 0, 0), [0.06 + 1.1 * ph(s, LUS[k], LUS[k] + 0.25) * (1 - ph(s, 21.2, 21.8)), 0, 0]); }
    const h = LEVEE * souple((s - 10.75) / 1.0) * (1 - souple((s - 13.1) / 1.0)), yc = Y + h, force = (0.55 + 0.9 * vif + 0.8 * fin) * pouls; E.met(N('coeur'), mat.pos(XC, yc, Z)).met(N('lumiere'), mat.pos(XC, yc, Z), [force, 0, 0]); E.lampe([XC, yc, Z + 0.10], 1.5 + 0.5 * vif, CYAN, 2.4 + 3.6 * vif + 2.2 * fin, 0.22);
    [gA, gC, gB].forEach((g, k) => { let W = g(s, souple); if (k !== 1) for (const [n, a, b] of PORTE) if (s >= a && s <= b) { const t = k ? 4 - n : n; W = P(t, ecart(s, t)); }
      const r = bras[k](E, W, 0), o = prise(s, k === 1 ? [[10.52, 14.12]] : SERRE); E.met(N('outil' + k), r.mw); for (const q of [-1, 1]) E.met(N('d' + k + q), mat.mul(r.mw, mat.pos(q * o, 0, 0)));
      if (k === 1) return; const lu = Math.max(fen(s, 6.35, 7.6), fen(s, 8.2, 9.7)), v = Math.max(lu, vif); E.met(N('lec' + k), r.mw, [0.05 + 1.5 * v, 0, 0]); if (v < 0.02) return; const S0 = [W[0], W[1] - 0.225, W[2] + 0.105];
      if (lu > 0.02) { for (let i = -3; i <= 3; i++) { const a = 0.18 + i * 0.20; E.trait([S0[0] + i * 0.025, S0[1], S0[2]], [W[0] + i * 0.030, Y + (R + 0.01) * Math.cos(a), Z + (R + 0.01) * Math.sin(a)], 0.007, CYAN, 0.75 * lu); } E.lampe([W[0], S0[1] - 0.10, S0[2] + 0.22], 1.0, CYAN, 3.0 * lu, 0.12); }
      else { const d = k ? 1 : -1; for (let i = -2; i <= 2; i++) E.trait([S0[0] - d * 0.05, S0[1], S0[2]], [XC + d * 0.05 + i * 0.07, yc + 0.10, Z + 0.05], 0.007, CYAN, 0.9 * vif); } });
    E.lampe([XC, 3.1, 0.95], 3.2, FROID, 3.4, 0.05); E.lampe([XC - 2.3, 2.6, 0.9], 2.5, FROID, 2.3, 0); E.lampe([XC + 2.5, 2.6, 0.9], 2.5, FROID, 2.3, 0); E.lampe([-4.8, 2.8, 0.6], 3.0, FROID, 1.8, 0); E.lampe([6.4, 2.9, 0.8], 3.2, FROID, 2.0, 0);
  }
  const VAP = [0.56, 0.68, 0.78], jet = (t0, x) => ({ t0, t1: t0 + 0.8, n: 16, o: (t, r) => { const a = r() * TAU; return [x, Y + 0.5 * Math.cos(a), Z + 0.5 * Math.sin(a)]; }, v: (t, r) => [(r() - 0.5) * 0.5, 0.25 * r(), 0.5 * r()], vie: 1.4, r0: 0.05, r1: 0.32, monte: 0.18, frein: 1.8, col: VAP, a: 0.13 });
  return {
    T, cible: [1.30, 1.34, -0.05], ech: 0.0092, fixe: F.fini(), mobile: G.fini(), sol, neon: [2.344, -2.8], cle: { dir: [-0.42, 0.86, 0.46], col: [3.0, 3.2, 3.5] }, boite: [-8.8, 10.0, 3.4, -3.4, 3.4], teinte: [0.022, 0.032, 0.046], expo: 1.02,
    flaques: new Float32Array([-4.4, 1.6, 2.4, 0.7, -0.6, 1.5, 2.4, 0.8, 2.6, 1.5, 2.6, 0.9, 6.2, 1.4, 2.8, 0.8, 0.13, 0, 0, 0, 0.13, 0, 0, 0]),
    etincelles: new Float32Array(0), fumees: fumees(T, [jet(1.35, XC - 0.75), jet(1.35, XC + 0.85), jet(4.85, XC - 0.40), jet(4.85, XC + 0.40), jet(19.1, XC - 0.75), jet(19.1, XC + 0.85)]), pose,
  };
}
