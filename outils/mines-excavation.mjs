// D1651 : écrit `donnees/mines.json`, le contenu de chaque cube des étages qui se creusent (moteur : `excavation.rs`).
// La mine se fabrique dans le navigateur (`client/public/excavation/mine.js`) à partir d'un numéro ; le serveur, lui, garde
// ce qu'elle contient, pour tenir les comptes. À relancer si la fabrication change : node outils/mines-excavation.mjs
// `--verifier` : ne rien écrire, échouer si le fichier n'est plus à jour.
import { readFileSync, writeFileSync } from 'node:fs';
import { Mine } from '../client/public/excavation/mine.js';
import { ETAGES } from '../client/public/excavation/regles.js';

export const VARIANTES = 8;
const LETTRES = { 0: 'v', 1: 't', 2: 'c', 3: 'f', 5: 'i', 7: 'r' };
const FICHIER = new URL('../donnees/mines.json', import.meta.url);

/** Une suite de cases, en répétitions : « 1288v26r1t… ». */
function suite(cases) {
  let texte = '';
  for (let i = 0; i < cases.length; ) {
    let n = 1;
    while (cases[i + n] === cases[i]) n++;
    texte += n + LETTRES[cases[i]];
    i += n;
  }
  return texte;
}

const etages = [];
for (let e = 1; e < ETAGES.length; e++) {
  const variantes = [];
  for (let g = 1; g <= VARIANTES; g++) {
    const mine = new Mine(g);
    if (e > 1) {
      mine.bas = e - 1;
      mine.amenager(e - 1);
    }
    mine.semer(e, g + e * 101);
    variantes.push(suite(mine.reg.cases));
  }
  etages.push({ m: ETAGES[e].m, variantes });
}
const texte = JSON.stringify(etages, null, 1) + '\n';
if (process.argv.includes('--verifier')) {
  if (readFileSync(FICHIER, 'utf8').replace(/\r\n/g, '\n') !== texte) throw new Error('donnees/mines.json : à refaire avec outils/mines-excavation.mjs');
  console.log('Mines de l’Excavation : à jour.');
} else {
  writeFileSync(FICHIER, texte);
  console.log(`Mines de l’Excavation : ${etages.length} étages, ${VARIANTES} mines chacun, ${Math.round(texte.length / 1024)} Ko.`);
}
