// D1740 : les badges, leur image et leur texte. Une image par badge ; trois (bronze, argent, or) pour ceux à paliers.
import textes from '../textes/fr.json';

const images = import.meta.glob<string>('../images/badges/*.webp', { eager: true, query: '?url', import: 'default' });

export interface TexteBadge {
  nom: string;
  texte: string;
  /** Ce qu'il faut faire, pour un badge automatique. */
  condition?: string;
  /** Tout ce qu'on dit d'un badge caché avant de l'avoir. */
  indice?: string;
}

/** Le badge caché que le lecteur n'a pas (l'identifiant que le serveur envoie dans un dossier public). */
export const MYSTERE = 'mystere';

const fiches: Record<string, TexteBadge> = textes.jeu.dossier.hauts_faits;
const metaux: Record<number, string> = { 1: textes.jeu.dossier.metaux.bronze, 2: textes.jeu.dossier.metaux.argent, 3: textes.jeu.dossier.metaux.or };

export const texteBadge = (id: string): TexteBadge => (id === MYSTERE ? { nom: textes.jeu.dossier.badge_cache, texte: '' } : (fiches[id] ?? { nom: id, texte: '' }));

/** « Bronze », « Argent », « Or », ou rien pour un badge sans paliers. */
export const metalBadge = (niveau: number): string => metaux[niveau] ?? '';

/** L'image d'un badge ; sans métal précisé, un badge à paliers montre son bronze. */
export const imageBadge = (id: string, niveau = 0): string =>
  images[`../images/badges/${id}_${Math.max(1, niveau)}.webp`] ?? images[`../images/badges/${id}.webp`] ?? images[`../images/badges/${MYSTERE}.webp`];
