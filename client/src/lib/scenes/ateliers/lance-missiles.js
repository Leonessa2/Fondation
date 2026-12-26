// Lance-missiles : le canon magnétique. Les missiles attendent debout sur leur sabot, en file des deux côtés. Une poutre marcheuse avance toute la file d'un
// pas ; un canon géant, suspendu à deux mâts, tombe sur le premier missile et se verrouille au sol. La salle se charge, des bords vers le canon, les bobines
// s'allument de bas en haut, puis le missile est arraché vers le haut, moteur éteint, poussé par le bélier du puits. Cycle de 16 s : file de gauche, puis de
// droite.
import { Forge, mat } from './forge.js';
import { peindreSol, pupitre } from './hall.js';
import { etincelles, fumees, ph, souple } from './gestes.js';
import { coulee } from './embleme.js';
import { M } from './matieres.js';

const T = 16, H = T / 2, TAU = 2 * Math.PI, D = Math.PI / 180, R = 0.32; // le cycle, un tir ; rayon d'un missile
const U = [0.62, 1.75, 2.55, 3.5], UC = 2.15; // les joints, la pointe, le milieu de la baie
const P = 3, NB = [4, 6], SG = [-1, 1], YS = 0.30, LEVE = 0.12; // le pas de la file, les missiles suivis de chaque côté, le côté, le dessous des sabots posés, la levée de la poutre
const VERT = mat.rz(90 * D); // debout : l'axe du missile vers le haut ; les angles des secteurs partent de la gauche, 90° = vers nous
const OUV = 0.88; // demi-angle de l'ouverture de la baie
const TOUR = { axe: 'x', seg: 48 }, LONG = mat.base([0, 0, 1], [0, 1, 0], [-1, 0, 0], [0, 0, 0]); // un profil dessiné de face, allongé dans l'axe
const arc = (r, a, b, n) => Array.from({ length: n + 1 }, (_, i) => { const t = a + ((b - a) * i) / n; return [r * Math.sin(t), r * Math.cos(t)]; }); // angle compté depuis le haut, vers nous
/** Un secteur de tube autour de l'axe x. */
const secteur = (G, m, x, hx, r0, r1, a, b, n = 16) => G.en(m).dans([x, 0, 0], () => G.dans(LONG, () => G.profil([...arc(r1, a, b, n), ...arc(r0, b, a, n)], hx, 0.008)));

/** Les bandes peintes de l'ogive : une large, une fine. */
const bandes = (G, seg) => { const r = (z) => R * Math.sqrt(1 - ((z / 0.64) * 0.94) ** 1.9) + 0.003; for (const [z, l, m] of [[0.15, 0.055, M.nuit], [0.245, 0.012, M.ambre]]) G.en(m).tour([U[2] + 0.18, 0, 0], [[r(z - l) - 0.02, z - l], [r(z - l), z - l], [r(z), z], [r(z + l), z + l], [r(z + l) - 0.02, z + l]], { axe: 'x', seg, ch: 0.001 }); };
/** Un tronçon, dans le repère du missile (arrière à zéro, pointe vers la droite), avec son patin. */
function troncon(G, n) {
  const vis = (u, k) => { for (let i = 0; i < k; i++) G.dans([u, 0, 0], [((i + 0.5) / k) * TAU, 0, 0], () => G.en(M.acier).pave([0, 0, R + 0.001], [0.010, 0.010, 0.005], 0.003)); };
  const patin = (u, l) => { G.en(M.nuit).boite([u, -R - 0.045, 0], [l, 0.030, 0.17], 0.010); for (const s of [-1, 1]) { G.dans([u, 0, 0], [s * 0.42, 0, 0], () => G.en(M.ambre).boite([0, -R - 0.012, 0], [l * 0.8, 0.022, 0.05], 0.008)); for (const q of [-1, 1]) G.en(M.usine).cyl([u + q * (l - 0.05), -R - 0.075, s * 0.13], 0.026, 0.022, { axe: 'z', seg: 14 }); } };
  if (n === 0) { // moteur : tuyère, culasse, charnières d'ailettes
    G.en(M.canon).tour([0, 0, 0], [[0.13, 0.24], [0.12, 0.18], [0.20, 0.07], [0.255, 0], [0.275, 0], [0.225, 0.09], [0.17, 0.20], [0.24, 0.24]], { ...TOUR, ch: 0.004 }); G.en(M.acier).bague([0.012, 0, 0], 0.284, 0.25, 0.012, TOUR);
    G.en(M.blindage).cyl([0.43, 0, 0], R, 0.19, { ...TOUR, ch: 0.014 }); G.en(M.nuit).bague([0.27, 0, 0], R + 0.005, R - 0.03, 0.022, TOUR); vis(0.31, 16);
    for (let k = 0; k < 4; k++) G.dans([0.43, 0, 0], [Math.PI / 4 + (k * Math.PI) / 2, 0, 0], () => G.en(M.acier).boite([0, R + 0.008, 0], [0.16, 0.016, 0.020], 0.005)); patin(0.44, 0.13);
  } else if (n === 1) { // réservoir
    G.en(M.email).cyl([(U[0] + U[1]) / 2, 0, 0], R, (U[1] - U[0]) / 2, { ...TOUR, ch: 0.010 }); G.en(M.ambre).bague([U[0] + 0.17, 0, 0], R + 0.004, R - 0.03, 0.030, TOUR); G.en(M.nuit).bague([U[1] - 0.15, 0, 0], R + 0.004, R - 0.03, 0.045, TOUR); vis(U[0] + 0.07, 16); vis(U[1] - 0.06, 16);
    for (const a of [0.85, -0.85]) G.dans([1.18, 0, 0], [a, 0, 0], () => { G.en(M.canon).boite([0, R + 0.006, 0], [0.24, 0.012, 0.045], 0.006); G.en(M.acier); for (const q of [-0.2, 0.2]) G.boite([q, R + 0.018, 0], [0.012, 0.005, 0.030], 0.002); }); patin(0.88, 0.14); patin(1.50, 0.12);
  } else if (n === 2) { // baie de charge, ouverte sur le dessus
    for (const u of [U[1] + 0.06, U[2] - 0.06]) G.en(M.blindage).bague([u, 0, 0], R, 0.19, 0.06, { ...TOUR, ch: 0.008 }); vis(U[1] + 0.05, 16); vis(U[2] - 0.05, 16);
    G.en(M.blindage).dans([UC, 0, 0], () => G.dans(LONG, () => G.profil([...arc(R, OUV, TAU - OUV, 40), ...arc(R - 0.045, TAU - OUV, OUV, 40)], 0.285, 0.005))); G.en(M.canon).boite([UC, -0.205, 0], [0.27, 0.035, 0.13], 0.008); for (const s of [-1, 1]) G.en(M.poli).boite([UC, -0.15, s * 0.155], [0.27, 0.012, 0.012], 0.004); patin(UC, 0.22);
  } else { // pointe : bague de guidage, ogive, autodirecteur
    G.en(M.nuit).cyl([U[2] + 0.09, 0, 0], R, 0.09, { ...TOUR, ch: 0.008 }); G.en(M.cire).bague([U[2] + 0.135, 0, 0], R + 0.004, R - 0.03, 0.020, TOUR); for (let k = 0; k < 8; k++) G.dans([U[2] + 0.07, 0, 0], [(k / 8) * TAU, 0, 0], () => G.en(M.ouies).boite([0, R + 0.002, 0], [0.030, 0.005, 0.055], 0.003));
    G.en(M.email).tour([U[2] + 0.18, 0, 0], [[0, 0], ...Array.from({ length: 15 }, (_, i) => { const v = i / 14; return [R * Math.sqrt(1 - (v * 0.94) ** 1.9), v * 0.64]; })], { ...TOUR, ch: 0.002 }); G.en(M.verre).tour([U[2] + 0.81, 0, 0], [[0, 0], [0.114, 0], [0.095, 0.055], [0.055, 0.105], [0, 0.135]], { ...TOUR, ch: 0.002 }); G.en(M.acier).bague([U[2] + 0.812, 0, 0], 0.119, 0.09, 0.010, TOUR); patin(U[2] + 0.14, 0.09); bandes(G, 48);
  }
}
/** La charge : son capot ferme la baie ; dessous, le cœur entre deux flasques. Origine sur l'axe du missile. */
function charge(G) {
  G.en(M.email).dans(LONG, () => G.profil([...arc(R, -OUV + 0.02, OUV - 0.02, 20), ...arc(R - 0.045, OUV - 0.02, -OUV + 0.02, 20)], 0.268, 0.005)); G.en(M.cire).boite([0, R - 0.004, 0], [0.20, 0.008, 0.030], 0.003);
  for (const s of [-1, 1]) { G.en(M.acier).cyl([s * 0.225, 0, 0], 0.150, 0.022, { axe: 'x', seg: 32 }); G.en(M.canon).boite([s * 0.225, 0.20, 0], [0.018, 0.075, 0.10], 0.006); } for (let k = 0; k < 5; k++) G.dans([0, 0, 0], [(k / 5) * TAU + 0.4, 0, 0], () => G.en(M.poli).cyl([0, 0.132, 0], 0.010, 0.205, { axe: 'x', seg: 10 }));
}
const ailette = (G) => { G.en(M.nuit).dans([0.43, 0, 0], () => G.profil([[-0.17, 0], [0.16, 0], [0.00, 0.30], [-0.17, 0.30]], 0.010, 0.004)); G.en(M.ambre).boite([0.345, 0.275, 0], [0.080, 0.018, 0.012], 0.004); };

/** Un missile entier, ailettes repliées, comme il attend dans le barillet. */
function entier(G) { for (let k = 0; k < 4; k++) troncon(G, k); G.dans([UC, 0, 0], () => charge(G)); for (let k = 0; k < 4; k++) G.dans(repli(k, 0), () => ailette(G)); }
const repli = (k, u) => mat.mul(mat.rx(Math.PI / 4 + (k * Math.PI) / 2), mat.mul(mat.pos(0, R + 0.012, 0), mat.rx([1, -1, 1, -1][k] * 1.45 * (1 - u))));
const tube = (G, m, y, h, r0, r1, a, b, n) => G.dans(VERT, () => secteur(G, m, y, h, r0, r1, a * D, b * D, n));
/** Un missile debout sur son sabot ; origine au centre, sous le sabot. */
function debout(G) {
  G.dans(mat.mul(mat.pos(0, 0.12, 0), mat.mul(VERT, mat.rx(68 * D))), () => entier(G));
  G.en(M.ambre).boite([0, 0.045, 0], [0.46, 0.045, 0.50], 0.02); G.en(M.canon).cyl([0, 0.105, 0], 0.40, 0.015, { seg: 40 }); G.en(M.danger).boite([0, 0.045, 0.502], [0.30, 0.026, 0.004], 0.002);
  for (let k = 0; k < 4; k++) G.dans([0, 0, 0], [0, (68 + k * 90) * D, 0], () => { G.en(M.nuit).boite([0.40, 0.36, 0], [0.028, 0.27, 0.085], 0.012); G.en(M.ambre).boite([0.392, 0.60, 0], [0.040, 0.045, 0.095], 0.012); G.en(M.nuit).boite([0.40, 0.13, 0], [0.050, 0.05, 0.11], 0.012); });
}
/** Le canon ; origine sous son embase. Fendu vers nous pour qu'on voie le missile. */
const NBOB = 8, PASB = 0.74, POSE = 0.36, COURSE = 3.9; // les bobines et leur pas, l'embase posée sur ses plots, la course du canon
function canon(G) {
  tube(G, M.nuit, 3.35, 3.25, 0.84, 0.92, 120, 420, 44);
  for (let k = 0; k < NBOB; k++) { const y = 0.72 + k * PASB; tube(G, M.bobine, y, 0.175, 0.93, 1.31, 126, 414, 48); for (const q of [-1, 1]) tube(G, M.blindage, y + q * 0.205, 0.030, 0.92, 1.40, 125, 415, 48); for (const a of [180, 218, 322, 360]) tube(G, M.canon, y, 0.24, 1.31, 1.46, a - 4.5, a + 4.5, 3); }
  for (const [a, b, e] of [[120.2, 126.5, 120.5], [53.5, 59.8, 59.5]]) { tube(G, M.nuit, 3.35, 3.25, 0.90, 1.44, a, b, 4); tube(G, M.blindage, 3.35, 3.25, 0.86, 1.36, e - 1.5, e + 1.5, 2); tube(G, M.ambre, 3.35, 3.25, 1.36, 1.47, e - 1.5, e + 1.5, 2); }
  tube(G, M.blindage, 0.19, 0.17, 0.86, 1.62, 0, 360, 72); tube(G, M.noir, 0.012, 0.012, 1.05, 1.55, 0, 360, 48); tube(G, M.ambre, 0.31, 0.035, 1.58, 1.66, 0, 360, 72); tube(G, M.danger, 0.16, 0.07, 1.61, 1.632, 0, 360, 72); for (let k = 0; k < 30; k++) G.dans([0, 0, 0], [0, (k * 12 + 6) * D, 0], () => G.en(M.acier).cyl([1.52, 0.37, 0], 0.030, 0.022, { seg: 10 }));
  for (const f of [51.6, 128.4]) for (const y of [1.09, 3.31, 5.53]) G.dans([0, y, 0], [0, f * D, 0], () => { G.en(M.nuit).boite([1.66, 0, 0], [0.26, 0.11, 0.11], 0.03); G.en(M.ambre).boite([1.91, 0, 0], [0.035, 0.15, 0.13], 0.012); });
}

export function lanceMissiles() {
  const F = new Forge(), G = new Forge(); let np = 1; const noms = {}, N = (n) => (noms[n] ??= np++);
  const ZT = 0.82, FOND = -0.62, ZM = -3.2, YL = 2.85, XM = 1.62, ZMAT = -1.97, X0 = -16, X1 = 21, XC = (X0 + X1) / 2, LX = (X1 - X0) / 2; // la tranchée de la file, son fond, le mur, la fleur de lys, les bouts
  F.sur(0).en(M.sol); const dalle = (x0, x1, z0, z1) => F.carre([(x0 + x1) / 2, 0, (z0 + z1) / 2], [(x1 - x0) / 2, 0, 0], [0, 0, -(z1 - z0) / 2]); dalle(X0, X1, ZT, 6); dalle(X0, X1, -8, -ZT);
  // ── la tranchée : fond, joues, lisses, rails fixes sur leurs poteaux
  F.en(M.canon).boite([XC, FOND - 0.02, 0], [LX, 0.02, ZT + 0.02], 0.005); for (const s of [-1, 1]) { F.en(M.noir).boite([XC, -0.34, s * (ZT + 0.03)], [LX, 0.31, 0.03], 0.005); F.en(M.blindage).boite([XC, -0.005, s * (ZT + 0.05)], [LX, 0.035, 0.08], 0.012); F.en(M.danger).boite([XC, 0.033, s * (ZT + 0.05)], [LX, 0.006, 0.045], 0.002);
    F.en(M.poli).boite([XC, YS - 0.018, s * 0.47], [LX, 0.018, 0.030], 0.006); F.en(M.nuit).boite([XC, YS - 0.095, s * 0.47], [LX, 0.060, 0.022], 0.006); }
  F.en(M.cyan).boite([XC, -0.20, -ZT + 0.004], [LX, 0.010, 0.004], 0.002);
  for (let k = -11; k < 15; k++) { const x = (k + 0.5) * (P / 2); for (const s of [-1, 1]) F.en(M.blindage).boite([x, (YS - 0.15 + FOND) / 2, s * 0.53], [0.07, (YS - 0.15 - FOND) / 2, 0.045], 0.012); F.en(M.nuit).boite([x, FOND + 0.05, 0], [0.09, 0.05, 0.72], 0.012); }
  // ── le mur : membrures entre les places, panneaux, le pilier à la fleur de lys et son pendant
  F.en(M.nuit).boite([XC, 3, ZM - 0.10], [LX, 3, 0.06], 0.01); F.en(M.blindage).boite([XC, 0.20, ZM + 0.02], [LX, 0.20, 0.10], 0.02); F.en(M.cuivre).cyl([XC, 0.56, ZM + 0.08], 0.032, LX, { axe: 'x' }).en(M.acier).cyl([XC, 0.66, ZM + 0.08], 0.032, LX, { axe: 'x' });
  for (let k = -4; k < 6; k++) { const x = (k + 0.5) * P; F.en(M.blindage).boite([x, 3, ZM + 0.08], [0.26, 3, 0.18], 0.04); F.en(M.nuit).boite([x, 1.9, ZM + 0.268], [0.13, 1.35, 0.012], 0.02);
    const c = x + P / 2, l = 1.18; F.en(M.canon).boite([c, 2.02, ZM + 0.06], [l - 0.12, 0.07, 0.10], 0.02); F.en(M.neon).boite([c, 1.955, ZM + 0.10], [l - 0.20, 0.010, 0.030], 0.004); for (const y of [1.30, 2.74]) { F.en(M.blindage).boite([c, y, ZM - 0.02], [l - 0.06, 0.54, 0.03], 0.02); F.en(M.ouies).boite([c, y - 0.20, ZM + 0.014], [l - 0.24, 0.20, 0.006], 0.004); F.en(M.acier); for (const p of [-1, 1]) for (const q of [-1, 1]) F.vis([c + p * (l - 0.14), y + q * 0.45, ZM + 0.012], 0.020, 'z'); } }
  const JAUGES = [-2, -1, 1, 2, 3, 4]; for (const n of JAUGES) for (const q of [-1, 1]) { F.en(M.canon).boite([n * P + q * 0.82, 1.98, ZM + 0.10], [0.27, 1.42, 0.10], 0.03); for (const e of [-0.15, 0, 0.15]) F.en(M.noir).boite([n * P + q * 0.82 + e, 1.98, ZM + 0.203], [0.045, 1.30, 0.004], 0.002); G.sur(N('ja' + n)).en(M.cyan); for (const e of [-0.15, 0, 0.15]) G.boite([n * P + q * 0.82 + e, 0.5, ZM + 0.212], [0.030, 0.5, 0.006], 0.001); }
  // ── les deux mâts du canon, leurs rails, la fleur de lys ; au sol, les plots et les charnières des griffes
  const GRIF = [40, 140, 220, 320]; for (const s of [-1, 1]) { F.en(M.blindage).boite([s * XM, 4.5, ZMAT], [0.32, 4.5, 0.34], 0.05); F.en(M.nuit).boite([s * XM, 0.24, ZMAT], [0.42, 0.24, 0.345], 0.05); F.en(M.poli).boite([s * 1.27, 4.7, -1.605], [0.035, 4.3, 0.035], 0.008); for (const y of [0.75, 2.05, 3.85]) F.en(M.ambre).boite([s * XM, y, ZMAT], [0.335, 0.05, 0.355], 0.012); }
  F.en(M.noir).boite([-XM, 3.4, ZMAT + 0.342], [0.20, 2.9, 0.006], 0.003); { const x = XM + 0.03; F.en(M.nuit).boite([x, YL, ZMAT + 0.352], [0.25, 0.34, 0.014], 0.03); F.en(M.acier); for (const p of [-1, 1]) for (const q of [-1, 1]) F.vis([x + p * 0.21, YL + q * 0.30, ZMAT + 0.368], 0.015, 'z'); coulee(F, [x, YL + 0.01, ZMAT + 0.370], 0.46, M.clair); }
  for (const a of GRIF) F.dans([0, 0, 0], [0, (180 + a) * D, 0], () => { F.en(M.blindage).boite([1.44, POSE / 2, 0], [0.16, POSE / 2, 0.16], 0.03); F.en(M.canon).boite([1.86, 0.11, 0], [0.20, 0.11, 0.26], 0.03); for (const q of [-1, 1]) F.en(M.blindage).boite([1.86, 0.27, q * 0.215], [0.10, 0.12, 0.035], 0.012); });
  for (const [a, b] of [[54, 126], [234, 306]]) { tube(F, M.blindage, 0.05, 0.05, 1.72, 2.25, a, b, 24); tube(F, M.danger, 0.106, 0.006, 2.06, 2.18, a + 1, b - 1, 24); }
  // ── les casemates de la réserve : elles ferment les deux bouts de l'image, la file en sort ; à gauche, une meurtrière laisse voir le missile suivant
  const CAS = [[-4.60, X0], [10.05, X1]]; for (const [i, [a, b]] of CAS.entries()) { const q = SG[i], mur = (m, x0, x1, y0, y1, z, e, c = 0.03) => F.en(m).boite([(x0 + x1) / 2, (y0 + y1) / 2, z], [Math.abs(x1 - x0) / 2, (y1 - y0) / 2, e], c);
    mur(M.nuit, a, b, 0, 4.7, -1.36, 0.26); if (i) mur(M.nuit, a, b, 0, 4.7, 1.36, 0.26); else { mur(M.nuit, a, -5.48, 0, 4.7, 1.36, 0.26); mur(M.nuit, -6.52, b, 0, 4.7, 1.36, 0.26); mur(M.nuit, -5.48, -6.52, 0, 0.9, 1.36, 0.26); mur(M.nuit, -5.48, -6.52, 3.9, 4.7, 1.36, 0.26); for (const x of [-5.45, -6.55]) mur(M.ambre, x - 0.05, x + 0.05, 0.86, 3.94, 1.60, 0.05, 0.015); for (const y of [0.86, 3.94]) mur(M.ambre, -5.40, -6.60, y - 0.05, y + 0.05, 1.60, 0.05, 0.015); for (const y of [1.65, 2.4, 3.15]) F.en(M.acier).cyl([-6, y, 1.56], 0.030, 0.55, { axe: 'x' }); }
    F.en(M.blindage).boite([(a + b) / 2, 5.0, 0], [Math.abs(b - a) / 2 + 0.12, 0.34, 1.78], 0.06); mur(M.blindage, a, b, 0, 0.34, 1.42, 0.30, 0.05); // le toit, le pied
    for (const z of [-1.36, 1.36]) { F.en(M.blindage).boite([a, 2.35, z], [0.16, 2.35, 0.34], 0.05); F.en(M.neon).boite([a - q * 0.05, 2.5, z - Math.sign(z) * 0.345], [0.016, 1.9, 0.006], 0.004); F.en(M.danger).boite([a - q * 0.164, 2.0, z], [0.006, 1.4, 0.16], 0.003); }
    F.en(M.ambre).boite([a - q * 0.02, 4.62, 0], [0.16, 0.07, 1.02], 0.02); F.en(M.danger).boite([a + q * 0.36, 2.5, 1.624], [0.10, 1.9, 0.006], 0.003); F.en(M.danger).boite([(a + b) / 2, 4.98, 1.784], [Math.abs(b - a) / 2, 0.06, 0.006], 0.003);
    for (const x of i ? [11.1, 12.5] : [-7.45, -8.8]) for (const y of [1.25, 2.45, 3.65]) { F.en(M.blindage).boite([x, y, 1.63], [0.56, 0.50, 0.03], 0.03); F.en(M.acier); for (const p of [-1, 1]) for (const k of [-1, 1]) F.vis([x + p * 0.48, y + k * 0.42, 1.662], 0.022, 'z'); if (y === 2.45) F.en(M.ouies).boite([x, y, 1.664], [0.38, 0.28, 0.006], 0.004); } }
  // ── devant : pupitre, balises, coffrets hydrauliques de la poutre
  pupitre(F, 3.1, 2.25, -0.12); const FEUX = [[-2.35, 1.85], [2.35, 1.85], [-2.55, -1.6], [2.55, -1.6]]; for (const [x, z] of FEUX) F.en(M.canon).cyl([x, 0.06, z], 0.085, 0.06); G.sur(N('feux')).en(M.orange); for (const [x, z] of FEUX) G.cyl([x, 0.165, z], 0.052, 0.046, { ch: 0.012, seg: 16 });
  const sol = peindreSol({ rect: [-10, -8, 25, 14], zones: [], caniveaux: [[-9.8, 2.66, 24.4, 0.16]], traces: [] });

  // ── les pièces mobiles : missiles, poutres et leurs vérins, piston, coques, voyants
  for (const p of [0, 1]) { for (let k = 0; k < NB[p]; k++) debout(G.sur(N('m' + p + k)).marque(36)); const g = G.sur(N('po' + p)).marque(22), a = P - 0.42, b = NB[p] * P + 0.6; for (const s of [-1, 1]) { g.en(M.acier).boite([SG[p] * (a + b) / 2, -0.095, s * 0.335], [(b - a) / 2, 0.065, 0.045], 0.012); for (let k = 1; k <= NB[p]; k++) g.en(M.ambre).boite([SG[p] * k * P, -0.016, s * 0.335], [0.32, 0.016, 0.055], 0.006); }
    for (let k = 1; k < NB[p]; k++) g.en(M.nuit).boite([SG[p] * (k + 0.5) * P, -0.115, 0], [0.06, 0.035, 0.30], 0.010);
    const j = G.sur(N('ve' + p)); for (let k = 1; k < NB[p]; k++) for (const e of [-0.45, 0.45]) { const x = SG[p] * (k + 0.5 + e * 0.6) * P; for (const s of [-1, 1]) { j.en(M.poli).cyl([x, -0.42, s * 0.335], 0.045, 0.19, { seg: 18 }); j.en(M.acier).cyl([x, -0.205, s * 0.335], 0.045, 0.05, { axe: 'z', seg: 18 }); F.en(M.nuit).cyl([x, FOND + 0.10, s * 0.335], 0.075, 0.10, { seg: 20 }); } } }
  { const g = G.sur(N('piston')); g.en(M.poli).cyl([0, -4.6, 0], 0.17, 4.56, { seg: 36 }); g.en(M.ambre).cyl([0, -0.03, 0], 0.25, 0.03, { seg: 36 }); g.en(M.canon).cyl([0, -0.10, 0], 0.21, 0.04, { seg: 36 }); F.en(M.blindage).cyl([0, FOND + 0.10, 0], 0.27, 0.10, { seg: 36 }); }
  canon(G.sur(N('canon')).marque(26)); for (let k = 0; k < NBOB; k++) { tube(G.sur(N('an' + k)), M.neon, 0.72 + (k + 0.5) * PASB, 0.040, 0.93, 1.345, 128, 412, 48); G.en(M.cyan); for (const [a, b] of [[121.9, 124.4], [55.6, 58.1]]) tube(G, M.cyan, 0.72 + k * PASB, 0.24, 1.44, 1.462, a, b, 2); }
  { const g = G.sur(N('contre')).marque(28); g.en(M.canon).boite([-XM, 0, ZMAT + 0.40], [0.19, 0.42, 0.05], 0.02); g.en(M.danger).boite([-XM, 0, ZMAT + 0.452], [0.15, 0.10, 0.004], 0.002); }
  GRIF.forEach((a, i) => { const g = G.sur(N('gr' + i)).marque(24); g.en(M.ambre).boite([0, 0.24, 0], [0.065, 0.27, 0.15], 0.025).boite([-0.17, 0.475, 0], [0.21, 0.050, 0.15], 0.020); g.en(M.noir).boite([-0.27, 0.418, 0], [0.09, 0.012, 0.13], 0.005); g.en(M.acier).cyl([0, 0, 0], 0.075, 0.175, { axe: 'z', seg: 20 }); g.en(M.nuit).boite([0.075, 0.26, 0], [0.020, 0.16, 0.09], 0.010); });

  // ── les temps d'un lancement ; t = 0 : tout est posé, le canon est en haut
  const FROID = [0.86, 0.93, 1], ECLAIR = [0.45, 0.78, 1], CHOC = 2.30, FEU = 4.40, FIN = 5.15, avance = (t) => souple(ph(t, 0.25, 1.5)), leve = (t) => LEVE * (souple(ph(t, 0.05, 0.25)) - ph(t, 1.5, 1.64) ** 2);
  const tremble = (t, t0, f, a) => (t < t0 ? 0 : Math.exp(-(t - t0) * f) * Math.sin((t - t0) * a)); // un choc qui s'amortit
  const bas = (t) => ph(t, 1.72, CHOC) ** 2.2 * (1 - souple(ph(t, 6.2, 7.75))) , monte = (t) => (t < FEU ? 0 : 8.6 * ((Math.min(t, FIN) - FEU) / 0.46) ** 2), BUT = 3.5;
  const belier = (t) => (t < 5.3 ? Math.min(monte(t), BUT) - (monte(t) >= BUT ? 0.10 * Math.abs(tremble(t, FEU + 0.29, 6, 26)) : 0) : BUT * (1 - souple(ph(t, 5.3, 6.15)))), charge01 = (t) => ph(t, 2.65, FEU);
  const cle = { dir: [0.46, 0.80, 0.30], col: [3.9, 4.1, 4.5] }, froid = [0.40, 0.42, 0.45], teinte = [0.02, 0.032, 0.05], brume = [0.03, 0.008], flaques = new Float32Array(24); flaques.set([0.13, 0, 0, 0], 20);
  const HORS = mat.mul(mat.pos(0, -9, 0), mat.ech(0, 0, 0)), I = mat.pos(0, 0, 0);

  function pose(s, E) {
    const q = s < H ? 0 : 1, t = s - q * H, u = charge01(t), apres = t < FEU ? 0 : Math.exp(-(t - FEU) * 2.6), eclat = t < FEU ? 0 : ph(t, FEU, FEU + 0.05) * Math.exp(-(t - FEU) * 5.5), nuit = u * (1 - ph(t, FEU, FEU + 0.05)) + 0.55 * apres * ph(t, FEU, FEU + 0.05);
    // la salle s'assombrit pendant la charge, l'éclair du départ la rallume
    const jour = 1 - 0.72 * nuit + 0.9 * eclat; for (let i = 0; i < 3; i++) { cle.col[i] = [3.9, 4.1, 4.5][i] * jour; froid[i] = [0.40, 0.42, 0.45][i] * jour; } sc.expo = 1.06 + 0.16 * eclat; brume[0] = 0.03 + 0.03 * nuit + 0.05 * eclat;
    flaques.set([0, 1.9, 2.8, 0.9, -3.6, 1.5, 3.0, 0.5, 5.4, 1.5, 3.4, 0.55, 10.6, 1.4, 3.0, 0.5, 0, 0, 0, 0]);
    const secousse = 0.016 * tremble(t, CHOC, 7, 48) + 0.026 * tremble(t, FEU, 5, 52);
    for (const p of [0, 1]) { const tb = p === q ? t : t + H, a = avance(tb), y = leve(tb), re = souple(ph(tb, 2.6, 4.2)), penche = p === q ? SG[p] * (0.016 * Math.sin(Math.PI * 2 * ph(t, 0.25, 1.5)) + 0.013 * tremble(t, 1.5, 3.2, 15)) : 0;
      for (let k = 0; k < NB[p]; k++) { const x = SG[p] * P * (k + 1 - a); E.met(N('m' + p + k), !k && tb >= FIN ? HORS : mat.mul(mat.pos(x + (k || a < 1 ? secousse / (1 + 0.25 * Math.abs(x)) : 0), YS + y + (k ? 0 : monte(tb)), 0), mat.rz(!k && t > 1.72 && p === q ? penche * (1 - ph(t, 1.72, 2.1)) : penche))); }
      E.met(N('po' + p), mat.pos(-SG[p] * P * (a - re), YS - 0.02 + y * (LEVE + 0.02) / LEVE, 0)).met(N('ve' + p), mat.pos(0, YS - 0.02 + y * (LEVE + 0.02) / LEVE, 0)); }
    E.met(N('piston'), mat.pos(0, YS - 0.002 + belier(t), 0));
    // le canon, son contrepoids, ses griffes, ses bobines
    const b = bas(t), yc = POSE + COURSE * (1 - b) + 0.05 * Math.abs(tremble(t, CHOC, 8, 26)) * (t < 2.62 ? 1 : 0), C = mat.pos(secousse, yc, 0); E.met(N('canon'), C).met(N('contre'), mat.pos(0, 1.35 + COURSE * b, 0));
    const g = ph(t, 2.62, 2.80) ** 2 * (1 - souple(ph(t, 5.85, 6.15))); GRIF.forEach((a, i) => E.met(N('gr' + i), mat.mul(mat.ry((180 + a) * D), mat.mul(mat.pos(1.80, 0.29, 0), mat.rz((a > 180 ? -32 : -62) * D * (1 - g))))));
    const tour = (2.2 * u + 5.5 * u * u) % 1, haut = monte(t) + 1; for (let k = 0; k < NBOB; k++) { const d = Math.abs(((k / NBOB - tour + 1.5) % 1) - 0.5) * NBOB, onde = u > 0 && t < FEU ? (0.25 + 0.95 * u) * Math.exp(-d * d * 0.9) + 0.55 * u * u : 0, tir = t < FEU ? 0 : (haut > k * 0.7 ? 2.3 : 0.4) * Math.exp(-Math.max(0, t - FEU - 0.04 * k) * 2.1); E.met(N('an' + k), C, [0.03 + onde + tir]); }
    // les bancs de charge : ils se remplissent des bords vers le canon et se vident d'un coup
    for (const n of JAUGES) { const e = Math.abs(n), r = t < FEU ? souple(ph(t, 2.5 + (4 - e) * 0.16, 3.7 + (4 - e) * 0.16)) : 1 - ph(t, FEU + 0.03 * e, FEU + 0.22 + 0.05 * e); E.met(N('ja' + n), mat.mul(mat.pos(0, 0.68, 0), mat.ech(1, 0.02 + 2.58 * r, 1)), [0.35 + 0.9 * u * (t < FEU ? 1 : 0) + 1.6 * eclat]); }
    const bat = souple(ph(t, 0, 0.7)) * (1 - souple(ph(t, 7.3, 7.95))) * (0.5 + 0.5 * Math.sin((TAU * 12 * t) / H)) ** 2; E.met(N('feux'), I, [0.06 + 1.2 * bat]); if (bat > 0.002) E.lampe([0, 0.7, 2.5], 3.4, [1, 0.45, 0.08], 2.4 * bat, 0.05);
    // la lumière du canon, puis les places, les casemates
    E.lampe([0, 2.9, 2.6], 3.6, FROID, 4.6 * jour + 1.5 * u * (1 - souple(ph(t, FEU, 6.5))), 0); const force = t < FEU ? 5 * u * u : 13 * eclat + 4 * apres; if (force > 0.05) { E.lampe([0, 2.9, 2.5], 5.2, ECLAIR, force, 0.03); E.lampe([0, 3.6, -2.3], 5.5, ECLAIR, force * 0.9, 0.05); }
    for (const x of [-2.9, 3.6]) E.lampe([x, 4.3, 1.9], 4.2, FROID, 7.5 * jour, 0); E.lampe([-5.2, 3.1, 0.2], 2.6, FROID, 6.0, 0); E.lampe([10.6, 4.0, 3.3], 3.6, FROID, 5.0 * jour, 0); E.lampe([XM + 0.3, 3.7, -0.35], 1.5, FROID, 2.2, 0); E.lampe([7.6, 3.9, 1.2], 4.0, FROID, 7.0 * jour, 0);
  }

  // l'air chassé par la chute du canon, puis le souffle du départ ; les étincelles du choc et de la décharge
  const GAZ = [0.62, 0.72, 0.84], anneau = (R, y) => (t, r) => { const w = (r() - 0.5) * 4.4; return [R * Math.sin(w), y, R * Math.cos(w)]; }, bouffees = [], gerbes = [];
  for (const p of [0, 1]) { const d = p * H, souffle = (a, b, n, R, v, vie, r1, al) => { for (let k = 0; k < 9; k++) { const w = -2.0 + k * 0.5; bouffees.push({ t0: d + a, t1: d + b, n, o: (t, r) => [R * Math.sin(w + 0.4 * (r() - 0.5)), 0.22 + 0.15 * r(), R * Math.cos(w + 0.4 * (r() - 0.5))], v: (t, r) => { const f = v * (0.6 + 0.7 * r()); return [f * Math.sin(w), 0.10 + 0.5 * r(), f * Math.cos(w)]; }, vie, r0: 0.08, r1, monte: 0.05, frein: 2.6, col: GAZ, a: al }); } };
    souffle(CHOC, CHOC + 0.10, 12, 1.66, 4.2, 1.3, 0.55, 0.13); souffle(FEU, FEU + 0.22, 22, 1.66, 7.5, 1.9, 0.80, 0.12);
    bouffees.push({ t0: d + FEU + 0.12, t1: d + FEU + 0.9, n: 46, o: (t, r) => [(r() - 0.5) * 0.8, 0.8 + 3.4 * r(), 0.95], v: (t, r) => [(r() - 0.5) * 0.8, 1.2 + 1.4 * r(), 0.9 * r()], vie: 1.5, r0: 0.08, r1: 0.55, monte: 0.35, frein: 1.8, col: GAZ, a: 0.11 });
    gerbes.push({ t0: d + CHOC, t1: d + CHOC + 0.06, n: 130, vie: 0.6, taille: 0.8, force: 1.0, trainee: 0.030, o: anneau(1.62, 0.40), v: (t, r) => [(r() - 0.5) * 6, 0.8 + 2.4 * r(), 1.2 + 2.6 * r()] }, { t0: d + FEU, t1: d + FEU + 0.30, n: 300, vie: 0.95, taille: 0.95, force: 1.3, trainee: 0.040, o: (t, r) => [(r() < 0.5 ? -1 : 1) * (0.74 + 0.12 * r()), 0.7 + 3.6 * r(), 1.38], v: (t, r) => { const c = r() < 0.5 ? -1 : 1; return [c * (0.4 + 3.4 * r()), 1.5 + 4.5 * r(), 0.8 + 3.2 * r()]; } }); }
  const sc = {
    T, cible: [2.31, 1.845, 0], ech: 0.0128, fixe: F.fini(), mobile: G.fini(), sol, neon: [P / 2, ZM + 0.3, 0.35], cle, froid, brume, boite: [-9, 14.5, 5.6, -3.4, 3], teinte, expo: 1.06, flaques,
    etincelles: etincelles(T, gerbes, () => 0), fumees: fumees(T, bouffees), pose,
  };
  return sc;
}
