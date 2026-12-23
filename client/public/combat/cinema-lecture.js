// D1710 : lit les modèles de m3/*.bin. Un modèle tient en deux fichiers : <nom>.bin (la forme légère, de près et de loin, et les gestes),
// puis <nom>_haut.bin (les points et les triangles en plus de la forme fine), que les petits appareils ne demandent jamais.
// Chaque colonne est rangée en écarts d'un point au suivant, octets faibles puis forts : le brotli du serveur les réduit bien mieux.
// L'écriture est dans outils/modeles3d/compact.mjs.
const dz = (z) => (z >>> 1) ^ -(z & 1);
function tete(b) { const l = new DataView(b).getUint32(0, true), t = JSON.parse(new TextDecoder().decode(new Uint8Array(b, 4, l))), O = new Uint8Array(b); let o = 4 + l; return { t, plan: (n) => { const s = O.subarray(o, o + n); o += n; return s; } }; }
/** Les colonnes d'un point de 20 octets : [où, octets, décalage perdu à l'écriture, signé]. */
export const COLONNES = [[0, 2, 2, 1], [2, 2, 2, 1], [4, 2, 2, 1], [6, 1, 0, 0], [8, 1, 0, 1], [9, 1, 0, 1], [10, 1, 0, 1], [11, 1, 2, 1], [12, 1, 2, 0], [13, 1, 2, 0], [14, 1, 2, 0], [15, 1, 0, 0], [16, 1, 0, 0], [17, 1, 0, 0], [18, 1, 3, 0]];
function points(plan, V, de, n) {
  const D = new DataView(V.buffer); for (const [o, oc, s, signe] of COLONNES) { const A = plan(n), B = oc > 1 ? plan(n) : null, m = 255 >> s; let v = 0;
    for (let i = 0, p = de * 20 + o; i < n; i++, p += 20) { v += dz(A[i] | (B ? B[i] << 8 : 0)); if (oc < 2) v = signe ? (v << 24) >> 24 : v & 255; if (oc > 1) D.setInt16(p, Math.max(-32767, Math.min(32767, v << s)), true); else if (signe) V[p] = v << s; else V[p] = s ? Math.round((v * 255) / m) : v; } }
}
function triangles(plan, n, T, nb) { // les deux familles de points (forme légère, puis fine) ont chacune leur compteur
  const L = new T(n), C = [0, 1, 2].map(() => [plan(n / 3), plan(n / 3), plan(n / 3)]), h = [0, nb]; for (let i = 0; i < n; i++) { const k = (i / 3) | 0, c = C[i % 3], z = c[0][k] | (c[1][k] << 8) | (c[2][k] << 16), f = nb ? z & 1 : 0, v = h[f] - dz(nb ? z >>> 1 : z); L[i] = v; if (v >= h[f]) h[f] = v + 1; } return L;
}
function gestes(plan, { n, total }, q) { const c = n * 12, F = new Float32Array(c * total), A = plan(F.length), B = plan(F.length); for (let k = 0, i = 0; k < c; k++) { let v = 0; for (let f = 0; f < total; f++, i++) { v += dz(A[i] | (B[i] << 8)); F[f * c + k] = v / q; } } return F; }
/** Le relief d'un lieu (m3/sol_<id>.bin, écrit par emballe.py) : deux grilles de hauteurs et la carte de l'eau. */
export function relief(b) {
  const O = new Uint8Array(b); let o = 0; const grille = (n, m) => { const N = n * m, A = new Int16Array(N); for (let j = 0, k = 0; j < m; j++) { let v = 0; for (let i = 0; i < n; i++, k++) { const z = O[o + k] | (O[o + N + k] << 8); v += (z >>> 1) ^ -(z & 1); A[k] = j ? v + A[k - n] : v; } } o += N * 2; // un écart au voisin prévu, c'est la somme de la ligne ajoutée à celle du dessus
    for (let k = 0; k < N; k++) A[k] *= 2; return A; };
  const A = grille(560, 400), B = grille(520, 330), eau = new Uint8Array(560 * 400); for (let k = 0, v = 0; k < eau.length; k++) eau[k] = v += O[o + k]; return { A, B, eau };
}
/** a : le contenu de <nom>.bin ; b : celui de <nom>_haut.bin, ou rien. Rend V, I (le plus fin), K (forme légère de près), J (de loin), F (gestes). */
export function deplie(a, b) {
  const { t, plan } = tete(a), { nb, nv } = t, T = nv > 65535 && b ? Uint32Array : nb > 65535 ? Uint32Array : Uint16Array, V = new Uint8Array((b ? nv : nb) * 20), r = { mil: t.mil, dem: t.dem, os: t.os, nv: b ? nv : nb, V };
  if (nb) { points(plan, V, 0, nb); r.K = triangles(plan, t.moyen, T, 0); r.J = triangles(plan, t.bas, T, 0); } if (t.os) r.F = gestes(plan, t.os, t.q);
  if (b) { const h = tete(b); points(h.plan, V, nb, nv - nb); r.I = triangles(h.plan, t.haut, T, nb); } else r.I = r.K; return r;
}
