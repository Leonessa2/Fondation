// La cale : là où le mécha dort, se charge et s'élance. Une chambre blindée taillée dans la roche, un chariot de levage qui le porte, deux postes de service, et le sas dessous.
// Repère des pièces fixes : au sol, à l'axe, au milieu de la profondeur du puits ; x à droite, y en haut, z vers l'œil ; une unité vaut une case (2 m).
import { Atelier, T, cycle, ngone, sur } from './cine-atelier.js';
import { tuyau } from './cine-pieces.js';
import { plaque, verin, insigne } from './cine-blindage.js';
import { PI, cl, mel, lis, h1, pose, fois, point, moins, plus, coude, os, etire, rail } from './gestes.js';
import { norme } from './moteur.js';
import { AXE, SOL, CALE, MECHA, RETENUE } from './regles.js';
import { VUES } from './envol-vues.js';
const fait = (f) => () => { const m = new Atelier(); f(m); return m.fini(); }, X = (x) => x - AXE, Y = (y) => SOL - y, ZP = -3.2;
/** Les temps forts du réveil, en secondes : tout ce qui bouge, sonne ou s'éclaire les lit ici. */
export const ACTES = { branche: 0.34, yeux: 0.66, debranche: 1.08, foreuse: 1.20, avance: 1.26, arrete: MECHA.sas, cede: MECHA.lache - 0.16, lache: MECHA.lache, lampe: 3.16 };
/** Les cotes : demi-largeur, plafond, fond ; les rails, et les deux places du chariot en profondeur (à quai, prêt à tomber). */
const LX = 2.86, HB = 3.62, ZF = -2.80, RAIL = 0.92, DOCK = -4.72, SORTIE = -3.30;
/** Où se tient le chariot, en profondeur : au fond quand il charge, à l'aplomb du sas quand il lâche. */
export const zQuai = (R, m) => (m.mode === 'amarre' ? mel(SORTIE, DOCK, lis(0.62, 1.40, m.temps)) : m.mode === 'eveil' || m.mode === 'repos' || m.mode === 'ouvre' ? mel(DOCK, SORTIE, lis(ACTES.avance, ACTES.arrete, m.mode === 'eveil' ? m.temps : -9)) : SORTIE);
/** Le chariot soulève sa charge avant de rouler : 0, il est posé ; 1, il pend aux pinces. */
export const porte = (m) => (m.mode === 'eveil' ? lis(ACTES.avance - 0.14, ACTES.avance + 0.06, m.temps) * (1 - lis(ACTES.lache + 0.25, ACTES.lache + 0.7, m.temps)) : 0);
/** Une bande plate le long de z : le profil est donné en [profondeur, hauteur], de x0 à x1. */
const travers = (m, L, x0, x1, mat, o) => m.dans({ a: -PI / 2 }, () => m.profil(L, -x1, -x0, mat, o));
/** Un contour fermé ou ouvert, fait de caissons : e épaisseur, d demi-profondeur. */
const cadreDe = (P, f) => { for (let i = 0; i < P.length - 1; i++) { const [a, b] = [P[i], P[i + 1]], l = Math.hypot(b[0] - a[0], b[1] - a[1]) / 2; f((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, Math.atan2(b[1] - a[1], b[0] - a[0]), l, i); } };
const octo = (w, y0, y1, c) => [[-w, y0 + c], [-w, y1 - c], [-w + c, y1], [w - c, y1], [w, y1 - c], [w, y0 + c]];

/* ——— La chambre ——— */
export const chambre = fait((m) => {
  // les flancs, la pente du haut, le plafond : la tôle de fond, sombre ; les panneaux viennent dessus
  T.forEach((s) => { m.boite([s * (LX + 0.10), 1.45, -0.12], [0.08, 1.46, 2.68], 6, { b: 0 }); m.dans({ p: [s * 2.55, 3.28, -0.12], i: s * -PI / 4 }, () => m.boite([0, 0.10, 0], [0.54, 0.06, 2.68], 6, { b: 0 })); });
  m.boite([0, HB + 0.12, -0.12], [2.24, 0.07, 2.68], 6, { b: 0 });
  // trois travées par flanc : la plinthe, la tôle basse, le panneau du milieu, la pente
  [1.55, 0.05, -1.45].forEach((z, k) => T.forEach((s) => {
    sur(m, [s * (LX + 0.02), 0, z], [-s, 0, 0], () => {
      plaque(m, 0.60, 0.34, 0.07, 11, { y: 0.62, c: 0.10 }); m.boite([0, 0.13, 0.05], [0.64, 0.10, 0.05], 22, { b: 0.012 });
      if (k === 1) { plaque(m, 0.60, 0.70, 0.05, 6, { y: 1.72, c: 0.12, boulons: 0 }); }
      else if ((k === 0) === (s > 0)) { plaque(m, 0.60, 0.70, 0.07, 5, { y: 1.72, c: 0.14 }); m.boite([0, 1.72, 0.085], [0.40, 0.48, 0.012], 6, { b: 0.005 }); for (let i = 0; i < 7; i++) m.dans({ p: [0, 1.36 + i * 0.12, 0.105] }, () => m.boite([0, 0, 0], [0.36, 0.036, 0.022], 13, { b: 0.006, t: [0, 0.6] })); }
      else { plaque(m, 0.60, 0.70, 0.07, 5, { y: 1.72, c: 0.14 }); m.boite([0, 1.98, 0.09], [0.34, 0.24, 0.030], 6, { b: 0.012 }); m.boite([0, 1.98, 0.122], [0.29, 0.19, 0.006], 8, { b: 0 }); for (let i = 0; i < 6; i++) { const l = [0.20, 0.13, 0.23, 0.09, 0.17, 0.21][i]; m.boite([-0.25 + l, 2.12 - i * 0.052, 0.130], [l, 0.007, 0.002], i === 3 ? 14 : 7, { b: 0 }); } m.boite([0, 1.46, 0.09], [0.34, 0.14, 0.030], 9, { b: 0.012 }); for (let i = 0; i < 4; i++) m.cyl([-0.24 + i * 0.16, 1.46, 0.11], [-0.24 + i * 0.16, 1.46, 0.16], 0.040, 0.032, 8, i === 1 ? 14 : 13, { bi: 0.15 }); }
    });
    m.dans({ p: [s * 2.55, 3.28, z], i: s * -PI / 4 }, () => { m.boite([0, 0.02, 0], [0.38, 0.035, 0.58], 5, { b: 0.016 }); m.boite([0, -0.020, 0], [0.24, 0.012, 0.40], 23, { b: 0 }); });
    m.boite([s * 1.58, HB + 0.03, z], [0.42, 0.030, 0.58], 11, { b: 0.012 });
  }));
  // le long des flancs : une conduite rigide et ses colliers, sous la pente
  T.forEach((s) => { tuyau(m, [[s * 2.70, 2.62, -2.70], [s * 2.70, 2.62, 2.30]], 0.065, s > 0 ? 13 : 15, 10); [-1.9, -1.0, 0.45, 1.2, 1.95].forEach((z) => m.boite([s * 2.74, 2.62, z], [0.10, 0.085, 0.035], 6, { b: 0.008 })); });
  // le fond : quatre pans autour de la niche du mécha
  const Z = ZF; T.forEach((s) => { m.boite([s * 2.24, 1.80, Z - 0.10], [0.68, 1.82, 0.10], 6, { b: 0 }); }); m.boite([0, 3.52, Z - 0.10], [2.86, 0.24, 0.10], 6, { b: 0 }); m.boite([0, 0.06, Z - 0.10], [1.60, 0.12, 0.10], 6, { b: 0 });
  // l'encadrement de la niche : un anneau de caissons, bridé à chaque coin
  const O = octo(1.48, 0.16, 3.30, 0.46); cadreDe([[-1.48, 0.0], ...O, [1.48, 0.0]], (x, y, i, l, k) => m.dans({ p: [x, y, Z + 0.06], i }, () => { m.boite([0, 0.02, 0], [l * 1.02, 0.115, 0.17], k % 2 ? 11 : 5, { b: 0.030 }); m.boite([0, 0.02, 0.172], [l * 0.72, 0.050, 0.014], 6, { b: 0.006 }); })); O.forEach(([x, y]) => { m.cyl([x, y, Z + 0.10], [x, y, Z + 0.27], 0.155, 0.140, 8, 6, { bi: 0.10 }); m.cyl([x, y, Z + 0.26], [x, y, Z + 0.295], 0.085, 0.078, 6, 13, { bi: 0.1 }); });
  // le dedans de la niche : le mur du fond, ses nervures, la crémaillère où le chariot vient s'arrimer
  const F = -3.42; m.boite([0, 1.74, F - 0.05], [1.62, 1.80, 0.05], 6, { b: 0 }); T.forEach((s) => { m.boite([s * 1.55, 1.74, (Z + F) / 2], [0.06, 1.80, 0.36], 6, { b: 0 }); m.boite([s * 1.02, 1.70, F + 0.05], [0.30, 1.40, 0.050], 5, { b: 0.020 }); for (let i = 0; i < 4; i++) m.boite([s * 1.02, 0.62 + i * 0.72, F + 0.115], [0.23, 0.24, 0.018], i === 2 ? 23 : 11, { b: 0.008 }); }); m.boite([0, 3.40, (Z + F) / 2], [1.60, 0.05, 0.36], 6, { b: 0 });
  T.forEach((s) => m.boite([s * 0.40, 1.70, F + 0.08], [0.075, 1.62, 0.080], 9, { b: 0.018 })); for (let i = 0; i < 12; i++) m.boite([0, 0.22 + i * 0.27, F + 0.04], [0.34, 0.045, 0.045], 13, { b: 0.012 });
  // de part et d'autre : l'armoire, l'écran de contrôle, les gaines verticales
  T.forEach((s) => sur(m, [s * 2.22, 0, Z], [0, 0, 1], () => {
    m.boite([0, 0.74, 0.16], [0.46, 0.70, 0.16], 5, { b: 0.030 }); plaque(m, 0.36, 0.44, 0.035, 11, { y: 0.86, c: 0.07, cadre: 1 }); m.boite([0, 0.86, 0.33], [0.36, 0.44, 0.022], 11, { b: 0.012 }); for (let i = 0; i < 6; i++) m.boite([0, 0.60 + i * 0.075, 0.356], [0.27, 0.020, 0.012], 6, { b: 0 }); m.boite([0.24, 1.14, 0.362], [0.050, 0.075, 0.016], 9, { b: 0.006 }); m.boite([0, 0.12, 0.33], [0.42, 0.055, 0.012], 22, { b: 0 });
    m.dans({ p: [0, 1.80, 0.14] }, () => { m.boite([0, 0, 0], [0.43, 0.30, 0.11], 6, { b: 0.030 }); m.boite([0, 0.02, 0.112], [0.35, 0.21, 0.008], 8, { b: 0 }); for (let i = 0; i < 14; i++) { const h = 0.012 + 0.045 * (0.5 + 0.5 * Math.sin(i * 1.9) * Math.cos(i * 0.7)); m.boite([-0.29 + i * 0.024, -0.135 + h, 0.122], [0.006, h, 0.002], 7, { b: 0 }); } for (let i = 0; i < 5; i++) m.boite([-0.29 + [0.10, 0.07, 0.12, 0.05, 0.09][i], 0.17 - i * 0.034, 0.122], [[0.10, 0.07, 0.12, 0.05, 0.09][i], 0.005, 0.002], 7, { b: 0 }); cycle(10, (i, a) => { if (i < 7) m.dans({ p: [0.20, 0.04, 0.122], i: a }, () => m.boite([0.105, 0, 0], [0.010, 0.028, 0.002], i > 4 ? 14 : 7, { b: 0 })); }); m.boite([0.20, 0.04, 0.122], [0.045, 0.007, 0.002], 7, { b: 0 }); m.boite([0.20, -0.155, 0.122], [0.10, 0.005, 0.002], 7, { b: 0 }); m.boite([0, 0.34, 0.03], [0.47, 0.045, 0.13], 9, { b: 0.014 }); });
    [-0.28, -0.08, 0.14].forEach((x, i) => { tuyau(m, [[x, 2.18, 0.12], [x, 3.30, 0.12]], [0.070, 0.050, 0.085][i], [15, 13, 5][i], 10); }); [2.46, 2.96].forEach((y) => m.boite([-0.06, y, 0.12], [0.40, 0.045, 0.115], 6, { b: 0.012 }));
  }));
  // sous le plafond : les deux rails du chariot, pendus aux membrures par leurs étriers
  T.forEach((s) => { m.boite([s * RAIL, 3.44, -0.55], [0.030, 0.105, 2.45], 9, { b: 0.006 }); m.boite([s * RAIL, 3.345, -0.55], [0.095, 0.022, 2.45], 13, { b: 0.006 }); m.boite([s * RAIL, 3.54, -0.55], [0.095, 0.022, 2.45], 6, { b: 0.006 }); [1.80, -2.90].forEach((z) => m.boite([s * RAIL, 3.40, z], [0.13, 0.13, 0.060], 22, { b: 0.012 })); });
  // le poste des batteries, à gauche : un râtelier à six logements, sa glissière, l'embase du bras
  m.dans({ p: [-LX + 0.02, 0, 0.05], a: PI / 2 }, () => { m.boite([0, 1.74, 0.13], [0.56, 0.66, 0.10], 11, { b: 0.030 }); for (let i = 0; i < 6; i++) { const x = -0.36 + (i % 3) * 0.36, y = 1.42 + Math.floor(i / 3) * 0.62; m.cyl([x, y - 0.04, 0.16], [x, y - 0.04, 0.25], 0.165, 0.165, 6, 6, { bi: 0.06 }); m.cyl([x, y - 0.04, 0.22], [x, y - 0.04, 0.252], 0.125, 0.125, 6, i === 4 ? 6 : 7, { bi: 0 }); m.boite([x, y + 0.20, 0.235], [0.10, 0.020, 0.012], i === 4 ? 14 : 13, { b: 0 }); } m.boite([0, 2.46, 0.16], [0.60, 0.07, 0.13], 22, { b: 0.012 }); });
  m.boite([-2.72, 2.46, -0.92], [0.16, 0.20, 0.22], 6, { b: 0.030 }); m.cyl([-2.60, 2.46, -0.92], [-2.42, 2.46, -0.92], 0.150, 0.130, 14, 5, { bi: 0.12 });
  // le poste des fluides, à droite : la cuve sanglée, sa vanne, le fourreau de la perche
  m.dans({ p: [2.52, 0, 0.72] }, () => { m.cyl([0, 0.42, 0], [0, 1.86, 0], 0.27, 0.27, 14, 5, { bi: 0.06 }); m.cyl([0, 1.86, 0], [0, 2.02, 0], 0.26, 0.12, 14, 13, { bi: 0.1 }); [0.62, 1.14, 1.66].forEach((y) => m.cyl([0, y - 0.045, 0], [0, y + 0.045, 0], 0.300, 0.300, 14, y > 1 && y < 1.5 ? 22 : 6, { bi: 0.1 })); m.boite([0, 0.30, 0], [0.32, 0.12, 0.32], 6, { b: 0.020 }); m.boite([0.18, 1.10, 0], [0.14, 0.10, 0.34], 6, { b: 0.012 }); tuyau(m, [[0, 2.00, 0], [0, 2.20, 0], [0, 2.20, -1.15], [0.05, 1.62, -1.15]], 0.050, 15, 8); });
  m.boite([2.74, 1.42, -0.43], [0.16, 0.28, 0.28], 6, { b: 0.030 }); m.cyl([2.66, 1.42, -0.43], [1.96, 1.42, -0.43], 0.165, 0.150, 14, 5, { bi: 0.06 }); m.cyl([2.02, 1.42, -0.43], [1.90, 1.42, -0.43], 0.200, 0.200, 14, 6, { bi: 0.12 }); T.forEach((s) => verin(m, [2.66, 1.42 - 0.24, -0.43 + s * 0.20], [2.02, 1.42 - 0.15, -0.43 + s * 0.14], 0.035, { k: 0.8 }));
});
/** Une membrure : la côte d'acier qui fait le tour de la chambre ; sa rampe s'allume à part. */
export const membrure = fait((m) => {
  const P = [[2.80, 0.02], [2.80, 2.80], [2.12, 3.48], [-2.12, 3.48], [-2.80, 2.80], [-2.80, 0.02]];
  cadreDe(P, (x, y, i, l, k) => m.dans({ p: [x, y, 0], i }, () => { m.boite([0, -0.03, 0], [l * 1.01, 0.135, 0.150], 6, { b: 0.026 }); m.boite([0, 0.115, 0], [l * 0.90, 0.020, 0.105], k === 2 ? 6 : 5, { b: 0.008 }); if (k !== 2) { m.boite([0, 0.055, 0.152], [l * 0.80, 0.040, 0.012], 5, { b: 0.006 }); m.boite([0, 0.055, 0.166], [l * 0.74, 0.016, 0.006], 7, { b: 0 }); } else T.forEach((s) => { m.boite([s * 1.60, 0.055, 0.152], [0.34, 0.040, 0.012], 5, { b: 0.006 }); m.boite([s * 1.60, 0.055, 0.166], [0.30, 0.016, 0.006], 7, { b: 0 }); }); }));
  P.slice(1, 5).forEach(([x, y]) => { m.cyl([x * 0.985, y - 0.02, -0.17], [x * 0.985, y - 0.02, 0.18], 0.150, 0.140, 8, 6, { bi: 0.1 }); m.cyl([x * 0.985, y - 0.02, 0.175], [x * 0.985, y - 0.02, 0.205], 0.080, 0.072, 6, 13, { bi: 0.1 }); }); T.forEach((s) => { m.boite([s * 2.72, 0.10, 0], [0.24, 0.10, 0.22], 9, { b: 0.024, t: [0.25, 0.10] }); T.forEach((t) => m.cyl([s * 2.60, 0.19, t * 0.13], [s * 2.60, 0.225, t * 0.13], 0.034, 0.030, 6, 13, { bi: 0.1 })); });
});

/* ——— Le portique : deux piles et un linteau, ancrés dans la roche ; les mâchoires du sas glissent derrière ——— */
export const portique = fait((m) => {
  const Z = 3.14;
  T.forEach((s) => {
    const L = (k) => [[2.93, -0.28], [2.93, 0.02], [3.10, 0.24], [3.66, 0.24], [3.84, 0.06], [3.84, -0.28]].map(([x, z]) => [s * (3.38 + (x - 3.38) * k), Z + z * k]);
    m.dalle(L(1), -1.52, 3.98, 6, { b: 0.030 }); m.dalle(L(1.05), -1.60, -1.30, 9, { b: 0.030 }); m.dalle(L(1.05), 3.72, 4.00, 5, { b: 0.030 });
    // le blindage de la pile, en trois plaques ; entre elles, la gorge du vérin
    sur(m, [s * 3.38, 0, Z + 0.24], [0, 0, 1], () => { plaque(m, 0.27, 0.56, 0.055, 5, { y: 2.98, c: 0.09 }); plaque(m, 0.27, 0.62, 0.055, 11, { y: 0.52, c: 0.09 }); plaque(m, 0.27, 0.34, 0.055, 5, { y: -0.84, c: 0.09 }); m.boite([0, 1.76, 0.004], [0.24, 0.56, 0.012], 6, { b: 0 }); m.cyl([0, 1.28, 0.05], [0, 1.86, 0.05], 0.085, 0.085, 12, 9, { bi: 0.08 }); m.cyl([0, 1.84, 0.05], [0, 2.24, 0.05], 0.045, 0.045, 10, 13, { bi: 0 }); T.forEach((t) => { m.boite([0, 1.76 + t * 0.50, 0.05], [0.13, 0.055, 0.075], 6, { b: 0.014 }); m.boite([t * 0.185, 1.76, 0.030], [0.020, 0.46, 0.014], 7, { b: 0 }); }); m.boite([0, 0.52, 0.062], [0.17, 0.44, 0.010], 6, { b: 0.004 }); for (let i = 0; i < 4; i++) m.boite([0, 0.22 + i * 0.20, 0.080], [0.145, 0.060, 0.016], 13, { b: 0.008 }); m.boite([0, -0.84, 0.066], [0.17, 0.090, 0.008], 22, { b: 0 }); });
    m.boite([s * 3.38, 4.05, Z - 0.06], [0.20, 0.07, 0.16], 6, { b: 0.020 }); m.cyl([s * 3.38, 4.10, Z - 0.06], [s * 3.38, 4.24, Z - 0.06], 0.095, 0.075, 10, 14, { bi: 0.15 });
  });
  // le linteau : une poutre à pans, trois plaques, deux projecteurs encastrés
  const P = [[Z - 0.62, 2.82], [Z - 0.06, 2.74], [Z + 0.16, 2.94], [Z + 0.16, 3.62], [Z + 0.02, 3.80], [Z + 0.02, 3.97], [Z - 0.62, 3.97]]; travers(m, P, -2.95, 2.95, 6, { b: 0.030 });
  sur(m, [0, 0, Z + 0.16], [0, 0, 1], () => {
    T.forEach((s) => {
      m.profil([[s * 0.92, 2.98], [s * 1.30, 2.98], [s * 1.30, 3.58], [s * 0.76, 3.58], [s * 0.76, 3.20]], 0, 0.06, 5, { b: 0.018 }); plaque(m, 0.66, 0.28, 0.06, 5, { x: s * 2.20, y: 3.28, c: 0.10 });
      m.boite([s * 1.42, 3.28, 0.010], [0.075, 0.29, 0.030], 9, { b: 0.012 }); m.boite([s * 2.20, 3.28, 0.066], [0.50, 0.155, 0.012], 6, { b: 0.005 }); for (let i = 0; i < 9; i++) m.boite([s * 2.20 + (i - 4) * 0.108, 3.28, 0.086], [0.030, 0.125, 0.016], 11, { b: 0.005 });
      // le projecteur : son sabot, sa cuvette, son verre
      m.boite([s * 1.05, 2.88, 0.10], [0.20, 0.115, 0.14], 9, { b: 0.030 }); m.boite([s * 1.05, 2.79, 0.12], [0.145, 0.030, 0.095], 6, { b: 0.008 }); m.boite([s * 1.05, 2.758, 0.12], [0.115, 0.008, 0.070], 7, { b: 0 });
    });
    m.profil([[-0.62, 3.20], [-0.46, 2.92], [0.46, 2.92], [0.62, 3.20], [0.62, 3.62], [0.50, 3.74], [-0.50, 3.74], [-0.62, 3.62]], 0, 0.11, 11, { b: 0.030 }); m.dans({ p: [0, 3.36, 0] }, () => insigne(m, 0.24, 0.115, 1)); m.boite([0, 3.03, 0.115], [0.34, 0.022, 0.010], 7, { b: 0 });
  });
  m.boite([0, 3.90, Z + 0.03], [2.90, 0.050, 0.012], 22, { b: 0 });
});
/** Une mâchoire du sas, vue de tranche : le nez à x = 0, le dessus à y = 0, l'avant vers z. s = 1 : la droite, à une dent ; s = -1 : la gauche, à deux dents. */
export const machoire = (s) => fait((m) => {
  const L = s > 0 ? [[3.3, 0], [0.10, 0], [0.10, -0.36], [-0.30, -0.44], [-0.30, -0.78], [0.10, -0.86], [0.10, -1.22], [3.3, -1.22]] : [[-3.3, 0], [-0.02, 0], [-0.02, -0.34], [-0.36, -0.42], [-0.36, -0.80], [-0.02, -0.88], [-0.02, -1.22], [-3.3, -1.22]], Z = 2.60;
  m.profil(s > 0 ? L : L.slice().reverse(), -2.75, Z, 6, { b: 0.035 });
  // deux blindages en chevron, la barre de verrouillage dans sa gorge, le nez rayé
  const B = (a, b, y0, y1, k) => [[a + k, y0], [b + k, y0], [b, y1], [a, y1]].map(([x, y]) => [s * x, y]), pan = (Q, z, mat, b = 0.022) => m.profil(Q, Z, Z + z, mat, { b });
  for (const [y0, y1, k] of [[-0.50, -0.07, -0.16], [-0.72, -1.15, -0.16]]) { pan(B(0.98, 1.78, y0, y1, k), 0.10, 5); pan(B(1.88, 3.10, y0, y1, k), 0.10, 11); if (s < 0) pan(B(0.56, 0.88, y0, y1, k), 0.07, 9); }
  if (s > 0) { for (const y of [-0.29, -0.93]) { m.boite([0.62, y, Z + 0.02], [0.235, 0.215, 0.030], 5, { b: 0.020 }); m.boite([0.62, y, Z + 0.052], [0.205, 0.185, 0.008], 6, { b: 0 }); } m.boite([0.30, -0.61, Z + 0.09], [0.070, 0.175, 0.120], 9, { b: 0.024 }); } else { m.boite([-0.46, -0.61, Z + 0.09], [0.115, 0.185, 0.130], 9, { b: 0.026 }); m.boite([-0.46, -0.61, Z + 0.222], [0.075, 0.125, 0.008], 6, { b: 0 }); }
  m.boite([s * 1.85, -0.61, Z + 0.015], [1.45, 0.085, 0.020], 6, { b: 0 }); m.cyl([s * (s > 0 ? 1.0 : 0.62), -0.61, Z + 0.055], [s * 3.2, -0.61, Z + 0.055], 0.052, 0.052, 12, 13, { bi: 0 }); (s > 0 ? [1.16, 2.62] : [1.02, 1.80, 2.62]).forEach((x) => m.boite([s * x, -0.61, Z + 0.055], [0.075, 0.105, 0.080], 6, { b: 0.016 }));
  [[1.24, 1], [2.36, 1]].forEach(([x, w]) => T.forEach((t) => { m.boite([s * (x + 0.08), -0.61 + t * 0.32, Z + 0.105], [0.22 * w, 0.085, 0.012], 6, { b: 0.005 }); for (let i = -2; i <= 2; i++) m.boite([s * (x + 0.08) + i * 0.082, -0.61 + t * 0.32, Z + 0.120], [0.022, 0.062, 0.010], 13, { b: 0 }); }));
  m.boite([s * 0.44, -0.24, Z + 0.02], [0.035, 0.14, 0.022], 7, { b: 0 }); m.boite([s * 0.44, -0.98, Z + 0.02], [0.035, 0.14, 0.022], 7, { b: 0 });
  for (const z of [-1.7, 1.75]) { m.cyl([s * 0.8, 0.045, z], [s * 2.2, 0.045, z], 0.055, 0.055, 14, 15, { bi: 0 }); m.cyl([s * 1.9, 0.05, z], [s * 3.1, 0.05, z], 0.095, 0.095, 16, 6, { bi: 0.1 }); }
});
/** Le pêne : une barre d'acier qui traverse le joint ; sa crémaillère le tire dans la mâchoire de droite. Origine : le joint, à mi-hauteur ; il pointe vers la gauche. */
export const pene = fait((m) => {
  m.cyl([-0.60, 0, 0], [1.10, 0, 0], 0.120, 0.120, 16, 13, { bi: 0 }); m.cyl([-0.60, 0, 0], [-0.70, 0, 0], 0.120, 0.082, 16, 6, { bi: 0.1 }); [-0.52, 0.02].forEach((x) => m.cyl([x - 0.030, 0, 0], [x + 0.030, 0, 0], 0.130, 0.130, 16, 6, { bi: 0.1 })); m.cyl([-0.22, 0, 0], [-0.10, 0, 0], 0.126, 0.126, 16, 22, { bi: 0 });
  T.forEach((t) => { m.boite([0.72, t * 0.112, 0], [0.40, 0.022, 0.060], 6, { b: 0 }); for (let i = 0; i < 11; i++) m.boite([0.35 + i * 0.074, t * 0.142, 0], [0.018, 0.018, 0.055], 6, { b: 0 }); });
});
/** L'engrenage qui mène la crémaillère. Il tourne autour de z. */
export const engrenage = fait((m) => { m.cyl([0, 0, -0.06], [0, 0, 0.06], 0.175, 0.175, 14, 6, { bi: 0.06 }); cycle(14, (i, a) => m.dans({ i: a }, () => m.boite([0.190, 0, 0], [0.026, 0.020, 0.055], 13, { b: 0 }))); m.cyl([0, 0, 0.05], [0, 0, 0.095], 0.115, 0.105, 10, 11, { bi: 0.1 }); for (let i = 0; i < 3; i++) m.dans({ i: (i * 2 * PI) / 3 }, () => m.cyl([0.068, 0, 0.09], [0.068, 0, 0.110], 0.024, 0.020, 6, 13, { bi: 0 })); m.cyl([0, 0, 0.09], [0, 0, 0.125], 0.034, 0.028, 6, 14, { bi: 0 }); });

/* ——— Le chariot de levage : il porte le mécha par les épaules et par les reins. Origine : au sol, à l'axe du mécha ——— */
export const chariot = fait((m) => {
  m.boite([0, 3.19, -0.42], [0.78, 0.085, 0.60], 5, { b: 0.030 }); m.boite([0, 3.29, -0.42], [0.46, 0.055, 0.42], 6, { b: 0.014 }); T.forEach((s) => { m.boite([s * RAIL, 3.17, -0.42], [0.16, 0.12, 0.66], 6, { b: 0.024 }); T.forEach((t) => { m.cyl([s * RAIL - 0.16, 3.27, -0.42 + t * 0.44], [s * RAIL + 0.16, 3.27, -0.42 + t * 0.44], 0.100, 0.100, 14, 13, { bi: 0.1 }); }); m.boite([s * 0.60, 3.10, 0.195], [0.17, 0.055, 0.012], 22, { b: 0 }); m.boite([s * 0.22, 3.19, 0.185], [0.090, 0.022, 0.008], 7, { b: 0 });
    // le mât, derrière lui, et la fourche qui le prend par les reins
    m.boite([s * 0.40, 2.10, -1.42], [0.095, 1.10, 0.095], 11, { b: 0.024 }); m.boite([s * 0.40, 2.10, -1.315], [0.045, 1.02, 0.014], 13, { b: 0 }); m.boite([s * 0.52, 1.36, -0.92], [0.055, 0.090, 0.52], 6, { b: 0.018 }); m.boite([s * 0.50, 1.36, -0.42], [0.075, 0.150, 0.075], 10, { b: 0.024 }); verin(m, [s * 0.44, 1.92, -1.34], [s * 0.53, 1.44, -0.72], 0.042);
    // le tourillon où pivote la pince
    m.boite([s * 1.12, 3.12, -0.14], [0.24, 0.080, 0.15], 5, { b: 0.024 }); }); m.boite([0, 3.14, -1.30], [0.52, 0.085, 0.30], 5, { b: 0.024 }); for (const y of [2.72, 2.10, 1.50]) m.boite([0, y, -1.42], [0.32, 0.060, 0.070], 6, { b: 0.014 }); m.boite([0, 1.36, -1.36], [0.56, 0.12, 0.10], 6, { b: 0.024 });
});
/** La pince d'épaule, côté droit ; la gauche est la même, retournée. Origine : son tourillon ; elle pend. */
export const pince = fait((m) => {
  const L = [[-0.06, 0.14], [0.16, 0.12], [0.30, -0.18], [0.30, -0.86], [0.12, -1.24], [-0.20, -1.36], [-0.26, -1.22], [-0.02, -1.04], [0.08, -0.80], [0.08, -0.22], [-0.10, -0.06]]; const C = (P, z0, z1, mat, b) => { for (const Q of P) m.profil(Q, z0, z1, mat, { b }); };
  C([[L[0], L[10], L[9], L[2], L[1]], [L[9], L[8], L[3], L[2]], [L[8], L[7], L[4], L[3]], [L[7], L[6], L[5], L[4]]].map((Q) => Q.slice().reverse()), -0.130, 0.130, 11, 0.020); C([[[0.13, -0.24], [0.25, -0.24], [0.25, -0.78], [0.13, -0.78]]], -0.150, 0.150, 6, 0.010);
  m.cyl([0.04, 0.02, -0.20], [0.04, 0.02, 0.20], 0.125, 0.125, 14, 6, { bi: 0.1 }); m.dans({ p: [-0.22, -1.27, 0], i: 1.15 }, () => { m.boite([0, 0, 0], [0.13, 0.055, 0.155], 10, { b: 0.018 }); }); m.boite([0.06, -1.13, 0.135], [0.075, 0.020, 0.006], 7, { b: 0 }); m.cyl([0.36, -0.10, 0], [0.36, -0.62, 0], 0.052, 0.052, 10, 6, { bi: 0.1 }); m.cyl([0.36, -0.60, 0], [0.31, -0.98, 0], 0.028, 0.028, 8, 13, { bi: 0 }); T.forEach((t) => m.boite([0.32, t > 0 ? -0.12 : -0.96, 0], [0.075, 0.060, 0.085], 6, { b: 0.012 }));
});
/** Le bras des batteries : l'épaule, l'avant-bras, la tête. Chaque pièce part de son articulation, le long de x. */
const BRAS = [1.10, 0.92];
export const brasA = fait((m) => { m.cyl([0, 0, -0.15], [0, 0, 0.15], 0.150, 0.150, 14, 6, { bi: 0.1 }); m.profil([[0.02, -0.115], [BRAS[0], -0.075], [BRAS[0], 0.075], [0.02, 0.115]], -0.075, 0.075, 9, { b: 0.024 }); m.boite([0.52, 0, 0], [0.30, 0.040, 0.090], 6, { b: 0.010 }); m.cyl([0.18, 0.15, 0], [0.86, 0.13, 0], 0.040, 0.034, 10, 13, { bi: 0.1 }); m.cyl([BRAS[0], 0, -0.13], [BRAS[0], 0, 0.13], 0.120, 0.120, 14, 6, { bi: 0.1 }); });
export const brasB = fait((m) => { m.profil([[0.02, -0.080], [BRAS[1] - 0.10, -0.055], [BRAS[1] - 0.10, 0.055], [0.02, 0.080]], -0.055, 0.055, 9, { b: 0.018 }); m.boite([0.40, 0, 0], [0.22, 0.030, 0.068], 6, { b: 0.008 }); m.cyl([BRAS[1] - 0.12, 0, 0], [BRAS[1], 0, 0], 0.085, 0.095, 12, 6, { bi: 0.1 }); m.boite([BRAS[1] - 0.02, 0, 0], [0.050, 0.150, 0.080], 13, { b: 0.014 }); T.forEach((s) => m.boite([BRAS[1] + 0.12, s * 0.125, 0], [0.115, 0.024, 0.060], 6, { b: 0.010 })); m.boite([BRAS[1] - 0.16, 0.070, 0], [0.050, 0.012, 0.030], 7, { b: 0 }); });
/** La batterie que porte le bras, dans le sens de x. */
export const pile = fait((m) => { m.cyl([0, 0, 0], [0.10, 0, 0], 0.118, 0.118, 6, 6, { bi: 0.08 }); m.cyl([0.10, 0, 0], [0.14, 0, 0], 0.100, 0.100, 6, 7, { bi: 0 }); m.cyl([0.14, 0, 0], [0.30, 0, 0], 0.112, 0.112, 6, 5, { bi: 0.06 }); m.cyl([0.30, 0, 0], [0.34, 0, 0], 0.100, 0.100, 6, 7, { bi: 0 }); m.cyl([0.34, 0, 0], [0.42, 0, 0], 0.118, 0.090, 6, 13, { bi: 0.1 }); });
/** La perche des fluides : elle glisse dans son fourreau, vers -x. Origine : la bouche du fourreau. */
export const perche = fait((m) => { m.cyl([0.62, 0, 0], [-0.80, 0, 0], 0.088, 0.088, 14, 13, { bi: 0.02 }); [-0.10, -0.34, -0.58].forEach((x, i) => m.cyl([x - 0.030, 0, 0], [x + 0.030, 0, 0], 0.102, 0.102, 14, i === 2 ? 22 : 6, { bi: 0.1 })); m.cyl([-0.74, 0, 0], [-0.88, 0, 0], 0.150, 0.165, 12, 6, { bi: 0.12 }); m.cyl([-0.86, 0, 0], [-1.00, 0, 0], 0.120, 0.095, 12, 15, { bi: 0.1 }); cycle(3, (i, a) => m.dans({ p: [-0.88, Math.cos(a) * 0.150, Math.sin(a) * 0.150] }, () => m.boite([-0.04, 0, 0], [0.110, 0.030, 0.030], 9, { b: 0.008 }))); m.boite([-0.70, 0.115, 0], [0.050, 0.018, 0.030], 7, { b: 0 }); });

const ACIER = { uPeint: [0.150, 0.180, 0.235], uCamp: [0.62, 0.36, 0.03], uDens: 1.1, uSale: 0.35, uCoupe: 0, uNet: 1 }, FROID = [0.62, 0.86, 1.05];
/** Ce que le moteur charge : le nom, la pièce, ses couleurs. */
export const PIECES_CALE = [
  ['chambre', chambre, { ...ACIER, uLueur: [0.26, 0.56, 0.68] }], ['membrure', membrure, { ...ACIER, uLueur: FROID }], ['portique', portique, { ...ACIER, uLueur: FROID }],
  ['machoireD', machoire(1), { ...ACIER, uLueur: FROID }], ['machoireG', machoire(-1), { ...ACIER, uLueur: FROID }], ['pene', pene, ACIER], ['engrenage', engrenage, ACIER],
  ['chariot', chariot, { ...ACIER, uLueur: FROID }], ['pince', pince, { ...ACIER, uLueur: FROID }], ['brasA', brasA, { ...ACIER, uCamp: [0.62, 0.62, 0.60] }], ['brasB', brasB, { ...ACIER, uCamp: [0.62, 0.62, 0.60], uLueur: FROID }], ['pile', pile, { ...ACIER, uLueur: [0.45, 1.0, 1.2] }], ['perche', perche, { ...ACIER, uLueur: FROID }],
];

/** La cale vivante. ev : l'heure du réveil ; elle tient aussi quand le mécha dort, et quand il est dehors. */
export function cale(R, m, dt) {
  const w = R.w, s = m.sol(), yb = Y(s + CALE), E = R.M, T_ = R.T; if (s + CALE + 2 < w[1] || s - 1 > w[3]) return;
  const e = m.exo, M = m.mode, dort = M === 'repos' || M === 'ouvre', reveil = M === 'eveil', range = M === 'amarre', ev = reveil || range ? m.temps : dort ? -9 : 9, chez = e.base && Math.abs(e.y - m.quai()) < 0.3 && Math.abs(e.x - AXE) < 0.3, A = (R.cal ??= { z: SORTIE, br: 1, perche: 0, bras: 0, neuf: true });
  // où en est chacun : le chariot, les pinces, la perche, le bras
  const but = zQuai(R, m), ferme = (reveil && ev < ACTES.lache) || dort || (range && ev > 0.24) ? 0 : 1, fermeG = reveil && ev > ACTES.cede ? 1 : ferme, k = 1 - Math.exp(-dt * 15), service = range ? lis(1.30, 1.65, ev) : reveil || dort ? 1 - lis(ACTES.debranche, ACTES.debranche + 0.45, ev) : 0;
  if (A.neuf || reveil || dort || range) A.z = but; else A.z += (but - A.z) * k; A.br = A.neuf ? ferme : A.br + (ferme - A.br) * k; A.bg = A.neuf ? fermeG : A.bg + (fermeG - A.bg) * k; A.neuf = false; R.quaiZ = A.z; const secoue = reveil && ev > ACTES.avance && ev < ACTES.arrete + 0.25 ? 0.006 * Math.sin(T_ * 61) : 0;
  E.ajoute('chambre', pose(0, yb, ZP)); const c = etat(R, m), u = { uLueur: c.c }; E.ajoute('portique', pose(0, yb, ZP), u, 'portique' + c.k);
  // les rampes : du fond vers l'avant, l'une après l'autre ; hors service, une veilleuse
  const plein = (i) => { const h = ev - 1.24 - i * 0.13; return reveil ? cl(lis(0, 0.05, h) * (h > 0.09 && h < 0.15 ? 0.35 : 1), 0, 1) : range ? 0.8 * (1 - lis(0, 0.06, ev - 1.30 - (3 - i) * 0.10)) : dort ? 0 : 0.8; }; [-2.30, -0.70, 0.80, 2.30].forEach((z, i) => { const v = 0.05 + 1.0 * plein(i); E.ajoute('membrure', pose(0, yb, ZP + z), { uLueur: FROID.map((q) => q * v) }, 'membrure' + i); });
  E.ajoute('chariot', pose(0, yb + secoue, A.z)); for (const q of [-1, 1]) { const o = q < 0 ? A.bg : A.br; E.ajoute('pince', fois(pose(q * 1.24, yb + 3.10 + 0.12 * porte(m) + secoue, A.z - 0.14, 0, q < 0 ? PI : 0, 0), pose(0, 0, 0, 0, 0, mel(-0.10, 0.62, o))), { uLueur: o > 0.5 ? [0.20, 1.1, 0.45] : [1.7, 0.62, 0.08] }, 'pince' + (o > 0.5 ? 'o' : 'f')); }
  // la perche tient jusqu'au décrochage ; le bras pousse sa batterie, puis se replie contre le mur
  const pe = service; E.ajoute('perche', pose(1.90 - 0.16 * pe + 0.66 * (1 - pe), yb + 1.42, ZP - 0.43 - (reveil || dort || range ? 0.60 * pe : 0)), { uLueur: pe > 0.96 ? [1.7, 0.62, 0.08] : [0.20, 1.1, 0.45] }, 'perche' + (pe > 0.96 ? 'b' : 'l'));
  const pousse = dort ? 0 : reveil ? lis(0.02, ACTES.branche, ev) : 1, rep = reveil ? lis(ACTES.branche + 0.12, ACTES.debranche + 0.35, ev) : dort ? 0 : 1, S = [-2.42, yb + 2.46, ZP - 0.92], cible = [-0.98 + 0.20 * pousse, yb + 2.02, DOCK + 0.10], plie = [-2.18, yb + 1.20, ZP - 0.60], G = [0, 1, 2].map((i) => mel(cible[i], plie[i], rep)), C = coude(S, G, BRAS[0], BRAS[1], [-0.3, 1, 0.35]), av = norme(moins(G, C)); E.ajoute('brasA', os(S, C, 1, [0, 0, 1])); const K = os(C, G, 1, [0, 0, 1]); E.ajoute('brasB', K); if (rep < 0.02) E.ajoute('pile', fois(K, pose(BRAS[1] - 0.02, 0, 0)));
  lumieres(R, m, dt, { ev, yb, s, dort, reveil, range, plein, c, av, tete: point(K, [BRAS[1] + 0.40, 0, 0]) });
}
/** La couleur du portique : au repos, en mouvement, ouvert, attaqué. */
function etat(R, m) { const k = m.trappe, mal = (R.malSas ?? 0) > 0, bouge = (k > 0.01 && k < 0.99) || (m.mode === 'eveil' && m.temps > ACTES.arrete - 0.25 && k < 0.5); return mal ? { k: 'm', c: [2.2, 0.16, 0.08].map((v) => v * (0.5 + 0.5 * Math.sin(R.T * 11))) } : bouge ? { k: 'b', c: [1.9, 0.72, 0.10].map((v) => v * (0.35 + 0.65 * lis(-0.2, 0.5, Math.sin(R.T * 15)))) } : k > 0.5 ? { k: 'o', c: [0.20, 1.1, 0.45] } : { k: 'f', c: FROID }; }
/** La lumière et les fumées de la cale. */
function lumieres(R, m, dt, o) {
  const { ev, yb, s, dort, reveil, range, plein, c, tete } = o, T_ = R.T, fx = R.fx, un = (g, x, y, z, vx, vy, vz, v, r, q) => fx?.un(g, AXE + x, SOL - y, z, vx, -vy, vz, v, r, q), al = () => Math.random() - 0.5, sort = (n) => Math.random() < dt * n * (fx?.nb ?? 1);
  const nb = [0, 1, 2, 3].reduce((q, i) => q + plein(i), 0) / 4; for (const q of [-1, 1]) { R.lampe(AXE + q * 2.2, s + 2.2, 4.4, 0.20 + 0.80 * nb, [0.66, 0.86, 1]); R.lampe(AXE + q * 3.4, s + 2.2, 2.6, 0.45, c.c.map((v) => Math.min(1, v))); } R.lampe(AXE, s + 0.9, 4.0, 0.10 + 0.55 * nb, [0.78, 0.90, 1]);
  if (R.np < 5) R.point([0, yb + 3.1, -2.2], 6.2, [1.9, 2.5, 3.1].map((v) => v * nb * (reveil ? 0.5 : 1)));
  if (!reveil && !dort) { if (R.np < 7) R.point([0, yb + 3.1, 0.9], 4.6, [0.85, 0.95, 1.05].map((v) => v * (range ? nb : 1))); return; } if (!reveil) return;
  // le poste travaille : l'arc de la batterie qu'on enclenche, puis le jet de la perche qui lâche
  if (ev > ACTES.branche - 0.02 && ev < ACTES.branche + 0.34) { const f = (1 - (ev - ACTES.branche) / 0.34) * (0.55 + 0.6 * Math.random()); R.grain(0, tete, 0.34, [0.6, 1.1, 1.8], 1.5 * f); if (R.np < 8) R.point([tete[0] + 0.5, tete[1] + 0.3, tete[2] + 1.0], 4.2, [2.2 * f, 3.5 * f, 5.4 * f]); if (ev < ACTES.branche + 0.16) for (let i = 0; i < 7; i++) un(2, ...tete, al() * 4.5 - 0.8, 0.8 + al() * 3.6, 0.8 + al() * 2.2, 0.35 + Math.random() * 0.45, 0.007 + Math.random() * 0.006, [3.2, 1.55, 0.45]); }
  if (ev > ACTES.debranche - 0.02 && ev < ACTES.debranche + 0.65) { const f = 1 - (ev - ACTES.debranche) / 0.67; for (let i = 0; i < 2; i++) if (sort(90 * f)) un(1, 0.88, yb + 1.42, DOCK + 0.55, 2.2 + Math.random() * 2.6, -0.3 + al() * 1.8, 1.4 + al() * 1.6, 0.25 + Math.random() * 0.30, 0.06 + Math.random() * 0.09, [0.20, 0.24, 0.27]); for (const q of [-1, 1]) if (sort(40 * f)) un(1, q * 1.1, yb + 0.12, DOCK - 0.2, q * (0.7 + Math.random() * 1.4), 0.12 + Math.random() * 0.5, 0.7 + Math.random(), 0.8 + Math.random() * 0.6, 0.20 + Math.random() * 0.20, [0.24, 0.29, 0.34]); }
  // les galets du chariot mordent les rails
  if (ev > ACTES.avance && ev < ACTES.arrete) for (const q of [-1, 1]) if (sort(46)) un(2, q * RAIL, yb + 3.30, (R.quaiZ ?? DOCK) - 0.4, al() * 1.4, 0.4 - Math.random(), -1 - Math.random() * 2, 0.40, 0.009, [2.8, 1.5, 0.5]);
  // les mâchoires s'écartent : l'air s'échappe du joint, la poussière et les gravats tombent des lèvres
  const b = lis(0.26, 1, m.trappe) * 2.86; if (m.trappe > 0.01 && m.trappe < 0.97) for (const q of [-1, 1]) { if (sort(28)) un(1, q * b + al() * 0.2, yb - 0.2 - Math.random() * 0.9, -4.7 - Math.random() * 0.7, q * (0.6 + Math.random() * 1.6), -0.6 - Math.random(), al() * 0.4, 0.6 + Math.random() * 0.6, 0.14 + Math.random() * 0.18, [0.24, 0.28, 0.32]); if (sort(34)) fx?.un(0, AXE + q * b + al() * 0.3, SOL - yb + 1.3, -0.8 - Math.random() * 3.6, al() * 0.5, 0.6, al() * 0.4, 1.5, 0.02 + Math.random() * 0.05, [0.24, 0.23, 0.25], 2); }
  // le jour de la cale tombe dans la mine
  const k = lis(0.04, 0.7, m.trappe) * (1 - lis(3.0, 3.7, ev)); if (k > 0.01) { for (const x of [-0.55, 0, 0.55]) R.grain(5, [x * b, yb + 0.6, -2.6 - Math.abs(x)], 0.24 + b * 0.24, [0.62, 0.82, 1], (R.q.rang ? 0.05 : 0.13) * k, 0, -7.2, 0.5, 1.7); }
}

/* ——— La lumière de scène : peu de sources, chacune a son rôle. Appelée avant tout le reste, pour passer la première. ——— */
const mel3 = (a, b, k) => a.map((v, i) => mel(v, b[i], k));
export function eclairage(R, m) {
  const reveil = m.mode === 'eveil', range = m.mode === 'amarre'; if (!reveil && !range) return; const t = m.temps, yb = Y(m.sol() + CALE), z = zQuai(R, m), spot = (p, v, r, bord, c, k) => { if (k > 0.02) R.phare = { p, d: norme(moins(v, p)), r, bord, c: c.map((q) => q * k) }; };
  if (range) { const k = 1 - lis(1.25, 1.75, t); R.vol = 0.008; spot([1.5, yb + 3.35, -1.2], [0, yb + 1.6, z], 8, 0.72, [5.0, 4.7, 4.2], k); R.point([0, yb + 2.5, -5.75], 4.6, [2.2, 3.6, 5.2].map((q) => q * (0.35 + 0.65 * k))); return; }
  if (t < BOUCHE) return; const ye = Y(m.exo.y), S = Y(m.sol());
  // la descente : deux sources l'attendent au bas du puits, puis s'effacent quand on passe sous le plancher
  { const k = 1 - lis(BOUCHE + 0.52, BOUCHE + 0.9, t); if (k > 0.01) { const y = rail(chemin(m), t)[1]; if (y > S + 6) R.point([0.5, y - 4, ZP + 0.6], 7, [3.4 * k, 3.0 * k, 2.4 * k]); const l = k * lis(BOUCHE, BOUCHE + 0.22, t); R.point([0.3, S + 4.2, ZP + 1.4], 8, [5.2 * l, 3.4 * l, 1.8 * l]); } /* la lampe de chantier des ROBX, sur qui l'œil passe */ const g = lis(BOUCHE + 0.20, BOUCHE + 0.40, t) * (1 - lis(BOUCHE + 0.74, BOUCHE + 0.95, t)); if (g > 0.01) R.point([-6.2, S + 2.5, -2.7], 6.5, [8.5 * g, 7.4 * g, 5.6 * g]); }
  // endormi : une lampe derrière lui, un liseré froid sur la foreuse ; puis ses propres phares éclairent son casque ; puis les rampes. Rien ne s'éteint d'un coup : chaque source passe le relais à la suivante
  const L = ACTES.lache, E = MECHA.eveil, k = lis(-0.95, -0.4, t), q = lis(-0.1, 0.5, t), j = lis(1.22, 1.66, t), a = 1 - lis(1.40, 1.74, t), b = lis(1.74, 2.0, t) * (1 - lis(L + 0.7, L + 1.05, t)), h = 1 - lis(E - 0.7, E - 0.05, t), o = lis(0.03, 0.45, m.trappe) * h, y = Math.min(yb, ye), f = (0.52 * lis(-0.80, 0.55, t) + 0.48 * lis(ACTES.yeux, ACTES.yeux + 0.30, t)) * (1 - j);
  if (t < 1.74) spot([1.75, yb + 3.4, -5.72], [-0.05, yb + 2.0, DOCK + 0.1], 7.5, 0.74, [6.6, 9.4, 13], k * a); else spot([0.3, yb + 3.3, -4.9], [0, y - 1.0, -2.4], 15, 0.84, [15, 18.5, 23], b); R.vol = t < 1.74 ? mel(0.0075, 0.0036, q) * a : 0.0011 * b;
  const P = (p, r, c, n) => { if (n > 0.01) R.point(p, r, c.map((v) => v * n)); };
  P([1.45, ye + 1.2, mel(z + 2.4, 1.3, lis(0.2, 2, m.exo.y - m.quai()))], 6.4, [11.5, 8.8, 6.0], h * j); P([0.05, yb + 2.35, DOCK + 1.55], 3.4, [3.2, 3.1, 2.8], f); P([-1.9, yb + 1.0, z + 1.75], 4.6, mel3([3.6, 1.7, 0.6], [3.0, 1.9, 1.0], j), k * h);
  P([0, yb + 2.3, -5.55], 4.4, [1.5, 3.3, 5.6], k * (1 - lis(1.20, 1.74, t))); P([-1.95, yb + 2.5, DOCK - 0.15], 3.0, [4.6, 7.0, 9.6], k * (1 - j)); P([0, yb - 3.0, 0.6], 8, [2.4, 4.2, 6.2], o);
  { const po = m.exo.jet ?? 0; if (po > 0.02) { const q = Math.min(1.4, po) * (0.85 + 0.15 * Math.sin(R.T * 47)); R.point([0, ye - 1.9, -1.0], 8.5, [2.6 * q, 6.0 * q, 12 * q]); } }
}

/* ——— La mise en scène : cinq plans, puis le jeu ——— */
/** L'œil du jeu, sur ses rails. h : hauteur vue, en cases ; r : part de repos (plus plongeant, plus large) ; lat : un pas de côté ; z : la profondeur visée. */
export function optique(c) {
  const r = c.r ?? 0, loin = lis(24, 60, c.h), f = c.f || mel(mel(0.46, 0.60, r), 0.42, loin), d = c.h / 2 / Math.tan(f / 2), t = mel(mel(0.13, 0.25, r), 0.05, loin), z = c.z ?? mel(-0.9, -2.6, r), lat = c.lat ?? 0;
  return { oeil: [X(c.x) + d * (0.02 + Math.sin(lat)), Y(c.y) + d * t, z + d * Math.cos(lat)], vise: [X(c.x), Y(c.y), z], fov: f, d };
}
/* L'entrée tient en un seul plan. L'œil part au-dessus de la colonie, passe l'enceinte, tombe dans le puits, frôle la benne, plonge sous le plancher des ROBX,
   entre dans la cale et ne s'arrête qu'au ras du casque ; puis il recule devant le mécha, descend sous le sas, le regarde tomber et devient la vue du jeu. */
/** Le vol, au-dessus de la colonie : [heure, œil, visée, ouverture, roulis]. Le chemin passe par les prises de vue (envol-vues.js). */
export const VOL = [[-2.9, -46, 25, 60, -1, 13, -16, 0.9, 0], [-2.48, -29, 30, 39, -0.5, 7.5, -9, 0.92, 0.02], [-2.10, -11, 29, 20.5, 0, 1.6, -4.2, 0.98, 0.06], [-1.82, -2.7, 20.5, 8.2, 0, -0.8, -3.3, 1.04, 0.12], [-1.62, -0.6, 10.4, 2.4, 0, -4.4, -3.05, 1.14, 0.18], [-1.46, -0.22, 3.4, -0.6, 0, -8.2, -3.05, 1.22, 0.225], [-1.365, -0.24, -0.25, -1.02, 0, -10.6, -3.05, 1.22, 0.235]];
/** L'heure où l'on passe la bouche du puits : avant, la colonie en relief ; après, la mine. */
export const BOUCHE = VOL[VOL.length - 1][0];
const PRISES = Object.keys(VUES);
/** Le chemin dans la mine. S : le plancher des ROBX ; B : celui de la cale ; F : là où sa chute s'arrête ; y, z : le mécha lui-même. */
function chemin(m) {
  const S = Y(m.sol()), B = S - CALE, f = m.fond(), F = f === null ? Y(m.quai() + RETENUE) : Y(f), y = Y(m.exo.y), z = zQuai(null, m), h = Math.min(-0.25, S + 24.75), v = BOUCHE, L = ACTES.lache, bas = (q) => Math.max(q, F - 1.0);
  return [[v, -0.24, h, -1.02, 0, h - 10.35, -3.05, 1.22, 0.235, 2], [v + 0.15, 0.0, mel(h, S + 8.6, 0.50), -1.45, 0, mel(h, S + 8.6, 0.50) - 9.5, -3.1, 1.22, 0.20, 2], [v + 0.30, 0.35, S + 8.6, -1.1, 0, S - 0.8, -3.1, 1.18, 0.13, 2],
    [v + 0.50, -0.75, S + 2.35, -0.1, -6.5, S + 0.95, -5.0, 0.76, 0.03, 1.5], [v + 0.73, 0.0, S + 0.75, 2.4, -2.2, B + 2.6, -4.2, 0.98, -0.02, 1.6], [v + 0.94, 1.05, B + 2.25, 3.0, 0.0, B + 1.75, -4.0, 0.96, -0.03, 1.4], [v + 1.24, 0.30, B + 1.62, 1.1, 0, B + 1.72, -4.5, 0.90, -0.02, 1.4],
    [0.34, -0.50, B + 1.55, -1.15, 0.02, B + 1.92, -4.55, 0.80, 0.02, 1.1], [0.72, -1.06, B + 1.72, -2.30, 0.07, B + 2.16, -4.36, 0.70, 0.05, 0.98], [1.08, -1.18, B + 1.84, -2.42, 0.08, B + 2.18, -4.36, 0.70, 0.03, 0.98],
    [1.44, -1.50, B + 1.05, -0.55, -0.10, B + 1.50, z, 1.00, -0.05, 1.3], [1.80, -1.05, B + 0.50, 0.55, -0.05, B + 1.46, z, 1.02, -0.05, 1.4], [2.04, 0.15, B - 0.70, 1.35, 0, B + 1.15, -3.0, 0.96, 0.01, 1.4], [L, 0.85, bas(B - 1.60), 1.35, 0, mel(B + 0.95, y, 0.6), -2.9, 0.88, 0.06, 1.4],
    [L + 0.28, 1.10, bas(B - 1.90), 1.75, 0, y - 0.25, -2.4, 0.94, 0.09, 1.4], [L + 0.54, 1.05, bas(mel(B - 1.95, F, 0.45)), 2.35, 0, y - 0.15, -1.9, 0.98, 0.04, 1.4], [L + 0.84, 0.80, F + 0.15, 3.5, 0, mel(F, y, 0.7), -1.6, 0.96, -0.02, 1.4], [L + 1.22, 0.45, F + 0.35, 5.0, 0, mel(F, y, 0.75), -1.3, 0.84, 0, 1.4], [L + 1.68, 0.2, F + 0.8, 7.0, 0, y, -1.0, 0.70, 0, 1.4]];
}
/** L'entrée. t : l'heure du réveil ; r : le format de l'image. n : le décor, quand il change on ne file pas l'image ; jeu : la part déjà rendue au jeu. */
export function vueEntree(t, m, r) {
  const vol = t < BOUCHE, K = vol ? VOL : chemin(m), V = rail(K, t), W = rail(K, t + 1 / 60), U = norme([V[3] - V[0], V[4] - V[1], V[5] - V[2]]), va = (W[0] - V[0]) * U[0] + (W[1] - V[1]) * U[1] + (W[2] - V[2]) * U[2], o = { oeil: V.slice(0, 3), vise: V.slice(3, 6), roulis: V[7], bande: 1 - lis(3.25, 3.8, t) };
  if (vol) { // la colonie : deux photos en relief, celle qu'on quitte et celle qu'on rejoint
    let i = 0; while (i < PRISES.length - 2 && t > VUES[PRISES[i + 1]].t) i++; const A = VUES[PRISES[i]], B = VUES[PRISES[i + 1]], k = cl((t - A.t) / (B.t - A.t), 0, 1), f = (v) => Math.atan(Math.tan(v.f / 2) * 0.97 * Math.min(1, 1.7778 / r)) * 2;
    return { ...o, n: -1, brut: 1, envol: k < 0.10 && !i ? [PRISES[0]] : k < 0.5 ? [PRISES[i], PRISES[i + 1]] : [PRISES[i + 1], PRISES[i]], devant: 0.03 + 0.32 * (1 - 2 * Math.min(k, 1 - k)) ** 2, f: Math.min(V[6], f(k < 0.5 ? A : B)), noir: 1 - lis(-2.9, -2.78, t), fonce: cl(va * mel(0.030, 0.055, lis(-1.86, -1.62, t)), 0, 0.085) };
  }
  const S = Y(m.sol()), puits = o.oeil[1] > S + 5.8, haut = SOL - o.oeil[1]; return { ...o, n: puits ? 0 : 1, f: V[6], max: V[8], fonce: cl(va * (puits ? 0.075 : 0.035), -0.03, 0.05), bas: t > 1.95 && t < 3.2, jeu: lis(3.05, 3.85, t), amb: t < -0.4 ? mel(0.22, 0.62, lis(BOUCHE, BOUCHE + 0.16, t)) * mel(1, 0.27, lis(BOUCHE + 0.45, -0.4, t)) : mel(mel(0.17, 0.30, lis(1.2, 1.7, t)), 1, lis(3.1, 3.85, t)), zone: t < -0.2 ? [AXE - 16, Math.max(SOL + 1, haut - 3), AXE + 16, m.sol() + CALE + 2] : null };
}
/** Le retour : le sas se referme sous lui, les pinces le reprennent, le chariot recule, tout s'éteint. */
export function vueRetour(t, m) {
  const yb = Y(m.sol() + CALE), z = zQuai(null, m), a = lis(0, MECHA.amarre, t); return { n: 9, oeil: [mel(-2.15, -1.55, a), yb + mel(2.75, 2.25, a), mel(0.35, -1.0, a)], vise: [mel(0.05, 0.0, a), yb + mel(0.95, 2.05, lis(0.1, 1.2, t)), z + 0.1], f: mel(1.02, 0.82, a), roulis: mel(-0.06, 0, a), amb: mel(0.62, 0.16, lis(1.2, 1.7, t)), bande: lis(0, 0.25, t), noir: lis(1.62, 1.96, t) };
}
