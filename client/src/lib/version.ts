// D2040 : un onglet resté ouvert après une mise en ligne. Le serveur dit sa version à chaque réponse ; quand elle change, la page
// se relit au même endroit, au premier moment où ça ne gêne pas : au changement de page, ou au retour sur l'onglet.

/** La version pour laquelle cet onglet s'est déjà relu : deux serveurs qui se passent le relais ne le font pas tourner en rond. */
const CLE = 'fondation.version.relue';

let mienne: string | null = null;
let neuve: string | null = null;

export function versionLue(v: string | null): void {
  if (v === null) return;
  mienne ??= v;
  neuve = v === mienne ? null : v;
}

/** Relit la page si une version neuve est en ligne. `raison` : une autre cause (un fichier de l'ancienne version a disparu). */
export function relireSiNeuve(chemin?: string, raison?: string): boolean {
  const cible = neuve ?? raison ?? null;
  try {
    if (cible === null || sessionStorage.getItem(CLE) === cible) return false;
    sessionStorage.setItem(CLE, cible);
  } catch {
    // Navigateur sans stockage : rien ne retiendrait qu'on l'a déjà fait.
    return false;
  }
  if (chemin === undefined) window.location.reload();
  else window.location.assign(chemin);
  return true;
}

document.addEventListener('visibilitychange', () => {
  if (!document.hidden) relireSiNeuve();
});
// Un morceau du jeu demandé à l'ancienne adresse : il n'existe plus.
window.addEventListener('vite:preloadError', () => relireSiNeuve(undefined, `${mienne ?? ''}+fichier`));
