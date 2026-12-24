// D1732 : les abords d'un ouvrage. Une plaine n'est pas vide devant une base : une chaussée tassée part de la porte, des bornes la suivent, une aire
// de stockage attend sur le côté, des blocs et des buissons se groupent là où personne ne roule. Tout a son propre tirage au sort : rien ne change au combat.
import { Atelier, T, hasard, ngone } from './cinema-atelier.js';
import { ACI, BET, CAMP, CLA, DANGER, FER, FEU, GRILLE, LUM } from './cinema-blindage.js';

/** Borne de chaussée : un pied de béton, un fût blindé, une tête qui éclaire les deux sens. Hauteur : 1. */
export function balise() {
  const m = new Atelier();
  m.dalle(ngone(6, .20, .52), -.12, .10, BET, { k: .78, b: .012 }); m.boite([0, .40, 0], [.062, .32, .078], ACI, { b: .014, t: [.18, .14] }); m.boite([0, .56, 0], [.060, .045, .076], DANGER, { b: 0 });
  T.forEach((s) => { m.boite([0, .22, s * .086], [.034, .10, .010], FER, { b: .003 }); m.boite([s * .088, .845, 0], [.005, .050, .074], LUM, { b: 0 }); }); m.boite([0, .845, 0], [.084, .085, .098], FER, { b: .014 }); m.boite([0, .945, 0], [.100, .022, .112], ACI, { b: .010 }); m.cyl([0, .96, .05], [0, 1.10, .05], .006, .004, 5, FER, { bi: 0 });
  return m.fini();
}

/** Un conteneur de fret : cadre, tôle nervurée, portes. l : demi-longueur. */
const caisse = (m, x, y, z, a, l, M) => m.dans({ p: [x, y, z], a }, () => {
  const h = .130, w = .122; m.boite([0, h, 0], [l - .012, h - .010, w - .008], M, { b: .004 }); T.forEach((s) => { T.forEach((q) => { m.boite([s * (l - .010), h, q * (w - .010)], [.012, h, .012], FER, { b: 0 }); m.boite([0, q > 0 ? h * 2 - .010 : .010, s * (w - .008)], [l, .010, .010], FER, { b: 0 }); }); const n = Math.round(l / .034); for (let i = 1; i < n; i++) m.boite([-l + (2 * l * i) / n, h, s * (w - .006)], [.0085, h - .024, .006], M, { b: 0 }); });
  T.forEach((s) => { m.boite([-l - .002, h, s * .054], [.006, h - .026, .048], M, { b: .002 }); m.cyl([-l - .012, .035, s * .030], [-l - .012, h * 2 - .035, s * .030], .0045, .0045, 5, CLA, { bi: 0 }); }); m.boite([l * .55, h * 1.25, w], [.055, .030, .002], CLA, { b: 0 });
});

/** L'aire de stockage : conteneurs empilés, deux citernes, palettes, un mât d'éclairage, une rangée de barrières. 1 = dix mètres. */
export function depot() {
  const m = new Atelier(), r = hasard(53), P = [CLA, ACI, CAMP, ACI, CLA, ACI];
  // deux rangées de conteneurs, une allée entre elles
  let q = 0; for (const [z, x0, L] of [[-.62, -.95, [.30, .60, .30]], [-.34, -1.10, [.60, .60]], [.34, -.55, [.30, .30, .60]]]) { let x = x0; for (const l of L) { x += l; const n = 1 + ((r() * 2.7) | 0); for (let k = 0; k < n; k++) caisse(m, x + (r() - .5) * .03, k * .262, z + (r() - .5) * .024, (r() < .5 ? Math.PI : 0) + (r() - .5) * .025, l, P[(q++ * 5 + k) % 6]); x += l + .05; } }
  caisse(m, 1.28, 0, .52, 1.25, .30, CAMP); caisse(m, -1.62, 0, .30, .62, .30, CLA);
  // les citernes sur leur berceau, et leur bac de rétention
  m.boite([1.18, .020, -.50], [.36, .022, .30], BET, { b: .006 }); T.forEach((s) => { const z = -.50 + s * .13; m.cyl([.90, .165, z], [1.46, .165, z], .105, .105, 18, CLA, { bi: .22 }); [1.00, 1.36].forEach((x) => m.boite([x, .055, z], [.020, .050, .088], FER, { b: .004 })); m.boite([1.18, .275, z], [.035, .014, .035], FER, { b: .004 }); m.boite([1.18, .165, z + s * .106], [.12, .022, .003], DANGER, { b: 0 }); }); m.cyl([.88, .10, -.63], [.88, .10, -.37], .012, .012, 7, FER); m.boite([.86, .075, -.50], [.040, .075, .050], ACI, { b: .008 });
  // palettes et fûts
  for (const [x, z, a, n] of [[.62, .84, .3, 2], [.84, .78, -.2, 1], [-.36, .80, .1, 2], [-1.02, .66, .5, 1], [.30, -.96, .2, 1]]) m.dans({ p: [x, 0, z], a }, () => { m.boite([0, .010, 0], [.070, .010, .060], FER, { b: 0 }); for (let k = 0; k < n; k++) m.boite([0, .052 + k * .066, 0], [.060 - k * .006, .031, .052 - k * .005], k ? CLA : ACI, { b: .006 }); });
  for (let i = 0; i < 5; i++) { const x = 1.72 + (i % 3) * .068, z = -.16 + ((i / 3) | 0) * .066; m.cyl([x, 0, z], [x, .092, z], .029, .029, 12, i % 2 ? CAMP : ACI, { bi: .12 }); }
  // le mât : quatre projecteurs, un pied haubané
  m.boite([-1.42, .045, -.30], [.085, .045, .085], BET, { b: .012 }); m.cyl([-1.42, .08, -.30], [-1.42, 1.34, -.30], .026, .015, 9, FER); m.boite([-1.42, .30, -.262], [.034, .060, .016], ACI, { b: .004 }); m.boite([-1.42, 1.34, -.30], [.018, .016, .175], FER, { b: .004 }); [-.14, -.05, .05, .14].forEach((z) => { m.boite([-1.402, 1.375, -.30 + z], [.028, .036, .036], ACI, { b: .008, i: -.35 }); m.boite([-1.376, 1.367, -.30 + z], [.003, .028, .029], LUM, { b: 0, i: -.35 }); }); m.boite([-1.42, 1.425, -.30], [.008, .020, .008], FEU, { b: 0 });
  // les barrières de béton, deux de travers
  [-1.30, -.98, -.66, -.34, -.02, .30].forEach((x, i) => m.dans({ p: [x, 0, 1.12 + (i === 4 ? .05 : 0)], a: i === 4 ? .30 : i === 1 ? -.10 : 0 }, () => { m.profil([[-.050, 0], [.050, 0], [.046, .028], [.020, .058], [.015, .108], [-.015, .108], [-.020, .058], [-.046, .028]], -.145, .145, BET, { b: .004 }); }));
  return m.fini();
}
/** Le tracé, avant que le sol ne soit construit : la chaussée depuis la porte, la place de l'aire de stockage (mise à plat), le chemin qui y mène.
 *  B.route : [x, z, demi-largeur, genre] ; genre 1 : la chaussée, 2 : le chemin de l'aire. */
export function trace(B, r) {
  const s = B.s, sol = B.sol, R = (B.route = []), w = .28 + .62 * B.ech; B.depot = null; if (sol.long || sol.lac || B.tr || s?.genre === 'ruche') return;
  const va = (x0, z0, x1, z1, w, g, am, p) => { const n = Math.max(4, Math.round(Math.hypot(x1 - x0, z1 - z0) / .34)); for (let i = 0; i <= n; i++) { const u = i / n; R.push([x0 + (x1 - x0) * u, z0 + (z1 - z0) * u + Math.sin(u * 5.1 + p) * Math.sin(u * Math.PI) * am, w, g]); } };
  if (!s) { va(-26, -9 + r() * 5, 26, 2 + r() * 8, w * .86, 1, 1.9, r() * 6); return; }
  va(s.x - s.r * 1.02, s.z, -26, s.z + (r() - .5) * 10, w, 1, 1.7, r() * 6);
  // l'aire : la place la plus plate sur l'un des côtés, hors du passage des troupes
  const K = B.ech * 1.16, e = 1.9 * K, D = Math.max(s.bouclier || 0, s.r * 1.1); let best = null;
  for (let i = 0; i < 90; i++) { const x = s.x - D - e * .4 + (r() - .75) * 7, z = B.cz + (r() < .5 ? 1 : -1) * (7.3 + e * .75 + r() * 2.8); if (Math.hypot(x - s.x, z - s.z) < D + e * 1.15 || surRoute(B, x, z) * w < e * 1.2 + w) continue; let a = 99, b = -99, eau = 0; for (let j = 0; j < 14; j++) { const v = j * .4488, l = e * (j % 2 ? 1.3 : .6), X = x + Math.cos(v) * l, Z = z + Math.sin(v) * l, y = sol.h(X, Z); a = Math.min(a, y); b = Math.max(b, y); eau ||= B.eau(X, Z); } if (!eau && (!best || b - a < best[2])) best = [x, z, b - a]; }
  if (!best || best[2] > .8) return; const [x, z] = best; B.depot = { x, z, r: e, k: K, y: sol.forme({ x, z, r: e * 1.12, bord: 1.8 }), a: (z > B.cz ? Math.PI : 0) + (r() - .5) * .4 };
  // le chemin quitte la chaussée en courbe, vers l'aire
  let q = R[0]; const vise = x - 4.6 * (.5 + B.ech * .5) - 1; for (const p of R) if (Math.abs(p[0] - vise) < Math.abs(q[0] - vise)) q = p; const c = Math.sign(z - q[1]), F = [x - e * .2, z - c * e * .55], C = [x - e * .35, q[1] + (F[1] - q[1]) * .22], m = Math.max(6, Math.round((Math.abs(F[0] - q[0]) + Math.abs(F[1] - q[1])) / .36)); for (let i = 0; i <= m; i++) { const u = i / m, v = 1 - u; R.push([v * v * q[0] + 2 * u * v * C[0] + u * u * F[0], v * v * q[1] + 2 * u * v * C[1] + u * u * F[1], w * .66, 2]); }
}

/** Où la chaussée passe : la distance à son axe, en largeurs (1 : son bord). */
export function surRoute(B, x, z) { let d = 99; for (const [X, Z, w] of B.route || []) { const q = Math.hypot(X - x, Z - z) / w; if (q < d) d = q; } return d; }

/** La chaussée et l'aire, tassées dans le sol (quatrième voie des traces). */
export function peintRoute(B, M) { const R = B.route || []; for (let i = 0; i < R.length; i++) { const [x, z, w, g] = R[i], q = R[i + 1]?.[3] === g ? R[i + 1] : R[i - 1], a = Math.atan2(-(q[1] - z), q[0] - x); M.marque(x, z, a, 0, .52, w * 1.35, 4, Math.min(1, (x + 26) / 5)); } if (B.depot) { const { x, z, r, a } = B.depot; M.marque(x, z, a, 0, r * 1.22, r * .86, 4, 1); M.marque(x, z, a, 0, r * .9, r * 1.02, 4, 1); } }

/** Ce qui s'ajoute au décor. mat : pose un modèle ; H : les teintes d'herbe du lieu. Rien là où les troupes passent, sauf ce qu'un char peut coucher. */
export function abords(B, r, mat, H) {
  const s = B.s, L = [], ec = B.ech, k0 = .4 + .6 * ec, De = B.depot, plat = (x, z, e, m) => { let a = 99, b = -99; for (const [i, j] of [[0, 0], [1, 0], [-1, 0], [0, 1], [0, -1]]) { const y = B.h(x + i * e, z + j * e); a = Math.min(a, y); b = Math.max(b, y); if (B.eau(x + i * e, z + j * e)) return 0; } return b - a < m; };
  if (B.tr || B.sol.long || B.sol.lac) return L; const nid = s?.genre === 'ruche' ? 13 : 0, dehors = (x, z, m) => (!s || Math.hypot(x - s.x, z - s.z) > Math.max(s.bouclier || 0, s.r * 1.1, nid) + m) && !(De && Math.hypot(x - De.x, z - De.z) < De.r * 1.25 + m * .3), cote = (x, z) => Math.abs(z - B.cz) > 6.9 || x < -20;
  const buisson = (x, z, k) => { if (plat(x, z, k * .7, k * .9) && surRoute(B, x, z) > 1.2 && dehors(x, z, .3)) L.push({ n: 'buisson' + (r() < .5 ? 0 : 1), M: mat(x, B.h(x, z) - k * .04, z, r() * 6.283, k), u: H.u }); };
  // des blocs tombés là, en familles, hors du passage ; des buissons à leur abri, leurs éclats autour
  for (let i = 0; i < 26; i++) { const c = r() < .5 ? 1 : -1, cx = -19 + r() * 34, cz = B.cz + c * (7.4 + r() ** 1.4 * 8), m = 2 + ((r() * 5) | 0), g = (.16 + r() ** 1.6 * .42) * k0 * 1.25; if (!dehors(cx, cz, 1.4) || surRoute(B, cx, cz) < 2.2) continue;
    for (let j = 0; j < m; j++) { const a = r() * 6.283, k = g * (j ? .28 + r() * .5 : 1), d = j ? g * .8 + k * (.6 + r() * 1.6) : 0, x = cx + Math.cos(a) * d, z = cz + Math.sin(a) * d; if (!plat(x, z, k * .6, k * 1.1) || !cote(x, z)) continue; const y = Math.min(B.h(x, z), B.h(x + k * .6, z), B.h(x - k * .6, z), B.h(x, z + k * .6), B.h(x, z - k * .6)); L.push({ n: 'rocher' + ((r() * 3) | 0), M: mat(x, y + k * .16, z, r() * 6.283, k, (r() - .5) * .5, (r() - .5) * .5) }); if (r() < .7) buisson(x + Math.cos(a) * k * 1.25, z + Math.sin(a) * k * 1.25, (.12 + r() * .16) * k0); }
    for (let j = 0; j < 9; j++) { const a = r() * 6.283, d = g * (1 + r() ** 1.5 * 3), x = cx + Math.cos(a) * d, z = cz + Math.sin(a) * d, k = (.018 + .05 * r() ** 2) * k0; if (!B.eau(x, z)) L.push({ n: 'rocher' + ((r() * 3) | 0), M: mat(x, B.h(x, z) - k * .1, z, r() * 6.283, k, (r() - .5) * .6, (r() - .5) * .6) }); } }
  for (let i = 0; i < 34; i++) { const cx = -20 + r() * 36, cz = B.cz + (r() - .5) * 30, m = 1 + ((r() ** 2 * 5) | 0); if (nid && Math.hypot(cx - s.x, cz - s.z) < 15) continue; for (let j = 0; j < m; j++) buisson(cx + (r() - .5) * 1.6 * k0, cz + (r() - .5) * 1.6 * k0, (.07 + r() ** 1.6 * .19) * k0); }
  // D1734 : devant chaque escouade à pied, quelques blocs bas où se mettre à couvert ; jamais sur la route ni devant un engin
  const U = B.unites.filter((u) => u?.g), fantassins = U.filter((u) => u.g.m === 'inf' && !u.abri).length, lourds = U.filter((u) => !u.g.vif && !u.g.air && u.poste);
  for (const u of U) { if (u.g.m !== 'inf' || u.abri || !u.poste) continue; const [px, pz] = u.poste, c = u.camp === 'A' ? 1 : -1; let X = s ? (s.x - px) * c : c, Z = s ? (s.z - pz) * c : 0; const n = Math.hypot(X, Z) || 1; X /= n; Z /= n;
    for (let i = 0, m = Math.max(1, Math.min(4, Math.round(34 / fantassins))) + (r() < .4 ? 1 : 0); i < m; i++) { const av = .30 + r() * 1.5, la = ((i + .5) / m - .5) * 2.5 + (r() - .5) * .4, k = (.15 + r() ** 1.5 * .20) * Math.max(.55, ec), x = px + (X * av - Z * la) * Math.max(.6, ec), z = pz + (Z * av + X * la) * Math.max(.6, ec); if (!plat(x, z, k, k * .8) || surRoute(B, x, z) < k + .8 * ec || !dehors(x, z, .8) || lourds.some((o) => Math.abs(o.poste[1] - z) < o.g.k * (o.g.flanc || .75) + k + .25)) continue;
      const y = Math.min(B.h(x, z), B.h(x + k * .6, z), B.h(x - k * .6, z), B.h(x, z + k * .6), B.h(x, z - k * .6)); L.push({ n: 'rocher' + ((r() * 3) | 0), M: mat(x, y + k * .04, z, r() * 6.283, k, (r() - .5) * .3, (r() - .5) * .3) });
      for (let j = 0; j < 4; j++) { const a = r() * 6.283, d = k * (1 + r()), q = (.014 + .035 * r() ** 2) * k0, w = x + Math.cos(a) * d, v = z + Math.sin(a) * d; L.push({ n: 'rocher' + ((r() * 3) | 0), M: mat(w, B.h(w, v) - q * .1, v, r() * 6.283, q, (r() - .5) * .6, (r() - .5) * .6) }); } } }
  if (!s || nid) return L;
  // les bornes, de part et d'autre de la chaussée ; chez les pillards, une sur deux, et de travers
  const R = B.route.filter((q) => q[3] === 1), k = .50 * ec; let d = 9, c0 = 1; for (let i = 1; i < R.length; i++) { const [x, z, w] = R[i], X = x - R[i - 1][0], Z = z - R[i - 1][1], l = Math.hypot(X, Z) || 1; d += l; if (d < 3.9 * k0 || !dehors(x, z, .4) || x < -19.5) continue; d = 0; for (const c of s.sauvage ? [(c0 = -c0)] : [1, -1]) { const px = x - (Z / l) * c * w * 1.24, pz = z + (X / l) * c * w * 1.24, p = (r() - .5) * (s.sauvage ? .5 : .05); if (B.eau(px, pz) || surRoute(B, px, pz) < 1.05) continue; L.push({ n: 'balise', o: 'balise', k, M: mat(px, B.h(px, pz), pz, Math.atan2(-Z, X), k, p, p * .6), v: 1 }); } }
  if (De) L.push({ n: 'depot', o: 'depot', M: mat(De.x, De.y, De.z, De.a, De.k), v: 1 });
  return L;
}
