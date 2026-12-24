// D1628 : le hall du Constructeur : l'objet découpé en étapes, les bras sur leurs rails, et l'état exact de tout à un
// moment du plan. Tout se calcule à partir du temps : on peut avancer, reculer, s'arrêter n'importe où.
import { Atelier, T, add, sub, nrm, cross, len, hasard } from './pieces.js';
import { modele } from './modeles.js';
import { Rendu, UN } from './rendu.js';

const mel = (a, b, k) => a + (b - a) * k, mel3 = (a, b, k) => [mel(a[0], b[0], k), mel(a[1], b[1], k), mel(a[2], b[2], k)], borne = (x) => Math.max(0, Math.min(1, x)), doux = (x) => { x = borne(x); return x * x * (3 - 2 * x); };

/** Le milieu et la taille de chaque morceau, avec son os et sa matière. */
function mesurer(m) {
  const R = Array.from({ length: m.morceaux }, () => ({ a: [9, 9, 9], b: [-9, -9, -9], os: 0, mat: {} }));
  m.K.forEach((k, i) => { const r = R[k]; for (let j = 0; j < 3; j++) { const v = m.P[i * 3 + j]; if (v < r.a[j]) r.a[j] = v; if (v > r.b[j]) r.b[j] = v; } r.os = m.E[i * 4 + 2]; r.mat[m.E[i * 4]] = (r.mat[m.E[i * 4]] ?? 0) + 1; });
  R.forEach((r) => { r.c = mel3(r.a, r.b, .5); r.t = sub(r.b, r.a); r.mat = +Object.entries(r.mat).sort((p, q) => q[1] - p[1])[0][0]; });
  return R;
}
/** Un bras à deux segments : socle tournant, bras, avant-bras, outil vertical. */
const L1 = .98, L2 = .92, LO = .26, HE = .62;
function piecesBras() {
  const f = (g) => { const m = new Atelier(); g(m); return m.fini(); };
  return {
    chariot: f((m) => { m.boite([0, .055, 0], [.25, .045, .23], 6, { b: .014 }); T.forEach((s) => T.forEach((q) => m.boite([q * .17, .03, s * .205], [.05, .028, .03], 19, { b: .006 }))); m.cyl([0, .10, 0], [0, .20, 0], .185, .170, 32, 6); m.cyl([0, .20, 0], [0, .215, 0], .150, .150, 32, 19, { bi: 0 }); }),
    socle: f((m) => { m.cyl([0, .215, 0], [0, .25, 0], .152, .150, 32, 17); m.cyl([0, .25, 0], [0, .33, 0], .148, .135, 32, 5); m.boite([0, .47, 0], [.095, .16, .085], 5, { b: .024, t: [.15, 0] }); m.cyl([0, HE, -.115], [0, HE, .115], .098, .098, 28, 6); m.cyl([0, HE, .112], [0, HE, .128], .060, .056, 6, 19); m.cyl([0, HE, -.112], [0, HE, -.128], .060, .056, 6, 19); m.boite([-.16, .40, 0], [.075, .085, .07], 6, { b: .014 }); }),
    haut: f((m) => { m.profil([[-.03, -.085], [L1 * .45, -.080], [L1, -.056], [L1 + .02, .056], [L1 * .45, .070], [-.03, .085]], .036, .078, 5, { b: .010 }); m.profil([[-.03, -.085], [L1 * .45, -.080], [L1, -.056], [L1 + .02, .056], [L1 * .45, .070], [-.03, .085]], -.078, -.036, 5, { b: .010 }); m.boite([L1 * .5, 0, 0], [L1 * .34, .034, .038], 6, { b: .006 }); m.cyl([L1, 0, -.092], [L1, 0, .092], .078, .078, 26, 6); T.forEach((s) => m.boite([L1 * .74, .004, s * .080], [.085, .020, .003], 17, { b: .001 })); T.forEach((s) => m.cyl([L1, 0, s * .090], [L1, 0, s * .104], .046, .043, 6, 19)); }),
    avant: f((m) => { m.boite([.02, 0, 0], [.12, .058, .034], 5, { b: .014 }); m.cyl([.10, 0, 0], [L2 - .07, 0, 0], .046, .034, 22, 5); m.cyl([L2 - .16, 0, 0], [L2 - .11, 0, 0], .040, .039, 22, 17, { bi: 0 }); m.cyl([.13, .058, 0], [.42, .050, 0], .020, .020, 14, 19); m.cyl([L2, 0, -.058], [L2, 0, .058], .046, .046, 22, 6); }),
    outil: f((m) => { m.cyl([0, .01, 0], [0, -.09, 0], .036, .040, 22, 6); m.cyl([0, -.09, 0], [0, -.105, 0], .055, .055, 26, 19, { bi: 0 }); T.forEach((s) => { m.boite([s * .042, -.155, 0], [.011, .052, .020], 6, { b: .003 }); m.boite([s * .034, -.222, 0], [.008, .034, .018], 19, { b: .003, i: s * .16 }); }); m.cyl([0, -.105, .030], [0, -LO, .006], .010, .005, 10, 15); }),
    // Le pont roulant : une poutre double derrière le véhicule, et une flèche en porte-à-faux avec son contrepoids. Rien ne passe devant.
    portique: f((m) => { m.boite([0, 2.40, -1.86], [2.62, .075, .05], 6, { b: .012 }); m.boite([0, 1.98, -1.86], [2.62, .045, .04], 6, { b: .010 }); for (let i = 0; i < 12; i++) { const x = -2.4 + i * .4; m.profil([[x, 2.02], [x + .035, 2.02], [x + .40, 2.34], [x + .365, 2.34]].map(([p, q]) => (i % 2 ? [2 * x + .4 - p, q] : [p, q])), -1.875, -1.845, 19, { b: .003 }); } m.boite([0, 2.485, -1.86], [2.62, .010, .018], 19, { b: .003 }); T.forEach((q) => { m.boite([q * 2.5, 1.18, -1.86], [.060, 1.18, .055], 6, { b: .010 }); m.boite([q * 2.5, .025, -1.86], [.16, .025, .15], 6, { b: .008 }); m.boite([q * 2.5, .45, -1.86], [.063, .06, .058], 17, { b: .002 }); }); }),
    pont: f((m) => { T.forEach((q) => { m.boite([q * .13, .06, -.55], [.030, .060, 1.62], 5, { b: .008 }); m.boite([q * .13, .125, -.55], [.012, .008, 1.58], 19, { b: .002 }); m.cyl([q * .13, .50, -1.86], [q * .13, .12, .55], .012, .012, 10, 19, { bi: 0 }); m.boite([q * .13, .30, -1.86], [.028, .22, .035], 6, { b: .006 }); }); m.boite([0, .03, -1.86], [.24, .070, .10], 6, { b: .012 }); m.boite([0, .10, -2.10], [.20, .13, .10], 5, { b: .018 }); m.boite([0, .06, 1.08], [.17, .060, .022], 6, { b: .008 }); m.boite([0, .06, 1.103], [.10, .020, .003], 17, { b: .001 }); }),
    treuil: f((m) => { m.boite([0, .165, 0], [.185, .035, .15], 6, { b: .010 }); m.boite([-.02, .245, .02], [.10, .055, .085], 5, { b: .014 }); m.cyl([.115, .235, -.07], [.115, .235, .09], .042, .042, 20, 19); m.boite([0, -.02, 0], [.080, .16, .075], 6, { b: .010 }); }),
    mat1: f((m) => m.cyl([0, 0, 0], [0, -1, 0], .062, .062, 26, 5, { bi: 0 })), mat2: f((m) => m.cyl([0, 0, 0], [0, -1, 0], .048, .048, 26, 6, { bi: 0 })), mat3: f((m) => m.cyl([0, 0, 0], [0, -1, 0], .034, .034, 24, 19, { bi: 0 })),
    rail: f((m) => { T.forEach((s) => { m.boite([0, .012, s * .17], [1.9, .012, .030], 6, { b: .003 }); m.boite([0, .030, s * .17], [1.9, .010, .014], 19, { b: .003 }); }); for (let i = -9; i <= 9; i++) m.boite([i * .2, .008, 0], [.026, .008, .20], 6, { b: .002 }); }),
    tapis: f((m) => { m.boite([0, .30, 0], [2.6, .020, .20], 10, { b: .006 }); T.forEach((s) => { m.boite([0, .305, s * .215], [2.6, .034, .014], 6, { b: .004 }); for (let i = -4; i <= 4; i++) m.boite([i * .62, .14, s * .19], [.022, .14, .018], 6, { b: .004 }); }); for (let i = -20; i <= 20; i++) m.cyl([i * .125, .285, -.2], [i * .125, .285, .2], .022, .022, 10, 19, { bi: 0 }); }),
  };
}
const mat = (o, u, v, w) => new Float32Array([u[0], u[1], u[2], 0, v[0], v[1], v[2], 0, w[0], w[1], w[2], 0, o[0], o[1], o[2], 1]);

export class Hall {
  constructor(toile, ombre) { this.r = new Rendu(toile, ombre); this.pret = !!this.r.gl; if (!this.pret) return; const p = piecesBras(); this.B = Object.fromEntries(Object.entries(p).map(([k, m]) => [k, this.r.charger(m)])); this.HP = 2.50; this.cam = { a: .62, h: .40, d: 5.2, cible: [0, .55, 0] }; }
  /** L'objet à monter. gabarit : sa famille ; objet : lui-même ; etapes : { id, outil } ; bras : combien de postes. */
  charger(gabarit, objet, etapes, bras) {
    const at = modele(gabarit, objet); if (!at) return false;
    if (this.veh) this.r.liberer(this.veh);
    const R = mesurer(at), larg = Math.max(...R.map((r) => r.b[2])), av = Math.max(...R.map((r) => r.b[0])), ar = Math.min(...R.map((r) => r.a[0]));
    this.cle = gabarit; this.nb = bras; this.R = R; this.dim = { larg, av, ar, haut: Math.max(...R.map((r) => r.b[1])) }; this.etapes = Object.fromEntries(etapes.map((e) => [e.id, { ...e, lots: [] }]));
    R.forEach((r, i) => { r.id = at.etape[i]; });
    for (const e of Object.values(this.etapes)) {
      const cles = new Map(); at.etape.forEach((id, i) => { if (id !== e.id) return; const k = at.lots[i]; if (!cles.has(k)) cles.set(k, []); cles.get(k).push(i); });
      e.lots = [...cles.values()].map((P) => { const a = [9, 9, 9], b = [-9, -9, -9]; P.forEach((i) => { for (let j = 0; j < 3; j++) { a[j] = Math.min(a[j], R[i].a[j]); b[j] = Math.max(b[j], R[i].b[j]); } }); const c = mel3(a, b, .5); return { P, a, b, c, prise: [c[0], b[1], c[2]] }; });
    }
    this.veh = this.r.charger(at, true); this.r.quai = [Math.max(av, -ar) + .28, larg + .24, Math.max(av, -ar), larg];
    const dz = larg + .92, dx = -ar + 1.0, dv = av + 1.0;
    // Quatre postes : un bras derrière, le pont roulant au-dessus, un bras devant, et un second pont, côté nez, sur les mêmes rails (D1636). tap : le tapis qui l'alimente (milieu, sens).
    this.postes = [
      { o: [0, 0, -dz], u: [1, 0, 0], v: [0, 0, 1], pris: [-.55, .62, -dz - .62], repos: [.1, .95, -dz + .18], sens: [1, 0, 0] },
      { pont: true, pris: [-dx - .15, .62, .35], repos: [-dx + .55, 1.72, 0], sens: [0, 0, -1] },
      { o: [0, 0, dz], u: [-1, 0, 0], v: [0, 0, -1], pris: [.75, .62, dz + .62], repos: [-1.6, .62, dz + .05], sens: [-1, 0, 0] },
      { pont: true, pris: [dv + .15, .62, -.35], repos: [dv - .55, 1.72, 0], sens: [0, 0, 1] }].slice(0, bras);
    this.cam.h = bras > 2 ? .50 : .40; this.portee = (bras > 3 ? Math.max(dx, dv) : dx) + .55; this.larg = dz + .12;
    this.cam.cible = [0, this.dim.haut * .46 - (bras > 2 ? .34 : .16), 0]; this.cam.d = Math.max(3.3, Math.max(av, -ar, this.dim.haut * .70) * 4.2); this.cam.a = { armoire: .98, moule: .80 }[gabarit] ?? .62;
    return true;
  }
  fermer() { this.r.fermer(); }
  ecran(p) { return this.r.ecran(p); }
  /** Où est la pointe du bras b à la minute t, ce qu'il porte, ce qu'il fait. */
  bras(b, t, piste) {
    const q = this.postes[b], repos = q.repos, P0 = q.pris;
    let av = repos, seg = null, der = null;
    for (const s of piste ?? []) { if (s.sorte !== 'etape') continue; if (t >= s.debut) { if (t < s.fin) { seg = s; break; } der = s; } else break; }
    const finDe = (s) => { const L = this.etapes[s.id].lots, l = L[L.length - 1]; return l ? add(l.prise, [0, .10, 0]) : repos; };
    if (der) av = finDe(der);
    if (!seg) { const d = der ? t - der.fin : 9, k = doux(d / 2.2); return { pt: der ? arc(av, repos, k, .25) : repos, soude: 0 }; }
    const prec = [...piste].filter((s) => s.sorte === 'etape' && s.fin <= seg.debut).pop(), E = this.etapes[seg.id], n = E.lots.length || 1, D = (seg.fin - seg.debut) / n, i = Math.min(n - 1, Math.floor((t - seg.debut) / D)), p = (t - seg.debut) / D - i, l = E.lots[i];
    if (!l) return { pt: repos, soude: 0 };
    let avant = i ? add(E.lots[i - 1].prise, [0, .06, 0]) : repos; if (!i && prec && seg.debut - prec.fin < 2.2) avant = arc(finDe(prec), repos, doux((seg.debut - prec.fin) / 2.2), .25);
    const G = l.prise, h = l.b[1] - l.a[1], prise = [P0[0], .325 + h + .004, P0[2]], base = { lot: l, i, p, outil: E.outil, etape: E };
    if (p < .16) return { ...base, pt: arc(avant, prise, doux(p / .16), .30), porte: false, prise, soude: 0 };
    if (p < .22) return { ...base, pt: prise, porte: true, prise, soude: 0 };
    if (p < .50) return { ...base, pt: arc(prise, G, doux((p - .22) / .28), .42), porte: true, prise, soude: 0 };
    if (p < .56) return { ...base, pt: G, porte: true, pose: true, soude: 0 };
    // Il fait le tour de la pièce qu'il vient de poser : soudure, vissage, branchement ou simple réglage.
    const f = (p - .56) / .44, L = [[l.a[0], l.a[2]], [l.b[0], l.a[2]], [l.b[0], l.b[2]], [l.a[0], l.b[2]]].map(([x, z]) => [mel(x, l.c[0], .16), G[1] + .012, mel(z, l.c[2], .16)]), w = f * 4, k = Math.min(3, Math.floor(w)), r = w - k, pas = E.outil === 'vissage' ? doux(r * 2.2) : r;
    let pt = mel3(L[k], L[(k + 1) % 4], pas); if (f < .08) pt = mel3(add(G, [0, .05, 0]), pt, f / .08); if (E.outil === 'vissage') pt = add(pt, [0, .05 * Math.abs(Math.sin(borne(r * 2.2) * Math.PI)), 0]);
    return { ...base, pt, porte: false, pose: true, soude: E.outil === 'soudure' && f > .08 && r > .1 ? 1 : 0, brille: E.outil === 'cablage' && r > .6 ? 1 : 0 };
  }
  /** Le hall à la minute t. feux : la machine est allumée ; vif : temps réel, pour les étincelles. */
  etat(t, calcul, surligne, vif) {
    const D = this.veh.D, n = this.veh.morceaux, fait = new Set(), glow = {}, dec = {};
    D.fill(0); this.R.forEach((r, i) => { if (r.id === 'support') D[i * 4 + 3] = 1; D[n * 4 + i * 4 + 1] = surligne ? (surligne === r.id ? 1 : 0) : 0; });
    const poses = calcul.pistes.map((p, b) => this.bras(b, t, p));
    calcul.pistes.forEach((p, b) => p.forEach((s) => {
      if (s.sorte !== 'etape' || t < s.debut) return; const E = this.etapes[s.id], L = E.lots, N = L.length || 1, d = (s.fin - s.debut) / N;
      L.forEach((l, i) => {
        const p2 = (t - s.debut) / d - i, q = this.postes[b];
        if (p2 >= .5) { const age = t - (s.debut + (i + 1) * d), ch = E.outil === 'soudure' ? (p2 < 1 ? borne((p2 - .56) / .3) * .85 : .85 * Math.exp(-Math.max(0, age) / 1.6)) : 0; l.P.forEach((k) => { D[k * 4 + 3] = 1; D[n * 4 + k * 4] = ch; }); return; }
        if (p2 < -.44) return;
        const x = poses[b], h = l.b[1] - l.a[1]; let o;
        if (p2 >= .16) o = sub(x.pt, l.prise);
        else { const g = add(q.pris, q.sens, -2.1 * (1 - doux((p2 + .44) / .56))); o = sub([g[0], .325 + h + .004, g[2]], l.prise); }
        l.P.forEach((k) => { D[k * 4] = o[0]; D[k * 4 + 1] = o[1]; D[k * 4 + 2] = o[2]; D[k * 4 + 3] = 1; });
      });
    }));
    // Les bras
    const blocs = [], etin = []; let torche = [0, 0, 0, 0];
    calcul.pistes.forEach((_, b) => {
      const q = this.postes[b], y1 = [0, 1, 0], tapis = add(q.pris, q.sens, -1.75); blocs.push({ g: this.B.tapis, M: mat([tapis[0], 0, tapis[2]], q.sens, y1, cross(q.sens, y1)) });
      if (q.pont) {
        const p = poses[b].pt, h = this.HP, y = p[1] + LO; if (b < 3) blocs.push({ g: this.B.portique, M: mat([0, 0, 0], [this.portee / 2.5, 0, 0], y1, [0, 0, this.larg / 1.7]) }); blocs.push({ g: this.B.pont, M: mat([p[0], h, 0], [1, 0, 0], y1, [0, 0, this.larg / 1.7]) }); blocs.push({ g: this.B.treuil, M: mat([p[0], h, p[2]], [1, 0, 0], y1, [0, 0, 1]) });
        const l = Math.max(.05, h - .12 - y), a = Math.min(l, .52); blocs.push({ g: this.B.mat1, M: mat([p[0], h - .12, p[2]], [1, 0, 0], [0, a, 0], [0, 0, 1]) }); blocs.push({ g: this.B.mat2, M: mat([p[0], h - .12, p[2]], [1, 0, 0], [0, Math.min(l, a + .42), 0], [0, 0, 1]) }); blocs.push({ g: this.B.mat3, M: mat([p[0], h - .12, p[2]], [1, 0, 0], [0, l, 0], [0, 0, 1]) }); blocs.push({ g: this.B.outil, M: mat([p[0], y, p[2]], [1, 0, 0], y1, [0, 0, 1]) });
        this.feu(etin, poses[b], p, vif, b, (f) => { if (torche[3] < f) torche = [p[0], p[1] + .05, p[2], f]; }); return;
      }
      const rel = sub(poses[b].pt, q.o), s = rel[0] * q.u[0] + rel[2] * q.u[2], dv = rel[0] * q.v[0] + rel[2] * q.v[2], S = Math.max(-1.45, Math.min(1.45, s * .82)), O = add(q.o, q.u, S), loc = sub(poses[b].pt, O);
      const y0 = [0, 1, 0]; blocs.push({ g: this.B.rail, M: mat([q.o[0], 0, q.o[2]], q.u, y0, cross(q.u, y0)) });
      blocs.push({ g: this.B.chariot, M: mat(O, q.u, y0, cross(q.u, y0)) });
      const R = Math.max(.12, Math.hypot(loc[0], loc[2])), dir = R > .121 ? [loc[0] / R, 0, loc[2] / R] : q.v, cote = cross(dir, y0), yp = loc[1] + LO - HE; let d = Math.hypot(R, yp); const dm = L1 + L2 - .004; if (d > dm) d = dm; const base = Math.atan2(yp, R), A = Math.acos(Math.max(-1, Math.min(1, (L1 * L1 + d * d - L2 * L2) / (2 * L1 * d)))), a1 = base + A, c = Math.acos(Math.max(-1, Math.min(1, (L1 * L1 + L2 * L2 - d * d) / (2 * L1 * L2)))), a2 = a1 - (Math.PI - c);
      const axe = (a) => [dir[0] * Math.cos(a), Math.sin(a), dir[2] * Math.cos(a)], nor = (a) => [-dir[0] * Math.sin(a), Math.cos(a), -dir[2] * Math.sin(a)];
      blocs.push({ g: this.B.socle, M: mat(O, dir, y0, cote) }); const ep = add(O, y0, HE); blocs.push({ g: this.B.haut, M: mat(ep, axe(a1), nor(a1), cote) }); const cd = add(ep, axe(a1), L1); blocs.push({ g: this.B.avant, M: mat(cd, axe(a2), nor(a2), cote) }); const po = add(cd, axe(a2), L2); blocs.push({ g: this.B.outil, M: mat(po, dir, y0, cote) });
      const bout = add(po, y0, -LO);
      this.feu(etin, poses[b], bout, vif, b, (f) => { if (torche[3] < f) torche = [bout[0], bout[1] + .05, bout[2], f]; });
    });
    return { blocs, etin, torche, poses };
  }
  feu(E, pose, p, vif, b, torche) { if (pose.soude) { torche(.75 + .25 * Math.sin(vif * 71 + b) * Math.sin(vif * 37)); this.gerbe(E, p, vif, b); } if (pose.brille) this.point(E, add(p, [0, .01, 0]), .05, [.4, .85, 1.], .9); }
  point(E, p, r, c, a) { const { d, h } = this.axes; for (const [x, y] of [[-1, -1], [1, -1], [1, 1], [-1, -1], [1, 1], [-1, 1]]) E.push(p[0] + (d[0] * x + h[0] * y) * r, p[1] + (d[1] * x + h[1] * y) * r, p[2] + (d[2] * x + h[2] * y) * r, ...c, a, x, y); }
  gerbe(E, p, t, b) {
    this.point(E, p, .20, [.45, .65, 1.], .55 + .35 * Math.sin(t * 83 + b)); this.point(E, p, .045, [1, 1, 1], 1.6);
    const h = hasard(17 + b * 31); for (let i = 0; i < 46; i++) { const vie = .28 + h() * .5, dep = h() * vie, r1 = h(), r2 = h(), r3 = h(), q = t + dep, k = Math.floor(q / vie), a = (q / vie - k) * vie, g = hasard((k * 7919 + i * 131 + b * 17) >>> 0), an = g() * 6.283, v = .5 + g() * 1.7, up = .3 + g() * 1.5, pos = (s) => { let y = p[1] + up * s - 4.9 * s * s; if (y < .012) y = .012; return [p[0] + Math.cos(an) * v * s, y, p[2] + Math.sin(an) * v * s]; }, A = pos(a), B = pos(Math.max(0, a - .022)), d = sub(A, B), l = len(d) || 1e-6, u = nrm(cross(d, this.axes.n)), w = .0045 * (1 - a / vie) + .0015, f = (1 - a / vie) * 2.2, c = [1, .62 - .3 * a / vie, .22 - .16 * a / vie]; if (l < 1e-4) continue; const P = [[B, -1, 0], [B, 1, 0], [A, 1, 0], [B, -1, 0], [A, 1, 0], [A, -1, 0]]; P.forEach(([o, s]) => { const z = add(o, u, s * w); E.push(z[0], z[1], z[2], ...c, f, s * .8, 0); }); void r1; void r2; void r3; }
  }
  camera() { const c = this.cam, t = this.r.toile, D = c.d * Math.max(1, Math.min(2, 1.05 * t.clientHeight / (t.clientWidth || 1))), o = [c.cible[0] + Math.cos(c.h) * Math.sin(c.a) * D, c.cible[1] + Math.sin(c.h) * D, c.cible[2] + Math.cos(c.h) * Math.cos(c.a) * D]; return { oeil: o, cible: c.cible, f: c.f ?? 2.9 }; }
  dessiner(t, calcul, { surligne, vif = 0, dpr = 1, holo = true } = {}) {
    if (!this.r.gl) return null;
    this.r.taille(dpr); const C = this.camera(), n = nrm(sub(C.oeil, C.cible)), d = nrm(cross([0, 1, 0], n)); this.axes = { n, d, h: cross(n, d) };
    const s = this.etat(t, calcul, surligne, vif);
    this.r.image({ cam: C, veh: this.veh, blocs: s.blocs, torche: s.torche, feux: t >= calcul.allume ? 1 : 0, etincelles: s.etin, holo }); return s.poses;
  }
}
const arc = (a, b, k, h) => { const p = mel3(a, b, k); const l = Math.min(1, Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]) * 1.4); const sommet = Math.max(a[1], b[1]) + h * l, y = k < .5 ? mel(a[1], sommet, Math.sin(k * Math.PI)) : mel(b[1], sommet, Math.sin(k * Math.PI)); return [p[0], y, p[2]]; };
export { UN };
