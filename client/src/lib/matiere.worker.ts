// D1750 (vue Surface vivante) : la carte des matières d'une planète, calculée hors du fil du jeu à partir des fonds des
// calques que la carte charge déjà (`/fond/`) : rien de plus à calculer ni à garder pour le serveur. Quatre valeurs par point :
//   rouge : liquide (eau, sable mouvant ou lave ; la glace n'en est pas) ; vert : forêt ; bleu : mucus ;
//   alpha : la distance au rivage, dans le liquide (255 = `RIVE_U` unités et plus).
// La planète boucle : la distance passe d'un bord à l'autre.

interface Demande {
  id: number;
  eau: string | null;
  foret: string | null;
  mucus: string | null;
  largeur: number;
  hauteur: number;
  /** Unités de carte par point, et la distance au rivage qui vaut 255. */
  uParPoint: number;
  riveU: number;
}

async function ouvrir(adresse: string | null, w: number, h: number): Promise<ImageBitmap | null> {
  if (adresse === null) return null;
  const reponse = await fetch(adresse);
  if (!reponse.ok) throw new Error(`${reponse.status} ${adresse}`);
  return createImageBitmap(await reponse.blob(), { resizeWidth: w, resizeHeight: h, resizeQuality: 'medium' });
}
function pixels(image: ImageBitmap | null, w: number, h: number): Uint8ClampedArray | null {
  if (image === null) return null;
  const ctx = new OffscreenCanvas(w, h).getContext('2d', { willReadFrequently: true });
  if (ctx === null) throw new Error('pas de contexte 2D');
  ctx.drawImage(image, 0, 0);
  image.close();
  return ctx.getImageData(0, 0, w, h).data;
}

/** Vrai liquide ou glace : la banquise et les rivières gelées sont claires et presque grises. */
function fonte(r: number, g: number, b: number): number {
  const haut = Math.max(r, g, b);
  const bas = Math.min(r, g, b);
  if (haut < 190) return 1;
  const gris = 1 - (haut - bas) / haut;
  const clair = Math.min(1, (haut - 190) / 30);
  return 1 - clair * Math.min(1, Math.max(0, (gris - 0.8) / 0.08));
}

/** La distance au bord du liquide, en points, par deux passes de voisinage (3-4), la planète bouclant. */
function distances(liquide: Uint8Array, w: number, h: number, max: number): Uint16Array {
  const d = new Uint16Array(w * h);
  const grand = max * 3 + 8;
  for (let i = 0; i < d.length; i++) d[i] = liquide[i] < 128 ? 0 : grand;
  // Deux tours : le second reporte ce qui passe par-dessus les bords de la planète.
  for (let tour = 0; tour < 2; tour++) {
    for (let y = 0; y < h; y++) {
      const ligne = y * w;
      const haut = ((y + h - 1) % h) * w;
      for (let x = 0; x < w; x++) {
        const i = ligne + x;
        let v = d[i];
        if (v === 0) continue;
        const g = x === 0 ? w - 1 : x - 1;
        const dr = x === w - 1 ? 0 : x + 1;
        v = Math.min(v, d[ligne + g] + 3, d[haut + x] + 3, d[haut + g] + 4, d[haut + dr] + 4);
        d[i] = v;
      }
    }
    for (let y = h - 1; y >= 0; y--) {
      const ligne = y * w;
      const bas = ((y + 1) % h) * w;
      for (let x = w - 1; x >= 0; x--) {
        const i = ligne + x;
        let v = d[i];
        if (v === 0) continue;
        const g = x === 0 ? w - 1 : x - 1;
        const dr = x === w - 1 ? 0 : x + 1;
        v = Math.min(v, d[ligne + dr] + 3, d[bas + x] + 3, d[bas + g] + 4, d[bas + dr] + 4);
        d[i] = v;
      }
    }
  }
  return d;
}

self.onmessage = async (e: MessageEvent<Demande>) => {
  const { id, largeur: w, hauteur: h, uParPoint, riveU } = e.data;
  try {
    const sortie = new Uint8Array(w * h * 4);
    const liquide = new Uint8Array(w * h);
    // Les trois calques se téléchargent et se décodent ensemble, déjà réduits.
    const images = [e.data.eau, e.data.foret, e.data.mucus].map((a) => ouvrir(a, w, h));
    const eau = pixels(await images[0], w, h);
    if (eau !== null) {
      for (let i = 0, j = 0; i < liquide.length; i++, j += 4) if (eau[j + 3] > 0) liquide[i] = eau[j + 3] * fonte(eau[j], eau[j + 1], eau[j + 2]);
    }
    const d = distances(liquide, w, h, Math.ceil(riveU / uParPoint));
    const k = (255 * uParPoint) / (3 * riveU);
    for (let i = 0, j = 0; i < liquide.length; i++, j += 4) {
      sortie[j] = liquide[i];
      sortie[j + 3] = Math.min(255, d[i] * k);
    }
    for (const calque of [1, 2]) {
      const p = pixels(await images[calque], w, h);
      if (p !== null) for (let j = calque, a = 3; a < p.length; j += 4, a += 4) sortie[j] = p[a];
    }
    (self as unknown as Worker).postMessage({ id, donnees: sortie }, [sortie.buffer]);
  } catch (erreur) {
    (self as unknown as Worker).postMessage({ id, erreur: String(erreur) });
  }
};
