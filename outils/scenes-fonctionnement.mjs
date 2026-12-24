// Lot 21 (D1142, applique D1220) : copie le moteur des scènes du Fonctionnement (Fonderie, Façonneuse, Assembleuse,
// Constructeur) de la maquette d'ingénierie dans le client, tel quel (le rendu est validé : « c'est parfait »), avec ses
// images fixes. Usage, depuis code/ : node outils/scenes-fonctionnement.mjs
// Le bloc va de « const GLSL_POSTE » jusqu'à la page du Constructeur ; seuls changent : l'adresse des images fixes, la
// préparation en avance des quatre scènes (retirée : une scène ne se prépare qu'à l'ouverture de son onglet), et de quoi
// libérer le contexte WebGL quand on quitte la page.
import fs from 'node:fs';
import path from 'node:path';

const MAQ = path.resolve('../maquettes/atelier-idees/ingenierie');
const html = fs.readFileSync(path.join(MAQ, 'index.html'), 'utf8').replace(/\r\n/g, '\n');
const debut = html.indexOf('const GLSL_POSTE = ');
const fin = html.indexOf('// v40 : page du Constructeur');
if (debut < 0 || fin < debut) throw new Error('bloc des scènes introuvable');
let bloc = html.slice(debut, fin);

function remplacer(a, b) {
  if (!bloc.includes(a)) throw new Error('introuvable : ' + a.slice(0, 80));
  bloc = bloc.replace(a, b);
}
remplacer("V.img.src = 'images/scene-' + cle + '.webp';", 'V.img.src = IMAGES[cle];');
remplacer(
  "new IntersectionObserver(e => { V.vis = e[e.length - 1].isIntersecting; }).observe(box);",
  "(V.obs = new IntersectionObserver(e => { V.vis = e[e.length - 1].isIntersecting; })).observe(box);",
);
remplacer('const att = () => { try {', 'const att = () => { if (gl.isContextLost()) return; try {');
const avance = bloc.indexOf('// v36 : les trois rendus se préparent en avance');
if (avance < 0) throw new Error('préparation en avance introuvable');
const finAvance = bloc.indexOf('\n', bloc.indexOf('setTimeout(', avance)) + 1;
bloc = bloc.slice(0, avance) + bloc.slice(finAvance);

const sortie = `// @ts-nocheck
// FABRIQUÉ par outils/scenes-fonctionnement.mjs depuis maquettes/atelier-idees/ingenierie/index.html (v48, D1220) : ne pas
// modifier ici ; retoucher la maquette puis relancer « node outils/scenes-fonctionnement.mjs » (D1142).

/** Ce que le moteur attend de la maquette : le cycle figé (\`cyc\`), la vue du poste de coulée. */
const FO = { cyc: null, vue: null };
/** Les images fixes, par scène (adresses données par le client). */
const IMAGES = {};
/** Le poste de coulée montré par la Fonderie, et s'il coule. */
let POSTE = { moule: 'lingot', mat: 'fer' };
let PRODS = [];
function poste() {
  return POSTE;
}
const teinte = (hex, a) => { const n = parseInt(hex.slice(1), 16); return \`rgba(\${n >> 16},\${(n >> 8) & 255},\${n & 255},\${a})\`; };
/** Sans rendu 3D, la Fonderie montre son image fixe, comme les autres scènes. */
function dessinePoste2D(_hud, _i, t) {
  if (VUES.o) qImage(VUES.o, t, '');
}

${bloc.trimEnd()}

const CREER = {
  o: () => vuePoste(),
  sf: () => vueGL('sf', GLSL_SCF, NOMS_SCF),
  sa: () => vueGL('sa', GLSL_SCA, NOMS_SCA),
  sc: () => vueGL('sc', GLSL_SCC, NOMS_SCC),
};
const DESSINER = { o: (t) => dessinePoste(null, 0, t), sf: dessineScF, sa: dessineScA, sc: dessineScC };

/** Crée la vue d'une scène (ou reprend celle qui existe) : son cadre à placer dans la page. */
export function creer(cle, image) {
  IMAGES[cle] = image;
  return CREER[cle]().box;
}
/** Dessine une image de la scène (30 par seconde au plus, rien hors de l'écran). */
export function dessiner(cle, t) {
  if (VUES[cle]) DESSINER[cle](t);
}
/** Le poste de coulée de la Fonderie : son moule, sa matière, et s'il coule. */
export function regler(moule, mat, coule) {
  POSTE = { moule, mat };
  PRODS = coule ? [{ f: 'o', i: 0 }] : [];
}
/** Plafonne la qualité (1 : Haute, 2 : Moyenne) : sans cela, le moteur prend jusqu'à 22 ms par image, trop pour un fond de page. */
const NIVEAUX = QUAL.slice();
export function plafonner(n) {
  for (let i = 0; i < 4; i++) QUAL[i] = NIVEAUX[Math.max(i, n)];
  for (const V of Object.values(VUES)) if (V.pret) qAppliquer(V);
}
/** Fige le cycle à un instant (0 à 1), pour comparer des captures ; null : le cycle tourne. */
export function figer(cyc) {
  FO.cyc = cyc;
}
/** Quitte la scène : libère son contexte WebGL (pour ne pas cumuler les contextes avec la Galaxie, l'Espace…). */
export function liberer(cle) {
  const V = VUES[cle];
  if (!V) return;
  V.obs?.disconnect();
  V.gl?.getExtension('WEBGL_lose_context')?.loseContext();
  V.box.remove();
  delete VUES[cle];
  if (FO.vue === V) FO.vue = null;
}
`;
fs.mkdirSync('client/src/lib/scenes', { recursive: true });
fs.writeFileSync('client/src/lib/scenes/moteur.js', sortie);
fs.mkdirSync('client/src/images/scenes', { recursive: true });
for (const cle of ['o', 'sf', 'sa', 'sc'])
  fs.copyFileSync(path.join(MAQ, 'images', 'scene-' + cle + '.webp'), 'client/src/images/scenes/scene-' + cle + '.webp');
console.log('moteur.js : ' + sortie.length + ' octets');
