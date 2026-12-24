// D1913 : ce que les écrans relisent au serveur (la carte, les radars, les structures…) ne se relit que quand la page est à
// l'écran. Un onglet caché ne demande plus rien ; au retour du joueur, ce qui a été sauté se lit aussitôt.

/** Refait `quoi` toutes les `periodeMs`, page à l'écran. Rend de quoi arrêter. */
export function enRonde(quoi: () => unknown, periodeMs: number): () => void {
  let sautee = false;
  const minuteur = setInterval(() => {
    sautee = document.hidden;
    if (!sautee) void quoi();
  }, periodeMs);
  const retour = () => {
    if (!sautee || document.hidden) return;
    sautee = false;
    void quoi();
  };
  document.addEventListener('visibilitychange', retour);
  return () => {
    clearInterval(minuteur);
    document.removeEventListener('visibilitychange', retour);
  };
}
