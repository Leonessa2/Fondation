// D936 (Jonathan, 11/12, Q-K144) : les régions d'une planète, une par ville (la Capitale et chaque Métropole) ; un lieu
// est de la région de la ville la plus proche. Miroir de `crates/moteur/src/regions.rs`. Un chantier de la Capitale
// « par région » a son avancement sous la clé `{chantier}@{région}`.
import { jeu } from './base.svelte';
import { ecart, type Point } from './carte';
import { remplir } from './format';
import { nomVille } from './villes';
import textes from '../textes/fr.json';

export const CAPITALE = 'capitale';

/** Les régions de la planète : la Capitale, puis les Métropoles dans l'ordre de leurs identifiants. */
export function regions(): string[] {
  return [CAPITALE, ...Object.keys(jeu.catalogue!.carte.villes).sort()];
}

/** La région d'un lieu : celle de la ville la plus proche (la première en cas d'égalité). */
export function regionDe(p: Point): string {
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
  const p = (jeu.catalogue!.carte.superviseurs as Point[])[rang];
  return p ? regionDe(p) : null;
}

/** « Région de la Capitale », « Région de Port-Sélène ». */
export function nomRegion(region: string): string {
  return region === CAPITALE ? textes.jeu.regions.capitale : remplir(textes.jeu.regions.ville, { ville: nomVille(region) });
}

/** La clé de l'avancement d'un chantier dans une région, et l'inverse. */
export const cleRegion = (chantier: string, region: string) => `${chantier}@${region}`;
export const chantierDe = (cle: string) => cle.split('@')[0];
