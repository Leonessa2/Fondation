// D2080 à D2083 (Preda, 01/01) : ce que la page Périmètre et le Chantier lisent de la défense de la colonie : la distance de
// chaque ligne, les munitions de chaque tourelle, ce que le Périmètre garde, et le travail des Robx.
import textes from '../textes/fr.json';
import type { Donnees } from '../types/Donnees';
import type { Metier } from '../types/Metier';
import type { Tranchees } from '../types/Tranchees';
import type { VueBase } from '../types/VueBase';
import { remplir } from './format';
import { lireTourelle } from './tourelles';

const t = textes.jeu.defense;

/** Les hexagones d'une ligne autour de la colonie (comme `perimetre::zone`) : rien pour la première, la colonie. */
export function distance(ligne: number): [number, number] | null {
  return ligne === 0 ? null : ligne === 1 ? [1, 2] : [4 * ligne - 5, 4 * ligne - 2];
}
export function nomDistance(ligne: number): string {
  const d = distance(ligne);
  return d ? remplir(t.hexagones, { a: d[0], b: d[1] }) : t.colonie;
}

export const estMunition = (c: Donnees, objet: string): boolean => c.flottes.tourelles.famille.some((f) => objet === `munitions_${f.id}`);

/** Ce que le stockage du Périmètre garde, prêt à servir (comme `perimetre::garde`). */
export function garde(c: Donnees, objet: string): boolean {
  const p = c.production.perimetre;
  return (
    estMunition(c, objet) ||
    objet.startsWith('piege_') ||
    lireTourelle(c, objet) !== null ||
    p.module.some((m) => m.id === objet) ||
    p.generateur.some((g) => g.id === objet) ||
    c.flottes.combat.missiles.contremesures.includes(objet)
  );
}
export const auPerimetre = (vue: VueBase, objet: string): number => vue.etat.entrepot[`perimetre:${objet}`] ?? 0;
/** Ce que la défense peut en prendre : au Périmètre, puis à l'Entrepôt. */
export const enReserve = (vue: VueBase, objet: string): number => auPerimetre(vue, objet) + (vue.etat.entrepot[objet] ?? 0);

/** Une famille de munitions : ce qu'il y en a, ce qu'un combat en prend, et qui les tire. */
export interface Munitions {
  objet: string;
  /** Au Périmètre, et à l'Entrepôt. */
  kg: number;
  entrepot: number;
  besoin: number;
  tourelles: number[];
}
export type EtatMunitions = 'vide' | 'court' | 'bon' | 'inutile';
export function munitions(c: Donnees, vue: VueBase): Munitions[] {
  const r = c.flottes.tourelles;
  const familles = vue.etat.tourelles.map((o) => lireTourelle(c, o)?.famille.id ?? null);
  return r.famille
    .map((f) => {
      const objet = `munitions_${f.id}`;
      const tourelles = familles.flatMap((x, i) => (x === f.id ? [i] : []));
      return { objet, kg: auPerimetre(vue, objet), entrepot: vue.etat.entrepot[objet] ?? 0, besoin: tourelles.length * r.munitions_kg, tourelles };
    })
    .filter((m) => m.tourelles.length > 0 || m.kg > 1e-6);
}
export function etatMunitions(m: Munitions): EtatMunitions {
  if (m.tourelles.length === 0) return 'inutile';
  return m.kg < 1 ? 'vide' : m.kg < m.besoin - 1e-6 ? 'court' : 'bon';
}

/** Les métiers des Robx du chantier, dans l’ordre de l’écran. */
export const METIERS: Metier[] = ['creuser', 'monter', 'fabriquer'];
export const metierDe = (x: Tranchees, i: number): Metier => x.metiers?.[i] ?? 'creuser';

/** L'état d'une tourelle posée : elle tire (`bon`), n'a pas assez de munitions, ou les Robx y travaillent. */
export type EtatTourelle = 'bon' | 'court' | 'vide' | 'monte' | 'demonte';
export function etatsTourelles(c: Donnees, vue: VueBase): EtatTourelle[] {
  const m = munitions(c, vue);
  return vue.etat.tourelles.map((_, i) => {
    const q = vue.etat.tranchees.tours?.find((x) => x.i === i);
    if (q) return q.ote ? 'demonte' : 'monte';
    const e = m.find((x) => x.tourelles.includes(i));
    const s = e ? etatMunitions(e) : 'bon';
    return s === 'inutile' ? 'bon' : s;
  });
}
