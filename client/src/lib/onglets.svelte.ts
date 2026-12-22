// L'onglet ouvert de chaque bâtiment, gardé le temps de la session (au téléphone aussi, où l'accordéon se referme), et les
// chemins qui arrivent droit au bon onglet (D1459).
import type { IdBatiment } from '../types/IdBatiment';
import { cheminBatiment, CHEMIN_RESUME } from './ecrans';
import { aller } from './etat.svelte';
import { selectionner } from './interface.svelte';

export const ouverts = $state<Record<string, string>>({});

/** Au téléphone, la liste des bâtiments revient à son Résumé à chaque demande. */
export const resume = $state({ demandes: 0 });

/** Le Résumé de la base, quel que soit l'onglet qui était ouvert. */
export function ouvrirResume(): void {
  selectionner(null);
  resume.demandes += 1;
  aller(CHEMIN_RESUME);
}

/** La page d'un bâtiment, sur son onglet Niveau. */
export function ouvrirNiveau(batiment: IdBatiment): void {
  ouverts[batiment] = 'niveau';
  aller(cheminBatiment(batiment));
}

/** D1502 : l'Appeau, au Périmètre. */
export function ouvrirAppeau(): void {
  ouverts.perimetre = 'appeau';
  aller(cheminBatiment('perimetre'));
}

/** Une rangée d'onglets qui défile garde l'onglet ouvert à l'écran, sans bouger la page. */
export function ongletVisible(rangee: HTMLElement, _actif: unknown) {
  const cadrer = () =>
    requestAnimationFrame(() => {
      const o = rangee.querySelector<HTMLElement>('.actif, [aria-selected="true"]');
      if (!o || rangee.scrollWidth <= rangee.clientWidth) return;
      const r = rangee.getBoundingClientRect();
      const a = o.getBoundingClientRect();
      rangee.scrollLeft += a.left - r.left - (r.width - a.width) / 2;
    });
  cadrer();
  return { update: cadrer };
}
