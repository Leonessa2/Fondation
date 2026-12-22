// D1610 : le montage de la Façonneuse ouvert depuis le carnet de plans : il commence sur la pièce demandée (son plan s'il y
// en a un, sinon un plateau vide avec sa sortie et son entrée déjà choisies), et se ferme une fois le plan gardé. Appliqué
// par outils/faconneuse-montage.cjs à chaque reprise de la maquette ; seul (`node outils/faconneuse-carnet.cjs`), il
// l'ajoute au fichier déjà généré.
const fs = require('fs');
const path = require('path');

function rempl(texte, avant, apres) {
  const n = texte.split(avant).length - 1;
  if (n !== 1) throw new Error(`carnet : « ${avant.slice(0, 80)} » trouvé ${n} fois au lieu d'une`);
  return texte.split(avant).join(apres);
}

function montage(t) {
  t = rempl(
    t,
    'l.sauve = sauveF(l); }\n}',
    `l.sauve = sauveF(l); }
  // D1610 : ouvert depuis le carnet, sans plan encore : la pièce, son métal et son moule sont déjà choisis.
  else if (J.piece) { const l = FJ.lignes[J.ligne]; Object.assign(l, { cmd: J.piece.id, mat: J.piece.metal, etape: 2 }); l.entree.moule = J.piece.moule; }
}`,
  );
  t = rempl(t, '<span class="k">Ligne ${J.n + 1} · configuration</span>', '<span class="k">${window.JEU && window.JEU.piece ? \'Carnet de plans\' : \'Ligne \' + (J.n + 1) + \' · configuration\'}</span>');
  t = rempl(t, "= 'Ligne ' + (J.n + 1) + ' · zone de travail';", "= (window.JEU && window.JEU.piece ? 'Carnet de plans' : 'Ligne ' + (J.n + 1)) + ' · zone de travail';");
  t = rempl(t, '    if (!r.ok) { toast(r.texte, true); return; }\n    FJ.lignes[n].sauve', '    if (!r.ok) { toast(r.texte, true); return; }\n    if (window.JEU.piece) { window.JEU.fermer(); return; }\n    FJ.lignes[n].sauve');
  t = rempl(t, 'const cartes = Object.entries(X.faconneuse).map(', 'const cartes = Object.entries(X.faconneuse).filter(([, e]) => !J.piece || e.commande === J.piece.id).map(');
  return t;
}

module.exports = { montage };

if (require.main === module) {
  const chemin = path.join(__dirname, '..', 'client', 'public', 'faconneuse', 'montage.js');
  const texte = fs.readFileSync(chemin, 'utf8').replace(/\r\n/g, '\n');
  if (!texte.includes('Carnet de plans')) fs.writeFileSync(chemin, montage(texte));
}
