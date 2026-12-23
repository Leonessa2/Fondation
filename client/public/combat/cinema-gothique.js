// D1706 : le gothique français de la Fondation, en métal et en lumière : l'ogive, la flèche, l'arc-boutant, la rosace, le vitrail d'énergie.
// Ni pierre, ni créneaux, ni moulures plaquées : chaque pièce porte ou éclaire. L'emblème est la fleur de lys, symbole de Preda.
// Matière en plus : 22 vitrail (des panneaux de lumière froide sertis de métal, voir MACHINE_F).
import { T, add, cycle, ngone, nrm, sur } from './cinema-atelier.js';

const VITRAIL = 22, LUM = 7;
/** Un ruban à arête : S : [x, y, demi-largeur] le long d'une courbe du plan ; une facette de chaque côté de l'arête, haute de e. */
const petale = (m, S, z, e, mat) => m.peau(S.map(([x, y, w], i) => { const a = S[Math.max(0, i - 1)], b = S[Math.min(S.length - 1, i + 1)], l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1, n = [-(b[1] - a[1]) / l, (b[0] - a[0]) / l]; return [[x + n[0] * w, y + n[1] * w, z], [x, y, z + e * Math.min(1, w * 9)], [x - n[0] * w, y - n[1] * w, z]]; }), mat, { vif: .9 });
const COEUR = [[0, -.14, .070], [0, .04, .100], [0, .24, .205], [0, .42, .250], [0, .60, .205], [0, .80, .100], [0, 1.0, .004]], AILE = [[.095, -.14, .050], [.16, .06, .085], [.31, .27, .125], [.53, .365, .140], [.72, .27, .120], [.79, .09, .080], [.74, -.05, .040], [.66, -.09, .006]];
const PIED = [[0, -.27, .060], [0, -.44, .095], [0, -.62, .055], [0, -.80, .004]], GRIFFE = [[.085, -.27, .042], [.145, -.40, .064], [.27, -.49, .048], [.39, -.47, .004]];
// l'aile d'un petit fleuron, vu de loin : plus ronde et plus épaisse, pour rester une fleur et non une antenne
const AILE_P = [[.09, -.13, .070], [.20, .16, .115], [.42, .43, .160], [.66, .41, .150], [.80, .18, .105], [.74, -.04, .030]], COEUR_P = [[0, -.14, .10], [0, .16, .20], [0, .42, .29], [0, .72, .17], [0, 1.06, .004]];
/** La fleur de lys, à plat : k demi-hauteur, z le plan. fin = 0 : la même silhouette avec moitié moins de facettes. */
export const lys = (m, k, z, mat, fin = 1) => {
  const L = (S, s = 1) => S.filter((_, i) => fin || i === S.length - 1 || i % 2 === 0).map(([x, y, w]) => [x * k * s, y * k, w * k]), e = k * .13;
  petale(m, L(COEUR), z, e, mat); petale(m, L(PIED), z, e, mat); T.forEach((s) => { petale(m, L(AILE, s), z, e, mat); petale(m, L(GRIFFE, s), z, e, mat); });
  m.boite([0, -.205 * k, z + e * .35], [.36 * k, .060 * k, e * .75], mat, { b: k * .015 });
};
/** Le fleuron : la fleur de lys en volume, au bout d'une flèche ; n pétales autour d'un fer de lance. y : son pied, k : sa taille. */
export const fleuron = (m, y, k, mat, { n = 4, fin = 1, coeur = mat } = {}) => {
  const Y = (v) => y + (v + .20) * k;
  m.peau((fin ? COEUR : COEUR_P).map(([, v, w]) => ngone(fin ? 8 : 4, Math.max(.003, w * .9) * k, .3927).map(([a, b]) => [a, Y(v), b])), coeur, { vif: .8 });
  cycle(n, (i, a) => m.dans({ a: -a }, () => { const S = fin ? AILE : AILE_P; m.peau(S.map(([x, v, w], j) => { const p = S[Math.max(0, j - 1)], q = S[Math.min(S.length - 1, j + 1)], l = Math.hypot(q[0] - p[0], q[1] - p[1]) || 1, nx = -(q[1] - p[1]) / l, ny = (q[0] - p[0]) / l, e = fin ? .040 + w * .30 : .045 + w * .50; return [[x * k, Y(v), -w * k], [(x + nx * e) * k, Y(v + ny * e), 0], [x * k, Y(v), w * k], [(x - nx * e * .6) * k, Y(v - ny * e * .6), 0]]; }), mat, { vif: .8 }); }));
  m.dalle(ngone(8, .19 * k, .3927), Y(-.27), Y(-.14), mat, { b: .02 * k });
};

/** Une ogive : le tracé [x, y] du pied droit au pied gauche ; w demi-ouverture, h hauteur de l'arc au-dessus des naissances. */
export const ogive = (w, h, n = 5) => { const R = (w * w + h * h) / (2 * w), c = w - R, t = Math.atan2(h, -c), D = Array.from({ length: n + 1 }, (_, i) => [c + R * Math.cos((t * i) / n), R * Math.sin((t * i) / n)]); return [...D, ...D.slice(0, n).reverse().map(([x, y]) => [-x, y])]; };
/** Le contour d'une baie : deux jambages, une ogive. H : hauteur des jambages. */
const contour = (w, H, h, n) => [[w, 0], ...ogive(w, h, n).map(([x, y]) => [x, y + H]), [-w, 0]];
/** Une bande de métal qui suit un tracé, de z0 à z1, large de e vers le dehors. */
export const arceau = (m, P, e, z0, z1, mat, ferme = 0) => { const l = P.length, R = P.map(([x, y], i) => { const a = ferme ? P[(i + l - 1) % l] : P[Math.max(0, i - 1)], b = ferme ? P[(i + 1) % l] : P[Math.min(l - 1, i + 1)], u = nrm([x - a[0], y - a[1], 0]), v = nrm([b[0] - x, b[1] - y, 0]), t = nrm(add(u, v)), k = 1 / Math.max(.45, Math.abs(t[0] * (Math.hypot(...u) ? u[0] : v[0]) + t[1] * (Math.hypot(...u) ? u[1] : v[1]))), n = [t[1] * e * k, -t[0] * e * k]; return [[x, y, z0], [x, y, z1], [x + n[0], y + n[1], z1 - (z1 - z0) * .35], [x + n[0], y + n[1], z0]]; }); if (ferme) R.push(R[0]); m.peau(R, mat, { vif: .9, bouts: ferme ? [0, 0] : [1, 1] }); };
/** Une baie en ogive, dessinée sur un plan (voir sur) : vitrail, cadre, meneaux et un œil au sommet. n : facettes de l'arc. */
export const baie = (m, w, H, h, { mat = 13, verre = VITRAIL, e = w * .22, z = e * .8, n = 4, meneaux = 1, oeil = 1, fond = 0 } = {}) => {
  const C = contour(w, H, h, n); m.face(C.map(([x, y]) => [x, y, fond]), verre); arceau(m, C, e, -e * .2, z, mat);
  if (meneaux) for (let i = 1; i <= meneaux; i++) { const x = -w + (2 * w * i) / (meneaux + 1); m.boite([x, (H + h * .10) / 2, fond + z * .35], [w * .045 + e * .10, (H + h * .10) / 2, z * .35], mat, { b: 0 }); }
  if (oeil) { const r = Math.min(w * .42, h * .30), P = Array.from({ length: 10 }, (_, i) => { const a = -(i / 10) * Math.PI * 2; return [Math.cos(a) * r, H + h * .36 + Math.sin(a) * r]; }); arceau(m, P, e * .38, fond, fond + z * .7, mat, 1); }
};
/** Un gâble : le fronton aigu qui coiffe une baie, son arête de lumière, son lys. w demi-largeur, h hauteur, posé en y. */
export const gable = (m, w, h, y, { mat = 5, bord = 13, z = w * .16, fleur = 0, e = w * .11 } = {}) => {
  m.profil([[-w, y], [w, y], [0, y + h]], -z, z * .25, mat, { b: 0 }); T.forEach((s) => { const l = Math.hypot(w, h); m.boite([s * w * .5, y + h * .5, 0], [l * .515, e * .5, z * 1.05], bord, { b: e * .12, i: -s * Math.atan2(h, w) }); }); if (fleur) lysA(m, 0, y + h * .33, w * .26, z * .28, bord);
};
const lysA = (m, x, y, k, z, mat) => { const av = m.m; m.m = (p) => { const q = [p[0] + x, p[1] + y, p[2]]; return av ? av(q) : q; }; lys(m, k, z, mat, 0); m.m = av; };
/** Un pinacle : un fût carré, quatre gâbles, une aiguille. r demi-largeur, h hauteur, posé en [x, y, z]. */
export const pinacle = (m, [x, y, z], r, h, { mat = 5, pointe = 13, lum = 0, n = 4 } = {}) => m.dans({ p: [x, y, z] }, () => {
  const c = ngone(n, r * (n === 4 ? 1.35 : 1), Math.PI / n); m.dalle(c, 0, h * .42, mat, { b: r * .12, k: .90 }); m.dalle(ngone(n, r * (n === 4 ? 1.62 : 1.2), Math.PI / n), h * .40, h * .455, pointe, { b: 0, k: .92 }); if (lum) m.dalle(ngone(n, r * 1.18, Math.PI / n), h * .455, h * .475, LUM, { b: 0 });
  m.dalle(ngone(n, r * 1.22, Math.PI / n), h * .455, h, pointe, { b: 0, k: .03 });
});
/** Une flèche : une aiguille à n pans, ses arêtes à crochets, ses lucarnes, ses anneaux de lumière, son fleuron. Posée en y. */
export const fleche = (m, r, h, y = 0, { n = 8, mat = 5, arete = 13, crochets = 5, lucarnes = 4, anneaux = [.30, .62], fleur = 1, a0 = Math.PI / n, ajour = 0 } = {}) => {
  const k = (t) => 1 - t * .965; m.dalle(ngone(n, r, a0), y, y + h, mat, { b: 0, k: .035 });
  cycle(n, (i, a) => m.dans({ a: -a - a0 }, () => { m.profil([[r * .93, y], [r * 1.06, y], [r * .055, y + h], [r * .02, y + h]], -r * .035, r * .035, arete, { b: 0 }); for (let c = 1; c <= crochets; c++) { const t = c / (crochets + 1.2), x = r * k(t), s = r * (.13 - .06 * t); m.profil([[x, y + h * t - s * .7], [x + s * 1.5, y + h * t + s * .9], [x, y + h * t + s * .5]], -s * .22, s * .22, arete, { b: 0 }); } }));
  anneaux.forEach((t) => m.dalle(ngone(n, r * k(t) * 1.015, a0), y + h * t, y + h * t + r * .07, LUM, { b: 0 }));
  if (lucarnes) cycle(lucarnes, (i, a) => m.dans({ a: -a }, () => { const w = r * .24, x = r * .80; m.profil([[x - r * .55, y], [x + r * .20, y], [x + r * .20, y + r * .62], [x - r * .55, y + r * .62]], -w, w, mat, { b: 0 }); m.dans({ p: [x + r * .205, y, 0], a: Math.PI / 2 }, () => baie(m, w * .55, r * .34, r * .24, { n: 2, meneaux: 0, oeil: 0, e: w * .16, mat: arete })); m.solide([[x - r * .55, y + r * .60, -w * 1.2], [x + r * .26, y + r * .60, -w * 1.2], [x + r * .26, y + r * .60, w * 1.2], [x - r * .55, y + r * .60, w * 1.2], [x + r * .26, y + r * 1.22, 0], [x - r * .55, y + r * 1.22, 0]], [[0, 1, 2, 3], [3, 2, 4, 5], [1, 0, 5, 4], [1, 4, 2], [0, 3, 5]], arete, 0); }));
  if (fleur) fleuron(m, y + h * .975, r * .74 * fleur, arete, { fin: 0 });
};
/** Un arc-boutant, dans le plan [x, y] : de la culée [x0, y0] au mur [x1, y1]. Dessus droit, dessous en quart d'arc ; un filet de lumière sur le rampant. */
export const arcboutant = (m, [x0, y0], [x1, y1], e, w, mat = 13, { creux = .80, n = 6, lum = 1 } = {}) => {
  const L = Array.from({ length: n + 1 }, (_, i) => { const a = (i / n) * Math.PI / 2, u = 1 - Math.cos(a), x = x0 + (x1 - x0) * u, ht = y0 + (y1 - y0) * u; return [x, y0 - Math.abs(x1 - x0) * creux + (y1 - e - y0 + Math.abs(x1 - x0) * creux) * Math.sin(a), ht]; });
  m.peau(L.map(([x, b, t]) => [[x, Math.min(b, t - e * .8), -w], [x, t, -w], [x, t, w], [x, Math.min(b, t - e * .8), w]]), mat, { vif: .9 });
  const l = Math.hypot(x1 - x0, y1 - y0), an = Math.atan2(y1 - y0, x1 - x0); m.boite([(x0 + x1) / 2, (y0 + y1) / 2 + e * .12, 0], [l / 2, e * .20, w * 1.35], 6, { b: 0, i: an }); if (lum) m.boite([(x0 + x1) / 2, (y0 + y1) / 2 + e * .36, 0], [l * .47, e * .07, w * .55], LUM, { b: 0, i: an });
};
/** Une rosace, sur un plan : le vitrail rond, deux cercles, n rayons et leurs lobes. */
export const rosace = (m, R, { n = 12, mat = 13, e = R * .12, z = R * .12, lobes = 1, fleur = 1, fond = 0 } = {}) => {
  const C = (r, k = 28) => Array.from({ length: k }, (_, i) => { const a = -(i / k) * Math.PI * 2; return [Math.cos(a) * r, Math.sin(a) * r]; }); m.face(C(R).reverse().map(([x, y]) => [x, y, fond]), VITRAIL);
  arceau(m, C(R), e, -e * .2, z, mat, 1); arceau(m, C(R * .33, 16), e * .45, fond, z * .8, mat, 1);
  cycle(n, (i, a) => { const r0 = R * .36, r1 = R * (lobes ? .74 : 1); m.boite([Math.cos(a) * (r0 + r1) / 2, Math.sin(a) * (r0 + r1) / 2, fond + z * .3], [(r1 - r0) / 2, R * .016, z * .3], mat, { b: 0, i: a }); if (lobes) { const b = a + Math.PI / n, rl = Math.sin(Math.PI / n) * R * .80, cx = Math.cos(b) * R * .80, cy = Math.sin(b) * R * .80; arceau(m, C(rl * .80, 8).map(([x, y]) => [x + cx, y + cy]), rl * .18, fond, z * .6, mat, 1); } });
  if (fleur) lys(m, R * .27, fond + z * .35, mat, R > .06 ? 1 : 0);
};
/** Un comble à la française, en anneau : un toit raide de métal sombre, son faîtage à crochets, ses lucarnes. De r0 à r1, d'angle a ± da, posé en y, haut de h. */
export const comble = (m, r0, r1, a, da, y, h, { n = 3, mat = 6, bord = 13, lucarnes = 1 } = {}) => { const p = (r, t, v) => [Math.cos(t) * r, v, Math.sin(t) * r], rm = (r0 + r1) / 2; for (let i = 0; i < n; i++) { const u = a - da + (2 * da * i) / n, v = a - da + (2 * da * (i + 1)) / n; m.solide([p(r0, u, y), p(r1, u, y), p(r1, v, y), p(r0, v, y), p(rm - h * .08, u, y + h), p(rm + h * .08, u, y + h), p(rm + h * .08, v, y + h), p(rm - h * .08, v, y + h)], [[0, 1, 2, 3], [7, 6, 5, 4], ...[0, 1, 2, 3].map((k) => { const j = (k + 1) % 4; return [k, k + 4, j + 4, j]; })], mat, h * .02);
    const c = (u + v) / 2, l = (rm * (v - u)) / 2; m.dans({ a: -c }, () => { m.boite([rm, y + h + h * .02, 0], [h * .10, h * .035, l], bord, { b: 0 }); for (let q = -2; q <= 2; q++) m.dalle(ngone(4, h * .045).map(([X, Z]) => [X + rm, Z + (q * l) / 2.4]), y + h, y + h * 1.20, bord, { b: 0, k: .05, c: [rm, (q * l) / 2.4] }); if (lucarnes) lucarne(m, (rm + r1) / 2 + h * .04, y + h * .06, l * .26, h * .72, mat, bord); }); } };
/** Une lucarne : un petit pignon vitré qui sort du toit, tourné vers x. */
export const lucarne = (m, x, y, w, h, mat = 6, bord = 13) => sur(m, [x, y, 0], [1, 0, 0], () => { m.profil([[-w, 0], [w, 0], [w, h * .52], [0, h], [-w, h * .52]], -h * .55, 0, mat, { b: 0 }); baie(m, w * .55, h * .28, h * .26, { n: 2, meneaux: 0, oeil: 0, e: w * .20, z: w * .20, mat: bord, fond: .0004 }); T.forEach((s) => m.boite([s * w * .52, h * .77, -h * .10], [Math.hypot(w, h * .48) * .56, h * .035, h * .16], bord, { b: 0, i: -s * Math.atan2(h * .48, w) })); });
/** Des tuyaux d'orgue : l'échappement des engins ; du plus court au plus long, biseautés. P : [x, z, hauteur], posés en y, couchés de i. */
export const orgue = (m, P, y, r, i = .16, mat = 13) => P.forEach(([x, z, h]) => m.dans({ p: [x, y, z], i }, () => { m.cyl([0, 0, 0], [0, h, 0], r, r * .94, 12, 6, { bi: 0 }); m.cyl([0, h * .55, 0], [0, h * .55 + r * .5, 0], r * 1.22, r * 1.22, 12, mat, { bi: 0 }); m.cyl([0, h - r * .3, 0], [0, h + r * .5, 0], r * 1.18, r * 1.18, 12, mat, { bi: 0 }); m.cyl([0, h + r * .5, 0], [0, h + r * .53, 0], r * .8, r * .8, 12, 11, { bi: 0 }); }));
/** Une arête de métal le long d'une pièce d'armure. P : points ; f : vers dehors ; s : de côté ; e : relief, w : demi-largeur. */
export const arete = (m, P, f, s, e, w, mat) => m.peau(P.map((p, i) => { const k = i === 0 || i === P.length - 1 ? .25 : 1; return [add(p, f, e * k), add(p, s, w * k), add(p, f, -e), add(p, s, -w * k)]; }), mat, { vif: .9 });
/** L'écu : le bouclier français, pointe en bas ; son bord et son champ. k demi-hauteur. */
export const ecu = (m, k, z, champ, bord, prof = k * .10) => { const P = [[-.80, .92], [.80, .92], [.80, .05], [.62, -.45], [.30, -.82], [0, -1.02], [-.30, -.82], [-.62, -.45], [-.80, .05]], q = (s) => P.map(([x, y]) => [x * k * s, y * k * s]); m.profil(q(1), z - prof, z + k * .06, bord, { b: k * .05 }); m.profil(q(.84), z + k * .04, z + k * .11, champ, { b: k * .03 }); };
