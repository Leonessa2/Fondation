// Entrepôt : le grand coffre. Des centaines de bacs empilés dans une grille d'acier, et quatre navettes qui roulent dessus : deux prennent
// ce qui arrive à gauche et le descendent dans un puits, deux remontent ce qui est commandé et le posent sur le départ, à droite.
// Six bacs par cycle de 36 s ; chacun reste un moment au fond de son puits. Trajets trouvés par outils/navettes.mjs, sans collision.
import { Forge, mat } from './forge.js';
import { convoyeur, mur, peindreSol, pupitre } from './hall.js';
import { cles, fumees, hasard, ph, souple } from './gestes.js';
import { coulee } from './embleme.js';
import { M } from './matieres.js';

const T = 36, H = 6, TAU = 2 * Math.PI, P = 1.8; // un temps de six secondes, deux chevrons de tapis par temps
const PX = 0.9, PZ = 0.8, X0 = -10.1, NC = 23, XC = (k) => X0 + PX * k, ZC = (r) => 0.34 - PZ * r; // rangée 0 : au-dessus des tapis
const YD = 1.60, YT = 0.60, PAS = 0.46, YE = (e) => 0.12 + PAS * e, KI = 8, KO = 16, XI = XC(KI), XO = XC(KO), HW = 0.34, ZF = ZC(1) + PZ / 2;
// les puits des six bacs [colonne, rangée, étage], l'ordre dans lequel ils repartent, et les trajets [seconde, colonne, rangée, descente]
const PUITS = [[14,2,2],[12,1,1],[12,3,1],[11,1,0],[13,2,2],[11,3,2]], ORDRE = [2,4,0,5,1,3];
const ARRIVE = [[[1.5,8,0,0],[2.67,8,0,1.028],[2.87,8,0,1.028],[4.04,8,0,0],[5.04,8,2,0],[7.44,14,2,0],[8.26,14,2,0.59],[8.46,14,2,0.59],[9.28,14,2,0],[11.01,10,2,0],[11.44,10,2,0],[12.51,8,2,0],[13.5,8,0,0]],
  [[7.5,8,0,0],[8.67,8,0,1.028],[8.87,8,0,1.028],[10.04,8,0,0],[10.74,8,1,0],[12.47,12,1,0],[13.66,12,1,1.05],[13.86,12,1,1.05],[15.05,12,1,0],[16.05,12,3,0],[17.78,8,3,0],[18.21,8,3,0],[19.5,8,0,0]],
  [[13.5,8,0,0],[14.67,8,0,1.028],[14.87,8,0,1.028],[16.04,8,0,0],[17.04,8,2,0],[18.77,12,2,0],[19.47,12,3,0],[20.66,12,3,1.05],[20.86,12,3,1.05],[22.05,12,3,0],[23.04,12,1,0],[24.77,8,1,0],[24.8,8,1,0],[25.5,8,0,0]],
  [[19.5,8,0,0],[20.67,8,0,1.028],[20.87,8,0,1.028],[22.04,8,0,0],[23.33,8,3,0],[24.73,11,3,0],[25.73,11,1,0],[27.28,11,1,1.51],[27.48,11,1,1.51],[29.04,11,1,0],[30.44,8,1,0],[30.8,8,1,0],[31.5,8,0,0]],
  [[25.5,8,0,0],[26.67,8,0,1.028],[26.87,8,0,1.028],[28.04,8,0,0],[29.04,8,2,0],[31.1,13,2,0],[31.93,13,2,0.59],[32.13,13,2,0.59],[32.95,13,2,0],[35.35,7,2,0],[35.77,7,2,0],[36.51,8,2,0],[37.5,8,0,0]],
  [[31.5,8,0,0],[32.67,8,0,1.028],[32.87,8,0,1.028],[34.04,8,0,0],[34.74,8,1,0],[36.14,11,1,0],[37.13,11,3,0],[37.96,11,3,0.59],[38.16,11,3,0.59],[38.98,11,3,0],[40.71,7,3,0],[41.48,7,3,0],[42.21,8,3,0],[43.5,8,0,0]]];
const REPART = [[[4,16,0,0],[5.17,16,0,1.028],[5.37,16,0,1.028],[6.54,16,0,0],[7.83,16,3,0],[9.57,12,3,0],[10.76,12,3,1.05],[10.96,12,3,1.05],[12.15,12,3,0],[12.84,12,2,0],[13.91,14,2,0],[13.94,14,2,0],[15.01,16,2,0],[16,16,0,0]],
  [[10,16,0,0],[11.17,16,0,1.028],[11.37,16,0,1.028],[12.54,16,0,0],[13.24,16,1,0],[14.64,13,1,0],[15.34,13,2,0],[16.16,13,2,0.59],[16.36,13,2,0.59],[17.18,13,2,0],[17.88,13,3,0],[18.94,15,3,0],[19.98,15,3,0],[20.71,16,3,0],[22,16,0,0]],
  [[16,16,0,0],[17.17,16,0,1.028],[17.37,16,0,1.028],[18.54,16,0,0],[19.54,16,2,0],[20.6,14,2,0],[21.43,14,2,0.59],[21.63,14,2,0.59],[22.45,14,2,0],[23.14,14,1,0],[24.54,17,1,0],[26.57,17,1,0],[27.3,16,1,0],[28,16,0,0]],
  [[22,16,0,0],[23.17,16,0,1.028],[23.37,16,0,1.028],[24.54,16,0,0],[25.54,16,2,0],[27.6,11,2,0],[28.3,11,3,0],[29.12,11,3,0.59],[29.32,11,3,0.59],[30.14,11,3,0],[31.54,14,3,0],[31.64,14,3,0],[32.71,16,3,0],[34,16,0,0]],
  [[28,16,0,0],[29.17,16,0,1.028],[29.37,16,0,1.028],[30.54,16,0,0],[31.24,16,1,0],[32.97,12,1,0],[34.16,12,1,1.05],[34.36,12,1,1.05],[35.55,12,1,0],[36.25,12,2,0],[37.32,14,2,0],[37.94,14,2,0],[39.01,16,2,0],[40,16,0,0]],
  [[34,16,0,0],[35.17,16,0,1.028],[35.37,16,0,1.028],[36.54,16,0,0],[37.24,16,1,0],[39.31,11,1,0],[40.87,11,1,1.51],[41.07,11,1,1.51],[42.62,11,1,0],[44.02,14,1,0],[44.24,14,1,0],[45.3,16,1,0],[46,16,0,0]]];

/** Un bac ouvert, fond à zéro, et ce qu'il contient ; `plein` : on ne dessine le contenu que s'il se voit. */
function bac(G, t, plein = true, teinte = 0) {
  const w = 0.35, d = 0.28, h = 0.40, m = [M.nuit, M.blindage, M.canon][teinte];
  G.en(m).pave([0, 0.02, 0], [w, 0.02, d], 0.008); for (const s of [-1, 1]) G.pave([s * (w - 0.014), h / 2, 0], [0.014, h / 2, d], 0.006).pave([0, h / 2, s * (d - 0.014)], [w, h / 2, 0.014], 0.006);
  G.en(M.acier); for (const s of [-1, 1]) G.pave([s * (w - 0.008), h - 0.02, 0], [0.022, 0.018, d + 0.008], 0.006).pave([0, h - 0.02, s * (d - 0.008)], [w, 0.018, 0.022], 0.006);
  G.en(M.canon).pave([0, 0.24, d + 0.004], [0.13, 0.045, 0.006], 0.004); G.en(M.poli).pave([0, 0.255, d + 0.014], [0.09, 0.009, 0.008], 0.003); G.en([M.ambre, M.clair, M.cuivre][t % 3]).pave([-0.25, 0.24, d + 0.003], [0.05, 0.035, 0.005], 0.003);
  if (!plein) return; const q = hasard(50 + t * 17 + teinte);
  if (t < 3) { G.en([M.minerai, M.malachite, M.gangue][t]); for (let k = 0; k < 15; k++) { const r = 0.065 + 0.045 * q(); G.dans([((k % 5) - 2) * 0.128 + 0.03 * (q() - 0.5), 0.27 + 0.07 * q(), (((k / 5) | 0) - 1) * 0.165], [q() * 6, q() * 6, q() * 6], () => G.boite([0, 0, 0], [r, r * 0.8, r * 0.9], r * 0.35)); } G.boite([0, 0.20, 0], [w - 0.03, 0.05, d - 0.03], 0.01); }
  else if (t < 5) { G.en(t === 3 ? M.fonte : M.cuivre); for (let e = 0; e < 2; e++) for (let k = 0; k < 3; k++) if (e) G.boite([(k - 1) * 0.215, 0.32, 0], [0.095, 0.05, 0.23], 0.016, [0.82, 0.95]); else G.boite([0, 0.215, (k - 1) * 0.17], [0.30, 0.05, 0.075], 0.014, [0.95, 0.82]); }
  else if (t === 5) for (const x of [-0.165, 0.165]) { G.en(M.bobine).cyl([x, 0.24, 0], 0.13, 0.19, { axe: 'z', seg: 28 }); G.en(M.canon); for (const z of [-0.205, 0.205]) G.cyl([x, 0.24, z], 0.15, 0.014, { axe: 'z', seg: 28 }); }
  else if (t === 6) for (let k = 0; k < 6; k++) { const x = ((k % 3) - 1) * 0.215, z = (((k / 3) | 0) - 0.5) * 0.25; G.en(k % 4 ? M.clair : M.ambre).cyl([x, 0.21, z], 0.095, 0.17, { seg: 24 }); G.en(M.acier).cyl([x, 0.385, z], 0.078, 0.006, { seg: 24 }).cyl([x + 0.03, 0.395, z], 0.018, 0.012, { seg: 10 }); }
  else if (t === 7) for (let k = 0; k < 5; k++) { G.en(M.nuit).boite([(k - 2) * 0.125, 0.23, 0], [0.018, 0.14, 0.23], 0.005); G.en(M.cyan).boite([(k - 2) * 0.125, 0.373, 0.10], [0.007, 0.004, 0.05], 0.002); G.en(M.cuivre).boite([(k - 2) * 0.125, 0.372, -0.09], [0.012, 0.004, 0.08], 0.002); }
  else { G.en(M.blindage).boite([0, 0.385, 0], [w - 0.03, 0.02, d - 0.03], 0.01); G.en(M.canon).boite([0, 0.408, 0], [0.20, 0.008, 0.14], 0.005); G.en(M.ambre); for (const s of [-1, 1]) G.boite([s * 0.27, 0.412, 0], [0.018, 0.014, 0.12], 0.006); }
}

export function entrepot() {
  const F = new Forge(), G = new Forge(); let np = 1; const noms = {}, N = (n) => (noms[n] ??= np++);
  mur(F, -2.9, { neonY: 2.35, graine: 21, travees: 'cadecabdce' });

  // ── la grille : poteaux, ceintures, rails croisés sur le dessus
  const ZB = ZC(3) - PZ / 2, x0 = XC(0) - PX / 2, x1 = XC(NC - 1) + PX / 2, xm = (x0 + x1) / 2, xl = (x1 - x0) / 2, zm = (ZF + ZB) / 2, zl = (ZF - ZB) / 2;
  F.sur(0).en(M.noir).boite([xm, 0.03, zm], [xl, 0.03, zl], 0.004);
  for (let k = 0; k <= NC; k++) { const x = XC(k) - PX / 2; for (let r = 0; r <= 3; r++) { const z = ZF - PZ * r - (r ? 0 : 0.03); F.en(M.nuit).boite([x, 0.76, z], [0.032, 0.76, 0.030], 0.008); if (!r) { F.en(M.acier).boite([x, 0.03, z], [0.075, 0.03, 0.06], 0.008); for (let y = 0.22; y < 1.45; y += 0.115) F.en(M.noir).boite([x, y, z + 0.031], [0.010, 0.020, 0.002], 0.001); } }
    F.en(M.acier).boite([x, YD - 0.045, zm], [0.046, 0.040, zl], 0.008); for (const s of [-1, 1]) F.en(M.poli).boite([x + s * 0.026, YD - 0.004, zm], [0.012, 0.012, zl], 0.004); }
  for (let r = 0; r <= 3; r++) { const z = ZF - PZ * r; F.en(M.acier).boite([xm, YD - 0.045, z], [xl, 0.040, 0.046], 0.008); for (const s of [-1, 1]) F.en(M.poli).boite([xm, YD - 0.004, z + s * 0.026], [xl, 0.012, 0.012], 0.004); }
  F.en(M.ambre).boite([xm, YD - 0.05, ZF + 0.056], [xl, 0.050, 0.012], 0.006); for (const y of [0.545, 1.005]) F.en(M.blindage).boite([xm, y, ZF + 0.004], [xl, 0.022, 0.012], 0.005);
  // les avancées de rail au-dessus des tapis : la navette sort de la grille pour prendre ou poser
  for (const [x, c] of [[XI, M.vert], [XO, M.cyan]]) { const zf = ZF + PZ; for (const s of [-1, 1]) { const u = x + s * PX / 2; F.en(M.acier).boite([u, YD - 0.045, ZF + PZ / 2 + 0.03], [0.046, 0.040, PZ / 2 + 0.03], 0.008); for (const q of [-1, 1]) F.en(M.poli).boite([u + q * 0.026, YD - 0.004, ZF + PZ / 2], [0.012, 0.012, PZ / 2 + 0.05], 0.004); F.en(M.nuit).boite([u, 0.76, zf + 0.02], [0.045, 0.76, 0.040], 0.012); F.en(M.acier).boite([u, 0.02, zf + 0.02], [0.11, 0.02, 0.09], 0.008); F.en(M.ambre).boite([u, YD + 0.045, zf + 0.055], [0.040, 0.075, 0.020], 0.010); F.en(M.neon).boite([u, 0.95, zf + 0.062], [0.008, 0.36, 0.004], 0.002); }
    F.en(M.acier).boite([x, YD - 0.045, zf], [PX / 2, 0.040, 0.046], 0.008); F.en(M.danger).boite([x, YD - 0.045, zf + 0.048], [PX / 2 - 0.05, 0.030, 0.004], 0.002); F.en(c).boite([x, YD - 0.095, zf + 0.02], [0.26, 0.008, 0.012], 0.003); }

  // ── les bacs qui ne bougent pas : trois étages, quelques puits à moitié vides
  const vide = new Map(PUITS.map(([k, r, e]) => [k + '.' + r, e])), q = hasard(4311); for (const [k, r, e] of [[5, 1, 2], [6, 3, 1], [3, 2, 1], [18, 2, 1], [19, 1, 2], [20, 3, 0], [9, 2, 1], [15, 1, 2], [10, 3, 2], [17, 3, 2]]) if (!vide.has(k + '.' + r)) vide.set(k + '.' + r, e);
  for (let k = 3; k < NC - 1; k++) for (let r = 1; r <= 3; r++) { const haut = vide.get(k + '.' + r) ?? 3; for (let e = 0; e < haut; e++) { const a = q(), o = q(), cache = e < haut - 1 && r > 1 && ![[k - 1, r], [k + 1, r], [k, r - 1]].some(([i, j]) => (vide.get(i + '.' + j) ?? 3) <= e + 1); if (cache) continue; const t = a < 0.13 ? 0 : a < 0.22 ? 1 : a < 0.30 ? 2 : a < 0.43 ? 3 : a < 0.53 ? 4 : a < 0.63 ? 5 : a < 0.74 ? 6 : a < 0.83 ? 7 : 8; F.sur(0).marque(1 + ((k * 7 + e * 31 + r * 13) % 90)).dans([XC(k), YE(e), ZC(r)], () => bac(F, t, e === haut - 1, (o * 2.4) | 0)); } }
  F.sur(0);

  // ── les navettes : un châssis qui enjambe sa case, une pince au bout de quatre rubans d'acier
  for (let n = 0; n < 4; n++) {
    G.sur(N('nav' + n)).marque(220 + n); const c = n % 2 ? M.clair : M.ambre;
    for (const s of [-1, 1]) {
      G.en(c).boite([s * 0.405, 0.40, 0], [0.026, 0.27, 0.36], 0.016); G.en(M.canon).boite([s * 0.433, 0.44, 0], [0.004, 0.13, 0.22], 0.003); G.en(M.nuit).boite([s * 0.405, 0.115, 0], [0.028, 0.045, 0.365], 0.010); G.en(M.neon).boite([s * 0.434, 0.25, 0], [0.003, 0.008, 0.26], 0.002);
      G.en(c).boite([0, 0.60, s * 0.345], [0.43, 0.085, 0.026], 0.014); G.en(M.nuit).boite([0, 0.115, s * 0.355], [0.43, 0.040, 0.020], 0.008); G.en(M.danger).boite([0, 0.118, s * 0.377], [0.30, 0.020, 0.003], 0.002);
      for (const u of [-1, 1]) { G.en(M.nuit).boite([s * 0.395, 0.36, u * 0.335], [0.034, 0.24, 0.034], 0.010); G.en(M.usine).cyl([s * 0.26, 0.062, u * 0.362], 0.060, 0.020, { axe: 'z', seg: 20 }).cyl([s * 0.412, 0.062, u * 0.20], 0.060, 0.020, { axe: 'x', seg: 20 }); }
    }
    G.en(M.nuit).boite([0, 0.665, 0], [0.405, 0.035, 0.335], 0.014); G.en(c).boite([-0.17, 0.725, 0], [0.19, 0.035, 0.25], 0.018); G.en(M.ouies).boite([0.19, 0.703, 0.09], [0.12, 0.006, 0.12], 0.003); G.en(M.canon).cyl([0.19, 0.715, -0.17], 0.085, 0.02).en(M.acier).cyl([0.19, 0.735, -0.17], 0.05, 0.008); if (n === 1) G.dans([-0.17, 0.7605, 0.0], [-Math.PI / 2, 0, 0], () => coulee(G, [0, 0, 0], 0.24, M.nuit)); else G.en(M.canon).boite([-0.17, 0.764, 0.07], [0.12, 0.006, 0.07], 0.004); G.en(M.cyan).boite([0.02, 0.60, 0.373], [0.10, 0.012, 0.003], 0.002);
    for (const s of [-1, 1]) G.en(M.canon).cyl([s * 0.285, 0.60, 0], 0.045, 0.29, { axe: 'z', seg: 18 }); // les tambours des rubans
    G.sur(N('gyro' + n)).en(M.orange).cyl([0.33, 0.735, 0.24], 0.030, 0.034, { ch: 0.010, seg: 18 });
    G.sur(N('ruban' + n)).en(M.usine); for (const s of [-1, 1]) for (const u of [-1, 1]) G.boite([s * 0.285, 0.5, u * 0.20], [0.003, 0.5, 0.022], 0.001);
    G.sur(N('pince' + n)).en(M.noir).boite([0, 0.030, 0], [0.33, 0.022, 0.26], 0.010); G.en(c).boite([0, 0.058, 0], [0.18, 0.014, 0.12], 0.008); G.en(M.neon).boite([0, 0.030, 0.261], [0.12, 0.008, 0.003], 0.002); for (const s of [-1, 1]) for (const u of [-1, 1]) { G.en(M.acier).boite([s * 0.285, 0.060, u * 0.20], [0.026, 0.020, 0.032], 0.006); G.en(M.ambre).boite([s * 0.338, -0.004, u * 0.18], [0.012, 0.034, 0.030], 0.005); }
  }

  // ── les tapis, le portique de lecture, et les six bacs
  convoyeur(F, G, N('arrivee'), { x0: -12, x1: XI + 0.62, z: ZC(0), y: YT, hw: HW, pieds: 2.7, pied0: 0.9, bout: [false, true] });
  convoyeur(F, G, N('depart'), { x0: XO - 0.62, x1: 12.4, z: ZC(0), y: YT, hw: HW, pieds: 2.7, pied0: 0.5, bout: [true, false] });
  for (const [x, s] of [[XI + 0.62, 1], [XO - 0.62, -1]]) { F.sur(0).en(M.ambre).boite([x + s * 0.03, YT + 0.045, ZC(0)], [0.022, 0.075, HW + 0.06], 0.010); F.en(s > 0 ? M.vert : M.cyan).boite([x + s * 0.054, YT + 0.05, ZC(0)], [0.003, 0.014, HW * 0.7], 0.002); }
  const XL = XI - 2.7; F.sur(0).dans([XL, 0, ZC(0)], () => { F.en(M.nuit).boite([0, 0.68, HW + 0.13], [0.07, 0.68, 0.035], 0.014).boite([0, 1.36, 0.02], [0.08, 0.050, HW + 0.12], 0.016); F.en(M.danger).boite([0, 1.36, HW + 0.142], [0.075, 0.045, 0.004], 0.002); F.en(M.acier).boite([0, 0.02, HW + 0.13], [0.13, 0.02, 0.08], 0.008); F.en(M.cyan).boite([0, 1.305, 0], [0.012, 0.006, HW * 0.8], 0.002); F.en(M.verre).boite([0, 1.02, HW + 0.168], [0.045, 0.10, 0.004], 0.002); F.en(M.vert).boite([0, 1.18, HW + 0.167], [0.018, 0.018, 0.004], 0.002); });
  const TYPES = [0, 5, 3, 7, 1, 6]; for (let m = 0; m < 6; m++) for (let j = 0; j < 5; j++) { G.sur(N(`c${m}.${j}`)).marque(200 + m); bac(G, TYPES[m], true, m % 2); }
  pupitre(F, 0.55, 1.45, -0.05);

  const sol = peindreSol({ rect: [-10, -2.9, 20, 7.2], zones: [[XI + 0.85, ZF + 0.10, XO - XI - 1.7, 0.55, true]], caniveaux: [[-9, 1.95, 18, 0.2]], traces: [[-7, 2.7, 9, 2.9, 0.16]] });
  const FROID = [0.8, 0.9, 1], CYAN = [0.22, 0.72, 1], onde = (s, k) => Math.sin((TAU * k * s) / T);

  // ── le ballet : pour chaque navette, ses trois tâches mises bout à bout
  const clef = (K) => K.map(([t, k, r, h]) => [t, [XC(k), ZC(r), h]]), LISTES = [[ARRIVE, 0], [ARRIVE, 1], [REPART, 0], [REPART, 1]].map(([L, d]) => [0, 2, 4].flatMap((n) => clef(L[n + d])));
  const boucle = (L, s) => { const t0 = L[0][0]; return cles(L, t0 + ((((s - t0) % T) + T) % T), souple); };
  const bas = (K, second) => { const i = K.map((k, j) => (k[3] > 0 && K[j + 1][3] === k[3] ? j : -1)).filter((j) => j >= 0)[second ? 1 : 0]; return [K[i][0] + 0.1, K[i + 1][0] - 0.1]; }; // l'instant où la pince se ferme, ou s'ouvre
  const saut = (a, d) => { const u = (a - d) / H, k = Math.floor(u); return k + souple((u - k) * H); }, avA = (s) => P * saut(s, 0.3), avD = avA;
  /** La vie d'un bac, en secondes depuis le début du temps où il arrive : tapis, navette, puits, navette, tapis. */
  const VIES = PUITS.map((c, m) => { const A = ARRIVE[m], n = ORDRE.indexOf(m), B = REPART[n], a0 = bas(A, 0)[0], a1 = bas(A, 1)[0]; let b0 = bas(B, 0)[0], b1 = bas(B, 1)[0]; // au départ, la tâche commence par la pose : on remet la prise avant
    const p = b1; let d = b0; while (d < p) d += T; let dec = 0; while (p + dec < a1) dec += T; return { a0, a1, b0: p + dec, b1: d + dec, B, c }; });
  function place(m, u) { // u : temps absolu de ce bac
    const v = VIES[m], y = (h) => YD + 0.03 - h;
    if (u < v.a0) return [XI + avA(u) - avA(v.a0), YT + 0.002, ZC(0)];
    if (u < v.a1) { const [x, z, h] = cles(clef(ARRIVE[m]), u, souple); return [x, y(h), z]; }
    if (u < v.b0) return [XC(v.c[0]), YE(v.c[2]), ZC(v.c[1])];
    if (u < v.b1) { const n = ORDRE.indexOf(m) % 2, [x, z, h] = boucle(LISTES[2 + n], u); return [x, y(h), z]; }
    return [XO + avD(u) - avD(v.b1), YT + 0.002, ZC(0)];
  }

  function pose(s, E) {
    E.met(N('arrivee'), mat.pos(0, 0, ZC(0)), [0, avA(s) + P, HW]).met(N('depart'), mat.pos(0, 0, ZC(0)), [0, avD(s) + P, HW]);
    LISTES.forEach((L, n) => {
      const [x, z, h] = boucle(L, s), [x2, z2] = boucle(L, s + 0.04), v = Math.min(1, Math.hypot(x2 - x, z2 - z) * 14), bat = v * (0.55 + 0.45 * onde(s, 72)), yp = YD + 0.445 - h;
      E.met(N('nav' + n), mat.pos(x, YD, z)).met(N('gyro' + n), mat.pos(x, YD, z), [0.06 + bat, 0, 0]).met(N('pince' + n), mat.pos(x, yp, z)).met(N('ruban' + n), mat.mul(mat.pos(x, yp + 0.07, z), mat.ech(1, YD + 0.60 - yp - 0.07, 1)));
      E.lampe([x, yp - 0.30, z + 0.02], 1.5, FROID, 0.8 + 0.5 * ph(h, 0, 0.5), 0.05); // le phare de la pince descend dans le puits
    });
    for (let m = 0; m < 6; m++) for (let j = 0; j < 5; j++) { const p = place(m, s + T * (j - 1)); if (p[0] > -9.8 && p[0] < 11.6) E.met(N(`c${m}.${j}`), mat.pos(...p)); }
    const lu = Math.sin(Math.PI * ph(((s % H) + H) % H, 0.35, 1.3)); if (lu > 0.02) { for (let i = -3; i <= 3; i++) E.trait([XL, 1.30, ZC(0) + i * 0.04], [XL, YT + 0.30, ZC(0) + i * 0.10], 0.008, CYAN, 0.8 * lu); E.lampe([XL, 1.15, ZC(0) + 0.1], 1.0, CYAN, 2.6 * lu, 0.1); }

    for (const [x, f] of [[-4.4, 2.8], [0.9, 3.4], [6.0, 2.8]]) E.lampe([x, 3.3, 0.9], 4.8, FROID, f, 0);
  }
  return {
    T, cible: [0.85, 1.42, -0.05], ech: 0.0109, fixe: F.fini(), mobile: G.fini(), sol, neon: [2.344, -2.8], cle: { dir: [-0.42, 0.86, 0.46], col: [3.0, 3.2, 3.5] }, boite: [-9.4, 10.6, 4.6, -3.4, 3.4], teinte: [0.020, 0.030, 0.044], expo: 1.1,
    flaques: new Float32Array([-6.0, 1.2, 2.6, 0.8, -2.0, 1.3, 2.4, 0.8, 1.2, 1.0, 3.0, 1.0, 5.0, 1.4, 2.6, 0.85, 8.6, 1.2, 2.2, 0.8, 0.13, 0, 0, 0]),
    etincelles: new Float32Array(0), fumees: fumees(T, [{ t0: 0, t1: T, n: 60, o: (t, r) => [-6 + 14 * r(), 0.1, 1.2 + r()], v: (t, r) => [(r() - 0.5) * 0.3, 0.05, 0], vie: 3, r0: 0.3, r1: 0.9, monte: 0.03, frein: 1.5, col: [0.40, 0.45, 0.52], a: 0.025 }]), pose,
  };
}
