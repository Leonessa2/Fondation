// Les bâtiments des structures d'État (D891) : chacun a le niveau de son chantier de la Capitale, et l'effet de ce
// chantier est ce qu'il gagne (capacité, effectifs, pouvoir). D937 : ceux des bastions, des Superviseurs, le Port et
// les Remparts se montent région par région (clé `{chantier}@{région}`) ; les usines de la Capitale pour toute la
// planète. Miroir de `crates/moteur/src/batiments_etat.rs` : les deux doivent donner les mêmes règles.
import type { Avancement } from '../types/Avancement';
import type { Donnees } from '../types/Donnees';
import type { ReglesFront } from '../types/ReglesFront';
import type { ReglesSuperviseurs } from '../types/ReglesSuperviseurs';
import { batimentsStructure, jeu } from './base.svelte';
import { ecart, type Point } from './carte';
import { CAPITALE, cleRegion, regionDe } from './regions';

/** D1114 : les Prédaciens d'une escouade (le moteur : `flottes::PREDACIENS_PAR_ESCOUADE`). */
export const PREDACIENS_PAR_ESCOUADE = 10;

export const DEPOT = 'bastion_depot';
export const ENCEINTE = 'bastion_enceinte';
export const GENERATEUR = 'bastion_generateur';
export const COMMANDEMENT = 'bastion_commandement';
export const CASERNE = 'bastion_caserne';
/** D1193 : la Gare de transit : ses lignes, autant de trains à la fois vers les autres Superviseurs. */
export const GARE = 'superviseur_gare';
/** D1193 : un module du Chantier du Superviseur. */
export const DOUANE = 'superviseur_douane';
/** D1193 : le Dépôt du Superviseur : les lots en attente d'être livrés (avant, l'effet de la Gare). Plus de Globe. */
export const DEPOT_SUPERVISEUR = 'superviseur_depot';
/** Les Radars des Superviseurs (D224) et le projet contre les vers (D828) sont aussi des bâtiments du Superviseur. */
export const RADAR = 'radar';
export const EMETTEUR = 'repousse_vers';
/** D892 : les usines de la Capitale (`capitale_{id}`), le Port des Métropoles, les Remparts des villes. */
export const PREFIXE_USINE = 'capitale_';
export const PORT = 'metropole_port';
export const REMPART = 'rempart';
/** D1193 : l'infrastructure de la Capitale et des Métropoles : Chantier (les Remparts), Enceinte, Caserne, Dépôt,
 *  Commandement, ville par ville. */
export const ENCEINTE_ETAT = 'etat_enceinte';
export const CASERNE_ETAT = 'etat_caserne';
export const DEPOT_ETAT = 'etat_depot';
export const COMMANDEMENT_ETAT = 'etat_commandement';
export const INFRASTRUCTURE = [REMPART, ENCEINTE_ETAT, CASERNE_ETAT, DEPOT_ETAT, COMMANDEMENT_ETAT] as const;


function chantiers(): { [id: string]: Avancement } {
  return jeu.vue?.etat.chantiers ?? {};
}

function ficheChantier(catalogue: Donnees, id: string) {
  return catalogue.chantiers.chantier.find((c) => c.id === id);
}

/** D937 : ce chantier se finance-t-il région par région ? */
export function parRegion(id: string): boolean {
  return ficheChantier(jeu.catalogue!, id)?.par_region === true;
}

/** La clé de l'avancement d'un bâtiment d'État : par région (D937), ou pour la planète. */
function cle(id: string, region: string): string {
  return parRegion(id) ? cleRegion(id, region) : id;
}

/** Les projets reçus par le chantier d'un bâtiment d'État (dans sa région, D937). */
export function projetsEtat(id: string, region = CAPITALE): number {
  return chantiers()[cle(id, region)]?.niveau ?? 0;
}

/** Le niveau d'un bâtiment d'État. D936, D937 : un bâtiment par région part du niveau 10 et gagne 10 niveaux par
 *  projet (100 au plus) ; une usine a le niveau de son chantier. */
export function niveauEtat(id: string, region = CAPITALE): number {
  const p = projetsEtat(id, region);
  return parRegion(id) ? niveauRegion(p) : p;
}

/** Le dernier niveau d'un bâtiment d'État (100 pour un bâtiment par région). */
export function niveauMaxEtat(id: string): number {
  if (parRegion(id)) return jeu.catalogue!.flottes.combat.sabotage.radar_max;
  return ficheChantier(jeu.catalogue!, id)?.niveau.length ?? 0;
}

/** L'effet d'un bâtiment d'État après ces projets (par défaut, ceux de sa région) ; null sans chantier. */
export function effetEtat(id: string, region = CAPITALE, projets = projetsEtat(id, region)): number | null {
  const c = ficheChantier(jeu.catalogue!, id);
  return c ? c.effet_base + c.effet_par_niveau * projets : null;
}

/** D936, D937 : le niveau d'un bâtiment par région après ces projets (10, +10 par projet, 100 au plus). */
export function niveauRegion(projets: number): number {
  const r = jeu.catalogue!.flottes.combat.sabotage;
  return Math.min(r.radar_max, r.radar_depart + r.radar_par_projet * projets);
}

const memo = new Map<string, { de: object; r: ReglesFront }>();

/** Les règles du front pour un bastion de cette région (D937), ses bâtiments à leur niveau. */
export function reglesFront(region = CAPITALE): ReglesFront {
  const de = chantiers();
  const m = memo.get(region);
  if (m && m.de === de) return m.r;
  const base = jeu.catalogue!.front;
  const effet = (id: string) => effetEtat(id, region);
  const pct = (id: string) => (effet(id) ?? 100) / 100;
  const r: ReglesFront = { ...base, logistique: { ...base.logistique } };
  r.carburant_kg *= pct(DEPOT);
  r.plaques *= pct(DEPOT);
  r.munitions_kg *= pct(ENCEINTE);
  r.tenue_pct_h *= pct(GENERATEUR);
  // D1121 : les opérateurs du Commandement font aller les plaques plus loin.
  const cmd = effet(COMMANDEMENT);
  const cmd0 = effetEtat(COMMANDEMENT, region, 0);
  if (cmd && cmd0) r.plaques_par_pct *= cmd0 / cmd;
  const cas = effet(CASERNE);
  // D1114 : la Caserne, ses Prédaciens : une escouade de dix au combat par dizaine. D1159 : c'est son casernement ; ses
  // escouades viennent de la Caserne de la Capitale.
  if (cas != null) r.escouades = Math.floor(cas / PREDACIENS_PAR_ESCOUADE);
  // Les Superviseurs de cette région : leur Dépôt (D1193), leur Douane.
  const depot = effet(DEPOT_SUPERVISEUR);
  if (depot != null) r.logistique.capacite_lots = Math.max(1, Math.round(depot));
  const douane = effet(DOUANE);
  if (douane != null) r.acheminement_tx_par_t_ku *= Math.max(0, douane / 100);
  memo.set(region, { de, r });
  return r;
}

/** Les emplacements de tourelles de l'Enceinte d'un bastion de cette région (2 de plus par projet). */
export function emplacements(region = CAPITALE): number {
  const g = jeu.catalogue!.front.garnison;
  return g.emplacements + g.emplacements_par_niveau * projetsEtat(ENCEINTE, region);
}

/** D936 : les projets de la Capitale reçus par le Radar d'une région. */
export function projetsRadar(region: string): number {
  return projetsEtat(RADAR, region);
}

/** D936 : le niveau du bâtiment Radar d'une région (10 au départ, +10 par projet, 100 au plus). */
export function niveauRadar(region: string, projets = projetsRadar(region)): number {
  return niveauRegion(projets);
}

/** D936 : la chance (%) de repérage d'un Radar à ce niveau (15 % au départ, 85 % au niveau 100). */
export function chanceReperage(niveau: number): number {
  const r = jeu.catalogue!.flottes.combat.sabotage;
  const part = Math.min(1, Math.max(0, (niveau - r.radar_depart) / Math.max(1, r.radar_max - r.radar_depart)));
  return Math.min(100, Math.max(0, r.reperage_pct + (r.reperage_max_pct - r.reperage_pct) * part));
}

/** D936 : la détection de l'exotique au retour (D601) dans une région, d'après ses projets de Radar. */
export function detectionRegion(region: string, projets = projetsRadar(region)): number {
  return effetEtat(RADAR, region, projets) ?? 0;
}

/** Les règles des Superviseurs d'une région. D1193 : sans Globe, ils réparent à la vitesse de base. */
export function reglesSuperviseurs(_region = CAPITALE): ReglesSuperviseurs {
  return { ...jeu.catalogue!.flottes.combat.sabotage };
}

/** D937 : la Métropole la plus proche d'un lieu (sans la Capitale), pour le Port des cargos. */
export function metropoleProche(catalogue: Donnees, p: Point): string {
  let mieux = '';
  let e = Infinity;
  for (const id of Object.keys(catalogue.carte.villes).sort()) {
    const d = Math.hypot(...ecart(p, catalogue.carte.villes[id] as Point));
    if (d < e) {
      e = d;
      mieux = id;
    }
  }
  return mieux;
}

/** D892, D937 : la baisse des frais de port par le Port de la Métropole `ville`, en %, d'après les chantiers donnés. */
export function baissePortPct(catalogue: Donnees, chantiersIci: { [id: string]: Avancement } | undefined, ville: string): number {
  const c = ficheChantier(catalogue, PORT);
  if (!c) return 0;
  const v = c.effet_base + c.effet_par_niveau * (chantiersIci?.[c.par_region ? cleRegion(PORT, ville) : PORT]?.niveau ?? 0);
  return Math.min(100, Math.max(0, v));
}

/** D892 : la vitesse de réparation d'une Métropole ou de la Capitale après un sabotage (% / h), ses Remparts (ceux
 *  de sa région, D937) à leur niveau. */
export function reparationVilles(region = CAPITALE): number {
  return jeu.catalogue!.flottes.combat.sabotage.reparation_pct_h * ((effetEtat(REMPART, region) ?? 100) / 100);
}

/** D937 : la région d'un bastion de la carte. */
export function regionBastion(rang: number): string {
  const p = jeu.catalogue!.carte.bastion?.[rang]?.point as Point | undefined;
  return p ? regionDe(p) : CAPITALE;
}

/** D1112 : le niveau d'une structure d'État (bastion, Superviseur, Métropole, Capitale) : la somme des niveaux de ses
 *  bâtiments dans sa région — le même calcul que le moteur (batiments_etat::niveau_structure). */
export function niveauStructure(sorte: string, region = CAPITALE): number {
  return batimentsStructure(sorte).reduce((n, id) => n + niveauEtat(id, region), 0);
}

/** D1112 : les tourelles d'une sorte de structure (celles de sa fiche, [[combat.structures]]). */
export function tourellesStructure(sorte: string): string[] {
  return jeu.catalogue!.flottes.combat.structures.find((s) => s.id === sorte)?.tourelles ?? [];
}

/** D1112 : la santé au combat d'une sorte de structure (à son niveau le plus bas), en fois celle d'un Superviseur. */
export function santeRelative(sorte: string): number {
  const fiches = jeu.catalogue!.flottes.combat.structures;
  const pv = (id: string) => fiches.find((s) => s.id === id)?.pv[0] ?? 1;
  return pv(sorte) / pv('superviseur');
}
