// D1628 (règle D1220) : la qualité du hall 3D du Constructeur, choisie toute seule et retenue pour cette machine. « image » :
// sans WebGL 2, en rendu logiciel, ou si la 3D reste trop lente, la photo de l'objet à la place du hall.
export type QualiteHall = 'haute' | 'moyenne' | 'basse' | 'image';
export const REGLAGES: Record<QualiteHall, { finesse: number; ombre: number; plan: boolean }> = {
  haute: { finesse: 1.5, ombre: 2048, plan: true },
  moyenne: { finesse: 1, ombre: 1024, plan: true },
  basse: { finesse: 0.7, ombre: 512, plan: false },
  image: { finesse: 0, ombre: 0, plan: false },
};
const ORDRE: QualiteHall[] = ['haute', 'moyenne', 'basse', 'image'];
const CLE = 'fondation.hall.qualite';

function estimer(): QualiteHall {
  const gl = document.createElement('canvas').getContext('webgl2');
  if (gl === null) return 'image';
  const info = gl.getExtension('WEBGL_debug_renderer_info');
  const rendu = info ? String(gl.getParameter(info.UNMASKED_RENDERER_WEBGL)) : '';
  gl.getExtension('WEBGL_lose_context')?.loseContext();
  if (/swiftshader|llvmpipe|software|basic render/i.test(rendu)) return 'image';
  const memoire = (navigator as Navigator & { deviceMemory?: number }).deviceMemory ?? 8;
  const coeurs = navigator.hardwareConcurrency ?? 8;
  return memoire <= 2 || coeurs <= 2 ? 'basse' : memoire <= 4 || coeurs <= 4 ? 'moyenne' : 'haute';
}

export function qualiteHall(): QualiteHall {
  try {
    const q = localStorage.getItem(CLE) as QualiteHall | null;
    if (q !== null && ORDRE.includes(q)) return q;
  } catch {
    // Navigation privée : on estime à chaque fois.
  }
  return estimer();
}

/** Trop lent : un cran plus bas, retenu pour la suite. */
export function descendre(q: QualiteHall): QualiteHall {
  const bas = ORDRE[Math.min(ORDRE.length - 1, ORDRE.indexOf(q) + 1)];
  try {
    localStorage.setItem(CLE, bas);
  } catch {
    // Vaut pour cette page.
  }
  return bas;
}
