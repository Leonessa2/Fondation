// Icônes (tracés SVG 24 × 24) et couleurs des bâtiments, équipements et combustibles.
// Source : le banc d'essai publié de la Centrale (maquettes/centrale-en-jeu), charte du projet.

import type { Combustible } from '../types/Combustible';
import type { IdBatiment } from '../types/IdBatiment';
import type { Outil } from '../types/Outil';
import type { Piece } from '../types/Piece';

export type Dessin = { trace: string; couleur: string };

export const BATIMENTS: Record<IdBatiment, Dessin> = {
  commandement: { trace: 'M12 2v4 M8 6h8l-1 6H9z M9 12l-2 10h10l-2-10 M5 22h14', couleur: '#43d1ff' },
  centrale: { trace: 'M13 2L4 14h7l-1 8 9-12h-7z', couleur: '#ffb547' },
  tour_drones: {
    trace:
      'M12 10a2 2 0 1 0 0 4 2 2 0 1 0 0-4 M5 5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 1 0 0-5 M19 5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 1 0 0-5 M7 8l3 3 M17 8l-3 3',
    couleur: '#ffd28a',
  },
  entrepot: { trace: 'M3 9l9-5 9 5v11H3z M7 20v-7h10v7', couleur: '#ff5f9e' },
  quai: { trace: 'M4 21V5h10 M4 5l4-3 M14 5v4 M12 9h4v3h-4z M2 21h20', couleur: '#3fd6c8' },
  spatioport: { trace: 'M12 2c4 3 5 8 4 13H8C7 10 8 5 12 2z M8 15l-3 4h4 M16 15l3 4h-4', couleur: '#5fe0a0' },
  // D1790 : l'Excavation en jaune de chantier (son orange se confondait avec la Fonderie), le Recycleur en vert franc (avec
  // le Spatioport), la Cuisine en bleu.
  foreuse: { trace: 'M9 2h6v5H9z M8 7h8l-2 6h-4z M10 13l2 9 2-9', couleur: '#ffe14a' },
  raffinerie: { trace: 'M3 4h18l-7 8v6l-4 2v-8z', couleur: '#c9a0ff' },
  fonderie: {
    trace: 'M12 2c1 4 6 6 6 12a6 6 0 0 1-12 0c0-3 2-5 3-7 0 3 2 4 3 4 0-3-1-6 0-9z',
    couleur: '#ff6a3d',
  },
  faconneuse: { trace: 'M4 3h16v4H4z M10 7v6 M14 7v6 M6 13h12v3H6z M3 21h18', couleur: '#b6c3d2' },
  chantier: { trace: 'M6 3h9l3 3v15H6z M9 10h6 M9 14h4', couleur: '#ff8fc8' },
  // D1333 : la Caserne (un casque), le Radar (une parabole), la Gare (des rails), le Lance-missiles (une ogive).
  caserne: { trace: 'M4 15a8 8 0 0 1 16 0v2H4z M12 7v-3 M3 19h18', couleur: '#c7a26b' },
  radar: { trace: 'M5 19l4-4 M4 12a8 8 0 0 0 8 8z M12 4a8 8 0 0 1 8 8 M12 8a4 4 0 0 1 4 4', couleur: '#7fe0c0' },
  gare: { trace: 'M8 3l-3 18 M16 3l3 18 M7 8h10 M6.3 13h11.4 M5.6 18h12.8', couleur: '#b0b8ff' },
  cuisine: { trace: 'M4 11h16v5a4 4 0 0 1-4 4H8a4 4 0 0 1-4-4z M2 11h20 M8 7c0-1.2 1.2-1.2 1.2-2.4 M12 7c0-1.2 1.2-1.2 1.2-2.4 M16 7c0-1.2 1.2-1.2 1.2-2.4', couleur: '#6f8cff' },
  lance_missiles: { trace: 'M12 2c2 2 3 5 3 9v6H9v-6c0-4 1-7 3-9z M9 14l-3 4v3l3-2 M15 14l3 4v3l-3-2', couleur: '#ff8a6b' },
  // D1332 : le Labo, une fiole.
  labo: { trace: 'M9 3h6 M10 3v6l-5 9a2 2 0 0 0 2 3h10a2 2 0 0 0 2-3l-5-9V3 M7.5 15h9', couleur: '#8fd3ff' },
  // D979 : l'Atelier des véhicules (une clé plate).
  // D983 : la Bourse des Traders (une courbe qui monte).
  // D1149 : l'icône de l'Assembleuse de la maquette d'ingénierie (ICONES_B.a).
  assembleuse: { trace: 'M3 21h18 M6 21v-5h12v5 M12 16v-6 M12 10 8 6 M8 6 5 8 M12 10h5v3', couleur: '#b6c3d2' },
  // D1142 : l'icône du Constructeur de la maquette d'ingénierie (ICONES_B.c).
  constructeur: { trace: 'M3 17h18 M5 17v-5h14v5 M8 12V9h8v3 M7 20a1.6 1.6 0 1 0 0-.1 M17 20a1.6 1.6 0 1 0 0-.1', couleur: '#b6c3d2' },
  bourse: { trace: 'M3 20h18M4 16l5-5 4 3 7-8M15 6h5v5', couleur: '#5be49b' },
  atelier_vehicules: { trace: 'M14 4a4 4 0 0 0-3.8 5.2L4 15.4V20h4.6l6.2-6.2A4 4 0 0 0 20 10l-2.5 2.5-3-3L17 7a4 4 0 0 0-3-3z', couleur: '#ffb347' },
  fusionneur: { trace: 'M4 5h6v6H4z M4 13h6v6H4z M14 9h6v6h-6z M10 8h2v8h-2 M12 12h2', couleur: '#e2c3ff' },
  recycleur: { trace: 'M7 19l-4-7 4-7 M17 5l4 7-4 7 M7 5h10 M7 19h10', couleur: '#7ccf3a' },
  perimetre: { trace: 'M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z', couleur: '#ff4d5e' },
};

export const PIECES: Record<Piece, Dessin> = {
  pompe: { trace: 'M12 3c3 4 6 7 6 11a6 6 0 0 1-12 0c0-4 3-7 6-11z M9 15a3 3 0 0 0 3 3', couleur: '#4aa8ff' },
  chaudiere: {
    trace: 'M12 2c1 4 6 6 6 12a6 6 0 0 1-12 0c0-3 2-5 3-7 0 3 2 4 3 4 0-3-1-6 0-9z',
    couleur: '#ff7a45',
  },
  turbine: {
    trace:
      'M12 10a2 2 0 1 0 0 4 2 2 0 1 0 0-4 M12 10c0-4 1-7 4-7-1 3-2 5-4 7 M14 12c4 0 7 1 7 4-3-1-5-2-7-4 M12 14c0 4-1 7-4 7 1-3 2-5 4-7 M10 12c-4 0-7-1-7-4 3 1 5 2 7 4',
    couleur: '#ffb547',
  },
};

export const COMBUSTIBLES: Record<Combustible, Dessin> = {
  biomasse: { trace: 'M5 19c0-8 6-14 14-14 0 8-6 14-14 14z M5 19l8-8', couleur: '#8fd16a' },
  charbon: { trace: 'M4 15l4-8 7-2 5 6-3 8-9 1z M8 7l3 6 9-2', couleur: '#b6c3d2' },
  gaz: { trace: 'M8 3h8v3H8z M7 6h10v15H7z M10 11h4', couleur: '#7fc8ff' },
  carburant: { trace: 'M6 4h8l4 4v12H6z M9 9h6 M14 4v4h4', couleur: '#ffb547' },
  nucleaire: {
    trace:
      'M12 10a2 2 0 1 0 0 4 2 2 0 1 0 0-4 M12 10L9 4a8 8 0 0 1 6 0z M14 13l6 2a8 8 0 0 1-3 5z M10 13l-6 2a8 8 0 0 0 3 5z',
    couleur: '#c6ff4d',
  },
};

export const OUTILS: Record<Outil, Dessin> = {
  regulateur: { trace: 'M12 3a9 9 0 1 0 9 9 M12 12l5-5 M16 3h5v5', couleur: '#43d1ff' },
  economiseur: { trace: 'M4 20c0-9 7-16 16-16-1 9-7 16-16 16z M4 20l9-9', couleur: '#5fe0a0' },
  refroidisseur: { trace: 'M12 2v20 M4 6l16 12 M20 6L4 18', couleur: '#7fc8ff' },
};

export const OUTIL_VIDE = 'M14 7l3-3 3 3-3 3z M14 7L4 17l3 3 10-10';

/** Couleur d'une génération d'équipement (0 = d'origine … 5 = Gen V). */
export const COULEURS_GENERATION = ['#c9dbef', '#9fdcff', '#5fe0a0', '#ffd25e', '#ff9a5e', '#e2a3ff'];

/** Petit pictogramme d'une catégorie d'objet de l'Entrepôt. */
export const CATEGORIES: Record<string, Dessin> = {
  ressource: { trace: 'M4 15l4-8 7-2 5 6-3 8-9 1z M8 7l3 6 9-2', couleur: '#c9a0ff' },
  roche: { trace: 'M3 17l3-7 5-3 4 2 5-1 1 6-3 4-9 1z M6 10l5 3 4-4 M11 13l1 6', couleur: '#c8915a' },
  /** D1104 : les fruits et légumes des fermes hydroponiques. */
  vivre: { trace: 'M12 8c-4-2-8 0-8 5s3 8 5 8c1 0 2-.5 3-.5s2 .5 3 .5c2 0 5-3 5-8s-4-7-8-5z M12 8c0-2 1-4 3-5', couleur: '#7fd36a' },
  piece: { trace: 'M4 6h16v4H4z M6 10v8h12v-8 M10 14h4', couleur: '#b6c3d2' },
  /** Les machines des lignes (Façonneuse) : un engrenage. */
  ligne: { trace: 'M12 8a4 4 0 1 0 0 8 4 4 0 1 0 0-8 M12 2v4 M12 18v4 M2 12h4 M18 12h4 M5 5l3 3 M16 16l3 3 M19 5l-3 3 M8 16l-3 3', couleur: '#b6c3d2' },
  /** Les modules de bâtiment (D572) : une carte qu'on enfiche. */
  module: { trace: 'M5 3h14v18H5z M8 7h8 M8 11h8 M9 21v-3 M12 21v-3 M15 21v-3', couleur: '#43d1ff' },
  combustible: { trace: 'M12 2c1 4 6 6 6 12a6 6 0 0 1-12 0c0-3 2-5 3-7 0 3 2 4 3 4 0-3-1-6 0-9z', couleur: '#ffb547' },
  equipement: { trace: 'M12 8a4 4 0 1 0 0 8 4 4 0 1 0 0-8 M12 2v4 M12 18v4 M2 12h4 M18 12h4', couleur: '#4aa8ff' },
  robot: { trace: 'M7 8h10v9H7z M12 4v4 M9 12h.01 M15 12h.01 M5 12H3 M21 12h-2 M9 17v3 M15 17v3', couleur: '#e0803a' },
  /** D1652 : les châssis et les équipements du mécha. */
  mecha: { trace: 'M8 4h8v7H8z M10 7h4 M8 6H5v7 M16 6h3v7 M10 11l-2 5v4H6 M14 11l2 5v4h2', couleur: '#e0803a' },
  baie: { trace: 'M5 3h14v18H5z M8 7h8 M8 11h8 M8 15h8', couleur: '#43d1ff' },
  personnel: { trace: 'M12 4a3 3 0 1 0 0 6 3 3 0 1 0 0-6 M5 21c0-4 3-7 7-7s7 3 7 7', couleur: '#5fe0a0' },
  equipage: { trace: 'M12 4a3 3 0 1 0 0 6 3 3 0 1 0 0-6 M5 21c0-4 3-7 7-7s7 3 7 7', couleur: '#5fe0a0' },
  defense: { trace: 'M4 20h12 M6 20l2-7h4l2 7 M6 13a4 4 0 018-1l7-4 M10 9V6', couleur: '#ff4d5e' },
  outil: { trace: OUTIL_VIDE, couleur: '#7fc8ff' },
  vehicule: { trace: 'M12 8a4 4 0 1 0 0 8 4 4 0 1 0 0-8 M12 2v4 M12 18v4 M2 12h4 M18 12h4', couleur: '#b998ff' },
  /** D1116, D1417 : ce qui équipe un Marine (armes, armure, Expérience). */
  unite: { trace: 'M12 3l7 3v5c0 5-3 8-7 10-4-2-7-5-7-10V6z M9 12l2 2 4-4', couleur: '#e2c264' },
  vaisseau: { trace: BATIMENTS.spatioport.trace, couleur: BATIMENTS.spatioport.couleur },
};

/** D1417 : le sac à dos, les bottes et le réacteur dorsal d'un Marine. */
const SAC_A_DOS = 'M7 9a5 5 0 0110 0v11H7z M9.5 4.5V3h5v1.5 M9 13h6v4H9z M7 11H5v6h2 M17 11h2v6h-2';
const OBJETS_UNITE: Record<string, Dessin> = {
  uni_sac: { trace: SAC_A_DOS, couleur: '#e2c264' },
  ration: { trace: 'M4 8h16v11H4z M4 8l2-3h12l2 3 M9 12h6 M12 5v3', couleur: '#e2c264' },
  sac_dos: { trace: SAC_A_DOS, couleur: '#e2c264' },
  uni_deplacement: { trace: 'M8 3h6v9l6 3v4H6V9z M6 19v2h14v-2 M10 7h4', couleur: '#e2c264' },
  bottes: { trace: 'M8 3h6v9l6 3v4H6V9z M6 19v2h14v-2 M10 7h4', couleur: '#e2c264' },
  reacteur_dorsal: { trace: 'M6 4h4v11H6z M14 4h4v11h-4z M10 7h4 M10 11h4 M7 15l-1 5 2-1.5L10 20l-1-5 M15 15l-1 5 2-1.5 2 1.5-1-5', couleur: '#43d1ff' },
};

/** Le Buggy vu de côté (dessin provisoire, en attendant son image). */
export const BUGGY: Dessin = {
  trace:
    'M5.4 14.5H3v-3.2l3-.9 2.2-3.9h5.4l2.9 3.7 4 1.1.5 3.2h-1.9 M10.6 14.5h3.3 M8 12.1a2.5 2.5 0 100 5 2.5 2.5 0 100-5 M16.5 12.1a2.5 2.5 0 100 5 2.5 2.5 0 100-5 M11 6.5v3.9h5.6 M6 10.4h5 M4.2 11V6',
  couleur: '#43d1ff',
};

/** Le pictogramme d'un objet de l'Entrepôt : le sien s'il en a un, sinon celui de sa catégorie. */
export function dessinObjet(objet: string, categorie: string): Dessin {
  const racine = objet.replace(/_\d+$/, '');
  if (objet === 'buggy') return BUGGY;
  // D1433 : les machines de la Cuisine.
  if (objet.startsWith('cuisine_')) return BATIMENTS.cuisine;
  if (objet in COMBUSTIBLES) return COMBUSTIBLES[objet as Combustible];
  if (objet in OUTILS) return OUTILS[objet as Outil];
  if (racine in OBJETS_UNITE) return OBJETS_UNITE[racine];
  if (racine in PIECES) return PIECES[racine as Piece];
  return CATEGORIES[categorie] ?? CATEGORIES.ressource;
}

/** Les vues du jeu (rail de gauche sur PC, barre du bas sur téléphone). */
export const VUES = {
  espace:
    'M12 9.5a2.5 2.5 0 100 5 2.5 2.5 0 000-5z M2 12c0-2.2 4.5-4 10-4s10 1.8 10 4-4.5 4-10 4S2 14.2 2 12z M18.5 5.5a1 1 0 100 2 1 1 0 000-2z',
  planete: 'M3 6l6-2 6 2 6-2v14l-6 2-6-2-6 2z M9 4v14 M15 6v14',
  lieu: 'M12 3l9 5-9 5-9-5z M3 8v8l9 5 9-5V8 M12 13v8',
  composant: 'M4 4h7v7H4z M13 4h7v7h-7z M4 13h7v7H4z M13 13h7v7h-7z',
  telephone: 'M7 2h10v20H7z M11 18h2',
};

/** Les ressources de la barre du haut. */
export const RESSOURCES = {
  tx: { trace: 'M12 3a9 9 0 100 18 9 9 0 000-18z M9 9h6 M9 15h6 M12 7v10', couleur: '#5fe0a0' },
  // D1197 : l'état de la colonie remplace l'Entrepôt dans la barre du haut.
  etat: { trace: 'M12 3l8 4v5c0 5-3.5 8.5-8 9-4.5-.5-8-4-8-9V7z M8.5 12l2.5 2.5 4.5-5', couleur: '#ffb547' },
  // D1416 : ses dégâts (attaques, intempéries), à part : le bouclier fendu.
  degats: { trace: 'M12 3l8 4v5c0 5-3.5 8.5-8 9-4.5-.5-8-4-8-9V7z M13 5l-3 5 4 2-3 6', couleur: '#ff7b6b' },
  watt: { trace: 'M13 2L4 14h7l-1 8 9-12h-7z', couleur: '#43d1ff' },
  cpu: { trace: 'M7 7h10v10H7z M10 10h4v4h-4z M10 3v4 M14 3v4 M10 17v4 M14 17v4 M3 10h4 M3 14h4 M17 10h4 M17 14h4', couleur: '#9fdcff' },
};

export const SIGNES = {
  resume: 'M3 11l9-7 9 7 M5 10v10h14V10 M10 20v-6h4v6',
  plus: 'M12 5v14 M5 12h14',
  croix: 'M6 6l12 12 M18 6L6 18',
  haut: 'M6 14l6-6 6 6',
  bas: 'M6 10l6 6 6-6',
  fleche: 'M5 12h14 M13 6l6 6-6 6',
  alerte: 'M12 3l10 18H2z M12 10v5 M12 18h.01',
  coche: 'M5 12l5 5 9-10',
  gauche: 'M14 6l-6 6 6 6',
  droite: 'M10 6l6 6-6 6',
  cadenas: 'M6 11h12v9H6z M9 11V8a3 3 0 016 0v3',
  radio: 'M4 9v6 M8 6v12 M12 3v18 M16 7v10 M20 10v4',
  moins: 'M5 12h14',
  coeur: 'M12 20C7 16.5 3 13 3 8.8A4.8 4.8 0 0112 6.5a4.8 4.8 0 019 2.3C21 13 17 16.5 12 20z',
  hexagone: 'M12 2l9 5v10l-9 5-9-5V7z',
  info: 'M12 3a9 9 0 100 18 9 9 0 000-18z M12 11v5 M12 8h.01',
};
