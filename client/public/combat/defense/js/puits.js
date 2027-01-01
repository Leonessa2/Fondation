// Les puits de l'Excavation, autour de la colonie : un par ligne ouverte. La benne remonte du sous-sol, verse la roche dehors, et un Robx la rentre, bac après bac. Le jeu dit combien il y en a, lesquels tournent et ce qui attend dehors.
import { mat } from '../moteur/cinema-bataille.js';
import { ANNEAU, BASE, NB, PORTES, VALIDE, mil } from './terrain.js';
/** Les douze tuiles pleines autour de la route, entre les six rampes. On les ouvre en s'éloignant les unes des autres, la première près de la porte. */
export const SITES = (() => { const R = new Set(PORTES.map((p) => p.c)), L = []; for (let c = 0; c < NB; c++) if (VALIDE[c] && ANNEAU[c] === 3 && !R.has(c)) { const [x, z] = mil(c), t = Math.atan2(z - BASE.z, x - BASE.x); L.push({ c, x, z, t, o: (t - 2.5 + 12.566) % 6.28319 }); } L.sort((a, b) => a.o - b.o); return [0, 6, 3, 9, 1, 7, 4, 10, 2, 8, 5, 11].map((i) => { const s = L[i], dx = Math.cos(s.t), dz = Math.sin(s.t); return { ...s, a: -Math.atan2(-dz, -dx), c_: -dx, s_: dz }; }); })();
/** Un point du puits, x vers la colonie. */
const la = (s, x, z) => [s.x + s.c_ * x + s.s_ * z, s.z - s.s_ * x + s.c_ * z];
const PUITS_X = -.72, TAS_X = .62, TOUR = 9.5, ROCHE = { roche_brute: [.235, .262, .315] }, VEINE = { roche_brute: [.05, .34, .44] };
const lis = (a, b, v) => { const t = Math.max(0, Math.min(1, (v - a) / (b - a))); return t * t * (3 - 2 * t); };
export class Puits {
  constructor(V, Ro, h, J) { Object.assign(this, { V, Ro, h, J, L: [], t: 0 }); this.por = []; V.puitsMontre = (m, nu) => this.montre(m, nu); V.puitsPlan = (g) => this.plan(g); }
  /** L : [la roche, le puits tourne, ce qui attend dehors de 0 à 1]. */
  range(L = []) {
    this.L = L.slice(0, SITES.length).map(([r, va, stock], i) => { const s = SITES[i], o = this.L[i]; return { s, r, va, stock, tas: o?.tas ?? stock, u: o?.u ?? (i * .37) % 1, y: this.h(s.x, s.z) }; });
    const R = this.V.robots; while (this.por.length < Math.min(6, this.L.length)) { const q = this.Ro.neuf(R.length); q.por = 1; q.pret = this.por.length * 2.4 + 1; this.por.push(q); R.push(q); }
  }
  pas(dt) {
    this.t += dt; if (this.J.mode !== 'prepare') return; const E = this.V.e, r = this.V.r, va = this.L.filter((p) => p.va);
    for (const p of this.L) {
      p.tas += (p.stock - p.tas) * Math.min(1, dt * .25); if (!p.va && p.u < .01) continue; const u0 = p.u; p.u = (p.u + dt / TOUR) % 1; if (!p.va && p.u < u0) p.u = 0;
      if (u0 < .44 && p.u >= .44) { const y = this.h(p.s.x, p.s.z); for (let i = 0; i < 6; i++) { const A = la(p.s, PUITS_X + .34, (r() - .5) * .4), B = la(p.s, TAS_X + (r() - .5) * .5, (r() - .5) * .7), a = [A[0], y + .62, A[1]], b = [B[0], y + .18 + .3 * p.tas, B[1]], d = .46 + r() * .22; this.Ro.blocs.push({ p: a, q: b, v: [(b[0] - a[0]) / d, (b[1] - a[1]) / d + 7 * d / 2, (b[2] - a[2]) / d], t: 0, d, k: .045 + r() * .03, a: r() * 6, c: -1, m: (r() * 3) | 0 }); } p.tas = Math.min(1, p.tas + .05); E.poussiere([...la(p.s, TAS_X, 0).slice(0, 1), y + .35, la(p.s, TAS_X, 0)[1]], .4, .8); }
    }
    /* les porteurs : chacun son puits, puis le suivant */ if (va.length) this.por.forEach((q, i) => { if (!q.dedans || q.route.length || q.sort || this.t < q.pret) return; const p = va[(i + (q.fois = (q.fois || 0) + 1) * this.por.length) % va.length], [x, z] = la(p.s, 1.42, (i % 2 ? .22 : -.22)), [X, Z] = la(p.s, TAS_X, 0); q.pret = this.t + 7 + r() * 9; this.Ro.chercheRoche(q, p.s.c, [x, z], [X, Z], () => { p.tas = Math.max(0, p.tas - .05); }); });
  }
  montre(m, nu = 0) {
    const met = (n, M, U, cle = '') => { m.ajoute(n, 'z' + n + cle, M, [0, 0, 0, 0], [0, 0, 0, 0]).u = U; };
    for (const p of this.L) {
      const { s } = p, y = this.h(s.x, s.z) + .01, ro = ROCHE[p.r] || ROCHE.roche_brute, ve = VEINE[p.r] || VEINE.roche_brute, k = p.tas > .01 ? .34 + .50 * Math.sqrt(p.tas) : 0, [X, Z] = la(s, TAS_X, 0), [x, z] = la(s, PUITS_X, 0);
      met('puits', mat(s.x, y, s.z, s.a, 1), { uPeint: [.205, .215, .222], uCamp: [.050, .215, .50], uLueur: p.va ? [2.5 + nu, 1.8 + nu * .7, .6] : [.10, .10, .10] }, p.va ? '1' : '0');
      if (k) { met('roche', mat(X, y + .07 * k, Z, s.a + 1.57, k), { uPeint: ro, uCamp: ve, uLueur: [-1, 0, 0] }); met('veines', mat(X, y + .07 * k, Z, s.a + 1.57, k), { uPeint: ro, uCamp: ve, uLueur: [-1, 0, 0] }); }
      const u = p.u, haut = lis(.06, .36, u) - lis(.54, .86, u), Y = y - .62 + haut * .98, tg = -(lis(.38, .45, u) - lis(.49, .54, u)) * .85; met('benne', mat(x, Y, z, s.a, 1, tg), { uPeint: [.19, .20, .22], uCamp: [.42, .25, .03], uLueur: [1.8, 1.2, .3] }); if (u > .02 && u < .44) met('roche', mat(x, Y + .13, z, s.a, .27), { uPeint: ro, uCamp: ve, uLueur: [-1, 0, 0] });
    }
  }
  /** Le même, vu de haut et sans 3D. */
  plan(g) { for (const p of this.L) { g.save(); g.translate(p.s.x, p.s.z); g.rotate(-p.s.a); g.fillStyle = '#7d8790'; g.fillRect(-1.55, -1.2, 3.1, 2.4); g.fillStyle = '#434c55'; g.fillRect(-1.27, -.55, 1.1, 1.1); g.fillStyle = '#06080b'; g.fillRect(-1.16, -.44, .88, .88); const h = lis(.06, .36, p.u) - lis(.54, .86, p.u); if (h > .05) { g.globalAlpha = h; g.fillStyle = '#b98a2c'; g.fillRect(-1.05, -.33, .66, .66); g.globalAlpha = 1; } if (p.tas > .01) { const k = .34 + .5 * Math.sqrt(p.tas); g.fillStyle = '#56606e'; g.beginPath(); g.ellipse(TAS_X, 0, k * .95, k * 1.1, 0, 0, 6.2832); g.fill(); g.fillStyle = '#3f9fb0'; for (let i = 0; i < 7; i++) g.fillRect(TAS_X + Math.cos(i * 2.4) * k * .6 - .05, Math.sin(i * 2.4) * k * .7 - .05, .1, .1); } if (p.va) { g.fillStyle = '#ffcf6b'; for (const s of [-1, 1]) g.fillRect(1.38, s * 1.05 - .06, .12, .12); } g.restore(); } }
}
