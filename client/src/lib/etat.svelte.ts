// État partagé de l'interface : la page affichée et le joueur connecté.

import type { Infos } from '../types/Infos';
import type { Moi } from '../types/Moi';
import { api } from './api';

// --- Navigation (adresses simples, sans recharger la page) ---------------------------------

export const route = $state({ chemin: window.location.pathname });

export function aller(chemin: string): void {
  if (chemin !== window.location.pathname) {
    window.history.pushState(null, '', chemin);
  }
  route.chemin = chemin;
  window.scrollTo(0, 0);
}

window.addEventListener('popstate', () => {
  route.chemin = window.location.pathname;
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
  } catch (erreur) {
    console.error('Lecture de la session impossible', erreur);
  }
  session.prete = true;
}

export async function fermerSession(): Promise<void> {
  try {
    await api.deconnexion();
  } finally {
    session.moi = null;
    aller('/');
  }
}
