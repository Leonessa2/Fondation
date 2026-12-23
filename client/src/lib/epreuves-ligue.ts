// D1549 : l'épreuve de la semaine de chaque ligue, côté interface : le moteur (`moteur::epreuves_ligue`) la fabrique et la juge ;
// ici, les mots, les couleurs et les unités de ses trois objectifs.
import textes from '../textes/fr.json';
import type { EpreuveSemaine } from '../types/EpreuveSemaine';
import type { Jugement } from '../types/Jugement';
import type { Ligue } from '../types/Ligue';
import type { Reponse } from '../types/Reponse';
import type { SemaineLigue } from '../types/SemaineLigue';
import type { VueBase } from '../types/VueBase';
import { jeu } from './base.svelte';
import { nombre, remplir } from './format';
import { monnaie } from './monnaie.svelte';

export const CHEMIN_EPREUVES = '/capitale/epreuves';
export const LIGUES: Ligue[] = ['raider', 'trader', 'worker', 'support', 'logistic'];
export const COULEURS: Record<Ligue, string> = { raider: '#ff8a8d', trader: '#7fb2ff', worker: '#f0b429', support: '#5fe0a0', logistic: '#c9a2ff' };
export const NOMS: Record<Ligue, { nom: string }> = textes.jeu.ligues.liste;

const t = textes.jeu.epreuves_ligue;
type Mots = { titre: string; quoi: string; objectifs: string[]; unites: string[][]; courtes: string[] };
const MOTS: Record<Ligue, Mots> = t.genres;

export const mots = (l: Ligue): Mots => MOTS[l];

/** Le titre de l'épreuve : pour les Workers, la pièce à sortir. */
export function titre(e: EpreuveSemaine): string {
  if (e.enonce.genre !== 'montage') return MOTS[e.ligue].titre;
  const id = e.enonce.piece;
  return remplir(MOTS.worker.titre, { piece: jeu.catalogue!.faconneuse_lignes.piece.find((p) => p.id === id)?.nom ?? id });
}

/** Des heures, avec un dixième seulement s'il y en a un : « 26 », « 3,5 ». */
export const enHeures = (h: number): string => nombre(h, Math.abs(h - Math.round(h)) < 0.05 ? 0 : 1);
const chiffre = (l: Ligue, objectif: number, v: number): string =>
  l === 'worker' && objectif === 1 ? `${nombre(v * 100)} %` : (l === 'trader' && objectif === 1) || (l === 'logistic' && objectif === 0) ? enHeures(v) : nombre(v);

/** Une valeur avec son unité : « 6,9 h », « 3 salves », « 41 830 TX ». */
export function dire(l: Ligue, objectif: number, v: number): string {
  const [un, plusieurs] = MOTS[l].unites[objectif];
  return remplir(Math.abs(v) >= 2 ? plusieurs : un, { n: chiffre(l, objectif, v), sigle: monnaie.sigle });
}
/** La même, à côté de son objectif qui dit déjà ce qu'on compte : « 3 ». */
export const direCourt = (l: Ligue, objectif: number, v: number): string => remplir(MOTS[l].courtes[objectif], { n: chiffre(l, objectif, v), sigle: monnaie.sigle });
/** L'objectif d'une étoile : « 3 salves au plus », « au moins 41 830 TX », « 0 retard ». */
export function objectif(e: EpreuveSemaine, i: number): string {
  const v = dire(e.ligue, i, e.cibles[i]);
  return remplir(e.plus_haut[i] ? t.au_moins : e.cibles[i] === 0 ? t.zero : t.au_plus, { v });
}
export const atteint = (e: EpreuveSemaine, i: number, v: number): boolean => (e.plus_haut[i] ? v >= e.cibles[i] - 1e-6 : v <= e.cibles[i] + 1e-6);

/** Ce que le joueur a fait cette semaine à l'épreuve de sa ligue ; aucune : rien encore. */
export function maSemaine(vue: VueBase, e: EpreuveSemaine | null): SemaineLigue | null {
  const s = vue.etat.semaine_ligue;
  return e && s && s.semaine === e.semaine && s.ligue === e.ligue && vue.etat.ligue === e.ligue ? s : null;
}

export type Juger = (reponse: Reponse) => Jugement | null;
