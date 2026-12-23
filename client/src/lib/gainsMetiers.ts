// D1822, D1823 : ce que rapportent les métiers du Raider et du Support, comme le moteur (metiers.rs) : les premiers points et les
// premières bêtes de la journée rapportent le plus.
import type { Donnees } from '../types/Donnees';
import type { JourneeMetier } from '../types/JourneeMetier';

const JOUR_PARIS = new Intl.DateTimeFormat('en-CA', { timeZone: 'Europe/Paris' });
const dizaine = (x: number) => Math.round(x / 10) * 10;
const degressif = (gain: number, exposant: number, deja: number, fait: number) => gain * ((deja + fait) ** exposant - deja ** exposant);

/** Ce que le joueur a déjà fait aujourd'hui (heure de Paris) ; rien si sa dernière journée est passée. */
export function journee(etat: { journee_metier?: JourneeMetier }, maintenant: number): { points: number; betes: number } {
  const j = etat.journee_metier;
  const jour = Date.parse(JOUR_PARIS.format(maintenant * 1000)) / 86_400_000;
  return j?.jour === jour ? { points: j.points_mines, betes: j.betes } : { points: 0, betes: 0 };
}

/** L'exotique (kg, à dix près) qu'un Raider emporte pour `points` points d'état ôtés à une mine, après `deja` points aujourd'hui. */
export const butinMine = (c: Donnees, points: number, deja = 0) => dizaine(degressif(c.metiers.raider.mine.kg, c.metiers.raider.mine.exposant, deja, points));

/** Ce que la Capitale paie à un Support (TX, à dix près) pour `betes` bêtes abattues en plus, après `deja` bêtes aujourd'hui. */
export const primeBetes = (c: Donnees, betes: number, deja = 0) => dizaine(degressif(c.metiers.support.bastion.tx_betes, c.metiers.support.bastion.exposant, deja, betes));
