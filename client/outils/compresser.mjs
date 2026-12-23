// Après la construction : prépare une copie compressée (.br et .gz) de chaque fichier texte,
// et des modèles 3D du replay (.bin, D1710 : ils partaient bruts, trois fois trop lourds).
// Le serveur envoie directement ces copies : aucune compression à faire à chaque visite,
// ce qui épargne le processeur du VPS.
import { readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { extname, join } from 'node:path';
import { brotliCompressSync, constants, gzipSync } from 'node:zlib';

const DOSSIER = new URL('../dist/', import.meta.url);
const EXTENSIONS = new Set(['.html', '.js', '.css', '.wasm', '.svg', '.json', '.txt', '.bin']);

function fichiers(dossier) {
  return readdirSync(dossier).flatMap((nom) => {
    const chemin = join(dossier, nom);
    return statSync(chemin).isDirectory() ? fichiers(chemin) : [chemin];
  });
}

let nombre = 0;
let avant = 0;
let apres = 0;
for (const chemin of fichiers(DOSSIER.pathname.replace(/^\/([A-Za-z]:)/, '$1'))) {
  if (!EXTENSIONS.has(extname(chemin))) continue;
  const contenu = readFileSync(chemin);
  if (contenu.length < 512) continue;
  const br = brotliCompressSync(contenu, {
    params: { [constants.BROTLI_PARAM_QUALITY]: 11, [constants.BROTLI_PARAM_SIZE_HINT]: contenu.length },
  });
  writeFileSync(`${chemin}.br`, br);
  writeFileSync(`${chemin}.gz`, gzipSync(contenu, { level: 9 }));
  nombre += 1;
  avant += contenu.length;
  apres += br.length;
}
console.log(`Compression : ${nombre} fichiers, ${Math.round(avant / 1024)} Ko → ${Math.round(apres / 1024)} Ko (brotli).`);
