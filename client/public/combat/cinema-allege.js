// D1744 : la version de loin d'un modèle, fabriquée au chargement. Les points d'une même case se fondent en un seul, et les triangles
// qui n'ont plus de surface disparaissent. Le moteur ne s'en sert que si une case tient dans un pixel à l'écran : l'œil n'y perd rien.
const NUL = -1, TROUS = new Set([18, 19, 20]); // les matières percées : filet, toile, feuillage
/** V : les points (20 octets, voir cinema-atelier.js) ; I : les triangles ; case_ : le côté d'une case, en part de la demi-taille du modèle.
 *  Rend { V, I } : des points neufs, au même format. Deux pièces qui bougent l'une sans l'autre (os, tourelle, roue) ne se fondent jamais. */
export function allege(V, I, case_) {
  const B = V instanceof Uint8Array ? V : new Uint8Array(V.buffer || V, V.byteOffset || 0, V.byteLength), n = (B.length / 20) | 0, S = new Int16Array(B.buffer, B.byteOffset, n * 10), c = 32767 * case_, inv = 1 / c;
  let t = 1024; while (t < n * 2) t *= 2; const T = new Int32Array(t).fill(NUL), K0 = new Int32Array(n), K1 = new Int32Array(n), G = new Int32Array(n).fill(NUL), P = new Float64Array(n * 3), N = new Int32Array(n), tete = new Int32Array(n); let ng = 0;
  // les cases : où est le point, et de quelle pièce il est
  const range = (v) => { if (G[v] !== NUL) return G[v]; const o = v * 10, p = v * 20, a = (Math.floor(S[o] * inv) + 512) | ((Math.floor(S[o + 1] * inv) + 512) << 10) | ((Math.floor(S[o + 2] * inv) + 512) << 20), b = B[p + 16] | (B[p + 17] << 8); let h = (Math.imul(a, 0x9E3779B1) ^ Math.imul(b + 1, 0x85EBCA6B)) >>> 0; h = (h ^ (h >>> 15)) & (t - 1);
    while (T[h] !== NUL && (K0[T[h]] !== a || K1[T[h]] !== b)) h = (h + 1) & (t - 1); let g = T[h]; if (g === NUL) { g = T[h] = ng++; K0[g] = a; K1[g] = b; tete[g] = v; } P[g * 3] += S[o]; P[g * 3 + 1] += S[o + 1]; P[g * 3 + 2] += S[o + 2]; N[g]++; return (G[v] = g); };
  const L = []; for (let i = 0; i < I.length; i += 3) { const a = range(I[i]), b = range(I[i + 1]), d = range(I[i + 2]); if (a !== b && b !== d && a !== d) L.push(I[i], I[i + 1], I[i + 2]); }
  // les points neufs : une case, une direction, une matière
  const U = new Map(), W = [], J = new Uint32Array(L.length); for (let i = 0; i < L.length; i++) { const v = L[i], p = v * 20, s = (x) => ((x << 24) >> 24), q = (x) => (x > 48 ? 2 : x < -48 ? 0 : 1), x = s(B[p + 8]), y = s(B[p + 9]), z = s(B[p + 10]), k = G[v] * 27 * 512 + ((q(x) * 3 + q(y)) * 3 + q(z)) * 512 + B[p + 15] * 2 + (B[p + 6] > 127 ? 1 : 0); let u = U.get(k);
    if (u === undefined) { U.set(k, (u = W.length)); W.push([v, 0, 0, 0, 0, 0, 0, 0, 0]); } const w = W[u]; w[1] += x; w[2] += y; w[3] += z; w[4] += B[p + 11]; w[5] += B[p + 12]; w[6] += B[p + 13]; w[7] += B[p + 14]; w[8]++; J[i] = u; }
  const O = new Uint8Array(W.length * 20), Q = new Int16Array(O.buffer); W.forEach((w, i) => { const v = w[0], g = G[v], p = i * 20, l = 127 / (Math.hypot(w[1], w[2], w[3]) || 1); O.set(B.subarray(v * 20, v * 20 + 20), p); for (let k = 0; k < 3; k++) { Q[i * 10 + k] = Math.round(P[g * 3 + k] / N[g]); O[p + 8 + k] = Math.round(w[1 + k] * l); O[p + 12 + k] = Math.round(w[5 + k] / w[8]); } O[p + 11] = Math.round(w[4] / w[8]); const h = tete[g] * 20; O[p + 16] = B[h + 16]; O[p + 17] = B[h + 17]; O[p + 18] = B[h + 18]; });
  return { V: O, I: J };
}
/** Les triangles dont le dos ne se voit jamais : ceux des pièces fermées, tournées vers l'extérieur. Rend 1 ou 0 par triangle.
 *  Une pièce est fermée si chaque bord y est parcouru une fois dans chaque sens : la somme des bords, signée, tombe alors à zéro. */
export function fermes(V, I) {
  const B = V instanceof Uint8Array ? V : new Uint8Array(V.buffer || V, V.byteOffset || 0, V.byteLength), n = (B.length / 20) | 0, S = new Int16Array(B.buffer, B.byteOffset, n * 10); let t = 1024; while (t < n * 2) t *= 2;
  const T = new Int32Array(t).fill(NUL), W = new Int32Array(n), P = new Int32Array(n); for (let v = 0; v < n; v++) P[v] = v;
  for (let v = 0; v < n; v++) { const o = v * 10, a = S[o], b = S[o + 1], c = S[o + 2]; let h = Math.imul(a, 0x9E3779B1) ^ Math.imul(b, 0x85EBCA6B) ^ Math.imul(c, 0xC2B2AE35); h = (h ^ (h >>> 15)) & (t - 1); for (;;) { const u = T[h]; if (u === NUL) { T[h] = v; W[v] = v; break; } const q = u * 10; if (S[q] === a && S[q + 1] === b && S[q + 2] === c) { W[v] = u; break; } h = (h + 1) & (t - 1); } }
  const chef = (x) => { while (P[x] !== x) x = P[x] = P[P[x]]; return x; }, m = I.length; for (let i = 0; i < m; i += 3) { const a = chef(W[I[i]]), b = chef(W[I[i + 1]]); if (a !== b) P[a] = b; const c = chef(W[I[i + 2]]); if (c !== b) P[c] = b; }
  const E = new Int32Array(n), O = new Float64Array(n), bord = (x, y) => { let s = 1; if (x > y) { const z = x; x = y; y = z; s = -1; } let h = Math.imul(x + 1, 0x9E3779B1) ^ Math.imul(y + 7, 0x85EBCA6B); h = Math.imul(h ^ (h >>> 13), 0xC2B2AE35); return s * (h ^ (h >>> 16)); };
  for (let i = 0; i < m; i += 3) { const a = W[I[i]], b = W[I[i + 1]], c = W[I[i + 2]], k = chef(a), p = a * 10, q = b * 10, r = c * 10; E[k] = (E[k] + bord(a, b) + bord(b, c) + bord(c, a)) | 0; if (TROUS.has(B[a * 20 + 15])) O[k] = -Infinity; O[k] += S[p] * (S[q + 1] * S[r + 2] - S[q + 2] * S[r + 1]) + S[p + 1] * (S[q + 2] * S[r] - S[q] * S[r + 2]) + S[p + 2] * (S[q] * S[r + 1] - S[q + 1] * S[r]); }
  // une petite pièce tournée à l'envers, soudée à une grande : son dessin regarde d'un côté, sa lumière de l'autre ; elle garde ses deux faces
  const endroit = (a, b, c) => { const p = a * 10, q = b * 10, r = c * 10, ux = S[q] - S[p], uy = S[q + 1] - S[p + 1], uz = S[q + 2] - S[p + 2], vx = S[r] - S[p], vy = S[r + 1] - S[p + 1], vz = S[r + 2] - S[p + 2], n = (k) => ((B[a * 20 + k] << 24) >> 24) + ((B[b * 20 + k] << 24) >> 24) + ((B[c * 20 + k] << 24) >> 24); return (uy * vz - uz * vy) * n(8) + (uz * vx - ux * vz) * n(9) + (ux * vy - uy * vx) * n(10) >= 0; };
  const R = new Uint8Array(m / 3); for (let i = 0; i < m; i += 3) { const k = chef(W[I[i]]); if (!E[k] && O[k] > 0 && endroit(I[i], I[i + 1], I[i + 2])) R[i / 3] = 1; } return R;
}
