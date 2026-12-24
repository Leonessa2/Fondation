// D1463 : les structures de l'État dans le replay : Métropole, Capitale, Superviseur, barrage ; et les rochers du sol.
// D1708 : des villes-forteresses : plaques épaisses, contreforts à vérins, bandes de danger ; l'emblème est la fleur de lys.
import { Atelier, T, add, cycle, dot, hasard, ngone, nrm, sur } from './cinema-atelier.js';
import { ACI, CAMP, CLA, DANGER, FER, FEU, GRILLE, LUM, OR, antenne, echappement, insigne, module, plaque, projecteur, ventilo, verin } from './cinema-blindage.js';
import { cuve, parabole, voute } from './cinema-pieces.js';

/** Une tour (D1481, D1708) : quatre silhouettes trapues, des étages vitrés pris entre des ceintures de blindage, des piles aux angles, des machines sur le toit. */
function immeuble(m, x, z, w, h, g) {
  const r = hasard(g), q = h > .30 ? (r() * 4) | 0 : r() < .7 ? 2 : 4, tr = (c, d, M = FEU) => m.boite(c, d, M, { b: 0 }), cap = (y, W, D, e, M = ACI) => m.boite([0, y, 0], [W, e, D], M, { b: e * .5, mh: 11 }), toit = (y, W, D) => { const l = Math.min(W, D); if (r() < .35) ventilo(m, W * .2, y, 0, l * .42, { n: 8, pales: 4 }); m.boite([-W * .45, y + l * .14, D * .25 * (r() < .5 ? 1 : -1)], [W * .28, l * .16, D * .34], r() < .4 ? CLA : FER, { b: l * .05 }); if (h > .34 && r() < .6) antenne(m, -W * .5, y, -D * .5, h * .22, { bras: 2 }); };
  const piles = (W, D, y0, y1, e, M) => T.forEach((s) => T.forEach((t) => m.boite([s * W, (y0 + y1) / 2, t * D], [e, (y1 - y0) / 2, e], M, { b: e * .4 })));
  m.part(h, () => m.dans({ p: [x, .055, z], a: q === 1 ? .39 : 0 }, () => {
    m.boite([0, .014, 0], [w * 1.16, .022, w * 1.16], FER, { b: .004, t: [.05, .05] });
    if (q === 0) { // le bastion : un fût carré entre quatre piles, deux ceintures, une tête débordante
      const y1 = h * .56, y2 = h * .90; m.boite([0, h * .46, 0], [w * .80, h * .46, w * .80], 12, { b: w * .05 }); piles(w * .80, w * .80, 0, y1, w * .20, ACI); piles(w * .74, w * .74, y1, y2, w * .15, CLA); cap(y1, w * 1.0, w * 1.0, w * .11); cap(h * .24, w * .90, w * .90, w * .08, CLA); m.boite([0, h * .945, 0], [w * .98, h * .055, w * .98], ACI, { b: w * .10, t: [.10, .10], mh: 11 }); m.boite([0, y2, 0], [w * .90, w * .045, w * .90], CLA, { b: 0 }); T.forEach((s) => { tr([s * w * .985, h * .945, 0], [w * .02, h * .012, w * .52]); tr([0, h * .945, s * w * .985], [w * .52, h * .012, w * .02]); }); toit(h, w * .8, w * .8);
    } else if (q === 1) { // le tambour : huit pans, trois bagues épaisses, deux cheminées
      m.dalle(ngone(8, w * .92, .3927), 0, h * .64, 12, { k: .94, b: 0 }); m.dalle(ngone(8, w * .70, .3927), h * .64, h * .93, 12, { k: .92, b: 0 }); [[0, .10, 1.06, ACI], [.32, .39, 1.0, CLA], [.60, .68, 1.08, ACI], [.915, .97, .86, ACI]].forEach(([a, b, k, M]) => m.dalle(ngone(8, w * k, .3927), h * a, h * b, M, { k: .97, b: w * .05, mh: 11 })); m.dalle(ngone(8, w * .99, .3927), h * .575, h * .60, CLA, { b: 0 }); cycle(4, (i, a) => m.dans({ a: -a - .3927 }, () => m.profil([[w * .80, 0], [w * 1.16, 0], [w * 1.04, h * .30], [w * .96, h * .62], [w * .80, h * .62]], -w * .11, w * .11, ACI, { b: w * .04 }))); T.forEach((s) => echappement(m, s * w * .40, h * .965, 0, w * .16, h * .10 + w * .4, { n: 7 }));
    } else if (q === 2) { // les gradins : des blocs décalés, chacun sous son capot
      let y = 0, W = w, D = w * (.78 + r() * .22), dx = 0; const n = h > .22 ? 3 : 2; for (let i = 0; i < n; i++) { const H = i === n - 1 ? h - y : (h - y) * (.44 + r() * .2); m.dans({ p: [dx, 0, 0] }, () => { m.boite([0, y + H / 2, 0], [W * .94, H / 2, D * .94], i === 1 && r() < .4 ? ACI : 12, { b: W * .05 }); piles(W * .90, D * .90, y, y + H, W * .11, i % 2 ? CLA : ACI); cap(y + H, W * 1.04, D * 1.04, w * .070, i % 2 ? CLA : ACI); T.forEach((s) => tr([s * W * 1.045, y + H, 0], [W * .012, w * .020, D * .5], r() < .3 ? LUM : FEU)); }); y += H; W *= .68; D *= .72; dx += (r() - .5) * w * .22; } m.dans({ p: [dx, 0, 0] }, () => toit(y + w * .05, W * 1.2, D * 1.2));
    } else if (q === 3) { // les jumelles, prises dans un même blindage et réunies par un pont
      T.forEach((s) => { const H = s > 0 ? h : h * .86; m.boite([0, H / 2, s * w * .56], [w * .74, H / 2, w * .34], 12, { b: w * .04 }); T.forEach((t) => m.boite([t * w * .72, H / 2, s * w * .56], [w * .10, H / 2, w * .40], t * s > 0 ? ACI : CLA, { b: w * .05 })); m.boite([0, H * 1.005, s * w * .56], [w * .88, w * .10, w * .44], ACI, { b: w * .05, mh: 11 }); m.boite([0, H * .985 - w * .14, s * w * .56], [w * .85, w * .04, w * .41], CLA, { b: 0 }); }); [.30, .62].forEach((k) => { m.boite([0, h * k, 0], [w * .56, w * .20, w * .30], CLA, { b: w * .06 }); T.forEach((s) => tr([s * w * .575, h * k, 0], [w * .015, w * .06, w * .20], k > .5 ? LUM : FEU)); }); ventilo(m, 0, h + w * .10, w * .56, w * .28, { n: 9, pales: 4 });
    } else { // l'atelier bas : un caisson trapu, ses quatre piles, un volet peint et une grille
      const D = w * .88, H = h * .92, c = r(); m.boite([0, H / 2, 0], [w * .94, H / 2, D * .94], FER, { b: w * .05 }); piles(w * .90, D * .88, 0, H * 1.02, w * .15, ACI); cap(H, w * .98, D * .98, w * .08, CLA); T.forEach((s) => { sur(m, [0, H * .50, s * D * .94], [0, 0, s], () => { plaque(m, w * .64, H * .30, w * .07, c < .4 ? CAMP : c < .75 ? ACI : CLA, { boulons: 0 }); if (c > .75) m.boite([0, 0, w * .075], [w * .42, H * .16, w * .01], GRILLE, { b: 0 }); }); m.boite([s * w * .955, H * .66, 0], [w * .03, H * .022, D * .42], s > 0 ? FEU : LUM, { b: 0 }); m.boite([0, H * .13, s * D * .95], [w * .70, H * .05, w * .02], CLA, { b: 0 }); }); toit(H + w * .04, w * .8, D * .8);
    }
  }));
}
/** Métropole : une forêt de tours derrière son rempart, trois flèches maîtresses. */
export function metropole() {
  const m = new Atelier(), r = hasard(77);
  m.dalle(ngone(24, 1.45), -.12, .06, 11, { k: .97, b: .015 });
  cycle(24, (i, a) => m.dans({ a: -a }, () => {
// le rempart : une coque inclinée, ses grandes plaques, une galerie éclairée, un parapet épais ; un contrefort par pan
    const v = (i * 5) % 7; m.profil([[1.33, -.02], [1.490, -.06], [1.436, .115], [1.385, .130], [1.33, .130]], -.186, .186, FER, { b: .006 }); sur(m, [1.4640, .028, 0], [.955, .295, 0], () => { [-1, 1].forEach((q) => plaque(m, .078, .068, .010, v === 1 && q > 0 ? CAMP : (v + q) % 3 ? ACI : CLA, { x: q * .084 })); if (v === 3) m.boite([.084, 0, .011], [.050, .034, .002], GRILLE, { b: 0 }); });
    m.profil([[1.33, .125], [1.408, .125], [1.428, .185], [1.392, .228], [1.33, .228]], -.180, .180, ACI, { b: .010 }); m.boite([1.412, .128, 0], [.010, .006, .172], i % 2 ? LUM : FEU, { b: 0 }); sur(m, [1.413, .205, 0], [.76, .64, 0], () => plaque(m, .130, .018, .006, i % 3 ? CLA : ACI, { boulons: 0 }));
    m.dans({ a: .1309 }, () => { m.profil([[1.36, -.05], [1.560, -.090], [1.545, -.050], [1.470, .15], [1.440, .262], [1.36, .262]], -.030, .030, ACI, { b: .008 }); m.boite([1.540, -.058, 0], [.028, .026, .034], FER, { b: .003 }); m.boite([1.462, .200, 0], [.004, .020, .010], FEU, { b: 0, i: .26 }); if (i % 3 === 0) T.forEach((q) => verin(m, [1.520, -.040, q * .046], [1.430, .170, q * .046], .009, { n: 6 })); });
    if (i % 4 === 2) { m.dans({ p: [1.40, 0, .185] }, () => { m.dalle(ngone(8, .100, .3927), -.06, .270, ACI, { k: .86, b: .010 }); cycle(4, (k, t) => m.dans({ a: -t - .3927 }, () => m.profil([[.06, -.06], [.122, -.06], [.104, .270], [.06, .290]], -.016, .016, CLA, { b: .004 }))); m.dalle(ngone(8, .092, .3927), .270, .288, FER, { b: 0 }); m.dalle(ngone(8, .100, .3927), .288, .330, ACI, { k: .94, b: .008 }); m.dalle(ngone(8, .084, .3927), .330, .342, LUM, { b: 0 }); m.dalle(ngone(8, .090, .3927), .342, .372, ACI, { k: .74, b: .006 }); ventilo(m, 0, .370, 0, .036, { n: 12 }); antenne(m, .05, .37, .04, .13, { bras: 2 }); }); }
  }));
  const pas = .178;
  // les quartiers : peu de tours, larges, de plus en plus hautes vers le cœur ; les avenues restent libres
  for (let i = -7; i <= 7; i++) for (let j = -7; j <= 7; j++) {
    const x = i * pas, z = j * pas, d = Math.hypot(x, z), g = Math.exp(-d * d * 2.1), h = .07 + .12 * r() + g * (.26 + .62 * Math.pow(r(), 1.4)), w = .050 + .016 * r(), l = r();
    if (d > 1.24 || d < .26) continue;
    if (l < .12 && d > .5) { m.dalle(ngone(8, .078, .3927).map(([a, b]) => [a + x, b + z]), .055, .085, ACI, { k: .94, b: .005, c: [x, z], mh: 11 }); m.dalle(ngone(8, .070, .3927).map(([a, b]) => [a + x, b + z]), .085, .0885, FER, { b: 0 }); m.dalle(ngone(8, .060, .3927).map(([a, b]) => [a + x, b + z]), .0885, .0905, 11, { b: 0 }); if (l < .06) m.dans({ p: [x, .092, z], a: l * 90 }, () => { m.boite([0, .014, 0], [.038, .010, .012], CLA, { b: .003, t: [.2, .2] }); T.forEach((s) => { m.boite([-.012, .012, s * .024], [.022, .007, .008], CAMP, { b: .002 }); m.boite([-.035, .012, s * .024], [.002, .005, .006], FEU, { b: 0 }); }); }); else m.anneau([x, .0915, z], .040, .003, .002, 7, 7, 20); continue; }
    immeuble(m, x, z, w, h, i * 53 + j * 7 + 400);
    // au pied : des îlots bas et leurs machines
    for (let k = 0; k < 4; k++) { const a = k * 1.5708 + .785, q = .080, u = .010 + .012 * r(), H = .012 + .030 * r(); m.boite([x + Math.cos(a) * q, .06 + H, z + Math.sin(a) * q], [u, H, .010 + .010 * r()], r() < .4 ? 12 : r() < .5 ? CLA : ACI, { b: .003, mh: 11 }); }
  }
  // les avenues : deux filets continus, blanc dans un sens, ambre dans l'autre, une rue sur deux
  for (let i = -7; i <= 6; i++) for (const s of [0, 1]) { const u = (i + .5) * pas, L = Math.sqrt(Math.max(0, 1.28 * 1.28 - u * u)), grand = i % 2 === 0; if (L < .2) continue; for (const t of T) { const a = Math.abs(u) < .27 ? .27 : 0, l = (L - a) / 2, c = t * (a + l); T.forEach((q) => { const e = q * .007, h = [.0016, .0012, l]; if (!grand && q < 0) return; m.boite(s ? [u + e, .0615, c] : [c, .0615, u + e], s ? h : [h[2], h[1], h[0]], q < 0 ? 14 : 7, { b: 0 }); }); } }
  // passerelles suspendues entre les trois flèches et les quartiers hauts
  for (let i = 0; i < 14; i++) { const a = i * 2.4, d = .30 + .035 * i, y = .30 + .05 * (i % 5), b = a + .55 + r() * .4, A = [Math.cos(a) * d, y, Math.sin(a) * d], B = [Math.cos(b) * d * .92, y + .02, Math.sin(b) * d * .92]; m.part(y, () => { m.cyl(A, B, .0095, .0095, 6, ACI); m.cyl([A[0], y - .010, A[2]], [B[0], y + .010, B[2]], .0024, .0024, 6, 7); }, 1); }
  // les portes du rempart : quatre sas monumentaux
  cycle(4, (i, a) => m.dans({ a: -a - .39 }, () => { m.boite([1.43, .13, 0], [.055, .19, .13], ACI, { b: .012, t: [.25, .12] }); m.boite([1.482, .07, 0], [.006, .10, .070], FER, { b: 0 }); for (let k = 0; k < 4; k++) m.boite([1.489, -.010 + k * .046, 0], [.006, .021, .068], k ? k % 2 ? CLA : ACI : DANGER, { b: .003 }); sur(m, [1.468, .262, 0], [1, .12, 0], () => { plaque(m, .072, .044, .012, ACI); insigne(m, .026, .012); }); T.forEach((s) => { m.boite([1.484, .07, s * .080], [.006, .11, .005], 7, { b: 0 }); m.profil([[1.40, -.05], [1.60, -.05], [1.585, .0], [1.515, .30], [1.46, .37], [1.40, .37]], s * .158 - .034, s * .158 + .034, ACI, { b: .008 }); m.boite([1.580, -.018, s * .158], [.026, .032, .037], DANGER, { b: .003 }); verin(m, [1.560, .02, s * .114], [1.480, .26, s * .114], .010); projecteur(m, 1.47, .395, s * .158, .020); }); m.boite([1.486, .185, 0], [.006, .005, .078], 14, { b: 0 }); m.boite([1.62, .064, 0], [.16, .003, .004], 14, { b: 0 }); T.forEach((s) => m.boite([1.60, .02, s * .11], [.14, .03, .010], 11, { b: .004 })); }));
  m.dalle(ngone(12, .25), .04, .16, ACI, { k: .9, b: .015 }); m.dalle(ngone(12, .2275), .16, .172, FER, { b: 0 });
  [[0, 0, 1.75, .105], [-.11, .13, 1.18, .066], [.10, -.15, 1.34, .070]].forEach(([x, z, h, w], k) => m.part(h, () => m.dans({ p: [x, .10, z], a: k * .5 }, () => {
    let y = 0, W = w;
    [.34, .28, .22, .16].forEach((q) => {
      const H = h * q;
      m.dalle(ngone(6, W * .97), y, y + H, 12, { k: .86, b: 0 }); m.dalle(ngone(6, W * 1.10), y + H * .90, y + H * .97, ACI, { k: .96, b: W * .06, mh: 11 }); m.dalle(ngone(6, W * 1.04), y + H * .865, y + H * .90, FER, { b: 0 }); m.dalle(ngone(6, W * 1.04), y + H * .40, y + H * .46, CLA, { k: .97, b: W * .04 });
      m.dalle(ngone(6, W * .92), y + H * .97, y + H + .008, LUM, { b: 0 });
      cycle(6, (c, a) => m.dans({ a: -a }, () => m.profil([[W * .70, y], [W * 1.18, y], [W * 1.10, y + H * .30], [W * .98, y + H * .90], [W * .70, y + H * .94]], -W * .13, W * .13, c % 2 ? ACI : CLA, { b: W * .05 }))); cycle(3, (c, a) => sur(m, [Math.cos(a + .5236) * W * .82, y + H * .20, Math.sin(a + .5236) * W * .82], [Math.cos(a + .5236), .08, Math.sin(a + .5236)], () => { plaque(m, W * .24, H * .13, W * .08, ACI, { boulons: 0 }); m.boite([0, 0, W * .085], [W * .15, H * .07, W * .012], GRILLE, { b: 0 }); }));
      y += H; W *= .74;
    });
    m.dalle(ngone(6, W * 1.20), y, y + h * .030, ACI, { k: .85, b: W * .08 }); T.forEach((s) => echappement(m, s * W * .55, y + h * .028, 0, W * .22, h * .06, { n: 8 })); antenne(m, 0, y + h * .02, 0, h * .20, { bras: 4 });
    // trois voiles de blindage montent le long du fût ; la maîtresse porte une couronne
    cycle(3, (c, a) => m.dans({ a: -a - .5236 }, () => { m.profil([[W * 1.9, 0], [w * 1.75, 0], [w * 1.22, h * .30], [w * .92, h * .66], [w * .62, h * .80], [w * .60, h * .62], [w * .80, h * .28]], -w * .17, w * .17, ACI, { b: w * .05 }); m.profil([[w * 1.2, h * .02], [w * 1.98, h * .02], [w * 1.90, h * .06], [w * 1.36, h * .27], [w * 1.0, h * .27]], -w * .25, w * .25, CLA, { b: w * .05 }); m.boite([w * 1.93, h * .035, 0], [w * .10, h * .018, w * .27], FER, { b: 0 }); m.boite([w * 1.12, h * .38, 0], [.004, h * .07, w * .05], LUM, { b: 0, i: .15 }); }));
    if (!k) { cycle(3, (c, a) => sur(m, [Math.cos(a + .5236) * w * 1.255, h * .315, Math.sin(a + .5236) * w * 1.255], [Math.cos(a + .5236), .10, Math.sin(a + .5236)], () => { m.boite([0, 0, -w * .28], [w * .30, h * .040, w * .28], FER, { b: 0 }); plaque(m, w * .52, h * .062, w * .10, ACI); m.boite([0, 0, w * .105], [w * .34, h * .020, w * .02], GRILLE, { b: 0 }); })); m.anneau([0, h * .815, 0], w * 1.55, w * .20, w * .18, ACI, LUM, 24); cycle(3, (c, a) => m.dans({ a: -a - .5236 }, () => m.boite([w * .95, h * .815, 0], [w * .55, w * .10, w * .14], CLA, { b: .004 }))); }
  }), .98 + k * .004));
  return { ...m.fini(), h: 1.6, canons: Array.from({ length: 6 }, (_, i) => { const a = (i * Math.PI) / 3 + .13; return [Math.cos(a) * 1.36, .20, Math.sin(a) * 1.36, .14]; }) };
}

/** Capitale (Fort-Couronne) : trois gradins blindés, la voie d'honneur, la grande halle d'État et ses trois tours, le donjon qui porte la fleur de lys. */
export function capitale() {
  const m = new Atelier();
  [[1.55, -.14, .10, 11], [1.30, .10, .24, 5], [1.02, .24, .40, 11]].forEach(([r, a, b, q], i) => {
    m.dalle(ngone(16, r, .196), a, b, q, { k: .955, b: .02, mh: 11 });
m.dalle(ngone(16, r * .966, .196), b - .004, b + .014, i === 1 ? OR : FER, { b: .004 }); m.dalle(ngone(16, r * 1.012, .196), a, a + (b - a) * .22, FER, { k: .99, b: .006 });
    const ap = r * .981, H = b - a, p = (ap * .045) / H; cycle(16, (j, an) => {
      // chaque pan : deux grandes plaques, une meurtrière ; un sur quatre porte l'emblème
      if (!(i === 2 && Math.abs(j - 8) < 1)) m.dans({ a: -an }, () => sur(m, [ap * .9775 + .002, (a + b) / 2, 0], [1, p, 0], () => { const v = (j * 7 + i * 3) % 5, w = r * .068, h = H * .36; T.forEach((s) => plaque(m, w, h, .016, (v + s + 5) % 5 === 1 ? CAMP : (v + s) % 2 ? ACI : CLA, { x: s * r * .105 })); if (j % 4 === 2) { plaque(m, r * .078, h * 1.10, .030, ACI, { b: .008 }); m.boite([0, 0, .031], [r * .046, h * .30, .002], GRILLE, { b: 0 }); } else { m.boite([0, 0, .006], [r * .024, h * .8, .010], FER, { b: .002 }); m.boite([0, 0, .017], [r * .008, h * .55, .003], v % 2 ? LUM : FEU, { b: 0 }); if (v === 2) m.boite([r * .105, 0, .0175], [w * .62, h * .5, .002], GRILLE, { b: 0 }); } }));
      // à chaque angle : un contrefort épais, son pied marqué, un vérin
      m.dans({ a: -an - .19635 }, () => { m.profil([[r * .90, a], [r * 1.065, a], [r * 1.058, a + H * .22], [r * 1.005, b + .005], [r * .985, b + .085], [r * .90, b + .085]], -.046, .046, ACI, { b: .012 }); m.boite([r * 1.050, a + H * .10, 0], [.030, H * .11, .050], FER, { b: .003 }); m.boite([r * .998, b + .045, 0], [.004, .020, .016], FEU, { b: 0, i: .2 }); if (i < 2 && j % 2) T.forEach((s) => verin(m, [r * 1.045, a + H * .26, s * .062], [r * .975, b + .040, s * .062], .011, { n: 6 })); });
      m.dans({ a: -an }, () => m.boite([r * .940, b + .022, 0], [.014, .020, .150 * r], i % 2 ? CLA : ACI, { b: .005 }));
    });
  });
  // les gradins sont habités : maisons fortes, cours et lampes en couronne
  { const r = hasard(41); [[1.48, .105, 90, 1.34], [1.23, .245, 74, 1.07]].forEach(([R, y0, n, R2], q) => { for (let i = 0; i < n; i++) { const a = (i / n) * 6.283 + (r() - .5) * .02, c = Math.cos(a), z = Math.sin(a); if (c < -.93) continue; const w = .014 + .014 * r(), h = .018 + .040 * r(), d = R2 + (R - R2) * (.2 + .6 * r()); m.dans({ a: -a }, () => { m.boite([d, y0 + h, 0], [w, h, .016 + .014 * r()], 12, { b: .002, t: [.15, .15], mh: 5 }); m.boite([d, y0 + 2 * h, 0], [w * .92, .004, .016], r() < .3 ? CLA : ACI, { b: .001 }); if (r() < .30) ventilo(m, d, y0 + 2 * h + .003, 0, .009, { n: 8, pales: 4 }); }); m.dans({ a: -a - .035 }, () => m.boite([R - .015, y0 + .012, 0], [.0035, .008, .0035], 14, { b: 0 })); } }); }
  // la voie triomphale, face à l'assaillant (−x)
  m.boite([-1.18, .20, 0], [.52, .20, .15], ACI, { b: .02, t: [.12, .05] }); T.forEach((s) => { m.boite([-1.18, .408, s * .128], [.46, .012, .010], FER, { b: .002 }); for (let i = 0; i < 4; i++) sur(m, [-1.52 + i * .20, .22, s * .148], [0, .05, s], () => plaque(m, .080, .125, .014, i % 2 ? CLA : ACI)); }); sur(m, [-1.655, .22, 0], [-1, .30, 0], () => { plaque(m, .110, .130, .020, ACI); insigne(m, .046, .020, 2); });
  T.forEach((s) => {
    for (let i = 0; i < 6; i++) { m.boite([-1.60 + i * .17, .45, s * .115], [.030, .090, .026], i % 2 ? CLA : ACI, { b: .008, t: [.35, .35] }); m.boite([-1.60 + i * .17, .552, s * .115], [.024, .016, .021], FER, { b: .004 }); m.boite([-1.60 + i * .17, .552, s * .1145], [.0245, .007, .0150], FEU, { b: 0 }); }
    m.boite([-1.18, .405, s * .085], [.44, .006, .006], 7, { b: 0 });
  });
  // basilique : nef sous un toit aigu, bas-côtés, arcs-boutants, façade à trois flèches
  m.part(.8, () => {
m.boite([-.10, .58, 0], [.70, .20, .21], 12, { b: .015 });
  // le toit : une carène à pans, des arceaux épais, des plaques et des ventilateurs
  m.dans({ a: Math.PI / 2 }, () => { m.profil([[-.23, .76], [.23, .76], [.13, .93], [.06, .965], [-.06, .965], [-.13, .93]], -.80, .60, FER, { b: .01 }); for (let i = 0; i < 8; i++) { const q = -.76 + i * .188; m.profil([[-.265, .74], [.265, .74], [.265, .80], [.155, .965], [.07, 1.0], [-.07, 1.0], [-.155, .965], [-.265, .80]], q - .026, q + .026, ACI, { b: .008 }); } });
  // D1725 : le pignon arrière de la nef n'est plus une paroi nue : un blindage, une grande grille, des piles d'angle et une bande lumineuse
  sur(m, [.601, .862, 0], [1, 0, 0], () => { plaque(m, .112, .074, .022, ACI); m.boite([0, .004, .023], [.078, .044, .002], GRILLE, { b: 0 }); T.forEach((s) => { plaque(m, .036, .046, .016, CLA, { x: s * .162, y: -.036, boulons: 0 }); m.boite([s * .112, .004, .026], [.006, .060, .008], FER, { b: .002 }); }); m.boite([0, -.096, .012], [.205, .010, .012], FER, { b: .003 }); m.boite([0, -.096, .0245], [.190, .004, .002], LUM, { b: 0 }); });
  T.forEach((s) => { m.boite([.606, .575, s * .196], [.020, .195, .022], ACI, { b: .006 }); m.boite([.628, .430, s * .196], [.010, .036, .026], DANGER, { b: .002 }); });
  for (let i = 0; i < 7; i++) { const x = -.666 + .188 * (6 - i) - .0; T.forEach((s) => sur(m, [x - .0, .850, s * .184], [0, .52, s * .86], () => plaque(m, .058, .070, .014, i % 3 === 1 ? CAMP : i % 2 ? CLA : ACI, { boulons: 0 }))); if (i % 2) ventilo(m, x, .964, 0, .048, { n: 14, pales: 6 }); else m.boite([x, .985, 0], [.050, .022, .036], CLA, { b: .006 }); }
  T.forEach((s) => {
    m.boite([-.10, .50, s * .31], [.66, .12, .11], 12, { b: .015, t: [0, .2] }); m.boite([-.10, .628, s * .285], [.68, .016, .095], ACI, { b: .006, mh: 11 }); m.boite([-.10, .400, s * .315], [.68, .022, .120], FER, { b: .002 });
    for (let i = 0; i < 8; i++) m.dans({ p: [-.72 + i * .18, 0, 0], a: s > 0 ? -Math.PI / 2 : Math.PI / 2 }, () => { m.profil([[.30, .38], [.56, .38], [.55, .45], [.46, .60], [.44, .72], [.30, .72]], -.030, .030, ACI, { b: .010 }); m.profil([[.22, .66], [.40, .66], [.32, .84], [.22, .88]], -.022, .022, CLA, { b: .006 }); m.boite([.545, .412, 0], [.018, .030, .033], FER, { b: .002 }); verin(m, [.420, .690, 0], [.262, .862, 0], .013, { n: 7 }); m.boite([.484, .575, 0], [.004, .030, .010], FEU, { b: 0, i: .5 }); });
  });
  }, .35);
  [[0, 1.30, .085], [.20, .98, .062], [-.20, .98, .062]].forEach(([z, h, w], q) => m.part(h, () => m.dans({ p: [-.86, .38, z] }, () => {
// une tour blindée : quatre piles, la façade à l'emblème, l'étage vitré, la tête et ses cheminées
    m.boite([0, h * .27, 0], [w * .92, h * .27, w * .92], FER, { b: .008, t: [.08, .08] }); T.forEach((a) => T.forEach((b) => { m.profil([[a * w * .55, 0], [a * w * 1.22, 0], [a * w * 1.14, h * .10], [a * w * .98, h * .56], [a * w * .55, h * .56]].sort(() => 0), b * w * .84 - w * .24, b * w * .84 + w * .24, ACI, { b: w * .07 }); m.boite([a * w * 1.16, h * .030, b * w * .84], [w * .09, h * .030, w * .26], FER, { b: .002 }); }));
    [-1, 1].forEach((a) => sur(m, [a * w * .90, h * .30, 0], [a, .05, 0], () => { m.boite([0, -h * .13, 0], [w * .22, h * .13, w * .10], LUM, { b: 0 }); plaque(m, w * .52, h * .085, w * .22, ACI, { y: h * .115 }); })); T.forEach((s) => sur(m, [0, h * .28, s * w * .90], [0, .05, s], () => { plaque(m, w * .50, h * .17, w * .10, CLA); m.boite([0, 0, w * .11], [w * .30, h * .09, w * .02], GRILLE, { b: 0 }); }));
    m.boite([0, h * .565, 0], [w * 1.16, h * .022, w * 1.16], ACI, { b: w * .06, mh: 11 }); m.boite([0, h * .592, 0], [w * 1.04, h * .008, w * 1.04], OR, { b: 0 });
    m.dalle(ngone(8, w * 1.02, .3927), h * .598, h * .78, 12, { k: .90, b: .004 }); cycle(8, (i, a) => m.dans({ a: -a - .3927 }, () => m.profil([[w * .72, h * .598], [w * 1.14, h * .598], [w * 1.06, h * .80], [w * .72, h * .82]], -w * .10, w * .10, i % 2 ? ACI : CLA, { b: w * .03 }))); m.dalle(ngone(8, w * 1.10, .3927), h * .785, h * .845, ACI, { k: .92, b: w * .07, mh: 11 }); m.dalle(ngone(8, w * 1.02, .3927), h * .772, h * .785, FER, { b: 0 });
    m.dalle(ngone(8, w * .72, .3927), h * .845, h * .92, FER, { k: .85, b: w * .05 }); m.dalle(ngone(8, w * .66, .3927), h * .92, h * .932, LUM, { b: 0 }); m.dalle(ngone(8, w * .70, .3927), h * .932, h * .965, ACI, { k: .75, b: w * .06 }); T.forEach((s) => echappement(m, w * .45, h * .84, s * w * .62, w * .13, h * .12, { n: 8 })); antenne(m, 0, h * .96, 0, h * .17, { bras: 3 });
  }), .3 + q * .3));
  // le donjon, ses gradins et leurs contreforts
  let y = .38;
  m.dans({ p: [.16, 0, 0] }, () => {
    [[.46, .34], [.37, .42], [.28, .52], [.19, .50]].forEach(([r, h], i) => m.part([.35, .9, 1.7, 2.3][i], () => {
      m.dalle(ngone(8, r, .3927), y, y + h, i % 2 ? 12 : FER, { k: .84, b: .010, mh: 11 }); m.dalle(ngone(8, r * .99, .3927), y + h * .82, y + h * .95, ACI, { k: .94, b: r * .05, mh: 11 }); m.dalle(ngone(8, r * .96, .3927), y + h * .785, y + h * .82, FER, { b: 0 });
      m.dalle(ngone(8, r * .885, .3927), y + h * .95, y + h + .012, i === 3 ? LUM : OR, { b: .004 }); const f = (k) => r * .9239 * (1 - .16 * k); cycle(8, (j, a) => sur(m, [Math.cos(a) * f(.40), y + h * .40, Math.sin(a) * f(.40)], [Math.cos(a), (r * .148) / h, Math.sin(a)], () => { if (i % 2) { plaque(m, r * .20, h * .07, r * .05, CLA, { y: -h * .27, boulons: 0 }); return; } plaque(m, r * .23, h * .30, r * .06, j % 2 ? ACI : CLA); if (j % 2) { m.boite([0, 0, r * .062], [r * .14, h * .17, .003], GRILLE, { b: 0 }); } else { plaque(m, r * .19, h * .22, r * .11, CLA, { boulons: 0 }); m.boite([0, 0, r * .113], [r * .10, h * .05, .003], LUM, { b: 0 }); } }));
      cycle(8, (j, a) => m.dans({ a: -a }, () => {
        m.dans({ a: -.3927 }, () => { m.profil([[r * .74, y], [r * 1.24, y], [r * 1.22, y + h * .12], [r * 1.06, y + h * .60], [r * .99, y + h * 1.06], [r * .72, y + h * 1.06]], -r * .100, r * .100, ACI, { b: r * .03 }); m.profil([[r * .90, y + h * .16], [r * 1.255, y + h * .16], [r * 1.10, y + h * .60], [r * .90, y + h * .60]], -r * .055, r * .055, CLA, { b: r * .02 }); m.boite([r * 1.215, y + h * .06, 0], [r * .05, h * .06, r * .108], FER, { b: .002 }); m.boite([r * 1.035, y + h * .82, 0], [.004, h * .12, r * .035], LUM, { b: 0, i: .14 }); });
      }));
      y += h;
    }, [.1, .25, .4, .52][i]));
    m.part(2.6, () => {
// la tête du donjon : une passerelle débordante, quatre grands boucliers à la fleur de lys, le faisceau et ses mâts
    m.dalle(ngone(8, .175, .3927), y - .02, y + .10, FER, { k: 1.45, b: .008 }); m.dalle(ngone(8, .262, .3927), y + .10, y + .125, FER, { b: 0 }); m.dalle(ngone(8, .272, .3927), y + .125, y + .30, ACI, { k: .94, b: .016, mh: 11 }); m.dalle(ngone(8, .262, .3927), y + .300, y + .335, 24, { k: .98, b: 0 }); m.dalle(ngone(8, .275, .3927), y + .335, y + .385, ACI, { k: .84, b: .014 }); m.dalle(ngone(8, .222, .3927), y + .385, y + .397, OR, { b: .002 });
    cycle(8, (i, a) => { m.dans({ a: -a - .3927 }, () => { m.profil([[.18, y - .16], [.235, y - .16], [.318, y + .09], [.322, y + .30], [.292, y + .50], [.24, y + .52], [.24, y + .10]].slice(0, 5).concat([[.23, y + .50]]), -.024, .024, i % 2 ? CLA : ACI, { b: .008 }); m.boite([.323, y + .20, 0], [.004, .060, .008], FEU, { b: 0 }); }); if (i % 2 === 0) sur(m, [Math.cos(a) * .249, y + .212, Math.sin(a) * .249], [Math.cos(a), .06, Math.sin(a)], () => { plaque(m, .078, .092, .022, ACI); if (Math.cos(a) < -.5) insigne(m, .034, .022, 2); }); });
    m.dalle(ngone(8, .150, .3927), y + .395, y + .520, FER, { k: .82, b: .008 }); m.dalle(ngone(8, .132, .3927), y + .520, y + .555, ACI, { k: .85, b: .010 }); cycle(4, (i, a) => { echappement(m, Math.cos(a + .785) * .168, y + .39, Math.sin(a + .785) * .168, .024, .150); antenne(m, Math.cos(a) * .10, y + .55, Math.sin(a) * .10, .26, { bras: 3 }); });
    m.cyl([0, y + .55, 0], [0, y + .60, 0], .060, .040, 12, FER); m.cyl([0, y + .58, 0], [0, y + 1.0, 0], .012, .006, 8, 7, { bi: 0 });
    }, .60);
  });
  // palais bas et tours d'angle
  cycle(8, (i, a) => {
    const b = a + .3927;
    m.part(.9, () => m.dans({ a: -b }, () => {
      m.boite([.78, .52, 0], [.09, .13, .15], 12, { b: .012, t: [.1, .1], mh: 11 });
      m.boite([.78, .655, 0], [.098, .014, .158], ACI, { b: .006, mh: 11 }); m.boite([.78, .71, 0], [.070, .05, .115], ACI, { b: .014, t: [.12, .12] }); m.boite([.78, .765, 0], [.066, .010, .105], OR, { b: .002 }); m.boite([.78, .80, 0], [.050, .04, .075], 12, { b: .006 }); m.boite([.78, .846, 0], [.060, .012, .085], ACI, { b: .005, mh: 11 }); ventilo(m, .78, .857, .03, .034, { n: 12 }); echappement(m, .78, .855, -.050, .016, .085); sur(m, [.862, .52, 0], [1, .08, 0], () => { plaque(m, .060, .082, .014, CLA); m.boite([0, 0, .015], [.036, .012, .002], FEU, { b: 0 }); }); T.forEach((s) => { m.profil([[.70, .39], [.905, .39], [.895, .43], [.855, .62], [.850, .76], [.70, .76]], s * .140 - .020, s * .140 + .020, ACI, { b: .006 }); m.boite([.896, .408, s * .140], [.014, .018, .023], FER, { b: .002 }); });
      m.dans({ p: [1.12, .24, 0] }, () => {
// les tours d'angle : un fût blindé à quatre jambes, la galerie, la tête
        m.dalle(ngone(8, .100, .39), 0, .42, FER, { k: .86, b: .008 }); cycle(4, (q, t) => { m.dans({ a: -t - .39 }, () => { m.profil([[.055, 0], [.150, 0], [.146, .035], [.112, .22], [.102, .44], [.055, .44]], -.026, .026, ACI, { b: .008 }); m.boite([.142, .018, 0], [.012, .020, .029], FER, { b: .002 }); }); sur(m, [Math.cos(t + .785) * .0885, .23, Math.sin(t + .785) * .0885], [Math.cos(t + .785), .03, Math.sin(t + .785)], () => { plaque(m, .030, .105, .010, q % 2 ? CLA : ACI); m.boite([0, .03, .011], [.016, .040, .002], q % 2 ? GRILLE : FEU, { b: 0 }); }); });
        m.dalle(ngone(8, .112, .39), .42, .455, ACI, { k: .96, b: .008 }); m.dalle(ngone(8, .106, .39), .455, .468, OR, { b: 0 }); m.dalle(ngone(8, .094, .39), .468, .575, 12, { k: .97, b: 0 }); cycle(8, (q, t) => m.dans({ a: -t - .39 }, () => m.profil([[.06, .46], [.108, .46], [.104, .60], [.06, .60]], -.011, .011, q % 2 ? ACI : CLA, { b: .003 }))); m.dalle(ngone(8, .106, .39), .575, .588, FER, { b: 0 }); m.dalle(ngone(8, .112, .39), .588, .640, ACI, { k: .84, b: .010 }); m.dalle(ngone(8, .070, .39), .640, .690, FER, { k: .8, b: .006 }); ventilo(m, 0, .688, 0, .036, { n: 12 }); antenne(m, .05, .64, 0, .24, { bras: 3 });
      });
    }));
  });
  return { ...m.fini(), h: 2.6, canons: Array.from({ length: 8 }, (_, i) => { const a = (i * Math.PI) / 4; return [Math.cos(a) * 1.41, .11, Math.sin(a) * 1.41, .15]; }).filter((c) => c[0] > -1.3) };
}

/** Rocher : un éclat facetté, pour le sol et les débris. */
export function rocher(g) {
  const m = new Atelier(), r = hasard(g), a = (1 + Math.sqrt(5)) / 2;
  const V = [[-1, a, 0], [1, a, 0], [-1, -a, 0], [1, -a, 0], [0, -1, a], [0, 1, a], [0, -1, -a], [0, 1, -a], [a, 0, -1], [a, 0, 1], [-a, 0, -1], [-a, 0, 1]].map(nrm);
  const F = [[0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8], [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1]]
    .map((f) => f.map((i) => V[i])).flatMap(([A, B, C]) => { const x = nrm(add(A, B)), y = nrm(add(B, C)), z = nrm(add(C, A)); return [[A, x, z], [B, y, x], [C, z, y], [x, y, z]]; }).flatMap(([A, B, C]) => { const x = nrm(add(A, B)), y = nrm(add(B, C)), z = nrm(add(C, A)); return [[A, x, z], [B, y, x], [C, z, y], [x, y, z]]; });
  // D1711 : des blocs cassés, pas des galets : quelques grands plans francs, un lit de strates penché, puis de petits éclats
  const lit = nrm([(r() - .5) * .5, 1, (r() - .5) * .5]), plans = [[lit, .40 + r() * .22], ...Array.from({ length: 9 }, (_, i) => { const a = i * .698 + r() * .5; return [nrm([Math.cos(a), (r() - .35) * .55, Math.sin(a)]), .58 + r() * .30]; }), ...Array.from({ length: 11 }, () => [nrm([r() - .5, r() - .20, r() - .5]), .66 + r() * .26])], e = [1, .70 + r() * .35, .7 + r() * .3];
  const f = (p) => { let k = 1; for (const [q, d] of plans) { const c = dot(p, q); if (c > 1e-3) k = Math.min(k, d / c); } return [p[0] * k * e[0], p[1] * k * e[1], p[2] * k * e[2]]; };
  (rocher.haut ||= {})[g] = f([0, 1, 0])[1]; F.forEach((t) => m.face(t.map(f), 16));
  return m.fini();
}

/** Superviseur : la tour relais de l'État. Un manteau de blindage fendu d'un trait d'énergie, porté par quatre jambes à vérins, globe de verre où tourne la planète, deux lentilles qui portent le tunnel hologramme ; au pied, la Gare, le Dépôt et le Radar. */
export function superviseur() {
  const m = new Atelier();
  // l'esplanade blindée : basse, en deux niveaux, une embase par tourelle
  m.dalle(ngone(24, 1.16), -.10, .045, 11, { k: .985, b: .010 }); m.dalle(ngone(12, .98, .26), .045, .085, 5, { k: .97, b: .010, mh: 11 });
  m.anneau([0, .087, 0], .90, .006, .004, 7, 7, 48); m.anneau([0, .087, 0], .56, .006, .004, 7, 7, 40);
  cycle(6, (i, a) => m.dans({ a: -a }, () => { m.dalle(ngone(8, .15, .3927).map(([x, z]) => [x + .98, z]), .045, .185, ACI, { k: .80, b: .012, c: [.98, 0], mh: 6 }); m.dalle(ngone(8, .122, .3927).map(([x, z]) => [x + .98, z]), .185, .200, DANGER, { b: 0 }); m.boite([1.105, .11, 0], [.010, .014, .050], FEU, { b: 0, i: .2 }); T.forEach((s) => m.boite([.98, .13, s * .125], [.055, .045, .014], 6, { b: .004 })); }));
  cycle(24, (i, a) => { if (i % 4 === 0) return; m.dans({ a: -a }, () => { m.profil([[1.060, .040], [1.165, .040], [1.150, .085], [1.128, .128], [1.060, .128]], -.140, .140, i % 3 ? ACI : CLA, { b: .010 }); sur(m, [1.154, .086, 0], [1, .42, 0], () => { plaque(m, .100, .026, .008, i % 4 === 1 ? CAMP : i % 3 ? CLA : ACI, { boulons: 0 }); m.boite([0, 0, .0085], [.060, .005, .002], i % 2 ? LUM : FEU, { b: 0 }); }); m.profil([[1.05, .040], [1.190, .040], [1.176, .07], [1.145, .145], [1.05, .145]], -.158, -.130, ACI, { b: .005 }); m.boite([1.176, .050, -.144], [.018, .018, .016], DANGER, { b: .002 }); }); });
  // la Gare : halle longue aux bandes vitrées ; le Dépôt : citernes et blocs ; le Radar : coupole et parabole
  m.dans({ a: .5 }, () => {
    m.dans({ p: [.62, .08, 0], a: Math.PI / 2 }, () => { voute(m, .235, .165, .200, { n: 4, mat: ACI }); T.forEach((q) => echappement(m, .17, .175, q * .09, .016, .080)); });
  });
  m.dans({ a: 2.7 }, () => {
    m.dans({ p: [0, .08, 0] }, () => [[.52, -.20], [.71, -.13], [.52, .02]].forEach(([x, z], i) => cuve(m, x, z, .076, .185 - i * .02))); module(m, [.72, .08, .125], .092, .125, .088, { g: 71 }); module(m, [.53, .08, .205], .072, .095, .058, { g: 72, mat: CLA, clair: ACI });
  });
  m.dans({ a: 4.55 }, () => {
    m.dalle(ngone(8, .17, .3927).map(([x, z]) => [x + .62, z]), .08, .185, ACI, { k: .90, b: .010, c: [.62, 0], mh: 11 }); m.dalle(ngone(8, .150, .3927).map(([x, z]) => [x + .62, z]), .185, .200, DANGER, { b: 0 }); m.cyl([.62, .20, 0], [.62, .30, 0], .055, .042, 12, FER); T.forEach((q) => verin(m, [.62 - .06, .20, q * .07], [.62 + .01, .315, q * .035], .010)); m.dans({ p: [.62, .330, 0], a: .6 }, () => m.dans({ i: -.675 }, () => parabole(m, .163))); // D1725 : une vraie parabole : creuse, ses nervures, son trépied et sa tête
    T.forEach((s) => { module(m, [.52, .08, s * .235], .072, .095, .050, { g: 80 + s, fan: 0 }); antenne(m, .55, .175, s * .235, .22); });
  });
  // le pied de la tour : une embase massive, qui ne bougera pas
  const G = (r, f, c) => [[-r, f], [-r * .52, r * .90], [r * .52, r * .90], [r * .98, r * .38], [r * .98, f]].map(([x, z]) => [x, z * c]); // une demi-coque
  const coque = (y0, y1, r, k, f = .038) => T.forEach((s) => m.dalle(G(r, f, s), y0, y1, 13, { k, b: .010, c: [0, 0] }));
  m.dalle(ngone(8, .44, .3927), .08, .22, 6, { k: .88, b: .014, mh: 11 }); cycle(8, (i, a) => { sur(m, [Math.cos(a) * .388, .150, Math.sin(a) * .388], [Math.cos(a), .35, Math.sin(a)], () => { plaque(m, .085, .050, .012, i % 2 ? ACI : CLA); m.boite([0, 0, .013], [.046, .008, .002], i % 2 ? LUM : FEU, { b: 0 }); }); });
  // quatre jambes massives, leurs semelles marquées, leurs vérins
  cycle(4, (i, a) => m.dans({ a: -a - .785 }, () => { m.profil([[.20, .20], [.40, .08], [.60, .08], [.595, .125], [.47, .20], [.36, .38], [.325, .60], [.20, .62]], -.062, .062, ACI, { b: .016 }); m.profil([[.36, .17], [.480, .20], [.372, .385], [.335, .54], [.26, .54]], -.038, .076, CLA, { b: .010 }); m.boite([.572, .100, 0], [.034, .026, .068], DANGER, { b: .004 }); T.forEach((q) => verin(m, [.520, .160, q * .084], [.300, .500, q * .074], .017, { n: 10 })); m.boite([.402, .330, 0], [.004, .040, .012], FEU, { b: 0, i: .52 }); }));
  coque(.20, .55, .300, .90); m.cyl([0, .10, 0], [0, .57, 0], .17, .15, 20, 6); m.boite([0, .36, 0], [.215, .20, .014], 7, { b: 0 });
  // tout ce qui suit d'un seul tenant : la tour se rompt au-dessus de son embase
  m.part(1.55, () => {
    m.cyl([0, .53, 0], [0, 1.66, 0], .145, .100, 20, 6);
    [[.565, 1.02, .262, .885, .205], [1.045, 1.42, .226, .88, .172], [1.445, 1.66, .194, .90, .150]].forEach(([y0, y1, r, k, l], i) => {
      coque(y0, y1, r, k); m.boite([0, (y0 + y1) / 2, 0], [l * .92, (y1 - y0) / 2, .015], 7, { b: 0 });
      m.dalle(ngone(10, r * .93), y0 - .030, y0 + .004, 6, { b: .004 });
      m.dalle(ngone(10, r * .96), y1 - .032, y1 - .012, FER, { b: 0 }); T.forEach((s) => { sur(m, [r * .02, (y0 + y1) / 2 + .01, s * r * .835], [0, .08, s], () => { plaque(m, r * .36, (y1 - y0) * .30, .016, ACI); if (!i) insigne(m, r * .20, .016, 2); else { m.boite([0, (y1 - y0) * .10, .017], [r * .24, (y1 - y0) * .10, .002], GRILLE, { b: 0 }); m.boite([0, -(y1 - y0) * .16, .017], [r * .20, .006, .003], FEU, { b: 0 }); } }); sur(m, [r * .815, (y0 + y1) / 2, s * r * .54], [1, .08, s * .62], () => plaque(m, r * .22, (y1 - y0) * .34, .014, i % 2 ? CAMP : CLA, { boulons: 0 }));
      { const q = (1 + k) / 2, w = Math.hypot(.48 * r, .90 * r - .038); sur(m, [-.76 * r * q, (y0 + y1) / 2 + .006, s * (.45 * r + .019) * q], [-(.90 * r - .038) / w, .10, (s * .48 * r) / w], () => { plaque(m, w * .27, (y1 - y0) * .37, .012, i % 2 ? CLA : ACI, { boulons: 0 }); m.boite([0, 0, .0125], [w * .20, (y1 - y0) * .31, .0012], 12, { b: 0 }); [-.34, 0, .34].forEach((v) => m.boite([0, (y1 - y0) * v * .62, .0150], [w * .22, .0022, .0032], FER, { b: 0 })); }); } m.boite([r * .10, y1 - .05, s * r * .855], [r * .34, .008, .010], 7, { b: 0 });  });
    });
    // la tête : balcon vitré, coupe qui porte le globe, arche fine et ses deux lentilles
    m.dalle(ngone(12, .155), 1.655, 1.725, ACI, { k: 1.72, b: .008 }); m.dalle(ngone(12, .278), 1.725, 1.758, ACI, { b: .010, mh: 11 }); m.dalle(ngone(12, .268), 1.714, 1.726, FER, { b: 0 }); cycle(6, (i, a) => m.dans({ a: -a - .2618 }, () => { m.profil([[.14, 1.60], [.175, 1.60], [.300, 1.72], [.300, 1.775], [.235, 1.775], [.14, 1.70]], -.018, .018, i % 2 ? CLA : ACI, { b: .006 }); m.boite([.302, 1.748, 0], [.003, .014, .009], FEU, { b: 0 }); })); m.cyl([0, 1.688, 0], [0, 1.700, 0], .213, .220, 36, 7); m.anneau([0, 1.790, 0], .252, .003, .003, 6, 6, 40); cycle(20, (i, a) => m.cyl([Math.cos(a) * .252, 1.75, Math.sin(a) * .252], [Math.cos(a) * .252, 1.79, Math.sin(a) * .252], .0022, .0022, 5, 6));
    m.cyl([0, 1.750, 0], [0, 1.800, 0], .125, .200, 36, 6); m.cyl([0, 1.800, 0], [0, 1.832, 0], .200, .200, 36, 5); m.cyl([0, 1.833, 0], [0, 1.838, 0], .150, .150, 30, 7);
    const Y = 1.850; m.anneau([0, Y - .012, 0], .216, .010, .012, 13, 7, 48);
    T.forEach((s) => { m.boite([0, Y - .055, s * .238], [.030, .050, .018], 5, { b: .006, t: [.2, .1] }); m.cyl([0, Y, s * .215], [0, Y, s * .275], .046, .034, 24, 6); m.cyl([0, Y, s * .275], [0, Y, s * .280], .026, .026, 24, 7); m.cyl([0, Y, s * .240], [0, Y, s * .250], .050, .050, 24, 13); });
    // la planète projetée : méridiens et parallèles de lumière sous le verre
    const g = .152; for (let k = 0; k < 6; k++) { const a = (k * Math.PI) / 6, P = Array.from({ length: 25 }, (_, i) => { const t = (i / 24) * 2 * Math.PI; return [Math.cos(t) * Math.cos(a) * g, Y + .012 + Math.sin(t) * g, Math.cos(t) * Math.sin(a) * g]; }); for (let i = 0; i < 24; i++) m.cyl(P[i], P[i + 1], .0021, .0021, 4, 7, { bi: 0 }); } for (const e of [-.8, -.4, 0, .4, .8]) m.anneau([0, Y + .012 + Math.sin(e) * g, 0], Math.cos(e) * g, .0014, .0014, 7, 7, 28);
  }, .992);
  return { ...m.fini(), h: 2.15, canons: Array.from({ length: 6 }, (_, i) => { const a = (i * Math.PI) / 3; return [Math.cos(a) * .98, .20, Math.sin(a) * .98, .19]; }) };
}

/** Barrage : un mur-poids en plots de béton, trois déversoirs en eau, une centrale au pied, des tours de vannes. Un pan est fait de blocs qui sautent (`part`) : derrière, l'eau de la retenue. x : vers l'amont. */
export function barrage() {
  const m = new Atelier(), H = .44, av = (y) => -.10 - .20 * ((H - y) / .40), COUPE = (y0, y1, o = 0) => [[av(y0) - o, y0], [.10, y0], [.10, y1], [av(y1) - o, y1]];
  for (let i = 0; i < 12; i++) { const z = -1.5 + i * .25; if (z > .2 && z < .7) continue; m.profil(COUPE(-.12, H), z + .002, z + .248, 11, { b: .006 }); }
  for (let i = 0; i <= 12; i++) { const z = -1.5 + i * .25; if ((z > .3 && z < .7) || (z > -.8 && z < -.2)) continue; m.profil(COUPE(-.12, H - .030, .042), z - .030, z + .030, ACI, { b: .008 }); m.profil([[av(.05) - .060, -.05], [av(.05), -.05], [av(.26), .28], [av(.26) - .058, .28]], z - .016, z + .016, CLA, { b: .005 }); m.boite([av(H) - .046, H - .075, z], [.006, .026, .010], FEU, { b: 0 }); m.boite([av(.02) - .062, .010, z], [.016, .030, .033], DANGER, { b: .003 }); if (i % 2) T.forEach((q) => verin(m, [av(.05) - .040, .050, z + q * .044], [av(.30) - .020, .330, z + q * .044], .009, { n: 6 })); }
  // le couronnement : chaussée, parapets, lampes
  for (let i = 0; i < 12; i++) { const z = -1.375 + i * .25; if (z > .2 && z < .8) continue; T.forEach((s) => m.boite([s * .100, H + .018, z], [.012, .022, .122], s < 0 ? ACI : FER, { b: .005 })); m.boite([-.112, H - .014, z], [.014, .014, .122], i % 2 ? CLA : ACI, { b: .004 }); m.boite([-.1265, H - .014, z], [.002, .007, .100], i % 3 ? DANGER : LUM, { b: 0 }); m.cyl([.088, H + .02, z], [.088, H + .095, z], .0030, .0022, 6, 6); m.boite([.074, H + .096, z], [.018, .003, .005], 14, { b: 0 }); }
  for (let i = 0; i < 12; i++) { const z = -1.375 + i * .25; if ((z > .2 && z < .8) || (z > -.9 && z < -.1)) continue; const y = .235; sur(m, [av(.13) - .004, .130, z], [-1, .5, 0], () => { plaque(m, .080, .070, .010, i % 3 ? ACI : CLA); if (i % 3 === 0) { plaque(m, .054, .052, .018, CLA, { boulons: 0 }); } else m.boite([0, 0, .011], [.050, .034, .002], GRILLE, { b: 0 }); }); m.boite([av(y) - .012, y, z], [.020, .006, .100], 6, { b: .002 }); m.boite([av(y) - .030, y + .016, z], [.002, .003, .100], 6, { b: 0 }); m.boite([av(y + .035) - .001, y + .035, z + .06], [.006, .022, .014], 6, { b: .002, i: -.46 }); m.boite([av(y + .035) - .009, y + .035, z + .06], [.002, .016, .009], 8, { b: 0, i: -.46 }); [-.07, 0].forEach((q) => m.boite([av(y + .03) - .004, y + .032, z + q], [.003, .003, .008], 14, { b: 0 })); }
  // les déversoirs : piles, vannes et nappes d'eau
  for (const z of [-.75, -.5, -.25]) {
    for (let j = 0; j < 6; j++) { const y1 = .392 - j * .062, y0 = y1 - .064; m.profil([[av(y0) - .018, y0], [av(y0) + .01, y0], [av(y1) + .01, y1], [av(y1) - .018, y1]], z - .078, z + .078, 17, { b: 0 }); }
    m.boite([-.075, .415, z], [.060, .024, .080], ACI, { b: .008 }); m.boite([-.137, .415, z], [.003, .013, .070], DANGER, { b: 0 });
    T.forEach((s) => { m.profil(COUPE(-.12, H + .03, .060), z + s * .098 - .016, z + s * .098 + .016, ACI, { b: .006 }); m.boite([av(H) - .062, H - .02, z + s * .098], [.004, .034, .008], FEU, { b: 0 }); });
    module(m, [0, H + .010, z], .074, .145, .066, { g: 40 + z * 8, clair: CLA }); T.forEach((s) => m.cyl([-.055, H + .02, z + s * .045], [-.115, .40, z + s * .045], .006, .006, 8, 6));
  }
  m.dalle([[-.52, -.92], [-.30, -.92], [-.30, -.08], [-.52, -.08]], -.10, .012, 11, { k: .98, b: .006, c: [-.4, -.5] }); for (let k = 0; k < 9; k++) m.boite([-.455, .022, -.86 + k * .09], [.020, .022, .014], 11, { b: .004, t: [.4, .2] });
  // la centrale : une salle des machines vitrée, ses alternateurs et ses transformateurs
  // l'eau y descend par quatre conduites forcées, passe dans quatre turbines et ressort au pied
  m.dans({ p: [-.43, 0, 1.0] }, () => {
    const Z = [-.150, -.050, .050, .150], arc = Array.from({ length: 11 }, (_, i) => { const a = Math.PI * (i / 10); return [Math.cos(a) * .125, .115 + Math.pow(Math.sin(a), .8) * .062]; });
    m.boite([0, .022, 0], [.150, .045, .225], 11, { b: .008 }); m.boite([0, .085, 0], [.122, .055, .205], 5, { b: .010 });
    m.peau([-.205, .205].map((z) => arc.map(([x, y]) => [x, y, z])), (i) => (i === 4 || i === 5 ? 12 : 13), { vif: .95 }); for (const z of [-.205, -.100, 0, .100, .205]) m.peau([z - .008, z + .008].map((u) => arc.map(([x, y]) => [x * 1.05, y + (y - .115) * .06 + .003, u])), 6, { vif: .9 });
    m.boite([-.126, .092, 0], [.004, .026, .190], 12, { b: 0 }); m.boite([-.128, .126, 0], [.004, .004, .198], 7, { b: 0 }); T.forEach((s) => { m.boite([0, .120, s * .212], [.080, .030, .004], 12, { b: 0 }); m.boite([-.02, .060, s * .208], [.030, .040, .006], 6, { b: .003 }); });
    for (const z of Z) { // la conduite, ses colliers, son entrée dans la salle ; en façade, le pertuis de fuite
      const P = [[.268, .335, z], [.170, .150, z], [.118, .085, z]]; m.cyl(P[0], P[1], .030, .030, 18, 13, { bi: 0 }); m.cyl(P[1], P[2], .030, .030, 18, 13, { bi: 0 }); m.cyl(P[1].map((v, i) => v + (P[0][i] - v) * .04), P[1].map((v, i) => v + (P[2][i] - v) * .10), .036, .036, 18, 6);
      [.30, .62, .94].forEach((t) => { const p = P[1].map((v, i) => v + (P[0][i] - v) * t), q = P[1].map((v, i) => v + (P[0][i] - v) * (t + .05)); m.cyl(p, q, .037, .037, 18, 6); }); m.boite([.272, .352, z], [.030, .030, .040], 5, { b: .006 }); m.boite([.240, .356, z], [.003, .004, .026], 14, { b: 0 });
      m.boite([-.148, .032, z], [.010, .030, .034], 6, { b: .004 }); m.boite([-.158, .026, z], [.003, .020, .024], 17, { b: 0 }); m.boite([-.158, .058, z], [.003, .003, .026], 7, { b: 0 });
    }
  });
  m.dans({ p: [-.60, 0, 1.0] }, () => { m.dalle([[-.030, -.24], [.045, -.24], [.045, .24], [-.030, .24]], -.10, .008, 11, { b: .004 }); });
  m.dans({ p: [-.42, 0, -1.14] }, () => { m.dalle([[-.12, -.15], [.10, -.15], [.10, .15], [-.12, .15]], -.10, .010, 11, { b: .004 }); module(m, [0, .005, 0], .078, .108, .104, { g: 33, fan: 0 }); for (let k = -1; k < 2; k++) { m.boite([.0, .128, k * .06], [.030, .022, .018], 6, { b: .004 }); T.forEach((s) => m.cyl([s * .015, .148, k * .06], [s * .015, .185, k * .06], .004, .003, 8, 11)); } });
  // les tours d'ancrage, aux deux rives
  T.forEach((s) => m.dans({ p: [0, 0, s * 1.27] }, () => {
    m.dalle(ngone(8, .175, .3927), -.12, .585, FER, { k: .88, b: .012 }); m.dalle(ngone(8, .160, .3927), .585, .602, FER, { b: 0 }); m.dalle(ngone(8, .180, .3927), .602, .640, ACI, { k: .96, b: .010, mh: 11 }); m.dalle(ngone(8, .112, .3927), .635, .715, 24, { k: .96, b: .004 }); m.dalle(ngone(8, .128, .3927), .715, .750, ACI, { k: .86, b: .008 }); m.dalle(ngone(8, .100, .3927), .750, .754, FER, { b: 0 }); cycle(8, (i, a) => sur(m, [Math.cos(a) * .1525, .330, Math.sin(a) * .1525], [Math.cos(a), .03, Math.sin(a)], () => { if (i % 2) { plaque(m, .042, .190, .012, i % 4 === 1 ? ACI : CLA); m.boite([0, .05, .0125], [.024, .060, .002], GRILLE, { b: 0 }); } else { plaque(m, .042, .100, .012, ACI, { y: -.105 }); plaque(m, .044, .080, .020, ACI, { y: .095 }); m.dans({ p: [0, .095, 0] }, () => insigne(m, .025, .020)); } }));
    cycle(8, (i, a) => m.dans({ a: -a }, () => { m.dans({ a: -.3927 }, () => { m.profil([[.12, -.10], [.226, -.10], [.220, -.03], [.186, .20], [.172, .585], [.12, .585]], -.022, .022, ACI, { b: .007 }); m.boite([.214, -.055, 0], [.016, .040, .025], DANGER, { b: .002 }); }); })); m.boite([.146, .650, 0], [.014, .012, .014], 6, { b: .003 }); m.cyl([.146, .64, 0], [.146, .93, 0], .007, .003, 8, 6); m.boite([.146, .933, 0], [.006, .005, .006], 14, { b: 0 });
  }));
  // la retenue derrière le pan qui saute, cachée tant qu'il tient
  const N = [[.10, .372], [.00, .325], [-.10, .235], [-.185, .125], [-.255, .020]]; for (let i = 0; i < 4; i++) m.profil([[N[i + 1][0], -.10], [N[i][0], -.10], N[i], N[i + 1]], .256, .744, 17, { b: 0 });
  for (const z of [.262, .738]) for (let k = 0; k < 5; k++) m.cyl([av(.1 + k * .07) + .05, .1 + k * .07, z - Math.sign(z - .5) * .06], [av(.1 + k * .07) + .05, .1 + k * .07, z + Math.sign(z - .5) * .03], .004, .004, 6, 6);
  for (let j = 0; j < 4; j++) for (let i = 0; i < 4; i++) m.part(.1, () => { const z = .25 + i * .125, y = j * .11; m.profil(COUPE(j ? y + .001 : -.02, y + .1085), z + .001, z + .124, 11, { b: .004 }); if (j === 3) { m.boite([-.110, H - .012, z + .0625], [.012, .012, .060], 5, { b: .003 }); m.boite([-.123, H - .012, z + .0625], [.002, .003, .050], 7, { b: 0 }); T.forEach((s) => m.boite([s * .098, H + .016, z + .0625], [.008, .018, .061], 6, { b: .003 })); } }, .02 + (j * 4 + i) * .02);
  return { ...m.fini(), h: .62, canons: [[0, .752, -1.27, .135], [-.02, H + .01, .04, .15], [0, .752, 1.27, .135]] }; // D1719 (Preda : « les deux tours côte à côte, je trouve pas ça super ») : une sur chaque tour d'ancrage, une au milieu de la crête ; les batteries de contre-mesures gardent le reste de la crête
}

/** Borne de la ligne : deux pylônes bas qui projettent un anneau du tunnel et tiennent le rail de lumière. */
export function borne() {
  const m = new Atelier();
  m.dalle([[-.30, -1.05], [.30, -1.05], [.30, 1.05], [-.30, 1.05]], -.12, .022, 11, { k: .98, b: .008 }); T.forEach((s) => { sur(m, [0, .36, s * 1.13], [0, 0, s], () => plaque(m, .070, .15, .030, CAMP)); [-1, 1].forEach((q) => { m.boite([q * .17, .03, s * 1.05], [.030, .040, .085], DANGER, { b: .004 }); verin(m, [q * .20, .07, s * 1.05], [q * .07, .46, s * 1.05], .018, { n: 7 }); }); }); m.boite([0, .026, 0], [.045, .006, .60], 7, { b: 0 });
  T.forEach((s) => { m.profil([[-.17, -.05], [.17, -.05], [.12, .34], [.05, .66], [-.05, .66], [-.12, .34]], Math.min(s * .97, s * 1.13), Math.max(s * .97, s * 1.13), 5, { b: .014 }); m.boite([0, .36, s * .960], [.028, .25, .010], 7, { b: 0 }); m.boite([0, .30, s * 1.145], [.070, .18, .020], 6, { b: .006 }); m.boite([0, .678, s * 1.05], [.030, .012, .050], 14, { b: 0 }); T.forEach((q) => m.boite([q * .22, .05, s * 1.02], [.050, .040, .11], 6, { b: .008 })); });
  return { ...m.fini(), h: .75 };
}
