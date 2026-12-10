// Lit une image PNG 8 bits en gris (les grilles, ruptures, forêts et relief des cartes officielles, cartes-jeu/<planète>/) :
// rend { largeur, hauteur, px } avec une valeur par pixel, ligne 0 en haut. Sans dépendance.
import { readFileSync } from 'node:fs';
import { inflateSync } from 'node:zlib';

export function lirePngGris(chemin) {
  const png = readFileSync(chemin);
  let largeur = 0;
  let hauteur = 0;
  const morceaux = [];
  for (let i = 8; i < png.length; ) {
    const taille = png.readUInt32BE(i);
    const nom = png.toString('latin1', i + 4, i + 8);
    const corps = png.subarray(i + 8, i + 8 + taille);
    if (nom === 'IHDR') {
      largeur = corps.readUInt32BE(0);
      hauteur = corps.readUInt32BE(4);
      if (corps[8] !== 8 || corps[9] !== 0 || corps[12] !== 0) throw new Error(`${chemin} : image grise 8 bits attendue`);
    } else if (nom === 'IDAT') morceaux.push(corps);
    i += 12 + taille;
  }
  const brut = inflateSync(Buffer.concat(morceaux));
  const px = new Uint8Array(largeur * hauteur);
  for (let y = 0; y < hauteur; y++) {
    const filtre = brut[y * (largeur + 1)];
    for (let x = 0; x < largeur; x++) {
      const a = x > 0 ? px[y * largeur + x - 1] : 0;
      const b = y > 0 ? px[(y - 1) * largeur + x] : 0;
      const c = x > 0 && y > 0 ? px[(y - 1) * largeur + x - 1] : 0;
      const p = a + b - c;
      const [pa, pb, pc] = [Math.abs(p - a), Math.abs(p - b), Math.abs(p - c)];
      const paeth = pa <= pb && pa <= pc ? a : pb <= pc ? b : c;
      px[y * largeur + x] = (brut[y * (largeur + 1) + 1 + x] + [0, a, b, (a + b) >> 1, paeth][filtre]) & 255;
    }
  }
  return { largeur, hauteur, px };
}

/** Les 12 planètes des cartes officielles (D1013), dans l'ordre du jeu : les trois ouvertes d'abord (D684). */
export const PLANETES = [
  'teide', 'aliare', 'celean', 'jademe', 'naesepe', 'meride', 'thalys', 'veyra', 'ossane', 'aurele', 'lazuria', 'opaline',
];
/** Les 12 états d'une carte (D299) : chaque saison, marée haute d'un côté (A), équilibre (mi), haute de l'autre (B). */
export const SAISONS = ['printemps', 'ete', 'automne', 'hiver'];
export const MAREES = ['A', 'mi', 'B'];
