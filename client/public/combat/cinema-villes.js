// D1463 : les structures de l'État dans le replay : bastion, Métropole, Capitale ; et les rochers du sol.
import { Atelier, T, add, cycle, dot, hasard, ngone, nrm } from './cinema-atelier.js';

/** Gratte-ciel à gradins : façades à fenêtres, arêtes nervurées, bandeau lumineux et flèche. */
function immeuble(m, x, z, w, d, h, g, lum) {
  const r = hasard(g), n = 2 + ((r() * 3) | 0);
  m.part(h, () => m.dans({ p: [x, 0, z], a: r() < .25 ? .785 : 0 }, () => {
    let y = 0, W = w, D = d;
    for (let i = 0; i < n; i++) {
      const H = i === n - 1 ? h - y : (.30 + r() * .25) * (h - y);
      m.boite([0, y + H / 2, 0], [W, H / 2, D], 12, { b: W * .10, t: [i === n - 1 ? .25 * r() : .03, .03], mh: 11 });
      if (r() < .75) T.forEach((s) => T.forEach((q) => m.boite([q * W, y + H * .46, s * D * .72], [W * .07, H * .46, D * .07], 6, { b: 0 })));
      if (r() < .55) m.boite([0, y + H, 0], [W * 1.05, w * .05, D * 1.05], r() < .4 ? lum : 6, { b: 0 });
      y += H; W *= .62 + r() * .2; D *= .62 + r() * .2;
    }
    if (r() < .5) m.boite([w * .98, h * .42, 0], [w * .05, h * .40, w * .05], lum, { b: 0 });
    m.boite([0, h + w * .12, 0], [W * .5, w * .12, D * .5], 6, { b: 0 });
    if (h > .28 && r() < .8) m.cyl([0, h, 0], [0, h * 1.22, 0], w * .09, w * .015, 6, 6);
  }));
}

/** Bastion : fort d'acier sombre en étoile, donjon à gradins, fentes éclairées. */
export function bastion() {
  const m = new Atelier();
  for (let i = 0; i < 6; i++) {
    const a = (i * Math.PI) / 3;
    m.dans({ a: -a }, () => {
      m.dalle([[1.16, .03], [.96, .25], [.62, .30], [.56, .1], [.56, -.1], [.62, -.30], [.96, -.25], [1.16, -.03]], -.10, .34, 5, { k: .84, b: .03, c: [.80, 0], mh: 11 });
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
  cycle(30, (i, a) => { if ([12, 13].includes(i)) return; m.dans({ a: -a }, () => { m.boite([1.275, -.005, 0], [.024, .055, .105], 5, { b: .008, t: [.45, .04] }); if (i % 3 === 0) m.boite([1.268, .054, 0], [.006, .005, .060], 7, { b: 0 }); if (i % 5 === 1) { m.boite([1.275, .03, .13], [.020, .10, .016], 6, { b: .004, t: [.3, .2] }); m.boite([1.275, .135, .13], [.010, .010, .010], 7, { b: 0 }); } }); });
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
    m.boite([1.41, .08, 0], [.045, .12, .185], 5, { b: .015, t: [.35, 0] });
    m.boite([1.447, .10, 0], [.008, .010, .15], i % 2 ? 7 : 9, { b: 0 });
    if (i % 4 === 2) { m.boite([1.40, .16, .185], [.075, .20, .06], 5, { b: .02, t: [.2, .2] }); m.boite([1.40, .37, .185], [.03, .012, .03], 7, { b: 0 }); }
  }));
  const pas = .135;
  for (let i = -9; i <= 9; i++) for (let j = -9; j <= 9; j++) {
    const x = i * pas + (r() - .5) * .02, z = j * pas + (r() - .5) * .02, d = Math.hypot(x, z), g = Math.exp(-d * d * 1.9), h = .05 + .10 * r() + g * (.30 + .62 * Math.pow(r(), 1.7)), w = .032 + .018 * r(), l = r();
    if (d > 1.28 || d < .24 || (j === 0 && x < 0)) continue;
    immeuble(m, x, z, w, .032 + .018 * l, h, i * 53 + j * 7 + 400, l < .72 ? 7 : 14);
  }
  // les rues : deux files de phares par avenue, coupées aux carrefours ; îlots bas entre les tours
  for (let i = -10; i <= 9; i++) for (let j = -10; j <= 9; j++) for (const s of [0, 1]) { const u = (i + .5) * pas, v = j * pas, x = s ? v + pas * .5 : u, z = s ? u : v + pas * .5, d = Math.hypot(x, z), L = pas * .40; if (d > 1.27 || d < .26) continue; const grand = (s ? i : i) % 3 === 0; [[-1, 14], [1, 7]].forEach(([q, c]) => { if (r() < (grand ? .05 : .40)) return; const e = q * (grand ? .010 : .006), h = [grand ? .0028 : .0016, .0014, L * (.45 + r() * .55)]; m.boite(s ? [u + e, .0615, v + pas * .5] : [v + pas * .5, .0615, u + e], s ? h : [h[2], h[1], h[0]], c, { b: 0 }); }); }
  for (let i = 0; i < 520; i++) { const a = r() * 6.283, d = .27 + 1.0 * Math.sqrt(r()), x = Math.cos(a) * d, z = Math.sin(a) * d, fx = Math.abs(x / pas - Math.floor(x / pas) - .5), fz = Math.abs(z / pas - Math.floor(z / pas) - .5); if (fx < .13 || fz < .13 || d > 1.29) continue; const w = .010 + .012 * r(), h = .010 + .030 * r() * r(); m.boite([x, .06 + h, z], [w, h, .010 + .012 * r()], r() < .6 ? 12 : 5, { b: .0015, mh: 11 }); if (r() < .3) m.boite([x, .062 + 2 * h, z], [w * .4, .003, w * .4], 6, { b: 0 }); }
  // passerelles suspendues entre les trois flèches et les quartiers hauts
  for (let i = 0; i < 14; i++) { const a = i * 2.4, d = .30 + .035 * i, y = .30 + .05 * (i % 5), b = a + .55 + r() * .4, A = [Math.cos(a) * d, y, Math.sin(a) * d], B = [Math.cos(b) * d * .92, y + .02, Math.sin(b) * d * .92]; m.part(y, () => { m.cyl(A, B, .0055, .0055, 8, 5); m.cyl([A[0], y - .006, A[2]], [B[0], y + .014, B[2]], .0022, .0022, 6, 7); }); }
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
    if (!k) { m.cyl([0, h * .80, 0], [0, h * .815, 0], w * 1.7, w * 1.7, 30, 5, { bi: .05 }); m.cyl([0, h * .806, 0], [0, h * .809, 0], w * 1.73, w * 1.73, 30, 7, { bi: 0 }); }
  }), .45 + k * .2));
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
