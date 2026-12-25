// Cuisine : les denrées montent, passent au trancheur et tombent dans la grande marmite, qu'un brasseur remue ; une pompe remplit les
// barquettes, une presse les scelle, le tunnel les stérilise. Rien ici ne dit une recette (elles se devinent, D1433). Cycle de 8 s.
import { Forge, mat } from './forge.js';
import { convoyeur, mobilier, mur, peindreSol, pupitre } from './hall.js';
import { fumees, hasard, mix, ph, souple } from './gestes.js';
import { M } from './matieres.js';

const T = 8, TAU = 2 * Math.PI, V = 4.5 / T; // tapis montant : cinq pas de chevrons par cycle
const A0 = [-8.6, 0.42], A1 = [-0.36, 2.24], ZK = -0.40, XK = 0.62, RK = 1.04, YS = 1.50; // montée, marmite, surface du ragoût
const XC = -3.30, N = 26; // trancheur, denrées par cycle
const X0 = 2.42, PAS = 0.9, ZT = 0.36, YT = 0.72, HW = 0.35, PRESSE = 3, TUN = [6.35, 8.45]; // barquettes : quatre pas par cycle
const L = Math.hypot(A1[0] - A0[0], A1[1] - A0[1]), PA = Math.atan2(A1[1] - A0[1], A1[0] - A0[0]), UC = (XC - A0[0]) / Math.cos(PA);

/** Une denrée entière, couchée, de l'ordre de 0,3 de long ; genre 0 : racine, 1 : fruit rouge, 2 : poire, 3 : champignon. */
function denree(G, g, k = 1) {
  const o = { axe: 'x', ch: 0, seg: 16 }, P = (p) => p.map(([r, x]) => [r * k, x * k]);
  if (g === 0) { G.en(M.racine).tour([0, 0, 0], P([[0, -0.24], [0.022, -0.20], [0.055, -0.08], [0.082, 0.05], [0.080, 0.12], [0.045, 0.155], [0, 0.16]]), o); G.en(M.verdure); for (const [a, b] of [[0, 0.03], [0.03, -0.02], [-0.03, -0.01]]) G.tuyau([[0.15 * k, 0, 0], [0.22 * k, a * k, b * k], [0.28 * k, a * 2.2 * k, b * 2.2 * k]], 0.012 * k); }
  else if (g === 1) { G.en(M.fruit).tour([0, 0, 0], P([[0, -0.13], [0.045, -0.10], [0.090, -0.01], [0.092, 0.05], [0.06, 0.095], [0, 0.10]]), o); G.en(M.verdure).tour([0, 0, 0], P([[0, 0.092], [0.062, 0.098], [0.035, 0.115], [0, 0.12]]), o); }
  else if (g === 2) { G.en(M.verdure).tour([0, 0, 0], P([[0, -0.12], [0.07, -0.105], [0.105, -0.03], [0.090, 0.05], [0.050, 0.12], [0.038, 0.17], [0, 0.19]]), o); G.en(M.rouille).cyl([0.205 * k, 0, 0], 0.009 * k, 0.03 * k, { axe: 'x', seg: 6 }); }
  else { G.en(M.parchemin).tour([0, 0, 0], P([[0, -0.10], [0.036, -0.09], [0.034, 0.03], [0.030, 0.05]]), o); G.en(M.racine).tour([0, 0, 0], P([[0, 0.03], [0.115, 0.03], [0.110, 0.07], [0.07, 0.125], [0, 0.145]]), o); }
}
/** Ce qu'il en reste après le trancheur : quatre rondelles éparses. */
function tranches(G, g, q) { const m = [M.racine, M.fruit, M.verdure, M.parchemin][g]; for (let i = 0; i < 4; i++) { const r = 0.05 + 0.035 * q(); G.en(m).dans([(q() - 0.5) * 0.26, 0.02 + 0.02 * i, (q() - 0.5) * 0.26], [(q() - 0.5) * 0.7, 0, (q() - 0.5) * 0.7], () => G.cyl([0, 0, 0], r, 0.016, { seg: 14, ch: 0.004 })); } }

export function cuisine() {
  const F = new Forge(), G = new Forge(); let np = 1; const noms = {}, P = (n) => (noms[n] ??= np++);
  mur(F, -2.9, { neonY: 2.35, graine: 17, travees: 'ebcadcbace' }); mobilier(F, 'gaz', -5.3, -2.25); mobilier(F, 'servante', 4.6, -2.2);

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
  MO.forEach((m, i) => { G.sur(P('mo' + i)).marque(30 + i); const c = [M.racine, M.fruit, M.verdure, M.parchemin][m.g]; G.en(c).boite([0, 0, 0], [0.050 + 0.02 * q(), 0.030, 0.042 + 0.02 * q()], 0.018); });

  const BU = Array.from({ length: 22 }, () => { const r = 0.12 + 0.74 * Math.sqrt(q()), a = q() * TAU; return { x: r * Math.cos(a), z: r * Math.sin(a), n: 3 + Math.floor(q() * 4), p: q(), t: 0.040 + 0.045 * q() }; });
  BU.forEach((b, i) => { G.sur(P('bu' + i)).marque(20 + i).en(M.soupe).tour([0, 0, 0], [[0, 0], [1, 0], [0.92, 0.36], [0.68, 0.66], [0.36, 0.84], [0, 0.90]], { ch: 0, seg: 18 }); });

  // ── la pompe et le doseur
  const XD = X0 + PAS; F.sur(0).en(M.ambre).cyl([2.02, 0.42, -0.98], 0.20, 0.17, { axe: 'z' }).en(M.nuit).boite([2.02, 0.12, -0.98], [0.26, 0.12, 0.22], 0.025).en(M.acier).cyl([2.02, 0.42, -0.79], 0.11, 0.03, { axe: 'z' });
  F.en(M.clair).tuyau([[XK + 0.80, 0.66, ZK - 0.42], [2.02, 0.66, -0.98], [2.02, 2.06, -0.98], [XD, 2.06, -0.98], [XD, 2.06, ZT], [XD, 1.62, ZT]], 0.062, { coude: 0.16 });
  F.en(M.nuit).boite([XD, 1.02, -0.36], [0.09, 1.02, 0.09], 0.022).en(M.acier).boite([XD, 0.02, -0.36], [0.16, 0.02, 0.16], 0.008).en(M.nuit).boite([XD, 1.86, 0.0], [0.07, 0.07, 0.40], 0.018); F.en(M.usine).cyl([XD, 1.60, ZT], 0.15, 0.10).en(M.ambre).cyl([XD, 1.73, ZT], 0.115, 0.035).en(M.usine).tour([XD, 1.42, ZT], [[0, -0.09], [0.045, -0.09], [0.13, 0.09], [0, 0.09]], { ch: 0.006 });
  G.sur(P('filet')).en(M.soupe).cyl([0, -0.5, 0], 0.036, 0.5, { ch: 0 });

  // ── les barquettes : distributeur, tapis, presse à sceller, tunnel
  convoyeur(F, G, P('tapis'), { x0: 1.92, x1: 12.4, z: ZT, y: YT, hw: HW, pieds: 2.2, pied0: 0.35, bout: [true, false] });
  const bac = () => { G.en(M.poli).boite([0, 0.012, 0], [0.27, 0.012, 0.20], 0.006); for (const s of [-1, 1]) G.boite([s * 0.285, 0.062, 0], [0.014, 0.058, 0.215], 0.006).boite([0, 0.062, s * 0.215], [0.29, 0.058, 0.014], 0.006).boite([0, 0.120, s * 0.235], [0.325, 0.006, 0.022], 0.003).boite([s * 0.305, 0.120, 0], [0.022, 0.006, 0.225], 0.003); };
  for (let i = 0; i < 11; i++) { G.sur(P('bac' + i)).marque(11); bac(); if (i > 0 && i <= PRESSE) for (let v = 0; v < 4; v++) { G.sur(P(`plat${i}.${v}`)).marque(12).en(M.soupe).boite([0, 0, 0], [0.268, 0.030, 0.198], 0.012); const r = hasard(55 + v * 917); for (let k = 0; k < 10; k++) G.en([M.racine, M.fruit, M.verdure, M.parchemin][(k + v) % 4]).dans([((k % 5) - 2 + 0.7 * (r() - 0.5)) * 0.098, 0.028, (k < 5 ? -0.085 : 0.085) + 0.09 * (r() - 0.5)], [0.4 * r(), 3 * r(), 0.4 * r()], () => G.boite([0, 0, 0], [0.028 + 0.014 * r(), 0.018, 0.026], 0.010)); } if (i >= PRESSE) { G.sur(P('film' + i)).marque(13).en(M.poli).boite([0, 0.134, 0], [0.322, 0.009, 0.252], 0.005); G.en(M.ambre).boite([0, 0.145, 0], [0.060, 0.004, 0.250], 0.002); G.en(M.nuit).boite([0.18, 0.145, 0], [0.075, 0.004, 0.13], 0.002); } }
  F.sur(0); for (const a of [-1, 1]) for (const b of [-1, 1]) F.en(M.clair).boite([X0 + a * 0.36, 1.32, ZT + b * 0.285], [0.020, 0.52, 0.020], 0.006); F.en(M.nuit).boite([X0, 1.93, ZT], [0.41, 0.15, 0.33], 0.03).en(M.ambre).boite([X0, 1.93, ZT + 0.333], [0.28, 0.035, 0.006], 0.004); for (const b of [-1, 1]) F.en(M.nuit).boite([X0, 0.83, ZT + b * (HW + 0.075)], [0.40, 0.075, 0.03], 0.012);
  G.sur(P('pile')); for (let k = 0; k < 9; k++) G.dans([0, k * 0.092, 0], () => bac());
  const XP = X0 + PRESSE * PAS; for (const s of [-1, 1]) for (const z of [-1, 1]) F.sur(0).en(M.poli).cyl([XP + s * 0.42, 1.36, ZT + z * 0.44], 0.030, 0.64); F.en(M.nuit).boite([XP, 2.02, ZT], [0.53, 0.10, 0.54], 0.035).en(M.canon).boite([XP, 0.70, ZT], [0.53, 0.035, 0.54], 0.012); F.en(M.ambre).cyl([XP, 2.24, ZT], 0.17, 0.14); F.en(M.neon).boite([XP, 2.02, ZT + 0.543], [0.34, 0.012, 0.004], 0.002); F.en(M.orange).boite([XP + 0.44, 2.02, ZT + 0.543], [0.022, 0.022, 0.005], 0.003);
  G.sur(P('presse')).en(M.ambre).boite([0, 0.16, 0], [0.47, 0.065, 0.49], 0.022).en(M.usine).boite([0, 0.055, 0], [0.33, 0.050, 0.26], 0.012).en(M.four).boite([0, 0.100, 0], [0.340, 0.010, 0.270], 0.004).en(M.blindage).cyl([0, 0.55, 0], 0.065, 0.36);
  const xt = (TUN[0] + TUN[1]) / 2, lt = (TUN[1] - TUN[0]) / 2; F.sur(0); for (const s of [-1, 1]) F.en(M.clair).boite([xt, 0.98, ZT + s * 0.52], [lt, 0.40, 0.06], 0.025); F.en(M.nuit).boite([xt, 1.44, ZT], [lt, 0.085, 0.585], 0.035); for (const x of [-0.66, 0, 0.66]) { F.en(M.blindage).boite([xt + x, 1.535, ZT - 0.06], [0.28, 0.018, 0.40], 0.012); for (const a of [-0.24, 0.24]) for (const b of [-0.42, 0.30]) F.vis([xt + x + a, 1.553, ZT + b], 0.014); } for (const x of [-0.95, 0.95]) F.en(M.poli).cyl([xt + x, 1.60, ZT + 0.46], 0.014, 0.075); F.en(M.poli).tuyau([[xt - 0.95, 1.67, ZT + 0.46], [xt + 0.95, 1.67, ZT + 0.46]], 0.016); F.en(M.verre).boite([xt, 1.05, ZT + 0.584], [0.66, 0.15, 0.006], 0.004); F.en(M.four).boite([xt, 1.05, ZT + 0.588], [0.60, 0.012, 0.004], 0.002).boite([xt, 0.95, ZT + 0.588], [0.60, 0.012, 0.004], 0.002); F.en(M.nuit); for (const s of [-1, 1]) F.boite([xt + s * lt, 1.42, ZT], [0.035, 0.13, 0.60], 0.02).boite([xt + s * lt, 0.95, ZT + 0.54], [0.035, 0.42, 0.075], 0.02).boite([xt + s * lt, 0.95, ZT - 0.54], [0.035, 0.42, 0.075], 0.02); for (const x of [-0.6, 0, 0.6]) F.en(M.acier).cyl([xt + x, 1.58, ZT], 0.11, 0.06).en(M.canon).cyl([xt + x, 1.66, ZT], 0.085, 0.03); F.en(M.ambre).boite([xt, 1.44, ZT + 0.59], [0.82, 0.026, 0.005], 0.003);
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
    for (let i = 0; i < 11; i++) { const x = X0 + i * PAS + av; let y = YT; if (i === 0) y = Math.max(YT, YT + 0.38 - 4.9 * (f * 2) ** 2); const m = mat.pos(x, y, ZT); E.met(P('bac' + i), m); if ((i > 1 && i <= PRESSE) || (i === 1 && f > 0.13)) E.met(P(`plat${i}.${(((i - k0) % 4) + 4) % 4}`), mat.pos(x, y + mix(-0.005, 0.062, i > 1 ? 1 : plein), ZT)); if (i > PRESSE || (i === PRESSE && f > 0.24)) E.met(P('film' + i), m); }
    E.met(P('pile'), mat.pos(X0, YT + 0.38 + 0.092 * (1 - souple(ph(f, 0.10, 0.45))), ZT));
    const ba = souple(ph(f, 0.06, 0.24)) * (1 - souple(ph(f, 0.40, 0.58))); E.met(P('presse'), mat.pos(XP, mix(1.30, YT + 0.145, ba), ZT));
    if (f > 0.10 && f < 0.52) { const h = 1.34, b = YT + 0.03 + 0.06 * plein, t0 = Math.max(b, h - 4.9 * ((f - 0.10) * 2) ** 2 * 3), t1 = f > 0.46 ? h - 4.9 * ((f - 0.46) * 2) ** 2 * 8 : h; if (t1 > t0) E.met(P('filet'), mat.mul(mat.pos(XD, t1, ZT), mat.ech(1 + 0.12 * onde(s, 40), t1 - t0, 1 + 0.12 * onde(s, 33)))); }
    // lumières
    E.lampe([XK, 0.42, ZK + 0.9], 1.6, FEU, 1.7 + 0.12 * onde(s, 12), 0.5); E.lampe([XK - 0.75, 2.75, ZK + 0.95], 3.0, FROID, 3.9, 0.10); E.lampe([XP, 0.95, ZT + 0.35], 1.0, FEU, 1.0 * ba, 0.3); E.lampe([xt, 1.02, ZT + 0.95], 1.3, FEU, 0.8, 0.3);
    for (const [x, y, z, r, p] of [[-6.2, 3.0, 1.1, 3.6, 3.0], [-3.0, 3.3, 1.2, 3.6, 3.6], [XK + 0.3, 3.5, 2.0, 4.0, 4.4], [3.7, 3.0, 1.6, 3.4, 4.0], [7.2, 3.0, 1.5, 3.6, 3.4]]) E.lampe([x, y, z], r, FROID, p, 0);
    E.chaleur([XK, 2.0, ZK], 0.7, 0.35);
  }
  const VAP = [0.62, 0.66, 0.70];
  return {
    T, cible: [1.45, 1.42, -0.05], ech: 0.0106, fixe: F.fini(), mobile: G.fini(), sol, neon: [2.344, -2.8], cle: { dir: [-0.42, 0.86, 0.46], col: [3.2, 3.35, 3.55] }, boite: [-9.4, 10.6, 4.5, -3.4, 3.4], teinte: [0.022, 0.032, 0.044], expo: 1.0,
    flaques: new Float32Array([-6.0, 1.0, 2.6, 0.85, -2.6, 1.1, 2.6, 0.95, XK, 1.5, 2.8, 1.0, 4.6, 1.2, 2.8, 1.0, 8.0, 0.9, 2.4, 0.85, 0.13, 0, 0, 0]),
    etincelles: new Float32Array(0),
    fumees: fumees(T, [{ t0: 0, t1: T, n: 130, o: (t, r) => { const a = r() * TAU, d = 0.85 * Math.sqrt(r()); return [XK + d * Math.cos(a), YS + 0.10, ZK + d * Math.sin(a)]; }, v: (t, r) => [(r() - 0.5) * 0.25, 0.65 + 0.3 * r(), (r() - 0.5) * 0.2], vie: 2.4, r0: 0.10, r1: 0.55, monte: 0.32, frein: 1.4, col: VAP, a: 0.085 },
      ...[0, 1, 2, 3].map((k) => ({ t0: k * 2 + 0.55, t1: k * 2 + 1.0, n: 16, o: (t, r) => [XP + (r() - 0.5) * 0.7, YT + 0.2, ZT + (r() > 0.5 ? 0.3 : -0.3)], v: (t, r) => [(r() - 0.5) * 1.2, 0.35, (r() - 0.35) * 1.2], vie: 1.1, r0: 0.05, r1: 0.34, monte: 0.25, frein: 2.4, col: VAP, a: 0.16 })),
      { t0: 0, t1: T, n: 46, o: (t, r) => [r() > 0.5 ? TUN[1] + 0.06 : TUN[0] - 0.06, 1.22, ZT + (r() - 0.5) * 0.7], v: (t, r) => [(r() - 0.5) * 0.4, 0.35, (r() - 0.3) * 0.3], vie: 1.6, r0: 0.06, r1: 0.36, monte: 0.28, frein: 1.8, col: VAP, a: 0.10 }]), pose,
  };
}
