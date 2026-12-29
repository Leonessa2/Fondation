// Le rapport de combat (D608), au dessin de la maquette « Rapport de combat » (maquettes/principale/project/Combat.dc.html) :
// l'issue, le détail salve par salve, le bilan par modèle et ce qui suit le combat. Tout se lit dans le
// compte rendu du moteur (unités, santé après chaque salve, tirs) : rien n'est recalculé.

import textes from '../textes/fr.json';
import type { Camp } from '../types/Camp';
import type { Combat } from '../types/Combat';
import type { HordeGardee } from '../types/HordeGardee';
import type { VueBase } from '../types/VueBase';
import { jeu, nomObjet } from './base.svelte';
import { nomGenre } from './combat.svelte';
import { remplir } from './format';
import { nomCible, titreStructure } from './villes';

const t = textes.jeu.rapport;

/** D1479 : le train attaqué, par le nom de son Logistic ; un train d'État est « de la Capitale ». */
export function nomTrain(logistic: string): string {
  const p = textes.jeu.pillage;
  return logistic === 'Capitale' ? p.nom_capitale : remplir(p.nom, { logistic });
}

/** Le camp du joueur : l'assaillant contre une ruche, le défenseur contre une vague ; dans un raid
 *  (D685), selon que sa base l'a mené ou subi. */
export function campDuJoueur(combat: Combat): Camp {
  if (combat.raid) return combat.raid.attaquant === jeu.nom ? 'assaillant' : 'defenseur';
  // L'interception (D688) : l'intercepteur attaque, le pillard se défend.
  if (combat.interception) return combat.interception.intercepteur === jeu.nom ? 'assaillant' : 'defenseur';
  // D1479 : le pilleur attaque, le Logistic a son train.
  if (combat.train) return combat.train.logistic === jeu.nom || combat.train.escorte?.base === jeu.nom ? 'defenseur' : 'assaillant';
  // D1828 : une flotte venue soutenir la structure revoit le combat depuis son camp.
  if (combat.structure?.soutien) return 'defenseur';
  return combat.defense ? 'defenseur' : 'assaillant';
}

/** D1828 : l'unité est un véhicule de la flotte du joueur venue soutenir la structure attaquée. */
function enSoutien(combat: Combat, i: number): boolean {
  const s = combat.structure?.soutien;
  return s !== undefined && i >= s.premier && i < s.premier + s.nombre;
}

/** D1833 : la horde qui attaquait le bastion que la flotte du joueur gardait. */
export const hordeGardee = (combat: Combat) => combat.structure?.soutien?.horde;

/** D1833 : les bêtes d'une horde, venues puis encore debout ; `genres` : seulement ceux-là. */
export function betes(horde: HordeGardee, genres?: string[]): { venues: number; debout: number } {
  const siens = horde.genres.filter((g) => !genres || genres.includes(g.genre));
  return { venues: siens.reduce((n, g) => n + g.venues, 0), debout: siens.reduce((n, g) => n + g.debout, 0) };
}

/** D1827 : ce que visait le pillard intercepté : une base, ou une structure de l'État. */
export const cibleInterceptee = (combat: Combat): string => nomCible(combat.interception?.cible ?? '', combat.interception?.planete);

/** Le nom du camp adverse : l'Essaim, ou la base d'en face dans un raid. */
export function nomAdverse(combat: Combat): string {
  if (combat.interception) return campDuJoueur(combat) === 'assaillant' ? combat.interception.pillard : combat.interception.intercepteur;
  if (hordeGardee(combat)) return t.essaim;
  if (combat.camp) return t.repaire.bandits;
  if (combat.structure) return combat.structure.soutien?.attaquant ?? titreStructure(combat.structure.cible, combat.structure.planete);
  if (combat.train) return campDuJoueur(combat) === 'assaillant' ? nomTrain(combat.train.logistic) : combat.train.pilleur;
  if (!combat.raid) return t.essaim;
  return campDuJoueur(combat) === 'assaillant' ? combat.raid.cible : combat.raid.attaquant;
}

/** Le modèle d'un véhicule du joueur engagé (sa flotte, ou une flotte garée à la base raidée). */
export function modeleUnite(vue: VueBase, combat: Combat, i: number): string | null {
  const u = combat.unites[i];
  const moi = campDuJoueur(combat);
  if (u.camp !== moi) return null;
  if (combat.structure?.soutien) {
    if (!enSoutien(combat, i) || u.vaisseau === undefined) return null;
    return combat.modeles?.[combat.flotte]?.[u.vaisseau] ?? vue.etat.flottes[combat.flotte]?.vaisseaux[u.vaisseau]?.modele ?? null;
  }
  if (u.vaisseau !== undefined) {
    // Dans une interception subie (D688), les véhicules du joueur sont ceux de sa flotte interceptée.
    const numero = combat.interception && moi === 'defenseur' ? combat.interception.flotte_pillard : combat.flotte;
    // D1115 : les modèles notés au combat (une unité morte a quitté la flotte depuis).
    return combat.modeles?.[numero]?.[u.vaisseau] ?? vue.etat.flottes[numero]?.vaisseaux[u.vaisseau]?.modele ?? null;
  }
  if (combat.raid && u.genre === 'tank') {
    // Les véhicules du défenseur, dans l'ordre de ses unités « tank » (IssueRaid.defenseurs).
    const rang = combat.unites.slice(0, i).filter((x) => x.camp === u.camp && x.genre === 'tank' && x.vaisseau === undefined).length;
    const [flotte, vehicule] = combat.raid.defenseurs[rang] ?? [-1, -1];
    return combat.modeles?.[flotte]?.[vehicule] ?? vue.etat.flottes[flotte]?.vaisseaux[vehicule]?.modele ?? null;
  }
  return null;
}

/** La base qui couvre la cible du raid (D689), si l'unité est un de ses véhicules. */
function renfortDe(combat: Combat, i: number): string | null {
  const u = combat.unites[i];
  if (!combat.raid || u.camp !== 'defenseur' || u.genre !== 'tank' || u.vaisseau !== undefined) return null;
  let rang = combat.unites.slice(0, i).filter((x) => x.camp === 'defenseur' && x.genre === 'tank' && x.vaisseau === undefined).length;
  rang -= combat.raid.defenseurs.length;
  if (rang < 0) return null;
  for (const r of combat.raid.renforts ?? []) {
    if (rang < r.vaisseaux.length) return r.base;
    rang -= r.vaisseaux.length;
  }
  return null;
}

/** Un modèle engagé : ses unités (rangs dans le combat), dans l'ordre du moteur. */
export type Modele = { cle: string; nom: string; camp: Camp; joueur: boolean; unites: number[]; renfort?: string };

/** Le nom d'une unité au rapport : le véhicule (son modèle), ou le genre de l'Essaim, la tourelle, la base. */
function nomUnite(vue: VueBase, combat: Combat, i: number): string {
  const u = combat.unites[i];
  // D1862 : l'escorte du train, vue par un autre que son Support.
  const escorte = combat.train?.escorte;
  if (escorte && escorte.base !== jeu.nom && u.genre === 'soutien') return remplir(t.train.escorte_de, { base: escorte.base });
  const modele = modeleUnite(vue, combat, i);
  if (modele) return nomObjet(modele);
  const renfort = renfortDe(combat, i);
  if (renfort) return remplir(t.renfort_de, { nom: renfort });
  if ((combat.raid || combat.interception || combat.train || (combat.structure?.soutien && u.camp === 'assaillant')) && (u.vaisseau !== undefined || u.genre === 'tank')) {
    // D1836 : le combat dit quel véhicule c'était ; un combat d'avant, seulement à qui il était.
    if (u.modele) return nomObjet(u.modele);
    return remplir(t.vehicules_de, { nom: nomAdverse(combat) });
  }
  if (combat.structure && u.genre === 'soutien') return combat.structure.soutien ? t.structure.autres_soutiens : t.structure.soutien;
  if (u.vaisseau !== undefined) return t.vehicule;
  // D1445 : la base et ses tourelles ne font qu'un.
  if (u.genre === 'tour') return combat.defense || combat.raid ? t.base : t.tourelles;
  // D1479 : la motrice du train et ses tourelles.
  if (u.genre === 'train') return t.train.motrice;
  if (u.genre === 'tourelle') return t.tourelles;
  if (u.genre === 'garde') return t.gardes;
  // D1463 : une structure attaquée porte son nom ; les flottes venues la soutenir ont leur ligne.
  if (combat.structure && u.genre === 'bat') return titreStructure(combat.structure.cible, combat.structure.planete);
  if (u.genre === 'bat') return combat.camp ? t.repaire.palissade : t.base;
  if (u.genre === 'ruche') return t.ruche;
  return nomGenre(u.genre, 2).replace(/^./, (c) => c.toUpperCase());
}

/** Les modèles engagés, le camp du joueur d'abord. */
export function modeles(vue: VueBase, combat: Combat): Modele[] {
  const moi = campDuJoueur(combat);
  const liste: Modele[] = [];
  combat.unites.forEach((u, i) => {
    // D2037 : un fugitif n'a pas de palissade.
    if (combat.camp?.fugitif && u.genre === 'bat') return;
    const nom = nomUnite(vue, combat, i);
    const cle = `${u.camp}:${nom}`;
    const deja = liste.find((m) => m.cle === cle);
    // Les véhicules d'un voisin en couverture (D689) sont à lui, pas au joueur.
    const renfort = renfortDe(combat, i) ?? undefined;
    if (deja) deja.unites.push(i);
    // D1828 : en soutien, seuls ses véhicules sont au joueur ; la structure et les autres flottes l'aident.
    else liste.push({ cle, nom, camp: u.camp, joueur: u.camp === moi && !renfort && (!combat.structure?.soutien || enSoutien(combat, i)), unites: [i], renfort });
  });
  // Le joueur, puis les voisins qui le couvrent (D689), puis l'adversaire.
  const aide = (m: Modele) => !m.joueur && m.camp === moi;
  return [...liste.filter((m) => m.joueur), ...liste.filter(aide), ...liste.filter((m) => !m.joueur && !aide(m))];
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
    // D1445 : la base compte pour une, tourelles comprises ; à terre seulement si son bouclier n'a rien arrêté.
    const base = modele.unites.find((i) => combat.unites[i].genre === 'bat');
    if (base !== undefined) {
      const arrete = combat.defense?.bouclier_pct ?? combat.raid?.bouclier_pct ?? 0;
      const aTerre = combat.structure ? combat.structure.etat_pct <= 0 : (combat.sante[fin]?.[base] ?? 0) <= 0 && arrete <= 0;
      const tombee = aTerre ? 1 : 0;
      return { modele, engages: 1, neutralises: tombee, restants: 1 - tombee, degats: infliges(combat, modele) };
    }
    // D1833 : le combat garde la horde par paquets ; le bilan compte ses bêtes.
    const horde = modele.camp === 'assaillant' ? hordeGardee(combat) : undefined;
    if (horde) {
      const { venues, debout } = betes(horde, modele.unites.map((i) => combat.unites[i].genre));
      return { modele, engages: venues, neutralises: venues - debout, restants: debout, degats: infliges(combat, modele) };
    }
    const n = neutralises(combat, modele, fin);
    return { modele, engages: modele.unites.length, neutralises: n, restants: modele.unites.length - n, degats: infliges(combat, modele) };
  });
}

/** Les défenses fixes d'un camp : les tourelles et les gardes d'une base, les tourelles d'un train, les tourelles vivantes d'une couvée. */
const DEFENSES = ['tour', 'tourelle', 'garde', 'aiguillon', 'sporuleur'];

/** D1432 : pourquoi le combat est perdu (ou pas gagné), en une phrase : ce qui a fait le plus de dégâts au camp du joueur.
 *  Aucune s'il a gagné, ou si rien ne l'a touché. */
export function raison(vue: VueBase, combat: Combat): string | null {
  if (issue(combat).ton === 'victoire') return null;
  const moi = campDuJoueur(combat);
  const adverses = modeles(vue, combat)
    .filter((m) => m.camp !== moi)
    .map((m) => ({ nom: m.nom, defense: DEFENSES.includes(combat.unites[m.unites[0]].genre), degats: infliges(combat, m) }))
    .filter((m) => m.degats > 0)
    .sort((a, b) => b.degats - a.degats);
  const total = adverses.reduce((s, m) => s + m.degats, 0);
  if (total <= 0) return null;
  const part = (d: number) => Math.round((d / total) * 100);
  const defenses = adverses.filter((m) => m.defense);
  const faits = defenses.reduce((s, m) => s + m.degats, 0);
  if (faits >= total / 2) return remplir(t.raison_defenses, { noms: defenses.map((m) => m.nom.toLowerCase()).join(', '), pct: part(faits) });
  return remplir(t.raison_modele, { nom: adverses[0].nom, pct: part(adverses[0].degats) });
}

/** L'issue, pour le bandeau : victoire, défaite, ou repli (contre une ruche encore debout). */
export function issue(combat: Combat): { texte: string; ton: 'victoire' | 'defaite' | 'repli' } {
  if (combat.structure?.soutien) {
    // D1828 : vu du soutien : la structure tombée, l'attaquant arrêté, ou elle tient.
    if (combat.structure.etat_pct <= 0) return { texte: t.defaite, ton: 'defaite' };
    // D1833 : une horde ne vient que pour le bastion ; debout, il est gagné.
    if (hordeGardee(combat)) return { texte: combat.flotte_detruite ? t.victoire : t.structure.tenu_k, ton: 'victoire' };
    return combat.flotte_detruite ? { texte: t.victoire, ton: 'victoire' } : { texte: t.structure.tenue_k, ton: 'repli' };
  }
  if (combat.structure) {
    // D1463 : une structure tombe rarement en une attaque : entre la chute et la flotte à terre, elle est touchée.
    if (combat.structure.etat_pct <= 0) return { texte: t.victoire, ton: 'victoire' };
    return combat.flotte_detruite ? { texte: t.defaite, ton: 'defaite' } : { texte: t.structure.touchee_k, ton: 'repli' };
  }
  if (combat.raid) {
    // Le raid (D685) : la flotte repoussée, la colonie pillée (ou tombée), ou touchée sans pillage.
    const assaillant = campDuJoueur(combat) === 'assaillant';
    const pille = Object.values(combat.raid.pille).some((kg) => (kg ?? 0) > 1e-6) || combat.raid.tombee;
    if (combat.flotte_detruite) return assaillant ? { texte: t.defaite, ton: 'defaite' } : { texte: t.victoire, ton: 'victoire' };
    if (pille) return assaillant ? { texte: t.victoire, ton: 'victoire' } : { texte: t.defaite, ton: 'defaite' };
    return assaillant ? { texte: t.repli, ton: 'repli' } : { texte: t.raid_tenu, ton: 'repli' };
  }
  if (combat.interception) {
    // L'interception (D688) : un camp à 0 % perd ; sinon le pillard passe, blessé.
    const intercepteur = campDuJoueur(combat) === 'assaillant';
    const gagne = { texte: t.victoire, ton: 'victoire' as const };
    const perd = { texte: t.defaite, ton: 'defaite' as const };
    if (combat.interception.pillard_detruit) return intercepteur ? gagne : perd;
    if (combat.flotte_detruite) return intercepteur ? perd : gagne;
    return { texte: t.repli, ton: 'repli' };
  }
  if (combat.train) {
    // D1479 : le colis pris, le pilleur à terre, ou le train passé.
    const pilleur = campDuJoueur(combat) === 'assaillant';
    if (!combat.train.pille && !combat.flotte_detruite) return { texte: t.train.passe_k, ton: 'repli' };
    return combat.train.pille === pilleur ? { texte: t.victoire, ton: 'victoire' } : { texte: t.defaite, ton: 'defaite' };
  }
  if (combat.defense) return combat.defense.repoussee ? { texte: t.victoire, ton: 'victoire' } : { texte: t.defaite, ton: 'defaite' };
  // D2037 : un camp de bandits tombe, ou il tient.
  if (combat.camp) return combat.camp.pris ? { texte: t.victoire, ton: 'victoire' } : { texte: t.defaite, ton: 'defaite' };
  // D1420 : une horde en marche, anéantie ou non.
  if (combat.ruche_detruite || combat.horde?.aneantie) return { texte: t.victoire, ton: 'victoire' };
  if (combat.flotte_detruite) return { texte: t.defaite, ton: 'defaite' };
  return { texte: t.repli, ton: 'repli' };
}

/** Les dégâts que garde le camp du joueur, en points (pour la réparation des véhicules). */
export function pointsPerdus(combat: Combat): number {
  const fin = combat.sante.at(-1) ?? [];
  const debut = combat.sante[0] ?? [];
  const moi = campDuJoueur(combat);
  // D1862 : l'escorte de son train se répare chez le Support.
  if (combat.train?.escorte && combat.train.logistic === jeu.nom) return 0;
  // Les véhicules du joueur : sa flotte, ou (raid subi, D685) les flottes garées à sa base.
  // Pas ceux d'un voisin en couverture (D689) : il les répare chez lui.
  const vehicule = (u: Combat['unites'][number], i: number) =>
    u.camp === moi &&
    (u.vaisseau !== undefined || (combat.raid !== undefined && u.genre === 'tank')) &&
    renfortDe(combat, i) === null &&
    (!combat.structure?.soutien || enSoutien(combat, i));
  return combat.unites.reduce((somme, u, i) => (vehicule(u, i) ? somme + Math.max(0, (debut[i] ?? 0) - (fin[i] ?? 0)) * 100 : somme), 0);
}

/** Le prix de la réparation à la base pour ces points (D604). */
export function prixReparation(points: number): number {
  return Math.ceil(points * jeu.catalogue!.flottes.combat.reparation_tx_par_point - 1e-9);
}
