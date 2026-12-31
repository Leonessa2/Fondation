// La base du joueur côté interface.
//
// Le serveur garde l'état et décide de tout. L'interface reçoit cet état, puis le moteur de
// règles (WebAssembly) calcule chaque seconde ce qu'il faut afficher : pas de requête en boucle,
// et les chiffres à l'écran sont exactement ceux du serveur.

import textes from '../textes/fr.json';
import { textesDePlanete } from './planete-textes';
import type { AtelierBras } from '../types/AtelierBras';
import type { Action } from '../types/Action';
import type { CommandeVille } from '../types/CommandeVille';
import type { DemandeAdmin } from '../types/DemandeAdmin';
import type { GesteBastion } from '../types/GesteBastion';
import type { GesteCouvee } from '../types/GesteCouvee';
import type { GesteStructure } from '../types/GesteStructure';
import type { GesteTournee } from '../types/GesteTournee';
import type { GestionStructure } from '../types/GestionStructure';
import type { Bilan } from '../types/Bilan';
import type { Donnees } from '../types/Donnees';
import type { IdBatiment } from '../types/IdBatiment';
import type { EcranDefense } from '../types/EcranDefense';
import type { EtatBase } from '../types/EtatBase';
import type { DemandeAbandonnee } from '../types/DemandeAbandonnee';
import type { DemandeInteret } from '../types/DemandeInteret';
import type { DemandeButin } from '../types/DemandeButin';
import type { Raid } from '../types/Raid';
import type { Voisin } from '../types/Voisin';
import type { BilanCarburant } from '../types/BilanCarburant';
import type { Refus } from '../types/Refus';
import type { StationVoisine } from '../types/StationVoisine';
import type { DemandeCadeau } from '../types/DemandeCadeau';
import type { EssaiTournee } from '../types/EssaiTournee';
import type { FicheObjet } from '../types/FicheObjet';
import type { Chaine } from '../types/Chaine';
import type { Ingredient } from '../types/Ingredient';
import type { Deroule } from '../types/Deroule';
import type { FusionKits } from '../types/FusionKits';
import type { InteretPublic } from '../types/InteretPublic';
import type { PlanMontage } from '../types/PlanMontage';
import type { PrixMarche } from '../types/PrixMarche';
import type { ResumeCombat } from '../types/ResumeCombat';
import type { Vaisseau } from '../types/Vaisseau';
import type { ReponseBase } from '../types/ReponseBase';
import type { Trajet } from '../types/Trajet';
import type { VueBase } from '../types/VueBase';
import { api, ErreurApi, texteErreur } from './api';
import { hordeEnMots, superviseurDe, vagueReperee } from './combat.svelte';
import { duree, nombre, poids, rebours, remplir } from './format';
import { nomStructure } from './villes';
import type { PointInteret } from '../types/PointInteret';
import { suivrePresence } from './absence.svelte';
import { cheminBatiment } from './ecrans';
import { lire, type Ligne } from './journal';
import { baseEnAvance, seSouvenir } from './depart';
import { chargerMoteur, type Moteur } from './moteur';
import { sonner } from './son.svelte';
import { relireSiNeuve } from './version';
import { attente, TUTO, visio } from './visio.svelte';

/** D966 : un avis venu du journal garde son lien (un clic y mène, une position comprise). */
export type Avis = {
  genre: 'erreur' | 'succes';
  texte: string;
  lien?: Ligne['lien'];
  /** D1432 : un danger pour la base ou une flotte : il reste jusqu'à ce que le joueur le touche. */
  danger?: boolean;
};
/** Une ligne du journal de la session (Canal Radio, filtre Base). */
export type Message = { instant: number; genre: Avis['genre']; texte: string };

/**
 * L'état de la page. La vue et le catalogue sont remplacés en bloc (la vue chaque seconde) et jamais
 * modifiés sur place : on les garde « bruts », sans le suivi profond de Svelte, qui coûtait à chaque
 * battement de reconstruire un proxy pour chaque objet lu (D573).
 */
class EtatJeu {
  /** `charge` = en cours, `pret` = jouable, `panne` = impossible d'ouvrir la base. */
  phase = $state<'charge' | 'pret' | 'panne'>('charge');
  nom = $state('');
  planete = $state('');
  vue = $state.raw<VueBase | null>(null);
  catalogue = $state.raw<Donnees | null>(null);
  /** Vrai pendant qu'une action attend la réponse du serveur. */
  occupe = $state(false);
  avis = $state<Avis | null>(null);
  /** Ce qui s'est passé depuis l'ouverture de la page, du plus récent au plus ancien. */
  journal = $state<Message[]>([]);
  /** Messages du journal pas encore lus (Canal Radio replié). */
  non_lus = $state(0);
  /** La vitesse du temps de la base (D556) : 1 en temps normal. */
  vitesse = $state(1);
  /** Vrai si ce compte peut la régler (serveur d'essai seulement). */
  tempsReglable = $state(false);
}
export const jeu = new EtatJeu();

let moteur: Moteur | null = null;
// D1112 : la planète du colon, pour les chiffres que le moteur calcule (résumés de combat).
let planeteJeu = 'teide';
/** Les règles et la carte d'une planète, la sienne ou une autre ; rien tant que le moteur n'est pas chargé. */
export const catalogueDe = (planete: string) => moteur?.catalogueDe(planete) ?? null;

let etatJson = '';
/**
 * Repère de l'horloge : l'heure du jeu donnée par le serveur, et l'heure de cet appareil au même
 * moment. Entre deux réponses, le temps du jeu avance à sa vitesse (D556).
 */
let repereJeu = 0;
let repereAppareil = 0;
let minuteur: ReturnType<typeof setInterval> | undefined;
let avisMinuteur: ReturnType<typeof setTimeout> | undefined;

/** L'heure du jeu, à la fraction de seconde : pour ce qui bouge à l'écran. */
export function heure(): number {
  return repereJeu + jeu.vitesse * (Date.now() / 1000 - repereAppareil);
}
function maintenant(): number {
  return Math.floor(heure());
}

/** D2034 : les primes de la dernière réponse que le Trésor, à court, versera plus tard. */
let enAttente = 0;

function recevoir(reponse: ReponseBase): void {
  repereJeu = reponse.maintenant;
  repereAppareil = Date.now() / 1000;
  jeu.vitesse = reponse.vitesse;
  jeu.tempsReglable = reponse.temps_reglable;
  etatJson = JSON.stringify(reponse.etat);
  jourServeur = jourCommandes(reponse.etat);
  jeu.nom = reponse.nom;
  jeu.planete = reponse.planete;
  // À l'ouverture du jeu, rien ne vient d'être gagné.
  const du = jeu.vue === null ? Infinity : primesDues();
  // Une réponse du serveur se montre tout de suite, même si la page est cachée.
  battre(true);
  enAttente = primesDues() - du;
}

/** Recalcule la vue à l'heure courante (appelé chaque seconde ; une page cachée attend, sauf `force`). */
function battre(force = false): void {
  if (moteur === null || etatJson === '') return;
  if (document.hidden && jeu.vue !== null && !force) return;
  const vue = moteur.vue(etatJson, maintenant());
  if (vue === null) {
    // D2040 : le moteur de cet onglet ne sait plus lire la base : une version neuve est en ligne.
    relireSiNeuve();
    return;
  }
  jeu.vue = vue;
  if (!document.hidden) suivrePresence(jeu.nom, vue);
  suivreJournal(vue);
  annoncerEssaim(vue);
  suivreRaids(vue);
  suivreJour(vue);
}

// D1914 : les commandes du jour se tirent une fois, au serveur. Une page restée affichée quand le jour change relit sa base ;
// sinon elle les retirerait elle-même à chaque seconde. Pas toutes les pages au même instant.
let jourServeur = 0;
let relectureJour = 0;
const jourCommandes = (etat: EtatBase) => etat.commandes_jour?.jour ?? 0;
function suivreJour(vue: VueBase): void {
  if (document.hidden || jourCommandes(vue.etat) === jourServeur || Date.now() < relectureJour) return;
  const attente = Math.random() * 60_000;
  relectureJour = Date.now() + attente + 600_000;
  setTimeout(() => {
    if (jeu.vue !== null && jourCommandes(jeu.vue.etat) !== jourServeur) relireAuRetour();
  }, attente);
}

// Un raid arrivé (D685) se joue au serveur, à la lecture de la base : on la lui redemande, une fois par raid.
const raidsDemandes = new Set<string>();
function suivreRaids(vue: VueBase): void {
  for (const f of vue.etat.flottes) {
    const r = f.saut?.raid;
    const fin = r ? (r.demi_tour != null ? 2 * r.demi_tour - r.depart : r.arrivee) : 0;
    const cle = r ? `${r.nom}:${fin}` : '';
    if (r && fin + 1 <= vue.maintenant && !raidsDemandes.has(cle)) {
      raidsDemandes.add(cle);
      void api
        .base()
        .then(recevoir)
        .catch(() => {});
    }
  }
}

// Le journal du moteur (D610) : chaque nouveau message s'affiche un instant et compte comme non lu.
// À l'ouverture du jeu, ce qui est arrivé depuis la dernière lecture du Canal Radio est non lu.
let journalVu: number | undefined = undefined;
let pleinsDits: IdBatiment[] = [];
function cleLu(): string {
  return `fondation.radio.lu.${jeu.nom}`;
}
function suivreJournal(vue: VueBase): void {
  const messages = vue.etat.journal ?? [];
  if (journalVu === undefined) {
    const lu = Number(localStorage.getItem(cleLu()) ?? 0);
    jeu.non_lus += messages.filter((m) => m.instant > lu).length;
  } else {
    for (const m of messages.filter((m) => m.instant > journalVu!)) {
      const l = lire(vue, m);
      // D1537 : la réponse à un imprévu se lit déjà sur sa carte.
      if (m.quoi.type === 'incident') continue;
      // D1539 : un stockage déjà annoncé plein ne se redit pas.
      if (m.quoi.type === 'stockage_presque_plein' && pleinsDits.includes(m.quoi.batiment)) continue;
      jeu.non_lus += 1;
      afficher({ genre: l.ton === 'alerte' ? 'erreur' : 'succes', texte: l.texte, lien: l.lien, danger: l.ton === 'alerte' });
    }
  }
  pleinsDits = vue.etat.stockages_alertes ?? [];
  journalVu = Math.max(journalVu ?? 0, messages.at(-1)?.instant ?? 0);
}

/** Le Canal Radio est ouvert : tout ce qui est arrivé jusqu'ici est lu. */
export function marquerLu(): void {
  jeu.non_lus = 0;
  localStorage.setItem(cleLu(), String(maintenant()));
}

// Les vagues de l'Essaim (D607) : le Superviseur annonce celle qu'il repère, une fois. Leur issue est
// au journal du moteur (D610).
let vagueAnnoncee: string | null = null;
function annoncerEssaim(vue: VueBase): void {
  const t = textes.jeu.combat.vague;
  const v = vagueReperee(vue);
  if (v && vagueAnnoncee !== `${v.arrivee}`) {
    vagueAnnoncee = `${v.arrivee}`;
    // D1367 : celle de la prise en main, l'IA l'annonce. D1588 : celle d'un nid réveillé, il vient de verser la toxine.
    if (v.tutoriel || v.toxine) return;
    const texte = remplir(t.radio_reperee, {
      superviseur: superviseurDe(v.ruche),
      horde: hordeEnMots(v.ruche, v.unites),
      temps: duree(v.arrivee - vue.maintenant),
    });
    // D1524 : page rechargée, la même vague ne se réannonce pas par-dessus l'écran : le bandeau rouge la dit déjà.
    const cle = `fondation.vague.dite.${jeu.nom}`;
    if (localStorage.getItem(cle) === vagueAnnoncee) {
      jeu.journal = [{ instant: maintenant(), genre: 'erreur' as const, texte }, ...jeu.journal].slice(0, 60);
      return;
    }
    localStorage.setItem(cle, vagueAnnoncee);
    annoncer({
      genre: 'erreur',
      texte,
      danger: true,
      lien: { chemin: cheminBatiment('perimetre'), libelle: textes.jeu.batiments.perimetre.nom },
    });
  }
}

export async function ouvrirBase(): Promise<void> {
  jeu.phase = 'charge';
  try {
    // D1903 : déjà demandée au démarrage pour un joueur connu ; à défaut (ou si elle a échoué), maintenant.
    const [m, reponse] = await Promise.all([chargerMoteur(), (baseEnAvance() ?? api.base()).catch(() => api.base())]);
    moteur = m;
    // Les chiffres et les textes de la planète du colon (D684) : sa carte, ses villes, son exotique.
    const catalogue = m.catalogueDe(reponse.planete);
    planeteJeu = reponse.planete;
    textesDePlanete(reponse.planete, catalogue);
    jeu.catalogue = catalogue;
    recevoir(reponse);
    jeu.phase = 'pret';
    seSouvenir(true);
    clearInterval(minuteur);
    minuteur = setInterval(battre, 1000);
  } catch (erreur) {
    console.error('Ouverture de la base impossible', erreur);
    jeu.phase = 'panne';
  }
}

export function fermerBase(): void {
  clearInterval(minuteur);
  minuteur = undefined;
}

/** D2034 : les primes que le Trésor, à court, n'a pas encore versées. */
export function primesDues(): number {
  return Object.values(jeu.vue?.etat.primes_dues ?? {}).reduce((a, b) => a + (b ?? 0), 0);
}

export function annoncer(avis: Avis): void {
  // D2034 : une prime gagnée mais pas encore versée le dit.
  if (avis.genre === 'succes' && enAttente > 0) avis = { ...avis, texte: `${avis.texte} ${remplir(textes.jeu.transactions.attend, { tx: nombre(enAttente) })}` };
  enAttente = 0;
  // D1432 : une action du joueur n'est pas une nouvelle : elle ne compte pas parmi les non lus en jeu libre.
  jeu.journal = [{ instant: maintenant(), genre: avis.genre, texte: avis.texte }, ...jeu.journal].slice(0, 60);
  if ((jeu.vue?.etat.tutoriel ?? TUTO.LIBRE) < TUTO.LIBRE) jeu.non_lus += 1;
  sonner(avis.genre === 'erreur' ? 'refus' : 'succes');
  afficher(avis);
}

/** Montre un avis quelques secondes, sans le garder au journal. */
export function afficher(avis: Avis): void {
  // D1367 : pendant la prise en main, une nouvelle du journal ne se pose pas sur le bouton à toucher : l'IA la commente,
  // et le Canal Radio la garde.
  if (avis.lien && (jeu.vue?.etat.tutoriel ?? TUTO.LIBRE) < TUTO.LIBRE) return;
  // D1432 : une réussite n'efface pas un danger que le joueur n'a pas encore vu.
  if (jeu.avis?.danger && avis.genre === 'succes') return;
  jeu.avis = avis;
  clearTimeout(avisMinuteur);
  if (!avis.danger) avisMinuteur = setTimeout(() => (jeu.avis = null), avis.genre === 'succes' ? 3000 : 6000);
}

// D1432 : la base est relue au retour sur le jeu (un autre appareil, un raid, une longue absence).
const RELIRE_APRES_S = 30;
let demandes = 0;
function relireAuRetour(): void {
  if (document.hidden || jeu.phase !== 'pret' || jeu.occupe || Date.now() / 1000 - repereAppareil < RELIRE_APRES_S) return;
  const numero = ++demandes;
  void api
    .base()
    .then((r) => {
      // Une action partie entre-temps a une réponse plus fraîche.
      if (numero === demandes && !jeu.occupe && r.maintenant >= repereJeu) recevoir(r);
    })
    .catch(() => {});
}
document.addEventListener('visibilitychange', relireAuRetour);
window.addEventListener('focus', relireAuRetour);
window.addEventListener('pageshow', relireAuRetour);

/** La même action répétée : un seul envoi, tout passe ou rien (D538). */
export function lot(actions: Action[]): Action {
  return actions.length === 1 ? actions[0] : { type: 'lot', actions };
}

/** D2040 : ce qu'il faut dire d'une demande qui n'est pas passée. Réponse perdue en route (coupure, serveur trop lent) : le
 *  geste est peut-être fait. La base est relue avant de rendre la main, pour ne pas le refaire sans le savoir. */
async function refuse(erreur: unknown): Promise<{ code: string; texte: string }> {
  const code = erreur instanceof ErreurApi ? erreur.code : '';
  const refus: Record<string, string> = textes.jeu.refus;
  const perdue = erreur instanceof ErreurApi && (erreur.statut === 0 || (erreur.statut >= 500 && code === 'inconnue'));
  if (!perdue) return { code, texte: refus[code] ?? texteErreur(erreur) };
  try {
    recevoir(await api.base());
    return { code, texte: textes.jeu.cadre.reponse_perdue };
  } catch {
    return { code, texte: texteErreur(erreur) };
  }
}

/** Demande une action au serveur. Renvoie vrai si elle a été acceptée. */
export async function agir(action: Action, succes?: string): Promise<boolean> {
  if (jeu.occupe) {
    // D1432 : un geste ignoré le dit (sauf les visites de la prise en main, qui se rejouent seules).
    if (action.type !== 'visiter') afficher({ genre: 'erreur', texte: textes.jeu.cadre.occupe });
    return false;
  }
  // Pendant la prise en main, on n'agit pas en avance : l'IA doit d'abord avoir fini de parler (D538).
  const debut = (jeu.vue?.etat.tutoriel ?? TUTO.LIBRE) < TUTO.LIBRE;
  // D1191 : quand l'IA attend un geste (prêt de départ, favori, abonnements…), elle a fini de parler : le geste passe,
  // et le serveur vérifie qu'il est permis à cette étape.
  const libre = action.type === 'visiter' || action.type === 'passer_tutoriel' || attente() !== null;
  if (debut && visio.file.length > 1 && !libre) {
    afficher({ genre: 'erreur', texte: textes.jeu.tutoriel.lire_avant });
    return false;
  }
  jeu.occupe = true;
  try {
    recevoir(await api.action(action));
    if (succes) annoncer({ genre: 'succes', texte: succes });
    else if (!jeu.avis?.danger) jeu.avis = null;
    return true;
  } catch (erreur) {
    const { texte } = await refuse(erreur);
    annoncer({ genre: 'erreur', texte });
    return false;
  } finally {
    jeu.occupe = false;
  }
}

/** D1124 : une action dont le résultat s'affiche ailleurs (le cadre du montage de la Façonneuse) : réussite, ou le
 *  texte du refus. */
export async function agirPour(action: Action): Promise<{ ok: boolean; texte: string; code: string }> {
  if (jeu.occupe) return { ok: false, texte: textes.jeu.faconneuse.occupe, code: 'occupe' };
  jeu.occupe = true;
  try {
    recevoir(await api.action(action));
    return { ok: true, texte: '', code: '' };
  } catch (erreur) {
    const { code, texte } = await refuse(erreur);
    return { ok: false, texte, code };
  } finally {
    jeu.occupe = false;
  }
}

/** Les points d'intérêt des autres colons de la planète, devenus publics (D631) : la carte les demande. */
/** Les points publics des autres colons (D631), les butins déjà pris (D636), les raids de la Capitale (D638). */
export const publics = $state<{ liste: InteretPublic[]; pris: string[]; raids: Raid[]; colonies: Voisin[]; abandonnees: Voisin[]; stations: StationVoisine[] }>({
  liste: [],
  pris: [],
  raids: [],
  colonies: [],
  abandonnees: [],
  stations: [],
});

/** D1747 : hors de la carte, une flotte arrêtée loin de la base demande une fois les colonies de la planète. */
let coloniesLues = false;
export async function lireColonies(): Promise<void> {
  if (coloniesLues || publics.colonies.length > 0) return;
  coloniesLues = true;
  try {
    publics.colonies = (await api.voisins()).voisins;
  } catch {
    coloniesLues = false;
  }
}

/** Une demande au serveur qui renvoie la base (Comptoir, D645) : message de réussite ou de refus. */
export async function demander(appel: () => Promise<ReponseBase>, succes: string): Promise<boolean> {
  if (jeu.occupe) return false;
  jeu.occupe = true;
  try {
    recevoir(await appel());
    annoncer({ genre: 'succes', texte: succes });
    return true;
  } catch (erreur) {
    const { texte } = await refuse(erreur);
    annoncer({ genre: 'erreur', texte });
    return false;
  } finally {
    jeu.occupe = false;
  }
}

/** Relit la base sans rien annoncer : ce que le monde y met (les hordes) manque à la réponse d'un geste. */
export async function relireBase(): Promise<void> {
  try {
    recevoir(await api.base());
  } catch {
    // Le prochain passage la relira.
  }
}

/** Offre un cadeau du Tiki Bar à un autre colon de la planète (D642). */
export async function offrirCadeau(demande: DemandeCadeau, succes: string): Promise<boolean> {
  if (jeu.occupe) return false;
  jeu.occupe = true;
  try {
    recevoir(await api.offrirCadeau(demande));
    annoncer({ genre: 'succes', texte: succes });
    return true;
  } catch (erreur) {
    const { texte } = await refuse(erreur);
    annoncer({ genre: 'erreur', texte });
    return false;
  } finally {
    jeu.occupe = false;
  }
}

/** D1101 : joue un ticket de PredaMillion. */
export async function jouerPredaMillion(numeros: number[], succes: string): Promise<boolean> {
  if (jeu.occupe) return false;
  jeu.occupe = true;
  try {
    recevoir(await api.jouerLoterie({ numeros }));
    annoncer({ genre: 'succes', texte: succes });
    return true;
  } catch (erreur) {
    const { texte } = await refuse(erreur);
    annoncer({ genre: 'erreur', texte });
    return false;
  } finally {
    jeu.occupe = false;
  }
}

/** Ramasse avec une flotte le butin d'un événement public (D636). Le premier arrivé le prend. */
export async function recupererButin(demande: DemandeButin, succes: string): Promise<boolean> {
  if (jeu.occupe) return false;
  jeu.occupe = true;
  try {
    const echappe = () => jeu.vue?.etat.journal.filter((m) => m.quoi.type === 'fugitif' && !m.quoi.gagne).at(-1)?.instant;
    const avant = echappe();
    recevoir(await api.recupererButin(demande));
    // D1875 : le fugitif a tenu : il file toujours.
    if (echappe() !== avant) {
      annoncer({ genre: 'erreur', texte: textes.jeu.ouvrage.fugitif_file });
      return false;
    }
    publics.pris = [...publics.pris, demande.id];
    annoncer({ genre: 'succes', texte: succes });
    return true;
  } catch (erreur) {
    const { code, texte } = await refuse(erreur);
    if (code === 'interet_perdu') publics.pris = [...publics.pris, demande.id];
    annoncer({ genre: 'erreur', texte });
    return false;
  } finally {
    jeu.occupe = false;
  }
}

/** Récupère avec une flotte le point d'intérêt public d'un autre colon (D631). Le premier arrivé le prend. */
/** L'heure du dernier combat perdu contre des bandits. */
const defaite = (): number | undefined => jeu.vue?.etat.journal.filter((m) => m.quoi.type === 'bandits' && !m.quoi.gagne).at(-1)?.instant;

/** D1877 : le médicament est à bord et la flotte partie : où, et en combien de temps. */
function courseLancee(numero: number): string | null {
  const vue = jeu.vue;
  const course = vue?.etat.flottes[numero]?.course;
  if (!vue || !course) return null;
  return remplir(textes.jeu.ouvrage.course_partie, { lieu: nomStructure(course.structure, jeu.planete), temps: rebours(course.avant - vue.maintenant) });
}

/** D1878 : ce qu'on dit d'un camp qui a tenu : il attend (quête), il s'en va dans une minute, ou il est parti. */
const campTenu = (p: PointInteret | undefined): string => {
  const t = textes.jeu.flotte;
  const reste = p ? p.expire - (jeu.vue?.maintenant ?? 0) : 0;
  if (reste <= 0) return t.camp_parti;
  return p?.entame == null ? t.camp_tient : remplir(t.camp_part, { temps: rebours(reste) });
};

/** D1870 : son point : une trouvaille, un sauvetage, ou un camp. Un camp qui a tenu est toujours là : on le dit. */
export async function recupererPoint(flotte: number, numero: number, nom?: string): Promise<boolean> {
  const avant = defaite();
  if (!(await agir({ type: 'recuperer_interet', flotte, numero }))) return false;
  const course = courseLancee(flotte);
  if (course) {
    annoncer({ genre: 'succes', texte: course });
    return true;
  }
  const reste = jeu.vue?.etat.points_interet.find((p) => p.numero === numero);
  if (defaite() !== avant) {
    annoncer({ genre: 'erreur', texte: campTenu(reste) });
    return false;
  }
  if (reste) {
    // D1873 : un filon se vide pendant que la flotte travaille.
    const travaille = jeu.vue?.etat.flottes[flotte]?.ouvrage != null;
    annoncer(travaille ? { genre: 'succes', texte: textes.jeu.ouvrage.lance } : { genre: 'erreur', texte: textes.jeu.flotte.camp_tient });
    return travaille;
  }
  if (nom) annoncer({ genre: 'succes', texte: remplir(textes.jeu.flotte.recupere_interet, { nom }) });
  return true;
}

export async function recupererPublic(demande: DemandeInteret, succes: string): Promise<boolean> {
  if (jeu.occupe) return false;
  jeu.occupe = true;
  try {
    const avant = defaite();
    recevoir(await api.recupererInteret(demande));
    if (defaite() !== avant) {
      // Ce qu'il devient est chez son colon : on le relit.
      publics.liste = await api.voisins().then((r) => r.interets).catch(() => publics.liste);
      annoncer({ genre: 'erreur', texte: campTenu(publics.liste.find((p) => p.base === demande.base && p.point.numero === demande.numero)?.point) });
      return false;
    }
    const travaille = jeu.vue?.etat.flottes[demande.flotte]?.ouvrage != null;
    publics.liste = publics.liste.filter((p) => p.base !== demande.base || p.point.numero !== demande.numero);
    annoncer({ genre: 'succes', texte: courseLancee(demande.flotte) ?? (travaille ? textes.jeu.ouvrage.lance : succes) });
    return true;
  } catch (erreur) {
    const { code, texte } = await refuse(erreur);
    if (code === 'interet_perdu') {
      publics.liste = publics.liste.filter((p) => p.base !== demande.base || p.point.numero !== demande.numero);
    }
    annoncer({ genre: 'erreur', texte });
    return false;
  } finally {
    jeu.occupe = false;
  }
}

/** D1180 : une flotte armée arrêtée sur une colonie abandonnée de la planète l'attaque. Rend vrai si c'est fait. */
export async function attaquerAbandonnee(demande: DemandeAbandonnee, succes: string): Promise<boolean> {
  if (jeu.occupe) return false;
  jeu.occupe = true;
  try {
    const reponse = await api.attaquerAbandonnee(demande);
    recevoir(reponse);
    // Détruite, elle a quitté la planète : la carte la redemandera.
    annoncer({ genre: 'succes', texte: succes });
    return true;
  } catch (erreur) {
    const { code, texte } = await refuse(erreur);
    if (code === 'pas_abandonnee') publics.abandonnees = publics.abandonnees.filter((v) => v.nom !== demande.base);
    annoncer({ genre: 'erreur', texte });
    return false;
  } finally {
    jeu.occupe = false;
  }
}

/** D1188 (Q-K280) : réinstalle la colonie détruite à l'emplacement libre choisi. Rend vrai si c'est fait. */
export async function reinstaller(emplacement: number): Promise<boolean> {
  if (jeu.occupe) return false;
  jeu.occupe = true;
  try {
    recevoir(await api.reinstaller({ emplacement }));
    return true;
  } catch (erreur) {
    const { texte } = await refuse(erreur);
    annoncer({ genre: 'erreur', texte });
    return false;
  } finally {
    jeu.occupe = false;
  }
}

/** D1198 : un geste d'un compte admin sur un bastion, puis la base relue (le bastion avec). */
export async function gererBastion(rang: number, geste: GesteBastion, message: string, planete?: string): Promise<boolean> {
  if (jeu.occupe) return false;
  jeu.occupe = true;
  try {
    await api.gererBastion(rang, geste, planete);
    recevoir(await api.base());
    annoncer({ genre: 'succes', texte: message });
    return true;
  } catch (erreur) {
    const { texte } = await refuse(erreur);
    annoncer({ genre: 'erreur', texte });
    return false;
  } finally {
    jeu.occupe = false;
  }
}

/** D1302 : un geste d'un compte admin sur une couvée, puis la base relue (la couvée avec). */
export async function gererCouvee(ruche: number, geste: GesteCouvee, message: string): Promise<boolean> {
  if (jeu.occupe) return false;
  jeu.occupe = true;
  try {
    await api.gererCouvee(ruche, geste);
    recevoir(await api.base());
    annoncer({ genre: 'succes', texte: message });
    return true;
  } catch (erreur) {
    const { texte } = await refuse(erreur);
    annoncer({ genre: 'erreur', texte });
    return false;
  } finally {
    jeu.occupe = false;
  }
}

/** D1301 : un geste d'un compte admin sur une structure à Chantier ; rend sa gestion et ses robots (null : refusé). */
export async function gererStructure(
  id: string,
  geste: GesteStructure,
  message: string,
  planete?: string,
): Promise<{ gestion: GestionStructure; robots: number } | null> {
  if (jeu.occupe) return null;
  jeu.occupe = true;
  try {
    const r = await api.gererStructure(id, geste, planete);
    annoncer({ genre: 'succes', texte: message });
    return r;
  } catch (erreur) {
    const { texte } = await refuse(erreur);
    annoncer({ genre: 'erreur', texte });
    return null;
  } finally {
    jeu.occupe = false;
  }
}

/** Le panneau admin (D830) : une commande, puis la base relue. Rend vrai si elle est passée. */
export async function commanderAdmin(demande: DemandeAdmin, message: string): Promise<boolean> {
  if (jeu.occupe) return false;
  jeu.occupe = true;
  try {
    recevoir(await api.commanderAdmin(demande));
    annoncer({ genre: 'succes', texte: message });
    return true;
  } catch (erreur) {
    annoncer({ genre: 'erreur', texte: (await refuse(erreur)).texte });
    return false;
  } finally {
    jeu.occupe = false;
  }
}

/** Outil d'essai (D556) : change la vitesse du temps de la base. */
export async function reglerVitesse(vitesse: number): Promise<void> {
  if (jeu.occupe) return;
  jeu.occupe = true;
  try {
    recevoir(await api.vitesse({ vitesse }));
    annoncer({ genre: 'succes', texte: remplir(textes.jeu.cadre.vitesse_faite, { n: vitesse }) });
  } catch (erreur) {
    annoncer({ genre: 'erreur', texte: (await refuse(erreur)).texte });
  } finally {
    jeu.occupe = false;
  }
}

/** Bilan d'une copie modifiée de l'état : « que se passerait-il si… » (rien n'est envoyé). */
export function apercu(modifier: (etat: EtatBase) => void): Bilan | null {
  if (moteur === null || jeu.vue === null) return null;
  const copie = $state.snapshot(jeu.vue.etat) as EtatBase;
  modifier(copie);
  return moteur.bilan(copie);
}

/** D2061 : la défense de la colonie, telle que la scène 3D la montre (rien pendant la prise en main). */
export function ecranDefense(): EcranDefense | null {
  return moteur === null || !jeu.vue ? null : moteur.ecranDefense($state.snapshot(jeu.vue.etat) as EtatBase);
}

/** Le meilleur trajet d'une flotte vers ce point, si elle partait maintenant (aucun : inaccessible). */
export function apercuTrajet(flotte: number, point: [number, number]): Trajet | null {
  return moteur === null ? null : moteur.trajet(etatJson, flotte, point[0], point[1], maintenant());
}

/** D2035 : pourquoi cette flotte n'a pas de trajet vers ce point. */
export function refusTrajet(flotte: number, point: [number, number]): Refus | null {
  return moteur === null ? null : moteur.refusTrajet(etatJson, flotte, point[0], point[1], maintenant());
}

/** Le prix total le plus bas et le plus haut d'une annonce au Comptoir. */
/** D2054 : les prix permis d'une unité à l'étal d'une station, dans cette monnaie. */
export function bornesEtal(objet: string, monnaie: string): [number, number] | null {
  const t = jeu.vue?.change.taux;
  return moteur === null || !t ? null : moteur.bornesEtal(jeu.planete, objet, (t[jeu.planete] ?? 1) / (t[monnaie] ?? 1));
}

export function bornesComptoir(objet: string, quantite: number): [number, number] | null {
  return moteur === null ? null : moteur.bornesComptoir(jeu.planete, objet, quantite);
}

/** D1462 : ce que brûle ce trajet, le retour à la base, et le plein le plus proche de l'arrivée. */
export function bilanCarburant(flotte: number, point: [number, number]): BilanCarburant | null {
  return moteur === null ? null : moteur.bilanCarburant(etatJson, flotte, point[0], point[1], maintenant());
}

/** D1859 : ce que donnerait cette tournée du train si elle partait maintenant, ou pourquoi elle ne part pas. */
export function essayerTournee(gestes: GesteTournee[]): EssaiTournee | null {
  return moteur === null ? null : moteur.essayerTournee(etatJson, gestes, maintenant());
}

/** D1859 : la ligne régulière : les premières demandes du carnet, l'une après l'autre. */
export function ligneReguliere(): GesteTournee[] {
  return moteur === null ? [] : moteur.ligneReguliere(etatJson);
}

/** D1859 : le Logistic ouvre sa Gare : le serveur met son carnet à jour. */
export async function ouvrirCarnet(): Promise<void> {
  try {
    recevoir(await api.carnetTournees());
  } catch {
    // Le carnet d'avant reste affiché.
  }
}

/** D1458 : les cases que les barrages rompus inondent. */
export function casesCrue(): Uint8Array {
  return moteur === null ? new Uint8Array() : moteur.crue(etatJson, maintenant());
}

/** D966 : les cases de la carte qu'une flotte au sol peut atteindre maintenant (aucune : elle vole). */
export function casesAtteignables(flotte: number): Uint8Array | null {
  if (moteur === null) return null;
  const cases = moteur.atteignables(etatJson, flotte, maintenant());
  return cases.length > 0 ? cases : null;
}

/** Les commandes en cours d'une Métropole (D289), à l'heure du jeu. */
export function commandesVille(ville: string): CommandeVille[] {
  return moteur === null ? [] : moteur.commandes(ville, maintenant());
}

/** D1112 : le résumé de combat d'une structure : sa sorte, son niveau, ses tourelles (aucune : celles de sa fiche), son
 *  état. Le même que celui des véhicules : toutes les fiches le montrent. */
export function resumeStructure(sorte: string, niveau: number, tourelles: string[] = [], etatPct = 100): ResumeCombat | null {
  return moteur === null ? null : moteur.resumeStructure(planeteJeu, sorte, niveau, tourelles, etatPct);
}

/** D1112 : le niveau d'une couvée comme structure (la somme des niveaux de ses bâtiments). */
export function niveauCouveeStructure(niveau: number): number {
  return moteur === null ? niveau : moteur.niveauCouvee(planeteJeu, niveau);
}

/** D1112 : les bâtiments d'État dont les niveaux font celui d'une structure (bastion, Superviseur, Métropole, Capitale). */
export function batimentsStructure(sorte: string): string[] {
  return moteur === null ? [] : moteur.batimentsStructure(planeteJeu, sorte);
}

let reserveDe: { vue: VueBase | null; reserve: Record<string, number> } = { vue: null, reserve: {} };
/** D1617 : combien de cet objet les commandes des ateliers et des compagnies attendent (calculé une fois par état). */
export function attendu(objet: string): number {
  const vue = jeu.vue;
  if (!vue || !moteur) return 0;
  if (reserveDe.vue !== vue) reserveDe = { vue, reserve: moteur.reserveAteliers(vue.etat) };
  return reserveDe.reserve[objet] ?? 0;
}

/** D1624 : combien de lignes du sous-sol gagneraient à changer de profondeur. */
export function lignesARepartir(vue: VueBase): number {
  return moteur?.lignesARepartir(vue.etat, vue.maintenant) ?? 0;
}

/** D1618 : ce que cet atelier attend et que plus rien ne prépare. */
export function attenduPar(vue: VueBase, batiment: string): Ingredient[] {
  return moteur?.attenduPar(vue.etat, batiment) ?? [];
}

/** D1613 : ce qu'il faut préparer, atelier par atelier, pour cette commande. */
export function chaineAtelier(vue: VueBase, batiment: string, recette: string, quantite: number): Chaine | null {
  return moteur?.chaineAtelier(vue.etat, batiment, recette, quantite) ?? null;
}

/** D1628 : un plan de montage du Constructeur, déroulé dans le temps. */
export function deroulerMontage(recette: string, plan: PlanMontage): Deroule | null {
  return moteur === null ? null : moteur.deroulerMontage(recette, plan);
}

/** D1628 : le plan à ouvrir pour cet objet : le sien, sinon le meilleur de sa famille, sinon des bras vides. */
export function proposerMontage(recette: string): PlanMontage | null {
  return moteur === null || !jeu.vue ? null : moteur.proposerMontage(jeu.vue.etat, recette);
}

/** D1628 : les plans de la base : recette → [temps en part du montage d'usine, étoiles]. */
export function plansMontage(vue: VueBase): Record<string, [number, number]> {
  const plans = vue.etat.plans_montage;
  if (moteur === null || !plans || !Object.keys(plans).length) return {};
  if (plansLus?.de !== plans) plansLus = { de: plans, lus: moteur.plansMontage(vue.etat) };
  return plansLus.lus;
}
let plansLus: { de: object; lus: Record<string, [number, number]> } | null = null;

/** D1632 : les programmes des bras de l'Assembleuse : recette → [temps en part du montage d'usine, étoiles]. */
export function programmesBras(vue: VueBase): Record<string, [number, number]> {
  const programmes = vue.etat.programmes;
  if (moteur === null || !programmes || !Object.keys(programmes).length) return {};
  if (programmesLus?.de !== programmes) programmesLus = { de: programmes, lus: moteur.programmes(vue.etat) };
  return programmesLus.lus;
}
let programmesLus: { de: object; lus: Record<string, [number, number]> } | null = null;

/** D1632 : cette recette de l'Assembleuse se programme-t-elle ? */
export function seProgramme(vue: VueBase, recette: string): boolean {
  if (moteur === null) return false;
  programmablesLus ??= new Set(moteur.programmables(vue.etat));
  return programmablesLus.has(recette);
}
let programmablesLus: Set<string> | null = null;

/** D1632 : l'écran des bras pour cette recette ; rien si elle ne se programme pas (le composite). */
export function atelierBras(vue: VueBase, recette: string): AtelierBras | null {
  return moteur?.atelierBras(vue.etat, recette) ?? null;
}

/** D1606 : les fusions d'un kit de véhicule avec les kits de la base. */
export function fusionsKit(kit: string): FusionKits[] {
  return moteur === null || !jeu.vue ? [] : moteur.fusionsKit(jeu.vue.etat, kit);
}

/** D1112 : le résumé de combat d'un véhicule. */
export function resumeVehicule(v: Vaisseau): ResumeCombat | null {
  return moteur === null ? null : moteur.resumeVehicule(planeteJeu, v);
}

/** Les prix du jour d'une Métropole de n'importe quelle planète, à l'heure du jeu (D585). */
export function marcheVille(ville: string): PrixMarche[] {
  return moteur === null ? [] : moteur.marche(ville, maintenant(), jeu.vue?.etat.stocks_exotiques ?? {});
}

// --- Petits accès au catalogue ---------------------------------------------------------------

export function fiche(objet: string): FicheObjet | undefined {
  return jeu.catalogue?.objets.objet.find((o) => o.id === objet);
}

/** D944 (Preda : « en temps normal, seule sa ligue verra le lien dans la barre qui mène à toute la page des
 * Superviseurs » ; « pour le bien du test, mon compte le voit ») : la ligue Logistic, et les comptes d'essai. */
export function voitSuperviseurs(vue: { etat: { ligue?: string | null } }): boolean {
  return vue.etat.ligue === 'logistic' || jeu.tempsReglable;
}

/** D1606 : le kit de véhicule que nomme cet objet : l'emplacement qu'il met à niveau, et son niveau. */
export function lireKit(objet: string): { id: string; equipement: string; niveau: number } | null {
  const lu = /^(kit_[a-z]+)_n(\d+)$/.exec(objet);
  const k = lu && jeu.catalogue?.production.fusionneur.kits.kit.find((x) => x.id === lu[1]);
  return lu && k ? { id: k.id, equipement: k.equipement, niveau: Number(lu[2]) } : null;
}

/** Le nom d'un emplacement de véhicule : la soute, ou un Bâtiment-Véhicule. */
export function nomEmplacement(equipement: string): string {
  return equipement === 'soute' ? textes.jeu.kits.soute : nomObjet(equipement);
}

/** Nom affiché d'un objet : « Pompe Gen II », « Charbon »… */
export function nomObjet(objet: string): string {
  // D1326 : une tourelle d'avant (« tourelle_normale_sol_1 ») porte le nom de la tourelle d'aujourd'hui.
  objet = objet.replace(/^(tourelle_[a-z]+)_(?:sol|air)_(\d+)$/, '$1_$2');
  const noms: Record<string, string> = textes.jeu.objets;
  if (noms[objet]) return noms[objet];
  // D1144 : une coulée de forme de la Fonderie (« coulee_disque_fer » : Coulée disque (fer)).
  const coulee = /^coulee_([a-z]+)_([a-z]+)$/.exec(objet);
  if (coulee) {
    const moule = jeu.catalogue?.faconneuse_lignes.moule.find((m) => m.id === coulee[1])?.nom ?? coulee[1];
    const metaux: Record<string, string> = textes.jeu.faconneuse.metaux;
    return textes.jeu.atelier.coulee
      .replace('{forme}', moule.toLowerCase())
      .replace('{metal}', metaux[coulee[2]] ?? coulee[2]);
  }
  // D1606 : un kit de véhicule (« kit_soute_n12 » : Kit Soute niv. 12).
  const kit = lireKit(objet);
  if (kit) return textes.jeu.kits.nom.replace('{nom}', nomEmplacement(kit.equipement)).replace('{n}', String(kit.niveau));
  // D943 : le plan de Gen II d'un équipement.
  if (objet.startsWith('plan_')) return textes.jeu.modules_ligne.plan.replace('{nom}', nomObjet(`${objet.slice(5)}_2`));
  const coupe = objet.lastIndexOf('_');
  const racine = objet.slice(0, coupe);
  const generation = Number(objet.slice(coupe + 1));
  const generations: string[] = textes.jeu.generations;
  if (noms[racine] && generations[generation]) return `${noms[racine]} ${generations[generation]}`;
  return objet;
}

/** D970, D1443 : la description d'un objet ; celle de sa famille quand toutes ses générations ont la même. */
export function descriptionObjet(objet: string): string | undefined {
  const toutes: Record<string, string> = textes.jeu.descriptions_objets;
  if (toutes[objet]) return toutes[objet];
  if (objet.startsWith('coulee_')) return toutes.coulee;
  const kit = lireKit(objet);
  if (kit) return textes.jeu.kits.description.replace('{nom}', nomEmplacement(kit.equipement)).replace('{n}', String(kit.niveau));
  if (objet.startsWith('plan_')) return toutes.plan;
  return toutes[objet.replace(/_(?:sol|air)_(\d+)$/, '_$1').replace(/_\d+$/, '')];
}

/** Quantité d'un objet dans l'Entrepôt (kg ou unités entières). */
export function enStock(objet: string): number {
  return unites(objet, jeu.vue?.etat.entrepot[objet] ?? 0);
}

/** Les générations d'un équipement (« pompe », « robx »…) présentes dans l'Entrepôt. */
export function generationsEnStock(racine: string, max = 5): number[] {
  const trouvees: number[] = [];
  for (let generation = 0; generation <= max; generation++) {
    if (enStock(`${racine}_${generation}`) >= 1) trouvees.push(generation);
  }
  return trouvees;
}

/** Quantité affichée d'un objet de l'Entrepôt : kg pour le vrac, unités entières sinon. */
export function unites(objet: string, quantite: number): number {
  return fiche(objet)?.vrac ? quantite : Math.floor(quantite + 1e-9);
}

/** « 12 kg · Lingot de fer » pour le vrac, « 3 × Plaque » pour les objets comptés à l'unité. */
export function libelleQuantite(objet: string, quantite: number): string {
  return fiche(objet)?.vrac ? `${poids(quantite)} · ${nomObjet(objet)}` : `${nombre(quantite)} × ${nomObjet(objet)}`;
}

/** Le contenu d'un cargo à plusieurs articles (D571, D574) : « ferrite 60 kg, cuprite 38 kg et 2 × Pompe Gen I ».
 * `liste` : séparés par « · », avec une majuscule (en-tête du visiophone). */
export function contenuCargo(articles: { objet: string; quantite: number }[], liste = false): string {
  const parts = articles.map((a) =>
    fiche(a.objet)?.vrac
      ? `${liste ? nomObjet(a.objet) : nomObjet(a.objet).toLowerCase()} ${poids(a.quantite)}`
      : `${nombre(unites(a.objet, a.quantite))} × ${nomObjet(a.objet)}`,
  );
  if (liste) {
    const texte = parts.join(' · ');
    return texte.charAt(0).toUpperCase() + texte.slice(1);
  }
  return parts.length <= 1 ? parts.join('') : `${parts.slice(0, -1).join(', ')} et ${parts.at(-1)}`;
}

/** Quantité seule : « 350 kg » ou « 3 ». */
export function quantiteCourte(objet: string, quantite: number): string {
  return fiche(objet)?.vrac ? poids(quantite) : nombre(unites(objet, quantite));
}

/** Une chose et sa quantité, dans une liste : « Ferraille 60 kg », « Lingot de fer ×3 », « Pompe Gen I ». */
export function objetCompte(objet: string, quantite: number): string {
  if (fiche(objet)?.vrac) return `${nomObjet(objet)} ${poids(quantite)}`;
  const n = unites(objet, quantite);
  return n === 1 ? nomObjet(objet) : `${nomObjet(objet)} ×${nombre(n)}`;
}
