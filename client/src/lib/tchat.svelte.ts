// D1434 (Preda, 21/12) : un nouveau message du tchat se signale même quand le jeu est dans un autre onglet : un point sur
// l'icône de l'onglet, leur nombre devant son titre, et le son « message ». La lecture et le compte : `radio.svelte.ts`.
import { sonner } from './son.svelte';

/** Le dernier message déjà signalé ; aucun avant la première lecture. */
let signale = 0;

/** Les messages non lus du moment : l'onglet les montre, et un message jamais signalé sonne. */
export function signalerTchat(ids: number[]): void {
  afficherSignal(ids.length);
  if (ids.some((id) => id > signale)) sonner('message', true);
  signale = Math.max(signale, ...ids);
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
