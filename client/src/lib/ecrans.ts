// Les lieux du jeu et leur adresse (maquette : vue Composant, Métropole, Capitale).

import type { IdBatiment } from '../types/IdBatiment';

export const TOUS_BATIMENTS: IdBatiment[] = [
  'commandement',
  'centrale',
  'tour_drones',
  'entrepot',
  'quai',
  'spatioport',
  'foreuse',
  'raffinerie',
  'fonderie',
  'faconneuse',
  'atelier',
  'fusionneur',
  'recycleur',
  'perimetre',
];

export type Lieu =
  /** Vue Composant de la base : le résumé (aucun bâtiment) ou un bâtiment ouvert. */
  | { vue: 'composant'; batiment: IdBatiment | null }
  /** La Métropole : la rue des enseignes (aucune compagnie) ou une compagnie ouverte. */
  | { vue: 'metropole'; compagnie: string | null }
  /** La Capitale impériale : le classement des colons. */
  | { vue: 'capitale' };

export const CHEMIN_RESUME = '/';
export const CHEMIN_METROPOLE = '/metropole';
export const CHEMIN_CAPITALE = '/capitale';

export function cheminBatiment(batiment: IdBatiment | null): string {
  return batiment === null ? CHEMIN_RESUME : `/b/${batiment}`;
}

export function cheminCompagnie(compagnie: string): string {
  return `${CHEMIN_METROPOLE}/${compagnie}`;
}

/** Anciennes adresses (première version des écrans) : elles mènent au bon endroit. */
const ANCIENNES: Record<string, Lieu> = {
  '/centrale': { vue: 'composant', batiment: 'centrale' },
  '/production': { vue: 'composant', batiment: 'foreuse' },
  '/entrepot': { vue: 'composant', batiment: 'entrepot' },
  '/classement': { vue: 'capitale' },
};

/** Le lieu qui correspond à une adresse (aucun si ce n'est pas une adresse du jeu). */
export function lieuDe(chemin: string): Lieu | null {
  if (chemin === CHEMIN_RESUME) return { vue: 'composant', batiment: null };
  if (chemin === CHEMIN_CAPITALE) return { vue: 'capitale' };
  if (chemin === CHEMIN_METROPOLE) return { vue: 'metropole', compagnie: null };
  if (chemin.startsWith(`${CHEMIN_METROPOLE}/`)) {
    const compagnie = chemin.slice(CHEMIN_METROPOLE.length + 1);
    return /^[a-z_]+$/.test(compagnie) ? { vue: 'metropole', compagnie } : null;
  }
  if (chemin.startsWith('/b/')) {
    const batiment = TOUS_BATIMENTS.find((id) => id === chemin.slice(3));
    return batiment ? { vue: 'composant', batiment } : null;
  }
  return ANCIENNES[chemin] ?? null;
}
