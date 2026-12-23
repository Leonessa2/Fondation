// D1498 · Après la construction : range les fichiers du replay de combat dans un dossier dont le nom suit leur contenu.
// Cloudflare fait garder les .js, .bin et .webp quatre heures aux navigateurs, même quand le serveur demande de les
// revérifier : après un envoi, l'ancien et le nouveau se mélangeaient et le replay ne démarrait plus. Les pages gardent
// leur adresse (/combat/cinema.html, jamais mise en cache) et prennent tout le reste dans le dossier de leur version.
// D1651 : de même pour la descente du mécha (/excavation/index.html).
import { createHash } from 'node:crypto';
import { copyFileSync, mkdirSync, readdirSync, readFileSync, renameSync, statSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

function fichiers(dossier) {
  return readdirSync(dossier)
    .sort()
    .flatMap((nom) => {
      const chemin = join(dossier, nom);
      return statSync(chemin).isDirectory() ? fichiers(chemin) : [chemin];
    });
}

for (const sorte of ['combat', 'excavation']) {
  const racine = fileURLToPath(new URL(`../dist/${sorte}/`, import.meta.url));
  const empreinte = createHash('sha256');
  for (const chemin of fichiers(racine)) empreinte.update(chemin.slice(racine.length)).update(readFileSync(chemin));
  const version = empreinte.digest('hex').slice(0, 10);

  const noms = readdirSync(racine);
  mkdirSync(join(racine, version));
  for (const nom of noms) {
    const page = join(racine, nom);
    if (!nom.endsWith('.html')) {
      renameSync(page, join(racine, version, nom));
      continue;
    }
    // Le replay 3D passe à l'ancien (replay.html) par une adresse relative : il doit le trouver dans le même dossier.
    copyFileSync(page, join(racine, version, nom));
    const texte = readFileSync(page, 'utf8');
    if (texte.split('<head>').length !== 2) throw new Error(`${nom} : balise <head> introuvable`);
    writeFileSync(page, texte.replace('<head>', `<head>\n<base href="/${sorte}/${version}/">`));
  }
  console.log(`${sorte} : ${noms.length} fichiers et dossiers rangés dans /${sorte}/${version}/.`);
}
