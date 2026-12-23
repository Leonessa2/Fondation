// D1499 : le bouclier d'énergie. Une coque de cellules : la sphère géodésique donne des hexagones réguliers (et douze pentagones), sans
// pôle ni pincement. Chaque cellule est une pièce : elle réfléchit, s'allume sous un coup, s'éteint quand le bouclier s'use, et se
// détache quand il rompt. Au repos, on voit surtout au travers ; ce sont les bords, le sol et les coups qui le révèlent.
import { COMMUN, F, V } from './cinema-programmes.js';

const nrm = (a) => { const l = Math.hypot(a[0], a[1], a[2]) || 1; return [a[0] / l, a[1] / l, a[2] / l]; };
/** Le nombre de coups que le bouclier garde en mémoire. */
export const COUPS = 24;
/** D1702 : la rupture. Rien de solide ne tombe : le champ lâche là où il a été percé, et le trou gagne toute la coque. Rend l'instant où
 *  son bord passe en un point de direction c ; mêmes nombres que `passe` dans les programmes. n : le point percé. */
export function passe(c, n) { const d = Math.acos(Math.max(-1, Math.min(1, c[0] * n[0] + c[1] * n[1] + c[2] * n[2]))) / Math.PI; return .10 + 1.35 * Math.pow(d, .80) + .13 * Math.sin(c[0] * 5.1 + c[1] * 3.3 - c[2] * 4.2 + 1) * Math.sin(-c[0] * 3.7 + c[1] * 4.9 + c[2] * 2.6 + 2); }
/** Le bord du trou à l'instant T, dans la direction `a` autour du point percé. */
export function bord(T, a, n) { const u = nrm(Math.abs(n[1]) > .9 ? [n[1], -n[0], 0] : [-n[2], 0, n[0]]), v = [n[1] * u[2] - n[2] * u[1], n[2] * u[0] - n[0] * u[2], n[0] * u[1] - n[1] * u[0]], P = (d) => [0, 1, 2].map((i) => Math.cos(d) * n[i] + Math.sin(d) * (Math.cos(a) * u[i] + Math.sin(a) * v[i])); let p = 0, q = 3.1; for (let i = 0; i < 9; i++) { const m = (p + q) / 2; if (passe(P(m), n) < T) p = m; else q = m; } return P(p); }
/** D1710 : la forme de la coque. Une demi-sphère pour presque tout. Pour un ouvrage très haut, un contour : un profil tourné autour de l'axe, qui
 *  suit l'ouvrage de près au lieu de le coiffer d'un dôme. K : le profil, [rayon, hauteur] en tailles de l'ouvrage, du sol vers le haut ; R : le rayon
 *  du bouclier, dans la même unité ; E : les hauteurs où passe un anneau de lumière ; ouvert : une enceinte, sans toit. Une direction n reste ce qui
 *  repère un point : sa composante y dit où l'on est le long du profil (0 au sol, 1 en haut), le reste dit de quel côté. */
const NP = 56, S0 = -.07;
export function contour(K, R, { E = [], ouvert = 0 } = {}) {
  let P = K.map((p) => p.map((v) => v / R)); for (let k = 0; k < 2; k++) { const Q = [P[0]]; for (let i = 0; i + 1 < P.length; i++) { const a = P[i], c = P[i + 1]; Q.push([a[0] * .75 + c[0] * .25, a[1] * .75 + c[1] * .25], [a[0] * .25 + c[0] * .75, a[1] * .25 + c[1] * .75]); } Q.push(P[P.length - 1]); P = Q; }
  const s1 = ouvert ? .92 : 1, d = (a, c) => Math.hypot(c[0] - a[0], c[1] - a[1]); let L = 0; for (let i = 0; i + 1 < P.length; i++) L += d(P[i], P[i + 1]);
  P.unshift([P[0][0], P[0][1] + L * S0 / s1]); L *= (s1 - S0) / s1; const T = new Float32Array(NP * 4), pas = L / (NP - 1); let i = 0, u = 0; // des points à égale distance le long du profil, le premier sous terre
  for (let k = 0; k < NP; k++) { const but = Math.min(L - 1e-6, k * pas); while (i + 2 < P.length && u + d(P[i], P[i + 1]) < but) { u += d(P[i], P[i + 1]); i++; } const w = Math.min(1, (but - u) / (d(P[i], P[i + 1]) || 1)); T[k * 4] = P[i][0] + (P[i + 1][0] - P[i][0]) * w; T[k * 4 + 1] = P[i][1] + (P[i + 1][1] - P[i][1]) * w; }
  for (let k = 0; k < NP; k++) { const a = Math.max(0, k - 1) * 4, c = Math.min(NP - 1, k + 1) * 4, x = T[c] - T[a], y = T[c + 1] - T[a + 1], l = Math.hypot(x, y) || 1; T[k * 4 + 2] = y / l; T[k * 4 + 3] = -x / l; } if (!ouvert) { T[(NP - 1) * 4 + 2] = 0; T[(NP - 1) * 4 + 3] = 1; }
  const f = { T, s1, L, ouvert, h: 0, E: [] }; for (let k = 0; k < NP; k++) f.h = Math.max(f.h, T[k * 4 + 1]); f.E = E.map((y) => { let k = 0; while (k < NP - 1 && T[k * 4 + 1] < y / R) k++; return S0 + (k / (NP - 1)) * (s1 - S0); }); return f;
}
const lis = (s, f) => { const x = Math.max(0, Math.min(NP - 1.001, ((s - S0) / (f.s1 - S0)) * (NP - 1))), k = Math.floor(x) * 4, w = x - Math.floor(x), T = f.T; return [0, 1, 2, 3].map((q) => T[k + q] + (T[k + 4 + q] - T[k + q]) * w); };
/** Le point de la coque dans la direction n, en rayons. */
export function point(n, f) { if (!f) return n; const p = lis(n[1], f), h = Math.hypot(n[0], n[2]) || 1; return [(n[0] / h) * p[0], p[1], (n[2] / h) * p[0]]; }
/** La normale de la coque dans la direction n. */
export function normale(n, f) { if (!f) return n; const p = lis(n[1], f), h = Math.hypot(n[0], n[2]) || 1; return nrm([(n[0] / h) * p[2], p[3], (n[2] / h) * p[2]]); }
/** À quelle distance de la coque est un point (x, y, z depuis le centre, en rayons ; négatif : dedans), et au droit de quelle direction. */
export function situe(x, y, z, f) {
  const l = Math.hypot(x, y, z) || 1e-6; if (!f) return [l - 1, [x / l, y / l, z / l]]; const h = Math.hypot(x, z) || 1e-6, T = f.T; let m = 1e9, s = 0, dd = 0;
  for (let k = 0; k < NP - 1; k++) { const a = k * 4, ux = T[a + 4] - T[a], uy = T[a + 5] - T[a + 1], w = Math.max(0, Math.min(1, ((h - T[a]) * ux + (y - T[a + 1]) * uy) / (ux * ux + uy * uy || 1))), X = h - T[a] - ux * w, Y = y - T[a + 1] - uy * w, d = Math.hypot(X, Y); if (d < m) { m = d; s = S0 + ((k + w) / (NP - 1)) * (f.s1 - S0); dd = X * uy - Y * ux; } }
  if (f.ouvert && (dd < 0 || y > f.h)) m = 9; else if (dd < 0) m = -m; const q = Math.sqrt(Math.max(0, 1 - s * s)); return [m, [(x / h) * q, s, (z / h) * q]];
}
/** La coque d'un contour : ses rangées de cellules suivent le profil, et leur nombre suit le tour, pour rester régulières. Mêmes sommets que `coque`. */
export function gaine(f, fin = 1) {
  const V = [], I = [], W = .092 / fin, ray = (s) => lis(s, f)[0], nb = (r) => Math.max(9, Math.round(6.283185 * r / W)), haut = f.ouvert ? f.s1 : .985, met = (a, s) => { const q = Math.sqrt(Math.max(0, 1 - s * s)); return [Math.cos(a) * q, s, Math.sin(a) * q]; }; let n = 0, g = 11;
  const cel = (c, P) => { g = (g * 16807) % 2147483647; const h = g / 2147483647; V.push(...c, ...c, 0, h); for (const p of P) V.push(...p, ...c, 1, h); for (let i = 0; i < P.length; i++) I.push(n, n + 1 + ((i + 1) % P.length), n + 1 + i); n += P.length + 1; }, k = (f.s1 - S0) / f.L;
  for (let s0 = S0; s0 < haut - 1e-4;) { const r0 = ray(s0), N = nb(r0), da = 6.283185 / N, L = [s0]; let s = s0; while (s < haut - 1e-4) { const r = ray(s); if (L.length > 1 && (r < r0 * .74 || r > r0 * 1.35)) break; s = Math.min(haut, s + Math.max(.004, r * da * .866 * k)); L.push(s); }
    const m = L.length - 1, s1 = L[m], z = (q) => { const x = Math.max(0, Math.min(m, q)), i = Math.min(m - 1, Math.floor(x)); return L[i] + (L[i + 1] - L[i]) * (x - i); };
    for (let j = 0; j <= m; j++) for (let i = 0; i < N; i++) { const a = (i + (j % 2) * .5) * da; cel(met(a, (z(j + 1 / 3) + z(j - 1 / 3)) / 2), [[0, 2 / 3], [-.5, 1 / 3], [-.5, -1 / 3], [0, -2 / 3], [.5, -1 / 3], [.5, 1 / 3]].map(([x, y]) => met(a + x * da, z(j + y)))); }
    s0 = s1; }
  if (!f.ouvert) cel([0, 1, 0], Array.from({ length: 24 }, (_, i) => met((-i / 24) * 6.283185, haut))); return { V: new Float32Array(V), I: new Uint16Array(I) };
}
/** La coque : par sommet, sa direction, celle du milieu de sa cellule, sa place dans la cellule (0 au milieu, 1 au bord), un tirage. f : finesse. */
export function coque(f = 15, bas = -.13) {
  const p = (1 + Math.sqrt(5)) / 2, S = [[-1, p, 0], [1, p, 0], [-1, -p, 0], [1, -p, 0], [0, -1, p], [0, 1, p], [0, -1, -p], [0, 1, -p], [p, 0, -1], [p, 0, 1], [-p, 0, -1], [-p, 0, 1]].map(nrm);
  const T = [[0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8], [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1]];
  const P = [], vu = new Map(), met = (q) => { const k = q.map((v) => Math.round(v * 1e4)).join(); let i = vu.get(k); if (i === undefined) { vu.set(k, (i = P.length)); P.push({ p: q, c: [] }); } return i; };
  for (const [a, b, c] of T) { const G = []; for (let i = 0; i <= f; i++) for (let j = 0; j <= f - i; j++) { const k = f - i - j; (G[i] ||= [])[j] = met(nrm([0, 1, 2].map((q) => (S[a][q] * k + S[b][q] * i + S[c][q] * j) / f))); }
    for (let i = 0; i < f; i++) for (let j = 0; j < f - i; j++) { const tri = [[G[i][j], G[i + 1][j], G[i][j + 1]]]; if (j < f - i - 1) tri.push([G[i + 1][j], G[i + 1][j + 1], G[i][j + 1]]); for (const t of tri) { const m = nrm([0, 1, 2].map((q) => P[t[0]].p[q] + P[t[1]].p[q] + P[t[2]].p[q])); m.v = t; for (const v of t) P[v].c.push(m); } } }
  const V = [], I = []; let n = 0, s = 7;
  for (const { p: c, c: C } of P) { if (c[1] < bas) continue; const u = nrm(Math.abs(c[1]) > .9 ? [c[1], -c[0], 0] : [-c[2], 0, c[0]]), w = [c[1] * u[2] - c[2] * u[1], c[2] * u[0] - c[0] * u[2], c[0] * u[1] - c[1] * u[0]], an = (q) => Math.atan2(q[0] * w[0] + q[1] * w[1] + q[2] * w[2], q[0] * u[0] + q[1] * u[1] + q[2] * u[2]);
    C.sort((a, b) => an(a) - an(b)); s = (s * 16807) % 2147483647; const h = s / 2147483647; V.push(...c, ...c, 0, h); for (const q of C) V.push(...q, ...c, 1, h); for (let i = 0; i < C.length; i++) I.push(n, n + 1 + i, n + 1 + ((i + 1) % C.length)); n += C.length + 1; }
  return { V: new Float32Array(V), I: new Uint16Array(I) };
}
/** Les coups, comme le programme les attend : leur place sur la coque, leur âge, leur force. */
const LIEUX = new Float32Array(COUPS * 4), FORCES = new Float32Array(COUPS);
export function places(C, f) { for (let i = 0; i < COUPS * 4; i += 4) { LIEUX[i + 3] = C[i + 3]; if (!(C[i + 3] > 0)) continue; const l = Math.hypot(C[i], C[i + 1], C[i + 2]) || 1, p = point([C[i] / l, C[i + 1] / l, C[i + 2] / l], f); LIEUX[i] = p[0]; LIEUX[i + 1] = p[1]; LIEUX[i + 2] = p[2]; FORCES[i >> 2] = l; } return { uCoups: LIEUX, uCoupsF: FORCES }; }
/** Ce qu'un coup fait à la surface en un point de direction N : la hauteur de l'onde, la lueur du cœur, l'éclat des cellules. */
const RONDE = `vec3 surC(vec3 n){return n;}vec3 norC(vec3 n){return n;}
`, PROFIL = `uniform vec4 uProfil[${NP}];uniform vec3 uEtages;uniform vec2 uForme;
vec4 profC(float s){float x=clamp((s+.07)/(uForme.x+.07),0.,.9999)*${NP - 1}.;int i=int(x);return mix(uProfil[i],uProfil[i+1],x-float(i));}
vec3 surC(vec3 n){vec4 p=profC(n.y);vec2 a=n.xz/max(length(n.xz),1e-5);return vec3(a.x*p.x,p.y,a.y*p.x);}
vec3 norC(vec3 n){vec4 p=profC(n.y);vec2 a=n.xz/max(length(n.xz),1e-5);return normalize(vec3(a.x*p.z,p.w+1e-5,a.y*p.z));}
`;
const ONDE = `uniform vec4 uCoups[${COUPS}];uniform float uCoupsF[${COUPS}];uniform vec4 uC;
vec3 onde(vec3 N0,vec3 C0){vec3 r=vec3(0.),N=surC(N0),Ce=surC(C0);for(int i=0;i<${COUPS};i++){vec4 q=uCoups[i];if(q.w<=0.||q.w>1.)continue;float f=uCoupsF[i];vec3 n=q.xyz;float d=length(N-n)*uC.w,e=length(Ce-n)*uC.w,a=1.-q.w,R=q.w*(2.2+3.4*f),l=(d-R)/(.16+.30*q.w);r.x+=exp(-l*l)*a*a*f;r.y+=exp(-d*d*(3.2-1.7*f))*a*a*a*f;r.z+=exp(-e*(1.35-.55*f))*a*a*f*(1.-smoothstep(R*.9,R*1.15+.2,e));}return r;}
`;
const PASSE = `uniform vec3 uFaille;
float passe(vec3 c){return .10+1.35*pow(acos(clamp(dot(c,uFaille),-1.,1.))/3.14159,.80)+.13*sin(dot(c,vec3(5.1,3.3,-4.2))+1.)*sin(dot(c,vec3(-3.7,4.9,2.6))+2.);}
`;
const sommet = (forme) => V + forme + ONDE + PASSE + `layout(location=0)in vec3 aP;layout(location=1)in vec3 aC;layout(location=2)in vec2 aE;uniform mat4 uVP;uniform float uTombe,uTps,uForce;out vec3 vP,vN;flat out vec3 vC;out float vE;flat out vec2 vH;
void main(){vN=aP;vC=aC;vE=aE.x;float h=aE.y,u=-9.;vec3 w=onde(aP,aC),nP=norC(aP),sP=surC(aP),p=sP*uC.w*(1.+.0016*(1.-aE.x)*sin(uTps*1.3+h*40.))+nP*(-.10*w.y+.050*w.x);
  /* D1702 : la coque se gonfle au passage du bord. Derrière lui, une cellule sur trois se détache : un hexagone de lumière, creux, qui
     s'écarte, monte et rétrécit. Ce n'est pas un éclat : rien ne pèse, rien ne tombe. */
  if(uTombe>0.){u=uTombe-passe(aC);float v=max(u-.03,0.),r=fract(h*13.);float ub=uTombe-passe(aP);p+=nP*uC.w*(.030*exp(-pow((ub+.05)*8.,2.))+.0035*sin(uTps*75.+aP.y*30.)*smoothstep(-.45,-.05,ub)*step(ub,0.));
    if(h>.64&&v>0.){vec3 c=surC(aC)*uC.w;p=c+(p-c)*(1.-.80*smoothstep(.05,1.,v*(.75+.5*r)));p+=norC(aC)*(.8+1.5*r)*v+vec3(0.,.75*v*v,0.)+.16*v*vec3(sin(uTps*3.1+h*50.),0.,cos(uTps*2.7+h*31.));}}
  vP=uC.xyz+p;vH=vec2(h,u);gl_Position=uVP*vec4(vP,1.);}`;
const surface = (forme, etages, fin) => F + COMMUN + forme + ONDE + PASSE + `in vec3 vP,vN;flat in vec3 vC;in float vE;flat in vec2 vH;uniform sampler2D uProf,uFond;uniform vec2 uEcran;uniform float uForce,uTombe,uDos;uniform mat4 uV;out vec4 o;
/* du bruit sans grain : lu dans une image déjà réduite */
vec4 lis(vec3 p,vec3 w,float l){return textureLod(uBruit,p.yz,l)*w.x+textureLod(uBruit,p.xz,l)*w.y+textureLod(uBruit,p.xy,l)*w.z;}
float h2(vec2 p){return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5);}
vec3 h33(vec3 p){return fract(sin(vec3(dot(p,vec3(127.1,311.7,74.7)),dot(p,vec3(269.5,183.3,246.1)),dot(p,vec3(113.5,271.9,124.6))))*43758.5);}
/* Les fissures : les joints d'un pavage irrégulier de la coque, comme une vitre qui se fend. */
float fissure(vec3 p){vec3 b=floor(p-.5),m=vec3(9.);float A=9.,B=9.;for(int i=0;i<8;i++){vec3 c=b+vec3(i&1,(i>>1)&1,i>>2),q=c+.15+.7*h33(c)-p;float d=dot(q,q);if(d<A){B=A;A=d;}else if(d<B)B=d;}return sqrt(B)-sqrt(A);}
void main(){vec2 uv=gl_FragCoord.xy/uEcran;float prof=texture(uProf,uv).r,z=-(uV*vec4(vP,1.)).z,s=prof-z;if(s<0.)discard;
  vec3 N=normalize(vN),Nn=norC(N),Q=surC(N),Vv=normalize(uOeil-vP);
  float u=-9.,ec=0.;if(uTombe>0.){ // D1702 : la rupture, en énergie pure
    float h=vH.x,fw=max(fwidth(vE),1e-4),t=uTps;vec3 wt=tri(Nn),wa=lis(Q*1.9,wt,3.).rgb-.5,pe=Q*.62+vec3(h2(vec2(floor(t*17.),1.)),h2(vec2(floor(t*17.),2.)),h2(vec2(floor(t*17.),3.)))+wa*.17+(lis(Q*7.,wt,3.).rgb-.5)*.035;float n1=lis(Q*1.5,wt,3.).r,n2=lis(Q*4.7+.2,wt,2.6).r,ez=abs(lis(pe,wt,4.).r-.5);
    ec=(smoothstep(.0075,.001,ez)+.14*smoothstep(.040,.0,ez))*smoothstep(.44,.56,lis(pe*1.9+.4,wt,4.).r);u=uTombe-passe(N)+.46*(n1-.5)+.24*(n2-.5);
    if(u>0.){if(u>1.25)discard; // derrière le bord : la membrane est brûlée, la trame reste un instant allumée, crépite et s'éteint
      float a=fract(h*7.13),lib=step(.64,h),fil=smoothstep(1.-.050-fw*1.5,1.-.012,vE)*smoothstep(1.6,.35,fw),fl=.35+.65*step(.42,h2(vec2(floor(t*27.+h*9.),h*77.))),vie=mix(smoothstep(.0,.10,.06+.62*n2*(.6+.8*a)-u),1.-smoothstep(.40+.45*a,.62+.55*a,u),lib);
      vec3 cy=vec3(.15,.66,1.),bl=vec3(.03,.22,1.),c=mix(bl,cy,exp(-u*2.2))*(fil*2.3*exp(-u*1.3)+pow(vE,8.)*.30*exp(-u*3.)+lib*.06*exp(-u*2.))*fl*vie;
      c+=vec3(.55,.88,1.)*4.6*exp(-u*78.)+bl*1.1*exp(-u*15.)*(.25+1.5*n2)+cy*(1.6*ec*exp(-u*7.)+step(.92,h)*.8*exp(-u*11.));o=vec4(c*smoothstep(-.01,.05,s)*(uDos>.5?.45:1.),0.);return;}}
  float nv=abs(dot(Nn,Vv)),f=pow(1.-nv,3.),f5=f*pow(1.-nv,2.),us=1.-uForce,h=vH.x,t=uTps,y=max(vP.y-solH(vP.xz),0.);
  // la couleur suit l'usure, d'un seul tenant : bleu, lilas, rose-rouge
  vec3 bl=vec3(.05,.38,1.),cy=vec3(.26,.86,1.),li=vec3(.46,.22,1.),ro=vec3(1.,.045,.070),c0=mix(mix(bl,li,smoothstep(.18,.58,us)),ro,smoothstep(.55,.95,us)),c1=mix(mix(cy,vec3(.80,.62,1.),smoothstep(.18,.58,us)),vec3(1.,.36,.19),smoothstep(.55,.95,us));
  vec3 w=onde(N,vC);if(uTombe>0.)w.x+=.34*exp(-pow((uTombe-passe(N)+.07)*14.,2.));float fw=max(fwidth(vE),1e-4),lo=smoothstep(.55,.12,fw),
    fil=mix(.10,smoothstep(1.-.030-fw*1.4,1.-.012,vE),lo),halo=pow(vE,7.)*lo;
  // l'énergie monte du sol en voiles : deux bruits qui se déforment, et leurs crêtes
  vec3 wt=tri(Nn);float n1=b3(Q*1.15+vec3(0.,-t*.030,0.),wt).r,n2=b3(Q*2.6+vec3(n1*.35,-t*.055*(1.+us),n1*.2),wt).g,cr=pow(1.-abs(n2*2.-1.),6.),vo=smoothstep(.35,.85,n1*.55+n2*.55);
  // une passe de lumière balaie la coque de bas en haut ; quelques cellules respirent seules
  float bal=fract(t*.085)*1.5-.25,ba=exp(-pow((N.y-bal)*9.,2.))*smoothstep(-.2,.05,bal),re=pow(max(sin(t*(.35+h*.6)+h*61.),0.),18.);
  float pied=exp(-y*1.15),sol=exp(-y*9.);
  // l'usure éteint des cellules, puis ouvre des fissures
  float vit=t*(.5+2.2*us)+h*37.,mo=smoothstep(.30,1.,us)*.62,ete=step(h2(vec2(floor(vit),h*91.)),mo)*step(.06,us),vi=1.-ete*(.80-.35*h),fi=0.;if(us>.28){float ru=uTombe>0.?exp(u*3.5):0.;vec3 p=Q*1.75;p+=.16*sin(p.yzx*5.1+1.)+.07*sin(p.zxy*13.3)+.030*sin(p.yzx*31.);float e=fissure(p),q=max(ru,smoothstep(.10,.34,smoothstep(.28,1.05,us)*1.15-.55*(.5+.5*sin(dot(N,vec3(3.1,2.3,-2.7))+1.7)*cos(dot(N,vec3(-1.9,3.7,2.1))))));p+=.012*sin(p.zxy*71.);fi=(smoothstep(.012+fw*.02,.002,e)+.13*smoothstep(.13,0.,e))*q*(.75+.25*sin(t*6.+h*9.));}
  float al=smoothstep(.72,.95,us)*(.5+.5*sin(t*5.2));
  float I=(.030+.050*vo+.10*cr*(.35+pied))*vi+f*(.34+.30*cr+.16*vo)+f5*.62; // le voile et le liseré
  I+=fil*vi*(.040+.46*pied+.30*f+.75*ba+.30*re)+halo*vi*(.030+.16*pied)+re*vi*.050+ba*.040;
  I+=pied*(.10+.30*cr)+sol*.75+smoothstep(.16,.0,s)*.9;
  I+=w.x*(.42+2.2*fil+.7*halo)+w.z*(.34+1.5*fil+.4*h)+al*(.05+.25*fil);
  float et=0.;${etages}
  float bc=w.y*3.4+fi*1.25+et*.10;
  vec3 c=c0*I+c1*bc+c1*max(I-.85,0.)*.55;
  // chaque cellule est une facette à peine inclinée : le ciel et le soleil s'y prennent
  vec3 Nf=normalize(mix(Nn,norC(vC),.80)+(vec3(h2(vec2(h,1.)),h2(vec2(h,2.)),h2(vec2(h,3.)))-.5)*.075);Nf=dot(Nf,Vv)<0.?-Nf:Nf;float fr=.02+.98*pow(1.-max(dot(Nf,Vv),0.),5.);vec3 H=normalize(uSoleil+Vv);
  float mir=0.;if(uDos<.5){c+=ciel(reflect(-Vv,Nf),.12)*fr*.50*vi;c+=min(uSolC*pow(max(dot(Nf,H),0.),420.)*.55,vec3(.34))*vi*(.18+.82*pow(vE,2.5));}
  // la chair de l'onde et le bord de la coque plient ce qu'on voit derrière
  vec3 fo=vec3(0.);float k=0.;if(uDos<.5){vec3 g=vec3(dFdx(w.x*.9+w.y),dFdy(w.x*.9+w.y),0.);vec2 d=clamp(-g.xy*uEcran*.0011,-.030,.030)+(uV*vec4(Nn,0.)).xy*f5*.020;k=clamp(length(d)*85.,0.,1.)*step(.02,s);if(k>.01){vec2 a=d*.35;fo=vec3(texture(uFond,uv+d).r,texture(uFond,uv+d+a*.35).g,texture(uFond,uv+d+a*.7).b);}}
  float A=1.;if(uTombe>0.){ // devant le bord : la surcharge. Le champ clignote d'un bloc, des cellules lâchent, l'énergie file dans les joints vers la brèche, et le rouge vire au bleu électrique
    float q=smoothstep(0.,.12,uTombe),av=exp(u*4.6),pr=exp(u*30.),tr=floor(t*23.),cl=.40+.95*h2(vec2(tr,3.)),dc=acos(clamp(dot(N,uFaille),-1.,1.));vec3 el=vec3(.12,.60,1.);
    c=mix(c,vec3(.10,.50,1.10)*(dot(c,vec3(.36))+.03),clamp(av*1.3,0.,1.));c*=mix(1.,cl*(1.+.45*sin(vP.y*19.-t*46.)),q*.85);c*=1.-.85*step(h2(vec2(floor(t*13.+h*9.),h*31.)),.10*q+.50*av);
    float co=pow(.5+.5*sin(dc*26.+t*30.+h*2.),8.);c+=mix(c1,el,clamp(av*1.6,0.,1.))*fil*(.18*q*cl+.75*av+.55*co*q)+el*fil*2.2*pr+vec3(.45,.82,1.)*ec*(.9*q*cl+2.0*av)+el*halo*(.16*av+.22*co*q)+vec3(.55,.88,1.)*.9*pr*pr;}
  if(uDos>.5)c*=.42;c*=smoothstep(0.,.16,nv)*.45+.55;${fin}A*=uTombe>0.?1.:smoothstep(.015,.085,nv);
  float teinte=clamp(I*.16+f*.10+.03,0.,.45);o=vec4((fo*k+c)*A,(k+(1.-k)*teinte)*A);}`;
/** Les anneaux d'un contour : un cerceau de lumière au collet de la tour, à mi-hauteur et sous la tête, où courent des impulsions. */
const ANNEAUX = `{float aa=atan(N.z,N.x)/6.28318,sy=N.y,ky=uForme.y*uC.w,fy=max(fwidth(sy)*ky,1e-4);for(int i=0;i<3;i++){if(uEtages[i]<=0.)continue;float d=abs(sy-uEtages[i])*ky,co=fract(aa*(i==1?-3.:3.)+t*(.13+.05*float(i)));et+=(smoothstep(.026+fy,.008,d)*.80+.24*exp(-d*9.))*(.50+.95*pow(co,7.));}et*=vi;I+=et*.9;}`;
/** L'enceinte : ouverte en haut. Pas de bord net ni de flammes : ses dernières rangées s'éteignent cellule par cellule, en créneaux de lumière. */
const CRETE = `if(uForme.x<.99){float r=1.-vC.y/uForme.x,v=r-.035-.20*fract(h*5.7)*(.85+.15*sin(t*(1.1+h)+h*40.)),k2=smoothstep(-.012,.020,v),bo=smoothstep(.07,0.,v)*k2;c=c*k2+c0*bo*(fil*.75+halo*.35);A*=k2;}`;
export const BOUCLIER_V = sommet(RONDE), BOUCLIER_F = surface(RONDE, '', ''), CONTOUR_V = sommet(PROFIL), CONTOUR_F = surface(PROFIL, ANNEAUX, CRETE);
