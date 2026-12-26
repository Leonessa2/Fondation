// La foreuse de l'Excavation : ses cotes, ses mouvements, ses roches. Partagé par la scène (excavation.js) et par le calcul de la chute (outils/avalanche.mjs).
import { cl, doux, mix, ph, souple } from './gestes.js';

export const T = 15, TAU = 2 * Math.PI, G0 = 6.5;
export const R = 0.95, R0 = 0.25, PAS = 1.02, EP = 0.042, Y0 = 0.32, TOURS = 2, Y1 = Y0 + PAS * TOURS, LT = 3.50; // la vis : rayon, âme, pas, demi-épaisseur, bas et haut des filets, dessous de la tête
export const RT = 1.05, HAUT = 1.42, CHOC = -1.10, FOND = -3.42; // le trou ; la pointe en haut, au contact, au fond
export const PC = Math.atan2(1.10, 3.55), XC0 = -1.50, XC1 = 2.05, YC1 = 0.14, WC = 1.45, WL = 0.82, XT = 0.45, HC = 0.66, RECUL = -3.42; // le couloir : pente, bouts, largeur, bouche, début du resserrement, joues, retrait
export const PB = 9 * Math.PI / 180, XB = 1.58, YB = -0.42, HB = 0.88, V = (0.9 * 27) / T; // le tapis
export const yb = (x) => YB + (x - XB) * Math.tan(PB), yc = (x) => YC1 + (XC1 - x) * Math.tan(PC);
export const tremble = (t, t0, f, a) => (t < t0 ? 0 : Math.exp(-(t - t0) * f) * Math.sin((t - t0) * a));

// ── les temps
export const TOURNE = 0.1, CHUTE = [1.55, 2.0], IMPACT = 2.0, BLOQUE = 3.75, PERCE = 4.55, ARRET = 6.05, MONTE = [6.55, 8.75], ENTRE = [8.25, 9.12], DEVISSE = 9.45, SORT = [13.85, 14.95];
/** La hauteur de la pointe. */
export function pointe(t) {
  if (t < CHUTE[0]) return HAUT + 0.05 * souple(ph(t, 1.15, 1.5)) ; // elle se ramasse un peu avant de tomber
  if (t < IMPACT) { const u = ph(t, ...CHUTE); return mix(HAUT + 0.05, CHOC, u * u); }
  if (t < BLOQUE) return CHOC + 0.05 * tremble(t, IMPACT, 7, 30) - 0.80 * ph(t, IMPACT, BLOQUE) ** 0.8;
  if (t < PERCE) return CHOC - 0.80 - 0.03 * ph(t, BLOQUE, PERCE);
  if (t < PERCE + 0.16) return CHOC - 0.83 - 0.50 * ph(t, PERCE, PERCE + 0.16) ** 1.6;
  if (t < ARRET) return mix(CHOC - 1.33, FOND, ph(t, PERCE + 0.16, ARRET) ** 0.9) + 0.03 * tremble(t, PERCE + 0.16, 8, 36);
  if (t < MONTE[1]) return mix(FOND, HAUT, souple(ph(t, ...MONTE)));
  return HAUT;
}
/** Le régime : il monte, s'effondre au choc, cale sur la couche dure, s'emballe quand elle cède. Positif : elle creuse. */
export const regime = (t) => {
  if (t < IMPACT) return 11 * doux(ph(t, TOURNE, 1.6));
  if (t < BLOQUE) return mix(4.5, 8.5, doux(ph(t, IMPACT, 2.7))) * (1 - 0.86 * doux(ph(t, 3.35, BLOQUE)));
  if (t < PERCE) return 1.19 * (1 - 0.75 * doux(ph(t, BLOQUE, PERCE))) * (0.75 + 0.35 * Math.sin((t - BLOQUE) * 34));
  if (t < ARRET + 0.4) return 12 * doux(ph(t, PERCE, PERCE + 0.12)) * (1 - doux(ph(t, 5.3, ARRET + 0.4)));
  if (t < DEVISSE) return 0;
  // elle se dévisse par à-coups : lancée, freinée, relancée
  const u = t - DEVISSE; return u > 3.0 ? 0 : -(1.6 + 3.8 * Math.max(0, Math.sin(u * 14))) * doux(u / 0.08) * (1 - doux(ph(u, 2.5, 3.0)));
};
const PASA = 1 / 400, ANG = (() => { const a = [0]; for (let i = 0; i < T / PASA; i++) a.push(a[i] + regime((i + 0.5) * PASA) * PASA); const f = a[a.length - 1], b = Math.round(f / TAU) * TAU - f; return a.map((x, i) => x + b * doux(ph(i * PASA, 0.2, 1.5))); })(); // un nombre entier de tours par cycle
export const angle = (t) => { const x = t / PASA, i = Math.min(ANG.length - 2, Math.floor(x)); return mix(ANG[i], ANG[i + 1], x - i); };
/** Le couloir : 0 sous la vis, RECUL au garage. Il arrive lancé et bute. */
export const couloir = (t) => (t < ENTRE[0] ? RECUL : t < ENTRE[1] ? RECUL * (1 - ph(t, ...ENTRE) ** 1.75 * (1 + 0.0)) : t < SORT[0] ? -0.035 * Math.abs(tremble(t, ENTRE[1], 9, 26)) : RECUL * souple(ph(t, ...SORT)));

// ── les roches brutes : les blocs que broie la Raffinerie, six éclats emboîtés ; trois pour un moyen, un seul pour un petit
const ECL = [[-0.22, -0.02, 0.22], [0.23, -0.03, 0.16], [0.02, -0.04, -0.24], [-0.17, 0.26, -0.04], [0.22, 0.24, -0.08], [0.04, 0.22, 0.25]].map(([x, y, z]) => [x, y - 0.10, z]);
export const GROS = 0.25, MOYEN = 0.15;
/** Les éclats d'un bloc de rayon b : centre et rayon. */
export const eclats = (b) => (b >= GROS ? ECL.map((c) => ({ c: c.map((v) => (v * b) / 0.60), r: (0.345 * b) / 0.60 })) : b >= MOYEN ? [0, 1, 2].map((k) => ({ c: [0.36 * b * Math.cos(k * 2.1), 0.10 * b * (k - 1), 0.36 * b * Math.sin(k * 2.1)], r: 0.68 * b })) : [{ c: [0, 0, 0], r: b }]);
