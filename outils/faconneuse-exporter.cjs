// D1124 : exporte les données et les montages d'exemple de la Façonneuse depuis la maquette de l'Atelier d'idées
// (maquettes/atelier-idees/ingenierie, v27, D398) vers le jeu : donnees/faconneuse.toml et
// crates/moteur/src/faconneuse/exemples.json (les 22 montages et ce que le moteur de la maquette en tire).
// À relancer quand la maquette change : node outils/faconneuse-exporter.cjs
'use strict';
const fs = require('fs');
const path = require('path');
const ici = __dirname;
const maquette = path.join(ici, '..', '..', 'maquettes', 'atelier-idees', 'ingenierie');
const M = require(path.join(maquette, 'moteur.js'));
const X = require(path.join(maquette, 'exemples.js'));

// Les chiffres de la page de la maquette (index.html) : temps de base par pièce (Q-ING26) et stocks de départ.
const html = fs.readFileSync(path.join(maquette, 'index.html'), 'utf8');
const BASE_S = eval('(' + html.match(/const BASE_S = (\{[^;]*\});/)[1] + ')');
const STOCK_F = eval('(' + html.match(/const STOCK_F = (\{[^;]*\});/)[1] + ')');

const q = (v) => JSON.stringify(v);
const lignes = [];
const ecr = (s) => lignes.push(s);
ecr('# D1124 (lot 20, Jonathan 16/12) : les lignes programmables de la Façonneuse, d’après la maquette v27 de l’Atelier');
ecr('# d’idées (D398). Fichier produit par outils/faconneuse-exporter.cjs : corriger la maquette, puis le relancer.');
ecr('# Chiffres PROVISOIRES (Q-ING) : temps en cycles, puissance en MW, coût de montage.');
ecr('');
ecr('coulees_test = ' + M.F_TEST);
ecr('cubes_coulee = ' + M.CUBES_LINGOT);
ecr('');
for (const [id, o] of Object.entries(M.F_OUTILS)) {
  ecr('[[machine]]');
  ecr('id = ' + q(id));
  ecr('nom = ' + q(o.nom));
  ecr('famille = ' + q(o.fam));
  ecr('gen = ' + o.gen);
  ecr('mw = ' + o.mw);
  ecr('cout = ' + o.cout);
  ecr('temps = ' + o.t);
  ecr('energie = ' + o.e);
  ecr('largeur = ' + o.larg);
  for (const f of ['tapis', 'cote', 'rejet', 'reste', 'bain', 'fluide']) if (o[f]) ecr(f + ' = true');
  if (o.vite) ecr('vite = ' + o.vite);
  ecr('role = ' + q(o.role));
  for (const [rid, r] of Object.entries(o.reglages || {})) {
    ecr('[[machine.reglage]]');
    ecr('id = ' + q(rid));
    ecr('nom = ' + q(r.nom));
    ecr('court = ' + q(r.court));
    if (r.A) ecr('moitie = ' + q(r.A));
    if (r.n != null) ecr('huitiemes = ' + r.n);
    if (r.marier) ecr('marier = ' + q(r.marier));
    if (r.matrice) ecr('matrice = ' + q(r.matrice));
    if (r.axe) ecr('axe = ' + q(r.axe));
    if (r.t) ecr('teinte = ' + q(r.t));
    for (const f of ['rond', 'centre', 'depile', 'deux', 'tenons', 'tout', 'email', 'tri', 'echange']) if (r[f]) ecr(f + ' = true');
    ecr('role = ' + q(r.role));
  }
  ecr('');
}
for (const [id, m] of Object.entries(M.MATRICES)) {
  ecr('[[matrice]]');
  ecr('id = ' + q(id));
  ecr('cubes = ' + m.n);
  ecr('moule = ' + q(m.pl));
  ecr('piece = ' + q(m.cmd));
  ecr('');
}
for (const [id, m] of Object.entries(M.MOULES)) {
  ecr('[[moule]]');
  ecr('id = ' + q(id));
  ecr('nom = ' + q(m.nom));
  ecr('geo = ' + q(m.g));
  ecr('dims = ' + q(m.dims));
  ecr('code = ' + q(M.ecrire(m.f, m.g)));
  ecr('role = ' + q(m.role));
  ecr('');
}
for (const c of M.F_COMMANDES) {
  ecr('[[piece]]');
  ecr('id = ' + q(c.id));
  ecr('nom = ' + q(c.nom));
  ecr('un = ' + q(c.un));
  ecr('dims = ' + q(c.dims));
  ecr('geo = ' + q(c.g));
  ecr('code = ' + q(c.code));
  ecr('des = ' + q(c.des));
  ecr('metaux = ' + q(c.matieres));
  ecr('moule = ' + q(c.moule));
  if (c.bains) ecr('bains = ' + q(c.bains));
  ecr('base_s = ' + (BASE_S[c.id] || 10));
  for (const ch of c.chemins) {
    ecr('[[piece.chemin]]');
    ecr('machines = ' + q(ch.machines));
    ecr('exemple = ' + q(ch.ex));
    if (ch.moule) ecr('moule = ' + q(ch.moule));
    ecr('texte = ' + q(ch.txt));
  }
  ecr('');
}
for (const [qui, st] of Object.entries(STOCK_F)) {
  ecr('[stock.' + qui + ']');
  for (const [k, n] of Object.entries(st)) if (Number.isFinite(n)) ecr(k + ' = ' + n);
  ecr('');
}
fs.writeFileSync(path.join(ici, '..', 'donnees', 'faconneuse.toml'), lignes.join('\n'));

// Les montages d'exemple, la grille dans l'ordre où la maquette l'a posée (l'ordre compte : il règle qui passe d'abord),
// et ce que le moteur de la maquette en tire (comparé à outils/reference-v27.json).
const ref = JSON.parse(fs.readFileSync(path.join(maquette, 'outils', 'reference-v27.json'), 'utf8'));
const exemples = [];
for (const [id, e] of Object.entries(X.faconneuse)) {
  const cmd = M.F_COMMANDES.find((c) => c.id === e.commande);
  const plan = { ...X.F, entree: { ...X.F.entree, moule: e.moule || 'lingot' }, sortie: e.sortie, grille: e.grille, mat: cmd.matieres[0] };
  const S = M.fDepart(plan, cmd);
  for (let i = 0; i < 6000 && !S.fini && !S.bloque; i++) M.fPas(S);
  const m = M.fMesures(S);
  const produits = Object.fromEntries(Object.entries(S.prod).filter(([, n]) => n));
  const r = ref[id];
  const tire = { fini: S.fini, cycles: S.tick, produits, perte: m.perte, cubes_perdus: S.chute, cases: m.surface, mw: m.mw };
  for (const k of Object.keys(tire)) if (JSON.stringify(tire[k]) !== JSON.stringify(r[k])) console.error('écart', id, k, tire[k], r[k]);
  exemples.push({
    id, nom: e.nom, piece: e.commande, moule: plan.entree.moule, metal: plan.mat,
    plan: { largeur: plan.W, hauteur: plan.H, entree: { x: plan.entree.x, y: plan.entree.y, d: plan.entree.d }, sortie: plan.sortie,
      grille: Object.entries(e.grille).map(([k, c]) => { const [x, y] = k.split(',').map(Number); return { x, y, ...c }; }) },
    attendu: tire,
  });
}
fs.writeFileSync(path.join(ici, '..', 'crates', 'moteur', 'src', 'faconneuse', 'exemples.json'), JSON.stringify(exemples, null, 1) + '\n');
console.log(exemples.length, 'montages exportés');
