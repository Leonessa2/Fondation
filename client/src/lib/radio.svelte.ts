// D1432 : ce que le Canal Radio a de nouveau. Une pastille ne compte que ce qu'on trouve en l'ouvrant : les tchats de la
// planète et de la ligue, les infos. Ce qui arrive à la base compte à part, vers l'Historique (`jeu.non_lus`).

import type { TchatPlanete } from '../types/TchatPlanete';
import { api } from './api';
import { jeu } from './base.svelte';

/** D1768 (Preda, 25/12) : une fréquence garde ses dix derniers messages ; les autres disparaissent au bout de 24 h. */
const TOUJOURS = 10;
const GARDE_S = 86_400;
export function recents<T extends { instant: number }>(messages: T[]): T[] {
  const limite = (jeu.vue?.maintenant ?? Date.now() / 1000) - GARDE_S;
  return [...messages].sort((a, b) => b.instant - a.instant).filter((m, i) => i < TOUJOURS || m.instant >= limite);
}

export const FREQUENCES = ['planete', 'ligue', 'prive', 'infos'] as const;
export type Frequence = (typeof FREQUENCES)[number];

const CLE_LUS = 'fondation.radio.lus';
const CLE_FREQUENCE = 'fondation.radio.frequence';
const CLE_TUS = 'fondation.radio.tus';

function lire<T>(cle: string, defaut: T): T {
  try {
    return (JSON.parse(localStorage.getItem(cle) ?? 'null') as T | null) ?? defaut;
  } catch {
    return defaut;
  }
}
function garder(cle: string, valeur: unknown): void {
  try {
    localStorage.setItem(cle, JSON.stringify(valeur));
  } catch {
    // Stockage refusé : le choix vaut pour la session.
  }
}

export const radio = $state<{
  tchat: TchatPlanete | null;
  /** L'heure du dernier message lu, par fréquence. */
  lus: Partial<Record<Frequence, number>>;
  /** Les colons que le joueur ne veut plus entendre. */
  tus: string[];
  derniere: Frequence;
  /** L'onglet du jeu est à l'écran : ce qui s'affiche est lu (D1434). */
  visible: boolean;
}>({
  tchat: null,
  lus: lire(CLE_LUS, {}),
  tus: lire(CLE_TUS, []),
  derniere: lire<Frequence>(CLE_FREQUENCE, 'planete'),
  visible: !document.hidden,
});
document.addEventListener('visibilitychange', () => (radio.visible = !document.hidden));

function instants(f: Frequence): number[] {
  const c = radio.tchat;
  if (!c) return [];
  if (f === 'infos') return recents([...c.nouvelles, ...c.vers]).map((n) => n.instant);
  // D2051 : un message privé reste sa semaine : on ne le perd pas dans le bruit.
  if (f === 'prive') return c.messages_prives.filter((m) => !m.moi && !radio.tus.includes(m.pseudo)).map((m) => m.instant);
  return recents((f === 'ligue' ? c.messages_ligue : c.messages).filter((m) => !radio.tus.includes(m.pseudo))).filter((m) => !m.moi).map((m) => m.instant);
}

/** Les messages pas encore lus d'une fréquence. */
export function nouveaux(f: Frequence): number {
  const lu = radio.lus[f];
  return lu === undefined ? 0 : instants(f).filter((i) => i > lu).length;
}

export function totalNouveaux(): number {
  return FREQUENCES.reduce((n, f) => n + nouveaux(f), 0);
}

/** D1434 : les messages d'autres colons pas encore lus (planète et ligue). Un message présent dans les deux est lu dès
 * qu'il l'est dans l'une. */
export function messagesNonLus(): number[] {
  const c = radio.tchat;
  if (!c) return [];
  const etat: Record<number, boolean> = {};
  for (const f of ['planete', 'ligue'] as const) {
    const lu = radio.lus[f] ?? Infinity;
    for (const m of recents((f === 'ligue' ? c.messages_ligue : c.messages).filter((x) => !radio.tus.includes(x.pseudo))))
      if (!m.moi) etat[m.id] = (etat[m.id] ?? true) && m.instant > lu;
  }
  for (const m of c.messages_prives) if (!m.moi && !radio.tus.includes(m.pseudo)) etat[m.id] = m.instant > (radio.lus.prive ?? Infinity);
  return Object.keys(etat).map(Number).filter((id) => etat[id]);
}

export function marquerFrequenceLue(f: Frequence): void {
  const dernier = Math.max(0, ...instants(f));
  if ((radio.lus[f] ?? -1) >= dernier) return;
  radio.lus[f] = dernier;
  garder(CLE_LUS, $state.snapshot(radio.lus));
}

/** À l'ouverture : la fréquence qui a du nouveau, sinon la dernière écoutée. */
export function frequenceAOuvrir(): Frequence {
  return FREQUENCES.find((f) => nouveaux(f) > 0) ?? radio.derniere;
}

export function choisirFrequence(f: Frequence): void {
  radio.derniere = f;
  garder(CLE_FREQUENCE, f);
}

export function faireTaire(pseudo: string, muet: boolean): void {
  radio.tus = muet ? [...radio.tus.filter((p) => p !== pseudo), pseudo] : radio.tus.filter((p) => p !== pseudo);
  garder(CLE_TUS, $state.snapshot(radio.tus));
}
/** D1436 : les colons tus, lus avec les réglages du compte. */
export function taire(pseudos: string[]): void {
  radio.tus = pseudos;
  garder(CLE_TUS, pseudos);
}

export function recevoirTchat(c: TchatPlanete): void {
  const premier = radio.tchat === null;
  radio.tchat = c;
  // La toute première fois sur cet appareil : ce qui est déjà là n'est pas « nouveau ».
  if (premier) for (const f of FREQUENCES) if (radio.lus[f] === undefined) radio.lus[f] = Math.max(0, ...instants(f));
}

/** Relit la radio : toutes les 10 s ouverte, toutes les 45 s fermée ou onglet caché (D1434). Rend de quoi arrêter. */
export function ecouter(ouverte: boolean): () => void {
  let fini = false;
  const relire = () => {
    api
      .tchat()
      .then((c) => {
        if (!fini) recevoirTchat(c);
      })
      .catch(() => {});
  };
  relire();
  const tic = setInterval(relire, ouverte ? 10_000 : 45_000);
  return () => {
    fini = true;
    clearInterval(tic);
  };
}
