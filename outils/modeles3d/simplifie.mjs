// D1463 : allège un maillage (quadriques d'erreur, une arête à la fois ; un sommet est avalé par son voisin, qui garde ses attributs).
// pos : Float32Array xyz ; att : Float32Array de k valeurs par sommet (pénalisent les mélanges) ; idx : triangles ; but : nombre visé.
export function simplifie(pos, att, k, idx, but, poids = 1) {
  const n = pos.length / 3, tri = Uint32Array.from(idx), T = tri.length / 3, Q = new Float64Array(n * 10), vivant = new Uint8Array(T).fill(1);
  const nor = (a, b, c) => { const ax = pos[a * 3], ay = pos[a * 3 + 1], az = pos[a * 3 + 2], ux = pos[b * 3] - ax, uy = pos[b * 3 + 1] - ay, uz = pos[b * 3 + 2] - az, vx = pos[c * 3] - ax, vy = pos[c * 3 + 1] - ay, vz = pos[c * 3 + 2] - az; return [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx]; };
  const adj = Array.from({ length: n }, () => []);
  for (let t = 0; t < T; t++) { const [a, b, c] = [tri[t * 3], tri[t * 3 + 1], tri[t * 3 + 2]], m = nor(a, b, c), l = Math.hypot(...m) || 1e-12, x = m[0] / l, y = m[1] / l, z = m[2] / l, d = -(x * pos[a * 3] + y * pos[a * 3 + 1] + z * pos[a * 3 + 2]);
    const q = [x * x, x * y, x * z, x * d, y * y, y * z, y * d, z * z, z * d, d * d]; for (const v of [a, b, c]) { for (let i = 0; i < 10; i++) Q[v * 10 + i] += q[i] * l; adj[v].push(t); } }
  const err = (q, o, v) => { const x = pos[v * 3], y = pos[v * 3 + 1], z = pos[v * 3 + 2]; return q[o] * x * x + 2 * q[o + 1] * x * y + 2 * q[o + 2] * x * z + 2 * q[o + 3] * x + q[o + 4] * y * y + 2 * q[o + 5] * y * z + 2 * q[o + 6] * y + q[o + 7] * z * z + 2 * q[o + 8] * z + q[o + 9]; };
  const ecart = (u, v) => { let s = 0; for (let i = 0; i < k; i++) { const e = att[u * k + i] - att[v * k + i]; s += e * e; } const x = pos[u * 3] - pos[v * 3], y = pos[u * 3 + 1] - pos[v * 3 + 1], z = pos[u * 3 + 2] - pos[v * 3 + 2]; return s * poids * (x * x + y * y + z * z); };
  // tas binaire
  let cap = T * 4, H = new Float64Array(cap), Hu = new Int32Array(cap), Hv = new Int32Array(cap), Hs = new Int32Array(cap), nb = 0; const ver = new Int32Array(n), mort = new Uint8Array(n);
  const ech = (i, j) => { let t = H[i]; H[i] = H[j]; H[j] = t; t = Hu[i]; Hu[i] = Hu[j]; Hu[j] = t; t = Hv[i]; Hv[i] = Hv[j]; Hv[j] = t; t = Hs[i]; Hs[i] = Hs[j]; Hs[j] = t; };
  const pousse = (c, u, v) => { if (nb === cap) { cap *= 2; const g = (A, C) => { const B = new C(cap); B.set(A); return B; }; H = g(H, Float64Array); Hu = g(Hu, Int32Array); Hv = g(Hv, Int32Array); Hs = g(Hs, Int32Array); } let i = nb++; H[i] = c; Hu[i] = u; Hv[i] = v; Hs[i] = ver[u] + ver[v]; while (i && H[(i - 1) >> 1] > H[i]) { ech(i, (i - 1) >> 1); i = (i - 1) >> 1; } };
  const tire = () => { nb--; ech(0, nb); let i = 0; for (;;) { let m = i; const a = 2 * i + 1, b = a + 1; if (a < nb && H[a] < H[m]) m = a; if (b < nb && H[b] < H[m]) m = b; if (m === i) break; ech(i, m); i = m; } return nb; };
  const S = new Float64Array(10), arete = (u, v) => { for (let i = 0; i < 10; i++) S[i] = Q[u * 10 + i] + Q[v * 10 + i]; const e = ecart(u, v), a = err(S, 0, v) + e, b = err(S, 0, u) + e; a <= b ? pousse(a, u, v) : pousse(b, v, u); };
  for (let t = 0; t < T; t++) for (let i = 0; i < 3; i++) { const a = tri[t * 3 + i], b = tri[t * 3 + (i + 1) % 3]; if (a < b) arete(a, b); }
  let reste = T;
  while (reste > but && nb) { const h = tire(), u = Hu[h], v = Hv[h]; if (mort[u] || mort[v] || Hs[h] !== ver[u] + ver[v]) continue;
    let ok = true; for (const t of adj[u]) { if (!vivant[t]) continue; const a = tri[t * 3], b = tri[t * 3 + 1], c = tri[t * 3 + 2]; if (a === v || b === v || c === v) continue; const m = nor(a, b, c), w = nor(a === u ? v : a, b === u ? v : b, c === u ? v : c), lm = Math.hypot(...m), lw = Math.hypot(...w); if (lw < 1e-14 || (m[0] * w[0] + m[1] * w[1] + m[2] * w[2]) < .25 * lm * lw) { ok = false; break; } }
    if (!ok) continue;
    mort[u] = 1; for (let i = 0; i < 10; i++) Q[v * 10 + i] += Q[u * 10 + i];
    for (const t of adj[u]) { if (!vivant[t]) continue; let deg = false; for (let i = 0; i < 3; i++) if (tri[t * 3 + i] === v) deg = true; if (deg) { vivant[t] = 0; reste--; } else { for (let i = 0; i < 3; i++) if (tri[t * 3 + i] === u) tri[t * 3 + i] = v; adj[v].push(t); } }
    adj[u] = null; adj[v] = adj[v].filter((t) => vivant[t]); ver[v]++;
    const vois = new Set(); for (const t of adj[v]) for (let i = 0; i < 3; i++) { const w = tri[t * 3 + i]; if (w !== v) vois.add(w); } for (const w of vois) arete(v, w); }
  const F = new Uint32Array(reste * 3); let j = 0; for (let t = 0; t < T; t++) if (vivant[t]) { F[j++] = tri[t * 3]; F[j++] = tri[t * 3 + 1]; F[j++] = tri[t * 3 + 2]; }
  return F;
}
