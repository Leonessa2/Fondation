// Quai : charger et décharger, rien d'autre. Un cargo géant à la proue de verre, que le cadre coupe des deux côtés, est amarré cale ouverte. Un portique de
// port prend un conteneur sur le tapis, le descend dans la cale sur une navette qui l'emporte sous le pont, puis soulève celui qu'une
// seconde navette vient d'amener et le repose sur le tapis, vers l'Entrepôt. Un bras pose les verrous d'arrimage, un autre les retire. Deux moitiés de douze secondes, cycle de 24 s.
import { Forge, mat, v3 } from './forge.js';
import { brasRobot, convoyeur, peindreSol } from './hall.js';
import { cles, clesPolaires, fumees, hasard, souple } from './gestes.js';
import { coulee } from './embleme.js';
import { M } from './matieres.js';

const T = 24, H = T / 2, TAU = 2 * Math.PI, ZB = -0.42; // ZB : bord du quai (le quai est à zéro, la fosse en dessous)
const CH = [0.58, 0.27, 0.30], HP = 0.56, XS = 0.90, ZT = 0.78, YT = 0.34, D = 1.80; // conteneur, hauteur d'un étage ; arrêt et tapis
const PONT = 0.80, CALE = [-1.45, 3.25], ZC = [-1.00, -3.10], FOND = -0.30; // pont ; ouverture de la cale en x puis en z ; son plancher
const ZN = -2.12, YN = 0.17, NAV = [-0.20, 2.00], FUITE = 2.75; // les deux navettes : leur ligne, leur plateau, leur place, leur course sous le pont
const YV = 1.12, ZR = [-0.13, 1.62], JX = 0.90, YP = 2.80; // pied du conteneur en vol ; rails, jambes et poutre du portique
const XN = 5.36, XA = -9.4, XM = (XA + XN) / 2, XL2 = (XN - XA) / 2; // la coque droite s'arrête en XN ; la proue arrondie prend la suite
const COUPE = [[-1.55, -1.25], [-0.98, -0.66], [-0.74, -0.16], [-0.70, 0.30], [-0.77, 0.76]]; // la coque, de la quille au pont : [z, y]

/** Un conteneur posé à zéro : cadre, coins, parois nervurées ; `t` : sa livrée. */
function conteneur(G, t, actif = true) {
  const [x, y, z] = CH, paroi = [M.clair, M.nuit, M.ambre, M.blindage][t], cadre = [M.ambre, M.blindage, M.nuit, M.nuit][t];
  G.dans([0, y + 0.004, 0], [0, 0, 0], () => {
    G.en(paroi).pave([0, 0, 0], [x - 0.018, y - 0.018, z - 0.022], 0.006); for (let k = 0; k < 9; k++) { const a = -0.44 + k * 0.11; G.pave([a, 0, z - 0.018], [0.032, y - 0.055, 0.012], 0.007).pave([a, y - 0.014, 0], [0.032, 0.008, z - 0.055], 0.005); }
    G.en(cadre); for (const a of [-1, 1]) { for (const b of [-1, 1]) G.pave([a * (x - 0.026), 0, b * (z - 0.026)], [0.026, y, 0.026], 0.008); for (const c of [-1, 1]) { G.pave([0, c * (y - 0.022), a * (z - 0.018)], [x - 0.05, 0.022, 0.018], 0.006); G.pave([a * (x - 0.018), c * (y - 0.022), 0], [0.018, 0.022, z - 0.05], 0.006); } }
    G.en(M.acier); for (const a of [-1, 1]) for (const b of [-1, 1]) for (const c of [-1, 1]) G.pave([a * (x - 0.032), c * (y - 0.024), b * (z - 0.032)], [0.036, 0.028, 0.036], 0.008);
    if (t === 2) G.en(M.danger).pave([-0.02, -0.155, z - 0.001], [0.50, 0.028, 0.006], 0.003);
    if (t === 3) { G.en(M.nuit).pave([-0.33, 0.02, z], [0.165, 0.165, 0.012], 0.008); G.en(M.ouies).pave([-0.33, -0.095, z + 0.013], [0.130, 0.035, 0.003], 0.002); G.en(M.acier).bague([-0.33, 0.065, z + 0.014], 0.088, 0.070, 0.010, { axe: 'z', seg: 22 }); G.en(M.canon).cyl([-0.33, 0.065, z + 0.012], 0.070, 0.004, { axe: 'z', seg: 18 }); G.en(M.acier); for (const a of [0, 1.047, 2.094]) G.dans([-0.33, 0.065, z + 0.020], [0, 0, a], () => G.pave([0, 0, 0], [0.070, 0.006, 0.003], 0.002)); }
    if (t === 0) { G.en(M.ambre).pave([-0.40, 0.13, z - 0.001], [0.070, 0.045, 0.006], 0.003); G.en(M.poli); for (const a of [-0.18, -0.10]) G.pave([a, 0, z + 0.004], [0.007, 0.205, 0.007], 0.003); }
    if (t === 1) { G.en(M.acier); for (const a of [-0.46, -0.02]) G.pave([a, -0.02, z + 0.001], [0.012, 0.19, 0.008], 0.003); G.pave([-0.24, 0.13, z + 0.001], [0.22, 0.010, 0.008], 0.003); }
    G.en(M.canon).pave([0.30, 0.04, z - 0.002], [0.095, 0.062, 0.008], 0.005); G.en(!actif ? M.verre : t === 1 ? M.cyan : M.vert).pave([0.245, 0.04, z + 0.008], [0.018, 0.018, 0.004], 0.002); G.en(M.poli).pave([0.325, 0.04, z + 0.009], [0.045, 0.009, 0.004], 0.002);
  });
}


export function quai() {
  const F = new Forge(), G = new Forge(), R = hasard(97); let np = 1; const noms = {}, N = (n) => (noms[n] ??= np++);
  const [ca, cb] = CALE, cm = (ca + cb) / 2, cl = (cb - ca) / 2, [zf, za] = ZC, zm = (zf + za) / 2, zl = (zf - za) / 2;
  // ── la coque : des tôles posées pan par pan sur un corps sombre
  const pan = (k) => { const [az, ay] = COUPE[k], [bz, by] = COUPE[k + 1], l = Math.hypot(bz - az, by - ay), d = [0, (by - ay) / l, (bz - az) / l]; return { d, n: [0, -d[2], d[1]], c: [0, (ay + by) / 2, (az + bz) / 2], l }; };
  const sur = (k, x, h, e, fn) => { const p = pan(k), o = v3.add(v3.add([x, p.c[1], p.c[2]], v3.mul(p.d, h)), v3.mul(p.n, e)); F.dans(mat.base([1, 0, 0], p.d, p.n, o), fn); };
  F.sur(0); for (let k = 0; k < COUPE.length - 1; k++) { let x = -9.4 + (k % 2) * 0.55; while (x < XN - 0.02) { let b = x + 1.05 + R() * 0.8; if (b > XN - 0.45) b = XN; const w = b - x, l = pan(k).l, haut = k === 3; sur(k, (x + b) / 2, 0, 0, () => F.en(k < 2 ? M.nuit : haut ? M.coque : R() < 0.3 ? M.blindage : M.clair).boite([0, 0, -0.03], [w / 2 - 0.007, l / 2 - 0.007, 0.035], 0.012));
    if (R() < 0.6) { const n = Math.max(2, Math.round(w / 0.28)); F.en(M.acier); for (let i = 0; i <= n; i++) for (const q of [-1, 1]) sur(k, x + 0.05 + (i / n) * (w - 0.1), q * (l / 2 - 0.045), 0.008, () => F.pave([0, 0, 0], [0.010, 0.010, 0.006], 0.004)); } x = b; } }
  F.en(M.noir).dans(mat.base([0, 0, 1], [0, 1, 0], [-1, 0, 0], [XM, 0, 0]), () => F.profil(COUPE.map(([z, y]) => [z - 0.09, y]).concat([[-0.98, 0.76], [-0.98, -0.5], [-1.6, -1.25]]), XL2 - 0.02, 0.01));
  sur(3, XM, -0.13, 0.010, () => F.en(M.ambre).boite([0, 0, 0], [XL2, 0.034, 0.008], 0.004)); sur(2, XM, -0.17, 0.012, () => F.en(M.neon).boite([0, 0, 0], [XL2, 0.006, 0.005], 0.003));
  // hublots par grappes, évents, propulseurs de manœuvre, nervures de bordé
  for (const [a, n] of [[-6.6, 7], [-3.3, 5], [-0.9, 4], [2.3, 6]]) for (let i = 0; i < n; i++) sur(2, a + i * 0.21, 0.06, 0.008, () => { F.en(M.acier).pave([0, 0, 0], [0.072, 0.040, 0.008], 0.006); F.en((i * 3 + n) % 4 ? M.cyan : M.noir).pave([0, 0, 0.007], [0.056, 0.024, 0.004], 0.003); });
  for (const x of [-4.4]) sur(3, x, 0.02, 0.03, () => { F.en(M.nuit).boite([0, 0, 0], [0.10, 0.20, 0.035], 0.016); F.en(M.ambre).boite([0, 0.10, 0.036], [0.055, 0.020, 0.004], 0.002); });
  for (const x of [0.42, 4.70]) sur(3, x, 0.04, 0.045, () => { F.en(M.nuit).boite([0, 0, 0.03], [0.17, 0.12, 0.05], 0.03); for (const a of [-0.075, 0.075]) { F.en(M.acier).bague([a, 0, 0.10], 0.062, 0.042, 0.030, { axe: 'z', seg: 20 }); F.en(M.noir).cyl([a, 0, 0.085], 0.044, 0.010, { axe: 'z', seg: 16 }); } });

  // blindage en relief sur le flanc, avec ses joints et ses attaches ; entre deux, des conduites
  for (const [x, w] of [[-6.6, 0.70], [-3.55, 0.62], [-1.62, 0.36], [0.95, 0.98], [2.85, 0.62]]) sur(3, x, 0.035, 0.02, () => { F.en(M.coque).boite([0, 0, 0.012], [w, 0.172, 0.045], 0.030); F.en(M.blindage).boite([0, -0.118, 0.058], [w - 0.10, 0.018, 0.006], 0.004); F.en(M.ambre).boite([-w + 0.13, 0.085, 0.058], [0.055, 0.022, 0.004], 0.003); F.en(M.acier); for (const a of [-1, 1]) for (const b of [-1, 1]) F.cyl([a * (w - 0.05), b * 0.125, 0.056], 0.016, 0.008, { axe: 'z' }); });
  for (const [a, b] of [[-5.85, -4.22], [3.52, 4.28]]) for (const [h, m] of [[0.10, M.cuivre], [0.03, M.acier], [-0.04, M.acier]]) sur(3, (a + b) / 2, h, 0.03, () => F.en(m).cyl([0, 0, 0], 0.024, (b - a) / 2, { axe: 'x' }));
  // les deux volets de soute, relevés comme des ailes : face intérieure nervurée, vérins, charnières
  const VOLET = 2.15, PENCHE = 0.60; for (const q of [-1, 1]) { const xh = q < 0 ? ca - 0.17 : cb + 0.17, yh = PONT + 0.10, u = [q * Math.sin(PENCHE), Math.cos(PENCHE), 0], n = [-q * Math.cos(PENCHE), Math.sin(PENCHE), 0], w = [0, 0, 1], X = v3.cross(u, n)[2] > 0 ? [u, n, w] : [v3.mul(u, -1), n, w], sg = X[0] === u ? 1 : -1, L = VOLET / 2;
    F.dans(mat.base(X[0], X[1], X[2], [xh + u[0] * L, yh + u[1] * L, zm]), () => {
      F.en(M.coque).boite([0, -0.045, 0], [L, 0.050, zl], 0.030); F.en(M.nuit).boite([0, 0.012, 0], [L - 0.07, 0.012, zl - 0.07], 0.008);
      F.en(M.ambre); for (const z of [-1, 1]) F.boite([0, 0.045, z * (zl - 0.05)], [L - 0.02, 0.045, 0.045], 0.014); F.boite([sg * (L - 0.05), 0.045, 0], [0.045, 0.045, zl - 0.02], 0.014); F.en(M.blindage); for (const k of [-0.62, -0.20, 0.22, 0.64]) F.boite([sg * k, 0.045, 0], [0.034, 0.036, zl - 0.09], 0.010); for (const z of [-0.34, 0.34]) F.boite([0, 0.036, z], [L - 0.08, 0.026, 0.030], 0.008);
      F.en(M.neon).boite([sg * (L - 0.115), 0.060, 0], [0.007, 0.006, zl - 0.16], 0.002); F.boite([sg * -0.41, 0.030, 0], [0.008, 0.006, zl - 0.20], 0.002); F.en(M.danger).boite([sg * (L - 0.05), 0.092, 0], [0.030, 0.003, zl - 0.08], 0.001);
      F.en(M.acier); for (const z of [-0.8, 0, 0.8]) F.cyl([-sg * (L + 0.02), 0, z], 0.060, 0.13, { axe: 'z' }); });
    const barre = (m, a, b, ray) => { const d = v3.sub(b, a), l = v3.len(d), y = v3.nrm(d); F.en(m).dans(mat.base([y[1], -y[0], 0], y, [0, 0, 1], v3.mul(v3.add(a, b), 0.5)), () => F.cyl([0, 0, 0], ray, l / 2)); };
    for (const z of [zf - 0.03, za + 0.06]) { const p = [xh + q * 1.62, PONT + 0.10, z], t = [xh + u[0] * 1.30 - n[0] * 0.10, yh + u[1] * 1.30 - n[1] * 0.10, z], k = v3.mix(p, t, 0.58); barre(M.canon, p, k, 0.058); barre(M.poli, k, t, 0.034); F.en(M.nuit).boite([p[0], PONT + 0.09, z], [0.12, 0.055, 0.075], 0.016); F.en(M.acier).cyl(p, 0.050, 0.075, { axe: 'z' }).cyl(t, 0.045, 0.065, { axe: 'z' }); } }

  // ── le pont : panneaux de cale fermés de part et d'autre, plat-bord, hiloire et seuil éclairé de la cale ouverte
  F.en(M.blindage).boite([XM, PONT - 0.045, -0.87], [XL2, 0.045, 0.125], 0.012); F.en(M.danger).boite([cm, PONT + 0.003, -0.83], [cl + 0.1, 0.005, 0.030], 0.002);
  for (const [a, b] of [[-9.6, ca], [cb, XN]]) { F.en(M.noir).boite([(a + b) / 2, PONT - 0.09, zm], [(b - a) / 2 - 0.10, 0.04, zl + 0.05], 0.01); for (let x = a + 0.12; x < b - 0.1; x += 1.42) { const w = Math.min(1.40, b - x) / 2; F.en(M.coque).boite([x + w, PONT, zm], [w - 0.012, 0.055, zl], 0.020); F.en(M.blindage); for (let i = 0; i < 4; i++) F.boite([x + w, PONT + 0.062, zf - 0.30 - i * 0.50], [w - 0.11, 0.016, 0.040], 0.010); F.en(M.acier); for (const u of [-1, 1]) F.boite([x + w + u * (w - 0.10), PONT + 0.06, zf - 0.07], [0.045, 0.022, 0.030], 0.008); } }
  for (const [x, q] of [[ca, -1], [cb, 1]]) { F.en(M.ambre).boite([x + q * 0.045, PONT + 0.07, zm], [0.045, 0.075, zl + 0.05], 0.014); F.en(M.neon).boite([x - q * 0.002, PONT - 0.02, zm], [0.003, 0.008, zl - 0.1], 0.001); F.en(M.nuit).boite([x + q * 0.05, PONT - 0.10, zm], [0.05, 0.10, zl], 0.01); }
  F.en(M.ambre).boite([cm, PONT + 0.045, zf + 0.035], [cl + 0.09, 0.050, 0.035], 0.012); F.en(M.acier); for (let x = ca + 0.3; x < cb; x += 0.52) F.boite([x, PONT + 0.045, zf + 0.074], [0.030, 0.034, 0.008], 0.005);
  // la cale : plancher, rails des navettes qui filent sous le pont, membrures, cloison du fond et ses casiers pleins
  F.en(M.nuit).boite([0.2, FOND - 0.03, zm], [5.1, 0.03, zl + 0.1], 0.01); F.en(M.acier); for (let x = -4.8; x < 5.2; x += 0.55) F.boite([x, FOND + 0.006, zm], [0.26, 0.006, zl], 0.004); for (const z of [-0.20, 0.20]) { F.en(M.canon).boite([0.2, 0.005, ZN + z], [5.1, 0.035, 0.045], 0.008); F.en(M.poli).boite([0.2, 0.050, ZN + z], [5.1, 0.012, 0.018], 0.004); for (let x = -4.4; x < 5.2; x += 1.1) F.en(M.nuit).boite([x, (FOND - 0.03) / 2, ZN + z], [0.04, -(FOND + 0.03) / 2 - 0.0, 0.035], 0.006); }
  F.en(M.nuit).boite([cm, 0.55, za - 0.02], [cl + 0.1, 0.90, 0.04], 0.01); for (let k = 0; k < 5; k++) { const x = ca + 0.06 + (k * (2 * cl - 0.12)) / 4; F.en(M.ambre).boite([x, 0.50, za + 0.30], [0.030, 0.80, 0.030], 0.008).boite([x, 0.50, za + 0.05], [0.030, 0.80, 0.030], 0.008); if (k < 4) for (let e = 0; e < 2; e++) { const v = (k * 5 + e * 2) % 7; F.en(M.canon).boite([x + cl / 4 - 0.015, FOND + 0.02 + e * 0.60, za + 0.18], [cl / 4 - 0.05, 0.016, 0.16], 0.006); if (v !== 5) F.dans([x + cl / 4 - 0.015, FOND + 0.036 + e * 0.60, za + 0.20], () => F.dans(mat.ech(0.93, 0.98, 0.62), () => conteneur(F, [1, 0, 3, 2, 1, 0, 3][v], v === 2))); } }
  F.en(M.neon).boite([cm, 0.985, za + 0.36], [cl - 0.10, 0.008, 0.008], 0.003); F.en(M.nuit).boite([cm, 1.02, za + 0.32], [cl, 0.025, 0.06], 0.008);
  // le château, derrière : deux gradins blindés, une rangée de baies
  F.en(M.coque).boite([XM, 1.16, za - 0.42], [XL2 - 0.1, 0.34, 0.30], 0.05); F.en(M.nuit).boite([XM, 1.24, za - 0.115], [XL2 - 0.2, 0.105, 0.016], 0.008); for (let x = -8.6; x < XN - 0.4; x += 0.40) if (Math.sin(x * 7.3) > -0.55) F.en(M.cyan).boite([x, 1.24, za - 0.096], [0.150, 0.050, 0.004], 0.003); F.en(M.ambre).boite([XM, 1.01, za - 0.112], [XL2 - 0.2, 0.020, 0.010], 0.004); F.en(M.blindage).boite([XM, 1.80, za - 0.85], [XL2 - 0.4, 0.40, 0.35], 0.06);
  // la proue : la coque se referme en s'arrondissant, et la vitre du poste de pilotage en est la peau, d'un flanc à l'autre, sans rien
  // qui dépasse. Sections en super-ellipse : carrées comme la coque au raccord, rondes vers l'avant ; f : avancée, t : tour du flanc (0) au pont (π/2)
  { const zc = -1.99, y0 = -0.40, W = 1.25, Hh = 1.215, L = 3.75, pui = (v, e) => Math.sign(v) * Math.pow(Math.abs(v), e);
    const pt = (f, t) => { const k = Math.cos(f), n = 2.25 + 7.5 * Math.pow(Math.max(0, 1 - f / 0.85), 2.2), e = 2 / n; return [XN + L * Math.sin(f), y0 + Hh * k * pui(Math.sin(t), e), zc + W * Math.pow(k, 0.85) * pui(Math.cos(t), e)]; };
    const nappe = (m, f, t, nu, nv, e = 0) => { const g = []; F.en(m); for (let a = 0; a <= nu; a++) { const l = []; for (let b = 0; b <= nv; b++) { const u = a / nu, v = b / nv, ff = f(u, v), tt = t(u, v), d = 0.004, p = pt(ff, tt), x = v3.sub(pt(Math.min(1.55, ff + d), tt), pt(Math.max(0, ff - d), tt)), y = v3.sub(pt(ff, tt + d), pt(ff, tt - d)); let n = v3.nrm(v3.cross(x, y)); if (n[1] * (p[1] - y0) + n[2] * (p[2] - zc) + n[0] * 0.2 < 0) n = v3.mul(n, -1); l.push(F.sommet(v3.add(p, v3.mul(n, e)), n, 0)); } g.push(l); } for (let a = 0; a < nu; a++) for (let b = 0; b < nv; b++) F.quad(g[a][b], g[a + 1][b], g[a + 1][b + 1], g[a][b + 1]); };
    const BAS = 0.10, FIN = 1.50, bord = (v) => 0.075 + 0.13 * Math.pow(Math.abs(2 * v - 1), 3), tv = (v) => BAS + (Math.PI - 2 * BAS) * v; // le bas de la vitre file le long du flanc ; son bord arrière s'arque sur le pont
    F.sur(0); nappe(M.coque, (u, v) => bord(v) * u, (u, v) => tv(v), 4, 72); nappe(M.vitre, (u, v) => bord(v) + (FIN - bord(v)) * u, (u, v) => tv(v), 56, 72, -0.006);
    for (const [a, b, m] of [[-0.10, BAS, M.coque], [-0.16, -0.10, M.ambre], [-1.45, -0.16, M.clair]]) { nappe(m, (u) => FIN * u, (u, v) => a + (b - a) * v, 48, m === M.clair ? 14 : 4); nappe(M.nuit, (u) => FIN * u, (u, v) => Math.PI - a - (b - a) * v, 24, 4); }
    // un joint sombre et un filet de lumière à fleur, tout autour du verre
    const fil = (m, l, ray) => F.en(m).tuyau(l, ray, { coude: 0.001, seg: 6, bouts: false }), tour = (d) => { const l = []; for (let k = 0; k <= 44; k++) { const v = k / 44; l.push(pt(bord(v) + d, tv(v))); } return l; }, flanc = (d) => Array.from({ length: 40 }, (_, k) => pt(0.21 + (k / 39) * 1.25, BAS + d));
    fil(M.noir, tour(0), 0.012); fil(M.neon, tour(0.030), 0.0065); fil(M.noir, flanc(0), 0.012); fil(M.cyan, flanc(-0.035), 0.0065); }
  // l'autre rive du bassin, dans la nuit
  F.en(M.noir).boite([8, -1.75, -3.4], [7, 0.05, 3.2], 0.01); F.en(M.nuit).boite([9.2, -0.85, -5.6], [4.4, 0.85, 0.5], 0.04); F.en(M.ambre).boite([9.2, -0.02, -5.09], [4.3, 0.022, 0.010], 0.004); for (let x = 5.6; x < 13; x += 0.62) F.en(M.cyan).boite([x, -0.30, -5.092], [0.13, 0.020, 0.004], 0.002);

  // ── le quai : bord renforcé, rails du portique, verrous d'amarrage, tapis
  F.en(M.sol).carre([1, 0, 1.55], [11, 0, 0], [0, 0, -1.97]); F.en(M.blindage).boite([1, -0.10, ZB - 0.02], [11, 0.105, 0.05], 0.012); F.en(M.danger).boite([1, 0.004, ZB + 0.07], [11, 0.006, 0.035], 0.002);
  for (const z of ZR) { F.en(M.nuit).boite([0.90, 0.012, z], [2.50, 0.012, 0.095], 0.004); F.en(M.poli).boite([0.90, 0.036, z], [2.46, 0.018, 0.022], 0.006); for (const q of [-1, 1]) { F.en(M.ambre).boite([0.90 + q * 2.44, 0.13, z], [0.035, 0.11, 0.075], 0.012); F.en(M.noir).cyl([0.90 + q * 2.39, 0.20, z], 0.030, 0.020, { axe: 'x' }); } }
  convoyeur(F, G, N('tapis'), { x0: -12, x1: 12.4, z: ZT, y: YT, hw: 0.36, pieds: 1.8, pied0: 0.9 });
  for (const q of [-1, 1]) for (const z of [ZT - 0.42, ZT + 0.42]) { F.en(M.nuit).boite([XS + q * 0.70, YT + 0.05, z], [0.045, 0.12, 0.030], 0.010); if (q > 0 && z > ZT) F.en(M.vert).boite([XS + q * 0.70, YT + 0.12, z + 0.032], [0.010, 0.014, 0.004], 0.002); } // cellules d'arrêt
  // les pinces d'amarrage : un bloc au bord du quai, deux vérins, un patin serré sur la coque
  for (const x of [-5.4, -2.35, 3.95]) { F.en(M.nuit).boite([x, 0.15, -0.335], [0.24, 0.15, 0.070], 0.024); F.en(M.ambre).boite([x, 0.315, -0.345], [0.20, 0.030, 0.075], 0.012); F.en(M.danger).boite([x, 0.10, -0.262], [0.20, 0.030, 0.004], 0.002); for (const q of [-0.12, 0.12]) { F.en(M.acier).cyl([x + q, 0.20, -0.46], 0.044, 0.075, { axe: 'z' }); F.en(M.poli).cyl([x + q, 0.20, -0.58], 0.026, 0.10, { axe: 'z' }); } F.en(M.ambre).boite([x, 0.20, -0.665], [0.23, 0.115, 0.030], 0.016); F.en(M.cyan).boite([x, 0.21, -0.262], [0.050, 0.010, 0.004], 0.002); }
  // deux bras de part et d'autre : le premier pose les verrous d'arrimage sur les coins du conteneur qui part à bord, le second les retire
  F.en(M.noir).boite([XM, PONT - 0.03, za - 0.09], [XL2, 0.05, 0.13], 0.01);
  const SOCLES = [[XS - 2 * D - 1.05, 0, -0.02], [XS + 2 * D - 0.86, 0, -0.02]], bras = SOCLES.map((b, k) => brasRobot(F, G, N, 'v' + k, b));
  for (const b of SOCLES) { F.sur(0).en(M.blindage).boite([b[0] - 0.12, -0.055, -0.50], [0.66, 0.050, 0.150], 0.014); F.en(M.danger).boite([b[0] - 0.12, -0.002, -0.625], [0.64, 0.004, 0.020], 0.002); }
  for (const k of [0, 1]) G.sur(N('clef' + k)).en(M.canon).cyl([0, -0.150, 0], 0.062, 0.050).en(M.ambre).cyl([0, -0.205, 0], 0.075, 0.014).en(M.acier).cyl([0, -0.250, 0], 0.034, 0.040).en(M.cyan).cyl([0, -0.184, 0], 0.066, 0.007);
  const COINS = [[-0.53, 0.25], [0.53, 0.25], [0.53, -0.25]], YC = YT + 0.006 + 2 * CH[1] + 0.292; // les coins servis, la hauteur du poignet quand la clef touche
  const visses = SOCLES.map((b, k) => { const xc = XS + (k ? 2 : -2) * D, L = k ? COINS : COINS.map(([a, c]) => [-a, c]), K = [[0, [xc, YC + 0.75, 0.62]]]; L.forEach(([a, c], i) => { const t = 1.3 + i * 2.9 + k * 1.4, p = (d) => [xc + a, YC + d, ZT + c]; K.push([t, p(0.34)], [t + 0.5, p(0)], [t + 1.5, p(0)], [t + 1.9, p(0.34)]); }); K.push([H - 0.9 + k * 0.4, [xc, YC + 0.75, 0.62]], [H, [xc, YC + 0.75, 0.62]]); return { g: clesPolaires(b, K), xc, L, k }; });

  // l'arche de contrôle, à cheval sur le tapis d'arrivée : chaque conteneur est lu au passage
  const XL = -1.80; for (const z of [ZT - 0.52, ZT + 0.52]) { F.en(M.nuit).boite([XL, 0.62, z], [0.085, 0.62, 0.050], 0.016); F.en(M.ambre).boite([XL, 0.05, z], [0.13, 0.05, 0.085], 0.012); } F.en(M.blindage).boite([XL, 1.27, ZT], [0.13, 0.075, 0.60], 0.030); F.en(M.ouies).boite([XL, 1.27, ZT + 0.602], [0.08, 0.035, 0.005], 0.002); G.sur(N('lecteur')).en(M.cyan).boite([XL, 1.19, ZT], [0.020, 0.006, 0.40], 0.003).boite([XL, 0.76, ZT - 0.466], [0.016, 0.34, 0.004], 0.002).boite([XL + 0.088, 0.95, ZT + 0.52], [0.004, 0.16, 0.012], 0.002);

  // ── les navettes de cale
  for (const n of [0, 1]) { G.sur(N('nav' + n)).en(M.nuit).boite([0, YN - 0.055, ZN], [0.64, 0.040, 0.31], 0.016).en(M.ambre).boite([0, YN - 0.050, ZN + 0.316], [0.62, 0.022, 0.008], 0.004); for (const x of [-1, 1]) { G.en(M.ambre).boite([x * 0.625, YN + 0.020, ZN], [0.022, 0.055, 0.24], 0.010); for (const z of [-0.20, 0.20]) G.en(M.usine).cyl([x * 0.42, 0.105, ZN + z], 0.045, 0.028, { axe: 'z' }); } G.en(M.vert).boite([0.52, YN - 0.050, ZN + 0.327], [0.030, 0.010, 0.004], 0.002); }

  // ── le portique : quatre jambes caissonnées sur boggies, deux poutres en porte-à-faux au-dessus de la cale
  const poutre = (m, a, b, w, h) => { const l = v3.sub(b, a), n = Math.hypot(...l), z = v3.mul(l, 1 / n); G.en(m).dans(mat.base([1, 0, 0], v3.croix ? v3.croix(z, [1, 0, 0]) : [0, z[2], -z[1]], z, v3.mul(v3.add(a, b), 0.5)), () => G.boite([0, 0, 0], [w, h, n / 2], 0.010)); };
  G.sur(N('portique')); for (const q of [-1, 1]) { const x = q * JX;
    for (const z of ZR) {
      G.en(M.nuit).boite([x, 0.215, z], [0.30, 0.060, 0.080], 0.022).en(M.ambre).boite([x, 0.32, z], [0.15, 0.060, 0.095], 0.020); for (const u of [-0.21, -0.07, 0.07, 0.21]) G.en(M.usine).cyl([x + u, 0.120, z], 0.064, 0.034, { axe: 'z' }); for (const u of [-1, 1]) G.en(M.noir).boite([x + u * 0.315, 0.20, z], [0.020, 0.040, 0.050], 0.010);
      const h = (YP - 0.10 - 0.36) / 2; G.en(M.ambre).boite([x, 0.36 + h, z], [0.098, h, 0.088], 0.018, [0.74, 0.80]); G.en(M.danger).boite([x, 0.50, z], [0.103, 0.075, 0.094], 0.006); G.en(M.nuit).boite([x, 1.93, z], [0.094, 0.050, 0.090], 0.010); G.en(M.canon); for (let y = 0.72; y < 1.8; y += 0.155) G.pave([x, y, z + 0.087 - (y - 0.36) * 0.0085], [0.040, 0.014, 0.010], 0.004); }
    G.en(M.ambre).boite([x, YP, -0.72], [0.090, 0.150, 2.62], 0.024); G.en(M.nuit).boite([x, YP - 0.010, -0.72], [0.095, 0.050, 2.60], 0.006); G.en(M.poli).boite([x - q * 0.055, YP + 0.163, -0.72], [0.020, 0.014, 2.56], 0.004); G.en(M.acier); for (let z = -3.1; z < 1.8; z += 0.42) G.pave([x + q * 0.094, YP + 0.095, z], [0.006, 0.014, 0.014], 0.004).pave([x + q * 0.094, YP - 0.095, z], [0.006, 0.014, 0.014], 0.004);
    G.en(M.nuit).boite([x, 1.93, (ZR[0] + ZR[1]) / 2], [0.050, 0.065, (ZR[1] - ZR[0]) / 2 - 0.06], 0.012); poutre(M.nuit, [x, 1.98, ZR[0] + 0.06], [x, YP - 0.14, 0.72], 0.032, 0.032); poutre(M.nuit, [x, 1.98, ZR[1] - 0.06], [x, YP - 0.14, 0.77], 0.032, 0.032);
    G.en(M.blindage).boite([x + q * 0.150, YP - 0.075, -0.72], [0.055, 0.010, 2.50], 0.004); G.en(M.ambre).boite([x + q * 0.200, YP + 0.165, -0.72], [0.009, 0.009, 2.50], 0.003); for (let z = -3.1; z < 1.8; z += 0.60) G.boite([x + q * 0.200, YP + 0.045, z], [0.008, 0.120, 0.008], 0.003);
    G.en(M.neon).boite([x - q * 0.093, YP - 0.158, 0.55], [0.010, 0.005, 0.62], 0.002); }
  G.en(M.ambre).boite([0, YP, 1.92], [JX, 0.115, 0.075], 0.020).boite([0, YP, -3.28], [JX, 0.115, 0.075], 0.020); G.en(M.nuit).boite([0, YP + 0.02, 1.998], [0.30, 0.055, 0.010], 0.006); G.en(M.neon).boite([0, YP + 0.02, 2.010], [0.24, 0.010, 0.003], 0.002);
  G.en(M.email).boite([-1.17, 0.95, ZR[0]], [0.15, 0.32, 0.14], 0.028); G.en(M.nuit).boite([-1.17, 1.08, ZR[0] + 0.142], [0.095, 0.075, 0.005], 0.004); G.en(M.cyan).boite([-1.17, 1.08, ZR[0] + 0.148], [0.075, 0.050, 0.003], 0.002); G.en(M.ouies).boite([-1.17, 0.82, ZR[0] + 0.142], [0.10, 0.10, 0.005], 0.002); // l'armoire de conduite automatique
  G.sur(N('gyro')).en(M.orange); for (const q of [-1, 1]) G.cyl([q * (JX + 0.20), 0.305, ZR[1] + 0.02], 0.032, 0.030, { ch: 0.010 });
  // le chariot, ses treuils, ses projecteurs, son mât rigide et le palonnier
  G.sur(N('chariot')).en(M.nuit).boite([0, 0.235, 0], [0.98, 0.050, 0.27], 0.018); G.en(M.ambre).boite([0, 0.215, 0.276], [0.72, 0.026, 0.010], 0.005); G.en(M.email).boite([0.46, 0.375, -0.02], [0.27, 0.095, 0.19], 0.034).boite([0, 0.03, 0], [0.19, 0.19, 0.19], 0.030); G.en(M.ouies).boite([0.46, 0.375, 0.174], [0.18, 0.045, 0.005], 0.002); G.en(M.nuit).boite([-0.74, 0.34, 0], [0.022, 0.095, 0.10], 0.010).boite([-0.18, 0.34, 0], [0.022, 0.095, 0.10], 0.010);
  G.sur(N('tambour')).en(M.acier).cyl([0, 0, 0], 0.110, 0.24, { axe: 'x' }).en(M.canon).cyl([-0.235, 0, 0], 0.150, 0.016, { axe: 'x' }).cyl([0.235, 0, 0], 0.150, 0.016, { axe: 'x' }); for (let i = 0; i < 6; i++) G.dans([0, 0, 0], [(i / 6) * TAU, 0, 0], () => G.en(M.poli).pave([0, 0.112, 0], [0.215, 0.007, 0.018], 0.004).en(M.ambre).pave([0.236, 0.118, 0], [0.018, 0.020, 0.020], 0.005)); G.sur(N('chariot'));
  for (const q of [-1, 1]) for (const z of [-0.19, 0.19]) G.en(M.usine).cyl([q * 0.845, 0.225, z], 0.048, 0.030, { axe: 'x' }); for (const q of [-1, 1]) { G.en(M.nuit).boite([q * 0.36, 0.14, 0.24], [0.085, 0.045, 0.050], 0.014); G.en(M.neon).boite([q * 0.36, 0.090, 0.25], [0.065, 0.006, 0.034], 0.003); }
  G.sur(N('mat')).en(M.blindage).boite([0, 1.24, 0], [0.105, 1.10, 0.105], 0.016); G.en(M.poli); for (const q of [-1, 1]) G.boite([q * 0.110, 1.24, 0], [0.008, 1.08, 0.036], 0.003); G.en(M.canon); for (let y = 0.26; y < 2.3; y += 0.13) G.pave([0, y, 0.107], [0.048, 0.032, 0.005], 0.003);
  G.en(M.nuit).boite([0, 0.110, 0], [0.23, 0.060, 0.19], 0.022).en(M.ambre).boite([0, 0.050, 0], [0.50, 0.034, 0.075], 0.014); for (const q of [-1, 1]) { G.en(M.ambre).boite([q * 0.52, 0.050, 0], [0.048, 0.036, 0.305], 0.014); G.en(M.acier).cyl([q * 0.33, 0.095, 0.05], 0.024, 0.11, { axe: 'x' }); }
  G.sur(N('etat')).en(M.vert).boite([0, 0.110, 0.192], [0.090, 0.014, 0.004], 0.002);
  for (const q of [-1, 1]) { G.sur(N('taquet' + q)); for (const z of [-1, 1]) G.en(M.acier).boite([q * 0.012, -0.030, z * 0.255], [0.012, 0.075, 0.038], 0.005).en(M.noir).boite([q * 0.012, 0.050, z * 0.255], [0.024, 0.022, 0.044], 0.006); }

  // ── les conteneurs qui bougent : blancs et bleus à l'arrivée, ambre et gris au retour
  const NA = 6; for (let i = -NA; i <= NA; i++) for (const t of [0, 1]) { if (!i) continue; const l = t + (i > 0 ? 2 : 0); G.sur(N('t' + i + '.' + t)).marque(120 + l); conteneur(G, l); } for (const t of [0, 1]) { G.sur(N('a' + t)).marque(120 + t); conteneur(G, t); G.sur(N('b' + t)).marque(122 + t); conteneur(G, t + 2); }

  const verrou = (nom, L) => { G.sur(N(nom)).marque(140); for (const [a, c] of L) { G.en(M.canon).cyl([a, 2 * CH[1] + 0.006, c], 0.036, 0.005); G.en(M.cyan).cyl([a, 2 * CH[1] + 0.010, c], 0.022, 0.003); } };
  for (const w of visses) w.L.forEach((c, i) => verrou('v' + w.k + i, [c])); for (const n of ['vm', 'va', 'vb', 'vc', 'vp']) verrou(n, COINS.map(([a, c]) => [n === 'vm' || n === 'va' ? -a : a, c]));
  F.sur(0); coulee(F, [1.52, 0.64, -0.664], 0.18, M.coque);
  const sol = peindreSol({ rect: [-9, ZB, 20, 3.8], zones: [[XS - 2.4, ZT - 0.60, 4.8, 1.20, true]], traces: [[-6, 2.5, 6, 2.6, 0.16]] });
  const FROID = [0.80, 0.90, 1], CYAN = [0.30, 0.74, 1], CHAUD = [1, 0.74, 0.44], PUITS = [0.62, 0.86, 1], BRAISE = [1, 0.55, 0.22], HB = 2 * CH[1] + 0.012, yB = YT + 0.002 + HB, yN = YN + 0.002 + HB, yV = YV + HB;
  // une moitié : prend au tapis, descend dans la cale sur la navette de gauche, reprend sur celle de droite, repose au tapis
  const GX = [[0, [XS]], [2.0, [XS]], [3.9, [NAV[0]]], [6.0, [NAV[0]]], [7.3, [NAV[1]]], [8.7, [NAV[1]]], [10.2, [XS]], [H, [XS]]], GZ = [[0, [ZT]], [1.9, [ZT]], [3.8, [ZN]], [8.7, [ZN]], [10.3, [ZT]], [H, [ZT]]], GY = [[0, [yB + 0.62]], [0.72, [yB]], [1.0, [yB]], [2.1, [yV]], [3.6, [yV]], [5.0, [yN]], [5.25, [yN]], [6.15, [yN + 0.92]], [6.7, [yN + 0.92]], [7.75, [yN]], [8.0, [yN]], [9.1, [yV]], [9.9, [yV]], [11.05, [yB]], [11.25, [yB]], [H, [yB + 0.62]]];
  const [P0, P1, P2, P3] = [0.80, 5.12, 7.88, 11.12], DEMI = 0.62; // instants de prise et de dépose ; moitié d'une avance du tapis
  const fuite = (h, k) => k === 0 ? cles([[0, [0]], [5.6, [0]], [7.9, [1]], [8.4, [1]], [10.6, [0]], [H, [0]]], h, souple)[0] : (h < 5 ? 1 - souple((h + 1.6) / 2.8) : h < 8.5 ? 0 : h < 10.2 ? souple((h - 8.3) / 1.9) : 1 - (h > H - 1.6 ? souple((h - H + 1.6) / 2.8) : 0));
  function pose(s, E) {
    const m = s < H ? 0 : 1, h = s - m * H, x = cles(GX, h, souple)[0], z = cles(GZ, h, souple)[0], y = cles(GY, h, souple)[0];
    // le tapis avance d'un pas, à cheval sur la fin d'une moitié et le début de la suivante
    const d0 = h < DEMI ? D * (souple(0.5 + (h / DEMI) * 0.5) - 1) : h > H - DEMI ? D * souple(((h - H + DEMI) / DEMI) * 0.5) : 0, roule = h < DEMI || h > H - DEMI;
    E.met(N('tapis'), mat.pos(0, 0, ZT), [0, m * D + d0, 0.36]);
    for (let k = 1; k <= NA; k++) { E.met(N(`t${-k}.${(m + k) % 2}`), mat.pos(XS - k * D + d0, YT + 0.002, ZT)); E.met(N(`t${k}.${(m + k) % 2}`), mat.pos(XS + k * D + d0, YT + 0.002, ZT)); }
    const n0 = NAV[0] - FUITE * fuite(h, 0), n1 = NAV[1] + FUITE * fuite(h, 1), porte = mat.pos(x, y - HB, z), auTapis = mat.pos(XS + d0, YT + 0.002, ZT); const u = h - 5.0, tasse = u > 0 && h < 8.1 ? 0.022 * (1 - Math.exp(-7 * u) * Math.cos(11 * u)) : 0; E.met(N('nav0'), mat.pos(n0, -tasse, 0)).met(N('nav1'), mat.pos(n1, 0, 0));
    if (h < 8.1) E.met(N('a' + m), h < P0 ? auTapis : h < P1 ? porte : mat.pos(n0, YN + 0.002 - tasse, ZN));
    E.met(N('b' + m), h < P2 ? mat.pos(n1, YN + 0.002, ZN) : h < P3 ? porte : auTapis); if (h > 10.3) E.met(N('b' + (1 - m)), mat.pos(n1, YN + 0.002, ZN));
    // les verrous suivent leur conteneur : posés par le premier bras, retirés par le second
    const LV = [0.9, 0, 0], lieu = (k) => mat.pos(XS + k * D + d0, YT + 0.002, ZT); for (const w of visses) w.L.forEach((_, i) => { const mis = h > 2.3 + i * 2.9 + w.k * 1.4; if (mis !== !!w.k) E.met(N('v' + w.k + i), lieu(w.k ? 2 : -2), LV); }); E.met(N('vm'), lieu(-1), LV).met(N('vp'), lieu(1), LV);
    if (h < 8.1) E.met(N('va'), h < P0 ? auTapis : h < P1 ? porte : mat.pos(n0, YN + 0.002 - tasse, ZN), LV); E.met(N('vb'), h < P2 ? mat.pos(n1, YN + 0.002, ZN) : h < P3 ? porte : auTapis, LV); if (h > 10.3) E.met(N('vc'), mat.pos(n1, YN + 0.002, ZN), LV);
    const serre = cles([[0.72, [0]], [0.95, [1]], [5.02, [1]], [5.2, [0]], [7.78, [0]], [7.98, [1]], [11.07, [1]], [11.22, [0]]], h, souple)[0]; for (const c of [-1, 1]) E.met(N('taquet' + c), mat.pos(x + c * (0.625 - 0.036 * serre), y, z));
    E.met(N('portique'), mat.pos(x, 0, 0)).met(N('gyro'), mat.pos(x, 0, 0), [Math.sin(TAU * 24 * (s / T)) > 0.3 ? 1.1 : 0.06, 0, 0]).met(N('chariot'), mat.pos(x, YP, z)).met(N('tambour'), mat.mul(mat.pos(x - 0.46, YP + 0.40, z), mat.rx(-(y - yB) / 0.11))).met(N('mat'), mat.pos(x, y, z)).met(N('etat'), mat.pos(x, y, z), [0.15 + 1.2 * serre, 0, 0]);
    const lu = roule ? Math.min(1, 6 * Math.min(1, (h < DEMI ? DEMI - h : h - H + DEMI) / DEMI)) : 0; E.met(N('lecteur'), mat.pos(0, 0, 0), [0.10 + 1.5 * lu, 0, 0]); if (lu > 0) E.lampe([XL, 1.10, ZT + 0.1], 0.9, CYAN, 2.4 * lu, 0.12);
    for (const w of visses) { const W = w.g(h, souple), b = bras[w.k](E, W, 0); let v = 0, tour = 0; w.L.forEach((_, i) => { const t = 1.8 + i * 2.9 + w.k * 1.4; v = Math.max(v, Math.min(1, Math.max(0, (h - t) * 8), Math.max(0, (t + 1.0 - h) * 8))); tour += TAU * 2 * souple((h - t) / 1.0); });
      E.met(N('clef' + w.k), mat.mul(b.mw, mat.ry(tour)), [0.25 + 1.3 * v, 0, 0]); if (v > 0) E.lampe([W[0], W[1] - 0.16, W[2] + 0.16], 0.75, CYAN, 1.7 * v, 0.06); }
    // la lumière : les projecteurs du chariot suivent la charge, la cale est un puits clair, le reste du port est dans la nuit
    for (const q of [-1, 1]) E.lampe([x + q * 0.42, YP - 0.25, z + 0.62], 2.3, FROID, 2.3, 0.05); E.lampe([0.90, 1.15, -2.30], 2.3, PUITS, 3.6, 0.12); E.lampe([-1.78, 0.52, -2.45], 1.8, BRAISE, 3.2, 0.10); E.lampe([3.58, 0.52, -2.45], 1.8, BRAISE, 3.2, 0.10);
    E.lampe([-4.4, 2.6, 0.3], 3.0, FROID, 1.2, 0.02); E.lampe([4.9, 2.5, 1.4], 2.6, FROID, 1.5, 0); E.lampe([7.4, 2.5, -1.6], 2.4, CHAUD, 2.4, 0.04); E.lampe([-1.75, 2.35, -1.55], 1.7, PUITS, 2.3, 0.03);
  }
  const VAP = [0.60, 0.68, 0.76], sou = (t0, x) => ({ t0, t1: t0 + 0.7, n: 18, o: (t, r) => [x + (r() - 0.5) * 1.1, YN, ZN + 0.32], v: (t, r) => [(r() - 0.5) * 0.5, 0.25 + 0.3 * r(), 0.25 * r()], vie: 1.7, r0: 0.06, r1: 0.36, monte: 0.16, frein: 1.6, col: VAP, a: 0.12 });
  return {
    T, cible: [1.42, 0.96, -0.10], ech: 0.0098, fixe: F.fini(), mobile: G.fini(), sol, neon: [2.6, -0.9, 0.12], cle: { dir: [-0.50, 0.74, 0.50], col: [1.35, 1.60, 2.10] }, boite: [-7.4, 10.4, 3.4, -3.9, 3.4], teinte: [0.016, 0.026, 0.042], expo: 1.10, rayonAO: 0.18, penombre: 0.03,
    flaques: new Float32Array([-4.4, 2.3, 2.4, 0.7, -0.2, 2.15, 2.4, 0.62, 3.6, 2.3, 2.2, 0.66, 7.0, 2.2, 2.2, 0.6, 0.10, 0, 0, 0, 0.10, 0, 0, 0]),
    etincelles: new Float32Array(0), fumees: fumees(T, [{ t0: 0, t1: T, n: 90, o: (t, r) => [ca + 0.2 + (2 * cl - 0.4) * r(), FOND + 0.15, za + 0.45 + 0.35 * r()], v: (t, r) => [(r() - 0.5) * 0.35, 0.05 + 0.06 * r(), 0.05], vie: 4.5, r0: 0.16, r1: 0.55, monte: 0.015, frein: 0.8, col: [0.62, 0.70, 0.78], a: 0.085 }, sou(5.0, NAV[0]), sou(17.0, NAV[0]), { t0: 0, t1: T, n: 80, o: (t, r) => [-5 + 13 * r(), -0.30, -0.55 + 0.1 * r()], v: (t, r) => [(r() - 0.5) * 0.3, 0.18, 0.05], vie: 3, r0: 0.12, r1: 0.50, monte: 0.03, frein: 1.2, col: VAP, a: 0.07 }]), pose,
  };
}
