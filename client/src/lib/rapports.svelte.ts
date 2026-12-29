// D1448 (Preda, 21/12 : « après une attaque, que le rapport soit plus facilement indiqué, qu'on ait un moyen de voir s'il a
// déjà été consulté ou nouveau, et qu'on puisse voir ce qu'on a gagné ») : les rapports de combat gardés par la base, ceux
// que le joueur n'a pas encore ouverts, et ce que chaque combat a rapporté ou coûté. Ce qui est lu suit le compte (D1436).
import textes from '../textes/fr.json';
import type { Combat } from '../types/Combat';
import type { VueBase } from '../types/VueBase';
import { jeu, nomObjet, quantiteCourte } from './base.svelte';
import { niveauCombat, titreCamp } from './combat.svelte';
import { nombre, poids, remplir } from './format';
import { monnaie } from './monnaie.svelte';
import { campDuJoueur, nomTrain } from './rapport';
import { titreStructure } from './villes';
import { TUTO } from './visio.svelte';

const t = textes.jeu.rapport;

/** Les heures des combats dont le rapport a été ouvert ; `pret` : les réglages du compte sont lus (rien n'est annoncé avant). */
export const rapports = $state<{ lus: number[]; pret: boolean }>({ lus: [], pret: false });

export function garderLus(lus: number[]): void {
  rapports.lus = lus;
}

/** Les rapports gardés par la base, le dernier combat d'abord. */
export function rapportsDe(vue: VueBase): Combat[] {
  return [...(vue.etat.combats ?? [])].sort((a, b) => b.instant - a.instant);
}

/** D1475 : les attaques que la base a subies (vagues de l'Essaim, raids). */
export function attaquesSubies(vue: VueBase): Combat[] {
  return rapportsDe(vue).filter((c) => c.defense || (c.raid && campDuJoueur(c) !== 'assaillant'));
}

export function nouveau(combat: Combat): boolean {
  return rapports.pret && !rapports.lus.includes(combat.instant);
}

/** Les rapports pas encore ouverts ; aucun pendant la prise en main, que l'IA raconte elle-même. */
export function nouveaux(vue: VueBase): Combat[] {
  return vue.etat.tutoriel < TUTO.LIBRE ? [] : rapportsDe(vue).filter(nouveau);
}

/** Ces rapports sont lus ; ceux que la base ne garde plus sont oubliés. */
export function lire(vue: VueBase, instants: number[]): void {
  const gardes = (vue.etat.combats ?? []).map((c) => c.instant);
  if (instants.every((i) => rapports.lus.includes(i) || !gardes.includes(i))) return;
  rapports.lus = gardes.filter((i) => rapports.lus.includes(i) || instants.includes(i));
}

/** Le titre d'un rapport. */
export function titre(combat: Combat): string {
  if (combat.camp) return titreCamp(combat.camp);
  if (combat.structure) return remplir(combat.structure.soutien ? t.structure.titre_soutien : t.structure.titre, { cible: titreStructure(combat.structure.cible, combat.structure.planete) });
  if (combat.raid) return campDuJoueur(combat) === 'assaillant' ? remplir(t.titre_raid, { cible: combat.raid.cible }) : remplir(t.titre_raid_subi, { attaquant: combat.raid.attaquant });
  if (combat.interception) {
    const i = combat.interception;
    return campDuJoueur(combat) === 'assaillant'
      ? remplir(t.titre_interception, { pillard: i.pillard })
      : remplir(t.titre_interceptee, { intercepteur: i.intercepteur });
  }
  if (combat.train) {
    const { pilleur, logistic } = combat.train;
    return campDuJoueur(combat) === 'assaillant' ? remplir(t.train.titre, { train: nomTrain(logistic) }) : remplir(t.train.titre_subi, { pilleur });
  }
  if (combat.defense) return t.titre_vague;
  return combat.horde ? t.titre_horde : remplir(t.titre_ruche, { n: niveauCombat(combat) });
}

/** Ce qu'un combat a fait entrer (ou sortir) : un objet, des TX, ou un poids de débris. */
export interface Gain {
  objet: string | null;
  nom: string;
  valeur: string;
  perte: boolean;
}

/** Ce que le joueur a gagné au combat, puis ce qu'on lui a pris. */
export function gains(vue: VueBase, combat: Combat): Gain[] {
  const liste: Gain[] = [];
  const objets = (quoi: { [objet in string]?: number } | undefined, perte = false) => {
    for (const [objet, kg] of Object.entries(quoi ?? {})) {
      if ((kg ?? 0) < 0.5) continue;
      liste.push({ objet, nom: nomObjet(objet), valeur: `${perte ? '−' : '+'}${poids(kg ?? 0)}`, perte });
    }
  };
  const prime = (tx: number, nom = t.prime_touchee) => {
    if (tx > 0) liste.push({ objet: null, nom, valeur: `+${nombre(tx)} ${monnaie.sigle}`, perte: false });
  };
  const assaillant = campDuJoueur(combat) === 'assaillant';
  objets({ biomasse: combat.defense?.biomasse_kg ?? combat.horde?.biomasse_kg ?? 0 });
  if (combat.raid) {
    if (assaillant) {
      objets(combat.raid.pille);
      // D1188 : une colonie abandonnée qui tombe laisse ses débris, notés au journal.
      const debris = (vue.etat.journal ?? []).find((m) => m.instant === combat.instant && m.quoi.type === 'abandonnee_attaquee')?.quoi;
      if (debris?.type === 'abandonnee_attaquee' && debris.debris_kg >= 1) {
        liste.push({ objet: 'debris_fer', nom: t.debris, valeur: `+${poids(debris.debris_kg)}`, perte: false });
      }
      prime(combat.raid.prime_tx);
    } else {
      objets(combat.raid.debris);
      objets(combat.raid.pille, true);
    }
  }
  // D1831 : l'exotique emporté d'une mine de l'État.
  objets(combat.structure?.pille);
  // D1828 : la prime de la ligue Support, pour avoir défendu une structure.
  if (combat.structure?.soutien) prime(combat.structure.soutien.prime_tx, t.prime_ligue);
  if (combat.interception && assaillant) {
    objets(combat.interception.repris);
    prime(combat.interception.prime_tx);
    // D1810 : la prime de la ligue Support.
    prime(combat.interception.prime_ligue_tx ?? 0, t.prime_ligue);
  } else if (combat.interception?.charge) objets(combat.interception.repris, true);
  // D1479 : ce que le pilleur a pris au train (des pièces ou du vrac).
  // D1862 : la prime de la ligue pour l'avoir escorté.
  const escorte = combat.train?.escorte;
  if (escorte?.base === jeu.nom) prime(escorte.prime_tx, t.prime_ligue);
  // D2037 : ce qu'un camp de bandits a laissé.
  prime(combat.camp?.prime_tx ?? 0);
  if ((combat.train && assaillant) || combat.camp) {
    for (const [objet, n] of Object.entries(combat.camp?.butin ?? combat.train?.butin ?? {})) {
      liste.push({ objet, nom: nomObjet(objet), valeur: `+${quantiteCourte(objet, n ?? 0)}`, perte: false });
    }
  }
  return liste;
}
