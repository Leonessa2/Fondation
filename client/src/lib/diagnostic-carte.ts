// D1312 (compteur [F3] de la carte, D1310) : pourquoi la pire image des 5 dernières secondes a été lente. Le navigateur
// (Chrome, Edge) décrit chaque image de plus de 50 ms du fil du jeu (« long animation frame ») : scripts, rendu, style et
// mise en page. Si la pire image n'y figure pas, le fil du jeu n'y est pour rien : la carte graphique ou l'affichage de la
// page l'ont retardée.

interface ScriptLent {
  duration: number;
  sourceURL?: string;
  sourceFunctionName?: string;
  invoker?: string;
}
interface ImageLente {
  startTime: number;
  duration: number;
  renderStart: number;
  styleAndLayoutStart: number;
  scripts: ScriptLent[];
}

/** Ce qu'on sait de la pire image : sa durée et ses parts (ms), ou `horsFil` si le fil du jeu n'était pas en cause. */
export interface Cause {
  horsFil: boolean;
  script: number;
  rendu: number;
  style: number;
  /** Le script le plus long : son fichier et sa fonction. */
  ou: string;
}

let images: ImageLente[] = [];
let observateur: PerformanceObserver | null = null;
let abonnes = 0;

/** Commence à noter les images lentes ; rend de quoi arrêter. Sans prise en charge par le navigateur : rien. */
export function suivre(): () => void {
  abonnes += 1;
  if (observateur === null && PerformanceObserver.supportedEntryTypes?.includes('long-animation-frame')) {
    observateur = new PerformanceObserver((liste) => {
      images.push(...(liste.getEntries() as unknown as ImageLente[]));
      const limite = performance.now() - 6000;
      images = images.filter((i) => i.startTime + i.duration >= limite);
    });
    observateur.observe({ type: 'long-animation-frame', buffered: false });
  }
  return () => {
    abonnes -= 1;
    if (abonnes === 0) {
      observateur?.disconnect();
      observateur = null;
      images = [];
    }
  };
}

/** Vrai si le navigateur sait décrire les images lentes. */
export const pris = typeof PerformanceObserver !== 'undefined' && (PerformanceObserver.supportedEntryTypes?.includes('long-animation-frame') ?? false);

/** La cause d'une image lente qui s'est terminée vers `fin` (temps de performance.now()) et a duré `duree` ms. */
export function cause(fin: number, duree: number): Cause | null {
  if (!pris || duree < 50) return null;
  const proche = images
    .filter((i) => i.startTime <= fin && i.startTime + i.duration >= fin - duree)
    .sort((a, b) => b.duration - a.duration)[0];
  // Le fil du jeu n'a pas eu d'image lente à ce moment, ou bien plus courte que l'attente : il n'est pas en cause.
  if (proche === undefined || proche.duration < duree * 0.5) return { horsFil: true, script: 0, rendu: 0, style: 0, ou: '' };
  const script = proche.scripts.reduce((s, x) => s + x.duration, 0);
  const finImage = proche.startTime + proche.duration;
  const style = proche.styleAndLayoutStart > 0 ? finImage - proche.styleAndLayoutStart : 0;
  const rendu = proche.renderStart > 0 ? (proche.styleAndLayoutStart > 0 ? proche.styleAndLayoutStart : finImage) - proche.renderStart : 0;
  const long = [...proche.scripts].sort((a, b) => b.duration - a.duration)[0];
  const fichier = long?.sourceURL ? (long.sourceURL.split('/').pop() ?? '').split('?')[0] : '';
  const ou = long ? [fichier, long.sourceFunctionName || long.invoker || ''].filter(Boolean).join(' · ') : '';
  return { horsFil: false, script: Math.round(script), rendu: Math.round(rendu), style: Math.round(style), ou };
}
