// Les trois bêtes du sous-sol, sculptées pièce par pièce. Le fouisseur : un chasseur des cavernes, haut sur pattes, tout en mâchoires ; le soufflard : un ver de soufre qui gonfle sa gorge avant de souffler ;
// le broyeur : une masse d'épaules, voûtée, dont le dos a pris la roche où il dort. Matières : 1 carapace, 2 chair, 3 corne, 4 lueur, 5 œil, 6 dedans sombre, 7 pierre, 8 cuir.
import { Atelier, T, add } from './cine-atelier.js';
import { PI, cl, mel, lis, h1 } from './gestes.js';
import { corps, chair, membre, griffe, plaque, roc, oeil } from './sculpture.js';
const fait = (f) => { const m = new Atelier(); f(m); return m.fini(); };
/** Une bosse posée sur un corps : en (u0, a0), large de (du, da). */
const bosse = (u, a, u0, a0, du, da, h) => { let d = Math.abs(a - a0) % (PI * 2); if (d > PI) d = PI * 2 - d; return h * Math.exp(-((u - u0) ** 2) / (du * du) - (d * d) / (da * da)); };
/* ——— Le fouisseur ——— */
const THORAX = corps([[-0.31, 0.00, 0.09, 0.08, 0.11], [-0.19, 0.03, 0.16, 0.13, 0.18], [0.00, 0.05, 0.21, 0.17, 0.235], [0.18, 0.04, 0.20, 0.17, 0.225], [0.31, 0.00, 0.12, 0.11, 0.14]]);
const VENTRE = corps([[-0.135, 0.00, 0.130, 0.120, 0.150], [-0.06, 0.01, 0.175, 0.165, 0.205], [0.05, 0.01, 0.180, 0.170, 0.210], [0.135, 0.00, 0.130, 0.120, 0.150]]);
const TETE_F = corps([[-0.17, 0.00, 0.09, 0.08, 0.10], [-0.06, 0.02, 0.15, 0.12, 0.185], [0.08, 0.02, 0.150, 0.125, 0.215], [0.20, -0.01, 0.095, 0.095, 0.165], [0.27, -0.03, 0.04, 0.05, 0.08]]);
/* ——— Le soufflard ——— */
const ANNEAU = corps([[-0.190, 0, 0.215, 0.205, 0.215], [-0.125, 0, 0.275, 0.260, 0.275], [-0.055, 0, 0.250, 0.235, 0.250], [0.030, 0, 0.285, 0.268, 0.285], [0.105, 0, 0.255, 0.240, 0.255], [0.150, 0, 0.268, 0.255, 0.268], [0.190, 0, 0.215, 0.205, 0.215]]);
const COU = corps([[-0.19, 0, 0.205, 0.215, 0.215], [-0.07, 0, 0.255, 0.300, 0.265], [0.07, 0, 0.262, 0.318, 0.270], [0.19, 0, 0.215, 0.225, 0.220]]);
const QUEUE_S = corps([[0.19, 0, 0.215, 0.205, 0.215], [0.04, 0, 0.205, 0.180, 0.200], [-0.13, 0.01, 0.135, 0.110, 0.130], [-0.30, 0.04, 0.075, 0.060, 0.070], [-0.42, 0.08, 0.030, 0.026, 0.028]]);
const TETE_S = corps([[-0.20, 0, 0.215, 0.215, 0.215], [-0.08, 0, 0.290, 0.280, 0.290], [0.05, 0, 0.300, 0.290, 0.300], [0.135, 0, 0.270, 0.262, 0.270]]);
/* ——— Le broyeur ——— */
export const TRONC = corps([[-1.06, -0.10, 0.10, 0.10, 0.14], [-0.86, -0.04, 0.29, 0.24, 0.36], [-0.46, 0.04, 0.42, 0.33, 0.50, 2.2], [0.02, 0.20, 0.55, 0.42, 0.66, 2.4], [0.44, 0.27, 0.60, 0.46, 0.74, 2.4], [0.80, 0.13, 0.40, 0.36, 0.52], [1.00, 0.01, 0.19, 0.20, 0.26]]);
const TETE_B = corps([[-0.30, 0.02, 0.20, 0.17, 0.24], [-0.10, 0.03, 0.25, 0.20, 0.31, 2.4], [0.14, 0.01, 0.215, 0.18, 0.29, 2.6], [0.34, -0.03, 0.140, 0.15, 0.215, 2.6], [0.47, -0.06, 0.070, 0.10, 0.130]]);
/** Un os de pierre et de cuir : le muscle en haut, la jointure en bas. */
const patte = (m, L, r0, r1, { mat = 8, na = 6, muscle = 0.30 } = {}) => membre(m, [[-0.11, 0, 0, r0 * 0.80], [L * 0.16, 0.02, 0, r0 * (1 + muscle), r0 * (0.92 + muscle * 0.8)], [L * 0.56, 0.01, 0, mel(r0, r1, 0.5) * (1.04 + muscle * 0.35)], [L * 0.90, 0, 0, r1], [L + 0.09, 0, 0, r1 * 0.88]], na, mat, { ns: 1, jeu: 0.16, peint: (v, a) => [0, 0.10 * v, mel(0.70, 1, lis(-0.6, 0.8, Math.sin(a)))] });
export const PIECES = {
  // ——— Le fouisseur : le poitrail porte les pattes ; un bouclier en deux pans, une crête cassée
  fThorax: () => fait((m) => {
    chair(m, THORAX, [0, 4, 8], 12, 2, { relief: (u, a) => T.reduce((s, c) => s + [1.0, 2.0, 3.0].reduce((q, w) => q + bosse(u, a, w, c > 0 ? 0.05 : PI - 0.05, 0.36, 0.42, 0.035), 0), 0) - 0.012 * Math.abs(Math.sin(u * PI)), peint: (u, a) => [0, 0.35 - 0.35 * Math.sin(a), mel(0.45, 1, lis(-1, 0.4, Math.sin(a)))] });
    for (const [u, s, k] of [[[1.95, 3.75], 1, 1], [[0.35, 2.15], 0.86, 0.9]]) for (const c of T) plaque(m, THORAX, { u, a: c > 0 ? [0.22, PI / 2 + 0.03] : [PI - 0.22, PI / 2 - 0.03], nu: 4, na: 4, lev: [0.012, 0.052 * k], e: 0.034, pointe: 0.34, bosse: 0.022, serre: 0.10 * s, g: 3 + c + u[0] });
    for (const [x, h, r] of [[0.17, 0.13, 0.036], [0.05, 0.19, 0.046], [-0.09, 0.15, 0.040], [-0.21, 0.10, 0.030]]) { const y = 0.05 + Math.sqrt(Math.max(0, 1 - (x / 0.42) ** 2)) * 0.20; griffe(m, [[x + 0.03, y - 0.02, 0], [x - 0.02, y + h * 0.55, 0.004], [x - 0.13, y + h, 0]], r, { na: 5, plat: 0.55, haut: [0, 0, 1] }); }
    for (const c of T) for (const [x, z] of [[0.13, 0.215], [-0.07, 0.225]]) griffe(m, [[x, 0.06, c * z], [x - 0.06, 0.09, c * (z + 0.075)], [x - 0.15, 0.08, c * (z + 0.095)]], 0.028, { na: 5 });
  }),
  /** Un anneau du ventre : une outre de chair pâle, tendue, sous une écaille dorsale. */
  fVentre: () => fait((m) => {
    chair(m, VENTRE, [0, 3, 5], 11, 2, { peint: (u, a) => [0, 0.55 - 0.45 * Math.sin(a), mel(0.40, 1, Math.sin((u / 3) * PI))] });
    plaque(m, VENTRE, { u: [0.35, 2.75], a: [0.30, PI - 0.30], nu: 3, na: 6, lev: [0.010, 0.040], e: 0.030, pointe: 0.55, arete: 0.020, serre: 0.22 });
    for (const c of T) griffe(m, [[-0.02, 0.05, c * 0.19], [-0.08, 0.08, c * 0.25], [-0.17, 0.08, c * 0.26]], 0.022, { na: 4 });
  }),
  /** Le bout du ventre : deux cerques en tenaille. */
  fBout: () => fait((m) => { chair(m, corps([[0.14, 0, 0.13, 0.12, 0.15], [0.02, 0.01, 0.13, 0.12, 0.145], [-0.10, 0.02, 0.08, 0.07, 0.09], [-0.17, 0.03, 0.03, 0.03, 0.04]]), [0, 3, 4], 9, 2, { peint: (u, a) => [0, 0.5 - 0.4 * Math.sin(a), 0.9] }); for (const c of T) griffe(m, [[-0.08, 0.03, c * 0.05], [-0.22, 0.09, c * 0.13], [-0.36, 0.11, c * 0.11], [-0.46, 0.08, c * 0.03]], 0.036, { na: 5, ns: 2 }); }),
  /** La tête : un crâne large, des arcades, trois yeux de chaque côté. */
  fTete: () => fait((m) => {
    chair(m, TETE_F, [0, 4, 7], 11, 2, { peint: (u, a) => [0, 0.2 - 0.2 * Math.sin(a), mel(0.40, 0.95, lis(-1, 0.5, Math.sin(a)))] });
    for (const c of T) plaque(m, TETE_F, { u: [0.35, 3.72], a: c > 0 ? [0.36, PI / 2 + 0.03] : [PI - 0.36, PI / 2 - 0.03], nu: 5, na: 3, lev: [0.010, 0.040], e: 0.030, pointe: 0.5, bosse: 0.016, g: 12 + c });
    for (const c of T) {
      griffe(m, [[-0.01, 0.13, c * 0.13], [-0.13, 0.22, c * 0.21], [-0.29, 0.24, c * 0.24], [-0.40, 0.20, c * 0.21]], 0.046, { na: 6, ns: 2 }); griffe(m, [[0.03, 0.05, c * 0.21], [-0.07, 0.09, c * 0.29], [-0.19, 0.08, c * 0.31]], 0.030, { na: 5 });
      // les arcades, puis les yeux dessous : un gros, deux petits
      membre(m, [[0.19, 0.075, c * 0.085, 0.018], [0.13, 0.115, c * 0.150, 0.030], [0.03, 0.115, c * 0.205, 0.028], [-0.05, 0.090, c * 0.215, 0.012]], 5, 1, { ns: 2, peint: (v) => [0.5, 0.8, 0.9] }); oeil(m, [0.135, 0.062, c * 0.172], 0.034); oeil(m, [0.060, 0.052, c * 0.207], 0.024); oeil(m, [0.190, 0.040, c * 0.130], 0.021);
      // la joue, d'où partent les chélicères
      chair(m, corps([[0.02, -0.05, 0.05, 0.05, 0.05, 2, c * 0.10], [0.12, -0.05, 0.085, 0.080, 0.075, 2, c * 0.105], [0.23, -0.05, 0.075, 0.070, 0.062, 2, c * 0.095], [0.29, -0.05, 0.045, 0.040, 0.040, 2, c * 0.085]]), [0, 3, 4], 8, 1, { peint: (u, a) => [0, 0.55, mel(0.55, 1, lis(-1, 0.3, Math.sin(a)))] });
    }
  }),
  /** Le doigt fixe d'une chélicère : une faux dentée, qui part de la joue. */
  fFaux: () => fait((m) => { griffe(m, [[0, 0, 0], [0.10, 0.045, 0.008], [0.22, 0.035, 0], [0.33, -0.045, -0.012], [0.385, -0.125, -0.016]], 0.054, { na: 6, ns: 2, plat: 0.66 }); for (const [x, y, l] of [[0.12, -0.005, 0.055], [0.19, -0.012, 0.070], [0.26, -0.040, 0.050]]) griffe(m, [[x, y + 0.02, 0], [x + 0.012, y - l * 0.6, 0], [x + 0.036, y - l, 0]], 0.020, { na: 4 }); }),
  /** Le doigt mobile : il s'ouvre vers le bas. */
  fDoigt: () => fait((m) => { griffe(m, [[0, 0, 0], [0.11, -0.055, 0], [0.22, -0.050, 0], [0.31, 0.015, 0]], 0.042, { na: 5, ns: 2, plat: 0.7 }); for (const [x, l] of [[0.12, 0.050], [0.19, 0.056]]) griffe(m, [[x, -0.03, 0], [x + 0.02, -0.03 + l, 0]], 0.017, { na: 4 }); }),
  fCuisse: () => fait((m) => { membre(m, [[-0.03, 0, 0, 0.038], [0.06, 0.012, 0, 0.066, 0.052], [0.18, 0.010, 0, 0.050, 0.040], [0.31, 0, 0, 0.030], [0.355, 0, 0, 0.034]], 7, 1, { ns: 2, peint: (v, a) => [0, 0.2 + 0.5 * v, mel(0.6, 1, lis(-1, 0.4, Math.sin(a)))] }); for (const x of [0.11, 0.21]) griffe(m, [[x, 0.045, 0], [x - 0.02, 0.095, 0]], 0.016, { na: 4 }); }),
  fTibia: () => fait((m) => { membre(m, [[-0.02, 0, 0, 0.030], [0.05, 0.004, 0, 0.040, 0.032], [0.20, 0.006, 0, 0.026, 0.021], [0.36, 0, 0, 0.018], [0.40, 0, 0, 0.022]], 6, 1, { ns: 2, peint: (v) => [0, 0.35 + 0.6 * v, 0.95] }); for (const c of T) griffe(m, [[0.385, 0, c * 0.006], [0.43, 0.028, c * 0.030], [0.475, -0.004, c * 0.045]], 0.016, { na: 4 }); for (const x of [0.10, 0.18, 0.26]) griffe(m, [[x, -0.022, 0], [x + 0.03, -0.060, 0]], 0.010, { na: 4, ns: 1 }); }),
  /** Le bras fouisseur : court, noueux ; puis la main en pelle, quatre griffes. */
  fBras: () => fait((m) => { membre(m, [[-0.03, 0, 0, 0.046], [0.05, 0.012, 0, 0.080, 0.066], [0.15, 0.010, 0, 0.064, 0.054], [0.24, 0, 0, 0.046]], 7, 1, { ns: 2, peint: (v, a) => [0, 0.25 + 0.4 * v, mel(0.6, 1, lis(-1, 0.4, Math.sin(a)))] }); griffe(m, [[0.05, 0.07, 0], [0.01, 0.13, 0], [-0.05, 0.15, 0]], 0.028, { na: 5 }); }),
  fPelle: () => fait((m) => { membre(m, [[-0.02, 0, 0, 0.046], [0.06, 0.004, 0, 0.092, 0.050], [0.16, 0, 0, 0.115, 0.046], [0.21, -0.004, 0, 0.092, 0.036]], 8, 1, { ns: 2, peint: (v) => [0.15 * v, 0.3 + 0.6 * v, 0.95] }); for (let i = 0; i < 4; i++) { const y = -0.084 + i * 0.056, l = [0.86, 1.08, 1, 0.78][i]; griffe(m, [[0.17, y, 0], [0.17 + 0.13 * l, y * 1.45 + 0.012, 0.010], [0.17 + 0.26 * l, y * 1.35 - 0.012, 0], [0.17 + 0.35 * l, y * 1.05 - 0.060, 0]], 0.042, { na: 5, ns: 2, plat: 0.75, mat: 1 }); } }),
  /** Un palpe : un long fouet qui tâte la roche. */
  fPalpe: () => fait((m) => membre(m, [[0, 0, 0, 0.020], [0.13, 0.11, 0.05, 0.015], [0.30, 0.14, 0.11, 0.011], [0.46, 0.06, 0.16, 0.008], [0.58, -0.06, 0.18, 0.003]], 4, 1, { ns: 2, peint: (v) => [0, 0.5 + 0.5 * v, 1], bout: 0 })),
  // ——— Le soufflard : une cuirasse d'arrière en avant, ouverte sous la gorge
  sAnneau: () => fait((m) => {
    chair(m, ANNEAU, [0, 6, 6], 12, 2, { jeu: 0.05, peint: (u, a) => [0, 0.18 - 0.18 * Math.sin(a), mel(0.40, 1, u < 0.5 || u > 5.5 ? 0 : 0.5 + 0.5 * Math.cos((u - 1) * PI))] });
    plaque(m, ANNEAU, { u: [0.95, 5.5], a: [0.52, PI - 0.52], nu: 4, na: 6, lev: [0.008, 0.070], e: 0.046, pointe: 1.7, arete: 0.030, serre: 0.24, g: 21 });
    for (const c of T) { plaque(m, ANNEAU, { u: [1.3, 5.2], a: c > 0 ? [-0.30, 0.56] : [PI + 0.30, PI - 0.56], nu: 3, na: 3, lev: [0.004, 0.050], e: 0.040, pointe: 1.1, arete: 0.010, serre: 0.16, g: 22 + c }); griffe(m, [[0.05, 0.02, c * 0.28], [-0.06, 0.05, c * 0.39], [-0.20, 0.06, c * 0.41]], 0.040, { na: 5, ns: 2 }); for (const x of [0.07, -0.07]) griffe(m, [[x, -0.23, c * 0.12], [x - 0.02, -0.31, c * 0.165], [x - 0.06, -0.345, c * 0.17]], 0.032, { na: 5, ns: 1 }); }
    griffe(m, [[0.03, 0.31, 0], [-0.08, 0.42, 0], [-0.23, 0.45, 0]], 0.050, { na: 5, ns: 2, plat: 0.6, haut: [0, 0, 1] });
  }),
  /** Un anneau de la gorge : dessous, la peau nue, qui se tend et rougeoie. */
  sCou: () => fait((m) => {
    chair(m, COU, [0, 3, 6], 14, 2, { jeu: 0.05, relief: (u, a) => 0.014 * Math.sin(a * 7) * lis(0.2, -0.5, Math.sin(a)), peint: (u, a) => [0, lis(0.25, -0.75, Math.sin(a)) * Math.sin((u / 3) * PI) ** 0.6, mel(0.50, 1, Math.sin((u / 3) * PI))] });
    plaque(m, COU, { u: [0.40, 2.75], a: [0.62, PI - 0.62], nu: 4, na: 6, lev: [0.008, 0.066], e: 0.044, pointe: 0.85, arete: 0.030, serre: 0.24, g: 31 }); for (const c of T) { plaque(m, COU, { u: [0.55, 2.6], a: c > 0 ? [0.04, 0.66] : [PI - 0.04, PI - 0.66], nu: 3, na: 2, lev: [0.004, 0.044], e: 0.036, pointe: 0.5, serre: 0.2, g: 32 + c }); griffe(m, [[0.03, 0.12, c * 0.26], [-0.08, 0.17, c * 0.37], [-0.21, 0.18, c * 0.39]], 0.036, { na: 5, ns: 2 }); }
    griffe(m, [[0.03, 0.29, 0], [-0.08, 0.40, 0], [-0.22, 0.44, 0]], 0.046, { na: 5, ns: 2, plat: 0.6, haut: [0, 0, 1] });
  }),
  sQueue: () => fait((m) => { chair(m, QUEUE_S, [0, 4, 7], 11, 2, { peint: (u, a) => [0, 0.15 - 0.15 * Math.sin(a), 0.9] }); for (const [u, s] of [[[0.3, 1.5], 0], [[1.35, 2.6], 1]]) plaque(m, QUEUE_S, { u: [u[1], u[0]], a: [0.2, PI - 0.2], nu: 3, na: 6, lev: [0.008, 0.045], e: 0.036, pointe: -0.45, arete: 0.022, serre: 0.24, g: 41 + s }); griffe(m, [[-0.30, 0.04, 0], [-0.48, 0.11, 0], [-0.64, 0.24, 0], [-0.70, 0.36, 0]], 0.060, { na: 6, ns: 2 }); for (const c of T) griffe(m, [[-0.22, 0.03, c * 0.06], [-0.36, 0.06, c * 0.17], [-0.50, 0.12, c * 0.19]], 0.034, { na: 5, ns: 2 }); }),
  sTete: () => fait((m) => {
    chair(m, TETE_S, [0, 3, 5], 12, 2, { bouts: [1, 0], peint: (u, a) => [0, 0.45 * lis(0.2, -0.8, Math.sin(a)), 0.8] });
    for (let i = 0; i < 6; i++) { const a = PI / 6 + (i * PI) / 3, d = PI / 6 - 0.03; plaque(m, TETE_S, { u: [0.6, 2.75], a: [a - d, a + d], nu: 3, na: 4, lev: [0.010, 0.066], e: 0.046, pointe: 0.75, arete: 0.026, serre: 0.14, g: 51 + i }); }
    // la gueule : trois rangs de dents, puis le feu au fond
    const an = (x, r) => Array.from({ length: 12 }, (_, i) => { const a = (i / 12) * PI * 2; return [x, Math.sin(a) * r, Math.cos(a) * r]; }); m.peau([an(0.135, 0.272), an(0.150, 0.232), an(0.06, 0.185), an(-0.05, 0.130)], 6, { vif: 0.99, bouts: [0, 0] }); m.cyl([-0.07, 0, 0], [-0.045, 0, 0], 0.140, 0.140, 12, 4, { bi: 0 });
    for (const [n, x, r, l, w] of [[12, 0.135, 0.238, 0.100, 0.026], [9, 0.065, 0.190, 0.080, 0.022]]) for (let i = 0; i < n; i++) { const a = (i / n) * PI * 2 + x, c = Math.cos(a), s = Math.sin(a); griffe(m, [[x, s * r, c * r], [x + 0.035, s * (r - l * 0.6), c * (r - l * 0.6)], [x + 0.02, s * (r - l), c * (r - l)]], w, { na: 4, ns: 1 }); }
    for (const c of T) { oeil(m, [0.045, 0.185, c * 0.262], 0.036); oeil(m, [-0.035, 0.150, c * 0.296], 0.026); oeil(m, [0.085, 0.120, c * 0.292], 0.022); griffe(m, [[-0.04, 0.20, c * 0.24], [-0.17, 0.31, c * 0.32], [-0.33, 0.35, c * 0.33]], 0.056, { na: 6, ns: 2 }); }
  }),
  /** Un pétale du bec : une lame bombée ; dedans, la chair et deux rangs de crocs. */
  sPetale: () => fait((m) => {
    const S = [[-0.03, 0.030, 0.200], [0.08, 0.050, 0.205], [0.20, 0.030, 0.172], [0.31, -0.050, 0.110], [0.42, -0.170, 0.034]], P = corps(S.map(([x, y, w]) => [x, y, 0.034, 0.030, w, 2.6]));
    chair(m, P, [0, 4, 6], 10, 1, { jeu: 0.05, peint: (u, a) => [Math.abs(Math.cos(a)) > 0.93 ? 0.9 : 0, 0.25 + 0.17 * u, mel(0.6, 1, lis(-0.6, 0.4, Math.sin(a)))] }); const D = corps(S.map(([x, y, w]) => [x * 0.94, y - 0.022, 0.014, 0.026, w * 0.80, 2.2])); chair(m, D, [0, 3.7, 4], 8, 2, { peint: (u) => [0, 0.55 - 0.1 * u, 0.7] });
    griffe(m, [[0.36, -0.115, 0], [0.46, -0.215, 0], [0.50, -0.330, 0]], 0.056, { na: 6, ns: 2 }); griffe(m, [[0.10, 0.075, 0], [0.02, 0.140, 0], [-0.10, 0.175, 0]], 0.040, { na: 5, ns: 2, plat: 0.6, haut: [0, 0, 1] });
    for (const c of T) for (let i = 0; i < 4; i++) { const x = 0.04 + i * 0.085, z = c * (0.165 - i * 0.032), y = 0.02 - i * i * 0.014; griffe(m, [[x, y, z], [x + 0.022, y - 0.070, z * 0.88], [x + 0.052, y - 0.115, z * 0.72]], 0.024, { na: 4, ns: 1 }); }
  }),
  // ——— Le broyeur : du cuir et du muscle, et la roche qui a poussé dessus
  bTronc: () => fait((m) => {
    chair(m, TRONC, [0, 6, 13], 16, 8, { jeu: 0.08, relief: (u, a) => T.reduce((s, c) => s + bosse(u, a, 4.45, c > 0 ? 0.35 : PI - 0.35, 0.75, 0.55, 0.13) + bosse(u, a, 1.35, c > 0 ? -0.10 : PI + 0.10, 0.6, 0.55, 0.075) + bosse(u, a, 2.9, c > 0 ? -0.35 : PI + 0.35, 0.8, 0.30, 0.045), 0) + 0.018 * Math.sin(u * 5.2) * lis(0.3, -0.6, Math.sin(a)), peint: (u, a) => [0, 0.75 * lis(0.05, 0.75, Math.sin(a)), mel(0.36, 1, lis(-1, 0.25, Math.sin(a)))] });
    // les dalles : de grands blocs sur l'échine, de plus petits sur les flancs, serrés les uns contre les autres
    const D = [[4.70, 1.57, 0.36, 0.23, 0.40, -0.30, 2], [3.55, 1.57, 0.44, 0.34, 0.45, -0.36, 3], [2.35, 1.57, 0.36, 0.26, 0.38, -0.40, 2], [1.35, 1.57, 0.25, 0.17, 0.27, -0.44, 0]]; for (const c of T) for (const [u, a, x, y, z, i, v] of [[4.45, 0.74, 0.36, 0.21, 0.27, -0.28, 2], [3.30, 0.72, 0.36, 0.20, 0.27, -0.34, 0], [2.20, 0.74, 0.29, 0.16, 0.22, -0.40, 3], [5.15, 1.05, 0.16, 0.10, 0.17, -0.1, 0], [3.95, 1.16, 0.15, 0.24, 0.13, -0.5, 0], [2.85, 1.10, 0.15, 0.20, 0.13, -0.5, 0], [3.90, 0.36, 0.17, 0.10, 0.11, -0.2, 0], [2.75, 0.34, 0.15, 0.09, 0.10, -0.2, 0]]) D.push([u, c > 0 ? a : PI - a, x, y, z, i, v]);
    D.forEach(([u, a, x, y, z, t, v], i) => { const p = TRONC(u, a, y * 0.20), n = TRONC.normale(u, a); m.dans({ p }, () => { const M = m.m, C = Math.cos(a), S = Math.sin(a); m.m = (q) => M([q[0] - q[1] * n[0] * 0.6, q[1] * S - q[2] * C, q[1] * C + q[2] * S]); roc(m, [0, 0, 0], [x, y, z], 170 + i, 7, { teinte: i > 3 && h1(i, 61) < 0.3 ? 0.9 : 0.1, tour: t, dalle: 1, veine: v }); m.m = M; }); });
    for (const c of T) for (const [u, a, l] of [[3.9, 0.10, 0.17], [2.9, 0.06, 0.14], [2.0, 0.10, 0.12]]) { const p = TRONC(u, c > 0 ? a : PI - a); griffe(m, [add(p, [0, 0, -c * 0.03]), add(p, [-0.06, 0.02, c * l * 0.7]), add(p, [-0.19, 0.03, c * l])], 0.062, { na: 6, ns: 2 }); }
  }),
  /** La tête : basse, sous une arcade de pierre ; une corne entière, l'autre cassée. */
  bTete: () => fait((m) => {
    chair(m, TETE_B, [0, 4, 7], 12, 8, { jeu: 0.07, relief: (u, a) => T.reduce((s, c) => s + bosse(u, a, 1.1, c > 0 ? -0.15 : PI + 0.15, 0.7, 0.5, 0.045), 0), peint: (u, a) => [0, 0.3 * lis(0, 1, Math.sin(a)), mel(0.42, 1, lis(-1, 0.3, Math.sin(a)))] });
    roc(m, [0.06, 0.205, 0], [0.30, 0.115, 0.27], 91, 7, { teinte: 0.1, tour: -0.16 }); roc(m, [-0.17, 0.225, 0], [0.18, 0.11, 0.22], 92, 7, { teinte: 0.5 }); roc(m, [0.33, 0.075, 0], [0.15, 0.085, 0.16], 93, 7, { teinte: 0.1, tour: -0.42 });
    for (const c of T) {
      roc(m, [0.19, 0.135, c * 0.215], [0.17, 0.062, 0.085], 94 + c, 7, { teinte: 0.1, tour: -0.24 }); oeil(m, [0.225, 0.058, c * 0.248], 0.036); oeil(m, [0.150, 0.066, c * 0.283], 0.022);
      const P = [[-0.07, 0.17, c * 0.25], [-0.13, 0.27, c * 0.42], [0.02, 0.38, c * 0.55], [0.26, 0.42, c * 0.55], [0.44, 0.36, c * 0.48]]; if (c > 0) griffe(m, P, 0.110, { na: 7, ns: 2, e: 0.75 }); else { membre(m, P.slice(0, 3).map((p, i) => [...p, 0.110 - 0.022 * i]), 7, 3, { ns: 2, peint: (v) => [0, 0.45 * v, mel(0.6, 1, v)] }); }
      // les défenses de la mâchoire d'en bas
      griffe(m, [[0.30, -0.17, c * 0.17], [0.44, -0.18, c * 0.22], [0.53, -0.06, c * 0.225], [0.53, 0.07, c * 0.20]], 0.056, { na: 6, ns: 2 }); griffe(m, [[0.40, -0.17, c * 0.09], [0.49, -0.15, c * 0.105], [0.52, -0.07, c * 0.10]], 0.034, { na: 5, ns: 2 });
    }
    chair(m, corps([[-0.14, -0.13, 0.05, 0.10, 0.20], [0.10, -0.16, 0.05, 0.09, 0.225, 2.6], [0.34, -0.17, 0.04, 0.07, 0.175, 2.6], [0.47, -0.16, 0.025, 0.04, 0.10]]), [0, 3, 4], 9, 8, { peint: () => [0, 0, 0.75] }); m.boite([0.22, -0.115, 0], [0.24, 0.030, 0.16], 6, { b: 0 });
  }),
  bCuisse: () => fait((m) => patte(m, 0.46, 0.165, 0.115, { muscle: 0.42 })),
  bJambe: () => fait((m) => { patte(m, 0.46, 0.112, 0.130, { muscle: 0.12 }); roc(m, [0.17, -0.095, 0], [0.17, 0.060, 0.105], 111, 7, { teinte: 0.1 }); }),
  /** Le pied : un sabot de cuir sous une dalle, trois griffes devant, un ergot derrière. */
  bPied: () => fait((m) => { chair(m, corps([[-0.17, 0.085, 0.07, 0.085, 0.10, 2.4], [-0.05, 0.10, 0.12, 0.100, 0.155, 2.6], [0.12, 0.075, 0.085, 0.075, 0.175, 2.8], [0.23, 0.050, 0.045, 0.050, 0.130, 2.8]]), [0, 3, 3], 9, 8, { peint: (u, a) => [0, 0.2, mel(0.45, 1, lis(-0.8, 0.4, Math.sin(a)))] }); roc(m, [0.02, 0.185, 0], [0.15, 0.055, 0.125], 113, 7, { teinte: 0.1, tour: -0.22 }); for (const [z, l] of [[-0.115, 0.9], [0, 1.1], [0.115, 0.9]]) griffe(m, [[0.17, 0.070, z], [0.17 + 0.13 * l, 0.075, z * 1.2], [0.17 + 0.25 * l, 0.004, z * 1.3]], 0.062, { na: 5, ns: 2 }); griffe(m, [[-0.13, 0.07, 0], [-0.24, 0.07, 0], [-0.31, 0.01, 0]], 0.046, { na: 5, ns: 1 }); }),
  bBras1: () => fait((m) => { patte(m, 0.54, 0.185, 0.130, { muscle: 0.48, na: 8 }); roc(m, [0.06, 0.150, 0], [0.24, 0.115, 0.205], 121, 7, { teinte: 0.1 }); roc(m, [0.27, 0.135, 0.03], [0.16, 0.080, 0.145], 122, 7, { teinte: 0.5 }); }),
  /** L'avant-bras et sa masse : la roche a pris toute la main. */
  bBras2: () => fait((m) => {
    patte(m, 0.46, 0.145, 0.175, { muscle: 0.34, na: 8 }); roc(m, [0.18, 0.130, 0], [0.22, 0.085, 0.150], 131, 7, { teinte: 0.1, dalle: 1, veine: 2 }); roc(m, [0.62, 0.01, 0], [0.34, 0.31, 0.32], 132, 7, { teinte: 0.1, tour: 0.4, dalle: 1, veine: 2 });
    for (const [x, y, z, r, t] of [[0.82, 0.16, 0.13, 0.19, 0.1], [0.80, -0.19, 0.10, 0.18, 0.9], [0.50, 0.24, -0.12, 0.16, 0.1], [0.80, -0.02, -0.21, 0.17, 0.1]]) roc(m, [x, y, z], [r * 1.12, r * 0.88, r], 133 + Math.round(x * 100 + y * 50), 7, { teinte: t, tour: y * 3 });
    for (const [x, y, z] of [[0.96, 0.10, 0.02], [0.90, -0.10, 0.20], [0.92, -0.14, -0.12], [0.66, 0.31, 0.06], [0.62, -0.02, 0.32]]) { const l = Math.hypot(x - 0.58, y, z), d = [(x - 0.58) / l, y / l, z / l]; griffe(m, [add([x, y, z], d, -0.06), add([x, y, z], d, 0.07), add([x, y, z], [d[0], d[1] - 0.25, d[2]], 0.17)], 0.066, { na: 6, ns: 1 }); }
  }),
};
/** Le fouisseur est châtain, à chair pâle et griffes d'ivoire ; le soufflard a la couleur du soufre brûlé ; le broyeur, celle de la roche où il dort. uTache : le bord des plaques et la base des cornes ; uLueur : les yeux et la gorge. */
export const PEAUX = { f: { uPeint: [0.215, 0.080, 0.045], uCamp: [0.400, 0.205, 0.140], uTache: [0.640, 0.450, 0.265], uLueur: [2.6, 1.05, 0.12] }, s: { uPeint: [0.105, 0.092, 0.075], uCamp: [0.440, 0.170, 0.055], uTache: [0.780, 0.540, 0.130], uLueur: [2.8, 1.02, 0.12] }, b: { uPeint: [0.235, 0.215, 0.225], uCamp: [0.130, 0.080, 0.066], uTache: [0.640, 0.560, 0.470], uLueur: [2.5, 0.95, 0.12] } };
