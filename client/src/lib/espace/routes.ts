// Les flottes en saut (D600), dessinées par-dessus la vue Espace cinématique (D816) : une route en arc de la
// planète de départ à celle d'arrivée, en pointillés qui défilent, la flotte en flèche avec sa traînée et son nom.
// Repris du dessin de l'ancienne vue Espace (systeme.js), avec la caméra du nouveau moteur.

import type { Image } from './cinematique';

/** Une flotte en saut : planètes de départ et d'arrivée, temps du jeu en secondes. */
export type Route = { de: string; vers: string; depart: number; arrivee: number; decalage: number; label: string };

/** D1563 : une fenêtre de saut court ouverte entre deux planètes, avec ce qu'elle offre. */
export type Fenetre = { de: string; vers: string; label: string };

const COULEUR = '67,209,255';
const VERT = '95,224,160';

/** Dessine les routes sur la toile (taille en pixels CSS : w × h). */
export function dessinerRoutes(toile: HTMLCanvasElement, w: number, h: number, routes: Route[], image: Image, fenetres: Fenetre[] = []): void {
  const ctx = toile.getContext('2d');
  if (!ctx) return;
  const echelle = Math.min(2, window.devicePixelRatio || 1);
  if (toile.width !== Math.round(w * echelle)) {
    toile.width = Math.round(w * echelle);
    toile.height = Math.round(h * echelle);
  }
  ctx.setTransform(echelle, 0, 0, echelle, 0, 0);
  ctx.clearRect(0, 0, w, h);
  if (routes.length + fenetres.length === 0 || image.ui < 0.02) return;
  const t = image.now;
  const col = (a: number) => `rgba(${COULEUR},${a})`;
  ctx.globalAlpha = image.ui;
  // Les fenêtres de saut court (D1563) : un arc vert entre les deux planètes, assez haut pour passer
  // au-dessus de la fiche, des éclats qui le parcourent, son étiquette au sommet.
  for (const f of fenetres) {
    const [A, B] = [image.pos(f.de), image.pos(f.vers)];
    const haut = Math.hypot(B[0] - A[0], B[1] - A[1], B[2] - A[2]) * 0.55;
    const arc = (s: number) => image.proj([A[0] + (B[0] - A[0]) * s, A[1] + (B[1] - A[1]) * s + Math.sin(Math.PI * s) * haut, A[2] + (B[2] - A[2]) * s]);
    const points = Array.from({ length: 41 }, (_, i) => arc(i / 40));
    if (points.some((q) => !q.ok)) continue;
    const vert = (a: number) => `rgba(${VERT},${a})`;
    ctx.lineCap = 'round';
    for (const [largeur, force] of [
      [7, 0.1],
      [1.6, 0.75],
    ]) {
      ctx.strokeStyle = vert(force);
      ctx.lineWidth = largeur;
      ctx.beginPath();
      points.forEach((q, i) => (i === 0 ? ctx.moveTo(q.x, q.y) : ctx.lineTo(q.x, q.y)));
      ctx.stroke();
    }
    for (let k = 0; k < 3; k++) {
      const s = (t / 2600 + k / 3) % 1;
      const q = arc(s);
      ctx.fillStyle = vert(Math.sin(Math.PI * s));
      ctx.beginPath();
      ctx.arc(q.x, q.y, 2.6, 0, 7);
      ctx.fill();
    }
    ctx.lineCap = 'butt';
    // Au téléphone, la fiche ouverte couvre l'arc et dit déjà tout : pas d'étiquette.
    if (w < 600 || h < 480) continue;
    ctx.font = '700 12px "Share Tech Mono", monospace';
    const lw = ctx.measureText(f.label).width + 16;
    const x = Math.max(8, Math.min(w - lw - 8, points[20].x - lw / 2));
    const y = Math.max(8, Math.min(...points.map((q) => q.y)) - 30);
    ctx.fillStyle = 'rgba(2,12,14,0.86)';
    ctx.fillRect(x, y, lw, 22);
    ctx.strokeStyle = vert(0.7);
    ctx.lineWidth = 1;
    ctx.strokeRect(x + 0.5, y + 0.5, lw - 1, 21);
    ctx.fillStyle = vert(1);
    ctx.textAlign = 'left';
    ctx.fillText(f.label, x + 8, y + 15);
  }
  for (const r of routes) {
    const A = image.pos(r.de);
    const B = image.pos(r.vers);
    const maintenant = Date.now() / 1000 + r.decalage;
    const prog = Math.max(0, Math.min(1, (maintenant - r.depart) / Math.max(1, r.arrivee - r.depart)));
    // L'arc monte au-dessus du plan des orbites.
    const arc = (s: number) => image.proj([A[0] + (B[0] - A[0]) * s, A[1] + (B[1] - A[1]) * s + Math.sin(Math.PI * s) * 70, A[2] + (B[2] - A[2]) * s]);
    const trace = () => {
      ctx.beginPath();
      let leve = true;
      for (let i = 0; i <= 60; i++) {
        const q = arc(i / 60);
        if (!q.ok) {
          leve = true;
          continue;
        }
        if (leve) ctx.moveTo(q.x, q.y);
        else ctx.lineTo(q.x, q.y);
        leve = false;
      }
    };
    ctx.save();
    trace();
    ctx.lineWidth = 5;
    ctx.strokeStyle = col(0.12);
    ctx.stroke();
    ctx.lineWidth = 1.4;
    ctx.strokeStyle = col(1);
    ctx.setLineDash([7, 6]);
    ctx.lineDashOffset = -t / 35;
    ctx.stroke();
    ctx.restore();
    const s0 = arc(prog);
    const s1 = arc(Math.min(1, prog + 0.01));
    if (!s0.ok) continue;
    const queue = arc(Math.max(0, prog - 0.06));
    if (queue.ok) {
      const degrade = ctx.createLinearGradient(queue.x, queue.y, s0.x, s0.y);
      degrade.addColorStop(0, col(0));
      degrade.addColorStop(1, col(0.9));
      ctx.strokeStyle = degrade;
      ctx.lineWidth = 3;
      ctx.beginPath();
      ctx.moveTo(queue.x, queue.y);
      ctx.lineTo(s0.x, s0.y);
      ctx.stroke();
    }
    for (let k = 1; k <= 6; k++) {
      const sp = arc(Math.max(0, prog - k * 0.012 - (((t / 400 + k) % 1) * 0.004)));
      if (!sp.ok) continue;
      ctx.fillStyle = col(Number((0.6 - k * 0.08).toFixed(2)));
      ctx.beginPath();
      ctx.arc(sp.x + Math.sin(t / 200 + k) * 1.5, sp.y + Math.cos(t / 230 + k) * 1.5, 1.6 - k * 0.15, 0, 7);
      ctx.fill();
    }
    ctx.save();
    ctx.translate(s0.x, s0.y);
    ctx.rotate(Math.atan2(s1.y - s0.y, s1.x - s0.x));
    ctx.fillStyle = '#ffffff';
    ctx.shadowColor = col(1);
    ctx.shadowBlur = 12;
    ctx.beginPath();
    ctx.moveTo(9, 0);
    ctx.lineTo(-6, -5);
    ctx.lineTo(-3, 0);
    ctx.lineTo(-6, 5);
    ctx.closePath();
    ctx.fill();
    ctx.restore();
    if (r.label) {
      ctx.font = '12px "Share Tech Mono", monospace';
      const lw = ctx.measureText(r.label).width + 12;
      ctx.fillStyle = 'rgba(2,8,18,0.8)';
      ctx.fillRect(s0.x + 12, s0.y - 26, lw, 18);
      ctx.strokeStyle = col(0.6);
      ctx.lineWidth = 1;
      ctx.strokeRect(s0.x + 12.5, s0.y - 25.5, lw - 1, 17);
      ctx.fillStyle = col(1);
      ctx.textAlign = 'left';
      ctx.fillText(r.label, s0.x + 18, s0.y - 13);
    }
  }
  ctx.globalAlpha = 1;
}
