// D1429, D1432 : « Pendant ton absence » : ce que le journal du moteur a noté depuis la dernière fois que le joueur
// regardait sa base sur cet appareil.

import type { VueBase } from '../types/VueBase';
import { lire, type Ligne } from './journal';

/** Moins longtemps que ça, le joueur n'est pas parti (secondes). */
const ABSENCE_MIN_S = 600;

export const absence = $state<{ depuis: number | null }>({ depuis: null });
let cle = '';
let vuLe = 0;

function noter(instant: number): void {
  vuLe = instant;
  try {
    localStorage.setItem(cle, String(instant));
  } catch {
    // Stockage refusé : rien à retenir.
  }
}

/** À chaque battement, page visible : le joueur est là. Un trou de plus de dix minutes est une absence. */
export function suivrePresence(nom: string, maintenant: number): void {
  const laSienne = `fondation.vu.${nom}`;
  if (cle !== laSienne) {
    cle = laSienne;
    try {
      vuLe = Number(localStorage.getItem(cle) ?? 0);
    } catch {
      vuLe = 0;
    }
  }
  if (vuLe > 0 && maintenant - vuLe >= ABSENCE_MIN_S) absence.depuis = vuLe;
  if (maintenant - vuLe >= 15 || maintenant < vuLe) noter(maintenant);
}

/** Les événements de l'absence, les alertes d'abord, puis du plus récent au plus ancien. */
export function pendantLAbsence(vue: VueBase): Ligne[] {
  const depuis = absence.depuis;
  if (depuis === null) return [];
  return (vue.etat.journal ?? [])
    .filter((m) => m.instant > depuis)
    .map((m) => lire(vue, m))
    .sort((a, b) => Number(b.ton === 'alerte') - Number(a.ton === 'alerte') || b.instant - a.instant);
}

export function absenceLue(): void {
  absence.depuis = null;
}
