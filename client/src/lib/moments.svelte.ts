// D1627 : les grands moments du Worker. Le moteur retient la première sortie de chaque objet du Constructeur et chaque
// palier de fusion (`sorties_faites`) ; l'écran fête une fois, sur cet appareil, ce qui est arrivé depuis la dernière fois.

import type { VueBase } from '../types/VueBase';

/** Ce qu'on fête : le plus marquant, et ce qui est arrivé avec lui. */
export type Moment = { objet: string; aussi: string[] };

let cle = '';
let vuLe = 0;

function lireVu(): void {
  try {
    const lu = localStorage.getItem(cle);
    vuLe = lu === null ? -1 : Number(lu);
  } catch {
    vuLe = -1;
  }
}

function noterVu(instant: number): void {
  vuLe = instant;
  try {
    localStorage.setItem(cle, String(instant));
  } catch {
    // Stockage refusé : le moment ne se rejoue pas avant le prochain chargement.
  }
}

/** Ce qui est sorti pour la première fois depuis le dernier moment vu ; null s'il n'y a rien. `rang` : le plus marquant. */
export function momentNouveau(vue: VueBase, compte: string, rang: (objet: string) => number): Moment | null {
  const sorties = Object.entries(vue.etat.sorties_faites ?? {});
  const derniere = sorties.reduce((m, [, t]) => Math.max(m, t), 0);
  if (cle !== `fondation.moments.${compte}`) {
    cle = `fondation.moments.${compte}`;
    lireVu();
    // Un appareil neuf ne rejoue pas l'histoire de la base.
    if (vuLe < 0) noterVu(derniere);
  }
  if (derniere <= vuLe) return null;
  const neufs = sorties
    .filter(([, t]) => t > vuLe)
    .map(([objet]) => objet)
    .sort((a, b) => rang(b) - rang(a));
  noterVu(derniere);
  return { objet: neufs[0], aussi: neufs.slice(1) };
}
