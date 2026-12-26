// Façonneuse : le lingot froid entre dans l'inducteur et rougit, la scie le refend dans sa longueur, la presse frappe deux fois,
// les deux plaques repartent. La ligne avance d'un poste à la fois : tout bouge avec le tapis, et les trois postes travaillent
// en même temps. Cycle de 7 s ; la pièce d'un poste finit exactement là où celle du poste suivant commence.
import { Forge, mat, v3 } from './forge.js';
import { convoyeur, mobilier, mur, peindreSol } from './hall.js';
import { cl, doux, etincelles, fumees, mix, ph, souple } from './gestes.js';
import { coulee } from './embleme.js';
import { LINGOT } from './fonderie.js';
import { M } from './matieres.js';

const T = 7, PAS = 4.5, AV = 1.6, YT = 0.9, FOUR = -4.5, SCIE = 0, PRESSE = 4.5, RL = 0.56, YL = 0.872 + RL;
const FRAPPES = [2.35, 3.35], EPAIS = [LINGOT.h, 0.19, 0.09], LL = 0.39, LW = 0.205; // le lingot de la Fonderie, au centimètre près
/** La plaque sous la presse : ce que l'épaisseur perd, la largeur puis la longueur le gagnent (volume constant). */
const VOL = (2 * LL * 2 * LW * LINGOT.h) / 2, largeur = (e) => mix(LW / 2, 0.215, cl((EPAIS[0] - e) / (EPAIS[0] - EPAIS[1]))), longueur = (e) => VOL / (e * 4 * largeur(e));
const TRAVEE = [[1, 0, 0], [0, 1, 0]];

const avance = (s) => souple(s / AV);
/** Le chariot de la scie : descend à gauche du lingot, le parcourt en coupant, remonte, revient. */
const C0 = 2.0, C1 = 4.7, XS = 1.10;
const scieX = (s) => (s < C0 ? -XS : s < C1 ? mix(-XS, XS, ph(s, C0, C1) * 0.92 + 0.08 * doux(ph(s, C0, C1))) : s < 5.0 ? XS : mix(XS, -XS, souple(ph(s, 5.0, 6.7))));
const scieY = (s) => YL + 0.62 * (s < 1.5 ? 1 : s < 1.95 ? 1 - doux(ph(s, 1.5, 1.95)) : s < C1 + 0.02 ? 0 : doux(ph(s, C1 + 0.02, 5.1)));
/** La dent qui sort du métal : l'arrière de la lame, au ras du dessus ; avant que la lame soit engagée, le bout du lingot. */
const CORDE = 0.53, sortie = (s) => Math.max(-LL - 0.01, scieX(s) - CORDE);
const coupe = (s) => scieX(s) + CORDE > -LL + 0.02 && scieX(s) - CORDE < LL - 0.02 && s > C0 && s < C1;
/** Hauteur du dessous du coulisseau. */
function coulisseau(s) {
  const haut = 2.02, [a, b] = FRAPPES;
  if (s < a - 0.32) return haut; if (s < a) return mix(haut, YT + EPAIS[0], ((s - a + 0.32) / 0.32) ** 2);
  if (s < a + 0.07) return YT + mix(EPAIS[0], EPAIS[1], (s - a) / 0.07); if (s < a + 0.2) return YT + EPAIS[1]; if (s < b - 0.24) return YT + EPAIS[1] + 0.62 * doux(ph(s, a + 0.2, b - 0.4));
  if (s < b) return mix(YT + EPAIS[1] + 0.62, YT + EPAIS[1], ((s - b + 0.24) / 0.24) ** 2); if (s < b + 0.07) return YT + mix(EPAIS[1], EPAIS[2], (s - b) / 0.07);
  if (s < b + 0.42) return YT + EPAIS[2]; return mix(YT + EPAIS[2], haut, souple(ph(s, b + 0.42, b + 1.7)));
}
const epaisseur = (s) => { const [a, b] = FRAPPES; return s < a ? EPAIS[0] : s < b ? mix(EPAIS[0], EPAIS[1], cl((s - a) / 0.07)) : mix(EPAIS[1], EPAIS[2], cl((s - b) / 0.07)); };

export function faconneuse() {
  const F = new Forge(), G = new Forge(); let np = 1; const noms = {}, P = (n) => (noms[n] ??= np++);
  mur(F, -2.4, { neonY: 2.35, graine: 5, travees: 'acbebdcabe' }); coulee(F, [-0.88, 1.93, -2.40], 0.25, M.nuit);
  mobilier(F, 'servante', -2.45, -1.9); mobilier(F, 'futs', 2.75, -1.95); mobilier(F, 'lingots', 7.1, -1.55, 0.05); mobilier(F, 'gaz', -7.6, -1.95);
  // quatre brins de tapis : les brins doubles laissent passer la lame et portent chacun sa moitié de lingot
  convoyeur(F, G, P('tapisA'), { x0: -12, x1: -5.72, z: 0, y: YT, hw: 0.52, bout: [false, true], pieds: 1.8, pied0: 0.7 });
  for (const k of [0, 1]) convoyeur(F, G, P('tapisB' + k), { x0: -3.28, x1: 12, z: k ? 0.29 : -0.29, y: YT, hw: 0.23, bout: [true, false], pieds: 1.8, pied0: 1.75 });

  // ── le four à induction : deux têtes, une bobine de cuivre nue entre les deux, l'armoire de puissance derrière
  F.sur(0).dans([FOUR, 0, 0], () => {
    F.en(M.nuit).boite([0, 0.3, 0], [1.24, 0.3, 0.74], 0.03); for (let i = -3; i <= 3; i++) F.en(M.canon).boite([i * 0.33, 0.3, 0.745], [0.012, 0.24, 0.006], 0.003);
    F.en(M.ouies).boite([-0.66, 0.28, 0.75], [0.26, 0.14, 0.008], 0.004).boite([0.66, 0.28, 0.75], [0.26, 0.14, 0.008], 0.004); F.en(M.acier).boite([0, 0.62, 0], [1.28, 0.03, 0.78], 0.012);
    for (const s of [-1, 1]) F.dans([s * 0.98, 0, 0], () => {
      for (const z of [-0.62, 0.62]) { F.en(M.nuit).boite([0, 1.12, z], [0.25, 0.5, 0.15], 0.035); F.en(M.acier).boite([0, 1.12, z + Math.sign(z) * 0.155], [0.17, 0.36, 0.01], 0.006); for (const [u, w] of [[-0.13, -0.3], [0.13, -0.3], [-0.13, 0.3], [0.13, 0.3]]) F.vis([u, 1.12 + w, z + Math.sign(z) * 0.165], 0.018, 'z', Math.sign(z)); }
      F.en(M.nuit).boite([0, 1.72, 0], [0.25, 0.13, 0.77], 0.035); F.en(M.ambre).boite([0, 1.865, 0], [0.19, 0.025, 0.62], 0.015); F.en(M.acier).boite([s * 0.26, 1.585, 0], [0.02, 0.05, 0.5], 0.01).boite([s * 0.26, 1.1, 0.49], [0.02, 0.48, 0.04], 0.01).boite([s * 0.26, 1.1, -0.49], [0.02, 0.48, 0.04], 0.01);
      F.en(M.ceram).boite([0, 1.55, 0], [0.24, 0.035, 0.47], 0.01).boite([0, 1.08, -0.46], [0.24, 0.46, 0.02], 0.008).boite([0, 1.08, 0.46], [0.24, 0.46, 0.02], 0.008);
      F.en(M.neon).boite([0, 1.70, 0.772], [0.16, 0.012, 0.005], 0.004);
    });
    for (const z of [-0.6, 0.6]) F.en(M.acier).cyl([0, 1.74, z], 0.038, 0.76, { axe: 'x' }); for (const x of [-0.3, 0.3]) for (const z of [-0.6]) F.en(M.poli).cyl([x, 1.74, z], 0.058, 0.03, { axe: 'x' });
    // garde de rouleaux en céramique, porte-bobine
    for (let i = 0; i < 9; i++) { F.en(M.ceram).cyl([-0.72 + i * 0.18, YT - 0.05, 0], 0.048, 0.36, { axe: 'z', seg: 16 }); F.en(M.acier).cyl([-0.72 + i * 0.18, YT - 0.05, 0.46], 0.026, 0.1, { axe: 'z', seg: 10 }); }
    F.en(M.canon).boite([0, 0.80, 0.56], [0.74, 0.14, 0.03], 0.015).boite([0, 0.80, -0.56], [0.74, 0.14, 0.03], 0.015); F.en(M.ceram).boite([0, 0.68, 0.43], [0.72, 0.03, 0.05], 0.01).boite([0, 0.68, -0.43], [0.72, 0.03, 0.05], 0.01);
    // armoire de puissance : ailettes, écran, conducteurs de cuivre
    F.en(M.nuit).boite([0, 0.92, -1.38], [0.98, 0.92, 0.3], 0.04); F.en(M.acier).boite([0, 1.86, -1.38], [0.92, 0.03, 0.26], 0.012); for (let i = 0; i < 15; i++) F.en(M.canon).boite([-0.8 + i * 0.115, 1.95, -1.38], [0.018, 0.08, 0.24], 0.006);
    F.en(M.verre).boite([0.55, 1.62, -1.075], [0.24, 0.13, 0.008], 0.004); F.en(M.ecran).carre([0.55, 1.62, -1.064], [0.21, 0, 0], [0, 0.1, 0]); for (let k = 0; k < 3; k++) F.en([M.vert, M.orange, M.cyan][k]).boite([0.16 + k * 0.07, 1.64, -1.076], [0.018, 0.018, 0.008], 0.005);
    for (const x of [-0.62, 0.62]) F.en(M.cuivre).boite([x, 1.2, -0.86], [0.05, 0.035, 0.24], 0.01).boite([x, 1.2, -1.07], [0.07, 0.09, 0.02], 0.008);
    for (const x of [-0.5, 0.0]) { F.en(M.acier).tuyau([[x, 2.0, -1.5], [x, 2.55, -1.5], [x, 2.55, -2.35]], 0.062, { coude: 0.18 }); F.en(M.poli).cyl([x, 2.14, -1.5], 0.095, 0.022); }
  });
  // la bobine : huit spires rectangulaires ; elle rougeoie avec la pièce qu'elle chauffe
  G.sur(P('bobine')).en(M.cuivre); for (let i = 0; i < 8; i++) { const x = -0.63 + i * 0.18, a = 0.40, y0 = 0.735, y1 = 1.50; G.tuyau([[x, y0 + 0.2, a], [x, y1, a], [x, y1, -a], [x, y0, -a], [x, y0, a], [x, y0 + 0.22, a]], 0.034, { coude: 0.1, seg: 10 }); if (i < 7) G.tuyau([[x, y1 - 0.1, -a], [x + 0.18, y1 - 0.1, -a]], 0.02, { seg: 6 }); }

  // ── la scie : poutre sur deux poteaux, derrière la ligne ; rien ne passe devant la coupe
  F.sur(0).dans([SCIE, 0, 0], () => {
    for (const s of [-1, 1]) { F.en(M.acier).boite([s * 2.02, 0.03, -1.2], [0.24, 0.03, 0.22], 0.012); for (const [u, w] of [[-0.17, -0.15], [0.17, -0.15], [-0.17, 0.15], [0.17, 0.15]]) F.vis([s * 2.02 + u, 0.06, -1.2 + w], 0.024); F.en(M.nuit).boite([s * 2.02, 1.08, -1.2], [0.13, 1.04, 0.13], 0.03); F.en(M.canon).boite([s * 2.02, 1.0, -1.065], [0.07, 0.7, 0.008], 0.004); F.en(M.nuit).dans([s * 2.02, 0.06, -1.2], () => F.profil([[-0.12, 0], [-0.34 * s < 0 ? -0.34 : -0.12, 0], [-0.12, 0.42]].map(([a, b]) => [a * (s > 0 ? 1 : -1), b]), 0.02, 0.006)); }
    F.en(M.nuit).boite([0, 2.24, -1.2], [2.24, 0.16, 0.15], 0.035); F.en(M.ambre).boite([0, 2.412, -1.2], [2.1, 0.014, 0.1], 0.008); F.en(M.poli).boite([0, 2.33, -1.035], [2.14, 0.022, 0.02], 0.006).boite([0, 2.15, -1.035], [2.14, 0.022, 0.02], 0.006); F.en(M.canon).boite([0, 2.24, -1.04], [2.1, 0.035, 0.012], 0.004);
    for (let i = 0; i < 52; i++) F.en(M.acier).boite([-2.05 + i * 0.0804, 2.24, -1.026], [0.02, 0.03, 0.006], 0.003);
    for (const s of [-1, 1]) F.en(M.danger).boite([s * 2.27, 2.24, -1.2], [0.035, 0.17, 0.16], 0.012);
    // chaîne porte-câbles rigide, posée sur la poutre
    F.en(M.canon).boite([0, 2.46, -1.27], [1.9, 0.03, 0.05], 0.01);
  });
  // chariot de scie : platine, coulisse verticale, potence
  G.sur(P('chariot')).en(M.ambre).boite([0, 2.24, -0.94], [0.3, 0.27, 0.075], 0.03).en(M.acier); for (const [u, w] of [[-0.23, -0.2], [0.23, -0.2], [-0.23, 0.2], [0.23, 0.2]]) G.vis([u, 2.24 + w, -0.865], 0.024, 'z');
  G.en(M.canon).cyl([0.0, 2.62, -0.98], 0.1, 0.13).en(M.acier).cyl([0, 2.77, -0.98], 0.075, 0.02).en(M.poli).boite([-0.14, 2.24, -0.85], [0.022, 0.24, 0.02], 0.006).boite([0.14, 2.24, -0.85], [0.022, 0.24, 0.02], 0.006);
  G.sur(P('tete')).en(M.nuit).boite([0, 0.62, -0.74], [0.21, 0.5, 0.075], 0.025).en(M.acier).boite([0, 0.18, -0.56], [0.17, 0.15, 0.16], 0.03);
  G.en(M.canon).cyl([0, 0, -0.40], 0.165, 0.20, { axe: 'z' }); for (let i = 0; i < 6; i++) G.en(M.acier).cyl([0, 0, -0.55 + i * 0.055], 0.182, 0.010, { axe: 'z', ch: 0.004 }); G.en(M.poli).cyl([0, 0, -0.15], 0.09, 0.06, { axe: 'z' });
  { // capot : bandeau ambre sur le dessus de la lame, joue arrière ; la face de la lame reste visible
    const arc = (r, a, b, n) => Array.from({ length: n + 1 }, (_, i) => { const t = a + ((b - a) * i) / n; return [r * Math.cos(t), r * Math.sin(t)]; }), a0 = 0.18, a1 = Math.PI - 0.18;
    G.en(M.ambre).profil([...arc(RL + 0.085, a0, a1, 22), ...arc(RL + 0.045, a1, a0, 22)], 0.085, 0.012); G.en(M.nuit).dans([0, 0, -0.07], () => G.profil([...arc(RL + 0.05, a0, a1, 22), [-0.2, 0.04], [0.2, 0.04]], 0.012, 0.006));
    G.en(M.danger).dans([0, 0, 0.088], () => G.profil([...arc(RL + 0.082, 1.15, 1.99, 8), ...arc(RL + 0.048, 1.99, 1.15, 8)], 0.004, 0.002)); G.en(M.acier).boite([0, RL + 0.12, -0.35], [0.06, 0.03, 0.32], 0.012);
    G.en(M.poli).profil([...arc(RL + 0.03, Math.PI + 0.1, Math.PI + 0.95, 8), ...arc(RL + 0.12, Math.PI + 0.85, Math.PI + 0.1, 8)], 0.012, 0.005); // couteau diviseur
    G.en(M.noir).tuyau([[0.12, 0.62, -0.63], [0.3, 0.55, -0.2], [0.42, 0.30, -0.06], [0.45, 0.02, 0.0]], 0.02).en(M.poli).cyl([0.45, -0.03, 0], 0.028, 0.04);
  }
  { const d = []; const n = 44; for (let i = 0; i < n; i++) { const a = (i / n) * 2 * Math.PI, p = (2 * Math.PI) / n; d.push([(RL - 0.028) * Math.cos(a), (RL - 0.028) * Math.sin(a)], [RL * Math.cos(a + p * 0.18), RL * Math.sin(a + p * 0.18)], [(RL - 0.006) * Math.cos(a + p * 0.6), (RL - 0.006) * Math.sin(a + p * 0.6)]); }
    G.sur(P('lame')).en(M.poli).profil(d, 0.011, 0.004); G.en(M.usine).cyl([0, 0, 0.012], 0.4, 0.004, { axe: 'z', ch: 0.002 }); G.en(M.canon).cyl([0, 0, 0.03], 0.13, 0.022, { axe: 'z' }).en(M.poli).cyl([0, 0, 0.06], 0.045, 0.02, { axe: 'z', seg: 6 }).couronne([0, 0, 0.05], 0.09, 6, 0.013, 'z', 1); for (let k = 0; k < 6; k++) { const a = (k / 6) * 6.283; G.en(M.noir).cyl([0.3 * Math.cos(a), 0.3 * Math.sin(a), 0.015], 0.05, 0.004, { axe: 'z', ch: 0.001, seg: 14 }); } }
  // mors : ils serrent le lingot pendant la coupe, vérins fixés au châssis
  for (const s of [-1, 1]) { G.sur(P('mors' + s)).en(M.acier); for (const x of [-0.2, 0.2]) { G.boite([x, YT + 0.12, s * 0.27], [0.15, 0.10, 0.045], 0.018).en(M.ambre).boite([x, YT + 0.12, s * 0.335], [0.1, 0.07, 0.025], 0.012).en(M.poli).cyl([x, YT + 0.12, s * 0.50], 0.032, 0.15, { axe: 'z' }).en(M.acier); }
    F.sur(0); for (const x of [-0.2, 0.2]) { F.en(M.canon).cyl([x, YT + 0.12, s * 0.79], 0.075, 0.13, { axe: 'z' }).en(M.poli).cyl([x, YT + 0.12, s * 0.65], 0.085, 0.016, { axe: 'z' }); F.en(M.nuit).boite([x, YT - 0.04, s * 0.76], [0.1, 0.09, 0.12], 0.02).boite([x, 0.42, s * 0.8], [0.06, 0.42, 0.05], 0.015); F.en(M.acier).boite([x, 0.02, s * 0.8], [0.14, 0.02, 0.11], 0.008); } }

  // ── la presse à quatre colonnes
  F.sur(0).dans([PRESSE, 0, 0], () => {
    F.en(M.nuit).boite([0, 0.33, 0], [1.56, 0.33, 0.98], 0.045); F.en(M.acier).boite([0, 0.69, 0], [1.5, 0.045, 0.92], 0.02); F.en(M.canon).boite([0, 0.79, 0], [1.1, 0.06, 0.62], 0.02);
    F.en(M.danger).boite([0, 0.6, 0.985], [1.42, 0.035, 0.006], 0.003); for (const x of [-1.05, -0.35, 0.35, 1.05]) F.en(M.acier).boite([x, 0.3, 0.985], [0.28, 0.2, 0.012], 0.008); for (const x of [-1.27, -0.83, -0.57, -0.13, 0.13, 0.57, 0.83, 1.27]) for (const y of [0.15, 0.45]) F.en(M.poli).vis([x, y, 0.997], 0.015, 'z');
    for (const sx of [-1, 1]) for (const sz of [-1, 1]) { const p = [sx * 1.3, 0, sz * 0.76]; F.en(M.poli).cyl([p[0], 1.85, p[2]], 0.092, 1.15); F.en(M.acier).cyl([p[0], 0.8, p[2]], 0.16, 0.07).cyl([p[0], 0.9, p[2]], 0.125, 0.035, { seg: 6 }).cyl([p[0], 3.32, p[2]], 0.145, 0.06, { seg: 6 }).cyl([p[0], 3.4, p[2]], 0.07, 0.05); }
    for (const s of [-1, 1]) { F.en(M.ambre).boite([0, 3.05, s * 0.76], [1.52, 0.21, 0.2], 0.05); F.en(M.neon).boite([0, 3.05, s * 0.963], [1.0, 0.014, 0.004], 0.003); F.en(M.nuit).boite([s * 1.3, 3.05, 0], [0.16, 0.16, 0.6], 0.03); }
    for (const x of [-1.05, 1.05]) F.en(M.danger).boite([x, 3.05, 0.964], [0.0, 0.0, 0.0], 0.001);
    F.en(M.nuit).boite([0, 3.05, 0], [0.62, 0.24, 0.62], 0.05); F.en(M.canon).cyl([0, 3.58, 0], 0.36, 0.32); for (const y of [3.34, 3.55, 3.76]) F.en(M.acier).cyl([0, y, 0], 0.40, 0.028); F.en(M.acier).cyl([0, 3.92, 0], 0.3, 0.035).couronne([0, 3.95, 0], 0.235, 8, 0.024);
    // accumulateurs et conduites rigides
    for (const x of [-0.95, -0.55, 0.55, 0.95]) { F.en(M.ambre).tour([x, 0.7, -1.28], [[0, 0], [0.13, 0.02], [0.15, 0.1], [0.15, 0.95], [0.12, 1.08], [0.05, 1.14], [0, 1.14]], { ch: 0.01, seg: 28 }); F.en(M.acier).cyl([x, 1.88, -1.28], 0.04, 0.05).bague([x, 1.15, -1.28], 0.166, 0.14, 0.025).bague([x, 1.6, -1.28], 0.166, 0.14, 0.025); }
    F.en(M.nuit).boite([0, 0.36, -1.28], [1.2, 0.34, 0.2], 0.03); F.en(M.acier).tuyau([[-0.95, 1.92, -1.28], [-0.95, 2.1, -1.28], [0.95, 2.1, -1.28], [0.95, 1.92, -1.28]], 0.032).tuyau([[0, 2.1, -1.28], [0, 3.7, -1.28], [0, 3.7, -0.3]], 0.042, { coude: 0.16 });
  });
  G.sur(P('ram')).en(M.acier).boite([0, 0.24, 0], [1.16, 0.14, 0.66], 0.035).en(M.canon).boite([0, 0.055, 0], [1.08, 0.055, 0.56], 0.015).en(M.danger).boite([0, 0.26, 0.664], [1.05, 0.045, 0.005], 0.003); for (const sx of [-1, 1]) for (const sz of [-1, 1]) G.en(M.nuit).boite([sx * 1.22, 0.25, sz * 0.72], [0.2, 0.12, 0.17], 0.035).en(M.laiton).cyl([sx * 1.3, 0.4, sz * 0.76], 0.125, 0.035);
  G.en(M.acier).cyl([0, 0.42, 0], 0.3, 0.05).couronne([0, 0.47, 0], 0.25, 10, 0.022); G.sur(P('piston')).en(M.poli).cyl([0, 0.55, 0], 0.19, 0.55);

  // ── les pièces : lingot entier, deux moitiés, deux plaques, pour chaque poste
  const DEBOUT = mat.base([1, 0, 0], [0, 0, -1], [0, 1, 0], [0, 0, 0]), leve = (pts, c) => G.dans(DEBOUT, () => G.dans([0, 0, LINGOT.h / 2], () => G.profil(pts, LINGOT.h / 2, c)));
  for (let j = 0; j < 2; j++) { G.sur(P('lingot' + j)).marque(1).en(M.chaud); leve(LINGOT.contour, 0.018); }
  // une moitié : le contour coupé sur l'axe (le profil est à plat, y vers le fond, donc z = -y)
  const moitie = LINGOT.contour.filter((p) => p[1] > 0), M1 = [...moitie, [-LL, 0], [LL, 0]], M2 = M1.map(([x, y]) => [x, -y]).reverse();
  for (let j = 1; j < 3; j++) for (const s of [-1, 1]) { G.sur(P('demi' + j + s)).marque(3 + s).en(M.chaud); leve(s < 0 ? M1 : M2, 0.012); }
  for (let j = 2; j < 5; j++) for (const s of [-1, 1]) G.sur(P('plaque' + j + s)).marque(6 + s).en(M.chaud).boite([0, 0.5, 0], [1, 0.5, 1], 0.02);

  const sol = peindreSol({ rect: [-10, -2.6, 20, 7], zones: [[-6.05, -0.98, 3.1, 1.96], [-1.35, -0.98, 2.7, 1.96], [2.7, -1.22, 3.6, 2.44]], caniveaux: [[-10, 1.52, 20, 0.2]], traces: [[-10, 2.4, 10, 2.5, 0.16], [-10, 2.95, 10, 3.02, 0.16]] });
  const ORANGE = [1, 0.36, 0.09], JAUNE = [1, 0.6, 0.26];
  /** Le travail du four : pendant l'arrêt de la ligne. */
  const chauffe = (s) => (s < AV * 0.8 ? 0.03 : 0.03 + 0.95 * doux(ph(s, AV * 0.8, T - 0.5)) ** 0.8);

  function pose(s, E, tps) {
    const a = avance(s), X = (j) => -9 + PAS * (j + a), M0 = mat.pos(0, 0, 0), def = PAS * a;
    // le défilement repart de zéro à chaque cycle : un nombre entier d'écailles et de chevrons (4,5 = 20 × 0,225 = 5 × 0,9)
    E.met(P('tapisA'), M0, [0, def, 0.52]); for (const k of [0, 1]) E.met(P('tapisB' + k), mat.pos(0, 0, k ? 0.29 : -0.29), [0, def, 0.23]);
    const ch = chauffe(s), sort = 1 - ph(s, 0.25, 0.9), feu = s < AV ? 0.35 + 0.65 * sort : 0.35 + 0.65 * Math.min(1, ph(s, AV, AV + 0.5));
    E.met(P('bobine'), mat.pos(FOUR, 0, 0));
    // pièces
    E.met(P('lingot0'), mat.pos(X(0), YT, 0), [ch]);
    const xs = scieX(s), ys = scieY(s), pris = s >= C0, t1 = 0.98 - 0.025 * (s / T);
    if (!pris) E.met(P('lingot1'), mat.pos(X(1), YT, 0), [t1]);
    const ouvert = 0.012 + 0.10 * doux(ph(xs, -0.5, 0.95)) * (s > C1 ? 1 : 1), ecart = s < C0 ? 0 : s < C1 + 0.4 ? ouvert : 0.112;
    if (pris) for (const k of [-1, 1]) E.met(P('demi1' + k), mat.pos(X(1), YT, k * ecart), [t1]);
    const e = epaisseur(s), t2 = 0.955 - 0.05 * (s / T);
    for (const k of [-1, 1]) {
      if (s < FRAPPES[0]) E.met(P('demi2' + k), mat.pos(X(2), YT, k * 0.112), [t2]);
      else E.met(P('plaque2' + k), mat.mul(mat.pos(X(2), YT, k * mix(0.112 + LW / 2, 0.27, cl((EPAIS[0] - e) / (EPAIS[0] - EPAIS[1])))), mat.ech(longueur(e), e, largeur(e))), [t2 - 0.03]);
      for (const [n, h] of [['3', 0.875 - 0.26 * (s / T)], ['4', 0.615 - 0.2 * (s / T)]]) E.met(P('plaque' + n + k), mat.mul(mat.pos(X(+n), YT, k * 0.27), mat.ech(longueur(EPAIS[2]), EPAIS[2], largeur(EPAIS[2]))), [h]);
    }
    // scie
    E.met(P('chariot'), mat.pos(xs, 0, 0)); E.met(P('tete'), mat.pos(xs, ys, 0)); E.met(P('lame'), mat.mul(mat.pos(xs, ys, 0), mat.rz(-((s * 2 * Math.PI * 16) / T))));
    const serre = s < AV ? 0 : s < 1.95 ? doux(ph(s, AV, 1.95)) : s < C1 + 0.15 ? 1 : 1 - doux(ph(s, C1 + 0.15, C1 + 0.6)); for (const k of [-1, 1]) E.met(P('mors' + k), mat.pos(0, 0, k * (0.20 * (1 - serre) + ecart * serre * (s < C1 + 0.15 ? 1 : 1) - 0.02 * serre)));
    // presse
    const yr = coulisseau(s), choc = FRAPPES.reduce((m, f) => Math.max(m, s >= f && s < f + 0.5 ? Math.exp(-(s - f) * 9) : 0), 0); E.met(P('ram'), mat.pos(PRESSE, yr, 0)).met(P('piston'), mat.pos(PRESSE, yr + 0.42, 0));
    // lumières : le métal chaud éclaire ce qui l'entoure
    // (la lampe d'une pièce passe d'un poste à l'autre sans saut : [hauteur, avant, portée, force] à la fin de chaque cycle)
    const LP = [[1.25, 0.25, 2.7, 0], [1.25, 0.25, 2.7, 2.1], [1.55, 0.35, 3.2, 2.2], [1.35, 0.4, 3.0, 1.9], [1.2, 0.35, 2.6, 0.7], [1.2, 0.35, 2.6, 0.3]]; for (let j = 0; j < 5; j++) { const [h, z, p, f] = LP[j].map((v, k) => mix(v, LP[j + 1][k], j ? (j === 1 ? a : s / T) : 1)); E.lampe([X(j), h, z], p, ORANGE, j ? f : f * (ch / 0.98) ** 2); }
    E.lampe([PRESSE, 1.05, 0.95], 4.5, JAUNE, 9 * choc); if (coupe(s)) { const v = 0.75 + 0.25 * Math.sin(s * 91) * Math.sin(s * 57); const xo = sortie(s), xe = Math.min(LL, xs + CORDE); E.lampe([xo - 0.1, 1.5, 0.55], 4.4, JAUNE, 3.6 * v); E.halo([xo, 1.23, 0.05], 0.24, JAUNE, 0.9 * v); E.halo([xo, 1.23, 0.05], 0.07, [1, 0.88, 0.66], 4 * v); if (xs + CORDE < LL) E.halo([xe, 1.25, 0.03], 0.11, JAUNE, 2.2 * v); }
    if (choc > 0.02) { E.halo([PRESSE, 1.0, 0.55], 1.5, ORANGE, 0.9 * choc); }
    // laser de visée sur la ligne de coupe
    if (s > 1.35 && s < C0 + 0.05) { const f = Math.min(ph(s, 1.35, 1.45), 1 - ph(s, C0 - 0.05, C0 + 0.05)); E.trait([-LL, YT + LINGOT.h + 0.005, 0], [LL, YT + LINGOT.h + 0.005, 0], 0.014, [1, 0.05, 0.03], 5 * f); E.trait([xs, ys + 0.1, 0.12], [-LL, YT + LINGOT.h + 0.01, 0], 0.01, [1, 0.05, 0.03], 0.8 * f); }
    E.chaleur([X(0), 1.65, 0], 0.8, 0.8 * ch / 0.98); E.chaleur([X(1), 1.65, 0], 0.8, 0.8); E.chaleur([X(2), 1.65 - 0.2 * a, 0], 0.8, 0.8 - 0.4 * (s / T)); E.chaleur([X(3), 1.45, 0], 0.8, 0.4 * (1 - s / T));
    return feu;
  }

  const appui = (x, z) => (Math.abs(x - PRESSE) < 1.5 && Math.abs(z) < 0.92 ? 0.735 : Math.abs(z) < 0.55 ? YT : 0);
  const gerbe = [0, 1, 2].map((k) => ({ t0: C0 + 0.2, t1: C1 - 0.24, n: [1150, 500, 420][k], vie: [0.85, 0.5, 1.15][k], taille: [1, 0.8, 1.25][k], force: [1, 0.8, 1.2][k], trainee: [0.03, 0.022, 0.034][k],
    o: (t, R) => [sortie(t) + 0.04 * R(), k === 1 ? 1.25 : 1.10 + 0.14 * R(), (R() - 0.5) * 0.04], v: (t, R) => (k === 1 ? [-1.8 * R() - 0.2, 1.6 + 2.6 * R(), (R() - 0.35) * 2.2] : [-(2.4 + 4.6 * R()), (k ? 2.6 : 0.8) + 2.6 * R(), (R() - 0.42) * (k ? 1.6 : 1.0)]) }));
  let tour = 0;
  const ecailles = FRAPPES.map((f, i) => ({ t0: f, t1: f + 0.05, n: [620, 480][i], vie: 0.8, taille: 0.95, force: 1, trainee: 0.05, o: (t, R) => { const c = (tour = R() * 6.283); return [PRESSE + Math.max(-0.78, Math.min(0.78, Math.cos(c) * 1.2)), YT + 0.04 + 0.12 * R() * (1 - i), Math.max(-0.5, Math.min(0.5, Math.sin(c) * 0.8))]; }, v: (t, R) => { const c = tour + (R() - 0.5) * 0.7, v = 1.8 + 4.6 * R(); return [Math.cos(c) * v, 0.2 + 1.9 * R() * R(), Math.sin(c) * v]; } }));
  const dorees = { t0: 0, t1: T, n: 60, vie: 1.1, taille: 0.7, force: 0.5, o: (t, R) => [PRESSE + (R() - 0.5) * 1.5, YT + 0.1, 0.45], v: (t, R) => [(R() - 0.5) * 0.5, 0.4 + 0.8 * R(), 0.2 * R()] };
  const vapeur = [{ t0: FRAPPES[1] + 0.05, t1: FRAPPES[1] + 1.3, n: 30, o: (t, R) => [PRESSE + (R() - 0.5) * 1.5, YT + 0.12, 0.45 + 0.2 * R()], v: (t, R) => [(R() - 0.5) * 0.6, 0.3, 0.35 * R()], vie: 2.4, r0: 0.12, r1: 0.62, monte: 0.42, frein: 1.8, col: [0.62, 0.5, 0.42], a: 0.20 },
    { t0: FRAPPES[0], t1: FRAPPES[0] + 0.3, n: 12, o: (t, R) => [PRESSE + (R() - 0.5) * 1.5, YT + 0.2, 0.5], v: (t, R) => [(R() - 0.5) * 1.2, 0.2, 0.7 * R()], vie: 1.2, r0: 0.08, r1: 0.42, monte: 0.4, frein: 2, col: [0.7, 0.42, 0.25], a: 0.2 },
    { t0: C0 + 0.2, t1: C1 - 0.2, n: 46, o: (t, R) => [scieX(t) - 0.15 + 0.3 * R(), 1.3, 0], v: (t, R) => [-0.7 * R(), 0.3, (R() - 0.5) * 0.3], vie: 1.5, r0: 0.05, r1: 0.40, monte: 0.45, frein: 1.8, col: [0.55, 0.42, 0.34], a: 0.13 },
    { t0: 0, t1: T, n: 26, o: (t, R) => [FOUR + (R() - 0.5) * 1.2, 1.58, (R() - 0.5) * 0.5], v: (t, R) => [(R() - 0.5) * 0.1, 0.1, 0], vie: 2.6, r0: 0.08, r1: 0.45, monte: 0.34, frein: 1.5, col: [0.5, 0.34, 0.26], a: 0.07 }];
  return {
    T, cible: [0.55, 1.62, -0.05], ech: 0.0118, fixe: F.fini(), mobile: G.fini(), sol, neon: [2.344, -2.3], cle: { dir: [-0.42, 0.86, 0.46], col: [3.4, 3.55, 3.8] }, boite: [-9.6, 10.4, 4.1, -3.0, 3.4], teinte: [0.020, 0.030, 0.044], expo: 1.0,
    flaques: new Float32Array([-4.6, 0.1, 3.1, 0.85, 0.2, 0.2, 2.9, 0.8, 4.6, 0.2, 3.3, 0.95, 9.4, 0.4, 2.4, 0.5, -9.0, 0.4, 2.2, 0.45, 0.13, 0, 0, 0]),
    etincelles: etincelles(T, [...gerbe, ...ecailles, dorees], appui), fumees: fumees(T, vapeur), pose,
  };
}
