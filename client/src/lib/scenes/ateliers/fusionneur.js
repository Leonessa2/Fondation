// Fusionneur : la presse à cinq enclumes. Un bras prend une plaque au distributeur et la loge au centre d'une table tournante ; l'autre pose cinq
// batteries identiques autour ; cinq vérins en étoile les poussent sur la plaque ; une seconde plaque s'enfile par-dessus et la presse soude le
// tout. Il n'en reste qu'une, de génération supérieure, sortie encore rouge. Cycle de 25,5 s. (Règle du jeu : cinq équipements identiques en font un.)
import { Forge, mat, v3 } from './forge.js';
import { brasRobot, convoyeur, mobilier, mur, peindreSol, pupitre } from './hall.js';
import { clesPolaires, etincelles, fumees, mix, ph, souple } from './gestes.js';
import { coulee } from './embleme.js';
import { M } from './matieres.js';

const T = 25.5, TAU = 2 * Math.PI, C = [1.35, 0, -0.35], YT = 0.62, YE = 0.92; // le cycle ; centre de la presse, dessus de la table, axe des vérins
const RN = 0.85, RC = 0.257, RI = 0.155, LOIN = 1.30; // rayon des nids, rayon où les cinq se touchent, rayon d'une pièce, tête au repos
const YC = 0.70, XP = -1.15, DP = 0.54, XS = 4.30, DS = 1.80; // tapis ; prise et écart des pièces ; dépôt et écart des sorties (par cycle, les tapis avancent d'un multiple de 0,9 : la boucle ne se voit pas)
const POSE = 2.5, t0 = (i) => 2.95 + POSE * i, FER0 = 18.1, FLASH = 20.1; // un chargement ; début de la soudure ; sa fin
const MAG = [1.95, 0.55, -2.16], MAB = [1.95, 1.01, -2.16], EB = 0.06; // plaque du haut, plaque du bas en attente au distributeur ; épaisseur de celle du bas
const angle = (k) => Math.PI + (k * TAU) / 5, pol = (a, r, y = 0) => [C[0] + r * Math.cos(a), y, C[2] + r * Math.sin(a)];
const tour = (s) => { let n = 0; for (let i = 0; i < 5; i++) n += souple((s - t0(i) - 1.78) / 0.62); return n; };

/** La pièce d'origine : une cartouche d'acier, ceinturée, avec son bouton de prise. */
function piece1(G) {
  G.en(M.canon).cyl([0, 0.030, 0], 0.158, 0.030, { seg: 36 }); G.en(M.chaud).cyl([0, 0.225, 0], 0.142, 0.165, { seg: 36 }); G.en(M.usine); for (const y of [0.115, 0.335]) G.bague([0, y, 0], 0.156, 0.130, 0.018, { seg: 36 });
  for (let k = 0; k < 4; k++) G.dans([0, 0.225, 0], [0, (k / 4) * TAU + 0.785, 0], () => G.en(M.canon).boite([0, 0, 0.142], [0.022, 0.092, 0.012], 0.005)); G.en(M.ambre).bague([0, 0.405, 0], 0.158, 0.10, 0.024, { seg: 36 }); G.en(M.acier).cyl([0, 0.415, 0], 0.105, 0.030, { seg: 28 }).cyl([0, 0.475, 0], 0.030, 0.035).en(M.poli).cyl([0, 0.520, 0], 0.055, 0.020, { seg: 24 });
}
function lueur1(G) { G.en(M.cyan).bague([0, 0.225, 0], 0.149, 0.130, 0.012, { seg: 36, ch: 0.003 }); }
/** La plaque qui réunit les cinq : percée pour leurs boutons, cinq tirants qui descendent entre elles, un bouton pour le bras. */
function plaque(G) {
  G.en(M.usine).cyl([0, 0.475, 0], 0.425, 0.025, { seg: 60 }).en(M.ambre).bague([0, 0.472, 0], 0.445, 0.405, 0.036, { seg: 60 }); G.en(M.canon).cyl([0, 0.520, 0], 0.145, 0.022, { seg: 40 }).en(M.acier).couronne([0, 0.542, 0], 0.115, 10, 0.011).cyl([0, 0.595, 0], 0.036, 0.055).en(M.poli).cyl([0, 0.660, 0], 0.062, 0.022, { seg: 24 });
  for (let k = 0; k < 5; k++) { G.dans([0, 0, 0], [0, -angle(k), 0], () => G.en(M.chaud).bague([RC, 0.508, 0], 0.092, 0.060, 0.014, { seg: 28 })); G.dans([0, 0, 0], [0, -angle(k + 0.5), 0], () => { G.en(M.acier).cyl([0.345, 0.215, 0], 0.022, 0.245, { seg: 16 }).cyl([0.345, 0.512, 0], 0.034, 0.014, { seg: 6 }); }); }
}
/** La plaque du dessous : cinq prises pour les tirants, et au centre l'axe par où le bras la tient. */
function socle(G) {
  G.en(M.usine).cyl([0, -0.030, 0], 0.415, 0.029, { seg: 60 }).en(M.ambre).bague([0, -0.030, 0], 0.445, 0.405, 0.030, { seg: 60 }); G.en(M.acier).cyl([0, 0.075, 0], 0.036, 0.080).en(M.poli).cyl([0, 0.180, 0], 0.062, 0.026, { seg: 24 });
  for (let k = 0; k < 5; k++) G.dans([0, 0, 0], [0, -angle(k + 0.5), 0], () => G.en(M.chaud).bague([0.345, 0.004, 0], 0.040, 0.023, 0.010, { seg: 20 }));
}
function lueurP(G) { G.en(M.cyan).bague([0, 0.503, 0], 0.395, 0.378, 0.005, { seg: 60, ch: 0.002 }); for (let k = 0; k < 5; k++) G.dans([0, 0, 0], [0, -angle(k + 0.5), 0], () => G.boite([0.367, 0.25, 0], [0.004, 0.15, 0.009], 0.003)); }
/** La pièce fusionnée : les cinq batteries, serrées entre leurs deux plaques. */
const cinq = (G, fn) => { for (let k = 0; k < 5; k++) { const a = angle(k); G.dans([RC * Math.cos(a), 0, RC * Math.sin(a)], [0, -a, 0], () => fn(G)); } };
function piece2(G) { socle(G); cinq(G, piece1); plaque(G); }
function lueur2(G) { cinq(G, lueur1); lueurP(G); }

export function fusionneur() {
  const F = new Forge(), G = new Forge(); let np = 1; const noms = {}, P = (n) => (noms[n] ??= np++);
  mur(F, -2.9, { neonY: 2.35, graine: 13, travees: 'abecdaacbd' }); coulee(F, [3.90, 1.50, -2.90], 0.27, M.blindage); mobilier(F, 'servante', -6.2, -2.2); mobilier(F, 'gaz', -3.1, -2.35); mobilier(F, 'caisses', 7.6, -2.2);
  convoyeur(F, G, P('tapis'), { x0: -12, x1: XP + 0.42, z: C[2], y: YC, hw: 0.30, pieds: 1.5, pied0: 1.0, bout: [false, true] }); convoyeur(F, G, P('sortie'), { x0: XS - 0.62, x1: 12.4, z: C[2], y: YC, hw: 0.52, pieds: 2.0, pied0: 0.8, bout: [true, false] });

  // ── le bâti : une dalle ronde, la table et l'enclume du centre
  F.sur(0).dans([C[0], 0, C[2]], () => {
    F.en(M.acier).cyl([0, 0.045, 0], 2.12, 0.045, { seg: 80 }).couronne([0, 0.09, 0], 2.02, 30, 0.026); F.en(M.danger).bague([0, 0.095, 0], 1.95, 1.84, 0.006, { seg: 80, ch: 0.002 });
    F.en(M.nuit).cyl([0, 0.27, 0], 0.98, 0.18, { seg: 64, r2: 0.92 }).en(M.canon).cyl([0, 0.47, 0], 0.80, 0.04, { seg: 56 }); F.en(M.neon).bague([0, 0.482, 0], 0.93, 0.915, 0.008, { seg: 64, ch: 0.002 });
  });
  // la table tourne : un plateau rainuré, cinq coulisses polies, cinq nids
  G.sur(P('table')).en(M.blindage).bague([0, -0.045, 0], 1.10, 0.470, 0.045, { seg: 72 }).en(M.canon).cyl([0, -0.082, 0], 0.475, 0.012, { seg: 56 }).en(M.ambre).bague([0, -0.040, 0], 1.115, 1.06, 0.030, { seg: 72 }); G.en(M.canon).bague([0, 0.002, 0], 0.52, 0.470, 0.004, { seg: 48, ch: 0.002 });
  for (let k = 0; k < 5; k++) G.dans([0, 0, 0], [0, -angle(k), 0], () => { for (const z of [-0.105, 0.105]) G.en(M.poli).boite([0.7675, 0.004, z], [0.2475, 0.006, 0.016], 0.003); G.en(M.canon).boite([0.7675, 0.001, 0], [0.2475, 0.003, 0.070], 0.002); G.en(M.cyan).boite([1.045, 0.004, 0], [0.012, 0.004, 0.10], 0.002); });
  for (let k = 0; k < 5; k++) G.dans([0, 0, 0], [0, -angle(k + 0.5), 0], () => { G.en(M.acier).cyl([0.86, 0.006, 0], 0.055, 0.010, { seg: 20 }).boite([0.62, 0.003, 0], [0.06, 0.004, 0.09], 0.002); });

  // ── cinq vérins en étoile, liés par un anneau de réaction
  for (let k = 0; k < 5; k++) {
    F.sur(0).dans([C[0], 0, C[2]], [0, -angle(k), 0], () => {
      F.en(M.nuit).boite([1.70, 0.40, 0], [0.30, 0.32, 0.23], 0.035).boite([1.72, YE, 0], [0.30, 0.25, 0.27], 0.045); F.en(M.ambre).boite([1.72, YE + 0.255, 0], [0.24, 0.022, 0.21], 0.010); F.en(M.canon).cyl([1.40, YE, 0], 0.205, 0.05, { axe: 'x', seg: 36 }).cyl([2.06, YE, 0], 0.185, 0.06, { axe: 'x', seg: 36 }); F.en(M.acier).couronne([2.12, YE, 0], 0.135, 8, 0.018, 'x', 1);
      F.en(M.danger).boite([1.70, 0.17, 0.232], [0.28, 0.040, 0.004], 0.002).boite([1.70, 0.17, -0.232], [0.28, 0.040, 0.004], 0.002); for (const z of [-1, 1]) { F.en(M.ouies).boite([1.72, YE, z * 0.272], [0.17, 0.10, 0.005], 0.003); F.en(M.neon).boite([1.72, YE + 0.175, z * 0.272], [0.17, 0.008, 0.004], 0.003); }
      F.en(M.poli).tuyau([[1.52, YE + 0.24, 0.12], [1.52, YE + 0.36, 0.12], [1.92, YE + 0.36, 0.12], [1.92, YE + 0.24, 0.12]], 0.022);
    });
    F.dans([C[0], 0, C[2]], [0, -angle(k + 0.5), 0], () => { F.en(M.blindage).boite([1.40, 0.30, 0], [0.085, 0.13, 0.72], 0.03); F.en(M.acier).vis([1.40, 0.43, 0.45], 0.026).vis([1.40, 0.43, -0.45], 0.026); });
    // la tige et sa tête : bobine d'induction, mors creusé à la forme de la pièce
    G.sur(P('tete' + k)).en(M.poli).cyl([0.45, 0, 0], 0.105, 0.36, { axe: 'x', seg: 28 }); G.en(M.ambre).cyl([0.235, 0, 0], 0.200, 0.022, { axe: 'x', seg: 36 }); G.en(M.bobine).cyl([0.150, 0, 0], 0.175, 0.062, { axe: 'x', seg: 36 }); G.en(M.poli).cyl([0.075, 0, 0], 0.190, 0.014, { axe: 'x', seg: 36 }); G.en(M.usine).boite([0.035, 0, 0], [0.035, 0.124, 0.125], 0.014); for (const z of [-1, 1]) G.boite([-0.012, 0, z * 0.112], [0.030, 0.118, 0.022], 0.010);
    G.sur(P('feu' + k)).en(M.cyan).bague([0.093, 0, 0], 0.196, 0.178, 0.006, { axe: 'x', seg: 36, ch: 0.002 });
  }

  // ── les pièces : la file du tapis, les cinq de la table, celles qui sortent
  for (let i = 0; i < 24; i++) { G.sur(P('p' + i)).marque(20); piece1(G); G.sur(P('l' + i)); lueur1(G); }
  for (let i = 0; i < 4; i++) { G.sur(P('q' + i)).marque(20); piece2(G); G.sur(P('m' + i)); lueur2(G); }

  for (const n of ['A', 'B']) { G.sur(P('so' + n)).marque(20); socle(G); } G.sur(P('pl')).marque(20); plaque(G); G.sur(P('pg')); lueurP(G);
  // le distributeur : un puits d'où un piston monte les plaques, celle du bas puis celle du haut
  F.sur(0).dans([MAG[0], 0, MAG[2]], () => { F.en(M.nuit).bague([0, 0.50, 0], 0.54, 0.462, 0.45, { seg: 56 }); F.en(M.ambre).bague([0, 0.955, 0], 0.555, 0.468, 0.030, { seg: 56 }); F.en(M.acier).bague([0, 0.10, 0], 0.60, 0.50, 0.055, { seg: 56 }); F.en(M.neon).boite([0, 0.72, 0.540], [0.12, 0.008, 0.006], 0.003); F.en(M.ouies).boite([0, 0.42, 0.532], [0.13, 0.15, 0.010], 0.004); });
  G.sur(P('piston')).en(M.canon).cyl([0, 0, 0], 0.445, 0.022, { seg: 48 }).en(M.poli).cyl([0, -0.30, 0], 0.08, 0.28);
  // ── les deux bras
  const BA = [-0.62, 0, -2.22], BB = [3.15, 0, -2.28], brasA = brasRobot(F, G, P, 'a', BA), brasB = brasRobot(F, G, P, 'b', BB, { L1: 1.65, L2: 1.55 });
  for (const [n, e] of [['A', 1], ['B', 1.15]]) { G.sur(P('main' + n)).en(M.canon).cyl([0, -0.155, 0], 0.075 * e, 0.045).en(M.ambre).boite([0, -0.195, 0], [0.135 * e, 0.024, 0.055], 0.010); for (const q of [-1, 1]) G.sur(P('doigt' + n + q)).en(M.acier).boite([0, -0.265, 0], [0.016, 0.062, 0.044], 0.006).en(M.poli).boite([-q * 0.016, -0.322, 0], [0.020, 0.012, 0.040], 0.004); }
  // ── derrière : les condensateurs qui nourrissent les bobines
  for (let k = 0; k < 2; k++) F.sur(0).dans([-2.12 + k * 0.50, 0, -2.58], () => { F.en(M.nuit).boite([0, 0.10, 0], [0.24, 0.10, 0.22], 0.02); F.en(M.clair).cyl([0, 0.80, 0], 0.19, 0.60); F.en(M.acier).cyl([0, 0.24, 0], 0.205, 0.04).cyl([0, 1.38, 0], 0.205, 0.04); F.en(M.ceram).cyl([0, 1.50, 0], 0.07, 0.09); for (let i = 0; i < 3; i++) F.cyl([0, 1.46 + i * 0.05, 0], 0.095, 0.012); F.en(M.cuivre).cyl([0, 1.63, 0], 0.045, 0.045); }); F.en(M.cuivre).tuyau([[-2.12, 1.66, -2.58], [-1.62, 1.66, -2.58]], 0.030);
  pupitre(F, -1.75, 1.55, 0.12);

  // ── le ballet
  const PR = 0.520 + 0.322, PQ = 0.660 + 0.322, prise = [XP, YC + PR, C[2]], nid = [C[0] - RN, YT + PR, C[2]], RA = [-0.75, 2.45, -1.15], RB = [3.55, 2.60, -1.15], haut = (p, h) => [p[0], p[1] + h, p[2]];
  const KA = [[0, haut(prise, 0.78)]]; for (let i = 0; i < 5; i++) { const t = t0(i); KA.push([t, haut(prise, 0.05)], [t + 0.12, prise], [t + 0.26, prise], [t + 0.58, haut(prise, 0.78)], [t + 1.24, haut(nid, 0.68)], [t + 1.52, nid], [t + 1.64, nid], [t + 1.88, haut(nid, 0.62)]); } KA.push([t0(4) + 2.5, RA], [24.4, RA], [T, haut(prise, 0.78)]);
  const sortie = [C[0], YT + PQ, C[2]], mag = [MAG[0], MAG[1] + PQ, MAG[2]], depot = [XS, YC + EB + PQ, C[2]], PB = 0.180 + 0.322, magB = [MAB[0], MAB[1] + PB, MAB[2]], fond = [C[0], YT + PB, C[2]], KB = [[0, haut(magB, 0.50)], [0.45, haut(magB, 0.10)], [0.60, magB], [0.74, magB], [1.25, haut(magB, 0.50)], [2.35, haut(fond, 0.62)], [2.90, fond], [3.04, fond], [3.40, haut(fond, 0.55)], [4.40, RB], [12.7, RB], [13.5, haut(mag, 0.30)], [13.8, mag], [13.95, mag], [14.6, haut(mag, 0.85)], [16, haut(sortie, 0.64)], [16.85, haut(sortie, 0.60)], [17.45, sortie], [17.85, sortie], [18.15, haut(sortie, 0.35)], [18.9, RB], [20.8, RB], [21.5, haut(sortie, 0.30)], [21.85, sortie], [22, sortie], [22.35, haut(sortie, 0.40)], [22.85, [3.05, 2.50, -0.12]], [23.4, haut(depot, 0.50)], [23.75, depot], [23.9, depot], [24.2, haut(depot, 0.35)], [T, haut(magB, 0.50)]];
  const gA = clesPolaires(BA, KA), gB = clesPolaires(BB, KB), serre = (s, a, b) => souple((s - a) / 0.12) * (1 - souple((s - b) / 0.12));
  const pousse = (s) => souple(ph(s, 15.65, 16.75)); // avance des pièces vers le centre
  const rho = (s) => mix(RN, RC, pousse(s)), tete = (s) => { const contact = rho(s) + RI + 0.012; return mix(LOIN, contact, souple(ph(s, 15.05, 15.65)) * (1 - souple(ph(s, 20.55, 21.2)))); };
  const chaleur = (s) => 0.10 + 0.95 * ph(s, FER0, FLASH - 0.1) ** 0.85, chauffe = (t) => { const v = t < 3 ? mix(1.10, 0.80, t / 3) : mix(0.80, 0, ph(t, 3, 17) ** 0.7); return v < 0.03 ? 0 : v; };

  const sol = peindreSol({ rect: [-10, -2.9, 20, 7.2], zones: [], caniveaux: [[-7.4, 2.05, 17.4, 0.2]], traces: [[-7, 2.8, 9, 3.0, 0.16]] });
  const FROID = [0.8, 0.9, 1], FEU = [1, 0.50, 0.18], BLANC = [0.75, 0.88, 1], RIEN = mat.ech(0, 0, 0), onde = (s, k, d = 0) => Math.sin((TAU * k * s) / T + d), alea = (a, b) => { const v = Math.sin(a * 127.1 + b * 311.7) * 43758.5453; return v - Math.floor(v); };
  function arc(E, s, n, a, b, force, amp) { const t = Math.floor(s * 24) % 432; if (alea(t, n) < 0.45) return; let p = a; for (let k = 1; k <= 4; k++) { const u = k / 4, w = Math.sin(Math.PI * u) * amp, q = k === 4 ? b : [mix(a[0], b[0], u) + (alea(t + k, n + 3) - 0.5) * w, mix(a[1], b[1], u) + (alea(t + k, n + 7) - 0.3) * w, mix(a[2], b[2], u) + (alea(t + k, n + 9) - 0.5) * w]; E.trait(p, q, 0.011, BLANC, force * (0.6 + 0.8 * alea(t, n + k))); p = q; } }

  function pose(s, E) {
    const on = s >= FER0 && s < FLASH, ch = on ? chaleur(s) : 0, ro = tour(s), trem = on ? 0.004 * onde(s, 420) : 0;
    E.met(P('table'), mat.mul(mat.pos(C[0], YT, C[2]), mat.ry((-ro * TAU) / 5)));
    // le bras de chargement et ses cinq pièces
    const WA = gA(s, souple); const ra = brasA(E, WA, 0); E.met(P('mainA'), ra.mw); let gr = 0; for (let i = 0; i < 5; i++) gr = Math.max(gr, serre(s, t0(i) + 0.12, t0(i) + 1.54)); for (const q of [-1, 1]) E.met(P('doigtA' + q), mat.mul(ra.mw, mat.pos(q * mix(0.112, 0.074, gr), 0, 0)));
    const pose1 = (i, m, q, l) => E.met(P('p' + i), m, [q, 0, 0]).met(P('l' + i), m, [l, 0, 0]);
    let pris = 0; for (let i = 0; i < 5; i++) { const t = t0(i); if (s >= t + 0.26) pris++;
      if (s >= FLASH) { pose1(i, RIEN, 0, 0); continue; } if (s < t + 0.26) { pose1(i, RIEN, 0, 0); continue; }
      if (s < t + 1.58) pose1(i, mat.pos(WA[0], WA[1] - PR, WA[2]), 0, 1);
      else { const a = Math.PI + ((ro - i) * TAU) / 5; pose1(i, mat.mul(mat.pos(...pol(a, rho(s), YT + trem)), mat.ry(-a)), ch, on ? 1 - 0.95 * ph(s, FER0, FER0 + 0.5) : 1); } }
    // la file : elle avance d'une place après chaque prise
    let av = 0; for (let i = 0; i < 5; i++) av += souple((s - t0(i) - 0.62) / 0.75); E.met(P('tapis'), mat.pos(0, 0, 0), [0, av * DP, 0.30]);
    for (let j = 0; j < 19; j++) { const x = XP - (j - av) * DP, m = j < pris ? RIEN : mat.pos(x, YC, C[2]); pose1(5 + j, m, 0, 1); }
    // les vérins
    for (let k = 0; k < 5; k++) { const a = angle(k), m = mat.mul(mat.pos(...pol(a, tete(s), YE + trem)), mat.ry(-a)); E.met(P('tete' + k), m).met(P('feu' + k), m, [on ? 1.5 + 0.5 * onde(s, 150) : 0.30, 0, 0]);
      if (on && s < FLASH - 0.05) { arc(E, s, 20 + k, pol(a, tete(s) + 0.08, YE + 0.18), pol(a, 0.44, YT + 0.49), 1.4, 0.14); arc(E, s, 50 + k, pol(a, RC, YT + 0.54), pol(angle(k + 1), RC, YT + 0.54), 1.4, 0.16); } }
    // la pièce fusionnée : au centre, soulevée, sortie, puis elle refroidit en chemin
    const WB = gB(s, souple); const rb = brasB(E, WB, 0), gb = Math.max(serre(s, 0.62, 2.95), serre(s, 13.82, 17.76), serre(s, 21.87, 23.78)); E.met(P('mainB'), rb.mw); for (const q of [-1, 1]) E.met(P('doigtB' + q), mat.mul(rb.mw, mat.pos(q * mix(0.125, 0.081, gb), 0, 0)));
    const pose2 = (i, m, t) => { const c = m === RIEN ? 0 : chauffe(t); E.met(P('q' + i), m, [c, 0, 0]).met(P('m' + i), m, [0.04 + 0.96 * souple(ph(t, 11, 17)), 0, 0]); };
    pose2(0, s < FLASH ? RIEN : s < 21.92 ? mat.pos(C[0], YT, C[2]) : s < 23.82 ? mat.pos(WB[0], WB[1] - PQ, WB[2]) : mat.pos(XS, YC + EB, C[2]), s - FLASH);
    const as = DS * souple(ph(s, 5.0, 7.2)); E.met(P('sortie'), mat.pos(0, 0, 0), [0, as, 0.52]); for (let k = 1; k < 4; k++) { const x = XS + DS * (k - 1) + as; pose2(k, x < 11 ? mat.pos(x, YC + EB, C[2]) : RIEN, s - FLASH + k * T); }
    // les plaques : le piston monte celle du bas, puis celle du haut, puis la suivante du bas ; hors de vue, au fond du puits, il change de charge
    const HB = MAB[1] - EB - 0.022, HP = MAG[1] - 0.052, BAS = -0.22, yp = s < 1.4 ? HB : s < 2.7 ? mix(HB, BAS, souple(ph(s, 1.4, 2.7))) : s < 14.7 ? mix(BAS, HP, souple(ph(s, 2.8, 4.6))) : s < 15.9 ? mix(HP, BAS, souple(ph(s, 14.7, 15.8))) : mix(BAS, HB, souple(ph(s, 16.7, 18.9)));
    E.met(P('piston'), mat.pos(MAG[0], yp, MAG[2])); const auPuits = (h) => mat.pos(MAG[0], yp + h, MAG[2]);
    E.met(P('soA'), s >= FLASH ? RIEN : s < 0.67 ? auPuits(EB + 0.022) : s < 2.97 ? mat.pos(WB[0], WB[1] - PB, WB[2]) : mat.mul(mat.pos(C[0], YT + trem, C[2]), mat.ry((-ro * TAU) / 5)), [ch, 0, 0]).met(P('soB'), s < 15.9 ? RIEN : auPuits(EB + 0.022), [0, 0, 0]);
    const pq = s < 2.75 || s >= FLASH ? RIEN : s < 13.88 ? auPuits(0.052) : s < 17.8 ? mat.pos(WB[0], WB[1] - PQ, WB[2]) : mat.pos(C[0], YT + trem, C[2]); E.met(P('pl'), pq, [ch, 0, 0]).met(P('pg'), pq, [0.04, 0, 0]);
    // lumières
    const ecl = s >= FLASH ? Math.exp(-(s - FLASH) * 5) : 0, w = on ? 0.75 + 0.25 * onde(s, 170) * onde(s, 117) : 0;
    E.lampe([C[0], YT + 1.05, C[2] + 0.30], 3.0, FEU, (0.5 * w + 6.0 * ph(s, FER0, FLASH) ** 1.3) * (on ? 1 : 0) + 8.5 * ecl, 0.6); if (s >= FLASH) { const p = s < 21.92 ? [C[0], YT, C[2]] : s < 23.82 ? [WB[0], WB[1] - PQ, WB[2]] : [XS, YC, C[2]]; E.lampe([p[0], p[1] + 0.75, p[2] + 0.45], 2.2, FEU, 3.6 * chauffe(s - FLASH), 0.4); } else E.lampe([XS + as, YC + 0.75, C[2] + 0.45], 2.2, FEU, 3.6 * chauffe(s - FLASH + T), 0.4);
    E.lampe([C[0], 3.4, 1.2], 3.5, FROID, 3.2, 0.03); E.lampe([C[0] - 2.6, 2.9, 1.0], 3.0, FROID, 2.7, 0); E.lampe([-4.8, 3.0, 1.0], 3.2, FROID, 2.0, 0); E.lampe([5.2, 3.0, 1.0], 3.3, FROID, 2.3, 0);
    if (ecl > 0.02) E.halo([C[0], YT + 0.45, C[2] + 0.2], 1.1, BLANC, 0.28 * ecl); E.chaleur([C[0], YT + 0.9, C[2]], 0.7, 0.6 * ch + 0.5 * ecl);
  }
  const bord = (x, z) => (Math.hypot(x - C[0], z - C[2]) < 1.1 ? YT : 0);
  return {
    T, cible: [1.42, 1.14, -0.05], ech: 0.0096, fixe: F.fini(), mobile: G.fini(), sol, neon: [2.344, -2.8], cle: { dir: [-0.42, 0.86, 0.46], col: [3.0, 3.2, 3.5] }, boite: [-8.8, 10.0, 3.8, -3.4, 3.4], teinte: [0.020, 0.030, 0.044], expo: 1.02,
    flaques: new Float32Array([-5.0, 1.2, 2.4, 0.8, -1.8, 1.2, 2.2, 0.8, C[0], 0.6, 3.0, 1.0, 5.0, 1.2, 2.4, 0.8, 8.0, 0.9, 2.4, 0.7, 0.13, 0, 0, 0]),
    etincelles: etincelles(T, [{ t0: FER0 + 0.3, t1: FLASH, n: 320, vie: 0.7, taille: 0.75, force: 0.4, trainee: 0.028, o: (t, r) => { const a = angle(Math.floor(r() * 5)), b = r() * TAU, q = pol(a, RC, YT + 0.53); return [q[0] + Math.cos(b) * 0.09, q[1], q[2] + Math.sin(b) * 0.09]; }, v: (t, r) => [(r() - 0.5) * 2.2, 1 + 2.2 * r(), (r() - 0.4) * 2.2] },
      { t0: FLASH, t1: FLASH + 0.12, n: 240, vie: 1.0, taille: 0.9, force: 0.6, trainee: 0.036, o: (t, r) => { const a = r() * TAU; return pol(a, 0.40, YT + 0.30 + 0.25 * r()); }, v: (t, r) => { const a = r() * TAU, v = 1.4 + 3.4 * r(); return [Math.cos(a) * v, 1.2 + 2.6 * r(), Math.sin(a) * v]; } }], bord),
    fumees: fumees(T, [{ t0: FLASH + 0.1, t1: FLASH + 1.6, n: 34, o: (t, r) => pol(r() * TAU, 0.35 * r(), YT + 0.6), v: (t, r) => [(r() - 0.5) * 0.4, 0.8, (r() - 0.5) * 0.4], vie: 2.0, r0: 0.08, r1: 0.50, monte: 0.25, frein: 1.8, col: [0.42, 0.42, 0.44], a: 0.13 },
      ...[0, 1, 2, 3, 4].map((k) => ({ t0: FLASH + 0.5, t1: FLASH + 1.1, n: 9, o: () => pol(angle(k), 1.36, YE + 0.2), v: (t, r) => [(r() - 0.5) * 0.5, 0.6 + 0.4 * r(), (r() - 0.5) * 0.5], vie: 1.2, r0: 0.04, r1: 0.26, monte: 0.15, frein: 2.2, col: [0.60, 0.67, 0.74], a: 0.20 }))]), pose,
  };
}
