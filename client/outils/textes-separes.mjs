// Les textes du jeu (src/textes/fr.json), préparés à la construction.
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';

// D1518 : la typographie française des textes du jeu. Un « : », un « ? », un guillemet fermant ou une unité (« 60 TX »)
// ne passe jamais seul à la ligne : son espace devient insécable. Fait ici, une fois, pour écrire fr.json au naturel.
const typographie = (source) =>
  source
    .replace(/(?<=\S) (?=[:;!?»])/g, '\u00a0')
    .replace(/« /g, '«\u00a0')
    .replace(/(?<=[\d}]) (?=(?:TX|Ax|kg|MW|km|CPU|%)(?![\wÀ-ÿ]))/g, '\u00a0');

// D1901 : les textes du jeu (les trois quarts du poids de l'accueil) ne partent qu'avec le jeu. fr.json reste un seul fichier,
// importé partout de la même façon ; ici, un module qui n'emploie que les textes de l'accueil et des formulaires ne reçoit
// que ceux-là. Au moindre doute, il reçoit tout.
const FICHIER_TEXTES = resolve('src/textes/fr.json');
const DOIGT = resolve('src/lib/doigt.ts').replaceAll('\\', '/');
const TEXTES = '\0textes:';
const sansJeu = (importeur) => {
  const source = readFileSync(importeur.split('?')[0], 'utf8');
  const usages = source.replace(/textes\/fr\.json/g, '').replace(/import textes from .*/, '').matchAll(/\btextes\b(\??\.(\w+))?/g);
  return /import textes from /.test(source) && [...usages].every((u) => u[2] !== undefined && u[2] !== 'jeu');
};
export const textesSepares = {
  name: 'textes-separes',
  enforce: 'pre',
  resolveId(source, importeur) {
    if (source.startsWith(TEXTES)) return source;
    if (!importeur || !source.endsWith('/textes/fr.json')) return null;
    return TEXTES + (sansJeu(importeur) ? 'accueil' : 'tout');
  },
  load(id) {
    if (!id.startsWith(TEXTES)) return null;
    this.addWatchFile(FICHIER_TEXTES);
    if (id.endsWith('tout'))
      return `import accueil from '${TEXTES}accueil';import jeu from '${TEXTES}jeu';export default {...accueil,jeu};`;
    const { jeu, ...accueil } = JSON.parse(typographie(readFileSync(FICHIER_TEXTES, 'utf8')));
    const partie = JSON.stringify(JSON.stringify(id.endsWith('jeu') ? jeu : accueil));
    return `import { pourCetAppareil } from ${JSON.stringify(DOIGT)};export default pourCetAppareil(JSON.parse(${partie}));`;
  },
};
