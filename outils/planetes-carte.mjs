// Les lieux des autres planètes, pour la carte d'une planète visitée : client/src/lib/planetes-carte.json, écrit depuis
// donnees/carte*.toml. L'ordre compte : c'est par leur rang que le serveur connaît les Superviseurs (D1843 : le fichier avait
// gardé d'anciens plans, et « Superviseur 18 » envoyait la flotte au voisin).
// node outils/planetes-carte.mjs             écrit le fichier
// node outils/planetes-carte.mjs --verifier  échoue s'il n'est plus à jour (npm run verifier)
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const RACINE = path.join(path.dirname(fileURLToPath(import.meta.url)), '..');
const SORTIE = path.join(RACINE, 'client/src/lib/planetes-carte.json');
const lire = (f) => fs.readFileSync(path.join(RACINE, 'donnees', f), 'utf8').replace(/\r\n/g, '\n');

const planetes = [...lire('metropole.toml').matchAll(/\n\[\[planete\]\]\nid = "(\w+)"[\s\S]*?\nvilles = \[([^\]]*)\]/g)].map((m) => ({ id: m[1], villes: [...m[2].matchAll(/"(\w+)"/g)].map((v) => v[1]) }));
const point = (texte, cle, ou) => {
  const m = texte.match(new RegExp(`\\n${cle} = \\[([\\d.]+), ([\\d.]+)\\]`));
  if (!m) throw new Error(`${ou} : ${cle} introuvable`);
  return [Number(m[1]), Number(m[2])];
};
const points = (texte, cle, ou) => {
  const m = texte.match(new RegExp(`\\n${cle} = \\[\\n([\\s\\S]*?)\\n\\]`));
  if (!m) throw new Error(`${ou} : ${cle} introuvable`);
  return [...m[1].matchAll(/\[([\d.]+), ([\d.]+)\]/g)].map((x) => [Number(x[1]), Number(x[2])]);
};

const tout = {};
for (const { id, villes } of planetes) {
  const f = id === 'teide' ? 'carte.toml' : `carte_${id}.toml`;
  if (!fs.existsSync(path.join(RACINE, 'donnees', f))) continue;
  const texte = lire(f);
  const bourgs = texte.slice(texte.indexOf('\n[villes]'));
  tout[id] = { capitale: point(texte, 'capitale', f), metropoles: villes.map((v) => point(bourgs, v, f)), superviseurs: points(texte, 'superviseurs', f), ruches: points(texte, 'ruches', f) };
}
const json = `${JSON.stringify(tout)}\n`;
if (process.argv.includes('--verifier')) {
  if (fs.readFileSync(SORTIE, 'utf8').replace(/\r\n/g, '\n') !== json) {
    console.error('planetes-carte.json n’est plus à jour : node outils/planetes-carte.mjs');
    process.exit(1);
  }
  console.log(`Cartes des planètes : ${Object.keys(tout).length} à jour.`);
} else {
  fs.writeFileSync(SORTIE, json);
  console.log(Object.entries(tout).map(([id, p]) => `${id} ${p.metropoles.length} Métropoles, ${p.superviseurs.length} Superviseurs, ${p.ruches.length} ruches`).join('\n'));
}
