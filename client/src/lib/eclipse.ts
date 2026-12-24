// D1755 (Preda, 24/12) : pas de nuit ordinaire sur la vue Surface. La nuit ne tombe que lorsque la planète s'aligne avec une
// autre, qui cache l'astre : une éclipse, et le signal d'un saut hyperespace court (fenêtre de D1563). L'ombre entre quand la
// fenêtre s'ouvre, couvre la planète pendant tout l'alignement, et ressort quand elle se ferme.
// Rien que du dessin : aucune règle n'en dépend, et le serveur n'en sait rien.
import type { ReglesSaut } from '../types/ReglesSaut';
import { fenetreEntre } from './flottes';

export interface Eclipse {
  /** La planète qui passe devant l'astre : celle vers laquelle le saut est court. */
  avec: string;
  /** Où en est la fenêtre : −1 à l'ouverture, 0 au plus près, 1 à la fermeture. */
  avance: number;
  /** Secondes avant la fermeture. */
  ferme: number;
  /** Durée du saut le plus court, en secondes. */
  mini: number;
}

/** Les éclipses en cours sur cette planète, la plus sombre d'abord. */
export function eclipses(planete: string, instant: number, saut: ReglesSaut): Eclipse[] {
  return saut.orbite
    .flatMap((o): Eclipse[] => {
      const f = o.planete === planete ? null : fenetreEntre(planete, o.planete, instant, saut);
      return f?.ouverte ? [{ avec: o.planete, avance: f.avance, ferme: f.ferme, mini: f.mini }] : [];
    })
    .sort((a, b) => Math.abs(a.avance) - Math.abs(b.avance));
}

/** La part de la planète dans l'ombre (0 à 1). Preda, 24/12 : « elle doit durer le temps de l'alignement » : totale pendant toute la
 *  fenêtre ; l'ombre ne met qu'une dizaine de minutes à entrer et à ressortir. */
export function ombre(avance: number): number {
  const x = Math.min(1, Math.max(0, (1 - Math.abs(avance)) / 0.09));
  return x * x * (3 - 2 * x);
}

/** Ce qui s'allume dans l'ombre : sa place, sa taille en unités, et sa sorte (0 ville, 1 colonie, 2 poste isolé). */
export interface Lumiere {
  point: readonly [number, number];
  rayon: number;
  sorte: 0 | 1 | 2;
}
export interface Eclairage {
  /** Le milieu de l'ombre (longitude, 0 à 1) et la part de la planète qu'elle couvre (0 à 1). */
  ombre: () => readonly [number, number];
  lumieres: Lumiere[];
}
