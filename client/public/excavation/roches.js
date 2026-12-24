// Les pierres : des volumes taillés par des plans, arêtes abattues ; et les cristaux des minerais. Une pierre tient dans une case (1 × 1 × 1,15).
import { Atelier, hasard, sub, cross, dot, nrm, add } from './cine-atelier.js';

const boiteP = ([x, y, z]) => [[-x, -y, -z], [x, -y, -z], [x, -y, z], [-x, -y, z], [-x, y, -z], [x, y, -z], [x, y, z], [-x, y, z]], CUBE = [[0, 1, 2, 3], [7, 6, 5, 4], [0, 4, 5, 1], [2, 6, 7, 3], [1, 5, 6, 2], [3, 7, 4, 0]];
/** Coupe un volume convexe (liste de faces) par le plan n·p = d : on garde le côté bas. */
function coupe(F, n, d) {
  const R = [], bord = [];
  for (const f of F) { const g = []; for (let i = 0; i < f.length; i++) { const a = f[i], b = f[(i + 1) % f.length], x = dot(n, a) - d, y = dot(n, b) - d; if (x <= 1e-7) g.push(a); if ((x < -1e-7 && y > 1e-7) || (x > 1e-7 && y < -1e-7)) { const p = add(a, sub(b, a), x / (x - y)); g.push(p); bord.push(p); } else if (Math.abs(x) <= 1e-7) bord.push(a); } if (g.length > 2) R.push(g); }
  const P = []; for (const p of bord) if (!P.some((q) => Math.hypot(...sub(p, q)) < 1e-4)) P.push(p); if (P.length < 3) return R;
  const m = P.reduce((s, p) => add(s, p, 1 / P.length), [0, 0, 0]), u = nrm(sub(P[0], m)), v = cross(n, u), an = (p) => Math.atan2(dot(sub(p, m), v), dot(sub(p, m), u)); R.push(P.sort((a, b) => an(a) - an(b))); return R;
}
/** Faces en points → sommets communs, faces en indices. */
function soude(F) { const V = [], G = F.map((f) => { const L = []; for (const p of f) { let k = V.findIndex((q) => Math.hypot(...sub(p, q)) < 6e-4); if (k < 0) { k = V.length; V.push(p); } if (L[L.length - 1] !== k && L[0] !== k) L.push(k); } return L; }).filter((f) => f.length > 2); return [V, G]; }
/** Une pierre taillée : une boîte, n coups de burin ; `vers` pousse les coups vers l'avant. */
function pierre(m, c, h, n, r, { b = 0.02, k0 = 0.62, k1 = 0.94, plat = 0, incline = [0, 0, 0], mat = 16 } = {}) {
  let F = CUBE.map((f) => f.map((i) => boiteP(h)[i]));
  for (let i = 0; i < n; i++) { const a = r() * 6.283, e = (r() - 0.35) * 1.7, w = nrm([Math.cos(a) * Math.cos(e), Math.sin(a) * Math.cos(e) * (1 - plat), Math.sin(e)]), s = Math.abs(w[0]) * h[0] + Math.abs(w[1]) * h[1] + Math.abs(w[2]) * h[2], d = s * (k0 + (k1 - k0) * r()) * 0.86; F = coupe(F, w, d); }
  const [ax, ay, az] = incline, rot = ([x, y, z]) => { let t = y * Math.cos(ax) - z * Math.sin(ax); z = y * Math.sin(ax) + z * Math.cos(ax); y = t; t = x * Math.cos(ay) + z * Math.sin(ay); z = -x * Math.sin(ay) + z * Math.cos(ay); x = t; t = x * Math.cos(az) - y * Math.sin(az); y = x * Math.sin(az) + y * Math.cos(az); return [t + c[0], y + c[1], z + c[2]]; };
  const [V, G] = soude(F); m.solide(V.map(rot), G, mat, b * CH);
}
/** Dans un minerai, trois matières : le minerai, la gangue de roche qui le tient, et un métal natif. L'arête s'écrit à côté : 0 ou 1, plus 2 ou 4. */
const GANGUE = 17, AUTRE = 18;
let CH = 1; // 1 : arêtes abattues ; 0 : version légère, pour les vues d'ensemble
const emballe = (m) => { const n = m.n, V = new Float32Array(n * 7); for (let i = 0; i < n; i++) { for (let k = 0; k < 6; k++) V[i * 7 + k] = m.V[i * 7 + k]; V[i * 7 + 6] = m.M[i * 3 + 1] + (m.M[i * 3] === GANGUE ? 2 : m.M[i * 3] === AUTRE ? 4 : 0); } return { V, I: new Uint16Array(m.J.subarray(0, m.ni)), n }; };

/** Tuf : des bancs horizontaux, chacun un peu en retrait ou en avant. */
const tuf = (g) => { const m = new Atelier(), r = hasard(g), n = 3 + (g % 2), H = Array.from({ length: n }, () => 0.7 + r() * 0.8), t = H.reduce((a, b) => a + b); let y = -0.53; for (let i = 0; i < n; i++) { const h = (H[i] / t) * 1.06, dz = (r() - 0.5) * 0.22; if (r() < 0.45 && h > 0.2) { const x = (r() - 0.5) * 0.4; pierre(m, [(x - 0.54) / 2, y + h / 2, dz], [(x + 0.56) / 2, h * 0.53, 0.57], 5, r, { b: 0.012, k0: 0.80, k1: 1.05, plat: 0.75 }); pierre(m, [(x + 0.54) / 2, y + h / 2, (r() - 0.5) * 0.2], [(0.56 - x) / 2, h * 0.52, 0.57], 5, r, { b: 0.012, k0: 0.80, k1: 1.05, plat: 0.75 }); } else pierre(m, [(r() - 0.5) * 0.06, y + h / 2, dz], [0.56, h * 0.53, 0.58], 6, r, { b: 0.012, k0: 0.78, k1: 1.05, plat: 0.75 }); y += h; } return emballe(m); };
/** Roche : un gros bloc fracturé et ses éclats. */
const roche = (g) => { const m = new Atelier(), r = hasard(g * 7 + 1); pierre(m, [0, 0, 0], [0.58, 0.58, 0.60], 13, r, { b: 0.020, k0: 0.66, k1: 0.96 }); for (let i = 0; i < 4; i++) { const a = (i / 4) * 6.283 + 0.785 + (r() - 0.5) * 0.7, d = 0.40 + r() * 0.10; pierre(m, [Math.cos(a) * d, Math.sin(a) * d, 0.02 + r() * 0.30], [0.16 + r() * 0.12, 0.16 + r() * 0.12, 0.26], 8, r, { b: 0.012, k0: 0.6, incline: [r(), r(), r() * 3] }); } return emballe(m); };
/** Basalte : des orgues, prismes à six pans, cassés à des hauteurs différentes. */
const basalte = (g) => { const m = new Atelier(), r = hasard(g * 11 + 3), R = 0.205; for (let j = -1; j <= 1; j++) for (let i = -1; i <= 1; i++) { const x = i * R * 1.78 + (j & 1 ? R * 0.9 : 0) - (j ? 0.09 : 0), z = j * R * 1.55 + (r() - 0.5) * 0.05; if (Math.abs(x) > 0.55) continue; const L = Array.from({ length: 6 }, (_, k) => { const a = (k / 6) * 6.283 + 0.52 + (r() - 0.5) * 0.12, q = R * (0.93 + r() * 0.10); return [x + Math.cos(a) * q, z + Math.sin(a) * q]; }), c = -0.54 + r() * 0.9; if (j > -1 && c > -0.35 && c < 0.3) { m.dalle(L, -0.54, c - 0.008, 16, { b: 0.014 * CH }); m.dalle(L.map(([a, b]) => [a + (r() - 0.5) * 0.02, b + 0.02]), c + 0.008, 0.54, 16, { b: 0.014 * CH }); } else m.dalle(L, -0.54 + r() * 0.03, 0.54 - r() * 0.03, 16, { b: 0.014 * CH }); } return emballe(m); };
/** Dalle : la masse, en grands blocs presque lisses. Tient dans 2 × 2 cases. */
const dalle = (g) => { const m = new Atelier(), r = hasard(g * 5 + 2), s = (r() - 0.5) * 0.5; pierre(m, [(s - 1.05) / 2, 0.02, (r() - 0.5) * 0.10], [(s + 1.08) / 2, 1.06, 0.62], 9, r, { b: 0.03, k0: 0.86, k1: 1.08, plat: 0.3 }); const t = (r() - 0.5) * 0.7; pierre(m, [(s + 1.05) / 2, (t - 1.05) / 2, (r() - 0.5) * 0.14], [(1.09 - s) / 2, (t + 1.09) / 2, 0.62], 9, r, { b: 0.03, k0: 0.84, k1: 1.08, plat: 0.3 }); pierre(m, [(s + 1.05) / 2, (t + 1.05) / 2, (r() - 0.5) * 0.14], [(1.09 - s) / 2, (1.09 - t) / 2, 0.62], 9, r, { b: 0.03, k0: 0.84, k1: 1.08, plat: 0.3 }); return emballe(m); };
/** Un rocher rond, prêt à tomber. */
const boule = (g) => { const m = new Atelier(), r = hasard(g * 3 + 8); pierre(m, [0, 0, 0], [0.47, 0.47, 0.47], 46, r, { b: 0.018, k0: 0.60, k1: 0.72 }); return emballe(m); };
const eclat = (g) => { const m = new Atelier(), r = hasard(g * 13 + 4); pierre(m, [0, 0, 0], [0.5, 0.36, 0.42], 9, r, { b: 0.05, k0: 0.55, k1: 0.9 }); return emballe(m); };

/** Un cristal : un prisme à six pans inégaux, un peu effilé, sa pointe taillée de travers. double : une pointe à chaque bout. */
function cristal(m, o, u, l, R, r, { pointe = 0.30, double = false, mat = 0 } = {}) {
  u = nrm(u); const n = 6, v = nrm(cross(u, Math.abs(u[1]) > 0.9 ? [1, 0, 0] : [0, 1, 0])), w = cross(u, v), g = r() * 6.283, Q = Array.from({ length: n }, (_, i) => [(i / n) * 6.283 + g + (r() - 0.5) * 0.30, 0.90 + 0.22 * r()]);
  const en = (h, a, q) => add(add(add(o, u, h), v, Math.cos(a) * q), w, Math.sin(a) * q), an = (h, k, d) => Q.map(([a, q], i) => en(h + (i % 2 ? d : -d), a, R * q * k)), A = an(double ? l * pointe : -0.14, double ? 1 : 0.86, double ? -R * 0.18 : 0), B = an(l * (1 - pointe), double ? 0.96 : 0.90, R * 0.22), bout = (h) => en(h, r() * 6.283, R * (0.10 + 0.30 * r())), p = bout(l), q = double ? bout(0) : null;
  const V = [...A, ...B, p, ...(q ? [q] : [])], F = []; for (let i = 0; i < n; i++) { const j = (i + 1) % n; F.push([i, j, j + n], [i, j + n, i + n], [i + n, j + n, 2 * n]); if (q) F.push([j, i, 2 * n + 1]); } if (!q) F.push(A.map((_, i) => i).reverse());
  const c = add(o, u, l * 0.45); for (const f of F) { const N = cross(sub(V[f[1]], V[f[0]]), sub(V[f[2]], V[f[0]])), e = f.reduce((s, i) => add(s, V[i], 1 / f.length), [0, 0, 0]); if (dot(N, sub(e, c)) < 0) f.reverse(); } m.solide(V, F, mat, Math.min(0.012, R * 0.10));
}
/** La gangue : la couronne de roche brisée qui tient le minerai dans la paroi. */
const gangue = (m, r, n = 8, R = 0.34, h = 0.105) => { const A = r() * 6.283; for (let i = 0; i < n; i++) { const a = A + (i / n) * 6.283 + (r() - 0.5) * 0.5, d = R * (0.86 + r() * 0.30), k = h * (0.70 + r() * 0.55); pierre(m, [Math.cos(a) * d, Math.sin(a) * d, 0.22 + r() * 0.09], [k * 1.25, k, k * 1.1], 7, r, { b: 0.012, k0: 0.60, k1: 0.9, incline: [r() * 3, r() * 3, a], mat: GANGUE }); } };
/** Un cube de métal en gradins : chaque face visible porte ses terrasses, comme un cristal qui a poussé par couches. */
function gradins(m, c, h, a, r, n = 2) {
  m.dans({ p: c, a: a[1], i: a[2] }, () => { m.boite([0, 0, 0], [h, h, h], 0, { b: h * 0.09 }); if (!n) return; for (const [x, y, z] of [[1, 0, 0], [0, 1, 0], [0, 0, 1], [-1, 0, 0], [0, -1, 0]]) { let e = h, k = 0.80 - r() * 0.12; const u = (r() - 0.5) * 0.24 * h, w = (r() - 0.5) * 0.24 * h; for (let i = 0; i < n; i++) { const q = h * (0.09 + r() * 0.07), t = h * k, d = e + q / 2; m.boite([x ? x * d : u, y ? y * d : x ? u : w, z ? z * d : w], [x ? q / 2 + 0.004 : t, y ? q / 2 + 0.004 : t, z ? q / 2 + 0.004 : t], 0, { b: h * 0.05 }); e += q; k -= 0.20 + r() * 0.08; } } });
}
/** Une lame de titane : une plaque à six pans, mince, au bord franc. */
const lame = (m, c, u, l, e, a, r) => {
  u = nrm(u); const p = nrm(cross(u, Math.abs(u[1]) > 0.9 ? [1, 0, 0] : [0, 1, 0])), q = cross(u, p), v = add(p.map((x) => x * Math.cos(a)), q, Math.sin(a)), w = cross(u, v), L = l * (0.24 + r() * 0.10), P = [[-0.12, -L * 0.34], [l * 0.30, -L * 0.52], [l * (0.70 + r() * 0.08), -L * 0.40], [l, L * (r() - 0.5) * 0.3], [l * (0.60 + r() * 0.1), L * 0.44], [-0.12, L * 0.34]], n = P.length;
  const V = [e, -e].flatMap((d) => P.map(([x, y]) => add(add(add(c, u, x), v, y), w, d))); m.solide(V, [P.map((_, k) => k), P.map((_, k) => 2 * n - 1 - k), ...P.map((_, k) => { const g = (k + 1) % n; return [k, k + n, g + n, g]; })], 0, e * 0.55);
};
/** Les minerais, sertis dans la face avant de la case (z = 0,3) et dépassant vers l'œil : une gerbe de cristaux, */
const teidite = (g) => {
  const m = new Atelier(), r = hasard(g * 17 + 5), A = r() * 6.283; gangue(m, r, 8, 0.36); const B = r() * 6.283; cristal(m, [-Math.cos(B) * 0.10, -Math.sin(B) * 0.10, 0.10], [Math.cos(B) * 0.85, Math.sin(B) * 0.85, 1], 1.08, 0.165, r, { pointe: 0.24 }); cristal(m, [Math.cos(B) * 0.05, Math.sin(B) * 0.05, 0.12], [-Math.cos(B) * 0.55, -Math.sin(B) * 0.55, 1], 0.76, 0.125, r, { pointe: 0.26 });
  for (let i = 0; i < 3; i++) { const a = A + (i / 3) * 6.283 + (r() - 0.5) * 0.6, c = Math.cos(a), s = Math.sin(a); cristal(m, [c * 0.15, s * 0.15, 0.12], [c * (0.95 + r() * 0.45), s * (0.95 + r() * 0.45), 1], 0.58 + r() * 0.24, 0.080 + r() * 0.035, r, { pointe: 0.30 }); }
  for (let i = 0; i < 7; i++) { const a = A + 0.5 + (i / 7) * 6.283 + (r() - 0.5) * 0.4, c = Math.cos(a), s = Math.sin(a), d = 0.25 + r() * 0.08; cristal(m, [c * d, s * d, 0.16], [c * (0.9 + r() * 0.8), s * (0.9 + r() * 0.8), 0.9], 0.28 + r() * 0.20, 0.042 + r() * 0.028, r, { pointe: 0.36 }); } return emballe(m);
};
/** des nodules verts en grappe, piqués de cuivre natif, */
const nodule = (m, c, k, r, n) => pierre(m, c, [k, k * (0.86 + r() * 0.2), k * (0.86 + r() * 0.2)], n, r, { b: 0.010, k0: 0.63, k1: 0.72, incline: [r() * 3, r() * 3, r() * 3] });
const cuivre = (g) => {
  const m = new Atelier(), r = hasard(g * 19 + 6), A = r() * 6.283; gangue(m, r, 8, 0.38); nodule(m, [0, 0, 0.44], 0.250, r, 26); for (let i = 0; i < 5; i++) { const a = A + (i / 5) * 6.283 + (r() - 0.5) * 0.4, d = 0.25 + r() * 0.05; nodule(m, [Math.cos(a) * d, Math.sin(a) * d, 0.40 + r() * 0.06], 0.13 + r() * 0.045, r, 16); } for (let i = 0; i < 5; i++) { const a = A + 0.6 + (i / 5) * 6.283 + r() * 0.5, d = 0.17 + r() * 0.20; nodule(m, [Math.cos(a) * d, Math.sin(a) * d, 0.56 - d * 0.35], 0.060 + r() * 0.035, r, 10); }
  for (let i = 0; i < 4; i++) { const a = A + 1.0 + (i / 4) * 6.283 + r() * 0.6, c = Math.cos(a), s = Math.sin(a), d = 0.30; for (let k = 0; k < 3; k++) cristal(m, [c * d + (r() - 0.5) * 0.06, s * d + (r() - 0.5) * 0.06, 0.34], [c * 0.8 + (r() - 0.5) * 1.3, s * 0.8 + (r() - 0.5) * 1.3, 0.8], 0.14 + r() * 0.12, 0.022 + r() * 0.016, r, { pointe: 0.5, mat: AUTRE }); } return emballe(m);
};
/** des cubes de métal en gradins, pris les uns dans les autres, */
const fer = (g) => { const m = new Atelier(), r = hasard(g * 23 + 7), A = r() * 6.283; gangue(m, r, 8, 0.38); gradins(m, [0, 0, 0.45], 0.185, [0, 0.45 + r() * 0.5, r() * 1.5], r, 3); for (let i = 0; i < 4; i++) { const a = A + (i / 4) * 6.283 + (r() - 0.5) * 0.5, d = 0.235 + r() * 0.04; gradins(m, [Math.cos(a) * d, Math.sin(a) * d, 0.40 + r() * 0.06], 0.090 + r() * 0.040, [0, r() * 3, r() * 3], r, i < 2 ? 2 : 1); } for (let i = 0; i < 5; i++) { const a = A + 0.7 + (i / 5) * 6.283 + r() * 0.6, d = 0.30 + r() * 0.06; gradins(m, [Math.cos(a) * d, Math.sin(a) * d, 0.38], 0.040 + r() * 0.022, [0, r() * 3, r() * 3], r, 0); } return emballe(m); };
/** une rose de lames de titane. */
const titane = (g) => { const m = new Atelier(), r = hasard(g * 31 + 9), A = r() * 6.283; gangue(m, r, 8, 0.36); for (let i = 0; i < 6; i++) { const a = A + (i / 6) * 6.283 + (r() - 0.5) * 0.5; lame(m, [Math.cos(a) * 0.05, Math.sin(a) * 0.05, 0.20], [Math.cos(a) * (0.35 + r() * 0.75), Math.sin(a) * (0.35 + r() * 0.75), 1], 0.70 + r() * 0.34, 0.034, r() * 3, r); } for (let i = 0; i < 7; i++) { const a = A + 0.4 + (i / 7) * 6.283 + (r() - 0.5) * 0.4; lame(m, [Math.cos(a) * 0.14, Math.sin(a) * 0.14, 0.22], [Math.cos(a) * (0.9 + r() * 0.9), Math.sin(a) * (0.9 + r() * 0.9), 0.9], 0.42 + r() * 0.20, 0.022, r() * 3, r); } return emballe(m); };
/** Les morceaux détachés, sans gangue : ce que le mécha remorque et ce que les bennes emportent. */
const petit = [
  (g) => { const m = new Atelier(), r = hasard(g * 37 + 2); cristal(m, [-0.42, -0.04, 0], [1, 0.10, 0.05], 0.86, 0.17, r, { double: true, pointe: 0.26 }); cristal(m, [-0.10, 0.02, 0.02], [0.5, 0.9, 0.3], 0.42, 0.095, r); cristal(m, [0.02, -0.04, -0.02], [0.3, -0.8, 0.5], 0.34, 0.080, r); return emballe(m); },
  (g) => { const m = new Atelier(), r = hasard(g * 41 + 3); nodule(m, [-0.10, 0, 0], 0.26, r, 24); nodule(m, [0.19, 0.08, 0.03], 0.18, r, 16); nodule(m, [0.08, -0.18, 0.08], 0.13, r, 12); for (let k = 0; k < 3; k++) cristal(m, [0.05, 0.14, 0.10], [(r() - 0.3) * 1.4, 0.8, r() * 0.8], 0.24, 0.028, r, { pointe: 0.5, mat: AUTRE }); return emballe(m); },
  (g) => { const m = new Atelier(), r = hasard(g * 43 + 4); gradins(m, [-0.06, 0, 0], 0.21, [0, 0.5, 0.3], r, 2); gradins(m, [0.20, 0.13, 0.10], 0.12, [0, r() * 3, r() * 3], r, 1); gradins(m, [0.08, -0.22, 0.10], 0.09, [0, r() * 3, r() * 3], r, 0); return emballe(m); },
  null,
  (g) => { const m = new Atelier(), r = hasard(g * 47 + 6); for (let i = 0; i < 5; i++) { const a = (i / 5) * 6.283 + r() * 0.5; lame(m, [0, 0, 0], [Math.cos(a), Math.sin(a), (r() - 0.5) * 1.4], 0.50 + r() * 0.12, 0.036, r() * 3, r); } return emballe(m); },
];
const toutes = () => ({ tuf: [1, 2, 3, 4].map(tuf), roche: [1, 2, 3, 4, 5].map(roche), basalte: [1, 2, 3].map(basalte), dalle: [1, 2, 3, 4].map(dalle), bloc: [1, 2].map(boule), eclat: [1, 2].map(eclat) });
export const PIERRES = toutes(); CH = 0;
export const LEGERES = toutes(); CH = 1;
export const GEMMES = [null, [1, 2, 3].map(teidite), [1, 2, 3].map(cuivre), [1, 2, 3].map(fer), null, [1, 2, 3].map(titane)];
export const MORCEAUX = [null, ...petit.map((f) => f && [1, 2, 3].map(f))];
