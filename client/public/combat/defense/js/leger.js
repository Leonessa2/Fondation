// Ce dont la vue en 2D a besoin sans le moteur 3D (D2088) : ses fichiers ne se chargent que si l'on ouvre la 3D.
// mat, hasard et norme sont les mêmes que dans moteur/, que le replay partage ; outils/essai-leger.mjs le vérifie.
import { P as PAS } from './terrain.js';
export const norme = (a) => { const l = Math.hypot(a[0], a[1], a[2]) || 1; return [a[0] / l, a[1] / l, a[2] / l]; };
export function hasard(g) {
  let s = (g * 2654435761) >>> 0 || 1;
  return () => { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; return s / 4294967296; };
}
export const mat = (x, y, z, a, k, tang = 0, roul = 0, n) => { // lacet, tangage, roulis ; n : normale du sol
  const ca = Math.cos(a), sa = Math.sin(a); let fx = [ca, 0, -sa], up = [0, 1, 0];
  if (n) { up = n; const d = fx[0] * n[0] + fx[2] * n[2]; fx = norme([fx[0] - n[0] * d, -n[1] * d, fx[2] - n[2] * d]); }
  if (tang) { const c = Math.cos(tang), s = Math.sin(tang), f2 = fx.map((v, i) => v * c + up[i] * s); up = up.map((v, i) => v * c - fx[i] * s); fx = f2; }
  let sz = [fx[1] * up[2] - fx[2] * up[1], fx[2] * up[0] - fx[0] * up[2], fx[0] * up[1] - fx[1] * up[0]];
  if (roul) { const c = Math.cos(roul), s = Math.sin(roul), u2 = up.map((v, i) => v * c + sz[i] * s); sz = sz.map((v, i) => v * c - up[i] * s); up = u2; }
  return [fx[0] * k, up[0] * k, sz[0] * k, x, fx[1] * k, up[1] * k, sz[1] * k, y, fx[2] * k, up[2] * k, sz[2] * k, z];
};
export const CIELS = {
  jour: { soleil: norme([-.66, .46, -.52]), solc: [5.7, 4.45, 3.25], haut: [.085, .20, .44], bas: [.80, .60, .44], terre: [.17, .115, .070], brume: .40, cirrus: .9 },
  brouillard: { soleil: norme([-.60, .55, -.52]), solc: [2.1, 1.95, 1.75], haut: [.26, .33, .40], bas: [.60, .63, .64], terre: [.12, .115, .11], brume: .8, cirrus: .4, nuage: .1, expo: 1.05 },
  pluie: { soleil: norme([-.50, .70, -.45]), solc: [1.15, 1.25, 1.42], haut: [.10, .145, .205], bas: [.27, .32, .38], terre: [.055, .055, .058], brume: .75, cirrus: .2, nuage: .25, expo: 1.35 },
  tempete: { soleil: norme([-.74, .40, -.42]), solc: [3.5, 2.0, .95], haut: [.40, .235, .115], bas: [.74, .45, .23], terre: [.15, .085, .045], brume: 1.1, cirrus: .2, nuage: .3, expo: 1.0 },
  /* l'astre est caché : le ciel est noir, l'horizon rougeoie tout autour */
  eclipse: { soleil: norme([-.40, .74, -.44]), solc: [.40, .50, .74], haut: [.016, .026, .064], bas: [.175, .080, .052], terre: [.020, .020, .030], brume: .40, cirrus: .8, etoiles: 1, nuage: .2, expo: 1.75 },
  soir: { soleil: norme([-.80, .25, -.45]), solc: [5.9, 2.85, 1.35], haut: [.075, .125, .285], bas: [.60, .34, .28], terre: [.085, .062, .066], brume: .55, cirrus: 1, etoiles: .5, expo: 1.25 },
  nuit: { soleil: norme([.52, .62, -.44]), solc: [.62, .86, 1.40], haut: [.030, .052, .115], bas: [.050, .072, .120], terre: [.024, .030, .044], brume: .45, cirrus: .6, etoiles: 1, nuage: .3, expo: 1.75 },
};
export const SABLE = [.36, .235, .135];
/** Une tuile que l'on creuse s'ouvre d'un bout à l'autre : ce qui en est tracé, et le chemin du front de taille. */
export const TRACE = .14, COURSE = PAS + .55;
