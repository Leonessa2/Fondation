// Le résumé d'une soirée jouée sur le vrai serveur : node outils/soiree-lire.mjs vrai.json
import fs from 'fs';

const r = JSON.parse(fs.readFileSync(process.argv[2], 'utf8'));
const J = r.joueurs.filter((j) => !j.plantage);
const milieu = (a) => [...a].sort((x, y) => x - y)[Math.floor(a.length / 2)];
const ligne = (nom, lire) => {
  const v = J.map(lire).filter((x) => x != null);
  const n = `${v.length}/${J.length}`.padStart(6);
  console.log(`  ${nom.padEnd(42)}${n}${v.length ? `   premier ${Math.min(...v)}, milieu ${milieu(v)}, dernier ${Math.max(...v)}` : ''}`);
};
const cumul = (cle) => {
  const o = {};
  for (const j of J)
    for (const [n, v] of Object.entries(j[cle])) {
      const [q, ex] = Array.isArray(v) ? v : [v, ''];
      o[n] ??= { q: 0, joueurs: 0, ex };
      o[n].q += q;
      o[n].joueurs++;
    }
  return Object.entries(o).sort((a, b) => b[1].q - a[1].q);
};

console.log(`${J.length} joueurs sur ${r.joueurs.length}, ${r.heures} h de jeu, ${r.fond.length} erreur(s) des tâches de fond`);
for (const e of r.fond.slice(0, 5)) console.log('  ', e);
console.log('\nÉTAPES (minutes après son arrivée)');
const ETAPES = {
  amelioration: 'première amélioration', vague_repoussee: 'attaque repoussée', vague_perdue: 'attaque perdue',
  'vend:lot': 'première vente', trouvaille: 'première trouvaille de Savanah', arme: 'Buggy armé',
  'monte:tourelle_percante_1': 'tourelle montée sur le Buggy', evenement: 'événement ramassé', camp_bandits: 'camp de bandits pris', camp_perdu: 'camp de bandits perdu', survivants_deposes: 'survivants déposés',
  'quete:chasseur:carcasse': 'quête : carcasse', 'quete:chasseur:pilotage': 'quête : camp 1', 'piece:1': 'quête : pilotage remonté', 'quete:chasseur:energie': 'quête : camp 2',
  'piece:2': 'quête : énergie remontée', 'quete:chasseur:propulsion': 'quête : camp 3', 'piece:3': 'quête : propulsion remontée', 'quete:chasseur:arme': 'quête : camp 4',
  'piece:4': 'quête : armes remontées',
  camp_second: 'camp attaqué une seconde fois', camp_second_gagne: 'camp pris au second passage',
  course_livree: 'médicament livré', course_perdue: 'médicament livré trop tard', convoi: 'convoi dépanné', fugitif: 'fugitif intercepté', fugitif_livre: 'fugitif livré', 'monte:foreuse_bord': 'Foreuse de bord montée', filon: 'filon exploité',
  'achat:androide_1': 'premier androïde acheté', 'achat:robx_1': 'premier ROBX acheté', 'achat:tourelle_magique_1': 'tourelle neuve achetée',
  'achat:chasseur': 'Chasseur acheté', chasseur_pret: 'Chasseur prêt', attend_carburant: 'attend du carburant', saut: 'premier saut',
  arrive_sur_l_autre_planete: "arrivé sur l'autre planète", raid_refuse: 'raid refusé', major: 'grade Major', raid_parti: 'raid parti',
  raid_mene: 'raid mené', raid_repousse: 'raid repoussé', raid_subi: 'raid subi', rentre: 'reparti vers sa planète',
};
for (const [e, nom] of Object.entries(ETAPES)) ligne(nom, (j) => j.etapes_min[e]);
console.log('\nÀ LA FIN');
for (const k of ['niveau', 'points', 'tx', 'ventes', 'trouvailles', 'evenements', 'camps', 'robots', 'raids', 'demandes']) ligne(k, (j) => j[k]);
for (const q of new Set(J.map((j) => j.vise_le_saut))) {
  const g = J.filter((j) => j.vise_le_saut === q);
  console.log(`  ${q} : niveau ${milieu(g.map((j) => j.niveau))}, points ${milieu(g.map((j) => j.points))} (au plus ${Math.max(...g.map((j) => j.points))})`);
}
console.log('\nLE SERVEUR NE RÉPOND PAS COMME LE MOTEUR (les récompenses du carnet donnent des « TX différents » normaux)');
for (const [n, v] of cumul('ecarts')) console.log(`  ${v.q} fois, ${v.joueurs} joueurs : ${n}   ex. ${String(v.ex).slice(0, 150)}`);
console.log('\nREFUS', cumul('refus').slice(0, 20).map(([n, v]) => `${n} ${v.q}`).join(' · '));
console.log('\nVOYAGES');
const vols = {};
for (const j of J) for (const v of j.vol) vols[v.slice(0, 420)] = (vols[v.slice(0, 420)] ?? 0) + 1;
for (const [v, n] of Object.entries(vols).sort((a, b) => b[1] - a[1]).slice(0, 30)) console.log(`  ${n} × ${v}`);
console.log(`\nRéponse du serveur : ${Math.round(milieu(J.map((j) => j.reponse_ms)))} ms en moyenne, ${Math.round(Math.max(...J.map((j) => j.pire_reponse_ms)))} ms au pire`);
