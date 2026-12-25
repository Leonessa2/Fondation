// La forge : sculpte les pièces des scènes en vrais maillages. Toutes les arêtes sont chanfreinées ; le chanfrein porte une
// valeur d'usure (la peinture s'y écaille). Chaque sommet garde sa position dans le repère de sa pièce : une pièce qui bouge
// emporte donc sa matière avec elle (règle de Preda, D1216).

export const v3 = {
  add: (a, b) => [a[0] + b[0], a[1] + b[1], a[2] + b[2]],
  sub: (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]],
  mul: (a, k) => [a[0] * k, a[1] * k, a[2] * k],
  dot: (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2],
  cross: (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]],
  len: (a) => Math.hypot(a[0], a[1], a[2]),
  nrm: (a) => { const l = Math.hypot(a[0], a[1], a[2]) || 1; return [a[0] / l, a[1] / l, a[2] / l]; },
  mix: (a, b, u) => [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u, a[2] + (b[2] - a[2]) * u],
};

// Matrices 3 × 4 rangées par colonnes : [X, Y, Z, O], douze nombres.
export const ID = [1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0];
export const mat = {
  mul(a, b) {
    const r = new Array(12);
    for (let c = 0; c < 4; c++) for (let l = 0; l < 3; l++) r[c * 3 + l] = a[l] * b[c * 3] + a[3 + l] * b[c * 3 + 1] + a[6 + l] * b[c * 3 + 2] + (c === 3 ? a[9 + l] : 0);
    return r;
  },
  pos: (x, y, z) => [1, 0, 0, 0, 1, 0, 0, 0, 1, x, y, z],
  ech: (x, y, z) => [x, 0, 0, 0, y, 0, 0, 0, z, 0, 0, 0],
  rx: (a) => { const c = Math.cos(a), s = Math.sin(a); return [1, 0, 0, 0, c, s, 0, -s, c, 0, 0, 0]; },
  ry: (a) => { const c = Math.cos(a), s = Math.sin(a); return [c, 0, -s, 0, 1, 0, s, 0, c, 0, 0, 0]; },
  rz: (a) => { const c = Math.cos(a), s = Math.sin(a); return [c, s, 0, -s, c, 0, 0, 0, 1, 0, 0, 0]; },
  base: (X, Y, Z, O) => [...X, ...Y, ...Z, ...O],
  pt: (m, p) => [m[0] * p[0] + m[3] * p[1] + m[6] * p[2] + m[9], m[1] * p[0] + m[4] * p[1] + m[7] * p[2] + m[10], m[2] * p[0] + m[5] * p[1] + m[8] * p[2] + m[11]],
  dir: (m, p) => [m[0] * p[0] + m[3] * p[1] + m[6] * p[2], m[1] * p[0] + m[4] * p[1] + m[7] * p[2], m[2] * p[0] + m[5] * p[1] + m[8] * p[2]],
};

/** Pose une pièce : [x, y, z], angles éventuels [rx, ry, rz] (ry d'abord, puis rx, puis rz dans le repère tourné). */
export function pose(o, r) {
  let m = mat.pos(o[0], o[1], o[2]);
  if (r) { if (r[1]) m = mat.mul(m, mat.ry(r[1])); if (r[0]) m = mat.mul(m, mat.rx(r[0])); if (r[2]) m = mat.mul(m, mat.rz(r[2])); }
  return m;
}

const AXES = { x: [0, 0, 1, 1, 0, 0, 0, 1, 0, 0, 0, 0], y: ID, z: [1, 0, 0, 0, 0, 1, 0, -1, 0, 0, 0, 0] };

/** Pièces mobiles au plus dans une scène (la pièce 0 est le décor). */
export const PIECES = 1024;

export class Forge {
  constructor() {
    this.cap = 1 << 15; this.nv = 0;
    this.f = new Float32Array(this.cap * 3); this.no = new Int8Array(this.cap * 4); this.a = new Uint16Array(this.cap * 4);
    this.ind = new Uint32Array(1 << 16); this.ni = 0;
    this.m = ID; this.pile = []; this.matiere = 2; this.piece = 0; this.us = 1;
  }
  sommet(p, n, e) {
    if (this.nv === this.cap) { this.cap *= 2; const g = (T, o, k) => { const t = new T(this.cap * k); t.set(o); return t; }; this.f = g(Float32Array, this.f, 3); this.no = g(Int8Array, this.no, 4); this.a = g(Uint16Array, this.a, 4); }
    const i = this.nv++, q = mat.pt(this.m, p), d = v3.nrm(mat.dir(this.m, n));
    this.f[i * 3] = q[0]; this.f[i * 3 + 1] = q[1]; this.f[i * 3 + 2] = q[2];
    for (let k = 0; k < 3; k++) this.no[i * 4 + k] = Math.round(d[k] * 127);
    this.a[i * 4] = this.piece; this.a[i * 4 + 1] = this.matiere; this.a[i * 4 + 2] = Math.round(Math.max(0, Math.min(1, (e || 0) * this.us)) * 255); this.a[i * 4 + 3] = this.zone || 0;
    return i;
  }
  tri(a, b, c) {
    if (this.ni + 3 > this.ind.length) { const t = new Uint32Array(this.ind.length * 2); t.set(this.ind); this.ind = t; }
    // sens corrigé si le repère est un miroir
    const m = this.m, det = m[0] * (m[4] * m[8] - m[5] * m[7]) - m[3] * (m[1] * m[8] - m[2] * m[7]) + m[6] * (m[1] * m[5] - m[2] * m[4]);
    this.ind[this.ni++] = a; if (det > 0) { this.ind[this.ni++] = b; this.ind[this.ni++] = c; } else { this.ind[this.ni++] = c; this.ind[this.ni++] = b; }
  }
  quad(a, b, c, d) { this.tri(a, b, c); this.tri(a, c, d); }
  /** Matière en cours. */
  en(m) { this.matiere = m; return this; }
  /** Pièce mobile en cours (0 : le décor fixe). */
  sur(p) { this.piece = p; this.zone = 0; return this; }
  /** Marque de fabrique (1 à 255) : deux pièces de même marque portent exactement la même usure. */
  marque(z) { this.zone = z; return this; }
  /** Sculpte dans un repère posé. */
  dans(o, r, fn) { if (typeof r === 'function') { fn = r; r = null; } this.pile.push(this.m); this.m = mat.mul(this.m, Array.isArray(o) && o.length === 12 ? o : pose(o, r)); fn(this); this.m = this.pile.pop(); return this; }
  miroir(axe, fn) { fn(this); const k = { x: 0, y: 1, z: 2 }[axe], e = [1, 1, 1]; e[k] = -1; this.dans(mat.ech(...e), fn); return this; }

  /** Pavé chanfreiné : centre, demi-dimensions, chanfrein. `pince` : [x, z], rétrécit le dessus. */
  boite(c, h, r = 0.02, pince) {
    r = Math.min(r, h[0] * 0.95, h[1] * 0.95, h[2] * 0.95);
    const w = Math.min(0.05, h[0] * 0.5, h[1] * 0.5, h[2] * 0.5);
    const T = (p) => { let x = p[0], z = p[2]; if (pince) { const u = (p[1] / h[1]) * 0.5 + 0.5; x *= 1 + (pince[0] - 1) * u; z *= 1 + (pince[1] - 1) * u; } return [c[0] + x, c[1] + p[1], c[2] + z]; };
    // normales des faces (corrigées si le pavé est pincé)
    const N = (k, s) => { const n = [0, 0, 0]; n[k] = s; if (pince && k !== 1) n[1] = (h[k] * (1 - pince[k === 0 ? 0 : 1])) / (2 * h[1]); return v3.nrm(n); };
    const coin = (k, s, u, v, iu, iv, d) => { const a = (k + 1) % 3, b = (k + 2) % 3, p = [0, 0, 0]; p[k] = s * h[k]; p[a] = iu * (h[a] - r - d); p[b] = iv * (h[b] - r - d); return p; };
    for (let k = 0; k < 3; k++) for (const s of [-1, 1]) {
      const n = N(k, s), ex = [], inn = [];
      for (const [iu, iv] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) { ex.push(this.sommet(T(coin(k, s, 0, 0, iu, iv, 0)), n, 0.85)); inn.push(this.sommet(T(coin(k, s, 0, 0, iu, iv, w)), n, 0)); }
      const q = (a, b, cc, d) => (s > 0 ? this.quad(a, b, cc, d) : this.quad(d, cc, b, a));
      q(inn[0], inn[1], inn[2], inn[3]);
      for (let i = 0; i < 4; i++) q(ex[i], ex[(i + 1) % 4], inn[(i + 1) % 4], inn[i]);
    }
    // les douze chanfreins et les huit coins
    for (let k = 0; k < 3; k++) { const a = (k + 1) % 3, b = (k + 2) % 3;
      for (const sa of [-1, 1]) for (const sb of [-1, 1]) {
        const na = N(a, sa), nb = N(b, sb), P = (sk, surA) => { const p = [0, 0, 0]; p[k] = sk * (h[k] - r); p[a] = sa * (h[a] - (surA ? 0 : r)); p[b] = sb * (h[b] - (surA ? r : 0)); return T(p); };
        const i0 = this.sommet(P(-1, true), na, 1), i1 = this.sommet(P(1, true), na, 1), i2 = this.sommet(P(1, false), nb, 1), i3 = this.sommet(P(-1, false), nb, 1);
        if (sa * sb > 0) this.quad(i3, i2, i1, i0); else this.quad(i0, i1, i2, i3);
      } }
    for (const sx of [-1, 1]) for (const sy of [-1, 1]) for (const sz of [-1, 1]) {
      const i = this.sommet(T([sx * h[0], sy * (h[1] - r), sz * (h[2] - r)]), N(0, sx), 1), j = this.sommet(T([sx * (h[0] - r), sy * h[1], sz * (h[2] - r)]), N(1, sy), 1), l = this.sommet(T([sx * (h[0] - r), sy * (h[1] - r), sz * h[2]]), N(2, sz), 1);
      if (sx * sy * sz > 0) this.tri(i, j, l); else this.tri(i, l, j);
    }
    return this;
  }

  /** Petit pavé adouci, 44 triangles : pour ce qui se compte par centaines. `pince` comme `boite`. */
  pave(c, h, r = 0.01, pince) {
    r = Math.min(r, h[0] * 0.6, h[1] * 0.6, h[2] * 0.6); const id = {};
    const S = (k, x, y, z) => { const s = [x, y, z], p = [0, 1, 2].map((i) => s[i] * (h[i] - (i === k ? 0 : r))); if (pince) { const u = (p[1] / h[1]) * 0.5 + 0.5; p[0] *= 1 + (pince[0] - 1) * u; p[2] *= 1 + (pince[1] - 1) * u; } const n = [0, 0, 0]; n[k] = s[k]; return (id[k + ',' + s] ??= this.sommet([c[0] + p[0], c[1] + p[1], c[2] + p[2]], n, 0.12)); };
    const V = (k, a, sa, b, sb, d, sd) => { const s = [0, 0, 0]; s[a] = sa; s[b] = sb; s[d] = sd; return S(k, ...s); };
    for (let k = 0; k < 3; k++) { const a = (k + 1) % 3, b = (k + 2) % 3;
      for (const s of [-1, 1]) { const q = [[-1, -1], [1, -1], [1, 1], [-1, 1]].map(([u, v]) => V(k, k, s, a, u, b, v)); s > 0 ? this.quad(q[0], q[1], q[2], q[3]) : this.quad(q[3], q[2], q[1], q[0]); }
      for (const sa of [-1, 1]) for (const sb of [-1, 1]) { const i0 = V(a, a, sa, b, sb, k, -1), i1 = V(a, a, sa, b, sb, k, 1), i2 = V(b, a, sa, b, sb, k, 1), i3 = V(b, a, sa, b, sb, k, -1); sa * sb > 0 ? this.quad(i3, i2, i1, i0) : this.quad(i0, i1, i2, i3); } }
    for (const x of [-1, 1]) for (const y of [-1, 1]) for (const z of [-1, 1]) { const i = S(0, x, y, z), j = S(1, x, y, z), l = S(2, x, y, z); x * y * z > 0 ? this.tri(i, j, l) : this.tri(i, l, j); }
    return this;
  }

  /** Pièce tournée : profil [[rayon, y]…] du bas vers le haut, chanfrein sur les angles vifs. */
  tour(c, profil, { axe = 'y', seg = 32, ch = 0.012, de = 0, a = 2 * Math.PI } = {}) {
    // chanfreine les angles vifs
    const pts = [], pr = profil;
    for (let i = 0; i < pr.length; i++) {
      const p = pr[i], a0 = pr[i - 1], b0 = pr[i + 1];
      if (!a0 || !b0) { pts.push([p[0], p[1], 0]); continue; }
      const u = [a0[0] - p[0], a0[1] - p[1]], v = [b0[0] - p[0], b0[1] - p[1]], lu = Math.hypot(...u), lv = Math.hypot(...v), cs = (u[0] * v[0] + u[1] * v[1]) / (lu * lv || 1);
      if (cs < -0.82 || ch <= 0) { pts.push([p[0], p[1], 0]); continue; } // presque droit : lissé
      const k = Math.min(ch, lu * 0.45, lv * 0.45);
      pts.push([p[0] + (u[0] / lu) * k, p[1] + (u[1] / lu) * k, 1], [p[0] + (v[0] / lv) * k, p[1] + (v[1] / lv) * k, 2]);
    }
    const nseg = pts.length - 1, ns = [];
    for (let i = 0; i < nseg; i++) { const d = [pts[i + 1][0] - pts[i][0], pts[i + 1][1] - pts[i][1]], l = Math.hypot(...d) || 1; ns.push([d[1] / l, -d[0] / l]); }
    this.dans(mat.mul(mat.pos(...c), AXES[axe]), () => {
      for (let i = 0; i < nseg; i++) {
        const A = pts[i], B = pts[i + 1]; if (Math.hypot(A[0] - B[0], A[1] - B[1]) < 1e-6) continue;
        const bis = A[2] === 1 && B[2] === 2;
        // normale à chaque bout : celle du voisin plat pour un chanfrein, la moyenne pour une courbe douce
        const moy = (i0, i1) => { const x = ns[i0], y = ns[i1]; if (!x || !y) return x || y; const s = [x[0] + y[0], x[1] + y[1]], l = Math.hypot(...s) || 1; return [s[0] / l, s[1] / l]; };
        const nA = bis ? ns[i - 1] || ns[i] : A[2] === 0 && i > 0 ? moy(i - 1, i) : ns[i], nB = bis ? ns[i + 1] || ns[i] : B[2] === 0 && i < nseg - 1 ? moy(i, i + 1) : ns[i];
        let pa = -1, pb = -1;
        for (let s = 0; s <= seg; s++) {
          const an = de + (a * s) / seg, cx = Math.cos(an), sz = Math.sin(an), e = bis ? 1 : 0;
          const ia = this.sommet([A[0] * cx, A[1], A[0] * sz], [nA[0] * cx, nA[1], nA[0] * sz], e), ib = this.sommet([B[0] * cx, B[1], B[0] * sz], [nB[0] * cx, nB[1], nB[0] * sz], e);
          if (s) { if (B[0] > 1e-6 || A[0] > 1e-6) this.quad(pa, pb, ib, ia); }
          pa = ia; pb = ib;
        }
      }
    });
    return this;
  }
  /** Cylindre plein chanfreiné : centre, rayon, demi-longueur. */
  cyl(c, r, h, o = {}) { const r2 = o.r2 ?? r; return this.tour(c, [[0, -h], [r, -h], [r2, h], [0, h]], { ch: Math.min(0.015, h * 0.6, r * 0.3), seg: r > 0.3 ? 48 : r > 0.12 ? 32 : r > 0.05 ? 20 : 12, ...o }); }
  /** Bague (tube épais) : rayon extérieur, rayon intérieur, demi-longueur. */
  bague(c, r, ri, h, o = {}) { return this.tour(c, [[ri, h], [ri, -h], [r, -h], [r, h], [ri, h]], { ch: 0.01, seg: r > 0.3 ? 48 : 32, ...o }); }
  /** Tore : grand rayon, petit rayon. */
  tore(c, R, r, o = {}) { const n = o.n || 10, p = []; for (let i = 0; i <= n; i++) { const a = -Math.PI + (i / n) * 2 * Math.PI; p.push([R + r * Math.cos(a), r * Math.sin(a)]); } return this.tour(c, p, { ch: 0, seg: 48, ...o }); }

  /** Profil plat extrudé : contour [[x, y]…] dans le sens direct, épaisseur de -h à +h selon z, arêtes chanfreinées. */
  profil(poly, h, r = 0.02, { lisse = 0.75 } = {}) {
    const n = poly.length; let aire = 0; for (let i = 0; i < n; i++) { const a = poly[i], b = poly[(i + 1) % n]; aire += a[0] * b[1] - b[0] * a[1]; }
    if (aire < 0) poly = poly.slice().reverse();
    const cote = poly.map((p, i) => { const q = poly[(i + 1) % n], d = [q[0] - p[0], q[1] - p[1]], l = Math.hypot(...d) || 1; return [d[1] / l, -d[0] / l]; });
    const rentre = (k) => poly.map((p, i) => { const a = cote[(i + n - 1) % n], b = cote[i], s = 1 + a[0] * b[0] + a[1] * b[1], q = Math.max(s, 0.35); return [p[0] - ((a[0] + b[0]) / q) * k, p[1] - ((a[1] + b[1]) / q) * k]; });
    let tour = 0; for (let i = 0; i < n; i++) tour += Math.hypot(poly[i][0] - poly[(i + 1) % n][0], poly[i][1] - poly[(i + 1) % n][1]);
    const mince = Math.abs(aire) / tour; r = Math.min(r, mince * 0.25); // une bande étroite garde un dessus plat
    const P1 = rentre(r), P2 = rentre(Math.min(r + 0.035, mince * 0.42)), tris = trianguler(P2);
    for (const s of [-1, 1]) {
      const N = [0, 0, s], ext = P1.map((p) => this.sommet([p[0], p[1], s * h], N, 0.85)), inn = P2.map((p) => this.sommet([p[0], p[1], s * h], N, 0));
      for (const [a, b, c] of tris) s > 0 ? this.tri(inn[a], inn[b], inn[c]) : this.tri(inn[c], inn[b], inn[a]);
      for (let i = 0; i < n; i++) { const j = (i + 1) % n; s > 0 ? this.quad(ext[i], ext[j], inn[j], inn[i]) : this.quad(inn[i], inn[j], ext[j], ext[i]); }
    }
    for (let i = 0; i < n; i++) {
      const j = (i + 1) % n, c = cote[i], av = cote[(i + n - 1) % n], ap = cote[j], dx = (a, b) => (a[0] * b[0] + a[1] * b[1] > lisse ? v3.nrm([a[0] + b[0], a[1] + b[1], 0]) : [b[0], b[1], 0]);
      const n0 = dx(av, c), n1 = dx(ap, c), hz = h - r;
      const a0 = this.sommet([...poly[i], -hz], n0, 0.35), a1 = this.sommet([...poly[j], -hz], n1, 0.35), b1 = this.sommet([...poly[j], hz], n1, 0.35), b0 = this.sommet([...poly[i], hz], n0, 0.35);
      this.quad(a0, a1, b1, b0);
      for (const s of [-1, 1]) {
        const e0 = this.sommet([...poly[i], s * hz], n0, 1), e1 = this.sommet([...poly[j], s * hz], n1, 1), f1 = this.sommet([...P1[j], s * h], [0, 0, s], 1), f0 = this.sommet([...P1[i], s * h], [0, 0, s], 1);
        s > 0 ? this.quad(e0, e1, f1, f0) : this.quad(f0, f1, e1, e0);
      }
    }
    return this;
  }

  /** Tuyau rigide : suite de points, rayon, coudes arrondis. */
  tuyau(pts, r, { coude = r * 2.2, seg = r > 0.05 ? 14 : 8, bouts = true } = {}) {
    const ch = [pts[0]];
    for (let i = 1; i < pts.length - 1; i++) {
      const u = v3.sub(pts[i - 1], pts[i]), v = v3.sub(pts[i + 1], pts[i]), k = Math.min(coude, v3.len(u) * 0.48, v3.len(v) * 0.48), A = v3.add(pts[i], v3.mul(v3.nrm(u), k)), B = v3.add(pts[i], v3.mul(v3.nrm(v), k));
      for (let s = 0; s <= 6; s++) { const t = s / 6; ch.push(v3.add(v3.add(v3.mul(A, (1 - t) ** 2), v3.mul(pts[i], 2 * t * (1 - t))), v3.mul(B, t * t))); }
    }
    ch.push(pts[pts.length - 1]);
    let t0 = v3.nrm(v3.sub(ch[1], ch[0])), nx = v3.nrm(v3.cross(Math.abs(t0[1]) > 0.9 ? [1, 0, 0] : [0, 1, 0], t0)), prec = null;
    for (let i = 0; i < ch.length; i++) {
      const t = v3.nrm(v3.sub(ch[Math.min(i + 1, ch.length - 1)], ch[Math.max(i - 1, 0)])); nx = v3.nrm(v3.sub(nx, v3.mul(t, v3.dot(nx, t)))); const ny = v3.cross(t, nx), an = [];
      for (let s = 0; s <= seg; s++) { const a = (s / seg) * 2 * Math.PI, d = v3.add(v3.mul(nx, Math.cos(a)), v3.mul(ny, Math.sin(a))); an.push(this.sommet(v3.add(ch[i], v3.mul(d, r)), d, 0)); }
      if (prec) for (let s = 0; s < seg; s++) this.quad(prec[s], prec[s + 1], an[s + 1], an[s]);
      if (bouts && (i === 0 || i === ch.length - 1)) { const s0 = i ? 1 : -1, N = v3.mul(t, s0), cc = this.sommet(ch[i], N, 0), bd = []; for (let s = 0; s <= seg; s++) { const a = (s / seg) * 2 * Math.PI, d = v3.add(v3.mul(nx, Math.cos(a)), v3.mul(ny, Math.sin(a))); bd.push(this.sommet(v3.add(ch[i], v3.mul(d, r)), N, 0)); } for (let s = 0; s < seg; s++) i ? this.tri(cc, bd[s], bd[s + 1]) : this.tri(cc, bd[s + 1], bd[s]); }
      prec = an;
    }
    return this;
  }
  /** Tête de vis à six pans avec sa rondelle, le long de l'axe donné. */
  vis(c, r = 0.03, axe = 'y', s = 1) {
    const d = { x: [s, 0, 0], y: [0, s, 0], z: [0, 0, s] }[axe], e = this.matiere;
    this.cyl(v3.add(c, v3.mul(d, r * 0.12)), r * 1.45, r * 0.14, { axe, seg: 12, ch: 0.003 });
    this.cyl(v3.add(c, v3.mul(d, r * 0.55)), r, r * 0.42, { axe, seg: 6, ch: r * 0.18 }); this.matiere = e; return this;
  }
  /** Couronne de vis dans le plan perpendiculaire à l'axe. */
  couronne(c, R, n, r, axe = 'y', s = 1, de = 0) {
    for (let i = 0; i < n; i++) { const a = de + (i / n) * 2 * Math.PI, u = Math.cos(a) * R, w = Math.sin(a) * R; this.vis(v3.add(c, axe === 'y' ? [u, 0, w] : axe === 'x' ? [0, u, w] : [u, w, 0]), r, axe, s); }
    return this;
  }
  /** Plaque lumineuse ou simple rectangle plat, sans chanfrein. */
  carre(c, u, v, e = 0) { const n = v3.nrm(v3.cross(u, v)), P = (a, b) => v3.add(c, v3.add(v3.mul(u, a), v3.mul(v, b))); const i = [P(-1, -1), P(1, -1), P(1, 1), P(-1, 1)].map((p) => this.sommet(p, n, e)); this.quad(...i); return this; }
  fini() { return { pos: this.f.slice(0, this.nv * 3), nor: this.no.slice(0, this.nv * 4), att: this.a.slice(0, this.nv * 4), ind: this.ind.slice(0, this.ni), nv: this.nv, ni: this.ni }; }
}

/** Oreilles coupées : suffit aux contours simples (cent points au plus). */
function trianguler(P) {
  const L = P.map((_, i) => i), T = [], cr = (a, b, c) => (P[b][0] - P[a][0]) * (P[c][1] - P[a][1]) - (P[b][1] - P[a][1]) * (P[c][0] - P[a][0]);
  let garde = 0;
  while (L.length > 3 && garde++ < 2000) {
    let coupe = false;
    for (let i = 0; i < L.length; i++) {
      const a = L[(i + L.length - 1) % L.length], b = L[i], c = L[(i + 1) % L.length]; if (cr(a, b, c) <= 1e-9) continue;
      if (L.some((q) => q !== a && q !== b && q !== c && cr(a, b, q) > -1e-9 && cr(b, c, q) > -1e-9 && cr(c, a, q) > -1e-9)) continue;
      T.push([a, b, c]); L.splice(i, 1); coupe = true; break;
    }
    if (!coupe) break;
  }
  if (L.length >= 3) for (let i = 1; i < L.length - 1; i++) T.push([L[0], L[i], L[i + 1]]);
  return T;
}

/** Contour tendu entre deux cercles (bielle) : utile aux bras, aux carters. `taille` : creux au milieu (0 à 1). */
export function bielle(l, r0, r1, n = 10, taille = 1) {
  const a = Math.asin(Math.max(-1, Math.min(1, (r0 - r1) / l))), p = [];
  for (let i = 0; i <= n; i++) { const t = -Math.PI / 2 + a + ((Math.PI - 2 * a) * i) / n; p.push([l + r1 * Math.cos(t), r1 * Math.sin(t)]); }
  if (taille < 1) p.push([l * 0.72, (r1 + (r0 - r1) * 0.28) * taille], [l * 0.32, (r1 + (r0 - r1) * 0.68) * taille]);
  for (let i = 0; i <= n; i++) { const t = Math.PI / 2 - a + ((Math.PI + 2 * a) * i) / n; p.push([r0 * Math.cos(t), r0 * Math.sin(t)]); }
  if (taille < 1) p.push([l * 0.32, -(r1 + (r0 - r1) * 0.68) * taille], [l * 0.72, -(r1 + (r0 - r1) * 0.28) * taille]);
  return p;
}
/** Polygone à coins coupés : demi-largeur, demi-hauteur, coupes. */
export const octo = (w, h, c, d = c) => [[-w + c, -h], [w - c, -h], [w, -h + d], [w, h - d], [w - c, h], [-w + c, h], [-w, h - d], [-w, -h + d]];
