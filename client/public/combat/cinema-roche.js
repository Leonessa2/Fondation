// D1738 : la roche en place. Un massif n'est pas une peau tendue sur des anneaux : c'est un empilement de bancs, plus ou moins durs, que des cassures
// verticales débitent en blocs. On fait donc comme la nature : un plan de cassures, des bancs, puis chaque bloc, cassé à sa façon.
import { Atelier, hasard } from './cinema-atelier.js';

const pince = (v) => Math.max(0, Math.min(1, v)), aire = (L) => L.reduce((s, a, i) => { const b = L[(i + 1) % L.length]; return s + a[0] * b[1] - b[0] * a[1]; }, 0) / 2;
/** Un polygone, coupé par la droite n·p = d (on garde le côté n·p <= d). */
const coupe = (L, nx, ny, d) => { const R = []; L.forEach((a, i) => { const b = L[(i + 1) % L.length], u = a[0] * nx + a[1] * ny - d, v = b[0] * nx + b[1] * ny - d; if (u <= 0) R.push(a); if (u < 0 !== v < 0 && Math.abs(u - v) > 1e-9) { const t = u / (u - v); R.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]); } }); return R; };
/** Ses coins, abattus de k. */
const ebarbe = (L, k, r) => L.flatMap((p, i) => { const a = L[(i + L.length - 1) % L.length], b = L[(i + 1) % L.length], v = (q) => { const x = q[0] - p[0], y = q[1] - p[1], l = Math.hypot(x, y) || 1, t = Math.min(k * (.5 + r()), l * .32) / l; return [p[0] + x * t, p[1] + y * t]; }; return [v(a), v(b)]; });

/** Un bloc : L son plan [x, z], de y0 à y1. Sa paroi est faite d'éclats : tous les dixièmes environ, une cassure la déplace, parfois une marche la fait reculer ;
 *  pente : son dessus penché [px, pz] ; fruit : ce qu'il perd en montant ; e : ses arêtes abattues. */
const bloc = (m, L, y0, y1, r, mat, { pente = [0, 0], fruit = .05, e = .010, casse = .012, pas = .095 } = {}) => {
  const n = L.length, c = [0, 1].map((k) => L.reduce((s, p) => s + p[k], 0) / n), h = y1 - y0, li = Atelier.leger, ra = Math.sqrt(Math.abs(aire(L)) / Math.PI) || .05, tire = () => L.map(() => (r() - .5) * 2);
  let J = tire(); const A = (q, y, j, co = 0) => L.map((p, i) => { const x = p[0] - c[0], z = p[1] - c[1], l = Math.hypot(x, z) || 1, s = q + (j * J[i]) / l; return [c[0] + x * s, y + (pente[0] * x + pente[1] * z) * pince((y - y0) / h) + co * J[i], c[1] + z * s]; });
  if (li) return m.peau([A(1, y0, 0), A(1 - fruit, y1, casse * .5)], mat, { bouts: [0, 1], vif: .86 });
  const N = Math.max(1, Math.round(h / pas)), R = [A(1, y0, casse * .5)]; let q = 1; for (let i = 1; i < N; i++) { const y = y0 + (h * (i + (r() - .5) * .7)) / N, ma = r() < .55 ? .012 + r() * .022 : 0; if (ma) R.push(A(q, y - .004, casse)); J = J.map((v) => (r() < .6 ? (r() - .5) * 2 : v)); q -= fruit / N + ma / ra * .5; R.push(A(q, y + (ma ? .006 : 0), casse, casse * .5)); }
  q -= fruit / N; R.push(A(q, y1 - e, casse, casse * .4)); R.push(A(q * (1 - e / ra), y1, casse * .8, casse * .3)); m.peau(R, mat, { bouts: [0, 1], vif: .84 });
};
/** Un bloc éboulé, de demi-taille k, couché comme il est tombé. */
const eboule = (m, x, z, k, a, i, r, mat) => m.dans({ p: [x, k * .22, z], a, i }, () => { const n = 6 + ((r() * 3) | 0), L = Array.from({ length: n }, (_, j) => { const w = ((j + (r() - .5) * .6) / n) * Math.PI * 2, q = k * (.80 + r() * .35); return [Math.cos(w) * q * 1.12, Math.sin(w) * q * .80]; }), h = k * (.55 + r() * .35); bloc(m, L, -h * .85, h * .85, r, mat, { fruit: .16 + r() * .12, e: k * .16, casse: k * .14, pente: [(r() - .5) * .3, (r() - .5) * .3] }); });

/** Un massif. B : ses buttes, [angle en degrés, rayon, demi-largeur, demi-épaisseur, hauteur, avancée du sommet vers le centre, 1 si son sommet est plat] ; E : les blocs éboulés,
 *  [x, z, taille, tour, bascule] ; g : le tirage ; c : la largeur d'une colonne ; mat : la matière. Rend de quoi poser quelque chose au sommet : (x, z) => hauteur. */
export function massif(m, B, E, { g = 5, c = .150, mat = 28 } = {}) {
  const r = hasard(g), T = []; if (Atelier.leger) c *= 1.25;
  for (const [d, R, l, w, h, av = 0, plat = 0] of B) {
    const a = (d * Math.PI) / 180, bx = Math.cos(a), bz = Math.sin(a), c1 = h < .5 ? c * .78 : c, n = Math.max(1, Math.round((2 * l) / c1)), k = Math.max(1, Math.round((2 * w) / c1)), P = []; for (let i = 0; i < n; i++) for (let j = 0; j < k; j++) P.push([-l + ((i + .5 + (r() - .5) * .72) * 2 * l) / n, -w + ((j + .5 + (r() - .5) * .72) * 2 * w) / k]);
    // les bancs de cette butte : leurs hauteurs, et s'ils résistent (en saillie) ou non (en retrait)
    const Y = [-.05]; for (let y = .12 + r() * .10; y < h + .3; y += .11 + r() * .16) Y.push(y); const dur = Y.map((_, i) => (i ? (r() - .5) * .050 : .04));
    P.forEach((p, i) => { let L = Array.from({ length: 10 }, (_, q) => { const s = (q / 10) * Math.PI * 2 + .3, e = (v) => Math.sign(v) * Math.abs(v) ** .62; return [e(Math.cos(s)) * l * (.96 + r() * .14), e(Math.sin(s)) * w * (.96 + r() * .14)]; }); P.forEach((q, j) => { if (j === i || L.length < 3) return; const x = q[0] - p[0], z = q[1] - p[1], o = Math.hypot(x, z); L = coupe(L, x / o, z / o, ((q[0] ** 2 + q[1] ** 2 - p[0] ** 2 - p[1] ** 2) / 2) / o - .0015); }); if (L.length < 3 || Math.abs(aire(L)) < .0012) return;
      L = L.filter((q, s) => { const o = L[(s + 1) % L.length]; return Math.hypot(q[0] - o[0], q[1] - o[1]) > .018; }); if (L.length < 3) return; L = ebarbe(L, .034, r); const bord = Math.min(1, Math.hypot(p[0] / l, p[1] / w)), ra = Math.sqrt(Math.abs(aire(L)) / Math.PI), H = h * (1 - (plat ? .10 : .62) * bord ** 1.5 * r() ** .8) * (plat ? .98 + r() * .02 : .95 + r() * .08) * (.40 + .60 * pince((ra - .030) / .028));
      let bo = 0; for (let j = 0, j1; j + 1 < Y.length && Y[j] < H; j = j1) { j1 = j + 1; while (j1 + 1 < Y.length && Y[j1] < H && r() < .58) j1++; const fin = Y[j1] > H - .06, y1 = fin ? H : Y[j1], u = pince(((Y[j] + y1) / 2) / h), s = (1 - .15 * u) * (1 + dur[j] * .6), ec = 1.01 + dur[j] + (r() - .5) * .06, sx = (r() - .5) * .012, sz = (r() - .5) * .012 - av * u * Math.sqrt(u), G = L.map(([x, z]) => { const X = (p[0] + (x - p[0]) * ec) * s + sx, Z = (p[1] + (z - p[1]) * ec) * s + sz + R; return [-bz * X + bx * Z, bx * X + bz * Z]; });
        bloc(m, G, Y[j] - .012, y1, r, mat, { pente: fin ? [(r() - .5) * .26, (r() - .5) * .26] : [0, 0], fruit: .02 + r() * .05, e: fin ? .016 : .007, casse: .013 }); bo = G; if (fin) { T.push([bo, y1]); break; } } });
    // son cœur, pour qu'on ne voie pas au travers des cassures
    { const L = Array.from({ length: 8 }, (_, q) => { const s = (q / 8) * Math.PI * 2 + .39, u = Math.cos(s) * l * .78, v = Math.sin(s) * w * .78 + R; return [-bz * u + bx * v, bx * u + bz * v]; }); if (h > .3) m.peau([L.map(([x, z]) => [x, -.05, z]), L.map(([x, z]) => [x - bx * av * .35, h * (plat ? .90 : .58), z - bz * av * .35])], mat, { bouts: [0, 1] }); }
    // ce qui en est tombé, au pied
    for (let i = 0, q = Atelier.leger ? 4 : 9; i < q; i++) { const s = r() * Math.PI * 2, k2 = .016 + r() ** 2 * .050, x = Math.cos(s) * (l + .02 + r() * .07), z = R + Math.sin(s) * (w + .02 + r() * .07); eboule(m, -bz * x + bx * z, bx * x + bz * z, k2, r() * 6.3, (r() - .5) * .7, r, mat); }
  }
  for (const [x, z, k, a, i] of E) eboule(m, x, z, k * 1.15, a, i, r, mat);
  const dans = (L, x, z) => { let o = 0; L.forEach((a, i) => { const b = L[(i + 1) % L.length]; if (a[1] > z !== b[1] > z && x < ((b[0] - a[0]) * (z - a[1])) / (b[1] - a[1]) + a[0]) o ^= 1; }); return o; };
  return (x, z, q = .05) => { let h = 0; for (const [u, v] of [[0, 0], [q, 0], [-q, 0], [0, q], [0, -q]]) for (const [L, y] of T) if (dans(L, x + u, z + v)) h = Math.max(h, y); return h; };
}
