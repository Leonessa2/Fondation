// La Playlist du smartphone (D744, D746). Provisoire (D745) : les morceaux ne sont pas encore créés,
// le lecteur est seulement visuel (aucun son). Titres et pochettes repris de la maquette V5 ; durées
// de la maquette. La lecture continue quand le smartphone est rangé (point bleu sur son icône).

import textes from '../textes/fr.json';
import { BANNIERES, IMAGES } from './images';

export type Morceau = { titre: string; artiste: string; duree: number; pochette: string };

const DUREES = [214, 402, 187, 263];
const POCHETTES = [IMAGES.metropole, IMAGES.capitale, IMAGES.fond, BANNIERES.quai ?? IMAGES.base];

export const MORCEAUX: Morceau[] = textes.jeu.smartphone.playlist.map((m, i) => ({
  titre: m.titre,
  artiste: m.artiste,
  duree: DUREES[i] ?? 180,
  pochette: POCHETTES[i] ?? IMAGES.base,
}));

export const musique = $state({
  /** Le morceau en cours (rang dans MORCEAUX). */
  index: 0,
  lecture: false,
  /** Secondes écoulées dans le morceau. */
  position: 0,
  /** De 0 à 1. */
  volume: 0.6,
});

let minuterie: ReturnType<typeof setInterval> | undefined;

function avancer() {
  musique.position += 1;
  if (musique.position >= MORCEAUX[musique.index].duree) suivant();
}

export function lire(): void {
  musique.lecture = true;
  clearInterval(minuterie);
  minuterie = setInterval(avancer, 1000);
}

export function pause(): void {
  musique.lecture = false;
  clearInterval(minuterie);
}

export function basculer(): void {
  if (musique.lecture) pause();
  else lire();
}

export function choisir(index: number): void {
  musique.index = (index + MORCEAUX.length) % MORCEAUX.length;
  musique.position = 0;
  lire();
}

export function suivant(): void {
  choisir(musique.index + 1);
}

/** Comme un lecteur : au-delà de 3 s, revient au début du morceau ; sinon, le précédent. */
export function precedent(): void {
  if (musique.position > 3) musique.position = 0;
  else choisir(musique.index - 1);
}

/** « 3:34 » */
export function minutes(secondes: number): string {
  const s = Math.max(0, Math.floor(secondes));
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`;
}
