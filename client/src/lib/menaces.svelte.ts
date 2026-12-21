// D1452 : les pillards repérés (D688) étaient seulement sur la carte Planète. Ils sont lus aussi sur les autres pages, pour
// que l'Aide de camp prévienne quand l'un d'eux vise la base (`conseils.ts`), tant qu'on peut encore lui couper la route.

import type { Menace } from '../types/Menace';
import { api } from './api';

export const menaces = $state<{ liste: Menace[] }>({ liste: [] });

const PERIODE_MS = 15_000;

/** Lit les pillards tant que le jeu est ouvert et visible. Rend de quoi arrêter. */
export function suivreMenaces(): () => void {
  const lire = () => {
    if (document.hidden) return;
    api
      .menaces()
      .then((r) => (menaces.liste = r.menaces))
      .catch(() => {});
  };
  lire();
  const minuteur = setInterval(lire, PERIODE_MS);
  document.addEventListener('visibilitychange', lire);
  return () => {
    clearInterval(minuteur);
    document.removeEventListener('visibilitychange', lire);
    menaces.liste = [];
  };
}
