// La planche de l'Excavation en 2D (D2087) : tout se dessine à plat, comme à l'Assembleuse. Tôles bleu nuit, acier clair, liserés de couleur, ombre portée.
// L'unité est la case ; y descend. Rien ici ne change le jeu.
import { TUF, ROCHE, BASALTE, DALLE } from './regles.js';
const TAU = Math.PI * 2, cl = (v, a, b) => Math.max(a, Math.min(b, v));
export const hz = (i, k = 0) => { let h = Math.imul(i + 1, 374761393) ^ Math.imul(k + 7, 668265263); h = Math.imul(h ^ (h >>> 13), 1274126177); return ((h ^ (h >>> 16)) >>> 0) / 4294967296; };
export const ENCRE = '#0a1626', OMBRE = 'rgba(0,0,0,.42)', CYAN = '#43d1ff', AMBRE = '#ffb547', VERT = '#5fe0a0', ROUGE = '#ff5f5f', LISERE = 'rgba(120,190,255,.42)';
/** Ce que chaque matière montre : le clair, le plein, le sombre. */
export const METAL = { acier: ['#e6eef5', '#aebfd0', '#7d93a9'], sombre: ['#6f869d', '#4d6379', '#344759'], tole: ['#275c84', '#1c3d5c', '#0e233a'], bronze: ['#f3d9a4', '#cf9c4e', '#8e6226'], jaune: ['#ffd27a', '#e0a23a', '#a8701c'], nuit: ['#1b3046', '#122439', '#0a1626'] };
/** La couleur de chaque châssis, la même qu'en 3D. */
export const CHASSIS2 = { polyvalent: ['#f6c06a', '#dd9530', '#9c6417'], porteur: ['#a9bd88', '#748c52', '#485b31'], eclaireur: ['#7fe0ea', '#2fa6b6', '#1a6a78'], foreur: ['#f08d7c', '#c04a3b', '#7f2a20'] };
/** Les minerais : clair, plein, sombre. */
export const MINE2 = [null, ['#ffc4d8', '#ff7fa8', '#b3406a'], ['#a5f5dc', '#43d8ac', '#1b7f64'], ['#ffd2a8', '#f08a3c', '#97501b'], null, ['#f1f6ff', '#b7d2ff', '#6d8cc4'], ['#ffe6a6', '#ffc247', '#a8761a']];
const DEG = new WeakMap();
/** Un dégradé, gardé par toile : de haut en bas d'une pièce de hauteur h, centrée. */
export function degrade(g, c, h = 1, en = 0) { let M = DEG.get(g); if (!M) DEG.set(g, (M = new Map())); const k = c[1] + h + '/' + en; let d = M.get(k); if (!d) { d = en ? g.createLinearGradient(-h / 2, 0, h / 2, 0) : g.createLinearGradient(0, -h / 2, 0, h / 2); d.addColorStop(0, c[0]); d.addColorStop(0.5, c[1]); d.addColorStop(1, c[2]); M.set(k, d); } return d; }
export const rr = (g, x, y, w, h, r) => { r = Math.min(r, w / 2, h / 2); g.beginPath(); g.moveTo(x + r, y); g.arcTo(x + w, y, x + w, y + h, r); g.arcTo(x + w, y + h, x, y + h, r); g.arcTo(x, y + h, x, y, r); g.arcTo(x, y, x + w, y, r); g.closePath(); };
export const poly = (g, P) => { g.beginPath(); for (const [x, y] of P) g.lineTo(x, y); g.closePath(); };
/** Les pièces déjà dessinées : une tôle, une rotule, un membre se dessinent une fois, puis se copient. Une petite machine ne redessine rien. */
let grain = 40, PIECES = new Map(); const TAILLES = new Map();
/** Points par case des pièces gardées : la finesse de l'image, par paliers, pour que l'œil puisse s'approcher sans tout refaire. */
export function finesse(s) { const k = Math.ceil(12 * 1.25 ** Math.ceil(Math.log(s / 12) / Math.log(1.25) - 0.05)); if (k === grain) return; grain = k; PIECES = TAILLES.get(k); if (!PIECES) TAILLES.set(k, (PIECES = new Map())); if (TAILLES.size > 2) TAILLES.delete(TAILLES.keys().next().value === k ? [...TAILLES.keys()][1] : TAILLES.keys().next().value); }
function gardee(g, cle, x, y, w, h, dessine) { let c = PIECES.get(cle); if (!c) { if (PIECES.size > 260) PIECES.clear(); c = document.createElement('canvas'); c.width = Math.max(1, Math.ceil(w * grain)); c.height = Math.max(1, Math.ceil(h * grain)); const q = c.getContext('2d', { willReadFrequently: true }); q.setTransform(c.width / w, 0, 0, c.height / h, (-x * c.width) / w, (-y * c.height) / h); q.lineJoin = 'round'; dessine(q); PIECES.set(cle, c); } g.drawImage(c, x, y, w, h); }
/** Une plaque aux angles adoucis, cernée, avec son filet de lumière. */
export function plaque(g, x, y, w, h, c = METAL.tole, o = {}) { const X = x + w / 2, Y = y + h / 2; g.translate(X, Y); gardee(g, `p${w.toFixed(2)},${h.toFixed(2)},${c[1]},${o.r ?? ''},${o.trait ?? ''},${o.e ?? ''},${o.filet ?? ''}`, -w / 2 - 0.04, -h / 2 - 0.04, w + 0.08, h + 0.08, (q) => plaque0(q, -w / 2, -h / 2, w, h, c, o)); g.translate(-X, -Y); }
function plaque0(g, x, y, w, h, c = METAL.tole, { r = 0.08, trait = ENCRE, e = 0.045, filet = 1 } = {}) { g.save(); g.translate(x + w / 2, y + h / 2); rr(g, -w / 2, -h / 2, w, h, r); g.fillStyle = degrade(g, c, h); g.fill(); g.strokeStyle = trait; g.lineWidth = e; g.stroke(); if (filet && h > 0.14) { g.fillStyle = 'rgba(235,245,255,.28)'; g.fillRect(-w / 2 + r + 0.02, -h / 2 + e * 0.9, w - 2 * r - 0.04, 0.03); } g.restore(); }
/** Les rayures de sécurité. */
export function raies(g, x, y, w, h, pas = 0.26) { g.translate(x, y); gardee(g, `r${w.toFixed(2)},${h.toFixed(2)},${pas}`, 0, 0, w, h, (q) => raies0(q, 0, 0, w, h, pas)); g.translate(-x, -y); }
function raies0(g, x, y, w, h, pas) { g.save(); g.beginPath(); g.rect(x, y, w, h); g.clip(); g.fillStyle = '#e2a52c'; g.fillRect(x, y, w, h); g.fillStyle = '#16130f'; for (let u = x - h; u < x + w + h; u += pas) { g.beginPath(); g.moveTo(u, y + h); g.lineTo(u + h, y); g.lineTo(u + h + pas / 2, y); g.lineTo(u + pas / 2, y + h); g.fill(); } g.restore(); }
/** Un membre articulé, d'un point à l'autre : il s'affine, un trait de couleur court dessus. */
export function membre(g, x0, y0, x1, y1, a, b, c = METAL.acier, filet = null) { const d = Math.hypot(x1 - x0, y1 - y0) || 1e-3, l = Math.max(0.04, Math.round(d * 20) / 20), m = a + 0.04; g.save(); g.translate(x0, y0); g.rotate(Math.atan2(y1 - y0, x1 - x0)); gardee(g, `m${l},${a},${b},${c[1]},${filet ?? ''}`, -m, -m, l + m + b + 0.04, 2 * m, (q) => membre0(q, l, a, b, c, filet)); g.restore(); }
function membre0(g, d, a, b, c, filet) {
  g.save(); g.beginPath(); g.arc(0, 0, a, Math.PI / 2, -Math.PI / 2); g.lineTo(d, -b); g.arc(d, 0, b, -Math.PI / 2, Math.PI / 2); g.closePath(); g.fillStyle = degrade(g, c, a * 2.2); g.fill(); g.strokeStyle = ENCRE; g.lineWidth = 0.045; g.stroke(); if (filet) { g.fillStyle = filet; g.fillRect(d * 0.22, -a * 0.28, d * 0.5, a * 0.5); } g.restore();
}
export const rotule = (g, x, y, r, c = METAL.sombre) => { const m = r + 0.04; g.translate(x, y); gardee(g, `o${r},${c[1]}`, -m, -m, 2 * m, 2 * m, (q) => rotule0(q, r, c)); g.translate(-x, -y); };
const rotule0 = (g, r, c) => { g.save(); g.beginPath(); g.arc(0, 0, r, 0, TAU); g.fillStyle = degrade(g, c, r * 2); g.fill(); g.strokeStyle = ENCRE; g.lineWidth = 0.04; g.stroke(); g.fillStyle = 'rgba(232,243,255,.75)'; g.beginPath(); g.arc(0, 0, r * 0.32, 0, TAU); g.fill(); g.restore(); };
/** Le genou ou le coude entre deux points. s : de quel côté il plie. */
const plier = (x0, y0, x1, y1, a, b, s) => { const dx = x1 - x0, dy = y1 - y0, d = cl(Math.hypot(dx, dy), 1e-3, a + b - 1e-3), k = (a * a - b * b + d * d) / (2 * d), h = Math.sqrt(Math.max(0, a * a - k * k)), ux = dx / d, uy = dy / d; return [x0 + ux * k - uy * h * s, y0 + uy * k + ux * h * s]; };
// ——— La roche ———
export const ROCHE2 = { [TUF]: ['#33577a', '#305375'], [ROCHE]: ['#214467', '#1f4062'], [BASALTE]: ['#152e47', '#132b43'], [DALLE]: ['#0b1828', '#0a1726'] };
/** Les hachures d'une coupe de terrain : le tuf en points, la roche en traits, le basalte en chevrons, la dalle en croix. */
export function hachure(g, t, x, y, i) {
  const a = hz(i, 1), b = hz(i, 2); g.lineWidth = 0.035; g.lineCap = 'round'; g.beginPath();
  if (t === TUF) { g.fillStyle = 'rgba(178,212,240,.26)'; for (let k = 0; k < 4; k++) { g.moveTo(x + 0.2 + 0.6 * hz(i, k + 3), y + 0.2 + 0.6 * hz(i, k + 9)); g.arc(x + 0.2 + 0.6 * hz(i, k + 3), y + 0.2 + 0.6 * hz(i, k + 9), 0.030 + 0.022 * hz(i, k), 0, TAU); } g.fill(); return; }
  if (t === BASALTE) { g.strokeStyle = 'rgba(128,180,226,.24)'; for (const [u, v] of [[0.24, 0.34], [0.56, 0.70]]) { const q = (a - 0.5) * 0.14; g.moveTo(x + u - 0.12 + q, y + v + 0.09); g.lineTo(x + u + q, y + v - 0.05); g.lineTo(x + u + 0.12 + q, y + v + 0.09); } }
  else if (t === DALLE) { g.strokeStyle = 'rgba(120,170,215,.085)'; g.moveTo(x + 0.15, y + 0.85); g.lineTo(x + 0.85, y + 0.15); g.moveTo(x + 0.15, y + 0.15); g.lineTo(x + 0.85, y + 0.85); }
  else { g.strokeStyle = 'rgba(150,198,240,.20)'; const n = a > 0.62 ? 3 : a > 0.25 ? 2 : 0; for (let k = 0; k < n; k++) { const u = 0.22 + b * 0.2 + k * 0.17; g.moveTo(x + u, y + 0.66 - a * 0.1); g.lineTo(x + u + 0.18, y + 0.66 - a * 0.1 - 0.26); } }
  g.stroke();
}
// ——— Les minerais ———
/** Un minerai, à sa forme autant qu'à sa couleur : cristaux, nodules, cubes en gradins, lames. r : son rayon. */
export function minerai(g, q, x, y, r, n = 0) {
  const c = MINE2[q]; if (!c) return; g.save(); g.translate(x, y); g.scale(r, r); g.lineJoin = 'round'; g.lineWidth = 0.09; g.strokeStyle = ENCRE; const a0 = hz(n, 31) * TAU;
  const ombre = (f) => { g.save(); g.translate(0.10, 0.16); g.fillStyle = OMBRE; f(); g.fill(); g.restore(); };
  if (q === 1) for (const [a, l, w] of [[a0, 1, 0.26], [a0 + 2.2, 0.86, 0.22], [a0 + 4.1, 0.92, 0.24]]) { g.save(); g.rotate(a); const P = [[-0.12, -w], [l - 0.28, -w * 0.9], [l, 0], [l - 0.28, w * 0.9], [-0.12, w]]; ombre(() => poly(g, P)); poly(g, P); g.fillStyle = c[1]; g.fill(); poly(g, [[-0.12, -w], [l - 0.28, -w * 0.9], [l, 0], [-0.12, 0]]); g.fillStyle = c[Math.cos(a - 4.2) > 0 ? 0 : 2]; g.fill(); poly(g, P); g.stroke(); g.restore(); }
  else if (q === 2) for (const [u, v, k] of [[-0.42, 0.20, 0.46], [0.40, 0.28, 0.40], [0.02, -0.34, 0.50], [0.50, -0.32, 0.26]]) { const C = Math.cos(a0), S = Math.sin(a0), X = u * C - v * S, Y = u * S + v * C, f = () => { g.beginPath(); g.arc(X, Y, k, 0, TAU); }; ombre(f); f(); g.fillStyle = c[1]; g.fill(); g.stroke(); g.beginPath(); g.arc(X - k * 0.25, Y - k * 0.30, k * 0.42, 0, TAU); g.fillStyle = c[0]; g.fill(); g.beginPath(); g.arc(X, Y, k * 0.72, 0.3, 1.7); g.strokeStyle = c[2]; g.stroke(); g.strokeStyle = ENCRE; }
  else if (q === 3) for (const [u, v, k, a] of [[-0.24, 0.16, 0.52, 0.2], [0.44, -0.30, 0.36, 0.7], [0.46, 0.46, 0.26, 0.4]]) { g.save(); g.rotate(a0 * 0.25); g.translate(u, v); g.rotate(a); const f = () => { g.beginPath(); g.rect(-k, -k, 2 * k, 2 * k); }; ombre(f); f(); g.fillStyle = c[2]; g.fill(); g.stroke(); g.fillStyle = c[1]; g.fillRect(-k * 0.74, -k * 0.82, k * 1.5, k * 1.5); g.fillStyle = c[0]; g.fillRect(-k * 0.46, -k * 0.60, k * 0.86, k * 0.86); g.restore(); }
  else if (q === 5) for (let k = 0; k < 5; k++) { g.save(); g.rotate(a0 + k * 1.257); const l = k % 2 ? 0.82 : 1, P = [[0, -0.13], [l - 0.2, -0.15], [l, 0.02], [0, 0.13]]; ombre(() => poly(g, P)); poly(g, P); g.fillStyle = c[1]; g.fill(); poly(g, [[0, -0.13], [l - 0.2, -0.15], [l, 0.02], [0, 0]]); g.fillStyle = c[0]; g.fill(); poly(g, P); g.stroke(); g.restore(); }
  else caisse(g, 0, 0.3, 1.5);
  g.restore();
}
/** Un bloc de roche, tourné. c : ses deux tons ; eclat : un pan qui brille. */
export function caillou(g, x, y, r, a, c = ['#8ea3b8', '#566b80'], n = 0, eclat = null) { const N = 6; g.save(); g.translate(x, y); g.rotate(a); g.beginPath(); for (let k = 0; k < N; k++) { const q = (k / N) * TAU, d = r * (0.80 + 0.28 * hz(n, k)); g.lineTo(Math.cos(q) * d, Math.sin(q) * d); } g.closePath(); g.fillStyle = c[1]; g.fill(); if (r > 0.09) { g.strokeStyle = ENCRE; g.lineWidth = Math.min(0.05, r * 0.16); g.stroke(); const d = (k) => { const q = (k / N) * TAU, e = r * 0.9 * (0.80 + 0.28 * hz(n, k)); return [Math.cos(q) * e, Math.sin(q) * e]; }; const h = Math.round((-Math.PI * 0.6 - a) / TAU * N); g.beginPath(); g.moveTo(...d((((h - 1) % N) + N) % N)); g.lineTo(...d(((h % N) + N) % N)); g.lineTo(...d((((h + 1) % N) + N) % N)); g.lineTo(0, 0); g.closePath(); g.fillStyle = eclat ?? c[0]; g.fill(); } g.restore(); }
export function caisse(g, x, y, w = 1) { g.save(); g.translate(x, y); g.scale(w, w); plaque(g, -0.44, -0.56, 0.88, 0.56, METAL.jaune, { r: 0.05 }); plaque(g, -0.48, -0.66, 0.96, 0.18, METAL.sombre, { r: 0.05 }); g.fillStyle = ENCRE; g.fillRect(-0.12, -0.40, 0.24, 0.16); g.fillStyle = CYAN; g.fillRect(-0.08, -0.34, 0.16, 0.04); g.restore(); }
// ——— Le mécha ———
const FORET2 = 0.98;
/** La foreuse : un cône d'acier dont la vis tourne. */
export function foret(g, x, y, a, tour, c, chaud) { const f = Math.floor((((tour * 5) % 1) + 1) % 1 * 8), h = Math.round(chaud * 3); g.save(); g.translate(x, y); g.rotate(a); gardee(g, `f${f},${h},${c[1]}`, -0.2, -0.36, 1.24, 0.72, (q) => foret0(q, f / 40, c, h / 3)); g.restore(); }
function foret0(g, tour, c, chaud) {
  g.save(); plaque(g, -0.16, -0.30, 0.22, 0.60, METAL.sombre, { r: 0.05, filet: 0 }); const C = () => poly(g, [[0.04, -0.27], [0.30, -0.23], [FORET2, 0], [0.30, 0.23], [0.04, 0.27]]); C(); g.fillStyle = degrade(g, c, 0.54); g.fill(); g.save(); C(); g.clip(); g.strokeStyle = c[2]; g.lineWidth = 0.075; for (let k = 0; k < 6; k++) { const u = (((k / 5 + tour) % 1) + 1) % 1, q = u * 1.15 - 0.08; g.beginPath(); g.moveTo(q - 0.10, -0.32); g.quadraticCurveTo(q + 0.10, 0, q + 0.06, 0.32); g.stroke(); } if (chaud > 0.02) { const d = g.createLinearGradient(0.35, 0, FORET2, 0); d.addColorStop(0, 'rgba(255,110,30,0)'); d.addColorStop(1, `rgba(255,170,80,${0.85 * chaud})`); g.fillStyle = d; g.fillRect(0, -0.4, 1.2, 0.8); } g.restore(); C(); g.strokeStyle = ENCRE; g.lineWidth = 0.045; g.stroke(); g.restore();
}
/** e : où il en est (voir rendu2d.js). Le centre du mécha est à l'origine, ses pieds à 1,43. */
export function mecha(g, p) {
  const c = CHASSIS2[p.chassis] ?? CHASSIS2.polyvalent, acier = METAL.acier, sombre = METAL.sombre; g.save(); g.translate(p.x, p.y); g.rotate(p.incl); g.scale(p.face, 1); g.lineJoin = 'round';
  // La jambe et le bras du fond, dans l'ombre
  const jambe = ([fx, fy, fa], hx, fond) => { const hy = 0.34 + p.bas, [kx, ky] = plier(hx, hy, fx, fy - 0.14, 0.56, 0.56, -1), m = fond ? sombre : acier; membre(g, hx, hy, kx, ky, 0.19, 0.15, fond ? sombre : c); membre(g, kx, ky, fx, fy - 0.14, 0.15, 0.11, m); rotule(g, kx, ky, 0.12); g.save(); g.translate(fx, fy); g.rotate(fa); gardee(g, `pied${fond ? 1 : 0}`, -0.30, -0.24, 0.76, 0.28, (g) => { poly(g, [[-0.26, 0], [-0.20, -0.17], [0.14, -0.19], [0.40, -0.06], [0.40, 0]]); g.fillStyle = degrade(g, fond ? sombre : acier, 0.4); g.fill(); g.strokeStyle = ENCRE; g.lineWidth = 0.045; g.stroke(); }); g.restore(); };
  const b = p.bas, t = p.pit; jambe(p.pieds[1], -0.10, 1);
  g.save(); g.translate(0, b); g.rotate(t); { const [ex, ey] = plier(0.10, -0.42, ...p.main, 0.55, 0.55, 1); membre(g, 0.10, -0.42, ex, ey, 0.16, 0.12, sombre); membre(g, ex, ey, ...p.main, 0.13, 0.11, sombre); for (const s of [-1, 1]) membre(g, ...p.main, p.main[0] + 0.20, p.main[1] + s * 0.13, 0.05, 0.03, acier); }
  // La benne du dos : elle se remplit
  plaque(g, -1.12, -0.86, 0.52, 0.92, METAL.tole, { r: 0.08, trait: ENCRE }); g.fillStyle = '#071220'; g.fillRect(-1.04, -0.74, 0.34, 0.68); if (p.plein > 0.01) { const h = 0.68 * p.plein; g.fillStyle = '#8b745d'; g.fillRect(-1.04, -0.06 - h, 0.34, h); g.fillStyle = '#c9a987'; g.fillRect(-1.04, -0.06 - h, 0.34, 0.05); } g.strokeStyle = LISERE; g.lineWidth = 0.03; g.strokeRect(-1.04, -0.74, 0.34, 0.68);
  for (const x of [-0.62, -0.38]) { plaque(g, x, 0.06, 0.18, 0.30, sombre, { r: 0.04, filet: 0 }); } g.restore();
  jambe(p.pieds[0], 0.12, 0); g.save(); g.translate(0, b); g.rotate(t);
  // Le bassin, le buste peint, ses ouïes, son liseré
  gardee(g, `buste${c[1]}`, -0.72, -0.96, 1.52, 1.50, (g) => {
  plaque(g, -0.30, 0.14, 0.62, 0.34, sombre, { r: 0.08 }); poly(g, [[-0.66, -0.70], [-0.42, -0.90], [0.42, -0.90], [0.74, -0.58], [0.66, -0.12], [0.36, 0.24], [-0.38, 0.24], [-0.64, -0.10]]); g.fillStyle = degrade(g, c, 1.5); g.fill(); g.strokeStyle = ENCRE; g.lineWidth = 0.055; g.stroke(); g.strokeStyle = 'rgba(255,255,255,.45)'; g.lineWidth = 0.035; g.beginPath(); g.moveTo(-0.40, -0.84); g.lineTo(0.40, -0.84); g.lineTo(0.68, -0.56); g.stroke();
  poly(g, [[0.10, -0.52], [0.60, -0.52], [0.56, -0.16], [0.34, 0.06], [0.10, 0.06]]); g.fillStyle = degrade(g, acier, 1.1); g.fill(); g.strokeStyle = ENCRE; g.lineWidth = 0.035; g.stroke(); g.strokeStyle = '#41556b'; g.lineWidth = 0.045; g.beginPath(); for (const y of [-0.38, -0.27, -0.16]) { g.moveTo(0.20, y); g.lineTo(0.48, y); } g.stroke(); raies(g, -0.52, 0.06, 0.52, 0.09, 0.16); });
  // La tête : une visière, un arceau
  g.save(); g.translate(0.16, -0.90); g.rotate(p.tete); gardee(g, `tete${p.yeux}`, -0.30, -0.42, 0.64, 0.50, (g) => { plaque(g, -0.24, -0.36, 0.52, 0.38, acier, { r: 0.10 }); g.fillStyle = '#071220'; rr(g, 0.00, -0.27, 0.30, 0.17, 0.05); g.fill(); g.fillStyle = p.yeux; rr(g, 0.05, -0.235, 0.24, 0.095, 0.04); g.fill(); }); g.restore(); gardee(g, `arceau${c[1]}`, -0.40, -1.54, 1.12, 0.78, (g) => { g.strokeStyle = ENCRE; g.lineWidth = 0.13; g.beginPath(); g.moveTo(-0.28, -0.86); g.quadraticCurveTo(-0.26, -1.44, 0.16, -1.44); g.quadraticCurveTo(0.62, -1.42, 0.62, -0.80); g.stroke(); g.strokeStyle = c[1]; g.lineWidth = 0.065; g.stroke(); });
  // Les phares
  for (const [x, y] of [[0.62, -0.72], [0.44, -1.34]]) { rotule(g, x, y, 0.11, sombre); g.fillStyle = p.lampe > 0.05 ? '#fffbe8' : '#31465a'; g.beginPath(); g.arc(x + 0.03, y, 0.065, 0, TAU); g.fill(); }
  // L'arme, sur l'épaule : elle suit sa cible
  if (p.arme !== null) { g.save(); g.translate(-0.20, -1.06); rotule(g, 0, 0.06, 0.15, sombre); g.rotate(p.arme - t); plaque(g, -0.30, -0.14, 0.46, 0.28, METAL.tole, { r: 0.05, trait: ENCRE }); const k = -0.10 * p.recul; plaque(g, 0.14 + k, -0.075, 0.48, 0.15, acier, { r: 0.03, filet: 0 }); plaque(g, 0.56 + k, -0.10, 0.12, 0.20, sombre, { r: 0.03, filet: 0 }); g.fillStyle = AMBRE; g.fillRect(-0.22, 0.04, 0.26, 0.045); g.restore(); }
  // Le bras de forage
  const [hx, hy] = p.bras, d = Math.hypot(hx + 0.02, hy + 0.40) || 1, an = Math.atan2(hy + 0.40, hx + 0.02), wx = hx - Math.cos(an) * FORET2, wy = hy - Math.sin(an) * FORET2, [ex, ey] = plier(-0.02, -0.40, wx, wy, 0.48, 0.48, d > 1.6 ? 0.3 : 1); membre(g, -0.02, -0.40, ex, ey, 0.20, 0.16, c); membre(g, ex, ey, wx, wy, 0.18, 0.16, acier, 'rgba(67,209,255,.55)'); rotule(g, ex, ey, 0.13); foret(g, wx, wy, an, p.tour, p.bronze ? METAL.bronze : acier, p.chaud); rotule(g, -0.02, -0.40, 0.23, c);
  g.restore(); g.restore();
}
// ——— Les ROBX : chenilles, tourelle, bras à outil ———
/** v : il roule ; but : ce que son outil touche, vu de lui ; main : ce que fait l'autre bras. */
export function robx(g, x, y, sens, pas, but, T, travail) {
  g.save(); g.translate(x, y); g.fillStyle = OMBRE; g.beginPath(); g.ellipse(0.05, 0.02, 0.66, 0.07, 0, 0, TAU); g.fill(); g.scale(sens, 1); g.lineJoin = 'round';
  rr(g, -0.56, -0.30, 1.12, 0.30, 0.15); g.fillStyle = '#16283b'; g.fill(); g.strokeStyle = ENCRE; g.lineWidth = 0.045; g.stroke(); g.strokeStyle = '#4d6379'; g.lineWidth = 0.05; g.setLineDash([0.08, 0.07]); g.lineDashOffset = -pas; rr(g, -0.52, -0.265, 1.04, 0.23, 0.115); g.stroke(); g.setLineDash([]); for (const u of [-0.38, -0.13, 0.13, 0.38]) { g.beginPath(); g.arc(u, -0.145, 0.075, 0, TAU); g.fillStyle = '#8ba0b6'; g.fill(); }
  plaque(g, -0.44, -0.50, 0.84, 0.22, METAL.sombre, { r: 0.06 }); g.fillStyle = CYAN; for (const u of [-0.34, -0.24, -0.14]) g.fillRect(u, -0.41, 0.05, 0.06);
  const k = travail ? 0.014 * Math.sin(T * 61) : 0, bx = but ? but[0] * sens : 0.92, by = but ? but[1] : -0.52, d = Math.hypot(bx - 0.04, by + 0.66) || 1, R = Math.min(1.16, d), hx = 0.04 + ((bx - 0.04) / d) * R + k, hy = -0.66 + ((by + 0.66) / d) * R, [ex, ey] = plier(0.04, -0.66, hx, hy, 0.60, 0.60, -1); membre(g, 0.04, -0.66, ex, ey, 0.085, 0.07, METAL.acier); membre(g, ex, ey, hx, hy, 0.075, 0.045, METAL.sombre); rotule(g, ex, ey, 0.07);
  poly(g, [[-0.40, -0.50], [-0.36, -0.78], [0.14, -0.84], [0.30, -0.66], [0.26, -0.50]]); g.fillStyle = degrade(g, METAL.jaune, 1.5); g.fill(); g.strokeStyle = ENCRE; g.lineWidth = 0.045; g.stroke(); g.fillStyle = 'rgba(255,255,255,.4)'; g.fillRect(-0.30, -0.755, 0.36, 0.03); g.fillStyle = ENCRE; g.fillRect(0.06, -0.72, 0.17, 0.11); g.fillStyle = VERT; g.fillRect(0.09, -0.69, 0.12, 0.05); g.restore(); return [x + hx * sens, y + hy];
}
// ——— La faune ———
/** Le Fouisseur : un crabe rouille, huit pattes, deux pinces. */
function gru(g, p) {
  const C = ['#f0a07a', '#b35c3c', '#6e3020']; g.lineCap = 'round'; for (const s of [0, 1]) for (let i = 0; i < 4; i++) { const q = p.pas * 9 + i * 1.7 + s * 3.1, x = -0.34 + i * 0.22, lx = Math.sin(q) * 0.10 * p.va, ly = Math.max(0, Math.cos(q)) * 0.12 * p.va, hx = x * 1.25 + (x < 0 ? -0.10 : 0.10), fx = hx * 1.2 + lx + (x < 0 ? -0.08 : 0.08); g.strokeStyle = ENCRE; g.lineWidth = 0.115; const t = () => { g.beginPath(); g.moveTo(x, -0.20); g.lineTo(hx, -0.44 - (i % 2) * 0.05); g.lineTo(fx, -ly); g.stroke(); }; t(); g.strokeStyle = s ? C[1] : C[2]; g.lineWidth = 0.06; t(); }
  g.beginPath(); g.ellipse(-0.04, -0.34, 0.46, 0.25, -0.06, 0, TAU); g.fillStyle = degrade(g, C, 1.0); g.fill(); g.strokeStyle = ENCRE; g.lineWidth = 0.05; g.stroke(); g.strokeStyle = C[0]; g.lineWidth = 0.035; for (const u of [-0.24, -0.06, 0.12]) { g.beginPath(); g.arc(u, -0.36, 0.17, -2.2, -0.9); g.stroke(); } const a = 0.35 + 0.5 * p.coup; for (const s of [-1, 1]) { const x = 0.40 + 0.26 * p.coup, y = -0.30 + s * 0.06; membre(g, 0.32, -0.30, x + 0.06, y, 0.06, 0.05, C); g.save(); g.translate(x + 0.08, y); g.rotate(s * a); poly(g, [[-0.04, -0.07], [0.20, -0.09], [0.34, 0.02], [0.14, 0.03], [-0.04, 0.07]]); g.fillStyle = C[0]; g.fill(); g.strokeStyle = ENCRE; g.lineWidth = 0.04; g.stroke(); g.restore(); } return [[0.30, -0.46], [0.38, -0.42]];
}
/** Le Soufflard : une chenille à épines, la gueule en entonnoir. */
function cra(g, p) {
  const C = ['#ffe08a', '#d9a32c', '#86601a'], N = 8, P = []; for (let i = 0; i < N; i++) { const u = i / (N - 1); P.push([-0.92 + u * 1.5, -0.24 - 0.10 * Math.sin(u * 3.1) - (i > 5 ? (i - 5) * 0.10 * (1 + 0.6 * p.coup) : 0) + 0.045 * p.va * Math.sin(p.pas * 8 - i * 1.1), 0.13 + 0.15 * Math.sin(0.35 + u * 2.3)]); }
  for (const [i, [x, y, r]] of P.entries()) { g.strokeStyle = ENCRE; g.lineWidth = 0.07; g.beginPath(); g.moveTo(x, y); g.lineTo(x + 0.06 * Math.sin(p.pas * 9 + i * 1.4) * p.va, 0); g.stroke(); poly(g, [[x - 0.07, y - r * 0.8], [x - 0.13, y - r - 0.17], [x + 0.06, y - r * 0.85]]); g.fillStyle = C[0]; g.fill(); g.lineWidth = 0.035; g.stroke(); g.beginPath(); g.arc(x, y, r, 0, TAU); g.fillStyle = degrade(g, C, 0.9); g.fill(); g.strokeStyle = ENCRE; g.lineWidth = 0.045; g.stroke(); g.beginPath(); g.arc(x, y, r * 0.66, 0.4, 2.4); g.strokeStyle = C[2]; g.lineWidth = 0.04; g.stroke(); }
  const [x, y] = P[N - 1]; g.save(); g.translate(x, y); g.rotate(-0.25 - 0.35 * p.coup); poly(g, [[0, -0.15], [0.34, -0.27 - 0.08 * p.coup], [0.27, 0], [0.34, 0.25 + 0.08 * p.coup], [0, 0.15]]); g.fillStyle = C[1]; g.fill(); g.strokeStyle = ENCRE; g.lineWidth = 0.045; g.stroke(); poly(g, [[0.10, -0.08], [0.30, -0.17], [0.25, 0], [0.30, 0.16], [0.10, 0.08]]); g.fillStyle = p.coup > 0.2 ? '#fff0b0' : '#5b2a12'; g.fill(); g.restore(); return [[x - 0.02, y - 0.17], [x + 0.08, y - 0.15]];
}
/** Le Broyeur : des blocs de roche qui marchent, des cristaux sur le dos. */
function beh(g, p) {
  const C = ['#70879e', '#3f566c'], D = ['#4d6379', '#283a4c'], m = Math.sin(p.pas * 4), k = p.va; for (const [x, s, c] of [[-0.95, 1, D], [0.72, -1, D], [-0.55, -1, C], [1.02, 1, C]]) { const l = Math.max(0, s * m) * 0.20 * k; caillou(g, x * 0.9, -0.72, 0.42, x, c, 11 + Math.round(x * 9)); caillou(g, x + s * m * 0.14 * k, -0.30 - l, 0.38, x * 2, c, 21 + Math.round(x * 9)); }
  for (const [x, y, l, a, w] of [[-0.75, -1.75, 0.60, -2.0, 0.13], [-0.35, -1.95, 0.78, -1.7, 0.15], [0.10, -1.95, 0.56, -1.3, 0.12], [-1.05, -1.45, 0.40, -2.5, 0.10]]) { g.save(); g.translate(x, y + 0.15); g.rotate(a); poly(g, [[0, -w], [l * 0.75, -w * 0.8], [l, 0], [l * 0.75, w * 0.8], [0, w]]); g.fillStyle = MINE2[1][1]; g.fill(); poly(g, [[0, -w], [l * 0.75, -w * 0.8], [l, 0], [0, 0]]); g.fillStyle = MINE2[1][0]; g.fill(); poly(g, [[0, -w], [l * 0.75, -w * 0.8], [l, 0], [l * 0.75, w * 0.8], [0, w]]); g.strokeStyle = ENCRE; g.lineWidth = 0.05; g.stroke(); g.restore(); }
  for (const [x, y, r, n, c] of [[-1.10, -1.05, 0.52, 3, D], [0.50, -1.05, 0.56, 4, D], [-0.50, -1.30, 0.72, 5, C], [0.20, -1.42, 0.60, 6, C], [-0.15, -0.88, 0.55, 7, C]]) caillou(g, x, y + 0.02 * Math.sin(p.pas * 4 + n), r, n, c, n); const h = p.coup, x = 1.05 + 0.35 * h, y = -1.02 + 0.30 * h; caillou(g, x, y, 0.50, 0.4, C, 8); caillou(g, x + 0.28, y + 0.34 + 0.06 * h, 0.27, 1, D, 9); g.fillStyle = ENCRE; rr(g, x - 0.06, y - 0.20, 0.42, 0.15, 0.06); g.fill(); return [[x + 0.06, y - 0.125], [x + 0.24, y - 0.125]];
}
/** Une bête, les pieds à l'origine. Rend ses yeux, à faire luire. */
export function bete(g, b, p) {
  g.save(); g.translate(p.x, p.y); g.rotate(p.a); g.scale(p.face * p.ech, p.ech * (p.mort ? -0.9 : 1)); if (p.mort) g.translate(0, b.g === 'beh' ? 1.5 : 0.55); g.globalAlpha = p.alpha; g.lineJoin = 'round'; const Y = (b.g === 'gru' ? gru : b.g === 'cra' ? cra : beh)(g, p); if (!p.mort) { g.fillStyle = '#ffd24a'; for (const [x, y] of Y) { g.beginPath(); g.arc(x, y, b.g === 'beh' ? 0.055 : 0.042, 0, TAU); g.fill(); } } const M = g.getTransform(), R = p.mort ? [] : Y.map(([x, y]) => [M.a * x + M.c * y + M.e, M.b * x + M.d * y + M.f]); g.restore(); return R;
}
