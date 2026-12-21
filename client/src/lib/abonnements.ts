// D1435 (Preda, 21/12 : « les abonnements de livraison et autres ne seront disponibles qu'à un certain grade, pour ne
// pas perdre le joueur avec trop d'options au début ») : ils ne se montrent qu'au grade Major, comme le moteur
// (`actions::abonnement_permis`). Ce qui court déjà reste visible et se renouvelle.
import type { VueBase } from '../types/VueBase';

export function abonnementsOuverts(vue: VueBase, fin = 0): boolean {
  return vue.grade === 'major' || fin > vue.maintenant;
}

/** La Régie des réseaux : aussi dès que la Capitale annonce la fin de son aide, qui les offrait. */
export function regieOuverte(vue: VueBase): boolean {
  const enCours = Object.entries(vue.etat.contrats ?? {}).some(([cle, fin]) => cle.startsWith('reseau_') && (fin ?? 0) > vue.maintenant);
  return abonnementsOuverts(vue) || vue.etat.sortie_aide != null || enCours;
}
