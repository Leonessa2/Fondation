// D936 (Jonathan, 11/12, Q-K144) : les régions d'une planète. D1138 (Jonathan, 16/12 : « une région par Superviseur ») :
// la région `sup{rang}` est celle du Superviseur de ce rang ; un lieu est de la région du Superviseur le plus proche.
// Les bâtiments des villes (Port, Remparts) se montent ville par ville (la Capitale, chaque Métropole). Miroir de
// `crates/moteur/src/regions.rs`. Un chantier de la Capitale « par région » a son avancement sous la clé
// `{chantier}@{région}`.
import { jeu } from './base.svelte';
import { ecart, type Point } from './carte';
import { remplir } from './format';
import { nomVille } from './villes';
import textes from '../textes/fr.json';

export const CAPITALE = 'capitale';

/** D1138 : l'identifiant de la région du Superviseur de ce rang, et l'inverse. */
export const idRegion = (rang: number) => `sup${rang}`;
export function rangRegion(region: string): number | null {
  const m = /^sup(\d+)$/.exec(region);
  return m ? Number(m[1]) : null;
}

/** Les régions de la planète : une par Superviseur, dans l'ordre de leurs rangs (D1138). */
export function regions(): string[] {
  return (jeu.catalogue!.carte.superviseurs as Point[]).map((_, rang) => idRegion(rang));
}

/** D1138 : la région d'un lieu : celle du Superviseur le plus proche (le premier en cas d'égalité). */
export function regionDe(p: Point): string {
  let meilleure = -1;
  let e = Infinity;
  (jeu.catalogue!.carte.superviseurs as Point[]).forEach((s, rang) => {
    const d = Math.hypot(...ecart(p, s));
    if (d < e) {
      e = d;
      meilleure = rang;
    }
  });
  return meilleure < 0 ? CAPITALE : idRegion(meilleure);
}

/** La ville la plus proche d'un lieu (la Capitale ou une Métropole), pour les bâtiments des villes. */
export function villeDe(p: Point): string {
  const carte = jeu.catalogue!.carte;
  const loin = (v: Point) => Math.hypot(...ecart(p, v));
  let meilleure = CAPITALE;
  let e = loin(carte.capitale as Point);
  for (const id of Object.keys(carte.villes).sort()) {
    const d = loin(carte.villes[id] as Point);
    if (d < e) {
      e = d;
      meilleure = id;
    }
  }
  return meilleure;
}

/** La région du Superviseur de ce rang. */
export function regionSuperviseur(rang: number): string | null {
  return rang >= 0 && rang < (jeu.catalogue!.carte.superviseurs as Point[]).length ? idRegion(rang) : null;
}

/** « Région du Superviseur 3 » ; pour un bâtiment des villes, « la Capitale », « Port-Sélène ». */
export function nomRegion(region: string): string {
  const rang = rangRegion(region);
  if (rang != null) return remplir(textes.jeu.regions.superviseur, { n: rang + 1 });
  return region === CAPITALE ? textes.jeu.regions.capitale : remplir(textes.jeu.regions.ville, { ville: nomVille(region) });
}

/** La clé de l'avancement d'un chantier dans une région, et l'inverse. */
export const cleRegion = (chantier: string, region: string) => `${chantier}@${region}`;
export const chantierDe = (cle: string) => cle.split('@')[0];
