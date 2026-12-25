// D1779 : les badges obtenus et pas encore fêtés sur cet appareil. Il retient ceux qu'il a montrés ; un appareil neuf ne
// rejoue pas toute l'histoire du colon.
import type { HautFait } from '../types/HautFait';

let cle = '';
let vus = new Set<string>();

const nomDe = (h: HautFait) => `${h.id}:${h.niveau}`;

function garder(): void {
  try {
    localStorage.setItem(cle, JSON.stringify([...vus]));
  } catch {
    // Stockage refusé : un badge ne se rejoue pas avant le prochain chargement.
  }
}

/** Ce qui est nouveau pour ce compte, du plus ancien au plus récent. */
export function badgesNeufs(compte: string, obtenus: HautFait[]): HautFait[] {
  if (cle !== `fondation.badges.${compte}`) {
    cle = `fondation.badges.${compte}`;
    let lus: unknown = null;
    try {
      lus = JSON.parse(localStorage.getItem(cle) ?? 'null');
    } catch {
      // Illisible : comme un appareil neuf.
    }
    vus = new Set(Array.isArray(lus) ? lus.map(String) : obtenus.map(nomDe));
    if (!Array.isArray(lus)) garder();
  }
  return obtenus.filter((h) => !vus.has(nomDe(h))).sort((a, b) => a.instant - b.instant);
}

/** Ce badge a été montré. */
export function badgeVu(h: HautFait): void {
  vus.add(nomDe(h));
  garder();
}
