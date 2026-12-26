// D1747 (Preda, 24/12 : « on peut déposer des ressources sur une colonie alliée mais le joueur doit les accepter ») : ce
// qu'une flotte arrêtée chez un autre colon de sa planète peut lui laisser. Il le garde ou le refuse à son Quai (Depots.svelte).
import textes from '../textes/fr.json';
import type { Flotte } from '../types/Flotte';
import type { Voisin } from '../types/Voisin';
import { api } from './api';
import { rapporte } from './arrivees';
import { demander, fiche, publics } from './base.svelte';
import { estA } from './flottes';
import { remplir } from './format';

const t = textes.jeu.depots;

/** La colonie d'un autre colon où la flotte est arrêtée. Abandonnée, elle ne reçoit rien. */
export function colonieIci(flotte: Flotte): Voisin | null {
  return publics.colonies.find((v) => !v.abandonnee && estA(flotte, v.point)) ?? null;
}

/** L'équipage, le personnel et les survivants ne se donnent ni ne se jettent (`flottes::imperdable`). */
/** Ceux qui restent à bord jusqu'à une Métropole (`flottes::passager`). */
export const passager = (objet: string) => objet === 'survivant' || objet === 'fugitif';
export const imperdable = (objet: string) => objet === 'humain' || passager(objet) || fiche(objet)?.categorie === 'equipage';

/** Toute la cargaison d'un coup : munitions, rations, plaques et carburant restent à bord (ils se donnent depuis leur fiche). */
export function cargaison(flotte: Flotte): Record<string, number> {
  return Object.fromEntries(
    Object.entries(flotte.soute).flatMap(([o, q]): [string, number][] => ((q ?? 0) > 1e-9 && rapporte(o) && !imperdable(o) && !fiche(o)?.liquide ? [[o, q!]] : [])),
  );
}

export const poidsDe = (objets: Partial<Record<string, number>>) => Object.entries(objets).reduce((s, [o, q]) => s + (q ?? 0) * (fiche(o)?.poids_kg ?? 0), 0);

export function deposer(flotte: number, position: number | null, colonie: Voisin, objets: Record<string, number>): Promise<boolean> {
  const demande = { flotte, base: colonie.nom, objets, ...(position === null ? {} : { position }) };
  return demander(() => api.deposer(demande), remplir(t.depose, { nom: colonie.nom }));
}
