// Le terrain de Teide (cartes v3) : la planète entière, puis 4 × 8 tuiles fines pour le zoom K42, pour
// chacune des quatre saisons (D632 ; l'été dans teide.webp et k42/, les autres dans teide_<saison>.webp et
// k42/teide_<saison>/), à marée basse et haute (D633 : teide_maree.webp pour l'été,
// teide_<saison>_maree.webp, k42/teide_<saison>_maree/). Les images ne se chargent que si la vue Planète
// les demande.

import fond from '../images/carte/teide.webp';
import type { Saison } from '../types/Saison';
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

/** Les planètes où des colons s'installent (D684) : leur fond suit les saisons et la marée. */
const HABITEES = ['aliare', 'celean'];

/** Le fond d'une planète (Teide comprise), à cette saison et cette marée (D632, D633 : Teide, Aliare et
 *  Celean ; les autres restent en été, sans marée). */
export function fondDe(planete: string, saison: Saison = 'ete', haute = false): string | undefined {
  if (planete !== 'teide') {
    const ete = fonds[`../images/carte/${planete}.webp`];
    if (!HABITEES.includes(planete)) return ete;
    const marees = fonds[`../images/carte/${planete}_maree.webp`] ?? ete;
    if (haute) return saison === 'ete' ? marees : (fonds[`../images/carte/${planete}_${saison}_maree.webp`] ?? marees);
    return saison === 'ete' ? ete : (fonds[`../images/carte/${planete}_${saison}.webp`] ?? ete);
  }
  if (haute) return saison === 'ete' ? maree : (fonds[`../images/carte/teide_${saison}_maree.webp`] ?? maree);
  return saison === 'ete' ? fond : (fonds[`../images/carte/teide_${saison}.webp`] ?? fond);
}

/** Les tuiles K42 d'une planète, [ligne][colonne] (Teide comprise), à cette saison et cette marée (D632, D633).
 *  Aliare et Celean n'ont que celles de l'été sans marée (D684, PROVISOIRE) : ailleurs, aucune (le fond seul),
 *  pour ne pas poser de l'été sur l'hiver. */
export function tuilesDe(planete: string, saison: Saison = 'ete', haute = false): string[][] {
  if (planete === 'teide' && saison === 'ete' && !haute) return TUILES_TEIDE;
  const tournante = planete === 'teide' || (HABITEES.includes(planete) && (saison !== 'ete' || haute));
  const dossier = tournante ? `${planete}_${saison}${haute ? '_maree' : ''}` : planete;
  return [0, 1, 2, 3].map((r) =>
    [0, 1, 2, 3, 4, 5, 6, 7].map((c) => tuilesAutres[`../images/carte/k42/${dossier}/${r}_${c}.webp`]),
  );
}
