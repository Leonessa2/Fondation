// Les bâtiments de la Capitale (D77, D628, D697, D698, D699, D801), dans l'ordre de la maquette, et leur famille.
// `vers` : ceux qui s'ouvrent déjà. Images : celles déjà dans le jeu, provisoires.
import { BANNIERES, IMAGES } from '../../lib/images';

export type Institution = { id: string; famille: string; image: string | undefined; vers?: string };

export const INSTITUTIONS: Institution[] = [
  { id: 'chambre', famille: 'commerce', image: IMAGES.metropole, vers: '/capitale/chambre' },
  // D839 : les commandes du lundi sont passées par la Capitale.
  { id: 'commandes', famille: 'commerce', image: BANNIERES.quai, vers: '/capitale/commandes' },
  { id: 'parlement', famille: 'gouvernement', image: IMAGES.capitale, vers: '/capitale/parlement' },
  { id: 'decrets', famille: 'gouvernement', image: BANNIERES.commandement, vers: '/capitale/decrets' },
  { id: 'chantiers', famille: 'planete', image: BANNIERES.chantier, vers: '/capitale/chantiers' },
  { id: 'reseaux', famille: 'services', image: BANNIERES.centrale, vers: '/capitale/reseaux' },
  // D855 : la Fonderie, le Recycleur et les bâtiments de ligue en kit.
  { id: 'office', famille: 'services', image: BANNIERES.fonderie, vers: '/capitale/office' },
  { id: 'effort', famille: 'planete', image: BANNIERES.perimetre, vers: '/capitale/effort' },
  { id: 'classements', famille: 'gouvernement', image: BANNIERES.spatioport, vers: '/capitale/classements' },
];
