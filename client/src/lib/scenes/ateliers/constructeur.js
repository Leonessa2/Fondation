// Constructeur : la tourelle se monte sur son chariot (noyau, tête, double canon, visée, vis), passe au contrôle, tire sa rafale
// d'essai dans le tunnel suspendu, reçoit sa lumière dorée et s'en va. La chorégraphie est celle que Preda a validée (D1220) :
// mêmes instants, mêmes places ; seuls les volumes, les matières et la lumière sont refaits. Cycle de 11 s.
import { Forge, mat, v3 } from './forge.js';
import { mobilier, brasRobot, mur, peindreSol, rouleaux } from './hall.js';
import { cl, clesPolaires, cles, doux, etincelles, fumees, mix, ph } from './gestes.js';
import { coulee } from './embleme.js';
import { M } from './matieres.js';

const T = 11, XW = -5.6, XA = -1.4, TIRS = [7.0, 7.12, 7.24, 7.36, 7.48, 7.6], up = (q, d) => [q[0], q[1] + d, q[2]], fr = (x) => x - Math.floor(x);
const BASES = [[-1.7, 0, -1.5], [1.7, 0, -1.5], [0, 0, -1.7], [2.7, 0, 1.5]], REPOS = [[-2.0, 2.0, -1.0], [2.0, 2.0, -1.0], [0, 1.9, -1.1]];
const Xf = (x) => (x < 0.9 ? XW + (XA - XW) * doux(x / 0.9) : x < 1.9 ? XA : x < 2.5 ? XA * (1 - doux((x - 1.9) / 0.6)) : x < 8.6 ? 0 : 12 * cl((x - 8.6) / 2) ** 2);
const yawF = (x) => { if (x < 5.7 || x >= 6.5) return 0; const u = (x - 5.7) / 0.8; return 0.4 * Math.sin(6.2832 * u) * (u < 0.5 ? 1 : 0.45); };
const pitchF = (x) => (x >= 5.7 && x < 6.5 ? 0.15 * Math.sin((Math.PI * (x - 5.7)) / 0.8) : x >= 6.5 && x < 7.9 ? 0.22 * doux((x - 6.5) / 0.3) : x >= 7.9 && x < 8.3 ? 0.22 * (1 - doux((x - 7.9) / 0.4)) : 0);
// noyau, canon, visée, vis : les images clés d'origine
const CD = [XA, 0.89, 0], CS = [-3.2, 0.96, -1.2], R0 = up(CD, 0.6);
const K0 = [[0, R0], [0.9, R0], [1.12, up(CD, 0.17)], [1.3, up(CD, 0.17)], [1.52, up(CD, 0.5)], [2.1, REPOS[0]], [5.1, REPOS[0]], [5.7, up(CS, 0.5)], [5.88, up(CS, 0.17)], [6.02, up(CS, 0.17)], [6.22, up(CS, 0.5)], [7.1, R0]];
const FF = -Math.PI / 2, FO = [3.2, 0.93, -1.2], OA = [1.28, 1.17, 0], OI = [0.78, 1.17, 0], R1 = [1.6, 2.05, -0.85], wOf = (O, th) => [O[0] + Math.cos(th) * 0.025, O[1] + 0.26, O[2] + Math.sin(th) * 0.025], WP = wOf(FO, FF), WA = wOf(OA, 0), WI = wOf(OI, 0);
const K1 = [[0, R1], [2.95, R1], [3.3, up(WA, 0.3)], [3.45, WA], [3.7, WI], [3.95, WI], [4.2, up(WI, 0.35)], [4.9, up(WP, 0.5)], [5.08, WP], [5.22, WP], [5.42, up(WP, 0.5)], [6.3, R1]], KT = [[0, [0]], [4.2, [0]], [4.9, [FF]], [5.42, [FF]], [6.3, [0]]];
const OS = [3.45, 0.98, 2.4], OD = [0.05, 1.53, 0.15], RO = [4.3, 1.4, 2.1], brasV = clesPolaires(BASES[3], [[0, RO], [2.55, RO], [3.35, up(OD, 0.25)], [3.5, up(OD, 0.17)], [3.64, up(OD, 0.17)], [3.84, up(OD, 0.25)], [4.75, up(OS, 0.25)], [4.9, up(OS, 0.17)], [5.04, up(OS, 0.17)], [5.2, up(OS, 0.25)], [6.0, RO]]);
const BOL = [[0.13, 0.27], [-0.17, 0.27], [0.13, -0.27], [-0.17, -0.27]], prOf = (k) => 0.03 * (1 - k) + 0.006, KV = [[0, REPOS[2]], [3.75, REPOS[2]]];
BOL.forEach(([x, z], i) => { const t = 4.0 + i * 0.36, h = [x, 1.43 + prOf(0) + 0.45, z]; KV.push([t, h], [t + 0.06, [x, 1.43 + prOf(0) + 0.3, z]], [t + 0.26, [x, 1.43 + prOf(1) + 0.3, z]], [t + 0.32, h]); }); KV.push([5.7, REPOS[2]]);
const serre = (s, i) => cl((s - 4.06 - i * 0.36) / 0.2);

// ── les pièces de la tourelle
function base(g) { // le socle blindé, dans le repère du chariot : huit plaques boulonnées autour d'un puits
  g.marque(21).en(M.canon).bague([0, 0.62, 0], 0.575, 0.30, 0.262, { seg: 48 }).cyl([0, 0.72, 0], 0.302, 0.045); g.en(M.acier).cyl([0, 0.405, 0], 0.72, 0.045, { seg: 56 }).couronne([0, 0.45, 0], 0.665, 16, 0.017);
  for (let k = 0; k < 8; k++) g.dans([0, 0, 0], [0, (k * Math.PI) / 4, 0], () => { g.en(M.blindage).dans([0.565, 0.655, 0], () => g.profil([[-0.03, -0.17], [0.055, -0.17], [0.055, 0.10], [-0.005, 0.205], [-0.03, 0.205]], 0.228, 0.014)); g.en(M.danger).boite([0.596, 0.462, 0], [0.012, 0.022, 0.215], 0.005); g.en(M.acier); for (const y of [0.54, 0.70]) for (const z of [-0.18, 0.18]) g.vis([0.62, y, z], 0.014, 'x'); g.en(M.canon).boite([0.58, 0.655, 0.2475], [0.03, 0.19, 0.012], 0.006); });
  g.en(M.usine).bague([0, 0.878, 0], 0.555, 0.31, 0.012, { seg: 56 }); g.en(M.poli).tore([0, 0.89, 0], 0.5, 0.028, { seg: 64, n: 12 }); g.en(M.acier).couronne([0, 0.888, 0], 0.395, 12, 0.016);
  g.en(M.cyan).tore([0, 0.452, 0], 0.612, 0.010, { seg: 56, n: 6 });
}
function noyau(g) { g.marque(22).en(M.canon).cyl([0, 0, 0], 0.235, 0.055, { seg: 40 }); g.en(M.usine).bague([0, 0.045, 0], 0.238, 0.19, 0.014, { seg: 40 }); for (let k = 0; k < 10; k++) g.en(M.cuivre).dans([0, 0, 0], [0, (k / 10) * 6.283, 0], () => g.boite([0.228, -0.01, 0], [0.016, 0.03, 0.026], 0.006)); g.en(M.acier).cyl([0, 0.06, 0], 0.055, 0.02).couronne([0, 0.058, 0], 0.215, 5, 0.010); }
const feuNoyau = (g) => g.marque(23).en(M.cyan).tore([0, 0.058, 0], 0.155, 0.011, { seg: 40, n: 6 }).tore([0, 0.058, 0], 0.095, 0.006, { seg: 32, n: 6 });
function tete(g) { // blindage en couches : coque centrale, joues, plaques de toit inclinées
  const coque = [[-0.55, -0.25], [0.55, -0.25], [0.55, -0.012], [0.196, 0.26], [-0.22, 0.26], [-0.55, 0.054]];
  g.marque(24).en(M.blindage).profil(coque, 0.345, 0.018); g.en(M.canon).boite([0, -0.235, 0], [0.50, 0.03, 0.42], 0.012);
  g.miroir('z', () => { g.en(M.blindage).dans([0, 0, 0.402], () => g.profil([[-0.53, -0.21], [0.52, -0.21], [0.52, -0.02], [0.36, 0.105], [-0.44, 0.105], [-0.53, 0.05]], 0.052, 0.018));
    g.dans([-0.02, 0.186, 0.385], [0.695, 0, 0], () => { g.en(M.nuit).boite([-0.16, 0, 0], [0.135, 0.016, 0.088], 0.008).boite([0.125, 0, 0], [0.13, 0.016, 0.088], 0.008); g.en(M.acier); for (const x of [-0.265, -0.055, 0.025, 0.225]) for (const z of [-0.06, 0.06]) g.vis([x, 0.016, z], 0.010); });
    g.en(M.danger).boite([0, -0.155, 0.4545], [0.48, 0.020, 0.006], 0.003); g.en(M.acier); for (const x of [-0.48, -0.25, 0.25, 0.47]) g.vis([x, -0.07, 0.453], 0.013, 'z'); g.en(M.canon).boite([-0.33, 0.02, 0.458], [0.10, 0.035, 0.008], 0.005); for (let k = 0; k < 5; k++) g.en(M.noir).boite([-0.40 + k * 0.035, 0.02, 0.466], [0.008, 0.026, 0.003], 0.002); });
  // glacis avant, coffre arrière, écoutille, crochets
  g.dans([0.375, 0.128, 0], [0, 0, -0.655], () => { g.en(M.blindage).boite([-0.02, 0.012, 0], [0.20, 0.014, 0.30], 0.008); g.en(M.acier); for (const x of [-0.19, 0.15]) for (const z of [-0.25, 0.25]) g.vis([x, 0.026, z], 0.011); });
  g.en(M.nuit).boite([-0.60, -0.04, 0], [0.062, 0.13, 0.33], 0.02); for (let k = 0; k < 6; k++) g.en(M.canon).boite([-0.664, -0.04, -0.25 + k * 0.1], [0.006, 0.10, 0.018], 0.004);
  g.en(M.blindage).cyl([-0.02, 0.272, -0.155], 0.105, 0.014); g.en(M.acier).cyl([-0.02, 0.29, -0.155], 0.035, 0.008).couronne([-0.02, 0.284, -0.155], 0.082, 6, 0.008); g.en(M.canon).boite([0.05, 0.264, 0.15], [0.12, 0.008, 0.088], 0.005); for (const [x, z] of BOL) g.en(M.usine).cyl([x, 0.262, z], 0.040, 0.004);
  // mantelet : barillet blindé et ses deux embrasures
  g.en(M.blindage).cyl([0.55, 0, 0], 0.185, 0.285, { axe: 'z', seg: 40, ch: 0.02 }); g.en(M.acier).cyl([0.55, 0, 0], 0.075, 0.32, { axe: 'z' }).couronne([0.55, 0, 0.285], 0.135, 8, 0.012, 'z', 1).couronne([0.55, 0, -0.285], 0.135, 8, 0.012, 'z', -1); g.en(M.canon).cyl([0.55, 0, 0], 0.19, 0.02, { axe: 'z', seg: 40 });
  // éjection des douilles, antenne, sceau de cire
  g.en(M.noir).boite([0.1, 0.02, 0.455], [0.075, 0.034, 0.004], 0.002); g.en(M.acier).boite([0.1, 0.062, 0.462], [0.09, 0.008, 0.014], 0.004).boite([0.1, -0.022, 0.462], [0.09, 0.008, 0.014], 0.004).boite([0.016, 0.02, 0.462], [0.008, 0.045, 0.014], 0.004).boite([0.184, 0.02, 0.462], [0.008, 0.045, 0.014], 0.004);
  g.en(M.acier).cyl([-0.42, 0.18, -0.30], 0.026, 0.05).en(M.poli).cyl([-0.42, 0.36, -0.30], 0.009, 0.15).cyl([-0.42, 0.515, -0.30], 0.014, 0.012); g.en(M.canon).boite([-0.5, 0.095, 0.37], [0.04, 0.02, 0.04], 0.01);
  g.en(M.cire).cyl([0.36, 0.0, 0.460], 0.044, 0.008, { axe: 'z', seg: 20, ch: 0.005 }).bague([0.36, 0.0, 0.468], 0.040, 0.029, 0.004, { axe: 'z', seg: 20, ch: 0.002 });
}
const module = (g) => { g.marque(25).en(M.canon).boite([0, 0, 0], [0.095, 0.048, 0.068], 0.014).en(M.acier).boite([-0.02, 0.0, 0.071], [0.05, 0.02, 0.004], 0.003).cyl([0.1, 0, 0], 0.043, 0.014, { axe: 'x' }).en(M.verre).cyl([0.112, 0, 0], 0.034, 0.008, { axe: 'x' }).en(M.cyan).boite([-0.03, 0.050, 0], [0.048, 0.003, 0.040], 0.002).tore([0.118, 0, 0], 0.031, 0.004, { axe: 'x', seg: 20, n: 5 }); };
const culasse = (g) => { g.marque(26).en(M.canon).boite([0.025, 0, 0], [0.122, 0.088, 0.198], 0.022).en(M.acier).boite([0.025, 0.09, 0], [0.09, 0.006, 0.15], 0.004); for (const x of [-0.045, 0.095]) for (const z of [-0.12, 0.12]) g.vis([x, 0.096, z], 0.011); g.miroir('z', () => g.en(M.usine).cyl([0.15, 0, 0.11], 0.078, 0.02, { axe: 'x', seg: 28 })); };
const tube = (g, z) => { g.marque(27).en(M.usine).cyl([0.63, 0, z], 0.044, 0.55, { axe: 'x', seg: 24 }); g.en(M.canon).cyl([0.425, 0, z], 0.062, 0.18, { axe: 'x', seg: 24 }); for (let k = 0; k < 6; k++) g.en(M.acier).cyl([0.275 + k * 0.06, 0, z], 0.069, 0.010, { axe: 'x', seg: 24, ch: 0.004 }); g.en(M.canon).cyl([1.145, 0, z], 0.066, 0.075, { axe: 'x', seg: 24 }); g.en(M.noir).cyl([1.2215, 0, z], 0.036, 0.002, { axe: 'x', seg: 18, ch: 0.0005 }); for (const x of [1.105, 1.145, 1.185]) { g.en(M.noir).boite([x, 0.062, z], [0.011, 0.006, 0.034], 0.002).boite([x, 0, z + 0.062], [0.011, 0.034, 0.006], 0.002).boite([x, 0, z - 0.062], [0.011, 0.034, 0.006], 0.002); } };
const canon = (g) => { culasse(g); tube(g, 0.11); tube(g, -0.11); };
const vis = (g) => g.marque(28).en(M.laiton).vis([0, 0.004, 0], 0.026).en(M.acier).cyl([0, -0.03, 0], 0.013, 0.034);
const douille = (g) => g.en(M.laiton).tour([-0.055, 0, 0], [[0, 0], [0.021, 0], [0.021, 0.008], [0.017, 0.012], [0.019, 0.02], [0.019, 0.085], [0.012, 0.1], [0.012, 0.115], [0, 0.115]], { axe: 'x', seg: 14, ch: 0 });

function chariot(g) {
  g.marque(29).en(M.nuit).boite([0, 0.185, 0], [1.93, 0.125, 0.83], 0.03); g.en(M.acier).boite([0, 0.318, 0], [1.96, 0.018, 0.86], 0.008); g.en(M.canon).boite([0, 0.055, 0], [1.72, 0.03, 0.62], 0.01);
  g.miroir('z', () => { // flancs : jupe découpée, filet de lumière, bogies visibles, pare-chocs
    for (const x of [-1.24, 0, 1.24]) { g.en(M.canon).boite([x, 0.20, 0.838], [0.56, 0.072, 0.012], 0.008); g.en(M.acier); for (const u of [-0.51, 0.51]) g.vis([x + u, 0.20, 0.848], 0.014, 'z'); g.en(M.cyan).boite([x, 0.118, 0.836], [0.52, 0.007, 0.008], 0.003); }
    for (const x of [-1.35, -0.45, 0.45, 1.35]) { g.en(M.poli).cyl([x, 0.075, 0.5], 0.074, 0.045, { axe: 'z', seg: 24 }); g.en(M.canon).boite([x, 0.09, 0.565], [0.09, 0.05, 0.016], 0.01); }
    for (const s of [-1, 1]) { g.en(M.danger).boite([s * 1.88, 0.20, 0.80], [0.085, 0.10, 0.075], 0.02); g.en(M.ambre).boite([s * 0.86, 0.40, 0.5], [0.085, 0.065, 0.085], 0.018).boite([s * 0.76, 0.455, 0.445], [0.06, 0.018, 0.05], 0.008); g.en(M.acier).vis([s * 0.90, 0.465, 0.53], 0.02); }
    g.en(M.acier).boite([1.4, 0.535, 0.58], [0.29, 0.055, 0.018], 0.008).boite([1.16, 0.44, 0.58], [0.03, 0.10, 0.018], 0.006).boite([1.64, 0.44, 0.58], [0.03, 0.10, 0.018], 0.006); for (const s of [-1, 1]) g.en(M.ambre).boite([1.4 + s * 0.24, 0.475, 0.34], [0.068, 0.025, 0.068], 0.01);
  });
  for (const s of [-1, 1]) { g.en(M.canon).boite([s * 1.945, 0.19, 0], [0.02, 0.09, 0.55], 0.01); g.en(M.neon).boite([s * 1.967, 0.215, 0.38], [0.004, 0.012, 0.08], 0.003).boite([s * 1.967, 0.215, -0.38], [0.004, 0.012, 0.08], 0.003); }
  g.en(M.canon).boite([1.4, 0.395, 0], [0.35, 0.055, 0.55], 0.018); for (const x of [-1.25, -1.55]) g.en(M.grille).boite([x, 0.338, 0], [0.12, 0.006, 0.6], 0.003); g.en(M.canon).boite([-1.42, 0.40, -0.55], [0.3, 0.065, 0.16], 0.015).en(M.vert).boite([-1.25, 0.42, -0.387], [0.02, 0.01, 0.004], 0.002).en(M.cyan).boite([-1.35, 0.42, -0.387], [0.06, 0.01, 0.004], 0.002);
  // bac à douilles, ouvert
  g.en(M.canon).boite([0.9, 0.342, 0.75], [0.59, 0.006, 0.085], 0.003); g.en(M.acier).boite([0.9, 0.37, 0.663], [0.605, 0.035, 0.008], 0.004).boite([0.9, 0.37, 0.842], [0.605, 0.035, 0.008], 0.004).boite([0.30, 0.37, 0.752], [0.008, 0.035, 0.09], 0.004).boite([1.50, 0.37, 0.752], [0.008, 0.035, 0.09], 0.004);
  base(g);
}

export function constructeur() {
  const F = new Forge(), G = new Forge(); let np = 1; const noms = {}, P = (n) => (noms[n] ??= np++);
  mur(F, -2.9, { neonY: 2.35, graine: 3, travees: 'dabcaebbda', ouvertures: [[-3.2, 0.40, 0.72, 1.32], [3.2, 0.40, 0.72, 1.32]] }); coulee(F, [2.00, 1.38, -2.90], 0.27, M.blindage);
  mobilier(F, 'gaz', -5.1, -2.5); mobilier(F, 'caisses', -7.2, -2.35, 0.1); mobilier(F, 'servante', 0.15, -2.5);
  const bras = BASES.map((b, k) => brasRobot(F, G, P, 'R' + k, b, k === 3 ? { L1: 1.7, L2: 1.6 } : {}));
  // outils : trois ventouses, une visseuse
  for (const k of [0, 1, 3]) { G.sur(P('outil' + k)).en(M.canon).boite([0, -0.128, 0], [0.16, 0.018, 0.115], 0.01).en(M.ambre).boite([0, -0.106, 0], [0.07, 0.012, 0.05], 0.006).en(M.cyan).boite([0, -0.128, 0.116], [0.05, 0.006, 0.002], 0.001); for (const x of [-0.1, 0.1]) for (const z of [-0.07, 0.07]) G.en(M.noir).cyl([x, -0.158, z], 0.026, 0.012, { r2: 0.016 }).en(M.poli).cyl([x, -0.145, z], 0.010, 0.012); }
  G.sur(P('outil2')).en(M.ambre).cyl([0, -0.155, 0], 0.058, 0.045).en(M.canon).cyl([0, -0.205, 0], 0.044, 0.02).en(M.cyan).bague([0, -0.108, 0], 0.066, 0.05, 0.006); G.sur(P('embout')).en(M.usine).cyl([0, -0.24, 0], 0.026, 0.025, { seg: 6 }).en(M.poli).cyl([0, -0.278, 0], 0.028, 0.022, { seg: 6 });

  // ── portique : deux piliers, la poutre, le scanner, le palan télescopique
  F.sur(0); for (const s of [-1, 1]) F.dans([s * 3.9, 0, -1.4], () => { F.en(M.acier).boite([0, 0.04, 0], [0.34, 0.04, 0.34], 0.015); for (const x of [-0.26, 0.26]) for (const z of [-0.26, 0.26]) F.vis([x, 0.08, z], 0.03); F.en(M.canon).boite([0, 0.2, 0], [0.25, 0.14, 0.25], 0.03); F.en(M.nuit).boite([0, 1.7, 0], [0.165, 1.40, 0.165], 0.03); F.en(M.canon).boite([0, 1.75, 0.168], [0.07, 1.15, 0.006], 0.004); F.en(M.neon).boite([0, 1.95, 0.176], [0.007, 0.62, 0.005], 0.003); for (const y of [0.55, 2.95]) F.en(M.acier).boite([0, y, 0], [0.18, 0.03, 0.18], 0.01);
    F.en(M.nuit).dans([-s * 0.3, 2.93, 0], () => F.profil([[-0.15 * s, -0.42], [0.42 * -s, 0.15], [-0.15 * s, 0.15]].map(([x, y]) => [x + 0.28 * s, y]), 0.05, 0.012)); });
  F.en(M.nuit).boite([0, 3.27, -1.4], [4.12, 0.18, 0.18], 0.035); F.en(M.ambre).boite([0, 3.458, -1.4], [4.0, 0.012, 0.13], 0.006); F.en(M.acier).boite([0, 3.27, -1.212], [3.9, 0.05, 0.01], 0.006); for (const s of [-1, 1]) F.en(M.danger).boite([s * 4.1, 3.27, -1.4], [0.05, 0.185, 0.185], 0.012);
  F.en(M.canon).boite([0, 3.02, -1.2], [0.10, 0.06, 0.08], 0.02).en(M.ambre).boite([0, 3.075, -1.2], [0.13, 0.02, 0.1], 0.01).en(M.verre).cyl([0, 2.955, -1.15], 0.045, 0.018).en(M.cyan).bague([0, 2.955, -1.15], 0.056, 0.046, 0.012);
  F.en(M.nuit).boite([0, 3.62, -0.52], [0.10, 0.11, 0.84], 0.025); F.en(M.poli).boite([-0.11, 3.56, -0.52], [0.012, 0.018, 0.82], 0.005).boite([0.11, 3.56, -0.52], [0.012, 0.018, 0.82], 0.005); F.en(M.danger).boite([0, 3.62, 0.335], [0.105, 0.115, 0.018], 0.01);
  G.sur(P('palan')).en(M.ambre).boite([0, 3.43, 0], [0.21, 0.075, 0.19], 0.03).en(M.canon).cyl([0.25, 3.43, 0], 0.07, 0.07, { axe: 'x' }).en(M.nuit).boite([0, 3.0, 0], [0.118, 0.35, 0.118], 0.018).en(M.neon).boite([0, 3.0, 0.121], [0.010, 0.27, 0.004], 0.003);
  G.sur(P('mat2')).en(M.poli).boite([0, 0, 0], [0.098, 0.35, 0.098], 0.012).en(M.acier).boite([0, -0.33, 0], [0.108, 0.02, 0.108], 0.006); G.sur(P('mat3')).en(M.acier).boite([0, 0, 0], [0.078, 0.35, 0.078], 0.01).boite([0, -0.33, 0], [0.088, 0.02, 0.088], 0.006);
  G.sur(P('mat4')).en(M.poli).boite([0, 0.35, 0], [0.058, 0.35, 0.058], 0.01).en(M.ambre).boite([0, 0.02, 0], [0.165, 0.03, 0.215], 0.014).en(M.cyan).boite([0, 0.02, 0.217], [0.09, 0.007, 0.003], 0.002); for (const z of [-0.12, 0.12]) G.en(M.noir).cyl([-0.02, -0.035, z], 0.058, 0.024, { r2: 0.036 }).en(M.poli).cyl([-0.02, -0.008, z], 0.022, 0.012);

  // ── tunnel de tir, dans l'axe du tir, porté par quatre mâts rigides
  F.dans([4.6, 2.076, 0], [0, 0, 0.22], () => {
    F.en(M.nuit).boite([1.85, 0.265, 0], [1.78, 0.045, 0.45], 0.02).boite([1.85, -0.265, 0], [1.78, 0.045, 0.45], 0.02).boite([1.85, 0, 0.385], [1.78, 0.225, 0.07], 0.02).boite([1.85, 0, -0.385], [1.78, 0.225, 0.07], 0.02); F.en(M.noir).boite([3.55, 0, 0], [0.03, 0.22, 0.32], 0.004); F.en(M.canon).boite([1.7, -0.214, 0], [1.6, 0.006, 0.30], 0.003);
    for (const x of [0.55, 1.35, 2.15, 2.95]) { F.en(M.acier).boite([x, 0.318, 0], [0.045, 0.014, 0.47], 0.006).boite([x, 0, 0.462], [0.045, 0.31, 0.014], 0.006); for (const y of [-0.22, 0.22]) F.vis([x, y, 0.476], 0.018, 'z'); for (const z of [-0.36, 0.36]) F.vis([x, 0.332, z], 0.018); }
    for (const x of [0.95, 1.75]) { F.en(M.canon).boite([x, 0, 0.458], [0.27, 0.16, 0.008], 0.005); F.en(M.ouies).boite([x, 0, 0.468], [0.22, 0.12, 0.004], 0.002); } F.en(M.neon).boite([1.9, 0.262, 0.458], [1.3, 0.008, 0.006], 0.003);
    F.en(M.danger).boite([0.03, 0.285, 0], [0.05, 0.075, 0.51], 0.014).boite([0.03, -0.285, 0], [0.05, 0.075, 0.51], 0.014).boite([0.03, 0, 0.405], [0.05, 0.22, 0.105], 0.014).boite([0.03, 0, -0.405], [0.05, 0.22, 0.105], 0.014);
  });
  for (const x of [5.3, 7.1]) for (const z of [-0.36, 0.36]) { F.en(M.acier).cyl([x, 4.6, z], 0.036, 2.1 - (x - 5.3) * 0.11); F.en(M.canon).cyl([x, 2.56 + (x - 5.3) * 0.224, z], 0.06, 0.04); }
  F.en(M.canon).cyl([4.6, 2.43, 0], 0.07, 0.02); G.sur(P('gyro')).en(M.orange).cyl([0, 0, 0], 0.05, 0.045, { ch: 0.02 }); G.sur(P('braise')).en(M.four).dans([4.6, 2.076, 0], [0, 0, 0.22], () => G.boite([3.45, 0, 0], [0.02, 0.19, 0.27], 0.01).boite([2.2, -0.205, 0], [1.2, 0.003, 0.24], 0.001));

  // ── approvisionnement : par deux passages ouverts dans le mur, et par la droite
  rouleaux(F, { axe: 'z', a: -4.3, b: -0.92, c: -3.2, y: 0.84, hw: 0.34, pas: 0.15, pieds: 1.35 }); rouleaux(F, { axe: 'z', a: -4.3, b: -0.99, c: 3.2, y: 0.84, hw: 0.29, pas: 0.15, pieds: 1.35 }); rouleaux(F, { a: 3.28, b: 9.2, c: 2.4, y: 0.88, hw: 0.22, pas: 0.15, butee: -1, pieds: 1.5 });
  for (let c = 1; c < 6; c++) { G.sur(P('rN' + c)); noyau(G); G.sur(P('rN' + c + 'l')); feuNoyau(G); }
  for (let c = 1; c < 3; c++) { G.sur(P('rC' + c)); canon(G); } for (let c = 1; c < 10; c++) { G.sur(P('rO' + c)); module(G); }

  // ── les chariots et ce qui se monte dessus
  for (const j of [0, 1]) { G.sur(P('chariot' + j)); chariot(G); G.sur(P('tete' + j)); tete(G); }
  for (const n of ['noyauP', 'noyauT', 'noyauF']) { G.sur(P(n)); noyau(G); G.sur(P(n + 'l')); feuNoyau(G); }
  G.sur(P('culasse')); culasse(G); for (const k of [0, 1]) { G.sur(P('tube' + k)); tube(G, k ? 0.11 : -0.11); } for (const n of ['canonT', 'canonF']) { G.sur(P(n)); canon(G); }
  for (const n of ['viseeP', 'viseeT', 'viseeF']) { G.sur(P(n)); module(G); } for (let i = 0; i < 8; i++) { G.sur(P('vis' + i)); vis(G); }
  for (const j of [0, 1]) { G.sur(P('ambre' + j)).en(M.orange).cyl([-0.5, 0.135, 0.37], 0.026, 0.022, { ch: 0.01 }); for (const k of [0, 1]) G.sur(P('ruban' + j + k)).en(M.parchemin).dans([0, 0, 0], () => G.profil([[-0.024, 0], [-0.024, -0.2 - 0.03 * k], [0, -0.182 - 0.03 * k], [0.024, -0.2 - 0.03 * k], [0.024, 0]], 0.0025, 0.0015)); }
  G.sur(P('pret')).en(M.vert).cyl([-0.5, 0.135, 0.37], 0.026, 0.022, { ch: 0.01 }); for (let i = 0; i < 6; i++) { G.sur(P('douille' + i)); douille(G); }

  const sol = peindreSol({ rect: [-10, -3, 20, 7.4], zones: [[-3.72, -2.86, 1.04, 2.0], [2.68, -2.86, 1.04, 2.0], [-1.0, -2.45, 2.0, 1.2]], rails: [[-10, 10, -0.5], [-10, 10, 0.5]], caniveaux: [[-10, 1.32, 11.4, 0.16]] });
  const CYAN = [0.45, 0.85, 1], FEU = [1, 0.66, 0.32], OR = [1, 0.74, 0.36], ROUGE = [1, 0.07, 0.04], H22 = 0.22;

  function pose(s, E) {
    const X = Xf(s), X2 = s < 3 ? -12 : -12 + (12 + XW) * (1 - (1 - cl((s - 3) / 1.4)) ** 2), yaw = yawF(s), hausse = pitchF(s), I = (x, y, z) => mat.pos(x, y, z);
    E.met(P('chariot0'), I(X, 0, 0)).met(P('chariot1'), I(X2, 0, 0));
    // les quatre bras
    const W0 = cles(K0, s), W1 = cles(K1, s), th = cles(KT, s)[0], W2 = cles(KV, s), W3 = brasV(s), r = [bras[0](E, W0, 0), bras[1](E, W1, th), bras[2](E, W2, 0), bras[3](E, W3, 0)]; for (let k = 0; k < 4; k++) E.met(P('outil' + k), r[k].mw);
    let tour = 0; for (let i = 0; i < 4; i++) tour += serre(s, i); E.met(P('embout'), mat.mul(r[2].mw, mat.ry(-tour * 6.2832 * 3)));
    // palan
    let hz = 0, hy = 2.55; if (s >= 0.9 && s < 1.3) hy = 2.55 - 1.53 * doux(ph(s, 0.9, 1.3)); else if (s >= 1.3 && s < 2.5) hy = 1.02 + 0.79 * doux(ph(s, 1.45, 1.85)); else if (s >= 2.5 && s < 2.95) hy = 1.81 - 0.38 * doux(ph(s, 2.5, 2.85)); else if (s >= 2.95 && s < 3.8) { hy = 1.43 + 1.12 * doux(ph(s, 2.95, 3.3)); hz = -0.85 * doux(ph(s, 3.3, 3.8)); } else if (s >= 3.8) hz = -0.85 * (1 - doux(ph(s, 9.6, 10.2)));
    const yb = hy + 0.06, c4 = yb + 0.35; E.met(P('palan'), I(0, 0, hz)).met(P('mat2'), I(0, mix(3, c4, 1 / 3), hz)).met(P('mat3'), I(0, mix(3, c4, 2 / 3), hz)).met(P('mat4'), I(0, yb, hz));
    // noyaux
    const met2 = (n, m, f) => { E.met(P(n), m); E.met(P(n + 'l'), m, [f]); }; if (s >= 1.21) met2('noyauP', I(X, 0.83, 0), 0.9 + 0.5 * Math.sin((s * 10 * Math.PI) / T * 2)); if (s >= 5.95 || s < 1.21) met2('noyauT', I(W0[0], W0[1] - 0.23, W0[2]), 0.45); const fN = 0.6 * doux(ph(s, 6.1, 6.8)); if (s < 5.95) met2('noyauF', I(-3.2, 0.90, -1.2), 0.35); for (let c = 1; c < 6; c++) met2('rN' + c, I(-3.2, 0.90, -1.2 + fN - 0.6 * c), 0.35);
    // tête : sur le berceau, au palan, sur le socle
    const H = s < 1.37 ? [X + 1.4, 0.76, 0] : s < 2.9 ? [0, hy - 0.26, 0] : [X, 1.17, 0], mh = mat.mul(I(...H), mat.ry(-(s < 2.9 ? 0 : yaw))), mh2 = I(X2 + 1.4, 0.76, 0); E.met(P('tete0'), mh).met(P('tete1'), mh2);
    for (let i = 0; i < 4; i++) { const k = serre(s, i); E.met(P('vis' + i), mat.mul(mh, mat.mul(I(BOL[i][0], 0.26 + prOf(k) - 0.006, BOL[i][1]), mat.ry(-k * 6.2832 * 3)))); E.met(P('vis' + (i + 4)), mat.mul(mh2, I(BOL[i][0], 0.26 + prOf(0) - 0.006, BOL[i][1]))); }
    // rubans : pendule poussé par le chariot, la tourelle et le recul
    let a = 0; if (s > 2.9) { const dt = 1 / 120, aX = (x) => (Xf(x + dt) - 2 * Xf(x) + Xf(x - dt)) / (dt * dt), aY = (x) => (yawF(x + dt) - 2 * yawF(x) + yawF(x - dt)) / (dt * dt); let om = 0; for (let x = 2.9; x < s; x += dt) { for (const ti of TIRS) if (x >= ti && x < ti + dt) om += 2.5; om += (-32.7 * Math.sin(a) - 2.5 * om - ((aX(x) - 0.47 * aY(x)) / 0.15) * Math.cos(a)) * dt; a += om * dt; } }
    for (const j of [0, 1]) for (const k of [0, 1]) E.met(P('ruban' + j + k), mat.mul(j ? mh2 : mh, mat.mul(I(0.343 + 0.034 * k, -0.02, 0.468 - 0.006 * k), mat.rz(j ? 0 : Math.max(-1.2, Math.min(1.2, a)) * (1 + 0.25 * k)))));
    const ok = s >= 8.0; E.met(P('ambre1'), mh2, [0.25]); if (ok) E.met(P('pret'), mh, [1]); else E.met(P('ambre0'), mh, [Math.floor(s * 3 * 11 / T) % 2 ? 1 : 0.2]);
    // double canon : tenu, puis monté ; chaque tube recule pour lui-même
    const fl = [0, 0], rc = [0, 0]; let impact = 0; TIRS.forEach((ti, i) => { const d = s - ti, b = i % 2 ? 0 : 1; if (d < 0) return; if (d < 0.08) fl[b] = Math.max(fl[b], 1 - d / 0.08); rc[b] = Math.max(rc[b], 0.13 * (d < 0.035 ? d / 0.035 : Math.exp(-(d - 0.035) * 10))); const di = d - 0.05; if (di >= 0 && di < 0.3) impact = Math.max(impact, 1 - di / 0.3); });
    const mc = mat.mul(mh, mat.mul(I(0.55, 0, 0), mat.mul(mat.rz(hausse), I(0.23, 0, 0)))); if (s >= 3.85) { E.met(P('culasse'), mc); for (const k of [0, 1]) E.met(P('tube' + k), mat.mul(mc, I(-rc[k], 0, 0))); }
    if (s >= 5.15 || s < 3.85) E.met(P('canonT'), mat.mul(I(W1[0] - Math.cos(th) * 0.025, W1[1] - 0.26, W1[2] - Math.sin(th) * 0.025), mat.ry(-th))); if (s < 5.15) E.met(P('canonF'), mat.mul(I(3.2, 0.93, -1.2), mat.ry(Math.PI / 2))); const fC = 1.45 * doux(ph(s, 5.3, 6.1)); for (let c = 1; c < 3; c++) E.met(P('rC' + c), mat.mul(I(3.2, 0.93, -1.2 + fC - 1.45 * c), mat.ry(Math.PI / 2)));
    // visée
    if (s >= 3.57) E.met(P('viseeP'), mat.mul(mh, I(0.05, 0.315, 0.15))); if (s >= 4.97 || s < 3.57) E.met(P('viseeT'), I(W3[0], W3[1] - 0.22, W3[2])); if (s < 4.97) E.met(P('viseeF'), I(3.45, 0.93, 2.4)); const fO = 0.6 * doux(ph(s, 5.1, 5.7)); for (let c = 1; c < 10; c++) E.met(P('rO' + c), I(3.45 + 0.6 * c - fO, 0.93, 2.4));
    // douilles : éjectées par le flanc, rebondissent, s'arrêtent dans le bac
    TIRS.forEach((ti, i) => { const d = s - ti; if (d < 0) return; const p = [0.1, 1.19, 0.47], v = [0.5 + 0.5 * fr(i * 0.618), 0.85 + 0.2 * fr(i * 0.37), 0.42], w = 14 + 6 * fr(i * 0.29), phi = 0.4 + 2.6 * fr(i * 0.71); let tt = 0, an = 0, repos = false;
      while (tt < Math.min(d, 2.5)) { const st = Math.min(1 / 240, d - tt); tt += st; if (!repos) { v[1] -= 4.9 * st; an += w * st; } else { const k = Math.exp(-6 * st); v[0] *= k; v[2] *= k; if (Math.hypot(v[0], v[2]) < 0.02) break; } for (let k = 0; k < 3; k++) p[k] += v[k] * st;
        if (p[1] < 0.41) { if (p[2] > 0.815) { p[2] = 0.815; v[2] *= -0.35; } if (p[2] < 0.69) { p[2] = 0.69; v[2] *= -0.35; } if (p[0] > 1.43) { p[0] = 1.43; v[0] *= -0.35; } } if (p[1] < 0.369) { p[1] = 0.369; if (Math.abs(v[1]) < 0.3) { v[1] = 0; repos = true; } else { v[1] *= -0.32; v[0] *= 0.6; v[2] *= 0.6; } } }
      const x = v3.nrm(repos ? [Math.cos(phi), 0, 0.25 * Math.sin(phi)] : [Math.cos(an), Math.sin(an) * 0.8, 0.35]), z = v3.nrm(v3.cross(x, [0, 1, 0.01])); E.met(P('douille' + i), mat.base(x, v3.cross(z, x), z, [X + p[0], p[1], p[2]])); });

    // ── lumières
    const cy = Math.cos(yaw), sy = Math.sin(yaw), dir = [Math.cos(hausse) * cy, Math.sin(hausse), Math.cos(hausse) * sy], bouche = (z, l = 1.46) => mat.pt(mc, [l - 0.23, 0, z]);
    if (s > 1.1 && s < 1.36) { const f = 1 - Math.abs(s - 1.21) / 0.14; if (f > 0) { E.halo([XA, 0.95, 0], 0.55, CYAN, 0.8 * f); E.lampe([XA, 1.05, 0], 1.6, CYAN, 1.6 * f); } }
    if (s >= 1.21) E.lampe([X, 0.98, 0], 0.9, CYAN, s < 2.7 ? 0.5 : 0.12); if (s > 3.48 && s < 3.66) E.halo([0.05, 1.5, 0.15], 0.3, CYAN, 0.8 * (1 - Math.abs(s - 3.57) / 0.09)); if (s > 3.68 && s < 3.95) { const f = 1 - Math.abs(s - 3.8) / 0.15; if (f > 0) { E.halo([OI[0] - 0.05, 1.17, 0.1], 0.3, FEU, 1.1 * f); E.lampe([OI[0], 1.4, 0.4], 1.8, FEU, 1.6 * f); } }
    for (let i = 0; i < 4; i++) { const k = serre(s, i); if (k > 0 && k < 1) { E.halo([BOL[i][0], 1.45, BOL[i][1]], 0.12, FEU, 1.6); E.lampe([BOL[i][0], 1.62, BOL[i][1]], 0.9, FEU, 0.7); } }
    // balayage du scanner
    if (s >= 5.3 && s < 5.72) { const u = (s - 5.3) / 0.42, xb = -0.7 + 2.9 * doux(u), f = Math.sin(Math.PI * u) ** 0.4; E.balai = [xb, f]; for (let k = -6; k <= 6; k++) E.trait([0, 2.93, -1.15], [xb, 1.25 - 0.03 * Math.abs(k), k * 0.085], 0.035, CYAN, 0.16 * f, 2); E.halo([0, 2.93, -1.15], 0.22, CYAN, 1.4 * f); E.lampe([xb, 1.7, 0.1], 1.1, CYAN, 0.8 * f); }
    if (s >= 6.8 && s < 8.0) { const o = bouche(0, 1.5), f = Math.min(1, (s - 6.8) * 12, (8 - s) * 12); E.trait(o, v3.add(o, v3.mul(dir, 6.0)), 0.016, ROUGE, 2.6 * f); E.trait(o, v3.add(o, v3.mul(dir, 6.0)), 0.06, ROUGE, 0.16 * f); E.halo(o, 0.16, ROUGE, 1.2 * f); }
    const by = s >= 5.7 && s < 8.1 ? Math.min(1, (s - 5.7) * 6, (8.1 - s) * 6) : 0, tb = 0.5 + 0.5 * Math.sin(s * 2 * Math.PI * 1.6); E.met(P('gyro'), I(4.6, 2.49, 0), [0.06 + by * (0.25 + 1.3 * tb ** 4)]); E.halo([4.6, 2.5, 0.02], 0.34, [1, 0.6, 0.15], by * (0.15 + 0.75 * tb ** 4)); E.lampe([4.45, 2.75, 0.4], 1.8, [1, 0.55, 0.12], by * 1.3 * tb ** 4);
    // rafale : flammes, traçantes, impact au fond du tunnel
    const feu = Math.max(fl[0], fl[1]); for (const b of [0, 1]) if (fl[b] > 0.01) { const m = mat.pt(mc, [1.225 - rc[b], 0, b ? 0.11 : -0.11]), k = fl[b]; E.trait(m, v3.add(m, v3.mul(dir, 0.75 * k + 0.12)), 0.13 * k + 0.03, FEU, 9 * k, 3); E.trait(m, v3.add(m, v3.mul(dir, 0.42 * k + 0.1)), 0.055 * k + 0.02, [1, 0.92, 0.75], 16 * k, 3); E.halo(m, 0.55 * k + 0.1, FEU, 1.0 * k, 1); E.halo(m, 0.13, [1, 0.9, 0.7], 4 * k); }
    if (feu > 0.01) E.lampe(v3.add(bouche(0, 1.7), [0, 0.15, 0.35]), 5.2, FEU, 13 * feu); TIRS.forEach((ti, i) => { const d = s - ti; if (d < 0 || d > 0.09) return; const m = bouche(i % 2 ? -0.11 : 0.11), k = d / 0.09; E.trait(v3.add(m, v3.mul(dir, 3.4 * Math.max(0, k - 0.3))), v3.add(m, v3.mul(dir, 3.4 * k)), 0.022, FEU, 7); });
    if (impact > 0) { E.met(P('braise'), I(0, 0, 0), [1.4 * impact * impact]); E.halo([4.9, 2.14, 0.0], 0.7, [1, 0.5, 0.18], 0.8 * impact); E.lampe([4.45, 2.0, 0.1], 2.0, FEU, 2.6 * impact); }
    if (ok) E.halo(mat.pt(mh, [-0.5, 0.15, 0.40]), 0.24, [0.3, 1, 0.5], 0.8);
    // lumière dorée
    if (s >= 8.05 && s < 8.85) { const f = Math.sin((Math.PI * (s - 8.05)) / 0.8); E.lampe([X + 0.2, 2.6, 0.7], 3.6, OR, 32 * f); E.trait([X, 0.9, 0.1], [X, 4.6, 0.1], 0.85, OR, 0.30 * f, 3); E.halo([X, 1.45, 0.2], 1.0, OR, 0.20 * f); }
    if (s > 6.9 && s < 8.6) E.chaleur(bouche(0, 1.45), 0.35, 0.8 * Math.min(1, (s - 6.9) * 5) * (1 - ph(s, 7.7, 8.6)));
  }

  const appui = (x, z) => (Math.abs(z) < 0.86 && Math.abs(x) < 1.96 ? 0.34 : 0), mz = (i) => [0.55 + 1.45 * Math.cos(H22), 1.17 + 1.45 * Math.sin(H22), i % 2 ? -0.11 : 0.11], dz = [Math.cos(H22), Math.sin(H22), 0];
  const jets = [{ t0: 3.71, t1: 3.88, n: 260, vie: 0.7, taille: 0.8, force: 1, o: (t, R) => [0.74, 1.12 + 0.14 * R(), (R() - 0.3) * 0.36], v: (t, R) => [(R() - 0.35) * 1.4, 0.4 + 1.7 * R(), 0.3 + 1.6 * R()] },
    ...BOL.map(([x, z], i) => ({ t0: 4.07 + i * 0.36, t1: 4.26 + i * 0.36, n: 70, vie: 0.5, taille: 0.65, force: 0.8, o: () => [x, 1.45, z], v: (t, R) => [(R() - 0.5) * 1.6, 0.4 + 1.3 * R(), (R() - 0.3) * 1.6] })),
    ...TIRS.map((ti, i) => ({ t0: ti, t1: ti + 0.03, n: 130, vie: 0.42, taille: 0.9, force: 1.2, trainee: 0.03, o: () => mz(i), v: (t, R) => { const v = 3 + 6 * R(); return dz.map((d, k) => d * v + (R() - 0.5) * (k ? 2.6 : 1)); } })),
    { t0: 7.05, t1: 7.72, n: 160, vie: 0.8, taille: 0.8, force: 0.8, o: (t, R) => [4.62, 1.90 + 0.05 * R(), (R() - 0.5) * 0.5], v: (t, R) => [-(0.6 + 1.8 * R()), 0.2 + R(), (R() - 0.35) * 1.2] }];
  const bouffees = [...TIRS.map((ti, i) => ({ t0: ti, t1: ti + 0.04, n: 7, o: () => mz(i), v: (t, R) => [1.4 * R() + 0.3, 0.3 + 0.3 * R(), (R() - 0.4) * 0.8], vie: 2.2, r0: 0.05, r1: 0.44, monte: 0.26, frein: 2.6, col: [0.56, 0.57, 0.60], a: 0.10 })),
    { t0: 7.1, t1: 8.0, n: 22, o: (t, R) => [4.62, 2.18 + 0.08 * R(), (R() - 0.5) * 0.45], v: (t, R) => [-0.35 * R(), 0.2, 0.1], vie: 2.2, r0: 0.06, r1: 0.45, monte: 0.32, frein: 1.8, col: [0.55, 0.53, 0.52], a: 0.06 }];
  return {
    T, cible: [0.03, 1.0, -0.09], ech: 0.011, fixe: F.fini(), mobile: G.fini(), sol, neon: [2.344, -2.8], cle: { dir: [-0.40, 0.86, 0.48], col: [3.7, 3.85, 4.1] }, boite: [-8.8, 8.8, 4.0, -4.0, 3.4], teinte: [0.020, 0.030, 0.044], expo: 1.0, brume: [0.034, 0.0022],
    flaques: new Float32Array([-0.1, 0.0, 3.0, 1.05, -5.2, 0.1, 2.9, 0.75, 3.1, -1.3, 2.2, 0.8, 4.2, 2.1, 2.8, 0.75, -3.2, -1.7, 2.0, 0.6, 0.13, 0, 0, 0]),
    etincelles: etincelles(T, jets, appui), fumees: fumees(T, bouffees), pose, np,
  };
}
