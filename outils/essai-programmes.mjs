// D1632 : la planche des bras et le serveur doivent compter pareil. Rejoue avec le moteur de la page
// (client/public/faconneuse/moteur.js) les programmes écrits par l'essai du moteur Rust, et compare le rythme :
//   MAJ_PROGRAMMES=1 cargo test -p moteur programmes::   puis   node outils/essai-programmes.mjs
import { readFileSync } from 'node:fs';
import vm from 'node:vm';

const lire = (f) => readFileSync(new URL(f, import.meta.url), 'utf8');
const page = { module: { exports: {} } };
vm.runInNewContext(lire('../client/public/faconneuse/moteur.js'), page);
const M = page.module.exports;

let faux = 0;
const cas = JSON.parse(lire('./programmes-essai.json'));
for (const { recette, modele, programme, rythme } of cas) {
  const objets = [...modele.pieces.map((p) => p.objet), ...modele.vrac];
  const jeu = { recette, nom: recette, noms: Object.fromEntries(objets.map((o) => [o, o])), modele, essai: 6 };
  M.aDuJeu(jeu);
  const plan = M.aDepuisJeu(jeu, { W: 12, H: 8 }, programme);
  const retour = JSON.stringify(M.aVersJeu(plan)) === JSON.stringify(M.aVersJeu(M.aDepuisJeu(jeu, { W: 12, H: 8 }, M.aVersJeu(plan))));
  const S = M.aDepart(plan);
  for (let i = 0; i < 6000 && !S.fini && !S.erreur; i++) M.aPas(S);
  const ici = S.fini ? M.aMesures(S).rythme : NaN;
  if (retour && Math.abs(ici - rythme) < 1e-9) continue;
  faux++;
  console.log(recette, programme.bras.length + ' bras', 'serveur ' + rythme, 'page ' + ici, S.erreur?.texte ?? S.erreur ?? '');
}
console.log(cas.length - faux + ' / ' + cas.length + ' programmes comptés pareil.');
process.exit(faux ? 1 : 0);
