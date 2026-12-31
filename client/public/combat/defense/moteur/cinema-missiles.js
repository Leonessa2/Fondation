// D1716 : les missiles des Raiders (D982, D1339). Le moteur du jeu les fait partir tous ensemble, avant le premier échange de tirs : chaque missile
// d'assaut a sa cible, et le jeu a déjà dit si une contre-mesure l'arrête, si elle le manque, ou si rien ne s'y oppose. Ici on ne fait que le montrer.
// Repère des modèles : le nez vers x, longueur 1. Matières en plus : 14 réacteur, 22 bandes de danger.
import { Atelier, T, cycle, hasard, ngone } from '../../cinema-atelier.js';
import { ACI, CAMP, CLA, DANGER, FER, FEU, verin } from '../../cinema-blindage.js';
import { norme } from './cinema-moteur.js';
import { point } from './cinema-bouclier.js';

/* ------------------------------------------------------------------ les modèles */
const corps = (m, P, n, mat, bouts = [1, 1]) => m.peau(P.map(([x, r]) => ngone(n, Math.max(r, .0015)).map(([y, z]) => [x, y, z])), mat, { vif: .6, bouts });
/** Le missile d'assaut : un corps lourd, l'ogive, quatre longues dérives. */
export function missile() {
  const m = new Atelier(); corps(m, [[-.42, .052], [.16, .056]], 18, ACI, [1, 0]); corps(m, [[.16, .056], [.26, .053], [.35, .043], [.43, .028], [.485, .010], [.5, .002]], 18, CLA, [0, 1]);
  corps(m, [[.135, .0585], [.165, .0585]], 18, CAMP); corps(m, [[-.10, .0575], [-.085, .0575]], 18, FER); corps(m, [[-.33, .0575], [-.30, .0575]], 18, DANGER);
  quatre(m, .058, [[-.41, -.02], [-.30, -.02], [-.36, .115], [-.43, .125], [-.45, .10]], .0055, FER); quatre(m, .056, [[-.22, -.01], [.06, -.01], [-.02, .042], [-.20, .052]], .0045, ACI);
  corps(m, [[-.42, .046], [-.455, .036], [-.485, .043]], 16, FER, [0, 0]); corps(m, [[-.475, .034], [-.470, .034]], 14, FEU); return { ...m.fini(), h: .2, long: 1 };
}
/** La contre-mesure : fine et claire, faite pour tourner court. */
export function contre() {
  const m = new Atelier(); corps(m, [[-.44, .034], [.20, .034]], 14, CLA, [1, 0]); corps(m, [[.20, .034], [.34, .027], [.44, .014], [.5, .002]], 14, FER, [0, 1]); corps(m, [[-.02, .036], [.02, .036]], 14, CAMP); corps(m, [[-.36, .036], [-.33, .036]], 14, FER);
  quatre(m, .034, [[-.43, -.01], [-.34, -.01], [-.40, .075], [-.45, .075]], .004, FER); quatre(m, .034, [[.12, -.01], [.18, -.01], [.14, .045], [.11, .045]], .0035, FER, .785); corps(m, [[-.455, .024], [-.450, .024]], 12, FEU); return { ...m.fini(), h: .12, long: 1 };
}
/** Quatre plans en croix autour du corps : P est dessiné dans le plan x, distance au corps. */
function quatre(m, r, P, e, mat, a0 = 0) { cycle(4, (i, a) => { const c = Math.cos(a + a0), s = Math.sin(a + a0), q = (x, d, k) => [x, (r + d) * c - k * s, (r + d) * s + k * c]; m.solide([...P.map(([x, d]) => q(x, d, -e)), ...P.map(([x, d]) => q(x, d, e))], [P.map((_, j) => j).reverse(), P.map((_, j) => j + P.length), ...P.map((_, j) => [j, (j + 1) % P.length, ((j + 1) % P.length) + P.length, j + P.length])], mat, 0); }); }
const INC = .96; // la pente des rampes : 55 degrés
/** La rampe d'un véhicule : sa tourelle, ses deux poutres de lancement, le bouclier contre la flamme. */
export function rampe() {
  const m = new Atelier(); m.dalle(ngone(8, .20, .3927), -.04, .05, ACI, { k: .9, b: .012 }); m.cyl([0, .05, 0], [0, .085, 0], .13, .12, 16, FER); T.forEach((s) => m.profil([[-.12, .06], [.10, .06], [.07, .24], [-.03, .26]], s * .055 - .014, s * .055 + .014, ACI, { b: .006 }));
  m.dans({ p: [0, .20, 0], i: INC }, () => { m.boite([-.02, 0, 0], [.30, .030, .045], FER, { b: .008 }); T.forEach((s) => { m.boite([-.02, .032, s * .115], [.36, .014, .016], ACI, { b: .004 }); [-.24, .02, .24].forEach((x) => m.boite([x, .010, s * .080], [.022, .016, .060], FER, { b: 0 })); m.boite([-.375, .070, s * .115], [.012, .050, .034], FER, { b: 0 }); }); m.boite([.27, 0, 0], [.010, .034, .050], DANGER, { b: 0 }); });
  verin(m, [.09, .07, 0], [.13, .30, 0], .016); m.dans({ p: [-.24, .14, 0], i: -.35 }, () => { m.boite([0, 0, 0], [.014, .15, .20], FER, { b: .006 }); m.boite([-.012, .13, 0], [.006, .018, .19], DANGER, { b: 0 }); }); return { ...m.fini(), h: .5 };
}
/** D1717 : la batterie de contre-mesures du Périmètre, debout sur le chemin de ronde. Mêmes mesures que la colonie ; 0 : le sol du chemin. */
export function batterie() {
  const m = new Atelier(); m.boite([0, .004, 0], [.044, .004, .050], FER, { b: .001 }); m.dalle(ngone(8, .038, .3927), .006, .058, ACI, { k: .92, b: .003 }); T.forEach((s) => { m.profil([[-.036, .006], [.034, .006], [.046, .056], [-.052, .056]], s * .034 - .004, s * .034 + .004, FER, { b: .002 }); verin(m, [-.040, .010, s * .020], [-.054, .056, s * .020], .0040, { n: 6 }); });
  m.dalle(ngone(8, .062, .3927), .056, .068, ACI, { k: .97, b: .003 }); m.dalle(ngone(8, .0575, .3927), .068, .0695, DANGER, { b: 0 }); m.dalle(ngone(8, .053, .3927), .0692, .072, FER, { b: 0 }); m.boite([.0605, .062, 0], [.0016, .0030, .016], FEU, { b: 0 }); m.boite([-.0605, .062, 0], [.0016, .0030, .016], FEU, { b: 0 }); m.boite([-.044, .030, 0], [.007, .016, .012], CLA, { b: .002 }); return { ...m.fini(), h: .08 };
}
/** Ce qui tourne : la fourche et son plateau, d'aplomb. */
export function fourche() { const m = new Atelier(); m.cyl([0, .070, 0], [0, .079, 0], .044, .042, 20, FER); T.forEach((s) => { m.profil([[-.034, .076], [.034, .076], [.017, .134], [-.017, .134]], s * .0475 - .0045, s * .0475 + .0045, ACI, { b: .003 }); m.cyl([0, PIV, s * .0400], [0, PIV, s * .0560], .0125, .0125, 12, CLA); verin(m, [-.026, .080, s * .030], [-.020, .112, s * .030], .0040, { n: 6 }); }); return { ...m.fini(), h: .14 }; }
/** Son coffre : neuf tubes, tirant vers x, autour de son axe ; le petit radar de veille sur le dos. */
export function coffre() {
  const m = new Atelier(); m.boite([0, 0, 0], [.050, .036, .038], CLA, { b: .004 }); T.forEach((s) => { m.boite([-.004, 0, s * .0385], [.034, .024, .0014], CAMP, { b: 0 }); m.boite([-.012, s * .0368, 0], [.028, .0016, .028], FER, { b: 0 }); }); m.boite([.0500, 0, 0], [.0014, .0335, .0355], FER, { b: 0 }); m.boite([-.052, 0, 0], [.004, .028, .030], FER, { b: .001 }); T.forEach((s) => m.boite([.052, s * .0345, 0], [.0010, .0014, .034], DANGER, { b: 0 }));
  TUBES.forEach(([a, b]) => { m.cyl([.048, a, b], [.0555, a, b], .0098, .0098, 10, ACI, { bi: 0 }); m.cyl([.055, a, b], [.0560, a, b], .0074, .0074, 10, 6, { bi: 0 }); });
  m.boite([-.020, .042, 0], [.012, .005, .012], ACI, { b: .001 }); m.boite([-.012, .058, 0], [.0030, .013, .022], FER, { b: .001 }); m.boite([-.0085, .058, 0], [.0006, .0105, .0190], CLA, { b: 0 }); m.boite([-.020, .073, 0], [.0022, .0022, .0022], FEU, { b: 0 }); return { ...m.fini(), h: .1 };
}
const PIV = .124, TUBES = [[0, 0], [1, -1], [-1, 1], [1, 1], [-1, -1], [0, 1], [0, -1], [1, 0], [-1, 0]].map(([a, b]) => [a * .0215, b * .0230]);
/** D1718 : l'embase d'une batterie posée sur un ouvrage de l'État dont le dessus n'est pas plat. */
export function socle() { const m = new Atelier(); m.dalle(ngone(8, .070, .3927), -.095, -.012, FER, { k: .97, b: .003 }); m.dalle(ngone(8, .074, .3927), -.012, .003, ACI, { b: .002 }); cycle(4, (i, a) => m.dans({ a: -a }, () => m.boite([.0665, -.045, 0], [.0030, .022, .018], i % 2 ? CLA : ACI, { b: .001 }))); return { ...m.fini(), h: .1 }; }
/** Où elles se dressent, ouvrage par ouvrage : [angle en degrés (180 : face à l'assaut), distance, hauteur], dans les mesures de l'ouvrage ; k : leur taille,
 *  la colonie valant 1 ; s : sur un socle. Colonie : sur le mur, entre les pylônes du bouclier et les tourelles. D1718 : Bastion, sur ses courtines ;
 *  Superviseur, derrière le parapet ; Métropole, sur les contreforts du rempart ; Capitale, au pied du deuxième gradin ;
 *  Barrage, aux deux bouts de la crête, loin du pan qui saute, tournées vers l'aval (f). Les autres ouvrages n'en ont pas. */
const pans = (L, r, y) => L.map((a) => [a, r, y]), ORDRE = [0, 1, 0], POSTES = {
  colonie: { k: 1, L: pans([153, 207, 99, 261, 54, 306], 1.318, .1565) },
  fort: { k: 1.42, L: pans([144, 216, 0], .755, .296) },
  superviseur: { k: 1.55, L: pans([210, 150, 270, 90, 330, 30], .925, .085) },
  metropole: { k: 1.36, s: 1, L: pans([172.5, 142.5, 232.5, 82.5, 262.5, 352.5], 1.378, .264) },
  capitale: { k: 1.46, s: 1, L: pans([157.5, 202.5, 112.5, 247.5, 67.5, 292.5], 1.408, .215) },
  barrage: { k: 1.3, f: 1, L: [[268.85, 1.0002, .45], [91.25, .9202, .45]] },
};
const poste = (R) => (R.base ? POSTES[R.structure || 'colonie'] : null);
/** Les tourelles que ces batteries laissent en place. */
export const degagees = (R, can) => { const P = pare(R) && poste(R); return P && can ? can.filter((c) => !P.L.some(([a, r]) => Math.hypot(c[0] - Math.cos((a * Math.PI) / 180) * r, c[2] - Math.sin((a * Math.PI) / 180) * r) < .2)) : can; };
/** Où la rampe se pose, dans le repère de chaque véhicule : [x, y, z, échelle] ; en l'air, les missiles pendent sous la voilure. */
const POSES = { char: [-.80, .60, 0, 1], fox: [-.62, .70, 0, .92], ravageur: [-1.02, .90, 0, 1.05] }, SOUS = { faucon: [-.10, -.13, .50, .62], frelon: [.05, -.27, .30, .62], valkyrie: [.55, -.40, .34, .55] };

/* ------------------------------------------------------------------ la salve */
const lisse = (a, b, x) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };
const plus = (a, b, k = 1) => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k], moins = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]], long = (a) => Math.hypot(a[0], a[1], a[2]);
const pt = (M, p) => [0, 1, 2].map((i) => M[i * 4] * p[0] + M[i * 4 + 1] * p[1] + M[i * 4 + 2] * p[2] + M[i * 4 + 3]), dirige = (M, d) => norme([0, 1, 2].map((i) => M[i * 4] * d[0] + M[i * 4 + 1] * d[1] + M[i * 4 + 2] * d[2]));
const fois = (A, B) => { const R = new Array(12); for (let i = 0; i < 3; i++) for (let j = 0; j < 4; j++) R[i * 4 + j] = A[i * 4] * B[j] + A[i * 4 + 1] * B[4 + j] + A[i * 4 + 2] * B[8 + j] + (j === 3 ? A[i * 4 + 3] : 0); return R; };
/** Un corps de longueur k, le nez vers d, tourné de r sur lui-même. */
const vise = (p, d, k, r = 0) => { let z = norme([-d[2] || 1e-6, 0, d[0]]), y = [z[1] * d[2] - z[2] * d[1], z[2] * d[0] - z[0] * d[2], z[0] * d[1] - z[1] * d[0]]; if (y[1] < 0) { y = y.map((v) => -v); z = z.map((v) => -v); } const c = Math.cos(r), s = Math.sin(r), Y = y.map((v, i) => v * c + z[i] * s), Z = z.map((v, i) => v * c - y[i] * s); return [d[0] * k, Y[0] * k, Z[0] * k, p[0], d[1] * k, Y[1] * k, Z[1] * k, p[1], d[2] * k, Y[2] * k, Z[2] * k, p[2]]; };
const courbe = (P, s) => { const u = 1 - s, a = u * u * u, b = 3 * u * u * s, c = 3 * u * s * s, d = s * s * s; return [0, 1, 2].map((i) => P[0][i] * a + P[1][i] * b + P[2][i] * c + P[3][i] * d); };
const pente = (P, s) => { const u = 1 - s; return norme([0, 1, 2].map((i) => u * u * (P[1][i] - P[0][i]) + 2 * u * s * (P[2][i] - P[1][i]) + s * s * (P[3][i] - P[2][i]) + 1e-6)); };
const elan = (q, o) => q ** (o.ciel ? 1 : 1.55), RENC = (o) => (o.ciel ? .78 : .70), MONTE = 1.95; // il part lentement et arrive vite (venu de loin, il est déjà lancé) ; à quel moment du vol on se croise ; ce que met la contre-mesure
/** Les tirs de missiles d'un combat, s'il y en a : le moteur du jeu leur donne toute la première salve. */
export const missiles = (R) => { const S = R.salves[0] || []; return S.length && S.every((x) => x.missile) ? S : null; };
const tireur = (R, f) => { const i = R.unites.findIndex((u) => u.type === 'bat'); return i >= 0 && (missiles(R) || []).some((x) => f(x) === i); };
/** La colonie a-t-elle son Lance-missiles ? Le jeu le dit, ou ses missiles le prouvent. */
export const arme = (R) => !!R.base && !R.structure && (R.lance === true || tireur(R, (x) => x.de));
/** D1717 : son Périmètre a-t-il ses contre-mesures ? De même ; D1718 : et les ouvrages armés de l'État. */
export const pare = (R) => !!poste(R) && (R.contremesures === true || tireur(R, (x) => x.contre));
/** Les modèles qu'il leur faut. */
export const batteries = (R) => (pare(R) ? ['batterie', 'fourche', 'coffre', ...(poste(R).s ? ['socle'] : [])] : []);

/** D1717 : les batteries du Périmètre : repliées en temps calme, elles se dressent et se tournent vers les missiles à l'alerte. */
export class Parades {
  constructor(B) { const s = B.s, P = poste(B.R), k = s.k; this.B = B; this.k = k * P.k; this.socle = P.s; const aval = B.coin(-1, 0, 0); this.L = P.L.map(([d, r, y]) => { const a = (d * Math.PI) / 180, p = B.coin(Math.cos(a) * r * k, y * k, Math.sin(a) * r * k); return { p, dehors: P.f ? Math.atan2(aval[2] - s.z, aval[0] - s.x) : Math.atan2(p[2] - s.z, p[0] - s.x), vers: null, t0: 1e9 }; }); }
  /** L'alerte : la batterie i se tournera vers le point c, et sera prête à l'instant t. */
  alerte(i, c, t) { const b = this.L[i]; if (t < b.t0) { b.t0 = t; const a = Math.atan2(c[2] - b.p[2], c[0] - b.p[0]) - b.dehors; b.vers = Math.atan2(Math.sin(a), Math.cos(a)); } }
  pose(i) { const b = this.L[i], u = b.vers === null ? 0 : lisse(b.t0 - 1.7, b.t0 - .35, this.B.t), a = b.dehors + (b.vers || 0) * u, e = .10 + .92 * u, k = this.k, h = [Math.cos(a), 0, Math.sin(a)]; return { h, d: [h[0] * Math.cos(e), Math.sin(e), h[2] * Math.cos(e)], axe: [b.p[0], b.p[1] + PIV * k, b.p[2]] }; }
  /** Le tube j de la batterie i : où, vers où. */
  tube(i, j) { const { d, axe } = this.pose(i), M = vise(axe, d, this.k), [a, b] = TUBES[j % TUBES.length]; return { p: pt(M, [.012, a, b]), d }; }
  montre(m, u) { const s = this.B.s, k = this.k; if (s.tombe && this.B.t - s.tombe > 1.2) return; this.L.forEach((b, i) => { const { h, d, axe } = this.pose(i); const pied = vise(b.p, [Math.cos(b.dehors), 0, Math.sin(b.dehors)], k); m.ajoute('batterie', 'pa', pied, [0, 0, 0, 0], [0, 0, 0, 0]).u = u; if (this.socle) m.ajoute('socle', 'ps', pied, [0, 0, 0, 0], [0, 0, 0, 0]).u = u; m.ajoute('fourche', 'pf', vise(b.p, h, k), [0, 0, 0, 0], [0, 0, 0, 0]).u = u; m.ajoute('coffre', 'pc', vise(axe, d, k), [0, 0, 0, 0], [0, 0, 0, 0]).u = u; }); }
}

export class Salve {
  /** L'horaire d'abord : il ne dépend que des données du combat. */
  constructor(B, S) {
    const { R } = B, r = (this.r = hasard(401 + (R.graine || 7))), max = B.m.niveau > 2 ? 14 : 24; this.B = B; this.seule = !R.unites.some((u) => u.camp === 'A'); // une vague sans assaut : les missiles viennent de loin
    if (S.length > max) S = Array.from({ length: max }, (_, i) => S[Math.floor((i * S.length) / max)]); // au-delà, un missile à l'écran en vaut plusieurs
    const pare = S.some((x) => x.contre >= 0), deux = new Set(S.map((x) => camp_(R, x))).size > 1; this.pare = pare; this.t0 = B.trainEn ? 2.0 : this.seule ? 2.9 : 5.0; const rang = { A: 0, D: 0 }, nb = { A: 0, D: 0 }; for (const x of S) nb[camp_(R, x)]++;
    this.L = S.map((x) => { const c = camp_(R, x), i = rang[c]++, tard = c === 'D' && deux && pare, pas = Math.min(.17, 1.35 / Math.max(1, nb[c] - 1)), D = (this.seule ? 6.0 : pare ? 5.4 : 3.4) - (tard ? 1.7 : 0), tl = this.t0 + (this.seule ? -1.2 : .55) + (tard ? 1.9 : 0) + i * pas + r() * .05, o = { x, camp: c, i, tl, D, ciel: x.de < 0 ? 1 : 0, ti: tl + D, etat: 0, rl: r() * 6.28, s: r(), tete: 'missile' }; if (x.contre >= 0) { const tm = tl + D * RENC(o); o.tm = tm; o.cm = { tl: tm - MONTE - r() * .12, tm, camp: c === 'A' ? 'D' : 'A', rate: x.touche, etat: 0, rl: r() * 6.28, tete: 'contre' }; } return o; });
    const T_ = this.L.filter((o) => o.x.touche).map((o) => o.ti), C = this.L.filter((o) => o.cm).map((o) => o.tm); this.a = T_.length ? Math.min(...T_) - .04 : 0; this.b = T_.length ? Math.max(...T_) + .22 : 1; this.fin = Math.max(...T_, ...C.map((t) => t + .6)) + 1.15; this.touches = T_; this.croise = C;
  }
  /** Ce que la salve a déjà fait des santés : 0 avant le premier impact, 1 après le dernier. */
  part(t) { return this.touches.length ? lisse(this.a, this.b, t) : t >= this.fin ? 1 : 0; }
  /** Qui tire quoi, une fois les troupes en place. */
  place() {
    const { B } = this, s = B.s, mo = s && B.m.modeles[s.m], n = new Map(), donne = (o, de) => { const u = de >= 0 ? B.unites[de] : null, c = `${de}|${o.tete}`, j = n.get(c) || 0; n.set(c, j + 1); if (u) { const L = u.membres; o.e = L[j % L.length]; o.j = Math.floor(j / L.length); o.pret = o.j < 2; o.k = o.e.k * (o.tete === 'contre' ? .74 : .92) * (o.e.air ? SOUS[u.g.m]?.[3] || .6 : 1); (this.porteurs ||= new Set()).add(o.e); } else if (s && de === s.i && o.tete === 'contre' && B.parades) { const plein = (b) => (n.get('b' + b) || 0) >= TUBES.length; o.b = ORDRE[j % 3]; if (plein(o.b)) o.b = B.parades.L.findIndex((_, b) => !plein(b)); if (o.b < 0) o.b = 0; /* la batterie vide passe la main */ const q = n.get('b' + o.b) || 0; n.set('b' + o.b, q + 1); o.j = q; o.pret = q < TUBES.length; o.k = .074 * B.parades.k; } else if (s && de === s.i && o.tete === 'missile' && mo?.rampes) { const P = mo.rampes.missile; o.q = P[j % P.length]; o.pret = j < P.length; o.k = .118 * s.k; } else if (s && (de === s.i || o.tete === 'contre')) { const a = 2.6 + (j % 5) * .28, x = s.x + Math.cos(a) * s.r * .42, z = s.z + Math.sin(a) * s.r * .42; let y = B.toit ? B.toit(x, z) : -99; if (y < s.y) y = s.y + s.h * .5; o.sur = [x, y + .25, z]; o.k = o.tete === 'contre' ? .42 : .60; } /* un ouvrage sans Lance-missiles : du toit */ else if (o.tete === 'contre') { o.sur = [this.seule ? 0 : 3, B.h(3, 0) + .3, 0]; o.k = .42; } else { o.ciel = 1; o.k = .62; } };
    for (const o of this.L) { donne(o, o.x.de); if (o.cm) donne(o.cm, o.x.contre); }
    for (const o of this.L) if (o.cm?.b !== undefined) B.parades.alerte(o.cm.b, o.e ? [o.e.x, 0, o.e.z] : [s.x - 40, 0, s.z], o.cm.tl);
  }
  /** Le missile sur sa rampe : sa matrice. */
  attache(o) {
    const { B } = this, s = B.s; if (o.sur) return vise(o.sur, norme([-.35, .94, 0]), o.k); if (o.b !== undefined) { const { p, d } = B.parades.tube(o.b, o.j); return vise(p, d, o.k); } if (o.q) { const c = Math.cos(s.a), i = Math.sin(s.a), [p, d] = o.q, w = B.coin(p[0] * s.k, p[1] * s.k, p[2] * s.k); return vise(w, norme([d[0] * c + d[2] * i, d[1], d[2] * c - d[0] * i]), o.k); }
    const e = o.e, g = e.u.g.m, M = e.M || B.corps(e), z = o.j % 2 ? -1 : 1; if (e.air) { const [x, y, w, k] = SOUS[g] || SOUS.faucon, l = o.tete === 'contre' ? 1.35 : 1; return fois(M, [k, 0, 0, x, 0, k, 0, y, 0, 0, k, w * z * l]); }
    const [x, y, , k] = POSES[g] || POSES.char, c = Math.cos(INC), i = Math.sin(INC), q = o.tete === 'contre' ? .74 : .92, h = o.tete === 'contre' ? .085 : .105, w = (o.tete === 'contre' ? .23 : .115) * z; return fois(M, [q * c, -q * i, 0, x + (-h * i + .04 * c) * k, q * i, q * c, 0, y + (.20 + h * c + .04 * i) * k, 0, 0, q, w * k]);
  }
  /** Où il va : la coque du bouclier, un toit, une unité que l'on suit. */
  cible(o) {
    const { B, r } = this, s = B.s, V = B.unites[o.x.vers]; if (V && !(V.g.fixe && s && s.genre !== 'ruche')) { const L = B.vivants(V), m = L.length ? L[(r() * L.length) | 0] : V.membres[0]; o.m = m; return this.but(m); }
    if (!s) return [0, B.h(0, 0), 0]; const de = o.P0 || [s.x - 20, 0, s.z], a = Math.atan2(de[2] - s.z, de[0] - s.x) + (r() - .5) * 1.5 + (Math.sin(Math.atan2(de[2] - s.z, de[0] - s.x)) < .3 ? -.25 : 0), force = B.R.bouclier; if (s.dome && !s.dome.tt && force && (force[1] > .001 || this.L.indexOf(o) < this.L.length * .7)) { const la = .42 + r() * .62, q = point([Math.cos(la) * Math.cos(a), Math.sin(la), Math.cos(la) * Math.sin(a)], s.forme); o.n = [Math.cos(la) * Math.cos(a), Math.sin(la), Math.cos(la) * Math.sin(a)]; return [s.x + q[0] * s.bouclier, s.y + q[1] * s.bouclier, s.z + q[2] * s.bouclier]; }
    let b = null, h = -99; for (let i = 0; i < 7; i++) { const d = s.r * (.20 + r() * .55), x = s.x + Math.cos(a) * d, z = s.z + Math.sin(a) * d, y = B.toit ? B.toit(x, z) : -99; if (y > h) { h = y; b = [x, y, z]; } } if (!b || h < s.y) b = [s.x + Math.cos(a) * s.r * .5, s.y + s.h * .5, s.z + Math.sin(a) * s.r * .5]; o.toit = 1; return b; // sur un toit, le plus haut des essais
  }
  but(m) { const B = this.B; return [m.x, m.air ? m.y : m.fixe ? m.y + m.k * .5 : B.h(m.x, m.z) + m.u.g.y, m.z]; }
  allume(o) {
    const { B, r } = this, E = B.e; o.etat = 1; if (o.ciel) { o.P0 = [-1, 0, 0]; const c = this.cible(o); o.P0 = [c[0] - 30 - r() * 5, c[1] + 25 + r() * 5, c[2] - 4.5 + r() * 7]; const d = norme(moins(c, o.P0)); o.P = [o.P0, plus(o.P0, d, 12), plus(c, d, -9), c]; o.lat = norme([-d[2], 0, d[0]]); return; }
    const M = this.attache(o), p = pt(M, [0, 0, 0]), d = norme([M[0], M[4], M[8]]), cul = pt(M, [-.5, 0, 0]); o.P0 = p; let c, L; if (o.tete === 'missile') { c = this.cible(o); L = long(moins(c, p)); const h = norme([c[0] - p[0], 0, c[2] - p[2]]), vol = o.e?.air; o.P = [p, plus(p, d, Math.min(8, L * .42)), plus(plus(c, h, -L * .16), [0, 1, 0], L * (o.m?.air ? .10 : vol ? .26 : .40)), c]; o.lat = norme([-h[2], 0, h[0]]); }
    else o.P = [p, plus(p, d, 3.0), null, null]; const kk = o.k; // la flamme du départ
    E.lueur(cul, kk * 1.5, [9, 5.2, 2.2], .22); E.lumiere(cul, 2.4 + kk * 3, [15, 8, 3], .42); E.etincelles(cul, 10, 1.8, [10, 5, 1.6], .010); for (let i = 0; i < 7; i++) { const a = r() * 6.283, v = .5 + r() * .9; E.a({ k: 2, co: 1, p: plus(cul, [Math.cos(a) * kk * .15, 0, Math.sin(a) * kk * .15]), v: [-d[0] * v + Math.cos(a) * v * .8, .10 + r() * .25, -d[2] * v + Math.sin(a) * v * .8], f: 1.9, s0: kk * .28, s1: kk * (1.1 + r() * .9), c: [1, .97, .93], al: .38, vie: 1.4 + r() * 1.3, vr: (r() - .5) * .5 }); } B.son('tir');
  }
  ou(o, t) { return elan(Math.min(1, Math.max(0, (t - o.tl) / o.D)), o); }
  pas(dt) {
    const { B } = this, t = B.t, E = B.e, tr = B.tr ? B.tr.v * dt : 0;
    for (const o of this.L) {
      if (o.etat === 0 && t >= o.tl) this.allume(o); if (tr) for (const q of [o, o.cm]) if (q?.P) q.P.forEach((p) => p && (p[0] += tr));
      if (o.etat === 1) {
        if (o.m) { if (o.m.mort && o.D - (t - o.tl) > .5) { const L = B.vivants(o.m.u); if (L.length) o.m = L[0]; } if (!o.m.mort) { const c = this.but(o.m), f = 1 - Math.exp(-dt * 6), d = moins(c, o.P[3]); o.P[3] = plus(o.P[3], d, f); o.P[2] = plus(o.P[2], d, f); } } // il suit celui qu'il vise
        const s = this.ou(o, t); let p = courbe(o.P, s), d = pente(o.P, s); if (o.sec !== undefined) { const q = t - o.sec, w = .22 * Math.sin(q * 15) * Math.exp(-q * 4.5); p = plus(p, o.lat, w); d = norme(plus(d, o.lat, w * 1.6)); } this.traine(o, p, d, dt); o.p = p; o.d = d;
        if (o.cm && o.cm.etat === 2 && !o.x.touche) { o.etat = 3; this.eclate(o); } else if (t >= o.ti) { o.etat = 3; if (o.x.touche) this.frappe(o); else E.explose(o.P[3], .5, { sol: 0, noir: 0 }); }
      }
      const c = o.cm; if (!c) continue; if (c.etat === 0 && t >= c.tl) this.allume(c);
      if (c.etat === 1) { // le point de rencontre se calcule : là où sera le missile
        const M = o.etat < 1 ? null : courbe(o.P, elan(RENC(o), o)), dm = pente(o.P, elan(RENC(o), o)); if (!c.fixe) { c.fixe = 1; const w = norme(moins(M, c.P[0])), n = norme([dm[1] * w[2] - dm[2] * w[1], dm[2] * w[0] - dm[0] * w[2], dm[0] * w[1] - dm[1] * w[0]]); c.loin = plus([0, 0, 0], c.rate ? n : w, c.rate ? .34 + o.k * .5 : 0); } const but = plus(M, c.loin), L = long(moins(but, c.P[0])); c.P[2] = plus(but, norme(plus(moins(but, c.P[0]), dm, -L * .25)), -L * .30); c.P[3] = but;
        const q = (t - c.tl) / (c.tm - c.tl); let p, d; if (q <= 1) { const s = Math.max(0, q) ** 1.35; p = courbe(c.P, s); d = pente(c.P, s); } else { d = pente(c.P, 1); p = plus(but, d, (q - 1) * L * 1.5); } c.p = p; c.d = d; this.traine(c, p, d, dt);
        if (!c.rate && q >= 1) c.etat = 2; else if (c.rate && q >= 1 && o.sec === undefined) o.sec = t; if (c.rate && q > 1.12) { c.etat = 3; E.explose(p, .26, { sol: 0, noir: 0, eclats: .6 }); B.son('explosion'); } }
    }
  }
  /** La flamme et la fumée : des bouffées posées à intervalles réguliers le long de sa course, sans trou même quand l'image traîne. */
  traine(o, p, d, dt) {
    const { B, r } = this, E = B.e, k = o.k, cul = plus(p, d, -k * .48), fin = o.tete === 'contre', q = fin ? [1.6, 4.2, 9] : [10, 5.4, 2]; E.trait(plus(cul, d, -k * (fin ? .55 : .70) * (.85 + r() * .3)), d.map((v) => v * k * (fin ? .55 : .70)), k * (fin ? .055 : .085), q, 1, 1); E.lueur(cul, k * (fin ? .34 : .50), q.map((v) => v * .5), .03); if (r() < dt * 7) E.lumiere(cul, 2.6, q.map((v) => v * .7), .16);
    const de = o.der || cul, l = long(moins(cul, de)), pas = Math.max(.085, k * .30) * (B.m.niveau > 2 ? 1.6 : 1) * (this.L.length > 12 ? 1.5 : 1) * (B.tr ? 2.2 : 1), n = Math.floor(((o.res_ || 0) + l) / pas); for (let i = 1; i <= n; i++) { const u = Math.min(1, (i * pas - (o.res_ || 0)) / (l || 1)), x = plus(de, moins(cul, de), u), m = k * (fin ? .7 : 1); E.a({ k: 2, co: 1, p: plus(x, [(r() - .5) * .03, (r() - .5) * .03, (r() - .5) * .03]), v: [(r() - .5) * .07, .03 + r() * .05, (r() - .5) * .07], vent: .05, f: .4, s0: m * .16 + .015, s1: m * (.62 + r() * .30) + .05, c: fin ? [.97, .99, 1] : [1, .97, .93], al: fin ? .34 : .44, vie: 2.3 + r() * 1.1, vr: (r() - .5) * .3 }); } o.res_ = (o.res_ || 0) + l - n * pas; o.der = cul;
  }
  /** Arrêté en l'air : l'éclair, la boule de feu, et des morceaux qui retombent en fumant. */
  eclate(o) { const { B, r } = this, E = B.e, p = o.p, ec = B.e.ech || 1; E.explose(p, .62, { sol: 0, noir: 1, eclats: 1.5 }); E.lueur(p, 1.15 * ec, [7, 5.6, 3.6], .10); E.a({ k: 3, p: [...p], ax: o.d, s0: .15, s1: 2.0 * ec, c: [1.4, 1.2, .9], al: .5, vie: .40 }); E.flash = Math.max(E.flash, .10); for (let i = 0; i < 7; i++) { const a = r() * 6.283, v = .8 + r() * 1.7; E.debris.push({ p: [...p], v: [o.d[0] * 1.6 + Math.cos(a) * v, o.d[1] + r() * 1.6, o.d[2] * 1.6 + Math.sin(a) * v], a: r() * 6, w: (r() - .5) * 13, s: .030 + r() * .035, t: 0, vie: 4, m: (r() * 3) | 0, traine: true }); } B.son('explosion'); }
  /** Il a passé : le bouclier s'illumine, le toit s'ouvre, ou l'engin encaisse. */
  frappe(o) {
    const { B } = this, E = B.e, s = B.s, p = o.P[3]; if (o.n && s.dome && !s.dome.tt) { B.touche({ b: { n: o.n, part: .12 }, p, camp: o.camp, c: [13, 8, 4], f: 1.6, vrai: 1 }); const w = plus(p, o.n, .10); E.explose(w, .72, { sol: 0, noir: 0 }); E.a({ k: 3, p: [...w], ax: o.n, s0: .3, s1: 3.6, c: [.9, 2.4, 4.4], al: .55, vie: .55 }); E.lumiere(plus(p, o.n, .5), 9, [8, 14, 22], .5); }
    else if (o.m && !o.toit) { const m = o.m, sol = !m.air && !m.fixe; B.touche({ b: { m }, p, camp: o.camp, f: 1.5, vrai: 1 }); E.explose(p, 1.0, { sol: sol ? 1 : 0 }); }
    else { const y = o.n ? [p[0] * .4 + s.x * .6, s.y + s.h * .35, p[2] * .4 + s.z * .6] : p; E.explose(y, 1.15, { sol: 0 }); E.fumee(y, .5, 3, 1, 1.1, 5, .5); B.son('explosion'); }
    E.secousse = Math.min(1, E.secousse + .22);
  }
  /** Ce que la caméra vient voir : le milieu c et l'étendue r des points donnés. */
  milieu(L) { if (!L.length) return null; const c = L.reduce((a, p) => plus(a, p, 1 / L.length), [0, 0, 0]); return { c, r: Math.max(0, ...L.map((p) => long(moins(p, c)))) }; }
  /** D'où part la salve (tête « missile ») ou la riposte (« contre ») : les engins qui tirent, ou le Lance-missiles et le côté où il tire. */
  depart(tete) { const L = this.L.map((o) => (tete === 'contre' ? o.cm : o)).filter((o) => o && !o.ciel), A = L.filter((o) => o.camp === 'A').length, camp = tete === 'missile' && A ? 'A' : tete === 'contre' && A < L.length ? 'D' : L[0]?.camp, Q = L.filter((o) => o.camp === camp), bat = Q.filter((o) => o.q || o.sur || o.b === 0); if (bat.length && Q.filter((o) => o.q || o.sur || o.b !== undefined).length * 2 >= Q.length) { const M = [...bat, ...(tete === 'contre' ? this.L.filter((o) => o.q) : [])].map((o) => this.attache(o)), m = this.milieu(M.map((w) => pt(w, [0, 0, 0]))); return { ...m, bat: 1, mur: bat.some((o) => o.b === 0), sur: bat.some((o) => o.sur), camp, d: norme([M[0][0], 0, M[0][8]]) }; }
    let E = [...new Set(Q.filter((o) => o.e && !o.e.mort).map((o) => o.e))]; if (!E.length) return null; { const S = E.filter((e) => !e.air); if (S.length) E = S; let b = E; const pres = (a) => E.filter((e) => Math.hypot(e.x - a.x, e.z - a.z) < 2.6); b = pres(E[0]); for (const e of E) { const L = pres(e); if (L.length > b.length) b = L; } E = b; } /* le groupe le plus serré, au sol d'abord */ const m = this.milieu(E.map((e) => this.but(e))); return { ...m, camp, k: Math.max(...E.map((e) => e.k)), air: E.every((e) => e.air) }; }
  /** Où l'on se croise en l'air, et d'où ils viennent. */
  rencontre() { const L = this.L.filter((o) => o.cm && o.P?.[3]); if (!L.length) return null; const m = this.milieu(L.map((o) => courbe(o.P, elan(RENC(o), o)))), h = L.reduce((a, o) => plus(a, norme(moins(o.P[3], o.P0))), [0, 0, 0]); return { ...m, h: norme([h[0], 0, h[2]]) }; }
  /** Où tombent ceux qui passent. */
  chute() { const L = this.L.filter((o) => o.x.touche && o.P?.[3] && o.etat < 3), A = L.filter((o) => o.camp === 'A'), Q = A.length * 2 >= L.length ? A : L.filter((o) => o.camp === 'D'); if (!Q.length) return null; return { ...this.milieu(Q.map((o) => o.P[3])), e: Q[0].m, camp: Q[0].camp }; }
  /** Les plans de la salve, écrits d'après son horaire. */
  vues() {
    const t = this.t0, P = [], met = (n, a, b) => { if (b - a > .8) P.push({ n, t: a, d: b - a, seul: 1, cle: 'ms-' + n }); }, F = this.fin - .15, C = this.croise, X = this.touches, c0 = Math.min(...this.L.filter((o) => o.cm).map((o) => o.cm.tl)); const un = this.seule ? 'ciel' : 'depart';
    if (!C.length) { const a = Math.max(t + 1.7, Math.min(...X) - 1.25); met(un, t, a); met('impact', a, F); return P; }
    const a = Math.max(t + 1.5, c0 - .30), b = Math.max(a + 1.4, Math.min(...C) - .55), c = X.length ? Math.max(b + 1.2, Math.min(Math.max(...C) + .40, Math.min(...X) + .05)) : F; met(un, t, a); met('parade', a, b); met('rencontre', b, c); if (X.length) met('impact', c, F); return P;
  }
  montre(m, couleurs) {
    const { B } = this, t = B.t, tombe = B.s?.tombe; for (const o of this.L) for (const q of [o, o.cm]) { if (!q || q.etat > 1 || q.ciel && q.etat < 1) continue; let M; if (q.etat < 1) { if (!q.pret || q.e?.mort || ((q.q || q.b !== undefined) && tombe)) continue; M = this.attache(q); } else { if (!q.p) continue; M = vise(q.p, q.d, q.k, q.rl + (t - q.tl) * (q.tete === 'contre' ? 5 : 1.6)); } const l = m.ajoute(q.tete, 'ms' + q.camp + q.tete, M, [0, 0, 0, 0], [0, 0, 0, 0]); l.u = couleurs(q.camp); }
    for (const e of this.porteurs || []) { const P = POSES[e.u.g.m]; if (!P || e.mort || e.cache || !e.M) continue; const [x, y, z, k] = P; m.ajoute('rampe', 'rampe' + e.u.camp, fois(e.M, [k, 0, 0, x, 0, k, 0, y, 0, 0, k, z]), [0, 0, 0, 0], [0, 0, 0, 0]).u = couleurs(e.u.camp); }
  }
}
const camp_ = (R, x) => R.unites[x.de]?.camp || (R.unites[x.vers]?.camp === 'A' ? 'D' : 'A');
