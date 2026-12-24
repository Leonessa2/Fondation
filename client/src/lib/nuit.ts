// D1754 (essai) : le jour et la nuit sur la vue Surface. L'heure est celle du jeu (D831 : un jour de jeu dure 1 h 52 réelles),
// comptée à la Capitale ; ailleurs elle change avec la longitude. La nuit fait donc le tour de la planète, d'est en ouest.
// Rien que du dessin : aucune règle n'en dépend, et le serveur n'en sait rien.

/** Le premier printemps (saisons.rs) et la durée réelle d'un jour de jeu (7 jours réels / 90). */
const PRINTEMPS_0 = 1_795_392_000;
export const JOUR_REEL_S = 6720;

/** Veyra montre toujours la même face à son étoile (D266) : son soleil est fixe, au-dessus du désert de sel. */
const FIXES: Record<string, number> = { veyra: 0.36 };

/** L'heure du jeu à la Capitale, de 0 à 24. */
export const heureJeu = (t: number): number => (((((t - PRINTEMPS_0) % JOUR_REEL_S) + JOUR_REEL_S) % JOUR_REEL_S) / JOUR_REEL_S) * 24;

/** La longitude (0 à 1) où il est midi, quand il est `heure` à la Capitale. */
export const midiA = (planete: string, heure: number, capitaleX: number): number => FIXES[planete] ?? capitaleX / 4800 + (12 - heure) / 24;

/** Ce qui s'allume la nuit : sa place, sa taille en unités, et sa sorte (0 ville, 1 colonie, 2 poste isolé). */
export interface Lumiere {
  point: readonly [number, number];
  rayon: number;
  sorte: 0 | 1 | 2;
}
export interface Eclairage {
  midi: () => number;
  lumieres: Lumiere[];
}
