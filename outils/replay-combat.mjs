// Fabrique le replay de combat du jeu (D603) à partir de la maquette validée le 05/12/2026
// (maquettes/combat/combat_replay.html, hors du dépôt) : le même rendu, qui rejoue un vrai combat
// calculé par le moteur au lieu de ses combats de démonstration.
//
// Le jeu ouvre client/public/combat/replay.html#reel=<JSON> dans un cadre. Le JSON :
//   { titre, noms: [assaillant, défenseur], position: [x, y], base, unites: [{ camp: 'A'|'D', type }],
//     sante: [[...]], salves: [[{ de, vers, touche, degats }]], issue: { k, h, txt } }
// Les unités sont dans l'ordre du moteur. Une flotte contre une ruche (D603) : les véhicules, puis
// l'Essaim genre par genre. Une vague contre la base (base: true, D607) : l'Essaim, puis les tourelles
// du Périmètre et la base (« bat ») ; la colonie de la maquette est le décor.
//
// Usage (depuis code) : node outils/replay-combat.mjs [chemin de la maquette]

import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const ici = dirname(fileURLToPath(import.meta.url));
const source = resolve(process.argv[2] ?? resolve(ici, '../../maquettes/combat/combat_replay.html'));
const dossier = resolve(ici, '../client/public/combat');
const sortie = resolve(dossier, 'replay.html');
const polices = resolve(ici, '../client/node_modules/@fontsource/rajdhani/files');

let html = readFileSync(source, 'utf8');

/** Remplace un passage qui doit exister une seule fois. */
function remplacer(avant, apres) {
  const n = html.split(avant).length - 1;
  if (n !== 1) throw new Error(`Passage trouvé ${n} fois : ${avant.slice(0, 80)}`);
  html = html.replace(avant, () => apres);
}

// Les terrains de Teide (la lisière de l'Essaim, la plaine autour de la base), plus ceux d'Aliare et de
// Celean fabriqués par outils/decor-replay.mjs : le fichier reste léger.
{
  const debut = html.indexOf('const LIEUX=') + 'const LIEUX='.length;
  const fin = html.indexOf('</script>', debut);
  const lieux = JSON.parse(html.slice(debut, fin).trim().replace(/;$/, ''));
  const gardes = lieux.filter((l) => l.id === 'teide-essaim' || l.id === 'teide-ete');
  if (gardes.length !== 2) throw new Error('Terrains teide-essaim et teide-ete introuvables');
  const autres = JSON.parse(readFileSync(resolve(ici, 'decors-replay.json'), 'utf8'));
  html = html.slice(0, debut) + JSON.stringify([...gardes, ...autres]) + ';\n' + html.slice(fin);
}

// D1363 : le rejeu demande ses bruits au jeu, qui règle le volume (client/src/lib/son.svelte.ts).
remplacer(
  'function boom(x,y,z,big){',
  `function SON(n){try{if(parent!==window)parent.dispatchEvent(new parent.CustomEvent('fondation:son',{detail:n}));}catch(e){}}
function boom(x,y,z,big){SON('explosion');`,
);
remplacer('if(p<ts||p>te+.2)return;', "if(p<ts||p>te+.2)return;if(!s.tire){s.tire=1;SON('tir');}");
remplacer('G.SH[k].forEach(s=>s.done=0);', 'G.SH[k].forEach(s=>{s.done=0;s.tire=0;});');

// Le combat reçu du jeu.
remplacer(
  '/* ================== données ================== */',
  `/* ================== combat reçu du jeu (D603) ================== */
// L'adresse peut venir d'un lien forgé : on ne garde que des nombres, des genres connus et du texte
// échappé (il finit dans innerHTML).
// Intégré à la page du rapport (?integre) : ni ✕ ni « Rapport détaillé », on y est déjà.
const INTEGRE=new URLSearchParams(location.search).has('integre');
const REEL=(()=>{try{const h=location.hash;if(!h.startsWith('#reel='))return null;const R=JSON.parse(decodeURIComponent(h.slice(6)));
  const esc=v=>String(v==null?'':v).replace(/[&<>"']/g,c=>'&#'+c.charCodeAt(0)+';'),num=v=>{const n=Number(v);return Number.isFinite(n)?n:0;};
  const GENRES=['tank','gru','cra','beh','ruche','tour','bat','inf'];
  const unites=(R.unites||[]).filter(u=>GENRES.includes(u.type)).map(u=>({camp:u.camp==='A'?'A':'D',type:u.type}));
  if(!unites.length||unites.length!==(R.unites||[]).length)return null;
  const n=unites.length,ligne=s=>Array.from({length:n},(_,i)=>Math.min(1,Math.max(0,num(s&&s[i]))));
  const salves=(R.salves||[]).slice(0,30).map(s=>(s||[]).filter(t=>num(t.de)<n&&num(t.vers)<n).map(t=>({de:num(t.de)|0,vers:num(t.vers)|0,touche:!!t.touche,degats:num(t.degats)})));
  const sante=Array.from({length:salves.length+1},(_,k)=>ligne((R.sante||[])[k]));
  const is=R.issue||{};
  return{base:R.base===true,duel:R.duel===true,titre:esc(R.titre),noms:[esc((R.noms||[])[0]),esc((R.noms||[])[1])],
    who:Array.isArray(R.who)?[esc(R.who[0]),esc(R.who[1])]:null,meteo:esc(R.meteo),lieu:['aliare','celean'].includes(R.lieu)?R.lieu:null,
    position:Array.isArray(R.position)?[num(R.position[0]),num(R.position[1])]:null,unites,sante,salves,issue:{k:esc(is.k),h:esc(is.h),txt:esc(is.txt)}};
}catch(e){}return null;})();
/* ================== données ================== */`,
);

// Le scénario « reel » : les unités du moteur, dans son ordre, placées comme dans « Contre l'Essaim ».
remplacer(
  'const SYS={',
  `const padR=(s,n)=>s.concat(Array(Math.max(0,n-s.length)).fill(1));
if(REEL){
  T.tank.n='Véhicules';
  const ordre=['gru','cra','beh','ruche'],dans=c=>REEL.unites.filter(u=>u.camp===c).map(u=>u.type);
  const zone={tank:[[-1.35,-1.0],[.35,1.55]],gru:[[.35,.95],[.2,1.8]],cra:[[.7,1.1],[.5,1.7]],beh:[[.85,1.1],[.7,1.2]]};
  // Contre la base, l'Essaim arrive par la gauche, comme l'assaillant de « Sol contre base ».
  const zoneBase={gru:[[-1.05,-.6],[.2,1.7]],cra:[[-1.3,-1.0],[.4,1.5]],beh:[[-1.3,-1.05],[.4,1.5]]};
  const placer=(c,zones)=>()=>{const r=rng(99),L=[],types=dans(c),n={};types.forEach(t=>n[t]=(n[t]||0)+1);const vu={};
    types.forEach(t=>{const i=vu[t]=(vu[t]||0)+1;if(t==='ruche'){L.push({type:t,x:.88,z:1.3});return;}
      const [xr,zr]=zones[t]||zones.tank||zones.gru;L.push({type:t,x:lerp(xr[0],xr[1],r()),z:lerp(zr[0],zr[1],(i-.5)/n[t])});});return L;};
  // La colonie de la maquette : chaque tourelle du moteur prend la place d'une tour (en deuxième rang
  // au-delà de six), la base est le dôme du centre ; murs et autres bâtiments sont le décor. Dans un raid
  // (D685), les gardes (infanterie) et les flottes garées se tiennent devant le dôme.
  const colonie=()=>{const col=colony(0),tours=col.filter(o=>o.type==='tour'),bats=col.filter(o=>o.type==='bat'),L=[];let t=0;
    dans('D').forEach(ty=>{if(ty==='tour'){const p=tours[t%tours.length],rang=Math.floor(t/tours.length);L.push({type:'tour',x:p.x+rang*.07,z:p.z+rang*.05});t++;}
      else if(ty==='bat')L.push(Object.assign({},bats[0],{type:'bat'}));
      else{const r=rng(7+L.length);L.push({type:ty,x:lerp(.3,.7,r()),z:lerp(.25,1.75,r())});}});
    col.filter(o=>o.type==='mur').concat(bats.slice(1)).forEach(o=>L.push(Object.assign({},o,{deco:1})));return L;};
  // Deux flottes face à face (interception d'un pillard, D688) : la scène « Sol contre sol ».
  const zoneD={tank:[[.95,1.22],[.35,1.55]]};
  if(REEL.duel){
    SC.reel={tab:'Replay',title:REEL.titre||'Interception',seed:7,max:Math.max(1,REEL.salves.length),reel:1,lieu:REEL.lieu||'teide-ete',
      meteo:REEL.meteo||'',who:REEL.who||['Assaillant','Défenseur'],names:REEL.noms||['',''],
      tacA:['','','',{}],tacD:['','','',{}],cA:['tank'],cD:['tank'],
      A:placer('A',zone),D:placer('D',zoneD),front:{A:-.2,D:.2}};
  }else if(REEL.base){T.bat.n='Structure';
    SC.reel={tab:'Replay',title:REEL.titre||'Défense de la base',seed:5,max:Math.max(1,REEL.salves.length),base:1,reel:1,lieu:REEL.lieu||'teide-ete',
      meteo:REEL.meteo||'',who:REEL.who||["L'Essaim",'Votre base'],names:REEL.noms||['',''],
      tacA:['','','',{}],tacD:['','','',{}],cA:['tank'].concat(ordre).filter(t=>dans('A').includes(t)),cD:['tour','inf','tank','bat'].filter(t=>dans('D').includes(t)),
      A:placer('A',zoneBase),D:colonie,front:{A:.12,D:0}};
  }else SC.reel={tab:'Replay',title:REEL.titre||"Contre l'Essaim",seed:13,max:Math.max(1,REEL.salves.length),ess:1,reel:1,lieu:REEL.lieu||'teide-essaim',
    meteo:REEL.meteo||'',who:REEL.who||['Votre flotte',"L'Essaim"],names:REEL.noms||['',''],
    tacA:['','','',{}],tacD:['','','',{}],cA:['tank'],cD:ordre.filter(t=>dans('D').includes(t)),
    A:placer('A',zone),D:placer('D',zone),front:{A:-.12,D:-.35}};
}
const SYS={`,
);

// La santé et les tirs viennent du moteur ; seuls les mouvements sont calculés ici.
remplacer(
  'Hh=[U.map(()=>1)]',
  'Hh=[S.reel?padR(REEL.sante[0],U.length):U.map(()=>1)]',
);
remplacer(
  "    if(!U.some(u=>u.side==='D'&&!u.deco&&hp[u.i]>0)||",
  "    if(S.reel){if(k>=REEL.salves.length)break;}else if(!U.some(u=>u.side==='D'&&!u.deco&&hp[u.i]>0)||",
);
remplacer(
  '    P.push(np);\n',
  `    P.push(np);
    if(S.reel){Hh.push(padR(REEL.sante[k+1],U.length));DM.push(0);
      SH.push(REEL.salves[k].map(t=>({f:t.de,t:t.vers,hit:t.touche,d:t.degats,sh:0,st:.05+r()*.42,ty:U[t.de].type})));continue;}
`,
);

// Le résultat : le texte du jeu.
remplacer(
  "  if(S.base){\n    if(d<=.001){k='Base à 0 %'",
  "  if(S.reel){k=REEL.issue.k;h=REEL.issue.h;txt=REEL.issue.txt;\n  }else if(S.base){\n    if(d<=.001){k='Base à 0 %'",
);
// Le nom de la base vient du jeu.
remplacer(
  'const nm=si===1&&S.base?',
  'const nm=si===1&&S.base&&!S.reel?',
);
// « Rapport détaillé » ouvre le rapport du jeu (D608) : le cadre le demande au jeu, qui se ferme dessus.
// D1360 : « Continuer » d'abord, pour revenir au jeu sans chercher la croix.
// Intégré au rapport (?integre), il ne reste que « Revoir ».
remplacer(
  '<div class="btns"><button class="p" id="bRap">Rapport détaillé</button><button id="bRev">Revoir</button></div>',
  '<div class="btns">${INTEGRE?\'\':\'<button class="p" id="bFin">Continuer</button><button id="bRap">Rapport détaillé</button>\'}<button id="bRev"${INTEGRE?\' class="p"\':\'\'}>Revoir</button></div>',
);
remplacer(
  "document.getElementById('bRap').onclick=",
  "if(!INTEGRE)document.getElementById('bFin').onclick=()=>parent.postMessage({type:'fermer-replay'},location.origin);\n  if(!INTEGRE&&S.reel)document.getElementById('bRap').onclick=()=>parent.postMessage({type:'rapport-replay'},location.origin);\n  else if(!INTEGRE)document.getElementById('bRap').onclick=",
);

// Le lieu du combat : la ruche sur la carte de Teide (minicarte).
remplacer(
  "const S=SC[key];G={S};TER=makeTerrain(lieu,S);",
  "if(SC[key].reel&&REEL.position)lieu=Object.assign({},lieu,{centre:REEL.position.map(Math.round)});\n  const S=SC[key];G={S};TER=makeTerrain(lieu,S);",
);

// Pas d'onglets de démonstration ; un bouton pour fermer et revenir au jeu.
remplacer(
  'Object.keys(SC).forEach(k=>{const b=document.createElement',
  '(REEL?[]:Object.keys(SC)).forEach(k=>{const b=document.createElement',
);
remplacer(
  "resize();const h0=location.hash.slice(1);load(h0 in SC?h0:'sol');",
  `if(REEL)document.body.classList.add('reel');
if(REEL&&!INTEGRE){const x=document.createElement('button');x.className='sm';x.id='bX';x.title='Fermer';x.textContent='✕';
  const fermer=()=>parent.postMessage({type:'fermer-replay'},location.origin);x.onclick=fermer;document.querySelector('.ctl').appendChild(x);
  addEventListener('keydown',e=>{if(e.code==='Escape')fermer();});}
resize();const h0=location.hash.slice(1);load(REEL?'reel':(h0 in SC?h0:'sol'));`,
);
remplacer(
  '</style>',
  `/* Replay d'un vrai combat (D603) : pas de tactique ni de choix du lieu (pas encore dans le jeu). */
body.reel .tac{display:none}
body.reel .loc{pointer-events:none}
/* Les boutons (dont Fermer) restent au-dessus du résultat. */
body.reel .ctl{z-index:9}
/* Contre l'Essaim, pas de forces de sécurité (elles viennent pour les raids des joueurs), et l'état
   de la base au combat n'est pas son état réel : le résultat donne les dégâts que la base garde. */
body.reel .basebar.on{display:none}
</style>`,
);

// Les polices du jeu, servies avec le replay (pas de site extérieur).
html = html.replace(/<link rel="stylesheet" href="https:\/\/cdn\.jsdelivr\.net[^>]*>\n?/g, '');
if (html.includes('cdn.jsdelivr')) throw new Error('Une ressource extérieure reste dans le replay');
const POIDS = [300, 500, 600];
remplacer(
  '<style>',
  '<style>\n' +
    POIDS.map(
      (p) =>
        `@font-face{font-family:"Rajdhani";font-style:normal;font-weight:${p};font-display:swap;src:url(rajdhani-latin-${p}-normal.woff2) format("woff2")}`,
    ).join('\n'),
);

// Les scripts dans un fichier à part : la page garde la règle de sécurité du jeu (aucun script
// écrit dans la page ne s'exécute).
const scripts = [];
html = html.replace(/<script>([\s\S]*?)<\/script>\n?/g, (_, code) => {
  scripts.push(code);
  return '';
});
if (/<script(?! src)/.test(html)) throw new Error('Un script reste dans la page');
remplacer('</body>', '<script src="replay.js"></script>\n</body>');

mkdirSync(dossier, { recursive: true });
writeFileSync(sortie, html);
writeFileSync(resolve(dossier, 'replay.js'), scripts.join('\n'));
for (const p of POIDS) {
  const nom = `rajdhani-latin-${p}-normal.woff2`;
  copyFileSync(resolve(polices, nom), resolve(dossier, nom));
}
console.log(`Replay écrit : ${sortie} (${Math.round(html.length / 1024)} Ko)`);
