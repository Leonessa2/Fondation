import image from '../images/nuage_pollution.webp';

/**
 * Le nuage de pollution quand la carte est dessinée sans carte graphique (D1766). Il cache les flottes sur 170 unités : il
 * doit se voir à cette taille. Une image du nuage de `surface/dangers.ts`, qui dérive un peu ; dans la case des autres
 * dessins (le danger au point 131, 75, à 2 px par unité). L'image couvre COTE unités de côté.
 */
const COTE = 522;

export const NUAGE_SECOURS = `<img class="zz" aria-hidden="true" alt="" src="${image}" width="${2 * COTE}" height="${2 * COTE}" style="position:absolute;left:${131 - COTE}px;top:${75 - COTE}px;max-width:none;pointer-events:none;animation:zDrift 26s ease-in-out infinite"/>`;
