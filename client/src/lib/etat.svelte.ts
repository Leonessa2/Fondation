// État partagé de l'interface : la page affichée et le joueur connecté.

import { untrack } from 'svelte';
import type { Infos } from '../types/Infos';
import type { Moi } from '../types/Moi';
import { api } from './api';
import { seSouvenir } from './depart';
import { relireSiNeuve } from './version';

// --- Navigation (adresses simples, sans recharger la page) ---------------------------------

export const route = $state({ chemin: window.location.pathname });

/** D1432 : ce qui défile dans une page du jeu (la fenêtre, elle, ne bouge pas). */
const DEFILENT = 'main, main .defile';
const positions = new Map<number, number>();
/** Vrai quand la page vient du bouton Retour : elle reprend sa place, rien d'autre ne doit la faire défiler. */
export const arrivee = { parRetour: false };
let page = Number((window.history.state as { page?: number } | null)?.page ?? 0);
let derniere = page;

function hauteur(): number {
  return Math.max(0, ...[...document.querySelectorAll(DEFILENT)].map((e) => e.scrollTop));
}
function defiler(y: number): void {
  for (const e of document.querySelectorAll(DEFILENT)) e.scrollTop = y;
}

/** L'onglet ouvert de chaque bâtiment, gardé le temps de la session. */
export const ouverts = $state<Record<string, string>>({});
/** D1866 : `/b/chantier?onglet=colis` ouvre le bâtiment sur cet onglet ; rend le chemin seul. */
function lireOnglet(vers: string): string {
  const [chemin, onglet] = vers.split('?onglet=');
  if (onglet) ouverts[chemin.split('/').at(-1)!] = onglet;
  return chemin;
}
if (window.location.search.startsWith('?onglet=')) {
  window.history.replaceState(window.history.state, '', lireOnglet(window.location.pathname + window.location.search));
}

/** Une page s'ouvre toujours en haut ; le retour rend la place quittée (D1432). */
export function aller(vers: string): void {
  const chemin = lireOnglet(vers);
  if (chemin !== window.location.pathname) {
    // D2040 : une version neuve est en ligne : la page demandée s'ouvre avec elle.
    if (relireSiNeuve(vers)) return;
    positions.set(page, hauteur());
    derniere += 1;
    page = derniere;
    // Partir d'un panneau ouvert : la nouvelle page prend son étape.
    if (surPanneau) window.history.replaceState({ page }, '', chemin);
    else window.history.pushState({ page }, '', chemin);
    surPanneau = false;
  }
  arrivee.parRetour = false;
  route.chemin = chemin;
  window.scrollTo(0, 0);
  defiler(0);
}

/** D1432 : au téléphone, le bouton Retour ferme d'abord ce qui est ouvert. Rend vrai s'il a fermé quelque chose. */
export const retour: { fermer: () => boolean } = { fermer: () => false };
/** D2041 : ce que Retour ferme aussi, du plus ancien au plus récent : la fiche d'un lieu, le menu du compte, le mécha. */
export const ouvertures = $state<{ liste: (() => void)[] }>({ liste: [] });
/** À appeler dans un `$effect`, tant que c'est ouvert ; rend de quoi l'oublier. */
export function fermable(fermer: () => void): () => void {
  untrack(() => (ouvertures.liste = [...ouvertures.liste, fermer]));
  return () => untrack(() => (ouvertures.liste = ouvertures.liste.filter((f) => f !== fermer)));
}
/** Le panneau ouvert a son étape dans l'historique, pour que Retour le ferme même sur la première page du jeu. */
let surPanneau = false;
let ignorer = false;
export function panneau(ouvert: boolean): void {
  if (ouvert && !surPanneau) {
    surPanneau = true;
    window.history.pushState({ page, panneau: true }, '');
  } else if (!ouvert && surPanneau) {
    // Fermé par son bouton : son étape s'en va avec lui.
    surPanneau = false;
    ignorer = true;
    window.history.back();
  }
}

window.addEventListener('popstate', (evenement) => {
  if (ignorer) {
    ignorer = false;
    return;
  }
  if (surPanneau) {
    surPanneau = false;
    if (retour.fermer()) return;
  }
  positions.set(page, hauteur());
  page = Number((evenement.state as { page?: number } | null)?.page ?? 0);
  const y = positions.get(page) ?? 0;
  arrivee.parRetour = true;
  route.chemin = window.location.pathname;
  // Le temps que la page revienne à l'écran (deux fois : ses images et ses cadres peuvent arriver après).
  requestAnimationFrame(() => requestAnimationFrame(() => defiler(y)));
  setTimeout(() => arrivee.parRetour && defiler(y), 250);
});

/**
 * Lit le jeton d'un lien reçu par mail (`?jeton=…`), puis l'efface de la barre d'adresse
 * pour qu'il ne reste ni dans l'historique ni dans une capture d'écran.
 */
export function prendreJeton(): string | null {
  const jeton = new URLSearchParams(window.location.search).get('jeton');
  if (jeton !== null) {
    window.history.replaceState(null, '', window.location.pathname);
  }
  return jeton && /^[0-9a-f]{64}$/.test(jeton) ? jeton : null;
}

// --- Session ---------------------------------------------------------------------------------

export const session = $state<{ prete: boolean; moi: Moi | null; infos: Infos | null }>({
  prete: false,
  moi: null,
  infos: null,
});

/** D1407 : vrai si le compte connecté gère les bastions et les structures de cette planète (un compte admin, ou qui en
 *  mène le Gouvernement). Les couvées restent aux comptes admin. */
export function gereEtat(planete: string): boolean {
  const moi = session.moi;
  return !!moi && (moi.admin || (moi.gouvernement ?? []).includes(planete));
}

/** Au démarrage : qui est connecté, et sur quel serveur est-on ? */
export async function ouvrirSession(): Promise<void> {
  try {
    const reponse = await api.session();
    session.infos = reponse.infos;
    session.moi = reponse.moi;
    if (reponse.moi === null) seSouvenir(false);
  } catch (erreur) {
    console.error('Lecture de la session impossible', erreur);
  }
  session.prete = true;
}

export async function fermerSession(): Promise<void> {
  seSouvenir(false);
  try {
    await api.deconnexion();
  } finally {
    session.moi = null;
    aller('/');
  }
}

/** D1714 : supprime le compte. Ce que le jeu gardait sur cet appareil (bloc-note, réglages…) part avec lui. */
export async function supprimerCompte(motDePasse: string): Promise<void> {
  await api.supprimerCompte({ mot_de_passe: motDePasse });
  try {
    for (const cle of Object.keys(localStorage)) if (cle.startsWith('fondation')) localStorage.removeItem(cle);
  } catch {
    // Stockage refusé par le navigateur : il n'y avait rien à effacer.
  }
  session.moi = null;
  aller('/');
}
