// D2038 : du châssis posé à l'Entrepôt au véhicule prêt à partir : l'activer au Spatioport, le mettre en flotte, le monter.
import { agir, enStock, nomObjet } from './base.svelte';
import { estA, melangePossible } from './flottes';
import { remplir } from './format';
import textes from '../textes/fr.json';
import type { VueBase } from '../types/VueBase';

/** Où en est ce modèle : sa flotte ; sinon ce qu'il reste à faire pour lui en donner une (null : rien n'est possible). */
export function flotteDe(vue: VueBase, modele: string): number | null {
  const n = vue.etat.flottes.findIndex((f) => f.vaisseaux.some((v) => v.modele === modele));
  return n < 0 ? null : n;
}

/** La flotte où le ranger : une place libre d'abord, sinon une flotte à la base qui l'accepte. */
function placeEnFlotte(vue: VueBase, hangar: number): number | null {
  const v = vue.etat.hangar[hangar];
  const enFlotte = vue.etat.flottes.reduce((n, f) => n + f.vaisseaux.length, 0);
  if (!v || enFlotte >= vue.places.en_flotte) return null;
  for (let n = 0; n < Math.max(1, vue.places.flottes); n++) if ((vue.etat.flottes[n]?.vaisseaux.length ?? 0) === 0) return n;
  const n = vue.etat.flottes.findIndex((f) => estA(f, vue.base) && melangePossible([...f.vaisseaux, v]));
  return n < 0 ? null : n;
}

/** Vrai si un clic peut le faire avancer. */
export function preparable(vue: VueBase, modele: string): boolean {
  const n = flotteDe(vue, modele);
  if (n !== null) return vue.etat.flottes[n].vaisseaux.some((v, p) => v.modele === modele && (vue.utiles[n]?.[p]?.length ?? 0) > 0);
  const rang = vue.etat.hangar.findIndex((v) => v.modele === modele);
  return rang >= 0 ? placeEnFlotte(vue, rang) !== null : enStock(modele) >= 1 - 1e-9;
}

/** Fait tout ce qui manque, dans l'ordre ; rend sa flotte, ou null si le jeu a refusé un des gestes. */
export async function preparer(lire: () => VueBase, modele: string): Promise<number | null> {
  if (flotteDe(lire(), modele) === null) {
    if (!lire().etat.hangar.some((v) => v.modele === modele) && !(await agir({ type: 'activer_vaisseau', objet: modele }))) return null;
    const rang = lire().etat.hangar.findIndex((v) => v.modele === modele);
    const place = placeEnFlotte(lire(), rang);
    if (place === null || !(await agir({ type: 'former_flotte', flotte: place, position: rang }))) return null;
  }
  const n = flotteDe(lire(), modele);
  if (n === null) return null;
  const position = lire().etat.flottes[n].vaisseaux.findIndex((v) => v.modele === modele);
  if ((lire().utiles[n]?.[position]?.length ?? 0) > 0) await agir({ type: 'equiper_vehicule', flotte: n, position }, remplir(textes.jeu.flotte.monte, { nom: nomObjet(modele) }));
  return n;
}
