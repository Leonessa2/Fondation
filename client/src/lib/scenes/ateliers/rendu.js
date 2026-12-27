// Le rendu : une scène = un maillage fixe (le hall), un maillage de pièces mobiles, un tampon d'étincelles, un de fumées. Par
// image : ombres, relief de la vue, occlusion de contact, reflet au sol, scène, étincelles, halo, étalonnage.
import * as S from './nuances.js';
import { MATIERES } from './matieres.js';
import { PIECES, v3 } from './forge.js';

export const NL = 10;
const COMMUN = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 15, 16]; // les motifs du programme partagé
/** Le cadre des scènes et l'angle commun à tous les ateliers (D1206) : 35° sans perspective. */
export const CADRE = { L: 1396, H: 404, EL: 0.6109, YAW: 0.16 };
/** Le repère de l'œil : son axe, sa droite, son haut. */
const oeil = (EL, YAW) => { const AXE = [-Math.sin(YAW) * Math.cos(EL), -Math.sin(EL), -Math.cos(YAW) * Math.cos(EL)], DROITE = v3.nrm(v3.cross(AXE, [0, 1, 0])); return { AXE, DROITE, HAUT: v3.cross(DROITE, AXE) }; };
const COMMUNE = oeil(CADRE.EL, CADRE.YAW);
export const { AXE, DROITE, HAUT } = COMMUNE;
/** Une scène d'extérieur peut regarder plus bas sur l'horizon : `vue: [hauteur, côté]` en radians (D1255). */
export const vueDe = (sc) => (sc.vue ? oeil(...sc.vue) : COMMUNE);
const PROF = 40;
/** La perspective d'une scène d'extérieur (`recul`) : [x, y, distance] d'un point, à l'échelle du plan visé ; sans recul, la vue droite des ateliers. */
const oeilDe = (sc) => { const { AXE } = vueDe(sc); return v3.sub(sc.cible, v3.mul(AXE, sc.recul)); };

/** Niveaux de qualité. `ech` : points calculés par point affiché ; `ms` : lissage des bords ; `ao`, `mir`, `taps` : occlusion,
 *  reflet au sol, douceur des ombres. */
export const NIVEAUX = [
  { nom: 'Très haute', ech: 1.6, ms: 4, ao: 16, mir: 0.6, omb: 3072, taps: 20, air: 9 },
  { nom: 'Haute', ech: 1.2, ms: 4, ao: 10, mir: 0.5, omb: 2048, taps: 12, air: 6 },
  { nom: 'Moyenne', ech: 0.9, ms: 4, ao: 7, mir: 0, omb: 1536, taps: 6, air: 3 },
  { nom: 'Basse', ech: 0.66, ms: 2, ao: 0, mir: 0, omb: 1024, taps: 1, air: 0 },
];

const ortho = (o, X, Y, Z, lx, ly, z0, z1) => { // X, Y, Z : droite, haut, avant
  const kx = 2 / lx, ky = 2 / ly, kz = 2 / (z1 - z0), m = new Float32Array(16);
  for (let i = 0; i < 3; i++) { m[i * 4] = X[i] * kx; m[i * 4 + 1] = Y[i] * ky; m[i * 4 + 2] = Z[i] * kz; }
  m[12] = -v3.dot(o, X) * kx; m[13] = -v3.dot(o, Y) * ky; m[14] = -v3.dot(o, Z) * kz - (z1 + z0) / (z1 - z0); m[15] = 1; return m;
};

const fuite = (c, X, Y, Z, lx, ly, r) => { // la vue en perspective : l'échelle du cadre à la distance r de l'œil
  const kx = 2 / lx, ky = 2 / ly, a = (-2 * S.PRES * S.LOIN) / (S.LOIN - S.PRES), b = 1 - a / S.LOIN, m = new Float32Array(16), w = 1 - v3.dot(c, Z) / r;
  for (let i = 0; i < 3; i++) { m[i * 4] = X[i] * kx; m[i * 4 + 1] = Y[i] * ky; m[i * 4 + 2] = (Z[i] / r) * b; m[i * 4 + 3] = Z[i] / r; }
  m[12] = -v3.dot(c, X) * kx; m[13] = -v3.dot(c, Y) * ky; m[14] = w * b + a; m[15] = w; return m;
};

// ── le tri d'avance : la caméra ne bouge jamais et n'a pas de perspective, donc ce qu'elle voit du hall est connu une fois pour toutes
/** Garde les triangles tournés vers l'œil et dans le cadre, rangés par tranches du plus proche au plus loin : ce qui est caché
 *  derrière n'est plus calculé. `m` : -1 pour la vue renversée du reflet au sol. */
function trier(g, sc, m) {
  const { AXE, DROITE, HAUT } = vueDe(sc);
  const { pos, ind } = g, n = g.ni / 3, A = [AXE[0], AXE[1] * m, AXE[2]], D = DROITE, U = [HAUT[0], HAUT[1] * m, HAUT[2]], c = sc.cible, cd = v3.dot(c, D), cu = v3.dot(c, HAUT), lx = CADRE.L * sc.ech * 0.5 + 0.02, ly = CADRE.H * sc.ech * 0.5 + 0.02;
  const rec = sc.recul || 0, oe = rec ? oeilDe(sc) : null, zc = rec ? v3.dot(c, AXE) : 0; if (rec) oe[1] *= m;
  const N = 48, bac = new Uint8Array(n), nb = new Uint32Array(N + 1); let z0 = 9e9, z1 = -9e9; const zs = new Float32Array(n);
  for (let t = 0; t < n; t++) {
    const a = ind[t * 3] * 3, b = ind[t * 3 + 1] * 3, e = ind[t * 3 + 2] * 3, ax = pos[a], ay = pos[a + 1], az = pos[a + 2], bx = pos[b], by = pos[b + 1], bz = pos[b + 2], ex = pos[e], ey = pos[e + 1], ez = pos[e + 2]; bac[t] = 255;
    if (m < 0 && ay < 0.004 && by < 0.004 && ey < 0.004) continue;
    const ux = bx - ax, uy = by - ay, uz = bz - az, vx = ex - ax, vy = ey - ay, vz = ez - az, nx = uy * vz - uz * vy, ny = uz * vx - ux * vz, nz = ux * vy - uy * vx, f = rec ? (nx * (ax - oe[0]) + ny * (ay - oe[1]) + nz * (az - oe[2])) / rec : nx * A[0] + ny * A[1] + nz * A[2]; if (f > 1e-4 * Math.hypot(nx, ny, nz)) continue;
    let wa = 1, wb = 1, we = 1; if (rec) { wa += (ax * A[0] + ay * A[1] + az * A[2] - zc) / rec; wb += (bx * A[0] + by * A[1] + bz * A[2] - zc) / rec; we += (ex * A[0] + ey * A[1] + ez * A[2] - zc) / rec; if (Math.max(wa, wb, we) < 0.12) continue; if (Math.min(wa, wb, we) < 0.12) wa = wb = we = 1e6; }
    const x0 = (ax * D[0] + ay * D[1] + az * D[2] - cd) / wa, x1 = (bx * D[0] + by * D[1] + bz * D[2] - cd) / wb, x2 = (ex * D[0] + ey * D[1] + ez * D[2] - cd) / we; if (Math.min(x0, x1, x2) > lx || Math.max(x0, x1, x2) < -lx) continue;
    const y0 = (ax * U[0] + ay * U[1] + az * U[2] - cu) / wa, y1 = (bx * U[0] + by * U[1] + bz * U[2] - cu) / wb, y2 = (ex * U[0] + ey * U[1] + ez * U[2] - cu) / we; if (Math.min(y0, y1, y2) > ly || Math.max(y0, y1, y2) < -ly) continue;
    const z = ((ax + bx + ex) * A[0] + (ay + by + ey) * A[1] + (az + bz + ez) * A[2]) / 3; zs[t] = z; bac[t] = 0; if (z < z0) z0 = z; if (z > z1) z1 = z;
  }
  const k = (N - 1) / Math.max(1e-6, z1 - z0); for (let t = 0; t < n; t++) if (bac[t] !== 255) { bac[t] = (zs[t] - z0) * k; nb[bac[t] + 1]++; }
  for (let i = 0; i < N; i++) nb[i + 1] += nb[i]; const o = new Uint32Array(nb[N] * 3); for (let t = 0; t < n; t++) if (bac[t] !== 255) { const q = nb[bac[t]]++ * 3; o[q] = ind[t * 3]; o[q + 1] = ind[t * 3 + 1]; o[q + 2] = ind[t * 3 + 2]; }
  return o;
}
/** Les pièces mobiles : encombrement de chacune dans son repère, et suites de triangles qui lui appartiennent. */
function boites(g) {
  const b = new Float32Array(PIECES * 6), { pos, att, ind } = g; for (let k = 0; k < PIECES; k++) { b.fill(9e9, k * 6, k * 6 + 3); b.fill(-9e9, k * 6 + 3, k * 6 + 6); }
  let der = 0; for (let i = 0; i < g.nv; i++) { const o = att[i * 4] * 6; if (att[i * 4] > der) der = att[i * 4]; for (let c = 0; c < 3; c++) { const x = pos[i * 3 + c]; if (x < b[o + c]) b[o + c] = x; if (x > b[o + 3 + c]) b[o + 3 + c] = x; } }
  const suites = []; let k = -1; for (let i = 0; i < g.ni; i += 3) { const p = att[ind[i] * 4]; if (p !== k) { suites.push([p, i, 0]); k = p; } suites[suites.length - 1][2] += 3; }
  for (let i = 0; i <= der; i++) { const o = i * 6; for (let c = 0; c < 3; c++) { const a = b[o + c], z = b[o + 3 + c]; b[o + c] = (a + z) / 2; b[o + 3 + c] = Math.max(0, (z - a) / 2); } } // centre et demi-taille
  return { b, suites, n: der + 1 };
}
const liste = (n) => ({ de: new Int32Array(n), nb: new Int32Array(n), n: 0, fin: -1 });
const PAVE = 32; // côté, en points, des carreaux où l'occlusion de contact se recalcule

/** Le grain commun à toutes les matières : taches, grain fin, rayures, micro-relief. 512 × 512, sans raccord. */
function peindreGrain() {
  const N = 512, d = new Uint8ClampedArray(N * N * 4), al = (g) => () => ((g = (g * 16807) % 2147483647) / 2147483647), nappe = (graine, octaves) => {
    const s = new Float32Array(N * N), h = al(graine);
    octaves.forEach(([f, a]) => { const gx = new Float32Array(f * f), gy = new Float32Array(f * f); for (let i = 0; i < f * f; i++) { const t = h() * 6.2832; gx[i] = Math.cos(t); gy[i] = Math.sin(t); } const pas = f / N;
      for (let y = 0; y < N; y++) { const fy = y * pas, y0 = fy | 0, ty = fy - y0, v = ty * ty * ty * (ty * (ty * 6 - 15) + 10), l0 = y0 * f, l1 = ((y0 + 1) % f) * f;
        for (let x = 0; x < N; x++) { const fx = x * pas, x0 = fx | 0, tx = fx - x0, u = tx * tx * tx * (tx * (tx * 6 - 15) + 10), x1 = (x0 + 1) % f, a0 = l0 + x0, a1 = l0 + x1, b0 = l1 + x0, b1 = l1 + x1, p0 = gx[a0] * tx + gy[a0] * ty, p1 = gx[a1] * (tx - 1) + gy[a1] * ty, q0 = gx[b0] * tx + gy[b0] * (ty - 1), q1 = gx[b1] * (tx - 1) + gy[b1] * (ty - 1), p = p0 + (p1 - p0) * u, q = q0 + (q1 - q0) * u; s[y * N + x] += (p + (q - p) * v) * a; } } });
    let m = 0, e = 0; for (const x of s) m += x; m /= s.length; for (const x of s) e += (x - m) ** 2; e = Math.sqrt(e / s.length); for (let i = 0; i < s.length; i++) s[i] = Math.max(0, Math.min(1, 0.48 + ((s[i] - m) / e) * 0.15)); return s; };
  const R = nappe(11, [[4, 1], [8, 0.8], [16, 0.55], [32, 0.4], [64, 0.3], [128, 0.18]]), G = nappe(29, [[16, 1], [32, 0.8], [64, 0.7], [128, 0.6]]), A = nappe(53, [[64, 1], [128, 1], [256, 0.8]]);
  const cv = Object.assign(document.createElement('canvas'), { width: N, height: N }), c = cv.getContext('2d', { willReadFrequently: true }), r = al(77); c.fillStyle = '#000'; c.fillRect(0, 0, N, N); c.lineCap = 'round';
  for (let i = 0; i < 260; i++) { const x = r() * N, y = r() * N, a = r() < 0.7 ? (r() - 0.5) * 0.7 : r() * 6.28, l = 10 + r() * r() * 170; c.strokeStyle = `rgba(255,255,255,${0.12 + 0.6 * r() * r()})`; c.lineWidth = 0.6 + r() * 1.1; for (const dx of [-N, 0, N]) for (const dy of [-N, 0, N]) { c.beginPath(); c.moveTo(x + dx, y + dy); c.lineTo(x + dx + Math.cos(a) * l, y + dy + Math.sin(a) * l); c.stroke(); } }
  const B = c.getImageData(0, 0, N, N).data;
  for (let i = 0; i < N * N; i++) { d[i * 4] = R[i] * 255; d[i * 4 + 1] = G[i] * 255; d[i * 4 + 2] = B[i * 4]; d[i * 4 + 3] = A[i] * 255; }
  return new Uint8Array(d.buffer);
}
let GRAIN = null;
/** Peint le grain d'avance, pendant que la carte graphique compile. */
export const grainer = () => { GRAIN ||= peindreGrain(); };

export class Rendu {
  /** Rend null si la machine ne peut pas : pas de WebGL2, pas de cible en virgule flottante. */
  static creer(canvas) {
    const gl = canvas.getContext('webgl2', { antialias: false, alpha: false, depth: false, stencil: false, powerPreference: 'high-performance' });
    if (!gl || !(gl.getExtension('EXT_color_buffer_float') || gl.getExtension('EXT_color_buffer_half_float'))) return null;
    return new Rendu(canvas, gl);
  }
  constructor(canvas, gl) {
    this.canvas = canvas; this.gl = gl; this.P = {}; this.rt = null; this.L = 0; this.H = 0; this.ansi = gl.getExtension('EXT_texture_filter_anisotropic'); this.par = gl.getExtension('KHR_parallel_shader_compile');
    this.vide = gl.createVertexArray(); this.multi = gl.getExtension('WEBGL_multi_draw');
    this.programmes(0, 1);
  }
  /** Les programmes communs, en vue droite ou en perspective. */
  programmes(recul, tous, dedans = false) {
    this.rec = recul; this.dedans = dedans; const p = (nom, vs, fs) => { const a = [vs, fs].map((x) => (recul ? S.enPerspective(x, recul, PROF, dedans) : x)); if (!tous && a[0] === vs && !/uZ|uV/.test(fs) && !/vZ=/.test(vs)) return; if (this.P[nom]) this.gl.deleteProgram(this.P[nom].pr); this.programme(nom, ...a); };
    p('ombre', S.V_OMBRE, S.F_VIDE); p('pre', S.V_PRE, S.F_PRE); p('ao', S.V_PLEIN, S.F_AO); p('aoflou', S.V_PLEIN, S.F_AOFLOU); p('decode', S.V_PLEIN, S.F_DECODE); p('air', S.V_PLEIN, S.F_AIR(NL)); p('copie', S.V_PLEIN, S.F_COPIE);
    p('etincelle', S.V_ETINCELLE, S.F_ETINCELLE); p('fumee', S.V_FUMEE, S.F_FUMEE); p('lueur', S.V_LUEUR, S.F_LUEUR); p('baisse', S.V_PLEIN, S.F_BAISSE); p('monte', S.V_PLEIN, S.F_MONTE); p('final', S.V_PLEIN, S.F_FINAL);
  }
  /** Le programme de la scène : le commun, que huit ateliers partagent (le navigateur le garde), ou un propre à ses matières ; il se compile
   *  pendant que le reste se prépare. */
  preparer(sc) {
    const mo = new Set(), vus = new Set(); for (const g of [sc.fixe, sc.mobile]) for (let i = 1; i < g.nv * 4; i += 4) vus.add(g.att[i]); for (const m of vus) mo.add(Math.round((sc.matieres || MATIERES).P[m * 4 + 2]));
    if ([...mo].every((m) => COMMUN.includes(m))) for (const m of COMMUN) mo.add(m);
    const cle = [...mo].sort((a, b) => a - b).join(); if (sc.decor && !this.P.decor) this.programme('decor', S.V_PLEIN, S.F_DECOR); const rec = sc.recul || 0; if (rec !== this.rec || !!sc.dedans !== this.dedans) { this.programmes(rec, 0, !!sc.dedans); this.motifs = null; } if (cle === this.motifs) return; this.motifs = cle; if (this.P.scene) this.gl.deleteProgram(this.P.scene.pr); { const f = S.F_SCENE(NL, mo); this.programme('scene', S.V_SCENE, rec ? S.enPerspective(f, rec, PROF, !!sc.dedans) : f); }
  }
  programme(nom, vs, fs) {
    const gl = this.gl, pr = gl.createProgram(), sh = [[gl.VERTEX_SHADER, vs], [gl.FRAGMENT_SHADER, fs]].map(([t, s]) => { const o = gl.createShader(t); gl.shaderSource(o, s); gl.compileShader(o); gl.attachShader(pr, o); return o; });
    gl.linkProgram(pr); this.P[nom] = { pr, sh, u: null };
  }
  /** Les programmes se compilent en arrière-plan : vrai quand ils sont tous prêts, erreur si l'un d'eux échoue. */
  pret() {
    const gl = this.gl; if (gl.isContextLost()) return false;
    if (this.par) for (const k in this.P) if (!gl.getProgramParameter(this.P[k].pr, this.par.COMPLETION_STATUS_KHR)) return false;
    for (const k in this.P) { const q = this.P[k]; if (q.u) continue;
      if (!gl.getProgramParameter(q.pr, gl.LINK_STATUS)) throw new Error('programme ' + k + ' : ' + (q.sh.map((s) => gl.getShaderInfoLog(s)).join(' ') || gl.getProgramInfoLog(q.pr)));
      q.u = {}; const n = gl.getProgramParameter(q.pr, gl.ACTIVE_UNIFORMS); for (let i = 0; i < n; i++) { const a = gl.getActiveUniform(q.pr, i).name.replace('[0]', ''); q.u[a] = gl.getUniformLocation(q.pr, a); } }
    return true;
  }
  texture(l, h, fi, donnees, { lin = true, mip = false, rep = false, niv = 0 } = {}) {
    const gl = this.gl, t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t);
    const [fmt, type] = { [gl.RGBA8]: [gl.RGBA, gl.UNSIGNED_BYTE], [gl.R8]: [gl.RED, gl.UNSIGNED_BYTE], [gl.RGBA16F]: [gl.RGBA, gl.HALF_FLOAT], [gl.RGBA32F]: [gl.RGBA, gl.FLOAT], [gl.DEPTH_COMPONENT24]: [gl.DEPTH_COMPONENT, gl.UNSIGNED_INT] }[fi];
    if (donnees && donnees.width) gl.texImage2D(gl.TEXTURE_2D, 0, fi, fmt, type, donnees); else gl.texImage2D(gl.TEXTURE_2D, 0, fi, l, h, 0, fmt, type, donnees || null);
    if (mip && donnees) gl.generateMipmap(gl.TEXTURE_2D);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, mip ? gl.LINEAR_MIPMAP_LINEAR : lin ? gl.LINEAR : gl.NEAREST); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, lin ? gl.LINEAR : gl.NEAREST);
    const w = rep ? gl.REPEAT : gl.CLAMP_TO_EDGE; gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, w); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, w); return t;
  }
  cible(l, h, fi, prof, o) {
    const gl = this.gl, t = fi ? this.texture(l, h, fi, null, o) : null, f = gl.createFramebuffer(); gl.bindFramebuffer(gl.FRAMEBUFFER, f);
    if (t) gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, t, 0); if (prof) gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, prof, 0);
    if (!t) { gl.drawBuffers([gl.NONE]); gl.readBuffer(gl.NONE); } return { t, f, l, h, z: prof };
  }

  /** Prend une scène ; celle d'avant est rendue (la Fonderie change de moule et de métal). */
  charger(sc) {
    const gl = this.gl; this.oublier(); for (const [q, x] of this.pris || []) gl['delete' + q](x); this.pris = []; const pris = (q, x) => (this.pris.push([q, x]), x); this.sc = sc; this.oeil = vueDe(sc);
    if (sc.decor) { this.tDe = pris('Texture', this.texture(0, 0, gl.RGBA8, sc.decor, { mip: true })); }
    // un maillage : ses sommets une seule fois sur la carte, et une ou plusieurs listes de triangles
    const bufs = (g, ...listes) => { const b = (cible, d) => { const x = pris('Buffer', gl.createBuffer()); gl.bindBuffer(cible, x); gl.bufferData(cible, d, gl.STATIC_DRAW); return x; }; gl.bindVertexArray(null); const B = [g.pos, g.nor, g.att].map((d) => b(gl.ARRAY_BUFFER, d));
      return listes.map((ind) => { const vao = pris('VertexArray', gl.createVertexArray()); gl.bindVertexArray(vao); B.forEach((x, i) => { gl.bindBuffer(gl.ARRAY_BUFFER, x); gl.enableVertexAttribArray(i); if (i === 0) gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 0, 0); else if (i === 1) gl.vertexAttribPointer(1, 4, gl.BYTE, true, 0, 0); else gl.vertexAttribIPointer(2, 4, gl.UNSIGNED_SHORT, 0, 0); }); b(gl.ELEMENT_ARRAY_BUFFER, ind); gl.bindVertexArray(null); return { vao, n: ind.length }; }); };
    [this.fixe, this.fixeVue, this.fixeMir] = bufs(sc.fixe, sc.fixe.ind, trier(sc.fixe, sc, 1), trier(sc.fixe, sc, -1)); [this.mobile] = bufs(sc.mobile, sc.mobile.ind);
    this.bo = boites(sc.mobile); this.vus = { vue: liste(this.bo.suites.length), mir: liste(this.bo.suites.length), omb: liste(this.bo.suites.length) };
    for (const g of [sc.fixe, sc.mobile]) g.pos = g.nor = g.att = g.ind = null; // tout est sur la carte graphique : la mémoire est rendue
    this.pieces = new Float32Array(16 * PIECES); this.tPc = pris('Texture', this.texture(4, PIECES, gl.RGBA32F, this.pieces, { lin: false }));
    GRAIN = GRAIN || peindreGrain(); this.tG = pris('Texture', this.texture(512, 512, gl.RGBA8, GRAIN, { mip: true, rep: true }));
    this.tSC = pris('Texture', this.texture(0, 0, gl.RGBA8, sc.sol.couleur, { mip: true })); this.aniso(); this.tSP = pris('Texture', this.texture(0, 0, gl.RGBA8, sc.sol.props, { mip: true })); this.aniso();
    const inst = (d, k) => { const vao = pris('VertexArray', gl.createVertexArray()), b = pris('Buffer', gl.createBuffer()); gl.bindVertexArray(vao); gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.bufferData(gl.ARRAY_BUFFER, d, d.dyn ? gl.DYNAMIC_DRAW : gl.STATIC_DRAW);
      for (let i = 0; i < k; i++) { gl.enableVertexAttribArray(i); gl.vertexAttribPointer(i, 4, gl.FLOAT, false, k * 16, i * 16); gl.vertexAttribDivisor(i, 1); } gl.bindVertexArray(null); return { vao, b, n: d.length / (4 * k) }; };
    this.iE = inst(sc.etincelles, 3); this.iF = inst(sc.fumees, 4); this.lu = new Float32Array(12 * 64); this.iL = inst(this.lu, 3);
    // la lampe principale : cadre d'ombre serré sur la scène
    const K = sc.cle.dir = v3.nrm(sc.cle.dir), X = v3.nrm(v3.cross([0, 0, -1], K)), Y = v3.cross(K, X), b = sc.boite; let mn = [9e9, 9e9, 9e9], mx = [-9e9, -9e9, -9e9];
    for (const x of [b[0], b[1]]) for (const y of [0, b[2]]) for (const z of [b[3], b[4]]) [X, Y, K].forEach((a, i) => { const q = v3.dot([x, y, z], a); mn[i] = Math.min(mn[i], q); mx[i] = Math.max(mx[i], q); });
    const o = [0, 1, 2].map((i) => X[i] * (mn[0] + mx[0]) / 2 + Y[i] * (mn[1] + mx[1]) / 2 + K[i] * mx[2]), lx = mx[0] - mn[0], ly = mx[1] - mn[1];
    this.rapOmbre = ly / lx; this.lxOmbre = lx; this.axOmb = [X, Y, o, lx, ly]; this.VL = ortho(o, X, Y, v3.mul(K, -1), lx, ly, -0.1, mx[2] - mn[2] + 0.1);
    this.niv = null;
  }
  aniso() { if (this.ansi) this.gl.texParameterf(this.gl.TEXTURE_2D, this.ansi.TEXTURE_MAX_ANISOTROPY_EXT, 4); }

  /** Taille affichée (points de l'écran) et niveau de qualité : refait les cibles si besoin. */
  regler(l, niv) { const { AXE, DROITE, HAUT } = this.oeil;
    const Q = NIVEAUX[niv], gl = this.gl, L = Math.max(320, Math.min(2300, Math.round(l * Q.ech))), H = Math.round((L * CADRE.H) / CADRE.L);
    if (this.niv === niv && this.L === L) return; this.oublier(); this.niv = niv; this.Q = Q; this.L = L; this.H = H; this.canvas.width = L; this.canvas.height = H;
    const R = (this.rt = {}), ol = Q.omb, oh = Math.round(ol * this.rapOmbre), z = () => this.texture(L, H, gl.DEPTH_COMPONENT24, null, { lin: false }), zo = () => { const t = this.texture(ol, oh, gl.DEPTH_COMPONENT24, null, { lin: true }); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_COMPARE_MODE, gl.COMPARE_REF_TO_TEXTURE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_COMPARE_FUNC, gl.LEQUAL); return t; };
    R.omb0 = this.cible(ol, oh, 0, zo()); R.omb = this.cible(ol, oh, 0, zo());
    R.pre0 = this.cible(L, H, gl.RGBA8, z(), { lin: false }); R.pre = this.cible(L, H, gl.RGBA8, z(), { lin: false });
    R.ao = this.cible(L, H, gl.R8, null); R.ao2 = this.cible(L, H, gl.R8, null);
    if (Q.mir) { const ml = Math.round(L * Q.mir), mh = Math.round(H * Q.mir); R.mir = this.cible(ml, mh, gl.RGBA16F, this.texture(ml, mh, gl.DEPTH_COMPONENT24, null, { lin: false }), { mip: true }); }
    const rb = (f) => { const r = gl.createRenderbuffer(); gl.bindRenderbuffer(gl.RENDERBUFFER, r); gl.renderbufferStorageMultisample(gl.RENDERBUFFER, Math.min(Q.ms, gl.getInternalformatParameter(gl.RENDERBUFFER, gl.RGBA16F, gl.SAMPLES)[0] || 0), f, L, H); return r; };
    const f = gl.createFramebuffer(), rc = rb(gl.RGBA16F), rz = rb(gl.DEPTH_COMPONENT24); gl.bindFramebuffer(gl.FRAMEBUFFER, f); gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.RENDERBUFFER, rc); gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, rz); R.ms = { f, l: L, h: H, rb: [rc, rz] };
    R.air = this.cible(L >> 1, H >> 1, gl.RGBA16F, null); R.res = this.cible(L, H, gl.RGBA16F, null, { lin: false }); R.hdr = this.cible(L, H, gl.RGBA16F, null);
    R.halo = []; let w = L, h = H; for (let i = 0; i < 6 && h > 8; i++) { w >>= 1; h >>= 1; R.halo.push(this.cible(w, h, gl.RGBA16F, null)); }
    const s = this.sc; this.pxU = L / (CADRE.L * s.ech); this.VP = s.recul ? fuite(s.cible, DROITE, HAUT, AXE, CADRE.L * s.ech, CADRE.H * s.ech, s.recul) : ortho(s.cible, DROITE, HAUT, AXE, CADRE.L * s.ech, CADRE.H * s.ech, -PROF / 2, PROF / 2);
    // l'ombre et le relief du hall ne changent pas : dessinés une fois, recopiés à chaque image
    this.poser(null); this.passeOmbre(R.omb0, this.fixe, true); this.passePre(R.pre0, this.fixe, true); gl.disable(gl.DEPTH_TEST); gl.disable(gl.CULL_FACE);
    if (Q.ao) { R.aof = this.cible(L, H, gl.R8, null); R.aof2 = this.cible(L, H, gl.R8, null); this.contact(R.pre0, R.aof, R.aof2, null); }
    this.tL = Math.ceil(L / PAVE); this.tH = Math.ceil(H / PAVE); this.pav = new Uint8Array(this.tL * this.tH); this.sale = { omb: null, pre: null };
  }
  oublier() {
    const gl = this.gl, R = this.rt; if (!R) return; const jeter = (c) => { if (c.t) gl.deleteTexture(c.t); if (c.z) gl.deleteTexture(c.z); gl.deleteFramebuffer(c.f); (c.rb || []).forEach((r) => gl.deleteRenderbuffer(r)); };
    for (const k in R) Array.isArray(R[k]) ? R[k].forEach(jeter) : jeter(R[k]); this.rt = null; this.niv = null;
  }
  prg(n) { const q = this.P[n]; this.gl.useProgram(q.pr); return q.u; }
  tex(u, i, t) { const gl = this.gl; gl.activeTexture(gl.TEXTURE0 + i); gl.bindTexture(gl.TEXTURE_2D, t); gl.uniform1i(u, i); }
  vers(c) { const gl = this.gl; gl.bindFramebuffer(gl.FRAMEBUFFER, c ? c.f : null); gl.viewport(0, 0, c ? c.l : this.L, c ? c.h : this.H); }
  /** Occlusion de contact puis lissage, dans les zones données (toute l'image sans zones). */
  contact(pre, a, b, zones) { const { AXE, DROITE, HAUT } = this.oeil;
    const gl = this.gl, sc = this.sc, Q = this.Q, tout = () => { if (!zones) return this.plein(); gl.enable(gl.SCISSOR_TEST); for (const z of zones) { gl.scissor(...z); this.plein(); } gl.disable(gl.SCISSOR_TEST); };
    let u = this.prg('ao'); this.vers(a); this.tex(u.uZ, 0, pre.z); this.tex(u.uN, 1, pre.t); gl.uniform2f(u.uRes, this.L, this.H); gl.uniform3fv(u.uR, DROITE); gl.uniform3fv(u.uU, HAUT); gl.uniform3fv(u.uD, AXE); gl.uniform4f(u.uEch, CADRE.L * sc.ech, CADRE.H * sc.ech, PROF, sc.rayonAO || 0.2); gl.uniform1i(u.uPas, Q.ao); tout();
    u = this.prg('aoflou'); this.vers(b); this.tex(u.uT, 0, a.t); this.tex(u.uZ, 1, pre.z); gl.uniform2f(u.uPx, 1 / this.L, 1 / this.H); gl.uniform1f(u.uProf, PROF); tout();
  }
  /** Où sont les pièces mobiles : celles à dessiner dans la vue, le reflet et l'ombre, la place qu'elles y prennent, et les carreaux
   *  d'image qu'elles touchent. */
  reperer() { const { AXE, DROITE, HAUT } = this.oeil;
    const { b, suites, n } = this.bo, p = this.pieces, s = this.sc, V = this.vus, pw = CADRE.L * s.ech * 0.5, ph = CADRE.H * s.ech * 0.5, cx = v3.dot(s.cible, DROITE), cy = v3.dot(s.cible, HAUT), [X, Y, o, lx, ly] = this.axOmb, ox = v3.dot(o, X), oy = v3.dot(o, Y), k = this.pxU, marge = (s.rayonAO || 0.2) + 4 / k;
    const etat = (this.etat ??= new Uint8Array(PIECES)), pav = this.pav, tL = this.tL, tH = this.tH, zv = [9e9, 9e9, -9e9, -9e9], zo = [9e9, 9e9, -9e9, -9e9]; pav.fill(0); const G = (z, a, c, d, e) => { if (a < z[0]) z[0] = a; if (c < z[1]) z[1] = c; if (d > z[2]) z[2] = d; if (e > z[3]) z[3] = e; };
    for (let i = 0; i < n; i++) { const q = i * 16, w = i * 6, hx = b[w + 3], hy = b[w + 4], hz = b[w + 5]; etat[i] = 0; if (hx < 0 || !(p[q] || p[q + 1] || p[q + 2])) continue;
      const c = [0, 1, 2].map((l) => p[q + l] * b[w] + p[q + 4 + l] * b[w + 1] + p[q + 8 + l] * b[w + 2] + p[q + 12 + l]), su = (d, m) => { const D = d[1] * m; return Math.abs(p[q] * d[0] + p[q + 1] * D + p[q + 2] * d[2]) * hx + Math.abs(p[q + 4] * d[0] + p[q + 5] * D + p[q + 6] * d[2]) * hy + Math.abs(p[q + 8] * d[0] + p[q + 9] * D + p[q + 10] * d[2]) * hz + 0.004; };
      let x = v3.dot(c, DROITE) - cx, ex = su(DROITE, 1), y = v3.dot(c, HAUT) - cy, ey = su(HAUT, 1), ym = c[0] * HAUT[0] - c[1] * HAUT[1] + c[2] * HAUT[2] - cy, em = su(HAUT, -1), dansX = x - ex < pw && x + ex > -pw;
      if (s.recul) { const loin = (d, e, m) => { const z = c[0] * AXE[0] + c[1] * m * AXE[1] + c[2] * AXE[2] - v3.dot(s.cible, AXE), h = su(AXE, m), a = Math.max(0.12, 1 + (z - h) / s.recul), b = Math.max(0.13, 1 + (z + h) / s.recul), u = Math.min((d - e) / a, (d - e) / b), v = Math.max((d + e) / a, (d + e) / b); return [(u + v) / 2, (v - u) / 2]; };
        const xo = x, eo = ex; [x, ex] = loin(xo, eo, 1); [y, ey] = loin(y, ey, 1); [ym, em] = loin(ym, em, -1); dansX = x - ex < pw && x + ex > -pw; }
      if (dansX && y - ey < ph && y + ey > -ph) { etat[i] |= 1; G(zv, x - ex, y - ey, x + ex, y + ey); const a = Math.max(0, Math.floor(((x - ex - marge + pw) * k) / PAVE)), z = Math.min(tL - 1, Math.floor(((x + ex + marge + pw) * k) / PAVE)), a2 = Math.max(0, Math.floor(((y - ey - marge + ph) * k) / PAVE)), z2 = Math.min(tH - 1, Math.floor(((y + ey + marge + ph) * k) / PAVE)); for (let j = a2; j <= z2; j++) pav.fill(1, j * tL + a, j * tL + z + 1); }
      if (dansX && ym - em < ph && ym + em > -ph) etat[i] |= 2;
      const u = v3.dot(c, X) - ox, eu = su(X, 1), v = v3.dot(c, Y) - oy, ev = su(Y, 1); if (u - eu < lx / 2 && u + eu > -lx / 2 && v - ev < ly / 2 && v + ev > -ly / 2) { etat[i] |= 4; G(zo, u - eu, v - ev, u + eu, v + ev); } }
    [V.vue, V.mir, V.omb].forEach((l, j) => { l.n = 0; l.fin = -1; const bit = 1 << j; for (const [pc, de, nb] of suites) { if (!(etat[pc] & bit)) continue; if (l.n && de - l.fin < 900) l.nb[l.n - 1] += de + nb - l.fin; else { l.de[l.n] = de * 4; l.nb[l.n++] = nb; } l.fin = de + nb; } });
    const zones = []; for (let j = 0; j < tH; j++) for (let i = 0; i < tL; i++) { if (!pav[j * tL + i]) continue; const a = i; while (i < tL && pav[j * tL + i]) i++; const h = zones.findLast((z) => z[0] === a * PAVE && z[2] === (i - a) * PAVE && z[1] + z[3] === j * PAVE); if (h) h[3] += PAVE; else zones.push([a * PAVE, j * PAVE, (i - a) * PAVE, PAVE]); }
    const cadre = (z, w, h, l, m) => (z[2] < z[0] ? [0, 0, 0, 0] : [Math.max(0, Math.floor((z[0] / w + 0.5) * l) - 3), Math.max(0, Math.floor((z[1] / h + 0.5) * m) - 3), Math.min(l, Math.ceil((z[2] / w + 0.5) * l) + 3), Math.min(m, Math.ceil((z[3] / h + 0.5) * m) + 3)]);
    return { zones, pre: cadre(zv, 2 * pw, 2 * ph, this.L, this.H), omb: cadre(zo, lx, ly, this.rt.omb.l, this.rt.omb.h) };
  }
  /** Remet le hall sans les pièces, là où elles étaient à l'image d'avant et là où elles vont être. */
  remettre(nom, a, b, z, quoi) { const gl = this.gl, v = this.sale[nom]; this.sale[nom] = z; const r = !v ? [0, 0, a.l, a.h] : v[2] <= v[0] ? z : z[2] <= z[0] ? v : [Math.min(v[0], z[0]), Math.min(v[1], z[1]), Math.max(v[2], z[2]), Math.max(v[3], z[3])]; if (r[2] <= r[0] || r[3] <= r[1]) return; gl.bindFramebuffer(gl.READ_FRAMEBUFFER, a.f); gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, b.f); gl.blitFramebuffer(...r, ...r, quoi, gl.NEAREST); }
  /** Les seules pièces mobiles utiles à cette passe. */
  pieceVues(l) { const gl = this.gl; if (!l.n) return; gl.bindVertexArray(this.mobile.vao); if (this.multi) this.multi.multiDrawElementsWEBGL(gl.TRIANGLES, l.nb, 0, gl.UNSIGNED_INT, l.de, 0, l.n); else for (let i = 0; i < l.n; i++) gl.drawElements(gl.TRIANGLES, l.nb[i], gl.UNSIGNED_INT, l.de[i]); }
  maille(g) { if (g.de) return this.pieceVues(g); const gl = this.gl; gl.bindVertexArray(g.vao); gl.drawElements(gl.TRIANGLES, g.n, gl.UNSIGNED_INT, 0); }
  plein() { const gl = this.gl; gl.bindVertexArray(this.vide); gl.drawArrays(gl.TRIANGLES, 0, 3); }
  poser(E) {
    const gl = this.gl, p = this.pieces; if (E) p.set(E.pieces); else { p.fill(0); p[0] = p[5] = p[10] = 1; }
    gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, this.tPc); gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, 4, PIECES, gl.RGBA, gl.FLOAT, p);
  }
  passeOmbre(c, g, vider) { const gl = this.gl, u = this.prg('ombre'); this.vers(c); if (vider) gl.clear(gl.DEPTH_BUFFER_BIT); gl.enable(gl.DEPTH_TEST); gl.enable(gl.CULL_FACE); gl.cullFace(gl.BACK); gl.enable(gl.POLYGON_OFFSET_FILL); gl.polygonOffset(1.4, 2); this.tex(u.uPc, 0, this.tPc); gl.uniformMatrix4fv(u.uVP, false, this.VL); this.maille(g); gl.disable(gl.POLYGON_OFFSET_FILL); }
  passePre(c, g, vider) { const gl = this.gl, u = this.prg('pre'); this.vers(c); if (vider) { gl.clearColor(0.5, 0.5, 1, 1); gl.clear(gl.DEPTH_BUFFER_BIT | gl.COLOR_BUFFER_BIT); } gl.enable(gl.DEPTH_TEST); gl.enable(gl.CULL_FACE); this.tex(u.uPc, 0, this.tPc); gl.uniformMatrix4fv(u.uVP, false, this.VP); this.maille(g); }
  copier(a, b, quoi) { const gl = this.gl; gl.bindFramebuffer(gl.READ_FRAMEBUFFER, a.f); gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, b.f); gl.blitFramebuffer(0, 0, a.l, a.h, 0, 0, b.l, b.h, quoi, gl.NEAREST); }

  /** E : l'état des pièces, lampes, lueurs ; s : instant du cycle en secondes ; tps : horloge (voyants, air chaud, grain). */
  dessiner(E, s, tps) { const { AXE, DROITE, HAUT } = this.oeil;
    const gl = this.gl, R = this.rt, Q = this.Q, sc = this.sc; this.poser(E); gl.disable(gl.BLEND); gl.depthMask(true); gl.depthFunc(gl.LEQUAL); gl.colorMask(true, true, true, true); gl.frontFace(gl.CCW);
    const vu = this.reperer(), V = this.vus;
    this.remettre('omb', R.omb0, R.omb, vu.omb, gl.DEPTH_BUFFER_BIT); this.passeOmbre(R.omb, V.omb, false);
    this.remettre('pre', R.pre0, R.pre, vu.pre, gl.DEPTH_BUFFER_BIT | gl.COLOR_BUFFER_BIT); this.passePre(R.pre, V.vue, false);
    gl.disable(gl.DEPTH_TEST); gl.disable(gl.CULL_FACE);
    if (Q.ao) { this.copier(R.aof, R.ao, gl.COLOR_BUFFER_BIT); this.copier(R.aof2, R.ao2, gl.COLOR_BUFFER_BIT); this.contact(R.pre, R.ao, R.ao2, vu.zones); // loin des pièces mobiles, celle du hall seul reste juste
    } else { this.vers(R.ao2); gl.clearColor(1, 1, 1, 1); gl.clear(gl.COLOR_BUFFER_BIT); }
    // la scène, une fois à l'envers pour le sol, une fois à l'endroit
    const u = this.prg('scene'), lp = new Float32Array(NL * 4), lc = new Float32Array(NL * 4), lampes = E.lampes.filter((l) => l[7] > 0).slice(0, NL); lampes.forEach((l, i) => { lp.set(l.slice(0, 4), i * 4); for (let k = 0; k < 3; k++) lc[i * 4 + k] = l[4 + k] * l[7]; });
    this.tex(u.uPc, 0, this.tPc); this.tex(u.uO, 1, R.omb.z); this.tex(u.uG, 2, this.tG); this.tex(u.uAO, 3, R.ao2.t); this.tex(u.uSC, 4, this.tSC); this.tex(u.uSP, 5, this.tSP);
    gl.uniformMatrix4fv(u.uVP, false, this.VP); gl.uniformMatrix4fv(u.uVL, false, this.VL); { const m = sc.matieres || MATIERES; gl.uniform4fv(u.uMB, m.B); gl.uniform4fv(u.uMP, m.P); } gl.uniform3fv(u.uK, sc.cle.dir); gl.uniform3fv(u.uKC, sc.cle.col); gl.uniform3fv(u.uTeinte, sc.teinte); gl.uniform1f(u.uVoile, sc.voile ?? 1);
    gl.uniform4fv(u.uLP, lp); gl.uniform4fv(u.uLC, lc); gl.uniform1i(u.uNL, lampes.length); gl.uniform4fv(u.uFl, sc.flaques); gl.uniform1f(u.uS, tps); gl.uniform1f(u.uLod, -Math.log2(this.pxU) + 0.2); gl.uniform1f(u.uExt, 1.4 / this.pxU); gl.uniform1f(u.uNeonY, sc.neon[0]); gl.uniform1f(u.uNeonZ, sc.neon[1]); gl.uniform1f(u.uNeonF, sc.neon[2] ?? 1.1); gl.uniform3fv(u.uFroid, sc.froid || [0.30, 0.31, 0.33]); gl.uniform4fv(u.uSol, sc.sol.rect); gl.uniform1i(u.uTaps, Q.taps); { const b = E.balai; gl.uniform4fv(u.uBal, !b ? [1, 0, 0, 0] : b.length > 2 ? b.slice(0, 4) : [1, 0, b[0], b[1]]); gl.uniform4fv(u.uBz, b && b.length > 2 ? b.slice(4, 8) : [0.95, 2, 0, 0.62]); } // plan de la lame : direction, distance, force ; puis hauteurs et largeur lues
    const pen = (sc.penombre || 0.05) / this.lxOmbre; gl.uniform2f(u.uOpx, pen, pen / this.rapOmbre);
    gl.enable(gl.DEPTH_TEST); gl.enable(gl.CULL_FACE);
    if (R.mir) {
      this.vers(R.mir); this.tex(u.uRf, 6, this.tG); gl.clearColor(0.006, 0.008, 0.012, 1); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT); gl.frontFace(gl.CW); gl.uniform1f(u.uMir, 1); gl.uniform1f(u.uMirH, sc.hautReflet ?? 3.2); gl.uniform1i(u.uRefl, 0); gl.uniform1i(u.uTaps, 1); gl.uniform2f(u.uRes, R.mir.l, R.mir.h); gl.uniform3f(u.uV, -AXE[0], AXE[1], -AXE[2]); if (sc.recul) { const o = oeilDe(sc); gl.uniform3f(u.uOeil, o[0], -o[1], o[2]); }
      this.maille(V.mir); this.maille(this.fixeMir); gl.frontFace(gl.CCW); gl.uniform1i(u.uTaps, Q.taps); gl.activeTexture(gl.TEXTURE6); gl.bindTexture(gl.TEXTURE_2D, R.mir.t); gl.generateMipmap(gl.TEXTURE_2D);
    }
    this.vers(R.ms); gl.clearColor(0, 0, 0, 1); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT); gl.uniform1f(u.uMir, 0); gl.uniform1i(u.uRefl, R.mir ? 1 : 0); if (!R.mir) this.tex(u.uRf, 6, this.tG); gl.uniform2f(u.uRes, this.L, this.H); gl.uniform3f(u.uV, -AXE[0], -AXE[1], -AXE[2]); if (sc.recul) gl.uniform3fv(u.uOeil, oeilDe(sc));
    if (this.tDe && sc.decor) { gl.disable(gl.DEPTH_TEST); gl.disable(gl.CULL_FACE); const d = this.prg('decor'); this.tex(d.uT, 0, this.tDe); this.tex(d.uG, 1, this.tG); gl.uniform1f(d.uTps, tps % 3600); gl.uniform1f(d.uExpo, sc.expo || 1); this.plein(); gl.enable(gl.DEPTH_TEST); gl.enable(gl.CULL_FACE); this.prg('scene'); this.tex(u.uPc, 0, this.tPc); this.tex(u.uO, 1, R.omb.z); }
    this.maille(V.vue); this.maille(this.fixeVue); this.copier(R.ms, R.res, gl.COLOR_BUFFER_BIT); gl.invalidateFramebuffer(gl.READ_FRAMEBUFFER, [gl.COLOR_ATTACHMENT0, gl.DEPTH_ATTACHMENT]);
    gl.disable(gl.DEPTH_TEST); gl.disable(gl.CULL_FACE); let w = this.prg('decode'); this.vers(R.hdr); this.tex(w.uT, 0, R.res.t); this.plein();
    // l'air : faisceaux et lueurs, ajoutés avant les étincelles
    w = this.prg('air'); this.vers(R.air); this.tex(w.uZ, 0, R.pre.z); this.tex(w.uG, 1, this.tG); gl.uniform3fv(w.uCi, sc.cible); gl.uniform3fv(w.uR, DROITE); gl.uniform3fv(w.uU, HAUT); gl.uniform3fv(w.uD, AXE); gl.uniform3f(w.uV, -AXE[0], -AXE[1], -AXE[2]); if (sc.recul) gl.uniform3fv(w.uOeil, oeilDe(sc)); gl.uniform3fv(w.uK, sc.cle.dir); gl.uniform3f(w.uEch, CADRE.L * sc.ech, CADRE.H * sc.ech, PROF);
    gl.uniform4fv(w.uLP, lp); gl.uniform4fv(w.uLC, lc.map((x, i) => x * (lampes[i >> 2]?.[8] ?? 1))); gl.uniform1i(w.uNL, lampes.length); gl.uniform4fv(w.uFl, sc.flaques); gl.uniform1i(w.uAir, Q.air); gl.uniform2f(w.uBrume, sc.brume?.[0] ?? 0.030, sc.brume?.[1] ?? 0.008); this.plein();
    w = this.prg('copie'); this.vers(R.hdr); this.tex(w.uT, 0, R.air.t); gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE); this.plein(); gl.disable(gl.BLEND);
    this.effets(E, s, tps);
    // halo
    let src = R.hdr; w = this.prg('baisse'); R.halo.forEach((c, i) => { this.vers(c); this.tex(w.uT, 0, src.t); gl.uniform2f(w.uPx, 1 / src.l, 1 / src.h); gl.uniform1f(w.uSeuil, i ? 0 : 0.8); this.plein(); src = c; });
    w = this.prg('monte'); gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE); for (let i = R.halo.length - 1; i > 0; i--) { const a = R.halo[i]; this.vers(R.halo[i - 1]); this.tex(w.uT, 0, a.t); gl.uniform2f(w.uPx, 1 / a.l, 1 / a.h); gl.uniform1f(w.uF, 0.62); this.plein(); } gl.disable(gl.BLEND);
    w = this.prg('final'); this.vers(null); this.tex(w.uT, 0, R.hdr.t); this.tex(w.uH, 1, R.halo[0].t); this.tex(w.uG, 2, this.tG); gl.uniform2f(w.uRes, this.L, this.H); gl.uniform1f(w.uTps, tps % 1000); gl.uniform1f(w.uExpo, sc.expo || 1);
    const ch = new Float32Array(16); E.chaleurs.slice(0, 4).forEach((c, i) => { const [x, y] = this.ecran(c); ch.set([x, y, c[3] / (CADRE.H * sc.ech), c[4]], i * 4); }); gl.uniform4fv(w.uCh, ch); this.plein();
  }
  /** Place d'un point de la scène dans l'image, de 0 à 1, l'origine en bas à gauche. */
  ecran(p) { const { AXE, DROITE, HAUT } = this.oeil; const s = this.sc, q = v3.sub(p, s.cible), w = s.recul ? 1 + v3.dot(q, AXE) / s.recul : 1; return [0.5 + v3.dot(q, DROITE) / (CADRE.L * s.ech * w), 0.5 + v3.dot(q, HAUT) / (CADRE.H * s.ech * w)]; }
  effets(E, s) { const { AXE, DROITE, HAUT } = this.oeil;
    const gl = this.gl, R = this.rt, sc = this.sc; gl.enable(gl.BLEND);
    let u = this.prg('fumee'); gl.uniform1f(u.uBord, sc.bordDoux || 0); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA); this.tex(u.uG, 0, this.tG); this.tex(u.uZ, 1, R.pre.z); gl.uniformMatrix4fv(u.uVP, false, this.VP); gl.uniform1f(u.uS, s); gl.uniform1f(u.uT, sc.T); gl.uniform3fv(u.uR, DROITE); gl.uniform3fv(u.uU, HAUT); gl.uniform2f(u.uRes, this.L, this.H); gl.uniform1f(u.uProf, PROF); gl.bindVertexArray(this.iF.vao); if (this.iF.n) gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, this.iF.n);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA); const n = Math.min(64, E.lueurs.length); for (let i = 0; i < n; i++) this.lu.set(E.lueurs[i], i * 12);
    if (n) { u = this.prg('lueur'); this.tex(u.uG, 1, this.tG); gl.uniform1f(u.uB, s / sc.T); gl.bindBuffer(gl.ARRAY_BUFFER, this.iL.b); gl.bufferSubData(gl.ARRAY_BUFFER, 0, this.lu, 0, n * 12); this.tex(u.uZ, 0, R.pre.z); gl.uniformMatrix4fv(u.uVP, false, this.VP); gl.uniform3fv(u.uR, DROITE); gl.uniform3fv(u.uU, HAUT); gl.uniform2f(u.uRes, this.L, this.H); gl.uniform1f(u.uProf, PROF); gl.bindVertexArray(this.iL.vao); gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, n); }
    // les étincelles passent derrière les pièces : la profondeur vient du relief de la vue
    if (this.iE.n) { gl.bindFramebuffer(gl.FRAMEBUFFER, R.hdr.f); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, R.pre.z, 0); gl.enable(gl.DEPTH_TEST); gl.depthMask(false);
      u = this.prg('etincelle'); gl.uniformMatrix4fv(u.uVP, false, this.VP); gl.uniform1f(u.uS, s); gl.uniform1f(u.uT, sc.T); gl.uniform1f(u.uEp, Math.max(0.0085, 0.75 / this.pxU)); gl.uniform3fv(u.uR, DROITE); gl.uniform3fv(u.uU, HAUT); gl.bindVertexArray(this.iE.vao); gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, this.iE.n);
      gl.depthMask(true); gl.disable(gl.DEPTH_TEST); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, null, 0); }
    gl.disable(gl.BLEND);
  }
  /** Attend que la carte graphique ait fini l'image (pour la chronométrer). */
  attendre() { const gl = this.gl; gl.bindFramebuffer(gl.READ_FRAMEBUFFER, null); gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, (this.pt ??= new Uint8Array(4))); }
  liberer() { this.gl.getExtension('WEBGL_lose_context')?.loseContext(); }
}
