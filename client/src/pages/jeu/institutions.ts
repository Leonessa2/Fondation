// Les bâtiments de la Capitale (D77, D628, D697, D698, D699, D801, D855), rangés en menus (D984, I20 de Preda) :
// Services, Service consultatif, Politique, puis les bâtiments qui la composent (ses usines). `vers` : ceux qui
// s'ouvrent. Images : celles déjà dans le jeu, et les illustrations sci-fi libres de D746 (s_*, docs/IMAGES.md).
import { BANNIERES, IMAGES } from '../../lib/images';
import hAvis from '../../images/h_avis.webp';
import hPreums from '../../images/h_preums.webp';
import sEffort from '../../images/s_effort.webp';
import sRegie from '../../images/s_regie.webp';
import { CHEMIN_COMPOSANTS } from '../../lib/ecrans';
import { SIGNES_ENSEIGNES } from '../../lib/enseignes';
import type { Dessin } from '../../lib/icones';

export type Section = 'services' | 'consultatif' | 'politique' | 'batiments';
/** `petite` : la vignette de sa carte (D1905) ; aucune : la même image. */
export type Institution = { id: string; section: Section; image: string | undefined; petite?: string; vers?: string };

export const SECTIONS: Section[] = ['services', 'consultatif', 'politique', 'batiments'];

export const INSTITUTIONS: Institution[] = [
  // Services : les ligues (Chambre de Commerce), les prêts, les réseaux, les chantiers de la planète.
  { id: 'chambre', section: 'services', image: IMAGES.metropole, petite: 'metropole', vers: '/capitale/chambre' },
  // D985 : Floresance, les prêts (et le prêt de départ de la prise en main).
  { id: 'floresance', section: 'services', image: BANNIERES.commandement, vers: '/capitale/floresance' },
  // D987 : le bureau de change (les TX de chaque planète contre le Px).
  { id: 'change', section: 'services', image: BANNIERES.quai, vers: '/capitale/change' },
  { id: 'reseaux', section: 'services', image: sRegie, petite: 's_regie', vers: '/capitale/reseaux' },
  { id: 'chantiers', section: 'services', image: BANNIERES.chantier, vers: '/capitale/chantiers' },
  // Service consultatif. D984 : Preum's regroupe les missions et la commande du jour de la Capitale (D839) ; l'Avis
  // de recherche (D602, D673) quitte la Métropole ; l'EDG (ex-Effort de guerre, D749) regroupe les compétitions : les épreuves
  // de ligue de la semaine et la guerre des drapeaux (D1550).
  { id: 'preums', section: 'consultatif', image: hPreums, petite: 'h_preums', vers: '/capitale/preums' },
  { id: 'classements', section: 'consultatif', image: BANNIERES.spatioport, petite: 'ban_spatioport', vers: '/capitale/classements' },
  { id: 'avis', section: 'consultatif', image: hAvis, petite: 'h_avis', vers: '/capitale/avis' },
  { id: 'effort', section: 'consultatif', image: sEffort, petite: 's_effort', vers: '/capitale/operation' },
  // Politique.
  { id: 'parlement', section: 'politique', image: IMAGES.capitale, vers: '/capitale/parlement' },
  { id: 'decrets', section: 'politique', image: BANNIERES.commandement, vers: '/capitale/decrets' },
  // D864, D1163 : ses bâtiments (électricité, eau, gaz, ateliers du front). Sur l'accueil, l'onglet Composants y mène déjà.
  { id: 'usines', section: 'batiments', image: BANNIERES.centrale, petite: 'ban_centrale', vers: CHEMIN_COMPOSANTS },
];

/** D1568 (Preda, 23/12) : le symbole de couleur de chaque institution, à côté de son nom (menu rapide, cartes), comme les
 *  enseignes de la Métropole. Douze couleurs assez éloignées pour se distinguer d'un coup d'œil. */
export const SIGNES_INSTITUTIONS: Record<string, Dessin> = {
  chambre: { trace: SIGNES_ENSEIGNES.chambre, couleur: '#f0b429' },
  floresance: { trace: 'M12 21v-9 M12 13C7 13 4.5 10.5 4.5 5.5 9.5 5.5 12 8 12 13z M12 15c0-4.5 2.5-7 7.5-7 0 4.5-2.5 7-7.5 7z', couleur: '#5fe0a0' },
  change: { trace: 'M4 8h15 M15 4l4 4-4 4 M20 16H5 M9 12l-4 4 4 4', couleur: '#43d1ff' },
  reseaux: { trace: 'M9 3v5 M15 3v5 M6 8h12v3a6 6 0 0 1-12 0z M12 17v4.5', couleur: '#c8f04a' },
  chantiers: { trace: 'M7 21V3.5 M3.5 21h7 M3 7.5h18 M7 3.5l7 4 M17 7.5V12 M14.5 12h5v4.5h-5z', couleur: '#ff8a3d' },
  preums: { trace: SIGNES_ENSEIGNES.preums, couleur: '#b48cff' },
  classements: { trace: 'M3 21v-6h6 M9 21V8h6v13 M15 12h6v9 M2 21h20 M12 2.5v2.5', couleur: '#dfe8f5' },
  avis: { trace: SIGNES_ENSEIGNES.avis, couleur: '#ff5a5f' },
  effort: { trace: 'M5 21.5V3.5 M5 4.5c5-2 8 2 14 0v9c-6 2-9-2-14 0', couleur: '#ff7ad0' },
  parlement: { trace: 'M3 9l9-5.5L21 9z M6 9v9 M10 9v9 M14 9v9 M18 9v9 M3 20.5h18', couleur: '#6f9dff' },
  decrets: { trace: 'M6 3h9l4 4v14H6z M15 3v4h4 M9.5 11h6 M9.5 14.5h6 M9.5 18h3.5', couleur: '#e9dcb0' },
  usines: { trace: 'M3 21V11l6 4v-4l6 4V4h3.5l2.5 17z M7 18h.01 M12 18h.01', couleur: '#d99a6c' },
};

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
