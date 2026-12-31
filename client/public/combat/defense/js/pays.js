// Le pays autour de la colonie : 520 × 460 unités, assez pour 54 anneaux de tuiles. Il est fait des morceaux secs de la carte de Teide,
// agrandis, posés sur une trame de triangles et fondus les uns dans les autres : aucune mer, aucune répétition visible. Le relief et l'image suivent la même trame.
import { Moteur, Sol } from '../moteur/cinema-moteur.js';
import { BASE } from './terrain.js';
/** K : l'agrandissement de la carte. E : le côté d'un triangle de la trame. */
export const PAYS = { K: 3.3, E: 58, L: 520, H: 460, x: BASE.x - 260, z: BASE.z - 230 };
const { K, E } = PAYS, R3 = Math.sqrt(3) / 2, N = 32, lis = (a, b, v) => { const t = Math.min(1, Math.max(0, (v - a) / (b - a))); return t * t * (3 - 2 * t); };
const hache = (a, b) => { let t = Math.imul(a * 73856093 ^ b * 19349663 ^ 0x5f3759df, 0x5bd1e995); t = Math.imul(t ^ (t >>> 13), 1274126177); return ((t ^ (t >>> 16)) >>> 0) / 4294967296; };

/** Le relief : une seule grille, lue de la même façon par le calcul et par la carte graphique. */
export class Relief {
  constructor(sol) {
    this.gx = 652; this.gz = 577; this.px = PAYS.L / (this.gx - 1); this.pz = PAYS.H / (this.gz - 1); const L = this.secs(sol), C = (this.C = new Float32Array(N * N * 4)), n = L.length;
    for (let j = 0; j < N; j++) for (let i = 0; i < N; i++) { const a = i - N / 2, b = j - N / 2, c = !a && !b ? { x: BASE.x, z: BASE.z, h: null } : L[(hache(a, b) * n) | 0], k = (j * N + i) * 4; C[k] = c.x; C[k + 1] = c.z; C[k + 2] = c.h ?? this.moyen(sol, c.x, c.z); }
    const { gx, gz } = this, G = (this.G = new Float32Array(gx * gz)); for (let j = 0; j < gz; j++) for (let i = 0; i < gx; i++) G[j * gx + i] = this.brut(sol, PAYS.x + i * this.px, PAYS.z + j * this.pz);
    // la colonie est posée sur un replat
    let s = 0, m = 0; for (let j = 0; j < gz; j++) for (let i = 0; i < gx; i++) if (Math.hypot(PAYS.x + i * this.px - BASE.x, PAYS.z + j * this.pz - BASE.z) < BASE.r) { s += G[j * gx + i]; m++; } s /= m; for (let j = 0; j < gz; j++) for (let i = 0; i < gx; i++) { const d = Math.hypot(PAYS.x + i * this.px - BASE.x, PAYS.z + j * this.pz - BASE.z), k = j * gx + i; if (d < 12) G[k] += (s - G[k]) * (1 - lis(BASE.r * 1.1, BASE.r * 1.1 + 5, d)); }
  }
  lu(sol, x, z) { return Sol.lis(sol.A, 560, 400, (x + 70) / 140, (48.5 - z) / 100); }
  moyen(sol, x, z) { let s = 0; for (let i = 0; i < 40; i++) { const a = i * 2.4, d = E / K * .7 * Math.sqrt(i / 40); s += this.lu(sol, x + Math.cos(a) * d, z + Math.sin(a) * d); } return s / 40; }
  /** Les coins de la carte où un disque entier est au sec. */
  secs(sol) { const r = E / K, L = []; for (let z = -51.5 + r; z <= 48.5 - r; z += 3) for (let x = -70 + r; x <= 70 - r; x += 3) { let n = 0; for (let i = 0; i < 260 && n < 1; i++) { const a = i * 2.4, d = r * 1.04 * Math.sqrt(i / 260), u = Math.round((x + Math.cos(a) * d + 70) * 4), v = Math.round((48.5 - z - Math.sin(a) * d) * 4); if (sol.eau[Math.min(399, Math.max(0, v)) * 560 + Math.min(559, Math.max(0, u))] > 14) n++; } if (n < 1) L.push({ x, z, h: this.moyen(sol, x, z) }); } return L.length ? L : [{ x: 0, z: 1, h: 0 }]; }
  brut(sol, x, z) {
    const q = (z - BASE.z) / E / R3, p = (x - BASE.x) / E - q * .5, i = Math.floor(p), j = Math.floor(q), u = p - i, v = q - j, S = u + v < 1 ? [[i, j, 1 - u - v], [i + 1, j, u], [i, j + 1, v]] : [[i + 1, j + 1, u + v - 1], [i, j + 1, 1 - u], [i + 1, j, 1 - v]]; let s = 0, t = 0;
    for (const [a, b, w] of S) { if (w < .02) continue; const k = ((b + N / 2) * N + a + N / 2) * 4, g = w * w * w; s += (this.lu(sol, this.C[k] + (x - BASE.x - E * (a + b * .5)) / K, this.C[k + 1] + (z - BASE.z - E * R3 * b) / K) - this.C[k + 2]) * g; t += g; }
    const d = Math.hypot(x - BASE.x, z - BASE.z); return s / t * (2.2 + 10 * lis(16, 90, d));
  }
  h(x, z) { const u = Math.min(this.gx - 1.001, Math.max(0, (x - PAYS.x) / this.px)), v = Math.min(this.gz - 1.001, Math.max(0, (z - PAYS.z) / this.pz)), i = u | 0, j = v | 0, a = u - i, b = v - j, G = this.G, k = j * this.gx + i; return (G[k] * (1 - a) + G[k + 1] * a) * (1 - b) + (G[k + this.gx] * (1 - a) + G[k + this.gx + 1] * a) * b; }
}

const PLEIN = `#version 300 es
out vec2 vU;void main(){vec2 p=vec2(float((gl_VertexID<<1)&2),float(gl_VertexID&2));vU=p;gl_Position=vec4(p*2.-1.,0.,1.);}`;
const COMPOSE = `#version 300 es
precision highp float;precision highp sampler2D;in vec2 vU;uniform sampler2D uC,uCen,uBruit;out vec4 o;
void main(){vec2 q=vec2(${PAYS.x.toFixed(1)},${PAYS.z.toFixed(1)})+vU*vec2(${PAYS.L.toFixed(1)},${PAYS.H.toFixed(1)}),e=(q-vec2(${BASE.x.toFixed(1)},${BASE.z.toFixed(1)}))/${E.toFixed(1)};float j=e.y/${R3.toFixed(7)},i=e.x-j*.5;ivec2 b=ivec2(floor(vec2(i,j)));vec2 f=fract(vec2(i,j));ivec2 V[3];vec3 w;
  if(f.x+f.y<1.){V=ivec2[3](b,b+ivec2(1,0),b+ivec2(0,1));w=vec3(1.-f.x-f.y,f.x,f.y);}else{V=ivec2[3](b+ivec2(1,1),b+ivec2(0,1),b+ivec2(1,0));w=vec3(f.x+f.y-1.,1.-f.x,1.-f.y);}
  vec3 c=vec3(0.);float s=0.;for(int k=0;k<3;k++){vec2 v=vec2(V[k]),p=texelFetch(uCen,V[k]+${N / 2},0).xy+(q-vec2(${BASE.x.toFixed(1)}+${E.toFixed(1)}*(v.x+v.y*.5),${BASE.z.toFixed(1)}+${(E * R3).toFixed(5)}*v.y))/${K.toFixed(2)};vec2 a=vec2((p.x+70.)/140.,(p.y+51.5)/100.);vec3 t=textureLod(uC,a,0.).rgb,m=textureLod(uC,a,6.).rgb;/* l'écume et les sels blancs prennent la couleur du sol voisin */float x=max(t.r,max(t.g,t.b)),y=min(t.r,min(t.g,t.b)),bl=smoothstep(.50,.62,y)*smoothstep(.42,.22,(x-y)/max(x,.01));t=mix(t,min(m,vec3(.62,.50,.33)),bl);t=mix(m,t,.80);
    float n=texture(uBruit,q*.013+v*.37).r*.7+texture(uBruit,q*.071+v*.61).g*.3,g=pow(max(w[k],0.)*(.35+1.3*n)*(.8+.5*dot(t,vec3(.33))),6.);c+=t*g;s+=g;}
  c/=max(s,1e-20);/* de grandes plages claires, ocres ou brunes, qui n'ont rien à voir avec la trame */float a_=texture(uBruit,q*.0031+.17).r*.6+texture(uBruit,q*.0083+.53).g*.4,b_=texture(uBruit,q*.0047+.71).b;c*=mix(vec3(.80,.77,.74),vec3(1.13,1.10,1.04),smoothstep(.32,.68,a_));c=mix(c,c*vec3(1.10,.94,.80),smoothstep(.52,.75,b_)*.8);o=vec4(c,1.);}`;

/** Le moteur du replay, avec un sol sans limite : une grille serrée suit la caméra, et le relief se lit dans une image. */
export class Plaine extends Moteur {
  lieu(sol, relief) {
    const g = this.g; this.traces(1); this.creuse(null, 1); this.poseMucus(null); this.sols = sol; this.relief = relief; this.long = null; const R = relief, D = new Float32Array(R.gx * R.gz * 4), z0 = R.h(BASE.x, BASE.z);
    for (let j = 0; j < R.gz; j++) for (let i = 0; i < R.gx; i++) { const k = j * R.gx + i, a = Math.max(0, i - 1), b = Math.min(R.gx - 1, i + 1), c = Math.max(0, j - 1), d = Math.min(R.gz - 1, j + 1); D[k * 4] = R.G[k] - z0; D[k * 4 + 1] = (R.G[j * R.gx + b] - R.G[j * R.gx + a]) / ((b - a) * R.px); D[k * 4 + 2] = (R.G[d * R.gx + i] - R.G[c * R.gx + i]) / ((d - c) * R.pz); }
    this.solH = this.texture(R.gx, R.gz, g.RGBA16F, g.RGBA, g.FLOAT, D, { repete: 2 }); this.cen = this.texture(N, N, g.RGBA32F, g.RGBA, g.FLOAT, R.C, { filtre: g.NEAREST });
    // la maille : régulière au milieu, étirée jusqu'à l'horizon ; ses pas sont en cases, le programme les met à l'échelle de ce que l'on voit
    const m = [190, 170, 150, 115, 95][this.niveau] ?? 150, e = 46, A = []; for (let i = e; i > 0; i--) A.push(-m - 5200 * Math.pow(i / e, 3)); for (let i = -m; i <= m; i++) A.push(i); for (let i = 1; i <= e; i++) A.push(m + 5200 * Math.pow(i / e, 3)); this.demi = m; const n = A.length, V = new Float32Array(n * n * 2), I = new Uint32Array((n - 1) * (n - 1) * 6);
    for (let j = 0, q = 0; j < n; j++) for (let i = 0; i < n; i++) { const k = j * n + i; V[k * 2] = A[i]; V[k * 2 + 1] = A[j]; if (i && j) { I.set([k - n - 1, k - 1, k - n, k - n, k - 1, k], q); q += 6; } }
    const a = g.createVertexArray(); g.bindVertexArray(a); g.bindBuffer(g.ARRAY_BUFFER, g.createBuffer()); g.bufferData(g.ARRAY_BUFFER, V, g.STATIC_DRAW); g.enableVertexAttribArray(0); g.vertexAttribPointer(0, 2, g.FLOAT, false, 8, 0); g.bindBuffer(g.ELEMENT_ARRAY_BUFFER, g.createBuffer()); g.bufferData(g.ELEMENT_ARRAY_BUFFER, I, g.STATIC_DRAW); g.bindVertexArray(null); this.sol = { a, n: I.length };
    this.terrain = { ...this.terrain, uSolH: this.solH, uSolR: [PAYS.x + R.px * -.5, PAYS.z + R.pz * -.5, 1 / (R.gx * R.px), 1 / (R.gz * R.pz)], uSolZ: z0, uMai: [0, 0, .1, 0] }; this.compile('compose', PLEIN, COMPOSE); this.releve('compose'); this.ts = {}; this.compose(sol.loin);
  }
  /** L'image du pays, composée une fois pour toutes (deux : la petite carte d'abord, la grande dès qu'elle arrive). */
  compose(i) {
    const g = this.g, w = this.leger ? 2048 : 4096, h = Math.round(w * PAYS.H / PAYS.L), s = this.texture(0, 0, g.RGB8, g.RGB, g.UNSIGNED_BYTE, i, { filtre: g.LINEAR_MIPMAP_LINEAR, repete: 2, niveaux: 1 }), x = this.ts.loin || this.texture(w, h, g.RGB8, g.RGB, g.UNSIGNED_BYTE, null, { filtre: g.LINEAR_MIPMAP_LINEAR, repete: 2 }), f = g.createFramebuffer();
    g.bindFramebuffer(g.FRAMEBUFFER, f); g.framebufferTexture2D(g.FRAMEBUFFER, g.COLOR_ATTACHMENT0, g.TEXTURE_2D, x, 0); g.viewport(0, 0, w, h); g.disable(g.DEPTH_TEST); g.disable(g.BLEND); this.plein('compose', { uC: s, uCen: this.cen, uBruit: this.bruit }); g.bindFramebuffer(g.FRAMEBUFFER, null); g.deleteFramebuffer(f); g.deleteTexture(s); if (this.lie) this.lie = []; g.bindTexture(g.TEXTURE_2D, x); g.generateMipmap(g.TEXTURE_2D); if (this.aniso) g.texParameterf(g.TEXTURE_2D, this.aniso.TEXTURE_MAX_ANISOTROPY_EXT, 8); this.ts.loin = x;
  }
  affine(sol) { const I = sol.neuf; if (!I) return; sol.neuf = null; this.compose(I.loin); I.loin.close(); I.pres.close(); }
  /** La maille se place sous ce que l'on regarde : x, z, et la distance de l'œil. Elle avance par pas entiers, pour que rien ne tremble. */
  vise(x, z, d, o) { /* vue rasante : on voit plus loin devant soi, la maille s'y avance et s'y étend */ if (o) { const X = x - o[0], Z = z - o[2], r = Math.min(1, Math.hypot(X, Z) / Math.max(1, d)), k = d * .30 * r / Math.max(.1, Math.hypot(X, Z)); x += X * k; z += Z * k; d *= 1 + .55 * r * r; } const p = [.098, .11, .125, .17, .20][this.niveau] ?? .12, k = Math.max(-4, Math.ceil(Math.log(d * .62 / (this.demi * p)) / Math.log(1.25))), s = p * 1.25 ** k; this.terrain.uMai = [Math.round(x / s) * s, Math.round(z / s) * s, s, this.demi]; }
  dessineSol() { const g = this.g, s = this.sol; g.bindVertexArray(s.a); g.drawElements(g.TRIANGLES, s.n, g.UNSIGNED_INT, 0); }
  /** Le champ des traces et des cratères : tout ce qui est creusé, et les abords. */
  memoire(R) { const c = this.trc.R; if (R.every((v, i) => Math.abs(v - c[i]) < 1e-6)) return 0; this.trc.R = R; this.traces(1); this.creuse(null, 1); return 1; }
}
