// D1434 (Preda, 21/12) : un nouveau message du tchat se signale même quand le jeu est dans un autre onglet : un point sur
// l'icône de l'onglet, leur nombre devant son titre, et le son « message ». Le Canal Radio ouvert à l'écran vaut lecture.
import { api } from './api';
import { jeu } from './base.svelte';
import { ui } from './interface.svelte';
import { sonner } from './son.svelte';
import type { TchatPlanete } from '../types/TchatPlanete';

export const tchat = $state({ non_lus: 0 });

/** Toutes les 45 s : le canal ouvert relit déjà le tchat lui-même toutes les 10 s. */
const PERIODE_MS = 45_000;
const cle = () => `fondation.tchat.lu.${jeu.nom}`;
const lire = () => {
  try {
    const v = localStorage.getItem(cle());
    return v === null ? null : Number(v);
  } catch {
    return null;
  }
};

/** Le dernier message déjà lu, et le dernier déjà signalé. */
let lu: number | null = null;
let signale = 0;

const visible = () => ui.radio && !document.hidden;

/** Ce que le serveur vient de donner : combien de messages d'autres colons n'ont pas été lus. */
export function suivreTchat(c: TchatPlanete): void {
  const tous = [...c.messages, ...c.messages_ligue];
  const dernier = Math.max(0, ...tous.map((m) => m.id));
  lu ??= lire();
  // Première visite : ce qui s'est dit avant n'est pas nouveau.
  if (lu === null || visible()) {
    marquer(Math.max(dernier, lu ?? 0));
    return;
  }
  const depuis = lu;
  // Un message de ligue de sa propre planète peut être dans les deux listes.
  const neufs = new Set(tous.filter((m) => !m.moi && m.id > depuis).map((m) => m.id));
  const jamaisDits = [...neufs].filter((id) => id > signale).length;
  tchat.non_lus = neufs.size;
  if (jamaisDits > 0) {
    jeu.non_lus += jamaisDits;
    sonner('message', true);
  }
  signale = Math.max(signale, dernier);
}
function marquer(id: number): void {
  lu = id;
  signale = Math.max(signale, id);
  tchat.non_lus = 0;
  try {
    localStorage.setItem(cle(), String(id));
  } catch {
    // Stockage refusé : la lecture vaut pour cette visite.
  }
}

/** Le guet du tchat, tant que le jeu est ouvert. */
export function guetterTchat(): () => void {
  let fini = false;
  const relire = () =>
    api
      .tchat()
      .then((c) => {
        if (!fini) suivreTchat(c);
      })
      .catch(() => {});
  const lus = () => {
    if (visible() && tchat.non_lus > 0) marquer(signale);
  };
  void relire();
  const tic = setInterval(relire, PERIODE_MS);
  document.addEventListener('visibilitychange', lus);
  return () => {
    fini = true;
    clearInterval(tic);
    document.removeEventListener('visibilitychange', lus);
    lu = null;
    signale = 0;
    tchat.non_lus = 0;
    afficherSignal(0);
  };
}
/** Le canal vient de s'ouvrir : ce qui était signalé est lu. */
export function tchatOuvert(): void {
  if (visible() && lu !== null) marquer(signale);
}

let icone = '';
/** L'icône et le titre de l'onglet. */
export function afficherSignal(n: number): void {
  document.title = document.title.replace(/^\(\d+\+?\) /, '');
  if (n > 0) document.title = `(${n > 99 ? '99+' : n}) ${document.title}`;
  const lien = document.querySelector<HTMLLinkElement>('link[rel="icon"]');
  if (!lien) return;
  icone ||= lien.href;
  lien.href = n > 0 ? '/favicon-message.svg' : icone;
}
