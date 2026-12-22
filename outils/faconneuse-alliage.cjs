// D1609 : l'alliage du minerai de la planète dans le montage de la Façonneuse (la maquette ne connaît que le fer et le
// cuivre). Appliqué par outils/faconneuse-montage.cjs à chaque reprise de la maquette ; seul (`node
// outils/faconneuse-alliage.cjs`), il l'ajoute aux fichiers déjà générés.
const fs = require('fs');
const path = require('path');

/** Les pièces de structure, qu'on fait aussi en alliage : les mêmes que `metaux` dans donnees/faconneuse.toml. */
const PIECES = ['plaque', 'barre', 'poutre', 'disque', 'demi', 'croisillon'];

function rempl(texte, avant, apres, combien) {
  const n = texte.split(avant).length - 1;
  if (n !== combien) throw new Error(`alliage : « ${String(avant).slice(0, 80)} » trouvé ${n} fois au lieu de ${combien}`);
  return texte.split(avant).join(apres);
}

function moteur(t) {
  t = rempl(t, "cuivre: { nom: 'Cuivre', court: 'cuivre' } };", "cuivre: { nom: 'Cuivre', court: 'cuivre' }, alliage: { nom: 'Alliage', court: 'alliage' } };", 1);
  for (const p of PIECES) {
    const i = t.indexOf(`{ id: '${p}', nom: `);
    const j = t.indexOf("matieres: ['fer']", i);
    if (i < 0 || j < 0 || t.slice(i + 5, j).includes("{ id: '")) throw new Error(`alliage : pièce ${p} introuvable`);
    t = t.slice(0, j) + "matieres: ['fer', 'alliage']" + t.slice(j + "matieres: ['fer']".length);
  }
  return t;
}

function montage(t) {
  t = t.replace(/const CUIVRE = '[^']+';/, (m) => `${m}
// D1609 : l'alliage, rosé comme la téidite.
const TEINTES = { cuivre: CUIVRE, alliage: 'sepia(1) saturate(1.9) hue-rotate(285deg) brightness(.98)' };
const deMat = (m) => (m === 'alliage' ? 'd’alliage' : 'de ' + (m || 'fer'));`);
  t = rempl(t, "if (o.m === 'cuivre') { ctx.save(); ctx.filter = CUIVRE; }", 'if (TEINTES[o.m]) { ctx.save(); ctx.filter = TEINTES[o.m]; }', 2);
  t = rempl(t, "if (o.m === 'cuivre') ctx.restore();", 'if (TEINTES[o.m]) ctx.restore();', 2);
  t = rempl(t, "mat === 'cuivre' ? '#f0a070' : '#c9dbef'", "mat === 'cuivre' ? '#f0a070' : mat === 'alliage' ? '#f0a5c0' : '#c9dbef'", 1);
  t = rempl(t, "' de ' + FJ.plan.mat", "' ' + deMat(FJ.plan.mat)", 1);
  t = rempl(t, "' de ' + (S.plan.mat || 'fer')", "' ' + deMat(S.plan.mat)", 1);
  t = rempl(t, 'de ${P.mat}</b>', '${deMat(P.mat)}</b>', 1);
  t = rempl(t, "' de ' + (c.mat || 'fer')", "' ' + deMat(c.mat)", 1);
  t = rempl(t, ' (un métal par produit, D353)', '', 1);
  return t;
}

module.exports = { moteur, montage };

if (require.main === module) {
  const dossier = path.join(__dirname, '..', 'client', 'public', 'faconneuse');
  for (const [f, faire] of [['moteur.js', moteur], ['montage.js', montage]]) {
    const chemin = path.join(dossier, f);
    const texte = fs.readFileSync(chemin, 'utf8');
    if (texte.includes('alliage')) continue;
    fs.writeFileSync(chemin, faire(texte));
  }
}
