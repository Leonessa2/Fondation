// D1908 : la bataille en 3D derrière la page d'accueil est un décor. Elle ne part qu'une fois la page posée, et seulement si
// l'appareil a de la réserve : une petite configuration garde l'image fixe, comme un téléphone.

/** Mesuré : 4,4 ms sur l'ordinateur de Preda, 19 ms sur une machine quatre fois plus lente, que la bataille figeait sept secondes. */
const LENT_MS = 11;

/** Un petit calcul toujours pareil ; le meilleur de trois passages, pour ne pas compter ce qui tourne à côté. */
function calculer(): number {
  let mieux = Infinity;
  for (let essai = 0; essai < 3; essai++) {
    const debut = performance.now();
    let x = 0.5;
    for (let i = 0; i < 100_000; i++) x = Math.sin(x * 1.7 + i) * 0.5 + 0.5;
    const duree = performance.now() - debut;
    if (x >= 0) mieux = Math.min(mieux, duree);
  }
  return mieux;
}

const attendre = (ms: number) => new Promise<void>((r) => setTimeout(r, ms));
const souffler = () => new Promise<void>((r) => ('requestIdleCallback' in window ? requestIdleCallback(() => r(), { timeout: 3000 }) : setTimeout(r, 300)));

/** Quand la page est là et que l'appareil souffle : a-t-il de quoi faire tourner un décor en 3D ? */
export async function aDeLaReserve(): Promise<boolean> {
  if (document.readyState !== 'complete') await new Promise((r) => addEventListener('load', r, { once: true }));
  await attendre(700);
  await souffler();
  if ((navigator.hardwareConcurrency || 8) < 4) return false;
  return calculer() < LENT_MS;
}
