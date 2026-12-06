// La carte de Teide (D541) : les couches de repères, les coordonnées, la planète qui boucle.

import textes from '../textes/fr.json';
import { jeu } from './base.svelte';
import { ui } from './interface.svelte';
import { nomVille } from './villes';
import { TUTO, visio } from './visio.svelte';

export type Point = [number, number];

/** Ce qui se montre et se cache sur la carte. L'ordre est celui de la légende. */
export const COUCHES = ['base', 'colon', 'metropole', 'capitale', 'gisement', 'superviseur', 'essaim', 'mission'] as const;
export type Couche = (typeof COUCHES)[number];

/** Les trois niveaux de zoom (maquette) : la planète, une région, le terrain. */
export const NIVEAUX = [
  { nom: 'K', z: 1 },
  { nom: 'K4', z: 2.5 },
  { nom: 'K42', z: 6.5 },
];
export const Z_MAX = 8;

/** Le niveau de zoom le plus proche. */
export function niveauDe(z: number): number {
  let mieux = 0;
  NIVEAUX.forEach((niveau, i) => {
    if (Math.abs(Math.log(z / niveau.z)) < Math.abs(Math.log(z / NIVEAUX[mieux].z))) mieux = i;
  });
  return mieux;
}

/** L'écart de `de` vers `a` par le plus court chemin : les bords de la carte sont reliés. */
export function ecart(de: Point, a: Point): Point {
  const { largeur, hauteur } = jeu.catalogue!.carte;
  const boucle = (d: number, taille: number) => ((((d + taille / 2) % taille) + taille) % taille) - taille / 2;
  return [boucle(a[0] - de[0], largeur), boucle(a[1] - de[1], hauteur)];
}

/**
 * Les coordonnées d'un point : une lettre de colonne et une lettre de ligne, puis un chiffre de plus
 * à chaque niveau de zoom (« K / C », « K4 / C2 », « K42 / C22 »).
 */
export function coordonnees([x, y]: Point, niveau: number): string {
  const { largeur, hauteur } = jeu.catalogue!.carte;
  const axe = (valeur: number, taille: number) => {
    const v = ((valeur % taille) + taille) % taille;
    const chiffres = String(Math.floor((v % 300) / 3)).padStart(2, '0');
    return String.fromCharCode(65 + Math.floor(v / 300)) + chiffres.slice(0, niveau);
  };
  return `${axe(x, largeur)} / ${axe(y, hauteur)}`;
}

/** Le nom du lieu qui se trouve là (Métropole, Capitale), sinon ses coordonnées. */
export function nomPoint(point: Point): string {
  const carte = jeu.catalogue!.carte;
  const pareil = (autre: Point) => autre[0] === point[0] && autre[1] === point[1];
  const ville = Object.entries(carte.villes).find(([, p]) => p !== undefined && pareil(p));
  if (ville) return nomVille(ville[0]);
  return pareil(carte.capitale) ? textes.jeu.planete.couches.capitale : coordonnees(point, 2);
}

/**
 * Vrai si cette couche se voit. Pendant la prise en main, chacune n'apparaît qu'au message où l'IA
 * la présente ; ensuite le joueur choisit avec les filtres.
 */
export function coucheVisible(couche: Couche): boolean {
  const etape = jeu.vue?.etat.tutoriel ?? 0;
  if (etape >= TUTO.LIBRE) return !ui.couchesCachees.includes(couche);
  // Les gisements (D555) et les bases des autres colons (D583) attendent la fin de la prise en main.
  if (couche === 'gisement' || couche === 'colon') return false;
  if (etape > TUTO.DECOUVRIR_CARTE) return true;
  if (etape < TUTO.DECOUVRIR_CARTE || visio.etape !== etape) return false;
  return !visio.file.slice(1).some((r) => r.montre === `carte:${couche}`);
}
