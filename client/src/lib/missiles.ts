// D1816 à D1818 : les missiles du Lance-missiles, Gen I et Gen II : longue distance pour un Raider, courte distance pour un
// Support (D1845) ; et le système contre-mesure
// du Périmètre, qui tire de lui-même sur ceux qui arrivent (contremesures.rs).
import type { Action } from '../types/Action';
import type { Donnees } from '../types/Donnees';
import type { VueBase } from '../types/VueBase';
import { lot } from './base.svelte';
import { romain } from './couvees';

/** Des missiles d'une génération. */
export interface Charge {
  objet: string;
  generation: number;
  n: number;
}

export const gen = (g: number) => `Gen ${romain(g)}`;

const entiers = (q: number | undefined) => Math.max(0, Math.floor((q ?? 0) + 1e-9));
const lire = (objets: string[], stock: (objet: string) => number | undefined): Charge[] => objets.map((objet, i) => ({ objet, generation: i + 1, n: entiers(stock(objet)) }));

/** Les missiles que tire ma ligue. */
export const mesMissiles = (c: Donnees, vue: VueBase): string[] => (vue.etat.ligue === 'support' ? c.flottes.combat.missiles.courte : c.flottes.combat.missiles.assaut);
/** Ce missile se charge dans le Lance-missiles d'une ligue ; laquelle. */
export const ligueDuMissile = (c: Donnees, objet: string): 'raider' | 'support' | null =>
  c.flottes.combat.missiles.assaut.includes(objet) ? 'raider' : c.flottes.combat.missiles.courte.includes(objet) ? 'support' : null;

/** Ceux chargés dans mon Lance-missiles, par génération. */
export const silo = (c: Donnees, vue: VueBase) => lire(mesMissiles(c, vue), (o) => vue.etat.entrepot[`lance_missiles:${o}`]);
/** Les contre-mesures chargées dans le système du Périmètre. */
export const magasin = (c: Donnees, vue: VueBase) => lire(c.flottes.combat.missiles.contremesures, (o) => vue.etat.contremesures?.[o]);
export const total = (charges: Charge[]) => charges.reduce((s, x) => s + x.n, 0);

/** Les missiles de la génération qui part : la choisie tant qu'il en reste, sinon la plus haute chargée. */
export const aTirer = (charges: Charge[], voulue: number | null): Charge | undefined =>
  charges.find((x) => x.generation === voulue && x.n > 0) ?? [...charges].reverse().find((x) => x.n > 0);

/** Les contre-mesures que tient le magasin du Périmètre. */
export function placesMagasin(c: Donnees, vue: VueBase): number {
  const r = c.production.perimetre.contremesures;
  return r.places + Math.floor((vue.etat.batiments.perimetre?.niveau ?? 0) / Math.max(1, r.places_tous_les));
}
/** Ce qu'il peut encore recevoir. */
export const placeMagasin = (c: Donnees, vue: VueBase) => Math.max(0, placesMagasin(c, vue) - total(magasin(c, vue)));

/** Les missiles que mon Lance-missiles peut encore recevoir. */
export function placeSilo(c: Donnees, vue: VueBase, objet: string): number {
  const s = vue.batiments.find((b) => b.id === 'lance_missiles')?.stockage;
  const kg = c.objets.objet.find((o) => o.id === objet)?.poids_kg ?? 1;
  return s ? entiers((s.capacite_kg - s.poids_kg) / Math.max(1e-9, kg)) : 0;
}

/** Ce que l'Entrepôt peut y mettre d'un coup, la plus haute génération d'abord. */
function remplir(objets: string[], vue: VueBase, place: number): Charge[] {
  return lire(objets, (o) => vue.etat.entrepot[o])
    .reverse()
    .map((x) => {
      const n = Math.min(x.n, place);
      place -= n;
      return { ...x, n };
    })
    .filter((x) => x.n > 0);
}
export const aCharger = (c: Donnees, vue: VueBase) => remplir(c.flottes.combat.missiles.contremesures, vue, placeMagasin(c, vue));
export function aChargerSilo(c: Donnees, vue: VueBase): Charge[] {
  const objets = mesMissiles(c, vue);
  return remplir(objets, vue, placeSilo(c, vue, objets[0]));
}
export const chargerMagasin = (charges: Charge[]): Action => lot(charges.map(({ objet, n }) => ({ type: 'charger_contremesures', objet, quantite: n })));
export const chargerSilo = (charges: Charge[]): Action => lot(charges.map(({ objet, n }) => ({ type: 'charger', batiment: 'lance_missiles', objet, quantite: n })));

/** D1820 : le système contre-mesure d'une structure de l'État de ma planète (`bastion:3`, `capitale`, `infra:barrage_1`…) :
 *  ce qu'il tient et ses places ; aucun si elle ne peut pas en avoir. */
export function magasinEtat(vue: VueBase, structure: string): { n: number; max: number } | null {
  const m = vue.etat.contremesures_etat?.[structure];
  return m ? { n: Object.values(m.charges).reduce((s: number, q) => s + entiers(q), 0), max: m.places } : null;
}

/** Combien de fois sur cent une contre-mesure de génération `contre` arrête un missile de génération `missile`. */
export function arret(c: Donnees, contre: number, missile: number): number {
  const m = c.flottes.combat.missiles;
  return Math.min(100, Math.max(0, m.interception_pct + (contre - missile) * m.ecart_pct));
}

/** Les PV qu'un missile de cette génération ôte à un bouclier. */
export const pvBouclier = (c: Donnees, generation: number) => (c.flottes.combat.missiles.puissance[generation - 1] ?? 0) * c.metiers.raider.frappe.bouclier_par_puissance;
