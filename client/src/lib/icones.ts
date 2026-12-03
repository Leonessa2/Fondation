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
  foreuse: { trace: 'M9 2h6v5H9z M8 7h8l-2 6h-4z M10 13l2 9 2-9', couleur: '#e0803a' },
  raffinerie: { trace: 'M3 4h18l-7 8v6l-4 2v-8z', couleur: '#c9a0ff' },
  fonderie: {
    trace: 'M12 2c1 4 6 6 6 12a6 6 0 0 1-12 0c0-3 2-5 3-7 0 3 2 4 3 4 0-3-1-6 0-9z',
    couleur: '#ff6a3d',
  },
  faconneuse: { trace: 'M4 3h16v4H4z M10 7v6 M14 7v6 M6 13h12v3H6z M3 21h18', couleur: '#b6c3d2' },
  atelier: { trace: 'M6 3h9l3 3v15H6z M9 10h6 M9 14h4', couleur: '#ff8fc8' },
  fusionneur: { trace: 'M4 5h6v6H4z M4 13h6v6H4z M14 9h6v6h-6z M10 8h2v8h-2 M12 12h2', couleur: '#e2c3ff' },
  recycleur: { trace: 'M7 19l-4-7 4-7 M17 5l4 7-4 7 M7 5h10 M7 19h10', couleur: '#8fd16a' },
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
  piece: { trace: 'M4 6h16v4H4z M6 10v8h12v-8 M10 14h4', couleur: '#b6c3d2' },
  combustible: { trace: 'M12 2c1 4 6 6 6 12a6 6 0 0 1-12 0c0-3 2-5 3-7 0 3 2 4 3 4 0-3-1-6 0-9z', couleur: '#ffb547' },
  equipement: { trace: 'M12 8a4 4 0 1 0 0 8 4 4 0 1 0 0-8 M12 2v4 M12 18v4 M2 12h4 M18 12h4', couleur: '#4aa8ff' },
  robot: { trace: 'M7 8h10v9H7z M12 4v4 M9 12h.01 M15 12h.01 M5 12H3 M21 12h-2 M9 17v3 M15 17v3', couleur: '#e0803a' },
  baie: { trace: 'M5 3h14v18H5z M8 7h8 M8 11h8 M8 15h8', couleur: '#43d1ff' },
  personnel: { trace: 'M12 4a3 3 0 1 0 0 6 3 3 0 1 0 0-6 M5 21c0-4 3-7 7-7s7 3 7 7', couleur: '#5fe0a0' },
  outil: { trace: OUTIL_VIDE, couleur: '#7fc8ff' },
};

/** Le pictogramme d'un objet de l'Entrepôt : le sien s'il en a un, sinon celui de sa catégorie. */
export function dessinObjet(objet: string, categorie: string): Dessin {
  const racine = objet.replace(/_\d+$/, '');
  if (objet in COMBUSTIBLES) return COMBUSTIBLES[objet as Combustible];
  if (objet in OUTILS) return OUTILS[objet as Outil];
  if (racine in PIECES) return PIECES[racine as Piece];
  return CATEGORIES[categorie] ?? CATEGORIES.ressource;
}

/** Pictogrammes des onglets du jeu. */
export const ONGLETS = {
  base: 'M3 11l9-7 9 7 M5 10v10h14V10 M10 20v-6h4v6',
  centrale: BATIMENTS.centrale.trace,
  production: BATIMENTS.foreuse.trace,
  entrepot: BATIMENTS.entrepot.trace,
  metropole: 'M3 21h18 M5 21V8l5-3v16 M10 21V3l9 4v14 M14 9h2 M14 13h2 M14 17h2',
  classement: 'M4 20V10h4v10 M10 20V4h4v16 M16 20v-7h4v7',
};

export const SIGNES = {
  plus: 'M12 5v14 M5 12h14',
  croix: 'M6 6l12 12 M18 6L6 18',
  haut: 'M6 14l6-6 6 6',
  bas: 'M6 10l6 6 6-6',
  fleche: 'M5 12h14 M13 6l6 6-6 6',
  alerte: 'M12 3l10 18H2z M12 10v5 M12 18h.01',
  coche: 'M5 12l5 5 9-10',
};
