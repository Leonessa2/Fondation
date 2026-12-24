// Ce qui vole : éclats, poussière, étincelles, feu, gaz, ondes. Ne change rien au jeu.
import { VIDE, SOL, PUITS, AXE, CALE, MINERAIS, TUF, L } from './regles.js';
const ROCHES = [[0.42, 0.25, 0.16], [0.40, 0.22, 0.13], [0.24, 0.23, 0.25], [0.12, 0.13, 0.16], [0.16, 0.12, 0.11], [0.3, 0.2, 0.15], [0.36, 0.32, 0.28], [0.24, 0.23, 0.25]];
const POUSSIERE = [0.50, 0.45, 0.41];
export const hexa = (c) => [1, 3, 5].map((i) => (parseInt(c.slice(i, i + 2), 16) / 255) ** 2.2);
export const COUL = [...MINERAIS.map((m) => (m ? hexa(m.c) : [0.4, 0.3, 0.2])), [0.4, 0.3, 0.2], [0.4, 0.3, 0.2], [0.3, 1, 0.15], [1, 0.16, 0.34]];
const h = (a) => (Math.random() - 0.5) * 2 * a, r = Math.random;
export class Effets {
  constructor() { this.P = []; this.max = 1100; this.ondes = []; this.choc = 0; this.eclairs = []; this.nb = 1; this.recul = [0, 0, 0, 0]; this.ralenti = 0; }
  /** genre : 0 éclat de roche (s : sorte), 1 poussière, 2 étincelle, 3 feu, 4 gaz, 5 fumée noire. */
  un(g, x, y, z, vx, vy, vz, vie, ra, c, s) { if (this.P.length >= this.max) this.P.shift(); this.P.push({ g, x, y, z, vx, vy, vz, t: 0, vie, r: ra, c, s, a: r() * 6.3, va: h(4.5) }); }
  jet(n, f) { n = Math.round(n * this.nb); for (let i = 0; i < n; i++) f(i); }
  onde(x, y, v, R, c, f = 1) { this.ondes.push({ x, y, t: 0, v, r: R, c, f }); }
  eclair(x, y, c, vie, R, f) { this.eclairs.push({ x, y, c, t: 0, vie, r: R, f }); }
  secoue(k) { this.choc = Math.max(this.choc, k); }
  /** La caméra encaisse dans le sens du choc, puis revient. */
  pousse(dx, dy, k) { const n = Math.hypot(dx, dy) || 1; this.recul[2] += (dx / n) * k; this.recul[3] += (dy / n) * k; }
  gerbe(x, y, c, n, v, k = 3.5) { this.jet(n, () => this.un(2, x, y, -0.4, h(v), h(v), h(v * 0.4), 0.6 + r() * 0.8, 0.034, c.map((q) => q * k))); }
  evenement(e, m) {
    const { x, y } = e, t = e.t, o = m?.exo;
    if (t === 'acte') { this.secoue({ branche: 0.24, yeux: 0.12, foreuse: 0.22, avance: 0.20, mors: 0.30, ouvre: 0.34, cede: 0.46, lache: 0.34, freine: 0.78, lampe: 0.10, atterrit: 0.92, sasFerme: 0.18, saisi: 0.36 }[e.n] ?? 0); if (e.n === 'freine' && o) { /* le souffle des tuyères : il chasse la poussière contre les parois */ this.ralenti = 0.22; this.jet(54, (i) => { const a = (i / 27) * 6.28 + r(), v = 2.4 + r() * 4.2; this.un(1, o.x + Math.cos(a) * 0.5, o.y + 2.6 + r() * 1.6, -1.5 + Math.sin(a) * 0.5, Math.cos(a) * v, 1.2 + r() * 2.6, Math.sin(a) * v * 0.6, 0.8 + r() * 0.9, 0.24 + r() * 0.42, [0.30, 0.33, 0.39], 2.2); }); this.jet(16, () => { const s = r() < 0.5 ? -1 : 1; this.un(0, o.x + s * (2.4 + r() * 0.6), o.y + 1 + r() * 3, -1 - r() * 1.6, -s * r() * 2, r() * 2, h(1.2), 1.5 + r(), 0.03 + r() * r() * 0.09, ROCHES[2], 2); }); } if (e.n === 'atterrit' && o) { this.ralenti = 0.30; this.jet(64, (i) => { const a = (i / 32) * 6.28 + r(), v = 2.0 + r() * 4.6; this.un(1, o.x + Math.cos(a) * 0.8, o.y + 1.30, -1.5 + Math.sin(a) * 0.8, Math.cos(a) * v, -0.15 - r() * (i & 1 ? 0.5 : 1.5), Math.sin(a) * v * 0.7, 0.9 + r() * 1.1, 0.30 + r() * 0.50, [0.40, 0.39, 0.41], 2.6); }); this.jet(26, () => { const a = r() * 6.28, v = 3 + r() * 5; this.un(2, o.x + Math.cos(a) * 0.5, o.y + 1.36, -1.4 + Math.sin(a) * 0.5, Math.cos(a) * v, -1 - r() * 2.4, Math.sin(a) * v * 0.6, 0.3 + r() * 0.4, 0.020, [3.2, 1.8, 0.7]); }); this.jet(22, () => this.un(0, o.x + h(1), o.y + 1.3, -1.4 + h(0.7), h(4.4), -1.5 - r() * 3.4, h(2.2), 1.6 + r(), 0.025 + r() * r() * 0.10, ROCHES[2], 2)); } return; }
    if (t === 'perce') {
      const c = ROCHES[e.m] ?? ROCHES[2], s = Math.min(3, Math.max(1, e.m === 6 ? 2 : e.m)); if (!e.muet) { this.secoue(0.10 + e.m * 0.03); if (o) this.pousse(x - o.x, y - o.y, 0.55); }
      this.jet(e.muet ? 7 : 15, () => this.un(0, x + h(0.4), y + h(0.4), -r() * 0.9, h(2.8), h(2.4) - 1.5, h(1.2), 2 + r() * 2.4, 0.05 + r() * r() * 0.16, c, s));
      this.jet(e.muet ? 4 : 9, () => this.un(1, x + h(0.4), y + h(0.4), -r() * 0.8, h(0.9), h(0.7) - 0.25, 0.2, 1.3 + r() * 1.3, 0.4 + r() * 0.45, c));
      // le souffle : un nuage qui déborde vers celui qui a percé, puis retombe
      if (!e.muet && o) { const dx = o.x - x, dy = o.y - y, n = Math.hypot(dx, dy) || 1, cl = c.map((v) => v * 1.25 + 0.03); this.jet(6, () => { const v = 1.6 + r() * 2.6; this.un(1, x + h(0.4), y + h(0.45), -0.3 - r() * 0.7, (dx / n) * v + h(0.9), (dy / n) * v + h(0.9), 0.1, 1.5 + r() * 1.7, 0.55 + r() * 0.55, cl); }); this.jet(3, () => this.un(0, x + h(0.35), y + h(0.35), -r() * 0.6, h(1.6), h(1.2) - 0.6, h(0.6), 3 + r() * 2, 0.19 + r() * 0.12, c, s)); }
      if (e.q >= 1 && e.q <= 5) { this.gerbe(x, y, COUL[e.q], 16, 4, 3); this.eclair(x, y, COUL[e.q], 0.45, 4, 2.4); }
    } else if (t === 'trouve') { const c = COUL[e.m]; this.eclair(x, y, c, 1.4, 9, 5); this.onde(x, y, 8, 9, c, 1.3); this.secoue(0.3); this.gerbe(x, y, c, 46, 6); }
    else if (t === 'caverne') { this.onde(x, y, 7, 3.4, [1, 0.6, 0.45], 0.28); this.jet(34, () => this.un(1, x + h(3), y + h(1.2), -r() * 0.9, h(0.7), h(0.3) - 0.1, 0, 2.5 + r() * 2, 0.5 + r() * 0.6, ROCHES[2])); this.secoue(0.3); }
    else if (t === 'sonar') { this.onde(x, y, 8.5, 8, [0.25, 0.8, 1], 1); this.eclair(x, y, [0.25, 0.8, 1], 0.5, 6, 1.6); }
    else if (t === 'gaz') this.jet(26, () => this.un(4, x + h(0.4), y + h(0.4), -0.3, h(1.6), h(1.4) - 0.4, 0, 1.4 + r(), 0.35 + r() * 0.5, [0.40, 0.44, 0.20]));
    else if (t === 'craque') { this.secoue(0.12); this.jet(8, () => this.un(0, x + h(0.4), y + 0.5, -r(), h(0.6), r(), 0, 1.4 + r(), 0.03 + r() * 0.05, ROCHES[6], 2)); this.jet(5, () => this.un(1, x + h(0.4), y + 0.5, -0.4, h(0.2), 0.3, 0, 1.6, 0.3 + r() * 0.2, ROCHES[6])); }
    else if (t === 'ecrase') { this.secoue(0.4); this.pousse(0, 1, 0.9); this.jet(24, () => this.un(0, x + h(0.4), y - r() * 0.4, -r() * 0.9, h(5), -r() * 4, h(1.5), 2 + r() * 2, 0.05 + r() * 0.17, ROCHES[6], 2)); this.jet(14, () => this.un(1, x + h(0.5), y - 0.2, -0.4, h(2.2), -r() * 0.6, 0, 1.6 + r() * 1.4, 0.5 + r() * 0.5, ROCHES[6])); }
    else if (t === 'heurt') { this.secoue(0.55); if (o) this.pousse(o.x - x, o.y - y, 1.6); this.eclair(x, y, [1, 0.3, 0.15], 0.3, 4, 3); this.jet(18, () => this.un(2, x, y, -0.3, h(6), h(6), h(2), 0.4 + r() * 0.4, 0.03, [3, 1.6, 0.6])); }
    else if (t === 'prend') this.jet(5, () => this.un(2, x, y, -0.3, h(1.5), h(1.5), h(0.6), 0.3, 0.022, COUL[e.m].map((v) => v * 3)));
    else if (t === 'lache') this.jet(6, () => this.un(2, x + h(0.2), y + h(0.2), -0.8, h(1.6), h(1.4) - 0.6, h(0.6), 0.45, 0.022, COUL[e.m].map((v) => v * 2.6)));
    else if (t === 'verse') this.jet(3, () => this.un(0, x + h(0.4), y - 0.7, -1.6, h(0.8), -1.4, h(0.4), 0.7, 0.05 + r() * 0.05, ROCHES[1], 1));
    else if (t === 'vend') this.jet(5, () => this.un(2, (x ?? AXE) + h(0.3), y ?? (this.sol ?? 28) + 1.2, -2.6, h(1.4), -1.0 - r() * 1.6, h(0.6), 0.5, 0.026, COUL[e.m].map((v) => v * 3)));
    else if (t === 'lave') { this.eclair(x, y, [1, 0.42, 0.08], 1.2, 9, 5); this.secoue(0.35); this.gerbe(x, y, [1, 0.42, 0.08], 40, 6, 4); }
    else if (t === 'pose') { this.secoue(0.22); this.eclair(x, y, [0.5, 0.88, 1], 0.6, 6, 2.6); this.jet(12, () => this.un(1, x + h(1), y + (e.g === 'etai' ? 2.6 : 0.1), -r() * 1.6, h(1.2), -0.2 - r() * 0.3, 0, 1.4 + r(), 0.35 + r() * 0.3, ROCHES[1])); this.jet(16, () => this.un(2, x + h(0.9), y, -0.5 - r(), h(3), h(2) - 1, h(1.5), 0.4 + r() * 0.4, 0.028, [1.4, 2.4, 3])); }
    else if (t === 'tue') { const v = [1, 0.62, 0.26]; if (e.g === 'beh') { this.ralenti = 0.5; this.secoue(0.45); this.jet(30, () => this.un(1, x + h(1.5), y + 0.3 + h(0.2), -1.2 + h(0.6), h(2.6), -r() * 0.5, 0, 2 + r() * 1.4, 0.5 + r() * 0.5, [0.26, 0.23, 0.22])); } this.eclair(x, y, v, 0.4, 5, 2.6); this.gerbe(x, y, v, 26, 5, 2.4); this.jet(12, () => this.un(1, x + h(0.5), y + h(0.4), -1, h(1.2), h(0.8) - 0.3, 0, 1.4 + r(), 0.4 + r() * 0.4, [0.20, 0.16, 0.12])); this.jet(10, () => this.un(0, x + h(0.4), y + h(0.3), -1, h(3), -r() * 3, h(1.4), 2 + r(), 0.03 + r() * 0.08, ROCHES[3], 3)); }
    else if (t === 'tir') { this.secoue(e.laser ? 0.10 : 0.05); if (e.laser) this.eclair(x, y, [0.4, 0.8, 1.2], 0.12, 4, 1.6); else if (r() < 0.8) this.jet(1, () => this.un(2, x, y, -0.6, h(2), -2 - r() * 2, h(1.5), 0.6, 0.026, [2.2, 1.4, 0.5])); }
    else if (t === 'touche' || t === 'impact') { const c = e.laser ? [0.6, 1.6, 3] : [2.8, 1.6, 0.6]; if (e.laser) this.eclair(x, y, [0.35, 0.75, 1.2], 0.22, 3.4, 2); this.jet(e.laser ? 10 : 5, () => this.un(2, x, y, -0.9, h(4.5), h(4.5) - 0.6, h(1.6), 0.25 + r() * 0.3, 0.022, c)); if (t === 'impact') { this.jet(3, () => this.un(1, x, y, -0.8, h(0.6), h(0.5) - 0.2, 0, 0.9, 0.18 + r() * 0.16, ROCHES[2])); this.jet(2, () => this.un(0, x, y, -0.8, h(2), h(2) - 1, h(0.8), 1.2, 0.03 + r() * 0.04, ROCHES[2], 2)); } else this.jet(2, () => this.un(1, x, y, -1, h(0.8), h(0.6), 0, 0.7, 0.16 + r() * 0.12, [0.24, 0.03, 0.04])); }
    else if (t === 'galerie') { this.secoue(0.45); this.eclair(x, y, [1, 0.7, 0.4], 0.5, 6, 1.2); this.jet(30, () => this.un(1, x + h(1.4), y + h(1.1), -1.6, h(0.9), h(0.5) - 0.2, 0.4, 2 + r() * 1.6, 0.45 + r() * 0.5, ROCHES[2])); this.jet(18, () => this.un(0, x + h(1.4), y + h(1), -1.6, h(2.4), h(2) - 1, 1 + r(), 2 + r(), 0.05 + r() * 0.12, ROCHES[2], 2)); }
    else if (t === 'sortie') { this.secoue(0.2); this.jet(16, () => this.un(1, x + h(1.1), y + h(0.8), -1.7, h(1.1), h(0.5) - 0.2, 0.5, 1.6 + r(), 0.4 + r() * 0.4, ROCHES[2])); }
    else if (t === 'sas') { this.secoue(0.10); this.eclair(x, y, [0.4, 0.8, 1.2], 0.3, 4, 1.8); this.jet(14, () => this.un(2, x + h(0.4), y, -1.4 + h(0.5), h(3), 0.6 + r() * 3, h(1.4), 0.35 + r() * 0.4, 0.026, [1.6, 2.2, 3])); }
    else if (t === 'benne') this.eclair(AXE, (this.sol ?? 28) - 0.6, [0.35, 0.85, 1.1], 0.35, 5, 0.8);
    else if (t === 'acide') { this.eclair(x, y, [1, 0.62, 0.2], 0.4, 3.5, 2); this.gerbe(x, y, [1, 0.6, 0.2], 14, 4, 2.6); this.jet(8, () => this.un(0, x + h(0.2), y + h(0.2), -0.6, h(3), h(3) - 1, h(1), 1.6, 0.03 + r() * 0.05, ROCHES[2], 2)); this.jet(6, () => this.un(1, x + h(0.3), y + h(0.3), -0.6, h(0.8), -0.3, 0, 1.3, 0.35, [0.22, 0.18, 0.12])); }
    else if (t === 'panne') { this.secoue(0.7); this.ralenti = 0.6; }
    else if (t === 'pfpose') { this.secoue(0.16); this.jet(16, () => { const a = r() * 6.3; this.un(1, AXE + Math.cos(a) * 2.8, (this.sol ?? 28) - 0.15, -3.2 + Math.sin(a) * 2.6, Math.cos(a) * 1.4, -0.12, Math.sin(a), 1.6 + r(), 0.35 + r() * 0.35, ROCHES[2]); }); }
    else if (t === 'etage') this.P.length = 0;
  }
  /** La poussière et les étincelles du marteau d'un ROBX. D : le sens du coup. */
  robx(x, y, z, D, dt) { const k = (n) => r() < n * dt * this.nb; z += 0.45; if (k(26)) this.un(2, x, y, z, -D[0] * 3 + h(2.2), h(2.2) - 0.8, -D[2] * 3 + h(1.2), 0.3 + r() * 0.35, 0.021, [2.8, 1.4, 0.5]); if (k(9)) this.un(0, x, y, z, -D[0] * 1.6 + h(1), h(1) - 0.6, -D[2] * 1.8, 1.1, 0.025 + r() * 0.05, ROCHES[4], 3); if (k(4)) this.un(1, x, y, z, -D[0] * 0.5 + h(0.3), 0.05, -D[2] * 0.5, 1.6 + r(), 0.3 + r() * 0.3, [0.20, 0.17, 0.16]); }
  /** Ce qui sort en continu : le forage du mécha. p : la pointe de la foreuse. */
  continu(m, dt, p) {
    const k = (n) => r() < n * dt * this.nb, e = m.exo, f = e.fore?.[0]; this.sol = m.sol(); if (m.mode !== 'pilote' || !f || !p) return; const [px, py] = p, d = Math.hypot(px - e.x, py - e.y) || 1, ux = (px - e.x) / d, uy = (py - e.y) / d, c = ROCHES[f.t] ?? ROCHES[2], s = Math.min(3, Math.max(1, f.t === 6 ? 2 : f.t));
    if (k(f.bloque ? 34 : 80)) this.un(2, px + h(0.3), py + h(0.3), -0.35 + h(0.3), -ux * 5 + h(4), -uy * 5 + h(4) - 1, h(2.4), 0.3 + r() * 0.4, 0.024, f.bloque ? [3.2, 2, 0.9] : [2.8, 1.35, 0.5]);
    if (!f.bloque && k(48)) this.un(0, px + h(0.6), py + h(0.6), h(0.4) - 0.5, -ux * 3 + h(1.8), -uy * 3 + h(1.8) - 0.8, h(1.2), 1.4 + r(), 0.03 + r() * r() * 0.12, c, s);
    if (!f.bloque && k(26)) this.un(1, px + h(0.6), py + h(0.6), -0.4, -ux * 0.9 + h(0.6), -uy * 0.9 + h(0.5), 0, 1.1 + r(), 0.34 + r() * 0.4, c); this.secoue(f.bloque ? 0.05 : 0.10);
  }
  /** Ce que la masse du mécha fait à la mine : le souffle des tuyères au sol, l'atterrissage, le plafond qui s'effrite au-dessus de la foreuse. */
  milieu(m, dt, posee) {
    const e = m.exo; if (m.mode !== 'pilote' || e.base) { this.posee = posee?.[0]; return; } const k = (n) => r() < n * dt * this.nb, X = Math.floor(e.x), vide = (x, y) => !m.plein(Math.floor(x), Math.floor(y)); let s = -1;
    for (let i = 1; i < 6 && s < 0; i++) if (!vide(X, e.y + i)) s = Math.floor(e.y + i);
    if (posee && posee[0] !== this.posee) { this.posee = posee[0]; const f = posee[1], y = Math.floor(e.y + 1.6) - 0.06; this.secoue(0.1 + 0.32 * f); this.pousse(0, 1, 0.5 + 1.1 * f);
      this.jet(8 + 16 * f, (i) => { const d = i & 1 ? 1 : -1, v = 1.2 + r() * 3.4 * f; this.un(1, e.x + d * (0.4 + r() * 0.5), y - r() * 0.15, -0.5 - r() * 0.9, d * v, -0.1 - r() * 0.5, h(0.3), 0.9 + r() * 1.1, 0.3 + r() * 0.4, POUSSIERE); }); this.jet(9 * f, (i) => this.un(0, e.x + h(1), y - 0.1, -0.4 - r() * 0.7, h(3.4), -1 - r() * 2.6, h(0.6), 1.4 + r() * 1.4, 0.03 + r() * 0.07, ROCHES[2], 2)); }
    const vole = s > 0 && s - e.y > 1.75; /* sur place, le sol est vite balayé */ this.net = Math.max(0, Math.min(1, (this.net ?? 0) + dt * (vole && Math.abs(e.vx) < 1 && Math.abs(e.vy) < 1 ? 0.9 : -1.6))); if (vole && e.vy < 2.5 && this.net < 0.98) { const p = (1 - (s - e.y - 1.7) / 4.4) * (1 - this.net); for (let i = 0; i < 2; i++) if (k(60 * p)) { const d = r() < 0.5 ? 1 : -1; this.un(1, e.x + d * (0.2 + r() * 0.6), s - 0.12, -0.5 - r() * 1.1, d * (2.2 + r() * 3.4) * p, -0.05 - r() * 0.3, h(0.5), 0.8 + r() * 0.8, 0.26 + r() * 0.34, POUSSIERE); } if (k(12 * p)) this.un(0, e.x + h(0.8), s - 0.1, -0.6 - r() * 0.8, h(3), -0.6 - r() * 1.2, h(0.5), 1.2, 0.02 + r() * 0.035, ROCHES[2], 2); }
    const f = e.fore?.[0]; if (f && !f.bloque && k(7)) { const x = e.x + h(3.4); if (vide(x, e.y)) for (let y = Math.floor(e.y) - 1; y > e.y - 8; y--) if (!vide(x, y)) { const n = 1 + Math.floor(r() * 2.4); for (let i = 0; i < n; i++) this.un(0, x + h(0.12), y + 1.04, -0.4 - r() * 1.1, h(0.2), r() * 0.6, 0, 1.6 + r(), 0.018 + r() * r() * 0.06, ROCHES[2], 2); this.un(1, x, y + 1.15, -0.5 - r(), 0, 0.55, 0, 1.3 + r() * 0.8, 0.14 + r() * 0.16, POUSSIERE); break; } }
    // une bête dans la lave : des flammes, une fumée noire, des braises
    for (const b of m.betes) if (b.coule && b.t < 24.5) { const g = b.g === 'beh' ? 1.9 : 1, z = b.z ?? (b.g === 'beh' ? -1.7 : -1.0 - b.s * 0.7); for (let i = 0; i < 2; i++) if (k(34 * g)) { const u = h(0.9 * g), q = 1 - Math.abs(u) / g; this.un(3, b.x + u, b.y + 0.4 - r() * 0.7 * g * q, z + 0.55 + h(0.5), -u * 0.7 + h(0.3), -1.3 - r() * 2.4 * q, h(0.2), 0.22 + r() * 0.34, 0.05 + r() * 0.085, r() < 0.5 ? [2.6, 0.85, 0.12] : [2.2, 0.42, 0.05]); } if (k(9 * g)) this.un(5, b.x + h(0.6 * g), b.y - 0.3 - r() * 0.5 * g, z + 0.2, h(0.4), -1.1 - r() * 0.8, 0, 1.6 + r() * 1.2, (0.26 + r() * 0.25) * g, [0.06, 0.055, 0.055]); if (k(7 * g)) this.un(2, b.x + h(0.8 * g), b.y, z + 0.5, h(2), -2 - r() * 3, h(1), 0.6 + r() * 0.5, 0.03, [1, 0.55, 0.16]); }
    // les gravats au sol roulent devant les jambes
    if (Math.abs(e.vx) > 0.8 && !vole) for (const p of this.P) if (p.g === 0 && p.z > -2.3 && p.y > e.y + 0.6 && p.y < e.y + 1.9) { const d = p.x - (e.x + Math.sign(e.vx) * 0.35); if (Math.abs(d) < 0.6 && Math.abs(p.vx) < Math.abs(e.vx)) { p.vx = e.vx * (0.7 + r() * 0.8) + h(0.6); p.vy = -0.5 - r() * 1.7 * Math.min(1, 0.1 / p.r); p.vz = h(1.6); p.va = h(7); } }
  }
  pas(dt, m) {
    this.choc = Math.max(0, this.choc - dt * 1.5); { const K = this.recul; for (const i of [0, 1]) { K[i + 2] += (-K[i] * 190 - K[i + 2] * 17) * dt; K[i] += K[i + 2] * dt; } } for (const o of this.ondes) o.t += dt; this.ondes = this.ondes.filter((o) => o.t * o.v < o.r + 2); for (const o of this.eclairs) o.t += dt; this.eclairs = this.eclairs.filter((o) => o.t < o.vie);
    const vide = (x, y) => { const X = Math.floor(x); return y < SOL ? X >= PUITS[0] && X <= PUITS[1] : m.type(X, Math.floor(y)) === VIDE; };
    for (const p of this.P) {
      p.t += dt; const g = p.g;
      if (g === 0) { p.vy += 15 * dt; const nx = p.x + p.vx * dt, ny = p.y + p.vy * dt; if (vide(nx, p.y)) p.x = nx; else p.vx *= -0.4; if (vide(p.x, ny + p.r)) p.y = ny; else { if (Math.abs(p.vy) > 1.2) p.vy *= -0.32; else { p.vy = 0; p.va = 0; } p.vx *= 0.72; p.vz *= 0.7; p.va *= 0.7; } p.a += p.va * dt; const fz = p.z < -2 ? -6.2 : -2.2; p.z = Math.max(fz, Math.min(p.z < -2 ? -0.62 : -0.62, p.z + p.vz * dt)); }
      else if (g === 2) { p.vy += 9 * dt; p.x += p.vx * dt; p.y += p.vy * dt; p.z = Math.max(p.z < -2 ? -6.4 : -1.6, p.z + p.vz * dt); if (!vide(p.x, p.y) && p.t > 0.05) { p.vy *= -0.4; p.vx *= 0.6; p.y -= 0.03; } }
      else { const f = Math.exp(-dt * (g === 3 ? 1.8 : g === 5 ? 0.6 : 1.4)); p.vx *= f; p.vy *= f; if (g === 1) p.vy += 0.12 * dt; const nx = p.x + p.vx * dt, ny = p.y + p.vy * dt; if (vide(nx, p.y)) p.x = nx; if (vide(p.x, ny)) p.y = ny; p.a += p.va * 0.04 * dt; }
    }
    this.P = this.P.filter((p) => p.t < p.vie);
  }
}
