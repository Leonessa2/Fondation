// D1432 : ce qu'une attaque de ruche a de chances de donner, avant de la lancer. Tout vient du moteur, qui la joue à blanc
// plusieurs fois avec les règles du combat (`combat::estimer`) : ici, on ne calcule rien.

import type { Estimation } from '../types/Estimation';
import type { VueBase } from '../types/VueBase';
import { chargerMoteur } from './moteur';

/** Ce qui change l'estimation : la flotte, la couvée et ses hordes en marche, pas l'heure. On ne la refait pas chaque
 *  seconde. */
export function cleEstimation(vue: VueBase, numero: number, ruche: number): string {
  const f = vue.etat.flottes[numero];
  if (!f) return '';
  const parties = (vue.etat.hordes ?? []).filter((h) => h.ruche === ruche && h.arrivee > vue.maintenant).length;
  const orages = (vue.dangers ?? []).map((g) => g.id).join(',');
  return JSON.stringify([numero, ruche, f.vaisseaux, f.soute, vue.etat.couvees?.[ruche], vue.etat.ruches_detruites?.[ruche], parties, orages]);
}

export async function estimerAttaque(vue: VueBase, numero: number, ruche: number): Promise<Estimation | null> {
  const moteur = await chargerMoteur();
  return moteur.estimerAttaque(JSON.stringify(vue.etat), numero, ruche, vue.maintenant);
}
