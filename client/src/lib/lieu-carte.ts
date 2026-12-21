// D1441 : ouvrir la carte de sa planète sur une structure d'État : sa fiche y propose d'y envoyer une flotte.
import { cheminVue, SUJET_BASE } from './ecrans';
import { aller } from './etat.svelte';
import { ui } from './interface.svelte';

/** Le lieu de la carte d'une structure (`bastion:3`, `superviseur:12`, `metropole:port`, `infra:mine`, `capitale`). */
export function lieuDeStructure(id: string): string {
  const [genre, reste] = id.split(':');
  if (reste === undefined) return id;
  return genre === 'bastion' || genre === 'superviseur' ? `${genre}${reste}` : reste;
}

/** D1462 : la carte s'ouvre sans flotte choisie, sauf quand on y vient envoyer celle-ci. */
export const ordre = { garde: false };

/** `flotte` : celle que la carte mène, à qui sa fiche donnera l'ordre de partir. */
export function voirStructureSurCarte(id: string, flotte: number): void {
  ui.flotte = flotte;
  ordre.garde = true;
  ui.ouvrirLieu = lieuDeStructure(id);
  aller(cheminVue('planete', SUJET_BASE));
}
