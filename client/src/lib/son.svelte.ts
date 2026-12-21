// D1363 : les effets sonores. Un fichier déposé dans `client/src/sons/` sous le nom d'un effet (`but.ogg`, `alerte.mp3`…)
// est joué tout seul au bon moment ; sans fichier, l'effet se tait. La liste et les noms : `client/src/sons/LISEZMOI.md`.
// Rien ne sonne avant le premier geste du joueur : le navigateur l'interdit.

export type Effet =
  | 'succes' | 'refus' | 'message' | 'chapitre' | 'but' | 'alerte' | 'coupure' | 'rallumage' | 'tir' | 'explosion';

const fichiers = import.meta.glob<string>('../sons/*.{ogg,mp3,m4a,wav}', { eager: true, query: '?url', import: 'default' });
const adresses: Record<string, string> = Object.fromEntries(
  Object.entries(fichiers).map(([chemin, url]) => [chemin.replace(/^.*\/|\.[^.]+$/g, ''), url]),
);

/** Vrai s'il y a au moins un effet à jouer (le réglage ne s'affiche qu'alors). */
export const DES_EFFETS = Object.keys(adresses).length > 0;

const CLE = 'fondation.effets.volume';
function lireVolume(): number {
  try {
    const v = Number(localStorage.getItem(CLE) ?? 0.5);
    return v >= 0 && v <= 1 ? v : 0.5;
  } catch {
    return 0.5;
  }
}

export const effets = $state({ volume: lireVolume() });

export function reglerEffets(volume: number): void {
  effets.volume = volume;
  try {
    localStorage.setItem(CLE, String(volume));
  } catch {
    // Stockage refusé : le réglage vaut pour la session.
  }
}

/** Le plus court délai entre deux mêmes effets, en ms : une salve ne fait pas un mur de bruit. */
const ECART: Partial<Record<Effet, number>> = { tir: 90, explosion: 140, message: 400 };
const derniers: Partial<Record<Effet, number>> = {};

/** `cache` : sonner même quand l'onglet du jeu n'est pas à l'écran (un message du tchat, D1434). */
export function sonner(effet: Effet, cache = false): void {
  const url = adresses[effet];
  if (!url || effets.volume <= 0 || (document.hidden && !cache)) return;
  const t = performance.now();
  if (t - (derniers[effet] ?? -1e9) < (ECART[effet] ?? 60)) return;
  derniers[effet] = t;
  const son = new Audio(url);
  son.volume = effets.volume;
  // Pas encore de geste du joueur, ou lecture refusée : tant pis pour cet effet.
  void son.play().catch(() => {});
}

// Le rejeu d'un combat, dans son cadre, demande ses tirs et ses explosions (outils/replay-combat.mjs).
window.addEventListener('fondation:son', (e) => {
  const effet = (e as CustomEvent<unknown>).detail;
  if (effet === 'tir' || effet === 'explosion') sonner(effet);
});
