// D1905 : une photo montrée en petit se télécharge en petit. Les photos des enseignes font 1 280 px : sur une carte de la
// Métropole, elles s'affichent sur 200 à 580 px. Leur vignette (640 px, assez pour un écran de téléphone fin) pèse cinq
// fois moins ; la grande photo reste pour la page de l'enseigne. `rail_*` : les boutons de la colonne de gauche (320 px).

const FICHIERS = import.meta.glob<string>('../images/vignettes/*.webp', { eager: true, query: '?url', import: 'default' });

/** La vignette de cette image ; `sinon` : la grande, quand elle n'en a pas. */
export function vignette(nom: string, sinon = ''): string {
  return FICHIERS[`../images/vignettes/${nom}.webp`] ?? sinon;
}
