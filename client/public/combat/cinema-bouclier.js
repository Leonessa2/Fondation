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
/** Ce qu'un coup fait à la surface en un point de direction N : la hauteur de l'onde, la lueur du cœur, l'éclat des cellules. */
const ONDE = `uniform vec4 uCoups[${COUPS}];uniform vec4 uC;
vec3 onde(vec3 N,vec3 Ce){vec3 r=vec3(0.);for(int i=0;i<${COUPS};i++){vec4 q=uCoups[i];if(q.w<=0.||q.w>1.)continue;float f=length(q.xyz);vec3 n=q.xyz/f;float d=length(N-n)*uC.w,e=length(Ce-n)*uC.w,a=1.-q.w,R=q.w*(2.2+3.4*f),l=(d-R)/(.16+.30*q.w);r.x+=exp(-l*l)*a*a*f;r.y+=exp(-d*d*(3.2-1.7*f))*a*a*a*f;r.z+=exp(-e*(1.35-.55*f))*a*a*f*(1.-smoothstep(R*.9,R*1.15+.2,e));}return r;}
`;
const PASSE = `uniform vec3 uFaille;
float passe(vec3 c){return .10+1.35*pow(acos(clamp(dot(c,uFaille),-1.,1.))/3.14159,.80)+.13*sin(dot(c,vec3(5.1,3.3,-4.2))+1.)*sin(dot(c,vec3(-3.7,4.9,2.6))+2.);}
`;
export const BOUCLIER_V = V + ONDE + PASSE + `layout(location=0)in vec3 aP;layout(location=1)in vec3 aC;layout(location=2)in vec2 aE;uniform mat4 uVP;uniform float uTombe,uTps,uForce;out vec3 vP,vN;flat out vec3 vC;out float vE;flat out vec2 vH;
void main(){vN=aP;vC=aC;vE=aE.x;float h=aE.y,u=-9.;vec3 w=onde(aP,aC),p=aP*uC.w*(1.+.0016*(1.-aE.x)*sin(uTps*1.3+h*40.))+aP*(-.10*w.y+.050*w.x);
  /* D1702 : la coque se gonfle au passage du bord. Derrière lui, une cellule sur trois se détache : un hexagone de lumière, creux, qui
     s'écarte, monte et rétrécit. Ce n'est pas un éclat : rien ne pèse, rien ne tombe. */
  if(uTombe>0.){u=uTombe-passe(aC);float v=max(u-.03,0.),r=fract(h*13.);float ub=uTombe-passe(aP);p+=aP*uC.w*(.030*exp(-pow((ub+.05)*8.,2.))+.0035*sin(uTps*75.+aP.y*30.)*smoothstep(-.45,-.05,ub)*step(ub,0.));
    if(h>.64&&v>0.){vec3 c=aC*uC.w;p=c+(p-c)*(1.-.80*smoothstep(.05,1.,v*(.75+.5*r)));p+=aC*(.8+1.5*r)*v+vec3(0.,.75*v*v,0.)+.16*v*vec3(sin(uTps*3.1+h*50.),0.,cos(uTps*2.7+h*31.));}}
  vP=uC.xyz+p;vH=vec2(h,u);gl_Position=uVP*vec4(vP,1.);}`;
export const BOUCLIER_F = F + COMMUN + ONDE + PASSE + `in vec3 vP,vN;flat in vec3 vC;in float vE;flat in vec2 vH;uniform sampler2D uProf,uFond;uniform vec2 uEcran;uniform float uForce,uTombe,uDos;uniform mat4 uV;out vec4 o;
/* du bruit sans grain : lu dans une image déjà réduite */
vec4 lis(vec3 p,vec3 w,float l){return textureLod(uBruit,p.yz,l)*w.x+textureLod(uBruit,p.xz,l)*w.y+textureLod(uBruit,p.xy,l)*w.z;}
float h2(vec2 p){return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5);}
vec3 h33(vec3 p){return fract(sin(vec3(dot(p,vec3(127.1,311.7,74.7)),dot(p,vec3(269.5,183.3,246.1)),dot(p,vec3(113.5,271.9,124.6))))*43758.5);}
/* Les fissures : les joints d'un pavage irrégulier de la coque, comme une vitre qui se fend. */
float fissure(vec3 p){vec3 b=floor(p-.5),m=vec3(9.);float A=9.,B=9.;for(int i=0;i<8;i++){vec3 c=b+vec3(i&1,(i>>1)&1,i>>2),q=c+.15+.7*h33(c)-p;float d=dot(q,q);if(d<A){B=A;A=d;}else if(d<B)B=d;}return sqrt(B)-sqrt(A);}
void main(){vec2 uv=gl_FragCoord.xy/uEcran;float prof=texture(uProf,uv).r,z=-(uV*vec4(vP,1.)).z,s=prof-z;if(s<0.)discard;
  vec3 N=normalize(vN),Vv=normalize(uOeil-vP);
  float u=-9.,ec=0.;if(uTombe>0.){ // D1702 : la rupture, en énergie pure
    float h=vH.x,fw=max(fwidth(vE),1e-4),t=uTps;vec3 wt=tri(N),wa=lis(N*1.9,wt,3.).rgb-.5,pe=N*.62+vec3(h2(vec2(floor(t*17.),1.)),h2(vec2(floor(t*17.),2.)),h2(vec2(floor(t*17.),3.)))+wa*.17+(lis(N*7.,wt,3.).rgb-.5)*.035;float n1=lis(N*1.5,wt,3.).r,n2=lis(N*4.7+.2,wt,2.6).r,ez=abs(lis(pe,wt,4.).r-.5);
    ec=(smoothstep(.0075,.001,ez)+.14*smoothstep(.040,.0,ez))*smoothstep(.44,.56,lis(pe*1.9+.4,wt,4.).r);u=uTombe-passe(N)+.46*(n1-.5)+.24*(n2-.5);
    if(u>0.){if(u>1.25)discard; // derrière le bord : la membrane est brûlée, la trame reste un instant allumée, crépite et s'éteint
      float a=fract(h*7.13),lib=step(.64,h),fil=smoothstep(1.-.050-fw*1.5,1.-.012,vE)*smoothstep(1.6,.35,fw),fl=.35+.65*step(.42,h2(vec2(floor(t*27.+h*9.),h*77.))),vie=mix(smoothstep(.0,.10,.06+.62*n2*(.6+.8*a)-u),1.-smoothstep(.40+.45*a,.62+.55*a,u),lib);
      vec3 cy=vec3(.15,.66,1.),bl=vec3(.03,.22,1.),c=mix(bl,cy,exp(-u*2.2))*(fil*2.3*exp(-u*1.3)+pow(vE,8.)*.30*exp(-u*3.)+lib*.06*exp(-u*2.))*fl*vie;
      c+=vec3(.55,.88,1.)*4.6*exp(-u*78.)+bl*1.1*exp(-u*15.)*(.25+1.5*n2)+cy*(1.6*ec*exp(-u*7.)+step(.92,h)*.8*exp(-u*11.));o=vec4(c*smoothstep(-.01,.05,s)*(uDos>.5?.45:1.),0.);return;}}
  float nv=abs(dot(N,Vv)),f=pow(1.-nv,3.),f5=f*pow(1.-nv,2.),us=1.-uForce,h=vH.x,t=uTps,y=max(vP.y-solH(vP.xz),0.);
  // la couleur suit l'usure, d'un seul tenant : bleu, lilas, rose-rouge
  vec3 bl=vec3(.05,.38,1.),cy=vec3(.26,.86,1.),li=vec3(.46,.22,1.),ro=vec3(1.,.045,.070),c0=mix(mix(bl,li,smoothstep(.18,.58,us)),ro,smoothstep(.55,.95,us)),c1=mix(mix(cy,vec3(.80,.62,1.),smoothstep(.18,.58,us)),vec3(1.,.36,.19),smoothstep(.55,.95,us));
  vec3 w=onde(N,vC);if(uTombe>0.)w.x+=.34*exp(-pow((uTombe-passe(N)+.07)*14.,2.));float fw=max(fwidth(vE),1e-4),lo=smoothstep(.55,.12,fw),
    fil=mix(.10,smoothstep(1.-.030-fw*1.4,1.-.012,vE),lo),halo=pow(vE,7.)*lo;
  // l'énergie monte du sol en voiles : deux bruits qui se déforment, et leurs crêtes
  vec3 wt=tri(N);float n1=b3(N*1.15+vec3(0.,-t*.030,0.),wt).r,n2=b3(N*2.6+vec3(n1*.35,-t*.055*(1.+us),n1*.2),wt).g,cr=pow(1.-abs(n2*2.-1.),6.),vo=smoothstep(.35,.85,n1*.55+n2*.55);
  // une passe de lumière balaie la coque de bas en haut ; quelques cellules respirent seules
  float bal=fract(t*.085)*1.5-.25,ba=exp(-pow((N.y-bal)*9.,2.))*smoothstep(-.2,.05,bal),re=pow(max(sin(t*(.35+h*.6)+h*61.),0.),18.);
  float pied=exp(-y*1.15),sol=exp(-y*9.);
  // l'usure éteint des cellules, puis ouvre des fissures
  float vit=t*(.5+2.2*us)+h*37.,mo=smoothstep(.30,1.,us)*.62,ete=step(h2(vec2(floor(vit),h*91.)),mo)*step(.06,us),vi=1.-ete*(.80-.35*h),fi=0.;if(us>.28){float ru=uTombe>0.?exp(u*3.5):0.;vec3 p=N*1.75;p+=.16*sin(p.yzx*5.1+1.)+.07*sin(p.zxy*13.3)+.030*sin(p.yzx*31.);float e=fissure(p),q=max(ru,smoothstep(.10,.34,smoothstep(.28,1.05,us)*1.15-.55*(.5+.5*sin(dot(N,vec3(3.1,2.3,-2.7))+1.7)*cos(dot(N,vec3(-1.9,3.7,2.1))))));p+=.012*sin(p.zxy*71.);fi=(smoothstep(.012+fw*.02,.002,e)+.13*smoothstep(.13,0.,e))*q*(.75+.25*sin(t*6.+h*9.));}
  float al=smoothstep(.72,.95,us)*(.5+.5*sin(t*5.2));
  float I=(.030+.050*vo+.10*cr*(.35+pied))*vi+f*(.34+.30*cr+.16*vo)+f5*.62; // le voile et le liseré
  I+=fil*vi*(.040+.46*pied+.30*f+.75*ba+.30*re)+halo*vi*(.030+.16*pied)+re*vi*.050+ba*.040;
  I+=pied*(.10+.30*cr)+sol*.75+smoothstep(.16,.0,s)*.9;
  I+=w.x*(.42+2.2*fil+.7*halo)+w.z*(.34+1.5*fil+.4*h)+al*(.05+.25*fil);
  float bc=w.y*3.4+fi*1.25;
  vec3 c=c0*I+c1*bc+c1*max(I-.85,0.)*.55;
  // chaque cellule est une facette à peine inclinée : le ciel et le soleil s'y prennent
  vec3 Nf=normalize(mix(N,vC,.80)+(vec3(h2(vec2(h,1.)),h2(vec2(h,2.)),h2(vec2(h,3.)))-.5)*.075);Nf=dot(Nf,Vv)<0.?-Nf:Nf;float fr=.02+.98*pow(1.-max(dot(Nf,Vv),0.),5.);vec3 H=normalize(uSoleil+Vv);
  float mir=0.;if(uDos<.5){c+=ciel(reflect(-Vv,Nf),.12)*fr*.50*vi;c+=min(uSolC*pow(max(dot(Nf,H),0.),420.)*.55,vec3(.34))*vi*(.18+.82*pow(vE,2.5));}
  // la chair de l'onde et le bord de la coque plient ce qu'on voit derrière
  vec3 fo=vec3(0.);float k=0.;if(uDos<.5){vec3 g=vec3(dFdx(w.x*.9+w.y),dFdy(w.x*.9+w.y),0.);vec2 d=clamp(-g.xy*uEcran*.0011,-.030,.030)+(uV*vec4(N,0.)).xy*f5*.020;k=clamp(length(d)*85.,0.,1.)*step(.02,s);if(k>.01){vec2 a=d*.35;fo=vec3(texture(uFond,uv+d).r,texture(uFond,uv+d+a*.35).g,texture(uFond,uv+d+a*.7).b);}}
  float A=1.;if(uTombe>0.){ // devant le bord : la surcharge. Le champ clignote d'un bloc, des cellules lâchent, l'énergie file dans les joints vers la brèche, et le rouge vire au bleu électrique
    float q=smoothstep(0.,.12,uTombe),av=exp(u*4.6),pr=exp(u*30.),tr=floor(t*23.),cl=.40+.95*h2(vec2(tr,3.)),dc=acos(clamp(dot(N,uFaille),-1.,1.));vec3 el=vec3(.12,.60,1.);
    c=mix(c,vec3(.10,.50,1.10)*(dot(c,vec3(.36))+.03),clamp(av*1.3,0.,1.));c*=mix(1.,cl*(1.+.45*sin(vP.y*19.-t*46.)),q*.85);c*=1.-.85*step(h2(vec2(floor(t*13.+h*9.),h*31.)),.10*q+.50*av);
    float co=pow(.5+.5*sin(dc*26.+t*30.+h*2.),8.);c+=mix(c1,el,clamp(av*1.6,0.,1.))*fil*(.18*q*cl+.75*av+.55*co*q)+el*fil*2.2*pr+vec3(.45,.82,1.)*ec*(.9*q*cl+2.0*av)+el*halo*(.16*av+.22*co*q)+vec3(.55,.88,1.)*.9*pr*pr;}
  if(uDos>.5)c*=.42;c*=smoothstep(0.,.16,nv)*.45+.55;A*=uTombe>0.?1.:smoothstep(.015,.085,nv);
  float teinte=clamp(I*.16+f*.10+.03,0.,.45);o=vec4((fo*k+c)*A,(k+(1.-k)*teinte)*A);}`;
