// Le visiophone (maquette : minimap + visiophone, D93) : c'est là que parlent l'IA personnelle du
// joueur et les compagnies. Il vit dans le cadre du jeu, pas dans une page : il ne se recharge
// donc pas quand on change de page, et une réplique en cours reste à l'écran (D524).

import textes from '../textes/fr.json';
import { remplir } from './format';

/** Qui parle : l'IA du joueur, ou une compagnie de la Métropole. */
export type Voix = 'ia' | 'sellr';
export type Replique = { voix: Voix; texte: string };

/** Étapes de la prise en main : les mêmes nombres que dans le moteur (`etat.rs`, `TUTO_*`). */
export const TUTO_FINI = 100;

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
export function suivreTutoriel(etape: number, pseudo: string): void {
  if (visio.etape === etape) return;
  // À l'ouverture du jeu, une base déjà sortie de la prise en main ne rejoue rien.
  const premiereFois = visio.etape === null;
  visio.etape = etape;
  if (premiereFois && etape >= TUTO_FINI) return;
  const scene = scenes[String(etape)] ?? [];
  // La nouvelle scène remplace ce qui restait de la précédente : le joueur a déjà fait le geste.
  visio.file = scene.map((r) => ({ voix: r.voix, texte: remplir(r.texte, { pseudo }) }));
}

/** Passe à la réplique suivante. */
export function repliqueSuivante(): void {
  visio.file.shift();
}

/** Ce que le joueur doit faire maintenant (null : prise en main finie). */
export function objectif(etape: number): string | null {
  return objectifs[String(etape)] ?? null;
}

export function oublierVisio(): void {
  visio.file = [];
  visio.etape = null;
}
