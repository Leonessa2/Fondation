// D1463 : les modèles 3D du replay de combat, tirés des sculptures en champ de distance :
//  - créatures et gardes : outils/unites-replay.html (mêmes formes, même animation : une matrice par forme et par image) ;
//  - la colonie : maquettes/audit-ui/v4/sources/colonie_rendu.html (v17 validée, mêmes volumes, même programme de matières).
// Écrit client/public/combat/m3/<nom>.bin et client/public/combat/m3/colonie-matieres.js.   usage : node outils/modeles3d/modeles3d.mjs [noms…]
import { createServer } from 'node:http';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { simplifie } from './simplifie.mjs';
import { ESSAIM } from './essaim.mjs';
import { patte, unites } from './unites.mjs';
import { gestes } from './gestes.mjs';
import { OS_MARINE } from '../../client/public/combat/cinema-marine.js';
import { ouvre } from './navigateur.mjs';
const ICI = dirname(fileURLToPath(import.meta.url)), SORTIE = join(ICI, '../../client/public/combat/m3');
mkdirSync(SORTIE, { recursive: true });
const lire = (f) => readFileSync(join(ICI, f), 'utf8').replace(/\r\n/g, '\n');
/** La foulée des sprites est trop courte pour la 3D : le corps glisserait sur ses pattes. */
const allonge = (s) => [['e.marche?.30:0,.13', 'e.marche?.52:0,.17'], ['e.marche?.24:0,.12', 'e.marche?.40:0,.16'], ['(e.marche?.26*', '(e.marche?.42*'], ['X=k*.20,Y=l*.11', 'X=k*.31,Y=l*.15']].reduce((t, [a, b]) => { if (!t.includes(a)) throw Error('foulée absente : ' + a); return t.replace(a, b); }, s);
const UNITES = allonge(lire('../unites-replay.html')), COLONIE = lire('../../../maquettes/audit-ui/v4/sources/colonie_rendu.html'), PAGE = lire('extraire.html');
const entre = (s, a, b) => { const i = s.indexOf(a), j = s.indexOf(b, i); if (i < 0 || j < 0) throw Error('repère absent : ' + a + ' / ' + b); return s.slice(i, j); };

/* ---- créatures */
const [ANCIEN, forme] = new Function('patte_', entre(UNITES, 'const PI=Math.PI', 'const H=Object.fromEntries').replace('function patte(', 'function ancienne(').replaceAll(',patte(f,', ',patte_(f,').replaceAll('=>patte(f,', '=>patte_(f,') + ';return [MOD,forme];')(patte), MOD = unites(ANCIEN, forme), NF = 220;
const GLSL_U = 'uniform vec4 A[220],B[220],C[220],D[220];uniform int N,uZero;uniform vec3 uGlande;uniform float uOrg;\n' + entre(UNITES, 'float h3(vec3 p)', 'float rel(vec3 p,int m)').replace('  if(t==0)return cone(', `  // D1485 : la lame (t=6), un tronçon de faux : large dans son plan vertical, mince de profil
  if(t==6){vec3 a=A[i].xyz,ba=B[i].xyz-a,pa=p-a;float l=dot(ba,ba),h=clamp(dot(pa,ba)/l,0.,1.);vec3 n=normalize(cross(ba,vec3(0.,1.,0.))+vec3(0.,0.,1e-5)),u=normalize(cross(n,ba)),q=pa-ba*h;if(D[i].y>.5){vec3 s=n;n=u;u=s;}float w=mix(A[i].w,B[i].w,h),lo=length(q-n*dot(q,n)-u*dot(q,u));vec2 v=vec2(length(vec2(dot(q,u),lo)),dot(q,n)),r=vec2(w,max(w*D[i].x+.0025,D[i].y*.0095));float x=length(v/r),y=length(v/(r*r));return x*(x-1.)/max(y,1e-3);}
  if(t==0)return cone(`) + `
uniform float uRel;
float carte(vec3 p){float d=scene(p);if(d>.08)return d;int m=int(C[mat].y);vec3 q=p/uRel;float n=fbm(q*7.),r=0.;if(m==0)r=.011*(fbm(q*vec3(9.,22.,22.))-.45)+.007*(n-.45);else if(m==1)r=.010*(fbm(q*vec3(24.,9.,9.))-.45)+.0045*sin(q.x*95.+n*14.);else if(m==2)r=int(C[mat].x)==6?.0022*(fbm(q*vec3(16.,16.,30.))-.45):.0035*sin(dot(q,vec3(80.,60.,50.))+n*6.);return d-r*uRel;}
void habit(vec3 p,vec3 n,out vec3 a,out float lu,out float ma){scene(p);int im=mat,m=int(C[im].y);ma=float(m);lu=0.;float n1=fbm(p*6.+3.),n2=fbm(p*13.);bool cre=uRel>.01&&uOrg>.5;
  if(m==0){a=mix(vec3(.075,.026,.042),vec3(.255,.088,.094),n1)*(.7+.6*n2)*(.60+.40*smoothstep(.0,.35,p.y/uRel));if(cre)a=mix(a,vec3(.145,.060,.125),smoothstep(.45,.7,fbm(p*2.3+9.))*.6);}
  else if(m==1){a=mix(vec3(.042,.024,.050),vec3(.145,.078,.118),smoothstep(.3,.75,n1));if(int(C[im].x)==1){vec3 l=tourne(p-A[im].xyz,D[im].xyz)/B[im].xyz;float bo=smoothstep(.62,.98,length(l.xz))*smoothstep(.75,.1,l.y);a=mix(a,vec3(.50,.345,.265)*(.6+.8*n2),bo*.85);}}
  else if(m==2){float r=.02;if(int(C[im].x)==0||int(C[im].x)==6){vec3 ba=B[im].xyz-A[im].xyz;r=mix(A[im].w,B[im].w,clamp(dot(p-A[im].xyz,ba)/dot(ba,ba),0.,1.));}a=mix(vec3(.80,.68,.52),vec3(.115,.068,.066),smoothstep(.004,.060,r/uRel+(n1-.5)*.03))*(.72+.56*n2);
    // la faux : brune et laquée à la racine et sur le dos, ambrée au milieu, ivoire au fil et à la pointe
    if(int(C[im].x)==6&&D[im].y<.5){vec3 ba=B[im].xyz-A[im].xyz,nn=normalize(cross(ba,vec3(0.,1.,0.))+vec3(0.,0.,1e-5)),u=normalize(cross(nn,ba));float h=clamp(dot(p-A[im].xyz,ba)/dot(ba,ba),0.,1.),w=mix(A[im].w,B[im].w,h),s=dot(p-A[im].xyz-ba*h,u)/w,l=1.-smoothstep(.008,.060,r/uRel+(n1-.5)*.012),f=clamp(l*.75+smoothstep(.15,-.85,s)*.62-.16,0.,1.);a=mix(mix(vec3(.060,.030,.036),vec3(.300,.165,.095),smoothstep(0.,.45,f)),vec3(.700,.560,.400),smoothstep(.40,1.,f))*(.82+.36*n2);}}
  else if(m==3){a=uGlande*.30;lu=.55;}else if(m==4){a=vec3(1.,.5,.12);lu=1.;}else if(m==7){a=vec3(.25,.75,1.);lu=1.;}
  else if(m==6&&cre){a=mix(vec3(.16,.050,.050),vec3(.30,.13,.09),n1);lu=.0;}else if(m==5)a=vec3(.20,.21,.20);else if(m==9)a=vec3(.10,.42,.75);else if(m==8)a=vec3(.02,.03,.04);else a=vec3(.045,.048,.054);if(m==6&&cre)ma=0.;}
vec4 os(vec3 p){float d0=9.,d1=9.;int i0=0,i1=0;for(int i=uZero;i<N;i++){float q=prim(i,p);if(q<d0){d1=d0;i1=i0;d0=q;i0=i;}else if(q<d1){d1=q;i1=i;}}return vec4(float(i0),float(i1),.5*smoothstep(.07,.0,d1-max(d0,0.)),0.);}`;
const G3 = (g) => { const f = (p) => { let [x, y, z] = p, c = Math.cos(g[0]), s = Math.sin(g[0]);[x, y] = [x * c + y * s, y * c - x * s]; c = Math.cos(g[1]); s = Math.sin(g[1]);[x, z] = [x * c + z * s, z * c - x * s]; c = Math.cos(g[2]); s = Math.sin(g[2]);[y, z] = [y * c + z * s, z * c - y * s]; return [x, y, z]; }; const a = f([1, 0, 0]), b = f([0, 1, 0]), c = f([0, 0, 1]); return [[a[0], b[0], c[0]], [a[1], b[1], c[1]], [a[2], b[2], c[2]]]; };
const mul = (A, B) => A.map((l) => [0, 1, 2].map((j) => l[0] * B[0][j] + l[1] * B[1][j] + l[2] * B[2][j])), tra = (A) => [0, 1, 2].map((i) => [0, 1, 2].map((j) => A[j][i]));
const os = (r, a) => { // forme au repos r, forme animée a -> 3 lignes de 4
  let R, c0 = r[0].slice(0, 3), c1 = a[0].slice(0, 3);
  if (r[2][0] % 6 === 0) { const d = (x) => [0, 1, 2].map((i) => x[1][i] - x[0][i]), u = d(r), v = d(a), l = Math.hypot(...u) || 1e-6, m = Math.hypot(...v) || 1e-6; u.forEach((_, i) => { u[i] /= l; v[i] /= m; });
    const s = m / l, k = Math.min(1.6, Math.max(.6, (a[0][3] + a[1][3]) / (r[0][3] + r[1][3]))), S = [0, 1, 2].map((i) => [0, 1, 2].map((j) => (i === j ? k : 0) + (s - k) * u[i] * u[j]));
    const w = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]], c = u[0] * v[0] + u[1] * v[1] + u[2] * v[2], h = 1 / Math.max(1e-4, 1 + c), W = [[0, -w[2], w[1]], [w[2], 0, -w[0]], [-w[1], w[0], 0]], W2 = mul(W, W);
    R = mul([0, 1, 2].map((i) => [0, 1, 2].map((j) => (i === j ? 1 : 0) + W[i][j] + W2[i][j] * h)), S); }
  else { const K = [0, 1, 2].map((i) => a[1][i] / r[1][i]), D = r[2][0] >= 3 ? [1, 1, 1] : K; R = mul(tra(G3(a[3])), mul([[D[0], 0, 0], [0, D[1], 0], [0, 0, D[2]]], G3(r[3]))); }
  return R.map((l, i) => [...l, c1[i] - (l[0] * c0[0] + l[1] * c0[1] + l[2] * c0[2])]).flat(); };
const creature = (t, pas, tri, bas, rel = 1) => { const mo = MOD[t], L = mo.f({ t: 0 }), n = L.length, u = { N: n, uZero: 0, uGlande: mo.gl, uRel: rel, uOrg: t === 'inf' ? 0 : 1 }; ['A', 'B', 'C', 'D'].forEach((k, j) => { if (n > NF) throw Error(t + ' : ' + n + ' formes'); const a = Array(NF * 4).fill(0); L.forEach((x, i) => x[j].forEach((v, q) => { a[i * 4 + q] = v; })); u[k] = a; });
  let min = [9, 9, 9], max = [-9, -9, -9]; L.forEach((x) => { const P = x[2][0] % 6 === 0 ? [[x[0], x[0][3]], [x[1], x[1][3]]] : [[x[0], Math.max(...x[1].slice(0, 3)) * 1.1]]; P.forEach(([c, r]) => [0, 1, 2].forEach((i) => { min[i] = Math.min(min[i], c[i] - r); max[i] = Math.max(max[i], c[i] + r); })); });
  min = min.map((v) => v - pas * 2.5); max = max.map((v) => v + pas * 2.5); min[1] = Math.max(min[1], -.12);
  const { clips, F } = gestes(t, mo.f, L, os), total = F.length / 12 / n;
  return { nom: t, glsl: GLSL_U, u, ent: ['N', 'uZero'], min, max, pas, tri, bas, ao: 2.4, os: { n, total, clips, F } }; };

/* ---- colonie */
const FSC = entre(COLONIE, 'const FS = `', 'vec3 shadeSolid(').replace(/^const FS = `#version 300 es\s*precision highp float;/, '').replace(/\$\{SS\}/g, '1').replace('out vec4 oCol;', '');
const VILLE = FSC.replace('vec2 res=vec2(p.y,0.);', 'vec2 res=vec2(1e5,0.);').replace('  if(win){', '  if(false){').replace('float D=0.17;', 'float D=0.17;/*plateau*/') + `
float carte(vec3 p){gNoDome=true;return max(map(p).x*.9,-p.y-.01);}
void habit(vec3 p,vec3 n,out vec3 a,out float lu,out float ma){gNoDome=true;ma=map(p).y;float g;a=clamp(albedo(p,n,ma,g),0.,1.);lu=0.;}
vec4 os(vec3 p){return vec4(0.);}`;
const S19 = (v) => v.map((x) => Math.pow(x / 255, 1.9)), MU = [[34, 8, 28], [90, 18, 56], [132, 32, 86], [212, 78, 150], [244, 150, 198], [22, 5, 20]].map(S19);
const colonie = (nom, etat, pas, tri, bas) => ({ nom, glsl: VILLE, min: [-1.3, -.015, -1.25], max: [1.3, .87, 1.25], pas, tri, bas, ao: 2.2, poidsMat: 1,
  tex: { src: join(ICI, '../../client/src/images/carte/teide.webp'), rect: [2720, 1576, 256, 256] }, ent: ['uZero', 'uEtat', 'uSaison', 'uMode', 'uMuTex'],
  u: { uZero: 0, uEtat: etat, uSaison: 1, uMode: 0, uMuTex: 3, uAz: 0, uSable: [.62, .46, .30], uTint: [1, 1, 1], uExpo: 1, uOmb: [0, 0, 0], uSunT: [1, 1, 1], uMuC0: MU[0], uMuC1: MU[1], uMuC2: MU[2], uMuV: MU[3], uMuP: MU[4], uMuB: MU[5] } });
const LISTE = [() => creature('gru', .0078, 26000, 3200), () => creature('ail', .0078, 20000, 3000), () => creature('cra', .0088, 30000, 3800), () => creature('beh', .0112, 42000, 5200, 1.7), () => ({ nom: 'inf', os: 1, squelette: 1 }), ...ESSAIM,
  () => colonie('colonie', 0, .0050, 170000, 32000), () => colonie('colonie_ruine', 3, .0066, 100000, 24000)];

/** La page est servie sur ce poste et rend son résultat par envoi : les versions récentes d'Edge ne rendent plus rien avec --dump-dom. */
const edge = (html, image) => new Promise((ok, non) => { let ferme, to; const fin = async (e, r) => { clearTimeout(to); srv.close(); await ferme?.(); e ? non(e) : ok(r); };
  const srv = createServer((q, s) => { if (q.method === 'POST') { const b = []; q.on('data', (x) => b.push(x)); q.on('end', () => { s.end('ok'); const t = Buffer.concat(b).toString(); t.startsWith('RESULTAT') ? fin(null, JSON.parse(t.slice(8))) : fin(Error(t.slice(0, 4000))); }); } else if (q.url === '/image' && image) s.end(readFileSync(image)); else if (q.url === '/') { s.setHeader('content-type', 'text/html;charset=utf-8'); s.end(html); } else { s.statusCode = 404; s.end(); } });
  srv.listen(0, '127.0.0.1', () => { ferme = ouvre('http://127.0.0.1:' + srv.address().port + '/', { angle: 'vulkan' }); to = setTimeout(() => fin(Error('délai dépassé')), 540000); }); });
const demi = new DataView(new ArrayBuffer(4)), f16 = (v) => { demi.setFloat32(0, v); const x = demi.getUint32(0), s = (x >> 16) & 0x8000; let e = ((x >> 23) & 255) - 112, m = (x >> 13) & 1023; if (e <= 0) return s; if (e > 30) { e = 30; m = 1023; } return s | (e << 10) | m; };
const BR = Number(process.env.BROUILLON) || 1;
async function ecrit(o) { const t0 = Date.now(); if (BR > 1) o = { ...o, pas: o.pas * BR, tri: Math.round(o.tri / BR), bas: Math.round(o.bas / BR) };
  const r = await edge(PAGE.replace('/*OPTS*/', () => JSON.stringify({ u: o.u, ent: o.ent, min: o.min, max: o.max, pas: o.pas, ao: o.ao, tex: o.tex })).replace('/*GLSL*/', () => JSON.stringify(o.glsl)).replace('<!--IMAGE-->', o.tex ? '<img id="T" src="/image">' : ''), o.tex?.src);
  const F = (k) => { const b = Buffer.from(r[k], 'base64'); return new Float32Array(b.buffer.slice(b.byteOffset, b.byteOffset + b.length)); }, a = F('a'), b = F('b'), c = F('c'), d = F('d'), ib = Buffer.from(r.i, 'base64'), idx = new Uint32Array(ib.buffer.slice(ib.byteOffset, ib.byteOffset + ib.length)), n = r.n;
  const pos = new Float32Array(n * 3), att = new Float32Array(n * 4); for (let i = 0; i < n; i++) { for (let j = 0; j < 3; j++) pos[i * 3 + j] = a[i * 4 + j]; att[i * 4] = a[i * 4 + 3] * 3; att[i * 4 + 1] = o.os ? c[i * 4] * 2 : 0; att[i * 4 + 2] = o.os ? c[i * 4 + 1] * 2 : 0; att[i * 4 + 3] = b[i * 4 + 3] * .8; }
  const haut = simplifie(pos, att, 4, idx, o.tri, o.os ? .02 : .004), basse = simplifie(pos, att, 4, haut, o.bas, o.os ? .02 : .004);
  const num = new Int32Array(n).fill(-1), ordre = []; for (const i of haut) if (num[i] < 0) { num[i] = ordre.length; ordre.push(i); } const nv = ordre.length;
  const mil = [0, 1, 2].map((i) => (o.min[i] + o.max[i]) / 2), dem = Math.max(...[0, 1, 2].map((i) => (o.max[i] - o.min[i]) / 2)) * 1.02, V = Buffer.alloc(nv * 20), q = (v, m) => Math.max(-m, Math.min(m, Math.round(v * m))), u8 = (v) => Math.max(0, Math.min(255, Math.round(v * 255)));
  ordre.forEach((i, k) => { const p = k * 20; for (let j = 0; j < 3; j++) { V.writeInt16LE(q((pos[i * 3 + j] - mil[j]) / dem, 32767), p + j * 2); V.writeInt8(q(b[i * 4 + j], 127), p + 8 + j); V[p + 12 + j] = u8(Math.sqrt(Math.max(0, c[i * 4 + j]))); } V[p + 6] = u8(c[i * 4 + 3]); V[p + 11] = u8(b[i * 4 + 3]) >> 1; V[p + 15] = Math.round(a[i * 4 + 3]); V[p + 16] = d[i * 4]; V[p + 17] = d[i * 4 + 1]; V[p + 18] = u8(d[i * 4 + 2]); });
  const big = nv > 65535, ix = (t) => { const T = big ? new Uint32Array(t.length) : new Uint16Array(t.length); t.forEach((i, k) => { T[k] = num[i]; }); return Buffer.from(T.buffer); };
  const B = [V, ix(haut), ix(basse)]; if (o.os) { const T = new Uint16Array(o.os.F.length); o.os.F.forEach((v, i) => { T[i] = f16(v); }); B.push(Buffer.from(T.buffer)); }
  const pad = (x) => Buffer.concat([x, Buffer.alloc((4 - x.length % 4) % 4)]), P = B.map(pad), tete = { nv, big, mil, dem, haut: haut.length, bas: basse.length, os: o.os && { n: o.os.n, total: o.os.total, clips: o.os.clips }, tailles: P.map((x) => x.length), bruts: B.map((x) => x.length) };
  const j = pad(Buffer.from(JSON.stringify(tete) + ' '.repeat(3))), l = Buffer.alloc(4); l.writeUInt32LE(j.length); const f = Buffer.concat([l, j, ...P]); writeFileSync(join(SORTIE, o.nom + '.bin'), f);
  console.log(o.nom.padEnd(14), `grille ${r.dim.join('×')}, ${r.tri} triangles -> ${haut.length / 3} et ${basse.length / 3}, ${nv} sommets, ${(f.length / 1024).toFixed(0)} Ko, ${((Date.now() - t0) / 1000).toFixed(0)} s`); }
/** Les gestes seuls : la forme ne change pas, on remplace les matrices dans le fichier. */
function gestesSeuls(o) { const p = join(SORTIE, o.nom + '.bin'), b = readFileSync(p), l = b.readUInt32LE(0), t = JSON.parse(b.subarray(4, 4 + l).toString().replace(/\0+$/, '')); if (t.os.n !== o.os.n) throw Error(o.nom + ' : la sculpture a changé, tout refaire'); let d = 4 + l; const G = t.tailles.slice(0, 3).map((n) => { const s = b.subarray(d, d + n); d += n; return s; }), T = new Uint16Array(o.os.F.length); o.os.F.forEach((v, i) => { T[i] = f16(v); }); const pad = (x) => Buffer.concat([x, Buffer.alloc((4 - x.length % 4) % 4)]), q = pad(Buffer.from(T.buffer)); t.os = { n: o.os.n, total: o.os.total, clips: o.os.clips }; t.tailles[3] = q.length; t.bruts[3] = T.length * 2; const j = pad(Buffer.from(JSON.stringify(t) + '   ')), h = Buffer.alloc(4); h.writeUInt32LE(j.length); writeFileSync(p, Buffer.concat([h, j, ...G, q])); console.log(o.nom, o.os.total, 'images', (q.length / 1024).toFixed(0) + ' Ko'); }
/** D1488 : le squelette seul du Marine ; sa forme est montée en pièces dures par client/public/combat/cinema-marine.js. */
function squelette(o) { const rep = Object.assign(OS_MARINE.slice(), { os: OS_MARINE }), { clips, F } = gestes(o.nom, null, rep, null), T = new Uint16Array(F.length); F.forEach((v, i) => { T[i] = f16(v); }); const pad = (x) => Buffer.concat([x, Buffer.alloc((4 - x.length % 4) % 4)]), q = pad(Buffer.from(T.buffer)), total = F.length / 12 / rep.length, j = pad(Buffer.from(JSON.stringify({ nv: 0, big: false, mil: [0, 0, 0], dem: 1, haut: 0, bas: 0, os: { n: rep.length, total, clips }, tailles: [0, 0, 0, q.length], bruts: [0, 0, 0, T.length * 2] }) + '   ')), h = Buffer.alloc(4); h.writeUInt32LE(j.length); writeFileSync(join(SORTIE, o.nom + '.bin'), Buffer.concat([h, j, q])); console.log(o.nom, rep.length, 'os,', total, 'images', (q.length / 1024).toFixed(0) + ' Ko'); }
const veut = process.argv.slice(2), seuls = veut[0] === 'gestes'; if (seuls) veut.shift();
for (const f of LISTE) { const o = f(); if (!veut.length || veut.includes(o.nom)) { if (o.squelette) squelette(o); else if (seuls) { if (o.os) gestesSeuls(o); } else await ecrit(o); } }
// Le programme de matières de la colonie, pour le replay : les fonctions de la maquette, telles quelles, sans l'Essaim ; map() y sert à lire la matière exacte sous chaque pixel.
if (!seuls && (!veut.length || veut.includes('matieres'))) { const T = (a, b) => entre(FSC, a, b), d = VILLE.indexOf('// bloc courbe : morceau'), carteV = VILLE.slice(d, VILLE.indexOf('\n}', VILLE.indexOf('vec2 map(vec3 p)')) + 2);
  const g = ['#define PI 3.14159265', 'const float D=0.17;const float DR=0.47;const int uEtat=0,uSaison=1;const float uAz=0.;uniform vec3 uSable;', 'const vec3 uMuC0=vec3(0.),uMuC1=vec3(0.),uMuC2=vec3(0.),uMuV=vec3(0.),uMuP=vec3(0.),uMuB=vec3(0.);float muT3(vec3 q,vec3 n){return 0.;}vec3 muRamp(float l){return vec3(0.);}', T('float h11(float n)', 'float sdBox('), T('vec2 vor(vec2 x)', '// bloc courbe : morceau'), 'bool gNoDome=true;const int uZero=0;float muL(vec2 u){return 0.;}', T('float sdBox(', 'float muL(vec2 uv)'), T('float strand(', 'vec2 vor(vec2 x)'), carteV, FSC.slice(FSC.indexOf('vec3 albedo(vec3 p')) ].join('\n');
  writeFileSync(join(SORTIE, 'colonie-matieres.js'), '// Fichier produit par outils/modeles3d/modeles3d.mjs depuis colonie_rendu.html (v17) : ne pas modifier.\nexport const COLONIE_GLSL=' + JSON.stringify(g) + ';\n'); }
