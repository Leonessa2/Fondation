// D1309 (fluidité de la carte Planète) : hors du fil du jeu, télécharge les calques d'un morceau de carte, les décode et
// les fusionne en une seule image, rendue au fil du jeu sans copie (ImageBitmap transférée). Le fil du jeu n'a plus
// qu'à la dessiner : ni décodage ni fusion pendant qu'on fait glisser la carte.

interface Demande {
  id: number;
  adresses: string[];
}

self.onmessage = async (e: MessageEvent<Demande>) => {
  const { id, adresses } = e.data;
  try {
    const images = await Promise.all(
      adresses.map(async (adresse) => {
        const reponse = await fetch(adresse);
        if (!reponse.ok) throw new Error(`${reponse.status} ${adresse}`);
        return createImageBitmap(await reponse.blob());
      }),
    );
    const [premiere] = images;
    const toile = new OffscreenCanvas(premiere.width, premiere.height);
    const ctx = toile.getContext('2d');
    if (ctx === null) throw new Error('pas de contexte 2D');
    for (const im of images) {
      ctx.drawImage(im, 0, 0, toile.width, toile.height);
      im.close();
    }
    const image = toile.transferToImageBitmap();
    (self as unknown as Worker).postMessage({ id, image }, [image]);
  } catch (erreur) {
    (self as unknown as Worker).postMessage({ id, erreur: String(erreur) });
  }
};
