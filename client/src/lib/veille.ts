// D1837, D1838 (Preda, 24/12 : « voir dans le champ de vision le périmètre des Superviseurs et les couloirs où ils ont le plus
// de chance de naviguer sans être détectés ») : ce que voient les radars d'une planète, dessiné sur la carte. Le serveur
// l'envoie case de 1 km par case de 1 km ; ici, les cases deviennent des contours lisses, tracés à la taille de l'écran.

import type { Point } from './carte';

/** Cases de la carte, en largeur et en hauteur ; 10 u (1 km) de côté. */
const COLONNES = 480;
const LIGNES = 300;
const CASE = 10;
/** Hors de portée de l'appareil : on n'en sait rien. */
const HORS = 255;
/** Les bords de la carte sont reliés : chaque contour déborde de quelques cases, et se coupe au bord en le dessinant. */
const BORD = 4;

/** Des plages (une valeur, combien de cases) aux cases. Nul : ce colon n'a pas l'appareil. */
export function lireCases(plages: number[]): Uint8Array | null {
  if (plages.length === 0) return null;
  const cases = new Uint8Array(COLONNES * LIGNES).fill(HORS);
  let k = 0;
  for (let i = 0; i + 1 < plages.length; i += 2) {
    cases.fill(plages[i], k, k + plages[i + 1]);
    k += plages[i + 1];
  }
  return cases;
}

/** La chance (%) d'être repéré à ce point ; nul : hors de portée. */
export function chanceA(cases: Uint8Array, [x, y]: Point): number | null {
  const c = Math.floor((((x / CASE) % COLONNES) + COLONNES) % COLONNES);
  const l = Math.floor((((y / CASE) % LIGNES) + LIGNES) % LIGNES);
  const v = cases[l * COLONNES + c];
  return v === HORS ? null : v;
}

/** Les cases, avec ce que gardent ces plateformes : là où il y en a une, ce n'est plus un angle mort. */
export function garder(cases: Uint8Array, postes: { point: Point; rayon_u: number }[]): Uint8Array {
  const vues = Uint8Array.from(cases);
  for (const { point, rayon_u } of postes) {
    const r = Math.ceil(rayon_u / CASE);
    const [c0, l0] = [Math.floor(point[0] / CASE), Math.floor(point[1] / CASE)];
    for (let l = l0 - r; l <= l0 + r; l++)
      for (let c = c0 - r; c <= c0 + r; c++)
        if (Math.hypot((c + 0.5) * CASE - point[0], (l + 0.5) * CASE - point[1]) <= rayon_u) {
          const i = ((l + LIGNES) % LIGNES) * COLONNES + ((c + COLONNES) % COLONNES);
          if (vues[i] === 0) vues[i] = 1;
        }
  }
  return vues;
}

/** La part de la planète (%) où quelqu'un voit passer une flotte. */
export function couverture(cases: Uint8Array): number {
  return (100 * cases.reduce((n, v) => n + (v > 0 && v !== HORS ? 1 : 0), 0)) / cases.length;
}

/** Les bords des cases où `dans` est vrai, en boucles fermées et adoucies. */
function boucles(cases: Uint8Array, dans: (v: number) => boolean, bruit: number): Point[][] {
  const w = COLONNES + 2 * BORD;
  const h = LIGNES + 2 * BORD;
  const plein = new Uint8Array(w * h);
  for (let l = 1; l < h - 1; l++)
    for (let c = 1; c < w - 1; c++) {
      const v = cases[((l - BORD + LIGNES) % LIGNES) * COLONNES + ((c - BORD + COLONNES) % COLONNES)];
      if (dans(v)) plein[l * w + c] = 1;
    }
  // Entre quatre centres de cases, le contour passe au milieu des côtés. Un côté porte le numéro de sa case : pair s'il est
  // horizontal (de c à c + 1), impair s'il est vertical (de l à l + 1). Le contour tourne toujours dans le même sens autour
  // du plein : chaque côté n'est le départ que d'un trait.
  const suite = new Map<number, number>();
  const lier = (a: number, b: number) => suite.set(a, b);
  for (let l = 0; l < h - 1; l++)
    for (let c = 0; c < w - 1; c++) {
      const i = l * w + c;
      const forme = (plein[i] << 3) | (plein[i + 1] << 2) | (plein[i + w + 1] << 1) | plein[i + w];
      if (forme === 0 || forme === 15) continue;
      const haut = 2 * i;
      const bas = 2 * (i + w);
      const gauche = 2 * i + 1;
      const droite = 2 * (i + 1) + 1;
      switch (forme) {
        case 1: lier(gauche, bas); break;
        case 2: lier(bas, droite); break;
        case 3: lier(gauche, droite); break;
        case 4: lier(droite, haut); break;
        case 5: lier(gauche, bas); lier(droite, haut); break;
        case 6: lier(bas, haut); break;
        case 7: lier(gauche, haut); break;
        case 8: lier(haut, gauche); break;
        case 9: lier(haut, bas); break;
        case 10: lier(haut, gauche); lier(bas, droite); break;
        case 11: lier(haut, droite); break;
        case 12: lier(droite, gauche); break;
        case 13: lier(droite, bas); break;
        case 14: lier(bas, gauche); break;
      }
    }
  const place = (cote: number): Point => {
    const i = cote >> 1;
    const c = (i % w) - BORD + 0.5;
    const l = Math.floor(i / w) - BORD + 0.5;
    return cote % 2 === 0 ? [(c + 0.5) * CASE, l * CASE] : [c * CASE, (l + 0.5) * CASE];
  };
  const sortie: Point[][] = [];
  for (const depart of [...suite.keys()]) {
    const boucle: Point[] = [];
    for (let a = depart, b = suite.get(a); b !== undefined; a = b, b = suite.get(a)) {
      suite.delete(a);
      boucle.push(place(a));
    }
    // Quelques cases toutes seules : du bruit, pas un couloir.
    if (boucle.length >= bruit) sortie.push(adoucir(adoucir(alleger(boucle))));
  }
  return sortie;
}

/** Garde un point sur deux là où le bord fait des marches : les lignes droites le restent, les escaliers se fondent. */
function alleger(p: Point[]): Point[] {
  const n = p.length;
  return p.map(([x, y], i) => {
    const [ax, ay] = p[(i + n - 1) % n];
    const [bx, by] = p[(i + 1) % n];
    return [(ax + 2 * x + bx) / 4, (ay + 2 * y + by) / 4] as Point;
  }).filter((_, i) => i % 2 === 0);
}

/** Coupe les coins (Chaikin). */
function adoucir(p: Point[]): Point[] {
  const sortie: Point[] = [];
  for (let i = 0; i < p.length; i++) {
    const [ax, ay] = p[i];
    const [bx, by] = p[(i + 1) % p.length];
    sortie.push([ax * 0.75 + bx * 0.25, ay * 0.75 + by * 0.25], [ax * 0.25 + bx * 0.75, ay * 0.25 + by * 0.75]);
  }
  return sortie;
}

function chemin(liste: Point[][]): Path2D {
  const c = new Path2D();
  for (const b of liste) {
    b.forEach(([x, y], i) => (i === 0 ? c.moveTo(x, y) : c.lineTo(x, y)));
    c.closePath();
  }
  return c;
}

export interface Dessin {
  /** Vu par au moins un Superviseur, puis de plus en plus sûrement. */
  vus: Path2D[];
  /** Personne ne voit. */
  libres: Path2D;
}

/** Les paliers de chance (%) où la teinte se renforce. */
const PALIERS = [0, 20, 35, 55];

/** `bruit` : le tour, en cases, sous lequel une tache n'est pas dessinée ; plus la carte est petite, plus il est grand. */
export function dessiner(cases: Uint8Array, bruit = 10): Dessin {
  return {
    vus: PALIERS.map((p) => chemin(boucles(cases, (v) => v !== HORS && v > p, bruit))),
    libres: chemin(boucles(cases, (v) => v === 0, bruit)),
  };
}

/** Celui qui se cache voit le danger en rouge et ses couloirs en vert ; celui qui garde voit ses trous en ambre. */
export type Regard = 'raider' | 'support';
interface Teinte {
  fond: string;
  hachure: string;
  bord: string;
}
/** Les hachures vont à ce qui menace : les zones vues du Raider, les angles morts du Support ; elles se lisent sans les couleurs. */
const TEINTES: Record<Regard, { vu: Teinte; libre: Teinte }> = {
  raider: {
    vu: { fond: 'rgba(58, 2, 16, 0.27)', hachure: 'rgba(255, 104, 96, 0.34)', bord: '' },
    libre: { fond: 'rgba(60, 235, 160, 0.16)', hachure: '', bord: '#62ffb4' },
  },
  support: {
    vu: { fond: 'rgba(48, 176, 255, 0.10)', hachure: '', bord: '' },
    libre: { fond: 'rgba(40, 14, 0, 0.30)', hachure: 'rgba(255, 178, 66, 0.5)', bord: '#ffb84d' },
  },
};

const motifs = new Map<string, HTMLCanvasElement>();
/** Des hachures fines, de la même taille à tous les zooms. */
function motif(couleur: string, finesse: number): HTMLCanvasElement {
  const cle = `${couleur}|${finesse}`;
  const deja = motifs.get(cle);
  if (deja) return deja;
  const cote = Math.round(9 * finesse);
  const carre = document.createElement('canvas');
  carre.width = carre.height = cote;
  const c = carre.getContext('2d');
  if (c) {
    c.strokeStyle = couleur;
    c.lineWidth = finesse;
    for (const k of [-1, 0, 1]) {
      c.beginPath();
      c.moveTo(k * cote - 1, cote + 1);
      c.lineTo((k + 1) * cote + 1, -1);
      c.stroke();
    }
  }
  motifs.set(cle, carre);
  return carre;
}

/** Le champ d'un détecteur : ce qu'il montre s'arrête à ce cercle. */
export interface Champ {
  point: Point;
  rayon: number;
}

/**
 * Pose le dessin sur une copie de la carte dont le coin est en (x, y) et la taille (tw, th), en px de l'écran. `finesse` : px de
 * la toile par px de l'écran. `champs` : seulement dans ces cercles (la planète entière sans eux).
 */
export function poserVeille(ctx: CanvasRenderingContext2D, dessin: Dessin, regard: Regard, x: number, y: number, tw: number, th: number, finesse: number, champs: Champ[] | null = null): void {
  if (champs?.length === 0) return;
  const t = TEINTES[regard];
  const k = (tw * finesse) / (COLONNES * CASE);
  const [largeur, hauteur] = [COLONNES * CASE, LIGNES * CASE];
  ctx.save();
  ctx.beginPath();
  ctx.rect(x, y, tw, th);
  ctx.clip();
  ctx.setTransform(k, 0, 0, k, x * finesse, y * finesse);
  let cercles: Path2D | null = null;
  if (champs) {
    cercles = new Path2D();
    // La carte boucle : un cercle qui dépasse d'un bord rentre par l'autre.
    for (const { point, rayon } of champs)
      for (const dx of [-largeur, 0, largeur])
        for (const dy of [-hauteur, 0, hauteur]) {
          const [cx, cy] = [point[0] + dx, point[1] + dy];
          if (cx + rayon < 0 || cx - rayon > largeur || cy + rayon < 0 || cy - rayon > hauteur) continue;
          cercles.moveTo(cx + rayon, cy);
          cercles.arc(cx, cy, rayon, 0, 2 * Math.PI);
        }
    ctx.save();
    ctx.clip(cercles);
  }
  const remplir = (chemin: Path2D, teinte: Teinte, plus: Path2D[] = []) => {
    ctx.fillStyle = teinte.fond;
    for (const c of [chemin, ...plus]) ctx.fill(c);
    if (!teinte.hachure) return;
    const m = ctx.createPattern(motif(teinte.hachure, finesse), 'repeat');
    if (!m) return;
    // Le motif garde la taille de l'écran, et reste collé à la carte.
    m.setTransform(new DOMMatrix([1 / k, 0, 0, 1 / k, 0, 0]));
    ctx.fillStyle = m;
    ctx.fill(chemin);
  };
  const border = (chemin: Path2D, couleur: string, px: number) => {
    ctx.lineJoin = 'round';
    ctx.lineWidth = (px * finesse) / k;
    ctx.strokeStyle = couleur;
    ctx.stroke(chemin);
  };
  remplir(dessin.libres, t.libre);
  remplir(dessin.vus[0], t.vu, dessin.vus.slice(1));
  for (const [chemin, teinte] of [[dessin.vus[0], t.vu], [dessin.libres, t.libre]] as const) {
    if (!teinte.bord) continue;
    // Un liseré sombre sous le trait clair : il se lit sur le sable comme sur l'eau.
    border(chemin, 'rgba(2, 8, 18, 0.45)', 4);
    border(chemin, teinte.bord, 1.75);
  }
  if (cercles) {
    ctx.restore();
    ctx.setLineDash([(8 * finesse) / k, (6 * finesse) / k]);
    border(cercles, 'rgba(2, 8, 18, 0.5)', 4);
    border(cercles, '#43d1ff', 1.75);
  }
  ctx.restore();
}
