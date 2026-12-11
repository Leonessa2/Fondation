// Les bâtiments des structures d'État (D891) : chacun a le niveau de son chantier de la Capitale, sur toute la
// planète, et l'effet de ce chantier est ce qu'il gagne (capacité, effectifs, pouvoir). Miroir de
// `crates/moteur/src/batiments_etat.rs` : les deux doivent donner les mêmes règles.
import type { Avancement } from '../types/Avancement';
import type { Donnees } from '../types/Donnees';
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
/** D892 : les usines de la Capitale (`capitale_{id}`), le Port des Métropoles, les Remparts des villes. */
export const PREFIXE_USINE = 'capitale_';
export const PORT = 'metropole_port';
export const REMPART = 'rempart';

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

/** D936 : les projets de la Capitale reçus par le Radar d'une région. */
export function projetsRadar(region: string): number {
  return chantiers()[`${RADAR}@${region}`]?.niveau ?? 0;
}

/** D936 : le niveau du bâtiment Radar d'une région (10 au départ, +10 par projet, 100 au plus). */
export function niveauRadar(region: string, projets = projetsRadar(region)): number {
  const r = jeu.catalogue!.flottes.combat.sabotage;
  return Math.min(r.radar_max, r.radar_depart + r.radar_par_projet * projets);
}

/** D936 : la chance (%) de repérage d'un Radar à ce niveau (15 % au départ, 85 % au niveau 100). */
export function chanceReperage(niveau: number): number {
  const r = jeu.catalogue!.flottes.combat.sabotage;
  const part = Math.min(1, Math.max(0, (niveau - r.radar_depart) / Math.max(1, r.radar_max - r.radar_depart)));
  return Math.min(100, Math.max(0, r.reperage_pct + (r.reperage_max_pct - r.reperage_pct) * part));
}

/** D936 : la détection de l'exotique au retour (D601) dans une région, d'après ses projets de Radar. */
export function detectionRegion(region: string, projets = projetsRadar(region)): number {
  return effetEtat(RADAR, projets) ?? 0;
}

/** Les règles des Superviseurs de la planète, leur Globe à son niveau. */
export function reglesSuperviseurs(): ReglesSuperviseurs {
  const r = { ...jeu.catalogue!.flottes.combat.sabotage };
  const globe = effetEtat(GLOBE);
  if (globe != null) r.reparation_pct_h *= globe / 100;
  return r;
}

/** D892 : la baisse des frais de port par le Port des Métropoles, en %, d'après les chantiers donnés. */
export function baissePortPct(catalogue: Donnees, chantiersIci: { [id: string]: Avancement } | undefined): number {
  const c = catalogue.chantiers.chantier.find((f) => f.id === PORT);
  if (!c) return 0;
  const v = c.effet_base + c.effet_par_niveau * (chantiersIci?.[PORT]?.niveau ?? 0);
  return Math.min(100, Math.max(0, v));
}

/** D892 : la vitesse de réparation d'une Métropole ou de la Capitale après un sabotage (% / h), ses Remparts à leur niveau. */
export function reparationVilles(): number {
  return jeu.catalogue!.flottes.combat.sabotage.reparation_pct_h * ((effetEtat(REMPART) ?? 100) / 100);
}
