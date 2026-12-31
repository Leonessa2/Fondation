// La jauge d'un axe joue la vraie attaque, à part, sans l'image : elle dit dans quel état la colonie en sortirait. Rien n'y est estimé.
import { NB, Terrain } from './terrain.js'; import { Bataille } from './sim.js'; import { ATTAQUES, annonce, monte } from './attaques.js';
/** Ce qui reste à la colonie, de 1 (bouclier intact) à 0 (5 % de dégâts) ; à une demie, le bouclier vient de tomber. */
export const reste = (B) => Math.max(0, B.degats - B.usure > .02 ? .5 - (B.degats - B.usure) / 10 : .5 + .5 * (B.bou0 > 0 ? B.bou / B.bou0 : 1));
/** L'axe d'une entrée, qui ne change pas quand on allonge sa tranchée : la porte où elle mène. */
export const axe = (e) => (e.type === 'ciel' ? 'c' + e.cote : e.axe);
export const terrain = (o) => { const T = new Terrain(); T.d = Array(NB).fill(null); for (const [c, q] of o.d) T.d[c] = q; for (const [c, m] of o.m) T.m[c] = m; T.neuf(); return T; };
/** Seulement les tuiles creusées : le terrain compte onze mille cases, presque toutes vides. */
export const plat = (T) => { const d = [], m = []; for (let c = 0; c < NB; c++) { const q = T.d[c]; if (q) d.push([c, { m: q.m, o: q.o, e: q.e, f: q.f, p: q.p, g: q.g, h: q.h, nf: q.nf, np: q.np, ng: q.ng, nh: q.nh }]); if (T.m[c] > .01) m.push([c, +T.m[c].toFixed(2)]); } return { d, m }; };
/** Toutes les parties à jouer pour une défense : chaque entrée possible de chaque groupe, les autres groupes venant d'où on le suppose. */
function* travail({ n, T, D, su, hyp }) {
  const t = terrain(T), a = ATTAQUES[n], { N } = annonce(a, t, D, su && { ...su, T: terrain(su.T) }), base = N.map((g, i) => { if (g.su) return g.vrai; const k = hyp ? g.L.findIndex((e, k) => axe(e) === hyp[i] && g.P[k] > .05) : -1; return k >= 0 ? k : g.P.indexOf(Math.max(...g.P)); }), fait = new Map(), R = {};
  const L = [base]; N.forEach((g, i) => g.P.forEach((p, k) => { if (p >= .1 && k !== base[i]) { const c = [...base]; c[i] = k; L.push(c); } }));
  for (const c of L) { const B = new Bataille(t, D, monte(a, N, c)); let i = 0; while (!B.fin) { B.pas(.05); B.ev.length = 0; if (!(++i % 60)) yield null; } const v = reste(B); N.forEach((g, i) => { if (c === base || c[i] !== base[i]) { const k = i + axe(g.L[c[i]]); R[k] = Math.min(R[k] ?? 1, v); } }); yield R; }
}
if (typeof document === 'undefined' && typeof self !== 'undefined' && self.postMessage) {
  const file = {}; let actif = 0; const tourne = () => { const c = file.fixe ? 'fixe' : file.vu ? 'vu' : null; if (!c) { actif = 0; return; } const w = file[c], t = performance.now(); let r; do { r = w.g.next(); if (r.value) postMessage({ canal: c, id: w.id, R: r.value }); } while (!r.done && performance.now() - t < 12); if (r.done) { postMessage({ canal: c, id: w.id, fini: 1 }); if (file[c] === w) delete file[c]; } setTimeout(tourne); };
  onmessage = ({ data }) => { if (!data.q) delete file[data.canal]; else { file[data.canal] = { id: data.id, g: travail(data.q) }; if (!actif) { actif = 1; tourne(); } } };
}
/** Côté écran : on demande, la réponse arrive entrée par entrée. Deux canaux : la défense telle qu'elle est, et celle que l'on montre du doigt. Sans ouvrier, le calcul se glisse entre deux images. */
export class Juge {
  constructor(recoit) { this.recoit = recoit; this.id = { fixe: 0, vu: 0 }; this.main = {}; try { this.w = new Worker(new URL('./jauge.js', import.meta.url), { type: 'module' }); this.w.onmessage = ({ data }) => this.arrive(data); this.w.onerror = () => { this.w = null; for (const c in this.der) this.demande(c, this.der[c]); }; } catch { this.w = null; } this.der = {}; }
  arrive(d) { if (d.id === this.id[d.canal]) this.recoit(d.canal, d.R || null, d.fini); }
  demande(canal, q) { const id = ++this.id[canal]; this.der[canal] = q; if (this.w) this.w.postMessage({ canal, id, q }); else if (q) this.main[canal] = { id, g: travail(q) }; else delete this.main[canal]; }
  pas(ms = 5) { if (this.w) return; const t = performance.now(); for (const c of ['fixe', 'vu']) { const w = this.main[c]; while (w && performance.now() - t < ms) { const r = w.g.next(); if (r.value) this.arrive({ canal: c, id: w.id, R: r.value }); if (r.done) { this.arrive({ canal: c, id: w.id, fini: 1 }); if (this.main[c] === w) delete this.main[c]; break; } } } }
}
