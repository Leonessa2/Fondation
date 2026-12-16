// D1124 : le lien entre la page de montage (tirée de la maquette) et la page du jeu qui l'ouvre dans un cadre.
// La page du jeu pose `window.__faconneuse` avant d'ouvrir le cadre : la ligne, le niveau du bâtiment, les machines
// libres pour cette ligne, les moules du colon, la ligne sauvegardée, et deux fonctions : sauvegarder(montage) → promesse
// { ok, texte }, et fermer().
'use strict';
(function () {
  let jeu = null;
  try {
    if (window.parent !== window && window.parent.__faconneuse) jeu = window.parent.__faconneuse;
  } catch (e) {
    jeu = null;
  }
  window.JEU = jeu;
  if (jeu) document.documentElement.classList.add('jeu');
})();
