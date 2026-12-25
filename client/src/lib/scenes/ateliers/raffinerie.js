// Raffinerie : les blocs de roche tombent entre les mâchoires du concasseur ; les pierres montent dans le tambour, qui les brasse
// en tournant ; un portique les reconnaît, et trois vérins poussent chaque minerai dans son bac. Cycle de 8 s.
import { Forge, mat, v3 } from './forge.js';
import { convoyeur, mobilier, mur, peindreSol, pupitre } from './hall.js';
import { doux, etincelles, fumees, hasard, mix, ph, souple } from './gestes.js';
import { coulee } from './embleme.js';
import { M } from './matieres.js';

const T = 8, TAU = 2 * Math.PI, V = 9 / T; // tapis : dix pas de chevrons par cycle
const A0 = [-10.6, 0.98], A1 = [-5.38, 2.58], VA = 3.6 / T; // montée des blocs
const PV = [-3.52, 2.62], HJ = 0.62, NC = 10; // arbre de la mâchoire mobile, demi-largeur, coups par cycle
const B0 = [-5.0, 0.42], B1 = [-1.18, 2.22], ZB = -0.06; // montée des pierres
const DX0 = -1.55, DX1 = 2.62, DY = 2.10, DR = 0.90, RI = 0.76, ZD = 0.20, PEN = -0.055, W = (TAU * 2) / T; // tambour
const YS = 0.70, HS = 0.44, XG = 4.05, XK = [5.30, 6.50, 7.70], ZBAC = 1.06; // tri
const N = 60;

const axeY = (x) => DY + (x - (DX0 + DX1) / 2) * Math.tan(PEN);
const fixeX = (y) => mix(-4.78, -5.06, (y - 0.7) / 1.7); // face de la mâchoire fixe
const coup = (c) => 0.5 - 0.5 * Math.cos(TAU * NC * c); // zéro : ouverte, un : serrée
const ANG = (c) => 0.055 - 0.075 * coup(c);

/** Un caillou à facettes : rayon, graine, aplatissement. */
const ICO = (() => {
  const p = (1 + Math.sqrt(5)) / 2, S = [[-1, p, 0], [1, p, 0], [-1, -p, 0], [1, -p, 0], [0, -1, p], [0, 1, p], [0, -1, -p], [0, 1, -p], [p, 0, -1], [p, 0, 1], [-p, 0, -1], [-p, 0, 1]].map(v3.nrm);
  const F = [[0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8], [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1]], m = new Map(), Q = [];
  const mil = (a, b) => { const k = a < b ? a * 99 + b : b * 99 + a; if (!m.has(k)) { m.set(k, S.length); S.push(v3.nrm(v3.add(S[a], S[b]))); } return m.get(k); };
  for (const [a, b, c] of F) { const x = mil(a, b), y = mil(b, c), z = mil(c, a); Q.push([a, x, z], [b, y, x], [c, z, y], [x, y, z]); }
  return { S, Q };
})();
function roche(G, r, graine, plat = [1, 0.8, 0.9]) {
  const q = hasard(graine * 7 + 13), coupes = Array.from({ length: 7 }, () => [v3.nrm([q() - 0.5, q() - 0.5, q() - 0.5]), 0.66 + 0.24 * q()]);
  const P = ICO.S.map((s) => { let k = 1; for (const [n, d] of coupes) { const u = v3.dot(s, n); if (u > 0.05) k = Math.min(k, d / u); } k *= 0.95 + 0.10 * q(); return [s[0] * k * r * plat[0], s[1] * k * r * plat[1], s[2] * k * r * plat[2]]; });
  for (const [a, b, c] of ICO.Q) { const n = v3.nrm(v3.cross(v3.sub(P[b], P[a]), v3.sub(P[c], P[a]))); G.tri(G.sommet(P[a], n, 0), G.sommet(P[b], n, 0), G.sommet(P[c], n, 0)); }
  return G;
}

const MIN = [M.teidite, M.minerai, M.malachite, M.gangue]; // 0 à 2 : triés ; 3 : déchets, qui restent sur le tapis

/** Les pierres : genre, départ, brassage dans le tambour (calculé une fois : la pierre quitte la paroi et retombe librement). */
const PIERRES = (() => {
  const q = hasard(2718), LB = Math.hypot(B1[0] - B0[0], B1[1] - B0[1]);
  return Array.from({ length: N }, (_, i) => {
    const m = i % 5, g = m === 0 || m === 3 ? 0 : m === 2 ? (Math.floor(i / 5) % 2 ? 2 : 1) : 3, r = 0.105 + 0.070 * q(), R = RI - r * 0.55, a1 = 1.36 + 0.40 * q();
    const y1 = -R * Math.cos(a1), z1 = -R * Math.sin(a1), vy = R * W * Math.sin(a1), vz = -R * W * Math.cos(a1); let tv = 0.2; while (Math.hypot(y1 + vy * tv - 4.9 * tv * tv, z1 + vz * tv) < R || tv < 0.25) { tv += 0.002; if (tv > 1) break; }
    const a0 = Math.atan2(-(z1 + vz * tv), -(y1 + vy * tv - 4.9 * tv * tv)), tm = (a1 - a0) / W;
    const tB = (LB - 0.5) / V, y0 = 0.10, chuteE = Math.sqrt((R * Math.cos(a0) + y0) / 4.9), tT = 3 * (tm + tv) + chuteE;
    return { g, r, R, a0, a1, y1, z1, vy, vz, tv, tm, tB, chuteE, tT, LB, dz: (q() - 0.5) * 0.34, zs: (q() - 0.5) * 0.26, a: q() * 6, b: q() * 6, w: 3 + 4 * q() };
  });
})();
const PB = Math.atan2(B1[1] - B0[1], B1[0] - B0[0]), PA = Math.atan2(A1[1] - A0[1], A1[0] - A0[0]);
const XE = B1[0] + 0.10, XS = DX1 + 0.10, YF = YS + 0.07; // entrée et sortie du tambour
for (const p of PIERRES) { // instants de la suite : sortie du tambour, tapis de tri, vérin
  p.t2 = p.tB + p.tT; p.yS = axeY(XS) - p.R * Math.cos(p.a0); p.zS = ZD - p.R * Math.sin(p.a0); p.tc = Math.sqrt(Math.max(0.01, (p.yS - YF - p.r * 0.3) / 4.9)); p.x3 = XS + 0.85 * p.tc; p.tk = p.g < 3 ? p.t2 + p.tc + (XK[p.g] - p.x3) / V : 1e9;
}
/** Où est la pierre p, t secondes après sa sortie du concasseur : [x, y, z, roulis, enfoncement] ou rien. */
function chemin(p, t) {
  if (t < p.tB) { const u = 0.5 + V * t, h = Math.max(0.35 * p.r + 0.02, 0.42 - 4.9 * t * t); return [B0[0] + u * Math.cos(PB) - h * Math.sin(PB), B0[1] + u * Math.sin(PB) + h * Math.cos(PB), ZB + p.dz, 0]; }
  t -= p.tB;
  if (t < p.tT) {
    const x = mix(XE, XS, t / p.tT), y0 = axeY(x), zA = ZB + p.dz, zR = ZD - p.R * Math.sin(p.a0);
    if (t < p.chuteE) { const u = t / p.chuteE; return [x, mix(B1[1] + p.r * 0.4, y0 - p.R * Math.cos(p.a0), u * u), mix(zA, zR, u), 4 * u]; }
    let w = t - p.chuteE; const k = Math.floor(w / (p.tm + p.tv)); w -= k * (p.tm + p.tv); w = Math.min(w, p.tm + p.tv);
    if (k > 2) return [x, y0 - p.R * Math.cos(p.a0), zR, 4 + k * 7];
    if (w < p.tm) { const a = p.a0 + W * w; return [x, y0 - p.R * Math.cos(a), ZD - p.R * Math.sin(a), 4 + k * 7 - W * w]; }
    w -= p.tm; return [x, y0 + p.y1 + p.vy * w - 4.9 * w * w, ZD + p.z1 + p.vz * w, 4 + k * 7 - W * p.tm + (7 + W * p.tm) * (w / p.tv)];
  }
  t -= p.tT;
  if (t < p.tc) return [XS + 0.85 * t, p.yS - 4.9 * t * t, mix(p.zS, p.zs, t / p.tc), 25 + 3 * t];
  const s = t + p.t2 - p.tk; t -= p.tc; const x = p.x3 + V * t, y = YF + p.r * 0.3 + 0.05 * Math.max(0, Math.sin(Math.min(1, t / 0.28) * Math.PI)); // un petit rebond
  if (s < 0) return x < 11.5 ? [x, y, p.zs, 25 + 3 * p.tc] : null;
  const VZ = 2.6, xk = XK[p.g] + V * 0.5 * Math.min(s, 0.45), z = p.zs + VZ * s, sb = Math.max(0, (HS + 0.02 - p.zs) / VZ), fond = 0.60; let yb = y; if (s > sb) yb = y - 4.9 * (s - sb) ** 2;
  const zf = Math.min(z, ZBAC + p.dz * 0.9), arrive = sb + Math.sqrt((y - fond) / 4.9); if (s < arrive) return [xk, yb, zf, 25 + 9 * s];
  const e = s - arrive; return e < 1.5 ? [xk, fond - 0.02 - 0.24 * souple(e / 1.5), Math.min(p.zs + VZ * arrive, ZBAC + p.dz * 0.9), 25 + 9 * arrive] : null;
}
/** Le lit de pierres au creux du tambour : elles roulent sur place, entraînées par la paroi. */
const NL = 34, LIT = (() => { const q = hasard(515); return Array.from({ length: NL }, (_, i) => ({ x: DX0 + 0.35 + (DX1 - DX0 - 0.6) * ((i + q()) / NL), r: 0.10 + 0.06 * q(), a: 0.12 + 0.75 * q(), h: 0.02 + 0.13 * q() * (i % 2), p: q() * 6.28, n: 2 + Math.floor(q() * 3), v: q() * 6 })); })();
const POUSSE = [0, 1, 2].map((g) => PIERRES.map((p, i) => (p.g === g ? (((i / N) * T + p.tk) % T) : -1)).filter((t) => t >= 0));

export function raffinerie() {
  const F = new Forge(), G = new Forge(); let np = 1; const noms = {}, P = (n) => (noms[n] ??= np++);
  mur(F, -2.9, { neonY: 2.35, graine: 9, travees: 'cbaedcabec' }); coulee(F, [2.85, 1.75, -2.90], 0.27, M.blindage); mobilier(F, 'futs', 3.25, -2.25); mobilier(F, 'caisses', 7.3, -2.2);

  /** Tapis montant : bande mobile, longerons, tambour de tête, béquilles. */
  const rampe = (nom, a, b, z, hw, bequilles) => {
    const L = Math.hypot(b[0] - a[0], b[1] - a[1]), an = Math.atan2(b[1] - a[1], b[0] - a[0]), m = mat.mul(mat.pos(b[0], b[1], z), mat.rz(an));
    G.sur(P(nom)).en(M.tapis).boite([-L / 2, -0.028, 0], [L / 2, 0.028, hw], 0.006);
    F.sur(0).dans(m, () => { for (const s of [-1, 1]) { F.en(M.nuit).boite([-L / 2, -0.03, s * (hw + 0.045)], [L / 2, 0.13, 0.028], 0.014); F.en(M.poli).boite([-L / 2, 0.11, s * (hw + 0.045)], [L / 2, 0.01, 0.034], 0.006); for (let x = 0.3; x < L; x += 0.45) F.en(M.acier).cyl([-x, -0.06, s * (hw + 0.078)], 0.036, 0.012, { axe: 'z', seg: 14 }); } F.en(M.noir).boite([-L / 2, -0.15, 0], [L / 2 - 0.05, 0.05, hw], 0.02); F.en(M.acier).cyl([0, -0.055, 0], 0.055, hw, { axe: 'z' }); });
    for (const x of bequilles) { const h = (b[1] - (b[0] - x) * Math.tan(an) - 0.14) / 2; for (const s of [-1, 1]) F.en(M.acier).boite([x, h, z + s * hw], [0.05, h, 0.04], 0.012).boite([x, 0.02, z + s * hw], [0.12, 0.02, 0.09], 0.008); F.en(M.canon).boite([x, h * 1.2, z], [0.03, 0.035, hw], 0.01); }
    return m;
  };
  const mA = rampe('tapisA', A0, A1, 0, 0.56, [-7.9, -6.1]), mB = rampe('tapisB', B0, B1, ZB, 0.34, [-2.15]);

  // ── les blocs de roche : six éclats emboîtés, qui se séparent sous les mâchoires
  const ECL = [[-0.22, -0.02, 0.22], [0.23, -0.03, 0.16], [0.02, -0.04, -0.24], [-0.17, 0.26, -0.04], [0.22, 0.24, -0.08], [0.04, 0.22, 0.25]];
  for (let b = 0; b < 2; b++) for (let k = 0; k < 2; k++) ECL.forEach((_, i) => { const g = 40 + b * 11 + i; G.sur(P(`bloc${b}.${k}.${i}`)).marque(g).en(M.gangue); roche(G, 0.345, g, [1, 0.92, 0.96]); const q = hasard(g * 31); for (let j = 0; j < 3; j++) { const d = v3.nrm([q() - 0.5, q() - 0.2, q() - 0.35]); G.en(MIN[(j + i + b) % 3 === 0 ? 0 : (j + i) % 3]).dans(v3.mul(d, 0.215), [q() * 6, q() * 6, 0], () => roche(G, 0.10 + 0.05 * q(), g * 5 + j, [1.3, 0.7, 1])); } });

  // ── le concasseur : joues épaisses, mâchoire fixe à gauche, mâchoire mobile pendue à son arbre, deux volants
  F.sur(0);
  const arriere = [[-5.42, 0], [-2.86, 0], [-2.86, 2.35], [-3.12, 2.92], [-3.92, 2.92], [-4.25, 2.66], [-5.42, 2.66]], avant = [[-5.42, 0], [-2.86, 0], [-2.86, 1.05], [-3.26, 1.42], [-3.30, 2.70], [-3.40, 2.86], [-3.64, 2.86], [-3.74, 2.70], [-3.80, 1.42], [-5.42, 1.42]];
  F.dans([0, 0, -HJ - 0.11], () => F.en(M.nuit).profil(arriere, 0.085, 0.025)); F.dans([0, 0, HJ + 0.11], () => F.en(M.blindage).profil(avant, 0.085, 0.025));
  F.en(M.acier).boite([-4.14, 0.03, 0], [1.46, 0.03, 1.0], 0.01); for (const x of [-5.5, -4.6, -3.7, -2.78]) for (const s of [-1, 1]) F.vis([x, 0.06, s * 0.92], 0.024);
  for (const x of [-5.28, -4.72, -3.55, -3.0]) F.en(M.blindage).boite([x, 0.70, HJ + 0.225], [0.045, 0.66, 0.035], 0.012); F.en(M.blindage).boite([-4.14, 1.30, HJ + 0.225], [1.26, 0.05, 0.04], 0.014); F.en(M.danger).boite([-4.72, 1.405, HJ + 0.11], [0.66, 0.022, 0.09], 0.004); F.en(M.ouies).boite([-4.14, 0.62, HJ + 0.20], [0.42, 0.36, 0.012], 0.006); F.en(M.neon).boite([-4.14, 1.12, HJ + 0.205], [0.42, 0.012, 0.005], 0.003); for (const x of [-5.0, -3.275]) { F.en(M.ambre).boite([x, 0.62, HJ + 0.20], [0.17, 0.36, 0.012], 0.008); for (const dx of [-0.12, 0.12]) for (const y of [0.32, 0.92]) F.vis([x + dx, y, HJ + 0.215], 0.018, 'z'); }
  F.dans([0, 0, 0], () => { const a = Math.atan2(0.28, 1.7); F.dans([-4.99, 1.55, 0], [0, 0, a], () => { F.en(M.blindage).boite([-0.13, 0.06, 0], [0.09, 0.98, HJ], 0.02); F.en(M.usine); for (let k = 0; k < 7; k++) F.boite([-0.025, 0, -HJ + 0.09 + k * 0.177], [0.03, 0.90, 0.045], 0.015); F.en(M.poli).boite([-0.10, 1.05, 0], [0.13, 0.02, HJ], 0.008); }); });
  F.en(M.blindage).boite([-2.95, 1.95, 0], [0.07, 0.24, HJ], 0.02); // traverse arrière, au-dessus du tapis des pierres
  for (const s of [-1, 1]) { F.en(M.acier).boite([PV[0], PV[1], s * (HJ + 0.225)], [0.22, 0.20, 0.05], 0.03); F.cyl([PV[0], PV[1], s * (HJ + 0.29)], 0.17, 0.03, { axe: 'z' }).couronne([PV[0], PV[1], s * (HJ + 0.32)], 0.125, 6, 0.016, 'z', s); }
  // la mâchoire mobile, dans le repère de l'arbre
  const bas = [-0.96, -1.82], Lj = Math.hypot(...bas), aj = Math.atan2(bas[0], -bas[1]);
  G.sur(P('machoire')).en(M.poli).cyl([0, 0, 0], 0.13, HJ + 0.02, { axe: 'z' }).en(M.canon).cyl([0, 0, 0], 0.22, HJ - 0.05, { axe: 'z' });
  G.dans([0, 0, 0], [0, 0, aj], () => { G.en(M.ambre).boite([0.06, -Lj * 0.48, 0], [0.12, Lj * 0.46, HJ - 0.04], 0.03); for (const z of [-0.36, 0, 0.36]) G.en(M.canon).boite([0.20, -Lj * 0.45, z], [0.06, Lj * 0.36, 0.035], 0.015); G.en(M.usine); for (let k = 0; k < 6; k++) G.boite([-0.085, -Lj * 0.5, -HJ + 0.18 + k * 0.177], [0.035, Lj * 0.46, 0.045], 0.015); });
  // volants : jante lourde, six bras, contrepoids
  for (const s of [-1]) { G.sur(P('volant' + s)).en(M.canon).bague([0, 0, 0], 0.68, 0.53, 0.10, { axe: 'z' }).en(M.poli).bague([0, 0, 0], 0.688, 0.67, 0.075, { axe: 'z' }).en(M.acier).cyl([0, 0, 0], 0.16, 0.12, { axe: 'z' }).cyl([0, 0, s * 0.13], 0.07, 0.04, { axe: 'z' }); for (let k = 0; k < 6; k++) G.en(M.ambre).dans([0, 0, 0], [0, 0, (k / 6) * TAU], () => G.boite([0.34, 0, 0], [0.20, 0.05, 0.05], 0.015)); G.en(M.ambre).dans([0, 0, 0], [0, 0, 0.52], () => G.boite([0.45, 0, 0], [0.09, 0.17, 0.08], 0.02)); }

  // ── le tambour : cerces, barreaux, couronne dentée, galets, châssis, bac sous les barreaux
  const XM = (DX0 + DX1) / 2, LT = (DX1 - DX0) / 2;
  G.sur(P('tambour')); for (const x of [-LT, -LT * 0.34, LT * 0.34, LT]) G.en(M.blindage).bague([x, 0, 0], DR + 0.02, DR - 0.09, 0.05, { axe: 'x' });
  for (const x of [-LT * 0.68, LT * 0.68]) { G.en(M.clair).bague([x, 0, 0], DR + 0.10, DR - 0.07, 0.085, { axe: 'x' }).en(M.blindage).bague([x, 0, 0], DR + 0.055, DR - 0.07, 0.13, { axe: 'x' }); }
  G.en(M.ambre).bague([0, 0, 0], DR + 0.07, DR - 0.08, 0.07, { axe: 'x' }); for (let k = 0; k < 48; k++) G.en(M.ambre).dans([0, 0, 0], [(k / 48) * TAU, 0, 0], () => G.boite([0, DR + 0.095, 0], [0.065, 0.035, 0.03], 0.008));
  for (let k = 0; k < 24; k++) G.dans([0, 0, 0], [(k / 24) * TAU, 0, 0], () => { G.en(k % 6 === 0 ? M.poli : M.clair).boite([0, DR - 0.045, 0], [LT, 0.018, k % 6 === 0 ? 0.045 : 0.024], 0.008); if (k % 6 === 0) G.en(M.canon).boite([0, DR - 0.11, 0.0], [LT - 0.04, 0.05, 0.014], 0.006); });
  for (let i = 0; i < NL; i++) { G.sur(P('lit' + i)).marque(170 + i).en(MIN[[3, 0, 3, 1, 3, 0, 2][i % 7]]); roche(G, LIT[i].r, 400 + i); }
  F.sur(0).dans([XM, 0, ZD], () => {
    F.en(M.neon).boite([0, 0.722, -0.80], [LT - 0.3, 0.012, 0.03], 0.006); for (const s of [-1, 1]) { F.en(M.nuit).boite([0, 0.62, s * 0.80], [LT - 0.1, 0.09, 0.09], 0.02); F.en(M.danger).boite([0, 0.62, s * 0.80 + 0.093 * s], [LT - 0.16, 0.03, 0.004], 0.002); for (const x of [-LT + 0.35, 0, LT - 0.35]) { F.en(M.nuit).boite([x, 0.27, s * 0.80], [0.08, 0.27, 0.08], 0.02); F.en(M.acier).boite([x, 0.02, s * 0.80], [0.16, 0.02, 0.15], 0.008); for (const d of [-0.11, 0.11]) F.vis([x + d, 0.04, s * 0.80 + 0.1], 0.018); } }
    for (const x of [-LT * 0.68, LT * 0.68]) { const y = axeY(XM + x); for (const s of [-1, 1]) { const zg = s * 0.62, yg = y - Math.sqrt((DR + 0.10 + 0.13) ** 2 - zg * zg); F.en(M.canon).boite([x, yg - 0.12, s * 0.70], [0.19, 0.12, 0.10], 0.02); for (const d of [-0.15, 0.15]) F.en(M.acier).boite([x + d, yg, zg], [0.025, 0.12, 0.09], 0.015); } }
    // bac à fines : quatre pans penchés, tiroir
    F.dans([0, 0.52, -0.30], [0.7, 0, 0], () => F.en(M.blindage).boite([0, 0, 0], [LT - 0.35, 0.02, 0.36], 0.008)); F.dans([0, 0.52, 0.30], [-0.7, 0, 0], () => F.en(M.blindage).boite([0, 0, 0], [LT - 0.35, 0.02, 0.36], 0.008)); F.en(M.canon).boite([0, 0.16, 0], [LT - 0.35, 0.13, 0.17], 0.02); F.en(M.gangue).boite([0, 0.30, 0], [LT - 0.45, 0.03, 0.12], 0.02);
    // moteur et pignon, derrière
    F.en(M.canon).boite([0.05, 0.80, -1.28], [0.42, 0.10, 0.24], 0.02); F.en(M.nuit).boite([0.05, 0.35, -1.28], [0.30, 0.35, 0.18], 0.03); F.en(M.ambre).cyl([0.42, 1.12, -1.28], 0.22, 0.30, { axe: 'x' }); for (let i = 0; i < 6; i++) F.en(M.acier).cyl([0.22 + i * 0.08, 1.12, -1.28], 0.238, 0.01, { axe: 'x', ch: 0.003 });
  });
  for (const [i, x] of [-LT * 0.68, LT * 0.68].entries()) for (const s of [-1, 1]) { G.sur(P(`galet${i}${s}`)).en(M.usine).cyl([0, 0, 0], 0.13, 0.10, { axe: 'x' }).en(M.canon).cyl([0, 0, 0], 0.05, 0.17, { axe: 'x' }); for (let k = 0; k < 4; k++) G.en(M.canon).dans([0.102, 0, 0], [(k / 4) * TAU, 0, 0], () => G.boite([0, 0.07, 0], [0.004, 0.02, 0.02], 0.002)); }
  G.sur(P('pignon')).en(M.usine).cyl([0, 0, 0], 0.15, 0.08, { axe: 'x' }); for (let k = 0; k < 10; k++) G.dans([0, 0, 0], [(k / 10) * TAU, 0, 0], () => G.boite([0, 0.17, 0], [0.075, 0.035, 0.03], 0.008));

  // ── le tri : tapis, portique qui reconnaît les minerais, trois vérins, trois bacs
  convoyeur(F, G, P('tapisS'), { x0: DX1 - 0.12, x1: 12.4, z: 0, y: YS, hw: HS, bout: [true, false], pieds: 2.4, pied0: 0.6 });
  F.sur(0); for (const s of [-1, 1]) { F.en(M.nuit).boite([XG, 0.98, s * 0.72], [0.17, 0.98, 0.09], 0.03); F.en(M.acier).boite([XG, 0.025, s * 0.72], [0.26, 0.025, 0.17], 0.01); F.en(M.neon).boite([XG, 1.30, s * 0.72 + 0.093], [0.012, 0.42, 0.004], 0.003); }
  F.en(M.nuit).boite([XG, 2.05, 0], [0.24, 0.13, 0.84], 0.04); F.en(M.ambre).boite([XG, 2.05, 0.845], [0.18, 0.07, 0.012], 0.006); F.en(M.canon).boite([XG, 1.90, 0], [0.13, 0.05, 0.46], 0.012); F.en(M.cyan).boite([XG, 1.846, 0], [0.02, 0.006, 0.42], 0.003); F.en(M.vert).boite([XG - 0.08, 2.05, 0.86], [0.018, 0.018, 0.006], 0.004); F.en(M.verre).boite([XG + 0.05, 2.05, 0.858], [0.07, 0.04, 0.004], 0.003);
  XK.forEach((x, g) => {
    F.sur(0).en(M.canon).boite([x, YS + 0.15, -1.13], [0.17, 0.14, 0.30], 0.03).en(M.nuit).boite([x, 0.35, -1.13], [0.10, 0.35, 0.16], 0.02).en(M.acier).boite([x, 0.02, -1.13], [0.18, 0.02, 0.24], 0.008).cyl([x, YS + 0.15, -0.82], 0.10, 0.03, { axe: 'z' }).en(MIN[g]).boite([x, YS + 0.294, -1.13], [0.11, 0.010, 0.22], 0.005);
    G.sur(P('verin' + g)).en(M.poli).cyl([0, 0.02, -0.34], 0.050, 0.36, { axe: 'z' }).en(M.ambre).boite([0, 0, 0.03], [0.24, 0.115, 0.03], 0.014).en(M.acier).boite([0, 0, 0.066], [0.225, 0.095, 0.01], 0.006);
    const q = hasard(900 + g * 77); F.sur(0); for (const s of [-1, 1]) { F.en(M.blindage).boite([x + s * 0.50, 0.34, ZBAC], [0.03, 0.30, 0.46], 0.012).boite([x, 0.34, ZBAC + s * 0.46], [0.53, 0.30, 0.03], 0.012); F.en(M.poli).boite([x + s * 0.50, 0.645, ZBAC], [0.042, 0.014, 0.50], 0.006).boite([x, 0.645, ZBAC + s * 0.46], [0.54, 0.014, 0.042], 0.006); }
    for (const d of [-0.36, 0.36]) F.en(M.nuit).boite([x + d, 0.34, ZBAC + 0.50], [0.035, 0.30, 0.02], 0.008); F.en(MIN[g]).boite([x, 0.38, ZBAC + 0.494], [0.16, 0.075, 0.006], 0.003); F.en(M.acier).boite([x, 0.03, ZBAC], [0.56, 0.03, 0.50], 0.01);
    F.en(M.noir).boite([x, 0.30, ZBAC], [0.46, 0.05, 0.42], 0.01); for (let i = 0; i < 75; i++) { const u = q() * 2 - 1, w = q() * 2 - 1, r = 0.075 + 0.055 * q(); F.en(MIN[g]).dans([x + u * 0.40, 0.42 + 0.17 * (1 - 0.6 * (u * u + w * w)) - 0.05 * q(), ZBAC + w * 0.36], [q() * 6, q() * 6, 0], () => roche(F, r, 3000 + g * 100 + i)); }
  });
  PIERRES.forEach((p, i) => { for (let k = 0; k < 2; k++) { G.sur(P(`pierre${i}.${k}`)).marque(100 + i).en(MIN[p.g]); roche(G, p.r, 200 + i); if (p.g < 3) G.en(M.gangue).dans([p.r * 0.5, -p.r * 0.35, 0], () => roche(G, p.r * 0.55, 260 + i)); } });
  pupitre(F, 3.0, 1.75, -0.1);

  const sol = peindreSol({ rect: [-10, -2.9, 20, 7.2], zones: [[-5.75, -1.25, 3.2, 2.5], [DX0 + 0.05, -1.0, 4.1, 2.4]], caniveaux: [[-7.6, 1.95, 10, 0.2]], traces: [[-7, 2.7, 9, 2.9, 0.16]] });
  const FROID = [0.8, 0.9, 1], CYAN = [0.35, 0.8, 1], onde = (s, k, d = 0) => Math.sin((TAU * k * s) / T + d);
  const LA = Math.hypot(A1[0] - A0[0], A1[1] - A0[1]), incl = mat.mul(mat.pos(XM, DY, ZD), mat.rz(PEN));

  /** Un éclat de bloc, t secondes après le passage en tête du tapis. */
  function eclat(b, i, t, c) {
    const o = ECL[i], g = b * 6 + i, r0 = mat.ry(0.7 * b + 0.3);
    if (t < 0) { const u = LA + VA * t; return u < 0.4 ? null : mat.mul(mat.mul(mA, mat.pos(u - LA, 0.30, 0)), mat.mul(r0, mat.pos(...o))); }
    const tb = 0.42, ch = Math.min(t, tb), cx = A1[0] + 0.02 + 0.98 * Math.min(1, ch / tb) * 0.93, cy = Math.max(1.98, A1[1] + 0.30 + 0.25 * ch - 4.9 * ch * ch), rot = mat.rz(-1.1 * souple(t / tb));
    const d = Math.max(0, t - tb), sep = doux(d / 0.7), q = mat.dir(mat.mul(rot, r0), o), des = ((g * 37) % 11) / 11, tf = 1.1 + 1.6 * des, nb = d / (T / NC), pas = (Math.floor(nb) + souple((nb % 1) * 1.6)) / (3.1 / (T / NC)), y = cy + q[1] * (1 - 0.35 * sep) - 1.55 * Math.max(0, pas * 3.1 - 0.15 - 0.5 * des) / tf * 0.8;
    if (y < 0.62) return null; const pr = Math.max(0, Math.min(1, (2.3 - y) / 1.5)), e = 1 - 0.52 * pr, xf = fixeX(y) + 0.20 * e, tr = PV[1] - y, xm = PV[0] - Math.tan(-aj - ANG(c)) * tr - 0.10 - 0.20 * e;
    let x = cx + q[0] * (1 + 0.3 * sep); if (d > 0) x = mix(x, Math.max(xf, Math.min(xm, x)), sep); if (xm < xf) x = (xm + xf) / 2;
    return mat.mul(mat.mul(mat.pos(x, y, q[2] * (1 + 0.55 * sep)), mat.mul(rot, mat.rz(0.5 * sep * (des - 0.5) + 0.05 * onde(t, 26, i) * Math.min(1, d)))), mat.mul(r0, mat.ech(e, e, e)));
  }

  function pose(s, E) {
    const c = s / T;
    E.met(P('tapisA'), mA, [0, 3.6 * c, 0.56]).met(P('tapisB'), mB, [0, 9 * c, 0.34]).met(P('tapisS'), mat.pos(0, 0, 0), [0, 9 * c, HS]);
    for (let b = 0; b < 2; b++) for (let k = 0; k < 2; k++) for (let i = 0; i < 6; i++) { const t = ((c - b / 2 - 0.06 + 2) % 1) * T - k * T, m = eclat(b, i, t, c); if (m) E.met(P(`bloc${b}.${k}.${i}`), m); }
    E.met(P('machoire'), mat.mul(mat.pos(PV[0], PV[1], 0), mat.rz(-ANG(c)))); for (const u of [-1]) E.met(P('volant' + u), mat.mul(mat.pos(PV[0], PV[1], u * (HJ + 0.50)), mat.rz(-TAU * NC * c)));
    E.met(P('tambour'), mat.mul(incl, mat.rx(-W * s)));
    for (const [i, x] of [-LT * 0.68, LT * 0.68].entries()) for (const u of [-1, 1]) { const y = axeY(XM + x) - Math.sqrt((DR + 0.23) ** 2 - 0.62 * 0.62); E.met(P(`galet${i}${u}`), mat.mul(mat.pos(XM + x, y, ZD + u * 0.62), mat.rx(TAU * 15 * c))); }
    E.met(P('pignon'), mat.mul(mat.pos(XM + 0.05, 1.12 + 0.28, ZD - 1.05), mat.rx(TAU * 10 * c)));
    LIT.forEach((l, i) => { const a = l.a + 0.16 * onde(s, 2 * l.n, l.p), d = RI - l.r * 0.5 - l.h - 0.03 * (1 + onde(s, 2 * l.n, l.p + 1.6)); E.met(P('lit' + i), mat.mul(mat.pos(l.x + 0.03 * onde(s, l.n, l.v), axeY(l.x) - d * Math.cos(a), ZD - d * Math.sin(a)), mat.mul(mat.rx(TAU * l.n * 2 * c), mat.ry(l.v)))); });
    PIERRES.forEach((p, i) => { const t0 = ((c - i / N + 1) % 1) * T; for (let k = 0; k < 2; k++) { const q = chemin(p, t0 + k * T); if (q) E.met(P(`pierre${i}.${k}`), mat.mul(mat.pos(q[0], q[1], q[2]), mat.mul(mat.rx(q[3]), mat.mul(mat.ry(p.a), mat.rz(p.b))))); } });
    XK.forEach((x, g) => { let e = 0; for (const t0 of POUSSE[g]) { const d = ((s - t0 + T * 1.5) % T) - T / 2; if (d > -0.10 && d < 0.24) e = Math.max(e, d < 0.06 ? ph(d, -0.10, 0.06) ** 1.5 : 1 - souple(ph(d, 0.06, 0.24))); } E.met(P('verin' + g), mat.pos(x, YS + 0.13, -0.55 + 0.72 * e)); });
    // lumières
    E.lampe([-4.3, 3.9, 1.5], 3.9, FROID, 6.5, 0); E.lampe([XM - 1.0, DY + 0.25, ZD + 0.35], 2.4, FROID, 4.6, 0); E.lampe([XM + 1.0, DY + 0.15, ZD + 0.35], 2.4, FROID, 4.6, 0); E.lampe([XM, 3.5, 2.0], 4.2, FROID, 6.0, 0); E.lampe([-4.2, 1.9, 2.4], 3.0, FROID, 3.0, 0); E.lampe([6.5, 2.7, 1.5], 3.8, FROID, 4.4, 0); E.lampe([XG, 1.35, 0.1], 1.5, CYAN, 1.6, 0.4); E.lampe([-7.6, 3.4, 0.9], 3.2, FROID, 1.7, 0);
    const bal = 0.36 * onde(s, 8); E.trait([XG, 1.85, bal], [XG, YS + 0.02, bal], 0.012, CYAN, 0.7); E.trait([XG, YS + 0.02, -HS], [XG, YS + 0.02, HS], 0.012, CYAN, 0.45);
  }
  const mord = [0, 1].map((b) => (b / 2 + 0.06) * T + 0.42);
  return {
    T, cible: [0.45, 1.49, -0.05], ech: 0.0123, fixe: F.fini(), mobile: G.fini(), sol, neon: [2.344, -2.8], cle: { dir: [-0.42, 0.86, 0.46], col: [3.2, 3.35, 3.6] }, boite: [-9.4, 10.2, 4.6, -3.4, 3.4], teinte: [0.020, 0.030, 0.044], expo: 1.0,
    flaques: new Float32Array([-7.4, 1.1, 2.4, 0.6, -4.3, 1.5, 2.6, 0.95, XM, 1.5, 3.0, 0.95, 6.4, 1.2, 3.0, 1.0, -9.4, 0.6, 2.0, 0.5, 0.13, 0, 0, 0]),
    etincelles: etincelles(T, mord.map((t0) => ({ t0, t1: t0 + 2.2, n: 60, vie: 0.5, taille: 0.8, force: 0.8, trainee: 0.026, o: (t, r) => [-4.6 + (r() - 0.5) * 0.4, 1.7, (r() - 0.5) * 0.9], v: (t, r) => [(r() - 0.5) * 1.8, 1 + 2 * r(), (r() - 0.35) * 1.8] })), () => 0),
    fumees: fumees(T, [...mord.map((t0) => ({ t0, t1: t0 + 2.6, n: 46, o: (t, r) => [-4.55 + (r() - 0.5) * 0.8, 1.9, (r() - 0.5) * 0.9], v: (t, r) => [(r() - 0.5) * 0.6, 0.7, (r() - 0.6) * 0.5], vie: 1.9, r0: 0.10, r1: 0.58, monte: 0.2, frein: 1.8, col: [0.46, 0.42, 0.37], a: 0.085 })),
      { t0: 0, t1: T, n: 70, o: (t, r) => [DX0 + 0.5 + r() * 3.2, 1.05, ZD + (r() - 0.5) * 0.7], v: (t, r) => [(r() - 0.5) * 0.3, -0.25, (r() - 0.3) * 0.7], vie: 1.6, r0: 0.08, r1: 0.42, monte: 0.03, frein: 1.6, col: [0.44, 0.41, 0.37], a: 0.15 }]), pose,
  };
}
