// D1753 : les zones posées sur la carte (hors de portée par la terre, D966 ; crue des barrages, D1458) sont connues case par
// case de 10 unités. Agrandies telles quelles, elles faisaient des marches d'escalier : leur contour est ici arrondi, une fois
// pour toutes, sans bouger de plus d'une demi-case. La planète boucle : les bords se répondent.

type Teinte = readonly [number, number, number, number];
/** Points de dessin par case. */
const FINESSE = 3;

/** Un flou 1-2-1 dans chaque sens : assez pour arrondir, trop peu pour effacer un passage d'une case. */
function arrondir(champ: Float32Array, cl: number, ch: number): Float32Array {
  const a = new Float32Array(champ.length);
  for (let y = 0; y < ch; y++) {
    const l = y * cl;
    for (let x = 0; x < cl; x++) a[l + x] = (champ[l + (x === 0 ? cl - 1 : x - 1)] + 2 * champ[l + x] + champ[l + (x === cl - 1 ? 0 : x + 1)]) / 4;
  }
  const b = new Float32Array(champ.length);
  for (let y = 0; y < ch; y++) {
    const [h, l, s] = [((y + ch - 1) % ch) * cl, y * cl, ((y + 1) % ch) * cl];
    for (let x = 0; x < cl; x++) b[l + x] = (a[h + x] + 2 * a[l + x] + a[s + x]) / 4;
  }
  return b;
}

/** Le dessin d'une zone : `teinte` donne la couleur de chaque sorte de case (nulle : rien). Nul si le navigateur ne peut pas. */
export function dessinerZone(cases: ArrayLike<number>, cl: number, teinte: (valeur: number) => Teinte | null): HTMLCanvasElement | null {
  const ch = Math.round(cases.length / cl);
  const toile = document.createElement('canvas');
  toile.width = cl * FINESSE;
  toile.height = ch * FINESSE;
  const ctx = toile.getContext('2d');
  if (ctx === null) return null;
  // Cinq champs : la présence, puis la couleur portée par les cases présentes.
  const champs = Array.from({ length: 5 }, () => new Float32Array(cl * ch));
  for (let i = 0; i < cl * ch; i++) {
    const c = teinte(cases[i]);
    if (c === null) continue;
    champs[0][i] = 1;
    for (let k = 0; k < 4; k++) champs[k + 1][i] = c[k];
  }
  const [p, r, v, b, a] = champs.map((c) => arrondir(c, cl, ch));
  const image = ctx.createImageData(toile.width, toile.height);
  const d = image.data;
  for (let y = 0, o = 0; y < toile.height; y++) {
    const cy = (y + 0.5) / FINESSE - 0.5;
    const fy = cy - Math.floor(cy);
    const [h, s] = [((Math.floor(cy) + ch) % ch) * cl, ((Math.floor(cy) + 1) % ch) * cl];
    for (let x = 0; x < toile.width; x++, o += 4) {
      const cx = (x + 0.5) / FINESSE - 0.5;
      const g = Math.floor(cx);
      const [i0, i1] = [(g + cl) % cl, (g + 1) % cl];
      if (p[h + i0] + p[h + i1] + p[s + i0] + p[s + i1] === 0) continue;
      const fx = cx - g;
      const [m0, m1, m2, m3] = [(1 - fx) * (1 - fy), fx * (1 - fy), (1 - fx) * fy, fx * fy];
      const lire = (c: Float32Array) => c[h + i0] * m0 + c[h + i1] * m1 + c[s + i0] * m2 + c[s + i1] * m3;
      const la = lire(p);
      const t = Math.min(1, Math.max(0, (la - 0.34) / 0.32));
      if (t === 0) continue;
      d[o] = lire(r) / la;
      d[o + 1] = lire(v) / la;
      d[o + 2] = lire(b) / la;
      d[o + 3] = (lire(a) / la) * t * t * (3 - 2 * t);
    }
  }
  ctx.putImageData(image, 0, 0);
  return toile;
}
