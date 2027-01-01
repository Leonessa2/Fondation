// Le lieu : le pays, la colonie, les rochers, l'herbe. Ce qui est creusé se peint dans fouille.js.
import { Sol, norme } from '../moteur/cinema-moteur.js';
import { Effets } from '../moteur/cinema-effets.js';
import { mat } from '../moteur/cinema-bataille.js';
import { Atelier, hasard } from '../../cinema-atelier.js';
import * as VEH from '../../cinema-vehicules.js';
import * as VIL from '../../cinema-villes.js';
import * as NAT from '../../cinema-nature.js';
import { colonie, lame } from '../moteur/cinema-colonie.js';
import { Crateres } from '../moteur/cinema-terrain.js';
import { ANNEAU, BASE, DZ, HAUT, MUR, NB, P as PAS, RAYON, ROCS, ROUTE, VALIDE, caseDe, cel, loin, mil, rang, voisine } from './terrain.js';
import { PAYS, Plaine, Relief } from './pays.js';
import { Fouille, creuse } from './fouille.js';
import * as PIECES_ from './pieces.js'; import * as ROBX3D from './robx3d.js'; import { marine } from '../../cinema-marine.js';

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
const NIV = { herbes: [1, .8, .55, .35, .2] };

export class Lieu {
  constructor(canvas, niveau) { this.M = new Plaine(canvas, niveau); this.M.pays = [PAYS.x, PAYS.z, 1 / PAYS.L, 1 / PAYS.H]; this.decor = []; this.T = null; this.P = null; Atelier.leger = this.M.leger ? 1 : 0; this.crat = new Crateres(); }
  async charge(dit) {
    const M = this.M; M.demande('herbe'); M.demande('vif'); for (const g of [0, 1, 2]) M.demande(`machine|2|${g}`); for (const g of [0, 1]) M.demande('machine|0|' + g); M.demande('bouclier'); M.demande('verre');
    const [sol] = await Promise.all([Sol.charge('teide-ete'), M.pret(), M.planches(['boum', 'poudre', 'noire', 'acide', 'jet', 'terre', 'flamme'], '_p')]); this.sol = sol; dit?.(.35);
    const souffle = () => new Promise((r) => setTimeout(r));
    await Promise.all([M.charge('inf', 'machine', 1, { uRigide: 1, uSale: .45, uEch: .5, uAncre: 0, uJoint: 0 }, marine), ...['gru', 'cra', 'beh', 'ail', 'beha'].map((n) => M.charge(n, 'vif', 1, { uDens: n === 'beh' || n === 'beha' ? 1.5 : 1.25 }))]); dit?.(.55);
    for (let i = 0; i < 3; i++) { M.modele('rocher' + i, VIL.rocher([3, 8, 21][i]), 'machine', 0, { uSale: .4 }); await souffle(); }
    for (let i = 0; i < 2; i++) { M.modele('touffe' + i, NAT.touffe(i * 5 + 3), 'vif', 5, { uSouffle: .22, uFondu: .02, uDens: 1, uLueur: [2.6, .62, .34] }); M.modele('buisson' + i, NAT.buisson(i * 5 + 3), 'vif', 5, { uSouffle: .05, uFondu: .02, uDens: 1 }); await souffle(); } dit?.(.65);
    M.modele('eclat', VEH.eclat(), 'machine', 2, { uSale: .5 });
    for (const n of ['tourelle', 'char', 'fox', 'ravageur', 'faucon', 'frelon']) { M.modele(n, VEH[n](), 'machine', 2, { uSale: n === 'tourelle' ? .5 : n === 'faucon' || n === 'frelon' ? .12 : 1, ...({ char: { uNum: [-.40, .462, .125, 0], uNumT: [-.27, -.155, .17, 1.0] }, fox: { uNum: [.17, .72, .13, 0] }, ravageur: { uNumT: [.65, 0, .24, 1.0] } })[n] }); await souffle(); }
    const PIECES = { ...PIECES_, ...ROBX3D }, RX = Object.keys(ROBX3D); for (const n in PIECES) { M.modele(n, PIECES[n](), 'machine', 2, { uSale: RX.includes(n) ? .45 : ['socle', 'depot', 'balise', 'pylone', 'bunker', 'toit', 'butte', 'tas'].includes(n) ? .75 : n === 'bain' || n === 'flaque' ? 0 : .22, ...(![...RX, 'socle', 'depot', 'balise', 'pylone', 'bunker', 'toit', 'butte', 'tas'].includes(n) ? { uFondu: .004 } : {}) }); await souffle(); } dit?.(.75);
    this.col = colonie(); M.modele('colonie', this.col, 'machine', 4, { uVille: 2, uSale: .10, uFen: [.024, .034], uEch: .5, uDens: .98, uFondu: .035 }); for (let i = 0; i < 5; i++) M.modele('lame' + i, lame(i), 'machine', 2, { uSale: .10, uEch: .5 }); await souffle(); dit?.(.85);
    const R = (this.relief = new Relief(sol)); this.sol = { h: (x, z) => R.h(x, z), gue: () => 0, lac: null }; await souffle(); this.y0 = R.h(BASE.x, BASE.z) + HAUT; M.lieu(sol, R); this.grand = sol; this.f = new Fouille(M); this.seme(); dit?.(.95);
    this.e = new Effets((x, z) => this.h(x, z)); this.e.sable = [1, .87, .75]; this.e.ech = 1; this.e.gue = () => 0; await M.verifie();
  }
  h(x, z) { return this.relief.h(x, z) + this.crat.h(x, z) + this.creux(x, z); }
  /** Le relief ajouté en un point : le même profil que l'image. */
  creux(x, z) { return this.T ? creuse(this.T, this.P, x, z) : 0; }
  /** T : le terrain. P : l'avancement de chaque tuile, de 0 à 1. L : les tuiles qui viennent de changer, ou rien pour tout refaire. */
  repeint(T, P, L) { this.T = T; this.P = P; this.f.range(T, P); if (!L) for (const l of this.parc.values()) for (const d of l) this.assied(d); else for (const c of L) for (const d of this.parc.get(c) || []) this.assied(d); this.frais = 1; }
  /** Ce qui pousse là où l'on creuse disparaît ; le reste se pose à la bonne hauteur. */
  assied(d) { const T = this.T; if (!T || d.c < 0) return; if (this.sites?.some(([x, z]) => Math.hypot(d.M[3] - x, d.M[11] - z) < 2.05)) { d.mort = 1; return; } const q = T.d[d.c], X = d.M[3], Z = d.M[11]; let m = T.b[d.c] === 4 || T.b[d.c] === 2 ? (this.creux(X, Z) < -.03 ? 1 : 0) : 0; if (q && (this.P[d.c] > .1 || q.fr)) { const [x, z] = mil(d.c), l = loin(q.m, X - x, Z - z); m = q.o === 'depot' || (q.m ? l < ROUTE + MUR + .14 : Math.hypot(X - x, Z - z) < 1.3) || (q.e && Math.hypot(X - x - q.e[0], Z - z - q.e[1]) < .62) ? 1 : 0; } d.mort = m; d.M[7] = d.y + this.creux(X, Z); }

  /* ---------------------------------------------------------------- ce qui pousse et ce qui traîne */
  /** Chaque tuile a son décor, toujours le même ; on ne range que celui des tuiles proches du regard. */
  seme() {
    this.parc = new Map(); this.roc = new Set(ROCS); const r = hasard(91), s = BASE, L = (this.pied = []); this.vu = '';
    for (let i = 0; i < 200; i++) { const a = r() * 6.283, q = s.r * (1.0 + .10 * r() ** 2), x = s.x + Math.cos(a) * q, z = s.z + Math.sin(a) * q; r() < .4 ? this.met(L, r, 'touffe' + (r() < .5 ? 0 : 1), x, z, .05 + r() * .09, HERBE) : this.met(L, r, 'rocher' + ((r() * 3) | 0), x, z, .02 + .07 * r() ** 3); }
    for (const c of ROCS) this.parcelle(c);
  }
  /** Hors des tuiles, rien ne reste en travers des routes que l'ennemi va prendre. */
  degage(L) { this.routes = new Map(); for (const R of L) for (let i = 0; i < R.n; i += 3) if (R.W[i]) { const c = cel(R.X[i], R.Z[i]); if (c < 0) continue; const Q = this.routes.get(c); if (Q) Q.push([R.X[i], R.Z[i]]); else this.routes.set(c, [[R.X[i], R.Z[i]]]); } /* et plus loin encore, d'où ils viennent */ for (const R of L) if (R.W[0]) { const c_ = Math.cos(R.A[0]), n = Math.sin(R.A[0]); for (let l = 1; l < 60; l += 1.2) { const x = R.X[0] - c_ * l, z = R.Z[0] - n * l, c = cel(x, z); if (c < 0) continue; const Q = this.routes.get(c); if (Q) Q.push([x, z]); else this.routes.set(c, [[x, z]]); } } for (const l of this.parc.values()) for (const d of l) this.gene(d); }
  gene(d) { d.gene = 0; if (!this.routes?.size || d.c < 0) return; const k = Math.hypot(d.M[0], d.M[4], d.M[8]); if (k < .10) return; for (let i = -1; i < 6; i++) { const c = i < 0 ? d.c : voisine(d.c, i), Q = c >= 0 && this.routes.get(c); if (Q) for (const p of Q) if (Math.hypot(p[0] - d.M[3], p[1] - d.M[11]) < 1.5 + k) { d.gene = 1; return; } } }
  met(L, r, n, x, z, k, o = {}) { const y = this.relief.h(x, z) - k * (o.enf ?? .10), d = { n, M: mat(x, y, z, r() * 6.283, k, (r() - .5) * (o.pen ?? .5), (r() - .5) * (o.pen ?? .5)), y, c: cel(x, z), u: o.u, g: n[0] !== 'r' ? 2 : k > .5 ? 0 : 1 }; L.push(d); this.assied(d); this.gene(d); return d; }
  parcelle(c) {
    let L = this.parc.get(c); if (L) return L; L = []; this.parc.set(c, L); const r = hasard(c * 31 + 7), [x0, z0] = mil(c), F = NIV.herbes[this.M.niveau] ?? 1, h = (x, z) => this.relief.h(x, z), hors = (x, z) => Math.hypot(x - BASE.x, z - BASE.z) < 9.2, R = (l) => { const a = r() * 6.283, q = l * Math.sqrt(r()); return [x0 + Math.cos(a) * q, z0 + Math.sin(a) * q]; };
    if (ANNEAU[c] < 3) return L; if (this.roc.has(c)) { const n = () => 'rocher' + ((r() * 3) | 0); this.met(L, r, n(), x0 + (r() - .5) * .5, z0 + (r() - .5) * .5, 1.35 + r() * .35, { enf: .28, pen: .3 }); for (let q = 0; q < 4; q++) { const a = q * 1.57 + r() * .9, l = 1.05 + r() * .45; this.met(L, r, n(), x0 + Math.cos(a) * l, z0 + Math.sin(a) * l, .55 + r() * .5, { enf: .25, pen: .4 }); } for (let q = 0; q < 16; q++) { const a = r() * 6.283, l = 1.3 + r() * .7; this.met(L, r, n(), x0 + Math.cos(a) * l, z0 + Math.sin(a) * l, .05 + r() ** 2 * .24, { enf: .15 }); } return L; }
    for (let i = 0; i < 2; i++) { const [x, z] = R(PAS * .55); if (!hors(x, z)) this.met(L, r, 'rocher' + ((r() * 3) | 0), x, z, .025 + r() ** 3 * .11); }
    // des prés et des terres nues : l'herbe vient par grandes plages
    const pre = .5 + .5 * Math.sin(x0 * .11 + 1.3 * Math.sin(z0 * .07)) * Math.cos(z0 * .09 + 1.1 * Math.sin(x0 * .05)), plat = (x, z) => Math.abs(h(x + .3, z) - h(x - .3, z)) + Math.abs(h(x, z + .3) - h(x, z - .3)) < .34;
    for (let i = 0; i < 4; i++) { if (r() > F * (.10 + .75 * pre)) continue; const [cx, cz] = R(PAS * .55), m = 4 + r() ** 2 * 34, e = .3 + r() ** 2 * 1.9; for (let j = 0; j < m; j++) { const a = r() * 6.283, l = e * Math.sqrt(r()), x = cx + Math.cos(a) * l, z = cz + Math.sin(a) * l; if (hors(x, z) || !plat(x, z)) continue; this.met(L, r, 'touffe' + (r() < .5 ? 0 : 1), x, z, (.05 + r() * r() * .20) * (1.15 - .5 * l / e), HERBE); } }
    if (r() < .10 + .10 * pre) { const [x, z] = R(PAS * .45); if (!hors(x, z) && plat(x, z)) this.met(L, r, 'buisson' + (r() < .5 ? 0 : 1), x, z, .16 + r() * .26, BUIS); } return L;
  }
  /** Range le décor utile : tout de près, les pierres un peu plus loin, et de très loin les seuls rochers qui barrent la route. */
  suit(x, z, d) {
    this.f.suit(x, z, d); const R = Math.min(this.M.leger ? 26 : 40, 9 + d * .95), g = d < 46 ? 2 : d < 80 ? 1 : 0, p = 3, cle = Math.round(x / p) + ',' + Math.round(z / p) + ',' + g + ',' + Math.round(R / 5) + ',' + Math.round(Math.log2(d) * 2); if (cle === this.vu && !this.frais) return; this.vu = cle; this.frais = 0;
    const D = (this.decor = [...(d < 90 ? this.pied : [])]), pres = new Set(); if (g) { if (this.parc.size > 5000) for (const c of this.parc.keys()) if (!this.roc.has(c)) this.parc.delete(c); const c0 = cel(x, z), n = Math.ceil(R / DZ); if (c0 >= 0) { const [q, s] = rang(c0); for (let b = -n; b <= n; b++) for (let a = -n; a <= n; a++) { const c = caseDe(q + a, s + b); if (c < 0) continue; const [X, Z] = mil(c); if (Math.hypot(X - x, Z - z) > R) continue; pres.add(c); for (const o of this.parcelle(c)) if (o.g <= g) D.push(o); } } }
    const loin_ = d * 2.6 + 40; for (const c of ROCS) { if (pres.has(c)) continue; const [X, Z] = mil(c); if (Math.hypot(X - x, Z - z) > loin_) continue; for (const o of this.parc.get(c)) if (!o.g) D.push(o); }
  }
}
const HERBE = { u: { uPeint: [1.05, 1.0, .72] }, enf: 0, pen: 0 }, BUIS = { u: { uPeint: [.95, .95, .74] }, enf: 0, pen: .1 };
