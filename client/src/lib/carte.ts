// La carte de Teide (D541) : les couches de repères, les coordonnées, la planète qui boucle.

import textes from '../textes/fr.json';
import { jeu } from './base.svelte';
import { ui } from './interface.svelte';
import { nomVille } from './villes';
import { TUTO, visio } from './visio.svelte';

export type Point = [number, number];

/** Ce qui se montre et se cache sur la carte. L'ordre est celui de la légende. */
export const COUCHES = ['base', 'ligue', 'colon', 'metropole', 'capitale', 'interet', 'superviseur', 'essaim', 'front', 'mission', 'danger'] as const;
export type Couche = (typeof COUCHES)[number];

/**
 * La taille d'un repère à l'écran, en px, en K, K4 et K42 (maquette v4, planche « Couleurs et tailles des repères », D702) ;
 * 0 : caché à ce zoom. Les caisses et les points d'intérêt n'apparaissent qu'à partir de K4, les ruches qu'en K42 (D569).
 * Les tailles « logiques » essayées en D614 sont abandonnées (Preda : retour aux tailles d'avant, D616).
 */
export const TAILLES: Record<Couche, [number, number, number]> = {
  base: [30, 40, 48],
  ligue: [12, 22, 28],
  colon: [12, 22, 28],
  metropole: [20, 28, 34],
  capitale: [26, 32, 40],
  interet: [0, 24, 30],
  superviseur: [16, 24, 30],
  essaim: [0, 0, 26],
  // D861 : les bastions se voient dès la planète entière, comme sur la planche Teide de la maquette.
  front: [14, 22, 28],
  mission: [0, 24, 30],
  danger: [22, 34, 40],
};
/** D993 (Preda) : l'Iris et les mines industrielles seulement de tout près (K42) ; une mine, moins importante,
 *  reste plus petite qu'un Superviseur. */
export const TAILLES_INFRA: Record<'iris' | 'mine' | 'ferme' | 'barrage' | 'plateforme' | 'station', [number, number, number]> = { iris: [0, 0, 30], mine: [16, 19, 22], ferme: [16, 19, 22], barrage: [18, 22, 26], plateforme: [18, 22, 26], station: [18, 22, 26] };
/** La horde (D702) ; une flotte n'est jamais plus grosse que ta base (Preda, D617). */
export const TAILLE_HORDE: [number, number, number] = [30, 40, 48];
export const TAILLE_FLOTTE: [number, number, number] = [26, 34, 40];

/** Qui reste à sa place quand deux repères se touchent : le plus petit rang (D702). */
export const RANG: Record<Couche, number> = {
  danger: 2,
  base: 3,
  capitale: 4,
  metropole: 4,
  mission: 5,
  interet: 5,
  superviseur: 6,
  essaim: 7,
  front: 6,
  ligue: 8,
  colon: 8,
};

/** L'anneau d'une base de ta ligue (D700). */
export const COULEURS_LIGUE: Record<string, string> = {
  raider: '#e5484d',
  trader: '#3d8bff',
  worker: '#f0b429',
  support: '#3fbf6f',
};

/** Les trois niveaux de zoom (maquette) : la planète, une région, le terrain. */
export const NIVEAUX = [
  { nom: 'K', z: 1 },
  { nom: 'K4', z: 2.5 },
  { nom: 'K42', z: 6.5 },
];
export const Z_MAX = 8;
/** D1752 : sur un petit écran, le zoom va plus loin, jusqu'à la finesse des tuiles K421 (4 pixels par unité). `plein` : les
 *  pixels par unité quand la planète remplit l'écran. */
export function zoomMax(plein: number): number {
  const finesse = Math.min(2, window.devicePixelRatio || 1);
  return plein > 0 ? Math.max(Z_MAX, Math.min(16, 4.2 / (plein * finesse))) : Z_MAX;
}

/** Le niveau de zoom le plus proche. */
export function niveauDe(z: number): number {
  let mieux = 0;
  NIVEAUX.forEach((niveau, i) => {
    if (Math.abs(Math.log(z / niveau.z)) < Math.abs(Math.log(z / NIVEAUX[mieux].z))) mieux = i;
  });
  return mieux;
}

/** La distance à vol d'oiseau, en unités : les bords de la carte sont reliés. */
export function distanceCarte(de: Point, a: Point): number {
  return Math.hypot(...ecart(de, a));
}

/** L'écart de `de` vers `a` par le plus court chemin. Les bords de la carte sont reliés. */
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

/** D1432 : l'inverse : le milieu de la case écrite (« K42 / C22 », « k4 c2 », « K/C »). Aucun : ce ne sont pas des
 *  coordonnées de cette carte. */
export function lireCoordonnees(texte: string): Point | null {
  const lu = /^\s*([a-z])(\d{0,2})[\s/·,-]*([a-z])(\d{0,2})\s*$/i.exec(texte);
  if (lu === null) return null;
  const { largeur, hauteur } = jeu.catalogue!.carte;
  const axe = (lettre: string, chiffres: string) => {
    const pas = [300, 30, 3][chiffres.length];
    return (lettre.toUpperCase().charCodeAt(0) - 65) * 300 + Number(chiffres || 0) * (chiffres.length > 0 ? pas : 0) + pas / 2;
  };
  const x = axe(lu[1], lu[2]);
  const y = axe(lu[3], lu[4]);
  return x < largeur && y < hauteur ? [x, y] : null;
}

/** Le nom du lieu qui se trouve là (Métropole, Capitale), sinon ses coordonnées. */
export function nomPoint(point: Point): string {
  const carte = jeu.catalogue!.carte;
  const pareil = (autre: Point) => autre[0] === point[0] && autre[1] === point[1];
  const ville = Object.entries(carte.villes).find(([, p]) => p !== undefined && pareil(p));
  if (ville) return nomVille(ville[0]);
  // D1364 : les courses partent d'un Superviseur.
  const superviseur = (carte.superviseurs as Point[]).findIndex(pareil);
  if (superviseur >= 0) return `${textes.jeu.planete.couches.superviseur} ${superviseur + 1}`;
  return pareil(carte.capitale) ? textes.jeu.planete.couches.capitale : coordonnees(point, 2);
}

/**
 * Vrai si cette couche se voit. Pendant la prise en main, chacune n'apparaît qu'au message où l'IA
 * la présente ; ensuite le joueur choisit avec les filtres.
 */
/** L'Essaim de chaque planète a sa couleur (D161, D192) : Teide violet-framboise, Aliare sable et rouille,
 *  Celean glace bleutée. Elle sert aux ruches et aux nids ; la horde reste rouge, c'est un danger (D614). */
export const COULEURS_ESSAIM: Record<string, { fond: string; bord: string }> = {
  teide: { fond: '#4a0a3a', bord: '#ff5fb4' },
  aliare: { fond: '#3d2410', bord: '#d98a52' },
  celean: { fond: '#1a2a44', bord: '#b8ccff' },
};

/** Les facettes des cristaux de la carte (D1467) : blanc, or, rouge, noir, bleu glace, vert. */
export const COULEURS_CRISTAUX = [
  { clair: '#ffffff', fonce: '#b9c8d8', ombre: '#8fa1b5' },
  { clair: '#ffe08a', fonce: '#d99a2b', ombre: '#a8741c' },
  { clair: '#ff9a8a', fonce: '#d8433f', ombre: '#9c2d35' },
  { clair: '#a9b4c2', fonce: '#5f6b7a', ombre: '#454f5c' },
  { clair: '#c9f1ff', fonce: '#4fb9e6', ombre: '#2f83ad' },
  { clair: '#b6f5b0', fonce: '#3fae5a', ombre: '#2a7a41' },
];

/**
 * Le cristal d'une ressource sur la carte (D635) : sa couleur (son rang dans `COULEURS_CRISTAUX`), choisie d'après la
 * roche ou ce qu'elle donne.
 * PROVISOIRE (Q-K50).
 */
export const CRISTAUX: Record<string, number> = {
  minerai_platinifere: 0,
  bauxite: 0,
  pegmatite_complexe: 0,
  polymetallique_argentifere: 0,
  minerai_aurifere: 1,
  quartz_aurifere: 1,
  sulfure_aurifere: 1,
  sulfure_polymetallique: 1,
  hematite: 2,
  chalcopyrite: 2,
  cristaux: 2,
  cuprite: 2,
  teidite: 2,
  ferrite: 3,
  charbon_brut: 3,
  ilmenite: 3,
  roche_titanifere: 3,
  roche_carbonee: 3,
  spodumene: 4,
  kimberlite: 4,
  minerai_diamantifere: 4,
  uraninite: 5,
  monazite: 5,
  roche_uranifere: 5,
  terres_rares_complexe: 5,
};

export function coucheVisible(couche: Couche): boolean {
  const etape = jeu.vue?.etat.tutoriel ?? 0;
  if (etape >= TUTO.LIBRE) return !ui.couchesCachees.includes(couche);
  // Les bases des autres colons (D583) attendent la fin de la prise en main. Les gisements sont dans la base (D279).
  // Les points d'intérêt (D611) aussi : seule la cartographie de l'équipage en trouve.
  if (couche === 'colon' || couche === 'ligue' || couche === 'interet') return false;
  if (etape > TUTO.DECOUVRIR_CARTE) return true;
  if (etape < TUTO.DECOUVRIR_CARTE || visio.etape !== etape) return false;
  // D1350 : les couches que l'IA ne présente plus une à une (D1345) ne sont plus là d'emblée : les forts apparaissent
  // avec l'Essaim ; la Capitale et les Superviseurs attendent la fin de la présentation (la mission reste lisible).
  if (couche === 'capitale' || couche === 'superviseur') return false;
  const liee: Partial<Record<Couche, Couche>> = { front: 'essaim' };
  const cle = liee[couche] ?? couche;
  return !visio.file.slice(1).some((r) => r.montre === `carte:${cle}`);
}
