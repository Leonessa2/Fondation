// Les tourelles (D841) : un objet « tourelle_{famille}_{génération} ». La famille donne le type d'attaque (le tableau
// de Warcraft 3 : Normale, Perçante, Siège, Magique…), la génération sa puissance (0 = le vieux stock UV de l'arrivée).
// D1326 : toutes visent le sol et l'air ; les anciens noms « tourelle_{famille}_{sol|air}_{génération} » se lisent encore.
import textes from '../textes/fr.json';
import type { Donnees } from '../types/Donnees';
import type { FamilleTourelle } from '../types/FamilleTourelle';
import { nombre, remplir } from './format';

/** Les tourelles UV du vieux stock trouvé à l'arrivée. */
export const VIEUX_STOCK = 'tourelle_magique_0';

export interface Tourelle {
  famille: FamilleTourelle;
  generation: number;
}

/** La tourelle d'un objet, s'il en est une. */
export function lireTourelle(catalogue: Donnees, objet: string): Tourelle | null {
  const m = /^tourelle_([a-z]+?)(?:_(?:sol|air))?_(\d+)$/.exec(objet);
  if (!m) return null;
  const famille = catalogue.flottes.tourelles.famille.find((f) => f.id === m[1]);
  return famille ? { famille, generation: Number(m[2]) } : null;
}

/** La génération d'une tourelle (0 si ce n'en est pas une). */
export function generationTourelle(objet: string): number {
  return Number(/_(\d+)$/.exec(objet)?.[1] ?? 0);
}

/** D1548 : ce que change un module de tir du Périmètre, avec ses chiffres ; vide si l'objet n'en est pas un. */
export function effetModuleTir(catalogue: Donnees, objet: string): string {
  const m = catalogue.production.perimetre.module.find((x) => x.id === objet);
  if (!m) return '';
  const pct = (n: number) => nombre(Math.abs(n) * 100);
  return remplir((textes.jeu.defense.effets as Record<string, string>)[objet] ?? '', {
    tirs: m.tirs,
    force: pct(m.puissance),
    ecart: pct(m.puissance - 1),
    recu: pct(m.recu - 1),
    munitions: pct(m.munitions - 1),
    usure: nombre(m.usure_pct, 1),
  });
}

/** « Attaque magique, contre le sol et l'air · puissance 15. » */
export function effetTourelle(catalogue: Donnees, objet: string): string {
  const tourelle = lireTourelle(catalogue, objet);
  if (!tourelle) return '';
  const a = textes.jeu.armes;
  const attaques: Record<string, string> = a.attaques;
  // D941 : une génération plus haute tire plus souvent au Périmètre.
  const tirs = Math.max(1, catalogue.flottes.tourelles.tirs[tourelle.generation] ?? 1);
  return remplir(tirs > 1 ? a.fiche_tirs : a.fiche, {
    attaque: attaques[tourelle.famille.attaque].toLowerCase(),
    contre: a.contre_tous,
    puissance: nombre(catalogue.flottes.tourelles.puissance[tourelle.generation] ?? 0),
    tirs,
  });
}
