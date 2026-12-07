// Écrit donnees/carte_<planète>.toml pour une planète ouverte aux colons (D684), à partir de son paquet
// cartes-jeu/<planète>/ (lieux, gisements, grilles) et de la carte de Teide (donnees/carte.toml) :
//   node outils/carte-planete.mjs aliare
// Lu tel quel : Capitale, Métropoles, Superviseurs, ruches, emplacements du lancement (D291, D292).
// Transposé de Teide (PROVISOIRE, Q-K70) : le point commun des bases, le centre du grand nid, les gisements
// à prospecter et les lieux des missions gardent leur place par rapport à la Métropole (ou la Capitale)
// la plus proche sur Teide, puis sont posés sur la case la plus proche reliée aux Métropoles dans les
// huit états de la carte (ou sur le Superviseur, la ruche la plus proche quand c'en était un).
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { inflateSync } from 'node:zlib';

const planete = process.argv[2];
if (!planete) throw new Error('usage : node outils/carte-planete.mjs <planète>');
const racine = new URL('..', import.meta.url).pathname.replace(/^\/([A-Z]:)/, '$1');
const paquet = join(racine, '..', 'cartes-jeu', planete);
const L = 4800;
const H = 3000;
const C = 10;
const W = 480;
const HC = 300;

/** La grille d'un état (PNG gris 8 bits, une case par pixel). */
function grille(fichier) {
  const png = readFileSync(join(paquet, fichier));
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

const praticable = (code) => code === 0 || code === 1 || code === 4 || code === 5;
const num = (x, y) => (((y % HC) + HC) % HC) * W + (((x % W) + W) % W);

/** Les cases reliées à `depart` sur cette grille (8 voisins, sans couper un coin, la carte fait le tour). */
function relies(cases, depart) {
  const vu = new Uint8Array(W * HC);
  const file = [depart];
  vu[num(depart[0], depart[1])] = 1;
  while (file.length) {
    const [x, y] = file.pop();
    for (let dx = -1; dx <= 1; dx++)
      for (let dy = -1; dy <= 1; dy++) {
        if (!dx && !dy) continue;
        const n = num(x + dx, y + dy);
        if (vu[n] || !praticable(cases[n])) continue;
        if (dx && dy && (!praticable(cases[num(x + dx, y)]) || !praticable(cases[num(x, y + dy)]))) continue;
        vu[n] = 1;
        file.push([x + dx, y + dy]);
      }
  }
  return vu;
}

const ecart = (a, b, t) => {
  let e = (a - b) % t;
  if (e > t / 2) e -= t;
  if (e < -t / 2) e += t;
  return e;
};
const distance = (a, b) => Math.hypot(ecart(a[0], b[0], L), ecart(a[1], b[1], H));
const ramener = (p) => [((p[0] % L) + L) % L, ((p[1] % H) + H) % H];
const fixe = (p) => `[${p[0].toFixed(1)}, ${p[1].toFixed(1)}]`;

// La carte de Teide (référence) : lue dans donnees/carte.toml et missions.toml, sans dépendance.
const carteTeide = readFileSync(join(racine, 'donnees', 'carte.toml'), 'utf8');
const lirePoint = (texte, cle) => {
  const m = texte.match(new RegExp(`^${cle} = \\[([^\\]]+)\\]`, 'm'));
  return m[1].split(',').map(Number);
};
const villesTeide = ['port_selene', 'hautbourg', 'val_nadir'].map((v) => lirePoint(carteTeide, v));
const capitaleTeide = lirePoint(carteTeide, 'capitale');
const lieuxTeide = JSON.parse(readFileSync(join(racine, '..', 'cartes-jeu', 'teide', 'lieux.json'), 'utf8')).lieux;
const superviseursTeide = lieuxTeide.filter((l) => l.type === 'superviseur').map((l) => [l.x, l.y]);
const ruchesTeide = lieuxTeide.filter((l) => l.type === 'ruche').map((l) => [l.x, l.y]);
const gisementsTeide = [...carteTeide.matchAll(/\[\[gisement\]\]\nroche = "([^"]+)"\npoint = \[([^\]]+)\]/g)].map((m) => ({
  roche: m[1],
  point: m[2].split(',').map(Number),
}));
const missionsToml = readFileSync(join(racine, 'donnees', 'missions.toml'), 'utf8');
const missionsTeide = [...missionsToml.matchAll(/id = "([^"]+)"[\s\S]*?retrait = \[([^\]]+)\]\nlivraison = \[([^\]]+)\]/g)].map((m) => ({
  id: m[1],
  retrait: m[2].split(',').map(Number),
  livraison: m[3].split(',').map(Number),
}));

// La planète visée.
const lieux = JSON.parse(readFileSync(join(paquet, 'lieux.json'), 'utf8')).lieux;
const gisements = JSON.parse(readFileSync(join(paquet, 'gisements.json'), 'utf8')).gisements;
const metropole = readFileSync(join(racine, 'donnees', 'metropole.toml'), 'utf8');
const bloc = metropole.match(new RegExp(`id = "${planete}"\\nexotique = "[^"]+"\\nvilles = \\[([^\\]]+)\\]`));
if (!bloc) throw new Error(`${planete} absente de donnees/metropole.toml`);
const nomsVilles = bloc[1].split(',').map((s) => s.trim().replace(/"/g, ''));
const villes = [1, 2, 3].map((n) => {
  const l = lieux.find((x) => x.type === 'metropole' && x.numero === n);
  return [l.x, l.y];
});
const capitale = (() => {
  const l = lieux.find((x) => x.type === 'capitale');
  return [l.x, l.y];
})();
const superviseurs = lieux.filter((l) => l.type === 'superviseur').map((l) => [l.x, l.y]);
const ruches = lieux.filter((l) => l.type === 'ruche').map((l) => [l.x, l.y]);

// Les cases reliées à la Métropole 1 dans les huit états, loin des ruches.
const etats = ['printemps', 'ete', 'automne', 'hiver'].flatMap((s) => [`grille_${s}_0.png`, `grille_${s}_1.png`]);
const case1 = [Math.floor(villes[0][0] / C), Math.floor(villes[0][1] / C)];
const partout = new Uint8Array(W * HC).fill(1);
for (const e of etats) {
  const r = relies(grille(e), case1);
  for (let i = 0; i < partout.length; i++) partout[i] &= r[i];
}
const libre = (i) => {
  const p = [(i % W) * C + C / 2, Math.floor(i / W) * C + C / 2];
  return partout[i] && ruches.every((r) => distance(r, p) > 150);
};
/** La case reliée la plus proche d'un point. */
function poser(p) {
  let meilleur = null;
  let d = Infinity;
  for (let i = 0; i < partout.length; i++) {
    if (!libre(i)) continue;
    const q = [(i % W) * C + C / 2, Math.floor(i / W) * C + C / 2];
    const e = distance(p, q);
    if (e < d) [meilleur, d] = [q, e];
  }
  return meilleur;
}
/** Le point de Teide transposé : même écart à la Métropole ou à la Capitale la plus proche. */
function transposer(p) {
  const ancres = [...villesTeide, capitaleTeide];
  const ici = [...villes, capitale];
  let k = 0;
  ancres.forEach((a, i) => {
    if (distance(a, p) < distance(ancres[k], p)) k = i;
  });
  return ramener([ici[k][0] + ecart(p[0], ancres[k][0], L), ici[k][1] + ecart(p[1], ancres[k][1], H)]);
}
const proche = (liste, p) => liste.reduce((m, q) => (distance(q, p) < distance(m, p) ? q : m));
const memePoint = (a, b) => distance(a, b) < 1;
/** Un lieu de mission : une ville, la Capitale, un Superviseur ou une ruche restent ce qu'ils sont. */
function lieuMission(p) {
  const v = villesTeide.findIndex((q) => memePoint(p, q));
  if (v >= 0) return villes[v];
  if (memePoint(p, capitaleTeide)) return capitale;
  const cible = transposer(p);
  if (superviseursTeide.some((q) => memePoint(p, q))) return proche(superviseurs, cible);
  if (ruchesTeide.some((q) => memePoint(p, q))) return proche(ruches, cible);
  return poser(cible);
}

// Les emplacements du lancement (comme outils/emplacements.mjs).
const parId = new Map(lieux.map((l) => [l.id, l]));
const lancement = gisements.filter((g) => g.lancement).sort((a, b) => a.ordre - b.ordre);
if (lancement.length === 0) throw new Error('aucun emplacement de lancement');
const emplacements = lancement.map((g) => {
  const l = parId.get(g.lieu);
  if (!l || l.type !== 'base') throw new Error(`lieu ${g.lieu} : pas une base`);
  return { lieu: l.id, ordre: g.ordre, point: [l.x, l.y], metropole: l.metropole, roche: g.rare };
});
// Le point commun : l'emplacement le plus proche de la Métropole 1 (comme le 15 de Teide).
const base = proche(
  emplacements.filter((e) => e.metropole === 1).map((e) => e.point),
  villes[0],
);
// Le centre du grand nid : la ruche qui a le plus de ruches autour d'elle (600 u).
const nid = ruches.reduce((m, r) => {
  const n = (q) => ruches.filter((s) => distance(s, q) < 600).length;
  return n(r) > n(m) ? r : m;
});

const sortie = [
  `# La carte d'${planete === 'aliare' ? 'Aliare' : planete[0].toUpperCase() + planete.slice(1)} (D684) : écrite par outils/carte-planete.mjs ${planete}, ne pas retoucher à la main.`,
  `# Lu dans cartes-jeu/${planete}/ : Capitale, Métropoles, Superviseurs, ruches, emplacements. Transposé de Teide`,
  '# (PROVISOIRE, Q-K70) : base (point commun), nid, gisements à prospecter, lieux des missions.',
  `largeur = ${L.toFixed(1)}`,
  `hauteur = ${H.toFixed(1)}`,
  `capitale = ${fixe(capitale)}`,
  `base = ${fixe(base)}`,
  `superviseurs = [\n${superviseurs.map((p) => `  ${fixe(p)},`).join('\n')}\n]`,
  `nid = ${fixe(nid)}`,
  `ruches = [\n${ruches.map((p) => `  ${fixe(p)},`).join('\n')}\n]`,
  '',
  '[villes]',
  ...nomsVilles.map((v, i) => `${v} = ${fixe(villes[i])}`),
  '',
  '# Les lieux des missions de Preum\'s sur cette planète (mêmes missions que Teide).',
  '[missions]',
  ...missionsTeide.map((m) => `${m.id} = { retrait = ${fixe(lieuMission(m.retrait))}, livraison = ${fixe(lieuMission(m.livraison))} }`),
];
for (const g of gisementsTeide) sortie.push('', '[[gisement]]', `roche = "${g.roche}"`, `point = ${fixe(poser(transposer(g.point)))}`);
for (const e of emplacements)
  sortie.push('', '[[emplacement]]', `lieu = ${e.lieu}`, `ordre = ${e.ordre}`, `point = ${fixe(e.point)}`, `metropole = ${e.metropole}`, `roche = "${e.roche}"`);
writeFileSync(join(racine, 'donnees', `carte_${planete}.toml`), `${sortie.join('\n')}\n`);
console.log(`donnees/carte_${planete}.toml : ${ruches.length} ruches, ${superviseurs.length} Superviseurs, ${emplacements.length} emplacements`);
