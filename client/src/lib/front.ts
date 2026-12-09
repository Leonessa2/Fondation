// Le front de l'Essaim côté client (D848, D861) : l'état des bastions tel que le serveur l'a donné, avancé à
// l'heure du jeu (la consommation est régulière), leur couleur sur la carte, la prime d'une livraison.

import type { EtatBastion } from '../types/EtatBastion';
import type { FicheBastion } from '../types/FicheBastion';
import type { ReglesFront } from '../types/ReglesFront';
import type { VueBase } from '../types/VueBase';
import type { Voie } from '../types/Voie';
import { jeu } from './base.svelte';
import type { Point } from './carte';

/** La couleur d'un bastion (maquette, planche 1) : tenu, faible, à sec ; une ruine ; un repli en réserve. */
export type StatutBastion = 'ok' | 'faible' | 'sec' | 'ruine' | 'reserve';
export const COULEURS_FRONT: Record<StatutBastion, string> = {
  ok: '#5fe0a0',
  faible: '#ffb547',
  sec: '#ff6b78',
  ruine: '#6f7d92',
  reserve: '#8fb0d3',
};

export function regles(): ReglesFront {
  return jeu.catalogue!.front;
}

export function bastions(): FicheBastion[] {
  return jeu.catalogue!.carte.bastion ?? [];
}

/** Un bastion pas encore connu du serveur (hors ligne, ou avant le premier passage). */
function neuf(r: ReglesFront, instant: number): EtatBastion {
  const part = r.depart_pct / 100;
  return {
    munitions_kg: r.munitions_kg * part,
    carburant_kg: r.carburant_kg * part,
    plaques: r.plaques * part,
    etat_pct: 100,
    maj_le: instant,
  };
}

/** En service : un actif ou un bastion du grand nid toujours ; un repli si l'un des actifs qu'il couvre est tombé. */
export function enService(vue: VueBase, rang: number): boolean {
  const fiche = bastions()[rang];
  if (!fiche) return false;
  if (fiche.genre !== 'repli') return true;
  return fiche.couvre.some((n) => vue.etat.bastions?.[n - 1]?.tombe_le != null);
}

/** L'état d'un bastion à `instant` : le dernier connu du serveur, avec les livraisons de la base pas encore
 *  comptées, puis la consommation depuis (une estimation : le serveur fait foi). */
export function etatBastion(vue: VueBase, rang: number, instant: number): EtatBastion {
  const r = regles();
  const connu = vue.etat.bastions?.[rang];
  const b: EtatBastion = connu ? { ...connu } : neuf(r, instant);
  for (const l of vue.etat.livraisons_bastions ?? []) {
    if (l.bastion !== rang || b.tombe_le != null) continue;
    b.munitions_kg = Math.min(r.munitions_kg, b.munitions_kg + l.munitions_kg);
    b.carburant_kg = Math.min(r.carburant_kg, b.carburant_kg + l.carburant_kg);
    b.plaques = Math.min(r.plaques, b.plaques + l.plaques);
  }
  if (b.tombe_le == null && enService(vue, rang)) {
    const h = Math.max(0, instant - b.maj_le) / 3600;
    const reste = 1 - r.intendance_pct / 100;
    b.munitions_kg = Math.max(0, b.munitions_kg - r.munitions_kg_h * reste * h);
    b.carburant_kg = Math.max(0, b.carburant_kg - r.carburant_kg_h * reste * h);
  }
  return b;
}

/** Le ravitaillement, en % : la moyenne des munitions et du carburant. */
export function ravitaillement(b: EtatBastion): number {
  const r = regles();
  return 50 * (b.munitions_kg / r.munitions_kg + b.carburant_kg / r.carburant_kg);
}

export function aSec(b: EtatBastion): boolean {
  return b.munitions_kg <= 1e-6 || b.carburant_kg <= 1e-6;
}

/** Dans combien de secondes il sera à sec sans rien recevoir (null : déjà, ou jamais). */
export function aSecDans(b: EtatBastion): number | null {
  if (b.tombe_le != null || aSec(b)) return null;
  const r = regles();
  const reste = 1 - r.intendance_pct / 100;
  const h = Math.min(b.munitions_kg / (r.munitions_kg_h * reste || Infinity), b.carburant_kg / (r.carburant_kg_h * reste || Infinity));
  return Number.isFinite(h) ? Math.round(h * 3600) : null;
}

export function statutBastion(vue: VueBase, rang: number, b: EtatBastion): StatutBastion {
  if (b.tombe_le != null) return 'ruine';
  if (!enService(vue, rang)) return 'reserve';
  if (aSec(b)) return 'sec';
  return ravitaillement(b) < regles().seuil_pct ? 'faible' : 'ok';
}

/** La place libre du dépôt : munitions, carburant, plaques (une ruine n'accepte que des plaques). */
export function place(b: EtatBastion): [number, number, number] {
  const r = regles();
  if (b.tombe_le != null) return [0, 0, Math.max(0, r.reconstruction_plaques - b.plaques)];
  return [Math.max(0, r.munitions_kg - b.munitions_kg), Math.max(0, r.carburant_kg - b.carburant_kg), Math.max(0, r.plaques - b.plaques)];
}

/** La prime du Trésor et le civisme d'une livraison (moteur, front::prime). */
export function prime(munitions: number, carburant: number, plaques: number, voie: Voie): { tx: number; civisme: number } {
  const r = regles();
  const tonnes = (munitions + carburant) / 1000;
  let tx = tonnes * r.prime_tx_par_t + plaques * r.prime_tx_par_plaque;
  let civisme = tonnes * r.civisme_par_t + (plaques / 100) * r.civisme_par_100_plaques;
  if (voie === 'superviseur') {
    tx *= 1 - r.taxe_confort_pct / 100;
    civisme *= r.civisme_confort_pct / 100;
  }
  return { tx: Math.floor(tx + 1e-9), civisme: Math.round(civisme) };
}

export function prochainConvoi(instant: number): number {
  const pas = Math.max(1, regles().convoi_toutes_s);
  return Math.ceil(instant / pas) * pas;
}

export function routeConvoiS(depuis: Point, bastion: Point): number {
  return Math.round((Math.hypot(depuis[0] - bastion[0], depuis[1] - bastion[1]) / regles().convoi_u_h) * 3600);
}

/** Le Superviseur le plus proche d'un point, et son numéro (à partir de 0). */
export function superviseurProche(point: Point): { numero: number; point: Point } | null {
  const sups = jeu.catalogue!.carte.superviseurs as Point[];
  let mieux: { numero: number; point: Point } | null = null;
  let d = Infinity;
  sups.forEach((s, numero) => {
    const e = Math.hypot(s[0] - point[0], s[1] - point[1]);
    if (e < d) {
      d = e;
      mieux = { numero, point: s };
    }
  });
  return mieux;
}

/** Ce qu'un bastion actif use par heure, en points de force de couvée (sur 100). */
export function usureH(): number {
  return regles().usure_h * 100;
}

/** Le nom d'un bastion (« Halden »). */
export function nomBastion(rang: number): string {
  return bastions()[rang]?.nom ?? '';
}
