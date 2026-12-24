// D757 (Preda, 24/12 : « que ça se charge le plus rapidement possible sans perdre la qualité ») : les programmes graphiques des vues
// Espace et Galaxie se préparent d'avance, pendant que le joueur est sur une autre page. Le navigateur les garde : à l'ouverture,
// la première image vient cinq fois plus vite. Tout se fait hors de la page, un programme à la fois, et s'efface devant le joueur.

import type { Moteur, Preparation } from './cinematique';

const attendre = (ms: number) => new Promise<void>((suite) => setTimeout(suite, ms));

/** Un moment libre du navigateur (Safari n'a pas requestIdleCallback : une courte attente). */
const libre = () =>
  new Promise<void>((suite) => {
    if ('requestIdleCallback' in window) window.requestIdleCallback(() => suite(), { timeout: 2000 });
    else setTimeout(suite, 120);
  });

/** Une petite machine, une connexion à économiser : rien d'avance, la vue se prépare quand on l'ouvre. */
function possible(): boolean {
  const nav = navigator as Navigator & { deviceMemory?: number; connection?: { saveData?: boolean } };
  return !nav.connection?.saveData && (nav.deviceMemory ?? 8) > 2 && (nav.hardwareConcurrency ?? 8) > 2;
}

/** Une des deux vues, un replay ou une descente est à l'écran : toute la machine est pour elle. */
const vueOuverte = () => document.querySelector('#es-root, #gx-root, iframe') !== null;

/** Une seule fois par visite. */
let faites = false;

/** Lance la préparation, quelques secondes après l'ouverture du jeu ; la fonction rendue l'arrête. */
export function preparerVues(delai = 6000): () => void {
  if (faites) return () => {};
  let arret = false;
  let dernierGeste = 0;
  const geste = () => (dernierGeste = performance.now());
  const GESTES = ['pointermove', 'pointerdown', 'wheel', 'keydown', 'touchmove'] as const;
  for (const g of GESTES) window.addEventListener(g, geste, { passive: true });
  const finir = () => {
    arret = true;
    for (const g of GESTES) window.removeEventListener(g, geste);
  };

  /** Le joueur ne touche à rien et la page est visible : le seul calcul un peu long (un dixième de seconde) passe là. */
  const repos = async () => {
    while (!arret && (document.hidden || vueOuverte() || performance.now() - dernierGeste < 1500)) await attendre(400);
    await libre();
  };

  async function preparer(Vue: new (props: Record<string, unknown>) => Moteur, mob: boolean) {
    const toile = document.createElement('canvas');
    const lancer = (etape: Preparation['etape']) => {
      const p: Preparation = { toile, racine: { dataset: { w: '64', h: '36', mob: mob ? '1' : '0' } }, etape, file: [] };
      const m = new Vue({});
      m.chauffe = p;
      m.start();
      return p;
    };
    try {
      await repos();
      if (arret || lancer('calculs').refus) return;
      await repos();
      if (arret) return;
      const p = lancer('programmes');
      for (const demander of p.file) {
        while (!arret && vueOuverte()) await attendre(1000);
        if (arret) return;
        const programme = demander();
        while (!arret && !p.pret!(programme)) await attendre(60);
        await libre();
      }
    } finally {
      toile.getContext('webgl2')?.getExtension('WEBGL_lose_context')?.loseContext();
    }
  }

  void (async () => {
    if (!possible()) return;
    await attendre(delai);
    if (arret) return;
    const { MoteurEspace, MoteurGalaxie } = await import('./cinematique');
    const mob = window.innerWidth < 700;
    await preparer(MoteurEspace, mob);
    await preparer(MoteurGalaxie, mob);
    faites = !arret;
  })()
    // Une préparation manquée ne se voit pas : la vue se prépare alors à l'ouverture, comme avant.
    .catch(() => undefined)
    .finally(finir);

  return finir;
}
