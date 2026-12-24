// Ce que la mine a d'elle-même : les concrétions des cavernes, les éboulis, les champignons qui luisent, les os. Tout est taillé avec la roche, dans le même maillage : rien ne flotte, et ce qui perd son appui disparaît avec lui.
import { L, H, SOL, PUITS, VIDE, TITANE, ETAGES, CALE } from './regles.js';
import { plan } from './mine.js';
import { PI, mel, h1 } from './gestes.js';
const hz = (x, y, k) => h1(x * 13.7 + y * 71.3, k), CALCITE = [0.46, 0.40, 0.36], CALCITE2 = [0.36, 0.31, 0.30], OS = [0.62, 0.53, 0.40], PIED = [0.30, 0.34, 0.30], LUIT = [0.05, 0.42, 0.36];
/** Le fond de la salle est à 2,9 ; ce décor se tient au ras du fond, derrière le mécha. */
const FOND = -2.62;
export class Decor {
  constructor() { this.n = new Uint8Array(L * H); this.g = new Float32Array(L * H); this.f = new Map(); this.b = new Map(); }
  /** 1 : creusé ; 2 : caverne ; 3 : caverne d'où part une galerie. Jamais dans ce qu'on aménage. */
  lire(m) {
    const { n, g } = this; this.q = m.q; n.fill(0); g.fill(0); this.f.clear(); this.b.clear(); for (let i = SOL * L; i < L * H; i++) if (m.t[i] === VIDE) n[i] = 1;
    for (const c of m.creux) { if (c.lave) continue; const [bx, by] = c.gal ? m.bouche(c) : [0, 0]; for (let y = c.y; y < c.y + c.h; y++) for (let x = c.x; x < c.x + c.w; x++) { const i = y * L + x; if (!n[i]) continue; n[i] = c.gal ? 3 : 2; if (c.gal) { const d = Math.hypot(x + 0.5 - bx, y + 0.5 - by); if (d < 1.25) g[i] = 5.1; else if (d < 1.7) g[i] = 1.2; if (x === Math.floor(bx) && y === Math.floor(by)) this.b.set(i, [bx, by]); } } if (c.ouvert && !c.gal && c.w > 6) this.f.set((c.y + c.h - 1) * L + c.x + 3, c); }
    const ote = (i) => { n[i] = 0; }; for (let e = 0; e < ETAGES.length; e++) { let P; try { P = plan(e); } catch { continue; } if (!P?.poses) continue; if (e !== (m.chantier?.e ?? -1) && e > m.bas) continue; for (const i of [...P.puits, ...P.gauche, ...P.droite]) ote(i); } for (let y = SOL; y < H; y++) for (let x = PUITS[0]; x <= PUITS[1]; x++) if (y < m.sol() + CALE + 6) ote(y * L + x);
  }
  /** La case tient-elle un minerai ? */
  serti(x, y) { return x >= 0 && y >= 0 && x < L && y < H && this.q[y * L + x] > 0 && this.q[y * L + x] <= TITANE; }
  creuse(x, y) { return this.g[y * L + x]; }
  galerie(x, y) { return x >= 0 && y >= 0 && x < L && y < H && this.g[y * L + x] > 0; }
  /** Ce qui vit dans les cavernes ouvertes : la lueur des champignons, et l'eau qui goutte de la pointe des aiguilles. */
  vivre(R, m, X, Y) {
    const w = R.w, T = R.T, n = this.n; for (const c of m.creux) { if (!c.ouvert || c.lave || c.x > w[2] || c.x + c.w < w[0] || c.y > w[3] || c.y + c.h < w[1]) continue; for (let y = c.y; y < c.y + c.h; y++) for (let x = c.x; x < c.x + c.w; x++) { const i = y * L + x; if (n[i] < 2 || this.g[i] || (R.nuit > 0.5 && !m.visible(x + 0.5, y + 0.5))) continue; if (n[i + L] === 0 && m.t[i + L] !== VIDE && hz(x, y, 60) < 0.42) R.lampe(x + 0.2 + 0.6 * hz(x, y, 61), y + 0.7, 1.7, 0.20 + 0.04 * Math.sin(T * 0.8 + x), [0.18, 0.95, 0.80]);
      if (m.t[i - L] === VIDE || hz(x, y, 1) >= 0.5) continue; /* la goutte se forme, tombe de plus en plus vite, éclate au sol */ let s = y; while (s < H - 1 && m.t[(s + 1) * L + x] === VIDE && s - y < 6) s++; const y0 = y + 0.35 + 0.95 * hz(x, y, 3) ** 1.6 - 0.02, h = s + 1 - y0, P = 3.5 + 4 * hz(x, y, 81), t = (T + 9 * hz(x, y, 82)) % P, tc = Math.sqrt(h / 4.5), px = X(x + 0.25 + 0.5 * hz(x, y, 2)), z = FOND + 0.30 + 0.25 * hz(x, y, 4), C = [0.50, 0.66, 0.78]; if (t < tc) R.grain(1, [px, Y(y0 + 4.5 * t * t), z], 0.013, C, 0.9, 0, 0.05 + 0.9 * t * 0.10, 0, 1); else if (t < tc + 0.28) { const k = (t - tc) / 0.28; for (const d of [-1, 0.4, 1]) R.grain(0, [px + d * 0.16 * k, Y(s + 1) + 0.05 + (0.45 - 0.2 * Math.abs(d)) * k * (1 - k), z], 0.022, C, 0.7 * (1 - k)); } } }
  }
  /** Ce qui pousse dans la case (x, y). T(points, côtés, réglages) : le tube à facettes de la roche. */
  pousse(x, y, prof, sorte, T) {
    const n = this.n[y * L + x]; if (!n || prof(x, y) > 3.5) { if (this.galerie(x, y)) this.seuil(x, y, prof, T); const q = this.b.get(y * L + x); if (q) { let s = y + 1; while (s < H - 1 && prof(x, s)) s++; this.boyau(T, q[0], q[1], s, Math.floor(hz(x, y, 90) * 900)); } return; } const cav = n > 1, haut = !prof(x, y - 1), bas = !prof(x, y + 1), a = hz(x, y, 1), b = hz(x, y, 2), G = Math.floor(a * 997), t = sorte(x, y) === 0 ? null : a < 0.6 ? CALCITE : CALCITE2;
    // au plafond : une grande aiguille, une ou deux petites à côté
    if (cav && haut && a < 0.86) { const X = x + 0.25 + 0.5 * b, h = 0.35 + 0.95 * hz(x, y, 3) ** 1.6, r = 0.12 + 0.13 * h; this.pic(T, X, y - 0.16, FOND + 0.25 + 0.25 * hz(x, y, 4), r, h + 0.16, 1, t, G); for (let k = 0; k < 2; k++) if (hz(x, y, 5 + k) < 0.7) this.pic(T, X + (k ? 0.30 : -0.32) * (0.8 + 0.4 * b), y - 0.14, FOND + 0.10 + 0.45 * hz(x, y, 7 + k), r * 0.55, h * (0.30 + 0.35 * hz(x, y, 9 + k)) + 0.14, 1, t, G + 3 + k); }
    if (!bas) return;
    // au sol : la concrétion qui répond à celle du plafond, puis les pierres tombées
    if (cav && b < 0.55) { const X = x + 0.3 + 0.4 * a, h = 0.18 + 0.55 * hz(x, y, 11) ** 1.5; this.pic(T, X, y + 1.12, FOND + 0.22 + 0.2 * a, 0.13 + 0.16 * h, h + 0.14, -1, t, G + 7); if (hz(x, y, 12) < 0.6) this.pic(T, X + 0.24, y + 1.10, FOND + 0.42, 0.10, h * 0.45 + 0.10, -1, t, G + 8); }
    const g = !prof(x - 1, y), d = !prof(x + 1, y), coin = g || d; if (coin) { const s = g ? 1 : -1, X0 = g ? x : x + 1; for (let k = 0; k < (cav ? 5 : 3); k++) { const r = (0.27 - k * 0.035) * (0.8 + 0.4 * hz(x, y, 20 + k)); this.pierre(T, X0 + s * (0.16 + 0.20 * k * hz(x, y, 25 + k) + 0.08 * k), y + 1.02 - r * 0.35 - (k === 3 ? 0.20 : 0), FOND + 0.15 + 0.85 * hz(x, y, 30 + k), r, G + 20 + k); } }
    else for (let k = 0; k < (cav ? 3 : 2); k++) if (hz(x, y, 40 + k) < (cav ? 0.55 : 0.34)) this.pierre(T, x + hz(x, y, 43 + k), y + 1.05, FOND + 0.10 + 0.65 * hz(x, y, 46 + k), 0.06 + 0.12 * hz(x, y, 49 + k) ** 2, G + 30 + k);
    // quelques champignons au pied des cavernes, serrés contre le fond
    if (cav && hz(x, y, 60) < 0.42) { const X = x + 0.2 + 0.6 * hz(x, y, 61), N = 3 + Math.floor(4 * hz(x, y, 62)); for (let k = 0; k < N; k++) { const h = 0.10 + 0.26 * hz(x, y, 63 + k), u = X + (k - N / 2) * 0.11, z = FOND + 0.12 + 0.35 * hz(x, y, 70 + k), r = 0.055 + 0.17 * h, p = (hz(x, y, 77 + k) - 0.5) * 0.10; T([[u, y + 1.08, z, 0.018 + r * 0.16], [u + p, y + 1.0 - h, z, 0.012 + r * 0.12]], 4, { t: PIED, graine: G + k, fin: 0 }); T([[u + p, y + 1.0 - h + r * 0.16, z, r], [u + p, y + 1.0 - h - r * 0.10, z, r * 0.80], [u + p, y + 1.0 - h - r * 0.34, z, r * 0.30]], 6, { t: LUIT, g: 3, graine: G + k, jeu: 0.16, bas: 0.8 }); } }
    if (n === 3 && hz(x, y, 80) < 0.65) this.restes(T, x, y, G); const f = this.f.get(y * L + x); if (f) this.squelette(T, f);
  }
  /** Une concrétion : large à l'attache, en pointe, avec un renflement là où l'eau a coulé. s : 1 pend, -1 monte. */
  pic(T, x, y, z, r, h, s, t, g) { const q = (hz(g, 1, 6) - 0.5) * 0.10; T([[x, y, z, r * 1.25], [x + q * 0.2, y + s * h * 0.28, z, r * 0.74], [x + q * 0.5, y + s * h * 0.50, z, r * 0.56], [x + q * 0.8, y + s * h * 0.76, z, r * 0.27], [x + q, y + s * h, z, r * 0.05]], 5, { t, graine: g, jeu: 0.26, bas: 0.55 }); }
  /** Une pierre tombée : posée, un peu enfoncée. */
  pierre(T, x, y, z, r, g) { const e = 0.75 + 0.4 * h1(g, 2); T([[x, y + r * 0.6, z, r * 0.72, e], [x, y - r * 0.05, z, r, e], [x + r * 0.1, y - r * 0.55, z, r * 0.62, e]], 5, { graine: g, jeu: 0.46, bas: 0.60 }); }
  /** Le boyau : quatre arceaux inégaux, l'un derrière l'autre, chacun plus étroit. */
  boyau(T, bx, by, sol, g) { for (let k = 0; k < 4; k++) { const z = -3.5 - k * 1.12, w = 1.34 - k * 0.17, h = sol - (by - 1.18 + k * 0.13), P = []; for (let i = 0; i <= 7; i++) { const a = (i / 7) * PI, j = h1(g + k * 9 + i, 3) - 0.5; P.push([bx - Math.cos(a) * (w + 0.16 * j), sol + 0.15 - (h + 0.15) * Math.pow(Math.sin(a), 0.75) + 0.10 * j, z + 0.30 * (h1(g + i, k + 5) - 0.5), 0.34 + 0.16 * h1(g + i * 3, k)]); } T(P, 5, { graine: g + k * 7, jeu: 0.42, bas: 0.8, fin: 0 }); } }
  /** Au seuil d'une galerie : le sol est labouré, des pierres sont poussées sur les côtés. */
  seuil(x, y, prof, T) { if (prof(x, y + 1)) return; const p = prof(x, y) > 5; for (let k = 0; k < (p ? 3 : 4); k++) { const r = (p ? 0.10 : 0.17) * (0.7 + 0.8 * hz(x, y, 90 + k)); this.pierre(T, x + hz(x, y, 94 + k), y + 1.04 - r * 0.2, p ? -3.3 - 2.6 * hz(x, y, 98 + k) : -2.2 - 1.2 * hz(x, y, 98 + k), r, Math.floor(hz(x, y, 91) * 900) + k); } }
  /** Ce que laissent les bêtes : des côtes, un os long, éparpillés. */
  restes(T, x, y, g) { const o = { t: OS, jeu: 0.12, bas: 0.7 }; for (let k = 0; k < 3; k++) { const X = x + 0.15 + 0.3 * k, z = FOND + 0.55 + 0.35 * h1(g, k), s = h1(g, k + 4) < 0.5 ? 1 : -1, l = 0.16 + 0.12 * h1(g, k + 8); T([[X, y + 1.03, z, 0.030], [X + s * l * 0.5, y + 0.97 - l * 0.6, z + 0.03, 0.026], [X + s * l * 1.3, y + 0.94 - l * 0.7, z + 0.05, 0.020], [X + s * l * 1.9, y + 0.98 - l * 0.35, z + 0.05, 0.008]], 4, { ...o, graine: g + k }); } T([[x + 0.20, y + 1.02, FOND + 0.95, 0.052], [x + 0.26, y + 1.00, FOND + 0.95, 0.028], [x + 0.62, y + 0.99, FOND + 0.90, 0.026], [x + 0.70, y + 1.00, FOND + 0.89, 0.050]], 5, { ...o, graine: g + 9 }); }
  /** Dans les grandes cavernes, une carcasse plus vieille que la mine : l'échine à demi enterrée au pied de la paroi, les côtes dressées, le crâne posé au sol. */
  squelette(T, c) {
    const s = hz(c.x, c.y, 100) < 0.5 ? 1 : -1, X = c.x + c.w / 2 - s * 0.35, Y = c.y + c.h, o = { t: OS, jeu: 0.12, bas: 0.60 }, D = (u) => [X + s * u, Y + 0.10 - 0.20 * Math.cos((u - 0.1) * 0.95), FOND + 0.30 + 0.10 * Math.sin(u * 1.3)];
    const E = []; for (let i = 0; i <= 14; i++) { const u = -2.35 + i * 0.32, r = 0.115 * (1 - 0.16 * u * u / 4) * (u < -1.4 ? 0.70 : 1); E.push([...D(u), r * (i & 1 ? 0.70 : 1.15)]); } T(E, 6, { ...o, graine: 5 });
    // les vertèbres : une épine courte sur une sur deux
    for (let i = 1; i < 14; i += 2) { const u = -2.35 + i * 0.32, [a, b, z] = D(u); T([[a, b, z, 0.045], [a - s * 0.05, b - 0.20 - 0.05 * Math.cos(u), z - 0.02, 0.016]], 4, { ...o, graine: 40 + i }); }
    // les côtes : deux rangs, celui du fond s'appuie à la paroi, celui de devant se referme ; certaines sont cassées
    for (let i = 0; i < 6; i++) for (const d of [-1, 1]) { const u = -1.05 + i * 0.40, [a, , z] = D(u), l = 1.02 - 0.12 * Math.abs(i - 2.4), casse = d > 0 ? [0.46, 1, 0.74, 1, 0.55, 1][i] : [1, 0.8, 1, 1, 1, 0.6][i], K = []; for (let k = 0; k <= 5; k++) { const w = (k / 5) * casse * PI * 0.86; K.push([a - s * (0.05 + 0.20 * Math.sin(w * 0.6)), Y + 0.10 - l * Math.sin(w * 0.72) * 1.02, z + (d > 0 ? 0.62 : 0.24) * d * Math.sin(w) * (d > 0 ? 1 : 1.1) + d * 0.05, 0.070 * (1 - 0.62 * (k / 5))]); } T(K, 5, { ...o, graine: 11 + i * 2 + d }); }
    // le crâne : couché sur sa mâchoire, une corne en l'air
    const hx = X + s * 2.62, hy = Y - 0.20, z = FOND + 0.62; T([[hx - s * 0.34, hy + 0.02, z - 0.06, 0.15], [hx - s * 0.04, hy - 0.05, z, 0.27, 0.92], [hx + s * 0.26, hy + 0.02, z + 0.03, 0.20, 0.82], [hx + s * 0.62, hy + 0.10, z + 0.05, 0.11, 0.8]], 6, { ...o, graine: 31 }); T([[hx - s * 0.05, hy + 0.21, z + 0.04, 0.07], [hx + s * 0.28, hy + 0.22, z + 0.06, 0.06], [hx + s * 0.58, hy + 0.21, z + 0.06, 0.03]], 5, { ...o, graine: 32 });
    for (const d of [-1, 1]) T([[hx - s * 0.06, hy - 0.14, z + d * 0.17, 0.075], [hx - s * 0.30, hy - 0.40, z + d * 0.25, 0.052], [hx - s * 0.62, hy - 0.50, z + d * 0.26, d > 0 ? 0.034 : 0.012]], 5, { ...o, graine: 33 + d }); T([[hx + s * 0.14, hy - 0.09, z + 0.205, 0.075], [hx + s * 0.14, hy - 0.09, z + 0.235, 0.060]], 6, { t: [0.05, 0.04, 0.045], jeu: 0.2, bas: 0.4, graine: 35 });
  }
}
