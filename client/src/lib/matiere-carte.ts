// D1750 (vue Surface vivante) : où sont l'eau, la forêt et le mucus d'une planète (matiere.worker.ts), et de quoi est faite sa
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
  const adresses = [adresseFond(planete, 'eau', etat), adresseFond(planete, 'foret', saison), adresseFond(planete, 'mucus', saison)].map((a) =>
    a === null ? null : new URL(a, location.href).href,
  );
  const w = adresses.some((a) => a !== null) ? lancer() : null;
  if (w === null) return Promise.resolve(null);
  numero += 1;
  const id = numero;
  return new Promise((rendre) => {
    attentes.set(id, (donnees) => rendre(donnees === null ? null : { cle: `${planete}/${etat}/${largeur}`, donnees, largeur, hauteur }));
    w.postMessage({ id, eau: adresses[0], foret: adresses[1], mucus: adresses[2], largeur, hauteur, uParPoint: 4800 / largeur, riveU: RIVE_U });
  });
}
