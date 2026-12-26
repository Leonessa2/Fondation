// Labo : la salle d'autopsie de l'Essaim. Les carcasses arrivent du front sur des plateaux d'acier ; une arche les lit en coupe, un bras les
// ouvre au laser, un autre prélève leur essence et la verse au carrousel d'analyse ; puis le four les réduit en cendres. Trois bêtes, une par
// pas de 12 s : cycle de 36 s. Les bêtes sont celles du replay (D1726), voir outils/carcasses.mjs.
import { Forge, mat, v3 } from './forge.js';
import { brasRobot, mobilier, mur, peindreSol, pupitre, rouleaux } from './hall.js';
import { cles, clesPolaires, etincelles, fumees, hasard, ph, souple } from './gestes.js';
import { coulee } from './embleme.js';
import { CARCASSES } from './carcasses.js';
import { deplier } from './plis.js';
import { M } from './matieres.js';

const P = 12, T = 3 * P, TAU = 2 * Math.PI, PAS = 2.6, X0 = -4.85, Z = -0.35, YT = 0.70; // un pas, le cycle ; écart des postes, premier poste, axe et dessus de la ligne
const XA = X0 + 2 * PAS, XF = X0 + 3 * PAS, YB = YT + 0.115; // poste d'analyse, four, fond du plateau où repose la bête
const BETES = [['gru', 1.00, 0.10, 0], ['cra', 1.00, 3.05, 1], ['ail', 0.79, 1.62, 2]]; // nom, échelle, tour, essence
const ESSENCE = [[0.62, 0.16, 1.0], [0.42, 1.0, 0.10], [1.0, 0.42, 0.06]]; // violet, acide, ambre
const LG = 1.03, BAS = 0.60, HAUT = 2.38, ZF = 0.44, ZD = -1.30; // four : demi-longueur du foyer, bouche en façade, avant et arrière

const PEAUX = [M.bpeau, M.bchitine, M.bcorne, M.bglande, M.boeil, M.bpeau, M.baile];
const LANCES = [[-0.80, 0.52, 0], [0, 0.34, 2.2], [0.80, -0.52, 4.1]], YL = 1.29, ZL = -1.10, LC = 0.30; // lances du four : place, côté visé, départ du balayage ; hauteur, profondeur, longueur du canon
const lues = {};
/** Une bête : ses points, ses triangles, et la hauteur de son dos en un lieu. */
function bete(nom) {
  if (lues[nom]) return lues[nom]; const { S, I } = deplier(CARCASSES[nom]);
  return (lues[nom] = { S, I });
}
const repere = ([, e, a]) => mat.mul(mat.ry(a), mat.ech(e, e, e));
const dos = (k, x, z) => { const R = repere(BETES[k]); let y = 0.06; for (const [p] of bete(BETES[k][0]).S) { const q = mat.pt(R, p); if (Math.hypot(q[0] - x, q[2] - z) < 0.075 && q[1] > y) y = q[1]; } return y; };
/** Où le feu prend sur une bête : le point le plus haut de chaque case, donc toujours sur le corps, jamais sur le plateau nu. */
function foyers(k) {
  const R = repere(BETES[k]), c = {}; for (const [p] of bete(BETES[k][0]).S) { const q = mat.pt(R, p), n = Math.floor((q[0] + 1) / 0.29) + '/' + Math.floor((q[2] + 0.9) / 0.36); if (q[1] > 0.07 && (!c[n] || q[1] > c[n][1])) c[n] = q; }
  return Object.values(c).sort((a, b) => b[1] - a[1]).slice(0, 18);
}
function sculpte(G, nom) { const { S, I } = bete(nom), N = S.map(([p, n, m, e]) => { G.en(PEAUX[m] ?? M.bpeau); return G.sommet(p, n, e); }); for (let i = 0; i < I.length; i += 3) G.tri(N[I[i]], N[I[i + 1]], N[I[i + 2]]); }

function plateau(G) {
  G.en(M.acier).boite([0, 0.045, 0], [0.94, 0.030, 0.70], 0.012); for (let k = 0; k < 9; k++) G.en(M.canon).boite([-0.80 + k * 0.20, 0.078, 0], [0.010, 0.006, 0.60], 0.003);
  for (const s of [-1, 1]) { G.en(M.clair).boite([0, 0.095, s * 0.70], [0.96, 0.050, 0.026], 0.012).boite([s * 0.94, 0.095, 0], [0.026, 0.050, 0.70], 0.012); G.en(M.ambre).boite([s * 0.60, 0.095, 0.735], [0.12, 0.030, 0.012], 0.006); }
}

export function labo() {
  const F = new Forge(), G = new Forge(); let np = 1; const noms = {}, N = (n) => (noms[n] ??= np++);
  mur(F, -2.9, { neonY: 2.35, graine: 45, travees: 'cadbaecdab' });

  // ── la ligne : rouleaux d'un bout à l'autre, et le sas du front
  rouleaux(F, { a: -9.5, b: 10.5, c: Z, y: YT, hw: 0.76, pieds: 1.3 });
  for (const s of [-1, 1]) { F.sur(0).en(M.nuit).boite([-3.55, 1.25, Z + s * 1.12], [0.26, 1.25, 0.17], 0.03); F.en(M.neon).boite([-3.28, 1.25, Z + s * 1.12], [0.004, 0.75, 0.016], 0.003); }
  F.en(M.nuit).boite([-3.55, 2.62, Z], [0.32, 0.22, 1.34], 0.04); F.en(M.danger).boite([-3.55, 2.50, Z + 1.343], [0.30, 0.035, 0.005], 0.002);
  for (let k = 0; k < 6; k++) F.en(M.acier).cyl([-3.55 + (k % 2 ? 0.12 : -0.12), 2.37, Z - 0.75 + k * 0.30], 0.030, 0.045); // buses de désinfection

  // ── l'arche : un anneau ouvert en bas, porté par deux patins sur rails
  for (const s of [-1, 1]) { F.sur(0).en(M.nuit).boite([XA, 0.05, Z + s * 1.02], [1.42, 0.05, 0.13], 0.02); F.en(M.poli).boite([XA, 0.112, Z + s * 1.02], [1.38, 0.014, 0.040], 0.005); }
  { const o = { axe: 'x', seg: 56, de: 0, a: TAU }, yc = 1.00, n = 34, d0 = -0.60, d1 = Math.PI + 0.60;
    G.sur(N('arche')); for (let i = 0; i < n; i++) { const a = d0 + ((d1 - d0) * (i + 0.5)) / n; G.dans([0, yc, 0], [-a, 0, 0], () => { const l = ((d1 - d0) / n) * 0.55; G.en(i % 6 === 0 ? M.blindage : M.clair).boite([0, 0, 1.10], [0.150, 1.18 * l, 0.085], 0.012); if (i % 6 === 3) G.en(M.ambre).boite([0, 0, 1.19], [0.09, 0.9 * l, 0.012], 0.005); }); }
    for (const s of [-1, 1]) { G.en(M.nuit).boite([0, 0.24, s * 1.02], [0.20, 0.13, 0.11], 0.025); G.en(M.canon).boite([0, 0.36, s * 0.99], [0.13, 0.10, 0.075], 0.02); }
    G.sur(N('fil')); for (let i = 0; i < 28; i++) { const a = -0.42 + ((Math.PI + 0.84) * (i + 0.5)) / 28; G.dans([0, yc, 0], [-a, 0, 0], () => G.en(M.cyan).boite([0, 0, 1.010], [0.012, 0.066, 0.004], 0.002)); } void o; }

  // ── les bras : le laser à gauche, la seringue à droite
  const BL = [XA + 0.80, 0, -2.12], BS = [XA - 1.00, 0, -2.12], bL = brasRobot(F, G, N, 'l', BL), bS = brasRobot(F, G, N, 's', BS);
  G.sur(N('laser')).en(M.canon).cyl([0, -0.16, 0], 0.070, 0.045).en(M.clair).boite([0, -0.27, 0], [0.075, 0.080, 0.075], 0.018).en(M.poli).cyl([0, -0.375, 0], 0.040, 0.030, { r2: 0.060 }); G.en(M.rouge).boite([0, -0.27, 0.077], [0.010, 0.050, 0.004], 0.002);
  G.sur(N('seringue')).en(M.canon).cyl([0, -0.155, 0], 0.075, 0.040); for (let k = 0; k < 3; k++) { const a = (k / 3) * TAU + 0.5; G.en(M.acier).cyl([0.072 * Math.cos(a), -0.32, 0.072 * Math.sin(a)], 0.011, 0.14); } G.en(M.acier).cyl([0, -0.465, 0], 0.082, 0.020).en(M.canon).cyl([0, -0.505, 0], 0.045, 0.025, { r2: 0.060 }).en(M.poli).cyl([0, -0.66, 0], 0.007, 0.14, { r2: 0.014 });
  G.sur(N('dose')).en(M.liqueur).cyl([0, 0.125, 0], 0.052, 0.125, { ch: 0.004 });

  // ── le carrousel d'analyse, au pied du four
  const XC = XA - 0.10, ZC = -2.12, YC = 1.30;
  F.sur(0).en(M.nuit).boite([XC, 0.56, ZC], [0.33, 0.56, 0.30], 0.03); F.en(M.blindage).boite([XC, 1.16, ZC], [0.36, 0.035, 0.33], 0.012); F.en(M.ecran).boite([XC - 0.02, 0.86, ZC + 0.302], [0.20, 0.10, 0.005], 0.003); F.en(M.acier).cyl([XC, 1.22, ZC], 0.10, 0.05);
  G.sur(N('tour')).en(M.acier).cyl([0, 0, 0], 0.29, 0.022).en(M.poli).cyl([0, 0.20, 0], 0.045, 0.20); for (let k = 0; k < 6; k++) { const a = (k / 6) * TAU; G.en(M.canon).cyl([0.205 * Math.sin(a), 0.035, 0.205 * Math.cos(a)], 0.070, 0.022); G.en(M.poli).bague([0.205 * Math.sin(a), 0.335, 0.205 * Math.cos(a)], 0.068, 0.052, 0.010); G.en(M.acier).cyl([0.262 * Math.sin(a), 0.19, 0.262 * Math.cos(a)], 0.007, 0.15); }
  for (let k = 0; k < 6; k++) G.sur(N('fiole' + k)).en(M.liqueur).cyl([0, 0.13, 0], 0.050, 0.13, { ch: 0.004 });

  // ── le four : une gueule large en façade, une porte à guillotine de chaque côté
  F.sur(0); const zc = (ZF + ZD) / 2, zd = (ZF - ZD) / 2, L = LG + 0.20;
  F.en(M.nuit).boite([XF, 0.25, zc], [L + 0.05, 0.25, zd + 0.06], 0.035); F.en(M.nuit).boite([XF, (HAUT + 2.56) / 2, zc], [L, (2.56 - HAUT) / 2, zd], 0.03); F.en(M.nuit).boite([XF, 1.33, ZD - 0.02], [L, 1.22, 0.08], 0.02);
  F.en(M.ceram).boite([XF, 1.45, ZD + 0.10], [LG, 0.84, 0.045], 0.012); 
  // trois lances à flammes sur rotule, au fond du foyer, nourries par un gros tube
  F.en(M.canon).cyl([XF, YL + 0.20, ZL + 0.01], 0.050, LG - 0.04, { axe: 'x' });
  LANCES.forEach(([x], i) => { F.en(M.blindage).cyl([XF + x, YL, ZL - 0.02], 0.125, 0.035, { axe: 'z' }); F.en(M.acier).cyl([XF + x, YL + 0.13, ZL + 0.01], 0.030, 0.07);
    G.sur(N('lance' + i)).en(M.poli).tour([0, 0, 0], [[0.02, -0.072], [0.045, -0.060], [0.068, -0.030], [0.075, 0], [0.068, 0.030], [0.045, 0.060], [0.02, 0.072]], { axe: "z", ch: 0 }).en(M.canon).cyl([0, 0, 0.13], 0.046, 0.09, { axe: 'z' }).en(M.cuivre).bague([0, 0, 0.10], 0.056, 0.040, 0.016, { axe: 'z' }).bague([0, 0, 0.16], 0.056, 0.040, 0.016, { axe: 'z' }).en(M.acier).cyl([0, 0, 0.25], 0.046, 0.05, { axe: 'z', r2: 0.066 }); });
  for (const s of [-1, 1]) { F.en(M.nuit).boite([XF + s * (LG + 0.10), 1.44, ZF - 0.10], [0.10, 0.88, 0.10], 0.02); F.en(M.nuit).boite([XF + s * (LG + 0.10), 1.44, ZD + 0.12], [0.10, 0.88, 0.12], 0.02).boite([XF + s * (LG + 0.10), 2.12, zc], [0.10, 0.20, zd - 0.02], 0.02); F.en(M.canon).boite([XF + s * (LG + 0.08), 1.45, ZF + 0.03], [0.10, 0.94, 0.055], 0.02); for (let y = 0.66; y < 2.35; y += 0.17) F.en(M.acier).vis([XF + s * (LG + 0.08), y, ZF + 0.088], 0.018, 'z'); }
  F.en(M.canon).boite([XF, HAUT + 0.07, ZF + 0.03], [LG + 0.18, 0.09, 0.06], 0.02).boite([XF, BAS - 0.03, ZF + 0.04], [LG + 0.18, 0.055, 0.07], 0.018); F.en(M.danger).boite([XF, 0.44, ZF + 0.064], [L, 0.030, 0.005], 0.002); F.en(M.ambre).boite([XF, 2.50, zc], [L + 0.02, 0.040, zd + 0.02], 0.012);
  for (let k = -1; k <= 1; k++) F.en(M.canon).cyl([XF + k * 0.51, 1.48, ZF + 0.03], 0.018, 0.90); // barreaux
  for (const s of [-1, 1]) for (const z of [ZF - 0.14, ZD + 0.14]) F.en(M.acier).boite([XF + s * (L + 0.03), 1.75, z], [0.040, 1.25, 0.045], 0.010); for (const s of [-1, 1]) { for (const q of [-1, 1]) { F.en(M.acier).boite([XF + s * (L + 0.03), 3.02, zc + q * (zd / 2 + 0.04)], [0.055, 0.05, zd / 2 - 0.02], 0.012); F.en(M.canon).cyl([XF + s * (L + 0.03), 3.02, zc + q * 0.075], 0.070, 0.040, { axe: 'x' }); } G.sur(N('porte' + s)).en(M.clair).boite([0, 0.62, 0], [0.028, 0.62, zd - 0.17], 0.010); G.en(M.ambre).boite([s * 0.030, 0.16, 0], [0.008, 0.07, zd - 0.24], 0.004).boite([s * 0.030, 1.08, 0], [0.008, 0.07, zd - 0.24], 0.004); for (const y of [0.42, 0.62, 0.82]) G.en(M.blindage).boite([s * 0.030, y, 0], [0.010, 0.030, zd - 0.26], 0.004); G.en(M.poli).cyl([0, 1.74, 0], 0.020, 0.52); }
  F.en(M.blindage).cyl([XF + 0.35, 2.64, ZD + 0.42], 0.33, 0.08, { r2: 0.27 }); F.en(M.acier).cyl([XF + 0.35, 3.4, ZD + 0.42], 0.23, 1.15); for (const y of [3.0, 3.5]) F.en(M.canon).bague([XF + 0.35, y, ZD + 0.42], 0.26, 0.22, 0.035);
  F.en(M.canon).boite([XF - 0.62, 2.66, zc + 0.1], [0.28, 0.10, 0.34], 0.02); F.en(M.ouies).boite([XF - 0.62, 2.66, zc + 0.445], [0.24, 0.07, 0.006], 0.003);
  coulee(F, [4.12, 1.08, -2.90], 0.27, M.blindage);

  // ── plateaux, bêtes, cendres
  for (let k = 0; k < 7; k++) { G.sur(N('p' + k)).marque(3); plateau(G); }
  BETES.forEach(([nom], k) => { for (const c of 'ab') { G.sur(N(c + k)).marque(40 + k); sculpte(G, nom); } });
  for (let k = 0; k < 4; k++) { G.sur(N('cendre' + k)).marque(50).en(M.cendre); const q = hasard(97), n = 40, m = 12, f = [0, 1, 2, 3].map(() => q() * TAU), H = (r, a) => Math.max(0, 1 - r) ** 0.8 * 0.16 * (1 + 0.35 * Math.sin(3 * a + f[0]) + 0.3 * Math.sin(9 * r + 2 * a + f[1])) + 0.022 * Math.sin(17 * r + 7 * a + f[2]) * Math.sin(11 * a + f[3]) * (1 - r), A = (r, a) => { const w = r * (1 + 0.16 * Math.sin(2 * a + f[1]) + 0.09 * Math.sin(5 * a + f[2])); return [0.72 * w * Math.cos(a), H(r, a), 0.50 * w * Math.sin(a)]; }, V = [];
    for (let i = 0; i <= m; i++) for (let l = 0; l < n; l++) { const r = i / m, a = (l / n) * TAU, p = A(r, a), b = v3.sub(A(Math.min(1, r + 0.04), a), A(Math.max(0, r - 0.04), a)), c = v3.sub(A(Math.max(r, 0.05), a + 0.08), A(Math.max(r, 0.05), a - 0.08)); V.push(G.sommet(p, v3.nrm(v3.cross(c, b)), 0.4)); }
    for (let i = 0; i < m; i++) for (let l = 0; l < n; l++) { const a = i * n + l, b = i * n + ((l + 1) % n); G.quad(V[a], V[b], V[b + n], V[a + n]); }
    for (let i = 0; i < 9; i++) { const a = q() * TAU, r = 0.2 + 0.6 * q(); G.en(i % 3 ? M.cendre : M.bcorne).dans([0.62 * r * Math.cos(a), H(r, a) + 0.010, 0.42 * r * Math.sin(a)], [q() * 0.4, q() * 6, (q() - 0.5) * 0.5], () => G.cyl([0, 0, 0], 0.013 + 0.012 * q(), 0.05 + 0.07 * q(), { axe: 'x', r2: 0.006 })); } }

  pupitre(F, XA - 1.75, 1.55, 0.15); mobilier(F, 'futs', 6.4, -2.2); mobilier(F, 'gaz', -2.6, -2.35); mobilier(F, 'caisses', -6.0, -2.1);

  const FOYERS = BETES.map((_, k) => foyers(k)), DOS = BETES.map((_, k) => Array.from({ length: 17 }, (_, i) => dos(k, -0.8 + i * 0.1, 0.05))), surDos = (k, x) => { const v = Math.max(0, Math.min(15.99, (x + 0.8) * 10)), i = Math.floor(v); return DOS[k][i] + (DOS[k][i + 1] - DOS[k][i]) * (v - i); }; // où le feu prend, et le dos que suivent les lances

  // ── le geste des bras, bête par bête : la découpe suit le dos, l'aiguille y plonge
  const COUPE = [-0.42, -0.28, -0.14, 0, 0.14, 0.28], ici = (k, x) => (k === 2 ? [0.02, x * 0.9 + 0.05] : [x, 0.02]), PI = [0.02, 0.02, 0.02];
  const OUT = 0.44, AIG = 0.80, gestes = BETES.map((_, k) => {
    const C = COUPE.map((x) => { const [a, b] = ici(k, x); return [XA + a, YB + dos(k, a, b), Z + b]; }), H = PI[k], pi = [XA + H, YB + dos(k, H, 0.02), Z + 0.02], RL = [XA + 1.05, 2.50, -1.05], RS = [XA - 0.55, 2.55, -1.25], sur = (p, h) => [p[0], p[1] + h, p[2]], haut = Math.max(...C.map((c) => c[1])) + OUT + 0.14, fi = [XC, YC + 0.44 + AIG - 0.12, ZC + 0.205];
    return { C, pi, L: clesPolaires(BL, [[0, RL], [4.5, RL], [5.2, [C[5][0], haut, C[5][2]]], [6.7, [C[0][0], haut, C[0][2]]], [7.3, RL], [P, RL]]), S: clesPolaires(BS, [[0, RS], [7.15, RS], [7.95, sur(pi, AIG + 0.16)], [8.25, sur(pi, AIG - 0.10)], [9.2, sur(pi, AIG - 0.10)], [9.5, sur(pi, AIG + 0.22)], [10.3, sur(fi, 0.14)], [10.55, fi], [11.2, fi], [11.4, sur(fi, 0.14)], [P, RS]]) };
  });
  const xArche = (s) => cles([[0, [-1.18]], [2.55, [-1.18]], [3.7, [1.02]], [4.85, [-1.18]], [P, [-1.18]]], s, souple)[0];

  const sol = peindreSol({ rect: [-10, -2.9, 20, 7.2], zones: [[XF - 1.45, -1.55, 2.9, 2.55, true], [XA - 1.5, 0.55, 3.0, 0.42, true]], caniveaux: [[-9, 1.95, 18, 0.16]], traces: [[-7, 2.7, 9, 2.9, 0.16]] });
  const FROID = [0.86, 0.93, 1], CYAN = [0.22, 0.72, 1.0], FEU = [1, 0.42, 0.10], ROUGE = [1, 0.10, 0.05], fen = (s, a, b, d = 0.3) => ph(s, a, a + d) * (1 - ph(s, b - d, b)), bat = (s, n, p = 0) => 0.5 + 0.5 * Math.sin(TAU * n * (s / P) + p), RIEN = mat.ech(0, 0, 0);
  function pose(t, E) {
    const n = Math.floor(t / P) % 3, s = t % P, u = souple(s / 2.5), sp = (i) => (((n - i) % 3) + 3) % 3, xi = (i) => X0 + (i - 1 + u) * PAS;
    for (let i = 0; i < 7; i++) E.met(N('p' + i), mat.pos(xi(i), YT, Z));
    // les bêtes : trois en attente ou à l'analyse, une au feu
    const lu = fen(s, 2.7, 4.8, 0.25), jet = fen(s, 2.95, 9.2, 0.22), souffle = jet * (1 + 0.35 * Math.exp(-Math.max(0, s - 3.1) * 4)), prise = souple(ph(s, 3.3, 5.0)) * (1 - souple(ph(s, 8.4, 10.6))), feu = Math.max(0.8 * souffle, prise), br = ph(s, 3.0, 9.6);
    for (let i = 0; i < 3; i++) E.met(N('a' + sp(i)), mat.mul(mat.pos(xi(i), YB, Z), repere(BETES[sp(i)])), [0, i === 2 ? lu : 0, XA + xArche(s)]);
    for (let k = 0; k < 3; k++) { const oui = k === sp(3), f = 1 - 0.84 * souple(br * 1.05 - 0.08); E.met(N('b' + k), oui && br < 1 ? mat.mul(mat.mul(mat.pos(xi(3), YB, Z), mat.ech(1 - 0.22 * br, f, 1 - 0.22 * br)), repere(BETES[k])) : RIEN, [br, 0, 0]); }
    const c3 = souple((s - 6.2) / 3.4); E.met(N('cendre0'), c3 > 0 ? mat.mul(mat.pos(xi(3), YB - 0.03, Z), mat.ech(0.75 + 0.25 * c3, c3, 0.75 + 0.25 * c3)) : RIEN, [0.34 * feu + 0.24]); E.met(N('cendre1'), mat.pos(xi(4), YB - 0.03, Z), [0.24 * (1 - ph(s, 0, 7))]); for (const i of [5, 6]) E.met(N('cendre' + (i - 3)), mat.pos(xi(i), YB - 0.03, Z), [0]);
    // l'arche et sa lame de lumière
    const xa = XA + xArche(s); E.met(N('arche'), mat.pos(xa, 0, Z)).met(N('fil'), mat.pos(xa, 0, Z), [0.10 + 1.5 * lu]); if (lu > 0.01) { E.balai = [1, 0, xa, lu, YT, 2.0, Z, 0.80]; E.lampe([xa, 1.55, Z + 0.1], 1.5, CYAN, 4.2 * lu, 0.25); }
    // le laser : le trait, la fente qui rougeoie puis s'éteint
    const g = gestes[sp(2)], WL = g.L(s, souple), rl = bL(E, WL, 0); E.met(N('laser'), rl.mw); const cu = fen(s, 5.22, 6.68, 0.08);
    const dosA = () => { const v = Math.min(4.999, 5 * (1 - souple(ph(s, 5.2, 6.7)))), i = Math.floor(v); return g.C[i][1] + (g.C[i + 1][1] - g.C[i][1]) * (v - i); };
    if (cu > 0) { const b = [WL[0], WL[1] - 0.41, WL[2]], q = [WL[0], dosA(), WL[2]]; E.trait(b, q, 0.010, ROUGE, 5 * cu); E.trait(b, q, 0.040, ROUGE, 0.35 * cu); E.halo(q, 0.12, FEU, 2.2 * cu * (0.7 + 0.3 * bat(s, 90))); E.lampe([q[0], q[1] + 0.16, q[2] + 0.12], 1.0, FEU, 2.4 * cu, 0.1); }
    for (let i = 0; i < 6; i++) { const ti = 5.2 + ((5 - i) / 5) * 1.5; if (s > ti) E.halo(v3.add(g.C[i], [0, -0.01, 0]), 0.045, FEU, 1.6 * Math.exp(-(s - ti) * 2.2)); }
    // la seringue : elle tire l'essence de la bête, puis la verse dans la fiole de devant
    const WS = g.S(s, souple), rs = bS(E, WS, 0), dose = souple((s - 8.3) / 0.9) * (1 - souple((s - 10.6) / 0.6)), col = ESSENCE[sp(2)]; E.met(N('seringue'), rs.mw); E.met(N('dose'), dose > 0.01 ? mat.mul(rs.mw, mat.mul(mat.pos(0, -0.445, 0), mat.ech(1, dose, 1))) : RIEN, [0.9, ...col]); if (dose > 0.05) E.halo([WS[0], WS[1] - 0.36, WS[2]], 0.20, col, 0.35 * dose);
    // le carrousel avance d'une fiole par pas, pendant le transport
    const ro = u * TAU / 6; E.met(N('tour'), mat.mul(mat.pos(XC, YC, ZC), mat.ry(ro))); for (let i = 0; i < 6; i++) { const a = ((i - 1 + u) / 6) * TAU, q = i === 0 ? 0 : 1, niv = i === 0 ? 0 : i === 1 ? souple((s - 10.6) / 0.6) : i === 5 ? 1 - ph(s, 3, 9) : q, c = ESSENCE[i === 1 ? sp(2) : (sp(2) + 4 - i + 3) % 3]; E.met(N('fiole' + i), niv > 0.01 ? mat.mul(mat.pos(XC + 0.205 * Math.sin(a), YC + 0.058, ZC + 0.205 * Math.cos(a)), mat.ech(1, niv, 1)) : RIEN, [0.75, ...c]); }
    E.lampe([XC, YC + 0.30, ZC + 0.50], 1.2, ESSENCE[sp(2)], (0.5 + 1.0 * dose) * souple(s / 1.2) * (1 - souple((s - 11) / 0.9)), 0); // éteinte quand la couleur change
    // le four : portes, brûleurs, flammes
    const ouv = Math.max(1 - souple((s - 2.2) / 0.55), souple((s - 11.35) / 0.6)); for (const q of [-1, 1]) E.met(N('porte' + q), mat.pos(XF + q * (L + 0.03), YT - 0.02 + 1.02 * ouv, zc));
    // portes fermées seulement : les jets partent des buses et frappent la bête, puis le feu prend sur elle et retombe avec elle
    const kf = sp(3), tr = 0.88 + 0.12 * bat(s, 31) * bat(s, 47, 1), ta = 1 - 0.22 * br, fa = 1 - 0.84 * souple(br * 1.05 - 0.08), lieu = (q) => [XF + q[0] * ta, YB + q[1] * fa, Z + q[2] * ta];
    const impacts = LANCES.map(([x, vers, dep], i) => {
      const bal = souple(ph(s, 2.5, 3.0)) * (1 - souple(ph(s, 9.3, 10.4))), tx = x * 0.30 + vers * 0.55 + 0.34 * Math.sin(TAU * (s - 3) / 3.1 + dep), c = lieu([tx, surDos(kf, tx) + 0.05, 0.06]), o = [XF + x, YL, ZL];
      const v = v3.sub(v3.mix([o[0], o[1] - 0.10, o[2] + 1], c, bal), o), n = Math.hypot(...v), d = v.map((q) => q / n), X = v3.nrm([d[2], 0, -d[0]]), Y = v3.cross(d, X); E.met(N('lance' + i), mat.base(X, Y, d, o));
      const b = v3.add(o, v3.mul(d, LC + 0.01)), va = 0.86 + 0.14 * bat(s, 53 + i * 8, i); E.halo(b, 0.050, [0.25, 0.55, 1], 1.1);
      if (jet > 0.02) { const q = v3.add(c, [d[0] * 0.30 * jet, 0.10, d[2] * 0.26 * jet]), f = v3.mix(b, q, 0.25 + 0.75 * jet); E.trait(b, f, 0.30, [1, 1, 1], 1.35 * souffle * va, 5); E.trait(b, v3.mix(b, f, 0.72), 0.12, [1, 0.94, 0.86], 1.5 * souffle * va, 5); E.halo([c[0], c[1] + 0.06, c[2]], 0.30, FEU, 0.25 * souffle * va); }
      return c;
    });
    if (prise > 0.02) FOYERS[kf].forEach((q, i) => { const c = lieu(q), pres = jet * Math.max(...impacts.map((p) => Math.exp(-((p[0] - c[0]) ** 2 + (p[2] - c[2]) ** 2) / 0.09))), h = [0.42, 0.62, 0.34, 0.52][i % 4] * (0.35 + 0.65 * prise) * (0.72 + 0.28 * bat(s, 17 + (i % 5) * 4, i * 1.9)) * (1 + 0.5 * pres); E.trait([c[0], c[1] - 0.01, c[2]], [c[0] + 0.08 * Math.sin(i * 2.3), c[1] + h, c[2] + 0.12 * pres], 0.13 + 0.035 * (i % 3), [1, 0.90, 0.78], (1.35 + 0.35 * pres) * prise * tr, 6); });
    E.lampe([XF, 1.30, -0.62], 2.1, FEU, 4.0 * feu * tr, 0.35); E.lampe([XF - 0.1, 1.25, ZF + 1.0], 4.8, FEU, 6.0 * feu * tr, 0.25);
    E.chaleur?.([XF, 1.9, ZF], 1.1, 1.0 * feu);
    E.lampe([XA + 0.1, 3.1, 0.95], 3.2, FROID, 3.6, 0.05); E.lampe([XA - 2.4, 2.7, 0.9], 2.6, FROID, 2.4, 0); E.lampe([-4.8, 2.8, 0.6], 3.0, FROID, 1.8, 0); E.lampe([6.4, 2.9, 0.8], 3.2, FROID, 2.0, 0);
  }
  const coupe = (d, t) => { const C = gestes[(d / P + 1) % 3].C, v = Math.max(0, Math.min(4.999, 5 * (1 - souple((t - d - 5.2) / 1.5)))), i = Math.floor(v); return v3.mix(C[i], C[i + 1], v - i); };
  const GIVRE = [0.56, 0.68, 0.78], pas = [0, 1, 2].map((n) => n * P);
  return {
    T, cible: [1.30, 1.34, -0.05], ech: 0.0092, fixe: F.fini(), mobile: G.fini(), sol, neon: [2.344, -2.8], cle: { dir: [-0.42, 0.86, 0.46], col: [3.0, 3.2, 3.5] }, boite: [-8.8, 10.0, 3.4, -3.4, 3.4], teinte: [0.022, 0.032, 0.046], expo: 1.02,
    flaques: new Float32Array([-4.4, 1.6, 2.4, 0.7, -0.6, 1.5, 2.4, 0.8, 2.6, 1.5, 2.6, 0.7, 6.2, 1.4, 2.8, 0.8, 0.13, 0, 0, 0, 0.13, 0, 0, 0]),
    etincelles: etincelles(T, pas.flatMap((d) => [{ t0: d + 5.25, t1: d + 6.65, n: 50, vie: 0.6, taille: 0.5, force: 0.8, trainee: 0.02, o: (t) => coupe(d, t), v: (t, r) => [(r() - 0.5) * 1.3, 0.8 + 1.0 * r(), 0.3 + 0.8 * r()] }, { t0: d + 3.2, t1: d + 10.2, n: 170, vie: 1.0, taille: 0.75, force: 1.0, trainee: 0.04, o: (t, r) => [XF + (r() - 0.5) * 1.3, 1.05, Z + (r() - 0.5) * 0.5], v: (t, r) => [(r() - 0.5) * 1.5, 0.8 + 1.5 * r(), 0.6 + 1.5 * r()] }]), () => 0),
    fumees: fumees(T, pas.flatMap((d) => [{ t0: d, t1: d + P, n: 22, o: (t, r) => [-2.25 + (r() - 0.5) * 1.6, YB + 0.10, Z + 0.55], v: (t, r) => [(r() - 0.5) * 0.2, -0.05, 0.25 * r()], vie: 2.4, r0: 0.08, r1: 0.34, monte: 0.02, frein: 1.6, col: GIVRE, a: 0.10 }, { t0: d + 5.3, t1: d + 6.7, n: 12, o: (t) => coupe(d, t), v: (t, r) => [(r() - 0.5) * 0.1, 0.5, 0], vie: 1.6, r0: 0.03, r1: 0.24, monte: 0.3, frein: 1.5, col: [0.42, 0.40, 0.42], a: 0.20 }, { t0: d + 11.5, t1: d + 14, n: 16, o: (t, r) => [XF + L + 0.1, 1.45, Z + (r() - 0.5) * 0.9], v: (t, r) => [0.5 * r(), 0.4, 0.1], vie: 1.9, r0: 0.08, r1: 0.42, monte: 0.35, frein: 1.5, col: [0.40, 0.36, 0.34], a: 0.18 }, { t0: d + 3.1, t1: d + 10, n: 26, o: (t, r) => [XF + (r() - 0.5) * 1.6, 2.26, ZF + 0.02], v: (t, r) => [(r() - 0.5) * 0.2, 0.35, 0.22], vie: 1.8, r0: 0.07, r1: 0.40, monte: 0.40, frein: 1.4, col: [0.20, 0.13, 0.09], a: 0.20 }])), pose,
  };
}
