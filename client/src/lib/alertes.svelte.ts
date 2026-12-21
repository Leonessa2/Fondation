// D1444 : les alertes sur cet appareil, jeu fermé : une attaque annoncée, une flotte arrivée. Coupées tant que le joueur ne
// les a pas demandées ici ; se déconnecter les coupe. L'affichage est dans `public/alertes.js`.
import { api } from './api';
import { aller } from './etat.svelte';

const CLE = 'fondation.alertes';

export type EtatAlertes = 'coupees' | 'actives' | 'refusees' | 'impossibles' | 'panne';
export const alertes = $state<{ etat: EtatAlertes; occupe: boolean }>({ etat: 'coupees', occupe: false });

const possible = () => 'serviceWorker' in navigator && 'PushManager' in window && 'Notification' in window;
/** Sur iPhone et iPad, les alertes n'existent que pour un jeu ajouté à l'écran d'accueil. */
export const IPHONE = /iPhone|iPad/.test(navigator.userAgent) || (navigator.platform === 'MacIntel' && navigator.maxTouchPoints > 1);

function garder(compte: string | null): void {
  try {
    if (compte === null) localStorage.removeItem(CLE);
    else localStorage.setItem(CLE, compte);
  } catch {
    // Navigation privée : à redemander à la prochaine visite.
  }
}
function garde(): string | null {
  try {
    return localStorage.getItem(CLE);
  } catch {
    return null;
  }
}

function octets(base64: string): Uint8Array<ArrayBuffer> {
  const texte = atob(base64.replace(/-/g, '+').replace(/_/g, '/'));
  return Uint8Array.from(texte, (c) => c.charCodeAt(0));
}
const memes = (a: ArrayBuffer | null, b: Uint8Array) => {
  const x = new Uint8Array(a ?? new ArrayBuffer(0));
  return x.length === b.length && x.every((v, i) => v === b[i]);
};

async function abonner(): Promise<void> {
  await navigator.serviceWorker.register('/alertes.js');
  const service = await navigator.serviceWorker.ready;
  const cle = octets((await api.cleAlertes()).cle);
  let abonnement = await service.pushManager.getSubscription();
  // La clé du serveur a changé (base de données remise à neuf) : l'ancien abonnement ne vaut plus rien.
  if (abonnement && !memes(abonnement.options.applicationServerKey, cle)) {
    await abonnement.unsubscribe();
    abonnement = null;
  }
  abonnement ??= await service.pushManager.subscribe({ userVisibleOnly: true, applicationServerKey: cle });
  await api.reglerAlertes({ adresse: abonnement.endpoint, actif: true });
}

/** Le joueur coche ou décoche. */
export async function reglerAlertes(actif: boolean, compte: string): Promise<void> {
  if (alertes.occupe) return;
  alertes.occupe = true;
  try {
    if (!actif) {
      garder(null);
      const service = await navigator.serviceWorker.getRegistration('/alertes.js');
      const abonnement = await service?.pushManager.getSubscription();
      if (abonnement) {
        // L'appareil se tait tout de suite, même si le serveur ne répond pas.
        await abonnement.unsubscribe();
        await api.reglerAlertes({ adresse: abonnement.endpoint, actif: false });
      }
      alertes.etat = 'coupees';
      return;
    }
    if (!possible()) {
      alertes.etat = 'impossibles';
      return;
    }
    if ((await Notification.requestPermission()) !== 'granted') {
      alertes.etat = 'refusees';
      return;
    }
    await abonner();
    garder(compte);
    alertes.etat = 'actives';
  } catch (erreur) {
    console.error('Réglage des alertes impossible', erreur);
    alertes.etat = actif ? 'panne' : 'coupees';
  } finally {
    alertes.occupe = false;
  }
}

/** À l'ouverture du jeu : la nouvelle session reprend les alertes que ce compte avait demandées ici. Rend de quoi arrêter. */
export function suivreAlertes(compte: string): () => void {
  alertes.etat = 'coupees';
  if (!possible()) return () => {};
  if (garde() === compte && Notification.permission === 'granted') {
    abonner().then(
      () => (alertes.etat = 'actives'),
      (erreur) => {
        console.error('Reprise des alertes impossible', erreur);
        alertes.etat = 'panne';
      },
    );
  }
  // Une alerte touchée pendant que le jeu est ouvert : la page y va, sans se recharger.
  const mener = (e: MessageEvent) => {
    const chemin: unknown = e.data?.alerte;
    if (typeof chemin === 'string' && chemin.startsWith('/') && !chemin.startsWith('//')) aller(chemin);
  };
  navigator.serviceWorker.addEventListener('message', mener);
  return () => navigator.serviceWorker.removeEventListener('message', mener);
}
