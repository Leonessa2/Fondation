// Les ouvrages du puits, faits à l'atelier : la benne à minerai, ses poutres de repos, son câble, et le col d'acier du sas qui porte les tourelles.
// Une benne de mine : une trémie ouverte, rivée sur un châssis, tenue par un étrier ; l'étrier pend à deux câbles et glisse le long de deux câbles-guides. Origine : au sol, à l'axe.
import { Atelier } from './cine-atelier.js';
import { croix, norme } from './moteur.js';
const fait = (f) => { const m = new Atelier(); f(m); return m.fini(); }, T = [-1, 1], plus = (a, b, k = 1) => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k], moins = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]], mel = (a, b, k) => a + (b - a) * k;
const FACES = [[3, 2, 1, 0], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]];
/** Une tôle à quatre coins, vus de dehors dans le sens direct ; elle prend son épaisseur vers l'intérieur. */
const tole = (m, L, e, mat, b = 0.012) => { const n = norme(croix(moins(L[1], L[0]), moins(L[3], L[0]))); m.solide([...L.map((p) => plus(p, n, -e)), ...L], FACES, mat, b); };
/** Une barre de P à Q : l de large, h d'épaisseur vers n. */
const barre = (m, P, Q, l, h, n, mat, b = 0.014) => { const u = norme(moins(Q, P)), v = norme(croix(n, u)), w = croix(u, v), c = (p, s, t) => plus(plus(p, v, s * l), w, t * h); m.solide([c(P, -1, -1), c(P, 1, -1), c(P, 1, 1), c(P, -1, 1), c(Q, -1, -1), c(Q, 1, -1), c(Q, 1, 1), c(Q, -1, 1)], FACES, mat, b); };
/** La trémie : bas, haut, la lèvre de devant. À la hauteur y, sa demi-largeur et sa demi-profondeur. */
export const TREMIE = { y0: 0.50, y1: 1.92, yf: 1.60, x0: 1.22, x1: 1.78, z0: 0.62, z1: 0.97, plein: 42 };
const t = (y) => (y - TREMIE.y0) / (TREMIE.y1 - TREMIE.y0), LX = (y) => mel(TREMIE.x0, TREMIE.x1, t(y)), LZ = (y) => mel(TREMIE.z0, TREMIE.z1, t(y)), LB = (y) => mel(0.78, 1.22, t(y));
/** La hauteur du chargement après n blocs, et la largeur utile à cette hauteur. */
export const comble = (n) => 0.72 + 1.10 * Math.min(1, n / TREMIE.plein), largeur = (y) => [LX(Math.min(y, TREMIE.y1)) - 0.20, LZ(Math.min(y, TREMIE.y1)) - 0.18];
export const benne = () => fait((m) => {
  const { y0, y1, yf, x0, x1, z0, z1 } = TREMIE, e = 0.05, y = 1.12;
  // la trémie : devant en trois tôles, la bouche plus basse au milieu
  tole(m, [[-LB(y0), y0, z0], [LB(y0), y0, z0], [LB(yf), yf, LZ(yf)], [-LB(yf), yf, LZ(yf)]], e, 5); for (const s of T) { const L = [[s * LB(y0), y0, z0], [s * x0, y0, z0], [s * x1, y1, z1], [s * LB(y1), y1, z1]]; tole(m, s > 0 ? L : L.reverse(), e, 5); const C = [[s * x0, y0, z0], [s * x0, y0, -z0], [s * x1, y1, -z1], [s * x1, y1, z1]]; tole(m, s > 0 ? C : C.reverse(), e, 5); }
  tole(m, [[x0, y0, -z0], [-x0, y0, -z0], [-x1, y1, -z1], [x1, y1, -z1]], e, 5); m.boite([0, y0 - 0.03, 0], [x0, 0.05, z0], 6, { b: 0.01 });
  // le dedans, usé jusqu'au métal par la pierre
  { const k = 0.055, X = (q) => LX(q) - k, Z = (q) => LZ(q) - k; tole(m, [[-X(y0), y0, -Z(y0)], [X(y0), y0, -Z(y0)], [X(y1), y1, -Z(y1)], [-X(y1), y1, -Z(y1)]], 0.012, 6, 0); for (const s of T) { const L = [[s * X(y0), y0, -Z(y0)], [s * X(y0), y0, Z(y0)], [s * X(y1), y1, Z(y1)], [s * X(y1), y1, -Z(y1)]]; tole(m, s > 0 ? L : L.reverse(), 0.012, 6, 0); } }
  // les raidisseurs, la ceinture, le bord
  const N = norme([0, -(z1 - z0), y1 - y0]); for (const s of [-1, 0, 1]) barre(m, [s * LB(y0), y0 - 0.05, z0 + 0.03], [s * LB(s ? y1 : yf), s ? y1 : yf, LZ(s ? y1 : yf) + 0.03], 0.055, 0.045, N, 6); for (const s of T) for (const q of [-1, 0, 1]) barre(m, [s * (x0 + 0.03), y0 - 0.05, q * z0 * 0.96], [s * (x1 + 0.03), y1, q * z1 * 0.96], 0.055, 0.045, [s, -0.4, 0], 6);
  barre(m, [-LX(y) - 0.02, y, LZ(y) + 0.035], [LX(y) + 0.02, y, LZ(y) + 0.035], 0.05, 0.03, [0, 0, 1], 6); for (const s of T) barre(m, [s * (LX(y) + 0.035), y, -LZ(y)], [s * (LX(y) + 0.035), y, LZ(y)], 0.05, 0.03, [s, 0, 0], 6);
  const bord = 0.055; barre(m, [-x1 - 0.04, y1, -z1], [x1 + 0.04, y1, -z1], bord, bord, [0, 1, 0], 9, 0.02); for (const s of T) { barre(m, [s * x1, y1, -z1], [s * x1, y1, z1 + 0.04], bord, bord, [0, 1, 0], 9, 0.02); barre(m, [s * (x1 + 0.04), y1, z1], [s * LB(y1), y1, z1], bord, bord, [0, 1, 0], 9, 0.02); barre(m, [s * LB(y1), y1, z1], [s * LB(yf), yf, LZ(yf)], bord, bord, [0, 0, 1], 9, 0.02); } barre(m, [-LB(yf), yf, LZ(yf)], [LB(yf), yf, LZ(yf)], bord, bord, [0, 1, 0], 9, 0.02);
  // les rivets de la ceinture
  for (let i = -5; i <= 5; i++) if (i % 5) m.cyl([i * 0.25, y, LZ(y) + 0.05], [i * 0.25, y, LZ(y) + 0.085], 0.022, 0.018, 6, 13, { bi: 0 });
  // le châssis : deux longerons, trois traverses, les jambes de force, le pare-chocs
  for (const s of T) { m.boite([0, 0.24, s * 0.52], [1.74, 0.09, 0.07], 6, { b: 0.014 }); for (const q of T) { barre(m, [s * 1.62, 0.28, q * 0.52], [s * (LX(y) + 0.02), y - 0.06, q * LZ(y) * 0.86], 0.05, 0.04, [0, 0, 1], 6); m.boite([s * 1.35, 0.11, q * 0.52], [0.17, 0.045, 0.11], 10, { b: 0.01 }); } } for (const x of [-1.1, 0, 1.1]) m.boite([x, 0.26, 0], [0.09, 0.07, 0.50], 6, { b: 0.012 }); m.boite([0, 0.24, 0.66], [1.55, 0.085, 0.045], 22, { b: 0.012 });
  // l'étrier : deux montants, la traverse de tête, les goussets, les tourillons
  for (const s of T) { m.boite([s * 1.95, 1.62, 0], [0.075, 1.42, 0.19], 9, { b: 0.02 }); m.boite([s * 1.95, 1.62, 0], [0.035, 1.40, 0.215], 6, { b: 0.008 }); m.cyl([s * 1.42, y + 0.1, 0], [s * 2.06, y + 0.1, 0], 0.13, 0.13, 16, 6, { bi: 0.1 }); m.cyl([s * 1.99, y + 0.1, 0], [s * 2.055, y + 0.1, 0], 0.20, 0.20, 16, 13, { bi: 0.1 }); barre(m, [s * 1.92, 2.52, 0], [s * 1.42, 2.98, 0], 0.09, 0.05, [0, 0, 1], 6); for (const h of [0.30, 3.05]) m.cyl([s * 2.17, h - 0.17, 0], [s * 2.17, h + 0.17, 0], 0.095, 0.095, 12, 13, { bi: 0.15 }); m.boite([s * 2.06, 0.30, 0], [0.10, 0.07, 0.10], 6, { b: 0.01 }); m.cyl([s * 1.72, 3.18, 0.12], [s * 1.72, 3.30, 0.12], 0.055, 0.045, 12, 14, { bi: 0.2 }); }
  m.boite([0, 0.15, 0], [2.02, 0.06, 0.20], 6, { b: 0.012 }); m.boite([0, 3.05, 0], [2.10, 0.13, 0.22], 9, { b: 0.025 }); m.boite([0, 3.05, 0.225], [1.50, 0.075, 0.012], 22, { b: 0.004 }); m.boite([0, 2.905, 0.02], [0.95, 0.018, 0.05], 7, { b: 0 }); m.boite([0, 3.24, 0], [0.46, 0.08, 0.15], 6, { b: 0.02 }); for (const s of T) { m.cyl([s * 0.28, 3.28, 0], [s * 0.28, 3.62, 0], 0.085, 0.045, 12, 6, { bi: 0.1 }); m.cyl([s * 0.28, 3.40, 0], [s * 0.28, 3.47, 0], 0.10, 0.10, 12, 13, { bi: 0.1 }); }
});
/** Un câble d'acier d'une case ; on l'étire à la longueur voulue. */
export const cable = () => fait((m) => m.cyl([0, 0, 0], [0, 1, 0], 0.034, 0.034, 8, 6, { bi: 0 }));
/** Le filin d'un ROBX, long d'une case le long de x, à tendre de la poulie à son dos. */
export const filin = () => fait((m) => m.cyl([0, 0, 0], [1, 0, 0], 0.020, 0.020, 6, 6, { bi: 0 }));
/** La poulie : un chariot sous la poutre du col, son galet, son crochet. */
export const poulie = () => fait((m) => { m.boite([0, 0.02, 0], [0.13, 0.05, 0.15], 9, { b: 0.012 }); for (const s of T) m.boite([0, -0.09, s * 0.075], [0.075, 0.10, 0.014], 6, { b: 0.006 }); m.cyl([0, -0.12, -0.055], [0, -0.12, 0.055], 0.085, 0.085, 12, 13, { bi: 0.15 }); });
/** La bague : là où le puits débouche dans une salle, une demi-couronne d'acier finit le tubage. r : le rayon du puits. */
export const bague = (r) => () => fait((m) => { for (let i = 0; i < 16; i++) { const a = Math.PI + ((i + 0.5) / 16) * Math.PI, l = (r + 0.06) * Math.tan(Math.PI / 32) * 1.01; m.dans({ p: [Math.cos(a) * (r + 0.05), 0, Math.sin(a) * (r + 0.05)], a: -a }, () => { m.boite([0, 0.10, 0], [0.13, 0.20, l], 6, { b: 0.018 }); m.boite([-0.02, -0.14, 0], [0.17, 0.05, l], 22, { b: 0.012 }); m.cyl([-0.13, 0.12, 0], [-0.17, 0.12, 0], 0.045, 0.04, 6, 13, { bi: 0.1 }); }); } for (const s of T) m.boite([s * (r + 0.04), 0.06, 0.16], [0.20, 0.30, 0.18], 5, { b: 0.025 }); });
/** Le repos des bennes : quatre poutres en travers du puits, leurs amortisseurs, l'ancrage des câbles-guides. z : les deux voies. */
export const repos = (V) => () => fait((m) => { for (const z of V) for (const s of T) { m.boite([0, 0.03, z + s * 0.52], [2.62, 0.05, 0.13], 6, { b: 0.012 }); for (const q of T) { m.boite([q * 2.48, 0.055, z + s * 0.52], [0.20, 0.06, 0.17], 22, { b: 0.012 }); m.boite([q * 1.35, 0.075, z + s * 0.52], [0.22, 0.02, 0.12], 10, { b: 0.006 }); } m.cyl([s * 2.17, 0, z], [s * 2.17, 0.14, z], 0.15, 0.11, 12, 13, { bi: 0.12 }); } });
/** Le col du sas : trois cases de haut, blindées, sous la porte. Deux flancs de tôle à raidisseurs, une ceinture basse, et de chaque côté une console à gousset où pend une tourelle. Origine : le dessus de la porte, à l'axe, au milieu de sa profondeur. zt : la profondeur des tourelles ; yt : leur tête. */
export const col = (zt, yt, xt) => () => fait((m) => {
  for (const s of T) {
    const X = 3.0, C = (x) => s * x; // le flanc : du bas de la porte au bas du col
    m.boite([C(X + 0.04), -2.20, 0], [0.10, 0.80, 2.96], 11, { b: 0.015 }); for (let i = 0; i < 5; i++) { const z = -2.55 + i * 1.275; if (Math.abs(z - zt) < 0.5) continue; m.boite([C(X - 0.10), -2.20, z], [0.07, 0.78, 0.09], 6, { b: 0.014 }); m.boite([C(X - 0.175), -2.20, z], [0.012, 0.36, 0.028], 7, { b: 0 }); }
    m.boite([C(X - 0.08), -1.46, 0], [0.13, 0.08, 2.96], 6, { b: 0.015 }); m.boite([C(X - 0.10), -2.92, 0], [0.15, 0.075, 2.96], 22, { b: 0.015 });
    // les quatre colonnes tiennent la ceinture au cadre de la porte : le vantail passe entre elles
    for (const z of [-2.90, 2.90]) { m.boite([C(X - 0.02), -1.48, z], [0.17, 1.46, 0.12], 5, { b: 0.025 }); m.boite([C(X - 0.02), -0.10, z], [0.22, 0.09, 0.15], 6, { b: 0.02 }); for (const y of [-1.60, -2.75]) m.cyl([C(X - 0.02), y, z + 0.10], [C(X - 0.02), y, z + 0.155], 0.055, 0.05, 6, 13, { bi: 0.1 }); }
    // la console : une platine boulonnée, une poutrelle, son gousset, la couronne où tourne la tourelle, la gaine des munitions
    m.boite([C(X - 0.10), yt - 0.02, zt], [0.06, 0.44, 0.36], 5, { b: 0.02 }); for (const a of T) for (const b of T) m.cyl([C(X - 0.15), yt - 0.02 + a * 0.34, zt + b * 0.27], [C(X - 0.20), yt - 0.02 + a * 0.34, zt + b * 0.27], 0.045, 0.04, 6, 13, { bi: 0.1 });
    const L = [C(xt) - C(0.30), C(X - 0.12)].sort((a, b) => a - b); m.boite([(L[0] + L[1]) / 2, yt + 0.10, zt], [(L[1] - L[0]) / 2, 0.085, 0.20], 9, { b: 0.02 }); const G = [[C(X - 0.15), yt + 0.40], [C(X - 0.15), yt + 0.17], [C(xt + 0.02), yt + 0.17]]; for (const z of [-0.13, 0.13]) m.profil(s > 0 ? G.slice().reverse() : G, zt + z - 0.018, zt + z + 0.018, 6, { b: 0.006 });
    m.cyl([C(xt), yt - 0.02, zt], [C(xt), yt + 0.05, zt], 0.36, 0.36, 24, 6, { bi: 0.08 }); m.boite([C(X - 0.34), yt + 0.30, zt - 0.30], [0.18, 0.15, 0.13], 5, { b: 0.02 }); m.boite([C(X - 0.34), yt + 0.30, zt - 0.165], [0.13, 0.05, 0.008], 14, { b: 0 }); const g = [[X - 0.42, yt + 0.16, zt - 0.30], [X - 0.50, yt + 0.00, zt - 0.34], [xt + 0.16, yt - 0.10, zt - 0.30], [xt + 0.10, yt - 0.20, zt - 0.20]]; for (let i = 0; i < 3; i++) m.cyl([C(g[i][0]), g[i][1], g[i][2]], [C(g[i + 1][0]), g[i + 1][1], g[i + 1][2]], 0.045, 0.045, 8, 10, { bi: 0 });
  }
  // la poutre des filins, au fond du passage : les ROBX y pendent quand ils creusent le puits
  m.boite([0, -1.62, 0.52], [2.95, 0.10, 0.13], 9, { b: 0.02 }); m.boite([0, -1.62, 0.52], [2.90, 0.06, 0.145], 6, { b: 0.008 });
  m.boite([0, -1.50, -2.94], [2.9, 0.12, 0.10], 6, { b: 0.015 }); m.boite([0, -2.90, -2.94], [2.9, 0.09, 0.12], 22, { b: 0.015 });
});
