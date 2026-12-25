// Fusionneur : cinq modules identiques s'arrêtent entre deux gros aimants ; soulevés, serrés, chauffés à blanc, ils n'en font plus
// qu'un, plus gros, qui repart rouge et refroidit sous les buses. Cycle de 8 s.
import { Forge, mat } from './forge.js';
import { convoyeur, mobilier, mur, peindreSol, pupitre } from './hall.js';
import { doux, etincelles, fumees, hasard, mix, ph, souple } from './gestes.js';
import { M } from './matieres.js';

const T = 8, TAU = 2 * Math.PI, X = 0.95, YT = 0.70, HW = 0.52, PAS = 3.6, D = 0.64; // presse, tapis, avance par cycle, écart des modules
const LEVE = 0.24, YA = YT + LEVE + 0.33, ZR = -1.28, HT = 0.34; // lévitation, axe des aimants, retrait, demi-longueur d'une tête
const C0 = 0.40, C1 = 0.60, XB = X + PAS; // allumage, fusion ; poste de refroidissement

const avance = (c) => PAS * (c < 0.12 ? doux(ph(c, -0.18, 0.12)) : c < 0.82 ? 1 : 1 + doux(ph(c, 0.82, 1.12))); // de 0,82 à 1,12
const engage = (c) => souple(ph(c, 0.16, 0.30)) * (1 - souple(ph(c, 0.68, 0.81)));
const serre = (c) => (c < C1 ? ph(c, C0 + 0.01, C1) ** 1.6 : 1);
const recul = (c) => 0.30 * (1 - souple(ph(c, 0.29, 0.36))) + 0.42 * souple(ph(c, 0.645, 0.70)); // jeu entre la tête et la pièce
const haut = (c) => LEVE * souple(ph(c, 0.35, 0.41)) * (1 - souple(ph(c, 0.655, 0.715)));

/** Le module d'origine : une cage d'acier autour d'un cœur. Seul le cœur chauffe ; ses voyants sont une pièce à part. */
function module1(G) {
  G.en(M.canon).boite([0, 0.05, 0], [0.225, 0.05, 0.29], 0.018).boite([0, 0.485, 0], [0.225, 0.035, 0.29], 0.016).boite([0, 0.27, -0.25], [0.19, 0.18, 0.025], 0.01);
  G.en(M.chaud).cyl([0, 0.27, 0.02], 0.168, 0.185); G.en(M.usine); for (const y of [0.165, 0.375]) G.bague([0, y, 0.02], 0.192, 0.155, 0.022, { seg: 28 });
  G.en(M.ambre); for (const x of [-1, 1]) for (const z of [-1, 1]) G.boite([x * 0.197, 0.27, z * 0.258], [0.036, 0.225, 0.036], 0.012);
  G.en(M.acier).cyl([0, 0.545, 0], 0.15, 0.03).cyl([0, 0.59, 0], 0.095, 0.025); G.en(M.poli); for (const x of [-0.16, 0.16]) for (const z of [-0.22, 0.22]) G.cyl([x, 0.525, z], 0.022, 0.010, { seg: 12 });
}
function voyants1(G) { G.en(M.cyan).bague([0, 0.27, 0.02], 0.182, 0.160, 0.014, { seg: 28, ch: 0.003 }).bague([0, 0.618, 0], 0.066, 0.050, 0.006, { seg: 24, ch: 0.002 }).boite([0, 0.055, 0.291], [0.075, 0.011, 0.004], 0.002); }
/** Le module fusionné : même cage, plus large et plus haute, deux cœurs. */
function module2(G) {
  G.en(M.canon).boite([0, 0.07, 0], [0.43, 0.07, 0.36], 0.025).boite([0, 0.70, 0], [0.43, 0.05, 0.36], 0.022).boite([0, 0.38, -0.31], [0.38, 0.27, 0.03], 0.012);
  G.en(M.ambre).boite([0, 0.762, 0], [0.09, 0.018, 0.30], 0.008);
  for (const x of [-0.195, 0.195]) { G.en(M.chaud).cyl([x, 0.38, 0.03], 0.172, 0.26); G.en(M.usine); for (const y of [0.20, 0.32, 0.44, 0.56]) G.bague([x, y, 0.03], 0.194, 0.160, 0.020, { seg: 30 }); G.en(M.acier).cyl([x, 0.775, 0], 0.15, 0.03).cyl([x, 0.815, 0], 0.11, 0.02); }
  for (const x of [-1, 1]) for (const z of [-1, 1]) { G.en(M.usine).boite([x * 0.392, 0.38, z * 0.318], [0.045, 0.30, 0.045], 0.015); G.en(M.ambre).boite([x * 0.392, 0.38, z * 0.318], [0.049, 0.07, 0.049], 0.012); }
}
function voyants2(G) { for (const x of [-0.195, 0.195]) G.en(M.cyan).bague([x, 0.38, 0.03], 0.186, 0.164, 0.018, { seg: 30, ch: 0.003 }).bague([x, 0.838, 0], 0.084, 0.066, 0.007, { seg: 28, ch: 0.002 }); G.boite([0, 0.075, 0.361], [0.17, 0.013, 0.004], 0.002); }

export function fusionneur() {
  const F = new Forge(), G = new Forge(); let np = 1; const noms = {}, P = (n) => (noms[n] ??= np++);
  mur(F, -2.9, { neonY: 2.35, graine: 13, travees: 'abecdabcbd' }); mobilier(F, 'servante', -6.2, -2.2); mobilier(F, 'gaz', 5.1, -2.35); mobilier(F, 'caisses', 7.6, -2.2);
  convoyeur(F, G, P('tapis'), { x0: -12, x1: 12.4, z: 0, y: YT, hw: HW, pieds: 2.3, pied0: 1.2 });
  for (let r = 0; r < 4; r++) for (let i = 0; i < 5; i++) { G.sur(P(`m${r}.${i}`)).marque(20 + i); module1(G); G.sur(P(`v${r}.${i}`)); voyants1(G); }
  for (let k = 0; k < 3; k++) { G.sur(P('f' + k)).marque(33); module2(G); G.sur(P('w' + k)); voyants2(G); }

  // ── les deux aimants : chariot sur rails derrière le tapis, bras qui avance, tête à bobine de cuivre
  F.sur(0); for (const z of [-2.02, -1.42]) { F.en(M.nuit).boite([X, 0.07, z], [3.45, 0.07, 0.10], 0.02); F.en(M.poli).boite([X, 0.155, z], [3.45, 0.018, 0.045], 0.006); for (let x = -3.2; x <= 3.2; x += 0.8) for (const s of [-1, 1]) F.en(M.acier).vis([X + x, 0.02, z + s * 0.14], 0.02); } for (const s of [-1, 1]) F.en(M.ambre).boite([X + s * 3.42, 0.24, -1.72], [0.05, 0.12, 0.42], 0.02);
  for (const s of [-1, 1]) {
    G.sur(P('chariot' + s)).en(M.nuit).boite([0, 0.36, 0], [0.40, 0.18, 0.50], 0.04).boite([0, 0.80, 0], [0.30, 0.32, 0.40], 0.04); G.en(M.acier); for (const x of [-0.27, 0.27]) for (const z of [-0.30, 0.30]) G.cyl([x, 0.215, z], 0.045, 0.05, { axe: 'z' });
    G.en(M.blindage).boite([0, YA, 0], [0.27, 0.27, 0.46], 0.04); G.en(M.ambre).boite([0, YA + 0.30, 0], [0.20, 0.04, 0.42], 0.015); G.en(M.ouies).boite([s * -0.0, 0.80, 0.405], [0.20, 0.17, 0.006], 0.004); G.en(M.danger).boite([0, 0.36, 0.504], [0.36, 0.05, 0.005], 0.003); G.en(M.neon).boite([0, YA + 0.16, 0.465], [0.17, 0.010, 0.005], 0.003); G.en(M.acier).bague([0, YA, 0.48], 0.20, 0.15, 0.04, { axe: 'z' });
    G.en(M.canon).cyl([0, YA + 0.42, -0.12], 0.15, 0.12); for (let k = 0; k < 3; k++) G.en(M.acier).cyl([0, YA + 0.36 + k * 0.05, -0.12], 0.165, 0.008, { ch: 0.003 });
    G.sur(P('bras' + s)).en(M.poli).cyl([0, 0, -0.72], 0.135, 0.62, { axe: 'z' }).en(M.ambre).boite([0, 0, -0.38], [0.22, 0.22, 0.10], 0.04);
    G.sur(P('tete' + s)); G.en(M.canon).cyl([0, 0, 0], 0.30, HT - 0.02, { axe: 'x' }); G.en(M.ambre).cyl([s * (HT - 0.05), 0, 0], 0.43, 0.05, { axe: 'x' }).en(M.acier).couronne([s * HT, 0, 0], 0.34, 10, 0.02, 'x', s);
    G.en(M.bobine).cyl([s * 0.06, 0, 0], 0.40, 0.17, { axe: 'x', ch: 0.03 }); G.en(M.poli).cyl([-s * 0.15, 0, 0], 0.43, 0.03, { axe: 'x' }); G.en(M.usine).tour([-s * 0.26, 0, 0], s > 0 ? [[0, -0.08], [0.25, -0.08], [0.36, 0.02], [0.36, 0.08], [0, 0.08]] : [[0, -0.08], [0.36, -0.08], [0.36, -0.02], [0.25, 0.08], [0, 0.08]], { axe: 'x', seg: 40 });
    G.sur(P('anneau' + s)).en(M.cyan).bague([0, 0, 0], 0.30, 0.268, 0.012, { axe: 'x', seg: 40, ch: 0.003 });
  }
  // ── derrière : l'anneau d'induction et ses condensateurs
  F.sur(0).dans([X, 0, -2.45], () => { F.en(M.nuit).boite([0, 0.16, 0], [0.80, 0.16, 0.30], 0.04); for (const s of [-1, 1]) F.boite([s * 0.62, 0.36, 0], [0.14, 0.22, 0.24], 0.03); F.en(M.danger).boite([0, 0.24, 0.302], [0.74, 0.035, 0.004], 0.002); F.en(M.canon).tore([0, 1.02, 0], 0.84, 0.15, { axe: 'z', seg: 64, n: 14 }); for (let k = 0; k < 16; k++) { const a = (k / 16) * TAU + 0.196; F.dans([0.84 * Math.cos(a), 1.02 + 0.84 * Math.sin(a), 0], [0, 0, a], () => F.en(k % 2 ? M.cuivre : M.acier).bague([0, 0, 0], 0.202, 0.145, k % 2 ? 0.085 : 0.05)); } });
  G.sur(P('coeur')).en(M.cyan).bague([0, 0, 0], 0.690, 0.664, 0.02, { axe: 'z', seg: 64, ch: 0.004 });
  for (const s of [-1, 1]) for (let k = 0; k < 3; k++) F.sur(0).dans([X + s * (1.85 + k * 0.52), 0, -2.52], () => { F.en(M.nuit).boite([0, 0.10, 0], [0.24, 0.10, 0.24], 0.02); F.en(M.clair).cyl([0, 0.70, 0], 0.20, 0.50); F.en(M.acier).cyl([0, 0.24, 0], 0.215, 0.04).cyl([0, 1.18, 0], 0.215, 0.04); F.en(M.ceram).cyl([0, 1.30, 0], 0.07, 0.09); for (let i = 0; i < 3; i++) F.cyl([0, 1.26 + i * 0.05, 0], 0.095, 0.012); F.en(M.cuivre).cyl([0, 1.43, 0], 0.045, 0.045); });
  for (const s of [-1, 1]) { F.en(M.cuivre).tuyau([[X + s * 2.92, 1.46, -2.52], [X + s * 0.80, 1.46, -2.52]], 0.032); }

  // ── le refroidissement : deux arceaux à buses, bac dessous
  F.sur(0); for (const d of [-0.74, 0.74]) { F.en(M.nuit).boite([XB + d, 1.03, -0.86], [0.09, 1.03, 0.11], 0.025); F.en(M.acier).boite([XB + d, 0.02, -0.86], [0.17, 0.02, 0.20], 0.008); F.en(M.nuit).boite([XB + d, 2.02, -0.28], [0.075, 0.075, 0.68], 0.022); F.en(M.ambre).boite([XB + d, 2.02, 0.41], [0.08, 0.08, 0.025], 0.012); F.dans([XB + d, 1.80, -0.60], [-0.78, 0, 0], () => F.en(M.blindage).boite([0, 0, 0], [0.035, 0.24, 0.035], 0.01)); }
  for (const z of [-0.26, 0.10]) { F.en(M.poli).cyl([XB, 1.90, z], 0.042, 0.74, { axe: 'x' }); for (const x of [-0.36, 0, 0.36]) F.en(M.cuivre).tour([XB + x, 1.79, z], [[0, -0.08], [0.085, -0.08], [0.045, 0.07], [0, 0.07]], { seg: 16, ch: 0.004 }); }
  F.en(M.blindage).boite([XB, 0.55, -0.86], [0.66, 0.40, 0.05], 0.02); F.en(M.ambre).boite([XB, 2.02, -0.86], [0.66, 0.05, 0.05], 0.015); F.en(M.neon).boite([XB, 2.02, -0.806], [0.40, 0.012, 0.004], 0.003);
  pupitre(F, -1.9, 1.7, 0.12);

  const sol = peindreSol({ rect: [-10, -2.9, 20, 7.2], zones: [[X - 3.7, -2.35, 7.4, 1.35], [X - 2.1, 0.75, 4.2, 0.7], [XB - 1.05, -1.05, 2.1, 2.1]], caniveaux: [[-7.4, 1.9, 17.4, 0.2]], traces: [[-7, 2.7, 9, 2.9, 0.16]] });
  const FROID = [0.8, 0.9, 1], FEU = [1, 0.55, 0.22], BLANC = [0.75, 0.88, 1], onde = (s, k, d = 0) => Math.sin((TAU * k * s) / T + d);
  const alea = (a, b) => { const v = Math.sin(a * 127.1 + b * 311.7) * 43758.5453; return v - Math.floor(v); };

  /** Un arc : ligne brisée qui change vingt-quatre fois par seconde. */
  function arc(E, s, n, a, b, force, amp) { const t = Math.floor(s * 24) % 192; if (alea(t, n) < 0.30) return; let p = a; for (let k = 1; k <= 5; k++) { const u = k / 5, w = Math.sin(Math.PI * u) * amp, q = k === 5 ? b : [mix(a[0], b[0], u) + (alea(t + k, n + 3) - 0.5) * w * 0.5, mix(a[1], b[1], u) + (alea(t + k, n + 7) - 0.35) * w, mix(a[2], b[2], u) + (alea(t + k, n + 9) - 0.5) * w]; E.trait(p, q, 0.012, BLANC, force * (0.6 + 0.8 * alea(t, n + k))); p = q; } }

  function pose(s, E) {
    const c = s / T, av = avance(c), u = serre(c), h = haut(c), g = engage(c), on = c >= C0 && c < C1 + 0.004;
    E.met(P('tapis'), mat.pos(0, 0, 0), [0, av, HW]);
    const chaud = on ? 0.16 + 0.92 * ph(c, C0, C1 - 0.01) ** 0.8 : 0, d = mix(D, 0.155, u), ex = mix(1, 0.62, u), ey = mix(1, 1.18, u ** 2);
    // les modules : rang 0 sous les aimants, les suivants attendent
    for (let r = 0; r < 4; r++) for (let i = 0; i < 5; i++) {
      const x0 = X - PAS * (r + 1) + av, id = P(`m${r}.${i}`); // au repos (av = PAS), rang 0 au centre
      if (r === 0) { if (c < C1 + 0.004) { const trem = on ? 0.006 * onde(s, 190 + i * 8, i) * (1 - u) : 0; E.met(id, mat.mul(mat.pos(X + (i - 2) * d + (x0 - X), YT + h + trem, 0), mat.ech(ex, ey, 1)), [chaud, 0, 0]).met(P(`v0.${i}`), mat.mul(mat.pos(X + (i - 2) * d + (x0 - X), YT + h + trem, 0), mat.ech(ex, ey, 1)), [on ? 1 - 0.94 * souple(ph(c, C0, C0 + 0.07)) : 1, 0, 0]); } }
      else { const x = x0 + (i - 2) * D; if (x > -9.6) E.met(id, mat.pos(x, YT, 0)).met(P(`v${r}.${i}`), mat.pos(x, YT, 0), [1, 0, 0]); }
    }
    // le module fusionné : au centre, puis sous les buses, puis dehors
    const age = (k) => (c - C1 + k) * T, chauffe = (t) => { const v = t < 3.6 ? mix(1.10, 0.74, ph(t, 0, 3.6)) : mix(0.74, 0, ph(t, 3.6, 7.6) ** 0.7); return v < 0.03 ? 0 : v; };
    const veille = (t) => 0.04 + 0.96 * souple(ph(t, 5.6, 7.4)); // les voyants reviennent quand le module est froid
    if (c >= C1) { const m = mat.mul(mat.pos(X + av - PAS, YT + h, 0), mat.ech(mix(0.90, 1, doux(ph(c, C1, C1 + 0.02))), 1, 1)); E.met(P('f0'), m, [chauffe(age(0)), 0, 0]).met(P('w0'), m, [veille(age(0)), 0, 0]); }
    for (let k = 1; k < 3; k++) { const x = X + PAS * (k - 1) + av; if (x < 11) E.met(P('f' + k), mat.pos(x, YT, 0), [chauffe(age(k)), 0, 0]).met(P('w' + k), mat.pos(x, YT, 0), [veille(age(k)), 0, 0]); }
    // les aimants
    const demi = c < C1 ? 2 * d + 0.225 * ex : 0.42, f = c >= C0 && c < 0.655 ? 1 : 0;
    for (const v of [-1, 1]) {
      const large = 2 * D + 0.225, xt = X + v * (mix(large, demi, c < 0.70 ? 1 : 1 - souple(ph(c, 0.72, 0.92))) + 0.05 + HT + recul(c) * (c < 0.70 ? 1 : 1 - souple(ph(c, 0.72, 0.92)) * 0.286)), z = mix(ZR, 0, g);
      E.met(P('chariot' + v), mat.pos(xt, 0, -1.72)).met(P('bras' + v), mat.pos(xt, YA, z)).met(P('tete' + v), mat.pos(xt, YA, z)).met(P('anneau' + v), mat.pos(xt - v * (HT + 0.004), YA, z), [f ? 1.6 + 0.5 * onde(s, 60) : 0.35, 0, 0]);
      if (on) { const xf = xt - v * (HT + 0.01); for (let k = 0; k < 2; k++) arc(E, s, 20 + v * 3 + k, [xf, YA + 0.22, 0.10 - 0.2 * k], [X + v * (demi - 0.08), YA + 0.24, 0.12 - 0.25 * k], 1.5, 0.14); }
    }
    if (on) for (let i = 0; i < 4; i++) for (let k = 0; k < 2; k++) arc(E, s, 40 + i * 5 + k, [X + (i - 2) * d + 0.06, YT + h + 0.60 * ey, k * 0.16 - 0.04], [X + (i - 1) * d - 0.06, YT + h + 0.60 * ey, k * 0.12 - 0.04], 1.5, 0.30 * (1 - 0.6 * u));
    const ecl = Math.exp(-Math.max(0, c - C1) * T * 5) * (c >= C1 - 0.004 ? 1 : 0), w = on ? 0.75 + 0.25 * onde(s, 77) * onde(s, 53) : 0;
    E.met(P('coeur'), mat.pos(X, 1.02, -2.28), [0.35 + 1.4 * ph(c, 0.30, C0) * (1 - ph(c, 0.64, 0.74)) + 0.4 * w, 0, 0]);
    // lumières
    E.lampe([X, YA + 0.55, 0.55], 3.4, mix3(FEU, BLANC, on ? 0.35 : 0), 1.4 * w + 4.6 * ph(c, C0, C1) * (c < C1 ? 1 : 0) + 11 * ecl); if (c >= C1) E.lampe([X + av - PAS, YA + 0.5, 0.5], 2.2, FEU, 2.6 * (1 - 0.3 * ph(c, C1, 1)), 0.5); else if (c < 0.3) E.lampe([X + av, YA + 0.5, 0.5], 2.2, FEU, 1.8 * (1 - ph(c, 0.05, 0.3)), 0.5);
    E.lampe([X, 3.5, 1.3], 3.6, FROID, 2.6, 0); E.lampe([X - 3.6, 3.1, 1.1], 3.4, FROID, 2.6, 0); E.lampe([X - 7.0, 3.1, 1.1], 3.4, FROID, 2.2, 0); E.lampe([XB, 2.9, 1.2], 3.0, FROID, 1.9, 0); E.lampe([XB + 3.2, 3.0, 1.0], 3.2, FROID, 2.2, 0);
    if (ecl > 0.02) E.halo([X, YA + 0.05, 0.3], 1.5, BLANC, 0.55 * ecl);
    E.chaleur([X, YA + 0.5, 0], 0.7, 0.6 * chaud);
  }
  const mix3 = (a, b, u) => a.map((v, k) => mix(v, b[k], u));
  return {
    T, cible: [1.65, 1.12, -0.05], ech: 0.0106, fixe: F.fini(), mobile: G.fini(), sol, neon: [2.344, -2.8], cle: { dir: [-0.42, 0.86, 0.46], col: [3.0, 3.2, 3.5] }, boite: [-9.4, 10.2, 4.5, -3.4, 3.4], teinte: [0.020, 0.030, 0.044], expo: 1.0,
    flaques: new Float32Array([-6.0, 1.0, 2.6, 0.8, -2.6, 1.0, 2.4, 0.9, X, 1.4, 2.8, 0.95, XB, 1.2, 2.4, 0.9, 8.0, 0.9, 2.4, 0.8, 0.13, 0, 0, 0]),
    etincelles: etincelles(T, [{ t0: C0 * T, t1: C1 * T, n: 420, vie: 0.7, taille: 1.0, force: 1, trainee: 0.030, o: (t, r) => [X + (r() - 0.5) * 2.4 * (1 - 0.7 * ph(t, C0 * T, C1 * T)), YA + 0.25, (r() - 0.3) * 0.5], v: (t, r) => [(r() - 0.5) * 2.6, 1 + 2.4 * r(), (r() - 0.3) * 2.4] },
      { t0: C1 * T, t1: C1 * T + 0.12, n: 420, vie: 1.0, taille: 1.1, force: 1.3, trainee: 0.036, o: (t, r) => [X + (r() - 0.5) * 0.5, YA + (r() - 0.3) * 0.5, 0.25], v: (t, r) => { const a = r() * TAU, v = 1.5 + 4.2 * r(); return [Math.cos(a) * v, 1.4 + Math.sin(a) * v * 0.7, 0.4 + 2.2 * r()]; } }], (x, z) => (Math.abs(z) < HW ? YT : 0)),
    fumees: fumees(T, [{ t0: C1 * T + 0.1, t1: C1 * T + 1.5, n: 34, o: (t, r) => [X + (r() - 0.5) * 0.7, YA + 0.5, (r() - 0.5) * 0.4], v: (t, r) => [(r() - 0.5) * 0.5, 0.8, (r() - 0.5) * 0.4], vie: 2.0, r0: 0.08, r1: 0.55, monte: 0.25, frein: 1.8, col: [0.42, 0.42, 0.44], a: 0.12 },
      { t0: 0.13 * T, t1: 0.80 * T, n: 170, o: (t, r) => [XB + (Math.floor(r() * 3) - 1) * 0.36, 1.70, r() > 0.5 ? 0.10 : -0.26], v: (t, r) => [(r() - 0.5) * 0.5, -1.9, (r() - 0.45) * 0.8], vie: 1.2, r0: 0.05, r1: 0.50, monte: 0.10, frein: 2.0, col: [0.60, 0.67, 0.74], a: 0.24 }]), pose,
  };
}
