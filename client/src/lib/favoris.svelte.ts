// Les pages mises en favori dans le navigateur du jeu (D547) ; elles suivent le compte (D1436).
import type { Favori } from '../types/Favori';

const CLE = 'fondation-favoris';
function lire(): Favori[] {
  try {
    const lus: unknown = JSON.parse(localStorage.getItem(CLE) ?? '[]');
    return Array.isArray(lus) ? lus.filter((f): f is Favori => typeof f?.chemin === 'string' && typeof f?.nom === 'string') : [];
  } catch {
    return [];
  }
}

export const favoris = $state<{ liste: Favori[] }>({ liste: lire() });

export function garderFavoris(liste: Favori[]): void {
  // Le serveur en garde 50.
  favoris.liste = liste.slice(-50);
  try {
    localStorage.setItem(CLE, JSON.stringify(favoris.liste));
  } catch {
    // Navigation privée : les favoris restent le temps de la session.
  }
}
