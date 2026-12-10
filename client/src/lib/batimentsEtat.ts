// Les bâtiments des structures d'État (D891) : chacun a le niveau de son chantier de la Capitale, sur toute la
// planète, et l'effet de ce chantier est ce qu'il gagne (capacité, effectifs, pouvoir). Miroir de
// `crates/moteur/src/batiments_etat.rs` : les deux doivent donner les mêmes règles.
import type { Avancement } from '../types/Avancement';
import type { ReglesFront } from '../types/ReglesFront';
import type { ReglesSuperviseurs } from '../types/ReglesSuperviseurs';
import { jeu } from './base.svelte';

export const DEPOT = 'bastion_depot';
export const ENCEINTE = 'bastion_enceinte';
export const GENERATEUR = 'bastion_generateur';
export const COMMANDEMENT = 'bastion_commandement';
export const CASERNE = 'bastion_caserne';
export const GARE = 'superviseur_gare';
export const DOUANE = 'superviseur_douane';
export const GLOBE = 'superviseur_globe';
/** Les Radars des Superviseurs (D224) et le projet contre les vers (D828) sont aussi des bâtiments du Superviseur. */
export const RADAR = 'radar';
export const EMETTEUR = 'repousse_vers';

const CASERNE_PAR_QUART = 0.05;

function chantiers(): { [id: string]: Avancement } {
  return jeu.vue?.etat.chantiers ?? {};
}

/** Le niveau d'un bâtiment d'État sur la planète (celui de son chantier). */
export function niveauEtat(id: string): number {
  return chantiers()[id]?.niveau ?? 0;
}

/** Le dernier niveau de son chantier. */
export function niveauMaxEtat(id: string): number {
  return jeu.catalogue!.chantiers.chantier.find((c) => c.id === id)?.niveau.length ?? 0;
}

/** L'effet d'un bâtiment d'État à ce niveau (par défaut, celui de la planète) ; null sans chantier. */
export function effetEtat(id: string, niveau = niveauEtat(id)): number | null {
  const c = jeu.catalogue!.chantiers.chantier.find((f) => f.id === id);
  return c ? c.effet_base + c.effet_par_niveau * niveau : null;
}

let memo: { de: object; r: ReglesFront } | null = null;

/** Les règles du front de la planète, les bâtiments des bastions à leur niveau. */
export function reglesFront(): ReglesFront {
  const de = chantiers();
  if (memo && memo.de === de) return memo.r;
  const base = jeu.catalogue!.front;
  const pct = (id: string) => (effetEtat(id) ?? 100) / 100;
  const r: ReglesFront = { ...base, logistique: { ...base.logistique } };
  r.carburant_kg *= pct(DEPOT);
  r.plaques *= pct(DEPOT);
  r.munitions_kg *= pct(ENCEINTE);
  r.tenue_pct_h *= pct(GENERATEUR);
  const cmd = effetEtat(COMMANDEMENT);
  const cmd0 = effetEtat(COMMANDEMENT, 0);
  if (cmd != null && cmd0) r.renfort_pct_h *= cmd / cmd0;
  const cas = effetEtat(CASERNE);
  const cas0 = effetEtat(CASERNE, 0);
  if (cas != null && cas0) r.pression_pct_h *= Math.max(0.25, 1 - CASERNE_PAR_QUART * (((cas - cas0) / cas0) * 4));
  const gare = effetEtat(GARE);
  if (gare != null) r.logistique.capacite_lots = Math.max(1, Math.round(gare));
  const douane = effetEtat(DOUANE);
  if (douane != null) r.acheminement_tx_par_t_ku *= Math.max(0, douane / 100);
  memo = { de, r };
  return r;
}

/** Les emplacements de tourelles de l'Enceinte d'un bastion. */
export function emplacements(): number {
  const g = jeu.catalogue!.front.garnison;
  return g.emplacements + g.emplacements_par_niveau * niveauEtat(ENCEINTE);
}

/** Les règles des Superviseurs de la planète, leur Globe à son niveau. */
export function reglesSuperviseurs(): ReglesSuperviseurs {
  const r = { ...jeu.catalogue!.flottes.combat.sabotage };
  const globe = effetEtat(GLOBE);
  if (globe != null) r.reparation_pct_h *= globe / 100;
  return r;
}
