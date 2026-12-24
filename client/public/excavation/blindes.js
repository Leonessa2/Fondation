// Le mécha, dessiné maison : un engin de mine de six mètres, à facettes, en quatre châssis. Chaque pièce se pose sur un os du squelette OS.
// Repère d'un corps : x devant, y haut, z à droite ; une unité vaut une case (2 m), agrandie de moitié à la pose. Repère d'un os : x le long de l'os.
// Matières : 5 peinture, 6 métal sombre, 7 lumière, 8 verre, 9 couleur d'accent, 10 caoutchouc, 13 acier clair, 15 bronze, 22 bandes de danger.
import { Atelier, T, cycle, ngone, sur, add, nrm, cross } from './cine-atelier.js';
import { tuyau, boule } from './cine-pieces.js';
import { insigne, verin } from './cine-blindage.js';
const PI = Math.PI;
/** Les os : la taille au-dessus du sol, les attaches vues de la taille, les longueurs. */
export const OS = { taille: 1.22, hanche: [0, -0.232, 0.256], epaule: [0, 0.508, 0.392], cou: [0.06, 0.655, 0], cuisse: 0.342, tibia: 0.501, pied: 0.156, bras: 0.257, avant: 0.465 };
/** Ce que le jeu accroche au corps : phares, tuyères, places des équipements [x, y, z, taille]. */
export const PRISES = { phare: [0.330, 0.700, 0.200], tuyere: [-0.405, 0.170, 0.175], dos: [-0.640, 0.300, 0, 0.92], epd: [-0.120, 0.815, 0.265, 0.80], epg: [-0.120, 0.815, -0.265, 0.80], bas: [-0.440, -0.140, 0, 0.72] };

/* ——— Les outils ——— */
/** Tourne puis place ce que dessine f : x, y, z sont des tours autour de chaque axe, dans cet ordre. */
const tour = (m, { p = [0, 0, 0], x = 0, y = 0, z = 0, k = [1, 1, 1] }, f) => {
  const [a, b, c, d, e, g] = [Math.cos(x), Math.sin(x), Math.cos(y), Math.sin(y), Math.cos(z), Math.sin(z)], av = m.m;
  m.m = (q) => { let [X, Y, Z] = [q[0] * k[0], q[1] * k[1], q[2] * k[2]]; [Y, Z] = [Y * a - Z * b, Y * b + Z * a]; [X, Z] = [X * c + Z * d, -X * d + Z * c]; [X, Y] = [X * e - Y * g, X * g + Y * e]; const r = [X + p[0], Y + p[1], Z + p[2]]; return av ? av(r) : r; };
  f(m); m.m = av;
};
/** Un caisson à pans : le contour L (x, y), resserré autour de c à chaque tranche [z, k]. */
const caisson = (m, L, c, Z, mat, b = 0.010) => {
  const n = L.length, av = L.map((_, i) => i); let s = 0; L.forEach((p, i) => { const q = L[(i + 1) % n]; s += p[0] * q[1] - q[0] * p[1]; }); if (s < 0) L = L.slice().reverse();
  const F = [av.slice().reverse(), av.map((i) => i + n)]; for (let i = 0; i < n; i++) { const j = (i + 1) % n; F.push([i, j, j + n, i + n]); }
  const T2 = ([z, k, dx = 0, dy = 0]) => L.map(([x, y]) => [c[0] + (x - c[0]) * k + dx, c[1] + (y - c[1]) * k + dy, z]); for (let i = 0; i < Z.length - 1; i++) m.solide([...T2(Z[i]), ...T2(Z[i + 1])], F, Array.isArray(mat) ? mat[i] : mat, b);
};
/** Une tôle pliée : le tracé P (x, y), d'épaisseur e, large de deux fois L (un nombre, ou un par point). Chaque pli reste une arête franche. */
const pliee = (m, P, e, L, mat, b = 0.008) => {
  const N = P.map((p, i) => { const a = P[Math.max(0, i - 1)], c = P[Math.min(P.length - 1, i + 1)], u = nrm([p[0] - a[0], p[1] - a[1], 0]), v = nrm([c[0] - p[0], c[1] - p[1], 0]), t = nrm(i === 0 ? v : i === P.length - 1 ? u : add(u, v)), r = i === 0 || i === P.length - 1 ? u : v, k = 1 / Math.max(0.5, i === 0 || i === P.length - 1 ? 1 : Math.abs(t[0] * r[0] + t[1] * r[1])); return [-t[1] * e * k, t[0] * e * k]; });
  const l = (i) => (Array.isArray(L) ? L[i] : L), Q = (i, z, h) => [P[i][0] + N[i][0] * h, P[i][1] + N[i][1] * h, z * l(i)], F = [[0, 1, 2, 3], [7, 6, 5, 4], [0, 4, 5, 1], [1, 5, 6, 2], [2, 6, 7, 3], [3, 7, 4, 0]], dos = F.map((q) => q.slice().reverse());
  for (let i = 0; i < P.length - 1; i++) m.solide([Q(i, -1, 0), Q(i, 1, 0), Q(i + 1, 1, 0), Q(i + 1, -1, 0), Q(i, -1, 1), Q(i, 1, 1), Q(i + 1, 1, 1), Q(i + 1, -1, 1)], e > 0 ? F : dos, Array.isArray(mat) ? mat[i] : mat, b);
};
/** Une plaque à coins coupés, vue de face : w, h demi-tailles, e épaisseur, c la coupe ; quatre boulons si bo. */
const plaque = (m, w, h, e, mat, { c = Math.min(w, h) * 0.32, b = e * 0.3, bo = 0, bas = 1 } = {}) => {
  m.profil([[-w * bas + c, -h], [w * bas - c, -h], [w * bas, -h + c], [w, h - c], [w - c, h], [-w + c, h], [-w, h - c], [-w * bas, -h + c]], 0, e, mat, { b });
  if (bo) T.forEach((s) => T.forEach((t) => m.boite([s * (w * (t < 0 ? bas : 1) - c * 0.95), t * (h - c * 0.95), e], [bo, bo, bo * 0.6], 6, { b: 0 })));
};
/** Une ouïe : un cadre sombre et ses lames, vue de face. */
const ouie = (m, w, h, n, mat = 13) => { m.boite([0, 0, -0.004], [w, h, 0.010], 6, { b: 0.004 }); for (let i = 0; i < n; i++) tour(m, { p: [0, -h + ((i + 0.5) / n) * 2 * h, 0.008], x: 0.6 }, () => m.boite([0, 0, 0], [w * 0.90, h / n * 0.42, 0.004], mat, { b: 0 })); };
/** Une articulation : le tambour, ses deux flasques, l'écrou. Axe z, de z0 à z1. */
const rotule = (m, x, y, r, z0, z1, { cap = 9, n = 16 } = {}) => {
  m.cyl([x, y, z0], [x, y, z1], r, r, n, 6, { bi: 0.10 });
  for (const [z, d] of [[z0, -1], [z1, 1]]) { m.cyl([x, y, z - d * 0.012], [x, y, z + d * 0.014], r * 1.12, r * 1.05, n, 13, { bi: 0.08 }); m.cyl([x, y, z + d * 0.012], [x, y, z + d * 0.026], r * 0.70, r * 0.64, 8, cap, { bi: 0.10 }); m.cyl([x, y, z + d * 0.024], [x, y, z + d * 0.036], r * 0.26, r * 0.22, 6, 6, { bi: 0.10 }); }
};
/** Une gaine annelée entre deux points. */
const gaine = (m, P, r) => { tuyau(m, P, r, 6, 8); };

/* ——— Ce qui change d'un châssis à l'autre ——— */
/** large : l'épaisseur du blindage ; ep : l'épaulière ; tete, dos : le dessin ; pied : la largeur des bottes. */
const STYLE = {
  polyvalent: { large: 1, ep: 1, pied: 1, jambe: 1 },
  porteur: { large: 1.14, ep: 1.18, pied: 1.26, jambe: 1.16 },
  eclaireur: { large: 0.84, ep: 0.80, pied: 0.88, jambe: 0.84 },
  foreur: { large: 1.12, ep: 1.10, pied: 1.12, jambe: 1.10 },
};

/* ——— Le bassin : la taille à l'origine ——— */
const bassin = (m, id) => {
  const g = STYLE[id].large;
  m.cyl([0, -0.070, 0], [0, 0.020, 0], 0.165, 0.150, 16, 6, { bi: 0.08 }); m.cyl([0, -0.030, 0], [0, -0.004, 0], 0.176, 0.176, 16, 13, { bi: 0.05 }); m.boite([0, -0.170, 0], [0.115, 0.115, 0.125], 6, { b: 0.02 });
  // le tablier : un coin d'acier peint devant, un contrepoids derrière
  caisson(m, [[0.060, -0.045], [0.185, -0.055], [0.215, -0.120], [0.185, -0.285], [0.125, -0.375], [0.070, -0.330]], [0.12, -0.2], [[-0.105 * g, 0.86], [-0.062 * g, 1], [0.062 * g, 1], [0.105 * g, 0.86]], [5, 13, 5]);
  sur(m, [0.206, -0.180, 0], [1, 0.20, 0], () => { m.profil([[-0.036, -0.052], [0.036, -0.052], [0.044, 0.030], [-0.044, 0.030]], 0, 0.012, 6, { b: 0.003 }); m.boite([0, -0.012, 0.012], [0.026, 0.026, 0.003], 22, { b: 0 }); });
  caisson(m, [[-0.060, -0.040], [-0.205, -0.055], [-0.250, -0.130], [-0.215, -0.265], [-0.110, -0.315], [-0.060, -0.280]], [-0.15, -0.18], [[-0.120 * g, 0.82], [-0.075 * g, 1], [0.075 * g, 1], [0.120 * g, 0.82]], [6, 5, 6]);
  sur(m, [-0.234, -0.150, 0], [-1, 0.10, 0], () => ouie(m, 0.052, 0.042, 4)); m.boite([-0.150, -0.045, 0], [0.050, 0.014, 0.060], 13, { b: 0.005 });
  T.forEach((s) => {
    rotule(m, 0, OS.hanche[1], 0.112, Math.min(s * 0.115, s * 0.235), Math.max(s * 0.115, s * 0.235), { cap: 6 });
    // la jupe : deux tôles pendues à la ceinture, qui couvrent la hanche sans la toucher
    tour(m, { p: [0, -0.045, s * 0.165], x: -s * 0.34 }, () => { m.boite([0, -0.004, s * 0.040], [0.115, 0.020, 0.062 * g], 13, { b: 0.007 }); });
    verin(m, [0.085, -0.075, s * 0.130], [0.110, -0.270, s * 0.150], 0.018, { n: 8 });
  });
};

/* ——— Le corps : la taille à l'origine, les épaules à OS.epaule ——— */
const COFFRE = [[0.110, 0.180], [0.275, 0.240], [0.372, 0.375], [0.375, 0.545], [0.265, 0.690], [0.020, 0.745], [-0.215, 0.705], [-0.275, 0.560], [-0.250, 0.310], [-0.110, 0.190]];
const corps = (m, id) => {
  const g = STYLE[id].large, W = 0.300 * (0.55 + 0.45 * g);
  // l'abdomen : une colonne annelée, deux vérins devant, deux derrière, deux tôles sur les côtés
  for (let i = 0; i < 4; i++) m.cyl([0, 0.012 + i * 0.045, 0], [0.006, 0.048 + i * 0.045, 0], 0.150 - (i % 2) * 0.016, 0.154 - (i % 2) * 0.016, 14, i % 2 ? 13 : 6, { bi: 0.10 });
  T.forEach((s) => { verin(m, [0.100, 0.020, s * 0.118], [0.165, 0.270, s * 0.155], 0.024, { n: 8 }); verin(m, [-0.105, 0.020, s * 0.105], [-0.145, 0.250, s * 0.150], 0.020, { n: 8 }); sur(m, [0.010, 0.120, s * 0.165], [0.05, -0.25, s], () => plaque(m, 0.070, 0.060, 0.022, 5, { bas: 0.80 })); });
  // le coffre : une nef à dix pans, plus étroite aux flancs ; les joints sombres séparent les tôles
  caisson(m, COFFRE, [0.05, 0.49], [[-W, 0.68], [-0.178, 0.93], [-0.166, 0.93], [-0.098, 1], [0.098, 1], [0.166, 0.93], [0.178, 0.93], [W, 0.68]], [5, 6, 5, 6, 5, 6, 5], 0.012);
  // le plastron : deux tôles en coin, qui débordent, et leur ouïe
  T.forEach((s) => {
    sur(m, [0.380, 0.472, s * 0.162], [1, -0.02, s * 0.46], () => { plaque(m, 0.104, 0.120 * (0.6 + 0.4 * g), 0.036, 5, { bo: 0.0055, bas: 0.80, c: 0.034 }); tour(m, { p: [0, -0.022, 0.036] }, () => ouie(m, 0.058, 0.046, 4)); m.boite([0, 0.066, 0.037], [0.062, 0.015, 0.003], 22, { b: 0 }); });
    sur(m, [0.276, 0.282, s * 0.118], [0.80, -0.66, s * 0.28], () => plaque(m, 0.080, 0.058, 0.026, 13, { bo: 0.005 }));
    // le phare : un bloc carré, posé sur le haut du buste
    const [x, y, z] = PRISES.phare; m.boite([x - 0.030, y - 0.040, s * z], [0.040, 0.020, 0.036], 6, { b: 0.006 }); m.boite([x, y, s * z], [0.046, 0.036, 0.056], 13, { b: 0.010, t: [0.10, 0.06] }); m.boite([x + 0.046, y - 0.002, s * z], [0.004, 0.024, 0.043], 7, { b: 0 }); m.boite([x + 0.030, y + 0.040, s * z], [0.040, 0.007, 0.060], 6, { b: 0.003 });
    // les flancs : une ouïe sous le bras, sa grille, une durite
    sur(m, [0.040, 0.338, s * (W * 0.86)], [0.05, -0.34, s], () => { plaque(m, 0.115, 0.062, 0.020, 6, { c: 0.024 }); tour(m, { p: [0, 0, 0.022] }, () => ouie(m, 0.078, 0.036, 4)); });
    gaine(m, [[-0.180, 0.300, s * 0.200], [-0.090, 0.190, s * 0.225], [0.060, 0.170, s * 0.205], [0.150, 0.235, s * 0.185]], 0.016);
    // l'épaule : le moyeu qui sort du coffre
    m.cyl([0, OS.epaule[1], s * 0.215], [0, OS.epaule[1], s * 0.335], 0.118, 0.104, 16, 6, { bi: 0.08 }); m.cyl([0, OS.epaule[1], s * 0.285], [0, OS.epaule[1], s * 0.312], 0.122, 0.122, 16, 9, { bi: 0.06 });
    // la selle d'épaule : plate, c'est là que se montent les équipements
    m.boite([-0.120, 0.715, s * 0.225], [0.100, 0.040, 0.060], 6, { b: 0.008 }); m.boite([-0.120, 0.745, s * 0.245], [0.126, 0.016, 0.084], 13, { b: 0.006 }); m.boite([-0.120, 0.763, s * 0.245], [0.086, 0.007, 0.060], 6, { b: 0.003 }); T.forEach((t) => m.boite([-0.120 + t * 0.104, 0.763, s * 0.245], [0.010, 0.008, 0.060], 9, { b: 0 }));
  });
  // la porte du poste, au milieu : son cadre, sa poignée, un trait de lumière, l'emblème
  sur(m, [0.372, 0.440, 0], [1, -0.06, 0], () => { plaque(m, 0.070, 0.128, 0.030, 13, { c: 0.024, bas: 0.80 }); m.boite([0, -0.074, 0.032], [0.034, 0.010, 0.008], 6, { b: 0.002 }); m.boite([0, 0.096, 0.032], [0.036, 0.006, 0.003], 7, { b: 0 }); T.forEach((s) => m.boite([s * 0.052, 0.020, 0.032], [0.005, 0.052, 0.004], 6, { b: 0 })); tour(m, { p: [0, 0.024, 0] }, () => insigne(m, 0.034, 0.030, 1)); });
  // le col : la gorge où tourne la tête, deux garde-cou qui montent
  m.cyl([OS.cou[0], 0.700, 0], [OS.cou[0], 0.760, 0], 0.112, 0.098, 14, 6, { bi: 0.10 });
  T.forEach((s) => caisson(m, [[-0.130, 0.700], [0.190, 0.690], [0.215, 0.740], [0.120, 0.830], [-0.110, 0.880], [-0.165, 0.800]], [0.02, 0.78], [[s * 0.122, 0.96], [s * 0.160, 1], [s * 0.186, 0.80]].sort((a, b) => a[0] - b[0]), 5, 0.008));
  dos(m, id, g); toit(m, id);
};
/** Le sac : le groupe de puissance, deux échappements, deux tuyères sous le sac, et la cage qui protège la tête. */
const dos = (m, id, g) => {
  caisson(m, [[-0.225, 0.300], [-0.420, 0.285], [-0.500, 0.370], [-0.505, 0.660], [-0.430, 0.790], [-0.225, 0.800]], [-0.36, 0.55], [[-0.235 * g, 0.84], [-0.160, 1], [-0.148, 0.97], [0.148, 0.97], [0.160, 1], [0.235 * g, 0.84]], [5, 13, 6, 13, 5], 0.012);
  sur(m, [-0.500, 0.530, 0], [-1, 0, 0], () => { plaque(m, 0.108, 0.108, 0.020, 6, { c: 0.028 }); tour(m, { p: [0, 0.040, 0.022] }, () => ouie(m, 0.082, 0.050, 6)); m.boite([0, -0.062, 0.022], [0.080, 0.022, 0.004], 22, { b: 0 }); });
  T.forEach((s) => {
    // l'échappement : coudé, sa bouche tournée vers l'arrière
    m.cyl([-0.330, 0.770, s * 0.165], [-0.350, 0.905, s * 0.172], 0.042, 0.042, 12, 13, { bi: 0.06 }); m.cyl([-0.334, 0.800, s * 0.1665], [-0.342, 0.845, s * 0.169], 0.050, 0.050, 12, 6, { bi: 0.05 }); boule(m, [-0.350, 0.905, s * 0.172], 0.042, 13, 12); m.cyl([-0.350, 0.905, s * 0.172], [-0.440, 0.955, s * 0.182], 0.041, 0.047, 12, 13, { bi: 0.05, mc: 6 });
    // le flanc du sac : bouteille et colliers
    m.cyl([-0.370, 0.400, s * 0.268 * g], [-0.370, 0.670, s * 0.268 * g], 0.052, 0.052, 14, 9, { bi: 0.24 }); [0.450, 0.620].forEach((y) => m.cyl([-0.370, y - 0.012, s * 0.268 * g], [-0.370, y + 0.012, s * 0.268 * g], 0.058, 0.058, 14, 13, { bi: 0.05 }));
    // la tuyère
    const [x, y, z] = PRISES.tuyere; m.cyl([x + 0.015, 0.320, s * z], [x, y + 0.085, s * z], 0.066, 0.056, 14, 6, { bi: 0.06 }); m.cyl([x, y + 0.090, s * z], [x - 0.005, y, s * z], 0.056, 0.082, 14, 13, { bi: 0.04, mc: 6 }); m.cyl([x - 0.004, y + 0.012, s * z], [x - 0.005, y - 0.003, s * z], 0.056, 0.056, 12, 7, { bi: 0 });
  });
};
/** Ce qui protège la tête : la cage du polyvalent, le râtelier du porteur, les ailerons de l'éclaireur, l'auvent du foreur. */
const toit = (m, id) => {
  const rampe = (x, y, l) => { m.boite([x, y, 0], [0.022, 0.018, l], 13, { b: 0.005 }); m.boite([x + 0.022, y, 0], [0.004, 0.011, l - 0.012], 7, { b: 0 }); };
  if (id === 'polyvalent') {
    T.forEach((s) => { tuyau(m, [[-0.215, 0.780, s * 0.132], [-0.200, 0.985, s * 0.132], [-0.110, 1.050, s * 0.130], [0.120, 1.040, s * 0.122], [0.232, 0.940, s * 0.132], [0.262, 0.720, s * 0.140]], 0.018, 9, 8); m.boite([-0.214, 0.800, s * 0.132], [0.032, 0.026, 0.030], 13, { b: 0.006 }); m.boite([0.262, 0.728, s * 0.140], [0.026, 0.022, 0.026], 13, { b: 0.006 }); });
    for (const [x, y] of [[-0.130, 1.040], [-0.030, 1.050], [0.065, 1.046]]) m.boite([x, y + 0.012, 0], [0.028, 0.009, 0.134], 9, { b: 0.004 }); rampe(0.130, 1.056, 0.092);
  }
  if (id === 'porteur') {
    T.forEach((s) => { tuyau(m, [[-0.470, 0.740, s * 0.170], [-0.480, 0.990, s * 0.170], [-0.400, 1.050, s * 0.170], [-0.250, 1.050, s * 0.170], [-0.215, 0.980, s * 0.160], [-0.210, 0.780, s * 0.150]], 0.020, 9, 8); m.boite([-0.470, 0.770, s * 0.170], [0.034, 0.030, 0.030], 13, { b: 0.006 }); });
    for (const [x, y] of [[-0.478, 0.880], [-0.478, 0.960], [-0.390, 1.050], [-0.270, 1.050]]) m.boite([x, y, 0], [0.012, 0.012, 0.168], 9, { b: 0.003 }); rampe(-0.205, 1.000, 0.110);
  }
  if (id === 'eclaireur') T.forEach((s) => { m.profil([[-0.420, 0.760], [-0.300, 0.780], [-0.440, 1.080], [-0.530, 1.110], [-0.500, 0.900]], s * 0.150, s * 0.172, 5, { b: 0.006 }); m.profil([[-0.440, 1.000], [-0.412, 1.020], [-0.446, 1.086], [-0.534, 1.116], [-0.525, 1.040]], s * 0.146, s * 0.176, 9, { b: 0.004 }); m.boite([-0.360, 0.775, s * 0.161], [0.080, 0.024, 0.026], 13, { b: 0.006 }); });
  if (id === 'foreur') {
    caisson(m, [[-0.230, 0.985], [-0.130, 1.045], [0.130, 1.030], [0.290, 0.945], [0.300, 0.915], [0.120, 0.985], [-0.120, 1.000], [-0.225, 0.945]], [0.02, 1], [[-0.165, 0.92], [-0.110, 1], [0.110, 1], [0.165, 0.92]], [9, 5, 9], 0.007); T.forEach((s) => { m.cyl([-0.200, 0.760, s * 0.135], [-0.190, 0.975, s * 0.135], 0.020, 0.018, 8, 6, { bi: 0.05 }); m.cyl([0.225, 0.730, s * 0.140], [0.200, 0.965, s * 0.130], 0.018, 0.016, 8, 6, { bi: 0.05 }); m.boite([0.226, 0.735, s * 0.140], [0.028, 0.024, 0.026], 13, { b: 0.006 }); });
    sur(m, [0.215, 0.990, 0], [0.46, 0.88, 0], () => m.boite([0, 0, 0.002], [0.086, 0.030, 0.004], 22, { b: 0 })); m.boite([0.286, 0.914, 0], [0.014, 0.014, 0.080], 13, { b: 0.004 }); m.boite([0.301, 0.914, 0], [0.003, 0.009, 0.070], 7, { b: 0 });
  }
};

/* ——— La tête : le cou à l'origine. Un casque de mineur blindé : visière large, lampe au front ——— */
const tete = (m, id) => {
  m.cyl([0, 0.010, 0], [0, 0.075, 0], 0.062, 0.070, 14, 6, { bi: 0.10 });
  const K = { polyvalent: 1.14, porteur: 1.18, eclaireur: 1.10, foreur: 1.14 }[id];
  tour(m, { p: [0, 0.050, 0], k: [K, K, K] }, () => {
    caisson(m, [[-0.105, 0.030], [0.075, 0.010], [0.150, 0.040], [0.168, 0.095], [0.120, 0.185], [0.020, 0.222], [-0.085, 0.195], [-0.128, 0.110]], [0.02, 0.11], [[-0.108, 0.74], [-0.072, 1], [0.072, 1], [0.108, 0.74]], 5, 0.009);
    // la visière : un bandeau de verre sombre, un trait froid
    caisson(m, [[0.070, 0.078], [0.172, 0.072], [0.180, 0.104], [0.150, 0.138], [0.070, 0.140]], [0.08, 0.105], [[-0.098, 0.86], [-0.066, 1], [0.066, 1], [0.098, 0.86]], 8, 0.004); T.forEach((s) => m.boite([0.176, 0.106, s * 0.036], [0.004, 0.007, 0.024], 7, { b: 0 }));
    // la mentonnière et ses deux filtres
    caisson(m, [[0.060, -0.004], [0.158, 0.010], [0.184, 0.040], [0.166, 0.066], [0.060, 0.066]], [0.11, 0.03], [[-0.074, 0.80], [-0.040, 1], [0.040, 1], [0.074, 0.80]], 13, 0.005); T.forEach((s) => { m.cyl([0.120, 0.028, s * 0.062], [0.150, 0.020, s * 0.088], 0.024, 0.022, 10, 6, { bi: 0.10 }); m.cyl([-0.010, 0.105, s * 0.100], [-0.010, 0.105, s * 0.122], 0.040, 0.034, 8, 13, { bi: 0.10 }); m.cyl([-0.010, 0.105, s * 0.120], [-0.010, 0.105, s * 0.127], 0.016, 0.016, 8, 9, { bi: 0 }); });
    // l'arête du casque, la lampe
    m.boite([-0.010, 0.222, 0], [0.090, 0.012, 0.020], id === 'polyvalent' ? 9 : 13, { b: 0.004, i: 0.02 });
    if (id !== 'eclaireur') { m.cyl([0.095, 0.196, 0], [0.142, 0.186, 0], 0.030, 0.036, 8, 13, { bi: 0.08 }); m.cyl([0.140, 0.1865, 0], [0.147, 0.185, 0], 0.027, 0.027, 8, 7, { bi: 0 }); }
    if (id === 'eclaireur') { T.forEach((s) => { m.boite([-0.050, 0.225, s * 0.070], [0.050, 0.055, 0.008], 13, { b: 0.004, t: [0.5, 0], d: [-0.030, 0] }); m.cyl([-0.075, 0.210, s * 0.085], [-0.130, 0.390, s * 0.100], 0.006, 0.003, 6, 6, { bi: 0 }); }); m.cyl([0.100, 0.178, 0.030], [0.150, 0.168, 0.030], 0.028, 0.030, 10, 6, { bi: 0.08 }); m.cyl([0.148, 0.1685, 0.030], [0.153, 0.1675, 0.030], 0.023, 0.023, 10, 7, { bi: 0 }); }
    if (id === 'foreur') for (let i = 0; i < 3; i++) m.boite([0.112 - i * 0.050, 0.205 + i * 0.012, 0], [0.018, 0.020, 0.050 - i * 0.004], 13, { b: 0.005, i: -0.35 });
    if (id === 'porteur') T.forEach((s) => m.boite([-0.040, 0.205, s * 0.075], [0.060, 0.016, 0.026], 9, { b: 0.005 }));
    if (id === 'polyvalent') { m.cyl([-0.085, 0.190, -0.075], [-0.110, 0.360, -0.080], 0.006, 0.003, 6, 6, { bi: 0 }); m.boite([-0.111, 0.366, -0.080], [0.007, 0.007, 0.007], 7, { b: 0 }); }
  });
};

/* ——— Les bras. Repère : x vers la main, y vers le dehors ; f : le côté de l'avant (1 à gauche, -1 à droite) ——— */
const bras = (m, id, f) => {
  const E = STYLE[id].ep, L = OS.bras;
  boule(m, [0, 0, 0], 0.098, 6, 16); m.cyl([0.050, 0, 0], [L - 0.030, 0, 0], 0.058, 0.054, 12, 6, { bi: 0.06 });
  caisson(m, [[0.085, -0.072], [0.205, -0.066], [0.222, -0.030], [0.222, 0.050], [0.195, 0.078], [0.095, 0.082], [0.075, 0.040], [0.075, -0.040]], [0.150, 0], [[-0.078, 0.80], [-0.046, 1], [0.046, 1], [0.078, 0.80]], [5, 13, 5], 0.007);
  verin(m, [0.060, -0.082, f * -0.030], [L - 0.020, -0.090, f * -0.030], 0.017, { n: 8 });
  // l'épaulière : une tôle pliée en quatre pans, doublée, qui coiffe l'épaule
  tour(m, { p: [0.005, 0.012, 0], k: [E, E, E] }, () => {
    const Z = 0.172, P = [[-0.158, -0.070], [-0.172, 0.050], [-0.098, 0.152], [0.060, 0.184], [0.180, 0.152], [0.250, 0.098]], l = [0.090, Z * 0.94, Z, Z, Z * 0.94, 0.112];
    pliee(m, P, -0.026, l, [6, 13, 13, 13, 6], 0.007); pliee(m, P.map(([x, y]) => [x * 0.985 - 0.002, y + 0.003]), 0.032, l.map((v) => v * 0.80), [5, 5, 5, 5, 13], 0.009); pliee(m, [[-0.130, 0.168], [0.010, 0.222], [0.120, 0.212], [0.185, 0.178]], 0.024, [0.050, 0.092, 0.092, 0.056], [5, 5, 5], 0.008);
    T.forEach((s) => { caisson(m, [[-0.160, -0.030], [-0.165, 0.046], [-0.092, 0.140], [0.060, 0.172], [0.172, 0.140], [0.110, 0.050], [-0.040, -0.020]], [0, 0.10], [[s * (Z - 0.052), 1], [s * (Z - 0.004), 0.90]].sort((a, b) => a[0] - b[0]), 5, 0.005); sur(m, [0.005, 0.090, s * (Z - 0.002)], [0, 0, s], () => plaque(m, 0.052, 0.030, 0.012, 6, { c: 0.012 })); });
    // le bord bas, aux couleurs du danger ; un numéro d'acier ; deux boulons
    sur(m, [0.216, 0.162, 0], [0.61, 0.79, 0], () => m.boite([0, 0, 0.004], [0.088, 0.018, 0.004], 22, { b: 0 }));
    sur(m, [0.066, 0.242, 0], [0.09, 1, 0], () => { plaque(m, 0.050, 0.036, 0.010, 6, { c: 0.014 }); m.boite([0, 0, 0.011], [0.032, 0.006, 0.003], 7, { b: 0 }); }); T.forEach((s) => T.forEach((t) => m.boite([-0.010 + t * 0.075, 0.206 + t * 0.014, s * 0.112], [0.008, 0.007, 0.008], 6, { b: 0 })));
    if (id === 'foreur') T.forEach((s) => sur(m, [-0.125, 0.125, s * 0.075], [-0.75, 0.66, 0], () => plaque(m, 0.050, 0.052, 0.030, 13, { bo: 0.005 })));
    if (id === 'eclaireur') sur(m, [0.066, 0.244, 0], [0.09, 1, 0], () => { m.cyl([0, 0, -0.01], [0, 0, 0.030], 0.060, 0.052, 10, 13, { bi: 0.10 }); m.cyl([0, 0, 0.026], [0, 0, 0.034], 0.036, 0.036, 10, 7, { bi: 0 }); });
    if (id === 'porteur') { T.forEach((s) => tuyau(m, [[-0.100, 0.170, s * 0.118], [-0.095, 0.278, s * 0.118], [0.085, 0.292, s * 0.118], [0.105, 0.205, s * 0.118]], 0.014, 9, 8)); T.forEach((t) => m.boite([-0.005 + t * 0.050, 0.286 + t * 0.004, 0], [0.012, 0.011, 0.118], 9, { b: 0.003 })); }
  });
};
/** L'avant-bras. foreuse : le moteur du foret, plus gros, avec sa couronne ; sinon le bras à pince. */
const avant = (m, id, f, foreuse) => {
  const g = STYLE[id].large, L = OS.avant, Y = 0.100 * g, Zz = 0.096 * g;
  rotule(m, 0, 0, 0.070, -0.092, 0.092, { n: 14 });
  const R = (x, k, y = 0) => [[-Y, -Zz * 0.50], [-Y * 0.62, -Zz], [Y * 0.62, -Zz], [Y, -Zz * 0.50], [Y, Zz * 0.50], [Y * 0.62, Zz], [-Y * 0.62, Zz], [-Y, Zz * 0.50]].map(([a, b]) => [x, y + a * k, b * k]);
  const bloc = (S, mat, b = 0.009) => { const n = 8, av = [0, 1, 2, 3, 4, 5, 6, 7]; for (let i = 0; i < S.length - 1; i++) { const V = [...R(...S[i]), ...R(...S[i + 1])], F = [av.slice().reverse(), av.map((q) => q + n)]; for (let k = 0; k < n; k++) { const j = (k + 1) % n; F.push([k, j, j + n, k + n]); } m.solide(V, F.map((q) => q.slice()), Array.isArray(mat) ? mat[i] : mat, b); } };
  if (foreuse) {
    bloc([[0.045, 0.62], [0.110, 1.02], [0.265, 1.24], [0.300, 1.24]], [6, 5, 13]); m.cyl([0.290, 0, 0], [0.400, 0, 0], 0.128 * g, 0.140 * g, 16, 6, { bi: 0.06 }); m.cyl([0.392, 0, 0], [0.440, 0, 0], 0.156 * g, 0.150 * g, 16, 13, { bi: 0.08 }); cycle(8, (i, a) => m.boite([0.345, Math.cos(a) * 0.136 * g, Math.sin(a) * 0.136 * g], [0.040, 0.012, 0.012], 9, { b: 0.003 }));
    sur(m, [0.195, Y * 1.18, 0], [-0.14, 1, 0], () => { plaque(m, Zz * 0.62, 0.078, 0.024, 5, { bo: 0.005 }); m.boite([0, -0.034, 0.025], [Zz * 0.46, 0.014, 0.003], 22, { b: 0 }); m.boite([0, 0.026, 0.025], [Zz * 0.30, 0.006, 0.003], 7, { b: 0 }); });
    gaine(m, [[0.060, 0.030, f * Zz * 0.95], [0.140, 0.085, f * Zz * 1.42], [0.260, 0.070, f * Zz * 1.46], [0.350, 0.030, f * Zz * 1.36]], 0.017); gaine(m, [[0.060, -0.030, f * Zz * 0.95], [0.150, -0.050, f * Zz * 1.40], [0.270, -0.040, f * Zz * 1.46], [0.355, -0.030, f * Zz * 1.36]], 0.014);
  } else {
    bloc([[0.045, 0.62], [0.105, 0.98], [0.260, 1.08], [0.385, 0.84], [0.425, 0.66]], [6, 5, 5, 6]);
    sur(m, [0.200, Y * 1.04, 0], [0.02, 1, 0], () => { plaque(m, Zz * 0.66, 0.096, 0.026, 13, { bo: 0.005, bas: 0.86 }); m.boite([0, 0.030, 0.027], [Zz * 0.34, 0.018, 0.004], 6, { b: 0.002 }); m.boite([0, 0.030, 0.031], [Zz * 0.24, 0.005, 0.002], 7, { b: 0 }); });
    verin(m, [0.100, -Y * 0.96, 0], [0.370, -Y * 0.80, 0], 0.018, { n: 8 }); m.cyl([0.415, 0, 0], [L, 0, 0], 0.056, 0.050, 12, 6, { bi: 0.08 }); m.cyl([0.428, 0, 0], [0.446, 0, 0], 0.064, 0.064, 12, 9, { bi: 0.05 });
  }
};
/** La pince : une paume, trois doigts épais, un pouce. Elle ferme vers le dedans (-y). */
const main = (m, id, f) => {
  m.boite([0.062, 0.000, 0], [0.062, 0.034, 0.074], 6, { b: 0.010 }); sur(m, [0.066, 0.034, 0], [0, 1, 0], () => plaque(m, 0.062, 0.052, 0.020, 13, { bo: 0.004 }));
  const doigt = (p, l, r, plie, y0 = 0) => tour(m, { p, y: y0 }, () => { boule(m, [0, 0, 0], r * 0.98, 6, 10); tour(m, { z: -plie }, () => { m.boite([l * 0.27, 0, 0], [l * 0.24, r * 0.86, r * 0.84], 5, { b: 0.005 }); boule(m, [l * 0.56, 0, 0], r * 0.86, 6, 10); tour(m, { p: [l * 0.56, 0, 0], z: -plie * 1.5 }, () => { m.boite([l * 0.24, 0, 0], [l * 0.21, r * 0.76, r * 0.74], 13, { b: 0.005, t: [0, 0.1] }); m.boite([l * 0.47, -r * 0.10, 0], [l * 0.050, r * 0.60, r * 0.62], 10, { b: 0.003 }); }); }); });
  for (const [z, a] of [[-0.050, 0.06], [0, 0], [0.050, -0.06]]) doigt([0.128, 0.004, z], 0.205, 0.0245, 0.30, a); doigt([0.050, -0.030, f * 0.072], 0.165, 0.0260, 0.55, -f * 0.75);
};

/* ——— Les jambes. Repère : x vers le bas, y devant, z à droite ; s : le côté du dehors ——— */
const cuisse = (m, id, s) => {
  const g = STYLE[id].jambe, L = OS.cuisse;
  m.cyl([0.020, 0, 0], [L - 0.030, 0, 0], 0.070, 0.062, 12, 6, { bi: 0.06 });
  // le moyeu de hanche, dehors
  m.cyl([0, 0, s * 0.010], [0, 0, s * 0.108], 0.112, 0.118, 16, 6, { bi: 0.06 }); m.cyl([0, 0, s * 0.092], [0, 0, s * 0.124], 0.132, 0.120, 10, 5, { bi: 0.10 }); m.cyl([0, 0, s * 0.120], [0, 0, s * 0.136], 0.074, 0.066, 8, 13, { bi: 0.08 }); m.boite([0, 0, s * 0.138], [0.042, 0.008, 0.004], 7, { b: 0 });
  caisson(m, [[0.050, -0.080], [0.110, -0.112], [0.240, -0.104], [0.292, -0.066], [0.292, 0.066], [0.250, 0.118], [0.110, 0.138], [0.050, 0.092]].map(([x, y]) => [x, y * g]), [0.17, 0], [[-0.108 * g, 0.78], [-0.060 * g, 1], [0.060 * g, 1], [0.108 * g, 0.78]], [5, 13, 5], 0.010);
  sur(m, [0.170, 0.128 * g, 0], [0.06, 1, 0], () => { plaque(m, 0.062 * g, 0.078, 0.024, 5, { bo: 0.005, bas: 0.84 }); m.boite([0, -0.030, 0.025], [0.036, 0.012, 0.003], 6, { b: 0 }); });
  sur(m, [0.200, -0.010, s * 0.094 * g], [0.06, 0, s], () => plaque(m, 0.062 * g, 0.058, 0.022, 6, { c: 0.020 })); verin(m, [0.060, -0.105 * g, -s * 0.030], [L - 0.010, -0.098, -s * 0.030], 0.022, { n: 8 });
};
const tibia = (m, id, s) => {
  const g = STYLE[id].jambe, L = OS.tibia;
  rotule(m, 0, 0, 0.082, -0.104, 0.104, { cap: 9 });
  // la genouillère : trois pans en proue
  tour(m, { p: [0.004, 0, 0] }, () => { pliee(m, [[-0.105, 0.088], [-0.030, 0.142], [0.060, 0.138], [0.118, 0.100]], 0.032, [0.050 * g, 0.078 * g, 0.078 * g, 0.052 * g], [13, 5, 13], 0.008); sur(m, [0.015, 0.172, 0], [0, 1, 0], () => m.boite([0, 0, 0.002], [0.044, 0.014, 0.005], 22, { b: 0 })); });
  // la botte : un fût, le blindage de face, le mollet
  m.cyl([0.050, 0, 0], [L - 0.020, -0.010, 0], 0.062, 0.050, 12, 6, { bi: 0.05 });
  caisson(m, [[0.112, -0.052], [0.170, -0.108], [0.300, -0.112], [0.410, -0.070], [0.430, 0.030], [0.408, 0.082], [0.190, 0.122], [0.116, 0.096]].map(([x, y]) => [x, y * g]), [0.27, 0], [[-0.112 * g, 0.74], [-0.062 * g, 1], [0.062 * g, 1], [0.112 * g, 0.74]], [5, 13, 5], 0.010);
  sur(m, [0.292, 0.104 * g, 0], [0.18, 1, 0], () => { plaque(m, 0.060 * g, 0.098, 0.026, 5, { bo: 0.0055, bas: 0.72 }); plaque(m, 0.028, 0.050, 0.034, 6, { c: 0.010 }); m.boite([0, 0.020, 0.035], [0.006, 0.026, 0.002], 7, { b: 0 }); });
  sur(m, [0.262, 0.004, s * 0.096 * g], [0.10, 0, s], () => { plaque(m, 0.066 * g, 0.074, 0.018, 6, { c: 0.022 }); tour(m, { p: [0, 0, 0.018] }, () => ouie(m, 0.042, 0.044, 4)); });
  T.forEach((q) => verin(m, [0.140, -0.100 * g, q * 0.050], [L - 0.030, -0.076, q * 0.046], 0.018, { n: 8 }));
  m.cyl([L - 0.075, 0, 0], [L - 0.045, 0, 0], 0.078, 0.082, 12, 13, { bi: 0.10 });
};
/** La botte à crampons : la cheville à l'origine, la semelle à -OS.pied. */
const pied = (m, id, s) => {
  const w = 0.108 * STYLE[id].pied, y0 = -OS.pied;
  rotule(m, 0, 0, 0.058, -0.082, 0.082, { n: 14, cap: 6 }); m.boite([0, -0.058, 0], [0.070, 0.030, 0.070], 6, { b: 0.012 });
  // la semelle : caoutchouc et crampons ; devant, deux orteils qui s'écartent
  m.boite([-0.020, y0 + 0.022, 0], [0.165, 0.016, w * 0.94], 6, { b: 0.006 }); for (let i = 0; i < 6; i++) m.boite([-0.155 + i * 0.054, y0 + 0.006, 0], [0.017, 0.0065, w * 0.90], 10, { b: 0 });
  caisson(m, [[-0.165, y0 + 0.030], [0.120, y0 + 0.030], [0.140, y0 + 0.052], [0.085, -0.030], [0.010, 0.012], [-0.085, 0.004], [-0.160, -0.052]], [-0.02, -0.08], [[-w, 0.84], [-w * 0.58, 1], [w * 0.58, 1], [w, 0.84]], [5, 13, 5], 0.009);
  T.forEach((q) => tour(m, { p: [0.120, y0, q * w * 0.52], y: -q * 0.10 }, () => { caisson(m, [[-0.030, 0.016], [0.150, 0.010], [0.176, 0.026], [0.140, 0.062], [0.010, 0.092], [-0.030, 0.088]], [0.06, 0.04], [[-w * 0.44, 0.86], [-w * 0.28, 1], [w * 0.28, 1], [w * 0.44, 0.86]], 13, 0.007); m.boite([0.072, 0.006, 0], [0.090, 0.0065, w * 0.38], 10, { b: 0 }); sur(m, [0.082, 0.080, 0], [0.42, 1, 0], () => m.boite([0, 0, -0.002], [w * 0.24, 0.020, 0.004], 22, { b: 0 })); }));
  // le talon et son vérin
  m.boite([-0.185, y0 + 0.040, 0], [0.040, 0.030, w * 0.52], 6, { b: 0.010, t: [0.3, 0.1] }); verin(m, [-0.155, y0 + 0.060, 0], [-0.045, 0.028, 0], 0.017, { n: 8 }); sur(m, [0.092, -0.060, 0], [0.62, 0.78, 0], () => plaque(m, w * 0.50, 0.040, 0.016, 5, { c: 0.012 }));
};

/** Les pièces d'un châssis : nom de l'os, puis son dessin. G : gauche, D : droite. */
export const PIECES_MECHA = {
  bassin, corps, tete,
  brasG: (m, id) => bras(m, id, 1), brasD: (m, id) => bras(m, id, -1),
  avantG: (m, id) => avant(m, id, 1, 0), avantD: (m, id) => avant(m, id, -1, 1),
  mainG: (m, id) => main(m, id, 1),
  cuisseG: (m, id) => cuisse(m, id, -1), cuisseD: (m, id) => cuisse(m, id, 1),
  tibiaG: (m, id) => tibia(m, id, -1), tibiaD: (m, id) => tibia(m, id, 1),
  piedG: (m, id) => pied(m, id, -1), piedD: (m, id) => pied(m, id, 1),
};
/** Une pièce, prête pour le moteur. */
export function forger(nom, id) { const m = new Atelier(); PIECES_MECHA[nom](m, id); return m.fini(); }
