// Cuisine : les denrées montent, passent au trancheur et tombent dans la grande marmite, qu'un brasseur remue ; une pompe remplit les
// barquettes, une presse les scelle, un tunnel les enveloppe de kraft ;
// un bras pose les rations sur un monte-charge qui descend vers les réserves, une couche par cycle. Rien ici ne dit une recette (elles se devinent, D1433). Cycle de 8 s.
import { Forge, mat } from './forge.js';
import { brasRobot, convoyeur, mobilier, mur, peindreSol, pupitre } from './hall.js';
import { fumees, hasard, mix, ph, souple } from './gestes.js';
import { coulee } from './embleme.js';
import { M } from './matieres.js';

const T = 8, TAU = 2 * Math.PI, V = 4.5 / T; // tapis montant : cinq pas de chevrons par cycle
const A0 = [-8.6, 0.42], A1 = [-0.36, 2.24], ZK = -0.40, XK = 0.62, RK = 1.04, YS = 1.50; // montée, marmite, surface du ragoût
const XC = -3.30, N = 26; // trancheur, denrées par cycle
const X0 = 2.42, PAS = 0.9, ZT = 0.36, YT = 0.72, HW = 0.35, PRESSE = 3, EMB = 4, PRISE = 5; // barquettes : quatre pas par cycle
const L = Math.hypot(A1[0] - A0[0], A1[1] - A0[1]), PA = Math.atan2(A1[1] - A0[1], A1[0] - A0[0]), UC = (XC - A0[0]) / Math.cos(PA);

/** Une denrée entière, couchée, de l'ordre de 0,3 de long ; genre 0 : racine, 1 : fruit rouge, 2 : poire, 3 : champignon. */
function denree(G, g, k = 1) {
  const o = { axe: 'x', ch: 0, seg: 16 }, P = (p) => p.map(([r, x]) => [r * k, x * k]);
  if (g === 0) { G.en(M.racine).tour([0, 0, 0], P([[0, -0.24], [0.022, -0.20], [0.055, -0.08], [0.082, 0.05], [0.080, 0.12], [0.045, 0.155], [0, 0.16]]), o); G.en(M.verdure); for (const [a, b] of [[0, 0.03], [0.03, -0.02], [-0.03, -0.01]]) G.tuyau([[0.15 * k, 0, 0], [0.22 * k, a * k, b * k], [0.28 * k, a * 2.2 * k, b * 2.2 * k]], 0.012 * k); }
  else if (g === 1) { G.en(M.fruit).tour([0, 0, 0], P([[0, -0.13], [0.045, -0.10], [0.090, -0.01], [0.092, 0.05], [0.06, 0.095], [0, 0.10]]), o); G.en(M.verdure).tour([0, 0, 0], P([[0, 0.092], [0.062, 0.098], [0.035, 0.115], [0, 0.12]]), o); }
  else if (g === 2) { G.en(M.verdure).tour([0, 0, 0], P([[0, -0.12], [0.07, -0.105], [0.105, -0.03], [0.090, 0.05], [0.050, 0.12], [0.038, 0.17], [0, 0.19]]), o); G.en(M.rouille).cyl([0.205 * k, 0, 0], 0.009 * k, 0.03 * k, { axe: 'x', seg: 6 }); }
  else { G.en(M.chair3).tour([0, 0, 0], P([[0, -0.10], [0.036, -0.09], [0.034, 0.03], [0.030, 0.05]]), o); G.en(M.pleurote).tour([0, 0, 0], P([[0, 0.03], [0.115, 0.03], [0.110, 0.07], [0.07, 0.125], [0, 0.145]]), o); }
}
const PEAU = [M.racine, M.fruit, M.verdure, M.pleurote], CHAIR = [M.chair0, M.chair1, M.chair2, M.chair3];
/** Une tranche : contour irrégulier, chair sur les deux faces, peau autour ; part : portion gardée (1 : ronde, 0,5 : demie, 0,25 : quartier). */
function tranche(G, g, r, e, q, part = 1) {
  const n = part === 1 ? 14 : 8, p = q() * TAU, p2 = q() * TAU, f = g === 3 ? 0.16 : 0.05, B = Array.from({ length: n + 1 }, (_, i) => { const a = (i / n) * TAU * part, l = r * (1 + f * Math.sin(2 * a + p) + 0.04 * Math.sin(5 * a + p2)); return [l * Math.cos(a), l * Math.sin(a), Math.cos(a), Math.sin(a)]; });
  for (const s of [1, -1]) { G.en(CHAIR[g]); const c = G.sommet([0, s * e * 1.12, 0], [0, s, 0], 0), v = B.map((b) => G.sommet([b[0], s * e * 0.86, b[1]], [b[2] * 0.14, s, b[3] * 0.14], 1)); for (let i = 0; i < n; i++) s > 0 ? G.tri(c, v[i + 1], v[i]) : G.tri(c, v[i], v[i + 1]); }
  G.en(PEAU[g]); const h = B.map((b) => G.sommet([b[0], e * 0.86, b[1]], [b[2], 0.35, b[3]], 0)), d = B.map((b) => G.sommet([b[0], -e * 0.86, b[1]], [b[2], -0.35, b[3]], 0)); for (let i = 0; i < n; i++) G.quad(d[i], h[i], h[i + 1], d[i + 1]);
  if (part < 1) { G.en(CHAIR[g]); for (const [b, s] of [[B[0], 1], [B[n], -1]]) { const N = [s * b[3], 0, -s * b[2]], w = [[0, -e, 0.0], [b[0], -e * 0.86, 1], [b[0], e * 0.86, 1], [0, e, 0]].map(([x, y, k]) => G.sommet([x, y, k ? b[1] : 0], N, k)); s > 0 ? G.quad(w[0], w[3], w[2], w[1]) : G.quad(...w); } }
}
/** Ce qu'il en reste après le trancheur : des rondelles et des demi-tranches éparses. */
function tranches(G, g, q) { const n = 5; for (let i = 0; i < n; i++) { const r = [0.052, 0.078, 0.064, 0.072][g] * (0.75 + 0.5 * q()), part = q() < 0.35 ? 0.5 : 1; G.dans([(q() - 0.5) * 0.27, 0.018 + 0.015 * i, (q() - 0.5) * 0.28], [(q() - 0.5) * 0.9, q() * 6, (q() - 0.5) * 0.9], () => tranche(G, g, r, 0.010 + 0.007 * q(), q, part)); } }

export function cuisine() {
  const F = new Forge(), G = new Forge(); let np = 1; const noms = {}, P = (n) => (noms[n] ??= np++);
  mur(F, -2.9, { neonY: 2.35, graine: 17, travees: 'ebcadcbace' }); coulee(F, [0.515, 1.25, 0.634], 0.17, M.clair); mobilier(F, 'gaz', -5.3, -2.25); mobilier(F, 'servante', 4.4, -2.3);

  // ── la montée des denrées
  const mA = mat.mul(mat.pos(A1[0], A1[1], ZK), mat.rz(PA)), hw = 0.42;
  G.sur(P('montee')).en(M.tapis).boite([-L / 2, -0.028, 0], [L / 2, 0.028, hw], 0.006);
  F.sur(0).dans(mA, () => { for (const s of [-1, 1]) { F.en(M.clair).boite([-L / 2, -0.01, s * (hw + 0.045)], [L / 2, 0.13, 0.026], 0.012); F.en(M.poli).boite([-L / 2, 0.125, s * (hw + 0.045)], [L / 2, 0.010, 0.032], 0.006); for (let x = 0.3; x < L; x += 0.45) F.en(M.acier).cyl([-x, -0.06, s * (hw + 0.078)], 0.034, 0.012, { axe: 'z', seg: 14 }); } F.en(M.noir).boite([-L / 2, -0.13, 0], [L / 2 - 0.05, 0.05, hw], 0.02); F.en(M.acier).cyl([0, -0.055, 0], 0.055, hw, { axe: 'z' }); });
  for (const x of [-6.2, -4.3, -2.2]) { const h = (A1[1] - (A1[0] - x) * Math.tan(PA) - 0.14) / 2; for (const s of [-1, 1]) F.en(M.acier).boite([x, h, ZK + s * hw], [0.045, h, 0.04], 0.012).boite([x, 0.02, ZK + s * hw], [0.11, 0.02, 0.09], 0.008); F.en(M.canon).boite([x, h * 1.2, ZK], [0.03, 0.03, hw], 0.01); }
  // le trancheur : capot à cheval sur la montée, disque denté sur le côté visible
  const yc = A1[1] - (A1[0] - XC) * Math.tan(PA); F.dans([XC, yc, ZK], [0, 0, PA], () => {
    for (const s of [-1, 1]) F.en(M.blindage).boite([0, 0.26, s * (hw + 0.13)], [0.40, 0.42, 0.055], 0.025); F.en(M.blindage).boite([0, 0.66, 0], [0.40, 0.09, hw + 0.185], 0.03); F.en(M.ambre).boite([0, 0.765, 0], [0.30, 0.022, hw + 0.06], 0.010);
    for (const s of [-1, 1]) F.en(M.noir).boite([s * 0.395, 0.40, 0], [0.012, 0.17, hw], 0.004); for (const s of [-1, 1]) for (let z = -0.36; z < 0.4; z += 0.12) F.en(M.canon).boite([s * 0.41, 0.36, z], [0.006, 0.17, 0.052], 0.003); // lanières
    F.en(M.canon).bague([0, 0.26, hw + 0.19], 0.34, 0.27, 0.035, { axe: 'z' }); F.en(M.neon).boite([0, 0.70, hw + 0.187], [0.26, 0.010, 0.004], 0.002); F.en(M.vert).boite([0.32, 0.60, hw + 0.187], [0.018, 0.018, 0.005], 0.003); });
  G.sur(P('lame')).en(M.clair).cyl([0, 0, 0], 0.255, 0.012, { axe: 'z' }); for (let k = 0; k < 16; k++) G.dans([0, 0, 0], [0, 0, (k / 16) * TAU], () => G.boite([0.255, 0, 0], [0.018, 0.022, 0.010], 0.004)); G.en(M.ambre).cyl([0, 0, 0.02], 0.075, 0.02, { axe: 'z' }); G.en(M.canon); for (let k = 0; k < 4; k++) G.dans([0, 0, 0], [0, 0, (k / 4) * TAU], () => G.cyl([0.16, 0, 0.012], 0.035, 0.006, { axe: 'z' }));

  // ── la marmite : cuve d'inox à double paroi, couronne de chauffe, pont du brasseur
  F.sur(0).dans([XK, 0, ZK], () => {
    F.en(M.clair).tour([0, 0, 0], [[0, 0.50], [0.70, 0.50], [0.94, 0.62], [RK, 0.82], [RK, 1.70], [RK + 0.075, 1.72], [RK + 0.075, 1.79], [RK - 0.07, 1.79], [RK - 0.07, 1.30]], { seg: 72, ch: 0.018 });
    F.en(M.poli).bague([0, 0.90, 0], RK + 0.028, RK - 0.02, 0.026, { seg: 72 }).bague([0, 1.60, 0], RK + 0.028, RK - 0.02, 0.020, { seg: 72 }); F.en(M.four).bague([0, 0.485, 0], 0.80, 0.56, 0.018, { seg: 64 }); F.en(M.canon).bague([0, 0.40, 0], 0.86, 0.50, 0.055, { seg: 64 });
    for (let k = 0; k < 6; k++) { const a = (k / 6) * TAU + 0.26; F.en(M.nuit).dans([Math.cos(a) * 0.86, 0, Math.sin(a) * 0.86], [0, -a, 0], () => { F.boite([0, 0.40, 0], [0.065, 0.40, 0.075], 0.02); F.en(M.acier).boite([0, 0.02, 0], [0.12, 0.02, 0.12], 0.008); }); }
    F.en(M.soupe).cyl([0, YS - 0.03, 0], RK - 0.075, 0.03, { seg: 72, ch: 0 });
    // manomètre et regard, sur le ventre
    F.en(M.laiton).cyl([-0.36, 1.27, 1.005], 0.115, 0.03, { axe: 'z' }).en(M.verre).cyl([-0.36, 1.27, 1.034], 0.092, 0.006, { axe: 'z' }).en(M.rouge).boite([-0.335, 1.30, 1.043], [0.036, 0.007, 0.002], 0.001); F.en(M.nuit).boite([0.30, 1.25, 1.02], [0.24, 0.15, 0.045], 0.025); F.en(M.ecran).carre([0.24, 1.27, 1.068], [0.13, 0, 0], [0, 0.08, 0]); for (let k = 0; k < 3; k++) F.en([M.vert, M.orange, M.rouge][k]).boite([0.45, 1.33 - k * 0.06, 1.066], [0.016, 0.016, 0.005], 0.003);
  });
  for (const s of [-1, 1]) { F.en(M.nuit).boite([XK + s * 1.36, 1.42, ZK - 0.62], [0.085, 1.42, 0.085], 0.025); F.en(M.acier).boite([XK + s * 1.36, 0.02, ZK - 0.62], [0.17, 0.02, 0.17], 0.008); }
  F.en(M.nuit).boite([XK, 2.80, ZK - 0.62], [1.45, 0.095, 0.095], 0.025); F.en(M.nuit).boite([XK, 2.80, ZK - 0.26], [0.13, 0.085, 0.36], 0.025); F.en(M.ambre).cyl([XK, 3.02, ZK], 0.20, 0.19); for (let i = 0; i < 5; i++) F.en(M.acier).cyl([XK, 2.90 + i * 0.06, ZK], 0.215, 0.009, { ch: 0.003 }); F.en(M.canon).cyl([XK, 2.72, ZK], 0.13, 0.06); F.en(M.neon).boite([XK, 2.80, ZK - 0.522], [0.95, 0.012, 0.004], 0.002);
  G.sur(P('brasseur')).en(M.blindage).cyl([0, 2.08, 0], 0.050, 0.62); G.en(M.usine).cyl([0, 1.60, 0], 0.095, 0.06); for (const s of [-1, 1]) { G.en(M.poli).boite([s * 0.43, 1.575, 0], [0.42, 0.030, 0.045], 0.014); for (const r of [0.40, 0.80]) G.boite([s * r, 1.48, 0], [0.045, 0.12, 0.022], 0.010); }
  const q = hasard(3331), MO = Array.from({ length: 26 }, (_, i) => { const r = 0.20 + 0.70 * Math.sqrt(q()); let a = q() * TAU; const e = 0.16 / r; for (const c of [0, Math.PI, TAU]) if (Math.abs(a - c) < e) a = c + e * 1.6; return { r, a, g: i % 4, p: q() * TAU, k: 1 + Math.floor(q() * 3) }; });
  MO.forEach((m, i) => { G.sur(P('mo' + i)).marque(30 + i); const h = hasard(700 + i * 53), t = 0.070 + 0.045 * h(); G.dans([0, 0.004, 0], [(h() - 0.5) * 0.7, 6 * h(), (h() - 0.5) * 0.7], () => tranche(G, m.g, t, 0.016 + 0.010 * h(), h, [1, 0.5, 0.25, 0.5][Math.floor(h() * 4)])); });

  const BU = Array.from({ length: 22 }, () => { const r = 0.12 + 0.74 * Math.sqrt(q()), a = q() * TAU; return { x: r * Math.cos(a), z: r * Math.sin(a), n: 3 + Math.floor(q() * 4), p: q(), t: 0.040 + 0.045 * q() }; });
  BU.forEach((b, i) => { G.sur(P('bu' + i)).marque(20 + i).en(M.soupe).tour([0, 0, 0], [[0, 0], [1, 0], [0.92, 0.36], [0.68, 0.66], [0.36, 0.84], [0, 0.90]], { ch: 0, seg: 18 }); });

  // ── la pompe et le doseur
  const XD = X0 + PAS; F.sur(0).en(M.ambre).cyl([2.02, 0.42, -0.98], 0.20, 0.17, { axe: 'z' }).en(M.nuit).boite([2.02, 0.12, -0.98], [0.26, 0.12, 0.22], 0.025).en(M.acier).cyl([2.02, 0.42, -0.79], 0.11, 0.03, { axe: 'z' });
  F.en(M.clair).tuyau([[XK + 0.80, 0.66, ZK - 0.42], [2.02, 0.66, -0.98], [2.02, 2.06, -0.98], [XD, 2.06, -0.98], [XD, 2.06, ZT], [XD, 1.62, ZT]], 0.062, { coude: 0.16 });
  F.en(M.nuit).boite([XD, 1.02, -0.36], [0.09, 1.02, 0.09], 0.022).en(M.acier).boite([XD, 0.02, -0.36], [0.16, 0.02, 0.16], 0.008).en(M.nuit).boite([XD, 1.86, 0.0], [0.07, 0.07, 0.40], 0.018); F.en(M.usine).cyl([XD, 1.60, ZT], 0.15, 0.10).en(M.ambre).cyl([XD, 1.73, ZT], 0.115, 0.035).en(M.usine).tour([XD, 1.42, ZT], [[0, -0.09], [0.045, -0.09], [0.13, 0.09], [0, 0.09]], { ch: 0.006 });
  G.sur(P('filet')).en(M.soupe).cyl([0, -0.5, 0], 0.036, 0.5, { ch: 0 });

  // ── les barquettes : distributeur, tapis, presse à sceller
  convoyeur(F, G, P('tapis'), { x0: 1.92, x1: 7.40, z: ZT, y: YT, hw: HW, pieds: 2.2, pied0: 0.35, bout: [true, true] });
  const bac = () => { G.en(M.poli).boite([0, 0.012, 0], [0.27, 0.012, 0.20], 0.006); for (const s of [-1, 1]) G.boite([s * 0.285, 0.062, 0], [0.014, 0.058, 0.215], 0.006).boite([0, 0.062, s * 0.215], [0.29, 0.058, 0.014], 0.006).boite([0, 0.120, s * 0.235], [0.325, 0.006, 0.022], 0.003).boite([s * 0.305, 0.120, 0], [0.022, 0.006, 0.225], 0.003); };
  for (let i = 0; i <= EMB; i++) { G.sur(P('bac' + i)).marque(11); bac(); if (i > 0 && i <= PRESSE) for (let v = 0; v < 4; v++) { G.sur(P(`plat${i}.${v}`)).marque(12).en(M.soupe).boite([0, 0, 0], [0.268, 0.030, 0.198], 0.012); const r = hasard(55 + v * 917); for (let k = 0; k < 10; k++) G.dans([((k % 5) - 2 + 0.7 * (r() - 0.5)) * 0.098, 0.030, (k < 5 ? -0.085 : 0.085) + 0.09 * (r() - 0.5)], [0.5 * (r() - 0.5), 6 * r(), 0.5 * (r() - 0.5)], () => tranche(G, (k + v) % 4, 0.036 + 0.014 * r(), 0.009, r, [1, 0.5, 0.25][k % 3])); } if (i >= PRESSE && i <= EMB) { G.sur(P('film' + i)).marque(13).en(M.poli).boite([0, 0.134, 0], [0.322, 0.009, 0.252], 0.005); G.en(M.ambre).boite([0, 0.145, 0], [0.060, 0.004, 0.250], 0.002); G.en(M.nuit).boite([0.18, 0.145, 0], [0.075, 0.004, 0.13], 0.002); } }
  F.sur(0); for (const a of [-1, 1]) for (const b of [-1, 1]) F.en(M.clair).boite([X0 + a * 0.36, 1.32, ZT + b * 0.285], [0.020, 0.52, 0.020], 0.006); F.en(M.nuit).boite([X0, 1.93, ZT], [0.41, 0.15, 0.33], 0.03).en(M.ambre).boite([X0, 1.93, ZT + 0.333], [0.28, 0.035, 0.006], 0.004); for (const b of [-1, 1]) F.en(M.nuit).boite([X0, 0.83, ZT + b * (HW + 0.075)], [0.40, 0.075, 0.03], 0.012);
  G.sur(P('pile')); for (let k = 0; k < 9; k++) G.dans([0, k * 0.092, 0], () => bac());
  const XP = X0 + PRESSE * PAS; for (const s of [-1, 1]) for (const z of [-1, 1]) F.sur(0).en(M.poli).cyl([XP + s * 0.42, 1.36, ZT + z * 0.44], 0.030, 0.64); F.en(M.nuit).boite([XP, 2.02, ZT], [0.53, 0.10, 0.54], 0.035).en(M.canon).boite([XP, 0.70, ZT], [0.53, 0.035, 0.54], 0.012); F.en(M.ambre).cyl([XP, 2.24, ZT], 0.17, 0.14); F.en(M.neon).boite([XP, 2.02, ZT + 0.543], [0.34, 0.012, 0.004], 0.002); F.en(M.orange).boite([XP + 0.44, 2.02, ZT + 0.543], [0.022, 0.022, 0.005], 0.003);
  G.sur(P('presse')).en(M.ambre).boite([0, 0.16, 0], [0.47, 0.065, 0.49], 0.022).en(M.usine).boite([0, 0.055, 0], [0.33, 0.050, 0.26], 0.012).en(M.four).boite([0, 0.100, 0], [0.340, 0.010, 0.270], 0.004).en(M.blindage).cyl([0, 0.55, 0], 0.065, 0.36);
  // ── l'emballeuse : le kraft descend du rouleau et se referme autour de la barquette dans le tunnel, qui la rend cerclée
  const XE = X0 + EMB * PAS + 0.05, XR = XE - 0.10, YR = 2.02; F.sur(0).dans([XE, 0, ZT], () => {
    const v = []; for (let i = 0; i <= 12; i++) { const a = (i / 12) * Math.PI; v.push([0.40 * Math.cos(a), 1.02 + 0.30 * Math.sin(a)]); } const w = v.map(([a, b]) => [a * 0.86, b - 0.045]).reverse();
    F.dans([0, 0, 0], [0, Math.PI / 2, 0], () => { F.en(M.clair).profil([[0.40, 0.66], ...v, [-0.40, 0.66], [-0.344, 0.66], ...w, [0.344, 0.66]], 0.36, 0.010); for (const x of [-0.33, 0.33]) F.dans([0, 0, x], () => F.en(M.ambre).profil([[0.425, 0.66], ...v.map(([a, b]) => [a * 1.06, b + 0.024]), [-0.425, 0.66], [-0.38, 0.66], ...v.map(([a, b]) => [a * 0.95, b - 0.012]).reverse(), [0.38, 0.66]], 0.030, 0.006)); });
    for (const x of [-0.345, 0.345]) { F.en(M.noir); for (let z = -0.30; z < 0.34; z += 0.12) F.boite([x, 1.10, z], [0.006, 0.15, 0.054], 0.003); }
    F.en(M.nuit).boite([0, 1.00, 0.415], [0.20, 0.10, 0.022], 0.010); F.en(M.neon).boite([0, 1.045, 0.440], [0.15, 0.010, 0.004], 0.002); for (let k = 0; k < 3; k++) F.en([M.vert, M.orange, M.cyan][k]).boite([-0.10 + k * 0.10, 0.96, 0.440], [0.016, 0.016, 0.004], 0.002);
    for (const z of [-1, 1]) F.en(M.nuit).boite([-0.10, 1.62, z * 0.44], [0.05, 0.62, 0.030], 0.012).en(M.acier).boite([-0.10, 2.02, z * 0.44], [0.085, 0.085, 0.036], 0.014); });
  G.sur(P('rouleau')).en(M.kraft).cyl([0, 0, 0], 0.26, 0.34, { axe: 'z' }).en(M.acier).cyl([0, 0, 0], 0.05, 0.40, { axe: 'z' }).en(M.nuit); for (const q of [-1, 1]) for (let k = 0; k < 3; k++) G.dans([0, 0, 0], [0, 0, (k / 3) * TAU], () => G.boite([0.13, 0, q * 0.342], [0.07, 0.012, 0.004], 0.002));
  F.sur(0).en(M.kraft).boite([XR + 0.258, (YR + 1.29) / 2, ZT], [0.003, (YR - 1.29) / 2, 0.30], 0); for (const q of [-1, 1]) F.en(M.ambre).boite([XR + 0.258 + q * 0.035, 1.30, ZT], [0.016, 0.055, 0.34], 0.006); // le papier plonge dans la fente du tunnel
  const ration = (g) => { g.en(M.kraft).boite([0, 0.085, 0], [0.285, 0.083, 0.215], 0.022); g.en(M.nuit); for (const x of [-0.15, 0.15]) g.boite([x, 0.085, 0], [0.020, 0.0865, 0.2185], 0.008); g.en(M.ambre).boite([0, 0.169, 0.05], [0.090, 0.003, 0.070], 0.002).boite([0, 0.095, 0.216], [0.085, 0.030, 0.002], 0.001); };
  for (let i = EMB; i <= PRISE; i++) { G.sur(P('ration' + i)).marque(15); ration(G); }
  // ── le monte-charge : la pile traverse le sol, une couche de moins à chaque cycle ; le bras pose, quatre rations par couche
  const MC = [6.95, -1.45], PX2 = 0.30, PZ2 = 0.235, EC = 0.171, CASE = [[-1, -1], [1, -1], [-1, 1], [1, 1]], YH = 0.70;
  F.sur(0).dans([MC[0], 0, MC[1]], () => { for (const q of [-1, 1]) { F.en(M.danger).boite([0, 0.045, q * 0.56], [0.76, 0.045, 0.055], 0.012).boite([q * 0.70, 0.045, 0], [0.055, 0.045, 0.52], 0.012); F.en(M.nuit).boite([q * 0.70, 0.62, -0.56], [0.055, 0.62, 0.055], 0.016); F.en(M.neon).boite([q * 0.70, 0.70, -0.502], [0.010, 0.38, 0.004], 0.003); } F.en(M.nuit).boite([0, 1.20, -0.56], [0.70, 0.045, 0.045], 0.014); });
  for (let e = 0; e < 5; e++) { G.sur(P('couche' + e)).marque(15); for (const [a, b] of CASE) G.dans([a * PX2, 0, b * PZ2], () => ration(G)); } for (let k = 0; k < 4; k++) { G.sur(P('pose' + k)).marque(15); ration(G); } G.sur(P('tenue')).marque(15); ration(G);
  const BR = [8.42, 0, -0.62], bras = brasRobot(F, G, P, 'r', BR, { L1: 1.25, L2: 1.15 }), XT = X0 + PRISE * PAS;
  G.sur(P('ventouses')).en(M.canon).cyl([0, -0.06, 0], 0.055, 0.05).en(M.blindage).boite([0, -0.125, 0], [0.22, 0.022, 0.15], 0.010).en(M.noir); for (const a of [-0.15, 0.15]) for (const b of [-0.09, 0.09]) G.tour([a, -0.147, b], [[0, -0.043], [0.044, -0.043], [0.022, -0.012], [0.022, 0], [0, 0]], { ch: 0, seg: 16 });
  const DV = 0.190; // du poignet au dos de la ration
  /** Le geste, deux secondes : prendre sur le tapis, passer au-dessus, poser dans la case, revenir. Autour du pied, en arc. */
  const geste = (f, k) => { const p = [XT, YT + EC + DV, ZT], c = CASE[k], q = [MC[0] + c[0] * PX2, YH + EC + DV, MC[1] + c[1] * PZ2], pol = (v) => [Math.atan2(v[2] - BR[2], v[0] - BR[0]), Math.hypot(v[0] - BR[0], v[2] - BR[2])], A = pol(p), B = pol(q); if (B[0] < 0) B[0] += TAU;
    const u = f < 0.60 ? souple(ph(f, 0.20, 0.52)) : 1 - souple(ph(f, 0.68, 0.98)), h = f < 0.60 ? Math.max(1 - souple(ph(f, 0, 0.10)), 0) * 0 + souple(ph(f, 0.13, 0.27)) * (1 - souple(ph(f, 0.45, 0.59))) : souple(ph(f, 0.63, 0.74)) * (1 - souple(ph(f, 0.90, 1.0))), a = mix(A[0], B[0], u), r = mix(A[1], B[1], u); return [BR[0] + r * Math.cos(a), mix(p[1], q[1], u) + 0.34 * h, BR[2] + r * Math.sin(a)]; };
  // les denrées sur la montée
  const D = Array.from({ length: N }, (_, i) => ({ g: [0, 1, 2, 0, 3, 1, 0, 2][i % 8], z: (q() - 0.5) * 0.56, a: q() * TAU, w: q() * 6, t: ((i + 0.6 * q()) / N) * T }));
  D.forEach((d, i) => { for (let k = 0; k < 3; k++) { G.sur(P(`d${i}.${k}`)).marque(60 + i); denree(G, d.g, 1.12); } G.sur(P('t' + i)).marque(60 + i); tranches(G, d.g, hasard(70 + i)); });
  pupitre(F, -1.55, 1.7, 0.12);

  const sol = peindreSol({ rect: [-10, -2.9, 20, 7.2], zones: [[XK - 1.35, ZK - 1.0, 2.7, 2.35], [XP - 0.75, ZT - 0.75, 1.5, 1.5]], caniveaux: [[-9, 1.95, 18, 0.2]], traces: [[-7, 2.7, 9, 2.9, 0.16]] });
  const FROID = [0.86, 0.93, 1], FEU = [1, 0.48, 0.16], onde = (s, k, d = 0) => Math.sin((TAU * k * s) / T + d);
  const TT = (UC - 0) / V, TF = L / V; // instants du trancheur et de la chute

  function pose(s, E) {
    const c = s / T;
    E.met(P('montee'), mA, [0, 4.5 * c, hw]); E.met(P('lame'), mat.mul(mat.mul(mat.pos(XC, yc, ZK), mat.rz(PA)), mat.mul(mat.pos(0, 0.26, hw + 0.19), mat.rz(-TAU * 12 * c))));
    D.forEach((d, i) => {
      for (let k = 0; k < 3; k++) { const t = s - d.t + k * T; if (t < 0 || t >= TT) continue; const r = d.g === 0 || d.g === 2 ? 0.105 : 0.095; E.met(P(`d${i}.${k}`), mat.mul(mA, mat.mul(mat.pos(V * t - L, r, d.z * 0.8), mat.mul(mat.ry(d.a), mat.rx(d.w))))); }
      for (let k = 0; k < 3; k++) { const t = s - d.t + k * T; if (t < TT || t > TF + 0.9) continue;
        if (t < TF) E.met(P('t' + i), mat.mul(mA, mat.mul(mat.pos(V * t - L, 0.012, d.z), mat.ry(d.a))));
        else { const u = t - TF, y = A1[1] + 0.03 - 0.35 * u - 4.9 * u * u; if (y > YS - 0.10) E.met(P('t' + i), mat.mul(mat.pos(A1[0] + 0.05 + 0.85 * u, y, ZK + d.z), mat.mul(mat.rz(-3.2 * u), mat.ry(d.a)))); } }
    });
    const ab = -TAU * c; E.met(P('brasseur'), mat.mul(mat.pos(XK, 0, ZK), mat.ry(-ab)));
    MO.forEach((m, i) => { const a = m.a + ab, y = YS + 0.012 + 0.016 * onde(s, m.k * 2, m.p); E.met(P('mo' + i), mat.mul(mat.pos(XK + m.r * Math.cos(a), y, ZK + m.r * Math.sin(a)), mat.mul(mat.ry(-a + m.p), mat.rz(0.35 * onde(s, m.k, m.p))))); });
    BU.forEach((b, i) => { const u = (c * b.n + b.p) % 1; if (u < 0.55) { const k = b.t * (u < 0.48 ? Math.sqrt(u / 0.48) : 1 + (u - 0.48) * 4), h = u < 0.48 ? 1 : 1 - (u - 0.48) / 0.07; E.met(P('bu' + i), mat.mul(mat.pos(XK + b.x, YS - 0.004, ZK + b.z), mat.ech(k, k * 0.8 * Math.max(0.05, h), k))); } });
    // les barquettes, quatre pas par cycle
    const f = (s % 2) / 2, k0 = Math.floor(s / 2), av = PAS * souple(ph(f, 0.62, 0.98)), plein = souple(ph(f, 0.12, 0.50));
    E.met(P('tapis'), mat.pos(0, 0, ZT), [0, k0 * PAS + av, HW]);
    for (let i = 0; i <= PRISE; i++) { if (i === PRISE && f > 0.12) continue; const x = X0 + i * PAS + av; let y = YT; if (i === 0) y = Math.max(YT, YT + 0.38 - 4.9 * (f * 2) ** 2); const m = mat.pos(x, y, ZT); if (i > EMB || (i === EMB && f > 0.30)) { E.met(P('ration' + i), m); continue; } E.met(P('bac' + i), m); if ((i > 1 && i <= PRESSE) || (i === 1 && f > 0.13)) E.met(P(`plat${i}.${(((i - k0) % 4) + 4) % 4}`), mat.pos(x, y + mix(-0.005, 0.062, i > 1 ? 1 : plein), ZT)); if (i > PRESSE || (i === PRESSE && f > 0.24)) E.met(P('film' + i), m); }
    E.met(P('pile'), mat.pos(X0, YT + 0.38 + 0.092 * (1 - souple(ph(f, 0.10, 0.45))), ZT));
    const ba = souple(ph(f, 0.06, 0.24)) * (1 - souple(ph(f, 0.40, 0.58))); E.met(P('presse'), mat.pos(XP, mix(1.30, YT + 0.145, ba), ZT));
    E.met(P('rouleau'), mat.mul(mat.pos(XR, YR, ZT), mat.rz((TAU / 3) * (k0 + souple(ph(f, 0.62, 0.98))))));
    // le bras et le monte-charge : la pile s'enfonce d'une couche quand la quatrième ration est posée
    const g = geste(f, k0), desc = k0 === 3 ? EC * souple(ph(f, 0.72, 0.99)) : 0, m = bras(E, g, 0).mw; E.met(P('ventouses'), m); if (f > 0.12 && f <= 0.61) E.met(P('tenue'), mat.pos(g[0], g[1] - DV - EC, g[2]));
    for (let e = 0; e < 5; e++) E.met(P('couche' + e), mat.pos(MC[0], YH - (e + 1) * EC - desc, MC[1])); for (let k = 0; k < 4; k++) if (k < k0 || (k === k0 && f > 0.61)) E.met(P('pose' + k), mat.pos(MC[0] + CASE[k][0] * PX2, YH - desc, MC[1] + CASE[k][1] * PZ2));
    if (f > 0.10 && f < 0.52) { const h = 1.34, b = YT + 0.03 + 0.06 * plein, t0 = Math.max(b, h - 4.9 * ((f - 0.10) * 2) ** 2 * 3), t1 = f > 0.46 ? h - 4.9 * ((f - 0.46) * 2) ** 2 * 8 : h; if (t1 > t0) E.met(P('filet'), mat.mul(mat.pos(XD, t1, ZT), mat.ech(1 + 0.12 * onde(s, 40), t1 - t0, 1 + 0.12 * onde(s, 33)))); }
    // lumières
    E.lampe([XK, 0.42, ZK + 0.9], 1.6, FEU, 1.7 + 0.12 * onde(s, 12), 0.5); E.lampe([XK - 0.75, 2.75, ZK + 0.95], 3.0, FROID, 3.9, 0.10); E.lampe([XP, 0.95, ZT + 0.35], 1.0, FEU, 1.0 * ba, 0.3);
    for (const [x, y, z, r, p] of [[-6.2, 3.0, 1.1, 3.6, 3.0], [-3.0, 3.3, 1.2, 3.6, 3.6], [XK + 0.3, 3.5, 2.0, 4.0, 4.4], [3.7, 3.0, 1.6, 3.4, 4.0], [7.2, 3.0, 1.5, 3.6, 3.4]]) E.lampe([x, y, z], r, FROID, p, 0);
    E.chaleur([XK, 2.0, ZK], 0.7, 0.35);
  }
  const VAP = [0.62, 0.66, 0.70];
  return {
    T, cible: [1.45, 1.42, -0.05], ech: 0.0106, fixe: F.fini(), mobile: G.fini(), sol, neon: [2.344, -2.8], cle: { dir: [-0.42, 0.86, 0.46], col: [3.2, 3.35, 3.55] }, boite: [-9.4, 10.6, 4.5, -3.4, 3.4], teinte: [0.022, 0.032, 0.044], expo: 1.0,
    flaques: new Float32Array([-6.0, 1.0, 2.6, 0.85, -2.6, 1.1, 2.6, 0.95, XK, 1.5, 2.8, 1.0, 4.6, 1.2, 2.8, 1.0, 8.0, 0.9, 2.4, 0.85, 0.13, 0, 0, 0]),
    etincelles: new Float32Array(0),
    fumees: fumees(T, [{ t0: 0, t1: T, n: 130, o: (t, r) => { const a = r() * TAU, d = 0.85 * Math.sqrt(r()); return [XK + d * Math.cos(a), YS + 0.10, ZK + d * Math.sin(a)]; }, v: (t, r) => [(r() - 0.5) * 0.25, 0.65 + 0.3 * r(), (r() - 0.5) * 0.2], vie: 2.4, r0: 0.10, r1: 0.55, monte: 0.32, frein: 1.4, col: VAP, a: 0.085 },
      ...[0, 1, 2, 3].map((k) => ({ t0: k * 2 + 0.55, t1: k * 2 + 1.0, n: 16, o: (t, r) => [XP + (r() - 0.5) * 0.7, YT + 0.2, ZT + (r() > 0.5 ? 0.3 : -0.3)], v: (t, r) => [(r() - 0.5) * 1.2, 0.35, (r() - 0.35) * 1.2], vie: 1.1, r0: 0.05, r1: 0.34, monte: 0.25, frein: 2.4, col: VAP, a: 0.16 }))]), pose,
  };
}
