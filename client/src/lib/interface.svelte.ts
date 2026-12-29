// État de l'interface de jeu : largeur de l'écran, et ce que le joueur a sélectionné.
// La sélection s'affiche dans la fiche (colonne de droite sur PC, tiroir du bas sur téléphone).

import type { Point } from './carte';
import { SUJET_BASE, type Sujet } from './ecrans';
import { aller, ouvertures, retour } from './etat.svelte';
import type { Combustible } from '../types/Combustible';
import type { IdBatiment } from '../types/IdBatiment';
import type { Piece } from '../types/Piece';

/** Les trois sortes d'emplacements des bâtiments (hors Centrale). */
export type Sorte = 'robots' | 'personnel' | 'baies';

export type Selection =
  /** Un objet de l'inventaire. */
  | { genre: 'objet'; objet: string }
  /** Un emplacement libre d'un bâtiment : choisir quoi y poser. */
  | { genre: 'libre'; sorte: Sorte }
  /** Des objets en place dans un bâtiment (une génération de ROBX, d'androïdes, de baies). */
  | { genre: 'pose'; sorte: Sorte; generation: number }
  /** Une case d'une ligne de la Centrale (vide ou non). */
  | { genre: 'piece'; ligne: number; piece: Piece; place: number }
  /** D882 : les réglages d'un étage d'une ligne de la Centrale (toutes ses pompes, chaudières ou turbines). */
  | { genre: 'etage'; ligne: number; piece: Piece }
  /** D887 : ce qu'excave une ligne de l'Excavation (sous-sol ou gisement). */
  | { genre: 'source'; ligne: number }
  /** D917 : la nappe phréatique d'une ligne de la Centrale, et la part de son abonnement eau. */
  | { genre: 'nappe'; ligne: number }
  | { genre: 'abo_eau'; ligne: number }
  /** Un emplacement d'outil de la Centrale. */
  | { genre: 'outil'; emplacement: number }
  /** Un combustible du stock de la Centrale. */
  | { genre: 'combustible'; combustible: Combustible }
  /** L'ordre des combustibles d'une ligne de la Centrale (aucune = réglages généraux). */
  | { genre: 'combustibles'; ligne: number | null }
  /** Un emplacement du hangar du Spatioport : un vaisseau actif, ou libre (aucune position). */
  | { genre: 'vaisseau'; position: number | null }
  /** La puissance générale de la Centrale (mode et charge). */
  | { genre: 'puissance' }
  /** Une amélioration (+1) ou une rétrogradation (−1) à confirmer. */
  | { genre: 'travaux'; batiment: IdBatiment; sens: 1 | -1 }
  /** Un équipement (ou la soute) d'un véhicule d'une flotte : l'améliorer, le démonter (D548). */
  | { genre: 'equipement'; flotte: number; position: number; equipement: string }
  /** Une tourelle posée au Périmètre (D575 : elle se retire depuis la fiche, jamais de sa place). */
  | { genre: 'tourelle'; position: number }
  /** D1548 : le module de tir d'une ligne du Périmètre. */
  | { genre: 'module_tir'; ligne: number }
  /** D974 : un générateur de bouclier posé dans le Dôme. */
  | { genre: 'generateur'; position: number }
  /** D1189 : le radar posé dans le Périmètre. */
  | { genre: 'radar' }
  /** D1817 : les missiles contre-mesure d'une génération, chargés dans le système du Périmètre. */
  | { genre: 'contremesure'; objet: string }
  /** D2024 : un type de munitions gardé au Périmètre, pour le renvoyer à l'Entrepôt. */
  | { genre: 'munition'; objet: string }
  /** D943 : le module d'une ligne de l'Excavation (vidage) ou de la Centrale (ravitaillement). */
  | { genre: 'module_ligne'; batiment: 'foreuse' | 'centrale'; ligne: number }
  /** Un module posé dans un bâtiment (D572, D575). */
  | { genre: 'module'; batiment: IdBatiment; objet: string }
  /** L'équipe de maintenance du Chantier (D572, D575). */
  | { genre: 'maintenance' }
  /** Un objet rangé dans le stockage d'un équipement de véhicule (D546, D575). */
  | { genre: 'contenu'; flotte: number; position: number; equipement: string; objet: string }
  /** D969 : une pièce de la soute à installer dans un véhicule (un équipement), ou à activer (ce qui se range dans
   *  l'un de ses équipements : Moteur M4, cellules…). Rien ne s'installe d'un clic sans ce panneau. */
  | { genre: 'installer'; flotte: number; position: number; objet: string }
  /** D1438 : un objet de la soute d'une flotte (d'un de ses véhicules, ou de toute la flotte), pour en jeter. */
  | { genre: 'soute'; flotte: number; position: number | null; objet: string };

/** Ce qui « appelle » dans le visiophone (D550) : l'item ou le bouton cliqué y montre son illustration,
 * comme une communication entrante. Mis à jour par la fiche ouverte. */
export type Appel = {
  /** Change à chaque nouvel appel : relance l'effet de parasites. */
  cle: string;
  photo?: string;
  trace: string;
  couleur?: string;
  nom: string;
  sous: string;
};

/** D1432 : un téléphone couché a aussi la version téléphone (il est large, mais trop bas pour celle du PC). */
const etroit = window.matchMedia('(max-width: 900px), (max-height: 480px) and (pointer: coarse)');
/** D1508 : un téléphone couché : les lieux passent à gauche, les vues à droite, sous les pouces ; la page garde la hauteur. */
const couche = window.matchMedia('(max-height: 480px) and (min-width: 600px)');
/** D1440 : assez large pour que le visiophone prenne une colonne entière. */
const grand = window.matchMedia('(min-width: 1600px)');
const CLE_COLONNE = 'fondation.colonne.repliee';
/** D1152 : les conseils de l'Aide de camp, que le joueur peut couper (choix gardé d'une visite à l'autre). */
const CLE_CONSEILS = 'fondation.conseils';
/** D1171 (Q-K237) : les conseils que le joueur a fait taire (« OK, compris »), tant que leur situation dure. */
const CLE_TUS = 'fondation.conseils.tus';

export const ui = $state<{
  /** Vrai sur un écran étroit (téléphone) : mise en page mobile de la maquette. */
  etroit: boolean;
  /** D1508 : un téléphone couché. */
  couche: boolean;
  /** D1440 : un grand écran (1600 px et plus). */
  grand: boolean;
  selection: Selection | null;
  /** L'illustration de la fiche ouverte, montrée sur l'écran du visiophone. */
  appel: Appel | null;
  /** Canal Radio déplié. */
  radio: boolean;
  /** D2006 : la prise en main se termine : la carte finale, puis le premier pas en jeu libre. */
  adieux: boolean;
  /** Objet dont l'offre de rachat est ouverte dans le visiophone (Métropole). */
  offre: string | null;
  /** La compagnie qui fait cette offre. */
  acheteur: string | null;
  /** D1444 : le colon dont on lit le dossier public. */
  colon: string | null;
  /** D2051 : le colon à qui la radio écrit en privé. */
  ecrire: string | null;
  /** L'annonce de mission ouverte dans le visiophone (D541). */
  mission: string | null;
  /** L'enseigne dont le panier s'affiche dans le visiophone, et la Métropole d'où part le cargo (D574). */
  panier: { enseigne: string; ville: string } | null;
  /** Sur la page de la ville ou d'un quartier : le visiophone liste tous les paniers (maquette v4, D586). */
  paniersVille: string | null;
  /** La page d'enseigne ouverte en jeu libre (maquette V5, D748) : le visiophone en tient compte. */
  enseigne: { id: string; ville: string } | null;
  /** D1524 : le panier de cette enseigne, demandé depuis sa page : le visiophone replié s'ouvre dessus. 0 : pas demandé ;
   *  sinon un numéro, nouveau à chaque clic. */
  panierDemande: number;
  /** Carte : niveau de zoom (0 = K, 1 = K4, 2 = K42), couches masquées, mission cliquée. */
  zoom: number;
  couchesCachees: string[];
  repereMission: boolean;
  /** D1837, D1838 : ce que voient les radars, sur la carte : montré, caché, ou d'office (nul). */
  veille: boolean | null;
  /** La veille du Support montre ce que voient les radars d'une flotte en vol ; faux : au sol. */
  veilleVol: boolean;
  /** Le lieu ouvert sur la carte, et la flotte à qui l'on donne des ordres (D544). */
  lieuCarte: string | null;
  /** Le lieu à ouvrir depuis une autre page : la carte l'ouvre et le cadre avec la base en arrivant (D607). */
  ouvrirLieu: string | null;
  /** D966 : un point à montrer depuis une autre page (des coordonnées du Canal Radio, une nouvelle) : la carte s'y
   * centre et ouvre ce qui s'y trouve. */
  ouvrirPoint: Point | null;
  /** La flotte menée sur la carte ; −1 : aucune (D1462). */
  flotte: number;
  /** La possession choisie dans la colonne de gauche : les vues sont les siennes (D569). */
  sujet: Sujet;
  /** Liste des Métropoles dépliée. */
  villes: boolean;
  /** Lignes de la Centrale rabattues par le joueur. */
  lignesRabattues: number[];
  /** D913 : l'onglet ouvert du bâtiment affiché (l'inventaire ne propose que ce qui y va). */
  onglet: string | null;
  /** D566 : la colonne du visiophone repliée sur le bord droit (choix gardé d'une visite à l'autre). */
  colonneRepliee: boolean;
  /** D1152 : les conseils de l'Aide de camp dans le visiophone. */
  conseils: boolean;
  /** D1171 : les conseils tus (leurs identifiants), jusqu'à ce que leur situation cesse. */
  conseilsTus: string[];
}>({
  etroit: etroit.matches,
  couche: etroit.matches && couche.matches,
  grand: grand.matches,
  selection: null,
  appel: null,
  // D1311 (Preda, 19/12 : « le canal radio doit être de base fermé ») : fermé à l'ouverture du jeu, même sur un grand
  // écran ; la prise en main l'ouvre à son étape.
  radio: false,
  adieux: false,
  offre: null,
  acheteur: null,
  colon: null,
  ecrire: null,
  mission: null,
  panier: null,
  paniersVille: null,
  enseigne: null,
  panierDemande: 0,
  zoom: 0,
  couchesCachees: [],
  repereMission: false,
  veille: null,
  veilleVol: false,
  lieuCarte: null,
  ouvrirLieu: null,
  ouvrirPoint: null,
  flotte: -1,
  sujet: SUJET_BASE,
  villes: false,
  lignesRabattues: [],
  onglet: null,
  colonneRepliee: lireColonne(),
  conseils: lireConseils(),
  conseilsTus: lireTus(),
});

function lireTus(): string[] {
  try {
    const liste: unknown = JSON.parse(localStorage.getItem(CLE_TUS) ?? '[]');
    return Array.isArray(liste) ? liste.filter((x): x is string => typeof x === 'string') : [];
  } catch {
    return [];
  }
}

function garderTus(): void {
  try {
    localStorage.setItem(CLE_TUS, JSON.stringify(ui.conseilsTus));
  } catch {
    // Stockage refusé : le choix vaut pour la session.
  }
}

/** D1171 (Preda, 17/12, Q-K237 : « un bouton OK, compris fait taire une alerte pour cette situation si le joueur veut
 * rester comme ça ») : ce conseil se tait jusqu'à ce que sa situation cesse. */
export function taireConseil(id: string): void {
  if (!ui.conseilsTus.includes(id)) ui.conseilsTus = [...ui.conseilsTus, id];
  garderTus();
}

/** D1171 : une situation qui a cessé n'est plus tue : si elle revient, son conseil revient aussi. */
export function oublierTus(actifs: string[]): void {
  const restent = ui.conseilsTus.filter((id) => actifs.includes(id));
  if (restent.length !== ui.conseilsTus.length) {
    ui.conseilsTus = restent;
    garderTus();
  }
}

function lireConseils(): boolean {
  try {
    return localStorage.getItem(CLE_CONSEILS) !== '0';
  } catch {
    return true;
  }
}

/** D1152 : active ou coupe les conseils de l'Aide de camp, et retient ce choix. */
export function activerConseils(actifs: boolean): void {
  ui.conseils = actifs;
  try {
    localStorage.setItem(CLE_CONSEILS, actifs ? '1' : '0');
  } catch {
    // Stockage refusé : le choix vaut pour la session.
  }
}

function lireColonne(): boolean {
  try {
    // D1432 : sous 1 600 px, il couvre la page : replié tant que le joueur n'a rien choisi.
    const choix = localStorage.getItem(CLE_COLONNE);
    return choix === null ? window.innerWidth < 1600 : choix === '1';
  } catch {
    return false;
  }
}

/** Replie (ou rouvre) la colonne du visiophone, et retient ce choix. */
export function replierColonne(repliee: boolean): void {
  ui.colonneRepliee = repliee;
  try {
    localStorage.setItem(CLE_COLONNE, repliee ? '1' : '0');
  } catch {
    // Stockage refusé : le choix vaut pour la session.
  }
}

// D1432 : au téléphone, Retour ferme la radio, la fiche ou l'offre avant de changer de page.
retour.fermer = () => {
  if (!ui.etroit) return false;
  // D2041 : ce qui s'est ouvert en dernier, par-dessus le reste.
  const derniere = ouvertures.liste.at(-1);
  if (derniere) derniere();
  else if (ui.radio) ui.radio = false;
  else if (ui.selection !== null) ui.selection = null;
  else if (ui.offre !== null) ui.offre = null;
  else if (ui.mission !== null) ui.mission = null;
  else return false;
  return true;
};

grand.addEventListener('change', (evenement) => (ui.grand = evenement.matches));
etroit.addEventListener('change', (evenement) => {
  ui.etroit = evenement.matches;
  ui.couche = etroit.matches && couche.matches;
});
couche.addEventListener('change', () => (ui.couche = etroit.matches && couche.matches));

export function selectionner(selection: Selection | null): void {
  ui.selection = selection;
}

/** Sélectionne, ou désélectionne si c'était déjà la sélection. */
export function basculer(selection: Selection): void {
  ui.selection = JSON.stringify(ui.selection) === JSON.stringify(selection) ? null : selection;
}

export function estSelection(selection: Selection): boolean {
  return JSON.stringify(ui.selection) === JSON.stringify(selection);
}

/** D966 : suit le lien d'une ligne du journal ; s'il vise un point, la carte s'y centre en arrivant. */
export function suivreLien(lien: { chemin: string; point?: Point }): void {
  if (lien.point) ui.ouvrirPoint = lien.point;
  aller(lien.chemin);
}
