// Le visiophone (maquette : minimap + visiophone, D93) : c'est là que parlent l'IA personnelle du
// joueur et les compagnies. Il vit dans le cadre du jeu, pas dans une page : il ne se recharge
// donc pas quand on change de page, et une réplique en cours reste à l'écran (D524).

import textes from '../textes/fr.json';
import type { IdBatiment } from '../types/IdBatiment';
import { remplir } from './format';

/** Qui parle : l'IA du joueur, ou une compagnie de la Métropole. */
export type Voix = 'ia' | 'sellr' | 'pilote' | 'repair';
/** Une réplique, avec son numéro (« E1M3 » = étape 1, message 3) pour la retrouver dans les textes. */
export type Replique = { code: string; voix: Voix; texte: string };

/** Étapes de la prise en main : les mêmes nombres que dans le moteur (`etat.rs`, `TUTO_*`, D529). */
export const TUTO = {
  TRANSFERER_IA: 0,
  OUVRIR_CENTRALE: 1,
  ALLUMER_CENTRALE: 2,
  ACTIVER_QUAI: 3,
  OUVRIR_ENTREPOT: 4,
  OUVRIR_METROPOLE: 5,
  VENDRE_MINERAI: 6,
  OUVRIR_RADIO: 7,
  ATTENDRE_CARGO: 8,
  COMMANDER_REPAIR: 9,
  RELANCER_FOREUSE: 10,
  VOIR_ROBOTS: 11,
  POSER_ROBOTS: 12,
  ATTENDRE_REPAIR: 13,
  AFFECTER_MAINTENANCE: 14,
  REVENDRE: 15,
  RETAPER: 16,
  REGLER_CHARGE: 17,
  ACTIVER_SPATIOPORT: 18,
  /** Fin du premier chapitre : le joueur joue librement, le reste de la base attend la suite. */
  LIBRE: 19,
  FINI: 100,
} as const;
export const TUTO_FINI = TUTO.FINI;

const t = textes.jeu.tutoriel;
const scenes: Record<string, Replique[]> = t.scenes as Record<string, Replique[]>;
const objectifs: Record<string, string> = t.objectifs;

export const visio = $state<{
  /** Répliques en attente ; la première est à l'écran. */
  file: Replique[];
  /** Dernière étape dont la scène a été jouée (null : rien encore). */
  etape: number | null;
}>({ file: [], etape: null });

/** Fait suivre la scène de l'étape atteinte (une seule fois par étape). */
export function suivreTutoriel(etape: number, valeurs: Record<string, string | number>): void {
  if (visio.etape === etape) return;
  // À l'ouverture du jeu, une base déjà sortie du premier chapitre ne rejoue rien.
  const premiereFois = visio.etape === null;
  visio.etape = etape;
  if (premiereFois && etape >= TUTO.LIBRE) return;
  const scene = scenes[String(etape)] ?? [];
  // Les répliques s'ajoutent à la suite : aucune n'est perdue si le joueur va plus vite que l'IA.
  visio.file.push(...scene.map((r) => ({ code: r.code, voix: r.voix, texte: remplir(r.texte, valeurs) })));
}

/** Passe à la réplique suivante. */
export function repliqueSuivante(): void {
  visio.file.shift();
}

/** Ce que le joueur doit faire maintenant (null : prise en main finie). */
export function objectif(etape: number): string | null {
  return objectifs[String(etape)] ?? null;
}

/** Le bâtiment que l'IA montre du doigt à cette étape : son bouton clignote. */
export function batimentVise(etape: number): IdBatiment | null {
  if (etape === TUTO.OUVRIR_CENTRALE || etape === TUTO.REGLER_CHARGE) return 'centrale';
  if (etape === TUTO.ACTIVER_QUAI) return 'quai';
  if (etape === TUTO.AFFECTER_MAINTENANCE) return 'commandement';
  if (etape === TUTO.ACTIVER_SPATIOPORT) return 'spatioport';
  if (etape === TUTO.OUVRIR_ENTREPOT || etape === TUTO.VOIR_ROBOTS) return 'entrepot';
  if (etape === TUTO.RELANCER_FOREUSE || etape === TUTO.POSER_ROBOTS) return 'foreuse';
  return null;
}

/** Vrai quand l'IA envoie le joueur à la Métropole. */
export function metropoleVisee(etape: number): boolean {
  return (
    etape === TUTO.OUVRIR_METROPOLE ||
    etape === TUTO.VENDRE_MINERAI ||
    etape === TUTO.COMMANDER_REPAIR ||
    etape === TUTO.REVENDRE
  );
}

export function oublierVisio(): void {
  visio.file = [];
  visio.etape = null;
}
