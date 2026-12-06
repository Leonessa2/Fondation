// Le terrain de Teide (cartes v3, été sans marée) : la planète entière, puis 4 × 8 tuiles fines pour
// le zoom K42. Les images ne se chargent que si la vue Planète les demande.

import fond from '../images/carte/teide.webp';
import maree from '../images/carte/teide_maree.webp';

export const FOND_TEIDE: string = fond;
/** La même planète à marée haute : l'IA la montre pendant la prise en main (D544). */
export const MAREE_TEIDE: string = maree;

const tuiles = import.meta.glob<string>('../images/carte/k42/*.webp', {
  eager: true,
  query: '?url',
  import: 'default',
});

/** Adresse de chaque tuile : [ligne][colonne]. */
export const TUILES_TEIDE: string[][] = [0, 1, 2, 3].map((r) =>
  [0, 1, 2, 3, 4, 5, 6, 7].map((c) => tuiles[`../images/carte/k42/${r}_${c}.webp`]),
);

// Les huit autres planètes (D570) : le fond seul (zooms K et K4, été sans marée), pour les visiter
// depuis la vue Espace, et leurs tuiles fines K42 (D572, environ 13 Mo par planète, été sans marée).
const fonds = import.meta.glob<string>('../images/carte/*.webp', { eager: true, query: '?url', import: 'default' });
const tuilesAutres = import.meta.glob<string>('../images/carte/k42/*/*.webp', {
  eager: true,
  query: '?url',
  import: 'default',
});

/** Le fond d'une planète (Teide comprise). */
export function fondDe(planete: string): string | undefined {
  return planete === 'teide' ? fond : fonds[`../images/carte/${planete}.webp`];
}

/** Les tuiles K42 d'une planète, [ligne][colonne] (Teide comprise). */
export function tuilesDe(planete: string): string[][] {
  if (planete === 'teide') return TUILES_TEIDE;
  return [0, 1, 2, 3].map((r) =>
    [0, 1, 2, 3, 4, 5, 6, 7].map((c) => tuilesAutres[`../images/carte/k42/${planete}/${r}_${c}.webp`]),
  );
}
