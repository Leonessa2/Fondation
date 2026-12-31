// L'ouverture d'une attaque : l'ennemi au loin, puis à hauteur d'œil, puis la colonie qui l'attend ; la caméra monte alors jusqu'à la vue de jeu, sans coupure.
// L'ennemi marche déjà quand on le découvre (vue.js le fait venir de loin). Les règles ne commencent à compter qu'à la montée.
import { BASE, ECH as E } from './terrain.js';
const mel = (a, b, u) => a + (b - a) * u, borne = (v, a, b) => Math.max(a, Math.min(b, v)), doux = (t) => { const u = borne(t, 0, 1); return u * u * (3 - 2 * u); }, tour = (d) => d - Math.round(d / 6.28319) * 6.28319;
export const MONTE = 2.8;

export class Ouverture {
  constructor(V, lieu) { this.V = V; this.lieu = lieu; this.i = -1; }
  /** Les premiers d'un groupe : leur place, leur cap, leur allure. n : combien on en suit. */
  tete(ent, n = 4) {
    const L = this.V.mobiles.filter((o) => o.e.ent === ent && !o.cache && !o.mort && !o.e.gal); if (!L.length) return null; const av = (o) => (o.air ? -Math.hypot(o.x - BASE.x, o.z - BASE.z) : o.e.etat ? o.e.d : -(o.e.loin || 0)); L.sort((a, b) => av(b) - av(a));
    const G = L.slice(0, n), m = (f) => G.reduce((s, o) => s + f(o), 0) / G.length, a = L[0].a, x = m((o) => o.x), z = m((o) => o.z), e = L[0].e;
    return { x, z, y: L[0].air ? m((o) => o.y) : this.lieu.h(x, z), c: Math.cos(a), s: -Math.sin(a), v: e.S.v, k: L[0].k, un: L[0], air: L[0].air, char: e.S.char, gros: e.S.lourd };
  }
  /** Le relief ne cache jamais ce que l'on filme : l'œil se hausse juste ce qu'il faut. */
  degage(o, v, marge = .16) { let y = o[1]; for (let i = 0; i < 9; i++) { const t = i / 10, h = this.lieu.h(mel(o[0], v[0], t), mel(o[2], v[2], t)) + marge * (1 - t * .6); y = Math.max(y, (h - v[1] * t) / (1 - t)); } o[1] = y; return o; }
  /** Choisit les plans selon ce qui arrive. groupes : combien de groupes compte l'attaque. */
  lance(groupes) {
    const { V } = this, ent = [...Array(groupes).keys()].filter((i) => V.sim.E.some((e) => e.ent === i && !e.gal)); if (!ent.length) return 0; this.haut = innerHeight > innerWidth ? 1 : 0; /* téléphone tenu droit : tout se range l'un au-dessus de l'autre */ const a = ent[0], b = ent[1] ?? a; this.P = [];
    const S = V.sim.E.find((e) => e.ent === a).S, S2 = V.sim.E.find((e) => e.ent === b).S; this.P.push(S.air ? this.passeAir(a, S) : this.horizon(a, S), S2.air ? this.escorte(b) : S2.char ? this.roues(b) : this.passe(b, S2)); const g = V.mobiles.filter((o) => o.e.S.poids >= 12 && o.e.S !== S && o.e.S !== S2 && !o.e.gal).sort((p, q) => q.e.S.poids - p.e.S.poids)[0]; if (g) this.P.push(this.geant(g)); const o = this.ouvrages(ent); if (o) this.P.push(o); this.P.push(this.riposte(a));
    V.reste = this.P.reduce((s, p) => s + p.d, 0); V.alerte = null; this.i = 0; this.s = 0; this.t = V.t; this.neuf = 1; this.ral = 1; this.fini = 0; return 1;
  }
  /** Au loin : l'horizon écrasé par une longue focale, et la masse qui grossit. */
  horizon(ent, S) {
    const d = S.lourd ? 3.4 : 3; let P; return { d, ouv: .35, fait: (s) => { const G = this.tete(ent, 5); if (!G) return null; if (!P) { const l = G.v * d + (S.char ? 11 : S.lourd ? 10 : 9) * E; P = [G.x + G.c * l - G.s * 1.9 * E, 0, G.z + G.s * l + G.c * 1.9 * E]; P[1] = this.lieu.h(P[0], P[2]) + .42 * E; } const g = s * .16 * E, r = G.k * (S.lourd ? .8 : .7), o = [P[0] - G.s * g, P[1] + s * .03, P[2] + G.c * g], v = [G.x - G.c * 1.2 * E, G.y + r + .10 * E, G.z - G.s * 1.2 * E]; return { o: this.degage(o, v, .10), v, fov: mel(S.lourd ? .27 : .24, .20, doux(s / d)) }; } };
  }
  /** Au ras du sol : l'œil est posé au bord de leur chemin, ils passent dessus. Le temps ralentit quand les premiers arrivent. */
  passe(ent, S) {
    const d = S.lourd ? 3.2 : 2.6; let P; return { d, ouv: .55, fait: (s, dt) => {
      const G = this.tete(ent, 1); if (!G) return null; if (!P) { const l = G.v * d * .70, w = (S.lourd ? 1.75 : 1.12) * E; P = [G.x + G.c * l - G.s * w, 0, G.z + G.s * l + G.c * w]; P[1] = this.lieu.h(P[0], P[2]) + (S.lourd ? .12 : .13); P.g = G; }
      const X = P[0] - G.x, Z = P[2] - G.z, av = (X * G.c + Z * G.s) / E; this.ral = av < 1.5 && av > -1.2 ? .5 : 1; this.V.e.secousse = Math.max(this.V.e.secousse, (S.lourd ? .30 + .35 * Math.max(0, Math.sin(this.V.t * 7)) ** 6 : .26) * borne(1.6 - Math.abs(av) * .3, 0, 1));
      // le regard suit les premiers jusqu'à l'œil, puis revient sur le flot qui les suit
      const w = doux((.9 - av) / 1.6), q = mel(.1, -2.6, w) * E, v = [G.x + G.c * q, G.y + G.k * (S.lourd ? 1.0 : .62), G.z + G.s * q]; return { o: [...P], v, fov: S.lourd ? 1.12 : 1.02, mou: 5 }; } };
  }
  /** Le plus gros, vu d'en bas : l'œil recule devant lui, presque sous sa tête. */
  geant(g) { const d = 2.8; return { d, ouv: .3, fait: (s) => { if (g.cache || g.mort) return null; const u = doux(s / d), c = Math.cos(g.a), n = -Math.sin(g.a), D = g.air ? Math.max(2.6 * g.k, (g.y - this.lieu.h(g.x, g.z)) * 1.6) : 3.2 * g.k, l = mel(1.15, .74, u) * D, w = .42 * D, x = g.x + c * l - n * w, z = g.z + n * l + c * w, y = g.air ? g.y : this.lieu.h(g.x, g.z) + g.k * .8; this.ral = .7; this.V.e.secousse = Math.max(this.V.e.secousse, .22 + .2 * u); const v = [g.x + c * g.k * .3, g.air ? mel(this.lieu.h(x, z), y, .70) : y, g.z + n * g.k * .3]; return { o: this.degage([x, this.lieu.h(x, z) + .40 * E, z], v), v, fov: g.air ? .96 : mel(.62, .74, u), mou: 7 }; } }; }
  /** Au niveau des roues : l'œil roule à côté du premier véhicule. */
  roues(ent) { const d = 2.8; let G0; return { d, ouv: .5, fait: (s) => { const G = this.tete(ent, 1); if (!G) return null; G0 ||= G; const u = doux(s / d), l = mel(1.9, .2, u) * G.k / .5, w = -Math.sign(G.un.e.lat || 1) * -1 * (1.05 * E + G.k * .55); return { o: this.degage([G.x + G.c * l - G.s * w, G.y + .14, G.z + G.s * l + G.c * w], [G.x, G.y + .14, G.z], .10), v: [G.x - G.c * mel(.2, .9, u) * E, G.y + G.k * .46, G.z - G.s * mel(.2, .9, u) * E], fov: .92 }; } }; }
  /** Une formation de face : elle grossit, puis passe au-dessus de l'œil. */
  passeAir(ent, S) { const d = 3; let P; return { d, ouv: .3, fait: (s) => { const G = this.tete(ent, 1); if (!G) return null; if (!P) { const l = Math.max(6.2, G.v * d * .92); P = [G.x + G.c * l - G.s * .7 * E, 0, G.z + G.s * l + G.c * .7 * E]; P[1] = Math.max(this.lieu.h(P[0], P[2]) + .5, G.y - 1.1 * E); } const av = (P[0] - G.x) * G.c + (P[2] - G.z) * G.s; if (av < 2.5) this.V.e.secousse = Math.max(this.V.e.secousse, .4); return { o: [...P], v: [G.x, G.y + .1, G.z], fov: mel(.40, .66, doux(1 - av / 7)), mou: 12 }; } }; }
  /** Dans le sillage du premier appareil : le sol file dessous, la colonie grandit devant. */
  escorte(ent) { const d = 2.8; return { d, ouv: .2, fait: (s) => { const G = this.tete(ent, 1); if (!G) return null; const u = doux(s / d), k = Math.max(.8 * E, G.k / .55), l = mel(1.5, 2.7, u) * k, w = mel(1.25, .55, u) * k; return { o: [G.x - G.c * l - G.s * w, Math.max(this.lieu.h(G.x, G.z) + .5, G.y + .42 * k), G.z - G.s * l + G.c * w], v: [G.x + G.c * 5, G.y - .45, G.z + G.s * 5], fov: .95, mou: 7 }; } }; }
  /** Ce que la colonie a bâti : l'œil file au ras de la tranchée la mieux armée, vers la colonie, et chaque piège s'essaie devant lui. */
  ouvrages(ent) {
    const { V } = this, G = (V.pg || []).filter((g) => !g.ombre && !g.ch), X = [...G.map((g) => [g.x, g.z, 1, g]), ...V.canons.filter((c) => Math.hypot(c.x - BASE.x, c.z - BASE.z) > BASE.r + 2).map((c) => [c.x, c.z, .8]), ...(V.abrisK || []).map((b) => [b.x, b.z, 1.2])]; if (!X.length) return null; const P = {}, LONG = 13; let B = null;
    const leurs = new Set(V.sim.E.filter((e) => e.R && ent.includes(e.ent) && !e.S.air).map((e) => e.R)), S_ = V.sim.T; for (const r of [...leurs, ...S_.fronts().map((f) => S_.route(f))]) { const pr = leurs.has(r) ? 1.6 : 1; const N = Math.ceil(r.L), W = Array.from({ length: N + 1 }, (_, i) => { r.point(i, 0, 0, P); let s = 0; for (const [x, z, k] of X) { const d = Math.hypot(x - P.x, z - P.z); if (d < 3) s += k * pr * (1 - d / 3); } return s; }); for (let i = 0; i <= Math.max(0, N - LONG); i++) { let s = i * .002; for (let j = i; j <= Math.min(N, i + LONG); j++) s += W[j]; if (!B || s > B.s) B = { s, r, a: Math.max(0, i - 2), b: Math.min(r.L - 1, i + LONG) }; } } if (!B || B.s < 1) return null;
    const d = 3.8, vus = new Set(); return { d, ouv: .22, fait: (s) => { const q = mel(B.a, B.b, borne(s / d, 0, 1)), o = {}, v = {}; B.r.point(q, 0, 0, o); const O = [o.x, 0, o.z]; B.r.point(Math.min(B.r.L, q + 3.4), 0, 0, v); O[1] = this.lieu.h(o.x, o.z) + 1.55; for (const g of G) if (!vus.has(g) && Math.hypot(g.x - v.x, g.z - v.z) < 1.3) { vus.add(g); if (g.k !== 'baril' && g.k !== 'barricade') g.te = V.t; } const w = [v.x, this.lieu.h(v.x, v.z) + .25, v.z]; return { o: O, v: w, fov: 1.0, mou: 5 }; } };
  }
  /** Ce que la colonie met devant l'œil : ses points entre lui et la tourelle, dans le cadre. */
  masque(o, v, l) {
    const m = this.lieu.col, V = new DataView(m.V.buffer || m.V, m.V.byteOffset || 0, m.V.byteLength), s = this.V.s, k = s.k * m.dem / 32767, D = [v[0] - o[0], v[1] - o[1], v[2] - o[2]], n = Math.hypot(...D), F = D.map((q) => q / n), h = Math.hypot(F[0], F[2]), R = [-F[2] / h, F[0] / h]; let c = 0;
    for (let i = 0; i < V.byteLength; i += 60) { const X = s.x + V.getInt16(i, true) * k - o[0], Y = s.y + V.getInt16(i + 2, true) * k - o[1], Z = s.z + V.getInt16(i + 4, true) * k - o[2], t = X * F[0] + Y * F[1] + Z * F[2]; if (t < .12 || t > l) continue; const a = (X * R[0] + Z * R[1]) / t, b = (Y - t * F[1]) / h / t; if (Math.abs(a) < .50 && b > -.20 && b < .32) c += 1 / (t * t); }
    return c;
  }
  /** La colonie les attend : une tourelle se tourne vers eux, son canon pointé sur l'horizon. */
  riposte(ent) {
    const d = 2.6; let c, w, b0, G0, ps; return { d, ouv: .12, fait: (s) => {
      const G = this.tete(ent, G0?.air ? 3 : 5); if (!G) return null; G0 = G; const { V } = this; V.alerte = G; if (!b0) { const a = Math.atan2(G.z - BASE.z, G.x - BASE.x); b0 = 1; let m = 9; for (const q of V.canons) { const e = Math.abs(tour(Math.atan2(q.z - BASE.z, q.x - BASE.x) - a)) + Math.hypot(q.x - BASE.x, q.z - BASE.z) * .012; if (e < m) { m = e; c = q; } } if (m > 1.4) c = null; w = c && tour(Math.atan2(c.z - BASE.z, c.x - BASE.x) - a) > 0 ? 1 : -1; }
      const q = c || { x: BASE.x + (G.x - BASE.x) * .16, z: BASE.z + (G.z - BASE.z) * .16, y: this.lieu.y0 + 1.2 }, X = G.x - q.x, Z = G.z - q.z, l = Math.hypot(X, Z) || 1, C = X / l, N = Z / l, g = mel(1.12, .98, doux(s / d)) * (this.haut ? .40 : 1), r = mel(2.75, 2.35, doux(s / d)) + (this.haut ? .5 : 0);
      if (!V.passage) V.passage = { t: V.t, x: q.x, z: q.z, y: q.y + 1.22 + this.haut * .55, C, N }; // nos appareils passent au-dessus de l'œil, vers eux
      const vu = ([w, dr, dh]) => { const R = r + dr, x = q.x - C * R - N * g * w, z = q.z - N * R + C * g * w; return { o: [x, Math.max(this.lieu.h(x, z) + .35, q.y + 1.22 + dh + this.haut * .55), z], v: [q.x + C * 4, q.y + (G.air ? .80 : .10) + dh * .35, q.z + N * 4], fov: .60 + (dr < 0 ? .12 : 0) }; };
      // une cheminée devant la tourelle : on passe de l'autre côté, ou plus près, ou un peu plus haut
      if (!ps) { let m = 1e9; for (const P of [[w, 0, 0], [-w, 0, 0], [w, -.7, .1], [-w, -.7, .1], [w, 0, .7], [-w, 0, .7]]) { const f = vu(P), e = c ? this.masque(f.o, f.v, Math.hypot(q.x - f.o[0], q.z - f.o[2]) - .55) * 1.0 : 0; if (e < m * .6) { m = e; ps = P; } if (m < 25) break; } this.gene = m; } return vu(ps); } };
  }
  /** Un geste du joueur : on coupe tout droit sur la montée. */
  saute() { if (this.i < 0 || this.i >= this.P.length) return; if (this.i < this.P.length - 1) { this.i = this.P.length - 1; this.s = this.P[this.i].d * .8; this.neuf = 1; this.k = this.tire(0); } this.i = this.P.length; this.s = 0; this.V.reste = 0; }
  tire(dt) {
    const p = this.P[this.i], f = p.fait(this.s, dt); if (!f) return this.k; f.ouv = p.ouv; if (this.neuf) { this.neuf = 0; return f; } const u = 1 - Math.exp(-dt * (f.mou || 6)), K = this.k; f.v = f.v.map((v, i) => mel(K.v[i], v, u)); f.o = f.o.map((v, i) => mel(K.o[i], v, 1 - Math.exp(-dt * 14))); return f;
  }
  /** L'image d'après. but : l'œil de la vue de jeu, où tout finit. Rend rien quand c'est fini. */
  pas(but, fov) {
    const t = this.V.t, dt = Math.max(0, t - this.t), n = this.P.length; this.t = t; this.s += dt; if (this.i < n && this.s >= this.P[this.i].d) { this.s -= this.P[this.i].d; this.ral = 1; if (++this.i < n) this.neuf = 1; else this.V.reste = 0; }
    if (this.i < n) { this.k = this.tire(dt) || this.k; if (!this.k) return null; const K = this.haut ? { ...this.k, fov: this.k.fov * (this.k.fov < .9 ? 1.28 : 1.1) } : this.k, l = Math.hypot(K.v[0] - K.o[0], K.v[1] - K.o[1], K.v[2] - K.o[2]) * (K.fov || .8), h = (a, b) => (Math.sin(t * a + b) + .6 * Math.sin(t * a * 1.7 + b * 2)) * l * .006; /* tenue à l'épaule */ return { ...K, v: [K.v[0] + h(1.3, 0), K.v[1] + h(1.7, 2), K.v[2] + h(1.1, 4)] }; }
    const u = this.s / MONTE; if (u >= 1 || !this.k) { this.i = -1; this.V.alerte = null; return null; } const w = doux(u), h = doux(Math.min(1, u * 1.25)), K = this.haut ? { ...this.k, fov: this.k.fov * (this.k.fov < .9 ? 1.28 : 1.1) } : this.k; return { o: [mel(K.o[0], but.o[0], w), mel(K.o[1], but.o[1], h), mel(K.o[2], but.o[2], w)], v: K.v.map((v, i) => mel(v, but.v[i], doux(Math.min(1, u * 1.15)))), fov: mel(K.fov, fov, w), ouv: K.ouv * (1 - w) };
  }
  get monte() { return this.i >= 0 && this.i >= this.P.length; }
}
