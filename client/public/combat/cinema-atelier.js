// D1463 : l'atelier des modèles du replay de combat : volumes convexes aux arêtes abattues, cylindres, petites pièces.
// Repère : x devant, y haut, z côté. Matières : 5 blindage peint, 6 métal sombre, 7 lumière, 8 verre, 9 peinture du camp,
// 10 chenille, 11 béton sombre, 12 façade à fenêtres, 13 coque claire, 14 réacteur, 15 bronze, 16 roche.
export const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]], add = (a, b, k = 1) => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k], dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
export const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]], len = (a) => Math.hypot(a[0], a[1], a[2]), nrm = (a) => { const l = len(a) || 1; return [a[0] / l, a[1] / l, a[2] / l]; };
const moy = (L) => L.reduce((s, p) => add(s, p, 1 / L.length), [0, 0, 0]);
const aire = (L) => { let s = 0; L.forEach((p, i) => { const q = L[(i + 1) % L.length]; s += p[0] * q[1] - q[0] * p[1]; }); return s; };
export function hasard(g) {
  let s = (g * 2654435761) >>> 0 || 1;
  return () => { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; return s / 4294967296; };
}
export const T = [1, -1];
export const ngone = (n, r, a0 = 0, k = 1) => Array.from({ length: n }, (_, i) => { const a = a0 + (i / n) * Math.PI * 2; return [Math.cos(a) * r, Math.sin(a) * r * k]; });
export const cycle = (n, f) => { for (let i = 0; i < n; i++) f(i, (i / n) * Math.PI * 2); };

export class Atelier {
  constructor() { this.P = []; this.N = []; this.E = []; this.I = []; this.os = 0; this.haut = 0; this.np = 0; this.m = null; }
  /** Un bâtiment entier : il s'écroulera d'un bloc. H : sa hauteur ; g : ce qui en tombe (0 à 1). */
  part(H, f, g) { const o = this.os, h = this.haut; this.np++; this.os = g === undefined ? 1 + ((this.np * 97) % 240) : 1 + Math.round(g * 250); this.haut = H; f(this); this.os = o; this.haut = h; return this; }
  /** Place ce que dessine f : p déplacement, a lacet, i inclinaison autour de z. */
  dans(o, f) {
    const c = Math.cos(o.a || 0), s = Math.sin(o.a || 0), [x, y, z] = o.p || [0, 0, 0], i = o.i || 0, ci = Math.cos(i), si = Math.sin(i), av = this.m;
    const pt = (p) => { const X = p[0] * ci - p[1] * si, Y = p[0] * si + p[1] * ci, Z = p[2]; return [X * c + Z * s + x, Y + y, -X * s + Z * c + z]; };
    this.m = av ? (p) => av(pt(p)) : pt;
    f(this);
    this.m = av;
    return this;
  }
  som(p, n, mat, use) { this.P.push(...p); this.N.push(...n); this.E.push(mat, use, this.os, this.haut); }
  /** Une face plane (sens direct vu de dehors). use : 1 sur une arête abattue (le métal y est à nu). */
  face(L, mat, use = 0) {
    if (this.m) L = L.map(this.m);
    let n = [0, 0, 0];
    for (let i = 1; i < L.length - 1; i++) n = add(n, cross(sub(L[i], L[0]), sub(L[i + 1], L[0])));
    if (len(n) < 1e-12) return;
    n = nrm(n);
    const d = this.P.length / 3;
    L.forEach((p) => this.som(p, n, mat, use));
    for (let i = 1; i < L.length - 1; i++) this.I.push(d, d + i, d + i + 1);
  }
  /** Un volume convexe : V sommets, F faces (sens direct vu de dehors), b largeur du chanfrein. */
  solide(V, F, mat, b = 0.02, mats) {
    const ar = {}, so = V.map(() => []);
    F.forEach((f, k) => {
      const l = f.length;
      const Q = f.map((v, i) => {
        const p = V[v], a = sub(V[f[(i + l - 1) % l]], p), d = sub(V[f[(i + 1) % l]], p), la = len(a) || 1e-9, ld = len(d) || 1e-9, si = Math.max(0.35, len(cross(nrm(a), nrm(d)))), e = Math.min(b / si, la * 0.32, ld * 0.32);
        return add(add(p, a, e / la), d, e / ld);
      });
      this.face(Q, mats?.[k] ?? mat, 0);
      f.forEach((v, i) => { const w = f[(i + 1) % l]; ar[v + '_' + w] = [Q[i], Q[(i + 1) % l]]; so[v].push(Q[i]); });
    });
    if (!b) return;
    for (const k in ar) { const [v, w] = k.split('_').map(Number); if (v > w) continue; const o = ar[w + '_' + v]; if (o) this.face([ar[k][1], ar[k][0], o[1], o[0]], mat, 1); }
    const cen = moy(V);
    so.forEach((L, v) => {
      if (L.length < 3) return;
      const m = moy(L), n = nrm(sub(V[v], cen)), u = nrm(sub(L[0], m)), t = cross(n, u), an = (q) => Math.atan2(dot(sub(q, m), t), dot(sub(q, m), u));
      this.face(L.slice().sort((p, q) => an(p) - an(q)), mat, 1);
    });
  }
  /** Boîte : centre, demi-tailles ; t resserre le haut [x, z] ; d le décale ; mh matière du dessus. */
  boite(c, h, mat, { b = Math.min(...h) * 0.22, t = [0, 0], d = [0, 0], mh, a = 0, i = 0 } = {}) {
    return this.dans({ p: c, a, i }, () => {
      const [X, Y, Z] = h, x = X * (1 - t[0]), z = Z * (1 - t[1]);
      const V = [[-X, -Y, -Z], [X, -Y, -Z], [X, -Y, Z], [-X, -Y, Z], [-x + d[0], Y, -z + d[1]], [x + d[0], Y, -z + d[1]], [x + d[0], Y, z + d[1]], [-x + d[0], Y, z + d[1]]];
      this.solide(V, [[0, 1, 2, 3], [7, 6, 5, 4], [0, 4, 5, 1], [2, 6, 7, 3], [1, 5, 6, 2], [3, 7, 4, 0]], mat, b, mh === undefined ? undefined : [mat, mh, mat, mat, mat, mat]);
    });
  }
  /** Profil [x, y] épaissi en z de z0 à z1 ; k0, k1 : échelle du profil à chaque bout. */
  profil(L, z0, z1, mat, { b = 0.015, k0 = 1, k1 = 1 } = {}) {
    if (aire(L) < 0) L = L.slice().reverse();
    if (z0 > z1) [z0, z1, k0, k1] = [z1, z0, k1, k0];
    const n = L.length, V = [...L.map(([x, y]) => [x * k0, y * k0, z0]), ...L.map(([x, y]) => [x * k1, y * k1, z1])], av = L.map((_, i) => i), F = [av.slice().reverse(), av.map((i) => i + n)];
    for (let i = 0; i < n; i++) { const j = (i + 1) % n; F.push([i, j, j + n, i + n]); }
    this.solide(V, F, mat, b);
    return this;
  }
  /** Contour [x, z] vu du dessus, monté de y0 à y1 ; k : échelle du haut autour de c. */
  dalle(L, y0, y1, mat, { b = 0.015, k = 1, mh, c = [0, 0] } = {}) {
    if (aire(L) < 0) L = L.slice().reverse();
    const n = L.length, y = [Math.min(y0, y1), Math.max(y0, y1)], haut = L.map(([x, z]) => [c[0] + (x - c[0]) * k, c[1] + (z - c[1]) * k]), [A, B] = y1 >= y0 ? [L, haut] : [haut, L];
    const V = [...A.map(([x, z]) => [x, y[0], z]), ...B.map(([x, z]) => [x, y[1], z])], av = L.map((_, i) => i), F = [av.slice(), av.map((i) => i + n).reverse()];
    for (let i = 0; i < n; i++) { const j = (i + 1) % n; F.push([i, i + n, j + n, j]); }
    this.solide(V, F, mat, b, F.map((_, i) => (i === 1 && mh !== undefined ? mh : mat)));
    return this;
  }
  /** Tronc de cône de a (rayon ra) à b (rayon rb), bouts chanfreinés ; mc : matière du bout b. */
  cyl(a, b, ra, rb, n, mat, { bi = 0.12, mc } = {}) {
    const u = nrm(sub(b, a)), v = nrm(cross(u, Math.abs(u[1]) > 0.9 ? [1, 0, 0] : [0, 1, 0])), w = cross(u, v), e = Math.min(ra, rb) * bi, M = this.m || ((p) => p), o = M([0, 0, 0]);
    const an = [[a, ra - e], [add(a, u, e), ra], [add(b, u, -e), rb], [b, rb - e]];
    const dir = (i) => { const t = (i / n) * Math.PI * 2, c = Math.cos(t), s = Math.sin(t); return [0, 1, 2].map((k) => v[k] * c + w[k] * s); };
    for (let k = e > 0 ? 0 : 1; k < (e > 0 ? 3 : 2); k++) {
      const [A, R] = an[k], [B, S] = an[k + 1], d = this.P.length / 3, dl = len(sub(B, A)) || 1e-6;
      for (let i = 0; i <= n; i++) { const q = dir(i), no = nrm(sub(M(nrm(add(q, u, (R - S) / dl))), o)); this.som(M(add(A, q, R)), no, mat, k === 1 ? 0 : 1); this.som(M(add(B, q, S)), no, mat, k === 1 ? 0 : 1); }
      for (let i = 0; i < n; i++) { const p = d + i * 2; this.I.push(p, p + 2, p + 1, p + 2, p + 3, p + 1); }
    }
    const L = (C, R) => Array.from({ length: n }, (_, i) => add(C, dir(i), R));
    if (ra - e > 1e-4) this.face(L(a, ra - e).reverse(), mat);
    if (rb - e > 1e-4) this.face(L(b, rb - e), mc ?? mat);
    return this;
  }
  /** Une peau tendue sur des anneaux de points (même nombre partout) : lisse, sauf aux arêtes vives. mat : matière ou (i, j) => matière. */
  peau(R, mat, { vif = 0.78, bouts = [1, 1], mb } = {}) {
    if (this.m) R = R.map((L) => L.map(this.m));
    const n = R[0].length, J = R.length - 1, q = [];
    let sens = 0;
    for (let j = 0; j < J; j++) { const o = moy([...R[j], ...R[j + 1]]); q.push(R[j].map((_, i) => { const a = R[j][i], b = R[j][(i + 1) % n], c = R[j + 1][(i + 1) % n], d = R[j + 1][i], v = cross(sub(c, a), sub(d, b)); sens += dot(v, sub(moy([a, b, c, d]), o)); return nrm(v); })); }
    if (sens < 0) q.forEach((L) => L.forEach((v, i) => { L[i] = [-v[0], -v[1], -v[2]]; }));
    const no = (j, i, dj, di) => { const v = q[j][i]; let s = [0, 0, 0]; for (const a of [j, j + dj]) for (const b of [i, (i + di + n) % n]) { const w = q[a]?.[b]; if (w && len(w) > 0.5 && dot(w, v) > vif) s = add(s, w); } return len(s) > 0.1 ? nrm(s) : v; };
    for (let j = 0; j < J; j++) for (let i = 0; i < n; i++) {
      if (len(q[j][i]) < 0.5) continue; const k = (i + 1) % n, d = this.P.length / 3, M = typeof mat === 'function' ? mat(i, j) : mat;
      this.som(R[j][i], no(j, i, -1, -1), M, 0); this.som(R[j][k], no(j, i, -1, 1), M, 0); this.som(R[j + 1][k], no(j, i, 1, 1), M, 0); this.som(R[j + 1][i], no(j, i, 1, -1), M, 0);
      if (sens < 0) this.I.push(d, d + 2, d + 1, d, d + 3, d + 2); else this.I.push(d, d + 1, d + 2, d, d + 2, d + 3);
    }
    const av = this.m; this.m = null; const M0 = mb ?? (typeof mat === 'function' ? mat(0, 0) : mat);
    [[0, 1], [J, 0]].forEach(([j, o], b) => { if (!bouts[b]) return; const L = R[j].slice(); this.face((sens < 0) === !!o ? L : L.reverse(), M0); });
    this.m = av; return this;
  }
  /** Coque le long de x. S : [x, demi-largeur, dessus, dessous, y, z] ; e : 2 ovale, 1,3 arête vive sur les flancs, 5 caisson. */
  coque(S, mat, { n = 28, e = 2, ...o } = {}) {
    const p = (v, q) => Math.sign(v) * Math.pow(Math.abs(v), 2 / q);
    return this.peau(S.map(([x, w, h, b = h, y = 0, z = 0]) => Array.from({ length: n }, (_, i) => { const a = (i / n) * Math.PI * 2, s = p(Math.sin(a), e); return [x, y + s * (s > 0 ? h : b), z + p(Math.cos(a), e) * w]; })), mat, o);
  }
  /** Plaque de blindage qui épouse une coque : de x0 à x1, de l'angle a0 à a1, posée h au-dessus. cs : côté (1 ou -1). */
  plaque(S, e, x0, x1, a0, a1, mat, h = .010, cs = 1) {
    const p = (v, q) => Math.sign(v) * Math.pow(Math.abs(v), 2 / q), C = S.map(([x, w, t, b = t, y = 0, z = 0]) => [x, w, t, b, y, z]), su = (x, a) => { let i = 0; while (i < C.length - 2 && x < C[i + 1][0]) i++; const A = C[i], B = C[i + 1], k = Math.max(0, Math.min(1, (x - A[0]) / (B[0] - A[0]))), q = A.map((v, j) => v + (B[j] - v) * k), s = p(Math.sin(a), e); return [x, q[4] + s * (s > 0 ? q[2] : q[3]), (q[5] + p(Math.cos(a), e) * q[1])]; };
    const pose = (x, a, d) => { const o = su(x, a), n = nrm(cross(sub(su(x + .01, a), o), sub(su(x, a + .02), o))), f = n[1] * Math.sin(a) + n[2] * Math.cos(a) < 0 ? -1 : 1, q = add(o, n, f * d); return [q[0], q[1], q[2] * cs]; };
    const na = 5, nx = Math.max(2, Math.ceil(Math.abs(x1 - x0) / .16)), R = []; for (let j = 0; j <= nx; j++) { const x = x0 + ((x1 - x0) * j) / nx, L = []; for (let i = 0; i <= na; i++) L.push(pose(x, a0 + ((a1 - a0) * i) / na, h)); for (let i = na; i >= 0; i--) L.push(pose(x, a0 + ((a1 - a0) * i) / na, -h * .5)); R.push(L); }
    return this.peau(R, mat, { vif: .8 });
  }
  /** Aile : S : [z, x avant, x arrière, y, épaisseur], de l'emplanture au saumon. */
  aile(S, mat, o = {}) {
    const C = [[0, 0], [.10, .55], [.32, 1], [.70, .75], [1, .12], [1, -.12], [.70, -.75], [.32, -1], [.10, -.55]];
    return this.peau(S.map(([z, a, b, y, t]) => C.map(([u, v]) => [a + (b - a) * u, y + v * t, z])), mat, { vif: .6, ...o });
  }
  /** Anneau (tore) de centre c autour de l'axe y ; a : épaisseur, h : hauteur ; mi : matière du dedans. */
  anneau(c, R, a, h, mat, mi = mat, n = 32) {
    const S = 10, L = Array.from({ length: S }, (_, j) => { const t = (j / S) * Math.PI * 2; return [Math.cos(t) * a, Math.sign(Math.sin(t)) * Math.pow(Math.abs(Math.sin(t)), .7) * h]; });
    const A = Array.from({ length: n }, (_, i) => { const t = (i / n) * Math.PI * 2; return L.map(([r, y]) => [c[0] + Math.cos(t) * (R + r), c[1] + y, c[2] + Math.sin(t) * (R + r)]); }); A.push(A[0]);
    return this.peau(A, (i) => (i >= 4 && i <= 5 ? mi : mat), { bouts: [0, 0], vif: .5 });
  }
  /** Chenille : bande sans fin tendue autour des roues R = [x, y, rayon], de z0 à z1 ; le nombre de tours est gardé à chaque point ; part : la part des 44 maillons qu'elle reçoit. */
  chenille(R, z0, z1, ep = .030, part = 1) {
    const P = []; for (const [x, y, r] of R) for (let i = 0; i < 20; i++) { const a = (i / 20) * Math.PI * 2; P.push([x + Math.cos(a) * r, y + Math.sin(a) * r]); }
    P.sort((a, b) => a[0] - b[0] || a[1] - b[1]); const c = (o, a, b) => (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]), demi = (L) => { const h = []; for (const p of L) { while (h.length > 1 && c(h[h.length - 2], h[h.length - 1], p) <= 1e-9) h.pop(); h.push(p); } h.pop(); return h; }, H = [...demi(P), ...demi(P.slice().reverse())], n = H.length, no = H.map((p, i) => { const a = H[(i + n - 1) % n], b = H[(i + 1) % n]; return nrm([b[1] - a[1], a[0] - b[0], 0]); });
    let L = 0; const S = [0]; for (let i = 0; i < n; i++) { const a = H[i], b = H[(i + 1) % n]; L += Math.hypot(b[0] - a[0], b[1] - a[1]); S.push(L); } const av = this.haut;
    for (let i = 0; i < n; i++) { const j = (i + 1) % n, A = H[i], B = H[j], o = (p, q, e) => [p[0] + q[0] * e, p[1] + q[1] * e], bandes = [[[o(A, no[i], ep), z0], [o(A, no[i], ep), z1], [o(B, no[j], ep), z1], [o(B, no[j], ep), z0], no[i], no[j]], [[A, z1], [A, z0], [B, z0], [B, z1], no[i].map((v) => -v), no[j].map((v) => -v)], [[o(A, no[i], ep), z1], [A, z1], [B, z1], [o(B, no[j], ep), z1], [0, 0, 1], [0, 0, 1]], [[A, z0], [o(A, no[i], ep), z0], [o(B, no[j], ep), z0], [B, z0], [0, 0, -1], [0, 0, -1]]];
      for (const [a, b, c2, e, na, nb] of bandes) { const d = this.P.length / 3, V = [a, b, c2, e].map(([p, z]) => [p[0], p[1], z]), f = dot(cross(sub(V[1], V[0]), sub(V[2], V[0])), na) > 0; V.forEach((p, k) => { this.haut = (part * (k < 2 ? S[i] : S[i + 1])) / L; this.som(p, k < 2 ? na : nb, 10, 0); }); if (f) this.I.push(d, d + 1, d + 2, d, d + 2, d + 3); else this.I.push(d, d + 2, d + 1, d, d + 3, d + 2); } }
    this.haut = av; return this;
  }
  /** Petites pièces au hasard sur un rectangle (origine, demi-axes u et v, normale n). */
  pieces(o, u, v, n, nb, g, mat = 6, h = 0.02, t = 0.05) {
    const r = hasard(g), nn = nrm(n), uu = nrm(u), vv = cross(nn, uu);
    for (let i = 0; i < nb; i++) {
      const a = (r() - 0.5) * 1.8, b = (r() - 0.5) * 1.8, su = t * (0.35 + r()), sv = t * (0.3 + r() * 0.8), H = h * (0.4 + r()), c = add(add(o, u, a), v, b);
      const co = (x, y, z) => add(add(add(c, uu, x * su), vv, y * sv), nn, z * H);
      this.solide([co(-1, -1, 0), co(1, -1, 0), co(1, 1, 0), co(-1, 1, 0), co(-0.85, -0.85, 1), co(0.85, -0.85, 1), co(0.85, 0.85, 1), co(-0.85, 0.85, 1)], [[3, 2, 1, 0], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]], r() < 0.8 ? mat : 5, H * 0.2);
    }
    return this;
  }
  /** Petites pièces posées à même une face à quatre coins (sens direct vu de dehors) : aucune ne dépasse. */
  garnit([A, B, C, D], nb, g, mat = 6, h = 0.02, t = 0.05) {
    const r = hasard(g), u = nrm(sub(B, A)), n = nrm(cross(sub(B, A), sub(D, A))), v = cross(n, u), mel = (a, b, k) => add(a, sub(b, a), k);
    for (let i = 0; i < nb; i++) {
      const su = t * (0.4 + r()), sv = t * (0.3 + r() * 0.6), x = r(), y = r(), a = mel(A, B, x), b = mel(D, C, x), l = len(sub(b, a)), w = len(sub(B, A)), mx = Math.min(0.5, (su * 1.6) / w), my = Math.min(0.5, (sv * 1.6) / l);
      const X = mx + x * (1 - 2 * mx), Y = my + y * (1 - 2 * my), c = mel(mel(A, B, X), mel(D, C, X), Y), H = h * (0.4 + r()), co = (p, q, z) => add(add(add(c, u, p * su), v, q * sv), n, z * H - H * 0.15);
      this.solide([co(-1, -1, 0), co(1, -1, 0), co(1, 1, 0), co(-1, 1, 0), co(-0.88, -0.85, 1), co(0.88, -0.85, 1), co(0.88, 0.85, 1), co(-0.88, 0.85, 1)], [[3, 2, 1, 0], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]], r() < 0.75 ? mat : 5, H * 0.2);
    }
    return this;
  }
  /** Les tampons, au même format que m3/*.bin : position, usure, normale, occultation, couleur, matière, os. */
  fini() {
    const n = this.P.length / 3;
    let m = 0;
    for (const v of this.P) m = Math.max(m, Math.abs(v));
    const dem = m * 1.001, V = new ArrayBuffer(n * 20), d = new DataView(V);
    for (let i = 0; i < n; i++) {
      const p = i * 20;
      for (let j = 0; j < 3; j++) { d.setInt16(p + j * 2, Math.round((this.P[i * 3 + j] / dem) * 32767), true); d.setInt8(p + 8 + j, Math.round(this.N[i * 3 + j] * 127)); d.setUint8(p + 12 + j, 128); }
      d.setUint8(p + 6, this.E[i * 4 + 1] ? 255 : 0);
      d.setInt8(p + 11, Math.round(127 * Math.min(1, 0.72 + 0.28 * Math.max(0, this.N[i * 3 + 1] + 0.6))));
      d.setUint8(p + 15, this.E[i * 4]);
      d.setUint8(p + 16, this.E[i * 4 + 2]);
      d.setUint8(p + 17, Math.min(255, Math.round((this.E[i * 4] === 10 ? this.E[i * 4 + 3] : this.E[i * 4 + 3] / dem) * 255)));
    }
    return { V, I: new Uint32Array(this.I), mil: [0, 0, 0], dem, nv: n };
  }
}

/** Un cosinus ou un sinus durci : e = 2 rond, 4 carré. */
export const sig = (v, e) => Math.sign(v) * Math.pow(Math.abs(v), 2 / e);
/** Une coque bombée posée en c, tournée vers u, bordée d'un jonc. S : [avancée, demi-largeur le long de x0, demi-hauteur]. */
export const bombe = (m, c, u, S, mat, { n = 20, e = 2.15, x0 = [1, 0, 0], ...o } = {}) => { u = nrm(u); const x = nrm(sub(x0, u.map((v) => v * dot(x0, u)))), v = cross(u, x); return m.peau(S.map(([d, a, b]) => Array.from({ length: n }, (_, i) => { const w = ((i + .5) / n) * Math.PI * 2; return add(add(add(c, u, d), x, sig(Math.cos(w), e) * a), v, sig(Math.sin(w), e) * b); })), mat, { vif: .72, ...o }); };
/** Dessine f sur un plan : en o, face à n, y vers le haut, z vers dehors. */
export const sur = (m, o, n, f) => { n = nrm(n); const h = nrm(sub([0, 1, 0], n.map((v) => v * n[1]))), d = cross(h, n), av = m.m; m.m = (p) => { const q = add(add(add(o, d, p[0]), h, p[1]), n, p[2]); return av ? av(q) : q; }; f(m); m.m = av; };
/** L'insigne de la Fondation : une couronne à trois pointes. */
export const couronne = (m, k, z, mat) => { const P = (L) => m.profil(L.map(([x, y]) => [x * k, y * k]), z - .004, z + .004, mat, { b: .0012 }); P([[-.92, -.62], [.92, -.62], [.98, -.30], [-.98, -.30]]); P([[-.98, -.22], [-.34, -.22], [-1.12, .62]]); P([[-.36, -.22], [.36, -.22], [0, .95]]); P([[.34, -.22], [.98, -.22], [1.12, .62]]); };
