// D1177 : lit les rapports de chaque camp (Gouvernement terran, Esprit zerg) de toutes les planètes ouvertes et les
// écrit dans un dossier, un fichier texte par planète et par camp, plus un résumé. Pour suivre la situation du jeu en
// marche et préparer les ordres des deux camps.
//
//   node outils/rapports.mjs [adresse] [dossier]
//
// adresse : le serveur (par défaut http://localhost:8080) ; dossier : où écrire (par défaut target/rapports/<date>).
// La clé est lue dans la variable d'environnement RAPPORTS_CLE (jamais écrite dans un fichier du dépôt).
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const adresse = (process.argv[2] ?? 'http://localhost:8080').replace(/\/$/, '');
const quand = new Date().toISOString().slice(0, 16).replace(/[:T]/g, '-');
const dossier = process.argv[3] ?? join('target', 'rapports', quand);
const cle = process.env.RAPPORTS_CLE;
if (!cle) {
  console.error('RAPPORTS_CLE manque (la clé des rapports du serveur).');
  process.exit(1);
}

const peuplement = await fetch(`${adresse}/api/peuplement`).then((r) => r.json());
const planetes = (peuplement.planetes ?? []).map((p) => p.planete ?? p.id).filter(Boolean);
if (planetes.length === 0) {
  console.error('Aucune planète trouvée dans /api/peuplement.');
  process.exit(1);
}
mkdirSync(dossier, { recursive: true });
const resume = [];
for (const planete of planetes) {
  for (const camp of ['gouvernement', 'esprit']) {
    const r = await fetch(`${adresse}/api/rapports/${planete}?camp=${camp}&format=texte`, {
      headers: { 'x-cle-rapports': cle },
    });
    if (!r.ok) {
      resume.push(`${planete} · ${camp} : refusé (${r.status})`);
      continue;
    }
    const texte = await r.text();
    writeFileSync(join(dossier, `${planete}-${camp}.txt`), texte);
    const bilan = texte.split('\n').find((l) => l.startsWith('Dernières 24 h')) ?? '';
    resume.push(`${planete} · ${camp} : ${bilan}`);
  }
}
// D1184 : la vue d'ensemble de chaque camp, une ligne par planète, en tête du résumé.
for (const camp of ['gouvernement', 'esprit']) {
  const r = await fetch(`${adresse}/api/rapports?camp=${camp}&format=texte`, { headers: { 'x-cle-rapports': cle } });
  if (r.ok) resume.unshift((await r.text()).trimEnd(), '');
}
writeFileSync(join(dossier, 'resume.txt'), resume.join('\n') + '\n');
console.log(resume.join('\n'));
console.log(`\nRapports écrits dans ${dossier}`);
