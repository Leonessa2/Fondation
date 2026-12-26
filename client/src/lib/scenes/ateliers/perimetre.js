// Périmètre : la batterie du rempart, la nuit. Trois canons en ligne sur le mur de la colonie. Un obus monte de la soute, un refouloir le pousse dans la culasse,
// la tourelle se pointe ; le projecteur a trouvé la horde, qui charge. Les trois pièces tirent coup sur coup ; l'éclair montre toute la plaine, la horde
// disparaît dans le feu. Puis la douille brûlante redescend par le même chemin. Cycle de 18 s. Les bêtes sont les Grouillants du replay (outils/grouillant.mjs).
import { Forge, mat, v3 } from './forge.js';
import { peindreSol } from './hall.js';
import { cl, doux, etincelles, fumees, hasard, mix, ph, souple } from './gestes.js';
import { roche } from './roche.js';
import { GROUILLANT } from './grouillant.js';
import { fleur } from './embleme.js';
import { M } from './matieres.js';

const T = 18, TAU = 2 * Math.PI, D = Math.PI / 180, BETA = 22 * D, L0 = mat.ry(-BETA), W = (x, y, z) => mat.pt(L0, [x, y, z]); // le mur, en biais : x le long du mur, z vers la colonie
const PT = 6.6, KS = [-1, 0, 1], DEC = [-0.34, 0, 0.42], FEU = 9; // l'écart des pièces, leur décalage, le tir
const HA = 1.60, XT = 0.15, PSL = 30 * D, SOL = -1.5; // l'axe du canon, son tourillon, le cap de chargement, la plaine
const XF = -1.30, LO = 1.30, XP = -2.42, LP = 0.86, BASY = -1.15; // la culasse, l'obus, le milieu de la trappe et sa demi-longueur, le plateau en bas
const HORS = mat.mul(mat.pos(0, -9, 0), mat.ech(0, 0, 0)), I = mat.pos(0, 0, 0);
const tremble = (t, t0, f, a) => (t < t0 ? 0 : Math.exp(-(t - t0) * f) * Math.sin((t - t0) * a));

// ── les coups : où tombe chaque obus (x, z), son rayon
const COUPS = [[-2.4, -7.3, 2.3], [2.7, -7.0, 2.6], [8.2, -7.2, 2.5]];
const cap = (k) => { const [x, z] = COUPS[k], dx = x - KS[k] * PT, d = Math.hypot(dx, z); return { psi: Math.atan2(-z, dx), site: -Math.atan2(HA - SOL - 0.2, d - 0.1), d }; };
const CAPS = [0, 1, 2].map(cap);
const VOL = 0.14; // le temps de vol

// ── la horde
const POSES = GROUILLANT.p.length, ECHB = 0.50, PASM = 0.94 * ECHB, PASC = 1.19 * ECHB, CHARGE = 7.2, VM = 0.62, VC = 2.5;
const BETES = (() => {
  const q = hasard(3391), L = []; let n = 0; while (L.length < 27 && n++ < 9000) { const x = -4.2 + 15.5 * q(), z = -9.2 + 4.1 * q(); if (L.some((b) => Math.hypot((b.x - x) * 1.35, b.z - z) < 0.98)) continue; L.push({ x, z }); }
  for (const b of L) { let m = 9e9; COUPS.forEach(([x, z], k) => { const d = Math.hypot(b.x - x, b.z - z); if (d < m) { m = d; b.k = k; b.d = d; } }); b.td = FEU + DEC[b.k] + VOL + 0.02 + b.d * 0.045; const [x, z] = COUPS[b.k], a = Math.atan2(b.z - z, b.x - x) + (q() - 0.5) * 0.5, f = 3.6 / (0.8 + b.d); b.v = [Math.cos(a) * f, 3.6 + 2.6 * q() + (2 - Math.min(2, b.d)) * 0.8, Math.sin(a) * f]; b.w = [(q() - 0.5) * 9, (q() - 0.5) * 9]; b.f = q(); b.s = 0.92 + 0.22 * q(); b.o = (q() - 0.5) * 0.3; b.r = (q() - 0.5) * 0.55; }
  return L;
})();
/** Une bête à l'instant t : sa place, son allure. */
function bete(b, t) {
  if (t > T - 3.6) t -= T; const deb = CHARGE + b.r * 0.6; if (t > b.td + 1.6) return null;
  const dist = (s) => (s < deb ? -(deb - s) * VM : s < deb + 0.5 ? (s - deb) * VM + ((VC - VM) * (s - deb) ** 2) / 1 : 0.5 * VM + (VC - VM) * 0.25 + (s - deb - 0.5) * VC), fin = dist(b.td), d = dist(Math.min(t, b.td)) - fin, x = b.x + 0.12 * Math.sin(d * 1.3 + b.f * 6), lac = b.o - 0.14 * Math.cos(d * 1.3 + b.f * 6);
  if (t < b.td) { const c = t > deb + 0.1, p = ((((d / (c ? PASC : PASM)) / b.s + b.f) % 1) + 1) % 1; return { x, y: SOL, z: b.z + d, lac, pose: Math.floor(p * 8) % 8 + (c ? 8 : 0), feu: 0, rx: 0, rz: c ? 0.03 * Math.sin(p * TAU) : 0 }; }
  const s = t - b.td, y = SOL + 0.05 + b.v[1] * s - 4.6 * s * s; if (y < SOL - 0.1) return null; return { x: x + b.v[0] * s, y, z: b.z + b.v[2] * s, lac: lac + b.w[1] * 0.3 * s, pose: 16 + Math.min(3, Math.floor(s * 9)), feu: 0.23 * cl(0.3 + s * 2), rx: b.w[0] * s, rz: b.w[1] * s };
}
const PEAUX = [M.bpeau, M.bchitine, M.bcorne, M.bglande, M.orange];
function sculpteBete(G, pose) {
  const { pas, m, e, i, p } = GROUILLANT, S = m.map(() => [0, 0, 0]); p[pose].forEach((c, k) => { let a = 0; c.forEach((d, v) => { a += d; S[v][k] = a / pas; }); });
  // un angle vif garde ses deux faces : chaque point reprend la normale des triangles voisins qui lui ressemblent
  const n = i.length / 3, FN = [], par = S.map(() => []); for (let t = 0; t < n; t++) { const [a, b, c] = [S[i[t * 3]], S[i[t * 3 + 1]], S[i[t * 3 + 2]]]; FN.push(v3.cross(v3.sub(b, a), v3.sub(c, a))); for (let k = 0; k < 3; k++) par[i[t * 3 + k]].push(t); }
  const U = FN.map((f) => v3.nrm(f)), vu = new Map(); for (let t = 0; t < n; t++) { const s = [0, 1, 2].map((k) => { const v = i[t * 3 + k]; let N = [0, 0, 0]; for (const o of par[v]) if (v3.dot(U[o], U[t]) > 0.55) N = v3.add(N, FN[o]); N = v3.nrm(N); const c = v + '/' + N.map((x) => Math.round(x * 12)); if (!vu.has(c)) { G.en(PEAUX[m[v]] ?? M.bpeau); vu.set(c, G.sommet(S[v], N, e[v] / 63)); } return vu.get(c); }); G.tri(...s); }
}

// ── la plaine : relief, vieux cratères
const CRAT = [[5.4, -5.0, 0.8, 0.22], [0.2, -5.0, 0.7, 0.18], [5.5, -8.6, 1.0, 0.26], [10.9, -5.2, 0.8, 0.2], [2.7, -7.0, 1.6, 0.42], [-2.4, -7.3, 1.4, 0.36], [8.2, -7.2, 1.5, 0.40], [5.6, -11.2, 1.1, 0.26], [12.4, -9.6, 1.2, 0.26], [0.6, -11.4, 1.0, 0.2]];
const relief = (() => { const q = hasard(515), N = 64, g = Array.from({ length: N * N }, () => q()), v = (x, y) => { const i = Math.floor(x), j = Math.floor(y), u = doux(x - i), w = doux(y - j), a = (p, r) => g[(((r % N) + N) % N) * N + (((p % N) + N) % N)]; return mix(mix(a(i, j), a(i + 1, j), u), mix(a(i, j + 1), a(i + 1, j + 1), u), w); };
  return (x, z) => { let y = (v(x * 0.42 + 5, z * 0.42) - 0.5) * 0.62 + (v(x * 1.1, z * 1.1) - 0.5) * 0.24 + (v(x * 2.6 + 9, z * 2.6) - 0.5) * 0.10 + (v(x * 6 + 3, z * 6) - 0.5) * 0.035; for (const [a, b, r, h] of CRAT) { const d = Math.hypot(x - a, z - b) / r; if (d < 1.6) y += h * (d < 1 ? -(1 - d * d) * 1.0 + 0.32 * d ** 6 : 0.32 * (1 - doux((d - 1) / 0.6))); } return y; }; })();

export function perimetre() {
  const F = new Forge(), G = new Forge(); let np = 1; const noms = {}, N = (n) => (noms[n] ??= np++);
  F.m = L0; F.sur(0); // tout le décor se dessine dans le repère du mur
  const ZB = -2.45, ZE = -3.15; // le mur : bord intérieur, bord extérieur

  // ── le pont : des dalles percées d'une trappe par pièce
  F.en(M.sol); const quad = (P) => F.quad(...P.map(([x, z]) => F.sommet([x, 0, z], [0, 1, 0], 0))), TR = 0.31; // demi-largeur de la trappe
  for (const k of [-2, ...KS, 2]) { const x0 = k * PT - PT / 2, x1 = x0 + PT, C = [[x0, 7], [x1, 7], [x1, ZB], [x0, ZB]]; if (Math.abs(k) > 1) { quad(C); continue; }
    const R = mat.mul(mat.pos(k * PT, 0, 0), mat.ry(PSL)), T0 = [[XP - LP, TR], [XP + LP, TR], [XP + LP, -TR], [XP - LP, -TR]].map(([a, b]) => { const p = mat.pt(R, [a, 0, b]); return [p[0], p[2]]; }); for (let i = 0; i < 4; i++) { const j = (i + 1) % 4; quad([C[i], C[j], T0[j], T0[i]]); } }

  // ── le mur : dalles épaisses, créneaux devant chaque pièce
  const bloc = (x0, x1, h, z0 = ZE, z1 = ZB, m = M.blindage) => F.en(m).boite([(x0 + x1) / 2, h / 2 - 0.9, (z0 + z1) / 2], [(x1 - x0) / 2 - 0.012, h / 2 + 0.9, (z1 - z0) / 2], 0.05);
  for (const k of [-2, ...KS, 2]) { const x = k * PT; bloc(x - 2.9, x - 0.15, 0.56); bloc(x - 0.15, x + 2.75, -0.04, ZE + 0.06, ZB - 0.03, M.canon); bloc(x + 2.75, x + PT - 2.9, 0.56);
    for (const a of [-0.15, 2.75]) F.en(M.ambre).boite([x + a, 0.30, (ZE + ZB) / 2], [0.055, 0.30, (ZB - ZE) / 2 + 0.035], 0.018); F.en(M.danger).boite([x + 1.3, 0.004, ZB + 0.10], [1.38, 0.006, 0.05], 0.002);
    for (const [a, b] of [[-2.9, -0.25], [2.85, PT - 2.9]]) { const c = x + (a + b) / 2, l = (b - a) / 2 - 0.12; F.en(M.nuit).boite([c, 0.30, ZB + 0.012], [l, 0.15, 0.014], 0.01); F.en(M.neon).boite([c, 0.085, ZB + 0.012], [l, 0.010, 0.008], 0.003); for (const s of [-1, 1]) F.en(M.acier).vis([c + s * (l + 0.05), 0.48, ZB], 0.020, 'z'); }
    for (let j = 0; j < 4; j++) F.en(M.canon).boite([x - 2.6 + j * 0.72, 0.565, (ZE + ZB) / 2], [0.20, 0.012, 0.20], 0.006); }

  // ── les traverses blindées entre les pièces, en gradins comme un vieux fort
  for (const k of [-1, 0, 1]) F.dans([(k + 0.5) * PT + 0.35, 0, 0], () => { F.en(M.blindage).boite([0, 0.42, -0.95], [0.46, 0.42, 1.46], 0.07, [0.9, 0.97]).boite([0, 0.98, -1.35], [0.36, 0.20, 0.98], 0.06, [0.85, 0.94]); F.en(M.nuit).boite([0, 0.40, 0.505], [0.30, 0.26, 0.02], 0.02); F.en(M.ouies).boite([0, 0.40, 0.528], [0.24, 0.20, 0.006], 0.004); F.en(M.ambre).boite([0, 0.86, 0.34], [0.38, 0.030, 0.05], 0.012); });

  // ── sous chaque pièce : la couronne de pointage et la soute
  for (const k of KS) F.dans([k * PT, 0, 0], () => {
    F.en(M.nuit).tour([0, 0, 0], [[0, 0], [1.56, 0], [1.50, 0.10], [1.42, 0.13], [0, 0.13]], { seg: 72, ch: 0.02 }); F.en(M.acier); for (let i = 0; i < 72; i++) F.dans([0, 0, 0], [0, (i / 72) * TAU, 0], () => F.pave([1.385, 0.155, 0], [0.028, 0.030, 0.032], 0.008)); for (let i = 0; i < 24; i++) F.dans([0, 0, 0], [0, ((i + 0.5) / 24) * TAU, 0], () => F.vis([1.475, 0.105, 0], 0.022));
    F.dans([0, 0, 0], [0, PSL, 0], () => { const y0 = -2.6; for (const s of [-1, 1]) { F.en(M.nuit).boite([XP, y0 / 2 - 0.03, s * (TR + 0.03)], [LP + 0.05, -y0 / 2 - 0.05, 0.03], 0.006).boite([XP + s * (LP + 0.03), y0 / 2 - 0.03, 0], [0.03, -y0 / 2 - 0.05, TR], 0.006); F.en(M.neon).boite([XP, -0.34, s * (TR - 0.004)], [LP * 0.86, 0.016, 0.004], 0.002);
        F.en(M.ambre).boite([XP, 0.014, s * (TR + 0.055)], [LP + 0.11, 0.022, 0.050], 0.010).boite([XP + s * (LP + 0.055), 0.014, 0], [0.050, 0.022, TR], 0.010); } F.en(M.danger).boite([XP, 0.004, TR + 0.18], [LP + 0.18, 0.004, 0.055], 0.002).boite([XP, 0.004, -TR - 0.18], [LP + 0.18, 0.004, 0.055], 0.002); F.en(M.noir).boite([XP, y0, 0], [LP, 0.03, TR], 0.01); }); });

  // ── sur le pont : balises, coffrets, caniveau
  const FEUX = []; for (const k of KS) for (const [x, z] of [[-1.75, -1.55], [1.25, 1.65]]) FEUX.push([k * PT + x, z]); for (const [x, z] of FEUX) F.en(M.canon).cyl([x, 0.06, z], 0.085, 0.06);
  G.m = L0; G.sur(N('feux')).en(M.orange); for (const [x, z] of FEUX) G.cyl([x, 0.165, z], 0.052, 0.046, { ch: 0.012, seg: 16 }); G.m = mat.pos(0, 0, 0);

  // ── la plaine
  { const X0 = -13, X1 = 20, Z1 = -20, nx = 200, nz = 104; F.en(M.terre); const P = [], brule = (x, z) => { let b = 0; for (const [u, w, r] of CRAT) { const d = Math.hypot(x - u, z - w) / r, a = Math.atan2(z - w, x - u); b = Math.max(b, 1.18 - d + 0.13 * Math.sin(a * 7 + u) + 0.10 * Math.sin(a * 13 + w)); } return cl(b); }; for (let j = 0; j <= nz; j++) for (let i = 0; i <= nx; i++) { const x = X0 + ((X1 - X0) * i) / nx, z = ZE + 0.02 + ((Z1 - ZE) * j) / nz, e = 0.05, h = relief(x, z), a = (relief(x + e, z) - h) / e, b = (relief(x, z + e) - h) / e; P.push(F.sommet([x, SOL + h, z], v3.nrm([-a, 1, -b]), brule(x, z))); }
    for (let j = 0; j < nz; j++) for (let i = 0; i < nx; i++) { const a = j * (nx + 1) + i; F.quad(P[a], P[a + 1], P[a + nx + 2], P[a + nx + 1]); }
    const q = hasard(88); for (let i = 0; i < 420; i++) { const x = X0 + 2 + q() * 28, z = -4 - q() * 14, r = 0.035 + (i < 70 ? 0.62 : 0.16) * q() ** 3; if (r > 0.10 && BETES.some((b) => Math.abs(b.x - x) < r * 1.4 + 0.42 && z < b.z + r + 0.8)) continue; F.en(M.terre).dans([x, SOL + relief(x, z) + r * 0.2, z], [0, q() * 6, 0], () => roche(F, r, 900 + i, [1.3, 0.7, 1])); }
    // les hérissons d'acier au pied du mur
    for (const [x, z] of [[-3.8, -4.7], [-1.2, -4.5], [1.4, -4.6], [3.7, -4.5], [6.6, -4.6], [9.2, -4.4], [12.0, -4.6]]) F.dans([x, SOL + relief(x, z) + 0.26, z], [0.2, x * 3, 0.3], () => { for (const r of [[0, 0, 0.78], [0, 1.57, 0.78], [0.78, 0.8, 0]]) F.dans([0, 0, 0], r, () => { F.en(M.rouille).boite([0, 0, 0.035], [0.46, 0.045, 0.012], 0.006).boite([0, 0.035, 0], [0.46, 0.012, 0.045], 0.006); }); }); }
  F.m = mat.pos(0, 0, 0);
  // le sol peint suit le mur : la peinture d'un pont droit, tournée
  const sol = (() => { const RL = [-13, -3, 26, 10.4], S = peindreSol({ rect: RL, zones: [], caniveaux: [[-13, 2.55, 26, 0.16]], traces: [[-12, 1.9, 12, 1.9, 0.14]] }), R = [-12, -8, 26, 17], K = 100, tourne = (de, fond) => { const c = document.createElement('canvas'); c.width = R[2] * K; c.height = R[3] * K; const g = c.getContext('2d'); g.fillStyle = fond; g.fillRect(0, 0, c.width, c.height); g.translate(-R[0] * K, -R[1] * K); g.rotate(BETA); g.drawImage(de, RL[0] * K, RL[1] * K, RL[2] * K, RL[3] * K); return c; }; return { couleur: tourne(S.couleur, 'rgb(60,66,74)'), props: tourne(S.props, 'rgb(120,128,120)'), rect: R }; })();

  // ── une pièce d'artillerie ; repère du canon : x vers la bouche, origine au milieu de la couronne
  const X = { axe: 'x' };
  KS.forEach((k, j) => {
    { const g = G.sur(N('af' + j)).marque(0); g.en(M.canon).cyl([0, 0.20, 0], 1.33, 0.055, { seg: 72 }); g.en(M.blindage).cyl([0, 0.275, 0], 1.20, 0.035, { seg: 64 });
      for (const s of [-1, 1]) { g.en(M.ambre).dans([0, 0, s * 0.70], () => g.profil([[-0.98, 0.29], [0.98, 0.29], [0.62, 1.62], [0.34, 1.92], [-0.06, 1.92], [-0.34, 1.62], [-0.92, 0.78]], 0.075, 0.03)); g.en(M.nuit).dans([0, 0, s * 0.782], () => g.profil([[-0.70, 0.42], [0.66, 0.42], [0.48, 1.12], [-0.44, 1.12], [-0.70, 0.74]], 0.010, 0.006)); g.en(M.acier).cyl([XT, HA, s * 0.80], 0.22, 0.05, { axe: 'z', seg: 32 }).couronne([XT, HA, s * 0.85], 0.16, 8, 0.018, 'z', s); g.en(M.poli).cyl([XT, HA, s * 0.86], 0.075, 0.02, { axe: 'z' });
        // le bouclier : flancs, joues inclinées, toit
        g.en(M.blindage).dans([0, 0, s * 1.16], () => g.profil([[-0.42, 0.36], [1.12, 0.36], [1.34, 0.78], [1.02, 2.10], [0.00, 2.28], [-0.62, 1.86], [-0.62, 0.70]], 0.055, 0.03)); for (const [a, b] of [[-0.48, 0.80], [-0.48, 1.72], [1.10, 0.62], [0.92, 1.94], [0.05, 2.10]]) g.en(M.acier).vis([a, b, s * 1.215], 0.026, 'z', s);
        g.en(M.nuit).dans([0, 0, s * 1.218], () => g.profil([[0.28, 0.62], [1.06, 0.62], [1.14, 0.80], [0.98, 1.40], [0.28, 1.40]], 0.008, 0.006)); g.en(M.ouies).boite([0.68, 0.98, s * 1.228], [0.27, 0.24, 0.006], 0.004);
        g.dans([1.19, 0, s * 0.80], () => { g.en(M.blindage).dans([0, 1.42, 0], [0, 0, 0.235], () => g.boite([0, 0, 0], [0.055, 0.70, 0.34], 0.03)).dans([0.04, 0.57, 0], [0, 0, -0.48], () => g.boite([0, 0, 0], [0.055, 0.24, 0.34], 0.03)); }); g.en(M.ambre).boite([1.10, 1.6, s * 0.43], [0.10, 0.46, 0.035], 0.012); }
      g.en(M.blindage).dans([0.46, 2.18, 0], [0, 0, -0.17], () => g.boite([0, 0, 0], [0.56, 0.045, 1.13], 0.025)); g.en(M.canon).dans([0.38, 2.245, 0.52], [0, 0, -0.17], () => { g.cyl([0, 0, 0], 0.24, 0.045, { seg: 32 }).en(M.acier).couronne([0, 0.04, 0], 0.19, 8, 0.016); }); g.en(M.nuit).dans([0.62, 2.20, -0.45], [0, 0, -0.17], () => g.boite([0, 0.07, 0], [0.18, 0.07, 0.14], 0.03).en(M.cyan).boite([0.182, 0.07, 0], [0.004, 0.03, 0.09], 0.002));
      g.en(M.nuit).boite([-0.86, 0.42, 0.95], [0.26, 0.12, 0.16], 0.03); g.en(M.canon).cyl([-0.86, 0.62, 0.95], 0.10, 0.09, { seg: 24 }); g.en(M.nuit).boite([-0.86, 0.42, -0.95], [0.26, 0.12, 0.16], 0.03); g.en(M.poli).cyl([0.45, 0.86, 0], 0.07, 0.42, { axe: 'z' });
      // la fleur de lys, peinte sur le flanc tourné vers nous
      if (j === 1) g.dans([-0.16, 1.52, 1.2155], () => fleur(g, 0.34, M.clair, { e: 0.02, chant: 0.002 })); }
    { const g = G.sur(N('be' + j)); g.en(M.canon).tour([0, 0, 0], [[0.375, -0.42], [0.50, -0.42], [0.50, 0.32], [0.43, 0.42], [0.43, 1.50], [0.375, 1.50]], { ...X, seg: 48, ch: 0.02 }); g.en(M.ambre).bague([1.42, 0, 0], 0.455, 0.38, 0.05, { ...X, seg: 48 }).bague([-0.36, 0, 0], 0.52, 0.38, 0.04, { ...X, seg: 48 }); g.en(M.acier).cyl([0, 0, 0], 0.17, 0.70, { axe: 'z', seg: 32 });
      for (const [y, z] of [[0.52, 0.20], [0.52, -0.20], [-0.54, 0]]) { g.en(M.blindage).cyl([0.36, y, z], 0.125, 0.74, { ...X, seg: 28 }); for (const x of [-0.30, 0.95]) g.en(M.canon).cyl([x, y, z], 0.142, 0.045, { ...X, seg: 28 }); } }
    { const g = G.sur(N('tu' + j)), bx = XF - XT; // le tube recule dans son berceau ; son origine est au tourillon
      g.en(M.acier).tour([0, 0, 0], [[0.20, bx], [0.47, bx], [0.53, bx + 0.07], [0.53, bx + 0.62], [0.47, bx + 0.70], [0.20, bx + 0.70], [0.20, bx]], { ...X, seg: 8, de: TAU / 16, ch: 0.02 }); g.en(M.poli).tour([0, 0, 0], [[0.185, bx + 0.9], [0.185, bx - 0.012], [0.33, bx - 0.012], [0.33, bx + 0.02]], { ...X, seg: 40, ch: 0.01 }); g.en(M.noir).cyl([bx + 0.75, 0, 0], 0.19, 0.02, { ...X, seg: 32 }); g.en(M.ambre).boite([bx + 0.35, 0.502, 0], [0.22, 0.012, 0.12], 0.006);
      g.en(M.canon).tour([0, 0, 0], [[0.365, bx + 0.6], [0.365, 1.75], [0.32, 1.98]], { ...X, seg: 48, ch: 0.02 }); g.en(M.chaud).tour([0, 0, 0], [[0.322, 1.96], [0.295, 2.9], [0.265, 4.02]], { ...X, seg: 48, ch: 0.01 }); for (const x of [2.05]) g.en(M.acier).bague([x, 0, 0], 0.335, 0.26, 0.05, { ...X, seg: 48 });
      // le frein de bouche : deux chambres ouvertes sur les côtés
      g.en(M.blindage).bague([4.05, 0, 0], 0.36, 0.17, 0.055, { ...X, seg: 40 }).bague([4.34, 0, 0], 0.37, 0.17, 0.045, { ...X, seg: 40 }).bague([4.62, 0, 0], 0.36, 0.17, 0.055, { ...X, seg: 40 }); for (const s of [-1, 1]) g.en(M.blindage).boite([4.33, s * 0.27, 0], [0.30, 0.07, 0.16], 0.02); g.en(M.noir).cyl([4.33, 0, 0], 0.175, 0.30, { ...X, seg: 24 });
      for (const [y, z] of [[0.52, 0.20], [0.52, -0.20], [-0.54, 0]]) { g.en(M.poli).cyl([-0.62, y, z], 0.060, 0.34, { ...X, seg: 18 }); g.en(M.acier).boite([bx + 0.42, y * 0.97, z], [0.10, 0.10, 0.095], 0.02); } }
    { const g = G.sur(N('cu' + j)); // la culasse : une porte ronde sur sa charnière, du côté opposé à nous
      g.en(M.acier).cyl([-0.085, 0, 0.42], 0.34, 0.075, { ...X, seg: 48 }).couronne([-0.165, 0, 0.42], 0.27, 8, 0.024, 'x', -1); g.en(M.poli).cyl([0.03, 0, 0.42], 0.17, 0.05, { ...X, seg: 40 }); g.en(M.ambre).cyl([-0.18, 0, 0.42], 0.10, 0.03, { ...X, seg: 24 }).boite([-0.19, 0.0, 0.62], [0.025, 0.035, 0.19], 0.01); g.en(M.canon).boite([-0.085, 0, 0.05], [0.06, 0.16, 0.13], 0.02).cyl([-0.05, 0, 0], 0.065, 0.24, { seg: 20 }); }
    // ── le monte-charge : plateau en berceau, colonne, refouloir ; repère : milieu du plateau, sur l'axe de l'obus
    { const g = G.sur(N('pl' + j)); const c = []; for (let i = 0; i <= 14; i++) { const a = -Math.PI / 2 + ((i / 14) - 0.5) * 2.1; c.push([0.20 * Math.cos(a), 0.20 * Math.sin(a)]); } for (let i = 14; i >= 0; i--) { const a = -Math.PI / 2 + ((i / 14) - 0.5) * 2.1; c.push([0.245 * Math.cos(a), 0.245 * Math.sin(a)]); } g.en(M.usine).dans(mat.base([0, 0, 1], [0, 1, 0], [-1, 0, 0], [0, 0, 0]), () => g.profil(c, 0.78, 0.008));
      g.en(M.nuit).boite([0, -0.285, 0], [0.76, 0.040, 0.20], 0.015); for (const s of [-1, 1]) { g.en(M.ambre).boite([0, -0.20, s * 0.245], [0.80, 0.055, 0.025], 0.010); g.en(M.poli).boite([0, -0.137, s * 0.245], [0.80, 0.010, 0.016], 0.004); } g.en(M.canon).cyl([0, -0.36, 0], 0.16, 0.04, { seg: 28 }); }
    { const g = G.sur(N('co' + j)); g.en(M.poli).cyl([0, -1.5, 0], 0.095, 1.5, { seg: 28 }); const h = G.sur(N('ch' + j)); h.en(M.canon).cyl([0, -1.5, 0], 0.135, 1.5, { seg: 28 }).en(M.ambre).bague([0, -0.03, 0], 0.155, 0.10, 0.03, { seg: 28 }); }
    { const g = G.sur(N('re' + j)); g.en(M.ambre).boite([0, 0.0, 0], [0.055, 0.12, 0.17], 0.02); for (const s of [-1, 1]) g.en(M.canon).boite([0, -0.075, s * 0.245], [0.085, 0.055, 0.030], 0.012).boite([0, -0.02, s * 0.19], [0.045, 0.045, 0.05], 0.01); const h = G.sur(N('nz' + j)); h.en(M.canon).cyl([0.05, 0, 0], 0.115, 0.025, { ...X, seg: 24 }); G.sur(N('ti' + j)).en(M.poli).cyl([0.5, 0, 0], 0.045, 0.5, { ...X, seg: 18 }); }
    for (const s of [0, 1]) { const g = G.sur(N('tr' + j + s)).marque(50); const u = s ? 1 : -1; g.en(M.blindage).boite([u * LP / 2, -0.028, 0], [LP / 2 - 0.004, 0.024, TR - 0.004], 0.010); g.en(M.danger).boite([u * 0.09, -0.002, 0], [0.06, 0.003, TR - 0.03], 0.002); for (const w of [-1, 1]) g.en(M.acier).vis([u * (LP - 0.10), -0.004, w * (TR - 0.09)], 0.016); }
    { const g = G.sur(N('ob' + j)).marque(36); g.en(M.laiton).tour([0, 0, 0], [[0, 0], [0.172, 0], [0.172, 0.035], [0.158, 0.05], [0.158, 0.075], [0.168, 0.09], [0.165, 0.74], [0, 0.74]], { ...X, seg: 40, ch: 0.006 }); g.en(M.nuit).tour([0, 0, 0], [[0.150, 0.74], [0.158, 0.76], [0.158, 0.92], [0.138, 1.08], [0.095, 1.20], [0.04, 1.28], [0, 1.30]], { ...X, seg: 40, ch: 0.004 }); g.en(M.cuivre).bague([0.80, 0, 0], 0.164, 0.14, 0.020, { ...X, seg: 40 }); g.en(M.ambre).bague([0.93, 0, 0], 0.1595, 0.13, 0.022, { ...X, seg: 40 }); g.en(M.acier).cyl([-0.002, 0, 0], 0.05, 0.004, { ...X, seg: 20 }); }
    { const g = G.sur(N('do' + j)); g.en(M.chaud).tour([0, 0, 0], [[0, 0], [0.172, 0], [0.172, 0.035], [0.158, 0.05], [0.158, 0.075], [0.168, 0.09], [0.165, 0.74], [0.145, 0.74], [0.145, 0.10], [0, 0.10]], { ...X, seg: 40, ch: 0.006 }); }
  });
  // ── le projecteur, sur la traverse
  const PRJ = [0.5 * PT + 0.35, 1.18, -1.35]; F.sur(0); F.dans(L0, () => { F.en(M.canon).cyl([PRJ[0], 1.21, PRJ[2]], 0.20, 0.035, { seg: 32 }); });
  { const g = G.sur(N('pr')); g.en(M.nuit).cyl([0, 0.05, 0], 0.17, 0.03, { seg: 32 }); for (const s of [-1, 1]) g.en(M.ambre).boite([0, 0.24, s * 0.245], [0.055, 0.22, 0.022], 0.01); g.boite([0, 0.07, 0], [0.055, 0.025, 0.25], 0.01); const h = G.sur(N('pt')); h.en(M.blindage).tour([0, 0, 0], [[0, -0.24], [0.12, -0.22], [0.20, -0.08], [0.225, 0.10], [0.225, 0.17], [0.20, 0.17], [0.19, 0.10], [0, 0.10]], { ...X, seg: 40, ch: 0.008 }); h.en(M.neon).cyl([0.115, 0, 0], 0.185, 0.006, { ...X, seg: 40 }); h.en(M.acier).cyl([0, 0, 0], 0.035, 0.27, { axe: 'z' }); }
  BETES.forEach((b, i) => { for (let p = 0; p < POSES; p++) sculpteBete(G.sur(N('b' + i + '/' + p)).marque(60 + i), p); });
  if (np > 1020) throw new Error('trop de pièces : ' + np);

  // ── les temps d'une pièce, t : son propre temps
  const MONTE = [0.15, 1.9], POUSSE = [2.3, 2.75], FERME = [3.05, 3.35], BAISSE = [3.45, 4.5], CLOS = [4.45, 4.85], VISE = [3.9, 6.4], RENTRE = [10.7, 12.5], OUVRE = [11.5, 12.0], REMONTE = [12.0, 13.2], DEFERME = [12.95, 13.25], SORT = [13.35, 13.68], REDESC = [14.15, 15.5];
  const haut = (t) => (t < 8 ? souple(ph(t, ...MONTE)) * (1 - souple(ph(t, ...BAISSE))) : souple(ph(t, ...REMONTE)) * (1 - souple(ph(t, ...REDESC)))), trappe = (t) => (t < 8 ? ph(t, ...CLOS) ** 1.6 : 1 - souple(ph(t, ...OUVRE))), porte = (t) => (t < 8 ? 1 - ph(t, ...FERME) ** 1.7 : souple(ph(t, ...DEFERME)));
  const recul = (t) => { const d = t - FEU; return d < 0 ? 0 : d < 0.07 ? 0.78 * (1 - (1 - d / 0.07) ** 2) : 0.78 * (1 - souple(ph(d, 0.12, 1.25))); }, vise = (t) => souple(ph(t, ...VISE)) * (1 - souple(ph(t, ...RENTRE)));
  const FROID = [0.80, 0.90, 1], CHAUD = [1, 0.62, 0.30], FEUC = [1, 0.50, 0.16], cle = { dir: [-0.42, 0.80, 0.42], col: [2.6, 2.9, 3.4] }, teinte = [0.014, 0.022, 0.034], brume = [0.030, 0.007], flaques = new Float32Array(24);
  const site = (j, t) => CAPS[j].site * souple(ph(vise(t), 0.55, 1)); // le canon ne s'incline qu'une fois passé au-dessus des traverses
  const bouche = (j, t) => { const c = CAPS[j], u = vise(t), a = mix(PSL, c.psi, u), s = site(j, t), B = mat.mul(L0, mat.mul(mat.pos(KS[j] * PT, 0, 0), mat.ry(a))); return { A: B, C: mat.mul(B, mat.mul(mat.pos(XT, HA, 0), mat.rz(s))) }; };
  const BOUCHES = [0, 1, 2].map((j) => { const { C } = bouche(j, 8); return { p: mat.pt(C, [4.75, 0, 0]), d: mat.dir(C, [1, 0, 0]), c: [mat.dir(C, [0, 0, 1]), mat.dir(C, [0, 0, -1])] }; }), IMP = COUPS.map(([x, z]) => W(x, SOL + 0.15, z));

  function pose(s, E) {
    const t = s, eclat = Math.max(...DEC.map((d, j) => { const u = t - FEU - d; return u < 0 ? 0 : (j === 1 ? 1 : 0.7) * Math.exp(-u * 11); })), boum = DEC.map((d) => { const u = t - FEU - d - VOL; return u < 0 ? 0 : Math.min(1, u / 0.04) * Math.exp(-u * 2.3); }), braise = DEC.map((d) => { const u = t - FEU - d - VOL; return u < 0 ? 0 : ph(u, 0, 0.3) * Math.exp(-u * 0.55) * (1 - ph(t, 16, 17.6)); }), B = Math.max(...boum);
    const alerte = souple(ph(t, 4.9, 5.6)) * (1 - souple(ph(t, 10.4, 11.2)));
    for (let i = 0; i < 3; i++) { cle.col[i] = [2.6, 2.9, 3.4][i] * (1 - 0.25 * alerte) + [6.2, 4.5, 2.8][i] * eclat; teinte[i] = [0.014, 0.022, 0.034][i] + [0.22, 0.11, 0.04][i] * (0.75 * B + 0.55 * eclat); } sc.expo = 1.10; brume[0] = 0.030 + 0.03 * eclat;
    // le projecteur balaie la plaine, trouve la horde et la suit
    const tt = t > 12 ? t - T : t, bal = (u) => [3.4 + 4.6 * Math.sin((u * TAU) / 9), -8.9 + 1.0 * Math.sin((u * TAU) / 4.5 + 1)], u = souple(ph(tt, 5.2, 6.6)) * (1 - souple(ph(t, 11, 13.5))), p0 = bal(t), z1 = mix(-11.2, -8.2, souple(ph(t, 7.2, 9))), px = mix(p0[0], 4.2, u), pz = mix(p0[1], z1, u), Pp = W(px, SOL, pz);
    const K = cle.dir, k0 = SOL / K[1]; flaques.set([W(-0.4, 0, 0)[0], W(-0.4, 0, 0)[2], 3.4, 0.80, W(PT, 0, 0)[0], W(PT, 0, 0)[2], 3.4, 0.75, W(-PT, 0, 0)[0], W(-PT, 0, 0)[2], 3.4, 0.6, Pp[0] - K[0] * k0, Pp[2] - K[2] * k0, 2.1, 1.5, W(5, 0, -8)[0], W(5, 0, -8)[2], 11, 0.16 + 0.9 * eclat, 0.05 + 0.20 * eclat, 0, 0, 0]);
    { const o = W(...PRJ), d = v3.sub(Pp, [o[0], o[1] + 0.42, o[2]]), a = Math.atan2(-d[2], d[0]), h = Math.hypot(d[0], d[2]), R = mat.mul(mat.pos(...o), mat.ry(a)), Q = mat.mul(R, mat.mul(mat.pos(0, 0.42, 0), mat.rz(Math.atan2(d[1], h)))); E.met(N('pr'), R).met(N('pt'), Q, [1.5]); const b = mat.pt(Q, [0.2, 0, 0]); E.trait(b, v3.mix(b, Pp, 0.96), 0.42, [0.55, 0.72, 1], 0.34, 3); E.halo(b, 0.55, [0.7, 0.85, 1], 1.1); }
    // les pièces
    KS.forEach((k, j) => {
      const tj = (((t - DEC[j]) % T) + T) % T, { A } = bouche(j, tj), r = recul(tj), d = tj - FEU, choc = d < 0 ? 0 : 0.035 * Math.exp(-d * 5) * Math.sin(d * 38), clac = 0.012 * tremble(tj, 2.72, 9, 50) + 0.010 * tremble(tj, FERME[1], 9, 60), A2 = mat.mul(A, mat.mul(mat.pos(-0.05 * (d < 0 ? 0 : ph(d, 0, 0.05) * Math.exp(-d * 4)) + clac, 0, 0), mat.rz(choc * 0.5)));
      const C2 = mat.mul(A2, mat.mul(mat.pos(XT, HA, 0), mat.rz(site(j, tj)))), Tu = mat.mul(C2, mat.pos(-r, 0, 0)), chaud = d < 0 ? 0 : 0.44 * ph(d, 0, 0.35) * Math.exp(-d * 0.40);
      E.met(N('af' + j), A2).met(N('be' + j), C2).met(N('tu' + j), Tu, [chaud, 2.0, 4.3]).met(N('cu' + j), mat.mul(Tu, mat.mul(mat.pos(XF - XT, 0, -0.42), mat.ry(2.05 * porte(tj)))));
      // la soute
      const S = mat.mul(L0, mat.mul(mat.pos(k * PT, 0, 0), mat.ry(PSL))), h = haut(tj), y = mix(BASY, HA, h) + 0.012 * tremble(tj, MONTE[1], 8, 40), P = mat.mul(S, mat.pos(XP, y, 0)), f = trappe(tj); E.met(N('pl' + j), P).met(N('co' + j), mat.mul(S, mat.pos(XP, y - 0.38, 0))).met(N('ch' + j), mat.mul(S, mat.pos(XP, Math.min(y - 0.42, mix(BASY - 0.4, 0.55, h)), 0)));
      for (const q of [0, 1]) E.met(N('tr' + j + q), mat.mul(S, mat.pos(XP + (q ? 1 : -1) * LP * 1.02 * (1 - f), -0.055 * (1 - ph(f, 0.9, 1)), 0)));
      const pousse = souple(ph(tj, ...POUSSE)) * (1 - souple(ph(tj, 2.82, 3.4))), nez = 0.62 * pousse, av = 1.24 * pousse, x0 = -0.70; E.met(N('re' + j), mat.mul(P, mat.pos(x0 + av, 0, 0))).met(N('nz' + j), mat.mul(P, mat.pos(x0 + 0.02 + av + nez, 0, 0))).met(N('ti' + j), mat.mul(P, mat.mul(mat.pos(x0 + av, 0, 0), mat.ech(0.05 + nez, 1, 1)))); // la tige sort du chariot, en télescope
      const av1 = 1.24 * souple(ph(tj, ...POUSSE)) + 0.62 * souple(ph(tj, ...POUSSE)); E.met(N('ob' + j), tj < 3.4 ? mat.mul(P, mat.pos(x0 + 0.10 + av1, 0, 0)) : HORS);
      const so = ph(tj, ...SORT), xd = mix(XF + 0.16, XP - 0.52, so < 1 ? 1 - (1 - so) ** 1.6 : 1) + 0.03 * Math.abs(tremble(tj, SORT[1], 9, 30)); E.met(N('do' + j), tj > DEFERME[0] && tj < 16 ? (tj < SORT[1] + 0.2 ? mat.mul(S, mat.pos(xd, HA, 0)) : mat.mul(P, mat.pos(xd - XP, 0, 0))) : HORS, [0.80 * Math.exp(-(tj - DEFERME[0]) * 0.22)]);
      // la bouche : l'éclair, puis les deux jets du frein
      if (d >= 0 && d < 0.30) { const b = BOUCHES[j], e = Math.exp(-d * 13), v = 1 - ph(d, 0.16, 0.30); E.trait(v3.add(b.p, v3.mul(b.d, -0.15)), v3.add(b.p, v3.mul(b.d, 2.0 + 5 * d)), 0.85, [1, 0.95, 0.85], 7 * v * (0.4 + e), 6); for (const c of b.c) { const q = v3.add(b.p, v3.mul(b.d, -0.42)); E.trait(q, v3.add(q, v3.mul(v3.nrm(v3.add(c, v3.mul(b.d, -0.25))), 1.3 + 3 * d)), 0.45, [1, 0.9, 0.8], 5 * v * (0.4 + e), 6); } E.halo(b.p, 2.6, [1, 0.72, 0.42], 7 * e); E.halo(b.p, 1.0, [1, 0.95, 0.85], 14 * e, 1); if (d < VOL) E.trait(v3.mix(b.p, IMP[j], cl(d / VOL - 0.55)), v3.mix(b.p, IMP[j], cl(d / VOL + 0.05)), 0.045, [1, 0.8, 0.5], 9); }
      const db = d - VOL; if (db >= 0 && db < 1.5) { const p = IMP[j], v = (1 - ph(db, 0.5, 1.5)) * ph(db, 0, 0.03), g = 1 - Math.exp(-db * 6); for (let i = 0; i < 6; i++) { const a = i * 1.05 + j, l = (i ? 1.0 : 1.9) + 1.7 * g * (0.7 + 0.3 * Math.sin(i * 7 + j)), o = v3.add(p, [Math.cos(a) * 0.35 * i * 0.25, 0, Math.sin(a) * 0.4]); E.trait(o, v3.add(o, [Math.cos(a) * 0.75 * l * (i ? 1 : 0.1), l, Math.sin(a) * 0.4 * l]), 0.45 + 0.75 * g, [1, 0.9, 0.8], (3.2 + 5 * Math.exp(-db * 8)) * v, 6); } E.halo(p, 3.4, [1, 0.55, 0.22], 5 * Math.exp(-db * 5)); E.halo(v3.add(p, [0, 0.4, 0]), 1.6, [1, 0.9, 0.7], 12 * Math.exp(-db * 11), 1); }
    });
    // la horde
    BETES.forEach((b, i) => { const q = bete(b, t); for (let p = 0; p < POSES; p++) E.met(N('b' + i + '/' + p), HORS); if (!q) return; const y = q.y + (q.feu ? 0 : relief(q.x, q.z)); E.met(N('b' + i + '/' + q.pose), mat.mul(L0, mat.mul(mat.pos(q.x, y, q.z), mat.mul(mat.ry(-Math.PI / 2 + q.lac), mat.mul(mat.rz(q.rz), mat.mul(mat.rx(q.rx), mat.ech(ECHB * b.s, ECHB * b.s, ECHB * b.s)))))), [q.feu, 0, 0, 1]); });
    // ce qui reste à brûler dans les cratères
    COUPS.forEach(([x, z], j) => { const f = braise[j]; if (f > 0.02) for (let i = 0; i < 4; i++) { const a = i * 1.9 + j * 2, r = 0.35 + 0.28 * i, o = W(x + Math.cos(a) * r, SOL + relief(x + Math.cos(a) * r, z + Math.sin(a) * r), z + Math.sin(a) * r); E.trait(o, [o[0], o[1] + [0.95, 0.5, 0.7, 0.36][i] * (0.45 + 0.55 * f), o[2]], [0.30, 0.17, 0.23, 0.14][i], [1, 0.8, 0.6], 2.2 * cl(f * 1.6), 4); } });
    // balises, lampes
    const bat = alerte * (0.5 + 0.5 * Math.sin((TAU * 27 * t) / T)) ** 2; E.met(N('feux'), I, [0.06 + 1.5 * bat]);
    E.lampe(W(-1.6, 3.4, 2.4), 5.2, FROID, 9, 0); E.lampe(W(PT - 1.2, 3.4, 2.2), 5.0, FROID, 7, 0); E.lampe(W(2.2, 2.6, -1.0), 3.4, FROID, 3.2, 0);
    for (const k of [0, 1]) { const tj = (((t - DEC[k + 1]) % T) + T) % T, p = mat.pt(mat.mul(L0, mat.mul(mat.pos(k * PT, 0, 0), mat.ry(PSL))), [XP, 0.12, 0]); E.lampe(p, 1.9, CHAUD, 3.4 * (1 - trappe(tj)), 0.25); }
    let ib = 0; for (let j = 1; j < 3; j++) if (boum[j] > boum[ib]) ib = j; const ie = DEC.reduce((m, d, j) => (t >= FEU + d && t < FEU + d + 0.35 ? j : m), -1);
    if (ie >= 0) { const b = BOUCHES[ie], d = t - FEU - DEC[ie]; E.lampe(v3.add(b.p, [0, 0.5, 0.3]), 9, [1, 0.70, 0.40], 90 * Math.exp(-d * 11), 0.12); }
    COUPS.forEach((c, j) => { const f = 46 * boum[j] + 4.5 * braise[j]; if (f > 0.05) E.lampe(v3.add(IMP[j], [0, 0.9, 0]), 5.5 + 3 * boum[j], FEUC, f * (1 + 0.12 * Math.sin((TAU * 97 * t) / T + j)), 0.18); });
    if (bat > 0.01) E.lampe(W(-1.75, 0.6, -1.4), 3.4, [1, 0.42, 0.07], 3.6 * bat, 0.05);
  }

  // ── fumées, poussières, étincelles
  const POUDRE = [0.62, 0.60, 0.58], TERRE = [0.20, 0.17, 0.15], SUIE = [0.115, 0.10, 0.095], ARD = [0.95, 0.42, 0.14], bouffees = [], gerbes = []; for (let i = 0; i < 3; i++) {
    const f = FEU + DEC[i], b = BOUCHES[i], p = IMP[i], S = mat.mul(L0, mat.mul(mat.pos(KS[i] * PT, 0, 0), mat.ry(PSL)));
    bouffees.push({ t0: f, t1: f + 0.12, n: 70, o: (t, r) => v3.add(b.p, v3.mul(b.d, 0.6 * r())), v: (t, r) => { const c = b.c[r() < 0.5 ? 0 : 1], a = 2 + 9 * r(), l = (r() - 0.2) * 5; return v3.add(v3.add(v3.mul(b.d, a * 0.7), v3.mul(c, l)), [0, (r() - 0.3) * 2, 0]); }, vie: 2.6, r0: 0.10, r1: 0.75, monte: 0.18, frein: 3.4, col: POUDRE, a: 0.17 });
    bouffees.push({ t0: f, t1: f + 0.10, n: 60, o: (t, r) => { const w = r() * TAU; return W(KS[i] * PT + 1.7 * Math.cos(w), 0.08, 1.7 * Math.sin(w)); }, v: (t, r) => { const w = r() * TAU; return [3.4 * Math.cos(w), 0.4 * r(), 3.4 * Math.sin(w)]; }, vie: 1.6, r0: 0.06, r1: 0.5, monte: 0.06, frein: 3, col: POUDRE, a: 0.10 });
    const e = f + VOL; bouffees.push({ t0: e, t1: e + 0.10, n: 60, o: (t, r) => v3.add(p, [(r() - 0.5) * 1.2, 0.2 * r(), (r() - 0.5) * 1.2]), v: (t, r) => { const w = r() * TAU, a = 5 * r(); return [a * Math.cos(w), 1 + 6 * r(), a * Math.sin(w)]; }, vie: 0.8, r0: 0.25, r1: 0.95, monte: 0.4, frein: 3.2, col: ARD, a: 0.5 }, { t0: e + 0.05, t1: e + 0.6, n: 120, o: (t, r) => v3.add(p, [(r() - 0.5) * 2.6, 0.3 * r(), (r() - 0.5) * 2.4]), v: (t, r) => { const w = r() * TAU, a = 3.6 * r(); return [a * Math.cos(w), 0.8 + 4.5 * r(), a * Math.sin(w)]; }, vie: 4.6, r0: 0.18, r1: 1.15, monte: 0.34, frein: 2.2, col: SUIE, a: 0.20 });
    gerbes.push({ t0: e, t1: e + 0.06, n: 150, vie: 1.3, taille: 1.0, force: 1.1, trainee: 0.045, o: () => p, v: (t, r) => { const w = r() * TAU, a = 1 + 6 * r(); return [a * Math.cos(w), 2 + 7.5 * r(), a * Math.sin(w)]; } }, { t0: f, t1: f + 0.05, n: 70, vie: 0.55, taille: 0.9, force: 1.3, trainee: 0.05, o: () => b.p, v: (t, r) => v3.add(v3.mul(b.d, 6 + 12 * r()), [(r() - 0.5) * 6, (r() - 0.4) * 5, (r() - 0.5) * 6]) });
    // la culasse s'ouvre : la fumée du tube sort avec la douille, puis la douille fume en descendant
    bouffees.push({ t0: DEFERME[0] + DEC[i], t1: SORT[1] + 0.9 + DEC[i], n: 40, o: () => mat.pt(S, [XF - 0.05, HA, 0]), v: (t, r) => mat.dir(S, [-0.8 - 0.8 * r(), 0.2 + 0.5 * r(), (r() - 0.5) * 0.7]), vie: 1.7, r0: 0.07, r1: 0.42, monte: 0.30, frein: 2, col: POUDRE, a: 0.14 });
    gerbes.push({ t0: POUSSE[1] + DEC[i], t1: POUSSE[1] + 0.04 + DEC[i], n: 26, vie: 0.4, taille: 0.6, force: 0.9, trainee: 0.024, o: () => mat.pt(S, [XF, HA + 0.1, 0.1]), v: (t, r) => mat.dir(S, [-1.4 * r(), 0.4 + 1.8 * r(), (r() - 0.3) * 2.4]) });
  }
  BETES.forEach((b) => { for (let i = 0; i < 9; i++) { const t0 = CHARGE + 0.3 + i * 0.19; if (t0 > b.td) break; const q = bete(b, t0), p = W(q.x, SOL + relief(q.x, q.z) + 0.06, q.z - 0.3); bouffees.push({ t0, t1: t0 + 0.18, n: 2, o: () => p, v: (t, r) => [(r() - 0.5) * 0.6, 0.3 * r(), -0.4 * r()], vie: 1.3, r0: 0.08, r1: 0.42, monte: 0.08, frein: 2, col: TERRE, a: 0.13 }); } });
  const sc = { T, cible: [4.0, 0.54, -1.03], ech: 0.0138, fixe: F.fini(), mobile: G.fini(), sol, neon: [2.3, -60, 0], cle, brume, voile: 0.45, boite: [-11, 15, 3.2, -14, 5], teinte, expo: 1.1, flaques, etincelles: etincelles(T, gerbes, (x, z) => 0), fumees: fumees(T, bouffees), pose };
  return sc;
}
