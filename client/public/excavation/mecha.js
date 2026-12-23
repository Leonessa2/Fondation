// Le mécha : sa configuration et ce qu'elle donne. Fonctionne comme un châssis de véhicule : un châssis, des équipements obligatoires, des emplacements libres.
import { CHASSIS, EQUIPEMENTS, FAMILLES, NIVEAU, BENNE } from './regles.js';
export const EQ = Object.fromEntries(EQUIPEMENTS.map((e) => [e.id, e])), FIXES = Object.keys(FAMILLES).filter((f) => FAMILLES[f].fixe), LIBRES = Object.keys(FAMILLES).filter((f) => !FAMILLES[f].fixe);
export const chassis = (c) => CHASSIS.find((o) => o.id === c.chassis);
/** Au départ : tout en Gen. 1, une benne, des plaques. Pas d'arme : la foreuse en tient lieu. */
export const neuf = () => ({ chassis: 'polyvalent', garage: ['polyvalent'], fixes: { navigation: 1, generateur: 2, propulseur: 3, foreuse: 4 }, libres: [5, 6, 0], suivant: 7, stock: [['phare1', 1], ['gene1', 2], ['prop1', 3], ['fore1', 4], ['stock1', 5], ['plaque1', 6]].map(([t, id]) => ({ id, t, n: 1 })) });
export const objet = (c, id) => c.stock.find((o) => o.id === id) ?? null;
export const effet = (o, n = o.n) => EQ[o.t].v * (1 + FAMILLES[EQ[o.t].f].pas) ** (n - 1);
/** Tout ce qui est monté, dans l'ordre des emplacements. */
export const montes = (c) => [...FIXES.map((f) => objet(c, c.fixes[f])), ...c.libres.slice(0, chassis(c).libres).map((id) => objet(c, id))].filter(Boolean);
/** Ce que vaut le mécha tel qu'il est monté. */
export function bilan(c) {
  const C = chassis(c), M = montes(c), S = (f) => M.filter((o) => EQ[o.t].f === f), soute = () => Math.round(C.soute + som('stockage')), som = (f) => S(f).reduce((s, o) => s + effet(o), 0), un = (f) => effet(S(f)[0]);
  const frein = M.reduce((s, o) => s + (EQ[o.t].frein ?? 0), 0), armure = C.armure + som('structure'), A = S('atelier'), so = A.find((o) => EQ[o.t].sonar), T = S('combat');
  return { mw: M.reduce((s, o) => s + EQ[o.t].mw, 0), mwMax: un('generateur'), vit: C.vit * un('propulseur') * Math.max(0.6, 1 - frein), fore: C.fore * un('foreuse'), vue: un('navigation'), soute: soute(), benne: soute() * BENNE, armure, encaisse: 100 / (100 + armure), tir: som('combat'), portee: Math.max(0, ...T.map((o) => EQ[o.t].portee)), laser: T.some((o) => EQ[o.t].laser), cad: T.length ? EQ[T[0].t].cad : 1, vb: T.length ? EQ[T[0].t].vb : 1, coups: T.reduce((s, o) => s + EQ[o.t].coups, 0), sonar: so ? effet(so) : 0, soude: A.filter((o) => !EQ[o.t].sonar).reduce((s, o) => s + effet(o), 0) };
}
/** Peut-on monter cet objet là ? Rend null si oui, sinon la raison. */
export function refus(c, place, id) {
  const o = objet(c, id); if (!o) return null; const e = EQ[o.t]; if (typeof place === 'string') { if (e.f !== place) return 'autre famille'; } else { if (FAMILLES[e.f].fixe) return 'emplacement réservé'; if (chassis(c).refuse.includes(e.f)) return `refusé par le châssis ${chassis(c).nom}`; }
  const t = essayer(c, place, id), b = bilan(t); return b.mw > b.mwMax + 1e-6 ? `${b.mw} MW demandés pour ${Math.floor(b.mwMax * 10) / 10}`.replace('.', ',') : null;
}
export function essayer(c, place, id) { const t = { ...c, fixes: { ...c.fixes }, libres: [...c.libres] }; if (typeof place === 'string') t.fixes[place] = id; else { const k = t.libres.indexOf(id); if (id && k >= 0) t.libres[k] = t.libres[place] ?? 0; t.libres[place] = id; } return t; }
export function monter(c, place, id) { if (id && refus(c, place, id)) return false; if (!id && typeof place === 'string') return false; Object.assign(c, essayer(c, place, id)); return true; }
/** Changer de châssis : ce qu'il refuse, et ce qui ne tient plus, retourne en réserve. */
export function changer(c, id) { if (!c.garage.includes(id)) return false; c.chassis = id; const C = chassis(c); c.libres = c.libres.map((o) => (o && C.refuse.includes(EQ[objet(c, o).t].f) ? 0 : o)); while (c.libres.length < C.libres) c.libres.push(0); c.libres = [...c.libres.filter(Boolean), ...c.libres.filter((o) => !o)].slice(0, C.libres); return true; }
export const prixNiveau = (o) => (o.n >= NIVEAU.max ? null : NIVEAU.prix(o.n));
export function ajouter(c, t) { const o = { id: c.suivant++, t, n: 1 }; c.stock.push(o); return o; }
