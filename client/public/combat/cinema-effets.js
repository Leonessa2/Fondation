// D1463 : fumées, flammes, traits, éclats, lumières et traces du replay en 3D. Un seul lot trié du plus loin au plus près.
const MAX = 3900;
/** Genres : 0 lueur, 1 trait, 2 planche animée, 3 anneau, 4 filet de terre. Planches (outils/modeles3d/feu.mjs, sauf 3) : 0 boule de
 *  feu, 1 poussière, 2 fumée noire, 3 acide, 4 langues de feu, 5 gerbe de terre, 6 flammes entretenues. 0, 4, 5, 6 : p est leur pied. */
export class Effets {
  constructor(hauteur) { this.h = hauteur; this.L = []; this.D = new Float32Array(MAX * 16); this.n = 0; this.lum = []; this.brules = new Float32Array(96); this.nb = 0; this.secousse = 0; this.flash = 0; this.Lp = new Float32Array(32); this.Lc = new Float32Array(24); this.r = Math.random; this.debris = []; this.foyers = new Map(); this.tour = 0; this.sable = [1, .88, .72]; }
  a(o) { if (this.L.length < MAX - 200) { o.t = o.t || 0; o.v = o.v || [0, 0, 0]; o.g = o.g || 0; o.f = o.f || 0; o.rot = o.rot ?? this.r() * 6.3; o.vr = o.vr || 0; o.m ??= this.r() < .5 ? 1 : 0; this.L.push(o); } return o; }
  lumiere(p, r, c, vie) { this.lum.push({ p: [...p], r, c, t: 0, vie }); }
  brule(x, z, r, f = 1) { const i = (this.nb++ % 24) * 4; this.brules.set([x, z, r, f], i); }
  lueur(p, t, c, vie, v) { this.a({ k: 0, p: [...p], s0: t, s1: t * .4, c, vie, v }); }
  trait(p, ax, l, c, a = 1, plein = 0) { this.a({ k: 1, p: [...p], ax, s0: l, s1: l, c, al: a, vie: 1e-4, plein }); }
  etincelles(p, n, v, c = [9, 4.2, 1.1], t = .010, h = 1) { for (let i = 0; i < n; i++) { const a = this.r() * 6.283, e = this.r() ** .6 * 1.4, q = v * (.35 + this.r()); this.a({ k: 1, etin: 1, p: [...p], v: [Math.cos(a) * Math.cos(e) * q, Math.sin(e) * q * h, Math.sin(a) * Math.cos(e) * q], g: 6, f: .9, s0: t, s1: t * .3, c, vie: .35 + this.r() * .8 }); } }
  fumee(p, t, n = 1, noir = 1, v = .8, vie = 3.4, al = .55) { for (let i = 0; i < n; i++) this.a({ k: 2, co: noir ? 2 : 1, p: [p[0] + (this.r() - .5) * t, p[1] + this.r() * t * .4, p[2] + (this.r() - .5) * t], v: [.25 + (this.r() - .5) * .3, v * (.6 + this.r() * .7), (this.r() - .5) * .3], f: .35, s0: t * .55, s1: t * (2.0 + this.r()), c: noir ? [.55, .52, .5] : this.sable, al, vie: vie * (.7 + this.r() * .6), vr: (this.r() - .5) * .5 }); }
  poussiere(p, t, al = .35, c = this.sable) { this.a({ k: 2, co: 1, p: [p[0], p[1] + t * .25, p[2]], v: [(this.r() - .5) * .5, .12 + this.r() * .18, (this.r() - .5) * .5], f: .8, s0: t * .7, s1: t * (2.4 + this.r() * 1.6), c, al: al * .62, vie: 1.4 + this.r() * 1.8, vr: (this.r() - .5) * .4 }); }
  /** Bouche à feu : éclair, souffle, lumière. */
  bouche(p, d, t, c) { this.lueur(p, t * 3.2, [c[0] * .9, c[1] * .8, c[2] * .8], .07); this.a({ k: 1, p: [...p], ax: [d[0] * t * 3, d[1] * t * 3, d[2] * t * 3], s0: t * .55, s1: t * .2, c: [c[0] * 2 + 2, c[1] * 1.6 + 1.6, c[2] * 1.4 + 1], vie: .07, plein: 1, al: 1 }); if (t > .10) { this.a({ k: 2, co: 1, p: [...p], v: [d[0] * 1.6, .25, d[2] * 1.6], f: 2.2, s0: t * .8, s1: t * 4, c: [1, .95, .9], al: .30, vie: .9 }); this.lumiere(p, 3.2, [c[0] * 5, c[1] * 5, c[2] * 5], .10); } }
  /** Explosion de rayon r. sol : elle brûle le sol et lève la terre. terre : un obus dans le sol, presque sans flamme. */
  explose(p, r, { sol = 1, noir = 1, eclats = 1, terre = 0 } = {}) {
    r *= this.ech || 1; this.tour++; const gros = r > .6, pied = [p[0], sol ? this.h(p[0], p[2]) - r * .08 : p[1] - r * .9, p[2]], pen = () => (this.r() - .5) * .22, larg = .88 + this.r() * .24;
    this.lueur(p, r * 3.2, [9, 5.6, 2.8], .075); this.lueur(p, r * 1.7, [3.2, 1.3, .35], .30);
    if (!terre) this.a({ k: 2, co: gros && this.tour % 3 ? 0 : 4, p: [...pied], v: [0, sol ? 0 : r * .25, 0], f: .8, s0: r * (gros ? 1.75 : 1.65) * larg, s1: r * (gros ? 2.35 : 2.25) * larg, rot: pen(), c: [1, .94, .88], al: 1, vie: (gros ? 1.9 : 1.25) + r * .7 });
    if (gros && !terre) for (let i = 0; i < (r > 1.1 ? 3 : 1); i++) { const a = this.r() * 6.283, q = r * (.5 + this.r() * .6); this.a({ k: 2, co: 4, p: [pied[0] + Math.cos(a) * q, pied[1] + (sol ? 0 : this.r() * r), pied[2] + Math.sin(a) * q], s0: r * 1.1, s1: r * 1.7, rot: pen(), c: [1, .94, .88], al: 1, vie: 1.5 + r * .6, t: -.10 - i * .16 - this.r() * .1 }); }
    if (noir && r > .3) this.a({ k: 2, co: 2, p: [p[0], pied[1] + r * 1.3, p[2]], v: [.22, .42 + r * .22, 0], f: .25, s0: r * .75, s1: r * 1.7, rot: pen(), c: [.62, .58, .55], al: .72, vie: 4 + r * 1.6, t: -.55 });
    this.etincelles(p, Math.round(10 + r * 38) * eclats, 2.6 + r * 3.8, [11, 5, 1.2], .007 + r * .006);
    if (sol) {
      this.a({ k: 3, p: [p[0], this.h(p[0], p[2]) + .05, p[2]], ax: [0, 1, 0], s0: r * .4, s1: r * 4.6, c: [1.1, .85, .6], al: .16, vie: .30, voile: .5 }); this.brule(p[0], p[2], r * (terre ? 1.0 : 1.5), terre ? .75 : 1);
      this.a({ k: 2, co: 5, p: [...pied], s0: r * (terre ? 1.7 : 1.5), s1: r * (terre ? 2.5 : 2.2), rot: pen(), c: this.sable.map((v) => v * .72), al: terre ? 1 : .8, vie: 1.35 + r * .5 }); this.mottes(p, Math.max(.25, r), Math.round((terre ? 12 : 7) + r * 9));
      for (let i = 0; i < 4 + r * 4; i++) { const a = this.r() * 6.283; this.a({ k: 2, co: 1, p: [p[0] + Math.cos(a) * r * .5, p[1] + r * .12, p[2] + Math.sin(a) * r * .5], v: [Math.cos(a) * r * 3.4, .12 + this.r() * r * .5, Math.sin(a) * r * 3.4], f: 2.4, s0: r * .30, s1: r * (.9 + this.r() * .6), rot: pen(), c: this.sable, al: .34, vie: 1.6 + this.r() * 1.6 }); }
    }
    if (r > .35) for (let i = 0; i < Math.min(16, r * 14); i++) { const a = this.r() * 6.283, v = 1.6 + this.r() * 3.4 * r; this.debris.push({ p: [...p], v: [Math.cos(a) * v, 2 + this.r() * 3.8, Math.sin(a) * v], a: this.r() * 6, w: (this.r() - .5) * 14, s: .012 + this.r() ** 2 * .060 * (.5 + r), t: 0, vie: 2.4 + this.r() * 2, m: (this.r() * 3) | 0, traine: this.r() < .45 }); }
    this.lumiere([p[0], p[1] + r * .6, p[2]], 3 + r * 7, [22 * r + 6, 10 * r + 2.6, 2.6 * r + .5], .55 + r * .4); this.secousse = Math.min(1, this.secousse + r * .5); this.souffle?.(p, r);
  }
  /** Un feu qui dure : à rappeler à chaque image tant qu'il brûle ; il s'éteint seul. */
  feu(cle, p, s, al = 1) { let o = this.foyers.get(cle); if (!o) { o = this.a({ k: 2, co: 6, p: [...p], s0: s, s1: s, c: [.8, .75, .7], al: .01, vie: 1e9, rot: 0, bt: this.r() * 64, boucle: 20 + this.r() * 8 }); this.foyers.set(cle, o); } o.p = [...p]; o.s0 = o.s1 = s; o.veut = al; o.vu = .12; if (this.r() < .05) this.lumiere([p[0], p[1] + s * .4, p[2]], 1.6 + s * 3, [6, 2.3, .5], .30); if (this.r() < .10) this.a({ k: 0, p: [p[0] + (this.r() - .5) * s * .5, p[1] + s * .5, p[2]], v: [.25, .5 + this.r() * .6, (this.r() - .5) * .3], f: .4, s0: .020, s1: .012, c: [8, 3, .6], vie: 1.4 }); }
  /** Mottes et filets de terre lancés d'un impact. */
  mottes(p, r, n, c) { for (let i = 0; i < n; i++) { const a = this.r() * 6.283, e = .75 + this.r() * .75, v = (2.2 + this.r() * 4.6) * Math.sqrt(r); this.a({ k: 4, etin: 2, p: [p[0], p[1] + .03, p[2]], v: [Math.cos(a) * Math.cos(e) * v, Math.sin(e) * v, Math.sin(a) * Math.cos(e) * v], g: 6.5, f: .5, s0: r * (.05 + this.r() * .06), s1: r * .13, c: c || this.sable.map((x) => x * .42), al: .95, vie: .7 + this.r() * .7, m: this.r() }); } }
  acide(p, r = .3) { for (let i = 0; i < 3; i++) this.a({ k: 2, co: 3, p: [p[0] + (this.r() - .5) * r, p[1] + .05, p[2] + (this.r() - .5) * r], v: [(this.r() - .5) * .8, .5, (this.r() - .5) * .8], f: 2, s0: r * .5, s1: r * 1.25, c: [1, 1, 1], al: .7, vie: .7 + this.r() * .4 }); this.etincelles(p, 12, 2.2, [1.4, 5, .5], .014); this.lumiere(p, 2.2, [1.5, 7, .8], .45); this.brule(p[0], p[2], r * 1.3, .55); }
  ichor(p, r = .2) { this.etincelles(p, 9, 1.8, [.50, .05, .13], .022, .8); for (let i = 0; i < 2; i++) this.a({ k: 2, co: 1, p: [...p], v: [(this.r() - .5) * .8, .35, (this.r() - .5) * .8], f: 2, g: .8, s0: r * .22, s1: r * .8, c: [.17, .013, .024], al: .50, vie: .5 }); this.mottes(p, r * .5, 4, [.16, .012, .025]); }
  pas(dt) {
    this.secousse *= Math.exp(-dt * 3.2); this.flash *= Math.exp(-dt * 7);
    for (let i = 3; i < 96; i += 4) if (this.brules[i] > .66) this.brules[i] -= dt * .085; // la terre refroidit
    this.lum = this.lum.filter((l) => (l.t += dt) < l.vie);
    const L = this.L; let j = 0; for (const [k, o] of this.foyers) { o.bt += dt * o.boucle; o.vu -= dt; o.al += ((o.vu > 0 ? o.veut : 0) - o.al) * Math.min(1, dt * 2.2); if (o.vu < 0 && o.al < .03) { o.vie = 0; this.foyers.delete(k); } }
    for (let i = 0; i < L.length; i++) { const o = L[i]; o.t += dt; if (o.t >= o.vie) continue; if (o.t > 0) { const k = Math.exp(-o.f * dt); for (let q = 0; q < 3; q++) { o.p[q] += o.v[q] * dt; o.v[q] *= k; } o.v[1] -= o.g * dt; o.rot += o.vr * dt; if (o.etin === 2) { if (o.v[1] < 0 && o.p[1] < this.h(o.p[0], o.p[2])) o.t = o.vie; } else if (o.etin) { const y = this.h(o.p[0], o.p[2]); if (o.p[1] < y) { o.p[1] = y + .01; o.v[1] *= -.35; o.v[0] *= .5; o.v[2] *= .5; } } } L[j++] = o; }
    L.length = j;
    this.debris = this.debris.filter((d) => { d.t += dt; for (let q = 0; q < 3; q++) d.p[q] += d.v[q] * dt; d.v[1] -= 7 * dt; d.a += d.w * dt; const y = this.h(d.p[0], d.p[2]); if (d.p[1] < y) { d.p[1] = y; d.v[1] *= -.3; d.v[0] *= .5; d.v[2] *= .5; d.w *= .4; } else if (d.traine && d.t < 1.1 && this.r() < dt * 26) this.a({ k: 2, co: 2, p: [...d.p], v: [0, .2, 0], f: 1, s0: .05, s1: .20, c: [.6, .56, .52], al: .5, vie: .7 }); return d.t < d.vie; });
  }
  /** Range les effets du plus loin au plus près et choisit les huit lumières qui comptent. */
  range(oeil, cible) {
    this.oeil = oeil;
    const D = this.D, L = this.L; for (const o of L) o.d = (o.p[0] - oeil[0]) ** 2 + (o.p[1] - oeil[1]) ** 2 + (o.p[2] - oeil[2]) ** 2; L.sort((a, b) => b.d - a.d);
    let n = 0; for (const o of L) { if (o.t < 0 || n >= MAX) continue; const u = Math.min(1, o.t / o.vie), i = n * 16, s = (o.s0 + (o.s1 - o.s0) * (o.k === 2 ? 1 - (1 - u) ** 2.4 : u)) * (o.k === 2 && (o.co === 1 || o.co === 2) ? 1.5 : 1); let al = o.al ?? 1, ax = o.ax; if (o.k === 0) al = (1 - u) * Math.min(1, o.d / 14); if (o.etin) { const q = o.etin === 2 ? .11 : .045; ax = [o.v[0] * q, o.v[1] * q, o.v[2] * q]; al = (o.al ?? 1) * (1 - u * u); } else if (o.k === 3) al *= (1 - u) ** 1.5; else if (o.k === 1 && o.vie > .01) al = 1 - u; if (o.k === 2) { if (o.co) al *= Math.min(1, u * 9); al *= Math.min(1, Math.max(0, (Math.sqrt(o.d) - s * .45) / (s * .9 + .4))); }
      const q = o.k === 0 || o.k === 3 ? al : 1; D[i] = o.p[0]; D[i + 1] = o.p[1]; D[i + 2] = o.p[2]; D[i + 3] = s; if (ax) { D[i + 4] = ax[0]; D[i + 5] = ax[1]; D[i + 6] = ax[2]; } else D[i + 4] = o.rot; D[i + 8] = o.c[0] * (o.k === 0 ? q : 1); D[i + 9] = o.c[1] * (o.k === 0 ? q : 1); D[i + 10] = o.c[2] * (o.k === 0 ? q : 1); D[i + 11] = al; D[i + 12] = o.k; D[i + 13] = o.k === 2 ? o.co : o.k === 1 ? (o.plein ? 1 : 0) : o.rot; D[i + 14] = o.boucle ? (o.bt / 64) % 1 : o.k === 2 ? (o.co === 3 ? .02 + u * .97 : .015 + (1 - (1 - u) ** 1.35) * .985) : o.k === 4 ? o.m : o.voile || 0; D[i + 15] = o.k === 0 ? s : o.m; n++; }
    this.n = n; for (let i = L.length - 1; i >= 0; i--) if (L[i].vie < 1e-3) L[i].t = 1; // les traits d'une seule image
    const P = this.lum.map((l) => ({ l, q: Math.max(...l.c) * (1 - l.t / l.vie) / (1 + ((l.p[0] - cible[0]) ** 2 + (l.p[2] - cible[2]) ** 2) * .02) })).sort((a, b) => b.q - a.q); this.Lp.fill(0); this.Lc.fill(0);
    for (let i = 0; i < Math.min(8, P.length); i++) { const { l } = P[i], k = (1 - l.t / l.vie) ** 1.6; this.Lp.set([...l.p, l.r], i * 4); const m = Math.min(1, 11 / Math.max(...l.c)); this.Lc.set(l.c.map((v) => v * k * m), i * 3); }
  }
}
