// Les aperçus des cartes embarqués dans le site (D1567) : la planète entière à chaque saison, à mi-marée, tirée des cartes
// en calques du serveur (tuiles.ts) et rangée dans images/carte/apercu/<planète>_<saison>.webp (1 600 × 1 000). La vue
// Planète montre l'aperçu le temps que le vrai fond arrive ; l'arrivée d'un colon, le choix d'un site et le Wiki s'en
// servent comme image. Avant D1567, ces images étaient celles des anciennes cartes : Teide montrait encore sa lave.
// À refaire quand une carte change : voir docs/CARTES-R2.md.

import type { Saison } from '../types/Saison';

const apercus = import.meta.glob<string>('../images/carte/apercu/*.webp', { eager: true, query: '?url', import: 'default' });

/** L'aperçu d'une planète à cette saison. */
export function fondDe(planete: string, saison: Saison = 'ete'): string | undefined {
  return apercus[`../images/carte/apercu/${planete}_${saison}.webp`];
}

let gardee: HTMLImageElement | null = null;
/** D1573 : l'aperçu de ma planète se charge pendant que je suis ailleurs : la carte ne s'ouvre plus sur une grille noire
 *  (une à deux secondes à la première visite, ou sur une connexion lente). Une seule image, gardée en mémoire. */
export function preparerCarte(planete: string, saison: Saison): void {
  const adresse = fondDe(planete, saison);
  if (!adresse || gardee?.dataset.adresse === adresse) return;
  gardee = new Image();
  gardee.dataset.adresse = adresse;
  gardee.decoding = 'async';
  gardee.src = adresse;
}
