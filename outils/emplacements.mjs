// Ajoute à donnees/carte.toml les emplacements du lancement d'une planète (D291, D292) : les 80 places
// où s'installent les premiers colons, dans l'ordre d'arrivée. Lus dans cartes-jeu (ne rien recalculer) :
//   node outils/emplacements.mjs ../cartes-jeu/teide donnees/carte.toml
// Le bloc entre les deux lignes « emplacements » du fichier est remplacé à chaque passage.
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const [dossier, sortie] = process.argv.slice(2);
const lieux = JSON.parse(readFileSync(join(dossier, 'lieux.json'), 'utf8')).lieux;
const gisements = JSON.parse(readFileSync(join(dossier, 'gisements.json'), 'utf8')).gisements;
const parId = new Map(lieux.map((l) => [l.id, l]));
const lancement = gisements.filter((g) => g.lancement).sort((a, b) => a.ordre - b.ordre);
if (lancement.length === 0) throw new Error('aucun emplacement de lancement');

const DEBUT = '# --- emplacements (outils/emplacements.mjs) ---';
const FIN = '# --- fin des emplacements ---';
const lignes = [
  DEBUT,
  '# Les emplacements du lancement (D291, D292) : le serveur donne à chaque nouveau colon le premier libre,',
  "# dans cet ordre (territoire de la Métropole 1, puis 2, puis 3). lieu = numéro dans cartes-jeu/<planète>/lieux.json ;",
  '# metropole = la Métropole de rattachement (1 à 3) ; volume et rare = les codes des roches de ses deux gisements (D277, D279). Ne pas retoucher à la main.',
];
for (const g of lancement) {
  const l = parId.get(g.lieu);
  if (!l || l.type !== 'base') throw new Error(`lieu ${g.lieu} : pas une base`);
  lignes.push(
    '',
    '[[emplacement]]',
    `lieu = ${l.id}`,
    `ordre = ${g.ordre}`,
    `point = [${l.x.toFixed(1)}, ${l.y.toFixed(1)}]`,
    `metropole = ${l.metropole}`,
    `volume = "${g.volume}"`,
    `rare = "${g.rare}"`,
  );
}
lignes.push(FIN);

let texte = readFileSync(sortie, 'utf8');
const debut = texte.indexOf(DEBUT);
if (debut >= 0) {
  const fin = texte.indexOf(FIN, debut);
  const suite = fin >= 0 ? texte.slice(fin + FIN.length) : '';
  texte = texte.slice(0, debut).trimEnd() + '\n' + suite;
}
writeFileSync(sortie, `${texte.trimEnd()}\n\n${lignes.join('\n')}\n`);
console.log(`${lancement.length} emplacements écrits dans ${sortie}`);
