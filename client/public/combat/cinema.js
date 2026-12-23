// D1463 : le replay de combat en 3D : chargement, caméra de cinéma, tableau de bord. Les données viennent du jeu
// (#reel=…, comme replay.html) ; sans elles, la page montre les mises en scène de démonstration (cinema-scenes.js).
import { Moteur, Sol, norme } from './cinema-moteur.js';
import { Effets } from './cinema-effets.js';
import { Bataille, GENRES, LIGUES, STRUCTURES, mat } from './cinema-bataille.js';
import { Atelier, hasard } from './cinema-atelier.js';
import * as VEH from './cinema-vehicules.js';
import * as VILLES from './cinema-villes.js';
import * as OUVRAGES from './cinema-infras.js';
import { VERRIERE, colonie } from './cinema-colonie.js';
import * as NAT from './cinema-nature.js';
import { passe } from './cinema-terrain.js';
import { marine } from './cinema-marine.js';
const INFRAS = { ...OUVRAGES, colonie }, VIL = { ...VILLES, ...INFRAS };

const $ = (i) => document.getElementById(i), Q = new URLSearchParams(location.search), INTEGRE = Q.has('integre'), DU_JEU = location.hash.startsWith('#reel=');
const lisse = (a, b, x) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); }, mel = (a, b, t) => a + (b - a) * t, mel3 = (a, b, t) => a.map((v, i) => v + (b[i] - v) * t);
const son = (n) => { if (saute) return; try { if (parent !== window) parent.dispatchEvent(new parent.CustomEvent('fondation:son', { detail: n })); } catch { /* page seule */ } };
let saute = false;
const LIEUX = { 'teide-ete': ['Teide', 'Plaine de Teide'], 'teide-essaim': ['Teide', 'Lisière de l’Essaim'], aliare: ['Aliare', 'Plaine d’Aliare'], celean: ['Celean', 'Plaine de Celean'] };
/** Heure, air et terre de chaque lieu. */
const CIELS = {
  'teide-ete': { soleil: norme([-.66, .40, -.52]), solc: [6.2, 4.35, 2.75], haut: [.085, .20, .44], bas: [.80, .60, .44], terre: [.17, .115, .070], brume: .72, cirrus: .9, sable: [.36, .235, .135] },
  'teide-essaim': { soleil: norme([-.70, .36, -.50]), solc: [5.4, 3.9, 2.9], haut: [.085, .165, .36], bas: [.66, .54, .55], terre: [.12, .085, .080], brume: .95, cirrus: 1, sable: [.36, .315, .30] },
  aliare: { soleil: norme([-.74, .33, -.42]), solc: [5.6, 3.6, 2.1], haut: [.11, .14, .30], bas: [.74, .47, .33], terre: [.18, .095, .060], brume: .62, cirrus: 1, sable: [.37, .20, .125] },
  celean: { soleil: norme([-.68, .42, -.55]), solc: [5.4, 4.5, 3.6], haut: [.06, .17, .36], bas: [.56, .60, .62], terre: [.10, .10, .095], brume: .9, cirrus: .9, sable: [.27, .25, .215] },
};
/** L'herbe de chaque lieu : combien de plaques, quelle taille, quelle couleur. */
const HERBES = { 'teide-ete': { n: 240, k: 1, u: { uPeint: [1.05, 1.0, .72] } }, 'teide-essaim': { n: 90, k: .8, u: { uPeint: [1.15, 1.05, 1.0] } }, aliare: { n: 150, k: .95, u: { uPeint: [1.35, .72, .42] } }, celean: { n: 200, k: 1.05, u: { uPeint: [.72, .92, .88] } } };
const SOIR = { soleil: norme([-.80, .21, -.50]), solc: [5.6, 2.75, 1.35], haut: [.075, .125, .285], bas: [.60, .34, .28], terre: [.085, .062, .066], brume: .85, cirrus: 1, etoiles: .5, expo: 1.30 };

/** Les données du jeu, contrôlées : un combat étrange doit rester visible, un combat illisible doit le dire. */
function lireCombat() {
  const R = JSON.parse(decodeURIComponent(location.hash.slice(6))), num = (v) => (Number.isFinite(Number(v)) ? Number(v) : 0), txt = (v) => String(v ?? ''), part = (v) => Math.min(1, Math.max(0, num(v)));
  const unites = (R.unites || []).map((u) => { const base = u.type === 'tank' ? (GENRES[u.modele] ? u.modele : 'char') : u.type; return { camp: u.camp === 'A' ? 'A' : 'D', type: GENRES[base] || base === 'bat' || base === 'ruche' ? base : 'gru' }; }), n = unites.length; if (!n) throw Error('aucune unité');
  const salves = (R.salves || []).slice(0, 30).map((s) => (s || []).filter((t) => num(t.de) < n && num(t.vers) < n).map((t) => ({ de: num(t.de) | 0, vers: num(t.vers) | 0, touche: !!t.touche, degats: num(t.degats) }))), N = salves.length, suite = (v) => (Array.isArray(v) && v.length ? Array.from({ length: N + 1 }, (_, k) => part(v[Math.min(k, v.length - 1)])) : undefined);
  if (!N) throw Error('aucune salve');
  return { unites, salves, sante: Array.from({ length: N + 1 }, (_, k) => unites.map((_, i) => part((R.sante || [])[k]?.[i]))), sante_base: suite(R.sante_base), bouclier: suite(R.bouclier), base: R.base === true, structure: STRUCTURES[R.structure] ? R.structure : undefined, nom: R.structure ? txt(R.who?.[1]) : '', duel: R.duel === true, ligue: Object.hasOwn(LIGUES, R.ligue) ? R.ligue : 'inconnue', titre: txt(R.titre), noms: [txt(R.noms?.[0]), txt(R.noms?.[1])], who: Array.isArray(R.who) ? R.who.map(txt) : null, essaim: unites.some((u) => ['gru', 'cra', 'beh', 'ail', 'aig', 'spo', 'ruche'].includes(u.type)) ? 1 : 0, lieu: ['aliare', 'celean'].includes(R.lieu) ? R.lieu : unites.some((u) => u.type === 'ruche') ? 'teide-essaim' : 'teide-ete', soir: ['metropole', 'capitale'].includes(R.structure) ? 1 : 0, issue: { k: txt(R.issue?.k), h: txt(R.issue?.h), txt: txt(R.issue?.txt) } };
}

let M, B, E, R, ciel, sols = {}, rochers = [], horloge = 0, vitesse = 1, pause = false, fini = false, portraits = {}, scene = null, SCENES = null, chargement = 0;
/* ------------------------------------------------------------------ modèles */
const COMMUNS = {};
async function modeles(R) {
  const veut = new Set(['tourelle', 'eclat', 'touffe0', 'touffe1', ...(R.unites.some((u) => u.type === 'ruche') ? ['polype0', 'polype1', 'oeufs0'] : []), 'rocher0', 'rocher1', 'rocher2', ...R.unites.map((u) => GENRES[u.type]?.m).filter(Boolean)]); if (R.base) { veut.add(STRUCTURES[R.structure || 'colonie'].m); if (R.structure === 'fort') veut.add('casemate'); } if (R.unites.some((u) => u.type === 'ruche')) for (const n of ['ruche', 'bassin', 'extracteur', 'essaimoir']) veut.add(n); if (R.unites.some((u) => u.type === 'train') && !R.base) for (const n of ['wagon', 'citerne', 'superviseur', 'tourelle']) veut.add(n);
  await Promise.all([...veut].filter((n) => !M.modeles[n]).map((n) => (COMMUNS[n] ||= (async () => {
    const na = n.match(/^(touffe|polype|oeufs)(\d)$/); if (na) return M.modele(n, NAT[na[1]](+na[2] * 5 + 3), 'vif', 5, { uSouffle: na[1] === 'touffe' ? .22 : na[1] === 'polype' ? .16 : 0, uFondu: na[1] === 'touffe' ? .02 : .12, uDens: na[1] === 'touffe' ? 1 : 1.6, uLueur: [2.6, .62, .34] });
    if (n.startsWith('rocher')) return M.modele(n, VIL.rocher(ROCS[+n[6]]), 'machine', 0, { uSale: .4 });
    if (['aig', 'spo', 'ruche', 'bassin', 'extracteur', 'essaimoir'].includes(n)) return M.charge(n, 'vif', 3, n === 'ruche' ? { uAncre: .30, uSouffle: .014, uDens: 2.6, uFondu: .055 } : ['aig', 'spo'].includes(n) ? { uAncre: .22, uSouffle: .013, uDens: 1.7, uFondu: .09 } : { uAncre: .26, uSouffle: .018, uDens: 1.9, uFondu: .07 });
    if (n === 'inf') return M.charge(n, 'machine', 1, { uRigide: 1, uSale: .45, uEch: .5, uAncre: 0, uJoint: 0 }, marine());
    if (['gru', 'cra', 'beh', 'ail', 'cral', 'beha'].includes(n)) return M.charge(n, 'vif', 1, { uDens: n === 'beh' || n === 'beha' ? 1.5 : 1.25 });
    if (n === 'casemate') return M.modele(n, VIL.casemate(), 'machine', 2, { uSale: .25 });
    if (VIL[n]) return M.modele(n, VIL[n](), 'machine', 4, { uVille: INFRAS[n] ? 2 : n === 'metropole' || n === 'capitale' ? 1.2 : 1, uSale: INFRAS[n] ? .20 : n === 'metropole' || n === 'capitale' ? .16 : .35, uFen: n === 'colonie' ? [.024, .034] : n === 'metropole' ? [.0080, .0100] : n === 'capitale' ? [.0095, .0135] : INFRAS[n] ? [.014, .020] : [.030, .040], uEch: n === 'colonie' ? .5 : n === 'metropole' ? .9 : 1.1, ...(['barrage', 'superviseur', 'borne', 'repaire', 'colonie'].includes(n) ? { uDens: .98 } : {}), uFondu: .035, ...(n === 'colonie' ? { uSale: .10 } : {}) });
    return M.modele(n, VEH[n](), 'machine', 2, { uSale: VEH[n].name === 'tourelle' ? .5 : ['faucon', 'frelon', 'valkyrie'].includes(n) ? .12 : 1, ...({ char: { uNum: [-.40, .462, .125, 0], uNumT: [-.27, -.155, .17, 1.0] }, fox: { uNum: [.17, .72, .13, 0] }, ravageur: { uNumT: [.65, 0, .24, 1.0] } })[n] });
  })())));
}
const pli = (G, x) => (G ? 70 - Math.abs(((((x + 70) % 280) + 280) % 280) - 140) : x), eau = (sol, x, z) => sol.eau[(Math.min(399, Math.max(0, ((48.5 - z) / 100) * 400)) | 0) * 560 + (Math.min(559, Math.max(0, ((pli(sol.long, x) + 70) / 140) * 560)) | 0)] > 60;
const ROCS = [3, 8, 21];
function seme(B) { // les rochers : gros loin de la mêlée, petits partout
  const r = hasard(91), L = [], ec = B.ech, G = B.sol.long, ecart = (w) => (G ? G[0] + 40 + r() * (G[1] - G[0] - 80) : (r() - .5) * w), fois = (w) => (G ? (G[1] - G[0] - 80) / w : 1); const NID = Array.from({ length: Math.round(30 * fois(74)) }, () => [ecart(74), (r() - .5) * 50, .5 + r() * 2.2]); for (let i = 0; i < 620 * fois(74); i++) { const o = r() < .72 ? NID[(r() * NID.length) | 0] : null, a = r() * 6.283, d = o ? o[2] * r() ** 1.5 : 0, g = r() ** 5 * (o ? 1.1 - .7 * d / o[2] : .5), x = o ? o[0] + Math.cos(a) * d : ecart(74), z = o ? o[1] + Math.sin(a) * d : (r() - .5) * 50, k = (.030 + .060 * r() ** 2) * ec + g * .95, s = B.s; if (s && Math.hypot(x - s.x, z - s.z) < s.r * 1.35 + k) continue; if (k > .2 && Math.abs(z) < 9 && x > -24 && x < 16) continue; if (B.eau(x, z) && k < .2) continue; const y = B.h(x, z); L.push({ n: 'rocher' + ((r() * 3) | 0), M: mat(x, y - k * .10, z, r() * 6.3, k, (r() - .5) * .5, (r() - .5) * .5) }); }
  // D1711 : la roche affleure par endroits : des dalles presque enterrées, que l'on peut franchir, et leurs éclats autour
  for (let i = 0; i < 13 * fois(46); i++) { const cx = ecart(46), cz = (r() - .5) * 30, m = 2 + ((r() * 4) | 0), pe = (r() - .5) * .16, pf = (r() - .5) * .16; for (let j = 0; j < m; j++) { const a = r() * 6.283, d = j ? (.35 + r() * .9) * (.4 + .6 * ec) : 0, x = cx + Math.cos(a) * d, z = cz + Math.sin(a) * d, k = (.20 + r() * .34) * (.4 + .6 * ec), t = (r() * 3) | 0; if (B.eau(x, z) || (B.s && Math.hypot(x - B.s.x, z - B.s.z) < Math.max(B.s.r * 1.15, B.s.genre === 'ruche' ? 13 : 0) + k) || B.tous.some((e) => e.fixe && Math.hypot(e.x - x, e.z - z) < 1)) continue; L.push({ n: 'rocher' + t, M: mat(x, Math.min(B.h(x, z), B.h(x + k * .5, z), B.h(x - k * .5, z), B.h(x, z + k * .5), B.h(x, z - k * .5)) - k * VIL.rocher.haut[ROCS[t]] + (.03 + r() * .05) * (.4 + .6 * ec), z, r() * 6.283, k, pe, pf) });
    for (let q = 0; q < 5; q++) { const b = r() * 6.283, l = k * (.7 + r() * .9), e = (.02 + r() ** 2 * .06) * (.4 + .6 * ec), X = x + Math.cos(b) * l, Z = z + Math.sin(b) * l; L.push({ n: 'rocher' + ((r() * 3) | 0), M: mat(X, B.h(X, Z) - e * .1, Z, r() * 6.3, e, (r() - .5) * .6, (r() - .5) * .6) }); } } }
  // au pied des murs : gravats et herbes que le vent y pousse
  if (B.s && B.s.genre !== 'ruche') for (let i = 0; i < 150 / ec; i++) { const s = B.s, a = r() * 6.283, d = s.r * (.985 + .13 * r() ** 2), x = s.x + Math.cos(a) * d, z = s.z + Math.sin(a) * d, k = (.03 + .12 * r() ** 3) * ec, h = r() < .35; L.push(h ? { n: 'touffe' + (r() < .5 ? 0 : 1), M: mat(x, B.h(x, z), z, r() * 6.283, (.06 + r() * .14) * ec), u: HERBES[R.lieu].u } : { n: 'rocher' + ((r() * 3) | 0), M: mat(x, B.h(x, z) - k * .1, z, r() * 6.3, k, (r() - .5) * .5, (r() - .5) * .5) }); }
  // ce qui pousse : l'herbe par plaques, là où la pente et l'eau le permettent ; sur la nappe, l'Essaim
  const s = B.s, nap = s?.genre === 'ruche' ? 12 : 0, H = HERBES[R.lieu], bloque = (x, z) => s && Math.hypot(x - s.x, z - s.z) < s.r * (nap ? 1.02 : 1.10), plat = (x, z) => Math.abs(B.h(x + .3, z) - B.h(x - .3, z)) + Math.abs(B.h(x, z + .3) - B.h(x, z - .3)) < .34;
  for (let i = 0; i < (H.n * fois(46)) / Math.sqrt(ec); i++) { const cx = ecart(46), cz = (r() - .5) * 32 + 1, m = 3 + (r() ** 2 * 26) / Math.sqrt(ec), e = (.35 + r() ** 2 * 2.2) * (.35 + .65 * ec); for (let j = 0; j < m; j++) { const a = r() * 6.283, d = e * Math.sqrt(r()), x = cx + Math.cos(a) * d, z = cz + Math.sin(a) * d; if (bloque(x, z) || B.eau(x, z) || !plat(x, z) || (nap && Math.hypot(x - s.x, z - s.z) < nap * 1.12)) continue; const k = (.05 + r() * r() * .26) * H.k * ec * (1.15 - .5 * d / e); L.push({ n: 'touffe' + (r() < .5 ? 0 : 1), M: mat(x, B.h(x, z), z, r() * 6.283, k), u: H.u }); } }
  if (nap) for (let i = 0; i < 190; i++) { const a = r() * 6.283, d = s.r * 1.04 + Math.pow(r(), 1.5) * (nap * .80 - s.r), x = s.x + Math.cos(a) * d, z = s.z + Math.sin(a) * d; if (!plat(x, z)) continue; const o = r() < .13 && d < s.r * 1.9, k = o ? .30 + r() * .34 : .20 + r() * .34; L.push({ n: o ? 'oeufs0' : 'polype' + (r() < .5 ? 0 : 1), M: mat(x, B.h(x, z) - .01, z, r() * 6.283, k), u: {} }); }
  if (B.tr) { const z = B.cz; for (const [x, y] of B.tr.tours) L.push({ n: 'superviseur', M: mat(x, y, z, Math.PI / 2, B.tr.k), net: 1, u: { uCamp: [.05, .34, .80], uLueur: [.35, 1.25, 1.5], uPeint: [.150, .165, .185] } }); return L.filter((e) => e.net || Math.abs(e.M[11] - z) > (Math.hypot(e.M[0], e.M[4], e.M[8]) > .13 && e.n[0] === 'r' ? 9 : 1.2)).sort((a, b) => a.M[3] - b.M[3]); }
  return B.sol.lac ? L.filter((e) => !B.sol.mouille(e.M[3], e.M[11])) : L;
}

/* ------------------------------------------------------------------ caméra */
const cam = { oeil: [0, 5, 10], vise: [0, 0, 0], fov: .7, map: 10, ouv: 0, sujet: [0, 0, 0] }, IMAGE = [0, 0];
let plan = null, suivi = null;
const EST = [1, 0, 0], SUD = [0, 0, 1];
const pos = (c, f, s, y) => [c[0] + EST[0] * f + SUD[0] * s, c[1] + y, c[2] + EST[2] * f + SUD[2] * s];
function heros(camp, vol = B.air && !B.s, m) { const L = B.mobiles.filter((e) => e.u.camp === camp && !e.mort && (m ? e.u.g.m === m : !!e.air === !!vol)); if (!L.length) return null; const c = B.centre(camp); const f = (e) => (e.u.g.m === 'gru' ? -1.4 : e.u.g.m === 'inf' ? -1 : e.u.g.m === 'beh' ? .9 : e.u.g.k) + (e.z - c[2]) * .16 + (camp === 'A' ? 1 : -1) * (e.x - c[0]) * .10 + (e === suivi?.der ? -2 : 0); return L.sort((a, b) => f(b) - f(a))[(Math.random() * Math.min(3, L.length)) | 0]; }
/** Le point visé devant un sujet : vers son but, sans jamais le perdre du cadre. */
const loin = (p, d, m, q = .55) => { const l = Math.hypot(d[0] - p[0], d[2] - p[2]) || 1; return mel3(p, d, Math.min(q, m / l)); };
const corps = (e) => [e.x, e.air ? e.y : B.h(e.x, e.z), e.z];
/** Chaque plan rend l'œil, le point visé, l'angle et la profondeur de champ. D1499 : la caméra est posée, elle ne bouge plus du plan
 *  (u vaut alors .5) ; seul le train, qui file, est suivi : u y va de 0 à 1 pendant le plan. */
const pose_ = () => !B.tr;
/** D1499 : la silhouette d'une structure vue du ciel (la hauteur de ses toits), pour ne jamais poser la caméra dans un mur. */
const SILH = new Map(), NS = 192;
function silhouette(n) {
  let T = SILH.get(n); if (T) return T; const o = M.modeles[n], { V, I } = o.src, P = V.buffer ? new Int16Array(V.buffer, V.byteOffset, V.byteLength >> 1) : new Int16Array(V), g = (i, k) => (P[i * 10 + k] / 32767) * o.dem + o.mil[k], q = (x) => ((x + 1.6) / 3.2) * NS; T = new Float32Array(NS * NS).fill(-9);
  for (let t = 0; t < I.length; t += 3) { const [a, b, c] = [I[t], I[t + 1], I[t + 2]], X = [g(a, 0), g(b, 0), g(c, 0)].map(q), Z = [g(a, 2), g(b, 2), g(c, 2)].map(q), y = Math.max(g(a, 1), g(b, 1), g(c, 1)), x1 = Math.min(NS - 1, Math.max(...X)) | 0, z1 = Math.min(NS - 1, Math.max(...Z)) | 0; for (let j = Math.max(0, Math.min(...Z) | 0); j <= z1; j++) for (let i = Math.max(0, Math.min(...X) | 0); i <= x1; i++) if (T[j * NS + i] < y) T[j * NS + i] = y; }
  SILH.set(n, T); return T;
}
/** La hauteur du toit au-dessus d'un point du champ de bataille. */
function toit(x, z) { const s = B.s; if (!s || !M.modeles[s.m]?.src) return -99; const T = silhouette(s.m), c = Math.cos(s.a), n = Math.sin(s.a), X = (x - s.x) / s.k, Z = (z - s.z) / s.k, i = (((X * c - Z * n + 1.6) / 3.2) * NS) | 0, j = (((X * n + Z * c + 1.6) / 3.2) * NS) | 0; return i < 0 || j < 0 || i >= NS || j >= NS ? -99 : s.y + T[j * NS + i] * s.k; }
/** Un regard dégagé : rien autour de l'objectif, et rien entre lui et ce qu'il montre, au centre comme sur les côtés. */
function degage(o, v, e = .9) { for (let i = 0; i < 12; i++) { const a = i * .524, r = i % 2 ? .28 : .5; if (toit(o[0] + Math.cos(a) * r, o[2] + Math.sin(a) * r) > o[1] - .10) return 0; } const d = [v[0] - o[0], v[1] - o[1], v[2] - o[2]]; let n = 0; for (const w of [-.42, -.2, 0, .2, .42]) { const c = Math.cos(w), s = Math.sin(w), x = d[0] * c - d[2] * s, z = d[0] * s + d[2] * c; let ok = 1; for (let i = 1; i < 26 && ok; i++) { const q = (i / 26) * e; if (toit(o[0] + x * q, o[2] + z * q) > o[1] + d[1] * q) ok = 0; } n += ok; } return n / 5; }
const PLANS = {
  ouverture(u) { const a = B.centre('A'), d = but(), s = B.s, q = lisse(0, 1, u); let r = 0; for (const e of B.mobiles) if (e.air && e.u.camp === 'A') r = Math.max(r, a[0] - e.x + e.k * 2.6); r = Math.max(0, r - 4.9); /* derrière les appareils, jamais au milieu d'eux */ const g = s?.haut > 9 ? s.haut * 1.1 : 0; /* un ouvrage très haut : on recule et on lève les yeux, pour le voir jusqu'en haut */ return { o: pos(a, -7.5 - r - g * .22 + 2.6 * q, 4.6 - 1.2 * q, 6.2 + r * .35 + g * .10 - 3.6 * q), v: mel3(a, [d[0], d[1] + (s ? s.h * .3 : 0) + g * .20, d[2]], .72 + .16 * q), f: g ? .74 : .66, ou: .15 }; },
  epaule(u, e) { const p = corps(e), d = but(), k = e.u.g.k * (e.u.g.vif ? 1.5 : 1.7), c = e.u.camp === 'A' ? 1 : -1, v = loin(p, c > 0 ? [d[0], d[1] + (B.s ? B.s.h * .28 : 0), d[2]] : B.centre('A'), k * 6 + 7, .9); v[1] = Math.min(v[1], p[1] + k * .9 + Math.hypot(v[0] - p[0], v[2] - p[2]) * .14); /* une cible en l'air ne fait pas perdre le sujet */ return { o: pos(p, -c * (k * (4.6 - .9 * u) + 1.1), k * 1.7 + .5, k * 1.9 + .75 + .35 * u), v, f: .68, ou: .03 }; },
  // D1499 : depuis la base. Le rempart, au-dessus du parapet, l'assaut contre le bouclier à ses pieds ; la vigie, par-dessus les toits ; et du dehors, le pied du bouclier et son sommet
  rempart() {
    const s = B.s, c = B.front() || B.centre('A'), a0 = Math.atan2(c[2] - s.z, c[0] - s.x), v = [s.x + Math.cos(a0) * (s.bouclier + 3.2), s.y + .10 * s.k, s.z + Math.sin(a0) * (s.bouclier + 3.2)]; let b = null, m = .55; // la place libre la plus proche de l'assaut
    for (const w of [.16, -.16, .26, -.26, .38, -.38, .52, -.52, 0]) for (const h of [.28, .34, .40, .46]) for (const R of [1, .93]) { const o = [s.x + Math.cos(a0 + w) * s.r * R, s.y + h * s.k, s.z + Math.sin(a0 + w) * s.r * R], n = degage(o, v) - Math.abs(w) * .25 - (h - .28) * .9; if (n > m) { m = n; b = o; } }
    return b ? { o: b, v, f: .92, ou: 0, dans: 1 } : { ...PLANS.vigie(), rate: 1 }; },
  vigie() { const s = B.s, a = B.centre('A'); return { o: [s.x + .62 * s.k, s.y + .86 * s.k, s.z + .52 * s.k], v: [s.x - .9 * s.k, s.y + (B.nuee ? .55 : .10) * s.k, s.z + (a[2] - s.z) * .25 - .10 * s.k], f: .90, ou: 0, dans: 1 }; },
  pied() { const s = B.s, a = 2.35, R = s.bouclier + 3.4, x = s.x + Math.cos(a) * R, z = s.z + Math.sin(a) * R; return { o: [x, B.h(x, z) + .55, z], v: [s.x - s.bouclier * .28, s.y + s.bouclier * .62, s.z + 1], f: 1.02, ou: 0 }; },
  sommet() { const s = B.s, h = s.dome && !s.dome.tt ? s.bouclier * (s.forme?.h || 1) : Math.max(s.haut || 0, s.h * 1.3); return { o: [s.x - s.r * 1.15, s.y + h * 1.42, s.z + s.r * 1.10], v: [s.x + .4, s.y + h * .52, s.z - .5], f: .82, ou: 0 }; },
  nuee() { const s = B.s, L = B.mobiles.filter((e) => e.air && e.u.camp === 'A' && !e.mort); if (!L.length) return PLANS.large(.5); let x = 0, y = 0, z = 0; for (const e of L) { x += e.x; y += e.y; z += e.z; } x /= L.length; y /= L.length; z /= L.length; const d = s ? [s.x, s.y + s.h, s.z] : B.centre('D'), D = norme([d[0] - x, 0, d[2] - z]); return { o: [x - D[0] * 5.4 - D[2] * 2.6, y + 1.5, z - D[2] * 5.4 + D[0] * 2.6], v: [x + D[0] * 9, y - .8, z + D[2] * 9], f: .84, ou: 0 }; },
  /** L'appareil vient vers l'objectif et passe tout près : la caméra l'attend, un peu en contrebas de sa route. */
  passage(u, e) { const v = e.u.g.v, k = e.k, D = norme([e.dir[0], e.dir[1] * .4, e.dir[2]]), q = [e.x + D[0] * v * 1.5, e.y + D[1] * v * 1.5, e.z + D[2] * v * 1.5], w = 1.1 + k * 3.2; return { o: [q[0] - D[2] * w, q[1] - k * .9, q[2] + D[0] * w], v: [e.x + D[0] * v * .35, e.y + D[1] * v * .35, e.z + D[2] * v * .35], f: .80, ou: 0, m: [e.x, e.y, e.z] }; },
  epaule2(u, e) { const c = PLANS.epaule(u, e); c.o[2] = 2 * e.z - c.o[2]; return c; }, // l'autre épaule, quand la première est bouchée
  profil(u, e) { const p = corps(e), k = e.u.g.k * (e.u.g.vif ? 1.25 : 1.7), c = e.u.camp === 'A' ? 1 : -1; return { o: pos(p, c * (k * (1.6 - 2.4 * u) + .3), k * 4.4 + 1.6, k * 1.7 + .85), v: pos(p, c * k * .8, -.3, k * .45), f: .56, ou: .08, m: p }; },
  survol(u) { const E = B.etendue(), y = Math.max(B.h(E.x, E.z) + 3.2 + E.dz * .18, E.h * .8 + 1); return { o: [E.x - E.dx * (1.05 - .75 * u), y, E.z + E.dz * .35 + 1.5], v: [E.x + E.dx * (.10 + .5 * u), B.h(E.x, E.z), E.z - .5], f: .78, ou: .02 }; },
  maree(u) { const c = B.front(), E = B.etendue(); if (!c) return PLANS.large(u); const x = c[0]; return { o: [Math.min(x + 6.4 - 1.4 * u, (B.s ? B.s.x - B.s.r : 99) - .8), B.h(x + 5, c[2]) + 2.1 + .9 * u, c[2] + 2.6 + E.dz * .14], v: [c[0] - 2.4, c[1] + .2, c[2] - .4], f: .70, ou: .02 }; },
  // D1495 : les plans larges mènent le film. Un travelling le long du champ de bataille, une grue qui découvre le but, la mêlée vue d'en haut
  travelling(u) { const a = B.centre('A'), d = but(), s = B.s, c = mel3(a, d, s ? .60 : .5), w = Math.max(8, Math.abs(d[0] - a[0]) * .72 + (s ? s.r * .8 : 3)); return { o: pos(c, w * (.46 - .62 * u), w * .74 + 1, w * .30 + 1.1), v: pos(c, w * (.16 - .20 * u), -.6, s ? s.h * .30 : .4), f: .62, ou: 0 }; },
  grue(u) { const a = B.centre('A'), d = but(), s = B.s, q = lisse(0, 1, u); return { o: pos(a, -5.2 - .8 * q, 2.4 + 1.2 * q, 2.0 + 3.4 * q), v: mel3(a, [d[0], d[1] + (s ? s.h * .32 : 0), d[2]], .55 + .22 * q), f: .70, ou: .02 }; },
  crete(u) { const c = B.front(), a = 1.95 - .55 * u; if (!c) return PLANS.large(u); const R = 6.6 + Math.min(2.4, B.etendue().dz * .12); return { o: [c[0] + Math.cos(a) * R, c[1] + R * .78, c[2] + Math.sin(a) * R], v: [c[0] + (B.s ? .9 : 0), c[1] + .1, c[2] - .2], f: .60, ou: .02 }; },
  // le train en l'air : le long de la ligne, puis d'en bas
  ligne(u, e) { const p = corps(e), k = e.k; return { o: pos(p, 5.6 * k - 2.2 * u, 4.4 * k, 1.5 - .9 * u), v: pos(p, -2.4 * k, 0, -.5), f: .74, ou: .06, m: p }; },
  dessous(u, e) { const p = corps(e), k = e.k; return { o: [p[0] + 6.5 * k - 3 * u, B.h(p[0] + 6 * k, p[2] + 6 * k) + 1.1 + .5 * u, p[2] + 6.4 * k], v: pos(p, -1.6 * k, 0, -.6), f: .84, ou: .03 }; },
  large(u) { const a = B.centre('A'), d = but(), s = B.s, Et = B.etendue(), solo = !s && Et.dx < 6, w = Math.max(solo ? 5.2 : 9, Math.abs(d[0] - a[0]) + (s ? s.r * .9 : 3), Et.dz * 1.55 + 2, s ? 0 : Et.dx * 1.15) * (B.tr ? 1.12 : B.air && !s ? 1.15 : .84); const c = mel3(a, d, .5); return { o: pos(c, -w * .16 + w * .10 * u, w * .86 + 1, B.air && !s ? 1.6 : w * .26 + 1.1), v: [c[0] + w * .03, c[1] + (s ? s.h * .34 : B.tr ? 1.6 : B.air ? .3 : .5), c[2]], f: B.tr ? .78 : .66, ou: 0 }; },
  cible(u) { const d = but(), a = B.centre('A'), s = B.s, r = s ? s.r : 2; if (s && (paires.get('cible') || 0) % 2) return { o: pos(d, -r * 1.35 - 1.0 + u * .7, r * 1.25 + 1.2, s.h * .60 + 1.2), v: [d[0], d[1] + s.h * .30, d[2]], f: .70, ou: .03 }; return { o: pos(d, r * .35 + 1.2, r * 1.5 + 1.4 - u, (s ? s.h * .55 : 1) + 1.0), v: mel3(d, a, .60), f: .74, ou: .03 }; },
  orbite(u) { const c = B.tr && B.moment?.e, d = c ? [c.x, c.y, c.z] : but(), s = B.s, r = s ? s.r * (s.r > 6 ? 2.45 : 2.25) + (s.haut ? 4.2 : 1.5) : 7, a = 2.42 - .42 * u; return { o: [d[0] + Math.cos(a) * r, d[1] + (s ? (s.genre === 'barrage' ? 5.6 : s.h * 1.25) : 2.6) + 1.2, d[2] + Math.sin(a) * r], v: [d[0] - (s ? s.r * .22 : 0), d[1] + (s ? (s.haut ? s.haut * .44 : s.h * .36) : 0), d[2]], f: .72, ou: .03 }; },
  contre(u) { const d = but(), s = B.s, r = s ? s.r : 3; return { o: pos(d, -r * (s?.haut ? 2.0 : 1.55) - 2.4 + 1.1 * u, r * .74 + 1.2, 1.35 + .9 * u), v: [d[0], d[1] + (s ? (s.haut ? s.haut * .46 : s.h * .52) : .4), d[2] - .4], f: .84, ou: .03 }; },
  melee(u) { const s = B.s, q = .32 + .68 * B.ech, f = B.front(); if (!f) return PLANS.large(u); const c = f.slice(0, 3); if (!s) return { o: pos(c, -3.2 + 1.4 * u, 4.9, 2.5), v: pos(c, .7, 0, .35), f: .66, ou: .03 }; const X = c[0] - s.x, Z = c[2] - s.z, l = Math.hypot(X, Z) || 1, n = [X / l, Z / l]; return { o: [c[0] + n[0] * 4.6 * q - n[1] * (5.4 - 1.8 * u) * q, c[1] + 3.3 * q, c[2] + n[1] * 4.6 * q + n[0] * (5.4 - 1.8 * u) * q], v: [c[0] + n[1] * .5 * q, c[1] + .5 * q, c[2] - n[0] * .5 * q], f: .72, ou: .03 }; },
  plongee(u) { const a = B.centre('A'), d = but(), c = mel3(a, d, .55); return { o: pos(c, -3 + 2 * u, 9.5, 12), v: c, f: .70, ou: 0 }; },
  // en vol
  poursuite(u, e) { const k = e.k, vrai = B.cap(e), en = B.centre(e.u.camp === 'A' ? 'D' : 'A'), w = [en[0] - e.x, en[1] - e.y, en[2] - e.z], l = Math.hypot(...w) || 1, D = norme(vrai.map((q, i) => q * .45 + (w[i] / l) * .65 + 1e-4)); return { o: [e.x - D[0] * k * 6.0 - D[2] * k * 1.7, e.y - D[1] * k * 5.4 + k * 2.0, e.z - D[2] * k * 6.0 + D[0] * k * 1.7], v: [e.x + D[0] * 7, e.y + D[1] * 7, e.z + D[2] * 7], f: .86, ou: .03, ro: -(e.rl || 0) * .35, m: [e.x, e.y, e.z] }; },
  flanc(u, e) { const c = e.u.camp === 'A' ? 1 : -1, k = e.k * (e.u.g.m === 'valkyrie' ? 1 : 1.6); const G = e.u.g.m === 'valkyrie' ? 1.35 : 1; return { o: [e.x + c * k * (4.3 - 2.2 * u) * G, e.y + k * .30 + u * k * 1.1, e.z + k * 4.0 * G], v: [e.x + c * k * .8, e.y - k * .1, e.z], f: .66, ou: .10, m: [e.x, e.y, e.z] }; },
  proue(u, e) { const c = e.u.camp === 'A' ? 1 : -1; return { o: [e.x - c * e.k * (3.9 - .6 * u), e.y + e.k * 1.15, e.z + e.k * 1.5], v: [e.x + c * 9, e.y - .4, e.z - .6], f: .72, ou: 0 }; },
};
const but = () => (B.s ? [B.s.x, B.s.y, B.s.z] : B.centre('D'));
/** La suite des plans, écrite d'après ce qui se bat vraiment : chaque genre d'unité présent a droit à son gros plan, à tour de
 *  rôle dans les deux camps ; D1495 : les plans larges mènent, un plan sur quatre s'approche d'une unité (un sur deux dans un petit combat), jamais au ras du sol. Une coupe toutes les trois secondes environ. */
function grille() {
  const S = B.SAL, st = !!B.s, L = [], genres = (c) => { const t = {}; for (const e of B.mobiles) if (e.u.camp === c) (t[e.u.g.m] ||= { q: c, m: e.u.g.m, air: !!e.air, g: e.u.g, n: 0 }).n++; return Object.values(t).sort((a, b) => b.g.k * (b.g.vif ? 1.2 : 1) - a.g.k * (a.g.vif ? 1.2 : 1)); };
  const A = genres('A'), D = genres('D'), qui = []; for (let i = 0; i < Math.max(A.length, D.length); i++) { if (A[i]) qui.push(A[i]); if (D[i]) qui.push(D[i]); if (A[i] && D.length && !D[i]) qui.push(A[i]); }
  const nA = B.mobiles.filter((e) => e.u.camp === 'A').length, nT = B.mobiles.length, peu = nA <= 9 && nT <= 16, foule = nT > 85, solA = A.some((g) => !g.air), ciel = B.mobiles.some((e) => e.air), mel_ = A.some((g) => g.g.melee && !g.air);
  const po = pose_(), nue = st && B.mobiles.filter((e) => e.air && e.u.camp === 'A').length > 5; B.nuee = nue; const vues = { valkyrie: ['proue', 'flanc'], loco: ['ligne', 'dessous'], air: po ? ['passage'] : ['poursuite', 'flanc'], sol: ['epaule', 'profil'] }, tour = {}, gros = (g) => { const v = vues[g.m] || vues[g.air ? 'air' : 'sol'], k = g.q + g.m; tour[k] = (tour[k] ?? -1) + 1; return [v[tour[k] % v.length], g.q, g.m]; };
  const larges = ['travelling', 'large']; if (st) larges.push('orbite', 'cible'); if (solA && (st || D.some((g) => !g.air))) larges.push('crete', 'melee'); if (!B.tr && !peu) larges.push('grue'); if (foule) larges.push('survol'); if (foule && solA) larges.push('maree'); if (st) larges.push('contre'); if (!st && !ciel && !peu) larges.push('plongee');
  if (st && B.s.genre === 'colonie') larges.splice(1, 0, 'vigie'); if (st && B.s.genre === 'colonie' && solA) larges.splice(1, 0, 'rempart'); if (nue) larges.splice(1, 0, 'sommet', 'nuee', 'pied');
  const met = (p, d) => { const t = L.length ? L[L.length - 1].t + L[L.length - 1].d : 0; L.push({ n: p[0], q: p[1], m: p[2], d, t }); };
  B.larges = [...new Set(larges)]; B.genres = [...A, ...D]; vus.length = 0; paires.clear(); met(['ouverture'], 2.4); if (foule && solA) met(['maree'], 2.6); else if (nue) met(['nuee'], 2.6); else if (A[0]) met(st ? ['grue'] : gros(A[0]), 2.6); if (st) met(['contre'], 2.4); else if (D[0]) met(gros(D[0]), 2.2); else met(['large'], 2.6);
  let a = 0, b = 0; for (let i = 0; i < B.n * 2 + 2; i++) { const pres = qui.length && (peu ? i % 2 === 1 : i % 4 === 3); met(pres ? gros(qui[a++ % qui.length]) : [larges[b++ % larges.length]], Math.max(S / 2, pres ? 2.4 : 3.2)); }
  return L;
}
/** Un corps qui barre le premier plan : assez près de l'objectif pour cacher la scène, et devant le sujet. Rend la part cachée. */
function barre(o, v, fov, e) {
  const f = norme([v[0] - o[0], v[1] - o[1], v[2] - o[2]]), l = Math.hypot(f[0], f[2]) || 1, ta = Math.tan(fov / 2), asp = innerWidth / innerHeight, sd = e ? Math.hypot(e.x - o[0], e.z - o[2]) * .85 : 1e9; let s = 0;
  for (const m of B.mobiles) { if (m === e || m.cache) continue; const y = (m.air ? m.y : B.h(m.x, m.z) + m.k * .4), a = [m.x - o[0], y - o[1], m.z - o[2]], z = a[0] * f[0] + a[1] * f[1] + a[2] * f[2]; if (z < -.2 || z > sd) continue; const q = (m.k * .8) / (Math.max(z, .12) * ta), x = Math.abs(a[2] * f[0] - a[0] * f[2]) / l / (Math.max(z, .12) * ta * asp); if (q > .34 && x < 1 + (q * .55) / asp) s = Math.max(s, Math.min(1.5, q)); }
  return s;
}
/** Le réalisateur : avant chaque coupe, il essaie les plans possibles et garde celui où il se passe le plus de choses.
 *  Comptent les unités vivantes assez grandes à l'image, les tirs et les impacts à venir, un sujet dégagé, et la variété. */
const vus = [], paires = new Map(), paire = (n, e) => n.replace('2', '') + e.u.camp + e.u.g.m, range = () => { if (plan && suivi?.e?.u) { const k = paire(plan.n, suivi.e); paires.set(k, (paires.get(k) || 0) + 1); } if (plan) { const n = plan.n.replace('2', ''); paires.set(n, (paires.get(n) || 0) + 1); } }; // ce que le combat a déjà montré : tel cadre sur tel genre d'unité
const futur = (m, a) => { if (m.mort || !a || B.tr) return corps(m); if (m.air) { const v = (m.u.g.v || 0) * .7 * a; return [m.x + m.dir[0] * v, m.y + m.dir[1] * v, m.z + m.dir[2] * v]; } const X = m.x + Math.cos(m.a) * (m.vit || 0) * a, Z = m.z - Math.sin(m.a) * (m.vit || 0) * a; return [X, B.h(X, Z), Z]; };
let POS = null; // où sont, puis où seront les unités pendant le plan : la caméra ne les suivra pas
const compose = (n, u, e, d) => { B.av = pose_() ? d * .5 : 0; const c = PLANS[n](pose_() ? .5 : u, e); B.av = 0; return c; };
function note(n, e, d, cadre) {
  const S = B.s, t = B.t, venir = B.plan.filter((p) => p.t > t && p.t < t + d + .6).slice(0, 60), asp = innerWidth / innerHeight; let T = 0;
  const P0 = POS || [.12, .75].map((q) => new Map(B.mobiles.map((m) => [m, futur(m, q * d)]))); [.15, .8].forEach((u, iu) => {
    const c = cadre || compose(n, u, e, d), P = P0[iu]; if (c.rate) { T = -99; return; } const o = c.o.slice(), v = c.v; if (!c.dans) o[1] = Math.max(o[1], B.h(o[0], o[2]) + .16); const f = norme([v[0] - o[0], v[1] - o[1], v[2] - o[2]]), dr = norme([-f[2], 0, f[0]]), ha = [dr[1] * f[2] - dr[2] * f[1], dr[2] * f[0] - dr[0] * f[2], dr[0] * f[1] - dr[1] * f[0]], ta = Math.tan(c.f / 2);
    const vu = (p, k) => { const a = [p[0] - o[0], p[1] - o[1], p[2] - o[2]], z = a[0] * f[0] + a[1] * f[1] + a[2] * f[2]; if (z < k * .7) return z > -k && Math.hypot(...a) < k * 1.1 ? -1 : 0; const x = (a[0] * dr[0] + a[2] * dr[2]) / (z * ta * asp), y = (a[0] * ha[0] + a[1] * ha[1] + a[2] * ha[2]) / (z * ta); if (Math.abs(x) > .92 || Math.abs(y) > .9) return 0; return (k / (z * ta)) * (1 - .35 * Math.max(Math.abs(x), Math.abs(y))); };
    let s = 0, gr = 0, A = 0, D = 0; for (const m of B.mobiles) { const w = vu(P.get(m), m.k); if (w < 0) s -= m.mort ? 1.5 : 1; else if (w > .012) { const q = Math.min(1, w * 5) * (m.mort ? .12 : m.geste || t - (m.coup || -9) < 1.5 || m.vit > .3 || m.air ? 1.3 : .8); s += q; if (!m.mort) { gr = Math.max(gr, w); if (m.u.camp === 'A') A += q; else D += q; } } }
    s = 3.2 * (1 - Math.exp(-s / 2.6)) + Math.min(1.1, gr * 5); if (A > .15 && D > .15) s += 1.1; let ac = 0; for (const p of venir) { const a = B.unites[p.de], b = B.unites[p.vers]; for (const q of [a, b]) { const m = q?.membres.find((x) => !x.mort); if (m && vu(corps(m), m.k) > .02) ac += .16; } } s += Math.min(1.8, ac);
    if (B.tr) { const V = B.wagons.filter((m) => !m.mort || !m.pose || t - m.pose < 3); if (V.length) { const n = V.filter((m) => vu([m.x, m.y + .5, m.z], m.k) > .03).length; s += n ? .7 + Math.min(.8, n * .25) : -1.1; } } // le train reste le sujet
    if (S) { const w = vu([S.x, S.y + S.h * .3, S.z], S.r); if (w > .15 && w < 1.3) s += .7 + (A > .1 ? .5 : 0); if (gr < .02 && !venir.length) s -= 1; }
    if (e) { const p = corps(e); p[1] += e.k * .4; let ca = 0; const dx = p[0] - o[0], dy = p[1] - o[1], dz = p[2] - o[2], l2 = dx * dx + dy * dy + dz * dz; for (const m of B.mobiles) { if (m === e || m.cache) continue; const y = m.air ? m.y : B.h(m.x, m.z) + m.k * .35, q = ((m.x - o[0]) * dx + (y - o[1]) * dy + (m.z - o[2]) * dz) / l2; if (q < -.1 || q > .85) continue; if (Math.hypot(o[0] + dx * q - m.x, o[1] + dy * q - y, o[2] + dz * q - m.z) < m.k * .55) { s -= 1.8; break; } } for (let i = 1; i < 9; i++) { const q = i / 9, x = mel3(o, p, q); if (B.h(x[0], x[2]) > x[1] + .02) ca = 1; } if (ca) s -= 2; if (S && !e.air && Math.hypot(o[0] - S.x, o[2] - S.z) < S.r + .3) s -= 1.6; if (e.mort) s -= 3; }
    s -= barre(o, v, c.f, e) * 3.4;
    T += s / 2;
  });
  const i = vus.lastIndexOf(n.replace('2', '')); if (i >= 0) T -= [2.2, 1.2, .7, .3][vus.length - 1 - i] || 0; if (vus.length && (PRES.has(n) === PRES.has(vus[vus.length - 1]))) T -= .55; if (PRES.has(n) && !B.tr) T -= B.mobiles.length <= 16 ? .2 : .9; if (e && suivi && e === suivi.der) T -= .8; if (e?.u) T -= Math.min(2, 1.1 * (paires.get(paire(n, e)) || 0)); T -= Math.min(1.8, (e ? .35 : .5) * (paires.get(n.replace('2', '')) || 0)); return T;
}
const PRES = new Set(['passage', 'ligne', 'dessous', 'epaule', 'epaule2', 'profil', 'poursuite', 'flanc', 'proue']);
function realise(p) {
  if (p.n === 'ouverture' || !B.plan) return null; const L = []; POS = [.12, .75].map((q) => new Map(B.mobiles.map((m) => [m, futur(m, q * p.d)]))); for (const n of B.larges) L.push([n, null]); if (p.q) L.push([p.n, heros(p.q, 0, p.m)]);
  for (const g of B.genres) { const e = heros(g.q, 0, g.m); if (e) for (const n of g.air ? (g.m === 'valkyrie' ? ['proue', 'flanc'] : g.m === 'loco' ? ['ligne', 'dessous'] : pose_() ? ['passage'] : ['poursuite', 'flanc']) : ['epaule', 'epaule2', 'profil']) L.push([n, e]); }
  let b = null, m = -98; for (const [n, e] of L) { if (PRES.has(n) && !e) continue; const s = note(n, e, p.d); if (s > m) { m = s; b = { n, e }; } } POS = null; return b;
}
const p_fin = () => (B.s?.tombe ? 9 : 5);
let garde = 0;
function choisit() {
  const t = B.t, m = B.moment; if (m && (m.genre === 'dome' || m.genre === 'chute') && t - m.t < (B.s?.breche > 0 && m.genre === 'chute' ? 6.4 : m.genre === 'dome' ? 4 : 3.6)) return { n: 'orbite', d: B.s?.breche > 0 ? 6.4 : m.genre === 'dome' ? 4 : 3.6, t: m.t, cle: 'm' + m.t };
  if (t >= B.fin) return { n: B.s ? 'orbite' : 'large', d: p_fin(), t: B.fin, cle: 'fin' }; let g = B.plans[0]; for (const p of B.plans) if (p.t <= t) g = p; if (plan && plan.cle === g.t + (plan.bis || 0) / 100) return { ...g, t: plan.t, cle: plan.cle }; return { ...g, cle: g.t };
}
/** Une explosion secoue l'image, pas la caméra : un léger glissement, au pixel près. */
function tremble() { const t = B.t, s = B.tr ? 0 : E.secousse ** 1.5; IMAGE[0] = (Math.sin(t * 31) * .5 + Math.sin(t * 66 + 2) * .3) * s * .012; IMAGE[1] = (Math.sin(t * 37 + 1) * .5 + Math.sin(t * 79 + 5) * .3) * s * .016; }
function camera(dt) {
  const p = choisit(); if (!plan || plan.cle !== p.cle) { range(); const re = (p.cle === 'fin' && (B.s?.tombe || B.s?.breche || (B.tr && !B.wagons.some((e) => !e.mort)))) || String(p.cle)[0] === 'm' ? null : realise(p); if (re) p.n = re.n; let e = re ? re.e : p.q && p.m ? heros(p.q, 0, p.m) : null; vus.push(p.n.replace('2', '')); if (vus.length > 4) vus.shift(); if (!re && !e && p.q) { const vol = ['passage', 'poursuite', 'flanc', 'proue', 'ligne', 'dessous'].includes(p.n); e = heros(p.q, vol) || heros(p.q === 'A' ? 'D' : 'A', vol); } if (!re && p.q && !e) p.n = 'large'; suivi = { e, der: e, neuf: 1 }; plan = p; }
  let e = suivi.e; if (B.tr && e && e.mort && B.t - e.mort > 1.1 && ['epaule', 'epaule2', 'profil', 'poursuite', 'flanc', 'proue', 'ligne', 'dessous'].includes(plan.n)) { const vol = !!e.air; e = suivi.e = heros(e.u.camp, vol) || heros('A', vol) || heros('D', vol); if (!e) plan.n = 'large'; suivi.neuf = 1; }
  if ((garde -= dt) < 0) { garde = .35; if (typeof plan.cle === 'number' && B.t - plan.t > .7 && B.t > 3 && (plan.bis || 0) < 3) { const gene = B.mobiles.some((x) => { if (x === e || x.cache) return false; const X = x.x - cam.oeil[0], Y = (x.air ? x.y : B.h(x.x, x.z) + x.k * .4) - cam.oeil[1], Z = x.z - cam.oeil[2], V = norme([cam.vise[0] - cam.oeil[0], cam.vise[1] - cam.oeil[1], cam.vise[2] - cam.oeil[2]]); return Math.hypot(X, Y, Z) < x.k * 1.9 && X * V[0] + Y * V[1] + Z * V[2] > 0; }) || barre(cam.oeil, cam.vise, cam.fov, e) > .55 || (plan.n === 'passage' && e && !e.mort && (() => { const V = norme([cam.vise[0] - cam.oeil[0], cam.vise[1] - cam.oeil[1], cam.vise[2] - cam.oeil[2]]), W = norme([e.x - cam.oeil[0], e.y - cam.oeil[1], e.z - cam.oeil[2]]); return V[0] * W[0] + V[1] * W[1] + V[2] * W[2] < .80; })()), s = gene ? -5 : note(plan.n, suivi.e, .8, pose_() && cam.c), malus = 2.2; if (s + malus < 1.5) { const r = realise({ ...plan, q: null }); if (r && (r.n !== plan.n || r.e !== suivi.e) && note(r.n, r.e, .8) > s + 1.2) { const b = (plan.bis || 0) + 1; plan.cle0 ??= plan.cle; range(); plan = { ...plan, n: r.n, t: B.t, d: Math.max(1.6, plan.d), bis: b, cle: plan.cle0 + b / 100, cle0: plan.cle0 }; e = r.e; suivi = { e, der: e, neuf: 1 }; vus.push(r.n.replace('2', '')); if (vus.length > 4) vus.shift(); } } } }
  tremble(); if (pose_() && !suivi.neuf && cam.c) return; // la caméra est posée : elle ne bouge plus jusqu'à la coupe
  cam.n = (cam.n || 0) + 1; B.pres = PRES.has(plan.n);
  const u = Math.min(1.4, (B.t - plan.t) / plan.d), c = compose(plan.n, u, e, plan.d), k = suivi.neuf ? 1 : 1 - Math.exp(-dt * 7); suivi.neuf = 0;
  if (plan.n === 'orbite' && !B.s) c.o[1] += .5; for (const x of B.mobiles) if (x.air && x.u.g.m === 'valkyrie' && x !== e) { const a = Math.abs(c.o[0] - x.x) / (x.k * 3.3), b = Math.abs(c.o[2] - x.z) / (x.k * 2.1), y = x.k * 1.1; if (a < 1 && b < 1 && Math.abs(c.o[1] - x.y) < y) c.o[1] = mel(c.o[1], x.y + y, lisse(1, .6, Math.max(a, b))); }
  { const X = B.tr ? B.tr.ox : 0, d = X - (cam.ox ?? X); cam.ox = X; if (B.tr && d > 0 && d < 3 && String(plan.cle)[0] !== 'm' && !(e && e.mort)) { if (cam.brutO) cam.brutO[0] += d; if (cam.brutV) cam.brutV[0] += d; } }
  cam.brutO = mel3(cam.brutO || c.o, c.o, k); cam.brutV = mel3(cam.brutV || c.v, c.v, k); let o = cam.brutO.slice(), v = cam.brutV.slice(), f = c.f;
  { const p = [0, 0]; let up = 0; for (const x of B.mobiles) { if (x === e || x.cache) continue; const X = o[0] - x.x, Z = o[2] - x.z, l = Math.hypot(X, Z) || .01, r = x.k * (x.air ? 1.5 : x.u.g.vif ? 1.7 : 1.5) + .12, y = x.air ? x.y : B.h(x.x, x.z) + x.k * .4; if (l < r && Math.abs(o[1] - y) < x.k * .8 + .25) { const f = r - l; p[0] += (X / l) * f; p[1] += (Z / l) * f; up = Math.max(up, f * .5); } } const m = Math.hypot(...p), z = m > 1.8 ? 1.8 / m : 1, q = k === 1 ? 1 : 1 - Math.exp(-dt * 4); cam.ec = mel3(cam.ec && k !== 1 ? cam.ec : [0, 0, 0], [p[0] * z, up, p[1] * z], q); o = o.map((w, i) => w + cam.ec[i]); }
  cam.c = c; if (B.s && !c.dans) { const s = B.s, dx = o[0] - s.x, dz = o[2] - s.z, d = Math.hypot(dx, dz), m = s.r * 1.12 + .5; if (d < m && o[1] < s.y + s.h * 1.35) { o[0] = s.x + (dx / d) * m; o[2] = s.z + (dz / d) * m; } }
  // jamais sous terre, ni derrière une butte
  const eau = Math.max(0, B.profondeur(o[0], o[2])); let y = B.h(o[0], o[2]) + eau + (eau ? .30 : .16); if (!c.dans) for (let i = 1; i < 9; i++) { const q = i / 12, a = B.h(o[0] + (v[0] - o[0]) * q, o[2] + (v[2] - o[2]) * q) + .10; y = Math.max(y, (a - v[1] * q) / (1 - q)); }
  // un plan large voit le pied de l'ouvrage, et aucune butte ne remplit le bas du cadre
  if (B.s && !c.dans && !PRES.has(plan.n)) { const s = B.s, D = Math.hypot(o[0] - s.x, o[2] - s.z), qm = Math.max(0, 1 - (s.r * 1.02) / D), by = s.y + s.h * .08, y0 = o[1]; for (let i = 0; i < 11; i++) { const q = (i / 10) * qm, a = B.h(o[0] + (s.x - o[0]) * q, o[2] + (s.z - o[2]) * q) + .10; y = Math.max(y, Math.min(y0 + 2.4, (a - by * q) / (1 - q))); }
    if (plan.n === 'large' || plan.n === 'cible') { const dx = v[0] - o[0], dz = v[2] - o[2], l = Math.hypot(dx, dz) || 1; for (let i = 1; i < 9; i++) y = Math.max(y, Math.min(y0 + 1.8, B.h(o[0] + (dx / l) * i * .55, o[2] + (dz / l) * i * .55) + .85 + i * .13)); } }
  const su = e && !e.air && PRES.has(plan.n) ? [e.x, B.h(e.x, e.z) + e.k * .4, e.z] : null; if (su) for (let i = 0; i < 8; i++) { const q = i / 10, a = B.h(o[0] + (su[0] - o[0]) * q, o[2] + (su[2] - o[2]) * q) + .08; y = Math.max(y, Math.min(o[1] + e.k * 1.6, (a - su[1] * q) / (1 - q))); } cam.leve = mel(cam.leve || 0, Math.max(0, y - o[1]), k === 1 ? 1 : 1 - Math.exp(-dt * 5)); o[1] = Math.max(o[1] + cam.leve, B.h(o[0], o[2]) + eau + (eau ? .26 : .14));
  // D1489 : le sujet d'un plan rapproché ne sort jamais du cadre, où que soit sa cible
  if (su) { const L = Math.hypot(v[0] - o[0], v[1] - o[1], v[2] - o[2]), a = norme([v[0] - o[0], v[1] - o[1], v[2] - o[2]]), b = norme([su[0] - o[0], su[1] - o[1], su[2] - o[2]]), an = Math.acos(Math.max(-1, Math.min(1, a[0] * b[0] + a[1] * b[1] + a[2] * b[2]))), li2 = f * .37; if (an > li2) { const q = Math.min(1, (an - li2) / an), s = Math.sin(an) || 1, x = Math.sin((1 - q) * an) / s, z = Math.sin(q * an) / s; v = a.map((w, i) => o[i] + (w * x + b[i] * z) * L); } }
  const t = B.t, se = B.tr ? E.secousse ** 1.5 : 0, br = (a, b) => Math.sin(t * a + b) * .5 + Math.sin(t * a * 2.13 + b * 3) * .3, di = Math.hypot(o[0] - v[0], o[1] - v[1], o[2] - v[2]); if (B.tr) { v[0] += (br(.9, 1) * .006 + br(31, 2) * se * .022) * di; v[1] += (br(1.1, 4) * .006 + br(37, 5) * se * .026) * di; v[2] += (br(.8, 7) * .006 + br(29, 8) * se * .022) * di; }
  const asp = innerWidth / innerHeight; cam.fov = 2 * Math.atan(Math.tan(f / 2) * Math.pow(Math.max(1, 1.6 / asp), .72)); cam.oeil = o; cam.vise = v; const m = c.m || v; cam.map = Math.hypot(o[0] - m[0], o[1] - m[1], o[2] - m[2]); cam.ouv = c.ou; cam.sujet = mel3(o, m, cam.map > 9 ? .75 : 1); const ro = (c.ro || 0) + br(27, 3) * se * .02; cam.haut = [Math.sin(ro), Math.cos(ro), 0];
}

/* ------------------------------------------------------------------ tableau de bord */
const NOMS = { ruche: 'Couvée', bat: 'Base', bou: 'Bouclier' };
let lignes = [];
function tableau() {
  const g = (camp) => { const t = {}; B.unites.forEach((u) => { if (u && u.camp === camp && !(u.type === 'tour')) (t[u.type] ||= []).push(u); }); return Object.entries(t).map(([k, L]) => ({ k, nom: GENRES[k].nom, im: GENRES[k].m, f: () => L.reduce((s, u) => s + u.hv, 0) / L.length })); };
  const A = g('A'), D = g('D'), s = B.s; if (s) { D.unshift({ k: s.genre, nom: R.nom || s.nom, im: s.m, f: () => s.sante }); if (s.dome) D.unshift({ k: 'bou', nom: 'Bouclier', f: () => s.dome.force }); }
  lignes = []; const c = (id, L, camp, qui, nom) => { const o = $(id); o.textContent = ''; const w = document.createElement('div'); w.className = 'who'; w.textContent = qui; const sm = document.createElement('small'); sm.textContent = nom; w.appendChild(sm); o.appendChild(w); for (const l of L.length > 6 ? [...L.slice(0, 5), { k: 'autres', nom: 'Autres', f: () => L.slice(5).reduce((s, x) => s + x.f(), 0) / (L.length - 5) }] : L) { const r = document.createElement('div'); r.className = 'row'; r.dataset.c = l.k === 'bou' ? 'bou' : l.k; const la = document.createElement('div'); la.className = 'lab'; if (l.im && portraits[l.im]) { const i = new Image(); i.src = portraits[l.im]; i.alt = ''; la.appendChild(i); } la.appendChild(document.createTextNode(l.nom)); const v = document.createElement('div'); v.className = 'val'; const b = document.createElement('i'), n = document.createElement('b'); v.append(b, n); r.append(la, v); o.appendChild(r); lignes.push({ r, b, n, f: l.f, der: -1 }); } };
  const who = R.who || [R.essaim && B.unites.some((u) => u?.camp === 'A' && u.g.vif && u.type !== 'inf') ? 'L’Essaim' : 'Assaillant', 'Défenseur']; c('sideA', A, 'A', who[0], R.noms[0]); c('sideD', D, 'D', who[1], R.noms[1]);
  $('title').textContent = R.titre; $('locT').textContent = LIEUX[R.lieu][0] + ' · ' + LIEUX[R.lieu][1]; const p = $('pips'); p.textContent = ''; for (let i = 0; i < B.n; i++) p.appendChild(document.createElement('i')); $('res').classList.remove('on');
}
function maj() {
  for (const l of lignes) { const v = Math.round(l.f() * 100); if (v === l.der) continue; if (l.der > 0 && v < l.der - 2) { l.r.classList.remove('hit'); void l.r.offsetWidth; l.r.classList.add('hit'); } l.der = v; l.b.style.width = v + '%'; l.n.textContent = v + '%'; l.r.classList.toggle('out', v <= 0); }
  const t = B.t, k = B.salve(), e = t < B.INTRO ? 'DÉPLOIEMENT' : t >= B.fin ? 'FIN DU COMBAT' : 'SALVE ' + (k + 1) + ' / ' + B.n; if ($('salve').textContent !== e) { $('salve').textContent = e; [...$('pips').children].forEach((o, i) => o.classList.toggle('on', t >= B.INTRO && i <= k)); }
}
function resultat() {
  const c = $('card'); c.textContent = ''; const el = (n, t, k, p = c) => { const o = document.createElement(n); if (k) o.className = k; if (t) o.textContent = t; p.appendChild(o); return o; }; el('div', R.issue.k + ' · ' + LIEUX[R.lieu][0], 'k'); el('h2', R.issue.h); el('p', R.issue.txt); const m = el('div', '', 'cmp');
  [['a', 'sideA', 0], ['d', 'sideD', 1]].forEach(([q, id, i]) => { const d = el('div', '', q, m); el('h4', (R.who?.[i] || R.noms[i]) + ' · conservé', '', d); const u = el('ul', '', '', d); [...$(id).querySelectorAll('.row')].forEach((r) => { const li = el('li', '', '', u); el('span', r.querySelector('.lab').textContent, '', li); el('b', r.querySelector('b').textContent, '', li); }); });
  const b = el('div', '', 'btns'), bt = (t, f, p) => { const o = el('button', t, p, b); o.onclick = f; }; if (DU_JEU && !INTEGRE) { bt('Continuer', () => parent.postMessage({ type: 'fermer-replay' }, location.origin), 'p'); bt('Rapport détaillé', () => parent.postMessage({ type: 'rapport-replay' }, location.origin)); } bt('Revoir', () => lance(R), DU_JEU && !INTEGRE ? '' : 'p'); $('res').classList.add('on');
}
/** Les portraits du tableau : les vrais modèles, photographiés une fois. */
function photos() {
  const noms = new Set(B.unites.filter(Boolean).map((u) => u.g.m)); if (B.s) noms.add(B.s.m); const c = document.createElement('canvas'); c.width = c.height = 112; const x = c.getContext('2d'), n0 = M.niveau; M.niveau = 0; M.dimensionne(224, 224);
  for (const n of noms) { if (portraits[n]) continue; const m = M.modeles[n], h = m.cadre || m.dem; M.vide_(); const os = m.os, f = os ? os.clips.pose[0] : 0, y0 = 300, l = M.ajoute(n, 'p', mat(0, y0 - (m.air ? 0 : (m.h || m.mil[1] * 2) * .5), 0, -.55, 1), [f, f, 0, 0], [0, .04, 0, 0]); l.u = { uPeint: m.prog === 'vif' ? [.24, .27, .30] : [.064, .118, .212], uCamp: [.05, .34, .80], uLueur: m.prog === 'vif' ? [2.4, .8, .5] : [.8, 1.2, 1.5], uSale: .2 };
    const d = h * 3.1; M.rendu({ cam: { oeil: [d * .72, y0 + d * .30, d * .72], vise: [0, y0, 0], fov: .56, map: d, ouv: 0, sujet: [0, y0, 0] }, temps: 1, milieu: [0, y0, 0], ciel: { ...CIELS['teide-ete'], soleil: norme([.2, .7, .75]), haut: [.10, .16, .24], bas: [.16, .22, .30], terre: [.05, .06, .08], brume: 0, cirrus: 0, nuage: 0 }, lum: { p: new Float32Array(32), c: new Float32Array(24) }, domes: [], effets: { n: 0 }, brules: new Float32Array(96), mucus: [0, 0, 0, 0], dalle: [0, 0, 0, 0], terre: [.2, .2, .2], vide: 1 }); x.clearRect(0, 0, 112, 112); x.drawImage($('cv'), 0, 0, 112, 112); portraits[n] = c.toDataURL('image/webp', .9); }
  M.niveau = n0;
}

/* ------------------------------------------------------------------ vie de la page */
const SECRET = { banc: 0 };
/** D1710 : ce que la scène demandera à la carte graphique en plus de ses modèles ; commandé d'avance, tout se prépare ensemble. */
function commande(R) {
  const a = (t) => R.unites.some((u) => u.type === t), q = R.base ? STRUCTURES[R.structure || 'colonie'].m : '', fin = (R.sante_base || R.santeBase || [1]).at(-1), v = { metropole: 1.2, capitale: 1.2 }[q] || (INFRAS[q] ? 2 : 1); M.infeste = q === 'colonie' && fin <= .001 && R.unites.some((u) => u.camp === 'A' && GENRES[u.type]?.vif && GENRES[u.type].m !== 'inf') ? 1 : 0;
  M.demande('herbe'); if (R.essaim) M.demande('vif'); for (const g of [0, 1, 2]) { if (q && q !== 'ruche') M.demande(`machine|${v}|${g}${M.infeste ? '|m' : ''}`); if (g < 2) M.demande('machine|0|' + g); }
  if (a('ruche') || M.infeste) ['mucus', 'ombremucus'].forEach((k) => M.demande(k)); if (R.base) M.demande(STRUCTURES[R.structure]?.forme ? 'contour' : 'bouclier'); if (q === 'colonie' || q === 'superviseur' || (a('train') && !R.base)) M.demande('verre'); if (q === 'barrage') M.demande('eau'); }
/** Quand chaque étape du chargement s'est finie, en millisecondes (lu par outils/modeles3d/poids.mjs). */
const etape = (n) => { (window.__temps ||= {})[n] ??= Math.round(performance.now()); };
async function lance(r) {
  const n = ++chargement; R = r; fini = false; horloge = 0; plan = null; $('res').classList.remove('on'); voile(1); commande(R); etape('page'); const suit = (n, p) => Promise.resolve(p).then((v) => { etape(n); return v; }), [sol] = await Promise.all([suit('sol', (sols[R.lieu] ||= Sol.charge(R.lieu))), suit('moteur', (M.prete ||= M.pret())), suit('modeles', modeles(R))]); sols[R.lieu] = sol; if (n !== chargement) return;
  E = new Effets((x, z) => B.h(x, z)); { const q = CIELS[R.lieu].sable, m = Math.max(...q); E.sable = q.map((v) => mel(1, v / m, .62)); } B = new Bataille(M, sol, E, R, son); B.toit = toit; B.plans = grille(); M.lieu(sol, M.niveau < 3, B.mucus); B.eau = (x, z) => eau(B.sol, x, z); passe(B, M, hasard(17 + (R.graine || 0) % 89)); rochers = B.decor = seme(B); ciel = R.soir ? { ...CIELS[R.lieu], ...SOIR } : CIELS[R.lieu]; if (B.air && !B.s) ciel = { ...ciel, brume: ciel.brume * .7 };
  if (SECRET.banc) return; etape('lieu'); await M.verifie(); etape('programmes'); if (n !== chargement) return; photos(); etape('portraits'); taille(); tableau(); for (let i = 0; i < 6; i++) B.pas(1 / 30); B.t = 0; voile(0); der = performance.now(); if (!vu) { vu = 1; document.body.dataset.pret = 1; } ensuite(sol);
}
/** D1710 : le combat est à l'écran ; ce qui l'affine arrive ensuite : les films de feu (d'abord petits), puis les grandes images. */
let vu = 0, feu = 0; const FILMS = ['boum', 'poudre', 'noire', 'acide', 'jet', 'terre', 'flamme'];
async function ensuite(sol) { try { if (!feu) { feu = 1; await M.planches(FILMS, '_p'); } if (M.niveau < 3 && !M.leger) { await sol.grand(); if (feu < 2) { feu = 2; await M.planches(FILMS, ''); } } } catch (e) { console.warn('Replay 3D : images fines absentes', e); } document.body.dataset.plein = 1; }
function voile(v) { $('voile').classList.toggle('on', !!v); }
function taille() { const w = innerWidth, h = innerHeight, d = Math.min(devicePixelRatio || 1, Math.sqrt(2.9e6 / (w * h))); M.dimensionne(Math.round(w * d), Math.round(h * d)); }
function dessine() {
  if (sols[R.lieu]?.neuf && (cam.n !== coupe_ || window.__pas)) { M.affine(sols[R.lieu]); M.dim.cle = null; } coupe_ = cam.n; // les grandes images du sol prennent leur place sur une coupe
  B.oeil = cam.oeil; B.montre(rochers); E.range(cam.oeil, cam.vise); const s = B.s, domes = [], ta = CIELS[R.lieu].sable;
  if (s?.genre === 'colonie' && !(s.tombe && B.t - s.tombe > .9)) domes.push({ c: [s.x, s.y + VERRIERE.y * s.k, s.z, VERRIERE.r * s.k], verre: 2, tombe: s.tombe ? 1 : 1 - s.sante }); if (s?.dome) { const q = s.dome.tt ? Math.max(1e-3, B.t - s.dome.tt) : 0; if (q < 2.9) domes.push({ c: [s.x, s.y - .1, s.z, s.bouclier], forme: s.forme, force: Math.max(.05, s.dome.force), tombe: q, coups: s.coups, faille: s.faille }); }
  if (s?.genre === 'superviseur' && !s.tombe) domes.push({ c: [s.x, s.y + 1.86 * s.k, s.z, .200 * s.k], verre: 1 });
  if (B.tr) for (const [x, y, z] of B.tr.tours) domes.push({ c: [x, y + 1.86 * B.tr.k, z, .200 * B.tr.k], verre: 1 });
  M.rendu({ lac: B.sol.lac && [B.sol.lac.x, B.sol.lac.z, B.sol.lac.ca, B.sol.lac.sa], lacK: [s?.genre === 'barrage' ? 1 : 0, 0, 0, 0], crue: s?.breche && B.t - s.breche > .7 ? [B.t - s.breche - .7, B.sol.lac.y, B.sol.lac.bx, B.sol.lac.bz] : null, cam, temps: B.t, milieu: s ? [s.x * .35, s.y, 0] : B.tr ? [B.tr.ox, B.h(B.tr.ox, 0) + 2, 0] : [0, B.h(0, 0), 0], ciel, lum: { p: E.Lp, c: E.Lc }, domes, effets: E, brules: E.brules, crateres: B.crat.file, grain: Math.pow(B.ech, -.85), mucus: B.mucus && B.mucus.recul < 50 ? [B.mucus.x, B.mucus.z, 12, 1] : [0, 0, 0, 0], dalle: s && s.genre !== 'ruche' && s.genre !== 'barrage' && !s.sauvage ? [s.x, s.z, s.r * (s.genre === 'bastion' ? 1.10 : 1.08), 1] : [0, 0, 0, 0], terre: ta, flash: E.flash, image: IMAGE, fixe: B.tr || s?.genre === 'barrage' || window.__entier ? undefined : cam.n * 2 + (B.calme() ? 1 : 0), fondu: 1 - lisse(0, .7, B.t) });
}
function avance(dt) { B.pas(dt); }
let der = 0; const temps = [];
/** D1710 : la qualité de départ. Celle que la page demande (?niveau=), sinon celle que cet appareil a tenue la dernière fois, sinon d'après
    sa carte graphique et sa mémoire. Un petit appareil part tout de suite en léger, au lieu de tout charger puis de baisser cran par cran. */
const GARDE = 'fondation-replay-qualite';
function depart(c) {
  let n = Math.min(4, Math.max(0, Number(Q.get('niveau')) || 0)); try { const g = JSON.parse(localStorage.getItem(GARDE)); if (g && Date.now() - g.t < 6048e5) return Math.max(n, g.n); } catch { /* rien de gardé */ }
  let carte = ''; try { const g = document.createElement('canvas').getContext('webgl2'), x = g.getExtension('WEBGL_debug_renderer_info'); carte = String(g.getParameter(x ? x.UNMASKED_RENDERER_WEBGL : g.RENDERER)); g.getExtension('WEBGL_lose_context')?.loseContext(); } catch { /* carte inconnue */ }
  const mem = navigator.deviceMemory || 8, tel = navigator.maxTouchPoints > 1 && Math.min(screen.width, screen.height) < 700;
  if (/swiftshader|llvmpipe|basic render/i.test(carte)) n = 4; else if (mem <= 4 || (navigator.hardwareConcurrency || 8) <= 4 || /intel.*(hd|uhd) graphics|gma|mali-[gt]?[3-6]\d\b|adreno.*[3-5]\d\d/i.test(carte)) n = Math.max(n, 3); else if (tel || /iris|vega|radeon(\(tm\))? graphics|adreno|mali|powervr/i.test(carte)) n = Math.max(n, 2);
  return n;
}
const retiens = () => { try { localStorage.setItem(GARDE, JSON.stringify({ n: M.niveau, t: Date.now() })); } catch { /* navigation privée */ } };
/** D1482 : avant de baisser la qualité, huit images sans rien dessiner donnent la cadence de l'écran lui-même. Un
    navigateur bridé à 30 images par seconde ne gagnerait rien à une image plus pauvre : on ne baisse que si c'est le replay qui traîne. Deux sondes au début :
    une seule, prise pendant un à-coup, ferait croire à un écran lent. */
let sonde = null, coupe_ = -1, cadence = 0, lent = 0, sondes = 0;
function image(now) {
  requestAnimationFrame(image); if (!B || !B.plans) return; const brut = Math.min(.25, (now - der) / 1000); der = now; if (document.hidden) return;
  if (sonde) { sonde.push(brut * 1000); if (sonde.length < 8) return; const c = sonde.slice(3).sort((a, b) => a - b)[2]; cadence = sondes++ === 1 ? Math.min(cadence, c) : c; sonde = null; const m = lent; temps.length = 0; if (m > cadence * 1.25) { if (M.niveau < 4) { M.niveau++; taille(); retiens(); } else if (m > 62 && DU_JEU) repli('trop lent'); } return; }
  if (!window.__fixe) { temps.push(brut); if (temps.length >= 45) { const m = temps.slice().sort((a, b) => a - b)[22] * 1000; temps.length = 0; if (m > Math.max(26, sondes > 1 ? cadence * 1.25 : 0)) { lent = m; sonde = []; return; } } }
  if (window.__pas) return; let dt = pause ? 0 : Math.min(.05, brut) * vitesse; const m = B.moment; if (m && m.genre === 'chute' && B.t - m.t < 1.6) dt *= .38; else if (m && m.genre === 'dome' && B.t - m.t < 1.0) dt *= .55; if (dt) { const n = Math.ceil(dt / .034); for (let i = 0; i < n; i++) avance(dt / n); }
  camera(dt || 1e-3); dessine(); maj(); if (!fini && B.t > B.fin + (B.s?.tombe ? 4.2 : 2.6)) { fini = true; resultat(); }
}
function repli(pourquoi) { console.warn('Replay 3D abandonné : ' + pourquoi); if (DU_JEU) location.replace('replay.html' + location.search + location.hash.replace(/%22(ail|cral|beha)%22/g, '%22gru%22')); else { $('voile').classList.add('on'); $('voile').textContent = 'La 3D n’est pas disponible sur cet appareil.'; } }

$('bRe').onclick = () => lance(R);
$('bSkip').onclick = () => { saute = true; let g = 0; while (B.t < B.fin && g++ < 4000) B.pas(.04); saute = false; E.L.length = Math.min(E.L.length, 900); };
$('bSpd').onclick = (e) => { vitesse = vitesse === 1 ? 2 : vitesse === 2 ? 4 : 1; e.currentTarget.textContent = '×' + vitesse; };
addEventListener('keydown', (e) => { if (e.code === 'Space') { pause = !pause; e.preventDefault(); } });
addEventListener('resize', () => B && taille());
const cv = $('cv');
if (DU_JEU && !INTEGRE) { const x = document.createElement('button'); x.className = 'sm'; x.id = 'bX'; x.title = 'Fermer [Échap]'; x.textContent = '✕'; const f = () => parent.postMessage({ type: 'fermer-replay' }, location.origin); x.onclick = f; document.querySelector('.ctl').appendChild(x); addEventListener('keydown', (e) => { if (e.code === 'Escape') f(); }); }

(async () => {
  try {
    M = new Moteur(cv, depart(cv)); Atelier.leger = M.leger ? 1 : 0; let r;
    if (DU_JEU) { try { r = lireCombat(); } catch { $('voile').textContent = 'Ce combat ne peut pas être rejoué.'; return; } }
    else { const SC = await import('./cinema-scenes.js'), h0 = location.hash.slice(1), dit = h0.startsWith('essai=') ? h0.slice(6) : null; SCENES = { ...SC.SCENES, hasard: ['Au hasard', () => SC.essai(dit && !SCENES.vu && (SCENES.vu = 1) ? dit : SC.tirage((Math.random() * 1e6) | 0))] }; Object.defineProperty(SCENES, 'vu', { value: 0, writable: true, enumerable: false }); const q = dit ? 'hasard' : h0; scene = SCENES[q] ? q : 'couvee'; const grille = document.createElement('div'), choix = document.createElement('button'); choix.textContent = 'Scènes : ' + SCENES[scene][0]; choix.onclick = () => $('tabs').classList.toggle('ouvert'); $('tabs').append(choix, grille); addEventListener('pointerdown', (e) => { if (!$('tabs').contains(e.target)) $('tabs').classList.remove('ouvert'); }); const va = (k) => { scene = k; history.replaceState(null, '', location.pathname + location.search + '#' + k); [...grille.children].forEach((b) => b.classList.toggle('on', b.dataset.k === k)); choix.textContent = 'Scènes : ' + SCENES[k][0]; $('tabs').classList.remove('ouvert'); return lance(SCENES[k][1]()); }; for (const k in SCENES) { const b = document.createElement('button'); b.textContent = SCENES[k][0]; b.dataset.k = k; b.classList.toggle('on', k === scene); b.onclick = () => va(k).catch((e) => repli(e.message)); grille.appendChild(b); } r = SCENES[scene][1](); }
    await lance(r); requestAnimationFrame(image);
  } catch (e) { console.error(e); document.body.dataset.erreur = e.message; repli(e.message); }
})();
window.__cine = { PLANS, toit, degage, silhouette, banc: async (r) => { SECRET.banc = 1; await lance(r); SECRET.banc = 0; plan = null; return B; }, plan: () => ({ n: plan?.n, e: suivi?.e }), etat: () => ({ plan: plan?.n, q: plan?.q, u: suivi?.e?.u.type, oeil: cam.oeil.map((v) => +v.toFixed(2)), sol: +B.h(cam.oeil[0], cam.oeil[2]).toFixed(2), leve: +(cam.leve || 0).toFixed(2), vise: cam.vise.map((v) => +v.toFixed(2)) }), get B() { return B; }, get M() { return M; }, get E() { return E; }, cam, avance, camera, dessine, maj, lance, get SCENES() { return SCENES; }, saut(t, dt = 1 / 30) { saute = true; while (B.t < t) { avance(dt); if (B.t > t - 2) camera(dt); } saute = false; camera(dt); dessine(); maj(); } };
