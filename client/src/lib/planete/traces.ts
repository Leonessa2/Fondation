// Ce qui se dessine par-dessus le terrain de la carte Planète : la veille des radars, les routes d'attaque, les trajets.
import type { Trajet } from '../../types/Trajet';
import { ecart, type Point } from '../carte';
import { trace, type RouteTracee } from '../trace.svelte';
import { poserVeille, type Champ, type Dessin } from '../veille';

interface Contexte {
  readonly carte: { largeur: number; hauteur: number };
  readonly centre: Point;
  readonly echelle: number;
  readonly largeur: number;
  readonly hauteur: number;
  readonly bouge: boolean;
  readonly regard: 'raider' | 'support';
  readonly champs: Champ[] | null;
  ecran(point: Point): Point;
}

export function creerTraces(contexte: Contexte) {
  /** La veille coûte cher à tracer : elle est dessinée à l'arrêt, un quart d'écran plus large de chaque côté, puis le geste ne
   *  fait que la déplacer (et l'étirer, au zoom). Elle se redessine en route si elle ne couvre plus l'écran. */
  interface CalqueVeille {
    toile: HTMLCanvasElement;
    centre: Point;
    echelle: number;
    finesse: number;
    largeur: number;
    hauteur: number;
    dessin: Dessin | null;
    champs: string;
  }
  let calque: CalqueVeille | null = null;
  function calqueVeille(dessin: Dessin, finesse: number): CalqueVeille {
    const { carte, centre, echelle, largeur, hauteur, bouge, regard, champs } = contexte;
    const [l, h] = [Math.round(largeur * 1.5), Math.round(hauteur * 1.5)];
    const cle = `${regard} ${JSON.stringify(champs)}`;
    if (calque && calque.dessin === dessin && calque.champs === cle && calque.largeur === l && calque.hauteur === h && calque.finesse === finesse) {
      const k = echelle / calque.echelle;
      const [dx, dy] = ecart(centre, calque.centre);
      if (k === 1 && dx === 0 && dy === 0) return calque;
      const couvre = Math.abs(dx * echelle) <= (l * k - largeur) / 2 && Math.abs(dy * echelle) <= (h * k - hauteur) / 2;
      if (bouge && couvre && k < 2.5) return calque;
    }
    const c = (calque ??= { toile: document.createElement('canvas'), centre, echelle, finesse, largeur: l, hauteur: h, dessin, champs: cle });
    Object.assign(c, { centre, echelle, finesse, largeur: l, hauteur: h, dessin, champs: cle });
    c.toile.width = Math.round(l * finesse);
    c.toile.height = Math.round(h * finesse);
    const ctx = c.toile.getContext('2d');
    if (ctx === null) return c;
    ctx.setTransform(finesse, 0, 0, finesse, 0, 0);
    const tw = carte.largeur * echelle;
    const th = carte.hauteur * echelle;
    const x0 = l / 2 - centre[0] * echelle;
    const y0 = h / 2 - centre[1] * echelle;
    for (let ix = Math.floor(-x0 / tw); ix < Math.ceil((l - x0) / tw); ix++)
      for (let iy = Math.floor(-y0 / th); iy < Math.ceil((h - y0) / th); iy++) poserVeille(ctx, dessin, regard, x0 + ix * tw, y0 + iy * th, tw, th, finesse, champs);
    return c;
  }
  /** Une route à l'écran, d'un seul tenant, même quand elle fait le tour de la planète. */
  function routeEcran(points: Point[]): Point[] {
    const { ecran, echelle } = contexte;
    let [x, y] = ecran(points[0]);
    return points.map((p, i): Point => {
      if (i > 0) {
        const [dx, dy] = ecart(points[i - 1], p);
        x += dx * echelle;
        y += dy * echelle;
      }
      return [x, y];
    });
  }
  /** D1840 : une route d'attaque : la ligne droite en pointillé, celle que trace le Raider avec ses étapes. */
  function tracerRoute(ctx: CanvasRenderingContext2D, r: RouteTracee) {
    const dessine = routeEcran(r.points);
    const pleine = r.sorte !== 'directe';
    ctx.save();
    ctx.globalAlpha = pleine || trace.etapes.length === 0 ? 1 : 0.45;
    ctx.lineJoin = ctx.lineCap = 'round';
    ctx.beginPath();
    for (const p of dessine) ctx.lineTo(p[0], p[1]);
    ctx.lineWidth = 6;
    ctx.strokeStyle = 'rgba(2, 8, 18, 0.6)';
    ctx.stroke();
    ctx.setLineDash(pleine ? [] : [2, 8]);
    ctx.lineWidth = pleine ? 3 : 2.5;
    ctx.strokeStyle = r.sorte === 'tracee' ? '#ffd25a' : (r.couleur ?? '#ffffff');
    ctx.stroke();
    if (r.sorte === 'tracee') {
      ctx.setLineDash([]);
      dessine.slice(1, -1).forEach(([px, py], i) => {
        ctx.beginPath();
        ctx.arc(px, py, trace.tenue === i ? 10 : trace.enCours ? 8 : 5, 0, 2 * Math.PI);
        ctx.fillStyle = trace.tenue === i ? '#ffd25a' : 'rgba(2, 8, 18, 0.85)';
        ctx.fill();
        ctx.lineWidth = 2.5;
        ctx.strokeStyle = '#ffd25a';
        ctx.stroke();
      });
    }
    ctx.restore();
  }
  function tracer(ctx: CanvasRenderingContext2D, trajet: Trajet, propose: boolean, couleur = '#43d1ff') {
    const { ecran, echelle } = contexte;
    const [premier] = trajet.points;
    const [x, y] = ecran([premier[0], premier[1]]);
    ctx.beginPath();
    for (const p of trajet.points) ctx.lineTo(x + (p[0] - premier[0]) * echelle, y + (p[1] - premier[1]) * echelle);
    ctx.lineJoin = 'round';
    ctx.lineWidth = 6;
    ctx.strokeStyle = 'rgba(2, 8, 18, 0.65)';
    ctx.stroke();
    ctx.setLineDash(propose ? [10, 6] : []);
    ctx.lineWidth = 3;
    ctx.strokeStyle = couleur;
    ctx.stroke();
    ctx.setLineDash([]);
  }

  return { calqueVeille, routeEcran, tracerRoute, tracer };
}
