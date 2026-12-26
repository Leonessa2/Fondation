// D1750 (vue Surface vivante) : où sont l'eau et le mucus d'une planète (matiere.worker.ts), et de quoi est faite sa
// mer. Le moteur du terrain (terrain-gl.ts) s'en sert pour animer chaque matière à sa façon.

import { adresseFond, etatEau } from './tuiles';
import type { Maree } from '../types/Maree';
import type { Saison } from '../types/Saison';

/** La distance au rivage la plus longue que la carte des matières retient, en unités. */
export const RIVE_U = 60;

export interface Matiere {
  cle: string;
  donnees: Uint8Array;
  largeur: number;
  hauteur: number;
}

/** De quoi est faite la mer : de l'eau, sauf sur Aliare (sable mouvant), Méride (lave) et Lazuria (boue croûtée). */
export type Mer = 'eau' | 'sable' | 'lave' | 'boue';
const MERS: Record<string, Mer> = { aliare: 'sable', meride: 'lave', lazuria: 'boue' };
export const merDe = (planete: string): Mer => MERS[planete] ?? 'eau';

/** Le ciel d'une planète : la couleur de ses nuages (de 0 à 1) et leur part du ciel. */
export interface Ciel {
  nuages: [number, number, number];
  part: number;
}
const CIELS: Record<string, Ciel> = {
  aliare: { nuages: [0.93, 0.78, 0.6], part: 0.7 },
  celean: { nuages: [0.93, 0.97, 1], part: 1.1 },
  aurele: { nuages: [0.86, 0.84, 0.8], part: 1 },
  lazuria: { nuages: [0.93, 0.87, 0.76], part: 0.8 },
  meride: { nuages: [0.46, 0.38, 0.34], part: 0.9 },
  ossane: { nuages: [0.78, 0.76, 0.84], part: 1.1 },
  thalys: { nuages: [0.88, 0.86, 1], part: 1 },
  veyra: { nuages: [1, 0.92, 0.9], part: 0.9 },
};
export const cielDe = (planete: string): Ciel => CIELS[planete] ?? { nuages: [0.95, 0.97, 1], part: 1 };

/** D1756 : les couleurs des marais, celles de l'outil des cartes (rendu12.py) : la vase, les herbes, les mares. */
export type Bourbe = readonly [vase: readonly number[], herbes: readonly number[], mares: readonly number[]];
export const BOURBES: Record<string, Bourbe> = {
  teide: [[84, 84, 58], [98, 116, 58], [40, 82, 88]],
  celean: [[84, 96, 92], [98, 118, 108], [50, 100, 124]],
  jademe: [[80, 110, 60], [110, 150, 60], [50, 110, 110]],
  naesepe: [[82, 76, 44], [110, 108, 50], [36, 112, 96]],
  thalys: [[104, 96, 140], [130, 126, 170], [60, 44, 120]],
  veyra: [[96, 60, 60], [130, 60, 60], [92, 44, 72]],
  meride: [[60, 32, 24], [90, 42, 26], [196, 62, 12]],
  ossane: [[70, 68, 76], [96, 94, 104], [30, 28, 40]],
  aurele: [[38, 35, 33], [122, 98, 38], [18, 50, 86]],
  lazuria: [[48, 72, 128], [70, 118, 200], [186, 102, 20]],
  opaline: [[118, 160, 142], [136, 204, 168], [104, 160, 192]],
};

let travailleur: Worker | null | undefined;
let numero = 0;
const attentes = new Map<number, (d: Uint8Array | null) => void>();

function lancer(): Worker | null {
  if (travailleur !== undefined) return travailleur;
  try {
    if (typeof Worker === 'undefined' || typeof OffscreenCanvas === 'undefined') throw new Error('non pris en charge');
    const w = new Worker(new URL('./matiere.worker.ts', import.meta.url), { type: 'module' });
    w.onmessage = (e: MessageEvent<{ id: number; donnees?: Uint8Array }>) => {
      attentes.get(e.data.id)?.(e.data.donnees ?? null);
      attentes.delete(e.data.id);
    };
    w.onerror = () => {
      for (const rendre of attentes.values()) rendre(null);
      attentes.clear();
      travailleur = null;
    };
    travailleur = w;
  } catch {
    travailleur = null;
  }
  return travailleur;
}

/** La carte des matières de cette planète, à cette saison et cette marée ; nulle si le navigateur ou le serveur ne peut pas. */
export function chargerMatiere(planete: string, saison: Saison, maree: Maree, fine: boolean): Promise<Matiere | null> {
  const [largeur, hauteur] = fine ? [2400, 1500] : [1600, 1000];
  const etat = etatEau(saison, maree);
  const adresses = [adresseFond(planete, 'eau', etat), adresseFond(planete, 'mucus', saison)].map((a) =>
    a === null ? null : new URL(a, location.href).href,
  );
  const w = adresses.some((a) => a !== null) ? lancer() : null;
  if (w === null) return Promise.resolve(null);
  numero += 1;
  const id = numero;
  return new Promise((rendre) => {
    attentes.set(id, (donnees) => rendre(donnees === null ? null : { cle: `${planete}/${etat}/${largeur}`, donnees, largeur, hauteur }));
    w.postMessage({ id, eau: adresses[0], mucus: adresses[1], largeur, hauteur, uParPoint: 4800 / largeur, riveU: RIVE_U });
  });
}
