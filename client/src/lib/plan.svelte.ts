// D1500 : le plan de défense côté interface. Les règles et les chances viennent du moteur ; ici, on nomme les ordres et les
// manœuvres, et on dit ce qu'ils font avec les chiffres des données.

import textes from '../textes/fr.json';
import type { Combat } from '../types/Combat';
import type { Annonce } from '../types/Annonce';
import type { EtatBase } from '../types/EtatBase';
import type { FicheManoeuvre } from '../types/FicheManoeuvre';
import type { FicheOrdre } from '../types/FicheOrdre';
import type { Manoeuvre } from '../types/Manoeuvre';
import type { OrdreTir } from '../types/OrdreTir';
import type { VueBase } from '../types/VueBase';
import { jeu } from './base.svelte';
import { duree, nombre, remplir } from './format';
import { chargerMoteur } from './moteur';
import { campDuJoueur } from './rapport';
import { TUTO } from './visio.svelte';

export type Ordres = [OrdreTir, OrdreTir, OrdreTir];

const t = textes.jeu.plan;

/** L'Appeau : le palier à montrer, et le plan essayé pour chacun, gardés d'un combat à l'autre (D1502). */
export const appeau = $state<{ palier: number | null; plans: Record<number, Ordres> }>({ palier: null, plans: {} });

export const regles = () => jeu.catalogue!.plan_defense;

/** D1536 : le temps qu'une brèche met à se refermer seule. */
export function dureeBreche(): string {
  const c = jeu.catalogue!;
  return duree((c.flottes.combat.defense.breche.points / c.production.commandement.reparation_seule_pct_h) * 3600);
}

/** Le plus haut palier de l'Appeau qu'on peut appeler : le premier pas encore réussi. */
export function palierOuvert(etoiles: number[]): number {
  const i = etoiles.findIndex((e) => e === 0);
  return (i < 0 ? etoiles.length : i) + 1;
}

/** D1534 : l'Appeau peut servir : la première horde est passée, et une tourelle est posée. */
export function appeauPret(vue: VueBase): boolean {
  const e = vue.etat;
  return e.tutoriel >= TUTO.LIBRE && !e.vague?.premiere && !e.vague?.tutoriel && e.tourelles.length >= regles().appeau.tourelles_min;
}
export const ficheOrdre = (id: OrdreTir): FicheOrdre => regles().ordre.find((o) => o.id === id)!;
export const ficheManoeuvre = (id: Manoeuvre): FicheManoeuvre => regles().manoeuvre.find((m) => m.id === id)!;

/** Ce que fait un ordre, avec les chiffres des données. `assaut` : donné à une flotte contre une couvée (D1516), `raid` : contre
 *  un colon (D1528) ; sinon, à la base. */
export function effetOrdre(id: OrdreTir, pour: 'base' | 'assaut' | 'raid' = 'base'): string {
  const o = ficheOrdre(id);
  const assaut = pour !== 'base';
  const phrase = remplir(assaut ? t.assaut.ordres[id] : t.ordres[id].effet, {
    tirs: o.tirs,
    puissance: nombre(o.puissance * 100),
    recu: nombre(o.recu * 100),
    apres: nombre(o.apres * 100),
    usure: assaut ? nombre(o.usure_pct * regles().assaut.usure_x) : nombre(o.usure_pct, 1),
    munitions: nombre(o.munitions * 100),
  });
  if (pour === 'raid') return [phrase, contreOrdre(id)].filter(Boolean).join(' ');
  return o.perce ? `${phrase} ${remplir(t.perce, { manoeuvre: t.manoeuvres[o.perce].nom.toLowerCase() })}` : phrase;
}

/** D1528 : dans un raid, l'ordre d'en face que celui-ci annule, et celui qui l'annule. `base` : dit à côté de ce qu'il fait
 *  contre une horde. */
export function contreOrdre(id: OrdreTir, base = false): string {
  const o = ficheOrdre(id);
  const par = regles().ordre.find((x) => x.contre === id);
  return o.contre && par ? remplir(base ? t.raid.dans_un_raid : t.raid.contre, { annule: t.ordres[o.contre].nom, par: t.ordres[par.id].nom }) : '';
}

/** D1528 : les ordres qu'avait cette colonie à mon dernier raid contre elle ; vide aux temps que le combat n'a pas atteints. */
export function ordresVus(vue: VueBase, colonie: string): (OrdreTir | undefined)[] {
  const c = [...(vue.etat.combats ?? [])].reverse().find((x) => x.duel && x.raid?.cible === colonie && x.raid.attaquant === jeu.nom);
  return c?.duel ? c.duel.ordres[1].map((o, k) => (c.duel!.debuts[k] < c.salves.length ? o : undefined)) : [];
}

/** Ce que fait une manœuvre de l'Essaim. */
export function effetManoeuvre(id: Manoeuvre): string {
  const m = ficheManoeuvre(id);
  return remplir(t.manoeuvres[id].effet, {
    degats: nombre((m.degats - 1) * 100),
    precision: nombre(Math.abs(m.precision_pts)),
    resiste: nombre((1 - m.resiste) * 100),
  });
}

/** Les icônes des ordres et des manœuvres (tracés 24 × 24, comme celles des bâtiments). */
export const TRACES_ORDRES: Record<OrdreTir, string> = {
  volonte: 'M4 12h5 M15 12h5 M12 4v5 M12 15v5 M12 12h.01',
  barrage: 'M4 20l4-9 M10 20l4-9 M16 20l4-9 M8 7l1-3 M14 7l1-3 M20 7l1-3',
  concentre: 'M12 6a6 6 0 1 0 0 12 6 6 0 1 0 0-12 M12 10a2 2 0 1 0 0 4 2 2 0 1 0 0-4 M12 2v4 M12 18v4 M2 12h4 M18 12h4',
  surcharge: 'M13 2L5 13h6l-1 9 9-12h-7z',
  rempart: 'M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z M8 12h8 M12 8v8',
};
export const TRACES_MANOEUVRES: Record<Manoeuvre, string> = {
  meute: 'M4 17l3-8 3 8 M10 17l3-10 3 10 M16 17l2.5-7L21 17',
  ruee: 'M3 7l6 5-6 5 M9 7l6 5-6 5 M15 7l6 5-6 5',
  carapace: 'M3 17a9 9 0 0 1 18 0z M12 8v9 M7 10l2 7 M17 10l-2 7',
  nuee: 'M4 8c2-3 4-3 5 0 M10 13c2-3 4-3 5 0 M15 7c2-3 4-3 5 0 M4 17c2-3 4-3 5 0 M15 18c2-3 4-3 5 0',
};
export const COULEURS_MANOEUVRES: Record<Manoeuvre, string> = { meute: '#ff9a7a', ruee: '#ff6b6b', carapace: '#ffb547', nuee: '#d79bff' };

/** Pose un ordre à un temps. Un ordre autre que « Feu à volonté » ne sert qu'une fois : posé ailleurs, les deux temps
 *  échangent. */
export function placer(ordres: Ordres, temps: number, ordre: OrdreTir): Ordres {
  const neufs: Ordres = [...ordres];
  const ailleurs = ordre === 'volonte' ? -1 : neufs.findIndex((o, k) => o === ordre && k !== temps);
  if (ailleurs >= 0) neufs[ailleurs] = neufs[temps];
  neufs[temps] = ordre;
  return neufs;
}

/** Ce qui change ce qu'on sait de la horde et les chances : elle, les ordres, et tout ce qui défend la base. */
export const cleDefense = (vue: VueBase): string =>
  vue.etat.vague ? JSON.stringify([vue.etat.vague, vue.etat.plan_defense, vue.etat.ordres_horde, ...garde(vue.etat)]) : '';
/** Ce qui défend la base. */
export const garde = (e: EtatBase): unknown[] => [
  e.tourelles, e.locations, e.securite, e.bouclier, e.dome, e.radar_perimetre, Math.round(e.bouclier_pv), Math.round(e.degats_pct), e.batiments,
  Object.entries(e.entrepot).filter(([o]) => o.includes('munitions') || o.includes('missile')),
];

/** Ce que la défense sait de la horde qui vient. */
export async function lireAnnonce(vue: VueBase): Promise<Annonce | null> {
  return (await chargerMoteur()).annonceDefense(JSON.stringify(vue.etat));
}
/** Un palier de l'Appeau, avec ces ordres. */
export async function lireApercu(vue: VueBase, palier: number, ordres: Ordres): Promise<Annonce | null> {
  return (await chargerMoteur()).apercuAppeau(JSON.stringify({ ...vue.etat, plan_defense: ordres }), palier, vue.maintenant);
}

/** Un ordre ou une manœuvre, tel qu'on le montre. */
export interface GesteJoue {
  nom: string;
  court: string;
  trace: string;
  couleur?: string;
  /** L'autre camp l'a annulé. */
  annule: boolean;
}
/** Un temps joué d'une défense, d'un assaut ou d'un raid : ses salves, ce qu'a fait l'adversaire, et l'ordre du joueur. */
export interface TempsJoue {
  k: number;
  debut: number;
  fin: number;
  eux: GesteJoue;
  nous: GesteJoue;
}

const gesteOrdre = (id: OrdreTir, face?: OrdreTir): GesteJoue => ({
  nom: t.ordres[id].nom,
  court: t.ordres[id].court,
  trace: TRACES_ORDRES[id],
  annule: face !== undefined && ficheOrdre(face).contre === id,
});

/** Les temps qu'un combat a atteints (aucun : il s'est joué sans plan). */
export function tempsJoues(combat: Combat): TempsJoue[] {
  const { duel } = combat;
  const plan = combat.defense?.plan ?? combat.assaut;
  const joue = duel ?? plan;
  const total = combat.salves.length;
  if (!joue) return [];
  const nous = duel && campDuJoueur(combat) === 'defenseur' ? 1 : 0;
  return [0, 1, 2].flatMap((k) => {
    const debut = k === 0 ? 0 : joue.debuts[k];
    if (debut >= total) return [];
    const temps = { k, debut, fin: k === 2 ? total : Math.min(total, joue.debuts[k + 1]) };
    if (duel) {
      const [a, b] = [duel.ordres[nous][k], duel.ordres[1 - nous][k]];
      return [{ ...temps, nous: gesteOrdre(a, b), eux: { ...gesteOrdre(b, a), couleur: '#ff9a7a' } }];
    }
    const [m, o] = [plan!.manoeuvres[k], plan!.ordres[k]];
    const nom = t.manoeuvres[m].nom;
    return [{ ...temps, nous: gesteOrdre(o), eux: { nom, court: nom, trace: TRACES_MANOEUVRES[m], couleur: COULEURS_MANOEUVRES[m], annule: ficheOrdre(o).perce === m } }];
  });
}
