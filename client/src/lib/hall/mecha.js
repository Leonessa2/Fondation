// D1652 : le mécha de l'Excavation au montage. Ses pièces sont celles de la descente (public/excavation/blindes.js), debout
// au repos, le bassin tenu par le bâti. Repère d'un corps : x devant, y haut, z à droite ; K : sa taille dans le hall.
import { OS, PIECES_MECHA, PRISES } from '../../../public/excavation/blindes.js';
import { T, add, cross, nrm, sub } from './pieces.js';

const K = 0.84, BASSIN = 1.132;
/** Un os de A vers B : x le long de l'os, y au plus près de `haut`. */
const os = (A, B, haut) => {
  const u = nrm(sub(B, A)), w = nrm(cross(u, haut)), v = cross(w, u);
  return (p) => [0, 1, 2].map((i) => A[i] + u[i] * p[0] + v[i] * p[1] + w[i] * p[2]);
};
/** Où plie un membre de A à B, os de longueurs a et b, du côté de `pole`. */
const coude = (A, B, a, b, pole) => {
  const v = sub(B, A), l = Math.hypot(...v), D = Math.min(l, a + b - 0.001), e = v.map((q) => q / l), c = (a * a + D * D - b * b) / (2 * a * D), s = Math.sqrt(Math.max(0, 1 - c * c)), k = pole[0] * e[0] + pole[1] * e[1] + pole[2] * e[2], p = nrm(pole.map((q, i) => q - e[i] * k));
  return A.map((q, i) => q + e[i] * a * c + p[i] * a * s);
};
const pose = (x, y, z) => (p) => [p[0] + x, p[1] + y, p[2] + z];

/** m : l'atelier du hall ; E(étape, lot, lot…) ; id : le châssis. */
export function mecha(id) {
  return (m, E) => {
    const dans = (f, g) => { const av = m.m, h = (p) => f(p).map((q) => q * K); m.m = av ? (p) => av(h(p)) : h; g(); m.m = av; };
    const piece = (nom, f) => dans(f, () => PIECES_MECHA[nom](m, id)), B = pose(0, BASSIN, 0);
    E('support', () => {
      m.boite([-0.10, 0.020, 0], [0.42, 0.020, 0.13], 6, { b: 0.006 }); m.boite([-0.36, 0.42, 0], [0.050, 0.40, 0.055], 6, { b: 0.010 }); m.boite([-0.30, 0.42, 0], [0.008, 0.34, 0.022], 17, { b: 0.002 });
      m.boite([-0.27, 0.800, 0], [0.115, 0.022, 0.060], 19, { b: 0.006 }); T.forEach((s) => m.boite([-0.36, 0.12, s * 0.062], [0.10, 0.08, 0.010], 19, { b: 0.004 }));
    });
    E('bassin', () => piece('bassin', B));
    const membre = (s) => {
      const n = s > 0 ? 'D' : 'G', H = [0, BASSIN + OS.hanche[1], s * OS.hanche[2]], P = [s > 0 ? 0.07 : -0.03, OS.pied, s * (OS.hanche[2] + 0.03)], G = coude(H, P, OS.cuisse, OS.tibia, [1, 0, 0]);
      return { n, H, P, G, C: add(G, nrm(sub(P, G)), OS.tibia) };
    }, J = T.map(membre);
    E('cuisses', ...J.map((j) => () => piece('cuisse' + j.n, os(j.H, j.G, [1, 0, 0]))));
    E('jambes', ...J.map((j) => () => piece('tibia' + j.n, os(j.G, j.C, [1, 0, 0]))));
    E('pieds', ...J.map((j, i) => () => { const a = -T[i] * 0.10, c = Math.cos(a), s = Math.sin(a); piece('pied' + j.n, (p) => [p[0] * c + p[2] * s + j.P[0], p[1] + j.P[1], -p[0] * s + p[2] * c + j.P[2]]); }));
    // Ce que cachera le torse : la colonne, son générateur, puis ses câbles.
    E('colonne', () => dans(B, () => {
      m.cyl([0, 0.02, 0], [0, 0.20, 0], 0.120, 0.105, 20, 6); for (let i = 0; i < 4; i++) m.cyl([0, 0.050 + i * 0.040, 0], [0, 0.066 + i * 0.040, 0], 0.128, 0.128, 20, 19, { bi: 0 });
      m.boite([0.02, 0.40, 0], [0.150, 0.180, 0.160], 6, { b: 0.024 }); m.cyl([0.02, 0.40, -0.250], [0.02, 0.40, 0.250], 0.090, 0.090, 20, 19); m.boite([0.176, 0.42, 0], [0.008, 0.100, 0.100], 15, { b: 0.004 });
    }));
    E('faisceaux', () => dans(B, () => T.forEach((s) => { [[0.030, 18], [0.062, 10], [0.094, 18]].forEach(([d, mat]) => { const L = [[-0.125, 0.05, s * (0.03 + d * 0.5)], [-0.165, 0.26, s * (0.05 + d)], [-0.145, 0.50, s * (0.06 + d)], [-0.02, 0.585, s * (0.14 + d * 0.4)]]; for (let i = 1; i < L.length; i++) m.cyl(L[i - 1], L[i], 0.012, 0.012, 8, mat, { bi: 0 }); }); m.boite([-0.162, 0.36, s * 0.112], [0.012, 0.020, 0.060], 19, { b: 0.004 }); })));
    E('torse', () => piece('corps', B));
    // Les bras tombent le long du corps, l'avant-bras un peu devant.
    const bras = (s) => {
      const A = [OS.epaule[0], BASSIN + OS.epaule[1], s * OS.epaule[2]], M = add(A, s > 0 ? [0.34, -0.60, 0.10] : [0.30, -0.58, -0.10]), C = coude(A, M, OS.bras, OS.avant, [-0.6, -0.8, s * 0.3]), haut = [0, 1, s * 0.35];
      return { h: os(A, C, haut), a: os(C, add(C, nrm(sub(M, C)), OS.avant), haut) };
    }, g = bras(-1), d = bras(1);
    E('bras_g', () => piece('brasG', g.h)); E('bras_d', () => piece('brasD', d.h));
    E('pince', () => piece('avantG', g.a), () => { const c = Math.cos(-0.25), s = Math.sin(-0.25); piece('mainG', (p) => g.a([p[0] * c - p[1] * s + OS.avant, p[0] * s + p[1] * c, p[2]])); });
    E('foreuse', () => piece('avantD', d.a));
    E('cabine', () => piece('tete', pose(OS.cou[0], BASSIN + OS.cou[1], OS.cou[2])));
    E('feux', ...T.map((s) => () => dans(B, () => { const [x, y, z] = PRISES.phare; m.boite([x + 0.030, y, s * z], [0.010, 0.030, 0.045], 7, { b: 0.004 }); const [a, b, c] = PRISES.tuyere; m.cyl([a, b, s * c], [a, b - 0.075, s * c], 0.058, 0.078, 20, 19); m.cyl([a, b - 0.070, s * c], [a, b - 0.080, s * c], 0.060, 0.060, 20, 14, { bi: 0 }); })));
  };
}
