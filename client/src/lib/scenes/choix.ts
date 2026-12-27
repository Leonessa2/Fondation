// La scène de chaque atelier (D1142, D1149), et si cette machine peut la montrer en 3D.
import type { VueBase } from '../../types/VueBase';
import { jeu } from '../base.svelte';
import type { CleScene } from './ateliers/index';
import imageO from '../../images/scenes/scene-o.webp';
import imageSf from '../../images/scenes/scene-sf.webp';
import imageSa from '../../images/scenes/scene-sa.webp';
import imageSc from '../../images/scenes/scene-sc.webp';
import imageCe from '../../images/scenes/scene-ce.webp';
import imageRe from '../../images/scenes/scene-re.webp';
import imageEx from '../../images/scenes/scene-ex.webp';
import imageRf from '../../images/scenes/scene-rf.webp';
import imageFu from '../../images/scenes/scene-fu.webp';
import imageEn from '../../images/scenes/scene-en.webp';
import imageCu from '../../images/scenes/scene-cu.webp';
import imageQu from '../../images/scenes/scene-qu.webp';
import imageGa from '../../images/scenes/scene-ga.webp';
import imageLa from '../../images/scenes/scene-la.webp';
import imageLm from '../../images/scenes/scene-lm.webp';
import imageSp from '../../images/scenes/scene-sp.webp';
import imagePe from '../../images/scenes/scene-pe.webp';
import imageCa from '../../images/scenes/scene-ca.webp';
import imageBo from '../../images/scenes/scene-bo.webp';
import imageCh from '../../images/scenes/scene-ch.webp';
import imageCm from '../../images/scenes/scene-cm.webp';

/** Une image coûte au plus ce temps à la carte graphique, sinon la bannière garde l'image fixe. PROVISOIRE. */
const MAX_MS = 10;
/** Le moteur des scènes (D1230), chargé seulement quand une page en a besoin. */
export function chargerMoteur(): Promise<typeof import('./ateliers/index')> {
  return import('./ateliers/index');
}

/** Mesuré par le moteur des ateliers : le coût en qualité Moyenne, à peu près le même pour toutes ses scènes, et le niveau choisi au bouton. */
function mesuresAteliers(): { ms?: number; choix?: number | 'auto' } {
  try {
    return JSON.parse(localStorage.getItem('fo-ateliers') ?? '{}');
  } catch {
    return {};
  }
}
/** Ce que coûte la qualité Basse du moteur des ateliers par rapport à la Moyenne. */
const BASSE_ATELIERS = 0.65;

export const SCENES: Partial<Record<string, CleScene>> = {
  fonderie: 'o',
  faconneuse: 'sf',
  assembleuse: 'sa',
  constructeur: 'sc',
  centrale: 'ce',
  recycleur: 're',
  raffinerie: 'rf',
  foreuse: 'ex',
  fusionneur: 'fu',
  entrepot: 'en',
  cuisine: 'cu',
  quai: 'qu',
  gare: 'ga',
  labo: 'la',
  lance_missiles: 'lm',
  spatioport: 'sp',
  perimetre: 'pe',
  caserne: 'ca',
  bourse: 'bo',
  chantier: 'ch',
  commandement: 'cm',
};

/** L'image fixe de chaque scène, montrée avant le rendu 3D ou à sa place. */
export const IMAGES_SCENES: Record<CleScene, string> = {
  o: imageO,
  sf: imageSf,
  sa: imageSa,
  sc: imageSc,
  ce: imageCe,
  re: imageRe,
  rf: imageRf,
  ex: imageEx,
  fu: imageFu,
  en: imageEn,
  cu: imageCu,
  qu: imageQu,
  ga: imageGa,
  la: imageLa,
  lm: imageLm,
  sp: imageSp,
  pe: imagePe,
  ca: imageCa,
  bo: imageBo,
  ch: imageCh,
  cm: imageCm,
};

/** D1144 : le poste de coulée montre le moule et le métal de la recette en cours à la Fonderie. */
export function coulee(vue: VueBase): { moule: string; metal: string } {
  const r = jeu.catalogue!.production.fonderie.recette.find((x) => x.id === vue.etat.fonderie?.recette);
  return { moule: r?.moule ?? 'lingot', metal: r?.sortie.endsWith('cuivre') ? 'cuivre' : 'fer' };
}

/** L'image fixe suffit : animations réduites, économie de données, petite machine, ou rendu déjà jugé trop lent ici. */
export function imageFixe(): boolean {
  if (matchMedia('(prefers-reduced-motion: reduce)').matches) return true;
  const n = navigator as Navigator & { connection?: { saveData?: boolean }; deviceMemory?: number };
  if (n.connection?.saveData || (n.deviceMemory ?? 8) < 4 || (n.hardwareConcurrency ?? 8) < 4) return true;
  // 4 : image fixe.
  const a = mesuresAteliers();
  return a.choix === 4 || (typeof a.choix !== 'number' && (a.ms ?? 0) * BASSE_ATELIERS > MAX_MS);
}
