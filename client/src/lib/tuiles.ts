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

/** Les images gardées : une tuile décodée pèse environ 7 Mo, un fond 25 Mo. Les plus anciennes partent d'abord.
 *  D1308 : elles ne servent plus qu'à composer les images fusionnées (plus bas), d'où des réserves plus petites. */
const MAX_TUILES = 64;
const MAX_FONDS = 8;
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

// D1308 (fluidité de la carte) : les quatre calques d'un morceau de carte (sol, forêt, mucus, eau) sont fusionnés une
// fois pour toutes dans une seule image. La carte dessine alors une image par morceau au lieu de quatre, et la carte
// graphique garde quatre fois moins de textures. Une image par adresse de calques (saison et marée comprises).
// D1309 : la fusion se fait dans un worker (fusion.worker.ts), téléchargement et décodage compris ; si le navigateur ne
// le permet pas (ou s'il échoue pour un morceau), elle se fait ici comme en D1308, une par image dessinée.
type Fusionnee = ImageBitmap | HTMLCanvasElement;
const MAX_COMPOSEES_TUILES = 56;
const MAX_COMPOSEES_FONDS = 4;
/** Au plus tant de fusions au fil du jeu par image dessinée (secours sans worker). */
const FUSIONS_PAR_IMAGE = 1;
/** Au plus tant de morceaux en route dans le worker : ceux de l'écran passent avant ceux chargés d'avance. */
const EN_ROUTE_ECRAN = 6;
const EN_ROUTE_AVANCE = 2;
const composees = new Map<string, Fusionnee>();
const composeesFonds = new Map<string, Fusionnee>();
let fusionsRestantes = FUSIONS_PAR_IMAGE;
let relance = 0;

let travailleur: Worker | null | undefined;
const enRoute = new Map<number, string>();
const demandees = new Set<string>();
const echecs = new Set<string>();
let numero = 0;
/** D1312 : ceux qui veulent chaque image fusionnée dès son arrivée (le moteur WebGL l'envoie d'avance à la carte graphique). */
const surFusion = new Set<(image: ImageBitmap) => void>();
export function quandUneFusionArrive(rappel: (image: ImageBitmap) => void): () => void {
  surFusion.add(rappel);
  return () => surFusion.delete(rappel);
}

/** D1751 : une image envoyée à la carte graphique est vidée aussitôt (`close`), sinon chaque tuile pèse deux fois (7 Mo de plus) :
 *  il ne reste que son nom. Le moteur WebGL dit s'il a encore sa texture ; sinon elle est refaite. */
let surLaCarteGraphique: (image: Fusionnee) => boolean = () => false;
export function quiALesTextures(a: ((image: Fusionnee) => boolean) | null): void {
  surLaCarteGraphique = a ?? (() => false);
}
function garder(cle: string, image: Fusionnee): void {
  const gardees = cle.includes('/fond/') ? composeesFonds : composees;
  const max = gardees === composeesFonds ? MAX_COMPOSEES_FONDS : MAX_COMPOSEES_TUILES;
  while (gardees.size >= max) {
    const [ancienne, vieille] = gardees.entries().next().value as [string, Fusionnee];
    if (vieille instanceof ImageBitmap) vieille.close();
    else {
      vieille.width = 0;
      vieille.height = 0;
    }
    gardees.delete(ancienne);
  }
  gardees.set(cle, image);
}

function lancerTravailleur(): Worker | null {
  if (travailleur !== undefined) return travailleur;
  try {
    if (typeof Worker === 'undefined' || typeof OffscreenCanvas === 'undefined') throw new Error('non pris en charge');
    const w = new Worker(new URL('./fusion.worker.ts', import.meta.url), { type: 'module' });
    w.onmessage = (e: MessageEvent<{ id: number; image?: ImageBitmap; erreur?: string }>) => {
      const cle = enRoute.get(e.data.id);
      enRoute.delete(e.data.id);
      if (cle === undefined) return;
      demandees.delete(cle);
      if (e.data.image) {
        garder(cle, e.data.image);
        for (const rappel of surFusion) rappel(e.data.image);
      } else echecs.add(cle);
      surArrivee();
    };
    w.onerror = () => {
      // Le worker ne tourne pas : tout repasse au fil du jeu.
      travailleur = null;
      for (const cle of enRoute.values()) demandees.delete(cle);
      enRoute.clear();
      surArrivee();
    };
    travailleur = w;
  } catch {
    travailleur = null;
  }
  return travailleur;
}

/** À appeler au début de chaque dessin de la carte : rend le droit de fusionner. */
export function nouveauDessin(): void {
  fusionsRestantes = FUSIONS_PAR_IMAGE;
}

/** L'image fusionnée de ces calques (dans l'ordre, null = calque vide à cet endroit), ou null si elle n'est pas encore
 *  prête : elle est alors demandée. `avance` : un morceau juste hors de l'écran, chargé d'avance s'il y a de la place. */
export function imageFusionnee(adresses: (string | null)[], avance = false): Fusionnee | null {
  const presentes = adresses.filter((a): a is string => a !== null);
  if (presentes.length === 0) return null;
  const cle = presentes.join('|');
  const gardees = presentes[0].includes('/fond/') ? composeesFonds : composees;
  const deja = gardees.get(cle);
  if (deja !== undefined) {
    gardees.delete(cle);
    if (deja.width > 0 || surLaCarteGraphique(deja)) {
      gardees.set(cle, deja);
      return deja;
    }
  }
  const w = echecs.has(cle) ? null : lancerTravailleur();
  if (w !== null) {
    if (!demandees.has(cle) && enRoute.size < (avance ? EN_ROUTE_AVANCE : EN_ROUTE_ECRAN)) {
      // Une adresse relative se lit depuis la page, pas depuis le dossier du worker.
      const absolues = presentes.map((a) => new URL(a, location.href).href);
      numero += 1;
      enRoute.set(numero, cle);
      demandees.add(cle);
      w.postMessage({ id: numero, adresses: absolues });
    }
    return null;
  }
  // Secours (D1308) : au fil du jeu.
  if (avance) return null;
  const images = presentes.map((a) => imageCarte(a));
  if (images.some((im) => im === null)) return null;
  if (fusionsRestantes <= 0) {
    // Les fusions de trop attendent l'image suivante.
    if (relance === 0) relance = requestAnimationFrame(() => ((relance = 0), surArrivee()));
    return null;
  }
  fusionsRestantes -= 1;
  const premiere = images[0]!;
  const toile = document.createElement('canvas');
  toile.width = premiere.naturalWidth;
  toile.height = premiere.naturalHeight;
  const ctx = toile.getContext('2d');
  if (ctx === null) return null;
  for (const im of images) ctx.drawImage(im!, 0, 0, toile.width, toile.height);
  garder(cle, toile);
  return toile;
}
