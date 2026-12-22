// D1499 : le bouclier d'énergie. Une coque de cellules : la sphère géodésique donne des hexagones réguliers (et douze pentagones), sans
// pôle ni pincement. Chaque cellule est une pièce : elle réfléchit, s'allume sous un coup, s'éteint quand le bouclier s'use, et se
// détache quand il rompt. Au repos, on voit surtout au travers ; ce sont les bords, le sol et les coups qui le révèlent.
import { COMMUN, F, V } from './cinema-programmes.js';

const nrm = (a) => { const l = Math.hypot(a[0], a[1], a[2]) || 1; return [a[0] / l, a[1] / l, a[2] / l]; };
/** Le nombre de coups que le bouclier garde en mémoire. */
export const COUPS = 24;
/** D1700 : la rupture. La coque se fend en plaques, de tailles inégales : leur milieu et un tirage. La bataille s'en sert aussi, pour les
 *  étincelles et la poussière là où chacune touche le sol. */
export const PLAQUES = (() => { let g = 97; const r = () => (g = (g * 16807) % 2147483647) / 2147483647, L = []; for (let i = 0; i < 60; i++) { const y = -.10 + 1.09 * ((i + .5) / 60), a = i * 2.39996 + (r() - .5) * .9, q = Math.sqrt(Math.max(0, 1 - y * y)); L.push({ c: nrm([Math.cos(a) * q, y + (r() - .5) * .10, Math.sin(a) * q]), h: r(), p: .55 + r() ** 1.6 * 1.3 }); } return L; })();
const CHUTE = 2.3;
/** La course d'une plaque : quand elle se détache, sa vitesse, quand elle touche le sol. R : rayon ; bas : hauteur du sol sous le centre. Mêmes formules que BOUCLIER_V. */
export function course(c, h, faille, R, bas) { const d = Math.acos(Math.max(-1, Math.min(1, c[0] * faille[0] + c[1] * faille[1] + c[2] * faille[2]))) / Math.PI, k = .30 + .75 * h + 1.5 * Math.exp(-d * 7), v = [c[0] * k, c[1] * k + .20 + .35 * h, c[2] * k], t0 = .05 + .80 * d + .10 * h; return { t0, v, tl: (v[1] + Math.sqrt(v[1] * v[1] + 2 * CHUTE * Math.max(c[1] * R - bas, 0))) / CHUTE }; }
/** La coque : par sommet, sa direction, celle du milieu de sa cellule, sa place dans la cellule (0 au milieu, 1 au bord), un tirage, la
 *  plaque qui l'emporte (milieu, tirage ; 1 de plus pour une cellule qui part seule), et si ce coin borde la plaque. f : finesse. */
export function coque(f = 15, bas = -.13) {
  const p = (1 + Math.sqrt(5)) / 2, S = [[-1, p, 0], [1, p, 0], [-1, -p, 0], [1, -p, 0], [0, -1, p], [0, 1, p], [0, -1, -p], [0, 1, -p], [p, 0, -1], [p, 0, 1], [-p, 0, -1], [-p, 0, 1]].map(nrm);
  const T = [[0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8], [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1]];
  const P = [], vu = new Map(), met = (q) => { const k = q.map((v) => Math.round(v * 1e4)).join(); let i = vu.get(k); if (i === undefined) { vu.set(k, (i = P.length)); P.push({ p: q, c: [] }); } return i; };
  for (const [a, b, c] of T) { const G = []; for (let i = 0; i <= f; i++) for (let j = 0; j <= f - i; j++) { const k = f - i - j; (G[i] ||= [])[j] = met(nrm([0, 1, 2].map((q) => (S[a][q] * k + S[b][q] * i + S[c][q] * j) / f))); }
    for (let i = 0; i < f; i++) for (let j = 0; j < f - i; j++) { const tri = [[G[i][j], G[i + 1][j], G[i][j + 1]]]; if (j < f - i - 1) tri.push([G[i + 1][j], G[i + 1][j + 1], G[i][j + 1]]); for (const t of tri) { const m = nrm([0, 1, 2].map((q) => P[t[0]].p[q] + P[t[1]].p[q] + P[t[2]].p[q])); m.v = t; for (const v of t) P[v].c.push(m); } } }
  P.forEach((o, i) => { const c = o.p, a = Math.abs(Math.sin(i * 91.7) * 4375.85) % 1; let b = 9; if (a > .93) { o.q = [...c, 1 + a * 14 % 1]; o.n = -1 - i; return; } PLAQUES.forEach((k, j) => { const d = Math.hypot(c[0] - k.c[0], c[1] - k.c[1], c[2] - k.c[2]) * k.p + a * .035; if (d < b) { b = d; o.n = j; o.q = [...k.c, k.h * .999]; } }); });
  const V = [], I = []; let n = 0, s = 7; const ecart = 1.107 / f / 2; // la demi-largeur d'une cellule
  P.forEach((o) => { o.b = o.c.some((m) => m.v.some((v) => P[v].n !== o.n)) ? ecart : -ecart; }); // négatif : au cœur d'une plaque
  for (const { p: c, c: C, q: Q, b: B } of P) { if (c[1] < bas) continue; const u = nrm(Math.abs(c[1]) > .9 ? [c[1], -c[0], 0] : [-c[2], 0, c[0]]), w = [c[1] * u[2] - c[2] * u[1], c[2] * u[0] - c[0] * u[2], c[0] * u[1] - c[1] * u[0]], an = (q) => Math.atan2(q[0] * w[0] + q[1] * w[1] + q[2] * w[2], q[0] * u[0] + q[1] * u[1] + q[2] * u[2]);
    C.sort((a, b) => an(a) - an(b)); s = (s * 16807) % 2147483647; const h = s / 2147483647; V.push(...c, ...c, 0, h, ...Q, 0, B); for (const q of C) V.push(...q, ...c, 1, h, ...Q, P[q.v[0]].n === P[q.v[1]].n && P[q.v[1]].n === P[q.v[2]].n ? 0 : 1, B); for (let i = 0; i < C.length; i++) I.push(n, n + 1 + i, n + 1 + ((i + 1) % C.length)); n += C.length + 1; }
  return { V: new Float32Array(V), I: new Uint16Array(I) };
}
/** Ce qu'un coup fait à la surface en un point de direction N : la hauteur de l'onde, la lueur du cœur, l'éclat des cellules. */
const ONDE = `uniform vec4 uCoups[${COUPS}];uniform vec4 uC;
vec3 onde(vec3 N,vec3 Ce){vec3 r=vec3(0.);for(int i=0;i<${COUPS};i++){vec4 q=uCoups[i];if(q.w<=0.||q.w>1.)continue;float f=length(q.xyz);vec3 n=q.xyz/f;float d=length(N-n)*uC.w,e=length(Ce-n)*uC.w,a=1.-q.w,R=q.w*(2.2+3.4*f),l=(d-R)/(.16+.30*q.w);r.x+=exp(-l*l)*a*a*f;r.y+=exp(-d*d*(3.2-1.7*f))*a*a*a*f;r.z+=exp(-e*(1.35-.55*f))*a*a*f*(1.-smoothstep(R*.9,R*1.15+.2,e));}return r;}
`;
export const BOUCLIER_V = V + ONDE + `layout(location=0)in vec3 aP;layout(location=1)in vec3 aC;layout(location=2)in vec2 aE;layout(location=3)in vec4 aS;layout(location=4)in vec2 aB;uniform mat4 uVP;uniform float uTombe,uTps,uForce,uSol;uniform vec3 uFaille;out vec3 vP,vN,vM;flat out vec3 vC,vS;out float vE,vB;flat out vec4 vH;flat out float vL;
float h1(float x){return fract(sin(x*127.1)*43758.5);}
void main(){vN=vM=aP;vC=aC;vE=aE.x;vB=aB.x;vL=aB.y;vS=aS.xyz;float h=aE.y,te=0.,fi=0.,tc=0.;vec3 w=onde(aP,aC),p=aP*uC.w*(1.+.0016*(1.-aE.x)*sin(uTps*1.3+h*40.))+aP*(-.10*w.y+.050*w.x);
  /* D1700 : la rupture part de la faille et court sur la coque. Chaque plaque se détache d'un bloc, bascule, tombe de tout son poids et
     s'émiette au sol ; en chemin, ses cellules se vident une à une. Mêmes formules que course(). */
  if(uTombe>0.){bool seul=aS.w>=1.;float s=fract(aS.w),d=acos(clamp(dot(aS.xyz,uFaille),-1.,1.))/3.14159;te=uTombe-(.05+.80*d+.10*s);if(te>0.){
    vec3 n=aS.xyz,c=n*uC.w,q=p-c,v=n*(.30+.75*s+1.5*exp(-d*7.))*(seul?1.7:1.)+vec3(0.,.20+.35*s,0.);float tl=(v.y+sqrt(v.y*v.y+2.*${CHUTE.toFixed(1)}*max(c.y-uSol,0.)))/${CHUTE.toFixed(1)},tv=min(te,tl),u=te-tv;tc=u;
    fi=clamp((te-(seul?.45+.6*h:.80+.8*s+1.25*(1.-smoothstep(0.,.21,length(aC-n)))+.30*h))/.45+max(u*(1.3+h)-.20,0.),0.,1.);q=mix(aC*uC.w-c,q,1.-fi)*(1.-.03*smoothstep(0.,.3,te)); // elle s'use par ses bords : les cellules du pourtour se vident d'abord
    vec3 x=normalize(cross(n,vec3(0.,1.,0.))+vec3(s-.5,.4*fract(s*7.)-.2,fract(s*13.)-.5)*1.1+vec3(.001));float a=(fract(s*29.)<.3?-1.:1.)*(.25+.95*fract(s*17.))*(seul?4.:1.)*tv*(1.-exp(-tv*1.6)),C=cos(a),S=sin(a);
    q=q*C+cross(x,q)*S+x*dot(x,q)*(1.-C);vM=aP*C+cross(x,aP)*S+x*dot(x,aP)*(1.-C);p=c+q+v*tv+vec3(0.,-.5*${CHUTE.toFixed(1)}*tv*tv,0.);
    if(u>0.){vec2 e=normalize(vec2(h1(h)-.5,h1(h+.3)-.5)+n.xz*.35+.001);float k=1.-exp(-u*3.4);p.y=mix(p.y,uSol+.05+.10*h1(h+.2),1.-exp(-u*8.));p.xz+=e*k*(.25+1.15*h1(h+.6));}}}
  vP=uC.xyz+p;vH=vec4(h,te,fi,tc);gl_Position=uVP*vec4(vP,1.);}`;
export const BOUCLIER_F = F + COMMUN + ONDE + `in vec3 vP,vN,vM;flat in vec3 vC,vS;in float vE,vB;flat in vec4 vH;flat in float vL;uniform sampler2D uProf,uFond;uniform vec2 uEcran;uniform float uForce,uTombe,uDos;uniform vec3 uFaille;uniform mat4 uV;out vec4 o;
float h2(vec2 p){return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5);}
vec3 h33(vec3 p){return fract(sin(vec3(dot(p,vec3(127.1,311.7,74.7)),dot(p,vec3(269.5,183.3,246.1)),dot(p,vec3(113.5,271.9,124.6))))*43758.5);}
/* Les fissures : les joints d'un pavage irrégulier de la coque, comme une vitre qui se fend. */
float fissure(vec3 p){vec3 b=floor(p-.5),m=vec3(9.);float A=9.,B=9.;for(int i=0;i<8;i++){vec3 c=b+vec3(i&1,(i>>1)&1,i>>2),q=c+.15+.7*h33(c)-p;float d=dot(q,q);if(d<A){B=A;A=d;}else if(d<B)B=d;}return sqrt(B)-sqrt(A);}
void main(){vec2 uv=gl_FragCoord.xy/uEcran;float prof=texture(uProf,uv).r,z=-(uV*vec4(vP,1.)).z,s=prof-z;if(s<0.)discard;
  vec3 N=normalize(vN),Vv=normalize(uOeil-vP);
  if(uTombe>0.&&vH.y>0.){ // un éclat : une plaque de lumière durcie. Sa tranche est chauffée à blanc, puis refroidit au bleu ; le ciel et le soleil glissent dessus pendant qu'elle bascule
    float h=vH.x,te=vH.y,ch=exp(-te*5.5),fw=max(fwidth(vE),1e-4),lo=smoothstep(.55,.12,fw),fil=mix(.10,smoothstep(1.-.035-fw*1.5,1.-.012,vE),lo),tr=vB*pow(vE,5.),li=vB*smoothstep(1.-.085-fw*1.6,1.-.02,vE);
    // la cassure traverse les cellules du pourtour en ligne droite, chacune à sa façon : des éclats, pas des hexagones entiers. Au sol, tout se brise encore
    float la=abs(vL);vec3 u=vN-vC,r3=vec3(h2(vec2(h,4.)),h2(vec2(h,5.)),h2(vec2(h,6.)))-.5,e1=vC-vS;e1=normalize(e1/max(length(e1),1e-3)+r3*1.7+1e-3);float ou=smoothstep(0.,.28,te),k1=mix(1.3,vL>0.?-.25+1.15*h2(vec2(h,7.)):1.3,ou),d1=k1*la-dot(u,e1);
    vec3 e2=normalize(cross(vC,e1)+r3.zxy*.8);float k2=mix(1.3,vL>0.?.10+1.1*h2(vec2(h,8.)):1.3,ou),d2=k2*la-dot(u,e2);if(vH.w>0.){float q=smoothstep(0.,.10,vH.w);d1=min(d1,mix(1.3,.05+.5*h,q)*la-dot(u,e1));d2=min(d2,mix(1.3,.02+.4*fract(h*9.),q)*la+dot(u,e2));}
    float dc=min(d1,d2)/la,fd=max(fwidth(dc),1e-4);if(dc<0.)discard;li=max(li*(vL>0.?.35:1.),smoothstep(.10+fd*1.6,.02,dc));tr=max(tr*.5,exp(-dc*4.5)*step(0.,vL));
    vec3 M=normalize(vM);if(dot(M,Vv)<0.)M=-M;M=normalize(M+(vec3(h2(vec2(h,1.)),h2(vec2(h,2.)),h2(vec2(h,3.)))-.5)*.07);M=normalize(M+(vN-vC)*4.);float n0=max(dot(M,Vv),0.),fr=.05+.95*pow(1.-n0,4.);
    vec3 bl=vec3(.07,.36,1.),cy=vec3(.42,.86,1.),bc=vec3(1.,.90,.86),c=bl*(.055+.30*ch+.10*pow(vE,4.))+cy*fil*(.035+.55*ch)*(.55+.45*h);
    c+=mix(cy*.50,bc*5.,ch)*li+mix(bl*.42,vec3(1.,.42,.34)*1.6,ch)*tr;
    c+=ciel(reflect(-Vv,M),.05)*fr*.85+min(uSolC*pow(max(dot(M,normalize(uSoleil+Vv)),0.),140.)*.8,vec3(1.0));
    float e=h2(vec2(floor(uTps*17.+h*40.),h*71.));c*=1.-.55*step(.82,e)*smoothstep(.25,.9,te);c+=cy*(1.2*vH.z*(1.-vH.z)+.30*exp(-vH.w*9.)*step(.001,vH.w));if(vH.w>0.)c*=mix(1.,.55,smoothstep(0.,.3,vH.w));c+=cy*smoothstep(.10,.0,s)*.8;
    float A=(1.-pow(vH.z,1.6))*smoothstep(0.,.05,s+.02)*(uDos>.5?.75:1.);o=vec4(c*A,(.10+.42*fr)*A);return;}
  float nv=abs(dot(N,Vv)),f=pow(1.-nv,3.),f5=f*pow(1.-nv,2.),us=1.-uForce,h=vH.x,t=uTps,y=max(vP.y-solH(vP.xz),0.);
  // la couleur suit l'usure, d'un seul tenant : bleu, lilas, rose-rouge
  vec3 bl=vec3(.05,.38,1.),cy=vec3(.26,.86,1.),li=vec3(.46,.22,1.),ro=vec3(1.,.055,.15),c0=mix(mix(bl,li,smoothstep(.18,.58,us)),ro,smoothstep(.55,.95,us)),c1=mix(mix(cy,vec3(.80,.62,1.),smoothstep(.18,.58,us)),vec3(1.,.40,.28),smoothstep(.55,.95,us));
  vec3 w=onde(N,vC);float fw=max(fwidth(vE),1e-4),lo=smoothstep(.55,.12,fw),
    fil=mix(.10,smoothstep(1.-.030-fw*1.4,1.-.012,vE),lo),halo=pow(vE,7.)*lo;
  // l'énergie monte du sol en voiles : deux bruits qui se déforment, et leurs crêtes
  vec3 wt=tri(N);float n1=b3(N*1.15+vec3(0.,-t*.030,0.),wt).r,n2=b3(N*2.6+vec3(n1*.35,-t*.055*(1.+us),n1*.2),wt).g,cr=pow(1.-abs(n2*2.-1.),6.),vo=smoothstep(.35,.85,n1*.55+n2*.55);
  // une passe de lumière balaie la coque de bas en haut ; quelques cellules respirent seules
  float bal=fract(t*.085)*1.5-.25,ba=exp(-pow((N.y-bal)*9.,2.))*smoothstep(-.2,.05,bal),re=pow(max(sin(t*(.35+h*.6)+h*61.),0.),18.);
  float pied=exp(-y*1.15),sol=exp(-y*9.);
  // l'usure éteint des cellules, puis ouvre des fissures
  float vit=t*(.5+2.2*us)+h*37.,mo=smoothstep(.30,1.,us)*.62,ete=step(h2(vec2(floor(vit),h*91.)),mo)*step(.06,us),vi=1.-ete*(.80-.35*h),fi=0.;if(us>.28){float ru=uTombe>0.?exp(vH.y*3.5):0.;vec3 p=N*1.75;p+=.16*sin(p.yzx*5.1+1.)+.07*sin(p.zxy*13.3)+.030*sin(p.yzx*31.);float e=fissure(p),q=max(ru,smoothstep(.10,.34,smoothstep(.28,1.05,us)*1.15-.55*(.5+.5*sin(dot(N,vec3(3.1,2.3,-2.7))+1.7)*cos(dot(N,vec3(-1.9,3.7,2.1))))));p+=.012*sin(p.zxy*71.);fi=(smoothstep(.012+fw*.02,.002,e)+.13*smoothstep(.13,0.,e))*q*(.75+.25*sin(t*6.+h*9.));}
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
  float A=1.;if(uTombe>0.){float av=exp(vH.y*4.5),fr_=exp(vH.y*24.);c*=1.+.35*smoothstep(0.,.25,uTombe);c+=(vec3(1.,.80,.74)*(5.*fil+.22)+c1*1.0*halo)*fr_+c1*(.55*fil+.03)*av;} // le front : blanc sur les joints, juste avant que la plaque parte
  if(uDos>.5)c*=.42;c*=smoothstep(0.,.16,nv)*.45+.55;A*=uTombe>0.?1.:smoothstep(.015,.085,nv);
  float teinte=clamp(I*.16+f*.10+.03,0.,.45);o=vec4((fo*k+c)*A,(k+(1.-k)*teinte)*A);}`;
