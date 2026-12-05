// Les lieux du jeu et leur adresse (maquette : vue Composant, Métropole, dossier du colon).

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
  'chantier',
  'fusionneur',
  'recycleur',
  'perimetre',
];

export type Lieu =
  /** Vue Composant de la base : le résumé (aucun bâtiment) ou un bâtiment ouvert. */
  | { vue: 'composant'; batiment: IdBatiment | null }
  /** Une Métropole (aucune : la favorite) : la rue des enseignes, ou une compagnie ouverte. */
  | { vue: 'metropole'; ville: string | null; compagnie: string | null }
  /** La carte de la planète (D541). */
  | { vue: 'planete' }
  /** Un emplacement de flotte (D544) ; le premier porte le numéro 0 et l'adresse /flotte/1. Sans
   *  véhicule : le résumé de la flotte ; avec : la vue Composant de ce véhicule (D547). */
  | { vue: 'flotte'; numero: number; vehicule: number | null }
  /** Le dossier militaire du joueur, avec le classement des colons (D84, D540). */
  | { vue: 'dossier' }
  /** Le wiki technique de l'administration (D549). */
  | { vue: 'wiki' };

export const CHEMIN_RESUME = '/';
export const CHEMIN_METROPOLE = '/metropole';
export const CHEMIN_PLANETE = '/planete';
export const CHEMIN_DOSSIER = '/dossier';
export const CHEMIN_WIKI = '/wiki';

export function cheminBatiment(batiment: IdBatiment | null): string {
  return batiment === null ? CHEMIN_RESUME : `/b/${batiment}`;
}

export function cheminFlotte(numero: number, vehicule: number | null = null): string {
  return vehicule === null ? `/flotte/${numero + 1}` : `/flotte/${numero + 1}/${vehicule + 1}`;
}

export function cheminVille(ville: string): string {
  return `${CHEMIN_METROPOLE}/${ville}`;
}

/** Sans Métropole précisée : celle de la compagnie, ou la favorite. */
export function cheminCompagnie(compagnie: string, ville?: string): string {
  return `${ville ? cheminVille(ville) : CHEMIN_METROPOLE}/${compagnie}`;
}

/** Les trois Métropoles de Teide (`donnees/metropole.toml`). */
const VILLES = ['port_selene', 'hautbourg', 'val_nadir'];

/** Anciennes adresses (première version des écrans) : elles mènent au bon endroit. */
const ANCIENNES: Record<string, Lieu> = {
  '/centrale': { vue: 'composant', batiment: 'centrale' },
  '/production': { vue: 'composant', batiment: 'foreuse' },
  '/entrepot': { vue: 'composant', batiment: 'entrepot' },
  '/classement': { vue: 'dossier' },
  '/capitale': { vue: 'dossier' },
};

/** Le lieu qui correspond à une adresse (aucun si ce n'est pas une adresse du jeu). */
export function lieuDe(chemin: string): Lieu | null {
  if (chemin === CHEMIN_RESUME) return { vue: 'composant', batiment: null };
  if (chemin === CHEMIN_DOSSIER) return { vue: 'dossier' };
  if (chemin === CHEMIN_WIKI) return { vue: 'wiki' };
  if (chemin === CHEMIN_PLANETE) return { vue: 'planete' };
  if (chemin === CHEMIN_METROPOLE) return { vue: 'metropole', ville: null, compagnie: null };
  if (chemin.startsWith(`${CHEMIN_METROPOLE}/`)) {
    const morceaux = chemin.slice(CHEMIN_METROPOLE.length + 1).split('/');
    const ville = VILLES.includes(morceaux[0]) ? morceaux.shift()! : null;
    const compagnie = morceaux.shift() ?? null;
    if (morceaux.length > 0 || (compagnie !== null && !/^[a-z_]+$/.test(compagnie))) return null;
    return { vue: 'metropole', ville, compagnie };
  }
  const flotte = /^\/flotte\/([1-9])(?:\/([1-9][0-9]?))?$/.exec(chemin);
  if (flotte) {
    return { vue: 'flotte', numero: Number(flotte[1]) - 1, vehicule: flotte[2] ? Number(flotte[2]) - 1 : null };
  }
  if (chemin.startsWith('/b/')) {
    const batiment = TOUS_BATIMENTS.find((id) => id === chemin.slice(3));
    return batiment ? { vue: 'composant', batiment } : null;
  }
  return ANCIENNES[chemin] ?? null;
}
