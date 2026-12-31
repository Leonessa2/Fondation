// Les Robx du chantier, tels qu'on les voit. À plusieurs sur une même tuile, ils ouvrent la tranchée d'un bout à l'autre : le marteau attaque le front de taille, la pince prend le bloc tombé, le Robx pivote et le jette sur le tas, au bord. Les autres restent au dépôt.
import { ANNEAU, BASE, DIR, DOUVES, MUR, P as PAS, ROUTE, cel, mil, milieu, voisine } from './terrain.js';
import { EQUIPE, ROBX, TUILE_J } from './chantier.js'; import { BUNKER, brasK, chantiersK } from './troupes.js'; import { COURSE, TRACE } from './fouille.js';
export const TAILLE = .52; const tour = (d) => d - Math.round(d / 6.28319) * 6.28319, borne = (v, a, b) => Math.max(a, Math.min(b, v)), lis = (a, b, v) => { const t = borne((v - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); }, bague = (c) => ANNEAU[c] <= 2, H = PAS / 2, G = 7;
/** Les tuiles que les Robx creusent aujourd'hui, dans l'ordre prévu : on se met à plusieurs sur la première, puis sur la suivante. [tuile, ce qui en est déjà fait, combien de Robx]. */
export function duJour(T, C) { const L = []; let n = C.robx; C.prevu.forEach((p, j) => T.couvre(p.L, p.c).forEach(([c], i) => { const f = j ? 0 : borne(C.fait - i, 0, 1); if (f < 1 && n > 0) { const k = Math.min(EQUIPE, n); n -= k; L.push([c, f, k]); } })); return L; }
/** Dans combien de jours chaque tuile prévue sera creusée. */
export function dates(T, C) { const M = new Map(); let n = -C.fait; for (const p of C.prevu) { n += p.L.length; for (const [c] of T.couvre(p.L, p.c)) M.set(c, C.robx ? Math.max(1, Math.ceil(n / (C.robx * TUILE_J) - 1e-6)) : 0); } return M; }
/** Le chemin d'un point à une tuile, par les tranchées et l'anneau ; tout droit si rien n'y mène. */
function chemin(Q, x, z, c, fin) {
  let a = cel(x, z); if (a < 0 || (!bague(a) && !Q.d[a]?.m)) return [fin]; if (ANNEAU[a] < 2) { let m = 1e9; for (const d of DOUVES) { const [X, Z] = mil(d), l = Math.hypot(X - x, Z - z); if (l < m) { m = l; a = d; } } }
  let but = c; if (ANNEAU[c] < 2) { let m = 1e9; for (const d of DOUVES) { const [X, Z] = mil(d), l = Math.hypot(X - fin[0], Z - fin[1]); if (l < m) { m = l; but = d; } } } const de = new Map([[a, -1]]), F = [a], ouvre = (q, k) => bague(q) || (Q.d[q]?.m >> k) & 1;
  for (let i = 0; i < F.length && !de.has(but); i++) for (let k = 0; k < 6; k++) { const q = F[i], v = voisine(q, k); if (v < 0 || de.has(v) || ANNEAU[v] < 2) continue; if (v !== but || Q.d[but]?.m || bague(but)) { if (!bague(v) && (!Q.d[v]?.m || Q.d[v].f === 'barricade')) continue; if (!ouvre(q, k) || !ouvre(v, (k + 3) % 6)) continue; } de.set(v, q); F.push(v); }
  if (!de.has(but)) return [fin]; const L = [fin]; for (let q = but; q >= 0; q = de.get(q)) { const p = de.get(q); if (p < 0) break; const A = mil(q), B = mil(p); L.push([(A[0] + B[0]) / 2, (A[1] + B[1]) / 2]); if (bague(p) || !Q.d[p]?.m) L.push(B); else { const o = milieu(Q.d[p].m, Q.d[p].e); L.push([B[0] + o.u, B[1] + o.v]); } } return L.reverse();
}

/* ---- de petites matrices, trois lignes de quatre */
const fois = (A, B) => { const R = Array(12); for (let i = 0; i < 3; i++) for (let j = 0; j < 4; j++) R[i * 4 + j] = A[i * 4] * B[j] + A[i * 4 + 1] * B[4 + j] + A[i * 4 + 2] * B[8 + j] + (j === 3 ? A[i * 4 + 3] : 0); return R; }, pt = (M, p) => [0, 1, 2].map((i) => M[i * 4] * p[0] + M[i * 4 + 1] * p[1] + M[i * 4 + 2] * p[2] + M[i * 4 + 3]);
const plus = (a, b, k = 1) => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k], moins = (a, b) => plus(a, b, -1), mel = (a, b, t) => plus(a, moins(b, a), t), lon = (a) => Math.hypot(a[0], a[1], a[2]), uni = (a) => { const l = lon(a) || 1; return [a[0] / l, a[1] / l, a[2] / l]; }, sc = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2], vec = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
/** La matrice qui couche une pièce de A vers B. */
const os = (A, B) => { const X = uni(moins(B, A)); let Z = vec(X, [0, 1, .001]); if (lon(Z) < .03) Z = vec(X, [.6, .2, .77]); Z = uni(Z); const Y = vec(Z, X); return [X[0], Y[0], Z[0], A[0], X[1], Y[1], Z[1], A[1], X[2], Y[2], Z[2], A[2]]; };
/** Le coude d'un bras de deux os, du côté de pole. */
const coude = (S, B, a, b, pole) => { const v = moins(B, S), l = lon(v) || 1e-4, D = borne(l, Math.abs(a - b) + 1e-3, a + b - 1e-3), e = plus([0, 0, 0], v, 1 / l), c = (a * a + D * D - b * b) / (2 * a * D), s = Math.sqrt(Math.max(0, 1 - c * c)), p = uni(plus(pole, e, -sc(pole, e))); return plus(plus(S, e, a * c), p, a * s); };
const LONG = .40, AVANT = .36, OUTIL = .74, SH = [.02, .97, -.47], SP = [.02, .97, .47], REPOS = [.86, .80, -.50], VIDE = [.64, .66, .38], TENU = [.84, 1.02, .36];

/** Le fil d'une tranchée depuis le côté e : à la distance r de son entrée, où l'on est et vers où l'on va. */
const FILS = new Map(); function fil(m, e) {
  const k = m * 6 + e; let F = FILS.get(k); if (F) return F; let b = (m >> ((e + 3) % 6)) & 1 ? (e + 3) % 6 : -1; for (let i = 0; i < 6 && b < 0; i++) if (i !== e && (m >> i) & 1) b = i; if (b < 0) b = (e + 3) % 6; const A = DIR[e], B = DIR[b], L = []; F = [];
  if (b === (e + 3) % 6) for (let i = 0; i <= 24; i++) L.push([A[0] * H * (1 - i / 12), A[1] * H * (1 - i / 12)]); else { const q = H / (1 + A[0] * B[0] + A[1] * B[1]), X = (A[0] + B[0]) * q, Z = (A[1] + B[1]) * q, R = Math.hypot(X - A[0] * H, Z - A[1] * H), t0 = Math.atan2(A[1] * H - Z, A[0] * H - X), d = tour(Math.atan2(B[1] * H - Z, B[0] * H - X) - t0); for (let i = 0; i <= 24; i++) { const t = t0 + d * i / 24; L.push([X + Math.cos(t) * R, Z + Math.sin(t) * R]); } }
  L.forEach(([x, z], i) => { const [x1, z1] = L[Math.min(24, i + 1)], [x0, z0] = L[Math.max(0, i - 1)]; F.push([Math.hypot(x - A[0] * H, z - A[1] * H), x, z, Math.atan2(-(z1 - z0), x1 - x0)]); }); F.A = A; FILS.set(k, F); return F;
}
const surFil = (F, r) => { if (r <= 0) return [F.A[0] * (H - r), F.A[1] * (H - r), Math.atan2(F.A[1], -F.A[0])]; let i = 0; while (i < 23 && F[i + 1][0] < r) i++; const [a, x, z, t] = F[i], [b, X, Z, T] = F[i + 1], u = borne((r - a) / (b - a || 1), 0, 1); return [x + (X - x) * u, z + (Z - z) * u, t + tour(T - t) * u]; };

export class Robots {
  constructor(V, J, h) {
    this.V = V; this.J = J; this.h = h; this.av = new Map(); this.L = []; this.K = []; this.vite = 0; this.touche = () => 0; this.blocs = []; this.gros = new Map(); this.posee = new Map(); this.tt = 0; V.robxMontre = (m, nu) => this.montre(m, nu);
    V.robots = Array.from({ length: ROBX }, (_, i) => { const a = Math.PI / 4 + ((i >> 1) - 2.5) * .19, r = BASE.r + .55 + (i % 2) * .72, x = BASE.x + Math.cos(a) * r, z = BASE.z + Math.sin(a) * r; return { x, z, gx: x, gz: z, ga: -a, a: -a, roue: 0, ph: i * .37, t0: 0, u: (i * .37) % 1, n: 0, tache: -1, rang: 0, route: [], v: 0, psi: 0, tg: 0, Q: [...REPOS], B: [...VIDE], ouv: .19, f: 0 }; });
  }
  /** Par quel côté on attaque la tuile c : celui qui touche ce qui est déjà creusé. */
  entree(c) { const { T, Q } = this.J, q = Q.d[c] || T.d[c]; let e = -1, m = 1e9; for (let k = 0; k < 6; k++) { const v = voisine(c, k); if (v < 0 || (q?.m && !((q.m >> k) & 1))) continue; const w = T.d[v], ici = bague(v) ? 0 : w && (!q?.m || !w.m || (w.m >> ((k + 3) % 6)) & 1) ? 1 : Q.d[v]?.m ? 60 : 500, s = ici + ANNEAU[v] * .5; if (s < m) { m = s; e = k; } } return Math.max(0, e); }
  /** Ce que l'on montre d'une tuile prévue : par où elle s'ouvre, et où en est le front ; à peine tracée tant que personne n'y est. */
  fr(c) { return this.av.has(c) && this.J.Q.d[c]?.m ? this.entree(c) + 1 : 0; }
  fond(c) { const a = this.av.get(c); if (a === undefined) return TRACE; const p = Math.round(a * 40) / 40; return this.J.Q.d[c]?.m ? Math.max(.012, p) : TRACE + (.94 - TRACE) * p; }
  /** Le bunker de la tuile c, s'il y a quelque chose à y faire. */
  chezK(c) { const b = this.J.D.bunkers?.[c]; return b?.fait && this.J.T.d[c]?.o === 'bunker' ? b : null; }
  /** Où se tient le Robx de rang i sur la tuile c quand le front en est à p, vers où il regarde, ce qu'il frappe. */
  poste(c, i = 0, n = 1, p = this.J.P[c]) {
    const q = this.J.Q.d[c] || this.J.T.d[c], [x, z] = mil(c), e = this.entree(c), l = n > 1 ? (i % 2 ? .43 : -.43) : 0; if (!q?.m) { const a = Math.atan2(DIR[e][1], DIR[e][0]) + (n > 1 ? [-.42, .42, -1.30, 1.30][i] : 0), b = this.chezK(c), r = b ? (b.n > 2 ? 2.35 : 1.78) : 1.70; return { x: x + Math.cos(a) * r, z: z + Math.sin(a) * r, a: Math.atan2(Math.sin(a), -Math.cos(a)), d: .70, y: -.16 }; }
    const F = fil(q.m, e), t = p * COURSE, r = i > 1 ? t - 1.75 : t - .60, [X, Z, a] = surFil(F, Math.min(r, 2 * H - .3)); return { x: x + X + Math.sin(a) * l, z: z + Z + Math.cos(a) * l, a, d: i > 1 ? .62 : .66, y: i > 1 ? .02 : .30 };
  }
  /** Où tombe la terre : au bord de la tuile, à l'écart de la place de tourelle. */
  bordT(c) { const q = this.J.Q.d[c] || this.J.T.d[c], [x, z] = mil(c); if (!q?.m) { const e = this.entree(c), a = Math.atan2(DIR[e][1], DIR[e][0]) + 1.25; return [x + Math.cos(a) * 1.62, z + Math.sin(a) * 1.62]; } const o = milieu(q.m, q.e), C = o.c, S = o.s, k = q.e && (q.e[0] - o.u) * -S + (q.e[1] - o.v) * C > 0 ? -1 : 1, l = ROUTE + MUR + .46; return [x + o.u - S * k * l, z + o.v + C * k * l]; }
  /** Donne à chacun sa tuile, jusqu'à quatre sur la même : celui qui y est y reste, sinon le plus proche y va. Ceux de trop rentrent. */
  affecte() {
    const J = this.J, K = J.mode === 'prepare' ? chantiersK(J.D).map((c) => [c, 0, BUNKER.bras]) : [], L_ = J.mode === 'prepare' ? duJour(J.T, { ...J.D.C, robx: Math.max(0, J.D.C.robx - brasK(J.D)) }) : [], L = [...K, ...L_], R = this.V.robots, T = new Map(L.map(([c, , n]) => [c, n])), E = new Map(L.map(([c]) => [c, []])); this.L = L_; this.K = K; for (const c of this.av.keys()) if (!T.has(c)) { this.av.delete(c); this.gros.delete(c); }
    for (const q of R) if (q.tache >= 0) { const G_ = E.get(q.tache); if (G_ && G_.length < T.get(q.tache)) G_.push(q); else { q.tache = -1; q.la = 0; q.maison = 1; } }
    for (const [c, f, n] of L) { const G_ = E.get(c), [x, z] = mil(c); if ((this.av.get(c) ?? -1) < f && f > 0) this.av.set(c, f); while (G_.length < n) { let b = null, m = 1e9; for (const q of R) { if (q.tache >= 0 || q.sort) continue; const l = Math.hypot(q.x - x, q.z - z); if (l < m) { m = l; b = q; } } if (!b) break; b.tache = c; b.la = 0; b.maison = 0; G_.push(b); } G_.forEach((q, i) => { const neuf = q.rang !== i || q.eq !== n; q.rang = i; q.eq = n; if (!q.la || neuf) this.envoie(q, c); }); } for (const q of R) if (q.maison && !q.sort) { q.maison = 0; this.rentre(q); }
  }
  envoie(q, c) { const p = this.poste(c, q.rang, q.eq, this.av.get(c) || 0); q.cache = 0; if (q.la && Math.hypot(p.x - q.x, p.z - q.z) < 3) return; q.la = 0; q.route = chemin(this.J.Q, q.x, q.z, c, [p.x, p.z]); }
  rentre(q) { q.la = 0; q.f = 0; q.route = chemin(this.J.Q, q.x, q.z, cel(BASE.x, BASE.z), [q.gx, q.gz]); }
  /** Tous au dépôt : l'attaque arrive. */
  abri() { for (const q of this.V.robots) { if (q.tache >= 0 || q.sort) { q.tache = -1; if (q.sort?.pris) q.sort.fait(q); q.sort = null; this.rentre(q); } } this.L = []; this.K = []; this.blocs = []; }
  /** Un Robx libre part chercher ce qui gît en (x, z), et le rapporte. */
  cherche(L, prend, fait) { const [x, z] = L.at(-1), q = this.V.robots.filter((r) => r.tache < 0 && !r.sort).sort((a, b) => Math.hypot(a.x - L[0][0], a.z - L[0][1]) - Math.hypot(b.x - L[0][0], b.z - L[0][1]))[0]; if (!q) return null; const [X, Z] = L.at(-2), l = Math.hypot(X - x, Z - z), A = [x + (X - x) / l * 1.25, z + (Z - z) / l * 1.25]; q.sort = { x, z, n: 0, prend, fait, retour: [A, ...L.slice(0, -1).reverse()] }; q.cache = 0; q.route = [...L.slice(0, -1), A]; return q; }
  pas(dt) {
    const V = this.V, E = V.e, r = V.r; this.vite = Math.max(0, this.vite - dt); const vite = this.vite ? 2.6 : 1; this.tt += dt;
    for (const q of V.robots) {
      q.f = Math.max(0, q.f - dt * 6); const y = this.h(q.x, q.z); q.y = q.y === undefined || Math.abs(y - q.y) > 1.4 ? y : q.y + (y - q.y) * Math.min(1, dt * 9); { const c = Math.cos(q.a) * .26, s = -Math.sin(q.a) * .26, g = Math.atan2(this.h(q.x + c, q.z + s) - this.h(q.x - c, q.z - s), .52); q.tg += (borne(g, -.42, .42) - q.tg) * Math.min(1, dt * 7); }
      if (q.route.length) {
        const [X, Z] = q.route[0], x = X - q.x, z = Z - q.z, l = Math.hypot(x, z), fin = q.route.length === 1; if (l < (fin ? .07 : .55)) { q.route.shift(); if (!q.route.length) { q.t0 = 0; if (q.tache >= 0) { q.la = 1; q.u = (q.ph * 1.7) % .3; } if (q.sort) q.sort.n++; } continue; }
        const w = tour(Math.atan2(-z, x) - q.a); q.a += borne(w, -6 * dt, 6 * dt); const v = Math.min(3.4 * vite, fin ? l * 3 + .35 : 9) * Math.max(0, Math.cos(w)) ** 2; q.v += (v - q.v) * Math.min(1, dt * 6); let nx = q.x + Math.cos(q.a) * q.v * dt, nz = q.z - Math.sin(q.a) * q.v * dt; const d = Math.hypot(nx - BASE.x, nz - BASE.z), m = BASE.r + .45; if (d < m) { const s = Math.atan2(nz - BASE.z, nx - BASE.x) + Math.sign(x * -(nz - BASE.z) + z * (nx - BASE.x) || 1) * .02; nx = BASE.x + Math.cos(s) * m; nz = BASE.z + Math.sin(s) * m; }
        q.x = nx; q.z = nz; this.roule(q, q.v * dt); this.bras(q, REPOS, VIDE, dt); q.psi += -q.psi * Math.min(1, dt * 5); q.tient = 0; if (r() < dt * 7 * Math.min(1, q.v)) E.poussiere([q.x - Math.cos(q.a) * .3, y, q.z + Math.sin(q.a) * .3], .16, .34); continue;
      }
      q.v = 0; if (q.sort) { const s = q.sort; q.t0 += dt; if (s.n === 1) { const w = tour(Math.atan2(-(s.z - q.z), s.x - q.x) - q.a); q.a += borne(w, -4 * dt, 4 * dt); this.bras(q, [1.15, .45 + .05 * Math.sin(q.t0 * 40), -.25], [1.2, .40 + .2 * Math.sin(q.t0 * 3), .25], dt); q.f = .6; if (r() < dt * 16) E.etincelles([s.x, this.h(s.x, s.z) + .3, s.z], 2, 1.4); if (q.t0 > 3.2) { s.pris = 1; s.prend?.(q); q.route = s.retour; } } else if (s.n > 1) { q.sort = null; s.fait(q); this.rentre(q); } continue; }
      if (q.tache >= 0 && q.la && this.chezK(q.tache)) { this.batit(q, q.tache, dt, vite); continue; }
      if (q.tache >= 0 && q.la) { this.creuse(q, q.tache, dt, vite); continue; }
      const w = tour(q.ga - q.a); q.a += borne(w, -2 * dt, 2 * dt); q.psi += -q.psi * Math.min(1, dt * 5); this.bras(q, REPOS, VIDE, dt); q.tient = 0;
    }
    this.blocs = this.blocs.filter((b) => { b.t += dt; if (b.t < b.d) return true; const s = b.t - b.d; if (!b.la && b.c < 0) { b.la = 1; E.poussiere(b.q, .30, .6); E.mottes?.(b.q, .16, 5); } if (!b.la) { b.la = 1; this.gros.set(b.c, (this.gros.get(b.c) || 0) + 1); this.J.dites?.(); E.poussiere(b.q, .30, .6); E.mottes?.(b.q, .16, 5); this.verse?.(b.q[0], b.q[2]); } return s < .6; });
  }
  roule(q, d) { q.roue += d / (.15 * TAILLE); }
  bras(q, Q, B, dt, k = 9) { const u = Math.min(1, dt * k); q.Q = mel(q.Q, Q, u); q.B = mel(q.B, B, u); }
  /** Le travail d'un Robx : trois coups de marteau dans le front, le bloc tombe, la pince le prend, le Robx pivote et le jette sur le tas. */
  creuse(q, c, dt, vite) {
    const E = this.V.e, r = this.V.r, p = this.poste(c, q.rang, q.eq), dx = p.x - q.x, dz = p.z - q.z, l = Math.hypot(dx, dz); q.a += borne(tour(p.a - q.a), -3 * dt, 3 * dt); if (l > .01) { const v = Math.min(l, dt * Math.min(5, .30 + l * 2.2) * vite); q.x += dx / l * v; q.z += dz / l * v; this.roule(q, v * Math.sign(dx * Math.cos(q.a) - dz * Math.sin(q.a) || 1)); if (l > .7) { this.bras(q, REPOS, VIDE, dt); return; } }
    const u0 = q.u; q.u += dt * vite / 6.2; if (q.u >= 1) { q.u -= 1; q.n++; } const u = q.u, L = p.d / TAILLE, y0 = p.y / TAILLE, [bx, bz] = this.bordT(c), vers = borne(tour(Math.atan2(-(bz - q.z), bx - q.x) - p.a), -1.45, 1.45), k = lis(.66, .77, u) - lis(.86, .98, u); q.psi = vers * k;
    // le marteau : trois points du front, l'un après l'autre
    const frappe = u < .48, i = Math.min(2, (u / .48 * 3) | 0), f = Math.min(1, u / .48 * 3) - 0, g = (u / .48 * 3) % 1, P_ = [[-.30, .16], [.02, .42], [-.12, -.08]].map(([a, b], j) => [L + (j === 1 ? .04 : 0), Math.max(.03, y0 + b + .1 * Math.sin(q.n * 2 + j)), a + .1 * Math.sin(q.n * 1.7 + j * 2)]), bloc = [Math.max(.98, L - .16), .13, .16]; q.vib = Math.sin(this.tt * 95 + q.ph * 9); const tape = frappe && g > .16 && g < .90;
    if (frappe) { const z = mel(P_[i], [P_[i][0] - .16, P_[i][1] + .04, P_[i][2]], g < .16 ? 1 - g / .16 : g > .9 ? (g - .9) / .1 : 0); z[0] += tape ? .05 * g + .022 * q.vib : 0; this.bras(q, z, VIDE, dt, tape ? 26 : 11); q.f = tape ? 1 : q.f; } else this.bras(q, REPOS, u < .56 ? bloc : u < .82 ? TENU : VIDE, dt, u < .56 ? 12 : u < .82 ? 9 : 7); q.ouv = u < .57 ? .25 : u < .80 ? .15 : .25;
    const M = this.base(q), T = pt(M, q.Q); if (tape) { if (r() < dt * 26) E.mottes?.(T, .10 + r() * .05, 1); if (r() < dt * 7) E.poussiere(T, .20, .5); if (r() < dt * 3) E.etincelles(T, 3, 1.1, [7, 4, 1.4], .007); const a = this.av.get(c) || 0, d0 = this.L.find((w) => w[0] === c), but = Math.min(.95, (d0?.[1] || 0) + .85 * (d0?.[2] || 1) * TUILE_J), b = Math.min(.96, a + Math.max(0, but - a) * dt * vite * .055); if (b !== a) { this.av.set(c, b); const s = Math.round(b * 40); if (s !== this.posee.get(c) && this.tt - (this.derniere ?? -9) > .16) { this.posee.set(c, s); this.derniere = this.tt; this.touche(c); E.mottes?.(T, .20, 6); E.poussiere(T, .42, .7); } } }
    // le bloc : il tombe du front, la pince le prend, le lève, le lance
    q.tient = u > .40 && u < .80 ? 1 : 0; if (q.tient) { const c_ = u < .57 ? [bloc[0], bloc[1] + Math.max(0, .42 - ((u - .40) * 6.2) ** 2 * 6), bloc[2]] : null; q.bloc = c_ ? pt(M, c_) : null; } if (u0 < .80 && u >= .80) { const a = pt(M, plus(q.B, [.22, 0, 0])), y = this.h(bx, bz) + .16, b = [bx + (r() - .5) * .34, y, bz + (r() - .5) * .34], d = .72; this.blocs.push({ p: a, q: b, v: [(b[0] - a[0]) / d, (b[1] - a[1]) / d + G * d / 2, (b[2] - a[2]) / d], t: 0, d, k: .10 + r() * .03, a: r() * 6, c, m: (r() * 3) | 0 }); }
  }
  /** Le travail sur un bunker : le bras de droite soude, celui de gauche tient ; pour l'enterrer, on prend la terre au tas et on la jette dessus. */
  batit(q, c, dt, vite) {
    const E = this.V.e, r = this.V.r, b = this.chezK(c), p = this.poste(c, q.rang, q.eq), dx = p.x - q.x, dz = p.z - q.z, l = Math.hypot(dx, dz), [x, z] = mil(c); q.a += borne(tour(p.a - q.a), -3 * dt, 3 * dt); if (l > .02) { const v = Math.min(l, dt * 1.4); q.x += dx / l * v; q.z += dz / l * v; this.roule(q, v); if (l > .5) { this.bras(q, REPOS, VIDE, dt); return; } }
    const u0 = q.u; q.u += dt * vite / 4.6; if (q.u >= 1) { q.u -= 1; q.n++; } const u = q.u, terre = b.fait === 'mieux' && b.n === 2, M = this.base(q);
    if (!terre) { const L = 1.16, y = b.n > 1 ? .92 : .62, Q = [L, y + .10 * Math.sin(u * 12.57 + q.ph * 6), -.34 + .22 * Math.sin(u * 6.28)]; q.psi += -q.psi * Math.min(1, dt * 5); this.bras(q, Q, [L - .1, b.fait === 'mieux' ? 1.32 : .70, .36], dt, 6); q.ouv = .12; q.tient = 0; q.f = .5; q.vib = Math.sin(this.tt * 95 + q.ph * 9); const T = pt(M, plus(q.Q, [.03, 0, 0])); if (u > .08 && u < .86) { if (r() < dt * 22) E.etincelles(T, 2, 1.3, [5, 4.2, 3], .007); if (r() < dt * 3) E.lumiere(T, 1.1, [1.6, 2.0, 2.6], .10); } return; }
    const cote = q.rang % 2 ? 1 : -1, k = lis(.02, .14, u) - lis(.50, .66, u); q.psi = cote * 1.9 * k; const bas = [1.0, .16, .30]; this.bras(q, REPOS, u < .40 ? bas : u < .72 ? [.80, 1.30, .34] : VIDE, dt, 8); q.ouv = u < .36 ? .25 : u < .74 ? .15 : .25; q.tient = u > .36 && u < .74 ? 1 : 0; q.bloc = null;
    if (u0 < .74 && u >= .74) { const a = pt(M, plus(q.B, [.22, 0, 0])), g = r() * 6.28, R_ = .25 + r() * .6, B_ = [x + Math.cos(g) * R_, this.h(x, z) + .86, z + Math.sin(g) * R_], d = .62; this.blocs.push({ p: a, q: B_, v: [(B_[0] - a[0]) / d, (B_[1] - a[1]) / d + G * d / 2, (B_[2] - a[2]) / d], t: 0, d, k: .09 + r() * .03, a: r() * 6, c: -1, m: (r() * 3) | 0 }); }
  }
  base(q) { const k = TAILLE, a = q.a + (q.psi || 0), c = Math.cos(a), s = Math.sin(a), g = q.tg * Math.cos(q.psi || 0) + .03 * q.f * (q.vib || 0) * .25, C = Math.cos(g), S = Math.sin(g); return [c * C * k, -c * S * k, s * k, q.x, S * k, C * k, 0, (q.y ?? this.h(q.x, q.z)) + .005, -s * C * k, s * S * k, c * k, q.z]; }
  /** Dessine les Robx, morceau par morceau, et les blocs en l'air. */
  montre(m, nu = 0) {
    const U = { uPeint: [.070, .086, .118], uCamp: [.86, .43, .030], uLueur: [.42 + nu * .5, .56 + nu * .6, .74 + nu * .8] }, met = (n, M, roue = 0) => { m.ajoute(n, n, M, [0, 0, 0, 0], [0, 0, roue, 0]).u = U; }, roc = (i, p, k, a) => { const c = Math.cos(a), s = Math.sin(a); m.ajoute('rocher' + i, 'rx' + i, [c * k, 0, s * k, p[0], 0, k, 0, p[1], -s * k, 0, c * k, p[2]], [0, 0, 0, 0], [0, 0, 0, 0]); };
    for (const q of this.V.robots) {
      if (q.cache) continue; const M = (q.M = this.base(q)), met_ = (n, A) => met(n, fois(M, A)), Q = q.Q; met('robxCorps', M, q.roue);
      const e = uni(moins(Q, SH)), Ge = plus(Q, e, -OUTIL), C = coude(SH, Ge, LONG, AVANT, [-.2, 1, .1]); met_('robxBras', os(SH, C)); met_('robxAvant', os(C, Ge)); met_('robxMarteau', os(Ge, Q));
      const w = moins(q.B, SP), l = lon(w), g = uni(w), H_ = plus(SP, g, borne(l - .10, .36, .755)), c = coude(SP, H_, LONG, AVANT, [.1, -1, .3]), k = os(H_, plus(H_, g)); met_('robxBras', os(SP, c)); met_('robxAvant', os(c, H_)); met_('robxPince', k); for (const s of [1, -1]) { const a = s * -.14, x = Math.cos(a), z = Math.sin(a); met_('robxMors', fois(k, [x, 0, z, .06, 0, 1, 0, 0, -z, 0, x, s * q.ouv * .8])); }
      if (q.tient) roc(q.rang % 3, q.bloc || pt(M, plus(H_, g, .26)), .105, q.a + q.ph * 5);
    }
    for (const b of this.blocs) { const t = Math.min(b.t, b.d); roc(b.m, b.t < b.d ? [b.p[0] + b.v[0] * t, b.p[1] + b.v[1] * t - G * t * t / 2, b.p[2] + b.v[2] * t] : plus(b.q, [0, -(b.t - b.d) * .2, 0]), b.k, b.a + t * 5); }
  }
  /** Les tas de déblais, au bord de ce que l'on creuse : ils grossissent à chaque bloc. */
  tas() { const L = []; for (const [c, f] of this.L) { const v = Math.max(f, Math.min(1, (this.gros.get(c) || 0) / 16)); if (!v) continue; const [x, z] = this.bordT(c); L.push([x, z, .26 + .42 * Math.sqrt(v), c]); } for (const [c] of this.K) { const b = this.chezK(c); if (b?.fait !== 'mieux' || b.n !== 2) continue; for (let i = 0; i < BUNKER.bras; i++) { const p = this.poste(c, i, BUNKER.bras), s = p.a + (i % 2 ? 1.9 : -1.9); L.push([p.x + Math.cos(s) * .95, p.z - Math.sin(s) * .95, .56, c + i]); } } return L; }
}
