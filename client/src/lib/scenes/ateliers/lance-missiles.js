// Lance-missiles : quatre tronçons arrivent sur le banc et s'accostent, deux bras les soudent, un troisième descend la charge dans sa baie ;
// le missile fini glisse sur la rampe, qui se dresse, déploie ses ailettes, et monte par la trappe, prête au tir. Pendant ce temps le
// suivant s'assemble : cycle de 16 s, deux missiles à la fois. Le même objet de bout en bout, rien n'est remplacé.
import { Forge, mat } from './forge.js';
import { brasRobot, mur, peindreSol, pupitre, rouleaux } from './hall.js';
import { cl, clesPolaires, doux, etincelles, fumees, mix, ph, souple } from './gestes.js';
import { coulee } from './embleme.js';
import { M } from './matieres.js';

const T = 16, TAU = 2 * Math.PI, R = 0.32, Z = 0.20, YR = 0.62, Y = YR + 0.10 + R; // rayon, axe du banc, dessus du rail, axe du missile
const XA = -4.2, XR = 0.25; // l'arrière du missile à l'assemblage, puis sur la rampe
const U = [0.62, 1.75, 2.55, 3.5], UC = 2.15; // les joints, la pointe, le milieu de la baie
const PX = 0.15, PY = 0.44, HAUT = 58 * Math.PI / 180, MONTE = 5.6; // pivot de la rampe, son angle dressé, la course du monte-charge
const OUV = 0.88; // demi-angle de l'ouverture de la baie
const TOUR = { axe: 'x', seg: 48 }, LONG = mat.base([0, 0, 1], [0, 1, 0], [-1, 0, 0], [0, 0, 0]); // un profil dessiné de face, allongé dans l'axe
const arc = (r, a, b, n) => Array.from({ length: n + 1 }, (_, i) => { const t = a + ((b - a) * i) / n; return [r * Math.sin(t), r * Math.cos(t)]; }); // angle compté depuis le haut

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
    G.en(M.email).tour([U[2] + 0.18, 0, 0], [[0, 0], ...Array.from({ length: 15 }, (_, i) => { const v = i / 14; return [R * Math.sqrt(1 - (v * 0.94) ** 1.9), v * 0.64]; })], { ...TOUR, ch: 0.002 }); G.en(M.verre).tour([U[2] + 0.81, 0, 0], [[0, 0], [0.114, 0], [0.095, 0.055], [0.055, 0.105], [0, 0.135]], { ...TOUR, ch: 0.002 }); G.en(M.acier).bague([U[2] + 0.812, 0, 0], 0.119, 0.09, 0.010, TOUR); patin(U[2] + 0.14, 0.09);
  }
}
/** La charge : son capot ferme la baie ; dessous, le cœur entre deux flasques. Origine sur l'axe du missile. */
function charge(G) {
  G.en(M.email).dans(LONG, () => G.profil([...arc(R, -OUV + 0.02, OUV - 0.02, 20), ...arc(R - 0.045, OUV - 0.02, -OUV + 0.02, 20)], 0.268, 0.005)); G.en(M.cire).boite([0, R - 0.004, 0], [0.20, 0.008, 0.030], 0.003);
  for (const s of [-1, 1]) { G.en(M.acier).cyl([s * 0.225, 0, 0], 0.150, 0.022, { axe: 'x', seg: 32 }); G.en(M.canon).boite([s * 0.225, 0.20, 0], [0.018, 0.075, 0.10], 0.006); } for (let k = 0; k < 5; k++) G.dans([0, 0, 0], [(k / 5) * TAU + 0.4, 0, 0], () => G.en(M.poli).cyl([0, 0.132, 0], 0.010, 0.205, { axe: 'x', seg: 10 }));
}
const coeur = (G) => G.en(M.cyan).cyl([0, 0, 0], 0.105, 0.20, { axe: 'x', seg: 32 });
const ailette = (G) => { G.en(M.nuit).dans([0.43, 0, 0], () => G.profil([[-0.17, 0], [0.16, 0], [0.00, 0.30], [-0.17, 0.30]], 0.010, 0.004)); G.en(M.ambre).boite([0.345, 0.275, 0], [0.080, 0.018, 0.012], 0.004); };

export function lanceMissiles() {
  const F = new Forge(), G = new Forge(); let np = 1; const noms = {}, N = (n) => (noms[n] ??= np++);
  const XF = -0.80; // l'arrivée des charges, par un passage dans le mur
  mur(F, -2.9, { neonY: 2.35, graine: 45, travees: 'cadbaecdab', ouvertures: [[XF, 0.44, 0.72, 1.56]] });

  // ── le banc d'assemblage : deux guides polis, façade à panneaux, trois lunettes de centrage
  const A = -12, B = -0.06, m = (A + B) / 2, l = (B - A) / 2;
  F.sur(0).en(M.nuit).boite([m, 0.30, Z], [l, 0.27, 0.26], 0.03); F.en(M.acier).boite([m, 0.02, Z], [l, 0.02, 0.36], 0.008); F.en(M.blindage).boite([m, 0.575, Z], [l, 0.022, 0.30], 0.010); for (const s of [-1, 1]) F.en(M.poli).boite([m, 0.604, Z + s * 0.13], [l, 0.014, 0.030], 0.005); F.en(M.danger).boite([m, 0.575, Z + 0.301], [l, 0.014, 0.004], 0.002);
  for (let x = A + 0.45; x < B - 0.3; x += 0.90) { F.en(M.blindage).boite([x, 0.30, Z + 0.262], [0.40, 0.17, 0.008], 0.008); F.en(M.acier); for (const u of [-0.34, 0.34]) F.vis([x + u, 0.42, Z + 0.271], 0.012, 'z'); }
  U.slice(0, 3).forEach((u, k) => { const x = XA + u; F.en(M.canon).boite([x, 0.30, Z + 0.272], [0.15, 0.045, 0.010], 0.008); G.sur(N('t' + k)).en(M.vert).boite([x, 0.30, Z + 0.283], [0.115, 0.016, 0.004], 0.003); });

  // ── deux jeux de tronçons : celui qu'on assemble, celui qui est sur la rampe
  for (const j of ['a', 'b']) { for (let k = 0; k < 4; k++) { G.sur(N(j + k)).marque(30 + k); troncon(G, k); } G.sur(N(j + 'c')).marque(36); charge(G); G.sur(N(j + 'l')); coeur(G); for (let k = 0; k < 4; k++) { G.sur(N(j + 'f' + k)).marque(37); ailette(G); }
    for (let k = 0; k < 3; k++) G.sur(N(j + 'j' + k)).en(M.chaud).tore([U[k], 0, 0], R - 0.002, 0.009, { axe: 'x', seg: 48, n: 6 }); G.sur(N(j + 'j3')).en(M.chaud).dans([UC, 0, 0], [OUV, 0, 0], () => G.boite([0, R - 0.002, 0], [0.27, 0.007, 0.010], 0.003)); }

  // ── les bras : deux soudeurs, un porteur
  const BASES = [[-3.30, 0, -1.35], [-1.85, 0, -1.35], [-1.05, 0, 1.75]], bras = BASES.map((b, k) => brasRobot(F, G, N, 'r' + k, b)), BUSE = 0.40, VENT = 0.172;
  for (const k of [0, 2]) { G.sur(N('outil' + k)).en(M.canon).cyl([0, -0.150, 0], 0.060, 0.045).en(M.ambre).cyl([0, -0.205, 0], 0.046, 0.020).en(M.acier).cyl([0, -0.270, 0], 0.026, 0.055).en(M.cuivre).cyl([0, -0.350, 0], 0.017, 0.032, { r2: 0.008 }); G.en(M.canon).boite([0.075, -0.20, 0], [0.022, 0.060, 0.030], 0.008); }
  G.sur(N('outil1')).en(M.canon).boite([0, -0.128, 0], [0.17, 0.018, 0.115], 0.01).en(M.ambre).boite([0, -0.106, 0], [0.07, 0.012, 0.05], 0.006).en(M.cyan).boite([0, -0.128, 0.116], [0.05, 0.006, 0.002], 0.001); for (const x of [-0.11, 0.11]) G.en(M.noir).cyl([x, -0.158, 0], 0.034, 0.014, { r2: 0.022 }).en(M.poli).cyl([x, -0.145, 0], 0.012, 0.014);
  const YF = 0.84, HF = 0.165; rouleaux(F, { axe: 'z', a: -4.3, b: -0.80, c: XF, y: YF, hw: 0.36, pas: 0.15, pieds: 1.35 }); // charges : le bas des flasques sur les rouleaux
  for (let c = 0; c < 6; c++) { G.sur(N('q' + c)).marque(36); charge(G); G.sur(N('q' + c + 'l')); coeur(G); } G.sur(N('main')).marque(36); charge(G); G.sur(N('mainl')); coeur(G);

  // ── le monte-charge : deux mâts fixes qui passent la trappe, le plateau, la rampe
  const XM = [0.95, 3.15], ZM = -1.30;
  F.sur(0).en(M.noir).boite([1.98, 0.006, Z - 0.05], [2.02, 0.006, 0.86], 0.002); for (const z of [-0.45, 0.45]) F.en(M.acier).boite([1.98, 0.018, Z - 0.05 + z], [1.95, 0.012, 0.050], 0.005); for (const x of [0.5, 1.98, 3.46]) F.en(M.canon).boite([x, 0.016, Z - 0.05], [0.050, 0.010, 0.78], 0.004); for (const x of [0.5, 3.46]) for (const z of [-0.45, 0.45]) F.en(M.canon).cyl([x, 0.026, Z - 0.05 + z], 0.075, 0.008); for (const s of [-1, 1]) { F.en(M.danger).boite([1.98, 0.02, Z - 0.05 + s * 0.90], [2.10, 0.020, 0.035], 0.006); F.en(M.danger).boite([1.98 + s * 2.065, 0.02, Z - 0.05], [0.035, 0.020, 0.86], 0.006); }
  for (const x of XM) { F.en(M.acier).boite([x, 0.04, ZM], [0.30, 0.04, 0.28], 0.012); for (const u of [-0.22, 0.22]) for (const w of [-0.20, 0.20]) F.vis([x + u, 0.08, ZM + w], 0.024); F.en(M.nuit).boite([x, 3.6, ZM], [0.13, 3.55, 0.12], 0.025); for (const s of [-1, 1]) F.en(M.poli).boite([x + s * 0.10, 3.6, ZM + 0.125], [0.014, 3.5, 0.012], 0.004); for (let y = 0.3; y < 6; y += 0.09) F.en(M.canon).boite([x, y, ZM + 0.126], [0.045, 0.022, 0.010], 0.003); F.en(M.neon).boite([x, 1.9, ZM + 0.123], [0.075, 0.004, 0.002], 0.001); }
  for (const y of [1.35, 2.75]) F.en(M.nuit).boite([(XM[0] + XM[1]) / 2, y, ZM - 0.06], [1.05, 0.07, 0.045], 0.014);
  { const g = G.sur(N('plateau')); g.en(M.nuit).boite([1.98, 0.095, Z - 0.05], [1.98, 0.060, 0.82], 0.020); g.en(M.grille).boite([1.98, 0.158, Z - 0.05], [1.86, 0.004, 0.72], 0.002); g.en(M.ambre).boite([1.98, 0.095, Z + 0.775], [1.94, 0.030, 0.006], 0.004); g.en(M.neon).boite([1.98, 0.135, Z + 0.778], [1.80, 0.006, 0.003], 0.002);
    for (const x of XM) { g.en(M.ambre).boite([x, 0.62, ZM + 0.235], [0.24, 0.50, 0.045], 0.018); g.en(M.nuit).boite([x, 0.14, -0.86], [0.20, 0.05, 0.26], 0.012); for (const s of [-1, 1]) for (const y of [0.24, 0.98]) g.en(M.usine).cyl([x + s * 0.175, y, ZM + 0.13], 0.055, 0.05, { axe: 'z', seg: 18 }); g.en(M.canon).boite([x, 0.62, ZM + 0.284], [0.13, 0.30, 0.006], 0.004); for (const s of [-1, 1]) g.dans([x + s * 0.20, 0.42, -0.80], () => { g.en(M.nuit).boite([0, -0.10, 0.02], [0.020, 0.20, 0.24], 0.008); }); }
    for (const s of [-1, 1]) { const z = Z + s * 0.27; g.en(M.nuit).boite([PX, 0.29, z], [0.17, 0.14, 0.032], 0.012); g.en(M.acier).cyl([PX, PY, z], 0.105, 0.040, { axe: 'z', seg: 28 }).cyl([3.35, 0.24, Z + s * 0.31], 0.075, 0.050, { axe: 'z', seg: 20 }); g.en(M.canon).boite([3.35, 0.19, Z + s * 0.31], [0.14, 0.035, 0.075], 0.010); g.en(M.ambre).boite([3.62, 0.24, z - s * 0.12], [0.05, 0.10, 0.05], 0.012); }
    for (const [x, z] of [[0.12, Z + 0.68], [3.84, Z + 0.68], [3.84, Z - 0.78]]) g.en(M.canon).cyl([x, 0.18, z], 0.055, 0.025); }
  coulee(G, [XM[1], 0.66, ZM + 0.291], 0.24, M.blindage);
  G.sur(N('feux')).en(M.orange); for (const [x, z] of [[0.12, Z + 0.68], [3.84, Z + 0.68], [3.84, Z - 0.78]]) G.cyl([x, 0.235, z], 0.036, 0.032, { ch: 0.010, seg: 16 });
  // la rampe, origine au pivot
  { const g = G.sur(N('rampe')), h = YR - PY; g.en(M.ambre); for (const s of [-1, 1]) g.boite([1.80, h - 0.10, s * 0.155], [1.80, 0.060, 0.024], 0.010); for (let x = 0.25; x < 3.6; x += 0.42) g.en(M.nuit).boite([x, h - 0.10, 0], [0.030, 0.045, 0.14], 0.006); g.en(M.blindage).boite([1.80, h - 0.032, 0], [1.80, 0.016, 0.19], 0.006); for (const s of [-1, 1]) g.en(M.poli).boite([1.80, h - 0.016, s * 0.13], [1.80, 0.014, 0.030], 0.005);
    g.en(M.acier).cyl([0, 0, 0], 0.055, 0.33, { axe: 'z', seg: 24 }); g.en(M.nuit).boite([0.10, 0.02, 0], [0.14, 0.08, 0.20], 0.014); g.en(M.acier).boite([0.045, h + 0.045, 0], [0.028, 0.045, 0.16], 0.008); g.en(M.canon).cyl([2.0, -0.04, 0], 0.040, 0.36, { axe: 'z', seg: 20 }); for (const u of [1.05, 2.55]) g.en(M.nuit).boite([u, h - 0.07, 0], [0.09, 0.030, 0.40], 0.008);
    G.sur(N('fil')).en(M.vert); for (const s of [-1, 1]) G.boite([1.80, h - 0.10, s * 0.181], [1.70, 0.010, 0.003], 0.002);
    for (const s of [-1, 1]) { G.sur(N('mors' + s)); for (const u of [1.05, 2.55]) { G.en(M.ambre).boite([u, h + 0.17, s * 0.055], [0.070, 0.24, 0.028], 0.014); G.en(M.noir).boite([u, h + 0.36, s * 0.018], [0.060, 0.10, 0.014], 0.006); G.en(M.acier).cyl([u, h - 0.03, s * 0.055], 0.036, 0.080, { axe: 'x', seg: 16 }); } } }
  for (const s of [-1, 1]) [0.066, 0.050, 0.035].forEach((r, k) => G.sur(N('v' + s + k)).en(k ? M.poli : M.nuit).cyl([0.48, 0, 0], r, 0.48, { axe: 'x', seg: 20 }).en(M.acier).cyl([0.94, 0, 0], r + 0.008, 0.020, { axe: 'x', seg: 20 }));
  F.sur(0); for (const x of XM) F.en(M.canon).boite([x, 2.35, ZM + 0.17], [0.075, 0.05, 0.05], 0.012); G.sur(N('gyro')).en(M.orange); for (const x of XM) G.cyl([x, 2.44, ZM + 0.17], 0.046, 0.045, { ch: 0.012, seg: 18 });

  // ── la réserve : deux missiles finis sur leur râtelier, au fond à droite
  F.sur(0).dans([4.95, 0, -1.95], () => {
    for (const x of [0.62, 2.55]) { for (const z of [-0.46, 0.46]) { F.en(M.nuit).boite([x, 1.12, z], [0.055, 1.12, 0.045], 0.012); F.en(M.acier).boite([x, 0.02, z], [0.12, 0.02, 0.10], 0.008); F.en(M.ambre).boite([x, 2.27, z], [0.065, 0.035, 0.055], 0.012); } for (const y of [0.30, 1.30]) { F.en(M.ambre).boite([x, y, 0], [0.050, 0.050, 0.46], 0.012); F.en(M.noir).boite([x, y + 0.062, 0], [0.060, 0.016, 0.20], 0.005); for (const q of [-1, 1]) F.en(M.canon).dans([x, y + 0.10, q * 0.24], [q * -0.55, 0, 0], () => F.boite([0, 0, 0], [0.050, 0.070, 0.022], 0.008)); F.en(M.vert).boite([x, y, 0.464], [0.014, 0.014, 0.004], 0.002); } }
    for (const z of [-0.46, 0.46]) for (const y of [0.30, 1.30]) F.en(M.nuit).boite([1.585, y - 0.09, z], [0.965, 0.040, 0.030], 0.010); F.en(M.canon).boite([1.585, 2.20, -0.46], [0.965, 0.030, 0.025], 0.008);
    for (const y of [0.80, 1.80]) F.dans([0, y, 0], () => { for (let k = 0; k < 4; k++) if (k !== 2) { F.marque(30 + k); troncon(F, k); } F.marque(32).en(M.blindage).cyl([UC, 0, 0], R, 0.40, { ...TOUR, ch: 0.008 }); for (let k = 0; k < 4; k++) F.dans([0, 0, 0], [Math.PI / 4 + (k * Math.PI) / 2, 0, 0], () => F.dans([0, R + 0.012, 0], [[1, -1, 1, -1][k] * 1.45, 0, 0], () => ailette(F))); });
  });
  pupitre(F, -3.25, 1.75, 0.12);
  const sol = peindreSol({ rect: [-10, -2.9, 20, 7.2], zones: [[-4.4, 0.62, 2.9, 0.62, true]], caniveaux: [[-9, 2.35, 18, 0.16]], traces: [[4.6, 1.2, 9.5, 1.2, 0.16]] });

  // ── les temps
  const FROID = [0.86, 0.93, 1], CYAN = [0.22, 0.72, 1.0], JAUNE = [1, 0.62, 0.28], ARC = [0.62, 0.80, 1];
  const ARRIVEE = [0.5, 2.9], CHOC = [3.55, 3.95, 4.35], PART = [13.4, 15.6]; // joints 2, 1, 0 dans l'ordre où ils se ferment
  const SOUD = [[7.0, 8.5], [4.7, 6.2], [4.7, 6.2], [9.7, 11.0]], POSEE = 8.05, PRISE = 10.35; // par joint ; charge posée, charge suivante prise
  const recul = (s, k) => 7.8 * (1 - souple(ph(s, ...ARRIVEE))) + [3, 2, 1, 0].slice(k, k + 1).reduce((d, g) => { let e = 0; for (let i = 0; i < g; i++) e += 0.20 * (1 - ph(s, CHOC[i] - 0.38, CHOC[i]) ** 2); return e; }, 0);
  const avance = (s) => XA + (XR - XA) * souple(ph(s, ...PART)), dresse = (s) => HAUT * souple(ph(s, 0.35, 3.7)) * (1 - souple(ph(s, 9.45, 10.0))), monte = (s) => MONTE * souple(ph(s, 6.0, 9.4)) * (1 - souple(ph(s, 10.0, 13.1)));
  const chaleur = (t) => (t < 0 ? 0 : 1.04 * Math.exp(-t * 0.42)), temp = (s, k, u = 0.5) => chaleur(s - mix(...SOUD[k], u) - 0.02);
  const fin = [(s) => ph(s, 3.95, 4.10), (s) => ph(s, 4.20, 4.35), (s) => ph(s, 4.45, 4.60), (s) => ph(s, 4.70, 4.85)].map((f) => (s) => { const u = f(s); return u <= 0 ? 0 : u >= 1 ? 1 : 1 - (1 - u) ** 2 * Math.cos(u * 4); });
  // la torche suit le joint : par-dessus, de l'arrière vers nous ; puis le long du capot
  const surJoint = (k, s) => { const t = mix(-0.95, 0.95, ph(s, ...SOUD[k])); return [XA + U[k], Y + (R + 0.012) * Math.cos(t), Z + (R + 0.012) * Math.sin(t)]; }, surCapot = (s) => [XA + UC + mix(-0.25, 0.25, ph(s, ...SOUD[3])), Y + (R + 0.012) * Math.cos(OUV), Z + (R + 0.012) * Math.sin(OUV)];
  const up = (q, d) => [q[0], q[1] + d, q[2]], BU = (q) => up(q, BUSE - 0.018), REP = [[-3.55, 2.05, -0.75], [-1.45, 2.15, -0.70], [-0.75, 2.05, 1.05]];
  const j = (k, f) => BU(surJoint(k, SOUD[k][f])), c3 = (f) => BU(surCapot(SOUD[3][f]));
  const g0 = clesPolaires(BASES[0], [[0, REP[0]], [3.9, REP[0]], [4.5, up(j(1, 0), 0.10)], [4.7, j(1, 0)], [6.2, j(1, 1)], [6.45, up(j(1, 1), 0.25)], [6.8, up(j(0, 0), 0.12)], [7.0, j(0, 0)], [8.5, j(0, 1)], [8.8, up(j(0, 1), 0.25)], [9.7, REP[0]]]);
  const g2 = clesPolaires(BASES[2], [[0, REP[2]], [3.9, REP[2]], [4.5, up(j(2, 0), 0.12)], [4.7, j(2, 0)], [6.2, j(2, 1)], [6.4, up(j(2, 1), 0.2)], [7.1, REP[2]], [8.9, REP[2]], [9.5, up(c3(0), 0.15)], [9.7, c3(0)], [11.0, c3(1)], [11.2, up(c3(1), 0.2)], [12.0, REP[2]]]);
  const DP = [XA + UC, Y + R + VENT, Z], DF = [XF, YF + HF + R + VENT, -1.12], g1 = clesPolaires(BASES[1], [[0, REP[1]], [6.4, REP[1]], [7.15, up(DP, 0.62)], [7.85, DP], [8.2, DP], [8.7, up(DP, 0.5)], [9.7, up(DF, 0.5)], [10.2, DF], [10.5, DF], [11.0, up(DF, 0.55)], [12.0, REP[1]]]);
  const souder = (k, s) => (s > SOUD[k][0] && s < SOUD[k][1] ? Math.min(1, (s - SOUD[k][0]) * 12, (SOUD[k][1] - s) * 12) : 0);

  /** Un missile entier : son repère, ce que chaque tronçon a de retard, l'ouverture des ailettes, la charge en place ou non, les joints. */
  function missile(E, q, m, ret, d, pleine, joints, feu) {
    for (let k = 0; k < 4; k++) E.met(N(q + k), mat.mul(m, mat.pos(-ret[k], 0, 0)));
    for (let k = 0; k < 4; k++) { // les ailettes repliées se couchent sur le flanc, sans toucher le banc
      E.met(N(q + 'f' + k), mat.mul(mat.mul(m, mat.pos(-ret[0], 0, 0)), mat.mul(mat.rx(Math.PI / 4 + (k * Math.PI) / 2), mat.mul(mat.pos(0, R + 0.012, 0), mat.rx([1, -1, 1, -1][k] * 1.45 * (1 - d[k])))))); }
    if (pleine) { const c = mat.mul(m, mat.pos(UC, 0, 0)); E.met(N(q + 'c'), c).met(N(q + 'l'), c, [feu]); }
    joints.forEach((t, k) => { if (t !== null) E.met(N(q + 'j' + k), m, [t]); });
  }

  function pose(s, E) {
    const pouls = 0.75 + 0.15 * Math.sin((TAU * 8 * s) / T), xm = avance(s), ret = [0, 1, 2, 3].map((k) => recul(s, k)), I = mat.pos(0, 0, 0);
    // la rampe et son plateau
    const L = monte(s), a = dresse(s), pl = mat.pos(0, L, 0), ra = mat.mul(mat.pos(PX, PY + L, Z), mat.rz(a)), serre = s < 9 ? 1 : s > 15.6 ? doux(ph(s, 15.6, 15.95)) : 0, surRampe = mat.mul(ra, mat.pos(XR - PX, Y - PY, 0));
    const alerte = Math.min(1, ph(s, 0.1, 0.4), 1 - ph(s, 12.9, 13.3)), bat = alerte * (0.5 + 0.5 * Math.sin((TAU * 24 * s) / T)) ** 2, pret = ph(s, 4.9, 5.1) * (1 - ph(s, 9.2, 9.5));
    E.met(N('plateau'), pl).met(N('feux'), pl, [0.06 + 1.1 * bat]).met(N('rampe'), ra).met(N('fil'), ra, [0.05 + 0.6 * pret]).met(N('gyro'), I, [0.06 + 1.1 * bat]);
    for (const k of [-1, 1]) { E.met(N('mors' + k), mat.mul(ra, mat.pos(0, 0, k * mix(0.47, 0.325, serre)))); const p0 = [3.35, 0.24 + L, Z + k * 0.31], p1 = mat.pt(ra, [2.0, -0.04, k * 0.31]), dx = p1[0] - p0[0], dy = p1[1] - p0[1], lg = Math.hypot(dx, dy), an = Math.atan2(dy, dx), reste = lg - 0.96; for (let i = 0; i < 3; i++) E.met(N('v' + k + i), mat.mul(mat.mul(mat.pos(...p0), mat.rz(an)), mat.pos((reste * i) / 2, 0, 0))); }
    // les deux missiles
    missile(E, 'a', mat.pos(xm, Y, Z), ret, [0, 0, 0, 0], s >= POSEE, SOUD.map((_, k) => (s > SOUD[k][0] + 0.75 * (k < 3 ? 1 : 0.9) ? temp(s, k) : null)), pouls * 0.8);
    if (s < 9.45) missile(E, 'b', surRampe, [0, 0, 0, 0], fin.map((f) => f(s)), true, SOUD.map((_, k) => temp(s + T, k)), pouls * 0.8);
    for (let k = 0; k < 3; k++) E.met(N('t' + k), I, [0.05 + 0.55 * ph(s, SOUD[k][1], SOUD[k][1] + 0.2) * (1 - ph(s, 13.4, 13.7))]);
    // les bras et les charges
    const W = [g0(s, doux), g1(s, souple), g2(s, doux)]; for (const [i, k] of [[0, 1], [0, 0], [2, 2]]) if (s >= SOUD[k][0] && s <= SOUD[k][1]) W[i] = BU(surJoint(k, s)); if (s >= SOUD[3][0] && s <= SOUD[3][1]) W[2] = BU(surCapot(s));
    W.forEach((w, k) => E.met(N('outil' + k), bras[k](E, w, 0).mw)); const met2 = (n, p) => { E.met(N(n), mat.pos(...p)); E.met(N(n + 'l'), mat.pos(...p), [pouls * 0.8]); };
    if (s < POSEE || s >= PRISE) met2('main', [W[1][0], W[1][1] - VENT - R, W[1][2]]); const f = 0.62 * souple(ph(s, 11.0, 12.2)); for (let c = s < PRISE ? 0 : 1; c < 6; c++) met2('q' + c, [XF, YF + HF, -1.12 - 0.62 * c + f]);
    // lumières
    const eclat = 0.80 + 0.20 * Math.sin(s * 173) * Math.sin(s * 97); for (const k of [0, 1, 2, 3]) { const g = souder(k, s); if (g <= 0) continue; const p = k < 3 ? surJoint(k, s) : surCapot(s); E.halo(p, 0.22, ARC, 0.6 * g * eclat); E.halo(p, 0.06, [0.95, 0.98, 1], 4 * g * eclat); }
    const g1s = Math.max(souder(1, s), souder(0, s)), p1 = souder(1, s) > 0 ? surJoint(1, s) : surJoint(0, s), g2s = Math.max(souder(2, s), souder(3, s)), p2 = souder(2, s) > 0 ? surJoint(2, s) : surCapot(s);
    if (g1s > 0) E.lampe([p1[0], p1[1] + 0.22, p1[2] + 0.18], 3.2, ARC, 3.0 * g1s * eclat); if (g2s > 0) E.lampe([p2[0], p2[1] + 0.22, p2[2] + 0.18], 3.2, ARC, 3.0 * g2s * eclat);
    const main = s < POSEE || s >= PRISE ? [W[1][0], W[1][1] - 0.45, W[1][2] + 0.2] : null; if (main) E.lampe(main, 1.1, CYAN, 1.7 * pouls, 0.1); if (bat > 0.02) E.lampe([2.0, 2.45, ZM + 0.6], 3.0, [1, 0.45, 0.08], 2.4 * bat, 0.2);
    const jour = souple(ph(s, 4.6, 6.4)) * (1 - souple(ph(s, 11.6, 13.4))); E.lampe([1.9, 4.6, 0.5], 5.6, [0.80, 0.90, 1], 1.6 + 14 * jour, 0.3 * jour); // la trappe ouverte
    E.lampe([-5.2, 3.0, 0.9], 3.6, FROID, 2.3, 0); E.lampe([-1.9, 3.2, 1.0], 3.8, FROID, 2.8, 0); E.lampe([2.2, 2.7, 1.9], 3.4, FROID, 2.2, 0); E.lampe([6.6, 3.0, 0.4], 3.8, FROID, 2.6, 0);
  }

  const appui = (x, z) => (Math.abs(z - Z) < 0.30 && x < B ? 0.60 : 0);
  const gerbe = (k, n) => ({ t0: SOUD[k][0] + 0.05, t1: SOUD[k][1] - 0.05, n, vie: 0.8, taille: 0.75, force: 1.0, trainee: 0.034, o: (t) => (k < 3 ? surJoint(k, t) : surCapot(t)), v: (t, r) => { const g = r() * TAU, v = 0.4 + 1.9 * r(); return [Math.cos(g) * v, 0.9 + 2.0 * r(), Math.sin(g) * v * 0.7 + 0.5]; } });
  const VAP = [0.58, 0.68, 0.78], jet = (t0, u) => ({ t0, t1: t0 + 0.35, n: 16, o: (t, r) => { const g = r() * TAU; return [XA + u, Y + R * Math.cos(g), Z + R * Math.sin(g)]; }, v: (t, r) => [(r() - 0.5) * 0.5, 0.3 * r(), 0.7 * r()], vie: 1.3, r0: 0.05, r1: 0.34, monte: 0.18, frein: 2.0, col: VAP, a: 0.15 });
  return {
    T, cible: [1.75, 1.22, -0.05], ech: 0.0114, fixe: F.fini(), mobile: G.fini(), sol, neon: [2.344, -2.8], cle: { dir: [-0.42, 0.86, 0.46], col: [3.0, 3.2, 3.5] }, boite: [-9.2, 10.4, 4.6, -3.4, 3.4], teinte: [0.022, 0.032, 0.046], expo: 1.04,
    flaques: new Float32Array([-4.4, 1.6, 2.4, 0.75, -1.0, 1.7, 2.4, 0.8, 2.2, 1.5, 2.8, 0.95, 6.6, 1.2, 2.8, 0.85, 0.13, 0, 0, 0, 0.13, 0, 0, 0]),
    etincelles: etincelles(T, [gerbe(0, 330), gerbe(1, 330), gerbe(2, 330), gerbe(3, 280)], appui),
    fumees: fumees(T, [jet(CHOC[0] - 0.05, U[2]), jet(CHOC[1] - 0.05, U[1]), jet(CHOC[2] - 0.05, U[0]), { t0: 3.4, t1: 6.6, n: 46, o: (t, r) => [-0.10 + 0.3 * (r() - 0.5), 0.72 + 0.2 * r(), Z + 0.3 * (r() - 0.5)], v: (t, r) => [-0.5 * r() - 0.1, -0.25, 0.5 * r()], vie: 2.2, r0: 0.08, r1: 0.55, monte: -0.05, frein: 1.6, col: VAP, a: 0.13 }]), pose,
  };
}
