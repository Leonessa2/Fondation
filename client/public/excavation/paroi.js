// La roche à facettes : une couleur unie par face, l'ombre des creux dans les sommets, aucune photo.
import { F, COMMUN, CERCLE, V } from './programmes.js';
export const PAROI_V = V + `layout(location=0)in vec3 aP;layout(location=1)in vec4 aN;layout(location=2)in vec4 aC;layout(location=3)in vec4 aK;uniform mat4 uVP;out vec3 vP,vB;out float vO;flat out vec3 vN,vA;flat out vec4 vK;
void main(){vP=aP;vN=aN.xyz;vO=aN.w;vA=aC.rgb*aC.rgb;vK=vec4(aK.x-64.,aK.yz,aC.a);int k=gl_VertexID%3;vB=vec3(k==0,k==1,k==2);gl_Position=uVP*vec4(aP,1.);}`;
export const PAROIO_V = V + `layout(location=0)in vec3 aP;uniform mat4 uVP;void main(){gl_Position=uVP*vec4(aP,1.);}`;
/** La lampe du mécha devant la coupe : elle rase la roche, et rend son relief. uLampe : place et portée. */
const LAMPE = `const vec3 NUIT=vec3(.0026,.0038,.0060);uniform vec4 uLampe;uniform vec3 uLampeC;
vec3 rasante(vec3 P,vec3 N,vec3 A,float O){vec3 v=uLampe.xyz-P;float q=dot(v,v),l=sqrt(q);v/=l;float a=clamp(1.-pow(length(v.xy*l)/uLampe.w,4.),0.,1.);a*=a/(1.+q*.085);return uLampeC*a*O*A*max(dot(N,v),0.);}
`;
export const PAROI_F = F + COMMUN + CERCLE + LAMPE + `in vec3 vP,vB;in float vO;flat in vec3 vN,vA;flat in vec4 vK;uniform vec3 uOre[11];uniform sampler2D uCase,uCase2;uniform float uPlan,uSolY;uniform vec4 uPointe;uniform int uNPi;uniform vec4 uPi[12];out vec4 o;
/* Les bords de la facette, sur une largeur donnée en cases. */
float bord(float l){vec3 k=vB/max(fwidth(vB),vec3(1e-5))*max(fwidth(vP.x),fwidth(vP.y))*.7;return smoothstep(l,l*.35,min(k.x,min(k.y,k.z)));}
void main(){if(vP.y>-.02)discard;vec3 N=normalize(vN),Vv=normalize(uOeil-vP),A=vA;Ng=N;vec2 cs=vec2(vP.x+23.,uSolY-vP.y);float h=vK.w,h2=fract(h*7.31),O=vO,R=.86,deep=smoothstep(-.9,-2.4,vP.z),pl=step(vK.z,1.5);
  ivec2 kc=ivec2(vK.xy+.5),G0=textureSize(uCase,0);bool de=kc.x>=0&&kc.y>=0&&kc.x<G0.x&&kc.y<G0.y;vec4 E=de?texelFetch(uCase,kc,0):vec4(0.),G=de?texelFetch(uCase2,kc,0):vec4(0.);float vu=E.r,feu=0.;vec3 co=uOre[int(G.g*255.+.5)],e=vec3(0.);
  A*=mix(.90,1.05,smoothstep(-.8,.8,N.y));
  // la case attaquée se fend entre ses facettes, et la foreuse chauffe ses fentes
  {float q=E.g*pl;if(q>.01){float f=bord(.03+.11*q)*step(h2,.25+q);A*=1.+.30*q*step(.5,h);A*=1.-.80*f;vec3 vp=vP-uPointe.xyz;feu=f*uPointe.w*exp(-dot(vp,vp)*1.6);}}
  // le filon : des facettes de métal dans la roche
  {float ve=G.r*pl;if(ve>.20&&vu>.3){float f=step(h2,ve*.36)*smoothstep(.3,.6,vu);A=mix(A,mix(vec3(dot(co,vec3(.33))),co,.85)*.55+.02,f);R=mix(R,.34,f);e+=co*f*.03;}}
  float av=smoothstep(-1.5,-.35,vP.z);vec3 c=eclaire(vP,N,Vv,A,R,0.,O,vec3(0.))*mix(1.,.62,av)+rasante(vP,N,A,O)*mix(.40,1.,av)+e;
  c+=vec3(2.6,.70,.12)*feu;float vz=visi(cs);
  // l'ombre de contact : ce qui pèse sur la roche l'assombrit dessous
  {float s=1.,n=smoothstep(.15,.75,N.y);if(n>0.)for(int i=0;i<uNPi;i++){vec3 v=vP-uPi[i].xyz;v.y*=1.7;s*=1.-clamp(.46/uPi[i].w,.12,.78)*n*exp(-dot(v,v)*1.7/(uPi[i].w*uPi[i].w));}c*=s;}
  c+=A*O*vec3(.055,.060,.085)*(.75+.25*N.y);c*=vz*mix(vec3(.55,.75,1.25),vec3(1.),smoothstep(.1,.8,vz));vu*=vz;
  // hors de la lumière, une galerie creusée se devine : l'air y est un peu moins noir que la masse
  c+=A*O*vec3(.030,.050,.088)*deep*(1.-vz)*uPhare.w*(.5+.5*N.z);c+=NUIT*(1.-vz)*uPhare.w*(.75+.5*max(dot(N,uCle),0.));
  if(E.b>.02){vec3 ce=G.b>.5?vec3(.25,.75,1.):co;c+=ce*E.b*pl*(.16+1.1*bord(.05));}
  if(E.a>.02&&vu>.2){float q=E.a*E.a;c+=(vec3(.16,.040,.006)*bord(.014)+vec3(.30,.050,.006)*(.25+.75*h)+vec3(1.15,.30,.030)*smoothstep(.70,.98,h))*q*vu*(.85+.15*sin(uTps*1.7+vP.x));}
  if(G.b>.4&&G.b<.6&&vu>.3)c+=vec3(.30,.46,.08)*(.30*bord(.022)+.34*h*h)*vu*pl*(.70+.22*sin(uTps*2.1+cs.x));
  // le plan des travaux : un trait fin sur la roche à décaisser
  int pn=de?int(texelFetch(uCase2,clamp(ivec2(floor(cs)),ivec2(0),G0-1),0).a*255.+.5):0;if(pn>=128&&uPlan>0.&&av>.2){vec2 f=fract(cs);float d=9.,px=fwidth(vP.x)*1.2;if((pn&1)>0)d=min(d,f.x);if((pn&2)>0)d=min(d,1.-f.x);if((pn&4)>0)d=min(d,f.y);if((pn&8)>0)d=min(d,1.-f.y);float li=smoothstep(.016+px,.008,d)*step(.42,fract((cs.x+cs.y)*1.5));c+=uPlan*pl*vec3(.20,.50,.70)*li*mix(.10,.42,vz);}
  o=vec4(c,1.);}`;
/** Les pierres libres : rocher instable, éboulis, éclats, blocs noirs de l'étage. vC.z : 1 tuf, 2 roche, 3 basalte, 6 rocher, 9 bloc noir à cristaux. */
export const PIERRE_F = F + COMMUN + CERCLE + LAMPE + `in vec3 vP,vN,vL;in float vE;flat in vec4 vC,vS,vS2;out vec4 o;
void main(){vec3 Vv=normalize(uOeil-vP),N=normalize(cross(dFdx(vP),dFdy(vP)));if(dot(N,Vv)<0.)N=-N;Ng=N;int t=int(vC.z+.5);vec3 l=normalize(cross(dFdx(vL),dFdy(vL)));float h=fract(sin(dot(floor(l*5.+.5),vec3(12.9,78.2,37.7))+vC.w*17.)*4375.5);
  vec3 A=t==1?vec3(.450,.205,.098):t==3?vec3(.085,.115,.180):t==6?vec3(.360,.300,.270):t==9?vec3(.115,.135,.180):vec3(.225,.200,.245);A*=.86+.28*h;A=mix(A,A*1.45+.02,smoothstep(.55,.9,N.y)*.6);float R=t==9?.5:.85;vec3 e=vec3(0.);
  if(t==9&&h>.68){A=vec3(.03,.42,.44);R=.22;e=vec3(.03,.42,.44)*(.75+.25*sin(uTps*.9+vC.w*40.));}
  if(vS.g>0.&&vC.x>-5.){float q=step(h,vS.g*.8);A*=1.-.35*q;e+=vec3(1.1,.30,.06)*q*vS.g*vS.g*.35;}
  float av=smoothstep(-1.5,-.35,vP.z);vec3 c=eclaire(vP,N,Vv,A,R,0.,1.,vec3(0.))*mix(1.,.7,av)+rasante(vP,N,A,1.)*mix(.40,1.,av)+A*vec3(.05,.055,.075)+e;
  float vz=visi(vec2(vP.x+23.,3.-vP.y));c*=vz;c+=(t==6?NUIT*(.75+.5*max(dot(N,uCle),0.)):A*vec3(.030,.050,.088))*(1.-vz)*uPhare.w;o=vec4(c,1.);}`;
