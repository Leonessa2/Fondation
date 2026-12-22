// Les bâtiments de la Capitale (D77, D628, D697, D698, D699, D801, D855), rangés en menus (D984, I20 de Preda) :
// Services, Service consultatif, Politique, puis les bâtiments qui la composent (ses usines). `vers` : ceux qui
// s'ouvrent. Images : celles déjà dans le jeu, et les illustrations sci-fi libres de D746 (s_*, docs/IMAGES.md).
import { BANNIERES, IMAGES } from '../../lib/images';
import hAvis from '../../images/h_avis.jpg';
import hPreums from '../../images/h_preums.jpg';
import sEffort from '../../images/s_effort.jpg';
import sRegie from '../../images/s_regie.jpg';

export type Section = 'services' | 'consultatif' | 'politique' | 'batiments';
export type Institution = { id: string; section: Section; image: string | undefined; vers?: string };

export const SECTIONS: Section[] = ['services', 'consultatif', 'politique', 'batiments'];

export const INSTITUTIONS: Institution[] = [
  // Services : les ligues (Chambre de Commerce), les prêts, les réseaux, les chantiers de la planète.
  { id: 'chambre', section: 'services', image: IMAGES.metropole, vers: '/capitale/chambre' },
  // D985 : Floresance, les prêts (et le prêt de départ de la prise en main).
  { id: 'floresance', section: 'services', image: BANNIERES.commandement, vers: '/capitale/floresance' },
  // D987 : le bureau de change (les TX de chaque planète contre le Px).
  { id: 'change', section: 'services', image: BANNIERES.quai, vers: '/capitale/change' },
  { id: 'reseaux', section: 'services', image: sRegie, vers: '/capitale/reseaux' },
  { id: 'chantiers', section: 'services', image: BANNIERES.chantier, vers: '/capitale/chantiers' },
  // Service consultatif. D984 : Preum's regroupe les missions et la commande du jour de la Capitale (D839) ; l'Avis
  // de recherche (D602, D673) quitte la Métropole ; l'EDG (ex-Effort de guerre, D749) regroupe les compétitions.
  { id: 'preums', section: 'consultatif', image: hPreums, vers: '/capitale/preums' },
  // D1525 : les épreuves de montage de l'Ordre des Bénédictrices (le mini-jeu de la Façonneuse, ouvert à tous).
  { id: 'epreuves', section: 'consultatif', image: BANNIERES.faconneuse, vers: '/capitale/epreuves' },
  { id: 'classements', section: 'consultatif', image: BANNIERES.spatioport, vers: '/capitale/classements' },
  { id: 'avis', section: 'consultatif', image: hAvis, vers: '/capitale/avis' },
  { id: 'effort', section: 'consultatif', image: sEffort, vers: '/capitale/effort' },
  // Politique.
  { id: 'parlement', section: 'politique', image: IMAGES.capitale, vers: '/capitale/parlement' },
  { id: 'decrets', section: 'politique', image: BANNIERES.commandement, vers: '/capitale/decrets' },
  // D864 : les usines qui produisent l'électricité, l'eau, le gaz, les munitions et le carburant du front.
  { id: 'usines', section: 'batiments', image: BANNIERES.centrale, vers: '/capitale/usines' },
];

/**
 * D984, D985 : pendant la prise en main, seuls Preum's et Floresance ouvrent (l'IA y envoie le joueur à l'étape des
 * annonces : le prêt de départ, puis les missions). D1419 : plus la Régie ; on s'abonne une fois libre.
 */
export function ouverteAuTuto(id: string): boolean {
  return id === 'preums' || id === 'floresance';
}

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
