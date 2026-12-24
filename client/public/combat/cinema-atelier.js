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

/** Les coins et les arêtes d'un volume, à partir de ses faces : le même plan sert à toutes les boîtes, à tous les profils de n côtés. */
const PLANS = new Map();
const BOITE = [[0, 1, 2, 3], [7, 6, 5, 4], [0, 4, 5, 1], [2, 6, 7, 3], [1, 5, 6, 2], [3, 7, 4, 0]], PROFIL = new Map(), DALLE = new Map();
function plan(F, nV) {
  if (F.plan) return F.plan; let k = nV; for (const f of F) k += '|' + f; let p = PLANS.get(k); if (p) return (F.plan = p); const de = [], ar = new Map(), so = Array.from({ length: nV }, () => []), aretes = []; let q = 0;
  for (const f of F) { de.push(q); f.forEach((v, i) => { ar.set(v * nV + f[(i + 1) % f.length], [q + i, q + ((i + 1) % f.length)]); so[v].push(q + i); }); q += f.length; }
  for (const [c, a] of ar) { const v = (c / nV) | 0, w = c % nV; if (v > w) continue; const o = ar.get(w * nV + v); if (o) aretes.push([a[1], a[0], o[1], o[0]]); }
  p = { de, n: q, aretes, coins: so.map((L, v) => [v, L]).filter(([, L]) => L.length > 2) }; PLANS.set(k, p); return (F.plan = p);
}
export class Atelier {
  /** D1710 : version légère, pour les petits appareils : les mêmes volumes, sans arêtes abattues, et des ronds à moins de côtés. */
  static leger = 0;
  constructor() { this.t = 12000; this.n = 0; this.V = new Float64Array(this.t * 7); this.M = new Uint8Array(this.t * 3); this.ti = 24000; this.ni = 0; this.J = new Uint32Array(this.ti); this.os = 0; this.haut = 0; this.np = 0; this.m = null; }
  tri(a, b, c) { if (this.ni + 3 > this.ti) { this.ti *= 2; const J = new Uint32Array(this.ti); J.set(this.J); this.J = J; } const J = this.J; J[this.ni++] = a; J[this.ni++] = b; J[this.ni++] = c; }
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
  som(p, n, mat, use) { this.sommet(p[0], p[1], p[2], n[0], n[1], n[2], mat, use); }
  sommet(x, y, z, a, b, c, mat, use) {
    if (this.n === this.t) { this.t *= 2; const V = new Float64Array(this.t * 7), M = new Uint8Array(this.t * 3); V.set(this.V); M.set(this.M); this.V = V; this.M = M; }
    const V = this.V, M = this.M; let i = this.n * 7, j = this.n * 3; V[i++] = x; V[i++] = y; V[i++] = z; V[i++] = a; V[i++] = b; V[i++] = c; V[i] = this.haut; M[j++] = mat; M[j++] = use; M[j] = this.os; this.n++;
  }
  /** Une face plane (sens direct vu de dehors). use : 1 sur une arête abattue (le métal y est à nu). */
  face(L, mat, use = 0) {
    if (this.m) L = L.map(this.m); const n = L.length, o = L[0]; let x = 0, y = 0, z = 0, p = L[1];
    for (let i = 1; i < n - 1; i++) { const q = L[i + 1], a = p[0] - o[0], b = p[1] - o[1], c = p[2] - o[2], d = q[0] - o[0], e = q[1] - o[1], f = q[2] - o[2]; x += b * f - c * e; y += c * d - a * f; z += a * e - b * d; p = q; }
    let l = Math.sqrt(x * x + y * y + z * z); if (l < 1e-12) return; x /= l; y /= l; z /= l; const d = this.n;
    for (let i = 0; i < n; i++) { const q = L[i]; this.sommet(q[0], q[1], q[2], x, y, z, mat, use); }
    for (let i = 1; i < n - 1; i++) this.tri(d, d + i, d + i + 1);
  }
  /** Un volume convexe : V sommets, F faces (sens direct vu de dehors), b largeur du chanfrein. */
  solide(V, F, mat, b = 0.02, mats) {
    if (Atelier.leger) b = 0; const P = plan(F, V.length), Q = new Array(P.n); let q = 0;
    for (let k = 0; k < F.length; k++) {
      const f = F[k], l = f.length;
      for (let i = 0; i < l; i++) {
        const p = V[f[i]]; if (!b) { Q[q++] = p; continue; } const u = V[f[(i + l - 1) % l]], w = V[f[(i + 1) % l]], a = u[0] - p[0], c = u[1] - p[1], g = u[2] - p[2], d = w[0] - p[0], h = w[1] - p[1], j = w[2] - p[2], la = Math.sqrt(a * a + c * c + g * g) || 1e-9, ld = Math.sqrt(d * d + h * h + j * j) || 1e-9;
        const X = (c * j - g * h) / (la * ld), Y = (g * d - a * j) / (la * ld), Z = (a * h - c * d) / (la * ld), si = Math.max(0.35, Math.sqrt(X * X + Y * Y + Z * Z)), e = Math.min(b / si, la * 0.32, ld * 0.32), r = e / la, s = e / ld;
        Q[q++] = [p[0] + a * r + d * s, p[1] + c * r + h * s, p[2] + g * r + j * s];
      }
      this.face(Q.slice(P.de[k], q), mats?.[k] ?? mat, 0);
    }
    if (!b) return;
    for (const [i, j, k, l] of P.aretes) this.face([Q[i], Q[j], Q[k], Q[l]], mat, 1);
    const cen = moy(V);
    for (const [v, C] of P.coins) {
      const L = C.map((i) => Q[i]), m = moy(L), n = nrm(sub(V[v], cen)), u = nrm(sub(L[0], m)), t = cross(n, u), A = L.map((p) => { const d = sub(p, m); return [Math.atan2(dot(d, t), dot(d, u)), p]; });
      this.face(A.sort((p, q) => p[0] - q[0]).map((a) => a[1]), mat, 1);
    }
  }
  /** Boîte : centre, demi-tailles ; t resserre le haut [x, z] ; d le décale ; mh matière du dessus. */
  boite(c, h, mat, { b = Math.min(...h) * 0.22, t = [0, 0], d = [0, 0], mh, a = 0, i = 0 } = {}) {
    return this.dans({ p: c, a, i }, () => {
      const [X, Y, Z] = h, x = X * (1 - t[0]), z = Z * (1 - t[1]);
      const V = [[-X, -Y, -Z], [X, -Y, -Z], [X, -Y, Z], [-X, -Y, Z], [-x + d[0], Y, -z + d[1]], [x + d[0], Y, -z + d[1]], [x + d[0], Y, z + d[1]], [-x + d[0], Y, z + d[1]]];
      this.solide(V, BOITE, mat, b, mh === undefined ? undefined : [mat, mh, mat, mat, mat, mat]);
    });
  }
  /** Profil [x, y] épaissi en z de z0 à z1 ; k0, k1 : échelle du profil à chaque bout. */
  profil(L, z0, z1, mat, { b = 0.015, k0 = 1, k1 = 1 } = {}) {
    if (aire(L) < 0) L = L.slice().reverse();
    if (z0 > z1) [z0, z1, k0, k1] = [z1, z0, k1, k0];
    const n = L.length, V = [...L.map(([x, y]) => [x * k0, y * k0, z0]), ...L.map(([x, y]) => [x * k1, y * k1, z1])], av = L.map((_, i) => i); let F = PROFIL.get(n);
    if (!F) { F = [av.slice().reverse(), av.map((i) => i + n)]; for (let i = 0; i < n; i++) { const j = (i + 1) % n; F.push([i, j, j + n, i + n]); } PROFIL.set(n, F); }
    this.solide(V, F, mat, b);
    return this;
  }
  /** Contour [x, z] vu du dessus, monté de y0 à y1 ; k : échelle du haut autour de c. */
  dalle(L, y0, y1, mat, { b = 0.015, k = 1, mh, c = [0, 0] } = {}) {
    if (aire(L) < 0) L = L.slice().reverse();
    const n = L.length, y = [Math.min(y0, y1), Math.max(y0, y1)], haut = L.map(([x, z]) => [c[0] + (x - c[0]) * k, c[1] + (z - c[1]) * k]), [A, B] = y1 >= y0 ? [L, haut] : [haut, L];
    const V = [...A.map(([x, z]) => [x, y[0], z]), ...B.map(([x, z]) => [x, y[1], z])], av = L.map((_, i) => i); let F = DALLE.get(n);
    if (!F) { F = [av.slice(), av.map((i) => i + n).reverse()]; for (let i = 0; i < n; i++) { const j = (i + 1) % n; F.push([i, i + n, j + n, j]); } DALLE.set(n, F); }
    this.solide(V, F, mat, b, F.map((_, i) => (i === 1 && mh !== undefined ? mh : mat)));
    return this;
  }
  /** Tronc de cône de a (rayon ra) à b (rayon rb), bouts chanfreinés ; mc : matière du bout b. */
  cyl(a, b, ra, rb, n, mat, { bi = 0.12, mc } = {}) {
    if (Atelier.leger) { bi = 0; if (n > 8) n = Math.max(8, Math.round(n * .6)); }
    const u = nrm(sub(b, a)), v = nrm(cross(u, Math.abs(u[1]) > 0.9 ? [1, 0, 0] : [0, 1, 0])), w = cross(u, v), e = Math.min(ra, rb) * bi, M = this.m || ((p) => p), o = M([0, 0, 0]);
    const an = [[a, ra - e], [add(a, u, e), ra], [add(b, u, -e), rb], [b, rb - e]];
    const DI = Array.from({ length: n + 1 }, (_, i) => { const t = (i / n) * Math.PI * 2, c = Math.cos(t), s = Math.sin(t); return [v[0] * c + w[0] * s, v[1] * c + w[1] * s, v[2] * c + w[2] * s]; }), dir = (i) => DI[i];
    for (let k = e > 0 ? 0 : 1; k < (e > 0 ? 3 : 2); k++) {
      const [A, R] = an[k], [B, S] = an[k + 1], d = this.n, dl = len(sub(B, A)) || 1e-6;
      for (let i = 0; i <= n; i++) { const q = dir(i), no = nrm(sub(M(nrm(add(q, u, (R - S) / dl))), o)); this.som(M(add(A, q, R)), no, mat, k === 1 ? 0 : 1); this.som(M(add(B, q, S)), no, mat, k === 1 ? 0 : 1); }
      for (let i = 0; i < n; i++) { const p = d + i * 2; this.tri(p, p + 2, p + 1); this.tri(p + 2, p + 3, p + 1); }
    }
    const L = (C, R) => Array.from({ length: n }, (_, i) => add(C, dir(i), R));
    if (ra - e > 1e-4) this.face(L(a, ra - e).reverse(), mat);
    if (rb - e > 1e-4) this.face(L(b, rb - e), mc ?? mat);
    return this;
  }
  /** Une peau tendue sur des anneaux de points (même nombre partout) : lisse, sauf aux arêtes vives. mat : matière ou (i, j) => matière. */
  peau(R, mat, { vif = 0.78, bouts = [1, 1], mb, us } = {}) {
    if (this.m) R = R.map((L) => L.map(this.m));
    const n = R[0].length, J = R.length - 1, q = [];
    let sens = 0;
    for (let j = 0; j < J; j++) { const o = moy([...R[j], ...R[j + 1]]); q.push(R[j].map((_, i) => { const a = R[j][i], b = R[j][(i + 1) % n], c = R[j + 1][(i + 1) % n], d = R[j + 1][i], v = cross(sub(c, a), sub(d, b)); sens += dot(v, sub(moy([a, b, c, d]), o)); return nrm(v); })); }
    if (sens < 0) q.forEach((L) => L.forEach((v, i) => { L[i] = [-v[0], -v[1], -v[2]]; }));
    const no = (j, i, dj, di) => { const v = q[j][i]; let s = [0, 0, 0]; for (const a of [j, j + dj]) for (const b of [i, (i + di + n) % n]) { const w = q[a]?.[b]; if (w && len(w) > 0.5 && dot(w, v) > vif) s = add(s, w); } return len(s) > 0.1 ? nrm(s) : v; };
    for (let j = 0; j < J; j++) for (let i = 0; i < n; i++) {
      if (len(q[j][i]) < 0.5) continue; const k = (i + 1) % n, d = this.n, M = typeof mat === 'function' ? mat(i, j) : mat, U = us ? us(i, j) : 0;
      this.som(R[j][i], no(j, i, -1, -1), M, U); this.som(R[j][k], no(j, i, -1, 1), M, U); this.som(R[j + 1][k], no(j, i, 1, 1), M, U); this.som(R[j + 1][i], no(j, i, 1, -1), M, U);
      if (sens < 0) { this.tri(d, d + 2, d + 1); this.tri(d, d + 3, d + 2); } else { this.tri(d, d + 1, d + 2); this.tri(d, d + 2, d + 3); }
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
      for (const [a, b, c2, e, na, nb] of bandes) { const d = this.n, V = [a, b, c2, e].map(([p, z]) => [p[0], p[1], z]), f = dot(cross(sub(V[1], V[0]), sub(V[2], V[0])), na) > 0; V.forEach((p, k) => { this.haut = (part * (k < 2 ? S[i] : S[i + 1])) / L; this.som(p, k < 2 ? na : nb, 10, 0); }); if (f) { this.tri(d, d + 1, d + 2); this.tri(d, d + 2, d + 3); } else { this.tri(d, d + 2, d + 1); this.tri(d, d + 3, d + 2); } } }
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
  /** D1723 : l'ombre des creux, cuite une fois pour toutes : ce que chaque point voit du ciel autour de lui. On remplit une grille grossière avec les
   *  triangles, puis on y lance seize rayons courts par point. Quelques millisecondes au chargement, rien ensuite : les petits appareils y gagnent autant.
   *  R : portée des rayons, en part de la plus grande dimension. Rend une valeur de 0 (au fond d'un creux) à 1 par point. */
  creux(R = .11, N = 72) {
    const V = this.V, J = this.J, n = this.n, lo = [1e9, 1e9, 1e9], hi = [-1e9, -1e9, -1e9]; for (let i = 0; i < n; i++) for (let k = 0; k < 3; k++) { const v = V[i * 7 + k]; if (v < lo[k]) lo[k] = v; if (v > hi[k]) hi[k] = v; }
    const L = Math.max(hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]), c = L / N, X = Math.ceil((hi[0] - lo[0]) / c) + 3, Y = Math.ceil((hi[1] - lo[1]) / c) + 3, Z = Math.ceil((hi[2] - lo[2]) / c) + 3, G = new Uint8Array(X * Y * Z), ox = lo[0] - c, oy = lo[1] - c, oz = lo[2] - c;
    for (let i = 0; i < this.ni; i += 3) { const a = J[i] * 7, b = J[i + 1] * 7, d = J[i + 2] * 7, ux = V[b] - V[a], uy = V[b + 1] - V[a + 1], uz = V[b + 2] - V[a + 2], vx = V[d] - V[a], vy = V[d + 1] - V[a + 1], vz = V[d + 2] - V[a + 2], m = Math.max(1, Math.ceil(Math.max(Math.abs(ux) + Math.abs(uy) + Math.abs(uz), Math.abs(vx) + Math.abs(vy) + Math.abs(vz)) / (c * .9)));
      for (let p = 0; p <= m; p++) for (let q = 0; q <= m - p; q++) { const s = p / m, t = q / m; G[(((V[a] + ux * s + vx * t - ox) / c) | 0) + X * ((((V[a + 1] + uy * s + vy * t - oy) / c) | 0) + Y * (((V[a + 2] + uz * s + vz * t - oz) / c) | 0))] = 1; } }
    const D = Array.from({ length: 16 }, (_, i) => { const y = 1 - (i + .5) / 16 * .92, r = Math.sqrt(1 - y * y), w = i * 2.39996; return [Math.cos(w) * r, y, Math.sin(w) * r]; }), pas = Math.max(3, Math.round((R * L) / c)), O = new Float32Array(n);
    for (let i = 0; i < n; i++) { const o = i * 7, nx = V[o + 3], ny = V[o + 4], nz = V[o + 5]; let tx, ty, tz; if (Math.abs(ny) > .9) { tx = 0; ty = nz; tz = -ny; } else { tx = nz; ty = 0; tz = -nx; } const l = 1 / (Math.hypot(tx, ty, tz) || 1); tx *= l; ty *= l; tz *= l; const bx = ny * tz - nz * ty, by = nz * tx - nx * tz, bz = nx * ty - ny * tx, x = (V[o] - ox) / c + nx * 1.7, y = (V[o + 1] - oy) / c + ny * 1.7, z = (V[o + 2] - oz) / c + nz * 1.7; let s = 0, w = 0;
      for (const e of D) { const dx = tx * e[0] + nx * e[1] + bx * e[2], dy = ty * e[0] + ny * e[1] + by * e[2], dz = tz * e[0] + nz * e[1] + bz * e[2]; w += e[1]; for (let k = 0; k < pas; k++) { const g = (x + dx * k) | 0, h = (y + dy * k) | 0, j = (z + dz * k) | 0; if (g < 0 || h < 0 || j < 0 || g >= X || h >= Y || j >= Z) break; if (G[g + X * (h + Y * j)]) { s += e[1] * (1 - (k / pas) * .75); break; } } }
      O[i] = 1 - s / w; }
    return O;
  }
  /** Les tampons, au même format que m3/*.bin : position, usure, normale, occultation, couleur, matière, os. */
  fini({ creux = 0 } = {}) {
    const n = this.n, V = this.V, M = this.M, C = creux ? this.creux(creux) : null; let m = 0; for (let i = 0, q = 0; i < n; i++, q += 7) m = Math.max(m, Math.abs(V[q]), Math.abs(V[q + 1]), Math.abs(V[q + 2]));
    const dem = m * 1.001, T = new ArrayBuffer(n * 20), W = new Int16Array(T), B = new Uint8Array(T), k = 32767 / dem, r = (v) => Math.round(v * 127);
    for (let i = 0, q = 0, p = 0; i < n; i++, q += 7, p += 20) {
      const w = p >> 1, mat = M[i * 3]; W[w] = Math.round(V[q] * k); W[w + 1] = Math.round(V[q + 1] * k); W[w + 2] = Math.round(V[q + 2] * k); B[p + 6] = M[i * 3 + 1] ? 255 : 0;
      B[p + 8] = r(V[q + 3]); B[p + 9] = r(V[q + 4]); B[p + 10] = r(V[q + 5]); B[p + 11] = Math.round(127 * Math.min(1, 0.72 + 0.28 * Math.max(0, V[q + 4] + 0.6)) * (C ? .20 + .80 * Math.min(1, C[i] * 1.22) : 1)); B[p + 12] = B[p + 13] = B[p + 14] = 128;
      B[p + 15] = mat; B[p + 16] = M[i * 3 + 2]; B[p + 17] = Math.min(255, Math.round((mat === 10 ? V[q + 6] : V[q + 6] / dem) * 255));
    }
    return { V: T, I: this.J.slice(0, this.ni), mil: [0, 0, 0], dem, nv: n };
  }
}

/** Un cosinus ou un sinus durci : e = 2 rond, 4 carré. */
export const sig = (v, e) => Math.sign(v) * Math.pow(Math.abs(v), 2 / e);
/** Une coque bombée posée en c, tournée vers u, bordée d'un jonc. S : [avancée, demi-largeur le long de x0, demi-hauteur]. */
export const bombe = (m, c, u, S, mat, { n = 20, e = 2.15, x0 = [1, 0, 0], ...o } = {}) => { u = nrm(u); const x = nrm(sub(x0, u.map((v) => v * dot(x0, u)))), v = cross(u, x); return m.peau(S.map(([d, a, b]) => Array.from({ length: n }, (_, i) => { const w = ((i + .5) / n) * Math.PI * 2; return add(add(add(c, u, d), x, sig(Math.cos(w), e) * a), v, sig(Math.sin(w), e) * b); })), mat, { vif: .72, ...o }); };
/** Dessine f sur un plan : en o, face à n, y vers le haut, z vers dehors. */
export const sur = (m, o, n, f) => { n = nrm(n); const h = nrm(sub([0, 1, 0], n.map((v) => v * n[1]))), d = cross(h, n), av = m.m; m.m = (p) => { const q = add(add(add(o, d, p[0]), h, p[1]), n, p[2]); return av ? av(q) : q; }; f(m); m.m = av; };
/** D1723 : une écaille de blindage : un morceau de coque épais, posé autour de l'axe a-b, de l'angle w0 à w1. Ses angles sont coupés, son bord est abattu et le
 *  métal y est à nu ; deux écailles qui se recouvrent laissent donc voir leur épaisseur et leur jeu. S : [t le long de a-b, rayon devant, derrière, de côté,
 *  décalage vers l'avant] ; ref : ce qui est « devant » (angle 0) ; ep : épaisseur ; c : coupe des angles ; dos : nombre de pas du dessous, quand on le voit. */
export const ecaille = (m, a, b, S, w0, w1, mat, { n = 10, ep = .012, bi = ep * .42, c = .14, e = 2.8, ref = [1, 0, 0], dos = 0, creuse = 0, mb = mat, fin = 1 } = {}) => {
  const petit = Atelier.leger && fin; if (petit) n = Math.max(2, Math.ceil(n * .55)); /* petits appareils : les angles restent coupés, le bord n'est plus abattu */
  if (w0 > w1) [w0, w1] = [w1, w0]; const d = sub(b, a), lg = len(d), u = nrm(d), f = nrm(sub(ref, u.map((v) => v * dot(ref, u)))), s = cross(u, f), t0 = S[0][0], t1 = S[S.length - 1][0];
  const sec = (t) => { let i = 0; while (i < S.length - 2 && t > S[i + 1][0]) i++; const A = S[i], B = S[i + 1], k = Math.max(0, Math.min(1, (t - A[0]) / (B[0] - A[0] || 1))); return [1, 2, 3, 4].map((j) => (A[j] || 0) + ((B[j] || 0) - (A[j] || 0)) * k); };
  const P = (q, t, w, h) => { const [av, ar, co, dv] = q, C = Math.cos(w), Z = Math.sin(w), A = C > 0 ? av : ar, x = sig(C, e) * A, z = sig(Z, e) * co, nx = (Math.sign(C) * Math.pow(Math.abs(C), 2 - 2 / e)) / A, nz = (Math.sign(Z) * Math.pow(Math.abs(Z), 2 - 2 / e)) / co, l = Math.hypot(nx, nz) || 1; return add(add(add(a, d, t), f, dv + x + (nx / l) * h), s, z + (nz / l) * h); };
  const ry = sec((t0 + t1) / 2), ra = (ry[0] + ry[2]) / 2, cu = fin ? c * (w1 - w0) : 0, cl = Math.min((cu * ra) / lg, (t1 - t0) * .3), db = bi / lg, dw = bi / ra, L = petit ? [[t0, cu, 1], [t0 + cl, 0, 1], [t1 - cl, 0, 1], [t1, cu, 1]] : fin ? [[t0, cu, 0], [t0 + db, cu, 1], [t0 + cl, 0, 1], ...S.slice(1, -1).filter(([t]) => t > t0 + cl * 1.2 && t < t1 - cl * 1.2).map(([t]) => [t, 0, 1]), [t1 - cl, 0, 1], [t1 - db, cu, 1], [t1, cu, 0]] : S.map(([t]) => [t, 0, 1]);
  const bo = fin && !petit, N = fin ? n : Math.max(3, Math.round(n * .45)), R = L.map(([t, k, h]) => { const q = sec(t), A = w0 + k, B = w1 - k, O = []; if (bo) O.push(P(q, t, A, ep - bi)); for (let i = 0; i <= N; i++) O.push(P(q, t, (bo ? A + dw : A) + ((B - A - (bo ? 2 * dw : 0)) * i) / N, h ? ep : ep - bi)); if (bo) O.push(P(q, t, B, ep - bi)); const D = Math.max(1, dos); for (let i = D; i >= 0; i--) O.push(P(q, t, A + ((B - A) * i) / D, -creuse)); return O; });
  const no = N + 1 + (bo ? 2 : 0), D = Math.max(1, dos); if (dos) for (const [L2, q] of [[R[0], 1], [R[R.length - 1], 0]]) for (let i = 0; i < D; i++) { const j0 = Math.round((i * (no - 1)) / D), j1 = Math.round(((i + 1) * (no - 1)) / D), F = [...L2.slice(j0, j1 + 1), L2[no + D - 1 - i], L2[no + D - i]], v = cross(sub(F[1], F[0]), sub(F[F.length - 1], F[0])), o = dot(v, u) > 0; for (let k = 0; k < j1 - j0; k++) { const A = L2[j0 + k], B = L2[j0 + k + 1], I0 = F[F.length - 1], I1 = F[F.length - 2], a = k / (j1 - j0), b2 = (k + 1) / (j1 - j0), p = add(I0, sub(I1, I0), a), g = add(I0, sub(I1, I0), b2), Q = [A, B, g, p]; m.face(o === !q ? Q : Q.reverse(), mat, 0); } }
  return m.peau(R, (i) => (i >= no - 1 ? mb : mat), { vif: .80, mb: mat, bouts: dos ? [0, 0] : [1, 1], us: bo ? (i, j) => (i === 0 || i === no - 2 || (i < no - 1 && (j === 0 || j === L.length - 2)) ? 1 : 0) : undefined });
};
