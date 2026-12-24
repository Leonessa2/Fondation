// Le matériel du chantier, dessiné maison, à facettes : le sas, le plateau, l'arceau de la cale, et ce que les ROBX laissent traîner entre deux postes.
// Origine d'un objet : au sol, au milieu. Matières : 5 jaune de chantier, 6 métal sombre, 7 lumière, 9 gris d'accent, 10 caoutchouc, 11 acier brossé, 13 acier clair, 15 bronze, 22 bandes de danger, 23 grille.
import { Atelier, T, cycle, ngone, sur } from './cine-atelier.js';
import { tuyau } from './cine-pieces.js';
import { verin } from './cine-blindage.js';
const PI = Math.PI, fait = (f) => () => { const m = new Atelier(); f(m); return m.fini(); };
/** Une dalle à coins coupés, posée à plat. */
const pave = (m, [x, y, z], [w, h, d], c, mat, o = {}) => m.dans({ p: [x, y, z] }, () => m.dalle([[-w + c, -d], [w - c, -d], [w, -d + c], [w, d - c], [w - c, d], [-w + c, d], [-w, d - c], [-w, -d + c]], -h, h, mat, { b: Math.min(h * 0.5, 0.012), ...o }));
/** Une face de lames, vue de face : w, h demi-tailles. */
const lames = (m, w, h, n, mat = 13) => { m.boite([0, 0, 0], [w, h, 0.012], 6, { b: 0.004 }); for (let i = 0; i < n; i++) m.boite([0, -h + ((i + 0.5) / n) * 2 * h, 0.014], [w * 0.90, (h / n) * 0.46, 0.008], mat, { b: 0 }); };
/** Des boulons aux quatre coins, vus de face. */
const boulons = (m, w, h, r, z) => T.forEach((s) => T.forEach((t) => m.boite([s * w, t * h, z], [r, r, r * 0.7], 13, { b: 0 })));

/* ——— Le sas ——— */
/** Le demi-octogone du vantail, du côté s : r, son rayon ; x0, l'écart au joint. */
const demi = (s, r, x0 = 0) => { const k = Math.tan(PI / 8) * r; return [[x0, -r], [k, -r], [r, -k], [r, k], [k, r], [x0, r]].map(([x, z]) => [s * x, z]); };
/** Un vantail à plat : le joint à x = 0, l'épaisseur de -0,03 à 0,03. s : 1 à droite, -1 à gauche. */
const vantail = (s) => fait((m) => {
  const L = 2.76, Z = 2.60, c = s * L / 2; m.boite([c, -0.012, 0], [L / 2 - 0.004, 0.020, Z], 6, { b: 0.006 });
  // les quatre tôles des coins, puis le demi-octogone, ses deux anneaux et son cœur
  T.forEach((t) => { m.dalle([[0.06, 2.10], [0.92, 2.10], [2.10, 0.92], [2.10, 0.06], [L - 0.10, 0.06], [L - 0.10, Z - 0.10], [0.06, Z - 0.10]].map(([x, z]) => [s * x, t * z]), 0.004, 0.020, 11, { b: 0.006 }); m.dalle([[1.72, 2.02], [2.02, 1.72], [2.40, 1.72], [2.40, 2.26], [1.72, 2.26]].map(([x, z]) => [s * x, t * z]), 0.018, 0.032, 5, { b: 0.005 }); m.boite([s * 0.78, 0.024, t * 2.34], [0.50, 0.006, 0.055], 22, { b: 0 }); T.forEach((q) => m.boite([s * (2.06 + q * 0.24), 0.034, t * 2.14], [0.030, 0.006, 0.030], 6, { b: 0 })); });
  m.dalle(demi(s, 2.02, 0.02), 0.004, 0.026, 5, { b: 0.008 }); m.dalle(demi(s, 1.78, 0.02), 0.024, 0.030, 6, { b: 0 }); m.dalle(demi(s, 1.70, 0.02), 0.026, 0.036, 7, { b: 0 }); m.dalle(demi(s, 1.64, 0.02), 0.026, 0.040, 11, { b: 0.006 }); m.dalle(demi(s, 0.86, 0.02), 0.038, 0.050, 9, { b: 0.006 }); m.dalle(demi(s, 0.62, 0.02), 0.048, 0.056, 6, { b: 0 });
  // les nervures antidérapantes, en éventail
  for (const [x, z, a] of [[1.24, 0, 0], [1.02, 0.78, -PI / 4], [1.02, -0.78, PI / 4]]) m.dans({ p: [s * x, 0.044, z], a: s * a }, () => { for (let i = -2; i <= 2; i++) m.boite([i * 0.090, 0, 0], [0.026, 0.007, 0.24], 6, { b: 0 }); });
  // le joint : une lèvre de caoutchouc et ses clavettes
  m.boite([s * 0.021, 0.010, 0], [0.021, 0.024, Z + 0.10], 10, { b: 0 }); if (s > 0) m.boite([0, -0.060, 0.02], [0.24, 0.026, Z + 0.10], 6, { b: 0 }); [-2.30, -1.90, 1.90, 2.30].forEach((z) => m.boite([s * 0.17, 0.030, z], [0.12, 0.014, 0.060], 13, { b: 0.004 }));
});
export const vantailG = vantail(-1), vantailD = vantail(1);
/** Le cadre du sas : trois côtés ; le quatrième est la tranche des mâchoires. */
export const cadre = fait((m) => {
  T.forEach((s) => { m.boite([s * 2.95, 0, -0.06], [0.17, 0.110, 2.76], 6, { b: 0.012 }); m.boite([s * 2.95, 0.112, -0.06], [0.13, 0.010, 2.70], 5, { b: 0.004 }); for (let i = -3; i <= 3; i++) { m.boite([s * 2.95, 0.126, i * 0.78 - 0.06], [0.150, 0.010, 0.060], 13, { b: 0.004 }); if (i < 3) m.boite([s * 2.95, 0.124, i * 0.78 + 0.33], [0.040, 0.005, 0.17], 7, { b: 0 }); } pave(m, [s * 2.95, 0.02, -2.80], [0.20, 0.13, 0.20], 0.06, 13); });
  m.boite([0, 0, -2.80], [2.78, 0.110, 0.13], 6, { b: 0.012 }); m.boite([0, 0.112, -2.80], [2.74, 0.010, 0.09], 5, { b: 0.004 }); for (let i = -3; i <= 3; i++) m.boite([i * 0.76, 0.124, -2.80], [0.18, 0.005, 0.026], 7, { b: 0 });
});

/* ——— Le plateau qui livre une nouvelle salle ——— */
export const plateau = fait((m) => {
  pave(m, [0, -0.06, 0], [2.52, 0.060, 1.50], 0.30, 6); pave(m, [0, 0.012, 0], [2.42, 0.016, 1.40], 0.26, 11, { b: 0.006 });
  for (let i = 0; i < 9; i++) for (let j = 0; j < 4; j++) if (!((i === 0 || i === 8) && (j === 0 || j === 3))) m.boite([(i - 4) * 0.49, 0.032, (j - 1.5) * 0.62], [0.215, 0.008, 0.275], (i + j) & 1 ? 9 : 11, { b: 0.004 });
  T.forEach((s) => { m.boite([0, 0.050, s * 1.44], [2.16, 0.020, 0.030], 5, { b: 0.006 }); m.boite([0, 0.052, s * 1.385], [2.10, 0.010, 0.012], 7, { b: 0 }); m.boite([0, -0.055, s * 1.502], [2.10, 0.034, 0.010], 22, { b: 0 }); m.boite([s * 2.46, 0.050, 0], [0.030, 0.020, 1.14], 5, { b: 0.006 }); T.forEach((t) => { m.dans({ p: [s * 2.30, 0.03, t * 1.28], a: -s * t * PI / 4 }, () => m.boite([0, 0, 0], [0.24, 0.055, 0.050], 13, { b: 0.010 })); }); });
  // dessous : deux longerons, cinq traverses
  T.forEach((s) => m.boite([0, -0.200, s * 0.86], [2.30, 0.085, 0.060], 6, { b: 0.010 })); for (let i = -2; i <= 2; i++) m.boite([i * 0.98, -0.165, 0], [0.055, 0.050, 1.34], 9, { b: 0.008 });
});

/* ——— L'arceau de la cale : il se tient sur ses pieds, derrière le mécha ——— */
export const arceau = fait((m) => {
  const R = 2.18, A = Array.from({ length: 10 }, (_, i) => -0.86 + (i / 9) * (PI + 1.72)), P = A.map((a) => [Math.cos(a) * R, Math.sin(a) * R]);
  for (let i = 0; i < 9; i++) { const [a, b] = [P[i], P[i + 1]], l = Math.hypot(b[0] - a[0], b[1] - a[1]) / 2, f = Math.atan2(b[1] - a[1], b[0] - a[0]); m.dans({ p: [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2, -0.88], i: f }, () => {
    m.boite([0, 0, 0], [l * 0.985, 0.170, 0.56], 6, { b: 0.030 }); T.forEach((s) => m.boite([0, 0, s * 0.53], [l * 0.86, 0.215, 0.085], i % 3 === 1 ? 5 : 11, { b: 0.018 })); m.boite([0, 0.176, 0], [l * 0.70, 0.012, 0.30], 9, { b: 0.006 }); m.boite([0, 0.190, 0], [l * 0.56, 0.006, 0.030], 7, { b: 0 }); m.boite([0, 0.02, 0.622], [l * 0.42, 0.060, 0.010], 6, { b: 0.004 }); }); }
  // chaque nœud est bridé ; en bas, deux pieds larges
  P.forEach(([x, y], i) => { if (i === 0 || i === 9) return; m.dans({ p: [x, y, -0.88], i: A[i] }, () => { m.boite([0, 0, 0], [0.250, 0.075, 0.640], 13, { b: 0.016 }); T.forEach((s) => m.cyl([s * 0.16, 0, 0.630], [s * 0.16, 0, 0.672], 0.038, 0.032, 6, 6, { bi: 0.1 })); }); });
  T.forEach((s) => { const x = s * Math.cos(0.86) * R, y = -Math.sin(0.86) * R; m.boite([x, y - 0.28, -0.88], [0.20, 0.36, 0.50], 6, { b: 0.030 }); m.boite([x, -2.32, -0.88], [0.44, 0.11, 0.70], 5, { b: 0.024, t: [0.20, 0.10] }); T.forEach((t) => verin(m, [x + s * 0.30, -2.20, -0.88 + t * 0.36], [x + s * 0.12, y + 0.10, -0.88 + t * 0.36], 0.050)); m.boite([x, -2.30, -0.176], [0.36, 0.045, 0.010], 22, { b: 0 }); });
});

/* ——— Le matériel posé dans les salles ——— */
/** Le groupe électrogène : un bloc à ailettes sur son châssis, le radiateur au bout, l'échappement coudé. Long en z. */
export const groupe = fait((m) => {
  T.forEach((s) => { m.boite([s * 0.36, 0.045, 0], [0.050, 0.045, 0.70], 6, { b: 0.010 }); T.forEach((t) => m.boite([s * 0.36, 0.115, t * 0.44], [0.060, 0.030, 0.060], 10, { b: 0.006 })); }); [-0.52, 0, 0.52].forEach((z) => m.boite([0, 0.050, z], [0.36, 0.028, 0.040], 9, { b: 0.006 }));
  m.dans({ p: [0, 0.40, -0.06] }, () => { m.profil([[-0.30, -0.26], [0.30, -0.26], [0.35, -0.08], [0.30, 0.16], [0.18, 0.26], [-0.18, 0.26], [-0.30, 0.16], [-0.35, -0.08]], -0.42, 0.40, 5, { b: 0.014 }); for (let i = 0; i < 7; i++) m.profil([[-0.33, -0.04], [-0.32, 0.17], [-0.19, 0.29], [0.19, 0.29], [0.32, 0.17], [0.33, -0.04]], -0.33 + i * 0.105, -0.305 + i * 0.105, 6, { b: 0.004 }); });
  // le radiateur : son cadre, ses lames, le ventilateur derrière la grille
  m.boite([0, 0.42, 0.50], [0.40, 0.32, 0.085], 11, { b: 0.018 }); sur(m, [0, 0.42, 0.586], [0, 0, 1], () => { m.cyl([0, 0, -0.01], [0, 0, 0.012], 0.262, 0.262, 14, 6, { bi: 0 }); cycle(5, (i, a) => m.dans({ i: a }, () => m.boite([0.13, 0, 0.018], [0.115, 0.045, 0.006], 13, { b: 0 }))); m.cyl([0, 0, 0.010], [0, 0, 0.040], 0.060, 0.050, 8, 5, { bi: 0.1 }); T.forEach((s) => { m.boite([s * 0.13, 0, 0.034], [0.010, 0.27, 0.007], 9, { b: 0 }); m.boite([0, s * 0.13, 0.034], [0.27, 0.010, 0.007], 9, { b: 0 }); }); boulons(m, 0.35, 0.27, 0.018, 0.006); });
  // la commande, au bout opposé
  m.boite([0, 0.44, -0.56], [0.24, 0.20, 0.085], 9, { b: 0.014 }); sur(m, [0, 0.46, -0.646], [0, 0, -1], () => { m.boite([-0.05, 0.05, 0], [0.12, 0.070, 0.006], 8, { b: 0 }); [0, 1, 2].forEach((i) => m.boite([-0.12 + i * 0.07, 0.045, 0.007], [0.022, 0.014 + 0.016 * i, 0.002], 7, { b: 0 })); m.boite([0.14, 0.05, 0.010], [0.030, 0.050, 0.012], 5, { b: 0.004 }); m.boite([0, -0.10, 0.002], [0.18, 0.026, 0.004], 22, { b: 0 }); });
  tuyau(m, [[0.20, 0.62, -0.24], [0.22, 0.735, -0.24], [0.33, 0.755, -0.24], [0.42, 0.700, -0.24]], 0.046, 8, 8); m.boite([0.20, 0.66, -0.24], [0.066, 0.016, 0.066], 6, { b: 0.004 });
});
/** La cantine : coins renforcés, deux sangles, poignées. */
export const cantine = fait((m) => {
  pave(m, [0, 0.27, 0], [0.47, 0.235, 0.285], 0.05, 11); pave(m, [0, 0.555, 0], [0.495, 0.055, 0.31], 0.06, 5, { b: 0.014 }); pave(m, [0, 0.620, 0], [0.38, 0.014, 0.20], 0.04, 9); m.boite([0, 0.030, 0], [0.42, 0.030, 0.25], 6, { b: 0.008 });
  T.forEach((s) => { T.forEach((t) => m.boite([s * 0.455, 0.27, t * 0.270], [0.045, 0.262, 0.045], 6, { b: 0.012 })); m.boite([s * 0.23, 0.315, 0], [0.034, 0.305, 0.316], 6, { b: 0.008 }); m.boite([s * 0.23, 0.475, 0.322], [0.046, 0.050, 0.012], 13, { b: 0.005 }); sur(m, [s * 0.476, 0.32, 0], [s, 0, 0], () => { m.boite([0, 0, 0], [0.12, 0.060, 0.008], 6, { b: 0.003 }); m.boite([0, 0.018, 0.016], [0.080, 0.012, 0.010], 13, { b: 0.003 }); }); });
  sur(m, [0, 0.31, 0.288], [0, 0, 1], () => { m.boite([0, 0, 0], [0.150, 0.075, 0.008], 9, { b: 0.004 }); m.boite([0, 0.030, 0.009], [0.105, 0.012, 0.003], 7, { b: 0 }); m.boite([0, -0.030, 0.009], [0.105, 0.018, 0.003], 22, { b: 0 }); });
});
/** Le fût : huit pans, deux cerclages, un bouchon. */
export const fut = fait((m) => {
  const O = (r) => ngone(8, r, PI / 8); m.dalle(O(0.315), 0.03, 0.30, 11, { b: 0.012 }); m.dalle(O(0.300), 0.30, 0.62, 5, { b: 0.010 }); m.dalle(O(0.315), 0.62, 0.86, 11, { b: 0.012 }); [0.02, 0.30, 0.62, 0.86].forEach((y, i) => m.dalle(O(i % 3 ? 0.345 : 0.330), y - 0.022, y + 0.022, 6, { b: 0.008 })); m.dalle(O(0.24), 0.86, 0.905, 9, { b: 0.010 }); m.cyl([0.10, 0.90, 0.06], [0.10, 0.935, 0.06], 0.055, 0.048, 8, 13, { bi: 0.1 });
  cycle(4, (i, a) => m.dans({ a: -a }, () => { sur(m, [0.290, 0.46, 0], [1, 0, 0], () => { m.boite([0, 0, 0], [0.085, 0.085, 0.008], i % 2 ? 6 : 13, { b: 0.003 }); m.boite([0, i % 2 ? 0 : 0.040, 0.010], [0.056, 0.012, 0.003], i % 2 ? 7 : 6, { b: 0 }); }); }));
});
/** Les bouteilles : trois, sanglées sur leur socle. */
export const bouteilles = fait((m) => {
  m.dalle(ngone(6, 0.315, 0), 0, 0.055, 6, { b: 0.012 }); m.dalle(ngone(6, 0.285, 0), 0.055, 0.075, 5, { b: 0.006 });
  cycle(3, (i, a) => { const x = Math.cos(a + 0.52) * 0.150, z = Math.sin(a + 0.52) * 0.150, h = 0.88; m.cyl([x, 0.07, z], [x, h, z], 0.128, 0.128, 10, i ? 5 : 13, { bi: 0.05 }); m.cyl([x, h - 0.006, z], [x, h + 0.085, z], 0.126, 0.052, 10, i ? 5 : 13, { bi: 0.05 }); m.cyl([x, h + 0.08, z], [x, h + 0.155, z], 0.034, 0.034, 8, 15, { bi: 0.1 }); m.boite([x, h + 0.170, z], [0.055, 0.014, 0.018], 6, { b: 0.004, a: -a }); m.cyl([x, 0.62, z], [x, 0.66, z], 0.131, 0.131, 10, 7, { bi: 0 }); });
  [0.30, 0.76].forEach((y) => m.dalle(ngone(6, 0.300, 0), y - 0.020, y + 0.020, 6, { b: 0.006 })); m.cyl([0, 0.06, 0], [0, 1.00, 0], 0.030, 0.026, 6, 9, { bi: 0 });
});
/** La soufflerie : une virole sur ses pieds, l'hélice, un départ de gaine ; elle souffle vers x. */
export const soufflerie = fait((m) => {
  T.forEach((s) => { m.boite([s * 0.44, 0.030, 0], [0.050, 0.030, 0.47], 6, { b: 0.010 }); T.forEach((t) => { m.solide([[s * 0.44 - 0.03, 0.05, t * 0.40 - 0.03], [s * 0.44 + 0.03, 0.05, t * 0.40 - 0.03], [s * 0.44 + 0.03, 0.05, t * 0.40 + 0.03], [s * 0.44 - 0.03, 0.05, t * 0.40 + 0.03], [s * 0.40 - 0.03, 0.62, t * 0.36 - 0.03], [s * 0.40 + 0.03, 0.62, t * 0.36 - 0.03], [s * 0.40 + 0.03, 0.62, t * 0.36 + 0.03], [s * 0.40 - 0.03, 0.62, t * 0.36 + 0.03]], [[3, 2, 1, 0], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]].map((f) => f.slice().reverse()), 9, 0.008); }); });
  // la virole : douze pans, ouverte aux deux bouts
  const V = (x, r) => ngone(12, r, PI / 12).map(([a, b]) => [x, 0.80 + a, b]); m.peau([V(-0.56, 0.33), V(-0.60, 0.46), V(-0.50, 0.49), V(-0.30, 0.45), V(0.30, 0.45), V(0.50, 0.49), V(0.60, 0.46), V(0.56, 0.33)], (i, j) => (j === 3 ? 5 : j === 1 || j === 5 ? 13 : 6), { vif: 0.9, bouts: [0, 0] }); m.peau([V(-0.56, 0.39), V(0.56, 0.39)].reverse().map((L) => L.slice().reverse()), 6, { vif: 0.9, bouts: [1, 1], mb: 23 });
  T.forEach((s) => sur(m, [s * 0.575, 0.80, 0], [s, 0, 0], () => { cycle(6, (i, a) => m.dans({ i: a }, () => m.boite([0.20, 0, 0.006], [0.155, 0.055, 0.008], 13, { b: 0 }))); m.cyl([0, 0, -0.02], [0, 0, 0.055], 0.085, 0.065, 8, 5, { bi: 0.1 }); [-0.18, 0, 0.18].forEach((x) => m.boite([x, 0, 0.040], [0.008, 0.40 - Math.abs(x) * 0.35, 0.006], 9, { b: 0 })); }));
  m.boite([0, 1.29, 0], [0.20, 0.050, 0.10], 9, { b: 0.010 }); m.boite([0, 1.30, 0.104], [0.14, 0.014, 0.004], 7, { b: 0 }); T.forEach((s) => sur(m, [0, 0.80, s * 0.440], [0, 0, s], () => { m.boite([0, 0, 0], [0.17, 0.085, 0.014], 6, { b: 0.005 }); m.boite([0, 0, 0.015], [0.13, 0.034, 0.004], 22, { b: 0 }); }));
});
/** Le casier d'outils : deux portes, trois tiroirs, un voyant par compartiment. */
export const casier = fait((m) => {
  m.boite([0, 0.030, 0], [0.37, 0.030, 0.18], 6, { b: 0.008 }); m.boite([0, 0.64, -0.01], [0.385, 0.600, 0.195], 11, { b: 0.018 }); m.boite([0, 1.255, 0], [0.400, 0.024, 0.215], 5, { b: 0.010 });
  T.forEach((s) => { sur(m, [s * 0.190, 0.905, 0.186], [0, 0, 1], () => { m.boite([0, 0, 0], [0.172, 0.290, 0.014], 5, { b: 0.008 }); m.dans({ p: [0, 0.135, 0.012] }, () => lames(m, 0.110, 0.075, 4)); m.boite([-s * 0.130, -0.060, 0.024], [0.014, 0.075, 0.012], 13, { b: 0.004 }); m.boite([0, -0.215, 0.015], [0.110, 0.020, 0.003], 22, { b: 0 }); }); m.boite([s * 0.392, 0.64, -0.01], [0.012, 0.52, 0.12], 6, { b: 0.004 }); });
  [0.130, 0.310, 0.490].forEach((y, i) => sur(m, [0, y, 0.186], [0, 0, 1], () => { m.boite([0, 0, 0], [0.352, 0.080, 0.014], 9, { b: 0.008 }); m.boite([0, 0.030, 0.026], [0.170, 0.012, 0.012], 13, { b: 0.004 }); m.boite([0.290, 0, 0.016], [0.020, 0.020, 0.003], i ? 7 : 14, { b: 0 }); }));
});
/** Le socle de charge : la pile s'y pose, à 0,40 du sol. */
export const socleCharge = fait((m) => {
  pave(m, [0, 0.10, 0], [0.21, 0.10, 0.17], 0.05, 6); pave(m, [0, 0.29, 0], [0.17, 0.092, 0.14], 0.045, 11); m.dalle(ngone(6, 0.150, 0), 0.38, 0.400, 9, { b: 0.006 }); m.dalle(ngone(6, 0.158, 0), 0.366, 0.380, 7, { b: 0 }); m.boite([0, 0.47, -0.200], [0.120, 0.090, 0.035], 5, { b: 0.012 }); m.boite([0, 0.34, -0.175], [0.105, 0.20, 0.040], 6, { b: 0.008 });
  T.forEach((s) => m.boite([s * 0.075, 0.545, -0.150], [0.018, 0.018, 0.040], 15, { b: 0.004 })); sur(m, [0, 0.10, 0.172], [0, 0, 1], () => { m.boite([0, 0, 0], [0.125, 0.050, 0.008], 9, { b: 0.003 }); [0, 1, 2].forEach((i) => m.boite([-0.070 + i * 0.070, 0, 0.009], [0.024, 0.018, 0.003], 7, { b: 0 })); });
});
/** La pile : une cellule à six pans, sa poignée, sa fenêtre de charge. */
export const cellule = fait((m) => {
  const O = (r) => ngone(6, r, 0); m.dalle(O(0.118), 0, 0.085, 6, { b: 0.010 }); m.dalle(O(0.104), 0.085, 0.125, 7, { b: 0 }); m.dalle(O(0.112), 0.125, 0.275, 5, { b: 0.008 }); m.dalle(O(0.104), 0.275, 0.300, 7, { b: 0 }); m.dalle(O(0.118), 0.300, 0.360, 6, { b: 0.010 }); T.forEach((s) => m.boite([s * 0.060, 0.385, 0], [0.012, 0.026, 0.018], 13, { b: 0.003 })); m.boite([0, 0.411, 0], [0.072, 0.010, 0.018], 13, { b: 0.004 });
});
