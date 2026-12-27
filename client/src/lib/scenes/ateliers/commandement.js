// Commandement : la salle de contrôle tactique de la colonie, vue du dernier gradin. Des rangées de pupitres en arc, un androïde à chaque poste, face à un mur d'écrans géants :
// la carte de Teide, huit caméras de la base. Une menace entre sur la carte ; la salle passe à l'ambre, les androïdes lèvent la tête, l'œil rouge de l'aide de camp se tourne.
// Poste après poste, chacun donne son accord au vert ; quand toute la salle est verte, les intercepteurs partent, trois impacts, puis le calme revient. Cycle de 24 s.
import { Forge, mat, v3 } from './forge.js';
import { doux, etincelles, fumees, hasard, mix, ph, souple } from './gestes.js';
import { peindreSol } from './hall.js';
import { coulee } from './embleme.js';
import { M as M0, MATIERES } from './matieres.js';
import { ANDROIDE } from './androide.js';
import { deplier } from './plis.js';

// la table commune est pleine : les écrans prennent, pour cette scène seule, la place des aliments de la Cuisine. Motif 27 : 0 à 3 une image, 8 une couleur, 9 un tracé
const PROPRES = { chair0: ['carte', [1, 1, 1, 0.2], [0, 0, 27, 0]], chair1: ['cameraD', [1, 1, 1, 0.2], [0, 0, 27, 1]], chair2: ['camera', [1, 1, 1, 0.2], [0, 0, 27, 2]], chair3: ['moniteur', [1, 1, 1, 0.2], [0, 0, 27, 3]], soupe: ['voyant', [1, 1, 1, 0.3], [0, 0, 27, 8]], fruit: ['traceB', [0.75, 0.95, 1.0, 0.3], [0, 0, 27, 9]], verdure: ['traceR', [1.0, 0.10, 0.03, 0.3], [0, 0, 27, 9]], racine: ['gradin', [0.050, 0.056, 0.066, 0.60], [0.1, 0.12, 2, 0]], pleurote: ['pupitre', [0.120, 0.132, 0.148, 0.46], [0.15, 0.45, 2, 0]], cornue: ['masque', [0.105, 0.111, 0.124, 0.27], [0.55, 0.20, 2, 0]], bpeau: ['lame', [0.330, 0.350, 0.385, 0.30], [0.50, 0.22, 2, 0]], filet: ['laque', [0.012, 0.013, 0.017, 0.07], [0.0, 0.02, 2, 0]] };
const M = { ...M0 }, TABLE = { B: MATIERES.B.slice(), P: MATIERES.P.slice() }; for (const [k, [n, b, p]] of Object.entries(PROPRES)) { M[n] = M0[k]; TABLE.B.set(b, M0[k] * 4); TABLE.P.set(p, M0[k] * 4); }

const T = 24, TAU = 2 * Math.PI, deux = [-1, 1], HORS = mat.mul(mat.pos(0, -60, 0), mat.ech(0, 0, 0));
const VUE = [0.210, 0], OEIL = [0, 5.60, 0], ECH = 0.0205, RECUL = 20, CIBLE = v3.add(OEIL, v3.mul([0, -Math.sin(VUE[0]), -Math.cos(VUE[0])], RECUL));
// ── les temps
const ALERTE = 3.6, ACCORD = 6.4, PAS = 0.085, TIR = 9.4, IMPACTS = [11.5, 12.3, 13.4], FIN = 14.6;
// ── le mur : tout est posé autour de l'écran central
const XM = 1.75, YM = 3.10, ZM = -24, LM = 6.15, HM = 2.22;
// ── les gradins : quatre arcs autour du mur, une allée au milieu : [rayon, hauteur, postes de chaque côté]
const CZ = -40, ARCS = [[22.2, 0.30, 7], [25.7, 0.75, 6], [29.0, 1.32, 4], [32.0, 2.06, 3]], TA = 1.32, HANCHE = 0.504, SIEGE = -0.20, LARG = 2.12, ALLEE = 1.0;

// ── les androïdes, ceux de l'objet du jeu (outils/androide.mjs) ; les rangs lointains prennent les pièces allégées
const PEAU = { 1: M.masque, 2: M.noir, 3: M.laque, 4: M.lame, 5: M.usine, 6: M.voyant }, lus = {}, L1 = 0.285, L2 = 0.255;
/** Pose une pièce sculptée. Les normales suivent la surface, sauf aux arêtes de plus de 38°, qui restent vives. */
function sculpte(G, nom) {
  if (!ANDROIDE[nom]) return; const { P, I } = (lus[nom] ??= (() => { const { S, I } = deplier(ANDROIDE[nom]), F = [], de = S.map(() => []), P = [], R = [], clef = new Map(); for (let i = 0; i < I.length; i += 3) { const [a, b, c] = [S[I[i]][0], S[I[i + 1]][0], S[I[i + 2]][0]], n = v3.cross(v3.sub(b, a), v3.sub(c, a)); F.push([n, v3.nrm(n)]); for (let k = 0; k < 3; k++) de[I[i + k]].push(i / 3); }
    for (let i = 0; i < I.length; i++) { const v = I[i], moi = F[(i / 3) | 0][1]; let n = [0, 0, 0]; for (const t of de[v]) if (v3.dot(F[t][1], moi) > 0.79) n = v3.add(n, F[t][0]); n = v3.nrm(n); const c = v + ':' + n.map((x) => Math.round(x * 24)).join(); if (!clef.has(c)) { clef.set(c, P.length); P.push([S[v][0], n, S[v][2]]); } R.push(clef.get(c)); } return { P, I: R }; })());
  const N = P.map(([p, n, m]) => { G.en(PEAU[m]); return G.sommet(p, n, 0); }); for (let i = 0; i < I.length; i += 3) G.tri(N[I[i]], N[I[i + 1]], N[I[i + 2]]);
}
const membre = (A, B, cote) => { const X = v3.nrm(v3.sub(B, A)), Y = v3.nrm(v3.cross(cote, X)); return mat.base(X, Y, v3.cross(X, Y), A); }; // une pièce le long de x, de A vers B
const coude = (a, b, l1, l2, h) => { const w = v3.sub(b, a), d = Math.min(v3.len(w), l1 + l2 - 0.005), g = v3.nrm(w), x = (l1 * l1 - l2 * l2 + d * d) / (2 * d), y = Math.sqrt(Math.max(0, l1 * l1 - x * x)), n = v3.nrm(v3.sub(h, v3.mul(g, v3.dot(h, g)))); return v3.add(a, v3.add(v3.mul(g, x), v3.mul(n, y))); };

// ── les moniteurs : 18 familles d'affichage, des réglages, des teintes et des partages tirés pour chacun ; aucune lettre
const NMON = 117, YSOL = 1912, TEINTES = [['130,255,235', '228,250,255'], ['120,205,255', '235,248,255'], ['165,255,190', '235,255,240'], ['205,232,245', '130,235,255'], ['140,180,255', '205,255,245']];
function moniteur(x, n, X0, Y0) {
  const r = hasard(900 + n * 7919), [c1, c2] = TEINTES[(n * 2 + Math.floor(n / 5)) % 5], C = (a = 0.95) => 'rgba(' + c1 + ',' + a + ')', B = (a = 0.95) => 'rgba(' + c2 + ',' + a + ')', ent = (a, b) => a + Math.floor(r() * (b - a + 1)), re = (a, b) => a + r() * (b - a), borne = (v, a, b) => Math.max(a, Math.min(b, v));
  const plein = (s, a, b, l, h) => { x.fillStyle = s; x.fillRect(a, b, l, h); }, tr = (s, w, p) => { x.strokeStyle = s; x.lineWidth = w; x.beginPath(); p.forEach(([a, b], i) => (i ? x.lineTo(a, b) : x.moveTo(a, b))); x.stroke(); }, rond = (s, w, a, b, d, a0 = 0, a1 = 7) => { x.strokeStyle = s; x.lineWidth = w; x.beginPath(); x.arc(a, b, d, a0, a1); x.stroke(); }, disque = (s, a, b, d) => { x.fillStyle = s; x.beginPath(); x.arc(a, b, d, 0, 7); x.fill(); };
  const extrait = (a, b, l, h, ...ou) => { const e = IMAGES.width / 2048; x.drawImage(IMAGES, a * e, b * e, l * e, h * e, ...ou); }; // un morceau de l'image, compté sur la planche de 2048
  const marche = (X, Y, W, H, k, pas) => { const p = [], m = ent(8, 22); let v = re(0.25, 0.75); for (let u = 0; u <= m; u++) { v = borne(v + (r() - 0.5) * pas, 0.05, 0.95); p.push([X + (u / m) * W, Y + H - v * H]); } return p; };
  const vue = [
    (X, Y, W, H) => { const m = ent(1, 4); for (let j = 1; j < 4; j++) tr(C(0.18), 1, [[X, Y + (j * H) / 4], [X + W, Y + (j * H) / 4]]); for (let j = 0; j < m; j++) tr(j ? C(1 - j * 0.2) : B(), 2, marche(X, Y, W, H, j, re(0.2, 0.6))); }, // courbes
    (X, Y, W, H) => { const m = ent(5, 16), e = W / m, s = ent(0, m - 1), b = r() < 0.5; for (let j = 0; j < m; j++) { const h = H * (b ? 0.2 + 0.75 * Math.exp(-(((j - s) / (m * 0.28)) ** 2)) * re(0.8, 1) : re(0.12, 1)); plein(j === s ? B() : C(), X + j * e, Y + H - h, e * 0.66, h); } }, // barres
    (X, Y, W, H) => { const m = ent(5, 9), e = H / m; for (let j = 0; j < m; j++) { plein(C(0.55), X, Y + j * e, W * re(0.12, 0.26), 2); plein(C(0.16), X + W * 0.34, Y + j * e, W * 0.66, e * 0.5); plein(r() < 0.25 ? B() : C(), X + W * 0.34, Y + j * e, W * 0.66 * re(0.15, 1), e * 0.5); } }, // jauges couchées
    (X, Y, W, H) => { const R = Math.min(W, H) / 2, a = X + W * (W > H * 1.3 ? re(0.35, 0.65) : 0.5), b = Y + H / 2, t = re(0, 6.28), m = ent(2, 4); x.fillStyle = C(0.22); x.beginPath(); x.moveTo(a, b); x.arc(a, b, R, t - re(0.5, 1.3), t); x.fill(); for (let j = 1; j <= m; j++) rond(C(0.8), 1.4, a, b, (R * j) / m); tr(B(), 2, [[a, b], [a + R * Math.cos(t), b + R * Math.sin(t)]]); for (let j = ent(2, 6); j--; ) { const u = re(0, 6.28), v = R * re(0.25, 0.9); disque(B(), a + v * Math.cos(u), b + v * Math.sin(u), 2); } }, // radar
    (X, Y, W, H) => { if (IMAGES) { const l = ent(140, 420); extrait(ent(20, 2000 - l), ent(20, 700 - Math.round((l * H) / W)), l, (l * H) / W, X, Y, W, H); } const a = X + W * re(0.25, 0.75), b = Y + H * re(0.3, 0.7), d = re(6, 14); rond(B(), 1.6, a, b, d); tr(B(0.7), 1, [[a - d * 1.6, b], [a + d * 1.6, b]]); tr(B(0.7), 1, [[a, b - d * 1.6], [a, b + d * 1.6]]); if (r() < 0.6) tr(B(), 1.8, marche(X, Y, W, H, 0, 0.5)); }, // carte
    (X, Y, W, H) => { const a = ent(4, 10), b = ent(3, 6), t = re(0.5, 0.85); for (let i = 0; i < a; i++) for (let j = 0; j < b; j++) plein(r() < t ? C() : r() < 0.5 ? B() : C(0.2), X + (i * W) / a, Y + (j * H) / b, (W / a) * 0.76, (H / b) * 0.68); }, // états
    (X, Y, W, H) => { const P = []; for (let j = ent(5, 8); j--; ) P.push([X + W * re(0, 0.78), Y + H * re(0, 0.72), W * re(0.1, 0.22), H * re(0.14, 0.28)]); P.forEach(([a, b, l, h], j) => { const [c, d, u, v] = P[(j + 1) % P.length]; tr(C(0.5), 1.2, [[a + l / 2, b + h / 2], [c + u / 2, b + h / 2], [c + u / 2, d + v / 2]]); }); P.forEach(([a, b, l, h], j) => { plein('#06171d', a, b, l, h); plein(j === 1 ? B(0.9) : C(0.3), a, b, l, h); x.strokeStyle = C(); x.lineWidth = 1.4; x.strokeRect(a, b, l, h); }); }, // plan de la base
    (X, Y, W, H) => { const m = W > H * 1.3 ? ent(2, 3) : 1, R = Math.min(W / m, H * 1.25) * 0.42; for (let j = 0; j < m; j++) { const a = X + ((j + 0.5) * W) / m, b = Y + H * 0.58, v = re(0.15, 0.95); rond(C(0.22), 5, a, b, R, 2.4, 7.0); rond(j === 1 ? B() : C(), 5, a, b, R, 2.4, 2.4 + 4.6 * v); plein(B(), a - R * 0.35, b - 2, R * 0.7, 4); } }, // cadrans
    (X, Y, W, H) => { const a = ent(12, 24), b = ent(6, 12), f = re(0.4, 1.4), g = re(0, 6); for (let i = 0; i < a; i++) for (let j = 0; j < b; j++) { const v = borne(0.5 + 0.5 * Math.sin(i * f + g + Math.sin(j * 0.8 + g)) * re(0.5, 1), 0.04, 1); plein(v > 0.86 ? B(v) : C(v * v), X + (i * W) / a, Y + (j * H) / b, W / a + 0.5, H / b - 1); } }, // cascade
    (X, Y, W, H) => { const P = Array.from({ length: ent(6, 11) }, () => [X + W * re(0.05, 0.95), Y + H * re(0.08, 0.92)]); P.forEach((p, j) => { if (j) tr(C(0.55), 1.2, [p, P[Math.floor(r() * j)]]); }); P.forEach((p, j) => disque(j ? C() : B(), ...p, j ? re(2, 3.6) : 5)); }, // réseau
    (X, Y, W, H) => { const v = Math.floor(n / 14) % 8; if (IMAGES) { const [a, b, l, h] = v < 4 ? [(v % 3) * 683, 740 + Math.floor(v / 3) * 300, 681, 290] : [692 + (v % 2) * 350, 1048 + (v > 5 ? 220 : 0), 340, 200], z = re(0.35, 0.7); extrait(a + l * re(0.04, 0.96 - z), b + h * re(0.04, 0.96 - z), l * z, h * z, X, Y, W, H); plein(C(0.10), X, Y, W, H); } for (const [a, b, s, t] of [[0, 0, 1, 1], [1, 0, -1, 1], [0, 1, 1, -1], [1, 1, -1, -1]]) { const u = X + 3 + a * (W - 6), w = Y + 3 + b * (H - 6); tr(B(), 1.4, [[u + 8 * s, w], [u, w], [u, w + 8 * t]]); } }, // petite caméra
    (X, Y, W, H) => { const m = ent(3, 7), e = W / m; for (let j = 0; j < m; j++) { const v = re(0.15, 0.95); x.strokeStyle = C(0.8); x.lineWidth = 1.4; x.strokeRect(X + j * e + 1, Y + 1, e * 0.68, H - 2); plein(v < 0.3 ? B() : C(0.75), X + j * e + 3, Y + H - 3 - (H - 6) * v, e * 0.68 - 4, (H - 6) * v); } }, // cuves
    (X, Y, W, H) => { tr(C(0.5), 1.4, [[X, Y + H - 2], [X + W, Y + H - 2]]); for (let j = ent(2, 5); j--; ) { const a = X + W * re(0, 0.4), b = X + W * re(0.55, 1), h = H * re(0.4, 1.7), p = []; for (let u = 0; u <= 14; u++) { const t = u / 14; p.push([a + (b - a) * t, Y + H - 2 - h * 2 * t * (1 - t)]); } tr(j ? C() : B(), 1.8, p); disque(B(), ...p[ent(4, 11)], 2.4); } }, // tirs en cloche
    (X, Y, W, H) => { for (let j = 0, m = ent(2, 3); j < m; j++) { const p = marche(X, Y + (H * j) / (m + 1), W, H * (1 - j / (m + 1)), j, 0.4); x.fillStyle = j === m - 1 ? B(0.55) : C(0.35); x.beginPath(); x.moveTo(X, Y + H); p.forEach((q) => x.lineTo(...q)); x.lineTo(X + W, Y + H); x.fill(); tr(j === m - 1 ? B() : C(), 1.5, p); } }, // aires
    (X, Y, W, H) => { tr(C(0.5), 1.2, [[X + 1, Y], [X + 1, Y + H - 1], [X + W, Y + H - 1]]); const s = re(-0.9, 0.9); for (let j = ent(22, 46); j--; ) { const u = r(), v = borne(0.5 + s * (u - 0.5) + (r() - 0.5) * 0.4, 0.04, 0.96); disque(r() < 0.2 ? B() : C(), X + 4 + u * (W - 8), Y + H - 4 - v * (H - 8), re(1.2, 2.2)); } }, // nuage
    (X, Y, W, H) => { const m = ent(1, 3); for (let j = 0; j < m; j++) { const p = [], y = Y + (H * (j + 0.5)) / m, f = ent(2, 5), d = r(), b = r() < 0.6; for (let u = 0; u <= 60; u++) { const t = (u / 60) * f + d, s = t % 1; p.push([X + (u / 60) * W, y - (H / m) * 0.45 * (b ? Math.exp(-(((s - 0.4) / 0.045) ** 2)) - 0.45 * Math.exp(-(((s - 0.5) / 0.05) ** 2)) + 0.16 * Math.exp(-(((s - 0.72) / 0.07) ** 2)) : Math.sin(t * 6.283) * (0.4 + 0.5 * Math.sin(u * 0.1 + j)))]); } tr(j ? C() : B(), 1.8, p); } }, // pouls
    (X, Y, W, H) => { const m = ent(4, 8), e = H / m; for (let j = 1; j < 6; j++) tr(C(0.16), 1, [[X + (j * W) / 6, Y], [X + (j * W) / 6, Y + H]]); for (let j = 0; j < m; j++) { let u = re(0, 0.35); while (u < 0.92) { const l = re(0.1, 0.4); plein(r() < 0.25 ? B() : C(0.8), X + u * W, Y + j * e, Math.min(l, 1 - u) * W, e * 0.6); u += l + re(0.04, 0.2); } } const u = X + W * re(0.3, 0.8); tr(B(), 1.4, [[u, Y], [u, Y + H]]); }, // planning
    (X, Y, W, H) => { const m = ent(12, 30), f = re(0.2, 0.7), g = re(0, 6); for (let j = 0; j < m; j++) { const h = H * (0.08 + 0.42 * Math.abs(Math.sin(j * f + g)) * re(0.5, 1)); plein(j % 7 ? C() : B(), X + (j * W) / m, Y + H / 2 - h, (W / m) * 0.6, h * 2); } }, // onde
  ];
  const W = 113, H = 68, ty = (n * 7 + Math.floor(n / 18) * 3) % 18, sep = [0, 1, 0, 3, 5, 2, 4][(n * 3 + Math.floor(n / 7)) % 7]; x.save(); x.beginPath(); x.rect(X0, Y0, W, H); x.clip(); plein('#06171d', X0, Y0, W, H); plein(C(0.07), X0, Y0, W, H);
  let X = X0 + 6, Y = Y0 + 7, l = W - 12, h = H - 13; if (n % 3) { plein(C(0.4), X0, Y0, n % 3 === 1 ? W : W * re(0.3, 0.6), 5); Y += 4; h -= 4; } // bandeau
  const v2 = (ty + ent(3, 15)) % 18;
  if (sep === 1) { const a = l * re(0.55, 0.68); vue[ty](X, Y, a - 4, h); vue[v2](X + a + 2, Y, l - a - 2, h); } else if (sep === 2) { const a = l * re(0.3, 0.42); vue[v2](X, Y, a - 4, h); vue[ty](X + a + 2, Y, l - a - 2, h); } else if (sep === 3) { const a = h * re(0.55, 0.65); vue[ty](X, Y, l, a - 3); vue[v2](X, Y + a + 2, l, h - a - 2); } else if (sep === 4) { const a = l * 0.74; vue[ty](X, Y, a - 4, h); for (let j = 0; j < 6; j++) plein(j % 3 ? C(0.7) : B(), X + a + 2, Y + (j * h) / 6, (l - a - 2) * re(0.4, 1), 3); } else vue[ty](X, Y, l, h);
  x.restore();
}

// ── la planche : le sol et tout ce qui est à l'écran, sur une seule image de 2048 × 2048 ; aucune lettre, des traits
let IMAGES = null; const SOLR = [-15, -24.4, 30, 8.03]; // le parquet : x, z, largeur, profondeur
function planche() {
  const c = document.createElement('canvas'), q = document.createElement('canvas'); c.width = c.height = q.width = q.height = 2048; const x = c.getContext('2d'), y = q.getContext('2d'), r = hasard(4321);
  x.fillStyle = '#04080b'; x.fillRect(0, 0, 2048, 2048); if (IMAGES) x.drawImage(IMAGES, 0, 0, 2048, 1480);
  const tr = (s, w, pts, tirets = []) => { x.strokeStyle = s; x.lineWidth = w; x.setLineDash(tirets); x.beginPath(); pts.forEach(([a, b], i) => (i ? x.lineTo(a, b) : x.moveTo(a, b))); x.stroke(); x.setLineDash([]); }, rond = (s, w, a, b, d, a0 = 0, a1 = 7) => { x.strokeStyle = s; x.lineWidth = w; x.beginPath(); x.arc(a, b, d, a0, a1); x.stroke(); }, plein = (s, a, b, l, h) => { x.fillStyle = s; x.fillRect(a, b, l, h); };
  // la carte : assombrie, quadrillée, bordée ; trois orbites en vague, comme au sol de toute salle de vol
  plein('rgba(2,10,14,.40)', 0, 0, 2048, 740); for (let i = 1; i < 16; i++) tr('rgba(150,240,235,.17)', 2, [[i * 128, 0], [i * 128, 740]]); for (let i = 1; i < 6; i++) tr('rgba(150,240,235,.17)', 2, [[0, i * 123.3], [2048, i * 123.3]]);
  for (let k = 0; k < 3; k++) { const p = []; for (let i = 0; i <= 128; i++) p.push([i * 16, 350 + 215 * Math.sin((i / 128) * TAU * 1.5 + k * 0.62 + 0.4)]); tr(k ? 'rgba(210,250,255,.34)' : 'rgba(255,236,190,.75)', k ? 3 : 5, p, k ? [16, 12] : []); }
  const g = x.createLinearGradient(0, 0, 0, 740); g.addColorStop(0, 'rgba(0,8,12,.45)'); g.addColorStop(0.2, 'rgba(0,8,12,0)'); g.addColorStop(0.82, 'rgba(0,8,12,0)'); g.addColorStop(1, 'rgba(0,8,12,.75)'); x.fillStyle = g; x.fillRect(0, 0, 2048, 740);
  tr('rgba(170,250,245,.8)', 5, [[14, 14], [2034, 14], [2034, 726], [14, 726], [14, 14]]); for (let i = 0; i < 128; i++) plein('rgba(190,255,250,.7)', 24 + i * 15.7, i % 8 ? 712 : 702, 3, i % 8 ? 10 : 20);
  for (let i = 0; i < 9; i++) plein('rgba(190,255,250,.75)', 34, 612 + i * 9, 40 + 90 * r(), 4); for (const [a, b] of [[1880, 40], [1880, 120]]) for (let i = 0; i < 6; i++) plein('rgba(190,255,250,.6)', a, b + i * 10, 40 + 90 * r(), 4);
  // les caméras : un cadre, un repère de prise de vue
  for (let i = 0; i < 4; i++) { const a = (i % 3) * 683, b = 740 + Math.floor(i / 3) * 300; plein('rgba(2,14,20,.20)', a, b, 681, 290); for (let j = 0; j < 72; j++) plein('rgba(0,0,0,.16)', a, b + j * 4, 681, 1.6); }
  plein('rgba(2,14,20,.16)', 690, 1040, 700, 440); for (let j = 0; j < 146; j++) plein('rgba(0,0,0,.14)', 690, 1040 + j * 3, 700, 1.2);
  // les moniteurs des pupitres : un dessin par écran, jamais deux pareils
  for (let i = 0; i < NMON; i++) moniteur(x, i, ...(i < 108 ? [(i % 18) * 113, 1500 + Math.floor(i / 18) * 68] : [1402 + ((i - 108) % 5) * 113, 1040 + Math.floor((i - 108) / 5) * 68]));
  // le parquet technique, dans le bas de la planche
  const S = peindreSol({ rect: [0, 0, SOLR[2] / 2, SOLR[3] / 2], zones: [], caniveaux: [], traces: [] }); y.fillStyle = 'rgb(118,128,255)'; y.fillRect(0, 0, 2048, 2048); for (let i = 0; i < 2; i++) { x.drawImage(S.couleur, i * 1024, YSOL, 1024, 2048 - YSOL); y.drawImage(S.props, i * 1024, YSOL, 1024, 2048 - YSOL); } plein('rgba(8,11,15,.55)', 0, YSOL, 2048, 2048 - YSOL);
  const h = (SOLR[3] * 2048) / (2048 - YSOL); return { couleur: c, props: q, rect: [SOLR[0], SOLR[1] - (YSOL / 2048) * h, SOLR[2], h] };
}

export function commandement() {
  const F = new Forge(), G = new Forge(), noms = {}; let np = 1; const N = (n) => (noms[n] ??= np++), q = hasard(77); F.sur(0);
  const UN = (H) => H.carre([0, 0, 0], [1, 0, 0], [0, 1, 0]); // un écran : le carré de -1 à 1, posé et mis à l'échelle par sa pièce
  const FIXES = []; // les écrans immobiles : [nom, repère, réglages(t, alerte)]

  // ── le sol et les gradins
  F.en(M.sol).carre([0, 0, -20.4], [15, 0, 0], [0, 0, -4]);
  const arc = (r0, r1, h0, h1, m, o = {}) => F.en(m).dans([0, 0, CZ], () => F.tour([0, 0, 0], [[r0, h1], [r0, h0], [r1, h0], [r1, h1], [r0, h1]], { seg: 64, ch: 0.03, de: Math.PI / 2 - 0.72, a: 1.44, ...o }));
  ARCS.forEach(([R, h], k) => { const r0 = R - 1.95, r1 = k < 3 ? ARCS[k + 1][0] - 1.95 : R + 7; arc(r0, r1 + 0.05, -0.1, h, M.gradin); arc(r0 - 0.035, r0 + 0.10, h - 0.10, h + 0.012, M.usine); arc(r0 - 0.045, r0 - 0.034, h - 0.075, h - 0.050, M.neon, { ch: 0 }); });

  // ── un poste : le pupitre-armoire, trois moniteurs, la tablette, la barre d'accord ; la salle est vers -z
  // au premier rang, à droite, l'écran des caméras avance jusqu'au bout de l'arc : pas de septième poste
  const VIDES = { 5: 1, 25: 1, 33: 1 }, POSTES = []; ARCS.forEach(([R, h, n], k) => { for (const s of deux) for (let i = 0; i < n; i++) { if (!k && s > 0 && i === n - 1) continue; const a = (s * (ALLEE + LARG * (i + 0.5))) / R; POSTES.push({ P: mat.mul(mat.pos(Math.sin(a) * R, h, CZ + Math.cos(a) * R), mat.ry(a)), k, i, s, j: POSTES.length, tenu: !(k * 20 + (s > 0 ? 10 : 0) + i in VIDES) }); } });
  const rang = POSTES.map((p, i) => [p.k * 10 + p.i + (p.s > 0 ? 0.5 : 0), i]).sort((a, b) => a[0] - b[0]); rang.forEach(([, i], o) => (POSTES[i].ordre = o));
  for (const p of POSTES) { const L = LARG / 2 - 0.012; F.dans(p.P, () => {
      F.en(M.pupitre).boite([0, 0.36, -1.36], [L, 0.36, 0.27], 0.03); F.dans([0, 0.98, -1.30], [-0.30, 0, 0], () => { F.en(M.pupitre).boite([0, 0, -0.10], [L, 0.25, 0.10], 0.035); F.en(M.nuit).boite([0, 0.005, 0.004], [L - 0.05, 0.215, 0.012], 0.010); for (let i = 0; i < 3; i++) F.en(M.noir).boite([(i - 1) * 0.655, 0.005, 0.018], [0.300, 0.190, 0.010], 0.008); });
      F.en(M.canon).boite([0, 0.80, -0.90], [L - 0.02, 0.030, 0.24], 0.014); F.en(M.usine).boite([0, 0.80, -0.655], [L - 0.02, 0.018, 0.010], 0.006); for (const s of deux) F.en(M.blindage).boite([s * (L - 0.05), 0.40, -1.00], [0.030, 0.38, 0.16], 0.012);
      F.en(M.ouies).boite([0, 0.40, -1.088], [L - 0.25, 0.20, 0.004], 0.003); F.en(M.canon).boite([0, 1.235, -1.47], [0.36, 0.040, 0.075], 0.016); if (p.j % 5 === 1) F.en(M.ambre).boite([L - 0.16, 1.225, -1.46], [0.07, 0.025, 0.10], 0.010); });
    for (let i = 0; i < 3; i++) { UN(G.sur(N('mo' + p.j + i)).en(M.moniteur)); const va = p.j * 3 + i; q(); FIXES.push(['mo' + p.j + i, mat.mul(p.P, mat.mul(mat.pos(0, 0.98, -1.30), mat.mul(mat.rx(-0.30), mat.mul(mat.pos((i - 1) * 0.655, 0.005, 0.032), mat.ech(0.284, 0.174, 1))))), va, p]); }
    // les touches : une ligne de lumière sur la tablette
    { const H = G.sur(N('cl' + p.j)).en(M.voyant); H.dans(p.P, () => { for (let i = 0; i < 26; i++) if (q() < 0.8) H.carre([-0.80 + i * 0.064, 0.8315, -0.97 + 0.07 * (i % 2)], [0.022, 0, 0], [0, 0, -0.016]); }); }
    { const H = G.sur(N('ba' + p.j)).en(M.voyant); H.dans(p.P, () => H.pave([0, 1.308, -1.47], [0.31, 0.040, 0.032], 0.012)); }
    // le siège : un pied, une assise, un dossier bas qui laisse voir le dos
    const loin = p.k < 2, lx = loin ? 'L' : p.k < 3 ? 'M' : '', AS = mat.mul(p.P, mat.mul(mat.pos(0, 0, p.tenu ? SIEGE : SIEGE + 0.12), mat.mul(mat.ry(Math.PI / 2 + (p.tenu ? 0 : 0.7 * p.s)), mat.ech(TA, TA, TA))));
    F.dans(AS, () => { for (let i = 0; i < 5; i++) F.dans([0, 0, 0], [0, (i * TAU) / 5 + 0.3 + p.j, 0], () => { F.en(M.canon).boite([0.140, 0.062, 0], [0.125, 0.013, 0.021], 0.008); if (!loin) F.en(M.noir).cyl([0.246, 0.026, 0], 0.026, 0.017, { axe: 'z', seg: 12 }); }); F.en(M.canon).cyl([0, 0.080, 0], 0.046, 0.034, { seg: loin ? 8 : 18 }); F.en(M.poli).cyl([0, 0.21, 0], 0.024, 0.11, { seg: loin ? 6 : 14 }); F.en(M.canon).cyl([0, 0.300, 0], 0.036, 0.040, { seg: loin ? 8 : 18 }).boite([-0.02, 0.346, 0], [0.130, 0.016, 0.075], 0.010);
      F.en(M.blindage).boite([0.030, 0.372, 0], [0.222, 0.014, 0.212], 0.010); F.en(M.noir).boite([0.034, 0.402, 0], [0.214, 0.026, 0.202], 0.024); F.en(M.canon).boite([-0.205, 0.455, 0], [0.012, 0.115, 0.030], 0.008); F.en(M.blindage).boite([-0.222, 0.650, 0], [0.011, 0.098, 0.158], 0.010, [0.9, 0.9]); F.en(M.noir).boite([-0.200, 0.650, 0], [0.016, 0.088, 0.146], 0.014); F.en(M.ambre).boite([-0.2340, 0.720, 0], [0.002, 0.005, 0.060], 0.002); if (!loin) F.en(M.ouies).boite([-0.2335, 0.640, 0], [0.002, 0.045, 0.100], 0.002); });
    if (p.tenu) { F.dans(mat.mul(AS, mat.pos(0, HANCHE, 0)), () => { for (const x of ['cuisses', 'tibias', 'rotule', 'osJ', 'genoux', 'pieds', 'empeigne']) sculpte(F, x + lx); }); const g = (n, l) => { const H = G.sur(N(n + p.j)); for (const x of l) sculpte(H, x + lx); };
      g('at', ['omoplate', 'trapeze', 'flanc', 'rachis', 'torse', 'noyau', 'bassin', 'moteurs', 'verins']); g('au', ['visage', 'casque', 'crete', 'ecouteurs', 'cou']); g('rl', ['ligne']); G.sur(N('ac' + p.j)).en(M.voyant).bague([-0.002, 0.527, 0], 0.0575, 0.047, 0.0050, { seg: loin ? 14 : 28, ch: 0.002 }).pave([-0.1130, 0.4205, 0], [0.0030, 0.0095, 0.0050], 0.002);
      for (const s of [0, 1]) { const R = s ? mat.ech(1, 1, -1) : mat.ech(1, 1, 1), m = (n, l) => { const H = G.sur(N(n + p.j + s)); H.dans(R, () => { for (const x of l) sculpte(H, x + lx); }); }; m('ab', ['bras', 'osB', 'deltoide', 'lame', 'coudeR']); m('av', ['avant', 'osA', 'poignet']); m('am', ['main', 'gant']); } } }
  // l'allée : des marches bordées de lumière
  ARCS.forEach(([R, h], k) => { const z = CZ + R - 1.95; for (const s of deux) F.en(M.blindage).boite([s * 0.86, h + 0.30, z + 0.10], [0.035, 0.30, 0.035], 0.012); F.en(M.neon).pave([0, h + 0.004, z + 0.16], [0.70, 0.005, 0.014], 0.003); if (k) F.en(M.gradin).boite([0, (h + ARCS[k - 1][1]) / 2, z - 0.20], [0.74, 0.04, 0.17], 0.02); });

  // ── le mur : soubassement, poutre, piliers, cadres
  const cadre = (P, l, h, e = 0.16) => F.dans(P, () => { F.en(M.noir).boite([0, 0, -0.10], [l + 0.02, h + 0.02, 0.05], 0.01); for (const s of deux) { F.en(M.blindage).boite([s * (l + e / 2), 0, -0.02], [e / 2, h + e, 0.13], 0.035); F.en(M.blindage).boite([0, s * (h + e / 2), -0.02], [l, e / 2, 0.13], 0.035); F.en(M.usine).pave([s * (l + 0.012), 0, 0.03], [0.010, h, 0.03], 0.004); F.en(M.usine).pave([0, s * (h + 0.012), 0.03], [l, 0.010, 0.03], 0.004); } F.en(M.acier); for (const s of deux) for (const u of deux) F.vis([s * (l + e / 2), u * (h + e / 2), 0.115], 0.026, 'z'); });
  const PM = mat.pos(XM, YM, ZM); cadre(PM, LM, HM); UN(G.sur(N('carte')).en(M.carte));
  // les ailes : tournées vers la salle
  const AILE = 0.36, XP = LM + 0.92, aile = (s) => mat.mul(mat.pos(XM + s * (XP + 0.80), YM, ZM + 0.05), mat.mul(mat.ry(-s * AILE), mat.pos(s * 3.45, 0, 0)));
  const PG = aile(-1), PD = aile(1), LC = 1.60, HC = 1.00; for (let i = 0; i < 4; i++) { const P = mat.mul(PG, mat.pos((i % 2 ? 1 : -1) * 1.72, (i < 2 ? 1 : -1) * 1.12, 0)); cadre(P, LC, HC, 0.11); UN(G.sur(N('cam' + i)).en(M.camera)); FIXES.push(['cam' + i, mat.mul(P, mat.ech(LC, HC, 1)), i, null]); }
  for (let i = 0; i < 4; i++) { const P = mat.mul(PD, mat.pos((i % 2 ? 1 : -1) * 1.72, (i < 2 ? 1 : -1) * 1.12, 0)); cadre(P, LC, HC, 0.11); UN(G.sur(N('dro' + i)).en(M.cameraD)); FIXES.push(['dro' + i, mat.mul(P, mat.ech(LC, HC, 1)), i, null]); }
  const paroi = (P, l) => F.dans(P, () => { F.en(M.nuit).boite([0, -YM + 0.34, -0.12], [l, 0.34, 0.30], 0.04); F.en(M.ambre).boite([0, -YM + 0.60, 0.185], [l - 0.1, 0.022, 0.010], 0.006); for (let x = -l + 0.45; x < l - 0.3; x += 0.86) { F.en(M.ouies).boite([x, -YM + 0.33, 0.182], [0.33, 0.15, 0.006], 0.004); } F.en(M.blindage).boite([0, 3.05, 0.02], [l, 0.34, 0.42], 0.06); F.en(M.canon).boite([0, 2.66, 0.16], [l - 0.05, 0.05, 0.22], 0.02); F.en(M.neon).pave([0, 2.60, 0.28], [l - 0.4, 0.010, 0.030], 0.004); for (let x = -l + 0.8; x < l; x += 1.7) { F.en(M.ouies).boite([x, 3.08, 0.445], [0.55, 0.14, 0.006], 0.004); } });
  paroi(PM, LM + 0.2); paroi(PG, 3.5); paroi(PD, 3.6);
  // les deux piliers ; dans celui de gauche, l'œil de l'aide de camp
  const LP = 0.78; for (const s of deux) F.dans([XM + s * XP, 0, ZM], () => { F.en(M.blindage).boite([0, 3.2, 0], [LP, 3.2, 0.34], 0.07); F.en(M.nuit).boite([0, 1.05, 0.35], [LP - 0.12, 0.80, 0.03], 0.03); F.en(M.ambre); for (const u of deux) F.boite([u * (LP - 0.07), 3.2, 0.345], [0.030, 2.2, 0.016], 0.010); F.en(M.nuit).boite([0, 5.35, 0.35], [LP - 0.16, 0.45, 0.03], 0.03); for (let i = 0; i < 6; i++) F.en(M.ouies).pave([0, 5.08 + i * 0.11, 0.385], [LP - 0.26, 0.030, 0.006], 0.003); });
  const YO = 3.72, KO = 1.42, OE0 = mat.mul(mat.pos(XM - XP, YO, ZM + 0.42), mat.ech(KO, KO, KO)); F.dans([XM - XP, YO, ZM], () => { F.en(M.nuit).boite([0, 0, 0.36], [LP - 0.10, 0.70, 0.05], 0.05); F.en(M.usine).bague([0, 0, 0.42], 0.64, 0.585, 0.05, { axe: 'z', seg: 64 }); F.en(M.noir).cyl([0, 0, 0.412], 0.585, 0.004, { axe: 'z', seg: 48 }); F.en(M.acier).couronne([0, 0, 0.47], 0.612, 16, 0.016, 'z'); });
  { const H = G.sur(N('ta')), Z = { axe: 'z', seg: 64 }; H.en(M.canon).tour([0, 0, 0], [[0.385, 0.01], [0.385, 0.06], [0.340, 0.115], [0.318, 0.150], [0.292, 0.158], [0.275, 0.02]], { ...Z, ch: 0.006 }); H.en(M.noir).cyl([0, 0, 0.012], 0.30, 0.008, Z); H.en(M.poli).bague([0, 0, 0.158], 0.306, 0.290, 0.004, Z); H.en(M.canon).bague([0, 0, 0.028], 0.145, 0.120, 0.010, Z).bague([0, 0, 0.024], 0.225, 0.205, 0.008, Z); }
  { const Z = { axe: 'z', seg: 48, ch: 0 }; G.sur(N('oe')).en(M.rouge).tour([0, 0, 0], [[0.262, 0.0], [0.145, 0.006]], Z); G.sur(N('oc')).en(M.rouge).tour([0, 0, 0], [[0.120, 0], [0.0, 0.03]], Z); G.sur(N('op')).en(M.orange).tour([0, 0, 0], [[0.050, 0], [0.0, 0.014]], Z); }
  F.dans([XM - XP, 1.86, ZM + 0.34], () => { F.en(M.nuit).boite([0, 0, 0.01], [0.42, 0.42, 0.04], 0.03); coulee(F, [0, -0.02 * 0.6, 0.052], 0.62, M.clair); });
  // les tours de serveurs, aux deux bouts
  const TOURS = []; for (const s of deux) for (let i = 0; i < 4; i++) { const P = mat.mul(aile(s), mat.mul(mat.pos(s * (4.45 + i * 1.02), -YM, 0.1 + i * 0.12), mat.ry(-s * 0.25))), n = 't' + TOURS.length; TOURS.push(n); F.dans(P, () => { F.en(M.nuit).boite([0, 3.1, -0.3], [0.48, 3.1, 0.35], 0.04); for (const u of deux) F.en(M.blindage).boite([u * 0.45, 3.1, 0.07], [0.035, 3.05, 0.05], 0.012); for (let j = 0; j < 26; j++) F.en(j % 5 === 2 ? M.blindage : M.canon).pave([0, 0.35 + j * 0.215, 0.055], [0.39, 0.090, 0.03], 0.008); });
    for (const suf of ['a', 'b']) { const H = G.sur(N(n + suf)).en(M.voyant); H.dans(P, () => { for (let j = 0; j < 26; j++) for (let u = 0; u < 7; u++) if (q() < 0.30) H.carre([-0.30 + u * 0.095, 0.35 + j * 0.215 + (q() < 0.5 ? 0.03 : -0.03), 0.0865], [0.026, 0, 0], [0, 0.017, 0]); }); } }

  // ── ce qui bouge sur la carte, en vrai volume devant l'image. Repère : l'écran, en mètres
  const PE = mat.mul(PM, mat.pos(0, 0, 0.012)), BASE = [-2.65, -0.62], ruban = (H, pts, w) => { let a, b; const n = pts.length - 1; pts.forEach((p, i) => { const d = v3.nrm(v3.sub([...pts[Math.min(n, i + 1)], 0], [...pts[Math.max(0, i - 1)], 0])), x = -d[1] * w, y = d[0] * w, c = H.sommet([p[0] - x, p[1] - y, 0], [0, 0, 1], i / n), e = H.sommet([p[0] + x, p[1] + y, 0], [0, 0, 1], i / n); if (i) H.quad(a, c, e, b); a = c; b = e; }); };
  const bez = (a, b, c) => (u) => [0, 1].map((i) => (1 - u) ** 2 * a[i] + 2 * u * (1 - u) * b[i] + u * u * c[i]), echant = (f, n = 48) => Array.from({ length: n + 1 }, (_, i) => f(i / n));
  const CIBLES = [[-0.95, 0.72], [0.95, -0.10], [-1.55, -0.30]], MENACES = [bez([-2.3, 2.18], [-1.9, 1.4], CIBLES[0]), bez([5.6, 1.5], [3.2, 0.9], CIBLES[1]), bez([2.3, 2.18], [1.3, 0.5], CIBLES[2])], RIPOSTES = CIBLES.map((c, i) => bez(BASE, [(BASE[0] + c[0]) / 2 - 0.2, Math.max(BASE[1], c[1]) + [0.9, -0.9, 0.55][i]], c));
  MENACES.forEach((f, i) => ruban(G.sur(N('me' + i)).en(M.traceR), echant(f), 0.030)); RIPOSTES.forEach((f, i) => ruban(G.sur(N('ri' + i)).en(M.traceB), echant(f), 0.034));
  const fl = (n, w) => { const H = G.sur(N(n)).en(M.voyant); H.tri(...[[0, 1], [-0.72, -0.8], [0.72, -0.8]].map(([x, y]) => H.sommet([x * w, y * w, 0], [0, 0, 1], 0))); }, an = (n, r0, r1) => G.sur(N(n)).en(M.voyant).tour([0, 0, 0], [[r1, 0], [r0, 0]], { axe: 'z', seg: 40, ch: 0 });
  for (let i = 0; i < 3; i++) { fl('pm' + i, 0.13); fl('pr' + i, 0.10); an('im' + i, 0.90, 1); an('vi' + i, 0.80, 1); { const H = G.sur(N('ec' + i)).en(M.voyant), r = hasard(50 + i); H.cyl([0, 0, 0], 0.16, 0.002, { axe: 'z', seg: 24, ch: 0 }); for (let k = 0; k < 22; k++) { const a = ((k + 0.6 * r()) * TAU) / 22, l = 0.45 + 0.55 * r(), w = 0.030; H.tri(...[[0.10 * Math.cos(a - w * 4), 0.10 * Math.sin(a - w * 4)], [0.10 * Math.cos(a + w * 4), 0.10 * Math.sin(a + w * 4)], [l * Math.cos(a), l * Math.sin(a)]].map(([x, y]) => H.sommet([x, y, 0], [0, 0, 1], 0))); } } }
  an('b0', 0.11, 0.17); an('b1', 0.92, 1); an('b2', 0.965, 1); G.sur(N('b3')).en(M.voyant).cyl([0, 0, 0], 0.07, 0.002, { axe: 'z', seg: 20, ch: 0 });
  // trois convois sur leurs routes, le vaisseau sur son orbite en vague
  const ROUTES = [bez(BASE, [-4.1, 0.2], [-5.2, -0.9]), bez(BASE, [-1.6, -1.7], [1.2, -1.35]), bez(BASE, [-3.6, 0.9], [-4.4, 1.4])]; ROUTES.forEach((f, i) => { ruban(G.sur(N('ro' + i)).en(M.traceB), echant(f), 0.016); fl('co' + i, 0.085); }); an('va', 0.09, 0.15);
  if (np > 1020) throw new Error('trop de pièces : ' + np);

  // ── la vie
  const VERT = [0.10, 1.0, 0.42], AMB = [1, 0.42, 0.05], BLEU = [0.32, 0.86, 1], ROUGE = [1, 0.13, 0.05], TEAL = [0.42, 0.92, 1], cle = { dir: [0.10, 0.80, -0.60], col: [1.7, 2.1, 2.5] }, teinte = [0.010, 0.020, 0.028], flaques = new Float32Array([0, -21, 11, 0.55, 0, -16.8, 11, 0.95, 0, -12.8, 9, 1.0, 0, -9.2, 7, 1.05, 0, 0, 0, 0, 0.35, 0, 0, 0]);
  const lerp3 = (a, b, u) => [mix(a[0], b[0], u), mix(a[1], b[1], u), mix(a[2], b[2], u)], POSER = mat.ry(Math.PI / 2);
  const GR = mat.ech(TA, TA, TA), RB = POSTES.map((p) => mat.mul(p.P, mat.mul(mat.pos(0, HANCHE * TA, SIEGE), mat.mul(POSER, mat.ech(TA, TA, TA)))));
  function pose(t, E) {
    const al = souple(ph(t, ALERTE, ALERTE + 0.6)) * (1 - souple(ph(t, IMPACTS[2] + 0.15, FIN + 0.6))), bat = 0.60 + 0.40 * Math.cos(TAU * 1.25 * (t - ALERTE)), osc = (n, d = 0) => Math.sin((TAU * n * t) / T + d);
    const ecl = IMPACTS.map((ti) => (t < ti ? 0 : Math.exp(-(t - ti) * 4.5))), choc = Math.max(0.5 * ecl[0], 0.5 * ecl[1], ecl[2]);
    for (let i = 0; i < 3; i++) { cle.col[i] = [1.7, 2.1, 2.5][i] * (1 - 0.45 * al) + [0.35, 0.10, 0.02][i] * al; teinte[i] = mix([0.010, 0.020, 0.028][i], [0.030, 0.016, 0.010][i], al); }

    // les grands écrans
    E.met(N('carte'), mat.mul(PM, mat.ech(LM, HM, 1)), [1.55 * (1 - 0.35 * al) + 0.6 * choc, 0.10 * al]);
    // les postes : écrans, touches, barre d'accord ; l'ordre va de proche en proche
    const verts = POSTES.map((p) => souple(ph(t, ACCORD + p.ordre * PAS, ACCORD + p.ordre * PAS + 0.12)));
    for (const [n, P, v, p] of FIXES) { if (!p) { E.met(N(n), P, [1.25, 0.15 * al, v + 0.498 + 0.45 * osc(1 + (v % 2), v * 1.9)]); continue; } const a = al * (1 - verts[p.j]), bal = ((t / T) * (3 + (v % 4)) + v * 0.377) % 1; E.met(N(n), P, [1.15 + 0.10 * osc(9 + (v % 5), v), 0.9 * a, v + 0.998 * bal]); }
    for (const p of POSTES) { const d = p.ordre * PAS, a = souple(ph(t, ALERTE + 0.1 + p.k * 0.12, ALERTE + 0.3 + p.k * 0.12)), v = verts[p.j], fin = souple(ph(t, FIN + 0.4 + d * 0.8, FIN + 1.0 + d * 0.8)), av = lerp3(BLEU, AMB, a), c = lerp3(lerp3(av, VERT, v), BLEU, fin), f = mix(mix(0.9, 2.2 + 2.0 * bat, a), 3.4 + 4 * Math.exp(-Math.max(0, t - ACCORD - d) * 6) * v, v); E.met(N('ba' + p.j), mat.pos(0, 0, 0), [mix(f, 0.9, fin), ...c]); E.met(N('cl' + p.j), mat.pos(0, 0, 0), [0.75 + 0.25 * osc(17 + (p.j % 6), p.j), ...lerp3(TEAL, AMB, al * (1 - v))]); }
    // les androïdes : penchés sur leurs écrans, la tête va de l'un à l'autre ; à l'alerte ils se redressent et regardent la carte ; chacun presse sa touche d'accord
    for (const p of POSTES) { if (!p.tenu) continue; const j = p.j, leve = souple(ph(t, ALERTE + 0.25 + (j % 7) * 0.06, ALERTE + 0.95 + (j % 7) * 0.06)) * (1 - souple(ph(t, FIN + 0.5 + (j % 5) * 0.1, FIN + 1.8 + (j % 5) * 0.1))), O = RB[j], vers = Math.max(-0.75, Math.min(0.75, Math.atan2(O[9] - XM, O[11] - ZM) - Math.atan2(p.P[6], p.P[8]))), regard = 0.42 * Math.tanh(2.2 * osc(2 + (j % 3), j * 2.1)), tq = t - ACCORD - p.ordre * PAS, presse = Math.exp(-((tq / 0.10) ** 2)), arme = Math.exp(-(((tq + 0.22) / 0.13) ** 2));
      const T = mat.mul(O, mat.mul(mat.ry(mix(0.12 * regard, 0.30 * vers, leve)), mat.rz(mix(-0.13 - 0.045 * ((j * 7) % 5 - 2) / 2, 0.03 - 0.02 * (j % 3), leve) + 0.010 * osc(5 + (j % 4), j)))), A = (o) => mat.pt(T, o), R = (n, m) => E.met(N(n), m, [0.30]);
      const TT = mat.mul(T, mat.mul(mat.pos(0.004, 0.532, 0), mat.mul(mat.ry(mix(0.88 * regard, 0.70 * vers, leve)), mat.rz(mix(-0.20 + 0.04 * osc(3 + (j % 4), j * 1.3), 0.10, leve))))); R('at' + j, T); R('au' + j, TT); E.met(N('rl' + j), TT, [2.6, 1, 0.045, 0.030]).met(N('ac' + j), T, [1.5 + 1.6 * al, ...lerp3(lerp3(BLEU, AMB, al), VERT, verts[j] * (1 - ph(t, FIN + 0.4, FIN + 1.2)))]);
      for (const s of [0, 1]) { const c = s ? 1 : -1, tape = Math.abs(osc(43 + (j % 7) + s * 6, j + s)) * (1 - 0.8 * leve), Sh = A([0, 0.462, 0.195 * c]), W = mat.pt(O, [0.425 + 0.012 * osc(9 + (j % 5) + s * 4, j) + (s ? 0.025 * presse : 0), 0.160 + 0.012 * tape + (s ? 0.10 * arme - 0.004 * presse : 0), (0.155 + 0.050 * osc(4 + (j % 3), j + s * 2)) * c]), C = coude(Sh, W, L1 * TA, L2 * TA, mat.dir(T, [-0.15, -0.22, c])), cote = mat.dir(T, [0, 0, 1]);
        R('ab' + j + s, mat.mul(membre(Sh, C, cote), GR)); R('av' + j + s, mat.mul(membre(C, W, cote), GR)); R('am' + j + s, mat.mul(membre(W, v3.add(W, mat.dir(O, [1, -0.10 + 0.10 * tape + (s ? 0.25 * arme : 0), -0.10 * c])), mat.dir(O, [0, 0, 1])), GR)); } }

    // la carte : la base, les convois, le vaisseau
    const S = (x, y, k = 1, a = 0, z = 0) => mat.mul(PE, mat.mul(mat.pos(x, y, z), mat.mul(mat.rz(a), mat.ech(k, k, 1)))), cap = (f, u) => { const a = f(Math.max(0, u - 0.01)), b = f(Math.min(1, u + 0.01)); return Math.atan2(b[1] - a[1], b[0] - a[0]) - Math.PI / 2; };
    const w1 = (t / 3) % 1, cb = lerp3(BLEU, [1, 1, 1], 0.4); E.met(N('b0'), S(...BASE), [3.0, ...cb]).met(N('b3'), S(...BASE), [4, 1, 1, 1]).met(N('b1'), w1 > 0.80 ? HORS : S(...BASE, 0.17 + 0.55 * w1), [2.2 * (1 - w1) ** 2 + 0.001, ...cb]).met(N('b2'), S(...BASE, 1.15), [0.7 + 1.2 * al * bat, ...lerp3(BLEU, AMB, al)]);
    ROUTES.forEach((f, i) => { const u = (t / T * (i === 1 ? 1 : 2) + i * 0.3) % 1, v = i === 2 ? 1 - u : u, k = Math.min(1, 12 * u, 12 * (1 - u)), p = f(v); E.met(N('ro' + i), PE, [0.55, 1.01, -1]).met(N('co' + i), S(p[0], p[1], Math.max(0.01, k), cap(f, v) + (i === 2 ? Math.PI : 0), 0.004), [2.4, 0.8, 1, 1]); });
    { const u = (t / T + 0.12) % 1, p = [(u - 0.5) * 2 * LM * 0.985, -((350 + 215 * Math.sin(u * TAU * 1.5 + 0.4) - 370) / 370) * HM]; E.met(N('va'), S(p[0], p[1], Math.max(0.01, Math.min(1, 14 * u, 14 * (1 - u))), 0, 0.004), [3.2, 1, 0.86, 0.55]); }
    // les menaces, les ripostes, les impacts
    MENACES.forEach((f, i) => { const ti = IMPACTS[i], t0 = ALERTE + 0.1 + i * 0.5, u = ph(t, t0, ti), vu = t > t0 && t < ti, p = f(u), rest = t < ti ? 1 : 1 - ph(t, ti, ti + 0.7), g = S(p[0], p[1], 1, cap(f, u), 0.006); E.met(N('me' + i), t > t0 && rest > 0 ? PE : HORS, [2.0 * rest, u, -1]).met(N('pm' + i), vu ? g : HORS, [2.6 + 2.2 * bat, ...ROUGE]).met(N('vi' + i), vu && t > TIR - 1.2 ? S(p[0], p[1], 0.26 + 0.7 * (1 - doux(ph(t, TIR - 1.2, TIR - 0.5))), 0, 0.005) : HORS, [2.6, ...AMB]);
      const r0 = TIR + i * 0.28, ur = ph(t, r0, ti), h = RIPOSTES[i], pr = h(ur), vr = t > r0 && t < ti; E.met(N('ri' + i), t > r0 && rest > 0 ? PE : HORS, [3.0 * rest, ur, -1]).met(N('pr' + i), vr ? S(pr[0], pr[1], 1, cap(h, ur), 0.007) : HORS, [5, 0.9, 1, 1]);
      const e = ph(t, ti, ti + 1.5), k = i === 2 ? 1.5 : 1; E.met(N('im' + i), e > 0 && e < 0.72 ? S(...CIBLES[i], (0.1 + 1.15 * (1 - (1 - e) ** 3)) * k, 0, 0.008) : HORS, [5 * (1 - e) ** 2 + 0.001, 1, 0.78, 0.45]).met(N('ec' + i), e > 0 && e < 0.32 ? S(...CIBLES[i], (0.15 + 0.75 * Math.sqrt(e / 0.4)) * k, 0, 0.007) : HORS, [9 * (1 - e / 0.4) ** 1.6 + 0.001, 1, 0.80, 0.50]); if (ecl[i] > 0.01) E.halo(mat.pt(PE, [...CIBLES[i], 0.15]), 1.3 * k, [1, 0.62, 0.3], 0.45 * ecl[i]); });

    // l'œil : il balaie la salle, puis se tourne vers la carte
    const ay = mix(0.10 + 0.24 * osc(2, 0.6), 0.40, al), OE = mat.mul(OE0, mat.mul(mat.ry(ay * 0.55), mat.rx(0.10 + 0.04 * osc(3)))), f = (0.90 + 0.10 * osc(9)) * (1 + 0.8 * al * bat); E.met(N('ta'), OE); E.met(N('oe'), mat.mul(OE, mat.pos(0, 0, 0.040)), [0.24 * f]).met(N('oc'), mat.mul(OE, mat.pos(0, 0, 0.052)), [0.9 * f]).met(N('op'), mat.mul(OE, mat.pos(0, 0, 0.085)), [1.1 * f]);
    const op = mat.pt(OE, [0, 0, 0.2]); E.halo(op, 1.15, ROUGE, 0.30 * f); E.halo(op, 0.24, [1, 0.55, 0.25], 1.1 * f);
    // les serveurs
    TOURS.forEach((n, i) => { E.met(N(n + 'a'), mat.pos(0, 0, 0), [1.6 + 0.7 * osc(23 + i * 3, i), ...lerp3(VERT, AMB, al)]).met(N(n + 'b'), mat.pos(0, 0, 0), [1.6 + 0.8 * osc(37 + i * 2, i * 2), ...lerp3([0.7, 0.9, 1], AMB, al * 0.8)]); });

    // la lumière : les écrans éclairent la salle
    const ce = lerp3(TEAL, [1, 0.50, 0.18], 0.75 * al), fo = 1 - 0.15 * al + 1.6 * choc;
    E.lampe([XM, 3.6, -21.6], 11, ce, 15 * fo, 0); E.lampe([XM - 9.5, 3.4, -20.2], 8, TEAL, 7, 0); E.lampe([XM + 9.5, 3.4, -20.2], 8, ce, 7, 0);
    E.lampe([-5, 4.6, -14.2], 7, ce, 9 * fo, 0); E.lampe([5.5, 4.6, -14.2], 7, ce, 9 * fo, 0);
    E.lampe(mat.pt(OE, [0.2, -0.1, 0.9]), 4.5, ROUGE, 3.2 * f, 0); E.lampe([-6.0, 5.2, -7.6], 8.5, [0.72, 0.84, 1], 13, 0); E.lampe([6.0, 5.2, -7.6], 8.5, [0.72, 0.84, 1], 13, 0);
  }
  return { T, noms, matieres: TABLE, dedans: true, vue: VUE, recul: RECUL, cible: CIBLE, ech: ECH, fixe: F.fini(), mobile: G.fini(), sol: planche(), neon: [2.3, -900, 0], froid: [0.13, 0.18, 0.30], cle, brume: [0, 0.0015], voile: 0.35, hautReflet: 6.2, boite: [-14, 15, 6.4, -25, -5], penombre: 0.09, rayonAO: 0.30, teinte, expo: 1.1, flaques, etincelles: etincelles(T, [], () => 0), fumees: fumees(T, []), pose };
}
/** Les images des écrans, à charger avant la scène ; sans elles, les écrans gardent leurs tracés. */
export async function ciel() { try { const i = new Image(); i.src = new URL('./decor-commandement.webp', import.meta.url).href; await i.decode(); IMAGES = i; } catch { IMAGES = null; } return commandement; }
