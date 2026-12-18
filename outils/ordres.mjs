// D1179 : pose les ordres d'un camp d'une planète, ou les relit. La clé est lue dans RAPPORTS_CLE.
//
//   node outils/ordres.mjs <planete>                                   relit les ordres en vigueur
//   node outils/ordres.mjs <planete> esprit '{"front_principal":3,"superviseurs":1.5,"aerien":0.5,"motif":"…"}' [duree_s]
//   node outils/ordres.mjs <planete> gouvernement '{"priorites":[3,7],"bulletin":"…","motif":"…"}' [duree_s]
//
// L'adresse du serveur est lue dans FONDATION_ADRESSE (par défaut http://localhost:8080). Le serveur borne les ordres
// et dit ce qu'il a corrigé.
const adresse = (process.env.FONDATION_ADRESSE ?? 'http://localhost:8080').replace(/\/$/, '');
const cle = process.env.RAPPORTS_CLE;
if (!cle) {
  console.error('RAPPORTS_CLE manque (la clé des rapports du serveur).');
  process.exit(1);
}
const [planete, camp, ordres, duree] = process.argv.slice(2);
if (!planete) {
  console.error('Usage : node outils/ordres.mjs <planete> [esprit|gouvernement <json> [duree_s]]');
  process.exit(1);
}
const en_tetes = { 'x-cle-rapports': cle, 'content-type': 'application/json' };
const r = camp
  ? await fetch(`${adresse}/api/ordres/${planete}`, {
      method: 'POST',
      headers: en_tetes,
      body: JSON.stringify({ camp, ordres: JSON.parse(ordres ?? '{}'), duree_s: duree ? Number(duree) : undefined }),
    })
  : await fetch(`${adresse}/api/ordres/${planete}`, { headers: en_tetes });
console.log(r.status, JSON.stringify(await r.json().catch(() => null), null, 2));
