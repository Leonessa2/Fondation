// D1463 : fumées, flammes, traits, éclats, lumières et traces du replay en 3D. Un seul lot trié du plus loin au plus près.
const MAX = 3900;
/** Genres : 0 lueur, 1 trait, 2 planche animée (couche 0 explosion, 1 poussière, 2 fumée noire, 3 acide), 3 anneau. */
export class Effets {
  constructor(hauteur) { this.h = hauteur; this.L = []; this.D = new Float32Array(MAX * 16); this.n = 0; this.lum = []; this.brules = new Float32Array(96); this.nb = 0; this.secousse = 0; this.flash = 0; this.Lp = new Float32Array(32); this.Lc = new Float32Array(24); this.r = Math.random; this.debris = []; this.sable = [1, .88, .72]; }
  a(o) { if (this.L.length < MAX - 200) { o.t = o.t || 0; o.v = o.v || [0, 0, 0]; o.g = o.g || 0; o.f = o.f || 0; o.rot = o.rot ?? this.r() * 6.3; o.vr = o.vr || 0; o.m = this.r() < .5 ? 1 : 0; this.L.push(o); } return o; }
  lumiere(p, r, c, vie) { this.lum.push({ p: [...p], r, c, t: 0, vie }); }
  brule(x, z, r, f = 1) { const i = (this.nb++ % 24) * 4; this.brules.set([x, z, r, f], i); }
  lueur(p, t, c, vie, v) { this.a({ k: 0, p: [...p], s0: t, s1: t * .4, c, vie, v }); }
  trait(p, ax, l, c, a = 1, plein = 0) { this.a({ k: 1, p: [...p], ax, s0: l, s1: l, c, al: a, vie: 1e-4, plein }); }
  etincelles(p, n, v, c = [9, 4.2, 1.1], t = .010, h = 1) { for (let i = 0; i < n; i++) { const a = this.r() * 6.283, e = this.r() ** .6 * 1.4, q = v * (.35 + this.r()); this.a({ k: 1, etin: 1, p: [...p], v: [Math.cos(a) * Math.cos(e) * q, Math.sin(e) * q * h, Math.sin(a) * Math.cos(e) * q], g: 6, f: .9, s0: t, s1: t * .3, c, vie: .35 + this.r() * .8 }); } }
  fumee(p, t, n = 1, noir = 1, v = .8, vie = 3.4, al = .55) { for (let i = 0; i < n; i++) this.a({ k: 2, co: noir ? 2 : 1, p: [p[0] + (this.r() - .5) * t, p[1] + this.r() * t * .4, p[2] + (this.r() - .5) * t], v: [.25 + (this.r() - .5) * .3, v * (.6 + this.r() * .7), (this.r() - .5) * .3], f: .35, s0: t * .55, s1: t * (2.0 + this.r()), c: noir ? [.55, .52, .5] : this.sable, al, vie: vie * (.7 + this.r() * .6), vr: (this.r() - .5) * .5 }); }
  poussiere(p, t, al = .35, c = this.sable) { this.a({ k: 2, co: 1, p: [p[0], p[1] + t * .25, p[2]], v: [(this.r() - .5) * .5, .12 + this.r() * .18, (this.r() - .5) * .5], f: .8, s0: t * .7, s1: t * (2.4 + this.r() * 1.6), c, al: al * .62, vie: 1.4 + this.r() * 1.8, vr: (this.r() - .5) * .4 }); }
  /** Bouche à feu : éclair, souffle, lumière. */
  bouche(p, d, t, c) { this.lueur(p, t * 3.2, [c[0] * .9, c[1] * .8, c[2] * .8], .07); this.a({ k: 1, p: [...p], ax: [d[0] * t * 3, d[1] * t * 3, d[2] * t * 3], s0: t * .55, s1: t * .2, c: [c[0] * 2 + 2, c[1] * 1.6 + 1.6, c[2] * 1.4 + 1], vie: .07, plein: 1, al: 1 }); if (t > .10) { this.a({ k: 2, co: 1, p: [...p], v: [d[0] * 1.6, .25, d[2] * 1.6], f: 2.2, s0: t * .8, s1: t * 4, c: [1, .95, .9], al: .30, vie: .9 }); this.lumiere(p, 3.2, [c[0] * 5, c[1] * 5, c[2] * 5], .10); } }
  /** Explosion de rayon r. sol : elle brûle le sol et lève la terre. */
  explose(p, r, { sol = 1, noir = 1, eclats = 1 } = {}) {
    r *= this.ech || 1; const n = r > .8 ? 9 : r > .4 ? 5 : 3;
    this.lueur(p, r * 3.4, [9, 5.2, 2.4], .11); this.lueur(p, r * 2.0, [3.6, 1.4, .35], .45);
    for (let i = 0; i < n; i++) { const a = this.r() * 6.283, q = i ? r * (.2 + this.r() * .55) : 0; this.a({ k: 2, co: 0, p: [p[0] + Math.cos(a) * q, p[1] + r * .25 + (i ? this.r() * r * .7 : 0), p[2] + Math.sin(a) * q], v: [Math.cos(a) * r * .8, r * (.5 + this.r() * .9), Math.sin(a) * r * .8], f: 1.6, s0: r * (i ? .55 : .9), s1: r * (i ? 1.15 + this.r() * .5 : 1.9), c: [.60, .56, .52], al: 1, vie: (.9 + this.r() * .8) * (.7 + r * .5), t: -i * .035, vr: (this.r() - .5) * .5 }); }
    if (noir) this.fumee([p[0], p[1] + r * .5, p[2]], r * .9, r > .5 ? 4 : 2, 1, .9 + r * .5, 3.2 + r * 1.5, .5);
    this.etincelles(p, Math.round(12 + r * 34) * eclats, 2.4 + r * 3.2, [11, 5, 1.2], .008 + r * .007);
    if (sol) { this.a({ k: 3, p: [p[0], this.h(p[0], p[2]) + .05, p[2]], ax: [0, 1, 0], s0: r * .4, s1: r * 4.2, c: [1.1, .85, .6], al: .22, vie: .34, voile: .5 }); this.brule(p[0], p[2], r * 1.5); for (let i = 0; i < 4 + r * 6; i++) { const a = this.r() * 6.283; this.a({ k: 2, co: 1, p: [p[0] + Math.cos(a) * r * .4, p[1] + .05, p[2] + Math.sin(a) * r * .4], v: [Math.cos(a) * r * 3.2, .3 + this.r() * r * 2.4, Math.sin(a) * r * 3.2], f: 2.6, g: .4, s0: r * .3, s1: r * (.9 + this.r() * .8), c: this.sable, al: .42, vie: 1 + this.r() * 1.4 }); } }
    if (r > .35) for (let i = 0; i < Math.min(14, r * 13); i++) { const a = this.r() * 6.283, v = 1.6 + this.r() * 3 * r; this.debris.push({ p: [...p], v: [Math.cos(a) * v, 2 + this.r() * 3.4, Math.sin(a) * v], a: this.r() * 6, w: (this.r() - .5) * 14, s: .012 + this.r() ** 2 * .055 * (.5 + r), t: 0, vie: 2.4 + this.r() * 2, m: (this.r() * 3) | 0, traine: this.r() < .45 }); }
    this.lumiere([p[0], p[1] + r * .6, p[2]], 3 + r * 7, [22 * r + 6, 10 * r + 2.6, 2.6 * r + .5], .55 + r * .4); this.secousse = Math.min(1, this.secousse + r * .5);
  }
  acide(p, r = .3) { for (let i = 0; i < 3; i++) this.a({ k: 2, co: 3, p: [p[0] + (this.r() - .5) * r, p[1] + .05, p[2] + (this.r() - .5) * r], v: [(this.r() - .5) * .8, .5, (this.r() - .5) * .8], f: 2, s0: r * .7, s1: r * 1.6, c: [1, 1, 1], al: .85, vie: .7 + this.r() * .4 }); this.etincelles(p, 12, 2.2, [1.4, 5, .5], .014); this.lumiere(p, 2.2, [1.5, 7, .8], .45); this.brule(p[0], p[2], r * 1.3, .55); }
  ichor(p, r = .2) { this.etincelles(p, 9, 1.8, [.50, .05, .13], .022, .8); this.a({ k: 2, co: 2, p: [...p], v: [0, .3, 0], f: 1.5, s0: r * .5, s1: r * 1.7, c: [1.5, .22, .42], al: .6, vie: .6 }); }
  pas(dt) {
    this.secousse *= Math.exp(-dt * 3.2); this.flash *= Math.exp(-dt * 7);
    for (let i = 3; i < 96; i += 4) if (this.brules[i] > .66) this.brules[i] -= dt * .085; // la terre refroidit
    this.lum = this.lum.filter((l) => (l.t += dt) < l.vie);
    const L = this.L; let j = 0;
    for (let i = 0; i < L.length; i++) { const o = L[i]; o.t += dt; if (o.t >= o.vie) continue; if (o.t > 0) { const k = Math.exp(-o.f * dt); for (let q = 0; q < 3; q++) { o.p[q] += o.v[q] * dt; o.v[q] *= k; } o.v[1] -= o.g * dt; o.rot += o.vr * dt; if (o.etin) { const y = this.h(o.p[0], o.p[2]); if (o.p[1] < y) { o.p[1] = y + .01; o.v[1] *= -.35; o.v[0] *= .5; o.v[2] *= .5; } } } L[j++] = o; }
    L.length = j;
    this.debris = this.debris.filter((d) => { d.t += dt; for (let q = 0; q < 3; q++) d.p[q] += d.v[q] * dt; d.v[1] -= 7 * dt; d.a += d.w * dt; const y = this.h(d.p[0], d.p[2]); if (d.p[1] < y) { d.p[1] = y; d.v[1] *= -.3; d.v[0] *= .5; d.v[2] *= .5; d.w *= .4; } else if (d.traine && d.t < 1.1 && this.r() < dt * 26) this.a({ k: 2, co: 2, p: [...d.p], v: [0, .2, 0], f: 1, s0: .05, s1: .20, c: [.6, .56, .52], al: .5, vie: .7 }); return d.t < d.vie; });
  }
  /** Range les effets du plus loin au plus près et choisit les huit lumières qui comptent. */
  range(oeil, cible) {
    this.oeil = oeil;
    const D = this.D, L = this.L; for (const o of L) o.d = (o.p[0] - oeil[0]) ** 2 + (o.p[1] - oeil[1]) ** 2 + (o.p[2] - oeil[2]) ** 2; L.sort((a, b) => b.d - a.d);
    let n = 0; for (const o of L) { if (o.t < 0 || n >= MAX) continue; const u = Math.min(1, o.t / o.vie), i = n * 16, s = o.s0 + (o.s1 - o.s0) * (o.k === 2 ? 1 - (1 - u) ** 2.4 : u); let al = o.al ?? 1, ax = o.ax; if (o.k === 0) al = (1 - u) * Math.min(1, o.d / 14); if (o.etin) { ax = [o.v[0] * .045, o.v[1] * .045, o.v[2] * .045]; al = 1 - u * u; } else if (o.k === 3) al *= (1 - u) ** 1.5; else if (o.k === 1 && o.vie > .01) al = 1 - u; if (o.k === 2) { if (o.co) al *= Math.min(1, u * 9); al *= Math.min(1, Math.max(0, (Math.sqrt(o.d) - s * .7) / (s * 1.3 + .4))); }
      const q = o.k === 0 || o.k === 3 ? al : 1; D[i] = o.p[0]; D[i + 1] = o.p[1]; D[i + 2] = o.p[2]; D[i + 3] = s; if (ax) { D[i + 4] = ax[0]; D[i + 5] = ax[1]; D[i + 6] = ax[2]; } else D[i + 4] = o.rot; D[i + 8] = o.c[0] * (o.k === 0 ? q : 1); D[i + 9] = o.c[1] * (o.k === 0 ? q : 1); D[i + 10] = o.c[2] * (o.k === 0 ? q : 1); D[i + 11] = al; D[i + 12] = o.k; D[i + 13] = o.k === 2 ? o.co : o.k === 1 ? (o.plein ? 1 : 0) : o.rot; D[i + 14] = o.k === 2 ? .02 + u * .97 : o.voile || 0; D[i + 15] = o.k === 0 ? s : o.m; n++; }
    this.n = n; for (let i = L.length - 1; i >= 0; i--) if (L[i].vie < 1e-3) L[i].t = 1; // les traits d'une seule image
    const P = this.lum.map((l) => ({ l, q: Math.max(...l.c) * (1 - l.t / l.vie) / (1 + ((l.p[0] - cible[0]) ** 2 + (l.p[2] - cible[2]) ** 2) * .02) })).sort((a, b) => b.q - a.q); this.Lp.fill(0); this.Lc.fill(0);
    for (let i = 0; i < Math.min(8, P.length); i++) { const { l } = P[i], k = (1 - l.t / l.vie) ** 1.6; this.Lp.set([...l.p, l.r], i * 4); const m = Math.min(1, 11 / Math.max(...l.c)); this.Lc.set(l.c.map((v) => v * k * m), i * 3); }
  }
}
