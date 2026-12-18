// D1118 : les cartes des 12 planètes rendues au K421, en quatre calques (sol, forêt, mucus, eau) et à trois résolutions
// (fond, K42, K421). Le serveur les sert seulement s'il a leur dossier (`CARTES_DOSSIER`) : sinon le manifeste est
// introuvable et la vue Planète garde les images embarquées (images-carte.ts). Rangement : message des Cartes du 16/12.

import type { ManifesteCartes } from '../types/ManifesteCartes';
import type { Maree } from '../types/Maree';
import type { Saison } from '../types/Saison';

/** Les calques, dans l'ordre où ils se superposent. */
export const CALQUES = ['sol', 'foret', 'mucus', 'eau'] as const;
export type Calque = (typeof CALQUES)[number];
export type Resolution = 'fond' | 'k42' | 'k421';
/** Les grilles de tuiles : K42 à 2 px par u, K421 à 4 px par u ; le fond (3 200 × 2 000) à 2/3 de px par u. */
export const GRILLES = { k42: { rangees: 4, colonnes: 8 }, k421: { rangees: 8, colonnes: 16 } } as const;

let manifeste: ManifesteCartes | null = null;
let demande: Promise<void> | null = null;
/** D1152 : où sont les tuiles : chez le serveur (`/cartes`), ou là où le manifeste a renvoyé (Cloudflare R2, version
 *  comprise), avec le sous-dossier de chaque planète. */
let racine = '/cartes';

/** Demande le manifeste une seule fois ; absent (pas de dossier de cartes) : rien. */
export function chargerManifeste(): Promise<void> {
  demande ??= fetch('/cartes/manifeste.json')
    .then((r) => {
      if (!r.ok) return null;
      // D1152 : renvoyé ailleurs (CARTES_ADRESSE) : les tuiles sont à côté du manifeste.
      if (r.redirected && r.url.endsWith('/manifeste.json')) racine = r.url.slice(0, -'/manifeste.json'.length);
      return r.json() as Promise<ManifesteCartes>;
    })
    .then((m) => {
      manifeste = m;
    })
    .catch(() => {
      manifeste = null;
    });
  return demande;
}

/** Vrai si cette planète a ses calques rendus. */
export function aSesCalques(planete: string): boolean {
  return manifeste?.planetes[planete] !== undefined;
}

/** Le nom de dossier d'un état d'eau : la saison et la marée (A, mi, B). */
export function etatEau(saison: Saison, maree: Maree): string {
  return `${saison}_${maree === 'a' ? 'A' : maree === 'b' ? 'B' : 'mi'}`;
}

/** La résolution à dessiner pour tant de pixels de l'écran par unité : un peu plus que ce qu'elle donne, jamais moins. */
export function resolutionPour(pxParU: number): Resolution {
  if (pxParU <= 0.85) return 'fond';
  return pxParU <= 2.4 ? 'k42' : 'k421';
}

/** L'adresse d'une tuile, ou null si elle est vide (rien à dessiner). */
export function adresseTuile(
  planete: string,
  resolution: 'k42' | 'k421',
  calque: Calque,
  etat: string,
  r: number,
  c: number,
): string | null {
  const tuiles = manifeste?.planetes[planete];
  if (tuiles === undefined) return null;
  const dossier = resolution === 'k42' ? `k42/${calque}/${etat}` : `${calque}/${etat}`;
  if (tuiles.presentes[dossier]?.[r * GRILLES[resolution].colonnes + c] !== '1') return null;
  return `${dossierPlanete(planete)}/${dossier}/${r}_${c}.webp`;
}

/** L'adresse du fond d'un calque, ou null s'il manque. */
export function adresseFond(planete: string, calque: Calque, etat: string): string | null {
  if (!manifeste?.planetes[planete]?.fonds.includes(`${calque}/${etat}`)) return null;
  return `${dossierPlanete(planete)}/fond/${calque}/${planete}_${etat}.webp`;
}

/** D1152 : le dossier des tuiles d'une planète. */
function dossierPlanete(planete: string): string {
  const sous = manifeste?.sous_dossier;
  return sous ? `${racine}/${planete}/${sous}` : `${racine}/${planete}`;
}

/** Les images gardées : une tuile décodée pèse environ 7 Mo, un fond 25 Mo. Les plus anciennes partent d'abord. */
const MAX_TUILES = 96;
const MAX_FONDS = 12;
const tuiles = new Map<string, HTMLImageElement>();
const fonds = new Map<string, HTMLImageElement>();
let surArrivee: () => void = () => {};
/** D1191 : les images déjà décodées. Une image seulement chargée se décode au premier dessin, sur le fil du jeu : la carte
 *  se figeait en entrant dans une zone nouvelle. Elle n'est dessinée qu'une fois décodée, hors du fil. */
const decodees = new WeakSet<HTMLImageElement>();

/** Ce qu'il faut faire quand une image finit de charger (redessiner la carte). */
export function quandUneImageArrive(rappel: () => void): void {
  surArrivee = rappel;
}

/** L'image de cette adresse si elle est prête ; sinon elle est demandée et null est rendu. */
export function imageCarte(adresse: string): HTMLImageElement | null {
  const fond = adresse.includes('/fond/');
  const gardees = fond ? fonds : tuiles;
  let im = gardees.get(adresse);
  if (im === undefined) {
    im = new Image();
    im.decoding = 'async';
    // D1152 : prise ailleurs (Cloudflare R2, qui répond en CORS), l'image ne salit pas le canevas.
    if (!adresse.startsWith('/')) im.crossOrigin = 'anonymous';
    const prete = im;
    im.onload = () => {
      const fini = () => {
        decodees.add(prete);
        surArrivee();
      };
      prete.decode().then(fini, fini);
    };
    im.src = adresse;
    const max = fond ? MAX_FONDS : MAX_TUILES;
    while (gardees.size >= max) {
      const [ancienne, vieille] = gardees.entries().next().value as [string, HTMLImageElement];
      vieille.onload = null;
      vieille.src = '';
      gardees.delete(ancienne);
    }
  } else {
    // La plus récemment vue passe en dernier.
    gardees.delete(adresse);
  }
  gardees.set(adresse, im);
  return decodees.has(im) && im.naturalWidth > 0 ? im : null;
}
