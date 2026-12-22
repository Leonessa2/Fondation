// D1463 : les structures de l'État dans le replay : bastion, Métropole, Capitale ; et les rochers du sol.
import { Atelier, T, add, cycle, dot, hasard, ngone, nrm } from './cinema-atelier.js';

/** D1481 : une tour. Quatre silhouettes franches (lame, fût à pans, gradins, tours jumelles), façades à fenêtres, arêtes de métal, un seul trait de lumière. */
function immeuble(m, x, z, w, h, g) {
  const r = hasard(g), q = h > .34 ? (r() * 4) | 0 : 2, tr = (c, d) => m.boite(c, d, 7, { b: 0 });
  m.part(h, () => m.dans({ p: [x, .055, z], a: q === 1 ? .39 : 0 }, () => {
    m.boite([0, .018, 0], [w * 1.12, .022, w * 1.12], 5, { b: .004, t: [.05, .05], mh: 11 });
    if (q === 0) { // la lame : un biseau au sommet, un voile de métal sur le côté
      m.profil([[-w, 0], [w, 0], [w * .86, h * .80], [-w * .30, h], [-w * .86, h * .94]], -w * .62, w * .62, 12, { b: w * .08 });
      T.forEach((s) => m.profil([[-w * 1.06, 0], [w * .25, 0], [-w * .12, h * 1.02], [-w * .92, h * .97]], s * w * .60, s * w * .74, 5, { b: w * .05 })); tr([w * .965, h * .38, 0], [w * .035, h * .34, w * .07]);
    } else if (q === 1) { // le fût : huit pans, bagues, couronne
      m.dalle(ngone(8, w, .3927), 0, h * .62, 12, { k: .88, b: w * .05, mh: 6 }); m.dalle(ngone(8, w * .78, .3927), h * .62, h * .94, 12, { k: .84, b: w * .05, mh: 6 }); m.dalle(ngone(8, w * .98, .3927), h * .60, h * .635, 5, { b: .003 }); m.dalle(ngone(8, w * .80, .3927), h * .635, h * .642, 7, { b: 0 }); m.dalle(ngone(8, w * .74, .3927), h * .93, h * .97, 5, { k: .8, b: .003 });
    } else if (q === 2) { // les gradins
      let y = 0, W = w, D = w * (.75 + r() * .25); const n = h > .22 ? 3 : 2; for (let i = 0; i < n; i++) { const H = i === n - 1 ? h - y : (h - y) * (.42 + r() * .2); m.boite([0, y + H / 2, 0], [W, H / 2, D], 12, { b: W * .07, t: [.04, .04], mh: 11 }); m.boite([0, y + H, 0], [W * .97, w * .045, D * .97], 6, { b: .002 }); y += H; W *= .66; D *= .70; } if (h > .16) tr([w * .99, h * .20, 0], [w * .03, h * .17, w * .06]);
    } else { // les jumelles, réunies par un pont
      T.forEach((s) => { const H = s > 0 ? h : h * .84; m.boite([0, H / 2, s * w * .56], [w * .72, H / 2, w * .36], 12, { b: w * .06, t: [.10, .06], mh: 6 }); m.boite([0, H * 1.01, s * w * .56], [w * .58, w * .06, w * .28], 5, { b: .003 }); }); m.boite([0, h * .56, 0], [w * .42, w * .16, w * .30], 5, { b: .004 }); tr([w * .43, h * .56, 0], [.002, w * .05, w * .24]);
    }
    if (h > .40 && r() < .6) { m.cyl([-w * .3, h * .95, 0], [-w * .3, h * 1.16, 0], w * .06, w * .012, 6, 6); m.boite([-w * .3, h * 1.16, 0], [.003, .003, .003], 14, { b: 0 }); }
  }));
}

/** Bastion : fort d'acier sombre en étoile, donjon à gradins, fentes éclairées. */
export function bastion() {
  const m = new Atelier();
  for (let i = 0; i < 6; i++) {
    const a = (i * Math.PI) / 3;
    m.dans({ a: -a }, () => {
      m.dalle([[1.16, .03], [.96, .25], [.62, .30], [.56, .1], [.56, -.1], [.62, -.30], [.96, -.25], [1.16, -.03]], -.10, .34, 5, { k: .84, b: .03, c: [.80, 0], mh: 11 });
      // la cuirasse : deux plaques claires qui coiffent la pointe
      T.forEach((s) => m.dans({ p: [1.055, .115, s * .135], a: s * .83 }, () => { m.boite([0, 0, 0], [.092, .135, .020], 13, { b: .010, t: [.12, .2] }); m.boite([0, -.02, s * .021], [.055, .010, .003], 7, { b: 0 }); }));
      m.dalle([[1.06, .03], [.92, .18], [.68, .22], [.68, -.22], [.92, -.18], [1.06, -.03]], .34, .40, 6, { k: .97, b: .012, c: [.82, 0] });
      T.forEach((s) => { m.boite([1.02, .13, s * .150], [.075, .016, .012], 7, { b: 0, a: s * .83 }); m.boite([.80, .16, s * .262], [.13, .10, .03], 6, { b: .01, a: s * .14 }); });
      m.boite([1.09, .24, 0], [.035, .05, .022], 6, { b: .006 }); T.forEach((s) => { m.boite([.905, .10, s * .255], [.05, .16, .03], 5, { b: .01, a: s * .55, t: [.3, 0] }); m.pieces([.80, .06, s * .285], [.12, 0, 0], [0, .06, 0], [0, 0, s], 5, 60 + i * 3 + s, 6, .03, .035); });
      m.pieces([.76, .40, 0], [.09, 0, 0], [0, 0, .15], [0, 1, 0], 8, 40 + i, 6, .05, .04);
    });
    m.dans({ a: -a - Math.PI / 6 }, () => {
      m.boite([.66, .11, 0], [.10, .21, .30], 5, { b: .03, t: [.35, .02], d: [-.02, 0] });
      for (let k = -2; k < 3; k++) m.boite([.757, .06, k * .11], [.030, .15, .020], 6, { b: .006, t: [.6, 0] });
      m.boite([.715, .235, 0], [.012, .014, .24], 7, { b: 0 });
      if (i === 2) { m.boite([.80, .06, 0], [.06, .16, .14], 6, { b: .02 }); m.boite([.862, .03, 0], [.006, .11, .085], 8, { b: 0 }); for (let k = 0; k < 4; k++) m.boite([.866, -.05 + k * .052, 0], [.007, .018, .080], 6, { b: .003 }); T.forEach((s) => m.boite([.870, .05, s * .108], [.006, .10, .006], 7, { b: 0 })); m.boite([.872, .165, 0], [.012, .010, .11], 7, { b: 0 }); T.forEach((s) => m.boite([.98, -.06, s * .16], [.14, .05, .025], 11, { b: .01, t: [.5, .2], d: [-.06, 0] })); }
    });
  }
  m.dalle(ngone(12, .70), -.05, .20, 11, { k: .98, b: .02 });
  cycle(6, (i, a) => m.dans({ a: -a - .52 }, () => {
    m.boite([.50, .26, 0], [.07, .07, .13], 5, { b: .015, t: [.2, .05] });
    m.boite([.566, .25, 0], [.006, .018, .09], 7, { b: 0 });
    if (i % 2) T.forEach((s) => m.cyl([.56, .20, s * .20], [.56, .34, s * .20], .045, .045, 14, 6));
  }));
  // la ceinture basse : murets blindés autour du parvis, soubassement et contreforts des bastions
  cycle(30, (i, a) => { if ([12, 13].includes(i)) return; m.dans({ a: -a }, () => { m.profil([[1.225, -.10], [1.330, -.10], [1.292, .050], [1.262, .068], [1.225, .068]], -.134, .134, 5, { b: .007 }); m.boite([1.302, .020, 0], [.006, .005, .112], 7, { b: 0, i: .25 }); m.profil([[1.24, -.10], [1.345, -.10], [1.300, .085], [1.24, .085]], .126, .142, 6, { b: .004 }); if (i % 5 === 1) { m.boite([1.275, .03, .13], [.020, .10, .016], 6, { b: .004, t: [.3, .2] }); m.boite([1.275, .135, .13], [.010, .010, .010], 7, { b: 0 }); } }); });
  cycle(6, (i, a) => m.dans({ a: -a }, () => { m.dalle([[1.19, .035], [.98, .275], [.62, .325], [.62, -.325], [.98, -.275], [1.19, -.035]], -.10, .012, 11, { k: .985, b: .010, c: [.8, 0] }); T.forEach((s) => { m.profil([[1.02, -.10], [1.19, -.10], [1.085, .20], [1.02, .27]], s * .118 - .018, s * .118 + .018, 6, { b: .006 }); m.boite([.72, .27, s * .268], [.07, .022, .02], 7, { b: 0 }); m.garnit(s > 0 ? [[.66, .03, .302], [.90, .03, .262], [.88, .12, .250], [.66, .12, .288]] : [[.90, .03, -.262], [.66, .03, -.302], [.66, .12, -.288], [.88, .12, -.250]], 9, 210 + i * 2 + s, 6, .028, .030); }); }));
  // l'équipement : ce qui donne l'échelle
  cycle(6, (i, a) => m.dans({ a: -a }, () => {
    m.dalle(ngone(8, .150, .3927), .40, .425, 5, { b: .006, c: [.86, 0] }); // l'embase de la tourelle
    T.forEach((s) => { m.cyl([.74, .40, s * .175], [.74, .46, s * .175], .022, .022, 12, 6); m.cyl([.74, .46, s * .175], [.74, .468, s * .175], .016, .016, 12, 7); m.cyl([.965, .405, s * .125], [.965, .50, s * .125], .0045, .003, 6, 6); m.boite([.965, .503, s * .125], [.006, .004, .006], 14, { b: 0 }); m.cyl([.70, .345, s * .235], [.93, .345, s * .185], .011, .011, 8, 6); m.cyl([.70, .318, s * .245], [.93, .318, s * .195], .007, .007, 8, 15); for (let k = 0; k < 4; k++) m.boite([.735 + k * .055, .333, s * (.236 - k * .012)], [.005, .024, .010], 6, { b: .002 }); });
    for (let k = 0; k < 5; k++) m.boite([1.115 - k * .002, .02 + k * .052, 0], [.010, .010, .058 - k * .004], 6, { b: .002, i: .25 });
    m.boite([1.060, .352, 0], [.05, .008, .020], 7, { b: 0 });
  }));
  cycle(6, (i, a) => m.dans({ a: -a - Math.PI / 6 }, () => {
    m.dalle([[.60, .19], [.80, .15], [.80, -.15], [.60, -.19]], .315, .335, 11, { b: .004 }); T.forEach((s) => m.boite([.70, .338, s * .150], [.085, .004, .004], 7, { b: 0, a: s * .2 }));
    if (i % 2) { m.cyl([.70, .335, 0], [.70, .345, 0], .085, .085, 20, 6); m.anneau([.70, .347, 0], .070, .004, .003, 7, 7, 24); } else { m.boite([.70, .365, 0], [.055, .030, .075], 5, { b: .008, t: [.2, .1] }); for (let k = -2; k < 3; k++) m.boite([.70, .398, k * .026], [.045, .004, .006], 6, { b: 0 }); }
    for (let k = 0; k < 3; k++) m.boite([.772, .02 + k * .012, .225 - k * .001], [.018, .004, .022], 14, { b: 0 });
  }));
  let y = .18;
  [[.40, .26, .86], [.32, .30, .86], [.235, .34, .88]].forEach(([r, h, k], i) => m.part([.3, .75, 1.1][i], () => {
    m.dalle(ngone(8, r, .3927), y, y + h, i === 1 ? 12 : 5, { k, b: .02, mh: 11 });
    cycle(4, (j, a) => m.dans({ a: -a - .785 }, () => { m.profil([[r * .92, y + .01], [r * 1.10, y + .01], [r * 1.02, y + h * .80], [r * .86, y + h * .97]], -r * .21, r * .21, 13, { b: .010 }); m.boite([r * 1.065, y + h * .42, 0], [.006, h * .26, r * .025], 7, { b: 0, i: .07 }); }));
    m.dalle(ngone(8, r * k * 1.10, .3927), y + h - .02, y + h + .025, 6, { b: .008 });
    cycle(8, (j, a) => m.dans({ a: -a }, () => {
      if (i < 2) m.profil([[r * .84, y], [r * 1.18, y], [r, y + h * .75], [r * .80, y + h]], -.022, .022, 6, { b: .006 });
      T.forEach((s) => m.boite([r * .90 * (1 - (1 - k) * .5), y + h * .55, s * r * .19], [.008, h * .30, .010], 7, { b: 0 }));
    }));
    // coursives, nervures et capteurs
    m.dalle(ngone(16, r * .985, .196), y + h * .30, y + h * .325, 6, { b: .003 }); m.dalle(ngone(16, r * .975, .196), y + h * .325, y + h * .335, 7, { b: 0 });
    cycle(16, (j, a) => m.dans({ a: -a - .196 }, () => { m.boite([r * .955, y + h * .62, 0], [.010, h * .26, .006], 6, { b: .002 }); if (j % 4 === i) { m.boite([r * .99, y + h * .72, 0], [.026, .018, .030], 5, { b: .005 }); m.cyl([r + .02, y + h * .72, 0], [r + .05, y + h * .72, 0], .012, .012, 10, 8); } }));
    y += h;
  }, [.1, .35, .5][i]));
  m.part(1.4, () => {
  m.dalle(ngone(8, .30, .3927), y, y + .10, 5, { k: 1.06, b: .02 });
  m.dalle(ngone(8, .318, .3927), y + .10, y + .15, 6, { b: .01 });
  cycle(8, (j, a) => m.dans({ a: -a }, () => m.boite([.288, y + .055, 0], [.006, .018, .075], 7, { b: 0 })));
  m.dalle(ngone(8, .20, .3927), y + .15, y + .30, 5, { k: .6, b: .02 });
  [[0, 0, .75], [.10, .06, .45], [-.09, .08, .38], [.02, -.11, .32]].forEach(([x, z, h]) => m.cyl([x, y + .22, z], [x, y + .22 + h, z], .018, .004, 8, 6));
  m.boite([0, y + .62, 0], [.03, .01, .03], 7, { b: 0 });
  m.dans({ p: [.20, y + .15, .12], a: .7 }, () => { m.cyl([0, 0, 0], [0, .12, 0], .015, .015, 8, 6); m.cyl([0, .13, 0], [.07, .17, 0], .03, .12, 18, 6); });
  }, .62);
  return { ...m.fini(), h: y + .3, canons: Array.from({ length: 6 }, (_, i) => { const a = (i * Math.PI) / 3; return [Math.cos(a) * .86, .40, Math.sin(a) * .86, .20]; }) };
}

/** Métropole : une forêt de tours derrière son rempart, trois flèches maîtresses. */
export function metropole() {
  const m = new Atelier(), r = hasard(77);
  m.dalle(ngone(24, 1.45), -.12, .06, 11, { k: .97, b: .015 });
  cycle(24, (i, a) => m.dans({ a: -a }, () => {
    // le rempart : un mur incliné, une galerie éclairée, un chemin de ronde
    m.profil([[1.33, -.02], [1.475, -.06], [1.430, .115], [1.385, .125], [1.33, .125]], -.186, .186, 5, { b: .008 }); m.profil([[1.33, .125], [1.400, .125], [1.418, .185], [1.385, .215], [1.33, .215]], -.184, .184, 13, { b: .008 }); m.boite([1.408, .124, 0], [.010, .006, .172], 7, { b: 0 });
    m.profil([[1.36, -.05], [1.500, -.075], [1.452, .15], [1.40, .235], [1.36, .235]], -.013, .013, 6, { b: .004 }); if (i % 2) m.boite([1.452, .055, .093], [.010, .016, .050], 9, { b: .002, i: .25 }); else T.forEach((q) => m.boite([1.450, .050, q * .093], [.012, .030, .040], 6, { b: .004, i: .25 }));
    if (i % 4 === 2) { m.dans({ p: [1.40, 0, .185] }, () => { m.dalle(ngone(8, .085, .3927), -.06, .27, 5, { k: .84, b: .008 }); m.dalle(ngone(8, .086, .3927), .27, .30, 13, { k: .94, b: .005 }); m.dalle(ngone(8, .072, .3927), .30, .312, 7, { b: 0 }); m.dalle(ngone(8, .078, .3927), .312, .345, 6, { k: .7, b: .004 }); }); }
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
  // les portes du rempart : quatre sas monumentaux
  cycle(4, (i, a) => m.dans({ a: -a - .39 }, () => { m.boite([1.43, .13, 0], [.055, .19, .13], 5, { b: .012, t: [.25, .12] }); m.boite([1.482, .07, 0], [.006, .10, .070], 8, { b: 0 }); T.forEach((s) => { m.boite([1.484, .07, s * .080], [.006, .11, .005], 7, { b: 0 }); m.profil([[1.40, -.05], [1.56, -.05], [1.50, .30], [1.42, .36]], s * .135 - .014, s * .135 + .014, 6, { b: .004 }); }); m.boite([1.486, .185, 0], [.006, .005, .078], 14, { b: 0 }); m.boite([1.62, .064, 0], [.16, .003, .004], 14, { b: 0 }); T.forEach((s) => m.boite([1.60, .02, s * .11], [.14, .03, .010], 11, { b: .004 })); }));
  m.dalle(ngone(12, .23), .04, .16, 5, { k: .9, b: .015 });
  [[0, 0, 1.75, .105], [-.11, .13, 1.18, .066], [.10, -.15, 1.34, .070]].forEach(([x, z, h, w], k) => m.part(h, () => m.dans({ p: [x, .10, z], a: k * .5 }, () => {
    let y = 0, W = w;
    [.34, .28, .22, .16].forEach((q) => {
      const H = h * q;
      m.dalle(ngone(6, W), y, y + H, 12, { k: .84, b: W * .07, mh: 6 });
      m.dalle(ngone(6, W * .92), y + H - .010, y + H + .014, 7, { b: 0 });
      cycle(6, (c, a) => m.dans({ a: -a }, () => m.profil([[W * .84, y], [W * 1.10, y], [W * .90, y + H * .96], [W * .76, y + H]], -W * .05, W * .05, 6, { b: 0 })));
      y += H; W *= .74;
    });
    m.cyl([0, y, 0], [0, y + h * .22, 0], W * .28, .003, 8, 6);
    // trois voiles de blindage montent le long du fût ; la maîtresse porte une couronne
    cycle(3, (c, a) => m.dans({ a: -a - .5236 }, () => { m.profil([[W * 1.9, 0], [w * 1.75, 0], [w * 1.22, h * .30], [w * .92, h * .66], [w * .62, h * .80], [w * .60, h * .62], [w * .80, h * .28]], -w * .12, w * .12, 13, { b: w * .03 }); m.boite([w * 1.10, h * .36, 0], [.004, h * .10, w * .035], 7, { b: 0 }); }));
    if (!k) { m.anneau([0, h * .815, 0], w * 1.55, w * .16, w * .14, 13, 7, 40); cycle(3, (c, a) => m.dans({ a: -a - .5236 }, () => m.boite([w * .95, h * .815, 0], [w * .55, w * .05, w * .07], 6, { b: .002 }))); }
  }), .98 + k * .004));
  return { ...m.fini(), h: 1.6, canons: Array.from({ length: 6 }, (_, i) => { const a = (i * Math.PI) / 3 + .13; return [Math.cos(a) * 1.36, .20, Math.sin(a) * 1.36, .14]; }) };
}

/** Capitale (Fort-Couronne) : socle monumental, basilique axiale, donjon ceint d'une couronne de flèches. */
export function capitale() {
  const m = new Atelier();
  [[1.55, -.14, .10, 11], [1.30, .10, .24, 5], [1.02, .24, .40, 11]].forEach(([r, a, b, q], i) => {
    m.dalle(ngone(16, r, .196), a, b, q, { k: .955, b: .02, mh: 11 });
    m.dalle(ngone(16, r * .962, .196), b - .004, b + .012, i === 1 ? 15 : 6, { b: .004 });
    cycle(16, (j, an) => m.dans({ a: -an }, () => {
      m.profil([[r * .93, a], [r * 1.03, a], [r * .965, b + .05], [r * .925, b + .07]], -.030, .030, 5, { b: .008 });
      if (i) T.forEach((s) => m.boite([r * .972, (a + b) / 2, s * .11], [.010, .040, .010], 7, { b: 0 })); m.boite([r * .955, b + .02, .197 * r * 1.0], [.012, .016, .10 * r], 5, { b: .004 });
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
  // basilique : nef sous un toit aigu, bas-côtés, arcs-boutants, façade à trois flèches
  m.part(.8, () => {
  m.boite([-.10, .58, 0], [.70, .20, .21], 12, { b: .015 });
  m.dans({ a: Math.PI / 2 }, () => m.profil([[-.23, .77], [.23, .77], [.02, 1.0], [-.02, 1.0]], -.80, .60, 6, { b: .01 }));
  T.forEach((s) => {
    m.boite([-.10, .50, s * .31], [.66, .12, .11], 12, { b: .015, t: [0, .2] });
    for (let i = 0; i < 8; i++) m.dans({ p: [-.72 + i * .18, 0, 0], a: s > 0 ? -Math.PI / 2 : Math.PI / 2 }, () => { m.profil([[.22, .38], [.50, .38], [.43, .62], [.26, .86], [.20, .86]], -.020, .020, 5, { b: .006 }); m.cyl([.44, .58, 0], [.44, .80, 0], .020, .003, 6, 15); });
  });
  }, .35);
  [[0, 1.30, .085], [.20, .98, .062], [-.20, .98, .062]].forEach(([z, h, w], q) => m.part(h, () => m.dans({ p: [-.86, .38, z] }, () => {
    m.boite([0, h * .26, 0], [w, h * .26, w], 5, { b: .012, t: [.10, .10] });
    m.boite([-w * .97, h * .24, 0], [.008, h * .17, w * .30], 7, { b: 0 });
    m.dalle(ngone(8, w * 1.04, .39), h * .52, h * .66, 12, { k: .8, b: .006 });
    m.dalle(ngone(8, w * .82, .39), h * .66, h * .80, 5, { k: .80, b: .004 }); m.dalle(ngone(8, w * .70, .39), h * .795, h * .81, 7, { b: 0 }); m.dalle(ngone(8, w * .60, .39), h * .81, h * .92, 12, { k: .74, b: .004 }); m.dalle(ngone(8, w * .46, .39), h * .92, h * .99, 5, { k: .5, b: .004 }); cycle(4, (i, a) => m.dans({ a: a + .785 }, () => m.profil([[w * .55, h * .60], [w * 1.02, h * .60], [w * .90, h * .84], [w * .60, h * 1.04], [w * .48, h * .80]], -w * .05, w * .05, 5, { b: .002 })));
    T.forEach((a) => T.forEach((b) => m.cyl([a * w * .85, h * .48, b * w * .85], [a * w * .85, h * .72, b * w * .85], w * .17, .002, 6, 15)));
    m.cyl([0, h * .98, 0], [0, h * 1.10, 0], .006, .002, 6, 15);
  }), .3 + q * .3));
  // le donjon, ses gradins et leurs contreforts
  let y = .38;
  m.dans({ p: [.16, 0, 0] }, () => {
    [[.46, .34], [.37, .42], [.28, .52], [.19, .50]].forEach(([r, h], i) => m.part([.35, .9, 1.7, 2.3][i], () => {
      m.dalle(ngone(8, r, .3927), y, y + h, i % 2 ? 12 : 5, { k: .84, b: .015, mh: 11 });
      m.dalle(ngone(8, r * .90, .3927), y + h - .015, y + h + .02, i === 3 ? 7 : 15, { b: .004 });
      cycle(8, (j, a) => m.dans({ a: -a }, () => {
        m.profil([[r * .80, y], [r * 1.16, y], [r * 1.04, y + h * .62], [r * .82, y + h * 1.12], [r * .74, y + h]], -r * .055, r * .055, 5, { b: .005 });
        T.forEach((s) => m.boite([r * .85, y + h * .45, s * r * .21], [.008, h * .28, r * .035], 7, { b: 0 }));
        m.cyl([r * .98, y + h * .60, 0], [r * .98, y + h * .98, 0], r * .055, .002, 6, 15);
      }));
      y += h;
    }, [.1, .25, .4, .52][i]));
    m.part(2.6, () => {
    // la couronne : douze flèches penchées vers le cœur, et le faisceau
    cycle(12, (i, a) => m.dans({ a: -a - .13 }, () => {
      const h = i % 2 ? .62 : .84;
      m.profil([[.14, y - .30], [.235, y - .30], [.300, y + h * .25], [.205, y + h], [.200, y + h * .30], [.13, y - .02]], -.014, .014, i % 2 ? 5 : 15, { b: .004 });
      m.boite([.262, y + .02, 0], [.006, .12, .006], 7, { b: 0 });
    }));
    m.cyl([0, y - .02, 0], [0, y + .30, 0], .070, .030, 12, 6);
    m.cyl([0, y + .28, 0], [0, y + 1.0, 0], .012, .006, 8, 7, { bi: 0 });
    }, .60);
  });
  // palais bas et tours d'angle
  cycle(8, (i, a) => {
    const b = a + .3927;
    m.part(.9, () => m.dans({ a: -b }, () => {
      m.boite([.78, .52, 0], [.09, .13, .15], 12, { b: .012, t: [.1, .1], mh: 11 });
      m.boite([.78, .70, 0], [.065, .06, .11], 5, { b: .01, t: [.15, .15] }); m.boite([.78, .80, 0], [.045, .05, .07], 12, { b: .006, t: [.2, .2] }); m.boite([.78, .765, 0], [.058, .006, .10], 15, { b: .002 }); T.forEach((s) => m.profil([[.70, .60], [.86, .60], [.83, .84], [.78, .98], [.74, .80]], s * .10 - .006, s * .10 + .006, 5, { b: .002 }));
      m.dans({ p: [1.12, .24, 0] }, () => {
        m.dalle(ngone(8, .105, .39), 0, .42, 5, { k: .82, b: .012 });
        m.dalle(ngone(8, .100, .39), .42, .47, 15, { b: .005 });
        m.dalle(ngone(8, .086, .39), .47, .60, 12, { k: .92, b: .006 }); m.dalle(ngone(8, .070, .39), .60, .68, 5, { k: .74, b: .006 }); m.dalle(ngone(8, .080, .39), .595, .612, 15, { b: .003 }); T.forEach((s) => m.profil([[.030, .44], [.098, .44], [.090, .74], [.066, .86], [.040, .62]], s * .034 - .005, s * .034 + .005, 5, { b: .002 })); m.cyl([0, .66, 0], [0, .98, 0], .010, .002, 6, 6);
        m.boite([.090, .22, 0], [.008, .12, .012], 7, { b: 0 });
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
    for (let k = -3; k < 3; k++) m.boite([.803, .15, k * .075 + .0375], [.004, .036, .024], 12, { b: 0 }); T.forEach((s) => { m.boite([.61, .155, s * .242], [.10, .070, .004], 8, { b: 0 }); m.boite([.61, .232, s * .246], [.11, .006, .005], 7, { b: 0 }); });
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
  m.dalle(ngone(8, .44, .3927), .08, .22, 6, { k: .88, b: .014, mh: 11 }); cycle(8, (i, a) => m.dans({ a: -a }, () => { m.profil([[.26, .20], [.47, .08], [.43, .23], [.27, .52]], -.020, .020, 5, { b: .006 }); m.boite([.375, .17, .085], [.005, .020, .035], 7, { b: 0 }); }));
  coque(.20, .55, .300, .90); m.cyl([0, .10, 0], [0, .57, 0], .17, .15, 20, 6); m.boite([0, .36, 0], [.215, .20, .014], 7, { b: 0 });
  // tout ce qui suit d'un seul tenant : la tour se rompt au-dessus de son embase
  m.part(1.55, () => {
    m.cyl([0, .53, 0], [0, 1.66, 0], .145, .100, 20, 6);
    [[.565, 1.02, .262, .885, .205], [1.045, 1.42, .226, .88, .172], [1.445, 1.66, .194, .90, .150]].forEach(([y0, y1, r, k, l], i) => {
      coque(y0, y1, r, k); m.boite([0, (y0 + y1) / 2, 0], [l * .92, (y1 - y0) / 2, .015], 7, { b: 0 });
      m.dalle(ngone(10, r * .93), y0 - .030, y0 + .004, 6, { b: .004 });
      T.forEach((s) => { m.boite([-r * .45, (y0 + y1) / 2, s * r * .80], [r * .10, (y1 - y0) * .36, .010], 12, { b: 0, a: s * -.35 }); m.boite([r * .10, y1 - .05, s * r * .855], [r * .34, .008, .010], 7, { b: 0 }); for (let j = 0; j < 4; j++) m.boite([r * .12, y0 + (y1 - y0) * (.18 + j * .17), s * r * .868], [r * .30, .005, .008], 6, { b: .001 }); });
    });
    // la tête : balcon vitré, coupe qui porte le globe, arche fine et ses deux lentilles
    m.dalle(ngone(24, .150), 1.655, 1.725, 5, { k: 1.72, b: .006 }); m.dalle(ngone(24, .262), 1.725, 1.752, 13, { b: .006, mh: 11 }); m.cyl([0, 1.688, 0], [0, 1.700, 0], .213, .220, 36, 7); m.anneau([0, 1.790, 0], .252, .003, .003, 6, 6, 40); cycle(20, (i, a) => m.cyl([Math.cos(a) * .252, 1.75, Math.sin(a) * .252], [Math.cos(a) * .252, 1.79, Math.sin(a) * .252], .0022, .0022, 5, 6));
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
  for (let i = 0; i <= 12; i++) { const z = -1.5 + i * .25; if (z > .3 && z < .7) continue; m.profil(COUPE(-.12, H - .035, .026), z - .020, z + .020, 5, { b: .005 }); m.boite([av(H) - .030, H - .075, z], [.006, .026, .008], 7, { b: 0 }); }
  // le couronnement : chaussée, parapets, lampes
  for (let i = 0; i < 12; i++) { const z = -1.375 + i * .25; if (z > .2 && z < .8) continue; T.forEach((s) => m.boite([s * .098, H + .016, z], [.008, .018, .122], 6, { b: .003 })); m.boite([-.110, H - .012, z], [.012, .012, .122], 5, { b: .003 }); m.boite([-.123, H - .012, z], [.002, .003, .100], 7, { b: 0 }); m.cyl([.088, H + .02, z], [.088, H + .095, z], .0030, .0022, 6, 6); m.boite([.074, H + .096, z], [.018, .003, .005], 14, { b: 0 }); }
  // les déversoirs : piles, vannes et nappes d'eau
  for (const z of [-.75, -.5, -.25]) {
    for (let j = 0; j < 6; j++) { const y1 = .392 - j * .062, y0 = y1 - .064; m.profil([[av(y0) - .018, y0], [av(y0) + .01, y0], [av(y1) + .01, y1], [av(y1) - .018, y1]], z - .078, z + .078, 17, { b: 0 }); }
    m.boite([-.075, .415, z], [.060, .024, .080], 6, { b: .006 }); m.boite([-.137, .425, z], [.003, .004, .060], 14, { b: 0 });
    T.forEach((s) => m.profil(COUPE(-.12, H + .02, .055), z + s * .090 - .010, z + s * .090 + .010, 11, { b: .004 }));
    m.boite([0, H + .085, z], [.070, .070, .062], 5, { b: .012, t: [.12, .10], mh: 11 }); m.boite([-.068, H + .095, z], [.004, .016, .040], 12, { b: 0 }); m.boite([0, H + .162, z], [.040, .008, .036], 6, { b: .003 }); T.forEach((s) => m.cyl([-.055, H + .02, z + s * .045], [-.115, .40, z + s * .045], .006, .006, 8, 6));
  }
  m.dalle([[-.52, -.92], [-.30, -.92], [-.30, -.08], [-.52, -.08]], -.10, .012, 11, { k: .98, b: .006, c: [-.4, -.5] }); for (let k = 0; k < 9; k++) m.boite([-.455, .022, -.86 + k * .09], [.020, .022, .014], 11, { b: .004, t: [.4, .2] });
  // la centrale : une salle des machines vitrée, ses alternateurs et ses transformateurs
  m.dans({ p: [-.40, 0, 1.02] }, () => {
    m.boite([0, .070, 0], [.115, .085, .190], 5, { b: .012, t: [.05, .02], mh: 11 }); m.boite([-.115, .085, 0], [.006, .040, .165], 12, { b: 0 }); m.boite([-.116, .142, 0], [.004, .005, .175], 7, { b: 0 });
    for (let k = -2; k < 3; k++) { m.boite([-.114, .065, k * .083], [.012, .080, .008], 6, { b: .003 }); m.cyl([.015, .155, k * .070], [.015, .190, k * .070], .028, .026, 20, 6); m.cyl([.015, .190, k * .070], [.015, .195, k * .070], .016, .016, 16, 7); }
  });
  m.dans({ p: [-.42, 0, -1.14] }, () => { m.boite([0, .05, 0], [.075, .06, .100], 13, { b: .010, t: [.05, .05], mh: 11 }); m.boite([-.076, .06, 0], [.004, .022, .070], 12, { b: 0 }); for (let k = -1; k < 2; k++) { m.boite([.0, .128, k * .06], [.030, .022, .018], 6, { b: .004 }); T.forEach((s) => m.cyl([s * .015, .148, k * .06], [s * .015, .185, k * .06], .004, .003, 8, 11)); } });
  // les tours d'ancrage, aux deux rives
  T.forEach((s) => m.dans({ p: [0, 0, s * 1.27] }, () => {
    m.dalle(ngone(8, .175, .3927), -.12, .60, 5, { k: .86, b: .014, mh: 11 }); m.dalle(ngone(8, .168, .3927), .60, .635, 6, { b: .006 }); m.dalle(ngone(8, .110, .3927), .635, .725, 12, { k: .9, b: .006, mh: 11 }); m.dalle(ngone(8, .115, .3927), .725, .745, 6, { b: .004 });
    cycle(8, (i, a) => m.dans({ a: -a }, () => { m.boite([.146, .40, 0], [.006, .13, .010], 7, { b: 0 }); m.profil([[.13, -.10], [.205, -.10], [.150, .57], [.12, .57]], -.055, -.040, 6, { b: .003 }); })); m.cyl([.03, .74, 0], [.03, .95, 0], .008, .003, 8, 6); m.boite([.03, .953, 0], [.007, .005, .007], 14, { b: 0 });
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
