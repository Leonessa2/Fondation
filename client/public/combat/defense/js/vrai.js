// Le lien avec la vraie colonie : le jeu envoie sa base, l'écran la montre ; chaque geste part au serveur, qui tient seul les comptes. Les mêmes règles, les mêmes nombres : crates/moteur/src/tranchees/.
import { ANNEAU, NB, Terrain, enGen, gen, piece, sorte, tournee } from './terrain.js'; import { FAMILLES, TROUPES, forces, sorties } from './sim.js'; import { SORTES } from './troupes.js'; import { POSE } from './chantier.js';
const Q = typeof location === 'undefined' ? new URLSearchParams() : new URLSearchParams(location.search);
/** 1 : la vraie colonie se prépare ; 2 : une vraie attaque se revoit. */
export const VRAI = Q.has('vrai') ? 1 : Q.has('attaque-reelle') ? 2 : 0;
/** Le terrain écrit par le serveur : « case côtés ouvrage fond paroi autre haut ». */
export function terrain(tuiles, morts = [], mines = null) {
  const T = new Terrain(); if (tuiles.length) T.d = Array(NB).fill(null);
  for (const s of tuiles) { const [c, m, o, ...P] = s.split(' ').map((v) => (v === '-' ? '' : v)), q = { m: +m, o, e: piece(+m, o) }; ['f', 'p', 'g', 'h'].forEach((l, i) => { const k = P[i] || ''; q[l] = k && sorte(k); q['n' + l] = k ? gen(k) : 0; }); T.d[+c] = q; }
  for (const [c, n] of morts) T.m[c] = n; T.neuf(); return mines?.length ? T.mines(mines.map((m) => m[0])) : T;
}
const numerote = (U) => { const n = {}; return U.map((u) => ({ ...u, n: (n[u.s] = (n[u.s] || 0) + 1) })); };
/** La colonie telle que la bataille la lit. */
export function colonie(s) {
  return { parc: s.parc.map(([g, p]) => ({ g, p, gen: Math.max(0, Math.round(p * 2 - 1)) })), poses: Object.fromEntries(s.poses), lignes: [...s.lignes], bouclier: s.bouclier, mun: Object.fromEntries(FAMILLES.map((g, i) => [g, s.mun[i]])), dur: s.dur || '', unites: numerote(s.unites.map((u) => ({ id: u.id, s: u.s, poste: u.poste, x: u.x, absent: 0 }))), bunkers: Object.fromEntries(s.bunkers.map(([c, n, etat]) => [c, { n, etat, fait: '' }])), puits: s.puits || [], mines: (s.mines || []).map(([c, videe]) => ({ c, videe })), C: { robx: 0, fer: 0, prevu: [], fait: 0, monte: [], file: [], pi: {} } };
}
/** La horde, dans la forme des attaques de l'écran. */
export const attaque = (h, jours = 0) => ({ terrier: h.terrier, nom: h.raid ? 'Le raid' : 'La horde', raid: h.raid ? 1 : 0, enjeu: h.raid, ciel: h.ciel, graine: h.graine, cote: h.cote, cuir: h.cuir, jours, G: h.g.map((g) => ({ gal: g.gal ? 1 : 0, L: g.l, x: g.x, cuir: h.cuir })) });
/** Par où chaque groupe est entré, d'après le serveur. */
export function entrees(s, T, D, A) { if (A.terrier !== undefined) { const L = sorties(T, A.terrier); let k = 0; if (L.length) return A.G.map((G) => { const air = TROUPES[G.L[0][0]].air, e = air ? { ...L[0], id: 'c' + L[0].cote, type: 'ciel', R: null, Rs: null, Ra: [] } : L[Math.min(k++, L.length - 1)]; return { G, L: [e], P: [1], vrai: 0, su: 1 }; }); } const f = forces(T, D, A.ciel, A.G.some((g) => g.gal)), L = [...f.sol, ...f.air]; return A.G.map((G, i) => ({ G, L: [L.find((e) => String(e.id) === s.choix[i]) || L[0]], P: [1], vrai: 0, su: 1 })); }
/** Ce que l'Essaim a vu la dernière fois ; la première, rien que la colonie. */
const vu = (s, D) => { if (s) { const d = colonie(s); return { T: terrain(s.tuiles, s.morts, s.mines), poses: d.poses, parc: d.parc, lignes: d.lignes, mun: d.mun, unites: d.unites }; } return { T: new Terrain(), poses: Object.fromEntries(Object.entries(D.poses).filter(([p]) => p[0] === 'b')), parc: D.parc, lignes: D.lignes, mun: D.mun, unites: [] }; };
/** Tout l'écran, à partir de ce que le moteur du jeu dit de la base. */
export function etat(E) {
  const t = E.tranchees, D = colonie(E.scene), M = E.mines || [], T = terrain(t.tuiles, Object.entries(t.morts).map(([c, n]) => [+c, n]), M.map((m) => [m.c])), r = E.regles, f = (k) => POSE[gen(k)];
  D.mines = M; D.unites = numerote(E.vehicules.map((v) => ({ id: v.id, s: v.s, poste: v.poste, absent: v.pret ? 0 : 1 })));
  for (const [c, b] of Object.entries(t.bunkers)) D.bunkers[c] = { n: b.n, etat: b.etat, fait: b.fait || '', part: b.part, du: b.du };
  D.C = { robx: t.robx.length, gens: [...t.robx], libres: E.robx, fer: E.plaques, part: E.partage, allure: E.allure, prevu: t.prevu.map((p) => ({ L: tournee(p.piece, p.r), c: p.c })), fait: t.fait, monte: t.monte.map((m) => ({ c: m.c, l: m.l, k: m.k, f: m.f * f(m.k), de: m.de || '' })), file: [], pi: Object.fromEntries(E.pieges), of: [], ep: null };
  /* les lignes ouvertes disent jusqu'où l'on agit ; les tourelles que les Robx montent ou démontent ne tirent pas encore */ D.lim = limite(E.lignes.length); D.travaux = E.travaux.map(([id, t, f, ote]) => ({ id, t, f, ote, n: E.partage.tours[E.tranchees.tours.findIndex((q) => q.i === E.tourelles[t])] || 0 }));
  return { T, D, jour: terrain(E.ce_jour, [], M.map((m) => [m.c])), mines: M, sortie: t.sortie || null, terrier: E.terrier ? { ligne: E.terrier[0], h: E.terrier[1] } : null, reperee: E.reperee, su: vu(t.vu, D), A: attaque(E.scene.horde), main: t.main.map((q) => q[0]), lot: t.main.map((q) => q[1]), tir: t.tir, reste: Math.max(0, r.prevu_max - D.C.prevu.reduce((n, p) => n + p.L.length, 0)), tx: E.tx, etat: E.etat_pct, arrivee: E.arrivee, maintenant: E.maintenant, creuse_h: E.creuse_h, tourelles: E.tourelles, robxMax: r.robx_max, mx: r.horde.munitions_x, regles: r, vehicules: E.vehicules };
}
/** La dernière couronne où agit la ligne n : la colonie, puis 2 hexagones, puis quatre de plus à chaque ligne (crates/moteur/src/perimetre.rs). */
export const limite = (n) => (n < 2 ? 2 : 4 * n - 4), ligneDe = (c) => { const h = ANNEAU[c] - 2; return h <= 0 ? 1 : h <= 2 ? 2 : ((h - 3) >> 2) + 3; };
/** L'objet de l'Entrepôt pour ce piège. */
export const objet = (k) => `piege_${sorte(k)}_${gen(k)}`;
export const ordonne = (o) => parent !== window && parent.postMessage({ type: 'ordre-defense', ordre: JSON.parse(JSON.stringify(o)) }, location.origin);
export { enGen, SORTES, TROUPES };
