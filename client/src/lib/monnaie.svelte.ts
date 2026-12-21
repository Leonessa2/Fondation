// D1446 (Preda, 21/12 : « tu ajoutes la première lettre de la planète et tu mets un x ensuite pour créer le nom propre de la
// monnaie de chaque planète ») : le Tx sur Teide, l'Ax sur Aliare… Thalys prend sa deuxième lettre, le T étant à Teide.
// Les textes du jeu s'écrivent avec « TX » : `textesDePlanete` leur donne le nom de la monnaie de la base.
import textes from '../textes/fr.json';

/** Le nom de la monnaie d'une planète. */
export const nomMonnaie = (planete: string): string => (textes.jeu.monnaies as Record<string, string>)[planete] ?? 'Tx';

/** La monnaie de la base du joueur. */
export const monnaie = $state({ sigle: 'Tx' });
