// D1367, D1478 : sur un écran tactile, on touche, on ne clique pas. Les textes du jeu sont écrits pour la souris ;
// ce module les met au doigt une fois pour toutes, dès leur chargement (outils/textes-separes.mjs), avant qu'une page les lise.

/** Une phrase écrite pour la souris, dite pour le doigt. */
export function auDoigt(texte: string): string {
  const maj = (c: string, mot: string) => (c === 'C' ? mot[0].toUpperCase() + mot.slice(1) : mot);
  return texte
    .replace(/([Cc])lique dessus/g, (_, c) => maj(c, 'appuie dessus'))
    .replace(/([Cc])lique sur eux/g, (_, c) => maj(c, 'touche-les'))
    .replace(/([Cc])lique( de nouveau)? sur /g, (_, c, encore = '') => `${maj(c, 'touche')}${encore} `)
    .replace(/([Cc])lique(?= )/g, (_, c) => maj(c, 'touche'))
    .replace(/([Cc])liquer(?= )/g, (_, c) => maj(c, 'toucher'))
    .replace(/en un clic/g, 'en un geste')
    .replace(/\bclic(?= sur )/g, 'appui')
    .replace(/, puis sur «/g, ', puis «');
}

function mettreAuDoigt(noeud: Record<string, unknown>): void {
  for (const [cle, valeur] of Object.entries(noeud)) {
    if (typeof valeur === 'string') noeud[cle] = auDoigt(valeur);
    else if (valeur !== null && typeof valeur === 'object') mettreAuDoigt(valeur as Record<string, unknown>);
  }
}

/** Les textes tels qu'ils se lisent sur cet appareil. */
export function pourCetAppareil<T extends Record<string, unknown>>(textes: T): T {
  if (window.matchMedia('(pointer: coarse)').matches) mettreAuDoigt(textes);
  return textes;
}
