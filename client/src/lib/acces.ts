// D1767 (Preda, 25/12) : qui voit quoi des affaires de l'État. L'état, les rations et les contre-mesures des bastions, des
// Métropoles et des autres structures ne regardent que la ligue Logistic, et qui les gère (compte admin, Gouvernement).
import type { VueBase } from '../types/VueBase';
import { jeu } from './base.svelte';
import { gereEtat } from './etat.svelte';

type AvecLigue = Pick<VueBase, 'etat'>;

/** L'état, les stocks, les rations, les contre-mesures et la production des structures de l'État. */
export function voitEtat(vue: AvecLigue): boolean {
  return vue.etat.ligue === 'logistic' || gereEtat(jeu.planete);
}

/** Les cours du jour d'une Métropole : la ligue Trader. */
export function voitCours(vue: AvecLigue): boolean {
  return vue.etat.ligue === 'trader' || gereEtat(jeu.planete);
}

/** Où va une horde : celui qu'elle vise, et la ligue Support. */
export function voitTrajetHorde(vue: AvecLigue, horde: { vers_moi?: boolean }): boolean {
  return horde.vers_moi === true || vue.etat.ligue === 'support';
}
