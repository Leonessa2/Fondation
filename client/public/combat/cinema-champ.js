// D1724 : la lumière qui tourne autour d'un ouvrage, calculée une fois au chargement et rangée dans deux petites images en volume.
//  - le ciel : ce que chaque point en voit. Une cour, le dessous d'un auvent, une ruelle entre deux tours s'assombrissent donc vraiment ;
//  - les lueurs : ce que les lampes, les fours et les fenêtres jettent sur les murs et le sol autour d'eux.
// Rien n'est refait ensuite : la carte graphique lit deux valeurs par point. Quelques dizaines de millisecondes, moins d'un mégaoctet.

/** Ce qui éclaire : [voie, force]. Voies : 0 lampes (couleur de l'ouvrage), 1 orange des fours et des veilleuses, 2 blanc chaud des fenêtres. */
const LAMPES = { 7: [0, 1], 14: [1, 1], 23: [1, .30], 12: [2, .22], 27: [2, 1.5] };

/** V, I : les tampons du modèle ; dem : sa demi-taille ; N : le nombre de cases sur le plus grand côté du plan. */
export function champ(V, I, dem, N = 96) {
  const B = V.buffer ? new Uint8Array(V.buffer, V.byteOffset, V.byteLength) : new Uint8Array(V), S = new Int16Array(B.buffer, B.byteOffset, B.byteLength >> 1), n = (B.length / 20) | 0, q = dem / 32767;
  const lo = [1e9, 1e9, 1e9], hi = [-1e9, -1e9, -1e9]; for (let i = 0; i < n; i++) for (let k = 0; k < 3; k++) { const v = S[i * 10 + k] * q; if (v < lo[k]) lo[k] = v; if (v > hi[k]) hi[k] = v; }
  const c = Math.max(hi[0] - lo[0], hi[2] - lo[2], (hi[1] - lo[1]) * .8) / N, D = lo.map((v, k) => 2 * Math.ceil(((hi[k] - v) / c + 5) / 2)), [X, Y, Z] = D, o = lo.map((v) => v - 2 * c), XZ = X * Z, T = XZ * Y;
  // le modèle versé dans la grille : la part de chaque case que ses surfaces barrent, et ce qui y brille
  const occ = new Float32Array(T), x2 = X >> 1, y2 = Y >> 1, z2 = Z >> 1, xz2 = x2 * z2, t2 = xz2 * y2, E = [0, 1, 2].map(() => new Float32Array(t2)), k1 = .72 / (c * c), k2 = 1 / (4 * c * c);
  for (let i = 0; i < I.length; i += 3) {
    const a = I[i] * 10, b = I[i + 1] * 10, d = I[i + 2] * 10, ax = (S[a] * q - o[0]) / c, ay = (S[a + 1] * q - o[1]) / c, az = (S[a + 2] * q - o[2]) / c, ux = (S[b] - S[a]) * q / c, uy = (S[b + 1] - S[a + 1]) * q / c, uz = (S[b + 2] - S[a + 2]) * q / c, vx = (S[d] - S[a]) * q / c, vy = (S[d + 1] - S[a + 1]) * q / c, vz = (S[d + 2] - S[a + 2]) * q / c;
    const nx = uy * vz - uz * vy, ny = uz * vx - ux * vz, nz = ux * vy - uy * vx, aire = Math.sqrt(nx * nx + ny * ny + nz * nz) * .5 * c * c; if (!aire) continue;
    const m = Math.max(1, Math.ceil(Math.max(Math.abs(ux) + Math.abs(uy) + Math.abs(uz), Math.abs(vx) + Math.abs(vy) + Math.abs(vz)) * .9)), part = aire / (m * m), L = LAMPES[B[I[i] * 20 + 15]], w = part * k1, e = L ? E[L[0]] : null, we = L ? part * k2 * L[1] : 0;
    for (let p = 0; p < m; p++) for (let r = 0; r < m; r++) { let s = (p + .5) / m, t = (r + .5) / m; if (s + t > 1) { s = 1 - s; t = 1 - t; } const x = (ax + ux * s + vx * t) | 0, y = (ay + uy * s + vy * t) | 0, z = (az + uz * s + vz * t) | 0; occ[x + X * (z + Z * y)] += w; if (e) e[(x >> 1) + x2 * ((z >> 1) + z2 * (y >> 1))] += we; }
  }
  for (let i = 0; i < T; i++) occ[i] = occ[i] > 1 ? 0 : 1 - occ[i]; // ce qui passe
  // le ciel : la lumière descend de treize côtés, tranche par tranche, et chaque case en arrête sa part
  const vu = new Float32Array(T), W = new Float32Array(T), P = [1, X, XZ], pese = (ax, sens, da, db, w) => {
    const ia = ax === 0 ? 1 : 0, ib = ax === 2 ? 1 : 2, dim = [X, Z, Y], nm = dim[ax], na = dim[ia], nb = dim[ib], sm = P[ax], sa = P[ia], sb = P[ib], fa = Math.floor(da), fb = Math.floor(db), ra = da - fa, rb = db - fb, w0 = (1 - ra) * (1 - rb), w1 = ra * (1 - rb), w2 = (1 - ra) * rb, w3 = ra * rb, bo = (v, m) => (v < 0 ? 0 : v >= m ? m - 1 : v);
    for (let i = 0; i < nm; i++) { const m = sens > 0 ? nm - 1 - i : i, l = m * sm, pr = (m + sens) * sm;
      for (let k = 0; k < nb; k++) { const b0 = pr + bo(k + fb, nb) * sb, b1 = pr + bo(k + fb + 1, nb) * sb, lk = l + k * sb;
        for (let j = 0; j < na; j++) { const u = lk + j * sa; let v = 1; if (i) { const a0 = bo(j + fa, na) * sa, a1 = bo(j + fa + 1, na) * sa; v = W[b0 + a0] * w0 + W[b0 + a1] * w1 + W[b1 + a0] * w2 + W[b1 + a1] * w3; } vu[u] += v * w; W[u] = v * occ[u]; } } }
  };
  // axes de la grille : 0 x, 1 z, 2 hauteur ; d'où vient la lumière : l'axe suivi, son sens, le pas de côté et le pas en hauteur
  pese(2, 1, 0, 0, 1); for (const a of [-.75, .75]) for (const b of [-.75, .75]) pese(2, 1, a, b, 1);
  for (const s of [-1, 1]) { pese(0, s, 0, .42, .9); pese(1, s, 0, .42, .9); pese(0, s, .9, .55, .65); pese(1, s, .9, .55, .65); }
  const tot = 5 + 4 * .9 + 4 * .65, ciel = new Uint8Array(T); for (let i = 0; i < T; i++) ciel[i] = Math.min(255, Math.round((vu[i] / tot) * 255));
  // les lueurs : elles se répandent de proche en proche, sur une grille deux fois plus grosse, et s'arrêtent aux murs
  const mur = new Float32Array(t2); for (let y = 0; y < Y; y++) for (let z = 0; z < Z; z++) for (let x = 0; x < X; x++) mur[(x >> 1) + x2 * ((z >> 1) + z2 * (y >> 1))] += occ[x + X * (z + Z * y)] * .125;
  for (let i = 0; i < t2; i++) mur[i] = (.35 + .65 * mur[i]) * .96 / 6; const lueur = new Uint8Array(t2 * 4), voies = E.filter((e) => e.some((v) => v)).length;
  if (voies) E.forEach((e, k) => { let L = e.slice(), R = new Float32Array(t2); for (let r = 0; r < 12; r++) { for (let y = 1; y < y2 - 1; y++) for (let z = 1; z < z2 - 1; z++) { let i = 1 + x2 * (z + z2 * y); for (let x = 1; x < x2 - 1; x++, i++) R[i] = e[i] + (L[i - 1] + L[i + 1] + L[i - x2] + L[i + x2] + L[i - xz2] + L[i + xz2]) * mur[i]; } [L, R] = [R, L]; } for (let i = 0; i < t2; i++) lueur[i * 4 + k] = Math.min(255, Math.round(Math.sqrt(L[i] * .8) * 255)); });
  return { ciel, lueur, D: [X, Z, Y], d: [x2, z2, y2], o, t: [1 / (X * c), 1 / (Y * c), 1 / (Z * c)], c };
}
