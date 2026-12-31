// D1840 (Preda, 24/12 : « pas d'automatisme », « qu'il ajuste lui-même sa navigation ») : la route qu'un Raider trace à la main
// vers sa cible. La fiche de la cible et la carte se la partagent.

import type { RisqueRoute } from '../types/RisqueRoute';
import type { Point } from './carte';

export interface RouteTracee {
  sorte: 'directe' | 'tracee' | 'raid';
  /** De l'escale à la cible. */
  points: Point[];
  /** D2075 : la couleur de la flotte en route. */
  couleur?: string;
}

export const trace = $state<{
  /** La carte attend ses étapes. */
  enCours: boolean;
  /** La cible pour laquelle la route est tracée. */
  cible: string | null;
  etapes: Point[];
  /** L'étape tenue du bout du doigt. */
  tenue: number | null;
  /** Au plus tant d'étapes. */
  max: number;
  /** De l'escale à la cible : tout droit, puis par les étapes. */
  routes: RouteTracee[];
  /** Le temps de la route, tel qu'il s'affiche. */
  temps: string;
  /** Ce que le détecteur de radar en dit ; nul : pas de détecteur, ou pas encore de réponse. */
  risque: RisqueRoute | null;
}>({ enCours: false, cible: null, etapes: [], tenue: null, max: 0, routes: [], temps: '', risque: null });

/** La fiche se ferme, ou montre une autre cible. */
export function oublierTrace(): void {
  trace.enCours = false;
  trace.cible = null;
  trace.etapes = [];
  trace.tenue = null;
  trace.routes = [];
  trace.temps = '';
  trace.risque = null;
}
