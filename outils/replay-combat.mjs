// Fabrique le replay de combat du jeu (D603) à partir de la maquette validée le 05/12/2026
// (maquettes/combat/combat_replay.html, hors du dépôt) : le même rendu, qui rejoue un vrai combat
// calculé par le moteur au lieu de ses combats de démonstration.
//
// Le jeu ouvre client/public/combat/replay.html#reel=<JSON> dans un cadre. Le JSON :
//   { titre, noms: [assaillant, défenseur], position: [x, y], base, unites: [{ camp: 'A'|'D', type }],
//     sante: [[...]], sante_base: [...], bouclier: [...]?, salves: [[{ de, vers, touche, degats }]], issue: { k, h, txt } }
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
  // D1445 : la carte autour de chaque terrain, pour un décor jusqu'aux bords de l'écran.
  const larges = JSON.parse(readFileSync(resolve(ici, 'decors-larges.json'), 'utf8'));
  const tous = [...gardes, ...autres].map((l) => ({ ...l, large: larges[l.id] }));
  if (tous.some((l) => !l.large)) throw new Error('Tour de terrain manquant : node outils/decor-replay.mjs --larges');
  html = html.slice(0, debut) + JSON.stringify(tous) + ';\n' + html.slice(fin);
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
// D1430 : ouvert par le jeu, il ne montre jamais les combats de démonstration de la maquette.
const DU_JEU=location.hash.startsWith('#reel=');
const REEL=(()=>{try{const h=location.hash;if(!h.startsWith('#reel='))return null;const R=JSON.parse(decodeURIComponent(h.slice(6)));
  const esc=v=>String(v==null?'':v).replace(/[&<>"']/g,c=>'&#'+c.charCodeAt(0)+';'),num=v=>{const n=Number(v);return Number.isFinite(n)?n:0;};
  const GENRES=['tank','gru','cra','beh','aig','spo','ruche','tour','bat','inf'];
  // Un genre inconnu prend un dessin voisin : il ne doit pas empêcher de revoir le combat (D1430).
  const unites=(R.unites||[]).map(u=>({camp:u.camp==='A'?'A':'D',type:GENRES.includes(u.type)?u.type:'gru'}));
  if(!unites.length)return null;
  const n=unites.length,ligne=s=>Array.from({length:n},(_,i)=>Math.min(1,Math.max(0,num(s&&s[i]))));
  const salves=(R.salves||[]).slice(0,30).map(s=>(s||[]).filter(t=>num(t.de)<n&&num(t.vers)<n).map(t=>({de:num(t.de)|0,vers:num(t.vers)|0,touche:!!t.touche,degats:num(t.degats)})));
  const sante=Array.from({length:salves.length+1},(_,k)=>ligne((R.sante||[])[k]));
  const is=R.issue||{},suite=v=>Array.isArray(v)?Array.from({length:salves.length+1},(_,k)=>Math.min(1,Math.max(0,num(v[Math.min(k,v.length-1)])))):null;
  return{santeBase:suite(R.sante_base),bouclier:suite(R.bouclier),base:R.base===true,duel:R.duel===true,titre:esc(R.titre),noms:[esc((R.noms||[])[0]),esc((R.noms||[])[1])],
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
  const ordre=['gru','cra','beh','aig','spo','ruche'],dans=c=>REEL.unites.filter(u=>u.camp===c).map(u=>u.type);
  const zone={tank:[[-1.35,-1.0],[.35,1.55]],gru:[[.35,.95],[.2,1.8]],cra:[[.7,1.1],[.5,1.7]],beh:[[.85,1.1],[.7,1.2]],aig:[[.5,.68],[.85,1.75]],spo:[[.98,1.12],[.85,1.75]]};
  // Contre la base, l'Essaim arrive par la gauche, comme l'assaillant de « Sol contre base ».
  const zoneBase={gru:[[-1.05,-.6],[.2,1.7]],cra:[[-1.3,-1.0],[.4,1.5]],beh:[[-1.3,-1.05],[.4,1.5]]};
  const placer=(c,zones)=>()=>{const r=rng(99),L=[],types=dans(c),n={};types.forEach(t=>n[t]=(n[t]||0)+1);const vu={};
    types.forEach(t=>{const i=vu[t]=(vu[t]||0)+1;if(t==='ruche'){L.push({type:t,x:.88,z:1.3});return;}
      const [xr,zr]=zones[t]||zones.tank||zones.gru;L.push({type:t,x:lerp(xr[0],xr[1],r()),z:lerp(zr[0],zr[1],(i-.5)/n[t])});});return L;};
  // La colonie de la vue Surface (D1455) : les tourelles du moteur sont sur son anneau. Dans un raid (D685), les gardes (infanterie) et les flottes garées se tiennent devant le dôme.
  const colonie=()=>{const col=colony(0),nt=dans('D').filter(x=>x==='tour').length,bats=col.filter(o=>o.type==='bat'),L=[];let t=0;
    dans('D').forEach(ty=>{if(ty==='tour'){L.push({type:'tour',...placeTour(t++,nt)});}
      else if(ty==='bat')L.push(Object.assign({},bats[0],{type:'bat'}));
      else{const r=rng(7+L.length);L.push({type:ty,x:lerp(.02,.2,r()),z:lerp(.2,1.5,r())});}});
    return L;};
  // Deux flottes face à face (interception d'un pillard, D688) : la scène « Sol contre sol ».
  const zoneD={tank:[[.95,1.22],[.35,1.55]]};
  if(REEL.duel){
    SC.reel={tab:'Replay',title:REEL.titre||'Interception',seed:7,max:Math.max(1,REEL.salves.length),reel:1,lieu:REEL.lieu||'teide-ete',
      meteo:REEL.meteo||'',who:REEL.who||['Assaillant','Défenseur'],names:REEL.noms||['',''],
      tacA:['','','',{}],tacD:['','','',{}],cA:['tank'],cD:['tank'].concat(ordre).filter(t=>dans('D').includes(t)),
      A:placer('A',zone),D:placer('D',zoneD),front:{A:-.2,D:.2}};
  }else if(REEL.base){T.bat.n='Base';
    SC.reel={tab:'Replay',title:REEL.titre||'Défense de la base',seed:5,max:Math.max(1,REEL.salves.length),base:1,reel:1,lieu:REEL.lieu||'teide-ete',
      meteo:REEL.meteo||'',who:REEL.who||["L'Essaim",'Ta base'],names:REEL.noms||['',''],
      tacA:['','','',{}],tacD:['','','',{}],cA:['tank'].concat(ordre).filter(t=>dans('A').includes(t)),cD:(REEL.bouclier?['bou']:[]).concat(['bat','inf','tank'].filter(t=>dans('D').includes(t))),
      A:placer('A',zoneBase),D:colonie,front:{A:.12,D:0}};
  }else SC.reel={tab:'Replay',title:REEL.titre||"Contre l'Essaim",seed:13,max:Math.max(1,REEL.salves.length),ess:1,reel:1,lieu:REEL.lieu||'teide-essaim',
    meteo:REEL.meteo||'',who:REEL.who||['Ta flotte',"L'Essaim"],names:REEL.noms||['',''],
    tacA:['','','',{}],tacD:['','','',{}],cA:['tank'],cD:ordre.filter(t=>dans('D').includes(t)),
    A:placer('A',zone),D:placer('D',zone),front:{A:-.12,D:-.35}};
}
const SYS={`,
);

// D1430 : les tourelles d'une couvée, l'Aiguillon (un dard qui se dresse) et le Sporuleur (un sac de spores).
remplacer(
  "  ruche:{n:'Ruche',st:1,pw:0,ar:.2}\n};",
  "  ruche:{n:'Ruche',st:1,pw:0,ar:.2}, aig:{n:'Aiguillons',st:1,pw:.42,ar:.35}, spo:{n:'Sporuleurs',st:1,pw:.42,ar:.35}\n};",
);
remplacer(
  'function drawStruct(g,o,hpv,time){\n',
  `function drawCouvee(g,o,hpv,time){const y0=H(o.x,o.z),mc=MUC[lieu.id]||[200,90,200],p=proj(o.x,y0,o.z),s=p[2],dead=hpv<=0,x=p[0],y=p[1];
  if(dead){g.fillStyle='rgba(20,16,16,.5)';g.beginPath();g.ellipse(x,y,s*.03,s*.01,0,0,7);g.fill();return;}
  const a=hpv<.5?.78+.22*Math.sin(time*14+o.ph):1,cl=mix(mc,[255,255,255],.35),bal=Math.sin(time*1.6+o.ph)*s*.004;
  g.fillStyle=col(mc,.3*a);g.strokeStyle=col(cl,.9*a);g.lineWidth=Math.max(1,s*.003);
  g.beginPath();g.ellipse(x,y,s*.026,s*.01,0,0,7);g.fill();g.stroke();
  if(o.type==='aig'){g.beginPath();g.moveTo(x-s*.013,y);g.quadraticCurveTo(x-s*.016,y-s*.05,x-s*.03+bal,y-s*.085);g.quadraticCurveTo(x+s*.012,y-s*.055,x+s*.013,y);g.closePath();g.fill();g.stroke();}
  else{const h=y-s*.052;g.beginPath();g.moveTo(x,y);g.quadraticCurveTo(x+s*.006,y-s*.02,x+bal,h+s*.018);g.stroke();
    g.beginPath();g.ellipse(x+bal,h,s*.021,s*.024,0,0,7);g.fill();g.stroke();
    g.fillStyle=col(cl,.8*a);for(let i=0;i<4;i++){const q=(time*.25+i*.25+o.ph)%1;g.globalAlpha=1-q;g.beginPath();g.arc(x+bal+Math.sin(i*2.1+q*3)*s*.018,h-s*(.02+q*.05),Math.max(1,s*.003),0,7);g.fill();}g.globalAlpha=1;}}
function drawStruct(g,o,hpv,time){
  if(o.type==='aig'||o.type==='spo')return drawCouvee(g,o,hpv,time);
`,
);
remplacer(
  "    if(type==='ruche'){for(let i=0;i<4;i++)",
  `    if(type==='aig'){g.beginPath();g.moveTo(-10,24);g.quadraticCurveTo(-12,-6,-20,-26);g.quadraticCurveTo(10,-10,12,24);g.closePath();g.fill();g.stroke();}
    if(type==='spo'){g.beginPath();g.moveTo(0,26);g.lineTo(0,8);g.stroke();g.beginPath();g.ellipse(0,-6,15,17,0,0,7);g.fill();g.stroke();}
    if(type==='ruche'){for(let i=0;i<4;i++)`,
);

// La santé et les tirs viennent du moteur ; seuls les mouvements sont calculés ici.
remplacer(
  'Hh=[U.map(()=>1)]',
  'Hh=[S.reel?santeReel(0,U):U.map(()=>1)]',
);
remplacer('DM=[dome?1:0]', 'DM=[S.reel?(REEL.bouclier?REEL.bouclier[0]:0):dome?1:0]');

// D1445 (Preda, 21/12 : « la structure et les tourelles ne font qu'un […], seul le bouclier peut être dissocié de la
// base et est visé en premier ») : tourelles, murs et bâtiments ont une seule santé, celle de la base ; le dôme est à part.
remplacer(
  'const SYS={\n',
  `function santeReel(k,U){const h=padR(REEL.sante[k],U.length);return REEL.base&&REEL.santeBase?h.map((v,i)=>U[i].side==='D'&&U[i].st?REEL.santeBase[k]:v):h;}
const SYS={
`,
);
remplacer("sa:{n:'Sol-air',", "bou:{n:'Bouclier',st:1,pw:0,ar:0}, sa:{n:'Sol-air',");
remplacer(
  'function catPct(side,cat,hp){',
  "function catPct(side,cat,hp){if(cat==='bou'){const k=G.H.indexOf(hp);return G.DM[k<0?0:k]||0;}",
);
remplacer("    if(type==='tour'){g.fillRect(-5", `    if(type==='bou'){g.strokeStyle='rgb(120,220,255)';g.fillStyle='rgba(120,220,255,.25)';g.beginPath();g.arc(0,16,25,Math.PI,0);g.closePath();g.fill();g.stroke();g.lineWidth=2;g.beginPath();g.ellipse(0,16,25,8,0,Math.PI,0);g.moveTo(-13,-5);g.lineTo(0,8);g.lineTo(13,-5);g.stroke();}
    if(type==='tour'){g.fillRect(-5`);
remplacer("c=RGB.D,a=o.deco?.3:1;", "c=RGB.D,a=o.corps?.62:o.deco?.3:1;");
remplacer("}else if(hpv<.5)a*=.78+.22*Math.sin(time*14+o.ph);\n  if(o.type==='mur')", "}else if(hpv<.3)a*=.85+.15*Math.sin(time*9+o.ph);\n  if(o.type==='mur')");
remplacer("if(dead&&o.type==='bat'){", "if(dead&&o.type==='bat'&&!o.deco){");
remplacer('wv=.25+.2*Math.sin(time*1.5-i*.8)', 'wv=.42+.22*Math.sin(time*1.5-i*.8)');
remplacer('if(S.base&&lieu.dome)drawShield(', 'if(S.base&&(lieu.dome||S.reel&&REEL.bouclier))drawShield(');
// Chaque coup s'écrase sur le dôme, quel que soit le tireur ; le dôme qui tombe éclate une fois.
remplacer("      if(T[s.ty].melee){if(p>ts+.05", "      if(s.sh&&s.hit&&p>te)hits.push({p:B,q:(p-te)/.2});\n      if(T[s.ty].melee){if(p>ts+.05");
remplacer('}else if(s.sh)hits.push({p:B,q:(p-te)/.2});', '}');
remplacer(
  '  // effets\n',
  `  if(S.reel&&REEL.bouclier&&!pre){if(dmNow>0)G.tombe=null;else if(G.DM[0]>0){if(!G.tombe){G.tombe=time;if(!finished){SHAKE=Math.min(10,SHAKE+6);SON('explosion');}}
    const q=(time-G.tombe)/.9;if(q<1&&!finished)drawEclat(g,q);}}
  // effets
`,
);
remplacer(
  'const IMG={};',
  `function drawEclat(g,q){const y0=H(BC.x,BC.z),c=[170,235,255];for(let i=0;i<150;i++){const la=(i*.618%1)*1.45,lo=i*2.4,R=.66*(1+q*.35),p=proj(BC.x+R*Math.cos(la)*Math.cos(lo),y0+R*.42*Math.sin(la)-q*q*.12,BC.z+R*Math.cos(la)*Math.sin(lo)),s=p[2]*.0085*(1-q*.6)*(.5+(i*.37%1));
    g.fillStyle=col(c,.55*(1-q)*(1-q));g.beginPath();g.moveTo(p[0],p[1]-s);g.lineTo(p[0]+s*.8,p[1]+s*.5);g.lineTo(p[0]-s*.7,p[1]+s*.6);g.closePath();g.fill();}
  ring(g,BC.x,y0,BC.z,.66*(1+q*.6),c,1-q);}
const IMG={};`,
);

// D1445 (Preda : « qu'on ne voie pas la fin du décor sur les côtés, qu'il prenne toute la place à gauche, à droite et en
// bas, pas le haut ») : plus de plateau ovale. Le terrain du combat se fond dans la vraie carte autour de lui
// (outils/decors-larges.json) et va jusqu'aux bords ; au loin, le sol s'arrondit et fait son propre horizon.
remplacer('return{H,W,C:d.cc,gx,gz,avg,L};\n}', `const T0={H,W,C:d.cc,gx,gz,avg,L,x0:X0,x1:X1,z0:Z0,z1:Z1};if(!L.large)return T0;
  const B=L.large,e=DEC[L.id+'+']||(DEC[L.id+'+']=decode(B));
  T0.tour=Object.assign({},B,{H:e.hh.map(v=>Math.min(.42,(v-ref)*.62)),W:e.ww,C:e.cc});return T0;
}
const BORD=.35;
// Part du terrain fin (1) contre la carte autour (0).
function part(x,z){return TER.tour?ss(0,BORD,Math.min(x-X0,X1-x,z-Z0,Z1-z)):1;}
function lire(t,A,x,z,n,c){const fx=Math.min(t.gx-1.001,Math.max(0,(x-t.x0)/(t.x1-t.x0)*(t.gx-1))),fz=Math.min(t.gz-1.001,Math.max(0,(z-t.z0)/(t.z1-t.z0)*(t.gz-1))),i=fx|0,j=fz|0,u=fx-i,v=fz-j,g=t.gx;
  return(A[(j*g+i)*n+c]*(1-u)+A[(j*g+i+1)*n+c]*u)*(1-v)+(A[((j+1)*g+i)*n+c]*(1-u)+A[((j+1)*g+i+1)*n+c]*u)*v;}`);
remplacer('function gridAt(A,x,z){', `function sol(x,z){const w=part(x,z);return w>=1?gridAt(TER.H,x,z):w<=0?lire(TER.tour,TER.tour.H,x,z,1,0):lerp(lire(TER.tour,TER.tour.H,x,z,1,0),gridAt(TER.H,x,z),w);}
function gridAt(A,x,z){`);
remplacer('function colAt(x,z){', `function colAt(x,z){const w=part(x,z);if(w>=1)return colFin(x,z);const t=TER.tour,c=[0,1,2].map(k=>lire(t,t.C,x,z,3,k));return w<=0?c:mix(c,colFin(x,z),w);}
function colFin(x,z){if(TER.tour)return[0,1,2].map(k=>lire(TER,TER.C,x,z,3,k));`);
remplacer('function wetAt(x,z){', `function wetAt(x,z){return part(x,z)<.5?lire(TER.tour,TER.tour.W,x,z,1,0)>.5:wetFin(x,z);}
function wetFin(x,z){`);
remplacer('function mask(x,z){', `const LOIN=1.75,COURBE=.22,FIN=2.75;
function mask(x,z){if(TER&&TER.tour)return{e:0,m:ss(FIN,2.3,z)};`);
remplacer('const {m}=mask(x,z);let y=gridAt(TER.H,x,z)*m-(1-m)*.34;', 'let y;if(TER.tour){y=sol(x,z);if(z>LOIN)y-=COURBE*(z-LOIN)**2;}else{const {m}=mask(x,z);y=gridAt(TER.H,x,z)*m-(1-m)*.34;}');
{
  // Le dessin du terrain : du plus près au plus loin, ce que cache une crête ne se dessine pas.
  const debut = html.indexOf('  for(let z=Z1;z>=Z0;z-=dz){let prev=null;');
  const fin = html.indexOf('  // grille de chantier sous la colonie');
  if (debut < 0 || fin < debut) throw new Error('Dessin du terrain introuvable');
  html =
    html.slice(0, debut) +
    `  const crete=new Float32Array(Math.ceil(W+2*MARGE)+2).fill(1e9),ligne=new Float32Array(crete.length);
  for(let z=-1.35,pas;z<FIN;z+=pas){
    const s0=proj(0,0,z)[2],ex=Math.max(dx*.7,1.7/s0),lx=Math.min(6.25,(W/2+MARGE)/s0*1.14);pas=Math.max(dz*.55,Math.min(dz,3.6/s0));
    if(proj(0,.42,z)[1]>Hc+MARGE)continue;
    ligne.set(crete);const loin=ss(FIN,2.3,z),fog=.3+.7*ss(2.7,.7,z);
    for(let x=-Math.ceil(lx/ex)*ex;x<=lx;x+=ex){
      const hc=H(x,z),p=proj(x,hc,z);if(p[0]<-MARGE||p[0]>W+MARGE||p[1]>Hc+MARGE)continue;
      const k=(p[0]+MARGE)|0,cache=p[1]>crete[k]+1.5;if(p[1]<ligne[k]){ligne[k]=p[1];if(k)ligne[k-1]=Math.min(ligne[k-1],p[1]);ligne[k+1]=Math.min(ligne[k+1],p[1]);}
      if(cache)continue;
      let c=colAt(x,z);const wet=wetAt(x,z),hg=H(x-.015,z),hd=H(x+.015,z),hh=H(x,z+.015),hb=H(x,z-.015);
      const sl=(hg-hd)*14+(hh-hb)*7,cv=(4*hc-hg-hd-hh-hb)*160;
      let b=.74+sl+Math.min(.6,Math.max(0,cv)*.9)-Math.min(.3,Math.max(0,-cv)*.35);
      {const gy=(c[0]+c[1]+c[2])/3;c=c.map(v=>(gy+(v-gy)*1.45)*1.25+12);}
      if(wet){c=mix(c,[90,175,235],.25);b=.5+.35*Math.sin(x*55+z*9)**2;}
      // Les couleurs des camps restent autour du combat : au-delà, la carte garde les siennes.
      const t=(x+1.62)/3.24,camp=.28*ss(3,1.6,Math.abs(x));c=mix(c,[70,170,255],camp*ss(.36,0,t));c=mix(c,[255,70,85],camp*ss(.64,1,t));
      if(S.ess){const dd=Math.hypot(x-.88,(z-1.3)*.85),mk=ss(.95,.15,dd)*(.55+.45*Math.sin(x*23+Math.sin(z*17)*2)**2);c=mix(c,(MUC[lieu.id]||[220,80,160]).map(v=>v*1.3),mk*.8);b+=mk*.25;}
      l.fillStyle=col(c,Math.min(1,Math.max(.12,b))*loin*fog*dim);
      l.fillRect(p[0],p[1],Math.max(1,ex*p[2]*.62),Math.max(1,p[2]*.0021));
      if(wet&&loin>.9&&((x*131+z*71)%1+1)%1<.035)WATER.push([x,hc,z]);
    }
    crete.set(ligne);}
` +
    html.slice(fin);
}
// Le décor déborde de l'écran : le léger mouvement de caméra ne découvre jamais son bord.
remplacer("c=document.createElement('canvas');c.width=W*DPR;c.height=Hc*DPR;const g=c.getContext('2d');g.setTransform(DPR,0,0,DPR,0,0);\n  const av=", "c=document.createElement('canvas');c.width=(W+2*MARGE)*DPR;c.height=(Hc+2*MARGE)*DPR;const g=c.getContext('2d');g.setTransform(DPR,0,0,DPR,MARGE*DPR,MARGE*DPR);\n  const av=");
remplacer('function renderBG(){', 'const MARGE=24;\nfunction renderBG(){');
remplacer("g.fillStyle=sky;g.fillRect(0,0,W,Hc);", "g.fillStyle=sky;g.fillRect(-MARGE,-MARGE,W+2*MARGE,Hc+2*MARGE);");
remplacer("hz.addColorStop(1,col(av,0));g.fillStyle=hz;g.fillRect(0,0,W,Hc);", "hz.addColorStop(1,col(av,0));g.fillStyle=hz;g.fillRect(-MARGE,-MARGE,W+2*MARGE,Hc+2*MARGE);");
remplacer("const l=L.getContext('2d');l.setTransform(DPR,0,0,DPR,0,0);", "const l=L.getContext('2d');l.setTransform(DPR,0,0,DPR,MARGE*DPR,MARGE*DPR);");
remplacer('  g.drawImage(L,0,0,W,Hc);\n', '  const poser=()=>g.drawImage(L,-MARGE,-MARGE,W+2*MARGE,Hc+2*MARGE);poser();\n');
remplacer("g.globalAlpha=.55;g.drawImage(L,0,0,W,Hc);", 'g.globalAlpha=.55;poser();');
remplacer("g.globalAlpha=.35;g.drawImage(L,0,0,W,Hc);", 'g.globalAlpha=.35;poser();');
remplacer('if(bg)g.drawImage(bg,0,0,W,Hc);', 'if(bg)g.drawImage(bg,-MARGE,-MARGE,W+2*MARGE,Hc+2*MARGE);');
// Téléphone debout : la base et l'assaillant tiennent tous deux dans la largeur.
remplacer('F=port?W*1.15:', 'F=port?W*.8:');
// La poussière du lieu aussi va d'un bord à l'autre.
remplacer("amb.push({x:lerp(-1.8,1.8,r())", "amb.push({x:lerp(-3,3,r())");
remplacer('if(q.x>1.9)q.x=-1.9;', 'if(q.x>3)q.x=-3;');
remplacer(
  "    if(!U.some(u=>u.side==='D'&&!u.deco&&hp[u.i]>0)||",
  "    if(S.reel){if(k>=REEL.salves.length)break;}else if(!U.some(u=>u.side==='D'&&!u.deco&&hp[u.i]>0)||",
);
remplacer(
  '    P.push(np);\n',
  `    P.push(np);
    if(S.reel){Hh.push(santeReel(k+1,U));DM.push(REEL.bouclier?REEL.bouclier[k+1]:0);
      // Tant qu'il reste du bouclier, c'est lui que prennent les coups portés à la base (D1445).
      SH.push(REEL.salves[k].map(t=>({f:t.de,t:t.vers,hit:t.touche,d:t.degats,sh:S.base&&DM[k]>0&&U[t.vers].side==='D'&&U[t.vers].st?1:0,st:.05+r()*.42,ty:U[t.de].type})));
      // Tout le lot tire (D1455) : deux tirs de plus, muets, tant que l'image reste lisible.
      {const s=SH[k],n=s.length;if(GL3)for(let q=0;q<n&&s.length<150;q++)if(LOT[s[q].ty])for(let j=0;j<2;j++)s.push({...s[q],st:.05+r()*.42,tire:1,muet:1});}continue;}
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
  '(DU_JEU?[]:Object.keys(SC)).forEach(k=>{const b=document.createElement',
);
remplacer(
  "resize();const h0=location.hash.slice(1);load(h0 in SC?h0:'sol');",
  `if(REEL)document.body.classList.add('reel');
if(DU_JEU&&!INTEGRE){const x=document.createElement('button');x.className='sm';x.id='bX';x.title='Fermer';x.textContent='✕';
  const fermer=()=>parent.postMessage({type:'fermer-replay'},location.origin);x.onclick=fermer;document.querySelector('.ctl').appendChild(x);
  addEventListener('keydown',e=>{if(e.code==='Escape')fermer();});}
// D1430 : un combat illisible le dit, au lieu de montrer la démonstration.
if(DU_JEU&&!REEL){frame=()=>{};document.body.classList.add('illisible');const m=document.createElement('p');m.className='illisible';m.textContent='Ce combat ne peut pas être rejoué.';document.body.appendChild(m);}
else{resize();const h0=location.hash.slice(1);load(REEL?'reel':(h0 in SC?h0:'sol'));}
`,
);
remplacer(
  '</style>',
  `/* Replay d'un vrai combat (D603) : pas de tactique ni de choix du lieu (pas encore dans le jeu). */
body.reel .tac{display:none}
body.illisible>:not(p){visibility:hidden}
body.illisible #bX{visibility:visible}
p.illisible{position:fixed;inset:0;display:grid;place-items:center;margin:0;font-size:20px}
body.reel .loc{pointer-events:none}
/* Les boutons (dont Fermer) restent au-dessus du résultat. */
body.reel .ctl{z-index:9}
/* Contre l'Essaim, pas de forces de sécurité (elles viennent pour les raids des joueurs), et l'état
   de la base au combat n'est pas son état réel : le résultat donne les dégâts que la base garde. */
body.reel .basebar.on{display:none}
/* D1445 : le décor va jusqu'aux bords ; les coins ne s'assombrissent plus que sous les textes. */
body.reel .vign{background:radial-gradient(ellipse 34% 30% at 0 100%,rgba(0,0,0,.6),transparent),radial-gradient(ellipse 22% 24% at 50% 100%,rgba(0,0,0,.45),transparent)}
body.reel .frame{display:none}
body.reel .lab img{width:clamp(18px,3.2vh,36px);height:clamp(18px,3.2vh,36px)}
body.reel .row[data-c="bou"] .lab{color:#9fe8ff;border-color:rgba(120,220,255,.6)}
body.reel .row[data-c="bou"] .val i{background:linear-gradient(270deg,rgba(40,150,200,.95),rgba(90,205,245,.72))}
</style>`,
);

// D1453 (Preda, 21/12 : « il faudrait que tu améliores la qualité graphique ») : le sol, les unités, la base et le dôme en
// volume, éclairés (outils/replay-rendu.js) ; le dessin en points reste pour les PC sans carte graphique ou trop lents.
// D1455 : le bouclier de la vue Surface, repris de sa source ; on lui donne l'usure et les impacts du combat, au lieu de ceux
// de ses planches d'images (état 13, la coque au repos fissurée, devient l'état du combat).
const coque = (() => {
  const page = readFileSync(resolve(ici, '../../maquettes/audit-ui/v4/sources/bouclier_rendu.html'), 'utf8').replace(/\r\n/g, '\n');
  let s = page.match(/const FS = `([\s\S]*?)`;/)[1].replace('${EL.toFixed(2)}', '27.00');
  for (const [a, b] of [
    ['uniform vec3 uSeed[64];', 'uniform vec3 uSeed[64]; uniform vec3 IMP; uniform float uUsure; uniform vec4 uTir[5];'],
    ['const vec3 IMP=normalize(vec3(0.62,0.42,0.66));\n', ''],
    ['if(uEtat==13){ D=0.5; nh=0; }', 'if(uEtat==13){ D=uUsure; nh=5; }'],
    ['float dI=acos(clamp(dot(n,dirAL(AZ[j],LA[j])),-1.,1.));\n', 'float dI=acos(clamp(dot(n,uEtat==13?uTir[i].xyz:dirAL(AZ[j],LA[j])),-1.,1.));\n'],
    ['if(uEtat==5&&i==0) lp=0.6+uPh*(47./24.)/0.45;', 'if(uEtat==13) lp=uTir[i].w;'],
    ['D=0.9; nh=2; OF=float[5](-1.,0.02,2.,2.,2.); L=0.2;', 'D=0.9; nh=0;'],
    ['oCol=vec4(acc.a>0.?acc.rgb/acc.a:vec3(0.),acc.a);', 'oCol=acc;'],
  ]) {
    if (s.split(a).length !== 2) throw new Error('bouclier : ' + a);
    s = s.replace(a, () => b);
  }
  return s;
})();
remplacer('/* ================== lecture ================== */', readFileSync(resolve(ici, 'replay-rendu.js'), 'utf8').replace(/\r\n/g, '\n').replace('__BOUCLIER__', () => coque) + '\n/* ================== lecture ================== */');
remplacer(
  '  // terrain en lignes de points\n',
  '  if(GL3&&S.reel){WATER=[];return null;}\n  // terrain en lignes de points\n',
);
remplacer('resize();const h0=location.hash.slice(1);load(REEL', 'GL3=REEL?rendu3D():null;resize();const h0=location.hash.slice(1);load(REEL');
remplacer('  items.forEach(it=>{if(it.u.st||S.space)return;const gy', '  if(!GL3)items.forEach(it=>{if(it.u.st||S.space)return;const gy');
remplacer('    drawTubes(g,hpNow);}', '    if(!GL3)drawTubes(g,hpNow);}');
remplacer(
  'if(u.st){drawStruct(g,u,hv,time);if(dead',
  `if(u.st){if(!GL3)drawStruct(g,u,hv,time);else if(u.type==='ruche'){const q=proj(u.x,H(u.x,u.z)+.24,u.z);g.font='600 '+Math.max(10,q[2]*.018)+'px Rajdhani,sans-serif';g.textAlign='center';
        g.fillStyle=col(mix(sideCol('D'),[255,255,255],.4),.95);g.fillText(dead?'RUCHE DÉTRUITE':'RUCHE · '+Math.round(hv*100)+' %',q[0],q[1]);}if(dead`,
);
remplacer(
  "g.globalCompositeOperation='source-over';drawUnit(g,u.type,pp[0],pp[1],T[u.type].sz*pp[2],c,face,dead,appear,true);g.globalCompositeOperation='lighter';",
  "if(!GL3){g.globalCompositeOperation='source-over';if(S.reel&&!u.air){const L=lot(u),n=debout(L.length,hv);L.map((q,j)=>({q,j})).sort((a,b)=>b.q.z-a.q.z).forEach(({q,j})=>{const x=it.x+q.x,z=it.z+q.z,m=proj(x,H(x,z),z);drawUnit(g,u.type,m[0],m[1],T[u.type].sz*m[2]*(L.length>1?.8:1),c,face,j>=n,appear,true);});}else drawUnit(g,u.type,pp[0],pp[1],T[u.type].sz*pp[2],c,face,dead,appear,true);g.globalCompositeOperation='lighter';}",
);
remplacer(
  '  // tirs\n  const hits=[];',
  '  if(GL3)objets3D(g,items,hpNow,{time,appear,mv:pre?0:mv,dm:S.base&&REEL.bouclier?dmNow:0,coups:G.coups||[],tombe:finished?0:G.tombe});\n  // tirs\n  const hits=[];',
);
remplacer('drawShield(g,dmNow,time,hits);\n', '{if(GL3)G.coups=hits;else drawShield(g,dmNow,time,hits);}\n');
// La base de la vue Surface aussi dans le dessin en points ; ses tourelles et ses murs ne se dessinent plus à part.
remplacer('  items.forEach(it=>{\n    const u=it.u,hv=hpNow[it.i],dead=hv<=0;\n', `  if(S.reel&&S.base&&!GL3){const b=G.U.find(u=>u.type==='bat');baseImage(g,b?hpNow[b.i]:1,appear);}
  items.forEach(it=>{
    const u=it.u,hv=hpNow[it.i],dead=hv<=0;
    if(S.reel&&S.base&&u.st){if(hv<.6&&Math.random()<(.6-hv)*.06*speed){const a=Math.random()*6.28,d=Math.random()*RB*.8;smoke(BC.x+Math.cos(a)*d,H(BC.x,BC.z)+.09,BC.z+Math.sin(a)*d);}return;}
`);
remplacer("else ring(g,it.x,gy,it.z,u.type==='tank'?.07:.035,dead?GRAY:c,.6*appear);", "else if(!GL3)ring(g,it.x,gy,it.z,u.type==='tank'?.07:.035,dead?GRAY:c,.6*appear);");
remplacer("if(!u.air&&!dead&&u.type!=='gru'){const pr", "if(!GL3&&!u.air&&!dead&&u.type!=='gru'){const pr");
// Les tirs partent d'un membre du lot et touchent un membre du lot ; sur la base, un point de l'anneau ou du dôme.
remplacer('const pos=i=>{const it=items.find(o=>o.i===i),u=G.U[i],gy=H(it.x,it.z);', `const pos=(i,h=0,but)=>{const it=items.find(o=>o.i===i),u=G.U[i],gy=H(it.x,it.z);
      if(S.reel&&S.base&&u.st){if(!but)return[it.x,H(BC.x,BC.z)+(u.type==='tour'?.13:.3),it.z];const a=Math.PI+(h*7.3%1-.5)*2.6,d=RB*(.45+.5*(h*13.7%1));return[BC.x+Math.cos(a)*d,H(BC.x,BC.z)+.12+(RB*.9-d)*.45,BC.z+Math.sin(a)*d];}
      if(GL3&&S.reel){const q=membre(u,hpNow[i],h),x=it.x+q.x,z=it.z+q.z;return[x,H(x,z)+T[u.type].sz*.6,z];}`);
remplacer('const A=pos(s.f);let B=pos(s.t);', 'const A=pos(s.f,s.st);let B=pos(s.t,s.st*1.7+.01,1);');
remplacer("l=Math.hypot(dx,Math.max(.1,dy),dz);B=[BC.x+dx/l*.66,yC+Math.max(.1,dy)/l*.66*.42,BC.z+dz/l*.66];}", "l0=Math.hypot(dx,dz)||1,la=.12+(s.st*31.7%1)*.75,az=Math.atan2(dz/l0,dx/l0)+((s.st*17.3%1)-.5)*.9,R=S.reel?RB*1.07:.66,n=[Math.cos(la)*Math.cos(az),Math.sin(la),Math.cos(la)*Math.sin(az)];s.n=[n[0],n[1],-n[2]];B=[BC.x+n[0]*R,yC+n[1]*R*(S.reel?1:.42),BC.z+n[2]*R];}");
remplacer('hits.push({p:B,q:(p-te)/.2});', 'hits.push({p:B,n:s.n,q:(p-te)/.2});');
remplacer('if(q<1&&!finished)drawEclat(g,q);}}', 'if(q<1&&!finished&&!GL3)drawEclat(g,q);}}');
remplacer('const BC={x:.78,z:.97};', "const BC=location.hash.startsWith('#reel=')?{x:.72,z:.84}:{x:.78,z:.97};");
remplacer('s.done=0;s.tire=0;', 's.done=0;s.tire=s.muet||0;');
// Le replat sous la colonie : rond, et raccordé en pente douce au relief.
remplacer('((x-BC.x)/.64)**2+((z-BC.z)/.8)**2,f=ss(1.05,.7,e)', '((x-BC.x)/.64)**2+((z-BC.z)/(S.reel?.64:.8))**2,f=S.reel?ss(2.3,.62,e):ss(1.05,.7,e)');
remplacer('const y0=H(BC.x,BC.z),R=.66,a=.35+.65*lvl;', 'const y0=H(BC.x,BC.z),R=G.S.reel?RB*1.07:.66,a=.35+.65*lvl;');
remplacer('RYF=.42,P=(la,lo)', 'RYF=G.S.reel?.95:.42,P=(la,lo)');
// Tirs : un trait plus net dans une lueur large.
remplacer(
  'g.strokeStyle=col(C,.28);g.lineWidth=big?7:4;g.stroke();g.strokeStyle=col(C,1);g.lineWidth=big?2.4:1.3;g.stroke();g.lineWidth=1;',
  "g.lineCap='round';[[big?22:13,C,.10],[big?8:5,C,.30],[big?2.6:1.7,mix(C,[255,255,255],.75),1]].forEach(([e,c,al])=>{g.strokeStyle=col(c,al);g.lineWidth=e;g.stroke();});g.lineWidth=1;g.lineCap='butt';",
);
// Explosions : le sol s'éclaire, les étincelles filent, la fumée monte en volutes.
remplacer(
  "if(q.k==='f'){const pp=proj(q.x,q.y,q.z),r=pp[2]*(q.big?.07:.035)*(.5+u);",
  "if(q.k==='f'){const pp=proj(q.x,q.y,q.z),r=pp[2]*(q.big?.10:.05)*(.45+u),R=r*2.8,ls=g.createRadialGradient(pp[0],pp[1],0,pp[0],pp[1],R);ls.addColorStop(0,col([255,150,60],.34*(1-u)));ls.addColorStop(1,'rgba(0,0,0,0)');g.fillStyle=ls;g.beginPath();g.ellipse(pp[0],pp[1]+r*.25,R,R*.42,0,0,7);g.fill();",
);
remplacer(
  'g.fillStyle=col([255,200,120],1-u);g.fillRect(pp[0],pp[1],2,2);}',
  'const t2=Math.max(0,q.t-.05),p2=proj(q.x+q.vx*t2,q.y+q.vy*t2-.4*t2*t2,q.z+q.vz*t2);g.strokeStyle=col(mix([255,240,200],[255,110,30],u),1-u);g.lineWidth=1.8*(1-u*.6);g.beginPath();g.moveTo(p2[0],p2[1]);g.lineTo(pp[0],pp[1]);g.stroke();g.lineWidth=1;}',
);
remplacer(
  'const u=q.t/q.life;g.fillStyle=q.dark?',
  'const u=q.t/q.life,R=r*2.1;g.globalAlpha=.85*(1-u)*Math.min(1,u*8);g.drawImage(volute(q.x*997|0),pp[0]-R,pp[1]-R,R*2,R*2);g.globalAlpha=1;return;g.fillStyle=q.dark?',
);

// D1457 (Preda, 21/12 : « pas digne d'un jeu triple A ») : la vraie carte du lieu sur son relief, des unités sculptées, des
// explosions en volume et une caméra qui bouge.
remplacer("const CAM={y:1.1,z:-1.3,a:.55};", "const CAM={x:0,y:1.1,z:-1.3,a:.55};");
remplacer("function proj(x,y,z){const Y=y-CAM.y", "function proj(x,y,z){x-=CAM.x;const Y=y-CAM.y");
remplacer("CY=port?Hc*.47:Hc*.5;", "CY=port?Hc*(REEL&&!REEL.base?.56:.47):Hc*.5;if(REEL&&!port){const u=REEL.base?1:.84;F=Math.min(Hc*1.27,W*.79)*u;CY=Hc*(REEL.base?.565:.54);if(!REEL.base)CX=W*.455;}");
remplacer("function H(x,z){", "function H(x,z){if(RELIEF)return hRelief(x,z);");
remplacer("G=build(key,S.base&&lieu.dome);clock=-1.4;", "G=build(key,S.base&&lieu.dome);if(GL3&&S.reel){const u=G.U.find(u=>u.type==='ruche'),s=chargerSol(lieu.id,S.base?{...BC,r:.52}:u?{x:u.x,z:u.z,r:.36}:null);RELIEF=s.pret?s.relief:null;}clock=-1.4;");
remplacer("if(!paused&&!finished)clock+=dt*speed;", "const pret=decorPret();if(!paused&&!finished&&pret)clock+=dt*speed;camera(now/1000);");
remplacer("const t=now/1000,zm=1.025+.012*Math.sin(t*.09),dx=7*Math.sin(t*.06),dy=4*Math.sin(t*.075+1);", "const t=now/1000,vif=GL3&&G.S.reel,zm=vif?1.022:1.025+.012*Math.sin(t*.09),dx=vif?0:7*Math.sin(t*.06),dy=vif?0:4*Math.sin(t*.075+1);");
remplacer("  const S=G.S,n=G.n,time=now/1000;\n", "  const S=G.S,n=G.n,time=now/1000;if(GL3&&S.reel)sol3D(g,time);if(!pret){updHUD(G.H[0],G.H[0],0,0,true,G.DM[0],G.DM[0]);requestAnimationFrame(frame);return;}\n");
remplacer("g.fillStyle=gr;g.fillRect(0,syy-50,W,100);", "g.fillStyle=gr;if(!S.reel)g.fillRect(0,syy-50,W,100);");
remplacer("  drawMarks(g,time);\n", "  if(!S.reel)drawMarks(g,time);\n");
remplacer("return{u,i,x:lerp(a.x,b.x,mv),z:lerp(a.z,b.z,mv)", "return{u,i,dx:b.x-a.x,x:lerp(a.x,b.x,mv),z:lerp(a.z,b.z,mv)");
remplacer("if(S.base){const bp=proj(BC.x,H(BC.x,BC.z),BC.z)", "if(S.base&&!GL3){const bp=proj(BC.x,H(BC.x,BC.z),BC.z)");
remplacer("if(!GL3){g.globalCompositeOperation='source-over';if(S.reel&&!u.air){", "if(!GL3&&!(S.reel&&PLANCHE[u.type])){g.globalCompositeOperation='source-over';if(S.reel&&!u.air){");
remplacer("if(u.st){if(!GL3)drawStruct(g,u,hv,time);", "if(u.st){if(!GL3&&!(S.reel&&PLANCHE[u.type]))drawStruct(g,u,hv,time);");
remplacer("  if(GL3)objets3D(g,items", "  if(!GL3&&S.reel){figurants2D(g,items,hpNow,{time,appear,mv:pre?0:mv});g.globalCompositeOperation='lighter';}\n  if(GL3)objets3D(g,items");
remplacer("else if(!GL3)ring(g,it.x,gy", "else if(!GL3&&!S.reel)ring(g,it.x,gy");
remplacer("if(!GL3&&!u.air&&!dead&&u.type!=='gru'){const pr", "if(!GL3&&!S.reel&&!u.air&&!dead&&u.type!=='gru'){const pr");
// La course soulève la poussière ; un tir se voit sur celui qui tire.
remplacer("if(dead&&!u.air&&Math.random()<.008*speed)smoke(it.x,y+.02,it.z);", "if(dead&&!u.air&&Math.random()<.008*speed)smoke(it.x,y+.02,it.z);\n    if(S.reel&&!dead&&!u.air&&mv>0&&mv<1&&Math.random()<.30*speed){const q=membre(u,hv,Math.random());poussiere(it.x+q.x,it.z+q.z,u.type==='beh'||u.type==='tank');}");
remplacer("function smoke(x,y,z){", "function poussiere(x,z,gros){parts.push({k:'d',x,y:H(x,z)+.006,z,vx:(Math.random()-.5)*.02,vy:.012,sz:gros?.075:.042,life:1.5,t:0});}\nfunction smoke(x,y,z){");
remplacer("if(!s.tire){s.tire=1;SON('tir');}", "if(!s.vu){s.vu=1;G.U[s.f].tirT=time;}if(!s.tire){s.tire=1;SON('tir');}");
remplacer("s.done=0;s.tire=s.muet||0;", "s.done=0;s.vu=0;s.tire=s.muet||0;");
remplacer("s.done=1;boom(...B,false);}}return;}\n      if(s.ty==='bomb'", "s.done=1;boom(...B,false,'acide');}}return;}\n      if(s.ty==='bomb'");
remplacer("function boom(x,y,z,big){", "function boom(x,y,z,big,c){");
remplacer("parts.push({k:'f',x,y,z,t:0,life:.5,big});parts.push({k:'w',x,y,z,t:0,life:.7,big});", "parts.push({k:'f',x,y,z,t:0,life:.5,big,c});if(EFFET.boum)parts.push({k:'v',x,y,z,t:0,life:big?1.9:1.25,big,c,m:Math.random()<.5});else parts.push({k:'w',x,y,z,t:0,life:.7,big});");
// Le crachat : une goutte qui luit et laisse une traîne.
remplacer("const gg=g.createRadialGradient(pp[0],pp[1],0,pp[0],pp[1],pp[2]*.014);gg.addColorStop(0,col([230,255,160],.95));gg.addColorStop(1,col(C,0));", "for(let j=1;j<9;j++){const e=Math.max(0,q-j*.035),t=proj(lerp(A[0],Bx[0],e),lerp(A[1],Bx[1],e)+Math.sin(e*Math.PI)*.12,lerp(A[2],Bx[2],e)),R=t[2]*.011*(1-j/10);g.fillStyle=col([130,225,60],.34*(1-j/9));g.beginPath();g.arc(t[0],t[1],R,0,7);g.fill();}\n          const gg=g.createRadialGradient(pp[0],pp[1],0,pp[0],pp[1],pp[2]*.014);gg.addColorStop(0,col([240,255,190],1));gg.addColorStop(.45,col([150,240,60],.8));gg.addColorStop(1,col([110,220,40],0));");
remplacer("  parts.forEach(q=>{const u=q.t/q.life;\n", "  parts.filter(q=>q.k==='v'||q.k==='d').sort((a,b)=>b.z-a.z).forEach(q=>{const u=q.t/q.life,d=q.k==='d',p=proj(q.x+(q.vx||0)*q.t,q.y+(q.vy||0)*q.t,q.z),r=p[2]*(d?q.sz*(.55+u*.9):q.big?.155:.085);g.save();g.translate(p[0],p[1]-r*(d?.35:.42));if(q.m)g.scale(-1,1);bouffee(g,d?'fumee':q.c||'boum',d?.12+u*.85:u,0,0,r,d?.34*(1-u):1);g.restore();});\n  parts.forEach(q=>{const u=q.t/q.life;\n");
remplacer("r=pp[2]*(q.big?.10:.05)*(.45+u),R=r*2.8,", "r=pp[2]*(q.big?.10:.05)*(.45+u)*(EFFET.boum?.62:1),R=r*2.8,");
remplacer("ls.addColorStop(0,col([255,150,60],.34*(1-u)));", "ls.addColorStop(0,col(q.c?[140,240,70]:[255,150,60],.34*(1-u)));");
remplacer("gg.addColorStop(.25,col([255,200,90],.9*(1-u)));gg.addColorStop(.6,col([255,90,30],.45*(1-u)));", "gg.addColorStop(.25,col(q.c?[190,255,110]:[255,200,90],.9*(1-u)));gg.addColorStop(.6,col(q.c?[80,190,30]:[255,90,30],.45*(1-u)));");
remplacer("g.drawImage(volute(q.x*997|0),pp[0]-R,pp[1]-R,R*2,R*2);", "if(EFFET.fumee){bouffee(g,'fumee',.1+u*.85,pp[0],pp[1]-R*.3,R*1.5,.62*(1-u*.6));g.globalCompositeOperation='source-over';}");
remplacer("  // orage : pluie et éclairs\n", "  if(GL3&&S.reel)etalonnage(g);\n  // orage : pluie et éclairs\n");

// Les titres se lisent sur un ciel clair comme sur un ciel sombre.
remplacer("body.reel .frame{display:none}", "body.reel .frame{display:none}\nbody.reel .vign{background:linear-gradient(180deg,rgba(6,9,18,.62),rgba(6,9,18,.30) 16%,transparent 34%),radial-gradient(ellipse 34% 30% at 0 100%,rgba(0,0,0,.6),transparent),radial-gradient(ellipse 22% 24% at 50% 100%,rgba(0,0,0,.45),transparent)!important}\nbody.reel .scan{display:none}\nbody.reel{text-shadow:0 1px 3px rgba(0,0,0,.75)}");
// Les tourelles tirent en rafale, la base touchée fume noir, les véhicules détruits aussi.
remplacer("if(LOT[s[q].ty])for(let j=0;j<2;j++)", "if(LOT[s[q].ty]||s[q].ty==='tour')for(let j=0;j<(s[q].ty==='tour'?4:2);j++)");
remplacer("big=s.ty==='tank'||s.ty==='bomb';", "big=s.ty==='tank'||s.ty==='bomb'||S.reel&&s.ty==='tour';");
remplacer("if(hv<.6&&Math.random()<(.6-hv)*.06*speed)", "if(u.type==='bat'&&hv<.85&&Math.random()<(1.05-hv)*.13*speed)");
remplacer("if(dead&&!u.air&&Math.random()<.008*speed)smoke", "if(dead&&!u.air&&(!S.reel||!ORGANIQUE[u.type]&&Math.random()<.12)&&Math.random()<(S.reel?.5:.008)*speed)smoke");
remplacer("bouffee(g,'fumee',.1+u*.85,pp[0],pp[1]-R*.3,R*1.5,.62*(1-u*.6));", "bouffee(g,'noire',.1+u*.85,pp[0],pp[1]-R*.6,R*(1.1+u*1.7),.66*(1-u*.5)*Math.min(1,u*4));");
remplacer("life:2.2,t:0,dark:1});}\n\nfunction frame", "life:REEL?3.4:2.2,t:0,dark:1});}\n\nfunction frame");
remplacer("for(let i=0;i<6;i++)parts.push({k:'s'", "for(let i=0;i<(EFFET.boum?Math.random()*1.6|0:6);i++)parts.push({k:'s'");
remplacer("RUCHE · '+Math.round(hv*100)+' %',q[0],q[1]);}if(dead", "RUCHE · '+Math.round(hv*100)+' %',q[0],S.reel?-99:q[1]);}if(dead");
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

// D1459 : la saison écrite est celle du décor, pas celle du combat : un vrai combat ne la dit pas.
remplacer(
  '${lieu.titre} <small>· ${lieu.saison}</small>`',
  "${lieu.titre}${REEL?'':` <small>· ${lieu.saison}</small>`}`",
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
