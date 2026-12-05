// La base du joueur côté interface.
//
// Le serveur garde l'état et décide de tout. L'interface reçoit cet état, puis le moteur de
// règles (WebAssembly) calcule chaque seconde ce qu'il faut afficher : pas de requête en boucle,
// et les chiffres à l'écran sont exactement ceux du serveur.

import textes from '../textes/fr.json';
import type { Action } from '../types/Action';
import type { Bilan } from '../types/Bilan';
import type { Commande } from '../types/Commande';
import type { Donnees } from '../types/Donnees';
import type { EtatBase } from '../types/EtatBase';
import type { FicheObjet } from '../types/FicheObjet';
import type { ReponseBase } from '../types/ReponseBase';
import type { Trajet } from '../types/Trajet';
import type { VueBase } from '../types/VueBase';
import { api, ErreurApi, texteErreur } from './api';
import { nombre, poids, remplir } from './format';
import { chargerMoteur, type Moteur } from './moteur';
import { attente, TUTO, visio } from './visio.svelte';

export type Avis = { genre: 'erreur' | 'succes'; texte: string };
/** Une ligne du journal de la session (Canal Radio, filtre Base). */
export type Message = { instant: number; genre: Avis['genre']; texte: string };

export const jeu = $state<{
  /** `charge` = en cours, `pret` = jouable, `panne` = impossible d'ouvrir la base. */
  phase: 'charge' | 'pret' | 'panne';
  nom: string;
  planete: string;
  vue: VueBase | null;
  catalogue: Donnees | null;
  /** Vrai pendant qu'une action attend la réponse du serveur. */
  occupe: boolean;
  avis: Avis | null;
  /** Ce qui s'est passé depuis l'ouverture de la page, du plus récent au plus ancien. */
  journal: Message[];
  /** Messages du journal pas encore lus (Canal Radio replié). */
  non_lus: number;
  /** La vitesse du temps de la base (D556) : 1 en temps normal. */
  vitesse: number;
  /** Vrai si ce compte peut la régler (serveur d'essai seulement). */
  tempsReglable: boolean;
}>({
  phase: 'charge',
  nom: '',
  planete: '',
  vue: null,
  catalogue: null,
  occupe: false,
  avis: null,
  journal: [],
  non_lus: 0,
  vitesse: 1,
  tempsReglable: false,
});

let moteur: Moteur | null = null;
let etatJson = '';
/**
 * Repère de l'horloge : l'heure du jeu donnée par le serveur, et l'heure de cet appareil au même
 * moment. Entre deux réponses, le temps du jeu avance à sa vitesse (D556).
 */
let repereJeu = 0;
let repereAppareil = 0;
let minuteur: ReturnType<typeof setInterval> | undefined;
let avisMinuteur: ReturnType<typeof setTimeout> | undefined;
/** Cargos en route au dernier battement : ceux qui disparaissent viennent de payer. */
let enRoute: Commande[] = [];

/** L'heure du jeu, à la fraction de seconde : pour ce qui bouge à l'écran. */
export function heure(): number {
  return repereJeu + jeu.vitesse * (Date.now() / 1000 - repereAppareil);
}
function maintenant(): number {
  return Math.floor(heure());
}

function recevoir(reponse: ReponseBase): void {
  repereJeu = reponse.maintenant;
  repereAppareil = Date.now() / 1000;
  jeu.vitesse = reponse.vitesse;
  jeu.tempsReglable = reponse.temps_reglable;
  etatJson = JSON.stringify(reponse.etat);
  jeu.nom = reponse.nom;
  jeu.planete = reponse.planete;
  battre();
}

/** Recalcule la vue à l'heure courante (appelé chaque seconde). */
function battre(): void {
  if (moteur === null || etatJson === '') return;
  const vue = moteur.vue(etatJson, maintenant());
  if (vue === null) return;
  jeu.vue = vue;
  const restent = new Set(vue.etat.commandes.map((c) => `${c.depart}:${c.objet}`));
  for (const c of enRoute) {
    if (restent.has(`${c.depart}:${c.objet}`)) continue;
    const compagnies: Record<string, { nom: string }> = textes.jeu.compagnies;
    if (c.compagnie === 'repair') {
      annoncer({ genre: 'succes', texte: remplir(textes.jeu.radio.repare, { points: nombre(c.quantite) }) });
      continue;
    }
    if (c.achat) {
      annoncer({
        genre: 'succes',
        texte: remplir(textes.jeu.radio.livre, {
          compagnie: compagnies[c.compagnie]?.nom ?? c.compagnie,
          quantite: quantiteCourte(c.objet, c.quantite),
          objet: nomObjet(c.objet).toLowerCase(),
        }),
      });
      continue;
    }
    annoncer({
      genre: 'succes',
      texte: remplir(textes.jeu.radio.paye, {
        compagnie: compagnies[c.compagnie]?.nom ?? c.compagnie,
        quantite: nombre(c.quantite),
        objet: nomObjet(c.objet).toLowerCase(),
        tx: nombre(c.net_tx),
      }),
    });
  }
  enRoute = vue.etat.commandes;
}

export async function ouvrirBase(): Promise<void> {
  jeu.phase = 'charge';
  try {
    const [m, reponse] = await Promise.all([chargerMoteur(), api.base()]);
    moteur = m;
    jeu.catalogue = m.catalogue;
    recevoir(reponse);
    jeu.phase = 'pret';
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

function annoncer(avis: Avis): void {
  jeu.journal = [{ instant: maintenant(), ...avis }, ...jeu.journal].slice(0, 60);
  jeu.non_lus += 1;
  afficher(avis);
}

/** Montre un avis quelques secondes, sans le garder au journal. */
function afficher(avis: Avis): void {
  jeu.avis = avis;
  clearTimeout(avisMinuteur);
  avisMinuteur = setTimeout(() => (jeu.avis = null), 6000);
}

/** La même action répétée : un seul envoi, tout passe ou rien (D538). */
export function lot(actions: Action[]): Action {
  return actions.length === 1 ? actions[0] : { type: 'lot', actions };
}

/** Demande une action au serveur. Renvoie vrai si elle a été acceptée. */
export async function agir(action: Action, succes?: string): Promise<boolean> {
  if (jeu.occupe) return false;
  // Pendant la prise en main, on n'agit pas en avance : l'IA doit d'abord avoir fini de parler (D538).
  const debut = (jeu.vue?.etat.tutoriel ?? TUTO.LIBRE) < TUTO.LIBRE;
  const libre =
    action.type === 'visiter' ||
    action.type === 'passer_tutoriel' ||
    (action.type === 'choisir_metropole' && attente() === 'favori');
  if (debut && visio.file.length > 1 && !libre) {
    afficher({ genre: 'erreur', texte: textes.jeu.tutoriel.lire_avant });
    return false;
  }
  jeu.occupe = true;
  try {
    recevoir(await api.action(action));
    if (succes) annoncer({ genre: 'succes', texte: succes });
    else jeu.avis = null;
    return true;
  } catch (erreur) {
    const refus: Record<string, string> = textes.jeu.refus;
    const code = erreur instanceof ErreurApi ? erreur.code : '';
    annoncer({ genre: 'erreur', texte: refus[code] ?? texteErreur(erreur) });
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
    annoncer({ genre: 'erreur', texte: texteErreur(erreur) });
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

/** Le meilleur trajet d'une flotte vers ce point, si elle partait maintenant (aucun : inaccessible). */
export function apercuTrajet(flotte: number, point: [number, number]): Trajet | null {
  return moteur === null ? null : moteur.trajet(etatJson, flotte, point[0], point[1], maintenant());
}

// --- Petits accès au catalogue ---------------------------------------------------------------

export function fiche(objet: string): FicheObjet | undefined {
  return jeu.catalogue?.objets.objet.find((o) => o.id === objet);
}

/** Nom affiché d'un objet : « Pompe Gen II », « Charbon »… */
export function nomObjet(objet: string): string {
  const noms: Record<string, string> = textes.jeu.objets;
  if (noms[objet]) return noms[objet];
  const coupe = objet.lastIndexOf('_');
  const racine = objet.slice(0, coupe);
  const generation = Number(objet.slice(coupe + 1));
  const generations: string[] = textes.jeu.generations;
  if (noms[racine] && generations[generation]) return `${noms[racine]} ${generations[generation]}`;
  return objet;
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

/** Quantité seule : « 350 kg » ou « 3 ». */
export function quantiteCourte(objet: string, quantite: number): string {
  return fiche(objet)?.vrac ? poids(quantite) : nombre(unites(objet, quantite));
}
