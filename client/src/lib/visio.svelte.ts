// Le visiophone (maquette : minimap + visiophone, D93) : c'est là que parlent l'IA personnelle du
// joueur et les compagnies, et là que s'ouvre le détail de tout ce que le joueur examine. Il vit
// dans le cadre du jeu, pas dans une page : il ne se recharge pas quand on change de page (D524).

import { untrack } from 'svelte';
import { auDoigt } from './doigt';
import textes from '../textes/fr.json';
import type { Action } from '../types/Action';
import type { IdBatiment } from '../types/IdBatiment';
import { remplir } from './format';
import { ui } from './interface.svelte';
import { jeu } from './base.svelte';
import { VIEUX_STOCK } from './tourelles';

/** Qui parle : l'IA du joueur, le Fixer, ou une compagnie de la Métropole. */
export type Voix = 'ia' | 'fixer' | 'cashcaillou' | 'pilote' | 'sellr' | 'repair';
/**
 * Une réplique, avec son numéro (« E1M3 » = étape 1, message 3) pour la retrouver dans les textes.
 * `attend` : la réplique passe d'elle-même quand le joueur a fait ce geste (D531).
 * `montre` : ce que la réplique désigne à l'écran, qui clignote tant qu'elle est affichée.
 * `si` : la réplique ne se dit que si le joueur a fait ce choix (« piste:calcul »), ou pas (« !horde:ras ») (D1365).
 * `tel` : le texte sur téléphone, quand celui du PC parle d'un endroit de l'écran qui n'y existe pas.
 */
export type Replique = { code: string; voix: Voix; texte: string; attend?: string; montre?: string; tel?: string; si?: string };

/** Étapes de la prise en main : les mêmes nombres que dans le moteur (`etat.rs`, `TUTO_*`). */
export const TUTO = {
  TRANSFERER_IA: 0,
  OUVRIR_CENTRALE: 1,
  ALLUMER_CENTRALE: 2,
  REBRANCHER_COMMANDEMENT: 3,
  ACTIVER_QUAI: 4,
  OUVRIR_ENTREPOT: 5,
  OUVRIR_METROPOLE: 6,
  VENDRE_MINERAI: 7,
  OUVRIR_RADIO: 8,
  FERMER_RADIO: 9,
  COMMANDER_REPAIR: 10,
  RELANCER_FOREUSE: 11,
  VOIR_ROBOTS: 12,
  POSER_ROBOTS: 13,
  VIDER_FOREUSE: 14,
  RETIRER_ROBOTS: 15,
  AFFECTER_MAINTENANCE: 16,
  REPARER_BASE: 17,
  REVENDRE: 18,
  RETAPER: 19,
  REGLER_CHARGE: 20,
  OUVRIR_ANNONCES: 21,
  OUVRIR_PLANETE: 22,
  DECOUVRIR_CARTE: 23,
  ACTIVER_SPATIOPORT: 24,
  FORMER_FLOTTE: 25,
  CHARGER_PIECES: 26,
  MONTER: 27,
  ALLER_MISSION: 28,
  EN_ROUTE_MISSION: 29,
  RECUPERER: 30,
  PARTIR_LIVRER: 31,
  ARRETER: 32,
  CONTOURNER: 33,
  EN_ROUTE_VILLE: 34,
  LIVRER: 35,
  ACHETER_CARBURANT: 36,
  RENTRER: 37,
  // D1369 : pendant que le Fox rentre ; l'étape 39 ne se joue plus.
  RAFFINER: 38,
  DECHARGER: 40,
  RELANCER_PERIMETRE: 41,
  POSER_TOURELLES: 42,
  /** D1369 : la horde attaque, puis la Capitale accorde le crédit de développement. */
  CREDIT: 43,
  // 44 à 46 : les anciennes étapes du Recycleur (D552), retirées en D855 ; le moteur fait passer au jeu libre
  /** Fin de ce qui est écrit : le joueur joue librement, le reste de la base attend la suite. */
  LIBRE: 47,
  FINI: 100,
} as const;

const t = textes.jeu.tutoriel;
const scenes: Record<string, Replique[]> = t.scenes as Record<string, Replique[]>;
const objectifs: Record<string, string> = t.objectifs;

export const visio = $state<{
  /** Répliques en attente ; la première est à l'écran. */
  file: Replique[];
  /** Dernière étape dont la scène a été jouée (null : rien encore). */
  etape: number | null;
  /** D1478 : les répliques de la scène, dites et à dire, pour les points de progression. */
  total: number;
  /** Les derniers messages passés, pour pouvoir les relire. */
  passees: Replique[];
}>({ file: [], etape: null, total: 0, passees: [] });

/** La première étape de chaque chapitre de la prise en main (titres dans les textes). */
const CHAPITRES = [
  TUTO.TRANSFERER_IA,
  TUTO.OUVRIR_ENTREPOT,
  // D2005 : la nuée et le bâtiment à retaper finissent ce chapitre ; la Centrale ouvre celui de la mission.
  TUTO.COMMANDER_REPAIR,
  TUTO.REGLER_CHARGE,
  TUTO.ACTIVER_SPATIOPORT,
  TUTO.PARTIR_LIVRER,
  // D1369 : le chapitre 7 commence pendant que le Fox rentre, à la Raffinerie.
  TUTO.RAFFINER,
  // D855 : le chapitre des déchets (Recycleur) a quitté la prise en main.
];

/** Où en est la prise en main : le chapitre en cours, et la part faite de chacun (de 0 à 1). */
export function progression(etape: number): { titre: string; numero: number; parts: number[] } | null {
  if (etape >= TUTO.LIBRE) return null;
  const parts = CHAPITRES.map((debut, i) => {
    const fin = CHAPITRES[i + 1] ?? TUTO.LIBRE;
    return Math.max(0, Math.min(1, (etape - debut) / (fin - debut)));
  });
  const rang = CHAPITRES.filter((debut) => etape >= debut).length - 1;
  return { titre: t.chapitres[rang], numero: rang + 1, parts };
}

/** D1478 : combien de messages le joueur verra dans ces répliques. Tant qu'un choix n'est pas fait, ses réponses
 * possibles comptent pour une. */
export function aDire(file: Replique[]): number {
  const poses = file.flatMap((r) => r.attend?.match(/^choix:(.*)$/)?.[1] ?? []);
  const suites = file.filter((r) => r.si !== undefined && poses.includes(r.si.replace(/^!|:.*$/g, '')));
  return file.length - suites.length + new Set(suites.map((r) => r.si?.replace(/^!|:.*$/g, ''))).size;
}

function garder(replique: Replique | undefined): void {
  if (replique !== undefined) visio.passees = [...untrack(() => visio.passees), replique].slice(-20);
}

/** Joue la scène de l'étape atteinte (une seule fois par étape). */
export function suivreTutoriel(etape: number, valeurs: Record<string, string | number>, choix: Partial<Record<string, string>>): void {
  if (visio.etape === etape) return;
  // À l'ouverture du jeu, une base déjà sortie du premier chapitre ne rejoue rien.
  const premiereFois = visio.etape === null;
  visio.etape = etape;
  if (premiereFois && etape >= TUTO.LIBRE) return;
  // D1365 : une réplique qui dépend d'un choix reste tant que la scène ne l'a pas posé ; la réponse fait le tri.
  const toutes = scenes[String(etape)] ?? [];
  const pose = (id: string): boolean => choix[id] === undefined && toutes.some((r) => r.attend === `choix:${id}`);
  const scene = toutes.filter((r) => r.si === undefined || pose(r.si.replace(/^!|:.*$/g, '')) || vaut(r.si, choix));
  // Le joueur vient de faire ce qu'on lui demandait : la nouvelle scène remplace l'ancienne.
  garder(visio.file[0]);
  visio.file = scene.map((r) => ({ ...r, texte: remplir(ui.etroit ? (r.tel ?? auDoigt(r.texte)) : r.texte, valeurs) }));
  // Page rechargée en pleine scène : on reprend à la réplique où le joueur en était (D532).
  const [etapeLue, dejaLues] = (lireStockage() ?? '').split(':').map(Number);
  visio.total = aDire(visio.file);
  lues = premiereFois && etapeLue === etape ? Math.min(dejaLues || 0, Math.max(0, visio.file.length - 1)) : 0;
  visio.file.splice(0, lues);
  // Un choix déjà fait ne se pose plus (page rechargée ailleurs).
  const dejaFait = visio.file[0]?.attend?.match(/^choix:(.*)$/)?.[1];
  if (dejaFait && choix[dejaFait] !== undefined) {
    visio.file.shift();
    lues += 1;
  }
  debutScene = Date.now();
  noterLecture();
}

function vaut(si: string, choix: Partial<Record<string, string>>): boolean {
  const [id, option] = si.replace('!', '').split(':');
  return (choix[id] === option) !== si.startsWith('!');
}

/** D1365 : le choix que l'IA pose en ce moment au joueur (null : aucun). */
export function choixPose(): string | null {
  return attente()?.match(/^choix:(.*)$/)?.[1] ?? null;
}

/** D1365 : le joueur a répondu : la scène ne garde que ce qui va avec sa réponse. */
export function repondre(choix: string, option: string): void {
  // D2005 : la réponse a déjà ouvert la scène suivante : elle a fait le tri elle-même.
  if (choixPose() !== choix) return;
  const reponse = { [choix]: option };
  visio.file = visio.file.filter((r) => r.si === undefined || r.si.replace(/^!|:.*$/g, '') !== choix || vaut(r.si, reponse));
  visio.total = lues + aDire(visio.file);
  repliqueSuivante();
}

/** D1365 : le bâtiment que le joueur remet à neuf au chapitre 4 (l'Excavation, sans choix de sa part). */
function aRetaper(): IdBatiment {
  const c = jeu.vue?.etat.choix.retape;
  return c === 'quai' ? 'quai' : 'foreuse';
}

/** Quand la scène en cours a commencé (ms). */
let debutScene = 0;

/**
 * Le remplissage du stockage de la Foreuse, de 0 à 1 : il monte pendant que l'IA et Repair parlent,
 * et n'est plein qu'à l'alerte (D539).
 */
export function remplissageForeuse(etape: number): number {
  if (etape !== TUTO.VIDER_FOREUSE || pret()) return 1;
  return 0.94 * (1 - Math.exp(-(Date.now() - debutScene) / 14000));
}

/** D1360 : l’alerte de l’Essaim du chapitre 4. `noir` : le courant est coupé, la nuée passe (Alerte.svelte). */
export const alerte = $state({ noir: false });
export function couperCourant(): void {
  alerte.noir = true;
}
/** La nuée est passée : le courant revient, l’IA reprend. */
export function finAlerte(): void {
  alerte.noir = false;
  if (attente() === 'silence') repliqueSuivante();
}

/** Vrai quand l'IA apprend au joueur à choisir sa Métropole favorite. */
export function choixVille(): boolean {
  return attente() === 'villes' || attente() === 'favori';
}

// D879 : gardé par compte dans le navigateur (et non plus le temps d'un onglet), pour qu'une
// reconnexion reprenne la scène à la réplique où le joueur en était, sans rejouer le chapitre.
let CLE_LECTURE = 'fondation.visio';
/** À l'ouverture du jeu : la clé de lecture du compte connecté. */
export function lireVisio(pseudo: string): void {
  CLE_LECTURE = `fondation.visio.${pseudo}`;
}
function lireStockage(): string | null {
  try {
    return localStorage.getItem(CLE_LECTURE);
  } catch {
    return null;
  }
}
/** Nombre de répliques déjà passées dans la scène en cours. */
let lues = 0;
function noterLecture(): void {
  try {
    localStorage.setItem(CLE_LECTURE, `${visio.etape}:${lues}`);
  } catch {
    // Navigateur sans stockage : la scène repartira du début, rien de grave.
  }
}

/** Passe à la réplique suivante. */
export function repliqueSuivante(): void {
  garder(visio.file[0]);
  if (visio.file.shift() !== undefined) lues += 1;
  noterLecture();
}

/** D1345 : vrai quand des explications précèdent la prochaine consigne (le joueur peut les sauter). */
export function explicationsAPasser(): boolean {
  return visio.file.length > 1 && visio.file[0].attend === undefined;
}

/** D1345 : « Passer les explications » : va droit à la prochaine consigne, ou à la dernière réplique. */
export function passerExplications(): void {
  while (explicationsAPasser()) repliqueSuivante();
}

/** Le geste que la réplique affichée attend du joueur (null : aucun). */
export function attente(): string | null {
  return visio.file[0]?.attend ?? null;
}

/**
 * Vrai quand l'IA a fini de parler et attend le geste du joueur : c'est alors seulement que ce
 * qu'il doit cliquer apparaît et clignote.
 */
export function pret(): boolean {
  // D1354 : pendant que la horde arrive (« combat »), l’IA ne demande rien : rien ne clignote.
  // D1360 : de même pendant l’alerte du chapitre 4, où seul compte le bouton « Couper le courant ».
  // D1365 : ni pendant un choix.
  if (choixPose() !== null) return false;
  if (visio.file[0]?.attend === 'combat' || visio.file[0]?.attend === 'silence') return false;
  return visio.file.length <= 1 || visio.file[0].attend !== undefined;
}

/** Vrai si la réplique affichée désigne cet élément de l'écran. */
export function montre(cle: string): boolean {
  return visio.file[0]?.montre === cle;
}

/** Vrai si la réplique affichée se ferme par un bouton (les consignes, elles, attendent le geste). */
export function aBouton(etape: number): boolean {
  if (visio.file.length === 0) return false;
  // D1345 : « compris » est un geste comme un autre, fait d'un clic sur le bouton.
  if (visio.file[0].attend === 'compris') return true;
  if (visio.file[0].attend !== undefined) return false;
  return visio.file.length > 1 || etape >= TUTO.LIBRE;
}

/** Ce que le joueur peut faire une fois le chapitre fini (null : rien à rappeler). */
export function objectif(etape: number): string | null {
  // D1361 : en jeu libre, les buts sont au carnet de colonie (Carnet.svelte).
  return objectifs[String(etape)] || null;
}

/** Le bâtiment où l'IA envoie le joueur à cette étape : son bouton clignote. */
export function batimentVise(etape: number): IdBatiment | null {
  switch (etape) {
    case TUTO.OUVRIR_CENTRALE:
    case TUTO.ALLUMER_CENTRALE:
    case TUTO.REGLER_CHARGE:
      return 'centrale';
    case TUTO.REBRANCHER_COMMANDEMENT:
      return 'commandement';
    case TUTO.AFFECTER_MAINTENANCE:
    case TUTO.REPARER_BASE:
      return 'chantier';
    case TUTO.ACTIVER_QUAI:
    case TUTO.CHARGER_PIECES:
      return 'quai';
    case TUTO.OUVRIR_ENTREPOT:
    case TUTO.VOIR_ROBOTS:
      return 'entrepot';
    case TUTO.RELANCER_FOREUSE:
    case TUTO.POSER_ROBOTS:
    case TUTO.VIDER_FOREUSE:
    case TUTO.RETIRER_ROBOTS:
      return 'foreuse';
    case TUTO.RETAPER:
      return aRetaper();
    case TUTO.ACTIVER_SPATIOPORT:
      return 'spatioport';
    case TUTO.FORMER_FLOTTE:
      return attente() === 'carcasse' ? 'spatioport' : null;
    case TUTO.RELANCER_PERIMETRE:
    case TUTO.POSER_TOURELLES:
      return 'perimetre';
    case TUTO.RAFFINER:
      return 'raffinerie';
    default:
      return null;
  }
}

/** Le bâtiment qui apparaît à cette étape : caché tant que l'IA ne l'a pas annoncé. */
export function batimentCache(etape: number): IdBatiment | null {
  if (pret()) return null;
  if (etape === TUTO.OUVRIR_CENTRALE) return 'centrale';
  if (etape === TUTO.ACTIVER_QUAI) return 'quai';
  if (etape === TUTO.OUVRIR_ENTREPOT) return 'entrepot';
  if (etape === TUTO.RELANCER_FOREUSE) return 'foreuse';
  if (etape === TUTO.ACTIVER_SPATIOPORT) return 'spatioport';
  if (etape === TUTO.RELANCER_PERIMETRE) return 'perimetre';
  if (etape === TUTO.RAFFINER) return 'raffinerie';
  return null;
}

/** Pendant la prise en main, ce que dit la fiche d'un bâtiment à la place de son état (null : rien de spécial). */
export function statutDebut(etape: number, batiment: IdBatiment): { texte: string; ok: boolean } | null {
  if (batiment === 'commandement' && etape <= TUTO.REBRANCHER_COMMANDEMENT) {
    return { texte: t.commandement.eteint, ok: false };
  }
  if (batiment === 'centrale') {
    return etape <= TUTO.ALLUMER_CENTRALE ? { texte: t.centrale.arret, ok: false } : { texte: t.centrale.marche, ok: true };
  }
  if (batiment === 'perimetre') {
    const marche = etape > TUTO.RELANCER_PERIMETRE;
    return { texte: marche ? t.perimetre.marche : t.perimetre.arret, ok: marche };
  }
  if (batiment === 'foreuse' && etape === TUTO.VIDER_FOREUSE && pret()) return { texte: t.foreuse.statut_plein, ok: false };
  // D869 : avant d'être remis en route, l'en-tête le dit (plus de « En service » au-dessus d'un bâtiment éteint).
  if (batiment === 'foreuse' && etape <= TUTO.RELANCER_FOREUSE) return { texte: t.foreuse.arret, ok: false };
  if (batiment === 'quai' && etape <= TUTO.ACTIVER_QUAI) return { texte: t.quai.arret, ok: false };
  if (batiment === 'spatioport' && etape <= TUTO.ACTIVER_SPATIOPORT) return { texte: t.spatioport.arret, ok: false };
  return null;
}

/** Vrai quand l'IA envoie le joueur à la Métropole. */
export function metropoleVisee(etape: number): boolean {
  return (
    etape === TUTO.OUVRIR_METROPOLE ||
    etape === TUTO.VENDRE_MINERAI ||
    etape === TUTO.COMMANDER_REPAIR ||
    etape === TUTO.REVENDRE ||
    (etape === TUTO.ACHETER_CARBURANT && !resteAFaire('metropole'))
  );
}

/** D984 : l'IA envoie le joueur à la Capitale, chez Preum's (les annonces de missions). */
export function capitaleVisee(etape: number): boolean {
  return etape === TUTO.OUVRIR_ANNONCES || (etape === TUTO.CREDIT && pret());
}

/** La vue Planète n'apparaît qu'au message où l'IA y envoie le joueur (D541). */
export function planeteOuverte(etape: number): boolean {
  return etape > TUTO.OUVRIR_PLANETE || (etape === TUTO.OUVRIR_PLANETE && pret());
}

/** Vrai si un geste est demandé plus loin dans la scène : l'IA n'en a pas encore parlé. */
function resteAFaire(geste: string): boolean {
  return visio.file.slice(1).some((r) => r.attend === geste);
}

/** Vrai quand l'IA envoie le joueur à la vue Planète, et tant qu'elle la lui présente. */
export function planeteVisee(etape: number): boolean {
  const surCarte =
    etape === TUTO.OUVRIR_PLANETE ||
    etape === TUTO.DECOUVRIR_CARTE ||
    (etape >= TUTO.ALLER_MISSION && etape <= TUTO.LIVRER) ||
    etape === TUTO.RENTRER;
  return surCarte && planeteOuverte(etape) && !resteAFaire('planete');
}

/** Les emplacements de flotte n'apparaissent qu'au message où l'IA y envoie le joueur (D544). */
export function flottesOuvertes(etape: number): boolean {
  return etape > TUTO.FORMER_FLOTTE || (etape === TUTO.FORMER_FLOTTE && !resteAFaire('flotte'));
}

/** Vrai quand l'IA envoie le joueur à la page de sa flotte. */
export function flotteVisee(etape: number): boolean {
  const page: number[] = [TUTO.FORMER_FLOTTE, TUTO.MONTER, TUTO.DECHARGER];
  return page.includes(etape) && flottesOuvertes(etape) && pret() && attente() !== 'carcasse';
}

/** Le lieu de la carte que l'IA demande de cliquer à cette étape (null : aucun). */
export function lieuVise(etape: number): string | null {
  switch (etape) {
    case TUTO.ALLER_MISSION:
    case TUTO.RECUPERER:
      return 'mission';
    case TUTO.PARTIR_LIVRER:
    case TUTO.CONTOURNER:
    case TUTO.LIVRER:
      return jeu.catalogue?.metropole.ville[0].id ?? 'port_selene'; // la plus proche (D684)
    case TUTO.RENTRER:
      return 'base';
    default:
      return null;
  }
}

/** Vrai quand l'IA rappelle le joueur dans les bâtiments de sa base. */
export function baseVisee(etape: number): boolean {
  const ailleurs = [null, 'carcasse'].includes(attente()) || attente()?.startsWith('batiment:');
  return attente() === 'base' || (pret() && ailleurs === true && batimentVise(etape) !== null);
}

/** Après une remise à zéro de la base, la scène reprend à son premier message. */
export function oublierLecture(): void {
  try {
    localStorage.removeItem(CLE_LECTURE);
  } catch {
    // Rien à oublier.
  }
}

/** Le bouton de remise en route d'un bâtiment à cette étape : il prend la place de « Retaper ». */
export function actionDebut(etape: number, batiment: IdBatiment): { action: Action; libelle: string } | null {
  const a = t.actions;
  if (etape === TUTO.ALLUMER_CENTRALE && batiment === 'centrale') {
    return { action: { type: 'allumer_centrale' }, libelle: a.allumer };
  }
  const relances: [number, IdBatiment, string][] = [
    [TUTO.REBRANCHER_COMMANDEMENT, 'commandement', a.rebrancher],
    [TUTO.ACTIVER_QUAI, 'quai', a.reactiver],
    [TUTO.RELANCER_FOREUSE, 'foreuse', a.relancer],
    [TUTO.ACTIVER_SPATIOPORT, 'spatioport', a.activer],
    [TUTO.RELANCER_PERIMETRE, 'perimetre', a.rebrancher],
  ];
  const trouve = relances.find(([e, b]) => e === etape && b === batiment);
  return trouve ? { action: { type: 'relancer', batiment }, libelle: trouve[2] } : null;
}

export function oublierVisio(): void {
  visio.file = [];
  visio.etape = null;
  visio.passees = [];
  lues = 0;
}

/** Prise en main (D529) : l'Entrepôt n'est pas répertorié. On n'y voit que le minerai brut et les véhicules,
 * puis les ROBX Gen I quand l'IA les a retrouvés (D1323) ; l'Hexatag, lui, reste dans la main du joueur. */
export function repertorie(etape: number, objet: string): boolean {
  if (objet === 'hexatag') return false;
  if (etape >= TUTO.LIBRE) return true;
  if (objet === 'robx_1') return etape >= TUTO.VOIR_ROBOTS;
  if (objet === VIEUX_STOCK) return etape >= TUTO.POSER_TOURELLES;
  return objet === 'minerai_brut' || jeu.catalogue!.objets.objet.find((o) => o.id === objet)?.categorie === 'vehicule';
}

/** Prise en main : seul ce qui se pose s'examine (sa fiche s'ouvre dans le visiophone). */
export function examinable(etape: number, objet: string): boolean {
  return (
    etape >= TUTO.LIBRE ||
    // D876 : pendant les explications (E11M1, E11M2), le robot se montre sans s'ouvrir ; seulement à la consigne E11M3.
    (objet === 'robx_1' && (etape > TUTO.POSER_ROBOTS || (etape === TUTO.POSER_ROBOTS && visio.file.length <= 1))) ||
    objet === VIEUX_STOCK ||
    (objet === 'minerai_brut' && etape === TUTO.RAFFINER)
  );
}
