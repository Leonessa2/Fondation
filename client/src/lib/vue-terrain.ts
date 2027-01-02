// D2094 (Preda, 02/01) : « un mode auto, full 3D ou full mobile ». Un seul réglage pour les deux terrains du jeu, la défense de
// la colonie et la descente de l'Excavation, et pour les combats revus. Les deux écrans lisent les mêmes clés
// (combat/defense/js/appareil.js, excavation/vues.js) ; leur bouton 3D / 2D ne change que le leur.
export type Vue = 'auto' | '3d' | '2d';
const CLES = ['fondation-defense-vue', 'fondation-descente-plat'];
const ESSAIS = ['fondation-defense-essai', 'fondation-descente-essai'];

/** Ce que le joueur a choisi ; « auto » si les deux terrains ne disent pas la même chose. */
export function vueTerrain(): Vue {
  try {
    const [a, b] = CLES.map((c) => localStorage.getItem(c));
    return a === b && (a === '2d' || a === '3d') ? a : 'auto';
  } catch {
    return 'auto';
  }
}
export function choisirVueTerrain(v: Vue): void {
  try {
    for (const c of CLES)
      if (v === 'auto') localStorage.removeItem(c);
      else localStorage.setItem(c, v);
    // Le choix repart de zéro : l'appareil est essayé de nouveau.
    for (const c of ESSAIS) localStorage.removeItem(c);
  } catch {
    // Navigation privée : chaque terrain garde son bouton.
  }
}
