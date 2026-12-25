// Entrepôt : deux transstockeurs courent devant les rayonnages. Chacun prend la caisse arrêtée sur le tapis, la range, en sort une
// autre et la repose à la même place ; puis le tapis avance. Deux moitiés de neuf secondes : dans la seconde, les deux cases
// échangent leur rôle, et le magasin finit comme il a commencé. Cycle de 18 s.
import { Forge, mat } from './forge.js';
import { convoyeur, mur, peindreSol, pupitre } from './hall.js';
import { cles, fumees, hasard, souple } from './gestes.js';
import { M } from './matieres.js';

const T = 18, H = T / 2, TAU = 2 * Math.PI, P = 2.7; // P : avance du tapis par moitié, trois pas de chevrons
const ZT = 0.80, YT = 0.60, HW = 0.42, ZA = -0.44, ZR = -1.66, YB = YT + 0.002; // tapis, allée des transstockeurs, rayonnage
const PAS = 1.08, X0 = -10.4, NC = 21, ETAGE = 0.86, YE = (e) => 0.24 + ETAGE * e, XC = (k) => X0 + PAS * k;
const XS = 0.75; // caisse arrêtée devant le premier ; le second est deux pas plus loin
const GRUES = [{ k: 0, x: XS, A: [9, 2], B: [12, 1], d: 0 }, { k: 2, x: XS + 2 * P, A: [16, 1], B: [14, 2], d: 1 }]; // cases [colonne, étage]

/** Une charge posée à zéro : 0 et 1 circulent sur le tapis, les autres ne quittent pas les rayons. */
export function charge(G, t, actif = true, lot = 0) {
  const patins = (h = 0.035) => { G.en(M.canon); for (const x of [-0.31, 0.31]) G.boite([x, h, 0], [0.05, h, 0.33], 0.008); };
  if (t < 2) {
    patins(0.056); G.dans([0, 0.04, 0], [0, 0, 0], () => { G.en(t ? M.nuit : M.clair).boite([0, 0.33, 0], [0.40, 0.255, 0.33], 0.028);
    G.en(t ? M.blindage : M.ambre); for (const x of [-1, 1]) for (const z of [-1, 1]) G.boite([x * 0.365, 0.33, z * 0.298], [0.045, 0.264, 0.042], 0.012);
    G.en(M.acier).boite([0, 0.33, 0.333], [0.31, 0.020, 0.010], 0.004).boite([0, 0.589, 0], [0.24, 0.008, 0.20], 0.005); G.en(M.canon).boite([0, 0.46, 0.334], [0.12, 0.045, 0.008], 0.004);
    G.en(!actif ? M.verre : t ? M.cyan : M.vert).boite([0.22, 0.46, 0.334], [0.022, 0.022, 0.006], 0.003); G.en(M.poli).boite([0, 0.455, 0.352], [0.085, 0.010, 0.010], 0.004); });
  } else if (t === 2) { // lingots croisés sur palette
    patins(); G.en(M.acier).boite([0, 0.085, 0], [0.42, 0.018, 0.34], 0.006); G.en([M.fonte, M.cuivre, M.fonte, M.fonte][lot]);
    for (let e = 0; e < 4; e++) for (let k = 0; k < 3; k++) { const o = (k - 1) * 0.235; if (e % 2) G.boite([o * 1.12, 0.155 + e * 0.105, 0], [0.112, 0.048, 0.30], 0.014, [0.84, 0.95]); else G.boite([0, 0.155 + e * 0.105, o], [0.37, 0.048, 0.104], 0.014, [0.95, 0.84]); }
  } else if (t === 3) { // bobines de cuivre couchées
    patins(); G.en(M.acier).boite([0, 0.085, 0], [0.42, 0.018, 0.34], 0.006); for (const x of [-0.205, 0.205]) { G.en(M.bobine).cyl([x, 0.30, 0], 0.17, 0.25, { axe: 'z' }); G.en(M.canon); for (const z of [-0.26, 0.26]) G.cyl([x, 0.30, z], 0.195, 0.016, { axe: 'z' }); G.en(M.acier).cyl([x, 0.30, 0.285], 0.05, 0.012, { axe: 'z' }); }
  } else if (t === 4) { // trois petites boîtes
    for (const [x, y, w, m] of [[-0.21, 0.16, 0.18, M.blindage], [0.21, 0.13, 0.17, M.nuit], [-0.17, 0.45, 0.15, M.rouille]]) { G.en(m).boite([x, y, 0.05], [w, y > 0.3 ? 0.12 : y, 0.23], 0.018); G.en(M.poli).boite([x, y + 0.02, 0.288], [0.05, 0.010, 0.008], 0.003); }
  } else { // fûts
    for (const [x, z, m] of [[-0.2, 0.06, M.ambre], [0.21, 0.02, M.nuit]]) { G.en(m).cyl([x, 0.29, z], 0.18, 0.285); for (const y of [0.05, 0.20, 0.38, 0.53]) G.tore([x, y, z], 0.182, 0.011, { seg: 28, n: 6 }); G.en(M.acier).cyl([x, 0.58, z], 0.155, 0.006); }
  }
}

export function entrepot() {
  const F = new Forge(), G = new Forge(); let np = 1; const noms = {}, N = (n) => (noms[n] ??= np++);
  mur(F, -2.9, { neonY: 2.35, graine: 21, travees: 'cadecabdce' });

  // ── les rayonnages : montants doubles tous les deux bacs, lisses ambre, traverses
  F.sur(0); const prises = new Set(GRUES.flatMap((g) => [g.A, g.B]).map((c) => c.join()));
  for (let k = 0; k <= NC; k += 2) { const x = XC(k) - PAS / 2; for (const z of [-0.36, 0.40]) { F.en(M.nuit).boite([x, 1.86, ZR + z], [0.045, 1.86, 0.04], 0.012); F.en(M.acier).boite([x, 0.02, ZR + z], [0.10, 0.02, 0.09], 0.006); } for (let y = 0.5; y < 3.5; y += 0.5) F.en(M.canon).dans([x, y, ZR + 0.02], [0.58 * (Math.round(y * 2) % 2 ? 1 : -1), 0, 0], () => F.boite([0, 0, 0], [0.014, 0.014, 0.42], 0.004)); for (let y = 0.35; y < 3.6; y += 0.12) F.en(M.noir).boite([x, y, ZR + 0.441], [0.012, 0.022, 0.002], 0.001); }
  for (let e = 0; e < 4; e++) for (const z of [-0.33, 0.37]) { F.en(M.blindage).boite([0.4, YE(e) - 0.055, ZR + z], [11.4, 0.052, 0.024], 0.008); if (z > 0) F.en(M.acier).boite([0.4, YE(e) - 0.004, ZR + 0.02], [11.4, 0.004, 0.374], 0.003); }
  const q = hasard(777); for (let e = 0; e < 4; e++) for (let k = 0; k < NC; k++) { if (prises.has([k, e].join())) continue; const r = q(), t = r < 0.30 ? 0 : r < 0.52 ? 1 : r < 0.66 ? 2 : r < 0.78 ? 3 : r < 0.90 ? 4 : 5; F.sur(0).marque(1 + ((k * 7 + e * 31) % 90)).dans([XC(k) + 0.03 * (q() - 0.5), YE(e), ZR + 0.02 * q()], () => charge(F, t, (k * 5 + e * 3) % 7 === 0, (k + e) % 4)); }
  F.sur(0);

  // ── le chemin des transstockeurs : rail au sol, rail de guidage tenu par les montants
  F.en(M.nuit).boite([0.4, 0.03, ZA], [11.4, 0.03, 0.10], 0.01); F.en(M.poli).boite([0.4, 0.085, ZA], [11.4, 0.028, 0.032], 0.008); for (let x = -10; x < 11; x += 0.9) for (const s of [-1, 1]) F.en(M.acier).vis([x, 0.06, ZA + s * 0.075], 0.016);
  F.en(M.acier).boite([0.4, 3.78, ZA], [11.4, 0.05, 0.035], 0.01); for (let k = 0; k <= NC; k += 2) F.en(M.nuit).boite([XC(k) - PAS / 2, 3.74, (ZA + ZR) / 2 + 0.2], [0.035, 0.035, 0.60], 0.01);

  for (const g of GRUES) {
    const n = g.k;
    G.sur(N('base' + n)).en(M.ambre).boite([0, 0.24, 0], [0.80, 0.085, 0.17], 0.03); G.en(M.danger).boite([0, 0.24, 0.174], [0.72, 0.035, 0.004], 0.002);
    for (const x of [-0.62, 0.62]) { G.en(M.usine).cyl([x, 0.175, 0], 0.068, 0.045, { axe: 'z' }); G.en(M.clair).boite([x, 1.96, 0], [0.060, 1.66, 0.085], 0.014); G.en(M.neon).boite([x, 2.60, 0.091], [0.006, 0.62, 0.004], 0.002); G.en(M.poli).boite([x - Math.sign(x) * 0.064, 1.96, 0], [0.006, 1.62, 0.03], 0.003); for (let y = 0.6; y < 1.9; y += 0.2) G.en(M.canon).boite([x, y, 0.087], [0.030, 0.06, 0.003], 0.002); }
    G.en(M.nuit).boite([0, 3.62, 0], [0.74, 0.075, 0.11], 0.025); for (const x of [-0.5, 0.5]) G.en(M.usine).cyl([x, 3.74, 0.075], 0.045, 0.03).cyl([x, 3.74, -0.075], 0.045, 0.03);
    G.en(M.nuit).boite([-0.90, 0.78, 0], [0.19, 0.42, 0.17], 0.03); G.en(M.ouies).boite([-0.90, 0.66, 0.173], [0.13, 0.20, 0.006], 0.003); G.en(M.cyan).boite([-0.96, 1.05, 0.174], [0.06, 0.035, 0.004], 0.002); G.en(M.vert).boite([-0.82, 1.05, 0.174], [0.014, 0.014, 0.004], 0.002); // l'armoire embarquée
    G.en(M.noir).cyl([-0.90, 1.215, 0], 0.062, 0.016); G.en(M.acier).cyl([0.90, 0.46, 0], 0.13, 0.15, { axe: 'z' }).en(M.ambre).cyl([0.90, 0.46, 0.17], 0.09, 0.03, { axe: 'z' });
    G.sur(N('gyro' + n)).en(M.orange).cyl([-0.90, 1.27, 0], 0.044, 0.042, { ch: 0.012 });
    G.sur(N('nacelle' + n)).en(M.nuit).boite([0, -0.15, 0], [0.54, 0.055, 0.36], 0.018); for (const x of [-0.54, 0.54]) { G.en(M.ambre).boite([x, 0.06, 0], [0.028, 0.23, 0.13], 0.012); for (const y of [-0.10, 0.22]) G.en(M.usine).cyl([x + Math.sign(x) * 0.02, y, 0.11], 0.034, 0.018, { axe: 'z' }); }
    G.en(M.neon).boite([0, -0.15, 0.363], [0.40, 0.012, 0.004], 0.002); G.en(M.canon); for (const x of [-0.17, 0.17]) G.boite([x, -0.055, 0], [0.085, 0.041, 0.34], 0.006);
    G.sur(N('mi' + n)).en(M.acier); for (const x of [-0.17, 0.17]) G.boite([x, -0.004, 0], [0.070, 0.010, 0.34], 0.004);
    G.sur(N('bout' + n)).en(M.poli); for (const x of [-0.17, 0.17]) G.boite([x, 0.016, 0], [0.056, 0.010, 0.34], 0.004);
    for (const t of [0, 1]) { G.sur(N(`c${n}.${t}`)).marque(200 + t); charge(G, t); }
  }

  // ── le tapis et ses caisses
  convoyeur(F, G, N('tapis'), { x0: -12, x1: 12.4, z: ZT, y: YT, hw: HW, pieds: 2.7, pied0: 0.6 });
  const KS = [-3, -2, -1, 1, 3, 4]; for (const k of KS) for (const t of [0, 1]) { G.sur(N(`b${k}.${t}`)).marque(200 + t); charge(G, t); }
  for (const g of GRUES) { F.sur(0); for (const s of [-1, 1]) { F.en(M.nuit).boite([g.x + s * 0.62, YT + 0.12, ZT + HW + 0.09], [0.045, 0.16, 0.035], 0.012); F.en(M.vert).boite([g.x + s * 0.62, YT + 0.21, ZT + HW + 0.127], [0.016, 0.03, 0.004], 0.002); } } // cellules d'arrêt
  pupitre(F, 3.55, 2.0, -0.1);

  const sol = peindreSol({ rect: [-10, -2.9, 20, 7.2], zones: [[-9.9, ZA - 0.42, 19.8, 0.84, true]], caniveaux: [[-9, 1.95, 18, 0.2]], traces: [[-7, 2.7, 9, 2.9, 0.16]] });
  const FROID = [0.8, 0.9, 1], onde = (s, k, d = 0) => Math.sin((TAU * k * s) / T + d);

  /** Le geste d'un transstockeur, h secondes après le début de la moitié : [x, hauteur de la fourche, sortie]. */
  const geste = (g, demi) => {
    const [a, b] = (demi + g.d) % 2 ? [g.B, g.A] : [g.A, g.B], xa = XC(a[0]), ya = YE(a[1]), xb = XC(b[0]), yb = YE(b[1]), dT = ZT - ZA, dR = ZR - ZA, B = 0.058, J = 0.140;
    return { K: [[0, [g.x, YB + B, 0]], [0.15, [g.x, YB + B, 0]], [0.65, [g.x, YB + B, dT]], [0.95, [g.x, YB + J, dT]], [1.45, [g.x, YB + J, 0]], [2.7, [xa, ya + J, 0]], [3.1, [xa, ya + J, dR]], [3.4, [xa, ya + B, dR]], [3.8, [xa, ya + B, 0]], [5.3, [xb, yb + B, 0]], [5.65, [xb, yb + B, dR]], [5.95, [xb, yb + J, dR]], [6.3, [xb, yb + J, 0]], [7.4, [g.x, YB + J, 0]], [7.8, [g.x, YB + J, dT]], [8.0, [g.x, YB + B, dT]], [8.4, [g.x, YB + B, 0]], [9, [g.x, YB + B, 0]]], xa, ya, xb, yb };
  };

  function pose(s, E) {
    const demi = s < H ? 0 : 1, h = s - demi * H, av = P * souple((h - 8.12) / 0.88);
    E.met(N('tapis'), mat.pos(0, 0, ZT), [0, demi * P + av, HW]);
    for (const g of GRUES) {
      const { K, xa, ya, xb, yb } = geste(g, demi), [x, y, z] = cles(K, h, souple), n = g.k, entre = (demi + g.d) % 2, sort = 1 - entre;
      E.met(N('base' + n), mat.pos(x, 0, ZA), [0.4, 0, 0]).met(N('nacelle' + n), mat.pos(x, y, ZA)).met(N('mi' + n), mat.pos(x, y, ZA + z * 0.5)).met(N('bout' + n), mat.pos(x, y, ZA + z));
      // la caisse qui entre : tapis, fourche, case ; celle qui sort : case, fourche, tapis
      const f = -0.089; E.met(N(`c${n}.${entre}`), h < 0.65 ? mat.pos(g.x, YB, ZT) : h < 3.4 ? mat.pos(x, Math.max(y + f, h < 1 ? YB : h > 3.1 ? ya : 0), ZA + z) : mat.pos(xa, ya, ZR));
      E.met(N(`c${n}.${sort}`), h < 5.65 ? mat.pos(xb, yb, ZR) : h < 8.0 ? mat.pos(x, Math.max(y + f, h < 5.95 ? yb : h > 7.7 ? YB : 0), ZA + z) : mat.pos(g.x + av, YB, ZT));
      E.lampe([x, Math.min(3.1, y + 1.15), ZA + 0.75], 2.2, FROID, 2.5, 0.12);
      const roule = Math.min(1, Math.abs(cles(K, Math.min(9, h + 0.05), souple)[0] - cles(K, Math.max(0, h - 0.05), souple)[0]) * 12), bat = roule * (0.55 + 0.45 * onde(s, 36)); E.met(N('gyro' + n), mat.pos(x, 0, ZA), [0.05 + 0.95 * bat, 0, 0]); E.lampe([x - 0.9, 1.45, ZA + 0.25], 1.1, [1, 0.45, 0.08], 2.2 * bat, 0.4);
    }
    // sur le tapis : l'ordre des caisses change à chaque poste, puisque celle qui sort n'est pas celle qui entre
    for (const k of KS) { const t = (k < 0 ? -k : k < 2 ? k + 1 : k) % 2 ^ demi, x = XS + k * P + av; if (x > -9.8 && x < 11.5) E.met(N(`b${k}.${t}`), mat.pos(x, YB, ZT)); }
    for (const [x, f] of [[-5.6, 1.7], [-1.6, 2.1], [2.4, 2.3], [6.4, 1.9]]) E.lampe([x, 3.5, 0.9], 4.0, FROID, f, 0);
    E.lampe([XS, 2.0, 2.2], 3.2, FROID, 1.0, 0); E.lampe([XS + 2 * P, 2.0, 2.2], 3.2, FROID, 1.3, 0);
  }
  return {
    T, cible: [1.0, 1.40, -0.05], ech: 0.0106, fixe: F.fini(), mobile: G.fini(), sol, neon: [2.344, -2.8], cle: { dir: [-0.42, 0.86, 0.46], col: [3.0, 3.2, 3.5] }, boite: [-9.4, 10.6, 4.6, -3.4, 3.4], teinte: [0.020, 0.030, 0.044], expo: 1.1,
    flaques: new Float32Array([-6.0, 1.0, 2.6, 0.9, -2.0, 1.0, 2.8, 0.95, 1.6, 1.0, 3.0, 1.0, 6.0, 1.0, 3.0, 0.95, 9.0, 0.8, 2.2, 0.8, 0.13, 0, 0, 0]),
    etincelles: new Float32Array(0), fumees: fumees(T, [{ t0: 0, t1: T, n: 30, o: (t, r) => [-6 + 14 * r(), 0.1, 1.2 + r()], v: (t, r) => [(r() - 0.5) * 0.3, 0.05, 0], vie: 3, r0: 0.3, r1: 0.9, monte: 0.03, frein: 1.5, col: [0.40, 0.45, 0.52], a: 0.025 }]), pose,
  };
}
