// D1157 : les infrastructures de la carte (mines, raffineries pétrolières, usines de munitions, habitations) : leurs noms
// et leurs images (D1587 : chacune la sienne, sources dans docs/IMAGES.md).
import textes from '../textes/fr.json';
import arsenal from '../images/infra_arsenal.webp';
import barrage from '../images/infra_barrage.webp';
import barrage2 from '../images/infra_barrage_2.webp';
import barrage3 from '../images/infra_barrage_3.jpg';
import mineFerrifere from '../images/infra_mine_ferrifere.webp';
import mineLegere from '../images/infra_mine_legere.webp';
import minePrecieuse from '../images/infra_mine_precieuse.jpg';
import raffinerie from '../images/infra_raffinerie.webp';
import residenceCapitale from '../images/infra_residence_capitale.webp';
import residenceFaubourgs from '../images/infra_residence_faubourgs.webp';
import residencePort from '../images/infra_residence_port.webp';
import usineMunitions from '../images/infra_usine_munitions.webp';

const t = textes.jeu.infra;

/** L'image de chaque sorte d'infrastructure. */
export const IMAGES_INFRA: Record<string, string> = {
  mine: mineFerrifere,
  raffinerie,
  usine_munitions: usineMunitions,
  habitation: residenceCapitale,
  arsenal,
  barrage,
};

/** D1587 : celles dont la sorte revient ont chacune leur image. */
const PROPRES: Record<string, string> = {
  barrage_2: barrage2,
  barrage_3: barrage3,
  mine_legere: mineLegere,
  mine_precieuse: minePrecieuse,
  habitations_faubourgs: residenceFaubourgs,
  habitations_sud: residencePort,
};

/** L'image d'une infrastructure : la sienne, sinon celle de sa sorte. */
export function imageInfra(id: string, sorte: string): string | undefined {
  return PROPRES[id] ?? IMAGES_INFRA[sorte];
}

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
