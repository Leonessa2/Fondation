// Le vol d'approche : la colonie entière, photographiée avec sa profondeur, remise en relief. L'œil s'y déplace pour de vrai, sans dessiner un seul bâtiment.
import { GRILLE, VUES } from './envol-vues.js';
import { norme, croix } from './moteur.js';
const [GW, GH] = GRILLE;
/** Le relief d'une photo : l'inverse de la profondeur, prédit de proche en proche par plans, puis compressé. */
async function relief(src) {
  const r = await fetch(src); if (!r.ok) throw new Error('relief introuvable : ' + src); const o = new Uint8Array(await new Response(r.body.pipeThrough(new DecompressionStream('gzip'))).arrayBuffer()), q = new Float32Array(GW * GH); let k = 0;
  for (let j = 0; j < GH; j++) for (let i = 0; i < GW; i++) { const n = j * GW + i, a = i ? q[n - 1] : 0, h = j ? q[n - GW] : a, d = i && j ? q[n - GW - 1] : i ? a : h; let z = o[k++]; if (z === 255) { z = o[k] | (o[k + 1] << 8); k += 2; } q[n] = Math.max(0, Math.min(4095, i && j ? a + h - d : i ? a : h)) + (z & 1 ? -(z + 1) / 2 : z / 2); }
  return q;
}
/** Une photo prête à voler : sa couleur, son relief, son repère. Sans décompression possible, elle reste un tableau plat à mi-distance. */
export async function prise(E, n) {
  const g = E.g, v = VUES[n], im = await E.photo('images/envol-' + n + '.webp'); let q; try { q = await relief('images/envol-' + n + '.bin'); } catch { q = new Float32Array(GW * GH).fill(1600); }
  g.pixelStorei(g.UNPACK_ALIGNMENT, 4); const re = E.texture(GW, GH, g.R32F, g.RED, g.FLOAT, q.map((e) => e / 4095), { filtre: g.NEAREST }), z = norme(v.vise.map((a, i) => a - v.oeil[i])), x = norme(croix(z, [0, 1, 0])), y = croix(x, z), t = Math.tan(v.f / 2);
  return { im, re, U: { uImg: im, uRel: re, uO: v.oeil, uX: x.map((a) => (a * t * 16) / 9), uY: y.map((a) => a * t), uZv: z, uPres: v.pres } };
}
/** Dessine des photos en relief : la première bouche les trous, étirée ; puis chacune, coupée là où la profondeur saute. pas : la maille, en points du relief ; devant : l'avance donnée à la première, qui prime tant qu'on est près de l'endroit où elle a été prise. */
export function voler(E, VP, P, pas, devant = 0.03) {
  const g = E.g, nx = Math.floor((GW - 1) / pas), ny = Math.floor((GH - 1) / pas), trace = (p, coupe) => { E.use('envol', { ...p.U, uVP: VP, uPas: pas, uCoupe: coupe, uDevant: coupe && p === P[0] ? devant : 0 }); g.bindVertexArray(E.vide); g.drawArraysInstanced(g.TRIANGLE_STRIP, 0, 2 * (nx + 1), ny); };
  g.enable(g.DEPTH_TEST); g.depthFunc(g.LESS); g.depthMask(true); for (const p of [...P].reverse()) { trace(p, 0); g.clear(g.DEPTH_BUFFER_BIT); } g.clear(g.DEPTH_BUFFER_BIT); for (const p of P) trace(p, 1); g.disable(g.DEPTH_TEST);
}
