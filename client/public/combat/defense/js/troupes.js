// Ce que la colonie met en ligne : à pied, en véhicule, en l'air. Chaque engin se poste seul : sur une voie, sur l'anneau, derrière le bouclier, ou dans un bunker.
import { BASE, ECH, HOM } from './terrain.js';
const tourne = (d) => d - Math.round(d / 6.28319) * 6.28319, borne = (v, a, b) => Math.max(a, Math.min(b, v));
/** Les six voies, dans l'ordre des portes. */
export const VOIES = ['Est', 'Sud-est', 'Sud-ouest', 'Ouest', 'Nord-ouest', 'Nord-est'].map((nom, k) => ({ nom, k, a: tourne(k * Math.PI / 3) }));
/** Chaque sorte et ce qu'elle a de propre. dg, cad, portee : un tir. pv : ce qu'elle encaisse une fois exposée. */
export const SORTES = {
  predaciens: { nom: 'Prédaciens', genre: 'pied', m: 'inf', k: .23, hommes: 4, g: 'normale', dg: 8, cad: .5, portee: 4.3, v: 1.0, pv: 260, dit: 'Seuls à tenir un bunker' },
  buggy: { nom: 'Buggy', genre: 'sol', m: 'fox', k: .46, g: 'percante', dg: 4.5, cad: .62, vite: .24, portee: 4.8, v: 1.7, pv: 300, dit: 'Gatling, tire en roulant' },
  maraudeur: { nom: 'Maraudeur', genre: 'sol', m: 'ravageur', k: .44, g: 'magique', dg: 14, cad: 2.6, portee: 5.2, flaque: { R: 1.15, dure: 5, dps: 9 }, v: 1.0, pv: 520, dit: 'Laisse une flaque toxique' },
  destroyer: { nom: 'Destroyer', genre: 'sol', m: 'char', k: .52, g: 'percante', dg: 24, cad: 1.35, portee: 5.4, v: 1.2, pv: 520, siege: { g: 'siege', dg: 30, cad: 2.7, portee: 8.6, min: 2.6, zone: 1.15, max: 5 }, dit: 'En siège sur une voie : tire loin' },
  reparateur: { nom: 'Réparateur', genre: 'sol', m: 'fox', k: .46, g: 'normale', dg: 0, cad: 1, portee: 0, soigne: { R: 5, pv: 16, loin: 9, bk: 5 }, v: 1.3, pv: 420, dit: 'Répare véhicules et bunkers proches' },
  eclaireur: { nom: 'Éclaireur', genre: 'air', m: 'faucon', k: .44, g: 'normale', dg: 7, cad: .8, portee: 4.2, phare: 5, v: 3.2, pv: 130, dit: 'Désigne l’ennemi, même de nuit' },
  chasseur: { nom: 'Chasseur', genre: 'air', m: 'faucon', k: .50, g: 'normale', dg: 16, cad: .6, portee: 4.2, chasse: 2.2, v: 3.8, pv: 150, dit: 'Chasse ce qui vole' },
  bombardier: { nom: 'Bombardier', genre: 'air', m: 'frelon', k: .62, g: 'siege', dg: 34, cad: 2.1, portee: 1.5, zone: 1.35, max: 7, sol: 1, v: 2.6, pv: 320, dit: 'Bombarde les colonnes' },
};
for (const s in SORTES) SORTES[s].k *= SORTES[s].hommes ? HOM : ECH;
export const GENRES_U = { pied: 'À pied', sol: 'Véhicules', air: 'Aériennes' };
export const UNITES = () => [['predaciens', 'base'], ['predaciens', 'base'], ['predaciens', 'base'], ['buggy', 'anneau'], ['buggy', 'anneau'], ['buggy', 'anneau'], ['maraudeur', 'base'], ['destroyer', 'v0'], ['destroyer', 'v0'], ['reparateur', 'base'], ['eclaireur', 'anneau'], ['chasseur', 'anneau'], ['chasseur', 'anneau'], ['chasseur', 'anneau'], ['bombardier', 'anneau']].map(([s, poste], id, L) => ({ id, s, n: L.slice(0, id + 1).filter((q) => q[0] === s).length, poste, absent: 0 }));
/** Un poste : v0 à v5 (une voie), anneau, base, ou k suivi du numéro d'une case (un bunker). */
export const nomPoste = (p) => (p[0] === 'v' ? 'Voie ' + VOIES[+p[1]].nom.toLowerCase() : p[0] === 'k' ? 'Bunker' : p === 'anneau' ? 'Anneau' : 'Sous le bouclier');
export const peutTenir = (u, p) => p[0] !== 'k' || u.s === 'predaciens';
/** Les rayons où l'on roule : sur l'anneau, derrière ceux qui tiennent une voie, au pied de la colonie. */
export const RAYONS = { anneau: 7.30, passe: 6.45, base: 5.78 }, PLACES = 2;
/** Où l'on tourne en l'air : le centre, le rayon de la ronde, et jusqu'où l'on poursuit. */
export const ronde = (p) => (p[0] === 'v' ? { x: BASE.x + Math.cos(VOIES[+p[1]].a) * 9.5, z: BASE.z + Math.sin(VOIES[+p[1]].a) * 9.5, R: 2.6, zone: 8.5 } : { x: BASE.x, z: BASE.z, R: p === 'anneau' ? 8.6 : 3.3, zone: p === 'anneau' ? 13 : 0 });
/** Ce qui est posté hors du bouclier peut être pris pour cible. */
export const expose = (p) => p[0] === 'v' || p === 'anneau';
/** Les engins, chacun à son poste. lieuK(c) : où se trouve le bunker de la case c. */
export function leve(L, lieuK, air = 1) { const A = []; for (const u of L) { const S = SORTES[u.s]; if (u.absent || (S.genre === 'air' && !air)) continue; A.push({ id: A.length, u, S, air: S.genre === 'air' ? 1 : 0, x: 0, z: 0, a: 0, vx: 0, vz: 0, th: 0, r: 0, sens: 1, vth: 0, cap: u.id * 2.1, neuf: 1, pv: S.pv, pv0: S.pv, rech: .3 + (u.id % 5) * .21, tues: 0, j: u.id % 3, ch: 0 }); } mene(A, 0, null, { sol: 1, air: 1 }, {}, lieuK); return A; }
/** Fait avancer tout le monde de dt. E : ce que retiennent les deux files (anneau, base). V : les ennemis, ou rien. Au sol, on va où pointe le nez, ou droit en arrière ; jamais de côté. */
export function mene(A, dt, V, K, E, lieuK) {
  const G = {}; for (const w of A) { if (w.pv <= 0) continue; (G[w.u.poste] ||= []).push(w); } let menace = null, m = 14; const M = E.m; if (V) for (const e of V) { if (e.S.air) continue; const d = Math.hypot(e.x - BASE.x, e.z - BASE.z) - (M === e ? 1.5 : 0); if (d < m) { m = d; menace = e; } } E.m = menace;
  const tenues = []; for (const p in G) if (p[0] === 'v' && G[p].some((w) => !w.air)) tenues.push(VOIES[+p[1]].a);
  for (const p in G) {
    const sol = G[p].filter((w) => !w.air), n = sol.length; let F = null; if (p === 'anneau' || p === 'base') { F = E[p] ||= { th: p === 'base' ? 1.571 : -1.571, v: 0 }; if (dt && menace) { const d = tourne(Math.atan2(menace.z - BASE.z, menace.x - BASE.x) - F.th), veut = Math.abs(d) < .05 ? 0 : borne(d * 1.4, -.17, .17) * K.sol; F.v += borne(veut - F.v, -.25 * dt, .25 * dt); } else F.v *= Math.exp(-dt * 3); F.th += F.v * dt; }
    sol.forEach((w, i) => {
      const x0 = w.x, z0 = w.z; if (p[0] === 'k') { const [x, z] = lieuK ? lieuK(+p.slice(1)) : [w.x, w.z]; w.x = x; w.z = z; w.vx = w.vz = 0; w.abri = 1; if (w.neuf) w.a = -Math.atan2(z - BASE.z, x - BASE.x); w.neuf = 0; w.dans = i; return; }
      if (w.abri) { w.abri = 0; w.neuf = 1; } const q = i - (n - 1) / 2, R = RAYONS[p === 'base' ? 'base' : 'anneau'], but = F ? F.th + q * 1.30 / R : VOIES[+p[1]].a + q * 1.28 / R, d = tourne(but - w.th); let r = R;
      if (w.neuf) { w.th = tourne(but); w.vth = 0; } else if (Math.abs(d) < .02 && F) { w.th = but; w.vth = F.v; } else { const mx = w.S.v * K.sol / R, v = Math.abs(d) < .008 ? 0 : borne(d * 1.6, -mx, mx) + (F && Math.abs(d) < .3 ? F.v : 0); w.vth += borne(v - w.vth, -.5 * dt, .5 * dt); const pas = w.vth * dt; w.th += Math.abs(pas) > Math.abs(d) && pas * d > 0 ? d : pas; }
      if (p !== 'base' && (F || Math.abs(d) > .5)) for (const a of tenues) { const l = Math.abs(tourne(w.th - a)) * R; if (l < 2.9) r = Math.min(r, RAYONS.passe + (R - RAYONS.passe) * borne((l - 1.9), 0, 1)); }
      const dr = r - (w.r || r); w.r = w.neuf ? r : w.r + borne(dr, -.75 * Math.abs(w.vth) * R * dt - .02 * dt, .75 * Math.abs(w.vth) * R * dt + .02 * dt); if (Math.abs(w.vth) > .02 && Math.sign(w.vth) !== w.sens && Math.abs(d) > .7) w.sens = Math.sign(w.vth);
      w.x = BASE.x + Math.cos(w.th) * w.r; w.z = BASE.z + Math.sin(w.th) * w.r; const ancre = w.S.siege && p[0] === 'v' && Math.abs(d) < .02, cap = ancre ? -w.th : Math.atan2(-Math.cos(w.th) * w.sens, -Math.sin(w.th) * w.sens); /* en siège, le char pivote sur ses chenilles et fait face à la voie */ if (w.neuf || !dt) { w.a = cap; w.vx = w.vz = 0; } else { w.a += borne(tourne(cap - w.a), -2.3 * dt, 2.3 * dt); w.vx = (w.x - x0) / dt; w.vz = (w.z - z0) / dt; } w.neuf = 0;
    });
    for (const w of G[p]) if (w.air) vole(w, dt, V, K, ronde(p));
  }
  // deux appareils ne volent jamais l'un dans l'autre : le plus proche écarte l'autre, d'autant plus fort qu'il est près
  const L = A.filter((w) => w.air && w.pv > 0); if (dt) for (let i = 0; i < L.length; i++) for (let j = i + 1; j < L.length; j++) { const a = L[i], b = L[j]; let x = a.x - b.x, z = a.z - b.z, d = Math.hypot(x, z); if (d > 1.5) continue; if (d < .05) { x = -Math.sin(a.cap); z = Math.cos(a.cap); d = 1; } const f = Math.min(2.6, (1.5 - Math.hypot(a.x - b.x, a.z - b.z)) * 2.6) * dt / d; a.x += x * f; a.z += z * f; b.x -= x * f; b.z -= z * f; const s = Math.sign(-Math.sin(a.cap) * x + Math.cos(a.cap) * z) || 1; a.cap += s * .7 * dt; b.cap -= (Math.sign(-Math.sin(b.cap) * x + Math.cos(b.cap) * z) || 1) * .7 * dt; }
}
const PR = {};
/** L'Essaim a pris ce qu'il venait chercher : il se retourne et repart par où il est venu. Ce qui est sorti d'une galerie y redescend. Rend son cap. */
export function repli(o, dt) {
  const e = o.e, S = e.S, X = o.x - BASE.x, Z = o.z - BASE.z, r = Math.hypot(X, Z) || 1; if (r > 78) { o.parti = 1; return { a: o.a }; } o.rt = (o.rt ?? -o.sort * 1.5) + dt; if (o.rt < 0) return { a: o.a }; let but;
  if (o.air) but = Math.atan2(Z, X) + (o.sort - .5) * .7; else {
    const R = e.R, P = PR; if (o.rd === undefined) o.rd = Math.min(e.etat === 1 ? e.d : 1e9, R.s[R.s.length - 1]); R.point(Math.max(o.rd, 0), e.lat || 0, 0, P); let x = P.x, z = P.z; if (o.rd <= 0) { if (e.gal) { if (Math.hypot(x - o.x, z - o.z) < .5) { o.parti = 1; return { a: o.a }; } } else { x -= Math.cos(P.t) * (4 - o.rd); z -= Math.sin(P.t) * (4 - o.rd); } }
    const v = Math.atan2(z - BASE.z, x - BASE.x), d = tourne(v - Math.atan2(Z, X)); if (r < 10 && Math.abs(d) > .2 && o.rd > 0) { const h = Math.atan2(Z, X) + Math.sign(d) * .28, q = Math.max(7, Math.min(8, r)); x = BASE.x + Math.cos(h) * q; z = BASE.z + Math.sin(h) * q; } else for (let i = 0; i < 6 && Math.hypot(x - o.x, z - o.z) < 1.1 && (o.rd > 0 || !e.gal); i++) { o.rd -= .5; if (o.rd <= 0) break; R.point(o.rd, e.lat || 0, 0, P); x = P.x; z = P.z; } but = Math.atan2(z - o.z, x - o.x);
  }
  const d = tourne(-but - o.a), a = o.a + Math.max(-1, Math.min(1, d / ((S.char || o.air ? 1.5 : 4.5) * dt || 1))) * (S.char || o.air ? 1.5 : 4.5) * dt, v = S.v * (o.air ? .8 : 1.15) * Math.min(1, o.rt * 1.4) * Math.max(S.char ? .25 : .12, Math.cos(tourne(-but - a))); o.x += Math.cos(a) * v * dt; o.z -= Math.sin(a) * v * dt; e.vx = Math.cos(a) * v; e.vz = -Math.sin(a) * v; return { a };
}
/** En l'air : la ronde, et la chasse quand quelque chose passe à portée du poste. */
function vole(w, dt, V, K, C) {
  if (w.neuf) { const h = w.u.id * 2.4; w.x = C.x + Math.cos(h) * C.R; w.z = C.z + Math.sin(h) * C.R; w.cap = h + 1.571; w.neuf = 0; }
  let b = null, m = 1e9; if (V && C.zone) for (const e of V) { if (e.S.air ? w.S.sol : 0) continue; const D = Math.hypot(e.x - C.x, e.z - C.z); if (D > C.zone) continue; const d = Math.hypot(e.x - w.x, e.z - w.z) + (e.S.air ? 0 : w.S.sol ? 0 : 5) + (e.s * 3 + w.j) % 3; if (d < m) { m = d; b = e; } }
  const l = Math.hypot(C.x - w.x, C.z - w.z); let but; w.t = (w.t || 0) + dt; if (b && l < C.zone + 2) { const d = Math.hypot(b.x - w.x, b.z - w.z); if (d < (w.S.sol ? .5 : 1.4)) w.rompt = w.t + 1.1; but = Math.atan2(b.z - w.z, b.x - w.x); if (w.t < (w.rompt || 0)) but = w.cap + .3; } else but = Math.atan2(w.z - C.z, w.x - C.x) + 1.571 + borne((l - C.R) * .8, -1, 1.2);
  w.cap += borne(tourne(but - w.cap), -2.4 * dt, 2.4 * dt); const v = w.S.v * (K.air || 0) * (C.zone || w.S.sol ? 1 : .8); w.vx = Math.cos(w.cap) * v; w.vz = Math.sin(w.cap) * v; w.x += w.vx * dt; w.z += w.vz * dt; w.a = -w.cap;
}
/** Les bunkers : ce qu'il faut pour les bâtir, les renforcer, les remettre en état. n : 1 ouvert, 2 couvert, 3 enterré. */
export const BUNKER = { fer: 90, pv: 420, mieux: [0, 120, 200], use: 3, repare: .8, jour: 40, bras: 3, noms: ['', 'Ouvert', 'Couvert', 'Enterré'], cache: 50, appui: [1, 1.3, 1.6, 1.9] }; // appui : ce que gagnent les coups de ceux qui tirent posés sur son rebord
export const bunker = (D, c) => ((D.bunkers ||= {})[c] ||= { n: 1, etat: 100, fait: '' });
/** Les bunkers où l'on travaille aujourd'hui, et les Robx qu'ils prennent. */
export const chantiersK = (D) => Object.keys(D.bunkers || {}).filter((c) => D.bunkers[c].fait).map(Number), brasK = (D) => chantiersK(D).length * BUNKER.bras;
/** Un jour passe pour les bunkers : chacun s'use un peu ; un chantier demandé se finit, et prend trois Robx ce jour-là. Rend les bras occupés. */
export function jourBunkers(D, T) { let bras = 0; for (const c in D.bunkers || {}) { const b = D.bunkers[c]; if (T.d[c]?.o !== 'bunker') { delete D.bunkers[c]; continue; } if (b.fait === 'mieux') { b.n = Math.min(3, b.n + 1); bras += BUNKER.bras; } else if (b.fait === 'repare') { b.etat = Math.min(100, b.etat + BUNKER.jour); bras += BUNKER.bras; } else b.etat = Math.max(0, b.etat - BUNKER.use); b.fait = ''; } return bras; }
