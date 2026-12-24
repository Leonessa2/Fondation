// L'œil de la descente : un seul, de la colonie au front de taille. Il suit le jeu ; pour l'entrée et le retour, il quitte ses rails et filme.
import { cl, mel, lis } from './gestes.js';
import { AXE, SOL, CALE } from './regles.js';
import { optique, vueReveil, vueRetour } from './cale.js';
/** La plongée depuis la colonie, en secondes ; la hauteur de roche que l'on voit en jouant, en cases. */
export const PLONGEE = 3.4, HAUTEUR = 10.4;
/** Un écran étroit garde la largeur du plan : il voit plus haut. */
const large = (f, r) => (r >= 1.3 ? f : Math.min(1.9, 2 * Math.atan(Math.tan(f / 2) * Math.min(2.1, 1.3 / r))));
export class Oeil {
  constructor() { Object.assign(this, { x: AXE, y: 27, h: 12, r: 1, z: -2.6, lat: 0, plan: 0.6, av: 0, fo: 0 }); }
  /** Le cadre du jeu, sans l'avance ni la vitesse. */
  cadre(m, r, loupe) { return { x: m.exo.x, y: m.exo.y - 0.25, h: cl(HAUTEUR / Math.max(r, 0.66), HAUTEUR, 18) * loupe, r: 0, z: -0.9, lat: 0 }; }
  /** o : { T, LENT (moins d'animations), loupe, tel (écran étroit) }. Rend ce que le rendu doit voir. */
  suivre(m, fx, dt, r, o) {
    const e = m.exo, s = m.sol(), D = m.mode, { T, LENT, loupe } = o; let x = AXE, y = s, h = 12, pose = 1, z = -2.6, lat = 0, k = 3.2, noir = 0, kh = 2.8, amb = 1, bande = 0, film = 0;
    const tremble = fx.choc * fx.choc * 0.20;
    if (D === 'eveil' || D === 'amarre') {
      const t = m.temps, plonge = D === 'eveil' && t < 0; film = 1; if (plonge) { const V = plongee(t, r, s); ({ x, y, h, pose, lat, z, noir } = V); amb = V.amb; bande = V.bande; k = kh = 60; this.vu = 0; }
      else {
        const V = D === 'eveil' ? vueReveil(t, m, r) : vueRetour(t, m, r), f0 = V.brut ? V.f : Math.min(large(V.f, r), V.max ?? 9); let O = { oeil: V.oeil, vise: V.vise, fov: f0, roulis: V.roulis ?? 0 }; const w = V.jeu ?? 0, C = this.cadre(m, r, loupe); if (w > 0) { const J = optique(C); O = { oeil: O.oeil.map((q, i) => mel(q, J.oeil[i], w)), vise: O.vise.map((q, i) => mel(q, J.vise[i], w)), fov: mel(O.fov, J.fov, w), roulis: O.roulis * (1 - w) }; }
        Object.assign(this, C, { av: 0, fo: 0, neuf: 0 }); O.d = Math.hypot(...O.oeil.map((q, i) => q - O.vise[i])); const coupe = this.vu !== V.n; this.vu = V.n; if (!LENT) { const q = tremble * Math.min(1, O.d / 5) * 1.3; O.oeil = [O.oeil[0] + Math.sin(T * 0.9) * 0.012, O.oeil[1] + Math.sin(T * 1.3 + 1) * 0.010, O.oeil[2]]; O.roulis += Math.sin(T * 57) * q * 0.10; O.secousse = q; }
        return { ...C, h: 2 * O.d * Math.tan(O.fov / 2), plan: this.plan, libre: O, amb: V.amb ?? 1, bande: r < 1 ? 0 : V.bande ?? 0, noir: V.noir ?? 0, film: coupe ? 0 : 1, zone: [AXE - 10, s - 3, AXE + 10, Math.max(s + CALE + 9, e.y + 5)] };
      }
    } else if (D === 'pilote' || D === 'rentre' || D === 'panne') { const f = e.fore?.[0], v = Math.min(1, Math.hypot(e.vx, e.vy) / 9), k1 = 1 - Math.exp(-dt * 1.6), C = this.cadre(m, r, loupe); this.av += ((D === 'pilote' && !e.base ? e.dir * 0.95 : 0) - this.av) * k1; this.fo += ((f ? 1 : 0) - this.fo) * k1; h = C.h * (D === 'panne' ? 0.66 : 1) * (1 + 0.07 * v - 0.06 * this.fo); x = e.x + e.vx * 0.22 + this.av + (LENT ? 0 : 0.05 * Math.sin(T * 0.43)); y = C.y + e.vy * (e.vy > 0 ? 0.26 : 0.16) + (LENT ? 0 : 0.04 * Math.sin(T * 0.61 + 1)); if (f) { x += cl(f.x + 0.5 - e.x, -1, 1) * 0.35; y += cl(f.y + 0.5 - e.y, -1, 1) * 0.45; } pose = 0; z = -0.9; k = 4.5; }
    else if (D === 'ouvre') { const t = m.ouvre ?? 9; h = Math.max(16 / r, mel(15.5, 10.4, lis(1.5, 8.5, t))); y = s - 2.0; lat = mel(-0.16, 0, lis(0.6, 8, t)); noir = Math.max(1 - lis(0.35, 1.7, t), lis(8.5, 9, t)); k = 9; kh = 9; }
    if (this.neuf === undefined || noir > 0.98 || film) Object.assign(this, { x, y, h, r: pose, z, lat, neuf: 0 }); const q = 1 - Math.exp(-dt * k), q2 = 1 - Math.exp(-dt * 3);
    this.x += (x - this.x) * q; this.y += (y - this.y) * q; this.h *= Math.pow(h / this.h, 1 - Math.exp(-dt * kh)); this.r += (pose - this.r) * q2; this.z += (z - this.z) * q2; this.lat += (lat - this.lat) * q2;
    const K = LENT ? [0, 0] : fx.recul; return { x: this.x + K[0], y: this.y + K[1], h: this.h, r: this.r, z: this.z, lat: this.lat, plan: this.plan, noir, amb, bande: r < 1 ? 0 : bande, film, secousse: LENT ? 0 : tremble * Math.min(1, this.h / 9) };
  }
}
/** La plongée : la colonie, la bouche du puits, la chute à travers l'étage, puis la cale éteinte. Un seul mouvement, jamais arrêté. */
function plongee(t, r, s) {
  const p = cl(1 + t / PLONGEE, 0, 1), H0 = Math.min(78, 150 / r), h1 = Math.max(12.5, 17 / r), h2 = Math.max(6.4, 9.4 / Math.max(r, 0.8)), a = lis(0, 1, Math.pow(p / 0.52, 1.25)), b = lis(0.40, 0.97, p), c = lis(0.66, 1, p);
  return { x: AXE, y: mel(mel(SOL - 6, SOL + 4.5, a), s + CALE - 1.75, b), h: Math.exp(mel(mel(Math.log(H0), Math.log(h1), a), Math.log(h2), c)), pose: mel(1, 0.30, c), lat: mel(0.09 * a, -0.10, c), z: mel(-2.8, -3.6, c), noir: 1 - lis(0, 0.07, p), amb: mel(1, 0.20, lis(0.80, 0.93, p)), bande: lis(0.02, 0.22, p) };
}
