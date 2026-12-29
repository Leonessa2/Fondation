// D2031 (Preda, 29/12 : « il faut des symboles différents quand c'est des filons, des camps de bandits, etc. ») : le pictogramme
// de chaque sorte de point de la carte (tracé SVG 24 × 24, au trait). Une sorte sans tracé garde la caisse.
export const SYMBOLES_POINTS: Record<string, string> = {
  // Un véhicule retourné, les roues en l'air.
  epave: 'M3 20.5h18 M5 20.500v-6.500h14.500v3l-3 3.500 M8.700 14a2.600 2.600 0 1 1 .1 0 M15.800 14a2.600 2.600 0 1 1 .1 0',
  // Un cargo tombé le nez dans le sol.
  crash: 'M3 21h18 M15.500 5l3.500 3.500-8.500 9c-2 1.500-3.800 1.700-5.300 1.300-.4-1.500-.2-3.300 1.300-5.300z M12.500 8l-1-4 4 1 M16 11.500l4 1-1-4',
  conteneur: 'M3 7h18v11H3z M7.500 10v5 M12 10v5 M16.500 10v5',
  cristaux: 'M12 3l4 5-4 13-4-13z M8 8h8 M6 12l-3 2 4 6 M18 12l3 2-4 6',
  tresor: 'M4 11.500a4.500 4.500 0 0 1 4.500-4.500h7a4.500 4.500 0 0 1 4.500 4.500V19H4z M4 12.500h6 M14 12.500h6 M10 11h4v4h-4z',
  // Trois coups de griffes.
  attaque: 'M7.500 3.500c1 6 0 11-3.500 16.500 M13 3c1 7 0 12.500-3 18 M18.500 3.500c1 6 0 11-3.500 16.500',
  // Une bouée.
  detresse: 'M12 3a9 9 0 1 0 .1 0z M12 8.500a3.500 3.500 0 1 0 .1 0z M5.700 5.700l3.800 3.800 M18.300 5.700l-3.800 3.800 M5.700 18.300l3.800-3.800 M18.300 18.300l-3.800-3.800',
  // Un crâne.
  bandits: 'M4.500 11a7.500 7.500 0 1 1 15 0c0 2.600-1 4.200-2.700 5.200V20H7.200v-3.800C5.500 15.200 4.500 13.600 4.500 11z M8.300 11.500a1.200 1.200 0 1 0 2.400 0 1.200 1.200 0 1 0-2.400 0 M13.300 11.500a1.200 1.200 0 1 0 2.400 0 1.200 1.200 0 1 0-2.400 0 M10.500 20v-2.500 M13.500 20v-2.500',
  // Une pioche.
  filon: 'M8 3.500c7 0 12.500 5.500 12.500 12.500C18 10.500 13.500 6 8 3.500z M15 9L4 20',
  // Un rocher et sa traînée.
  asteroide: 'M10 11l4.500-2.500L19 11l1.500 5-3.500 4-5.500.500L8.500 16z M13.500 14.500h.1 M3 3l5.500 5.500 M9.500 3l3 3 M3 9.500l3 3',
  // Un bidon.
  convoi: 'M6 8.500h8.500L18 12v9H6z M8 8.500V4h5v4.500 M9.500 12.500l5 5 M14.500 12.500l-5 5',
  // La croix du médecin.
  coursier: 'M9 3.500h6V9h5.500v6H15v5.500H9V15H3.500V9H9z',
  // Des menottes.
  fugitif: 'M7 11a4 4 0 1 0 .1 0z M17 11a4 4 0 1 0 .1 0z M11 14.500h2 M7 11V8a2.500 2.500 0 0 1 2.500-2.500h5A2.500 2.500 0 0 1 17 8v3',
  // Une clé.
  panne: 'M14 4a4 4 0 0 0-3.800 5.200L4 15.400V20h4.600l6.200-6.200A4 4 0 0 0 20 10l-2.500 2.500-3-3L17 7a4 4 0 0 0-3-3z',
  // Un mur fendu.
  avarie: 'M4 21V7l8-4 8 4v14z M12.500 7l-3 5 5 2.500-3.500 6',
};
