// Fonderie : le minerai monte et tombe dans le bain, le bras remplit sa poche au bec du four, la porte derrière lui jusqu'au
// moule et verse sans que le bec quitte sa place ; la pièce fige, le fond du moule la soulève, le vérin la pousse sur le tapis.
// Cycle de 8 s. Le creux du moule a la forme de la recette, la pièce froide la couleur de son métal.
import { Forge, mat } from './forge.js';
import { brasRobot, convoyeur, mobilier, mur, peindreSol, pupitre } from './hall.js';
import { cl, doux, etincelles, fumees, hasard, mix, ph, souple } from './gestes.js';
import { coulee } from './embleme.js';
import { M } from './matieres.js';

const T = 8, FOUR = -3.3, BRAS = [-0.15, 0, 0], MOULE = 2.35, YT = 0.9, YM = 0.915, HP = 0.34, YF = YM - HP - 0.01, YB = 1.80;
const BEC = [0.37, 0.17], VERSE = [MOULE - 0.10, YM + 0.52], POCHE = [FOUR + 1.74, 1.30], ROB = [FOUR + 1.52, 1.70];
const AV = 3.6, POUSSE = 0.95; // avance du tapis par cycle : 4 chevrons, 16 écailles ; course de la pièce sous le vérin
const PENTE = Math.atan2(1.67, 5.25), FIN = [FOUR - 0.62, 2.86], PASM = 0.225, NM = 12; // le tapis de minerai et ses blocs
const DEBOUT = mat.base([1, 0, 0], [0, 0, -1], [0, 1, 0], [0, 0, 0]); // un contour dessiné à plat, monté en hauteur

/** Le contour des pièces coulées, vu de dessus. */
const FORMES = {
  lingot: () => coins(0.4, 0.21, 0.05), carre: () => coins(0.4, 0.4, 0.05),
  disque: () => Array.from({ length: 48 }, (_, i) => [0.4 * Math.cos((i / 24) * Math.PI), 0.4 * Math.sin((i / 24) * Math.PI)]),
  etoile: () => Array.from({ length: 16 }, (_, i) => { const r = i % 2 ? 0.25 : 0.46, a = (i / 8) * Math.PI; return [r * Math.cos(a), r * Math.sin(a)]; }),
  moulin: () => Array.from({ length: 96 }, (_, i) => { const t = (i / 96) * 2 * Math.PI, a = t % (Math.PI / 4), r = Math.min(0.45, Math.max(0.14, 0.075 / Math.max(1e-3, Math.abs(Math.sin(a) - 0.32 * Math.cos(a))))); return [r * Math.cos(t), r * Math.sin(t)]; }),
};
function coins(w, h, r) { const p = []; for (const [sx, sy, a0] of [[1, 1, 0], [-1, 1, 1], [-1, -1, 2], [1, -1, 3]]) for (let i = 0; i <= 4; i++) { const a = ((a0 + i / 4) * Math.PI) / 2; p.push([sx * (w - r) + r * Math.cos(a), sy * (h - r) + r * Math.sin(a)]); } return p; }

/** Un bloc rectangulaire percé d'un puits au contour donné (moule en coquille) : [demi-largeur, demi-profondeur], bas, haut. */
function bloc(f, contour, [w, d], y0, y1, mDessus, mPuits) {
  // on ajoute au contour les points qui regardent les quatre coins du bloc
  const P = []; const an = (p) => Math.atan2(p[1], p[0]), cc = [[w, d], [-w, d], [-w, -d], [w, -d]].map(an);
  contour.forEach((p, i) => { const q = contour[(i + 1) % contour.length]; P.push(p); let a = an(p), b = an(q); if (b < a) b += 2 * Math.PI;
    for (let c of cc) { if (c < a) c += 2 * Math.PI; if (c > a + 1e-4 && c < b - 1e-4) { const u = [Math.cos(c), Math.sin(c)], e = [q[0] - p[0], q[1] - p[1]], k = (p[0] * u[1] - p[1] * u[0]) / (e[1] * u[0] - e[0] * u[1]); P.push([p[0] + e[0] * k, p[1] + e[1] * k]); } } });
  const bord = (p, W, D) => { const k = Math.min(W / Math.max(1e-6, Math.abs(p[0])), D / Math.max(1e-6, Math.abs(p[1]))); return [p[0] * k, p[1] * k]; }, V = (p, y) => [p[0], y, -p[1]], n = P.length, c = 0.02;
  const face = (q, N, e) => { const u = [0, 1, 2].map((k) => q[1][k] - q[0][k]), v = [0, 1, 2].map((k) => q[2][k] - q[0][k]), g = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]], s = g[0] * N[0][0] + g[1] * N[0][1] + g[2] * N[0][2], i = q.map((x, k) => f.sommet(x, N[k % N.length], e[k])); s > 0 ? f.quad(...i) : f.quad(i[3], i[2], i[1], i[0]); };
  for (let i = 0; i < n; i++) {
    const a = P[i], b = P[(i + 1) % n], g = (p, k) => { const l = Math.hypot(...p); return [p[0] * (1 + k / l), p[1] * (1 + k / l)]; }, a1 = g(a, 0.018), b1 = g(b, 0.018), a2 = g(a, 0.05), b2 = g(b, 0.05), A = bord(a, w - c, d - c), B = bord(b, w - c, d - c), H = [0, 1, 0];
    f.en(mDessus); face([V(a2, y1), V(b2, y1), V(B, y1), V(A, y1)], [H], [0, 0, 0.7, 0.7]); face([V(a1, y1), V(b1, y1), V(b2, y1), V(a2, y1)], [H], [0.9, 0.9, 0, 0]);
    const t = [b[0] - a[0], b[1] - a[1]], l = Math.hypot(...t) || 1, N = [-t[1] / l, 0, -t[0] / l], ch = [N[0] * 0.7, 0.7, N[2] * 0.7]; // vers le vide du puits
    face([V(a, y1 - 0.018), V(b, y1 - 0.018), V(b1, y1), V(a1, y1)], [ch], [1, 1, 1, 1]); f.en(mPuits); face([V(a, y0), V(b, y0), V(b, y1 - 0.018), V(a, y1 - 0.018)], [N], [0, 0, 0.6, 0.6]);
    const A0 = bord(a, w, d), B0 = bord(b, w, d), S = Math.abs(Math.abs(A0[0] + B0[0]) / 2 - w) < 1e-4 ? [Math.sign(A0[0]), 0, 0] : [0, 0, -Math.sign(A0[1])], D2 = [S[0] * 0.7, 0.7, S[2] * 0.7];
    f.en(mDessus); face([V(A, y1), V(B, y1), V(B0, y1 - c), V(A0, y1 - c)], [D2], [1, 1, 1, 1]); face([V(A0, y1 - c), V(B0, y1 - c), V(B0, y0), V(A0, y0)], [S], [0.6, 0.6, 0, 0]);
  }
}

// ── les gestes (fractions du cycle)
/** L'inclinaison de la poche : elle suit le métal qui baisse, puis se relève vide. */
const penche = (c) => (c < 0.365 ? 0 : c < 0.54 ? 1.22 * (0.16 * doux(ph(c, 0.365, 0.395)) + 0.84 * ph(c, 0.39, 0.54) ** 1.15) : 1.22 * (1 - doux(ph(c, 0.545, 0.60))));
const trajet = (c) => (c < 0.2 ? 0 : c < 0.36 ? souple((c - 0.2) / 0.16) : c < 0.60 ? 1 : c < 0.78 ? 1 - souple((c - 0.60) / 0.18) : 0);
const plein = (c) => (c < 0.035 ? 0 : c < 0.185 ? ph(c, 0.035, 0.185) : c < 0.39 ? 1 : 0);
function poche(c) {
  const u = trajet(c), a = penche(c), th = Math.PI * (1 - u), R0 = BRAS[0] - POCHE[0], x1 = VERSE[0] - BEC[0], y1 = VERSE[1] - BEC[1], R1 = x1 - BRAS[0], R = mix(R0, R1, u);
  const p = [BRAS[0] + Math.cos(th) * R, mix(POCHE[1], y1, u) + 0.34 * Math.sin(Math.PI * u), -Math.sin(th) * R * 0.78];
  if (a > 0) { const co = Math.cos(a), si = Math.sin(a); p[0] = VERSE[0] - (co * BEC[0] + si * BEC[1]); p[1] = VERSE[1] - (-si * BEC[0] + co * BEC[1]); } // le bec reste où il est, c'est la poche qui tourne autour
  return { p, a };
}
const levee = (c) => (c < 0.80 ? 0 : c < 0.86 ? souple(ph(c, 0.80, 0.86)) : c < 0.985 ? 1 : 1 - doux(ph(c, 0.985, 1)));
/** La pièce poussée : part arrêtée, finit à la vitesse du tapis. */
const P0 = 0.885, P1 = 0.975, glisse = (c) => { const u = ph(c, P0, P1), v = (AV * (P1 - P0)) / POUSSE; return POUSSE * (u * u * (3 - 2 * u) + v * (u * u * u - u * u)); };
const tapVerse = [0.39, 0.54], tapFour = [0.03, 0.18];
/** Les deux bouts d'un jet qui tombe de y0, ouvert puis fermé : [front, queue]. */
const jet = (c, [a, b], y0) => [y0 - 4.9 * Math.max(0, (c - a) * T) ** 2, c > b ? y0 - 4.9 * ((c - b) * T) ** 2 : y0 + 1];

export function fonderie({ moule = 'lingot', metal = 'fer' } = {}) {
  const F = new Forge(), G = new Forge(); let np = 1; const noms = {}, P = (n) => (noms[n] ??= np++), forme = (FORMES[moule] || FORMES.lingot)(), RF = Math.max(...forme.map((p) => Math.abs(p[0]))), cuivre = metal === 'cuivre', R = hasard(77);
  mur(F, -2.9, { neonY: 2.35, graine: 6, travees: 'bcaebdacbe' }); coulee(F, [2.02, 1.70, -2.90], 0.27, M.blindage);
  mobilier(F, 'gaz', 0.55, -2.25); mobilier(F, 'futs', 5.0, -2.2); mobilier(F, 'lingots', 7.6, -1.9, 0.06); mobilier(F, 'servante', -7.2, -2.15);

  // ── le four à induction : creuset, spires de cuivre, cage, bain à ciel ouvert
  F.sur(0).dans([FOUR, 0, 0], () => {
    F.en(M.nuit).boite([0, 0.17, 0], [1.55, 0.17, 1.22], 0.04); F.en(M.acier).boite([0, 0.36, 0], [1.5, 0.03, 1.17], 0.015); for (let i = -4; i <= 4; i++) F.en(M.canon).boite([i * 0.33, 0.17, 1.222], [0.012, 0.13, 0.006], 0.003);
    F.en(M.ouies).boite([0.83, 0.17, 1.226], [0.26, 0.1, 0.008], 0.004); F.en(M.danger).boite([0, 0.315, 1.226], [1.45, 0.022, 0.006], 0.003);
    F.en(M.ceram).tour([0, 0.38, 0], [[0, 0], [0.86, 0], [0.88, 0.06], [0.88, 1.42], [0.90, 1.50], [0.87, 1.54], [0.78, 1.54], [0.755, 1.50], [0.74, 1.2], [0, 1.2]], { ch: 0.012, seg: 64 });
    F.en(M.acier).bague([0, 1.80, 0], 0.955, 0.885, 0.05, { seg: 64 }).couronne([0, 1.85, 0], 0.92, 16, 0.016).bague([0, 0.45, 0], 0.98, 0.87, 0.05, { seg: 64 });
    for (let k = 0; k < 8; k++) { const a = ((k + 0.5) / 8) * 2 * Math.PI; F.dans([Math.cos(a) * 1.045, 1.12, Math.sin(a) * 1.045], [0, -a, 0], () => { F.en(M.noir).boite([0, 0, 0], [0.028, 0.62, 0.055], 0.012); for (let i = 0; i < 6; i++) F.en(M.poli).cyl([0.032, -0.5 + i * 0.2, 0], 0.017, 0.01, { axe: 'x', seg: 8 }); }); }
    // cage : quatre poteaux, ceinture haute, semelles
    for (const sx of [-1, 1]) for (const sz of [-1, 1]) { F.en(M.nuit).boite([sx * 1.32, 1.36, sz * 1.0], [0.1, 0.99, 0.1], 0.025); F.en(M.acier).boite([sx * 1.32, 0.41, sz * 1.0], [0.16, 0.025, 0.16], 0.01); for (const [a, b] of [[-1, -1], [1, -1], [-1, 1], [1, 1]]) F.vis([sx * 1.32 + a * 0.13, 0.435, sz + (sz > 0 ? 0 : 0) + b * 0.13], 0.014); }
    for (const sx of [-1, 1]) { F.en(M.ambre).boite([sx * 1.32, 2.42, 0], [0.12, 0.085, 1.14], 0.025); F.en(M.neon).boite([sx * 1.32, 1.4, 1.103], [0.009, 0.62, 0.004], 0.003); F.en(M.canon).boite([sx * 1.32, 1.4, 1.099], [0.028, 0.68, 0.004], 0.002); }
    F.en(M.ambre).boite([0, 2.42, -1.02], [1.2, 0.085, 0.11], 0.025); F.en(M.danger).boite([0, 2.42, -0.906], [1.0, 0.04, 0.005], 0.003); F.en(M.nuit).boite([0, 0.62, 1.02], [1.22, 0.06, 0.07], 0.02); // ceinture basse à l'avant : rien ne cache le bain
    for (const sx of [-1, 1]) for (const sz of [-1, 1]) F.en(M.acier).couronne([sx * 1.32, 2.505, sz * 1.02], 0.06, 4, 0.016);
    // écran thermique au dos, amenées de courant, armoire
    F.en(M.acier).boite([0, 1.55, -0.99], [1.2, 0.62, 0.02], 0.01); for (let i = -3; i <= 3; i++) F.en(M.canon).boite([i * 0.33, 1.55, -0.965], [0.02, 0.58, 0.012], 0.006);
    F.en(M.nuit).boite([-0.1, 0.95, -1.95], [0.95, 0.95, 0.3], 0.04); F.en(M.verre).boite([0.45, 1.62, -1.645], [0.24, 0.13, 0.008], 0.004); F.en(M.ecran).carre([0.45, 1.62, -1.634], [0.21, 0, 0], [0, 0.1, 0]); for (let i = 0; i < 14; i++) F.en(M.canon).boite([-0.85 + i * 0.115, 1.97, -1.95], [0.018, 0.08, 0.24], 0.006);
    for (const x of [-0.45, 0.25]) F.en(M.cuivre).boite([x, 0.78, -1.35], [0.06, 0.03, 0.34], 0.01);
    // vérins de service, sur les côtés
    for (const s of [-1, 1]) for (const z of [-0.45, 0.45]) { F.en(M.canon).cyl([s * 1.32, 0.72, z], 0.075, 0.33); F.en(M.poli).cyl([s * 1.32, 1.4, z], 0.034, 0.4); F.en(M.acier).cyl([s * 1.32, 1.05, z], 0.085, 0.025).boite([s * 1.18, 1.8, z], [0.2, 0.035, 0.07], 0.012); }
    // le bec : une gouttière en réfractaire, sa vanne à tiroir
    F.en(M.ceram).dans([1.17, 1.70, 0], [0, 0, -0.06], () => { F.boite([0, -0.045, 0], [0.36, 0.028, 0.115], 0.012).boite([0, 0.015, 0.095], [0.36, 0.05, 0.026], 0.012).boite([0, 0.015, -0.095], [0.36, 0.05, 0.026], 0.012); F.en(M.acier).boite([0, -0.085, 0], [0.32, 0.018, 0.125], 0.008); for (const x of [-0.22, 0.22]) F.boite([x, -0.02, 0], [0.018, 0.075, 0.13], 0.006); });
    F.en(M.acier).boite([0.93, 1.88, 0.15], [0.035, 0.2, 0.025], 0.008).boite([0.93, 1.88, -0.15], [0.035, 0.2, 0.025], 0.008).boite([0.93, 2.09, 0], [0.05, 0.025, 0.18], 0.01); F.en(M.canon).cyl([0.93, 2.20, 0], 0.055, 0.1);
    // l'évacuation des déchets : une goulotte jusqu'au caisson de vidange
    F.en(M.acier).tuyau([[-0.62, 0.92, 0.72], [-0.70, 0.86, 1.18], [-0.8, 0.62, 1.55]], 0.105, { coude: 0.2 }).cyl([-0.62, 0.95, 0.78], 0.14, 0.03, { axe: 'z' });
  });
  for (let k = 0; k < 6; k++) { G.sur(P('spires')).en(M.cuivre).tore([0, 0.62 + k * 0.205, 0], 0.985, 0.052, { seg: 64, n: 12 }); }
  G.sur(P('bain')).en(M.bain).cyl([0, 0, 0], 0.752, 0.012, { seg: 56, ch: 0.002 });
  G.sur(P('rigole')).en(M.jet).boite([1.17, 0, 0], [0.35, 0.012, 0.062], 0.006);
  G.sur(P('vanne')).en(M.ceram).boite([0.93, 1.77, 0], [0.024, 0.075, 0.12], 0.008).en(M.poli).cyl([0.93, 1.97, 0], 0.016, 0.14);

  // ── le minerai : tapis incliné, tambour de tête au-dessus du bain
  const L = 9, HW = 0.30, pente = mat.mul(mat.pos(FIN[0], FIN[1], 0), mat.rz(PENTE));
  G.sur(P('tapisM')).en(M.tapis).boite([-L / 2, -0.028, 0], [L / 2, 0.028, HW], 0.006);
  F.sur(0).dans(pente, () => {
    for (const s of [-1, 1]) { F.en(M.nuit).boite([-L / 2, -0.05, s * (HW + 0.045)], [L / 2, 0.125, 0.028], 0.014); F.en(M.poli).boite([-L / 2, 0.085, s * (HW + 0.045)], [L / 2, 0.010, 0.034], 0.006); for (let x = 0.3; x < L; x += 0.45) F.en(M.acier).cyl([-x, -0.085, s * (HW + 0.078)], 0.036, 0.012, { axe: 'z', seg: 14 }); }
    F.en(M.noir).boite([-L / 2, -0.17, 0], [L / 2 - 0.05, 0.05, HW], 0.02); F.en(M.acier).cyl([0, -0.055, 0], 0.055, HW, { axe: 'z' }); F.en(M.ambre).boite([-0.12, -0.02, HW + 0.085], [0.13, 0.13, 0.02], 0.02).boite([-0.12, -0.02, -HW - 0.085], [0.13, 0.13, 0.02], 0.02); F.en(M.canon).cyl([-0.12, -0.02, HW + 0.17], 0.085, 0.07, { axe: 'z' });
  });
  for (const x of [-5.45, -7.4, -9.2]) { const y = FIN[1] + (x - FIN[0]) * Math.tan(PENTE) - 0.2; for (const s of [-1, 1]) { F.en(M.acier).boite([x, y / 2, s * 0.27], [0.055, y / 2, 0.04], 0.012).boite([x, 0.02, s * 0.27], [0.12, 0.02, 0.09], 0.008); F.vis([x + 0.08, 0.04, s * 0.27], 0.016).vis([x - 0.08, 0.04, s * 0.27], 0.016); } F.en(M.canon).boite([x, y * 0.45, 0], [0.03, 0.035, 0.27], 0.008).boite([x, y - 0.03, 0], [0.07, 0.04, 0.3], 0.01); }
  const visibles = Math.ceil(5.6 / PASM) + NM + 2, // douze de plus : ceux qui entrent pendant le cycle
    blocs = Array.from({ length: NM }, () => ({ z: (R() - 0.5) * 0.36, r: 0.055 + 0.05 * R(), a: R() * 6.28, b: R() * 6.28 }));
  for (let i = 0; i < visibles; i++) { const b = blocs[i % NM], q = hasard(300 + (i % NM) * 17); G.sur(P('minerai' + i)).marque(20 + (i % NM)).en(cuivre ? M.malachite : M.minerai); for (let k = 0; k < 3; k++) G.dans([(q() - 0.5) * b.r * 1.1, (q() - 0.5) * b.r * 0.7, (q() - 0.5) * b.r * 1.1], [q() * 6, q() * 6, q() * 6], () => G.boite([0, 0, 0], [b.r * (0.6 + 0.4 * q()), b.r * (0.5 + 0.35 * q()), b.r * (0.55 + 0.4 * q())], b.r * 0.32, [0.6 + 0.3 * q(), 0.65 + 0.3 * q()])); }

  // ── les déchets : caisson, petit tapis vers l'avant
  const XD = FOUR - 0.8, VERSNOUS = mat.base([0, 0, 1], [0, 1, 0], [-1, 0, 0], [XD, 0, 0]);
  F.sur(0).dans([XD, 0, 1.62], () => { F.en(M.nuit).boite([0, 0.52, 0], [0.34, 0.16, 0.24], 0.03); for (const s of [-1, 1]) F.boite([s * 0.3, 0.2, 0], [0.04, 0.2, 0.24], 0.012); F.en(M.danger).boite([0, 0.43, 0.243], [0.32, 0.035, 0.006], 0.003); F.en(M.canon).boite([0, 0.2, -0.2], [0.27, 0.2, 0.03], 0.01); F.en(M.acier).cyl([0, 0.68, -0.06], 0.14, 0.02); });
  G.sur(P('tapisD')).en(M.tapis).boite([2.9, 0.202, 0], [1.4, 0.028, 0.21], 0.006); F.sur(0).dans(VERSNOUS, () => { for (const s of [-1, 1]) { F.en(M.nuit).boite([2.9, 0.15, s * 0.25], [1.4, 0.13, 0.025], 0.012); F.en(M.poli).boite([2.9, 0.285, s * 0.25], [1.4, 0.01, 0.03], 0.005); } });
  for (let i = 0; i < 14; i++) { const q = hasard(900 + (i % 6) * 13); G.sur(P('dechet' + i)).marque(40 + (i % 6)).en(M.chaud); for (let k = 0; k < 2; k++) G.dans([(q() - 0.5) * 0.08, 0.03, (q() - 0.5) * 0.18], [q() * 6, q() * 6, q() * 6], () => G.boite([0, 0, 0], [0.05 + 0.03 * q(), 0.035 + 0.02 * q(), 0.045 + 0.03 * q()], 0.02, [0.7, 0.7])); }

  // ── le bras et sa poche
  const bras = brasRobot(F, G, P, 'bras', BRAS, { L1: 1.45, L2: 1.3 });
  G.sur(P('etrier')).en(M.acier).cyl([0, 0.545, 0], 0.075, 0.035).en(M.ambre).boite([0, 0.47, 0], [0.085, 0.05, 0.47], 0.02); for (const s of [-1, 1]) G.en(M.ambre).boite([0, 0.20, s * 0.425], [0.075, 0.29, 0.036], 0.018).en(M.acier).cyl([0, 0, s * 0.425], 0.095, 0.05, { axe: 'z' }).couronne([0, 0, s * 0.475], 0.066, 6, 0.011, 'z', s);
  G.en(M.canon).cyl([0, 0, 0.56], 0.12, 0.085, { axe: 'z' }).en(M.acier).cyl([0, 0, 0.655], 0.085, 0.015, { axe: 'z' }).en(M.cyan).bague([0, 0, 0.665], 0.066, 0.052, 0.006, { axe: 'z' }).en(M.danger).boite([0, 0.47, 0.473], [0.08, 0.04, 0.004], 0.002);
  G.sur(P('poche')).en(M.canon).tour([0, 0, 0], [[0, -0.215], [0.225, -0.215], [0.265, -0.17], [0.292, 0.19], [0.245, 0.19]], { ch: 0.012, seg: 48 }).en(M.ceram).tour([0, 0, 0], [[0.262, 0.195], [0.238, 0.195], [0.215, -0.15], [0.17, -0.165], [0, -0.165]], { ch: 0.006, seg: 48 }).en(M.acier).bague([0, 0.10, 0], 0.306, 0.27, 0.022).bague([0, -0.10, 0], 0.292, 0.25, 0.022).bague([0, 0.195, 0], 0.302, 0.258, 0.014);
  for (const s of [-1, 1]) G.en(M.poli).cyl([0, 0, s * 0.33], 0.05, 0.07, { axe: 'z' }); G.en(M.ceram).boite([0.315, 0.115, 0], [0.065, 0.018, 0.07], 0.008).boite([0.315, 0.15, 0.062], [0.065, 0.04, 0.014], 0.008).boite([0.315, 0.15, -0.062], [0.065, 0.04, 0.014], 0.008);
  G.sur(P('niveau')).en(M.bain).cyl([0, 0, 0], 0.232, 0.004, { seg: 40, ch: 0.001 });
  // les deux jets, tracés d'avance : paraboles, plus fines en bas
  const tube = (o, vx, bas, r0) => { const n = 18, pts = [], tf = Math.sqrt((o[1] - bas) / 4.9); for (let i = 0; i <= n; i++) { const t = (tf * i) / n; pts.push([o[0] + vx * t, o[1] - 4.9 * t * t, r0 / Math.sqrt(1 + 3.2 * t)]); } for (let i = 0; i < n; i++) { const [a, b] = [pts[i], pts[i + 1]], ix = []; for (const p of [a, b]) for (let s = 0; s <= 12; s++) { const w = (s / 12) * 2 * Math.PI; ix.push(G.sommet([p[0] + p[2] * Math.cos(w), p[1], p[2] * Math.sin(w)], [Math.cos(w), 0, Math.sin(w)], 0)); } for (let s = 0; s < 12; s++) G.quad(ix[s], ix[s + 1], ix[14 + s], ix[13 + s]); } };
  G.sur(P('jetV')).en(M.jet); tube(VERSE, 0.25, YF, 0.043); G.sur(P('jetF')).en(M.jet); tube(ROB, 0.5, 1.13, 0.05);

  // ── le poste de moulage : un bloc d'acier percé à la forme, son fond qui monte, le vérin à trois étages
  F.sur(0).dans([MOULE, 0, 0], () => {
    F.en(M.nuit).boite([0, 0.22, 0], [0.86, 0.22, 0.86], 0.04); F.en(M.acier).boite([0, 0.465, 0], [0.80, 0.03, 0.80], 0.012); F.en(M.ouies).boite([0, 0.22, 0.865], [0.36, 0.12, 0.008], 0.004); F.en(M.danger).boite([0, 0.40, 0.866], [0.8, 0.022, 0.005], 0.003);
    for (const sx of [-1, 1]) for (const sz of [-1, 1]) F.en(M.acier).vis([sx * 0.71, 0.495, sz * 0.71], 0.026);
    bloc(F, forme, [0.6, 0.6], 0.49, YM, M.moule, M.moule); F.en(M.canon).boite([0, YF - 0.03, 0], [0.5, 0.012, 0.5], 0.004);
    for (const sz of [-1, 1]) { F.en(M.neon).boite([0, 0.70, sz * 0.606], [0.40, 0.009, 0.004], 0.003); for (const x of [-0.46, 0.46]) { F.en(M.acier).boite([x, 0.70, sz * 0.64], [0.05, 0.13, 0.045], 0.015); F.vis([x, 0.76, sz * 0.685], 0.018, 'z', sz); } }
    for (const y of [0.58, 0.82]) F.en(M.poli).tuyau([[-0.3, y, 0.6], [-0.3, y, 0.74], [0.3, y, 0.74], [0.3, y, 0.6]], 0.02, { coude: 0.05 });
    F.en(M.poli).boite([0.705, YM - 0.022, 0], [0.11, 0.012, 0.5], 0.006); F.en(M.acier).boite([0.69, 0.72, 0], [0.05, 0.17, 0.42], 0.015); // passage lisse jusqu'au tapis
    F.en(M.nuit).boite([-1.33, 0.42, 0], [0.27, 0.42, 0.25], 0.03); F.en(M.acier).boite([-1.33, 0.88, 0], [0.24, 0.03, 0.17], 0.012).boite([-1.33, 0.44, 0.252], [0.19, 0.26, 0.01], 0.006); for (const u of [-0.15, 0.15]) for (const y of [0.22, 0.66]) F.vis([-1.33 + u, y, 0.262], 0.014, 'z'); F.en(M.ouies).boite([-1.33, 0.36, 0.264], [0.12, 0.09, 0.006], 0.003); F.en(M.ambre).cyl([-1.33, 1.06, 0], 0.135, 0.29, { axe: 'x' }); F.en(M.acier).cyl([-1.03, 1.06, 0], 0.15, 0.022, { axe: 'x' }).couronne([-1.01, 1.06, 0], 0.122, 8, 0.012, 'x', 1).cyl([-1.63, 1.06, 0], 0.145, 0.02, { axe: 'x' });
  });
  [0.105, 0.08, 0.055].forEach((r, k) => G.sur(P('etage' + k)).en(M.poli).cyl([-0.27, 0, 0], r, 0.27, { axe: 'x' }).en(M.acier).cyl([-0.012, 0, 0], r + 0.008, 0.012, { axe: 'x' }));
  G.sur(P('pousseur')).en(M.ambre).boite([-0.03, 0.02, 0], [0.028, 0.135, 0.34], 0.015).en(M.acier).cyl([-0.075, 0, 0], 0.075, 0.02, { axe: 'x' });
  { const e = forme.map(([x, y]) => [x * 0.985, y * 0.985]); G.sur(P('fond')).en(M.moule).dans(DEBOUT, () => G.dans([0, 0, -0.012], () => G.profil(e, 0.012, 0.004))); G.en(M.poli).cyl([0, -0.22, 0], 0.07, 0.2); }
  // la pièce : base au ras de zéro, pour qu'elle monte dans le moule en s'étirant
  const piece = forme.map(([x, y]) => [x * 0.975, y * 0.975]); for (const n of ['coulee', 'tapis1', 'tapis2', 'tapis3']) G.sur(P(n)).marque(9).en(M.chaud).dans(DEBOUT, () => G.dans([0, 0, HP / 2], () => G.profil(piece, HP / 2, 0.018)));

  // ── la sortie : tapis, portique de refroidissement
  convoyeur(F, G, P('tapisS'), { x0: MOULE + 0.82, x1: 12.4, z: 0, y: YT, hw: 0.52, bout: [true, false], pieds: 1.8, pied0: 0.5 });
  const XR = 5.75; F.sur(0).dans([XR, 0, 0], () => { for (const s of [-1, 1]) { F.en(M.nuit).boite([0, 0.98, s * 0.78], [0.14, 0.98, 0.07], 0.025); F.en(M.acier).boite([0, 0.03, s * 0.78], [0.22, 0.03, 0.15], 0.01); F.en(M.neon).boite([0, 1.35, s * 0.853], [0.009, 0.3, 0.004], 0.003); }
    F.en(M.ambre).boite([0, 1.98, 0], [0.42, 0.09, 0.88], 0.035); F.en(M.canon).boite([0, 1.87, 0], [0.34, 0.03, 0.6], 0.012); for (const z of [-0.4, 0.4]) { F.en(M.acier).cyl([0, 2.10, z], 0.26, 0.045).bague([0, 2.16, z], 0.26, 0.225, 0.03); F.en(M.noir).cyl([0, 2.146, z], 0.225, 0.004); F.en(M.canon).tore([0, 2.185, z], 0.14, 0.008, { seg: 32, n: 6 }).boite([0, 2.185, z], [0.23, 0.007, 0.01], 0.003).boite([0, 2.185, z], [0.01, 0.007, 0.23], 0.003); }
    for (const x of [-0.2, 0, 0.2]) for (const z of [-0.36, -0.12, 0.12, 0.36]) F.en(M.poli).cyl([x, 1.80, z], 0.03, 0.045, { r2: 0.018, seg: 12 }); F.en(M.acier).tuyau([[0, 1.98, -0.84], [0, 1.98, -1.02], [0, 0.08, -1.02], [0, 0.08, -2.6]], 0.045, { coude: 0.12 }); for (const y of [0.55, 1.3]) F.en(M.poli).boite([0, y, -0.94], [0.075, 0.022, 0.12], 0.008); for (const z of [-1.5, -2.2]) F.en(M.poli).boite([0, 0.05, z], [0.09, 0.05, 0.025], 0.01); F.en(M.canon).boite([0, 0.12, -2.62], [0.15, 0.12, 0.1], 0.02); });
  G.sur(P('pales')); for (const z of [0]) for (let k = 0; k < 5; k++) G.en(M.acier).dans([0, 0, z], [0, (k / 5) * 6.2832, 0], () => G.dans([0.12, 0, 0], [0.5, 0, 0], () => G.boite([0, 0, 0], [0.09, 0.004, 0.045], 0.003)));
  { const v = P('pales2'); G.sur(v); for (let k = 0; k < 5; k++) G.en(M.acier).dans([0, 0, 0], [0, (k / 5) * 6.2832, 0], () => G.dans([0.12, 0, 0], [0.5, 0, 0], () => G.boite([0, 0, 0], [0.09, 0.004, 0.045], 0.003))); }
  pupitre(F, -1.05, 1.75, 0.12);

  const sol = peindreSol({ rect: [-10, -2.9, 20, 7.2], zones: [[FOUR - 1.75, -1.42, 3.5, 2.84], [BRAS[0] - 0.75, -0.75, 1.5, 1.5], [MOULE - 1.1, -1.05, 2.2, 2.1]], caniveaux: [[-1.9, 2.5, 12, 0.2]], traces: [[-1.8, 3.1, 10, 3.2, 0.16]] });
  const ORANGE = [1, 0.36, 0.09], JAUNE = [1, 0.62, 0.28], TAU = 2 * Math.PI, VM = (PASM * NM) / T, onde = (s, k) => Math.sin((TAU * k * s) / T);
  /** La chaleur d'une pièce selon le temps passé depuis la coulée (en cycles) : elle fige, puis le portique la refroidit. */
  const age = (a) => (a < 0.14 ? 1.06 : mix(1.06, 0.86, doux(ph(a, 0.14, 0.42))) - 0.17 * ph(a, 0.42, 1.2) - 0.26 * doux(ph(a, 1.02, 1.42)) - 0.12 * ph(a, 1.2, 2.6));

  function pose(s, E) {
    const c = s / T, base = mat.pos(FOUR, 0, 0), vit = 0.75 + 0.15 * onde(s, 5) * onde(s, 13) + 0.08 * onde(s, 22);
    E.met(P('spires'), base).met(P('bain'), mat.pos(FOUR, YB + 0.004 * onde(s, 4), 0), [1.0, 0.752]).met(P('tapisM'), pente, [0, PASM * NM * c, HW]).met(P('tapisD'), VERSNOUS, [0, 1.8 * c, 0.21]).met(P('tapisS'), mat.pos(0, 0, 0), [0, AV * c, 0.52]);
    // minerai : douze blocs par cycle, il quitte le tambour et tombe dans le bain
    for (let i = 0; i < visibles; i++) { const b = blocs[i % NM], d = (i - NM * c) * PASM; // distance qui reste avant le tambour
      const rot = mat.mul(mat.ry(b.a), mat.rx(b.b)); if (d >= 0) E.met(P('minerai' + i), mat.mul(mat.mul(pente, mat.pos(-d, b.r * 0.55, b.z)), rot));
      else { const t = -d / VM, y = FIN[1] + b.r * 0.55 + VM * Math.sin(PENTE) * t - 4.9 * t * t; if (y > YB - 0.16) E.met(P('minerai' + i), mat.mul(mat.mul(mat.pos(FIN[0] + VM * Math.cos(PENTE) * t, y, b.z * (1 - 0.2 * t)), mat.rz(PENTE - 3.4 * t)), rot)); } }
    // déchets : ils sombrent en refroidissant
    for (let i = 0; i < 14; i++) { const z = 1.45 + (i - 6 + 6 * c) * 0.3; if (z > 1.44) E.met(P('dechet' + i), mat.mul(VERSNOUS, mat.pos(z, 0.235, 0)), [mix(0.66, 0.22, ph(z, 1.7, 3.6))]); }
    // four : la vanne monte, la rigole se remplit
    const ouvre = doux(ph(c, tapFour[0] - 0.018, tapFour[0])) * (1 - doux(ph(c, tapFour[1] - 0.004, tapFour[1] + 0.012))); E.met(P('vanne'), mat.pos(FOUR, 0.13 * ouvre, 0));
    if (c > tapFour[0] - 0.01 && c < tapFour[1] + 0.02) E.met(P('rigole'), mat.mul(mat.pos(FOUR + 1.17, 1.665 + 0.02 * ouvre, 0), mat.mul(mat.rz(-0.06), mat.pos(-1.17, 0, 0))), [1.04, 9, 9]);
    // poche et bras : le bras suit l'étrier, la poche pivote dedans
    const { p, a } = poche(c), poignet = [p[0], p[1] + 0.69, p[2]], n = plein(c); bras(E, poignet, 0); E.met(P('etrier'), mat.pos(...p)).met(P('poche'), mat.mul(mat.pos(...p), mat.rz(-a)));
    const verse = c >= tapVerse[0] && c <= tapVerse[1], reste = c < tapVerse[1] + 0.002 && a > 0.05, yl = reste ? VERSE[1] - 0.012 * ph(a, 0.05, 0.3) : p[1] - 0.158 + 0.29 * n;
    if (n > 0.01 || (reste && c > 0.365)) { const k = Math.min(yl, p[1] - 0.158 + 0.29) , y = reste ? mix(p[1] + 0.132, yl, ph(a, 0.05, 0.2)) : k, l = (y - p[1]) / Math.cos(a); E.met(P('niveau'), mat.mul(mat.pos(p[0] + Math.sin(a) * l, y, p[2]), mat.ech(1 / Math.cos(a), 1, 1)), [1.02, 0.235, a > 0.05 ? ((-0.158 - l) * Math.cos(a)) / Math.sin(a) : -1, 1]); }
    const jf = jet(c, tapFour, ROB[1]), jv = jet(c, tapVerse, VERSE[1]); if (c > tapFour[0] && jf[1] > 1.15) E.met(P('jetF'), mat.pos(0, 0, 0), [1.08, jf[0], jf[1]]); if (c > tapVerse[0] && jv[1] > YF) E.met(P('jetV'), mat.pos(0, 0, 0), [1.08, jv[0], jv[1]]);
    // moule : il se remplit, la pièce fige, le fond la lève, le vérin la pousse
    const rempli = ph(c, tapVerse[0] + 0.045, tapVerse[1] + 0.03), lv = levee(c), haut = lv * (YM - YF + 0.004), xp = MOULE + glisse(c); E.met(P('fond'), mat.pos(MOULE, YF + haut - 0.002, 0));
    if (rempli > 0.004 && c < P1) E.met(P('coulee'), mat.mul(mat.pos(xp, YF + haut, 0), mat.ech(1, Math.max(0.02, rempli), 1)), [age(c - 0.40)]);
    const repos = MOULE - 0.93, bout = MOULE + POUSSE - RF * 0.975, contact = MOULE - RF * 0.975, xv = c < 0.05 ? mix(bout, repos, souple((c + 0.022) / 0.072)) : c < 0.862 ? repos : c < P0 ? mix(repos, contact, doux(ph(c, 0.862, P0))) : c < 0.978 ? contact + glisse(c) : mix(bout, repos, souple((c - 0.978) / 0.072));
    for (let k = 0; k < 3; k++) E.met(P('etage' + k), mat.pos(MOULE - 1.0 + (xv - MOULE + 1.0 - 0.085) * ((k + 1) / 3), 1.06, 0)); E.met(P('pousseur'), mat.pos(xv, 1.06, 0));
    const LA = [];
    for (let k = 0; k < 4; k++) { const x = MOULE + POUSSE + AV * (c - P1 + k); if (x < MOULE + POUSSE || x > 12) continue; const t = age(c - 0.40 + k); E.met(P('tapis' + Math.min(3, k === 0 ? 3 : k)), mat.pos(x, YT, 0), [t]); LA.push([x, t]); }
    for (const [i, z] of [-0.4, 0.4].entries()) E.met(P(i ? 'pales2' : 'pales'), mat.mul(mat.pos(XR, 2.165, z), mat.ry(TAU * 9 * c * (i ? 1 : -1))));
    // lumières : le bain, les jets, la pièce chaude
    E.lampe([FOUR, YB + 0.55, 0.1], 4.6, ORANGE, 4.6 * vit); E.lampe([FOUR, 1.0, 1.35], 2.0, ORANGE, 0.5 * vit);
    const fv = verse ? Math.min(1, (c - tapVerse[0]) * 40, (tapVerse[1] + 0.012 - c) * 60) : 0, ff = c > tapFour[0] && c < tapFour[1] ? Math.min(1, (c - tapFour[0]) * 40, (tapFour[1] + 0.012 - c) * 60) : 0, tr = 0.88 + 0.12 * onde(s, 61) * onde(s, 37);
    E.lampe([ROB[0] + 0.28, 1.72, 0.62], 3.2, JAUNE, 2.3 * ff * tr); E.lampe([VERSE[0] + 0.12, 1.34, 0.55], 3.8, JAUNE, 3.4 * fv * tr);
    if (n > 0 || reste) E.lampe([p[0] + 0.05, p[1] + 0.42, p[2] + 0.12], 1.8, ORANGE, 1.0 * (reste ? 1 - ph(c, 0.45, 0.542) : n));
    if (c > 0.44 && c < P1) E.lampe([xp, YF + haut + HP + 0.32, 0.2], 2.6, ORANGE, 2.1 * cl(age(c - 0.40) - 0.12) * ph(c, 0.44, 0.5)); for (const [x, t] of LA) if (x < 10) E.lampe([x, YT + HP + 0.34, 0.25], 2.6, ORANGE, 2.1 * cl(t - 0.12) * (x > 9 ? 10 - x : 1));
    if (fv) { E.halo([MOULE, YF + 0.06 + HP * rempli, 0.05], 0.30, JAUNE, 0.22 * fv * tr); } if (ff) E.halo([ROB[0] + 0.15, 1.2 + 0.28 * n, 0.05], 0.24, JAUNE, 0.18 * ff * tr);
    E.chaleur([FOUR, 2.5, 0], 1.5, 1.1); E.chaleur([xp, 1.45 + haut, 0], 0.75, c > 0.42 && c < P1 ? 0.8 * age(c - 0.40) : 0); if (LA[0]) E.chaleur([LA[0][0], 1.6, 0], 0.7, 0.7 * cl(LA[0][1])); E.chaleur([p[0], p[1] + 0.5, p[2]], 0.5, n * 0.6);
  }

  const appui = (x, z) => (Math.hypot(x - FOUR, z) < 0.74 ? YB : Math.abs(x - FOUR) < 1.5 && Math.abs(z) < 1.17 ? 0.39 : Math.abs(x - MOULE) < 0.6 && Math.abs(z) < 0.6 ? YM : Math.abs(x - MOULE) < 0.8 && Math.abs(z) < 0.8 ? 0.495 : x > MOULE + 0.8 && Math.abs(z) < 0.52 ? YT : 0);
  const coule = (x, y, [a, b], n) => [{ t0: a * T + 0.35, t1: b * T + 0.25, n, vie: 0.95, taille: 1, force: 1, trainee: 0.034, o: (t, r) => [x + (r() - 0.5) * 0.12, y, (r() - 0.5) * 0.12], v: (t, r) => { const g = r() * TAU, v = 0.4 + 1.5 * r(); return [Math.cos(g) * v, 1.5 + 2.4 * r(), Math.sin(g) * v]; } }];
  const chutes = Array.from({ length: NM }, (_, i) => { const t = (i / NM) * T + Math.sqrt((FIN[1] - YB) / 4.9); return { t0: t, t1: t + 0.05, n: 26, vie: 0.8, taille: 0.9, force: 0.8, trainee: 0.036, o: (u, r) => [FIN[0] + 0.16 + (r() - 0.5) * 0.12, YB + 0.02, blocs[i].z + (r() - 0.5) * 0.1], v: (u, r) => { const g = r() * TAU, v = 0.3 + 0.9 * r(); return [Math.cos(g) * v, 1.4 + 1.7 * r(), Math.sin(g) * v]; } }; });
  const vapeurs = [{ t0: 0, t1: T, n: 40, o: (t, r) => [FOUR + (r() - 0.5) * 1.1, YB + 0.1, (r() - 0.5) * 0.9], v: (t, r) => [(r() - 0.5) * 0.15, 0.15, 0], vie: 3.2, r0: 0.14, r1: 0.75, monte: 0.42, frein: 1.4, col: [0.62, 0.36, 0.22], a: 0.10 },
    { t0: tapVerse[0] * T + 0.4, t1: 0.80 * T, n: 34, o: (t, r) => [MOULE + (r() - 0.5) * 0.6, YM, (r() - 0.5) * 0.5], v: (t, r) => [(r() - 0.5) * 0.25, 0.25, 0.1 * r()], vie: 2.2, r0: 0.08, r1: 0.48, monte: 0.42, frein: 1.8, col: [0.6, 0.5, 0.44], a: 0.15 },
    { t0: 0, t1: T, n: 54, o: (t, r) => [XR + (r() - 0.5) * 0.5, 1.72, (r() - 0.5) * 0.8], v: (t, r) => [(r() - 0.5) * 0.3, -1.7, (r() - 0.35) * 0.7], vie: 1.3, r0: 0.05, r1: 0.34, monte: 0.10, frein: 2.2, col: [0.55, 0.68, 0.82], a: 0.11 }];
  return {
    T, cible: [0.42, 1.58, -0.05], ech: 0.0119, fixe: F.fini(), mobile: G.fini(), sol, neon: [2.344, -2.8], cle: { dir: [-0.42, 0.86, 0.46], col: [3.3, 3.45, 3.7] }, boite: [-9.4, 10.2, 4.1, -3.4, 3.4], teinte: [0.020, 0.030, 0.044], expo: 1.0, froid: cuivre ? [0.66, 0.30, 0.15] : [0.30, 0.31, 0.33],
    flaques: new Float32Array([-3.4, 0.2, 3.0, 0.75, 0.1, 0.1, 2.6, 0.9, MOULE + 0.1, 0.2, 2.5, 0.9, 6.4, 0.2, 2.8, 0.85, -7.6, 0.2, 2.6, 0.6, 0.13, 0, 0, 0]),
    etincelles: etincelles(T, [...coule(MOULE, YM + 0.02, tapVerse, 340), ...coule(ROB[0] + 0.2, 1.46, tapFour, 170), ...chutes], appui), fumees: fumees(T, vapeurs), pose,
  };
}
