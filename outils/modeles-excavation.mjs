// D1651 : prépare les modèles du mécha pour le serveur : node outils/modeles-excavation.mjs <synty.js de la maquette> <dossier>
// Écrit `excavation.json` (les pièces, les dessins) et `excavation.bin` (les points, compressés) dans ce dossier, celui de
// `MODELES_DOSSIER` (à défaut, `modeles` dans `CARTES_DOSSIER`). Jamais dans le dépôt : la licence l'interdit.
import { createHash } from 'node:crypto';
import { mkdirSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

const [source, dossier] = process.argv.slice(2);
if (!source || !dossier) throw new Error('usage : node outils/modeles-excavation.mjs <synty.js> <dossier>');
const { SYNTY } = await import(pathToFileURL(resolve(source)).href);
const { z, ...tete } = SYNTY;
const points = Buffer.from(z, 'base64');
const version = createHash('sha256').update(points).update(JSON.stringify(tete)).digest('hex').slice(0, 10);
mkdirSync(dossier, { recursive: true });
writeFileSync(join(dossier, 'excavation.bin'), points);
writeFileSync(join(dossier, 'excavation.json'), JSON.stringify({ version, ...tete }));
console.log(`Modèles ${version} : ${Math.round(points.length / 1024)} Ko de points.`);
