// Convertit la grille de déplacement d'une carte officielle (cartes-jeu/<planète>/grille_*.png,
// image en gris, une case = 10 unités) en données compactes pour le moteur :
//   node outils/grille-carte.mjs ../cartes-jeu/teide/grille_<saison>_0.png donnees/grille_teide_<saison>.bin
// (une grille par saison, D632 : printemps, ete, automne, hiver)
// Chaque octet = une suite de cases identiques, de gauche à droite puis de haut en bas :
// les 2 bits de gauche disent quoi (0 = infranchissable, 1 = normal, 2 = lent), les 6 autres combien.
import { readFileSync, writeFileSync } from 'node:fs';
import { inflateSync } from 'node:zlib';

const [source, sortie] = process.argv.slice(2);
const png = readFileSync(source);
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
    if (corps[8] !== 8 || corps[9] !== 0 || corps[12] !== 0) throw new Error('image grise 8 bits attendue');
  } else if (nom === 'IDAT') morceaux.push(corps);
  i += 12 + taille;
}
const brut = inflateSync(Buffer.concat(morceaux));
const cases = new Uint8Array(largeur * hauteur);
for (let y = 0; y < hauteur; y++) {
  const filtre = brut[y * (largeur + 1)];
  for (let x = 0; x < largeur; x++) {
    const a = x > 0 ? cases[y * largeur + x - 1] : 0;
    const b = y > 0 ? cases[(y - 1) * largeur + x] : 0;
    const c = x > 0 && y > 0 ? cases[(y - 1) * largeur + x - 1] : 0;
    const p = a + b - c;
    const [pa, pb, pc] = [Math.abs(p - a), Math.abs(p - b), Math.abs(p - c)];
    const paeth = pa <= pb && pa <= pc ? a : pb <= pc ? b : c;
    const ajout = [0, a, b, (a + b) >> 1, paeth][filtre];
    cases[y * largeur + x] = brut[y * (largeur + 1) + 1 + x] + ajout;
  }
}
const SORTE = { 0: 1, 5: 1, 1: 2, 4: 2 };
const octets = [];
for (let i = 0; i < cases.length; ) {
  const sorte = SORTE[cases[i]] ?? 0;
  let n = 1;
  while (n < 63 && i + n < cases.length && (SORTE[cases[i + n]] ?? 0) === sorte) n++;
  octets.push((sorte << 6) | n);
  i += n;
}
writeFileSync(sortie, Buffer.from(octets));
console.log(`${largeur}×${hauteur} cases → ${octets.length} octets`);
