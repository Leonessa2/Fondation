// La mise en scène de l'étage : les ROBX taillent la paroi sans jamais s'arrêter ; deux tapis prennent les blocs à leurs pieds et les versent dans une grosse benne, au centre. Pleine, elle monte à la colonie ; une autre descend prendre sa place, sur la voie d'à côté. Rien ici ne change le rendement.
import { AXE, ETAGES, PUITS, AILE } from './regles.js';
import { TREMIE, comble } from './puits.js';
const cl = (v, a, b) => Math.max(a, Math.min(b, v)), lisse = (t) => { t = cl(t, 0, 1); return t * t * (3 - 2 * t); };
/** La paroi, le tapis au pied, le poste des ROBX, le pont, et les deux voies du puits : devant, derrière. Le pont verse entre les deux. */
export const COTES = { paroi: -5.98, cote: 0.86, tapis: -5.98, poste: -5.02, bout: 4.35, plein: TREMIE.plein, voie: 1.95, voies: [-2.20, -4.34], pont: -3.27, haut: 2.28, pas: 2.72, elev: [3.70, -4.40], y: 0.47 };
/** La benne vide part dès que la pleine a décollé, et freine avant de se poser. */
export const CAISSE_T = { attente: 0.9, descente: 4.2, chute: 26 };
/** Les postes le long de la paroi : distance à l'axe, et niveau (0 : le sol ; 1 : la passerelle). Entre deux étais vus de l'œil : aucun pilier ne passe devant un ROBX. */
const POSTES = [[-7.7, 0], [7.7, 0], [-9.6, 1], [9.6, 1], [-14.2, 0], [14.2, 0], [-7.4, 1], [7.4, 1], [-10.5, 0], [10.5, 0]];
/** Six blocs à portée de chaque ROBX, pris dans cet ordre : pas de côté, hauteur. */
const BLOCS = [[0, 0.62], [0.52, 1.16], [-0.52, 0.62], [0, 1.16], [0.52, 0.62], [-0.52, 1.16]];
export class Salle {
  constructor(m) { this.m = m; this.robx = []; this.pf = { y: 0, etat: 'charge', plein: 0, t: 0 }; this.items = []; this.caisses = []; this.drones = [0, 1].map((i) => ({ i, x: AXE, y: 3.4, z: -3, a: 0 })); this.t = 0; this.poster(); this.amorcer(); }
  /** Un ROBX par ligne. L'équipe du chantier est à part. */
  poster() {
    const m = this.m, c = m.chantier, n = Math.min(POSTES.length, m.robots()), av = this.robx;
    this.robx = POSTES.slice(0, n).map(([d, n], k) => av[k] ?? { id: k, n, x: AXE + d, z: COTES.poste, px: AXE + d, a: Math.PI / 2 + Math.sign(d) * 0.72, etat: 'taille', t: k * 0.71, k: k * 2, dur: 3.5 + ((k * 0.37) % 0.8), v: 0, pas: 0, main: 0 }); this.equipe = c?.equipe ? m.recherche(c.e).robots : 0;
  }
  /** En arrivant sur la page, le travail est déjà lancé : des blocs sur les tapis, une caisse entamée. */
  amorcer() { this.caisses = [{ n: 17, etat: 'pose', y: 0, v: 0, t: 0 }]; this.items = []; for (const c of [-1, 1]) for (const n of [0, 1]) for (let i = 0; i < 5; i++) this.items.push(this.bloc(c, 5.2 + i * 1.75 + (c > 0 ? 0.6 : 0) + n * 0.5, n)); }
  bloc(c, s, n = 0, y = COTES.y) { this.nI = (this.nI ?? 0) + 1; return { c, s, n, y: y + n * COTES.pas, z: COTES.tapis, vy: 0, a: this.nI * 1.3, f: this.nI % 7, r: 0.36 + ((this.nI * 0.37) % 1) * 0.07, etat: 'tapis' }; }
  /** Le nouvel étage : la plateforme descend, les ROBX en sortent. */
  ouvrir() { this.robx = []; this.poster(); this.items = []; this.caisses = []; this.robx.forEach((r, k) => Object.assign(r, { x: AXE - 1.7 + (k % 5) * 0.85, z: -3.0 - (k % 2) * 1.1, etat: 'bord', t: 0, a: 0, niv: 0, leve: 0 })); this.pf = { y: ETAGES[this.m.bas].sol - ETAGES[this.m.bas - 1].sol, etat: 'arrive', plein: 0, t: 0 }; }
  marcher(r, x, z, dt, v) { const dx = x - r.x, dz = z - r.z, d = Math.hypot(dx, dz); if (d < 0.06) { r.v = 0; return true; } const va = Math.atan2(-dz, dx); let da = va - r.a; da = Math.atan2(Math.sin(da), Math.cos(da)); r.a += cl(da, -dt * 5, dt * 5); const p = Math.min(1, (v * dt * cl(1.2 - Math.abs(da), 0.05, 1)) / d); r.x += dx * p; r.z += dz * p; r.v = v; r.pas += v * dt; return false; }
  /** Où est le bloc k d'un ROBX, dans la paroi. */
  vise(r, k = r.k) { const [dx, y] = BLOCS[((k % 6) + 6) % 6]; const d = r.px - AXE; return [d - Math.sign(d) * COTES.cote + dx, y, COTES.paroi]; }
  pas(dt) {
    const p = this.pf; p.t += dt; this.t += dt;
    if (p.etat === 'arrive') { const h = ETAGES[this.m.bas].sol - ETAGES[this.m.bas - 1].sol, k = cl(1 - (p.t - 2.2) / 4.2, 0, 1); p.y = h * k * k * (1.6 - 0.6 * k); for (const r of this.robx) r.h = p.y; if (p.t > 6.4) { for (const r of this.robx) { r.h = 0; r.etat = 'va'; } p.etat = 'charge'; p.y = 0; p.t = 0; this.amorcer(); this.items = []; this.caisses = [{ n: 0, etat: 'descend', y: CAISSE_T.chute, v: 0, t: 0 }]; this.m.ev.push({ t: 'pfpose' }); } return; }
    // Les ROBX : dès qu'un bloc cède, le coupeur passe au suivant ; l'autre bras fait tomber le premier sur le tapis.
    for (const r of this.robx) {
      r.t += dt; if (r.etat === 'va' && r.n && (r.niv ?? 1) < 1) { const c = r.px < AXE ? -1 : 1, libre = !this.robx.some((o) => o !== r && o.leve && o.niv < 1 && (o.px < AXE) === (r.px < AXE)); if (r.leve) { r.v = 0; r.niv = Math.min(1, r.niv + dt / 1.6); } else if (libre ? this.marcher(r, AXE + c * COTES.elev[0], COTES.elev[1], dt, 2.2) : this.marcher(r, AXE + c * 2.2, COTES.elev[1], dt, 2.2) && false) r.leve = 1; continue; }
      if (r.etat === 'va') { if (this.marcher(r, r.px, COTES.poste, dt, 2.2)) { r.etat = 'taille'; r.t = 0; } continue; } r.v = 0;
      if (r.t >= r.dur) { r.t -= r.dur; r.k++; r.main = 1; } const q = this.vise(r), va = Math.atan2(r.z - q[2], q[0] + AXE - r.x); { const da = Math.atan2(Math.sin(va - r.a), Math.cos(va - r.a)); r.a += cl(da, -dt * 0.9, dt * 0.9); }
      if (r.main && r.t > 0.95) { r.main = 0; const o = this.vise(r, r.k - 1), c = r.px < AXE ? -1 : 1; this.items.push(Object.assign(this.bloc(c, Math.abs(o[0]), r.n, Math.max(0.7, o[1] - 0.2)), { etat: 'tombe' })); }
    }
    const K = this.caisses.find((b) => b.etat === 'pose');
    // Le tapis et le pont. Pendant que la caisse s'échange, les blocs se serrent au pied du pont : le tapis ne s'arrête pas pour les autres.
    for (const c of [-1, 1]) for (const n of [0, 1]) {
      const F = this.items.filter((o) => o.c === c && o.n === n && o.etat !== 'chute').sort((a, b) => a.s - b.s), B = K && K.n < COTES.plein, long = COTES.bout - COTES.voie - 0.45, y0 = COTES.y + n * COTES.pas; let av = -9;
      for (const o of F) {
        if (o.etat === 'tombe') { o.vy -= 14 * dt; o.y += o.vy * dt; if (o.y <= y0) { o.y = y0; o.vy = 0; o.etat = 'tapis'; } }
        const arret = B ? -9 : COTES.bout + 0.35, s = Math.max(o.s - 1.55 * dt, av + 0.52, o.s > arret - 0.02 ? arret : -9); o.v = o.s - s > 0 ? 1 : 0; o.s = Math.min(o.s, s); av = o.s; if (o.s >= COTES.bout) { if (o.etat !== 'tombe') { o.y = y0; } o.z = COTES.tapis; continue; }
        const u = cl((COTES.bout - o.s) / long, 0, 1); o.y = y0 + (COTES.haut + 0.22 - y0) * u; o.z = COTES.tapis + (COTES.pont - COTES.tapis) * u; if (u >= 1) { o.etat = 'chute'; o.vy = 0.4; o.t = 0; }
      }
      for (const o of this.items) if (o.c === c && o.n === n && o.etat === 'chute') { o.t += dt; o.vy -= 13 * dt; o.y += o.vy * dt; o.s += (0.35 + 0.9 * ((o.f * 0.37) % 1) - o.s) * Math.min(1, dt * 6); o.z += ((K ? COTES.voies[K.v] : o.z) - o.z) * Math.min(1, dt * 6); o.a += dt * 4; if (o.y < comble(K?.n ?? 0) || o.t > 0.9) { o.fini = true; if (K) K.n++; } }
    }
    this.items = this.items.filter((o) => !o.fini);
    // La benne : pleine, elle monte à la colonie ; la vide, son contrepoids, descend sur l'autre voie.
    for (const b of this.caisses) {
      b.t += dt; if (b.etat === 'pose') { b.y = 0; if (b.n >= COTES.plein && !this.items.some((o) => o.etat === 'chute')) { b.etat = 'part'; b.t = 0; this.m.ev.push({ t: 'pfmonte' }); this.caisses.push({ n: 0, etat: 'attend', y: CAISSE_T.chute, v: 1 - b.v, t: 0 }); } }
      else if (b.etat === 'part') { b.vy = Math.min(6.5, (b.vy ?? 0) + (b.t < 0.5 ? 0.5 : 2.4) * dt); b.y += b.vy * dt; if (b.y > 60) b.fini = true; }
      else if (b.etat === 'attend') { if (b.t > CAISSE_T.attente) { b.etat = 'descend'; b.t = 0; } }
      else if (b.etat === 'descend') { const u = cl(b.t / CAISSE_T.descente, 0, 1); b.y = CAISSE_T.chute * (1 - u) ** 2.2 * (1 + 1.2 * u); if (u >= 1) { b.etat = 'pose'; b.t = 0; b.y = 0; this.m.ev.push({ t: 'benne' }); } }
    }
    this.caisses = this.caisses.filter((b) => !b.fini);
    // Les drones de garde : une ronde ; sur l'intrus le plus proche quand il y en a.
    const N = Math.ceil(this.m.intrus - 1e-6); this.rodeurs ??= []; while (this.rodeurs.length < Math.min(5, N)) { const i = this.rodeurs.length; this.rodeurs.push({ x: AXE + (i & 1 ? 2.6 : -2.6), z: -2.2, bx: AXE, dir: 1, s: (i * 0.37 + 0.2) % 1, t: 0 }); } this.rodeurs.length = Math.min(this.rodeurs.length, N);
    this.rodeurs.forEach((b, i) => { b.t += dt; if (b.att > 0) { b.att -= dt; b.v = 0; return; } const d = b.bx - b.x; if (Math.abs(d) < 0.15 || !b.t) { b.att = 1.2 + b.s; b.bx = AXE + (i & 1 ? 1 : -1) * (4 + ((b.t * 3.7 + i * 5) % 11)); b.frappe = true; } else { b.v = 2.6; b.x += Math.sign(d) * 2.6 * dt; b.dir = Math.sign(d); b.frappe = false; } });
    this.drones.forEach((d, i) => { const c = i ? 1 : -1, cible = this.rodeurs[i % Math.max(1, this.rodeurs.length)], u = this.t * 0.17 + i * 2.6, tx = cible ? cible.x - c * 1.9 : AXE + c * (9.2 + 5.6 * Math.sin(u)), tz = cible ? -3.6 : -2.4 - 0.9 * Math.cos(u * 1.3), ty = (cible ? 1.9 : 4.3) + 0.12 * Math.sin(this.t * 1.7 + i); const k = 1 - Math.exp(-dt * 1.6), ax = d.x; d.x += (tx - d.x) * k; d.z += (tz - d.z) * k; d.y += (ty - d.y) * k; d.vx = (d.x - ax) / Math.max(dt, 1e-4); const va = cible ? Math.atan2(d.z + 2.2, cible.x - d.x) : Math.cos(u) * c > 0 ? 0 : Math.PI; let da = va - d.a; da = Math.atan2(Math.sin(da), Math.cos(da)); d.a += cl(da, -dt * 3, dt * 3); d.cible = cible ? [cible.x, 0.5, -2.2] : null; });
  }
  /** Où finit chaque tapis, de l'extrémité de l'aile au pont. */
  longueur() { return AXE - PUITS[0] + AILE - 0.6 - COTES.bout; }
}
