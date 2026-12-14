// L'équipage (D609, BIBLE §7) : Graham et Savanah (identifiant « charly », D965), au poste de navigation d'un véhicule. Leur forme
// est écrite par le moteur à l'heure de la vue.

import textes from '../textes/fr.json';
import type { Donnees } from '../types/Donnees';
import type { FicheEquipier } from '../types/FicheEquipier';
import type { VueBase } from '../types/VueBase';
import { nombre, remplir } from './format';

const t = textes.jeu.equipage;

export function ficheEquipier(catalogue: Donnees, objet: string): FicheEquipier | undefined {
  return catalogue.flottes.equipier.find((e) => e.id === objet);
}

/** Ce que fait sa compétence, en une phrase. */
export function effetEquipier(catalogue: Donnees, objet: string): string {
  const f = ficheEquipier(catalogue, objet);
  if (!f) return '';
  const r = catalogue.flottes.equipage;
  return remplir(t.effets[f.competence], {
    pct: nombre(r.vitesse_pct, 1),
    km: nombre(r.rayon_cartographie_u * catalogue.flottes.regles.km_par_u, 0),
  });
}

/** Sa forme (0 à 100) ; celui qu'on n'a pas encore est en pleine forme. */
export function formeDe(vue: VueBase, objet: string): number {
  return vue.etat.equipage?.[objet]?.forme ?? 100;
}

export function actif(vue: VueBase, objet: string): boolean {
  return vue.etat.equipage?.[objet]?.actif ?? true;
}

/** Vrai s'il travaille sur le trajet en cours d'une flotte. */
export function auTravail(vue: VueBase, objet: string): boolean {
  return vue.etat.flottes.some(
    (f) => f.trajet !== null && f.trajet.equipe.some((e) => e.equipier === objet && e.fin > vue.maintenant),
  );
}

/** La couleur de sa jauge de forme (maquette : vert, orange, rouge). */
export function couleurForme(forme: number): string {
  return forme > 50 ? '#5fe0a0' : forme > 20 ? '#ffb547' : '#ff5f5f';
}

/** Le gain de vitesse (en %) que le navigateur donne à cette flotte au prochain départ ; 0 sans lui. */
export function gainNavigation(catalogue: Donnees, vue: VueBase, numero: number): number {
  const flotte = vue.etat.flottes[numero];
  if (!flotte) return 0;
  const navigateur = catalogue.flottes.equipier.find(
    (e) =>
      e.competence === 'navigation' &&
      actif(vue, e.id) &&
      formeDe(vue, e.id) > 0 &&
      flotte.vaisseaux.some((v) => v.equipements.some((id) => (v.contenus[id]?.[e.id] ?? 0) > 0.5)),
  );
  return navigateur ? catalogue.flottes.equipage.vitesse_pct : 0;
}

/**
 * Le rayon de détection (en unités) du cartographe de cette flotte (D633) : `travail` vrai s'il
 * cartographie le trajet en cours, faux s'il attend à bord, compétence allumée. Aucun sans lui.
 */
export function rayonCartographe(
  catalogue: Donnees,
  vue: VueBase,
  numero: number,
  instant: number,
): { rayon: number; travail: boolean } | null {
  const flotte = vue.etat.flottes[numero];
  if (!flotte) return null;
  const rayon = catalogue.flottes.equipage.rayon_cartographie_u;
  const cartographes = catalogue.flottes.equipier.filter((e) => e.competence === 'cartographie');
  if (flotte.trajet !== null) {
    const travail = flotte.trajet.equipe.some((e) => e.fin > instant && cartographes.some((c) => c.id === e.equipier));
    return travail ? { rayon, travail } : null;
  }
  const abord = cartographes.some(
    (c) =>
      actif(vue, c.id) &&
      formeDe(vue, c.id) > 0 &&
      flotte.vaisseaux.some((v) => v.equipements.some((id) => (v.contenus[id]?.[c.id] ?? 0) > 0.5)),
  );
  return abord ? { rayon, travail: false } : null;
}
