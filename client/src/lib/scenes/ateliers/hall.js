// Le hall commun aux trois ateliers : sol peint d'avance, mur du fond, convoyeurs, bras robots.
import { bielle, mat, octo, v3 } from './forge.js';
import { articuler, hasard, vise } from './gestes.js';
import { M } from './matieres.js';

/** Peint le sol : couleur d'un côté ; rugosité, relief et droit de flaque de l'autre. rect : [x, z, largeur, profondeur]. */
export function peindreSol({ rect, zones = [], rails = [], caniveaux = [], traces = [] }) {
  const K = 112, [x0, z0, l, p] = rect, L = Math.round(l * K), H = Math.round(p * K), toile = () => { const c = document.createElement('canvas'); c.width = L; c.height = H; return c; };
  const C = toile(), P = toile(), c = C.getContext('2d'), q = P.getContext('2d'), R = hasard(1789), X = (x) => (x - x0) * K, Z = (z) => (z - z0) * K, gris = (v, a = 1) => `rgba(${v[0]},${v[1]},${v[2]},${a})`;
  const rc = (g, s, x, z, w, h) => { g.fillStyle = s; g.fillRect(X(x), Z(z), w * K, h * K); };
  // dalles d'acier : 2 × 1, posées en quinconce ; props : rouge = rugosité, vert = relief, bleu = flaque permise
  rc(c, 'rgb(70,76,85)', x0, z0, l, p); rc(q, 'rgb(118,128,255)', x0, z0, l, p);
  const N = Math.ceil(p) + 1;
  for (let j = 0; j < N; j++) for (let i = -1; i < l / 2 + 1; i++) {
    const x = x0 + i * 2 + (j % 2 ? 1 : 0), z = Math.floor(z0) + j, t = 62 + R() * 26, e = 0.012;
    rc(c, `rgb(${t},${t * 1.07},${t * 1.18})`, x + e, z + e, 2 - 2 * e, 1 - 2 * e); rc(q, `rgb(${96 + R() * 46},128,255)`, x + e, z + e, 2 - 2 * e, 1 - 2 * e);
    c.fillStyle = 'rgb(18,20,24)'; q.fillStyle = 'rgb(200,40,0)'; for (const g of [c, q]) { g.fillRect(X(x) - 1.4, Z(z), 2.8, K); g.fillRect(X(x), Z(z) - 1.4, 2 * K, 2.8); }
    c.strokeStyle = 'rgba(150,165,185,.16)'; c.lineWidth = 1; c.strokeRect(X(x) + 2.5, Z(z) + 2.5, 2 * K - 5, K - 5);
    for (const [u, w] of [[0.07, 0.07], [1.93, 0.07], [0.07, 0.93], [1.93, 0.93]]) { c.fillStyle = 'rgb(38,42,48)'; c.beginPath(); c.arc(X(x + u), Z(z + w), 3.2, 0, 7); c.fill(); q.fillStyle = 'rgb(80,170,0)'; q.beginPath(); q.arc(X(x + u), Z(z + w), 2.6, 0, 7); q.fill(); }
  }
  // traînées, taches d'huile, passages usés
  for (let i = 0; i < 46; i++) { const x = x0 + R() * l, z = z0 + R() * p, r = (0.15 + 0.8 * R() * R()) * K, g = c.createRadialGradient(X(x), Z(z), 0, X(x), Z(z), r), a = 0.08 + 0.2 * R(); g.addColorStop(0, `rgba(12,12,14,${a})`); g.addColorStop(0.45, `rgba(14,14,16,${a * 0.5})`); g.addColorStop(1, 'rgba(14,14,16,0)'); c.fillStyle = g; c.fillRect(X(x) - r, Z(z) - r, 2 * r, 2 * r); }
  for (const [ax, az, bx, bz, w] of traces) { c.strokeStyle = 'rgba(12,13,15,.30)'; c.lineWidth = w * K; c.setLineDash([K * 0.9, K * 0.08, K * 0.5, K * 0.14]); c.beginPath(); c.moveTo(X(ax), Z(az)); c.lineTo(X(bx), Z(bz)); c.stroke(); c.setLineDash([]); }
  for (let i = 0; i < 150; i++) { const x = x0 + R() * l, z = z0 + R() * p, a = (R() - 0.5) * 0.8, d = (0.1 + 0.6 * R()) * K; c.strokeStyle = `rgba(170,180,195,${0.05 + 0.12 * R()})`; c.lineWidth = 0.7 + R(); c.beginPath(); c.moveTo(X(x), Z(z)); c.lineTo(X(x) + Math.cos(a) * d, Z(z) + Math.sin(a) * d); c.stroke(); }
  // caniveaux à grille, encastrés
  for (const [x, z, w, h] of caniveaux) grille(x, z, w, h);
  function grille(x, z, w, h) {
    rc(c, 'rgb(26,29,34)', x - 0.04, z - 0.04, w + 0.08, h + 0.08); rc(q, 'rgb(120,150,0)', x - 0.04, z - 0.04, w + 0.08, h + 0.08); rc(c, 'rgb(5,6,8)', x, z, w, h); rc(q, 'rgb(230,20,0)', x, z, w, h);
    c.fillStyle = 'rgb(74,81,91)'; q.fillStyle = 'rgb(92,150,0)'; for (let i = 0.03; i < w; i += 0.085) for (const g of [c, q]) g.fillRect(X(x + i), Z(z), 0.036 * K, h * K);
    c.fillStyle = 'rgb(58,64,72)'; for (let j = 0.16; j < h; j += 0.32) for (const g of [c, q]) g.fillRect(X(x), Z(z + j), w * K, 0.03 * K);
  }
  // zones de machine : caillebotis bordé d'une bande jaune et noire, usée
  for (const [x, z, w, h, plein] of zones) {
    const b = 0.075; if (!plein) grille(x + b, z + b, w - 2 * b, h - 2 * b); else { rc(c, 'rgb(48,52,59)', x + b, z + b, w - 2 * b, h - 2 * b); }
    c.save(); c.beginPath(); c.rect(X(x), Z(z), w * K, h * K); c.rect(X(x + b), Z(z + b), (w - 2 * b) * K, (h - 2 * b) * K); c.clip('evenodd'); rc(c, 'rgb(20,20,21)', x, z, w, h); c.fillStyle = 'rgb(182,138,30)'; const t = 0.11 * K;
    for (let k = -h * K; k < (w + h) * K; k += 2 * t) { c.beginPath(); c.moveTo(X(x) + k, Z(z)); c.lineTo(X(x) + k + t, Z(z)); c.lineTo(X(x) + k + t - h * K, Z(z + h)); c.lineTo(X(x) + k - h * K, Z(z + h)); c.fill(); }
    for (let i = 0; i < (w + h) * 26; i++) { c.fillStyle = `rgba(62,68,76,${0.35 + 0.5 * R()})`; const u = R(), s = R() < 0.5; c.beginPath(); c.ellipse(X(s ? x + u * w : R() < 0.5 ? x + b * R() : x + w - b * R()), Z(s ? (R() < 0.5 ? z + b * R() : z + h - b * R()) : z + u * h), 1 + 5 * R() * R(), 1 + 3 * R() * R(), R() * 3, 0, 7); c.fill(); }
    c.restore(); q.fillStyle = 'rgba(150,140,60,.7)'; q.fillRect(X(x), Z(z), w * K, b * K); q.fillRect(X(x), Z(z + h - b), w * K, b * K);
  }
  // rails encastrés, polis par les roues
  for (const [ax, bx, z] of rails) for (const g of [c, q]) { rc(g, g === c ? 'rgb(12,13,15)' : 'rgb(200,30,0)', ax, z - 0.055, bx - ax, 0.11); rc(g, g === c ? 'rgb(128,136,146)' : 'rgb(48,140,0)', ax, z - 0.03, bx - ax, 0.06); }
  return { couleur: C, props: P, rect };
}

/** Le mur du fond, travée par travée. `ouvertures` : [x, demi-largeur, bas, haut] où passe un convoyeur. */
export function mur(f, zm, { neonY = 2.35, ouvertures = [], graine = 7, travees = 'aebcadbeca', x0 = -11.4, pas = 2.28 } = {}) {
  const R = hasard(graine * 97 + 3), n = travees.length, perce = (x, w) => ouvertures.find((o) => Math.abs(o[0] - x) < o[1] + w);
  f.sur(0);
  // sol jusqu'au mur
  f.en(M.sol).carre([0, 0, 1], [11.5, 0, 0], [0, 0, -5]);
  f.en(M.noir).carre([0, 2, zm - 1.6], [12, 0, 0], [0, 2.4, 0]);
  const pan = (a, b, y0, y1, z = zm) => { f.en(M.mur).boite([(a + b) / 2, (y0 + y1) / 2, z - 0.05], [(b - a) / 2, (y1 - y0) / 2, 0.05], 0.018); };
  for (let i = 0; i < n; i++) {
    const a = x0 + i * pas, b = a + pas, c = (a + b) / 2, t = travees[i], tr = perce(c, pas / 2);
    // poteau en H à la jonction, semelle boulonnée
    f.en(M.nuit).boite([a, 1.9, zm + 0.13], [0.13, 1.9, 0.02], 0.012).boite([a, 1.9, zm + 0.02], [0.13, 1.9, 0.02], 0.012).boite([a, 1.9, zm + 0.075], [0.03, 1.9, 0.05], 0.005);
    f.en(M.acier).boite([a, 0.05, zm + 0.12], [0.2, 0.05, 0.13], 0.015); for (const s of [-1, 1]) f.vis([a + s * 0.15, 0.1, zm + 0.19], 0.02);
    for (let y = 0.5; y < 3.6; y += 0.62) for (const s of [-1, 1]) f.en(M.acier).vis([a + s * 0.09, y, zm + 0.15], 0.014, 'z');
    if (tr) { // travée percée : cadre ambre autour du passage, couloir sombre derrière
      const [ox, ow, oy0, oy1] = tr; pan(a + 0.14, ox - ow, 0.3, 2.1); pan(ox + ow, b - 0.14, 0.3, 2.1); pan(ox - ow, ox + ow, oy1, 2.1); pan(ox - ow, ox + ow, 0.02, oy0);
      f.en(M.ambre).boite([ox, oy1 + 0.05, zm + 0.06], [ow + 0.1, 0.05, 0.08], 0.015).boite([ox - ow - 0.05, (oy0 + oy1) / 2, zm + 0.06], [0.05, (oy1 - oy0) / 2, 0.08], 0.015).boite([ox + ow + 0.05, (oy0 + oy1) / 2, zm + 0.06], [0.05, (oy1 - oy0) / 2, 0.08], 0.015);
      f.en(M.orange).boite([ox, oy1 + 0.13, zm + 0.08], [0.06, 0.022, 0.03], 0.008); f.en(M.neon).boite([ox, oy1 - 0.012, zm - 0.02], [ow * 0.8, 0.008, 0.02], 0.004);
      for (const s of [-1, 1]) f.en(M.noir).boite([ox + s * (ow + 0.02), 0.95, zm - 0.7], [0.02, 0.6, 0.6], 0.004);
    } else {
      f.en(M.acier).boite([c, 0.15, zm + 0.05], [pas / 2 - 0.14, 0.13, 0.06], 0.02);
      if (t === 'a') { // panneaux rivetés et grande ouïe
        pan(a + 0.14, c, 0.3, 2.1); pan(c, b - 0.14, 0.3, 1.12); pan(c, b - 0.14, 1.12, 2.1);
        f.en(M.acier).boite([a + 0.62, 0.86, zm + 0.02], [0.40, 0.36, 0.03], 0.015); f.en(M.ouies).boite([a + 0.62, 0.86, zm + 0.045], [0.35, 0.31, 0.012], 0.004);
        for (const x of [a + 0.22, c - 0.08, c + 0.08, b - 0.22]) for (const y of [0.4, 1.04, 1.2, 2.02]) f.en(M.acier).vis([x, y, zm], 0.016, 'z');
      } else if (t === 'b') { // armoire électrique, écran, voyants
        pan(a + 0.14, b - 0.14, 0.3, 2.1);
        f.en(M.nuit).boite([c - 0.2, 0.92, zm + 0.13], [0.46, 0.86, 0.13], 0.025); f.en(M.noir).boite([c - 0.2, 0.92, zm + 0.262], [0.008, 0.8, 0.004], 0.002);
        f.en(M.verre).boite([c - 0.42, 1.38, zm + 0.262], [0.17, 0.12, 0.008], 0.005); f.en(M.ecran).carre([c - 0.42, 1.38, zm + 0.272], [0.15, 0, 0], [0, 0.1, 0]);
        for (let k = 0; k < 4; k++) f.en([M.vert, M.vert, M.orange, M.cyan][k]).boite([c - 0.08 + k * 0.07, 1.46, zm + 0.264], [0.014, 0.014, 0.008], 0.004);
        f.en(M.ouies).boite([c - 0.2, 0.42, zm + 0.262], [0.34, 0.16, 0.008], 0.003); f.en(M.poli).boite([c - 0.14, 1.0, zm + 0.28], [0.012, 0.09, 0.012], 0.005);
        f.en(M.acier).tuyau([[c - 0.34, 1.76, zm + 0.14], [c - 0.34, 2.62, zm + 0.14]], 0.032).tuyau([[c - 0.18, 1.76, zm + 0.14], [c - 0.18, 2.62, zm + 0.14]], 0.032);
        f.en(M.danger).boite([c + 0.62, 0.95, zm + 0.04], [0.14, 0.2, 0.04], 0.01); f.en(M.rouge).boite([c + 0.62, 1.02, zm + 0.085], [0.03, 0.03, 0.01], 0.008);
      } else if (t === 'c') { // descente de tuyaux, brides, vannes
        pan(a + 0.14, c - 0.2, 0.3, 2.1); pan(c - 0.2, b - 0.14, 0.3, 2.1);
        [[-0.62, 0.075, M.acier], [-0.4, 0.05, M.cuivre], [-0.26, 0.05, M.acier]].forEach(([d, r, m], k) => { f.en(m).tuyau([[c + d, 3.05, zm + 0.17], [c + d, 0.72 - k * 0.16, zm + 0.17], [c + 0.5, 0.72 - k * 0.16, zm + 0.17], [c + 0.5 + k * 0.14, 0.0, zm + 0.17]], r, { coude: 0.14 }); for (const y of [1.2 + k * 0.12, 2.0]) f.en(M.poli).cyl([c + d, y, zm + 0.17], r * 1.6, 0.025); });
        f.en(M.ambre).tore([c - 0.62, 1.55, zm + 0.31], 0.1, 0.014, { axe: 'z', seg: 24, n: 8 }); f.en(M.acier).cyl([c - 0.62, 1.55, zm + 0.25], 0.02, 0.07, { axe: 'z' });
        f.en(M.verre).cyl([c + 0.36, 1.5, zm + 0.05], 0.1, 0.03, { axe: 'z' }); f.en(M.poli).bague([c + 0.36, 1.5, zm + 0.06], 0.125, 0.1, 0.035, { axe: 'z' }); f.en(M.neon).boite([c + 0.38, 1.525, zm + 0.085], [0.045, 0.006, 0.003], 0.002);
      } else if (t === 'd') { // niche profonde : on devine le hall voisin
        pan(a + 0.14, c - 0.62, 0.3, 2.1); pan(c + 0.62, b - 0.14, 0.3, 2.1); pan(c - 0.62, c + 0.62, 1.86, 2.1);
        f.en(M.acier).boite([c, 1.84, zm - 0.1], [0.66, 0.05, 0.16], 0.015).boite([c - 0.64, 1.06, zm - 0.1], [0.05, 0.8, 0.16], 0.015).boite([c + 0.64, 1.06, zm - 0.1], [0.05, 0.8, 0.16], 0.015).boite([c, 0.28, zm - 0.1], [0.66, 0.05, 0.16], 0.015);
        f.en(M.nuit).boite([c - 0.25, 0.9, zm - 1.0], [0.22, 0.9, 0.2], 0.03).cyl([c + 0.28, 0.8, zm - 0.95], 0.2, 0.8); f.en(M.orange).boite([c - 0.25, 1.2, zm - 0.79], [0.1, 0.012, 0.01], 0.004); f.en(M.cyan).boite([c + 0.2, 1.7, zm - 0.5], [0.4, 0.012, 0.012], 0.005);
        for (let k = 0; k < 3; k++) f.en(M.acier).boite([c - 0.4 + k * 0.4, 1.06, zm - 0.03], [0.012, 0.76, 0.012], 0.004);
      } else { // gros ventilateur derrière sa grille
        pan(a + 0.14, b - 0.14, 0.3, 0.5); pan(a + 0.14, c - 0.66, 0.5, 2.1); pan(c + 0.66, b - 0.14, 0.5, 2.1); pan(c - 0.66, c + 0.66, 1.82, 2.1);
        f.en(M.noir).cyl([c, 1.16, zm - 0.22], 0.62, 0.03, { axe: 'z' }); f.en(M.acier).bague([c, 1.16, zm - 0.02], 0.66, 0.56, 0.08, { axe: 'z' });
        for (let k = 0; k < 7; k++) f.dans([c, 1.16, zm - 0.1], [0, 0, (k / 7) * 6.283], (g) => g.en(M.canon).dans([0.31, 0, 0], [0.55, 0, 0], (h) => h.boite([0, 0, 0], [0.22, 0.1, 0.008], 0.006)));
        f.en(M.acier).cyl([c, 1.16, zm - 0.08], 0.1, 0.06, { axe: 'z' }); for (const r of [0.2, 0.34, 0.48]) f.tore([c, 1.16, zm + 0.03], r, 0.008, { axe: 'z', seg: 40, n: 5 }); for (let k = 0; k < 4; k++) f.dans([c, 1.16, zm + 0.03], [0, 0, (k * Math.PI) / 4], (g) => g.boite([0, 0, 0], [0.57, 0.009, 0.006], 0.003));
      }
    }
    pan(a + 0.14, b - 0.14, 2.12, 2.9, zm - 0.02); pan(a + 0.14, b - 0.14, 2.92, 3.8, zm - 0.02);
    // luminaire froid
    f.en(M.acier).boite([c, neonY + 0.035, zm + 0.07], [pas / 2 - 0.24, 0.03, 0.08], 0.012).boite([c, neonY - 0.04, zm + 0.03], [pas / 2 - 0.24, 0.045, 0.04], 0.01); f.en(M.neon).boite([c, neonY + 0.001, zm + 0.085], [pas / 2 - 0.32, 0.006, 0.018], 0.003);
    // supports des conduites
    f.en(M.acier).boite([a, 3.1, zm + 0.2], [0.03, 0.3, 0.07], 0.01); for (const [y, r] of [[3.05, 0.14], [3.34, 0.105]]) f.en(M.poli).cyl([a + 0.6 + 0.4 * R(), y, zm + 0.26], r, 0.028, { axe: 'x' });
  }
  f.en(M.acier).cyl([0, 3.05, zm + 0.26], 0.1, 11.6, { axe: 'x', seg: 20 }).cyl([0, 3.34, zm + 0.26], 0.07, 11.6, { axe: 'x', seg: 16 }); f.en(M.cuivre).cyl([0, 2.86, zm + 0.2], 0.028, 11.6, { axe: 'x', seg: 10 });
  // chemin de câbles
  f.en(M.canon).boite([0, 2.60, zm + 0.1], [11.6, 0.012, 0.1], 0.004).boite([0, 2.645, zm + 0.2], [11.6, 0.04, 0.008], 0.004); [0.04, 0.09, 0.14].forEach((z, k) => f.en(k === 1 ? M.cuivre : M.noir).cyl([0, 2.64, zm + z], 0.022, 11.6, { axe: 'x', seg: 8 }));
}

/** Convoyeur à écailles : le tapis est une pièce qui défile, le châssis est fixe. */
export function convoyeur(F, G, piece, { x0, x1, z = 0, y, hw, pieds = 1.9, bout = [false, false], pied0 = 0.9 }) {
  const c = (x0 + x1) / 2, h = (x1 - x0) / 2;
  G.sur(piece).en(M.tapis).boite([c, y - 0.028, 0], [h, 0.028, hw], 0.006);
  F.sur(0); for (const s of [-1, 1]) {
    F.en(M.nuit).boite([c, y - 0.075, z + s * (hw + 0.045)], [h, 0.1, 0.028], 0.014); F.en(M.poli).boite([c, y + 0.03, z + s * (hw + 0.045)], [h, 0.010, 0.034], 0.006); F.en(M.canon).boite([c, y - 0.19, z + s * (hw + 0.035)], [h, 0.022, 0.04], 0.008);
    for (let x = Math.ceil((x0 + 0.1) / 0.45) * 0.45; x < x1 - 0.05; x += 0.45) { F.en(M.acier).cyl([x, y - 0.085, z + s * (hw + 0.078)], 0.036, 0.012, { axe: 'z', seg: 14 }); F.en(M.poli).cyl([x, y - 0.085, z + s * (hw + 0.094)], 0.015, 0.008, { axe: 'z', seg: 8 }); }
  }
  F.en(M.noir).boite([c, y - 0.17, z], [h, 0.05, hw], 0.02);
  for (let x = x0 + pied0; x < x1; x += pieds) {
    for (const s of [-1, 1]) { F.en(M.acier).boite([x, (y - 0.2) / 2, z + s * hw * 0.86], [0.05, (y - 0.2) / 2, 0.035], 0.012).boite([x, 0.02, z + s * hw * 0.86], [0.11, 0.02, 0.08], 0.008); F.vis([x + 0.075, 0.04, z + s * hw * 0.86], 0.016).vis([x - 0.075, 0.04, z + s * hw * 0.86], 0.016); }
    F.en(M.acier).boite([x, 0.26, z], [0.028, 0.03, hw * 0.86], 0.008); F.en(M.canon).boite([x, y - 0.24, z], [0.045, 0.035, hw * 0.95], 0.01);
  }
  bout.forEach((b, k) => { if (b) F.en(M.acier).cyl([k ? x1 : x0, y - 0.055, z], 0.055, hw, { axe: 'z' }); });
}

/** Petit convoyeur d'approvisionnement à rouleaux, selon l'axe x ou z ; rouleaux fixes, lumière d'arrêt au bout. */
export function rouleaux(F, { axe = 'x', a, b, c, y, hw, pas = 0.16, butee = 1, pieds = 1.4 }) {
  F.sur(0); const m = (a + b) / 2, h = (b - a) / 2; F.dans(axe === 'x' ? [0, 0, c] : mat.base([0, 0, 1], [0, 1, 0], [-1, 0, 0], [c, 0, 0]), () => {
    for (const s of [-1, 1]) { F.en(M.nuit).boite([m, y - 0.03, s * (hw + 0.03)], [h, 0.075, 0.022], 0.01); F.en(M.poli).boite([m, y + 0.055, s * (hw + 0.03)], [h, 0.010, 0.026], 0.005); }
    for (let x = a + pas / 2; x < b; x += pas) F.en(M.usine).cyl([x, y - 0.045, 0], 0.045, hw, { axe: 'z', seg: 12, ch: 0.004 });
    for (let x = a + 0.3; x < b; x += pieds) for (const s of [-1, 1]) F.en(M.acier).boite([x, (y - 0.1) / 2, s * hw * 0.9], [0.035, (y - 0.1) / 2, 0.03], 0.008).boite([x, 0.015, s * hw * 0.9], [0.08, 0.015, 0.06], 0.006);
    const e = butee > 0 ? b : a; F.en(M.ambre).boite([e, y + 0.045, 0], [0.022, 0.055, hw + 0.02], 0.01); F.en(M.cyan).boite([e + butee * 0.023, y + 0.045, 0], [0.004, 0.012, hw * 0.7], 0.002);
  });
}

/** Un bras robot à six axes. `P(nom)` donne un numéro de pièce. Rend la fonction qui le pose. */
export function brasRobot(F, G, P, nom, b, { L1 = 1.35, L2 = 1.25, H = 0.85, k = 1, neon = true, socle = 0.1 } = {}) {
  const T = P(nom + '.tourelle'), A = P(nom + '.bas'), V = P(nom + '.avant'), W = P(nom + '.poignet'), C1 = P(nom + '.verin'), C2 = P(nom + '.tige');
  // socle boulonné au sol
  F.sur(0).dans([b[0], 0, b[2]], () => { F.en(M.acier).tour([0, 0, 0], [[0, 0], [0.47, 0], [0.47, 0.07], [0.40, 0.1], [0, 0.1]], { ch: 0.02, seg: 40 }).couronne([0, 0.07, 0], 0.435, 10, 0.022); F.en(M.nuit).tour([0, 0.1, 0], [[0, 0], [0.345, 0], [0.325, 0.12], [0.28, 0.2], [0, 0.2]], { ch: 0.02, seg: 40 }); F.en(M.acier).couronne([0, 0.3, 0], 0.255, 12, 0.014);
    F.en(M.canon).boite([-0.36, 0.17, 0.02], [0.09, 0.08, 0.1], 0.02); F.en(M.cuivre).cyl([-0.36, 0.17, 0.13], 0.03, 0.02, { axe: 'z' }); F.en(M.noir).tuyau([[-0.36, 0.19, -0.05], [-0.62, 0.05, -0.2], [-0.9, 0.04, -0.62]], 0.03); });
  // tourelle : deux joues qui portent l'épaule, moteur debout à l'arrière
  G.sur(T).en(M.acier).cyl([0, 0.335, 0], 0.285, 0.035).en(M.poli).cyl([0, 0.375, 0], 0.262, 0.008);
  const joue = [[-0.27, 0.38], [0.25, 0.38], [0.235, 0.6]]; for (let i = 0; i <= 12; i++) { const a = -0.25 + (i / 12) * (Math.PI + 0.45); joue.push([0.185 * Math.cos(a), H + 0.185 * Math.sin(a)]); } joue.push([-0.27, 0.64]);
  G.en(M.ambre).miroir('z', () => G.dans([0, 0, 0.185], () => G.profil(joue, 0.045, 0.022))); G.boite([0, 0.44, 0], [0.24, 0.06, 0.2], 0.03).boite([-0.2, 0.56, 0], [0.07, 0.12, 0.15], 0.03);
  G.en(M.canon).cyl([-0.33, 0.62, 0], 0.105, 0.17).en(M.acier).cyl([-0.33, 0.80, 0], 0.075, 0.03).en(M.canon).boite([-0.33, 0.45, 0], [0.09, 0.05, 0.1], 0.02);
  G.miroir('z', () => { G.en(M.acier).cyl([0, H, 0.245], 0.15, 0.028, { axe: 'z' }).couronne([0, H, 0.272], 0.112, 8, 0.014, 'z', 1); }); G.en(M.canon).cyl([0, H, 0.335], 0.105, 0.075, { axe: 'z' }); for (let i = 0; i < 4; i++) G.en(M.acier).cyl([0, H, 0.29 + i * 0.034], 0.118, 0.007, { axe: 'z', ch: 0.003 }); G.en(M.poli).cyl([0, H, 0.415], 0.05, 0.012, { axe: 'z' });
  // bras bas : bielle coulée, évidements, conduit rigide au dos
  G.sur(A).en(M.ambre).profil(bielle(L1, 0.165, 0.14, 10, 0.80), 0.088, 0.024);
  G.miroir('z', () => { G.en(M.nuit).dans([0, 0, 0.092], () => G.profil([[0.27, -0.058], [L1 - 0.26, -0.05], [L1 - 0.23, 0], [L1 - 0.26, 0.05], [0.27, 0.058], [0.24, 0]], 0.008, 0.005)); if (neon) G.en(M.neon).boite([L1 / 2, 0, 0.102], [L1 * 0.23, 0.010, 0.004], 0.003); G.en(M.acier).couronne([L1, 0, 0.09], 0.105, 6, 0.012, 'z', 1).couronne([0, 0, 0.09], 0.13, 8, 0.012, 'z', 1); });
  G.en(M.acier).cyl([0, 0, 0], 0.12, 0.14, { axe: 'z' }).cyl([L1, 0, 0], 0.09, 0.13, { axe: 'z' });
  G.en(M.noir).tuyau([[0.1, 0.17, 0.04], [0.3, 0.185, 0.04], [L1 - 0.3, 0.165, 0.04], [L1 - 0.06, 0.15, 0.04]], 0.024).tuyau([[0.1, 0.17, -0.02], [0.3, 0.185, -0.02], [L1 - 0.3, 0.165, -0.02], [L1 - 0.06, 0.15, -0.02]], 0.018); for (const u of [0.3, 0.55, 0.78]) G.en(M.acier).boite([L1 * u, 0.158, 0.01], [0.028, 0.045, 0.075], 0.01);
  G.en(M.poli).cyl([0.40, 0.02, 0.2], 0.028, 0.12, { axe: 'z' });
  // avant-bras : fût effilé, trois moteurs en contrepoids, fourche du poignet
  G.sur(V).en(M.ambre).miroir('z', () => G.dans([0, 0, 0.165], () => G.profil([...bielle(0.3, 0.15, 0.115, 8)], 0.034, 0.018)));
  G.profil([[0.16, -0.125], [0.42, -0.115], [L2 - 0.2, -0.066], [L2 - 0.17, -0.04], [L2 - 0.17, 0.045], [L2 - 0.2, 0.07], [0.45, 0.13], [0.16, 0.14]], 0.125, 0.03);
  G.en(M.nuit).miroir('z', () => G.dans([0, 0, 0.128], () => G.profil([[0.42, -0.06], [L2 - 0.36, -0.03], [L2 - 0.34, 0.03], [0.42, 0.075]], 0.007, 0.005))); if (neon) G.en(M.neon).boite([L2 * 0.5, 0.004, 0.137], [L2 * 0.15, 0.009, 0.004], 0.003);
  G.en(M.canon).boite([-0.12, 0.05, 0], [0.07, 0.11, 0.12], 0.025); for (const [y, z] of [[0.1, 0.065], [0.1, -0.065], [-0.01, 0]]) G.en(M.canon).cyl([-0.27, y, z], 0.052, 0.1, { axe: 'x' }).en(M.acier).cyl([-0.375, y, z], 0.038, 0.012, { axe: 'x' });
  G.miroir('z', () => { G.en(M.acier).cyl([0, 0, 0.205], 0.105, 0.014, { axe: 'z' }).couronne([0, 0, 0.217], 0.078, 6, 0.012, 'z', 1); G.en(M.acier).boite([L2 - 0.09, 0, 0.078], [0.12, 0.05, 0.018], 0.012); });
  G.en(M.noir).tuyau([[-0.16, 0.17, 0.0], [0.1, 0.2, 0.0], [0.45, 0.165, 0], [L2 - 0.22, 0.1, 0]], 0.024); for (const u of [0.42, 0.72]) G.en(M.acier).boite([L2 * u, 0.15 - 0.07 * u, 0], [0.024, 0.045, 0.045], 0.008);
  // poignet : noix, bride d'outil
  G.sur(W).en(M.poli).cyl([0, 0, 0], 0.062, 0.058, { axe: 'z' }).en(M.acier).cyl([0, -0.045, 0], 0.062, 0.05).en(M.poli).cyl([0, -0.1, 0], 0.085, 0.012).en(M.acier).couronne([0, -0.088, 0], 0.066, 6, 0.009);
  // vérin d'équilibrage
  G.sur(C1).en(M.acier).cyl([0.19, 0, 0], 0.046, 0.19, { axe: 'x' }).en(M.canon).cyl([0.0, 0, 0], 0.05, 0.03, { axe: 'z' }).en(M.poli).cyl([0.385, 0, 0], 0.05, 0.014, { axe: 'x' }); G.sur(C2).en(M.poli).cyl([0.22, 0, 0], 0.021, 0.22, { axe: 'x' }).en(M.acier).cyl([0, 0, 0], 0.04, 0.026, { axe: 'z' });
  F.sur(0); G.sur(0);
  return (E, cible, lacet) => {
    const r = articuler(b, H, L1, L2, cible), Y = [0, 1, 0], O = [b[0], 0, b[2]], mt = mat.base(r.X, Y, r.Z, O), ma = vise(r.S, r.E, r.Z), mv = vise(r.E, cible, r.Z);
    E.met(T, mt).met(A, ma).met(V, mv); const a = lacet === undefined ? null : [Math.cos(lacet), Math.sin(lacet)]; const mw = a ? mat.base([a[0], 0, a[1]], Y, [-a[1], 0, a[0]], cible) : mat.base(r.X, Y, r.Z, cible); E.met(W, mw);
    const p0 = mat.pt(mt, [0.17, 0.5, 0.28]), p1 = mat.pt(ma, [0.4, 0.02, 0.28]); E.met(C1, vise(p0, p1, r.Z)).met(C2, vise(p1, p0, v3.mul(r.Z, -1))); return { ...r, mw, mv, ma, mt };
  };
}

/** Pupitre de commande tourné vers la salle. */
export function pupitre(F, x, z, ry = 0) {
  F.sur(0).dans([x, 0, z], [0, ry, 0], () => { F.en(M.nuit).boite([0, 0.42, 0], [0.2, 0.42, 0.13], 0.03, [0.85, 0.8]); F.dans([0, 0.93, 0.03], [0.6, 0, 0], () => { F.en(M.canon).boite([0, 0, 0], [0.27, 0.03, 0.17], 0.015); F.en(M.verre).boite([-0.06, 0.032, -0.02], [0.17, 0.006, 0.12], 0.003); F.en(M.ecran).dans([-0.06, 0.04, -0.02], [-Math.PI / 2, 0, 0], () => F.carre([0, 0, 0], [0.155, 0, 0], [0, 0.105, 0])); for (let k = 0; k < 3; k++) F.en([M.vert, M.orange, M.rouge][k]).cyl([0.19, 0.036, -0.08 + k * 0.07], 0.018, 0.008); }); });
}
/** Le mobilier au pied du mur : bouteilles de gaz, fûts, lingots sur palette, servante d'outils, caisses. */
export function mobilier(F, quoi, x, z, ry = 0) {
  F.sur(0).dans([x, 0, z], [0, ry, 0], () => {
    if (quoi === 'gaz') { F.en(M.acier).boite([0, 0.03, 0], [0.5, 0.03, 0.2], 0.01); for (const s of [-1, 1]) F.boite([s * 0.48, 0.62, -0.12], [0.022, 0.6, 0.022], 0.006); for (const y of [0.5, 1.02]) F.boite([0, y, 0.17], [0.5, 0.016, 0.012], 0.005).boite([0, y, -0.14], [0.5, 0.02, 0.014], 0.005);
      [M.clair, M.ambre, M.clair].forEach((m, k) => { const u = (k - 1) * 0.31; F.en(m).tour([u, 0.06, 0], [[0, 0], [0.125, 0.0], [0.135, 0.04], [0.135, 1.02], [0.115, 1.14], [0.05, 1.21], [0, 1.21]], { ch: 0.01, seg: 24 }); F.en(M.acier).cyl([u, 1.31, 0], 0.045, 0.06).en(M.poli).cyl([u, 1.40, 0], 0.028, 0.03).en(M.noir).tore([u, 1.43, 0], 0.045, 0.01, { seg: 16, n: 6 }); }); }
    else if (quoi === 'futs') for (const [u, w, m] of [[-0.3, 0, M.nuit], [0.31, 0.04, M.nuit], [0.02, 0.44, M.ambre]]) { F.en(m).cyl([u, 0.44, w], 0.27, 0.43); for (const y of [0.05, 0.30, 0.58, 0.85]) F.en(m).tore([u, y, w], 0.272, 0.014, { seg: 32, n: 8 }); F.en(M.acier).cyl([u, 0.872, w], 0.235, 0.008).cyl([u + 0.13, 0.892, w], 0.035, 0.014).cyl([u - 0.12, 0.888, w + 0.05], 0.02, 0.01); }
    else if (quoi === 'lingots') { for (const u of [-0.45, 0, 0.45]) F.en(M.canon).boite([u, 0.05, 0], [0.06, 0.05, 0.38], 0.01); F.en(M.acier).boite([0, 0.115, 0], [0.58, 0.018, 0.4], 0.008); for (let e = 0; e < 3; e++) for (let k = 0; k < 4 - e; k++) { const o = ((k - (3 - e) / 2) * 0.27), d = e % 2 === 0; F.en(M.poli); if (d) F.boite([o, 0.21 + e * 0.15, 0], [0.12, 0.072, 0.34 - e * 0.02], 0.02, [0.82, 0.95]); else F.boite([0, 0.21 + e * 0.15, o], [0.40, 0.072, 0.12], 0.02, [0.95, 0.82]); } }
    else if (quoi === 'servante') { F.en(M.nuit).boite([0, 0.50, 0], [0.36, 0.36, 0.21], 0.025); F.en(M.noir).boite([0, 0.875, 0], [0.38, 0.018, 0.23], 0.01); for (let k = 0; k < 4; k++) { const y = 0.25 + k * 0.165; F.en(M.blindage).boite([0, y, 0.213], [0.32, 0.068, 0.008], 0.006); F.en(M.poli).boite([0, y + 0.04, 0.232], [0.2, 0.008, 0.012], 0.004); } for (const u of [-0.28, 0.28]) for (const w of [-0.14, 0.14]) F.en(M.noir).cyl([u, 0.07, w], 0.07, 0.025, { axe: 'x' }).en(M.acier).boite([u, 0.125, w], [0.04, 0.014, 0.04], 0.005);
      F.en(M.poli).tuyau([[0.38, 0.72, -0.17], [0.46, 0.78, -0.17], [0.46, 0.78, 0.17], [0.38, 0.72, 0.17]], 0.014, { coude: 0.04 }); F.en(M.poli).cyl([-0.18, 0.91, 0.05], 0.018, 0.13, { axe: 'x' }).en(M.ambre).cyl([-0.02, 0.91, 0.05], 0.03, 0.05, { axe: 'x' }).en(M.acier).boite([0.17, 0.925, -0.06], [0.1, 0.032, 0.07], 0.01); }
    else for (const [u, y, w, a, m] of [[-0.32, 0.27, 0, 0.27, M.blindage], [0.34, 0.27, 0.05, 0.27, M.nuit], [-0.04, 0.74, 0.02, 0.2, M.blindage]]) { F.en(m).boite([u, y, w], [a * 1.12, a, a], 0.03); F.en(M.acier); for (const s of [-1, 1]) F.boite([u + s * a * 0.72, y, w], [0.024, a + 0.008, a + 0.008], 0.006); F.en(M.poli).boite([u, y + a * 0.35, w + a + 0.012], [0.06, 0.010, 0.012], 0.004); F.en(M.canon).boite([u, y - a * 0.2, w + a + 0.004], [0.09, 0.05, 0.004], 0.003); }
  });
}
export { octo };

