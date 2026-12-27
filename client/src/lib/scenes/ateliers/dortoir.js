// Le fond de la Caserne : derrière une longue vitre blindée, le dortoir. Un couloir qui n'en finit pas, trois étages de couchettes de chaque côté, au carré ; une
// caméra de garde court sur son rail au plafond et balaie les lits. De part et d'autre de la vitre, les armures prêtes attendent dans leurs niches. Demandé par Preda
// (« une salle dortoir séparée par une vitre de la salle d'équipement »), d'après son image. Les faces avant regardent l'œil (+z).
import { mat } from './forge.js';
import { M as M0, MATIERES } from './matieres.js';
import { coulee } from './embleme.js';

// trois tissus, à la place d'aliments de la Cuisine, pour cette scène seule
const PROPRES = { chair0: ['drap', [0.018, 0.085, 0.330, 0.86], [0, 0, 0, 0]], chair1: ['lin', [0.480, 0.490, 0.500, 0.90], [0, 0, 0, 0]], chair2: ['skai', [0.330, 0.315, 0.290, 0.60], [0, 0.10, 2, 0]] };
const M = { ...M0 }; export const TABLE = { B: MATIERES.B.slice(), P: MATIERES.P.slice() }; for (const [k, [n, b, p]] of Object.entries(PROPRES)) { M[n] = M0[k]; TABLE.B.set(b, M0[k] * 4); TABLE.P.set(p, M0[k] * 4); }

const XC = 0.75, ZV = -3.80, LV = 4.15, BAS = 0.50, HAUT = 3.62, D = Math.PI / 180, deux = [-1, 1]; // l'axe du dortoir ; la vitre
const AX = 2.74, PROFD = 0.62, PAS = 2.80, Z0 = -5.75, NB = 12, ETAGE = 1.22, PL = 4.25, ZF = Z0 - PAS * (NB - 0.5) - 0.3, ZM = (ZV + ZF) / 2, LM = (ZV - ZF) / 2;

/** Une travée de couchettes : trois lits, leurs coussins, leurs écrans, le montant qui les porte. s : son côté ; loin : moins de détail. */
function travee(F, s, z, i) { const loin = i > 2, X = (x) => s * (AX + PROFD + x); F.dans([XC, 0, z], () => {
  for (let k = 0; k < 3; k++) { const y = 0.34 + k * ETAGE, L = PAS / 2 - 0.24;
    F.en(M.email).boite([X(0), y, 0], [PROFD, 0.13, L], 0.05); F.en(M.nuit).boite([X(-PROFD - 0.005), y - 0.02, 0], [0.012, 0.055, L - 0.25], 0.008); F.en(M.ambre).boite([X(-PROFD - 0.012), y + 0.105, 0], [0.014, 0.018, L - 0.03], 0.006);
    F.en(M.drap).boite([X(0.02), y + 0.185, 0.22], [PROFD - 0.08, 0.075, L - 0.28], 0.05); F.en(M.lin).boite([X(0.02), y + 0.175, -L + 0.30], [PROFD - 0.09, 0.065, 0.27], 0.05); if (!loin) { F.boite([X(0.02), y + 0.262, -L + 0.27], [0.34, 0.060, 0.17], 0.05); F.boite([X(0.02), y + 0.255, -L + 0.63], [PROFD - 0.075, 0.018, 0.09], 0.016); }
    F.en(M.skai); for (let u = 0; u < (loin ? 1 : 3); u++) F.boite([X(PROFD - 0.02), y + (loin ? 0.56 : 0.34 + u * 0.23), 0], [0.05, loin ? 0.34 : 0.108, L], 0.035);
    F.dans([X(0.04), y + 0.62, -L - 0.03], () => { F.en(M.skai).boite([0, -0.02, 0.0], [PROFD - 0.10, 0.36, 0.03], 0.03); F.en(M.noir).boite([0, 0.05, 0.04], [0.30, 0.17, 0.014], 0.010); F.en((i * 5 + k * 3 + (s > 0 ? 1 : 0)) % 4 ? M.verre : M.ecran).pave([0, 0.05, 0.056], [0.275, 0.148, 0.003], 0.002); });
    F.en(M.neon).pave([X(PROFD - 0.10), y + ETAGE - 0.165, 0.1], [0.025, 0.012, L - 0.35], 0.005); }
  // le montant, avec ses poignées et son échelle
  F.dans([0, 0, -PAS / 2], () => { F.en(M.clair).boite([X(0.10), PL / 2, 0], [PROFD - 0.10, PL / 2, 0.15], 0.05); F.en(M.nuit).boite([X(-PROFD + 0.10), PL / 2, 0], [0.09, PL / 2 - 0.05, 0.10], 0.02); F.en(M.ambre).boite([X(0.02), PL / 2, 0.156], [0.020, PL / 2 - 0.3, 0.006], 0.004); F.en(M.neon).pave([X(-PROFD + 0.30), 2.05, 0.156], [0.018, 0.42, 0.006], 0.004); if (!loin) { F.en(M.acier); for (let u = 0; u < 9; u++) F.boite([X(-PROFD - 0.05), 0.45 + u * 0.36, 0], [0.012, 0.012, 0.13], 0.005); for (const e of deux) F.boite([X(-PROFD - 0.05), 1.90, e * 0.13], [0.014, 1.65, 0.014], 0.006); } });
}); }

/** Tout ce qui ne bouge pas. `troupe` sculpte une armure, pieds à l'origine, face à x. */
export function dortoir(F, troupe, vides = []) {
  // ── la cloison : l'allège, le linteau, les meneaux, les angles coupés de la baie
  const XB = 15; F.en(M.blindage).boite([XC, BAS / 2, ZV], [LV + 0.1, BAS / 2, 0.20], 0.04); F.en(M.danger).boite([XC, BAS - 0.10, ZV + 0.206], [LV - 0.1, 0.05, 0.006], 0.003); F.en(M.nuit).boite([XC, BAS + 0.03, ZV + 0.02], [LV + 0.05, 0.035, 0.26], 0.02);
  F.en(M.blindage).boite([XC, HAUT + 1.5, ZV], [LV + 0.1, 1.5, 0.22], 0.05); F.en(M.nuit).boite([XC, HAUT - 0.02, ZV + 0.02], [LV + 0.05, 0.05, 0.28], 0.02); F.en(M.neon).pave([XC, HAUT - 0.085, ZV + 0.12], [LV - 0.5, 0.012, 0.03], 0.004); F.en(M.ouies); for (let x = -3; x <= 3; x++) F.boite([XC + x * 1.2, HAUT + 0.50, ZV + 0.225], [0.42, 0.16, 0.006], 0.004);
  for (const x of [-2.22, 2.22]) { F.en(M.nuit).boite([XC + x, (BAS + HAUT) / 2, ZV + 0.02], [0.055, (HAUT - BAS) / 2, 0.16], 0.02); F.en(M.ambre).boite([XC + x, (BAS + HAUT) / 2, ZV + 0.183], [0.012, (HAUT - BAS) / 2 - 0.3, 0.004], 0.003); }
  for (const s of deux) for (const [y, e] of [[BAS, 1], [HAUT, -1]]) F.dans([XC + s * LV, y, ZV + 0.02], () => { const p = [[0, 0], [-s * 0.62, 0], [0, e * 0.62]]; if (s * e < 0) p.reverse(); F.en(M.blindage).profil(p, 0.17, 0.02); });
  // les deux murs d'armures : piliers, niches à deux étages
  for (const s of deux) { const X = (x) => XC + s * (LV + x); F.en(M.blindage).boite([X(0.42), 3.3, ZV + 0.05], [0.42, 3.3, 0.34], 0.07); F.en(M.nuit).boite([X(0.42), 1.75, ZV + 0.40], [0.24, 1.25, 0.02], 0.02); F.en(M.neon).pave([X(0.42), 1.75, ZV + 0.425], [0.030, 0.95, 0.008], 0.004); F.en(M.ambre); for (const e of deux) F.boite([X(0.42) + e * 0.35, 3.3, ZV + 0.395], [0.020, 3.0, 0.008], 0.005);
    F.en(M.nuit).boite([X(6.0), 3.3, ZV - 1.35], [5.3, 3.3, 0.10], 0.02);
    for (let i = 0; i < 6; i++) { const x = X(1.72 + i * 1.66); F.en(M.blindage).boite([X(1.72 + 0.83 + i * 1.66), 3.3, ZV - 0.45], [s > 0 && i < 2 && vides.length ? 0.05 : 0.13, 3.3, 0.80], 0.03); for (const y of [0.0, 2.62]) { F.en(M.usee).boite([x, y + 0.06, ZV - 0.50], [0.72, 0.07, 0.78], 0.02); F.en(M.danger).boite([x, y + 0.06, ZV + 0.285], [0.68, 0.045, 0.005], 0.003); F.en(M.canon).boite([x, y + 2.50, ZV - 0.55], [0.72, 0.10, 0.75], 0.03); F.en(M.neon).pave([x, y + 2.385, ZV - 0.10], [0.42, 0.012, 0.05], 0.004); if (!(s > 0 && vides.some(([a, b]) => a === i && b === (y > 1 ? 1 : 0)))) F.dans(mat.mul(mat.pos(x, y + 0.13, ZV - 0.62), mat.ry(-90 * D)), () => troupe(F, i < 3 ? 0 : 1)); } } }
  coulee(F, [XC + LV + 0.42, 3.62, ZV + 0.392], 0.46, M.email);

  // ── le dortoir : le sol et ses lignes, les murs, le plafond
  F.en(M.mur).boite([XC, -0.09, ZM], [AX + 1.4, 0.10, LM], 0.01); for (let i = 0; i < NB; i++) { const z = Z0 - i * PAS; F.en(M.fonte).pave([XC, 0.012, z], [1.02, 0.012, PAS / 2 - 0.02], 0.006); F.en(M.nuit).pave([XC, 0.026, z], [0.62, 0.006, PAS / 2 - 0.30], 0.004); for (const s of deux) { F.en(M.email).pave([XC + s * 1.40, 0.014, z], [0.085, 0.010, PAS / 2 - 0.10], 0.003); F.en(M.blindage).pave([XC + s * 2.12, 0.010, z], [0.58, 0.010, PAS / 2 - 0.02], 0.005); } if (i % 3 === 1) F.en(M.ambre).pave([XC, 0.034, z], [0.26, 0.004, 0.26], 0.003); }
  for (const s of deux) { F.en(M.nuit).boite([XC + s * (AX + 2 * PROFD + 0.16), PL / 2, ZM], [0.12, PL / 2, LM], 0.02); for (let i = 0; i < NB; i++) travee(F, s, Z0 - i * PAS, i); }
  F.en(M.nuit).boite([XC, PL + 0.20, ZM], [AX + 1.5, 0.10, LM], 0.02);
  for (let i = 0; i < NB; i++) { const z = Z0 - i * PAS; F.en(M.blindage).boite([XC, PL - 0.02, z - PAS / 2], [AX + 0.1, 0.16, 0.20], 0.04); F.en(M.canon).boite([XC, PL + 0.02, z], [0.44, 0.10, PAS / 2 - 0.22], 0.04);
    for (const s of deux) { F.en(M.ambre).boite([XC + s * 1.36, PL + 0.045, z], [0.25, 0.045, 0.86], 0.04); F.en(M.neon).boite([XC + s * 1.36, PL - 0.005, z], [0.15, 0.012, 0.74], 0.010); } }
  F.en(M.usine).boite([XC, PL - 0.22, ZM], [0.045, 0.045, LM - 0.4], 0.012);
  // le bout du couloir : la porte blindée
  F.dans([XC, 0, ZF], () => { F.en(M.blindage).boite([0, PL / 2, -0.2], [AX + 1.4, PL / 2 + 0.2, 0.2], 0.03); F.en(M.email); for (const s of deux) F.boite([s * 0.62, 1.55, 0.05], [0.58, 1.50, 0.07], 0.05); F.en(M.danger).boite([0, 3.20, 0.08], [1.35, 0.10, 0.02], 0.01); F.en(M.neon); for (const s of deux) F.pave([s * 1.42, 1.6, 0.05], [0.05, 1.45, 0.03], 0.01); F.en(M.rouge).boite([0, 3.62, 0.10], [0.34, 0.09, 0.03], 0.02); });
}

/** La caméra de garde : un chariot sous le rail, une tête ronde à l'œil rouge. */
export function guet(g_) { const c = g_('gar', 60); c.en(M.ambre).boite([0, 0.02, 0], [0.13, 0.06, 0.24], 0.03); c.en(M.canon).cyl([0, -0.12, 0], 0.045, 0.10, { seg: 14 });
  const t = g_('gat', 61); t.en(M.email).tour([0, 0, 0], [[0, -0.24], [0.16, -0.20], [0.24, -0.06], [0.24, 0.05], [0.14, 0.14], [0, 0.15]], { seg: 28, ch: 0.01 }); t.en(M.noir).cyl([0, -0.03, 0.215], 0.105, 0.04, { axe: 'z', seg: 24 }); t.en(M.rouge).cyl([0, -0.03, 0.26], 0.058, 0.012, { axe: 'z', seg: 20 }); }
export function anime(E, N, t, T) {
  const w = (2 * Math.PI * t) / T, z = -14.5 + 6.5 * Math.cos(w), y = PL - 0.30, a = 0.9 * Math.sin(3 * w), O = mat.mul(mat.pos(XC, y - 0.34, z), mat.mul(mat.ry(a), mat.rx(0.30))), o = mat.pt(O, [0, -0.03, 0.30]), v = mat.pt(O, [0, -0.6, 3.2]);
  E.met(N('gar'), mat.pos(XC, y, z)).met(N('gat'), O); E.halo(o, 0.55, [1, 0.10, 0.04], 0.75); E.lampe(v, 3.6, [1, 0.16, 0.07], 5.5, 0.02);
  for (const [k, x] of [[-8.5, 11], [-23, 18]]) E.lampe([XC, 3.3, k], x, [0.84, 0.92, 1], k > -10 ? 62 : 190, 0.001);
  // la vitre : deux longs reflets pâles, à peine
  for (const x of [-2.9, 1.0]) E.trait([XC + x, 0.7, ZV + 0.05], [XC + x + 1.3, 3.4, ZV + 0.05], 0.30, [0.55, 0.75, 1], 0.035, 0);
}
