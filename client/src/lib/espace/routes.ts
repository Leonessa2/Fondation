// Les flottes en saut (D600), dessinées par-dessus la vue Espace cinématique (D816) : une route en arc de la
// planète de départ à celle d'arrivée, en pointillés qui défilent, la flotte en flèche avec sa traînée et son nom.
// Repris du dessin de l'ancienne vue Espace (systeme.js), avec la caméra du nouveau moteur.

import type { Image } from './cinematique';

/** Une flotte en saut : planètes de départ et d'arrivée, temps du jeu en secondes. */
export type Route = { de: string; vers: string; depart: number; arrivee: number; decalage: number; label: string };

const COULEUR = '67,209,255';

/** D1432 : pendant l'arrivée, les étiquettes des planches ne sont pas encore là : le nom des planètes du système, et celle
 *  du joueur marquée, sur la même toile (après `dessinerRoutes`, qui l'efface). */
export function dessinerNoms(toile: HTMLCanvasElement, noms: { id: string; nom: string; sous?: string }[], image: Image): void {
  const ctx = toile.getContext('2d');
  const opacite = 1 - image.ui;
  if (!ctx || opacite <= 0.02) return;
  ctx.save();
  ctx.globalAlpha = opacite;
  ctx.textAlign = 'left';
  ctx.shadowColor = '#000';
  ctx.shadowBlur = 6;
  // De loin, les planètes se touchent : le premier nom (celui du joueur) garde la place, les autres attendent.
  const places: { x: number; y: number }[] = [];
  for (const n of noms) {
    const q = image.proj(image.pos(n.id));
    if (!q.ok || places.some((p) => Math.abs(p.x - q.x) < 90 && Math.abs(p.y - q.y) < 32)) continue;
    places.push(q);
    ctx.fillStyle = n.sous ? `rgb(${COULEUR})` : '#e8f3ff';
    ctx.font = '700 14px Rajdhani, sans-serif';
    ctx.fillText(n.nom.toUpperCase(), q.x + 12, q.y - 6);
    if (n.sous) {
      ctx.font = '600 12px Rajdhani, sans-serif';
      ctx.fillText(n.sous, q.x + 12, q.y + 8);
    }
  }
  ctx.restore();
}

/** Dessine les routes sur la toile (taille en pixels CSS : w × h). */
export function dessinerRoutes(toile: HTMLCanvasElement, w: number, h: number, routes: Route[], image: Image): void {
  const ctx = toile.getContext('2d');
  if (!ctx) return;
  const echelle = Math.min(2, window.devicePixelRatio || 1);
  if (toile.width !== Math.round(w * echelle)) {
    toile.width = Math.round(w * echelle);
    toile.height = Math.round(h * echelle);
  }
  ctx.setTransform(echelle, 0, 0, echelle, 0, 0);
  ctx.clearRect(0, 0, w, h);
  if (routes.length === 0 || image.ui < 0.02) return;
  const t = image.now;
  const col = (a: number) => `rgba(${COULEUR},${a})`;
  ctx.globalAlpha = image.ui;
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
