// Reprend les dessins animés des dangers dans la maquette v4 (planches « Dangers de la carte » et « suite »,
// validées en D721 et D722) pour le jeu (D615). Rien n'est redessiné : chaque zone est copiée telle quelle.
//   node outils/dangers-dessins.mjs
// Écrit client/src/lib/dangers-dessins.ts, dangers-pictos.ts et dangers-dessins.css (fichiers générés).
// D1750 : les zones ne servent plus qu'au dessin 2D (sans WebGL) ; les pictogrammes, toujours utiles, ont leur fichier.
import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const ici = dirname(fileURLToPath(import.meta.url));
const planches = join(ici, '../../maquettes/audit-ui/v4/project');
const sortie = join(ici, '../client/src/lib');

const NOMS = {
  'Tempête': 'tempete',
  Cyclone: 'cyclone',
  'Nuage magnétique': 'nuage_magnetique',
  'Brouillard de guerre': 'brouillard',
  'Fumées de pollution': 'fumees',
  Incendie: 'incendie',
  Explosion: 'explosion',
  'Coulée': 'coulee',
  Inondation: 'inondation',
  'Éboulement': 'eboulement',
  'Séisme': 'seisme',
  Vers: 'vers',
  'Aurore boréale': 'aurore',
  'Point d’impact': 'impact',
  Radiation: 'radiation',
  Pluie: 'pluie',
  Neige: 'neige',
  'Vent fort': 'vent',
};

/** La fin de l'élément qui s'ouvre en `debut` (balises du même nom comptées). */
function fin(html, debut) {
  const nom = html.slice(debut + 1).match(/^[a-z0-9]+/)[0];
  const re = new RegExp(`<(/?)${nom}\\b[^>]*>`, 'g');
  re.lastIndex = debut;
  let profondeur = 0;
  for (let m; (m = re.exec(html)); ) {
    if (m[0].endsWith('/>')) continue;
    profondeur += m[1] ? -1 : 1;
    if (profondeur === 0) return re.lastIndex;
  }
  throw new Error(`balise ${nom} non fermée`);
}

const dessins = {};
let css = '';
for (const fichier of ['PlaneteDangers.dc.html', 'PlaneteDangers2.dc.html']) {
  const page = readFileSync(join(planches, fichier), 'utf8');
  if (css === '') {
    const style = [...page.matchAll(/<style[^>]*>([\s\S]*?)<\/style>/g)].map((m) => m[1]).join('\n');
    // Les règles des zones : .za, .zb, les @keyframes z… et le « moins de mouvement ».
    let profondeur = 0;
    let debut = 0;
    let selecteur = '';
    for (let i = 0; i < style.length; i++) {
      const c = style[i];
      if (c === '{') {
        if (profondeur === 0) selecteur = style.slice(debut, i).trim();
        profondeur++;
      } else if (c === '}') {
        profondeur--;
        if (profondeur === 0) {
          if (/^(\.za|\.zb|@keyframes z|@media \(prefers-reduced-motion)/.test(selecteur)) {
            css += `${style.slice(debut, i + 1).trim()}\n`;
          }
          debut = i + 1;
        }
      }
    }
  }
  const carte = /<div style="display:flex;flex-direction:column;gap:8px"><div style="position:relative;width:262px;height:150px;[^"]*">/g;
  const debuts = [];
  for (let m; (m = carte.exec(page)); ) debuts.push([m.index, m.index + m[0].length]);
  for (const [k, [ouvre, dedans]] of debuts.entries()) {
    const bloc = page.slice(ouvre, debuts[k + 1]?.[0] ?? page.indexOf('</main>'));
    const nom = bloc.match(/<b style="font:600 16px 'Exo 2'">([^<]*)<\/b>/)?.[1];
    const id = NOMS[nom];
    if (id === undefined || dessins[id]) continue;
    const fond = page.slice(dedans, fin(page, ouvre + bloc.indexOf('<div style="position:relative;width:262px')) - 6);
    // Le symbole (triangle et pictogramme) est posé au centre de la zone : on le retire, le jeu le dessine.
    const symbole = fond.search(/<span style="position:absolute;left:131px;top:75px;z-index:4/);
    if (symbole < 0) throw new Error(`${nom} : symbole introuvable`);
    const apres = fin(fond, symbole);
    const sym = fond.slice(symbole, apres);
    const picto = sym.match(/<span style="position:relative;display:flex;margin-top:[^"]*">(<svg[\s\S]*?<\/svg>)<\/span>/)?.[1];
    if (!picto) throw new Error(`${nom} : pictogramme introuvable`);
    // Les étiquettes (cap, heures) restent sur la planche.
    const zone = (fond.slice(0, symbole) + fond.slice(apres)).replace(/<span class="m"[^>]*>[^<]*<\/span>/g, '');
    dessins[id] = { zone, picto: picto.match(/<path[^>]*>/g).map((p) => p.match(/d="([^"]*)"/)[1]).join(' ') };
  }
}
const manque = Object.values(NOMS).filter((id) => !dessins[id]);
if (manque.length) throw new Error(`dessins manquants : ${manque.join(', ')}`);

writeFileSync(
  join(sortie, 'dangers-dessins.ts'),
  `// Fichier généré par outils/dangers-dessins.mjs depuis la maquette v4 (D615) : ne pas modifier à la main.\n` +
    `// Chaque zone est dessinée dans une case de 262 × 150 px, le danger au point (131, 75), à 2 px par unité.\n` +
    `export const DESSINS_DANGERS: Record<string, string> = ${JSON.stringify(Object.fromEntries(Object.entries(dessins).map(([id, d]) => [id, d.zone])), null, 1)};\n`,
);
writeFileSync(
  join(sortie, 'dangers-pictos.ts'),
  `// Fichier généré par outils/dangers-dessins.mjs depuis la maquette v4 (D615) : ne pas modifier à la main.\n` +
    `export const PICTOS_DANGERS: Record<string, string> = ${JSON.stringify(Object.fromEntries(Object.entries(dessins).map(([id, d]) => [id, d.picto])), null, 1)};\n`,
);
writeFileSync(
  join(sortie, 'dangers-dessins.css'),
  `/* Fichier généré par outils/dangers-dessins.mjs depuis la maquette v4 (D615) : ne pas modifier à la main. */\n${css}`,
);
console.log(`${Object.keys(dessins).length} dangers, ${Math.round(JSON.stringify(dessins).length / 1024)} Ko, css ${Math.round(css.length / 1024)} Ko`);
