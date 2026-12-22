// D1486 : les infrastructures de l'État dans le replay. Chacune se lit à sa fonction : la mine descend et remonte le minerai, la
// raffinerie distille, l'usine presse des obus et les stocke à l'écart, les résidences s'empilent autour d'une place, l'arsenal
// abrite des blindés, le fort est bas et tout en canons. Repère : l'assaillant arrive de -x ; rayon des ouvrages : 1,35 environ.
import { Atelier, T, cycle, hasard, ngone } from './cinema-atelier.js';

/* ------------------------------------------------------------------ pièces communes */
/** Une conduite le long de points, avec un collier à chaque coude. */
const tuyau = (m, P, r, mat = 13, n = 10) => { for (let i = 0; i < P.length - 1; i++) { m.cyl(P[i], P[i + 1], r, r, n, mat, { bi: 0 }); if (i) boule(m, P[i], r * 1.12, mat, 8); } [P[0], P[P.length - 1]].forEach((p, i) => { const q = P[i ? P.length - 2 : 1], l = Math.hypot(q[0] - p[0], q[1] - p[1], q[2] - p[2]) || 1, e = q.map((v, k) => p[k] + ((v - p[k]) / l) * r * .9); m.cyl(p, e, r * 1.45, r * 1.45, n, 6, { bi: .1 }); }); };
/** Une sphère. */
const boule = (m, [x, y, z], r, mat, n = 20) => { const J = Math.max(4, n >> 1); return m.peau(Array.from({ length: J + 1 }, (_, j) => { const a = -Math.PI / 2 + (j / J) * Math.PI, c = Math.max(.02, Math.cos(a)) * r, h = Math.sin(a) * r; return Array.from({ length: n }, (_, i) => { const t = (i / n) * Math.PI * 2; return [x + Math.cos(t) * c, y + h, z + Math.sin(t) * c]; }); }), mat, { vif: .3 }); };
/** Une poutre en treillis de a à b : quatre membrures et leurs diagonales ; w0, w1 : demi-largeurs aux bouts. */
const treillis = (m, a, b, w0, w1, n, r = .006, mat = 6) => {
  const d = b.map((v, i) => v - a[i]), l = Math.hypot(...d), u = d.map((v) => v / l), v = Math.abs(u[1]) > .9 ? [1, 0, 0] : [0, 1, 0], cr = (p, q) => [p[1] * q[2] - p[2] * q[1], p[2] * q[0] - p[0] * q[2], p[0] * q[1] - p[1] * q[0]], nr = (p) => { const k = Math.hypot(...p); return p.map((x) => x / k); }, s = nr(cr(u, v)), t = cr(s, u);
  const co = (k, i) => { const w = w0 + (w1 - w0) * k, [p, q] = [[1, 1], [1, -1], [-1, -1], [-1, 1]][i % 4]; return a.map((x, j) => x + d[j] * k + s[j] * w * p + t[j] * w * q); };
  for (let i = 0; i < 4; i++) { m.cyl(co(0, i), co(1, i), r, r, 6, mat, { bi: 0 }); for (let k = 0; k < n; k++) { const e = (k + i) % 2; m.cyl(co(k / n, i + e), co((k + 1) / n, i + 1 - e), r * .55, r * .55, 5, mat, { bi: 0 }); } for (let k = 1; k < n; k++) m.cyl(co(k / n, i), co(k / n, i + 1), r * .55, r * .55, 5, mat, { bi: 0 }); }
};
/** Une galerie de convoyeur fermée, sur ses béquilles : ce qui relie deux ateliers. */
const galerie = (m, a, b, w = .045, { appuis = 2, sol = .02, mat = 13 } = {}) => {
  const d = b.map((v, i) => v - a[i]), L = Math.hypot(d[0], d[2]), l = Math.hypot(...d), an = -Math.atan2(d[2], d[0]), inc = Math.atan2(d[1], L), n = Math.max(3, Math.round(l / .16));
  m.dans({ p: a, a: an, i: inc }, () => { m.boite([l / 2, 0, 0], [l / 2, w * .80, w], mat, { b: w * .16, t: [0, .25] }); m.boite([l / 2, -w * .85, 0], [l / 2, w * .10, w * .70], 6, { b: .002 }); T.forEach((s) => m.boite([l / 2, w * .16, s * w * .90], [l * .47, w * .10, .003], 7, { b: 0 })); for (let i = 0; i <= n; i++) m.boite([(l * i) / n, 0, 0], [.007, w * .94, w * 1.10], 6, { b: .002, t: [0, .22] }); });
  for (let i = 1; i <= appuis; i++) { const k = i / (appuis + 1), p = a.map((v, j) => v + d[j] * k), nx = -d[2] / L, nz = d[0] / L; if (p[1] - sol < .10) continue; T.forEach((s) => m.cyl([p[0] + nx * s * w * 1.9, sol, p[2] + nz * s * w * 1.9], [p[0] + nx * s * w * .7, p[1] - w * .8, p[2] + nz * s * w * .7], .011, .009, 8, 6)); m.boite([p[0], sol + (p[1] - sol) * .45, p[2]], [.007, .006, w * 1.32], 6, { b: 0, a: an }); }
};
/** Une cuve : virole à bandes, toit bombé, échelle, et son trait de lumière. */
const cuve = (m, x, z, r, h, mat = 13) => m.part(h, () => {
  m.cyl([x, 0, z], [x, h, z], r, r, 32, mat, { bi: .03 }); m.cyl([x, h, z], [x, h + r * .16, z], r * .98, r * .30, 32, mat, { bi: 0 }); m.cyl([x, h + r * .15, z], [x, h + r * .26, z], r * .16, r * .14, 12, 6);
  [.04, .36, .68, .97].forEach((k) => m.cyl([x, h * k, z], [x, h * k + .008, z], r * 1.018, r * 1.018, 32, 6, { bi: 0 })); m.cyl([x, h * .80, z], [x, h * .80 + .007, z], r * 1.012, r * 1.012, 32, 7, { bi: 0 });
  cycle(12, (i, a) => m.boite([x + Math.cos(a) * r, h * .5, z + Math.sin(a) * r], [.006, h * .48, .004], 6, { b: 0, a: -a })); const n = 9; for (let i = 0; i < n; i++) { const a = 2.3 + i * .16, y = h * (i + .5) / n; m.boite([x + Math.cos(a) * r * 1.05, y, z + Math.sin(a) * r * 1.05], [r * .07, .004, r * .085], 6, { b: 0, a: -a }); }
});
/** Une clôture basse blindée en anneau, ouverte aux portes (angles), avec ses potelets lumineux. */
const enceinte = (m, r, n, portes, h = .125) => cycle(n, (i, a) => { if (portes.some((p) => Math.abs(((a - p + 9.4248) % 6.2832) - 3.1416) < 3.2 / n)) return; const l = (Math.PI * r) / n; m.dans({ a: -a }, () => { m.profil([[r - .045, -.09], [r + .075, -.09], [r + .040, h * .46], [r - .030, h * .46]], -l * .99, l * .99, 11, { b: .005 }); m.profil([[r - .024, h * .44], [r + .030, h * .44], [r + .012, h], [r - .010, h]], -l * .93, l * .93, i % 2 ? 13 : 5, { b: .005 }); m.boite([r + .029, h * .60, 0], [.003, .0035, l * .72], 7, { b: 0, i: .28 }); m.profil([[r - .05, -.09], [r + .092, -.09], [r + .040, h * .95], [r + .010, h * 1.14], [r - .028, h * 1.14]], l - .013, l + .013, 6, { b: .004 }); }); });
/** Une porte de l'enceinte : deux piles et leur traverse lumineuse. */
const portail = (m, r, a, w = .17, h = .24) => m.dans({ a: -a }, () => { T.forEach((s) => { m.profil([[r - .08, -.08], [r + .09, -.08], [r + .035, h], [r - .05, h]], s * w - .035, s * w + .035, 5, { b: .008 }); m.boite([r + .055, h * .45, s * (w - .036)], [.012, h * .32, .003], 7, { b: 0, i: .2 }); m.boite([r - .006, h + .006, s * w], [.040, .012, .030], 6, { b: .004 }); m.boite([r + .020, h + .004, s * w], [.016, .004, .032], 14, { b: 0 }); m.profil([[r + .030, .02], [r + .078, .02], [r + .040, h * .82], [r + .020, h * .82]], s * w - .020, s * w + .020, 13, { b: .005 }); }); m.boite([r, h * .86, 0], [.030, .020, w], 6, { b: .006 }); m.boite([r + .032, h * .86, 0], [.003, .006, w * .8], 7, { b: 0 }); m.boite([r + .12, .004, 0], [.20, .010, w * .82], 11, { b: .004 }); });
/** Un hangar à voûte : pans de toit en arc, nervures, pignon vitré et porte. p : largeur, h : hauteur, l : longueur, le long de x. */
const voute = (m, l, w, h, { mat = 13, porte = 7, ouvert = 0, n = 5 } = {}) => {
  const A = Array.from({ length: 9 }, (_, i) => { const a = Math.PI * (i / 8); return [Math.cos(a) * w, Math.pow(Math.sin(a), .72) * h]; }), arc = (k) => A.map(([z, y]) => [z * k, y * k]);
  m.peau([-l, l].map((x) => arc(1).map(([z, y]) => [x, y, z])), (i) => (i === 3 || i === 4 ? 6 : mat), { vif: .97 });
  for (let i = 0; i <= n; i++) { const x = -l + (2 * l * i) / n; m.peau([x - .014, x + .014].map((u) => arc(1.045).map(([z, y]) => [u, y, z])), 6, { vif: .9 }); }
  T.forEach((s) => m.boite([0, h * .30, s * w * .985], [l * .93, .006, .004], 7, { b: 0 })); m.boite([0, h * 1.02, 0], [l * .9, .010, w * .10], 6, { b: .003 }); for (let i = 0; i < n; i++) m.boite([-l + (2 * l * (i + .5)) / n, h * 1.05, 0], [l * .10, .018, w * .16], 5, { b: .005 });
  // le pignon côté assaillant : un cadre, une porte à lames, un bandeau
  m.boite([-l - .012, h * .36, 0], [.012, h * .38, w * .66], 6, { b: .006, t: [0, .18] }); m.boite([-l - .024, h * .33, 0], [.006, h * .33, w * .55], ouvert ? 14 : 5, { b: ouvert ? 0 : .003, t: [0, .12] }); if (!ouvert) for (let i = 1; i < 5; i++) m.boite([-l - .031, h * .13 * i, 0], [.003, .003, w * .50], 6, { b: 0 }); m.boite([-l - .022, h * .78, 0], [.006, .007, w * .42], porte, { b: 0 });
};
/** Un bloc technique : volume à pans, bandeau vitré, machines sur le toit. */
const bloc = (m, x, z, X, H, Z, g, { a = 0, mat = 5, vitre = 12, y = 0 } = {}) => m.part(H + y, () => m.dans({ p: [x, y, z], a }, () => { m.boite([0, H / 2, 0], [X, H / 2, Z], mat, { b: Math.min(X, Z) * .10, t: [.07, .07], mh: 11 }); if (vitre) { T.forEach((s) => { m.boite([0, H * .62, s * Z * .955], [X * .78, H * .13, .006], vitre, { b: .002, t: [.02, 0] }); }); T.forEach((s) => m.boite([s * X * .955, H * .62, 0], [.006, H * .13, Z * .74], vitre, { b: .002 })); } m.boite([0, H * .12, 0], [X * 1.03, H * .06, Z * 1.03], 6, { b: .004 }); m.boite([0, H + .006, 0], [X * .90, .012, Z * .90], 6, { b: .003 }); m.pieces([0, H + .014, 0], [X * .8, 0, 0], [0, 0, Z * .8], [0, 1, 0], 7, g, 6, .045, Math.min(X, Z) * .22); }));
/** Des conteneurs empilés. */
const conteneurs = (m, x, z, a, nx, nz, g) => { const r = hasard(g); m.dans({ p: [x, 0, z], a }, () => { for (let i = 0; i < nx; i++) for (let j = 0; j < nz; j++) { const n = 1 + ((r() * 2.6) | 0); for (let k = 0; k < n; k++) { const M = r() < .22 ? 9 : r() < .5 ? 13 : 5; m.boite([i * .118, .022 + k * .042, j * .054], [.054, .020, .022], M, { b: .003 }); for (let q = -2; q <= 2; q++) m.boite([i * .118 + q * .021, .022 + k * .042, j * .054], [.003, .0205, .0232], 6, { b: 0 }); } } }); };
/** Un camion ou un blindé garé : pour l'échelle. */
const gare = (m, x, z, a, char) => m.dans({ p: [x, 0, z], a }, () => { if (char) { T.forEach((s) => m.boite([0, .016, s * .028], [.054, .015, .010], 10, { b: .005 })); m.boite([0, .030, 0], [.052, .012, .026], 5, { b: .004, t: [.12, .10] }); m.boite([-.008, .049, 0], [.026, .009, .018], 13, { b: .003, t: [.2, .15] }); m.cyl([.014, .050, 0], [.074, .052, 0], .0036, .003, 6, 6); } else { m.boite([-.012, .032, 0], [.046, .020, .020], 13, { b: .004 }); m.boite([.050, .026, 0], [.015, .016, .018], 5, { b: .004, t: [.25, .05] }); m.boite([.063, .030, 0], [.003, .006, .014], 8, { b: 0 }); T.forEach((s) => [-.038, -.006, .046].forEach((u) => m.cyl([u, .010, s * .012], [u, .010, s * .022], .010, .010, 10, 10))); } });
/** Le sol de l'ouvrage : une dalle à pans, ses joints et ses marquages. */
const parvis = (m, r, n = 12, a0 = .26) => { m.dalle(ngone(n, r, a0), -.12, .0, 11, { k: .985, b: .012 }); cycle(n, (i, a) => m.dans({ a: -a - a0 }, () => { m.boite([r * .5, .0015, 0], [r * .48, .0015, .0028], 6, { b: 0 }); })); [.45, .82].forEach((k) => cycle(n * 3, (i, a) => { const l = (Math.PI * r * k) / (n * 3); m.boite([Math.cos(a) * r * k, .0015, Math.sin(a) * r * k], [.0025, .0015, l], 6, { b: 0, a: -a }); })); };

/* ------------------------------------------------------------------ la mine */
/** Mine : le chevalement au-dessus du puits, sa machine d'extraction, le concasseur, les trémies de chargement et le terril. */
export function mine() {
  const m = new Atelier(), r = hasard(31);
  parvis(m, 1.36, 11);
  enceinte(m, 1.36, 34, [Math.PI, 1.2]); portail(m, 1.36, Math.PI);
  // le puits : un collier de béton et ses quatre portes de cage
  m.dalle(ngone(8, .30, .3927), 0, .16, 11, { k: .92, b: .012 }); m.dalle(ngone(8, .275, .3927), .16, .20, 5, { k: .96, b: .006, mh: 6 }); m.dalle(ngone(8, .14, .3927), .20, .206, 14, { b: 0 });
  cycle(4, (i, a) => m.dans({ a: -a }, () => { m.boite([.278, .075, 0], [.020, .070, .072], 6, { b: .006, t: [.2, .1] }); m.boite([.300, .066, 0], [.004, .052, .050], i === 2 ? 14 : 5, { b: 0 }); T.forEach((s) => m.boite([.300, .075, s * .062], [.004, .055, .004], 7, { b: 0 })); }));
  // le chevalement : quatre pieds en treillis au-dessus du puits, deux grandes jambes de force vers la machine, deux molettes
  const H = 1.42;
  m.part(H, () => {
    T.forEach((s) => { m.profil([[-.150, .16], [-.095, .16], [-.050, H], [-.085, H]], s * .150 - .016, s * .150 + .016, 5, { b: .006 }); m.profil([[.095, .16], [.150, .16], [.085, H], [.050, H]], s * .150 - .016, s * .150 + .016, 5, { b: .006 });
      m.profil([[.82, .0], [.93, .0], [.13, H * .97], [.06, H * .97]], s * .185 - .022, s * .185 + .022, 13, { b: .008 }); m.boite([.47, H * .49, s * .209], [.40, .005, .003], 7, { b: 0, i: -1.045 });
      for (let k = 0; k < 7; k++) { const y = .30 + k * .155, w = .125 - k * .010; m.cyl([-w, y, s * .150], [w, y + .150, s * .150], .006, .006, 6, 6, { bi: 0 }); m.cyl([w, y, s * .150], [-w, y + .150, s * .150], .006, .006, 6, 6, { bi: 0 }); } });
    for (let k = 0; k < 6; k++) { const y = .34 + k * .18; T.forEach((q) => m.cyl([q * (.120 - k * .010), y, -.150], [q * (.120 - k * .010), y, .150], .007, .007, 6, 6)); }
    for (let k = 1; k < 5; k++) { const t = k / 5; m.cyl([.875 - .78 * t, H * .97 * t, -.185], [.875 - .78 * t, H * .97 * t, .185], .012, .012, 8, 6); }
    // les cages guidées dans leur fût vitré
    m.boite([0, .78, 0], [.052, .58, .082], 12, { b: .008 }); T.forEach((s) => m.boite([-.054, .78, s * .05], [.003, .55, .004], 7, { b: 0 }));
    m.boite([.015, H, 0], [.165, .022, .235], 6, { b: .006 }); m.boite([.015, H + .036, 0], [.150, .014, .220], 5, { b: .004 });
    T.forEach((s) => { const z = s * .085, y = H + .185; m.cyl([.03, y, z - .014], [.03, y, z + .014], .155, .155, 36, 6, { bi: .05 }); m.cyl([.03, y, z - .017], [.03, y, z + .017], .128, .128, 36, 13, { bi: .02 }); m.cyl([.03, y, z - .024], [.03, y, z + .024], .034, .030, 14, 6); cycle(6, (i, a) => m.boite([.03 + Math.cos(a) * .078, y + Math.sin(a) * .078, z], [.052, .007, .020], 6, { b: 0, i: a })); m.profil([[-.10, H + .04], [.16, H + .04], [.05, y + .02], [.01, y + .02]], z - s * .040 - .006, z - s * .040 + .006, 5, { b: .003 }); m.profil([[-.10, H + .04], [.16, H + .04], [.05, y + .02], [.01, y + .02]], z + s * .040 - .006, z + s * .040 + .006, 5, { b: .003 });
      // les deux câbles, de la machine à la molette puis au puits
      m.cyl([.92, .22, z], [.125, y + .125, z], .0042, .0042, 6, 6, { bi: 0 }); m.cyl([-.125, y, z], [-.02, .22, z * .5], .0042, .0042, 6, 6, { bi: 0 }); });
    m.boite([.03, H + .375, 0], [.20, .012, .14], 13, { b: .004, t: [.15, .1] }); m.boite([.03, H + .390, 0], [.15, .004, .105], 9, { b: 0 }); [[-.13, -.11], [-.13, .11], [.19, -.11], [.19, .11]].forEach(([x, z]) => m.cyl([x, H + .04, z], [x, H + .37, z], .007, .007, 6, 6)); m.boite([.03, H + .392, 0], [.012, .010, .012], 14, { b: 0 }); m.boite([.03, H + .012, 0], [.186, .005, .250], 7, { b: 0 });
  }, .9);
  // la machine d'extraction : le tambour derrière sa verrière
  bloc(m, .98, 0, .155, .22, .27, 5, { mat: 13 }); T.forEach((s) => m.cyl([.80, .13, s * .20], [.80, .13, s * .06], .085, .085, 24, 6)); m.boite([.79, .05, 0], [.07, .05, .24], 5, { b: .006 });
  // le concasseur, au bout de la première galerie ; il recrache vers les trémies et le terril
  bloc(m, -.42, .62, .17, .46, .17, 9, { vitre: 0, a: .3 }); m.part(.6, () => { m.dalle(ngone(4, .20, .785 - .3).map(([x, z]) => [x - .42, z + .62]), .60, .46, 6, { k: .62, b: .006, c: [-.42, .62] }); m.boite([-.42, .30, .62], [.182, .010, .182], 7, { b: 0, a: .3 }); T.forEach((s) => m.boite([-.42 + s * .10, .20, .62 + .17], [.030, .16, .014], 6, { b: .004, a: .3 })); });
  m.part(.8, () => galerie(m, [-.06, .72, .16], [-.38, .60, .54], .050, { appuis: 0 }));
  // les trémies : trois fûts sur pieds, un quai de chargement dessous
  [-.18, .14, .46].forEach((x, i) => m.part(.9, () => { const z = 1.00 - Math.abs(i - 1) * .05, y0 = .22, y1 = .74; cycle(4, (j, a) => m.cyl([x + Math.cos(a + .785) * .125, 0, z + Math.sin(a + .785) * .125], [x + Math.cos(a + .785) * .115, y0 + .06, z + Math.sin(a + .785) * .115], .014, .014, 8, 6)); m.cyl([x, y0 - .10, z], [x, y0 + .06, z], .040, .130, 20, 6, { bi: 0 }); m.cyl([x, y0 + .06, z], [x, y1, z], .140, .140, 28, 13, { bi: .04 }); [.10, .28, .46].forEach((k) => m.cyl([x, y0 + k, z], [x, y0 + k + .010, z], .144, .144, 28, 6, { bi: 0 })); m.cyl([x, y0 + .37, z], [x, y0 + .378, z], .143, .143, 28, 7, { bi: 0 }); m.cyl([x, y1, z], [x, y1 + .07, z], .135, .05, 28, 5, { bi: 0 }); gare(m, x, z, 1.57 + (i - 1) * .1); }));
  m.part(.9, () => { galerie(m, [-.32, .48, .74], [-.20, .84, .96], .040, { appuis: 0 }); galerie(m, [-.24, .84, .95], [.52, .84, .97], .040, { appuis: 0 }); });
  // le terril : un cône de déblais et la flèche qui le nourrit
  const tas = (x, z, R, h, g, mat = 16) => { const q = hasard(g), n = 26, F = Array.from({ length: n }, () => .90 + .20 * q()); m.peau(Array.from({ length: 7 }, (_, j) => { const k = j / 6, w = R * Math.pow(1 - k, .86) + .012; return Array.from({ length: n }, (_, i) => { const a = (i / n) * Math.PI * 2, f = 1 + (F[i] - 1) * (1 - k * .5) + (q() - .5) * .05; return [x + Math.cos(a) * w * f, -.05 + k * (h + .05) + (q() - .5) * .012 * (j && j < 6), z + Math.sin(a) * w * f]; }); }), mat, { vif: .72 }); };
  tas(.28, -.80, .47, .40, 3); tas(-.22, -.92, .28, .22, 8); tas(.72, -.62, .22, .17, 12);
  m.part(.9, () => { treillis(m, [-.60, .20, -.46], [.24, .62, -.78], .050, .026, 9, .007); galerie(m, [-.60, .245, -.46], [.25, .665, -.785], .026, { appuis: 0, mat: 5 }); m.cyl([-.60, 0, -.46], [-.60, .30, -.46], .085, .060, 16, 5); m.boite([-.70, .27, -.42], [.080, .055, .060], 13, { b: .008, a: .36 }); m.boite([-.76, .28, -.41], [.004, .025, .040], 8, { b: 0, a: .36 }); m.cyl([-.60, .30, -.46], [-.62, .56, -.45], .012, .008, 8, 6); [.35, .8].forEach((k) => m.cyl([-.62, .56, -.45], [-.60 + .84 * k, .245 + .42 * k, -.46 - .32 * k], .003, .003, 5, 6, { bi: 0 })); }, .8);
  m.part(.5, () => galerie(m, [-.46, .26, .46], [-.62, .16, -.34], .038, { appuis: 1 }));
  // le poste de garde, les engins, les conteneurs de forage
  bloc(m, -.95, .40, .11, .13, .16, 14, { mat: 13 }); bloc(m, -.98, -.42, .10, .17, .13, 15); conteneurs(m, .78, -.98 + .06, .6, 3, 2, 17); conteneurs(m, -1.04, .70, .8, 2, 3, 18);
  gare(m, -.90, .06, .1); gare(m, -.72, -.08, .1); gare(m, .74, .52, 2.2); gare(m, -.60, .98, 2.5); treillis(m, [.98, 0, .62], [.98, .66, .62], .030, .016, 7, .004); m.boite([.98, .69, .62], [.050, .022, .012], 7, { b: 0, a: .6 });
  return { ...m.fini(), h: 1.8, canons: [[-1.16, .0, .70, .17], [-1.16, .0, -.72, .17], [.10, .0, -1.26, .16], [.98, .235, .0, .15], [1.18, .0, -.50, .16], [.92, .0, .92, .16]] };
}

/* ------------------------------------------------------------------ la raffinerie */
/** Raffinerie : fours, colonnes de distillation, sphères de gaz, parc de cuves derrière ses merlons, torchère. */
export function raffinerie() {
  const m = new Atelier();
  parvis(m, 1.36, 12, .13); enceinte(m, 1.36, 34, [Math.PI, 5.0]); portail(m, 1.36, Math.PI);
  /** Une colonne : virole, plateaux, passerelles, tête d'évent. */
  const col = (x, z, r, h, n) => m.part(h, () => {
    m.cyl([x, 0, z], [x, .07, z], r * 1.35, r * 1.20, 24, 11); m.cyl([x, .07, z], [x, h * .62, z], r, r, 28, 13, { bi: .05 }); m.cyl([x, h * .62, z], [x, h * .66, z], r, r * .74, 28, 6, { bi: 0 }); m.cyl([x, h * .66, z], [x, h * .95, z], r * .74, r * .74, 28, 13, { bi: .05 }); m.cyl([x, h * .95, z], [x, h, z], r * .74, r * .30, 28, 5, { bi: 0 });
    for (let i = 0; i < n; i++) { const y = h * (.20 + (.74 * i) / n), R = y > h * .62 ? r * .74 : r; m.cyl([x, y, z], [x, y + .010, z], R * 1.62, R * 1.62, 24, 6, { bi: 0 }); m.anneau([x, y + .052, z], R * 1.58, .0035, .0035, 6, 6, 20); cycle(8, (j, a) => m.cyl([x + Math.cos(a) * R * 1.58, y, z + Math.sin(a) * R * 1.58], [x + Math.cos(a) * R * 1.58, y + .052, z + Math.sin(a) * R * 1.58], .003, .003, 5, 6, { bi: 0 })); m.cyl([x, y - .014, z], [x, y - .006, z], R * 1.05, R * 1.05, 24, 7, { bi: 0 }); }
    tuyau(m, [[x + r * .2, h * .98, z], [x + r * 1.5, h * 1.03, z], [x + r * 1.5, .16, z]], r * .16); tuyau(m, [[x - r * 1.1, h * .52, z], [x - r * 1.6, h * .52, z], [x - r * 1.6, .16, z]], r * .13, 5); m.boite([x, h + .02, z], [.007, .02, .007], 14, { b: 0 });
  });
  col(.02, -.10, .105, 1.52, 7); col(.36, .06, .085, 1.16, 5); col(-.28, .10, .078, .98, 4); col(.12, .30, .066, .80, 3); col(.36, -.30, .070, .90, 4);
  // le portique de tuyauteries : la rue centrale, des fours au parc de cuves
  const port = (x0, z0, x1, z1, y, n) => { const d = Math.hypot(x1 - x0, z1 - z0), a = -Math.atan2(z1 - z0, x1 - x0); m.dans({ p: [x0, 0, z0], a }, () => { for (let i = 0; i <= n; i++) { const x = (d * i) / n; T.forEach((s) => m.cyl([x, 0, s * .095], [x, y + .10, s * .095], .010, .010, 8, 6)); [y, y + .085].forEach((h) => m.boite([x, h, 0], [.009, .008, .115], 6, { b: .002 })); } [-.075, -.042, -.008, .030, .070].forEach((z, i) => m.cyl([-.04, y + .024, z], [d + .04, y + .024, z], [.014, .010, .018, .012, .010][i], [.014, .010, .018, .012, .010][i], 10, [13, 5, 13, 15, 5][i], { bi: 0 })); [-.060, -.018, .024, .064].forEach((z, i) => m.cyl([-.04, y + .108, z], [d + .04, y + .108, z], [.010, .015, .012, .010][i], [.010, .015, .012, .010][i], 10, [5, 13, 6, 13][i], { bi: 0 })); m.boite([d / 2, y - .012, .118], [d / 2, .004, .003], 7, { b: 0 }); }); };
  port(-.88, -.32, .62, -.52, .20, 8); port(.70, -.50, .62, .62, .20, 6); port(-.62, -.34, -.52, .56, .20, 5);
  // les fours : deux caissons à brûleurs sous leurs cheminées
  [[-.72, .02], [-.72, .34]].forEach(([x, z], i) => m.part(.9, () => { m.boite([x, .17, z], [.15, .15, .115], 5, { b: .012 }); m.dalle([[x - .15, z - .115], [x + .15, z - .115], [x + .15, z + .115], [x - .15, z + .115]], .32, .44, 6, { k: .36, b: .006, c: [x, z] }); m.cyl([x, .42, z], [x, .92 - i * .08, z], .044, .036, 18, 13); [.60, .78].forEach((y) => m.cyl([x, y, z], [x, y + .012, z], .050, .050, 18, 6, { bi: 0 })); m.cyl([x, .92 - i * .08, z], [x, .945 - i * .08, z], .043, .043, 18, 6); m.cyl([x, .84 - i * .08, z], [x, .875 - i * .08, z], .0385, .0380, 18, 9, { bi: 0 }); T.forEach((s) => { for (let k = -2; k < 3; k++) m.boite([x + k * .052, .085, z + s * .117], [.016, .030, .003], 14, { b: 0 }); m.boite([x, .235, z + s * .117], [.13, .006, .004], 6, { b: 0 }); }); for (let k = -2; k < 3; k++) m.boite([x - .152, .14, z + k * .040], [.004, .11, .006], 6, { b: 0 }); }));
  // les sphères de gaz, sur leurs couronnes de poteaux
  [[-.24, .78, .165], [.18, .86, .165]].forEach(([x, z, r]) => m.part(.5, () => { boule(m, [x, .255, z], r, 13, 30); m.cyl([x, .250, z], [x, .262, z], r * 1.03, r * 1.03, 30, 6, { bi: 0 }); m.cyl([x, .305, z], [x, .311, z], r * .97, r * .97, 30, 7, { bi: 0 }); cycle(8, (i, a) => { m.cyl([x + Math.cos(a) * r * 1.02, 0, z + Math.sin(a) * r * 1.02], [x + Math.cos(a) * r * 1.0, .262, z + Math.sin(a) * r * 1.0], .011, .011, 8, 6); const b = a + Math.PI / 4; m.cyl([x + Math.cos(a) * r * 1.01, .03, z + Math.sin(a) * r * 1.01], [x + Math.cos(b) * r * 1.01, .20, z + Math.sin(b) * r * 1.01], .0035, .0035, 5, 6, { bi: 0 }); }); m.cyl([x, .41, z], [x, .45, z], .035, .030, 12, 6); }));
  // le parc de cuves, chacune dans sa cuvette
  [[.98, .30, .225, .27], [.92, -.24, .185, .22], [.60, .92, .185, .24], [.52, -.90, .235, .28], [.02, -.96, .185, .22]].forEach(([x, z, r, h]) => { cuve(m, x, z, r, h); cycle(16, (i, a) => m.boite([x + Math.cos(a) * r * 1.24, .010, z + Math.sin(a) * r * 1.24], [.010, .028, r * .248], 11, { b: .004, a: -a })); });
  tuyau(m, [[.62, .22, .30], [.70, .05, .30], [.80, .05, .30]], .016); tuyau(m, [[.52, .22, -.52], [.52, .06, -.58], [.52, .06, -.68]], .016); tuyau(m, [[.02, .22, -.44], [.02, .06, -.52], [.02, .06, -.79]], .016, 5); tuyau(m, [[-.52, .22, .56], [-.36, .10, .66], [-.24, .10, .70]], .015, 5); tuyau(m, [[.18, .10, .72], [.12, .10, .52], [.12, .10, .34]], .015);
  // la torchère : un mât haubané à l'écart, sa flamme pilote
  m.part(1.7, () => { const x = -.62, z = -.86; treillis(m, [x, 0, z], [x, 1.34, z], .075, .028, 12, .0065); m.cyl([x, 0, z], [x, 1.52, z], .020, .017, 12, 13); m.cyl([x, 1.50, z], [x, 1.60, z], .032, .040, 16, 6); cycle(8, (i, a) => m.boite([x + Math.cos(a) * .040, 1.60, z + Math.sin(a) * .040], [.004, .022, .010], 6, { b: 0, a: -a })); m.cyl([x, 1.595, z], [x, 1.605, z], .030, .030, 16, 14, { bi: 0 }); [.5, 1.0].forEach((y) => m.cyl([x, y, z], [x, y + .008, z], .090 - y * .035, .090 - y * .035, 16, 6, { bi: 0 })); });
  tuyau(m, [[-.60, .22, -.36], [-.62, .08, -.50], [-.62, .08, -.84]], .018, 13);
  // la salle de contrôle, aveugle côté colonnes, et le poste de chargement des citernes
  bloc(m, -1.02, .62, .13, .15, .16, 21, { mat: 13, a: -.5 }); bloc(m, -1.04, -.46, .12, .12, .14, 22, { a: .4 });
  m.part(.3, () => { m.boite([.30, .215, -.62 + .02], [.20, .012, .075], 13, { b: .004 }); m.boite([.30, .200, -.60], [.17, .003, .05], 7, { b: 0 }); [-.17, .17].forEach((u) => T.forEach((s) => m.cyl([.30 + u, 0, -.60 + s * .06], [.30 + u, .21, -.60 + s * .06], .008, .008, 6, 6))); }); gare(m, .30, -.60, 0); gare(m, -.96, .10, .1); gare(m, -.98, -.10, .1);
  return { ...m.fini(), h: 1.6, flamme: [-.62, 1.62, -.86], fumees: [[-.72, .95, .02, .10], [-.72, .87, .34, .10], [.02, 1.56, -.10, .05]], canons: [[-1.16, .0, .30, .16], [-1.16, .0, -.72, .17], [-.72, .0, 1.05, .16], [1.20, .0, -.56, .16], [.90, .0, .84, .15], [-.30, .0, -1.20, .15]] };
}

/* ------------------------------------------------------------------ l'usine de munitions */
/** Usine de munitions : la halle des presses, deux halles d'assemblage à sheds, le parc d'obus, et les magasins enterrés, à l'écart. */
export function usine() {
  const m = new Atelier();
  parvis(m, 1.36, 12, .13); enceinte(m, 1.36, 34, [Math.PI, .5], .10); portail(m, 1.36, Math.PI);
  // la halle des presses : la plus haute, portes ouvertes sur les fours
  m.part(.62, () => m.dans({ p: [.12, 0, -.10] }, () => {
    m.boite([0, .22, 0], [.42, .22, .20], 5, { b: .014, mh: 11 }); m.profil([[-.42, .42], [.42, .42], [.42, .50], [.30, .62], [-.30, .62], [-.42, .50]], -.20, .20, 13, { b: .012 }); for (let i = 0; i < 7; i++) m.boite([-.36 + i * .12, .24, 0], [.012, .24, .214], 6, { b: .004, t: [0, .04] });
    T.forEach((s) => { m.boite([0, .50, s * .196], [.34, .040, .010], 12, { b: .002 }); for (let i = 0; i < 6; i++) m.boite([-.30 + i * .12, .30, s * .202], [.040, .050, .004], 12, { b: 0 }); m.boite([0, .375, s * .208], [.41, .005, .004], 7, { b: 0 }); });
    m.boite([-.424, .15, 0], [.012, .15, .105], 6, { b: .006 }); m.boite([-.434, .135, 0], [.006, .125, .085], 14, { b: 0 }); T.forEach((s) => m.boite([-.440, .135, s * .050], [.006, .125, .018], 5, { b: .002 })); m.boite([-.436, .325, 0], [.004, .008, .10], 7, { b: 0 });
    [-.22, .0, .22].forEach((x) => { m.cyl([x, .58, .06], [x, .88, .06], .036, .030, 16, 6); m.cyl([x, .86, .06], [x, .895, .06], .038, .038, 16, 13); m.cyl([x, .74, .06], [x, .748, .06], .036, .036, 16, 7, { bi: 0 }); m.cyl([x, .80, .06], [x, .835, .06], .0345, .0340, 16, 9, { bi: 0 }); }); [-.30, -.10, .12, .32].forEach((x) => m.boite([x, .635, -.09], [.060, .026, .055], 6, { b: .006 }));
  }));
  // les halles d'assemblage : un toit en dents de scie, vitrées au nord
  const sheds = (x, z, a, n) => m.part(.34, () => m.dans({ p: [x, 0, z], a }, () => { const w = .105, l = n * w; m.boite([0, .115, 0], [l, .115, .175], 13, { b: .010, mh: 11 }); m.boite([0, .035, 0], [l * 1.01, .035, .180], 6, { b: .004 }); for (let i = 0; i < n; i++) { const u = -l + w * (2 * i + 1); m.profil([[u - w, .228], [u + w, .228], [u + w * .92, .250], [u - w * .80, .335], [u - w, .330]], -.170, .170, 5, { b: .004 }); m.boite([u - w * .985, .282, 0], [.004, .042, .150], 12, { b: 0 }); T.forEach((s) => { m.boite([u, .135, s * .177], [w * .62, .038, .004], 12, { b: 0 }); m.boite([u + w, .115, s * .178], [.010, .115, .010], 6, { b: .003 }); }); } m.boite([-l - .006, .085, 0], [.008, .080, .090], 14, { b: 0 }); m.boite([-l - .012, .175, 0], [.012, .008, .11], 6, { b: 0 }); T.forEach((s) => m.boite([0, .205, s * .178], [l * .97, .004, .003], 7, { b: 0 })); }));
  sheds(.02, .52, 0, 4); sheds(.02, -.66, 0, 4); [[.52, .20], [.52, -.38]].forEach(([z0], i) => 0);
  m.part(.4, () => { galerie(m, [-.10, .30, .10], [-.10, .30, .36], .045, { appuis: 0 }); galerie(m, [.30, .30, .10], [.30, .30, .36], .045, { appuis: 0 }); galerie(m, [.10, .30, -.30], [.10, .30, -.50], .045, { appuis: 0 }); });
  // le parc d'obus : les plus gros debout, par rangs, sous un pont roulant
  const obus = (x, z, r, h) => { m.cyl([x, .012, z], [x, h * .62, z], r, r, 14, 5, { bi: .06 }); m.cyl([x, h * .62, z], [x, h * .86, z], r, r * .62, 14, 13, { bi: 0 }); m.cyl([x, h * .86, z], [x, h, z], r * .62, r * .10, 14, 6, { bi: 0 }); m.cyl([x, h * .16, z], [x, h * .20, z], r * 1.04, r * 1.04, 14, 15, { bi: 0 }); m.cyl([x, h * .55, z], [x, h * .575, z], r * 1.02, r * 1.02, 14, 14, { bi: 0 }); };
  for (let i = 0; i < 4; i++) for (let j = 0; j < 6; j++) if ((i * 7 + j * 3) % 11) obus(-.92 + i * .085, -.16 + j * .078 - .05, .026, .20); m.boite([-.79, .006, -.015], [.19, .008, .25], 6, { b: .003 });
  m.part(.42, () => { T.forEach((s) => { const z = -.015 + s * .30; [-.98, -.60].forEach((x) => m.cyl([x, 0, z], [x + (x < -.8 ? .04 : -.04), .36, z], .011, .009, 8, 6)); m.boite([-.79, .365, z], [.21, .014, .016], 13, { b: .004 }); }); m.boite([-.74, .392, -.015], [.028, .020, .32], 5, { b: .005 }); m.boite([-.74, .375, .06], [.040, .026, .045], 6, { b: .006 }); m.cyl([-.74, .35, .06], [-.74, .245, .06], .003, .003, 5, 6, { bi: 0 }); m.boite([-.74, .392, -.015], [.030, .004, .24], 7, { b: 0 }); });
  // les magasins : trois voûtes sous la terre, séparées par des merlons pour qu'un seul saute à la fois
  const butte = (P, h, mat = 3) => m.dalle(P, -.06, h, mat, { k: .62, b: .012, c: P.reduce((s, p) => [s[0] + p[0] / P.length, s[1] + p[1] / P.length], [0, 0]) });
  [-.40, .0, .40].forEach((z, i) => { const x = .98 - Math.abs(i - 1) * .06; m.part(.2, () => { m.dans({ p: [x, 0, z] }, () => { butte([[-.13, -.125], [.17, -.135], [.21, 0], [.17, .135], [-.13, .125]], .175, 16); m.boite([-.122, .075, 0], [.018, .090, .098], 11, { b: .006, t: [0, .15] }); m.boite([-.142, .060, 0], [.005, .056, .052], 5, { b: .002 }); m.boite([-.146, .060, 0], [.003, .054, .003], 6, { b: 0 }); m.boite([-.144, .132, 0], [.004, .005, .06], 14, { b: 0 }); T.forEach((s) => m.profil([[-.24, -.05], [-.12, -.05], [-.12, .15], [-.15, .15]], s * .105 - .010, s * .105 + .010, 11, { b: .004 })); m.cyl([.05, .16, 0], [.05, .215, 0], .014, .014, 10, 6); }); }); if (i < 2) m.dans({ p: [x - .01 + i * .03, 0, z + .20] }, () => butte([[-.20, -.035], [.19, -.045], [.19, .045], [-.20, .035]], .13, 16)); });
  // la cour : wagons d'obus, citernes de propulseur, postes
  tuyau(m, [[.58, .10, .74], [.58, .10, .60], [.44, .10, .56]], .013); [[.62, .84], [.80, .74]].forEach(([x, z]) => cuve(m, x, z, .095, .22)); bloc(m, -.66, .82, .14, .17, .12, 41, { mat: 13, a: .5 }); bloc(m, -.70, -.78, .13, .20, .12, 42, { a: -.5 }); conteneurs(m, -.28, .96, .0, 4, 2, 43); conteneurs(m, -.20, -1.04, .0, 4, 2, 44); gare(m, -1.08, .22, .1); gare(m, -1.06, -.38, .1); gare(m, .56, -.92, .7);
  return { ...m.fini(), h: .9, fumees: [[-.10, .90, -.04, .10, 1], [.12, .90, -.04, .10, 1], [.34, .90, -.04, .10, 1]], canons: [[-1.12, .0, .56, .17], [-1.12, .0, -.62, .17], [.12, .63, -.10, .15], [.94, .0, -.78, .16], [1.10, .0, .74, .16], [.30, .0, -1.18, .15]] };
}

/* ------------------------------------------------------------------ les résidences */
/** Résidences : des modules d'habitation empilés en quinconce autour d'une place sous verrière. */
export function residences() {
  const m = new Atelier(), r = hasard(57);
  parvis(m, 1.36, 14, .22); enceinte(m, 1.36, 34, [Math.PI, 0], .06); portail(m, 1.36, Math.PI);
  /** Une pile : chaque étage de modules croise le précédent ; terrasses, loggias, tour des ascenseurs. */
  const pile = (x, z, a, n, s, g) => { const q = hasard(g), e = .105 * s, L = .205 * s, W = .098 * s; m.part(n * e, () => m.dans({ p: [x, 0, z], a }, () => {
    m.boite([0, .018, 0], [L * 1.10, .022, L * 1.10], 11, { b: .006, t: [.04, .04] }); m.boite([0, (n * e) / 2 + .03, 0], [W * .44, (n * e) / 2 + .05, W * .44], 6, { b: .006 }); T.forEach((k) => m.boite([k * W * .45, (n * e) / 2, 0], [.003, n * e * .47, .005], 7, { b: 0 }));
    for (let i = 0; i < n; i++) { const y = .036 + e * (i + .5), t = i % 2; T.forEach((k) => { if (i === n - 1 && k < 0 && q() < .6) return; const d = (q() - .5) * L * .22, l = L * (.88 + q() * .16); m.dans({ a: t * Math.PI / 2 }, () => { const c = [d, y, k * W * 1.06]; m.boite(c, [l, e * .44, W * .92], q() < .72 ? 13 : 5, { b: e * .10 }); T.forEach((u) => { m.boite([c[0] + u * l, y, c[2]], [.004, e * .30, W * .74], 12, { b: 0 }); m.boite([c[0] + u * (l + .012), y - e * .36, c[2]], [.014, e * .05, W * .86], 6, { b: .002 }); m.boite([c[0] + u * (l + .024), y - e * .20, c[2]], [.0025, e * .11, W * .84], 8, { b: 0 }); }); m.boite([c[0], y + e * .02, c[2] + k * W * .925], [l * .82, e * .24, .003], 12, { b: 0 }); m.boite([c[0], y - e * .40, c[2] + k * W * .93], [l * .94, .0028, .003], 7, { b: 0 }); if (q() < .5) m.boite([c[0] + l * .3, y + e * .50, c[2]], [l * .30, e * .07, W * .5], 6, { b: .003 }); }); }); }
    m.dalle(ngone(6, W * .62), n * e + .05, n * e + .085, 5, { b: .004, mh: 6 }); m.cyl([0, n * e + .08, 0], [0, n * e + .20, 0], .006, .002, 6, 6); m.boite([0, n * e + .20, 0], [.004, .004, .004], 14, { b: 0 });
  })); };
  // sept piles en fer à cheval, les plus hautes au fond : la place reste ouverte vers la porte
  [[2.45, .96, 5, .95], [1.75, .98, 7, 1.0], [.95, .98, 9, 1.05], [.0, .96, 12, 1.12], [-.95, .98, 10, 1.05], [-1.75, .98, 8, 1.0], [-2.45, .96, 5, .95]].forEach(([a, d, n, s], i) => pile(Math.cos(a) * d, Math.sin(a) * d, -a, n, s, 70 + i * 3)); pile(.52, .36, .4, 7, .86, 97); pile(.52, -.38, -.4, 6, .86, 99);
  // la place : une verrière basse à nervures, le jardin d'hiver et les commerces
  m.part(.3, () => { const c = [-.18, 0], R = .36; m.dalle(ngone(12, R * 1.10, .26).map(([x, z]) => [x + c[0], z]), 0, .055, 5, { k: .96, b: .008, c, mh: 11 }); m.dalle(ngone(12, R * 1.02, .26).map(([x, z]) => [x + c[0], z]), .055, .064, 7, { b: 0 }); m.peau(Array.from({ length: 6 }, (_, j) => { const k = (j / 5) * 1.45; return ngone(24, R * Math.cos(k), .13).map(([x, z]) => [x + c[0], .062 + Math.sin(k) * R * .62, z]); }), 8, { vif: .93 }); cycle(12, (i, a) => { for (let j = 0; j < 4; j++) { const p = (k) => [c[0] + Math.cos(a + .26) * R * 1.012 * Math.cos(k), .062 + Math.sin(k) * R * .63, Math.sin(a + .26) * R * 1.012 * Math.cos(k)]; m.cyl(p((j / 4) * 1.40), p(((j + 1) / 4) * 1.40), .0060, .0060, 6, 13, { bi: 0 }); } }); [.45, .95].forEach((k) => m.anneau([c[0], .062 + Math.sin(k) * R * .63, 0], R * 1.01 * Math.cos(k), .0045, .0045, 13, 13, 36)); m.dalle(ngone(12, .07, .26).map(([x, z]) => [x + c[0], z]), .28, .30, 6, { b: .004 }); m.boite([c[0], .305, 0], [.020, .006, .020], 7, { b: 0 }); });
  // les passerelles d'une pile à l'autre
  const pas = (a, b, d, y) => m.part(y, () => { const p = [Math.cos(a) * d, y, Math.sin(a) * d], q = [Math.cos(b) * d, y, Math.sin(b) * d]; galerie(m, p, q, .030, { appuis: 0 }); }, 1); pas(-.80, -.15, .96, .62); pas(.15, .80, .96, .52); pas(1.10, 1.60, .97, .40); pas(-1.60, -1.10, .97, .44);
  // le rez-de-chaussée : l'allée d'entrée, ses balises, la navette, quelques véhicules
  m.boite([-.86, .003, 0], [.42, .004, .11], 6, { b: 0 }); T.forEach((s) => { m.boite([-.86, .008, s * .118], [.42, .003, .004], 7, { b: 0 }); for (let i = 0; i < 5; i++) { m.cyl([-1.20 + i * .17, 0, s * .17], [-1.20 + i * .17, .075, s * .17], .006, .005, 8, 6); m.boite([-1.20 + i * .17, .080, s * .17], [.010, .005, .010], 7, { b: 0 }); } }); gare(m, -.80, .05, 0); gare(m, -1.02, -.05, Math.PI); for (let i = 0; i < 9; i++) { const a = 2.75 + i * .098 - .39; if (Math.abs(a - Math.PI) > .20) gare(m, Math.cos(a) * 1.12, Math.sin(a) * 1.12, -a + Math.PI / 2); } bloc(m, -.62, .60, .10, .09, .09, 61, { mat: 13 }); bloc(m, -.62, -.60, .10, .09, .09, 62, { mat: 13 }); if (r() > 2) return null;
  return { ...m.fini(), h: 1.4, canons: [[-1.12, .0, .52, .16], [-1.12, .0, -.52, .16], [-.62, .0, 1.10, .16], [-.62, .0, -1.10, .16], [1.24, .0, .42, .15], [1.24, .0, -.42, .15]] };
}

/* ------------------------------------------------------------------ l'arsenal */
/** Arsenal : quatre hangars blindés en éventail, la chaîne de montage au fond, la cour où attendent les blindés, la tour de contrôle. */
export function arsenal() {
  const m = new Atelier();
  parvis(m, 1.36, 12, .13); enceinte(m, 1.36, 34, [Math.PI, 1.1], .10); portail(m, 1.36, Math.PI, .21, .28);
  // les hangars : portes tournées vers la cour, deux ouvertes
  [[1.02, 1], [.36, 0], [-.36, 1], [-1.02, 0]].forEach(([a, o]) => m.part(.42, () => m.dans({ p: [Math.cos(a) * .80, 0, Math.sin(a) * .80], a: -a }, () => { m.boite([0, .020, 0], [.37, .022, .235], 11, { b: .006 }); voute(m, .33, .205, .315, { ouvert: o, mat: 13 }); T.forEach((s) => m.profil([[-.42, -.04], [-.29, -.04], [-.31, .33], [-.35, .33]], s * .218 - .020, s * .218 + .020, 5, { b: .008 })); if (o) gare(m, -.42, 0, Math.PI, 1); m.boite([-.52, .004, 0], [.16, .003, .004], 14, { b: 0 }); })));
  // la chaîne de montage : une halle transversale, au fond
  m.part(.5, () => m.dans({ p: [1.08, 0, 0] }, () => { m.boite([0, .19, 0], [.15, .19, .34], 5, { b: .014, mh: 11, t: [.08, .03] }); for (let i = -3; i < 4; i++) m.boite([0, .20, i * .10], [.158, .20, .010], 6, { b: .004, t: [.08, 0] }); m.boite([-.146, .27, 0], [.004, .045, .30], 12, { b: 0 }); T.forEach((s) => { m.cyl([.04, .36, s * .20], [.04, .56, s * .20], .034, .028, 14, 6); m.cyl([.04, .55, s * .20], [.04, .575, s * .20], .035, .035, 14, 13); }); m.boite([0, .400, 0], [.11, .030, .13], 6, { b: .008 }); }));
  // la cour : les blindés rangés, le portique de levage, le râtelier de missiles
  for (let i = 0; i < 4; i++) for (let j = 0; j < 3; j++) { gare(m, -.22 - i * .16, .28 + j * .115, Math.PI, 1); if (i < 3) gare(m, -.30 - i * .16, -.30 - j * .115, Math.PI, j < 2); }
  for (let j = 0; j < 5; j++) T.forEach((s) => m.boite([-.46, .003, s * (.225 + j * .115)], [.34, .002, .002], 7, { b: 0 }));
  m.part(.5, () => { T.forEach((s) => { [-.20, .20].forEach((u) => m.cyl([.12 + u, 0, s * .26], [.12 + u * .35, .44, s * .20], .013, .010, 8, 6)); m.boite([.12, .13, s * .247], [.155, .008, .008], 6, { b: 0 }); m.boite([.12, .018, s * .26], [.25, .018, .022], 5, { b: .005 }); }); m.boite([.12, .455, 0], [.045, .026, .30], 13, { b: .007 }); m.boite([.074, .455, 0], [.003, .006, .26], 7, { b: 0 }); m.boite([.12, .420, -.04], [.055, .024, .045], 6, { b: .006 }); T.forEach((s) => m.cyl([.12, .40, -.04 + s * .03], [.12, .215, -.04 + s * .03], .0028, .0028, 5, 6, { bi: 0 })); m.boite([.12, .195, -.04], [.085, .022, .055], 5, { b: .006, t: [.15, .1] }); m.boite([.12, .012, 0], [.12, .012, .10], 6, { b: .004 }); m.boite([.12, .052, 0], [.10, .026, .060], 13, { b: .007, t: [.12, .1] }); });
  // la tour de contrôle : un fût mince, une cabine vitrée en porte-à-faux
  m.part(1.0, () => m.dans({ p: [-.58, 0, -.86], a: .9 }, () => { m.dalle(ngone(6, .13), 0, .10, 11, { k: .92, b: .008 }); m.dalle(ngone(6, .062), .10, .72, 5, { k: .82, b: .006 }); T.forEach((s) => m.boite([s * .051, .40, 0], [.003, .28, .005], 7, { b: 0 })); m.dalle(ngone(6, .075), .70, .765, 6, { k: 1.62, b: .005 }); m.dalle(ngone(6, .122), .765, .845, 8, { k: 1.12, b: .003 }); cycle(6, (i, a) => m.cyl([Math.cos(a) * .121, .765, Math.sin(a) * .121], [Math.cos(a) * .136, .845, Math.sin(a) * .136], .005, .005, 6, 13)); m.dalle(ngone(6, .150), .845, .872, 13, { k: .90, b: .006 }); m.dalle(ngone(6, .124), .872, .876, 7, { b: 0 }); m.cyl([0, .87, 0], [0, 1.02, 0], .006, .002, 6, 6); m.dans({ p: [.03, .88, .04], a: .5 }, () => m.boite([0, .035, 0], [.006, .022, .050], 6, { b: .003 })); }));
  m.part(.35, () => m.dans({ p: [-.58, 0, .86], a: -.9 }, () => { m.boite([0, .05, 0], [.17, .05, .11], 5, { b: .010, mh: 11 }); for (let i = 0; i < 5; i++) { const x = -.13 + i * .065; m.cyl([x, .11, -.075], [x, .20, .085], .021, .021, 14, 13); m.cyl([x, .190, .067], [x, .195, .076], .0225, .0225, 14, 14, { bi: 0 }); m.cyl([x, .20, .085], [x, .235, .145], .021, .004, 14, 5, { bi: 0 }); T.forEach((q) => m.boite([x, .118 + q * .018, -.062], [.002, .012, .016], 6, { b: 0 })); m.boite([x, .145, -.01], [.006, .045, .06], 6, { b: .002 }); } m.boite([0, .105, .112], [.15, .005, .003], 7, { b: 0 }); }));
  bloc(m, -.98, .42, .10, .13, .12, 81, { mat: 13 }); bloc(m, -.98, -.44, .10, .15, .12, 82); conteneurs(m, -.10, .98, .1, 3, 2, 83); conteneurs(m, -.16, -1.10, -.1, 3, 2, 84);
  return { ...m.fini(), h: 1.0, fumees: [[1.12, .58, .20, .07], [1.12, .58, -.20, .07]], canons: [[-1.14, .0, .66, .18], [-1.14, .0, -.68, .18], [1.08, .405, .0, .18], [.42, .33, .66, .15], [.42, .33, -.68, .15], [.30, .0, -1.20, .16]] };
}

/* ------------------------------------------------------------------ le fort */
/** Fort : une étoile basse et large, enfoncée dans son glacis ; cinq casemates à canons lourds, une citadelle plate qui commande. */
export function fort() {
  const m = new Atelier(), N = 5, L = Math.PI / N;
  // le glacis : la pente qui dévie les tirs, d'un seul tenant tout autour
  cycle(N, (i, a0) => { const a = a0 + Math.PI; m.dans({ a: -a }, () => {
    // la pointe, en trois nappes : fondation, cuirasse, terrasse
    m.dalle([[1.44, .0], [1.08, .44], [.40, .50], [.40, -.50], [1.08, -.44]], -.12, .10, 11, { k: .93, b: .014, c: [.7, 0] });
    m.dalle([[1.32, .035], [1.03, .375], [.40, .44], [.40, -.44], [1.03, -.375], [1.32, -.035]], .10, .27, 5, { k: .88, b: .016, c: [.62, 0] });
    T.forEach((s) => { // les deux joues de la pointe : de grandes plaques claires, fendues d'une seule ligne
      m.dans({ p: [1.155, .175, s * .200], a: s * .863 }, () => { m.boite([0, 0, 0], [.185, .075, .016], 13, { b: .010, t: [.05, .1] }); m.boite([0, -.004, s * .017], [.150, .006, .004], 7, { b: 0 }); [-.14, 0, .14].forEach((u) => m.boite([u, -.02, s * .014], [.010, .085, .014], 6, { b: .004 })); });
      m.dans({ p: [.73, .185, s * .418], a: s * .10 }, () => { m.boite([0, 0, 0], [.20, .070, .014], 5, { b: .008 }); for (let k = -2; k < 3; k++) { m.boite([k * .075, .008, s * .015], [.024, .020, .004], 8, { b: 0 }); m.boite([k * .075, .034, s * .016], [.030, .006, .008], 6, { b: 0 }); } }); });
    m.dalle([[1.18, .03], [.95, .30], [.40, .36], [.40, -.36], [.95, -.30], [1.18, -.03]], .265, .305, 11, { k: .97, b: .008, c: [.7, 0] });
    // l'embase de la casemate (casemate(), qui tourne et tire)
    m.dalle(ngone(16, .262, .196).map(([x, z]) => [x + .86, z]), .300, .312, 6, { b: .004 });
  }); });
  // les courtines, entre les pointes : une galerie de tir et, face à l'assaillant, la porte
  cycle(N, (i, a0) => m.dans({ a: -(a0 + Math.PI + L) }, () => { const av = i === 0 || i === N - 1;
    m.profil([[.60, -.12], [.895, -.12], [.80, .24], [.60, .30]], -.225, .225, 5, { b: .012 }); m.profil([[.60, .30], [.785, .245], [.765, .31], [.60, .34]], -.215, .215, 13, { b: .008 }); m.boite([.818, .175, 0], [.004, .006, .20], 7, { b: 0, i: .26 }); for (let k = -2; k < 3; k++) if (!av || k) m.boite([.845, .07, k * .085], [.030, .12, .012], 6, { b: .004, t: [.7, 0] });
    if (av) { m.profil([[.70, -.12], [.945, -.12], [.905, .20], [.70, .24]], -.118, .118, 6, { b: .010 }); m.boite([.938, .045, 0], [.006, .100, .070], 5, { b: .002, i: .12 }); for (let k = 0; k < 4; k++) m.boite([.945 - k * .006, -.03 + k * .048, 0], [.004, .003, .066], 6, { b: 0 }); T.forEach((s) => m.boite([.940, .045, s * .084], [.006, .100, .005], 7, { b: 0, i: .12 })); m.boite([.918, .172, 0], [.008, .008, .085], 14, { b: 0 }); m.boite([1.06, -.02, 0], [.14, .022, .085], 11, { b: .008, t: [.3, .1] }); }
  }));
  // la citadelle : deux nappes plates, un anneau de guet, le dôme du bouclier
  m.dalle(ngone(10, .66, .314), -.05, .33, 11, { k: .96, b: .014 });
  m.part(.6, () => { m.dalle(ngone(10, .54, .314), .33, .44, 5, { k: .84, b: .016, mh: 11 }); cycle(10, (i, a) => m.dans({ a: -a - .314 * 2 }, () => { m.boite([.478, .392, 0], [.010, .020, .090], i % 2 ? 12 : 8, { b: 0, i: .75 }); })); cycle(10, (i, a) => m.dans({ a: -a - .314 }, () => m.profil([[.42, .33], [.575, .33], [.46, .452], [.42, .452]], -.018, .018, 13, { b: .006 }))); });
  m.part(.8, () => { m.dalle(ngone(10, .37, .314), .44, .545, 13, { k: .86, b: .014, mh: 5 }); m.dalle(ngone(10, .345, .314), .468, .476, 7, { b: 0 }); m.dalle(ngone(10, .300, .314), .545, .575, 6, { k: .96, b: .006 }); cycle(5, (i, a) => m.dans({ a: -a }, () => { m.boite([.325, .505, 0], [.030, .022, .075], 8, { b: .003, i: .3 }); m.boite([.325, .534, 0], [.040, .006, .085], 6, { b: .002, i: .3 }); })); });
  m.part(1.0, () => { // l'émetteur du bouclier : un dôme bas fendu de lumière
    m.peau(Array.from({ length: 7 }, (_, j) => { const k = (j / 6) * 1.45; return ngone(30, .235 * Math.cos(k), 0).map(([x, z]) => [x, .572 + Math.sin(k) * .155, z]); }), 5, { vif: .55 }); cycle(10, (i, a) => { for (let j = 0; j < 4; j++) { const p = (k) => [Math.cos(a) * .240 * Math.cos(k), .572 + Math.sin(k) * .160, Math.sin(a) * .240 * Math.cos(k)]; m.cyl(p((j / 4) * 1.35), p(((j + 1) / 4) * 1.35), .0085, .0085, 6, i % 2 ? 13 : 6, { bi: 0 }); } }); m.anneau([0, .640, 0], .216, .006, .006, 7, 7, 36); m.dalle(ngone(10, .060), .715, .745, 6, { b: .005 }); m.cyl([0, .74, 0], [0, .765, 0], .034, .030, 16, 7);
    [[-.24, .20, .34], [-.27, .10, .24], [.22, -.22, .28]].forEach(([x, z, h]) => { m.cyl([x, .55, z], [x, .55 + h, z], .009, .003, 8, 6); m.boite([x, .55 + h, z], [.005, .005, .005], 14, { b: 0 }); }); m.dans({ p: [.18, .57, .20], a: -.8 }, () => { m.cyl([0, 0, 0], [0, .07, 0], .014, .012, 10, 6); m.boite([.012, .11, 0], [.008, .045, .075], 13, { b: .004, i: -.25 }); m.boite([.021, .112, 0], [.002, .036, .064], 6, { b: 0, i: -.25 }); });
  }, .5);
  cycle(N, (i, a0) => m.dans({ a: -(a0 + Math.PI + L) }, () => { m.dalle([[.50, .16], [.72, .20], [.72, -.20], [.50, -.16]], .325, .345, 6, { b: .004 }); if (i % 2) { m.cyl([.61, .345, 0], [.61, .352, 0], .085, .085, 24, 5); m.anneau([.61, .354, 0], .070, .004, .003, 7, 7, 24); } else m.pieces([.61, .345, 0], [.09, 0, 0], [0, 0, .14], [0, 1, 0], 9, 90 + i, 6, .05, .035); }));
  const place = (a, d, y, k, mo) => [Math.cos(a) * d, y, Math.sin(a) * d, k, mo], P = Math.PI, g = (j) => place(P + j * 2 * L, .86, .30, .508, 'casemate'), q = (j) => place(P + (2 * j - 1) * L, .61, .345, .13); // les cinq casemates d'abord, puis les tourelles des courtines
  return { ...m.fini(), h: .78, canons: [q(3), q(-1), q(0), g(-2), g(-1), g(0), g(1), g(2), q(1), q(2)] };
}

/** La casemate du fort : un berceau tournant, un bouclier en coin, deux tubes longs ; c'est elle qu'on voit de loin. Os : 1 tourelle, 2 canons. */
export function casemate() {
  const m = new Atelier(), S = 2.4, piv = [[0, 0, 0], [0, .06 * S, 0], [.04 * S, .135 * S, 0]]; m.m = (p) => p.map((v) => v * S);
  m.dalle(ngone(16, .235, .196), 0, .030, 6, { b: .006 }); m.dalle(ngone(16, .215, .196), .030, .037, 7, { b: 0 }); m.os = 1; m.dalle(ngone(16, .205, .196), .037, .062, 5, { b: .004 });
  m.solide([[-.21, .06, -.13], [.10, .06, -.175], [.10, .06, .175], [-.21, .06, .13], [-.17, .215, -.085], [.015, .225, -.110], [.015, .225, .110], [-.17, .215, .085]], [[0, 1, 2, 3], [7, 6, 5, 4], [0, 4, 5, 1], [2, 6, 7, 3], [1, 5, 6, 2], [3, 7, 4, 0]], 5, .014, [6, 13, 13, 13, 5, 6]);
  T.forEach((s) => { m.profil([[.02, .070], [.23, .078], [.20, .135], [.02, .200]], s * .118 - .030, s * .118 + .030, 13, { b: .008 }); const z = s * .052; m.os = 2; m.cyl([.04, .135, z], [.20, .150, z], .036, .034, 16, 6); m.cyl([.18, .148, z], [.52, .180, z], .0215, .0175, 16, 6); m.cyl([.27, .156, z], [.36, .165, z], .030, .030, 16, 5); m.cyl([.50, .178, z], [.575, .185, z], .0265, .0265, 16, 5); m.cyl([.574, .185, z], [.578, .1853, z], .015, .015, 12, 14, { bi: 0 }); m.boite([.40, .1905, z], [.055, .003, .004], 7, { b: 0, i: .094 }); m.os = 1; });
  m.boite([-.215, .130, 0], [.030, .050, .085], 6, { b: .008 }); m.boite([-.10, .236, .05], [.030, .018, .024], 6, { b: .005 }); m.boite([-.069, .240, .05], [.002, .008, .016], 14, { b: 0 }); m.boite([-.05, .225, -.055], [.060, .006, .028], 6, { b: .002 });
  m.m = null;
  return { ...m.fini(), piv, bouche: [.578 * S, .185 * S, 0], long: 2, h: .6 };
}
