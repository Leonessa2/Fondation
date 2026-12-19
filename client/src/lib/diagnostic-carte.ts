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
  /** D1314 : ce que les chronomètres ont vu dans cette image. */
  detail: [string, number, number][];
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
  if (proche === undefined || proche.duration < duree * 0.5) return { horsFil: true, script: 0, rendu: 0, style: 0, ou: '', detail: avecEnvois(partsEntre(fin - duree, fin), fin - duree, fin) };
  const script = proche.scripts.reduce((s, x) => s + x.duration, 0);
  const finImage = proche.startTime + proche.duration;
  const style = proche.styleAndLayoutStart > 0 ? finImage - proche.styleAndLayoutStart : 0;
  const rendu = proche.renderStart > 0 ? (proche.styleAndLayoutStart > 0 ? proche.styleAndLayoutStart : finImage) - proche.renderStart : 0;
  const long = [...proche.scripts].sort((a, b) => b.duration - a.duration)[0];
  const fichier = long?.sourceURL ? (long.sourceURL.split('/').pop() ?? '').split('?')[0] : '';
  const ou = long ? [fichier, long.sourceFunctionName || long.invoker || ''].filter(Boolean).join(' · ') : '';
  return { horsFil: false, script: Math.round(script), rendu: Math.round(rendu), style: Math.round(style), ou, detail: avecEnvois(partsEntre(proche.startTime, finImage), fin - duree, fin) };
}

// D1314 : les chronomètres du compteur [F3]. Seulement quand le compteur est ouvert : on note combien de temps prennent
// les parties suspectes de la carte (envoi des textures, dessin du terrain, liste des lieux, placement des repères), pour
// dire ce qui remplit la pire image. Le reste du script est surtout la mise à jour de la page (repères, fiches).
interface Part {
  fin: number;
  nom: string;
  d: number;
}
let parts: Part[] = [];
let chronosActifs = false;
export function activerChronos(oui: boolean): void {
  chronosActifs = oui;
  if (!oui) parts = [];
}
export function chrono<T>(nom: string, f: () => T): T {
  if (!chronosActifs) return f();
  const debut = performance.now();
  try {
    return f();
  } finally {
    const fin = performance.now();
    parts.push({ fin, nom, d: fin - debut });
    if (parts.length > 5000) parts = parts.slice(-3000);
  }
}
/** Les parties notées entre ces deux instants, des plus longues aux plus courtes : [nom, ms, fois]. */
export function partsEntre(debut: number, fin: number): [string, number, number][] {
  const somme = new Map<string, [number, number]>();
  for (const p of parts) {
    if (p.fin < debut || p.fin > fin) continue;
    const s = somme.get(p.nom) ?? [0, 0];
    somme.set(p.nom, [s[0] + p.d, s[1] + 1]);
  }
  return [...somme.entries()].map(([n, [d, k]]): [string, number, number] => [n, Math.round(d), k]).sort((a, b) => b[1] - a[1]);
}

/** D1317 : les textures envoyées juste avant la pire image (la carte graphique les traite après coup : leur coût retarde
 *  l'image suivante, sans compter dans le script). */
function avecEnvois(detail: [string, number, number][], debut: number, fin: number): [string, number, number][] {
  const avant = partsEntre(debut - 150, fin).find(([n]) => n === 'envoi de texture');
  if (avant === undefined || detail.some(([n]) => n === 'envoi de texture')) return detail;
  return [...detail, ['envoi de texture juste avant', avant[1], avant[2]]];
}
