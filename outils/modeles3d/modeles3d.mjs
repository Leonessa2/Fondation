// D1463 : les modèles 3D du replay de combat, tirés des sculptures en champ de distance :
//  - créatures : betes.mjs (D1726), une matrice par os et par image ; bâtiments de l'Essaim : essaim.mjs ;
//  - la colonie, elle, est montée au chargement depuis D1494 (client/public/combat/cinema-colonie.js) : plus aucun fichier à fabriquer.
// Écrit client/public/combat/m3/<nom>.bin et <nom>_haut.bin (D1710 : compact.mjs, lus par cinema-lecture.js).   usage : node outils/modeles3d/modeles3d.mjs [noms…]
import { createServer } from 'node:http';
import { mkdirSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { simplifie } from './simplifie.mjs';
import { but, compacte, ecrit as range } from './compact.mjs';
import { deplie } from '../../client/public/combat/cinema-lecture.js';
import { ESSAIM } from './essaim.mjs';
import { gestes } from './gestes.mjs';
import { BETES, GLSL, NF as NFB, segment } from './betes.mjs';
import { OS_MARINE } from '../../client/public/combat/cinema-marine.js';
import { ouvre } from './navigateur.mjs';
const ICI = dirname(fileURLToPath(import.meta.url)), SORTIE = join(ICI, '../../client/public/combat/m3');
mkdirSync(SORTIE, { recursive: true });
const lire = (f) => readFileSync(join(ICI, f), 'utf8').replace(/\r\n/g, '\n');
const PAGE = lire('extraire.html');
const G3 = (g) => { const f = (p) => { let [x, y, z] = p, c = Math.cos(g[0]), s = Math.sin(g[0]);[x, y] = [x * c + y * s, y * c - x * s]; c = Math.cos(g[1]); s = Math.sin(g[1]);[x, z] = [x * c + z * s, z * c - x * s]; c = Math.cos(g[2]); s = Math.sin(g[2]);[y, z] = [y * c + z * s, z * c - y * s]; return [x, y, z]; }; const a = f([1, 0, 0]), b = f([0, 1, 0]), c = f([0, 0, 1]); return [[a[0], b[0], c[0]], [a[1], b[1], c[1]], [a[2], b[2], c[2]]]; };
const mul = (A, B) => A.map((l) => [0, 1, 2].map((j) => l[0] * B[0][j] + l[1] * B[1][j] + l[2] * B[2][j])), tra = (A) => [0, 1, 2].map((i) => [0, 1, 2].map((j) => A[j][i]));
const os = (r, a) => { // forme au repos r, forme animée a -> 3 lignes de 4
  let R, c0 = r[0].slice(0, 3), c1 = a[0].slice(0, 3);
  if (segment(r[2])) { const d = (x) => [0, 1, 2].map((i) => x[1][i] - x[0][i]), u = d(r), v = d(a), l = Math.hypot(...u) || 1e-6, m = Math.hypot(...v) || 1e-6; u.forEach((_, i) => { u[i] /= l; v[i] /= m; });
    const s = m / l, k = Math.min(1.6, Math.max(.6, (a[0][3] + a[1][3]) / (r[0][3] + r[1][3]))), S = [0, 1, 2].map((i) => [0, 1, 2].map((j) => (i === j ? k : 0) + (s - k) * u[i] * u[j]));
    const w = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]], c = u[0] * v[0] + u[1] * v[1] + u[2] * v[2], h = 1 / Math.max(1e-4, 1 + c), W = [[0, -w[2], w[1]], [w[2], 0, -w[0]], [-w[1], w[0], 0]], W2 = mul(W, W);
    R = mul([0, 1, 2].map((i) => [0, 1, 2].map((j) => (i === j ? 1 : 0) + W[i][j] + W2[i][j] * h)), S); }
  else { const K = [0, 1, 2].map((i) => a[1][i] / r[1][i]), D = r[2][0] >= 3 ? [1, 1, 1] : K; R = mul(tra(G3(a[3])), mul([[D[0], 0, 0], [0, D[1], 0], [0, 0, D[2]]], G3(r[3]))); }
  return R.map((l, i) => [...l, c1[i] - (l[0] * c0[0] + l[1] * c0[1] + l[2] * c0[2])]).flat(); };
/** D1726 : une créature de betes.mjs. Ses formes tiennent dans un bloc (plus de limite à 220) ; les détails attachés n'ont pas d'os à eux. */
const bete = (t, pas, tri, bas, rel = 1) => { const mo = BETES[t], L = mo.f({ t: 0 }), n = L.length, bloc = Array(NFB * 16).fill(0); if (n > NFB) throw Error(t + ' : ' + n + ' formes'); L.forEach((x, i) => [0, 1, 2, 3].forEach((j) => x[j].forEach((v, q) => { bloc[(j * NFB + i) * 4 + q] = v; }))); const num = []; let k = 0; L.forEach((x, i) => { num[i] = x.p === undefined ? k++ : num[x.p]; bloc[(2 * NFB + i) * 4 + 1] += 32 * num[i]; });
  let min = [9, 9, 9], max = [-9, -9, -9]; L.forEach((x) => { const P = segment(x[2]) ? [[x[0], x[0][3]], [x[1], x[1][3]]] : [[x[0], Math.max(...x[1].slice(0, 3)) * 1.1]]; P.forEach(([c, r]) => [0, 1, 2].forEach((i) => { min[i] = Math.min(min[i], c[i] - r); max[i] = Math.max(max[i], c[i] + r); })); });
  min = min.map((v) => v - pas * 2.5); max = max.map((v) => v + pas * 2.5); min[1] = Math.max(min[1], -.12);
  const { clips, F } = gestes(t, mo.f, L, os), total = F.length / 12 / k; console.log(t, n, 'formes,', k, 'os'); if (k > 255) throw Error(t + ' : trop d\'os');
  return { nom: t, glsl: GLSL, u: { N: n, uZero: 0, uRel: rel, uGlande: mo.gl, uCara: mo.cara, uBord: mo.bord, uChair: mo.chair, uIris: mo.iris }, bloc, ent: ['N', 'uZero'], min, max, pas, tri, bas, ao: 2.4, os: { n: k, total, clips, F } }; };

const LISTE = [() => bete('gru', .0078, 26000, 3200), () => bete('ail', .0078, 20000, 3000), () => bete('cral', .0098, 30000, 4200), () => bete('beha', .0165, 44000, 6000, 1.7), () => bete('cra', .0088, 30000, 3800), () => bete('beh', .0112, 42000, 5200, 1.7), () => ({ nom: 'inf', os: 1, squelette: 1 }), ...ESSAIM];

/** La page est servie sur ce poste et rend son résultat par envoi : les versions récentes d'Edge ne rendent plus rien avec --dump-dom. */
const edge = (html, image) => new Promise((ok, non) => { let ferme, to; const fin = async (e, r) => { clearTimeout(to); srv.close(); await ferme?.(); e ? non(e) : ok(r); };
  const srv = createServer((q, s) => { if (q.method === 'POST') { const b = []; q.on('data', (x) => b.push(x)); q.on('end', () => { s.end('ok'); const t = Buffer.concat(b).toString(); t.startsWith('RESULTAT') ? fin(null, JSON.parse(t.slice(8))) : fin(Error(t.slice(0, 4000))); }); } else if (q.url === '/image' && image) s.end(readFileSync(image)); else if (q.url === '/') { s.setHeader('content-type', 'text/html;charset=utf-8'); s.end(html); } else { s.statusCode = 404; s.end(); } });
  srv.listen(0, '127.0.0.1', () => { ferme = ouvre('http://127.0.0.1:' + srv.address().port + '/', { angle: 'vulkan' }); to = setTimeout(() => fin(Error('délai dépassé')), 540000); }); });
const DOSSIER = SORTIE + '/', tete = (os) => os && { n: os.n, total: os.total, clips: os.clips };
const BR = Number(process.env.BROUILLON) || 1;
async function ecrit(o) { const t0 = Date.now(); if (BR > 1) o = { ...o, pas: o.pas * BR, tri: Math.round(o.tri / BR), bas: Math.round(o.bas / BR) };
  const r = await edge(PAGE.replace('/*OPTS*/', () => JSON.stringify({ u: o.u, bloc: o.bloc, ent: o.ent, min: o.min, max: o.max, pas: o.pas, ao: o.ao, tex: o.tex })).replace('/*GLSL*/', () => JSON.stringify(o.glsl)).replace('<!--IMAGE-->', o.tex ? '<img id="T" src="/image">' : ''), o.tex?.src);
  const F = (k) => { const b = Buffer.from(r[k], 'base64'); return new Float32Array(b.buffer.slice(b.byteOffset, b.byteOffset + b.length)); }, a = F('a'), b = F('b'), c = F('c'), d = F('d'), ib = Buffer.from(r.i, 'base64'), idx = new Uint32Array(ib.buffer.slice(ib.byteOffset, ib.byteOffset + ib.length)), n = r.n;
  const pos = new Float32Array(n * 3), att = new Float32Array(n * 4); for (let i = 0; i < n; i++) { for (let j = 0; j < 3; j++) pos[i * 3 + j] = a[i * 4 + j]; att[i * 4] = (o.os ? a[i * 4 + 3] & 31 : a[i * 4 + 3]) * 3; att[i * 4 + 1] = o.os ? c[i * 4] * 2 : 0; att[i * 4 + 2] = o.os ? c[i * 4 + 1] * 2 : 0; att[i * 4 + 3] = b[i * 4 + 3] * .8; }
  const haut = simplifie(pos, att, 4, idx, o.tri, o.os ? .02 : .004);
  const num = new Int32Array(n).fill(-1), ordre = []; for (const i of haut) if (num[i] < 0) { num[i] = ordre.length; ordre.push(i); } const nv = ordre.length;
  const mil = [0, 1, 2].map((i) => (o.min[i] + o.max[i]) / 2), dem = Math.max(...[0, 1, 2].map((i) => (o.max[i] - o.min[i]) / 2)) * 1.02, V = Buffer.alloc(nv * 20), q = (v, m) => Math.max(-m, Math.min(m, Math.round(v * m))), u8 = (v) => Math.max(0, Math.min(255, Math.round(v * 255)));
  ordre.forEach((i, k) => { const p = k * 20; for (let j = 0; j < 3; j++) { V.writeInt16LE(q((pos[i * 3 + j] - mil[j]) / dem, 32767), p + j * 2); V.writeInt8(q(b[i * 4 + j], 127), p + 8 + j); V[p + 12 + j] = u8(Math.sqrt(Math.max(0, c[i * 4 + j]))); } V[p + 6] = u8(c[i * 4 + 3]); V[p + 11] = u8(b[i * 4 + 3]) >> 1; V[p + 15] = Math.round(a[i * 4 + 3]); V[p + 16] = d[i * 4]; V[p + 17] = d[i * 4 + 1]; V[p + 18] = u8(d[i * 4 + 2]); });
  // D1710 : la forme légère, la forme fine et les gestes, rangés par compact.mjs
  const ligne = range(DOSSIER, o.nom, compacte({ V, I: haut.map((i) => num[i]), F: o.os ? o.os.F : null, mil, dem, os: tete(o.os) }, but(o.nom)));
  console.log(`grille ${r.dim.join('×')}, ${r.tri} triangles -> ${ligne}, ${((Date.now() - t0) / 1000).toFixed(0)} s`); }
/** Les gestes seuls : la forme ne change pas, on remplace les matrices dans le fichier. */
function gestesSeuls(o) { const lit = (n) => { const b = readFileSync(DOSSIER + n + '.bin'); return b.buffer.slice(b.byteOffset, b.byteOffset + b.length); }, r = deplie(lit(o.nom), lit(o.nom + '_haut')); if (r.os.n !== o.os.n) throw Error(o.nom + ' : la sculpture a changé, tout refaire'); console.log(range(DOSSIER, o.nom, compacte({ V: r.V, I: Array.from(r.I), F: o.os.F, mil: r.mil, dem: r.dem, os: tete(o.os) }, but(o.nom))), o.os.total, 'images'); }
/** D1488 : le squelette seul du Marine ; sa forme est montée en pièces dures par client/public/combat/cinema-marine.js. */
function squelette(o) { const rep = Object.assign(OS_MARINE.slice(), { os: OS_MARINE }), { clips, F } = gestes(o.nom, null, rep, null), total = F.length / 12 / rep.length; console.log(range(DOSSIER, o.nom, compacte({ V: new Uint8Array(0), I: [], F, mil: [0, 0, 0], dem: 1, os: { n: rep.length, total, clips } }, but(o.nom))), rep.length, 'os,', total, 'images'); }
const veut = process.argv.slice(2), seuls = veut[0] === 'gestes'; if (seuls) veut.shift();
for (const f of LISTE) { const o = f(); if (!veut.length || veut.includes(o.nom)) { if (o.squelette) squelette(o); else if (seuls) { if (o.os) gestesSeuls(o); } else await ecrit(o); } }
