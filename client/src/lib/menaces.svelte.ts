// D1452 : les pillards repérés (D688) étaient seulement sur la carte Planète. Ils sont lus aussi sur les autres pages, pour
// que l'Aide de camp prévienne quand l'un d'eux vise la base (`conseils.ts`), tant qu'on peut encore lui couper la route.

import type { Menace } from '../types/Menace';
import type { MissilesVus } from '../types/MissilesVus';
import { api } from './api';

/** `missiles` : les salves des autres qu'on voit en vol (D1844). */
export const menaces = $state<{ liste: Menace[]; missiles: MissilesVus[] }>({ liste: [], missiles: [] });

let luLe = 0;
/** Lit les pillards et les salves en route. */
export async function lireMenaces(): Promise<Menace[]> {
  const r = await api.menaces();
  luLe = Date.now();
  menaces.liste = r.menaces;
  menaces.missiles = r.missiles;
  return r.menaces;
}

/** D2092 : combien il reste à faire (unités de carte) quand on juge d'où l'ennemi débouche, comme `trajets::venue` du moteur. */
const RESTE = 20;
/** D2092 : les flottes repérées qui viennent sur la colonie : d'où chacune débouche, un angle sur la carte (0 : l'est). */
export function directionsRaids(): number[] {
  return menaces.liste
    .filter((m) => m.mienne && m.demi_tour === undefined && !m.charge && !m.structure)
    .map((m) => {
      const [x, y] = m.point;
      const route = [m.depuis, ...m.detour];
      let i = route.length - 1;
      while (i >= 0 && Math.hypot(route[i][0] - x, route[i][1] - y) < RESTE) i -= 1;
      const a = route[Math.max(0, i)];
      const b = route[i + 1] ?? m.point;
      const [da, db] = [a, b].map((p) => Math.hypot(p[0] - x, p[1] - y));
      const k = i < 0 ? 0 : Math.min(1, Math.max(0, (da - RESTE) / Math.max(1e-9, da - db)));
      return Math.atan2(a[1] + (b[1] - a[1]) * k - y, a[0] + (b[0] - a[0]) * k - x);
    });
}

const PERIODE_MS = 15_000;

/** Lit les pillards tant que le jeu est ouvert et visible. Rend de quoi arrêter. */
export function suivreMenaces(): () => void {
  const lire = () => {
    // D1913 : la carte Planète les relit déjà, plus souvent : pas deux fois.
    if (document.hidden || Date.now() - luLe < PERIODE_MS - 1000) return;
    lireMenaces().catch(() => {});
  };
  lire();
  const minuteur = setInterval(lire, PERIODE_MS);
  document.addEventListener('visibilitychange', lire);
  return () => {
    clearInterval(minuteur);
    document.removeEventListener('visibilitychange', lire);
    luLe = 0;
    menaces.liste = [];
    menaces.missiles = [];
  };
}
