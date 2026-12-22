// D1124 : la page de montage d'une ligne de la Façonneuse, tirée de la maquette de l'atelier (la maquette fait foi).
// Copie `maquettes/atelier-idees/ingenierie/` (index.html, moteur.js, exemples.js) dans `client/public/faconneuse/`,
// sort le script de la page dans `montage.js` (la politique de sécurité refuse le script en ligne), remplace les polices
// de Google par les nôtres et branche la page sur le jeu : le stock, le niveau, la ligne sauvegardée, « Sauvegarder » et
// « ‹ Façonneuse » passent par `window.JEU` (posé par `jeu.js`, depuis la page du jeu qui ouvre le cadre).
//
// À relancer après chaque mise à jour de la maquette : node outils/faconneuse-montage.cjs
const fs = require('fs');
const path = require('path');

const racine = path.join(__dirname, '..');
const maquette = path.join(racine, '..', 'maquettes', 'atelier-idees', 'ingenierie');
const sortie = path.join(racine, 'client', 'public', 'faconneuse');
const polices = path.join(racine, 'client', 'node_modules', '@fontsource');
fs.mkdirSync(sortie, { recursive: true });

function remplacer(texte, avant, apres, quoi) {
  const n = texte.split(avant).length - 1;
  if (n !== 1) throw new Error(`${quoi} : « ${avant.slice(0, 80)} » trouvé ${n} fois`);
  return texte.replace(avant, () => apres);
}

// --- La page : le script à part, nos polices, les repères du jeu ---
let page = fs.readFileSync(path.join(maquette, 'index.html'), 'utf8').replace(/\r\n/g, '\n');
const debut = page.indexOf('<script>\n');
const fin = page.lastIndexOf('</script>');
if (debut < 0 || fin < debut) throw new Error('script de la maquette introuvable');
let script = page.slice(debut + '<script>\n'.length, fin);
page = page.slice(0, debut) + '<script src="jeu.js"></script>\n<script src="montage.js"></script>' + page.slice(fin + '</script>'.length);
page = page.replace(/<link rel="preconnect"[^>]*>\n/, '');
page = remplacer(page, /<link href="https:\/\/fonts\.googleapis\.com[^>]*>/.exec(page)[0], '<link rel="stylesheet" href="polices.css">', 'polices');
page = remplacer(page, '<div class="titre-p">Worker <span class="k">maquette</span></div>', '<div class="titre-p" id="f-worker-t">Worker <span class="k">maquette</span></div>', 'titre Worker');
page = remplacer(page, '</head>', `<style>
/* D1124 : dans le jeu, seulement le montage de la Façonneuse : ni Assembleuse, ni réglages de la maquette. */
.jeu .onglets, .jeu #niveau-bloc, .jeu #f-worker, .jeu #f-worker-t { display: none !important; }
</style>
</head>`, 'style du jeu');
page = page.replace(/<title>[^<]*<\/title>/, '<title>Façonneuse · montage d’une ligne</title>');

// --- Le script : les branchements sur le jeu ---
const S = (avant, apres, quoi) => (script = remplacer(script, avant, apres, quoi));
// Pas de mémoire dans le navigateur : la ligne vient du serveur.
S('function ecrireMem() {\n  if (!FJ.lignes || !AJ.lignes) return;', 'function ecrireMem() {\n  if (window.JEU || !FJ.lignes || !AJ.lignes) return;', 'ecrireMem');
S('const mem = lireMem();', 'const mem = window.JEU ? {} : lireMem();', 'lireMem');
// Le stock, le niveau, les moules et la ligne du colon.
S("if (mem.equipe) { FJ.equipe = true; FJ.stock = { ...STOCK_F.equipe }; } else FJ.niveau = 1;",
  `if (mem.equipe) { FJ.equipe = true; FJ.stock = { ...STOCK_F.equipe }; } else FJ.niveau = 1;
if (window.JEU) {
  const J = window.JEU;
  FJ.niveau = Math.max(1, J.niveau); FJ.stock = { ...J.stock, poubelle: Infinity }; MOULES_W.debutant = J.moules.slice();
  FJ.lignes = Array.from({ length: J.ligne + 1 }, () => ligneVide(true));
  if (J.sauve) { const l = depuisJeu(J.sauve); FJ.lignes[J.ligne] = l; l.sauve = sauveF(l); }
}`, 'init du jeu');
S('sorsF(Math.min(nbLignes(FJ.niveau) - 1, +mem.nf || 0));', 'sorsF(window.JEU ? window.JEU.ligne : Math.min(nbLignes(FJ.niveau) - 1, +mem.nf || 0));', 'ligne ouverte');
S('function lireHash() {\n', "function lireHash() {\n  if (window.JEU) { onglet('f', window.JEU.ligne); return; }\n", 'lireHash');
// Le texte du stock : celui du colon.
S("(FJ.equipe ? 'Worker équipé, bâtiment niveau 25 (3 lignes) : ' : 'Worker débutant, bâtiment niveau 1 (une ligne) : ')",
  "(window.JEU ? 'Tes machines libres pour cette ligne : ' : FJ.equipe ? 'Worker équipé, bâtiment niveau 25 (3 lignes) : ' : 'Worker débutant, bâtiment niveau 1 (une ligne) : ')", 'texte du stock');
// Sauvegarder : le serveur rejoue les 12 coulées ; retour : la page du bâtiment.
S('  const f = actif === \'f\', J = f ? FJ : AJ, P = J.prev;\n  if (!valide(f)) return;\n',
  "  const f = actif === 'f', J = f ? FJ : AJ, P = J.prev;\n  if (!valide(f)) return;\n  if (window.JEU && f) return sauverJeu();\n", 'sauvegarder');
S("$('retour').onclick = () => { OB[actif] = 'l' + J.n; onglet(actif); };", "$('retour').onclick = () => { if (window.JEU) return window.JEU.fermer(); OB[actif] = 'l' + J.n; onglet(actif); };", 'retour');
// Les conversions entre la ligne de la maquette et celle du moteur (\`MontageLigne\`).
S('// ───────── Sauvegarde d\'un prototype validé (D342) ─────────', `// ───────── Sauvegarde d'un prototype validé (D342) ─────────
// D1124 : la ligne de la maquette ↔ le montage du moteur : la grille garde l'ordre de pose (il règle qui passe d'abord).
function versJeu(cfg) {
  const en = cfg.entree || X.F.entree, so = cfg.sortie || X.F.sortie;
  return { plan: { largeur: X.F.W, hauteur: X.F.H, entree: { x: en.x, y: en.y, d: en.d }, sortie: { x: so.x, y: so.y },
    grille: Object.entries(cfg.grille).map(([q, c]) => { const [x, y] = q.split(',').map(Number); return { x, y, ...c }; }) },
    piece: cfg.cmd, moule: en.moule || 'lingot', metal: cfg.mat || 'fer' };
}
function depuisJeu(m) {
  const grille = {};
  for (const c of m.plan.grille) { const { x, y, ...reste } = c; grille[x + ',' + y] = reste; }
  return { grille, cmd: m.piece, mat: m.metal, entree: { ...X.F.entree, ...m.plan.entree, moule: m.moule }, sortie: { ...m.plan.sortie }, exemple: null, sauve: null, etape: 2 };
}
function sauverJeu() {
  const cfg = clone(cfgActuelle(true)), P = FJ.prev, n = FJ.n;
  window.JEU.sauvegarder(versJeu(cfg)).then(r => {
    if (!r.ok) { toast(r.texte, true); return; }
    FJ.lignes[n].sauve = { cfg, m: P.m, prod: { ...P.S.prod }, chute: P.S.chute, lingots: P.S.lingots };
    majF(); construitEntete();
    toast('Configuration de la ligne ' + (n + 1) + ' sauvegardée : elle peut produire depuis la page du bâtiment.');
  });
}`, 'conversions');

fs.writeFileSync(path.join(sortie, 'index.html'), page);
fs.writeFileSync(path.join(sortie, 'montage.js'), '// Généré par outils/faconneuse-montage.cjs depuis la maquette : ne pas modifier à la main.\n' + script);
for (const f of ['moteur.js', 'exemples.js']) fs.copyFileSync(path.join(maquette, f), path.join(sortie, f));
// D1609 : l'alliage du minerai de la planète.
const alliage = require('./faconneuse-alliage.cjs');
for (const [f, faire] of [['moteur.js', alliage.moteur], ['montage.js', alliage.montage]]) {
  const chemin = path.join(sortie, f);
  fs.writeFileSync(chemin, faire(fs.readFileSync(chemin, 'utf8').replace(/\r\n/g, '\n')));
}

// D1610 : ouvrir le montage depuis le carnet de plans.
const carnet = path.join(sortie, 'montage.js');
fs.writeFileSync(carnet, require('./faconneuse-carnet.cjs').montage(fs.readFileSync(carnet, 'utf8')));

// --- Les polices, chez nous ---
const faces = [
  ['Rajdhani', 'rajdhani', [500, 600, 700]],
  ['Exo 2', 'exo-2', [400, 500, 600, 700]],
  ['Share Tech Mono', 'share-tech-mono', [400]],
];
let css = '';
for (const [nom, dossier, poids] of faces) {
  for (const p of poids) {
    const fichier = `${dossier}-latin-${p}-normal.woff2`;
    fs.copyFileSync(path.join(polices, dossier, 'files', fichier), path.join(sortie, fichier));
    css += `@font-face{font-family:"${nom}";font-style:normal;font-weight:${p};font-display:swap;src:url(${fichier}) format("woff2")}\n`;
  }
}
fs.writeFileSync(path.join(sortie, 'polices.css'), css);
console.log('Page de montage écrite dans client/public/faconneuse/');
