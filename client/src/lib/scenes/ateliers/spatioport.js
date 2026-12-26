// Spatioport : le pont d'envol, la nuit. Sous le pont, le hangar. Le monte-charge remonte un Chasseur ; la navette de la catapulte revient l'accrocher, le déflecteur se
// dresse derrière lui, les réacteurs montent en puissance, et la catapulte l'arrache au pont. Une Canonnière rentre alors, se pose au même endroit et descend se ranger.
// Les panneaux se referment sur elle ; l'échange se fait dessous. Cycle de 22 s. Les vaisseaux sont ceux du replay (outils/vaisseaux.mjs).
import { Forge, mat, v3 } from './forge.js';
import { peindreSol } from './hall.js';
import { cl, doux, etincelles, fumees, hasard, mix, ph, souple } from './gestes.js';
import { deplier } from './plis.js';
import { VAISSEAUX } from './vaisseaux.js';
import { coulee } from './embleme.js';
import { M } from './matieres.js';

const T = 22, TAU = 2 * Math.PI, D = Math.PI / 180, CAP = 35 * D, L0 = mat.ry(CAP), I = mat.pos(0, 0, 0), W = (x, y, z) => mat.pt(L0, [x, y, z]), DIR = (x, y, z) => mat.dir(L0, [x, y, z]); // le pont : x le long de la catapulte, z vers nous
const LX = 3.0, LZ = 2.45, BAS = -2.55, XD = -3.30, LD = 2.05, XF = 14; // le monte-charge, sa course ; la charnière du déflecteur, sa longueur ; le bout de la piste
const KF = 1.9, HF = 0.98, KC = 2.05, HC = 0.98, NEZ = 1.55, X0 = -0.14; // le Chasseur, la Canonnière : échelle, hauteur au repos ; la roue avant, la place du Chasseur sur le plateau
const OUVRE = [0.5, 1.7], MONTE = [1.6, 3.7], REVIENT = [2.7, 4.1], DRESSE = [3.6, 4.9], GAZ = [5.0, 7.9], TIR = 8, COUCHE = [10.0, 11.4], ARRIVE = 10.6, POSE = 15.0, DESCEND = [16.4, 18.7], FERME = [18.7, 20.0];
const HORS = mat.mul(mat.pos(0, -9, 0), mat.ech(0, 0, 0)), amorti = (t, t0, f, a) => (t < t0 ? 0 : Math.exp(-(t - t0) * f) * Math.sin((t - t0) * a));

// ── les vaisseaux du replay
const PEAU = { 5: M.blindage, 6: M.canon, 7: M.nuit, 8: M.verre, 9: M.nuit, 10: M.noir, 11: M.noir, 13: M.clair, 14: M.four, 15: M.acier, 22: M.danger, 23: M.ouies, 24: M.vitre }, lus = {};
function engin(nom) { const o = deplier(VAISSEAUX[nom]), { S, I: K } = o; for (let i = 0; i < K.length; i += 3) { const [a, b, c] = [S[K[i]], S[K[i + 1]], S[K[i + 2]]], n = v3.cross(v3.sub(b[0], a[0]), v3.sub(c[0], a[0])); for (const p of [a, b, c]) p[1] = v3.add(p[1], n); } return o; }
function sculpte(G, nom, k) { const { S, I: K } = (lus[nom] ??= engin(nom)), N = S.map(([p, n, m, e]) => { G.en(PEAU[m] ?? M.acier); return G.sommet(v3.mul(p, k), v3.nrm(n), e * 0.9); }); for (let i = 0; i < K.length; i += 3) G.tri(N[K[i]], N[K[i + 1]], N[K[i + 2]]); return G; }
/** Le train d'un vaisseau, posé à y = 0 : jambe, amortisseur, roues. Le haut entre dans la coque. */
const TRAINS = { fa: [[NEZ, 0, 1], [-0.72, 0.62, 0], [-0.72, -0.62, 0]], ca: [[0.98, 0.42, 0], [0.98, -0.42, 0], [-1.20, 0.42, 0], [-1.20, -0.42, 0]] };
function train(G, L) { for (const [x, z, av] of L) { G.en(M.poli).cyl([x, 0.42, z], 0.042, 0.26, { seg: 16 }); G.en(M.usine).cyl([x, 0.66, z], 0.066, 0.22, { seg: 18 }).cyl([x, 0.13, z], 0.030, av ? 0.13 : 0.16, { axe: 'z', seg: 14 }); for (const s of [-1, 1]) { G.en(M.noir).tour([x, 0.13, z + s * (av ? 0.095 : 0.125)], [[0.060, -0.042], [0.112, -0.042], [0.130, -0.022], [0.130, 0.022], [0.112, 0.042], [0.060, 0.042]], { axe: 'z', seg: 26, ch: 0.006 }); G.en(M.acier).cyl([x, 0.13, z + s * (av ? 0.095 : 0.125)], 0.062, 0.034, { axe: 'z', seg: 18 }); } G.en(M.ambre).boite([x, 0.235, z], [0.055, 0.022, 0.055], 0.008); } }

export function spatioport() {
  const F = new Forge(), G = new Forge(); let np = 1; const noms = {}, N = (n) => (noms[n] ??= np++); F.m = L0; F.sur(0);

  // ── le pont, percé du monte-charge
  const quad = (P) => F.quad(...P.map(([x, z]) => F.sommet([x, 0, z], [0, 1, 0], 0))), g = 0.10; F.en(M.sol);
  quad([[-14, 11], [-LX - g, 11], [-LX - g, -9], [-14, -9]]); quad([[LX + g, 11], [22, 11], [22, -9], [LX + g, -9]]); quad([[-LX - g, 11], [LX + g, 11], [LX + g, LZ + g], [-LX - g, LZ + g]]); quad([[-LX - g, -LZ - g], [LX + g, -LZ - g], [LX + g, -9], [-LX - g, -9]]);
  // le puits : ses parois nervurées, ses rampes de lumière, ses guides
  const Y0 = -6; for (const s of [-1, 1]) { F.en(M.nuit).boite([0, Y0 / 2 - 0.02, s * (LZ + g + 0.04)], [LX + g, -Y0 / 2 - 0.03, 0.04], 0.008).boite([s * (LX + g + 0.04), Y0 / 2 - 0.02, 0], [0.04, -Y0 / 2 - 0.03, LZ + g], 0.008); for (let k = -4; k <= 4; k++) F.en(M.canon).boite([k * 0.66, Y0 / 2 - 0.30, s * (LZ + g - 0.012)], [0.045, -Y0 / 2 - 0.35, 0.014], 0.006); for (let k = -3; k <= 3; k++) F.en(M.canon).boite([s * (LX + g - 0.012), Y0 / 2 - 0.30, k * 0.68], [0.014, -Y0 / 2 - 0.35, 0.045], 0.006);
    for (const y of [-0.42, -1.75, -3.1]) { F.en(M.neon).boite([0, y, s * (LZ + g - 0.004)], [LX * 0.94, 0.020, 0.006], 0.003).boite([s * (LX + g - 0.004), y, 0], [0.006, 0.020, LZ * 0.92], 0.003); } }
  F.en(M.noir).boite([0, Y0, 0], [LX + g, 0.04, LZ + g], 0.01);
  // le tour du puits : cornière et bandes
  for (const s of [-1, 1]) { F.en(M.acier).boite([0, 0.008, s * (LZ + g + 0.035)], [LX + g + 0.07, 0.010, 0.035], 0.005).boite([s * (LX + g + 0.035), 0.008, 0], [0.035, 0.010, LZ + g], 0.005); F.en(M.danger).boite([0, 0.003, s * (LZ + g + 0.20)], [LX + g + 0.33, 0.004, 0.095], 0.002); F.boite([s * (LX + g + 0.20), 0.003, 1.45], [0.095, 0.004, 1.05], 0.002).boite([s * (LX + g + 0.20), 0.003, -1.45], [0.095, 0.004, 1.05], 0.002); }

  // ── la catapulte : une rainure, ses lèvres d'acier usées, les feux de piste
  const rail = (H, x0, x1, y) => { const c = (x0 + x1) / 2, l = (x1 - x0) / 2; H.en(M.noir).boite([c, y + 0.003, 0], [l, 0.004, 0.055], 0.001); for (const s of [-1, 1]) { H.en(M.usine).boite([c, y + 0.008, s * 0.115], [l, 0.009, 0.055], 0.004); H.en(M.canon).boite([c, y + 0.004, s * 0.26], [l, 0.006, 0.085], 0.003); } for (let x = x0 + 0.3; x < x1 - 0.1; x += 0.62) for (const s of [-1, 1]) H.en(M.acier).cyl([x, y + 0.012, s * 0.26], 0.026, 0.004, { seg: 10 }); };
  rail(F, LX + g + 0.08, 21, 0); const NF = 12; for (let k = 0; k < NF; k++) for (const s of [-1, 1]) { const x = 3.75 + k * 0.92; F.en(M.canon).cyl([x, 0.012, s * 0.92], 0.075, 0.014, { seg: 20 }); G.m = L0; G.sur(N('fp' + k)).en(M.orange).cyl([x, 0.030, s * 0.92], 0.040, 0.010, { seg: 16, ch: 0.004 }); G.m = I; }
  // le logement du déflecteur
  F.en(M.noir).boite([XD - LD / 2 - 0.03, 0.002, 0], [LD / 2 + 0.06, 0.003, 2.10], 0.001); for (let k = -6; k <= 6; k++) F.en(M.canon).boite([XD - LD / 2 - 0.05, 0.010, k * 0.32], [LD / 2 - 0.04, 0.007, 0.035], 0.003); for (const u of [-1, 1]) F.en(M.acier).boite([XD - LD / 2 - 0.03, 0.012, u * 2.13], [LD / 2 + 0.08, 0.012, 0.035], 0.005); F.boite([XD - LD - 0.12, 0.012, 0], [0.035, 0.012, 2.16], 0.005);

  // ── le mur pare-souffle derrière la piste, le poste de catapultage
  const mur = (x0, x1, z, h) => { const c = (x0 + x1) / 2, l = (x1 - x0) / 2 - 0.015; F.en(M.blindage).dans([c, 0, z], () => F.dans(mat.base([0, 0, 1], [0, 1, 0], [-1, 0, 0], [0, 0, 0]), () => F.profil([[0.46, 0], [0.40, h * 0.32], [0.16, h], [-0.40, h], [-0.40, 0]], l, 0.03))); F.en(M.ambre).boite([c, h + 0.012, z - 0.10], [l - 0.06, 0.016, 0.045], 0.006); };
  for (let k = -6; k < 7; k++) { const x0 = 2.35 + k * 1.92; mur(x0, x0 + 1.9, -2.95, 1.02); for (const u of [0.35, 1.55]) F.en(M.acier).vis([x0 + u, 0.16, -2.50], 0.030, 'z'); F.en(M.nuit).boite([x0 + 0.95, 1.07, -3.12], [0.30, 0.06, 0.14], 0.02); F.en(M.neon).boite([x0 + 0.95, 1.05, -2.975], [0.24, 0.022, 0.008], 0.004); }
  { const c = 6.9; F.en(M.blindage).boite([c, 0.80, -4.35], [2.1, 0.80, 0.80], 0.08, [0.95, 0.9]); F.en(M.canon).boite([c, 1.66, -4.35], [1.7, 0.10, 0.62], 0.04); F.en(M.vitre).boite([c, 1.30, -3.56], [1.5, 0.16, 0.03], 0.01); for (let k = -3; k <= 3; k++) F.en(M.nuit).boite([c + k * 0.44, 1.30, -3.53], [0.03, 0.17, 0.02], 0.006); }
  // la fleur de lys, coulée dans la pente du mur
  { const a = Math.atan2(0.24, 1.02 * 0.68), h = 1.02; F.dans(mat.mul(mat.pos(-0.53, h * 0.60, -2.95 + 0.30), mat.rx(-a)), () => coulee(F, [0, -0.02, 0.0], 0.56, M.clair)); }

  // ── les places du pont : ce qui attend, sur ses marques
  const place = (x, z, a, lx, lz) => F.dans([x, 0, z], [0, a, 0], () => { F.en(M.danger); for (const s of [-1, 1]) for (const u of [-1, 1]) F.boite([s * lx, 0.003, u * (lz - 0.3)], [0.035, 0.004, 0.3], 0.001).boite([s * (lx - 0.3), 0.003, u * lz], [0.3, 0.004, 0.035], 0.001); for (const s of [-1, 1]) { F.en(M.canon).cyl([s * lx, 0.03, lz + 0.22], 0.07, 0.03, { seg: 18 }); F.en(M.neon).cyl([s * lx, 0.068, lz + 0.22], 0.038, 0.008, { seg: 14, ch: 0.003 }); } });
  const pose1 = (x, z, a, fn) => F.dans([x, 0, z], [0, a, 0], fn);
  place(5.4, 4.75, 28 * D, 2.1, 1.35); pose1(5.4, 4.75, 28 * D, () => sculpte(F, 'fox', 1.65));
  place(10.6, 4.4, 28 * D, 2.1, 1.35); pose1(10.6, 4.4, 28 * D, () => sculpte(F, 'fox', 1.65));
  // bornes de service au bord du puits : vannes, coffrets
  for (const [x, z] of [[-3.85, 3.15], [3.85, 3.15]]) F.dans([x, 0, z], () => { F.en(M.blindage).boite([0, 0.26, 0], [0.34, 0.26, 0.24], 0.05, [0.9, 0.85]); F.en(M.ambre).boite([0, 0.535, 0], [0.26, 0.016, 0.17], 0.006); F.en(M.nuit).boite([0, 0.28, 0.225], [0.20, 0.13, 0.02], 0.01); F.en(M.vert).boite([0.10, 0.34, 0.248], [0.022, 0.022, 0.004], 0.002); });
  F.m = I;
  const sol = (() => { const RL = [-13, -9, 34, 20], S = peindreSol({ rect: RL, zones: [], caniveaux: [[-13, 6.6, 34, 0.16]], traces: [[3.6, 0.72, 19, 0.72, 0.16], [3.6, -0.72, 19, -0.72, 0.16], [-12, 5.6, 14, 5.6, 0.14]] }), R = [-10, -14, 26, 24], K = 82, tourne = (de, fond) => { const c = document.createElement('canvas'); c.width = R[2] * K; c.height = R[3] * K; const x = c.getContext('2d'); x.fillStyle = fond; x.fillRect(0, 0, c.width, c.height); x.translate(-R[0] * K, -R[1] * K); x.rotate(-CAP); x.drawImage(de, RL[0] * K, RL[1] * K, RL[2] * K, RL[3] * K); return c; }; return { couleur: tourne(S.couleur, 'rgb(60,66,74)'), props: tourne(S.props, 'rgb(120,128,120)'), rect: R }; })();

  // ── ce qui bouge
  { const H = G.sur(N('mc')); H.en(M.canon).boite([0, -0.09, 0], [LX, 0.088, LZ], 0.02); for (let i = -2; i <= 2; i++) for (let j = -2; j <= 2; j++) if (j) H.en((i * 7 + j * 3 + 40) % 6 === 0 ? M.nuit : M.blindage).boite([i * 1.19, 0.001, j * 0.98 - Math.sign(j) * 0.14], [0.575, 0.006, 0.44], 0.004); rail(H, -LX + 0.1, LX - 0.02, 0.0); for (const s of [-1, 1]) { H.en(M.ambre).boite([0, 0.002, s * (LZ - 0.06)], [LX - 0.05, 0.010, 0.045], 0.004); for (const u of [-1, 1]) H.en(M.poli).cyl([u * (LX - 0.18), 0.008, s * (LZ - 0.25)], 0.055, 0.008, { seg: 18 }); } H.en(M.usine); for (const x of [-1.8, 1.8]) for (const z of [-1.4, 1.4]) H.cyl([x, -2.9, z], 0.16, 2.75, { seg: 22 }); }
  for (const s of [0, 1]) { const H = G.sur(N('pa' + s)).marque(70), u = s ? 1 : -1; H.en(M.blindage).boite([u * LX / 2, -0.245, 0], [LX / 2 - 0.004, 0.050, LZ + 0.04], 0.015); for (let k = 0; k < 3; k++) H.en(M.canon).boite([u * (0.55 + k * 0.95), -0.192, 0], [0.36, 0.010, LZ - 0.35], 0.006); H.en(M.danger).boite([u * 0.10, -0.194, 0], [0.085, 0.006, LZ - 0.06], 0.002); }
  for (let k = 0; k < 3; k++) { const z = (k - 1) * 1.38, H = G.sur(N('de')); H.en(M.blindage).boite([-LD / 2, 0.055, z], [LD / 2, 0.050, 0.675], 0.02); H.en(M.acier).cyl([0, 0.03, z], 0.055, 0.60, { axe: 'z', seg: 18 }); H.en(M.nuit).boite([-LD / 2, -0.03, z], [LD / 2 - 0.2, 0.04, 0.10], 0.02); H.en(M.ambre).boite([-LD + 0.05, 0.110, z], [0.04, 0.008, 0.64], 0.004); }
  { const H = G.sur(N('dc')); for (let k = 0; k < 3; k++) for (let i = 0; i < 4; i++) H.en(M.chaud).boite([-0.30 - i * 0.44, 0.112, (k - 1) * 1.38], [0.205, 0.010, 0.60], 0.006); }
  for (const s of [0, 1]) { G.sur(N('vb' + s)).en(M.usine).cyl([0.5, 0, 0], 0.075, 0.5, { axe: 'x', seg: 20 }); G.sur(N('vt' + s)).en(M.poli).cyl([0.5, 0, 0], 0.045, 0.5, { axe: 'x', seg: 18 }); }
  { const H = G.sur(N('na')); H.en(M.ambre).dans(I, () => H.profil([[-0.26, 0.018], [0.34, 0.018], [0.22, 0.12], [-0.10, 0.15], [-0.26, 0.10]], 0.15, 0.015)); H.en(M.acier).boite([-0.30, 0.13, 0], [0.13, 0.022, 0.035], 0.008).boite([-0.40, 0.13, 0], [0.022, 0.026, 0.085], 0.008); H.en(M.canon).boite([0.04, 0.05, 0], [0.20, 0.035, 0.165], 0.01); }
  sculpte(G.sur(N('fa')).marque(11), 'faucon', KF); sculpte(G.sur(N('ff')).marque(11), 'fauconFeu', KF); train(G.sur(N('ft')).marque(12), TRAINS.fa);
  sculpte(G.sur(N('ca')).marque(13), 'frelon', KC); sculpte(G.sur(N('cf')).marque(13), 'frelonFeu', KC); train(G.sur(N('ct')).marque(14), TRAINS.ca);

  // ── le Chasseur : sa course sur la catapulte
  const course = (s) => (s <= 0 ? 0 : s < 0.08 ? 60 * s * s : 0.384 + 9.6 * (s - 0.08) + 9.5 * (s - 0.08) ** 2), chasseur = (t) => { const s = t - TIR, x = course(s), h = Math.max(0, x - 5.2); return { x: X0 + x, y: 0.050 * h ** 1.75, tan: 0.0 + 0.17 * doux(cl(h / 3)) }; };
  // la Canonnière : elle rentre de la droite, se cabre, s'arrête au-dessus du puits, descend
  const retour = (t) => { const a = ph(t, ARRIVE, 13.2), b = ph(t, 12.9, POSE), u = 1 - (1 - a) ** 2.4, x = 13.5 * (1 - u), y = 5.4 * (1 - doux(a)) + 1.75 * a; return { x, y: b > 0 ? y * (1 - b * b * (3 - 2 * b)) + 0.0 : y, z: -1.6 * (1 - u), tan: 0.26 * Math.sin(Math.PI * cl(a * 1.02)) * (0.4 + a), roulis: 0.10 * Math.sin((TAU * 6 * t) / T) * (1 - b) * a, cap: Math.PI - 0.35 * (1 - souple(a)) }; };
  const matC = (t) => { const r = retour(t); return mat.mul(L0, mat.mul(mat.pos(r.x, r.y, r.z), mat.mul(mat.ry(r.cap), mat.mul(mat.rz(r.tan), mat.rx(r.roulis))))); };
  const ANN = [[0.38, 0.05, 0.575], [0.38, 0.05, -0.575], [-0.52, 0.09, 0.535], [-0.52, 0.09, -0.535]].map((p) => v3.mul(p, KC)), TUY = [0.16, -0.16].map((z) => [-1.02 * KF, 0.010 * KF, z * KF]);
  const FROID = [0.80, 0.90, 1], FEUC = [1, 0.56, 0.24], cle = { dir: [-0.40, 0.80, 0.45], col: [2.1, 2.4, 2.95] }, teinte = [0.016, 0.024, 0.036], flaques = new Float32Array(24);
  const PH = 46 * D, incl = (t) => PH * souple(ph(t, ...DRESSE)) * (1 - souple(ph(t, ...COUCHE))), gaz = (t) => (t < GAZ[0] ? 0 : t < TIR + 2 ? 0.16 * ph(t, GAZ[0], GAZ[0] + 0.5) + 0.84 * ph(t, 5.9, 7.7) ** 1.5 : 0);

  function pose(t, E) {
    const p = gaz(t), depart = t - TIR, vu = t < TIR + 1.6, tremb = p * (depart < 0 ? 1 : 0);
    // le monte-charge et ses panneaux
    const ym = t < 12 ? mix(BAS, 0, souple(ph(t, ...MONTE))) : mix(0, BAS, souple(ph(t, ...DESCEND))), cogne = 0.012 * amorti(t, MONTE[1], 9, 48) - 0.020 * amorti(t, POSE, 7, 26), of = t < 12 ? souple(ph(t, ...OUVRE)) : 1 - souple(ph(t, ...FERME)), Mc = mat.mul(L0, mat.pos(0, Math.min(0, ym + cogne), 0)); E.met(N('mc'), Mc); for (const s of [0, 1]) E.met(N('pa' + s), mat.mul(L0, mat.pos((s ? 1 : -1) * (LX + 0.02) * of, 0, 0)));
    // le déflecteur, ses vérins
    const a = incl(t), Dm = mat.mul(L0, mat.mul(mat.pos(XD, 0, 0), mat.rz(-a))), brule = t < TIR ? 0.62 * ph(t, 6.0, 8.0) : 0.62 * Math.exp(-(t - TIR) * 0.95) * (1 - ph(t, 15, 19)); E.met(N('de'), Dm).met(N('dc'), Dm, [0.02 + brule]);
    for (const s of [0, 1]) { const z = s ? 0.69 : -0.69, A = [XD - 1.95, -0.10, z], B = [XD - 1.25 * Math.cos(a), 1.25 * Math.sin(a) - 0.03, z], d = v3.sub(B, A), l = v3.len(d), O = mat.mul(L0, mat.mul(mat.pos(...A), mat.rz(Math.atan2(d[1], d[0])))); E.met(N('vb' + s), mat.mul(O, mat.ech(Math.min(0.62, l * 0.7), 1, 1))).met(N('vt' + s), mat.mul(O, mat.ech(l, 1, 1))); }
    // la navette : lancée avec le Chasseur, elle freine hors champ et revient
    const xn = t < TIR ? mix(XF, X0 + NEZ + 0.41, souple(ph(t, ...REVIENT))) : Math.min(XF, X0 + NEZ + 0.41 + course(depart)); E.met(N('na'), t > REVIENT[0] - 0.2 && t < 12 ? mat.mul(L0, mat.pos(xn, t < MONTE[1] ? 0.004 : 0, 0)) : HORS);
    // le Chasseur
    if (vu) { const c = chasseur(t), v = 0.006 * tremb * Math.sin((TAU * 330 * t) / T), acc = depart > 0 ? Math.exp(-depart * 5) : 0, tas = -0.030 * p * (depart < 0 ? 1 : Math.exp(-depart * 6)), B = mat.mul(L0, mat.mul(mat.pos(c.x, c.y + (depart < 0 ? Math.min(0, ym + cogne) : 0), 0), mat.rz(c.tan))), C = mat.mul(B, mat.mul(mat.pos(0, HF + tas + v + 0.018 * amorti(t, MONTE[1], 5, 16), 0), mat.rz(-0.022 * p * (depart < 0 ? 1 : 0) + 0.05 * acc * (depart > 0 ? 1 : 0)))); E.met(N('fa'), C).met(N('ff'), C, [0.05 + 3.2 * p]).met(N('ft'), B);
      // la flamme s'arrête sur la face du déflecteur dressé : `butee` est la distance qui l'en sépare, `appui` dit de combien elle s'y écrase
      const libre = depart < 0 ? 0.55 + 1.55 * p : 2.7 + 0.6 * Math.exp(-depart * 3), bute = (o, ar) => { const N0 = DIR(Math.sin(a), Math.cos(a), 0), v = -v3.dot(ar, N0), h = v3.dot(v3.sub(o, W(XD, 0, 0)), N0) - 0.125; return a > 0.05 && v > 0.05 ? h / v : 99; }, butee = bute(mat.pt(C, TUY[0]), mat.dir(C, [-1, 0, 0])), appui = depart < 0 ? 1 : cl((libre - butee) / 1.1);
      if (p > 0.01) TUY.forEach((u, i) => { const o = mat.pt(C, u), ar = mat.dir(C, [-1, 0, 0]), l = libre, f = 0.93 + 0.07 * Math.sin((TAU * 241 * t) / T + i); E.trait(o, v3.add(o, v3.mul(ar, Math.min(butee, l * f))), 0.17 + 0.13 * p, [1, 0.90, 0.85], 0.5 + 1.5 * p, 5); E.trait(o, v3.add(o, v3.mul(ar, Math.min(butee, l * 0.75 * f))), 0.13 + 0.03 * p, [0.42, 0.60, 1], 2.6 * p, 3); if (p > 0.4) for (let k = 1; k < 5; k++) E.halo(v3.add(o, v3.mul(ar, k * 0.27 * (0.7 + 0.3 * p))), 0.135 - 0.014 * k, [0.80, 0.88, 1], 2.4 * (p - 0.4) * (1 - 0.16 * k)); E.halo(v3.add(o, v3.mul(ar, 0.1)), 0.42 + 0.35 * p, [1, 0.58, 0.28], 0.9 * p); });
      if (p > 0.25 && appui > 0.02) for (let k = 0; k < 5; k++) { const z = (k - 2) * 0.42, q = [XD - 0.62 * Math.cos(a) + 0.18, 0.62 * Math.sin(a), z], h = (0.9 + 0.5 * Math.sin(k * 2.3)) * p; E.trait(W(...q), W(q[0] - 0.55 * h, q[1] + 1.25 * h, z * 1.5), 0.42, [1, 0.8, 0.62], 2.2 * p * appui, 6); }
      if (p > 0.02) { const o = mat.pt(C, [-1.5 * KF, 0.25, 0]); E.lampe(o, 6.5, FEUC, 34 * p * (0.94 + 0.06 * Math.sin((TAU * 187 * t) / T)), 0.12); E.lampe(v3.add(o, DIR(-1.0, 0.9, 0.9)), 5, FEUC, 15 * p * (depart < 0 ? 1 : Math.exp(-depart * 6)), 0.10); }
    } else for (const n of ['fa', 'ff', 'ft']) E.met(N(n), HORS);
    // la Canonnière
    const r = t >= ARRIVE && t < FERME[1] + 0.1; let pc = 0; if (r) { const B0 = matC(Math.min(t, POSE)), B = t < POSE ? B0 : mat.mul(Mc, mat.ry(Math.PI)), tas = -0.085 * Math.max(0, amorti(t, POSE, 4.2, 9)) - 0.02 * ph(t, POSE, POSE + 0.3), C = mat.mul(B, mat.pos(0, HC + tas, 0)); pc = (1 - ph(t, POSE - 0.05, POSE + 0.9)) * (0.80 + 0.2 * ph(t, 12.4, 13.6)); E.met(N('ca'), C).met(N('cf'), C, [0.04 + 1.5 * pc]).met(N('ct'), B);
      if (pc > 0.02) { const bas = mat.dir(C, [0, -1, 0]); ANN.forEach((u, i) => { const o = v3.add(mat.pt(C, u), v3.mul(bas, 0.10)), l = Math.min(1.15, Math.max(0.45, (o[1] - Math.min(0, ym)) * 0.95)) * (0.95 + 0.05 * Math.sin((TAU * 211 * t) / T + i * 2)); for (const w of [-0.17, 0, 0.17]) E.trait(v3.add(o, DIR(w, 0, 0)), v3.add(v3.add(o, DIR(w * 1.7, 0, 0)), v3.mul(bas, l * (w ? 0.8 : 1))), 0.17, [0.50, 0.66, 1], 1.5 * pc, 3); E.halo(v3.add(o, v3.mul(bas, 0.12)), 0.55, [1, 0.62, 0.34], 1.3 * pc); }); E.lampe(mat.pt(C, [0.7, -0.75, 0]), 5, FEUC, 17 * pc, 0.10); E.lampe(mat.pt(C, [-1.0, -0.75, 0]), 5, FEUC, 14 * pc, 0.10); }
    } else for (const n of ['ca', 'cf', 'ct']) E.met(N(n), HORS);
    // les feux de piste : ils courent vers l'avant, de plus en plus vite, puis restent allumés pour le départ
    const att = ph(t, 4.2, 5) * (1 - ph(t, 9.6, 10.4)), phase = t < TIR ? 2.4 * Math.max(0, t - 4.2) + 0.55 * Math.max(0, t - 5.6) ** 2 : 0; for (let k = 0; k < NF; k++) { const c = (((phase - k / 5) % 1) + 1) % 1, on = t < TIR ? Math.exp(-c * 4.5) : 1, ret = t > ARRIVE && t < POSE + 0.6 ? 0.45 + 0.55 * Math.exp(-((((t - ARRIVE) * 1.6 + k / 5) % 1) * 4)) : 0; E.met(N('fp' + k), I, [0.05 + 1.3 * Math.max(att * on, ret * ph(t, ARRIVE, ARRIVE + 0.4) * (1 - ph(t, POSE, POSE + 0.6)))]); }
    // les lumières du pont, celle du puits
    const puits = of * cl(-ym / 1.2) * 0.9 + 0.0; if (puits > 0.01) { E.lampe(W(0, Math.min(-0.5, ym + 1.7), 1.7), 4.6, FROID, 11 * puits, 0.10); E.lampe(W(-1.8, -0.7, -1.4), 3.6, FROID, 6 * puits, 0.06); }
    const nuit = 1 - 0.30 * p * (vu ? 1 : 0); E.lampe(W(1.2, 3.4, 2.6), 6, FROID, 6.5 * nuit, 0); E.lampe(W(-1.8, 3.2, -2.2), 5.2, FROID, 6 * nuit, 0); E.lampe(W(4.9, 1.5, -1.9), 3.6, FROID, 4.2, 0); E.lampe(W(5.6, 3.0, 5.0), 5, FROID, 6 * nuit, 0);
    const ec = p * (vu ? 1 : 0); for (let i = 0; i < 3; i++) teinte[i] = [0.016, 0.024, 0.036][i] + [0.10, 0.05, 0.015][i] * ec;
    const q0 = W(0.4, 0, 0.6), q1 = W(6.2, 0, 0), q2 = W(5.4, 0, 4.6), q3 = W(-0.9, 0, -5.4), q4 = W(11, 0, 1); flaques.set([q0[0], q0[2], 4.4, 0.95, q1[0], q1[2], 3.6, 0.55, q2[0], q2[2], 3.2, 0.75, q3[0], q3[2], 3.2, 0.5, q4[0], q4[2], 4, 0.5, 0.10, 0, 0, 0]);
  }

  // ── fumées, vapeur, étincelles
  const VAP = [0.60, 0.64, 0.70], CHF = [0.42, 0.40, 0.39], POU = [0.36, 0.36, 0.38], bouffees = [], gerbes = [], pl = (r) => (r() - 0.5) * 2;
  // la vapeur de la catapulte, qui fuit de la rainure avant le tir, puis jaillit derrière le Chasseur
  bouffees.push({ t0: 4.1, t1: TIR, n: 60, o: (t, r) => W(1.8 + 4.5 * r() ** 2, 0.04, pl(r) * 0.08), v: (t, r) => DIR(pl(r) * 0.3, 0.5 + 0.5 * r(), pl(r) * 0.5), vie: 1.3, r0: 0.05, r1: 0.40, monte: 0.25, frein: 2.2, col: VAP, a: 0.10 });
  bouffees.push({ t0: TIR, t1: TIR + 1.0, n: 190, o: (t, r) => W(X0 + NEZ + Math.min(XF, course(t - TIR)) - 0.8 * r(), 0.05, pl(r) * 0.12), v: (t, r) => DIR(2.5 * r(), 0.8 + 1.6 * r(), pl(r) * 2.0), vie: 2.8, r0: 0.08, r1: 0.70, monte: 0.18, frein: 2.6, col: VAP, a: 0.16 });
  // le souffle sur le déflecteur : il monte et s'étale
  bouffees.push({ t0: 6.0, t1: TIR + 0.25, n: 130, o: (t, r) => W(XD - 0.9, 1.5, pl(r) * 1.6), v: (t, r) => DIR(-1.6 - 1.2 * r(), 2.2 + 2 * r(), pl(r) * 1.4), vie: 1.7, r0: 0.18, r1: 0.95, monte: 0.45, frein: 1.8, col: CHF, a: 0.12 });
  bouffees.push({ t0: TIR, t1: TIR + 0.35, n: 90, o: (t, r) => W(-2.2 + 3 * r(), 0.12, pl(r) * 1.0), v: (t, r) => DIR(-3.5 * r(), 0.5 * r(), pl(r) * 4.2), vie: 1.9, r0: 0.12, r1: 0.75, monte: 0.12, frein: 2.8, col: POU, a: 0.15 });
  // l'atterrissage : le souffle des quatre anneaux chasse la poussière et l'eau du pont
  bouffees.push({ t0: 12.9, t1: POSE + 0.35, n: 230, o: (t, r) => { const w = r() * TAU; return W(1.0 * Math.cos(w), 0.08, 1.2 * Math.sin(w)); }, v: (t, r) => { const w = r() * TAU, k = 2.0 + 4.4 * r(); return [k * Math.cos(w), 0.35 * r(), k * Math.sin(w)]; }, vie: 1.7, r0: 0.08, r1: 0.62, monte: 0.10, frein: 2.3, col: VAP, a: 0.12 });
  bouffees.push({ t0: 15.4, t1: 16.6, n: 40, o: (t, r) => W(pl(r) * 1.4, 0.45, 0.9 + 0.5 * r()), v: (t, r) => DIR(pl(r) * 0.4, -0.2, 0.9 * r()), vie: 1.4, r0: 0.05, r1: 0.36, monte: 0.12, frein: 2, col: VAP, a: 0.16 });
  // l'air du hangar, plus chaud, monte quand les panneaux s'ouvrent
  bouffees.push({ t0: OUVRE[0] + 0.1, t1: 2.8, n: 60, o: (t, r) => W(pl(r) * 2.4, -0.4, pl(r) * 2.0), v: (t, r) => [pl(r) * 0.3, 0.5 + 0.5 * r(), pl(r) * 0.3], vie: 2.0, r0: 0.16, r1: 0.75, monte: 0.28, frein: 1.5, col: VAP, a: 0.09 });
  gerbes.push({ t0: TIR, t1: TIR + 0.85, n: 170, vie: 0.65, taille: 0.8, force: 1.1, trainee: 0.05, o: (t) => W(X0 + NEZ + 0.3 + Math.min(XF, course(t - TIR)), 0.05, 0), v: (t, r) => DIR(-2 - 6 * r(), 0.6 + 2.6 * r(), pl(r) * 2.4) });
  gerbes.push({ t0: POSE, t1: POSE + 0.05, n: 40, vie: 0.5, taille: 0.7, force: 0.9, trainee: 0.03, o: (t, r) => { const l = TRAINS.ca[Math.floor(r() * 4)]; return W(-l[0], 0.03, l[1]); }, v: (t, r) => [pl(r) * 2.6, 0.5 + 1.4 * r(), pl(r) * 2.6] });
  const sc = { T, cible: [2.60, 0.5, 0.72], ech: 0.0138, fixe: F.fini(), mobile: G.fini(), sol, neon: [2.3, -60, 0], cle, brume: [0.030, 0.007], voile: 0.5, hautReflet: 0.9, boite: [-11, 16, 4.5, -12, 9], teinte, expo: 1.1, flaques, etincelles: etincelles(T, gerbes, (x, z) => 0), fumees: fumees(T, bouffees), pose };
  return sc;
}
