// D1452 : les pillards repérés (D688) étaient seulement sur la carte Planète. Ils sont lus aussi sur les autres pages, pour
// que l'Aide de camp prévienne quand l'un d'eux vise la base (`conseils.ts`), tant qu'on peut encore lui couper la route.

import type { Menace } from '../types/Menace';
import type { MissilesVus } from '../types/MissilesVus';
import { api } from './api';

/** `missiles` : les salves des autres qu'on voit en vol (D1844). */
export const menaces = $state<{ liste: Menace[]; missiles: MissilesVus[] }>({ liste: [], missiles: [] });

/** Lit les pillards et les salves en route. */
export async function lireMenaces(): Promise<Menace[]> {
  const r = await api.menaces();
  menaces.liste = r.menaces;
  menaces.missiles = r.missiles;
  return r.menaces;
}

const PERIODE_MS = 15_000;

/** Lit les pillards tant que le jeu est ouvert et visible. Rend de quoi arrêter. */
export function suivreMenaces(): () => void {
  const lire = () => {
    if (document.hidden) return;
    lireMenaces().catch(() => {});
  };
  lire();
  const minuteur = setInterval(lire, PERIODE_MS);
  document.addEventListener('visibilitychange', lire);
  return () => {
    clearInterval(minuteur);
    document.removeEventListener('visibilitychange', lire);
    menaces.liste = [];
    menaces.missiles = [];
  };
}
