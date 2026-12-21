// La Playlist du smartphone (D744, D746). D1363 : un morceau déposé dans `client/src/musiques/` est vraiment joué ; sans
// fichier, le lecteur reste visuel (D745). Titres et pochettes repris de la maquette V5 ; durées
// de la maquette. La lecture continue quand le smartphone est rangé (point bleu sur son icône).

import textes from '../textes/fr.json';
import { BANNIERES, IMAGES } from './images';

export type Morceau = { titre: string; artiste: string; duree: number; pochette: string };

/** Le fichier de chaque morceau, dans l'ordre de la playlist. */
const FICHIERS = ['neons', 'hymne', 'poussiere', 'signal'];
const trouves = import.meta.glob<string>('../musiques/*.{mp3,ogg,m4a}', { eager: true, query: '?url', import: 'default' });
const adresse = (index: number): string | undefined =>
  Object.entries(trouves).find(([chemin]) => chemin.replace(/^.*\/|\.[^.]+$/g, '') === FICHIERS[index])?.[1];

const DUREES = [214, 402, 187, 263];
const POCHETTES = [IMAGES.metropole, IMAGES.capitale, IMAGES.fond, BANNIERES.quai ?? IMAGES.base];

export const MORCEAUX: Morceau[] = $state(textes.jeu.smartphone.playlist.map((m, i) => ({
  titre: m.titre,
  artiste: m.artiste,
  duree: DUREES[i] ?? 180,
  pochette: POCHETTES[i] ?? IMAGES.base,
})));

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
let son: HTMLAudioElement | null = null;

/** Prépare le fichier du morceau en cours ; null s'il n'en a pas encore. */
function preparer(): HTMLAudioElement | null {
  const url = adresse(musique.index);
  if (!url) return null;
  if (son?.dataset.url !== url) {
    son?.pause();
    son = new Audio(url);
    son.dataset.url = url;
    const rang = musique.index;
    son.onloadedmetadata = () => {
      if (son && Number.isFinite(son.duration)) MORCEAUX[rang].duree = Math.round(son.duration);
    };
    son.ontimeupdate = () => (musique.position = Math.floor(son?.currentTime ?? 0));
    son.onended = suivant;
  }
  return son;
}

function avancer() {
  musique.position += 1;
  if (musique.position >= MORCEAUX[musique.index].duree) suivant();
}

export function lire(): void {
  musique.lecture = true;
  clearInterval(minuterie);
  const a = preparer();
  if (!a) {
    minuterie = setInterval(avancer, 1000);
    return;
  }
  a.volume = musique.volume;
  void a.play().catch(() => (musique.lecture = false));
}

/** Le joueur déplace la lecture ou change le volume. */
export function allerA(secondes: number): void {
  musique.position = secondes;
  if (son && adresse(musique.index)) son.currentTime = secondes;
}
export function reglerVolume(volume: number): void {
  musique.volume = volume;
  if (son) son.volume = volume;
}

export function pause(): void {
  musique.lecture = false;
  clearInterval(minuterie);
  son?.pause();
}

export function basculer(): void {
  if (musique.lecture) pause();
  else lire();
}

export function choisir(index: number): void {
  musique.index = (index + MORCEAUX.length) % MORCEAUX.length;
  son?.pause();
  allerA(0);
  lire();
}

export function suivant(): void {
  choisir(musique.index + 1);
}

/** Comme un lecteur : au-delà de 3 s, revient au début du morceau ; sinon, le précédent. */
export function precedent(): void {
  if (musique.position > 3) allerA(0);
  else choisir(musique.index - 1);
}

/** « 3:34 » */
export function minutes(secondes: number): string {
  const s = Math.max(0, Math.floor(secondes));
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`;
}
