// D1310 (plan docs/PLAN-CARTE-WEBGL.md, lot W5) : la qualité de la carte Planète, choisie toute seule.
// Haute, Moyenne et Basse dessinent la même image à l'arrêt (même résolution de tuiles, même finesse) ; elles ne
// diffèrent que par le filtrage en biais, la réserve de mémoire vidéo et la finesse pendant le mouvement. « 2D » est le
// dessin d'avant (canevas 2D), gardé en repli : sans WebGL2, sur un rendu logiciel, ou si la carte reste trop lente.

export type Qualite = 'haute' | 'moyenne' | 'basse' | '2d';
export type Choix = Qualite | 'auto';

export interface Reglage {
  /** Filtrage en biais des textures (1 : aucun). */
  anisotropie: number;
  /** Mémoire vidéo réservée aux tuiles, en Mo. */
  reserveMo: number;
  /** Finesse pendant que la carte bouge (au plus ; la pleine finesse revient à l'arrêt). */
  finesseMouvement: number;
}

// D1317 (mesure de Jonathan : 511 Mo pour 512, textures jetées puis renvoyées en plein mouvement) : réserves agrandies.
export const REGLAGES: Record<Qualite, Reglage> = {
  haute: { anisotropie: 8, reserveMo: 1024, finesseMouvement: 2 },
  moyenne: { anisotropie: 4, reserveMo: 384, finesseMouvement: 1 },
  basse: { anisotropie: 1, reserveMo: 192, finesseMouvement: 1 },
  '2d': { anisotropie: 1, reserveMo: 0, finesseMouvement: 1 },
};

const ORDRE: Qualite[] = ['haute', 'moyenne', 'basse', '2d'];
const CLE_CHOIX = 'fondation.carte.qualite';
const CLE_AUTO = 'fondation.carte.qualite.auto';

function lire(cle: string): string | null {
  try {
    return localStorage.getItem(cle);
  } catch {
    return null;
  }
}
function ecrire(cle: string, valeur: string | null): void {
  try {
    if (valeur === null) localStorage.removeItem(cle);
    else localStorage.setItem(cle, valeur);
  } catch {
    // Navigation privée : le choix vaut pour la page.
  }
}

/** Ce que le joueur (ou un compte d'essai, par le compteur [F3]) a choisi ; « auto » par défaut. */
export function choix(): Choix {
  const v = lire(CLE_CHOIX);
  return v !== null && (ORDRE as string[]).includes(v) ? (v as Qualite) : 'auto';
}

export function choisir(c: Choix): void {
  ecrire(CLE_CHOIX, c === 'auto' ? null : c);
  // Revenir à « auto » refait l'estimation (la machine a pu changer).
  if (c === 'auto') ecrire(CLE_AUTO, null);
}

/** La première estimation, d'après la machine : sans WebGL2 ou en rendu logiciel, le dessin 2D ; peu de mémoire ou de
 *  cœurs, Moyenne ou Basse ; sinon Haute. */
function estimer(): Qualite {
  const essai = document.createElement('canvas');
  const gl = essai.getContext('webgl2');
  if (gl === null) return '2d';
  const info = gl.getExtension('WEBGL_debug_renderer_info');
  const rendu = info ? String(gl.getParameter(info.UNMASKED_RENDERER_WEBGL)) : '';
  gl.getExtension('WEBGL_lose_context')?.loseContext();
  if (/swiftshader|llvmpipe|software|basic render/i.test(rendu)) return '2d';
  const memoire = (navigator as Navigator & { deviceMemory?: number }).deviceMemory ?? 8;
  const coeurs = navigator.hardwareConcurrency ?? 8;
  if (memoire <= 2 || coeurs <= 2) return 'basse';
  if (memoire <= 4 || coeurs <= 4) return 'moyenne';
  return 'haute';
}

/** La qualité à employer : le choix du joueur, sinon celle retenue pour cette machine. */
export function qualite(): Qualite {
  const c = choix();
  if (c !== 'auto') return c;
  const retenue = lire(CLE_AUTO);
  if (retenue !== null && (ORDRE as string[]).includes(retenue)) return retenue as Qualite;
  const q = estimer();
  ecrire(CLE_AUTO, q);
  return q;
}

/** En « auto », la carte reste trop lente pendant le mouvement : un cran plus bas, retenu pour la suite. Rend la
 *  nouvelle qualité, ou null si rien ne change (choix imposé, ou déjà au plus bas). */
export function descendre(actuelle: Qualite): Qualite | null {
  if (choix() !== 'auto') return null;
  const i = ORDRE.indexOf(actuelle);
  if (i < 0 || i >= ORDRE.length - 1) return null;
  const q = ORDRE[i + 1];
  ecrire(CLE_AUTO, q);
  return q;
}

/** Surveille le rythme des images pendant que la carte bouge : si la médiane dépasse ce temps sur une fenêtre de mouvement,
 *  la carte est jugée trop lente. */
export const SEUIL_LENT_MS = 34;
export const FENETRE_IMAGES = 90;
