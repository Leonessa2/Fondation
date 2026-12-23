// D1488, refait en D1703 puis D1708 : le Marine du replay, monté en pièces dures sur le squelette de m3/inf.bin (outils/modeles3d/modeles3d.mjs inf).
// Une armure de combat motorisée : casque rond à grande visière dorée, col blindé, épaulières énormes, vérins aux jambes, générateur au dos, fusil à tambour.
// Repère : x devant, y haut, z côté ; taille 1. Une pièce appartient à un seul os. Matières : voir cinema-atelier.js.
import { Atelier, T, add, sub, nrm, cross, dot, sig, bombe, sur } from './cinema-atelier.js';
import { lys, plaque } from './cinema-blindage.js';

export const OS_MARINE = ['bassin', 'ventre', 'torse', 'tete', 'cuisseD', 'tibiaD', 'piedD', 'brasD', 'avantD', 'cuisseG', 'tibiaG', 'piedG', 'brasG', 'avantG', 'fusil'];
const ARM = 5, FER = 6, LUM = 7, CAMP = 9, LIS = 13, FEU = 14, BRO = 15, DAN = 22, GRI = 23, VIS = 24;
/** Une pièce galbée le long de a-b. S : [t, demi-épaisseur avant, arrière, côté, décalage avant] ; ref : ce qui est « devant » ; e : 2 rond, 4 carré. */
const gaine = (m, a, b, S, mat, { n = 14, e = 2.8, ref = [1, 0, 0], ...o } = {}) => {
  const d = sub(b, a), u = nrm(d), f = nrm(sub(ref, u.map((v) => v * dot(ref, u)))), s = cross(u, f);
  return m.peau(S.map(([t, av, ar, c, dv = 0]) => { const o2 = add(add(a, d, t), f, dv); return Array.from({ length: n }, (_, i) => { const w = ((i + .5) / n) * Math.PI * 2, x = sig(Math.cos(w), e), z = sig(Math.sin(w), e); return add(add(o2, f, x * (x > 0 ? av : ar)), s, z * c); }); }), mat, { vif: .70, ...o });
};
/** Une armure : fin = 1 de près, 0 pour les Marines lointains. */
function corps(fin) {
  const m = new Atelier(), O = (n) => { m.os = OS_MARINE.indexOf(n); }, N = fin ? 18 : 8, C = fin ? 14 : 6, b = (v) => (fin ? v : 0);
  T.forEach((s) => {
    const c = s > 0 ? 'G' : 'D', H = [0, .50, s * .084], G = [.065, .285, s * .108], P = [-.015, .085, s * .114];
    // la cuisse
    O('cuisse' + c); gaine(m, H, G, [[-.05, .060, .062, .058], [1, .050, .052, .050]], FER, { n: N });
    gaine(m, H, G, [[.06, .060, .062, .062, .004], [.22, .077, .078, .076, .004], [.62, .078, .074, .076, .006], [.80, .062, .060, .062, .006], [.84, .050, .050, .050, .006]], ARM, { n: N, e: 2.7 });
    // la jambière : elle s'évase vers la botte, un jonc clair la termine
    O('tibia' + c); gaine(m, G, P, [[-.08, .044, .046, .046], [.3, .046, .050, .046]], FER, { n: N });
    gaine(m, G, P, [[.06, .046, .046, .050, .006], [.12, .058, .056, .062, .006], [.42, .066, .074, .074, .002], [.74, .076, .080, .084, 0], [.95, .083, .083, .090, 0]], ARM, { n: N, e: 2.9 });
    gaine(m, G, P, [[.90, .078, .078, .086], [.915, .090, .089, .097], [1.03, .093, .091, .100], [1.045, .080, .080, .088]], LIS, { n: N, e: 2.9, vif: .5 });
    // la genouillère
    bombe(m, [.084, .292, s * .108], [1, .30, 0], [[-.02, .058, .066], [.010, .060, .068], [.016, .054, .062]], LIS, { n: fin ? 16 : 8, x0: [0, 0, 1], e: 2.8, vif: .5 }); bombe(m, [.084, .292, s * .108], [1, .30, 0], [[.008, .052, .060], [.030, .044, .050], [.043, .024, .028], [.046, .006, .008]], ARM, { n: fin ? 16 : 8, x0: [0, 0, 1], e: 2.8 });
    if (fin) { [0, 1, 2].forEach((i) => m.boite([-.066 - i * .010, .226 - i * .030, s * .110], [.013, .006, .034], FER, { b: .002, i: -.38 })); sur(m, [.132, .306, s * .108], [1, .30, 0], () => m.boite([0, 0, 0], [.024, .005, .003], FEU, { b: 0 }));
      // le vérin de la jambe, entre la cuisse et la botte
      m.cyl([-.062, .250, s * .150], [-.080, .150, s * .160], .013, .013, 8, LIS, { bi: .1 }); m.cyl([-.080, .150, s * .160], [-.090, .118, s * .164], .008, .008, 8, FER, { bi: 0 }); }
    // la botte
    O('pied' + c); m.profil([[-.100, 0], [.118, 0], [.136, .016], [.134, .034], [-.102, .034]], s * .118 - .076, s * .118 + .076, FER, { b: b(.005) });
    m.profil([[-.097, .026], [.126, .026], [.133, .050], [.112, .086], [.056, .118], [-.084, .118], [-.099, .090]], s * .118 - .071, s * .118 + .071, ARM, { b: b(.016) });
    if (fin) { m.profil([[.080, .030], [.137, .030], [.139, .054], [.117, .088], [.080, .102]], s * .118 - .056, s * .118 + .056, LIS, { b: .010 }); m.boite([-.104, .064, s * .118], [.008, .024, .036], FER, { b: .004 }); m.boite([.010, .106, s * .118], [.040, .016, .074], FER, { b: .004 }); }
    // l'épaulière : une coque ronde plus large que la tête, tournée vers le dehors et le haut, bordée d'un jonc épais
    O('torse'); const ep = [-.008, .802, s * .218], u = nrm([0, .52, s * .86]), n = fin ? 36 : 12;
    bombe(m, ep, u, [[-.034, .118, .116], [-.028, .138, .136], [.024, .150, .148], [.040, .146, .144], [.041, .130, .128]], (i, j) => (j < 1 ? FER : LIS), { n, vif: .55, mb: FER });
    bombe(m, ep, u, [[.034, .136, .134], [.074, .130, .128], [.110, .108, .106], [.134, .076, .074], [.146, .040, .038], [.148, .008, .008]], ARM, { n, bouts: [0, 1] });
    if (fin) { [-1, 1].forEach((q) => { const d = nrm([q * .62, .62, s * .62]); sur(m, add(ep, d, .141), d, () => plaque(m, .030, .040, .012, ARM, { cadre: 1, boulons: 0 })); }); sur(m, add(ep, nrm([0, .34, s * .94]), .141), [0, .40, s * .92], () => { if (s > 0) lys(m, .058, .004, BRO, 1); else { [-1, 1].forEach((q) => m.boite([q * .017, .012, .004], [.020, .008, .005], CAMP, { b: .002, i: -q * .55 })); [-1, 1].forEach((q) => m.boite([q * .017, -.012, .004], [.020, .008, .005], CAMP, { b: .002, i: -q * .55 })); } });
      const x = [1, 0, 0], v = cross(u, x); for (let i = 0; i < 12; i++) { const w = (i / 12 + 1 / 24) * Math.PI * 2, r = add(add(add(ep, u, .004), x, sig(Math.cos(w), 2.15) * .145), v, sig(Math.sin(w), 2.15) * .143), d = nrm(add(x.map((q) => q * Math.cos(w)), v, Math.sin(w))); m.cyl(r, add(r, d, .009), .0065, .0045, 6, FER, { bi: 0 }); } }
    // la hanche : une plaque pendue à la ceinture, les étuis
    O('bassin'); bombe(m, [-.004, .458, s * .142], [.10, .10, s], [[-.010, .062, .066], [.012, .064, .068], [.018, .056, .060]], LIS, { n: fin ? 14 : 8, e: 3.4, vif: .5 }); bombe(m, [-.004, .458, s * .142], [.10, .10, s], [[.008, .054, .058], [.024, .046, .050], [.028, .020, .024]], ARM, { n: fin ? 14 : 8, e: 3.4 });
    if (fin) { m.boite([.088, .524, s * .076], [.022, .028, .024], FER, { b: .006, a: -s * .35 }); m.boite([.111, .528, s * .084], [.003, .010, .014], LIS, { b: .002, a: -s * .35 }); m.boite([-.080, .520, s * .060], [.022, .032, .032], FER, { b: .006 }); }
    // le bras, le coude et le gantelet
    const E = [-.005, .775, s * .215], K = s > 0 ? [.150, .600, .205] : [.045, .600, -.232], M = s > 0 ? [.395, .665, -.005] : [.215, .640, -.075];
    O('bras' + c); gaine(m, E, K, [[-.05, .050, .050, .050], [1, .042, .042, .042]], FER, { n: N }); gaine(m, E, K, [[.30, .056, .056, .056], [.40, .068, .068, .070], [.76, .064, .064, .066], [.86, .046, .046, .048]], ARM, { n: N, e: 2.8 });
    O('avant' + c); m.cyl(add(K, [0, 0, .052]), add(K, [0, 0, -.052]), .042, .042, C, FER, { bi: .2 }); gaine(m, K, M, [[-.02, .040, .040, .040], [1, .032, .032, .032]], FER, { n: N, ref: [0, 1, 0] });
    gaine(m, K, M, [[.06, .046, .044, .048], [.14, .070, .064, .070], [.56, .072, .066, .072], [.70, .062, .058, .064]], ARM, { n: N, e: 2.8, ref: [0, 1, 0] }); gaine(m, K, M, [[.655, .058, .056, .060], [.665, .074, .068, .076], [.735, .072, .066, .074], [.745, .050, .050, .052]], LIS, { n: N, e: 2.8, ref: [0, 1, 0], vif: .5 });
    m.boite(M, [.044, .040, .036], FER, { b: b(.012) }); if (fin) { const q = nrm(sub(M, K)); sur(m, add(add(M, [0, .034, 0]), q, -.006), [q[0] * .2, 1, q[2] * .2], () => m.boite([0, 0, 0], [.032, .036, .010], ARM, { b: .006 })); }
  });
  // le bassin, la ceinture, le tablier de toile et le ventre annelé
  O('bassin'); gaine(m, [0, .440, 0], [0, .560, 0], [[0, .046, .050, .060], [.35, .076, .076, .108], [1, .078, .076, .108]], FER, { n: N, e: 3 }); gaine(m, [0, .500, 0], [0, .545, 0], [[0, .080, .080, .112], [.12, .092, .090, .122], [.88, .092, .090, .122], [1, .080, .080, .112]], LIS, { n: N, e: 3, vif: .5 });
  sur(m, [.092, .523, 0], [1, 0, 0], () => { m.cyl([0, 0, -.01], [0, 0, .018], .038, .034, fin ? 8 : 6, BRO, { bi: .15 }); if (fin) m.boite([0, 0, .019], [.014, .006, .002], FEU, { b: 0 }); });
  T.forEach((d) => { m.profil([[d * .060, .400], [d * .100, .400], [d * .112, .512], [d * .076, .520]].sort(() => 0), -.036, .036, ARM, { b: b(.008) }); if (fin) m.boite([d * .110, .458, 0], [.004, .026, .018], LIS, { b: .003, i: d * -.10 }); });
  O('ventre'); gaine(m, [.004, .535, 0], [.006, .668, 0], [[0, .082, .076, .108], [1, .100, .088, .132]], FER, { n: N, e: 2.6 }); if (fin) [0, 1, 2].forEach((i) => gaine(m, [.006, .556 + i * .030, 0], [.006, .580 + i * .030, 0], [[0, .086, .06, .104], [.25, .102, .08, .122], [.75, .104, .08, .124], [1, .088, .06, .106]], FER, { n: N, e: 2.8 }));
  // le buste : une cuirasse bombée, son jonc au bas, l'insigne en relief
  O('torse'); gaine(m, [0, .630, 0], [0, .870, 0], [[0, .094, .086, .118], [.10, .118, .100, .146], [.45, .146, .112, .174], [.72, .142, .110, .176], [.92, .108, .096, .150], [1, .080, .080, .112]], ARM, { n: fin ? 26 : 12, e: 2.6 }); gaine(m, [0, .626, 0], [0, .660, 0], [[0, .100, .090, .122], [.15, .119, .100, .143], [.85, .127, .104, .152], [1, .112, .098, .138]], LIS, { n: fin ? 26 : 12, e: 2.6, vif: .5 });
  T.forEach((s) => { sur(m, [.128, .770, s * .078], [1, .02, s * .42], () => { plaque(m, .058, .062, .022, ARM, { c: .020, boulons: 0, cadre: fin, b: fin ? .008 : 0 }); if (fin) { m.boite([0, -.036, .0225], [.034, .010, .003], GRI, { b: 0 }); m.boite([s * .018, .036, .023], [.018, .006, .003], LIS, { b: .001 }); } }); if (fin) m.boite([.112, .672, s * .062], [.014, .014, .034], FER, { b: .004, a: -s * .30 }); });
  sur(m, [.142, .778, 0], [1, .02, 0], () => { m.boite([0, -.020, 0], [.020, .086, .020], FER, { b: b(.005) }); if (fin) { plaque(m, .036, .040, .026, LIS, { c: .014, boulons: 0, cadre: 0, b: .005 }); lys(m, .036, .026, BRO, 1); [-.066, -.082].forEach((y) => m.boite([0, y, .021], [.010, .0045, .002], FEU, { b: 0 })); } else m.boite([0, 0, .024], [.020, .024, .002], BRO, { b: 0 }); });
  // le col : plus haut derrière que devant, le casque y est enfoncé
  { const n = fin ? 26 : 10, an = (y, av, ar, l, p = .30) => Array.from({ length: n }, (_, i) => { const w = ((i + .5) / n) * Math.PI * 2, x = sig(Math.cos(w), 2.5), z = sig(Math.sin(w), 2.5), X = x * (x > 0 ? av : ar) - .010; return [X, y - X * p, z * l]; }); m.peau([an(.826, .112, .104, .132), an(.866, .118, .108, .128), an(.870, .124, .114, .134), an(.892, .123, .113, .132), an(.896, .112, .102, .120), an(.850, .088, .086, .094)], (i, j) => (j === 0 ? ARM : j < 4 ? LIS : FER), { vif: .6, bouts: [0, 1], mb: FER }); }
  // le dos : le générateur, ses deux évents et sa fente
  m.boite([-.156, .770, 0], [.056, .108, .094], ARM, { b: b(.016), t: [.10, .10] }); m.boite([-.150, .880, 0], [.046, .036, .070], FER, { b: b(.010), t: [.2, .2] }); if (fin) { m.boite([-.208, .775, 0], [.008, .074, .040], FER, { b: .005 }); [0, 1, 2, 3].forEach((i) => m.boite([-.2165, .820 - i * .030, 0], [.002, .006, .028], i === 0 ? LUM : FEU, { b: 0 })); } else m.boite([-.211, .770, 0], [.004, .050, .028], FEU, { b: 0 });
  T.forEach((s) => { const a = [-.158, .858, s * .058], z = [-.176, .912, s * .150], d = nrm(sub(z, a)); m.cyl(a, z, .046, .056, fin ? 14 : 6, ARM, { bi: .10 }); m.cyl(add(a, d, .030), add(a, d, .048), .056, .056, fin ? 14 : 6, FER, { bi: .1 }); m.cyl(add(a, d, .080), add(a, d, .100), .063, .063, fin ? 14 : 6, LIS, { bi: .12, mc: FER }); m.cyl(add(a, d, .099), add(a, d, .103), .036, .036, fin ? 12 : 6, FEU, { bi: 0 }); if (fin) { sur(m, add(a, d, .104), d, () => [-.020, 0, .020].forEach((y) => m.boite([0, y, 0], [.040, .0045, .003], FER, { b: 0 }))); m.cyl([-.170, .700, s * .066], [-.182, .640, s * .072], .026, .034, C, FER, { bi: .05 }); m.cyl([-.1815, .643, s * .0718], [-.1825, .637, s * .0722], .026, .026, C, FEU, { bi: 0 }); } });
  m.cyl([-.150, .900, -.052], [-.186, 1.110, -.058], .005, .002, 5, FER, { bi: 0 });
  // le casque : une coque ronde enfoncée dans le col, la grande visière dorée, l'arcade, le menton et ses tuyaux d'air
  O('tete'); gaine(m, [.002, .858, 0], [.002, 1.024, 0], [[0, .066, .070, .068], [.22, .082, .086, .083], [.55, .085, .090, .086], [.78, .070, .078, .072], [.93, .042, .050, .044], [1, .010, .014, .012]], ARM, { n: fin ? 26 : 10, e: 2.3 });
  const vis = [.030, .942, 0], dv = [1, .06, 0], x0 = [0, 0, 1], nv = fin ? 26 : 10; bombe(m, vis, dv, [[.006, .080, .056], [.030, .080, .056], [.046, .075, .052], [.048, .066, .044]], FER, { n: nv, x0, e: 2.5, vif: .5 }); bombe(m, vis, dv, [[.040, .068, .046], [.058, .060, .040], [.070, .042, .027], [.076, .020, .012], [.077, .004, .003]], VIS, { n: nv, x0, e: 2.5, vif: .1, bouts: [0, 1] });
  m.profil([[-.010, 1.008], [.052, 1.000], [.104, .982], [.108, .990], [.060, 1.018], [-.020, 1.030]], -.046, .046, ARM, { b: b(.006) }); m.profil([[.040, .860], [.086, .860], [.108, .874], [.108, .896], [.078, .906], [.040, .906]], -.040, .040, LIS, { b: b(.008) });
  if (fin) { [-.022, -.007, .008, .023].forEach((z) => m.boite([.1085, .885, z], [.002, .008, .0045], FER, { b: 0 })); T.forEach((s) => { m.cyl([-.004, .938, s * .074], [-.004, .938, s * .104], .034, .028, C, LIS, { bi: .15, mc: FER }); m.boite([.028, .966, s * .096], [.022, .012, .010], FER, { b: .003 }); m.boite([.0505, .966, s * .096], [.002, .008, .007], LUM, { b: 0 }); m.cyl([.092, .878, s * .038], [.104, .840, s * .062], .0115, .0115, 8, FER, { bi: 0 }); m.cyl([.104, .840, s * .062], [.112, .800, s * .100], .0115, .0115, 8, FER, { bi: 0 }); }); m.profil([[-.080, .990], [-.030, 1.022], [.040, 1.012], [.066, 1.008], [.040, 1.026], [-.030, 1.040], [-.088, 1.004]], -.010, .010, CAMP, { b: .003 }); }
  // l'arme : un fusil lourd à gros calibre, chargeur courbe, frein de bouche et lame
  O('fusil'); const y = .690, z = -.030, F = (L, e, mat, q) => m.profil(L.map(([a, h]) => [a, y + h]), z - e, z + e, mat, { b: b(q) });
  F([[.128, -.042], [.470, -.042], [.492, -.020], [.492, .030], [.456, .054], [.165, .054], [.128, .030]], .030, FER, .007); F([[.150, -.020], [.430, -.020], [.462, .002], [.462, .026], [.440, .041], [.180, .041], [.150, .024]], .037, ARM, .006); F([[.040, -.036], [.135, -.036], [.135, .024], [.052, .014]], .022, FER, .007);
  m.cyl([.322, y - .082, z - .036], [.322, y - .082, z + .036], .056, .056, fin ? 14 : 7, FER, { bi: .14 }); m.cyl([.322, y - .082, z - .040], [.322, y - .082, z + .040], .030, .030, fin ? 10 : 6, LIS, { bi: .1 }); F([[.262, -.030], [.384, -.030], [.376, -.066], [.270, -.066]], .030, ARM, .005); F([[.196, -.040], [.240, -.040], [.222, -.112], [.182, -.104]], .018, FER, .005);
  m.cyl([.485, y + .006, z], [.606, y + .006, z], .023, .023, C, FER, { bi: 0 }); F([[.470, .020], [.592, .016], [.592, .038], [.470, .052]], .026, ARM, .004); F([[.470, -.040], [.570, -.030], [.570, -.010], [.470, -.014]], .026, ARM, .004); m.cyl([.572, y + .006, z], [.640, y + .006, z], .036, .034, fin ? 12 : 6, LIS, { bi: .12, mc: FER });
  if (fin) { m.cyl([.639, y + .006, z], [.641, y + .006, z], .019, .019, C, FER, { bi: 0 }); [.590, .612].forEach((x) => m.boite([x, y + .006, z], [.006, .012, .037], FER, { b: 0 })); [.506, .526, .546].forEach((x) => m.cyl([x, y + .006, z], [x + .010, y + .006, z], .030, .030, C, FER, { bi: 0 })); T.forEach((s) => { m.boite([.250, y + .010, z + s * .038], [.050, .010, .0015], GRI, { b: 0 }); m.boite([.350, y + .012, z + s * .038], [.030, .010, .0015], DAN, { b: 0 }); m.boite([.420, y + .012, z + s * .038], [.014, .006, .002], FEU, { b: 0 }); }); m.boite([.300, y + .062, z], [.120, .010, .012], FER, { b: .003 }); m.boite([.250, y + .084, z], [.050, .016, .015], FER, { b: .005 }); m.boite([.301, y + .084, z], [.002, .010, .010], LUM, { b: 0 }); F([[.470, -.050], [.600, -.052], [.664, -.036], [.600, -.030], [.470, -.030]], .005, LIS, .002); }
  return m.fini();
}
/** Les deux versions dans les mêmes tampons : I de près, J de loin. */
export function marine() {
  const A = corps(1), B = corps(0), V = new Uint8Array(A.V.byteLength + B.V.byteLength); if (Math.abs(A.dem - B.dem) > 1e-6) throw Error('marine : les deux versions n’ont pas la même taille');
  V.set(new Uint8Array(A.V)); V.set(new Uint8Array(B.V), A.V.byteLength); return { V, I: A.I, J: B.I.map((i) => i + A.nv), mil: A.mil, dem: A.dem, h: 1.02, cadre: .60 };
}
