// D902 : les bâtiments d'une couvée de l'Essaim, comme ceux d'une base (même calcul que le moteur,
// crates/moteur/src/couvees.rs) : la Couveuse et ses reines, l'Essaimoir, la Frontière.
import { jeu } from './base.svelte';
import type { VueBase } from '../types/VueBase';

/** Une reine de la Couveuse. */
export type ReineCouvee = { place: number; nee_le: number; generation: number; larves_h: number };

const regles = () => jeu.catalogue!.front.couvee;
const auNiveau = (base: number, parNiveau: number, niveau: number) => base + parNiveau * Math.max(0, Math.max(1, niveau) - 1);

/** Quand la couvée est née (heure du jeu), comme niveauRuche. */
export function naissanceRuche(ruche: number, vue: VueBase): number {
  const r = jeu.catalogue!.flottes.combat;
  const n = Math.max(1, r.niveaux);
  const palier = Math.max(1, r.palier_s);
  const partagee = vue.etat.couvees?.[ruche];
  const detruite = vue.etat.ruches_detruites?.[ruche];
  return partagee ? partagee.nee_le : detruite !== undefined ? detruite + r.repousse_s : vue.etat.couvees_depuis - (ruche % n) * palier;
}

function niveauDepuis(nee: number, instant: number): number {
  const r = jeu.catalogue!.flottes.combat;
  return Math.min(Math.max(1, r.niveaux), 1 + Math.floor(Math.max(0, instant - nee) / Math.max(1, r.palier_s)));
}

export const placesReines = (niveau: number) => auNiveau(regles().reines_base, regles().reines_par_niveau, niveau);
export const hordesMax = (niveau: number) => regles().hordes_base + Math.floor(Math.max(0, Math.max(1, niveau) - 1) / Math.max(1, regles().hordes_tous_les));
export const capacite = (niveau: number) => auNiveau(regles().unites_base, regles().unites_par_niveau, niveau);
export const aiguillons = (niveau: number) => auNiveau(regles().aiguillons_base, regles().aiguillons_par_niveau, niveau);
export const sporuleurs = (niveau: number) => auNiveau(regles().sporuleurs_base, regles().sporuleurs_par_niveau, niveau);

/** Les reines d'une couvée née à `nee`, à cet instant : une par place ouverte, la plus ancienne en premier. */
export function reines(nee: number, instant: number): ReineCouvee[] {
  const r = regles();
  const palier = Math.max(1, jeu.catalogue!.flottes.combat.palier_s);
  const derniere = Math.max(1, r.larves_h.length);
  return Array.from({ length: placesReines(niveauDepuis(nee, instant)) }, (_, place) => {
    const ouverte = place < r.reines_base ? 1 : 1 + Math.ceil((place + 1 - r.reines_base) / Math.max(1, r.reines_par_niveau));
    const nee_le = nee + palier * (ouverte - 1);
    const generation = Math.min(derniere, 1 + Math.floor(Math.max(0, instant - nee_le) / Math.max(1, r.generation_s)));
    return { place, nee_le, generation, larves_h: r.larves_h[generation - 1] ?? 0 };
  });
}

/** Le temps de pondre une horde complète de l'Essaimoir, au rythme des reines (secondes réelles). */
export function remplissage(nee: number, instant: number): number {
  const rythme = Math.max(0.01, reines(nee, instant).reduce((s, q) => s + q.larves_h, 0));
  return Math.round((capacite(niveauDepuis(nee, instant)) / rythme) * 3600);
}

/** I, II, III… pour une génération. */
export const romain = (n: number) => ['I', 'II', 'III', 'IV', 'V', 'VI', 'VII', 'VIII'][n - 1] ?? String(n);
