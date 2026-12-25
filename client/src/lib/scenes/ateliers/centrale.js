// Centrale au charbon : le charbon tombe dans la trémie, la grille à chaîne l'emmène brûler dans la gueule ouverte du foyer ; les
// pompes à pistons remplissent le ballon ; la vapeur lance la turbine ouverte, qui entraîne l'alternateur. Cycle de 8 s.
import { Forge, mat, v3 } from './forge.js';
import { mur, mobilier, peindreSol } from './hall.js';
import { cl, etincelles, fumees, hasard, mix, ph } from './gestes.js';
import { coulee } from './embleme.js';
import { M } from './matieres.js';

const T = 8, TAU = 2 * Math.PI, BX = -4.75, ZF = 0.75, YG = 0.80; // chaudière : centre, façade, dessus de la grille
const PASC = 0.2, NC = 9, LG = 1.45; // colonnes de charbon sur la grille ; demi-largeur de la gueule
const PX = -1.55, PZ = 0.62, YV = 1.52, RM = 0.15, LB = 0.62; // pompes : vilebrequin, manivelle, bielle
const YA = 1.62, X0 = 0.55, X1 = 4.0, NE = 9, NP = 30; // arbre de la turbine, étages, ailettes
const XA = 6.05, YT = 3.05, FINC = [BX - 1.30, 3.36], PASM = 0.225, NM = 12; // alternateur ; tapis de charbon
const ZB = -1.00, XR = -1.78, ZR = -0.92, RE = 0.46, YR = 0.80, HR = 1.12; // ballon en retrait du tapis ; réservoir d'eau : axe, rayon, bas du verre droit, hauteur
const rayon = (x) => mix(0.62, 1.16, ph(x, X0, X1));

export function centrale() {
  const F = new Forge(), G = new Forge(); let np = 1; const noms = {}, P = (n) => (noms[n] ??= np++), R = hasard(313);
  mur(F, -2.9, { neonY: 2.35, graine: 9, travees: 'acbeadcbea' }); coulee(F, [1.95, 1.66, -2.90], 0.27, M.blindage); mobilier(F, 'futs', -0.6, -2.3); mobilier(F, 'servante', 0.75, -2.45);

  // ── la chaudière : un mur d'acier et de tubes autour d'une gueule de feu
  const bas = 0.62, haut = 1.62, ZD = -1.55, W = 2.05, H = 2.62;
  F.sur(0).dans([BX, 0, 0], () => {
    const zc = (ZF + ZD) / 2, zd = (ZF - ZD) / 2;
    F.en(M.nuit).boite([0, bas / 2, zc], [W + 0.1, bas / 2, zd + 0.06], 0.04); // socle
    for (const s of [-1, 1]) F.en(M.nuit).boite([s * (W + LG) / 2, (bas + H) / 2, zc], [(W - LG) / 2, (H - bas) / 2, zd], 0.03);
    F.en(M.nuit).boite([0, (haut + H) / 2, zc], [LG + 0.02, (H - haut) / 2, zd], 0.02); F.en(M.ceram).boite([0, (bas + haut) / 2, ZD + 0.5], [LG, (haut - bas) / 2, 0.1], 0.02);
    for (const s of [-1, 1]) F.en(M.ceram).boite([s * (LG - 0.03), (bas + haut) / 2, 0.1], [0.04, (haut - bas) / 2, 0.6], 0.012);
    // cadre de la gueule, rivets, traverse rayée
    for (const s of [-1, 1]) { F.en(M.canon).boite([s * (LG + 0.07), (bas + haut) / 2, ZF + 0.03], [0.1, (haut - bas) / 2 + 0.16, 0.07], 0.025); for (let y = 0.6; y < 1.75; y += 0.16) F.en(M.acier).vis([s * (LG + 0.07), y, ZF + 0.1], 0.02, 'z'); }
    F.en(M.canon).boite([0, haut + 0.08, ZF + 0.03], [LG + 0.17, 0.1, 0.07], 0.025).boite([0, bas + 0.04, ZF + 0.05], [LG + 0.17, 0.07, 0.09], 0.02); for (let x = -LG; x <= LG + 0.01; x += LG / 8) F.en(M.acier).vis([x, haut + 0.08, ZF + 0.1], 0.02, 'z');
    F.en(M.danger).boite([0, bas - 0.08, ZF + 0.066], [W, 0.03, 0.006], 0.003);
    // portes blindées, rabattues de chaque côté
    for (const s of [-1, 1]) F.dans([s * (LG + 0.17), (bas + haut) / 2, ZF + 0.1], [0, s * -0.42, 0], () => { F.en(M.ambre).boite([s * 0.30, 0, 0.05], [0.28, 0.46, 0.05], 0.025); F.en(M.canon).boite([s * 0.30, 0.2, 0.105], [0.24, 0.035, 0.014], 0.008).boite([s * 0.30, -0.2, 0.105], [0.24, 0.035, 0.014], 0.008); F.en(M.poli).cyl([0, 0.3, 0.03], 0.04, 0.1).cyl([0, -0.3, 0.03], 0.04, 0.1); });
    // tubes d'eau sur la façade haute, collecteurs
    for (let x = -W + 0.12; x < W - 0.05; x += 0.128) F.en(R() < 0.22 ? M.rouille : M.acier).cyl([x, 2.13, ZF + 0.05], 0.045, 0.34, { seg: 12 });
    for (const y of [1.84, 2.42]) F.en(M.poli).cyl([0, y, ZF + 0.07], 0.075, W, { axe: 'x', seg: 20 }); for (const x of [-1.5, -0.5, 0.5, 1.5]) for (const y of [1.84, 2.42]) F.en(M.canon).cyl([x, y, ZF + 0.07], 0.095, 0.035, { axe: 'x' });
    // dessus : passerelle, garde-corps à taille humaine, ballon de vapeur, soupapes
    F.en(M.grille).boite([0, H + 0.02, 0.38], [W, 0.02, 0.34], 0.008); for (let x = -0.55; x <= W + 0.01; x += 0.325) F.en(M.ambre).cyl([x, H + 0.2, 0.68], 0.012, 0.18, { seg: 8 }); for (const y of [0.2, 0.38]) F.en(M.ambre).cyl([(W - 0.55) / 2, H + y, 0.68], 0.012, (W + 0.55) / 2, { axe: 'x', seg: 8 });
    F.en(M.blindage).tour([0.15, 3.1, ZB], [[0, -1.92], [0.30, -1.84], [0.45, -1.62], [0.45, 1.62], [0.30, 1.84], [0, 1.92]], { axe: 'x', seg: 48, ch: 0.02 }); for (const x of [-1.45, -0.75, -0.05, 0.65, 1.35]) F.en(M.acier).bague([0.15 + x, 3.1, ZB], 0.475, 0.44, 0.045, { axe: 'x', seg: 48 }).couronne([0.15 + x + 0.045, 3.1, ZB], 0.462, 16, 0.011, 'x', 1);
    for (const x of [-1.2, 1.4]) F.en(M.canon).boite([x, H + 0.12, ZB], [0.12, 0.14, 0.4], 0.02);
    for (const x of [-0.2, 0.5]) { F.en(M.laiton).cyl([x, 3.62, ZB], 0.075, 0.09).cyl([x, 3.75, ZB], 0.05, 0.06); F.en(M.poli).boite([x + 0.1, 3.83, ZB], [0.17, 0.014, 0.022], 0.006); F.en(M.noir).cyl([x + 0.25, 3.8, ZB], 0.045, 0.035); }
    // échelle sur le flanc droit de la façade, hublots
    for (const s of [-1, 1]) F.en(M.ambre).cyl([1.80 + s * 0.09, 1.6, ZF + 0.18], 0.012, 1.02, { seg: 8 }); for (let y = 0.7; y < 2.6; y += 0.1) F.en(M.ambre).cyl([1.80, y, ZF + 0.18], 0.008, 0.09, { axe: 'x', seg: 6 });
    for (const x of [-1.3, -0.65, 0, 0.65, 1.3]) { F.en(M.ouies).boite([x, 0.3, ZF + 0.066], [0.24, 0.13, 0.008], 0.004); }
    // trémie à charbon
    F.dans([-1.12, H, -0.02], () => { for (const s of [-1, 1]) { F.en(M.blindage).dans([s * 0.42, 0.24, 0], [0, 0, s * -0.32], () => F.boite([0, 0, 0], [0.025, 0.27, 0.42], 0.012)); F.dans([0, 0.24, s * 0.42], [s * 0.32, 0, 0], () => F.boite([0, 0, 0], [0.42, 0.27, 0.025], 0.012)); } F.en(M.danger).boite([0, 0.47, 0.525], [0.48, 0.03, 0.012], 0.004); F.en(M.noir).boite([0, 0.12, 0], [0.38, 0.12, 0.38], 0.03); for (let i = 0; i < 46; i++) F.en(M.charbon).dans([(R() - 0.5) * 0.62, 0.26 + R() * 0.06, (R() - 0.5) * 0.62], [R() * 6, R() * 6, 0], () => F.boite([0, 0, 0], [0.05 + 0.04 * R(), 0.04 + 0.03 * R(), 0.05 + 0.03 * R()], 0.02, [0.7, 0.75])); });
  });
  // la grille à chaîne et le lit de charbon
  G.sur(P('grille')).en(M.tapis).boite([BX, YG - 0.028, 0.02], [LG - 0.06, 0.028, 0.70], 0.006);
  const colonnes = Math.ceil((2 * LG) / PASC) + NC + 1;
  for (let i = 0; i < colonnes; i++) { const q = hasard(500 + (i % NC) * 23); G.sur(P('lit' + i)).marque(20 + (i % NC)).en(M.chaud); for (let k = 0; k < 8; k++) { const r = 0.05 + 0.045 * q(); G.dans([(q() - 0.5) * 0.12, r * 0.6 + (k % 3 === 0 ? 0.07 : 0), -0.52 + k * 0.155 + (q() - 0.5) * 0.06], [q() * 6, q() * 6, q() * 6], () => G.boite([0, 0, 0], [r, r * 0.8, r * 0.9], r * 0.35, [0.7, 0.75])); } }

  // ── le tapis de charbon, en hauteur, porté par une potence
  const LC = 5; G.sur(P('tapisC')).en(M.tapis).boite([FINC[0] - LC / 2, FINC[1] - 0.028, -0.02], [LC / 2, 0.028, 0.24], 0.006);
  for (const s of [-1, 1]) { F.sur(0).en(M.nuit).boite([FINC[0] - LC / 2, FINC[1] - 0.04, -0.02 + s * 0.28], [LC / 2, 0.11, 0.025], 0.012); F.en(M.poli).boite([FINC[0] - LC / 2, FINC[1] + 0.075, -0.02 + s * 0.28], [LC / 2, 0.01, 0.03], 0.005); F.en(M.acier).boite([-7.35, FINC[1] / 2 - 0.08, -0.02 + s * 0.24], [0.06, FINC[1] / 2 - 0.08, 0.04], 0.012); }
  F.en(M.acier).cyl([FINC[0], FINC[1] - 0.05, -0.02], 0.05, 0.25, { axe: 'z' }).boite([-7.35, 1.6, -0.02], [0.03, 0.04, 0.24], 0.01);
  const visC = Math.ceil(2.6 / PASM) + NM + 1, blocs = Array.from({ length: NM }, () => ({ z: (R() - 0.5) * 0.28, r: 0.055 + 0.035 * R(), a: R() * 6 }));
  for (let i = 0; i < visC; i++) { const b = blocs[i % NM], q = hasard(300 + (i % NM) * 17); G.sur(P('bloc' + i)).marque(60 + (i % NM)).en(M.charbon); for (let k = 0; k < 3; k++) G.dans([(q() - 0.5) * 0.12, (q() - 0.5) * 0.03, (q() - 0.5) * 0.12], [q() * 6, q() * 6, q() * 6], () => G.boite([0, 0, 0], [b.r * (0.6 + 0.4 * q()), b.r * 0.7, b.r * 0.8], b.r * 0.3, [0.7, 0.7])); }

  // ── les pompes : vilebrequin, trois bielles, trois plongeurs, volant
  F.sur(0).dans([PX, 0, PZ], () => {
    F.en(M.nuit).boite([0, 0.16, 0], [0.92, 0.16, 0.48], 0.035); F.en(M.danger).boite([0, 0.26, 0.484], [0.88, 0.024, 0.005], 0.003); F.en(M.canon).boite([0, 0.44, 0], [0.70, 0.13, 0.27], 0.03);
    for (const k of [-1, 0, 1]) { F.en(M.acier).cyl([k * 0.42, 0.62, 0], 0.14, 0.09).couronne([k * 0.42, 0.71, 0], 0.115, 8, 0.012); F.en(M.laiton).cyl([k * 0.42, 0.745, 0], 0.085, 0.035); }
    for (const x of [-0.72, 0.72]) { F.en(M.ambre).boite([x, 0.9, 0], [0.055, 0.62, 0.15], 0.02, [1, 0.8]); F.en(M.acier).cyl([x, YV, 0], 0.13, 0.075, { axe: 'x' }).couronne([x + 0.075, YV, 0], 0.1, 6, 0.012, 'x', 1); }
    F.en(M.ambre).boite([0, 0.98, -0.2], [0.70, 0.035, 0.03], 0.012); // guide des crosses
    F.en(M.acier).tuyau([[-0.55, 0.4, 0.27], [-0.55, 0.4, 0.40], [-1.22, 0.4, 0.40], [-1.22, 0.4, -1.35], [-1.22, 3.1, -1.35], [-1.3, 3.1, -1.25]], 0.075, { coude: 0.18 });
    F.en(M.poli).cyl([-0.9, 0.4, 0.40], 0.11, 0.03, { axe: 'x' });
  });
  G.sur(P('vilo')).en(M.poli).cyl([0, 0, 0], 0.05, 0.86, { axe: 'x' }); for (const k of [-1, 0, 1]) { const a = (k + 1) * (TAU / 3); G.dans([k * 0.42, 0, 0], [a, 0, 0], () => { for (const s of [-1, 1]) G.en(M.canon).dans([s * 0.075, RM / 2 - 0.04, 0], () => G.boite([0, 0, 0], [0.026, 0.19, 0.08], 0.02)); G.en(M.poli).cyl([0, RM, 0], 0.048, 0.05, { axe: 'x' }); }); }
  G.dans([0.96, 0, 0], () => { G.en(M.canon).bague([0, 0, 0], 0.52, 0.42, 0.07, { axe: 'x', seg: 56 }).cyl([0, 0, 0], 0.11, 0.09, { axe: 'x' }); G.en(M.ambre); for (let k = 0; k < 5; k++) G.dans([0, 0, 0], [(k / 5) * TAU, 0, 0], () => G.boite([0, 0.26, 0], [0.03, 0.18, 0.04], 0.012)); });
  for (const k of [0, 1, 2]) { G.sur(P('bielle' + k)).en(M.acier).cyl([0, 0, 0], 0.085, 0.045, { axe: 'x' }).boite([0, -LB / 2, 0], [0.03, LB / 2 - 0.07, 0.045], 0.014).cyl([0, -LB, 0], 0.06, 0.05, { axe: 'x' }); G.sur(P('piston' + k)).en(M.canon).boite([0, 0, -0.04], [0.085, 0.07, 0.13], 0.02).en(M.poli).cyl([0, -0.28, 0], 0.062, 0.24); }

  // ── l'eau : un réservoir de verre qui nourrit les pompes ; la vapeur refroidie sous la turbine y retombe en filet
  F.sur(0).dans([XR, 0, ZR], () => { F.en(M.nuit).cyl([0, 0.07, 0], 0.60, 0.07, { seg: 8 }); for (let k = 0; k < 4; k++) F.dans([0, 0, 0], [0, Math.PI / 4 + (k * Math.PI) / 2, 0], () => F.en(M.ambre).boite([0.535, 1.02, 0], [0.028, 0.94, 0.04], 0.01)); F.en(M.nuit).bague([0, YR, 0], 0.57, RE + 0.003, 0.03).bague([0, YR + 0.62, 0], 0.57, RE + 0.003, 0.018); F.en(M.poli).bague([0, YR + HR, 0], 0.57, RE - 0.02, 0.028); F.en(M.acier).cyl([0, 0.28, 0], 0.10, 0.16).couronne([0, YR + HR + 0.02, 0], 0.52, 12, 0.012); });
  F.en(M.cuivre).tuyau([[XR, 0.24, ZR], [XR, 0.24, -0.30], [PX - 0.3, 0.24, -0.30], [PX - 0.3, 0.42, 0]], 0.075, { coude: 0.14, seg: 16 }); F.en(M.cuivre).tuyau([[0.2, 0.42, -1.05], [-0.62, 0.42, -1.05], [-0.62, 2.30, -1.05], [XR + 0.16, 2.30, ZR - 0.08], [XR + 0.16, 2.08, ZR - 0.08]], 0.065, { coude: 0.16, seg: 16 }); F.en(M.laiton).bague([XR + 0.16, 2.09, ZR - 0.08], 0.088, 0.05, 0.03);
  { const v = []; for (let i = 0; i <= 10; i++) { const a = (i / 10) * (Math.PI / 2); v.push([RE * Math.sin(a), -RE * Math.cos(a)]); } G.sur(P('eau')).en(M.cornue).tour([0, 0, 0], [...v, [RE, HR], [RE - 0.03, HR], [RE - 0.03, 0.4]], { seg: 48, ch: 0 }); G.sur(P('surfeau')).en(M.cornue).tour([0, 0, 0], [[RE - 0.029, 0], [0, 0]], { seg: 48, ch: 0 }); G.sur(P('retour')).en(M.filet).cyl([0, 0.5, 0], 0.040, 0.5, { ch: 0, seg: 14 }); }

  // ── la vapeur : du ballon à la turbine
  F.sur(0).en(M.blindage).tuyau([[BX + 2.0, 3.1, ZB], [-0.9, 3.1, ZB], [X0 - 0.22, 3.1, ZB], [X0 - 0.22, 3.1, 0], [X0 - 0.22, 2.1, 0]], 0.165, { coude: 0.32, seg: 24 });
  for (const x of [-2.4, -1.5, -0.6]) F.en(M.acier).cyl([x, 3.1, ZB], 0.2, 0.035, { axe: 'x' }).couronne([x + 0.035, 3.1, ZB], 0.183, 10, 0.011, 'x', 1); F.en(M.acier).cyl([X0 - 0.22, 2.5, 0], 0.21, 0.04);
  F.en(M.nuit).boite([-1.05, 1.42, -0.95], [0.07, 1.42, 0.07], 0.02).boite([-1.05, 2.88, ZB], [0.13, 0.05, 0.13], 0.012); F.en(M.rouge).boite([-1.05, 2.2, -0.875], [0.02, 0.02, 0.006], 0.004);

  // ── le groupe turbo-alternateur sur sa table
  F.en(M.blindage).boite([3.75, 0.27, 0], [3.95, 0.27, 1.12], 0.04); F.en(M.acier).boite([3.75, 0.56, 0], [3.9, 0.025, 1.07], 0.012); for (let x = 0.4; x < 7.6; x += 0.8) { F.en(M.canon).boite([x - 0.4, 0.27, 1.124], [0.014, 0.23, 0.006], 0.003); } F.en(M.danger).boite([3.75, 0.485, 1.126], [3.9, 0.026, 0.005], 0.003); for (const x of [0.8, 3.2, 5.6]) F.en(M.ouies).boite([x, 0.24, 1.126], [0.3, 0.12, 0.008], 0.004);
  const e0 = rayon(X0) + 0.07, e1 = rayon(X1) + 0.07, p = Math.atan2(e1 - e0, X1 - X0 + 0.2), xm = (X0 + X1) / 2;
  const D0 = Math.PI / 2 + 0.12, coque = { axe: 'x', de: D0, a: 2 * Math.PI - D0, seg: 56 }; // carter épais, ouvert d'un quart vers nous
  F.en(M.blindage).tour([0, YA, 0], [[e1, X1 + 0.12], [e0, X0 - 0.12], [e0 + 0.09, X0 - 0.12], [e1 + 0.09, X1 + 0.12], [e1, X1 + 0.12]], { ...coque, ch: 0 });
  { const lev = (x, r) => [x, YA + (r + 0.045) * Math.sin(D0), (r + 0.045) * Math.cos(D0)], a = lev(X0 - 0.12, e0), b = lev(X1 + 0.12, e1), X = v3.nrm(v3.sub(b, a)), Z = v3.nrm([0, -Math.cos(D0), Math.sin(D0)]), l = v3.len(v3.sub(b, a)) / 2; F.dans(mat.base(X, v3.cross(Z, X), Z, v3.mul(v3.add(a, b), 0.5)), () => { F.en(M.acier).boite([0, 0.03, 0], [l, 0.085, 0.05], 0.015); for (let i = -8; i <= 8; i++) F.vis([i * 0.21, 0.03, 0.05], 0.022, 'z'); }); }
  for (const s of [1]) F.dans([xm, YA, s * ((e0 + e1) / 2 + 0.1)], [0, s * -p, 0], () => { F.en(M.acier).boite([0, -0.03, 0], [(X1 - X0) / 2 + 0.16, 0.045, 0.1], 0.015); for (let i = -8; i <= 8; i++) F.vis([i * 0.21, 0.018, 0], 0.024); });
  for (const [x, r] of [[X0 - 0.10, e0], [X1 + 0.10, e1]]) F.en(M.blindage).tour([x, YA, 0], [[0.2, 0.03], [0.2, -0.03], [r + 0.06, -0.03], [r + 0.06, 0.03], [0.2, 0.03]], { ...coque, ch: 0.008 }); // flasques
  for (const x of [X0 + 0.02, xm - 0.36, xm + 0.86, X1 + 0.02]) { const r = rayon(x) + 0.09; F.en(x < X0 + 0.1 || x > X1 ? M.ambre : M.acier).tour([x, YA, 0], [[r, 0.06], [r, -0.06], [r + 0.085, -0.06], [r + 0.085, 0.06], [r, 0.06]], { ...coque, ch: 0.012 }); }
  for (const x of [X0 - 0.30, X1 + 0.32, 7.62]) { F.en(M.canon).boite([x, 1.05, 0], [0.11, 0.5, 0.36], 0.03, [1, 0.7]); F.en(M.acier).cyl([x, YA, 0], 0.27, 0.13, { axe: 'x' }).couronne([x + 0.13, YA, 0], 0.21, 8, 0.016, 'x', 1); } F.en(M.laiton).cyl([X0 - 0.45, YA, 0], 0.13, 0.05, { axe: 'x' });
  G.sur(P('rotor')).en(M.poli).cyl([3.5, 0, 0], 0.125, 4.0, { axe: 'x' });
  for (let e = 0; e < NE; e++) { const x = X0 + 0.2 + (e * (X1 - X0 - 0.4)) / (NE - 1), r = rayon(x) - 0.02, m = 0.36 * r + 0.06; G.en(M.canon).cyl([x, 0, 0], m, 0.085, { axe: 'x' }).en(M.laiton).bague([x, 0, 0], m + 0.02, m - 0.03, 0.05, { axe: 'x' }).en(M.acier).bague([x, 0, 0], r + 0.012, r - 0.012, 0.028, { axe: 'x', seg: 56, ch: 0.004 });
    for (let k = 0; k < NP; k++) G.dans([x, 0, 0], [((k + (e % 2) * 0.5) / NP) * TAU, 0, 0], () => G.en(M.poli).dans([0, (m + r) / 2, 0], [0, 0.72, 0], () => G.boite([0, 0, 0], [0.095, (r - m) / 2, 0.011], 0.005, [1.2, 1]))); }
  // rotor de l'alternateur : quatre pôles, liserés froids
  G.en(M.canon).cyl([XA, 0, 0], 0.5, 1.05, { axe: 'x', seg: 48 }); for (let k = 0; k < 4; k++) G.dans([XA, 0, 0], [(k / 4) * TAU, 0, 0], () => { G.en(M.usine).boite([0, 0.55, 0], [1.0, 0.09, 0.2], 0.03); G.en(M.cyan).boite([0, 0.644, 0], [0.86, 0.006, 0.02], 0.003); });
  // stator : berceau, cerces, barres de cuivre laissées à nu
  F.sur(0).en(M.nuit).tour([XA, YA, 0], [[1.0, 1.12], [1.0, -1.12], [1.13, -1.12], [1.13, 1.12], [1.0, 1.12]], { axe: 'x', de: Math.PI, a: Math.PI, seg: 40, ch: 0 });
  for (const x of [-1.05, -0.35, 0.35, 1.05]) F.en(x * x > 1 ? M.ambre : M.acier).bague([XA + x, YA, 0], 1.16, 0.98, 0.055, { axe: 'x', seg: 64 });
  for (let k = 0; k < 13; k++) { const a = (k / 12) * Math.PI; F.dans([XA, YA + 0.9 * Math.sin(a), 0.9 * Math.cos(a)], [-a + Math.PI / 2, 0, 0], () => F.en(M.bobine).boite([0, 0, 0], [1.12, 0.055, 0.062], 0.02)); }
  for (const s of [-1, 1]) F.en(M.cuivre).tour([XA + s * 1.18, YA, 0], Array.from({ length: 13 }, (_, i) => { const a = -Math.PI + (i / 12) * TAU; return [0.86 + 0.1 * Math.cos(a), 0.1 * Math.sin(a)]; }), { axe: 'x', ch: 0, seg: 56 });
  for (let k = 0; k < 6; k++) { const a = ((k + 0.5) / 6) * Math.PI * 0.84 + 0.25; G.sur(P('onde' + k)).en(M.cyan).dans([XA, YA + 0.95 * Math.sin(a), 0.95 * Math.cos(a)], [-a + Math.PI / 2, 0, 0], () => G.boite([0, 0, 0], [1.0, 0.012, 0.014], 0.004)); }
  // départ du courant : trois traversées de céramique sur leur potence
  const TR = [5.25, 6.05, 6.85], ZT = -1.62; F.sur(0).en(M.nuit).boite([XA, 2.16, ZT], [1.25, 0.06, 0.18], 0.02); for (const x of [4.95, 7.15]) F.boite([x, 1.06, ZT], [0.07, 1.06, 0.07], 0.02);
  for (const x of TR) { F.en(M.ceram).tour([x, 2.22, ZT], [[0, 0], [0.10, 0], ...Array.from({ length: 5 }, (_, i) => [[0.16, 0.05 + i * 0.13], [0.075, 0.11 + i * 0.13]]).flat(), [0.06, 0.72], [0, 0.72]], { ch: 0.008, seg: 28 }); F.en(M.cuivre).cyl([x, 2.98, ZT], 0.055, 0.06).cyl([x, YT, ZT], 0.085, 0.022); F.en(M.cuivre).boite([x, 1.95, -1.32], [0.035, 0.02, 0.38], 0.008).boite([x, 1.74, -1.0], [0.035, 0.22, 0.02], 0.008); F.en(M.cuivre).tuyau([[x, YT, ZT], [x, 3.35, ZT - 0.2], [x, 3.35, -2.8]], 0.035, { coude: 0.12 }); }

  const sol = peindreSol({ rect: [-10, -2.9, 20, 7.2], zones: [[PX - 1.05, PZ - 0.62, 2.2, 1.24]], caniveaux: [[-7.6, 1.55, 6.0, 0.22], [0.2, 1.75, 7.6, 0.22]], traces: [[-7, 2.4, 6, 2.6, 0.16]] });
  const FEU = [1, 0.34, 0.08], FROID = [0.35, 0.72, 1], onde = (s, k, d = 0) => Math.sin((TAU * k * s) / T + d), VM = (PASM * NM) / T;
  const chaud = (x) => 0.08 + 0.66 * ph(x, -LG + 0.1, -LG + 0.9) - 0.38 * ph(x, 0.55, LG);
  const ARCS = [[0.8, 0], [1.05, 0], [3.7, 1], [3.86, 1], [4.1, 0], [6.5, 1], [6.62, 1]];

  function pose(s, E) {
    const c = s / T, bat = 0.85 + 0.09 * onde(s, 7) * onde(s, 17) + 0.06 * onde(s, 29, 1);
    E.met(P('grille'), mat.pos(0, 0, 0), [0, 1.8 * c, 0.7]).met(P('tapisC'), mat.pos(0, 0, 0), [0, PASM * NM * c, 0.24]);
    for (let i = 0; i < colonnes; i++) { const x = -LG + 0.1 + (i - NC + NC * c) * PASC; if (x > -LG && x < LG - 0.05) E.met(P('lit' + i), mat.pos(BX + x, YG, 0), [cl(chaud(x) + 0.05 * onde(s, 9, i % NC))]); }
    for (let i = 0; i < visC; i++) { const b = blocs[i % NM], d = (i - NM * c) * PASM, z = -0.02 + b.z; if (d >= 0) E.met(P('bloc' + i), mat.mul(mat.pos(FINC[0] - d, FINC[1] + b.r * 0.5, z), mat.ry(b.a))); else { const t = -d / VM, y = FINC[1] + b.r * 0.5 - 4.9 * t * t; if (y > 2.86) E.met(P('bloc' + i), mat.mul(mat.mul(mat.pos(FINC[0] + VM * t + 0.02, y, z), mat.rz(-3 * t)), mat.ry(b.a))); } }
    // pompes : bielle et manivelle
    const th = TAU * 6 * c; E.met(P('vilo'), mat.mul(mat.pos(PX, YV, PZ), mat.rx(th))); for (let k = 0; k < 3; k++) { const a = th + k * (TAU / 3), y = RM * Math.cos(a), z = RM * Math.sin(a), f = Math.asin(z / LB), x = PX + (k - 1) * 0.42; E.met(P('bielle' + k), mat.mul(mat.pos(x, YV + y, PZ + z), mat.rx(f))).met(P('piston' + k), mat.pos(x, YV + y - LB * Math.cos(f), PZ)); }
    // le réservoir : le niveau respire au rythme des pompes, le condensat y retombe
    { const n = 0.72 + 0.012 * onde(s, 6), ys = YR + n; E.met(P('eau'), mat.pos(XR, YR, ZR), [0.50, TAU * 2 * c, n, 99]).met(P('surfeau'), mat.pos(XR, ys, ZR), [0.50, TAU * 2 * c, 0.01, 99]).met(P('retour'), mat.mul(mat.pos(XR + 0.16, ys - 0.01, ZR - 0.08), mat.ech(1, 2.07 - ys, 1)), [0.70, 0, 9, 99]); }
    // l'arbre tourne d'un seul bloc ; il tremble à peine
    E.met(P('rotor'), mat.mul(mat.pos(0, YA + 0.003 * onde(s, 40), 0), mat.rx(TAU * 7 * c)));
    for (let k = 0; k < 6; k++) E.met(P('onde' + k), mat.pos(0, 0, 0), [0.25 + 1.5 * Math.max(0, Math.sin(TAU * 7 * c * 2 - (k / 6) * Math.PI * 2)) ** 3]);
    E.lampe([BX - 0.5, 1.25, 0.25], 2.2, FEU, 5.0 * bat); E.lampe([BX + 0.6, 1.25, 0.25], 2.2, FEU, 4.2 * bat); E.lampe([BX, 1.15, 1.55], 4.4, FEU, 3.2 * bat); E.lampe([XA, 2.95, 0.3], 2.8, FROID, 1.2, 0); E.lampe([2.4, 3.0, 0.9], 3.2, [0.8, 0.9, 1], 2.0, 0); E.lampe([2.9, YA + 0.75, 0.55], 1.9, FROID, 1.6, 0.4);
    for (let i = 0; i < 26; i++) { const z = 0.48 - 0.26 * (i % 4), u = (i + 0.5) / 26, x = mix(-1.25, 1.3, u), g = Math.sin(Math.PI * cl(u * 0.92 + 0.08)) ** 0.7, h = (0.50 + 0.34 * ((i * 7) % 5) / 4) * g * (0.86 + 0.14 * onde(s, 5 + (i % 4), i * 1.7)); E.trait([BX + x, YG + 0.02, z], [BX + x + 0.10, YG + 0.02 + h, z - 0.02], 0.20 + 0.05 * (i % 3), [1, 1, 1], 1.9 * g * bat, 4); }
    E.chaleur([BX, 1.9, 0.9], 1.3, 0.9 * bat); E.chaleur([X0 + 0.4, 2.7, 0], 0.7, 0.5);
    for (const [t0, k] of ARCS) { const u = (s - t0) / 0.13; if (u < 0 || u > 1) continue; const q = hasard(Math.floor(u * 4) * 91 + Math.round(t0 * 100) + 7), a = [TR[k], YT + 0.03, ZT], b = [TR[k + 1], YT + 0.03, ZT]; let av = a; for (let i = 1; i <= 7; i++) { const v = i / 7, n = i === 7 ? b : [mix(a[0], b[0], v), a[1] + Math.sin(v * Math.PI) * 0.12 + (q() - 0.5) * 0.12, ZT + (q() - 0.5) * 0.08]; E.trait(av, n, 0.011, FROID, 7 * (1 - u * 0.6)); av = n; } E.lampe([(a[0] + b[0]) / 2, YT + 0.15, ZT + 0.3], 3.2, FROID, 6 * (1 - u)); }
  }
  const appui = (x, z) => (x > -0.2 && x < 7.7 && Math.abs(z) < 1.07 ? 0.585 : 0);
  return {
    T, cible: [0.45, 1.86, -0.05], ech: 0.0121, fixe: F.fini(), mobile: G.fini(), sol, neon: [2.344, -2.8], cle: { dir: [-0.42, 0.86, 0.46], col: [3.0, 3.15, 3.4] }, boite: [-9.4, 10.2, 4.3, -3.4, 3.4], teinte: [0.020, 0.030, 0.044], expo: 1.0,
    flaques: new Float32Array([BX, 0.8, 3.0, 0.6, PX, 0.6, 2.2, 0.95, 2.4, 0.2, 2.8, 1.0, 6.0, 0.2, 2.6, 0.95, -7.6, 0.2, 2.2, 0.5, 0.13, 0, 0, 0]),
    etincelles: etincelles(T, [{ t0: 0, t1: T, n: 260, vie: 1.1, taille: 0.8, force: 0.9, trainee: 0.03, o: (t, r) => [BX + (r() - 0.5) * 2.2, YG + 0.15, 0.6], v: (t, r) => [(r() - 0.5) * 0.9, 1.2 + 1.6 * r(), 0.5 + 0.9 * r()] }], appui),
    fumees: fumees(T, [...[-0.2, 0.5].map((x, i) => ({ t0: 1 + i * 3.6, t1: 2.2 + i * 3.6, n: 34, o: () => [BX + x, 3.84, ZB], v: (t, r) => [(r() - 0.3) * 0.5, 1.9 + 0.6 * r(), 0.2 * r()], vie: 1.8, r0: 0.05, r1: 0.5, monte: 0.25, frein: 2.2, col: [0.60, 0.68, 0.78], a: 0.2 })),
      { t0: 0, t1: T, n: 60, o: (t, r) => [X0 + 0.15 + 2.8 * r() ** 2, YA + 0.75, (r() - 0.5) * 0.7], v: (t, r) => [0.5, 0.5, 0.1 * r()], vie: 1.5, r0: 0.07, r1: 0.38, monte: 0.35, frein: 1.8, col: [0.58, 0.68, 0.80], a: 0.10 }]), pose,
  };
}
