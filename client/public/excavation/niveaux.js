// Les niveaux de détail : une liste de triangles plus courte sur les mêmes points. Les points voisins de moins d'un pas se confondent, les triangles devenus nuls partent.
/** P : places, N : normales, m : matières (ou null), un point tous les k rangs ; I : les triangles (null : dans l'ordre) ; pas : la maille. */
export function grossir({ P, N, m = null, nv, kp = 3, op = 0, kn = 3, on = 0, km = 1, om = 0, ek = 1 }, I, pas) {
  const R = new Int32Array(nv).fill(-1), C = new Int32Array(nv), T = 1 << Math.ceil(Math.log2(nv * 2 + 2)), H = new Int32Array(T).fill(-1), K = new Int32Array(nv), f = ek / pas, n = I ? I.length : nv, S = new Uint32Array(n); let q = 0; const sg = (v) => (v > 57 ? 2 : v < -57 ? 0 : 1);
  const vu = (i) => { if (R[i] >= 0) return R[i]; const p = i * kp + op, w = i * kn + on, c = (((Math.round(P[p] * f) + 512) & 1023) << 20) | (((Math.round(P[p + 1] * f) + 512) & 1023) << 10) | ((Math.round(P[p + 2] * f) + 512) & 1023), k = (sg(N[w]) * 9 + sg(N[w + 1]) * 3 + sg(N[w + 2])) * 32 + (m ? m[i * km + om] & 31 : 0); C[i] = c; K[i] = k; let h = (Math.imul(c, 0x9e3779b1) ^ Math.imul(k, 0x85ebca6b)) >>> 0; h = (h ^ (h >>> 15)) & (T - 1); for (;;) { const e = H[h]; if (e < 0) { H[h] = i; return (R[i] = i); } if (C[e] === c && K[e] === k) return (R[i] = e); h = (h + 1) & (T - 1); } };
  for (let t = 0; t < n; t += 3) { const i = I ? I[t] : t, j = I ? I[t + 1] : t + 1, l = I ? I[t + 2] : t + 2, a = vu(i), b = vu(j), c = vu(l); if (C[i] === C[j] || C[j] === C[l] || C[i] === C[l]) continue; S[q++] = a; S[q++] = b; S[q++] = c; }
  return S.subarray(0, q);
}
