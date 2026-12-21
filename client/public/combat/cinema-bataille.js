// D1463 : la bataille du replay en 3D. Elle ne décide de rien : les santés et les tirs viennent du moteur du jeu ; ici on
// place les troupes, on les fait avancer, viser, tirer, encaisser et tomber.
import { hasard } from './cinema-atelier.js';
import { norme } from './cinema-moteur.js';

/** Un exemplaire à l'écran vaut une partie de l'unité (n par unité). k : taille ; v : vitesse (créatures et gardes : cycles de
 * pas par seconde ; foulee : chemin d'un cycle, mesuré sur le modèle, pour qu'aucun pied ne glisse) ; p : portée ; y : hauteur du corps. */
export const GENRES = {
  char: { m: 'char', n: 3, k: .43, v: 1.25, p: 7.2, y: .27, arme: 'obus', c: 1, ecart: 1.3, nom: 'Blindés' },
  fox: { m: 'fox', n: 3, k: .36, v: 1.9, p: 5.6, y: .34, arme: 'rafale', ecart: 1.1, nom: 'Rovers' },
  ravageur: { m: 'ravageur', n: 2, k: .47, v: 1.0, p: 8.2, y: .50, arme: 'obus', c: 1.35, ecart: 1.8, nom: 'Lourds' },
  faucon: { m: 'faucon', n: 3, k: .56, v: 5.6, air: 5.4, arme: 'rafale', ecart: 1.6, nom: 'Chasseurs' },
  frelon: { m: 'frelon', n: 3, k: .62, v: 3.0, air: 4.4, arme: 'rafale', ecart: 1.8, nom: 'Canonnières' },
  valkyrie: { m: 'valkyrie', n: 1, k: 1.45, v: .62, air: 7.6, arme: 'rayon', c: 1.6, ecart: 4, nom: 'Croiseurs' },
  inf: { m: 'inf', n: 6, k: .24, v: 2.1, foulee: 1.22, p: 5.2, y: .15, arme: 'fusil', ecart: .52, nom: 'Infanterie', vif: 1 },
  gru: { m: 'gru', n: 8, k: .30, v: 3.7, foulee: .94, y: .13, arme: 'griffe', ecart: .60, nom: 'Grouillants', vif: 1, melee: 1 },
  cra: { m: 'cra', n: 5, k: .42, v: 2.2, foulee: .73, p: 5.4, y: .30, arme: 'acide', ecart: .90, nom: 'Cracheurs', vif: 1 },
  beh: { m: 'beh', n: 2, k: .66, v: 1.7, foulee: .75, y: .50, arme: 'griffe', c: 1, ecart: 1.8, nom: 'Béhémoths', vif: 1, melee: 1 },
  ail: { m: 'ail', n: 4, k: .44, v: 3.4, air: 3.3, y: 0, arme: 'acide', ecart: 1.25, nom: 'Ailés', vif: 1 },
  aig: { m: 'aig', n: 1, k: .95, fixe: 1, y: 1.15, arme: 'dard', nom: 'Aiguillons', vif: 1 },
  spo: { m: 'spo', n: 1, k: .95, fixe: 1, y: 1.05, arme: 'acide', nom: 'Sporuleurs', vif: 1 },
  tour: { m: 'tourelle', n: 1, k: .40, fixe: 1, y: .27, arme: 'obus', c: 1, nom: 'Tourelles' },
};
/** Les structures : modèle, taille, rayon des murs (personne n'y entre ni n'en sort), hauteur visée, replat du terrain, ech : taille
 * des troupes devant elles (une ville n'a pas la taille d'un char), enf : enfoncement, pour qu'elle soit posée au sol. */
export const STRUCTURES = {
  colonie: { m: 'colonie', k: 5.3, r: 6.0, h: 2.7, replat: { r: 6.9, bord: 4.5 }, bouclier: 6.75, nom: 'Base', a: -1.9, ech: .70, enf: .108 },
  ruche: { m: 'ruche', k: 2.5, r: 3.5, h: 2.4, replat: { r: 4.2, bord: 5 }, nom: 'Couvée', a: Math.PI, ech: .82, enf: .01 },
  bastion: { m: 'bastion', k: 4.7, r: 6.1, h: 3.1, replat: { r: 6.8, bord: 5 }, bouclier: 6.9, nom: 'Bastion', a: 0, ech: .70, enf: .015 },
  metropole: { m: 'metropole', k: 6.0, r: 8.9, h: 4.6, replat: { r: 10, bord: 6 }, bouclier: 10.1, nom: 'Métropole', a: 0, ech: .58, enf: .01 },
  capitale: { m: 'capitale', k: 5.6, r: 9.6, h: 6.0, replat: { r: 10.4, bord: 6 }, bouclier: 10.8, nom: 'Capitale', a: 0, ech: .58, enf: .01 },
};
const TIR = { A: [2.2, 5.2, 9.5], D: [10, 3.2, 1.2] }, lisse = (a, b, x) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };
const angle = (d) => { d = (d + Math.PI) % (2 * Math.PI); return (d < 0 ? d + 2 * Math.PI : d) - Math.PI; };
export const mat = (x, y, z, a, k, tang = 0, roul = 0, n) => { // lacet, tangage, roulis ; n : normale du sol
  const ca = Math.cos(a), sa = Math.sin(a); let fx = [ca, 0, -sa], up = [0, 1, 0];
  if (n) { up = n; const d = fx[0] * n[0] + fx[2] * n[2]; fx = norme([fx[0] - n[0] * d, -n[1] * d, fx[2] - n[2] * d]); }
  if (tang) { const c = Math.cos(tang), s = Math.sin(tang), f2 = fx.map((v, i) => v * c + up[i] * s); up = up.map((v, i) => v * c - fx[i] * s); fx = f2; }
  let sz = [fx[1] * up[2] - fx[2] * up[1], fx[2] * up[0] - fx[0] * up[2], fx[0] * up[1] - fx[1] * up[0]];
  if (roul) { const c = Math.cos(roul), s = Math.sin(roul), u2 = up.map((v, i) => v * c + sz[i] * s); sz = sz.map((v, i) => v * c - up[i] * s); up = u2; }
  return [fx[0] * k, up[0] * k, sz[0] * k, x, fx[1] * k, up[1] * k, sz[1] * k, y, fx[2] * k, up[2] * k, sz[2] * k, z];
};
const pt = (M, p) => [M[0] * p[0] + M[1] * p[1] + M[2] * p[2] + M[3], M[4] * p[0] + M[5] * p[1] + M[6] * p[2] + M[7], M[8] * p[0] + M[9] * p[1] + M[10] * p[2] + M[11]];

export class Bataille {
  constructor(moteur, sol, eff, R, son) {
    this.m = moteur; this.sol = sol; this.e = eff; this.R = R; this.son = son; this.r = hasard(R.graine || 7); this.t = 0; this.n = R.salves.length; this.INTRO = 6.2; this.SAL = Math.min(5, Math.max(2.9, 38 / Math.max(1, this.n))); this.fin = this.INTRO + this.n * this.SAL; this.tirs = []; this.traces = [];
    this.air = R.unites.some((u) => GENRES[u.type]?.air); this.s = null;
    const nomS = R.base ? R.structure || 'colonie' : R.unites.some((u) => u.type === 'ruche') ? 'ruche' : null;
    this.cx = 9; this.cz = -.5; sol.formes = [];
    if (nomS) { const d = STRUCTURES[nomS], cx = 5 + d.r * .9; this.cx = cx; const y = sol.forme({ x: cx, z: this.cz, ...d.replat, mur: nomS === 'ruche' ? 0 : d.r * (nomS === 'colonie' ? .955 : .985) }); this.s = { ...d, genre: nomS, x: cx, z: this.cz, y: y - d.enf * d.k, y0: y, sante: 1, tombe: 0, i: R.unites.findIndex((u) => u.camp === 'D' && (u.type === 'bat' || u.type === 'ruche')), coups: new Float32Array(48), nc: 0 }; if (R.bouclier && R.bouclier[0] > 0) this.s.dome = { force: R.bouclier[0], tombe: 0, tt: 0 }; else if (!d.bouclier) this.s.bouclier = 0; }
    this.ech = this.s ? this.s.ech : 1; eff.ech = .45 + .55 * this.ech; this.unites = []; this.cadre();
  }
  h(x, z) { return this.sol.h(x, z); }
  cadre() {
    const { R, r } = this, s = this.s, L = { A: [], D: [] };
    // un exemplaire vaut une part de l'unité : la part grossit quand l'armée est immense, pour que l'image reste lisible et fluide
    const poids = { A: 0, D: 0 }; for (const u of R.unites) poids[u.camp] += (GENRES[u.type] || GENRES.gru).n || 0; const part = { A: Math.min(1, 190 / poids.A), D: Math.min(1, 190 / poids.D) }; this.poids = poids;
    R.unites.forEach((u, i) => { if (u.type === 'bat' || u.type === 'ruche') return; let g = GENRES[u.type] || GENRES.gru; if (part[u.camp] < 1) g = { ...g, n: Math.max(1, Math.round(g.n * part[u.camp])) }; const q = this.ech; if (q < 1) g = { ...g, k: g.k * q, y: g.y * q, ecart: g.ecart * q, p: g.p && g.p * (.4 + .6 * q), v: g.foulee || g.air ? g.v : g.v * (.35 + .65 * q) }; if (g.foulee) { g = { ...g, pasv: g.foulee * g.k }; g.v *= g.pasv; } const o = { i, camp: u.camp, type: u.type, g, hv: 1, membres: [] }; this.unites[i] = o; L[u.camp].push(o); });
    // les tourelles et les tours de l'Essaim entourent leur structure
    const fixes = L.D.filter((u) => u.g.fixe), mob = { A: L.A.filter((u) => !u.g.fixe), D: L.D.filter((u) => !u.g.fixe) };
    const can = this.m.modeles[s?.m]?.canons; this.libres = [];
    fixes.forEach((u, j) => { const n = fixes.length; let p, a = Math.PI, k = u.g.k; if (s && can && can.length) { const c = can[(can.length - Math.floor(can.length / 2) + (j % 2 ? -((j + 1) >> 1) : j >> 1) + can.length * 4) % can.length]; k = c[3] * s.k * .82 * (j >= can.length ? .8 : 1); const q = j >= can.length ? .82 : 1; p = [s.x + c[0] * s.k * q, s.y + c[1] * s.k, s.z + c[2] * s.k * q]; a = -Math.atan2(c[2], c[0]); } else { const A = Math.PI + (n > 1 ? (j / (n - 1) - .5) * 3.7 : 0), d = (s ? s.r : 3) * (u.g.vif ? 1.30 : s.genre === 'colonie' ? .90 : 1.1); p = [s.x + Math.cos(A) * d, 0, s.z + Math.sin(A) * d]; p[1] = u.g.vif ? this.h(p[0], p[2]) - .06 : s.genre === 'colonie' ? s.y + .17 * s.k : this.h(p[0], p[2]); a = -A; } u.membres = [{ u, x: p[0], y: p[1], z: p[2], a, k, vis: 0, t: 0, pi: .08, rec: 0, ph: r() * 9, fixe: 1 }]; });
    if (s && can) can.forEach((c, j) => { if (!fixes.some((u) => Math.hypot(u.membres[0].x - s.x - c[0] * s.k, u.membres[0].z - s.z - c[2] * s.k) < .1)) this.libres.push({ x: s.x + c[0] * s.k, y: s.y + c[1] * s.k, z: s.z + c[2] * s.k, a: -Math.atan2(c[2], c[0]), k: c[3] * s.k * .82, t: 0, pi: .06, rec: 0, ph: j, prochain: 1 + r() * 3 }); });
    // les postes. L'assaillant vient de la gauche ; la garnison est déjà en ligne devant ses murs, jamais dedans
    const q = this.ech, mur = s ? Math.max(s.r + .7, s.dome ? s.bouclier + .55 : 0) : 0;
    // peu de monde : on se bat de près ; beaucoup de monde : des rangs, plus larges et plus profonds
    const serre = s ? 1 : .60 + .40 * Math.min(1, (poids.A + poids.D - 2) / 34), diam = (g) => g.ecart * (g.vif && g.m !== 'inf' ? 1.05 * Math.sqrt(g.n) + .75 : 1.2 * Math.ceil(Math.sqrt(g.n)) + .35);
    for (const camp of ['A', 'D']) {
      const M = mob[camp], sol_ = M.filter((u) => !u.g.air), air = M.filter((u) => u.g.air), sens = camp === 'A' ? 1 : -1, but = s ? s.x - mur : 0, arc = s && camp === 'D';
      const rang = (u) => (u.g.melee ? 0 : u.type === 'inf' ? 1 : 2), file = sol_.slice().sort((a, b) => rang(a) - rang(b)), somme = file.reduce((t, u) => t + diam(u.g), 0), lmax = Math.min(arc ? 2.5 * mur : 21, Math.max(4, 3.4 + Math.sqrt(somme) * 2.0 * (s ? .6 + .4 * q : 1))), rangees = [];
      for (const u of file) { const d = diam(u.g); let l = rangees[rangees.length - 1]; if (!l || l.t + d > lmax || (rang(l.L[0]) !== rang(u) && l.t > lmax * .42)) rangees.push((l = { L: [], t: 0, p: 0 })); l.L.push(u); l.t += d; l.p = Math.max(l.p, u.g.ecart * Math.sqrt(u.g.n) * 1.05 + .25 * q); }
      let prof = 0, j = 0;
      rangees.forEach((l, nr) => { const jeu = Math.min(l.L.length > 1 ? .9 * q : 0, (lmax - l.t) / Math.max(1, l.L.length - 1)), large = l.t + jeu * (l.L.length - 1), portee = Math.min(...l.L.map((u) => (u.g.melee ? 2.6 : u.g.p || 6))); let z0 = -large / 2 + (nr % 2 ? .3 : 0) * l.t / l.L.length; if (nr) prof += (rangees[nr - 1].p + l.p) / 2;
        const devant = s ? (arc ? 0 : Math.max(portee, (rangees[0].porte ??= portee) + prof)) : (rang(l.L[0]) ? 3.6 : 1.4) * serre + prof; if (!s && nr && prof < devant - 3.6 * serre) prof = devant - 3.6 * serre;
        for (const u of l.L) { const g = u.g, d = diam(g), w = z0 + d / 2; z0 += d + jeu; let dep, ax = 0;
          if (arc) { const R0 = mur + (g.melee ? 1.9 : .55 + (rang(u) === 1 ? .5 : 0)) * (g.vif ? 1 : 1.25) + prof, A = Math.PI + w / R0 + (file.length === 1 ? .16 : 0); u.poste = [s.x + Math.cos(A) * R0, s.z + Math.sin(A) * R0]; dep = [s.x + Math.cos(A) * (R0 - .1), s.z + Math.sin(A) * (R0 - .1)]; ax = Math.PI; if (g.melee) { const e = w < 0 ? .5 : -.5; dep = [s.x + Math.cos(A + e) * (mur + .9 + prof), s.z + Math.sin(A + e) * (mur + .9 + prof)]; } }
          else { const front = s ? but - devant : -sens * devant, z = this.cz + w; u.poste = [front, z]; dep = [front - sens * Math.min(9, g.v * (g.vif ? 4.6 : 5.2) + .8) * serre, z * 1.04]; }
          this.membres(u, dep, sens, ax, j++); } });
      // en l'air : les croiseurs en ligne puis en étages, les chasseurs en essaims décalés
      const vk = air.filter((u) => u.g.m === 'valkyrie'), ch = air.filter((u) => u.g.m !== 'valkyrie');
      air.forEach((u) => { const g = u.g, G = g.m === 'valkyrie', L = G ? vk : ch, i = L.indexOf(u), pr = G ? 4 : 5, et = Math.floor(i / pr), nl = Math.min(pr, L.length - et * pr), w = nl > 1 ? (i % pr) / (nl - 1) - .5 : 0, ec = Math.min(G ? 15 : 14, (G ? 5.4 : 3.6) * (nl - 1)), x0 = s ? (camp === 'A' ? s.x - mur - (G ? 5.6 : 6.5) * (.5 + .5 * q) : s.x - (G ? 1 : 3)) : -sens * (G ? 8.2 : 6.5) * serre, z = this.cz + (nl > 1 ? w * ec : G ? (camp === 'A' ? -2.6 : 2.6) : 0) + (et % 2 ? ec / (2 * nl) : 0), hs = this.h(0, 0) + (s ? s.h * (G ? .75 : .45) : 0);
        for (let k = 0; k < g.n; k++) { const v = Math.floor((k + 1) / 2) * (k % 2 ? 1 : -1), e = { u, air: 1, a: 0, t: 0, pi: .05, rec: 0, ph: r() * 16, res: r() * 12, sort: r(), tj: .9 + r() * .2, prochain: r() * 2, k: g.k * (g.vif ? .88 + r() * .26 : 1), rl: 0, dir: [sens, 0, 0], y: hs + g.air * (s ? .55 + .45 * q : 1) * (.55 + .45 * serre) + (G ? (i % 2) * .9 + et * 1.5 : (r() - .5) * 1.2 + (et % 3) * .8) };
          e.px = x0 - sens * (Math.abs(v) * g.ecart * .8 + et * (G ? 3.6 : 2.0)) + (G ? sens * (i % 2) * 1.6 : 0); e.x = e.px - sens * (G ? 4.5 : g.v * 3.4) * (.5 + .5 * serre); e.z = z + v * g.ecart * .8; e.ox = e.oz = 0; u.membres.push(e); } });
    }
    this.tous = this.unites.filter(Boolean).flatMap((u) => u.membres); this.mobiles = this.tous.filter((e) => !e.fixe);
    if (s) { const L = this.mobiles.filter((e) => e.u.camp === 'A' && e.u.g.melee).sort((a, b) => a.z - b.z); let R = 0, i = 0; while (i < L.length) { const l = []; let arc = 0; while (i < L.length && arc < 2.5) { l.push(L[i]); arc += (L[i].k * 1.55) / (s.r + R); i++; } let a = Math.PI + arc / 2; for (const e of l) { a -= (e.k * .775) / (s.r + R); e.place = [a, R]; a -= (e.k * .775) / (s.r + R); } R += Math.max(...l.map((e) => e.k)) * 1.9; } }
    this.mele2 = this.unites.some((u) => u && u.camp === 'A' && u.g.vif && u.type !== 'inf') && this.unites.some((u) => u && u.camp === 'D' && u.g.vif && u.type !== 'inf');
    this.prepare();
  }
  /** Les exemplaires d'une unité, groupés autour de son point de départ. */
  membres(u, dep, sens, ax, j) { const g = u.g, r = this.r, s = this.s, rn = Math.ceil(Math.sqrt(g.n)); for (let k = 0; k < g.n; k++) { const a = k * 2.4 + j, d = g.ecart * Math.sqrt(k) * .92; let ox = Math.cos(a) * d, oz = Math.sin(a) * d * 1.1; if (ax) { ox = -Math.floor(k / 3) * g.ecart * .7; oz = ((k % 3) - 1) * g.ecart * 1.15; if (g.n < 3) oz = (k - (g.n - 1) / 2) * g.ecart * 1.15; const A = Math.atan2(u.poste[1] - s.z, u.poste[0] - s.x), c = Math.cos(A), e = Math.sin(A); [ox, oz] = [-ox * c - oz * e, -ox * e + oz * c]; } else if (g.m === 'inf' || !g.vif) { const l = Math.min(rn, g.n - Math.floor(k / rn) * rn); ox = -sens * Math.floor(k / rn) * g.ecart * 1.1; oz = ((k % rn) - (l - 1) / 2) * g.ecart * 1.2; }
      ox += (r() - .5) * g.ecart * .3; oz += (r() - .5) * g.ecart * .3; u.membres.push({ u, x: dep[0] + ox, z: dep[1] + oz, ox, oz, a: Math.atan2(0, sens), vit: 0, t: 0, pi: .05, rec: 0, roue: 0, ph: r(), res: r() * 10, sort: r(), tj: .9 + r() * .2, vis: 0, prochain: r() * 2, bouge: 0, marche: 0, tra: r() * .05, k: g.k * (g.vif ? .90 + r() * .22 : 1) }); } }
  /** Là où ça se touche : l'assaillant au sol le plus avancé (on le garde tant qu'il vit) et ceux qui l'entourent. */
  front() { const s = this.s, L = this.mobiles.filter((e) => e.u.camp === 'A' && !e.mort && !e.air); if (!L.length) return null; const dis = (e) => { if (s) return Math.hypot(e.x - s.x, e.z - s.z); const o = this.proche(e, 'D'); return o ? Math.hypot(o.x - e.x, o.z - e.z) : -e.x; }; let f = this.fr; if (!f || f.mort || this.t - this.frT > 2.6) { f = L.map((e) => [dis(e), e]).sort((a, b) => a[0] - b[0])[0][1]; this.fr = f; this.frT = this.t; } let x = 0, z = 0, n = 0; for (const e of L) if (Math.hypot(e.x - f.x, e.z - f.z) < 2.6) { x += e.x; z += e.z; n++; } x /= n; z /= n; return [x, this.h(x, z), z, n]; }
  /** Ce qui est encore debout et en vue : milieu et demi-étendues, pour que la caméra embrasse un duel comme une marée. */
  etendue() { let a = 1e9, b = -1e9, c = 1e9, d = -1e9, h = 0, n = 0; for (const e of this.mobiles) if (!e.mort || (e.air && !e.pose)) { a = Math.min(a, e.x - e.k); b = Math.max(b, e.x + e.k); c = Math.min(c, e.z - e.k); d = Math.max(d, e.z + e.k); if (e.air) h = Math.max(h, e.y); n++; } const s = this.s; if (s) { a = Math.min(a, s.x - s.r); b = Math.max(b, s.x + s.r * .8); c = Math.min(c, s.z - s.r); d = Math.max(d, s.z + s.r); h = Math.max(h, s.y + s.h); } if (!n && !s) return this.derE || { x: 0, z: 0, dx: 6, dz: 4, h: 0 }; return (this.derE = { x: (a + b) / 2, z: (c + d) / 2, dx: (b - a) / 2, dz: (d - c) / 2, h }); }
  /** Les tirs du moteur du jeu, étalés sur chaque salve. */
  prepare() {
    const { R, r } = this; this.plan = [];
    R.salves.forEach((S, k) => { const n = S.length; let d = R.bouclier ? R.bouclier[k] : 0; const d1 = R.bouclier ? R.bouclier[k + 1] : 0; S.forEach((x, i) => { const u = R.unites[x.de], t = this.INTRO + (k + .05 + .78 * ((i + r() * .7) / n)) * this.SAL; this.plan.push({ t, de: x.de, vers: x.vers, ok: x.touche, k, dome: d > 0 && (i / n) < (d1 > 0 ? 1 : .8), u }); }); });
    this.plan.sort((a, b) => a.t - b.t); this.ip = 0;
  }
  salve() { return Math.min(this.n - 1, Math.max(0, Math.floor((this.t - this.INTRO) / this.SAL))); }
  /** La santé d'une suite de valeurs par salve, à l'instant présent. */
  val(f) { const q = Math.max(0, (this.t - this.INTRO) / this.SAL), k = Math.min(this.n - 1, Math.floor(q)), p = q >= this.n ? 1 : lisse(.18, .95, q - k); return f(k) + (f(k + 1) - f(k)) * p; }
  vivants(u) { return u.membres.filter((e) => !e.mort); }
  pas(dt) {
    this.t += dt; const { e: E, s, t } = this;
    const pret = t < this.INTRO, fini = t >= this.fin;
    // santés
    for (const u of this.unites) { if (!u) continue; u.hv = this.val((k) => this.R.sante[k][u.i]); if (u.g.fixe && s && s.genre !== 'ruche' && s.sante <= 0) u.hv = 0; const n = u.membres.length, v = this.vivants(u), doit = u.hv <= .002 ? 0 : Math.max(1, Math.ceil(u.hv * n - .25)); while (v.length > doit) this.tue(v.splice((this.r() * v.length) | 0, 1)[0]); }
    if (s) { const f = this.R.sante_base || this.R.santeBase; s.sante = f ? this.val((k) => f[k]) : s.i >= 0 ? this.val((k) => this.R.sante[k][s.i]) : 1; if (s.dome) { const a = s.dome.force; s.dome.force = this.val((k) => this.R.bouclier[k]); if (a > 0 && s.dome.force <= .001 && !s.dome.tt) { s.dome.tt = t; E.secousse = 1; E.flash = .5; this.son('explosion'); this.moment = { t, p: [s.x, s.y + s.h, s.z], genre: 'dome' }; } } if (s.sante <= .001 && !s.tombe) { s.tombe = t; this.moment = { t, p: [s.x, s.y + s.h, s.z], genre: 'chute' }; this.effondre(); } for (let i = 0; i < 12; i++) { const c = i * 4 + 3; if (s.coups[c] > 0) { s.coups[c] += dt * 1.25; if (s.coups[c] > 1) s.coups[c] = 0; } } this.incendies(dt); }
    while (this.ip < this.plan.length && this.plan[this.ip].t <= t) this.tire(this.plan[this.ip++]);
    this.bouge(dt, pret, fini); if (!fini && t > this.INTRO - .6) this.ambiance(dt);
    for (const p of this.tirs) this.vole(p, dt); this.tirs = this.tirs.filter((p) => !p.fini);
    this.vie(dt); E.pas(dt);
  }
  /** Le lieu vit sans la bataille : poussière que le vent traîne, spores, haleine de la couvée. */
  vie(dt) { const { s, e: E, r } = this; if (r() < dt * 5) { const x = (r() - .5) * 34, z = (r() - .5) * 24 + 1; if (!(s && Math.hypot(x - s.x, z - s.z) < s.r + 1)) E.a({ k: 2, co: 1, p: [x, this.h(x, z) + .10, z], v: [.9 + r() * .7, .04, .12], f: .15, s0: .35, s1: 1.7 + r(), c: E.sable, al: .10, vie: 3.4, t: 0 }); }
    if (s?.genre === 'ruche' && !s.tombe) { if (r() < dt * 7) { const a = r() * 6.283, d = s.r * (.7 + r() * 1.7), x = s.x + Math.cos(a) * d, z = s.z + Math.sin(a) * d; E.a({ k: 0, p: [x, this.h(x, z) + .1 + r() * .6, z], v: [.18, .10 + r() * .18, (r() - .5) * .2], f: .3, s0: .025, s1: .018, c: [2.4, .75, .5], al: 1, vie: 4.5, t: 0 }); } if (r() < dt * 3.4) { const a = 1.25 + Math.floor(r() * 7) * .63 + s.a, d = s.k * .52; E.a({ k: 2, co: 1, p: [s.x + Math.cos(-a) * d, s.y + s.k * 1.08, s.z + Math.sin(-a) * d], v: [.16, .42, 0], f: .3, s0: .12, s1: .9, c: [.62, .42, .40], al: .30, vie: 3.6, t: 0 }); } } }
  tue(e) {
    const E = this.e, g = e.u.g; e.mort = this.t; e.tr = this.r() * 6; e.cote = this.r() < .5 ? -1 : 1; const y = e.air ? e.y : e.fixe ? e.y : this.h(e.x, e.z), p = [e.x, y + (g.y || 0), e.z];
    if (e.air && g.vif) { E.ichor(p, .4); e.vy = .3; } else if (e.air) { E.explose(p, g.m === 'valkyrie' ? 1.5 : .5, { sol: 0 }); e.vy = .4; this.son('explosion'); }
    else if (g.vif) { this.m.marque(e.x, e.z, this.r() * 6, this.r() * 9, e.k * 1.1, e.k * .85, 2, .95); E.ichor(p, .15 + e.k * .5); if (g.m === 'beh' || g.fixe) { E.explose([p[0], y + .1, p[2]], .35, { noir: 0 }); E.ichor(p, .7); } }
    else { E.explose([p[0], y + .15, p[2]], g.m === 'ravageur' ? .95 : .72); this.son('explosion'); e.feu = 1; }
    if (!this.moment || this.t - this.moment.t > 3) this.moment = { t: this.t, p, genre: 'mort', e };
  }
  effondre() { const { s, e: E } = this; this.son('explosion'); E.flash = .9; E.secousse = 1; const n = s.r > 6 ? 16 : 8; for (let i = 0; i < n; i++) { const a = this.r() * 6.28, d = s.r * .7 * Math.sqrt(this.r()); (this.file ||= []).push({ t: this.t + i * (2.6 / n), p: [s.x + Math.cos(a) * d, s.y + this.r() * s.h * .8, s.z + Math.sin(a) * d], r: (s.r > 6 ? 1.5 : 1) * (.7 + this.r() * .7) }); } for (let i = 0; i < 46; i++) { const a = (i / 46) * 6.283, d = s.r * .8; E.a({ k: 2, co: 1, p: [s.x + Math.cos(a) * d, s.y + .3, s.z + Math.sin(a) * d], v: [Math.cos(a) * 3.4, .5 + this.r() * .6, Math.sin(a) * 3.4], f: .9, s0: 1.2, s1: 3.4 + this.r() * 2, c: s.genre === 'ruche' ? [.8, .55, .6] : [.95, .86, .76], al: .5, vie: 4 + this.r() * 3, t: -this.r() * .6 }); } }
  incendies(dt) {
    const { s, e: E } = this; if (this.file) this.file = this.file.filter((f) => { if (f.t > this.t) return true; E.explose(f.p, f.r, { sol: 0 }); this.son('explosion'); return false; });
    const mal = 1 - s.sante; if (mal < .12) return; if (!s.foyers) { const r = hasard(31); s.foyers = Array.from({ length: s.r > 6 ? 11 : 6 }, (_, i) => { const a = Math.PI + (r() - .5) * 3.6, d = s.r * (.25 + r() * .55); return { x: s.x + Math.cos(a) * d, z: s.z + Math.sin(a) * d, y: s.y + s.h * (.12 + r() * .42), seuil: .12 + .8 * (i / (s.r > 6 ? 11 : 6)) }; }); }
    for (const f of s.foyers) { if (mal < f.seuil) continue; const k = s.r > 6 ? 1.35 : .85, y = f.y - (s.tombe ? Math.min(1, (this.t - s.tombe) / 3) * (f.y - s.y) * .5 : 0); if (this.r() < dt * 3.2) E.fumee([f.x, y + .2, f.z], .5 * k, 1, 1, 1.25, 5.5, .5); if (this.r() < dt * 7) E.a({ k: 2, co: 0, p: [f.x + (this.r() - .5) * .3, y, f.z + (this.r() - .5) * .3], v: [.15, .9, 0], f: .5, s0: .16 * k, s1: .5 * k, c: [.6, .55, .5], al: .95, vie: .9, t: .16 }); if (this.r() < dt * 5) E.lumiere([f.x, y + .4, f.z], 3.4 * k, [7, 2.8, .6], .35); if (this.r() < dt * 4) E.etincelles([f.x, y, f.z], 1, 1.3, [9, 3.6, .8], .009, 1.6); }
  }
  bouge(dt, pret, fini) {
    const { s, t } = this, L = this.mobiles, k = this.salve(), E = this.e, q = pret ? 0 : t - this.INTRO;
    if (!pret && this.kc !== k) { this.kc = k; for (const x of this.R.salves[k] || []) { const u = this.unites[x.de]; const c = u && u.g.melee && u.cible !== undefined && this.unites[u.cible]; if (u && !(c && c.hv > 0 && !c.g.fixe)) u.cible = x.vers; } /* au corps à corps, on ne lâche pas sa proie */ }
    for (const e of L) {
      const u = e.u, g = u.g; if (e.air) { this.volAir(e, dt, pret, fini); continue; }
      if (e.mort) { if (e.feu && this.r() < dt * 5) E.fumee([e.x, this.h(e.x, e.z) + .3, e.z], .26, 1, 1, 1.1, 3.2, .5); if (e.feu && t - e.mort < 9 && this.r() < dt * 8) E.a({ k: 2, co: 0, p: [e.x, this.h(e.x, e.z) + .28, e.z], v: [.1, .7, 0], f: .6, s0: .10, s1: .34, c: [.6, .55, .5], al: .95, vie: .75, t: .14 }); continue; }
      // le but : son poste, puis l'ennemi qu'il vise (corps à corps). Rien ici ne varie d'une image à l'autre sans raison : on marche ou on tient
      let bx = u.poste[0] + e.ox, bz = u.poste[1] + e.oz, vm = g.v * e.tj, arr = g.vif ? .05 : .16, seuil = g.vif ? .30 + e.sort * .2 : .7;
      const c = u.cible !== undefined ? this.unites[u.cible] : null, cv = c && c.membres.find((m) => !m.mort), S_A = s && u.camp === 'A';
      if (!g.melee) { if (!(s && u.camp === 'D')) bx += (u.camp === 'A' ? 1 : -1) * Math.min(2, Math.floor((q / this.SAL + (u.i % 2)) / 2)) * (S_A ? .8 : .7); } // par bonds, une unité sur deux
      else if (q > 0 || S_A) {
        if (cv && !cv.air && !(cv.fixe && s && s.genre !== 'ruche') && Math.hypot(cv.x - e.x, cv.z - e.z) < (S_A ? 3.2 : 30)) { const V = c.membres.filter((y) => !y.mort), m = e.proie && !e.proie.mort && V.includes(e.proie) ? e.proie : V[u.membres.indexOf(e) % V.length], d = (e.k + m.k) * .62, a = (e.proie === m ? e.prise : (e.proie = m, e.prise = Math.atan2(e.z - m.z, e.x - m.x) + (e.sort - .5) * .5)); bx = m.x + Math.cos(a) * d; bz = m.z + Math.sin(a) * d; }
        else if (cv && cv.air && !s) { bx = cv.x + Math.cos(e.sort * 6.28) * 1.6 + e.ox * .5; bz = cv.z + Math.sin(e.sort * 6.28) * 1.6 + e.oz * .5; if (Math.hypot(bx - e.x, bz - e.z) < 2.6) { bx = e.x; bz = e.z; } bx = Math.max(-16, Math.min(16, bx)); bz = Math.max(-11, Math.min(11, bz)); }
        else if (e.place) { const R = (s.dome && !s.dome.tt ? s.bouclier : s.r) + e.k * .95 + e.place[1]; bx = s.x + Math.cos(e.place[0]) * R; bz = s.z + Math.sin(e.place[0]) * R; }
      }
      if (fini) { bx = e.x; bz = e.z; }
      const dx = bx - e.x, dz = bz - e.z, d = Math.hypot(dx, dz); e.bouge = t > (e.pause || 0) && d > (e.bouge ? arr : seuil) ? 1 : 0; if (e.bouge && g.melee && e.proie && !e.proie.mort && Math.hypot(e.proie.x - e.x, e.proie.z - e.z) < (e.k + e.proie.k) * .72) e.bouge = 0;
      let wx = 0, wz = 0, av = 0; if (e.bouge) { av = Math.min(vm, d * (g.vif ? 3 : 1.0) + .06); wx = dx / d; wz = dz / d;
        for (const o of L) { if (o === e || o === e.proie || o.air || (o.mort && (o.u.g.vif || t - o.mort > 30))) continue; const X = e.x - o.x, Z = e.z - o.z, ra = (e.k * (g.vif ? .62 : 1.15) + o.k * (o.u.g.vif ? .62 : 1.15)) * (g.m === 'inf' ? .8 : 1); if (Math.abs(X) > ra || Math.abs(Z) > ra) continue; const l = Math.hypot(X, Z) || .01; if (l < ra) { const f = ((ra - l) / ra) * 1.6; wx += (X / l) * f; wz += (Z / l) * f; } }
        if (s) { const X = e.x - s.x, Z = e.z - s.z, l = Math.hypot(X, Z) || 1, m = s.r + e.k * .6 + .5; if (l < m) { const f = (m - l) * 2.2; wx += (X / l) * f; wz += (Z / l) * f; } }
        if (wx * dx + wz * dz < .3 * d) { e.bouge = 0; av = 0; e.pause = t + .7 + e.sort; } } // la place est prise : on attend, sans piétiner
      const ci = this.vise(e, cv), va = e.bouge ? Math.atan2(-wz, wx) : g.vif && ci ? Math.atan2(-(ci[2] - e.z), ci[0] - e.x) : e.a; let da = angle(va - e.a); if (!e.bouge && Math.abs(da) < (e.tourne ? .04 : .35)) { da = 0; e.tourne = 0; } else if (!e.bouge) e.tourne = 1;
      const vr = g.vif ? (g.m === 'beh' ? 1.8 : 3.6) : 1.1, tr = Math.max(-vr * dt, Math.min(vr * dt, da * Math.min(1, dt * 6))); e.a += tr;
      const cible = av * Math.max(0, Math.cos(da)) ** 2; e.vit += Math.max(-dt * (g.vif ? 5 : 1.6), Math.min(dt * (g.vif ? 4 : 1.1), cible - e.vit)); if (e.vit < .004) e.vit = 0; e.x += Math.cos(e.a) * e.vit * dt; e.z -= Math.sin(e.a) * e.vit * dt;
      if (s) { const X = e.x - s.x, Z = e.z - s.z, l = Math.hypot(X, Z) || 1, m = s.r + e.k * .45; if (l < m) { e.x = s.x + (X / l) * m; e.z = s.z + (Z / l) * m; } }
      if (g.vif) { const pas = (e.vit * dt + Math.abs(tr) * e.k * .35) / (g.foulee * e.k), en = e.vit > .03 || (e.tourne && Math.abs(tr) > dt * .3); e.ph = (e.ph + pas) % 1; e.marche += ((en ? 1 : 0) - e.marche) * Math.min(1, dt * 9); e.res += dt * (g.m === 'gru' ? 4.6 : 3.4); } else e.roue += (e.vit * dt) / ((this.m.modeles[g.m].roues || .12) * e.k);
      if (ci && !g.vif) { const a = angle(Math.atan2(-(ci[2] - e.z), ci[0] - e.x) - e.a - e.t); e.t += Math.max(-1.2 * dt, Math.min(1.2 * dt, a * Math.min(1, dt * 5))); const l = Math.hypot(ci[0] - e.x, ci[2] - e.z); e.pi += (Math.min(.5, Math.atan2(ci[1] - this.h(e.x, e.z) - .3, l) + .03) - e.pi) * Math.min(1, dt * 2); }
      e.rec *= Math.exp(-dt * 6); if (e.vit > .03) this.marque(e, dt);
      if (e.vit > .25 && this.r() < dt * e.vit * (g.vif ? (g.m === 'beh' ? 3.4 : .7) : 5)) { const b = e.k * (g.vif ? .5 : 1); E.poussiere([e.x - Math.cos(e.a) * b, this.h(e.x, e.z), e.z + Math.sin(e.a) * b + (this.r() - .5) * .3 * this.ech], g.vif ? .10 + e.k * .2 : .28 * this.ech, .24); }
    }
    for (const e of [...this.libres, ...this.tous.filter((o) => o.fixe)]) { e.rec *= Math.exp(-dt * 6); e.ph += dt * 2; if (e.u?.g.vif || e.mort) continue; const c = this.proche(e, 'A'); if (c) { const a = angle(Math.atan2(-(c.z - e.z), c.x - e.x) - e.a - e.t); e.t += Math.max(-1.4 * dt, Math.min(1.4 * dt, a)); const l = Math.hypot(c.x - e.x, c.z - e.z), y = c.air ? c.y : this.h(c.x, c.z) + .2; e.pi += (Math.atan2(y - e.y - .3, l) - e.pi) * Math.min(1, dt * 2); } }
  }
  /** Chenilles, roues et pas restent dans le sol. */
  marque(e, dt) { const g = e.u.g, m = this.m, k = e.k, c = Math.cos(e.a), n = Math.sin(e.a), pas = g.vif ? 0 : g.m === 'char' ? .055 : .075; e.tra = (e.tra || 0) + e.vit * dt; if (g.vif) { if (e.tra < g.foulee * k * .25) return; e.tra = 0; e.cp = (e.cp || 0) + 1; const l = g.m === 'beh' ? .42 : g.m === 'inf' ? .095 : .60, t = g.m === 'beh' ? .20 : g.m === 'inf' ? .062 : .045; for (const s of g.m === 'inf' ? [e.cp % 2 ? 1 : -1] : [1, -1]) { const w = s * l * k, x = ((e.cp % 3) - 1) * .22 * k; m.marque(e.x + c * x + n * w, e.z - n * x + c * w, e.a, 0, t * k * 1.4, t * k, 1, g.m === 'beh' ? .95 : .55); } return; }
    if (e.tra < pas) return; e.tra = 0; e.cp = (e.cp || 0) + 1; for (const s of [1, -1]) { const w = s * (g.m === 'char' ? .50 : .46) * k; m.marque(e.x + n * w, e.z + c * w, e.a, e.cp % 2 ? .3 : .6, pas * .55, (g.m === 'char' ? .125 : .085) * k, g.m === 'char' ? 0 : 3, .85); } }
  proche(e, camp) { let b = null, m = 1e9; for (const o of this.mobiles) if (o.u.camp === camp && !o.mort) { const d = (o.x - e.x) ** 2 + (o.z - e.z) ** 2; if (d < m) { m = d; b = o; } } return b; }
  vise(e, cv) { const s = this.s; if (cv && !(cv.fixe && s && s.genre !== 'ruche')) return [cv.x, cv.air ? cv.y : this.h(cv.x, cv.z) + cv.u.g.y, cv.z]; if (s && e.u.camp === 'A') return [s.x, s.y + s.h * .5, s.z]; const o = this.proche(e, e.u.camp === 'A' ? 'D' : 'A'); return o ? [o.x, o.air ? o.y : this.h(o.x, o.z) + (o.u.g.y || .2), o.z] : null; }
  /** Vol : les croiseurs glissent, les chasseurs virent, poursuivent et dégagent. */
  volAir(e, dt, pret, fini) {
    const g = e.u.g, E = this.e, sens = e.u.camp === 'A' ? 1 : -1, t = this.t;
    if (e.mort) { if (e.pose) { if (!g.vif && this.r() < dt * 4) E.fumee([e.x, e.y + .2, e.z], .4, 1, 1, 1.1, 4, .5); return; } e.vy -= dt * (g.m === 'valkyrie' ? .55 : 2.6); e.x += e.dir[0] * dt * g.v * .7; e.z += e.dir[2] * dt * g.v * .7; e.y += e.vy * dt; e.rl += dt * (g.m === 'valkyrie' ? .16 : 2.4) * e.cote; const y = this.h(e.x, e.z); for (let i = 0; i < (g.vif ? 0 : Math.max(1, Math.round(dt * 48))); i++) E.a({ k: 2, co: this.r() < .3 ? 0 : 2, p: [e.x - e.dir[0] * dt * g.v * .7 * this.r(), e.y - e.vy * dt * this.r(), e.z - e.dir[2] * dt * g.v * .7 * this.r()], v: [0, .2, 0], f: 1, s0: .2 * g.k + .08, s1: 1.1 * g.k, c: [.6, .56, .52], al: .7, vie: 1.5, t: .1 }); if (e.y < y + .1) { e.y = y + (g.m === 'valkyrie' ? .30 : .16) * e.k; e.pose = 1; e.rl = e.cote * (.18 + .25 * e.sort); e.dir = norme([e.dir[0], -.12, e.dir[2]]); if (g.vif) { E.ichor([e.x, y + .1, e.z], .5); this.m.marque(e.x, e.z, 0, e.sort, e.k, e.k, 2, .95); } else { E.explose([e.x, y + .2, e.z], g.m === 'valkyrie' ? 2.1 : 1.0); this.son('explosion'); } } return; }
    if (g.vif) e.res += dt * (13 + 5 * Math.max(-.5, e.dir[1])); let but, v = g.v * e.tj;
    if (g.m === 'valkyrie') { const X = pret ? e.px : e.px + sens * Math.min(this.s ? 1.6 : 3.0, (t - this.INTRO) * .10); but = [X, e.y, e.z]; const d = X - e.x; e.x += Math.max(-v * dt * 3.2, Math.min(v * dt * 3.2, d * dt * .6)); e.y += Math.sin(t * .5 + e.ph) * dt * .05; e.rl = Math.sin(t * .4 + e.ph) * .03; e.dir = norme([sens, 0, .10 * Math.sin(e.ph)]); e.rec *= Math.exp(-dt * 6); return; }
    const s = this.s, c = e.u.cible !== undefined ? this.unites[e.u.cible] : null, V = c && !(c.g.fixe && s && s.genre !== 'ruche') ? this.vivants(c) : []; let m = V.length ? V[e.u.membres.indexOf(e) % V.length] : this.proche(e, sens > 0 ? 'D' : 'A'); const toit = s ? s.y0 + Math.max(s.h * 1.5, s.dome && !s.dome.tt ? s.bouclier : 0) + .9 : 0; if (s && sens > 0 && (!m || (e.u.membres.indexOf(e) + e.u.i) % 2)) { const a = e.sort * 6.283; m = { x: s.x + Math.cos(a) * s.r * .5, y: toit - .4, z: s.z + Math.sin(a) * s.r * .5, air: 1, dir: [0, 0, 0] }; }
    if (pret || !m) but = [e.x + sens * 6, e.y, e.z]; else { const y = m.air ? m.y : this.h(m.x, m.z) + 2, l = Math.hypot(m.x - e.x, y - e.y, m.z - e.z); if (e.degage > 0) { e.degage -= dt; but = e.sortie; } else { but = [m.x + (m.air ? m.dir[0] * l * .25 : 0), y + .4, m.z]; if (l < 2.4) { e.degage = 1.5 + this.r() * 1.1; const a = this.r() * 6.283; e.sortie = [e.x + e.dir[0] * 6 + Math.cos(a) * 5, this.h(0, 0) + g.air + (this.r() - .3) * 3.2, e.z + e.dir[2] * 6 + Math.sin(a) * 6]; } } }
    let so = this.h(e.x, e.z); if (s) { const l = Math.hypot(e.x + e.dir[0] * 1.6 - s.x, e.z + e.dir[2] * 1.6 - s.z); if (l < s.r * 1.25) so = toit - 2; } const R0 = s ? s.r + 13 : 17; if (Math.hypot(e.x - (s ? s.x - 4 : 0), e.z) > R0 - 2.5) but = [s ? s.x - 5 : 0, but[1], 0]; const D = norme([but[0] - e.x, but[1] - e.y + (e.y < so + 2 ? 3 : 0), but[2] - e.z]), w = Math.min(1, dt * (pret ? .6 : 1.75)), av = Math.atan2(-e.dir[2], e.dir[0]); e.dir = norme([0, 1, 2].map((i) => e.dir[i] + (D[i] - e.dir[i]) * w)); const vir = angle(Math.atan2(-e.dir[2], e.dir[0]) - av) / dt; e.rl += (Math.max(-1.25, Math.min(1.25, -vir * .75)) - e.rl) * Math.min(1, dt * 4);
    e.x += e.dir[0] * v * dt; e.y += e.dir[1] * v * dt; e.z += e.dir[2] * v * dt; if (s && !s.tombe) { const X = e.x - s.x, Z = e.z - s.z, l = Math.hypot(X, Z) || .1, R1 = s.r * .62, H = s.y + (this.m.modeles[s.m].h || .7) * s.k + .4; if (l < R1 && e.y < H) { const f = Math.min(6, (R1 - l) * 5) * dt; e.x += (X / l) * f; e.z += (Z / l) * f; } } /* on contourne les flèches */ e.a = Math.atan2(-e.dir[2], e.dir[0]);
  }
  corps(e) { const g = e.u?.g; if (e.air) return mat(e.x, e.y, e.z, Math.atan2(-e.dir[2], e.dir[0]), e.k, Math.asin(Math.max(-1, Math.min(1, e.dir[1]))) * (e.u.g.m === 'frelon' && !e.mort ? .3 : 1), (e.rl || 0) * (e.u.g.m === 'frelon' && !e.mort ? .45 : 1)); if (e.fixe || !e.u) return mat(e.x, e.y, e.z, e.a, e.k); const y = this.h(e.x, e.z), d = Math.max(.16, e.k * .6), n = norme([this.h(e.x - d, e.z) - this.h(e.x + d, e.z), 2 * d, this.h(e.x, e.z - d) - this.h(e.x, e.z + d)]); return mat(e.x, y, e.z, e.a, e.k, 0, 0, g.vif ? norme([n[0] * .5, 1, n[2] * .5]) : n); }
  bouche(e, j = 0) { const m = this.m.modeles[e.u ? e.u.g.m : 'tourelle'], M = e.M || this.corps(e); let p = m.bouche || [.5, (e.u.g.y || .2) / e.k, 0]; if (m.air && j % 2) p = [p[0], p[1], -p[2]]; if (!m.piv) return pt(M, p); const r = (v, q, a) => [q[0] + (v[0] - q[0]) * Math.cos(a) + (v[2] - q[2]) * Math.sin(a), v[1], q[2] - (v[0] - q[0]) * Math.sin(a) + (v[2] - q[2]) * Math.cos(a)], z = m.piv[2], c = Math.cos(e.pi), i = Math.sin(e.pi), d = p[0] - z[0], h = p[1] - z[1]; return pt(M, r([z[0] + d * c - h * i, z[1] + d * i + h * c, p[2]], m.piv[1], e.t)); }
  /** Un tir du moteur du jeu. */
  tire(o) { const u = this.unites[o.de], s = this.s; let e = u && this.vivants(u); e = e && e.length ? e[(this.r() * e.length) | 0] : null; if (!e) { if (s && o.de === s.i && s.genre !== 'ruche') this.missile(o); return; } this.feu(e, o, true); }
  but(o, e) {
    const s = this.s, V = this.unites[o.vers], camp = e.u ? e.u.camp : 'D'; let p, m = null;
    if (camp === 'A' && s && (!V || (V.g.fixe && s.genre !== 'ruche'))) { const src = [e.x, e.z], a = Math.atan2(src[1] - s.z, src[0] - s.x) + (this.r() - .5) * 1.1; if (o.dome && s.dome && !s.dome.tt) { const la = .10 + this.r() * .75, n = [Math.cos(la) * Math.cos(a), Math.sin(la), Math.cos(la) * Math.sin(a)]; return { p: [s.x + n[0] * s.bouclier, s.y + n[1] * s.bouclier, s.z + n[2] * s.bouclier], n }; } const d = s.r * (.42 + this.r() * .5); return { p: [s.x + Math.cos(a) * d, s.y + (s.r - d) * .5 + this.r() * s.h * .42 + .15, s.z + Math.sin(a) * d], s: 1 }; }
    const L = V ? this.vivants(V) : []; m = L.length ? L[(this.r() * L.length) | 0] : this.proche(e, camp === 'A' ? 'D' : 'A'); if (!m) return null; p = [m.x, m.air ? m.y : m.fixe ? m.y + m.k * .6 : this.h(m.x, m.z) + m.u.g.y, m.z]; return { p, m };
  }
  feu(e, o, vrai) {
    const g = e.u ? e.u.g : GENRES.tour, camp = e.u ? e.u.camp : 'D', b = this.but(o, e); if (!b) return; const rate = vrai && !o.ok, p = b.p.slice(); if (rate || !vrai) { const k = vrai ? .9 : .45; p[0] += (this.r() - .5) * k * 2; p[2] += (this.r() - .5) * k * 2; if (!b.m?.air && !b.n) p[1] = Math.max(this.h(p[0], p[2]), p[1] - .3); }
    if (vrai) this.son('tir'); const c = TIR[camp];
    if (g.arme === 'griffe') { const s = this.s; if (s && !b.m && Math.hypot(e.x - s.x, e.z - s.z) > (s.dome && !s.dome.tt ? s.bouclier : s.r) + e.k * 2 + .8) return; e.coup = this.t; if (b.n) this.touche({ b: { ...b, n: norme([e.x - s.x, .25 * s.r, e.z - s.z]) }, p: [e.x + Math.cos(e.a) * e.k * .8, this.h(e.x, e.z) + e.k * .5, e.z - Math.sin(e.a) * e.k * .8], camp, f: .25, vrai }); else if (b.m && Math.hypot(b.m.x - e.x, b.m.z - e.z) < 2.2) { b.m.u.g.vif ? this.e.ichor(p, .2) : this.e.etincelles(p, 14, 2.2, [10, 6, 2], .009); } else if (b.s) this.e.etincelles([e.x + Math.cos(e.a) * .4, this.h(e.x, e.z) + .3, e.z - Math.sin(e.a) * .4], 12, 2, [10, 6, 2], .009); return; }
    if (g.arme === 'acide' || g.arme === 'dard') { e.coup = this.t; const a = [e.x + Math.cos(e.a) * e.k * .5, (e.fixe || e.air ? e.y : this.h(e.x, e.z)) + g.y * 1.1, e.z - Math.sin(e.a) * e.k * .5]; this.tirs.push({ g: g.arme, a, b: p, t: 0, d: g.arme === 'dard' ? .30 : Math.max(.5, Math.hypot(p[0] - a[0], p[2] - a[2]) / 8.5), arc: g.arme === 'dard' ? .2 : 1.5, B: b, camp, vrai, rate }); return; }
    if (g.arme === 'rayon') { for (let i = 0; i < 3; i++) this.tirs.push({ g: 'rayon', e, j: i, a: null, b: [p[0] + (this.r() - .5) * .5, p[1], p[2] + (this.r() - .5) * .5], t: -i * .14, d: .34, c, B: b, camp, vrai: vrai && !i, rate, gros: 1 }); return; }
    e.coup = this.t; const raf = g.arme === 'rafale' ? 5 : g.arme === 'fusil' ? 3 : g.m === 'ravageur' || g.m === 'tourelle' ? 2 : 1, l = Math.hypot(p[0] - e.x, p[2] - e.z), v = g.arme === 'obus' ? 30 : 24;
    for (let i = 0; i < raf; i++) this.tirs.push({ g: g.arme, e, j: i, a: null, b: i ? [p[0] + (this.r() - .5) * .35, p[1] + (this.r() - .5) * .2, p[2] + (this.r() - .5) * .35] : p, t: -i * (g.arme === 'obus' ? .13 : .075), d: Math.max(.05, l / v), c, B: b, camp, vrai: vrai && !i, rate, gros: g.c || 0 });
  }
  missile(o) { const s = this.s, e = { x: s.x, z: s.z, u: null }, b = this.but(o, e); if (!b) return; const a = this.r() * 6.283, p = [s.x + Math.cos(a) * s.r * .5, s.y + s.h * .45, s.z + Math.sin(a) * s.r * .5]; this.e.poussiere(p, .4, .5); this.tirs.push({ g: 'missile', a: p, b: b.p, t: 0, d: 1.15, arc: 4.4, B: b, camp: 'D', vrai: 1, rate: !o.ok, gros: 1.2 }); this.son('tir'); }
  vole(p, dt) {
    p.t += dt; if (p.t < 0) return; const E = this.e;
    if (!p.a) { if (p.e.mort && p.t < .05) { p.fini = 1; return; } p.a = this.bouche(p.e, p.j); const d = norme([p.b[0] - p.a[0], p.b[1] - p.a[1], p.b[2] - p.a[2]]); E.bouche(p.a, d, p.g === 'obus' ? .15 * p.gros : p.g === 'rayon' ? .22 : p.g === 'fusil' ? .035 : .06, p.c); if (p.g === 'obus') { p.e.rec = .16; if (!p.e.fixe && p.e.u) E.poussiere([p.a[0], this.h(p.a[0], p.a[2]), p.a[2]], .3, .3); } }
    const u = Math.min(1, p.t / p.d), P = (q) => [p.a[0] + (p.b[0] - p.a[0]) * q, p.a[1] + (p.b[1] - p.a[1]) * q + (p.arc ? Math.sin(q * Math.PI) * p.arc : 0), p.a[2] + (p.b[2] - p.a[2]) * q], x = P(u);
    if (p.g === 'rayon') { const k = Math.sin(Math.min(1, p.t / p.d) * Math.PI); E.trait(p.a, [p.b[0] - p.a[0], p.b[1] - p.a[1], p.b[2] - p.a[2]], .075 * k + .01, p.c.map((v) => v * 1.5), 1, 1); if (!p.fait) { p.fait = 1; this.touche({ b: p.B, p: p.b, camp: p.camp, f: 1.1, vrai: p.vrai, rate: p.rate }); } if (p.t >= p.d) p.fini = 1; return; }
    if (p.g === 'acide') { const y = P(Math.max(0, u - .05)); E.lueur(x, .20, [.9, 3.6, .35], .05); E.trait(y, [x[0] - y[0], x[1] - y[1], x[2] - y[2]], .07, [1.1, 4.4, .5], 1); if (this.r() < dt * 60) E.a({ k: 2, co: 3, p: [...x], v: [0, 0, 0], f: 1, g: 1.5, s0: .07, s1: .13, c: [1, 1, 1], al: .7, vie: .4, t: .1 }); }
    else if (p.g === 'dard') { const y = P(Math.max(0, u - .22)); E.trait(y, [x[0] - y[0], x[1] - y[1], x[2] - y[2]], .035, [6, 1.2, 4], 1); }
    else if (p.g === 'missile') { const y = P(Math.max(0, u - .03)); E.trait(y, [x[0] - y[0], x[1] - y[1], x[2] - y[2]], .06, [9, 5, 2], 1, 1); E.lueur(x, .13, [7, 3.6, 1.2], .05); const n = Math.max(1, Math.round(dt * 130)), u0 = Math.max(0, u - dt / p.d); for (let i = 0; i < n; i++) E.a({ k: 2, co: 1, p: P(u0 + (u - u0) * ((i + this.r()) / n)), v: [0, .1, 0], f: 1, s0: .10, s1: .40, c: [1, .97, .93], al: .34, vie: 1.5, t: .02 }); }
    else { const lo = p.g === 'obus' ? 2.0 : .95, l = Math.hypot(p.b[0] - p.a[0], p.b[2] - p.a[2]) || 1, y = P(Math.max(0, u - lo / l)); E.trait(y, [x[0] - y[0], x[1] - y[1], x[2] - y[2]], p.g === 'obus' ? .036 * p.gros : p.g === 'fusil' ? .013 : .020, p.c, 1); }
    if (u >= 1) { p.fini = 1; this.touche({ b: p.B, p: p.b, camp: p.camp, f: p.g === 'acide' ? .6 : p.gros || .25, acide: p.g === 'acide', vrai: p.vrai, rate: p.rate }); }
  }
  touche({ b, p, camp, f, acide, vrai, rate }) {
    const E = this.e, s = this.s; if (b.n && s.dome && !s.dome.tt) { if (this.t - (s.tc || 0) > .26 && (vrai || this.r() < .4)) { s.tc = this.t; s.coups.set([...b.n, .001], (s.nc++ % 12) * 4); } E.lueur(p, .16 + f * .30, camp === 'A' ? [2, 5, 8] : [5, 3, 6], .16); E.etincelles(p, 5 + f * 9, 1.8, [3, 6, 11], .010); if (f > .4) E.lumiere(p, 3, [3, 7, 12], .22); return; }
    if (acide) { E.acide(p, .3); return; } const sol = !b.m?.air && !b.s && p[1] < this.h(p[0], p[2]) + .4;
    if (f >= .9) { if (rate) E.explose(p, .34 * f, { sol, noir: 0 }); else if (vrai) { E.explose(p, .46 * f, { sol }); this.son('explosion'); } else E.explose(p, .24 * f, { sol, noir: 0, eclats: .6 }); }
    else if (b.m?.u.g.vif && !rate) { E.ichor(p, .13); } else { E.etincelles(p, 4, 1.7, [9, 5, 1.6], .008); E.lueur(p, .22, [7, 4, 1.5], .08); if (sol && this.r() < .5) E.poussiere(p, .16, .4); }
  }
  /** Entre deux tirs comptés, chacun tire à côté : le champ de bataille ne se tait pas. */
  ambiance(dt) { const f = { ok: 0, vers: undefined }; for (const e of [...this.mobiles, ...this.libres]) { if (e.mort || (e.u && (e.u.g.melee || e.u.g.arme === 'rayon'))) continue; if ((e.prochain -= dt) > 0) continue; e.prochain = (e.u?.type === 'inf' ? 1.1 : e.u?.g.arme === 'acide' ? 3.4 : e.u?.g.arme === 'obus' || !e.u ? 2.7 : 1.35) * (.6 + this.r() * .9); if (!e.u && this.s?.sante <= 0) continue; f.vers = e.u?.cible; f.dome = this.s?.dome && !this.s.dome.tt; this.feu(e, f, false); }
    for (const e of this.mobiles) if (!e.mort && e.u.g.melee && this.t > this.INTRO + 1 && (!e.coup || this.t - e.coup > .7 + (e.ph % 1) * .5) && e.vit < .8) { e.coup = this.t; if (this.r() < .4) { const c = this.vise(e, null); if (c && Math.hypot(c[0] - e.x, c[2] - e.z) < (this.s ? this.s.r + 1.6 : 1.6)) this.e.etincelles([e.x + Math.cos(e.a) * e.k, this.h(e.x, e.z) + .2, e.z - Math.sin(e.a) * e.k], 5, 1.6, this.s?.dome && !this.s.dome.tt ? [3, 6, 11] : [10, 5, 1.6], .008); } } }

  /** Confie tout ce qui se voit au moteur. */
  montre(rochers) {
    const { m, s, t, e: E } = this; m.vide_(); const CA = { uPeint: [.27, .32, .355], uCamp: [.05, .34, .80], uLueur: [.65, 1.05, 1.5] }, CD = { uPeint: [.36, .225, .155], uCamp: [.78, .09, .07], uLueur: [1.6, .55, .30] }, ess = this.R.essaim;
    if (s) { const mo = s.genre === 'colonie' && s.tombe && t - s.tombe > .5 ? 'colonie_ruine' : s.m, q = s.tombe ? Math.min(1, (t - s.tombe) / 3.6) : 0, M = mat(s.x, s.y, s.z, s.a, s.k), os = m.modeles[s.m].os; let D = [0, 0, 0, s.genre === 'ruche' ? Math.max(q * .75, (1 - s.sante) * .35) : 0];
      if (os) { const f = (t * 3.2) % os.pose; D = [os.marche + Math.floor(f), os.marche + ((Math.floor(f) + 1) % os.pose), f % 1, q * .9]; if (q > 0) { D[1] = os.marche + os.pose; D[2] = lisse(0, 1, q); } }
      const l = m.ajoute(mo, 's', M, D, [0, 0, 0, 0]); l.u = { uCamp: [.05, .34, .80], uLueur: s.genre === 'ruche' ? [2.6, .62, .34] : s.genre === 'capitale' ? [1.5, 1.05, .55] : s.genre === 'metropole' ? [.45, 1.15, 1.7] : [.35, 1.25, 1.5], uPeint: s.genre === 'capitale' ? [.27, .245, .225] : [.105, .118, .135], uFeu: Math.min(1, (1 - s.sante) * 1.05), uRuine: s.genre === 'colonie' ? (mo === 'colonie_ruine' ? 1 : 0) : lisse(0, 1, q) }; }
    for (const e of this.tous) this.poseMembre(e, ess && !e.u.g.vif ? CA : e.u.camp === 'A' ? CA : CD);
    for (const e of this.libres) { if (s.tombe && t - s.tombe > 1.2) continue; e.M = mat(e.x, e.y, e.z, e.a, e.k); m.ajoute('tourelle', 'libres', e.M, [0, 0, 0, s.tombe ? .8 : 0], [e.t, e.pi, 0, e.rec]).u = { ...(this.R.camps?.D ? CD : CA), uPeint: [.185, .205, .23] }; }
    for (const r of rochers) { if (r.u && (r.M[3] - (this.oeil?.[0] ?? 99)) ** 2 + (r.M[7] - (this.oeil?.[1] ?? 0)) ** 2 + (r.M[11] - (this.oeil?.[2] ?? 0)) ** 2 < 1.1) continue; const l = m.ajoute(r.n, r.n, r.M, [r.M[3], 0, 0, 0], [0, 0, 0, 0]); if (r.u) l.u = r.u; }
    const o = E.oeil || [0, 99, 0]; for (const d of E.debris) { if ((d.p[0] - o[0]) ** 2 + (d.p[1] - o[1]) ** 2 + (d.p[2] - o[2]) ** 2 < 5) continue; const l = m.ajoute('eclat', 'd', mat(d.p[0], d.p[1], d.p[2], d.a, d.s * Math.min(1, (d.vie - d.t) * 3) * (.7 + d.m * .5), d.a * 1.3, d.a * .7), [0, 0, .5, .75], [0, 0, 0, 0]); l.u = { sansOmbre: 1 }; }
  }
  poseMembre(e, C) {
    const { m, t } = this, g = e.u.g, mo = m.modeles[g.m], os = mo.os; let M = this.corps(e), D = [0, 0, 0, 0]; const age = e.mort ? t - e.mort : 0;
    if (os) {
      const p0 = os.marche; let f = e.fixe ? e.ph % os.pose : (e.res || 0) % os.pose; if (g.m === 'inf') f = e.coup ? Math.min(4, (t - e.coup) * 14) : 4; const i = Math.floor(f);
      if (e.mort) { if (os.mort) D = [p0 + (i % os.pose), p0 + os.pose, lisse(0, .7, age), Math.min(.55, age * .25)]; else { D = [p0 + i, p0 + i, 0, Math.min(.6, age * .3)]; const q = lisse(0, g.fixe ? 1.7 : .6, age); M = mat(e.x, (g.fixe || e.air ? e.y : this.h(e.x, e.z)) + .06 * q, e.z, e.a + e.tr * .2 * q, e.k * (g.fixe ? 1 - .15 * q : 1), 0, e.cote * 1.48 * q * (g.fixe ? .75 : 1)); } if (age > 14 && !g.fixe) M[7] -= (age - 14) * .05; }
      else if (os.marche && e.marche > .02) { const q = e.ph * os.marche, j = Math.floor(q) % os.marche; D = e.marche > .97 ? [j, (j + 1) % os.marche, q % 1, 0] : [j, p0 + i, 1 - lisse(0, 1, e.marche), 0]; } else D = [p0 + i, p0 + ((i + 1) % os.pose), f % 1, 0];
      if (!e.mort && e.coup && t - e.coup < .38 && g.m !== 'inf') { const q = Math.sin(((t - e.coup) / .38) * Math.PI), a = g.arme === 'griffe' ? .16 : g.fixe ? .04 : -.07; M[3] += Math.cos(e.a) * q * a * e.k * 1.6; M[11] -= Math.sin(e.a) * q * a * e.k * 1.6; M[7] += Math.max(0, q * a) * e.k * .3; }
    } else if (g.vif) { const q = e.mort ? lisse(0, 1.8, age) : 0; D = [e.ph0 ??= this.r() * 9, q, 0, e.mort ? Math.min(.75, age * .3) : 0]; if (!e.mort && e.coup) { const c = Math.max(0, 1 - (t - e.coup) / .5), v = this.vise(e, this.proche(e, 'A')); e.rec = -.22 * c + .10 * Math.sin(Math.min(1, (t - e.coup) / .5) * 9) * c; if (v) { const w = angle(Math.atan2(-(v[2] - e.z), v[0] - e.x) - e.a); e.t += Math.max(-.02, Math.min(.02, angle(w - e.t))); } } M = mat(e.x, e.y, e.z, e.a + (e.t || 0), e.k); e.M = M; }
    else D = [0, 0, e.mort ? Math.max(0, 1 - age / 9) : 0, e.mort ? .95 : Math.max(0, .55 - e.u.hv) * .6];
    if (e.mort && !os && !e.air && !g.vif) { const q = lisse(0, .4, age); M = mat(e.x, (e.fixe ? e.y : this.h(e.x, e.z)) - .05 * q, e.z, e.a, e.k, .10 * q * e.cote, .16 * q * e.cote); }
    e.M = M; const l = m.ajoute(g.m, e.u.camp + g.m, M, D, g.fixe && g.vif ? [0, 0, 0, e.mort ? 0 : e.rec || 0] : [e.mort ? e.t + .5 * e.cote : e.t || 0, e.mort ? -.10 : e.pi || 0, e.roue || 0, e.rec || 0]); l.u = g.vif && g.m !== 'inf' ? { uLueur: g.m === 'cra' || g.m === 'spo' ? [1.0, 3.0, .35] : [3.0, .75, .35], uPeint: C.uPeint, uCamp: C.uCamp, uTeint: this.mele2 && e.u.camp === 'D' ? [.62, .95, 1.25] : [1, 1, 1] } : { ...C, uVille: mo.air ? -1 : 0, ...(mo.air ? { uLueur: e.u.camp === 'A' ? [.40, 1.0, 1.9] : [2.0, .62, .22] } : {}) };
    if (mo.feux && !e.mort) for (const f of mo.feux) { const a = pt(M, f), b = pt(M, mo.bas_ ? [f[0], f[1] - .5, f[2]] : [f[0] - (mo.grand ? .55 : .85) * (.85 + .3 * this.r()), f[1], f[2]]); this.e.trait(b, [a[0] - b[0], a[1] - b[1], a[2] - b[2]], (mo.grand ? .075 : mo.bas ? .11 : .06) * e.k, e.u.camp === 'A' ? [1.1, 3.2, 7.5] : [8, 2.8, .8], mo.bas ? .5 : 1); this.e.lueur(a, .15 * e.k * (mo.bas ? .8 : 1), e.u.camp === 'A' ? [.7, 1.9, 4.2] : [4.4, 1.6, .5], .02); }
  }
  /** Le centre d'un camp encore debout. */
  centre(camp) { let x = 0, y = 0, z = 0, n = 0; for (const e of this.mobiles) if (e.u.camp === camp && !e.mort && !(e.air && this.s)) { x += e.x; z += e.z; y += e.air ? e.y : this.h(e.x, e.z); n++; } if (!n) { const s = this.s; return camp === 'D' && s ? [s.x, s.y + s.h * .4, s.z] : this.der?.[camp] || [camp === 'A' ? -6 : 6, this.h(0, 0), 0]; } const c = [x / n, y / n, z / n]; (this.der ||= {})[camp] = c; return c; }
}
