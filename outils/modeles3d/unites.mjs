// D1466 : créatures et soldats du replay en 3D, resculptés (même principe que outils/unites-replay.html : des formes simples,
// fondues entre elles, une matrice par forme et par image). Matières : 0 chair, 1 chitine, 2 corne, 3 glande, 4 œil,
// 5 armure peinte, 6 toile et métal sombre, 7 lumière, 8 visière, 9 peinture du camp.
const PI = Math.PI, T = [-1, 1], mel = (a, b, t) => a + (b - a) * t, m3 = (a, b, t) => a.map((v, i) => v + (b[i] - v) * t), plus = (a, x, y, z) => [a[0] + x, a[1] + y, a[2] + z];

/** Une faux : une lame continue de A à C, tirée vers B, faite de tronçons plats qui s'affinent ; w largeur à la racine, e épaisseur relative. */
const faux = (f, A, B, C, w, e = .30, n = 5) => { const P = (t) => m3(m3(A, B, t), m3(B, C, t), t), W = (t) => w * Math.pow(1 - t, .62) * (1 + .35 * Math.sin(PI * Math.min(1, t * 1.6))) + .0015; for (let i = 0; i < n; i++) f.L.push([[...P(i / n), W(i / n)], [...P((i + 1) / n), W((i + 1) / n)], [6, 2, .006, -10], [e, 0, 0, 0]]); return P; };

/** Patte d'insecte : hanche, cuisse galbée sous sa plaque, genou à éperon, tibia en lame dentelée, griffes. Le pied suit la même
 *  course que sur les sprites : au sol pendant 55 % du cycle, il recule de `pas`. */
export function patte(f, h, s, pied, ph, pas, lev, R, o) {
  const t = ((ph % 1) + 1) % 1, S = o.sur || .55, sur = t < S, u = sur ? t / S : (t - S) / (1 - S), x = pied[0] + pas * (sur ? .5 - u : u - .5), y = sur ? 0 : Math.sin(u * PI) * lev, z = pied[1] * s;
  const H = [h[0], h[1], h[2] * s], P = [x, y + R[3], z], M = [mel(H[0], x, .42) + (o.av || 0), Math.max(H[1], y) + (o.genou ?? .2) + y * .4, mel(H[2], z, o.ec ?? .52)], Q = plus(m3(H, M, .52), 0, .012, 0);
  f.ell(H, [R[0] * 1.25, R[0] * 1.1, R[0] * 1.15], 0, .06); f.cone(H, Q, R[0] * .72, R[0] * 1.02, 0, .035); f.cone(Q, M, R[0] * 1.0, R[1] * .70, 0, .02);
  f.cone(plus(m3(H, M, .28), 0, R[0] * .34, s * R[0] * .22), plus(m3(H, M, .90), 0, R[1] * .28, s * R[1] * .20), R[0] * .82, R[1] * .74, 1, .008);
  f.ell(M, [R[1] * 1.02, R[1] * 1.08, R[1] * .92], 1, .01); f.cone(plus(M, 0, R[1] * .4, 0), plus(M, -.045, R[1] + (o.epine ?? .08), s * .035), R[1] * .55, .002, 2, .008);
  const I = plus(m3(M, P, .40), (M[0] - P[0]) * .10 + .018, .02, s * .040); f.cone(M, I, R[1] * .62, R[1] * .92, 1, .015); f.cone(I, P, R[1] * .90, R[2] * .55, 1, .012);
  [.18, .52].forEach((k) => { const b = m3(I, P, k); f.cone(plus(b, -.008, 0, 0), plus(b, -.050 - R[1] * .5, -.004, s * .018), R[1] * .34, .002, 2, .006); });
  f.cone(P, [P[0] + (o.griffe ?? .06), Math.max(.004, P[1] - R[3]), P[2] + s * .02], R[2] * .75, .003, 2, .008); f.cone(P, [P[0] - .035, Math.max(.004, P[1] - R[3]), P[2] + s * .012], R[2] * .6, .003, 2, .008);
}

/** Grouillant : coureur bas et sec, deux faux portées haut, crâne en coin. */
const gru = { gl: [1., .16, .50], f(e, forme) {
  const f = forme(), md = e.m, w = md ? 0 : e.marche ? e.t : 0, B = .34 + (md ? -.14 : e.marche ? Math.sin(e.t * 4 * PI) * .018 : Math.sin(e.t * 2 * PI) * .012), at = e.marche || md ? 0 : Math.sin(e.t * 2 * PI), dos = e.marche ? Math.sin(e.t * 2 * PI) * .03 : 0;
  f.ell([-.36, B + .0, 0], [.24, .135, .155], 0, .02).ell([-.12, B - .005, 0], [.17, .085, .100], 0, .10).ell([.14, B + .060, 0], [.23, .185, .185], 0, .10).ell([.36, B + .085, 0], [.14, .115, .115], 0, .09);
  T.forEach((s) => { f.cone([.02, B + .03, s * .12], [.26, B + .09, s * .11], .050, .060, 0, .05); f.cone([-.46, B + .01, s * .09], [-.20, B + .0, s * .10], .055, .035, 0, .05); });
  // la queue, en segments
  const q = [[-.55, B + .02, dos], [-.70, B + .06, dos * 1.6], [-.84, B + .14, dos * 2.2], [-.95, B + .26, dos * 2.6], [-1.02, B + .42, dos * 2.8]]; for (let i = 0; i < 4; i++) f.cone(q[i], q[i + 1], .078 - .016 * i, .062 - .016 * i, i ? 1 : 0, .02); f.cone(q[4], plus(q[4], -.02, .16, 0), .016, .002, 2, .01); [1, 2, 3].forEach((i) => f.cone(plus(q[i], 0, .03, 0), plus(q[i], -.09, .10, 0), .022, .002, 2, .01));
  // le dos : lames qui se chevauchent, crête et piquants
  [[-.54, .010, .15, .110, .125], [-.40, .030, .18, .135, .158], [-.24, .030, .17, .120, .138], [-.08, .040, .17, .130, .150], [.07, .085, .20, .182, .206], [.22, .110, .18, .172, .196], [.36, .115, .14, .128, .152]].forEach(([x, y, a, b, c], i) => {
    f.plaque([x, B + y, 0], [a, b, c], 1, [.24 - .035 * i, 0, 0], .022, .10); f.cone([x - .06, B + y + b * .90, 0], [x - .17, B + y + b + .075 + .022 * (3 - Math.abs(i - 3)), 0], .024, .002, 2, .012);
    if (i % 2) T.forEach((s) => f.cone([x - .02, B + y + b * .55, s * c * .72], [x - .12, B + y + b * .78, s * c * 1.18], .016, .002, 2, .01)); });
  // la tête
  const hx = .56, hy = B + .095 + (md ? -.09 : at * .02); f.cone([.38, B + .09, 0], [hx - .04, hy, 0], .085, .070, 0, .05); f.ell([hx + .02, hy, 0], [.16, .080, .094], 0, .04, [-.16, 0, 0]);
  f.plaque([hx - .03, hy + .022, 0], [.235, .108, .128], 1, [-.18, 0, 0], .022, .0); f.plaque([hx + .10, hy + .012, 0], [.125, .066, .078], 1, [-.30, 0, 0], .016, .05); f.cone([hx - .12, hy + .08, 0], [hx - .40, hy + .22, 0], .042, .003, 2, .02); T.forEach((s) => { f.cone([hx - .12, hy + .05, s * .09], [hx - .36, hy + .13, s * .20], .036, .003, 2, .02); });
  T.forEach((s) => {
    f.cone([hx - .08, hy + .05, s * .07], [hx - .27, hy + .10, s * .15], .026, .002, 2, .015); f.ell([hx + .085, hy + .018, s * .060], [.020, .012, .011], 4, 0, [-.3, 0, 0]); f.ell([hx + .050, hy + .030, s * .076], [.013, .009, .008], 4, 0, [-.3, 0, 0]);
    f.cone([hx + .02, hy - .045, s * .050], [hx + .16, hy - .055 - at * .01, s * .072], .032, .020, 1, .01); f.cone([hx + .16, hy - .055 - at * .01, s * .072], [hx + .27, hy - .045, s * .018], .020, .002, 2, .008);
    f.cone([hx + .02, hy - .075, s * .030], [hx + .19, hy - .105 - at * .02, s * .030], .026, .010, 0, .02); [.07, .13, .18].forEach((k) => f.cone([hx + k, hy - .035, s * .034], [hx + k + .012, hy - .078, s * .030], .009, .001, 2, .004));
    // la faux : bras, coude, lame plate et tranchante
    const lv = md ? -.25 : (e.lv || 0) + at * .10 + (e.marche ? Math.sin(e.t * 2 * PI + (s > 0 ? PI : 0)) * .03 : 0), A = [.24, B + .13, s * .15], C = [.28, B + .42 + lv * .5, s * .30], D = [.56, B + .56 + lv, s * .31], F = [.84, B + .40 + lv * 1.5, s * .285], G = [1.02, B + .02 + lv * 2, s * .23];
    f.ell(A, [.090, .085, .078], 0, .05); f.cone(A, C, .058, .046, 0, .03); f.cone(plus(m3(A, C, .30), -.03, 0, s * .02), plus(m3(A, C, .95), -.02, 0, s * .012), .044, .044, 1, .010); f.ell(C, [.054, .054, .048], 1, .01); f.cone(plus(C, 0, .02, 0), plus(C, -.09, .11, s * .02), .024, .002, 2, .008); f.cone(C, D, .044, .036, 1, .012);
    const la = faux(f, D, plus(F, .14, .14, 0), G, .046, .30); [.42, .58, .74].forEach((k) => { const q = la(k); f.cone(q, plus(q, -.075, -.040, 0), .014, .001, 2, .008); });
    f.cone(D, plus(D, .05, .075, 0), .020, .002, 2, .008);
    [-.36, .16].forEach((x, i) => patte(f, [x, B - .01, .12], s, [x + (i ? .20 : -.20) + (md ? (i ? .06 : -.06) : 0), md ? .62 : .47], e.course ? w + [0, .46][i] + (s > 0 ? .07 : 0) : e.marche ? w + ((i + (s > 0 ? 1 : 0)) % 2) * .5 : .27, e.course ? .62 : e.marche ? .52 : 0, e.course ? .20 : .17, i ? [.074, .046, .024, .014] : [.092, .054, .027, .016], { sur: e.course ? .38 : .55, genou: md ? .10 : .13, av: (i ? .05 : -.07), epine: .07, ec: .62 }));
    f.ell([-.40, B - .01, s * .118], [.055, .030, .028], 3, .012); f.ell([-.27, B - .005, s * .105], [.036, .022, .022], 3, .012);
  }); return f.L; } };

/** Ailé : le même sang, taillé pour le vol ; quatre voiles qui battent. */
const ail = { gl: [1., .30, .34], f(e, forme) {
  const f = forme(), md = e.m, b = e.b ?? (md ? 1.1 : Math.cos(e.t * 2 * PI)), B = .30 - (md ? 0 : b * .035);
  f.ell([-.10, B, 0], [.30, .12, .125], 0).ell([.20, B + .02, 0], [.17, .115, .115], 0, .10).cone([-.30, B - .01, 0], [-.62, B - .05, 0], .090, .055, 0, .06);
  [[-.34, 0], [-.18, .02], [-.02, .035], [.14, .045], [.28, .045]].forEach(([x, y], i) => { f.plaque([x, B + y, 0], [.15, .115 + .008 * (2 - Math.abs(i - 2)), .125], 1, [.16 - .05 * i, 0, 0], .020, .05); f.cone([x - .04, B + y + .10, 0], [x - .15, B + y + .19, 0], .020, .002, 2, .01); });
  const q = [[-.62, B - .05, 0], [-.80, B - .04, 0], [-.96, B + .02, 0], [-1.08, B - .04, 0]]; [0, 1].forEach((i) => f.cone(q[i], q[i + 1], .052 - .014 * i, .038 - .014 * i, 1, .015)); f.cone(q[2], q[3], .026, .002, 2, .01);
  f.ell([.42, B + .03, 0], [.135, .062, .072], 0, .05); f.plaque([.38, B + .045, 0], [.18, .080, .098], 1, [-.14, 0, 0], .018, .0); f.cone([.30, B + .09, 0], [.10, B + .19, 0], .026, .002, 2, .015);
  T.forEach((s) => {
    f.ell([.475, B + .045, s * .054], [.018, .011, .010], 4); f.cone([.46, B - .005, s * .040], [.60, B - .02, s * .055], .024, .014, 1, .01); f.cone([.60, B - .02, s * .055], [.69, B - .03, s * .012], .014, .002, 2, .008); f.cone([.32, B + .08, s * .06], [.16, B + .12, s * .15], .020, .002, 2, .01);
    // serres repliées
    [.18, -.06].forEach((x, i) => { f.cone([x, B - .06, s * .07], [x - .08, B - .19, s * .13], .034, .022, 0, .03); f.cone([x - .08, B - .19, s * .13], [x + .06, B - .29, s * .11], .020, .013, 1, .01); f.cone([x + .06, B - .29, s * .11], [x + .15, B - .33, s * .09], .013, .002, 2, .006); });
    // les ailes : un os, un coude, trois doigts, et la membrane tendue
    [[.12, 1, 1], [-.12, .72, -1]].forEach(([x, k, r], j) => { const a = (j ? -b : b) * (md ? .3 : .52) + .16, a2 = a - (j ? -1 : 1) * Math.sin(e.t * 2 * PI) * .30 * (md ? 0 : 1) - .10, O = [x, B + .08, s * .09], E = [x + .10 * k, O[1] + Math.sin(a) * .42 * k, O[2] + s * Math.cos(a) * .42 * k], W = [x - .06 * k, E[1] + Math.sin(a2) * .62 * k, E[2] + s * Math.cos(a2) * .62 * k];
      f.cone(O, E, .040 * k, .024 * k, 1, .015); f.cone(E, W, .022 * k, .004, 1, .01); f.cone(E, plus(E, .07, .04, 0), .018, .002, 2, .006);
      const pan = (a, b, wa, wb) => f.L.push([[...a, wa * k], [...b, wb * k], [6, 6, .012, -10], [.02, 1, 0, 0]]), rec = (q, w) => plus(q, -w * k * .92, 0, 0), M = m3(E, W, .5);
      pan(rec(O, .15), rec(E, .19), .15, .19); pan(rec(E, .19), rec(M, .155), .19, .155); pan(rec(M, .155), rec(W, .02), .155, .02);
      [[E, .46], [m3(E, W, .27), .40], [M, .35], [m3(E, W, .76), .19]].forEach(([q, d]) => f.cone(q, plus(q, -d * k * .90, -.004, 0), .017, .0095, 1, .014)); });
    f.ell([-.22, B - .045, s * .085], [.050, .030, .028], 3, .012);
  }); return f.L; } };

/** Ce que les deux grands gagnent sur les sprites : plaques, vertèbres, dents, tendons, ongles. */
const plusCra = (f, e) => { const md = e.m, at = e.marche || md ? 0 : Math.max(0, Math.sin(e.t * 2 * PI)), B = .44 + (md ? -.22 : e.marche ? Math.sin(e.t * 4 * PI) * .02 : -at * .03), mv = md ? -.16 : 0, cx = .44 - at * .10, cy = B + .38 - at * .02 + (md ? -.36 : 0), hx = cx + .15, hy = cy + .02;
  for (let i = 0; i < 5; i++) { const u = i / 4, x = mel(.14, cx - .04, u), y = mel(B + .16, cy + .06, u); f.cone([x - .09, y, 0], [x - .23, y + .05 + .03 * u, 0], .030 - .003 * i, .002, 2, .015); }
  T.forEach((s) => { for (let i = 0; i < 4; i++) f.cone([.22 - .13 * i, B - .02, s * .17], [.17 - .13 * i, B - .13, s * .07], .026, .014, 1, .02); [.02, .07, .12, .17].forEach((k, i) => f.cone([hx + k, hy - .035, s * (.070 - .01 * i)], [hx + k + .012, hy - .085, s * (.064 - .01 * i)], .010, .001, 2, .004));
    f.cone([hx - .12, hy + .06, s * .08], [hx - .36, hy + .16, s * .17], .030, .002, 2, .015); f.cone([hx - .08, hy + .09, s * .04], [hx - .26, hy + .26, s * .07], .026, .002, 2, .015); f.cone([-.30, B + .14 + mv, s * .24], [-.62, B + .10 + mv, s * .20], .024, .016, 0, .02); f.cone([-.62, B + .10 + mv, s * .20], [-.80, B + .16 + mv, s * .06], .016, .008, 0, .02); });
  return f; };
const plusBeh = (f, e) => { const md = e.m, at = e.marche || md ? 0 : Math.sin(e.t * 2 * PI), B = .62 + (md ? -.28 : e.marche ? Math.sin(e.t * 4 * PI) * .018 : at * .012), hx = .80, hy = B - .02 + (md ? -.10 : at * .02);
  T.forEach((s) => {
    [[-.80, .02, .27, .30], [-.52, .12, .31, .39], [-.20, .18, .33, .43], [.14, .19, .32, .41], [.44, .14, .27, .35]].forEach(([x, y, ry, rz], i) => { f.cone([x - .02, B + y + ry * .28, s * rz * .93], [x - .14, B + y + ry * .22, s * rz * 1.26], .034, .003, 2, .02); if (i < 4) f.cone([x - .02, B + y + ry * .92, s * rz * .30], [x - .14, B + y + ry * 1.16, s * rz * .40], .030, .003, 2, .02); });
    // cou et mâchoires
    f.cone([.42, B + .02, s * .20], [hx - .06, hy - .04, s * .13], .13, .10, 0, .08); [.06, .12, .18, .23].forEach((k, i) => f.cone([hx + k, hy - .075, s * (.13 - .022 * i)], [hx + k + .02, hy - .150, s * (.12 - .022 * i)], .018, .002, 2, .006)); f.cone([hx - .02, hy - .15, s * .08], [hx + .20, hy - .17, s * .06], .055, .030, 0, .04);
    f.ell([hx + .12, hy + .06, s * .135], [.018, .013, .012], 4);
    // cuisses : faisceaux, genouillères, fanons
    [[-.55, 0], [.38, .5]].forEach(([x, d], i) => { const t = ((e.marche ? e.t + d + (s > 0 ? .5 : 0) : .27) % 1 + 1) % 1, sur = t < .6, u = sur ? t / .6 : (t - .6) / .4, X = x + .04 + (e.marche ? .42 * (sur ? .5 - u : u - .5) : 0), Y = e.marche && !sur ? Math.sin(u * PI) * .11 : 0, Z = s * (md ? .62 : .42), K = [x + .06 * (i ? 1 : -1) + (X - x) * .5, Math.max(.30, B - .30) + Y * .7, Z];
      f.cone([x - .15, B + .06, s * .30], plus(K, -.05, .04, s * .03), .105, .060, 0, .05); f.cone([x + .14, B + .04, s * .30], plus(K, .05, .05, s * .02), .100, .055, 0, .05); f.cone(plus(K, .05, .05, s * .05), plus(K, .16, .13, s * .11), .042, .003, 2, .02);
      f.plaque(plus([X, .22 + Y, Z], .035, 0, s * .012), [.125, .115, .125], 1, [-.15, 0, 0], .026, -.5); f.cone([X - .09, .10 + Y, Z], [X - .17, .012 + Y, Z + s * .02], .040, .004, 2, .02); }); });
  T.forEach((s) => { const bras = (A, C, D, E, F, r, g) => { f.ell(A, [r * 1.7, r * 1.6, r * 1.5], 0, .08); f.cone(A, C, r * 1.15, r * .95, 0, .05); f.cone(plus(m3(A, C, .25), -.03, .03, s * .03), plus(C, -.02, .02, s * .02), r * .95, r * 1.0, 1, .015); f.ell(C, [r * 1.12, r * 1.12, r * 1.0], 1, .02); f.cone(plus(C, -.01, r * .5, 0), plus(C, -.16 * g, .20 * g, s * .05), r * .55, .004, 2, .02); f.cone(C, D, r * .92, r * .72, 1, .02); f.cone(plus(D, -.02, r * .3, 0), plus(D, .06 * g, .17 * g, s * .02), r * .45, .003, 2, .015); const la = faux(f, D, plus(E, .20 * g, .16 * g, 0), F, r * 1.02, .30, 6); [.36, .50, .64, .78].forEach((k) => { const q = la(k); f.cone(q, plus(q, -.15 * g, -.05 * g, 0), r * .28, .002, 2, .012); }); };
    const v = at * .03;
    bras([.40, B + .16, s * .32], [.50, B + .56 + v, s * .58], [.92, B + .74 + v * 2, s * .62], [1.40, B + .46 + v * 3, s * .56], [1.70, B - .16 + v * 3, s * .42], .088, 1); bras([.52, B - .06, s * .26], [.74, B + .10 + v, s * .48], [1.02, B + .10 + v, s * .48], [1.28, B - .10 + v, s * .42], [1.42, B - .42 + v, s * .30], .056, .62); });
  [0, 1, 2].forEach((i) => f.cone([-1.02 - .16 * i, B - .04 - .09 * i, 0], [-1.13 - .16 * i, B + .10 - .08 * i, 0], .040 - .008 * i, .003, 2, .02)); return f; };

/** L'ancien Marine sculpté ; depuis D1488, le jeu monte le sien en pièces dures (client/public/combat/cinema-marine.js) et ne garde que ses gestes. */
const inf = { gl: [.10, .42, .75], f(e, forme) {
  const f = forme(), os = [], O = (n) => { while (os.length < f.L.length) os.push(n); };
  const w = e.marche ? e.t * 2 * PI : 0, bo = e.marche ? Math.abs(Math.sin(w)) * .025 : 0, rc = 0, av = e.marche ? .05 : 0, y = bo;
  const seg = (a, b, l, ep, m, o = {}) => { const g = Math.atan2(b[1] - a[1], b[0] - a[0]); f.boite(plus(m3(a, b, .5), -Math.sin(g) * (o.d || 0), Math.cos(g) * (o.d || 0), o.z || 0), [Math.hypot(b[0] - a[0], b[1] - a[1]) / 2 * (o.k || .8), ep, l], m, { r: o.r ?? .010, g: [g, 0, o.x || 0] }); };
  T.forEach((s) => { const c = s > 0 ? 'G' : 'D', k = 0, l = e.marche ? Math.max(0, Math.cos(w + (s > 0 ? PI : 0))) : 0, X = k * .31, Y = l * .15, H = [0, .50 + y, s * .070], G = [k * .15 + .065, .285 + l * .08, s * .092], C = [X - .015, .085 + Y, s * .095];
    f.cone(H, G, .062, .046, 6, .02); O('cuisse' + c); f.cone(G, C, .045, .032, 6, .02); O('tibia' + c); seg(H, G, .040, .014, 5, { d: .050, k: .66 }); f.boite(plus(m3(H, G, .5), 0, 0, s * .048), [.030, .070, .012], 5, { r: .008, g: [Math.atan2(G[0] - H[0], H[1] - G[1]), 0, 0] });
    O('cuisse' + c); f.boite(plus(G, .036, .004, 0), [.022, .040, .036], 5, { r: .012, g: [k * .3, 0, 0] }); seg(G, C, .036, .013, 5, { d: .036, k: .70 }); f.cone(m3(G, C, .25), m3(G, C, .7), .046, .036, 5, .008);
    O('tibia' + c); f.boite([X + .012, .052 + Y, s * .097], [.052, .034, .036], 6, { r: .014 }); f.boite([X + .050, .036 + Y, s * .099], [.060, .024, .036], 5, { r: .014 }); f.boite([X + .024, .012 + Y, s * .099], [.094, .012, .040], 6, { r: .008 });
    O('pied' + c);
    // épaulière à pans, liseré du camp
    f.boite([-.012, .815 + y, s * .182], [.078, .058, .040], 5, { r: .016, t: .22, g: [0, 0, s * .42] }); f.boite([-.012, .775 + y, s * .214], [.070, .030, .018], 5, { r: .010, g: [0, 0, s * .22] }); f.boite([.062, .800 + y, s * .196], [.008, .040, .020], 9, { r: .004, g: [0, 0, s * .36] });
    f.boite([-.012, .842 + y, s * .168], [.060, .012, .034], 5, { r: .006, g: [0, 0, s * .42] }); f.boite([-.070, .800 + y, s * .196], [.010, .034, .022], 6, { r: .004, g: [0, 0, s * .36] }); f.boite([.030, .782 + y, s * .230], [.016, .008, .003], 7, { r: .001, g: [0, 0, s * .22] });
    O('torse'); f.boite([.030, .500 + y, s * .128], [.030, .032, .018], 6, { r: .006 }); f.boite([.030, .526 + y, s * .130], [.032, .008, .020], 5, { r: .003 }); f.boite([-.02, .505 + y, s * .125], [.034, .040, .016], 6, { r: .008 }); f.boite([.070, .520 + y, s * .055], [.018, .030, .030], 6, { r: .008 }); O('bassin'); });
  // buste
  f.boite([0, .515 + y, 0], [.075, .045, .098], 6, { r: .030 }); O('bassin'); f.cone([0, .54 + y, 0], [.0 + av, .66 + y, 0], .078, .092, 6, .03); f.boite([.075, .590 + y, 0], [.018, .040, .060], 5, { r: .010, g: [.10, 0, 0] }); O('ventre');
  f.boite([av, .745 + y, 0], [.088, .092, .132], 5, { r: .030, t: .10 }); T.forEach((s) => f.boite([.088 + av, .765 + y, s * .058], [.022, .054, .050], 5, { r: .012, g: [.22, s * -.22, 0] })); f.boite([.104 + av, .700 + y, 0], [.012, .026, .044], 6, { r: .006 }); f.boite([.112 + av, .770 + y, .058], [.004, .010, .024], 7, { r: .002, g: [.22, -.22, 0] }); f.boite([av, .845 + y, 0], [.058, .020, .070], 6, { r: .010 }); f.boite([.020 + av, .862 + y, 0], [.052, .018, .060], 5, { r: .010, g: [-.12, 0, 0] }); [-1, 0, 1].forEach((k) => f.boite([.096 + av, .655 + y + k * .018, 0], [.014, .005, .052 - Math.abs(k) * .006], 6, { r: .002 })); T.forEach((s) => { f.boite([.100 + av, .806 + y, s * .070], [.012, .006, .026], 6, { r: .002, g: [.22, s * -.22, 0] }); f.cone([.090 + av, .690 + y, s * .085], [-.060 + av, .640 + y, s * .115], .010, .010, 6, .006); });
  // sac dorsal
  f.boite([-.128 + av, .745 + y, 0], [.046, .105, .098], 6, { r: .014 }); f.boite([-.170 + av, .720 + y, 0], [.014, .062, .058], 5, { r: .008 }); T.forEach((s) => { f.cyl(5, [-.150 + av, .80 + y, s * .078], .024, .085, 5, { r: .008 }); f.cone([-.165 + av, .665 + y, s * .060], [-.185 + av, .610 + y, s * .064], .020, .027, 6, .004); f.ell([-.186 + av, .612 + y, s * .064], [.016, .008, .016], 7); f.cone([-.120 + av, .850 + y, s * .050], [-.050 + av, .905 + y, s * .055], .009, .009, 6, .006); }); f.boite([-.186 + av, .735 + y, 0], [.004, .034, .008], 7, { r: .001 }); f.cone([-.15 + av, .85 + y, -.075], [-.20 + av, 1.16 + y, -.085], .005, .002, 6);
  O('torse');
  // casque
  const hx = .026 + av, hy = .925 + y; f.cone([av, .84 + y, 0], [hx, .90 + y, 0], .046, .044, 6, .01); f.ell([hx - .006, hy + .012, 0], [.082, .082, .070], 5, .01); f.boite([hx - .030, hy - .020, 0], [.052, .048, .066], 5, { r: .020 }); f.boite([hx + .056, hy + .014, 0], [.030, .022, .056], 8, { r: .014, g: [-.12, 0, 0] }); f.boite([hx + .080, hy + .016, 0], [.010, .0055, .043], 7, { r: .003, g: [-.12, 0, 0] }); f.boite([hx + .050, hy + .046, 0], [.040, .012, .060], 5, { r: .008, g: [-.20, 0, 0] }); f.boite([hx + .060, hy - .034, 0], [.026, .024, .036], 6, { r: .012, g: [.25, 0, 0] }); f.boite([hx - .010, hy + .088, 0], [.062, .010, .014], 9, { r: .005 }); T.forEach((s) => { f.cyl(3, [hx - .004, hy + .002, s * .070], .026, .010, 6, { r: .005 }); f.boite([hx + .062, hy - .034, s * .032], [.010, .010, .008], 6, { r: .003 }); }); f.boite([hx + .030, hy + .052, -.066], [.018, .010, .008], 7, { r: .003 });
  O('tete');
  // bras et fusil
  const R1 = [-.005 + av, .775 + y, -.190], R2 = [.045 - rc + av, .600 + y, -.200], R3 = [.215 - rc + av, .640 + y, -.075], L1 = [-.005 + av, .775 + y, .190], L2 = [.120 - rc + av, .610 + y, .185], L3 = [.330 - rc + av, .665 + y, .010];
  [[R1, R2, R3], [L1, L2, L3]].forEach(([a, b, c], j) => { const q = 'DG'[j]; f.cone(a, b, .046, .037, 6, .015); O('bras' + q); f.ell(b, [.042, .040, .040], 5, .01); f.cone(b, c, .036, .027, 6, .015); f.cone(m3(b, c, .18), m3(b, c, .72), .043, .035, 5, .006); f.ell(c, [.032, .028, .026], 6, .01); O('avant' + q); });
  const F = (x, z = 0) => [x - rc + av, .690 + y, -.030 + z]; f.boite(F(.215), [.125, .036, .021], 6, { r: .007 }); f.boite(plus(F(.300), 0, .022, 0), [.115, .016, .017], 5, { r: .005 }); f.boite(plus(F(.040), 0, -.014, 0), [.070, .034, .016], 6, { r: .010, g: [.10, 0, 0] }); f.boite(plus(F(.225), 0, -.075, 0), [.024, .050, .013], 6, { r: .005, g: [.20, 0, 0] }); f.boite(plus(F(.385), 0, -.012, 0), [.070, .022, .019], 5, { r: .006 }); f.cyl(4, F(.510), .0125, .080, 6, { r: .004 }); f.cyl(4, F(.590), .019, .028, 6, { r: .005 }); f.cyl(4, plus(F(.200), 0, .058, 0), .017, .052, 6, { r: .005 }); f.cyl(4, plus(F(.254), 0, .058, 0), .014, .004, 7, { r: .001 }); f.boite(plus(F(.300), 0, .0, -.021), [.030, .006, .002], 7, { r: .001 }); [.415, .440, .465, .490].forEach((x) => f.cyl(4, F(x), .0185, .0045, 6, { r: .002 })); f.boite(plus(F(.440), 0, .015, 0), [.044, .003, .005], 7, { r: .001 }); f.boite(plus(F(.120), 0, .030, 0), [.050, .008, .012], 6, { r: .003 }); O('fusil'); f.L.os = os;
  return f.L; } };

/** ancien : les formes des sprites (cracheur, béhémoth), sur lesquelles on ajoute. */
export function unites(ancien, forme) {
  const suite = (L, g) => { const f = forme(); f.L.push(...L); return g(f).L; };
  return { gru: { gl: gru.gl, f: (e) => gru.f(e, forme) }, ail: { gl: ail.gl, f: (e) => ail.f(e, forme) }, inf: { gl: inf.gl, f: (e) => inf.f(e, forme) },
    cra: { gl: ancien.cra.gl, f: (e) => suite(ancien.cra.f(e), (f) => plusCra(f, e)) }, beh: { gl: ancien.beh.gl, f: (e) => suite(ancien.beh.f(e).filter((x) => !(x[2][0] === 0 && x[2][1] === 2 && Math.max(x[0][3], x[1][3]) > .045 && Math.min(x[0][0], x[1][0]) > .70 && Math.abs(x[0][2]) > .1)), (f) => plusBeh(f, e)) } };
}
