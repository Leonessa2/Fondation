// D1498 · Après la construction : range les fichiers du replay de combat dans un dossier dont le nom suit leur contenu.
// Cloudflare fait garder les .js, .bin et .webp quatre heures aux navigateurs, même quand le serveur demande de les
// revérifier : après un envoi, l'ancien et le nouveau se mélangeaient et le replay ne démarrait plus. Les pages gardent
// leur adresse (/combat/cinema.html, jamais mise en cache) et prennent tout le reste dans le dossier de leur version.
import { createHash } from 'node:crypto';
import { copyFileSync, mkdirSync, readdirSync, readFileSync, renameSync, statSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const DOSSIER = fileURLToPath(new URL('../dist/combat/', import.meta.url));

function fichiers(dossier) {
  return readdirSync(dossier)
    .sort()
    .flatMap((nom) => {
      const chemin = join(dossier, nom);
      return statSync(chemin).isDirectory() ? fichiers(chemin) : [chemin];
    });
}

const empreinte = createHash('sha256');
for (const chemin of fichiers(DOSSIER)) empreinte.update(chemin.slice(DOSSIER.length)).update(readFileSync(chemin));
const version = empreinte.digest('hex').slice(0, 10);

const noms = readdirSync(DOSSIER);
mkdirSync(join(DOSSIER, version));
for (const nom of noms) {
  const page = join(DOSSIER, nom);
  if (!nom.endsWith('.html')) {
    renameSync(page, join(DOSSIER, version, nom));
    continue;
  }
  // Le replay 3D passe à l'ancien (replay.html) par une adresse relative : il doit le trouver dans le même dossier.
  copyFileSync(page, join(DOSSIER, version, nom));
  const texte = readFileSync(page, 'utf8');
  if (texte.split('<head>').length !== 2) throw new Error(`${nom} : balise <head> introuvable`);
  writeFileSync(page, texte.replace('<head>', `<head>\n<base href="/combat/${version}/">`));
}
console.log(`Replay : ${noms.length} fichiers et dossiers rangés dans /combat/${version}/.`);
