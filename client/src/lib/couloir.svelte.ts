// D1837 : le couloir qu'un Raider choisit sur la carte, et les routes de la cible ouverte, que la fiche et la carte se partagent.

import type { Point } from './carte';

export type Sorte = 'directe' | 'discrete' | 'par';
export interface RouteTracee {
  sorte: Sorte;
  /** De l'escale à la cible. */
  points: Point[];
}

export const couloir = $state<{
  /** On attend un clic sur la carte. */
  choix: boolean;
  /** Le point choisi, et la cible pour laquelle il l'a été. */
  point: Point | null;
  cible: string | null;
  routes: RouteTracee[];
  /** La route que montre la souris : elle ressort. */
  montree: Sorte | null;
}>({ choix: false, point: null, cible: null, routes: [], montree: null });

/** Oublie le couloir et ses routes : la fiche se ferme, ou montre une autre cible. */
export function oublierCouloir(): void {
  couloir.choix = false;
  couloir.point = null;
  couloir.cible = null;
  couloir.routes = [];
  couloir.montree = null;
}
