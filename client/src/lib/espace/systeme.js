// @ts-nocheck
// La vue Espace (D569) : le moteur de la maquette « Vue Espace » (maquettes/principale/project/Espace.dc.html,
// D145, D148, D149, D400 à D402), repris tel quel. Retiré : les flottes et les routes d'exemple de la maquette,
// la vue Galaxie (pas encore dans le jeu). Les chiffres inventés des fiches (colons, drapeaux) sont retirés.

/** Ce que la maquette attend de son cadre : un état et un rappel quand il change. */
class DCLogic {
  constructor(p) {
    this.props = p;
  }
  setState(o) {
    Object.assign(this.state, o);
    if (this.changed) this.changed();
  }
}

export class Systeme extends DCLogic {
  constructor(p) {
    super(p);
    this.FLEETS = [];
    // Les flottes du joueur en saut (D600) : { de, vers, depart, arrivee, decalage, label }, temps du jeu en secondes.
    this.routes = [];
    // La planète du colon (D684) : Teide, Aliare ou Celean ; les deux autres sont rivales.
    this.chezSoi = 'teide';
    this.state = { sys: 'helia', vw: 1000, vh: 760, fsel: null, traf: false, sel: null, offset: 0, playing: true, drag: false, clock: 'LUN · 06 h 00' };
    this.cam = { yaw: -0.5, pitch: 0.95, dist: 760, tx: 0, ty: 0, tz: 0 };
    this.camT = { yaw: -0.5, pitch: 0.95, dist: 760 };
    this.sim = 6; this.off = 0; this.follow = null; this.last = performance.now(); this.lastClock = 0;
    this.setWrap = (el) => { if (el) this.wrap = el; };
    this.setCv = (el) => { if (el) this.cv = el; };
    this.setCard = (el) => { if (el) this.card = el; };
    // Face-à-face à tour de rôle (D112) : chaque planète garde son cercle ; cycle de 3 jours. Lundi 12 h Aliare–Celean, mardi 12 h Celean–Teide,
    // mercredi 12 h Teide–Aliare, puis on recommence (jeudi = lundi). Aliare, la plus proche du soleil et la plus rapide, croise aussi Celean à minuit entre mercredi et jeudi.
    // Ordre des orbites selon la chaleur (D400) : la planète la plus brûlante au plus près de son étoile, la plus froide au plus loin.
    // Secteur Hélia (D145) : trois systèmes. Hélia (étoile jaune, ceinture, brume) ; Orvande (naine rouge, orbites serrées, disque de poussière,
    // géante gazeuse) ; Kessir (géante bleue, orbites larges). Chaque système a sa porte de saut impériale.
    this.SYS = [
      { id: 'helia', name: 'HÉLIA', c: { x: 0, y: 0, z: 0 }, star: 'jaune', col: '#ffb547', rgb: '110,200,255', light: [1, 1, 1], gR: 470, gc: '127,232,255', rmax: 400, dist: 760, tip: 'Étoile jaune · Teide, Aliare, Celean' },
      { id: 'orvande', name: 'ORVANDE', c: { x: 0, y: -150, z: 2400 }, star: 'rouge', col: '#ff6a4a', rgb: '255,140,110', light: [1.14, 0.84, 0.7], gR: 330, gc: '255,170,110', rmax: 260, dist: 600, tip: 'Naine rouge · Veyra, Jademe, Ossane' },
      { id: 'kessir', name: 'KESSIR', c: { x: -2078, y: 120, z: 1200 }, star: 'bleue', col: '#8fc4ff', rgb: '170,200,255', light: [0.86, 0.96, 1.16], gR: 620, gc: '190,160,255', rmax: 520, dist: 1050, tip: 'Géante bleue · Méride, Naesepe, Thalys' }
    ];
    this.SYSM = {}; this.SYS.forEach((S) => { this.SYSM[S.id] = S; }); this.focus = 'helia';
    // Les trois systèmes forment un triangle équilatéral (2 400 UA de côté) ; chacun a deux portes de saut, chacune tournée vers un des deux autres (D401).
    this.SYS.forEach((S) => { S.gates = this.SYS.filter((O) => O !== S).map((O) => { const dx = O.c.x - S.c.x, dz = O.c.z - S.c.z, l = Math.hypot(dx, dz); return { to: O.id, ux: dx / l, uz: dz / l, id: 'gate-' + S.id + '-' + O.id, pos: { x: S.c.x + dx / l * S.gR, y: S.c.y - 30, z: S.c.z + dz / l * S.gR } }; });
      // troisième porte, à l'opposé des deux autres : elle mène hors du secteur Hélia (D402)
      let ox = -(S.gates[0].ux + S.gates[1].ux), oz = -(S.gates[0].uz + S.gates[1].uz); const ol = Math.hypot(ox, oz) || 1; ox /= ol; oz /= ol;
      S.gates.push({ to: null, id: 'gate-' + S.id + '-ext', pos: { x: S.c.x + ox * S.gR * 1.08, y: S.c.y + 25, z: S.c.z + oz * S.gR * 1.08 } }); });
    this.N = { aliare: 5 / 6, teide: 1 / 2, celean: 1 / 6, veyra: 1.25, jademe: 0.7, ossane: 0.28, meride: 0.55, naesepe: 0.33, thalys: 0.14 };
    this.L0 = { aliare: 0.31, teide: 0.31 - 1 / 6, celean: 0.31, jademe: 0.08, veyra: 0.55, ossane: 0.8, naesepe: 0.2, thalys: 0.62, meride: 0.93 };
    this.P = [
      { id: 'teide', sys: 'helia', name: 'TEIDE', a: 248, inc: 0.03, size: 15, color: '#43d1ff', atmo: [90, 180, 255], spin: 0.25 },
      { id: 'aliare', sys: 'helia', name: 'ALIARE', a: 150, inc: 0.07, size: 13, color: '#e0803a', atmo: [255, 150, 90], spin: 0.18 },
      { id: 'celean', sys: 'helia', name: 'CELEAN', a: 345, inc: 0.05, size: 11, color: '#7f9bb0', atmo: [150, 220, 230], spin: 0.12, ring: true },
      { id: 'jademe', sys: 'orvande', name: 'JADEME', a: 150, inc: 0.05, size: 12, color: '#5fbf6a', atmo: [120, 220, 140], spin: 0.22, far: true },
      { id: 'veyra', sys: 'orvande', name: 'VEYRA', a: 92, inc: 0.02, size: 10, color: '#e6d3c0', atmo: [255, 205, 170], spin: 0, tidal: true, far: true },
      { id: 'ossane', sys: 'orvande', name: 'OSSANE', a: 228, inc: 0.09, size: 15, color: '#b48ad6', atmo: [200, 150, 255], spin: 0.55, far: true },
      { id: 'naesepe', sys: 'kessir', name: 'NAESEPE', a: 345, inc: 0.04, size: 14, color: '#3fd6c8', atmo: [100, 230, 255], spin: 0.3, far: true },
      { id: 'thalys', sys: 'kessir', name: 'THALYS', a: 475, inc: 0.12, size: 11, color: '#d7b8ff', atmo: [230, 200, 255], spin: 0.15, far: true },
      { id: 'meride', sys: 'kessir', name: 'MÉRIDE', a: 215, inc: 0.06, size: 15, color: '#c9d34a', atmo: [215, 230, 90], spin: 0.1, far: true, cloudC: [214, 206, 96] }
    ];
  }
  componentDidMount() {
    this.wrap = this.wrap || document.getElementById('fd-sys-wrap'); this.cv = this.cv || document.getElementById('fd-sys-cv'); this.card = this.card || document.getElementById('fd-sys-card');
    if (!this.wrap || !this.cv) return;
    this.seedNoise(); this.makeTextures(); this.makeSky(); this.makeFog();
    this.belt = []; let sd = 7; const r = () => { sd = (sd * 16807) % 2147483647; return sd / 2147483647; };
    for (let i = 0; i < 620; i++) this.belt.push({ a: 288 + (r() - 0.5) * 30, ph: r() * Math.PI * 2, y: (r() - 0.5) * 7, s: r() });
    this.dust = []; for (let i = 0; i < 900; i++) { const a = 55 + Math.pow(r(), 0.7) * 235; this.dust.push({ a, ph: r() * Math.PI * 2, y: (r() - 0.5) * (4 + a * 0.05), s: r(), w: 2.2 / Math.sqrt(a) }); }
    this.stars = []; for (let i = 0; i < 700; i++) { const u = r() * 2 - 1, th = r() * Math.PI * 2, q = Math.sqrt(1 - u * u); this.stars.push({ x: q * Math.cos(th), y: u, z: q * Math.sin(th), b: r(), tw: r() * 6 }); }
    this.ro = new ResizeObserver(() => this.resize()); this.ro.observe(this.wrap); this.resize();
    this.onDown = (e) => { if (this.galOn) return; if (e.target.closest && e.target.closest('button,a,aside,nav,section,input')) return; this.dragging = { x: e.clientX, y: e.clientY, yaw: this.camT.yaw, pitch: this.camT.pitch, moved: false }; this.setState({ drag: true }); };
    this.onMove = (e) => { const d = this.dragging; if (!d) return; const dx = e.clientX - d.x, dy = e.clientY - d.y; if (Math.abs(dx) + Math.abs(dy) > 3) d.moved = true; this.camT.yaw = d.yaw + dx * 0.006; this.camT.pitch = Math.max(0.12, Math.min(1.45, d.pitch + dy * 0.004)); };
    this.onUp = (e) => { const d = this.dragging; this.dragging = null; if (this.state.drag) this.setState({ drag: false }); if (d && !d.moved) { const rc = this.wrap.getBoundingClientRect(); this.pick(e.clientX - rc.left, e.clientY - rc.top, false); } };
    this.onDbl = (e) => { const rc = this.wrap.getBoundingClientRect(); this.pick(e.clientX - rc.left, e.clientY - rc.top, true); };
    this.onWheel = (e) => { e.preventDefault(); if (this.galOn) return; const mx = this.maxD(); if (e.deltaY > 0 && this.camT.dist >= mx - 1) return; this.camT.dist = Math.max(260, Math.min(mx, this.camT.dist * (e.deltaY < 0 ? 0.88 : 1.13))); };
    this.wrap.addEventListener('pointerdown', this.onDown); window.addEventListener('pointermove', this.onMove); window.addEventListener('pointerup', this.onUp);
    this.wrap.addEventListener('dblclick', this.onDbl); this.wrap.addEventListener('wheel', this.onWheel, { passive: false });
    this.onKey = (e) => { const tg = e.target && e.target.tagName; if (this.galOn) return; if (tg === 'INPUT' || tg === 'TEXTAREA' || e.ctrlKey || e.metaKey || e.altKey) return; const k = e.key || '';
      if (/^[1-9]$/.test(k)) { const f = this.FLEETS.find((x) => String(x.key) === k); if (f) { e.preventDefault(); this.pickFleet(f.id); } } else if (k === 'Escape') this.setState({ fsel: null, sel: null }); };
    window.addEventListener('keydown', this.onKey);
    // Vue Galaxie (D114) : la brique Galaxie s'ouvre au-delà du dézoom maximal et se referme quand on revient sur Hélia.
    this.onGalClose = () => { this.galOn = false; this.follow = null; const mx = this.maxD(); this.cam.dist = mx; this.camT.dist = mx * 0.77; };
    window.addEventListener('fd-galaxie-ferme', this.onGalClose);
    const loop = (t) => { this.raf = requestAnimationFrame(loop); this.frame(t); };
    this.raf = requestAnimationFrame(loop);
  }
  maxD() { const S = this.SYSM[this.focus]; return Math.max(1100, (S.rmax + 330) * 2.1); }
  goSys(id) { const S = this.SYSM[id]; if (!S) return; this.follow = null; this.focus = id; this.camT.dist = S.dist; this.setState({ sys: id, sel: null }); }
  openGal() { if (this.galOn) return; this.galOn = true; this.follow = null; this.setState({ sel: null, fsel: null }); window.dispatchEvent(new CustomEvent('fd-galaxie', { detail: { open: true } })); }
  pickFleet(id) {
    if (this.state.fsel === id) { this.setState({ fsel: null }); return; }
    const f = this.FLEETS.find((x) => x.id === id); if (!f) return;
    this.setState({ fsel: id, sel: f.planet, sys: 'helia' }); this.follow = f.planet; this.focus = 'helia'; this.camT.dist = 420;
  }
  componentWillUnmount() {
    this.dead = true; clearTimeout(this.pumpT); cancelAnimationFrame(this.raf); if (this.ro) this.ro.disconnect();
    if (this.wrap) { this.wrap.removeEventListener('pointerdown', this.onDown); this.wrap.removeEventListener('dblclick', this.onDbl); this.wrap.removeEventListener('wheel', this.onWheel); }
    window.removeEventListener('pointermove', this.onMove); window.removeEventListener('pointerup', this.onUp); window.removeEventListener('keydown', this.onKey); window.removeEventListener('fd-galaxie-ferme', this.onGalClose);
  }
  resize() { const r = this.wrap.getBoundingClientRect(); const dpr = Math.min(2, window.devicePixelRatio || 1); this.dpr = dpr; this.cv.width = Math.round(r.width * dpr); this.cv.height = Math.round(r.height * dpr); this.setState({ vw: r.width, vh: r.height }); }
  seedNoise() { let s = 4242; const rnd = () => { s = (s * 16807) % 2147483647; return s / 2147483647; }; const a = []; for (let i = 0; i < 256; i++) a.push(i); for (let i = 255; i > 0; i--) { const j = Math.floor(rnd() * (i + 1)); const t = a[i]; a[i] = a[j]; a[j] = t; } this.perm = new Uint8Array(512); for (let i = 0; i < 512; i++) this.perm[i] = a[i & 255]; }
  vn(x, y, px, py) { const p = this.perm; const xi = Math.floor(x), yi = Math.floor(y), xf = x - xi, yf = y - yi; const x0 = ((xi % px) + px) % px, x1 = (x0 + 1) % px, y0 = ((yi % py) + py) % py, y1 = (y0 + 1) % py; const u = xf * xf * (3 - 2 * xf), v = yf * yf * (3 - 2 * yf); const a = p[p[x0] + y0] / 255, b = p[p[x1] + y0] / 255, c = p[p[x0] + y1] / 255, d = p[p[x1] + y1] / 255; return a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v; }
  fbm(x, y, o, bx, by) { o += this.ob || 0; let n = 0, amp = 0.5, f = 1, t = 0; for (let i = 0; i < o; i++) { n += amp * this.vn(x * bx * f, y * by * f, bx * f, 255); t += amp; amp *= 0.5; f *= 2; } return n / t; }
  makeTextures() {
    this.P.forEach((pl) => { this.genTex(pl, 128, 64, 0); pl.cv = document.createElement('canvas'); });
    // textures fines (512 × 256) calculées par tranches de lignes pendant les temps morts, d'abord celles du système affiché (D149)
    this.jobs = this.P.map((pl) => ({ pl, TW: 512, TH: 256, j: 0 }));
    const pump = () => { if (this.dead || !this.jobs.length) return; const t0 = performance.now();
      this.jobs.sort((a, b) => (a.pl.sys === this.focus ? 0 : 1) - (b.pl.sys === this.focus ? 0 : 1));
      const J = this.jobs[0]; if (!J.tex) { J.tex = new Uint8ClampedArray(J.TW * J.TH * 4); J.spec = new Uint8ClampedArray(J.TW * J.TH); }
      while (J.j < J.TH && performance.now() - t0 < 6) { this.genRows(J.pl, J.TW, J.TH, 1, J.j, J.j + 4, J.tex, J.spec); J.j += 4; }
      if (J.j >= J.TH) { J.pl.tex = J.tex; J.pl.spec = J.spec; J.pl.TW = J.TW; J.pl.TH = J.TH; J.pl.tv = (J.pl.tv || 0) + 1; this.jobs.shift(); }
      this.pumpT = setTimeout(pump, 16); };
    this.pumpT = setTimeout(pump, 600);
  }
  genTex(pl, TW, TH, ob) { const tex = new Uint8ClampedArray(TW * TH * 4), spec = new Uint8ClampedArray(TW * TH); this.genRows(pl, TW, TH, ob, 0, TH, tex, spec); pl.tex = tex; pl.spec = spec; pl.TW = TW; pl.TH = TH; pl.tv = (pl.tv || 0) + 1; }
  genRows(pl, TW, TH, ob, ja, jb, tex, spec) {
    const mix = (a, b, t) => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
    this.ob = ob;
    for (let j = ja; j < Math.min(TH, jb); j++) for (let i = 0; i < TW; i++) {
      const u = i / TW, v = j / TH, lat = Math.abs(v - 0.5) * 2; let c, cl = 0, w = 0;
      if (pl.id === 'teide') {
        const q = this.fbm(u + 0.3, v + 0.7, 3, 4, 3); const h = this.fbm(u + (q - 0.5) * 0.15, v * 1.0 + 3, 6, 5, 3);
        if (h < 0.5) { c = mix([28, 92, 122], [5, 20, 44], Math.min(1, (0.5 - h) / 0.15)); w = 1; } else { const e = Math.min(1, (h - 0.5) / 0.2); c = e < 0.4 ? mix([150, 106, 62], [104, 74, 52], e / 0.4) : mix([86, 68, 58], [176, 170, 164], (e - 0.4) / 0.6); if (h < 0.515) c = mix(c, [188, 168, 120], 0.5); }
        const lv = 1 - Math.abs(2 * this.vn(u * 48, v * 24 + 5, 48, 255) - 1); if (h > 0.56 && lv > 0.94) c = mix(c, [255, 120, 40], (lv - 0.94) * 9);
        if (lat > 0.84) { c = mix(c, [235, 242, 248], Math.min(1, (lat - 0.84) / 0.06)); w = 0.3; }
        cl = Math.max(0, Math.min(1, (this.fbm(u + 1.7, v + 9, 5, 6, 4) - 0.52) / 0.12)) * 0.85;
      } else if (pl.id === 'aliare') {
        const b = this.fbm(u, v * 1 + 5, 5, 6, 5) + 0.12 * Math.sin(v * Math.PI * 9 + this.fbm(u, v + 2, 3, 4, 3) * 6);
        c = b < 0.5 ? mix([96, 42, 26], [168, 82, 40], Math.max(0, b - 0.3) / 0.2) : mix([168, 82, 40], [232, 158, 92], Math.min(1, (b - 0.5) / 0.2));
        const cr = this.vn(u * 40, v * 20 + 11, 40, 255); if (cr > 0.86) c = mix(c, [60, 28, 20], (cr - 0.86) / 0.14 * 0.8);
        const dn = Math.sin((u * 60 + this.fbm(u + 3, v, 3, 6, 4) * 8) * Math.PI); c = mix(c, [246, 186, 118], Math.max(0, dn) * 0.12);
        cl = Math.max(0, (this.fbm(u + 4.2, v + 2, 4, 5, 4) - 0.6) / 0.15) * 0.35;
      } else if (pl.id === 'celean') {
        const h = this.fbm(u + 2, v + 6, 5, 5, 3); c = mix([110, 150, 166], [222, 238, 244], Math.min(1, Math.max(0, (h - 0.35) / 0.35)));
        const rr = 1 - Math.abs(2 * this.vn(u * 30, v * 15 + 4, 30, 255) - 1); if (rr > 0.93) c = mix(c, [60, 120, 150], (rr - 0.93) / 0.07); w = 0.35;
      } else { const bc = this.biome(pl.id, u, v, lat, mix); c = bc[0]; cl = bc[1]; w = bc[2] || 0; }
      const k = (j * TW + i) * 4; tex[k] = c[0]; tex[k + 1] = c[1]; tex[k + 2] = c[2]; tex[k + 3] = Math.round(cl * 255); spec[j * TW + i] = Math.round(w * 255);
    }
    this.ob = 0;
  }
  // Biomes des systèmes Orvande et Kessir (D145) : tous différents de Teide (volcans et mers), Aliare (désert ferreux) et Celean (glace).
  biome(id, u, v, lat, mix) {
    const cl01 = (x) => Math.max(0, Math.min(1, x));
    if (id === 'jademe') { // jungle et marais sous une naine rouge
      const w = this.fbm(u + 5.1, v + 1.3, 3, 4, 3), h = this.fbm(u + (w - 0.5) * 0.2, v + 8, 6, 5, 3); let c;
      if (h < 0.44) c = mix([14, 46, 50], [30, 78, 66], cl01((h - 0.3) / 0.14)); else c = mix([24, 84, 36], [72, 124, 40], cl01((h - 0.44) / 0.3));
      const riv = 1 - Math.abs(2 * this.vn(u * 26, v * 13 + 7, 26, 255) - 1); if (riv > 0.95 && h > 0.44) c = mix(c, [20, 58, 56], 0.75);
      if (lat > 0.9) c = mix(c, [120, 150, 120], (lat - 0.9) / 0.1);
      return [c, cl01((this.fbm(u + 3.3, v + 4.4, 5, 6, 4) - 0.44) / 0.14) * 0.9, h < 0.44 ? 0.45 : 0];
    }
    if (id === 'veyra') { // face au soleil (u = 0,5) : sel brûlant ; dos : nuit de glace ; entre les deux, la bande du crépuscule
      const la = (v - 0.5) * Math.PI, lo = u * Math.PI * 2, ca = Math.cos(la) * Math.cos(lo - Math.PI), n = this.fbm(u + 2, v + 3, 5, 8, 4);
      const day = mix([206, 196, 178], [246, 241, 228], n), cr = 1 - Math.abs(2 * this.vn(u * 60, v * 30 + 2, 60, 255) - 1); const dayC = cr > 0.9 ? mix(day, [168, 146, 120], (cr - 0.9) * 6) : day;
      const twi = mix([58, 82, 52], [128, 116, 78], n), night = mix([24, 32, 50], [60, 76, 98], this.fbm(u + 8, v + 1, 4, 6, 4));
      let c = ca > 0.25 ? dayC : (ca > 0 ? mix(twi, dayC, ca / 0.25) : (ca > -0.22 ? mix(night, twi, (ca + 0.22) / 0.22) : night));
      const band = Math.max(0, 1 - Math.abs(ca - 0.02) / 0.16); return [c, band * cl01((this.fbm(u + 6, v + 6, 4, 8, 4) - 0.5) / 0.15) * 0.6, ca < -0.22 ? 0.3 : 0];
    }
    if (id === 'ossane') { // géante de gaz : bandes violettes et beiges, grande tempête rouge
      const tw = this.fbm(u + 1, v * 2 + 9, 4, 6, 4), b = Math.sin((v + (tw - 0.5) * 0.07) * Math.PI * 15 + Math.sin(u * Math.PI * 4) * 0.25); let c;
      if (b > 0.3) c = mix([200, 174, 150], [176, 146, 140], (b - 0.3) / 0.7); else if (b > -0.3) c = mix([124, 84, 150], [200, 174, 150], (b + 0.3) / 0.6); else c = mix([80, 50, 88], [124, 84, 150], (b + 1) / 0.7);
      const du = ((u - 0.32 + 1.5) % 1) - 0.5, dv = v - 0.63, e = Math.hypot(du * 3.2, dv * 8); if (e < 1) c = mix(c, e < 0.45 ? [214, 104, 86] : [168, 92, 112], (1 - e) * 0.9);
      return [c, 0, 0];
    }
    if (id === 'naesepe') { // océan total, archipels coralliens, trois cyclones
      const h = this.fbm(u + 4, v + 9, 6, 5, 3); let c = h > 0.67 ? mix([214, 204, 150], [56, 140, 80], cl01((h - 0.67) / 0.08)) : mix([6, 48, 90], [30, 158, 176], cl01((h - 0.42) / 0.25));
      if (h > 0.62 && h <= 0.67) c = mix(c, [90, 210, 200], (h - 0.62) / 0.05);
      let cl = cl01((this.fbm(u + 9, v + 2, 5, 6, 4) - 0.55) / 0.15) * 0.55;
      [[0.15, 0.36], [0.55, 0.63], [0.82, 0.3]].forEach(([cu, cv]) => { const du = (((u - cu) % 1) + 1.5) % 1 - 0.5, dv = v - cv, d = Math.hypot(du * 2, dv), r0 = 0.08; if (d < r0) { const a = Math.atan2(dv, du * 2) + (d / r0) * 9, sw = (0.5 + 0.5 * Math.cos(a * 2)) * (1 - d / r0); cl = d < 0.01 ? 0 : Math.max(cl, Math.min(1, sw * 1.3)); } });
      return [c, cl, h > 0.67 ? 0 : 1];
    }
    if (id === 'thalys') { // croûte de cristaux irisés
      const f = Math.floor(this.vn(u * 20, v * 10 + 3, 20, 255) * 7) / 7, g = Math.floor(this.vn(u * 48 + 5, v * 24, 48, 255) * 5) / 5, hue = f * 0.7 + g * 0.3;
      let c = hue < 0.5 ? mix([106, 196, 218], [218, 146, 228], hue / 0.5) : mix([218, 146, 228], [244, 224, 158], (hue - 0.5) / 0.5);
      c = mix(c, [246, 246, 255], Math.max(0, g - 0.7) * 1.6); const rr = 1 - Math.abs(2 * this.vn(u * 34, v * 17 + 9, 34, 255) - 1); if (rr > 0.95) c = mix(c, [40, 30, 70], 0.7);
      return [c, 0, 0.35 + g * 0.5];
    }
    // meride : brume de soufre, lacs d'acide
    const h = this.fbm(u + 7, v + 2, 6, 5, 3); const c = h < 0.42 ? mix([120, 224, 60], [56, 146, 40], cl01((0.42 - h) / 0.1)) : mix([152, 140, 52], [104, 94, 40], cl01((h - 0.42) / 0.3));
    return [c, 0.3 + cl01((this.fbm(u + 1, v + 7, 5, 6, 4) - 0.5) / 0.2) * 0.5, h < 0.42 ? 0.7 : 0];
  }
  // Brouillard de guerre au-delà de la porte de saut (D116) : nuages posés sur le plan du système, de 500 à 840 UA.
  makeFog() {
    this.fogS = []; for (let n = 0; n < 4; n++) { const S = 128, c = document.createElement('canvas'); c.width = S; c.height = S; const g = c.getContext('2d'), im = g.createImageData(S, S);
      for (let j = 0; j < S; j++) for (let i = 0; i < S; i++) { const dx = i / S - 0.5, dy = j / S - 0.5, r = Math.hypot(dx, dy) * 2; if (r >= 1) continue; const f = this.fbm(i / S + n * 0.37, j / S + n * 0.71, 4, 4, 4);
        const a = Math.max(0, Math.min(1, (f - 0.32) * 2.4)) * Math.pow(1 - r, 1.4); const k = (j * S + i) * 4, l = 0.55 + f * 0.45; im.data[k] = 120 * l; im.data[k + 1] = 132 * l; im.data[k + 2] = 168 * l; im.data[k + 3] = a * 255; }
      g.putImageData(im, 0, 0); this.fogS.push(c); }
    // Brouillard de guerre autour de chaque système (D116, D148) : au-delà de la porte de saut ; teinte propre à chaque système
    let sd = 91; const r = () => { sd = (sd * 16807) % 2147483647; return sd / 2147483647; };
    const FG = { helia: [505, 330, 240, 'none'], orvande: [345, 250, 180, 'sepia(0.6) hue-rotate(-30deg) saturate(1.6)'], kessir: [640, 320, 230, 'hue-rotate(20deg) saturate(1.3)'] };
    this.fog = []; Object.keys(FG).forEach((id) => { const [r0, w, n] = FG[id]; for (let i = 0; i < n; i++) { const rr = r0 + Math.pow(r(), 0.8) * w; this.fog.push({ sys: id, a: r() * Math.PI * 2, r: rr, y: (r() - 0.5) * 70, s: 70 + r() * 110 + (rr - r0) * 0.25, k: Math.floor(r() * 4), w: (r() - 0.5) * 0.004, al: 0.35 + r() * 0.4 }); } });
    this.fogT = {}; Object.keys(FG).forEach((id) => { const f = FG[id][3]; this.fogT[id] = this.fogS.map((src) => { if (f === 'none') return src; const c = document.createElement('canvas'); c.width = src.width; c.height = src.height; const g = c.getContext('2d'); g.filter = f; g.drawImage(src, 0, 0); return c; }); });
    // Nuages d'astéroïdes : anneau épais avant la brume, poussière + gros rochers éclairés par l'étoile
    const RK = { helia: [395, 70, 1100, 34], orvande: [268, 62, 1000, 30], kessir: [548, 85, 1500, 46] };
    this.rocks = []; this.boulders = []; Object.keys(RK).forEach((id) => { const [r0, w, n, nb] = RK[id];
      for (let i = 0; i < n; i++) { const t2 = r(), a = r0 + (t2 - 0.5) * w * (0.6 + r() * 0.8); this.rocks.push({ sys: id, a, ph: r() * Math.PI * 2, y: (r() - 0.5) * w * 0.32 * (1 - Math.abs(t2 - 0.5)), s: r(), w: 1.6 / Math.sqrt(a) }); }
      for (let i = 0; i < nb; i++) { const a = r0 + (r() - 0.5) * w * 0.9, sh = []; for (let k = 0; k < 7; k++) sh.push(0.65 + r() * 0.45); this.boulders.push({ sys: id, a, ph: r() * Math.PI * 2, y: (r() - 0.5) * w * 0.18, sz: 1.2 + r() * 2.6, sh, rot: r() * 6, w: 1.6 / Math.sqrt(a) }); } });
  }
  drawRocks(ctx, simH, t) {
    const vw = this.state.vw, vh = this.state.vh, col = { helia: '200,182,160', orvande: '214,150,120', kessir: '176,192,214' };
    for (const b of this.rocks) { const C = this.SYSM[b.sys].c, th = b.ph + simH * b.w * 0.12; const p = this.proj({ x: C.x + b.a * Math.cos(th), y: C.y + b.y, z: C.z + b.a * Math.sin(th) }); if (p.zz < 20 || p.x < 0 || p.y < 0 || p.x > vw || p.y > vh) continue;
      ctx.fillStyle = b.fs || (b.fs = 'rgb(' + col[b.sys] + ')'); ctx.globalAlpha = 0.14 + b.s * 0.36; const z = b.s > 0.92 ? 1.7 : (b.s > 0.6 ? 1.2 : 0.9); ctx.fillRect(p.x, p.y, z, z); }
    ctx.globalAlpha = 1;
    for (const b of this.boulders) { const C = this.SYSM[b.sys].c, th = b.ph + simH * b.w * 0.12, W = { x: C.x + b.a * Math.cos(th), y: C.y + b.y, z: C.z + b.a * Math.sin(th) }; const p = this.proj(W); const R = b.sz * p.k * 1.4; if (p.zz < 20 || R < 0.9 || p.x < -10 || p.y < -10 || p.x > vw + 10 || p.y > vh + 10) continue;
      const sp0 = this.proj(C); let lx = sp0.x - p.x, ly = sp0.y - p.y; const ll = Math.hypot(lx, ly) || 1; lx /= ll; ly /= ll;
      ctx.beginPath(); b.sh.forEach((k, i) => { const an = b.rot + t / 40000 + i / 7 * Math.PI * 2, x = p.x + Math.cos(an) * R * k, y = p.y + Math.sin(an) * R * k * 0.85; i ? ctx.lineTo(x, y) : ctx.moveTo(x, y); }); ctx.closePath();
      const g = ctx.createLinearGradient(p.x + lx * R, p.y + ly * R, p.x - lx * R, p.y - ly * R); g.addColorStop(0, 'rgb(' + col[b.sys] + ')'); g.addColorStop(0.55, 'rgba(70,64,60,1)'); g.addColorStop(1, 'rgba(16,15,18,1)'); ctx.fillStyle = g; ctx.fill(); }
  }
  drawFog(ctx, t, front, sunZ) {
    if (!this.fog) return; const SZ = {}; this.SYS.forEach((S) => { SZ[S.id] = this.proj(S.c).zz; });
    for (const f of this.fog) { const an = f.a + t / 1000 * f.w, C = this.SYSM[f.sys].c; const p = this.proj({ x: C.x + f.r * Math.cos(an), y: C.y + f.y, z: C.z + f.r * Math.sin(an) }); if (p.zz < 20) continue; if ((p.zz < SZ[f.sys]) !== front) continue;
      const sz = f.s * p.k * 2.2; if (p.x < -sz || p.y < -sz || p.x > this.state.vw + sz || p.y > this.state.vh + sz) continue;
      ctx.globalAlpha = f.al * (front ? 0.55 : 1) * Math.max(0.3, Math.min(1, 1 - (this.cam.dist - 1600) / 2000)); ctx.drawImage(this.fogT[f.sys][f.k], p.x - sz / 2, p.y - sz / 2, sz, sz); }
    ctx.globalAlpha = 1;
  }
  makeSky() {
    const W = 512, H = 256; const c = document.createElement('canvas'); c.width = W; c.height = H; const g = c.getContext('2d'); const im = g.createImageData(W, H);
    for (let j = 0; j < H; j++) for (let i = 0; i < W; i++) {
      const u = i / W, v = j / H; const n1 = this.fbm(u + 0.2, v + 0.4, 5, 4, 2), n2 = this.fbm(u + 3.1, v + 1.7, 5, 6, 3); const band = Math.exp(-Math.pow((v - 0.5 - 0.12 * Math.sin(u * Math.PI * 2)) * 3.2, 2));
      const a = Math.max(0, n1 - 0.42) * 2.2 * band, b = Math.max(0, n2 - 0.5) * 2.4 * band; const k = (j * W + i) * 4;
      im.data[k] = 6 + a * 120 + b * 20; im.data[k + 1] = 8 + a * 40 + b * 90; im.data[k + 2] = 18 + a * 150 + b * 120; im.data[k + 3] = 255;
    }
    g.putImageData(im, 0, 0); this.sky = c;
  }
  lonT(pl, simH) { return this.L0[pl.id] + this.N[pl.id] * simH / 24; }
  posAt(pl, simH) { const th = Math.PI * 2 * this.lonT(pl, simH); const x = pl.a * Math.cos(th), z = pl.a * Math.sin(th), C = this.SYSM[pl.sys || 'helia'].c; return { x: C.x + x, y: C.y + z * Math.sin(pl.inc), z: C.z + z * Math.cos(pl.inc) }; }
  events() { return [{ k: 'teide-celean', h: 12 }, { k: 'aliare-celean', h: 36 }, { k: 'teide-aliare', h: 60 }, { k: 'aliare-celean', h: 72 }]; }
  proj(p) {
    const c = this.cam; const x = p.x - c.tx, y = p.y - c.ty, z = p.z - c.tz;
    const T = this.trig(); const cy = T.cy, sy = T.sy, cp = T.cp, sp = T.sp;
    const x1 = x * cy - z * sy, z1 = x * sy + z * cy; const y2 = y * cp - z1 * sp, z2 = y * sp + z1 * cp; const zz = z2 + c.dist;
    const f = this.f; return { x: this.state.vw * 0.42 + f * x1 / zz, y: this.state.vh / 2 + f * y2 / zz, zz, k: f / zz };
  }
  /** Cosinus et sinus de la caméra, recalculés seulement quand elle a tourné (D573). */
  trig() { const c = this.cam, T = this._trig; if (T && T.yaw === c.yaw && T.pitch === c.pitch) return T;
    return (this._trig = { yaw: c.yaw, pitch: c.pitch, cy: Math.cos(c.yaw), sy: Math.sin(c.yaw), cp: Math.cos(c.pitch), sp: Math.sin(c.pitch) }); }
  rot(v) { const T = this.trig(); const cy = T.cy, sy = T.sy, cp = T.cp, sp = T.sp; const x1 = v.x * cy - v.z * sy, z1 = v.x * sy + v.z * cy; return { x: x1, y: v.y * cp - z1 * sp, z: v.y * sp + z1 * cp }; }
  pick(mx, my, dbl) {
    let best = null, bd = 1e9; (this.screen || []).forEach((s) => { const d = Math.hypot(mx - s.x, my - s.y); if (d < s.r + 14 && d < bd) { bd = d; best = s; } });
    if (best && best.id.indexOf('sys-') === 0) { this.goSys(best.id.slice(4)); return; } if (best) { const bp = this.P.find((x) => x.id === best.id); this.setState({ sel: best.id }); if (dbl && bp) { this.follow = best.id; this.focus = bp.sys; this.setState({ sys: bp.sys }); this.camT.dist = 330; } } else if (!dbl) this.setState({ sel: null });
  }
  frame(t) {
    const dt = Math.min(0.05, (t - this.last) / 1000); this.last = t;
    if (this.state.playing) this.sim += dt * 0.4;
    this.off += (this.state.offset - this.off) * Math.min(1, dt * 3.5);
    const simH = this.sim + this.off;
    const c = this.cam, T = this.camT; const k = Math.min(1, dt * 6);
    c.yaw += (T.yaw - c.yaw) * k; c.pitch += (T.pitch - c.pitch) * k; c.dist += (T.dist - c.dist) * k;
    const fp = this.follow ? this.posAt(this.P.find((p) => p.id === this.follow), simH) : this.SYSM[this.focus].c;
    c.tx += (fp.x - c.tx) * k; c.ty += (fp.y - c.ty) * k; c.tz += (fp.z - c.tz) * k;
    if (t - this.lastClock > 500) { this.lastClock = t; const DN = ['LUN', 'MAR', 'MER', 'JEU', 'VEN', 'SAM', 'DIM'], dd = Math.floor(simH / 24), hh = simH - dd * 24, h = Math.floor(hh), m = Math.floor((hh - h) * 60); this.setState({ clock: DN[((dd % 7) + 7) % 7] + ' · ' + String(h).padStart(2, '0') + ' h ' + String(m).padStart(2, '0') }); }
    if (this.galOn && (window.__fdGalT || 0) > 0.995) return;
    this.draw(t, simH);
  }
  planetSprite(t, pl, r, P, spinA) {
    const L = pl.lastR; const c = this.cam; const bouge = !!this.dragging || Math.abs(this.camT.yaw - c.yaw) > 0.002 || Math.abs(this.camT.pitch - c.pitch) > 0.002;
    // Tant que la vue tourne, une planète se redessine en définition réduite ; à l'arrêt, en pleine définition.
    const q = bouge ? 0.55 : 1;
    const frais = L && Math.abs(L.r - r) / r < 0.03 && L.tv === pl.tv && L.q >= q && t - L.t < (r < 12 ? 400 : 120) && Math.abs(L.yaw - c.yaw) < (bouge ? 0.03 : 0.004) && Math.abs(L.pitch - c.pitch) < (bouge ? 0.03 : 0.004);
    if (frais) return pl.cv;
    // Budget par image : une planète déjà dessinée garde son image si le temps manque ; elle passera à l'image suivante.
    if (L && performance.now() > this.budget) return pl.cv;
    pl.lastR = { r, t, tv: pl.tv, yaw: c.yaw, pitch: c.pitch, q }; return this.renderPlanet(pl, r, P, spinA, q);
  }
  renderPlanet(pl, r, P, spinA, q = 1) {
    // Rendu à la résolution réelle de l'écran, texture lissée, terminateur doux, atmosphère, reflets, ombre des nuages (D148)
    const S = (r < 6 ? 1 : Math.max(1, Math.min(this.dpr || 1, 150 / Math.max(1, r)))) * q, R = r * S; const size = Math.ceil(R) * 2 + 2; const cv = pl.cv; if (cv.width !== size) { cv.width = size; cv.height = size; }
    const g = cv.getContext('2d'); let im = pl.im; if (!im || im.width !== size) { im = pl.im = g.createImageData(size, size); } const D = im.data; D.fill(0); const ctr = size / 2;
    const len = Math.hypot(P.x, P.y, P.z) || 1; const L = this.rot({ x: -P.x / len, y: -P.y / len, z: -P.z / len });
    const hx = L.x, hy = L.y, hz = L.z - 1, hl = Math.hypot(hx, hy, hz) || 1, Hx = hx / hl, Hy = hy / hl, Hz = hz / hl;
    const T = this.trig(); const cy = T.cy, sy = T.sy, cp = T.cp, sp = T.sp;
    const tex = pl.tex, spc = pl.spec, TW = pl.TW, TH = pl.TH, at = pl.atmo, dim = pl.locked ? 0.6 : 1, LC = this.SYSM[pl.sys || 'helia'].light, CC = pl.cloudC || [236, 238, 245];
    const amb = pl.far ? 0.08 : 0.06, fillK = pl.far ? 0.3 : 0.24, TWO = Math.PI * 2;
    for (let py = 0; py < size; py++) for (let px = 0; px < size; px++) {
      const nx = (px + 0.5 - ctr) / R, ny = (py + 0.5 - ctr) / R, d2 = nx * nx + ny * ny; if (d2 > 1) continue;
      const nz = Math.sqrt(1 - d2); const ncz = -nz;
      const dot = nx * L.x + ny * L.y + ncz * L.z;
      const y1 = ny * cp + ncz * sp, z1 = -ny * sp + ncz * cp; const wx = nx * cy + z1 * sy, wz = -nx * sy + z1 * cy, wy = y1;
      const lon = Math.atan2(wx, wz) + spinA; const lat = Math.asin(Math.max(-1, Math.min(1, wy)));
      let fu = ((((lon / TWO) % 1) + 1) % 1) * TW - 0.5, fv = (lat / Math.PI + 0.5) * TH - 0.5; if (fv < 0) fv = 0; if (fv > TH - 1.001) fv = TH - 1.001;
      const i0 = Math.floor(fu), j0 = Math.floor(fv), ax = fu - i0, ay = fv - j0, iA = ((i0 % TW) + TW) % TW, iB = (iA + 1) % TW;
      const q00 = (j0 * TW + iA) * 4, q10 = (j0 * TW + iB) * 4, q01 = ((j0 + 1) * TW + iA) * 4, q11 = ((j0 + 1) * TW + iB) * 4;
      const w00 = (1 - ax) * (1 - ay), w10 = ax * (1 - ay), w01 = (1 - ax) * ay, w11 = ax * ay;
      let rr = tex[q00] * w00 + tex[q10] * w10 + tex[q01] * w01 + tex[q11] * w11, gg = tex[q00 + 1] * w00 + tex[q10 + 1] * w10 + tex[q01 + 1] * w01 + tex[q11 + 1] * w11, bb = tex[q00 + 2] * w00 + tex[q10 + 2] * w10 + tex[q01 + 2] * w01 + tex[q11 + 2] * w11;
      const cl = (tex[q00 + 3] * w00 + tex[q10 + 3] * w10 + tex[q01 + 3] * w01 + tex[q11 + 3] * w11) / 255, wt = (spc[q00 >> 2] * w00 + spc[q10 >> 2] * w10 + spc[q01 >> 2] * w01 + spc[q11 >> 2] * w11) / 255;
      // ombre des nuages : la couche nuageuse décalée vers l'étoile
      const qs = (j0 * TW + ((iA + 3) % TW)) * 4, sh = tex[qs + 3] / 255 * 0.35;
      let d = (dot + 0.1) / 1.1; d = d <= 0 ? 0 : Math.pow(d, 0.85); const lit = amb + d * 1.12 * (1 - sh * (1 - cl)) + fillK * nz * (1 - d);
      const tw = Math.exp(-dot * dot / 0.012) * 0.5; // lueur du crépuscule
      rr = rr * lit + tw * at[0] * 0.35; gg = gg * lit + tw * at[1] * 0.22; bb = bb * lit + tw * at[2] * 0.18;
      if (cl > 0) { const wc = 0.04 + d * 1.05 + fillK * nz * (1 - d) * 0.8; rr += (CC[0] * wc - rr) * cl; gg += (CC[1] * wc - gg) * cl; bb += (CC[2] * wc + 6 - bb) * cl; }
      if (wt > 0 && dot > 0) { const nh = nx * Hx + ny * Hy + ncz * Hz; if (nh > 0) { const s2 = Math.pow(nh, 46) * wt * (1 - cl) * 230; rr += s2; gg += s2; bb += s2 * 0.95; } }
      rr *= LC[0]; gg *= LC[1]; bb *= LC[2];
      const rim = Math.pow(1 - nz, 2.2), sc = Math.max(0, Math.min(1, dot * 0.8 + 0.35));
      rr += at[0] * rim * sc * 0.95; gg += at[1] * rim * sc * 0.95; bb += at[2] * rim * sc * 0.95;
      const fr = (1 - nz) * Math.max(0, d) * 0.12; rr += at[0] * fr; gg += at[1] * fr; bb += at[2] * fr;
      const a = Math.max(0, Math.min(1, (1 - Math.sqrt(d2)) * R * 1.2));
      const o = (py * size + px) * 4; D[o] = rr * dim; D[o + 1] = gg * dim; D[o + 2] = bb * dim; D[o + 3] = a * 255;
    }
    g.putImageData(im, 0, 0); cv.sc = S; return cv;
  }
  drawRing(ctx, pl, P, p, front) {
    const s0 = pl.size * 1.9, tilt = 0.42, tw = 0.35; const B = [[1.38, 1.52, 0.22], [1.55, 1.78, 0.42], [1.82, 1.9, 0.12], [1.97, 2.32, 0.32], [2.36, 2.48, 0.14]];
    ctx.save(); ctx.lineCap = 'butt';
    for (const [a0, a1, al] of B) { const steps = 4; for (let k = 0; k < steps; k++) { const rr = s0 * (a0 + (a1 - a0) * (k + 0.5) / steps);
      let prev = null, niveau = -1; ctx.lineWidth = Math.max(0.6, (a1 - a0) * s0 * p.k / steps * 1.1);
      for (let i = 0; i <= 64; i++) { const th = i / 64 * Math.PI * 2; let x = Math.cos(th) * rr, y = 0, z = Math.sin(th) * rr;
        const y1 = y * Math.cos(tilt) - z * Math.sin(tilt), z1 = y * Math.sin(tilt) + z * Math.cos(tilt); const x2 = x * Math.cos(tw) - z1 * Math.sin(tw), z2 = x * Math.sin(tw) + z1 * Math.cos(tw);
        const q = this.proj({ x: P.x + x2, y: P.y + y1, z: P.z + z2 }); const isFront = q.zz < p.zz;
        if (prev && isFront === front && prev.f === front) { const n = Math.round(Math.max(0, Math.cos(th + 0.6)) * 8);
          if (n !== niveau) { if (niveau >= 0) ctx.stroke(); niveau = n; ctx.strokeStyle = 'rgba(214,232,242,' + (al * (0.55 + 0.45 * n / 8) * (pl.locked ? 0.8 : 1)).toFixed(3) + ')'; ctx.beginPath(); ctx.moveTo(prev.x, prev.y); }
          ctx.lineTo(q.x, q.y); }
        else if (niveau >= 0) { ctx.stroke(); niveau = -1; }
        prev = { x: q.x, y: q.y, f: isFront }; }
      if (niveau >= 0) ctx.stroke(); } }
    ctx.restore();
  }
  drawGate(ctx, G, p, t, sel, C, gc) {
    C = C || { x: 0, y: 0, z: 0 }; gc = gc || '127,232,255'; const l0 = Math.hypot(G.x - C.x, G.y - C.y, G.z - C.z), n = { x: (C.x - G.x) / l0, y: (C.y - G.y) / l0, z: (C.z - G.z) / l0 };
    let e1 = { x: n.z, y: 0, z: -n.x }; const l1 = Math.hypot(e1.x, e1.z) || 1; e1 = { x: e1.x / l1, y: 0, z: e1.z / l1 };
    const e2 = { x: e1.y * n.z - e1.z * n.y, y: e1.z * n.x - e1.x * n.z, z: e1.x * n.y - e1.y * n.x };
    const at = (rad, an) => this.proj({ x: G.x + rad * (Math.cos(an) * e1.x + Math.sin(an) * e2.x), y: G.y + rad * (Math.cos(an) * e1.y + Math.sin(an) * e2.y), z: G.z + rad * (Math.cos(an) * e1.z + Math.sin(an) * e2.z) });
    const R0 = 10, R1 = 13.5, S = 48;
    const outer = [], inner = []; for (let i = 0; i <= S; i++) { const an = i / S * Math.PI * 2; outer.push(at(R1, an)); inner.push(at(R0, an)); }
    const sun = this.proj(C);
    ctx.save();
    const halo = ctx.createRadialGradient(p.x, p.y, 0, p.x, p.y, R1 * p.k * 2.4); halo.addColorStop(0, 'rgba(' + gc + ',' + (0.12 + 0.08 * Math.sin(t / 700)).toFixed(3) + ')'); halo.addColorStop(1, 'rgba(' + gc + ',0)'); ctx.fillStyle = halo; ctx.beginPath(); ctx.arc(p.x, p.y, R1 * p.k * 2.4, 0, 7); ctx.fill();
    ctx.beginPath(); inner.forEach((q, i) => (i ? ctx.lineTo(q.x, q.y) : ctx.moveTo(q.x, q.y))); ctx.closePath();
    const pg = ctx.createRadialGradient(p.x, p.y, 0, p.x, p.y, R0 * p.k * 1.2); pg.addColorStop(0, 'rgba(' + gc + ',' + (0.12 + 0.04 * Math.sin(t / 900)).toFixed(3) + ')'); pg.addColorStop(1, 'rgba(110,140,255,0.03)'); ctx.fillStyle = pg; ctx.fill();
    ctx.save(); ctx.clip(); ctx.strokeStyle = 'rgba(170,240,255,0.12)'; ctx.lineWidth = 0.8; for (let k = 0; k < 2; k++) { const a0 = t / 2600 + k * Math.PI; ctx.beginPath(); for (let i = 0; i <= 16; i++) { const q = at(R0 * (1 - i / 18), a0 + i * 0.22); i ? ctx.lineTo(q.x, q.y) : ctx.moveTo(q.x, q.y); } ctx.stroke(); } ctx.restore();
    const lg = ctx.createLinearGradient(sun.x, sun.y, p.x + (p.x - sun.x) * 0.02, p.y + (p.y - sun.y) * 0.02); lg.addColorStop(0, '#5d6d80'); lg.addColorStop(1, '#1c2430');
    const shade = ctx.createLinearGradient(p.x - (p.x - sun.x) * 0.0 - R1 * p.k * Math.sign(p.x - sun.x || 1), p.y, p.x + R1 * p.k * Math.sign(p.x - sun.x || 1), p.y); shade.addColorStop(0, '#6b7c90'); shade.addColorStop(1, '#1a212c');
    ctx.beginPath(); outer.forEach((q, i) => (i ? ctx.lineTo(q.x, q.y) : ctx.moveTo(q.x, q.y))); for (let i = inner.length - 1; i >= 0; i--) ctx.lineTo(inner[i].x, inner[i].y); ctx.closePath(); ctx.fillStyle = shade; ctx.fill('evenodd');
    ctx.strokeStyle = 'rgba(190,215,235,0.35)'; ctx.lineWidth = 0.6; ctx.beginPath(); outer.forEach((q, i) => (i ? ctx.lineTo(q.x, q.y) : ctx.moveTo(q.x, q.y))); ctx.stroke();
    ctx.strokeStyle = 'rgba(' + gc + ',0.4)'; ctx.beginPath(); inner.forEach((q, i) => (i ? ctx.lineTo(q.x, q.y) : ctx.moveTo(q.x, q.y))); ctx.stroke();
    ctx.strokeStyle = 'rgba(10,14,20,0.7)'; ctx.lineWidth = 0.8; for (let k = 0; k < 12; k++) { const an = k / 12 * Math.PI * 2; const a = at(R0, an), b = at(R1, an); ctx.beginPath(); ctx.moveTo(a.x, a.y); ctx.lineTo(b.x, b.y); ctx.stroke(); }
    [0.3, 2.4, 4.4].forEach((an, k) => { const q = at(R1 + 0.6, an); const on = (Math.floor(t / 1400) + k) % 3 === 0; ctx.fillStyle = on ? 'rgba(255,190,90,0.85)' : 'rgba(255,190,90,0.2)'; ctx.beginPath(); ctx.arc(q.x, q.y, 1.1, 0, 7); ctx.fill(); });
    if (sel) { const b = R1 * p.k + 9; ctx.strokeStyle = 'rgb(' + gc + ')'; ctx.lineWidth = 1.2; ctx.setLineDash([3, 5]); ctx.lineDashOffset = -t / 40; ctx.beginPath(); ctx.arc(p.x, p.y, b, 0, 7); ctx.stroke(); ctx.setLineDash([]); }
    ctx.restore();
  }
  // ===== Étoiles (D149, D402) : surface en plasma qui bouillonne, taches, bord assombri, frange de chromosphère, couronne en jets, éclat ; sans éruption
  // Un seul modèle d'étoile pour les trois systèmes (D402) : même surface, même couronne, calculées une fois ; seules les couleurs changent.
  STARK() { const B = { glowA: 0.3, streak: 0.3 }; return {
    jaune: { ...B, ramp: [[90, 22, 0], [214, 96, 14], [255, 168, 60], [255, 226, 150], [255, 250, 230]], chromo: [255, 130, 80], cor: [255, 214, 150], cor2: [255, 150, 70], glow: '255,190,110' },
    rouge: { ...B, ramp: [[50, 0, 0], [150, 18, 8], [224, 64, 28], [255, 132, 70], [255, 204, 160]], chromo: [255, 80, 60], cor: [255, 140, 100], cor2: [210, 50, 35], glow: '255,100,70' },
    bleue: { ...B, ramp: [[50, 80, 190], [120, 170, 255], [190, 218, 255], [232, 244, 255], [255, 255, 255]], chromo: [170, 200, 255], cor: [210, 230, 255], cor2: [120, 160, 255], glow: '170,210,255' } }; }
  starTex() {
    if (this.stT) return this.stT; const TW = 256, TH = 128, A = new Float32Array(TW * TH), B = new Float32Array(TW * TH), cell = 24;
    for (let j = 0; j < TH; j++) for (let i = 0; i < TW; i++) { const u = i / TW, v = j / TH, lat = Math.abs(v - 0.5) * 2;
      const c1 = this.vn(u * cell, v * cell * 0.5 + 3, cell, 255), c2 = this.vn(u * cell * 2 + 7, v * cell + 1, cell * 2, 255), f = this.fbm(u + 3, v + 1, 4, 5, 3);
      A[j * TW + i] = 1 - Math.abs(c1 * 2 - 1) * 0.55 - Math.abs(c2 * 2 - 1) * 0.3 + (f - 0.5) * 0.5; // granulation : cellules claires, joints sombres
      const m = this.fbm(u + 11, v + 4, 3, 3, 2), band = Math.exp(-Math.pow((lat - 0.35) / 0.18, 2)); B[j * TW + i] = Math.min(1, Math.max(0, (m - 0.62) * 6) * band * 0.5); }
    this.stT = { TW, TH, A, B }; return this.stT;
  }
  coronaMask() {
    if (this.coM) return this.coM; const N = 384, c = document.createElement('canvas'); c.width = N; c.height = N; const g = c.getContext('2d'), im = g.createImageData(N, N), R0 = N * 0.16;
    for (let j = 0; j < N; j++) for (let i = 0; i < N; i++) { const dx = i - N / 2, dy = j - N / 2, rr = Math.hypot(dx, dy) / R0; if (rr < 0.92) continue; const an = (Math.atan2(dy, dx) / (Math.PI * 2) + 1) % 1;
      const st = Math.pow(this.vn(an * 18, rr * 0.9, 18, 255), 2.2) * 0.8 + Math.pow(this.vn(an * 46 + 3, rr * 1.6, 46, 255), 3) * 0.6, fall = Math.exp(-(rr - 1) * 1.5), halo = Math.exp(-(rr - 1) * 9);
      const fr = rr < 1.12 ? Math.pow(this.vn(an * 140, rr * 6, 140, 255), 3) * (1 - (rr - 1) / 0.12) * 0.9 : 0; // frange de la chromosphère : fins jets au ras du bord
      const a = Math.min(1, st * fall * 1.1 + halo * 0.35 + Math.max(0, fr)) * (rr < 1 ? (rr - 0.92) / 0.08 : 1), k = (j * N + i) * 4; im.data[k] = 255; im.data[k + 1] = 255; im.data[k + 2] = 255; im.data[k + 3] = a * 255; }
    g.putImageData(im, 0, 0); this.coM = { c, f: N / 2 / R0 }; return this.coM;
  }
  coronaTex(kind) {
    this.coT = this.coT || {}; if (this.coT[kind]) return this.coT[kind]; const K = this.STARK()[kind], M = this.coronaMask(), N = M.c.width, c = document.createElement('canvas'); c.width = N; c.height = N; const g = c.getContext('2d');
    g.drawImage(M.c, 0, 0); g.globalCompositeOperation = 'source-in'; const gr = g.createRadialGradient(N / 2, N / 2, N * 0.15, N / 2, N / 2, N / 2); gr.addColorStop(0, 'rgb(' + K.cor.join(',') + ')'); gr.addColorStop(1, 'rgb(' + K.cor2.join(',') + ')'); g.fillStyle = gr; g.fillRect(0, 0, N, N);
    this.coT[kind] = { c, f: M.f }; return this.coT[kind];
  }
  starSprite(key, kind, R, t) {
    this.stS = this.stS || {}; let E = this.stS[key]; if (!E) { E = this.stS[key] = { cv: document.createElement('canvas'), r: 0, t: -1e9 }; }
    // Le disque bouille lentement : 5 images par seconde suffisent, dans le budget de l'image (D573).
    if (Math.abs(E.r - R) / R < 0.03 && (t - E.t < 200 || (E.r && performance.now() > this.budget))) return E;
    E.r = R; E.t = t; const K = this.STARK()[kind], T = this.starTex(), S = Math.max(0.5, Math.min(this.dpr || 1, 130 / Math.max(1, R))), RR = R * S, size = Math.ceil(RR) * 2 + 2;
    if (E.cv.width !== size) { E.cv.width = size; E.cv.height = size; } const g = E.cv.getContext('2d'); if (!E.im || E.im.width !== size) E.im = g.createImageData(size, size); const im = E.im, D = im.data; D.fill(0); const ctr = size / 2, TW = T.TW, TH = T.TH, ramp = K.ramp;
    const ph = t / 1000, rot1 = ph * 0.012, boil = 0.5 + 0.5 * Math.sin(ph * 0.9), tilt = 0.25, ct = Math.cos(tilt), st2 = Math.sin(tilt);
    for (let py = 0; py < size; py++) for (let px = 0; px < size; px++) {
      const nx = (px + 0.5 - ctr) / RR, ny = (py + 0.5 - ctr) / RR, d2 = nx * nx + ny * ny; if (d2 > 1) continue; const mu = Math.sqrt(1 - d2);
      const y2 = ny * ct - mu * st2, z2 = ny * st2 + mu * ct, lat = Math.asin(Math.max(-1, Math.min(1, y2))), lonB = Math.atan2(nx, z2), la = Math.abs(lat);
      const lon = lonB + rot1 * (1 - 0.35 * la * la); // rotation différentielle : l'équateur tourne plus vite
      const u1 = ((lon / (Math.PI * 2)) % 1 + 1) % 1, u2 = (((lon + ph * 0.02) / (Math.PI * 2)) % 1 + 1) % 1, vv = Math.min(TH - 1, Math.floor((lat / Math.PI + 0.5) * TH));
      const q1 = vv * TW + Math.floor(u1 * TW) % TW, q2 = ((vv + 11) % TH) * TW + (Math.floor(u2 * TW) + 37) % TW;
      const gr = T.A[q1] * boil + T.A[q2] * (1 - boil), spot = T.B[q1], limb = 1 - 0.62 * (1 - mu) - 0.18 * (1 - mu) * (1 - mu);
      let v = (0.3 + Math.pow(Math.max(0, gr), 1.4) * 0.62) * limb * 0.92 * (1 - spot * 0.8); if (spot > 0.05 && spot < 0.25) v *= 1.08;
      v = Math.max(0, Math.min(1, v)); const x = v * (ramp.length - 1), k0 = Math.min(ramp.length - 2, Math.floor(x)), f = x - k0, A0 = ramp[k0], A1 = ramp[k0 + 1];
      let r = A0[0] + (A1[0] - A0[0]) * f, gg = A0[1] + (A1[1] - A0[1]) * f, b = A0[2] + (A1[2] - A0[2]) * f;
      const ch = Math.pow(1 - mu, 6) * 0.9; r += (K.chromo[0] - r) * ch; gg += (K.chromo[1] - gg) * ch; b += (K.chromo[2] - b) * ch;
      const o = (py * size + px) * 4, a = Math.max(0, Math.min(1, (1 - Math.sqrt(d2)) * RR * 1.3)); D[o] = r; D[o + 1] = gg; D[o + 2] = b; D[o + 3] = a * 255; }
    g.putImageData(im, 0, 0); E.sc = S; return E;
  }
  drawSun(ctx, p, R, kind, t, key) {
    const K = this.STARK()[kind];
    if (R < 1.2) { ctx.save(); ctx.globalCompositeOperation = 'lighter'; const g0 = ctx.createRadialGradient(p.x, p.y, 0, p.x, p.y, 6); g0.addColorStop(0, 'rgba(255,255,255,0.95)'); g0.addColorStop(0.3, 'rgba(' + K.glow + ',0.5)'); g0.addColorStop(1, 'rgba(' + K.glow + ',0)'); ctx.fillStyle = g0; ctx.beginPath(); ctx.arc(p.x, p.y, 6, 0, 7); ctx.fill(); ctx.restore(); return; }
    ctx.save(); ctx.globalCompositeOperation = 'lighter';
    // lumière diffuse
    let g = ctx.createRadialGradient(p.x, p.y, R * 0.8, p.x, p.y, R * 9); g.addColorStop(0, 'rgba(' + K.glow + ',' + K.glowA + ')'); g.addColorStop(0.1, 'rgba(' + K.glow + ',' + (K.glowA * 0.4).toFixed(3) + ')'); g.addColorStop(0.35, 'rgba(' + K.glow + ',0.05)'); g.addColorStop(1, 'rgba(' + K.glow + ',0)'); ctx.fillStyle = g; ctx.beginPath(); ctx.arc(p.x, p.y, R * 9, 0, 7); ctx.fill();
    // couronne : deux couches de jets qui tournent lentement en sens contraires, et qui respirent
    const CO = this.coronaTex(kind), cw = R * CO.f * 2, br = 0.85 + 0.15 * Math.sin(t / 2600);
    ctx.translate(p.x, p.y); ctx.rotate(t / 90000); ctx.globalAlpha = 0.9 * br; ctx.drawImage(CO.c, -cw / 2, -cw / 2, cw, cw); ctx.rotate(-t / 90000 - t / 70000 - 1.3); ctx.globalAlpha = 0.45 * (2 - br); ctx.drawImage(CO.c, -cw * 0.6, -cw * 0.6, cw * 1.2, cw * 1.2); ctx.rotate(t / 70000 + 1.3); ctx.translate(-p.x, -p.y); ctx.globalAlpha = 1;
    ctx.restore();
    // disque
    const E = this.starSprite(key, kind, R, t), sc = (E.sc || 1) * (E.r ? E.r / R : 1), dw = E.cv.width / sc; ctx.drawImage(E.cv, p.x - dw / 2, p.y - dw / 2, dw, dw);
    // éclat : cœur éblouissant et trait d'objectif discret
    ctx.save(); ctx.globalCompositeOperation = 'lighter';
    g = ctx.createRadialGradient(p.x - R * 0.15, p.y - R * 0.15, 0, p.x, p.y, R * 0.9); g.addColorStop(0, 'rgba(255,255,255,0.28)'); g.addColorStop(1, 'rgba(255,255,255,0)'); ctx.fillStyle = g; ctx.beginPath(); ctx.arc(p.x, p.y, R * 0.9, 0, 7); ctx.fill();
    ctx.translate(p.x, p.y); ctx.scale(1, 0.018); const sg = ctx.createRadialGradient(0, 0, 0, 0, 0, R * 10); sg.addColorStop(0, 'rgba(' + K.glow + ',' + (0.5 * K.streak).toFixed(3) + ')'); sg.addColorStop(1, 'rgba(' + K.glow + ',0)'); ctx.fillStyle = sg; ctx.beginPath(); ctx.arc(0, 0, R * 12, 0, 7); ctx.fill();
    ctx.restore();
  }
  drawStar(ctx, kind, p, t, sc) { const R = (kind === 'rouge' ? 22 : 13) * (sc || 1) * p.k * 1.4; this.drawSun(ctx, p, R, kind, t, kind + (sc || 1)); }
  draw(t, simH) {
    const cv = this.cv; if (!cv) return; const ctx = cv.getContext('2d'); const dpr = this.dpr || 1; const vw = this.state.vw, vh = this.state.vh;
    this.f = Math.min(vw, vh) * 1.05; ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.fillStyle = '#010309'; ctx.fillRect(0, 0, vw, vh);
    const c = this.cam;
    if (this.sky) { const sw = vw * 2.2, sh = sw / 2; const ox = -(((c.yaw / (Math.PI * 2)) % 1 + 1) % 1) * sw, oy = (vh - sh) / 2 + (c.pitch - 0.8) * 160; ctx.globalAlpha = 0.9; ctx.drawImage(this.sky, ox, oy, sw, sh); ctx.drawImage(this.sky, ox + sw, oy, sw, sh); ctx.globalAlpha = 1; }
    for (const s of this.stars) { const p = this.rot(s); if (p.z <= 0.05) continue; const x = vw * 0.42 + p.x / p.z * this.f * 0.9, y = vh / 2 + p.y / p.z * this.f * 0.9; if (x < 0 || y < 0 || x > vw || y > vh) continue; ctx.globalAlpha = 0.25 + s.b * 0.6 * (0.6 + 0.4 * Math.sin(t / 700 + s.tw)); ctx.fillStyle = 'rgb(220,235,255)'; const sz = s.b > 0.93 ? 2 : 1; ctx.fillRect(x, y, sz, sz); } ctx.globalAlpha = 1;
    // ecliptic grid
    ctx.lineWidth = 1;
    this.SYS.forEach((S) => { if (S.id === 'helia') return; const C = S.c, on = this.focus === S.id; for (let rr = 55; rr <= S.rmax; rr += 55) { ctx.strokeStyle = 'rgba(' + S.rgb + ',' + (on ? 0.06 : 0.035) + ')'; ctx.beginPath(); for (let i = 0; i <= 72; i++) { const th = i / 72 * Math.PI * 2; const q = this.proj({ x: C.x + rr * Math.cos(th), y: C.y, z: C.z + rr * Math.sin(th) }); i ? ctx.lineTo(q.x, q.y) : ctx.moveTo(q.x, q.y); } ctx.stroke(); } });
    for (let rr = 60; rr <= 400; rr += 55) { ctx.strokeStyle = 'rgba(90,170,255,' + (rr % 110 === 5 ? 0.07 : 0.045) + ')'; ctx.beginPath(); for (let i = 0; i <= 96; i++) { const th = i / 96 * Math.PI * 2; const q = this.proj({ x: rr * Math.cos(th), y: 0, z: rr * Math.sin(th) }); i ? ctx.lineTo(q.x, q.y) : ctx.moveTo(q.x, q.y); } ctx.stroke(); }
    for (let i = 0; i < 12; i++) { const th = i / 12 * Math.PI * 2; const a = this.proj({ x: 40 * Math.cos(th), y: 0, z: 40 * Math.sin(th) }), b = this.proj({ x: 400 * Math.cos(th), y: 0, z: 400 * Math.sin(th) }); const gr = ctx.createLinearGradient(a.x, a.y, b.x, b.y); gr.addColorStop(0, 'rgba(90,170,255,0.08)'); gr.addColorStop(1, 'rgba(90,170,255,0)'); ctx.strokeStyle = gr; ctx.beginPath(); ctx.moveTo(a.x, a.y); ctx.lineTo(b.x, b.y); ctx.stroke(); }
    const sunZ = this.proj({ x: 0, y: 0, z: 0 }).zz; this.drawFog(ctx, t, false, sunZ);
    // orbits
    this.P.forEach((pl) => {
      let prev = null, niveau = -1; const S = this.SYSM[pl.sys], C = S.c;
      const teinte = (front) => pl.far ? 'rgba(' + S.rgb + ',' + (0.1 + front * 0.22) + ')' : (pl.locked ? 'rgba(127,155,176,' + (0.12 + front * 0.18) + ')' : 'rgba(110,200,255,' + (0.14 + front * 0.36) + ')');
      ctx.lineWidth = 1; ctx.setLineDash(pl.locked || pl.far ? [4, 6] : []);
      for (let i = 0; i <= 180; i++) { const th = i / 180 * Math.PI * 2; const pt = this.proj({ x: C.x + pl.a * Math.cos(th), y: C.y + pl.a * Math.sin(th) * Math.sin(pl.inc), z: C.z + pl.a * Math.sin(th) * Math.cos(pl.inc) });
        if (prev) { const n = Math.round(Math.max(0, Math.min(1, (c.dist + 250 - pt.zz) / 500)) * 12);
          if (n !== niveau) { if (niveau >= 0) ctx.stroke(); niveau = n; ctx.strokeStyle = teinte(n / 12); ctx.beginPath(); ctx.moveTo(prev.x, prev.y); }
          ctx.lineTo(pt.x, pt.y); }
        prev = pt; }
      if (niveau >= 0) ctx.stroke(); ctx.setLineDash([]);
    });
    this.drawRocks(ctx, simH, t);
    for (const b of this.belt) { const th = b.ph + simH * 2 * Math.PI / 600; const p = this.proj({ x: b.a * Math.cos(th), y: b.y, z: b.a * Math.sin(th) }); ctx.fillStyle = 'rgb(190,170,150)'; ctx.globalAlpha = 0.25 + b.s * 0.45; ctx.fillRect(p.x, p.y, b.s > 0.8 ? 1.6 : 1, b.s > 0.8 ? 1.6 : 1); } ctx.globalAlpha = 1;
    { const C = this.SYSM.orvande.c; for (const d of this.dust) { const th = d.ph + simH * d.w * 0.25; const p = this.proj({ x: C.x + d.a * Math.cos(th), y: C.y + d.y, z: C.z + d.a * Math.sin(th) }); if (p.zz < 20 || p.x < 0 || p.y < 0 || p.x > vw || p.y > vh) continue; ctx.fillStyle = d.s > 0.7 ? 'rgb(255,170,120)' : 'rgb(200,90,70)'; ctx.globalAlpha = 0.12 + d.s * 0.3; const z = d.s > 0.9 ? 1.6 : 1; ctx.fillRect(p.x, p.y, z, z); } ctx.globalAlpha = 1; }
    // face-à-face du jour (D112) : deux planètes côte à côte
    { const G = { x: -407, y: -40, z: 235 }, gl = Math.atan2(G.z, G.x) / (Math.PI * 2); const near = (d) => { const x = ((d % 1) + 1.5) % 1 - 0.5; return Math.max(0, 1 - Math.abs(x) / 0.035); };
      const sunP = this.proj({ x: 0, y: 0, z: 0 }); ctx.save(); ctx.setLineDash([2, 7]); ctx.lineDashOffset = -t / 60; ctx.lineWidth = 1;
      for (let i = 0; i < 3; i++) for (let j = i + 1; j < 3; j++) { const A = this.P[i], B = this.P[j]; const c = near(this.lonT(A, simH) - this.lonT(B, simH)); if (!c) continue;
        const pa = this.proj(this.posAt(A, simH)), pb = this.proj(this.posAt(B, simH)); ctx.strokeStyle = 'rgba(255,214,150,' + (0.55 * c).toFixed(3) + ')'; ctx.beginPath(); ctx.moveTo(pa.x, pa.y); ctx.lineTo(pb.x, pb.y); ctx.stroke(); }
      ctx.restore(); }
    // objects
    const items = [{ id: 'sun', p: this.proj({ x: 0, y: 0, z: 0 }) }];
    this.P.forEach((pl) => { const P = this.posAt(pl, simH); items.push({ id: pl.id, pl, P, p: this.proj(P) }); });
    this.SYS.forEach((S) => { S.gates.forEach((Gt) => items.push({ id: Gt.id, G: Gt.pos, S, p: this.proj(Gt.pos) })); if (S.id === 'orvande') items.push({ id: 'star', kind: 'rouge', S, p: this.proj(S.c) }); });
    { const S = this.SYSM.kessir; items.push({ id: 'star', kind: 'bleue', sc: 1.6, S, p: this.proj(S.c) }); }

    items.sort((a, b) => b.p.zz - a.p.zz);
    this.screen = [];
    this.budget = performance.now() + 7;
    { const proches = items.filter((it) => it.pl && it.p.zz >= 20).sort((a, b) => a.p.zz - b.p.zz);
      for (const it of proches) { const { pl, P, p } = it; const r = Math.max(3, pl.size * p.k * 2.25); if (p.x < -r * 3 || p.y < -r * 3 || p.x > vw + r * 3 || p.y > vh + r * 3) continue;
        const Cs = this.SYSM[pl.sys].c, Pr = { x: P.x - Cs.x, y: P.y - Cs.y, z: P.z - Cs.z }; it.spr = this.planetSprite(t, pl, r, Pr, pl.tidal ? Math.PI - Math.atan2(-Pr.x, -Pr.z) : simH * pl.spin + t / 9000 * pl.spin * 6); } }
    const routeT = this.posAt(this.P[0], simH), routeA = this.posAt(this.P[1], simH);
    const arc = (A, B, s) => ({ x: A.x + (B.x - A.x) * s, y: A.y + (B.y - A.y) * s - Math.sin(Math.PI * s) * 70, z: A.z + (B.z - A.z) * s });
    const drawRoute = (A, B, col, prog, label) => {
      ctx.save(); ctx.lineWidth = 5; ctx.strokeStyle = col.replace('1)', '0.12)'); ctx.beginPath(); for (let i = 0; i <= 60; i++) { const q = this.proj(arc(A, B, i / 60)); i ? ctx.lineTo(q.x, q.y) : ctx.moveTo(q.x, q.y); } ctx.stroke();
      ctx.lineWidth = 1.4; ctx.strokeStyle = col; ctx.setLineDash([7, 6]); ctx.lineDashOffset = -t / 35; ctx.stroke(); ctx.restore();
      const s0 = this.proj(arc(A, B, prog)), s1 = this.proj(arc(A, B, Math.min(1, prog + 0.01))); const ang = Math.atan2(s1.y - s0.y, s1.x - s0.x);
      const tr = this.proj(arc(A, B, Math.max(0, prog - 0.06))); const gr = ctx.createLinearGradient(tr.x, tr.y, s0.x, s0.y); gr.addColorStop(0, col.replace('1)', '0)')); gr.addColorStop(1, col.replace('1)', '0.9)'));
      ctx.strokeStyle = gr; ctx.lineWidth = 3; ctx.beginPath(); ctx.moveTo(tr.x, tr.y); ctx.lineTo(s0.x, s0.y); ctx.stroke();
      for (let k = 1; k <= 6; k++) { const sp = this.proj(arc(A, B, Math.max(0, prog - k * 0.012 - ((t / 400 + k) % 1) * 0.004))); ctx.fillStyle = col.replace('1)', (0.6 - k * 0.08).toFixed(2) + ')'); ctx.beginPath(); ctx.arc(sp.x + Math.sin(t / 200 + k) * 1.5, sp.y + Math.cos(t / 230 + k) * 1.5, 1.6 - k * 0.15, 0, 7); ctx.fill(); }
      ctx.save(); ctx.translate(s0.x, s0.y); ctx.rotate(ang); ctx.fillStyle = '#ffffff'; ctx.shadowColor = col; ctx.shadowBlur = 12; ctx.beginPath(); ctx.moveTo(9, 0); ctx.lineTo(-6, -5); ctx.lineTo(-3, 0); ctx.lineTo(-6, 5); ctx.closePath(); ctx.fill(); ctx.restore();
      if (label) { ctx.font = '12px "Share Tech Mono", monospace'; const w = ctx.measureText(label).width + 12; ctx.fillStyle = 'rgba(2,8,18,0.8)'; ctx.fillRect(s0.x + 12, s0.y - 26, w, 18); ctx.strokeStyle = col.replace('1)', '0.6)'); ctx.lineWidth = 1; ctx.strokeRect(s0.x + 12.5, s0.y - 25.5, w - 1, 17); ctx.fillStyle = col; ctx.textAlign = 'left'; ctx.fillText(label, s0.x + 18, s0.y - 13); }
    };
    let routesDrawn = false; this.kStream = false;
    for (const it of items) {
      if (it.p.zz < 20) continue;
      if (it.id === 'sun') {
        const p = it.p, R = 30 * p.k * 1.4; this.drawSun(ctx, p, R, 'jaune', t, 'helia');
        continue;
      }
      if (it.id.indexOf('gate') === 0) { this.drawGate(ctx, it.G, it.p, t, this.state.sel === it.id, it.S.c, it.S.gc); this.screen.push({ id: it.id, x: it.p.x, y: it.p.y, r: Math.max(12, 13.5 * it.p.k * 1.4) }); continue; }
      if (it.id === 'star') { this.drawStar(ctx, it.kind, it.p, t, it.sc); continue; }
      const { pl, P, p } = it; const r = Math.max(3, pl.size * p.k * 2.25);
      if (p.x < -r * 3 || p.y < -r * 3 || p.x > vw + r * 3 || p.y > vh + r * 3) continue;
      { const sp0 = this.proj(this.SYSM[pl.sys].c); let lx = sp0.x - p.x, ly = sp0.y - p.y; const ll = Math.hypot(lx, ly) || 1; lx /= ll; ly /= ll; const at = pl.atmo.join(',');
        ctx.save(); ctx.globalCompositeOperation = 'lighter'; const hg = ctx.createRadialGradient(p.x + lx * r * 0.18, p.y + ly * r * 0.18, r * 0.92, p.x, p.y, r * 1.45); hg.addColorStop(0, 'rgba(' + at + ',0.38)'); hg.addColorStop(0.35, 'rgba(' + at + ',0.12)'); hg.addColorStop(1, 'rgba(' + at + ',0)'); ctx.fillStyle = hg; ctx.beginPath(); ctx.arc(p.x, p.y, r * 1.5, 0, 7); ctx.fill(); ctx.restore(); }
      if (pl.ring) this.drawRing(ctx, pl, P, p, false);
      const Cs = this.SYSM[pl.sys].c, Pr = { x: P.x - Cs.x, y: P.y - Cs.y, z: P.z - Cs.z }; void Pr; const spr = it.spr || pl.cv; const ssc = (spr.sc || 1) * ((pl.lastR && pl.lastR.r) ? pl.lastR.r / r : 1), dw = spr.width / ssc; ctx.drawImage(spr, p.x - dw / 2, p.y - dw / 2, dw, dw);
      if (pl.ring) this.drawRing(ctx, pl, P, p, true);
      this.screen.push({ id: pl.id, x: p.x, y: p.y, r });
      const sel = this.state.sel === pl.id; const col = sel ? '#ffffff' : pl.color; const b = r + 7, L = 6;
      if (sel) { ctx.save(); ctx.strokeStyle = pl.color; ctx.lineWidth = 1.4; ctx.setLineDash([4, 6]); ctx.lineDashOffset = -t / 40; ctx.beginPath(); ctx.arc(p.x, p.y, r + 12, 0, 7); ctx.stroke(); ctx.setLineDash([]); ctx.strokeStyle = 'rgba(255,255,255,0.8)';
        for (let k = 0; k < 4; k++) { const an = k * Math.PI / 2 + t / 3000; ctx.beginPath(); ctx.moveTo(p.x + Math.cos(an) * (r + 16), p.y + Math.sin(an) * (r + 16)); ctx.lineTo(p.x + Math.cos(an) * (r + 23), p.y + Math.sin(an) * (r + 23)); ctx.stroke(); } ctx.restore(); }
      else { ctx.strokeStyle = col; ctx.lineWidth = 1; [[-1, -1], [1, -1], [1, 1], [-1, 1]].forEach(([sx, sy]) => { ctx.beginPath(); ctx.moveTo(p.x + sx * b, p.y + sy * (b - L)); ctx.lineTo(p.x + sx * b, p.y + sy * b); ctx.lineTo(p.x + sx * (b - L), p.y + sy * b); ctx.stroke(); }); }
      if (!sel && (pl.sys === this.focus || p.k > 0.62)) { ctx.strokeStyle = col; ctx.lineWidth = 1; ctx.beginPath(); ctx.moveTo(p.x + b, p.y - b); ctx.lineTo(p.x + b + 18, p.y - b - 14); ctx.lineTo(p.x + b + 30, p.y - b - 14); ctx.stroke();
        ctx.font = '700 14px Rajdhani, sans-serif'; const tw = ctx.measureText(pl.name).width; ctx.fillStyle = 'rgba(2,8,18,0.72)'; ctx.fillRect(p.x + b + 30, p.y - b - 34, tw + 16, 34); ctx.fillStyle = pl.color; ctx.fillRect(p.x + b + 30, p.y - b - 34, 2, 34);
        ctx.textAlign = 'left'; ctx.fillStyle = col; ctx.fillText(pl.name, p.x + b + 38, p.y - b - 18);
        ctx.font = '10px "Share Tech Mono", monospace'; ctx.fillStyle = 'rgba(160,190,220,0.85)'; ctx.fillText(pl.far ? 'HORS DE PORTÉE' : (pl.locked ? 'NON COLONISÉE' : (pl.id === this.chezSoi ? 'MA PLANÈTE' : 'COLONISÉE')), p.x + b + 38, p.y - b - 5); }
    }
    // Les sauts en cours (D600) : une route animée de la planète de départ à celle d'arrivée.
    for (const r of this.routes) {
      const A = this.P.find((x) => x.id === r.de), B = this.P.find((x) => x.id === r.vers); if (!A || !B) continue;
      const maintenant = Date.now() / 1000 + r.decalage, prog = Math.max(0, Math.min(1, (maintenant - r.depart) / Math.max(1, r.arrivee - r.depart)));
      drawRoute(this.posAt(A, simH), this.posAt(B, simH), 'rgba(67,209,255,1)', prog, r.label); routesDrawn = true;
    }
    void routesDrawn;
    this.drawFog(ctx, t, true, sunZ);
    this.SYS.forEach((S) => { if (S.id === this.focus && !this.follow) return; if (this.follow && S.id === this.SYSM[this.P.find((x) => x.id === this.follow).sys].id) return; const p = this.proj(S.c); if (p.zz < 20 || p.x < 0 || p.y < 0 || p.x > vw || p.y > vh) return;
      const x = p.x + 16, y = p.y + 18; ctx.font = '700 13px Rajdhani, sans-serif'; const w1 = ctx.measureText(S.name).width; ctx.font = '10px "Share Tech Mono", monospace'; const w2 = ctx.measureText('SYSTÈME · 3 PLANÈTES').width; const w = Math.max(w1, w2) + 16;
      ctx.fillStyle = 'rgba(2,8,18,0.66)'; ctx.fillRect(x, y, w, 32); ctx.fillStyle = S.col; ctx.fillRect(x, y, 2, 32); ctx.textAlign = 'left'; ctx.font = '700 13px Rajdhani, sans-serif'; ctx.fillStyle = '#e8f3ff'; ctx.fillText(S.name, x + 8, y + 14); ctx.font = '10px "Share Tech Mono", monospace'; ctx.fillStyle = 'rgba(160,190,220,0.85)'; ctx.fillText('SYSTÈME · 3 PLANÈTES', x + 8, y + 26);
      this.screen.push({ id: 'sys-' + S.id, x: x + w / 2, y: y + 16, r: Math.max(16, w / 2) }); });
    const inH = (this.follow ? (this.P.find((x) => x.id === this.follow) || {}).sys : this.focus) === 'helia';
    const ss = this.screen.find((x) => x.id === this.state.sel);
    if (!ss && this.card) this.card.style.transform = 'translate(-600px,-600px)';
    if (ss && this.card) { const cw = 250, ch = this.card.offsetHeight || 170, maxX = vw - 260 - 28 - cw; let x = ss.x + ss.r + 34, y = ss.y + ss.r + 10; if (x > maxX) x = ss.x - ss.r - 34 - cw; x = Math.max(14, Math.min(maxX, x)); y = Math.max(64, Math.min(vh - ch - 96, y));
      this.card.style.transform = 'translate(' + Math.round(x) + 'px,' + Math.round(y) + 'px)';
      const ax = x < ss.x ? x + cw : x, ay = y + 16; ctx.strokeStyle = 'rgba(200,230,255,0.35)'; ctx.lineWidth = 1; ctx.beginPath(); ctx.moveTo(ss.x + (ax > ss.x ? 1 : -1) * (ss.r + 12) * 0.75, ss.y + (ss.r + 12) * 0.66); ctx.lineTo(ax, ay); ctx.stroke(); ctx.fillStyle = 'rgba(200,230,255,0.7)'; ctx.fillRect(ax - 2, ay - 2, 4, 4); }
  }
  renderVals() {
    const st = this.state; const T = this.P[0], A = this.P[1];
    const now = this.sim || 0, hod = ((now % 72) + 72) % 72; const fmt = (x) => { const mm = Math.round(x * 60); return Math.floor(mm / 60) + ' h ' + String(mm % 60).padStart(2, '0'); }; const DN = ['lun.', 'mar.', 'mer.', 'jeu.', 'ven.', 'sam.', 'dim.'];
    const nextEv = (k) => { let b = 999; this.events().forEach((e) => { if (e.k === k) { const d = ((e.h - hod) % 72 + 72) % 72; if (d < b) b = d; } }); return b; };
    const when = (k) => { const d = nextEv(k); if (d < 2 || d > 70) return 'maintenant · saut express'; const at = now + d, dn = DN[((Math.floor(at / 24) % 7) + 7) % 7], hr = Math.round(at % 24); return dn + ' ' + String(hr).padStart(2, '0') + ' h · dans ' + fmt(d); };
    const dur = (off) => { const h = now + off, a = this.posAt(T, h), b = this.posAt(A, h); const m = Math.round(Math.hypot(a.x - b.x, a.y - b.y, a.z - b.z) * 0.62); return Math.floor(m / 60) + ' h ' + String(m % 60).padStart(2, '0'); };
    const nC = nextEv('teide-aliare'); const opts = [[0, 'MAINTENANT'], [6, '+6 H'], [12, '+12 H'], [Math.round(nC * 100) / 100, 'RENCONTRE · ' + fmt(nC)]];
    const durs = opts.map(([o]) => dur(o)); const best = durs.map((d) => { const [h, m] = d.split(' h '); return +h * 60 + +m; }); const minI = best.indexOf(Math.min.apply(null, best));
    const departs = opts.map(([o, label], i) => ({ label, dur: durs[i], dc: i === minI ? '#5fe0a0' : '#43d1ff', bg: (st.offI || 0) === i ? 'rgba(67,209,255,0.18)' : 'transparent', border: (st.offI || 0) === i ? '#43d1ff' : 'rgba(120,190,255,0.2)', pick: () => this.setState({ offset: o, offI: i }) }));
    // Les trois planètes ouvertes (D684) : la sienne, puis les deux rivales.
    const tag = (id) => (id === this.chezSoi ? 'MA PLANÈTE' : 'PLANÈTE RIVALE');
    const siege = (id) => (id === this.chezSoi ? ' Siège de votre Avant-poste.' : '');
    const PLs = {
      teide: { name: 'TEIDE', tag: tag('teide'), color: '#43d1ff', info: 'Monde volcanique, océans peu profonds. Infesté par l’Essaim au nord.' + siege('teide'), rows: [['Métropoles', '3']], btn: 'VUE SURFACE', link: 1, href: 'Planete.dc.html' },
      aliare: { name: 'ALIARE', tag: tag('aliare'), color: '#e0803a', info: 'Désert ferreux balayé par les tempêtes.' + siege('aliare'), rows: [['Métropoles', '3']], btn: 'VUE SURFACE', link: 1, href: 'PlaneteAliare.dc.html' },
      celean: { name: 'CELEAN', tag: tag('celean'), color: '#7f9bb0', info: 'Monde glacé, cerclé d’anneaux de glace.' + siege('celean'), rows: [['Métropoles', '3'], ['Température', '−142 °C']], btn: 'VUE SURFACE', link: 1, href: '#' },
      jademe: { name: 'JADEME', tag: 'HORS DE PORTÉE', color: '#5fbf6a', info: 'Jungle continentale sous une naine rouge : forêts presque noires, marais tièdes, pluie quasi permanente.', rows: [['Système', 'Orvande'], ['Biome', 'Jungle et marais'], ['Statut', 'Hors de portée', '#7f9bb0']], btn: 'INACCESSIBLE', link: 0, href: '#' },
      veyra: { name: 'VEYRA', tag: 'HORS DE PORTÉE', color: '#e6d3c0', info: 'La plus proche d’Orvande, elle lui montre toujours la même face : un désert de sel brûlant d’un côté, une nuit de glace de l’autre. La vie ne tient que sur la bande du crépuscule.', rows: [['Système', 'Orvande'], ['Biome', 'Sel et crépuscule'], ['Statut', 'Hors de portée', '#7f9bb0']], btn: 'INACCESSIBLE', link: 0, href: '#' },
      ossane: { name: 'OSSANE', tag: 'HORS DE PORTÉE', color: '#b48ad6', info: 'Géante de gaz violette, bandes de nuages et tempête rouge plus large que Teide. Pas de sol : on ne s’y pose pas.', rows: [['Système', 'Orvande'], ['Biome', 'Géante gazeuse'], ['Statut', 'Hors de portée', '#7f9bb0']], btn: 'INACCESSIBLE', link: 0, href: '#' },
      naesepe: { name: 'NAESEPE', tag: 'HORS DE PORTÉE', color: '#3fd6c8', info: 'Un océan sans fin, des archipels de corail, trois cyclones qui ne s’arrêtent jamais.', rows: [['Système', 'Kessir'], ['Biome', 'Océan et archipels'], ['Statut', 'Hors de portée', '#7f9bb0']], btn: 'INACCESSIBLE', link: 0, href: '#' },
      thalys: { name: 'THALYS', tag: 'HORS DE PORTÉE', color: '#d7b8ff', info: 'La plus lointaine et la plus froide : une croûte de cristaux gelés qui renvoie la lumière bleue de Kessir. Le sol chante quand le vent passe.', rows: [['Système', 'Kessir'], ['Biome', 'Cristaux'], ['Statut', 'Hors de portée', '#7f9bb0']], btn: 'INACCESSIBLE', link: 0, href: '#' },
      meride: { name: 'MÉRIDE', tag: 'HORS DE PORTÉE', color: '#c9d34a', info: 'La plus proche de Kessir, écrasée de chaleur : brume de soufre et lacs d’acide vert. Les sondes y fondent en quelques heures.', rows: [['Système', 'Kessir'], ['Biome', 'Soufre et acide'], ['Statut', 'Hors de portée', '#7f9bb0']], btn: 'INACCESSIBLE', link: 0, href: '#' }
    };
    const GI = { helia: 'Construite par l’Empire bien avant les colons.', orvande: 'Mangée de poussière rouge, elle n’a pas servi depuis des siècles.', kessir: 'La lumière bleue de Kessir fait vibrer son anneau.' };
    const nm = (x) => x.charAt(0) + x.slice(1).toLowerCase();
    this.SYS.forEach((S) => S.gates.forEach((Gt) => { if (!Gt.to) { PLs[Gt.id] = { name: 'PORTE DE SAUT', tag: S.name + ' → HORS SECTEUR', color: 'rgb(' + S.gc + ')', info: 'Porte impériale tournée vers l’extérieur du secteur Hélia : elle mène vers d’autres secteurs de la galaxie. ' + GI[S.id] + ' Inactive pour l’instant.', rows: [['Statut', 'inactive', '#7f9bb0'], ['Vers', 'autres secteurs']], btn: 'INACTIVE', link: 0, href: '#' }; return; }
      const T = this.SYSM[Gt.to]; PLs[Gt.id] = { name: 'PORTE DE SAUT', tag: S.name + ' → ' + T.name, color: 'rgb(' + S.gc + ')', info: 'Porte impériale ' + (/^[AEIOUÉH]/.test(S.name) ? 'd’' : 'de ') + S.name.charAt(0) + S.name.slice(1).toLowerCase() + ', tournée vers ' + T.name.charAt(0) + T.name.slice(1).toLowerCase() + '. ' + GI[S.id] + ' Inactive pour l’instant.', rows: [['Statut', 'inactive', '#7f9bb0'], ['Vers', T.name.charAt(0) + T.name.slice(1).toLowerCase()], ['Distance', '2 400 UA']], btn: 'INACTIVE', link: 0, href: '#' }; }));
    const PL = PLs[st.sel || this.chezSoi] || { name: '', tag: '', color: '#43d1ff', info: '', rows: [], btn: '', link: 0, href: '#' };
    const EVR = { teide: [['Face à Aliare', 'teide-aliare'], ['Face à Celean', 'teide-celean']], aliare: [['Face à Teide', 'teide-aliare'], ['Face à Celean', 'aliare-celean']], celean: [['Face à Teide', 'teide-celean'], ['Face à Aliare', 'aliare-celean']] }[st.sel || this.chezSoi] || [];
    PL.rows = PL.rows.concat(EVR.map(([k, e]) => [k, when(e), '#ffd696']));
    const systems = ['orvande', 'helia', 'kessir'].map((k) => this.SYSM[k]).map((S) => { const on = (st.sys || 'helia') === S.id; return { n: S.name, c: S.col, tip: S.tip, on, bg: on ? 'rgba(67,209,255,0.1)' : 'transparent', bd: on ? S.col : 'transparent', fg: on ? '#e8f3ff' : '#9fb6d2', go: () => this.goSys(S.id) }; });
    const pl = { ...PL, rows: PL.rows.map(([k, v, c]) => ({ k, v, c: c || '#e8f3ff' })), btnBg: PL.link ? '#43d1ff' : 'transparent', btnFg: PL.link ? '#03101c' : '#6f88ad', btnBorder: PL.link ? '#43d1ff' : 'rgba(120,190,255,0.2)' };
    const fs = this.FLEETS.find((f) => f.id === st.fsel);
    const fc = fs ? { ...fs, followL: this.follow === fs.planet ? 'SUIVIE' : 'SUIVRE', follow: () => { this.follow = fs.planet; this.camT.dist = 420; this.setState({ sel: fs.planet }); }, go: () => { try { window.sessionStorage.setItem('fd-unit', fs.unit); } catch (e) {} } } : { name: '', where: '', c: '', line: '', hasP: false, p: 0, eta: '', followL: '', href: '#', goL: '' };
    const fleets = this.FLEETS.map((f) => ({ ...f, on: st.fsel === f.id, bg: st.fsel === f.id ? 'rgba(67,209,255,0.1)' : 'transparent', bd: st.fsel === f.id ? '#43d1ff' : 'transparent', fg: st.fsel === f.id ? '#e8f3ff' : '#9fb6d2', tip: f.name + ' · ' + f.where.toLowerCase(), pick: () => this.pickFleet(f.id) }));
    const traffic = [
      { n: 'Atlas de Lysandre', route: 'Aliare → Teide · livraison boutique', eta: '00:48:10', p: 30, c: '#aabed7' },
      { n: 'Inconnu', route: 'Aliare → Teide · signature Raider', eta: '01:12:05', p: 12, c: '#ff5f5f' }
    ];
    return { systems, cardDisp: st.sel ? 'flex' : 'none', pl, departs, traffic, fleets, fc, hasFc: !!fs, trafN: traffic.length, trafOpen: !!st.traf, trafI: st.traf ? '▴' : '▾', trafTog: () => this.setState({ traf: !st.traf }), clock: st.clock, cursor: st.drag ? 'grabbing' : 'grab', setWrap: this.setWrap, setCv: this.setCv, setCard: this.setCard,
      playIcon: st.playing ? 'M7 5h4v14H7zM13 5h4v14h-4z' : 'M7 4l13 8-13 8z', playLabel: st.playing ? 'Mettre en pause' : 'Reprendre',
      togglePlay: () => this.setState({ playing: !st.playing }), openGal: () => this.openGal(), followSel: () => { const bp = this.P.find((x) => x.id === st.sel); if (!bp) return; this.follow = st.sel; this.focus = bp.sys; this.setState({ sys: bp.sys }); this.camT.dist = 330; },
      resetView: () => { this.follow = null; this.focus = 'helia'; this.setState({ sys: 'helia' }); this.camT = { yaw: -0.5, pitch: 0.95, dist: 760 }; } };
  }
}
