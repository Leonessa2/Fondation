// Les mines de l'Excavation, dehors, une par ligne, de plus en plus loin (D2089). Tant qu'un terrier y dort, on ne voit que lui ; vidé, un puits prend sa place : la benne remonte du sous-sol, verse la roche, et un Robx la rentre, bac après bac. Le jeu dit tout : où elles sont, ce qui est vidé, ce qui tourne.
import { mat } from './leger.js';
import { BASE, mil } from './terrain.js'; import { puits as puitsPlat, terrier as terrierPlat } from './planche.js'; import { CROCS, GUEULE, LEVRE } from './terrier.js';
const LIEUX = new Map();
/** La case d'une mine, tournée vers la colonie. */
const site = (c) => { let s = LIEUX.get(c); if (!s) { const [x, z] = mil(c), t = Math.atan2(z - BASE.z, x - BASE.x), dx = Math.cos(t), dz = Math.sin(t); LIEUX.set(c, (s = { c, x, z, t, a: -Math.atan2(-dz, -dx), c_: -dx, s_: dz })); } return s; };
/** Un point du puits, x vers la colonie. */
const la = (s, x, z) => [s.x + s.c_ * x + s.s_ * z, s.z - s.s_ * x + s.c_ * z];
const PUITS_X = -.72, TAS_X = .62, TOUR = 9.5, CHUTE = 2.6, ROCHE = { roche_brute: [.235, .262, .315] }, VEINE = { roche_brute: [.05, .34, .44] };
const lis = (a, b, v) => { const t = Math.max(0, Math.min(1, (v - a) / (b - a))); return t * t * (3 - 2 * t); };
export class Puits {
  constructor(V, Ro, h, J) { Object.assign(this, { V, Ro, h, J, L: [], N: [], t: 0, vus: new Map() }); this.por = []; V.puitsMontre = (m, nu) => this.montre(m, nu); V.puitsPlan = (g) => this.plan(g); }
  /** P : les puits ouverts, dans l'ordre des lignes : [la roche, le puits tourne, ce qui attend dehors de 0 à 1]. M : les mines : { c, videe }. */
  range(P = [], M = []) {
    const avant = new Map(this.L.map((p) => [p.s.c, p])); this.L = []; this.N = [];
    M.forEach((m, i) => { const s = site(m.c), y = this.h(s.x, s.z), v = this.vus.get(m.c), o = avant.get(m.c); if (!v) this.vus.set(m.c, { videe: !!m.videe, t: -99, ou: 0 }); else if (v.videe !== !!m.videe) { v.videe = !!m.videe; v.t = m.videe ? this.t : -99; }
      if (m.videe) { const [r, va, stock] = P[i] || ['roche_brute', 0, 0]; this.L.push({ s, r, va, stock, tas: o?.tas ?? stock, u: o?.u ?? (i * .37) % 1, y }); } if (!m.videe || this.t - this.vus.get(m.c).t < CHUTE) this.N.push({ s, i, y, e: this.vus.get(m.c) }); });
    const R = this.V.robots; while (this.por.length < Math.min(6, this.L.length * 2)) { const q = this.Ro.neuf(R.length); q.por = 1; q.pret = this.por.length * 2.4 + 1; this.por.push(q); R.push(q); }
  }
  /** Ce qui occupe chaque mine : rien ne pousse dessus. */
  get lieux() { return [...this.vus.keys()].map((c) => { const s = site(c); return [s.x, s.z]; }); }
  pas(dt) {
    this.t += dt; const E = this.V.e, r = this.V.r, S = this.V.sim;
    for (const n of this.N) { const o = n.e, ici = S && S.A.terrier === n.s.c && !S.fin && !(this.V.reste > 0) ? 1 : 0; o.ou += (ici - o.ou) * (1 - Math.exp(-dt * (ici ? 5 : 1.6))); if (ici && o.ou > .1 && o.ou < .9) { E.secousse = Math.max(E.secousse || 0, .35); if (r() < dt * 30) { const a = r() * 6.283; E.poussiere([n.s.x + Math.cos(a) * 1.3, n.y + .2, n.s.z + Math.sin(a) * 1.3], .3, .9); } }
      const w = this.t - o.t; if (w < CHUTE && r() < dt * 34) { const a = r() * 6.283, l = .4 + r() * 1.3; E.poussiere([n.s.x + Math.cos(a) * l, n.y + .15, n.s.z + Math.sin(a) * l], .34, 1.1); } }
    if (this.N.some((n) => n.e.videe && this.t - n.e.t >= CHUTE)) this.N = this.N.filter((n) => !n.e.videe || this.t - n.e.t < CHUTE);
    if (this.J.mode !== 'prepare') return; const va = this.L.filter((p) => p.va);
    for (const p of this.L) {
      p.tas += (p.stock - p.tas) * Math.min(1, dt * .25); if (!p.va && p.u < .01) continue; const u0 = p.u; p.u = (p.u + dt / TOUR) % 1; if (!p.va && p.u < u0) p.u = 0;
      if (u0 < .44 && p.u >= .44) { const y = this.h(p.s.x, p.s.z); for (let i = 0; i < 6; i++) { const A = la(p.s, PUITS_X + .34, (r() - .5) * .4), B = la(p.s, TAS_X + (r() - .5) * .5, (r() - .5) * .7), a = [A[0], y + .62, A[1]], b = [B[0], y + .18 + .3 * p.tas, B[1]], d = .46 + r() * .22; this.Ro.blocs.push({ p: a, q: b, v: [(b[0] - a[0]) / d, (b[1] - a[1]) / d + 7 * d / 2, (b[2] - a[2]) / d], t: 0, d, k: .045 + r() * .03, a: r() * 6, c: -1, m: (r() * 3) | 0 }); } p.tas = Math.min(1, p.tas + .05); E.poussiere([la(p.s, TAS_X, 0)[0], y + .35, la(p.s, TAS_X, 0)[1]], .4, .8); }
    }
    /* les porteurs : chacun son puits, puis le suivant */ if (va.length) this.por.forEach((q, i) => { if (!q.dedans || q.route.length || q.sort || this.t < q.pret) return; const p = va[(i + (q.fois = (q.fois || 0) + 1) * this.por.length) % va.length], [x, z] = la(p.s, 1.42, (i % 2 ? .22 : -.22)), [X, Z] = la(p.s, TAS_X, 0); q.pret = this.t + 7 + r() * 9; this.Ro.chercheRoche(q, p.s.c, [x, z], [X, Z], () => { p.tas = Math.max(0, p.tas - .05); }); });
  }
  montre(m, nu = 0) {
    const met = (n, M, U, cle = '') => { m.ajoute(n, 'z' + n + cle, M, [0, 0, 0, 0], [0, 0, 0, 0]).u = U; }, cl = this.V.dehaut || 0, ce = (1.15 + cl * .75) * (1 + nu * .8);
    for (const n of this.N) { const { s, e } = n, w = this.t - e.t, f = e.videe ? lis(.2, CHUTE, w) : 0, y = n.y - f * .95, k = 1.02, tr = e.ou > .05 && e.ou < .9 ? Math.sin(this.t * 40) * .012 : 0, U = { uTeint: [ce, ce * .96, ce * .92], uLueur: [3.2 + 2.6 * e.ou, .75, .32] };
      met('terrier', mat(s.x + tr, y, s.z, s.a, k), U); const re = Math.sin(this.t * 1.1 + n.i * 2) * .035, tg = -.20 + re * (1 - e.ou) + e.ou * 1.05 + f * .5; for (let i = 0; i < CROCS; i++) { const a = s.a + i * 6.28319 / CROCS + .2, R = GUEULE * 1.10 * k; met('croc', mat(s.x - Math.cos(a) * R + tr, y + LEVRE * .93 * k, s.z + Math.sin(a) * R, a, k * (i % 2 ? .80 : 1.02), tg + .07 * Math.sin(i * 2.3)), U); } }
    for (const p of this.L) {
      const { s } = p, e = this.vus.get(s.c), ne = lis(CHUTE * .6, CHUTE * 1.5, this.t - e.t), y = this.h(s.x, s.z) + .01 - (1 - ne) * 2.1, ro = ROCHE[p.r] || ROCHE.roche_brute, ve = VEINE[p.r] || VEINE.roche_brute, k = p.tas > .01 ? .34 + .50 * Math.sqrt(p.tas) : 0, [X, Z] = la(s, TAS_X, 0), [x, z] = la(s, PUITS_X, 0); if (ne <= 0) continue;
      met('puits', mat(s.x, y, s.z, s.a, 1), { uPeint: [.205, .215, .222], uCamp: [.050, .215, .50], uLueur: p.va ? [2.5 + nu, 1.8 + nu * .7, .6] : [.10, .10, .10] }, p.va ? '1' : '0');
      if (k) { met('roche', mat(X, y + .07 * k, Z, s.a + 1.57, k), { uPeint: ro, uCamp: ve, uLueur: [-1, 0, 0] }); met('veines', mat(X, y + .07 * k, Z, s.a + 1.57, k), { uPeint: ro, uCamp: ve, uLueur: [-1, 0, 0] }); }
      const u = p.u, haut = lis(.06, .36, u) - lis(.54, .86, u), Y = y - .62 + haut * .98, tg = -(lis(.38, .45, u) - lis(.49, .54, u)) * .85; met('benne', mat(x, Y, z, s.a, 1, tg), { uPeint: [.19, .20, .22], uCamp: [.42, .25, .03], uLueur: [1.8, 1.2, .3] }); if (u > .02 && u < .44) met('roche', mat(x, Y + .13, z, s.a, .27), { uPeint: ro, uCamp: ve, uLueur: [-1, 0, 0] });
    }
  }
  /** Le même, vu de haut et sans 3D. */
  plan(g) {
    for (const p of this.L) { const ne = lis(CHUTE * .6, CHUTE * 1.3, this.t - this.vus.get(p.s.c).t); if (ne <= 0) continue; g.save(); g.translate(p.s.x, p.s.z); g.rotate(-p.s.a); g.globalAlpha = ne; puitsPlat(g, p.va, lis(.06, .36, p.u) - lis(.54, .86, p.u), p.tas); g.restore(); }
    for (const n of this.N) { const f = n.e.videe ? lis(.2, CHUTE, this.t - n.e.t) : 0; g.save(); g.translate(n.s.x, n.s.z); g.rotate(n.i * 1.3); g.scale(1 - f * .5, 1 - f * .5); g.globalAlpha = 1 - f; terrierPlat(g, n.e.ou, this.t + n.i); g.restore(); } g.globalAlpha = 1;
  }
}
