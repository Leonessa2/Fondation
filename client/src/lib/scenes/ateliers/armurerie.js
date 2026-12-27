// La moitié droite de la Caserne au travail : l'épée tronçonneuse suivante, tenue entre deux pointes, passe à la meule ; derrière elle, un élévateur sort une armure de sa
// niche, la descend et la range dans une autre. Demandé par Preda (« le côté droit de la scène est mal exploité »).
import { mat, v3 } from './forge.js';
import { cl, doux, mix, ph, souple } from './gestes.js';
import { M } from './matieres.js';
import { brasRobot } from './hall.js';

const deux = [-1, 1], TAU = 2 * Math.PI, XS = 4.98, YS = 1.30, ZS = -1.05, XR = 7.45, PASSES = 4; // l'épée sur son banc ; le socle du robot ; quatre passes par cycle
const ZE = -2.12, ZR = -2.87, ZN = -4.42, XA = 6.62, XB = 8.28, YA = 2.75, YBn = 0.13; // l'élévateur : son plan, l'armure sortie, l'armure rangée ; les deux niches
/** Construit le banc, le robot et l'élévateur. troupe : sculpte une armure ; lame : sculpte une épée ; T : la durée du cycle. */
export function armurerie(F, G, N, troupe, lame, T) {
  const g_ = (n, lim = 50) => G.sur(N(n), lim);
  // ── le banc : un bâti de fonte, une poupée à gauche, une contre-pointe à droite, un bac à étincelles
  F.en(M.blindage).boite([5.55, 0.40, ZS], [1.42, 0.30, 0.36], 0.05); F.en(M.nuit).boite([5.55, 0.06, ZS], [1.30, 0.07, 0.30], 0.02).boite([5.62, 0.735, ZS], [1.16, 0.035, 0.27], 0.015); F.en(M.danger).boite([5.55, 0.62, ZS + 0.362], [1.36, 0.045, 0.006], 0.003); F.en(M.ouies); for (const x of [4.75, 5.55, 6.35]) F.boite([x, 0.34, ZS + 0.362], [0.30, 0.12, 0.006], 0.003);
  F.en(M.usee).boite([5.55, 0.705, ZS], [1.40, 0.02, 0.35], 0.01); F.en(M.canon).boite([4.42, 1.02, ZS], [0.22, 0.32, 0.24], 0.04); F.en(M.ambre).boite([4.42, 1.36, ZS], [0.20, 0.05, 0.22], 0.03); F.en(M.neon).pave([4.42, 1.02, ZS + 0.243], [0.13, 0.012, 0.004], 0.003); F.en(M.acier).cyl([4.665, YS - 0.02, ZS], 0.13, 0.03, { axe: 'x', seg: 28 });
  F.en(M.canon).boite([6.93, 0.96, ZS], [0.09, 0.26, 0.17], 0.03); F.en(M.poli).cyl([6.84, YS - 0.10, ZS], 0.045, 0.05, { axe: 'x', seg: 18 });
  { const g = g_('aff'); g.en(M.canon).cyl([4.76, YS, ZS], 0.10, 0.075, { axe: 'x', seg: 26 }); for (let i = 0; i < 3; i++) { const a = (i / 3) * TAU; g.en(M.acier).boite([4.85, YS + 0.075 * Math.cos(a), ZS + 0.075 * Math.sin(a)], [0.05, 0.028, 0.028], 0.008); } G.dans([XS, YS, ZS], [0, 0, 0], () => lame(G)); }
  // le robot et sa meule
  const tu = F.tuyau; F.tuyau = () => F; const R = brasRobot(F, G, N, 'br2', [XR, 0, ZS], { L1: 1.35, L2: 1.25, H: 0.85 }); F.tuyau = tu; delete F.tuyau;
  { let g = g_('mo'); g.en(M.canon).cyl([0, -0.12, 0], 0.070, 0.12, { seg: 22 }).boite([0, -0.27, 0], [0.075, 0.065, 0.085], 0.02); g.en(M.ambre).dans([0, -0.33, 0], [0, 0, 0], () => g.bague([0, 0, 0], 0.185, 0.165, 0.05, { axe: 'z', seg: 32, de: 0, a: Math.PI })); g = g_('meu'); g.en(M.usee).cyl([0, 0, 0], 0.150, 0.026, { axe: 'z', seg: 36 }); g.en(M.acier).cyl([0, 0, 0], 0.045, 0.040, { axe: 'z', seg: 6 }); }
  // ── l'élévateur : deux rails, un cadre à deux montants, un chariot, des bras télescopiques, le plateau
  F.en(M.usine).boite([8.9, 0.025, ZE], [3.3, 0.025, 0.05], 0.01); F.en(M.nuit).boite([8.9, 6.3, ZE], [3.3, 0.06, 0.06], 0.01);
  { let g = g_('el'); for (const s of deux) { g.en(M.ambre).boite([s * 0.92, 3.15, 0], [0.055, 3.05, 0.075], 0.02); g.en(M.nuit).boite([s * 0.92, 3.15, 0.078], [0.022, 2.9, 0.006], 0.004); g.en(M.canon).boite([s * 0.92, 0.12, 0], [0.17, 0.075, 0.11], 0.03); } g.en(M.canon).boite([0, 6.12, 0], [0.98, 0.09, 0.09], 0.02).boite([0, 0.12, 0.02], [0.92, 0.04, 0.05], 0.015);
    g = g_('ec'); g.en(M.blindage).boite([0, 0.0, 0.03], [0.86, 0.055, 0.06], 0.02); for (const s of deux) { g.en(M.nuit).boite([s * 0.92, 0.10, 0], [0.085, 0.20, 0.115], 0.02); g.en(M.canon).boite([s * 0.66, 0.0, -0.02], [0.045, 0.050, 0.42], 0.012); } g.en(M.danger).boite([0, 0, 0.092], [0.80, 0.035, 0.004], 0.003); g_('ef').en(M.orange).boite([0.92, 0.36, 0.02], [0.045, 0.055, 0.045], 0.02);
    g = g_('em'); for (const s of deux) g.en(M.acier).boite([s * 0.66, 0, 0], [0.032, 0.036, 0.42], 0.008); g = g_('ei'); for (const s of deux) g.en(M.poli).boite([s * 0.66, 0, 0], [0.020, 0.024, 0.42], 0.006); g.en(M.canon).boite([0, 0, -0.40], [0.68, 0.028, 0.035], 0.010);
    g = g_('pla'); g.en(M.canon).boite([0, -0.02, 0], [0.62, 0.020, 0.56], 0.008); g.en(M.danger).boite([0, -0.02, 0.562], [0.60, 0.016, 0.003], 0.002); G.dans(mat.mul(mat.ry(-Math.PI / 2), mat.ech(0.80, 0.80, 0.80)), () => troupe(G, 0)); }
  // [instant, x, hauteur, avance] : prendre en haut, poser en bas ; un tour à vide ; puis l'inverse
  const u = T / 30, A = [XA, YA], B = [XB, YBn], KE = [[-1.6, 7.4, 1.6, 0], [1.0, ...A, 0], [2.3, ...A, 1], [2.7, ...A, 1], [4.2, ...A, 0], [7.4, ...B, 0], [8.8, ...B, 1], [9.2, ...B, 1], [10.4, ...B, 0], [13.0, 9.94, 1.5, 0], [14.0, 9.94, 1.7, 0], [16.4, ...B, 0], [17.6, ...B, 1], [18.0, ...B, 1], [19.5, ...B, 0], [22.8, ...A, 0], [24.2, ...A, 1], [24.6, ...A, 1], [25.8, ...A, 0], [28.4, 7.4, 1.6, 0], [31.0, ...A, 0]].map(([t, ...v]) => [t * u, v]);
  const ou = (t) => { let i = 1; while (i < KE.length - 1 && t >= KE[i][0]) i++; const [a, V] = KE[i - 1], [b, W] = KE[i], k = souple(ph(t, a, b)); return V.map((x, j) => mix(x, W[j], k)); }, zde = (e) => mix(ZR, ZN, e);
  // la meule : [avancée, hauteur, appui, demi-tours de l'épée]
  const P = T / PASSES, H0 = YS + 0.176 + 0.150, passe = (t) => { const n = Math.floor(t / P), k = (t / P) % 1; return { x: XS + mix(1.50, 0.74, k < 0.60 ? ph(k, 0.04, 0.58) : 1 - souple(ph(k, 0.66, 0.94))), y: H0 + 0.42 * souple(ph(k, 0.59, 0.68)) * (1 - souple(ph(k, 0.90, 1.0))), mord: k > 0.035 && k < 0.59, tour: Math.PI * (n + souple(ph(k, 0.67, 0.90))) }; };
  const gerbes = Array.from({ length: PASSES }, (_, n) => { const a = P * (n + 0.04), b = P * (n + 0.585); return { t0: a, t1: b, n: Math.round(170 * (b - a)), vie: 0.75, taille: 0.85, force: 1.5, trainee: 0.035, o: (t) => { const q = passe(t); return [q.x, q.y - 0.150, ZS + 0.02]; }, v: (t, r) => [-1.6 - 3.0 * r(), 0.1 + 1.5 * r(), 0.9 * (r() - 0.35)] }; });
  const anime = (E, t) => {
    const q = passe(t), v = mat.pos(XS, YS, ZS); E.met(N('aff'), mat.mul(v, mat.mul(mat.rx(q.tour), mat.pos(-XS, -YS, -ZS))));
    const fr = q.mord ? 0.005 * Math.sin(t * 91) : 0, tip = [q.x, q.y + 0.33 + fr, ZS]; R(E, tip, 0); E.met(N('mo'), mat.pos(...tip)).met(N('meu'), mat.mul(mat.pos(q.x, q.y + fr, ZS), mat.rz(t * 23)));
    if (q.mord) { const f = 0.7 + 0.3 * Math.abs(Math.sin(t * 53) * Math.sin(t * 31)), c = [q.x, q.y - 0.150, ZS + 0.03]; E.halo(c, 0.14, [1, 0.86, 0.6], 3.6 * f); E.halo(c, 0.62, [1, 0.46, 0.14], 0.55 * f); E.lampe([c[0] - 0.15, c[1] + 0.18, c[2] + 0.45], 3.0, [1, 0.50, 0.18], 4.2 * f, 0.02); }
    const [x, y, e] = ou(t), z = zde(e), porte = (t >= 2.5 * u && t < 9.0 * u) || (t >= 17.8 * u && t < 24.4 * u), pris = porte ? [x, y + 0.02 * (1 - e), z] : t >= 9.0 * u && t < 17.8 * u ? [...B, ZN] : [...A, ZN], yb = y - 0.02 + 0.02 * (1 - e);
    E.met(N('el'), mat.pos(x, 0, ZE)).met(N('ec'), mat.pos(x, yb, ZE)).met(N('ef'), mat.pos(x, yb, ZE), [0.5 + 0.9 * (0.5 + 0.5 * Math.sin((TAU * 30 * t) / T))]).met(N('em'), mat.pos(x, yb, ZE - 0.05 + 0.5 * (z - ZR))).met(N('ei'), mat.pos(x, yb, ZE + 0.24 + (z - ZR))).met(N('pla'), mat.pos(...pris));
  };
  return { gerbes, anime, vides: [[0, 1], [1, 0]] };
}
