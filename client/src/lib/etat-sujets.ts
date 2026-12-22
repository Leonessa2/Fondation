// D1432 : le point de couleur d'une possession dans la colonne et la rangée des lieux, comme sur les bâtiments.

import type { VueBase } from '../types/VueBase';
import { arrivees } from './arrivees';
import { alertes, TEINTES } from './batiments';
import { aSec, estA } from './flottes';
import { TUTO } from './visio.svelte';

export function pointBase(vue: VueBase): string | null {
  if (vue.etat.tutoriel < TUTO.LIBRE) return null;
  const liste = alertes(vue);
  return liste.length === 0 ? null : TEINTES[liste.some((a) => a.grave) ? 'danger' : 'attention'].point;
}

export function pointFlotte(vue: VueBase, numero: number): string | null {
  const flotte = vue.etat.flottes[numero];
  if (vue.etat.tutoriel < TUTO.LIBRE || !flotte || flotte.vaisseaux.length === 0) return null;
  const enlisee = vue.prises_maree.some((p) => p.flotte === numero);
  if (enlisee || (aSec(flotte) && !flotte.trajet && !estA(flotte, vue.base)) || flotte.vaisseaux.some((v) => v.degats_pct >= 90)) return TEINTES.danger.point;
  // D1521 : arrivée, elle attend un geste.
  const attend = flotte.vaisseaux.some((v) => v.degats_pct >= 40) || arrivees(vue).some((a) => a.numero === numero);
  return attend ? TEINTES.attention.point : null;
}
