// Le rapport de combat (D608), au dessin de la maquette « Rapport de combat » (maquettes/principale/project/Combat.dc.html) :
// l'issue, le détail salve par salve, le bilan par modèle et ce qui suit le combat. Tout se lit dans le
// compte rendu du moteur (unités, santé après chaque salve, tirs) : rien n'est recalculé.

import textes from '../textes/fr.json';
import type { Camp } from '../types/Camp';
import type { Combat } from '../types/Combat';
import type { VueBase } from '../types/VueBase';
import { jeu, nomObjet } from './base.svelte';
import { nomGenre } from './combat.svelte';
import { remplir } from './format';

const t = textes.jeu.rapport;

/** Le camp du joueur : l'assaillant contre une ruche, le défenseur contre une vague ; dans un raid
 *  (D685), selon que sa base l'a mené ou subi. */
export function campDuJoueur(combat: Combat): Camp {
  if (combat.raid) return combat.raid.attaquant === jeu.nom ? 'assaillant' : 'defenseur';
  return combat.defense ? 'defenseur' : 'assaillant';
}

/** Le nom du camp adverse : l'Essaim, ou la base d'en face dans un raid. */
export function nomAdverse(combat: Combat): string {
  if (!combat.raid) return t.essaim;
  return campDuJoueur(combat) === 'assaillant' ? combat.raid.cible : combat.raid.attaquant;
}

/** Le modèle d'un véhicule du joueur engagé (sa flotte, ou une flotte garée à la base raidée). */
export function modeleUnite(vue: VueBase, combat: Combat, i: number): string | null {
  const u = combat.unites[i];
  const moi = campDuJoueur(combat);
  if (u.camp !== moi) return null;
  if (u.vaisseau !== undefined) return vue.etat.flottes[combat.flotte]?.vaisseaux[u.vaisseau]?.modele ?? null;
  if (combat.raid && u.genre === 'tank') {
    // Les véhicules du défenseur, dans l'ordre de ses unités « tank » (IssueRaid.defenseurs).
    const rang = combat.unites.slice(0, i).filter((x) => x.camp === u.camp && x.genre === 'tank' && x.vaisseau === undefined).length;
    const [flotte, vehicule] = combat.raid.defenseurs[rang] ?? [-1, -1];
    return vue.etat.flottes[flotte]?.vaisseaux[vehicule]?.modele ?? null;
  }
  return null;
}

/** Un modèle engagé : ses unités (rangs dans le combat), dans l'ordre du moteur. */
export type Modele = { cle: string; nom: string; camp: Camp; joueur: boolean; unites: number[] };

/** Le nom d'une unité au rapport : le véhicule (son modèle), ou le genre de l'Essaim, la tourelle, la base. */
function nomUnite(vue: VueBase, combat: Combat, i: number): string {
  const u = combat.unites[i];
  const modele = modeleUnite(vue, combat, i);
  if (modele) return nomObjet(modele);
  if (combat.raid && (u.vaisseau !== undefined || u.genre === 'tank')) return remplir(t.vehicules_de, { nom: nomAdverse(combat) });
  if (u.vaisseau !== undefined) return t.vehicule;
  if (u.genre === 'tour') return t.tourelles;
  if (u.genre === 'garde') return t.gardes;
  if (u.genre === 'bat') return t.base;
  if (u.genre === 'ruche') return t.ruche;
  return nomGenre(u.genre, 2).replace(/^./, (c) => c.toUpperCase());
}

/** Les modèles engagés, le camp du joueur d'abord. */
export function modeles(vue: VueBase, combat: Combat): Modele[] {
  const moi = campDuJoueur(combat);
  const liste: Modele[] = [];
  combat.unites.forEach((u, i) => {
    const nom = nomUnite(vue, combat, i);
    const cle = `${u.camp}:${nom}`;
    const deja = liste.find((m) => m.cle === cle);
    if (deja) deja.unites.push(i);
    else liste.push({ cle, nom, camp: u.camp, joueur: u.camp === moi, unites: [i] });
  });
  return [...liste.filter((m) => m.joueur), ...liste.filter((m) => !m.joueur)];
}

/** La santé moyenne d'un modèle après `salve` salves (0 : avant la première), de 0 à 1. */
export function santeModele(combat: Combat, modele: Modele, salve: number): number {
  const s = combat.sante[Math.min(salve, combat.sante.length - 1)] ?? [];
  return modele.unites.reduce((somme, i) => somme + (s[i] ?? 0), 0) / modele.unites.length;
}

/** Combien d'unités d'un modèle sont neutralisées (à 0 %) après `salve` salves. */
export function neutralises(combat: Combat, modele: Modele, salve: number): number {
  const s = combat.sante[Math.min(salve, combat.sante.length - 1)] ?? [];
  return modele.unites.filter((i) => (s[i] ?? 0) <= 0).length;
}

/** Les dégâts qu'un modèle a infligés, en points (100 points = une unité entière). */
export function infliges(combat: Combat, modele: Modele): number {
  return combat.salves.flat().reduce((somme, tir) => (modele.unites.includes(tir.de) ? somme + tir.degats * 100 : somme), 0);
}

/** Une ligne du bilan par modèle. */
export type LigneBilan = { modele: Modele; engages: number; neutralises: number; restants: number; degats: number };

export function bilan(vue: VueBase, combat: Combat): LigneBilan[] {
  const fin = combat.sante.length - 1;
  return modeles(vue, combat).map((modele) => {
    const n = neutralises(combat, modele, fin);
    return { modele, engages: modele.unites.length, neutralises: n, restants: modele.unites.length - n, degats: infliges(combat, modele) };
  });
}

/** Ce qui s'est passé pendant une salve (1 à n), en une phrase ; 0 : la mise en place. */
export function journal(vue: VueBase, combat: Combat, salve: number): string {
  if (salve <= 0 && combat.raid) return remplir(t.journal.depart_raid, { attaquant: combat.raid.attaquant, cible: combat.raid.cible });
  if (salve <= 0) return combat.defense ? t.journal.depart_vague : t.journal.depart_ruche;
  const tirs = combat.salves[salve - 1] ?? [];
  const morceaux = [remplir(t.journal.tirs, { n: tirs.length, touches: tirs.filter((x) => x.touche).length })];
  for (const modele of modeles(vue, combat)) {
    const tombes = neutralises(combat, modele, salve) - neutralises(combat, modele, salve - 1);
    if (tombes > 0) {
      morceaux.push(
        remplir(modele.joueur ? t.journal.perdu : t.journal.neutralise, { n: tombes, nom: modele.nom }),
      );
    }
  }
  if (morceaux.length === 1) morceaux.push(t.journal.aucun);
  return `${remplir(t.journal.salve, { n: salve })} ${morceaux.join(' ')}`;
}

/** L'issue, pour le bandeau : victoire, défaite, ou repli (contre une ruche encore debout). */
export function issue(combat: Combat): { texte: string; ton: 'victoire' | 'defaite' | 'repli' } {
  if (combat.raid) {
    // Le raid (D685) : la flotte repoussée, la colonie pillée (ou tombée), ou touchée sans pillage.
    const assaillant = campDuJoueur(combat) === 'assaillant';
    const pille = Object.values(combat.raid.pille).some((kg) => (kg ?? 0) > 1e-6) || combat.raid.tombee;
    if (combat.flotte_detruite) return assaillant ? { texte: t.defaite, ton: 'defaite' } : { texte: t.victoire, ton: 'victoire' };
    if (pille) return assaillant ? { texte: t.victoire, ton: 'victoire' } : { texte: t.defaite, ton: 'defaite' };
    return assaillant ? { texte: t.repli, ton: 'repli' } : { texte: t.raid_tenu, ton: 'repli' };
  }
  if (combat.defense) return combat.defense.repoussee ? { texte: t.victoire, ton: 'victoire' } : { texte: t.defaite, ton: 'defaite' };
  if (combat.ruche_detruite) return { texte: t.victoire, ton: 'victoire' };
  if (combat.flotte_detruite) return { texte: t.defaite, ton: 'defaite' };
  return { texte: t.repli, ton: 'repli' };
}

/** Les dégâts que garde le camp du joueur, en points (pour la réparation des véhicules). */
export function pointsPerdus(combat: Combat): number {
  const fin = combat.sante.at(-1) ?? [];
  const debut = combat.sante[0] ?? [];
  const moi = campDuJoueur(combat);
  // Les véhicules du joueur : sa flotte, ou (raid subi, D685) les flottes garées à sa base.
  const vehicule = (u: Combat['unites'][number]) =>
    u.camp === moi && (u.vaisseau !== undefined || (combat.raid !== undefined && u.genre === 'tank'));
  return combat.unites.reduce((somme, u, i) => (vehicule(u) ? somme + Math.max(0, (debut[i] ?? 0) - (fin[i] ?? 0)) * 100 : somme), 0);
}

/** Le prix de la réparation à la base pour ces points (D604). */
export function prixReparation(points: number): number {
  return Math.ceil(points * jeu.catalogue!.flottes.combat.reparation_tx_par_point - 1e-9);
}
