// D1629 · Après la construction : ajoute l'empreinte de chaque fichier de la Façonneuse à son adresse (`montage.js?v=…`).
// Même raison que D1498 : Cloudflare fait garder les .js et .css quatre heures aux navigateurs. Sans cela, après un envoi,
// le nouveau jeu ouvrait l'ancienne page de montage. La page elle-même n'est jamais mise en cache.
import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const DOSSIER = new URL('../dist/faconneuse/', import.meta.url);
const page = fileURLToPath(new URL('index.html', DOSSIER));

let nombre = 0;
const texte = readFileSync(page, 'utf8').replace(/((?:src|href)=")([\w-]+\.(?:js|css))"/g, (_, avant, nom) => {
  nombre += 1;
  const version = createHash('sha256').update(readFileSync(new URL(nom, DOSSIER))).digest('hex').slice(0, 10);
  return `${avant}${nom}?v=${version}"`;
});
if (nombre === 0) throw new Error('Façonneuse : aucun fichier trouvé dans index.html');
writeFileSync(page, texte);
console.log(`Façonneuse : ${nombre} fichiers datés dans index.html.`);
