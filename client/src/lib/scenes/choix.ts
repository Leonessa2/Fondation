// La scène de chaque atelier (D1142, D1149), et si cette machine peut la montrer en 3D.
import type { VueBase } from '../../types/VueBase';
import { jeu } from '../base.svelte';
import type { CleScene } from './moteur';

/** Une image coûte au plus ce temps à la carte graphique, sinon la bannière garde l'image fixe. PROVISOIRE. */
const MAX_MS = 10;
/** Ce que coûte la qualité Haute par rapport à la Moyenne (ss² × k, `QUAL` du moteur). */
const HAUTE = 2.85;

/** D1230 : la Façonneuse, l'Assembleuse et le Constructeur ont leur propre moteur ; la Fonderie garde le premier. */
export function chargerMoteur(cle: CleScene): Promise<typeof import('./moteur')> {
  return cle === 'o' ? import('./moteur') : import('./ateliers/index');
}

/** Mesuré par le moteur des ateliers : le coût en qualité Moyenne, le même pour ses trois scènes, et le niveau choisi au bouton. */
function mesuresAteliers(): { ms?: number; choix?: number | 'auto' } {
  try {
    return JSON.parse(localStorage.getItem('fo-ateliers') ?? '{}');
  } catch {
    return {};
  }
}
/** Ce que coûte la qualité Basse du moteur des ateliers par rapport à la Moyenne. */
const BASSE_ATELIERS = 0.65;

/** Ce que le premier moteur a mesuré sur cette machine. */
function mesures(): { choix?: number | 'auto'; nivs?: Record<string, number>; ms?: Record<string, number> } {
  try {
    return JSON.parse(localStorage.getItem('fo-qualite') ?? '{}');
  } catch {
    return {};
  }
}

/** Mesurée en qualité Moyenne, la scène tient aussi en Haute dans le même temps. */
export function tientEnHaute(cle: CleScene): boolean {
  return (mesures().ms?.[cle] ?? Infinity) * HAUTE <= MAX_MS;
}

export const SCENES: Partial<Record<string, CleScene>> = { fonderie: 'o', faconneuse: 'sf', assembleuse: 'sa', constructeur: 'sc' };

/** D1144 : le poste de coulée montre le moule et le métal de la recette en cours à la Fonderie. */
export function coulee(vue: VueBase): { moule: string; metal: string } {
  const r = jeu.catalogue!.production.fonderie.recette.find((x) => x.id === vue.etat.fonderie?.recette);
  return { moule: r?.moule ?? 'lingot', metal: r?.sortie.endsWith('cuivre') ? 'cuivre' : 'fer' };
}

/** L'image fixe suffit : animations réduites, économie de données, petite machine, ou rendu déjà jugé trop lent ici. */
export function imageFixe(cle: CleScene): boolean {
  if (matchMedia('(prefers-reduced-motion: reduce)').matches) return true;
  const n = navigator as Navigator & { connection?: { saveData?: boolean }; deviceMemory?: number };
  if (n.connection?.saveData || (n.deviceMemory ?? 8) < 4 || (n.hardwareConcurrency ?? 8) < 4) return true;
  // 4 : image fixe.
  if (cle !== 'o') {
    const a = mesuresAteliers();
    return a.choix === 4 || (typeof a.choix !== 'number' && (a.ms ?? 0) * BASSE_ATELIERS > MAX_MS);
  }
  const q = mesures();
  return (q.ms?.[cle] ?? 0) > MAX_MS || q.choix === 4 || ((q.choix ?? 'auto') === 'auto' && q.nivs?.[cle] === 4);
}
