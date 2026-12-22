// D1610 : d'un atelier à l'autre, on arrive sur la matière qui manque, avec la quantité qu'il faut.
import type { IdBatiment } from '../types/IdBatiment';

export const visee = $state<{ batiment: IdBatiment | null; objet: string; quantite: number }>({ batiment: null, objet: '', quantite: 0 });

export function viser(batiment: IdBatiment, objet: string, quantite: number): void {
  Object.assign(visee, { batiment, objet, quantite: Math.max(1, Math.ceil(quantite - 1e-6)) });
}
