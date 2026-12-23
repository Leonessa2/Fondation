// D1486 : les infrastructures de l'État dans le replay. Chacune se lit à sa fonction : la mine descend et remonte le minerai, la
// raffinerie distille, l'usine presse des obus et les stocke à l'écart, les résidences s'empilent autour d'une place, l'arsenal
// abrite des blindés, le fort est bas et tout en canons. Repère : l'assaillant arrive de -x ; rayon des ouvrages : 1,35 environ.
import { Atelier, T, cycle, hasard, ngone, sur } from './cinema-atelier.js';
import { arceau, ecu, fleche, fleuron, lys, ogive, pinacle } from './cinema-gothique.js';
import { tuyau, boule, treillis, galerie, cuve, enceinte, portail, voute, bloc, conteneurs, gare, parvis } from './cinema-pieces.js';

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
  sheds(.02, .52, 0, 4); sheds(.02, -.66, 0, 4);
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
    m.dalle(ngone(6, W * .62), n * e + .05, n * e + .085, 5, { b: .004, mh: 6 }); m.dalle(ngone(8, W * .60, .3927), n * e + .08, n * e + .155, 5, { k: .94, b: .003 }); cycle(8, (i, b) => { pinacle(m, [Math.cos(b + .3927) * W * .62, n * e + .075, Math.sin(b + .3927) * W * .62], W * .055, .125, { mat: 13, pointe: 6 }); m.dans({ a: -b }, () => m.boite([W * .545, n * e + .118, 0], [.003, .024, W * .10], 7, { b: 0 })); }); fleche(m, W * .56, .15 + n * .018, n * e + .152, { mat: 6, crochets: 5, lucarnes: 4, anneaux: [.34] });
  })); };
  // sept piles en fer à cheval, les plus hautes au fond : la place reste ouverte vers la porte
  [[2.45, .96, 5, .95], [1.75, .98, 7, 1.0], [.95, .98, 9, 1.05], [.0, .96, 12, 1.12], [-.95, .98, 10, 1.05], [-1.75, .98, 8, 1.0], [-2.45, .96, 5, .95]].forEach(([a, d, n, s], i) => pile(Math.cos(a) * d, Math.sin(a) * d, -a, n, s, 70 + i * 3)); pile(.52, .36, .4, 7, .86, 97); pile(.52, -.38, -.4, 6, .86, 99);
  // la place : une verrière basse à nervures, le jardin d'hiver et les commerces
  m.part(.3, () => { const c = [-.18, 0], R = .36; m.dalle(ngone(12, R * 1.10, .26).map(([x, z]) => [x + c[0], z]), 0, .055, 5, { k: .96, b: .008, c, mh: 11 }); m.dalle(ngone(12, R * 1.02, .26).map(([x, z]) => [x + c[0], z]), .055, .064, 7, { b: 0 }); m.peau(Array.from({ length: 6 }, (_, j) => { const k = (j / 5) * 1.45; return ngone(24, R * Math.cos(k), .13).map(([x, z]) => [x + c[0], .062 + Math.sin(k) * R * .62, z]); }), 8, { vif: .93 }); cycle(12, (i, a) => { for (let j = 0; j < 4; j++) { const p = (k) => [c[0] + Math.cos(a + .26) * R * 1.012 * Math.cos(k), .062 + Math.sin(k) * R * .63, Math.sin(a + .26) * R * 1.012 * Math.cos(k)]; m.cyl(p((j / 4) * 1.40), p(((j + 1) / 4) * 1.40), .0060, .0060, 6, 13, { bi: 0 }); } }); [.45, .95].forEach((k) => m.anneau([c[0], .062 + Math.sin(k) * R * .63, 0], R * 1.01 * Math.cos(k), .0045, .0045, 13, 13, 36)); m.dalle(ngone(12, .07, .26).map(([x, z]) => [x + c[0], z]), .28, .30, 6, { b: .004 }); m.boite([c[0], .305, 0], [.020, .006, .020], 7, { b: 0 }); });
  // les passerelles d'une pile à l'autre
  const pas = (a, b, d, y) => m.part(y, () => { const p = [Math.cos(a) * d, y, Math.sin(a) * d], q = [Math.cos(b) * d, y, Math.sin(b) * d]; galerie(m, p, q, .030, { appuis: 0 }); }, 1); pas(-.80, -.15, .96, .62); pas(.15, .80, .96, .52); pas(1.10, 1.60, .97, .40); pas(-1.60, -1.10, .97, .44);
  // le rez-de-chaussée : l'allée d'entrée, ses balises, la navette, quelques véhicules
  m.boite([-.86, .003, 0], [.42, .004, .11], 6, { b: 0 }); T.forEach((s) => { m.boite([-.86, .008, s * .118], [.42, .003, .004], 7, { b: 0 }); for (let i = 0; i < 5; i++) { m.cyl([-1.20 + i * .17, 0, s * .17], [-1.20 + i * .17, .075, s * .17], .006, .005, 8, 6); m.boite([-1.20 + i * .17, .080, s * .17], [.010, .005, .010], 7, { b: 0 }); } }); gare(m, -.80, .05, 0); gare(m, -1.02, -.05, Math.PI); for (let i = 0; i < 9; i++) { const a = 2.75 + i * .098 - .39; if (Math.abs(a - Math.PI) > .20) gare(m, Math.cos(a) * 1.12, Math.sin(a) * 1.12, -a + Math.PI / 2); } bloc(m, -.62, .60, .10, .09, .09, 61, { mat: 13 }); bloc(m, -.62, -.60, .10, .09, .09, 62, { mat: 13 });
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
    T.forEach((s) => m.dans({ p: [1.155, .175, s * .200], a: s * .863 }, () => [-.07, .07].forEach((u) => m.dans({ p: [u, .018, s * .0165], a: s > 0 ? 0 : Math.PI }, () => ecu(m, .040, 0, 6, 13)))));
    // l'embase de la casemate (casemate(), qui tourne et tire)
    m.dalle(ngone(16, .262, .196).map(([x, z]) => [x + .86, z]), .300, .312, 6, { b: .004 });
  }); });
  // les courtines, entre les pointes : une galerie de tir et, face à l'assaillant, la porte
  cycle(N, (i, a0) => m.dans({ a: -(a0 + Math.PI + L) }, () => { const av = i === 0 || i === N - 1;
    m.profil([[.60, -.12], [.895, -.12], [.80, .24], [.60, .30]], -.225, .225, 5, { b: .012 }); m.profil([[.60, .30], [.785, .245], [.765, .31], [.60, .34]], -.215, .215, 13, { b: .008 }); m.boite([.818, .175, 0], [.004, .006, .20], 7, { b: 0, i: .26 }); for (let k = -2; k < 3; k++) if (!av || k) m.boite([.845, .07, k * .085], [.030, .12, .012], 6, { b: .004, t: [.7, 0] });
    if (av) { m.profil([[.70, -.12], [.945, -.12], [.905, .20], [.70, .24]], -.118, .118, 6, { b: .010 }); m.boite([.938, .045, 0], [.006, .100, .070], 5, { b: .002, i: .12 }); for (let k = 0; k < 4; k++) m.boite([.945 - k * .006, -.03 + k * .048, 0], [.004, .003, .066], 6, { b: 0 }); T.forEach((s) => m.boite([.940, .045, s * .084], [.006, .100, .005], 7, { b: 0, i: .12 })); sur(m, [.944, -.055, 0], [1, .12, 0], () => arceau(m, [[.092, 0], ...ogive(.092, .115, 5).map(([x, y]) => [x, y + .150]), [-.092, 0]], .018, -.01, .014, 13)); sur(m, [.930, .150, 0], [1, .12, 0], () => lys(m, .048, .008, 7)); m.boite([1.06, -.02, 0], [.14, .022, .085], 11, { b: .008, t: [.3, .1] }); }
  }));
  // la citadelle : deux nappes plates, un anneau de guet, le dôme du bouclier
  m.dalle(ngone(10, .66, .314), -.05, .33, 11, { k: .96, b: .014 });
  m.part(.6, () => { m.dalle(ngone(10, .54, .314), .33, .44, 5, { k: .84, b: .016, mh: 11 }); cycle(10, (i, a) => m.dans({ a: -a - .314 * 2 }, () => { m.boite([.478, .392, 0], [.010, .020, .090], i % 2 ? 12 : 8, { b: 0, i: .75 }); })); cycle(10, (i, a) => m.dans({ a: -a - .314 }, () => m.profil([[.42, .33], [.575, .33], [.46, .452], [.42, .452]], -.018, .018, 13, { b: .006 }))); cycle(10, (i, a) => m.dans({ a: -a - .314 }, () => pinacle(m, [.500, .385, 0], .020, .185, { mat: 13, pointe: 6, lum: 1 }))); });
  m.part(.8, () => { m.dalle(ngone(10, .37, .314), .44, .545, 13, { k: .86, b: .014, mh: 5 }); m.dalle(ngone(10, .345, .314), .468, .476, 7, { b: 0 }); m.dalle(ngone(10, .300, .314), .545, .575, 6, { k: .96, b: .006 }); cycle(5, (i, a) => m.dans({ a: -a }, () => { m.boite([.325, .505, 0], [.030, .022, .075], 8, { b: .003, i: .3 }); m.boite([.325, .534, 0], [.040, .006, .085], 6, { b: .002, i: .3 }); })); });
  m.part(1.0, () => { // l'émetteur du bouclier : un dôme bas fendu de lumière
    m.peau(Array.from({ length: 7 }, (_, j) => { const k = (j / 6) * 1.45; return ngone(30, .235 * Math.cos(k), 0).map(([x, z]) => [x, .572 + Math.sin(k) * .155, z]); }), 5, { vif: .55 }); cycle(10, (i, a) => { for (let j = 0; j < 4; j++) { const p = (k) => [Math.cos(a) * .240 * Math.cos(k), .572 + Math.sin(k) * .160, Math.sin(a) * .240 * Math.cos(k)]; m.cyl(p((j / 4) * 1.35), p(((j + 1) / 4) * 1.35), .0085, .0085, 6, i % 2 ? 13 : 6, { bi: 0 }); } }); m.anneau([0, .640, 0], .216, .006, .006, 7, 7, 36); m.dalle(ngone(10, .060), .715, .745, 6, { b: .005 }); m.cyl([0, .74, 0], [0, .765, 0], .034, .030, 16, 7); fleuron(m, .762, .115, 13);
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

/* ------------------------------------------------------------------ le repaire du marché noir */
const mel = (a, b, t) => a + (b - a) * t;
/** Une voile tendue entre quatre mâts : bords échancrés, creux au milieu, un lé mince à deux faces. C : quatre coins [x, y, z] dans l'ordre. */
const voile = (m, C, creux, mat, { mats = 1, n = 16, e = .13 } = {}) => {
  const [A, B, D, E] = C, o = [0, 1, 2].map((k) => (A[k] + B[k] + D[k] + E[k]) / 4), R = [];
  for (let j = 0; j <= n; j++) { const v = j / n, L = []; for (let i = 0; i <= n; i++) { const u = i / n, p = [0, 1, 2].map((k) => (A[k] * (1 - u) + B[k] * u) * (1 - v) + (E[k] * (1 - u) + D[k] * u) * v), eu = 4 * u * (1 - u), ev = 4 * v * (1 - v), q = e * (eu * (1 - ev) + ev * (1 - eu)); L.push([p[0] + (o[0] - p[0]) * q, p[1] - creux * (eu * ev + .16 * Math.sin((u + v) * 17 + u * v * 9) * Math.pow(eu * ev, .5) + .12 * Math.sin((u - v) * 23) * Math.pow(eu * ev, .7)), p[2] + (o[2] - p[2]) * q]); } R.push([...L, ...L.slice().reverse().map(([x, y, z]) => [x, y - .005, z])]); }
  m.peau(R, mat, { vif: .35 });
  if (mats) C.forEach((c) => { const x = c[0] + (c[0] - o[0]) * .05, z = c[2] + (c[2] - o[2]) * .05; m.cyl([x, -.02, z], [c[0], c[1] + .012, c[2]], .0085, .0055, 8, 6); m.cyl([x, 0, z], [x, .012, z], .018, .014, 10, 6); });
};
/** Un éperon rocheux en croissant, en surplomb vers l'intérieur : des bancs de roche décalés, des failles, un sommet haché. */
const eperon = (m, a0, a1, R, H, g, larg = 1) => {
  const n = Math.round(38 * (a1 - a0)) + 8, q = hasard(g), J = 24, ph = g * 1.7, val = Array.from({ length: 400 }, () => q() - .5), v1 = (x) => { const i = Math.floor(x), f = x - i, s = f * f * (3 - 2 * f); return val[(i + 800) % 400] * (1 - s) + val[(i + 801) % 400] * s; };
  const no = (a, b) => v1(a * 4.2 + ph + Math.floor(b) * 7.3) * .9 + v1(a * 9.7 + b * 1.3 + 40) * .6 + v1(a * 21 - b * 2.1 + 90) * .34;
  const haut = []; const bancs = Array.from({ length: 7 }, (_, k) => (k % 2 ? .035 : -.028) + (q() - .5) * .04);
  m.peau(Array.from({ length: n + 1 }, (_, i) => {
    const u = i / n, a = a0 + (a1 - a0) * u, f = Math.pow(Math.sin(Math.PI * Math.min(.985, Math.max(.015, u))), .55), faille = Math.pow(Math.max(0, 1 - Math.abs(((a * 1.45 + ph) % 1 + 1) % 1 - .5) * 9), 1.2), h = H(u) * f * (1 + .26 * no(a, 0) - .26 * faille), w = larg * (.35 + .65 * f);
    const L = Array.from({ length: J }, (_, j) => { // du pied extérieur au pied intérieur, par le sommet
      const ext = j < J / 2, k = ext ? j / (J / 2 - 1) : (J - 1 - j) / (J / 2 - 1), y = k * h, b = Math.max(0, Math.min(6, Math.floor(k * 6.5 + .4 * no(a * .6, 3)))), d = ext ? mel(.35, .05, Math.pow(k, 1.5)) + bancs[b] * (1 - k * .5) : mel(-.06, -.17, Math.pow(k, 2.2)) * (k > .86 ? .7 : 1) - bancs[(b + 3) % 7] * .7, z = (.052 * no(a, b + (ext ? 0 : 11)) - .07 * faille * (ext ? 1 : .3)) * (.35 + .65 * f), ro = R + d * w + z;
      return [Math.cos(a) * ro, j === 0 || j === J - 1 ? -.14 : y + .018 * no(a * 1.6, j) * f, Math.sin(a) * ro]; }); haut.push([a, L[J / 2 - 1], L[J / 2]]); return L; }), 16, { vif: .88 });
  // où poser une tourelle : la crête, à l'angle voulu
  return (a) => { const [, p, q] = haut.reduce((x, y) => (Math.abs(y[0] - a) < Math.abs(x[0] - a) ? y : x)); return [(p[0] + q[0]) / 2, Math.min(p[1], q[1]) - .035, (p[2] + q[2]) / 2]; };
};
/** Une caisse de fret, nervurée, posée ou empilée. */
const caisse = (m, x, y, z, a, mat, l = .118) => m.dans({ p: [x, y, z], a }, () => { m.boite([0, .046, 0], [l, .044, .046], mat, { b: .005 }); for (let q = -3; q <= 3; q++) m.boite([(q * l) / 3.35, .046, 0], [.004, .0455, .0485], 6, { b: 0 }); T.forEach((s) => { m.boite([s * l, .046, 0], [.004, .046, .0475], 6, { b: .002 }); m.boite([0, .046 + s * .043, 0], [l * 1.01, .004, .048], 6, { b: .001 }); }); });
/** Un étal : un comptoir, ses marchandises, une lampe. */
const etal = (m, x, z, a, g) => { const r = hasard(g); m.dans({ p: [x, 0, z], a }, () => { m.boite([0, .026, 0], [.086, .026, .024], 6, { b: .004 }); m.boite([0, .055, 0], [.094, .004, .031], 13, { b: .002 }); m.boite([0, .028, .0252], [.076, .003, .001], 14, { b: 0 }); for (let i = 0; i < 6; i++) { const u = -.074 + i * .029, h = .007 + r() * .015, t = r(); m.boite([u, .059 + h, (r() - .5) * .020], [.009 + r() * .005, h, .009], t < .3 ? 7 : t < .5 ? 9 : t < .75 ? 13 : 6, { b: .002, a: r() }); } for (let i = 0; i < 3; i++) m.boite([-.07 + i * .064 + r() * .014, .021, -.062 - r() * .016], [.024, .021, .021], r() < .5 ? 9 : 13, { b: .004, a: r() - .5 }); T.forEach((s) => m.cyl([s * .088, .058, -.024], [s * .088, .125, -.020], .003, .003, 6, 6)); m.boite([0, .125, -.018], [.090, .003, .004], 14, { b: 0 }); }); };

/** Repaire : rien n'est construit, tout peut repartir. Un cargo de contrebande posé contre un éperon rocheux, soute ouverte sur le
 *  marché ; des voiles de camouflage par-dessus ; du fret empilé en guise de rempart ; un brouilleur pour ne pas être vu ; une aire
 *  pour le vaisseau des clients. */
export function repaire() {
  const m = new Atelier(), r = hasard(77);
  const crete = eperon(m, -2.45, .52, 1.12, (u) => .62 + .42 * Math.sin(Math.PI * Math.min(1, u * 1.15)), 4);
  eperon(m, .78, 1.22, 1.30, () => .26, 9, .55); eperon(m, -2.72, -2.44, 1.36, () => .24, 2, .5);
  [[-.86, .90, .10], [.98, .98, .085], [-1.30, -.55, .075], [.20, 1.33, .07], [-1.02, 1.02, .05]].forEach(([x, z, q], i) => { const F = hasard(50 + i); m.peau(Array.from({ length: 6 }, (_, j) => { const k = j / 5, w = q * (1.25 * Math.sqrt(Math.max(0, 1 - k * k)) + .03); return Array.from({ length: 11 }, (_, s) => { const a = (s / 11) * 6.283, f = .82 + .36 * F(); return [x + Math.cos(a) * w * f, -.05 + k * q * 1.25, z + Math.sin(a) * w * f]; }); }), 16, { vif: .75 }); });

  // le cargo : caisson trapu, cockpit bas, deux gros propulseurs de part et d'autre de la poupe
  m.part(.7, () => m.dans({ p: [.14, .02, -.40], a: -.13 }, () => {
    const S = [[-.90, .060, .036, .040, .262], [-.83, .112, .066, .066, .270], [-.66, .172, .108, .098, .288], [-.46, .218, .152, .126, .302], [-.12, .236, .172, .134, .306], [.32, .236, .172, .134, .306], [.54, .205, .156, .118, .312], [.70, .160, .118, .096, .320]], e = 3.6;
    m.coque(S, 5, { n: 32, e }); m.boite([.72, .322, 0], [.030, .085, .125], 6, { b: .010 });
    // la verrière, son capot, les tôles rapportées : aucune ne va avec l'autre
    m.plaque(S, e, -.815, -.660, .52, 2.62, 8, .006); m.plaque(S, e, -.650, -.600, .20, 2.94, 6, .012); m.boite([-.735, .372, 0], [.075, .003, .004], 14, { b: 0, i: .38 });
    [[-.58, -.30, .62, 1.50, 13], [-.28, .06, .72, 2.42, 5], [.10, .46, .66, 1.30, 9], [.10, .30, 1.85, 2.50, 13], [-.56, -.34, 1.75, 2.55, 5], [.34, .50, 1.85, 2.50, 6]].forEach(([a, b, c, d, q]) => m.plaque(S, e, a, b, c, d, q, .011));
    T.forEach((s) => { [[-.56, -.30, -.42, .34, 13], [.24, .52, -.40, .36, s > 0 ? 9 : 13]].forEach(([a, b, c, d, q]) => m.plaque(S, e, a, b, c, d, q, .012, s)); m.boite([-.10, .205, s * .222], [.50, .012, .016], 6, { b: .003 }); m.boite([-.55, .300, s * .206], [.040, .005, .004], 7, { b: 0, a: s * .10 }); });
    m.boite([.02, .490, 0], [.42, .018, .050], 6, { b: .006, t: [.04, .3] }); m.pieces([.05, .505, 0], [.36, 0, 0], [0, 0, .035], [0, 1, 0], 12, 70, 6, .022, .035);
    m.cyl([-.30, .470, .08], [-.30, .520, .08], .038, .030, 16, 13); m.cyl([-.30, .520, .08], [-.30, .528, .08], .022, .022, 16, 6);
    // les propulseurs sur leurs moignons d'aile, tuyères éteintes ; les dérives repliées
    T.forEach((s) => { m.boite([.42, .320, s * .265], [.15, .026, .085], 6, { b: .010 }); const N = [[.10, .062, .062], [.16, .092, .092], [.30, .104, .104], [.52, .100, .100], [.68, .080, .080]].map(([x, w, h]) => [x, w, h, h, .325, 0]); m.dans({ p: [0, 0, s * .390] }, () => { m.coque(N, 5, { n: 24, e: 2.6 }); m.cyl([.094, .325, 0], [.112, .325, 0], .050, .056, 20, 6); m.cyl([.090, .325, 0], [.096, .325, 0], .018, .030, 14, 13); m.cyl([.67, .325, 0], [.755, .325, 0], .082, .064, 24, 6, { bi: .05 }); m.cyl([.752, .325, 0], [.757, .325, 0], .050, .050, 20, 11, { bi: 0 }); [.20, .44, .60].forEach((x) => m.cyl([x, .325, 0], [x + .016, .325, 0], x > .5 ? .098 : .108, x > .5 ? .095 : .108, 24, 6, { bi: .1 })); m.plaque(N, 2.6, .24, .43, .5, 2.6, s > 0 ? 13 : 9, .009); m.profil([[.34, .41], [.66, .40], [.80, .70], [.68, .72]], -.011, .011, 5, { b: .006 }); m.boite([.745, .715, 0], [.060, .007, .015], 6, { b: .003 }); }); });
    // le train d'atterrissage
    [[-.62, .13], [.02, .20], [.50, .17]].forEach(([x, z]) => T.forEach((s) => { m.cyl([x, .20, s * z * .75], [x + .02, .035, s * z * 1.12], .017, .013, 10, 6); m.cyl([x + .05, .19, s * z * .7], [x + .02, .075, s * z * 1.06], .008, .008, 8, 13); m.boite([x + .02, .008, s * z * 1.13], [.046, .012, .028], 6, { b: .004, t: [.25, .2] }); }));
    // la soute ouverte sur le marché : un cadre, une cale éclairée, des caisses à contre-jour, le panneau rabattu en rampe
    m.boite([-.06, .312, .232], [.178, .124, .022], 6, { b: .008 }); m.boite([-.06, .312, .2535], [.152, .100, .002], 14, { b: 0 }); [[-.165, .245, .026, .033], [-.10, .236, .030, .024], [.055, .250, .034, .038], [.050, .315, .024, .026], [-.155, .300, .018, .021]].forEach(([x, y, w, h], i) => m.boite([x, y, .262], [w, h, .010], [5, 6, 5, 9, 6][i], { b: .003 })); T.forEach((s) => m.boite([-.06 + s * .162, .312, .262], [.010, .118, .014], 13, { b: .003 })); m.boite([-.06, .428, .264], [.172, .010, .016], 13, { b: .003 }); m.boite([-.06, .418, .276], [.140, .003, .003], 7, { b: 0 });
    m.dans({ p: [-.06, .200, .258], a: -Math.PI / 2, i: -.62 }, () => { m.boite([.165, -.008, 0], [.170, .008, .150], 5, { b: .004 }); for (let i = 0; i < 7; i++) m.boite([.040 + i * .044, .003, 0], [.004, .003, .130], 6, { b: 0 }); T.forEach((s) => m.boite([.165, .004, s * .142], [.160, .004, .004], 14, { b: 0 })); });
  }));

  // les voiles : une grande, couleur de terrain, du rocher à la poupe ; trois plus basses au-dessus du marché
  voile(m, [[.16, .80, -.98], [1.00, .78, -.58], [.98, .60, .16], [.22, .64, -.02]], .085, 18, { mats: 0, n: 22 }); [[.98, .60, .16], [.22, .64, -.02]].forEach(([x, y, z]) => m.cyl([x + .03, 0, z + .05], [x, y + .02, z], .013, .008, 10, 6)); [[.16, .80, -.98], [1.00, .78, -.58]].forEach(([x, y, z]) => m.cyl([x, y - .22, z - .02], [x, y + .02, z], .013, .008, 10, 6));
  voile(m, [[-.78, .25, .10], [-.30, .29, .14], [-.34, .22, .56], [-.80, .19, .50]], .040, 19); voile(m, [[-.22, .27, .30], [.24, .31, .28], [.27, .22, .74], [-.20, .20, .72]], .045, 18); voile(m, [[.36, .25, .26], [.74, .28, .22], [.76, .20, .60], [.38, .21, .66]], .035, 19);
  [[-.66, .20, 0], [-.46, .22, 0], [-.68, .42, Math.PI], [-.44, .44, Math.PI], [-.10, .42, .1], [.12, .41, -.1], [-.09, .62, Math.PI], [.14, .63, 3.0], [.47, .32, .2], [.63, .31, 0], [.50, .53, 3.3], [.66, .50, 3.1]].forEach(([x, z, a], i) => etal(m, x, z, a, 200 + i));

  // le rempart de fret, sa porte, les tôles dressées dans les trous
  const teintes = [5, 6, 9, 5, 13, 5, 6, 9]; for (let i = 0; i < 19; i++) { const a = .62 + i * .212; if (Math.abs(a - Math.PI) < .19) continue; const R = 1.235 + .025 * Math.sin(i * 2.3), x = Math.cos(a) * R, z = Math.sin(a) * R, la = -a + Math.PI / 2 + (r() - .5) * .16, nv = [1, 2, 1, 2, 2, 1, 2, 1, 1, 2, 1, 2, 2, 1, 1, 2, 1, 2, 1][i]; for (let k = 0; k < nv; k++) caisse(m, x + (r() - .5) * .02 * k, k * .092, z + (r() - .5) * .02 * k, la + (r() - .5) * .10 * k, teintes[(i * 3 + k * 5) % 8]); if (i % 3 === 1) m.dans({ p: [Math.cos(a + .106) * (R + .035), 0, Math.sin(a + .106) * (R + .035)], a: -a - .106 }, () => { m.boite([0, .075, 0], [.007, .095, .058], 5, { b: .003, i: .16 }); m.boite([.012, .075, 0], [.004, .006, .056], 6, { b: 0, i: .16 }); }); }
  m.dans({ a: Math.PI }, () => { T.forEach((s) => { for (let k = 0; k < 2; k++) m.dans({ p: [1.225, 0, s * (.215 + k * .10)] }, () => { m.boite([0, .125, 0], [.046, .125, .046], k ? 5 : s > 0 ? 9 : 6, { b: .005 }); [.02, .085, .165, .23].forEach((y) => m.boite([0, y, 0], [.0485, .005, .0485], 6, { b: 0 })); }); m.boite([1.225, .262, s * .265], [.050, .010, .100], 6, { b: .004 }); m.cyl([1.225, .27, s * .215], [1.225, .315, s * .215], .010, .008, 8, 6); m.cyl([1.225, .315, s * .215], [1.225, .335, s * .215], .014, .014, 12, 14); m.boite([1.272, .135, s * .175], [.003, .085, .003], 14, { b: 0 }); }); m.boite([1.225, .300, 0], [.030, .012, .185], 6, { b: .005 }); m.boite([1.240, .11, -.105], [.008, .11, .062], 13, { b: .004 }); [.05, .11, .17].forEach((y) => m.boite([1.250, y, -.105], [.004, .005, .060], 6, { b: 0 })); });

  // le brouilleur : une embase, un mât, trois couronnes froides ; c'est lui qui rend le camp invisible
  m.part(.9, () => m.dans({ p: [-.74, 0, -.42] }, () => { m.dalle(ngone(6, .115), 0, .07, 5, { k: .82, b: .008, mh: 6 }); cycle(3, (i, a) => m.dans({ a: -a }, () => m.profil([[.05, 0], [.175, 0], [.03, .28], [.01, .28]], -.008, .008, 6, { b: .003 }))); m.cyl([0, .06, 0], [0, .92, 0], .021, .013, 12, 13); [[.44, .105], [.60, .085], [.76, .064]].forEach(([y, q]) => { m.anneau([0, y, 0], q, .010, .012, 6, 7, 30); cycle(3, (i, a) => m.boite([Math.cos(a) * q * .5, y, Math.sin(a) * q * .5], [q * .5, .004, .006], 6, { b: 0, a: -a })); m.cyl([0, y - .02, 0], [0, y + .02, 0], .028, .028, 12, 5); }); m.cyl([0, .92, 0], [0, .96, 0], .018, .004, 10, 7); T.forEach((s) => m.boite([.15, .035, s * .10], [.045, .035, .030], 13, { b: .005, a: s * .3 })); }));
  // l'aire des clients et sa navette
  m.dans({ p: [.86, 0, .60], a: .5 }, () => { m.dalle(ngone(10, .200), -.02, .014, 6, { k: .96, b: .004, mh: 11 }); m.anneau([0, .016, 0], .165, .004, .003, 7, 7, 30); m.dans({ p: [0, .030, 0], a: .9 }, () => { const S = [[-.155, .010, .008, .008, .05], [-.11, .030, .022, .016, .052], [-.02, .042, .032, .022, .055], [.08, .036, .028, .020, .056], [.13, .024, .018, .014, .057]]; m.coque(S, 13, { n: 20, e: 2.6 }); m.plaque(S, 2.6, -.105, -.045, .6, 2.54, 8, .003); T.forEach((s) => { m.profil([[-.02, .050], [.12, .050], [.15, .056], [.05, .058]], s * .036, s * .125, 5, { b: .003 }); m.cyl([.06, .056, s * .105], [.155, .056, s * .105], .014, .011, 12, 6); m.cyl([-.05, .04, s * .022], [-.05, -.012, s * .034], .004, .004, 6, 6); m.cyl([.07, .04, s * .022], [.07, -.012, s * .034], .004, .004, 6, 6); }); }); });
  // l'énergie de contrebande : des cellules en râtelier ; le groupe électrogène ; le guet
  m.dans({ p: [-.46, 0, -.02], a: .1 }, () => { m.boite([0, .010, 0], [.110, .010, .036], 6, { b: .003 }); for (let i = 0; i < 6; i++) { m.cyl([-.088 + i * .035, .018, 0], [-.088 + i * .035, .082, 0], .012, .012, 12, 7); [.022, .078].forEach((y) => m.cyl([-.088 + i * .035, y, 0], [-.088 + i * .035, y + .010, 0], .0145, .0145, 12, 6)); } });
  m.dans({ p: [.96, 0, .22], a: 1.2 }, () => { m.boite([0, .050, 0], [.095, .050, .050], 5, { b: .008, mh: 6 }); m.boite([-.02, .055, .051], [.050, .030, .002], 6, { b: 0 }); m.cyl([.06, .09, 0], [.06, .19, 0], .012, .010, 10, 6); m.cyl([-.05, .035, .085], [.06, .035, .085], .032, .032, 16, 9); });
  m.part(.6, () => { const x = -.98, z = .56; treillis(m, [x, 0, z], [x, .46, z], .050, .036, 6, .006); m.dalle(ngone(6, .080), .455, .475, 6, { b: .003 }); cycle(6, (i, a) => m.boite([x + Math.cos(a) * .072, .505, z + Math.sin(a) * .072], [.003, .028, .040], 5, { b: 0, a: -a })); }, .6);
  conteneurs(m, .06, .92, -.05, 3, 2, 91); conteneurs(m, -.62, .72, .4, 2, 2, 92); gare(m, -.92, .10, .2); gare(m, -.98, -.10, -.1); gare(m, .46, .88, 2.6); gare(m, -.28, .90, 1.2);
  return { ...m.fini(), h: 1.05, fumees: [[.96, .20, .27, .05]], canons: [[-1.225, .27, .265, .16], [-1.225, .27, -.265, .16], [-.50, .185, 1.12, .16], [.44, .185, 1.15, .15], [...crete(-2.12), .16], [...crete(-.92), .16]] };
}
