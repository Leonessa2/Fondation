// D1498 · Après la construction : range les fichiers du replay de combat dans un dossier dont le nom suit leur contenu.
// Cloudflare fait garder les .js, .bin et .webp quatre heures aux navigateurs, même quand le serveur demande de les
// revérifier : après un envoi, l'ancien et le nouveau se mélangeaient et le replay ne démarrait plus. Les pages gardent
// leur adresse (/combat/cinema.html, jamais mise en cache) et prennent tout le reste dans le dossier de leur version.
// D1651 : de même pour la descente du mécha (/excavation/index.html).
import { createHash } from 'node:crypto';
import { copyFileSync, mkdirSync, readdirSync, readFileSync, renameSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';

function fichiers(dossier) {
  return readdirSync(dossier)
    .sort()
    .flatMap((nom) => {
      const chemin = join(dossier, nom);
      return statSync(chemin).isDirectory() ? fichiers(chemin) : [chemin];
    });
}

// D1907 : la page demande d'un coup tout ce dont elle a besoin. Sans cela, le navigateur découvrait les morceaux l'un derrière
// l'autre, un aller-retour avec le serveur à chaque fois.
const IMAGES = { excavation: /^images[\\/](colonie|envol)-/ };
/** Et ce qu'elle demandera juste après. */
const SUITE = { excavation: ['enregistres.js'] };

/** Les morceaux qu'une page charge à son ouverture, de proche en proche. */
function morceaux(racine, texte) {
  const vus = new Set();
  const suivre = (chemin) => {
    if (vus.has(chemin)) return;
    vus.add(chemin);
    for (const [, vers] of readFileSync(chemin, 'utf8').matchAll(/^\s*(?:import|export)\s[^'"]*?from\s*['"](\.[^'"]+)['"]/gm)) suivre(join(dirname(chemin), vers));
  };
  for (const [, page] of texte.matchAll(/<script type="module" src="([^"]+)"/g)) suivre(join(racine, page));
  return [...vus].map((chemin) => relative(racine, chemin).replaceAll('\\', '/'));
}
function enAvance(sorte, racine, texte) {
  const modules = morceaux(racine, texte).filter((nom) => !texte.includes(`rel="modulepreload" href="${nom}"`));
  const images = IMAGES[sorte] ? fichiers(racine).map((chemin) => relative(racine, chemin)).filter((nom) => IMAGES[sorte].test(nom)) : [];
  return [
    ...modules.map((nom) => `<link rel="modulepreload" href="${nom}">`),
    ...images.map((nom) => `<link rel="preload" as="fetch" crossorigin href="${nom.replaceAll('\\', '/')}">`),
    ...(SUITE[sorte] ?? []).map((nom) => `<link rel="prefetch" href="${nom}">`),
  ].join('');
}

for (const sorte of ['combat', 'excavation']) {
  const racine = fileURLToPath(new URL(`../dist/${sorte}/`, import.meta.url));
  const empreinte = createHash('sha256');
  for (const chemin of fichiers(racine)) empreinte.update(chemin.slice(racine.length)).update(readFileSync(chemin));
  const version = empreinte.digest('hex').slice(0, 10);

  const noms = readdirSync(racine);
  const pages = new Map();
  for (const nom of noms.filter((n) => n.endsWith('.html'))) {
    const texte = readFileSync(join(racine, nom), 'utf8');
    if (texte.split('<head>').length !== 2 || texte.split('</title>').length !== 2) throw new Error(`${nom} : balises <head> et <title> introuvables`);
    // L'adresse de base d'abord : ce qui suit s'y rapporte.
    pages.set(nom, texte.replace('<head>', `<head>\n<base href="/${sorte}/${version}/">`).replace('</title>', `</title>\n${enAvance(sorte, racine, texte)}`));
  }
  mkdirSync(join(racine, version));
  for (const nom of noms) {
    const page = join(racine, nom);
    if (!nom.endsWith('.html')) {
      renameSync(page, join(racine, version, nom));
      continue;
    }
    // Le replay 3D passe à l'ancien (replay.html) par une adresse relative : il doit le trouver dans le même dossier.
    copyFileSync(page, join(racine, version, nom));
    writeFileSync(page, pages.get(nom));
  }
  console.log(`${sorte} : ${noms.length} fichiers et dossiers rangés dans /${sorte}/${version}/.`);
}
