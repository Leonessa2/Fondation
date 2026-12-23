// D1463 : les structures de l'État dans le replay : Métropole, Capitale, Superviseur, barrage ; et les rochers du sol.
import { Atelier, T, add, cycle, dot, hasard, ngone, nrm, sur } from './cinema-atelier.js';
import { arcboutant, arceau, baie, fleche, fleuron, gable, lys, ogive, pinacle, rosace } from './cinema-gothique.js';
/** D1706 : un portail à voussures, dans le plan de sur : w demi-ouverture, H jambages, h ogive ; e largeur d'une voussure. */
const portailO = (m, w, H, h, e, { fond = 6, fleur = 1, mats = [13, 5, 13] } = {}) => { const C = (d) => [[w + d, 0], ...ogive(w + d, h + d * 1.4, 5).map(([x, y]) => [x, y + H]), [-w - d, 0]]; m.face(C(0).map(([x, y]) => [x, y, 0]), fond); mats.forEach((q, i) => arceau(m, C(e * i * 1.02), e, -e, e * (.4 + i * .7), q)); arceau(m, C(-e * .30), e * .34, 0, e * .5, 7); if (fleur) m.dans({ p: [0, H + h * .30, 0] }, () => lys(m, h * .34, e * .2, 13)); };

/** D1481 : une tour. Quatre silhouettes franches (lame, fût à pans, gradins, tours jumelles), façades à fenêtres, arêtes de métal, un seul trait de lumière. */
function immeuble(m, x, z, w, h, g) {
  const r = hasard(g), q = h > .34 ? (r() * 4) | 0 : 2, tr = (c, d) => m.boite(c, d, 7, { b: 0 });
  m.part(h, () => m.dans({ p: [x, .055, z], a: q === 1 ? .39 : 0 }, () => {
    m.boite([0, .018, 0], [w * 1.12, .022, w * 1.12], 5, { b: .004, t: [.05, .05], mh: 11 });
    if (q === 0) { // la lame : un biseau au sommet, un voile de métal sur le côté
      m.profil([[-w, 0], [w, 0], [w * .86, h * .80], [-w * .30, h], [-w * .86, h * .94]], -w * .62, w * .62, 12, { b: w * .08 });
      T.forEach((s) => m.profil([[-w * 1.06, 0], [w * .25, 0], [-w * .12, h * 1.02], [-w * .92, h * .97]], s * w * .60, s * w * .74, 5, { b: w * .05 })); tr([w * .965, h * .38, 0], [w * .035, h * .34, w * .07]);
    } else if (q === 1) { // le fût : huit pans, bagues, couronne
      m.dalle(ngone(8, w, .3927), 0, h * .62, 12, { k: .88, b: w * .05, mh: 6 }); m.dalle(ngone(8, w * .78, .3927), h * .62, h * .94, 12, { k: .84, b: w * .05, mh: 6 }); m.dalle(ngone(8, w * .98, .3927), h * .60, h * .635, 5, { b: .003 }); m.dalle(ngone(8, w * .80, .3927), h * .635, h * .642, 7, { b: 0 }); m.dalle(ngone(8, w * .74, .3927), h * .93, h * .97, 5, { k: .94, b: .003 }); fleche(m, w * .66, h * .16 + w * 2.6, h * .965, { mat: 6, crochets: 4, lucarnes: h > .30 ? 4 : 0, anneaux: [.34] }); cycle(8, (i, a) => pinacle(m, [Math.cos(a + .3927) * w * .84, h * .625, Math.sin(a + .3927) * w * .84], w * .075, w * .95, { mat: 13, pointe: 6 }));
    } else if (q === 2) { // les gradins
      let y = 0, W = w, D = w * (.75 + r() * .25); const n = h > .22 ? 3 : 2; for (let i = 0; i < n; i++) { const H = i === n - 1 ? h - y : (h - y) * (.42 + r() * .2); m.boite([0, y + H / 2, 0], [W, H / 2, D], 12, { b: W * .07, t: [.04, .04], mh: 11 }); m.boite([0, y + H, 0], [W * .97, w * .045, D * .97], 6, { b: .002 }); if (h > .15 && i < n - 1) T.forEach((s) => T.forEach((t) => pinacle(m, [s * W * .90, y + H - w * .02, t * D * .90], w * .080, w * .95, { mat: 13, pointe: 6 }))); if (i === n - 1) { const Y = y + H + w * .045, H2 = w * .95; m.solide([[-W * .95, Y, -D * .95], [W * .95, Y, -D * .95], [W * .95, Y, D * .95], [-W * .95, Y, D * .95], [-W * .62, Y + H2, -D * .04], [W * .62, Y + H2, -D * .04], [W * .62, Y + H2, D * .04], [-W * .62, Y + H2, D * .04]], [[0, 1, 2, 3], [7, 6, 5, 4], [0, 4, 5, 1], [2, 6, 7, 3], [1, 5, 6, 2], [3, 7, 4, 0]], 6, w * .02); m.boite([0, Y + H2 + w * .02, 0], [W * .62, w * .035, D * .05], 13, { b: 0 }); T.forEach((s) => pinacle(m, [s * W * .62, Y + H2 * .92, 0], w * .055, w * .70, { mat: 13, pointe: 13 })); } y += H; W *= .66; D *= .70; } if (h > .16) tr([w * .99, h * .20, 0], [w * .03, h * .17, w * .06]);
    } else { // les jumelles, réunies par un pont
      T.forEach((s) => { const H = s > 0 ? h : h * .84; m.boite([0, H / 2, s * w * .56], [w * .72, H / 2, w * .36], 12, { b: w * .06, t: [.10, .06], mh: 6 }); m.boite([0, H * 1.01, s * w * .56], [w * .58, w * .06, w * .28], 5, { b: .003 }); m.dans({ p: [0, 0, s * w * .56] }, () => { fleche(m, w * .30, w * 2.5, H * 1.01 + w * .05, { mat: 6, crochets: 5, lucarnes: 4, anneaux: [.34] }); T.forEach((a) => T.forEach((b) => pinacle(m, [a * w * .52, H * 1.01, b * w * .25], w * .06, w * .95, { mat: 13, pointe: 6 }))); }); });
      m.boite([0, h * .30, 0], [w * .46, h * .24, w * .24], 12, { b: 0 }); T.forEach((s) => m.dans({ p: [s * w * .475, 0, 0], a: s > 0 ? Math.PI / 2 : -Math.PI / 2 }, () => { m.dans({ p: [0, h * .56, w * .02] }, () => rosace(m, w * .22, { n: 8, lobes: 0, fleur: 0 })); m.dans({ p: [0, h * .56, 0] }, () => gable(m, w * .30, w * .55, w * .22, { mat: 5, bord: 13 })); })); m.boite([0, h * .56, 0], [w * .42, w * .16, w * .30], 5, { b: .004 }); tr([w * .43, h * .56, 0], [.002, w * .05, w * .24]);
    }
    r(); if (q === 0) m.dans({ p: [-w * .30, h * .94, 0] }, () => { fleche(m, w * .20, w * 2.2, 0, { n: 6, mat: 6, crochets: 5, lucarnes: 0, anneaux: [.25] }); });
  }));
}

/** Métropole : une forêt de tours derrière son rempart, trois flèches maîtresses. */
export function metropole() {
  const m = new Atelier(), r = hasard(77);
  m.dalle(ngone(24, 1.45), -.12, .06, 11, { k: .97, b: .015 });
  cycle(24, (i, a) => m.dans({ a: -a }, () => {
    // le rempart : un mur incliné, une galerie éclairée, un chemin de ronde
    m.profil([[1.33, -.02], [1.475, -.06], [1.430, .115], [1.385, .125], [1.33, .125]], -.186, .186, 5, { b: .008 }); m.profil([[1.33, .125], [1.400, .125], [1.418, .185], [1.385, .215], [1.33, .215]], -.184, .184, 13, { b: .008 }); m.boite([1.408, .124, 0], [.010, .006, .172], 7, { b: 0 });
    m.profil([[1.36, -.05], [1.500, -.075], [1.452, .15], [1.40, .235], [1.36, .235]], -.013, .013, 6, { b: .004 }); if (i % 2) m.boite([1.452, .055, .093], [.010, .016, .050], 9, { b: .002, i: .25 }); else T.forEach((q) => m.boite([1.450, .050, q * .093], [.012, .030, .040], 6, { b: .004, i: .25 }));
    if (i % 4 === 2) { m.dans({ p: [1.40, 0, .185] }, () => { m.dalle(ngone(8, .085, .3927), -.06, .27, 5, { k: .84, b: .008 }); m.dalle(ngone(8, .086, .3927), .27, .30, 13, { k: .94, b: .005 }); m.dalle(ngone(8, .072, .3927), .30, .312, 7, { b: 0 }); m.dalle(ngone(8, .092, .3927), .312, .330, 5, { b: .003 }); fleche(m, .086, .300, .330, { mat: 6, crochets: 6 }); cycle(8, (k, b) => m.dans({ a: -b }, () => sur(m, [.0800, .060, 0], [1, .05, 0], () => baie(m, .013, .100, .034, { mat: 13, e: .004, z: .004, n: 3, meneaux: 0, oeil: 0 })))); }); } else pinacle(m, [1.415, .225, 0], .0125, .130, { mat: 13, pointe: 6, lum: 1 });
    for (const q of [-.118, 0, .118]) sur(m, [1.4555, -.022, q], [.968, .25, 0], () => baie(m, .036, .050, .058, { mat: 13, verre: 6, e: .008, z: .008, n: 3, meneaux: 0, oeil: 0, fond: .001 }));
  }));
  const pas = .178;
  // les quartiers : peu de tours, larges, de plus en plus hautes vers le cœur ; les avenues restent libres
  for (let i = -7; i <= 7; i++) for (let j = -7; j <= 7; j++) {
    const x = i * pas, z = j * pas, d = Math.hypot(x, z), g = Math.exp(-d * d * 2.1), h = .07 + .12 * r() + g * (.26 + .62 * Math.pow(r(), 1.4)), w = .050 + .016 * r(), l = r();
    if (d > 1.24 || d < .26) continue;
    if (l < .12 && d > .5) { m.dalle(ngone(8, .070, .3927).map(([a, b]) => [a + x, b + z]), .055, .085, 5, { k: .94, b: .004, c: [x, z], mh: 11 }); m.anneau([x, .088, z], .046, .003, .002, 7, 7, 20); continue; }
    immeuble(m, x, z, w, h, i * 53 + j * 7 + 400);
    // au pied : des îlots bas et leurs machines
    for (let k = 0; k < 4; k++) { const a = k * 1.5708 + .785, q = .080, u = .010 + .012 * r(), H = .012 + .030 * r(); m.boite([x + Math.cos(a) * q, .06 + H, z + Math.sin(a) * q], [u, H, .010 + .010 * r()], r() < .6 ? 12 : 5, { b: .002, mh: 11 }); }
  }
  // les avenues : deux filets continus, blanc dans un sens, ambre dans l'autre, une rue sur deux
  for (let i = -7; i <= 6; i++) for (const s of [0, 1]) { const u = (i + .5) * pas, L = Math.sqrt(Math.max(0, 1.28 * 1.28 - u * u)), grand = i % 2 === 0; if (L < .2) continue; for (const t of T) { const a = Math.abs(u) < .27 ? .27 : 0, l = (L - a) / 2, c = t * (a + l); T.forEach((q) => { const e = q * .007, h = [.0016, .0012, l]; if (!grand && q < 0) return; m.boite(s ? [u + e, .0615, c] : [c, .0615, u + e], s ? h : [h[2], h[1], h[0]], q < 0 ? 14 : 7, { b: 0 }); }); } }
  // passerelles suspendues entre les trois flèches et les quartiers hauts
  for (let i = 0; i < 14; i++) { const a = i * 2.4, d = .30 + .035 * i, y = .30 + .05 * (i % 5), b = a + .55 + r() * .4, A = [Math.cos(a) * d, y, Math.sin(a) * d], B = [Math.cos(b) * d * .92, y + .02, Math.sin(b) * d * .92]; m.part(y, () => { m.cyl(A, B, .0055, .0055, 8, 5); m.cyl([A[0], y - .006, A[2]], [B[0], y + .014, B[2]], .0022, .0022, 6, 7); }, 1); }
  // les portes du rempart : quatre portails sous leur gâble et leur rose, entre deux flèches
  cycle(4, (i, a) => m.dans({ a: -a - .39 }, () => { sur(m, [1.4935, -.020, 0], [1, 0, 0], () => portailO(m, .066, .080, .100, .012)); m.dans({ p: [1.488, 0, 0], a: Math.PI / 2 }, () => { gable(m, .128, .230, .215, { mat: 5, bord: 13, z: .024 }); m.dans({ p: [0, .292, .008] }, () => rosace(m, .036, { n: 8, lobes: 0, fleur: 0 })); }); T.forEach((s) => m.dans({ p: [1.450, 0, s * .150] }, () => { m.dalle(ngone(8, .042, .3927), .05, .345, 13, { k: .92, b: .004 }); fleche(m, .042, .240, .343, { mat: 6, crochets: 6 }); })); }));
  cycle(4, (i, a) => m.dans({ a: -a - .39 }, () => { m.boite([1.43, .13, 0], [.055, .19, .13], 5, { b: .012, t: [.25, .12] }); T.forEach((s) => { m.profil([[1.40, -.05], [1.56, -.05], [1.50, .30], [1.42, .36]], s * .135 - .014, s * .135 + .014, 6, { b: .004 }); }); m.boite([1.62, .064, 0], [.16, .003, .004], 14, { b: 0 }); T.forEach((s) => m.boite([1.60, .02, s * .11], [.14, .03, .010], 11, { b: .004 })); }));
  m.dalle(ngone(12, .23), .04, .16, 5, { k: .9, b: .015 });
  [[0, 0, 1.26, .105], [-.11, .13, .96, .066], [.10, -.15, 1.06, .070]].forEach(([x, z, h, w], k) => m.part(h, () => m.dans({ p: [x, .10, z], a: k * .5 }, () => {
    let y = 0, W = w;
    [.34, .28, .22, .16].forEach((q) => {
      const H = h * q;
      m.dalle(ngone(6, W), y, y + H, 12, { k: .84, b: W * .07, mh: 6 });
      m.dalle(ngone(6, W * .92), y + H - .010, y + H + .014, 7, { b: 0 });
      cycle(6, (c, a) => m.dans({ a: -a }, () => m.profil([[W * .84, y], [W * 1.10, y], [W * .90, y + H * .96], [W * .76, y + H]], -W * .05, W * .05, 6, { b: 0 })));
      y += H; W *= .74;
    });
    fleche(m, W * .92, h * .26, y - .006, { n: 6, a0: 0, mat: 6, crochets: 8, lucarnes: 0, anneaux: [.18, .44], fleur: k ? .9 : 1.25 }); cycle(6, (c, a) => pinacle(m, [Math.cos(a) * W * 1.06, y - .02, Math.sin(a) * W * 1.06], W * .11, W * 1.7, { mat: 13, pointe: 6, lum: 1 }));
    cycle(3, (c, a) => m.dans({ a: -a + .5236 }, () => { const R = w * (k ? 1.95 : 2.15); pinacle(m, [R, -.02, 0], w * .13, h * .36, { mat: 5, pointe: 13, lum: 1 }); arcboutant(m, [R, h * .135], [w * .80, h * .235], w * .20, w * .055, 13, { creux: .8 }); arcboutant(m, [R * .97, h * .065], [w * .86, h * .125], w * .16, w * .050, 5, { creux: .8, lum: 0 }); }));
    // trois voiles de blindage montent le long du fût
    cycle(3, (c, a) => m.dans({ a: -a - .5236 }, () => { m.profil([[W * 1.9, 0], [w * 1.75, 0], [w * 1.22, h * .30], [w * .92, h * .66], [w * .62, h * .80], [w * .60, h * .62], [w * .80, h * .28]], -w * .12, w * .12, 13, { b: w * .03 }); m.boite([w * 1.10, h * .36, 0], [.004, h * .10, w * .035], 7, { b: 0 }); }));
  }), .98 + k * .004));
  return { ...m.fini(), h: 1.6, canons: Array.from({ length: 6 }, (_, i) => { const a = (i * Math.PI) / 3 + .13; return [Math.cos(a) * 1.36, .20, Math.sin(a) * 1.36, .14]; }) };
}

/** Capitale (Fort-Couronne) : socle monumental, basilique axiale, donjon coiffé d'une fleur de lys géante (D1706). */
export function capitale() {
  const m = new Atelier();
  [[1.55, -.14, .10, 11], [1.30, .10, .24, 5], [1.02, .24, .40, 11]].forEach(([r, a, b, q], i) => {
    m.dalle(ngone(16, r, .196), a, b, q, { k: .955, b: .02, mh: 11 });
    m.dalle(ngone(16, r * .962, .196), b - .004, b + .012, i === 1 ? 13 : 6, { b: .004 });
    cycle(16, (j, an) => m.dans({ a: -an }, () => {
      m.profil([[r * .93, a], [r * 1.03, a], [r * .965, b + .05], [r * .925, b + .07]], -.030, .030, 5, { b: .008 });
      if (i) T.forEach((s) => sur(m, [r * .9905, a + .012, s * .098 * r], [1, .30, 0], () => baie(m, .030, .046, .050, { mat: 13, e: .007, z: .008, n: 3, meneaux: 0, oeil: 0 }))); m.boite([r * .955, b + .02, .197 * r * 1.0], [.012, .016, .10 * r], 5, { b: .004 });
    }));
  });
  // les gradins sont habités : maisons fortes, cours et lampes en couronne
  { const r = hasard(41); [[1.48, .105, 90, 1.34], [1.23, .245, 74, 1.07]].forEach(([R, y0, n, R2], q) => { for (let i = 0; i < n; i++) { const a = (i / n) * 6.283 + (r() - .5) * .02, c = Math.cos(a), z = Math.sin(a); if (c < -.93) continue; const w = .014 + .014 * r(), h = .018 + .040 * r(), d = R2 + (R - R2) * (.2 + .6 * r()); m.dans({ a: -a }, () => { m.boite([d, y0 + h, 0], [w, h, .016 + .014 * r()], 12, { b: .002, t: [.15, .15], mh: 5 }); if (r() < .45) m.cyl([d, y0 + 2 * h, 0], [d, y0 + 2 * h + .05 + .05 * r(), 0], .004, .001, 6, 15); }); m.dans({ a: -a - .035 }, () => m.boite([R - .015, y0 + .012, 0], [.0035, .008, .0035], 14, { b: 0 })); } }); }
  // la voie triomphale, face à l'assaillant (−x)
  m.boite([-1.18, .20, 0], [.52, .20, .15], 5, { b: .02, t: [.12, .05] });
  T.forEach((s) => {
    for (let i = 0; i < 6; i++) { m.boite([-1.60 + i * .17, .45, s * .115], [.022, .11, .022], 5, { b: .005, t: [.5, .5] }); m.boite([-1.60 + i * .17, .575, s * .115], [.009, .016, .009], 14, { b: 0 }); }
    m.boite([-1.18, .405, s * .085], [.44, .006, .006], 7, { b: 0 });
  });
  // basilique : nef sous un toit aigu, bas-côtés, arcs-boutants, façade à deux tours
  m.part(.8, () => {
  m.boite([-.10, .58, 0], [.70, .20, .21], 12, { b: .015 });
  m.dans({ a: Math.PI / 2 }, () => m.profil([[-.23, .77], [.23, .77], [.02, 1.0], [-.02, 1.0]], -.80, .60, 6, { b: .01 }));
  T.forEach((s) => {
    m.boite([-.10, .50, s * .31], [.66, .12, .11], 12, { b: .015, t: [0, .2] });
    for (let i = 0; i < 8; i++) m.dans({ p: [-.72 + i * .18, 0, 0], a: s > 0 ? -Math.PI / 2 : Math.PI / 2 }, () => { pinacle(m, [.465, .36, 0], .024, .560, { mat: 5, pointe: 13, lum: 1 }); arcboutant(m, [.462, .640], [.206, .775], .046, .013, 13, { creux: .62 }); arcboutant(m, [.460, .560], [.330, .640], .034, .012, 5, { creux: .62, lum: 0 }); sur(m, [.4225, .405, .09], [1, .02, 0], () => baie(m, .046, .085, .070, { mat: 13, e: .009, z: .010 })); sur(m, [.2115, .625, .09], [1, 0, 0], () => baie(m, .052, .062, .070, { mat: 13, e: .009, z: .010 })); });
  });
  }, .35);
  // la façade : deux tours et leurs flèches ; au milieu, la grande rosace sous son gâble, au-dessus du portail ; à la croisée, la flèche
  m.part(.9, () => { m.boite([-.845, .69, 0], [.050, .31, .150], 5, { b: .010 }); sur(m, [-.8985, .385, 0], [-1, 0, 0], () => { portailO(m, .058, .085, .100, .015, { fond: 14 }); for (const q of [-3, -2, -1, 0, 1, 2, 3]) m.dans({ p: [q * .036, .248, 0] }, () => baie(m, .012, .042, .026, { mat: 13, e: .004, z: .008, n: 3, meneaux: 0, oeil: 0 })); m.boite([0, .238, .010], [.138, .006, .014], 13, { b: 0 }); m.boite([0, .334, .010], [.138, .006, .014], 13, { b: 0 }); m.dans({ p: [0, .460, .002] }, () => rosace(m, .098, { n: 12 })); }); m.dans({ p: [-.880, 0, 0], a: -Math.PI / 2 }, () => gable(m, .160, .250, .985, { mat: 5, bord: 13, z: .034, fleur: 1 })); m.dans({ p: [-.880, 0, 0] }, () => fleuron(m, 1.225, .070, 13)); }, .5);
  m.part(1.3, () => m.dans({ p: [-.24, 0, 0] }, () => { m.dalle(ngone(8, .078, .3927), .90, 1.06, 5, { k: .92, b: .006 }); cycle(8, (i, q) => { pinacle(m, [Math.cos(q + .3927) * .084, .96, Math.sin(q + .3927) * .084], .010, .230, { mat: 13, pointe: 6 }); m.dans({ a: -q }, () => sur(m, [.0700, .980, 0], [1, .05, 0], () => baie(m, .017, .036, .028, { mat: 13, e: .004, z: .005, n: 3, meneaux: 0, oeil: 0 }))); }); fleche(m, .070, .640, 1.056, { mat: 6, crochets: 9, anneaux: [.20, .44, .66] }); }), .8);
  [.215, -.215].forEach((z, q) => m.part(1.0, () => m.dans({ p: [-.86, .38, z] }, () => { const w = .068, h = .98;
    m.boite([0, h * .30, 0], [w, h * .30, w], 5, { b: .010, t: [.06, .06] }); T.forEach((c) => T.forEach((d) => { m.boite([c * w * .98, h * .27, d * w * .98], [w * .16, h * .27, w * .16], 13, { b: .003, t: [.2, .2] }); pinacle(m, [c * w * .98, h * .53, d * w * .98], w * .15, h * .20, { mat: 13, pointe: 6, lum: 1 }); }));
    cycle(4, (i, a) => m.dans({ a: -a }, () => { sur(m, [w * 1.005, h * .245, 0], [1, .012, 0], () => baie(m, w * .46, h * .17, w * .70, { mat: 13, e: w * .12, z: w * .12 })); if (i === 2) sur(m, [w * 1.03, .005, 0], [1, 0, 0], () => portailO(m, w * .52, h * .085, w * .80, w * .14, { fond: 14, fleur: 0 })); }));
    m.dalle(ngone(8, w * .98, .3927), h * .595, h * .76, 5, { k: .95, b: .004 }); cycle(8, (i, a) => m.dans({ a: -a }, () => sur(m, [w * .915, h * .615, 0], [1, .02, 0], () => baie(m, w * .22, h * .075, w * .36, { mat: 13, e: w * .06, z: w * .07, n: 3, meneaux: 0, oeil: 0 })))); m.dalle(ngone(8, w * 1.06, .3927), h * .755, h * .775, 13, { b: .002 });
    fleche(m, w * .92, h * .46, h * .772, { mat: 6, crochets: 8, anneaux: [.24, .52] }); cycle(8, (i, a) => pinacle(m, [Math.cos(a + .3927) * w * 1.02, h * .765, Math.sin(a + .3927) * w * 1.02], w * .09, h * .13, { mat: 13, pointe: 6 }));
  }), .3 + q * .3));
  // le donjon, ses gradins et leurs contreforts
  let y = .38;
  m.dans({ p: [.16, 0, 0] }, () => {
    [[.46, .28], [.37, .30], [.28, .32], [.19, .18]].forEach(([r, h], i) => m.part([.35, .9, 1.7, 2.3][i], () => {
      m.dalle(ngone(8, r, .3927), y, y + h, i % 2 ? 12 : 5, { k: .84, b: .015, mh: 11 });
      m.dalle(ngone(8, r * .90, .3927), y + h - .015, y + h + .02, i === 3 ? 7 : 13, { b: .004 });
      cycle(8, (j, a) => m.dans({ a: -a }, () => {
        m.profil([[r * .80, y], [r * 1.16, y], [r * 1.04, y + h * .62], [r * .82, y + h * 1.12], [r * .74, y + h]], -r * .055, r * .055, 5, { b: .005 });
        pinacle(m, [r * 1.00, y + h * .58, 0], r * .050, h * .78, { mat: 13, pointe: 6, lum: 1 }); m.dans({ a: -.3927 }, () => T.forEach((s) => sur(m, [r * .9239 * (1 - .16 * .14) + .003, y + h * .14, s * r * .165], [1, .148 * r / h, 0], () => baie(m, r * .115, h * .46, r * .24, { mat: 13, e: r * .030, z: r * .030 }))));
      }));
      y += h;
    }, [.1, .25, .4, .52][i]));
    m.part(2.6, () => {
    // la fleur de lys : quatre pétales de métal ouverts autour d'un fer de lance ; leur nervure est en lumière, la bague les tient
    const K = .31, Y = y + .055; m.dalle(ngone(8, .130, .3927), y - .02, y + .065, 5, { k: .62, b: .008 }); cycle(8, (i, a) => pinacle(m, [Math.cos(a + .3927) * .150, y - .02, Math.sin(a + .3927) * .150], .011, .240, { mat: 13, pointe: 6, lum: 1 }));
    fleuron(m, Y, K, 13); m.dalle(ngone(16, K * .235), Y - .010, Y + .012, 7, { b: 0 }); m.dalle(ngone(16, K * .205), Y + .034, Y + .050, 7, { b: 0 });
    cycle(4, (i, a) => m.dans({ a: -a - .7854 }, () => { m.peau([[.105, .12, .014], [.215, .44, .020], [.250, .62, .020], [.200, .80, .016], [.095, 1.0, .010], [.012, 1.19, .003]].map(([x, v, w]) => [[(x - w) * K, Y + v * K, -w * K], [(x + w) * K, Y + v * K, 0], [(x - w) * K, Y + v * K, w * K]]), 7, { vif: .5 }); }));
    }, .60);
  });
  // palais bas et tours d'angle
  cycle(8, (i, a) => {
    const b = a + .3927;
    m.part(.9, () => m.dans({ a: -b }, () => {
      m.boite([.78, .52, 0], [.09, .13, .15], 12, { b: .012, t: [.1, .1], mh: 11 });
      m.boite([.78, .70, 0], [.065, .06, .11], 5, { b: .01, t: [.15, .15] }); m.boite([.78, .80, 0], [.045, .05, .07], 12, { b: .006, t: [.2, .2] }); T.forEach((c) => T.forEach((d) => pinacle(m, [.78 + c * .080, .635, d * .135], .010, .150, { mat: 13, pointe: 6 }))); m.dans({ p: [.78, 0, 0] }, () => fleche(m, .044, .270, .845, { mat: 6, crochets: 5, lucarnes: 0 })); sur(m, [.8625, .420, 0], [1, .07, 0], () => baie(m, .048, .100, .080, { mat: 13, e: .010, z: .010 })); m.boite([.78, .765, 0], [.058, .006, .10], 13, { b: .002 }); T.forEach((s) => m.profil([[.70, .60], [.86, .60], [.83, .84], [.78, .98], [.74, .80]], s * .10 - .006, s * .10 + .006, 5, { b: .002 }));
      m.dans({ p: [1.12, .24, 0] }, () => {
        m.dalle(ngone(8, .105, .39), 0, .42, 5, { k: .82, b: .012 });
        m.dalle(ngone(8, .100, .39), .42, .47, 13, { b: .005 });
        m.dalle(ngone(8, .086, .39), .47, .60, 12, { k: .92, b: .006 }); m.dalle(ngone(8, .070, .39), .60, .68, 5, { k: .74, b: .006 }); m.dalle(ngone(8, .080, .39), .595, .612, 13, { b: .003 }); T.forEach((s) => m.profil([[.030, .44], [.098, .44], [.090, .74], [.066, .86], [.040, .62]], s * .034 - .005, s * .034 + .005, 5, { b: .002 })); fleche(m, .066, .380, .675, { mat: 6, crochets: 7, anneaux: [.24, .52] }); cycle(8, (k, c) => pinacle(m, [Math.cos(c + .39) * .096, .465, Math.sin(c + .39) * .096], .0095, .170, { mat: 13, pointe: 6 })); cycle(4, (k, c) => m.dans({ a: -c - .785 }, () => sur(m, [.0945, .110, 0], [1, .045, 0], () => baie(m, .022, .170, .055, { mat: 13, e: .007, z: .007, n: 4 }))));
      });
    }));
  });
  return { ...m.fini(), h: 1.95, canons: Array.from({ length: 8 }, (_, i) => { const a = (i * Math.PI) / 4; return [Math.cos(a) * 1.41, .11, Math.sin(a) * 1.41, .15]; }).filter((c) => c[0] > -1.3) };
}

/** Rocher : un éclat facetté, pour le sol et les débris. */
export function rocher(g) {
  const m = new Atelier(), r = hasard(g), a = (1 + Math.sqrt(5)) / 2;
  const V = [[-1, a, 0], [1, a, 0], [-1, -a, 0], [1, -a, 0], [0, -1, a], [0, 1, a], [0, -1, -a], [0, 1, -a], [a, 0, -1], [a, 0, 1], [-a, 0, -1], [-a, 0, 1]].map(nrm);
  const F = [[0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8], [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1]]
    .map((f) => f.map((i) => V[i])).flatMap(([A, B, C]) => { const x = nrm(add(A, B)), y = nrm(add(B, C)), z = nrm(add(C, A)); return [[A, x, z], [B, y, x], [C, z, y], [x, y, z]]; }).flatMap(([A, B, C]) => { const x = nrm(add(A, B)), y = nrm(add(B, C)), z = nrm(add(C, A)); return [[A, x, z], [B, y, x], [C, z, y], [x, y, z]]; });
  const plans = Array.from({ length: 26 }, () => [nrm([r() - .5, r() - .35, r() - .5]), .62 + r() * .34]), e = [1, .55 + r() * .4, .7 + r() * .3];
  const f = (p) => { let k = 1; for (const [q, d] of plans) { const c = dot(p, q); if (c > 1e-3) k = Math.min(k, d / c); } return [p[0] * k * e[0], p[1] * k * e[1], p[2] * k * e[2]]; };
  F.forEach((t) => m.face(t.map(f), 16));
  return m.fini();
}

/** Superviseur : la tour relais de l'État. Manteau clair fendu d'un trait d'énergie, globe de verre où tourne la planète, deux lentilles qui portent le tunnel hologramme ; au pied, la Gare, le Dépôt et le Radar. */
export function superviseur() {
  const m = new Atelier();
  // l'esplanade blindée : basse, en deux niveaux, une embase par tourelle
  m.dalle(ngone(24, 1.16), -.10, .045, 11, { k: .985, b: .010 }); m.dalle(ngone(12, .98, .26), .045, .085, 5, { k: .97, b: .010, mh: 11 });
  m.anneau([0, .087, 0], .90, .006, .004, 7, 7, 48); m.anneau([0, .087, 0], .56, .006, .004, 7, 7, 40);
  cycle(6, (i, a) => m.dans({ a: -a }, () => { m.dalle(ngone(8, .13, .3927), .045, .20, 5, { k: .80, b: .012, c: [.98, 0], mh: 6 }); m.boite([1.075, .11, 0], [.010, .014, .050], 7, { b: 0 }); T.forEach((s) => m.boite([.98, .13, s * .125], [.055, .045, .014], 6, { b: .004 })); }));
  cycle(24, (i, a) => { if (i % 4 === 0) return; m.dans({ a: -a }, () => { m.profil([[1.075, .040], [1.150, .040], [1.128, .088], [1.105, .100], [1.075, .100]], -.140, .140, 13, { b: .006 }); m.boite([1.141, .066, 0], [.005, .004, .115], 7, { b: 0, i: .4 }); m.profil([[1.07, .040], [1.160, .040], [1.132, .108], [1.07, .108]], -.150, -.138, 6, { b: .003 }); }); });
  // la Gare : halle longue aux bandes vitrées ; le Dépôt : citernes et blocs ; le Radar : coupole et parabole
  m.dans({ a: .5 }, () => {
    m.profil([[.42, .08], [.80, .08], [.80, .20], [.72, .275], [.50, .275], [.42, .20]], -.24, .24, 13, { b: .012 }); for (let k = -3; k < 4; k++) { m.profil([[.405, .08], [.815, .08], [.815, .205], [.728, .290], [.492, .290], [.405, .205]], k * .075 - .008, k * .075 + .008, 6, { b: .003 }); }
    for (let k = -3; k < 3; k++) m.boite([.803, .15, k * .075 + .0375], [.004, .036, .024], 12, { b: 0 }); T.forEach((s) => { m.dans({ p: [.61, .095, s * .243], a: s > 0 ? 0 : Math.PI }, () => baie(m, .092, .050, .105, { mat: 13, e: .014, z: .014 })); m.dans({ p: [.61, .268, s * .232] }, () => fleuron(m, 0, .075, 13)); });
  });
  m.dans({ a: 2.7 }, () => {
    [[.52, -.20], [.70, -.12], [.52, .02]].forEach(([x, z], i) => { m.cyl([x, .08, z], [x, .27 - i * .02, z], .078, .078, 24, 13); m.cyl([x, .27 - i * .02, z], [x, .295 - i * .02, z], .078, .040, 24, 6); m.cyl([x, .165, z], [x, .178, z], .0805, .0805, 24, 6); m.cyl([x, .182, z], [x, .186, z], .0800, .0800, 24, 7); });
    m.boite([.70, .14, .12], [.09, .06, .085], 5, { b: .010, t: [.06, .06], mh: 11 }); m.boite([.52, .13, .20], [.075, .05, .060], 13, { b: .010, mh: 11 }); m.garnit([[.62, .201, .19], [.78, .201, .19], [.78, .201, .05], [.62, .201, .05]], 9, 71, 6, .028, .030); m.boite([.792, .14, .12], [.003, .030, .060], 12, { b: 0 });
  });
  m.dans({ a: 4.55 }, () => {
    m.dalle(ngone(8, .17, .3927), .08, .20, 5, { k: .93, b: .010, c: [.62, 0], mh: 11 }); m.cyl([.62, .20, 0], [.62, .30, 0], .045, .035, 16, 6); m.dans({ p: [.62, .325, 0], a: .6 }, () => { const S = [[.020, -.02], [.075, -.005], [.125, .030], [.150, .062]]; for (let k = 0; k < 3; k++) m.cyl([S[k][1] * .8 + .01, S[k][1], 0], [S[k + 1][1] * .8 + .01, S[k + 1][1], 0], S[k][0], S[k + 1][0], 26, k === 2 ? 6 : 13, { bi: .02 }); m.cyl([.02, 0, 0], [.12, .13, 0], .006, .004, 8, 6); });
    T.forEach((s) => { m.boite([.52, .13, s * .22], [.07, .05, .045], 13, { b: .008, mh: 11 }); m.cyl([.55, .18, s * .22], [.55, .38, s * .22], .006, .003, 8, 6); m.boite([.55, .383, s * .22], [.007, .005, .007], 14, { b: 0 }); });
  });
  // le pied de la tour : une embase massive, qui ne bougera pas
  const G = (r, f, c) => [[-r, f], [-r * .52, r * .90], [r * .52, r * .90], [r * .98, r * .38], [r * .98, f]].map(([x, z]) => [x, z * c]); // une demi-coque
  const coque = (y0, y1, r, k, f = .038) => T.forEach((s) => m.dalle(G(r, f, s), y0, y1, 13, { k, b: .010, c: [0, 0] }));
  m.dalle(ngone(8, .44, .3927), .08, .22, 6, { k: .88, b: .014, mh: 11 }); cycle(8, (i, a) => m.dans({ a: -a }, () => { pinacle(m, [.475, .06, 0], .034, .560, { mat: 5, pointe: 13, lum: 1 }); arcboutant(m, [.468, .330], [.252, .505], .062, .020, 13, { creux: .70 }); arcboutant(m, [.462, .225], [.285, .330], .050, .018, 5, { creux: .70, lum: 0 }); m.profil([[.26, .20], [.38, .10], [.35, .20], [.27, .34]], -.020, .020, 5, { b: .006 }); m.boite([.375, .17, .085], [.005, .020, .035], 7, { b: 0 }); }));
  coque(.20, .55, .300, .90); m.cyl([0, .10, 0], [0, .57, 0], .17, .15, 20, 6); m.boite([0, .36, 0], [.215, .20, .014], 7, { b: 0 });
  // tout ce qui suit d'un seul tenant : la tour se rompt au-dessus de son embase
  m.part(1.55, () => {
    m.cyl([0, .53, 0], [0, 1.66, 0], .145, .100, 20, 6);
    [[.565, 1.02, .262, .885, .205], [1.045, 1.42, .226, .88, .172], [1.445, 1.66, .194, .90, .150]].forEach(([y0, y1, r, k, l], i) => {
      coque(y0, y1, r, k); m.boite([0, (y0 + y1) / 2, 0], [l * .92, (y1 - y0) / 2, .015], 7, { b: 0 });
      m.dalle(ngone(10, r * .93), y0 - .030, y0 + .004, 6, { b: .004 });
      const h = y1 - y0, pe = (1 - k) * r * .9 / h; T.forEach((s) => sur(m, [0, y0 + h * .16, s * (r * .9 * (1 - (1 - k) * .16) + .002)], [0, pe, s], () => baie(m, r * .30, h * .42, r * .50, { mat: 5, e: r * .075, z: r * .080 })));
      T.forEach((s) => { const P = [r * .75, r * .64 * s], Q = [-r * .76, r * .47 * s]; [P, Q].forEach(([x, z]) => pinacle(m, [x * .97, y1 - h * .20, z * .97], r * .075, h * .44, { mat: 13, pointe: 6, lum: 1 })); });
    });
    // la tête : balcon vitré, coupe qui porte le globe, arche fine et ses deux lentilles
    m.dalle(ngone(24, .150), 1.655, 1.725, 5, { k: 1.72, b: .006 }); m.dalle(ngone(24, .262), 1.725, 1.752, 13, { b: .006, mh: 11 }); m.cyl([0, 1.688, 0], [0, 1.700, 0], .213, .220, 36, 7); m.anneau([0, 1.790, 0], .252, .003, .003, 6, 6, 40); cycle(20, (i, a) => m.cyl([Math.cos(a) * .252, 1.75, Math.sin(a) * .252], [Math.cos(a) * .252, 1.79, Math.sin(a) * .252], .0022, .0022, 5, 6));
    m.cyl([0, 1.750, 0], [0, 1.800, 0], .125, .200, 36, 6); m.cyl([0, 1.800, 0], [0, 1.832, 0], .200, .200, 36, 5); m.cyl([0, 1.833, 0], [0, 1.838, 0], .150, .150, 30, 7);
    const Y = 1.850; m.anneau([0, Y - .012, 0], .216, .010, .012, 13, 7, 48); cycle(8, (i, a) => { if (i % 4 !== 2) pinacle(m, [Math.cos(a) * .248, 1.735, Math.sin(a) * .248], .0145, .230, { mat: 13, pointe: 6, lum: 1 }); }); cycle(12, (i, a) => m.dans({ a: -a }, () => sur(m, [.176, 1.662, 0], [1, -1.7, 0], () => baie(m, .016, .030, .028, { mat: 13, e: .005, z: .005, n: 3, meneaux: 0, oeil: 0 }))));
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
  for (let i = 0; i <= 12; i++) { const z = -1.5 + i * .25; if ((z > .3 && z < .7) || (z > -.8 && z < -.2)) continue; m.profil(COUPE(-.12, H - .035, .026), z - .020, z + .020, 5, { b: .005 }); m.boite([av(H) - .030, H - .075, z], [.006, .026, .008], 7, { b: 0 }); }
  for (let i = 0; i < 12; i++) { const z = -1.375 + i * .25; if ((z > .2 && z < .8) || (z > -.9 && z < -.1) || Math.abs(z) > 1.2 || (z > .8 && z < 1.2)) continue; sur(m, [av(.02) - .006, .02, z], [-1, .5, 0], () => arceau(m, [[.082, 0], ...ogive(.082, .100, 5).map(([x, y]) => [x, y + .075]), [-.082, 0]], .012, -.012, .012, 13)); }
  // le couronnement : chaussée, parapets, lampes
  for (let i = 0; i < 12; i++) { const z = -1.375 + i * .25; if (z > .2 && z < .8) continue; T.forEach((s) => m.boite([s * .098, H + .016, z], [.008, .018, .122], 6, { b: .003 })); m.boite([-.110, H - .012, z], [.012, .012, .122], 5, { b: .003 }); m.boite([-.123, H - .012, z], [.002, .003, .100], 7, { b: 0 }); m.cyl([.088, H + .02, z], [.088, H + .095, z], .0030, .0022, 6, 6); m.boite([.074, H + .096, z], [.018, .003, .005], 14, { b: 0 }); }
  for (let i = 0; i < 12; i++) { const z = -1.375 + i * .25; if ((z > .2 && z < .8) || (z > -.9 && z < -.1)) continue; const y = .235; m.boite([av(y) - .012, y, z], [.020, .006, .100], 6, { b: .002 }); m.boite([av(y) - .030, y + .016, z], [.002, .003, .100], 6, { b: 0 }); m.boite([av(y + .035) - .001, y + .035, z + .06], [.006, .022, .014], 6, { b: .002, i: -.46 }); m.boite([av(y + .035) - .009, y + .035, z + .06], [.002, .016, .009], 8, { b: 0, i: -.46 }); [-.07, 0].forEach((q) => m.boite([av(y + .03) - .004, y + .032, z + q], [.003, .003, .008], 14, { b: 0 })); }
  // les déversoirs : piles, vannes et nappes d'eau
  for (const z of [-.75, -.5, -.25]) {
    for (let j = 0; j < 6; j++) { const y1 = .392 - j * .062, y0 = y1 - .064; m.profil([[av(y0) - .018, y0], [av(y0) + .01, y0], [av(y1) + .01, y1], [av(y1) - .018, y1]], z - .078, z + .078, 17, { b: 0 }); }
    m.boite([-.075, .415, z], [.060, .024, .080], 6, { b: .006 }); m.boite([-.137, .425, z], [.003, .004, .060], 14, { b: 0 });
    T.forEach((s) => m.profil(COUPE(-.12, H + .02, .055), z + s * .090 - .010, z + s * .090 + .010, 11, { b: .004 }));
    m.boite([0, H + .085, z], [.070, .070, .062], 5, { b: .012, t: [.12, .10], mh: 11 }); m.boite([-.068, H + .095, z], [.004, .016, .040], 12, { b: 0 }); m.boite([0, H + .162, z], [.040, .008, .036], 6, { b: .003 }); T.forEach((s) => m.cyl([-.055, H + .02, z + s * .045], [-.115, .40, z + s * .045], .006, .006, 8, 6));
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
  m.dans({ p: [-.42, 0, -1.14] }, () => { m.dalle([[-.12, -.15], [.10, -.15], [.10, .15], [-.12, .15]], -.10, .010, 11, { b: .004 }); m.boite([0, .05, 0], [.075, .06, .100], 13, { b: .010, t: [.05, .05], mh: 11 }); m.boite([-.076, .06, 0], [.004, .022, .070], 12, { b: 0 }); for (let k = -1; k < 2; k++) { m.boite([.0, .128, k * .06], [.030, .022, .018], 6, { b: .004 }); T.forEach((s) => m.cyl([s * .015, .148, k * .06], [s * .015, .185, k * .06], .004, .003, 8, 11)); } });
  // les tours d'ancrage, aux deux rives
  T.forEach((s) => m.dans({ p: [0, 0, s * 1.27] }, () => {
    m.dalle(ngone(8, .175, .3927), -.12, .60, 5, { k: .86, b: .014, mh: 11 }); m.dalle(ngone(8, .168, .3927), .60, .635, 6, { b: .006 }); m.dalle(ngone(8, .110, .3927), .635, .725, 12, { k: .9, b: .006, mh: 11 }); m.dalle(ngone(8, .115, .3927), .725, .745, 6, { b: .004 });
    cycle(8, (i, a) => m.dans({ a: -a }, () => { m.boite([.146, .40, 0], [.006, .13, .010], 7, { b: 0 }); m.profil([[.13, -.10], [.205, -.10], [.150, .57], [.12, .57]], -.055, -.040, 6, { b: .003 }); })); fleche(m, .100, .400, .742, { mat: 6, crochets: 6, anneaux: [.24, .52] }); cycle(8, (i, a) => pinacle(m, [Math.cos(a + .3927) * .152, .625, Math.sin(a + .3927) * .152], .014, .190, { mat: 13, pointe: 6, lum: 1 }));
  }));
  // la retenue derrière le pan qui saute, cachée tant qu'il tient
  const N = [[.10, .372], [.00, .325], [-.10, .235], [-.185, .125], [-.255, .020]]; for (let i = 0; i < 4; i++) m.profil([[N[i + 1][0], -.10], [N[i][0], -.10], N[i], N[i + 1]], .256, .744, 17, { b: 0 });
  for (const z of [.262, .738]) for (let k = 0; k < 5; k++) m.cyl([av(.1 + k * .07) + .05, .1 + k * .07, z - Math.sign(z - .5) * .06], [av(.1 + k * .07) + .05, .1 + k * .07, z + Math.sign(z - .5) * .03], .004, .004, 6, 6);
  for (let j = 0; j < 4; j++) for (let i = 0; i < 4; i++) m.part(.1, () => { const z = .25 + i * .125, y = j * .11; m.profil(COUPE(j ? y + .001 : -.02, y + .1085), z + .001, z + .124, 11, { b: .004 }); if (j === 3) { m.boite([-.110, H - .012, z + .0625], [.012, .012, .060], 5, { b: .003 }); m.boite([-.123, H - .012, z + .0625], [.002, .003, .050], 7, { b: 0 }); T.forEach((s) => m.boite([s * .098, H + .016, z + .0625], [.008, .018, .061], 6, { b: .003 })); } }, .02 + (j * 4 + i) * .02);
  return { ...m.fini(), h: .62, canons: [[-.02, H + .01, -1.0, .15], [-.02, H + .01, -.06, .15], [-.02, H + .01, .16, .15], [-.02, H + .01, .92, .15], [-.10, .635, 1.27, .10], [-.10, .635, -1.27, .10]].slice(0, 4) };
}

/** Borne de la ligne : deux pylônes bas qui projettent un anneau du tunnel et tiennent le rail de lumière. */
export function borne() {
  const m = new Atelier();
  m.dalle([[-.30, -1.05], [.30, -1.05], [.30, 1.05], [-.30, 1.05]], -.12, .022, 11, { k: .98, b: .008 }); m.boite([0, .026, 0], [.045, .006, .60], 7, { b: 0 });
  T.forEach((s) => { m.profil([[-.17, -.05], [.17, -.05], [.12, .34], [.05, .66], [-.05, .66], [-.12, .34]], Math.min(s * .97, s * 1.13), Math.max(s * .97, s * 1.13), 5, { b: .014 }); m.boite([0, .36, s * .960], [.028, .25, .010], 7, { b: 0 }); m.boite([0, .30, s * 1.145], [.070, .18, .020], 6, { b: .006 }); m.boite([0, .678, s * 1.05], [.030, .012, .050], 14, { b: 0 }); T.forEach((q) => m.boite([q * .22, .05, s * 1.02], [.050, .040, .11], 6, { b: .008 })); });
  return { ...m.fini(), h: .75 };
}
