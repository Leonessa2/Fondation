// D1719 : le bouclier d'énergie. Une membrane de plasma, d'un seul tenant : ni cellules, ni carreaux. Des courants y montent du sol, un liseré la
// borde ; au repos, on voit surtout au travers. Ce sont les coups qui la révèlent, chacun à la mesure de ce qu'il porte : une petite frappe y fait
// une ride et un frisson ; un gros tir l'enfonce, y lance une onde qui court loin, la fait trembler et vaciller tout entière (Preda).
import { COMMUN, F, V } from './cinema-programmes.js';

const nrm = (a) => { const l = Math.hypot(a[0], a[1], a[2]) || 1; return [a[0] / l, a[1] / l, a[2] / l]; };
/** Le nombre de coups que le bouclier montre à la fois. */
export const COUPS = 20;
/** D1719 : ce que le champ ressent. L : les coups en cours ; emoi : son trouble, de 0 à 1 ; vib : il ondule d'un bloc, comme une bulle ; flux : le
 *  temps de ses courants, plus rapides quand il s'use ou qu'on le frappe. */
export class Champ {
  constructor(forme) { this.f = forme; this.L = []; this.emoi = 0; this.vib = 0; this.vv = 0; this.axe = [-.8, .6, 0]; this.flux = 0; this.P = new Float32Array(COUPS * 4); this.A = new Float32Array(COUPS * 4); this.C = new Float32Array(COUPS * 4); this.D = new Float32Array(COUPS); }
  /** Un coup dans la direction n ; f : sa force (.2 une balle, 1 un gros obus, 1.5 un missile) ; c : la couleur du tir. */
  frappe(n, f, c = [.5, .8, 1]) {
    if (this.L.length >= COUPS) { let m = 1e9, j = 0; this.L.forEach((o, i) => { const v = o.f * (1 - o.t / o.d); if (v < m) { m = v; j = i; } }); if (m > f) return; this.L.splice(j, 1); }
    const g = Math.max(...c) || 1; this.L.push({ n: [...n], p: point(n, this.f), f, c: c.map((v) => v / g), t: .004, d: .50 + 1.45 * Math.min(1.5, f), s: (this.L.length * 7 + this.flux * 13) % 17 });
    this.emoi = Math.min(1, this.emoi + .75 * f * f * f + .02); if (f > .45) { const k = Math.min(1, f * f * .8); this.axe = nrm(this.axe.map((v, i) => v * (1 - k) + n[i] * k)); this.vv -= .16 * f * f; }
  }
  pas(dt, us = 0) {
    this.flux += dt * (1 + 1.4 * us + 2.2 * this.emoi); this.emoi *= Math.exp(-dt * 2.1); for (let i = 0; i < 4; i++) { const q = dt / 4; this.vv += (-260 * this.vib - 4.2 * this.vv) * q; this.vib += this.vv * q; } this.vib = Math.max(-.022, Math.min(.022, this.vib));
    let j = 0; for (const o of this.L) if ((o.t += dt) < o.d) this.L[j++] = o; this.L.length = j;
  }
  /** Les coups, comme les programmes les attendent ; R : le rayon du bouclier. */
  uniformes(R) {
    const { P, A, C, D } = this; this.L.forEach((o, i) => { const u = o.t / o.d, f = o.f, v = 1 - u, g = Math.min(1, f);
      P.set([o.p[0] * R, o.p[1] * R, o.p[2] * R, (3.0 + 5.2 * g) * (1 - Math.exp(-o.t * .8)) / .8], i * 4); // le milieu, et jusqu'où l'onde est allée
      A.set([Math.pow(f, 1.25) * v * v * Math.min(1, o.t * 16), 1 / (.20 + .40 * g + .22 * o.t), (1.15 * Math.exp(-o.t * (13 - 5 * g)) + .80 * v * v) * (.40 + .60 * f), 1 / (.15 + .72 * Math.min(1.3, f) * (.45 + .55 * Math.min(1, o.t * 5))) ** 2], i * 4); // l'onde : hauteur, finesse ; le cœur : chaleur, étendue
      C.set([...o.c, f * Math.pow(v, 1.4)], i * 4); D[i] = .62 * f * f * Math.cos(o.t * 11) * Math.exp(-o.t * 3.6) * Math.min(1, o.t * 22); });
    return { uCoups: P, uCoupsF: A, uCoupsC: C, uCoupsD: D, uNb: this.L.length, uVib: [...this.axe, this.vib], uFlux: this.flux, uEmoi: this.emoi };
  }
}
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
/** Ce point est-il derrière la membrane ? (depuis le centre, en rayons) */
export function dedans(x, y, z, f) { if (!f) return x * x + y * y + z * z < 1; if (y > f.h || y < -.2) return false; const T = f.T; let k = 0; while (k < NP - 2 && T[k * 4 + 5] < y) k++; k *= 4; const w = Math.max(0, Math.min(1, (y - T[k + 1]) / (T[k + 5] - T[k + 1] || 1))); return Math.hypot(x, z) < T[k] + (T[k + 4] - T[k]) * w; }
/** La coque d'un contour : un tour régulier, monté le long du profil. */
export function gaine(f, fin = 1) {
  const N = Math.round(132 * fin), M = Math.round(34 * fin), haut = f.ouvert ? f.s1 : 1, V = [], I = []; for (let j = 0; j <= M; j++) { const s = S0 + (j / M) * (haut - S0), q = Math.sqrt(Math.max(0, 1 - s * s)) || 1e-4; for (let i = 0; i <= N; i++) { const a = (i / N) * 6.283185307; V.push(Math.cos(a) * q, s, Math.sin(a) * q); if (i && j) { const d = j * (N + 1) + i, b = d - N - 1; I.push(b - 1, d - 1, b, b, d - 1, d); } } }
  return { V: new Float32Array(V), I: new Uint16Array(I) };
}
/** La coque ronde : une sphère géodésique, sans pôle ni pincement. f : sa finesse ; bas : où elle s'arrête sous terre. */
export function coque(f = 34, bas = -.13) {
  const p = (1 + Math.sqrt(5)) / 2, S = [[-1, p, 0], [1, p, 0], [-1, -p, 0], [1, -p, 0], [0, -1, p], [0, 1, p], [0, -1, -p], [0, 1, -p], [p, 0, -1], [p, 0, 1], [-p, 0, -1], [-p, 0, 1]].map(nrm);
  const T = [[0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8], [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1]];
  const V = [], I = [], vu = new Map(), met = (q) => { const k = q.map((v) => Math.round(v * 1e4)).join(); let i = vu.get(k); if (i === undefined) { vu.set(k, (i = V.length / 3)); V.push(...q); } return i; };
  for (const [a, b, c] of T) { const G = []; for (let i = 0; i <= f; i++) { G[i] = []; for (let j = 0; j <= f - i; j++) { const k = f - i - j; G[i][j] = nrm([0, 1, 2].map((q) => (S[a][q] * k + S[b][q] * i + S[c][q] * j) / f)); } }
    for (let i = 0; i < f; i++) for (let j = 0; j < f - i; j++) for (const t of [[G[i][j], G[i + 1][j], G[i][j + 1]], ...(j < f - i - 1 ? [[G[i + 1][j], G[i + 1][j + 1], G[i][j + 1]]] : [])]) if (Math.max(t[0][1], t[1][1], t[2][1]) > bas) I.push(...t.map(met)); }
  return { V: new Float32Array(V), I: new Uint16Array(I) };
}
/** La forme de la coque, vue des programmes : le point et la normale dans une direction n. */
const RONDE = `vec3 surC(vec3 n){return n;}vec3 norC(vec3 n){return n;}
`, PROFIL = `uniform vec4 uProfil[${NP}];uniform vec3 uEtages;uniform vec2 uForme;
vec4 profC(float s){float x=clamp((s+.07)/(uForme.x+.07),0.,.9999)*${NP - 1}.;int i=int(x);return mix(uProfil[i],uProfil[i+1],x-float(i));}
vec3 surC(vec3 n){vec4 p=profC(n.y);vec2 a=n.xz/max(length(n.xz),1e-5);return vec3(a.x*p.x,p.y,a.y*p.x);}
vec3 norC(vec3 n){vec4 p=profC(n.y);vec2 a=n.xz/max(length(n.xz),1e-5);return normalize(vec3(a.x*p.z,p.w+1e-5,a.y*p.z));}
`;
/** Ce que les coups font à la membrane en un point P (depuis le centre) : r.x la hauteur de l'onde, r.y la chaleur du cœur, r.z le trouble laissé
 *  derrière elle ; g sa pente ; co la couleur des tirs. */
const ONDE = `uniform vec4 uCoups[${COUPS}],uCoupsF[${COUPS}],uCoupsC[${COUPS}],uC;uniform int uNb;
vec3 onde(vec3 P,out vec3 g,out vec3 co){vec3 r=vec3(0.);g=vec3(0.);co=vec3(0.);for(int i=0;i<uNb;i++){vec4 a=uCoups[i],b=uCoupsF[i],c=uCoupsC[i];vec3 v=P-a.xyz;float d=length(v),x=(d-a.w)*b.y,e=x>0.?exp(-x*x*2.6):exp(x*.60),q=exp(-d*d*b.w)*b.z;
  r+=vec3(e*b.x*cos(x*2.7),q,c.w*(1.-smoothstep(a.w*.35,a.w+.5,d)));g-=v/max(d,.05)*(e*b.x*sin(x*2.7)*2.7*b.y);co+=c.rgb*q;}return r;}
`;
const PASSE = `uniform vec3 uFaille;
float passe(vec3 c){return .10+1.35*pow(acos(clamp(dot(c,uFaille),-1.,1.))/3.14159,.80)+.13*sin(dot(c,vec3(5.1,3.3,-4.2))+1.)*sin(dot(c,vec3(-3.7,4.9,2.6))+2.);}
`;
const sommet = (forme) => V + forme + ONDE + PASSE + `layout(location=0)in vec3 aP;uniform mat4 uVP;uniform float uCoupsD[${COUPS}];uniform vec4 uVib;uniform float uTombe,uTps;out vec3 vP,vN;
void main(){vN=aP;vec3 n=norC(aP),q=surC(aP)*uC.w,g,co;vec3 w=onde(q,g,co);float h=.20*w.x;for(int i=0;i<uNb;i++){vec3 v=q-uCoups[i].xyz;h-=uCoupsD[i]*exp(-dot(v,v)*uCoupsF[i].w*.42);}
  float a=dot(aP,uVib.xyz);h+=uC.w*uVib.w*(1.5*a*a-.5)*smoothstep(-.02,.25,aP.y); /* un gros coup : la bulle entière s'écrase, puis revient */
  if(uTombe>0.){float u=uTombe-passe(aP);h+=uC.w*(.032*exp(-pow((u+.05)*8.,2.))+.0035*sin(uTps*75.+aP.y*30.)*smoothstep(-.45,-.05,u)*step(u,0.));}
  vP=uC.xyz+q+n*h;gl_Position=uVP*vec4(vP,1.);}`;
/** etages : les anneaux d'un contour ; fin : comment son haut s'éteint. FIN : faux sur un petit appareil (voir LEGER), qui se passe des détails. */
const surface = (forme, etages, fin) => F + COMMUN + forme + ONDE + PASSE + `in vec3 vP,vN;uniform sampler2D uProf,uFond;uniform vec2 uEcran;uniform float uForce,uTombe,uDos,uFlux,uEmoi;uniform mat4 uV;out vec4 o;
const bool FIN=true;
/* du bruit sans grain : lu dans une image déjà réduite */
vec4 lis(vec3 p,vec3 w,float l){return textureLod(uBruit,p.yz,l)*w.x+textureLod(uBruit,p.xz,l)*w.y+textureLod(uBruit,p.xy,l)*w.z;}
float h2(vec2 p){return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5);}
void main(){vec2 uv=gl_FragCoord.xy/uEcran;float prof=texture(uProf,uv).r,z=-(uV*vec4(vP,1.)).z,s=prof-z;if(s<0.)discard;
  vec3 N=normalize(vN),Nn=norC(N),Q=surC(N),Vv=normalize(uOeil-vP),wt=tri(Nn),g,co;float t=uFlux,us=1.-uForce,y=max(vP.y-solH(vP.xz),0.);
  vec3 w=onde(Q*uC.w,g,co);float nv=abs(dot(normalize(Nn-g*.10),Vv));
  // la couleur suit l'usure, d'un seul tenant : bleu, lilas, rose-rouge. c0 : la membrane ; c1 : ses courants ; c2 : ce qui brûle
  float k1=smoothstep(.18,.58,us),k2=smoothstep(.55,.95,us);vec3 c0=mix(mix(vec3(.035,.30,1.),vec3(.34,.17,1.),k1),vec3(1.,.040,.075),k2),c1=mix(mix(vec3(.16,.74,1.),vec3(.68,.46,1.),k1),vec3(1.,.27,.16),k2),c2=mix(vec3(.72,.93,1.),vec3(1.,.80,.62),k2);
  // le plasma : deux nappes qui montent et glissent l'une sur l'autre ; là où elles se croisent, un courant. Les coups les bousculent.
  vec3 de=vec3(.26,-1.,.19)*t*.030;float n0=lis(Q*.52+de*.45,wt,2.).r;vec3 p1=Q*vec3(1.30,.60,1.30)+(n0-.5)*.62-g*.050;
  float a=lis(p1+de*1.7,wt,1.5).r,b=lis(p1*1.31-de*.8+.37,wt,1.5).r,q=1.-abs(a-b)*mix(7.5,5.,min(w.z,1.)),fil=pow(max(q,0.),5.),fin=pow(max(q,0.),22.),vo=smoothstep(.34,.66,n0*.45+b*.55);
  float f=pow(1.-nv,2.6),f5=pow(1.-nv,7.);
  // le pied : la membrane sort du sol, des langues de plasma y montent
  float la=lis(vec3(Q.x*3.1,Q.y*.62-t*.10,Q.z*3.1),wt,1.).r,pied=exp(-y*.95),langue=smoothstep(.0,.42,la*1.75-.52-y*.34)*exp(-y*.28);
  // une nappe de lumière monte de temps en temps du sol au sommet, au bord brouillé
  float bal=fract(uTps*.072)*1.7-.3,ba=exp(-pow((N.y+(n0-.5)*.55-bal)*6.5,2.))*smoothstep(-.3,.1,bal)*smoothstep(1.4,1.,bal);
  // l'usure : la membrane s'amincit par plaques qui s'ouvrent et se referment, et leur bord brûle
  float trou=0.,bord=0.;if(us>.22){float th=mix(.80,.505,smoothstep(.22,1.,us)),m=lis(Q*.92+de*.7+vec3(.3),wt,1.).r*.72+a*.28,l=m-th;trou=smoothstep(-.012,.030,l)*(1.-min(w.y,1.));bord=exp(-abs(l)*95.)*(.35+.65*smoothstep(.40,.62,b))*smoothstep(.22,.45,us);}
  float vi=1.-.86*trou,I=(.020+.050*vo+fil*(.050+.20*pied+.26*f+.20*ba)+ba*.030)*vi+f*(.27+.20*fil+.12*vo)*(1.-.45*trou)+f5*.95;
  I+=pied*(.055+.10*vo)*vi+langue*(.13+.26*fil)+exp(-y*7.)*.85+smoothstep(.18,.0,s)*.9;
  float bc=fin*(.10+.55*pied+.45*f+.35*ba)*vi+bord*.62+langue*langue*.10;
  // l'onde : sa crête luit, son creux s'assombrit ; derrière elle le plasma reste excité
  float cre=max(w.x,0.);I+=cre*(.62+.9*fil)+w.z*(.045+.50*fil);bc+=cre*cre*.75+w.z*fin*1.1;
  float et=0.;${etages}
  // la foudre : quand le champ rompt, des filaments qui sautent partout d'un endroit à l'autre
  float ec=0.;if(FIN&&uTombe>0.){float tr=floor(uTps*19.);vec3 pe=Q*.62+vec3(h2(vec2(tr,1.)),h2(vec2(tr,2.)),h2(vec2(tr,3.)))+(lis(Q*2.2,wt,4.).rgb-.5)*.085+(lis(Q*6.,wt,3.5).rgb-.5)*.026;float ez=abs(lis(pe,wt,5.6).r-.5);ec=(smoothstep(.0050,.0008,ez)+.16*smoothstep(.028,.0,ez))*smoothstep(.44,.54,lis(pe*1.7+.4,wt,5.).r);}
  vec3 c=c0*I+c1*bc+c1*max(I-.85,0.)*.55;
  // le cœur du coup : blanc au milieu, de la couleur du tir autour, déchiré par le plasma en refroidissant
  if(w.y>.002){float gr=lis(Q*3.4+de*3.,wt,1.).r,dc=clamp(w.y*(.40+1.25*gr)-(1.-min(w.y,1.))*(.10+.75*(1.-gr)),0.,1.65);vec3 tc=co/max(max(co.r,max(co.g,co.b)),1e-4);c+=mix(c1,tc,.55)*dc*(1.05+fil)+c2*pow(dc,3.)*.50+mix(c0,tc,.4)*w.y*.22;}
  // le ciel et le soleil s'y prennent à peine : c'est de la lumière, pas du verre
  vec3 Nf=normalize(Nn-g*.32+(vec3(a,b,la)-.5)*.10);Nf=dot(Nf,Vv)<0.?-Nf:Nf;if(uDos<.5){c+=ciel(reflect(-Vv,Nf),.35)*(.012+.30*pow(1.-max(dot(Nf,Vv),0.),5.))*vi;c+=min(uSolC*pow(max(dot(Nf,normalize(uSoleil+Vv)),0.),160.)*(.05+.22*min(length(g),1.)),vec3(.30))*vi;}
  // tout le champ vacille après un gros coup : il faiblit, reprend, faiblit encore
  float va=uEmoi*(.5+.5*sin(uTps*37.+n0*5.))*(.5+.5*sin(uTps*23.+1.7));c*=1.+uEmoi*.42-va*1.05;c*=1.+.22*k2*sin(uTps*9.+n0*9.);
  // l'onde, le cœur et le bord de la coque plient ce qu'on voit derrière
  vec3 fo=vec3(0.);float k=0.;if(uDos<.5){vec3 gv=(uV*vec4(g,0.)).xyz,nn=(uV*vec4(Nn,0.)).xyz;vec2 d=(-gv.xy*.15+nn.xy*(f5*.42-w.y*.10)+(vec2(a,b)-.5)*.10*(w.z+.25*fil))/max(z,1.)*vec2(uEcran.y/uEcran.x,1.);d=clamp(d,-.045,.045);k=clamp(length(d)*uEcran.y*.9,0.,1.)*step(.02,s);if(k>.01){vec2 e=d*.30;fo=vec3(texture(uFond,uv+d).r,texture(uFond,uv+d+e*.5).g,texture(uFond,uv+d+e).b);}}
  float A=1.;if(uTombe>0.){ // D1702 : la rupture, en énergie pure. Le trou part du point percé et gagne toute la coque.
    float dn=.40*(n0-.5)+.34*(a-.5)+.20*(la-.5),u=uTombe-passe(N)+dn,av=exp(min(u,0.)*4.6),q=smoothstep(0.,.12,uTombe);vec3 el=vec3(.10,.55,1.),bl=vec3(.55,.88,1.);
    if(u>0.){ // derrière le bord : la membrane est brûlée ; il en reste des lambeaux de plasma, qui se rétractent, crépitent et s'éteignent
      if(u>1.15)discard;float m=b*.62+la*.38,l=m-(.47+.22*u),lam=smoothstep(.0,.05,l)*(1.-smoothstep(.55,1.1,u)),br=exp(-abs(l)*70.)*(1.-smoothstep(.45,1.05,u)),cl=.45+.55*step(.35,h2(vec2(floor(uTps*24.),floor(n0*9.))));
      c=el*lam*(.16+.55*fil)*exp(-u*1.6)*cl+mix(bl,el,min(u*2.,1.))*br*1.5*exp(-u*1.9)*cl+bl*3.4*exp(-u*75.)+el*1.35*exp(-u*13.)*(.3+1.3*b)+bl*ec*1.9*exp(-u*4.5);fo=vec3(0.);k=0.;
    }else{ // devant : la surcharge. Le champ clignote d'un bloc, l'énergie file vers la brèche, le rouge vire au bleu électrique
      float cl=.40+.95*h2(vec2(floor(uTps*23.),3.)),dc=acos(clamp(dot(N,uFaille),-1.,1.)),cou=pow(.5+.5*sin(dc*24.+uTps*30.+n0*9.),6.);
      c=mix(c,vec3(.10,.50,1.10)*(dot(c,vec3(.36))+.03),clamp(av*1.3,0.,1.))*mix(1.,cl,q*.85);c+=mix(c1,el,clamp(av*1.6,0.,1.))*(fil*(.20*q*cl+.95*av+.60*cou*q)+cou*q*.10)+bl*(ec*(.8*q*cl+1.6*av)+1.1*exp(u*42.));}}
  if(uDos>.5)c*=.42*mix(.14,1.,smoothstep(5.,17.,z)); /* vue du dedans, la membrane toute proche s'efface devant ce qu'on regarde */ c*=smoothstep(0.,.16,abs(dot(Nn,Vv)))*.45+.55;${fin}if(uTombe<=0.)A*=smoothstep(.010,.075,abs(dot(Nn,Vv)));
  A*=smoothstep(.0,.045,s);float te=clamp(I*.17+f*.10+min(w.y,1.)*.25+.02,0.,.5);if(uTombe>0.&&k<=0.&&fo==vec3(0.)&&uTombe>passe(N))te=0.;o=vec4((fo*k+c)*A,(k+(1.-k)*te)*A);}`;
/** Les anneaux d'un contour : un cerceau de lumière au collet de la tour, à mi-hauteur et sous la tête, où courent des impulsions. */
const ANNEAUX = `{float aa=atan(N.z,N.x)/6.28318,sy=N.y,ky=uForme.y*uC.w,fy=max(fwidth(sy)*ky,1e-4);for(int i=0;i<3;i++){if(uEtages[i]<=0.)continue;float d=abs(sy-uEtages[i])*ky,co=fract(aa*(i==1?-3.:3.)+t*(.13+.05*float(i)));et+=(smoothstep(.026+fy,.008,d)*.80+.24*exp(-d*9.))*(.50+.95*pow(co,7.));}et*=vi;I+=et*.9;bc+=et*.10;}`;
/** L'enceinte : ouverte en haut. Pas de bord net : elle s'effile en rideaux de lumière, comme une aurore, plus hauts ici, plus bas là. */
const CRETE = `if(uForme.x<.99){float r=1.-N.y/uForme.x;vec2 an=N.xz/max(length(N.xz),1e-4);float ri=lis(vec3(an.x*1.9,uTps*.012,an.y*1.9),wt,1.).r,ra=lis(vec3(an.x*7.,uTps*.030+N.y*.12,an.y*7.),wt,1.).r,v=r-.46*(ri-.30)-.20*(ra-.5),k3=smoothstep(.0,.34,v)*(.55+.45*smoothstep(.0,.5,v)+.35*(ra-.5));c*=k3;k*=smoothstep(.1,.4,v);fo*=smoothstep(.1,.4,v);A*=smoothstep(.0,.12,v);}`;
export const BOUCLIER_V = sommet(RONDE), BOUCLIER_F = surface(RONDE, '', ''), CONTOUR_V = sommet(PROFIL), CONTOUR_F = surface(PROFIL, ANNEAUX, CRETE);
