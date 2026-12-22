// Fabrique le décor du replay de combat pour Aliare et Celean (Preda, 07/12 : « décor de la planète »).
// La maquette du replay n'a de terrains que pour Teide et les six autres planètes, tirés de leur relief
// (maquettes/combat/outils/decoupe_lieux.py). Le relief d'Aliare et de Celean n'est pas sur le PC : on le
// reconstitue à partir de ce qui y est, la grille de passage (cartes-jeu/<planète>/grille_ete_0.png) et le
// fond de la carte (maquettes/cartes_concepts/v3/tuiles/<planète>_v3_ete_sans_maree.webp). Les hauteurs
// sont calées sur Teide, dont on a le vrai relief : plaines vers 0,05 (plus sombres = plus hautes),
// montagnes vers 0,40 à 0,47, haut-fond et marais juste sous l'eau, mer à -0,04.
// La fenêtre (192 × 132 points, comme les autres terrains) entoure l'emplacement de base le plus plat
// avec un peu de relief autour. Sortie : outils/decors-replay.json, lu par outils/replay-combat.mjs.
//
// Le tour de ces fenêtres (D1445) : le décor va jusqu'aux bords gauche, droit et bas de l'écran, bien au-delà de la
// fenêtre du combat. outils/decors-larges.json donne, pour chaque terrain du replay, la vraie carte autour de lui,
// en plus grossier (5 u par point) ; `--larges` ne refait que ce fichier.
//
// Usage (depuis code, conteneur fondation-dev démarré : ImageMagick y lit le WebP) :
//   node outils/decor-replay.mjs [--larges]
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { inflateSync } from 'node:zlib';

const racine = new URL('..', import.meta.url).pathname.replace(/^\/([A-Z]:)/, '$1');
const fondation = join(racine, '..');
const W = 480;
const HC = 300;
const GX = 192;
const GZ = 132;
const [X0, X1, Z0, Z1] = [-1.95, 1.95, -0.38, 2.32];
const UPW = 95;
const EAU = -0.04;
const PLANETES = [
  { id: 'aliare', nom: 'Aliare', titre: 'Plaine d’Aliare' },
  { id: 'celean', nom: 'Celean', titre: 'Plaine de Celean' },
];

/** La grille de passage (PNG gris 8 bits, une case de 10 u par pixel). */
function grille(fichier) {
  const png = readFileSync(fichier);
  const morceaux = [];
  let largeur = 0;
  for (let i = 8; i < png.length; ) {
    const taille = png.readUInt32BE(i);
    const nom = png.toString('latin1', i + 4, i + 8);
    const corps = png.subarray(i + 8, i + 8 + taille);
    if (nom === 'IHDR') largeur = corps.readUInt32BE(0);
    else if (nom === 'IDAT') morceaux.push(corps);
    i += 12 + taille;
  }
  const brut = inflateSync(Buffer.concat(morceaux));
  const cases = new Uint8Array(W * HC);
  for (let y = 0; y < HC; y++) {
    const filtre = brut[y * (largeur + 1)];
    for (let x = 0; x < W; x++) {
      const a = x > 0 ? cases[y * W + x - 1] : 0;
      const b = y > 0 ? cases[(y - 1) * W + x] : 0;
      const c = x > 0 && y > 0 ? cases[(y - 1) * W + x - 1] : 0;
      const p = a + b - c;
      const [pa, pb, pc] = [Math.abs(p - a), Math.abs(p - b), Math.abs(p - c)];
      const paeth = pa <= pb && pa <= pc ? a : pb <= pc ? b : c;
      cases[y * W + x] = (brut[y * (largeur + 1) + 1 + x] + [0, a, b, (a + b) >> 1, paeth][filtre]) & 255;
    }
  }
  return cases;
}

/** Le fond de la carte, 3 200 × 2 000 px en RVB, lu par ImageMagick dans le conteneur. */
function fond(fichier) {
  return execFileSync('docker', ['exec', '-i', 'fondation-dev', 'convert', 'webp:-', '-depth', '8', 'rgb:-'], {
    input: readFileSync(fichier),
    maxBuffer: 64 * 1024 * 1024,
  });
}

/** La carte entière en JPEG réduit (mini-carte 256 × 160, globe 800 × 500), comme les terrains de Teide. */
function vignette(fichier, taille, qualite) {
  const jpeg = execFileSync(
    'docker',
    ['exec', '-i', 'fondation-dev', 'convert', 'webp:-', '-resize', `${taille}!`, '-quality', String(qualite), 'jpeg:-'],
    { input: readFileSync(fichier), maxBuffer: 64 * 1024 * 1024 },
  );
  return 'data:image/jpeg;base64,' + jpeg.toString('base64');
}

const boucle = (v, n) => ((v % n) + n) % n;

/** La couleur moyenne d'une case de 10 u (6 à 7 px du fond). */
function couleurCase(img, cx, cy) {
  const t = [0, 0, 0];
  let n = 0;
  for (let py = Math.floor((cy * 10 * 2) / 3); py < Math.floor(((cy + 1) * 10 * 2) / 3); py++)
    for (let px = Math.floor((cx * 10 * 2) / 3); px < Math.floor(((cx + 1) * 10 * 2) / 3); px++) {
      const o = (py * 3200 + px) * 3;
      t[0] += img[o];
      t[1] += img[o + 1];
      t[2] += img[o + 2];
      n++;
    }
  return t.map((v) => v / n);
}

/** La hauteur et l'eau de chaque case, calées sur le vrai relief de Teide, puis adoucies. */
function relief(cases, img) {
  const brut = new Float32Array(W * HC);
  const eau = new Uint8Array(W * HC);
  for (let cy = 0; cy < HC; cy++)
    for (let cx = 0; cx < W; cx++) {
      const k = cy * W + cx;
      const code = cases[k];
      const [r, g, b] = couleurCase(img, cx, cy);
      const lum = (0.3 * r + 0.59 * g + 0.11 * b) / 255;
      const bleu = b > r + 20;
      let h;
      if ((code === 2 || code === 4 || code === 8) && bleu) {
        h = EAU - 0.06;
        eau[k] = 1;
      } else if (code === 2) {
        // Infranchissable sans eau : haute montagne (sombre), ou cuvette des « mers » d'Aliare (rosée).
        h = b > g * 0.85 ? EAU + 0.02 : 0.47 + 0.6 * (0.39 - lum);
      } else if (code === 1) h = 0.4 + 0.4 * (0.43 - lum);
      else if (code === 4) h = EAU + 0.005;
      else if (code === 8) h = EAU + 0.015;
      else h = 0.053 - 0.15 * (lum - 0.48);
      brut[k] = h;
    }
  // Adoucir (flou de rayon 1 case, deux passes) : des pentes, pas des marches de 10 u.
  let h = brut;
  for (let passe = 0; passe < 2; passe++) {
    const suivant = new Float32Array(W * HC);
    for (let cy = 0; cy < HC; cy++)
      for (let cx = 0; cx < W; cx++) {
        let s = 0;
        for (let dy = -1; dy <= 1; dy++)
          for (let dx = -1; dx <= 1; dx++) s += h[boucle(cy + dy, HC) * W + boucle(cx + dx, W)] * (dx || dy ? 1 : 2);
        suivant[cy * W + cx] = s / 10;
      }
    h = suivant;
  }
  // L'eau reste sous son niveau, la terre au-dessus.
  for (let k = 0; k < W * HC; k++) h[k] = eau[k] ? Math.min(h[k], EAU - 0.01) : Math.max(h[k], EAU + 0.002);
  return { h, eau };
}

/** La hauteur (bilinéaire) en un point de la planète, en u. */
function hauteurEn(h, ux, uy) {
  const fx = boucle(ux, 4800) / 10 - 0.5;
  const fy = boucle(uy, 3000) / 10 - 0.5;
  const x0 = Math.floor(fx);
  const y0 = Math.floor(fy);
  const u = fx - x0;
  const v = fy - y0;
  const at = (x, y) => h[boucle(y, HC) * W + boucle(x, W)];
  return (at(x0, y0) * (1 - u) + at(x0 + 1, y0) * u) * (1 - v) + (at(x0, y0 + 1) * (1 - u) + at(x0 + 1, y0 + 1) * u) * v;
}

/** Les points de la fenêtre autour de (cx, cy) : position sur la planète. */
function* fenetre(cx, cy) {
  for (let j = 0; j < GZ; j++)
    for (let i = 0; i < GX; i++) {
      const x = X0 + ((X1 - X0) * i) / (GX - 1);
      const z = Z0 + ((Z1 - Z0) * j) / (GZ - 1);
      yield { i, j, x, z, ux: boucle(cx + x * UPW, 4800), uy: boucle(cy - (z - 0.95) * UPW, 3000) };
    }
}

/** Une fenêtre se prête au combat : terre dans la bande du combat, base sur la terre, un peu de relief. */
function note(r, cx, cy) {
  let bande = 0;
  let terre = 0;
  let base = 0;
  let baseTerre = 0;
  let montagne = 0;
  let eau = 0;
  let rugueux = 0;
  let precedent = null;
  let n = 0;
  for (const p of fenetre(cx, cy)) {
    const h = hauteurEn(r.h, p.ux, p.uy);
    const mouille = r.eau[Math.floor(p.uy / 10) * W + Math.floor(p.ux / 10)] === 1;
    n++;
    if (h > 0.3) montagne++;
    if (mouille) eau++;
    if (Math.abs(p.x) < 1.35 && p.z > 0.1 && p.z < 1.85) {
      bande++;
      if (!mouille && h < 0.3) terre++;
      if (precedent !== null && p.i > 0) rugueux += Math.abs(h - precedent);
    }
    if (Math.abs(p.x - 0.85) < 0.5 && Math.abs(p.z - 1.05) < 0.75) {
      base++;
      if (!mouille && h < 0.3) baseTerre++;
    }
    precedent = h;
  }
  const lf = terre / bande;
  if (lf < 0.9 || baseTerre / base < 0.97) return null;
  return -(rugueux / bande) * 20 + Math.min(montagne / n, 0.15) * 3 + Math.min(eau / n, 0.15) * 3;
}

/** Le tour d'un terrain (D1445) : la carte autour de (cx, cy), même octets que les fenêtres (hauteur, RVB, eau). */
const LARGE = { x0: -6.3, x1: 6.3, z0: -1.4, z1: 3.1, gx: 240, gz: 86 };
function large(r, img, cx, cy) {
  const { x0, x1, z0, z1, gx, gz } = LARGE;
  const donnees = Buffer.alloc(gx * gz * 5);
  for (let j = 0; j < gz; j++)
    for (let i = 0; i < gx; i++) {
      const ux = boucle(cx + (x0 + ((x1 - x0) * i) / (gx - 1)) * UPW, 4800);
      const uy = boucle(cy - (z0 + ((z1 - z0) * j) / (gz - 1) - 0.95) * UPW, 3000);
      const k = (j * gx + i) * 5;
      const o = (Math.floor((uy * 2) / 3) * 3200 + Math.floor((ux * 2) / 3)) * 3;
      donnees[k] = Math.max(0, Math.min(255, Math.round((Math.max(hauteurEn(r.h, ux, uy), EAU) + 0.15) * 255)));
      donnees.set(img.subarray(o, o + 3), k + 1);
      donnees[k + 4] = r.eau[Math.floor(uy / 10) * W + Math.floor(ux / 10)] ? 255 : 0;
    }
  return { ...LARGE, data: donnees.toString('base64') };
}

/** Les terrains du replay : ceux de Teide viennent de la maquette (outils/replay-combat.mjs). */
function ecrireLarges() {
  const terrains = [
    { id: 'teide-ete', planete: 'teide', saison: 'ete', centre: [4428, 1392] },
    { id: 'teide-essaim', planete: 'teide', saison: 'hiver', centre: [3498, 797] },
    ...JSON.parse(readFileSync(join(racine, 'outils', 'decors-replay.json'), 'utf8')).map((l) => ({
      id: l.id,
      planete: l.id,
      saison: 'ete',
      centre: l.centre,
    })),
  ];
  const larges = {};
  for (const t of terrains) {
    const cases = grille(join(fondation, 'cartes-jeu', t.planete, `grille_${t.saison}_0.png`));
    const img = fond(join(fondation, 'maquettes', 'cartes_concepts', 'v3', 'tuiles', `${t.planete}_v3_${t.saison}_sans_maree.webp`));
    larges[t.id] = large(relief(cases, img), img, ...t.centre);
    console.log(`${t.id} : tour du terrain`);
  }
  writeFileSync(join(racine, 'outils', 'decors-larges.json'), JSON.stringify(larges));
}
if (process.argv.includes('--larges')) {
  ecrireLarges();
  process.exit(0);
}

const sortie = [];
for (const P of PLANETES) {
  const paquet = join(fondation, 'cartes-jeu', P.id);
  const cases = grille(join(paquet, 'grille_ete_0.png'));
  const tuile = join(fondation, 'maquettes', 'cartes_concepts', 'v3', 'tuiles', `${P.id}_v3_ete_sans_maree.webp`);
  const img = fond(tuile);
  const r = relief(cases, img);
  const lieux = JSON.parse(readFileSync(join(paquet, 'lieux.json'), 'utf8')).lieux;
  let meilleur = null;
  for (const l of lieux.filter((l) => l.type === 'base').filter((_, i) => i % 2 === 0)) {
    const n = note(r, l.x, l.y);
    if (n !== null && (meilleur === null || n > meilleur.n)) meilleur = { n, l };
  }
  if (!meilleur) throw new Error(`Aucun emplacement plat sur ${P.id}`);
  const { l } = meilleur;
  const donnees = Buffer.alloc(GX * GZ * 5);
  for (const p of fenetre(l.x, l.y)) {
    const k = p.j * GX + p.i;
    const h = hauteurEn(r.h, p.ux, p.uy);
    const mouille = r.eau[Math.floor(p.uy / 10) * W + Math.floor(p.ux / 10)] === 1;
    const o = (Math.floor((p.uy * 2) / 3) * 3200 + Math.floor((p.ux * 2) / 3)) * 3;
    donnees[k * 5] = Math.max(0, Math.min(255, Math.round(((Math.max(h, EAU) + 0.15) / 1.0) * 255)));
    donnees[k * 5 + 1] = img[o];
    donnees[k * 5 + 2] = img[o + 1];
    donnees[k * 5 + 3] = img[o + 2];
    donnees[k * 5 + 4] = mouille ? 255 : 0;
  }
  // Les repères proches (vrais emplacements de la carte), comme les autres terrains.
  const marks = [];
  for (const o of lieux) {
    const dx = boucle(o.x - l.x + 2400, 4800) - 2400;
    const dy = boucle(o.y - l.y + 1500, 3000) - 1500;
    const wx = dx / UPW;
    const wz = 0.95 - dy / UPW;
    if (X0 + 0.1 < wx && wx < X1 - 0.1 && Z0 + 0.15 < wz && wz < Z1 - 0.1 && ['ruche', 'superviseur', 'metropole', 'capitale', 'base'].includes(o.type))
      marks.push({ t: o.type, x: Math.round(wx * 1000) / 1000, z: Math.round(wz * 1000) / 1000, id: o.id });
  }
  sortie.push({
    id: P.id,
    planete: P.nom,
    saison: 'été',
    titre: P.titre,
    centre: [Math.round(l.x), Math.round(l.y)],
    colonie: l.id,
    eau: EAU,
    marks,
    gx: GX,
    gz: GZ,
    data: donnees.toString('base64'),
    mini: vignette(tuile, '256x160', 80),
    dome: false,
    tex: vignette(tuile, '800x500', 78),
  });
  console.log(`${P.nom} : emplacement ${l.id} (${Math.round(l.x)}, ${Math.round(l.y)}), ${marks.length} repères`);
}
writeFileSync(join(racine, 'outils', 'decors-replay.json'), JSON.stringify(sortie));
ecrireLarges();
