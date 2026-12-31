// La défense de la colonie, en règles seules : ni image, ni hasard caché. La même entrée donne toujours la même attaque (le serveur calcule, le replay montre).
// L'ennemi suit la tranchée que le joueur a creusée. Les insectes la remplissent ; les véhicules y roulent en colonne.
import { atan, atan2, cos, exp, hypot, sin } from './calcul.js';
import { BASE, ECH, DOUVE, NB, P, cel, hexa, mil, pieges, voisine } from './terrain.js';
import { BUNKER, SORTES, bunker, expose, leve, mene, ronde, VOIES } from './troupes.js';
export { BASE, NB, P, PORTES, cel, mil } from './terrain.js';

/** Le temps qu'il fait : les dangers du jeu (dangers.toml), et ce qu'ils changent ici. vue : jusqu'où une tourelle voit. tir : la part des tirs qui portent. */
export const CIELS_J = {
  clair: { nom: 'Ciel clair', vue: 99, tir: 1, sol: 1, air: 1 },
  brouillard: { nom: 'Brouillard', vue: 6.2, tir: .85, sol: 1, air: .9, aveugle: 1 },
  pluie: { nom: 'Pluie', vue: 99, tir: .9, sol: .85, air: .9, noie: 1, arc: 1.9 },
  tempete: { nom: 'Tempête de sable', vue: 7, tir: .75, sol: .75, air: 0, aveugle: 1, sable: 1 },
  eclipse: { nom: 'Éclipse', vue: 5.6, tir: 1, sol: 1, air: 1, noir: 1 },
};
export const COTES = ['Ouest', 'Nord-ouest', 'Nord', 'Nord-est', 'Est', 'Sud-est', 'Sud', 'Sud-ouest'].map((nom, i) => { const a = [180, 240, 270, 300, 0, 60, 90, 120][i] * Math.PI / 180; return { nom, a: a - Math.round(a / 6.28319) * 6.28319, x: BASE.x + cos(a) * 25, z: BASE.z + sin(a) * 21 }; });
const tourne = (d) => d - Math.round(d / 6.28319) * 6.28319, borne = (v, a, b) => Math.max(a, Math.min(b, v));
/** Le côté du monde où se trouve un point. */
export const versOu = (x, z) => { const a = atan2(z - BASE.z, x - BASE.x); let b = 0, m = 9; COTES.forEach((c, i) => { const d = Math.abs(tourne(c.a - a)); if (d < m) { m = d; b = i; } }); return b; };

/* ------------------------------------------------------------------ les troupes, les tourelles, les flottes */
export const TROUPES = {
  gru: { nom: 'Grouillants', arm: 'legere', pv: 52, v: 1.75, r: .18, k: .36, coup: 1.1, cad: .85, poids: 1 },
  cra: { nom: 'Cracheurs', arm: 'legere', pv: 84, v: 1.25, r: .26, k: .42, coup: 4.2, cad: 2.4, portee: 3.2, poids: 2 },
  beh: { nom: 'Béhémoths', arm: 'lourde', pv: 980, v: .80, r: .50, k: .80, coup: 20, cad: 2.6, lourd: 1, poids: 9 },
  ail: { nom: 'Ailés', arm: 'legere', pv: 58, v: 2.3, r: .26, k: .46, coup: 1.7, cad: 1.4, air: 1, poids: 1.4 },
  beha: { nom: 'Béhémoths ailés', arm: 'lourde', pv: 1500, v: 1.0, r: .9, k: 1.2, coup: 22, cad: 2.6, air: 1, poids: 16 },
  // les véhicules d'un raid : les classes du jeu (flottes.toml), leur armure et leur allure. long : leur demi-longueur.
  fox: { nom: 'Buggys', arm: 'legere', pv: 190, v: 1.9, r: .34, k: .46, long: .50, coup: 6, cad: 1.4, portee: 3.4, char: 1, poids: 4 },
  char: { nom: 'Destroyers', arm: 'lourde', pv: 460, v: 1.05, r: .39, k: .52, long: .59, coup: 24, cad: 2.6, portee: 4.4, char: 1, poids: 9 },
  ravageur: { nom: 'Cuirassés', arm: 'lourde', pv: 1100, v: .80, r: .52, k: .66, long: .85, coup: 46, cad: 3, portee: 5.2, char: 1, poids: 18 },
  faucon: { nom: 'Chasseurs', arm: 'legere', pv: 150, v: 4.4, r: .4, k: .50, coup: 5, cad: .7, portee: 5, air: 1, passe: 1, poids: 4 },
  frelon: { nom: 'Bombardiers', arm: 'moyenne', pv: 330, v: 1.7, r: .5, k: .62, coup: 26, cad: 2.8, portee: 1, air: 1, poids: 8 },
};
for (const s in TROUPES) TROUPES[s].k *= ECH; // à l'image seulement : les règles gardent r et long
/** Les dégâts selon l'armure : la table du jeu (flottes.toml). */
export const ARMURE = { normale: { legere: 1, moyenne: 1.5, lourde: 1 }, percante: { legere: 2, moyenne: .75, lourde: 1 }, siege: { legere: 1, moyenne: .5, lourde: 1 }, magique: { legere: 1.25, moyenne: .75, lourde: 2 }, chaos: { legere: 1, moyenne: 1, lourde: 1 } };
/** Les familles de tourelles du Périmètre. La portée, la cadence et le nombre de coups d'un chargeur sont propres à cette idée : le jeu n'en a pas encore. */
export const TIRS = {
  normale: { nom: 'Normale', dg: 22, cad: .75, portee: 6.6, coups: 44 },
  percante: { nom: 'Perçante', dg: 33, cad: 1.45, portee: 8.4, coups: 26 },
  siege: { nom: 'Siège', dg: 30, cad: 2.6, portee: 9.0, min: 3.4, zone: 1.1, max: 5, coups: 16 },
  magique: { nom: 'Magique', dg: 50, cad: 1.9, portee: 6.2, coups: 20 },
  chaos: { nom: 'Chaos', dg: 30, cad: 1.1, portee: 6.2, coups: 32 },
};
export const FAMILLES = Object.keys(TIRS), GEN = [.5, 1, 1.5]; // 15, 30, 45 de puissance
/** Un chargeur pèse 10 kg : ce qu'une tourelle tire en un combat dans le jeu (D862). Vide, elle se tait. */
export const CHARGEUR = 10, RECHARGE = { base: 3.2, depot: 4.5 }, FABRIQUE = 60, RESERVE = 150;
/** Les modules de tir : un par ligne du Périmètre, avec les chiffres du jeu (production.toml). mun : ce que la ligne brûle. */
export const MODULES = { barrage: { nom: 'Barrage', tirs: 2, puis: .52, recu: 1, mun: 1.5 }, concentre: { nom: 'Concentré', tirs: 1, puis: 1.15, garde: 1, recu: 1, mun: 1 }, surcharge: { nom: 'Surcharge', tirs: 1, puis: 1.3, usure: .5, recu: 1, mun: 1 }, rempart: { nom: 'Rempart', tirs: 1, puis: .95, recu: .7, mun: 1 } };
/** Une ligne sans module tire comme elle est. */
const SANS = { nom: '', tirs: 1, puis: 1, recu: 1, mun: 1 }, mod = (m) => MODULES[m] || SANS;
/** Les places de tourelle : huit bastions dans la colonie (b0 à b7), et une au bord de chaque tuile creusée (d suivi de son numéro). */
export const ANGLES = [138, 114, 66, 42, -42, -66, -114, -138];
export const BASTIONS = ANGLES.map((a, i) => { const q = a * Math.PI / 180, r = BASE.r * .93; return { id: 'b' + i, x: BASE.x + cos(q) * r, z: BASE.z + sin(q) * r, a: q, haut: 1, base: 1 }; });
export function places(T) { const L = [...BASTIONS]; for (let c = 0; c < NB; c++) { const q = T.d[c]; if (!q || !q.e) continue; const [x, z] = mil(c); L.push({ id: 'd' + c, c, x: x + q.e[0], z: z + q.e[1], a: atan2(z - BASE.z, x - BASE.x), haut: q.o === 'poste' ? 2 : 1 }); } return L; }
/** Du bord, une tourelle domine la tranchée : +15 % de portée ; +30 % depuis un poste de tir. */
export const porte = (g, haut, base) => TIRS[g].portee * (base ? 1 : 1 + .15 * haut);
/** Une place dehors est ravitaillée si un dépôt de munitions la touche. */
export const ravitaille = (T, p) => { if (p.base) return 'base'; for (let k = 0; k < 6; k++) { const v = voisine(p.c, k); if (v >= 0 && T.d[v]?.o === 'depot') return 'depot'; } return ''; };
const alea = (g) => () => { g |= 0; g = (g + 0x6D2B79F5) | 0; let t = Math.imul(g ^ (g >>> 15), 1 | g); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
/** Ce que font les pièges. Trois pièges différents sur le même ennemi s'enchaînent : +35 % de dégâts pour chacun après le premier. */
export const SUITE = .35, LIEN = 6;
/** L'Essaim s'endurcit : d'une attaque à l'autre, il résiste mieux à ce qui l'a le plus tué (une famille de tourelles ou un piège). D.dur le retient ; les raids d'une autre planète n'en ont que faire. */
export const DUR = .55;
/** Une bête qui court longtemps dans une tranchée s'essouffle : passé dix tuiles elle ralentit et frappe moins fort ; à cinquante, elle est à bout. Les véhicules, eux, roulent. Rend la part de fatigue, de 0 à 1. */
export const SOUFFLE = { de: 10, a: 50, vite: .35, coup: .5 }, souffle = (tuiles) => borne((tuiles - SOUFFLE.de) / (SOUFFLE.a - SOUFFLE.de), 0, 1);
const insecte = (S) => !S.char && !S.passe && S !== TROUPES.frelon;
/** Ce qui a le plus tué pendant cette attaque, si cela compte vraiment. */
export const endurcit = (S) => { const Z = {}; for (const f of S.pg) Z[f.k] = (Z[f.k] || 0) + f.tues; for (const w of S.tours) Z[w.g] = (Z[w.g] || 0) + w.tues; const b = Object.entries(Z).sort((a, c) => c[1] - a[1])[0]; return b && b[1] >= S.n * .12 ? b[0] : ''; };
/** Une attaque est tenue si la colonie en sort avec moins de la moitié des dégâts qu'une attaque peut faire (5 % au plus). */
export const TENUE = 2.5;
export const EFFETS = { goudron: { long: 1.25, frein: .5 }, pics: { long: .85, dg: 44, max: 10, cad: 2.2, lourd: 70 }, feu: { long: .98, dps: 46, dure: 3.2, cad: 8 }, belier: { long: .85, dg: 48, max: 16, cad: 4, lourd: 75 }, broyeur: { long: .75, dps: 115, max: 4, lourd: 130 }, cloture: { long: .95, dps: 14 },
  gel: { long: .98, dg: 26, fige: 3, cad: 4.5 }, acide: { long: 1.1, dps: 2, dure: 6 }, catapulte: { long: .8, dg: 18, max: 10, cad: 6.5 }, machoires: { long: .6, dg: 420, tient: 4, cad: 9 }, baril: { long: .9, dg: 150, lourd: 320, R: 2.5 }, leurre: { long: 1, pv: 650 }, barricade: { long: 0 },
  dards: { long: 3.2, dg: 21, max: 2, cad: 1.1 }, spores: { long: 1.1, max: 7, dure: 5, dps: 30, cad: 10 }, pilon: { long: .85, dg: 95, max: 12, lourd: 190, cad: 5 }, fleau: { long: .7, dg: 30, max: 8, lourd: 64, cad: 1.25 }, laser: { long: 1.2, dps: 52, max: 2 } };
/** Ce qu'une génération ajoute : des coups plus forts, un piège plus vite prêt, un effet qui dure. */
export const GEN_P = [0, { dg: 1, cad: 1, dure: 1, frein: 1, vaut: 1 }, { dg: 1.5, cad: .88, dure: 1.3, frein: .82, vaut: 1.6 }, { dg: 2.2, cad: .76, dure: 1.6, frein: .66, vaut: 2.6 }];
/** Gelée ou rongée, une carapace cède mieux. */
export const FRAGILE = { gel: 1.6, acide: 1.35, gros: 1.6 };
export const genreDe = (S) => (S.air ? 'air' : S.char ? 'char' : S.lourd ? 'lourd' : 'petit');

/** Les tourelles posées. D : { parc: [{ g, gen }], poses: { place: rang dans le parc }, lignes: [module × 3], mun: { famille: kg } }. Trois tourelles par ligne, dans l'ordre du parc. */
export const tourelles = (D, T) => { const L = places(T), R = []; for (const p of L) { const t = D.poses[p.id]; if (t === undefined) continue; const w = D.parc[t], M = mod(D.lignes[(t / 3) | 0]), S = TIRS[w.g]; R.push({ i: R.length, t, p, g: w.g, gen: w.gen, M, x: p.x, z: p.z, S, portee: porte(w.g, p.haut, p.base), dg: S.dg * (w.p ?? GEN[w.gen]) * M.puis, cad: S.cad / M.tirs, kg: (CHARGEUR / S.coups) * M.mun / M.tirs, rav: ravitaille(T, p), rech: .3 + R.length * .13, cible: null, tues: 0, tires: 0 }); } return R; };

/** Une attaque. A : { graine, ciel, raid, seisme, vagues: [{ type, n, t, dure, ent, route | cote }] }. */
export class Bataille {
  constructor(T, D, A) {
    this.dur = A.raid ? '' : D.dur || ''; this.T = T.copie(); this.K = CIELS_J[A.ciel || 'clair']; this.A = A; this.t = 0; this.r = alea(A.graine || 1); this.E = []; this.ev = []; this.n = 0; this.tues = 0; this.poids = 0; this.poidsTues = 0; this.fin = 0; this.morts = new Float32Array(NB); this.arrives = 0; this.epaves = [];
    this.bou = this.bou0 = D.bouclier ?? 100; this.tirs = 0; this.rates = 0; this.mun = { ...D.mun }; this.brulees = {}; this.muets = 0;
    this.tours = tourelles(D, T); this.recu = 1; this.degats = 0; D.lignes.forEach((m, l) => { if (this.tours.some((w) => ((w.t / 3) | 0) === l)) { this.recu *= mod(m).recu; this.degats += mod(m).usure || 0; } }); this.usure = this.degats;
    // chacune part avec son chargeur, tant qu'il en reste de sa famille : partagé entre toutes celles qui la tirent
    for (const g of FAMILLES) { const L = this.tours.filter((w) => w.g === g); L.forEach((w, i) => { const q = Math.min(CHARGEUR, (this.mun[g] || 0) / (L.length - i)); w.ch = q; this.mun[g] = (this.mun[g] || 0) - q; }); }
    this.pg = pieges(this.T).map((f, i) => ({ ...f, i, feu: 0, pret: 0, tues: 0, te: -9, casse: 0 })); this.feux = this.pg.filter((f) => f.k === 'feu'); this.clot = this.pg.filter((f) => f.k === 'cloture'); this.combo = 0; this.leurres = this.pg.filter((f) => f.k === 'leurre').map((f) => ({ id: 'L' + f.i, leurre: f, x: f.x, z: f.z, pv: EFFETS.leurre.pv * GEN_P[f.n].dg, pv0: EFFETS.leurre.pv * GEN_P[f.n].dg, nb: 0 }));
    this.bunkers = []; for (let c = 0; c < NB; c++) if (this.T.d[c]?.o === 'bunker') { const b = D.bunkers?.[c] || { n: 1, etat: 100 }, [x, z] = mil(c); this.bunkers.push({ c, x, z, n: b.n, pv: BUNKER.pv * b.etat / 100, pv0: BUNKER.pv, L: [] }); } this.parK = new Map(this.bunkers.map((b) => [b.c, b])); this.lieuK = (c) => { const b = this.parK.get(c); return b ? [b.x, b.z] : [BASE.x, BASE.z]; }; this.files = {}; this.flaques = [];
    this.amis = leve((D.unites || []).map((u) => (u.poste[0] === 'k' && !(this.parK.get(+u.poste.slice(1))?.pv > 0) ? { ...u, poste: 'base' } : u)), this.lieuK, this.K.air); for (const w of this.amis) { w.s = this.r(); w.dedans = w.u.poste[0] === 'k' ? this.parK.get(+w.u.poste.slice(1)) : null; if (w.S.siege && w.u.poste[0] === 'v') w.T = w.S.siege; else w.T = w.S; }
    let t1 = 0; const o = {}; for (const v of A.vagues) { const S = TROUPES[v.type]; for (let i = 0; i < v.n; i++) {
      const e = { id: this.n++, g: v.type, S, pv: S.pv * (this.A.cuir || 1) * (.92 + .16 * this.r()), pv0: S.pv * (this.A.cuir || 1), vit: S.v * (S.char ? 1 : .90 + .20 * this.r()), a: 0, s: this.r(), etat: 0, coup: this.r() * S.cad, lent: 0, ent: v.ent || 0, rang: i / Math.max(1, v.n - 1), x: 0, z: 0, vx: 0, vz: 0, v: 0 };
      if (S.air) { /* ce qui vole se moque des tranchées : un large front, d'un sixième du ciel, venu de plus loin */ const a = COTES[v.cote].a + (this.r() - .5) * (v.n > 1 ? 1.25 : .5), l = 25 + this.r() * 7; e.x = BASE.x + cos(a) * l; e.z = BASE.z + sin(a) * l; e.fa = COTES[v.cote].a; e.fd = tourne(a - e.fa); e.fl = l; e.t0 = (v.t || 0) + (i / v.n) * (v.dure ?? 5); e.a = atan2(-(BASE.z - e.z), BASE.x - e.x); e.cap = -e.a; }
      else { e.R = v.route; if (v.autres?.length && !S.char) { const u = this.r(); e.R = v.autres.length > 1 ? (u < .5 ? e.R : v.autres[u < .8 ? 0 : 1]) : u < .65 ? e.R : v.autres[0]; } e.gal = v.gal ? 1 : 0; e.lat = S.char ? (S.long > .7 ? 0 : (i % 2 ? .43 : -.43)) : S.lourd ? (e.s - .5) * .4 : (e.s - .5) * 1.5; if (S.char) e.v = e.vit; e.voie = e.lat; e.d = 0; e.t0 = (v.t || 0) + (S.char ? ((i / (S.long > .7 ? 1 : 2)) | 0) * (S.long * 3.4 / S.v) + (i % 2) * .5 : (i / v.n) * (v.dure ?? Math.min(9, v.n * .11))); const p = e.R.point(0, e.lat, 0, o); e.x = p.x; e.z = p.z; e.a = -p.t; e.i = 0; }
      t1 = Math.max(t1, e.t0); this.E.push(e); this.poids += S.poids; } } this.t1 = t1; this.tmax = 190; for (const e of this.E) if (e.R) this.tmax = Math.max(this.tmax, e.t0 + 60 + e.R.L / (e.S.v * this.K.sol * .55)); // assez pour aller au bout de la plus longue tranchée
  }
  dit(o) { o.t = this.t; this.ev.push(o); }
  /** Ce qui n'est pas encore parti marche déjà, loin derrière le début de sa route : chacun arrive au départ juste à son heure. reste : les secondes avant que l'attaque compte. Pose e.loin, e.bx, e.bz. */
  approche(reste = 0) {
    const t = this.t - reste, F = (this.colonne ||= this.E.filter((e) => e.S.char).sort((a, b) => a.t0 - b.t0)); for (const e of this.E) if (e.etat === 0) e.loin = Math.max(0, e.t0 - t) * e.vit * (e.S.air ? this.K.air || .5 : this.K.sol);
    // une colonne garde ses distances avant même d'entrer
    for (let i = 0; i < F.length; i++) { const e = F[i]; if (e.etat !== 0) continue; for (let j = 0; j < i; j++) { const q = F[j]; if (q.etat > 2 || q.R !== e.R || Math.abs(q.lat - e.lat) >= .5) continue; e.loin = Math.max(e.loin, (q.etat ? -q.d : q.loin) + e.S.long + q.S.long + .7); } }
    for (const e of this.E) if (e.etat === 0) { if (e.S.air) { /* en l'air, on arrive serrés, puis on s'ouvre en éventail */ const p = (l) => { const u = borne(l / 17, 0, 1), k = 1 - .84 * u * u * (3 - 2 * u), h = e.fa + e.fd * k; return [BASE.x + cos(h) * (e.fl + l), BASE.z + sin(h) * (e.fl + l)]; }, A = p(e.loin), B = p(e.loin - .2); e.bx = A[0]; e.bz = A[1]; e.ba = atan2(-(B[1] - A[1]), B[0] - A[0]); continue; } const c = cos(e.a), n = -sin(e.a), /* au loin, l'Essaim court par paquets qui s'écartent et se croisent, la queue plus large que la tête ; tout se resserre à l'entrée de la tranchée */ p = Math.floor(e.s * 997) % 9, m = Math.min(1, e.loin / 9), w = e.S.air || e.S.char ? 0 : (e.lat * .045 * e.loin + sin(p * 2.4 + e.ent) * .052 * e.loin * (.45 + .55 * Math.min(1, e.t0 / 9)) + sin(e.loin * .19 + p * 1.7) * .55 + sin(e.loin * .35 + e.s * 40) * .22) * m, l = e.loin + (e.S.air || e.S.char ? 0 : (sin(p * 3.9 + 1) + 1) * 1.1 * m * m); e.bx = e.x - c * l - n * w; e.bz = e.z - n * l + c * w; }
  }
  pas(dt = .05) {
    if (this.fin) return; this.t += dt; const { t } = this; if (this.A.seisme && !this.tremble && t >= this.A.seisme) { this.tremble = t; this.dit({ k: 'seisme' }); for (const f of this.pg) if (f.lieu === 'p') f.pret = f.cale = t + 9; for (const e of this.E) if (e.etat === 1 && !e.S.air) e.lent = 1.6; }
    const G = (this.G ||= new Map()); G.clear(); const V = [], CH = []; for (const e of this.E) { if (e.etat === 0 && t >= e.t0 && !(e.S.char && this.E.some((q) => q.S.char && (q.etat === 1 || q.etat === 2) && (q.R === e.R ? Math.abs(q.lat - e.lat) < .5 && q.d < e.S.long + q.S.long + .7 : hypot(q.x - e.x, q.z - e.z) < e.S.long + q.S.long + .5)))) { e.etat = 1; if (e.gal && !(this.trous ||= {})[e.ent]) { this.trous[e.ent] = 1; this.dit({ k: 'galerie', x: e.x, z: e.z }); } } if (e.etat === 1 || e.etat === 2) { V.push(e); if (e.S.char) CH.push(e); if (!e.S.air) { const k = (Math.floor(e.x) + 60) * 256 + Math.floor(e.z) + 60; const L = G.get(k); if (L) L.push(e); else G.set(k, [e]); } } }
    this.dehors = this.amis.filter((w) => !w.air && w.pv > 0 && expose(w.u.poste)); this.hauts = this.amis.filter((w) => w.air && w.pv > 0 && expose(w.u.poste)); for (const w of this.leurres) if (w.pv > 0) this.dehors.push(w); for (const w of this.dehors) w.nb = 0;
    for (const e of V) if (e.etat > 2) continue; else if (e.S.air) this.vole(e, dt); else if (e.S.char) this.roule(e, dt, CH); else this.court(e, dt, G);
    this.toxique(dt, V); this.lumiere(V); this.pieges(dt, V); for (const w of this.tours) this.tour(w, dt, V); this.troupes(dt, V);
    if (t > this.t1 && !this.E.some((e) => e.etat < 3)) this.finit(); else if (t > this.tmax || (this.A.raid && this.tl && t - this.tl > 60 && !this.E.some((e) => e.S.char && e.etat < 2)) || this.degats >= 5) this.finit();
  }
  finit() { this.fin = this.t; for (const w of this.tours) this.mun[w.g] += w.ch; this.part = this.poidsTues / this.poids; this.tenue = this.degats - this.usure < TENUE; this.dit({ k: 'fin' }); }
  /** Dans le noir, on ne tire loin que sur ce qui est éclairé : près d'un feu, d'une clôture, d'une flotte. */
  lumiere(V) { /* l'Éclaireur désigne ce qu'il survole : on le voit de loin par tous les temps, et les coups portent mieux */ for (const w of this.amis) if (w.S.phare && w.pv > 0 && w.u.poste !== 'base') for (const e of V) if (hypot(w.x - e.x, w.z - e.z) < w.S.phare) e.mire = this.t + .8; if (!this.K.noir) return; for (const e of V) { let l = 0; for (const f of this.feux) if (hypot(f.x - e.x, f.z - e.z) < 3.6) l = 1; if (!l) for (const f of this.clot) if (hypot(f.x - e.x, f.z - e.z) < 2.2) l = 1; if (!l) for (const w of this.amis) if (w.pv > 0 && hypot(w.x - e.x, w.z - e.z) < (w.u.poste === 'base' ? 2.6 : 3.6)) l = 1; if (!l) for (const b of this.bunkers) if (b.pv > 0 && hypot(b.x - e.x, b.z - e.z) < 5) l = 1; e.vu = l; } }
  voit(d, e) { return d <= this.K.vue || (this.K.noir && e.vu) || e.mire > this.t; }
  /** Ce qui vole : les Ailés et les Bombardiers tournent autour de la base, les Chasseurs passent et repassent. */
  vole(e, dt) {
    const S = e.S, X = BASE.x - e.x, Z = BASE.z - e.z, l = hypot(X, Z) || 1; let v = e.vit * (this.K.air || .5), vx, vz;
    if (S.passe) { if (e.sort ? l > 12 + e.s * 3 : l < 2.2) e.sort = e.sort ? 0 : 1; const but = atan2(Z, X), w = e.sort ? (l < 7 ? 0 : tourne(but + (e.s < .5 ? 1.5 : -1.5) - e.cap) * .5) : tourne(but + (e.s - .5) * .3 - e.cap); e.cap += borne(w, -1.7 * dt, 1.7 * dt); vx = cos(e.cap); vz = sin(e.cap); if (l < BASE.dome + 4.5 && !e.sort) { if (e.etat === 1) this.arrive(e); } }
    else if (l > BASE.dome + .9 + e.s * .8) { const w = sin(this.t * .6 + e.s * 6.28) * .45 * borne((l - 9) / 9, 0, 1), c = cos(w), n = sin(w); vx = (X * c - Z * n) / l; vz = (X * n + Z * c) / l; e.etat = 1; } else { if (e.etat === 1) this.arrive(e); const s = e.s < .5 ? 1 : -1; vx = Z / l * s * .5; vz = -X / l * s * .5; v *= .6; }
    const k = 1 - exp(-dt * (S.passe ? 12 : 7)); e.vx += (vx * v - e.vx) * k; e.vz += (vz * v - e.vz) * k; e.x += e.vx * dt; e.z += e.vz * dt; e.a = atan2(-e.vz, e.vx); e.v = v;
    if (this.bunkers.length) this.crache(e, dt); if (this.hauts.length && (e.ca = (e.ca || 0) - dt) <= 0) for (const w of this.hauts) if (hypot(w.x - e.x, w.z - e.z) < 2.6) { e.ca = S.cad * (.9 + .3 * this.r()); this.blesse(e, w, S.coup * 1.4); break; }
    if (e.etat === 2 && !e.sort) this.frappeBase(e, dt);
  }
  /** Un coup porté à une unité ; perdue, elle manque à l'attaque suivante. */
  blesse(e, w, d) { this.dit({ k: 'assaut', id: e.id, ami: w.id }); w.pv -= d; if (w.pv <= 0) { w.perdu = this.t; this.dit({ k: 'perdu', ami: w.id }); } }
  /** Ce qui tire de loin ou vole crache sur un bunker en passant, sans s'arrêter ; trois à la fois au plus. Enterré, on ne le voit plus tant qu'il est à moitié debout. */
  crache(e, dt) {
    if ((e.cb = (e.cb ?? this.r() * e.S.cad) - dt) > 0) return; const l = Math.max(e.S.portee || 0, 2.6) + .5; for (const b of this.bunkers) { if (b.pv <= 0 || (b.n > 2 && b.pv > b.pv0 * BUNKER.cache / 100) || hypot(b.x - e.x, b.z - e.z) > l) continue; b.L = b.L.filter((q) => q.t > this.t && q.id !== e.id); if (b.L.length > 2) continue; e.cb = e.S.cad * (.9 + .3 * this.r()); b.L.push({ id: e.id, t: this.t + e.S.cad * 1.3 }); b.pv -= e.S.coup * 1.25 * (b.n > 1 ? .4 : 1); this.dit({ k: 'assaut', id: e.id, bk: b.c }); if (b.pv <= 0) { b.pv = 0; this.dit({ k: 'ruine', c: b.c }); for (const w of this.amis) if (w.dedans === b && w.pv > 0) { w.pv = 0; w.perdu = this.t; this.dit({ k: 'perdu', ami: w.id }); } } return; }
  }
  arrive(e) { e.etat = 2; this.arrives++; this.ta ||= this.t; this.tl = this.t; (this.parEnt ||= {})[e.ent] = (this.parEnt[e.ent] || 0) + e.S.poids; }
  frappeBase(e, dt) {
    if ((e.coup -= dt) > 0) return; const S = e.S; e.coup = S.cad * (.85 + .3 * this.r()); this.dit({ k: 'assaut', id: e.id }); let d = S.coup * (1 - SOUFFLE.coup * (e.las || 0)); if (this.bou > 0) { const q = Math.min(this.bou, d * .25); this.bou -= q; d -= q * 4; if (this.bou <= 0) this.dit({ k: 'bouclier' }); } if (d > 0) { /* le bouclier est tombé : ce qui s'abritait derrière se bat à découvert, et prend sa part des coups */ if (this.bou <= 0 && this.r() < .35) { let b = null, m = 5; for (const w of this.amis) if (w.pv > 0 && w.u.poste === 'base' && (!w.air || e.S.air)) { const l = hypot(w.x - e.x, w.z - e.z); if (l < m) { m = l; b = w; } } if (b) { this.blesse(e, b, d * 1.2); return; } } const a = this.degats; this.degats = Math.min(5, a + d * .0055 * this.recu); (this.degEnt ||= {})[e.ent] = (this.degEnt[e.ent] || 0) + this.degats - a; }
  }
  /** Un renfort en travers de la route est une proie : on s'arrête pour lui. */
  proie(e, portee) { let b = null, m = portee; for (const w of this.dehors) { const d = hypot(w.x - e.x, w.z - e.z); if (d < m && (w.nb < 9 || e.pr === w)) { m = d; b = w; } } if (b) b.nb++; e.pr = b; return b; }
  frappeProie(e, w, dt) { if ((e.coup -= dt) > 0) return; const S = e.S; e.coup = S.cad * (.85 + .3 * this.r()); this.dit({ k: 'assaut', id: e.id, ami: w.id }); w.pv -= S.coup * (S.char ? (w.leurre ? 9 : 1.6) /* un canon balaie un leurre en quelques obus */ : 1.9 * (1 - SOUFFLE.coup * (e.las || 0))); if (w.pv <= 0) { w.perdu = this.t; if (w.leurre) { w.leurre.casse = this.t; this.dit({ k: 'casse', i: w.leurre.i }); } else this.dit({ k: 'perdu', ami: w.id }); } }
  /** Les insectes : ils remplissent la route, se bousculent, puis se répandent autour du bouclier. */
  court(e, dt, G) {
    const S = e.S, K = this.K, o = (this.o ||= {}); if (e.etat === 1) e.las = souffle((e.d - e.R.d0) / P); let v = e.vit * K.sol * (1 - SOUFFLE.vite * (e.las || 0)); e.lent = Math.max(0, e.lent - dt); if (e.lent > 0) v *= S.lourd ? .72 : .45; if (e.eng > 0) { e.eng -= dt; v *= (S.lourd ? .7 : .5) * (e.engK || 1); } if (e.gele > 0 || e.pris > 0) { e.gele = Math.max(0, (e.gele || 0) - dt); e.pris = Math.max(0, (e.pris || 0) - dt); v = 0; e.vv = 0; } let ox = 0, oz = 0, pres = null, pl = .95;
    const I = Math.floor(e.x) + 60, J = Math.floor(e.z) + 60; for (let i = I - 1; i <= I + 1; i++) for (let j = J - 1; j <= J + 1; j++) { const L = G.get(i * 256 + j); if (L) for (const q of L) { if (q === e) continue; const X = e.x - q.x, Z = e.z - q.z, ra = S.r + q.S.r; if (!(e.fou > 0) && (Math.abs(X) > ra || Math.abs(Z) > ra)) continue; const l = hypot(X, Z) || .01; if (e.fou > 0 && l < pl && !(q.fou > 0)) { pl = l; pres = q; } if (l < ra) { const f = ((ra - l) / ra) * (S.lourd && !q.S.lourd ? .15 : 1.25); ox += (X / l) * f; oz += (Z / l) * f; } } }
    for (const w of this.dehors) { const X = e.x - w.x, Z = e.z - w.z, l = hypot(X, Z) || .01, ra = .52 + S.r; if (l < ra) { ox += X / l * (ra - l) * 3; oz += Z / l * (ra - l) * 3; } }
    if (e.fou > 0) { e.fou -= dt; v *= .15; if (pres) { this.pique(e.fouPar, pres, EFFETS.spores.dps * dt); if (this.t > (e.tm || 0)) { e.tm = this.t + .55; this.dit({ k: 'mele', id: e.id, sur: pres.id }); } } }
    const m = hypot(ox, oz); if (m > 1.3) { ox *= 1.3 / m; oz *= 1.3 / m; } const ax = e.x, az = e.z;
    if (e.etat === 1) {
      if (S.portee && this.bunkers.length) this.crache(e, dt); const pr = this.dehors.length ? this.proie(e, (S.portee || .85) + S.r + .3) : null; if (pr) { v = 0; this.frappeProie(e, pr, dt); }
      e.vv = (e.vv ?? v) + (v - (e.vv ?? v)) * (1 - exp(-dt * 7)); if (e.jet > 0) { e.jet -= dt; e.vv = -(e.jv || 6.4); if (e.jet <= 0) { e.jv = e.haut = 0; e.vv = 0; } } const c = cos(e.tg ?? -e.a), n = sin(e.tg ?? -e.a), large = e.sauv ? 1.7 : 1; e.d += (e.vv + (ox * c + oz * n) * 2.0) * dt; const but = e.voie * large + sin(this.t * .7 + e.s * 40) * .16 * large; e.lat += (but - e.lat) * Math.min(1, dt * 1.1) + (-ox * n + oz * c) * 2.2 * dt; const h = (.86 - S.r * .5) * large; e.lat = borne(e.lat, -h, h); if (e.d < 0) e.d = 0;
      const p = e.R.point(e.d, e.lat, e.i, o); e.i = p.i; e.x = p.x; e.z = p.z; e.tg = p.t; e.sauv = p.w; const D = hypot(e.x - BASE.x, e.z - BASE.z);
      if (S.portee ? D < BASE.dome + S.portee * (.35 + .6 * e.s) : e.d >= e.R.L - .45 - S.r) { this.arrive(e); e.th = atan2(e.z - BASE.z, e.x - BASE.x) + (e.s - .5) * Math.min(2.5, .5 + this.arrives * .022); e.rg = BASE.dome + S.r + .06; }
    } else {
      let vx = 0, vz = 0; if (S.portee) v = 0; else { const X = e.x - BASE.x, Z = e.z - BASE.z, l = hypot(X, Z) || 1, a = atan2(Z, X), d = tourne(e.th - a); vx = X / l * (e.rg - l) * 2.4 - sin(a) * borne(d * 4, -1, 1); vz = Z / l * (e.rg - l) * 2.4 + cos(a) * borne(d * 4, -1, 1); const q = hypot(vx, vz); if (q > 1) { vx /= q; vz /= q; } v *= .75; }
      const k = 1 - exp(-dt * 7); e.wx = (e.wx || 0) + (vx * v - (e.wx || 0)) * k; e.wz = (e.wz || 0) + (vz * v - (e.wz || 0)) * k; e.x += (e.wx + ox * 2) * dt; e.z += (e.wz + oz * 2) * dt; const X = e.x - BASE.x, Z = e.z - BASE.z, l = hypot(X, Z) || 1, q = BASE.dome + S.r * .8; if (l < q) { e.x = BASE.x + (X / l) * q; e.z = BASE.z + (Z / l) * q; } else if (!S.portee) { /* la douve a une paroi : on n'en sort pas */ const h = hexa(X, Z), m = DOUVE.A - S.r * .6; if (h > m) { e.x = BASE.x + X * m / h; e.z = BASE.z + Z * m / h; } } this.frappeBase(e, dt);
    }
    e.vx = (e.x - ax) / dt; e.vz = (e.z - az) / dt; e.v = hypot(e.vx, e.vz); const cap = e.jet > 0 ? e.a : e.pr ? atan2(-(e.pr.z - e.z), e.pr.x - e.x) : e.v > .25 && !(e.etat === 2 && hypot(e.wx || 0, e.wz || 0) < .35) ? atan2(-e.vz, e.vx) : e.etat === 2 ? atan2(-(BASE.z - e.z), BASE.x - e.x) : e.a; e.a += borne(tourne(cap - e.a) * 8, -1, 1) * dt * (S.lourd ? 2.4 : 6);
  }
  /** Les véhicules : chacun tient sa voie, garde ses distances, ralentit au virage, contourne une épave. Il ne glisse jamais de côté : il va là où pointe son nez. */
  roule(e, dt, CH) {
    const S = e.S, o = (this.o ||= {}), c = cos(e.a), n = -sin(e.a), D = hypot(e.x - BASE.x, e.z - BASE.z), but = BASE.dome + S.portee * (.30 + .52 * e.rang); const KR = e.R.K, i0 = e.i || 0; e.kv = Math.max(Math.abs(KR[i0]), Math.abs(KR[Math.min(e.R.n - 1, i0 + 3)] || 0), Math.abs(KR[Math.min(e.R.n - 1, i0 + 6)] || 0)); let vm = e.vit * this.K.sol / (1 + Math.abs(e.kr || 0) * 1.1); e.lent = Math.max(0, e.lent - dt); if (e.lent > 0) vm *= .6; if (e.eng > 0) { e.eng -= dt; vm *= .6 * (e.engK || 1); } if (e.gele > 0 || e.pris > 0) { e.gele = Math.max(0, (e.gele || 0) - dt); e.pris = Math.max(0, (e.pris || 0) - dt); vm = 0; }
    if (e.etat === 1 && D < BASE.dome + S.portee * .95) this.arrive(e); if (D <= but || e.d >= e.R.L - .8) vm = 0;
    if (e.etat === 1 && this.bunkers.length) this.crache(e, dt); const pr = this.dehors.length ? this.proie(e, S.portee * .95) : null; if (pr) vm = 0;
    for (const q of CH) { if (q === e || q.etat > 2) continue; const X = q.x - e.x, Z = q.z - e.z, file = q.R === e.R, av = file ? (q.d - e.d) * borne(1 - e.lat * (e.kr || 0), .5, 1) : X * c + Z * n; if (av < 0 || av > 5 || (file && av === 0 && q.id > e.id)) continue; const serre = file && Math.max(e.kv, q.kv || 0) > .2; if (!serre && Math.abs(file ? q.lat - e.lat : -X * n + Z * c) > (S.r + q.S.r) * .92 + (file ? q.S.long * Math.min(.5, Math.abs(sin(q.a + (q.tg ?? -q.a)))) : 0)) continue; const face = file ? 0 : -X * cos(q.a) + Z * sin(q.a); if (face > 0 && Math.abs(tourne(q.a - e.a)) > .5 && q.id > e.id) continue; vm = Math.min(vm, Math.max(0, av - S.long - q.S.long - .28 - .9 * Math.min(.5, Math.max(e.kv, q.kv || 0))) * 1.5); }
    // un voisin à sa hauteur : on braque à peine, sinon l'arrière balaie sa voie
    let flanc = 0; for (const q of CH) if (q !== e && q.etat < 3 && q.R === e.R && Math.abs(q.d - e.d) < (S.long + q.S.long) * 1.25 && Math.abs(q.lat - e.lat) < 1.2) { flanc = 1; break; }
    // une épave barre la voie : on passe par l'autre
    let voie = e.voie; for (const q of this.epaves) { const X = q.x - e.x, Z = q.z - e.z, av = X * c + Z * n; if (av < -q.long - S.long || av > 3.4) continue; const l = e.lat + (-X * n + Z * c); if (Math.abs(l) > 1.1) continue; if (Math.abs(l - voie) < S.r + .38) { voie = l > 0 ? Math.min(-.35, l - S.r - .44) : Math.max(.35, l + S.r + .44); vm = Math.min(vm, e.vit * .55); } } voie = borne(voie, -.60, .60);
    // changer de voie se fait quand elle est libre : on lève le pied et on attend son tour, sans monter sur le voisin
    if (Math.abs(voie - e.lat) > .06 && !((e.bloc || 0) > 5)) { let gene = 0; for (const q of CH) { if (q === e || q.etat > 2 || q.R !== e.R) continue; const av = q.d - e.d, l = (S.long + q.S.long) * 1.05 + .12, w = (S.r + q.S.r) * .95; if (Math.abs(av) > l || Math.abs(q.lat - voie) > w && (q.lat - e.lat) * (voie - e.lat) <= 0) continue; if (Math.sign(q.lat - e.lat) !== Math.sign(voie - e.lat) || Math.abs(q.lat - e.lat) < .02) continue; if (Math.abs(q.lat - voie) > w) continue; gene = 1; const s = Math.sign(voie - e.lat); voie = s > 0 ? Math.min(voie, Math.max(e.lat, q.lat - w)) : Math.max(voie, Math.min(e.lat, q.lat + w)); if (av > -.1 || q.v < .05) vm = Math.min(vm, Math.max(0, q.v - .5)); else vm = Math.min(vm, e.vit * .3); } e.bloc = gene && e.v < .05 ? (e.bloc || 0) + dt : gene ? e.bloc || 0 : 0; }
    e.v += borne(vm - e.v, -3.2 * dt, 1.1 * dt); if (e.v < .004) e.v = 0; const th = tourne(-e.a - (e.tg ?? -e.a)); e.lat += e.v * sin(th) * dt; e.d += e.v * cos(th) * dt / Math.max(.6, 1 - e.lat * (e.kr || 0)); const ax = e.x, az = e.z, p = e.R.point(e.d, e.lat, e.i, o); e.i = p.i; e.x = p.x; e.z = p.z; e.kr = p.k; e.tg = p.t; e.vx = (e.x - ax) / dt; e.vz = (e.z - az) / dt;
    if (e.v > .03) { const cap = -(p.t + atan(borne((voie - e.lat) * 1.5, flanc ? -.04 : -.5, flanc ? .04 : .5))), m = e.v / S.long * 1.25 * dt; e.a += borne(tourne(cap - e.a), -m, m); }
    if (pr) this.frappeProie(e, pr, dt); else if (e.etat === 2) this.frappeBase(e, dt);
  }
  /** Le meilleur ennemi à portée. o : { x, z, g, portee, min, zone, cible }. */
  vise(o, V, air) {
    let b = null, m = -1e9; for (const e of V) { const d = hypot(e.x - o.x, e.z - o.z); if (d > o.portee || !this.voit(d, e) || (o.min && d < o.min && !e.S.air)) continue; if ((e.prevu || 0) >= e.pv && o.g !== 'siege') continue; const k = ARMURE[o.g][e.S.arm]; let s = k * 2 - d * .25 + (e.etat === 2 ? 1.6 : 0) + (e === o.cible ? (o.garde ? 50 : .8) : 0) + (air && e.S.air ? 6 : 0); if (o.zone) { let n = 0; for (const u of V) if (!u.S.air === !e.S.air && Math.abs(u.x - e.x) < o.zone && Math.abs(u.z - e.z) < o.zone) n++; s += Math.min(12, n) * .7 - (e.S.air ? 6 : 0); } if (s > m) { m = s; b = e; } } return b;
  }
  tour(w, dt, V) {
    // le chargeur vide : la base et les dépôts le remplacent, tant que la famille a du stock
    if (w.ch < w.kg * .99) { if (!w.sec) { w.sec = this.t; this.dit({ k: 'sec', i: w.i }); } if (w.rav && this.mun[w.g] > w.kg) { w.att = (w.att || 0) + dt; if (w.att >= RECHARGE[w.rav]) { const q = Math.min(CHARGEUR, this.mun[w.g]); this.mun[w.g] -= q; w.ch += q; w.att = 0; w.sec = 0; w.rech = .2; this.dit({ k: 'charge', i: w.i }); } } return; }
    if ((w.rech -= dt) > 0) return; const S = w.S, b = this.vise({ x: w.x, z: w.z, g: w.g, portee: w.portee, min: S.min, zone: S.zone, cible: w.cible, garde: w.M.garde }, V); if (!b) { w.rech = .12; w.cible = null; return; }
    w.cible = b; w.rech = w.cad * (.94 + .12 * this.r()); w.ch -= w.kg; w.tires++; this.brulees[w.g] = (this.brulees[w.g] || 0) + w.kg; this.tirs++; const d = hypot(b.x - w.x, b.z - w.z); this.lance(w, b, { i: w.i, g: w.g, dg: w.dg, zone: S.zone, max: S.max, vol: w.g === 'siege' ? d / 11 : w.g === 'chaos' ? d / 14 : w.g === 'normale' ? d / 26 : .06 });
  }
  lance(w, b, o) { const rate = this.r() > this.K.tir ? 1 : 0; let x = b.x + b.vx * o.vol, z = b.z + b.vz * o.vol; if (rate) { this.rates++; const a = this.r() * 6.283; x += cos(a) * 1.1; z += sin(a) * 1.1; } const du = o.i !== undefined && o.g === this.dur && insecte(b.S) ? DUR : 1; o.dg *= du; const p = o.dg * ARMURE[o.g][b.S.arm]; if (!rate) b.prevu = (b.prevu || 0) + p; this.dit({ k: 'tir', i: o.i, ami: o.ami, bombe: o.bombe, tox: o.flaque ? 1 : 0, g: o.g, id: b.id, x, z, vol: o.vol, rate }); (this.obus ||= []).push({ t: this.t + o.vol, w, b, x, z, p, rate, ...o }); }
  frappe(e, d, par, x, z) { if (e.etat > 2) return; if (e.gele > 0) d *= FRAGILE.gel; if (e.mire > this.t) d *= 1.08; if (e.ronge > this.t) d *= e.S.lourd || e.S.char ? FRAGILE.gros : FRAGILE.acide; e.pv -= d; if (e.pv <= 0) { e.etat = 3; this.tues++; this.poidsTues += e.S.poids; if (par) par.tues++; (this.tuesEnt ||= {})[e.ent] = (this.tuesEnt[e.ent] || 0) + 1; const c = cel(e.x, e.z); if (c >= 0 && !e.S.air) this.morts[c] += e.S.lourd ? 4 : 1; if (e.S.char) this.epaves.push({ x: e.x, z: e.z, long: e.S.long }); this.dit({ k: 'mort', id: e.id, x, z, f: Math.min(1.2, d / 50) }); } else this.dit({ k: 'touche', id: e.id, x, z }); }
  /** Les troupes de la colonie : chacune tient son poste et tire à sa façon. */
  troupes(dt, V) {
    mene(this.amis, dt, V, this.K, this.files, this.lieuK); let sol = null; for (const w of this.amis) {
      if (w.pv <= 0) continue; const S = w.S, T = w.T; if (S.soigne) { this.repare(w, dt); continue; } if (S.vite) w.ch = Math.max(0, w.ch - dt * .35); if ((w.rech -= dt) > 0) continue; const k = w.dedans ? 1.25 : 1, L = S.sol ? (sol ||= V.filter((e) => !e.S.air)) : V, b = this.vise({ x: w.x, z: w.z, g: T.g, portee: T.portee * k, min: T.min, zone: T.zone, cible: w.cible }, L, w.air); if (!b) { w.rech = .15; w.cible = null; continue; }
      if (w.air && !S.sol && Math.abs(tourne(atan2(b.z - w.z, b.x - w.x) - w.cap)) > .85) { w.rech = .1; continue; } w.cible = b; if (S.vite) w.ch = Math.min(1, w.ch + .14); w.rech = (S.vite ? S.cad + (S.vite - S.cad) * w.ch : T.cad) * (.9 + .2 * this.r()); const d = hypot(b.x - w.x, b.z - w.z); this.lance(w, b, { ami: w.id, g: T.g, dg: T.dg * (b.S.air && S.chasse || 1) * (w.dedans ? BUNKER.appui[w.dedans.n] : 1), zone: T.zone, max: T.max, bombe: S.sol, vol: S.sol ? .55 : T.g === 'siege' ? d / 11 : S.flaque ? d / 12 : d / 24, flaque: S.flaque });
    }
  }
  /** Le Réparateur : une pièce changée à la fois, sur le plus abîmé de ses voisins, engin ou bunker. */
  repare(w, dt) { if ((w.rech -= dt) > 0) return; w.rech = .5; const S = w.S.soigne; let b = null, m = .97; for (const o of this.amis) if (o !== w && !o.S.hommes && !o.air && o.pv > 0 && o.pv / o.pv0 < m && hypot(o.x - w.x, o.z - w.z) < S.R) { m = o.pv / o.pv0; b = o; } for (const o of this.bunkers) if (o.pv > 0 && o.pv / o.pv0 < m && hypot(o.x - w.x, o.z - w.z) < S.loin) { m = o.pv / o.pv0; b = o; } if (!b) return; b.pv = Math.min(b.pv0, b.pv + (b.L ? S.bk : S.pv) * .5); this.dit({ k: 'repare', ami: w.id, x: b.x, z: b.z }); }
  /** Les flaques toxiques : ce qui les traverse brûle, et sa carapace cède mieux. */
  toxique(dt, V) { const F = this.flaques; if (!F.length) return; for (let i = F.length - 1; i >= 0; i--) if (this.t > F[i].fin) F.splice(i, 1); for (const f of F) for (const e of V) if (!e.S.air && e.etat < 3 && !e.haut && hypot(e.x - f.x, e.z - f.z) < f.R + e.S.r * .5) { e.ronge = Math.max(e.ronge || 0, this.t + 1.2); this.frappe(e, f.dps * dt, f.w, f.x, f.z); } }
  pieges(dt, V) {
    const K = this.K; if (this.obus) this.obus = this.obus.filter((o) => { if (this.t < o.t) return true; if (o.flaque) { this.flaques.push({ x: o.x, z: o.z, R: o.flaque.R, dps: o.flaque.dps, fin: this.t + o.flaque.dure, w: o.w }); this.dit({ k: 'flaque', x: o.x, z: o.z, d: o.flaque.dure, R: o.flaque.R }); } if (o.rate) return false; o.b.prevu = Math.max(0, (o.b.prevu || 0) - o.p); if (o.zone && !o.b.S.air) { const L = []; for (const e of V) { const d = hypot(e.x - o.x, e.z - o.z); if (!e.S.air && e.etat < 3 && d <= o.zone + e.S.r) L.push([d, e]); } L.sort((a, b) => a[0] - b[0]); for (const [d, e] of L.slice(0, o.max)) this.frappe(e, o.dg * ARMURE.siege[e.S.arm] * (1 - .4 * Math.min(1, d / o.zone)), o.w, o.x, o.z); } else this.frappe(o.b, o.p, o.w, o.w.x, o.w.z); return false; });
    for (const f of this.pg) {
      if (f.casse || (f.cale && this.t < f.cale)) continue; if (f.k === 'barricade' || f.k === 'leurre') continue; const F = EFFETS[f.k], G_ = GEN_P[f.n], L = []; for (const e of V) { if (e.S.air || e.haut) continue; const X = e.x - f.x, Z = e.z - f.z, a = X * f.dx + Z * f.dz, l = X * f.nx + Z * f.nz; if (Math.abs(a) < F.long + e.S.r * .4 && Math.abs(l) < 1.2) L.push([e, l, a]); } const gros = (e) => e.S.lourd || e.S.char;
      if (f.k === 'feu') { if (K.noie) continue; if (f.feu > 0) { f.feu -= dt; for (const [e] of L) this.pique(f, e, F.dps * dt * (e.S.char ? .5 : 1) * (this.t - (e.glu ?? -9) < 3.5 ? 2 : 1)); if (f.feu <= 0) f.pret = this.t + F.cad * G_.cad; } else if (this.t >= f.pret && L.reduce((s, [e]) => s + e.S.poids, 0) >= 3) { f.feu = F.dure; this.dit({ k: 'feu', c: f.c, x: f.x, z: f.z, d: F.dure }); } continue; }
      if (!L.length) continue;
      if (f.k === 'goudron') { if (!K.sable) for (const [e] of L) { e.eng = .12; e.engK = G_.frein; e.glu = this.t; this.enchaine(f, e); } continue; }
      if (f.k === 'cloture') { for (const [e] of L) { e.lent = .35; this.pique(f, e, F.dps * (K.arc || 1) * dt * (e.S.char ? 2 : 1)); if (this.t - f.te > .16) { f.te = this.t; this.dit({ k: 'arc', c: f.c, id: e.id }); } } continue; }
      if (f.k === 'broyeur') { let n = 0; for (const [e, l] of L.sort((a, b) => b[1] - a[1])) { if (n >= F.max) break; if (gros(e) ? l < -.1 : l < .12) continue; if (gros(e)) { this.brise(f, e, F.lourd); break; } n++; e.lent = .2; this.pique(f, e, F.dps * dt); if (this.t - f.te > .22) { f.te = this.t; this.dit({ k: 'hache', i: f.i, id: e.id }); } } continue; }
      if (f.k === 'acide') { for (const [e] of L) { e.ronge = this.t + F.dure * G_.dure; this.pique(f, e, F.dps * dt); } continue; }
      if (f.k === 'laser') { for (const [e] of L.sort((a, b) => Math.abs(a[2]) - Math.abs(b[2])).slice(0, F.max)) { this.pique(f, e, F.dps * dt * (gros(e) ? 1.6 : 1)); if (this.t - (e.tl || -9) > .11) { e.tl = this.t; this.dit({ k: 'laser', i: f.i, id: e.id }); } } continue; }
      if (this.t < f.pret) continue; const poids = L.reduce((s, [e]) => s + e.S.poids, 0), petits = L.filter(([e]) => !gros(e)), part = (cad) => { f.pret = this.t + cad * G_.cad; f.te = this.t; };
      if (f.k === 'gel') { if (poids < 3) continue; part(F.cad); this.dit({ k: 'gel', i: f.i }); for (const [e] of L) { e.gele = F.fige * G_.dure * (e.S.char ? .5 : e.S.lourd ? .8 : 1); this.pique(f, e, F.dg); } continue; }
      if (f.k === 'catapulte') { const L_ = petits.filter(([e]) => e.etat === 1).slice(0, F.max); if (L_.length < 3) continue; part(F.cad); this.dit({ k: 'catapulte', i: f.i }); for (const [e] of L_) { e.jet = .9; e.jv = P * 3.1 / .9; e.haut = 1; e.jt = this.t; this.pique(f, e, F.dg); } continue; }
      if (f.k === 'machoires') { const G = L.find(([e, , a]) => gros(e) && Math.abs(a) < .55 && !(e.pris > 0)); if (!G) continue; part(F.cad); this.dit({ k: 'machoires', i: f.i, id: G[0].id }); G[0].pris = F.tient * G_.dure; this.pique(f, G[0], F.dg); continue; }
      if (f.k === 'baril') { if (poids < 7) continue; f.te = f.casse = this.t; this.dit({ k: 'baril', i: f.i }); for (const e of V) { if (e.S.air || e.haut) continue; const d = hypot(e.x - f.x, e.z - f.z); if (d < F.R + e.S.r) this.pique(f, e, (gros(e) ? F.lourd : F.dg) * (1 - .5 * Math.min(1, d / F.R))); } continue; }
      if (f.k === 'spores') { const L_ = petits.filter(([e]) => insecte(e.S) && !(e.fou > 0)).slice(0, F.max); if (L_.length < 4) continue; part(F.cad); this.dit({ k: 'spores', i: f.i }); for (const [e] of L_) { e.fou = F.dure * G_.dure; e.fouPar = f; } continue; }
      if (f.k === 'dards') { part(F.cad); for (const [e] of L.sort((a, b) => Math.abs(a[2]) - Math.abs(b[2])).slice(0, F.max)) { this.dit({ k: 'dards', i: f.i, id: e.id }); this.pique(f, e, F.dg * (ARMURE.percante[e.S.arm] > 1 ? 1 : .8)); } continue; }
      if (f.k === 'pilon') { if (poids < 3) continue; part(F.cad); this.dit({ k: 'pilon', i: f.i }); for (const [e] of L.filter(([e]) => gros(e))) this.pique(f, e, F.lourd); for (const [e] of petits.slice(0, F.max)) this.pique(f, e, F.dg); continue; }
      if (f.k === 'fleau') { part(F.cad); this.dit({ k: 'fleau', i: f.i }); for (const [e] of L.filter(([e]) => gros(e))) this.pique(f, e, F.lourd); for (const [e] of petits.slice(0, F.max)) { if (e.etat === 1) { e.jet = .12; e.jt = this.t; } this.pique(f, e, F.dg); } continue; }
      if (f.k === 'pics') { const G = L.find(([e, , a]) => gros(e) && Math.abs(a) < .5); if (!G && L.length < 2) continue; f.pret = this.t + F.cad * G_.cad; f.te = this.t; this.dit({ k: 'pics', i: f.i }); if (G) { this.brise(f, G[0], F.lourd); continue; } for (const [e] of L.filter((q) => !gros(q[0])).slice(0, F.max)) this.pique(f, e, F.dg); continue; }
      if (f.k === 'belier') { if (L.reduce((s, [e]) => s + e.S.poids, 0) < 4) continue; f.pret = this.t + F.cad * G_.cad; f.te = this.t; this.dit({ k: 'belier', i: f.i }); let n = 0; for (const [e] of L) { if (gros(e)) { e.lent = 1; this.pique(f, e, F.lourd); } else if (n++ < F.max && e.etat === 1) { e.jet = .26 + e.s * .16; e.jt = this.t; this.pique(f, e, F.dg); } } }
    }
  }
  /** Les pièges qui ont touché le même ennemi depuis moins de six secondes. */
  enchaine(f, e) { const C = (e.co ||= {}); C[f.k] = this.t; let n = 0; for (const k in C) if (this.t - C[k] < LIEN) n++; if (n > 2 && n > (e.cn || 0)) { e.cn = n; this.combo = Math.max(this.combo, n); this.enchaines = (this.enchaines || 0) + 1; this.dit({ k: 'combo', n, x: e.x, z: e.z }); } return 1 + SUITE * (n - 1); }
  pique(f, e, d) { this.frappe(e, d * GEN_P[f.n].dg * (f.k === this.dur && insecte(e.S) ? DUR : 1) * this.enchaine(f, e), f, f.x, f.z); }
  /** Un blindé passe : il prend un gros coup, et le piège est cassé jusqu'à la fin de l'attaque. */
  brise(f, e, d) { f.casse = this.t; f.te = this.t; this.dit({ k: 'casse', i: f.i }); this.pique(f, e, d); }
}

/* ------------------------------------------------------------------ ce que vaut chaque arrivée */
/** Pour chaque entrée (front, galerie possible, côté du ciel), les dégâts qu'y prendrait une créature de chaque sorte avant de toucher la base. */
const VAUT = { goudron: { petit: 18, lourd: 32, char: 28 }, pics: { petit: 26, lourd: 70, char: 45 }, feu: { petit: 74, lourd: 74, char: 38 }, belier: { petit: 74, lourd: 58, char: 30 }, broyeur: { petit: 38, lourd: 130, char: 70 }, cloture: { petit: 26, lourd: 26, char: 50 }, gel: { petit: 38, lourd: 50, char: 42 }, acide: { petit: 34, lourd: 90, char: 60 }, catapulte: { petit: 60, lourd: 0, char: 0 }, machoires: { petit: 0, lourd: 200, char: 120 }, baril: { petit: 30, lourd: 120, char: 90 }, leurre: { petit: 50, lourd: 60, char: 12 }, barricade: { petit: 0, lourd: 0, char: 0 }, dards: { petit: 60, lourd: 70, char: 45 }, spores: { petit: 60, lourd: 0, char: 0 }, pilon: { petit: 60, lourd: 90, char: 60 }, fleau: { petit: 66, lourd: 95, char: 62 }, laser: { petit: 66, lourd: 120, char: 130 } };
export function forces(T, D, ciel = 'clair', gal = 0) {
  const dur = D.dur || '', vaut = (k, q) => VAUT[k][q] * (k === dur && q !== 'char' ? DUR : 1), K = CIELS_J[ciel], tours = tourelles(D, T).filter((w) => (D.mun?.[w.g] ?? 1) > .5), amis = (D.unites || []).filter((u) => !u.absent && (SORTES[u.s].genre !== 'air' || K.air)).map((u) => { const S = SORTES[u.s], p = u.poste, v = p[0] === 'v', k = p[0] === 'k', T_ = v && S.siege ? S.siege : S, a = v ? VOIES[+p[1]].a : 0, air = S.genre === 'air', C = air ? ronde(p) : null, [x, z] = k ? mil(+p.slice(1)) : air ? [C.x, C.z] : [BASE.x + cos(a) * 7.3, BASE.z + sin(a) * 7.3]; return { x, z, R: v || k ? 0 : p === 'base' ? (air ? 3.3 : 5.78) : 7.3, suit: !v && !k, l: air ? Math.max(C.zone * .75, 4) : T_.portee * (k ? 1.25 : 1), d: (T_.dg * (k ? BUNKER.appui[D.bunkers?.[+p.slice(1)]?.n || 1] : 1)) / (S.vite || T_.cad) * (air ? .5 : 1) * (T_.zone ? 2.2 : 1) * (S.flaque ? 2 : 1) * (!v && !k ? .7 : 1), g: T_.g, air, sol: S.sol, chasse: S.chasse || 1 }; });
  const pique = (x, z, S, dt) => { let s = 0; for (const w of tours) { const d = hypot(w.x - x, w.z - z); if (d > Math.min(w.portee, K.vue) || (w.S.min && d < w.S.min && !S.air)) continue; s += (w.dg / w.cad) * ARMURE[w.g][S.arm] * (w.S.zone && !S.air ? 2.2 : 1) * (w.g === dur && insecte(S) ? DUR : 1); } for (const f of amis) if (!(f.sol && S.air) && (f.suit ? Math.abs(hypot(BASE.x - x, BASE.z - z) - (f.air ? 0 : f.R)) : hypot(f.x - x, f.z - z)) < f.l) s += f.d * ARMURE[f.g][S.arm] * (f.air && S.air ? 1.8 * f.chasse : 1); return s * dt * K.tir; };
  const C = [T.champ(0), T.champ(1)], F = T.fronts().map((f) => ({ ...f, type: 'front', nom: COTES[versOu(f.x, f.z)].nom, cote: versOu(f.x, f.z) }));
  if (gal) for (let c = 0; c < NB; c++) if (T.d[c]?.m && C[0].D[c] >= 2 && C[0].D[c] < 6) { const [x, z] = mil(c); F.push({ id: 'g' + c, gal: c, type: 'gal', x, z, nom: 'Galerie', cote: versOu(x, z) }); }
  const axes = {}; for (const f of F) { f.R = T.route(f, 0, C[0]); f.Rs = T.route(f, 1, C[1]); f.Ra = f.type === 'gal' ? [] : T.detours(f, f.Rs); { const a = f.type[0] + f.R.cases[f.R.cases.length - 1], n = (axes[a] = (axes[a] || 0) + 1); f.axe = n > 1 ? a + '-' + n : a; } f.f = {}; for (const [q, t] of [['petit', 'gru'], ['lourd', 'beh'], ['char', 'char']]) { const S = TROUPES[t], R = q === 'char' ? f.R : f.Rs, v = S.v * K.sol; let s = 0; const las = (d) => (q === 'char' ? 0 : souffle((d - R.d0) / P)); for (let i = 0; i < R.n; i += 2) { if (q === 'char' && hypot(R.X[i] - BASE.x, R.Z[i] - BASE.z) < BASE.dome + S.portee * .5) { s += pique(R.X[i], R.Z[i], S, 9); break; } s += pique(R.X[i], R.Z[i], S, .6 / v / (1 - SOUFFLE.vite * las(R.s[i]))); } (f.las ||= {})[q] = las(R.L); for (const c of new Set(R.cases)) { const { f, p, g, h, nf, np, ng, nh } = T.d[c], N = (n) => GEN_P[n || 1].vaut; if (g) s += vaut(g, q) * N(ng); if (h) s += vaut(h, q) * N(nh); if (f) s += vaut(f, q) * N(nf) * (f === 'feu' && K.noie ? 0 : f === 'goudron' && K.sable ? 0 : 1); if (p) s += vaut(p, q) * N(np) * (p === 'cloture' ? K.arc || 1 : 1); if (f && (p || g || h)) s += 12; } f.f[q] = s + (q === 'char' ? 0 : pique(R.X[R.n - 1], R.Z[R.n - 1], S, 4)); } }
  const S = TROUPES.frelon, air = COTES.map((A, i) => { let s = 0; const l = hypot(A.x - BASE.x, A.z - BASE.z), n = 24, D_ = l - BASE.dome - 1; for (let k = 0; k < n; k++) { const u = (l - D_ * k / n) / l; s += pique(BASE.x + (A.x - BASE.x) * u, BASE.z + (A.z - BASE.z) * u, S, D_ / n / S.v); } return { id: 'c' + i, type: 'ciel', cote: i, nom: A.nom, x: A.x, z: A.z, f: { air: s + pique(BASE.x + (A.x - BASE.x) / l * 7, BASE.z + (A.z - BASE.z) / l * 7, S, 5) } }; });
  return { sol: F, air };
}
/** Les chances de chaque entrée : plus elle a l'air faible, plus elle attire. */
export function chances(f, exclus = () => 0) { if (!f.length) return []; const L = f.map((v, i) => (exclus(i) ? 1e9 : v)); let m = Math.min(...L); if (m > 1e8) { f.forEach((v, i) => (L[i] = v)); m = Math.min(...L); } const moy = f.reduce((a, b) => a + b, 0) / f.length || 1, Q = L.map((v) => (v > 1e8 ? 0 : exp(-(v - m) / (moy * .16)))), s = Q.reduce((a, b) => a + b, 0) || 1; return Q.map((p) => p / s); }
export const tireAu = (Q, g) => { let u = alea(g)(), i = 0; for (; i < Q.length - 1; i++) if ((u -= Q[i]) < 0) break; return i; };
export function joue(T, D, A) { const B = new Bataille(T, D, A); while (!B.fin) { B.pas(.05); B.ev.length = 0; } return B; }
