// Ajoute à donnees/carte*.toml les bastions du front de l'Essaim (D294, D848, D861), placés une fois pour toutes par
// l'outil de cartes (retouche D327, `bastions.json`) : ne rien recalculer ici, seulement relier chaque bastion actif
// aux ruches de la carte qu'il tient. À relancer quand les cartes sont refaites :
//   node outils/bastions.mjs ../cartes-jeu/teide/bastions.json donnees/carte.toml
// (D1011 : bastion actif devant, Superviseur derrière ; lu dans le paquet à 12 états de cartes-jeu, D1013)
// Le bloc entre les deux lignes « bastions » du fichier est remplacé à chaque passage.
import { readFileSync, writeFileSync } from 'node:fs';

const [source, sortie] = process.argv.slice(2);
const { bastions } = JSON.parse(readFileSync(source, 'utf8'));
let texte = readFileSync(sortie, 'utf8');

// Les ruches et la taille de la carte, lues dans le fichier de carte (même repère que l'outil de cartes).
const nombre = (cle) => Number(texte.match(new RegExp(`^${cle} = ([0-9.]+)`, 'm'))[1]);
const largeur = nombre('largeur');
const hauteur = nombre('hauteur');
const bloc = texte.match(/^ruches = \[([\s\S]*?)\n\]/m)[1];
const ruches = [...bloc.matchAll(/\[([-0-9.]+),\s*([-0-9.]+)\]/g)].map((m) => [Number(m[1]), Number(m[2])]);
const ecart = (a, b) => {
  const dx = Math.min(Math.abs(a[0] - b[0]), largeur - Math.abs(a[0] - b[0]));
  const dy = Math.min(Math.abs(a[1] - b[1]), hauteur - Math.abs(a[1] - b[1]));
  return Math.hypot(dx, dy);
};
const rucheDe = (point) => {
  let meilleure = -1;
  let d = Infinity;
  ruches.forEach((r, i) => {
    const e = ecart(r, point);
    if (e < d) [meilleure, d] = [i, e];
  });
  // La retouche D327 a pu décaler un peu une couvée : jusqu'à 60 u (6 km), c'est la même.
  if (d > 60) throw new Error(`couvée ${point} : aucune ruche de la carte à moins de 60 u (${d.toFixed(1)})`);
  if (d > 3) console.log(`  couvée ${point} → ruche ${meilleure}, décalée de ${d.toFixed(0)} u`);
  return meilleure;
};

// Des noms provisoires, dans l'ordre (PROVISOIRE, Q-K113) : les trois premiers sont ceux de la maquette.
const NOMS = [
  'Halden', 'Ferro', 'Corne', 'Brisant', 'Vigie', 'Basalte', 'Rempart', 'Talus', 'Cendre', 'Givre',
  'Orage', 'Granit', 'Phare', 'Borne', 'Ancre', 'Écueil', 'Falaise', 'Silex', 'Rocaille', 'Sentinelle',
  'Brasier', 'Bastide', 'Môle', 'Jalon', 'Butte', 'Récif', 'Fanal', 'Herse', 'Glacis', 'Cairn',
  'Balise', 'Contrefort', 'Digue', 'Estoc', 'Fortin', 'Garde', 'Hune', 'Tertre', 'Vigile', 'Zénith',
  'Ravelin', 'Redoute', 'Barbacane', 'Casemate', 'Échauguette', 'Poterne',
];

const DEBUT = '# --- bastions (outils/bastions.mjs) ---';
const FIN = '# --- fin des bastions ---';
const lignes = [
  DEBUT,
  "# Les bastions du front de l'Essaim (D294, D848, D861) : actifs (devant une couvée, ou loin du grand nid pour garder",
  '# une Métropole ou la Capitale) et de repli (un pour deux actifs). ruches = les ruches de la carte que tient un actif ;',
  '# couvre = les actifs (numéros de ce bloc, à partir de 1) que garde un repli. Tirés de bastions.json : ne pas retoucher.',
];
bastions.forEach((b, i) => {
  lignes.push('', '[[bastion]]', `nom = "${NOMS[i % NOMS.length]}"`, `point = [${b.x.toFixed(1)}, ${b.y.toFixed(1)}]`);
  if (b.type === 'repli') {
    lignes.push('genre = "repli"', `couvre = [${(b.couvre ?? []).map((n) => n + 1).join(', ')}]`);
  } else if (b.face === 'grand nid') {
    lignes.push('genre = "nid"');
  } else {
    const tenues = [...new Set((b.couvees ?? [b.couvee]).map(rucheDe))];
    lignes.push('genre = "actif"', `ruches = [${tenues.join(', ')}]`);
  }
});
lignes.push(FIN);

const debut = texte.indexOf(DEBUT);
if (debut >= 0) {
  const fin = texte.indexOf(FIN, debut);
  texte = texte.slice(0, debut).trimEnd() + '\n' + (fin >= 0 ? texte.slice(fin + FIN.length) : '');
}
// Avant le bloc des emplacements, que outils/emplacements.mjs remet à la fin du fichier.
const emplacements = texte.indexOf('# --- emplacements (outils/emplacements.mjs) ---');
const bloc2 = `${lignes.join('\n')}\n`;
texte =
  emplacements >= 0
    ? `${texte.slice(0, emplacements).trimEnd()}\n\n${bloc2}\n${texte.slice(emplacements)}`
    : `${texte.trimEnd()}\n\n${bloc2}`;
writeFileSync(sortie, texte);
console.log(`${bastions.length} bastions écrits dans ${sortie}`);
