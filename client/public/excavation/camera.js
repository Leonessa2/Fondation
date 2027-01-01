// L'œil de la descente : un seul, de la colonie au front de taille. Il suit le jeu ; pour l'entrée et le retour, il quitte ses rails et filme.
import { cl, mel, lis } from './gestes.js';
import { AXE, CALE, MECHA } from './regles.js';
import { norme } from './moteur.js';
import { optique, vueEntree, vueRetour } from './cale.js';
/** L'œil de la vue en 2D : toujours de face. À l'entrée, il se tient près du mécha qui s'éveille, puis tombe avec lui et recule. */
export class OeilPlat {
  constructor(vieux) { this.o = vieux ?? new Oeil(); this.t = 0; }
  suivre(m, fx, dt, r, o) {
    const D = m.mode; if (D !== 'eveil' && D !== 'amarre') return this.o.suivre(m, fx, dt, r, o); const t = m.temps, C = this.o.cadre(m, r, o.loupe), q = m.quai(), pres = Math.max(6.6, C.h * 0.56), k = D === 'eveil' ? lis(MECHA.lache + 0.05, MECHA.eveil, t) : 1 - lis(0, 1.2, t), a = Math.max(0, t) * 0.10;
    const y = mel(q + 0.15, C.y, D === 'eveil' ? lis(MECHA.lache - 0.05, MECHA.lache + 0.55, t) : k), h = Math.exp(mel(Math.log(pres * (1 - (D === 'eveil' ? 0.02 * a * 10 * (1 - k) : 0))), Math.log(C.h), k)); Object.assign(this.o, C, { x: C.x, y, h, r: 0, z: -0.9, lat: 0, av: 0, fo: 0, neuf: 0 });
    return { facade: D === 'eveil' ? lis(0.12, 0.5, k) : 1 - lis(0.15, 0.7, t), x: mel(AXE, C.x, k), y, h, r: 0, z: -0.9, lat: 0, plan: this.o.plan, amb: 1, noir: D === 'amarre' ? lis(1.55, 1.96, t) : 1 - lis(0, 0.35, t), secousse: o.LENT ? 0 : fx.choc * fx.choc * 0.20 * Math.min(1, h / 9) };
  }
}
/** La plongée depuis la colonie, en secondes ; la hauteur de roche que l'on voit en jouant, en cases. */
export const PLONGEE = 2.9, HAUTEUR = 10.4;
/** Un écran étroit garde la largeur du plan : il voit plus haut. */
const large = (f, r) => (r >= 1.3 ? f : Math.min(1.9, 2 * Math.atan(Math.tan(f / 2) * Math.min(2.1, 1.3 / r))));
export class Oeil {
  constructor() { Object.assign(this, { x: AXE, y: 27, h: 12, r: 1, z: -2.6, lat: 0, plan: 0.6, av: 0, fo: 0 }); }
  /** Le cadre du jeu, sans l'avance ni la vitesse. */
  cadre(m, r, loupe) { return { x: m.exo.x, y: m.exo.y - 0.25, h: cl(HAUTEUR / Math.max(r, 0.66), HAUTEUR, 18) * loupe, r: 0, z: -0.9, lat: 0 }; }
  /** o : { T, LENT (moins d'animations), loupe, tel (écran étroit) }. Rend ce que le rendu doit voir. */
  suivre(m, fx, dt, r, o) {
    const e = m.exo, s = m.sol(), D = m.mode, { T, LENT, loupe } = o; const PRES = (t) => Math.exp(-0.42 * Math.exp(-2.8 * Math.max(0, t - MECHA.eveil + 0.35))); let x = AXE, y = s, h = 12, pose = 1, z = -2.6, lat = 0, k = 3.2, noir = 0, kh = 2.8;
    const tremble = fx.choc * fx.choc * 0.20;
    if (D === 'eveil' || D === 'amarre') {
      const t = m.temps, V = D === 'eveil' ? vueEntree(t, m, r) : vueRetour(t, m, r), f0 = V.brut ? V.f : Math.min(large(V.f, r), V.max ?? 9); let O = { oeil: V.oeil, vise: V.vise, fov: f0, roulis: V.roulis ?? 0 }; const w = V.jeu ?? 0, C = this.cadre(m, r, loupe); if (D === 'eveil') C.h *= PRES(t); if (w > 0) { /* la hauteur de roche que l'on voit grandit d'un pas régulier : l'œil recule sans à-coup, quelle que soit l'optique */ const J = optique(C), dir = (A) => norme(A.oeil.map((q, i) => q - A.vise[i])), vue = (A) => Math.hypot(...A.oeil.map((q, i) => q - A.vise[i])) * Math.tan(A.fov / 2), fov = mel(O.fov, J.fov, w), d = (vue(O) ** (1 - w) * vue(J) ** w) / Math.tan(fov / 2), a = dir(O), b = dir(J), u = norme(a.map((q, i) => mel(q, b[i], w))), vise = O.vise.map((q, i) => mel(q, J.vise[i], w)); O = { oeil: vise.map((q, i) => q + u[i] * d), vise, fov, roulis: O.roulis * (1 - w) }; }
      Object.assign(this, C, { av: 0, fo: 0, neuf: 0 }); O.d = Math.hypot(...O.oeil.map((q, i) => q - O.vise[i])); const coupe = this.vu !== V.n; this.vu = V.n; if (!LENT) { const q = tremble * Math.min(1, O.d / 5) * 1.3; O.oeil = [O.oeil[0] + Math.sin(T * 0.9) * 0.012, O.oeil[1] + Math.sin(T * 1.3 + 1) * 0.010, O.oeil[2]]; O.roulis += Math.sin(T * 57) * q * 0.10; O.secousse = q; }
      return { ...C, h: 2 * O.d * Math.tan(O.fov / 2), plan: this.plan, libre: O, amb: V.amb ?? 1, bande: r < 1 ? 0 : V.bande ?? 0, noir: V.noir ?? 0, film: coupe ? 0 : 1, dedans: V.n === 0, dessous: !!V.bas, envol: V.envol, devant: V.devant, fonce: coupe ? 0 : V.fonce ?? 0, zone: V.zone ?? [AXE - 10, s - 3, AXE + 10, Math.max(s + CALE + 9, e.y + 5)] };
    } else if (D === 'pilote' || D === 'rentre' || D === 'panne') { const f = e.fore?.[0], v = Math.min(1, Math.hypot(e.vx, e.vy) / 9), k1 = 1 - Math.exp(-dt * 1.6), C = this.cadre(m, r, loupe); this.av += ((D === 'pilote' && !e.base ? e.dir * 0.95 : 0) - this.av) * k1; this.fo += ((f ? 1 : 0) - this.fo) * k1; h = C.h * (D === 'panne' ? 0.66 : 1) * (1 + 0.07 * v - 0.06 * this.fo); x = e.x + e.vx * 0.22 + this.av + (LENT ? 0 : 0.05 * Math.sin(T * 0.43)); y = C.y + e.vy * (e.vy > 0 ? 0.26 : 0.16) + (LENT ? 0 : 0.04 * Math.sin(T * 0.61 + 1)); if (f) { x += cl(f.x + 0.5 - e.x, -1, 1) * 0.35; y += cl(f.y + 0.5 - e.y, -1, 1) * 0.45; } pose = 0; z = -0.9; k = 4.5; }
    else if (D === 'ouvre') { const t = m.ouvre ?? 9; h = Math.max(16 / r, mel(15.5, 10.4, lis(1.5, 8.5, t))); y = s - 2.0; lat = mel(-0.16, 0, lis(0.6, 8, t)); noir = Math.max(1 - lis(0.35, 1.7, t), lis(8.5, 9, t)); k = 9; kh = 9; }
    if (this.neuf === undefined || noir > 0.98) Object.assign(this, { x, y, h, r: pose, z, lat, neuf: 0 }); const q = 1 - Math.exp(-dt * k), q2 = 1 - Math.exp(-dt * 3);
    this.x += (x - this.x) * q; this.y += (y - this.y) * q; this.h *= Math.pow(h / this.h, 1 - Math.exp(-dt * kh)); this.r += (pose - this.r) * q2; this.z += (z - this.z) * q2; this.lat += (lat - this.lat) * q2;
    const K = LENT ? [0, 0] : fx.recul; return { x: this.x + K[0], y: this.y + K[1], h: this.h, r: this.r, z: this.z, lat: this.lat, plan: this.plan, noir, secousse: LENT ? 0 : tremble * Math.min(1, this.h / 9) };
  }
}
