// D1907 : les fichiers d'une scène en 3D (public/excavation) se prennent pendant que le joueur lit la page qui y mène. Leur
// adresse suit leur contenu : pris une fois, ils ne se redemandent plus (outils/ranger-replay.mjs les inscrit dans la page).
const faites = new Set<string>();

export function sceneEnAvance(page: string): void {
  const economie = (navigator as Navigator & { connection?: { saveData?: boolean } }).connection?.saveData === true;
  if (economie || faites.has(page)) return;
  faites.add(page);
  const commencer = async () => {
    const scene = new DOMParser().parseFromString(await (await fetch(page)).text(), 'text/html');
    const base = scene.querySelector('base')?.getAttribute('href');
    // Sans dossier daté (en développement), rien ne se garde : rien à prendre.
    if (!base) return;
    // Quatre à la fois, derrière tout ce que le jeu demande.
    const reste = [...scene.querySelectorAll('link[rel=modulepreload], link[rel=preload], link[rel=prefetch]')].map((l) => base + l.getAttribute('href'));
    const suivre = async (): Promise<void> => {
      for (let u = reste.shift(); u; u = reste.shift()) await (await fetch(u, { priority: 'low' })).arrayBuffer();
    };
    await Promise.all([suivre(), suivre(), suivre(), suivre()]);
  };
  setTimeout(() => void commencer().catch(() => faites.delete(page)), 600);
}
