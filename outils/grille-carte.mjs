// Convertit les cartes officielles d'une planète (cartes-jeu/<planète>/, paquet à 12 états D1013) en un seul fichier
// compact pour le moteur, donnees/grilles_<planète>.bin, et ses trajets de référence dans donnees/essais_cartes.json :
//   node outils/grille-carte.mjs            (les 12 planètes)
//   node outils/grille-carte.mjs teide aliare
// Ne rien recalculer : tout est lu dans le paquet.
//
// Contenu de grilles_<planète>.bin, dans l'ordre :
//   « FGR1 », puis un octet : le nombre de barrages n (D1004 : 3) ;
//   les 12 grilles de passage (D299), saison par saison (printemps, été, automne, hiver), marée A, mi, B ;
//   les ruptures (D299, D1005) : pour chaque barrage 1..n, les 12 états dans le même ordre ;
//   les 4 forêts denses (D1002, D1010), une par saison ;
//   les montagnes (D1795), les mêmes en toute saison : 1 = flanc, 2 = haute montagne.
// Chaque bloc : sa longueur en octets (u32 petit-boutiste), puis des suites de cases identiques, de gauche à droite
// puis de haut en bas (480 × 300) : un octet = sorte (2 bits de gauche) et nombre (6 bits) ; nombre 0 = la longueur
// est dans les deux octets suivants (grand-boutiste).
// Sortes : grille 0 = infranchissable, 1 = normale, 2 = lente ; rupture : pareil, 3 = case inchangée ; forêt 1 = dense.
import { readFileSync, writeFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { lirePngGris, PLANETES, SAISONS, MAREES } from './png-gris.mjs';

const racine = new URL('..', import.meta.url).pathname.replace(/^\/([A-Z]:)/, '$1');
const planetes = process.argv.length > 2 ? process.argv.slice(2) : PLANETES;
const W = 480;
const H = 300;
// Codes de case (carte.json) : 0 et 5 libres, 1 et 4 lents, le reste infranchissable.
const SORTE = (code) => (code === 0 || code === 5 ? 1 : code === 1 || code === 4 ? 2 : 0);

function suites(valeurs) {
  const octets = [];
  for (let i = 0; i < valeurs.length; ) {
    const s = valeurs[i];
    let n = 1;
    while (i + n < valeurs.length && n < 65535 && valeurs[i + n] === s) n++;
    if (n < 64) octets.push((s << 6) | n);
    else octets.push(s << 6, n >> 8, n & 255);
    i += n;
  }
  const bloc = Buffer.alloc(4 + octets.length);
  bloc.writeUInt32LE(octets.length, 0);
  Buffer.from(octets).copy(bloc, 4);
  return bloc;
}

function image(dossier, fichier) {
  const im = lirePngGris(join(dossier, fichier));
  if (im.largeur !== W || im.hauteur !== H) throw new Error(`${fichier} : ${im.largeur} × ${im.hauteur} au lieu de ${W} × ${H}`);
  return im.px;
}

/** D1795 : les montagnes : les cases de montagne de l'été (sans neige), et les cases fermées qui sont hautes (pas la mer). */
const HAUTE = 60; // relief.png : 0..255 pour 0..1,25 unité de relief ; une case fermée de mer ou de marais reste sous 60
function montagnes(dossier, ete) {
  const r = lirePngGris(join(dossier, 'relief.png'));
  const pas = r.largeur / W;
  return ete.map((code, i) => {
    if (code === 1) return 1;
    if (code !== 2) return 0;
    const [x, y] = [i % W, Math.floor(i / W)];
    let [somme, n] = [0, 0];
    for (let b = Math.floor(y * pas); b < (y + 1) * pas; b++) for (let a = Math.floor(x * pas); a < (x + 1) * pas; a++, n++) somme += r.px[b * r.largeur + a];
    return somme / n >= HAUTE ? 2 : 0;
  });
}

const cheminEssais = join(racine, 'donnees', 'essais_cartes.json');
const essais = existsSync(cheminEssais) ? JSON.parse(readFileSync(cheminEssais, 'utf8')) : {};

for (const planete of planetes) {
  const dossier = join(racine, '..', 'cartes-jeu', planete);
  const blocs = [];
  const grilles = {};
  for (const s of SAISONS)
    for (const m of MAREES) {
      grilles[`${s}_${m}`] = image(dossier, `grille_${s}_${m}.png`);
      blocs.push(suites(grilles[`${s}_${m}`].map(SORTE)));
    }
  let barrages = 0;
  while (existsSync(join(dossier, `rupture${barrages + 1}_ete_mi.png`))) barrages++;
  let changees = 0;
  for (let n = 1; n <= barrages; n++)
    for (const s of SAISONS)
      for (const m of MAREES) {
        const avant = grilles[`${s}_${m}`];
        const rupture = image(dossier, `rupture${n}_${s}_${m}.png`).map((code, i) =>
          code === 255 || SORTE(code) === SORTE(avant[i]) ? 3 : SORTE(code),
        );
        changees += rupture.filter((v) => v !== 3).length;
        blocs.push(suites(rupture));
      }
  let foret = 0;
  for (const s of SAISONS) {
    const cases = image(dossier, `foret_dense_${s}_cases.png`).map((v) => (v ? 1 : 0));
    foret += cases.filter((v) => v).length;
    blocs.push(suites(cases));
  }
  const mont = montagnes(dossier, grilles['ete_mi']);
  blocs.push(suites(mont));
  const fichier = Buffer.concat([Buffer.from('FGR1', 'latin1'), Buffer.from([barrages]), ...blocs]);
  writeFileSync(join(racine, 'donnees', `grilles_${planete}.bin`), fichier);

  // Les 100 trajets de référence (calculés sur les grilles de compatibilité : <saison>_0 = mi, <saison>_1 = A).
  // de et vers : le rang du lieu dans lieux.json (pas son numéro) ; le trajet va de case à case.
  const lieux = JSON.parse(readFileSync(join(dossier, 'lieux.json'), 'utf8')).lieux;
  const liste = JSON.parse(readFileSync(join(dossier, 'essais.json'), 'utf8')).essais;
  essais[planete] = liste.map((e) => {
    const [saison, compat] = e.etat.split('_');
    const centre = (l) => [l.case[0] * 10 + 5, l.case[1] * 10 + 5];
    return [`${saison}_${compat === '1' ? 'A' : 'mi'}`, ...centre(lieux[e.de]), ...centre(lieux[e.vers]), Math.round(e.cout * 1000) / 100];
  });
  console.log(
    `${planete} : ${fichier.length} octets, ${barrages} barrages (${changees} cases changées), ${foret} cases de forêt dense, ${mont.filter((v) => v).length} de montagne, ${liste.length} essais`,
  );
}
const ordre = Object.fromEntries(PLANETES.filter((p) => essais[p]).map((p) => [p, essais[p]]));
writeFileSync(
  cheminEssais,
  `{\n${Object.entries(ordre)
    .map(([p, l]) => `  "${p}": [\n${l.map((e) => `    ${JSON.stringify(e)}`).join(',\n')}\n  ]`)
    .join(',\n')}\n}\n`,
);
