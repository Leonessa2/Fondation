// D1588 : la quête de la toxine. Ce que fera la dose du moment (le nid, sa horde, les chances de la base), lu au serveur : la
// carte de Preum's et le geste au nid disent la même chose.
import textes from '../textes/fr.json';
import type { Flotte } from '../types/Flotte';
import type { VueBase } from '../types/VueBase';
import type { VueToxine } from '../types/VueToxine';
import { api } from './api';
import { hordeEnMots } from './combat.svelte';
import { estA } from './flottes';
import { duree, nombre, remplir } from './format';

export const toxine = $state<{ vue: VueToxine | null }>({ vue: null });

/** Relue quand une horde part ou arrive, quand la défense change, et toutes les deux minutes. */
export const cleToxine = (vue: VueBase): string =>
  JSON.stringify([
    vue.etat.vague?.arrivee,
    vue.etat.missions_faites.length,
    vue.etat.toxine,
    vue.etat.tourelles,
    vue.etat.locations.length,
    vue.etat.bouclier,
    Math.floor(vue.maintenant / 120),
  ]);

export async function lireToxine(): Promise<void> {
  try {
    toxine.vue = await api.toxine();
  } catch {
    // Pas de réseau : la prochaine lecture dans deux minutes.
  }
}

/** La flotte est arrêtée au nid, sa dose à bord : le geste suivant réveille le nid. */
export function doseAuNid(vue: VueBase, flotte: Flotte | null | undefined): boolean {
  const dose = flotte && vue.missions.find((m) => m.id === flotte.mission && m.toxine);
  return !!dose && !flotte.trajet && estA(flotte, dose.livraison);
}

/** Ce qui sort du nid si on verse maintenant, en une phrase ; vide tant qu'on ne le sait pas. */
export function avisToxine(): string {
  const a = toxine.vue?.apercu;
  if (!a) return '';
  return remplir(textes.jeu.toxine.avis, {
    horde: hordeEnMots(a.ruche, a.unites),
    temps: duree(a.delai_s),
    pct: nombre(a.chances.repoussee_pct),
  });
}
