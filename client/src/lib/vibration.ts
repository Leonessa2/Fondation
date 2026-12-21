// D1464 : une vibration courte pour une victoire, au téléphone. Le navigateur l'ignore où elle n'existe pas (iPhone, PC) ; le
// joueur qui a demandé moins de mouvement n'en a pas.
import { reglages } from './reglages.svelte';

export const VIBRE = typeof navigator !== 'undefined' && 'vibrate' in navigator && window.matchMedia('(pointer: coarse)').matches;

export function vibrer(rythme: number | number[]): void {
  if (!VIBRE || !reglages.vibrations || document.hidden || navigator.userActivation?.hasBeenActive === false || window.matchMedia('(prefers-reduced-motion: reduce)').matches) return;
  try {
    navigator.vibrate(rythme);
  } catch {
    // Refusée par le navigateur : tant pis.
  }
}
