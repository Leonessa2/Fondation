// D1157 : les infrastructures de la carte (mines, raffineries pétrolières, usines de munitions, habitations) : leurs noms
// et leurs images. Les images sont celles du jeu en attendant des illustrations propres (Q-K252).
import textes from '../textes/fr.json';
import imageMine from '../images/obj_minerai_brut.jpg';
import imageMunitions from '../images/obj_munitions.jpg';
import imageBarrage from '../images/obj_eau.jpg';
import { BANNIERES, IMAGES } from './images';

const t = textes.jeu.infra;

/** L'image de chaque sorte d'infrastructure. */
export const IMAGES_INFRA: Record<string, string> = {
  mine: imageMine,
  raffinerie: BANNIERES.raffinerie ?? imageMine,
  usine_munitions: imageMunitions,
  habitation: IMAGES.metropole,
  // D1402 : l'Arsenal (l'image des munitions en attendant la sienne).
  arsenal: imageMunitions,
  // D1458 : un barrage (l'eau qu'il retient, en attendant son illustration).
  barrage: imageBarrage,
};

/** Le nom d'une infrastructure (son identifiant, à défaut). */
export function nomInfra(id: string): string {
  return (t.noms as Record<string, string>)[id] ?? id;
}

/** Le nom d'une sorte d'infrastructure. */
export function nomSorteInfra(sorte: string): string {
  return (t.sortes as Record<string, string>)[sorte] ?? sorte;
}

/** Le nom d'un atelier de la Capitale. */
export function nomAtelier(id: string): string {
  return (t.ateliers as Record<string, string>)[id] ?? id;
}
