// « Refaire » : les dernières fabrications lancées dans chaque atelier, gardées sur cet appareil, pour les relancer d'un clic.
import type { Donnees } from '../types/Donnees';
import type { VueBase } from '../types/VueBase';
import { jeu } from './base.svelte';
import { aRamener, type AvecFile, faisables, type Fiche, promis, recettesDe } from './ateliers';

const CLE = 'fondation.refaire';
const COMBIEN = 3;
type Faite = { recette: string; quantite: number };

function lire(): Record<string, Faite[]> {
  try {
    const lu: unknown = JSON.parse(localStorage.getItem(CLE) ?? '{}');
    return lu !== null && typeof lu === 'object' ? (lu as Record<string, Faite[]>) : {};
  } catch {
    return {};
  }
}
const faites = $state(lire());

/** Retient une commande qui vient de partir : la plus récente d'abord, une seule fois chacune. */
export function noterFabrication(batiment: AvecFile, recette: string, quantite: number): void {
  const cle = `${jeu.nom}:${batiment}`;
  faites[cle] = [{ recette, quantite }, ...(faites[cle] ?? []).filter((f) => f.recette !== recette)].slice(0, COMBIEN);
  try {
    localStorage.setItem(CLE, JSON.stringify(faites));
  } catch {
    // Stockage plein ou interdit : la liste vaut jusqu'à la fermeture de la page.
  }
}

/** Les dernières fabrications de cet atelier, et combien on peut en refaire avec ce qu'on a (au plus autant qu'alors). */
export function aRefaire(c: Donnees, vue: VueBase, batiment: AvecFile): (Faite & { ramener: ReturnType<typeof aRamener> })[] {
  return (faites[`${jeu.nom}:${batiment}`] ?? []).flatMap((f) => {
    if (batiment === 'fonderie') {
      const r = c.production.fonderie.recette.find((x) => x.id === f.recette);
      if (!r) return [];
      const max = Math.floor(Math.max(0, (vue.etat.entrepot[r.entree] ?? 0) - promis(c, vue, 'fonderie', r.entree)) / (r.kg ?? c.production.fonderie.minerai_par_lingot) + 1e-9);
      return [{ recette: f.recette, quantite: Math.min(f.quantite, max), ramener: [] }];
    }
    const [piece, metal] = f.recette.split(':');
    const r: Fiche | undefined = recettesDe(c, vue, batiment, metal ? { [piece]: metal } : {}).find((x) => x.id === f.recette);
    if (!r) return [];
    const quantite = Math.min(f.quantite, faisables(c, vue, batiment, r));
    return [{ recette: f.recette, quantite, ramener: quantite > 0 ? aRamener(vue, batiment, r, quantite) : [] }];
  });
}
