// D1432 : ce qu'une attaque de ruche a de chances de donner, avant de la lancer. Tout vient du moteur, qui la joue à blanc
// plusieurs fois avec les règles du combat (`combat::estimer`) : ici, on ne calcule rien.

import type { Estimation } from '../types/Estimation';
import type { EstimationVague } from '../types/EstimationVague';
import type { EtatBase } from '../types/EtatBase';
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

/** D1437 : ce qui change les chances contre la vague : elle, et tout ce qui défend la base. */
export function cleVague(vue: VueBase): string {
  const e = vue.etat;
  if (!e.vague) return '';
  // D2061 : ce que la colonie a creusé, monté et posté.
  const c = e.tranchees;
  const dehors = [c.tuiles, c.places, Object.entries(c.bunkers).map(([k, b]) => [k, b.n, Math.round(b.etat)]), e.flottes.map((f) => f.vaisseaux.map((v) => [v.modele, v.poste, v.degats_pct >= 60]))];
  return JSON.stringify([dehors, e.vague, e.tourelles, e.lignes_tourelles, e.modules_tir, e.locations, e.securite, e.bouclier, e.dome, Math.round(e.bouclier_pv), Math.round(e.degats_pct),
    e.batiments, Object.entries(e.entrepot).filter(([o]) => o.includes('munitions') || o.includes('missile'))]);
}

/** Les chances contre la vague annoncée, avec la base telle qu'elle est ou changée par `modifier` (rien n'est envoyé). */
export async function estimerVague(vue: VueBase, modifier?: (etat: EtatBase) => void): Promise<EstimationVague | null> {
  const moteur = await chargerMoteur();
  const texte = JSON.stringify(vue.etat);
  if (!modifier) return moteur.estimerVague(texte);
  const copie = JSON.parse(texte) as EtatBase;
  modifier(copie);
  return moteur.estimerVague(JSON.stringify(copie));
}
