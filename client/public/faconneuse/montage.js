// Généré par outils/faconneuse-montage.cjs depuis la maquette : ne pas modifier à la main.
'use strict';
{
const M = window.Moteur, X = window.Exemples, DX = M.DX, DY = M.DY;
const EP = window.EPREUVE || null; // D1525 : une épreuve de l'Ordre (epreuve.js)
const fm = k => M.FAM(k), surT = k => M.surTapis(k), genDe = k => (M.F_OUTILS[k] && M.F_OUTILS[k].gen) || 1;
const nomGen = k => { const o = M.F_OUTILS[k]; return o ? o.nom + (['tapis', 'trieur', 'poubelle'].includes(k) ? '' : ' Gen. ' + o.gen) : k; };
// Coupe simple (travers, long, epaisseur) ou double (te, tl, le) : un ou deux pictos.
const AXE_R = { a: 'travers', b: 'long', c: 'epaisseur' };
// v16 : teintes des bains et des métaux (pièces en quartiers).
const T_HEX = { r: '#e5544c', g: '#4fcf72', b: '#4a8ff0', c: '#3fd3df', m: '#d45fd6', y: '#f0cf3a', w: '#eef2f7', k: '#2b313b' };
const NOM_T = M.TEINTES;
function pictoR(ctx, id, x, y, s) { if (id === 'tranche') { pictoCoupe(ctx, 'travers', x - s * .08, y, s * .9); ctx.save(); ctx.fillStyle = '#ffb547'; ctx.font = '700 ' + Math.round(s * .42) + 'px Rajdhani'; ctx.textAlign = 'center'; ctx.fillText('2', x + s * .42, y + s * .16); ctx.restore(); return; } const q = M.F_OUTILS.coupeuse4 && M.F_OUTILS.coupeuse4.reglages[id]; if (q) { pictoCoupe(ctx, AXE_R[q.axes[0]], x - s * .3, y, s * .6); pictoCoupe(ctx, AXE_R[q.axes[1]], x + s * .3, y, s * .6); return; } pictoCoupe(ctx, id, x, y, s); }
const $ = id => document.getElementById(id);
const el = (tag, cls, html) => { const e = document.createElement(tag); if (cls) e.className = cls; if (html != null) e.innerHTML = html; return e; };
const clone = o => JSON.parse(JSON.stringify(o));
const fmt = (v, d = 0) => v == null || !isFinite(v) ? '—' : v.toLocaleString('fr-FR', { minimumFractionDigits: d, maximumFractionDigits: d });
const lisse = t => 1 - Math.pow(1 - Math.min(1, Math.max(0, t)), 3);
const lerp = (a, b, t) => a + (b - a) * t;
const PLURIEL = { ...Object.fromEntries(M.F_COMMANDES.map(c => [c.id, c.nom.toLowerCase()])), vis: 'vis', plaque: 'plaques', fil: 'fils', barre: 'barres', tuyau: 'tuyaux', poutre: 'poutres', ipn: 'IPN' };
const SINGULIER = { ...Object.fromEntries(M.F_COMMANDES.map(c => [c.id, c.un.replace(/^une? /, '')])), ipn: 'IPN' };

// ───────── Mise à l'échelle 1920 × 1080 ─────────
let echelle = 1;
function ajuste() {
  // D1437 (B-FAC2) : sous 85 % de sa taille, la planche agrandit ses textes (`petit`) ; sur un écran presque carré, la
  // fiche du produit devient un volet et le reste prend sa place (`serre`).
  const serre = !!window.JEU && innerWidth / innerHeight < 1.5, L = serre ? 1580 : 1920;
  echelle = Math.min(innerWidth / L, innerHeight / 1080);
  const c = document.documentElement.classList;
  const avant = c.contains('petit');
  c.toggle('petit', echelle < .85); c.toggle('serre', serre);
  if (avant !== c.contains('petit') && $('f-plan').dataset.w) setTimeout(() => { vignette($('f-taille'), tailleAttendue); vignette($('f-plan'), planLingot); });
  $('cadre').style.transform = `translate(${(innerWidth - L * echelle) / 2}px,${(innerHeight - 1080 * echelle) / 2}px) scale(${echelle})`;
  const lp = location.hash.match(/&loupe=([\d.]+),(\d+),(\d+)/); // maquette : loupe pour les captures
  if (lp) $('cadre').style.transform = `scale(${lp[1]}) translate(${-lp[2]}px,${-lp[3]}px)`;
}
addEventListener('resize', ajuste); ajuste();
$('f-volet').onclick = () => { const v = document.documentElement.classList.toggle('volet'); $('f-volet').setAttribute('aria-expanded', v); $('f-volet').textContent = v ? 'Fermer la fiche' : 'Fiche du produit'; };
function caseSous(can, C, e) {
  const r = can.getBoundingClientRect();
  const px = (e.clientX - r.left) / r.width * can.clientWidth, py = (e.clientY - r.top) / r.height * can.clientHeight;
  if (can._ks) { const gy = (py - can._marge) / can._ky; return { x: Math.floor((px - (can._gy - gy) * can._ks) / C), y: Math.floor(gy / C) }; }
  return { x: Math.floor(px / C), y: Math.floor(can._ky ? (py - can._marge) / can._ky / C : py / C) };
}
function info(e, html) {
  const i = $('info');
  if (!html) { i.hidden = true; return; }
  const r = $('cadre').getBoundingClientRect();
  i.innerHTML = html; i.hidden = false;
  let x = (e.clientX - r.left) / echelle + 18, y = (e.clientY - r.top) / echelle + 18;
  if (x > 1600) x -= 320;
  i.style.left = x + 'px'; i.style.top = y + 'px';
}
// Mémoire de la ligne dans le navigateur (facultative).
const CLE_MEM = 'fondation.ingenierie.v27';
function lireMem() { try { return JSON.parse(localStorage.getItem(CLE_MEM)) || {}; } catch (e) { return {}; } }
function ecrireMem() {
  if (window.JEU || !FJ.lignes || !AJ.lignes) return;
  rangeF(); rangeA();
  try {
    localStorage.setItem(CLE_MEM, JSON.stringify({ nf: FJ.n, na: AJ.n, nivF: FJ.niveau, nivA: AJ.niveau, entrepot: ENTREPOT, prods: PRODS,
      equipe: FJ.equipe, f: FJ.lignes.map(l => ({ etape: l.etape ?? 2, grille: l.grille, cmd: l.cmd, entree: l.entree, sortie: l.sortie, mat: l.mat, sauve: l.sauve || null })), a: AJ.lignes.map(l => ({ plan: l.plan, sauve: l.sauve || null })) }));
  } catch (e) { /* stockage indisponible */ }
}
// ───────── Icônes d'interface ─────────
const ICO = {
  annuler: '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><path d="M5 3L2 6l3 3"/><path d="M2.5 6H10a4 4 0 0 1 0 8H7"/></svg>',
  retablir: '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><path d="M11 3l3 3-3 3"/><path d="M13.5 6H6a4 4 0 0 0 0 8h3"/></svg>',
  vider: '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"><path d="M3 4.5h10M6 4.5V3h4v1.5M4.5 4.5l.7 9h5.6l.7-9"/></svg>',
  pas: '<svg viewBox="0 0 16 16"><path d="M3 2.5v11l7-5.5z M11 2.5h2.5v11H11z" fill="currentColor"/></svg>',
  debut: '<svg viewBox="0 0 16 16"><path d="M13 2.5v11L6 8z M3 2.5h2.5v11H3z" fill="currentColor"/></svg>',
  fl: d => `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" style="transform:rotate(${d * 90}deg)"><path d="M2.5 8h10M9 4.5L12.5 8 9 11.5"/></svg>`,
  P: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M12 3v6M6 9h12M7 9l2 8h6l2-8"/></svg>',
  L: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M12 3v6M6 9h12M7 9l-2 8M17 9l2 8"/></svg>',
  E: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 7v10M3 12h15M14 8l4 4-4 4M21 7v10"/></svg>',
  T: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 7v10M21 12H7M11 8l-4 4 4 4"/></svg>',
  '+': '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M2 19h20M5 16v3M12 16v3M19 16v3M5 10h13M14 6l4 4-4 4"/></svg>',
  '-': '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M2 19h20M5 16v3M12 16v3M19 16v3M19 10H6M10 6l-4 4 4 4"/></svg>',
  cadenas: '<svg viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.6"><rect x="3" y="7" width="10" height="7" rx="1.5"/><path d="M5.5 7V5a2.5 2.5 0 0 1 5 0v2"/></svg>',
  gomme: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M6 6l12 12M18 6L6 18"/></svg>',
  main: '<svg viewBox="0 0 24 24" fill="currentColor"><path d="M5 3l14 8-6 1.6 3.6 6.4-2.6 1.4-3.6-6.4L6 18z"/></svg>',
  tourner: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M20 12a8 8 0 1 1-2.4-5.7"/><path d="M20 4v5h-5"/></svg>',
};

// ───────── Dessin : pièces ─────────
function rr(ctx, x, y, w, h, r) { ctx.beginPath(); ctx.roundRect(x, y, w, h, r); }
// v9 (essai) : caméra à 35° au-dessus du sol (presque l’isométrique). Le sol se tasse (KY), les hauteurs montent (KZ).
const KY = Math.sin(35 * Math.PI / 180), KZ = Math.cos(35 * Math.PI / 180), MARGE_F = 84;
// v11 : la caméra tourne un peu vers la droite : chaque rangée du fond glisse de KS vers la droite, on voit les flancs droits.
const KS = .12;
const sx35 = (gx, gy) => gx + (X.F.H * CF - gy) * KS;
const solZ = (ctx, z = 0) => ctx.setTransform(2, 0, -2 * KS, 2 * KY, 2 * KS * X.F.H * CF, 2 * (MARGE_F - z * KZ));
// Un bloc en cubes vu à 35° : (sx, sy) = point du sol sous son centre, à l'écran ; a le long de x, b en profondeur, c en hauteur.
// Les couches alternent un peu de teinte pour se lire ; profil 'I' = IPN (les rangées du milieu de chaque côté sont retirées).
function dessineBloc35(ctx, o, sx, sy, u, ks = KS) {
  const a = o.a, b = o.b, c = o.c || 1;
  const plein = (i, j, k) => i >= 0 && j >= 0 && k >= 0 && i < a && j < b && k < c && (o.vox ? o.vox[i + a * (j + b * k)] === '1' : !(o.profil === 'I' && (i === 0 || i === a - 1) && k > 0 && k < c - 1));
  const P = (x, y, z) => [sx + x - y * ks, sy + y * KY - z * KZ];
  const poly = (pts, fill) => { ctx.beginPath(); ctx.moveTo(...pts[0]); for (let i = 1; i < 4; i++) ctx.lineTo(...pts[i]); ctx.closePath(); ctx.fillStyle = fill; ctx.fill(); ctx.strokeStyle = 'rgba(40,58,78,.55)'; ctx.lineWidth = .7; ctx.stroke(); };
  ctx.fillStyle = 'rgba(0,0,0,.4)'; ctx.beginPath(); ctx.ellipse(sx + 4, sy + 2, a * u * .6, b * u * KY * .65, 0, 0, 7); ctx.fill();
  for (let k = 0; k < c; k++) for (let j = 0; j < b; j++) for (let i = 0; i < a; i++) {
    if (!plein(i, j, k)) continue;
    const x0 = -a * u / 2 + i * u, x1 = x0 + u, y0 = -b * u / 2 + j * u, y1 = y0 + u, z0 = k * u, z1 = z0 + u, imp = k % 2;
    if (!plein(i + 1, j, k)) poly([P(x1, y1, z0), P(x1, y0, z0), P(x1, y0, z1), P(x1, y1, z1)], imp ? '#5f7690' : '#6a819b');
    if (!plein(i, j + 1, k)) poly([P(x0, y1, z0), P(x1, y1, z0), P(x1, y1, z1), P(x0, y1, z1)], imp ? '#7d93a9' : '#8aa0b6');
    if (!plein(i, j, k + 1)) poly([P(x0, y0, z1), P(x1, y0, z1), P(x1, y1, z1), P(x0, y1, z1)], imp ? '#c3d1df' : '#dbe6f0');
  }
}
const sy35 = (gy, z = 0) => gy * KY + MARGE_F - z * KZ;
// Un bloc vu de dessus : autant de petits cubes que de huitièmes (8 = 4 × 2, 4 = 2 × 2, 2 = 2 × 1, 1 = 1).
const GRILLE_BLOC = { 8: [4, 2], 4: [2, 2], 2: [2, 1], 1: [1, 1] };
function dessineBloc(ctx, v, cx, cy, u) {
  const [nx, ny] = Array.isArray(v) ? v : GRILLE_BLOC[v] || [1, 1], w = nx * u, h = ny * u, x0 = cx - w / 2, y0 = cy - h / 2;
  ctx.fillStyle = 'rgba(0,0,0,.45)'; rr(ctx, x0 + 2, y0 + 4, w, h, 2); ctx.fill();
  for (let i = 0; i < nx; i++) for (let j = 0; j < ny; j++) {
    const x = x0 + i * u, y = y0 + j * u;
    ctx.fillStyle = '#5d7389'; ctx.fillRect(x, y, u, u);
    const g = ctx.createLinearGradient(x, y, x + u, y + u); g.addColorStop(0, '#e3ecf4'); g.addColorStop(1, '#9fb3c7');
    ctx.fillStyle = g; ctx.fillRect(x + 1, y + 1, u - 3, u - 3);
  }
  ctx.strokeStyle = '#2a3a4c'; ctx.lineWidth = 1; ctx.strokeRect(x0 + .5, y0 + .5, w - 1, h - 1);
}
function dessineVis(ctx, x, y, s) {
  ctx.save(); ctx.translate(x, y); ctx.rotate(-0.7);
  ctx.fillStyle = 'rgba(0,0,0,.4)'; ctx.fillRect(-s * .1, -s * .1, s * .26, s * .64);
  ctx.fillStyle = '#8ba0b6'; ctx.fillRect(-s * .12, -s * .16, s * .24, s * .6);
  ctx.strokeStyle = '#2d3c4f'; ctx.lineWidth = Math.max(1, s * .045);
  for (let i = 0; i < 5; i++) { const yy = -s * .1 + i * s * .1; ctx.beginPath(); ctx.moveTo(-s * .14, yy); ctx.lineTo(s * .14, yy + s * .05); ctx.stroke(); }
  ctx.fillStyle = '#8ba0b6'; ctx.beginPath(); ctx.moveTo(-s * .12, s * .44); ctx.lineTo(0, s * .58); ctx.lineTo(s * .12, s * .44); ctx.fill();
  ctx.fillStyle = '#dfe8f1'; ctx.beginPath(); ctx.ellipse(0, -s * .2, s * .28, s * .12, 0, 0, 7); ctx.fill();
  ctx.strokeStyle = '#2d3c4f'; ctx.lineWidth = Math.max(1.2, s * .05); ctx.beginPath(); ctx.moveTo(-s * .14, -s * .22); ctx.lineTo(s * .14, -s * .18); ctx.stroke();
  ctx.restore();
}
function dessineFil(ctx, x, y, s) {
  ctx.save(); ctx.translate(x, y);
  ctx.fillStyle = 'rgba(0,0,0,.4)'; ctx.beginPath(); ctx.ellipse(2, s * .1, s * .38, s * .22, 0, 0, 7); ctx.fill();
  ctx.fillStyle = '#3b2a1f'; ctx.beginPath(); ctx.ellipse(0, s * .04, s * .36, s * .21, 0, 0, 7); ctx.fill();
  for (let i = 0; i < 5; i++) {
    ctx.strokeStyle = i % 2 ? '#c97a45' : '#eea36b'; ctx.lineWidth = Math.max(1.4, s * .065);
    ctx.beginPath(); ctx.ellipse(0, s * .16 - i * s * .065, s * .33, s * .15, 0, 0, Math.PI * 2); ctx.stroke();
  }
  ctx.fillStyle = '#1a120c'; ctx.beginPath(); ctx.ellipse(0, -s * .12, s * .11, s * .05, 0, 0, 7); ctx.fill();
  ctx.restore();
}
function dessinePlaque(ctx, x, y, s, percee) {
  const w = s * .72, h = s * .72;
  ctx.fillStyle = 'rgba(0,0,0,.45)'; rr(ctx, x - w / 2 + 3, y - h / 2 + 5, w, h, 3); ctx.fill();
  ctx.fillStyle = '#56697d'; rr(ctx, x - w / 2, y - h / 2 + 3, w, h, 3); ctx.fill();
  const g = ctx.createLinearGradient(x - w / 2, y - h / 2, x + w / 2, y + h / 2); g.addColorStop(0, '#e6eef5'); g.addColorStop(.55, '#b4c4d4'); g.addColorStop(1, '#93a7bb');
  ctx.fillStyle = g; rr(ctx, x - w / 2, y - h / 2, w, h, 3); ctx.fill();
  if (percee) {
    ctx.fillStyle = '#0a1424';
    for (const [a, b] of [[-1, -1], [1, -1], [-1, 1], [1, 1]]) { ctx.beginPath(); ctx.arc(x + a * w * .3, y + b * h * .3, s * .045, 0, 7); ctx.fill(); }
    ctx.beginPath(); ctx.arc(x, y, s * .1, 0, 7); ctx.fill();
  }
}
function dessineBarre(ctx, x, y, s) {
  const w = s * .74, h = s * .22;
  ctx.fillStyle = 'rgba(0,0,0,.45)'; rr(ctx, x - w / 2 + 3, y - h / 2 + 4, w, h, 2); ctx.fill();
  const g = ctx.createLinearGradient(0, y - h / 2, 0, y + h / 2); g.addColorStop(0, '#e6eef5'); g.addColorStop(1, '#8197ad');
  ctx.fillStyle = g; rr(ctx, x - w / 2, y - h / 2, w, h, 2); ctx.fill();
}
function dessineDisque(ctx, x, y, s) {
  const R = s * .36, r = s * .29;
  ctx.save(); ctx.translate(x, y);
  ctx.fillStyle = 'rgba(0,0,0,.45)'; ctx.beginPath(); ctx.arc(3, 4, R, 0, 7); ctx.fill();
  const g = ctx.createLinearGradient(-R, -R, R, R); g.addColorStop(0, '#e6eef5'); g.addColorStop(1, '#8aa0b6');
  ctx.fillStyle = g; ctx.beginPath();
  for (let i = 0; i < 24; i++) { const a = i * Math.PI / 12, q = i % 2 ? r : R; ctx.lineTo(Math.cos(a - .1) * q, Math.sin(a - .1) * q); ctx.lineTo(Math.cos(a + .1) * q, Math.sin(a + .1) * q); }
  ctx.closePath(); ctx.fill();
  ctx.strokeStyle = 'rgba(42,58,76,.7)'; ctx.lineWidth = 1; ctx.beginPath(); ctx.arc(0, 0, r * .62, 0, 7); ctx.stroke();
  ctx.fillStyle = '#0a1424'; ctx.beginPath(); ctx.arc(0, 0, s * .08, 0, 7); ctx.fill();
  ctx.restore();
}
function dessineTuyau(ctx, x, y, s) {
  const w = s * .74, h = s * .3;
  ctx.fillStyle = 'rgba(0,0,0,.45)'; rr(ctx, x - w / 2 + 3, y - h / 2 + 4, w, h, h / 2); ctx.fill();
  const g = ctx.createLinearGradient(0, y - h / 2, 0, y + h / 2); g.addColorStop(0, '#9fb3c7'); g.addColorStop(.35, '#eef4f9'); g.addColorStop(1, '#6f859b');
  ctx.fillStyle = g; ctx.fillRect(x - w / 2, y - h / 2, w, h);
  ctx.fillStyle = '#b9c9d8'; ctx.beginPath(); ctx.ellipse(x + w / 2, y, h * .3, h / 2, 0, 0, 7); ctx.fill();
  ctx.fillStyle = '#0a1424'; ctx.beginPath(); ctx.ellipse(x + w / 2, y, h * .17, h * .32, 0, 0, 7); ctx.fill();
}
function dessinePoutre(ctx, x, y, s) {
  const w = s * .8, e = s * .1, h = s * .36;
  ctx.fillStyle = 'rgba(0,0,0,.45)'; ctx.fillRect(x - w / 2 + 3, y - h / 2 + 4, w, h);
  const g = ctx.createLinearGradient(0, y - h / 2, 0, y + h / 2); g.addColorStop(0, '#e6eef5'); g.addColorStop(1, '#8197ad');
  ctx.fillStyle = g; ctx.fillRect(x - w / 2, y - h / 2, w, e); ctx.fillRect(x - w / 2, y + h / 2 - e, w, e);
  ctx.fillStyle = '#7d93a9'; ctx.fillRect(x - w / 2, y - h / 2 + e, w, h - 2 * e);
  ctx.fillStyle = '#c4d3e1'; ctx.fillRect(x - w / 2, y - e * .4, w, e * .8);
  ctx.fillStyle = '#e6eef5'; ctx.fillRect(x + w / 2 - e * .5, y - h / 2, e * .5, h);
}
function dessineFixation(ctx, x, y, s) { // une vis dans son écrou
  ctx.save(); ctx.translate(x, y);
  ctx.fillStyle = 'rgba(0,0,0,.45)'; ctx.beginPath(); for (let i = 0; i < 6; i++) ctx.lineTo(Math.cos(i * Math.PI / 3) * s * .3 + 3, Math.sin(i * Math.PI / 3) * s * .3 + 4); ctx.fill();
  const g = ctx.createLinearGradient(-s * .3, -s * .3, s * .3, s * .3); g.addColorStop(0, '#e6eef5'); g.addColorStop(1, '#7d93a9');
  ctx.fillStyle = g; ctx.beginPath(); for (let i = 0; i < 6; i++) ctx.lineTo(Math.cos(i * Math.PI / 3) * s * .3, Math.sin(i * Math.PI / 3) * s * .3); ctx.closePath(); ctx.fill();
  ctx.strokeStyle = 'rgba(42,58,76,.8)'; ctx.lineWidth = 1; ctx.stroke();
  ctx.fillStyle = '#9fb3c7'; ctx.beginPath(); ctx.arc(0, 0, s * .14, 0, 7); ctx.fill(); ctx.strokeStyle = '#41556b'; ctx.beginPath(); ctx.moveTo(-s * .09, 0); ctx.lineTo(s * .09, 0); ctx.stroke();
  ctx.restore();
}
function dessineCircuit(ctx, x, y, s) { // carte verte, pistes de cuivre, une puce
  const w = s * .7, h = s * .5;
  ctx.fillStyle = 'rgba(0,0,0,.45)'; rr(ctx, x - w / 2 + 3, y - h / 2 + 4, w, h, 3); ctx.fill();
  ctx.fillStyle = '#1f7a4d'; rr(ctx, x - w / 2, y - h / 2, w, h, 3); ctx.fill();
  ctx.strokeStyle = '#eca672'; ctx.lineWidth = Math.max(1, s * .03);
  for (const k of [-.3, 0, .3]) { ctx.beginPath(); ctx.moveTo(x - w / 2, y + k * h); ctx.lineTo(x - w * .1, y + k * h); ctx.lineTo(x, y + k * h * .4); ctx.stroke(); }
  ctx.fillStyle = '#0c1520'; ctx.fillRect(x - w * .02, y - h * .25, w * .36, h * .5);
  ctx.fillStyle = '#43d1ff'; ctx.fillRect(x + w * .12, y - h * .06, w * .06, h * .12);
}
// D1632 : les pièces que la maquette ne dessine pas (moteur, capteur, composite…) prennent leur photo du jeu.
function dessinePhoto(ctx, im, x, y, s) {
  const w = s * .74, g = x - w / 2, h = y - w / 2;
  ctx.fillStyle = 'rgba(0,0,0,.45)'; rr(ctx, g + 3, h + 5, w, w, s * .09); ctx.fill();
  ctx.save(); rr(ctx, g, h, w, w, s * .09); ctx.fillStyle = '#1b3046'; ctx.fill(); ctx.clip();
  if (im.complete && im.naturalWidth) { const c = Math.min(im.naturalWidth, im.naturalHeight); ctx.drawImage(im, (im.naturalWidth - c) / 2, (im.naturalHeight - c) / 2, c, c, g, h, w, w); }
  ctx.restore(); ctx.strokeStyle = '#a9c4dc'; ctx.lineWidth = 1.4; rr(ctx, g, h, w, w, s * .09); ctx.stroke();
}
function dessinePiece(ctx, t, x, y, s) {
  if (t === 'fixation') return dessineFixation(ctx, x, y, s);
  if (t === 'circuit') return dessineCircuit(ctx, x, y, s);
  if (PHOTOS[t]) return dessinePhoto(ctx, PHOTOS[t], x, y, s);
  if (M.A_PRODUITS[t] && !M.F_COMMANDES.some(c => c.id === t)) { // un assemblage repris comme pièce
    const w = s * .66; ctx.fillStyle = 'rgba(0,0,0,.45)'; rr(ctx, x - w / 2 + 3, y - w / 2 + 4, w, w, 4); ctx.fill();
    ctx.fillStyle = '#2a4a6b'; rr(ctx, x - w / 2, y - w / 2, w, w, 4); ctx.fill(); ctx.strokeStyle = '#8fb3d1'; ctx.lineWidth = 1.2; ctx.stroke();
    ctx.fillStyle = '#e8f3ff'; ctx.font = `700 ${Math.round(s * .26)}px 'Exo 2',sans-serif`; ctx.textAlign = 'center'; ctx.textBaseline = 'middle'; ctx.fillText(M.A_PRODUITS[t].nom.charAt(0), x, y + 1); ctx.textBaseline = 'alphabetic'; return;
  }
  { const c = cmdDe(t); if (c) return dessineCmd(ctx, c, x, y + s * .18, s * .34); }
  if (t === 'disque') return dessineDisque(ctx, x, y, s);
  if (t === 'tuyau') return dessineTuyau(ctx, x, y, s);
  if (t === 'poutre') return dessinePoutre(ctx, x, y, s);
  if (t === 'ipn') return dessineBloc35(ctx, { a: 4, b: 4, c: 4, profil: 'I' }, x, y + s * .3, s * .14);
  if (t === 'vis') dessineVis(ctx, x, y, s * .8);
  else if (t === 'fil') dessineFil(ctx, x, y, s * .85);
  else if (t === 'plaque') dessinePlaque(ctx, x, y, s, false);
  else if (t === 'plaque_percee') dessinePlaque(ctx, x, y, s, true);
  else if (t === 'barre') dessineBarre(ctx, x, y, s);
}
const CUIVRE = 'sepia(1) saturate(2.6) hue-rotate(-18deg) brightness(1.05)';
// D1609 : l'alliage, rosé comme la téidite.
const TEINTES = { cuivre: CUIVRE, alliage: 'sepia(1) saturate(1.9) hue-rotate(285deg) brightness(.98)' };
const deMat = (m) => (m === 'alliage' ? 'd’alliage' : 'de ' + (m || 'fer'));
// v18 : une pièce posée sur son plateau (D386). Le plateau suit le moule de départ : un rectangle pour le lingot (4 × 2 cases),
// sinon un rond, un carré, une étoile ou un moulin, en 8 secteurs. (sx, sy) = point du sol sous le centre du plateau ;
// R règle la taille ; vue 'iso' (35°) ou 'dessus' ; mat = métal ; pl = moule de départ ;
// fx = animation : rot (tour), off(z, i) → [dx, dy, dz] (en cases, étages), alpha(z, i), dzG (étages), peint, chaud, sansPlateau.
const METAL = { fer: '#d3dfeb', cuivre: '#eca672' };
// v22 (D392) : « forme unique » : chaque pièce d'un seul bloc, sans les arêtes de ses cubes (bouton de la barre, touche [F]).
let VUE_UNIE = (() => { try { return localStorage.getItem('fondation.ingenierie.uni') === '1'; } catch (e) { return false; } })();
const melHex = (h, f) => { const n = parseInt(h.slice(1), 16), c = [n >> 16, (n >> 8) & 255, n & 255].map(v => Math.round(f > 1 ? v + (255 - v) * (f - 1) : v * f)); return 'rgb(' + c.join(',') + ')'; };
const rgbHex = h => { const n = parseInt(h.slice(1), 16); return [n >> 16, (n >> 8) & 255, n & 255]; };
const mixHex = (a, b, t) => { const A = rgbHex(a), B = rgbHex(b); return '#' + A.map((v, i) => Math.round(v + (B[i] - v) * t).toString(16).padStart(2, '0')).join(''); };
// contour d'un secteur (8 par étage, depuis le nord, sens horaire) selon sa forme : rond, carré, étoile, moulin
const RAYON = { C: () => .96, R: (s, i) => { const a = (i + s) * Math.PI / 4; return .8 / Math.max(Math.abs(Math.sin(a)), Math.abs(Math.cos(a))); }, S: s => 1 - .58 * Math.abs(2 * s - 1), W: s => 1 - .58 * s };
const ECH = { C: 7, R: 2, S: 3, W: 2 };
function arcSecteur(t, i, k = 1) { const f = RAYON[t] || RAYON.C, n = ECH[t] || 7, pts = []; for (let j = 0; j < n; j++) { const s = j / (n - 1), a = (i + s) * Math.PI / 4, r = f(s, i) * k; pts.push([r * Math.sin(a), -r * Math.cos(a)]); } return pts; }
function couleurCase(p, mat, z, nz, fx) {
  let h, a = 1;
  if (p.t === 'P') h = '#8e9eb1';
  else if (p.t === 'c') { h = mixHex(T_HEX[p.c] || '#9fd8ff', '#ffffff', .3); a = .8; }
  else h = p.c && p.c !== 'u' && T_HEX[p.c] ? T_HEX[p.c] : METAL[mat] || METAL.fer;
  if (fx && fx.peint && p.t !== 'P' && p.t !== 'c' && (fx.peint.tout || z === nz - 1) && T_HEX[fx.peint.t]) h = mixHex(h, T_HEX[fx.peint.t], fx.peint.a);
  if (fx && fx.chaud && p.t !== 'P' && p.t !== 'c') h = mixHex(h, '#ff7a2a', Math.min(1, fx.chaud) * .8);
  return [h, a];
}
function dessineForme(ctx, f, sx, sy, R, vue = 'iso', plateau = true, mat = 'fer', pl = 'lingot', fx = null) {
  const mo = M.MOULES[pl] || M.MOULES.lingot, rond = mo.g === 'rond', iso = vue === 'iso';
  const ks = iso ? KS : 0, ky = iso ? KY : 1, kz = iso ? KZ : 0, u = R * .4, Rr = R * 1.25, hz = rond ? R * .36 : u;
  const rot = (fx && fx.rot) || 0, cr = Math.cos(rot), sr = Math.sin(rot), dzG = ((fx && fx.dzG) || 0) * hz, ga = ctx.globalAlpha;
  const P = (x, y, z) => { const X = x * cr - y * sr, Y = x * sr + y * cr; return [sx + X - Y * ks, sy + Y * ky - z * kz]; };
  const chemin = (pts, z) => { ctx.beginPath(); pts.forEach(([x, y], n) => { const q = P(x, y, z); if (n) ctx.lineTo(q[0], q[1]); else ctx.moveTo(q[0], q[1]); }); ctx.closePath(); };
  const aire = q => { let A = 0; for (let n = 0; n < q.length; n++) { const a = q[n], b = q[(n + 1) % q.length]; A += a[0] * b[1] - b[0] * a[1]; } return A; };
  // murs visibles d'un prisme (contour au sol dans le sens horaire), ombrés selon leur orientation
  const murs = (pts, z0, z1, h, cache, uni) => {
    for (let n = 0; n < pts.length; n++) {
      if (cache && cache(n)) continue;
      const a = pts[n], b = pts[(n + 1) % pts.length], q = [P(a[0], a[1], z0), P(b[0], b[1], z0), P(b[0], b[1], z1), P(a[0], a[1], z1)];
      if (aire(q) <= .3) continue;
      const ex = b[0] - a[0], ey = b[1] - a[1], L = Math.hypot(ex, ey) || 1, nx = ey / L, ny = -ex / L, NX = nx * cr - ny * sr, NY = nx * sr + ny * cr;
      ctx.beginPath(); ctx.moveTo(q[0][0], q[0][1]); ctx.lineTo(q[1][0], q[1][1]); ctx.lineTo(q[2][0], q[2][1]); ctx.lineTo(q[3][0], q[3][1]); ctx.closePath();
      ctx.fillStyle = melHex(h, Math.max(.36, Math.min(.92, .6 + .24 * NY - .08 * NX))); ctx.fill();
      if (uni) { ctx.save(); ctx.strokeStyle = ctx.fillStyle; ctx.stroke(); ctx.restore(); } else ctx.stroke();
    }
  };
  const ph = iso ? Math.max(2, R * .18) : 0;
  ctx.save();
  // le plateau, à la forme du moule de départ
  let bord;
  if (rond) { bord = []; for (let i = 0; i < 8; i++) bord.push(...arcSecteur(mo.t, i, Rr).slice(0, -1)); bord = bord.map(([x, y]) => { const L = Math.hypot(x, y) || 1; return [x * 1.1 + x / L * Rr * .07, y * 1.1 + y / L * Rr * .07]; }); }
  else { const a = -M.NC / 2 * u - u * .26, b = -M.NR / 2 * u - u * .26, c2 = -a, d = -b, r = u * .45; bord = []; for (const [cx, cy, a0] of [[c2 - r, b + r, -Math.PI / 2], [c2 - r, d - r, 0], [a + r, d - r, Math.PI / 2], [a + r, b + r, Math.PI]]) for (let k = 0; k <= 4; k++) { const t = a0 + k / 4 * Math.PI / 2; bord.push([cx + Math.cos(t) * r, cy + Math.sin(t) * r]); } }
  const plat = (ox, oy) => {
    const B = bord.map(([x, y]) => [x + ox * u, y + oy * u]);
    ctx.fillStyle = 'rgba(0,0,0,.35)'; ctx.save(); ctx.translate(3, 2); chemin(B, 0); ctx.fill(); ctx.restore();
    ctx.lineWidth = .6; ctx.strokeStyle = 'rgba(10,18,28,.6)';
    if (ph) murs(B, 0, ph, '#3a5272');
    chemin(B, ph); ctx.fillStyle = '#243549'; ctx.fill();
    chemin(B.map(([x, y]) => [ox * u + (x - ox * u) * .9, oy * u + (y - oy * u) * .9]), ph); ctx.lineWidth = Math.max(1.2, R * .1); ctx.strokeStyle = '#4f6886'; ctx.stroke();
    chemin(B, ph); ctx.lineWidth = Math.max(.6, R * .04); ctx.strokeStyle = 'rgba(160,200,240,.45)'; ctx.stroke();
  };
  if (plateau) {
    plat(0, 0);
    if (fx && fx.plat2) { ctx.globalAlpha = ga * fx.plat2[2]; plat(fx.plat2[0], fx.plat2[1]); ctx.globalAlpha = ga; }
    if (!iso) { const Y = rond ? Rr * 1.15 : u * 1.35; ctx.strokeStyle = 'rgba(255,181,71,.4)'; ctx.setLineDash([3, 3]); ctx.lineWidth = 1; ctx.beginPath(); ctx.moveTo(...P(0, -Y, 0)); ctx.lineTo(...P(0, Y, 0)); ctx.stroke(); ctx.setLineDash([]); }
  }
  if (fx && fx.chaud > 0 && iso) { const [gx, gy] = P(0, 0, ph + hz), g = ctx.createRadialGradient(gx, gy, 0, gx, gy, R * 2); g.addColorStop(0, 'rgba(255,140,60,' + (.45 * fx.chaud) + ')'); g.addColorStop(1, 'rgba(255,140,60,0)'); ctx.save(); ctx.globalCompositeOperation = 'lighter'; ctx.fillStyle = g; ctx.beginPath(); ctx.arc(gx, gy, R * 2, 0, 7); ctx.fill(); ctx.restore(); }
  // les cases
  const off = (z, i) => (fx && fx.off && fx.off(z, i)) || [0, 0, 0], al = (z, i) => (fx && fx.alpha ? fx.alpha(z, i) : 1);
  const cell = [];
  f.forEach((l, z) => l.forEach((p, i) => {
    if (!p) return;
    const [ox, oy, oz] = off(z, i); let pts;
    if (rond) {
      if (p.t === 'P') { const a = (i + .5) * Math.PI / 4, cx = Math.sin(a) * Rr * .58, cy = -Math.cos(a) * Rr * .58; pts = []; for (let k = 0; k < 10; k++) { const b = k / 10 * Math.PI * 2; pts.push([cx + Math.cos(b) * Rr * .15, cy + Math.sin(b) * Rr * .15]); } }
      else pts = [[0, 0], ...arcSecteur(p.t === 'c' ? mo.t : p.t, i, Rr)];
    } else { const c = i % M.NC, r = (i / M.NC) | 0, X0 = (c - M.NC / 2) * u, Y0 = (r - M.NR / 2) * u, e = p.t === 'P' ? u * .32 : 0; pts = [[X0 + e, Y0 + e], [X0 + u - e, Y0 + e], [X0 + u - e, Y0 + u - e], [X0 + e, Y0 + u - e]]; }
    pts = pts.map(([x, y]) => [x + ox * u, y + oy * u]);
    let mx = 0, my = 0; pts.forEach(q => { mx += q[0]; my += q[1]; }); mx /= pts.length; my /= pts.length;
    cell.push({ z, i, p, pts, o: [ox, oy, oz], cle: (z + oz) * 1e4 + (mx * sr + my * cr) + (mx * cr - my * sr) * .01 });
  }));
  cell.sort((a, b) => a.cle - b.cle);
  const meme = (q, z, j) => { const r = f[z] && f[z][j]; if (!r || r.t === 'P' || q.p.t === 'P') return false; const o2 = off(z, j); return o2[0] === q.o[0] && o2[1] === q.o[1] && o2[2] === q.o[2] && al(z, j) === al(q.z, q.i); };
  const cache = q => n => {
    if (q.p.t === 'P') return false;
    if (rond) { if (n === 0) return q.p.t !== 'W' && meme(q, q.z, (q.i + 7) % 8); if (n === q.pts.length - 1) return meme(q, q.z, (q.i + 1) % 8); return false; }
    const c = q.i % M.NC, r = (q.i / M.NC) | 0, v = [[c, r - 1], [c + 1, r], [c, r + 1], [c - 1, r]][n];
    return v[0] >= 0 && v[0] < M.NC && v[1] >= 0 && v[1] < M.NR && meme(q, q.z, v[1] * M.NC + v[0]);
  };
  ctx.lineWidth = .6; ctx.strokeStyle = 'rgba(16,26,38,.55)';
  for (const q of cell) {
    const [h, a0] = couleurCase(q.p, mat, q.z, f.length, fx), z0 = ph + dzG + (q.z + q.o[2]) * hz, z1 = z0 + hz;
    ctx.globalAlpha = ga * a0 * al(q.z, q.i);
    const uni = VUE_UNIE && q.p.t !== 'P', cq = cache(q);
    if (iso) murs(q.pts, z0, z1, h, cq, uni);
    const dessus = q.p.t === 'P' || !meme(q, q.z + 1, q.i);
    if ((dessus || !iso) && uni) { // une seule forme : on ne trace que le bord de la pièce
      chemin(q.pts, z1); ctx.fillStyle = h; ctx.fill(); ctx.save(); ctx.strokeStyle = h; ctx.stroke(); ctx.restore();
      ctx.beginPath(); q.pts.forEach((a, n) => { if (cq(n)) return; const b = q.pts[(n + 1) % q.pts.length], A = P(a[0], a[1], z1), B = P(b[0], b[1], z1); ctx.moveTo(A[0], A[1]); ctx.lineTo(B[0], B[1]); }); ctx.stroke();
    }
    else if (dessus || !iso) { chemin(q.pts, z1); ctx.fillStyle = h; ctx.fill(); ctx.stroke(); if (q.p.t === 'c') { ctx.strokeStyle = 'rgba(255,255,255,.55)'; ctx.stroke(); ctx.strokeStyle = 'rgba(16,26,38,.55)'; } }
  }
  ctx.globalAlpha = ga;
  if (!iso) { // vue de dessus : combien d'étages sous chaque case
    ctx.font = '700 ' + Math.max(8, Math.round(R * .32)) + 'px Rajdhani'; ctx.textAlign = 'center'; ctx.fillStyle = '#0b1828';
    for (let i = 0; i < (f[0] ? f[0].length : 0); i++) { let n = 0; f.forEach(l => { if (l[i] && l[i].t !== 'P') n++; }); if (n < 2) continue; const q = cell.filter(c => c.i === i).pop(); if (!q) continue; let mx = 0, my = 0; q.pts.forEach(p => { mx += p[0]; my += p[1]; }); mx /= q.pts.length; my /= q.pts.length; if (rond) { mx *= 1.25; my *= 1.25; } const [X, Y] = P(mx, my, 0); ctx.fillText(n, X, Y + R * .12); }
  }
  ctx.restore();
}
// Une pièce attendue, posée au milieu de son plateau pour l'affichage.
const auMilieu = f => { const B = M.boite(f); return M.decaler(M.normale(f), Math.floor((M.NC - B.a) / 2), Math.floor((M.NR - B.b) / 2)); };
const cmdDe = id => M.F_COMMANDES.find(q => q.id === id);
const formeAff = c => c.g === 'rect' ? auMilieu(M.lire(c.code)) : M.lire(c.code);
const formeCmd = id => { const c = cmdDe(id); return c ? formeAff(c) : null; };
function dessineCmd(ctx, c, x, y, R, vue = 'iso') { return dessineForme(ctx, formeAff(c), x, y, R, vue, true, c.matieres[0], c.moule); }
const codeHtml = code => '<code class="code-f">' + code + '</code>';
// v9 : objet de la Façonneuse à 35° ; (sx, sy) = point du sol sous lui, à l'écran.
function dessineObjetF35(ctx, o, sx, sy, C, fx) {
  if (o.f) return dessineForme(ctx, o.f, sx, sy, C * .25, 'iso', !(fx && fx.sansPlateau), o.m, o.pl, fx);
  if (TEINTES[o.m]) { ctx.save(); ctx.filter = TEINTES[o.m]; }
  if (!o.p || o.p === 'ipn') dessineBloc35(ctx, o, sx, sy, C * .16);
  else if (o.p === 'vis') dessineVis(ctx, sx, sy - 8, C * .6);
  else if (o.p === 'fil') dessineFil(ctx, sx, sy - 6, C * .58);
  else if (o.p === 'plaque') dessinePlaque(ctx, sx, sy - 6, C * .58, false);
  else dessinePiece(ctx, o.p, sx, sy - 8, C * .64);
  if (TEINTES[o.m]) ctx.restore();
}
function dessineObjetF(ctx, o, x, y, C) {
  if (o.f) return dessineForme(ctx, o.f, x, y, C * .22, 'dessus', true, o.m, o.pl);
  if (TEINTES[o.m]) { ctx.save(); ctx.filter = TEINTES[o.m]; }
  if (o.p === 'vis') dessineVis(ctx, x, y, C * .62);
  else if (o.p === 'fil') dessineFil(ctx, x, y, C * .6);
  else if (o.p === 'plaque') dessinePlaque(ctx, x, y, C * .62, false);
  else if (o.p) dessinePiece(ctx, o.p, x, y, C * .66);
  else dessineBloc(ctx, [o.a, o.b], x, y, C * .15);
  if (TEINTES[o.m]) ctx.restore();
}
function dessineEntreeF(ctx, e, C, mat) {
  marque(ctx, e.x, e.y, C, 'rgba(67,209,255,1)', 'ENTRÉE');
  flecheSortie(ctx, e.x * C + C / 2, e.y * C + C / 2, e.d, C / 2 - 6, '#43d1ff');
  if (C >= 40) { ctx.save(); ctx.font = "600 11px 'Exo 2'"; ctx.textAlign = 'center'; ctx.fillStyle = mat === 'cuivre' ? '#f0a070' : mat === 'alliage' ? '#f0a5c0' : '#c9dbef'; ctx.fillText(mat, e.x * C + C / 2, e.y * C + C - 9); ctx.restore(); }
}

// ───────── Dessin : machines ─────────
// Couleur propre à chaque machine : bande sur le flanc, lueur quand elle travaille, étincelles.
const TEINTE = { remplisseuse: '#f0965a', dedoubleuse: '#6fd3ff', tourneuse: '#b48cff', tenonneuse: '#c8e05a', peintre: '#ff6fa8', bain: '#43d1ff', aiguilleur: '#ffb547', coupeuse: '#ffb547', jointeuse: '#6fb7ff', dedoubleuse: '#b48cff', empileuse: '#6fb7ff', fraiseuse: '#ff6fa8', poubelle: '#9aa7b4', tronconneuse: '#ffb547', refendeuse: '#c8e05a', presse: '#43d1ff', trefile: '#f0965a', formeuse: '#5fe0a0', perceuse: '#d27be4', soudeuse: '#ff8a4c', visseuse: '#7fd8ff' };
TEINTE.trieur = '#5fe0a0'; for (const k in window.Moteur.F_OUTILS) { const f = window.Moteur.F_OUTILS[k].fam; if (TEINTE[k] == null && TEINTE[f] != null) TEINTE[k] = TEINTE[f]; }
const teinte = (hex, a) => { const n = parseInt(hex.slice(1), 16); return `rgba(${n >> 16},${(n >> 8) & 255},${n & 255},${a})`; };
// Machine en relief : dessus éclairé, flanc sombre avec sa bande de couleur, voyant de marche.
function boitier(ctx, x, y, w, h, actif, col = '#43d1ff') {
  const p = Math.max(4, Math.round(h * .11));
  ctx.save();
  ctx.fillStyle = 'rgba(0,0,0,.55)'; rr(ctx, x + 3, y + 6, w, h, 7); ctx.fill();
  if (actif) { ctx.shadowColor = col; ctx.shadowBlur = 20; }
  ctx.fillStyle = '#071220'; rr(ctx, x, y, w, h, 7); ctx.fill();
  ctx.shadowBlur = 0;
  const g = ctx.createLinearGradient(0, y, 0, y + h - p); g.addColorStop(0, actif ? '#275c84' : '#1c3d5c'); g.addColorStop(1, actif ? '#133656' : '#0e233a');
  ctx.fillStyle = g; rr(ctx, x, y, w, h - p, 7); ctx.fill();
  ctx.strokeStyle = actif ? col : 'rgba(120,190,255,.42)'; ctx.lineWidth = 1.5; rr(ctx, x + .75, y + .75, w - 1.5, h - p - 1.5, 6.5); ctx.stroke();
  ctx.fillStyle = 'rgba(190,225,255,.16)'; ctx.fillRect(x + 7, y + 2.5, w - 14, 1.5);
  ctx.fillStyle = teinte(col, actif ? .95 : .5); ctx.fillRect(x + 9, y + h - p + 1.5, w - 18, Math.max(1.5, p * .38));
  if (actif) { ctx.shadowColor = '#5fe0a0'; ctx.shadowBlur = 8; }
  ctx.fillStyle = actif ? '#5fe0a0' : 'rgba(157,185,216,.35)'; ctx.beginPath(); ctx.arc(x + w - 8.5, y + 8.5, 2.4, 0, 7); ctx.fill();
  ctx.restore();
}
// v10 : la Coupeuse montre son sens de coupe ; la Jointeuse, dessus ou à côté.
function pictoCoupe(ctx, r, cx, cy, s) {
  ctx.save(); ctx.translate(cx, cy); ctx.lineWidth = Math.max(1.4, s * .07); ctx.lineCap = 'round'; ctx.lineJoin = 'round';
  const c1 = '#e8f3ff', c2 = '#ffb547';
  if (r === 'epaisseur') {
    ctx.strokeStyle = c1; rr(ctx, -s * .42, -s * .3, s * .84, s * .22, s * .04); ctx.stroke(); rr(ctx, -s * .42, s * .08, s * .84, s * .22, s * .04); ctx.stroke();
    ctx.strokeStyle = c2; ctx.beginPath(); ctx.moveTo(-s * .52, -s * .01); ctx.lineTo(s * .52, -s * .01); ctx.stroke();
  } else {
    ctx.strokeStyle = c1; rr(ctx, -s * .46, -s * .22, s * .92, s * .44, s * .04); ctx.stroke();
    ctx.strokeStyle = c2; ctx.setLineDash([s * .09, s * .07]); ctx.beginPath();
    if (r === 'long') { ctx.moveTo(-s * .58, 0); ctx.lineTo(s * .58, 0); } else { ctx.moveTo(0, -s * .38); ctx.lineTo(0, s * .38); }
    ctx.stroke(); ctx.setLineDash([]);
  }
  ctx.restore();
}
function lame(ctx, cx, cy, s, a) {
  ctx.save(); ctx.translate(cx, cy); ctx.rotate(a); ctx.lineWidth = Math.max(1.4, s * .07); ctx.lineCap = 'round'; ctx.strokeStyle = '#e8f3ff';
  ctx.beginPath(); ctx.arc(0, 0, s * .3, 0, 7); ctx.stroke();
  for (let i = 0; i < 10; i++) { const b = i * Math.PI / 5; ctx.beginPath(); ctx.moveTo(Math.cos(b) * s * .3, Math.sin(b) * s * .3); ctx.lineTo(Math.cos(b + .32) * s * .42, Math.sin(b + .32) * s * .42); ctx.stroke(); }
  ctx.fillStyle = '#ffb547'; ctx.beginPath(); ctx.arc(0, 0, s * .08, 0, 7); ctx.fill();
  ctx.restore();
}
// v18 : chaque machine a plusieurs réglages ; VIS donne le geste dessiné (picto, dessus, superstructure).
function VIS(k, r) {
  const o = M.F_OUTILS[k]; if (!o) return k;
  if (o.reglages && !o.reglages[r]) r = Object.keys(o.reglages)[0];
  switch (fm(k)) {
    case 'coupeuse': return k === 'coupeuse' ? (r === 'nord' ? 'rogneN' : 'rogneE') : r === 'ns' ? 'coupeNS' : r === 'echange' ? 'echange' : 'coupeOE';
    case 'tourneuse': return r === 'centre' ? 'centre' : 'tourne';
    case 'empileuse': return r === 'empiler' ? 'empile' : r === 'tenons' ? 'tenons' : r === 'marier' ? 'marie' : r === 'marier_l' ? 'marieL' : 'depile';
    case 'presse': return 'presse';
    case 'peintre': return r === 'email' ? 'email' : 'peint';
    case 'aiguilleur': return r === 'trier' ? 'tri' : 'aig';
    case 'formeuse': return 'forme';
  }
  return k;
}
function pictoV16(ctx, k, cx, cy, s, r) {
  const o = M.F_OUTILS[k]; if (!o || fm(k) === 'tapis' || fm(k) === 'aiguilleur' || k === 'poubelle') return false;
  if (o.reglages && !o.reglages[r]) r = Object.keys(o.reglages)[0];
  const v = VIS(k, r), c1 = '#e8f3ff', c2 = '#ffb547', lw = Math.max(1.4, s * .07);
  ctx.save(); ctx.translate(cx, cy); ctx.lineWidth = lw; ctx.lineCap = 'round'; ctx.lineJoin = 'round';
  const carre = (x, y, w, h, col) => { ctx.strokeStyle = col; rr(ctx, x, y, w, h, s * .04); ctx.stroke(); };
  const croix = (x0, y0, x1, y1) => { ctx.strokeStyle = '#ff7b6b'; ctx.beginPath(); ctx.moveTo(x0, y0); ctx.lineTo(x1, y1); ctx.moveTo(x1, y0); ctx.lineTo(x0, y1); ctx.stroke(); };
  if (v === 'rogneE') { carre(-s * .36, -s * .3, s * .72, s * .6, c1); ctx.fillStyle = 'rgba(255,95,95,.35)'; ctx.fillRect(-s * .36, -s * .3, s * .36, s * .6); croix(-s * .3, -s * .22, -s * .06, s * .22); }
  else if (v === 'rogneN') { carre(-s * .36, -s * .3, s * .72, s * .6, c1); ctx.fillStyle = 'rgba(255,95,95,.35)'; ctx.fillRect(-s * .36, 0, s * .72, s * .3); croix(-s * .16, s * .04, s * .16, s * .26); }
  else if (v === 'coupeOE') { carre(-s * .44, -s * .28, s * .38, s * .56, c1); carre(s * .06, -s * .28, s * .38, s * .56, c1); ctx.strokeStyle = c2; ctx.setLineDash([s * .07, s * .06]); ctx.beginPath(); ctx.moveTo(0, -s * .42); ctx.lineTo(0, s * .42); ctx.stroke(); ctx.setLineDash([]); }
  else if (v === 'coupeNS') { carre(-s * .44, -s * .36, s * .88, s * .3, c1); carre(-s * .44, s * .06, s * .88, s * .3, c1); ctx.strokeStyle = c2; ctx.setLineDash([s * .07, s * .06]); ctx.beginPath(); ctx.moveTo(-s * .5, -s * .01); ctx.lineTo(s * .5, -s * .01); ctx.stroke(); ctx.setLineDash([]); }
  else if (v === 'echange') { carre(-s * .44, -s * .34, s * .34, s * .26, c1); carre(-s * .44, s * .08, s * .34, s * .26, c1); ctx.strokeStyle = c2; ctx.beginPath(); ctx.moveTo(-s * .02, -s * .2); ctx.lineTo(s * .38, s * .2); ctx.moveTo(-s * .02, s * .2); ctx.lineTo(s * .38, -s * .2); ctx.stroke(); }
  else if (v === 'depile') { ctx.save(); ctx.transform(1, 0, -.35, .6, 0, 0); carre(-s * .34, -s * .55, s * .72, s * .4, c1); carre(-s * .34, s * .1, s * .72, s * .4, c1); ctx.restore(); ctx.strokeStyle = c2; ctx.beginPath(); ctx.moveTo(-s * .46, -s * .02); ctx.lineTo(s * .46, -s * .02); ctx.stroke(); ctx.fillStyle = c2; ctx.beginPath(); ctx.moveTo(s * .3, -s * .12); ctx.lineTo(s * .48, -s * .02); ctx.lineTo(s * .3, s * .08); ctx.fill(); }
  else if (v === 'empile') { carre(-s * .3, s * .06, s * .6, s * .26, c1); carre(-s * .3, -s * .38, s * .6, s * .26, c2); ctx.strokeStyle = c2; ctx.beginPath(); ctx.moveTo(0, -s * .1); ctx.lineTo(0, s * .02); ctx.moveTo(-s * .07, -s * .04); ctx.lineTo(0, s * .03); ctx.lineTo(s * .07, -s * .04); ctx.stroke(); }
  else if (v === 'centre') { carre(-s * .12, -s * .2, s * .24, s * .4, c1); ctx.strokeStyle = c2; ctx.beginPath(); ctx.moveTo(-s * .48, 0); ctx.lineTo(-s * .2, 0); ctx.moveTo(-s * .3, -s * .1); ctx.lineTo(-s * .2, 0); ctx.lineTo(-s * .3, s * .1); ctx.moveTo(s * .48, 0); ctx.lineTo(s * .2, 0); ctx.moveTo(s * .3, -s * .1); ctx.lineTo(s * .2, 0); ctx.lineTo(s * .3, s * .1); ctx.stroke(); }
  else if (v === 'tourne') { ctx.strokeStyle = c1; ctx.beginPath(); ctx.arc(0, 0, s * .3, Math.PI * .15, Math.PI * 1.75); ctx.stroke(); const a = r === 'anti' ? Math.PI * .15 : Math.PI * 1.75, sg = r === 'anti' ? -1 : 1; ctx.strokeStyle = c2; ctx.beginPath(); const X0 = Math.cos(a) * s * .3, Y0 = Math.sin(a) * s * .3; ctx.moveTo(X0 - s * .14, Y0 - sg * s * .02); ctx.lineTo(X0, Y0); ctx.lineTo(X0 + s * .02 * sg, Y0 + s * .15); ctx.stroke(); ctx.fillStyle = c2; ctx.font = '700 ' + Math.round(s * .26) + 'px Rajdhani'; ctx.textAlign = 'center'; ctx.fillText(r === 'demi' ? '½' : r === 'huit' ? '⅛' : '¼', 0, s * .09); }
  else if (v === 'tenons') { carre(-s * .36, -s * .34, s * .72, s * .22, c1); ctx.fillStyle = c2; for (const x of [-.26, -.09, .09, .26]) { ctx.fillRect(x * s - s * .04, -s * .08, s * .08, s * .3); } ctx.strokeStyle = c1; ctx.beginPath(); ctx.moveTo(-s * .4, s * .3); ctx.lineTo(s * .4, s * .3); ctx.stroke(); }
  else if (v === 'peint' || v === 'email') { carre(-s * .36, s * .02, s * .72, s * .3, c1); ctx.fillStyle = v === 'email' ? 'rgba(120,200,255,.8)' : r === 'tout' ? '#ffb547' : '#ff6fa8'; ctx.beginPath(); ctx.moveTo(0, -s * .42); ctx.quadraticCurveTo(s * .18, -s * .14, 0, -s * .06); ctx.quadraticCurveTo(-s * .18, -s * .14, 0, -s * .42); ctx.fill(); if (v === 'email') { ctx.strokeStyle = '#ffffff'; ctx.beginPath(); ctx.moveTo(-s * .2, s * .2); ctx.lineTo(s * .2, s * .1); ctx.stroke(); } if (r === 'tout') { ctx.fillStyle = 'rgba(255,111,168,.45)'; ctx.fillRect(-s * .36, s * .02, s * .72, s * .3); } }
  else if (v === 'marie' || v === 'marieL') { // deux pièces qui se rejoignent
    if (v === 'marie') { carre(-s * .44, -s * .14, s * .4, s * .28, c1); carre(s * .04, -s * .14, s * .4, s * .28, c2); ctx.strokeStyle = c2; ctx.beginPath(); ctx.moveTo(s * .3, -s * .32); ctx.lineTo(s * .1, -s * .32); ctx.moveTo(s * .17, -s * .39); ctx.lineTo(s * .1, -s * .32); ctx.lineTo(s * .17, -s * .25); ctx.stroke(); }
    else { carre(-s * .4, -s * .36, s * .8, s * .3, c1); carre(-s * .4, s * .06, s * .8, s * .3, c2); ctx.strokeStyle = c2; ctx.beginPath(); ctx.moveTo(s * .46, s * .3); ctx.lineTo(s * .46, s * .06); ctx.moveTo(s * .4, s * .13); ctx.lineTo(s * .46, s * .06); ctx.lineTo(s * .52, s * .13); ctx.stroke(); }
  }
  else if (v === 'presse') { // le plateau de la presse descend ; l'étage du haut s'étale
    ctx.strokeStyle = c1; rr(ctx, -s * .3, -s * .44, s * .6, s * .12, s * .03); ctx.stroke();
    ctx.strokeStyle = c2; ctx.beginPath(); ctx.moveTo(0, -s * .3); ctx.lineTo(0, -s * .1); ctx.moveTo(-s * .07, -s * .17); ctx.lineTo(0, -s * .1); ctx.lineTo(s * .07, -s * .17); ctx.stroke();
    carre(-s * .44, s * .04, s * .88, s * .16, c1);
    ctx.strokeStyle = c2; ctx.beginPath(); const lg = r === 'longueur'; ctx.moveTo(lg ? -s * .2 : -s * .08, s * .32); ctx.lineTo(lg ? -s * .44 : -s * .08, s * .32); ctx.moveTo(lg ? s * .2 : s * .08, s * .32); ctx.lineTo(lg ? s * .44 : s * .08, s * .32); ctx.stroke();
  }
  else if (v === 'forme') { // la presse au-dessus de la matrice, et la forme qu'elle donne
    ctx.strokeStyle = c1; rr(ctx, -s * .36, -s * .44, s * .72, s * .16, s * .03); ctx.stroke();
    ctx.strokeStyle = c2; ctx.beginPath(); ctx.moveTo(0, -s * .28); ctx.lineTo(0, -s * .12); ctx.moveTo(-s * .07, -s * .19); ctx.lineTo(0, -s * .11); ctx.lineTo(s * .07, -s * .19); ctx.stroke();
    ctx.save(); ctx.translate(0, s * .18); ctx.strokeStyle = c1;
    if (r === 'barre') { rr(ctx, -s * .38, -s * .07, s * .76, s * .14, s * .02); ctx.stroke(); }
    else if (r === 'plaque') { rr(ctx, -s * .22, -s * .15, s * .44, s * .3, s * .03); ctx.stroke(); }
    else if (r === 'vis') { ctx.strokeRect(-s * .1, -s * .18, s * .2, s * .18); ctx.fillStyle = c2; ctx.fillRect(-s * .045, 0, s * .09, s * .14); }
    else if (r === 'engrenage') { ctx.beginPath(); ctx.arc(0, 0, s * .17, 0, 7); ctx.stroke(); ctx.fillStyle = c2; for (let i = 0; i < 4; i++) { ctx.save(); ctx.rotate(i * Math.PI / 2 + Math.PI / 4); ctx.fillRect(-s * .045, -s * .27, s * .09, s * .1); ctx.restore(); } }
    else if (r === 'croisillon') { ctx.beginPath(); for (let i = 0; i < 8; i += 2) arcSecteur('S', i, s * .24).forEach(([px, py], j) => j ? ctx.lineTo(px, py) : ctx.moveTo(px, py)); ctx.stroke(); }
    else { const t = { helice: 'W' }[r] || 'C'; ctx.beginPath(); for (let i = 0; i < 8; i++) arcSecteur(t, i, s * .24).forEach(([px, py], j) => (i || j) ? ctx.lineTo(px, py) : ctx.moveTo(px, py)); ctx.closePath(); ctx.stroke(); }
    ctx.restore(); }
  else if (k === 'pompe') { ctx.fillStyle = T_HEX[r] || '#43d1ff'; ctx.strokeStyle = c1; rr(ctx, -s * .22, -s * .36, s * .44, s * .7, s * .12); ctx.fill(); ctx.stroke(); ctx.strokeStyle = 'rgba(0,0,0,.45)'; ctx.beginPath(); ctx.moveTo(-s * .22, -s * .1); ctx.lineTo(s * .22, -s * .1); ctx.stroke(); }
  else if (k === 'tuyau') { ctx.strokeStyle = '#6c7f94'; ctx.lineWidth = s * .24; ctx.beginPath(); ctx.moveTo(-s * .44, 0); ctx.lineTo(s * .44, 0); ctx.moveTo(0, 0); ctx.lineTo(0, s * .44); ctx.stroke(); ctx.strokeStyle = '#43d1ff'; ctx.lineWidth = s * .1; ctx.stroke(); }
  else if (k === 'melangeur') { ctx.strokeStyle = c1; ctx.beginPath(); ctx.moveTo(-s * .4, -s * .3); ctx.lineTo(0, 0); ctx.lineTo(s * .4, -s * .3); ctx.moveTo(0, 0); ctx.lineTo(0, s * .38); ctx.stroke(); ctx.fillStyle = T_HEX.r; ctx.beginPath(); ctx.arc(-s * .4, -s * .3, s * .09, 0, 7); ctx.fill(); ctx.fillStyle = T_HEX.g; ctx.beginPath(); ctx.arc(s * .4, -s * .3, s * .09, 0, 7); ctx.fill(); ctx.fillStyle = T_HEX.y; ctx.beginPath(); ctx.arc(0, s * .38, s * .1, 0, 7); ctx.fill(); }
  else { ctx.restore(); return false; }
  ctx.restore(); return true;
}
function picto(ctx, k, cx, cy, s, r) {
  if (k === 'remplisseuse') {
    ctx.save(); ctx.translate(cx, cy); ctx.lineWidth = Math.max(1.4, s * .07); ctx.lineCap = 'round'; ctx.strokeStyle = '#e8f3ff';
    rr(ctx, -s * .3, -s * .46, s * .6, s * .22, s * .04); ctx.stroke(); ctx.beginPath(); ctx.moveTo(0, -s * .24); ctx.lineTo(0, -s * .1); ctx.stroke();
    ctx.fillStyle = '#f0965a'; ctx.beginPath(); ctx.moveTo(0, -s * .04); ctx.bezierCurveTo(s * .2, s * .2, s * .14, s * .36, 0, s * .36); ctx.bezierCurveTo(-s * .14, s * .36, -s * .2, s * .2, 0, -s * .04); ctx.fill();
    ctx.restore(); return;
  }
  if (pictoV16(ctx, k, cx, cy, s, r)) return;
  k = fm(k);
  if (fm(k) === 'coupeuse') return pictoR(ctx, r || 'travers', cx, cy, s);
  if (fm(k) === 'jointeuse') k = r === 'dessus' ? 'empileuse' : 'soudure';
  ctx.save(); ctx.translate(cx, cy - (k === 'tronconneuse' || k === 'refendeuse' || k === 'dedoubleuse' ? 0 : s * .08));
  ctx.lineWidth = Math.max(1.4, s * .07); ctx.lineCap = 'round'; ctx.lineJoin = 'round';
  const c1 = '#e8f3ff', c2 = '#ffb547';
  if (k === 'dedoubleuse') {
    ctx.strokeStyle = c1; rr(ctx, -s * .42, -s * .3, s * .84, s * .22, s * .04); ctx.stroke(); rr(ctx, -s * .42, s * .08, s * .84, s * .22, s * .04); ctx.stroke();
    ctx.strokeStyle = c2; ctx.beginPath(); ctx.moveTo(-s * .5, -s * .01); ctx.lineTo(s * .5, -s * .01); ctx.stroke();
    ctx.fillStyle = c2; ctx.beginPath(); ctx.moveTo(s * .3, -s * .1); ctx.lineTo(s * .48, -s * .01); ctx.lineTo(s * .3, s * .08); ctx.closePath(); ctx.fill();
  } else if (k === 'empileuse') {
    ctx.strokeStyle = c1; rr(ctx, -s * .3, s * .06, s * .6, s * .26, s * .04); ctx.stroke();
    ctx.strokeStyle = c2; rr(ctx, -s * .3, -s * .38, s * .6, s * .26, s * .04); ctx.stroke();
    ctx.beginPath(); ctx.moveTo(0, -s * .1); ctx.lineTo(0, s * .02); ctx.moveTo(-s * .07, -s * .04); ctx.lineTo(0, s * .03); ctx.lineTo(s * .07, -s * .04); ctx.stroke();
  } else if (fm(k) === 'fraiseuse') {
    ctx.strokeStyle = c1; ctx.beginPath(); ctx.moveTo(-s * .34, -s * .34); ctx.lineTo(s * .34, -s * .34); ctx.moveTo(-s * .34, s * .3); ctx.lineTo(s * .34, s * .3); ctx.moveTo(0, -s * .34); ctx.lineTo(0, s * .3); ctx.stroke();
    ctx.strokeStyle = c2; ctx.beginPath(); for (let i = 0; i < 4; i++) { ctx.moveTo(-s * .12, -s * .2 + i * s * .12); ctx.lineTo(s * .12, -s * .14 + i * s * .12); } ctx.stroke();
  } else if (k === 'soudure') {
    ctx.strokeStyle = c1; rr(ctx, -s * .44, -s * .1, s * .4, s * .36, s * .04); ctx.stroke(); rr(ctx, s * .04, -s * .1, s * .4, s * .36, s * .04); ctx.stroke();
    ctx.strokeStyle = c2; ctx.beginPath(); ctx.moveTo(0, -s * .1); ctx.lineTo(0, s * .26); ctx.stroke();
    for (let i = 0; i < 5; i++) { const b = -Math.PI / 2 + (i - 2) * .45; ctx.beginPath(); ctx.moveTo(Math.cos(b) * s * .07, -s * .18 + Math.sin(b) * s * .07); ctx.lineTo(Math.cos(b) * s * .2, -s * .18 + Math.sin(b) * s * .2); ctx.stroke(); }
  } else if (k === 'refendeuse') {
    ctx.strokeStyle = c1; rr(ctx, -s * .46, -s * .2, s * .92, s * .4, s * .04); ctx.stroke();
    ctx.strokeStyle = c2; ctx.setLineDash([s * .08, s * .06]); ctx.beginPath(); ctx.moveTo(-s * .46, 0); ctx.lineTo(s * .46, 0); ctx.stroke(); ctx.setLineDash([]);
    ctx.fillStyle = c2; ctx.beginPath(); ctx.moveTo(s * .2, -s * .32); ctx.lineTo(s * .34, 0); ctx.lineTo(s * .2, s * .32); ctx.lineTo(s * .27, 0); ctx.closePath(); ctx.fill();
  } else if (k === 'tronconneuse') {
    ctx.strokeStyle = c1; ctx.beginPath(); ctx.arc(0, 0, s * .3, 0, 7); ctx.stroke();
    for (let i = 0; i < 10; i++) { const a = i * Math.PI / 5; ctx.beginPath(); ctx.moveTo(Math.cos(a) * s * .3, Math.sin(a) * s * .3); ctx.lineTo(Math.cos(a + .32) * s * .42, Math.sin(a + .32) * s * .42); ctx.stroke(); }
    ctx.fillStyle = c2; ctx.beginPath(); ctx.arc(0, 0, s * .08, 0, 7); ctx.fill();
  } else if (k === 'presse') {
    ctx.strokeStyle = c1; ctx.beginPath(); ctx.moveTo(-s * .32, -s * .3); ctx.lineTo(s * .32, -s * .3); ctx.moveTo(0, -s * .42); ctx.lineTo(0, -s * .3); ctx.stroke();
    ctx.strokeStyle = c2; ctx.beginPath(); ctx.moveTo(-s * .22, -s * .08); ctx.lineTo(0, s * .06); ctx.lineTo(s * .22, -s * .08); ctx.stroke();
    ctx.strokeStyle = c1; ctx.beginPath(); ctx.moveTo(-s * .36, s * .3); ctx.lineTo(s * .36, s * .3); ctx.stroke();
  } else if (k === 'trefile') {
    ctx.strokeStyle = c1; ctx.beginPath(); ctx.moveTo(-s * .4, -s * .18); ctx.lineTo(-s * .06, 0); ctx.lineTo(-s * .4, s * .18); ctx.stroke();
    ctx.strokeStyle = c2; ctx.beginPath(); ctx.moveTo(-s * .06, 0); ctx.lineTo(s * .14, 0); ctx.stroke();
    ctx.beginPath(); ctx.arc(s * .26, 0, s * .13, 0, 7); ctx.stroke();
  } else if (fm(k) === 'formeuse') {
    ctx.strokeStyle = c1; rr(ctx, -s * .34, -s * .4, s * .68, s * .22, s * .04); ctx.stroke(); rr(ctx, -s * .34, s * .14, s * .68, s * .22, s * .04); ctx.stroke();
    ctx.strokeStyle = c2; ctx.beginPath(); ctx.moveTo(0, -s * .14); ctx.lineTo(0, s * .06); ctx.moveTo(-s * .08, -s * .02); ctx.lineTo(0, s * .06); ctx.lineTo(s * .08, -s * .02); ctx.stroke();
  } else if (k === 'poubelle') {
    ctx.strokeStyle = c1; ctx.beginPath(); ctx.moveTo(-s * .3, -s * .22); ctx.lineTo(s * .3, -s * .22); ctx.moveTo(-s * .09, -s * .31); ctx.lineTo(s * .09, -s * .31); ctx.stroke();
    ctx.beginPath(); ctx.moveTo(-s * .23, -s * .14); ctx.lineTo(-s * .17, s * .32); ctx.lineTo(s * .17, s * .32); ctx.lineTo(s * .23, -s * .14); ctx.stroke();
    ctx.strokeStyle = c2; ctx.beginPath(); ctx.moveTo(-s * .06, -s * .04); ctx.lineTo(-s * .05, s * .22); ctx.moveTo(s * .06, -s * .04); ctx.lineTo(s * .05, s * .22); ctx.stroke();
  } else if (k === 'perceuse') {
    ctx.strokeStyle = c1; ctx.beginPath(); ctx.moveTo(-s * .2, -s * .38); ctx.lineTo(s * .2, -s * .38); ctx.lineTo(s * .12, -s * .1); ctx.lineTo(-s * .12, -s * .1); ctx.closePath(); ctx.stroke();
    ctx.strokeStyle = c2; ctx.beginPath(); ctx.moveTo(0, -s * .1); ctx.lineTo(0, s * .38);
    ctx.moveTo(-s * .08, s * .02); ctx.lineTo(s * .08, s * .1); ctx.moveTo(-s * .08, s * .16); ctx.lineTo(s * .08, s * .24); ctx.stroke();
  } else if (k === 'soudeuse') {
    ctx.strokeStyle = c1; ctx.beginPath(); ctx.moveTo(-s * .34, s * .3); ctx.lineTo(s * .02, -s * .06); ctx.stroke();
    ctx.strokeStyle = c2; for (let i = 0; i < 5; i++) { const a = -1.2 + i * .45; ctx.beginPath(); ctx.moveTo(s * .1 + Math.cos(a) * s * .08, -s * .14 + Math.sin(a) * s * .08); ctx.lineTo(s * .1 + Math.cos(a) * s * .24, -s * .14 + Math.sin(a) * s * .24); ctx.stroke(); }
  } else if (k === 'visseuse') {
    ctx.strokeStyle = c1; ctx.beginPath(); ctx.arc(0, -s * .08, s * .22, Math.PI * .1, Math.PI * 1.7); ctx.stroke();
    ctx.beginPath(); ctx.moveTo(s * .14, -s * .36); ctx.lineTo(s * .18, -s * .24); ctx.lineTo(s * .06, -s * .22); ctx.stroke();
    ctx.strokeStyle = c2; ctx.beginPath(); ctx.moveTo(0, -s * .08); ctx.lineTo(0, s * .36); ctx.moveTo(-s * .1, s * .36); ctx.lineTo(s * .1, s * .36); ctx.stroke();
  }
  ctx.restore();
}
function jaillir(J, x, y, n, col, force = 1) {
  for (let i = 0; i < n; i++) {
    const a = Math.random() * Math.PI * 2, v = (.6 + Math.random() * 1.8) * force;
    J.parts.push({ x, y, vx: Math.cos(a) * v, vy: Math.sin(a) * v - 1.2 * force, vie: 1, duree: 320 + Math.random() * 300, col, r: .9 + Math.random() * 1.3 });
  }
  if (J.parts.length > 500) J.parts.splice(0, J.parts.length - 500);
}
function anneau(J, x, y, col, rmax) { J.parts.push({ x, y, anneau: true, vie: 1, duree: 520, col, rmax }); }
function dessineParticules(ctx, J, t) {
  const dt = Math.min(50, t - (J.tParts || t)); J.tParts = t;
  J.parts = J.parts.filter(p => (p.vie -= dt / p.duree) > 0);
  ctx.save(); ctx.globalCompositeOperation = 'lighter';
  for (const p of J.parts) {
    if (p.anneau) { ctx.strokeStyle = teinte(p.col, p.vie * .45); ctx.lineWidth = 1 + 2 * p.vie; ctx.beginPath(); ctx.arc(p.x, p.y, p.rmax * (1 - p.vie * .75), 0, 7); ctx.stroke(); continue; }
    p.x += p.vx * dt / 16; p.y += p.vy * dt / 16; p.vy += .09 * dt / 16;
    ctx.fillStyle = teinte(p.col, Math.min(1, p.vie * 1.4)); ctx.beginPath(); ctx.arc(p.x, p.y, p.r * (.5 + p.vie * .5), 0, 7); ctx.fill();
  }
  ctx.restore();
}
function effetsF() {
  const S = FJ.S, C = CF;
  for (const k in S.machines) {
    const m = S.machines[k], c = FJ.plan.grille[k]; if (!m.pret || !c) continue;
    let [x, y] = M.xy(k); if (M.F_OUTILS[c.k].larg === 2) { const s2 = M.fSec(x, y, c.d); x = (x + s2.x) / 2; y = (y + s2.y) / 2; }
    const gy = y * C + C / 2, px = sx35(x * C + C / 2, gy), py = sy35(gy, HAUT_T[c.k] + 4), col = TEINTE[c.k];
    if (fm(c.k) === 'coupeuse') jaillir(FJ, px, py - 8, 2, '#ffd27a', .8);
    else if (fm(c.k) === 'jointeuse') jaillir(FJ, px, py - 6, 3, '#ffd27a', .7);
    else if (fm(c.k) === 'formeuse') jaillir(FJ, px, py, 2, col, .5);
    else if (fm(c.k) === 'peintre') jaillir(FJ, px, py - 10, 4, T_HEX[S.bains.machine[k]] || '#9fd8ff', .6);
    else if (fm(c.k) === 'tourneuse') { /* la pièce tourne : pas d'étincelles */ }
    else jaillir(FJ, px, py, 2, '#c9d6e3', .6);
  }
  const so = FJ.plan.sortie, gy = so.y * C + C / 2; for (const o of S.livres) if (!o.jete) anneau(FJ, sx35(so.x * C + C / 2, gy), sy35(gy, 4), '#5fe0a0', C * .4);
}
function effetsA() {
  const S = AJ.S, C = CA;
  for (const w of S.travaux) {
    const [x, y] = M.xy(w.k), px = x * C + C / 2, py = y * C + C / 2, col = TEINTE[w.outil] || '#43d1ff';
    if (w.outil === 'soudeuse') { jaillir(AJ, px, py - 4, 16, col, 1.4); anneau(AJ, px, py, col, C * .4); }
    else if (w.outil === 'perceuse') jaillir(AJ, px, py, 9, '#c9d6e3', .9);
    else jaillir(AJ, px, py, 6, col, .8);
  }
  const so = AJ.plan.sortie;
  for (const o of S.sorties) { anneau(AJ, so.x * C + C / 2, so.y * C + C / 2, '#5fe0a0', C * .6); jaillir(AJ, so.x * C + C / 2, so.y * C + C / 2, 10, '#5fe0a0', .9); }
}
const DXT = [1, 0, -1, 0], DYT = [0, 1, 0, -1];
// D'où vient ce qui entre sur un tapis : s'il n'est nourri que par un côté, il tourne vers sa sortie (v6).
function formeTapis(grille, x, y, d, sources, machines) {
  const nourrit = dir => {
    const nx = x - DXT[dir], ny = y - DYT[dir];
    if (sources.some(s => s.x === nx && s.y === ny && (s.d == null || s.d === dir))) return true;
    const c = grille[nx + ',' + ny]; if (!c) return false;
    const o = c.de ? grille[c.de] : c;
    if (!o || (o.k !== 'tapis' && !machines) || o.k === 'rail' || o.k === 'poubelle' || M.estFluide(o.k)) return false;
    return o.d === dir;
  };
  // Tapis nourri seulement par un côté : il tourne (D347). Sinon il reste droit, avec une arrivée dessinée sur chaque côté nourri (D351).
  const cotes = [(d + 1) % 4, (d + 3) % 4].filter(nourrit);
  if (!nourrit(d) && cotes.length === 1) return { virage: cotes[0], cotes: [] };
  return { virage: null, cotes };
}
// Tapis en virage : un quart d'anneau autour du coin commun à l'entrée et à la sortie.
function dessineVirage(ctx, x, y, C, e, d, phase) {
  const cx = x + C / 2, cy = y + C / 2;
  const ox = cx + (DXT[d] - DXT[e]) * C / 2, oy = cy + (DYT[d] - DYT[e]) * C / 2;
  const a0 = Math.atan2(cy - DYT[e] * C / 2 - oy, cx - DXT[e] * C / 2 - ox);
  let da = Math.atan2(cy + DYT[d] * C / 2 - oy, cx + DXT[d] * C / 2 - ox) - a0;
  while (da > Math.PI) da -= 2 * Math.PI; while (da < -Math.PI) da += 2 * Math.PI;
  const h = C * .72, r = C / 2, ri = r - h / 2, re = r + h / 2, inv = da < 0, L = r * Math.abs(da);
  const anneau = (r1, r2) => { ctx.beginPath(); ctx.arc(ox, oy, r2, a0, a0 + da, inv); ctx.arc(ox, oy, r1, a0 + da, a0, !inv); ctx.closePath(); };
  const av = (((phase % 1) + 1) % 1) * C;
  ctx.save(); ctx.beginPath(); ctx.rect(x, y, C, C); ctx.clip();
  ctx.save(); ctx.translate(0, 4); ctx.fillStyle = 'rgba(0,0,0,.4)'; anneau(ri, re); ctx.fill(); ctx.restore();
  ctx.fillStyle = '#13273c'; anneau(ri, re); ctx.fill();
  ctx.save(); anneau(ri + 5, re - 5); ctx.clip();
  ctx.strokeStyle = 'rgba(150,205,255,.07)'; ctx.lineWidth = 1.2;
  const ps = C / 4;
  for (let s = -ps; s <= L + ps; s += ps) { const a = a0 + da * (s + av % ps) / L; ctx.beginPath(); ctx.moveTo(ox + ri * Math.cos(a), oy + ri * Math.sin(a)); ctx.lineTo(ox + re * Math.cos(a), oy + re * Math.sin(a)); ctx.stroke(); }
  ctx.strokeStyle = 'rgba(67,209,255,.42)'; ctx.lineWidth = 2.5; ctx.lineCap = 'round'; ctx.lineJoin = 'round';
  const pc = C / 2;
  for (let s = -pc; s <= L + pc; s += pc) {
    const a = a0 + da * (s + av % pc) / L;
    ctx.save(); ctx.translate(ox + r * Math.cos(a), oy + r * Math.sin(a)); ctx.rotate(a + (inv ? -1 : 1) * Math.PI / 2);
    ctx.beginPath(); ctx.moveTo(-5, -h * .24); ctx.lineTo(3, 0); ctx.lineTo(-5, h * .24); ctx.stroke(); ctx.restore();
  }
  ctx.restore();
  for (const [r1, r2] of [[ri, ri + 5], [re - 5, re]]) {
    ctx.fillStyle = '#2b4259'; anneau(r1, r2); ctx.fill();
    ctx.strokeStyle = '#6d8aa6'; ctx.lineWidth = 1.6; ctx.beginPath(); ctx.arc(ox, oy, (r1 === ri ? r2 : r1) + (r1 === ri ? -.8 : .8), a0, a0 + da, inv); ctx.stroke();
  }
  ctx.restore();
}
function dessineTapis(ctx, x, y, C, d, phase, forme) {
  if (forme && forme.virage != null) return dessineVirage(ctx, x, y, C, forme.virage, d, phase);
  const ins = new Set(((forme && forme.cotes) || []).map(s2 => (s2 + 2) % 4 === (d + 1) % 4 ? 1 : -1));
  ctx.save(); ctx.translate(x + C / 2, y + C / 2); ctx.rotate(d * Math.PI / 2);
  const h = C * .72, av = (((phase % 1) + 1) % 1) * C;
  ctx.fillStyle = 'rgba(0,0,0,.4)'; ctx.fillRect(-C / 2, -h / 2 + 4, C, h);
  ctx.fillStyle = '#13273c'; ctx.fillRect(-C / 2, -h / 2, C, h);
  ctx.save(); ctx.beginPath(); ctx.rect(-C / 2, -h / 2 + 5, C, h - 10); ctx.clip();
  const ps = C / 4; ctx.fillStyle = 'rgba(150,205,255,.11)';
  for (let i = -1; i <= 4; i++) ctx.fillRect(-C / 2 + i * ps + av % ps, -h / 2, 1.5, h);
  const pc = C / 2; ctx.strokeStyle = 'rgba(67,209,255,.42)'; ctx.lineWidth = 2.5; ctx.lineCap = 'round'; ctx.lineJoin = 'round';
  for (let i = -1; i <= 2; i++) { const xx = -C / 2 + i * pc + av % pc; ctx.beginPath(); ctx.moveTo(xx - 5, -h * .24); ctx.lineTo(xx + 3, 0); ctx.lineTo(xx - 5, h * .24); ctx.stroke(); }
  ctx.restore();
  for (const sg of [-1, 1]) {
    const yy = sg < 0 ? -h / 2 : h / 2 - 5, g = ctx.createLinearGradient(0, yy, 0, yy + 5); g.addColorStop(0, '#6d8aa6'); g.addColorStop(1, '#243a51'); ctx.fillStyle = g;
    if (!ins.has(sg)) { ctx.fillRect(-C / 2, yy, C, 5); continue; }
    // arrivée par ce côté : rebord ouvert et petit raccord avec son chevron
    ctx.fillRect(-C / 2, yy, C / 2 - h / 2 + 5, 5); ctx.fillRect(h / 2 - 5, yy, C / 2 - h / 2 + 5, 5);
    const y0 = sg < 0 ? -C / 2 : h / 2, len = C / 2 - h / 2, ym = y0 + len / 2;
    ctx.fillStyle = '#13273c'; ctx.fillRect(-h / 2 + 5, y0, h - 10, len);
    ctx.fillStyle = '#4a6680'; ctx.fillRect(-h / 2, y0, 5, len); ctx.fillRect(h / 2 - 5, y0, 5, len);
    ctx.strokeStyle = 'rgba(67,209,255,.7)'; ctx.lineWidth = 2; ctx.lineCap = 'round';
    ctx.beginPath(); ctx.moveTo(-5, ym + sg * 2.5); ctx.lineTo(0, ym - sg * 2.5); ctx.lineTo(5, ym + sg * 2.5); ctx.stroke();
  }
  ctx.fillStyle = 'rgba(200,225,250,.4)';
  for (const yy of [-h / 2 + 2.5, h / 2 - 2.5]) { ctx.beginPath(); ctx.arc(-C / 2 + 4, yy, 1.3, 0, 7); ctx.fill(); }
  ctx.restore();
}
function flecheSortie(ctx, cx, cy, d, r, col) {
  ctx.save(); ctx.translate(cx, cy); ctx.rotate(d * Math.PI / 2); ctx.fillStyle = col;
  ctx.beginPath(); ctx.moveTo(r - 2, -7); ctx.lineTo(r + 6, 0); ctx.lineTo(r - 2, 7); ctx.fill(); ctx.restore();
}
function vignette(can, fn) {
  if (!can.dataset.w) { can.dataset.w = can.getAttribute('width') || can.clientWidth; can.dataset.h = can.getAttribute('height') || can.clientHeight; }
  const w = +can.dataset.w, h = +can.dataset.h;
  can.width = w * 2; can.height = h * 2;
  const ctx = can.getContext('2d'); ctx.scale(2, 2); fn(ctx, w, h);
}
function preparePlateau(can, W, H, C) {
  can.style.width = W * C + 'px'; can.style.height = H * C + 'px';
  can.width = W * C * 2; can.height = H * C * 2;
  const ctx = can.getContext('2d'); ctx.scale(2, 2); return ctx;
}
const SOLS = {};
function sol(ctx, W, H, C) {
  const cle = W + 'x' + H + 'x' + C;
  let c = SOLS[cle];
  if (!c) {
    c = SOLS[cle] = document.createElement('canvas'); c.width = W * C * 2; c.height = H * C * 2;
    const g = c.getContext('2d'); g.scale(2, 2);
    const w = W * C, h = H * C, lg = g.createLinearGradient(0, 0, 0, h);
    lg.addColorStop(0, '#0c1d31'); lg.addColorStop(1, '#060f1b'); g.fillStyle = lg; g.fillRect(0, 0, w, h);
    for (let x = 0; x < W; x++) for (let y = 0; y < H; y++) {
      const X0 = x * C, Y0 = y * C, v = ((x * 7 + y * 13) % 5) / 5;
      g.fillStyle = `rgba(120,190,255,${.015 + v * .02})`; g.fillRect(X0 + 1.5, Y0 + 1.5, C - 3, C - 3);
      g.fillStyle = 'rgba(170,215,255,.07)'; g.fillRect(X0 + 1.5, Y0 + 1.5, C - 3, 1); g.fillRect(X0 + 1.5, Y0 + 1.5, 1, C - 3);
      g.fillStyle = 'rgba(0,0,0,.38)'; g.fillRect(X0 + 1.5, Y0 + C - 2.5, C - 3, 1); g.fillRect(X0 + C - 2.5, Y0 + 1.5, 1, C - 3);
      g.fillStyle = 'rgba(170,215,255,.14)';
      for (const [a, b] of [[5, 5], [C - 5, 5], [5, C - 5], [C - 5, C - 5]]) { g.beginPath(); g.arc(X0 + a, Y0 + b, 1.2, 0, 7); g.fill(); }
    }
    const rg = g.createRadialGradient(w * .5, h * .3, 0, w * .5, h * .45, Math.max(w, h) * .7);
    rg.addColorStop(0, 'rgba(67,209,255,.08)'); rg.addColorStop(.55, 'rgba(0,0,0,0)'); rg.addColorStop(1, 'rgba(0,0,0,.42)');
    g.fillStyle = rg; g.fillRect(0, 0, w, h);
  }
  ctx.drawImage(c, 0, 0, W * C, H * C);
}
function marque(ctx, x, y, C, col, texte) {
  ctx.save();
  const X0 = x * C, Y0 = y * C;
  ctx.fillStyle = 'rgba(0,0,0,.5)'; rr(ctx, X0 + 4, Y0 + 4, C - 8, C - 8, 6); ctx.fill();
  ctx.save(); rr(ctx, X0 + 4, Y0 + 4, C - 8, C - 8, 6); ctx.clip();
  ctx.strokeStyle = col.replace('1)', '.14)'); ctx.lineWidth = 5;
  for (let i = 0; i < C * 2; i += 12) { ctx.beginPath(); ctx.moveTo(X0 + i, Y0); ctx.lineTo(X0 + i - C, Y0 + C); ctx.stroke(); }
  ctx.restore();
  ctx.shadowColor = col; ctx.shadowBlur = 12; ctx.strokeStyle = col.replace('1)', '.9)'); ctx.lineWidth = 2;
  rr(ctx, X0 + 4, Y0 + 4, C - 8, C - 8, 6); ctx.stroke(); ctx.shadowBlur = 0;
  if (texte) { ctx.font = '700 12px Rajdhani'; ctx.textAlign = 'center'; const w = ctx.measureText(texte).width + 8; ctx.fillStyle = 'rgba(3,8,16,.9)'; ctx.fillRect(x * C + C / 2 - w / 2, y * C + 4, w, 15); ctx.fillStyle = col; ctx.fillText(texte, x * C + C / 2, y * C + 15); }
  ctx.restore();
}
function erreurSur(ctx, c, C, t) {
  if (!c) return;
  const a = .55 + .45 * Math.sin(t / 160);
  ctx.save(); ctx.strokeStyle = `rgba(255,95,95,${a})`; ctx.lineWidth = 4; ctx.strokeRect(c.x * C + 3, c.y * C + 3, C - 6, C - 6);
  ctx.fillStyle = '#ff5f5f'; ctx.beginPath(); ctx.arc(c.x * C + C - 10, c.y * C + 10, 9, 0, 7); ctx.fill();
  ctx.fillStyle = '#fff'; ctx.font = '700 14px Rajdhani'; ctx.textAlign = 'center'; ctx.fillText('!', c.x * C + C - 10, c.y * C + 15); ctx.restore();
}

// ───────── Comparaison des mesures (barres) ─────────
function comparaison(boite, defs, toi, refs) {
  boite.innerHTML = defs.map(d => {
    const lignes = refs.map(r => ({ nom: r.court, v: r.m[d.cle], toi: false })).concat(toi ? [{ nom: 'Prototype', v: toi[d.cle], toi: true }] : []);
    const max = Math.max(...lignes.map(l => l.v || 0), 1e-9);
    return `<div class="cmp-l"><div class="tete"><span class="k">${d.nom}</span><b>${toi ? d.f(toi[d.cle]) : '—'}</b><small>${d.u}</small></div><div class="barres">${
      lignes.map(l => `<div class="${l.toi ? 'toi' : ''}" title="${l.nom} : ${d.f(l.v)} ${d.u}"><span>${l.nom}</span><i style="width:${Math.max(2, (l.v || 0) / max * 100).toFixed(1)}%"></i></div>`).join('')}</div></div>`;
  }).join('');
}
function notes(boite, onglets) {
  const tete = el('div', 'notes-onglets'), corps = el('div', 'notes-corps');
  onglets.forEach((o, i) => {
    const b = el('button', '', o.titre); b.setAttribute('role', 'tab');
    b.onclick = () => { [...tete.children].forEach((x, j) => x.setAttribute('aria-selected', i === j)); corps.className = 'notes-corps' + (o.q ? ' q' : ''); corps.innerHTML = o.html; };
    tete.appendChild(b);
  });
  boite.append(tete, corps); tete.children[0].click();
}
const liste = items => '<ol>' + items.map((t, i) => `<li><span class="pastille">${i + 1}</span><span>${t}</span></li>`).join('') + '</ol>';
const listeQ = items => '<ul>' + items.map(([q, t]) => `<li><span class="q-n">${q}</span><span>${t}</span></li>`).join('') + '</ul>';
const NOUVEAU = '<ul>' + [
  'v11 · Machines en volume : la caméra tourne un peu, on voit leur flanc ; chacune a sa silhouette (disque de la Coupeuse, portique de la Jointeuse, presse de la Formeuse, colonne et broche de la Fraiseuse) ; les blocs ont aussi leur flanc.',
  'v11 · Glisser une machine posée la déplace (avec son sens et son réglage) ; la molette tourne la machine tenue ou celle qui est choisie. Effets adoucis.',
  'v11 · La Fraiseuse devient un vrai choix : vis dans un bloc 1 × 1 × 2 et disque dans un bloc 2 × 2 × 2, sans dédoubler (une machine et des tapis en moins), mais la moitié part en débris. Les chemins affichent leurs chiffres.',
  'v11 · Retour de l’entrée d’avant (sans sas), à ta demande.',
  'v10 · Quatre machines à réglages au lieu de dix : la Coupeuse (en travers, dans la longueur, dans l’épaisseur), la Jointeuse (dessus, à côté), la Formeuse (matrices Vis, Fil, Disque, Tuyau, Poutre) et la Fraiseuse (Profil I, Vis, Disque, Poutre).',
  'v10 · Les réglages s’ouvrent sur la machine dès qu’on la pose ; un clic sur une machine posée les rouvre, avec Tourner et Retirer.',
  'v10 · Un produit se fait par plusieurs chemins (fiche, à droite) : Formeuse et Fraiseuse font en partie les mêmes pièces ; plaques et barres ne demandent qu’une Coupeuse. Rares sont les Workers qui ont toutes les machines.',
  'v10 · Sas iris à l’entrée : il s’ouvre, le lingot monte, il se referme. Tapis et sas en relief.',
  'v10 · Plus de pupitre en bas : le test et les mesures sont dans la fiche, le plateau grandit (16 × 15). Mode d’emploi retiré.',
  'v9 · Essai de Preda : le lingot est épais (4 × 2 × 2 = 16 cubes, deux couches) et le plateau est vu à 35°. Pièces fines d’une couche (il faut dédoubler), la poutre garde les deux.',
  'v9 · Nouvelles machines : Dédoubleuse (coupe dans l’épaisseur), Empileuse (pose un bloc sur un autre), Soudeuse (soude deux blocs côte à côte), Fraiseuse réglage I. Nouveau produit : l’IPN (4 lingots, 48 cubes).',
  'v9 · Mains vides : un second clic sur la machine tenue, ou [Échap], la repose. Débris de chaque métal. Exemple du tuto compact. Les produits de l’Assembleuse sont proposés dans PRODUITS-ASSEMBLEUSE.md.',
  'v8 · Tes réponses (D353 à D358) : un métal par produit (fils en cuivre, le reste en fer) ; la forme compte : un lingot fait 4 × 2 cubes, la Tronçonneuse coupe en travers, la Refendeuse dans la longueur ; une barre (4 × 1) sort telle quelle.',
  'v8 · Le Moule à vis devient la Formeuse, avec sa matrice (Vis, Disque, Tuyau, Poutre) ; nouveaux produits : barres, disques crantés, tuyaux, poutres.',
  'v8 · Le temps de production vient de la pièce attendue, de la surface utilisée et du niveau du bâtiment (D356, valeurs provisoires) ; les cycles du test restent une mesure.',
  'v7 · Une machine refuse ce qu’elle ne peut pas utiliser (le refus arrête la ligne) ; chaque sortie, y compris les deux de la Découpeuse, doit donner sur quelque chose ; nouvelle Poubelle.',
  'v7 · Entrée et sortie déplaçables ; l’entrée s’appelle « Entrée » et prend le lingot choisi (fer ou cuivre), filtré par le produit voulu.',
  'v7 · Tapis droit avec un raccord sur chaque côté qui reçoit ; bouton du test refait ; une machine posée sur une ligne n’est plus libre pour les autres.',
  'v6 · La page du bâtiment est présentée comme les pages bâtiments du jeu (Excavation) : bannière, nom, rôle, chiffres, onglets Fonctionnement / Ligne n / Stockage / Niveau et tableau des lignes avec « Ouvrir ».',
  'v6 · Les tapis nourris par le côté tournent vers leur sortie : ils se dessinent en virage.',
  'v5 · Tes réponses (D340 à D345) : page du bâtiment avec toutes ses lignes ; Configurer ouvre le montage ; un prototype validé se sauvegarde ; Produire donne la durée et le résultat, puis prend la matière à l’Entrepôt.',
  'v5 · Machines, bras, rails et tapis viennent du stock acheté à la Métropole (posés / possédés) ; un seul exemple, celui du tuto ; garde-fou de matière ; débris de métal ; MW et CPU.',
  'v5 · Les mesures comparent le prototype à ta dernière sauvegarde.',
  'v4 · Tes réponses : deux bâtiments à la suite (D336, chaîne en haut à droite), ligne à monter soi-même (D337), chute en ferraille pour le Recycleur (D338), une ligne tous les 10 niveaux (D339, bouton Niveau en haut).',
  'v4 · Plateau refait : sol en plaques, machines en relief avec leur couleur et leur voyant, tapis qui avancent au rythme des pièces, étincelles et éclairs quand un outil travaille.',
  'v3 · Validé par Preda (D335) : bras à vérin sur rail et outils qui travaillent seuls.',
  'v3 · Plusieurs lignes par bâtiment, en haut : chacune garde ses machines, son programme et son produit, et montre où elle en est.',
  'v3 · Assembleuse : trois produits d’exemple (stator, bobine, support), choisis dans la fiche ; la sortie contrôle la recette du produit.',
  'v2 · Le plateau est au centre et en grand ; machines à gauche, fiche du produit à droite, pupitre et programme en bas.',
  'v2 · Assembleuse : bras à vérin sur rail à la place des bras pivotants ; les outils travaillent seuls, plus de piste d’outil à remplir.',
  'v2 · Façonneuse : la Découpeuse prend deux cases et ses deux moitiés sortent devant ; les machines prennent par l’arrière.',
  'v2 · Les mesures se calculent dès que la ligne change ; une erreur de programme est montrée tout de suite, sur le plateau et sur la règle des pas.',
  'v2 · Annuler / rétablir, infobulles sur le plateau, ligne gardée dans ce navigateur, bilan à la fin de la commande.',
].map(t => `<li><span class="pastille" style="background:var(--accent)">+</span><span>${t}</span></li>`).join('') + '</ul>';
const QUESTIONS = [
  ['Q-ING25', 'Tuyaux et poutres : des matrices de la Formeuse (maquette) ou des machines à part (Rouleuse, Profileuse) ?'],
  ['Q-ING26', 'Temps de production (D356, maquette) : vis 4 s, fil 8 s, barre 10 s, plaque 12 s, disque et tuyau 16 s, poutre 24 s, IPN 60 s ; stator 30 s, bobine 24 s, support 20 s ; +1 % par case utilisée, −0,5 % par niveau. Bons ordres de grandeur ?'],
  ['Q-ING27', 'Générations de machines (D358) : quelles machines les Workers fabriquent eux-mêmes, avec quelles pièces ? (proposition dans PRODUITS-ASSEMBLEUSE.md)'],
  ['Q-ING28', 'Enseigne industrielle de la Métropole (D358) : son nom et le prix des machines ?'],
  ['Q-ING29', 'Classement planétaire par produit (D357) : sur quelle mesure ? Temps, pièces par coulée, MW ou surface ?'],
  ['Q-ING30', 'Les disques, tuyaux et poutres en cuivre existent-ils plus tard ? (maquette : fer seulement)'],
  ['Q-ING31', 'Essai de la superposition : on la garde ? (sinon retour à la v8, lingot plat de 8 cubes et vue de dessus)'],
  ['Q-ING32', 'Autres réglages de la Fraiseuse : U (UPN), cornière (L), rainure ?'],
  ['Q-ING33', 'La Jointeuse prend ses deux blocs l’un après l’autre, sur une même ligne ou par deux côtés. Faut-il une machine qui aiguille les blocs (une sortie sur deux) ?'],
  ['Q-ING34', 'Machines à réglages (v10) : une Coupeuse à trois réglages, une Jointeuse à deux, ça te va ? Changer de réglage est gratuit et immédiat dans la maquette.'],
  ['Q-ING35', 'Matrices et réglages : fournis avec la machine (maquette) ou achetés, voire fabriqués, à part comme les machines ?'],
  ['Q-ING36', 'Chemins : la Fraiseuse fait aussi vis, disques et poutres, plus lentement (4 cycles, 3 MW) que la Formeuse. Quelles autres doublures veux-tu ?'],
  ['Q-ING38', 'Fraiseuse (v11) : vis et disques sans dédoubler, mais la moitié en débris. Bon compromis, ou trop de perte ?'],
  ['Q-ING39', 'Une Coupeuse « en quatre » (deux coupes d’un coup, plus chère et plus gourmande) pour raccourcir les lignes de vis et de fils ?'],
];

// Boutons communs du rayon : orientation, annuler, rétablir, vider.
function rayonCommun(J, idSens, idEd, rebatir) {
  const sens = $(idSens); sens.innerHTML = '<span class="k" style="margin-right:auto">Sens</span>';
  for (let d = 0; d < 4; d++) {
    const b = el('button', '', ICO.fl(d)); b.title = 'Orientation ' + ['vers la droite', 'vers le bas', 'vers la gauche', 'vers le haut'][d] + ' ([R] pour tourner)';
    b.setAttribute('aria-pressed', J.dir === d); b.onclick = () => { J.dir = d; rebatir(); }; sens.appendChild(b);
  }
  const ed = $(idEd); ed.innerHTML = '';
  const bA = el('button', 'btn2', ICO.annuler); bA.title = 'Annuler [Ctrl+Z]'; bA.disabled = !J.hist.length; bA.onclick = () => J.annuler();
  const bR = el('button', 'btn2', ICO.retablir); bR.title = 'Rétablir [Ctrl+Y]'; bR.disabled = !J.futur.length; bR.onclick = () => J.retablir();
  const bV = el('button', 'btn2', ICO.vider + 'Vider'); bV.title = 'Retirer toutes les machines'; bV.onclick = () => J.vider();
  ed.append(bA, bR, bV);
}
const ICO_ESSAI = {
  joue: '<svg viewBox="0 0 24 24"><path d="M7 4.5v15l12.5-7.5z" fill="currentColor"/></svg>',
  pause: '<svg viewBox="0 0 24 24"><path d="M6 4h4.5v16H6zM13.5 4H18v16h-4.5z" fill="currentColor"/></svg>',
  revoir: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round"><path d="M4 12a8 8 0 1 0 2.4-5.7"/><path d="M4 4v5h5"/></svg>',
};
// Bouton du test (D352) : rectangle, état écrit (regarder, pause, reprendre, revoir), avancement et vitesse nommés.
function controles(J, idLancer, idCtl, suivi) {
  const bL = $(idLancer), ctl = $(idCtl), barre = bL.parentNode.querySelector('.essai-barre i'); ctl.innerHTML = '';
  const bP = el('button', 'btn2', ICO.pas + 'Un pas'); bP.title = 'Avancer d’un pas';
  const bD = el('button', 'btn2', ICO.debut + 'Début'); bD.title = 'Revenir au début du test';
  const vit = el('div', 'essai-vit', '<span class="k">Vitesse</span>');
  const vs = [1, 4, 16].map(v => { const b = el('button', 'btn2', '×' + v); b.title = 'Vitesse ×' + v; b.onclick = () => { J.vitesse = v; maj(); }; vit.appendChild(b); return [v, b]; });
  ctl.append(bP, bD, vit);
  const maj = () => {
    const s = suivi(), fin = J.termine() && s.courant > 0, debut = s.courant === 0;
    let ico = ICO_ESSAI.joue, txt, sous, cls = '', off = false;
    if (s.vide) { txt = 'Rien à tester'; sous = 'Monte d’abord la ligne.'; off = true; }
    else if (s.statique) { txt = 'Test impossible'; sous = 'Corrige la case marquée en rouge.'; cls = 'err'; off = true; }
    else if (J.joue) { ico = ICO_ESSAI.pause; txt = 'Pause'; sous = s.unite + ' ' + s.courant + ' sur ' + s.total; cls = 'joue'; }
    else if (fin) { ico = ICO_ESSAI.revoir; txt = 'Revoir le test'; sous = s.ok ? 'Prototype validé' : 'Arrêt au ' + s.unite + ' ' + s.courant; cls = s.ok ? 'ok' : 'err'; }
    else if (debut) { txt = s.ok ? 'Regarder le test' : 'Voir le blocage'; sous = s.ok ? s.resume : 'Arrêt prévu au ' + s.unite + ' ' + s.total; cls = s.ok ? '' : 'err'; }
    else { txt = 'Reprendre'; sous = s.unite + ' ' + s.courant + ' sur ' + s.total; }
    bL.className = 'essai-go ' + cls; bL.disabled = off;
    bL.innerHTML = `<span class="essai-ico">${ico}</span><span class="essai-txt"><b>${txt}</b><small>${sous}</small></span>`;
    barre.style.width = (s.total && !off ? Math.min(100, 100 * s.courant / s.total) : 0) + '%';
    barre.className = fin ? (s.ok ? 'ok' : 'err') : '';
    bD.disabled = debut && !J.joue; bP.disabled = off || (J.termine() && !debut);
    vs.forEach(([v, b]) => b.setAttribute('aria-pressed', J.vitesse === v));
  };
  bL.onclick = () => { if (J.termine() && !J.joue) J.reset(); J.joue = !J.joue; maj(); };
  bP.onclick = () => { J.joue = false; J.pas(); maj(); };
  bD.onclick = () => { J.joue = false; J.reset(); maj(); };
  J.majBoutons = maj; maj();
}
// Historique des modifications (annuler / rétablir) commun aux deux jeux.
function historique(J, etat, poser) {
  J.hist = []; J.futur = [];
  J.noter = () => { J.hist.push(JSON.stringify(etat())); if (J.hist.length > 120) J.hist.shift(); J.futur = []; };
  J.annuler = () => { if (!J.hist.length) return; const cur = JSON.stringify(etat()), h = J.hist.pop(); poser(JSON.parse(h)); if (J.refuse && J.refuse()) { poser(JSON.parse(cur)); J.hist.push(h); return; } J.futur.push(cur); J.change(); };
  J.retablir = () => { if (!J.futur.length) return; const cur = JSON.stringify(etat()), h = J.futur.pop(); poser(JSON.parse(h)); if (J.refuse && J.refuse()) { poser(JSON.parse(cur)); J.futur.push(h); return; } J.hist.push(cur); J.change(); };
}

// ═══════════════════════ FAÇONNEUSE ═══════════════════════
const CF = 74;
const FJ = { plan: { ...X.F, entree: { ...X.F.entree }, sortie: { ...X.F.sortie }, mat: 'fer', grille: {} }, cmd: M.F_COMMANDES[0], outil: null, var: {}, cote: { aiguilleur: 'd', aiguilleur2: 'd', empileuse: 'd', empileuse2: 'd', formeuse2: 'd' }, reglage: { presse: 'largeur', formeuse: 'disque', formeuse2: 'disque', aiguilleur2: 'alterne', coupeuse: 'est', coupeuse2: 'oe', tourneuse: 'demi', tourneuse2: 'demi', empileuse: 'depiler', empileuse2: 'depiler', peintre: 'dessus', peintre2: 'dessus', pompe: 'r' }, reglage2: {}, sel: null, etape: 2, dir: 0, joue: false, vitesse: 1, accu: 0, frac: 1, exemple: null, S: null, prev: null, chutes: [], parts: [] };
FJ.reset = () => { FJ.S = M.fDepart(FJ.plan, FJ.cmd); FJ.accu = 0; FJ.frac = 1; FJ.chutes = []; FJ.debris = []; $('f-bilan').hidden = true; majF(); };
FJ.termine = () => FJ.S.fini || FJ.S.bloque;
FJ.pas = () => {
  if (FJ.termine()) return;
  M.fPas(FJ.S); FJ.frac = 0; FJ.accu = 0;
  const tn = performance.now();
  for (const e of FJ.S.evts) { FJ.chutes.push({ ...e, t: tn }); if (e.f && e.f.length) { FJ.debris.push({ ...e, t: tn }); const gy = e.y * CF + CF / 2; jaillir(FJ, sx35(e.x * CF + CF / 2, gy), sy35(gy, 34), 10, '#9aa7b4', 1); } }
  if (FJ.vitesse <= 4) for (const o of FJ.S.livres) if (!o.jete) FJ.chutes.push({ x: FJ.plan.sortie.x, y: FJ.plan.sortie.y, plus: true, t: tn });
  effetsF();
  if (FJ.S.fini) bilanF();
  majF();
};
FJ.change = () => { FJ.joue = false; FJ.reset(); prevoirF(); construitF(); ecrireMem(); };
FJ.vider = () => { FJ.noter(); FJ.plan.grille = {}; FJ.exemple = null; FJ.sel = null; FJ.change(); };
historique(FJ, () => ({ grille: FJ.plan.grille, cmd: FJ.cmd.id, entree: FJ.plan.entree, sortie: FJ.plan.sortie, mat: FJ.plan.mat, etape: FJ.etape }), e => { FJ.etape = e.etape ?? 2; Object.assign(FJ.plan, { grille: e.grille, entree: e.entree || { ...X.F.entree }, sortie: e.sortie || { ...X.F.sortie }, mat: e.mat || 'fer' }); FJ.cmd = M.F_COMMANDES.find(c => c.id === e.cmd) || FJ.cmd; FJ.exemple = null; });
FJ.refuse = () => refusStock(FJ, 'f-bandeau');
const fCan = $('f-can'), fx = fCan.getContext('2d'), WF = Math.ceil(X.F.W * CF + X.F.H * CF * KS), HF = Math.ceil(X.F.H * CF * KY + MARGE_F + 16);
fCan.style.width = WF + 'px'; fCan.style.height = HF + 'px'; fCan.width = WF * 2; fCan.height = HF * 2; Object.assign(fCan, { _ky: KY, _marge: MARGE_F, _ks: KS, _gy: X.F.H * CF });
{ const p = $('f-plateau'); p.style.left = (268 + (1296 - WF) / 2) + 'px'; p.style.top = (16 + (984 - HF) / 2) + 'px'; }
// v19 : la grille continue sous toute la zone de travail ; les cases hors de la ligne sont plus sombres (on ne peut rien y poser).
{ const p = $('f-plateau'), fo = $('f-fond'), FW = 1296, FH = 780, ox = parseFloat(p.style.left) - 268, oy = parseFloat(p.style.top) - 70;
  fo.style.width = FW + 'px'; fo.style.height = FH + 'px'; fo.width = FW * 2; fo.height = FH * 2;
  const g = fo.getContext('2d'); g.scale(2, 2);
  const C = CF, W = X.F.W, H = X.F.H, P = (gx, gy) => [ox + gx + (H * C - gy) * KS, oy + gy * KY + MARGE_F];
  const quad = (a, b, c, d) => { g.beginPath(); g.moveTo(...a); g.lineTo(...b); g.lineTo(...c); g.lineTo(...d); g.closePath(); };
  for (let y = -10; y < H + 10; y++) for (let x = -16; x < W + 16; x++) {
    if (x >= 0 && y >= 0 && x < W && y < H) continue;
    const X0 = x * C, Y0 = y * C, a = P(X0 + 1.5, Y0 + 1.5), b = P(X0 + C - 1.5, Y0 + 1.5), c = P(X0 + C - 1.5, Y0 + C - 1.5), d = P(X0 + 1.5, Y0 + C - 1.5);
    if (Math.max(a[0], b[0], c[0], d[0]) < -2 || Math.min(a[0], b[0], c[0], d[0]) > FW + 2 || a[1] > FH + 2 || c[1] < -2) continue;
    const v = ((x * 7 + y * 13) % 5 + 5) % 5 / 5;
    quad(a, b, c, d); g.fillStyle = 'rgb(' + Math.round(8 + v * 2) + ',' + Math.round(17 + v * 3) + ',' + Math.round(30 + v * 4) + ')'; g.fill();
    g.lineWidth = 1.2; g.strokeStyle = 'rgba(0,0,0,.6)'; g.stroke();
    g.lineWidth = .8; g.strokeStyle = 'rgba(120,190,255,.1)'; g.beginPath(); g.moveTo(...d); g.lineTo(...a); g.lineTo(...b); g.stroke();
  }
  // le bord de la ligne : un liseré, pour voir où s'arrêtent les cases utilisables
  quad(P(0, 0), P(W * C, 0), P(W * C, H * C), P(0, H * C)); g.lineWidth = 1.5; g.strokeStyle = 'rgba(120,190,255,.22)'; g.stroke();
}
const F_TOUS = ['tapis', 'tapis2', 'pont', 'aiguilleur', 'aiguilleur2', 'coupeuse', 'coupeuse2', 'formeuse', 'formeuse2', 'presse', 'tourneuse', 'tourneuse2', 'empileuse', 'empileuse2', 'peintre', 'peintre2', 'pompe', 'tuyau', 'melangeur', 'poubelle'];
// v14 : le menu montre des familles ; un clic ouvre le sous-menu de toutes leurs générations et variantes.
// v18 (D388) : huit familles ; chaque machine a ses réglages (Coupeuse, Tourneuse, Empileuse, Peintre, Gen. 1 et Gen. 2).
const FAMILLES = ['tapis', 'aiguilleur', 'coupeuse', 'formeuse', 'presse', 'tourneuse', 'empileuse', 'peintre', 'bain', 'poubelle'];
const NOM_FAM = { tapis: 'Tapis', aiguilleur: 'Aiguilleur', coupeuse: 'Coupeuse', formeuse: 'Formeuse', presse: 'Presse', tourneuse: 'Tourneuse', empileuse: 'Empileuse', peintre: 'Peintre', bain: 'Bains', poubelle: 'Poubelle' };
const variantes = f => F_TOUS.filter(k => fm(k) === f);
const possedees = f => variantes(f).filter(k => FJ.stock[k] > 0 || Object.values(FJ.plan.grille).some(c => c.k === k));
let FAM_LISTE = FAMILLES.slice();
// Ce qui distingue chaque variante, en une ligne.
const TRAIT = { tapis: '1 case par cycle', tapis2: '2 cases par cycle', pont: 'deux flux se croisent, dessus et dessous', aiguilleur: 'une pièce sur deux part sur le côté', aiguilleur2: 'une sur deux, ou trier la pièce attendue',
  coupeuse: 'garde l’est ou le nord : l’autre moitié en débris', coupeuse2: '2 cases · garde les deux moitiés, ou échange l’ouest',
  presse: 'écrase le haut dans le bas, en largeur ou en longueur',
  formeuse: 'presse sa matrice ; le reste en débris', formeuse2: '5 matrices ; le reste sort sur le côté',
  tourneuse: '¼ de tour (rond) ou demi-tour', tourneuse2: 'les deux sens, ⅛ de tour, ou recentrer', empileuse: 'dépiler, empiler ou marier bout à bout', empileuse2: '+ marier côte à côte, poser des tenons',
  peintre: 'teint l’étage du dessus', peintre2: 'le dessus, tout, ou émailler', pompe: 'bain rouge, vert ou bleu', tuyau: 'porte un bain', melangeur: 'mélange deux bains', poubelle: 'prend tout, illimitée' };
const chiffresVar = k => { const o = M.F_OUTILS[k]; return (o.t ? o.t + ' cycles · ' : '') + fmt(o.mw, o.mw < 1 ? 2 : 1) + ' MW'; };
let F_LISTE = F_TOUS.slice();
// D1636 : ouverte pour une commande spéciale : un prototype à rendre, avec le matériel prêté et une contrainte. Rien n'est
// pris sur les machines du joueur, et son montage sauvegardé ne bouge pas.
const JS = (window.JEU && window.JEU.speciale) || null;
/** Ce que la commande compte : les cases du plateau, ou les pas par objet. */
const mesureS = f => f ? FJ.prev.m.surface : JS.mesure === 'pas' ? AJ.prev.m.rythme : Object.keys(AJ.plan.grille).length;
const etoilesS = v => JS.paliers.filter(p => v <= p + 1e-6).length;
const perteS = () => JS.perte_max == null || FJ.prev.m.perte * 100 <= JS.perte_max + 1e-6;
/** Le bloc de la commande : qui la passe et ce qui est demandé, puis les trois paliers et où en est ce prototype. */
function blocS(f) {
  const ok = valide(f) && (!f || perteS()), v = ok ? mesureS(f) : null, n = ok ? etoilesS(v) : 0;
  const qui = '<b>' + JS.qui + '</b><p>' + JS.mot + '</p><ul>' + JS.demandes.map(d => '<li>' + d + '</li>').join('') + '</ul>';
  const paliers = JS.paliers.map((p, i) => '<div class="palier' + (n > i ? ' pris' : '') + (JS.etoiles > i ? ' paye' : '') + '"><i>' + '★'.repeat(i + 1) + '</i><span>' + fmt(p) + ' ' + JS.unite + (i < 2 ? ' au plus' : '') + '</span><em>' + (JS.etoiles > i ? 'payée' : JS.gains[i]) + '</em></div>').join('');
  for (const [boite, h] of [[$(f ? 'f-ex' : 'a-ex'), qui], [$(f ? 'f-paliers' : 'a-paliers'), paliers]]) if (boite.dataset.h !== h) { boite.dataset.h = h; boite.classList.add('speciale'); boite.innerHTML = h; }
}
const majListeF = () => { F_LISTE = F_TOUS.filter(k => FJ.stock[k] > 0 || Object.values(FJ.plan.grille).some(c => c.k === k)); FAM_LISTE = FAMILLES.filter(f => variantes(f).some(k => F_LISTE.includes(k))); for (const f of FAMILLES) if (!FJ.var[f] || !F_LISTE.includes(FJ.var[f])) FJ.var[f] = variantes(f).find(k => F_LISTE.includes(k)) || variantes(f)[0]; };
const larg2 = k => !!(M.F_OUTILS[k] && M.F_OUTILS[k].larg === 2);
const F_REFS = {};
for (const [id, ex] of Object.entries(X.faconneuse)) {
  const cmdX = M.F_COMMANDES.find(c => c.id === ex.commande), S = M.fDepart({ ...X.F, entree: { ...X.F.entree, moule: ex.moule || 'lingot' }, sortie: ex.sortie || X.F.sortie, grille: ex.grille, mat: cmdX.matieres[0] }, cmdX);
  for (let i = 0; i < 4000 && !S.fini && !S.bloque; i++) M.fPas(S);
  F_REFS[id] = { court: ex.court, cmd: ex.commande, m: M.fMesures(S) };
}
// Mesures condensées dans la fiche (v10) ; Temps = temps de production en jeu (D356).
const F_MES = [
  { cle: 'temps', nom: 'Temps', u: 's par coulée', f: v => fmt(v, 1) },
  { cle: 'piecesParLingot', nom: 'Pièces', u: 'par coulée', f: v => fmt(v, 2), plus: true },
  { cle: 'perte', nom: 'Perte', u: '% du métal', f: v => fmt(v * 100) + ' %' },
  { cle: 'mw', nom: 'Puissance', u: 'MW', f: v => fmt(v, 1) },
  { cle: 'surface', nom: 'Surface', u: 'cases', f: v => fmt(v) },
  { cle: 'outils', nom: 'Machines', u: 'posées', f: v => fmt(v) },
];
function mesuresF(boite, defs, toi, ref) {
  boite.innerHTML = defs.map(d => {
    let cmp = '<i>&nbsp;</i>';
    if (toi && ref) { const diff = toi[d.cle] - ref[d.cle], mieux = d.plus ? diff > 0 : diff < 0; cmp = Math.abs(diff) < 1e-6 ? '<i>= sauvegardée</i>' : `<i class="${mieux ? 'mieux' : 'moins'}">${diff > 0 ? '+' : '−'}${d.f(Math.abs(diff))} vs sauvée</i>`; }
    const tt = d.cle === 'temps' && toi ? 'Temps de production en jeu (D356) : ' + formuleT(true, { m: toi }) : d.nom + ' : ' + d.u;
    return `<div class="mes" title="${tt}"><span class="k">${d.nom}</span><b>${toi ? d.f(toi[d.cle]) : '—'}</b><small>${d.u}</small>${cmp}</div>`;
  }).join('');
}
const F_DEFS = [
  { cle: 'piecesParLingot', nom: 'Pièces', u: 'par coulée', f: v => fmt(v, 2) },
  { cle: 'perte', nom: 'Perte', u: '% du métal', f: v => fmt(v * 100) + ' %' },
  { cle: 'cyclesParLingot', nom: 'Cycles', u: 'du test par coulée', f: v => fmt(v, 1) },
  { cle: 'mw', nom: 'Puissance', u: 'MW', f: v => fmt(v, 1) },
  { cle: 'surface', nom: 'Surface', u: 'cases', f: v => fmt(v) },
  { cle: 'outils', nom: 'Machines', u: 'posées', f: v => fmt(v) },
];
function prevoirF() {
  const S = M.fDepart(clone(FJ.plan), FJ.cmd);
  for (let i = 0; i < 4000 && !S.fini && !S.bloque; i++) M.fPas(S);
  FJ.prev = { S, m: M.fMesures(S) };
}
const TAILLE = { vis: [1, 1, 1], fil: [2, 1, 1], plaque: [2, 2, 1], barre: [4, 1, 1], disque: [2, 2, 1], tuyau: [2, 2, 1], poutre: [4, 2, 2], ipn: [4, 4, 4] };
function construitF() {
  const ry = $('f-rayon'); ry.innerHTML = ''; majListeF(); ry.classList.toggle('serre', FAM_LISTE.length > 8 || !!FJ.sous);
  FAM_LISTE.forEach((f, i) => {
    const k = FJ.var[f], o = M.F_OUTILS[k], b = el('button', 'machine'), nb = possedees(f).length, tient = FJ.outil && fm(FJ.outil) === f;
    b.innerHTML = `<kbd>${i + 1}</kbd>${nb > 1 ? '<span class="gen">' + nb + ' sortes</span>' : ''}<canvas width="64" height="46"></canvas><b>${NOM_FAM[f]}</b><span class="var${o.gen === 2 ? ' g2' : ''}">${nb > 1 ? (o.nom !== NOM_FAM[f] ? o.nom + ' · ' : '') + 'Gen. ' + o.gen : ''}</span><span class="prix">${libresTxt(FJ, k)}</span>`;
    b.title = NOM_FAM[f] + (nb > 1 ? ' : un clic ouvre tes ' + nb + ' sortes.' : ' : un clic la prend.') + ' [' + (i + 1) + '] : prendre ' + nomGen(k) + '.';
    b.setAttribute('aria-pressed', !!tient || FJ.sous === f);
    if (reste(FJ, k) <= 0) b.classList.add('epuise');
    b.onclick = () => { FJ.sel = null; if (nb > 1) FJ.sous = FJ.sous === f ? null : f; else { FJ.sous = null; FJ.outil = FJ.outil === k ? null : k; } construitF(); };
    b.dataset.fam = f;
    ry.appendChild(b);
    vignette(b.querySelector('canvas'), (c, w, h) => vignetteSorte(c, w, h, k));
  });
  sousMenu();
  const wk = $('f-worker'); wk.innerHTML = '';
  for (const [v, nom] of [[false, 'Débutant'], [true, 'Équipé']]) {
    const b = el('button', 'btn2', nom); b.setAttribute('aria-pressed', FJ.equipe === v);
    b.title = v ? 'Maquette : un Worker qui a déjà acheté beaucoup de machines' : 'Conditions réelles : un Worker qui commence';
    b.onclick = () => { if (FJ.equipe === v) return; FJ.equipe = v; FJ.stock = { ...STOCK_F[v ? 'equipe' : 'debutant'] }; FJ.outil = null; FJ.niveau = v ? 25 : 1; completer(FJ, true); if (FJ.n >= nbLignes(FJ.niveau)) { rangeF(); sorsF(0); } construitEntete(); construitF(); ecrireMem(); if (depasse(FJ)) flash('f-bandeau', 'Tes lignes utilisent plus de machines que ce Worker n’en a : retire-en avant d’en poser d’autres.'); };
    wk.appendChild(b);
  }
  if (JS) $('f-aide').textContent = JS.pret; else $('f-aide').textContent = (window.JEU ? 'Tes machines libres pour cette ligne : ' : FJ.equipe ? 'Worker équipé, bâtiment niveau 25 (3 lignes) : ' : 'Worker débutant, bâtiment niveau 1 (une ligne) : ') + F_LISTE.filter(k => FJ.stock[k] > 0 && isFinite(FJ.stock[k])).map(k => FJ.stock[k] + ' ' + (k === 'tapis' ? 'tapis' : nomGen(k).toLowerCase().replace(/^(\S+)( rapide)?/, (m, w, r) => FJ.stock[k] > 1 ? (/[sx]$/.test(w) ? w : /au$/.test(w) ? w + 'x' : w + 's') + (r ? r + 's' : '') : m))).join(', ') + ' ; poubelle illimitée.';
  const ex = $('f-ex'); if (!JS) ex.innerHTML = '';
  if (JS) $('f-ex-t').textContent = 'Commande spéciale';
  else { const id = 'barres_g1', e = X.faconneuse[id], b = el('button', 'exemple', `<b>${e.nom}</b><span>Le montage du tutoriel, avec le stock du départ : une Coupeuse Gen. 1 et une Empileuse, la moitié du fer en débris. À toi de perdre moins. Un clic le pose sur cette ligne.</span>`);
    b.title = e.note; b.setAttribute('aria-pressed', FJ.exemple === id); b.onclick = () => poseExempleF(id); ex.appendChild(b); }
  // fiche : plan et taille attendue de l'élément
  const ok = FJ.etape >= 1, cmd = FJ.cmd;
  $('f-fiche-nom').textContent = ok ? cmd.nom + (FJ.etape >= 2 ? ' ' + deMat(FJ.plan.mat) : '') : 'Produit à choisir';
  $('f-fiche-code').textContent = ok ? 'sortie' : '';
  vignette($('f-taille'), (c, w, h) => tailleAttendue(c, w, h));
  const n = ok ? M.QUARTS[cmd.id] : 0, met = ok ? M.F_MATIERES[FJ.etape >= 2 ? FJ.plan.mat || 'fer' : cmd.matieres[0]].court : '', mo = M.formeMoule(FJ.plan), bon = !ok || M.MOULES[cmd.moule].g === mo.g && (cmd.g === 'rect' || (FJ.plan.entree.moule || 'lingot') === cmd.moule) || parFormeuse(cmd);
  const bainsTxt = ok && cmd.bains ? ' Bain' + (cmd.bains.length > 1 ? 's' : '') + ' : ' + cmd.bains.map(t => NOM_T[t]).join(' et ') + (cmd.bains.length > 1 ? ' (un Mélangeur en fait du ' + NOM_T[M.melange(...cmd.bains)] + ')' : '') + '.' : '';
  $('f-plan-k').textContent = mo.nom + ' · 16 cubes';
  $('f-taille-t').innerHTML = !ok ? 'Clique la <b>sortie</b> sur le plateau et choisis ce que la ligne produit : la pièce s’affiche ici.'
    : `<b>${cmd.nom}</b> <span class="code-f" title="${cmd.code}">${cmd.dims}</span> : ${n} cube${n > 1 ? 's' : ''} ${deMat(met)}${cmd.code.includes('P-') ? ' posé sur un tenon' : ''}, ${cmd.g === 'rect' ? 'où qu’ils soient sur le plateau' : 'dans n’importe quel sens'}. ` + (bon ? (n > 16 ? `Une coulée donne 16 cubes : il en faut ${fmt(n / 16)} pour ${cmd.un}, à marier entre elles. Chaque cube qui n’arrive pas à la sortie est perdu.` : `Chaque coulée donne 16 cubes, de quoi faire ${fmt(16 / n)} ${PLURIEL[cmd.id] || cmd.nom.toLowerCase()} : chaque cube qui n’arrive pas à la sortie est perdu.`) : `<b style="color:#ffb547">Il faut le moule « ${M.MOULES[cmd.moule].nom.toLowerCase()} »</b> : choisis-le sur l’entrée.`) + bainsTxt;
  vignette($('f-plan'), (c, w, h) => planLingot(c, w, h));
  const chm = $('f-chemins'); chm.innerHTML = '';
  const connus = ok ? cmd.chemins.filter(w => w.machines.every(k => FJ.stock[k] > 0) && (!w.moule || moulesDe().includes(w.moule))) : [];
  if (ok && !connus.length) chm.appendChild(el('p', 'chemin-vide', 'Aucun chemin connu avec tes machines pour ce produit : de nouvelles machines t’en ouvriront.'));
  if (ok) for (const w of connus) {
    const cle = [...new Set(w.machines)].sort().join();
    const exId = w.ex && X.faconneuse[w.ex] ? w.ex : Object.keys(X.faconneuse).find(id => { const e = X.faconneuse[id]; return e.commande === cmd.id && [...new Set(Object.values(e.grille).filter(c => !c.de && c.k !== 'tapis' && c.k !== 'poubelle').map(c => c.k))].sort().join() === cle; });
    const besoin = {};
    if (exId) { for (const c of Object.values(X.faconneuse[exId].grille)) if (!c.de && c.k !== 'poubelle') besoin[c.k] = (besoin[c.k] || 0) + 1; }
    else w.machines.forEach(k => { besoin[k] = (besoin[k] || 0) + 1; });
    const manquent = Object.entries(besoin).filter(([k, q]) => (FJ.stock[k] || 0) < q).map(([k, q]) => { const m = q - (FJ.stock[k] || 0); return m + ' ' + (k === 'tapis' ? 'tapis' : nomGen(k).toLowerCase().replace(/^(\S+)/, x => m > 1 ? x + 's' : x)); });
    const d = el('div', 'chemin' + (manquent.length ? ' manque' : ''), `<span class="ch-m">${w.machines.map(() => '<canvas width="30" height="24"></canvas>').join('')}</span><span class="ch-t">${w.txt}${exId && !JS ? '<small class="ch-c">' + chiffresChemin(F_REFS[exId].m) + '</small>' : ''}<small>${JS ? '' : manquent.length ? 'Il te manque : ' + manquent.join(', ') : 'Tu as ces machines'}</small></span>`);
    if (exId && !JS) { const b = el('button', 'btn2', 'Poser'); b.title = 'Poser ce montage sur la ligne (' + X.faconneuse[exId].note + ')'; b.onclick = () => poseExempleF(exId); d.appendChild(b); }
    d.querySelectorAll('canvas').forEach((cv, i) => { cv.title = nomGen(w.machines[i]); vignette(cv, (c, ww, hh) => { if (surT(w.machines[i])) { c.save(); c.scale(.6, .6); vignetteSorte(c, ww / .6, hh / .6, w.machines[i]); c.restore(); } else vignetteMachine(c, ww, hh, w.machines[i]); }); });
    chm.appendChild(d);
  }
  $('f-test-k').textContent = M.F_TEST + ' coulées';
  majF(); majPop();
  if (EP) EP.construit();
}
// La taille attendue : le bloc qu'il faut obtenir, puis la pièce qu'il devient.
// D1441 : sur une planche réduite, les légendes des croquis grandissent aussi.
const petit = () => document.documentElement.classList.contains('petit');
function tailleAttendue(ctx, w, h) {
  const leg = petit() ? "600 16px 'Exo 2'" : "600 12px 'Exo 2'", card = petit() ? '700 15px Rajdhani' : '700 10px Rajdhani';
  ctx.fillStyle = '#071526'; ctx.fillRect(0, 0, w, h);
  ctx.strokeStyle = 'rgba(120,190,255,.08)'; for (let x = 0; x < w; x += 12) { ctx.beginPath(); ctx.moveTo(x + .5, 0); ctx.lineTo(x + .5, h); ctx.stroke(); } for (let y = 0; y < h; y += 12) { ctx.beginPath(); ctx.moveTo(0, y + .5); ctx.lineTo(w, y + .5); ctx.stroke(); }
  ctx.textAlign = 'center';
  if (FJ.etape < 1) { ctx.font = '700 40px Rajdhani'; ctx.fillStyle = 'rgba(95,224,160,.5)'; ctx.fillText('?', w / 2, h / 2 + 4); ctx.font = leg; ctx.fillStyle = '#9db9d8'; ctx.fillText('Choisis le produit sur la sortie', w / 2, h / 2 + 30); return; }
  const c = FJ.cmd, rond = c.g === 'rond';
  dessineCmd(ctx, c, 78, rond ? 104 : 112, rond ? 30 : 34);
  ctx.font = leg; ctx.fillStyle = '#9db9d8'; ctx.fillText('de biais', 78, 166);
  dessineCmd(ctx, c, 226, 88, rond ? 25 : 30, 'dessus');
  ctx.font = card; ctx.fillStyle = petit() ? '#9db9d8' : '#6f8aa8'; ctx.fillText('N', 226, 40); ctx.fillText('S', 226, 142); ctx.fillText('O', 164, 92); ctx.fillText('E', 288, 92);
  ctx.font = leg; ctx.fillStyle = '#9db9d8'; ctx.fillText('vue de dessus', 226, 166);
}
const chiffresChemin = m => (m.perte ? 'perte ' + fmt(m.perte * 100) + ' %' : 'rien de perdu') + ' · ' + fmt(m.piecesParLingot, m.piecesParLingot % 1 ? 2 : 0) + ' par coulée · ' + m.surface + ' cases · ' + fmt(m.mw, 1) + ' MW';
function poseExempleF(id) {
  const e = X.faconneuse[id], avant = JSON.stringify({ grille: FJ.plan.grille });
  FJ.plan.grille = clone(e.grille);
  if (refusStock(FJ, 'f-bandeau')) { FJ.plan.grille = JSON.parse(avant).grille; return; }
  FJ.plan.grille = JSON.parse(avant).grille; FJ.noter();
  const cmd = M.F_COMMANDES.find(c => c.id === e.commande);
  Object.assign(FJ.plan, { grille: clone(e.grille), entree: { ...X.F.entree, moule: e.moule || 'lingot' }, sortie: { ...(e.sortie || X.F.sortie) }, mat: cmd.matieres[0] });
  FJ.cmd = cmd; FJ.sel = null; FJ.etape = 2; FJ.change(); FJ.exemple = id; construitF();
}
// v10 : réglages de la machine choisie, ouverts sur elle (posée à l'instant ou cliquée mains vides).
const COURT_R = { largeur: 'En largeur', longueur: 'En longueur', marier: 'Bout à bout', marier_l: 'Côte à côte', plaque: 'Plaque', disque: 'Disque', barre: 'Barre', vis: 'Vis', engrenage: 'Engrenage', croisillon: 'Croisillon', helice: 'Hélice', est: 'Garder l’est', nord: 'Garder le nord', oe: 'Ouest | est', ns: 'Nord | sud', echange: 'Échanger', quart: '↻ 90°', huit: '↻ 45°', centre: 'Centrer', depiler: 'Dépiler', empiler: 'Empiler', tenons: 'Tenons', tout: 'Tout', email: 'Émail', alterne: 'Une sur deux', trier: 'Trier', horaire: '↻ 90°', anti: '↺ 90°', demi: 'Demi-tour', r: 'Rouge', g: 'Vert', b: 'Bleu', produit: 'Produit', tranche: 'Tranche 2', te: 'T + É', tl: 'T + L', le: 'L + É', travers: 'Travers', long: 'Longueur', epaisseur: 'Épaisseur', dessus: 'Dessus', cote: 'À côté', I: 'Profil I', tole: 'Tôle', piece: 'Pièce' };
const ETIQ_R = { horaire: '↻ 90°', anti: '↺ 90°', demi: '180°', r: 'ROUGE', g: 'VERT', b: 'BLEU', produit: 'PRODUIT', tranche: 'TRANCHE 2', te: 'T + É', tl: 'T + L', le: 'L + É', travers: 'EN TRAVERS', long: 'LONGUEUR', epaisseur: 'ÉPAISSEUR', dessus: 'DESSUS', cote: 'À CÔTÉ', I: 'PROFIL I', tole: 'TÔLE' };
function cadreMachine(k) {
  const c = FJ.plan.grille[k], [x, y] = M.xy(k), C = CF;
  if (!larg2(c.k)) return { x0: x * C, y0: y * C, w: C, h: C };
  const s2 = M.fSec(x, y, c.d);
  return { x0: Math.min(x, s2.x) * C, y0: Math.min(y, s2.y) * C, w: (Math.abs(s2.x - x) + 1) * C, h: (Math.abs(s2.y - y) + 1) * C };
}
const DIRS = ['vers la droite', 'vers le bas', 'vers la gauche', 'vers le haut'];
function placePop(pop, x0, y0, w, h, zh, bas) {
  placePop.der = [x0, y0, w, h, zh];
  const haut = sy35(y0 + 6, zh), dessous = bas ?? haut < 230;
  pop.classList.toggle('bas', dessous);
  const z = +getComputedStyle(pop).zoom || 1; // agrandi (petit) : sa place se compte dans sa propre échelle
  pop.style.left = Math.max(170, Math.min(WF - 170, sx35(x0 + w / 2, y0 + h / 2))) / z + 'px';
  pop.style.top = (dessous ? sy35(y0 + h - 5) + 14 : haut - 12) / z + 'px';
}
const rangSens = d => `<div class="pop-sens"><span class="k">Sens <kbd>R</kbd> ou [flèches]</span>${[0, 1, 2, 3].map(k => `<button data-d="${k}" aria-pressed="${d === k}" title="Orienter ${DIRS[k]}">${ICO.fl(k)}</button>`).join('')}</div>`;
const rangCote = c => `<div class="pop-sens"><span class="k">${fm(c.k) === 'empileuse' ? (M.mode(c).depile ? 'Dépiler : le haut part (le rejet à l’opposé)' : 'Le rejet part') : (M.reglage(c) || {}).tri ? 'Le reste part' : M.estAig(c.k) ? 'Un sur deux part' : 'Le rejet part'} <kbd>C</kbd></span><button class="cote" data-s="g" aria-pressed="${c.s === 'g'}" title="À gauche">${ICO.fl((c.d + 3) % 4)} gauche</button><button class="cote" data-s="d" aria-pressed="${c.s !== 'g'}" title="À droite">droite ${ICO.fl((c.d + 1) % 4)}</button></div>`;
function changerCote(sc) { const k = FJ.sel, c = FJ.plan.grille[k]; if (!c || (c.s || 'd') === sc) return; FJ.noter(); c.s = sc; FJ.cote[c.k] = sc; FJ.exemple = null; FJ.change(); }
function finPop(pop) {
  pop.querySelectorAll('[data-s]').forEach(b => { b.onclick = () => changerCote(b.dataset.s); });
  pop.hidden = false;
  { const r = pop.getBoundingClientRect(), p = $('f-plateau').getBoundingClientRect(); if (r.top < p.top - 2 && !pop.classList.contains('bas') && placePop.der) placePop(pop, ...placePop.der, true); }
  info(null, null);
  if (EP) EP.place(pop, dessous => placePop(pop, ...placePop.der, dessous));
  pop.querySelector('.pop-x').onclick = () => { FJ.sel = null; majPop(); };
  pop.querySelectorAll('[data-d]').forEach(b => { b.onclick = () => orienterSel(+b.dataset.d); });
  pop.hidden = false;
}
function majPop() {
  outilsF();
  const pop = $('f-pop'), k = FJ.sel, C = CF, P = FJ.plan;
  if (EP && (k === 'sortie' || k === 'entree')) { pop.hidden = true; return EP.impose(k); }
  if (k === 'sortie' || k === 'entree') {
    const q = P[k]; pop.className = 'pop large'; placePop(pop, q.x * C, q.y * C, C, C, 24);
    if (k === 'sortie') {
      pop.innerHTML = `<div class="pop-t">Sortie<span class="k">produit attendu</span><button class="pop-x" title="Fermer [Échap]" aria-label="Fermer">×</button></div><div class="pop-s">${cmdsW().map(c => `<button data-c="${c.id}" aria-pressed="${FJ.etape >= 1 && FJ.cmd === c}" title="${c.nom} : ${c.dims}, en ${c.matieres.join(' ou ')}${c.bains ? ', bain ' + c.bains.map(t => NOM_T[t]).join(' et ') : ''}"><canvas width="44" height="32"></canvas>${c.nom}</button>`).join('')}</div><p class="pop-d">${FJ.etape === 0 ? '1 · Choisis d’abord ce que la ligne produit : seule cette pièce passera la sortie.' : 'Seule cette pièce passe la sortie. Glisse la sortie pour la déplacer.'}</p>`;
      pop.querySelectorAll('[data-c]').forEach(b => {
        const c = M.F_COMMANDES.find(x => x.id === b.dataset.c);
        vignette(b.querySelector('canvas'), (cx, ww, hh) => dessineCmd(cx, c, ww / 2, hh / 2 + 4, 9));
        b.onclick = () => {
          FJ.noter(); FJ.cmd = c; if (!c.matieres.includes(P.mat)) P.mat = c.matieres[0]; P.entree = { ...P.entree, moule: moulesDe().includes(c.moule) ? c.moule : 'lingot' };
          if (FJ.etape < 1) FJ.etape = 1;
          FJ.sel = FJ.etape < 2 ? 'entree' : null; FJ.exemple = null; FJ.change();
        };
      });
    } else {
      const ok = FJ.etape >= 1, mos = moulesDe();
      pop.innerHTML = `<div class="pop-t">Entrée<span class="k">coulée qui entre</span><button class="pop-x" title="Fermer [Échap]" aria-label="Fermer">×</button></div><div class="pop-s" style="grid-template-columns:1fr 1fr">${Object.entries(M.F_MATIERES).map(([id, m]) => `<button data-m="${id}" aria-pressed="${FJ.etape >= 2 && P.mat === id}" ${ok && (JS ? id === window.JEU.piece.metal : FJ.cmd.matieres.includes(id)) ? '' : 'disabled'} title="${ok && !FJ.cmd.matieres.includes(id) ? 'Pas de ' + FJ.cmd.nom.toLowerCase() + ' en ' + m.court + '' : m.nom}"><canvas width="44" height="32"></canvas>${m.nom}</button>`).join('')}</div><p class="pop-l">Moule de la Fonderie</p><div class="pop-s" style="grid-template-columns:repeat(3,1fr)">${mos.map(id => { const q = M.MOULES[id]; return `<button data-mo="${id}" aria-pressed="${(P.entree.moule || 'lingot') === id}" title="${q.nom} ${q.dims} : ${q.role}"><canvas width="44" height="32"></canvas>${q.nom}</button>`; }).join('')}</div>${rangSens(P.entree.d)}<p class="pop-d">${ok ? (FJ.etape === 1 ? '2 · ' : '') + 'Une coulée tous les 4 cycles, venue de la Fonderie : ' + M.formeMoule(P).nom.toLowerCase() + ' ' + M.formeMoule(P).dims + ', 16 cubes sur un plateau à sa forme.' + (mos.length < 2 ? ' D’autres moules viendront avec la Fonderie.' : '') + ' Glisse l’entrée pour la déplacer.' : 'Configure d’abord la sortie : le produit décide du métal.'}</p>`;
      pop.querySelectorAll('[data-m]').forEach(b => {
        vignette(b.querySelector('canvas'), (cx, ww, hh) => dessineForme(cx, M.formeMoule(P).f, ww / 2, hh / 2 + 4, 9, 'iso', true, b.dataset.m, P.entree.moule || 'lingot'));
        b.onclick = () => { FJ.noter(); P.mat = b.dataset.m; FJ.etape = 2; FJ.sel = null; FJ.exemple = null; FJ.change(); };
      });
      pop.querySelectorAll('[data-mo]').forEach(b => {
        vignette(b.querySelector('canvas'), (cx, ww, hh) => dessineForme(cx, M.MOULES[b.dataset.mo].f, ww / 2, hh / 2 + 4, 8, 'iso', true, P.mat, b.dataset.mo));
        b.onclick = () => { if ((P.entree.moule || 'lingot') === b.dataset.mo) return; FJ.noter(); P.entree = { ...P.entree, moule: b.dataset.mo }; FJ.exemple = null; FJ.sel = 'entree'; FJ.change(); };
      });
    }
    return finPop(pop);
  }
  const c = k && P.grille[k];
  if (!c || c.de) { FJ.sel = null; pop.hidden = true; return; }
  const o = M.F_OUTILS[c.k], regs = o.reglages, r = M.reglage(c);
  if (surT(c.k)) { const [x, y] = M.xy(k); pop.className = 'pop' + (c.k === 'aiguilleur2' ? ' large' : ''); placePop(pop, x * C, y * C, C, C, 14); }
  else { const { x0, y0, w, h } = cadreMachine(k); pop.className = 'pop' + (o.deuxM ? ' large' : ''); placePop(pop, x0, y0, w, h, HAUT_M[c.k]); }
  const rang = (cle, sel) => `<div class="pop-r" style="--n:${Math.min(o.deuxM ? 6 : 4, Object.keys(regs).length)}">${Object.entries(regs).map(([id, q]) => `<button data-${cle}="${id}" aria-pressed="${sel === id}" title="${q.nom} : ${q.role}"><canvas width="40" height="30"></canvas>${COURT_R[id] || q.nom}</button>`).join('')}</div>`, r2 = M.reglage2(c);
  pop.innerHTML = `<div class="pop-t">${o.nom}${['tapis', 'trieur', 'poubelle'].includes(c.k) ? '' : '<span class="gen g' + o.gen + '">Gen. ' + o.gen + '</span>'}<span class="k">${regs ? (c.k === 'pompe' ? 'bain' : c.k === 'aiguilleur2' ? 'ce qui passe' : fm(c.k) === 'tourneuse' ? 'sens' : o.bain ? 'réglage · bain ' + (FJ.S.bains && FJ.S.bains.machine[k] ? NOM_T[FJ.S.bains.machine[k]] : 'aucun') : 'réglage') : o.bain ? 'bain : ' + (FJ.S.bains && FJ.S.bains.machine[k] ? NOM_T[FJ.S.bains.machine[k]] : 'aucun') : ''}</span><button class="pop-x" title="Fermer [Échap]" aria-label="Fermer">×</button></div>`
    + (regs ? (o.deuxM ? '<p class="pop-l">Matrice 1</p>' + rang('r', c.r) + '<p class="pop-l">Matrice 2</p>' + rang('r2', c.r2) + `<p class="pop-d">${r.nom} : ${r.role} ; ${r2.nom} : ${r2.role}.</p>` : rang('r', c.r) + `<p class="pop-d">${r.nom} : ${r.role}.${r && r.tri ? ' Le reste part sur sa ' + (c.s === 'g' ? 'gauche' : 'droite') + ' (flèche orange).' : ''}</p>`) : `<p class="pop-d">${o.role}</p>`)
    + (o.cote || o.rejet ? rangCote(c) : '')
    + (!['poubelle', 'pompe', 'tuyau'].includes(c.k) ? rangSens(c.d) : '')
    + `<div class="pop-b"><button class="btn2" data-a="retirer" title="Retirer [Suppr] : revient au stock">${ICO.gomme}Retirer <kbd>Suppr</kbd></button></div>`;
  pop.querySelectorAll('[data-r],[data-r2]').forEach(b => {
    const deux = b.dataset.r2 != null, id = deux ? b.dataset.r2 : b.dataset.r, q = regs[id];
    vignette(b.querySelector('canvas'), (cx, ww, hh) => {
      if (c.k === 'aiguilleur2') return id === 'trier' ? dessineCmd(cx, FJ.cmd, ww / 2, hh / 2 + 3, 8) : vignetteAiguilleur(cx, ww / 2, hh / 2 - 3, 24);
      if (fm(c.k) === 'formeuse') return dessineCmd(cx, cmdDe(M.MATRICES[id].cmd), ww / 2, hh / 2 + 4, 8);
      pictoV16(cx, c.k, ww / 2, hh / 2, 26, id);
    });
    b.onclick = () => reglerSel(id, deux);
  });
  pop.querySelector('[data-a=retirer]').onclick = () => { const [x, y] = M.xy(k); FJ.sel = null; poseF(x, y, 'gomme'); };
  finPop(pop);
}
// Sens de ce qu'on tient, ou de l'élément choisi (null si ça ne s'oriente pas).
function dirCourant() {
  if (FJ.outil && FJ.outil !== 'gomme') return FJ.dir;
  if (FJ.sel === 'entree') return FJ.plan.entree.d;
  const c = FJ.sel && FJ.plan.grille[FJ.sel];
  return c && !['poubelle', 'pompe', 'tuyau'].includes(c.k) ? c.d : null;
}
function orienter(d) { if (FJ.outil && FJ.outil !== 'gomme') { FJ.dir = d; construitF(); } else orienterSel(d); }
function orienterSel(d) {
  const k = FJ.sel; if (!k || k === 'sortie') return;
  if (k === 'entree') { if (FJ.plan.entree.d === d) return; FJ.noter(); FJ.plan.entree = { ...FJ.plan.entree, d }; FJ.exemple = null; FJ.change(); return; }
  const c = FJ.plan.grille[k]; if (!c || c.d === d || c.k === 'poubelle') return;
  const [x, y] = M.xy(k);
  if (c.k === 'tapis') { FJ.noter(); FJ.plan.grille[k] = { ...c, d }; FJ.exemple = null; FJ.change(); return; }
  if (larg2(c.k)) { const s2 = M.fSec(x, y, d), q = FJ.plan.grille[s2.x + ',' + s2.y]; if (q && q.de !== k) return flash('f-bandeau', 'Pas la place pour tourner : la case voisine est occupée.'); }
  FJ.noter(); poseF(x, y, c.k, d, false, c.r, c.r2, c.s); FJ.sel = k; majPop();
}
// 7. Barre d'outils, à part des machines : main, retirer, sens, annuler, rétablir, vider.
function outilsF() {
  const bar = $('f-outils'); if (!bar) return; bar.innerHTML = '';
  const d = dirCourant();
  const grp = label => { const g = el('div', 'grp', label ? `<span class="k">${label}</span>` : ''); bar.appendChild(g); return g; };
  const bo = (g, html, titre, on, presse, off) => { const x = el('button', 'bo', html); x.title = titre; x.onclick = on; if (presse != null) x.setAttribute('aria-pressed', presse); if (off) x.disabled = true; g.appendChild(x); return x; };
  const g1 = grp('');
  bo(g1, ICO.main + 'Sélection <kbd>Échap</kbd>', 'Mains vides : un clic choisit une machine, un tapis, l’entrée ou la sortie ; glisser le déplace.', () => { FJ.outil = null; construitF(); }, !FJ.outil);
  bo(g1, ICO.gomme + 'Retirer <kbd>Suppr</kbd>', 'Retirer : un clic sur une machine ou un tapis le rend au stock. Clic droit : lâche ce que tu tiens ; les mains vides, il retire ce qui est sous la souris (ou l’élément choisi). [Suppr] retire l’élément choisi.', () => { FJ.outil = FJ.outil === 'gomme' ? null : 'gomme'; FJ.sel = null; construitF(); }, FJ.outil === 'gomme');
  const g2 = grp('Sens');
  for (let k = 0; k < 4; k++) bo(g2, ICO.fl(k), 'Orienter ' + DIRS[k] + ' (flèche du clavier)', () => orienter(k), d === k, d == null);
  bo(g2, ICO.tourner + 'Tourner <kbd>R</kbd>', 'Tourner d’un quart de tour ce que tu tiens ou ce que tu as choisi ([R] ou la molette)', () => orienter(((d ?? 0) + 1) % 4), null, d == null);
  const g3 = grp('');
  bo(g3, ICO.annuler, 'Annuler [Ctrl+Z]', () => FJ.annuler(), null, !FJ.hist.length);
  bo(g3, ICO.retablir, 'Rétablir [Ctrl+Y]', () => FJ.retablir(), null, !FJ.futur.length);
  bo(g3, ICO.vider + 'Vider', 'Retirer toutes les machines de la ligne', () => FJ.vider());
  bo(g3, '<span style="white-space:nowrap">' + (VUE_UNIE ? 'Voir les cubes' : 'Forme unique') + ' <kbd>F</kbd></span>', VUE_UNIE ? 'Revoir les cubes de chaque pièce [F]' : 'Voir chaque pièce d’un seul bloc, sans ses cubes [F]', () => basculeUnie(), VUE_UNIE);
  g3.style.borderRight = '0';
  bar.appendChild(el('span', 'aide', 'Clic : choisir · Glisser : déplacer · [R], [flèches], molette : orienter · Clic droit : lâcher, puis retirer'));
}
function reglerSel(id, deux) {
  const k = FJ.sel, c = FJ.plan.grille[k]; if (!c || (deux ? c.r2 : c.r) === id) return;
  const [x, y] = M.xy(k);
  FJ.noter(); M.fRegler(FJ.plan, x, y, id, deux); FJ.reglage[c.k] = c.r; if (c.r2) FJ.reglage2[c.k] = c.r2; FJ.exemple = null; FJ.change();
}
function tournerSel() { const d = dirCourant(); if (d != null) orienter((d + 1) % 4); }
// Fiche : ce que devient la coulée selon la machine et son réglage ; la perte en orange.
function planLingot(ctx, w, h) {
  ctx.fillStyle = '#071526'; ctx.fillRect(0, 0, w, h);
  ctx.strokeStyle = 'rgba(120,190,255,.08)'; for (let x = 0; x < w; x += 12) { ctx.beginPath(); ctx.moveTo(x + .5, 0); ctx.lineTo(x + .5, h); ctx.stroke(); } for (let y = 0; y < h; y += 12) { ctx.beginPath(); ctx.moveTo(0, y + .5); ctx.lineTo(w, y + .5); ctx.stroke(); }
  ctx.textAlign = 'center';
  const pl = FJ.plan.entree.moule || 'lingot', mo = M.formeMoule(FJ.plan), L = mo.f, mat = FJ.plan.mat || 'fer', G = M.GEO[mo.g];
  const garde = A => L.map(l => l.map((p, i) => A.includes(i) ? p : null)), sauf = A => L.map(l => l.map((p, i) => A.includes(i) ? null : p));
  const col = (x, titre, formes, txt, perte) => {
    ctx.font = petit() ? '700 13px Rajdhani' : '700 11px Rajdhani'; ctx.fillStyle = '#e8f3ff'; ctx.fillText(titre, x, 18);
    formes.forEach((f, k) => dessineForme(ctx, f, x, formes.length > 1 ? (k ? 98 : 60) : 78, formes.length > 1 ? 11 : 13, 'iso', true, mat, pl));
    if (!petit()) { ctx.font = "600 10px 'Exo 2'"; ctx.fillStyle = '#9db9d8'; ctx.fillText(txt, x, 124); }
    if (perte != null) { ctx.font = petit() ? '700 15px Rajdhani' : '700 11px Rajdhani'; ctx.fillStyle = perte ? '#ffb547' : '#5fe0a0'; ctx.fillText(perte ? perte + ' perdus' : '0 perdu', x, 140); }
  };
  col(32, 'Coulée', [L], '16 cubes');
  col(92, 'Coupe G2', [sauf(G.EST), garde(G.EST)], 'ouest + est', 0);
  col(152, 'Nord | sud', [garde(G.NORD), sauf(G.NORD)], 'les deux', 0);
  col(212, 'Dépiler', [L.slice(1), L.slice(0, 1)], 'haut + bas', 0);
  if (mo.g === 'rect') col(272, 'Presse', [M.presser(L, 'largeur')], 'en largeur', 0);
  else col(272, 'Coupe G1', [garde(G.EST)], 'garde l’est', 8);
}
function majF() {
  const S = FJ.S; if (!S || !FJ.prev) return;
  const b = $('f-bandeau');
  if (FJ.etape < 2) { b.hidden = false; b.className = 'bandeau attente'; b.textContent = FJ.etape === 0 ? '1 · Commence par la sortie : clique-la et choisis ce que la ligne produit.' : '2 · Puis l’entrée : clique-la et choisis le lingot qui entre.'; }
  else if (!Object.keys(FJ.plan.grille).length) { b.hidden = false; b.className = 'bandeau attente'; b.textContent = 'Ligne à l’arrêt : rien ne sort tant que tu ne l’as pas montée.'; }
  else if (S.bloque) { b.hidden = false; b.className = 'bandeau erreur'; b.textContent = (S.tick ? 'Arrêt au cycle ' + S.tick + ' : ' : '') + (S.raison ? S.raison.txt : 'la ligne est bloquée.'); }
  else if (false) { b.hidden = false; b.className = 'bandeau attente'; b.textContent = 'Ligne à l’arrêt : rien ne sort tant que tu ne l’as pas montée.'; }
  else b.hidden = true;
  const nP = Object.values(S.prod).reduce((a, b2) => a + b2, 0);
  $('f-flux').innerHTML = `<span>Cycle <b>${S.tick}</b></span><span>Lingots <b>${S.lingots}/${M.F_TEST}</b></span><span>Pièces <b>${nP}</b></span><span>Perdu <b>${S.chute}</b> cube${S.chute > 1 ? 's' : ''}</span>`;
  const P = FJ.prev, etat = $('f-etat'), v = verdictF(P.S);
  etat.className = 'verdict ' + v.cls; etat.textContent = v.txt;
  const sv = FJ.lignes && FJ.lignes[FJ.n] && FJ.lignes[FJ.n].sauve, avecT = m => ({ ...m, temps: tLingot({ m }) });
  mesuresF($('f-cmp'), F_MES, P.S.fini && P.S.conforme ? avecT(P.m) : null, sv ? avecT(sv.m) : null);
  if (JS && FJ.lignes) blocS(true);
  if (FJ.majBoutons) FJ.majBoutons();
  construitEntete();
  if (EP) EP.maj();
}
const resumeF = prod => Object.keys(PLURIEL).filter(t => prod[t]).map(t => fmt(prod[t], prod[t] % 1 ? 2 : 0) + ' ' + (prod[t] > 1 ? PLURIEL[t] : SINGULIER[t] || t)).join(' + ') || 'rien';
// Verdict du prototype : tout le flux doit être conforme au produit voulu (D342) ; un refus est une cause d'arrêt (D348).
function verdictF(S) {
  if (FJ.etape < 2) return { txt: FJ.etape === 0 ? 'Ligne à configurer : clique la sortie et choisis le produit.' : 'Puis clique l’entrée et choisis le lingot.', cls: '' };
  if (!Object.keys(S.plan.grille).length) return { txt: 'Ligne à l’arrêt : pose des machines entre l’entrée et la sortie.', cls: '' };
  if (S.bloque) return { txt: (S.tick ? 'Prototype refusé, arrêt au cycle ' + S.tick + ' : ' : 'Montage refusé : ') + (S.raison ? S.raison.txt : 'la ligne se bloque.'), cls: 'err' };
  if (!S.fini) return { txt: 'Le test du prototype n’aboutit pas.', cls: 'err' };
  if (!S.conforme) return { txt: 'Prototype non conforme : aucune pièce n’arrive à la sortie.', cls: 'err' };
  return { txt: 'Prototype validé : ' + M.F_TEST + (M.formeMoule(S.plan) === M.MOULES.lingot ? ' lingots' : ' coulées « ' + M.formeMoule(S.plan).nom.toLowerCase() + ' »') + ' ' + deMat(S.plan.mat) + ' → ' + resumeF(S.prod) + (S.chute ? ' ; ' + S.chute + ' cubes de métal perdus sur ' + S.entre + ' (perte ' + fmt(S.chute / S.entre * 100) + ' %)' : ', rien de perdu') + ', en ' + S.tick + ' cycles.', cls: 'ok' };
}
function bilanF() {
  const S = FJ.S, m = M.fMesures(S), bi = $('f-bilan'), v = verdictF(S), sv = FJ.lignes[FJ.n].sauve;
  bi.className = 'bilan' + (S.conforme ? '' : ' ko');
  bi.innerHTML = `<h2>${S.conforme ? 'Prototype validé' : 'Prototype non conforme'}</h2><p class="sous">${v.txt}${S.conforme ? ' Par lingot : ' + resumeF(m.parLingot) + '.' : ''}</p><div class="cmp"></div><div class="pied">${S.conforme ? '<button class="btn2 primaire" id="f-bilan-sauve"' + (JS && !rendableS(true) ? ' disabled' : '') + '>' + (EP ? EP.entete.presenter : JS ? 'Rendre le prototype' : 'Sauvegarder la configuration') + '</button>' : ''}<button class="btn2" id="f-bilan-ok">Retour au montage</button></div>`;
  comparaison(bi.querySelector('.cmp'), F_DEFS, m, sv ? [{ court: 'Sauvegardée', m: sv.m }] : []);
  const p = $('f-plateau'); bi.style.left = (parseFloat(p.style.left) + (WF - 760) / 2) + 'px'; bi.style.top = (parseFloat(p.style.top) + 90) + 'px';
  bi.hidden = false; $('f-bilan-ok').onclick = () => { bi.hidden = true; };
  if (S.conforme) $('f-bilan-sauve').onclick = () => { bi.hidden = true; sauvegarder(); };
}
// v11 : la caméra tourne un peu vers la droite (KS) : on voit le flanc droit des volumes. Chaque machine a sa silhouette
// (socle, corps, superstructure) ; les blocs posés sur une machine sont dessinés entre son corps et sa superstructure.
const HT_F = 8; // hauteur des tapis, en pixels de sol
const alias = T => { for (const k in M.F_OUTILS) if (T[k] == null && T[fm(k)] != null) T[k] = T[fm(k)]; };
const HAUT_T = { presse: 34, coupeuse: 38, jointeuse: 32, formeuse: 32, fraiseuse: 30, poubelle: 30, tourneuse: 38, dedoubleuse: 36, empileuse: 32, tenonneuse: 32, peintre: 32, bain: 24 }; // hauteur de la table, où se posent les blocs
HAUT_T.trieur = HT_F; alias(HAUT_T);
const HAUT_M = { presse: 64, coupeuse: 62, jointeuse: 66, formeuse: 64, fraiseuse: 74, poubelle: 30, tourneuse: 50, dedoubleuse: 66, empileuse: 66, tenonneuse: 64, peintre: 64, bain: 44 }; // hauteur totale (clic, réglages)
HAUT_M.trieur = 34; alias(HAUT_M);
const ecran = ctx => ctx.setTransform(2, 0, 0, 2, 0, 0);
const PAL = {
  corps: { dessus: ['#27507a', '#1b3b5c'], avant: ['#163453', '#0a1a2c'], flanc: ['#0f2540', '#081424'] },
  corpsA: { dessus: ['#2f6496', '#214c76'], avant: ['#1c4268', '#0d2238'], flanc: ['#13304f', '#0a1a2e'] },
  socle: { dessus: ['#13243a', '#0e1c2e'], avant: ['#0a1522', '#060d17'], flanc: ['#08111d', '#050b14'], arete: 'rgba(120,190,255,.2)' },
  acier: { dessus: ['#7f95ad', '#5f7690'], avant: ['#4a6078', '#2f4258'], flanc: ['#33465c', '#223244'], arete: 'rgba(230,240,252,.7)' },
  sombre: { dessus: ['#1d3048', '#16263a'], avant: ['#132237', '#0a1422'], flanc: ['#0c1829', '#070f1b'], arete: 'rgba(150,200,250,.35)' },
};
// Une boîte vue par la caméra : flanc droit, face avant, dessus. Sol : x0..x1, y0..y1 ; hauteurs z0..z1. Rend sa face avant à l'écran.
function prisme(ctx, x0, y0, x1, y1, z0, z1, pal) {
  const P = (x, y, z) => [sx35(x, y), sy35(y, z)];
  const poly = pts => { ctx.beginPath(); ctx.moveTo(...pts[0]); for (let i = 1; i < pts.length; i++) ctx.lineTo(...pts[i]); ctx.closePath(); };
  ecran(ctx);
  const [ax, ay] = P(x1, y1, z1), [bx, by] = P(x1, y0, z0);
  poly([P(x1, y1, z0), P(x1, y0, z0), P(x1, y0, z1), P(x1, y1, z1)]);
  const gf = ctx.createLinearGradient(ax, 0, bx, 0); gf.addColorStop(0, pal.flanc[0]); gf.addColorStop(1, pal.flanc[1]); ctx.fillStyle = gf; ctx.fill();
  const fx0 = sx35(x0, y1), fx1 = sx35(x1, y1), fy1 = sy35(y1, z1), fy0 = sy35(y1, z0);
  const ga = ctx.createLinearGradient(0, fy1, 0, fy0); ga.addColorStop(0, pal.avant[0]); ga.addColorStop(1, pal.avant[1]);
  ctx.fillStyle = ga; ctx.fillRect(fx0, fy1, fx1 - fx0, fy0 - fy1);
  poly([P(x0, y0, z1), P(x1, y0, z1), P(x1, y1, z1), P(x0, y1, z1)]);
  const gt = ctx.createLinearGradient(0, sy35(y0, z1), 0, fy1); gt.addColorStop(0, pal.dessus[0]); gt.addColorStop(1, pal.dessus[1]); ctx.fillStyle = gt; ctx.fill();
  ctx.lineWidth = 1; ctx.strokeStyle = 'rgba(0,0,0,.5)'; ctx.stroke();
  ctx.strokeStyle = pal.arete || 'rgba(170,215,255,.55)'; ctx.lineWidth = 1.2;
  ctx.beginPath(); ctx.moveTo(fx0, fy1 + .5); ctx.lineTo(fx1, fy1 + .5); ctx.lineTo(...P(x1, y0, z1)); ctx.stroke();
  ctx.strokeStyle = 'rgba(0,0,0,.45)'; ctx.lineWidth = 1; ctx.beginPath(); ctx.moveTo(fx1 - .5, fy1); ctx.lineTo(fx1 - .5, fy0); ctx.stroke();
  return { fx0, fx1, fy0, fy1 };
}
// Disque de coupe debout, face à la caméra, à moitié pris dans la table (Y = ligne du dessus à sa profondeur).
function lameDebout(ctx, X, Y, R, a, col) {
  ecran(ctx); ctx.save();
  ctx.beginPath(); ctx.rect(X - R - 8, Y - R * 2.2, R * 2 + 16, R * 2.2); ctx.clip();
  const cy = Y - R * .38;
  ctx.fillStyle = 'rgba(0,0,0,.35)'; ctx.beginPath(); ctx.arc(X + 3, cy + 2, R, 0, 7); ctx.fill();
  const g = ctx.createLinearGradient(X - R, cy - R, X + R, cy + R); g.addColorStop(0, '#e6eef5'); g.addColorStop(.5, '#a9bccf'); g.addColorStop(1, '#6f859b');
  ctx.fillStyle = g; ctx.beginPath();
  for (let i = 0; i < 28; i++) { const b = a + i * Math.PI / 14, q = i % 2 ? R : R * .88; ctx.lineTo(X + Math.cos(b) * q, cy + Math.sin(b) * q); }
  ctx.closePath(); ctx.fill(); ctx.strokeStyle = 'rgba(30,45,62,.8)'; ctx.lineWidth = 1; ctx.stroke();
  ctx.strokeStyle = 'rgba(40,58,78,.6)'; ctx.beginPath(); ctx.arc(X, cy, R * .55, 0, 7); ctx.stroke();
  ctx.fillStyle = '#1b2a3a'; ctx.beginPath(); ctx.arc(X, cy, R * .22, 0, 7); ctx.fill();
  ctx.fillStyle = col; ctx.beginPath(); ctx.arc(X, cy, R * .11, 0, 7); ctx.fill();
  ctx.restore();
  // capot
  ctx.save(); ctx.lineCap = 'round';
  ctx.strokeStyle = '#0c1a2b'; ctx.lineWidth = 6; ctx.beginPath(); ctx.arc(X, cy, R + 4, Math.PI * 1.08, Math.PI * 1.92); ctx.stroke();
  ctx.strokeStyle = teinte(col, .85); ctx.lineWidth = 1.6; ctx.beginPath(); ctx.arc(X, cy, R + 6.5, Math.PI * 1.1, Math.PI * 1.9); ctx.stroke();
  ctx.restore();
}
// Ce qui est écrit sur la face avant : le réglage, ou le bain du Peintre.
const etiqF = (c, k) => { const o = M.F_OUTILS[c.k]; if (!o) return ''; const r = M.reglage(c); if (o.bain) { const t = k && FJ.S && FJ.S.bains && FJ.S.bains.machine[k]; return (r && r.email ? 'ÉMAIL ' : r && r.tout ? 'TOUT ' : 'BAIN ') + (t ? NOM_T[t].toUpperCase() : '?'); } if (c.k === 'melangeur') return 'MÉLANGE'; return r ? r.court : ''; };
// Dessus d'une machine (repère du sol, à la hauteur de sa table) : la ligne de coupe, la moitié perdue, le plateau tournant.
function dessusF(ctx, c, bx, by, w, h) {
  const cx = bx + w / 2, cy = by + h / 2, v = VIS(c.k, c.r);
  const trait = (x0, y0, x1, y1) => { ctx.save(); ctx.strokeStyle = 'rgba(255,181,71,.9)'; ctx.lineWidth = 1.6; ctx.setLineDash([5, 4]); ctx.beginPath(); ctx.moveTo(x0, y0); ctx.lineTo(x1, y1); ctx.stroke(); ctx.restore(); };
  const lv = x => trait(x, by + 4, x, by + h - 4), lh = y => trait(bx + 4, y, bx + w - 4, y);
  const hach = (x, y, ww, hh) => { ctx.save(); ctx.fillStyle = 'rgba(255,95,95,.22)'; ctx.fillRect(x, y, ww, hh); ctx.beginPath(); ctx.rect(x, y, ww, hh); ctx.clip(); ctx.strokeStyle = 'rgba(255,123,107,.6)'; ctx.lineWidth = 1; for (let i = -hh; i < ww; i += 7) { ctx.beginPath(); ctx.moveTo(x + i, y + hh); ctx.lineTo(x + i + hh, y); ctx.stroke(); } ctx.restore(); };
  if (v === 'rogneE') { hach(bx + 3, by + 3, w / 2 - 3, h - 6); lv(cx); }
  else if (v === 'rogneN') { hach(bx + 3, cy, w - 6, h / 2 - 3); lh(cy); }
  else if (v === 'coupeOE' || v === 'echange') { if (w > h) { lv(bx + w / 4); lv(bx + w * 3 / 4); } else lv(cx); }
  else if (v === 'coupeNS') { if (h > w) { lh(by + h / 4); lh(by + h * 3 / 4); } else lh(cy); }
  else if (v === 'centre') pictoV16(ctx, c.k, cx, cy, Math.min(w, h) * .7, 'centre');
  else if (v === 'tourne') { ctx.fillStyle = '#5f7690'; ctx.beginPath(); ctx.arc(cx, cy, Math.min(w, h) * .4, 0, 7); ctx.fill(); ctx.strokeStyle = '#b48cff'; ctx.lineWidth = 2; ctx.beginPath(); ctx.arc(cx, cy, Math.min(w, h) * .34, -2.4, 1.2, c.r === 'anti'); ctx.stroke(); }
  else if (v === 'empile') pictoV16(ctx, c.k, cx, cy + 6, CF * .42, 'empiler');
}
// v13 : le Trieur, un tapis passé sous un calibre (portique vert) ; la taille qui passe est écrite dessus.
// v15 : le Pont. La voie du dessous (en travers de son sens) est au sol ; le tablier (dans son sens) passe au-dessus.
function solPont(ctx, x0, y0, C, d, phase) {
  const dd = (d + 1) % 4; corpsTapis(ctx, x0, y0, C, dd); solZ(ctx, HT_F); dessineTapis(ctx, x0, y0, C, dd, 0); solZ(ctx, 0);
}
function tablierPont(ctx, c, x0, y0, C, phase) {
  const d = c.d, pal = { dessus: ['#4d6a88', '#3a536e'], avant: ['#2d4259', '#1d2d3f'], flanc: ['#24364a', '#172535'], arete: 'rgba(200,225,250,.6)' }, z0 = HT_F + 10, z1 = HT_F + 18, h = c.d % 2 === 0;
  if (h) { prisme(ctx, x0 + 1, y0 + 8, x0 + 7, y0 + C - 8, 0, z0, PAL.sombre); prisme(ctx, x0 + C - 7, y0 + 8, x0 + C - 1, y0 + C - 8, 0, z0, PAL.sombre); }
  else { prisme(ctx, x0 + 8, y0 + 1, x0 + C - 8, y0 + 7, 0, z0, PAL.sombre); prisme(ctx, x0 + 8, y0 + C - 7, x0 + C - 8, y0 + C - 1, 0, z0, PAL.sombre); }
  const f = h ? prisme(ctx, x0, y0 + 9, x0 + C, y0 + C - 9, z0, z1, pal) : prisme(ctx, x0 + 9, y0, x0 + C - 9, y0 + C, z0, z1, pal);
  solZ(ctx, z1); ctx.strokeStyle = 'rgba(67,209,255,.75)'; ctx.lineWidth = 2;
  for (let i = 0; i < 3; i++) { const u = ((i + phase * .5) % 3) / 3, cx = x0 + C / 2 + (h ? (u - .5) * C * .8 * (d === 0 ? 1 : -1) : 0), cy = y0 + C / 2 + (h ? 0 : (u - .5) * C * .8 * (d === 1 ? 1 : -1)); ctx.save(); ctx.translate(cx, cy); ctx.rotate(d * Math.PI / 2); ctx.beginPath(); ctx.moveTo(-3, -6); ctx.lineTo(3, 0); ctx.lineTo(-3, 6); ctx.stroke(); ctx.restore(); }
  if (FJ.sel && FJ.plan.grille[FJ.sel] === c) { ctx.setLineDash([6, 4]); ctx.strokeStyle = '#43d1ff'; ctx.strokeRect(x0 + 2, y0 + 2, C - 4, C - 4); ctx.setLineDash([]); }
  ecran(ctx); ctx.font = '700 9px Rajdhani'; ctx.textAlign = 'center'; ctx.fillStyle = '#cfe3f7'; ctx.fillText('PONT', (f.fx0 + f.fx1) / 2, f.fy1 + 8);
  solZ(ctx, 0);
}
function vignettePont(ctx, cx, cy, s) { ctx.save(); ctx.fillStyle = '#3a536e'; ctx.strokeStyle = '#cfe3f7'; ctx.lineWidth = 1.2; ctx.fillRect(cx - s * .5, cy - s * .2, s, s * .4); ctx.strokeRect(cx - s * .5, cy - s * .2, s, s * .4); ctx.fillStyle = '#43d1ff'; ctx.beginPath(); ctx.moveTo(cx + s * .12, cy); ctx.lineTo(cx - s * .06, cy - s * .1); ctx.lineTo(cx - s * .06, cy + s * .1); ctx.fill(); ctx.restore(); }
// v16 : les bains. Tuyaux au sol, de la couleur de leur réseau ; pompe = cuve debout ; mélangeur = boîte à trois prises.
function lienBain(P, k, d) {
  const [x, y] = M.xy(k), n = (x + DX[d]) + ',' + (y + DY[d]), q = P.grille[n]; if (!q) return false;
  const o = M.F_OUTILS[q.de ? P.grille[q.de].k : q.k]; if (!o) return false;
  if (q.k === 'tuyau' || q.k === 'pompe') return true;
  if (q.k === 'melangeur') return d !== q.d;
  return !!o.bain && !q.de && (d === (q.d + 1) % 4 || d === (q.d + 3) % 4);
}
function dessineConduite(ctx, P, k, C, t) {
  const [x, y] = M.xy(k), cx = x * C + C / 2, cy = y * C + C / 2, B = FJ.S.bains, tb = B && B.reseau[k], hb = tb === '!' ? '#ff5f5f' : T_HEX[tb] || '#6c7f94';
  solZ(ctx, 5); ctx.lineCap = 'round';
  const bras = [0, 1, 2, 3].filter(d => lienBain(P, k, d));
  const trace = () => { ctx.beginPath(); for (const d of bras) { ctx.moveTo(cx, cy); ctx.lineTo(cx + DX[d] * C / 2, cy + DY[d] * C / 2); } if (!bras.length) { ctx.moveTo(cx - C * .25, cy); ctx.lineTo(cx + C * .25, cy); } };
  trace(); ctx.strokeStyle = '#0b1420'; ctx.lineWidth = 15; ctx.stroke();
  trace(); ctx.strokeStyle = '#3a4c60'; ctx.lineWidth = 11; ctx.stroke();
  trace(); ctx.strokeStyle = hb; ctx.lineWidth = 5; if (tb === '!') ctx.setLineDash([4, 3]); ctx.stroke(); ctx.setLineDash([]);
  ctx.fillStyle = '#4a5f78'; ctx.beginPath(); ctx.arc(cx, cy, 7, 0, 7); ctx.fill(); ctx.fillStyle = hb; ctx.beginPath(); ctx.arc(cx, cy, 3.5, 0, 7); ctx.fill();
  if (FJ.sel === k) { ctx.save(); ctx.setLineDash([7, 5]); ctx.strokeStyle = '#43d1ff'; ctx.lineWidth = 2.5; ctx.strokeRect(x * C + 2, y * C + 2, C - 4, C - 4); ctx.restore(); }
  solZ(ctx, 0);
}
function cylindre(ctx, cx, cy, r, z0, z1, flanc, dessus) { for (let z = z0; z < z1; z += 1) { solZ(ctx, z); ctx.fillStyle = flanc; ctx.beginPath(); ctx.arc(cx, cy, r, 0, 7); ctx.fill(); } solZ(ctx, z1); ctx.fillStyle = dessus; ctx.beginPath(); ctx.arc(cx, cy, r, 0, 7); ctx.fill(); }
function dessinePompe(ctx, c, k, x0, y0, C, t) {
  const cx = x0 + C / 2, cy = y0 + C / 2, tb = M.reglage(c).t, hb = T_HEX[tb];
  prisme(ctx, x0 + 8, y0 + 8, x0 + C - 8, y0 + C - 8, 0, 6, PAL.socle);
  cylindre(ctx, cx, cy, C * .27, 6, 34, '#25384d', '#2f475f');
  solZ(ctx, 34); ctx.fillStyle = hb; ctx.beginPath(); ctx.arc(cx, cy, C * .21, 0, 7); ctx.fill(); ctx.fillStyle = 'rgba(255,255,255,.35)'; ctx.beginPath(); ctx.arc(cx - 4, cy - 4, C * .07 + Math.sin(t / 300) * 1.5, 0, 7); ctx.fill();
  ctx.strokeStyle = 'rgba(160,200,240,.6)'; ctx.lineWidth = 1.5; ctx.beginPath(); ctx.arc(cx, cy, C * .27, 0, 7); ctx.stroke();
  if (FJ.sel === k) { ctx.save(); ctx.setLineDash([7, 5]); ctx.strokeStyle = '#43d1ff'; ctx.lineWidth = 2.5; ctx.strokeRect(x0 + 2, y0 + 2, C - 4, C - 4); ctx.restore(); }
  ecran(ctx); const X0 = sx35(cx, cy + C * .27), Y0 = sy35(cy + C * .27, 14); ctx.font = '700 10px Rajdhani'; ctx.textAlign = 'center'; ctx.fillStyle = '#e8f3ff'; ctx.fillText('POMPE · ' + NOM_T[tb].toUpperCase(), X0, Y0);
  solZ(ctx, 0);
}
function dessineMelangeur(ctx, c, k, x0, y0, C, t) {
  const B = FJ.S.bains, tb = B && B.reseau[k], hb = T_HEX[tb] || '#6c7f94';
  const f = prisme(ctx, x0 + 12, y0 + 12, x0 + C - 12, y0 + C - 12, 0, 24, PAL.corps);
  solZ(ctx, 24); ctx.fillStyle = hb; ctx.beginPath(); ctx.arc(x0 + C / 2, y0 + C / 2, C * .17, 0, 7); ctx.fill();
  ctx.strokeStyle = 'rgba(255,255,255,.5)'; ctx.lineWidth = 2; ctx.beginPath(); ctx.arc(x0 + C / 2, y0 + C / 2, C * .1, t / 200, t / 200 + 3.5); ctx.stroke();
  if (FJ.sel === k) { ctx.save(); ctx.setLineDash([7, 5]); ctx.strokeStyle = '#43d1ff'; ctx.lineWidth = 2.5; ctx.strokeRect(x0 + 2, y0 + 2, C - 4, C - 4); ctx.restore(); }
  ecran(ctx); ctx.font = '700 9px Rajdhani'; ctx.textAlign = 'center'; ctx.fillStyle = '#cfe3f7'; ctx.fillText('MÉLANGE', (f.fx0 + f.fx1) / 2, f.fy1 + 12);
  solZ(ctx, 0);
}
function bordsRapide(ctx, x0, y0, C, d) { ctx.save(); ctx.strokeStyle = 'rgba(255,210,122,.85)'; ctx.lineWidth = 2; ctx.beginPath(); if (d % 2 === 0) { ctx.moveTo(x0, y0 + 5); ctx.lineTo(x0 + C, y0 + 5); ctx.moveTo(x0, y0 + C - 5); ctx.lineTo(x0 + C, y0 + C - 5); } else { ctx.moveTo(x0 + 5, y0); ctx.lineTo(x0 + 5, y0 + C); ctx.moveTo(x0 + C - 5, y0); ctx.lineTo(x0 + C - 5, y0 + C); } ctx.stroke(); ctx.restore(); }
// L'aiguilleur : un petit boîtier ambre au milieu du tapis, avec ses deux voies.
function boitierAiguilleur(ctx, c, x0, y0, C) {
  const cx = x0 + C / 2, cy = y0 + C / 2, pal = { dessus: ['#c98a2c', '#9a6417'], avant: ['#7a4f14', '#563609'], flanc: ['#5e3d0e', '#3f2807'], arete: 'rgba(255,210,122,.8)' };
  const f = prisme(ctx, cx - 9, cy - 9, cx + 9, cy + 9, HT_F, HT_F + 12, pal);
  ecran(ctx); ctx.fillStyle = '#1b1204'; ctx.font = '700 10px Rajdhani'; ctx.textAlign = 'center'; ctx.fillText(c.k === 'aiguilleur2' && M.reglage(c).tri ? 'TRI' : '½', (f.fx0 + f.fx1) / 2, f.fy1 + 10);
  if (FJ.sel && FJ.plan.grille[FJ.sel] === c) { ctx.strokeStyle = '#43d1ff'; ctx.lineWidth = 1.5; ctx.strokeRect(f.fx0 - 3, f.fy1 - 14, f.fx1 - f.fx0 + 6, f.fy0 - f.fy1 + 17); }
  solZ(ctx, 0);
}
function calibreTrieur(ctx, c, x0, y0, C) {
  const r = M.reglage(c), a = x0 + 7, b = y0 + 7, e = x0 + C - 7, g = y0 + C - 7, z0 = HT_F, z1 = HT_F + 26;
  const pal = { dessus: ['#3f8a6c', '#2c6a52'], avant: ['#24584a', '#173c32'], flanc: ['#1a4337', '#102a22'], arete: 'rgba(95,224,160,.75)' };
  if (c.d % 2 === 0) { prisme(ctx, (a + e) / 2 - 3, b, (a + e) / 2 + 3, b + 5, z0, z1, pal); prisme(ctx, (a + e) / 2 - 3, g - 5, (a + e) / 2 + 3, g, z0, z1, pal); }
  else { prisme(ctx, a, (b + g) / 2 - 3, a + 5, (b + g) / 2 + 3, z0, z1, pal); prisme(ctx, e - 5, (b + g) / 2 - 3, e, (b + g) / 2 + 3, z0, z1, pal); }
  const f = c.d % 2 === 0 ? prisme(ctx, (a + e) / 2 - 4, b, (a + e) / 2 + 4, g, z1 - 6, z1, pal) : prisme(ctx, a, (b + g) / 2 - 4, e, (b + g) / 2 + 4, z1 - 6, z1, pal);
  ecran(ctx); const lab = r.court ? r.court.toUpperCase() : r.nom.replace(/ /g, '');
  const X0 = sx35(x0 + C / 2, y0 + C / 2), Y0 = sy35(y0 + C / 2, z1 + 4);
  ctx.font = '700 11px Rajdhani'; ctx.textAlign = 'center'; const tw = ctx.measureText(lab).width + 8;
  ctx.fillStyle = 'rgba(4,14,10,.85)'; ctx.fillRect(X0 - tw / 2, Y0 - 11, tw, 13); ctx.strokeStyle = 'rgba(95,224,160,.8)'; ctx.lineWidth = 1; ctx.strokeRect(X0 - tw / 2 + .5, Y0 - 10.5, tw - 1, 12);
  ctx.fillStyle = '#5fe0a0'; ctx.fillText(lab, X0, Y0 - 1);
  if (FJ.sel && FJ.plan.grille[FJ.sel] === c) { ctx.strokeStyle = '#43d1ff'; ctx.lineWidth = 1.5; ctx.strokeRect(X0 - tw / 2 - 1.5, Y0 - 12.5, tw + 3, 16); }
  solZ(ctx, 0);
}
// v14 : vignette d'une sorte de machine (cartes, sous-menu, chemins).
function vignetteSorte(c, w, h, k) {
  if (surT(k)) { dessineTapis(c, w / 2 - 20, h / 2 - 20, 40, FJ.dir, 0); if (k === 'trieur') vignetteTrieur(c, w / 2, h / 2, 40); if (k === 'tapis2') vignetteRapide(c, w / 2, h / 2, 40); if (M.estAig(k)) vignetteAiguilleur(c, w / 2, h / 2, 40); if (k === 'pont') { dessineTapis(c, w / 2 - 20, h / 2 - 20, 40, 1, 0); vignettePont(c, w / 2, h / 2, 40); } return; }
  if (k === 'tuyau') { picto(c, k, w / 2, h / 2, 34); return; }
  if (larg2(k)) { boitier(c, 2, h / 2 - 18, w - 4, 37, false, TEINTE[k]); picto(c, k, w / 2, h / 2 - 3, 28, FJ.reglage[k]); return; }
  boitier(c, w / 2 - 19, h / 2 - 19, 38, 40, false, TEINTE[k]); picto(c, k, w / 2, h / 2, 30, FJ.reglage[k]);
}
function vignetteRapide(ctx, cx, cy, s) { ctx.save(); ctx.strokeStyle = '#ffd27a'; ctx.lineWidth = 2; ctx.beginPath(); ctx.moveTo(cx - s * .5, cy - s * .44); ctx.lineTo(cx + s * .5, cy - s * .44); ctx.moveTo(cx - s * .5, cy + s * .44); ctx.lineTo(cx + s * .5, cy + s * .44); ctx.stroke(); ctx.fillStyle = '#ffd27a'; ctx.font = '700 ' + Math.round(s * .3) + 'px Rajdhani'; ctx.textAlign = 'center'; ctx.fillText('×2', cx, cy + s * .12); ctx.restore(); }
function vignetteAiguilleur(ctx, cx, cy, s) {
  ctx.save(); ctx.strokeStyle = '#ffb547'; ctx.lineWidth = 2.2; ctx.lineCap = 'round';
  ctx.beginPath(); ctx.moveTo(cx - s * .3, cy); ctx.lineTo(cx, cy); ctx.lineTo(cx + s * .32, cy); ctx.moveTo(cx, cy); ctx.lineTo(cx, cy + s * .42); ctx.stroke();
  ctx.fillStyle = '#ffb547'; ctx.beginPath(); ctx.arc(cx, cy, s * .09, 0, 7); ctx.fill(); ctx.restore();
}
// v14 : sous-menu d'une famille : toutes ses générations et variantes, possédées ou non.
function sousMenu() {
  const sm = $('f-sous'), f = FJ.sous; if (!sm) return;
  if (!f || !FAM_LISTE.includes(f) || possedees(f).length < 2) { sm.hidden = true; FJ.sous = null; return; }
  sm.innerHTML = `<div class="sous-t">${NOM_FAM[f]}<span class="k">tes sortes</span><button class="pop-x" title="Fermer [Échap]" aria-label="Fermer">×</button></div>`;
  for (const k of possedees(f)) {
    const o = M.F_OUTILS[k], plein = reste(FJ, k) <= 0;
    const b = el('button', 'variante' + (plein ? ' epuise' : ''), `<canvas width="64" height="46"></canvas><span class="v-t"><b>${o.nom}${['tapis', 'trieur', 'poubelle'].includes(k) ? '' : ' <span class="gen g' + o.gen + '">Gen. ' + o.gen + '</span>'}</b><small>${TRAIT[k] || ''}</small><small class="v-c">${chiffresVar(k)} · <span class="prix">${libresTxt(FJ, k)}</span></small></span>`);
    b.title = nomGen(k) + ' — ' + o.role + ' ' + detailStock(FJ, k);
    b.setAttribute('aria-pressed', FJ.outil === k);
    b.onclick = () => { FJ.outil = k; FJ.var[f] = k; FJ.sous = null; FJ.sel = null; construitF(); };
    sm.appendChild(b);
    vignette(b.querySelector('canvas'), (c, w, h) => vignetteSorte(c, w, h, k));
  }
  sm.querySelector('.pop-x').onclick = () => { FJ.sous = null; construitF(); };
  sm.hidden = false;
}
function vignetteTrieur(ctx, cx, cy, s) {
  ctx.save(); ctx.strokeStyle = '#5fe0a0'; ctx.lineWidth = 2; ctx.strokeRect(cx - s * .18, cy - s * .46, s * .36, s * .92);
  ctx.strokeStyle = '#ffb547'; ctx.beginPath(); ctx.moveTo(cx, cy + s * .1); ctx.lineTo(cx, cy + s * .5); ctx.moveTo(cx - s * .1, cy + s * .38); ctx.lineTo(cx, cy + s * .5); ctx.lineTo(cx + s * .1, cy + s * .38); ctx.stroke(); ctx.restore();
}
// Une machine entière ; dedans() dessine les blocs posés sur sa table, avant sa superstructure.
function dessineMachineF(ctx, c, x0, y0, w, h, actif, t, k, dedans) {
  const bx0 = x0 + 6, by0 = y0 + 6, bx1 = x0 + w - 6, by1 = y0 + h - 6, cx = (bx0 + bx1) / 2, cy = (by0 + by1) / 2;
  const col = TEINTE[c.k], zt = HAUT_T[c.k], pal = actif ? PAL.corpsA : PAL.corps;
  solZ(ctx, 0); ctx.fillStyle = 'rgba(0,0,0,.5)'; ctx.fillRect(bx0 + 2, by0 + 6, bx1 - bx0 + 6, by1 - by0 + 2);
  let f;
  if (c.k === 'poubelle') {
    f = prisme(ctx, bx0 + 4, by0 + 4, bx1 - 4, by1 - 4, 0, zt, PAL.sombre);
    solZ(ctx, zt); ctx.fillStyle = '#02060c'; ctx.fillRect(bx0 + 8, by0 + 8, bx1 - bx0 - 16, by1 - by0 - 16);
    ecran(ctx); ctx.save(); ctx.beginPath(); ctx.rect(f.fx0, f.fy1 + 3, f.fx1 - f.fx0, f.fy0 - f.fy1 - 6); ctx.clip();
    ctx.strokeStyle = 'rgba(255,181,71,.55)'; ctx.lineWidth = 4;
    for (let i = -30; i < f.fx1 - f.fx0 + 30; i += 11) { ctx.beginPath(); ctx.moveTo(f.fx0 + i, f.fy0); ctx.lineTo(f.fx0 + i + 18, f.fy1); ctx.stroke(); }
    ctx.restore();
    if (dedans) dedans();
    return;
  }
  prisme(ctx, bx0 - 3, by0 - 3, bx1 + 3, by1 + 3, 0, 6, PAL.socle);
  f = prisme(ctx, bx0, by0, bx1, by1, 6, zt, pal);
  ecran(ctx);
  // liseré de couleur, voyant de marche, réglage écrit sur la face avant
  ctx.fillStyle = teinte(col, actif ? 1 : .7); ctx.fillRect(f.fx0 + 1, f.fy1 + 1, f.fx1 - f.fx0 - 2, 2.5);
  const lab = etiqF(c, k);
  if (lab) { // le réglage tient dans la face avant, à gauche du voyant
    const place = f.fx1 - f.fx0 - 20; ctx.font = '700 12px Rajdhani'; const tw = ctx.measureText(lab).width;
    if (tw > place) ctx.font = '700 ' + Math.max(8, 12 * place / tw).toFixed(1) + 'px Rajdhani';
    ctx.textAlign = 'center'; ctx.fillStyle = teinte(col, actif ? 1 : .92); ctx.fillText(lab, (f.fx0 + f.fx1) / 2 - 5, f.fy1 + 14); }
  if (genDe(c.k) === 2) { ctx.font = '700 9px Rajdhani'; ctx.textAlign = 'left'; const gw = ctx.measureText('GEN. 2').width + 6; ctx.fillStyle = 'rgba(3,8,16,.85)'; ctx.fillRect(f.fx0 + 2, f.fy1 - 12, gw, 11); ctx.fillStyle = '#ffd27a'; ctx.fillText('GEN. 2', f.fx0 + 5, f.fy1 - 3.5); }
  if (actif) { ctx.shadowColor = '#5fe0a0'; ctx.shadowBlur = 8; }
  ctx.fillStyle = actif ? '#5fe0a0' : 'rgba(157,185,216,.35)'; ctx.beginPath(); ctx.arc(f.fx1 - 7, f.fy1 + 9, 2.3, 0, 7); ctx.fill(); ctx.shadowBlur = 0;
  solZ(ctx, zt); dessusF(ctx, c, bx0, by0, bx1 - bx0, by1 - by0);
  if (FJ.sel === k) { ctx.save(); ctx.setLineDash([7, 5]); ctx.lineDashOffset = -t / 40; ctx.strokeStyle = '#43d1ff'; ctx.lineWidth = 2.5; ctx.strokeRect(bx0 - 2, by0 - 2, bx1 - bx0 + 4, by1 - by0 + 4); ctx.restore(); }
  const r = M.reglage(c), pion = (x, y, z, s) => { if (!r) return; ecran(ctx); const q = r.produit || (r.donne ? 'plaque' : 'ipn'); ctx.save(); if (FJ.plan.mat === 'cuivre' && q === 'fil') ctx.filter = CUIVRE; dessinePiece(ctx, q, sx35(x, y), sy35(y, z) - 2, s); ctx.restore(); };
  // superstructure propre à chaque machine
  if (fm(c.k) === 'formeuse' || fm(c.k) === 'presse' || VIS(c.k, c.r) === 'tenons') { // presse en C : colonne au fond, tête au-dessus de la matrice, piston qui descend
    prisme(ctx, cx - 12, cy - 4, cx + 12, cy + 12, zt, zt + 3, PAL.acier);
    if (dedans) dedans();
    prisme(ctx, cx - 13, by0 + 1, cx + 13, by0 + 13, zt, zt + 34, pal);
    const desc = actif ? 6 + 6 * Math.abs(Math.sin(t / 140)) : 0;
    prisme(ctx, cx - 5, cy - 5, cx + 5, cy + 3, zt + 22 - desc, zt + 26, PAL.acier);
    prisme(ctx, cx - 12, by0 + 6, cx + 12, cy + 4, zt + 24, zt + 34, pal);
    ecran(ctx); ctx.fillStyle = teinte(col, actif ? 1 : .6); const a1 = sx35(cx - 12, cy + 4), a2 = sx35(cx + 12, cy + 4); ctx.fillRect(a1 + 2, sy35(cy + 4, zt + 34) + 2, a2 - a1 - 4, 2);
  } else if (fm(c.k) === 'fraiseuse') { // colonne à droite, bras, broche au-dessus du centre
    pion(cx - 8, cy + 12, zt, 16);
    if (dedans) dedans();
    prisme(ctx, bx1 - 15, by0 + 1, bx1 - 2, by0 + 14, zt, zt + 44, pal);
    const desc = actif ? 4 + 4 * Math.abs(Math.sin(t / 90)) : 0;
    prisme(ctx, cx - 2, cy - 4, cx + 2, cy, zt + 12 - desc, zt + 26, PAL.acier);
    prisme(ctx, cx - 9, cy - 10, cx + 9, cy + 2, zt + 26, zt + 40, pal);
    prisme(ctx, cx + 9, cy - 8, bx1 - 15, cy - 2, zt + 32, zt + 38, PAL.sombre);
    ecran(ctx); ctx.fillStyle = teinte(col, actif ? 1 : .6); const a1 = sx35(cx - 9, cy + 2), a2 = sx35(cx + 9, cy + 2); ctx.fillRect(a1 + 2, sy35(cy + 2, zt + 40) + 2, a2 - a1 - 4, 2);
  } else if (fm(c.k) === 'empileuse' || fm(c.k) === 'peintre') { // portique : deux montants, traverse, tête (soudure, buse)
    if (dedans) dedans();
    prisme(ctx, bx0 + 1, by0 + 1, bx0 + 8, by0 + 8, zt, zt + 30, pal);
    prisme(ctx, bx1 - 8, by0 + 1, bx1 - 1, by0 + 8, zt, zt + 30, pal);
    prisme(ctx, bx0 + 1, by0 + 1, bx1 - 1, by0 + 8, zt + 30, zt + 35, PAL.sombre);
    prisme(ctx, cx - 2, by0 + 8, cx + 2, cy - 2, zt + 30, zt + 33, PAL.acier);
    prisme(ctx, cx - 6, cy - 6, cx + 6, cy + 2, zt + 18, zt + 30, PAL.acier);
    if (VIS(c.k, c.r) === 'depile') prisme(ctx, bx0 + 6, cy - 3, bx1 - 6, cy + 3, zt + 9, zt + 11, PAL.acier);
    if (fm(c.k) === 'peintre') { const tb = k && FJ.S.bains && FJ.S.bains.machine[k], hb = T_HEX[tb] || '#6c7f94'; prisme(ctx, bx1 - 12, by1 - 14, bx1 - 2, by1 - 2, zt, zt + 22, { dessus: [hb, melHex(hb, .7)], avant: [melHex(hb, .8), melHex(hb, .5)], flanc: [melHex(hb, .6), melHex(hb, .4)], arete: 'rgba(255,255,255,.5)' }); }
    if (actif && fm(c.k) !== 'peintre' && VIS(c.k, c.r) !== 'depile') { ecran(ctx); ctx.save(); ctx.shadowColor = '#ffd27a'; ctx.shadowBlur = 14; ctx.fillStyle = '#fff3c4'; ctx.beginPath(); ctx.arc(sx35(cx, cy - 2), sy35(cy - 2, zt + 16), 2.6 + Math.random() * 1.6, 0, 7); ctx.fill(); ctx.restore(); }
  } else if (fm(c.k) === 'coupeuse') { // disque debout dans sa fente
    if (dedans) dedans();
    const lx = w > h ? bx0 + (bx1 - bx0) * .3 : cx, ly = w > h ? cy : by0 + (by1 - by0) * .36;
    solZ(ctx, zt); ctx.fillStyle = '#02060c'; if (w > h) ctx.fillRect(lx - 1.5, by0 + 6, 3, by1 - by0 - 12); else ctx.fillRect(bx0 + 6, ly - 1.5, bx1 - bx0 - 12, 3);
    lameDebout(ctx, sx35(lx, ly), sy35(ly, zt), 17, actif ? t / 80 : 0, col);
  } else if (dedans) dedans();
  ecran(ctx);
  return f;
}
// Contour d'un tapis (droit avec ses raccords, ou en virage), pour son relief.
function contourTapis(ctx, x, y, C, d, forme) {
  const h = C * .72;
  ctx.beginPath();
  if (forme && forme.virage != null) {
    const e = forme.virage, cx = x + C / 2, cy = y + C / 2;
    const ox = cx + (DXT[d] - DXT[e]) * C / 2, oy = cy + (DYT[d] - DYT[e]) * C / 2;
    const a0 = Math.atan2(cy - DYT[e] * C / 2 - oy, cx - DXT[e] * C / 2 - ox);
    let da = Math.atan2(cy + DYT[d] * C / 2 - oy, cx + DXT[d] * C / 2 - ox) - a0;
    while (da > Math.PI) da -= 2 * Math.PI; while (da < -Math.PI) da += 2 * Math.PI;
    const inv = da < 0;
    ctx.arc(ox, oy, C / 2 + h / 2, a0, a0 + da, inv); ctx.arc(ox, oy, C / 2 - h / 2, a0 + da, a0, !inv); ctx.closePath();
    return;
  }
  const cs = Math.round(Math.cos(d * Math.PI / 2)), sn = Math.round(Math.sin(d * Math.PI / 2)), cx = x + C / 2, cy = y + C / 2;
  const pt = (u, v) => [cx + u * cs - v * sn, cy + u * sn + v * cs];
  const rect = (u0, v0, u1, v1) => { ctx.moveTo(...pt(u0, v0)); ctx.lineTo(...pt(u1, v0)); ctx.lineTo(...pt(u1, v1)); ctx.lineTo(...pt(u0, v1)); ctx.closePath(); };
  rect(-C / 2, -h / 2, C / 2, h / 2);
  for (const s2 of (forme && forme.cotes) || []) { const sg = (s2 + 2) % 4 === (d + 1) % 4 ? 1 : -1; rect(-h / 2, sg < 0 ? -C / 2 : h / 2, h / 2, sg < 0 ? -h / 2 : C / 2); }
}
function corpsTapis(ctx, x, y, C, d, forme) {
  solZ(ctx, 0); ctx.save(); ctx.translate(2, 7); contourTapis(ctx, x, y, C, d, forme); ctx.fillStyle = 'rgba(0,0,0,.4)'; ctx.fill(); ctx.restore();
  for (let z = 0; z <= HT_F; z += 1) { const q = z / HT_F; solZ(ctx, z); contourTapis(ctx, x, y, C, d, forme); ctx.fillStyle = `rgb(${8 + q * 22 | 0},${17 + q * 34 | 0},${29 + q * 46 | 0})`; ctx.fill(); }
}
// v18 : le geste de chaque machine, pendant qu'elle travaille (p de 0 à 1) : la pièce s'ouvre, tourne, se dépile, prend le bain.
const doux = (a, b, x) => { const q = Math.min(1, Math.max(0, (x - a) / (b - a))); return q * q * (3 - 2 * q); };
function travailF(m, c, k) {
  if (!m.pret || !m.t0 || !m.entree) return null;
  const p = Math.min(1, Math.max(0, (m.t0 - m.t + Math.min(1, FJ.frac)) / m.t0)), md = M.mode(c), o = m.entree, g = M.geoDe(o), G = M.GEO[g];
  if (md.A) {
    const A = G[md.A], ax = md.A === 'EST' ? 1 : 0, ay = md.A === 'EST' ? 0 : -1, e = doux(.35, .75, p) * .35;
    if (md.larg === 2) { // la seconde moitié glisse vers la seconde case
      const sd = (c.d + 1) % 4, sl = doux(.7, 1, p) * 10, bx = DX[sd] * sl - ax * e, by = DY[sd] * sl - ay * e;
      return { e: { off: (z, i) => A.includes(i) ? [ax * e, ay * e, 0] : [bx, by, 0], plat2: [bx, by, doux(.7, 1, p)] } };
    }
    return { e: { off: (z, i) => A.includes(i) ? [ax * e, ay * e, 0] : [-ax * e, -ay * e, 0], alpha: (z, i) => A.includes(i) ? 1 : 1 - .8 * doux(.6, 1, p) } };
  }
  if (fm(c.k) === 'tourneuse') {
    if (md.centre) { const B = M.boite(o.f), dx = Math.floor((M.NC - B.a) / 2) - B.c0, dy = Math.floor((M.NR - B.b) / 2) - B.r0, e = doux(.1, .9, p); return { e: { off: () => [dx * e, dy * e, 0] } }; }
    const n = g === 'rond' ? (md.n > 4 ? md.n - 8 : md.n) : 4; return { e: { rot: doux(.05, .95, p) * n * Math.PI / 4 } };
  }
  if (md.matrice) {
    const pr = new Set(); let n = M.MATRICES[md.matrice].n;
    for (let z = o.f.length - 1; z >= 0 && n; z--) for (let i = 0; i < o.f[z].length && n; i++) { const q = o.f[z][i]; if (q && q.t !== 'P' && q.t !== 'c') { pr.add(z * 64 + i); n--; } }
    const e = doux(.15, .65, p), pris = (z, i) => pr.has(z * 64 + i);
    return { e: { chaud: doux(.1, .7, p) * .9, off: (z, i) => pris(z, i) ? [0, 0, .5 * doux(0, .2, p) - .5 * e] : [0, 0, 0], alpha: (z, i) => pris(z, i) ? 1 - .6 * doux(.7, 1, p) : 1 } };
  }
  if (md.depile) { const sd = M.cote(c), l = doux(0, .5, p) * 1.2, sl = doux(.55, 1, p) * 1.4; return { e: { off: z => z >= 1 ? [DX[sd] * sl, DY[sd] * sl, l] : [0, 0, 0] } }; }
  if (md.axe) { const top = o.f.length - 1, e = doux(.1, .75, p); return { e: { chaud: doux(.2, .8, p) * .5, off: z => z === top ? [0, 0, -.7 * e] : [0, 0, 0], alpha: z => z === top ? 1 - .7 * doux(.7, 1, p) : 1 } }; }
  if (md.marier) return m.attente ? { a: { alpha: () => 1 - doux(.6, .95, p) } } : null;
  if (md.deux) return m.attente ? { a: { dzG: o.f.length + (1 - doux(.1, .9, p)) * 1.8, sansPlateau: true } } : null;
  if (md.tenons) return { e: { dzG: doux(.1, .8, p) } };
  if (md.bain) { const tb = FJ.S.bains && FJ.S.bains.machine[k]; return tb ? { e: { peint: { t: tb, a: doux(.15, .85, p), tout: md.tout || md.email } } } : null; }
  return null;
}
function basculeUnie() { VUE_UNIE = !VUE_UNIE; try { localStorage.setItem('fondation.ingenierie.uni', VUE_UNIE ? '1' : '0'); } catch (e) { } construitF(); majF(); }
function dessineF(t) {
  const S = FJ.S, ctx = fx, C = CF, W = X.F.W, H = X.F.H, f = lisse(FJ.frac), P = FJ.plan;
  ecran(ctx); ctx.clearRect(0, 0, WF, HF);
  solZ(ctx, 0); sol(ctx, W, H, C);
  marque(ctx, P.sortie.x, P.sortie.y, C, 'rgba(95,224,160,1)', FJ.etape === 0 ? '1 · SORTIE' : 'SORTIE');
  if (FJ.etape >= 2) dessineEntreeF(ctx, P.entree, C, P.mat);
  else { marque(ctx, P.entree.x, P.entree.y, C, FJ.etape === 1 ? 'rgba(67,209,255,1)' : 'rgba(110,135,160,1)', FJ.etape === 1 ? '2 · ENTRÉE' : 'ENTRÉE'); flecheSortie(ctx, P.entree.x * C + C / 2, P.entree.y * C + C / 2, P.entree.d, C / 2 - 6, '#43d1ff'); }
  const phase = S.tick + f;
  // tapis en relief, du fond vers l'avant puis de gauche à droite (on voit leur flanc droit)
  const tapis = Object.keys(P.grille).filter(k => surT(P.grille[k].k)).map(k => { const [x, y] = M.xy(k); return { k, x, y }; }).sort((a, b) => a.y - b.y || a.x - b.x);
  for (const q of tapis) {
    const c = P.grille[q.k]; if (c.k === 'pont') { solPont(ctx, q.x * C, q.y * C, C, c.d, phase); continue; }
    const fo = M.estAig(c.k) ? undefined : formeTapis(P.grille, q.x, q.y, c.d, [P.entree], true);
    corpsTapis(ctx, q.x * C, q.y * C, C, c.d, fo);
    solZ(ctx, HT_F); dessineTapis(ctx, q.x * C, q.y * C, C, c.d, c.k === 'tapis2' ? phase * 2 : phase, fo);
    if (c.k === 'tapis2') bordsRapide(ctx, q.x * C, q.y * C, C, c.d);
  }
  for (const k in P.grille) if (P.grille[k].k === 'tuyau') dessineConduite(ctx, P, k, C, t);
  solZ(ctx, 0);
  for (const k in P.grille) {
    const c = P.grille[k]; if (c.de || c.k === 'tapis' || c.k === 'poubelle' || c.k === 'tuyau' || c.k === 'pompe') continue;
    if (c.k === 'melangeur') { const [x, y] = M.xy(k); flecheSortie(ctx, x * C + C / 2, y * C + C / 2, c.d, C / 2 - 2, T_HEX[FJ.S.bains && FJ.S.bains.reseau[k]] || '#6c7f94'); continue; }
    const [x, y] = M.xy(k);
    if (M.estAig(c.k)) { flecheSortie(ctx, x * C + C / 2, y * C + C / 2, M.cote(c), C / 2 - 2, '#ffb547'); continue; }
    if (surT(c.k)) continue;
    flecheSortie(ctx, x * C + C / 2, y * C + C / 2, c.d, C / 2 - 2, '#43d1ff');
    if (larg2(c.k)) { const s2 = M.fSec(x, y, c.d); flecheSortie(ctx, s2.x * C + C / 2, s2.y * C + C / 2, c.d, C / 2 - 2, '#43d1ff'); }
    if (M.mode(c).depile || M.mode(c).reste) flecheSortie(ctx, x * C + C / 2, y * C + C / 2, M.cote(c), C / 2 - 2, '#ffb547');
    if (M.aRejet(c) && !M.mode(c).reste) flecheSortie(ctx, x * C + C / 2, y * C + C / 2, M.rej(c), C / 2 - 2, M.rejetBranche(P, k, c) ? '#ff6f6f' : 'rgba(255,111,111,.32)'); // D398 : la sortie rejet (pâle si elle ne donne sur rien)
  }
  // élément choisi (tapis, entrée, sortie) : souligné sur le sol
  if (FJ.sel) {
    const q = FJ.sel === 'sortie' || FJ.sel === 'entree' ? P[FJ.sel] : P.grille[FJ.sel] && surT(P.grille[FJ.sel].k) ? (([x, y]) => ({ x, y }))(M.xy(FJ.sel)) : null;
    if (q) { solZ(ctx, P.grille[FJ.sel] ? HT_F : 0); ctx.save(); ctx.setLineDash([7, 5]); ctx.lineDashOffset = -t / 40; ctx.strokeStyle = '#43d1ff'; ctx.lineWidth = 2.5; ctx.strokeRect(q.x * C + 2, q.y * C + 2, C - 4, C - 4); ctx.restore(); solZ(ctx, 0); }
  }
  // glisser une machine : sa place d'arrivée
  if (fBouge && fBouge.vers) {
    const c = P.grille[fBouge.k];
    if (c) { const { x, y } = fBouge.vers, s2 = larg2(c.k) ? M.fSec(x, y, c.d) : { x, y }; ctx.save(); ctx.setLineDash([7, 5]); ctx.strokeStyle = '#43d1ff'; ctx.lineWidth = 2.5; ctx.strokeRect(Math.min(x, s2.x) * C + 4, Math.min(y, s2.y) * C + 4, (Math.abs(s2.x - x) + 1) * C - 8, (Math.abs(s2.y - y) + 1) * C - 8); ctx.restore(); }
  }
  // aperçu de pose
  let fantome = null;
  if (fDeplace && FJ.survol) { const { x, y } = FJ.survol; ctx.save(); ctx.setLineDash([6, 4]); ctx.strokeStyle = fDeplace.quoi === 'entree' ? '#43d1ff' : '#5fe0a0'; ctx.lineWidth = 2; ctx.strokeRect(x * C + 4, y * C + 4, C - 8, C - 8); ctx.restore(); }
  else if (FJ.survol && !FJ.joue && FJ.outil && M.fDansPlan(P, FJ.survol.x, FJ.survol.y)) {
    const { x, y } = FJ.survol;
    ctx.strokeStyle = FJ.outil === 'gomme' ? '#ff5f5f' : '#43d1ff'; ctx.lineWidth = 2; ctx.strokeRect(x * C + 1, y * C + 1, C - 2, C - 2);
    if (surT(FJ.outil)) { ctx.globalAlpha = .55; solZ(ctx, HT_F); dessineTapis(ctx, x * C, y * C, C, FJ.dir, 0); ctx.globalAlpha = 1; if (FJ.outil === 'trieur') { const xx = x, yy = y; fantome = { y: yy * C + C - 3, x: xx * C, dessin: () => { ctx.globalAlpha = .55; calibreTrieur(ctx, { k: 'trieur', d: FJ.dir, r: FJ.reglage.trieur }, xx * C, yy * C, C); ctx.globalAlpha = 1; } }; } }
    else if (FJ.outil !== 'gomme') {
      const larg = larg2(FJ.outil), s2 = M.fSec(x, y, FJ.dir), x0 = (larg ? Math.min(x, s2.x) : x) * C, y0 = (larg ? Math.min(y, s2.y) : y) * C;
      fantome = { y: y0 + (larg ? Math.abs(s2.y - y) + 1 : 1) * C, x: x0, dessin: () => { ctx.globalAlpha = .5; dessineMachineF(ctx, { k: FJ.outil, d: FJ.dir, r: FJ.reglage[FJ.outil] }, x0, y0, (larg ? Math.abs(s2.x - x) + 1 : 1) * C, (larg ? Math.abs(s2.y - y) + 1 : 1) * C, false, t, null); ctx.globalAlpha = 1; solZ(ctx, 0); flecheSortie(ctx, x * C + C / 2, y * C + C / 2, FJ.dir, C / 2 - 2, '#43d1ff'); } };
    }
  }
  // volumes : machines (avec les blocs posés dessus) et pièces, du fond vers l'avant, de gauche à droite
  const fl = Math.min(1, FJ.frac); // les pièces glissent à vitesse constante d'une case à l'autre
  const pos = o => ({ x: lerp(o.px ?? o.x, o.x, fl) * C + C / 2, y: lerp(o.py ?? o.y, o.y, fl) * C + C / 2 });
  const maitre = (x, y) => { const c = P.grille[x + ',' + y]; return c ? (c.de || x + ',' + y) : null; };
  const vol = [], dessus = {};
  // la coulée sort chaude de la Fonderie et refroidit en quelques cycles
  const chaleur = o => o.ne == null ? 0 : Math.max(0, 1 - (S.tick - o.ne + fl - 1) / 5);
  const objet = (o, alpha, z, fxo) => { const p = pos(o); return () => { ctx.globalAlpha = alpha; ecran(ctx); const ch = chaleur(o); dessineObjetF35(ctx, o, sx35(p.x, p.y), sy35(p.y, z), C, ch > 0 ? { ...(fxo || {}), chaud: ch } : fxo); ctx.globalAlpha = 1; }; };
  for (const k in S.machines) {
    const m = S.machines[k], c = P.grille[k], zt = HAUT_T[c.k] + 1, l = dessus[k] = [];
    const tr = travailF(m, c, k);
    if (m.entree) l.push(objet(m.entree, 1, zt, tr && tr.e));
    if (m.attente) l.push(objet(m.attente, .95, zt, tr && tr.a));
    for (const so of m.sorties) { const km = maitre(so.o.x, so.o.y); if (km && !surT(P.grille[km].k)) (dessus[km] = dessus[km] || []).push(objet(so.o, 1, HAUT_T[P.grille[km].k] + 1)); else l.push(objet(so.o, 1, HT_F + 2)); }
  }
  for (const k in P.grille) {
    const c = P.grille[k]; if (c.de || c.k === 'tapis') continue;
    if (c.k === 'tapis2' || c.k === 'tuyau') continue;
    if (c.k === 'pompe' || c.k === 'melangeur') { const [x, y] = M.xy(k); vol.push({ y: y * C + C - 6, x: x * C, dessin: () => (c.k === 'pompe' ? dessinePompe : dessineMelangeur)(ctx, c, k, x * C, y * C, C, t) }); continue; }
    if (c.k === 'pont') { const [x, y] = M.xy(k); vol.push({ y: y * C + C / 2 + .5, x: x * C, dessin: () => tablierPont(ctx, c, x * C, y * C, C, phase) }); continue; }
    if (M.estAig(c.k)) { const [x, y] = M.xy(k); vol.push({ y: y * C + C - 3, x: x * C, dessin: () => boitierAiguilleur(ctx, c, x * C, y * C, C) }); continue; }
    if (c.k === 'trieur') { const [x, y] = M.xy(k); vol.push({ y: y * C + C - 3, x: x * C, dessin: () => calibreTrieur(ctx, c, x * C, y * C, C) }); continue; }
    const m = S.machines[k], actif = !!(m && (m.entree || m.sorties.length)), { x0, y0, w, h } = cadreMachine(k);
    vol.push({ y: y0 + h - 2, x: x0, dessin: () => {
      const fa = dessineMachineF(ctx, c, x0, y0, w, h, actif, t, k, () => (dessus[k] || []).forEach(d => d()));
      if (m && m.reserve && m.reserve.length && fa) { ecran(ctx); const lab = m.reserve.length + ' / 3'; ctx.font = '700 11px Rajdhani'; ctx.textAlign = 'center'; const X0 = (fa.fx0 + fa.fx1) / 2, Y0 = fa.fy1 - 50; ctx.fillStyle = 'rgba(4,10,18,.85)'; ctx.fillRect(X0 - 18, Y0 - 11, 36, 14); ctx.fillStyle = '#ffd27a'; ctx.fillText(lab, X0, Y0); solZ(ctx, 0); }
      if (m && m.pret && fa) { // jauge de travail, en bas de la face avant
        const tot = M.F_OUTILS[c.k].t, av = Math.min(1, (tot - m.t + f) / tot);
        ctx.fillStyle = 'rgba(0,0,0,.8)'; ctx.fillRect(fa.fx0 + 8, fa.fy0 - 5, fa.fx1 - fa.fx0 - 16, 3);
        ctx.fillStyle = '#ffb547'; ctx.fillRect(fa.fx0 + 8, fa.fy0 - 5, (fa.fx1 - fa.fx0 - 16) * av, 3);
      }
    } });
  }
  if (fantome) vol.push(fantome);
  // icônes : ce qui sort (sur la sortie), ce qui entre (sur l'entrée)
  { const so = P.sortie, gx = so.x * C + C / 2, gy = so.y * C + C / 2;
    if (FJ.etape >= 1) vol.push({ y: gy - 1, x: gx, dessin: () => { ecran(ctx); ctx.globalAlpha = .9; dessineCmd(ctx, FJ.cmd, sx35(gx, gy + C * .14), sy35(gy + C * .14, 0) - 2, C * .2); ctx.globalAlpha = 1; } });
    else
    vol.push({ y: gy - 1, x: gx, dessin: () => { ecran(ctx); const X0 = sx35(gx, gy), Y0 = sy35(gy, 0);
      if (FJ.etape === 0) { ctx.globalAlpha = .55 + .45 * Math.sin(t / 220); ctx.font = '700 30px Rajdhani'; ctx.textAlign = 'center'; ctx.fillStyle = '#5fe0a0'; ctx.fillText('?', X0, Y0 + 16); ctx.globalAlpha = 1; return; }
      ctx.save(); ctx.globalAlpha = .9; if (FJ.cmd.id === 'fil') ctx.filter = CUIVRE; dessinePiece(ctx, FJ.cmd.id, X0, Y0 + (FJ.cmd.id === 'ipn' ? 12 : 8), C * .38); ctx.restore(); } }); }
  { const en = P.entree, gx = en.x * C + C / 2, gy = en.y * C + C / 2, occupe = S.objets[en.x + ',' + en.y];
    if (!occupe) vol.push({ y: gy - 1, x: gx, dessin: () => { ecran(ctx); const X0 = sx35(gx, gy), Y0 = sy35(gy, 0);
      if (FJ.etape < 2) { ctx.globalAlpha = FJ.etape === 1 ? .55 + .45 * Math.sin(t / 220) : .35; ctx.font = '700 30px Rajdhani'; ctx.textAlign = 'center'; ctx.fillStyle = '#43d1ff'; ctx.fillText('?', X0, Y0 + 16); ctx.globalAlpha = 1; return; }
      ctx.save(); ctx.globalAlpha = .85; dessineForme(ctx, M.formeMoule(P).f, X0, Y0 + 2, C * .22, 'iso', true, P.mat, P.entree.moule || 'lingot'); ctx.restore(); } }); }
  for (const o of Object.values(S.objets)) { const p = pos(o), q = P.grille[o.x + ',' + o.y], haut = q && q.k === 'pont' && o.dir % 2 === q.d % 2, sas = o.x === P.entree.x && o.y === P.entree.y && o.px === o.x && o.py === o.y; vol.push({ y: p.y + (haut ? 1 : 0), x: p.x, dessin: objet(o, sas && o.monte ? Math.min(1, .15 + fl * 1.3) : 1, sas ? (o.monte ? -16 + 19 * lisse(fl) : 3) : haut ? HT_F + 20 : HT_F + 2) }); }
  for (const o of S.livres) { const p = pos(o); vol.push({ y: p.y, x: p.x, dessin: objet(o, 1 - fl * fl, HT_F + 2 - (o.jete ? 6 : 12) * doux(.4, 1, fl)) }); }
  // débris : la moitié perdue glisse de la table et tombe en tournant
  FJ.debris = (FJ.debris || []).filter(d => t - d.t < 950);
  for (const d of FJ.debris) {
    const a = (t - d.t) / 950, cl = P.grille[d.x + ',' + d.y], z0 = cl ? (HAUT_T[cl.k] || 24) + 1 : 24, gx = d.x * C + C / 2 + a * 12, gy = d.y * C + C / 2 + doux(0, .5, a) * C * .46;
    vol.push({ y: d.y * C + C - 1, x: gx, dessin: () => { ecran(ctx); ctx.globalAlpha = Math.max(0, 1 - a * a); dessineForme(ctx, d.f, sx35(gx, gy), sy35(gy, Math.max(0, z0 - z0 * doux(.25, 1, a))), C * .25, 'iso', false, d.m, d.pl, { rot: a * 1.4 }); ctx.globalAlpha = 1; } });
  }
  vol.sort((a, b) => a.y - b.y || a.x - b.x);
  for (const v of vol) v.dessin();
  ecran(ctx);
  // chutes : petit texte qui s'envole
  FJ.chutes = FJ.chutes.filter(c => t - c.t < 1100);
  for (const c of FJ.chutes) {
    const a = (t - c.t) / 1100, gy = c.y * C + C / 2;
    ctx.globalAlpha = 1 - a; ctx.fillStyle = c.plus ? '#5fe0a0' : '#ffb547'; ctx.font = '700 ' + (c.plus ? 16 : 14) + 'px Rajdhani'; ctx.textAlign = 'center';
    if (c.plus) { ctx.fillText('+1', sx35(c.x * C + C / 2, gy), sy35(gy, 44) - a * 30); ctx.globalAlpha = 1; continue; }
    ctx.fillText(c.brise ? c.v + ' émail brisé' : c.v + (c.v > 1 ? ' cubes ' : ' cube ') + (c.rogne ? 'rogné' : 'jeté') + (c.v > 1 ? 's' : ''), sx35(c.x * C + C / 2, gy), sy35(gy, 70) - a * 26); ctx.globalAlpha = 1;
  }
  dessineParticules(ctx, FJ, t);
  solZ(ctx, 0);
  if (Object.keys(P.grille).length) erreurSur(ctx, S.bloque ? S.raison : FJ.prev.S.bloque ? FJ.prev.S.raison : null, C, t);
  ecran(ctx);
}
function infoF(e, x, y) {
  const P = FJ.plan, k = x + ',' + y, c = P.grille[k], R = FJ.prev && FJ.prev.S.bloque ? FJ.prev.S.raison : null;
  const pb = R && R.x === x && R.y === y ? '<br><span style="color:#ffb0b0">' + R.txt + '</span>' : '';
  if (x === P.entree.x && y === P.entree.y) return info(e, `<b>Entrée · ${M.formeMoule(P).nom.toLowerCase()} ${deMat(P.mat)}</b>Une coulée (${M.formeMoule(P).dims}) tous les 4 cycles, choisi à la Fonderie. Glisse-la pour la déplacer ; un clic la fait tourner.${pb}`);
  if (x === P.sortie.x && y === P.sortie.y) return info(e, `<b>Sortie · ${FJ.cmd.nom.toLowerCase()}</b>Ne prend que ${FJ.cmd.des}, par n’importe quel côté ; tout le reste arrête la ligne. Glisse-la pour la déplacer.${pb}`);
  if (!c) return info(e, pb ? '<b>Case vide</b>' + pb : null);
  const km = c.de || k, cm = P.grille[km], o = M.F_OUTILS[cm.k], m = FJ.S.machines[km];
  if (km === FJ.sel && !$('f-pop').hidden) return info(e, null); // sa fiche est déjà ouverte
  let etat = '';
  if (m && (m.entree || m.attente)) etat = '<br>' + (m.pret ? 'En cours : ' : 'Attend sa seconde pièce : ') + [m.entree, m.attente].filter(Boolean).map(q => M.NOM_OBJ(q)).join(' + ');
  if (FJ.S.bains && (FJ.S.bains.reseau[km] || FJ.S.bains.machine[km])) etat += '<br>Bain : ' + (NOM_T[FJ.S.bains.reseau[km] || FJ.S.bains.machine[km]] || 'deux bains mêlés');
  const ob = FJ.S.objets[k]; if (ob) etat = '<br>Porte : ' + M.NOM_OBJ(ob);
  const rg = M.reglage(cm);
  info(e, `<b>${o.nom}${rg ? ' · ' + rg.nom : ''}</b>${rg ? maj(rg.role) + '. Refuse ce qui ne convient pas.' : o.role}${cm.k !== 'tapis' ? '<br><span style="color:#9fb6cf">Clic : ses réglages, Tourner, Retirer.</span>' : ''}${cm.k !== 'tapis' ? '<br>' + o.mw + ' MW' + (o.t ? ' · ' + o.t + ' cycles' : '') : ''}${etat}${pb}`);
}
const maj = t => t.charAt(0).toUpperCase() + t.slice(1);
function poseF(x, y, outil, dir, noter = true, r, r2, sc) {
  if (outil === 'gomme') { if (!FJ.plan.grille[x + ',' + y]) return; if (noter) FJ.noter(); M.fRetirer(FJ.plan, x, y); }
  else {
    { const c = FJ.plan.grille[x + ',' + y], cm = c && (c.de ? FJ.plan.grille[c.de] : c); if (!(cm && cm.k === outil) && reste(FJ, outil) <= 0) { flash('f-bandeau', manque(M.F_OUTILS[outil].nom)); return; } }
    const avant = JSON.stringify(FJ.plan.grille);
    const essai = { ...FJ.plan, grille: clone(FJ.plan.grille) };
    const err = M.fPoser(essai, x, y, outil, dir, r ?? FJ.reglage[outil], r2 ?? FJ.reglage2[outil], sc ?? FJ.cote[outil]);
    if (err) { flash('f-bandeau', err); return; }
    if (JSON.stringify(essai.grille) === avant) return;
    if (noter) FJ.noter();
    FJ.plan.grille = essai.grille;
  }
  FJ.exemple = null; FJ.change();
}
function flash(id, t) { if (EP && EP.flash(t)) return; const b = $(id); b.hidden = false; b.className = 'bandeau erreur'; b.textContent = t; clearTimeout(flash[id]); flash[id] = setTimeout(() => { b.hidden = true; majF(); majA(); }, 2600); }
let fGlisse = null, fDeplace = null, fBouge = null;
// v11 : glisser une machine posée (mains vides) la déplace, avec son sens et son réglage.
function deplacerMachine(k, nx, ny) {
  const P = FJ.plan, c = P.grille[k]; if (!c) return;
  const cases = [[nx, ny]]; if (larg2(c.k)) { const s2 = M.fSec(nx, ny, c.d); cases.push([s2.x, s2.y]); }
  for (const [x, y] of cases) {
    if (!M.fDansPlan(P, x, y)) return flash('f-bandeau', 'Pas la place ici : hors de la ligne, ou sur l’entrée ou la sortie.');
    const q = P.grille[x + ',' + y]; if (q && q !== c && q.de !== k) return flash('f-bandeau', 'Case occupée : retire d’abord ce qui s’y trouve.');
  }
  FJ.noter(); const [ox, oy] = M.xy(k); M.fRetirer(P, ox, oy); M.fPoser(P, nx, ny, c.k, c.d, c.r, c.r2, c.s);
  FJ.sel = nx + ',' + ny; FJ.exemple = null; FJ.change();
}
// v10 : une machine en relief se clique sur ce qu'on voit d'elle (dessus et face avant), pas sur la case du sol derrière.
function machineSous(e) {
  const r = fCan.getBoundingClientRect(), px = (e.clientX - r.left) / r.width * fCan.clientWidth, py = (e.clientY - r.top) / r.height * fCan.clientHeight;
  let best = null, by = -1;
  for (const k in FJ.plan.grille) {
    const c = FJ.plan.grille[k]; if (c.de || surT(c.k)) continue;
    const { x0, y0, w, h } = cadreMachine(k);
    if (px >= sx35(x0 + 3, y0 + h) && px <= sx35(x0 + w - 3, y0) && py >= sy35(y0 + 6, HAUT_M[c.k]) && py <= sy35(y0 + h - 2) && y0 + h > by) { best = k; by = y0 + h; }
  }
  return best;
}
const dansCanvas = (can, e) => { const r = can.getBoundingClientRect(); return e.clientX >= r.left && e.clientX < r.right && e.clientY >= r.top && e.clientY < r.bottom; };
fCan.addEventListener('contextmenu', e => e.preventDefault());
fCan.addEventListener('pointerdown', e => {
  const { x, y } = caseSous(fCan, CF, e), P = FJ.plan;
  if (e.button === 2) {
    if (FJ.outil) { FJ.outil = null; FJ.sous = null; construitF(); return; }
    const km = machineSous(e), c = P.grille[x + ',' + y], cible = km || (c ? (c.de || x + ',' + y) : null) || (FJ.sel && P.grille[FJ.sel] ? FJ.sel : null);
    if (cible) { const [cx, cy] = M.xy(cible); if (FJ.sel === cible) FJ.sel = null; poseF(cx, cy, 'gomme'); majPop(); }
    return;
  }
  const sp = x === P.entree.x && y === P.entree.y ? 'entree' : x === P.sortie.x && y === P.sortie.y ? 'sortie' : null;
  if (sp) { fDeplace = { quoi: sp, x, y }; fCan.style.cursor = 'grabbing'; return; }
  if (!FJ.outil) { const km = machineSous(e), c = P.grille[x + ',' + y]; FJ.sel = km || (c ? (c.de || x + ',' + y) : null); majPop(); if (FJ.sel) { fBouge = { k: FJ.sel, x, y }; fCan.style.cursor = 'grab'; } return; }
  if (FJ.etape < 2 && FJ.outil !== 'gomme') { FJ.sel = FJ.etape === 0 ? 'sortie' : 'entree'; flash('f-bandeau', FJ.etape === 0 ? 'Commence par la sortie : choisis ce que la ligne produit.' : 'Puis l’entrée : choisis le lingot qui entre.'); majPop(); return; }
  fGlisse = { x, y, premier: true };
  FJ.noter(); poseF(x, y, FJ.outil, FJ.dir, false);
  // v10 : une machine posée ouvre ses réglages sur elle
  const c = FJ.plan.grille[x + ',' + y];
  FJ.sel = FJ.outil !== 'tapis' && FJ.outil !== 'gomme' && c && c.k === FJ.outil && !c.de ? x + ',' + y : null; majPop();
});
fCan.addEventListener('pointermove', e => {
  const { x, y } = caseSous(fCan, CF, e);
  FJ.survol = { x, y };
  if (fBouge && (e.buttons & 1)) { const [mx, my] = M.xy(fBouge.k); fBouge.vers = x === fBouge.x && y === fBouge.y ? null : { x: mx + x - fBouge.x, y: my + y - fBouge.y }; fCan.style.cursor = fBouge.vers ? 'grabbing' : 'grab'; return; }
  if (!FJ.outil) { const km = machineSous(e); if (km) { const [mx, my] = M.xy(km); infoF(e, mx, my); } else infoF(e, x, y); } else infoF(e, x, y);
  if (!fGlisse || !(e.buttons & 1) || (x === fGlisse.x && y === fGlisse.y)) return;
  if (FJ.outil !== 'tapis' && FJ.outil !== 'gomme') return;
  // avance case par case jusqu'au pointeur : aucune case sautée
  while (fGlisse.x !== x || fGlisse.y !== y) {
    const dx = Math.sign(x - fGlisse.x), dy = dx ? 0 : Math.sign(y - fGlisse.y), d = dx === 1 ? 0 : dy === 1 ? 1 : dx === -1 ? 2 : 3;
    if (FJ.outil === 'tapis') { const kp = fGlisse.x + ',' + fGlisse.y; if (FJ.plan.grille[kp] && FJ.plan.grille[kp].k === 'tapis') FJ.plan.grille[kp].d = d; FJ.dir = d; }
    fGlisse = { x: fGlisse.x + dx, y: fGlisse.y + dy };
    poseF(fGlisse.x, fGlisse.y, FJ.outil, d, false);
  }
});
// L'entrée et la sortie se glissent d'une case à l'autre ; un clic sur l'entrée la fait tourner (D348).
addEventListener('pointerup', e => {
  if (!fDeplace) return;
  const d = fDeplace, P = FJ.plan; fDeplace = null; fCan.style.cursor = '';
  if (!dansCanvas(fCan, e)) return;
  const { x, y } = caseSous(fCan, CF, e);
  if (x === d.x && y === d.y) { FJ.outil = FJ.outil === 'gomme' ? null : FJ.outil; FJ.sel = d.quoi; majPop(); return; }
  const essai = { W: P.W, H: P.H, entree: P.entree, sortie: P.sortie, grille: P.grille };
  const err = M.fDeplacer(essai, d.quoi, x, y);
  if (err) return flash('f-bandeau', err);
  FJ.noter(); P.entree = essai.entree; P.sortie = essai.sortie; FJ.exemple = null; FJ.change();
});
addEventListener('pointerup', () => {
  fGlisse = null; aPeint = null;
  if (fBouge) { const b = fBouge; fBouge = null; fCan.style.cursor = ''; if (b.vers) deplacerMachine(b.k, b.vers.x, b.vers.y); }
});
// v11 : la molette tourne la machine tenue (ou celle dont les réglages sont ouverts).
fCan.addEventListener('wheel', e => {
  if (FJ.outil && FJ.outil !== 'gomme') { e.preventDefault(); FJ.dir = (FJ.dir + (e.deltaY > 0 ? 1 : 3)) % 4; construitF(); }
  else if (FJ.sel) { e.preventDefault(); tournerSel(); }
}, { passive: false });
fCan.addEventListener('pointerleave', () => { FJ.survol = null; info(null, null); });


// ═══════════════════════ ASSEMBLEUSE ═══════════════════════
const CA = 76;
// D1632 : ouverte par le jeu pour une recette de l'Assembleuse : son modèle, le montage d'usine, celui à deux bras, le programme
// déjà sauvegardé. Le programme du jeu (programmes.rs) ↔ le plan de la maquette.
const JB = (window.JEU && window.JEU.bras) || null, PHOTOS = {};
const BLOQUEES = new Set((JS && JS.bloquees) || []);
const depuisBras = p => M.aDepuisJeu(JB, X.A, p), versBras = M.aVersJeu;
if (JB) {
  for (const p of JB.modele.pieces) { if (JB.photos[p.objet] && !['vis', 'fil', 'plaque', 'barre', 'disque', 'poutre', 'fixation', 'circuit'].includes(p.objet) && !M.F_COMMANDES.some(c => c.id === p.objet)) { const im = PHOTOS[p.objet] = new Image(); im.onload = () => { if (AJ.lignes) construitA(); }; im.src = JB.photos[p.objet]; } }
  M.aDuJeu(JB);
  if (JB.photo) { const im = PHOTOS.objet = new Image(); im.onload = () => { if (AJ.lignes) construitA(); }; im.src = JB.photo; }
  $('a-ex-t').textContent = JS ? 'Commande spéciale' : 'Montages prêts'; $('a-entrees-k').textContent = '';
  const exemple = (nom, p, rythme) => ({ nom, court: nom, produit: JB.recette, ...depuisBras(p), rythme, note: '' });
  for (const k of Object.keys(X.assembleuse)) delete X.assembleuse[k];
  X.assembleuse.seul = exemple('Un bras · l’usine', JB.usine, JB.rythme_usine);
  X.assembleuse.deux = exemple('Deux bras', JB.deux_bras, JB.rythme_deux_bras);
}
/** Combien de fois plus vite que l'usine, borné comme dans le jeu. */
const partB = rythme => Math.min(1, Math.max(JB.temps_min, rythme / JB.rythme_usine));
const etoilesB = part => JB.etoiles.filter(e => part <= e + 1e-9).length;
/** Les objets en plus que donnent ces étoiles (D1634), et le rythme de l'étoile suivante. */
const plusB = part => { const n = etoilesB(part); return '+' + (n ? fmt(JB.en_plus[n - 1]) : 0) + ' %'; };
const suivanteB = part => { const n = etoilesB(part); return n < 3 ? '<small>' + '★'.repeat(n + 1) + ' à ' + Math.floor(JB.etoiles[n] * JB.rythme_usine) + '</small>' : ''; };
const foisB = part => '×' + (1 / part).toLocaleString('fr-FR', { maximumFractionDigits: 2 });
const starsB = n => '<i class="etoiles" role="img" aria-label="' + n + ' étoiles sur 3">' + '★'.repeat(n) + '<s>' + '★'.repeat(3 - n) + '</s></i>';
const AJ = { plans: new Set(), plan: null, outil: null, dir: 1, ordre: 'P', joue: false, vitesse: 1, accu: 0, frac: 1, exemple: 'seul', S: null, prev: null, survolBras: null, parts: [] };
AJ.reset = () => { AJ.S = M.aDepart(AJ.plan); AJ.accu = 0; AJ.frac = 1; $('a-bilan').hidden = true; majA(); };
AJ.termine = () => AJ.S.fini || !!AJ.S.erreur;
AJ.pas = () => { if (AJ.termine()) return; M.aPas(AJ.S); AJ.frac = 0; AJ.accu = 0; effetsA(); if (AJ.S.fini) bilanA(); majA(); };
AJ.change = () => { AJ.joue = false; AJ.reset(); prevoirA(); construitA(); ecrireMem(); };
AJ.vider = () => { AJ.noter(); AJ.plan.grille = {}; AJ.plan.bras = []; AJ.plan.prog = {}; AJ.exemple = null; AJ.change(); };
AJ.refuse = () => refusStock(AJ, 'a-bandeau');
historique(AJ, () => ({ produit: AJ.plan.produit, entrees: AJ.plan.entrees, sortie: AJ.plan.sortie, grille: AJ.plan.grille, bras: AJ.plan.bras, prog: AJ.plan.prog, longueur: AJ.plan.longueur }), e => { Object.assign(AJ.plan, e); AJ.exemple = null; });
const planA = id => { const e = X.assembleuse[id]; return { ...X.A, sortie: { ...(e.sortie || X.A.sortie) }, produit: e.produit, entrees: clone(e.entrees), grille: clone(e.grille), bras: clone(e.bras), prog: clone(e.prog), longueur: e.longueur }; };
function chargeExempleA(id) { AJ.exemple = id; AJ.plan = planA(id); }
const nomsA = pr => pr.pl || pr.nom.toLowerCase() + 's';
chargeExempleA('seul');
const aCan = $('a-can'), ax = preparePlateau(aCan, X.A.W, X.A.H, CA);
{ const p = $('a-plateau'); p.style.left = (268 + (1296 - X.A.W * CA) / 2) + 'px'; p.style.top = (16 + (676 - X.A.H * CA) / 2) + 'px'; }
// En jeu, seulement les outils qui servent à cette recette.
const A_LISTE = JB
  ? ['bras', 'rail', 'tapis', ...(JB.modele.percee ? ['perceuse'] : []), ...(JB.modele.pieces.slice(1).some(p => !p.vissee) ? ['soudeuse'] : []), ...(JB.modele.pieces.slice(1).some(p => p.vissee) ? ['visseuse'] : []), ...(JB.modele.dose ? ['remplisseuse'] : []), 'gomme']
  : ['bras', 'rail', 'tapis', 'perceuse', 'soudeuse', 'visseuse', 'trefile', 'remplisseuse', 'peintre', 'gomme'];
const A_REFS = {};
for (const [id, ex] of Object.entries(X.assembleuse)) {
  const S = M.aDepart({ ...X.A, produit: ex.produit, entrees: ex.entrees, grille: ex.grille, bras: ex.bras, prog: ex.prog, longueur: ex.longueur });
  for (let i = 0; i < 6000 && !S.fini && !S.erreur; i++) M.aPas(S);
  A_REFS[id] = { court: ex.court, produit: ex.produit, m: M.aMesures(S) };
}
const A_DEFS = JS && JB ? [
  { cle: 'rythme', nom: 'Rythme', u: 'pas par pièce', f: v => fmt(v) },
  { cle: 'cases', nom: 'Cases', u: 'occupées', f: v => fmt(v) },
  { cle: 'nbBras', nom: 'Bras', u: 'posés', f: v => fmt(v) },
] : JB ? [
  { cle: 'rythme', nom: 'Rythme', u: 'pas par pièce', f: v => fmt(v) },
  { cle: 'nbBras', nom: 'Bras', u: 'posés', f: v => fmt(v) },
  { cle: 'surface', nom: 'Surface', u: 'cases', f: v => fmt(v) },
] : [
  { cle: 'rythme', nom: 'Rythme', u: 'pas par pièce', f: v => fmt(v) },
  { cle: 'cycles', nom: 'Test', u: 'pas pour 6 pièces', f: v => fmt(v) },
  { cle: 'mw', nom: 'Puissance', u: 'MW', f: v => fmt(v, 1) },
  { cle: 'cpu', nom: 'CPU', u: 'des bras', f: v => fmt(v) },
  { cle: 'surface', nom: 'Surface', u: 'cases', f: v => fmt(v) },
  { cle: 'nbBras', nom: 'Bras', u: 'posés', f: v => fmt(v) },
];
const ABR = { perceuse: 'PERÇ', soudeuse: 'SOUD', visseuse: 'VISS', trefile: 'TRÉF', remplisseuse: 'REMP', peintre: 'PEINT' };
function prevoirA() {
  const S = M.aDepart(clone(AJ.plan));
  for (let i = 0; i < 6000 && !S.fini && !S.erreur; i++) M.aPas(S);
  const evts = {}, L = AJ.plan.longueur, tour = Math.max(0, Math.floor(S.pas / L) - (S.fini || S.erreur ? 0 : 1) - 1);
  for (const j of S.journal) if (Math.floor(j.pas / L) === tour) (evts[j.i] = evts[j.i] || new Set()).add(ABR[j.outil]);
  AJ.prev = { S, m: M.aMesures(S), evts };
}
const LETTRES = 'ABCDEFGH';
function construitA() {
  const ry = $('a-rayon'); ry.innerHTML = '';
  A_LISTE.forEach((k, i) => {
    const o = M.A_OUTILS[k], b = el('button', 'machine');
    b.innerHTML = `<kbd>${i + 1}</kbd><canvas width="56" height="46"></canvas><b>${k === 'gomme' ? 'Retirer' : k === 'bras' ? 'Bras' : o.nom}</b><span class="prix">${k === 'gomme' ? 'clic droit' : libresTxt(AJ, k)}</span>`;
    b.title = k === 'gomme' ? 'Retirer (ou clic droit sur le plateau)' : o.nom + ' — ' + o.role + ' ' + o.mw + ' MW' + (o.cpu ? ' et ' + o.cpu + ' CPU' : '') + '. ' + detailStock(AJ, k);
    b.setAttribute('aria-pressed', AJ.outil === k);
    if (k !== 'gomme' && reste(AJ, k) <= 0) b.classList.add('epuise');
    b.onclick = () => { AJ.outil = AJ.outil === k ? null : k; construitA(); };
    ry.appendChild(b);
    vignette(b.querySelector('canvas'), (c, w, h) => {
      if (k === 'gomme') { c.strokeStyle = '#ff8f8f'; c.lineWidth = 2.4; c.lineCap = 'round'; c.beginPath(); c.moveTo(w / 2 - 10, h / 2 - 10); c.lineTo(w / 2 + 10, h / 2 + 10); c.moveTo(w / 2 + 10, h / 2 - 10); c.lineTo(w / 2 - 10, h / 2 + 10); c.stroke(); return; }
      if (k === 'tapis') { dessineTapis(c, w / 2 - 20, h / 2 - 20, 40, AJ.dir, 0); return; }
      if (k === 'rail') { dessineRail(c, w / 2 - 22, h / 2 - 22, 44, AJ.dir % 2); return; }
      if (k === 'bras') { dessineBrasA(c, { x: 0, y: 0, d: AJ.dir, e: 0, id: '' }, w / 2 - (DX[AJ.dir] * 14) - 12, h / 2 - (DY[AJ.dir] * 14) - 12, 24, false); return; }
      boitier(c, w / 2 - 18, h / 2 - 18, 36, 38, false, TEINTE[k]); picto(c, k, w / 2, h / 2, 30);
    });
  });
  rayonCommun(AJ, 'a-sens', 'a-ed', construitA);
  const ex = $('a-ex'); if (!JS) ex.innerHTML = '';
  for (const [id, e] of Object.entries(X.assembleuse)) {
    if (JS || (id !== 'seul' && !JB)) continue;
    const b = el('button', 'exemple', `<b>${e.nom}</b><span>${JB ? fmt(e.rythme) + ' pas par pièce' : 'Le montage du tutoriel : un clic le pose sur cette ligne.'}</span>`);
    b.dataset.id = id; b.title = e.note; b.setAttribute('aria-pressed', AJ.exemple === id);
    b.onclick = () => { const avant = AJ.plan, exA = AJ.exemple; chargeExempleA(id); if (refusStock(AJ, 'a-bandeau')) { AJ.plan = avant; AJ.exemple = exA; return; } const nv = AJ.plan; AJ.plan = avant; AJ.noter(); AJ.plan = nv; AJ.change(); };
    ex.appendChild(b);
  }
  // fiche : produit de la ligne
  const pr = M.A_PRODUITS[AJ.plan.produit];
  $('a-fiche-nom').textContent = pr.nom;
  const pz = $('a-prods'); pz.innerHTML = '';
  if (JB) pz.hidden = true;
  else { // D396 : 37 produits, rangés par catégorie ; un bouton pose le montage d'exemple du produit choisi
    pz.style.gridTemplateColumns = '1fr auto';
    const sel = el('select', 'choix-produit'); sel.setAttribute('aria-label', 'Produit de la ligne');
    const cats = {};
    for (const [id, p] of Object.entries(M.A_PRODUITS)) { const ferme = p.plan && !AJ.plans.has(id); if (!cats[p.cat]) { cats[p.cat] = document.createElement('optgroup'); cats[p.cat].label = p.cat; sel.appendChild(cats[p.cat]); } const o = document.createElement('option'); o.value = id; o.textContent = p.nom + (ferme ? ' — plan manquant' : ''); o.disabled = ferme; o.title = M.decrire(p); o.selected = AJ.plan.produit === id; cats[p.cat].appendChild(o); }
    sel.onchange = () => { AJ.noter(); AJ.plan.produit = sel.value; AJ.exemple = null; AJ.change(); };
    const exId = AJ.plan.produit === 'circuit' ? 'seul' : AJ.plan.produit, deja = AJ.exemple === exId;
    const b = el('button', 'btn2', deja ? 'Exemple posé' : 'Poser l’exemple'); b.disabled = deja || !X.assembleuse[exId] || (M.A_PRODUITS[AJ.plan.produit].plan && !AJ.plans.has(AJ.plan.produit));
    b.title = X.assembleuse[exId] ? X.assembleuse[exId].note : '';
    b.onclick = () => { const avant = AJ.plan, exA = AJ.exemple; chargeExempleA(exId); if (refusStock(AJ, 'a-bandeau')) { AJ.plan = avant; AJ.exemple = exA; return; } const nv = AJ.plan; AJ.plan = avant; AJ.noter(); AJ.plan = nv; AJ.change(); };
    pz.appendChild(sel); pz.appendChild(b);
    const gen2 = Object.keys(M.A_PRODUITS).filter(id => M.A_PRODUITS[id].plan), nb = gen2.filter(id => AJ.plans.has(id)).length;
    const lp = el('div', 'plans-l', `<span>Plans : ${nb ? nb + ' sur ' + gen2.length : 'aucun'}. Sans le plan d’un produit Gen. II, sa recette reste fermée. Un plan s’achète, se trouve dans une épave ou s’obtient par la recherche (D399).</span>`);
    const bp = el('button', 'btn2', nb ? 'Reprendre les plans' : 'Donner les plans (maquette)'); bp.title = 'Maquette : en jeu, un plan s’achète, se trouve dans une épave ou s’obtient par la recherche';
    bp.onclick = () => { if (nb) { AJ.plans.clear(); if (M.A_PRODUITS[AJ.plan.produit].plan) { AJ.noter(); AJ.plan.produit = 'circuit'; AJ.exemple = null; AJ.change(); return; } } else gen2.forEach(id => AJ.plans.add(id)); construitA(); };
    lp.appendChild(bp); pz.appendChild(lp);
  }
  vignette($('a-plan'), planProduit);
  const en = $('a-entrees'); en.innerHTML = '';
  for (const e of AJ.plan.entrees) {
    const ligne = el('div', 'entree', `<b>${e.nom}</b>`), ps = el('div', 'morceaux');
    const utiles = new Set(JB ? [] : [pr.base === 'plaque_percee' ? 'plaque' : pr.base, ...pr.fixes.map(q => q[0]), e.piece]); if (utiles.has('fil')) utiles.add('barre');
    for (const [t, p] of Object.entries(M.A_PIECES).filter(([t]) => utiles.has(t))) {
      const b = el('button', 'morceau', `<canvas width="22" height="22"></canvas><span>${p.nom}<em>× ${ENTREPOT[t]}</em></span>`);
      b.setAttribute('aria-pressed', e.piece === t); b.title = 'Entrée ' + e.nom + ' : ' + p.nom.toLowerCase() + ', prise à l’Entrepôt (' + ENTREPOT[t] + ' en stock)';
      b.onclick = () => { if (e.piece === t) return; AJ.noter(); e.piece = t; AJ.exemple = null; AJ.change(); };
      ps.appendChild(b);
      vignette(b.querySelector('canvas'), (x, w, h) => dessinePiece(x, t, w / 2, h / 2, 20));
    }
    if (JB) { // en jeu, chaque entrée a sa pièce ; une prise peut en porter plusieurs
      const p = JB.modele.pieces[AJ.plan.entrees.indexOf(e)];
      ps.className = 'piece-e'; ps.innerHTML = `<canvas width="34" height="34"></canvas><span>${M.A_PIECES[p.objet].nom}${p.par_prise > 1 ? '<em>par ' + p.par_prise + '</em>' : ''}</span>`;
      vignette(ps.querySelector('canvas'), (x, w, h) => dessinePiece(x, p.objet, w / 2, h / 2, 32));
    }
    ligne.appendChild(ps); en.appendChild(ligne);
  }
  // ordres
  const or = $('a-ordres'); or.innerHTML = '<div class="k" style="margin-bottom:2px">Ordres · choisis puis peins</div>';
  for (const [c, long] of Object.entries(M.A_CMDS).concat([['', 'Effacer']])) {
    const nom = JB ? long.replace(' sur le rail', '') : long;
    const b = el('button', 'ordre', `${c ? ICO[c] : ICO.gomme}<span>${nom}</span><kbd>${c ? (c === '+' || c === '-' ? c : c) : 'Suppr'}</kbd>`);
    b.setAttribute('aria-pressed', AJ.ordre === c);
    b.onclick = () => { AJ.ordre = c; construitA(); };
    or.appendChild(b);
  }
  construitLT();
  majA();
}
function construitLT() {
  const P = AJ.plan, L = P.longueur, lt = $('a-lt'), prev = AJ.prev;
  $('a-l').textContent = L;
  { const dispo = (lt.parentNode && lt.parentNode.clientWidth) || 1290, w = Math.max(30, Math.min(38, Math.floor((dispo - 66) / L) - 2)); lt.style.gridTemplateColumns = `${JB ? 92 : 64}px repeat(${L}, ${w}px)`; }
  lt.innerHTML = '';
  if (!P.bras.length) { lt.style.gridTemplateColumns = '1fr'; lt.appendChild(el('div', 'lt-vide', 'Pose un bras sur le plateau : sa piste apparaît ici.')); return; }
  const pasErr = prev.S.erreur ? prev.S.erreurI : -1;
  lt.appendChild(el('div', 'lab out', 'Pas'));
  for (let i = 0; i < L; i++) {
    const b = el('button', 'reg' + (i === pasErr ? ' err' : ''), i + 1); b.dataset.i = i;
    b.title = 'Voir la ligne au pas ' + (i + 1); b.onclick = () => allerAuPas(i + 1);
    lt.appendChild(b);
  }
  lt.appendChild(el('div', 'lab out', 'Outils'));
  for (let i = 0; i < L; i++) { const s = prev.evts[i]; lt.appendChild(el('div', 'evt' + (s ? ' on' : ''), s ? (JB && L > 20 ? '' : [...s].join(' ')) : '')); if (s) lt.lastChild.title = [...s].join(', '); }
  for (const b of P.bras) {
    const lab = el('div', 'lab', `<i>${b.id}</i>${JB ? '' : 'bras'}`); lab.dataset.bras = b.id;
    if (JB) {
      const dep = el('button', 'dep', 'tour ' + ((b.depart || 0) + 1));
      dep.title = 'Le bras ' + b.id + ' commence au tour ' + ((b.depart || 0) + 1) + '. Un clic : un tour plus tard ; clic droit : un tour plus tôt.';
      const regle = s => { AJ.noter(); b.depart = ((b.depart || 0) + s + JB.depart_max + 1) % (JB.depart_max + 1); AJ.exemple = null; AJ.change(); };
      dep.onclick = () => regle(1); dep.oncontextmenu = ev => { ev.preventDefault(); regle(-1); };
      lab.appendChild(dep);
    }
    lab.onpointerenter = () => { AJ.survolBras = b.id; }; lab.onpointerleave = () => { AJ.survolBras = null; };
    lt.appendChild(lab);
    const prog = P.prog[b.id] || (P.prog[b.id] = new Array(L).fill(''));
    for (let i = 0; i < L; i++) {
      const v = prog[i] || '';
      const c = el('button', 'c', v ? ICO[v] : ''); c.dataset.v = v; c.dataset.i = i;
      c.setAttribute('aria-label', 'Bras ' + b.id + ', pas ' + (i + 1) + ' : ' + (v ? M.A_CMDS[v] : 'rien'));
      c.title = 'Bras ' + b.id + ' · pas ' + (i + 1) + ' : ' + (v ? M.A_CMDS[v] : 'rien');
      c.onpointerdown = ev => {
        ev.preventDefault();
        const val = ev.button === 2 ? '' : (prog[i] === AJ.ordre ? '' : AJ.ordre);
        aPeint = { id: b.id, val }; AJ.noter(); peindre(b.id, i, val);
      };
      c.onpointerenter = () => { AJ.survolBras = b.id; AJ.survolCase = { id: b.id, i }; if (aPeint && aPeint.id === b.id) peindre(b.id, i, aPeint.val); };
      c.onpointerleave = () => { AJ.survolCase = null; };
      c.oncontextmenu = ev => ev.preventDefault();
      lt.appendChild(c);
    }
  }
  majTeteLT();
}
let aPeint = null;
function peindre(id, i, val) {
  const prog = AJ.plan.prog[id]; if (prog[i] === val) return;
  prog[i] = val; AJ.exemple = null; AJ.joue = false; AJ.reset(); prevoirA(); construitLT(); majA(); majExA(); ecrireMem(); construitEntete();
}
function majExA() { [...$('a-ex').children].forEach(b => b.setAttribute('aria-pressed', b.dataset.id === AJ.exemple)); }
function allerAuPas(n) {
  AJ.joue = false; AJ.S = M.aDepart(AJ.plan); $('a-bilan').hidden = true;
  for (let i = 0; i < n && !AJ.termine(); i++) M.aPas(AJ.S);
  AJ.frac = 1; majA();
}
function majTeteLT() {
  const S = AJ.S; if (!S) return;
  const i = S.pas ? (S.pas - 1) % AJ.plan.longueur : -1;
  document.querySelectorAll('#a-lt [data-i]').forEach(e => e.classList.toggle(e.classList.contains('reg') ? 'joue' : 'joue', +e.dataset.i === i));
}
function majA() {
  const S = AJ.S; if (!S || !AJ.prev) return;
  const b = $('a-bandeau');
  if (S.erreur) { b.hidden = false; b.className = 'bandeau erreur'; b.textContent = S.erreur + ' (pas ' + (S.erreurI + 1) + ' du tour ' + (Math.floor(S.pas / AJ.plan.longueur) + 1) + ')'; }
  else if (!AJ.plan.bras.length) { b.hidden = false; b.className = 'bandeau attente'; b.textContent = 'Ligne à l’arrêt : pose un bras et programme-le pour qu’elle produise.'; }
  else b.hidden = true;
  const P = AJ.prev, etat = $('a-etat'), pr = M.A_PRODUITS[AJ.plan.produit];
  if (!AJ.plan.bras.length) { etat.className = 'lt-etat'; etat.textContent = ''; }
  else if (P.S.erreur) { etat.className = 'lt-etat err'; etat.textContent = 'Prototype refusé : arrêt au pas ' + (P.S.erreurI + 1) + ' du tour ' + (Math.floor(P.S.pas / AJ.plan.longueur) + 1) + ' : ' + P.S.erreur; }
  else if (P.S.fini) { etat.className = 'lt-etat ok'; etat.textContent = 'Prototype validé : ' + pr.cible + ' ' + nomsA(pr) + ' en ' + P.S.pas + ' pas, 1 tous les ' + fmt(P.m.rythme) + ' pas.'; }
  else { etat.className = 'lt-etat'; etat.textContent = 'Le prototype ne livre pas encore de ' + pr.nom.toLowerCase() + '.'; }
  const rq = $('a-req'); rq.innerHTML = '';
  const besoin = {};
  [M.nomPart(pr.base) + ' dessous'].concat(pr.fixes.map(([t, l]) => M.lie(t, l))).forEach(n => { besoin[n] = (besoin[n] || 0) + 1; });
  for (const [n, c] of Object.entries(besoin)) rq.appendChild(el('div', 'req', `<b>${c} ×</b>${n}`));
  const mp = M.aMesuresPlan(AJ.plan);
  if (JS) blocS(false);
  $('a-leds').innerHTML = (JS ? [['Pas par pièce', P.S.fini ? fmt(P.m.rythme) : '—', ''], ['Cases occupées', Object.keys(AJ.plan.grille).length, ''], ['Étoiles', starsB(P.S.fini ? etoilesS(mesureS(false)) : 0), '']] : JB ? [['Contre l’usine', P.S.fini ? foisB(partB(P.m.rythme)) : '—', ''], ['Pas par pièce', P.S.fini ? suivanteB(partB(P.m.rythme)) + fmt(P.m.rythme) : '—', ''], ['Objets en plus', P.S.fini ? plusB(partB(P.m.rythme)) : '—', '']] : [['Puissance', fmt(mp.mw, 1) + ' MW', ''], ['CPU des bras', mp.cpu, '']]).concat([ [JB ? 'Test' : 'Test : ' + nomsA(pr), S.prod + ' / ' + pr.cible, P.S.erreur ? 'err' : 'att']])
    .map(([n, v, c]) => `<div class="led"><span>${n}</span><b class="${c}">${v}</b></div>`).join('');
  majTeteLT();
  if (AJ.majBoutons) AJ.majBoutons();
  construitEntete();
}
function bilanA() {
  const m = { ...M.aMesures(AJ.S), cases: Object.keys(AJ.plan.grille).length }, bi = $('a-bilan'), pr = M.A_PRODUITS[AJ.plan.produit], sv = AJ.lignes[AJ.n].sauve;
  bi.className = 'bilan';
  bi.innerHTML = `<h2>Prototype validé</h2><p class="sous">${pr.cible} ${nomsA(pr)} conformes en ${m.cycles} pas · en régime, 1 ${pr.nom.toLowerCase()} tous les ${fmt(m.rythme)} pas${JS ? ' · ' + starsB(etoilesS(mesureS(false))) : JB ? ' · ' + starsB(etoilesB(partB(m.rythme))) + ' ' + foisB(partB(m.rythme)) + ' contre l’usine, ' + plusB(partB(m.rythme)) + ' d’objets' : ' · ' + fmt(m.mw, 1) + ' MW et ' + m.cpu + ' CPU'}.</p><div class="cmp"></div><div class="pied"><button class="btn2 primaire" id="a-bilan-sauve"${JS && !rendableS(false) ? ' disabled' : ''}>${JS ? 'Rendre le prototype' : 'Sauvegarder la configuration'}</button><button class="btn2" id="a-bilan-ok">Retour au montage</button></div>`;
  comparaison(bi.querySelector('.cmp'), A_DEFS, m, sv ? [{ court: 'Sauvegardée', m: sv.m }] : JB && !JS ? [{ court: 'L’usine', m: A_REFS.seul.m }] : []);
  const p = $('a-plateau'); bi.style.left = (parseFloat(p.style.left) + (X.A.W * CA - 760) / 2) + 'px'; bi.style.top = (parseFloat(p.style.top) + 70) + 'px';
  bi.hidden = false; $('a-bilan-ok').onclick = () => { bi.hidden = true; };
  $('a-bilan-sauve').onclick = () => { bi.hidden = true; sauvegarder(); };
}
// Fiche : vue éclatée du produit de la ligne (dessous en bas), pièce finie à droite.
function planProduit(ctx, w, h) {
  const pr = M.A_PRODUITS[AJ.plan.produit];
  ctx.fillStyle = '#071526'; ctx.fillRect(0, 0, w, h);
  ctx.strokeStyle = 'rgba(120,190,255,.08)'; for (let x = 0; x < w; x += 12) { ctx.beginPath(); ctx.moveTo(x + .5, 0); ctx.lineTo(x + .5, h); ctx.stroke(); } for (let y = 0; y < h; y += 12) { ctx.beginPath(); ctx.moveTo(0, y + .5); ctx.lineTo(w, y + .5); ctx.stroke(); }
  const pieces = [[pr.base, null]].concat(pr.fixes), ys = [116, 72, 30];
  ctx.font = "600 12px 'Exo 2'";
  if (JB) { // toutes les pièces, la base en bas, et la photo de l'objet
    const liste = [[pr.base, null, 1]];
    for (const [t, l] of pr.fixes) { const la = liste.find(q => q[0] === t && q[1] === l); if (la) la[2]++; else liste.push([t, l, 1]); }
    const pas = Math.min(40, (h - 10) / liste.length), c = Math.min(38, pas + 6);
    liste.forEach(([t, l, n], i) => {
      const y = h / 2 + (liste.length / 2 - i - .5) * pas;
      dessinePiece(ctx, t, 28, y, c);
      ctx.textAlign = 'left'; ctx.fillStyle = '#c3d6ea'; ctx.fillText((n > 1 ? n + ' × ' : '') + (l ? M.lie(t, l) : M.nomPart(t)), 54, y + 4, w - 54 - 96);
    });
    if (PHOTOS.objet) dessinePhoto(ctx, PHOTOS.objet, w - 50, h / 2, 112);
    return;
  }
  pieces.forEach(([t, l], i) => {
    const y = ys[i];
    dessinePiece(ctx, t, 62, y, t === 'vis' ? 40 : t === 'fil' ? 44 : 52);
    ctx.strokeStyle = 'rgba(67,209,255,.55)'; ctx.setLineDash([3, 3]); ctx.beginPath(); ctx.moveTo(100, y); ctx.lineTo(120, y); ctx.stroke(); ctx.setLineDash([]);
    ctx.textAlign = 'left'; ctx.fillStyle = '#9db9d8'; ctx.fillText(l ? M.lie(t, l) : M.nomPart(t) + (JB ? '' : ', dessous'), 124, y + 4);
  });
  dessineObjetA(ctx, { parts: pieces.map(([t, l]) => ({ t, fixe: true, lien: l })) }, 262, 90, 62);
}
function dessineObjetA(ctx, o, x, y, s) {
  dessineObjetA0(ctx, o, x, y, s);
  if (o.couleur) { ctx.save(); ctx.strokeStyle = T_HEX[o.couleur]; ctx.lineWidth = 3; ctx.globalAlpha = .9; ctx.beginPath(); ctx.ellipse(x, y + s * .08, s * .46, s * .3, 0, 0, 7); ctx.stroke(); ctx.restore(); }
  if (o.fluide) { const h = s * .5, q = Math.min(1, o.fluide.q / 20); ctx.fillStyle = '#0a1424'; ctx.fillRect(x + s * .42, y - h / 2, 6, h); ctx.fillStyle = '#f0965a'; ctx.fillRect(x + s * .42 + 1, y + h / 2 - h * q, 4, h * q); }
}
function dessineObjetA0(ctx, o, x, y, s) {
  o.parts.forEach((p, i) => {
    const yy = y - i * s * .14;
    ctx.globalAlpha = p.fixe || i === 0 ? 1 : .8;
    dessinePiece(ctx, p.t, x, yy, s);
    ctx.globalAlpha = 1;
    if (i && p.fixe) {
      if (p.lien === 'soudure') { ctx.strokeStyle = '#ffb547'; ctx.lineWidth = 3; ctx.beginPath(); ctx.arc(x, yy + s * .05, s * .36, .3, 1.2); ctx.stroke(); }
      else { ctx.fillStyle = '#43d1ff'; ctx.beginPath(); ctx.arc(x + s * .32, yy - s * .1, 4, 0, 7); ctx.fill(); }
    }
  });
}
function dessineRail(ctx, x, y, C, axe) {
  ctx.save(); ctx.translate(x + C / 2, y + C / 2); if (axe) ctx.rotate(Math.PI / 2);
  ctx.fillStyle = 'rgba(0,0,0,.4)'; for (let i = -1; i <= 1; i++) ctx.fillRect(i * C / 3 - 2, -C * .3 + 3, 6, C * .6);
  ctx.fillStyle = '#3b2c16'; for (let i = -1; i <= 1; i++) ctx.fillRect(i * C / 3 - 3, -C * .3, 6, C * .6);
  for (const yy of [-C * .22, C * .22 - 5]) { const g = ctx.createLinearGradient(0, yy, 0, yy + 5); g.addColorStop(0, '#e3d2b0'); g.addColorStop(1, '#7a6a4e'); ctx.fillStyle = g; ctx.fillRect(-C / 2, yy, C, 5); }
  ctx.restore();
}
// Bras à vérin : socle, tige qui s'allonge, pince au bout.
function dessineBrasA(ctx, b, bx, by, C, tenu, ext = b.e, surligne) {
  const cx = bx + C / 2, cy = by + C / 2, ang = b.d * Math.PI / 2, L = (1 + ext) * C;
  ctx.save(); ctx.translate(cx, cy); ctx.rotate(ang);
  ctx.fillStyle = 'rgba(0,0,0,.45)'; ctx.fillRect(6, -C * .1 + 6, L - C * .1, C * .2);
  let g = ctx.createLinearGradient(0, -C * .14, 0, C * .14); g.addColorStop(0, '#6f90ae'); g.addColorStop(.45, '#34536f'); g.addColorStop(1, '#162839');
  ctx.fillStyle = g; rr(ctx, 0, -C * .14, C * .62, C * .28, 3); ctx.fill();
  ctx.fillStyle = 'rgba(0,0,0,.35)'; ctx.fillRect(C * .22, -C * .14, 2, C * .28); ctx.fillRect(C * .42, -C * .14, 2, C * .28);
  g = ctx.createLinearGradient(0, -C * .055, 0, C * .055); g.addColorStop(0, '#ffffff'); g.addColorStop(.4, '#c8d8e8'); g.addColorStop(1, '#7189a2');
  ctx.fillStyle = g; ctx.fillRect(C * .6, -C * .055, Math.max(0, L - C * .74), C * .11);
  g = ctx.createLinearGradient(0, -C * .3, 0, C * .3); g.addColorStop(0, '#f0f6fc'); g.addColorStop(1, '#8ea4ba');
  ctx.fillStyle = g; rr(ctx, L - C * .16, -C * .3, C * .1, C * .6, 2); ctx.fill();
  const ouv = tenu ? C * .16 : C * .26;
  ctx.fillStyle = '#dfe9f3'; ctx.strokeStyle = '#2a3f55'; ctx.lineWidth = 1;
  for (const sg of [-1, 1]) { rr(ctx, L - C * .12, sg * ouv - C * .035, C * .3, C * .07, 1.5); ctx.fill(); ctx.stroke(); }
  ctx.restore();
  const s0 = C * .12, sw = C * .76;
  ctx.fillStyle = 'rgba(0,0,0,.5)'; rr(ctx, bx + s0 + 3, by + s0 + 6, sw, sw, C * .12); ctx.fill();
  g = ctx.createLinearGradient(0, by + s0, 0, by + s0 + sw); g.addColorStop(0, '#29608b'); g.addColorStop(1, '#0d263d');
  ctx.fillStyle = g; rr(ctx, bx + s0, by + s0, sw, sw, C * .12); ctx.fill();
  ctx.strokeStyle = surligne ? '#ffb547' : '#43d1ff'; ctx.lineWidth = surligne ? 3 : 2; ctx.stroke();
  ctx.fillStyle = 'rgba(190,225,255,.4)';
  for (const [a, b2] of [[.22, .22], [.78, .22], [.22, .78], [.78, .78]]) { ctx.beginPath(); ctx.arc(bx + C * a, by + C * b2, C * .025, 0, 7); ctx.fill(); }
  if (b.id) { ctx.fillStyle = '#43d1ff'; ctx.beginPath(); ctx.arc(cx, cy, C * .18, 0, 7); ctx.fill(); ctx.fillStyle = '#03101c'; ctx.font = `700 ${Math.round(C * .24)}px Rajdhani`; ctx.textAlign = 'center'; ctx.fillText(b.id, cx, cy + C * .085); }
}
// D1636 : la cuve restée au milieu de l'atelier, vue de dessus : rien ne se pose sur ses cases.
function dessineCuve(ctx, C) {
  const q = [...BLOQUEES].map(k => M.xy(k)), xs = q.map(a => a[0]), ys = q.map(a => a[1]);
  const x0 = Math.min(...xs) * C, y0 = Math.min(...ys) * C, w = (Math.max(...xs) + 1) * C - x0, h = (Math.max(...ys) + 1) * C - y0, cx = x0 + w / 2, cy = y0 + h / 2, R = Math.min(w, h) / 2 - 9;
  ctx.save();
  ctx.fillStyle = '#0a1524'; ctx.fillRect(x0 + 2, y0 + 2, w - 4, h - 4); ctx.strokeStyle = 'rgba(255,181,71,.55)'; ctx.lineWidth = 2; ctx.setLineDash([10, 8]); ctx.strokeRect(x0 + 4, y0 + 4, w - 8, h - 8); ctx.setLineDash([]);
  ctx.fillStyle = 'rgba(0,0,0,.45)'; ctx.beginPath(); ctx.arc(cx + 5, cy + 7, R, 0, 7); ctx.fill();
  const g = ctx.createRadialGradient(cx - R * .35, cy - R * .4, R * .1, cx, cy, R); g.addColorStop(0, '#8ea3b8'); g.addColorStop(.55, '#54687e'); g.addColorStop(1, '#263547');
  ctx.fillStyle = g; ctx.beginPath(); ctx.arc(cx, cy, R, 0, 7); ctx.fill(); ctx.strokeStyle = '#0b1420'; ctx.lineWidth = 3; ctx.stroke();
  ctx.strokeStyle = 'rgba(10,20,34,.55)'; ctx.lineWidth = 2; ctx.beginPath(); ctx.arc(cx, cy, R * .82, 0, 7); ctx.stroke();
  ctx.fillStyle = '#1c2a3a'; for (let i = 0; i < 16; i++) { const a = i / 16 * Math.PI * 2; ctx.beginPath(); ctx.arc(cx + Math.cos(a) * R * .91, cy + Math.sin(a) * R * .91, 2.6, 0, 7); ctx.fill(); }
  ctx.fillStyle = '#34475b'; ctx.strokeStyle = '#0f1c2b'; ctx.lineWidth = 2.5; ctx.beginPath(); ctx.arc(cx, cy, R * .34, 0, 7); ctx.fill(); ctx.stroke();
  ctx.strokeStyle = '#8ea3b8'; ctx.lineWidth = 4; ctx.beginPath(); ctx.arc(cx, cy, R * .2, 0, 7); ctx.moveTo(cx - R * .2, cy); ctx.lineTo(cx + R * .2, cy); ctx.moveTo(cx, cy - R * .2); ctx.lineTo(cx, cy + R * .2); ctx.stroke();
  ctx.restore();
}
function dessineA(t) {
  const S = AJ.S, ctx = ax, P = AJ.plan, C = CA, W = P.W, H = P.H, f = lisse(AJ.frac);
  sol(ctx, W, H, C);
  const phase = S.pas + f, travaux = new Set(S.travaux.map(w => w.k));
  for (const k in P.grille) {
    const c = P.grille[k], [x, y] = M.xy(k);
    if (c.k === 'rail') dessineRail(ctx, x * C, y * C, C, c.d % 2);
    else if (c.k === 'tapis') dessineTapis(ctx, x * C, y * C, C, c.d, phase, formeTapis(P.grille, x, y, c.d, P.entrees, false));
  }
  for (const k in P.grille) {
    const c = P.grille[k], [x, y] = M.xy(k);
    if (c.k === 'rail' || c.k === 'tapis') continue;
    const actif = travaux.has(k) && f < 1;
    boitier(ctx, x * C + 6, y * C + 6, C - 12, C - 12, actif, TEINTE[c.k]);
    picto(ctx, c.k, x * C + C / 2, y * C + C / 2, C * .46);
    if (c.k === 'peintre') { ctx.fillStyle = T_HEX[c.r || 'r']; ctx.strokeStyle = '#0a1424'; ctx.lineWidth = 2; ctx.beginPath(); ctx.arc(x * C + C - 16, y * C + 16, 7, 0, 7); ctx.fill(); ctx.stroke(); }
    
  }
  if (BLOQUEES.size) dessineCuve(ctx, C);
  for (const e of P.entrees) marque(ctx, e.x, e.y, C, 'rgba(67,209,255,1)', 'ENTRÉE ' + e.nom);
  marque(ctx, P.sortie.x, P.sortie.y, C, 'rgba(95,224,160,1)', 'SORTIE');
  // pièces posées
  for (const o of Object.values(S.objets)) {
    const px = lerp(o.px ?? o.x, o.x, f), py = lerp(o.py ?? o.y, o.y, f);
    dessineObjetA(ctx, o, px * C + C / 2, py * C + C / 2 + 6, C * .62);
  }
  for (const o of S.sorties) { ctx.globalAlpha = 1 - f; dessineObjetA(ctx, o, P.sortie.x * C + C / 2, P.sortie.y * C + C / 2 + 6 - f * 22, C * .62); ctx.globalAlpha = 1; }
  // bras
  for (const b of S.bras) {
    const bx = lerp(b.px, b.x, f) * C, by = lerp(b.py, b.y, f) * C, ext = lerp(b.pe, b.e, f);
    dessineBrasA(ctx, b, bx, by, C, !!b.tenu, ext, AJ.survolBras === b.id);
    if (b.tenu) {
      const d = 1 + ext; dessineObjetA(ctx, b.tenu, bx + C / 2 + DX[b.d] * d * C, by + C / 2 + DY[b.d] * d * C + 2, C * .62);
    }
  }
  dessineParticules(ctx, AJ, t);
  erreurSur(ctx, S.erreurCase, C, t);
  if (AJ.survol && !AJ.joue && AJ.outil) {
    const { x, y } = AJ.survol;
    if (x >= 0 && y >= 0 && x < W && y < H) {
      ctx.globalAlpha = .5;
      if (AJ.outil === 'bras') dessineBrasA(ctx, { d: AJ.dir, e: 0, id: '' }, x * C, y * C, C, false);
      else if (AJ.outil === 'rail') dessineRail(ctx, x * C, y * C, C, AJ.dir % 2);
      else if (AJ.outil === 'tapis') dessineTapis(ctx, x * C, y * C, C, AJ.dir, 0);
      else if (AJ.outil !== 'gomme') { boitier(ctx, x * C + 6, y * C + 6, C - 12, C - 12, false, TEINTE[AJ.outil]); picto(ctx, AJ.outil, x * C + C / 2, y * C + C / 2, C * .46); }
      ctx.globalAlpha = 1;
      ctx.strokeStyle = AJ.outil === 'gomme' ? '#ff5f5f' : '#43d1ff'; ctx.lineWidth = 2; ctx.strokeRect(x * C + 1, y * C + 1, C - 2, C - 2);
    }
  }
}
function brasEn(x, y) { return AJ.plan.bras.find(b => b.x === x && b.y === y); }
function infoA(e, x, y) {
  const P = AJ.plan, k = x + ',' + y, b = AJ.S.bras.find(q => q.x === x && q.y === y), c = P.grille[k], en = P.entrees.find(q => q.x === x && q.y === y);
  AJ.survolBras = b ? b.id : (AJ.survolCase ? AJ.survolCase.id : null);
  if (b) return info(e, `<b>Bras ${b.id} · 1,5 MW et 1 CPU</b>Pince à ${1 + b.e} case${b.e ? 's' : ''} devant lui${c && c.k === 'rail' ? ', sur un rail' : ''}.${b.tenu ? '<br>Tient : ' + b.tenu.parts.map(p => M.nomPart(p.t)).join(' + ') : ''}`);
  const o = AJ.S.objets[k], porte = o ? '<br>Posé : ' + o.parts.map(p => M.nomPart(p.t) + (p.fixe ? '' : ' (posé, pas fixé)')).join(' + ') + (o.fluide ? ', ' + o.fluide.q + ' de carburant' : '') + (o.couleur ? ', peint en ' + M.A_COUL_NOM[o.couleur] : '') : '';
  if (en) return info(e, `<b>Entrée ${en.nom}</b>Arrivée de ${M.A_PIECES[en.piece].nom.toLowerCase()}, prise à l’Entrepôt.${porte}`);
  if (x === P.sortie.x && y === P.sortie.y) { const pr = M.A_PRODUITS[P.produit]; return info(e, '<b>Sortie</b>Contrôle chaque ' + pr.nom.toLowerCase() + ' : ' + M.decrire(pr) + '.'); }
  if (c) { const ou = M.A_OUTILS[c.k]; return info(e, `<b>${ou.nom}${c.k === 'peintre' ? ' · ' + M.A_COUL_NOM[c.r || 'r'] : ''}</b>${ou.role}${'<br>' + ou.mw + ' MW'}${porte}`); }
  info(e, porte ? '<b>Case libre</b>' + porte : null);
}
function poseA(x, y, outil, dir, noter = true) {
  const P = AJ.plan, k = x + ',' + y;
  if (x < 0 || y < 0 || x >= P.W || y >= P.H) return;
  if (x === P.sortie.x && y === P.sortie.y) return flash('a-bandeau', 'La sortie reste libre.');
  if (BLOQUEES.has(k) && outil !== 'gomme') return flash('a-bandeau', 'La cuve occupe cette case.');
  const b = brasEn(x, y), c = P.grille[k];
  if (outil === 'gomme') {
    if (!b && !c) return;
    if (noter) AJ.noter();
    if (b) { P.bras = P.bras.filter(q => q !== b); delete P.prog[b.id]; } else delete P.grille[k];
  } else if (outil === 'bras') {
    if (b) { if (b.d === dir) return; if (noter) AJ.noter(); b.d = dir; }
    else {
      if (c && c.k !== 'rail') return flash('a-bandeau', 'Un bras se pose sur une case libre ou sur un rail.');
      if (P.entrees.some(q => q.x === x && q.y === y)) return flash('a-bandeau', 'Pas de bras sur une entrée.');
      const id = [...LETTRES].find(l => !P.bras.some(q => q.id === l));
      if (!id) return flash('a-bandeau', 'Huit bras au plus.');
      if (reste(AJ, 'bras') <= 0) return flash('a-bandeau', manque('bras'));
      if (noter) AJ.noter();
      P.bras.push({ id, x, y, d: dir, e: 0, depart: 0 }); P.prog[id] = new Array(P.longueur).fill('');
    }
  } else {
    if (b && outil !== 'rail') return flash('a-bandeau', 'Un bras occupe cette case.');
    const nv = { k: outil, d: outil === 'rail' ? dir % 2 : dir };
    if (c && c.k === 'peintre' && outil === 'peintre') { if (noter) AJ.noter(); const L = M.A_COULEURS; c.r = L[(L.indexOf(c.r || 'r') + 1) % L.length]; c.d = dir; AJ.exemple = null; AJ.change(); return; }
    if (c && c.k === nv.k && c.d === nv.d) return;
    if (!(c && c.k === nv.k) && reste(AJ, outil) <= 0) return flash('a-bandeau', manque(M.A_OUTILS[outil].nom));
    if (noter) AJ.noter();
    P.grille[k] = nv;
  }
  AJ.exemple = null; AJ.change();
}
let aGlisse = null, aDeplace = null;
aCan.addEventListener('contextmenu', e => e.preventDefault());
aCan.addEventListener('pointerdown', e => {
  const { x, y } = caseSous(aCan, CA, e);
  if (e.button === 2) { if (AJ.outil) { AJ.outil = null; construitA(); return; } poseA(x, y, 'gomme'); return; }
  const P = AJ.plan, ie = P.entrees.findIndex(q => q.x === x && q.y === y);
  if (ie >= 0 || (P.sortie.x === x && P.sortie.y === y)) { aDeplace = { i: ie, x, y }; aCan.style.cursor = 'grabbing'; return; }
  if (!AJ.outil) return;
  aGlisse = { x, y }; AJ.noter(); poseA(x, y, AJ.outil, AJ.dir, false);
});
aCan.addEventListener('pointermove', e => {
  const { x, y } = caseSous(aCan, CA, e);
  AJ.survol = { x, y }; infoA(e, x, y);
  if (!aGlisse || !(e.buttons & 1) || (x === aGlisse.x && y === aGlisse.y)) return;
  if (!['tapis', 'rail', 'gomme'].includes(AJ.outil)) return;
  while (aGlisse.x !== x || aGlisse.y !== y) {
    const dx = Math.sign(x - aGlisse.x), dy = dx ? 0 : Math.sign(y - aGlisse.y), d = dx === 1 ? 0 : dy === 1 ? 1 : dx === -1 ? 2 : 3;
    const kp = aGlisse.x + ',' + aGlisse.y, cp = AJ.plan.grille[kp];
    if (AJ.outil !== 'gomme' && cp && cp.k === AJ.outil) cp.d = AJ.outil === 'rail' ? d % 2 : d;
    if (AJ.outil !== 'gomme') AJ.dir = d;
    aGlisse = { x: aGlisse.x + dx, y: aGlisse.y + dy };
    poseA(aGlisse.x, aGlisse.y, AJ.outil, d, false);
  }
});
aCan.addEventListener('pointerup', () => { aGlisse = null; });
// Les entrées et la sortie de l'Assembleuse se glissent sur une case libre (D348).
addEventListener('pointerup', e => {
  if (!aDeplace) return;
  const d = aDeplace, P = AJ.plan; aDeplace = null; aCan.style.cursor = '';
  if (!dansCanvas(aCan, e)) return;
  const { x, y } = caseSous(aCan, CA, e);
  if (x === d.x && y === d.y) return;
  if (BLOQUEES.has(x + ',' + y) || P.grille[x + ',' + y] || brasEn(x, y) || P.entrees.some(q => q.x === x && q.y === y) || (P.sortie.x === x && P.sortie.y === y)) return flash('a-bandeau', 'Case occupée : choisis une case libre.');
  AJ.noter();
  if (d.i >= 0) P.entrees = P.entrees.map((q, j) => j === d.i ? { ...q, x, y } : q); else P.sortie = { x, y };
  AJ.exemple = null; AJ.change();
});
aCan.addEventListener('pointerleave', () => { AJ.survol = null; AJ.survolBras = null; info(null, null); });
addEventListener('pointerup', () => { aGlisse = null; });
$('a-lmoins').onclick = () => { if (AJ.plan.longueur <= 4) return; AJ.noter(); AJ.plan.longueur--; for (const id in AJ.plan.prog) AJ.plan.prog[id].length = AJ.plan.longueur; AJ.exemple = null; AJ.change(); };
$('a-lplus').onclick = () => { if (AJ.plan.longueur >= (JB ? JB.longueur_max : 40)) return; AJ.noter(); AJ.plan.longueur++; for (const id in AJ.plan.prog) AJ.plan.prog[id].push(''); AJ.exemple = null; AJ.change(); };

// ═══════════════════════ Notes, onglets, clavier, boucle ═══════════════════════
function pastilleSur(parent, n, left, top) { const p = el('span', 'pastille sur', n); p.style.left = left + 'px'; p.style.top = top + 'px'; parent.appendChild(p); }

let actif = 'f', vue = 'bat'; // vue : 'bat' = page du bâtiment, 'config' = montage d'une ligne (D342)
function onglet(v, ligne) {
  actif = v; FJ.joue = false; AJ.joue = false;
  $('o-f').setAttribute('aria-selected', v === 'f'); $('o-a').setAttribute('aria-selected', v === 'a');
  $('titre').textContent = v === 'f' ? 'Façonneuse' : 'Assembleuse';
  const J = v === 'f' ? FJ : AJ;
  if (ligne != null && ligne < nbLignes(J.niveau)) {
    if (v === 'f') { rangeF(); sorsF(ligne); } else { rangeA(); sorsA(ligne); }
    vue = 'config';
  } else vue = 'bat';
  $('p-f').hidden = !(vue === 'config' && v === 'f'); $('p-a').hidden = !(vue === 'config' && v === 'a'); $('p-bat').hidden = vue !== 'bat'; $('cadre').classList.toggle('vue-bat', vue === 'bat');
  if (vue === 'config') J.change(); else { rangeF(); rangeA(); construitBat(); }
  construitEntete();
  const h = '#' + (v === 'f' ? 'faconneuse' : 'assembleuse') + (vue === 'config' ? '-ligne-' + (J.n + 1) : '');
  if (location.hash !== h) history.replaceState(null, '', h);
  info(null, null);
}
function lireHash() {
  if (window.JEU) { onglet(JB ? 'a' : 'f', JB ? 0 : window.JEU.ligne); return; }
  // maquette : « &pas=n » avance le test de n cycles (pour les captures)
  const m = location.hash.match(/^#(faconneuse|assembleuse)(?:-ligne-(\d+))?(?:&ex=([a-z_0-9]+))?(?:&pas=(\d+))?(?:&fige=([\d.]+))?(?:&uni)?(?:&loupe=[\d.,]+)?$/);
  if (/&uni/.test(location.hash)) VUE_UNIE = true;
  onglet(m && m[1] === 'assembleuse' ? 'a' : 'f', m && m[2] ? +m[2] - 1 : null);
  if (m && m[3] && X.faconneuse[m[3]]) { FJ.equipe = true; FJ.stock = { ...STOCK_F.equipe }; FJ.niveau = 25; completer(FJ, true); poseExempleF(m[3]); }
  const fige = m && m[5] != null ? +m[5] : null;
  if (m) m[3] = m[4];
  if (m && m[3]) { const J = m[1] === 'assembleuse' ? AJ : FJ; for (let i = 0; i < +m[3]; i++) J.pas(); J.frac = .5; J.fige = fige; }
}
$('o-f').onclick = () => onglet('f'); $('o-a').onclick = () => onglet('a');
addEventListener('hashchange', lireHash);
addEventListener('keydown', e => {
  if (vue !== 'config') return;
  const J = actif === 'f' ? FJ : AJ;
  if ((e.ctrlKey || e.metaKey) && (e.key === 'z' || e.key === 'Z')) { e.preventDefault(); e.shiftKey ? J.retablir() : J.annuler(); return; }
  if ((e.ctrlKey || e.metaKey) && (e.key === 'y' || e.key === 'Y')) { e.preventDefault(); J.retablir(); return; }
  if (e.ctrlKey || e.metaKey || e.altKey) return;
  if ((e.key === 'f' || e.key === 'F') && actif === 'f') { basculeUnie(); return; }
  const liste = actif === 'f' ? FAM_LISTE.map(f => FJ.var[f]) : A_LISTE, n = e.key === '0' ? 10 : parseInt(e.key, 10);
  if (actif === 'f' && (e.key === 'c' || e.key === 'C') && FJ.sel && FJ.plan.grille[FJ.sel] && (M.F_OUTILS[FJ.plan.grille[FJ.sel].k].cote || M.F_OUTILS[FJ.plan.grille[FJ.sel].k].rejet)) { changerCote(FJ.plan.grille[FJ.sel].s === 'g' ? 'd' : 'g'); return; }
  if (n >= 1 && n <= liste.length) { J.outil = J.outil === liste[n - 1] ? null : liste[n - 1]; actif === 'f' ? construitF() : construitA(); return; }
  if (e.key === 'Escape' && actif === 'f' && FJ.sous) { FJ.sous = null; construitF(); return; }
  if (e.key === 'Escape' && actif === 'f' && FJ.sel) { FJ.sel = null; majPop(); return; }
  if ((e.key === 'r' || e.key === 'R') && actif === 'f' && !FJ.outil && FJ.sel) { tournerSel(); return; }
  if (actif === 'f') {
    const fl = { ArrowRight: 0, ArrowDown: 1, ArrowLeft: 2, ArrowUp: 3 }[e.key];
    if (fl != null && dirCourant() != null) { e.preventDefault(); orienter(fl); return; }
    if ((e.key === 'Delete' || e.key === 'Backspace') && FJ.sel && FJ.plan.grille[FJ.sel]) { e.preventDefault(); const [x, y] = M.xy(FJ.sel); FJ.sel = null; poseF(x, y, 'gomme'); return; }
  }
  if (e.key === 'Escape' && J.outil) { J.outil = null; actif === 'f' ? construitF() : construitA(); return; }
  if (e.key === 'Escape' && JB) { fermerBras(); return; }
  if (e.key === 'r' || e.key === 'R') { J.dir = (J.dir + 1) % 4; actif === 'f' ? construitF() : construitA(); return; }
  if (e.key === ' ') { e.preventDefault(); if (J.termine()) J.reset(); J.joue = !J.joue; J.majBoutons(); return; }
  if (actif === 'a') {
    const ordre = { p: 'P', l: 'L', e: 'E', t: 'T', '+': '+', '-': '-', Delete: '', Backspace: '' }[e.key.length === 1 ? e.key.toLowerCase() : e.key];
    if (ordre === undefined) return;
    if (AJ.survolCase) { AJ.noter(); peindre(AJ.survolCase.id, AJ.survolCase.i, ordre); }
    else { AJ.ordre = ordre; construitA(); }
  }
});

// ───────── Lignes du bâtiment ─────────
// D339 et D341 : une ligne à la construction, une de plus tous les 10 niveaux.
const nbLignes = niv => Math.min(11, 1 + Math.floor(niv / 10));
FJ.n = 0; AJ.n = 0; FJ.niveau = 1; AJ.niveau = 25;
function ligneVide(f) { return f ? { grille: {}, cmd: 'plaque', mat: 'fer', entree: { ...X.F.entree }, sortie: { ...X.F.sortie }, exemple: null, sauve: null, etape: 0 } : { plan: { ...X.A, produit: 'circuit', entrees: clone(X.assembleuse.seul.entrees), grille: {}, bras: [], prog: {}, longueur: 20 }, exemple: null, sauve: null }; }
function completer(J, f) { while (J.lignes.length < nbLignes(J.niveau)) J.lignes.push(ligneVide(f)); }
function changeNiveau(d) {
  const f = actif === 'f', J = f ? FJ : AJ;
  J.niveau = Math.max(1, Math.min(100, J.niveau + d)); completer(J, f);
  if (J.n >= nbLignes(J.niveau)) { if (f) { rangeF(); sorsF(nbLignes(J.niveau) - 1); } else { rangeA(); sorsA(nbLignes(J.niveau) - 1); } }
  if (vue === 'bat') construitBat();
  construitEntete(); ecrireMem();
}
$('niv-m').onclick = e => changeNiveau(e.shiftKey ? -10 : -1);
$('niv-p').onclick = e => changeNiveau(e.shiftKey ? 10 : 1);
FJ.lignes = [
  { grille: clone(X.faconneuse.barres_g1.grille), cmd: 'barre', mat: 'fer', entree: { ...X.F.entree, moule: 'lingot' }, sortie: { ...X.faconneuse.barres_g1.sortie }, exemple: 'barres_g1', etape: 2 },
  ligneVide(true), ligneVide(true),
];
AJ.lignes = JB ? [{ plan: planA('seul'), exemple: 'seul' }] : [{ plan: planA('seul'), exemple: 'seul' }, { plan: planA('pompe'), exemple: null }, ligneVide(false)];
function rangeF() { Object.assign(FJ.lignes[FJ.n], { etape: FJ.etape, grille: FJ.plan.grille, cmd: FJ.cmd.id, entree: FJ.plan.entree, sortie: FJ.plan.sortie, mat: FJ.plan.mat, exemple: FJ.exemple, hist: FJ.hist, futur: FJ.futur }); }
function rangeA() { Object.assign(AJ.lignes[AJ.n], { plan: AJ.plan, exemple: AJ.exemple, hist: AJ.hist, futur: AJ.futur }); }
function sorsF(n) { const l = FJ.lignes[n]; FJ.n = n; FJ.sel = null; FJ.etape = l.etape ?? 2; FJ.plan.grille = l.grille; FJ.plan.entree = l.entree || { ...X.F.entree }; FJ.plan.sortie = l.sortie || { ...X.F.sortie }; FJ.plan.mat = l.mat || 'fer'; FJ.cmd = M.F_COMMANDES.find(c => c.id === l.cmd) || M.F_COMMANDES[0]; FJ.exemple = l.exemple; FJ.hist = l.hist || []; FJ.futur = l.futur || []; }
function sorsA(n) { const l = AJ.lignes[n]; AJ.n = n; AJ.plan = l.plan; AJ.exemple = l.exemple; AJ.hist = l.hist || []; AJ.futur = l.futur || []; }
function simuleF(l) { const S = M.fDepart({ ...X.F, grille: l.grille, entree: l.entree || X.F.entree, sortie: l.sortie || X.F.sortie, mat: l.mat || 'fer' }, M.F_COMMANDES.find(c => c.id === l.cmd)); for (let i = 0; i < 4000 && !S.fini && !S.bloque; i++) M.fPas(S); return { S, m: M.fMesures(S) }; }
function simuleA(plan) { const S = M.aDepart(clone(plan)); for (let i = 0; i < 6000 && !S.fini && !S.erreur; i++) M.aPas(S); return { S, m: M.aMesures(S) }; }
for (const J of [FJ, AJ]) { const ch = J.change; J.change = () => { ch(); construitEntete(); }; }

// ───────── Stock de machines achetées à la Métropole (D340), partagé entre les lignes ─────────
// v18 : conditions réelles. Au début, un Worker n'a qu'une ligne (bâtiment niveau 1, D339) : deux Coupeuses Gen. 1 (qui perdent
// une moitié), une Tourneuse, une Empileuse, un Aiguilleur et 16 tapis ; la poubelle est illimitée. La Coupeuse Gen. 2, qui garde
// les deux moitiés, et l'Aiguilleur qui trie viennent plus tard (D383, D378, D388).
const STOCK_F = { debutant: { tapis: 16, aiguilleur: 1, coupeuse: 2, formeuse: 1, tourneuse: 1, empileuse: 1, poubelle: Infinity }, equipe: { tapis: 60, tapis2: 24, pont: 4, aiguilleur: 2, aiguilleur2: 2, coupeuse: 3, coupeuse2: 4, formeuse: 2, formeuse2: 4, presse: 2, tourneuse: 2, tourneuse2: 3, empileuse: 3, empileuse2: 2, peintre: 2, peintre2: 1, pompe: 4, tuyau: 24, melangeur: 2, poubelle: Infinity } };
// v17 : les moules de la Fonderie que le Worker possède (D385) ; au début, le lingot seulement.
const MOULES_W = { debutant: ['lingot'], equipe: ['lingot', 'disque', 'carre', 'etoile', 'moulin'] };
// Produits proposés à la sortie : ceux dont le Worker a le moule (et un Peintre s'il faut teindre) ; le reste est une surprise.
// Le produit qu'une matrice de Formeuse donne (le fil est une barre de cuivre, le disque jaune un disque peint).
const MAT_DE = { plaque: 'plaque', plaque_r: 'plaque', disque: 'disque', disque_j: 'disque', barre: 'barre', fil: 'barre', vis: 'vis', cable_b: 'barre', cable_r: 'barre', ecrou: 'disque', croisillon: 'croisillon', engrenage: 'engrenage', helice: 'helice' };
const parFormeuse = c => ['formeuse', 'formeuse2'].some(k => FJ.stock[k] > 0 && M.F_OUTILS[k].reglages[MAT_DE[c.id]]);
const cmdsW = () => M.F_COMMANDES.filter(c => JS ? c.id === window.JEU.piece.id : (moulesDe().includes(c.moule) || parFormeuse(c)) && (!c.bains || FJ.stock.peintre > 0 || FJ.stock.peintre2 > 0));
const moulesDe = () => MOULES_W[FJ.equipe ? 'equipe' : 'debutant'];
FJ.equipe = false; FJ.stock = { ...STOCK_F.debutant };
AJ.stock = { bras: 3, rail: 36, tapis: 60, perceuse: 2, soudeuse: 3, visseuse: 3, trefile: 1, remplisseuse: 2, peintre: 2 };
const grilleDe = i => i === FJ.n ? FJ.plan.grille : FJ.lignes[i].grille;
const planDe = i => i === AJ.n ? AJ.plan : AJ.lignes[i].plan;
function places(J, k) {
  let n = 0;
  const nb = Math.min(J.lignes.length, nbLignes(J.niveau));
  for (let i = 0; i < nb; i++) {
    if (J === FJ) { const g = grilleDe(i); for (const q in g) if (g[q].k === k && !g[q].de) n++; }
    else { const p = planDe(i); if (k === 'bras') n += p.bras.length; else for (const q in p.grille) if (p.grille[q].k === k) n++; }
  }
  return n;
}
const reste = (J, k) => (J.stock[k] || 0) - places(J, k);
const stockTxt = (J, k) => places(J, k) + ' / ' + (isFinite(J.stock[k] ?? 0) ? J.stock[k] || 0 : '∞');
// Une machine posée sur une ligne n'est plus libre pour les autres (D349).
function placesLigne(J, k, i) { let n = 0; if (J === FJ) { const g = grilleDe(i); for (const q in g) if (g[q].k === k && !g[q].de) n++; } else { const p = planDe(i); if (k === 'bras') n += p.bras.length; else for (const q in p.grille) if (p.grille[q].k === k) n++; } return n; }
const libresTxt = (J, k) => { if (JS && !isFinite(J.stock[k] ?? 0)) return 'prêtée'; if (!isFinite(J.stock[k] ?? 0)) return 'illimitée'; if (!J.stock[k]) return 'pas à toi'; const r = Math.max(0, reste(J, k)); return r + ' libre' + (r > 1 ? 's' : ''); };
const detailStock = (J, k) => { if (JS) return 'Prêtée pour cette commande.'; if (!isFinite(J.stock[k] ?? 0)) return 'Illimitée.'; if (!J.stock[k]) return 'Ce Worker n’en a pas.'; const ici = placesLigne(J, k, J.n), ail = places(J, k) - ici; return ici + ' sur cette ligne, ' + ail + ' sur tes autres lignes, ' + (J.stock[k] || 0) + ' en stock (achetés à la Métropole).'; };
const depasse = J => Object.keys(J.stock).find(k => reste(J, k) < 0);
function refusStock(J, id) {
  const k = depasse(J); if (!k) return false;
  const nom = (J === FJ ? M.F_OUTILS[k] : M.A_OUTILS[k]).nom.toLowerCase().replace(/^(\S+?)(s?)(?=\s|$)/, (m, w, fin) => w + 's');
  flash(id, 'Pas assez de ' + nom + ' libres : ' + (J.stock[k] || 0) + ' en stock, dont ' + (places(J, k) - placesLigne(J, k, J.n)) + ' déjà sur tes autres lignes. Une machine ne sert qu’à une ligne à la fois (D349).');
  return true;
}
const manque = nom => EP ? EP.manque(nom) : JS ? 'Pas plus de ' + nom.toLowerCase() + ' pour cette commande.' : 'Plus de ' + nom.toLowerCase() + ' en stock : achète-en à la Métropole (D340).';

// ───────── Sauvegarde d'un prototype validé (D342) ─────────
// D1124 : la ligne de la maquette ↔ le montage du moteur : la grille garde l'ordre de pose (il règle qui passe d'abord).
function versJeu(cfg) {
  const en = cfg.entree || X.F.entree, so = cfg.sortie || X.F.sortie;
  return { plan: { largeur: X.F.W, hauteur: X.F.H, entree: { x: en.x, y: en.y, d: en.d }, sortie: { x: so.x, y: so.y },
    grille: Object.entries(cfg.grille).map(([q, c]) => { const [x, y] = q.split(',').map(Number); return { x, y, ...c }; }) },
    piece: cfg.cmd, moule: en.moule || 'lingot', metal: cfg.mat || 'fer' };
}
function depuisJeu(m) {
  const grille = {};
  for (const c of m.plan.grille) { const { x, y, ...reste } = c; grille[x + ',' + y] = reste; }
  return { grille, cmd: m.piece, mat: m.metal, entree: { ...X.F.entree, ...m.plan.entree, moule: m.moule }, sortie: { ...m.plan.sortie }, exemple: null, sauve: null, etape: 2 };
}
function sauverBras() {
  window.JEU.sauvegarder(versBras(AJ.plan)).then(r => { if (r.ok) { brouillon(null); window.JEU.fermer(); } else toast(r.texte, true); });
}
// Un programme commencé reste dans le navigateur jusqu'à la prochaine fois.
const CLE_BRAS = JB && (JS ? 'fondation.speciale.' + JS.id : 'fondation.bras.' + JB.recette);
function brouillon(p) {
  try { if (p) localStorage.setItem(CLE_BRAS, JSON.stringify({ modele: JB.modele, p })); else localStorage.removeItem(CLE_BRAS); } catch (e) { /* sans mémoire, tant pis */ }
}
function lireBrouillon() {
  try { const b = JSON.parse(localStorage.getItem(CLE_BRAS)); return b && JSON.stringify(b.modele) === JSON.stringify(JB.modele) ? b.p : null; } catch (e) { return null; }
}
// Fermer : un programme complet et plus rapide se sauvegarde tout seul, comme le plan de montage du Constructeur (D1628).
function fermerBras() {
  if (JS) { brouillon(versBras(AJ.plan)); return window.JEU.fermer(); }
  if (memeB(JB.sauve || JB.usine)) { brouillon(null); return window.JEU.fermer(); }
  if (valide(false) && AJ.prev.m.rythme < (JB.sauve ? JB.rythme_sauve : JB.rythme_usine)) return sauverBras();
  brouillon(versBras(AJ.plan)); window.JEU.fermer();
}
// D1636 : un prototype se rend s'il gagne une étoile de plus que le précédent ; il reste dans le navigateur pour faire mieux.
const rendableS = f => valide(f) && (!f || perteS()) && etoilesS(mesureS(f)) > JS.etoiles;
const garderS = f => { if (!f) return brouillon(versBras(AJ.plan)); try { localStorage.setItem('fondation.speciale.' + JS.id, JSON.stringify(versJeu(clone(cfgActuelle(true))))); } catch (e) { /* sans mémoire, tant pis */ } };
const repriseS = () => { try { const m = JSON.parse(localStorage.getItem('fondation.speciale.' + JS.id)); return m && m.piece === window.JEU.piece.id && m.plan ? m : null; } catch (e) { return null; } };
function rendreS(f) {
  if (!rendableS(f)) return;
  garderS(f);
  window.JEU.sauvegarder(f ? versJeu(clone(cfgActuelle(true))) : versBras(AJ.plan)).then(r => { if (r.ok) window.JEU.fermer(); else toast(r.texte, true); });
}
/** Le montage tout prêt, sans ce que la cuve recouvre : à réparer. */
function departS() {
  const p = depuisBras(JB.nb > 1 ? JB.deux_bras : JB.usine), libre = (x, y) => !BLOQUEES.has(x + ',' + y);
  for (const k of BLOQUEES) delete p.grille[k];
  p.bras = p.bras.filter(b => libre(b.x, b.y)); for (const id in p.prog) if (!p.bras.some(b => b.id === id)) delete p.prog[id];
  const pris = new Set([...p.entrees, p.sortie, ...p.bras].map(q => q.x + ',' + q.y));
  const place = q => { if (libre(q.x, q.y)) return q; for (let y = 0; y < p.H; y++) { const k = '0,' + y; if (!pris.has(k) && !p.grille[k]) { pris.add(k); return { ...q, x: 0, y }; } } return q; };
  p.entrees = p.entrees.map(place); p.sortie = place(p.sortie);
  return p;
}
function sauverJeu() {
  const cfg = clone(cfgActuelle(true)), P = FJ.prev, n = FJ.n;
  window.JEU.sauvegarder(versJeu(cfg)).then(r => {
    if (!r.ok) { toast(r.texte, true); return; }
    if (window.JEU.piece) { window.JEU.fermer(); return; }
    FJ.lignes[n].sauve = { cfg, m: P.m, prod: { ...P.S.prod }, chute: P.S.chute, lingots: P.S.lingots };
    majF(); construitEntete();
    if (EP) return EP.presente(r);
    toast('Configuration de la ligne ' + (n + 1) + ' sauvegardée : elle peut produire depuis la page du bâtiment.');
  });
}
const cfgA = p => ({ produit: p.produit, entrees: p.entrees, sortie: p.sortie, grille: p.grille, bras: p.bras, prog: p.prog, longueur: p.longueur });
const cfgF = l => ({ grille: l.grille, cmd: l.cmd, entree: l.entree, sortie: l.sortie, mat: l.mat });
const cfgActuelle = f => f ? { grille: FJ.plan.grille, cmd: FJ.cmd.id, entree: FJ.plan.entree, sortie: FJ.plan.sortie, mat: FJ.plan.mat } : cfgA(AJ.plan);
const cfgLigne = (f, i) => f ? (i === FJ.n ? cfgActuelle(true) : cfgF(FJ.lignes[i])) : cfgA(planDe(i));
function sauveF(cfg) { const r = simuleF(cfg); return r.S.conforme ? { cfg: clone(cfgF(cfg)), m: r.m, prod: { ...r.S.prod }, chute: r.S.chute, lingots: r.S.lingots } : null; }
function sauveA(plan) { const r = simuleA(plan); return r.S.fini && !r.S.erreur ? { cfg: clone(cfgA(plan)), m: r.m } : null; }
FJ.lignes[0].sauve = sauveF(FJ.lignes[0]);
for (const l of AJ.lignes.slice(0, 2)) l.sauve = sauveA(l.plan);
const valide = f => f ? FJ.etape >= 2 && FJ.prev.S.conforme : (AJ.prev.S.fini && !AJ.prev.S.erreur);
const memeB = p => !!p && JSON.stringify(versBras(depuisBras(p))) === JSON.stringify(versBras(AJ.plan));
const estSauve = (f, i) => { if (JS) return false; if (JB) return memeB(JB.sauve || JB.usine); const l = (f ? FJ : AJ).lignes[i]; return !!l.sauve && JSON.stringify(l.sauve.cfg) === JSON.stringify(cfgLigne(f, i)); };
function sauvegarder() {
  const f = actif === 'f', J = f ? FJ : AJ, P = J.prev;
  if (!valide(f)) return;
  if (JS) return rendreS(f);
  if (window.JEU) return JB ? sauverBras() : sauverJeu();
  J.lignes[J.n].sauve = f ? { cfg: clone(cfgActuelle(true)), m: P.m, prod: { ...P.S.prod }, chute: P.S.chute, lingots: P.S.lingots } : { cfg: clone(cfgActuelle(false)), m: P.m };
  ecrireMem();
  f ? majF() : majA();
  toast('Configuration de la ligne ' + (J.n + 1) + ' sauvegardée : elle peut produire depuis la page du bâtiment.');
}
// En-tête du montage : retour au bâtiment, ligne, état du prototype, Sauvegarder.
function construitEntete() {
  if (!FJ.lignes || !AJ.lignes || !FJ.prev || !AJ.prev) return;
  const f = actif === 'f', J = f ? FJ : AJ, barre = $('config-barre');
  $('niveau-bloc').hidden = true;
  $('niv-v').textContent = J.niveau;
  let h = '';
  if (vue === 'config') {
    const ok = valide(f), deja = estSauve(f, J.n), nom = f ? (FJ.etape ? FJ.cmd.nom : 'Ligne à configurer') : M.A_PRODUITS[AJ.plan.produit].nom;
    const ns = JS && ok && (!f || perteS()) ? etoilesS(mesureS(f)) : 0;
    const mots = EP && EP.entete;
    const puce = EP ? (deja ? ['ok', mots.puces.deja] : ok ? ['att', mots.puces.ok] : ['err', mots.puces.non]) : JS ? (!ok ? ['err', 'Prototype non validé'] : ns > JS.etoiles ? ['ok', 'Prototype prêt à rendre ' + '★'.repeat(ns)] : ns ? ['att', 'Déjà payé : fais mieux que ' + '★'.repeat(JS.etoiles)] : ['att', 'Prototype hors du cahier des charges']) : JB && deja && !JB.sauve ? ['att', 'Montage d’usine'] : deja ? ['ok', 'Sauvegardée'] : ok ? ['att', 'Prototype validé, pas encore sauvegardé'] : ['err', 'Prototype non validé'];
    h = `<button class="btn2 retour" id="retour" ${EP ? '' : 'title="Revenir à l’onglet de cette ligne, sur la page du bâtiment"'}>‹ ${EP ? mots.retour : f ? 'Façonneuse' : 'Assembleuse'}</button><span class="cfg-titre"><span class="k">${EP ? mots.titre : JS ? 'Commande spéciale · ' + JS.client : JB ? 'Programme des bras' : window.JEU && window.JEU.piece ? 'Carnet de plans' : 'Ligne ' + (J.n + 1) + ' · configuration'}</span><b>${nom}</b></span><span class="puce ${puce[0]}">${puce[1]}</span><button class="btn2 primaire" id="sauver" ${(JS ? ns > JS.etoiles : ok && !deja) ? '' : 'disabled'} ${EP ? '' : `title="${JS ? 'Rendre ce prototype à ' + JS.client : ok ? 'Garder ce montage pour la production' : 'Le prototype doit être validé avant d’être sauvegardé'}"`}>${EP ? mots.presenter : JS ? 'Rendre le prototype' : 'Sauvegarder'}</button>`;
    if (JB) $('a-etiq').textContent = 'Zone de travail';
    else $(f ? 'f-etiq' : 'a-etiq').textContent = EP || JS ? 'Zone de travail' : (window.JEU && window.JEU.piece ? 'Carnet de plans' : 'Ligne ' + (J.n + 1)) + ' · zone de travail';
  }
  if (barre.dataset.h === h) return;
  barre.dataset.h = h; barre.innerHTML = h;
  if (h) { $('retour').onclick = () => { if (JB) return fermerBras(); if (JS) garderS(true); if (window.JEU) return window.JEU.fermer(); OB[actif] = 'l' + J.n; onglet(actif); }; $('sauver').onclick = sauvegarder; }
}

// ───────── Page du bâtiment (D342) : lignes, Configurer, Produire ─────────
const ENTREPOT = { ...Object.fromEntries(M.F_COMMANDES.map(c => [c.id, 0])), lingot: 240, lingot_cu: 120, plaque: 12, fil: 20, barre: 10, vis: 30, disque: 0, tuyau: 0, poutre: 0, ipn: 0, debris: 0, debris_cu: 0, cable_b: 24, cable_r: 16, helice: 8, engrenage: 10, fixation: 16, circuit: 6, pompe: 0, coupeuse: 0 };
const NOMS_E = { ...Object.fromEntries(M.F_COMMANDES.map(c => [c.id, [c.un.replace(/^une? /, ''), c.nom.toLowerCase()]])), lingot_cu: ['lingot de cuivre', 'lingots de cuivre'], debris_cu: ['lingot de débris de cuivre', 'lingots de débris de cuivre'], tuyau: ['tuyau', 'tuyaux'], poutre: ['poutre', 'poutres'], ipn: ['IPN', 'IPN'], lingot: ['lingot de fer', 'lingots de fer'], plaque: ['plaque', 'plaques'], fil: ['fil de cuivre', 'fils de cuivre'], barre: ['barre', 'barres'], vis: ['vis', 'vis'], debris: ['lingot de débris de fer', 'lingots de débris de fer'], fixation: ['fixation', 'fixations'], circuit: ['circuit électronique', 'circuits électroniques'], pompe: ['pompe Gen I', 'pompes Gen I'], coupeuse: ['coupeuse', 'coupeuses'] };
const nomE = (k, n) => NOMS_E[k][n > 1 ? 1 : 0];
// D356 : le temps de production vient de la pièce attendue, de la surface utilisée et du niveau du bâtiment ;
// le coût vient des machines (MW, CPU). Valeurs provisoires (Q-ING26) : secondes réelles par pièce au niveau 1,
// +1 % par case utilisée, -0,5 % par niveau.
const BASE_S = { cable_b: 9, cable_r: 9, rouleau_b: 18, rouleau_r: 18, ecrou: 8, croisillon: 10, demi: 8, engrenage: 10, helice: 10, plaque_r: 8, disque_j: 12, equerre: 6, coin: 4, epaisse: 14, rondelle: 8, anodisee: 12, jaune: 12, bicolore: 16, emaillee: 10, socle: 10, vis: 4, fil: 8, barre: 10, plaque: 12, disque: 16, tuyau: 16, poutre: 24, ipn: 60, circuit: 20, pompe: 40, coupeuse: 45 };
// D396 : stocks d'essai des pièces de l'Assembleuse ; noms et temps de chaque produit tirés de la liste.
NOMS_E.carburant = ['unité de carburant', 'unités de carburant'];
Object.assign(ENTREPOT, { pompe: 4, chaudiere: 2, turbine: 2, carburant: 200, plaque: 60, poutre: 16, barre: 20, fil: 20, demi: 12, disque: 12, rouleau_b: 8, rouleau_r: 12, ecrou: 16, croisillon: 10, plaque_r: 8, disque_j: 6, helice: 16, engrenage: 16, cable_b: 24, cable_r: 16, fixation: 16, circuit: 8, faisceau: 4, missile_1: 2, contre_mesure_1: 2 });
for (const [id, p] of Object.entries(M.A_PRODUITS)) { if (!(id in ENTREPOT)) ENTREPOT[id] = 0; if (!NOMS_E[id]) NOMS_E[id] = [p.nom.charAt(0).toLowerCase() + p.nom.slice(1), p.pl]; if (!BASE_S[id]) BASE_S[id] = 8 + 2 * p.fixes.length; }
const fSurface = surface => 1 + surface / 100, fNiveau = niveau => 1 - (niveau - 1) / 200;
const tempsPiece = (t, surface, niveau) => (BASE_S[t] || 10) * fSurface(surface) * fNiveau(niveau);
const tLingot = sv => Object.entries(sv.m.parLingot).reduce((a, [t, q]) => a + q * tempsPiece(t, sv.m.surface, FJ.niveau), 0);
const tPieceA = sv => tempsPiece(sv.cfg.produit, sv.m.surface, AJ.niveau);
const formuleT = (f, sv) => { const J = f ? FJ : AJ, t = f ? Object.keys(sv.m.parLingot).find(k => sv.m.parLingot[k] > 0) : sv.cfg.produit; return t ? 'base ' + fmt(BASE_S[t] || 10) + ' s par ' + (SINGULIER[t] || nomE(t, 1)) + ' × surface ' + fmt(fSurface(sv.m.surface), 2) + ' (' + sv.m.surface + ' cases) × niveau ' + fmt(fNiveau(J.niveau), 3) + ' (niveau ' + J.niveau + ')' : ''; };
const PRODS = []; // productions en cours { f, i, debut, ms, c }
const qtes = {};
const dureeTxt = s => s >= 3600 ? Math.floor(s / 3600) + ' h ' + Math.round(s % 3600 / 60) + ' min' : s >= 60 ? Math.floor(s / 60) + ' min ' + (s % 60) + ' s' : s + ' s';
const resumeSortie = o => Object.entries(o).filter(([, v]) => v > 0).map(([k, v]) => (/^debris/.test(k) ? fmt(v, 1) : fmt(v)) + ' ' + nomE(k, v)).join(' + ') || 'rien';
function besoinsA(cfg) {
  const pr = M.A_PRODUITS[cfg.produit], b = {}, src = cfg.entrees.map(e => e.piece);
  for (const t of [pr.base].concat(pr.fixes.map(x => x[0]))) {
    let brut = t === 'plaque_percee' ? 'plaque' : t;
    if (brut === 'fil' && !src.includes('fil') && src.includes('barre')) brut = 'barre';
    b[brut] = (b[brut] || 0) + 1;
  }
  if (pr.fluide) b[pr.fluide[0]] = pr.fluide[1];
  return b;
}
// Garde-fou (D343) : la sortie se calcule depuis la matière entrée et ne peut jamais la dépasser.
const cleE = (t, mat) => (t === 'lingot' || t === 'debris') && mat === 'cuivre' ? t + '_cu' : t;
function calculF(sv, n) {
  const sortie = {}, mat = sv.cfg.mat || 'fer'; let huit = 0;
  let duree = 0;
  for (const t of Object.keys(M.CUBES)) { const q = Math.floor((sv.prod[t] || 0) * n / sv.lingots); if (q > 0) { sortie[t] = q; huit += q * M.CUBES[t]; duree += q * tempsPiece(t, sv.m.surface, FJ.niveau); } }
  const L = sv.m.cubesParLingot || M.CUBES_LINGOT;
  if (huit > L * n || n > ENTREPOT[cleE('lingot', mat)]) return { erreur: true };
  sortie[cleE('debris', mat)] = (L * n - huit) / L;
  return { entree: { [cleE('lingot', mat)]: n }, sortie, duree: Math.ceil(duree), controle: `${L * n} cubes entrés = ${huit} en pièces + ${L * n - huit} en débris` };
}
function calculA(sv, n) {
  const b = besoinsA(sv.cfg), entree = {};
  for (const t in b) { entree[t] = b[t] * n; if (entree[t] > ENTREPOT[t]) return { erreur: true }; }
  return { entree, sortie: { [sv.cfg.produit]: n }, duree: Math.ceil(tPieceA(sv) * n), controle: 'chaque pièce prend ' + resumeSortie(b) };
}
function maxProd(f, sv) { if (f) return ENTREPOT[cleE('lingot', sv.cfg.mat)]; const b = besoinsA(sv.cfg); return Math.max(0, Math.min(...Object.entries(b).map(([t, q]) => Math.floor(ENTREPOT[t] / q)))); }
function lancer(f, i) {
  const J = f ? FJ : AJ, sv = J.lignes[i].sauve, cle = (f ? 'f' : 'a') + i, n = qtes[cle] || 0;
  if (!sv || n <= 0 || PRODS.some(p => p.f === f && p.i === i)) return;
  const c = f ? calculF(sv, n) : calculA(sv, n);
  if (c.erreur || n > maxProd(f, sv)) return toast('Garde-fou : production refusée, il n’y a pas assez de matière au stockage.', true);
  for (const t in c.entree) ENTREPOT[t] -= c.entree[t];
  PRODS.push({ f, i, debut: Date.now(), ms: Math.min(9000, Math.max(2500, c.duree * 1000 / 30)), c });
  ecrireMem(); construitBat();
}
function suivreProductions() {
  const t = Date.now(); let fini = false;
  for (let j = PRODS.length - 1; j >= 0; j--) {
    const p = PRODS[j];
    if (t - p.debut < p.ms) continue;
    for (const k in p.c.sortie) ENTREPOT[k] = (ENTREPOT[k] || 0) + p.c.sortie[k];
    PRODS.splice(j, 1); fini = true;
    toast((p.f ? 'Façonneuse' : 'Assembleuse') + ', ligne ' + (p.i + 1) + ' : le stockage reçoit ' + resumeSortie(p.c.sortie) + '.');
  }
  if (fini) { ecrireMem(); if (vue === 'bat') construitBat(); }
  if (vue !== 'bat') return;
  document.querySelectorAll('[data-prog]').forEach(e => {
    const p = PRODS.find(q => (q.f ? 'f' : 'a') + q.i === e.dataset.prog); if (!p) return;
    const r = Math.min(1, (t - p.debut) / p.ms); e.style.width = (r * 100).toFixed(1) + '%';
    const s = e.closest('[data-carte]').querySelector('[data-reste]'); if (s) s.textContent = 'encore ' + dureeTxt(Math.ceil(p.c.duree * (1 - r)));
  });
}
function toast(txt, err) { const t = $('toast'); t.textContent = txt; t.className = 'toast' + (err ? ' err' : ''); t.hidden = false; clearTimeout(toast.t); toast.t = setTimeout(() => { t.hidden = true; }, 3400); }
function vignetteMachine(c, w, h, k) {
  if (k === 'tuyau') return picto(c, k, w / 2, h / 2, 22);
  if (surT(k)) { dessineTapis(c, w / 2 - 14, h / 2 - 14, 28, 0, 0); if (k === 'trieur') vignetteTrieur(c, w / 2, h / 2, 28); return; }
  if (k === 'rail') return dessineRail(c, w / 2 - 14, h / 2 - 14, 28, 0);
  if (k === 'bras') return dessineBrasA(c, { d: 0, e: 0, id: '' }, 1, h / 2 - 10, 20, false);
  if (larg2(k)) { boitier(c, 3, h / 2 - 12, 34, 26, false, TEINTE[k]); picto(c, k, w / 2, h / 2, 20); return; }
  boitier(c, w / 2 - 13, h / 2 - 14, 26, 28, false, TEINTE[k]); picto(c, k, w / 2, h / 2, 22);
}
function dessineStock(c, w, h, k) {
  if (k === 'lingot_cu') return dessineForme(c, M.MOULES.lingot.f, w / 2, h / 2 + 4, 8, 'iso', true, 'cuivre', 'lingot');
  if (k.endsWith('_cu') || k === 'fil') { c.save(); c.filter = CUIVRE; dessineStock(c, w, h, k === 'fil' ? 'fil_' : k.slice(0, -3)); c.restore(); return; }
  if (k === 'fil_') k = 'fil';
  if (k === 'lingot') return dessineForme(c, M.MOULES.lingot.f, w / 2, h / 2 + 4, 8);
  if (k === 'debris') { c.fillStyle = '#7d8c9b'; for (const [x, y, s, a] of [[12, 19, 6, .4], [20, 13, 5, 1.1], [27, 20, 6, 2], [18, 23, 4, .8]]) { c.save(); c.translate(x, y); c.rotate(a); c.fillRect(-s / 2, -s / 2, s, s); c.restore(); } return; }
  const pr = M.A_PRODUITS[k];
  if (pr) return dessineObjetA(c, { parts: [[pr.base, null]].concat(pr.fixes).map(([t, l]) => ({ t, fixe: true, lien: l })) }, w / 2, h / 2 + 4, 26);
  dessinePiece(c, k, w / 2, h / 2, 26);
}
// Aperçu du montage sur la carte d'une ligne.
function apercu(ctx, w, h, f, cfg, CC) {
  if (f) {
    const C = CC || 22, W = X.F.W, H = X.F.H;
    sol(ctx, W, H, C);
    const en = cfg.entree || X.F.entree, so = cfg.sortie || X.F.sortie;
    marque(ctx, so.x, so.y, C, 'rgba(95,224,160,1)', ''); marque(ctx, en.x, en.y, C, 'rgba(67,209,255,1)', ''); flecheSortie(ctx, en.x * C + C / 2, en.y * C + C / 2, en.d, C / 2 - 4, '#43d1ff');
    for (const k in cfg.grille) {
      const c = cfg.grille[k]; if (c.de) continue;
      const [x, y] = M.xy(k);
      if (c.k === 'tapis') { dessineTapis(ctx, x * C, y * C, C, c.d, 0, formeTapis(cfg.grille, x, y, c.d, [en], true)); continue; }
      if (c.k === 'tuyau') { picto(ctx, 'tuyau', x * C + C / 2, y * C + C / 2, C * .7); continue; }
      if (larg2(c.k)) { const s = M.fSec(x, y, c.d), x0 = Math.min(x, s.x) * C, y0 = Math.min(y, s.y) * C, ww = (Math.abs(s.x - x) + 1) * C, hh = (Math.abs(s.y - y) + 1) * C; boitier(ctx, x0 + 2, y0 + 2, ww - 4, hh - 4, false, TEINTE[c.k]); picto(ctx, c.k, x0 + ww / 2, y0 + hh / 2, C * .55); }
      else { boitier(ctx, x * C + 2, y * C + 2, C - 4, C - 4, false, TEINTE[c.k]); picto(ctx, c.k, x * C + C / 2, y * C + C / 2, C * .6); }
    }
  } else {
    const C = CC || 25, P = { ...X.A, ...cfg };
    sol(ctx, P.W, P.H, C);
    for (const k in P.grille) { const c = P.grille[k], [x, y] = M.xy(k); if (c.k === 'rail') dessineRail(ctx, x * C, y * C, C, c.d % 2); else if (c.k === 'tapis') dessineTapis(ctx, x * C, y * C, C, c.d, 0, formeTapis(P.grille, x, y, c.d, P.entrees, false)); }
    for (const k in P.grille) { const c = P.grille[k], [x, y] = M.xy(k); if (c.k === 'rail' || c.k === 'tapis') continue; boitier(ctx, x * C + 2, y * C + 2, C - 4, C - 4, false, TEINTE[c.k]); picto(ctx, c.k, x * C + C / 2, y * C + C / 2, C * .6); }
    for (const e of P.entrees) marque(ctx, e.x, e.y, C, 'rgba(67,209,255,1)', '');
    marque(ctx, P.sortie.x, P.sortie.y, C, 'rgba(95,224,160,1)', '');
    for (const b of P.bras) dessineBrasA(ctx, { ...b, id: '' }, b.x * C, b.y * C, C, false, b.e);
  }
}
const ch = (n, v, d) => `<div><span class="k">${n}</span><b>${v}</b>${d ? `<small class="ch-f">${d}</small>` : ''}</div>`;
// Page du bâtiment présentée comme dans le jeu (v6) : onglets Fonctionnement, Ligne n, Stockage, Niveau.
const OB = { f: 'fonct', a: 'fonct' };
const ICONES_B = { f: 'M4 3h16v4H4z M10 7v6 M14 7v6 M6 13h12v3H6z M3 21h18', a: 'M3 21h18 M6 21v-5h12v5 M12 16v-6 M12 10 8 6 M8 6 5 8 M12 10h5v3' };
const ROLES_B = { f: 'Transforme les lingots en pièces.', a: 'Assemble les pièces en composants, à l’aide de bras programmés.' };
const STOCK_B = { f: 'Garde les lingots à façonner et ce qui en sort.', a: 'Garde les pièces à assembler et ce qui en sort.' };
const parHeure = (f, sv) => f ? sv.m.piecesParLingot * 3600 / tLingot(sv) : 3600 / tPieceA(sv);
function etatLigne(f, i) {
  const J = f ? FJ : AJ, sv = J.lignes[i].sauve, prod = PRODS.find(p => p.f === f && p.i === i), cfg = cfgLigne(f, i);
  const vide = f ? !Object.keys(cfg.grille).length : !cfg.bras.length;
  if (prod) return { ton: 'vert', titre: 'En production', texte: resumeSortie(prod.c.sortie) + ' à la fin.', badge: ['vert', 'En production'] };
  if (sv) return { ton: '', titre: 'À l’arrêt', texte: 'Prête à produire avec la dernière sauvegarde.', badge: ['', 'Prête'] };
  if (vide) return { ton: 'orange', titre: 'À configurer', texte: 'Rien n’est monté : la ligne ne peut pas produire (D337).', badge: ['orange', 'À configurer'], pb: true };
  const ok = f ? simuleF(cfg).S.conforme : (r => r.S.fini && !r.S.erreur)(simuleA(planDe(i)));
  return ok ? { ton: 'orange', titre: 'Prototype validé, pas sauvegardé', texte: 'Ouvre Configurer et sauvegarde-le pour pouvoir produire.', badge: ['orange', 'À sauvegarder'], pb: true }
    : { ton: 'orange', titre: 'Prototype non validé', texte: 'Le montage ne sort pas encore uniquement le produit voulu.', badge: ['orange', 'Non validée'], pb: true };
}
const etatHtml = s => `<div class="pb-etat ${s.ton}" role="status"><i></i><b>${s.titre}</b>${s.texte ? `<span>${s.texte}</span>` : ''}</div>`;
const nomProduit = (f, i) => { const l = (f ? FJ : AJ).lignes[i], c = l.sauve ? l.sauve.cfg : cfgLigne(f, i); return f ? M.F_COMMANDES.find(x => x.id === c.cmd).nom + ' ' + deMat(c.mat) : M.A_PRODUITS[c.produit].nom; };
function stockLigne(k, gros) {
  const r = el('div', 'stock-l', `<canvas width="40" height="32"></canvas><div><b>${nomE(k, 2).replace(/^./, c => c.toUpperCase())}</b>${/^debris/.test(k) ? '<span>à vendre ou broyer ailleurs (D344)</span>' : ''}</div><em>${/^debris/.test(k) ? fmt(ENTREPOT[k], 1) : fmt(ENTREPOT[k])}</em>`);
  vignette(r.querySelector('canvas'), (c, w, h) => dessineStock(c, w, h, k));
  return r;
}
function zoneProd(f, i, sv, prod) {
  const cle = (f ? 'f' : 'a') + i;
  if (prod) return `<div class="cl-prod"><div class="qte-l"><span>${resumeSortie(prod.c.sortie)}</span><span class="m" data-reste></span></div><div class="progres"><i data-prog="${cle}"></i></div><p class="cl-mini" style="margin-top:6px">La matière a été prise au stockage au lancement. Maquette : temps accéléré.</p></div>`;
  if (!sv) return '';
  const max = maxProd(f, sv);
  if (qtes[cle] == null) qtes[cle] = Math.min(max, f ? 24 : 6);
  const n = Math.min(qtes[cle], max), c = n > 0 ? (f ? calculF(sv, n) : calculA(sv, n)) : null;
  qtes[cle] = n;
  return `<div class="cl-prod">
    <div class="qte"><span class="k">${f ? 'Lingots à passer' : 'Pièces à faire'}</span><button class="btn2" data-q="m" aria-label="Moins">−</button><b>${n}</b><button class="btn2" data-q="p" aria-label="Plus">+</button><button class="btn2" data-q="max">Max ${max}</button></div>
    ${c && !c.erreur ? `<div class="res"><div><span class="k">Résultat</span><b>${resumeSortie(c.sortie)}</b></div><div><span class="k">Durée</span><b>${dureeTxt(c.duree)}</b></div><div><span class="k">Prend</span><b>${resumeSortie(c.entree)}</b></div></div>
    <p class="cl-mini">Garde-fou (D343) : ${c.controle}. Durée : pièce attendue, surface et niveau (D356, valeurs provisoires Q-ING26).</p>` : `<p class="cl-vide" style="margin:8px 0">${max ? 'Choisis une quantité.' : 'Pas assez de matière au stockage pour une seule pièce.'}</p>`}
    <button class="btn2 primaire" data-q="go" ${c && !c.erreur ? '' : 'disabled'}>Produire</button></div>`;
}
function detailLigne(f, i) {
  const J = f ? FJ : AJ, l = J.lignes[i], sv = l.sauve, cle = (f ? 'f' : 'a') + i, prod = PRODS.find(p => p.f === f && p.i === i);
  const cfg = cfgLigne(f, i), modif = sv && !estSauve(f, i), C = f ? 36 : 40, W = (f ? X.F.W : X.A.W) * C, H = (f ? X.F.H : X.A.H) * C;
  let chiffres;
  if (sv && f) chiffres = ch('Par lingot', resumeF(sv.m.parLingot) + (sv.m.perte > 0 ? ' ; perte ' + fmt(sv.m.perte * 100) + ' % du métal' : ', rien de perdu')) + ch('Temps', fmt(tLingot(sv), 1) + ' s par coulée', formuleT(true, sv)) + ch('Puissance', fmt(sv.m.mw, 1) + ' MW pendant la production');
  else if (sv) chiffres = ch('Par pièce', resumeSortie(besoinsA(sv.cfg))) + ch('Temps', fmt(tPieceA(sv), 1) + ' s par pièce', formuleT(false, sv)) + ch('Puissance', fmt(sv.m.mw, 1) + ' MW · ' + sv.m.cpu + ' CPU');
  else chiffres = `<p class="cl-vide">Sauvegarde un prototype validé pour pouvoir produire : la production suit toujours la dernière sauvegarde (D342).</p>`;
  const b = el('div', 'pb-bloc pb-ligne'); b.dataset.carte = cle;
  b.innerHTML = `<div class="pb-bloc-t"><h3>Ligne ${i + 1}</h3><span class="pb-droite">${nomProduit(f, i)}</span></div>
    <div class="pb-ligne-c"><canvas width="${W}" height="${H}" style="width:${W}px;height:${H}px"></canvas>
    <div class="pb-ligne-d"><div class="cl-chiffres">${chiffres}${modif ? '<p class="cl-note">Montage modifié depuis la sauvegarde : la production utilise la dernière sauvegarde.</p>' : ''}</div>
    <div class="pb-boutons"><button class="btn2 ${sv ? '' : 'primaire'}" data-act="config">Configurer la ligne</button></div>
    ${zoneProd(f, i, sv, prod)}</div></div>`;
  vignette(b.querySelector('canvas'), (c, w, h) => apercu(c, w, h, f, sv && !modif ? sv.cfg : cfg, C));
  b.querySelector('[data-act=config]').onclick = () => onglet(f ? 'f' : 'a', i);
  const z = b.querySelector('.cl-prod');
  if (z && !prod) {
    const max = maxProd(f, sv), regle = v => { qtes[cle] = Math.max(0, Math.min(max, v)); construitBat(); };
    z.querySelector('[data-q=m]').onclick = e => regle((qtes[cle] || 0) - (e.shiftKey ? 10 : 1));
    z.querySelector('[data-q=p]').onclick = e => regle((qtes[cle] || 0) + (e.shiftKey ? 10 : 1));
    z.querySelector('[data-q=max]').onclick = () => regle(max);
    z.querySelector('[data-q=go]').onclick = () => lancer(f, i);
  }
  return b;
}
function construitBat() {
  if (!FJ.lignes || !AJ.lignes) return;
  const f = actif === 'f', J = f ? FJ : AJ, nb = nbLignes(J.niveau), bat = $('p-bat'), cle = f ? 'f' : 'a';
  completer(J, f);
  if (/^l\d+$/.test(OB[cle]) && +OB[cle].slice(1) >= nb) OB[cle] = 'fonct';
  const o = OB[cle], etats = Array.from({ length: nb }, (_, i) => etatLigne(f, i));
  const enProd = PRODS.filter(p => p.f === f), pretes = J.lignes.slice(0, nb).filter(l => l.sauve).length;
  const debit = enProd.reduce((s, p) => s + parHeure(f, J.lignes[p.i].sauve), 0);
  const onglets = [['fonct', 'Fonctionnement']].concat(etats.map((s, i) => ['l' + i, 'Ligne ' + (i + 1), s.pb])).concat([['stockage', 'Stockage'], ['niveau', 'Niveau']]);
  bat.innerHTML = `
  <div class="pb-banniere" aria-hidden="true"><img src="images/${f ? 'ban_faconneuse' : 'ban_atelier'}.webp" alt=""></div>
  <div class="pb-visio" aria-hidden="true">Visiophone</div>
  <nav class="pb-chaine" aria-label="Chaîne de production (maquette)"><span class="k">Chaîne de production</span><span>Fonderie ›</span><button data-b="f" aria-current="${f}">Façonneuse</button><span>›</span><button data-b="a" aria-current="${!f}">Assembleuse</button><span>› Constructeur</span></nav>
  <div class="pb-page">
    <header class="pb-tete">
      <div class="pb-haut">
        <div class="pb-id">
          <span class="pb-retour"><svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"><path d="M15 5 8 12l7 7"/></svg>Avant-poste d’Essaivue <span>· état 100 %</span></span>
          <div class="pb-titre"><svg viewBox="0 0 24 24" fill="none" stroke="#b6c3d2" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="${ICONES_B[cle]}"/></svg><h2>${f ? 'Façonneuse' : 'Assembleuse'}</h2></div>
          <p class="pb-role">${ROLES_B[cle]}</p>
          <p class="pb-sous">Niveau ${J.niveau} · Production <span class="pb-sante ${enProd.length ? 'vert' : ''}"><i></i>${enProd.length ? 'En production' : 'À l’arrêt'} · état 100 %</span></p>
        </div>
        <div class="pb-chiffres">
          <div class="pb-chiffre"><span class="pb-lib">Production</span><span class="pb-val">+${fmt(debit)}<small> pièces/h</small></span><span class="pb-pied">${enProd.length} ligne${enProd.length > 1 ? 's' : ''} en production</span></div>
          <div class="pb-chiffre"><span class="pb-lib">Lignes prêtes</span><span class="pb-val">${pretes}<small> / ${nb}</small></span><span class="pb-pied">${nb < 11 ? 'la suivante au niveau ' + nb * 10 : 'toutes débloquées'}</span></div>
        </div>
      </div>
      <div class="pb-onglets" role="tablist" aria-label="Onglets du bâtiment">${onglets.map(([id, nom, pb]) => `<button role="tab" data-o="${id}" aria-selected="${o === id}">${nom}${pb ? '<span class="pb-pt" title="À regarder"></span>' : ''}</button>`).join('')}</div>
    </header>
    <div class="pb-corps" id="b-corps"></div>
  </div>
  <aside class="panneau pb-notes"><div class="titre-p">Notes de la maquette</div><div class="notes" style="flex:1" id="b-notes"></div></aside>`;
  bat.querySelectorAll('[data-b]').forEach(b => { b.onclick = () => onglet(b.dataset.b); });
  bat.querySelectorAll('[data-o]').forEach(b => { b.onclick = () => { OB[cle] = b.dataset.o; construitBat(); }; });
  const corps = $('b-corps');
  if (o === 'fonct') {
    const etatG = enProd.length ? { ton: 'vert', titre: enProd.length + ' ligne' + (enProd.length > 1 ? 's' : '') + ' en production', texte: '' }
      : pretes ? { ton: '', titre: 'À l’arrêt', texte: pretes + ' ligne' + (pretes > 1 ? 's prêtes' : ' prête') + ' à produire.' }
      : { ton: 'orange', titre: 'Aucune ligne prête', texte: 'Configure une ligne pour produire (D337).' };
    corps.insertAdjacentHTML('beforeend', etatHtml(etatG));
    const bl = el('div', 'pb-bloc', `<div class="pb-bloc-t"><h3>Lignes</h3><span class="pb-droite">${nb} ligne${nb > 1 ? 's' : ''} · ${pretes} prête${pretes > 1 ? 's' : ''}</span></div><div class="pb-table"></div>`);
    const tb = bl.querySelector('.pb-table');
    etats.forEach((s, i) => {
      const sv = J.lignes[i].sauve;
      const detail = sv ? (f ? resumeF(sv.m.parLingot) + ' par coulée' : resumeSortie(besoinsA(sv.cfg)) + ' par pièce') : s.titre;
      const r = el('button', 'pb-rangee', `<span class="nom">Ligne ${i + 1}</span><span class="quoi"><b>${s.badge[1] === 'À configurer' ? 'Vide' : nomProduit(f, i)}</b><small>${detail}</small></span><span class="kg">${sv ? `<b>${fmt(parHeure(f, sv))}</b> pièces/h` : '—'}</span><span class="badge ${s.badge[0]}">${s.badge[1]}</span><span class="ouvrir">Ouvrir ›</span>`);
      r.onclick = () => { OB[cle] = 'l' + i; construitBat(); };
      tb.appendChild(r);
    });
    if (nb < 11) tb.appendChild(el('div', 'pb-rangee verrou', `<span class="nom">Ligne ${nb + 1}</span><span class="quoi"><b>Verrouillée</b><small>débloquée au niveau ${nb * 10} du bâtiment</small></span><span class="kg"></span><span></span><span></span>`));
    corps.appendChild(bl);
    const deux = el('div', 'pb-deux');
    const bm = el('div', 'pb-bloc', `<div class="pb-bloc-t"><h3>Machines possédées</h3><span class="pb-droite">posées / stock</span></div><div class="pb-liste"></div><button class="btn2" disabled style="margin-top:14px;height:38px;width:100%" title="L’achat se fait à la Métropole, auprès d’une nouvelle enseigne industrielle (D340, D358, Q-ING28) ; plus tard les Workers fabriqueront aussi leurs machines">Acheter à la Métropole</button><p class="note-b">Une ligne ne pose que ce que tu possèdes ; le stock est partagé entre les lignes du bâtiment.</p>`);
    for (const k of (f ? F_LISTE : A_LISTE).filter(k => k !== 'gomme')) {
      const ou = f ? M.F_OUTILS[k] : M.A_OUTILS[k], rr = reste(J, k);
      const ligne = el('div', 'stock-l', `<canvas width="40" height="32"></canvas><div><b>${f ? nomGen(k) : ou.nom}</b><span>${fmt(ou.mw, 1)} MW${ou.cpu ? ' et ' + ou.cpu + ' CPU' : ''} chacun${['tapis', 'bras', 'rail'].includes(k) ? '' : 'e'}</span></div><em class="${rr <= 0 ? 'bas' : ''}">${stockTxt(J, k)}</em>`);
      vignette(ligne.querySelector('canvas'), (c, w, h) => vignetteMachine(c, w, h, k));
      bm.querySelector('.pb-liste').appendChild(ligne);
    }
    const bs = el('div', 'pb-bloc', `<div class="pb-bloc-t"><h3>Stockage</h3></div><div class="pb-liste"></div><button class="pb-lien">Voir le stockage ›</button>`);
    for (const k of f ? ['lingot', 'lingot_cu', ...M.F_COMMANDES.map(c => c.id), 'debris', 'debris_cu'] : [...Object.keys(M.A_PIECES).filter(k => ENTREPOT[k] > 0), 'carburant', ...Object.keys(M.A_PRODUITS).filter(k => !M.A_PIECES[k] && (ENTREPOT[k] > 0 || AJ.lignes.some(l => (l.sauve ? l.sauve.cfg : l.plan).produit === k)))]) bs.querySelector('.pb-liste').appendChild(stockLigne(k));
    bs.querySelector('.pb-lien').onclick = () => { OB[cle] = 'stockage'; construitBat(); };
    deux.append(bm, bs); corps.appendChild(deux);
  } else if (o[0] === 'l') {
    const i = +o.slice(1);
    corps.insertAdjacentHTML('beforeend', etatHtml(etats[i]));
    corps.appendChild(detailLigne(f, i));
  } else if (o === 'stockage') {
    const bs = el('div', 'pb-bloc', `<div class="pb-bloc-t"><h3>Stockage</h3><span class="pb-droite">${STOCK_B[cle]}</span></div><div class="pb-stock-g pb-liste"></div><p class="note-b">Les pièces passent de la Façonneuse à l’Assembleuse par l’Entrepôt (D357) : la maquette le montre comme un seul stock.</p>`);
    for (const k of f ? ['lingot', 'lingot_cu', ...M.F_COMMANDES.map(c => c.id), 'debris', 'debris_cu'] : [...Object.keys(M.A_PIECES).filter(k => ENTREPOT[k] > 0), 'carburant', ...Object.keys(M.A_PRODUITS).filter(k => !M.A_PIECES[k] && (ENTREPOT[k] > 0 || AJ.lignes.some(l => (l.sauve ? l.sauve.cfg : l.plan).produit === k)))]) bs.querySelector('.pb-liste').appendChild(stockLigne(k));
    corps.appendChild(bs);
  } else {
    const bn = el('div', 'pb-bloc', `<div class="pb-bloc-t"><h3>Niveau</h3><span class="pb-droite">maquette : change le niveau ([Maj] + clic : 10 niveaux)</span></div>
      <div class="pb-niv"><button class="btn2" data-n="-1" aria-label="Baisser le niveau">−</button><b>${J.niveau}</b><button class="btn2" data-n="1" aria-label="Monter le niveau">+</button></div>
      <p class="pb-txt">Une ligne à la construction, puis une de plus tous les 10 niveaux (D339, D341), jusqu’à 11 lignes au niveau 100.</p>
      <ul class="pb-paliers">${Array.from({ length: 11 }, (_, k) => `<li class="${k < nb ? 'ok' : ''}"><b>Ligne ${k + 1}</b>${k ? 'niveau ' + k * 10 : 'à la construction'}</li>`).join('')}</ul>`);
    bn.querySelectorAll('[data-n]').forEach(b => { b.onclick = e => changeNiveau(+b.dataset.n * (e.shiftKey ? 10 : 1)); });
    corps.appendChild(bn);
  }
  notes($('b-notes'), [
    { titre: 'Parcours', html: liste([
      'La page est présentée comme les pages bâtiments du jeu (Excavation) : onglet Fonctionnement avec le tableau des lignes, un onglet par ligne, Stockage et Niveau.',
      'Dans l’onglet d’une ligne, <b>Configurer la ligne</b> ouvre le montage (le mini-jeu). S’il est entièrement conforme au produit voulu, <b>Sauvegarder</b> s’allume.',
      'Ensuite, <b>Produire</b> donne la durée et le résultat de la configuration sauvegardée, puis prend la matière au stockage.',
      'Pour faire mieux, reconfigure la ligne : une production en cours garde l’ancienne sauvegarde.',
      'Le serveur ne laisse jamais sortir plus que la matière entrée (garde-fou, D343).',
    ]) },
  ]);
  suivreProductions();
}

// Lignes, sauvegardes et Entrepôt gardés dans le navigateur, sinon l'état de départ.
const mem = window.JEU ? {} : lireMem();
FJ.niveau = Math.max(1, Math.min(100, +mem.nivF || 25)); AJ.niveau = Math.max(1, Math.min(100, +mem.nivA || 25));
if (Array.isArray(mem.f) && mem.f.length && mem.f.length <= 11) mem.f.forEach((l, i) => { const ok = q => q && Number.isInteger(q.x) && Number.isInteger(q.y); FJ.lignes[i] = { grille: (l && l.grille) || {}, cmd: (l && M.F_COMMANDES.some(c => c.id === l.cmd) && l.cmd) || 'plaque', entree: l && ok(l.entree) ? l.entree : { ...X.F.entree }, sortie: l && ok(l.sortie) ? l.sortie : { ...X.F.sortie }, mat: l && M.F_MATIERES[l.mat] ? l.mat : 'fer', exemple: null, sauve: (l && l.sauve) || null, etape: l && [0, 1, 2].includes(l.etape) ? l.etape : 2 }; });
if (mem.equipe) { FJ.equipe = true; FJ.stock = { ...STOCK_F.equipe }; } else FJ.niveau = 1;
if (JB) {
  const garde = lireBrouillon(), la = JS && !garde ? departS() : depuisBras(garde || JB.sauve || JB.usine);
  AJ.niveau = 1; AJ.stock = { bras: JB.nb, ...JB.outils };
  AJ.lignes = [{ plan: la, exemple: JS || garde || JB.sauve ? null : 'seul', sauve: JB.sauve ? sauveA(depuisBras(JB.sauve)) : null }];
} else if (window.JEU) {
  const J = window.JEU;
  FJ.niveau = Math.max(1, J.niveau); FJ.stock = { ...J.stock, poubelle: Infinity }; MOULES_W.debutant = J.moules.slice();
  FJ.lignes = Array.from({ length: J.ligne + 1 }, () => ligneVide(true));
  const garde = JS && repriseS();
  if (garde) FJ.lignes[J.ligne] = { ...depuisJeu(garde), etape: 2 };
  else if (J.sauve) { const l = depuisJeu(J.sauve); FJ.lignes[J.ligne] = l; l.sauve = sauveF(l); }
  // D1610 : ouvert depuis le carnet, sans plan encore : la pièce, son métal et son moule sont déjà choisis.
  else if (J.piece) { const l = FJ.lignes[J.ligne]; Object.assign(l, { cmd: J.piece.id, mat: J.piece.metal, etape: 2 }); l.entree.moule = J.piece.moule; }
  if (EP) EP.ligne(FJ.lignes[J.ligne]);
}
if (Array.isArray(mem.a) && mem.a.length && mem.a.length <= 11 && mem.a.every(l => l && l.plan && l.plan.bras && l.plan.entrees && M.A_PRODUITS[l.plan.produit])) mem.a.forEach((l, i) => { AJ.lignes[i] = { plan: { ...X.A, ...l.plan }, exemple: null, sauve: l.sauve || null }; });
if (mem.entrepot) Object.assign(ENTREPOT, mem.entrepot);
if (Array.isArray(mem.prods)) PRODS.push(...mem.prods.filter(p => p && p.c && p.c.sortie));
completer(FJ, true); completer(AJ, false);
sorsF(JB ? 0 : window.JEU ? window.JEU.ligne : Math.min(nbLignes(FJ.niveau) - 1, +mem.nf || 0)); sorsA(Math.min(nbLignes(AJ.niveau) - 1, +mem.na || 0));
const exF = FJ.exemple;
if (document.fonts) document.fonts.ready.then(() => { construitF(); });
document.addEventListener('pointerdown', e => { if (FJ.sous && !e.target.closest('#f-sous, #f-rayon')) { FJ.sous = null; construitF(); } });
FJ.reset(); prevoirF(); controles(FJ, 'f-lancer', 'f-ctl', () => ({ courant: FJ.S.tick, total: FJ.prev.S.tick, unite: 'cycle', ok: FJ.prev.S.conforme, resume: M.F_TEST + ' lingots · ' + FJ.prev.S.tick + ' cycles', vide: !Object.keys(FJ.plan.grille).length || FJ.etape < 2, statique: FJ.prev.S.bloque && FJ.prev.S.tick === 0 })); FJ.exemple = exF; construitF();
AJ.reset(); prevoirA(); controles(AJ, 'a-lancer', 'a-ctl', () => ({ courant: AJ.S.pas, total: AJ.prev.S.pas, unite: 'pas', ok: AJ.prev.S.fini && !AJ.prev.S.erreur, resume: M.A_PRODUITS[AJ.plan.produit].cible + ' pièces · ' + AJ.prev.S.pas + ' pas', vide: !AJ.plan.bras.length, statique: false })); construitA();
lireHash();

// D1432 (Q-MOB1) : au toucher, la planche de 1920 × 1080 ne se lit pas et ne se vise pas : la page montre à la place les
// montages d'exemple ci-dessus, un par bouton ; le toucher pose et sauvegarde la ligne. Le montage libre reste sur PC.
const TACTILE = !!(window.JEU && window.JEU.tactile);
function vueTactile() {
  const J = window.JEU, page = el('div', 'tactile'), liste = el('div', 'tac-liste');
  document.documentElement.classList.add('tactile-jeu');
  let sur = null;
  const machinesDe = e => { const b = {}; for (const c of Object.values(e.grille)) if (!c.de && c.k !== 'poubelle') b[c.k] = (b[c.k] || 0) + 1; return b; };
  const cartes = Object.entries(X.faconneuse).filter(([, e]) => !J.piece || e.commande === J.piece.id).map(([id, e]) => {
    const cmd = M.F_COMMANDES.find(c => c.id === e.commande), moule = e.moule || 'lingot';
    const manquent = Object.entries(machinesDe(e)).filter(([k, q]) => (FJ.stock[k] || 0) < q).map(([k, q]) => (q - (FJ.stock[k] || 0)) + ' × ' + nomGen(k));
    if (!J.moules.includes(moule)) manquent.unshift('moule ' + M.MOULES[moule].nom.toLowerCase());
    return { id, e, cmd, manquent };
  }).sort((a, b) => (a.manquent.length > 0) - (b.manquent.length > 0));
  function dessine() {
    liste.innerHTML = '';
    for (const { id, e, cmd, manquent } of cartes) {
      const cle = JSON.stringify({ grille: e.grille, cmd: e.commande });
      const la = J.sauve && JSON.stringify({ grille: depuisJeu(J.sauve).grille, cmd: J.sauve.piece }) === cle;
      const b = el('button', 'tac' + (manquent.length ? ' manque' : '') + (la ? ' pris' : ''),
        '<b>' + e.nom + '</b><span>' + chiffresChemin(F_REFS[id].m) + '</span><span class="tac-etat">' +
        (la ? 'En place sur la ligne' : manquent.length ? 'Il te manque : ' + manquent.join(', ') : sur === id ? 'Remplacer la ligne ? Touche encore' : 'Poser et sauvegarder') + '</span>');
      b.disabled = manquent.length > 0 || la;
      b.onclick = () => {
        // Une ligne déjà sauvegardée serait remplacée : on le demande une fois.
        if (J.sauve && sur !== id) { sur = id; dessine(); return; }
        b.disabled = true;
        const cfg = { grille: clone(e.grille), cmd: cmd.id, entree: { ...X.F.entree, moule: e.moule || 'lingot' }, sortie: { ...(e.sortie || X.F.sortie) }, mat: cmd.matieres[0] };
        J.sauvegarder(versJeu(cfg)).then(rep => { if (rep.ok) { J.fermer(); return; } sur = null; dessine(); toast(rep.texte, true); });
      };
      liste.appendChild(b);
    }
  }
  dessine();
  page.appendChild(liste); page.appendChild($('toast'));
  document.body.appendChild(page);
}
// D1632 : au toucher, la ligne tourne sous les yeux du joueur, et il choisit un montage prêt ; le programme libre reste sur PC.
function vueTactileBras() {
  const page = el('div', 'tactile'), liste = el('div', 'tac-liste'), scene = $('a-plateau');
  document.documentElement.classList.add('tactile-jeu', 'tactile-bras');
  let montre = JB.sauve || JB.deux_bras;
  const joue = () => { AJ.plan = depuisBras(montre); AJ.reset(); prevoirA(); AJ.vitesse = 1; AJ.joue = true; };
  const cartes = [['Un bras · l’usine', JB.usine, JB.rythme_usine], ['Deux bras', JB.deux_bras, JB.rythme_deux_bras]];
  if (JB.sauve && !cartes.some(([, p]) => JSON.stringify(versBras(depuisBras(p))) === JSON.stringify(versBras(depuisBras(JB.sauve))))) cartes.unshift(['Ton programme', JB.sauve, JB.rythme_sauve]);
  const meme = (a, b) => JSON.stringify(versBras(depuisBras(a))) === JSON.stringify(versBras(depuisBras(b)));
  function dessine() {
    liste.innerHTML = '';
    for (const [nom, p, rythme] of cartes) {
      const part = partB(rythme), la = meme(p, JB.sauve || JB.usine), vu = meme(p, montre);
      const b = el('button', 'tac' + (la ? ' pris' : ''), '<b>' + nom + ' ' + starsB(etoilesB(part)) + '</b><span>' + fmt(rythme) + ' pas par pièce' + (part < 1 ? ' · ' + foisB(part) + ' contre l’usine · ' + plusB(part) + ' d’objets' : '') + '</span><span class="tac-etat">' + (la ? 'En place' : vu ? 'Toucher pour sauvegarder' : 'Regarder') + '</span>');
      b.setAttribute('aria-pressed', vu);
      b.onclick = () => {
        if (!vu) { montre = p; joue(); dessine(); return; }
        if (la) return;
        b.disabled = true;
        window.JEU.sauvegarder(versBras(depuisBras(p))).then(r => { if (r.ok) { window.JEU.fermer(); return; } dessine(); toast(r.texte, true); });
      };
      liste.appendChild(b);
    }
  }
  scene.style.left = scene.style.top = '0'; scene.style.pointerEvents = 'none';
  dessine(); page.append(scene, liste, $('toast')); document.body.appendChild(page); onglet('a', 0); joue();
}
// D1525 : une épreuve a son propre plateau au doigt ; ailleurs, la liste des montages.
if (EP) EP.brancher({ M, FJ, $, el, ICO, TEINTE, COURT_R, flash, poseF, deplacerMachine, orienterSel, reglerSel, changerCote, reste, construitF, sauvegarder, picto, vignette, vignetteSorte, vignetteAiguilleur, dessineForme, dessineCmd, cmdDe, sortes: () => F_LISTE, dejaSauve: () => estSauve(true, FJ.n) });
else if (TACTILE) (JB ? vueTactileBras : vueTactile)();
if (EP) construitF();

window.Jeu = { dessineBloc35, FJ, AJ, dessineF, dessineA, dessineTapis, dessineVirage, ENTREPOT, PRODS, onglet, sauvegarder, lancer, qtes, get vue() { return vue; } }; // pour les essais
let avant = performance.now();
function boucle(t) {
  const dt = Math.min(100, t - avant); avant = t;
  for (const J of [FJ, AJ]) {
    const T = 420 / J.vitesse;
    if (J.joue) {
      J.accu += dt;
      while (J.accu >= T) { J.accu -= T; J.pas(); J.accu = Math.max(0, J.accu); if (J.termine()) { if (TACTILE) { J.reset(); break; } J.joue = false; J.majBoutons(); break; } }
      J.frac = J.accu / T;
    } else J.frac = J.fige != null ? J.fige : Math.min(1, J.frac + dt / T);
  }
  if (vue === 'config' && !(EP && EP.dessine(t))) { if (actif === 'f') dessineF(t); else dessineA(t); }
  suivreProductions();
  requestAnimationFrame(boucle);
}
if (!TACTILE || EP || JB) requestAnimationFrame(boucle);
}
