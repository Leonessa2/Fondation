// D1903 : ouvrir le jeu plus vite. Avant, chaque chose attendait la précédente : la page, puis « qui est connecté ? », puis le
// jeu, puis « a-t-il une base ? », puis la base et le moteur. Sur un appareil où le joueur est resté connecté et a déjà ouvert
// sa base, tout part en même temps, et l'image de l'accueil, qu'il ne verra pas, ne se télécharge plus.

import type { ReponseBase } from '../types/ReponseBase';
import { api } from './api';
import { telechargerMoteur } from './moteur-fichier';

const CLE = 'fondation.connu';

/** Vrai si la dernière partie de cet appareil s'est arrêtée connectée, base ouverte. */
export function dejaConnu(): boolean {
  try {
    return localStorage.getItem(CLE) === '1';
  } catch {
    return false;
  }
}

/** Ce qu'il en était au chargement de la page. */
export const connu = dejaConnu();

/** Écrit quand la base s'ouvre, effacé dès qu'on se déconnecte ou que la session n'est plus bonne. */
export function seSouvenir(oui: boolean): void {
  if (!oui) base = null;
  try {
    if (oui) localStorage.setItem(CLE, '1');
    else localStorage.removeItem(CLE);
  } catch {
    // Navigateur sans stockage : le jeu s'ouvre comme avant, une chose après l'autre.
  }
}

let moduleJeu: Promise<typeof import('../pages/Jeu.svelte')> | null = null;
/** Le jeu (et ses images) ne se télécharge que pour un joueur connecté : l'accueil s'ouvre plus vite (D573). */
export function chargerJeu(): Promise<typeof import('../pages/Jeu.svelte')> {
  return (moduleJeu ??= import('../pages/Jeu.svelte'));
}

let base: Promise<ReponseBase> | null = null;
/** La base demandée d'avance, une seule fois ; aucune : à demander. */
export function baseEnAvance(): Promise<ReponseBase> | null {
  const b = base;
  base = null;
  return b;
}

/** Au démarrage de la page, pour un joueur déjà connu. */
export function partirEnAvance(): void {
  if (!connu) return;
  void chargerJeu().catch(() => {});
  telechargerMoteur();
  // Les graisses que seul le jeu emploie : là avant son premier écran, il ne se met en page qu'une fois.
  for (const graisse of [500, 600, 700]) void document.fonts.load(`${graisse} 12px "Exo 2"`).catch(() => {});
  base = api.base();
  base.catch(() => {});
}

/** Pendant que le joueur écrit son mot de passe, le jeu arrive ; pas s'il économise ses données. */
export function preparerJeu(): void {
  if ((navigator as { connection?: { saveData?: boolean } }).connection?.saveData) return;
  setTimeout(() => {
    void chargerJeu().catch(() => (moduleJeu = null));
    telechargerMoteur();
  }, 400);
}
