// D1720 : une salve du Lance-missiles (D1804, D1821) gardée au journal : sa phrase, et son replay. Le serveur n'en garde que les
// comptes (tirés, contre-mesures parties, arrêtés, dégâts), pas un combat : la salve se rejoue à partir d'eux.
import textes from '../textes/fr.json';
import type { Evenement } from '../types/Evenement';
import type { VueBase } from '../types/VueBase';
import { jeu } from './base.svelte';
import { aLanceMissiles, decor, dessinDe, ligueDeLaBase, replay } from './combat.svelte';
import { nombre, remplir } from './format';
import { gen } from './missiles';
import { nomStructure, titreStructure } from './villes';

export type Salve = Extract<Evenement, { type: 'frappe_menee' | 'frappe_subie' | 'structure_frappee' }>;

/** La salve d'une ligne du journal, si c'en est une. */
export const salveDe = (q: Evenement): Salve | null => (q.type === 'frappe_menee' || q.type === 'frappe_subie' || q.type === 'structure_frappee' ? q : null);

/** Une salve d'avant D1720 n'a pas de quoi se rejouer. */
export const seRejoue = (q: Salve): boolean => q.issue.planete !== '' && q.issue.tires > 0;

/** D1847 : tant qu'il tient, le bouclier prend les missiles qui visaient les renforts au sol. */
export const abriRenforts = (q: Exclude<Salve, { type: 'structure_frappee' }>): string => (q.sur === 'renforts' && q.issue.bouclier_pv > 0 ? remplir(textes.jeu.journal.frappe_abri, { pv: nombre(q.issue.bouclier_pv) }) : '');

/** La salve en une phrase. */
export function texteSalve(q: Salve): string {
  const tj = textes.jeu.journal;
  const i = q.issue;
  const comptes = { n: i.tires, gen: i.generation > 0 ? ` ${gen(i.generation)}` : '', i: i.interceptes, pv: nombre(i.bouclier_pv) };
  if (q.type === 'structure_frappee') return remplir(tj.frappe_structure, { ...comptes, cible: nomStructure(q.structure, q.planete), pct: nombre(i.structure_pct, 1), etat: nombre(i.etat_pct) });
  const bouclier = q.sur === 'bouclier';
  if (q.type === 'frappe_menee') return remplir(bouclier ? tj.frappe_bouclier : tj.frappe_renforts, { ...comptes, cible: q.base, pct: nombre(i.renforts_pct), abri: abriRenforts(q) });
  const phrase = q.renfort ? (bouclier ? tj.frappe_chez_allie : tj.frappe_flotte) : bouclier ? tj.frappe_subie_bouclier : tj.frappe_subie_renforts;
  return remplir(phrase, { ...comptes, attaquant: q.attaquant, base: q.base, pct: nombre(i.renforts_pct), abri: abriRenforts(q) });
}

/** Les véhicules en renfort que le film montre, au plus. */
const RENFORTS_MONTRES = 6;

/** Les données du replay : une seule vague de missiles, sans assaut (D1716). Le compte des missiles arrêtés, passés malgré une
 *  contre-mesure ou venus sans en croiser est le vrai ; leur ordre, lui, n'est pas gardé : les arrêtés sont répartis. */
export function donneesSalve(vue: VueBase, q: Salve) {
  const t = textes.jeu.raid.salve;
  const i = q.issue;
  const structure = q.type === 'structure_frappee' ? q.structure : null;
  const surRenforts = q.type !== 'structure_frappee' && q.sur === 'renforts';
  const chezMoi = q.type === 'frappe_subie' && !q.renfort;
  const vehicules = surRenforts ? Math.min(RENFORTS_MONTRES, Math.max(1, i.vehicules)) : 0;
  const passes = Math.max(1, i.tires - i.interceptes);
  const [avant, max] = i.bouclier ?? [0, 0];
  const part = (x: number) => Math.round(Math.min(1, Math.max(0, x)) * 1000) / 1000;
  const surBouclier = max > 0 ? i.bouclier_pv / max : 0;
  const perte = structure ? i.structure_pct / 100 : surRenforts ? i.renforts_pct / 100 / vehicules : surBouclier;
  // D1847 : les missiles partis sur les renforts que le bouclier a pris ; s'il tient encore, ceux qu'elle a touchés volent.
  const parMissile = (jeu.catalogue!.flottes.combat.missiles.puissance[i.generation - 1] ?? 0) * jeu.catalogue!.metiers.raider.frappe.bouclier_par_puissance;
  const pris = surRenforts && parMissile > 0 ? Math.min(passes, Math.ceil(i.bouclier_pv / parMissile - 1e-6)) : 0;
  const enVol = surRenforts && i.renforts_pct > 0 && avant - i.bouclier_pv > 0;
  const reste = surRenforts ? part(Math.max(0.05, 1 - i.renforts_pct / 100 / Math.max(1, i.vehicules))) : 1;
  let malgre = i.contremesures - i.interceptes;
  let arrives = 0;
  const salve = Array.from({ length: i.tires }, (_, k) => {
    const arrete = Math.floor(((k + 1) * i.interceptes) / i.tires) > Math.floor((k * i.interceptes) / i.tires);
    const contre = arrete || malgre-- > 0;
    const dome = arrete ? pris >= passes : arrives++ < pris;
    return { de: -1, vers: vehicules > 0 && !dome ? 1 + (k % vehicules) : 0, touche: !arrete, degats: arrete ? 0 : part(pris === 0 ? perte / passes : dome ? surBouclier / pris : perte / (passes - pris)), missile: true as const, ...(contre ? { contre: 0 } : {}) };
  });
  const cible = structure ? titreStructure(structure, i.planete) : q.type === 'structure_frappee' ? '' : q.base;
  const attaquant = q.type === 'frappe_subie' ? q.attaquant : jeu.nom;
  const arretee = i.interceptes >= i.tires;
  return {
    base: true,
    ...(structure ? { structure: dessinDe(structure) } : { ligue: ligueDeLaBase(vue, chezMoi ? undefined : cible), lance: chezMoi && aLanceMissiles(vue) }),
    contremesures: i.contremesures > 0,
    sante_base: structure ? [part((i.etat_pct + i.structure_pct) / 100), part(i.etat_pct / 100)] : [1, 1],
    bouclier: max > 0 ? [part(avant / max), part((avant - i.bouclier_pv) / max)] : undefined,
    titre: t.titre,
    lieu: decor(i.planete),
    who: [q.type === 'frappe_subie' ? t.lance_missiles : t.ton_lance_missiles, structure ? cible : chezMoi ? t.ta_base : t.colonie],
    noms: [attaquant, structure ? (textes.jeu.planetes as Record<string, string>)[i.planete] ?? '' : cible],
    unites: [{ camp: 'D', type: 'bat' }, ...Array.from({ length: vehicules }, () => ({ camp: 'D', type: 'tank', ...(enVol ? { modele: 'faucon' } : {}) }))],
    sante: [1, reste].map((h) => [1, ...Array.from({ length: vehicules }, () => h)]),
    salves: [salve],
    issue: { k: arretee ? t.arretee_k : t.touchee_k, h: arretee ? t.arretee_h : t.touchee_h, txt: texteSalve(q) },
    // Une salve n'a pas de rapport détaillé : le film n'en propose pas.
    rapport: false,
  };
}

/** Ouvre le replay d'une salve, par-dessus tout le jeu. */
export function ouvrirSalve(vue: VueBase, q: Salve): void {
  replay.defense = null;
  replay.instant = null;
  replay.subi = q.type === 'frappe_subie';
  replay.adresse = `/combat/cinema.html#reel=${encodeURIComponent(JSON.stringify(donneesSalve(vue, q)))}`;
}
