// Le terrain de Teide (cartes v3, été sans marée) : la planète entière, puis 4 × 8 tuiles fines pour
// le zoom K42. Les images ne se chargent que si la vue Planète les demande.

import fond from '../images/carte/teide.webp';

export const FOND_TEIDE: string = fond;

const tuiles = import.meta.glob<string>('../images/carte/k42/*.webp', {
  eager: true,
  query: '?url',
  import: 'default',
});

/** Adresse de chaque tuile : [ligne][colonne]. */
export const TUILES_TEIDE: string[][] = [0, 1, 2, 3].map((r) =>
  [0, 1, 2, 3, 4, 5, 6, 7].map((c) => tuiles[`../images/carte/k42/${r}_${c}.webp`]),
);
