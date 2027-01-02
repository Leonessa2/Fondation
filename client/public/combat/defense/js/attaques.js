// La campagne de l'essai : huit attaques qui s'enchaînent sur le même terrain.
import { exp, hypot } from './calcul.js';
import { Terrain, mil } from './terrain.js';
import { MUN_J, NEUF as CHANTIER, copieC } from './chantier.js';
import { UNITES } from './troupes.js';
import { CIELS_J, RESERVE, SOUFFLE, TROUPES, chances, forces, genreDe, tireAu } from './sim.js';
/** L'Essaim s'endurcit : ce qu'encaisse chaque créature, d'attaque en attaque. */
export const CUIR = [.8, 1.04, 1.2, 1.68, 1.68, 1.44, 2, 2.08];
/** Un groupe : L, ses troupes [type, nombre, départ, durée] ; gal : il sort d'une galerie creusée sous la tranchée. jours : le temps qu'il reste pour s'y préparer. */
export const ATTAQUES = [
  { nom: 'La première horde', ciel: 'clair', graine: 11, jours: 4, dit: 'La barre d’une arrivée montre dans quel état la base en sortira.', G: [{ L: [['gru', 110, 0, 13]] }] },
  { nom: 'Elle cherche ailleurs', ciel: 'clair', graine: 23, jours: 3, dit: 'L’Essaim a vu ta défense. Il vise l’axe le plus faible.', G: [{ L: [['gru', 120, 0, 14]] }, { L: [['cra', 20, 4, 7]] }] },
  { nom: 'Dans le brouillard', ciel: 'brouillard', graine: 37, jours: 3, dit: 'Le radar est aveugle, et tes tourelles voient court.', G: [{ L: [['gru', 130, 0, 15]] }, { L: [['ail', 11, 7, 5]] }] },
  { nom: 'Un raid par les airs', ciel: 'clair', graine: 41, raid: 1, jours: 2, dit: 'Aucune tranchée ne les arrête. Ta flotte aérienne, si.', G: [{ L: [['frelon', 7, 1, 7]] }, { L: [['faucon', 5, 0, 4]] }] },
  { nom: 'Béhémoths sous la pluie', ciel: 'pluie', graine: 53, jours: 4, dit: 'La pluie noie les feux et nourrit les clôtures. Ça creuse sous tes pieds.', G: [{ L: [['beh', 11, 0, 12], ['gru', 120, 4, 14]] }, { gal: 1, L: [['gru', 60, 9, 7]] }] },
  { nom: 'Raid sous l’éclipse', ciel: 'eclipse', graine: 67, raid: 1, jours: 3, dit: 'Saut court depuis Aliare. Dans le noir, on ne tire que sur ce qui est éclairé.', G: [{ L: [['ravageur', 1, 7, 1], ['char', 8, 0, 1]] }, { L: [['fox', 12, 0, 5]] }, { L: [['frelon', 4, 9, 4]] }] },
  { nom: 'Dans la tempête', ciel: 'tempete', graine: 71, jours: 3, dit: 'Le sable couvre le goudron, et la flotte aérienne reste au sol.', G: [{ L: [['gru', 220, 0, 19], ['cra', 34, 6, 9]] }, { gal: 1, L: [['gru', 84, 8, 8]] }] },
  { nom: 'La terre tremble', ciel: 'clair', graine: 89, seisme: 13, jours: 4, dit: 'Un séisme est annoncé : il coincera tes pièges de paroi.', G: [{ L: [['gru', 220, 0, 20]] }, { L: [['beh', 13, 5, 10], ['gru', 70, 6, 9]] }, { L: [['ail', 16, 13, 5], ['beha', 1, 16, 1]] }] },
];
/** Ce que craint un groupe : la moyenne de ce que prendrait chacune de ses troupes, entrée par entrée. */
const crainte = (G, L) => { let p = 0; const s = L.map(() => 0); for (const [t, n] of G.L) { const S = TROUPES[t], q = genreDe(S), w = (S.poids * n) / S.pv; p += w; L.forEach((e, i) => (s[i] += (e.f[q] || 0) * w)); } return s.map((v) => v / p); };
ATTAQUES.forEach((a, i) => { a.cuir = CUIR[i]; for (const G of a.G) G.cuir = CUIR[i]; });
const enAir = (G) => TROUPES[G.L[0][0]].air;
/** La part d'un groupe que cette entrée peut abattre, de 0 à 1. */
export const tenue = (G, e) => { let s = 0, w = 0, pv = 0; for (const [t, n] of G.L) { const S = TROUPES[t]; w += S.poids * n; pv += S.pv * n * (G.cuir || 1); s += (e.f[genreDe(S)] || 0) * S.poids * n; } const q = genreDe(TROUPES[G.L[0][0]]); return 1 - exp(-s / w / pv * 3.4) * (1 - SOUFFLE.coup * (e.las?.[q] || 0)); };
/** Ce que l'on sait d'une attaque. L'ennemi choisit ses entrées sur ce qu'il a vu la dernière fois (su : le terrain et les poses d'alors ; au début, la colonie telle qu'elle était) : ce que l'on change ensuite le surprend. f : les forces d'aujourd'hui.
    Rend pour chaque groupe ses entrées possibles, leurs chances, la vraie, et si le radar l'a vue. */
const VU = new Map();
const NEUF = () => ({ ...DEPART(), T: new Terrain() });
/** L'entrée d'aujourd'hui qui répond à une entrée d'alors : la même porte d'abord, sinon la plus proche. */
const proche = (v, L) => { let b = 0, m = 1e9; const po = (e) => e.R?.cases[e.R.cases.length - 1]; L.forEach((e, k) => { const s = e.type === 'ciel' ? (e.cote === v.cote ? 0 : 9) : hypot(e.x - v.x, e.z - v.z) + (po(e) === po(v) ? 0 : 12); if (s < m) { m = s; b = k; } }); return b; };
export function annonce(a, T, D, su) {
  if (a.raid && D.dur) D = { ...D, dur: '' }; const n0 = su || VU; su ||= NEUF(); const gal = a.G.some((G) => G.gal), cle = a.graine + (D.dur || '') + (D.unites || []).map((f) => +!!f.absent).join(''), V0 = (n0 === VU ? VU : Object.getOwnPropertyDescriptor(n0, 'vu')?.value || Object.defineProperty(n0, 'vu', { value: new Map(), enumerable: false }).vu), Vv = V0.get(cle) || forces(su.T, { ...D, poses: su.poses, parc: su.parc, lignes: su.lignes, mun: su.mun, unites: su.unites }, 'clair', gal), f = forces(T, D, a.ciel, gal), aveugle = CIELS_J[a.ciel].aveugle || CIELS_J[a.ciel].noir, pris = [];
  V0.set(cle, Vv); const N = a.G.map((G, i) => { const choix = (F) => { const q = enAir(G) ? F.air : F.sol.filter((e) => (G.gal ? e.type === 'gal' : e.type === 'front')); return q.length ? q : F.sol; }, L = choix(f), Lv = choix(Vv), ici = Lv.map((v) => proche(v, L)), ecart = (k) => Math.abs(((a.cote - Lv[k].cote + 12) % 8) - 4), pres = i === 0 && a.cote !== undefined ? Math.min(...Lv.map((_, k) => ecart(k))) : -1, Qv = chances(crainte(G, Lv), (k) => pres >= 0 ? ecart(k) > pres : pris.some((p) => p.id === Lv[k].id || (enAir(G) && Math.abs(((p.cote - Lv[k].cote + 12) % 8) - 4) < 2))), kv = tireAu(Qv, a.graine * 31 + i * 7 + (D.partie || 0) * 113), vrai = ici[kv], Q = L.map(() => 0), su_ = i === 0 && !aveugle ? 1 : 0; Qv.forEach((p, k) => (Q[ici[k]] += p)); pris.push(Lv[kv]); return { G, L, P: su_ ? Q.map((_, k) => +(k === vrai)) : Q, vrai, su: su_ }; });
  return { N, f };
}
/** Une supposition : l'entrée la plus probable de chaque groupe, puis les suivantes à chaque nouvel essai (k). */
export const suppose = (N, k = 0) => N.map((g, i) => { if (g.su) return g.vrai; const O_ = g.P.map((p, c) => [p, c]).filter((q) => q[0] > .1).sort((x, y) => y[0] - x[0]); return O_[(i ? Math.floor(k / 2) : k) % O_.length][1]; });
/** L'attaque prête à jouer, chaque groupe à son entrée. */
export function monte(a, N, choix) { const vagues = []; N.forEach(({ G, L }, i) => { const e = L[choix[i]]; for (const [j, [type, n, t, dure]] of G.L.entries()) vagues.push({ x: G.x?.[j], type, n, t, dure, ent: i, gal: e.type === 'gal', cote: e.cote, route: e.R && (TROUPES[type].char ? e.R : e.Rs), autres: e.Ra, de: a.terrier !== undefined && TROUPES[type].air ? mil(a.terrier) : undefined }); }); return { terrier: a.terrier, cuir: a.cuir, graine: a.graine, ciel: a.ciel, raid: a.raid, enjeu: a.enjeu, seisme: a.seisme, vagues }; }
/** Ce que possède la colonie au départ : neuf tourelles en trois lignes, dont cinq posées, leurs munitions, et ses troupes. */
export const DEPART = () => ({
  parc: [{ g: 'normale', gen: 2 }, { g: 'percante', gen: 2 }, { g: 'normale', gen: 1 }, { g: 'siege', gen: 1 }, { g: 'percante', gen: 1 }, { g: 'magique', gen: 1 }, { g: 'chaos', gen: 1 }, { g: 'siege', gen: 0 }, { g: 'magique', gen: 0 }],
  poses: { b0: 1, b7: 0, b3: 2, b5: 3, b6: 5 }, lignes: ['barrage', 'concentre', 'concentre'], bouclier: 70, mun: { normale: 60, percante: 45, siege: 30, magique: 25, chaos: 20 }, prod: 'normale',
  C: CHANTIER(), unites: UNITES(), bunkers: {},
});
export const copieD = (D) => ({ ...D, poses: { ...D.poses }, lignes: [...D.lignes], mun: { ...D.mun }, C: copieC(D.C), unites: D.unites.map((f) => ({ ...f })), bunkers: Object.fromEntries(Object.entries(D.bunkers || {}).map(([c, b]) => [c, { ...b }])) });
/** Chaque jour, l'Assembleuse livre la famille de munitions qu'on lui a demandée, tant qu'il reste de la place dans la réserve. */
export const livre = (D) => { D.mun[D.prod] = Math.min(RESERVE, (D.mun[D.prod] || 0) + MUN_J); };
