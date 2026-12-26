// Recycleur : un grappin à cinq griffes prend une brassée d'épaves sur le tapis et la lâche entre deux rouleaux à crocs ; les
// éclats montent dans la presse, qui les écrase en une balle ; la balle sort par la porte levée. Cycle de 8 s.
import { Forge, mat } from './forge.js';
import { convoyeur, mobilier, mur, peindreSol, pupitre } from './hall.js';
import { cl, doux, etincelles, fumees, hasard, mix, ph, souple } from './gestes.js';
import { coulee } from './embleme.js';
import { M } from './matieres.js';

const T = 8, TAU = 2 * Math.PI, XP = -5.35, XB = -1.75, YE = 0.72, PAS = 2.7; // prise sur le tapis, broyeur, tapis d'arrivée
const YR = 1.62, ZR = 0.40, RD = 0.46, YRAIL = 3.86, HAUTE = 3.26, PRISE = 1.72; // rouleaux ; rail, hauteurs du grappin
const D0 = [-2.95, 0.46], D1 = [1.72, 1.52], VD = 11.7 / T; // tapis des éclats
const XC = 2.62, YS = 0.62, DC = 0.52, HB = 0.74, AV = 2.7, POUSSE = 1.75, P0 = 0.55, P1 = 0.665, NB = 84; // presse, balle, sortie

const glisse = (c) => { const u = ph(c, P0, P1), v = (AV * (P1 - P0)) / POUSSE; return POUSSE * (u * u * (3 - 2 * u) + v * (u * u * u - u * u)); };
/** Le grappin : [x, y, ouverture]. */
function grappin(c) {
  const x = c < 0.25 ? XP : c < 0.39 ? mix(XP, XB, souple(ph(c, 0.25, 0.39))) : c < 0.52 ? XB : mix(XB, XP, souple(ph(c, 0.52, 0.72)));
  const y = c < 0.09 ? mix(mix(HAUTE, PRISE, 0.12), PRISE, 1 - (1 - ph(c, 0, 0.09)) ** 2) : c < 0.15 ? PRISE : c < 0.27 ? mix(PRISE, HAUTE, souple(ph(c, 0.15, 0.27))) : c < 0.95 ? HAUTE : mix(HAUTE, PRISE, 0.12 * ph(c, 0.95, 1) ** 2);
  const o = c < 0.09 ? 1 : c < 0.145 ? 1 - souple(ph(c, 0.09, 0.145)) : c < 0.405 ? 0 : c < 0.44 ? doux(ph(c, 0.405, 0.44)) : 1;
  return [x, y, o];
}
const LACHE = 0.412;

/** Les sept épaves d'une brassée : [décalage, angles, retard au broyage, sculpture]. */
const EPAVES = [
  [[-0.06, 0.20, -0.10], [0.25, 0.4, 0.1], 0.00, (g) => { g.en(M.blindage).tour([0, -0.52, 0], [[0.62, 0.40], [0.62, -0.40], [0.66, -0.40], [0.66, 0.40], [0.62, 0.40]], { axe: 'x', de: 0.95, a: 1.25, seg: 14, ch: 0.006 }); for (const x of [-0.3, 0, 0.3]) g.en(M.acier).tour([x, -0.52, 0], [[0.57, 0.025], [0.57, -0.025], [0.62, -0.025], [0.62, 0.025], [0.57, 0.025]], { axe: 'x', de: 0.98, a: 1.19, seg: 14, ch: 0.004 }); g.en(M.ambre).tour([0.18, -0.52, 0], [[0.662, 0.05], [0.662, -0.05], [0.668, -0.05], [0.668, 0.05], [0.662, 0.05]], { axe: 'x', de: 1.0, a: 1.15, seg: 14, ch: 0 }); }],
  [[0.05, 0.12, 0.22], [0.15, 0.25, 0.22], 0.05, (g) => { g.en(M.rouille).boite([0, 0.075, 0], [0.50, 0.014, 0.08], 0.006).boite([0, -0.075, 0], [0.50, 0.014, 0.08], 0.006).boite([0, 0, 0], [0.50, 0.07, 0.012], 0.005); }],
  [[0.27, 0.16, -0.16], [0.9, 0.5, -0.4], 0.10, (g) => { g.en(M.canon).tour([0, 0, 0], [[0.10, -0.18], [0.13, -0.16], [0.10, -0.02], [0.23, 0.19], [0.205, 0.19], [0.08, -0.02], [0.08, -0.16]], { ch: 0.006, seg: 24 }).en(M.cuivre).tore([0, 0.02, 0], 0.13, 0.016, { seg: 24, n: 6 }).tore([0, 0.09, 0], 0.165, 0.014, { seg: 24, n: 6 }); }],
  [[-0.28, 0.13, 0.16], [0.3, 0.9, 0.5], 0.07, (g) => { g.en(M.nuit).boite([0, 0, 0], [0.19, 0.12, 0.15], 0.03, [0.8, 0.9]).en(M.canon).boite([0, 0.02, 0.15], [0.13, 0.06, 0.012], 0.005).en(M.poli).cyl([-0.2, 0, 0], 0.05, 0.04, { axe: 'x' }); }],
  [[0.02, 0.34, 0.05], [0.4, -0.7, 0.35], 0.02, (g) => { g.en(M.cuivre).tuyau([[-0.36, 0, 0], [-0.05, 0.05, 0], [0.08, 0.02, 0.18], [0.34, 0.06, 0.2]], 0.035, { coude: 0.12 }); g.en(M.acier).cyl([-0.36, 0, 0], 0.06, 0.018, { axe: 'x' }); }],
  [[-0.18, 0.08, -0.26], [0.1, -0.4, 0.12], 0.12, (g) => { g.en(M.rouille).boite([0, 0, 0], [0.24, 0.016, 0.17], 0.006); g.en(M.acier).boite([0.02, 0.03, 0], [0.2, 0.014, 0.02], 0.005); }],
  [[0.30, 0.07, 0.12], [0.7, 0.2, 0.9], 0.15, (g) => { g.en(M.ambre).boite([0, 0, 0], [0.15, 0.10, 0.11], 0.02, [0.7, 0.85]).en(M.canon).boite([0, 0.105, 0], [0.07, 0.01, 0.06], 0.004); }],
];

/** Une croûte d'éclats froissés sur les faces d'un bloc ; `n` éclats, demi-tailles h, base à zéro. */
function croute(G, n, h, graine) {
  const q = hasard(graine), MAT = [M.rouille, M.acier, M.poli, M.nuit, M.rouille, M.blindage, M.acier, M.clair, M.canon, M.canon, M.blindage, M.usine, M.nuit, M.acier, M.rouille, M.ambre, M.cuivre];
  G.en(M.canon).boite([0, h[1], 0], [h[0] - 0.012, h[1] - 0.012, h[2] - 0.012], 0.03);
  for (let i = 0; i < n; i++) { const f = i % 5, u = q() * 2 - 1, v = q() * 2 - 1, a = 0.05 + 0.13 * q() ** 2, b = 0.03 + 0.05 * q(), k = 0.010 + 0.020 * q(), t = () => (q() - 0.5) * 0.10, tq = () => (q() - 0.5) * 0.7 + (q() < 0.3 ? Math.PI / 2 : 0); G.en(MAT[Math.floor(q() * MAT.length)]);
    const lim = (x, H, r) => Math.max(-H + r * 0.97, Math.min(H - r * 0.97, x * H));
    if (f === 0 || f === 4) G.dans([lim(u, h[0], a), 2 * h[1] - 0.012, lim(v, h[2], a)], [t(), tq(), t()], () => G.boite([0, 0, 0], [a, k, b], 0.007));
    else if (f === 1 || f === 2) G.dans([lim(u, h[0], a), h[1] + lim(v, h[1], a), h[2] - 0.012], [t(), t(), tq()], () => G.boite([0, 0, 0], [a, b, k], 0.007));
    else G.dans([(i % 2 ? 1 : -1) * (h[0] - 0.012), h[1] + lim(v, h[1], a), lim(u, h[2], a)], [tq(), t(), t()], () => G.boite([0, 0, 0], [k, b, a], 0.007)); }
}

export function recycleur() {
  const F = new Forge(), G = new Forge(); let np = 1; const noms = {}, P = (n) => (noms[n] ??= np++);
  mur(F, -2.9, { neonY: 2.35, graine: 4, travees: 'becadbcaeb' }); F.dans([-1.46, 2.20, -1.036], [-0.315, 0, 0], () => coulee(F, [0, 0, 0], 0.24, M.blindage)); mobilier(F, 'futs', -7.3, -2.2); mobilier(F, 'gaz', 0.6, -2.35);

  // ── l'arrivée : le tapis et ses brassées d'épaves
  convoyeur(F, G, P('tapisE'), { x0: -12, x1: XP + 1.05, z: 0, y: YE, hw: 0.62, bout: [false, true], pieds: 1.7, pied0: 0.7 });
  for (let k = 0; k < 3; k++) EPAVES.forEach(([, , , f], i) => { G.sur(P(`ep${k}.${i}`)).marque(30 + i); f(G); });

  // ── le pont roulant : potences au mur, poutre caisson, chariot, mât à trois étages, grappin
  F.sur(0); for (const x of [-6.6, -3.35, 0.05]) { F.en(M.nuit).boite([x, 2.05, -1.55], [0.13, 2.05, 0.15], 0.03).boite([x, YRAIL + 0.30, -0.72], [0.11, 0.12, 0.98], 0.03); F.en(M.acier).boite([x, 0.03, -1.55], [0.24, 0.03, 0.26], 0.01); for (const s of [-1, 1]) for (const z of [-1.75, -1.35]) F.vis([x + s * 0.18, 0.06, z], 0.02); F.dans([x, 3.72, -1.16], [Math.PI / 4, 0, 0], () => F.en(M.nuit).boite([0, 0, 0], [0.05, 0.05, 0.36], 0.012)); F.en(M.neon).boite([x, 1.9, -1.396], [0.01, 0.6, 0.004], 0.003); }
  for (const s of [-1, 1]) { F.en(M.ambre).boite([-3.2, YRAIL, s * 0.27], [3.75, 0.09, 0.05], 0.02); F.en(M.poli).boite([-3.2, YRAIL - 0.102, s * 0.27], [3.75, 0.014, 0.075], 0.005); F.en(M.danger).boite([-3.2, YRAIL, s * 0.322], [3.7, 0.026, 0.004], 0.002); }
  for (const x of [-6.93, 0.53]) F.en(M.acier).boite([x, YRAIL, 0], [0.03, 0.15, 0.34], 0.012);
  G.sur(P('chariot')).en(M.canon).boite([0, 0, 0], [0.34, 0.10, 0.19], 0.03).en(M.nuit).boite([0, 0.16, 0], [0.26, 0.10, 0.17], 0.03).en(M.acier); for (const x of [-0.25, 0.25]) for (const s of [-1, 1]) G.cyl([x, -0.10, s * 0.27], 0.05, 0.03, { axe: 'z' }); G.en(M.canon).cyl([0.2, 0.33, 0], 0.09, 0.09).en(M.neon).boite([0, -0.02, 0.194], [0.22, 0.01, 0.004], 0.003);
  [0.125, 0.105, 0.085, 0.065].forEach((r, k) => { G.sur(P('mat' + k)).en(k === 3 ? M.poli : k ? M.acier : M.nuit).boite([0, -0.24, 0], [r, 0.24, r], 0.015).en(M.poli).boite([0, -0.46, 0], [r + 0.012, 0.022, r + 0.012], 0.006); });
  G.sur(P('moyeu')).en(M.acier).cyl([0, 0.17, 0], 0.13, 0.05).en(M.ambre).tour([0, 0, 0], [[0, -0.14], [0.13, -0.14], [0.235, -0.05], [0.235, 0.05], [0.15, 0.13], [0, 0.13]], { ch: 0.015, seg: 40 }).en(M.canon).cyl([0, -0.17, 0], 0.075, 0.05).en(M.neon).bague([0, 0.0, 0], 0.241, 0.23, 0.012, { seg: 40 });
  const GR = [[0.02, 0.05], [0.24, 0.02], [0.40, -0.14], [0.47, -0.40], [0.42, -0.66], [0.27, -0.88], [0.33, -0.64], [0.36, -0.40], [0.30, -0.20], [0.18, -0.07], [0.0, -0.06]];
  for (let i = 0; i < 5; i++) { G.sur(P('griffe' + i)).en(M.canon).profil(GR, 0.055, 0.016).en(M.poli).cyl([0.03, 0, 0], 0.05, 0.085, { axe: 'z' }).en(M.ambre).profil([[0.26, -0.03], [0.40, -0.17], [0.455, -0.38], [0.41, -0.38], [0.36, -0.2], [0.24, -0.08]], 0.066, 0.01).en(M.acier).cyl([0.22, -0.03, 0], 0.03, 0.08, { axe: 'z' }); }

  // ── le broyeur : caisson ouvert vers nous, deux rouleaux à crocs, leurs moteurs
  F.sur(0).dans([XB, 0, 0], () => {
    for (const sx of [-1, 1]) { F.en(M.nuit).boite([sx * 1.42, 0.98, 0], [0.16, 0.98, 0.98], 0.035); F.en(M.acier).boite([sx * 1.42, 0.03, 0], [0.26, 0.03, 1.06], 0.01); F.en(M.canon).boite([sx * 1.42, 1.30, 0.984], [0.10, 0.5, 0.008], 0.004); F.en(M.neon).boite([sx * 1.42, 1.30, 0.995], [0.010, 0.42, 0.004], 0.003);
      for (const s of [-1, 1]) { F.en(M.acier).cyl([sx * 1.60, YR, s * ZR], 0.2, 0.03, { axe: 'x' }).couronne([sx * 1.63, YR, s * ZR], 0.155, 8, 0.016, 'x', sx); } }
    F.en(M.ambre).boite([0, 1.34, 0.93], [1.28, 0.20, 0.05], 0.02); F.en(M.danger).boite([0, 1.42, 0.984], [1.24, 0.05, 0.005], 0.003); F.en(M.canon).boite([0, 1.22, 0.984], [1.24, 0.05, 0.006], 0.003); F.en(M.nuit).boite([0, 1.34, -0.93], [1.28, 0.24, 0.05], 0.02);
    F.en(M.noir).boite([0, 1.10, 0], [1.27, 0.02, 0.9], 0.004);
    // trémie : trois pans hauts, bord avant bas
    F.dans([0, 2.18, -1.06], [-0.32, 0, 0], () => { F.en(M.blindage).boite([0, 0, 0], [1.42, 0.36, 0.028], 0.012); for (const x of [-1.05, -0.35, 0.35, 1.05]) F.en(M.acier).boite([x, 0, -0.045], [0.03, 0.35, 0.03], 0.008); F.en(M.poli).boite([0, 0.36, 0], [1.46, 0.022, 0.05], 0.01); });
    for (const s of [-1, 1]) F.dans([s * 1.47, 2.08, -0.05], [0, 0, s * -0.30], () => { F.en(M.blindage).boite([0, 0, 0], [0.028, 0.15, 0.98], 0.012); F.en(M.poli).boite([0, 0.15, 0], [0.05, 0.022, 1.0], 0.01); });
    // réducteur et moteurs à gauche
    F.en(M.canon).boite([-1.74, YR, 0], [0.10, 0.24, 0.66], 0.03); for (const s of [-1, 1]) { F.en(M.ambre).cyl([-2.00, YR + 0.02, s * ZR], 0.19, 0.20, { axe: 'x' }); for (let i = 0; i < 5; i++) F.en(M.acier).cyl([-1.90 - i * 0.05, YR + 0.02, s * ZR], 0.205, 0.008, { axe: 'x', ch: 0.003 }); F.en(M.acier).cyl([-2.20, YR + 0.02, s * ZR], 0.15, 0.025, { axe: 'x' }); }
  });
  const croc = []; for (let k = 0; k < 7; k++) { const a = (k / 7) * TAU; for (const [d, r] of [[0, 0.31], [0.30, 0.345], [0.55, 0.42], [0.72, RD], [0.80, RD - 0.01], [0.78, 0.33]]) croc.push([r * Math.cos(a + d), r * Math.sin(a + d)]); }
  for (const s of [-1, 1]) { G.sur(P('rouleau' + s)).en(M.acier).cyl([0, 0, 0], 0.20, 1.27, { axe: 'x' }); for (let i = 0; i < 9; i++) { const x = -1.10 + i * 0.26 + (s > 0 ? 0.13 : 0); if (x > 1.2) continue; G.dans([x, 0, 0], [0, Math.PI / 2, 0], () => { G.en(M.usine).dans([0, 0, 0], [0, 0, i * 0.35], () => { if (s < 0) G.profil(croc, 0.055, 0.012); else G.dans([0, 0, 0], [0, Math.PI, 0], () => G.profil(croc, 0.055, 0.012)); }); G.en(M.canon).cyl([0, 0, 0.095], 0.25, 0.035, { axe: 'z' }); }); } }

  // ── les éclats : tapis montant jusqu'à la bouche de la presse
  const LD = Math.hypot(D1[0] - D0[0], D1[1] - D0[1]), PENTE = Math.atan2(D1[1] - D0[1], D1[0] - D0[0]), pente = mat.mul(mat.pos(D1[0], D1[1], 0), mat.rz(PENTE)), HW = 0.36;
  G.sur(P('tapisD')).en(M.tapis).boite([-LD / 2, -0.028, 0], [LD / 2, 0.028, HW], 0.006);
  F.sur(0).dans(pente, () => { for (const s of [-1, 1]) { F.en(M.nuit).boite([-LD / 2, -0.03, s * (HW + 0.045)], [LD / 2, 0.13, 0.028], 0.014); F.en(M.poli).boite([-LD / 2, 0.11, s * (HW + 0.045)], [LD / 2, 0.01, 0.034], 0.006); for (let x = 0.3; x < 2.2; x += 0.45) F.en(M.acier).cyl([-x, -0.06, s * (HW + 0.078)], 0.036, 0.012, { axe: 'z', seg: 14 }); } F.en(M.noir).boite([-LD / 2, -0.15, 0], [LD / 2 - 0.05, 0.05, HW], 0.02); F.en(M.acier).cyl([0, -0.055, 0], 0.055, HW, { axe: 'z' }); });
  for (const s of [-1, 1]) { F.en(M.acier).boite([0.75, 0.58, s * 0.34], [0.05, 0.58, 0.04], 0.012).boite([0.75, 0.02, s * 0.34], [0.12, 0.02, 0.09], 0.008); }
  const niveau = (u) => 0.80 * ph(u, 0.80, 1.19); // ce que la cuve contient, du premier éclat au dernier
  const R = hasard(99), TR = (D1[0] - D0[0]) / LD, ec = Array.from({ length: NB }, (_, i) => { const a = { z: (R() - 0.5) * 0.52, a: R() * 6, b: R() * 6, h: R() }; let tombe; do { a.t = 0.455 + 0.33 * R(); a.x = XB + (R() - 0.5) * 2.0; tombe = a.t + (LD - (a.x - D0[0]) / TR) / VD / T; } while (tombe < 0.785 || tombe > 1.165 || Math.abs(tombe - 0.785 - 0.38 * (i + 0.5) / NB) > 0.04);
      // sa chute, puis sa place dans la cuve : posé à plat sur ce qui est déjà tombé
      a.y0 = D1[1] + 0.05 + 0.10 * a.h; a.yr = YS + niveau(tombe + 0.06) + 0.02 + 0.05 * R(); const vy = VD * Math.sin(PENTE); a.w = (vy + Math.sqrt(vy * vy + 19.6 * (a.y0 - a.yr))) / 9.8; a.xr = XC + (R() - 0.5) * 0.78; a.zr = (R() - 0.5) * 0.80; return a; }), MAT = [M.rouille, M.acier, M.poli, M.nuit, M.ambre, M.blindage, M.cuivre, M.rouille, M.canon];
  ec.forEach((e, i) => { const q = hasard(1200 + i * 31); G.sur(P('eclat' + i)).marque(70 + i); for (let k = 0; k < 4; k++) G.en(MAT[Math.floor(q() * MAT.length)]).dans([(q() - 0.5) * 0.17, (q() - 0.5) * 0.04, (q() - 0.5) * 0.17], [q() * 6, q() * 6, q() * 6], () => G.boite([0, 0, 0], [0.04 + 0.06 * q(), 0.008 + 0.012 * q(), 0.03 + 0.035 * q()], 0.006)); });

  // ── la presse : cuve blindée, quatre colonnes, bélier, porte à tiroir
  F.sur(0).dans([XC, 0, 0], () => {
    F.en(M.nuit).boite([0, 0.28, 0], [0.95, 0.28, 0.98], 0.04); F.en(M.acier).boite([0, YS - 0.03, 0], [0.80, 0.03, 0.80], 0.01); F.en(M.danger).boite([0, 0.49, 0.984], [0.9, 0.028, 0.005], 0.003); F.en(M.ouies).boite([0, 0.24, 0.986], [0.4, 0.12, 0.008], 0.004);
    for (const s of [-1, 1]) { F.en(M.blindage).boite([0, 1.12, s * (DC + 0.09)], [0.66, 0.50, 0.075], 0.02); for (const x of [-0.42, 0, 0.42]) F.en(M.ambre).boite([x, 1.10, s * (DC + 0.20)], [0.05, 0.48, 0.045], 0.015); F.en(M.acier).boite([0, 1.60, s * (DC + 0.12)], [0.70, 0.045, 0.12], 0.015); for (const x of [-0.56, -0.21, 0.21, 0.56]) F.vis([x, 1.645, s * (DC + 0.14)], 0.02); }
    F.en(M.blindage).boite([-DC - 0.09, 1.30, 0], [0.075, 0.30, DC], 0.02); // au dos : la fente du poussoir reste ouverte dessous
    for (const sx of [-1, 1]) for (const sz of [-1, 1]) { F.en(M.poli).cyl([sx * 0.80, 2.02, sz * 0.80], 0.075, 1.48); F.en(M.acier).cyl([sx * 0.80, 0.60, sz * 0.80], 0.14, 0.05).cyl([sx * 0.80, 3.52, sz * 0.80], 0.13, 0.045); }
    F.en(M.nuit).boite([0, 3.36, 0], [0.98, 0.14, 0.98], 0.04); for (const s of [-1, 1]) { F.en(M.ambre).boite([s * 0.45, 3.53, 0], [0.05, 0.05, 0.92], 0.015).boite([0, 3.53, s * 0.45], [0.92, 0.05, 0.05], 0.015); } F.en(M.canon).boite([0, 3.36, 0.984], [0.7, 0.07, 0.006], 0.003); F.en(M.neon).boite([0, 3.36, 0.992], [0.6, 0.010, 0.004], 0.003);
    F.en(M.canon).cyl([0, 3.80, 0], 0.30, 0.32); F.en(M.acier).cyl([0, 3.54, 0], 0.37, 0.045).couronne([0, 3.585, 0], 0.335, 12, 0.02).cyl([0, 4.13, 0], 0.32, 0.03);
    for (const s of [-1, 1]) { F.en(M.acier).boite([DC + 0.13, 1.20, s * (DC + 0.10)], [0.055, 0.98, 0.06], 0.012); } F.en(M.acier).boite([DC + 0.13, 2.20, 0], [0.06, 0.05, DC + 0.16], 0.012); F.en(M.canon).cyl([DC + 0.13, 2.42, 0], 0.06, 0.18);
    F.en(M.canon).boite([-1.22, 0.92, 0], [0.24, 0.17, 0.22], 0.03); F.en(M.nuit).boite([-1.22, 0.38, 0], [0.18, 0.38, 0.18], 0.02);
  });
  G.sur(P('belier')).en(M.canon).boite([0, 0.10, 0], [DC - 0.02, 0.10, DC - 0.02], 0.02).boite([0, 0.28, 0], [0.30, 0.10, 0.34], 0.02).en(M.ambre).boite([0, 0.46, 0], [0.32, 0.10, 0.80], 0.03); for (const s of [-1, 1]) G.boite([0, 0.46, s * 0.80], [0.74, 0.10, 0.09], 0.025); G.en(M.acier); for (const sx of [-1, 1]) for (const sz of [-1, 1]) G.bague([sx * 0.80, 0.46, sz * 0.80], 0.14, 0.078, 0.14); G.cyl([0, 0.59, 0], 0.25, 0.035).en(M.poli).cyl([0, 1.25, 0], 0.17, 0.85);
  G.sur(P('porte')).en(M.blindage).boite([0, 0.44, 0], [0.04, 0.45, DC + 0.05], 0.015).en(M.danger).boite([0.043, 0.10, 0], [0.004, 0.05, DC], 0.002).en(M.acier).boite([0.045, 0.60, 0], [0.012, 0.05, DC], 0.006).en(M.poli).cyl([0, 1.15, 0], 0.028, 0.30);
  G.sur(P('poussoir')).en(M.acier).boite([-0.03, 0, 0], [0.03, 0.20, DC - 0.06], 0.012); [0.085, 0.062].forEach((r, k) => G.sur(P('tige' + k)).en(M.poli).cyl([-0.52, 0, 0], r, 0.52, { axe: 'x' }));
  for (let k = 0; k < 4; k++) { G.sur(P('balle' + k)).marque(13); croute(G, 230, [DC - 0.02, HB / 2, DC - 0.02], 1851); }

  // ── la sortie et la réserve de balles
  convoyeur(F, G, P('tapisS'), { x0: XC + 0.92, x1: 12.4, z: 0, y: YS, hw: 0.62, bout: [true, false], pieds: 1.8, pied0: 0.5 });
  for (const [x, y, z, r, g] of [[5.6, 0.12, -1.95, 0.1, 71], [6.75, 0.12, -1.9, -0.06, 72], [7.9, 0.12, -1.98, 0.04, 73], [6.15, 0.12 + HB, -1.95, -0.1, 74], [7.35, 0.12 + HB, -1.92, 0.08, 75]]) F.sur(0).dans([x, y, z], [0, r, 0], () => croute(F, 170, [DC - 0.02, HB / 2, DC - 0.02], g * 13));
  F.en(M.canon).boite([6.75, 0.03, -1.95], [1.9, 0.03, 0.6], 0.01); for (const x of [5.3, 6.75, 8.2]) F.en(M.acier).boite([x, 0.085, -1.95], [0.06, 0.035, 0.6], 0.01);
  pupitre(F, -4.35, 1.7, 0.12);

  const sol = peindreSol({ rect: [-10, -2.9, 20, 7.2], zones: [[XB - 1.85, -1.25, 4.3, 2.5], [XC - 1.15, -1.2, 2.3, 2.4]], caniveaux: [[-7.4, 1.9, 7.4, 0.2]], traces: [[-7, 2.7, 9, 2.9, 0.16]] });
  const FEU = [1, 0.55, 0.22], FROID = [0.8, 0.9, 1], onde = (s, k, d = 0) => Math.sin((TAU * k * s) / T + d);
  const base = EPAVES.map(([o, r]) => { const m = mat.mul(mat.mul(mat.ry(r[1]), mat.mul(mat.rx(r[0]), mat.rz(r[2]))), mat.ech(1.14, 1.14, 1.14)); return { o, m }; });
  const tr = (D1[0] - D0[0]) / LD;

  function pose(s, E) {
    const c = s / T, [gx, gy, go] = grappin(c), av = PAS * souple(ph(c, 0.46, 0.84));
    E.met(P('tapisE'), mat.pos(0, 0, 0), [0, av, 0.62]).met(P('tapisD'), pente, [0, 11.7 * c, HW]).met(P('tapisS'), mat.pos(0, 0, 0), [0, AV * c, 0.62]);
    // le grappin et son mât
    E.met(P('chariot'), mat.pos(gx, YRAIL, 0)); const hautM = YRAIL - 0.06, l = hautM - 0.48 - (gy + 0.2); for (let k = 0; k < 4; k++) E.met(P('mat' + k), mat.pos(gx, hautM - (l * k) / 3, 0)); E.met(P('moyeu'), mat.pos(gx, gy, 0));
    for (let i = 0; i < 5; i++) { const a = (i / 5) * TAU + 0.31; E.met(P('griffe' + i), mat.mul(mat.mul(mat.pos(gx, gy - 0.02, 0), mat.ry(-a)), mat.mul(mat.pos(0.19, 0, 0), mat.rz(0.62 * go - 0.06)))); }
    // les épaves : sur le tapis, dans les griffes, puis entre les crocs
    const dx = gx - XP, dy = c < 0.145 ? 0 : gy - PRISE;
    for (let k = 0; k < 3; k++) base.forEach(({ o, m }, i) => {
      const id = P(`ep${k}.${i}`), y0 = YE + o[1]; if (k) { const x = XP - PAS * k + av + o[0]; if (x > -9.8) E.met(id, mat.mul(mat.pos(x, y0, o[2]), m)); return; }
      if (c < LACHE) { E.met(id, mat.mul(mat.pos(XP + dx + o[0], y0 + dy, o[2]), m)); return; }
      const t = (c - LACHE) * T, yh = HAUTE - PRISE + y0, chute = yh - 4.9 * t * t, arret = YR + RD - 0.02 + o[1] * 0.5, td = EPAVES[i][2] * T + 0.30, tc = Math.sqrt((yh - arret) / 4.9); let y = Math.max(arret, chute), m2 = m, ez = 1, z = o[2], x = XB + o[0];
      if (t > tc) { const w = t - tc, reb = Math.max(0, 0.9 * w - 4.9 * w * w); y = arret + reb * 0.5; const f = ph(t, td, td + 1.25), sec = f > 0 && f < 1 ? 1 : 0; y = mix(y, YR - 0.62, f ** 1.15) + 0.022 * sec * onde(s, 60, i); z = o[2] * (1 - doux(f * 1.6)); x += 0.012 * sec * onde(s, 52, i * 2); ez = mix(1, 0.34, doux(f * 1.5)); m2 = mat.mul(mat.rz(0.12 * sec * onde(s, 34, i)), m); if (f >= 1) return; }
      E.met(id, mat.mul(mat.mul(mat.pos(x, y, z), mat.ech(1, 1, ez)), m2));
    });
    for (const u of [-1, 1]) E.met(P('rouleau' + u), mat.mul(mat.pos(XB, YR, u * ZR), mat.rx(-u * TAU * 3 * c)));
    // les éclats montent, tombent dans la cuve et s'y entassent ; le bélier les écrase, la balle est ce qu'il en reste
    const YB0 = 2.28, contact = YS + 0.80, fond = YS + HB;
    const by = c < 0.215 ? YB0 : c < 0.275 ? mix(YB0, contact, ph(c, 0.215, 0.275) ** 2) : c < 0.42 ? mix(contact, fond, 1 - (1 - ph(c, 0.275, 0.40)) ** 2) : c < 0.445 ? fond : c < 0.53 ? mix(fond, YB0, souple(ph(c, 0.445, 0.53))) : YB0;
    ec.forEach((e, i) => { const t = (((c - e.t) % 1) + 1) % 1 * T, u0 = (e.x - D0[0]) / tr, u = u0 + VD * t, id = P('eclat' + i), rot = mat.mul(mat.ry(e.a), mat.rx(0.3 * Math.sin(e.b)));
      if (u < LD) E.met(id, mat.mul(mat.mul(pente, mat.pos(u - LD, 0.05 + 0.10 * e.h + Math.max(0, 0.5 - 4.9 * t * t), e.z)), rot));
      else { const w = (u - LD) / VD, q = Math.min(1, w / e.w); if (q === 1 && c > 0.425 && c < 0.786) return; // broyés dans la balle
        const y = q < 1 ? e.y0 + VD * Math.sin(PENTE) * w - 4.9 * w * w : e.yr; E.met(id, mat.mul(mat.mul(mat.pos(mix(D1[0], e.xr, q), Math.min(y, c < 0.43 ? by - 0.02 : 9), mix(e.z, e.zr, q)), mat.rz(-Math.PI * q)), rot)); } });
    E.met(P('belier'), mat.pos(XC, by, 0));
    const tas = Math.min(niveau(c < 0.45 ? c + 1 : c), c < 0.45 ? by - YS : 9); if ((c < 0.44 || c > 0.7) && tas > 0.01) E.met(P('balle0'), mat.pos(XC, YS + tas - HB, 0));
    const xb = XC + glisse(c); if (c >= 0.44 && c < P1) E.met(P('balle0'), mat.pos(xb, YS + 0.002, 0)); for (let k = 0; k < 3; k++) { const x = XC + POUSSE + AV * (c - P1 + k); if (x >= XC + POUSSE && x < 10.6) E.met(P('balle' + (k + 1)), mat.pos(x, YS + 0.002, 0)); }
    const ouvre = souple(ph(c, 0.475, 0.545)) * (1 - souple(ph(c, 0.70, 0.76))); E.met(P('porte'), mat.pos(XC + DC + 0.13, YS + 0.02 + ouvre * 0.86, 0));
    const rp = XC - DC - 0.02, xv = c < P0 ? rp : c < P1 ? rp + glisse(c) : mix(rp + POUSSE, rp, souple(ph(c, P1 + 0.004, 0.77))); E.met(P('poussoir'), mat.pos(xv, YS + 0.26, 0)); for (let k = 0; k < 2; k++) E.met(P('tige' + k), mat.pos(mix(rp - 0.04, xv - 0.05, (k + 1) / 2), YS + 0.26, 0));
    // lumières : projecteurs froids sur les crocs et la presse, éclats du broyage
    const mord = ph(c, 0.44, 0.47) * (1 - ph(c, 0.70, 0.76)), v = 0.6 + 0.4 * onde(s, 47) * onde(s, 31);
    E.lampe([XB, 3.1, 0.55], 3.2, FROID, 2.8, 0); E.lampe([XB, YR + 0.75, 0.25], 2.6, FEU, 3.4 * mord * v); E.lampe([XC + 0.1, 2.9, 1.3], 3.0, FROID, 1.6, 0); E.lampe([XP - 0.6, 2.9, 0.9], 3.4, FROID, 1.9, 0); E.lampe([6.4, 2.6, 0.6], 3.6, FROID, 1.7, 0);
    E.halo([XB, YR + 0.2, 0.1], 0.5, FEU, 0.10 * mord * v);
  }
  const appui = (x, z) => (Math.abs(x - XB) < 1.4 && Math.abs(z) < 0.95 ? YR + 0.1 : x > XC + 0.9 && Math.abs(z) < 0.6 ? YS : 0);
  const t0 = LACHE * T + 0.45;
  return {
    T, cible: [0.45, 1.84, -0.05], ech: 0.0121, fixe: F.fini(), mobile: G.fini(), sol, neon: [2.344, -2.8], cle: { dir: [-0.42, 0.86, 0.46], col: [3.2, 3.35, 3.6] }, boite: [-9.4, 10.2, 4.5, -3.4, 3.4], teinte: [0.020, 0.030, 0.044], expo: 1.0,
    flaques: new Float32Array([-6.4, 1.2, 2.8, 0.7, XB, 1.5, 2.6, 0.85, XC, 1.5, 2.4, 0.9, 6.6, 0.9, 2.8, 0.95, -8.6, 0.6, 2.0, 0.5, 0.13, 0, 0, 0]),
    etincelles: etincelles(T, [{ t0, t1: t0 + 2.0, n: 620, vie: 0.85, taille: 1, force: 1.1, trainee: 0.034, o: (t, r) => [XB + (r() - 0.5) * 1.9, YR + 0.28, (r() - 0.5) * 0.3], v: (t, r) => [(r() - 0.5) * 3.0, 1.3 + 3.0 * r(), (r() - 0.35) * 2.4] }], appui),
    fumees: fumees(T, [{ t0: t0 - 0.2, t1: t0 + 2.2, n: 60, o: (t, r) => [XB + (r() - 0.5) * 1.9, YR + 0.35, (r() - 0.5) * 0.7], v: (t, r) => [(r() - 0.5) * 0.7, 0.8, (r() - 0.4) * 0.6], vie: 1.9, r0: 0.12, r1: 0.62, monte: 0.18, frein: 1.8, col: [0.42, 0.38, 0.33], a: 0.16 },
      { t0: 0.29 * T, t1: 0.42 * T, n: 40, o: (t, r) => [XC + (r() - 0.5) * 0.9, 1.62, (r() > 0.5 ? 1 : -1) * 0.5], v: (t, r) => [(r() - 0.5) * 1.2, 0.4, (r() - 0.3) * 1.4], vie: 1.5, r0: 0.06, r1: 0.42, monte: 0.12, frein: 2.4, col: [0.50, 0.50, 0.50], a: 0.16 }]), pose,
  };
}
