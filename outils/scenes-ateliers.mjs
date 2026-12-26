// Copie dans le client les scènes de la maquette `maquettes/atelier-idees/scenes-ateliers/` (D1230) : le moteur et ses images
// fixes. À relancer après chaque retouche de la maquette : node outils/scenes-ateliers.mjs [dossier de la maquette]
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ici = path.dirname(fileURLToPath(import.meta.url)), maquette = process.argv[2] ?? path.join(ici, '../../maquettes/atelier-idees/scenes-ateliers');
const copier = (de, vers, fin) => { fs.mkdirSync(vers, { recursive: true }); for (const f of fs.readdirSync(de).filter((x) => x.endsWith(fin))) { fs.copyFileSync(path.join(de, f), path.join(vers, f)); console.log(f, fs.statSync(path.join(vers, f)).size); } };
copier(path.join(maquette, 'moteur'), path.join(ici, '../client/src/lib/scenes/ateliers'), '.js');
copier(path.join(maquette, 'moteur'), path.join(ici, '../client/src/lib/scenes/ateliers'), '.webp'); // le paysage du Quai
copier(path.join(maquette, 'images'), path.join(ici, '../client/src/images/scenes'), '.webp');
copier(path.join(maquette, 'images/lm'), path.join(ici, '../client/src/images/scenes'), '.webp');
