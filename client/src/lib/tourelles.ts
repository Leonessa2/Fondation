// Les tourelles (D841) : un objet « tourelle_{famille}_{sol|air}_{génération} ». La famille donne le type
// d'attaque (le tableau de Warcraft 3 : Normale, Perçante, Siège, Magique…), la catégorie ce qu'elle vise
// (contre Sol, contre Air), la génération sa puissance (0 = le vieux stock UV de l'arrivée).
import textes from '../textes/fr.json';
import type { Contre } from '../types/Contre';
import type { Donnees } from '../types/Donnees';
import type { FamilleTourelle } from '../types/FamilleTourelle';
import { nombre, remplir } from './format';

/** Les tourelles UV du vieux stock trouvé à l'arrivée. */
export const VIEUX_STOCK = 'tourelle_magique_sol_0';

export interface Tourelle {
  famille: FamilleTourelle;
  contre: Contre;
  generation: number;
}

/** La tourelle d'un objet, s'il en est une. */
export function lireTourelle(catalogue: Donnees, objet: string): Tourelle | null {
  const m = /^tourelle_(.+)_(sol|air)_(\d+)$/.exec(objet);
  if (!m) return null;
  const famille = catalogue.flottes.tourelles.famille.find((f) => f.id === m[1]);
  return famille ? { famille, contre: m[2] as Contre, generation: Number(m[3]) } : null;
}

/** La génération d'une tourelle (0 si ce n'en est pas une). */
export function generationTourelle(objet: string): number {
  return Number(/_(\d+)$/.exec(objet)?.[1] ?? 0);
}

/** « Attaque magique, contre Sol · puissance 15. » */
export function effetTourelle(catalogue: Donnees, objet: string): string {
  const tourelle = lireTourelle(catalogue, objet);
  if (!tourelle) return '';
  const a = textes.jeu.armes;
  const attaques: Record<string, string> = a.attaques;
  const contre: Record<string, string> = a.contre;
  // D941 : une génération plus haute tire plus souvent au Périmètre.
  const tirs = Math.max(1, catalogue.flottes.tourelles.tirs[tourelle.generation] ?? 1);
  return remplir(tirs > 1 ? a.fiche_tirs : a.fiche, {
    attaque: attaques[tourelle.famille.attaque].toLowerCase(),
    contre: contre[tourelle.contre],
    puissance: nombre(catalogue.flottes.tourelles.puissance[tourelle.generation] ?? 0),
    tirs,
  });
}
