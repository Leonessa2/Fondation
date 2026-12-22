// D1494 : la colonie du joueur, en pièces nettes. Le plan reste celui validé (v17) : le dôme et son parc au centre, une couronne
// d'immeubles, des pylônes de bouclier au bord. Chaque quartier de la couronne extérieure est un bâtiment de la base, reconnaissable :
// caserne, entrepôt, centrale, raffinerie, fonderie, serres, foreuse, radar, spatioport. Repère : l'assaillant arrive de -x ;
// l'enceinte est à 1,38, une unité vaut 4,4 dans la scène. Matières en plus : 20 feuillage et pelouse, 21 serre éclairée.
import { Atelier, T, add, cross, cycle, hasard, ngone, nrm, sub } from './cinema-atelier.js';
import { bloc, boule, conteneurs, cuve, galerie, gare, treillis, tuyau, voute } from './cinema-pieces.js';

/** La verrière : rayon, hauteur de sa base, divisions (méridiens) et parallèles, partagés avec le programme du verre. */
export const VERRIERE = { r: .56, y: .075, n: 24, par: [.26, .52, .78, 1.04, 1.30] };
const PI = Math.PI, SECT = PI / 5;

/** Un morceau d'anneau, en voussoirs : chaque joint se lit comme un joint de coffrage. fruit : retrait du haut, côté extérieur. */
const arc = (m, r0, r1, a, da, y0, y1, mat, { n = 3, fruit = 0, mh, b = .004, jeu = .0025 } = {}) => {
  for (let i = 0; i < n; i++) { const u = a - da + (2 * da * i) / n, v = a - da + (2 * da * (i + 1)) / n, p = (r, t, e) => [Math.cos(t) * r - Math.sin(t) * e, Math.sin(t) * r + Math.cos(t) * e], c = Math.cos((v - u) / 2);
    const L = [p(r0, u, jeu), p(r1 / c, u, jeu), p(r1 / c, v, -jeu), p(r0, v, -jeu)], H = [p(r0, u, jeu), p((r1 - fruit) / c, u, jeu), p((r1 - fruit) / c, v, -jeu), p(r0, v, -jeu)];
    const V = [...L.map(([x, z]) => [x, y0, z]), ...H.map(([x, z]) => [x, y1, z])], F = [[0, 1, 2, 3], [7, 6, 5, 4], ...[0, 1, 2, 3].map((k) => { const j = (k + 1) % 4; return [k, k + 4, j + 4, j]; })]; m.solide(V, F, mat, b, F.map((_, k) => (k === 1 && mh !== undefined ? mh : mat))); }
};
/** Une nervure tendue sur la sphère de centre c, de section 2w × 2h. */
const nervure = (m, P, c, w, h, mat, ferme) => { const l = P.length, R = P.map((p, i) => { const o = P[ferme ? (i + l - 1) % l : Math.max(0, i - 1)], q = P[ferme ? (i + 1) % l : Math.min(l - 1, i + 1)], n = nrm(sub(p, c)), s = nrm(cross(nrm(sub(q, o)), n)), co = (a, b) => add(add(p, n, a * h), s, b * w); return [co(1, 1), co(1, -1), co(-1, -1), co(-1, 1)]; }); if (ferme) R.push(R[0]); m.peau(R, mat, { vif: .9, bouts: ferme ? [0, 0] : [1, 1] }); };
/** Un arbre : un tronc, trois à cinq masses de feuillage. */
const arbre = (m, x, y, z, k, g) => { const r = hasard(g); m.part(.02 + r() * .3, () => { m.cyl([x, y - .01, z], [x, y + k * .9, z], k * .10, k * .06, 5, 6, { bi: 0 }); const nb = 3 + ((r() * 2.4) | 0); for (let q = 0; q < nb; q++) { const a = q * 2.4 + r(), d = q ? k * (.30 + .22 * r()) : 0, R = k * (q ? .40 + .16 * r() : .58), c = [x + Math.cos(a) * d, y + k * (q ? .85 + .42 * r() : 1.25), z + Math.sin(a) * d]; m.peau(Array.from({ length: 6 }, (_, j) => { const e = -1.45 + (j / 5) * 2.9; return Array.from({ length: 7 }, (_, i) => { const t = (i / 7) * PI * 2 + j * .4, f = R * (.84 + .34 * r()); return [c[0] + Math.cos(t) * Math.cos(e) * f, c[1] + Math.sin(e) * f * .82, c[2] + Math.sin(t) * Math.cos(e) * f]; }); }), 20, { vif: -.2 }); } }, .1); };

/** Les machines d'un toit : centrales d'air alignées, leur gaine, une trappe, un garde-corps. Repère local : x, z ; demi-tailles X, Z. */
const toit = (m, x, y, z, X, Z, g) => { const r = hasard(g), L = Z > X, l = L ? Z : X, p = L ? X : Z, P = (u, v) => (L ? [x + v, z + u] : [x + u, z + v]), D = (u, v) => (L ? [v, u] : [u, v]), n = Math.max(2, Math.round(l / .034));
  for (let i = 0; i < n; i++) { const u = -l * .72 + (1.44 * l * (i + .5)) / n, h = .007 + .004 * r(), [a, b] = P(u, -p * .30), [c, d] = D((l / n) * .52, p * .34); if (r() < .82) { m.boite([a, y + h, b], [c, h, d], r() < .6 ? 13 : 5, { b: .0014 }); m.boite([a, y + h * 2 + .0008, b], [c * .72, .0010, d * .72], 6, { b: 0 }); } }
  { const [a, b] = P(0, p * .28), [c, d] = D(l * .70, p * .10); m.boite([a, y + .006, b], [c, .0045, d], 6, { b: .001 }); } { const [a, b] = P(l * .60, p * .62), [c, d] = D(.010, .008); m.boite([a, y + .008, b], [c, .008, d], 5, { b: .0012 }); }
  T.forEach((s) => { const [a, b] = P(0, s * p * .96), [c, d] = D(l * .97, .0012); m.boite([a, y + .006, b], [c, .0012, d], 6, { b: 0 }); }); };

/* ------------------------------------------------------------------ l'enceinte */
function enceinte(m) {
  // la dalle de la base, ses joints, sa rampe
  m.dalle(ngone(40, 1.34), -.14, 0, 11, { b: .01 }); cycle(20, (i, a) => m.boite([Math.cos(a) * 1.08, .0012, Math.sin(a) * 1.08], [.18, .0012, .0022], 6, { b: 0, a: -a }));
  const n = 40, l = (PI * 1.39) / n;
  cycle(n, (i, a) => { const d = Math.abs(((a + PI * 3) % (2 * PI)) - PI), porte = Math.abs(d - PI) < .12; if (porte) return; m.dans({ a: -a }, () => {
    // glacis de béton, parement blindé, chemin de ronde, parapet ; la bande bleue de la colonie court tout autour
    m.profil([[1.27, -.14], [1.545, -.14], [1.440, .045], [1.415, .10], [1.27, .10]], -l * 1.03, l * 1.03, 11, { b: .006 });
    m.profil([[1.300, .095], [1.418, .095], [1.396, .172], [1.300, .150]], -l * .97, l * .97, i % 2 ? 13 : 5, { b: .006 });
    m.profil([[1.352, .150], [1.397, .150], [1.386, .208], [1.362, .208]], -l * .90, l * .90, i % 5 === 2 ? 9 : 13, { b: .005 });
    m.boite([1.4245, .078, 0], [.006, .0075, l * .985], 7, { b: 0, i: .42 }); m.boite([1.300, .1525, 0], [.030, .004, l], 6, { b: 0 });
    m.profil([[1.40, -.14], [1.575, -.14], [1.446, .060], [1.402, .188], [1.376, .188]], l - .014, l + .014, 6, { b: .004 });
    if (i % 4 === 1) m.boite([1.484, -.010, 0], [.010, .032, l * .46], 5, { b: .004, i: .52 });
  }); });
}
/** Un pylône émetteur : c'est de là que part le bouclier. Socle, fût à pans, bague de lumière, trois griffes autour d'un foyer. */
const pylone = (m, a) => m.part(.5, () => m.dans({ p: [Math.cos(a) * 1.355, 0, Math.sin(a) * 1.355], a: -a }, () => {
  m.dalle(ngone(8, .100, .3927), -.14, .185, 11, { k: .86, b: .007 }); m.dalle(ngone(8, .074, .3927), .185, .330, 13, { k: .82, b: .006 }); m.dalle(ngone(8, .068, .3927), .330, .358, 7, { b: 0 }); m.dalle(ngone(8, .078, .3927), .356, .378, 5, { k: .92, b: .004 });
  cycle(4, (i, t) => m.dans({ a: -t - .785 }, () => { m.profil([[.045, .18], [.098, .16], [.070, .372], [.056, .372]], -.009, .009, 6, { b: .003 }); })); m.boite([.066, .26, 0], [.004, .045, .012], 9, { b: 0, i: .1 });
  m.cyl([0, .376, 0], [0, .400, 0], .036, .030, 14, 6); boule(m, [0, .432, 0], .021, 7, 14); cycle(3, (i, t) => m.dans({ a: -t }, () => { m.profil([[.030, .378], [.052, .378], [.058, .430], [.034, .478], [.028, .472], [.042, .428]].slice(0, 4), -.006, .006, 6, { b: .002 }); }));
}), .9);
/** Un bastion : la plate-forme d'une tourelle, avancée sur le mur. */
const bastion = (m, a) => m.dans({ p: [Math.cos(a) * 1.375, 0, Math.sin(a) * 1.375], a: -a }, () => { m.dalle(ngone(8, .150, .3927), -.14, .150, 11, { k: .80, b: .008 }); m.dalle(ngone(8, .124, .3927), .148, .178, 5, { k: .95, b: .005, mh: 6 }); m.dalle(ngone(8, .126, .3927), .156, .163, 7, { b: 0 }); });
/** La porte : deux piles, un linteau, un vantail à lames fermé, sa rampe et ses feux. */
function porte(m) {
  m.dans({ a: PI }, () => {
    m.profil([[1.26, -.14], [1.98, -.17], [1.98, -.115], [1.46, .004], [1.26, .004]], -.128, .128, 11, { b: .006 }); T.forEach((s) => { m.profil([[1.40, -.14], [1.96, -.17], [1.96, -.085], [1.46, .038], [1.40, .038]], s * .128, s * .146, 5, { b: .004 }); m.boite([1.70, -.0265, s * .137], [.255, .003, .004], 7, { b: 0, i: -.242 }); });
    m.part(.4, () => { T.forEach((s) => { m.profil([[1.24, -.14], [1.56, -.14], [1.468, .19], [1.418, .345], [1.28, .345]], s * .130, s * .222, 13, { b: .010 }); m.profil([[1.30, -.14], [1.600, -.14], [1.492, .205], [1.40, .265]], s * .158, s * .194, 5, { b: .007 }); m.boite([1.498, .10, s * .134], [.010, .115, .004], 7, { b: 0, i: .28 }); m.boite([1.35, .352, s * .176], [.055, .010, .034], 6, { b: .004 }); m.boite([1.408, .352, s * .176], [.004, .0035, .024], 14, { b: 0 }); });
      m.boite([1.375, .275, 0], [.070, .046, .134], 5, { b: .010, t: [.10, 0] }); m.boite([1.449, .277, 0], [.004, .008, .108], 7, { b: 0, i: .08 }); m.boite([1.452, .306, 0], [.003, .010, .040], 9, { b: 0, i: .08 });
      for (let i = 0; i < 6; i++) m.boite([1.396 - (i % 2) * .006, .020 + i * .040, 0], [.018, .0185, .130], i % 2 ? 6 : 5, { b: .004 }); m.boite([1.415, .118, 0], [.004, .105, .0035], 14, { b: 0 }); }, .5);
  });
}

/* ------------------------------------------------------------------ les quartiers (repère local : x vers le dehors, z le long de l'anneau) */
const LOTS = {
  // la caserne et l'atelier des véhicules : deux hangars, la cour, les blindés prêts à sortir
  caserne(m) {
    [[-.118, 1], [.118, 0]].forEach(([z, o]) => m.part(.22, () => m.dans({ p: [1.105, .004, z] }, () => voute(m, .125, .100, .150, { ouvert: o, mat: 13, n: 3 })))); bloc(m, 1.10, .262, .110, .150, .036, 11, { mat: 5 }); bloc(m, 1.16, -.262, .060, .200, .036, 12, { mat: 13 });
    gare(m, .955, -.150, PI, 1); gare(m, .955, -.075, PI, 1); gare(m, .950, .240, .4, 1); m.boite([1.106, .004, 0], [.14, .003, .004], 14, { b: 0 }); m.boite([.975, .118, .118], [.004, .014, .050], 9, { b: 0 });
  },
  // l'entrepôt et le quai : la halle, les conteneurs, le portique qui les range
  entrepot(m) {
    m.part(.18, () => { m.boite([1.155, .075, 0], [.075, .075, .27], 5, { b: .008, mh: 11, t: [.06, .01] }); for (let i = -4; i <= 4; i++) { m.boite([1.155, .078, i * .062], [.080, .078, .006], 6, { b: .002, t: [.06, 0] }); if (i < 4) m.boite([1.078, .046, (i + .5) * .062], [.004, .040, .022], i % 3 ? 13 : 14, { b: 0 }); } m.boite([1.155, .160, 0], [.045, .010, .22], 6, { b: .004 }); });
    conteneurs(m, .945, -.235, 0, 1, 9, 21); m.part(.24, () => { T.forEach((s) => { m.boite([.890, .115, s * .262], [.007, .115, .010], 13, { b: .002 }); m.boite([1.018, .115, s * .262], [.007, .115, .010], 13, { b: .002 }); m.boite([.954, .226, s * .262], [.080, .010, .012], 13, { b: .003 }); }); m.boite([.954, .240, 0], [.020, .012, .285], 13, { b: .003 }); m.boite([.954, .222, .06], [.026, .012, .024], 5, { b: .003 }); T.forEach((s) => m.cyl([.954 + s * .02, .21, .06], [.954 + s * .04, .166, .06], .0016, .0016, 5, 6, { bi: 0 })); m.boite([.954, .144, .06], [.054, .020, .022], 9, { b: .003 }); for (let q = -2; q <= 2; q++) m.boite([.954 + q * .021, .144, .06], [.003, .0205, .0232], 6, { b: 0 }); m.boite([.933, .240, 0], [.002, .004, .27], 7, { b: 0 }); });
  },
  // la centrale : l'enceinte du réacteur, ses anneaux de charge, deux tours de refroidissement
  centrale(m) {
    m.part(.30, () => { m.dalle(ngone(12, .118).map(([x, z]) => [x + 1.08, z - .125]), 0, .045, 11, { k: .94, b: .006, c: [1.08, -.125] }); m.cyl([1.08, .04, -.125], [1.08, .135, -.125], .094, .094, 28, 13, { bi: .04 }); m.peau(Array.from({ length: 7 }, (_, j) => { const e = (j / 6) * 1.50; return ngone(28, .094 * Math.cos(e)).map(([x, z]) => [x + 1.08, .133 + Math.sin(e) * .092, z - .125]); }), 13, { vif: .5 });
      [.060, .098].forEach((y) => m.cyl([1.08, y, -.125], [1.08, y + .009, -.125], .0965, .0965, 28, 7, { bi: 0 })); cycle(8, (i, a) => m.boite([1.08 + Math.cos(a) * .097, .088, -.125 + Math.sin(a) * .097], [.010, .050, .009], 5, { b: .003, a: -a })); m.cyl([1.08, .222, -.125], [1.08, .246, -.125], .026, .022, 14, 6); m.boite([1.08, .250, -.125], [.010, .004, .010], 14, { b: 0 }); }, .4);
    [[1.140, .080, .082], [1.140, .235, .066]].forEach(([x, z, r]) => m.part(.28, () => { const h = r * 3.1, L = (y, e) => ngone(26, r * (.70 + .30 * Math.pow(Math.abs(y - .72) / .72, 1.7)) * e).map(([u, v]) => [u + x, y * h, v + z]); m.peau([0, .12, .28, .45, .60, .75, .88, 1].map((y) => L(y, 1)), 13, { vif: .3, bouts: [0, 0] }); m.peau([1, .9, .7].map((y) => L(y, .93)), 6, { vif: .3, bouts: [0, 1] }); m.peau([[.995, .92], [1.02, .92], [1.02, 1.02], [.985, 1.03]].map(([y, e]) => L(y, e)), 13, { vif: .5, bouts: [0, 0] }); m.anneau([x, h * .70, z], r * .705, .003, .003, 7, 7, 26); cycle(13, (i, a) => m.boite([x + Math.cos(a) * r * .98, .010, z + Math.sin(a) * r * .98], [.006, .014, .005], 6, { b: 0, a: -a })); }, .7));
    tuyau(m, [[1.02, .05, -.03], [.96, .05, -.03], [.96, .05, .16], [1.09, .05, .16]], .011, 13); tuyau(m, [[1.02, .025, -.02], [.935, .025, -.02], [.935, .025, .21], [1.09, .025, .21]], .008, 5); bloc(m, .965, -.255, .045, .085, .035, 31, { mat: 5 });
  },
  // la raffinerie : colonnes de distillation, cuves, nappe de conduites, la torchère
  raffinerie(m) {
    cuve(m, 1.165, -.200, .068, .110); cuve(m, 1.165, -.052, .062, .140); cuve(m, 1.170, .082, .055, .095, 5); [[1.03, .205, .030, .300], [1.115, .225, .024, .245]].forEach(([x, z, r, h], i) => m.part(h, () => { m.cyl([x, 0, z], [x, .03, z], r * 1.7, r * 1.5, 14, 11); m.cyl([x, .03, z], [x, h, z], r, r * .92, 18, 13); m.cyl([x, h, z], [x, h + r * .8, z], r * .90, r * .25, 18, 13, { bi: 0 }); for (let k = 1; k < 5; k++) { m.cyl([x, h * k * .2, z], [x, h * k * .2 + .006, z], r * 1.45, r * 1.45, 16, 6, { bi: 0 }); m.anneau([x, h * k * .2 + .020, z], r * 1.42, .0016, .0016, 6, 6, 16); } m.boite([x - r * 1.05, h * .5, z], [.003, h * .42, .004], i ? 14 : 7, { b: 0 }); }));
    [.018, .036, .054].forEach((y, i) => tuyau(m, [[.985 + i * .012, y, .245], [.985 + i * .012, y, -.235 + i * .03], [1.10, y, -.235 + i * .03]], .0075, i === 1 ? 13 : 5)); for (let i = 0; i < 6; i++) m.boite([.997, .034, .20 - i * .08], [.026, .034, .004], 6, { b: .001 }); m.part(.42, () => treillis(m, [1.205, 0, .285], [1.205, .400, .285], .022, .010, 7, .0036), .9); m.cyl([1.205, 0, .285], [1.205, .425, .285], .006, .008, 8, 13); bloc(m, .950, .02, .030, .070, .075, 41, { mat: 5 });
  },
  // la fonderie : la halle aux sheds vitrés, ses deux cheminées, la coulée qu'on devine par la porte
  fonderie(m) {
    m.part(.26, () => { m.boite([1.100, .070, 0], [.115, .070, .235], 5, { b: .008 }); for (let i = 0; i < 5; i++) { const z = -.188 + i * .094; m.dans({ p: [1.100, 0, z], a: PI / 2 }, () => { m.profil([[-.045, .138], [.045, .138], [.045, .152], [-.030, .200], [-.045, .200]], -.112, .112, 13, { b: .003 }); m.boite([-.046, .172, 0], [.002, .019, .100], i % 2 ? 14 : 7, { b: 0 }); }); } for (let i = -4; i <= 4; i++) m.boite([.984, .070, i * .052], [.006, .070, .005], 6, { b: .001 }); m.boite([.980, .045, -.026], [.004, .043, .022], 14, { b: 0 }); m.boite([.980, .045, .130], [.004, .043, .022], 14, { b: 0 }); m.boite([.981, .110, 0], [.003, .010, .205], 12, { b: 0 }); });
    [[1.20, .105], [1.20, -.105]].forEach(([x, z]) => m.part(.42, () => { m.dalle(ngone(8, .034, .3927).map(([a, b]) => [a + x, b + z]), 0, .17, 11, { k: .80, b: .004, c: [x, z] }); m.cyl([x, .17, z], [x, .385, z], .024, .019, 16, 13); [.24, .31, .375].forEach((y) => m.cyl([x, y, z], [x, y + .008, z], .0245, .0245, 16, y > .37 ? 14 : 6, { bi: 0 })); }, .9)); galerie(m, [.93, .06, -.265], [1.09, .15, -.215], .022, { appuis: 1 }); gare(m, .935, .06, 1.57); 
  },
  // les serres : trois nefs de verre, les rangs de culture et leur lumière
  serres(m) {
    for (let i = 0; i < 3; i++) { const x = .965 + i * .098, L = .235 + i * .020; m.part(.09, () => { m.boite([x, .010, 0], [.043, .012, L + .008], 11, { b: .003 }); const A = (k, y0 = .02) => Array.from({ length: 9 }, (_, j) => { const a = PI * (j / 8); return [x + Math.cos(a) * .039 * k, y0 + Math.pow(Math.sin(a), .8) * .068 * k]; }); m.peau([-L, L].map((z) => A(1).map(([u, y]) => [u, y, z])), 21, { vif: .9 }); for (let k = 0; k <= 10; k++) { const z = -L + (2 * L * k) / 10; m.peau([z - .0035, z + .0035].map((q) => A(1.05).map(([u, y]) => [u, y, q])), 13, { vif: .9 }); } m.boite([x, .0935, 0], [.006, .0035, L], 13, { b: 0 }); T.forEach((s) => m.boite([x, .036, s * (L + .010)], [.026, .024, .006], 5, { b: .003 })); }, .3); }
    m.cyl([1.225, 0, .245], [1.225, .115, .245], .026, .026, 16, 13); m.cyl([1.225, .115, .245], [1.225, .132, .245], .026, .008, 16, 5, { bi: 0 }); m.cyl([1.225, 0, -.245], [1.225, .115, -.245], .026, .026, 16, 13); m.cyl([1.225, .115, -.245], [1.225, .132, -.245], .026, .008, 16, 5, { bi: 0 }); tuyau(m, [[1.225, .03, .245], [1.225, .03, -.245]], .006, 5);
  },
  // la foreuse : le derrick au-dessus de son puits, la salle des machines, les bacs à minerai
  foreuse(m) {
    m.part(.46, () => { m.dalle(ngone(8, .115, .3927).map(([x, z]) => [x + 1.09, z + .06]), 0, .030, 11, { k: .95, b: .005, c: [1.09, .06], mh: 6 }); [[1, 1], [1, -1], [-1, 1], [-1, -1]].forEach(([p, q]) => m.cyl([1.09 + p * .078, .02, .06 + q * .078], [1.09 + p * .020, .430, .06 + q * .020], .0070, .0050, 8, 13)); for (let k = 1; k < 7; k++) { const e = 1 - k / 7, w = .020 + .058 * e, y = .02 + .41 * (1 - e), w2 = .020 + .058 * (e + 1 / 7), y2 = y - .41 / 7; T.forEach((s) => { m.boite([1.09 + s * w, y, .06], [.003, .003, w], 13, { b: 0 }); m.boite([1.09, y, .06 + s * w], [w, .003, .003], 13, { b: 0 }); T.forEach((t) => { m.cyl([1.09 + s * w2, y2, .06 - t * w2], [1.09 + s * w, y, .06 + t * w], .0024, .0024, 5, 6, { bi: 0 }); m.cyl([1.09 - t * w2, y2, .06 + s * w2], [1.09 + t * w, y, .06 + s * w], .0024, .0024, 5, 6, { bi: 0 }); }); }); } m.boite([1.09, .440, .06], [.032, .014, .032], 5, { b: .004 }); m.boite([1.09, .462, .06], [.006, .006, .006], 14, { b: 0 }); m.cyl([1.09, .43, .06], [1.09, .02, .06], .0085, .0085, 10, 6); m.boite([1.09, .215, .06], [.024, .032, .024], 9, { b: .005 }); m.cyl([1.09, .030, .06], [1.09, .040, .06], .030, .030, 18, 14); }, .8);
    bloc(m, 1.12, -.175, .085, .095, .070, 61, { mat: 13 }); bloc(m, .960, -.215, .035, .060, .050, 62, { mat: 5 }); galerie(m, [1.03, .05, .04], [.955, .085, -.17], .018, { appuis: 1 }); [0, 1, 2].forEach((i) => { const z = .215 + i * .0; m.boite([.955 + i * .088, .022, z + .045], [.036, .022, .030], 5, { b: .003, t: [-.14, -.14] }); m.boite([.955 + i * .088, .044, z + .045], [.030, .006, .024], 16, { b: .004 }); });
  },
  // le radar et le laboratoire : la grande parabole, sa petite sœur, la baie de calcul
  radar(m) {
    bloc(m, 1.115, .165, .095, .110, .090, 71, { mat: 13 }); bloc(m, .960, .200, .032, .070, .065, 72, { mat: 5 }); m.part(.45, () => { m.dalle(ngone(8, .085, .3927).map(([x, z]) => [x + 1.09, z - .11]), 0, .090, 11, { k: .88, b: .006, c: [1.09, -.11], mh: 5 }); m.cyl([1.09, .09, -.11], [1.09, .180, -.11], .034, .026, 16, 13); m.cyl([1.09, .175, -.11], [1.09, .195, -.11], .040, .040, 18, 6); T.forEach((s) => m.boite([1.09, .225, -.11 + s * .044], [.018, .045, .007], 5, { b: .003, t: [.3, 0] }));
      m.dans({ p: [1.09, .255, -.11], a: .55, i: .62 }, () => { const R = .118, P = (k, e) => ngone(30, R * k).map(([y, z]) => [.020 + k * k * .052 + e, y, z]); m.peau([.06, .28, .5, .72, .9, 1].map((k) => P(k, 0)), 13, { vif: .2, bouts: [1, 0] }); m.peau([1, .72, .4, .1].map((k) => P(k, -.008)), 6, { vif: .2, bouts: [0, 1] }); m.peau([P(1, .003), P(1.03, .003), P(1.03, -.012), P(1, -.012)], 5, { vif: .4, bouts: [0, 0] }); cycle(3, (i, a) => m.cyl([.066, Math.cos(a) * R * .86, Math.sin(a) * R * .86], [.150, 0, 0], .0026, .0020, 5, 6, { bi: 0 })); m.cyl([.140, 0, 0], [.162, 0, 0], .012, .008, 10, 14); m.boite([-.010, 0, 0], [.030, .024, .024], 5, { b: .006 }); }); }, .8);
    m.dans({ p: [1.15, .125, .205], a: -.7, i: .5 }, () => { const P = (k) => ngone(18, .040 * k).map(([y, z]) => [.022 + k * k * .018, y, z]); m.cyl([0, 0, 0], [.020, 0, 0], .008, .006, 8, 6); m.peau([.1, .5, 1].map(P), 13, { vif: .2, bouts: [1, 0] }); m.peau([1, .5, .1].map((k) => P(k).map(([x, y, z]) => [x - .003, y, z])), 6, { vif: .2, bouts: [0, 1] }); }); treillis(m, [1.20, .10, .10], [1.20, .34, .10], .010, .004, 7, .0024); m.boite([1.20, .345, .10], [.004, .004, .004], 14, { b: 0 });
  },
  // le spatioport : l'aire surélevée, ses feux, la navette posée, la rampe de chargement
  spatioport(m) {
    m.part(.24, () => { const c = [1.075, 0]; m.dalle(ngone(8, .190, .3927).map(([x, z]) => [x + c[0], z]), .105, .135, 5, { b: .006, mh: 6 }); m.dalle(ngone(8, .197, .3927).map(([x, z]) => [x + c[0], z]), .114, .122, 7, { b: 0 }); cycle(8, (i, a) => { const x = c[0] + Math.cos(a) * .150, z = Math.sin(a) * .150; m.profil([[x - .012, 0], [x + .012, 0], [x + .008, .110], [x - .008, .110]], z - .012, z + .012, 11, { b: .003 }); }); m.boite([c[0], .050, 0], [.090, .050, .090], 13, { b: .006 }); [.115, .060].forEach((R) => cycle(28, (i, a) => { if (R > .1 && i % 7 === 0) return; m.boite([c[0] + Math.cos(a) * R, .1365, Math.sin(a) * R], [.0028, .0012, (PI * R) / 28 - .001], R > .1 ? 13 : 9, { b: 0, a: -a }); })); cycle(12, (i, a) => m.boite([c[0] + Math.cos(a) * .172, .139, Math.sin(a) * .172], [.004, .004, .004], i % 3 ? 7 : 14, { b: 0 })); }, .4);
    m.dans({ p: [1.075, .138, 0], a: .5 }, () => { m.coque([[-.115, .018, .014, .012, .030], [-.090, .032, .026, .018, .032], [-.02, .036, .032, .020, .034], [.055, .028, .024, .018, .032], [.105, .012, .010, .010, .028], [.125, .003, .003, .003, .025]], 13, { n: 20, e: 3 }); m.boite([.066, .048, 0], [.024, .006, .015], 8, { b: .003, t: [.3, .2] }); T.forEach((s) => { m.profil([[-.10, .026], [.02, .026], [-.045, .032], [-.10, .032]], s * .030, s * .098, 5, { b: .002, k1: 1 }); m.cyl([-.125, .034, s * .045], [-.055, .034, s * .045], .013, .015, 12, 6); m.cyl([-.128, .034, s * .045], [-.122, .034, s * .045], .010, .010, 12, 14, { bi: 0 }); m.boite([-.02, .006, s * .024], [.004, .010, .004], 6, { b: 0 }); }); m.boite([-.01, .068, 0], [.045, .002, .006], 9, { b: 0 }); });
    bloc(m, 1.165, .262, .055, .120, .040, 81, { mat: 13 }); bloc(m, 1.165, -.262, .055, .085, .040, 82, { mat: 5 }); conteneurs(m, .935, .215, 0, 1, 2, 83); conteneurs(m, .935, -.265, 0, 1, 2, 84); T.forEach((s) => m.boite([.93, .05, s * .05], [.075, .004, .003], 7, { b: 0, i: .9 })); m.profil([[.862, 0], [.905, 0], [.905, .118]].map(([x, y]) => [x + .01, y]), -.045, .045, 11, { b: .003 });
  },
};
const PLACES = [null, 'caserne', 'centrale', 'fonderie', 'foreuse', 'spatioport', 'radar', 'serres', 'raffinerie', 'entrepot'];

/* ------------------------------------------------------------------ le cœur */
/** La couronne des logements : neuf immeubles en arc, de plus en plus hauts vers le fond ; terrasses plantées, toits techniques. */
function logements(m) {
  m.dans({ a: 0 }, () => { arc(m, .60, .815, 0, PI, -.02, .030, 11, { n: 40, b: .003, mh: 11, jeu: .001 }); cycle(40, (i, a) => { if (Math.abs(a - PI) > .1) m.boite([Math.cos(a) * .8195, .016, Math.sin(a) * .8195], [.002, .0035, .060], 7, { b: 0, a: -a }); }); });
  for (let i = 1; i < 10; i++) { const a = PI + i * SECT, r = hasard(200 + i * 7), bk = .5 + .5 * Math.cos(a), da = SECT * .425, H = .062 + .150 * Math.pow(bk, 1.2) + .030 * r(), y = .030, M = i % 3 === 1 ? 13 : i % 3 === 2 ? 5 : 11;
    m.part(H, () => { arc(m, .640, .800, a, da, y, y + .016, 6, { n: 3 }); arc(m, .645, .795, a, da * .985, y + .014, y + H * .62, 12, { n: 3, fruit: .010, mh: 11 }); arc(m, .640, .800 - .008, a, da, y + H * .60, y + H * .60 + .012, M, { n: 3 }); arc(m, .642, .748, a + (r() - .5) * .08, da * .74, y + H * .60 + .010, y + H, 12, { n: 2, fruit: .004, mh: 6 }); arc(m, .638, .754, a + (r() - .5) * .02, da * .76, y + H - .003, y + H + .009, 13, { n: 2 });
      for (let q = 0; q <= 3; q++) { const t = a - da + (2 * da * q) / 3; m.dans({ a: -t }, () => m.profil([[.785, y], [.812, y], [.800, y + H * .60 + .010], [.780, y + H * .60 + .010]], -.0055, .0055, M === 11 ? 6 : M, { b: .002 })); } });
    // la terrasse : bacs plantés, machines sur le toit
    for (let q = -1; q <= 1; q++) { const t = a + q * da * .60; m.boite([Math.cos(t) * .772, y + H * .60 + .016, Math.sin(t) * .772], [.010, .006, .040], q ? 20 : 6, { b: .003, a: -t }); } m.dans({ a: -a }, () => { toit(m, .695, y + H + .008, 0, .044, .100, 300 + i); if (i % 2) { m.cyl([.70, y + H, .04], [.70, y + H + .075, .04], .0022, .0010, 5, 6, { bi: 0 }); m.boite([.70, y + H + .076, .04], [.0025, .0025, .0025], 14, { b: 0 }); } m.boite([.755, y + H * .80, 0], [.003, H * .10, .020], 9, { b: 0 }); }); }
}
/** La tour de commandement : derrière le dôme, elle voit toute l'enceinte. */
const commandement = (m) => m.part(.95, () => m.dans({ p: [.725, .03, .0] }, () => {
  m.dalle(ngone(6, .118), 0, .070, 11, { k: .92, b: .006 }); m.dalle(ngone(6, .070), .068, .580, 12, { k: .80, b: .006 }); cycle(3, (i, a) => m.dans({ a: -a }, () => { m.profil([[.045, .06], [.110, .06], [.064, .575], [.040, .590]], -.013, .013, 13, { b: .005 }); m.boite([.087, .32, 0], [.003, .20, .004], 7, { b: 0, i: .088 }); }));
  m.dalle(ngone(6, .070), .570, .622, 5, { k: 1.65, b: .005 }); m.dalle(ngone(6, .110), .622, .672, 8, { k: 1.10, b: .003 }); cycle(6, (i, a) => m.cyl([Math.cos(a) * .110, .622, Math.sin(a) * .110], [Math.cos(a) * .121, .672, Math.sin(a) * .121], .0045, .0045, 6, 13)); m.dalle(ngone(6, .128), .672, .696, 13, { k: .90, b: .005 }); m.dalle(ngone(6, .131), .678, .684, 7, { b: 0 }); m.dalle(ngone(6, .072), .696, .735, 5, { k: .75, b: .005 }); m.cyl([0, .73, 0], [0, .930, 0], .0060, .0018, 7, 6); m.boite([0, .932, 0], [.004, .004, .004], 14, { b: 0 }); T.forEach((s) => m.cyl([.03 * s, .73, .02], [.03 * s, .815, .02], .0024, .0012, 5, 6, { bi: 0 })); m.dans({ p: [-.030, .742, -.030], a: .8 }, () => m.boite([0, .018, 0], [.005, .012, .034], 13, { b: .002 }));
}), .95);
/** Le dôme : son collier et ses contreforts, douze arcs maîtres, les meneaux, le parc et l'arbre-tour. */
function dome(m) {
  const { r: R, y: Y, n, par } = VERRIERE, C = [0, Y, 0], S = (e, a, k = 1) => [Math.cos(e) * Math.cos(a) * R * k, Y + Math.sin(e) * R * k, Math.cos(e) * Math.sin(a) * R * k];
  arc(m, .535, .620, 0, PI, -.02, .060, 11, { n: 36, fruit: .022, b: .004, jeu: .001 }); arc(m, .545, .592, 0, PI, .058, .084, 13, { n: 36, fruit: .008, b: .003, jeu: .001 }); m.anneau([0, .066, 0], .5965, .0035, .0045, 7, 7, 72);
  cycle(12, (i, a) => m.dans({ a: -a }, () => { m.profil([[.550, .02], [.640, .02], [.632, .050], [.578, .150], [.553, .172]], -.0105, .0105, 5, { b: .003 }); m.boite([.612, .100, 0], [.003, .030, .004], i % 3 ? 13 : 9, { b: 0, i: .52 }); }));
  const mer = (a, e1, k) => Array.from({ length: k + 1 }, (_, j) => S((e1 * j) / k, a)); cycle(12, (i, a) => nervure(m, mer(a, 1.44, 15), C, .0078, .0100, 13)); cycle(n, (i, a) => { if (i % 2) nervure(m, mer(a, par[3], 11), C, .0036, .0055, 6); });
  par.forEach((e, j) => nervure(m, Array.from({ length: 72 }, (_, i) => S(e, (i / 72) * PI * 2)), C, j % 2 ? .0042 : .0058, .0070, j % 2 ? 6 : 13, 1)); cycle(12, (i, a) => par.forEach((e, j) => { if (j < 4) { const p = S(e, a, 1.012); m.boite(p, [.0095, .0095, .0095], 5, { b: .003, a: -a, i: e }); } }));
  m.part(.8, () => { const y = Y + R; m.cyl([0, y - .012, 0], [0, y + .014, 0], .078, .062, 24, 13); m.cyl([0, y + .010, 0], [0, y + .017, 0], .066, .066, 24, 7, { bi: 0 }); m.cyl([0, y + .014, 0], [0, y + .040, 0], .040, .022, 16, 5); m.cyl([0, y + .03, 0], [0, y + .150, 0], .0060, .0020, 7, 6); m.boite([0, y + .152, 0], [.0045, .0045, .0045], 14, { b: 0 }); cycle(3, (i, a) => m.cyl([Math.cos(a) * .04, y + .02, Math.sin(a) * .04], [0, y + .09, 0], .0018, .0018, 5, 6, { bi: 0 })); }, .95);
  // le parc : une butte, une allée en croix, un bassin, des bosquets
  const h = (x, z) => .060 + .030 * Math.max(0, 1 - Math.hypot(x, z) / .30) + .010 * Math.sin(x * 11 + 1) * Math.cos(z * 9), g = 26, q = .535; for (let i = 0; i < g; i++) for (let j = 0; j < g; j++) { const X = (k) => -q + (2 * q * k) / g, P = [[i, j], [i, j + 1], [i + 1, j + 1], [i + 1, j]].map(([a, b]) => { let x = X(a), z = X(b); const d = Math.hypot(x, z); if (d > q) { x *= q / d; z *= q / d; } return [x, h(x, z), z]; }); if (P.every(([x, , z]) => Math.hypot(x, z) > q - 1e-3)) continue; m.face(P, 20); }
  cycle(4, (i, a) => { for (let k = 0; k < 7; k++) { const d = .115 + k * .060, x = Math.cos(a) * d, z = Math.sin(a) * d; m.boite([x, h(x, z) + .002, z], [.028, .003, .016], 11, { b: .001, a: -a }); if (k % 2) T.forEach((s) => m.boite([x - Math.sin(a) * s * .021, h(x, z) + .008, z + Math.cos(a) * s * .021], [.0022, .007, .0022], 7, { b: 0 })); } }); cycle(30, (i, a) => { const x = Math.cos(a) * .325, z = Math.sin(a) * .325; m.boite([x, h(x, z) + .002, z], [.011, .003, .031], 11, { b: .001, a: -a }); });
  m.dalle(ngone(14, .066).map(([x, z]) => [x * 1.25 - .17, z * .9 + .19]), .055, .0775, 8, { b: .002 }); m.dalle(ngone(14, .072).map(([x, z]) => [x * 1.25 - .17, z * .9 + .19]), .050, .0745, 11, { b: .002 });
  const r = hasard(88); let nb = 0; for (let i = 0; i < 400 && nb < 96; i++) { const a = r() * PI * 2, d = .11 + Math.sqrt(r()) * .39, x = Math.cos(a) * d, z = Math.sin(a) * d, u = Math.abs(((a / (PI / 2)) % 1) - .5); if (d > .505 || u > .5 - .040 / d || Math.abs(d - .325) < .022 || Math.hypot((x + .17) / 1.25, (z - .19) / .9) < .085) continue; nb++; arbre(m, x, h(x, z), z, .022 + .024 * r() * (1.1 - d), 500 + i); }
  // l'arbre-tour : l'air et l'eau de la base ; des plateaux plantés autour d'un fût
  m.part(.42, () => { m.cyl([0, .06, 0], [0, .400, 0], .038, .028, 18, 12); m.cyl([0, .07, 0], [0, .088, 0], .085, .070, 20, 11); [[.165, .098], [.245, .084], [.325, .070]].forEach(([y, R2], k) => { m.cyl([0, y, 0], [0, y + .011, 0], R2 * .72, R2, 26, 13); m.cyl([0, y + .010, 0], [0, y + .016, 0], R2 * .985, R2 * .985, 26, 7, { bi: 0 }); m.cyl([0, y + .012, 0], [0, y + .022, 0], R2 * .93, R2 * .86, 26, 20); cycle(7, (i, a) => arbre(m, Math.cos(a + k) * R2 * .66, y + .020, Math.sin(a + k) * R2 * .66, .018 + .006 * ((i * 7) % 3), 900 + k * 10 + i)); }); m.cyl([0, .395, 0], [0, .425, 0], .046, .036, 18, 13); m.cyl([0, .424, 0], [0, .432, 0], .030, .030, 18, 7, { bi: 0 }); }, .9);
}

/** La colonie entière. */
export function colonie() {
  const m = new Atelier(); enceinte(m); porte(m); const pyl = [18, 90, 162], bas = [42, 66, 114, 138]; pyl.forEach((d) => T.forEach((s) => pylone(m, PI + (s * d * PI) / 180))); bas.forEach((d) => T.forEach((s) => bastion(m, PI + (s * d * PI) / 180)));
  // la rocade et l'avenue : le bitume, les filets de lumière, la circulation
  cycle(40, (i, a) => { m.boite([Math.cos(a) * .860, .0016, Math.sin(a) * .860], [.036, .0016, .0665], 6, { b: 0, a: -a }); m.boite([Math.cos(a) * .860, .0040, Math.sin(a) * .860], [.0016, .0010, .026], 7, { b: 0, a: -a }); }); m.boite([-1.06, .0020, 0], [.25, .0020, .070], 6, { b: 0 }); T.forEach((s) => m.boite([-1.06, .0050, s * .072], [.24, .0030, .0032], 7, { b: 0 })); for (let i = 0; i < 4; i++) T.forEach((s) => { const x = -.92 - i * .10; m.cyl([x, 0, s * .098], [x, .070, s * .098], .0040, .0030, 6, 6, { bi: 0 }); m.boite([x, .072, s * .092], [.006, .003, .010], 7, { b: 0 }); });
  gare(m, -1.10, .034, PI); gare(m, -.96, -.034, 0, 1); [.35, 1.05, 1.9, 2.5, 3.7, 4.5, 5.3].forEach((a, i) => { const R = i % 2 ? .845 : .876; gare(m, Math.cos(a) * R, Math.sin(a) * R, -a + (i % 2 ? PI / 2 : -PI / 2), i === 3); });
  PLACES.forEach((n, i) => { if (n) m.dans({ a: -(PI + i * SECT) }, () => LOTS[n](m)); }); for (let i = 1; i < 11; i++) { const a = PI + (i - .5) * SECT; m.boite([Math.cos(a) * 1.08, .005, Math.sin(a) * 1.08], [.165, .0035, .0028], 7, { b: 0, a: -a }); }
  logements(m); commandement(m); dome(m);
  const P = (i, x, y, z, ...q) => { const a = PI + i * SECT, c = Math.cos(a), s = Math.sin(a); return [c * x - s * z, y, s * x + c * z, ...q]; }, ca = (d) => { const a = PI + (d * PI) / 180; return [Math.cos(a) * 1.375, .176, Math.sin(a) * 1.375, .15]; };
  return { ...m.fini(), h: .95, fumees: [P(2, 1.14, .262, .08, .055, 1), P(2, 1.14, .212, .235, .045, 1), P(3, 1.20, .40, .105, .028), P(3, 1.20, .40, -.105, .028)], flamme: P(8, 1.205, .43, .285), canons: [ca(138), ca(114), ca(66), ca(42), ca(-42), ca(-66), ca(-114), ca(-138)] };
}
