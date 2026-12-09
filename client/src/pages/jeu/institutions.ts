// Les bâtiments de la Capitale (D77, D628, D697, D698, D699, D801, D855), dans l'ordre de la maquette V5
// (D742) : les huit institutions de la maquette, puis l'Office des bâtiments. `vers` : ceux qui s'ouvrent.
// Images : celles déjà dans le jeu, et les illustrations sci-fi libres de D746 (s_*, docs/IMAGES.md).
import { BANNIERES, IMAGES } from '../../lib/images';
import sEffort from '../../images/s_effort.jpg';
import sRegie from '../../images/s_regie.jpg';

export type Institution = { id: string; famille: string; image: string | undefined; vers?: string };

export const INSTITUTIONS: Institution[] = [
  { id: 'chambre', famille: 'commerce', image: IMAGES.metropole, vers: '/capitale/chambre' },
  // D839 : les commandes sont passées par la Capitale ; D750 : une commande par jour.
  { id: 'commandes', famille: 'commerce', image: BANNIERES.quai, vers: '/capitale/commandes' },
  { id: 'parlement', famille: 'gouvernement', image: IMAGES.capitale, vers: '/capitale/parlement' },
  { id: 'decrets', famille: 'gouvernement', image: BANNIERES.commandement, vers: '/capitale/decrets' },
  { id: 'chantiers', famille: 'planete', image: BANNIERES.chantier, vers: '/capitale/chantiers' },
  { id: 'reseaux', famille: 'services', image: sRegie, vers: '/capitale/reseaux' },
  // D864 : les usines qui produisent l'électricité, l'eau, le gaz, les munitions et le carburant du front.
  { id: 'usines', famille: 'services', image: BANNIERES.centrale, vers: '/capitale/usines' },
  // D749 : la guerre des drapeaux, une par saison.
  { id: 'effort', famille: 'planete', image: sEffort, vers: '/capitale/effort' },
  { id: 'classements', famille: 'gouvernement', image: BANNIERES.spatioport, vers: '/capitale/classements' },
  // D855 : la Fonderie, le Recycleur et les bâtiments de ligue en kit (après les huit de la maquette V5).
  { id: 'office', famille: 'services', image: BANNIERES.fonderie, vers: '/capitale/office' },
];

/**
 * Une échéance en heure réelle, en compte à rebours (D746, règle 49) : « 52 min », « 17 h 36 »,
 * « 1 j 4 h », « 3 jours ». Le mot « dans » est dans la phrase qui l'emploie.
 */
export function echeance(secondes: number): string {
  const minutes = Math.max(1, Math.ceil(Math.max(0, secondes) / 60));
  if (minutes < 60) return `${minutes} min`;
  const heures = Math.floor(minutes / 60);
  if (heures < 24) {
    const reste = minutes % 60;
    return reste === 0 ? `${heures} h` : `${heures} h ${String(reste).padStart(2, '0')}`;
  }
  const jours = Math.floor(heures / 24);
  const h = heures % 24;
  return h === 0 ? `${jours} jour${jours > 1 ? 's' : ''}` : `${jours} j ${h} h`;
}
