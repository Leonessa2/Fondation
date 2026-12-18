// D1191 (Jonathan, 18/12 : « on ne peut renouveler que quand on approche de la fin de la durée de l'abonnement, même pour
// les locations ; lors du tuto il ne doit pas être possible de renouveler ») : la règle du moteur
// (`reseaux::renouvelable`), pour griser les boutons et dire quand le renouvellement ouvre.
import { jeu } from './base.svelte';
import { remplir } from './format';
import { TUTO } from './visio.svelte';
import { echeance } from '../pages/jeu/institutions';
import textes from '../textes/fr.json';
import type { VueBase } from '../types/VueBase';

/** Pourquoi on ne peut pas encore renouveler ce qui court jusqu'à `fin` (null : on peut). */
export function pasEncoreRenouvelable(vue: VueBase, fin: number): string | null {
  if (fin <= vue.maintenant) return null;
  const t = textes.jeu.renouvellement;
  if (vue.etat.tutoriel < TUTO.LIBRE) return t.tuto;
  const attente = fin - vue.maintenant - jeu.catalogue!.capitale.regles_reseaux.renouveler_avant_s;
  return attente > 0 ? remplir(t.dans, { temps: echeance(attente) }) : null;
}
