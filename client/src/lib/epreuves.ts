// D1525 : les épreuves de montage de l'Ordre des Bénédictrices, côté interface (comme `moteur::epreuves`) : lesquelles sont
// ouvertes, leurs médailles, ce qu'elles rapportent encore.
import type { EtatEpreuve } from '../types/EtatEpreuve';
import type { FicheEpreuve } from '../types/FicheEpreuve';
import type { VueBase } from '../types/VueBase';
import { jeu } from './base.svelte';

export type Medailles = [rapide: boolean, sansPerte: boolean, compacte: boolean];
export type Epreuve = { rang: number; fiche: FicheEpreuve; nom: string; etat: EtatEpreuve | null; ouverte: boolean; medailles: Medailles; reste: number };

export const CHEMIN_EPREUVES = '/capitale/epreuves';

export function medailles(f: FicheEpreuve, e: EtatEpreuve | null): Medailles {
  if (e === null) return [false, false, false];
  return [e.cycles <= f.cycles, e.perte <= f.perte + 1e-9, e.cases <= f.cases];
}
export const compter = (m: Medailles): number => m.filter(Boolean).length;

export function epreuves(vue: VueBase): Epreuve[] {
  const regles = jeu.catalogue!.epreuves;
  const pieces = jeu.catalogue!.faconneuse_lignes.piece;
  let aFaire = 0;
  return regles.epreuve.map((fiche, i) => {
    const etat = vue.etat.epreuves?.[fiche.piece] ?? null;
    const m = medailles(fiche, etat);
    if (etat === null) aFaire += 1;
    return {
      rang: i + 1,
      fiche,
      nom: pieces.find((p) => p.id === fiche.piece)?.nom ?? fiche.piece,
      etat,
      ouverte: etat !== null || aFaire <= regles.ouvertes,
      medailles: m,
      reste: (etat === null ? fiche.tx : 0) + (3 - compter(m)) * regles.medaille_tx,
    };
  });
}

/** L'épreuve à proposer : la première pas encore réussie, sinon la première à qui il manque une médaille. */
export function prochaine(liste: Epreuve[]): Epreuve | null {
  return liste.find((e) => e.etat === null) ?? liste.find((e) => compter(e.medailles) < 3) ?? null;
}
