// Excavation : la grande tarière, au fond du sous-sol. Une vis de deux mètres prend son élan, tombe dans son puits et mord la roche ; elle cale sur une couche dure, la
// brise, s'emballe, puis remonte rougie, ses filets chargés de roche brute. Un couloir d'acier se glisse dessous, elle se dévisse par à-coups et toute la charge
// s'écroule sur le tapis, qui monte vers la surface. Cycle de 15 s. La chute est calculée d'avance (outils/avalanche.mjs) ; cotes et mouvements dans tariere.js.
import { Forge, mat, v3 } from './forge.js';
import { cl, doux, etincelles, fumees, hasard, mix, ph, souple } from './gestes.js';
import { coulee } from './embleme.js';
import { AVALANCHE } from './avalanche.js';
import { ARRET, BLOQUE, DEVISSE, ENTRE, EP, FOND, G0, HAUT, HB, HC, IMPACT, LT, MONTE, PAS, PB, PC, PERCE, R, R0, RECUL, RT, SORT, T, TAU, V, WC, WL, XB, XC0, XC1, XT, Y0, Y1, angle, couloir, eclats, pointe, regime, tremble, yb, yc } from './tariere.js';
import { M } from './matieres.js';
import { roche } from './roche.js';
import { deplier } from './plis.js';
import { ROBX } from './robx.js';

const THETA = 14 * Math.PI / 180, L0 = mat.ry(THETA), W = (x, y, z) => mat.pt(L0, [x, y, z]), DIR = (x, y, z) => mat.dir(L0, [x, y, z]); // le repère de la machine : x le long du tapis, z vers nous
const HORS = mat.mul(mat.pos(0, -9, 0), mat.ech(0, 0, 0)), I = mat.pos(0, 0, 0), DEBOUT = mat.base([1, 0, 0], [0, 0, -1], [0, 1, 0], [0, 0, 0]); // un contour dessiné à plat, vu de dessus
const COUCHE = mat.base([0, 1, 0], [-1, 0, 0], [0, 0, 1], [0, 0, 0]), LEVE = mat.base([0, -1, 0], [1, 0, 0], [0, 0, 1], [0, 0, 0]); // la vis est sculptée debout, rangée couchée : la chaleur monte alors le long de son axe
const MAT0 = -1.98, ZW = -2.62, BOUT = 14.5; // le devant du mât, le pied de la paroi, la fin du tapis

// ── la roche : des facettes serrées les unes contre les autres, la fissure entre deux
const alea = (i, j, k) => { let h = (i * 374761393 + j * 668265263 + k * 974634777) | 0; h = Math.imul(h ^ (h >>> 13), 1274126177); return ((h ^ (h >>> 16)) >>> 0) / 4294967296; };
/** Une facette : relief au point (u, v), distance à la fissure, numéro. s : taille des facettes ; p : force de leur pente. */
function facette(u, v, s, g, p = 1) {
  const x = u / s, y = v / s, i0 = Math.floor(x), j0 = Math.floor(y); let d1 = 9, d2 = 9, a = 0, b = 0, cx = 0, cy = 0;
  for (let i = i0 - 1; i <= i0 + 1; i++) for (let j = j0 - 1; j <= j0 + 1; j++) { const X = i + 0.12 + 0.76 * alea(i, j, g), Y = j + 0.12 + 0.76 * alea(i, j, g + 1), d = Math.hypot(X - x, Y - y); if (d < d1) { d2 = d1; d1 = d; a = i; b = j; cx = X; cy = Y; } else if (d < d2) d2 = d; }
  return { h: s * ((alea(a, b, g + 2) - 0.5) * 0.7 + p * ((alea(a, b, g + 3) - 0.5) * (x - cx) + (alea(a, b, g + 4) - 0.5) * (y - cy))), f: d2 - d1, n: alea(a, b, g + 5), u: cx * s, v: cy * s };
}
const onde = (u, v, g) => { const i = Math.floor(u), j = Math.floor(v), a = doux(u - i), b = doux(v - j); return mix(mix(alea(i, j, g), alea(i + 1, j, g), a), mix(alea(i, j + 1, g), alea(i + 1, j + 1, g), a), b) - 0.5; };
/** Le relief d'une paroi : grands pans, blocs, éclats. Rend [hauteur, ombre des fissures, numéro du bloc, sa place]. */
function relief(u, v, g, k = 1) { const A = facette(u + 0.25 * onde(u * 1.7, v * 1.7, g + 40), v * 1.25 + 0.25 * onde(u * 1.7, v * 1.7, g + 41), 1.15, g, 1.3), B = facette(u, v, 0.40, g + 10, 1.2), C = facette(u, v, 0.15, g + 20, 1.1); return { h: k * (A.h * 0.75 + B.h * 0.55 + C.h * 0.42 + 0.03 * onde(u * 9, v * 9, g + 30) - 0.10 * (1 - doux(A.f / 0.14)) - 0.05 * (1 - doux(B.f / 0.16))), o: Math.max(1 - doux(A.f / 0.10), 0.8 * (1 - doux(B.f / 0.12)), 0.35 * (1 - doux(C.f / 0.12))), n: B.n, u: B.u, v: B.v }; }

/** Une nappe de roche : fn(i, j) rend { p, m, e } ; les normales sortent de la forme elle-même. `garde` : les carreaux à tailler. */
function nappe(F, nu, nv, fn, garde) {
  const S = []; for (let j = 0; j <= nv; j++) for (let i = 0; i <= nu; i++) S.push(fn(i, j)); const N = S.map(() => [0, 0, 0]), id = (i, j) => j * (nu + 1) + i, Q = [];
  for (let j = 0; j < nv; j++) for (let i = 0; i < nu; i++) { if (garde && !garde(i, j)) continue; const q = [id(i, j), id(i + 1, j), id(i + 1, j + 1), id(i, j + 1)]; Q.push(q); const n = v3.cross(v3.sub(S[q[2]].p, S[q[0]].p), v3.sub(S[q[3]].p, S[q[1]].p)); for (const k of q) for (let c = 0; c < 3; c++) N[k][c] += n[c]; }
  const P = S.map((s, k) => { F.en(s.m); return v3.len(N[k]) ? F.sommet(s.p, v3.nrm(N[k]), s.e) : -1; }); for (const q of Q) { const [a, b, c, d] = q.map((k) => P[k]); F.tri(a, b, c); F.tri(d, a, c); } // le dernier sommet donne la matière
}
/** Un gros rocher tombé là : boule taillée de plans, couverte de facettes. */
function rocher(F, c, r, g, plat = [1, 0.75, 0.9]) {
  const q = hasard(g * 31 + 7), P = Array.from({ length: 9 }, () => [v3.nrm([q() - 0.5, q() - 0.4, q() - 0.5]), 0.62 + 0.26 * q()]), n = Math.round(26 + 30 * r);
  nappe(F, n * 2, n, (i, j) => { const a = (i / (n * 2)) * TAU, b = (j / n - 0.5) * Math.PI, s = [Math.cos(b) * Math.sin(a), Math.sin(b), Math.cos(b) * Math.cos(a)]; let k = 1; for (const [m, d] of P) { const u = v3.dot(s, m); if (u > 0.05) k = Math.min(k, d / u); } const u = (i % (n * 2)) / (n * 2) * TAU * r, f = Math.cos(b), e = facette(s[0] * r * 2 + 9 + s[2] * r, s[1] * r * 2 + 5 + s[2] * r, 0.34, g, 1.2), h = k * r + (e.h * 0.35 + 0.02 * onde(s[0] * r * 9 + 40, s[1] * r * 9 + s[2] * r * 7 + 40, g)) * f; return { p: [c[0] + s[0] * h * plat[0], c[1] + s[1] * h * plat[1], c[2] + s[2] * h * plat[2]], m: M.basalte, e: 0.55 * (1 - doux(e.f / 0.12)) }; });
}

// ── les roches brutes, celles que broie la Raffinerie : gangue grise, éclats de teidite, de fer et de malachite
const MIN = [M.teidite, M.minerai, M.malachite, M.gangue];
function brute(G, b, g) {
  const E = eclats(b), q = hasard(g * 31 + 3); if (E.length === 1 && q() < 0.5) return roche(G.en(MIN[Math.floor(q() * 3)]), b, g, [1.1, 0.85, 1]);
  E.forEach((e, i) => G.dans(e.c, [0, 0, 0], () => { roche(G.en(M.gangue), e.r, g * 7 + i, [1, 0.92, 0.96]); for (let j = 0; j < (E.length === 6 ? 3 : 2); j++) { const d = v3.nrm([q() - 0.5, q() - 0.3, q() - 0.4]); G.en(MIN[(j + i + g) % 3]).dans(v3.mul(d, e.r * 0.63), [q() * 6, q() * 6, 0], () => roche(G, e.r * (0.30 + 0.14 * q()), g * 5 + i * 3 + j, [1.3, 0.7, 1])); } })); return G;
}

// ── les ROBX : trois au front de taille, derrière le tapis. Chacun dégage un bloc au marteau, le tire à la pince, pivote et le pose sur le tapis.
const PEAU = { 5: M.nuit, 6: M.canon, 7: M.neon, 8: M.verre, 9: M.ambre, 10: M.noir, 13: M.blindage, 14: M.orange, 15: M.laiton, 22: M.danger }, lus = {};
function sculpte(G, nom) { const { S, I: K } = (lus[nom] ??= (() => { const o = deplier(ROBX[nom]), { S, I } = o; for (let i = 0; i < I.length; i += 3) { const [a, b, c] = [S[I[i]], S[I[i + 1]], S[I[i + 2]]], n = v3.cross(v3.sub(b[0], a[0]), v3.sub(c[0], a[0])); for (const p of [a, b, c]) p[1] = v3.add(p[1], n); } return o; })()), N = S.map(([p, n, m, e]) => { G.en(PEAU[m] ?? M.acier); return G.sommet(p, n, e * 0.9); }); for (let i = 0; i < K.length; i += 3) G.tri(N[K[i]], N[K[i + 1]], N[K[i + 2]]); return G; }
const os = (A, B) => { const X = v3.nrm(v3.sub(B, A)); let Z = v3.cross(X, [0, 1, 0.001]); if (v3.len(Z) < 0.03) Z = v3.cross(X, [0.6, 0.2, 0.77]); Z = v3.nrm(Z); return mat.base(X, v3.cross(Z, X), Z, A); };
function coude(S, B, a, b, pole) { const v = v3.sub(B, S), l = v3.len(v) || 1e-4, D = Math.max(Math.abs(a - b) + 1e-3, Math.min(a + b - 1e-3, l)), e = v3.mul(v, 1 / l), c = (a * a + D * D - b * b) / (2 * a * D), s = Math.sqrt(Math.max(0, 1 - c * c)), p = v3.nrm(v3.sub(pole, v3.mul(e, v3.dot(pole, e)))); return v3.add(S, v3.add(v3.mul(e, a * c), v3.mul(p, a * s))); }
const RX = [2.72, 4.74, 6.76], POSE = 6.35, DT = 7.5, OFF = [-0.45, 2.15, 5.0].map((d) => d - POSE), BR = 0.25, ZF = -2.72, tour = (t, m) => ((t % m) + m) % m; // les postes ; l'instant où le bloc est lâché ; la durée d'un bloc ; leur décalage ; la taille du bloc ; le front
const NICHE = RX.map((x, i) => [x + 0.50, 0.92 + 0.05 * i, ZF]);
const degage = (p) => { const s = ph(p, 0.7, 3.25) * 6, k = Math.floor(s); return Math.min(1, (k + doux(cl((s - k) * 3.5))) / 6); }; // le bloc sort par à-coups, sous les coups

/** Le ROBX du poste i à l'instant t : sa place, ce que font ses bras. */
function robot(i, t) {
  const p = tour(t - OFF[i], DT), n = NICHE[i], vib = Math.sin((TAU * 210 * t) / T + i * 2), choc = 0.05 * tremble(t, PERCE + 0.05, 4, 40) + 0.03 * tremble(t, IMPACT + 0.04, 5, 44), w = souple(ph(p, 4.65, 5.85)) * (1 - souple(ph(p, 6.60, 7.45)));
  const tire = 0.10 * ph(p, 4.0, 4.55) ** 2 * (1 - souple(ph(p, 4.65, 5.4))), frappe = ph(p, 0.05, 0.2) * (1 - ph(p, 3.2, 3.32)), psi = mix(1.07, -1.15, w), z = mix(mix(-1.80, -1.93, souple(ph(p, 3.0, 3.7)) * (1 - ph(p, 5.95, 6.2))), -1.80, Math.min(1, w * 2.5)) + tire;
  const S = mat.mul(mat.pos(RX[i] + choc * 0.4, 0.004 + Math.abs(choc) * 0.4 + 0.004 * frappe * vib, z), mat.mul(mat.ry(psi), mat.rz(-0.05 * frappe + 0.9 * tire - choc))), A = (q) => mat.pt(S, q);
  const Sh = A([0.02, 0.97, -0.47]), Sp = A([0.02, 0.97, 0.47]);
  // le marteau : trois points autour du bloc, puis il se relève
  const pts = [[-0.27, 0.12], [-0.06, 0.30], [0.24, 0.20]].map(([u, v]) => [n[0] + u, n[1] + v, ZF - 0.02]), k = Math.min(2, Math.floor(ph(p, 0, 3.3) * 3)), f = ph(p, 0, 3.3) * 3 - k, repos = A([0.80, 0.98, -0.52]);
  let Q = k < 2 ? v3.mix(pts[k], pts[k + 1], doux((f - 0.80) / 0.20)) : pts[2]; Q = v3.add(Q, [0, 0, (k < 2 ? 0.16 * Math.sin(Math.PI * cl((f - 0.80) / 0.20)) : 0) - 0.05 * f * (f < 0.8 ? 1 : 0)]); const porte = doux(ph(p, 3.3, 3.9)) * (1 - doux(ph(p, 7.15, 7.5))); Q = v3.mix(Q, repos, porte); if (p > 6) Q = v3.mix(pts[0], repos, porte);
  const e = v3.nrm(v3.sub(Q, Sh)), Qf = v3.add(Q, v3.mul(e, 0.022 * frappe * vib)), Ge = v3.sub(Qf, v3.mul(e, 0.74));
  // la pince : au repos, sur le bloc, puis le bloc tenu
  const dehors = [n[0], n[1] + 0.02 * vib * (p > 4 && p < 4.5 ? 1 : 0), ZF + 0.34 * ph(p, 4.0, 4.6) ** 1.6], garde = A([0.90, 0.86, 0.34]), vide = A([0.64, 0.70, 0.36]), pose = [RX[i] + 0.22, Math.max(0.40, yb(RX[i] + 0.22) + 0.50), -0.60]; const tenu = v3.mix(v3.mix(dehors, garde, souple(ph(p, 4.5, 5.0))), pose, souple(ph(p, 5.55, 6.25)));
  const B = p < 3.95 ? v3.mix(vide, [n[0], n[1], ZF], souple(ph(p, 3.15, 3.8))) : p < POSE + 0.12 ? tenu : v3.mix(pose, vide, souple(ph(p, POSE + 0.12, 6.9))), ouv = p < 3.8 ? 0.25 : p < 3.95 ? mix(0.25, 0.19, ph(p, 3.8, 3.95)) : p < POSE - 0.05 ? 0.19 : mix(0.19, 0.25, ph(p, POSE - 0.05, POSE + 0.08));
  return { p, S, Sh, Sp, Q: Qf, Ge, B, ouv, tenu, frappe, vib, psi };
}
const APPUI = [0, 1, 2].map((i) => [0, 1].map((j) => { const O = mat.mul(mat.rz(-0.45), mat.mul(mat.ry(-2.22), mat.mul(mat.ry(i * 2 + j * 1.3), mat.rx(0.5 + j)))); return Math.max(...eclats(BR).map((e) => { const p = mat.pt(O, e.c); return e.r * 0.93 - (Math.cos(PB) * p[1] - Math.sin(PB) * p[0]); })) / Math.cos(PB); })); // ce que chaque bloc a sous lui, une fois couché sur le tapis
/** Le bloc j du poste i : dans la roche, dégagé, tenu, lâché, emporté. */
function blocRobx(i, j, t) {
  const a = tour(t - OFF[i] - j * DT, T), n = NICHE[i], O = mat.mul(mat.ry(i * 2 + j * 1.3), mat.rx(0.5 + j)); if (a < 0.65) return null;
  if (a < 3.95) return mat.mul(mat.pos(n[0], n[1], mix(ZF - 0.52, ZF, degage(a))), O);
  if (a < POSE) { const r = robot(i, t); return mat.mul(mat.pos(...r.tenu), mat.mul(mat.ry(r.psi - 1.07), O)); }
  const s = a - POSE, x0 = RX[i] + 0.22, y0 = Math.max(0.40, yb(x0) + 0.50), base = (x) => yb(x) + APPUI[i][j], tc = Math.sqrt((2 * (y0 - base(x0))) / G0), u = Math.max(0, s - tc), x = x0 + V * (u < 0.4 ? (u * u) / 0.8 : u - 0.2), y = s < tc ? y0 - 0.5 * G0 * s * s : base(x) + 0.05 * Math.max(0, Math.sin(cl(u / 0.24) * Math.PI)); if (x > BOUT - 0.3) return null;
  return mat.mul(mat.pos(x, y, -0.60), mat.mul(mat.rz(-0.45 * souple(cl(u / 0.4))), mat.mul(mat.ry(-2.22), O)));
}

export function excavation() {
  const F = new Forge(), G = new Forge(); let np = 1; const noms = {}, N = (n) => (noms[n] ??= np++), X = { axe: 'x' }, Z = { axe: 'z' };
  F.m = L0; F.sur(0); // tout le décor se dessine dans le repère de la machine

  // ── le sol : roche battue, percée du puits et de la tranchée du tapis
  const VIEUX = [5.9, 3.15], poste = (x, z) => doux((x - 1.4) / 0.5) * (1 - doux((x - 7.7) / 0.5)) * (1 - doux((z + 1.0) / 0.4)); // un ancien puits ; la bande où roulent les ROBX
  const TR = [XB - 0.10, 4.55, HB + 0.16]; // la tranchée : début, fin, demi-largeur
  const plan = (x, z) => { const d = Math.hypot(x, z), a = 1 - doux((d - 1.7) / 1.5), b = (1 - doux((Math.abs(z) - 1.75) / 0.8)) * (x < 2 && x > -5.6 ? 1 : 0), c = (1 - doux((Math.abs(z) - 1.05) / 0.7)) * doux((x - 1) / 0.5); return Math.max(a, b, c, poste(x, z), 1 - doux((Math.hypot(x - VIEUX[0], z - VIEUX[1]) - 1.35) / 0.5)); };
  const sol = (x, z) => { const r = relief(x + 40, z + 40, 500, 0.36), k = 1 - 0.94 * plan(x, z), zp = ZW - 0.55 * poste(x, -2), pied = (0.5 - 0.35 * poste(x, -2)) * Math.max(0, 1 - (z - zp) / 0.75) ** 2; return { y: r.h * k + 0.10 * onde(x * 0.5 + 9, z * 0.5 + 9, 77) * k + pied - 0.012, o: r.o * k, n: r.n, u: r.u - 40, v: r.v - 40 }; };
  const ECLATS = [], qe = hasard(91); // les minerais qui affleurent : mêmes éclats que dans les blocs
  const veine = (u, v, g) => { const c = Math.abs(v - 0.30 * u - 0.5 * onde(u * 0.5, 3, g)); return c; };
  { const x0 = -10.4, x1 = 14, z0 = ZW - 0.75, z1 = 7.4, p = 0.066, nu = Math.round((x1 - x0) / p), nv = Math.round((z1 - z0) / p), at = (i, j) => [x0 + ((x1 - x0) * i) / nu, z1 - ((z1 - z0) * j) / nv];
    nappe(F, nu, nv, (i, j) => { const [x, z] = at(i, j), s = sol(x, z), d = Math.hypot(x, z), fil = s.n < 0.46 - 0.36 * Math.min(1, Math.abs(z + 0.55 * x + 0.4) / 0.85) && plan(x, z) < 0.25; if (fil && qe() < 0.10) { const r = 0.035 + 0.085 * qe() ** 2; ECLATS.push([[x, s.y + 0.02, z], r, s.n < 0.07 ? M.teidite : qe() < 0.25 ? M.malachite : M.minerai]); } return { p: [x, s.y + (fil ? 0.03 : 0), z], m: fil ? (s.n < 0.07 ? M.filonrose : M.minerai) : M.basalte, e: Math.min(1, s.o * 0.62 + 0.30 * doux((2.3 - d) / 0.9)) }; },
      (i, j) => { const [x, z] = at(i + 0.5, j + 0.5); return Math.hypot(x, z) > RT + 0.10 && Math.hypot(x - VIEUX[0], z - VIEUX[1]) > RT + 0.27 && !(x > TR[0] && x < TR[1] && Math.abs(z) < TR[2]); }); }
  // le puits, taillé par la vis : des stries en hélice, le filon qui le traverse
  for (const [px, pz] of [[0, 0], VIEUX]) { const nu = px ? 96 : 144, nv = px ? 80 : 190, y1 = 0.02, y0 = -4.9; nappe(F, nu, nv, (i, j) => { const a = (i / nu) * TAU, y = mix(y0, y1, j / nv), u = i === nu ? 0 : (i / nu) * 6.6, r = relief(u + 60, y + 60, 700, 0.30), rr = RT + 0.05 + Math.max(-0.03, r.h * 0.5) + 0.032 * (1 - ((((y / 0.13 + a / TAU) % 1) + 1) % 1)) - 0.02, f = r.n < 0.95 - 0.9 * Math.min(1, Math.abs(y + 0.95 + 0.45 * Math.sin(a + 0.6)) / 0.55); const re = y > -0.22 ? RT + 0.05 : rr; return { p: [px + re * Math.cos(a), y, pz + re * Math.sin(a)], m: f ? (r.n < 0.45 ? M.filonrose : M.minerai) : M.basalte, e: Math.min(1, r.o * 0.6 + 1.1 * doux((-0.05 - y) / 1.5)) }; }); F.en(M.noir).cyl([px, y0 - 0.02, pz], RT + 0.2, 0.03); }
  F.en(M.acier).tour([VIEUX[0], 0, VIEUX[1]], [[RT + 0.40, -0.15], [RT + 0.40, 0.03], [RT + 0.33, 0.09], [RT + 0.06, 0.09], [RT + 0.015, 0.06], [RT + 0.015, -0.20]], { seg: 96, ch: 0.012 }); // un ancien puits, vidé
  // le collier du puits : couronne d'acier segmentée, boulonnée dans la roche
  F.en(M.acier).tour([0, 0, 0], [[RT + 0.36, -0.1], [RT + 0.36, 0.02], [RT + 0.30, 0.075], [RT + 0.06, 0.075], [RT + 0.015, 0.045], [RT + 0.015, -0.20]], { seg: 96, ch: 0.012 }); F.en(M.ambre).bague([0, 0.078, 0], RT + 0.115, RT + 0.05, 0.012, { seg: 96 });
  for (let k = 0; k < 12; k++) F.dans([0, 0, 0], [0, (k / 12) * TAU, 0], () => { F.en(M.noir).boite([RT + 0.24, 0.076, 0], [0.11, 0.003, 0.008], 0.001); F.en(M.canon).vis([RT + 0.24, 0.078, 0.18], 0.030).vis([RT + 0.24, 0.078, -0.18], 0.030); });

  const DEMIS = [-4.05, -2.05, 8.75];
  // ── la paroi du fond, qui se referme à gauche, et la voûte qui avance
  { const P = [[-9.6, 6.5], [-9.0, 3.4], [-7.8, 1.2], [-6.6, -0.6], [-5.45, -2.2], [-3.4, ZW + 0.10], [-1.6, ZW - 0.10], [-1.0, ZW - 0.42], [1.0, ZW - 0.42], [1.5, ZW - 0.20], [2.1, -2.80], [7.5, -2.80], [8.2, ZW - 0.10], [10, ZW + 0.1], [14, ZW]], l = [0]; for (let i = 1; i < P.length; i++) l.push(l[i - 1] + Math.hypot(P[i][0] - P[i - 1][0], P[i][1] - P[i - 1][1])); const L = l[l.length - 1];
    const lieu = (u) => { let i = 1; while (i < P.length - 1 && l[i] < u) i++; const k = (u - l[i - 1]) / (l[i] - l[i - 1]), a = P[i - 1], b = P[i], c = P[Math.min(P.length - 1, i + 1)], z = P[Math.max(0, i - 2)], t = (p, q) => v3.nrm([q[0] - p[0], q[1] - p[1], 0]), T0 = t(z, b), T1 = t(a, c), d = v3.nrm(v3.mix(T0, T1, k)); return { x: mix(a[0], b[0], k), z: mix(a[1], b[1], k), nx: -d[1], nz: d[0] }; };
    const p = 0.055, nu = Math.round(L / p), nv = Math.round(8.4 / p); nappe(F, nu, nv, (i, j) => { const u = (i / nu) * L, y = -0.35 + (8.4 * j) / nv, q = lieu(u), r = relief(u, y + 20, 900, 1), niche = doux((1.35 - Math.abs(q.x)) / 0.3) * (q.z < -2 ? 1 : 0), av = 0.09 * Math.max(0, Math.min(y, 4.2) - 0.4) ** 1.7 * (1 - niche), rose = r.n < 0.92 - 0.80 * Math.min(1, veine((q.x - 4.7) * 0.45, y - 1.05, 60) / 0.50), vert = !rose && r.n < 0.75 - 0.75 * Math.min(1, veine(4.2 - q.x * 0.8, y - 0.9, 61) / 0.42), brun = !rose && !vert && r.n > 0.30 + 0.70 * Math.min(1, veine(q.x + 3.2, y - 1.2, 62) / 0.55), fil = rose || vert || brun;
      // les demi-puits : la paroi garde la trace des forages d'avant
      const taille = q.x > 1.9 && q.x < 7.7 ? 1 : 0; let demi = 0, bordp = 0; for (const c of DEMIS) { const d = Math.abs(q.x - c) / 0.96; if (d < 1) { demi = Math.sqrt(1 - d * d); bordp = doux((d - 0.86) / 0.12); } }
      let creux = 0; if (taille) for (const [nx, ny] of NICHE) creux = Math.max(creux, 1 - doux((Math.hypot(q.x - nx, y - ny) - 0.20) / 0.20));
      const h = demi ? r.h * 0.22 + av - 0.62 * demi + 0.035 * (1 - ((((y / 0.17) % 1) + 1) % 1)) : r.h * (1 - 0.6 * niche) * (taille ? 0.55 : 1) + (taille ? av * 0.75 : av) + (fil ? 0.05 : 0) - 0.16 * creux - taille * 0.14 * (1 - doux((y - 0.35) / 0.25));
      if (fil && !demi && y > 0.1 && y < 3.6 && q.x > -8 && q.x < 11 && qe() < (taille ? 0.10 : 0.05)) { const r = 0.045 + 0.10 * qe() ** 2; ECLATS.push([[q.x + q.nx * (h - r * 0.15), y, q.z + q.nz * (h - r * 0.15)], r, rose ? M.teidite : vert ? M.malachite : M.minerai]); }
      return { p: [q.x + q.nx * h, y, q.z + q.nz * h], m: rose ? M.filonrose : vert ? M.filonvert : brun ? M.minerai : creux > 0.2 || (taille && y < 1.7 && r.n > 0.5) ? M.gangue : M.basalte, e: Math.min(1, r.o * 0.7 + 0.45 * bordp + 0.75 * creux) }; }); }
  ECLATS.forEach(([p, r, m], i) => F.en(m).dans(p, [qe() * 6, qe() * 6, qe() * 6], () => roche(F, r, 6000 + i, [1.25, 0.75, 1])));
  // les déblais des marteaux, au pied du front de taille
  for (let i = 0; i < 150; i++) { const x = 1.9 + 5.7 * qe(), z = -2.76 + 0.16 * qe(), r = 0.025 + 0.065 * qe() ** 2, u = qe(); F.en(u < 0.6 ? M.gangue : MIN[Math.floor((u - 0.6) * 7.4)]).dans([x, sol(x, z).y + r * (0.4 + 0.9 * qe()), z], [qe() * 6, qe() * 6, 0], () => roche(F, r, 7000 + i, [1.1, 0.8, 1])); }
  // éboulis au pied de la paroi, gros rochers du premier plan
  for (const [x, z, r, g] of [[-6.9, 2.2, 1.0, 3], [-5.6, 3.9, 1.25, 4], [-3.6, 4.6, 0.62, 5], [9.6, 3.9, 1.3, 6], [7.4, 4.4, 0.72, 7], [-5.9, -0.4, 0.55, 8], [13.3, 3.0, 1.15, 12], [11.7, 2.5, 0.55, 21], [12.0, -1.6, 1.5, 13]]) rocher(F, [x, sol(x, z).y + r * 0.22, z], r, g);
  { const q = hasard(64), libre = (x, z, r) => plan(x, z) < 0.25 && !(x > 1.4 && x < 7.8 && z < -1.0) && Math.hypot(x, z) > 2 && !(x > 1 && Math.abs(z) < 1.5) && !(Math.abs(x) < 1.6 && z < 0); for (let i = 0; i < 460; i++) { const x = -7 + 18 * q(), z = ZW + 0.2 + 7 * q() ** 1.5, r = 0.022 + 0.10 * q() ** 3; if (!libre(x, z, r)) continue; const u = q(); F.en(u < 0.62 ? M.gangue : MIN[Math.floor((u - 0.62) * 7.8)]).dans([x, sol(x, z).y + r * 0.35, z], [q() * 6, q() * 6, q() * 6], () => roche(F, r, 5000 + i, [1.1, 0.8, 1])); } }
  // ── le soutènement : des cintres d'acier plaqués contre la roche
  const CINTRES = [-6.0, -3.05, 1.56, 3.78, 5.80, 7.86], zc = (x) => (x < -4 ? -0.55 : x < -3 ? ZW + 0.72 : x > 1.8 && x < 7.6 ? -2.56 : ZW + 0.42);
  for (const x of CINTRES) F.dans([x, 0, zc(x)], [0, x < -4 ? 0.75 : 0, 0], () => { F.en(M.nuit).boite([0, 2.4, 0], [0.17, 2.5, 0.035], 0.015).boite([0, 2.4, -0.22], [0.17, 2.5, 0.035], 0.015); F.en(M.canon).boite([0, 2.4, -0.11], [0.045, 2.5, 0.09], 0.008); F.en(M.acier).boite([0, 0.06, -0.06], [0.30, 0.06, 0.26], 0.02); for (const [a, b] of [[-0.23, 0.12], [0.23, 0.12]]) F.vis([a, 0.12, b], 0.030); for (let y = 0.55; y < 4; y += 0.62) for (const s of [-1, 1]) F.en(M.acier).vis([s * 0.115, y, 0.035], 0.018, 'z'); F.en(M.nuit).boite([0, 1.62, -0.45], [0.10, 0.10, 0.30], 0.02); });
  // les lisses entre deux cintres, tenues par des ancrages
  for (const [a, b] of [[1.56, 3.78], [3.78, 5.80], [5.80, 7.86]]) for (const y of [2.05]) { F.en(M.canon).boite([(a + b) / 2, y, -2.50], [(b - a) / 2 - 0.10, 0.075, 0.05], 0.015); }
  // la fleur de lys, coulée dans une plaque du cintre
  F.dans([3.78, 1.12, zc(3.78) + 0.045], () => { F.en(M.blindage).boite([0, 0, 0], [0.27, 0.33, 0.03], 0.025); for (const a of [-1, 1]) for (const b of [-1, 1]) F.en(M.acier).vis([a * 0.215, b * 0.275, 0.03], 0.016, 'z'); coulee(F, [0, 0.045, 0.031], 0.42, M.clair); });
  // les projecteurs du chantier, sur les cintres
  const PROJ = [[-3.05, 1.75], [5.80, 1.62], [7.86, 1.62]]; for (const [x, y] of PROJ) F.dans([x, y, zc(x) + 0.05], () => { F.en(M.canon).boite([0, 0.0, 0.05], [0.05, 0.05, 0.06], 0.01); F.dans([0, 0, 0.17], [0.45, 0, 0], () => { F.en(M.ambre).boite([0, 0, 0], [0.24, 0.10, 0.06], 0.02); F.en(M.neon).boite([0, 0, 0.062], [0.20, 0.065, 0.004], 0.003); for (const s of [-0.13, 0, 0.13]) F.en(M.canon).boite([s, 0, 0.07], [0.006, 0.085, 0.004], 0.002); }); });

  // ── le mât : deux poutres-caissons ancrées dans la roche, la crémaillère entre elles
  { const zm = MAT0 - 0.22; F.en(M.blindage).boite([0, 0.13, zm - 0.02], [1.12, 0.13, 0.42], 0.05); F.en(M.danger).boite([0, 0.13, zm + 0.405], [1.0, 0.045, 0.004], 0.002); for (const s of [-1, 1]) { F.en(M.acier).cyl([s * 0.96, 0.285, zm + 0.22], 0.085, 0.03).vis([s * 0.96, 0.315, zm + 0.22], 0.045);
      F.en(M.blindage).boite([s * 0.58, 3.2, zm], [0.17, 3.1, 0.21], 0.035); F.en(M.poli).boite([s * 0.58, 3.2, zm + 0.225], [0.075, 3.1, 0.022], 0.008); for (let y = 0.65; y < 5; y += 0.78) { F.en(M.ambre).boite([s * 0.58, y, zm], [0.183, 0.05, 0.222], 0.012); F.en(M.acier).vis([s * 0.70, y + 0.16, zm + 0.21], 0.020, 'z').vis([s * 0.46, y + 0.16, zm + 0.21], 0.020, 'z'); }
      F.en(M.canon).cyl([s * 0.90, 2.2, zm + 0.02], 0.085, 2.0, { seg: 28 }); F.en(M.nuit).dans([s * 0.72, 0.62, zm - 0.02], [0, 0, s * 0.55], () => F.boite([0, 0, 0], [0.05, 0.5, 0.12], 0.02)); }
    F.en(M.noir).boite([0, 3.2, zm - 0.12], [0.42, 3.1, 0.03], 0.01); F.en(M.nuit).boite([0, 3.2, zm - 0.02], [0.16, 3.1, 0.08], 0.02); F.en(M.acier); for (let y = 0.35; y < 5.2; y += 0.105) F.pave([0, y, zm + 0.085], [0.115, 0.028, 0.035], 0.010); for (let y = 1.04; y < 5; y += 1.56) F.en(M.canon).boite([0, y, zm - 0.06], [0.42, 0.09, 0.05], 0.02); }

  // ── les rails du couloir
  for (const s of [-1, 1]) { const z = s * (WC + 0.16); F.en(M.canon).boite([-1.85, 0.0, z], [3.65, 0.035, 0.115], 0.012); F.en(M.poli).boite([-1.85, 0.055, z], [3.65, 0.028, 0.032], 0.010); for (let x = -5.3; x < 1.8; x += 0.62) F.en(M.acier).vis([x, 0.035, z + 0.080], 0.018); for (const x of [-5.42, 1.72]) { F.en(M.ambre).boite([x, 0.14, z], [0.07, 0.12, 0.10], 0.025); F.en(M.noir).boite([x + (x < 0 ? 0.085 : -0.085), 0.15, z], [0.02, 0.06, 0.06], 0.01); } }

  // ── la tranchée et le tapis
  { const [a, b, w] = TR; F.en(M.blindage).boite([(a + b) / 2, 0.005, w + 0.05], [(b - a) / 2 + 0.1, 0.045, 0.075], 0.018).boite([(a + b) / 2, 0.005, -w - 0.05], [(b - a) / 2 + 0.1, 0.045, 0.075], 0.018).boite([b + 0.05, 0.005, 0], [0.075, 0.045, w + 0.12], 0.018); F.en(M.nuit); for (const s of [-1, 1]) F.boite([(a + b) / 2, -0.5, s * (w + 0.02)], [(b - a) / 2, 0.5, 0.03], 0.01); F.boite([a - 0.02, -0.5, 0], [0.03, 0.5, w], 0.01).boite([b + 0.02, -0.5, 0], [0.03, 0.5, w], 0.01); F.en(M.noir).boite([(a + b) / 2, -1.0, 0], [(b - a) / 2, 0.03, w], 0.01); for (let x = a + 0.3; x < b; x += 0.7) for (const s of [-1, 1]) F.en(M.acier).vis([x, 0.05, s * (w + 0.05)], 0.022); }
  const PT = mat.mul(mat.pos(XB, yb(XB), 0), mat.rz(PB)), LB = (BOUT - XB) / Math.cos(PB); G.sur(N('tapis')).en(M.tapis).boite([LB / 2, -0.030, 0], [LB / 2, 0.030, HB], 0.006);
  F.dans(PT, () => { for (const s of [-1, 1]) { F.en(M.nuit).boite([LB / 2, -0.06, s * (HB + 0.055)], [LB / 2, 0.15, 0.032], 0.016); F.en(M.poli).boite([LB / 2, 0.10, s * (HB + 0.055)], [LB / 2, 0.012, 0.038], 0.006); for (let x = 0.35; x < LB; x += 0.55) { F.en(M.acier).cyl([x, -0.09, s * (HB + 0.095)], 0.048, 0.014, { ...Z, seg: 16 }); F.en(M.poli).cyl([x, -0.09, s * (HB + 0.112)], 0.018, 0.008, { ...Z, seg: 8 }); }
      // les bavettes, là où les roches tombent
      F.en(M.blindage).boite([0.92, 0.30, s * (HB + 0.085)], [0.92, 0.21, 0.026], 0.014); F.en(M.ambre).boite([0.92, 0.515, s * (HB + 0.085)], [0.94, 0.028, 0.042], 0.012); for (const x of [0.15, 0.92, 1.68]) F.en(M.nuit).boite([x, 0.24, s * (HB + 0.125)], [0.045, 0.26, 0.020], 0.012); }
    F.en(M.noir).boite([LB / 2, -0.17, 0], [LB / 2, 0.05, HB], 0.02); F.en(M.acier).cyl([0.02, -0.075, 0], 0.075, HB, { ...Z, seg: 24 }); });
  for (const x of [5.3, 7.0, 8.7, 10.4]) { const y = yb(x) - 0.2, b = sol(x, 0).y; for (const s of [-1, 1]) { F.en(M.nuit).boite([x, (y + b) / 2, s * (HB - 0.06)], [0.075, (y - b) / 2, 0.055], 0.018); F.en(M.acier).boite([x, b + 0.03, s * (HB - 0.06)], [0.17, 0.035, 0.12], 0.012); } F.en(M.canon).boite([x, y - 0.05, 0], [0.09, 0.05, HB], 0.015); }
  F.m = I;

  // ── la vis : âme, trois tours de filets, couteaux, pilote ; repère : origine à la pointe
  G.sur(N('vis')).dans(COUCHE, () => {
    const helice = (y0, y1, de, r0, r1, ep) => { const n = Math.round(((y1 - y0) / PAS) * 72), A = []; for (let i = 0; i <= n; i++) { const y = mix(y0, y1, i / n), a = de + ((y - y0) / PAS) * TAU, c = Math.cos(a), s = Math.sin(a), P = (r, h) => [r * c, y + h, r * s], nn = (r, sg) => { const k = PAS / (TAU * r), l = Math.hypot(1, k); return [(sg * k * s) / l, sg / l, (-sg * k * c) / l]; }, ro = [c, 0, s], b = 0.018, rm = r1 - 0.06;
        A.push([G.sommet(P(r0, ep), nn(r0, 1), 0), G.sommet(P(rm, ep), nn(rm, 1), 0.1), G.sommet(P(r1 - b, ep), nn(r1, 1), 1), G.sommet(P(r1, ep - b), ro, 1), G.sommet(P(r1, -ep + b), ro, 1), G.sommet(P(r1 - b, -ep), nn(r1, -1), 1), G.sommet(P(rm, -ep), nn(rm, -1), 0.1), G.sommet(P(r0, -ep), nn(r0, -1), 0)]); }
      for (let i = 0; i < n; i++) for (let k = 0; k < 7; k++) G.quad(A[i][k], A[i + 1][k], A[i + 1][k + 1], A[i][k + 1]); };
    G.en(M.foret); helice(Y0, Y1, 0, R0 - 0.02, R, EP); helice(Y0, Y0 + PAS * 0.5, Math.PI, R0 - 0.02, R, EP + 0.01); G.cyl([0, (Y0 + LT) / 2 - 0.05, 0], R0, (LT - Y0) / 2 + 0.05, { seg: 40 });
    for (const d of [0, Math.PI]) G.dans([0, Y0 - 0.02, 0], [0, -d, 0], () => { G.en(M.canon).dans([R * 0.60, 0, 0.045], [-0.5, 0, 0], () => G.boite([0, -0.03, 0], [R * 0.37, 0.10, 0.045], 0.015)); for (let k = 0; k < 5; k++) G.en(M.acier).dans([0.34 + k * 0.145, -0.10, -0.01], [-0.5, 0, 0], () => G.tour([0, 0, 0], [[0, -0.12], [0.045, -0.02], [0.05, 0.05], [0, 0.05]], { seg: 10, ch: 0.004 })); });
    G.en(M.canon).tour([0, 0, 0], [[0, 0], [0.05, 0.05], [0.15, 0.24], [0.21, 0.32], [0, 0.32]], { seg: 24 }); for (let k = 0; k < 6; k++) { const a = k * 1.05; G.en(M.poli).dans([Math.cos(a) * (0.07 + k * 0.018), 0.10 + k * 0.035, Math.sin(a) * (0.07 + k * 0.018)], [0, -a, -0.5], () => G.boite([0.03, 0, 0], [0.045, 0.022, 0.022], 0.006)); }
    G.en(M.acier).cyl([0, LT - 0.10, 0], 0.40, 0.10, { seg: 48 }).couronne([0, LT, 0], 0.325, 10, 0.028); G.en(M.ambre).bague([0, LT - 0.24, 0], 0.30, 0.2, 0.035, { seg: 40 }); });

  // ── la tête : réducteur, deux moteurs, chariot qui mord la crémaillère ; repère : dessous de la tête, sur l'axe de la vis
  { const g = G.sur(N('tete')), zc2 = MAT0 + 0.13; g.en(M.canon).cyl([0, 0.17, 0], 0.60, 0.15, { seg: 64 }); g.en(M.acier).cyl([0, 0.03, 0], 0.46, 0.05, { seg: 48 }).couronne([0, 0.32, 0], 0.52, 16, 0.024); g.en(M.ambre).dans(DEBOUT, () => g.dans([0, 0, 0.66], () => g.profil([[-0.86, -0.42], [-0.62, -0.72], [0.62, -0.72], [0.86, -0.42], [0.86, 0.62], [0.56, 0.86], [-0.56, 0.86], [-0.86, 0.62]], 0.33, 0.05)));
    g.en(M.nuit).boite([0, 0.68, 0.725], [0.50, 0.20, 0.022], 0.015); g.en(M.ouies).boite([0.19, 0.68, 0.75], [0.26, 0.145, 0.006], 0.004); g.en(M.orange).boite([-0.34, 0.76, 0.75], [0.055, 0.03, 0.006], 0.004); g.en(M.neon).boite([-0.34, 0.63, 0.75], [0.055, 0.012, 0.006], 0.003); g.en(M.danger).boite([0, 0.375, 0.725], [0.58, 0.03, 0.006], 0.002);
    for (const s of [-1, 1]) { g.en(M.nuit).cyl([s * 0.42, 1.42, 0.08], 0.30, 0.44, { seg: 44 }); g.en(M.canon); for (let k = 0; k < 14; k++) g.dans([s * 0.42, 1.42, 0.08], [0, (k / 14) * TAU, 0], () => g.boite([0.315, 0, 0], [0.022, 0.36, 0.010], 0.004)); g.en(M.acier).cyl([s * 0.42, 1.02, 0.08], 0.35, 0.035, { seg: 44 }).cyl([s * 0.42, 1.88, 0.08], 0.31, 0.03, { seg: 44 }).couronne([s * 0.42, 1.055, 0.08], 0.32, 8, 0.02); g.en(M.ambre).cyl([s * 0.42, 1.94, 0.08], 0.20, 0.05, { seg: 32 });
      g.en(M.blindage).boite([s * 0.66, 0.66, -0.86], [0.10, 0.44, 0.52], 0.04).boite([s * 0.58, 0.66, zc2 - 0.02], [0.24, 0.78, 0.075], 0.03); g.en(M.acier).cyl([s * 0.58, 0.05, zc2 + 0.09], 0.08, 0.05, Z).cyl([s * 0.58, 1.28, zc2 + 0.09], 0.08, 0.05, Z); g.en(M.canon).boite([s * 0.80, 0.66, zc2 - 0.10], [0.04, 0.70, 0.12], 0.02); }
    g.en(M.canon).boite([0, 0.66, -1.16], [0.56, 0.34, 0.22], 0.05); g.en(M.nuit).cyl([0, 1.10, -1.30], 0.20, 0.16, { seg: 32 }); }

  // ── le couloir : fond d'acier poli par les roches, joues, chariot
  { const g = G.sur(N('couloir')), xm = (XC0 + XC1) / 2, inc = mat.mul(mat.pos(xm, yc(xm), 0), mat.rz(-PC)), lon = (x) => (x - xm) / Math.cos(PC), a = lon(XC0) - 0.04, b = lon(XC1), m = lon(XT), e = 0.06;
    g.dans(inc, () => { g.en(M.usee).dans(DEBOUT, () => g.dans([0, 0, -0.035], () => g.profil([[a, -WC - e], [m, -WC - e], [b, -WL - e], [b, WL + e], [m, WC + e], [a, WC + e]], 0.034, 0.012))); g.en(M.canon); for (let x = a + 0.45; x < b - 0.1; x += 0.62) { const w = x < m ? WC : WC - ((WC - WL) * (x - m)) / (b - m); g.boite([x, -0.10, 0], [0.05, 0.05, w], 0.015); }
      const lt = Math.hypot(b - m, WC - WL), an = Math.atan2(WC - WL, b - m); for (const s of [-1, 1]) { const joue = (l) => { g.en(M.blindage).boite([0, HC / 2 - 0.05, 0], [l, HC / 2 + 0.04, 0.030], 0.014); g.en(M.usee).boite([0, HC / 2 - 0.06, -s * 0.030], [l - 0.05, HC / 2 - 0.06, 0.006], 0.004); g.en(M.ambre).boite([0, HC, 0], [l, 0.030, 0.050], 0.014); for (let x = -l + 0.2; x < l; x += 0.5) g.en(M.nuit).boite([x, HC / 2 - 0.06, s * 0.045], [0.030, HC / 2, 0.022], 0.010); };
        g.dans([(a + m) / 2, 0, s * (WC + 0.036)], () => joue((m - a) / 2)); g.dans([(m + b) / 2, 0, s * ((WC + WL) / 2 + 0.036)], [0, s * an, 0], () => joue(lt / 2)); }
      g.en(M.blindage).boite([a - 0.03, HC / 2 - 0.05, 0], [0.035, HC / 2 + 0.04, WC + 0.06], 0.014); g.en(M.ambre).boite([a - 0.03, HC, 0], [0.055, 0.030, WC + 0.07], 0.014); });
    for (const s of [-1, 1]) { const z = s * (WC + 0.16); g.en(M.nuit).boite([-0.20, 0.27, z], [1.36, 0.075, 0.060], 0.02); g.en(M.ambre).boite([1.18, 0.27, z], [0.05, 0.095, 0.075], 0.015); for (const x of [-1.32, -0.1, 0.92]) { g.en(M.canon).cyl([x, 0.155, z], 0.072, 0.045, { ...Z, seg: 24 }); g.en(M.poli).cyl([x, 0.155, z + s * 0.05], 0.030, 0.010, { ...Z, seg: 12 }); } for (const x of [-1.38, -0.62, 0.16]) { const h = yc(x) - 0.10; g.en(M.nuit).boite([x, (h + 0.32) / 2, z - s * 0.015], [0.055, Math.max(0.03, (h - 0.32) / 2), 0.045], 0.014); } }
    g.en(M.nuit).boite([-1.42, 0.56, 0], [0.10, 0.30, WC + 0.12], 0.03); g.en(M.canon).cyl([-1.60, 0.62, 0.55], 0.20, 0.10, { ...X, seg: 32 }).cyl([-1.60, 0.62, -0.55], 0.20, 0.10, { ...X, seg: 32 }); }

  // ── les roches brutes, celles qui montent sur le tapis de la Fonderie
  const RO = AVALANCHE ? AVALANCHE.r : [], dat = (() => { if (!AVALANCHE) return null; const s = atob(AVALANCHE.d), u = new Uint8Array(s.length); for (let i = 0; i < s.length; i++) u[i] = s.charCodeAt(i); return new Int16Array(u.buffer); })(); let deb = 0; const LIEU = RO.map(([b, g, d, n]) => { const o = deb; deb += n * 6; return { b, g, d, n, o }; });
  for (const s of [0, 1]) LIEU.forEach((r, i) => { G.sur(N('r' + s + '/' + i)).marque(20 + (r.g % 200)); brute(G, r.b, r.g); });
  const quat = (o) => { const x = dat[o + 3] / 32000, y = dat[o + 4] / 32000, z = dat[o + 5] / 32000; return [x, y, z, Math.sqrt(Math.max(0, 1 - x * x - y * y - z * z))]; };
  const lire = (r, k, f) => { const a = r.o + k * 6, b = r.o + Math.min(r.n - 1, k + 1) * 6, p = [0, 1, 2].map((i) => mix(dat[a + i], dat[b + i], f) / 600), qa = quat(a), qb = quat(b), sg = qa.reduce((s, x, i) => s + x * qb[i], 0) < 0 ? -1 : 1, q = qa.map((x, i) => mix(x, qb[i] * sg, f)), l = Math.hypot(...q) || 1, [x, y, z, w] = q.map((v) => v / l); return [1 - 2 * (y * y + z * z), 2 * (x * y + z * w), 2 * (x * z - y * w), 2 * (x * y - z * w), 1 - 2 * (x * x + z * z), 2 * (y * z + x * w), 2 * (x * z + y * w), 2 * (y * z - x * w), 1 - 2 * (x * x + y * y), ...p]; };
  const surVis = (t) => mat.mul(mat.pos(0, pointe(t), 0), mat.ry(angle(t))), inverse = (m) => { const r = [m[0], m[3], m[6], m[1], m[4], m[7], m[2], m[5], m[8], 0, 0, 0], p = mat.dir(r, [m[9], m[10], m[11]]); r[9] = -p[0]; r[10] = -p[1]; r[11] = -p[2]; return r; };
  for (const r of LIEU) { r.t0 = AVALANCHE.de + r.d / AVALANCHE.ips; r.t1 = r.t0 + (r.n - 1) / AVALANCHE.ips; r.v = mat.mul(inverse(surVis(r.t0)), lire(r, 0, 0)); r.f = lire(r, r.n - 1, 0); }
  /** Une roche à l'instant t du chantier : portée par la vis, en chute, puis portée par le tapis. */
  const place = (r, t, SV) => { if (t < MONTE[0] - 0.6) return null; if (t < r.t0) return mat.mul(SV, r.v); if (t < r.t1) { const x = (t - r.t0) * AVALANCHE.ips, k = Math.floor(x); return lire(r, k, x - k); } const d = V * (t - r.t1), m = r.f.slice(); m[9] += d * Math.cos(PB); m[10] += d * Math.sin(PB); return m[9] > BOUT - 0.3 ? null : m; };
  // quelques pierres du sol, qui sautent au choc
  const PIERRES = [[-2.3, 2.35, 0.13], [-1.0, 2.45, 0.09], [0.9, 2.3, 0.12], [2.2, 2.0, 0.10], [-3.1, 2.1, 0.08], [1.5, 2.9, 0.15], [-1.9, 3.0, 0.11], [3.3, 1.75, 0.09]].map(([x, z, r], i) => ({ x, z, r, y: sol(x, z).y + r * 0.55, i })); for (const p of PIERRES) { G.sur(N('p' + p.i)).marque(230 + p.i); brute(G, p.r, 400 + p.i); }
  for (let i = 0; i < 3; i++) { const g = (n, f) => sculpte(G.sur(N(n)), f); g('rc' + i, 'robxCorps'); for (const s of [0, 1]) { g('rb' + i + s, 'robxBras'); g('ra' + i + s, 'robxAvant'); g('rm' + i + s, 'robxMors'); G.sur(N('bl' + i + s)).marque(30 + i * 20 + s * 9); brute(G, BR, 700 + i * 2 + s); } g('rh' + i, 'robxMarteau'); g('rp' + i, 'robxPince'); }
  if (np > 1020) throw new Error('trop de pièces : ' + np);

  // ── l'image à l'instant t
  const BLANC = [1, 0.93, 0.82], FROID = [0.72, 0.86, 1], FEU = [1, 0.40, 0.09], cle = { dir: [-0.40, 0.82, 0.42], col: [3.0, 2.9, 2.75] }, teinte = [0.016, 0.021, 0.029], brume = [0.030, 0.008], flaques = new Float32Array(24);
  const rouge = (t) => (t < IMPACT ? 0.62 * 0 : t < MONTE[1] ? 0.86 * ph(t, IMPACT, PERCE) ** 0.8 + 0.12 * ph(t, PERCE, PERCE + 0.1) - 0.10 * ph(t, ARRET, MONTE[1]) : 0.88 * Math.exp(-(t - MONTE[1]) * 0.62) * (1 - ph(t, 10.5, 13.5))), effort = (t) => (t < IMPACT || t > ARRET ? 0 : t < BLOQUE ? 0.55 : t < PERCE ? mix(0.6, 1, ph(t, BLOQUE, PERCE)) : 0.9 * (1 - ph(t, 5.3, ARRET)));
  function pose(t, E) {
    const Y = pointe(t), ef = effort(t), secoue = 0.35 * tremble(t, IMPACT, 5, 60) + 0.5 * tremble(t, PERCE, 4.5, 64) + 0.25 * tremble(t, ENTRE[1], 8, 56), vib = ef * 0.006 * Math.sin((TAU * 210 * t) / T), S = mat.mul(L0, mat.mul(mat.pos(vib, Y, vib * 0.7), mat.ry(angle(t)))), eclair = 0.8 * (t > IMPACT ? Math.exp(-(t - IMPACT) * 7) : 0) + 1.3 * (t > PERCE ? Math.exp(-(t - PERCE) * 4.5) : 0);
    E.met(N('vis'), mat.mul(S, LEVE), [rouge(t), -2.05, -0.12]).met(N('tete'), mat.mul(L0, mat.pos(vib * 1.4, Y + LT + 0.006 * secoue, 0)), [0.4 + 1.1 * ef]).met(N('tapis'), mat.mul(L0, PT), [0, V * t, HB]);
    const vc = t > DEVISSE && t < 13.7 ? 0.006 * Math.sin((TAU * 180 * t) / T) * doux((t - DEVISSE) / 0.3) * (1 - ph(t, 13.2, 13.7)) : 0; E.met(N('couloir'), mat.mul(L0, mat.pos(couloir(t) + vc, 0, 0)));
    for (const s of [0, 1]) { const u = t + s * T, SV = mat.mul(mat.pos(0, pointe(t), 0), mat.ry(angle(t))); LIEU.forEach((r, i) => { const m = s && u < r.t1 ? null : place(r, u, SV); E.met(N('r' + s + '/' + i), m ? mat.mul(L0, m) : HORS); }); }
    for (const p of PIERRES) { const saut = (t0, f) => { const d = t - t0 - 0.02 * p.i, v = f * (0.7 + 0.3 * Math.sin(p.i * 5)), w = (2 * v) / 9; return d < 0 || d > w ? 0 : v * d - 4.5 * d * d; }, h = saut(IMPACT, 1.1) + saut(PERCE, 1.7) + saut(ENTRE[1], 0.7); E.met(N('p' + p.i), mat.mul(L0, mat.mul(mat.pos(p.x, p.y + h, p.z), mat.mul(mat.ry(p.i), mat.rx(h * 1.2))))); }
    for (let i = 0; i < 3; i++) { const r = robot(i, t), C = coude(r.Sh, r.Ge, 0.40, 0.36, [-0.2, 1, 0.1]), P = (n, m, q) => E.met(N(n), mat.mul(L0, m), q); P('rc' + i, r.S, [0.28]); P('rb' + i + 0, os(r.Sh, C), [0.28]); P('ra' + i + 0, os(C, r.Ge), [0.28]); P('rh' + i, os(r.Ge, r.Q), [0.28]);
      const w = v3.sub(r.B, r.Sp), lw = v3.len(w), g = v3.mul(w, 1 / lw), H = v3.add(r.Sp, v3.mul(g, Math.max(0.36, Math.min(lw - 0.30, 0.755)))), c = coude(r.Sp, H, 0.40, 0.36, [0.1, -1, 0.3]), k = os(H, v3.add(H, g)); P('rb' + i + 1, os(r.Sp, c), [0.28]); P('ra' + i + 1, os(c, H), [0.28]); P('rp' + i, k); for (const s of [0, 1]) P('rm' + i + s, mat.mul(k, mat.mul(mat.pos(0.06, 0, (s ? 1 : -1) * r.ouv), mat.ry((s ? -1 : 1) * -0.14))));
      for (const j of [0, 1]) { const m = blocRobx(i, j, t); E.met(N('bl' + i + j), m ? mat.mul(L0, m) : HORS); } if (r.frappe > 0.05) E.halo(W(...r.Q), 0.12, [1, 0.72, 0.40], 0.6 * r.frappe * (0.6 + 0.4 * r.vib)); }
    // la lumière : lampes de chantier qui vacillent aux chocs, feu du frottement au fond du puits
    const vac = 1 - 0.55 * Math.abs(tremble(t, IMPACT, 5, 47)) - 0.75 * Math.abs(tremble(t, PERCE, 3.6, 41)); for (let i = 0; i < 3; i++) cle.col[i] = [3.0, 2.9, 2.75][i] * vac * (1 - 0.18 * ef) + [1, 0.5, 0.2][i] * 1.2 * eclair; brume[0] = 0.030 + 0.012 * ef;
    const p = (x, z) => { const q = W(x, 0, z); return [q[0], q[2]]; }; flaques.set([...p(0.1, 0.1), 3.2, 1.05, ...p(3.6, 0), 2.7, 0.80, ...p(-3.4, 0.4), 2.6, 0.42, ...p(7.4, -0.2), 3.0, 0.62, ...p(1.6, -3.4), 3.4, 0.34, 0.07, 0, 0, 0]);
    const feu = ef * (0.86 + 0.14 * Math.sin((TAU * 97 * t) / T) * Math.sin((TAU * 61 * t) / T)) + 0.9 * eclair, yf = Math.max(-1.7, Y + 0.25); E.lampe(W(0, 0.75, 1.25), 4.4, FEU, 4.4 * feu, 0.4); E.lampe(W(0.35, yf, 0.75), 2.4, FEU, 2.6 * feu + 1.3 * rouge(t) * (Y < 0 ? 1 : 0), 0.3);
    if (Y > -0.6 && rouge(t) > 0.1) E.lampe(W(0, Y + 0.1, 0.75), 1.9, FEU, 2.0 * rouge(t), 0.15);
    for (const [x, y] of PROJ) E.lampe(W(x, y - 0.1, zc(x) + 1.25), 3.6, BLANC, 4.2 * vac, 0.28); E.lampe(W(-1.5, 3.4, 2.6), 5.4, FROID, 7.5 * vac, 0); E.lampe(W(3.7, 2.4, 0.35), 4.6, BLANC, 11 * vac, 0); E.lampe(W(0.0, 2.4, -1.1), 2.4, FROID, 1.6 * vac, 0);
    if (feu > 0.05) { E.halo(W(0, 0.05, 0.55), 1.3, FEU, 0.16 * feu); if (eclair > 0.05) E.halo(W(0, 0.25, 0.4), 2.2, [1, 0.62, 0.3], 0.7 * eclair); E.chaleur(W(0, 0.7, 0), 1.2, 0.9 * ef); }
  }

  // ── poussières, étincelles
  const POUDRE = [0.40, 0.355, 0.32], ROUX = [0.40, 0.27, 0.215], bord = (r, k) => { const a = r() * TAU, d = mix(R0 + 0.1, RT, r()); return W(d * Math.cos(a), k, d * Math.sin(a)); };
  const souffle = (t0, k) => { let a = 0; return [{ t0, t1: t0 + 0.14, n: Math.round(110 * k), o: (t, r) => { a = r() * TAU; return W(RT * Math.cos(a), 0.10 + 0.1 * r(), RT * Math.sin(a)); }, v: (t, r) => { const u = (1.5 + 4.6 * r()) * k; return DIR(u * Math.cos(a), 0.3 + 1.6 * r() * r(), u * Math.sin(a)); }, vie: 2.6, r0: 0.12, r1: 0.62, monte: 0.10, frein: 2.6, col: POUDRE, a: 0.17 },
    { t0, t1: t0 + 0.25, n: Math.round(70 * k), o: (t, r) => bord(r, 0), v: (t, r) => DIR((r() - 0.5) * 1.6, 1.5 + 4.2 * r() * k, (r() - 0.5) * 1.6), vie: 2.2, r0: 0.12, r1: 0.75, monte: 0.2, frein: 2.4, col: ROUX, a: 0.20 }]; };
  const pluie = (t0, n) => ({ t0, t1: t0 + 0.7, n, o: (t, r) => W(-6 + 16 * r(), 3.6, ZW + 0.6 + 2.6 * r()), v: (t, r) => [0, -0.8 - r(), 0], vie: 2.4, r0: 0.03, r1: 0.26, monte: -1.1, frein: 1.1, col: POUDRE, a: 0.15 }); // la voûte lâche sa poussière
  const bouffees = [...souffle(IMPACT, 0.8), ...souffle(PERCE + 0.05, 1.15), pluie(IMPACT + 0.05, 46), pluie(PERCE + 0.08, 80),
    { t0: IMPACT + 0.2, t1: ARRET + 0.3, n: 150, o: (t, r) => bord(r, 0.05), v: (t, r) => DIR((r() - 0.5) * 1.2, 0.6 + 1.7 * r() * effort(t), (r() - 0.5) * 1.2), vie: 2.0, r0: 0.08, r1: 0.55, monte: 0.32, frein: 1.8, col: ROUX, a: 0.15 },
    { t0: MONTE[0] + 0.5, t1: MONTE[1] + 0.6, n: 60, o: (t, r) => { const a = r() * TAU; return W(0.9 * Math.cos(a), pointe(t) + 0.4 + 1.6 * r(), 0.9 * Math.sin(a)); }, v: (t, r) => [(r() - 0.5) * 0.5, -0.7 * r(), (r() - 0.5) * 0.5], vie: 1.7, r0: 0.05, r1: 0.40, monte: -0.12, frein: 1.8, col: ROUX, a: 0.13 },
    { t0: ENTRE[1], t1: ENTRE[1] + 0.1, n: 30, o: (t, r) => W(1.7, 0.1, (r() < 0.5 ? 1 : -1) * (WC + 0.16)), v: (t, r) => DIR((r() - 0.7) * 3, 0.9 * r(), (r() - 0.5) * 2.4), vie: 1.3, r0: 0.05, r1: 0.34, monte: 0.1, frein: 2.4, col: POUDRE, a: 0.14 },
    { t0: DEVISSE + 0.15, t1: 13.0, n: 150, o: (t, r) => W(mix(-0.9, 1.3, r()), 0.95 + 0.5 * r(), (r() - 0.5) * 2.0), v: (t, r) => DIR(0.3 + 1.0 * r(), 0.5 * r(), (r() - 0.5) * 1.1), vie: 1.9, r0: 0.08, r1: 0.52, monte: 0.14, frein: 1.7, col: ROUX, a: 0.12 },
    { t0: DEVISSE + 1.0, t1: 12.9, n: 110, o: (t, r) => W(1.9 + 1.1 * r(), 0.05, (r() - 0.5) * 1.6), v: (t, r) => DIR(0.6 + 1.1 * r(), 0.6 + 0.7 * r(), (r() - 0.5) * 1.5), vie: 1.9, r0: 0.08, r1: 0.62, monte: 0.14, frein: 1.7, col: ROUX, a: 0.09 }];
  // au front de taille : la poudre du marteau, le bloc arraché, le bloc posé
  for (let i = 0; i < 3; i++) for (const j of [0, 1]) { const d = (x) => tour(OFF[i] + j * DT + x, T), n = NICHE[i], f = (a, b, n0, o, v, r1, al, vie) => { const t0 = d(a); bouffees.push({ t0, t1: t0 + b - a, n: n0, o, v, vie, r0: 0.05, r1, monte: 0.10, frein: 2.0, col: POUDRE, a: al }); };
    f(0.2, 3.2, 44, (t, r) => W(n[0] + (r() - 0.5) * 0.4, n[1] + (r() - 0.3) * 0.4, ZF + 0.05), (t, r) => DIR((r() - 0.5) * 0.9, 0.3 * r() - 0.35, 0.3 + 0.5 * r()), 0.36, 0.11, 1.6);
    f(4.1, 4.5, 26, (t, r) => W(n[0] + (r() - 0.5) * 0.5, n[1] + (r() - 0.5) * 0.5, ZF + 0.05), (t, r) => DIR((r() - 0.5) * 1.4, -0.5 * r(), 0.4 + 0.8 * r()), 0.42, 0.14, 1.7);
    f(POSE + 0.28, POSE + 0.36, 18, (t, r) => { const x = RX[i] + 0.22; return W(x + (r() - 0.5) * 0.4, yb(x) + 0.05, -0.6 + (r() - 0.5) * 0.4); }, (t, r) => DIR(0.6 + (r() - 0.5) * 2, 0.5 * r(), (r() - 0.4) * 1.6), 0.32, 0.13, 1.2); }
  const gerbe = (t0, t1, n, k, f = 1) => { let a = 0; return { t0, t1, n, vie: 1.0 * k, taille: 1, force: f, trainee: 0.040, o: (t, r) => { a = r() * TAU; const d = mix(R0 + 0.15, R + 0.07, Math.sqrt(r())); return W(d * Math.cos(a), 0.02, d * Math.sin(a)); }, v: (t, r) => { const u = 0.5 + 2.4 * r() * k, w = 1.6 * r(); return DIR(u * Math.cos(a) - w * Math.sin(a), (2.0 + 3.6 * r()) * k, u * Math.sin(a) + w * Math.cos(a)); } }; };
  const gerbes = [gerbe(IMPACT, IMPACT + 0.12, 150, 1.1, 1.1), gerbe(IMPACT + 0.1, BLOQUE, 330, 0.8, 0.8), gerbe(BLOQUE, PERCE, 340, 0.95, 1.0), gerbe(PERCE, PERCE + 0.10, 150, 1.6, 1.3), gerbe(PERCE + 0.03, PERCE + 0.45, 260, 1.3, 1.1), gerbe(PERCE + 0.1, 5.7, 230, 0.95, 0.9), { t0: ENTRE[1], t1: ENTRE[1] + 0.05, n: 44, vie: 0.6, taille: 0.8, force: 1, trainee: 0.03, o: (t, r) => W(1.64, 0.14, (r() < 0.6 ? 1 : -1) * (WC + 0.16)), v: (t, r) => DIR(-1 - 2.6 * r(), 0.8 + 2.2 * r(), (r() - 0.4) * 2.6) }];
  for (let i = 0; i < 3; i++) for (const j of [0, 1]) { const t0 = tour(OFF[i] + j * DT + 0.2, T); gerbes.push({ t0, t1: t0 + 2.9, n: 60, vie: 0.45, taille: 0.6, force: 0.8, trainee: 0.03, o: (t) => W(...robot(i, t).Q), v: (t, r) => DIR((r() - 0.5) * 2.4, 0.4 + 1.6 * r(), 0.6 + 1.4 * r()) }); }
  const vide = () => { const c = document.createElement('canvas'); c.width = c.height = 4; const g = c.getContext('2d'); g.fillStyle = 'rgb(60,60,60)'; g.fillRect(0, 0, 4, 4); return c; };
  return { T, cible: [3.10, 0.56, -0.30], ech: 0.0140, fixe: F.fini(), mobile: G.fini(), sol: { couleur: vide(), props: vide(), rect: [-9, -9, 18, 18] }, neon: [2.3, -60, 0], cle, brume, voile: 0.55, boite: [-8, 12.5, 4.2, -5.4, 4.5], teinte, expo: 1.30, flaques, hautReflet: 0.01, froid: [0.36, 0.37, 0.39], rayonAO: 0.28, etincelles: etincelles(T, gerbes, () => 0), fumees: fumees(T, bouffees), pose };
}
