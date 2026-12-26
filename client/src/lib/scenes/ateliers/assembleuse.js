// Assembleuse : le socle arrive sur son plateau, le premier bras y pose le corps du moteur, le second le soude en tournant autour,
// le premier rapporte le couvercle, la visseuse serre les quatre vis ; au poste suivant, un anneau de lumière contrôle la pièce.
// Cycle de 11 s, un plateau par cycle. Chaque pièce tenue l'est par une pince visible, chaque bras tourne autour de son socle.
import { Forge, mat, v3 } from './forge.js';
import { mobilier, brasRobot, convoyeur, mur, peindreSol, pupitre, rouleaux } from './hall.js';
import { cl, clesPolaires, cles, doux, etincelles, fumees, mix, ph, souple } from './gestes.js';
import { plaque } from './embleme.js';
import { M } from './matieres.js';

const T = 11, PAS = 3.6, AV = 1.4, YT = 0.86, YS = 1.025, YR = 0.84, YC = 1.22, FX = -3.21, ZS = -1.1, ZC = -1.95, ESP = 0.62;
const BA = [-1.5, 0, -1.25], BB = [1.5, 0, -1.25], HP = 0.25, HC = 0.04, PR = 0.25;
const VIS = [[-0.33, 0.23], [0.33, 0.23], [0.33, -0.23], [-0.33, -0.23]];
// le premier bras : [instant, place du poignet]
const PC = [0, YS + 2 * HP + PR, 0], CC = [0, YS + 2 * HP + 2 * HC + PR, 0], SF = [FX, YR + 2 * HP + PR, ZS], CF = [FX, YC + 2 * HC + PR + 0.03, ZC], ATT = [-1.85, 2.24, 0.45], haut = (q, y) => [q[0], y, q[2]];
const brasA = clesPolaires(BA, [[0, ATT], [0.95, ATT], [1.75, haut(PC, 2.22)], [2.15, PC], [2.35, PC], [2.62, haut(PC, 2.2)], [3.72, haut(CF, 2.2)], [4.1, CF], [4.3, CF], [4.65, haut(CF, 2.2)], [4.75, haut(CF, 2.2)], [5.8, haut(CC, 2.25)], [6.15, CC], [6.32, CC], [6.6, haut(CC, 2.3)], [7.7, haut(SF, 2.15)], [8.1, SF], [8.3, SF], [8.7, haut(SF, 2.2)], [9.8, ATT], [T, ATT]]);
const FERME = 0.262, OUVERT = 0.35;
const pince = (s) => cles([[0, [FERME]], [2.15, [FERME]], [2.33, [OUVERT]], [4.1, [OUVERT]], [4.27, [0.272]], [6.15, [0.272]], [6.3, [OUVERT]], [8.1, [OUVERT]], [8.27, [FERME]], [T, [FERME]]], s)[0];
// la torche
const RB = [1.34, 2.2, -0.62], WS = [0, YS + 0.925, 0], S0 = 3.35, S1 = 5.05;
const brasB = clesPolaires(BB, [[0, RB], [2.62, RB], [3.17, [0.12, 2.16, 0]], [3.32, WS], [S1 + 0.03, WS], [S1 + 0.18, [0.12, 2.16, 0]], [5.75, RB], [T, RB]]);
const tour = (s) => ph(s, S0, S1);
// au repos la torche est tournée vers la gauche, loin de son propre bras et du tapis
const lacetB = (s) => (s < 3.3 ? -Math.PI * (1 - doux(ph(s, 2.62, 3.17))) : s < S1 + 0.18 ? tour(s) * 2 * Math.PI : Math.PI * (2 - doux(ph(s, S1 + 0.18, 5.75))));
const pointe = (s) => { const a = tour(s) * 2 * Math.PI; return [0.285 * Math.cos(a), YS + 0.028, 0.285 * Math.sin(a)]; };
// la visseuse : descend, visse, remonte, d'une vis à la suivante
const V0 = 7.1, DV = 0.85, tV = (i) => V0 + DV * i, HV = 0.10;
const enfonce = (s, i) => HV * (1 - cl((s - tV(i) - 0.27) / 0.27));
const RV = [0, 2.12, -0.46], TV = 0.034; // hauteur de la tête de vis
function visseuse(s) {
  if (s <= V0 - 0.3 || s >= tV(4) + 0.4) return RV; const sur = (i, h) => [VIS[i][0], YS + TV + h, VIS[i][1]];
  if (s < V0) return mixP(RV, sur(0, HV + 0.42), doux(ph(s, V0 - 0.3, V0)));
  if (s >= tV(4)) return mixP(sur(3, 0.52), RV, doux(ph(s, tV(4), tV(4) + 0.4)));
  const i = Math.floor((s - V0) / DV), u = s - tV(i); if (u < 0.25) return mixP(sur(i, 0.52), sur(i, HV), doux(u / 0.25)); if (u < 0.55) return sur(i, enfonce(s, i));
  const n = Math.min(3, i + 1); return u < 0.64 ? sur(i, 0.52 * doux((u - 0.55) / 0.09)) : mixP(sur(i, 0.52), sur(n, 0.52), doux((u - 0.64) / 0.21));
}
const mixP = (a, b, u) => a.map((x, k) => x + (b[k] - x) * u);

/** Le corps du moteur : carter à ailettes, tôles, bobinage de cuivre visible par le dessus. */
function corps(g) {
  g.marque(11).en(M.blindage).bague([0, 0, 0], 0.212, 0.168, HP - 0.012, { seg: 40 }); for (let k = 0; k < 30; k++) g.dans([0, 0, 0], [0, (k / 30) * 2 * Math.PI, 0], () => g.boite([0.228, -0.005, 0], [0.022, 0.185, 0.0075], 0.004));
  g.en(M.usine).tour([0, 0, 0], [[0.168, -HP], [0.262, -HP], [0.262, -HP + 0.03], [0.225, -HP + 0.045], [0.168, -HP + 0.045]], { ch: 0.006, seg: 40 }).bague([0, HP - 0.022, 0], 0.247, 0.166, 0.022, { seg: 40 });
  g.en(M.canon).cyl([0, -0.03, 0], 0.17, 0.16); g.en(M.bobine).tore([0, 0.145, 0], 0.122, 0.036, { seg: 36, n: 9 }); for (let k = 0; k < 12; k++) g.en(M.cuivre).dans([0, 0, 0], [0, (k / 12) * 2 * Math.PI, 0], () => g.boite([0.122, 0.172, 0], [0.036, 0.022, 0.021], 0.012));
  g.en(M.acier).cyl([0, 0.11, 0], 0.068, 0.06).en(M.poli).cyl([0, 0.18, 0], 0.026, 0.07);
}
function couvercle(g) {
  g.marque(12).en(M.clair).tour([0, 0, 0], [[0, -HC], [0.258, -HC], [0.258, -0.004], [0.215, 0.022], [0.12, HC - 0.004], [0, HC - 0.004]], { ch: 0.006, seg: 44 }); for (let k = 0; k < 8; k++) g.dans([0, 0, 0], [0, ((k + 0.5) / 8) * 2 * Math.PI, 0], () => g.en(M.clair).boite([0.185, 0.03, 0], [0.05, 0.012, 0.009], 0.005));
  g.en(M.usine).bague([0, 0.044, 0], 0.078, 0.034, 0.014).en(M.poli).cyl([0, 0.05, 0], 0.024, 0.03); g.en(M.acier).couronne([0, 0.0, 0], 0.236, 6, 0.012);
}
const anneauTemoin = (g) => g.bague([0, 0.040, 0], 0.128, 0.112, 0.007, { seg: 40 });
function plateau(g) { // origine : dessus du tapis
  g.marque(13).en(M.canon).boite([0, 0.034, 0], [0.58, 0.032, 0.47], 0.015).en(M.acier).boite([0, 0.069, 0], [0.54, 0.004, 0.43], 0.003); for (const x of [-1, 1]) for (const z of [-1, 1]) { g.en(M.ambre).boite([x * 0.52, 0.085, z * 0.41], [0.045, 0.028, 0.045], 0.01); g.en(M.poli).cyl([x * 0.52, 0.12, z * 0.41], 0.014, 0.02); }
  g.en(M.blindage).boite([0, 0.118, 0], [0.42, 0.047, 0.32], 0.02); g.en(M.acier).bague([0, 0.166, 0], 0.285, 0.24, 0.004); for (const [x, z] of VIS) g.en(M.acier).cyl([x, 0.166, z], 0.052, 0.005);
  g.en(M.canon).boite([0, 0.12, 0.322], [0.16, 0.022, 0.006], 0.004);
}
const vis = (g) => g.marque(14).en(M.poli).vis([0, 0, 0], 0.036).en(M.acier).cyl([0, 0.004, 0], 0.044, 0.005).cyl([0, -0.055, 0], 0.017, 0.055);

/** Pour l'essai des gestes (outils/essai-gestes.mjs). */
export const GESTES = { T, BA, BB, brasA, brasB, visseuse, porte: (s) => (s < 2.24 || s > 8.2 ? 2 * HP : s > 4.2 && s < 6.24 ? 2 * HC : 0) };

export function assembleuse() {
  const F = new Forge(), G = new Forge(); let np = 1; const noms = {}, P = (n) => (noms[n] ??= np++);
  mur(F, -2.9, { neonY: 2.35, graine: 9, travees: 'cbadebcabd' }); plaque(F, [-1.965, 1.62, -2.90], 0.150, M.blindage);
  mobilier(F, 'caisses', 3.25, -2.3); mobilier(F, 'futs', 5.3, -2.35); mobilier(F, 'servante', -0.1, -2.45);
  convoyeur(F, G, P('tapis'), { x0: -12, x1: 12, z: 0, y: YT, hw: 0.56, pieds: 1.8, pied0: 0.9 });
  rouleaux(F, { a: -9, b: FX + 0.34, c: ZS, y: YR, hw: 0.27, pas: 0.155 }); rouleaux(F, { a: -9, b: FX + 0.34, c: ZC, y: YC, hw: 0.29, pas: 0.155 });
  const bA = brasRobot(F, G, P, 'A', BA), bB = brasRobot(F, G, P, 'B', BB);

  // ── la pince : corps, glissière, deux doigts qui se rapprochent
  G.sur(P('pince')).en(M.canon).boite([0, -0.152, 0], [0.13, 0.045, 0.075], 0.018).en(M.clair).boite([0, -0.205, 0], [0.34, 0.016, 0.055], 0.006).en(M.poli).boite([0, -0.198, 0.058], [0.33, 0.008, 0.007], 0.003).boite([0, -0.198, -0.058], [0.33, 0.008, 0.007], 0.003).en(M.cyan).boite([0, -0.152, 0.077], [0.05, 0.008, 0.003], 0.002).boite([0, -0.152, -0.077], [0.05, 0.008, 0.003], 0.002);
  for (const k of [0, 1]) { G.sur(P('doigt' + k)).en(M.ambre).boite([0.045, -0.238, 0], [0.044, 0.028, 0.062], 0.01).en(M.clair).boite([0.045, -0.315, 0], [0.019, 0.08, 0.044], 0.008).en(M.noir).boite([0.014, -0.325, 0], [0.014, 0.05, 0.055], 0.006); }
  // ── la torche coudée
  G.sur(P('torche')).en(M.canon).cyl([0, -0.15, 0], 0.07, 0.045).en(M.nuit).tuyau([[0, -0.17, 0], [0.0, -0.235, 0], [0.40, -0.235, 0], [0.425, -0.55, 0], [0.352, -0.76, 0]], 0.036, { coude: 0.1, seg: 14 }).en(M.noir).tuyau([[0.02, -0.17, 0.045], [0.12, -0.17, 0.045], [0.44, -0.20, 0.04], [0.475, -0.46, 0.03]], 0.013);
  G.en(M.cuivre).tuyau([[0.352, -0.76, 0], [0.303, -0.868, 0]], 0.027, { seg: 12 }).en(M.poli).tuyau([[0.306, -0.86, 0], [0.290, -0.893, 0]], 0.010); G.en(M.acier).tuyau([[0.362, -0.73, 0], [0.346, -0.775, 0]], 0.042, { seg: 14 });
  // ── le portique de vissage
  F.sur(0); for (const s of [-1, 1]) { F.en(M.acier).boite([s * 0.92, 0.03, -1.62], [0.22, 0.03, 0.2], 0.012); for (const [u, w] of [[-0.15, -0.13], [0.15, -0.13], [-0.15, 0.13], [0.15, 0.13]]) F.vis([s * 0.92 + u, 0.06, -1.62 + w], 0.022); F.en(M.nuit).boite([s * 0.92, 1.36, -1.62], [0.11, 1.32, 0.11], 0.028); F.en(M.canon).boite([s * 0.92, 1.4, -1.505], [0.055, 1.0, 0.007], 0.004); F.en(M.neon).boite([s * 0.92 - s * 0.112, 1.6, -1.56], [0.003, 0.6, 0.012], 0.002); }
  F.en(M.ambre).boite([0, 2.78, -1.62], [1.14, 0.13, 0.13], 0.035).en(M.poli).boite([0, 2.922, -1.56], [1.05, 0.014, 0.018], 0.005).boite([0, 2.922, -1.68], [1.05, 0.014, 0.018], 0.005); for (const s of [-1, 1]) F.en(M.danger).boite([s * 1.155, 2.78, -1.62], [0.025, 0.135, 0.135], 0.01);
  F.en(M.canon).cyl([1.0, 2.98, -1.62], 0.035, 0.07); F.en(M.vert).cyl([1.0, 3.09, -1.62], 0.04, 0.035); F.en(M.canon).cyl([1.0, 3.135, -1.62], 0.042, 0.01); F.en(M.orange).cyl([1.0, 3.18, -1.62], 0.04, 0.03); F.en(M.canon).cyl([1.0, 3.22, -1.62], 0.042, 0.012);
  G.sur(P('vX')).en(M.canon).boite([0, 2.985, -1.62], [0.17, 0.05, 0.15], 0.02).en(M.acier).cyl([-0.24, 3.0, -1.62], 0.06, 0.1, { axe: 'x' });
  G.sur(P('vZ')).en(M.nuit).boite([0, 3.11, -0.92], [0.075, 0.075, 1.0], 0.02).en(M.poli).boite([0.08, 3.11, -0.92], [0.007, 0.018, 0.95], 0.004).boite([-0.08, 3.11, -0.92], [0.007, 0.018, 0.95], 0.004).en(M.ambre).boite([0, 2.86, 0], [0.105, 0.36, 0.10], 0.03).en(M.canon).boite([0, 2.86, 0.106], [0.05, 0.28, 0.006], 0.004).en(M.acier); for (const y of [2.6, 3.12]) for (const x of [-0.08, 0.08]) G.vis([x, y, 0.10], 0.013, 'z');
  G.sur(P('vY')).en(M.poli).cyl([0, 1.0, 0], 0.042, 0.56).en(M.canon).cyl([0, 0.38, 0], 0.082, 0.13); for (let i = 0; i < 5; i++) G.en(M.acier).cyl([0, 0.29 + i * 0.045, 0], 0.092, 0.008, { ch: 0.003 }); G.en(M.ambre).cyl([0, 0.52, 0], 0.088, 0.03).en(M.acier).cyl([0, 0.215, 0], 0.058, 0.04).en(M.cyan).bague([0, 0.245, 0], 0.086, 0.07, 0.007);
  G.sur(P('vM')).en(M.usine).cyl([0, 0.145, 0], 0.036, 0.045, { seg: 6 }).en(M.poli).cyl([0, 0.055, 0], 0.017, 0.055, { seg: 6 }).cyl([0, 0.012, 0], 0.040, 0.016, { seg: 12 });
  // ── le contrôle : colonne, chariot, anneau de lumière
  F.sur(0).dans([PAS, 0, 0], () => { F.en(M.acier).boite([0, 0.03, -1.14], [0.26, 0.03, 0.2], 0.012); for (const [u, w] of [[-0.19, -0.13], [0.19, -0.13], [-0.19, 0.13], [0.19, 0.13]]) F.vis([u, 0.06, -1.14 + w], 0.022); F.en(M.nuit).boite([0, 1.4, -1.14], [0.15, 1.36, 0.12], 0.03); F.en(M.poli).boite([-0.085, 1.45, -1.01], [0.018, 1.15, 0.012], 0.005).boite([0.085, 1.45, -1.01], [0.018, 1.15, 0.012], 0.005); F.en(M.canon).boite([0, 1.45, -1.012], [0.05, 1.15, 0.008], 0.004); F.en(M.ambre).boite([0, 2.78, -1.14], [0.17, 0.03, 0.14], 0.014); F.en(M.canon).cyl([0, 2.87, -1.14], 0.075, 0.07);
    F.en(M.nuit).boite([0.42, 0.62, -1.2], [0.2, 0.6, 0.18], 0.03); F.en(M.verre).boite([0.42, 1.0, -1.015], [0.14, 0.1, 0.006], 0.004); F.en(M.ecran).carre([0.42, 1.0, -1.006], [0.125, 0, 0], [0, 0.085, 0]); F.en(M.ouies).boite([0.42, 0.45, -1.016], [0.14, 0.16, 0.006], 0.003); });
  G.sur(P('anneau')).en(M.ambre).boite([0, 0, -0.93], [0.15, 0.13, 0.07], 0.025).en(M.nuit).boite([0.0, 0, -0.72], [0.06, 0.045, 0.16], 0.015).en(M.acier).vis([-0.1, 0.07, -0.86], 0.016, 'z').vis([0.1, 0.07, -0.86], 0.016, 'z').vis([-0.1, -0.07, -0.86], 0.016, 'z').vis([0.1, -0.07, -0.86], 0.016, 'z');
  G.en(M.nuit).bague([0, 0, 0], 0.585, 0.492, 0.055, { seg: 56 }).en(M.ambre).bague([0, 0.06, 0], 0.575, 0.505, 0.008, { seg: 56 }).en(M.acier).couronne([0, 0.066, 0], 0.54, 12, 0.012);
  G.sur(P('lumiere')).en(M.neon).bague([0, -0.012, 0], 0.4935, 0.482, 0.022, { seg: 56 });

  // ── ce qui circule
  for (let j = 0; j < 6; j++) { G.sur(P('pal' + j)); plateau(G); if (j === 5) break; if (j !== 2) for (const [x, z] of VIS) G.dans([x, YS - YT + (j < 2 ? HV : 0), z], () => vis(G)); if (j > 2) { G.sur(P('corps' + j)); corps(G); G.sur(P('couv' + j)); couvercle(G); } }
  for (let i = 0; i < 4; i++) { G.sur(P('vis' + i)); vis(G); }
  for (const n of ['corpsP', 'corpsN']) { G.sur(P(n)); corps(G); } G.sur(P('couvercle')); couvercle(G);
  for (let i = 1; i < 9; i++) { G.sur(P('rS' + i)); corps(G); G.sur(P('rC' + i)); couvercle(G); }
  for (const j of ['', '3', '4']) G.sur(P('cordon' + j)).marque(15).en(M.cordon).tore([0, 0, 0], 0.268, 0.013, { seg: 64, n: 7 });
  for (const j of [3, 4]) { G.sur(P('temoin' + j)).marque(16).en(M.vert); anneauTemoin(G); }
  pupitre(F, -4.7, 1.5, 0.15);

  const sol = peindreSol({ rect: [-10, -3, 20, 7.4], zones: [[-2.25, -2.0, 4.5, 2.98], [PAS - 0.75, -1.45, 1.5, 2.43]], caniveaux: [[-10, 1.95, 20, 0.2]], traces: [[-10, 1.05, 7.4, 1.13, 0.1], [2.9, 1.05, 10, 1.13, 0.1]] });
  const FROID = [0.62, 0.80, 1], BLEU = [0.45, 0.68, 1], VERT = [0.25, 1, 0.5], CHAUD = [1, 0.5, 0.2];
  const scan = (s) => cles([[0, [2.36]], [AV + 0.1, [2.36]], [2.6, [1.14]], [4.6, [1.62]], [6.6, [1.14]], [8.0, [2.36]], [T, [2.36]]], s, souple)[0];

  function pose(s, E) {
    const a = souple(s / AV), X = (j) => PAS * (j - 3 + a), I = mat.pos(0, 0, 0); E.met(P('tapis'), I, [0, PAS * a, 0.56]);
    for (let j = 0; j < 6; j++) E.met(P('pal' + j), mat.pos(X(j), YT, 0));
    // premier bras et ce qu'il tient ; la pince travaille en travers du bras, entre deux pièces de la rangée
    const WA = brasA(s), lac = Math.atan2(WA[2] - BA[2], WA[0] - BA[0]) + Math.PI / 2, rA = bA(E, WA, lac), g = pince(s); E.met(P('pince'), rA.mw).met(P('doigt0'), mat.mul(rA.mw, mat.pos(g - 0.0, 0, 0))).met(P('doigt1'), mat.mul(rA.mw, mat.mul(mat.ry(Math.PI), mat.pos(g - 0.0, 0, 0))));
    const tenu = (h) => mat.mul(rA.mw, mat.pos(0, -PR - h, 0)), x2 = X(2);
    E.met(P('corpsP'), s < 2.24 ? tenu(HP) : mat.pos(x2, YS + HP, 0)); E.met(P('corpsN'), s < 8.2 ? mat.pos(FX, YR + HP, ZS) : tenu(HP));
    E.met(P('couvercle'), s < 4.2 ? mat.pos(FX, YC + HC + 0.03, ZC) : s < 6.24 ? tenu(HC) : mat.pos(x2, YS + 2 * HP + HC, 0));
    const rs = souple(ph(s, 8.85, 9.75)), rc = souple(ph(s, 4.8, 5.6)); for (let i = 1; i < 9; i++) { E.met(P('rS' + i), mat.pos(FX - ESP * (i - rs), YR + HP, ZS)); E.met(P('rC' + i), mat.pos(FX - ESP * (i - rc), YC + HC + 0.03, ZC)); }
    for (const j of [3, 4]) E.met(P('corps' + j), mat.pos(X(j), YS + HP, 0)).met(P('couv' + j), mat.pos(X(j), YS + 2 * HP + HC, 0));
    // torche
    const WB = brasB(s), rB = bB(E, WB, lacetB(s)); E.met(P('torche'), rB.mw); const arc = s > S0 && s < S1;
    if (s > S0) E.met(P('cordon'), mat.pos(0, YS + 0.012, 0), [s < S1 ? 1 : Math.exp(-(s - S1) * 1.1) * (1 - ph(s, 9, T)), 0, Math.max(0.002, tour(s))]); for (const j of [3, 4]) E.met(P('cordon' + j), mat.pos(X(j), YS + 0.012, 0), [0.001, 0, 1]);
    if (arc) { const q = pointe(s), f = 0.72 + 0.28 * Math.sin(s * 173) * Math.sin(s * 97), dv = [q[0] * 1.35, q[1] + 0.10, q[2] * 1.35]; E.lampe(dv, 3.6, BLEU, 4.0 * f); E.halo(q, 0.10, [0.85, 0.93, 1], 9 * f); E.halo(q, 0.52, BLEU, 0.55 * f); E.halo(q, 0.34, [0.7, 0.85, 1], 1.2 * f, 1); }
    if (s > S0 && s < 8) E.lampe([0, 1.15, 0.45], 1.2, CHAUD, 0.5 * (s < S1 ? tour(s) : Math.exp(-(s - S1) * 1.2)));
    // visseuse
    const v = visseuse(s); E.met(P('vX'), mat.pos(v[0], 0, 0)).met(P('vZ'), mat.pos(v[0], 0, v[2])).met(P('vY'), mat.pos(...v)); let tr = 0; for (let i = 0; i < 4; i++) tr += cl((s - tV(i) - 0.25) / 0.30); E.met(P('vM'), mat.mul(mat.pos(...v), mat.ry(-tr * 2 * Math.PI * 3)));
    for (let i = 0; i < 4; i++) { const h = enfonce(s, i); E.met(P('vis' + i), mat.mul(mat.pos(x2 + VIS[i][0], YS + h, VIS[i][1]), mat.ry(-cl((s - tV(i) - 0.25) / 0.30) * 2 * Math.PI * 3))); }
    // contrôle
    const y = scan(s), ok = ph(s, 6.4, 6.7), allume = doux(ph(s, AV, 2.0)) * (1 - doux(ph(s, 7.4, 8.2))), sc = 0.08 + 0.62 * allume; E.met(P('anneau'), mat.pos(PAS, y, 0)); E.met(P('lumiere'), mat.pos(PAS, y, 0), [sc]);
    E.lampe([PAS, y - 0.08, 0.05], 2.0, FROID, 1.7 * allume + 0.12); E.halo([PAS, y, 0.0], 0.95, FROID, 0.16 * allume);
    if (ok > 0) E.met(P('temoin3'), mat.pos(X(3), YS + 2 * HP + HC, 0), [Math.max(0.004, ok)]); E.met(P('temoin4'), mat.pos(X(4), YS + 2 * HP + HC, 0), [1]); for (const j of [3, 4]) E.halo([X(j), YS + 2 * HP + 0.09, 0], 0.3, VERT, 0.35 * (j === 3 ? ok : 1));
  }

  const appui = (x, z) => (Math.abs(x) < 0.42 && Math.abs(z) < 0.32 ? YS : Math.abs(z) < 0.56 ? YT : 0);
  const soude = [{ t0: S0 + 0.02, t1: S1 - 0.02, n: 900, vie: 0.7, taille: 0.8, force: 0.9, trainee: 0.026, o: (t) => pointe(t), v: (t, R) => { const p = pointe(t), k = v3.nrm([p[0], 0, p[2]]), a = Math.atan2(k[2], k[0]) + (R() - 0.5) * 2.0, v = 1 + 2.7 * R(); return [Math.cos(a) * v, 0.5 + 2.6 * R(), Math.sin(a) * v]; } },
    { t0: S0 + 0.05, t1: S1, n: 160, vie: 1.2, taille: 1.1, force: 1.2, trainee: 0.03, o: (t) => pointe(t), v: (t, R) => { const p = pointe(t), k = v3.nrm([p[0], 0, p[2]]), a = Math.atan2(k[2], k[0]) + (R() - 0.5) * 2.6, v = 1.4 + 2.2 * R(); return [Math.cos(a) * v, 1.4 + 2.4 * R(), Math.sin(a) * v]; } }];
  const fum = [{ t0: S0 + 0.1, t1: S1 + 0.5, n: 34, o: (t, R) => { const p = pointe(t); return [p[0], p[1] + 0.03, p[2]]; }, v: (t, R) => [(R() - 0.5) * 0.2, 0.25, (R() - 0.5) * 0.2], vie: 2.2, r0: 0.03, r1: 0.42, monte: 0.42, frein: 1.6, col: [0.45, 0.55, 0.70], a: 0.13 }];
  return {
    T, cible: [-0.5, 1.5, -0.9], ech: 0.0099, fixe: F.fini(), mobile: G.fini(), sol, neon: [2.344, -2.8], cle: { dir: [-0.40, 0.86, 0.48], col: [3.7, 3.85, 4.1] }, boite: [-8.4, 7.6, 3.9, -3.4, 3.2], teinte: [0.020, 0.030, 0.044], expo: 1.0, brume: [0.042, 0.006],
    flaques: new Float32Array([-0.2, -0.3, 3.3, 1.05, -5.0, -1.0, 2.8, 0.85, PAS + 0.2, -0.1, 2.5, 0.8, 7.4, 0.3, 2.0, 0.5, -8.4, 0.2, 2.0, 0.4, 0.13, 0, 0, 0]),
    etincelles: etincelles(T, soude, appui), fumees: fumees(T, fum), pose, np,
  };
}
