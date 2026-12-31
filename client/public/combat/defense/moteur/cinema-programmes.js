// D1463 : les programmes de la carte graphique du replay en 3D (WebGL2, éclairage physique, sans bibliothèque).
import { LIRE } from '../../cinema-matieres.js';
import { LIT_CREUX, OUVERT } from './cinema-terrain.js';

export const V = `#version 300 es
precision highp float;precision highp int;precision highp sampler2D;
`;
export const F = `#version 300 es
precision highp float;precision highp int;precision highp sampler2D;precision highp sampler2DArrayShadow;precision highp sampler2DArray;
/* D1715 : la lumière est rangée serrée pendant le lissage des bords, sinon un seul reflet brûlant l'emporte sur ses voisins et le bord reste en escalier */
const float SERRE=0.;float fort(vec3 c){return max(c.r,max(c.g,c.b));}vec3 serre(vec3 c){return c/(1.+SERRE*fort(c));}vec3 ouvre(vec3 c){return c/max(1.-SERRE*fort(c),.016);}
`;

/** Le relief sous les pieds de tout le monde : modèles et sol se rejoignent grâce à lui. */
const TERRAIN = `
uniform sampler2D uSolH;uniform vec4 uSolR;uniform float uSolZ;float solH(vec2 q){return texture(uSolH,(q-uSolR.xy)*uSolR.zw).r+uSolZ;}
`;
/** Ciel, lumière, ombre et brume : communs au sol, aux modèles et aux effets. */
export const COMMUN = TERRAIN + LIRE + `
uniform vec4 uMucus;
uniform vec3 uOeil,uSoleil,uSolC,uCielH,uCielB,uCielS;uniform float uTps,uBrume;uniform sampler2D uBruit,uPenteB;uniform sampler2DArrayShadow uOmbre,uOmbreF;uniform float uDeux;uniform mat4 uOmbreM[2];uniform vec4 uLum[8];uniform vec3 uLumC[8];uniform float uNuage;
vec3 ciel(vec3 d,float r){float h=max(d.y,0.);vec3 c=mix(uCielB,uCielH,1.-exp(-h*mix(4.6,2.2,r)));float s=max(dot(d,uSoleil),0.);c+=uSolC*(.050*pow(s,3.)+.10*pow(s,mix(24.,5.,r)))*(1.-h*.6);return mix(c,uCielS,smoothstep(.03+r*.4,-.12-r*.5,d.y));}
float gSoleil=0.,gPasse=1.; // ce que le soleil apporte, et ce que la brume en laisse passer
vec3 brume(vec3 c,vec3 P){vec3 d=P-uOeil;float l=length(d);d/=l;float k=uBrume*.011*exp(-max(uOeil.y,0.)*.055)*(abs(d.y)<.002?l:(1.-exp(-clamp(d.y*l*.055,-8.,30.)))/(.055*d.y));k=1.-exp(-max(k,0.));gPasse=1.-clamp(k,0.,.97);vec3 b=ciel(normalize(vec3(d.x,max(d.y,.02),d.z)),.75);return mix(c,b*.92,clamp(k,0.,.97));}
vec3 Ng=vec3(0.); // la surface sans son grain : l'ombre portée se lit d'après elle, sinon ses bords se hérissent
/* D1499 : le cadre serré d'abord, sinon le large. uDeux : le décor et ce qui bouge ont chacun leur carte d'ombre (plan fixe), on lit les deux. */
float gPa=0.;/* sur une paroi de tranchée, l'ombre se lit un peu plus loin du mur */
float ombre(vec3 P,vec3 N){if(dot(Ng,Ng)>.5)N=Ng;float b=1.+2.2*(1.-clamp(dot(N,uSoleil),0.,1.))+gPa*2.4,k=0.,a=0.,R=.0006;vec3 u=(uOmbreM[0]*vec4(P+N*.035*b,1.)).xyz;
  if(max(abs(u.x),abs(u.y))>=.96||u.z>=1.){k=1.;R=.0008;u=(uOmbreM[1]*vec4(P+N*.12*b,1.)).xyz;}
  if(max(abs(u.x),abs(u.y))>=.96||u.z>=1.)return 1.;if(dot(Ng,Ng)>.5)R*=2.2;u=u*.5+.5;float g=fract(52.98*fract(dot(gl_FragCoord.xy,vec2(.0671,.00584))))*6.283,c=cos(g),z=sin(g);mat2 m=mat2(c,z,-z,c);
  const vec2 D[8]=vec2[8](vec2(-.33,-.29),vec2(.35,-.52),vec2(.62,.15),vec2(-.12,.41),vec2(-.71,.24),vec2(.28,.83),vec2(-.55,-.75),vec2(.93,-.28));for(int i=0;i<8;i++)a+=texture(uOmbre,vec4(u.xy+m*D[i]*R,k,u.z-.0006));
  if(uDeux>.5){float f=0.;for(int i=0;i<8;i++)f+=texture(uOmbreF,vec4(u.xy+m*D[i]*R,k,u.z-.0006));a=min(a,f);}
  return a*.125;}
float nuages(vec3 P){vec2 u=(P.xz-uSoleil.xz/uSoleil.y*P.y)*.012+uTps*.0022;return mix(1.,smoothstep(.36,.58,texture(uBruit,u).r),uNuage);}
/* N normale, A couleur, R rugosité, M métal, O occultation, S lumière diffusée dans la matière. */
float gSh=1.,gCreux=1.; // gCreux : le soleil qu'un cratère se cache à lui-même (D1711)
vec3 eclaire(vec3 P,vec3 N,vec3 Vv,vec3 A,float R,float M,float O,vec3 S){float nl=dot(N,uSoleil),nv=max(dot(N,Vv),.001),a=R*R,sh=ombre(P,N)*nuages(P)*gCreux;gSh=sh;vec3 F0=mix(vec3(.04),A,M),H=normalize(uSoleil+Vv);float nh=max(dot(N,H),0.),vh=max(dot(Vv,H),0.),d=nh*nh*(a*a-1.)+1.,D=a*a/(3.1416*d*d+1e-6),k=a*.5+.03,l=max(nl,0.),G=.25/((l*(1.-k)+k)*(nv*(1.-k)+k));vec3 Fr=F0+(1.-F0)*pow(1.-vh,5.),df=A*(1.-M);
  vec3 c=uSolC*sh*l*(df*(1.-Fr)*.3183*3.1416*.55+min(D*G,14.)*Fr);c+=uSolC*sh*S*(max(-nl,0.)*.35+pow(max(dot(-Vv,uSoleil),0.),3.)*.8)*.5;gSoleil=dot(c,vec3(.2126,.7152,.0722));
  vec3 amb=mix(uCielS*1.15+uSolC*.045,mix(uCielB,uCielH,.58)*2.05,N.y*.5+.5);
  {vec3 F1=normalize(vec3(-uSoleil.x,.42,-uSoleil.z)),H1=normalize(F1+Vv);float f=max(dot(N,F1),0.);amb*=.80;amb+=mix(uCielB,uCielH,.30)*1.25*f*f;c+=mix(uCielB,uCielH,.25)*O*(pow(max(dot(N,H1),0.),mix(60.,7.,R))*(1.-R)*.55+pow(1.-nv,4.)*max(N.y*.5+.5,0.)*.20*(1.-R*.6));}c+=(df+S*.25)*amb*O;
  vec3 Q=reflect(-Vv,N),Fa=F0+(max(vec3(1.-R),F0)-F0)*pow(1.-nv,5.);c+=ciel(Q,R)*Fa*(1.-R*.45)*O*mix(1.,.45+.55*sh,smoothstep(.2,-.3,Q.y));
  for(int i=0;i<8;i++){vec4 L=uLum[i];if(L.w<=0.)continue;vec3 v=L.xyz-P;float q=dot(v,v);if(q>L.w*L.w)continue;float e=1.-q/(L.w*L.w);v/=sqrt(q+1e-5);vec3 h=normalize(v+Vv);c+=uLumC[i]*(e*e/(1.+q*3.))*(df*max(dot(N,v),0.)+Fa*pow(max(dot(N,h),0.),mix(90.,6.,R))*(2.-R));}
  return c;}
/* Le vernis : une fine couche mouillée par-dessus la matière (mucus, chitine, yeux). À appeler après eclaire. */
vec3 vernis(vec3 N,vec3 Vv,float R,float O){float a=R*R,nv=max(dot(N,Vv),.02),nl=max(dot(N,uSoleil),0.);vec3 H=normalize(uSoleil+Vv),Q=reflect(-Vv,N);float nh=max(dot(N,H),0.),d=nh*nh*(a*a-1.)+1.,k=a*.5+.03,D=a*a/(3.1416*d*d+1e-6)*.25/((nl*(1.-k)+k)*(nv*(1.-k)+k));float F=.04+.96*pow(1.-nv,5.);vec3 c=uSolC*gSh*nl*min(D,26.)*(.04+.96*pow(1.-max(dot(Vv,H),0.),5.));return c+ciel(Q,R)*F*O*(.35+.65*gSh);}
/* La couleur finie ; en quatrième, la part du soleil : l'ombre d'une unité pourra la retirer au décor déjà peint. */
vec4 sortie(vec3 c,vec3 P){vec3 b=brume(c,P);return vec4(serre(b),clamp(gSoleil*gPasse/max(dot(b,vec3(.2126,.7152,.0722)),1e-4),0.,1.));}
vec3 tri(vec3 n){vec3 w=pow(abs(n),vec3(5.));return w/(w.x+w.y+w.z);}
vec4 b3(vec3 p,vec3 w){return texture(uBruit,p.zy)*w.x+texture(uBruit,p.xz)*w.y+texture(uBruit,p.xy)*w.z;}
/* Relief fin : la pente du bruit est rangée dans une texture à niveaux, elle s'efface d'elle-même au loin. g : pente dans le repère L. */
vec3 relief(vec3 P,vec3 N,vec3 L,vec3 g){vec3 x=dFdx(P),y=dFdy(P),r1=cross(y,N),r2=cross(N,x);float d=dot(x,r1),hx=dot(g,dFdx(L)),hy=dot(g,dFdy(L));return normalize(max(abs(d),1e-9)*N-sign(d)*(hx*r1+hy*r2));}
/* Un relief dessiné à la volée, d'après une hauteur h. */
vec3 bosse(vec3 P,vec3 N,float h){vec3 x=dFdx(P),y=dFdy(P),r1=cross(y,N),r2=cross(N,x);float d=dot(x,r1);return normalize(max(abs(d),1e-9)*N-sign(d)*(dFdx(h)*r1+dFdy(h)*r2));}
/* La nappe de l'Essaim : 1 dessus, 0 dehors ; son bord avance en doigts, le long des veines. */
uniform sampler2D uNap,uNapN;uniform vec4 uNapC;
float bordM(vec2 q){if(uMucus.w<=0.)return -9.;vec2 u=(q-uNapC.xy)*uNapC.z;if(min(u.x,u.y)<.004||max(u.x,u.y)>.996)return -9.;return texture(uNap,u).r-uNapC.w;}
float nappe(vec2 q,float g,float f){return smoothstep(-.03,.12,bordM(q)+(f-.5)*.10);}
/* La peau du mucus : presque noire au creux, lie-de-vin sur les bourrelets, sang sombre sur les veines. */
vec3 peauM(float h,float v,float b){vec3 c=mix(vec3(.016,.0062,.0145),vec3(.074,.029,.049),clamp(h*1.35-.22,0.,1.));c=mix(c,vec3(.165,.080,.096),smoothstep(.58,1.,h)*.50);c=mix(c,vec3(.205,.056,.064),v*.58);return c*(.62+.70*b);}
/* D1741 : un relief plus fin qu'un pixel fait des mouchetis de soleil : on le rend en surface moins lisse. */
float lisse_(float R,vec3 N,float loin){vec3 x=dFdx(N),y=dFdy(N);return pow(R*R*R*R+min(.6*(dot(x,x)+dot(y,y)),.22)+loin,.25);}
vec3 p3(vec3 p,vec3 w,float cel){vec4 x=texture(uPenteB,p.zy),y=texture(uPenteB,p.xz),z=texture(uPenteB,p.xy);vec2 a=mix(x.xy,x.zw,cel),b=mix(y.xy,y.zw,cel),c=mix(z.xy,z.zw,cel);return w.x*vec3(0.,a.y,a.x)+w.y*vec3(b.x,0.,b.y)+w.z*vec3(c,0.);}
`;

/** Bruit qui se répète sans couture : r grandes masses, g grain, b cellules, a rayures et fibres. */
export const BRUIT = F + `out vec4 o;
/* D1712 : au point zéro, le sinus rendait 0 à toutes les octaves : un carré sombre au milieu du champ */
float h(vec2 p,float n){p=mod(p,n);return p.x+p.y<.5?.55:fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453);}
float v(vec2 p,float n){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h(i,n),h(i+vec2(1,0),n),f.x),mix(h(i+vec2(0,1),n),h(i+vec2(1,1),n),f.x),f.y);}
float f(vec2 u,float n){float s=0.,a=.5;for(int i=0;i<6;i++){s+=a*v(u*n,n);n*=2.;a*=.5;}return s;}
float w(vec2 p,float n){vec2 i=floor(p),q=fract(p);float d=9.,e=9.;for(int y=-1;y<2;y++)for(int x=-1;x<2;x++){vec2 g=vec2(x,y),k=g+vec2(h(i+g,n),h(i+g+41.,n))-q;float l=dot(k,k);if(l<d){e=d;d=l;}else if(l<e)e=l;}return sqrt(e)-sqrt(d);}
void main(){vec2 u=gl_FragCoord.xy/512.;float r=f(u,4.),g=f(u+.37,32.);o=vec4(r,g,clamp(w(u*24.+(f(u,12.)-.5)*1.2,24.),0.,1.),v(vec2(u.x*256.,u.y*8.),256.)*.6+.4*v(u*vec2(16.,200.),400.));}`;

export const PENTE = F + `uniform sampler2D uC;out vec4 o;vec4 t(ivec2 p){return texelFetch(uC,p&511,0);}void main(){ivec2 p=ivec2(gl_FragCoord.xy);vec4 x=t(p+ivec2(1,0))-t(p-ivec2(1,0)),y=t(p+ivec2(0,1))-t(p-ivec2(0,1));o=vec4(x.r,y.r,x.b*.35,y.b*.35)*256.;}`;
/** Les traces : chaque marque est un rectangle posé à plat. k : 0 chenille, 1 pas, 2 sang, 3 roue, 4 chaussée. */
export const TRACE_V = V + `layout(location=0)in vec4 iA;layout(location=1)in vec4 iB;uniform vec4 uTraceR;out vec2 vU;flat out vec4 vI;void main(){vec2 q=vec2[4](vec2(-1.,-1.),vec2(1.,-1.),vec2(-1.,1.),vec2(1.,1.))[gl_VertexID];vU=q;vI=vec4(iB.zw,iA.w,iB.y/iB.x);float c=cos(iA.z),s=sin(iA.z);vec2 p=q*iB.xy;p=vec2(p.x*c+p.y*s,-p.x*s+p.y*c)+iA.xy;gl_Position=vec4((p-uTraceR.xy)*uTraceR.zw*2.-1.,0.,1.);}`;
export const TRACE_F = F + `in vec2 vU;flat in vec4 vI;uniform sampler2D uBruit;out vec4 o;void main(){float k=vI.x,d=length(vU),f=vI.y;if(k>3.5)o=vec4(0.,0.,0.,smoothstep(1.,.42,abs(vU.y))*smoothstep(1.,.66,abs(vU.x))*f); /* D1732 : la chaussée tassée */ else if(k<.5||k>2.5){float b=smoothstep(1.,.80,abs(vU.y)),l=k<.5?.60+.40*step(.45,fract(vI.z*1.)):.75+.25*step(.5,fract(vI.z+abs(vU.y)*.5));o=vec4(b*l,0.,0.,0.)*f;}else if(k<1.5)o=vec4(0.,0.,smoothstep(1.,.35,d),0.)*f;else{float n=texture(uBruit,vU*.23+vI.z).r,m=texture(uBruit,vU*.9+vI.z).r;o=vec4(0.,smoothstep(1.,.45,d+(n-.5)*1.3+(m-.5)*.5)*smoothstep(1.,.78,d),0.,0.)*f;}}`;
export const PLEIN = V + `out vec2 vU;void main(){vec2 p=vec2(float((gl_VertexID<<1)&2),float(gl_VertexID&2));vU=p;gl_Position=vec4(p*2.-1.,1.,1.);}`;

export const CIEL = F + COMMUN + `in vec2 vU;uniform mat4 uInv;uniform float uEtoiles,uCirrus;out vec4 o;
float fb(vec2 u){return texture(uBruit,u).r*.6+texture(uBruit,u*3.1).r*.28+texture(uBruit,u*8.3).g*.12;}
void main(){vec4 a=uInv*vec4(vU*2.-1.,1.,1.);vec3 d=normalize(a.xyz/a.w-uOeil),c=ciel(d,0.);float s=max(dot(d,uSoleil),0.);
  c+=uSolC*(pow(s,900.)*9.+pow(s,160.)*.5);
  if(d.y>.0){vec2 eu=d.xz/(d.y+.4)*150.,e=floor(eu);float h=fract(sin(dot(e,vec2(12.99,78.23)))*43758.5);c+=step(.994,h)*exp(-dot(fract(eu)-.5,fract(eu)-.5)*70.)*uEtoiles*2.4*vec3(.8,.9,1.)*smoothstep(.08,.5,d.y)*(.25+.75*fract(h*917.));
    // la planète voisine, prise dans la brume
    vec3 pl=normalize(vec3(.42,.34,-.84));float R=.13,b=dot(d,pl);if(b>.9){vec3 q=(d-pl*b)/R;float r2=dot(q,q);if(r2<1.){vec3 n=normalize(q-pl*sqrt(1.-r2));float l=smoothstep(-.12,.7,dot(n,uSoleil));c=mix(c,mix(uCielB,vec3(.62,.55,.52),.5)*(.65+.35*fb(n.xy*.21+n.z*.05)),l*.42*smoothstep(1.,.93,r2));}}
    vec2 u=d.xz/(d.y+.13);float n=fb(u*.045+uTps*.0006),m=fb(u*vec2(.09,.21)+.3-uTps*.0009),k=smoothstep(.47,.80,n*.65+m*.45)*uCirrus*smoothstep(.0,.16,d.y);
    float n2=fb((u+uSoleil.xz*.5)*.045+uTps*.0006);vec3 cl=mix(uCielB*.72+uCielH*.25,uCielB*1.10+uSolC*.13,clamp(.55+(n-n2)*4.,0.,1.))+uSolC*.5*pow(s,10.);c=mix(c,cl,k*.85);}
  o=vec4(serre(c),1.);}`;

/* ------------------------------------------------------------------ le sol */
/** D1711 : le sol se creuse vraiment (voir cinema-terrain.js). vH : de combien ; les ombres portées, elles, se lisent sur le sol d'avant. */
const MAILLE = `layout(location=0)in vec2 aG;uniform vec4 uMai;uniform sampler2D uSolH;uniform vec4 uSolR;uniform float uSolZ;
/* la maille est en cases : on la pose sous le regard, et la hauteur se lit dans le relief */
vec3 pied(out vec3 n){vec2 q=clamp(uMai.xy+aG*uMai.z,vec2(-620.),vec2(620.)),u=(q-uSolR.xy)*uSolR.zw,s=vec2(1.)-2.*step(vec2(1.),mod(u,2.));vec4 h=textureLod(uSolH,u,0.);n=normalize(vec3(-h.g*s.x,1.,-h.b*s.y));return vec3(q.x,h.r+uSolZ,q.y);}
`;
export const SOL_V = V + MAILLE + `uniform mat4 uVP;uniform vec3 uOeil;precision highp sampler2DArray;uniform sampler2DArray uDet;uniform sampler2D uBruit;out vec3 vP,vN,vB,vNb;out float vH,vR;` + LIT_CREUX + `
/* D1732 : la roche des parois. Les mêmes éclats que la matière (couche 4, mêmes repères), et des bancs horizontaux qui ressortent. */
float ro(vec3 p,vec3 w){vec3 a=p*vec3(.150,.105,.150),b=p*.46;float r=textureLod(uDet,vec3(a.zy,4.),2.5).z*w.x+textureLod(uDet,vec3(a.xz+.31,4.),2.5).z*w.y+textureLod(uDet,vec3(a.xy+.67,4.),2.5).z*w.z,f=textureLod(uDet,vec3(b.zy,4.),4.).z*w.x+textureLod(uDet,vec3(b.xz+.31,4.),4.).z*w.y+textureLod(uDet,vec3(b.xy+.67,4.),4.).z*w.z;
  float y=p.y*1.9+textureLod(uBruit,p.xz*.05,0.).r*3.,s=fract(y),k=.5+.5*fract(sin(floor(y)*12.7)*43.7);return (r-.45)*.72+(f-.45)*.20+.20*k*(smoothstep(0.,.10,s)*smoothstep(1.,.72,s)-.55);}
/* loin de l'œil les points s'écartent : chacun prend la moyenne de ce qu'il couvre, sinon le bord d'une tranchée se hérisse */
void main(){vec3 aN,aP=pied(aN);vH=crat(aP.xz).r;{float a_=max(max(abs(aG.x),abs(aG.y))-uMai.w,0.),i_=pow(a_/5200.,.3333),e_=uMai.z*max(1.,339.*i_*i_)*.5;if(e_>.14){vec2 e=vec2(min(e_,2.4),0.);vH=vH*.2+.2*(crat(aP.xz+e).r+crat(aP.xz-e).r+crat(aP.xz+e.yx).r+crat(aP.xz-e.yx).r);}}float l=1.;vNb=aN;vN=vNb;vR=clamp(l-1.,0.,1.);vB=aP;vP=aP+vec3(0.,vH,0.);
  if(vR>.004){vec3 w=pow(abs(vNb),vec3(5.));w/=w.x+w.y+w.z;vec3 d=normalize(vec3(vNb.x,vNb.y*.45,vNb.z)),t=normalize(vec3(-vNb.z,1e-4,vNb.x)),b=cross(vNb,t);const float e=.045;float h=ro(aP,w);vP+=d*h*vR;vN=normalize(vNb-(t*(ro(aP+t*e,w)-h)+b*(ro(aP+b*e,w)-h))/e*vR*.85);}
  gl_Position=uVP*vec4(vP,1.);}`;
export const SOLOMBRE_V = V + MAILLE + OUVERT + `uniform mat4 uVP;void main(){vec3 n,aP=pied(n);vec2 u=aP.xz,e=vec2(max(.13,uMai.z*.75),0.),f=e.xx*.7071,o=f*vec2(1.,-1.);float m=ouv(u).r,h=min(m,(m*2.+ouv(u+e).r+ouv(u-e).r+ouv(u+e.yx).r+ouv(u-e.yx).r+ouv(u+f).r+ouv(u-f).r+ouv(u+o).r+ouv(u-o).r)/10.)-.13;gl_Position=uVP*vec4(aP.x,aP.y+h,aP.z,1.);}`;
/** La crue : la hauteur de la nappe en un point, t secondes après la rupture (même calcul dans cinema-bataille.js, sans le bruit). uCrue : t, sol de la vallée, brèche.
 *  D1701 : son front est un rouleau, et l'écume suit exactement ce front. */
const CRUE = `uniform vec4 uCrue;
float front(vec2 q,float t){return 46.*(1.-exp(-t*.085))-length((q-uCrue.zw)*vec2(1.,1.12))+(textureLod(uBruit,q*.07,0.).r-.5)*5.;}
float niv(vec2 q,float t){float R=length((q-uCrue.zw)*vec2(1.,1.12)),d=front(q,t);return uCrue.y-.012*R-.50+smoothstep(0.,1.5,d)*(.47+.32*exp(-R*.09)+.10*smoothstep(0.,12.,d)+.20*exp(-t*.10)*exp(-pow((d-1.5)*.75,2.)));}
`;
export const EAU_V = V + `layout(location=0)in vec2 aP;uniform mat4 uVP;uniform sampler2D uBruit;uniform float uTps;out vec3 vP,vN;` + CRUE + `
float hau(vec2 q){float t=uCrue.x,R=length(q-uCrue.zw),v=.35+.65*exp(-R*.06);return niv(q,t)+v*(.030*sin(R*1.7-uTps*3.0+sin(q.y*.6)*1.4)+.020*sin(q.x*1.9+uTps*2.3+sin(q.y*1.1))+.016*sin(q.y*2.6-uTps*1.9+q.x*.7));}
void main(){float e=.22,h=hau(aP);vN=normalize(vec3(h-hau(aP+vec2(e,0.)),e,h-hau(aP+vec2(0.,e))));vP=vec3(aP.x,h,aP.y);gl_Position=uVP*vec4(vP,1.);}`;
export const EAU_F = F + COMMUN + `in vec3 vP,vN;uniform vec4 uLac;out vec4 o;` + CRUE + `
/* D1701 : l'eau coule dans le sens du courant. Chaque point remonte le courant de la même longueur, et la matière est étirée en la lisant
   quatre fois le long du flot : ni étoile à la brèche, ni écailles là où le courant tourne. */
float fil(vec2 u,vec2 f,float a){float s=0.;for(int i=0;i<4;i++){vec2 v=u+f*(float(i)-1.5)*a;s+=texture(uBruit,v*.30).r*.50+texture(uBruit,v*.115+.3).g*.50;}return s*.25;}
void main(){vec2 q=vP.xz,e=q-uLac.xy;if(e.x*uLac.z-e.y*uLac.w>-.25||q.x<-39.3||q.y<-25.4||q.y>28.4)discard;float dep=vP.y-solH(q);if(dep<=0.)discard;
  vec2 b=q-uCrue.zw;float R=length(b),d=front(q,uCrue.x),L=uTps;vec4 bg=texture(uBruit,q*.041+vec2(L*.004,0.));vec2 f=normalize(mix(b/max(R,.25),vec2(-1.,.14*sin(q.x*.4)),smoothstep(3.,17.,R))+(bg.rg-.5)*.9*smoothstep(1.5,6.,R));
  float sp=mix(2.5,1.0,smoothstep(0.,22.,R)),k=L*.70+texture(uBruit,q*.027+.4).g*2.2,p1=fract(k),p2=fract(k+.5),m=abs(p1-.5)*2.;vec2 v1=q-f*sp*(p1-.5),v2=q-f*sp*(p2-.5)+3.7;
  float al_=mix(.10,.26,smoothstep(.5,5.,R)),n=mix(fil(v1,f,al_),fil(v2,f,al_),m);vec2 g=mix(texture(uPenteB,v1*.13).xy+.7*texture(uPenteB,v1*.37+.4).xy,texture(uPenteB,v2*.13).xy+.7*texture(uPenteB,v2*.37+.4).xy,m)+.6*texture(uPenteB,q*.9+vec2(L*.05,-L*.035)).xy;
  // l'écume : dense au pied de la chute, en traînées le long du courant, en rouleau sur le front, en liseré contre ce qui dépasse
  float vif=exp(-R*.21),ro=smoothstep(3.6,1.1,d)*smoothstep(0.,.35,d)*smoothstep(46.,38.,R),bo=smoothstep(.07,.0,dep),tra=smoothstep(.50,.72,mix(texture(uBruit,v1*.045+.2).r,texture(uBruit,v2*.045+.2).r,m))*smoothstep(34.,5.,R),ca=clamp(max(max(vif*1.45,ro*1.15),bo*.8)+.34*tra,0.,1.),se=mix(.655,.34,ca),ecu=smoothstep(se,se+mix(.075,.20,ca),n)*mix(.55,.96,ca);
  vec3 N=normalize(normalize(vN)-vec3(g.x,0.,g.y)*mix(.016,.034,vif)),Vv=normalize(uOeil-vP);
  // l'eau de la retenue sort verte et profonde, puis se charge de la terre qu'elle arrache
  float bou=smoothstep(3.,15.,R+(bg.b-.5)*3.)*.80+.20*smoothstep(5.,0.,d);vec3 a=mix(vec3(.022,.053,.054),vec3(.098,.076,.047),bou)*(.75+.7*n);a=mix(a,mix(vec3(.66,.70,.69),vec3(.50,.45,.37),bou*.75),ecu);
  vec3 c=eclaire(vP,N,Vv,a,mix(.10,.80,ecu),0.,1.,a*ecu*.35);float al=max(1.-exp(-dep*15.),ecu*.95)*smoothstep(0.,.012,dep);o=vec4(serre(brume(c,vP)),al);}`;
export const SOL_F = F + COMMUN + CRUE + LIT_CREUX + `
#define CREUX .52
#define PENTE 1.
#define LISERE 0.
in vec3 vP,vN,vB,vNb;in float vH,vR;uniform sampler2D uLoin,uTrace;uniform vec4 uPays;uniform vec4 uDalle,uLac,uLacK;uniform vec3 uTerre;uniform float uGrain;out vec4 o;
mat2 T1=mat2(.8,.6,-.6,.8);
/* deux lectures tournées, mêlées par grandes plages : aucune répétition visible */
vec4 dd(float k,vec2 u,float m){vec4 a=d2(k,u),b=d2(k,T1*u*.83+.37);b.xy=b.xy*T1;return mix(a,b,smoothstep(.35,.65,m));}
void main(){vec3 P=vP,N=normalize(vN),Vv=normalize(uOeil-P);vec2 q=P.xz;float D=length(P-uOeil);if(uMucus.w>0.&&bordM(q)>2.2)discard;
  vec2 t=(q+(texture(uBruit,q*.13).rg-.5)*.9+(texture(uBruit,q*.57).rg-.5)*.35-uPays.xy)*uPays.zw;
  vec3 a=pow(texture(uLoin,t).rgb,vec3(2.2)),lo=pow(textureLod(uLoin,t,5.).rgb,vec3(2.2));
  float eau=0.,rive=0.;
  vec4 b0=texture(uBruit,q*.043),b2=texture(uBruit,q*1.1*uGrain),b1=texture(uBruit,q*.21+b0.rg*.1+(b2.rg-.5)*.11); /* D1711 : sans ce trouble, le bruit laissait des bords droits */
  // le barrage : sa retenue, son canal, et la crue quand un pan a cédé
  float lac=0.,ecu=0.;if(uLacK.x>0.){vec2 e=q-uLac.xy;float X=e.x*uLac.z-e.y*uLac.w,Z=e.x*uLac.w+e.y*uLac.z,on=smoothstep(1.5,4.,X)*(.5*sin(X*1.3+Z*.7)+.35*sin(Z*1.9-X*.8)),u=clamp((uLac.x-3.6-q.x)/13.,0.,1.);vec2 k=vec2(abs(X-6.8)-5.8,abs(Z)-4.2),k2=vec2(abs(X+2.5)-.7,abs(Z+3.)-2.4);float r=length(max(k,0.))+min(max(k.x,k.y),0.)-3.+on,ca=length(max(k2,0.))+min(max(k2.x,k2.y),0.);if(X<-1.9)ca=min(ca,abs(q.y-(uLac.y-1.4-7.4*u*u*(3.-2.*u)+.7*sin(q.x*.33)*u))/length(vec2(1.,3.4*u*(1.-u)))-.75);ca+=(b1.r-.5)*.22;
    float la=smoothstep(.02,-.06,r)*step(.0,X),cn=smoothstep(.04,-.06,ca)*step(X,-1.);rive=max(rive,max(smoothstep(.55,.0,r)*step(0.,X)*(1.-la),smoothstep(.40,.0,ca)*step(X,-1.)*(1.-cn)));lac=max(la,cn);ecu=cn*smoothstep(-5.5,-1.8,X)*smoothstep(.35,.62,texture(uBruit,vec2(Z*.35,X*.16+uTps*.22)).r+.25*b2.r);
    eau=max(eau,lac);}
  if(uCrue.x>0.)rive=max(rive,(1.-eau)*smoothstep(.13,.02,P.y-niv(q,uCrue.x)));
  float pr=smoothstep(46.,8.,D)*(1.-eau),tp=smoothstep(13.,3.,D)*(1.-eau);
  // un vrai relief sous l'œil : le point lu glisse selon la hauteur de la matière
  vec2 qg=q*uGrain,qs=qg;if(tp>0.&&Vv.y>.05){vec2 gl=Vv.xz/max(Vv.y,.30)*.020*tp;float hp=0.;for(int i=0;i<3;i++){hp=d2(3.,(qg-gl*(1.-hp))*.36).z*.55+d2(7.,(qg-gl*(1.-hp))*.62).z*.45;}qs=qg-gl*(1.-hp);}
  float pente=1.-N.y,roc=max(smoothstep(.16,.30,pente+(b1.r-.5)*.16+(b0.g-.5)*.05),smoothstep(.10,.55,vR+(.5-N.y)*.5)),gm=smoothstep(.53,.64,b0.r*.55+b1.r*.35+b2.r*.12+min(pente,.2)*.70)*(1.-roc);
  vec4 te=dd(3.,qs*.36,b0.g),fi=d2(3.,qs*1.35+.2),gr=dd(7.,qs*.90,b0.b+b1.g*.4);if(pente>.09){/* D1732 : sur une pente, les pierres se posent sur elle, elles ne s'étirent plus */ vec2 gs;vec3 g3=d3(7.,(P-vec3(0.,vH,0.))*.90,tri(N),gs);gr=mix(gr,vec4(g3.xz*1.2,gs),smoothstep(.09,.17,pente));}
  /* D1711 : les cailloux par traînées, pas semés partout pareil */ float ga=smoothstep(.36,.62,b0.g*.45+b1.r*.35+b0.b*.20);te.z-=te.w*.34*(1.-ga);te.xy*=1.-.65*te.w*(1.-ga);te.w*=ga;float gv=smoothstep(0.,.30,gm*1.12-1.+gr.z+.10*b2.g);vec3 pr_=P-vec3(0.,vH,0.),wt=tri(normalize(mix(normalize(vNb),N,.8*vR)));vec2 ra,rb;vec3 r1=d3(4.,pr_*vec3(.150,.105,.150),wt,ra),r2=d3(4.,pr_*.46*uGrain,wt,rb);
  vec2 g=mix(te.xy*.62+fi.xy*.36*tp,gr.xy*.85,gv)*pr;g*=1.-roc;vec3 gR=(r1*mix(1.,.45,vR)+r2*.85*pr)*roc; /* la pente de la roche se lit dans les trois sens : à plat, une paroi n'en gardait que des traînées */float h=mix(mix(te.z*.6+fi.z*.2,gr.z,gv),ra.x*.8+rb.x*.4,roc);
  // couleurs du lieu : la carte donne la teinte, la matière donne le grain
  float mas=b0.r*.55+b1.r*.45;vec3 li=mix(a,lo,.35),tei=mix(li,uTerre*(.55+dot(lo,vec3(.6))/max(dot(uTerre,vec3(1.)),.01)*1.1),.34);vec3 so=tei*(.55+.95*mas);so*=mix(1.,.46+.95*te.z,pr)*mix(1.,.62+.75*fi.z,tp);so=mix(so,vec3(dot(so,vec3(.33)))*1.35,te.w*.32*pr);
  vec3 pi=mix(vec3(dot(tei,vec3(.33))),tei,.78)*(.44+.70*gr.w)*(.50+.75*smoothstep(.1,.75,gr.z));so=mix(so,pi,gv*pr);
  float yb=vB.y*1.9+textureLod(uBruit,q*.05,0.).r*3.,ba=texture(uBruit,vec2(yb*.061,q.x*.004+q.y*.004)).r;vec3 ro=mix(vec3(dot(lo,vec3(.33))),mix(lo,uTerre*1.4,.35),.62)*(.30+1.05*ra.x)*(.56+.85*rb.x)*(.62+.80*ba);ro*=1.-(.50*ra.y+.30*rb.y)*pr;ro=mix(ro,uTerre*.95*(.55+.7*te.z+.2*b1.r),smoothstep(.62,.90,N.y+(.5-ra.x)*.35)*.62);a=mix(a,so,max(pr*.92,.25)*(1.-eau));a=mix(a,ro,roc*mix(.75,1.,pr));
  float R=mix(.93,.80,roc),O=mix(1.,.45+.75*h,pr*.8),M=0.;vec3 S=vec3(0.),em=vec3(0.);
  // sable poussé par le vent : des filets clairs glissent au ras du sol
  float ve_=smoothstep(.50,.78,texture(uBruit,vec2(q.x*.055-uTps*.045,q.y*.21+b0.r*.35)).r*.7+.5*texture(uBruit,vec2(q.x*.17-uTps*.11,q.y*.63)).r-.12);a=mix(a,uTerre*1.15,ve_*.30*(1.-roc)*(1.-eau)*smoothstep(70.,10.,D));
  // rives mouillées
  a*=1.-.55*rive;R=mix(R,.30,rive*.8);
  // ce que la bataille imprime : chenilles, pas, sang, suie
  {vec2 u=(q-uTraceR.xy)*uTraceR.zw;if(uTourne>.5)u.x=abs(q.x-uOeil.x)<38.?fract(u.x):-1.;bool de_=all(greaterThan(u,vec2(.002)))&&all(lessThan(u,vec2(.998)));if(!de_)u=vec2(.001);{vec4 T=de_?textureLod(uTrace,u,0.):vec4(0.);vec2 px=uTraceR.zw*.022;float c=T.r+T.b*.7;vec2 gt=vec2(texture(uTrace,u+vec2(px.x,0.)).r-texture(uTrace,u-vec2(px.x,0.)).r,texture(uTrace,u+vec2(0.,px.y)).r-texture(uTrace,u-vec2(0.,px.y)).r);float s=(1.-roc)*(1.-eau);
    float To=ouv(q).a,Ta=max(T.a,To);if(Ta>.02){/* D1732 : la chaussée : une terre roulée, plus pâle et plus lisse, un bourrelet de gravier au bord, le milieu bombé */ float ro_=Ta+((b1.r-.5)*.95+(texture(uBruit,q*.52+.3).r-.5)*.80+(b2.r-.5)*.42+(te.z-.5)*.20)*(To>.02?.30:1.),ch=smoothstep(.34,.62,ro_)*s,bo=smoothstep(.02,.30,ro_)*(1.-ch)*s;vec2 pa=px*3.2,gA=vec2(texture(uTrace,u+vec2(pa.x,0.)).a-texture(uTrace,u-vec2(pa.x,0.)).a,texture(uTrace,u+vec2(0.,pa.y)).a-texture(uTrace,u-vec2(0.,pa.y)).a);
      vec3 rc=mix(vec3(dot(tei,vec3(.33))),tei,.60)*(.66+.42*fi.z+.30*gr.z)*(.86+.34*b1.g);rc*=1.+.16*smoothstep(.55,.95,T.a);if(To>.02)rc=vec3(.47,.415,.35)*(.62+.40*fi.z+.34*gr.z)*(.84+.32*b1.g)*(1.+.75*smoothstep(110.,330.,uOeil.y));a=mix(a,rc,ch*.88);a=mix(a,mix(vec3(dot(tei,vec3(.33))),tei,.75)*(.40+.85*gr.z)*(.7+.5*gr.w),bo*.62*pr);g=mix(g,(gr.xy*.34+fi.xy*.30*tp)*pr,ch*.86);g+=gr.xy*.55*bo*pr+gA*.42*s*(ch-bo*.8);h=mix(h,.55+.25*gr.z,ch*.6);R=mix(R,.86,ch*.6);}
    g=g*(1.-.55*c*s)-gt*.62*s;a*=1.-.46*c*s;h-=c*.4*s;float sg=smoothstep(.12,.55,T.g*(.55+.9*te.z+.3*b2.r));a=mix(a,vec3(.060,.016,.020),sg*.85);R=mix(R,.24,sg);}}
  // autour du mucus, la terre est tachée et humide ; dessous, on ne la dessine pas
  if(uMucus.w>0.){float bm=bordM(q)+(b1.r-.5)*.5,mo=uNapC.w>0.?smoothstep(0.,.3,bordM(q)+uNapC.w):0.,k=max(smoothstep(-1.5,-.02,bm),mo);a=mix(a,a*vec3(.40,.27,.33)+vec3(.010,.002,.006),k*.88);R=mix(R,.50,k*.7);O*=1.-.62*smoothstep(-.34,.02,bm);{float fi=smoothstep(.50,.86,d2(2.,q*.34+.2).w+.22*b2.r)*smoothstep(-1.25,-.05,bm);a=mix(a,vec3(.080,.013,.020),fi*.62);}}
  // le parvis des structures : dalles usées, joints, sable qui les recouvre par endroits
  if(uDalle.w>0.){vec2 e=q-uDalle.xy;float d=length(e),sa=smoothstep(.42,.62,b1.r*.6+b0.g*.35+.25*te.z+smoothstep(uDalle.z-1.5,uDalle.z+.1,d)*.34-.10),k=smoothstep(uDalle.z+.05,uDalle.z-.05,d+(b1.r-.5)*.45)*(1.-sa*.92);if(k>0.){vec2 gd=e*1.25,c=abs(fract(gd)-.5);float j=smoothstep(.488,.470,max(c.x,c.y)),ha=fract(sin(dot(floor(gd),vec2(41.3,289.1)))*4375.);vec4 be=d2(6.,q*.42+ha*3.),b8=d2(6.,q*1.7);vec3 bc=vec3(.150,.148,.150)*(.55+.55*be.z+.35*b8.z+.30*(ha-.5));bc*=1.-.45*be.w;bc=mix(uTerre*.42,bc,j);a=mix(a,bc,k);g=mix(g,be.xy*.35+b8.xy*.30*tp+(1.-j)*0.,k);h=mix(h,.35+.5*j,k);R=mix(R,.58+.25*be.w,k);O=mix(O,.55+.45*j,k);}
    // le pied des murs : la terre s'y tasse, la lumière s'y perd
    O*=1.-.62*exp(-pow(max(d-uDalle.z*.925,0.)*1.7,1.3))*step(uDalle.z*.86,d);}
  // D1711 : les cratères. Leur pente éclaire le trou, leur bourrelet lui fait de l'ombre, la terre retournée s'étale en gerbes, la suie noircit le fond
  {vec4 K=crat(q);if(abs(K.r)+K.g+K.b>.006){float e=max(.05,1.3/(uOuvR.z*float(textureSize(uOuv,0).x)));vec2 gc=vec2(crat(q+vec2(e,0.)).r-crat(q-vec2(e,0.)).r,crat(q+vec2(0.,e)).r-crat(q-vec2(0.,e)).r)/(2.*e);float sec=(1.-eau),fond=smoothstep(.01,.15,-K.r),tf=smoothstep(.10,.80,K.b*(.55+.9*te.z))*sec,su=smoothstep(.10,.95,min(K.g,1.1)*(1.42-.95*te.z-.35*gr.z*gv+.6*(b2.r-.5)))*sec;
    vec3 mo=uTerre*vec3(.60,.55,.50)*(.34+.62*te.z+.42*gr.z)*(.62+.7*b2.r)*mix(1.,2.1,smoothstep(-.02,.035,K.r));a=mix(a,mo,tf*.78);g=mix(g,te.xy*1.5+fi.xy*.8*tp+gr.xy*.45,tf*pr*.85);h=mix(h,te.z*.7+gr.z*.3,tf*.7);R=mix(R,.96,max(tf,su));float ouv_=ouv(q).r,pa_=smoothstep(.70,1.45,length(gc))*smoothstep(.02,.07,abs(ouv_))*sec;if(pa_>.01){vec3 Pw=P,wq=tri(normalize(vec3(-gc.x,.6,-gc.y)));vec2 p1,p2;vec3 n1=d3(4.,Pw*vec3(.50,.78,.50),wq,p1),n3=d3(7.,Pw*1.15,wq,p2);float bd=texture(uBruit,vec2((P.y*8.+(b1.r-.5)*2.2+p1.x*.8)*.07,.37)).r;vec3 pc=mix(uTerre*vec3(.62,.54,.46),uTerre*vec3(1.42,1.26,1.08),smoothstep(.36,.62,bd))*(.42+.85*p1.x)*(.55+.80*p2.x)*(1.-.45*p1.y);pc*=mix(.42,1.,smoothstep(-.03,-.20,K.r+(b2.r-.5)*.10));a=mix(a,pc,pa_*.94);g*=1.-pa_;gR=mix(gR,n1*.95+n3*.75*pr,pa_);h=mix(h,p1.x*.6+p2.x*.4,pa_);R=mix(R,.94,pa_);Ng=normalize(vec3(-gc.x,1.,-gc.y));gPa=pa_;}
    su=1.-exp(-1.5*su);float cr=clamp(smoothstep(.08,.26,-K.r)+smoothstep(.60,1.,b1.g+b2.r*.35)*.25,0.,1.);a*=mix(vec3(1.),mix(vec3(.70,.60,.52)*(.72+.55*te.z),vec3(.165,.150,.142)*(.55+.9*te.z),cr),su);O*=1.-CREUX*fond;g+=gc*sec*PENTE;a*=1.+LISERE*smoothstep(.006,.05,K.r)*sec;
    vec2 ds=normalize(uSoleil.xz);float ta=uSoleil.y/length(uSoleil.xz),oc=0.,jt=1.+(ouv_<-.01?.10:.4)*(fract(52.98*fract(dot(gl_FragCoord.xy,vec2(.0671,.00584))))-.5);for(int i=0;i<6;i++){float s=.055*exp2(float(i)*.72)*jt;oc=max(oc,(crat(q+ds*s).r-K.r-s*ta)/(.012+s*.11));}gCreux=1.-clamp(oc,0.,1.)*sec;
    float ag=uTps+1.-K.a;if(K.a>.5&&ag<11.){float nb=texture(uBruit,q*3.7+3.).r*.55+texture(uBruit,q*.9).r*.45;em+=vec3(2.6,.50,.05)*smoothstep(.60,1.05,K.g)*pow(smoothstep(.56,.80,nb+(fi.z-.5)*.22),2.)*(.35+fi.z)*2.2*exp(-ag*.62);}}}
  if(uLacK.x>0.){a=mix(a,vec3(.030,.085,.095),lac);N=normalize(mix(N,vec3(0.,1.,0.),lac));}
  if(eau>0.){vec2 z=q*.35;vec4 e1=texture(uPenteB,z+uTps*.010),e2=texture(uPenteB,z*2.3-uTps*.014);g=mix(g,e1.xy*.012+e2.xy*.012,eau);R=mix(R,.08,eau);a=mix(a,a*.40,eau);O=mix(O,1.,eau);if(ecu>0.){a=mix(a,vec3(.62,.64,.63),ecu*.85);R=mix(R,.75,ecu);}}
  vec3 gt=vec3(g.x,0.,g.y)+gR;vec3 n2=normalize(N-(gt-N*dot(gt,N)*roc));vec3 c=eclaire(vB,n2,Vv,a*1.05,R,M,clamp(O,.12,1.),S)+em;/* vu de haut, ce qui est hors du terrain s'efface */{vec2 e=q-uPays.xy-.5/uPays.zw;float hx=max(abs(e.y),max(abs(e.x*.866+e.y*.5),abs(e.x*.866-e.y*.5)));c*=1.-.80*smoothstep(184.,206.,hx)*smoothstep(70.,190.,uOeil.y);}o=sortie(c,P);}`;

/* ------------------------------------------------------------------ le mucus (D1483, refait en D1741) */
/* Les plis de la peau : deux lectures tournées de la même matière, la même au sommet et au pixel. */
const PLIS = `mat2 T1=mat2(.8,.6,-.6,.8);
`;
export const MUCUS_V = V + `precision highp sampler2DArray;layout(location=0)in vec3 aP;layout(location=1)in vec3 aN;uniform mat4 uVP;uniform sampler2D uNap,uBruit;uniform sampler2DArray uDet;uniform vec4 uNapC;uniform float uTps,uVie;out vec3 vP,vN;out float vO;` + PLIS + `
void main(){vec2 q=aP.xz,u=(q-uNapC.xy)*uNapC.z;vec4 n=textureLod(uNap,u,0.);float d=n.r-uNapC.w,k=smoothstep(.02,.5,d),m=smoothstep(.35,.65,textureLod(uBruit,q*.043,0.).g),h=mix(textureLod(uDet,vec3(q*.17,2.),2.).b,textureLod(uDet,vec3(T1*q*.17*.83+.37,2.),2.).b,m);
  // un flot part du cœur et passe dans les racines : elles gonflent à son passage
  vO=pow(.5+.5*sin(n.a*1.55-uTps*2.0),4.)*n.b*uVie;float g=n.g*(uNapC.w>0.?k*(.55+.45*uVie):1.)*(1.+.30*vO)+(h-.42)*.105*k*smoothstep(.02,.15,n.g)*(1.-.5*n.b)*mix(.35,1.,smoothstep(.40,.62,textureLod(uBruit,q*.043,0.).r))+.012*sin(uTps*.9+q.x*.8+sin(q.y*.7))*k*uVie;vP=vec3(q.x,aP.y+(d>0.?max(g,.012):-.03),q.y);vN=aN;gl_Position=uVP*vec4(vP,1.);}`;
export const MUCUS_F = F + COMMUN + `in vec3 vP,vN;in float vO;uniform vec4 uBrul[24];uniform sampler2D uTrace;uniform vec4 uTraceR;uniform float uVie;uniform vec3 uTerre;out vec4 o;` + PLIS + `
vec4 dd(float k,vec2 u,float m){vec4 a=d2(k,u),b=d2(k,T1*u*.83+.37);b.xy=b.xy*T1;return mix(a,b,smoothstep(.35,.65,m));}
void main(){vec2 q=vP.xz,u=(q-uNapC.xy)*uNapC.z;vec4 n=texture(uNap,u),s=texture(uNapN,u);{vec3 m=normalize(vN);q-=normalize(m.xz+1e-4)*(vP.y-uSolZ)*smoothstep(.10,.32,1.-m.y)*.8;}vec4 b0=texture(uBruit,q*.043),b1=texture(uBruit,q*.21+b0.rg*.1),b2=texture(uBruit,q*1.7),c2=d2(2.,q*.60+.3);
  // le bord : là où il est mince, une pellicule trouée ; les mailles qui restent sont ses filets
  float dv=n.r-uNapC.w,pel=smoothstep(.115,.040,n.g)*smoothstep(1.5,.2,dv),d=dv+(b2.r-.5)*.09-pel*smoothstep(.44,.24,c2.z)*.40;if(d<0.)discard;
  vec3 P=vP,Nb=normalize(vN),Vv=normalize(uOeil-P);float D=length(P-uOeil),pr=smoothstep(40.,7.,D),tp=smoothstep(13.,3.,D),bo=smoothstep(.55,.02,d),loin=smoothstep(4.,34.,D);
  vec4 c1=dd(2.,q*.17,b0.g),c3=d2(0.,q*1.25+.1),c4=d2(1.,q*2.6);
  float h=clamp(c1.z*.68+c2.z*.32*pr+.16*(1.-pr),0.,1.),co=n.b,v=smoothstep(.32,.85,c1.w)*(.75+.25*c2.w)*(1.-bo*.5),sl=clamp(s.w,-4.,4.),as=abs(sl);
  // une racine est faite de brins tordus ; à ses flancs, des tendons tirent la peau
  float p1=sl*4.4+n.a*2.3+1.3*sin(n.a*.8),p2=sl*10.5-n.a*1.7+c3.z*2.,br=sin(p1),b9=sin(p2),fi=(br*.62+b9*.38)*co,te=pow(.5+.5*sin(n.a*8.5+c1.z*6.),4.)*smoothstep(.75,1.25,as)*smoothstep(3.2,1.4,as);
  /* la peau est calme par endroits, fripée ailleurs : partout pareille, elle faisait une mer agitée */float fr=smoothstep(.40,.62,b0.r);vec2 pe=s.xy*smoothstep(0.,.12,d),g=(c1.xy*mix(.34,.86,fr)+c2.xy*mix(.10,.36,fr)*pr)*(1.-.45*co)+c3.xy*(.14+.26*co)*tp+c4.xy*.09*tp;
  // l'humeur s'amasse dans les creux : là, la surface est lisse comme une flaque
  float fl=smoothstep(.31,.15,h+co*.4+(b1.g-.5)*.25)*(1.-bo)*(1.-pel);g*=1.-.80*fl;
  // jeune et sanguine au bord, sombre et tannée près du cœur
  vec3 a=peauM(h,v,b1.r)*mix(vec3(1.10,.98,.94),vec3(.80,.82,.90),smoothstep(1.,7.5,dv+(b0.r-.5)*5.));
  a=mix(a,mix(vec3(.030,.0105,.0165),vec3(.165,.054,.052),clamp(c3.z*.85+.30*fi*pr+.04,0.,1.)),co*.86);a=mix(a,vec3(.300,.165,.130)*(.45+h),smoothstep(.72,.98,br)*co*.34*pr);a=mix(a,vec3(.230,.120,.100)*(.4+h),te*.42*pr);a=mix(a,vec3(.082,.058,.044)*(.5+h),smoothstep(.60,.78,b1.g)*.30*(1.-bo));
  // la pellicule laisse voir la terre
  float tr=pel*(1.-smoothstep(.15,1.05,dv+(c2.z-.42)*1.1+v*.35));{vec4 t=d2(3.,q*.36);vec3 so=uTerre*(.42+.75*t.z)*(.6+.8*b1.r)*vec3(.42,.27,.31)+vec3(.010,.002,.006);a=mix(a,so*vec3(.58,.36,.38),tr*.88);a=mix(a,vec3(.190,.034,.032)*(.5+.8*h),tr*smoothstep(.30,.75,max(c1.w,c2.w))*.75);}
  a=mix(a,vec3(.165,.052,.060)*(.45+.85*h),bo*.42*(1.-pel));a*=1.-.55*smoothstep(.11,.0,d);a=mix(a,a*.34,fl*.75);
  float O=clamp(.28+.98*h,0.,1.)*(1.-.52*smoothstep(.0,3.2,s.z*7.)),R=mix(mix(.42+.22*(1.-h),.27,fl),.30,tr);vec3 S=vec3(.34,.044,.058)*(.03+.14*v+.10*bo+.12*co+.34*tr)*uVie,em=vec3(0.);O=mix(O,.62,bo*.4);O*=1.-.42*co*smoothstep(-.2,-.95,br)*pr;
  // la bataille y laisse des plaies : cratères à vif, bords carbonisés
  q=vP.xz;for(int i=0;i<24;i++){vec4 w=uBrul[i];if(w.w<=0.)continue;float e=length(q-w.xy)/w.z;if(e>1.7)continue;float gb=e+(b1.r-.5)*.8+(h-.5)*.4,k=smoothstep(1.1,.35,gb)*w.w;vec2 ra=(q-w.xy)/max(e*w.z,.01);g+=ra*w.w*(smoothstep(0.,.35,e)*smoothstep(.65,.4,e)*1.3-smoothstep(.6,.75,e)*smoothstep(1.15,.8,e)*.9);a=mix(a,vec3(.014,.010,.011),k*.86);a=mix(a,vec3(.33,.030,.030)*(.5+h),smoothstep(.75,.35,gb)*smoothstep(.10,.35,gb)*w.w*.6);R=mix(R,.72,k*.8);S*=1.-k;em+=vec3(2.6,.50,.05)*smoothstep(.60,.15,gb)*pow(smoothstep(.50,.80,b2.r*.7+c3.z*.35),2.)*2.*max(0.,w.w*2.-1.4);}
  // les pas s'y impriment, et s'y referment
  {vec2 t=(q-uTraceR.xy)*uTraceR.zw,px=uTraceR.zw*.030;if(all(greaterThan(t,vec2(.01)))&&all(lessThan(t,vec2(.99)))){vec4 T=texture(uTrace,t);float c=T.r+T.b*.7;g-=vec2(texture(uTrace,t+vec2(px.x,0.)).r-texture(uTrace,t-vec2(px.x,0.)).r,texture(uTrace,t+vec2(0.,px.y)).r-texture(uTrace,t-vec2(0.,px.y)).r)*.40;a*=1.-.22*c;a=mix(a,vec3(.075,.010,.012),smoothstep(.15,.55,T.g*(.6+.6*h))*.8);}}
  vec2 k=pe*.95;vec3 N=normalize(Nb-vec3(k.x+g.x,0.,k.y+g.y)),Nc=normalize(Nb-vec3(k.x+g.x*.5,0.,k.y+g.y*.5));Ng=normalize(Nb-vec3(k.x,0.,k.y)*.8);
  // le sang pousse par vagues, du cœur vers les organes
  {vec3 x=dFdx(P),y=dFdy(P),r1=cross(y,N),r2=cross(N,x);float de=dot(x,r1),hs=(cos(p1)*2.7+cos(p2)*2.4)*.024*co*tp;vec2 ds=clamp(vec2(dFdx(sl),dFdy(sl)),-.3,.3);N=normalize(max(abs(de),1e-9)*N-sign(de)*hs*(ds.x*r1+ds.y*r2));}em+=vec3(1.3,.16,.12)*vO*(.015+.07*v*v+.20*smoothstep(.45,.95,br)*pr)*(1.-fl);em+=vec3(.9,.10,.17)*v*v*pow(.5+.5*sin(n.r*1.9+uTps*1.5+b0.r*12.),9.)*.085*uVie;
  a=mix(vec3(dot(a,vec3(.4)))*vec3(.75,.66,.62),a,.35+.65*uVie);if(uNapC.z>.035)a*=vec3(.74,.56,.58); // tout juste poussé sur une colonie : sang sombre
  vec3 c=eclaire(P,N,Vv,a,lisse_(R,N,loin*.03),0.,clamp(O,.10,1.),S)+vernis(Nc,Vv,lisse_(mix(.32+.16*b1.g,.25,fl),Nc,loin*.035),O)*mix(.35,1.,uVie)*(1.-.5*bo*(1.-tr))+em;o=sortie(c,P);}`;

/* ------------------------------------------------------------------ les modèles */
const POSE = `
layout(location=0)in vec3 aP;layout(location=1)in float aE;layout(location=2)in vec4 aN;layout(location=3)in vec3 aC;layout(location=4)in uvec4 aM;
layout(location=5)in vec4 iA;layout(location=6)in vec4 iB;layout(location=7)in vec4 iC;layout(location=8)in vec4 iD;layout(location=9)in vec4 iE;
uniform vec3 uMil;uniform float uDem,uT0,uSouffle;uniform int uGenre;uniform sampler2D uOs;uniform vec3 uPiv[12];uniform float uRuine,uRuineH;
mat3 rY(float a){float c=cos(a),s=sin(a);return mat3(c,0.,-s,0.,1.,0.,s,0.,c);}mat3 rZ(float a){float c=cos(a),s=sin(a);return mat3(c,s,0.,-s,c,0.,0.,0.,1.);}
float hh(vec2 p){return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453);}
mat4x3 osse(uint b){int k=int(b)*3;vec4 r[3];for(int i=0;i<3;i++)r[i]=mix(texelFetch(uOs,ivec2(k+i,int(iD.x)),0),texelFetch(uOs,ivec2(k+i,int(iD.y)),0),iD.z);return transpose(mat3x4(r[0],r[1],r[2]));}
vec3 gX=vec3(0.);
void pose(out vec3 p,out vec3 n,out vec3 l){p=aP*uDem+uMil;n=normalize(aN.xyz);l=p;
  if(uGenre==1){mat4x3 a=osse(aM.y),b=osse(aM.z);float w=float(aM.w)/255.;vec3 q=mix(a*vec4(p,1.),b*vec4(p,1.),w);n=normalize(mix(mat3(a)*n,mat3(b)*n,w));p=q;}
  else if(uGenre==2){int b=int(aM.y);bool susp=b<3&&aM.x!=10u&&iD.x<9.;if(aM.x==10u)gX.y=float(aM.z)/255.*44.-iE.z*1.24;int mo=int(iD.x+.5);if(mo>=10){float u=uDem,ja=.055*u*(hh(floor(p.yz*9./u))-.5+sin(p.y*31./u+p.z*17./u)*.4);if(mo==10||mo==11){if(aM.x!=10u)gX.yz=uPiv[1].xz;bool to=b==1||b==2;gX.x=1.-smoothstep(.16*u,.42*u,length(p.xz-uPiv[1].xz));if(to!=(mo==11))p=uPiv[1];}else if(mo<40){int q=mo-12;if(b!=q||p.z*iD.y<0.)p=uPiv[q];}else if(mo==50||mo==51){float c=iD.y+ja;gX.x=1.-smoothstep(.0,.20*u,abs(p.x-c));p.x=mo==50?max(p.x,c):min(p.x,c);}else if(mo==52||mo==53){float s=sign(iD.y),z=p.z*s,c=abs(iD.y)+ja*.7;gX.x=1.-smoothstep(0.,.16*u,abs(z-c));z=mo==52?min(z,c):max(z,c);p.z=z*s;}if(mo!=11&&(mo<12||mo>=40)&&b<3){float e=.5+.5*sin(p.x*8.3/u+iE.x*5.)*sin(p.z*9.1/u+1.)+.35*sin(p.y*17./u+p.x*13./u);p.y*=1.-.16*e*smoothstep(.05*u,.5*u,p.y);p-=n*.035*u*e;}}if(b>2)if(b>2){mat3 r=rZ(-iE.z);p=r*(p-uPiv[b])+uPiv[b];n=r*n;}if(b==2){mat3 r=rZ(iE.y);p=r*(p-uPiv[2])+uPiv[2]-r*vec3(iE.w,0.,0.);n=r*n;}if(b==1||b==2){mat3 r=rY(iE.x);p=r*(p-uPiv[1])+uPiv[1];n=r*n;}if(susp&&(iD.x!=0.||iD.y!=0.)){vec3 q=vec3(0.,uDem*.16,0.);mat3 r=rZ(iD.y);p=r*(p-q)+q;n=r*n;float c=cos(iD.x),s=sin(iD.x);mat3 x=mat3(1.,0.,0.,0.,c,s,0.,-s,c);p=x*(p-q)+q;n=x*n;}}
  else if(uGenre==4&&uRuineH<0.){int b=int(aM.y);if(b>0&&uRuine>0.){vec2 k=floor(vec2((p.z-.25)/.125,p.y/.11));k=clamp(k,vec2(0.),vec2(3.));vec3 c=vec3(-.02,(k.y+.5)*.11,.3125+k.x*.125);float r=hh(k+4.1);if(k.y>.5||r>.45){float q=clamp((uRuine-(3.-k.y)*.10-r*.16)/.42,0.,1.),t=q*q*(r>.5?2.75+.9*(r-.5):.55-r*.9),s=sin(t),z=cos(t),r2=hh(k+9.7);vec2 d=vec2((p.x-c.x)*mix(1.,.42+.3*r2,q),(p.y-c.y)*mix(1.,.62+.4*r,q));d=vec2(d.x*z-d.y*s,d.x*s+d.y*z);n.xy=vec2(n.x*z-n.y*s,n.x*s+n.y*z);p=vec3(c.x-(.36+.50*r2)*q+d.x,mix(c.y,-.028+.05*r,q*q)+d.y,c.z+(p.z-c.z)*mix(1.,.8,q)+(r-.5)*.42*q);{float w=(r2-.5)*2.6*q,cw=cos(w),sw=sin(w);vec2 g=vec2(c.x-(.36+.50*r2)*q,c.z+(r-.5)*.42*q),v=p.xz-g;p.xz=g+vec2(v.x*cw-v.y*sw,v.x*sw+v.y*cw);n.xz=vec2(n.x*cw-n.z*sw,n.x*sw+n.z*cw);}}}}
  else if(uGenre==4&&uRuine>0.&&uRuineH>0.){int b=int(aM.y);if(b>0){float H=float(aM.z)/255.*uDem;vec2 c;float y0=.06,r,am;if(b>250){c=p.xz;r=.5;am=0.;}else if(b>245){c=b==246?vec2(0.):b==247?vec2(-.11,.13):vec2(.10,-.15);y0=b==246?.69:b==247?.498:.552;r=b==246?.12:b==247?.62:.36;am=1.52;if(b==249){c=vec2(0.);y0=.555;r=.05;am=1.50;}}else{c=floor(p.xz/uRuineH+.5)*uRuineH;r=hh(c*7.3+.7);am=r<.62?1.05+.40*r:.10+.25*r;}
    float q=clamp((uRuine-(b>245?.10:r*.42))/(b>245?.88:.50),0.,1.),w=(b==246?4.25:b==247?2.4:b==248?5.3:b==249?.55:hh(c+3.1)*6.283);vec2 d=vec2(cos(w),sin(w));if(b>250){p.y=mix(p.y,.05,min(1.,q*2.)*step(.05,q));}else if(p.y>y0-.004){float t=am*q*q,s=sin(t),k=cos(t),h=p.y-y0,a=dot(p.xz-c,d);p.xz+=d*(a*k+h*s-a);p.y=y0+h*k-a*s-(b>245?0.:H*(am<.6?.55:.10)*q*q);if(b>245)p.y-=y0*.80*q*q*q;float na=dot(n.xz,d);n.xz+=d*(na*k+n.y*s-na);n.y=n.y*k-na*s;}}}
  else if(uGenre==4&&uRuine>0.&&iD.x<59.){int b=int(aM.y);if(b>0){float g=float(b-1)/250.,H=float(aM.z)/255.*uDem,r=hh(vec2(float(b),H*91.)),q=clamp(uRuine*1.7-r*.7,0.,1.);q*=q*(3.-2.*q);p.y-=H*q*(.22+.58*g);float t=q*(.10+.20*r),w=r*39.;vec2 s=vec2(cos(w),sin(w))*t;p.xz+=s*p.y;p.y-=dot(s,n.xz)*.0;n=normalize(n-vec3(0.,dot(s,n.xz),0.));}}
  else if(uGenre==3){float uRu=max(uRuine,iD.y);float so=float(aM.w)/255.,f=sin(uT0*1.7+iD.x+p.x*2.1+p.z*1.7)+.5*sin(uT0*2.9+p.y*4.+iD.x*2.);p+=n*f*so*uSouffle*(1.-uRu);float hb=max(p.y-.25,0.);vec2 ba=vec2(sin(uT0*.8+iD.x),cos(uT0*.63+iD.x*1.7))*.030*hb*hb*(1.-uRu);p.xz+=ba;p.xz+=vec2(cos(iE.x),-sin(iE.x))*iE.w*hb;if(uRu>0.){float r=hh(floor(p.xz*2.7)),q=clamp(uRu*1.5-r*.5,0.,1.);q=q*q*(3.-2.*q);p.y*=1.-q*(.50+.22*r);p.xz*=1.+.10*q*smoothstep(0.,.4,p.y);p+=n*sin(p.x*9.+p.z*7.)*.03*q;}}
  else if(uGenre==5){float hb=max(aP.y,0.);vec2 o=vec2(iA.w,iC.w);float v=sin(uT0*1.9+o.x*.55+o.y*.3)*.5+sin(uT0*4.3+o.x*1.7-o.y)*.22+.45;p.xz+=vec2(v,sin(uT0*2.3+o.y)*.25)*uSouffle*hb*hb;}}
`;
const MONDE = `vec3 w=vec3(dot(iA,h),dot(iB,h),dot(iC,h));if(uAncre>0.){float b=smoothstep(uAncre,0.,p.y);w.y+=(solH(w.xz)-iB.w)*b;}`;
export const MOD_V = V + POSE + TERRAIN + OUVERT + `float fosse(vec2 q){return ouv(q).r;}uniform float uAncre,uRigide;uniform mat4 uVP;out float vK,vG,vH;out vec3 vP,vN,vL,vLN;centroid out vec3 vC;centroid out float vA,vE;flat out int vM;flat out vec4 vD;
void main(){vec3 p,n,l;pose(p,n,l);vec4 h=vec4(p,1.);${MONDE}vP=w;vK=length(vec3(iA.x,iB.x,iC.x));vG=w.y-solH(w.xz)-fosse(w.xz);vN=vec3(dot(iA.xyz,n),dot(iB.xyz,n),dot(iC.xyz,n));vL=l;vLN=normalize(aN.xyz);vC=uGenre==2?gX:uGenre==4?vec3(float(aM.y)/255.):aC*aC;vA=clamp(aN.w,0.,1.);vE=aE;vM=int(aM.x);vD=uRigide>0.?vec4(0.,0.,0.,iD.w):iD;vH=p.y;gl_Position=uVP*vec4(vP,1.);}`;
export const OMB_V = V + POSE + TERRAIN + `uniform float uAncre;uniform mat4 uVP;void main(){vec3 p,n,l;pose(p,n,l);if((uGenre==4||uGenre==0)&&iD.x>59.&&iD.x<70.){if(iD.x<60.5)p.y=min(p.y,iD.y);else p.y=max(p.y,iD.y);}vec4 h=vec4(p,1.);${MONDE}gl_Position=uVP*vec4(w,1.);}`;
export const OMB_F = F + `void main(){}`;

/* D1726 : couleur, ombre et lueur lues à l'intérieur du triangle (centroid) : sur une arête vue par la tranche, elles sortaient de leurs bornes et faisaient une tache */
const TETE_MOD = `in vec3 vP,vN,vL,vLN;centroid in vec3 vC;centroid in float vA,vE;in float vH,vK,vG;uniform float uDens,uFondu;flat in int vM;flat in vec4 vD;uniform vec3 uPeint,uCamp,uLueur,uTerre;uniform float uEch,uRuine,uFeu;out vec4 o;
/* Le bas de chaque chose se fond dans le sol : même terre (ou même mucus), même grain, et l'ombre du contact. */
void ancre(inout vec3 a,inout vec3 g,inout float R,inout float M,inout float O,inout vec3 S,inout vec3 e,vec3 w,vec3 N){float T=clamp(vK*uEch*uFondu,.015,.62);if(vG>T*2.2||uFondu<.005)return;vec2 q=vP.xz;vec4 b0=texture(uBruit,q*.043),b1=texture(uBruit,q*.21+b0.rg*.1);float m=nappe(q,b0.r,b1.r);vec2 s1,s2;vec3 t1=d3(3.,vP*.36,w,s1),t2=d3(2.,vP*.45,w,s2);float n=mix(s1.x,s2.x,m),k=smoothstep(1.,.15,vG/T-(n-.45)*1.15+(b1.r-.5)*.5);k*=mix(1.,.55+.45*smoothstep(-.3,.5,N.y),step(m,.5));vec3 te=mix(uTerre*(.42+.75*s1.x)*(.6+.8*b1.r),peauM(s2.x,s2.y*.5,b1.r),m);a=mix(a,te,k*.94);g=mix(g,mix(t1*.7,t2*1.,m),k);R=mix(R,mix(.93,.30,m),k);M*=1.-k;e*=1.-k;S=mix(S,vec3(.34,.055,.075)*m*.25,k);O*=mix(1.,.42+.58*smoothstep(-.02,T*1.5,vG),.9);}
vec3 noirci(vec3 a,float k,vec4 b){return mix(a,vec3(.018,.016,.015)*(.6+b.g),clamp(k*1.5-b.r*.7,0.,1.));}`;

/** Créatures et gardes : chitine laquée, chair, glandes qui battent. */
export const VIF_F = F + COMMUN + TETE_MOD + `
uniform vec3 uTeint;uniform float uSouffleF;
/* D1726 : le grain suit le membre. x : l'axe de la forme (0 : l'avant, 1 : le haut, 2 : le côté), rangé au-dessus du numéro de matière */
vec3 d3o(int x,float k,vec3 p,vec3 w,out vec2 s){vec3 g=d3(k,x==1?p.yxz:x==2?p.zyx:p,x==1?w.yxz:x==2?w.zyx:w,s);return x==1?g.yxz:x==2?g.zyx:g;}
void main(){int mx=vM,ax=mx>>5;int vM=mx&31;vec3 N=normalize(vN),Vv=normalize(uOeil-vP),w=tri(vLN),l=vL*uDens;Ng=N;vec4 b=b3(vL*.9,w);float cr=vD.w,R=.5,M=0.,O=vA*vA*(.70+.30*vA),nv=max(dot(N,Vv),0.);vec3 a=vC*(.72+.56*b.r)*uTeint,S=vec3(0.),e=vec3(0.),g=vec3(0.);vec2 s,z;if(vM==20){a=vC*uPeint*(.75+.5*b.r);if(dot(N,Vv)<0.)N=-N;vec3 q=eclaire(vP,N,Vv,a,.75,0.,vA,a*.9);o=sortie(q,vP);return;}
  if(vM==0){g=d3o(ax,0.,l*1.25,w,s)*.95;g+=d3o(ax,0.,l*4.1,w,z)*.42;a*=.42+1.05*s.x+.35*z.x;a=mix(a,vec3(.200,.030,.036)*(.5+s.x),s.y*.55);R=.62-.34*s.x-.10*z.x+.10*b.g;S=vec3(.34,.060,.055)*(.45+.55*s.y);{float mb=smoothstep(.44,.62,b3(vL*1.35+.3,w).g*.7+b.a*.3);a=mix(a,a*vec3(.40,.46,.85)+vec3(.004,.002,.006),mb*.75);a=mix(vec3(dot(a,vec3(.33))),a,.84);}O*=.55+.6*s.x;if(uSouffleF>0.)e+=uLueur*vE*vE*(.35+.9*s.y+.5*s.x)*(.72+.28*sin(uTps*1.6+vL.x*4.+vL.y*3.))*1.05*(1.-cr);}
  else if(vM==1){g=d3o(ax,1.,l*.95,w,s)*.55;g+=d3o(ax,1.,l*3.3,w,z)*.40;a*=.40+1.15*s.x+.25*z.x;a=mix(a,a*vec3(1.8,1.5,1.2)+vec3(.012,.007,.005),s.y*.40);R=.20+.30*(1.-s.x)+.22*s.y+.08*b.g;S=vec3(.10,.012,.02)*.6;a+=vec3(.050,.016,.026)*pow(1.-nv,3.);O*=.5+.7*s.x;}
  else if(vM==2){g=d3o(ax,1.,l*3.1,w,s)*.13;a*=.80+.34*s.x;a*=mix(vec3(1.),vec3(.62,.50,.42),smoothstep(.50,.95,s.y)*.40);a*=.86+.28*b.a;R=.24+.16*b.g+.10*s.y;S=vec3(.20,.12,.07)*.30;}
  else if(vM==3||vM==4||vM==7){float p=.70+.30*sin(uTps*2.2+vD.x*.7+vL.x*3.+vL.y*2.);g=d3(2.,l*1.5,w,s)*.55;float ta=smoothstep(.47,.33,b3(vL*1.7+uTps*.010,w).r);if(vM==3){float ve=smoothstep(.055,.008,abs(b3(vL*1.15+.2,w).g-.5))*.9,v2=smoothstep(.045,.006,abs(b3(vL*2.9+.6,w).r-.5))*.5,pe=clamp(ta*.75+ve*.8+v2*.7,0.,1.),co=pow(nv,2.6),bu=smoothstep(.70,.80,b3(vL*4.6-vec3(0.,uTps*.045,0.),w).b)*co;a=mix(uLueur*.022,vec3(.058,.018,.036)*(.6+.8*b.r),pe);e=mix(uLueur*vec3(.40,.34,.45),uLueur*vec3(1.55,1.0,.70)+vec3(.10,.10,.02),co)*(.022+.21*co*(1.-.86*pe)*(.45+.8*s.x)+.12*bu*(1.-pe)+.030*pow(1.-nv,3.)*(1.-pe))*p*vE*1.5*(1.-cr);R=.13+.20*pe;S=uLueur*.07*(1.-pe);}else{e=vC*vC*(.35+4.6*pow(nv,2.6))*p*vE*max(0.,1.-vD.w*2.3)/* les yeux s'éteignent avec la bête */;a=vC*.05;R=.08;}}
  else if(vM==5){float us;g=d3(5.,l*2.2,w,s)*.38;us=smoothstep(.45,.85,s.y+vE*.5);a=mix(uPeint*(1.25+.5*b.r),vec3(.30,.29,.28),us*.55);R=.46+.2*b.g;M=us*.7;}
  else if(vM==9){g=d3(5.,l*2.2,w,s)*.5;a=uCamp*.50*(.7+.5*b.r);R=.4;e=uCamp*.06;}else if(vM==8){R=.07;a=vec3(.010,.013,.018);}
  else if(vM==6){float zz=abs(vL.z),n1=abs(fract(zz*6.5-vL.x*2.6+.55*sin(vL.x*6.+zz*3.)+.55*(b.r-.5))-.5),n2=abs(fract(zz*11.+vL.x*15.+1.5*(b.g-.5))-.5),v=max(smoothstep(.10,.015,n1)*.85,smoothstep(.085,.01,n2)*.5),vi=smoothstep(.35,.75,b3(vL*2.1,w).r);g=vec3(0.);a=mix(vec3(.150,.040,.036),vec3(.070,.022,.046),vi)*(.75+.5*b.g);a*=1.-.62*v;R=.86;M=0.;O=mix(O,1.,.45)*.75;S=mix(vec3(.80,.170,.085),vec3(.36,.062,.11),vi)*(.60+.6*b.a)*(1.-.82*v);}
  else{g=d3(5.,l*3.,w,s)*.6;a*=.8+.8*b.r;R=.55;M=.35;}
  a*=1.22;a=noirci(a,cr,b);S*=1.-cr;R=mix(R,.9,cr*.7);ancre(a,g,R,M,O,S,e,w,N);
  N=relief(vP,N,vL*vK,g);vec3 q=eclaire(vP,N,Vv,a,clamp(R,.07,1.),M,clamp(O,.08,1.),S*vC*2.4+S*.02)+e;
  /* D1726 : le sol éclairé renvoie sa lumière sous le ventre (surtout en l'air, où rien ne la cache), et un liseré court sur les bords à contre-jour */
  {float ha=smoothstep(.3,2.2,vG/max(vK,.05)),lz=pow(clamp(1.-nv,0.,1.),3.)*(.25+.75*pow(max(dot(-Vv,uSoleil)*.5+.5,0.),2.));q+=a*(uTerre*uSolC*(vM==3||vM==6?1.0:2.8)*max(.40-.60*N.y,0.)+uCielB*.30)*O*mix(.30,1.,ha)*(1.-cr*.6)+(a*1.6+S*.6+.006)*uSolC*lz*mix(.35,.75,ha)*O*(1.-cr);}
  float ve=(vM==1?.85:vM==0?.42:vM==2?.55:vM==3?.6:0.)*(1.-cr)*smoothstep(.0,.35,vG/max(vK*uEch*uFondu,.02));if(ve>0.)q+=vernis(normalize(mix(N,Ng,.55)),Vv,vM==1?.24:.34,clamp(O,.08,1.))*ve;o=sortie(q,vP);}`;

/** Machines et structures : tôle peinte et écaillée, panneaux, façades à fenêtres. */
export const MACHINE_F = F + COMMUN + TETE_MOD + `precision highp sampler3D;uniform sampler3D uChC,uChL;uniform vec3 uChO,uChT;uniform float uChD;uniform float uVille,uSale,uJoint;uniform vec2 uFen;uniform vec4 uNum,uNumT;
#define LUEUR_A 3.2
#define LUEUR_B 2.4
#define LUEUR_C 5.
#define REBOND 1.5
float hh(vec2 p){return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453);}
vec2 plan(vec3 p,vec3 n){vec3 a=abs(n);return a.y>a.x&&a.y>a.z?p.xz:a.x>a.z?p.zy:p.xy;}
/* une pente dessinée dans le plan (voir plan), remise dans le repère du modèle */
vec3 dev(vec2 g,vec3 n){vec3 a=abs(n);return a.y>a.x&&a.y>a.z?vec3(g.x,0.,g.y):a.x>a.z?vec3(0.,g.y,g.x):vec3(g.x,g.y,0.);}
float panneaux(vec2 u,out float id){float r=floor(u.y*1.);u.x+=hh(vec2(r,3.))*3.;float L=1.7+2.6*hh(vec2(r,7.));vec2 c=vec2(floor(u.x/L),r);id=hh(c+.5);vec2 f=vec2(fract(u.x/L)*L,fract(u.y));vec2 e=min(f,vec2(L,1.)-f);return smoothstep(.0,.022,min(e.x,e.y));}
/* D1705 : le numéro de l'engin, au pochoir */
float chiffre(vec2 q,int n){if(q.x<0.||q.x>1.||q.y<0.||q.y>1.)return 0.;const int B[10]=int[10](31599,11415,29671,29647,23497,31183,31215,29257,31727,31695);ivec2 c=ivec2(q*vec2(2.999,4.999));vec2 d=abs(q-.5);return float((B[n]>>(14-(4-c.y)*3-c.x))&1)*step(d.x*.6+d.y,.70)*(n==1?1.:step(.05,d.x));}
float numero(vec2 q,int n){q.x+=.5;return max(chiffre(vec2(q.x*2.24,q.y),n/10),chiffre(vec2((q.x-.554)*2.24,q.y),n%10));}
void main(){float cha=vD.z<9.?vD.z:fract(vD.z);vec2 s5,s6;vec3 gd=vec3(0.);vec3 N=normalize(vN),Vv=normalize(uOeil-vP),w=tri(vLN),l=vL/uEch;vec4 b=b3(l*.55,w),c=b3(l*2.7,w);vec2 u=plan(vL,vLN);float cr=vD.w,R=.5,M=0.,h=0.,O=vA,id=0.,use=vE,haut=max(vLN.y,0.);vec3 a=vec3(.1),e=vec3(0.),S=vec3(0.);float F=length(fwidth(vL))/uEch;bool casse=vD.x>9.5,dedans=false;float bord=0.,ver=0.,usu=0.,vcx=vD.x>59.?0.:vC.x;if(vD.x>59.){ // un bâtiment rompu : le socle déchiqueté (60), ou l'un des huit blocs qui en tombent
    float gn=vM==28?0.:sin(vL.x*6.1+vL.z*3.7+1.)*sin(vL.z*5.3-vL.x*2.9)*.7+sin(vL.x*17.+vL.y*13.)*sin(vL.z*19.-vL.y*7.)*.16+(hh(floor(vec2(vL.x+vL.z*.6,vL.z-vL.x*.6)*13.))-.5)*.50+(hh(floor(vec2(vL.x-vL.z*.3,vL.z+vL.y)*41.))-.5)*.22,co_=vD.y*(1.+.42*gn),h2=vD.y*2.3*(1.+.10*gn),d;if(vM==28){if(vD.x>60.5)discard;d=1.;}else if(vD.x<60.5)d=co_-vL.y;else{int q=int(vD.x+.5)-61;float an=atan(vL.z,vL.x)/6.28318*4.+gn*.16,m=fract(an);int sec=int(mod(floor(an),4.));if(sec!=(q&3))discard;d=min(vL.y-co_,min(m,1.-m)*1.57*max(length(vL.xz),.03));d=min(d,(q>3)?vL.y-h2:h2-vL.y);}if(d<0.)discard;bord=smoothstep(.035,.0,d)*smoothstep(0.,.1,cha)*(.45+.55*b.r);if(!gl_FrontFacing){dedans=true;N=-N;}}else if(casse){float tr=b3(l*1.15+vD.x*.37,w).r*.62+b3(l*3.7,w).g*.38+vC.x*.16-.10*smoothstep(.0,-.6,vLN.y);float se=vD.x>10.5&&vD.x<39.?.80:.64;if(vM!=10&&tr>se)discard;bord=smoothstep(se-.055,se,tr);if(!gl_FrontFacing){dedans=true;N=-N;}else if(vD.x<10.5&&vM!=10&&vLN.y>.3){float d=length(vL.xz-vC.yz)/uEch+.025*(b3(l*2.7,w).r-.5);dedans=d<.165;bord=max(bord,smoothstep(.21,.17,d)*.8);}}
  float Gv=uVille>0.?1.1/uEch:1.;
  // D1724 : le blindage des ouvrages. Des tôles aux angles coupés, dont le bord abattu accroche vraiment le soleil ; selon la tôle, un cadre gravé, des bandes, une trappe
  // boulonnée, des ouïes ; des rivets fins, un numéro au pochoir. La peinture s'écaille aux arêtes : l'apprêt, puis le métal. Le relief est calculé, pas deviné : il reste net de près et s'efface de loin
  if(uVille>0.&&(vM==5||vM==13||vM==9)){gd=d3(5.,vL*uDens*1.7*Gv,w,s5)*.085;bool gc=uVille>1.1&&uVille<1.5;float Kp=uVille>1.5?8.:gc?15.:6.6;vec2 q=u/uEch*Kp+1.3;float ro=floor(q.y);q.x+=hh(vec2(gc?floor(ro/3.):ro,3.))*3.;float L=(gc?1.6:1.25)+1.7*hh(vec2(gc?floor(ro/3.):ro,7.));vec2 k=vec2(floor(q.x/L),ro),f=vec2(fract(q.x/L)*L,fract(q.y)),sg=vec2(f.x<L*.5?1.:-1.,f.y<.5?1.:-1.),m2=min(f,vec2(L,1.)-f);id=hh(k+.5);
    float ty=hh(k+9.1),tz=hh(k+4.7),fw=max(length(fwidth(u))/uEch*Kp,1e-4),pr=1.-smoothstep(.035,.16,fw),pf=1.-smoothstep(.012,.050,fw),pl=1.-smoothstep(.15,.6,fw),dc=(m2.x+m2.y-.075)*.7071,d=min(min(m2.x,m2.y),dc);vec2 di=dc<min(m2.x,m2.y)?sg*.7071:m2.x<m2.y?vec2(sg.x,0.):vec2(0.,sg.y),gq=vec2(0.);
    if(vM==13&&uVille>1.5&&uEch<.55&&vL.y>.12&&abs(length(vL-vec3(0.,.075,0.))-.561)<.007)ty=tz=.5; /* les barres de la coupole restent unies */
    a=vM==5?uPeint*(.90+.16*id)*(ty>.62&&ty<.74?1.26:ty<.16?.74:1.):vM==13?mix(uPeint*1.7,vec3(.400,.392,.372),.62)*(.92+.13*id):mix(vec3(dot(uCamp,vec3(.3,.5,.2))),uCamp,.74)*(.40+.16*id);R=.40+.12*b.g+.08*id;M=.30;
    float se=mix(1.,smoothstep(.004,.013+fw,d),pl),li=1.,bv=smoothstep(.006,.016,d)*smoothstep(.050,.030,d);gq+=di*bv*.62*pr;
    if(tz<.30){float s=d-.125;li=smoothstep(.0035,.008+fw,abs(s));gq+=di*sign(s)*smoothstep(.002,.007,abs(s))*smoothstep(.018,.009,abs(s))*.5*pr;}
    else if(tz<.56){float nb=2.+floor(hh(k+2.2)*2.99),x=fract(f.x/L*nb),e=min(x,1.-x)*L/nb,dn=step(.09,m2.y);li=mix(1.,smoothstep(.003,.008+fw,e),dn);a*=1.+(.16*hh(vec2(floor(f.x/L*nb),id*31.))-.08)*pr;gq.x+=(x<.5?1.:-1.)*smoothstep(.002,.007,e)*smoothstep(.022,.010,e)*.5*pr*dn;}
    else if(tz<.70){vec2 ce=vec2(tz<.63?.36:L-.36,.5),v=f-ce,g=abs(v)-vec2(.215,.285);float s=max(max(g.x,g.y),(g.x+g.y+.055)*.7071);vec2 dv=s>max(g.x,g.y)?sign(v)*.7071:g.x>g.y?vec2(sign(v.x),0.):vec2(0.,sign(v.y));li=smoothstep(.004,.011+fw,abs(s));gq-=dv*(s<0.?1.:-.5)*smoothstep(.003,.009,abs(s))*smoothstep(.034,.016,abs(s))*.6*pr;if(s<0.)a*=mix(1.,vM==9?.86:.84,pr);
      vec2 po=abs(v)-vec2(.155,.225),pg=abs(v-vec2(0.,-.02))-vec2(.070,.016);float vi=smoothstep(.018+fw*.5,.012,length(po))*pf,ma=smoothstep(.004+fw*.5,-.002,max(pg.x,pg.y))*pr;a=mix(a,vec3(.050,.052,.056),max(vi*.7,ma*.85));gq.y+=ma*(v.y>-.02?-.5:.5);}
    else if(tz<.765&&vM!=9&&haut<.7){vec2 g=abs(f-vec2(L*.5,.5))-vec2(min(L*.5-.20,.52),.24);float s=max(g.x,g.y),y=fract(f.y*15.),fy=clamp(fw*15.,0.,1.),dn=smoothstep(.004,-.004-fw,s);li=smoothstep(.004,.011+fw,abs(s));a=mix(a,mix(vec3(.018)+a*.95*smoothstep(.15,.62,y),a*.46,smoothstep(.25,.8,fy)),dn);gq.y-=dn*.55*(1.-smoothstep(.15,.5,fy))*step(.15,y);R=mix(R,.6,dn);}
    if(ty>.945&&vM==5)a=mix(a,mix(vec3(dot(uCamp,vec3(.3,.5,.2))),uCamp,.74)*(.34+.22*id),smoothstep(.150,.150+fw,d));
    else if(ty<.010&&vM!=9&&haut<.5){float st=step(.5,fract((f.x+f.y)*2.4));a=mix(a,mix(vec3(.022),vec3(.50,.315,.030),mix(.5,st,pr)),smoothstep(.36,.34,f.y)*step(.06,f.y));}
    else if(ty>.86&&ty<.925&&vM!=9&&abs(vLN.y)<.5){float cx=ty<.90?.42:L-.42,sx=abs(vLN.x)>abs(vLN.z)?-sign(vLN.x):sign(vLN.z);vec2 z=vec2((f.x-cx)*sx/.30,(f.y-.40)/.22);float nu=numero(z,int(10.+89.*hh(k+1.7)));vec2 y=vec2((f.x-cx)*sx/.30,(f.y-.34)/.022);nu=max(nu,step(abs(y.x),.52)*step(0.,y.y)*step(y.y,1.));a=mix(a,vM==5?vec3(.46,.455,.43):vec3(.10,.105,.115),nu*pr*.72);}
    if(pf>0.&&hh(k+8.)>.28){vec2 v=vec2(abs(m2.x-.066)<abs(m2.y-.066)?vec2(m2.x-.066,(fract(f.y/.147+.4)-.5)*.147):vec2((fract(f.x/.147+.4)-.5)*.147,m2.y-.066));bool cx=abs(m2.x-.066)<abs(m2.y-.066);float r=length(v),dn=smoothstep(.0125+fw*.4,.0090,r)*step(.055,d)*pf;vec2 dv=cx?vec2(v.x*sg.x,v.y):vec2(v.x,v.y*sg.y);gq-=dv/.0125*dn*.55;a*=1.-.30*smoothstep(.020,.011,r)*(1.-dn)*pf*step(.055,d);a*=1.+.10*dn;}
    // l'usure : seulement là où l'on frotte, aux bords des tôles et sur les arêtes du volume
    float n1=c.r*.46+b.g*.22+c.g*.32,n2=pr>0.?b3(l*11.,w).g:.5,ex=smoothstep(.034,.0,d)*pr,ch=n1*.45+n2*.55,us=smoothstep(.45,1.,use),ap=max(smoothstep(.655,.685,ch+ex*.110),us*smoothstep(.55,.62,ch)),me=max(smoothstep(.70,.735,ch+ex*.100),us*smoothstep(.63,.69,ch)),ra=smoothstep(.71,.77,texture(uBruit,vec2(u.x*.55,u.y*9.)/uEch).g*.7+c.g*.3)*pf;
    a*=mix(gc?.62:.40,1.,se)*mix(gc?.74:.58,1.,mix(1.,li,pr))*(.90+.20*b.r)*(1.-.10*s5.y);float co=b3(l*vec3(5.,.55,5.),w).g*(1.-haut),co2=texture(uBruit,vec2(u.x/uEch*4.3,u.y/uEch*.30+.2)).g*(1.-haut);
    a*=1.-.22*smoothstep(.46,.74,co)-.26*smoothstep(.50,.72,co2)*mix(.5,smoothstep(.1,1.,f.y),pr);a*=mix(.80,1.,mix(1.,smoothstep(-.02,.13,d),pr));a=mix(a,vec3(.17,.075,.032)*(.6+b.g),smoothstep(.63,.80,b.r*.50+co2*.50)*.38*(1.-me));
    a=mix(a,mix(a*.45,vec3(.115,.070,.052),.55),ap*.75);a=mix(a,vec3(.335,.330,.322)*(.6+.6*c.g),max(me,ra*.5));M=mix(M,.86,me);R=mix(R,.40,me);R=clamp(R+.20*(1.-se)+.16*smoothstep(.5,.75,co2),.2,.9);ver=vM==6?0.:.20*(1.-max(ap,me))*(1.-smoothstep(.5,.7,co2)*.7);gd+=dev(gq,vLN)*(1.-.4*me);}
  // D1725 : le blindage des engins : des plaques soudées aux bords abattus, leurs trappes, leurs ouïes et leurs boulons. Le relief est calculé, il reste net de près
  else if(uVille==0.&&uJoint>.5&&uSale>.45&&(vM==5||vM==13||vM==9)){gd=d3(5.,vL*uDens*1.3,w,s5)*.10;vec2 q=u/uEch*3.3+1.3;float ro=floor(q.y);q.x+=hh(vec2(ro,3.))*3.;float L=1.45+1.8*hh(vec2(ro,7.));vec2 k=vec2(floor(q.x/L),ro),f=vec2(fract(q.x/L)*L,fract(q.y)),sg=vec2(f.x<L*.5?1.:-1.,f.y<.5?1.:-1.),m2=min(f,vec2(L,1.)-f),gq=vec2(0.);id=hh(k+.5);
    float tz=hh(k+4.7),fw=max(length(fwidth(u))/uEch*3.3,1e-4),pr=1.-smoothstep(.030,.13,fw),pb=1.-smoothstep(.010,.034,fw),dc=(m2.x+m2.y-.10)*.7071,d=min(min(m2.x,m2.y),dc),li=1.;vec2 di=dc<min(m2.x,m2.y)?sg*.7071:m2.x<m2.y?vec2(sg.x,0.):vec2(0.,sg.y);
    a=vM==5?uPeint*(.88+.22*id):vM==13?mix(uPeint*1.5,vec3(.345,.340,.325),.66)*(.90+.16*id):mix(vec3(dot(uCamp,vec3(.3,.5,.2))),uCamp,.80)*.58*(.9+.2*id);R=.40+.18*b.g+.08*id;M=.14;float se=mix(1.,smoothstep(.006,.017+fw,d),pr);gq+=di*smoothstep(.010,.022,d)*smoothstep(.062,.036,d)*.58*pr;
    if(tz<.24){vec2 v=f-vec2(L*.5,.5),g=abs(v)-vec2(min(L*.5-.20,.34),.25);float s=max(max(g.x,g.y),(g.x+g.y+.09)*.7071);vec2 dv=s>max(g.x,g.y)?sign(v)*.7071:g.x>g.y?vec2(sign(v.x),0.):vec2(0.,sign(v.y));li=smoothstep(.005,.014+fw,abs(s));gq-=dv*(s<0.?1.:-.5)*smoothstep(.004,.012,abs(s))*smoothstep(.046,.022,abs(s))*.62*pr;if(s<0.)a*=1.-.12*pr;vec2 po=abs(v)-vec2(min(L*.5-.20,.34)-.075,.175);a*=1.-.65*smoothstep(.026+fw*.5,.018,length(po))*pb;}
    else if(tz<.36){vec2 g=abs(f-vec2(L*.5,.5))-vec2(min(L*.5-.24,.30),.20);float s=max(g.x,g.y),y=fract(f.y*12.),fy=clamp(fw*12.,0.,1.),dn=smoothstep(.004,-.004-fw,s);li=smoothstep(.005,.014+fw,abs(s));a=mix(a,mix(vec3(.016)+a*.9*smoothstep(.15,.62,y),a*.46,smoothstep(.25,.8,fy)),dn);gq.y-=dn*.55*(1.-smoothstep(.15,.5,fy))*step(.15,y);}
    else if(tz<.60){float s=f.x-L*(.32+.36*hh(k+2.2));li=smoothstep(.004,.010+fw,abs(s));gq.x+=sign(s)*smoothstep(.003,.010,abs(s))*smoothstep(.032,.016,abs(s))*.5*pr;a*=1.+.10*step(0.,s)*pr;}
    if(pb>0.&&hh(k+8.)>.34){bool cx=abs(m2.x-.088)<abs(m2.y-.088);vec2 v=cx?vec2(m2.x-.088,(fract(f.y/.20)-.5)*.20):vec2((fract(f.x/.20)-.5)*.20,m2.y-.088);float r=length(v),dn=smoothstep(.0140+fw*.4,.0095,r)*step(.072,d)*pb;vec2 dv=cx?vec2(v.x*sg.x,v.y):vec2(v.x,v.y*sg.y);gq-=dv/.0140*dn*.45;a*=(1.-.30*smoothstep(.024,.013,r)*(1.-dn)*pb*step(.072,d))*(1.+.12*dn);}
    a*=.82+.36*b.r;a*=mix(.34,1.,se)*mix(.52,1.,mix(1.,li,pr));a*=mix(.84,1.,mix(1.,smoothstep(-.02,.16,d),pr));float ec=smoothstep(.62,.80,c.r*.50+b.g*.22+smoothstep(.05,.0,d)*pr*.16+use*.30);a=mix(a,vec3(.34,.335,.325)*(.55+.6*c.g),ec*.55);M=mix(M,.90,ec*.7);R=mix(R,.36,ec);R=clamp(R+.22*(1.-se),.2,.9);
    float co=b3(l*vec3(5.,.55,5.),w).g*(1.-haut);a*=1.-.24*smoothstep(.46,.72,co);a=mix(a,vec3(.18,.080,.034)*(.6+b.g),smoothstep(.62,.80,b.r*.55+co*.45)*.26*(1.-ec));gd+=dev(gq,vLN)*(1.-.4*ec);}
  else if(vM==5||vM==13||vM==9){if(uVille>0.)gd=d3(6.,vL*uDens*2.6*Gv,w,s5)*.20;else gd=d3(5.,vL*uDens*1.3,w,s5)*(uVille<0.?.12:.13);float p=mix(1.,panneaux(u/uEch*(uVille>0.?7.:3.1)+1.3,id),smoothstep(.05,.012,F));a=vM==5?uPeint*(.86+.30*id):vM==13?mix(uPeint,vec3(.56,.555,.53),uVille>1.5?.66:uVille>1.1?.46:uVille>0.?.2:.88)*(.86+.22*id):uCamp*.62;
    float i2,p2=mix(1.,panneaux(u/uEch*(uVille>0.?23.:11.)+7.,i2),smoothstep(.020,.006,F));p2=mix(1.,p2,step(uVille>0.?.38:.78,id));if(uJoint<.5){p=1.;p2=1.;id=.45;} /* une armure moulée : pas de tôles jointes */ a*=.80+.40*b.r;a*=mix(.42,1.,p)*mix(.66,1.,p2)*(p2<1.?1.:.95+.10*i2);h=p*.010+c.g*.0015;R=.40+.22*b.g+.10*id;M=.12;float ec=smoothstep(.58,.80,s5.y*.55+c.r*.22+use*.40-.02);if(uJoint<.5){ec=max(ec,smoothstep(.60,.70,c.r*.55+b.g*.30+s5.y*.32)*.75);a*=.80+.42*b.r;M=.34;R=.33+.26*b.g;}a*=1.-.30*s5.y*(1.-ec);a=mix(a,vec3(.42,.41,.40)*(.6+.5*c.g),ec*(use>.5?.85:.30));M=mix(M,.92,ec*(use>.5?1.:.4));R=mix(R,.34,ec);
    if(uVille<0.){vec2 s=vec2(vL.x,abs(vLN.y)>.28?vL.z:vL.y*1.4+.31);s.x+=abs(s.y)*.55;float r0=floor(s.y/.19+.5),L=.62+.9*hh(vec2(r0*r0,4.));vec2 f=vec2(fract(s.x/L+hh(vec2(r0*r0,9.)))*L,abs(fract(s.y/.19)-.5)*.19),d2=vec2(min(f.x,L-f.x),f.y),fw=max(fwidth(s),vec2(1e-4))*1.;float li=max(1.-smoothstep(.0009,.0009+fw.x*1.2,d2.x),1.-smoothstep(.0008,.0008+fw.y*1.2,d2.y))*smoothstep(.02,.006,max(fw.x,fw.y));id=hh(vec2(floor(s.x/L+hh(vec2(r0*r0,9.))),r0*r0));a=vM==13?uPeint*.95:vM==5?vec3(.235,.240,.250):uCamp*.50; /* D1703 : la coque aux couleurs de l'armée, le ventre et quelques plaques clairs */a*=(.80+.36*id)*(.84+.32*b.r)*mix(.62,1.,mix(1.,p2,step(.40,id)))*(.90+.2*i2);a*=1.-.60*li;{float vp=smoothstep(.022,.006,max(fw.x,fw.y)),yb=fract(s.y/.19)-.5;vec2 sg=vec2(f.x<L*.5?1.:-1.,yb<0.?1.:-1.);bool vx=d2.x<.095-abs(yb)*.0&&d2.x<d2.y;float dd=min(d2.x,d2.y);vec2 go=(d2.x<d2.y?vec2(sg.x,0.):vec2(0.,sg.y))*smoothstep(.0010,.0028,dd)*smoothstep(.0090,.0045,dd)*.42;
      if(id>.55&&id<.74){vec2 tv=vec2(f.x-L*.36,yb*.19),tg=abs(tv)-vec2(.060,.042);float ts=max(max(tg.x,tg.y),(tg.x+tg.y+.016)*.7071);a*=mix(1.,smoothstep(.0008,.0024+fw.x,abs(ts)),vp*.65);if(ts<0.)a*=1.-.13*vp;go-=(tg.x>tg.y?vec2(sign(tv.x),0.):vec2(0.,sign(tv.y)))*(ts<0.?1.:-.5)*smoothstep(.0008,.002,abs(ts))*smoothstep(.007,.0035,abs(ts))*.4;}
      vec2 rv=vec2((fract(f.x/.026)-.5)*.026,d2.y-.0125);float rr=length(rv),rn=smoothstep(.0030,.0019,rr)*smoothstep(.006,.0025,max(fw.x,fw.y))*step(.35,hh(vec2(id,2.)));a*=1.+.16*rn-.22*smoothstep(.0052,.0030,rr)*(1.-rn)*smoothstep(.006,.0025,max(fw.x,fw.y));go-=rv/.003*rn*.5;gd+=dev(go*vp,vLN);}a*=1.-.34*smoothstep(.50,.76,b3(l*vec3(.7,5.,5.),w).g)*(1.-haut*.5);a*=1.-.16*smoothstep(.05,.0,min(d2.x,d2.y))*(vM==13?1.:0.);h=0.;M=vM==9?.1:.45;R=vM==5?.36:.27+.10*id+.12*b.g;if(id>.82&&vM==13)a*=.62;float us=smoothstep(.58,.72,c.r*.46+b.g*.30+s5.y*.34+use*.16);a=mix(a,vec3(.40,.395,.39)*(.6+.5*c.g),us*.60);M=mix(M,.9,us*.7);float cav=smoothstep(.62,.20,vA);a*=1.-.46*cav;a=mix(a,vec3(.42,.415,.41)*(.6+.5*c.g),step(.5,use)*smoothstep(.30,.55,c.r*.5+b.g*.4)*.7);ver=.42*(1.-cav)*(1.-.6*us);}
    else{float co=b3(l*vec3(5.,.55,5.),w).g*(1.-haut);a*=1.-(uVille>0.?.32:.20)*smoothstep(.48,.74,co);a=mix(a,vec3(.20,.085,.035)*(.6+b.g),smoothstep(.62,.80,b.r*.55+co*.45)*(uVille>0.?.34:.22)*(1.-ec));}}
  if(uJoint<.5&&(vM==5||vM==13||vM==9||vM==6)){ // D1723 : l'armure des Marines : une peinture satinée, le métal à nu sur les bords abattus, la crasse au fond des creux
    float cav=smoothstep(.60,.22,vA),n1=c.r*.46+b.g*.34+s5.y*.24,ra=smoothstep(.70,.78,texture(uBruit,vec2(u.x*.8,u.y*13.)/uEch).g*.7+c.g*.3)*smoothstep(.03,.008,F),ec=max(use*smoothstep(.26,.50,n1+.10*b.r),max(smoothstep(.70,.76,n1),ra*.55)*.75);
    vec2 pq=u/uEch*3.1+.4;float pr0=floor(pq.y);pq.x+=hh(vec2(pr0,5.))*2.;float pw=max(length(fwidth(pq)),1e-4),pn=1.-smoothstep(.05,.22,pw);vec2 pf=vec2(fract(pq.x/1.7)*1.7,fract(pq.y)),pm=min(pf,vec2(1.7,1.)-pf);float pd=min(pm.x,pm.y),pj=mix(1.,smoothstep(.007,.016+pw,pd),pn),pi=hh(vec2(floor(pq.x/1.7),pr0)+.5);
    a=vM==5?uPeint*(pi>.80?.66:1.10):vM==13?vec3(.335,.330,.318):vM==9?uCamp*.70:vec3(.070,.073,.080);a*=(.80+.42*b.r)*(1.-.50*cav)*(vM==6?1.:mix(.50,1.,pj)*(.94+.12*pi));a*=1.-.20*smoothstep(.45,.70,b3(l*vec3(6.,.8,6.),w).g);a=mix(a,uTerre*.30,cav*.30*(.4+b.g));{float bo=smoothstep(.62,.05,vL.y/uEch+(b.r-.5)*.5)*(.35+.65*smoothstep(.35,.62,c.r));a=mix(a,uTerre*.42,bo*.62);}gd=d3(5.,vL*uDens*1.3,w,s5)*.07;h=c.g*.0008;
    R=vM==6?.46+.2*b.g:.36+.20*b.g;M=vM==6?.70:.10;a=mix(a,vM==6?vec3(.21,.21,.215):vec3(.43,.425,.415)*(.65+.5*c.g),ec*(vM==13?.45:.80));M=mix(M,.90,ec);R=mix(R,.30,ec);ver=vM==6?0.:(.36-.26*ec)*(1.-cav);R+=.14*smoothstep(.40,.66,b.g*.6+c.b*.4);if(vM!=6&&pd<.05){vec2 pg=pm.x<pm.y?vec2(pf.x<.85?1.:-1.,0.):vec2(0.,pf.y<.5?1.:-1.);gd+=dev(pg*smoothstep(.004,.012,pd)*smoothstep(.040,.020,pd)*.45*pn,vLN);}}
  else if(vM==6){gd=d3(5.,vL*uDens*2.1*Gv,w,s5)*.22;a=vec3(.105,.108,.115)*(.45+.8*b.r+.5*s5.y);M=.80;R=.36+.30*c.g;h=c.g*.0015;a=mix(a,vec3(.36),use*.55*smoothstep(.35,.6,c.r));a=mix(a,vec3(.16,.07,.03),smoothstep(.58,.75,b.g*.6+c.r*.4)*.4);}
  else if(vM==7){float gr=uVille>1.5?smoothstep(.0,.05,fract(u.x*7.)):uVille>0.?smoothstep(.10,.22,fract(vL.y/uFen.y*.8))*smoothstep(.06,.14,fract((u.x)/uFen.x*.5)):1.;gr=mix(.72,gr,smoothstep(.02,.006,F)*step(.0,uVille));e=uLueur*(uVille>0.?.95:2.6)*(.55+.9*c.r)*mix(.10,1.,gr);a=vec3(.1);if(uVille>0.&&uFeu>0.){float q=.10+.86*hh(vec2(floor(atan(vL.z,vL.x)*2.6+9.),floor(length(vL.xz)*3.2+1.)))-uFeu;e*=q>.06?1.:q>0.?step(.45,fract(sin(floor(uTps*11.)+q*91.)*437.)):.012;}}else if(vM==14){e=mix(vec3(3.2,.75,.12),uLueur*3.2,uVille<0.?1.:0.)*(uVille<0.?.8:1.);a=vec3(.05);}
  // D1709 : une lampe a une épaisseur : des diodes derrière leur diffuseur, plus vives de face que de biais ; de loin, leur moyenne
  if(vM==7||vM==14){if(uVille<=0.&&uJoint>.5&&(vM==7||uVille==0.)){vec2 g=u/uEch*62.;float fg=max(fwidth(g.x),fwidth(g.y)),dl=length(fract(g)-.5);e*=mix(.42+1.75*smoothstep(.48,.08,dl),.80,smoothstep(.25,.80,fg))*(.40+.72*pow(max(dot(N,Vv),0.),1.5));}if(uVille>0.){vec2 g=u/uEch*(uVille>1.1&&uVille<1.5?64.:30.);float fg=max(fwidth(g.x),fwidth(g.y));vec2 z=abs(fract(g)-.5);float mo=smoothstep(.49,.45-fg,z.x)*smoothstep(.49,.45-fg,z.y),cx=smoothstep(.47,.03,z.x)*smoothstep(.47,.03,z.y),fi=.50+1.05*cx*cx;e+=vec3(dot(e,vec3(.33)))*cx*cx*.45*(1.-smoothstep(.25,.8,fg));e*=mix(mix(uVille>1.1&&uVille<1.5?.62:haut>.5?.80:.16,fi,mo),.86,smoothstep(.25,.8,fg))*(.50+.58*max(dot(N,Vv),0.))*(.92+.12*hh(floor(g)));}}
  // D1709 : une grande porte ouverte : derrière le plan, un vrai volume. Le sol, le fond, les poteaux et les caisses, à leur profondeur, sous des rampes
  else if(vM==27){vec3 tw=normalize(vec3(N.z,0.,-N.x)+1e-5),rd=-Vv;vec3 d=vec3(dot(rd,tw),rd.y,max(.05,-dot(rd,N)));float s=(abs(vLN.x)>abs(vLN.z)?vL.z*-sign(vLN.x):vL.x*sign(vLN.z))/uEch,y=vL.y/uEch-.018,Dp=.34,Hc=.30,tf=d.y<-1e-3?-y/d.y:1e3,tp=d.y>1e-3?(Hc-y)/d.y:1e3,tb=Dp/d.z,t0=min(tf,min(tp,tb));vec3 q=vec3(s+d.x*t0,y+d.y*t0,d.z*t0);float la=.30+.70*exp(-pow((fract(q.z/.115)-.5)*3.2,2.)),so=1.;vec3 cl=mix(vec3(1.,.78,.54),vec3(.80,.92,1.),.35);
    vec3 co=t0==tf?vec3(.17,.165,.155)*(.8+.4*step(.5,hh(floor(q.xz*11.))))*mix(1.,.35,smoothstep(.45,.49,abs(fract(q.x*11.)-.5))):t0==tp?vec3(.05):mix(vec3(.13,.135,.14),vec3(.055,.06,.065),step(.12,fract(q.x*9.)))*(.6+.6*step(.5,hh(floor(vec2(q.x*9.,q.y*14.)))));
    if(t0==tf)co=mix(co,vec3(.40,.27,.03),smoothstep(.006,.003,abs(abs(fract(q.x/.23)-.5)*.23-.085)));if(t0==tp)co+=vec3(5.)*smoothstep(.10,.07,abs(fract(q.z/.115)-.5))*smoothstep(.40,.36,abs(fract(q.x/.11)-.5));
    float o1=0.;for(int i=0;i<2;i++){float zc=i==0?.235:.095,tc=zc/d.z;if(tc<t0){vec2 p=vec2(s+d.x*tc,y+d.y*tc);if(i==0){float k=floor(p.x/.052),hb=.018+.060*hh(vec2(k,9.))*step(.30,hh(vec2(k,4.)));vec2 f=vec2(fract(p.x/.052),p.y/hb);if(p.y>0.&&p.y<hb&&f.x>.07&&f.x<.93){co=mix(uCamp*.55,vec3(.20,.17,.12),step(.35,hh(vec2(k,2.))))*(.55+.5*f.y)*(.8+.3*step(.5,fract(p.x/.013)));q.z=zc;}}else{float f=abs(fract(p.x/.15)-.5)*.15;if(f<.0075){co=mix(vec3(.10,.105,.11),vec3(.42,.27,.03)*step(.5,fract(p.y*42.+f*40.)),step(p.y,.034)*step(0.,p.y));q.z=zc;}}}}
    a=vec3(.02);R=.9;h=0.;M=0.;gd=vec3(0.);e=co*cl*(1.9*la+.35)*mix(1.,.55,q.z/Dp)*(uFeu>0.?mix(1.,.08,smoothstep(.0,.35,uFeu)):1.);}
  else if(vM==8){a=uJoint<-.5?uCamp*(.75+.5*b.r):vec3(.010,.016,.022);R=uJoint<-.5?.16:.05;M=.0;h=0.;if(uVille>0.&&haut<.75&&uFeu<.5){vec3 nn=abs(vLN),rd=-Vv;vec2 dt=nn.x>nn.z?rd.zy:rd.xy;float dz=max(.18,-dot(rd,normalize(vLN)));vec2 q8=(u+dt/dz*.045*uEch)/uEch,k8=floor(q8*vec2(34.,46.)),f8=abs(fract(q8*vec2(34.,46.))-.5);float pr8=smoothstep(.10,.03,abs(fract(q8.y*7.5)-.5))*smoothstep(.46,.38,abs(fract(q8.x*6.5)-.5));
    e=(vec3(1.,.72,.42)*(.050+.035*hh(floor(q8*vec2(9.,5.))))+vec3(1.,.82,.58)*pr8*.85+mix(uLueur,vec3(1.,.55,.2),step(.7,hh(k8+3.)))*step(.90,hh(k8+7.))*smoothstep(.42,.34,max(f8.x,f8.y))*.26)*pow(max(dot(N,Vv),0.),.6)*(1.-smoothstep(.0,.4,uRuine));}}
  else if(vM==10){a=vec3(.045,.043,.042)*(.6+.8*c.r);R=.85;float fz=fwidth(vC.y);if(fz<1e-5)usu=.55*smoothstep(.40,.66,c.r);else{ // D1725 : un maillon : deux patins, son axe, la terre tassée au creux ; un pneu n'en a pas
    float z=fract(vC.y),x=abs(vL.z)-.5275,ft=1.-smoothstep(.16,.50,fz),pa=smoothstep(.08,.15,z)*smoothstep(.80,.73,z)*smoothstep(.116,.108,abs(x))*smoothstep(.006,.016,abs(x)),ax=smoothstep(.075,.03,abs(z-.915));h=(pa*.016+ax*.008)*ft;pa=mix(.52,pa,ft);ax*=ft;float ar=clamp(pa*(1.-pa)*4.,0.,1.)*ft,us=smoothstep(.34,.62,c.r*.6+b.g*.4);
    a=mix(vec3(.050,.048,.047),vec3(.115,.112,.108),max(ax,.35*pa))*(.7+.6*c.r);a=mix(a,uTerre*.34*(.5+.9*b.g),(1.-max(pa,ax*.8))*.85);a=mix(a,vec3(.36,.35,.335)*(.6+.6*c.g),max(ar*.75,pa*us*.40));R=mix(.90,.48,max(ar,pa*us*.8));M=max(ar*.8,pa*us*.6);usu=max(pa,ax*.7)*.80;}}
  else if(vM==11&&uVille>0.&&haut>.7){gd=d3(6.,vL*uDens*1.7*Gv,w,s6)*.40;vec2 q=vL.xz*5.2*Gv+.31,k=floor(q),f=fract(q),z=min(f,1.-f),sg=vec2(f.x<.5?1.:-1.,f.y<.5?1.:-1.);id=hh(k+.5);float fw=max(length(fwidth(q)),1e-4),pl=1.-smoothstep(.12,.5,fw),d=min(z.x,z.y),se=mix(1.,smoothstep(.005,.014+fw,d),pl);vec2 di=z.x<z.y?vec2(sg.x,0.):vec2(0.,sg.y);
    float ta=texture(uBruit,vL.xz*.9*Gv+.37).g*.6+b.g*.4,hu=smoothstep(.60,.72,texture(uBruit,vL.xz*2.3*Gv+.11).r*.7+ta*.3),an=hh(floor(vL.xz*1.1*Gv)+3.)*3.14;vec2 t=mat2(cos(an),sin(an),-sin(an),cos(an))*vL.xz*Gv;float pn=smoothstep(.62,.74,texture(uBruit,vec2(t.x*.35,t.y*7.)+.2).g)*smoothstep(.45,.62,ta);
    a=vec3(.168,.165,.160)*(.86+.24*id)*(.70+.55*s6.x)*(1.-.30*s6.y)*mix(.42,1.,se);a*=1.-.22*smoothstep(.42,.62,ta)-.45*hu*(.4+.6*c.r)-.30*pn;a*=mix(.86,1.,smoothstep(0.,.16,d));R=mix(.80,.42,hu);gd+=vec3(di.x,0.,di.y)*smoothstep(.004,.012,d)*smoothstep(.030,.016,d)*.45*pl;}
  else if(vM==11){gd=d3(6.,vL*uDens*1.7*Gv,w,s6)*.55;float p=panneaux(u*(uVille>0.?6.*Gv:9.),id);p=mix(1.,p,smoothstep(.05,.010,F));a=(uVille>0.?vec3(.178,.175,.168):vec3(.125,.124,.125))*(.75+.35*b.r+.2*id)*mix(.45,1.,p);a*=(.50+.95*s6.x)*(1.-.42*s6.y);a*=1.-.35*smoothstep(.45,.75,b3(l*vec3(4.,.5,4.),w).g);R=.78;h=p*.006+c.g*.002;
    if(uVille>0.&&haut>.9){ // D1709 : une dalle coulée : plate, ses joints, ses plaques refaites, l'huile et les pneus
      gd*=.16;vec2 g=vL.xz/uEch*(uVille>1.5?8.2:uVille>1.1?17.:7.),k=floor(g),f=fract(g),e2=min(f,1.-f);float fj=max(max(fwidth(g.x),fwidth(g.y)),1e-4),jo=smoothstep(.012,.012+fj*1.4,min(e2.x,e2.y)),pq=hh(k+3.);a=mix(vec3(.150,.146,.138),vec3(.118,.120,.124),step(.78,pq))*(.80+.34*b.r)*(.90+.18*hh(k))*mix(.52,1.,mix(jo,1.,smoothstep(.10,.5,fj)));
      a*=1.-.34*smoothstep(.56,.72,b.g*.6+c.r*.35)*(.5+.5*hh(k+7.));a*=1.-.22*smoothstep(.52,.62,texture(uBruit,vL.zx*vec2(3.1,.22)+.3).g);R=.82-.14*smoothstep(.6,.75,b.g);h=jo*.004*(1.-smoothstep(.1,.4,fj))+c.g*.0012;}}
  else if(vM==26){gd=d3(6.,vL*uDens*4.6*Gv,w,s6)*.10;float ro=smoothstep(.45,.66,texture(uBruit,vL.xz*vec2(.35,4.3)+.1).g*.6+b.r*.35);a=vec3(.046,.046,.048)*(.80+.5*c.r)*(1.-.30*ro);a=mix(a,uTerre*.42,.30*smoothstep(.40,.75,b.r)+.10);R=.86-.18*ro;h=c.g*.0012;}
  // D1709 : le bardage nervuré : des bacs d'acier laqués, leurs recouvrements, la rouille qui coule des vis ; sur un toit, les nervures suivent la pente
  else if(vM==25){bool to=haut>.55;float qx=(to?(abs(vLN.z)>=abs(vLN.x)?vL.x:vL.z):u.x)/uEch,qy=(to?(abs(vLN.z)>=abs(vLN.x)?vL.z:vL.x):vL.y)/uEch,K4=uVille>1.5?62.:uVille>1.1?150.:52.,r1=qx*K4,f1=max(fwidth(r1),1e-4),r2=fract(r1),ne=smoothstep(.02,.18,r2)*smoothstep(.70,.54,r2),vu=1.-smoothstep(.25,.85,f1);
    float bx=floor(r1/6.),by=floor(qy*K4/9.+hh(vec2(bx,1.))*0.);id=hh(vec2(bx,by)+.5);float re=fract(qy*K4/9.),fr=max(fwidth(qy*K4/9.),1e-4),rj=smoothstep(.0,.03+fr,re);
    a=to?mix(uPeint*1.15,vec3(.215,.215,.210),.62):mix(uPeint*1.05,vec3(.165,.168,.170),.30);a*=(.84+.26*id)*(.80+.36*b.r)*mix(.90,mix(.62,1.10,ne),vu)*mix(.70,1.,mix(rj,1.,smoothstep(.2,.8,fr)));gd=d3(5.,vL*uDens*1.7*Gv,w,s5)*.05;{float pe=(smoothstep(.0,.05,r2)*smoothstep(.20,.15,r2)-smoothstep(.52,.57,r2)*smoothstep(.72,.67,r2))*.85*vu,p2=smoothstep(.0,.02,re)*smoothstep(.07,.04,re)*.5*(1.-smoothstep(.02,.08,fr));bool xl=abs(vLN.z)>=abs(vLN.x);gd+=to?(xl?vec3(pe,0.,p2):vec3(p2,0.,pe)):dev(vec2(pe,p2),vLN);}R=.44+.18*b.g+.08*id;M=.35;
    float co=to?b3(l*vec3(1.5,1.5,1.5),w).g:b3(l*vec3(7.,.45,7.),w).g;a*=1.-.40*smoothstep(.46,.72,co);a=mix(a,vec3(.155,.070,.032)*(.6+b.g),smoothstep(.55,.74,b.r*.42+co*.50+.10*(1.-re))*.62);if(id>.93)a=mix(a,vec3(.26,.26,.255)*(.7+.4*b.r),.75);if(!to)a*=mix(.62,1.,smoothstep(.0,.030,vH/uEch+.012*b.r));}
  else if(vM==15){a=vec3(.40,.275,.120)*(.62+.55*b.r);M=.80;R=.36+.26*c.g;a=mix(a,vec3(.085,.070,.050),smoothstep(.46,.72,b.g*.6+c.r*.4)*.70);} /* D1709 : un bronze patiné, discret */
  else if(vM==22){float K2=uVille>1.5?26.:uVille>1.1?60.:uVille>0.?24.:uVille<0.?26.:9.,s=fract((u.x+u.y)/uEch*K2),fs=max(fwidth(u.x+u.y)/uEch*K2,1e-4),z=mix(smoothstep(.5-fs,.5+fs,s)*smoothstep(1.,1.-fs,s),.5,smoothstep(.4,1.2,fs)),us=smoothstep(.56,.70,c.r*.5+b.g*.3+use*.30);a=mix(vec3(.020,.020,.022),vec3(.56,.35,.035),z)*(.65+.5*b.r);a=mix(a,vec3(.26,.255,.25),us);M=us*.8;R=.55;}
  else if(vM==24&&uJoint>.5){vec3 q=reflect(-Vv,N);float f=1.-max(dot(N,Vv),0.),cr2=smoothstep(.62,.25,vA),g=(u.x*.75+u.y)/uEch*1.35+dot(Vv,vec3(.9,.3,.7))*1.1,ba=smoothstep(.46,.50,fract(g))*smoothstep(.78,.70,fract(g))+.6*smoothstep(.86,.88,fract(g))*smoothstep(.97,.94,fract(g));a=mix(vec3(.060,.030,.008),vec3(.40,.24,.08),f*f)*(1.-.6*cr2);M=.75;R=.10+.22*smoothstep(.5,.8,b.g)+.4*cr2;h=0.;e=ciel(q,.25)*(.05+.16*ba)*(1.-cr2)+vec3(1.1,.42,.07)*.030;} // D1723 : le verre teinté des cabines : le ciel y passe en reflets obliques, la poussière tient dans les angles
  else if(vM==24){float f=1.-max(dot(N,Vv),0.);a=mix(vec3(.17,.070,.012),vec3(.78,.43,.11),f*f);M=.88;R=.09;h=0.;e=vec3(1.15,.44,.06)*(.075+.30*f*f*f);} // la visière dorée
  else if(vM==23){float K3=uVille>1.5?96.:uVille>0.?120.:30.,y=(abs(vLN.y)>.7?u.x:u.y)/uEch*K3,fy=max(fwidth(y),1e-4),sl=mix(smoothstep(.30,.48,abs(fract(y)-.5)),.45,smoothstep(.4,1.1,fy));a=vec3(.085,.088,.095)*(.35+1.1*sl)*(.7+.5*b.r);M=.7;R=.45;h=sl*.004*(1.-smoothstep(.2,.6,fy));e=vec3(1.05,.30,.045)*(1.-sl)*(uVille>0.?.05+.20*smoothstep(.45,.75,b3(l*.8+uTps*.03,w).r):.10+.42*smoothstep(.40,.75,b3(l*.8+uTps*.03,w).r))*(1.-uFeu);}
  else if(vM==16&&uVille>1.5){gd=d3(7.,vL*uDens*2.6,w,s6)*1.0+d3(4.,vL*uDens*1.1,w,s5)*.5;float co=texture(uBruit,vec2(atan(vL.z+.8,vL.x-.28)*2.,vL.y*.7)).g;a=mix(uTerre*.42,vec3(.105,.098,.094),.62)*(.34+.95*s6.x)*(.62+.6*s5.x)*(1.-.5*s6.y);a*=.80+.42*smoothstep(.40,.66,co);a=mix(a,vec3(.16,.105,.060),smoothstep(.62,.80,c.g)*.35);R=.90;}
  // D1738 : la roche en place, celle des falaises du lieu : des plans cassés, des bancs de teintes différentes, le sable resté sur ce qui est à plat
  else if(vM==28){vec2 ra,rb,rc;vec3 q=vL*4.7,r1=d3(4.,q*vec3(.150,.105,.150)*1.6,w,ra),r2=d3(4.,q*.62,w,rb),r3=d3(4.,q*1.7+.4,w,rc);float yb=vL.y*9.+vL.x*.8-vL.z*.5+b.r*1.3,ba=texture(uBruit,vec2(yb*.061,.3+vL.x*.02)).r,b9=texture(uBruit,vec2(yb*.31,.7)).g;gd=r1*.45+r2*.60+r3*.35;a=mix(vec3(dot(uTerre,vec3(.33))),uTerre,.78)*(.30+.80*ra.x)*(.52+.75*rb.x)*(.66+.55*rc.x)*(.50+.80*ba)*(.80+.35*b9)*1.55;a*=1.-.38*ra.y-.28*rb.y;a=mix(a,uTerre*(.62+.45*rc.x),smoothstep(.58,.90,vLN.y+(.5-rb.x)*.40)*.72);R=.88;}
  else if(vM==16){gd=d3(4.,vL*uDens*.42+vD.x,w,s6)*1.1+d3(4.,vL*uDens*1.7,w,s5)*.6;a=mix(uTerre*.62,vec3(.17,.155,.145),.5)*(.30+.95*s6.x+.35*s5.x)*(1.-.45*s6.y);R=.88;a=mix(a,uTerre*.75,smoothstep(.5,.95,vN.y+b.r*.3-.2)*.6);if(uLueur.x<-.5)a=uTerre*(.34+.62*s6.x)*(.74+.42*s5.x)*(.80+.36*b.r);}
  // la toile : grosse trame, plis, reprises ; la lumière passe au travers. 18 couleur du terrain (camouflage), 19 teinte du camp passée au soleil
  // D1738 : au Marché noir, un filet de camouflage : des lambeaux noués sur une maille, on voit au travers ; et des toiles rapiécées, chacune sa couleur et son usure
  else if(vM==18&&uVille>1.5){float f1=texture(uBruit,u*2.9+.2).g,f2=texture(uBruit,u*7.3).r,f3=texture(uBruit,u*17.).g,fw=length(fwidth(u)),k=f1*.30+f2*.42+f3*.28;if(k<mix(.440,.0,smoothstep(.004,.016,fw)))discard;float ta=smoothstep(.45,.53,f1*.55+b.r*.45),t2=smoothstep(.54,.60,texture(uBruit,u*4.1+.6).r);a=mix(uTerre*vec3(.40,.42,.36),uTerre*1.10,ta);a=mix(a,mix(vec3(dot(uTerre,vec3(.33))),uTerre,.35)*.46,t2);a*=.62+.95*f3;gd=dev((vec2(f2,f3)-.5)*1.5,vLN);R=.95;M=0.;S=a*1.1;O*=.75+.25*smoothstep(.44,.62,k);}
  else if(vM==19&&uVille>1.5){float g9=hh(vec2(floor(vC.x*255.+.5),3.)),le=texture(uBruit,u*vec2(1.7,5.1)).g;vec3 te=g9<.36?uCamp*.72:g9<.60?vec3(.34,.235,.125):g9<.80?vec3(.15,.185,.185):vec3(.36,.33,.28);vec2 q=u*vec2(9.,7.)+.3,k=floor(q),f=fract(q),z=min(f,1.-f);float pi=hh(k+g9*9.),co=smoothstep(.0,.05,min(z.x,z.y));a=te*(.62+.55*b.r)*(.82+.36*hh(floor(u.x*13.+vec2(g9*7.))));if(pi>.80)a=mix(a,pi>.90?vec3(.20,.17,.13):te*.55,.85);a*=mix(.72,1.,co);a=mix(a,uTerre*.55,smoothstep(.50,.75,le)*.55);a*=1.-.45*smoothstep(.60,.76,texture(uBruit,u*3.1+.5).r);R=.93;M=0.;S=a*1.3;gd=dev(vec2(le-.5,texture(uBruit,u*vec2(5.,2.)).r-.5)*.7,vLN);}
  else if(vM==18||vM==19){vec4 t=b3(l*vec3(1.5,4.,1.5),w);float ta=smoothstep(.44,.56,b3(l*1.15+3.,w).r*.7+t.g*.3);a=vM==18?mix(uTerre*.34,uTerre*.95+.02,ta):mix(uCamp*.22,mix(uCamp*.62,vec3(.27,.185,.125),.50),.35+.65*b.r);id=hh(floor(u*uVille*2.1+7.));a*=(.72+.5*t.r)*(.88+.24*id);if(id>.86&&uVille>0.)a=mix(a,vec3(.20,.17,.13),.6);if(uVille==0.)a=uCamp*(.10+.16*b.r)*(.7+.6*t.r);R=.92;M=0.;S=uVille>0.?a*1.5:vec3(0.);h=(t.r-.5)*.012+.0016*sin(u.x*620.)*smoothstep(.004,.001,F);}
  // 20 feuillage et pelouse ; 21 serre : les rangs de culture sous le verre, sous leurs lampes
  else if(vM==20){gd=d3(2.,vL*uDens*9.,w,s5)*.8;float br=length(vN-normalize(vec3(vN.x,.6,vN.z)))*.0+hh(vec2(vC.x*91.,3.)),nv=abs(dot(N,Vv));if(haut<.9&&nv<.40&&b3(vL*6.5,w).g<.50-.5*nv)discard;a=mix(vec3(.024,.056,.012),vec3(.110,.185,.036),s5.x*.75+.35*b.r)*mix(vec3(.8,.95,.8),vec3(1.40,1.10,.66),br*step(.02,vC.x));if(uVille>1.5)a=mix(vec3(dot(a,vec3(.33))),a,.62)*vec3(.92,.80,.74);R=.82;S=a*1.6;O*=.55+.55*s5.x;e=a*(uVille>0.&&uVille<1.1&&length(vL.xz)<.49?1.9:.30)*(1.-uFeu); /* D1709 : le parc de la colonie a son soleil, sous la couronne de la coupole */}
  else if(vM==21){vec2 g=vec2(u.x,vLN.y);float ra=smoothstep(.25,.6,sin((abs(vLN.x)>.9?0.:vLN.z)*9.+1.)*.5+.5),pl=smoothstep(.35,.7,b3(vL*vec3(5.,5.,9.),w).r+.25*ra),mo=smoothstep(.46,.49,abs(fract(vL.x*21.+vL.z*21.)-.5));a=mix(vec3(.030,.045,.036),vec3(.050,.120,.030),pl);R=.08;M=0.;e=mix(vec3(.95,.55,1.),vec3(.55,.95,.45),pl)*(.10+.42*ra)*(.6+.6*b.r)*(1.-uFeu);S=vec3(0.);a*=1.-.6*mo;e*=1.-.5*mo;}
  else if(vM==12){float imm=floor(vC.x*255.+.5),st=floor(hh(vec2(imm,5.))*4.);vec2 ce=uFen*(st==0.?vec2(.62,.80):st==1.?vec2(1.10,.74):st==2.?vec2(.56,.86):vec2(.74,.78)),g=u/ce,k=floor(g),f=fract(g),fw=max(fwidth(g),vec2(1e-4));float mur=1.-step(.7,haut);
    // quatre façades : mur-rideau, bandeaux, lames verticales, baies percées
    vec2 lo=st==0.?vec2(.04,.10):st==1.?vec2(-.1,.34):st==2.?vec2(.20,.05):vec2(.24,.26),hi=st==0.?vec2(.96,.93):st==1.?vec2(1.1,.80):st==2.?vec2(.80,.97):vec2(.76,.80);vec2 q0=smoothstep(lo-fw,lo+fw,f)*smoothstep(hi+fw,hi-fw,f);float v=q0.x*q0.y*mur,pl=(min(hi.x,1.)-max(lo.x,0.))*(hi.y-lo.y);float tech=step(.93,hh(vec2(k.y,imm)));v*=1.-tech;
    float net=1.-smoothstep(.45,1.1,max(fw.x,fw.y));
    // on allume par bureaux entiers : un plateau, une aile, rarement une seule fenêtre
    float n=3.+floor(hh(vec2(k.y,imm+2.))*7.),gr=floor((k.x+floor(hh(vec2(k.y,imm+4.))*9.))/n),act=.20+.38*hh(vec2(imm,8.));float q=hh(vec2(gr*7.+imm,k.y)),et=step(.90,hh(vec2(k.y*3.,imm+6.))),al=max(step(1.-act,q),et),fo=al*(.35+.65*hh(vec2(k.y,gr+imm)));fo+=(1.-al)*step(.94,hh(k+imm))*.5;
    float nb=1.-smoothstep(.35,1.,max(fw.x/n,fw.y));float moy=act*.62+.06,nb2=1.-smoothstep(.35,1.,max(fw.x/n,fw.y)*.25),fl=mix(moy,moy*(.12+2.1*step(.58,hh(floor(g/vec2(n,4.))+imm))),nb2);fo=mix(fl,fo,nb); /* de loin, des plateaux entiers restent allumés ou éteints : jamais un aplat */
    vec3 ch=mix(vec3(1.,.70,.42),mix(vec3(.95,.90,.82),uLueur*.45+.25,step(.8,hh(vec2(imm,gr+3.)))),step(.45,hh(vec2(imm,11.))));
    // derrière la vitre : une pièce, son plafond éclairé, son fond, ses stores
    vec3 nn=abs(vLN),rd=-Vv;vec2 dt=nn.x>nn.z?rd.zy:rd.xy;float dz=max(.12,-dot(rd,normalize(vLN)));dt/=ce;dz/=ce.y;float larg=min(n,4.);vec2 pr=vec2(mod(g.x,larg),f.y);vec3 tt=vec3((dt.x>0.?larg-pr.x:-pr.x)/(abs(dt.x)<1e-4?1e-4:dt.x),(dt.y>0.?1.-pr.y:-pr.y)/(abs(dt.y)<1e-4?1e-4:dt.y),1.9/dz);float t0=min(tt.x,min(tt.y,tt.z));vec3 pi=vec3(pr+dt*t0,dz*t0);float pro=pi.z/1.9;
    float pi_=t0==tt.y?(dt.y>0.?.75+2.2*smoothstep(.16,.10,abs(fract(pi.x)-.5))*smoothstep(.45,.35,abs(fract(pi.z*1.05)-.5)):.30+.25*hh(floor(pi.xz*4.)+k.y)):t0==tt.z?.62-.34*step(pi.y,.18+.30*hh(vec2(floor(pi.x*2.6),k.y+imm)))+.25*step(.75,hh(floor(pi.xy*vec2(1.5,2.))+gr)):.50;pi_*=1.-.35*pro;
    float sto=hh(k*1.7+imm),stv=step(hi.y-(hi.y-lo.y)*sto*sto*.9,f.y)*step(.35,sto);pi_=mix(pi_,.55+.12*step(.5,fract(f.y*14.)),stv);pi_=mix(.72,pi_,net);
    a=mix(st==0.?vec3(.060,.066,.076):st==3.?vec3(.17,.165,.16):vec3(.115,.118,.125),vec3(.20,.19,.18),step(.7,hh(vec2(imm,21.))))*(.6+.7*b.r);a*=1.-.35*smoothstep(.4,.8,b3(l*vec3(4.,.5,4.),w).g);R=.55;M=.25;float vi=mix(pl*mur,v,net);h=-v*.004*net;a=mix(a,vec3(.035,.046,.060),vi);R=mix(R,.10+.10*hh(k+3.),vi);M=mix(M,.55,vi);O*=mix(1.,.80,(1.-v)*net);
    e=ch*fo*pi_*vi*1.05;if(tech>.5&&st!=2.)a*=.55+.45*step(.4,fract(u.x/ce.x*3.));
    e*=step(uFeu*1.05,hh(floor(k/vec2(7.,9.))*3.1+floor(vL.xz*7.4+.5)));}
  if(uVille>0.&&uVille<1.5&&uDens>.99&&(vM==5||vM==11)&&haut<.6){vec2 g=u/(uFen*vec2(1.2,1.)),k=floor(g),f=fract(g);float ra=step(.80,hh(vec2(floor(k.y/4.),floor(vL.x*2.)+3.)))*step(.30,hh(vec2(k.y,9.))),v=smoothstep(.22,.30,f.y)*smoothstep(.72,.64,f.y)*smoothstep(.12,.2,f.x)*smoothstep(.88,.8,f.x)*ra,lo=smoothstep(.5,1.2,max(fwidth(g.x),fwidth(g.y)));float al=step(.60,hh(vec2(floor(k.x/4.),k.y)+17.))*(.4+.6*hh(k+5.));v=mix(v,.22*ra,lo);a=mix(a,vec3(.012,.015,.02),v);R=mix(R,.12,v);e+=mix(vec3(1.,.66,.34),uLueur*.7,step(.7,hh(floor(k/6.))))*v*mix(al,.28,lo)*.95;}
  // D1705 : la peinture de guerre. Deux tons à bords francs, le numéro, les rayures, l'apprêt puis le métal aux arêtes, la boue qui monte du sol
  if(uVille==0.&&uJoint>.5&&uSale>.9&&(vM==5||vM==9||vM==13||vM==6)){float fin=smoothstep(.030,.008,F),hb=vH/uEch;vec2 q=mat2(.94,.34,-.34,.94)*u/uEch;
    if(vM==5){vec4 g0=b3(l*.23+uEch*3.1,w);a*=1.30*mix(1.,.66,smoothstep(.475,.500,g0.r*.65+g0.g*.35));a=mix(a,vec3(dot(a,vec3(.3,.5,.2)))*1.2+.016,.04+.16*haut*b.g);
      if(vD.z>9.){int nu=int(vD.z);float z=0.;if(uNum.z>0.&&abs(vLN.z)>.80)z=numero(vec2((vL.x-uNum.x)*sign(vLN.z)/(uNum.z*1.25),(vL.y-uNum.y)/uNum.z+.5),nu);if(uNumT.z>0.&&vLN.y>.80&&vL.y>uNumT.w)z=numero(vec2((vL.z-uNumT.y)/(uNumT.z*1.25),(vL.x-uNumT.x)/uNumT.z+.5),nu);a=mix(a,vec3(.50,.49,.46)*(.75+.4*b.g),z*.88);}}
    float cav=smoothstep(.62,.20,vA);a*=1.-.46*cav;a=mix(a,uTerre*.30,cav*.34*(.35+b.g));ver=vM==6?0.:.34*(1.-cav);
    float ra=max(smoothstep(.66,.74,texture(uBruit,vec2(q.x*.22,q.y*5.5)).g),smoothstep(.68,.76,texture(uBruit,vec2(q.y*.25+.3,q.x*6.1)).r))*smoothstep(.42,.62,b.g)*fin,ecl=c.r*.50+b.r*.28+vE*.42,net=smoothstep(.075,.025,F),ap=smoothstep(.62,.66,ecl)*net,me=smoothstep(.68,.73,ecl)*net;
    if(vM!=6){R=mix(R,.62,.6);a=mix(a,vec3(.080,.040,.028),ap*.8);a=mix(a,vec3(.36,.355,.35)*(.5+.6*c.g),me);M=mix(M,.85,me);R=mix(R,.36,me);a=mix(a,vec3(.32,.315,.31),ra*.5);}
    float mu=smoothstep(.12,-.10,hb*2.1-.40+(b.r-.5)*.90+(c.g-.5)*.40);mu=max(mu,smoothstep(.60,.80,b3(l*9.7,w).r*.72+b3(l*2.3,w).g*.32)*smoothstep(.85,.20,hb)*fin*.75);a=mix(a,mix(uTerre*.26,uTerre*.58,c.r*.7+b.g*.3),mu*.93);R=mix(R,.95,mu);M*=1.-mu;ver*=(1.-mu)*(1.-.7*max(me,ap));}
  // poussière du terrain, puis brûlure
  float po=clamp(smoothstep(.36,.0,vH/uEch)*(.25+.75*b.r)+haut*.16*b.g,0.,1.)*uSale*(1.-usu);if(vM!=7&&vM!=14&&vM!=8&&vM!=20){a=mix(a,uTerre*.62,po*.72);R=mix(R,.93,po*.7);M*=1.-po*.8;}
  if(casse){float to=clamp(bord+vcx*.9,0.,1.);a=mix(a,vec3(.15,.13,.12)*(.5+c.g),to*.8);M=mix(M,.8,to);e+=vec3(4.5,1.05,.12)*to*to*cha*(.35+1.4*c.g);if(dedans){a=vec3(.022,.019,.017)*(.4+b.g);M=0.;R=.95;O*=.35;e=vec3(2.2,.42,.04)*cha*smoothstep(.45,.8,b.r)*(gl_FrontFacing?.12:1.);}}
  float k=max(cr*(casse?.80:1.),uFeu*mix(.34,.92,smoothstep(.36,.66,b3(vL*vec3(3.1,1.15,3.1)+7.,w).r*.62+b.r*.30+.16*uFeu))*(vM==13||vM==5?.86:1.))*(vM==28?.42:1.);a=noirci(a,k,b);e*=1.-smoothstep(.2,.8,cr);e*=1.-smoothstep(.05,.7,uRuine)*.94;M*=1.-k*.6;R=mix(R,.92,k*.6);e+=vec3(2.6,.55,.07)*pow(c.g,4.)*6.*smoothstep(.5,.9,b.r)*max(cr*cha,uRuine*.5);
  if(dedans&&gl_FrontFacing){a=vec3(.006);e*=.15;R=1.;M=0.;O=.05;S=vec3(0.);}
  if(vM==17){float dx=vL.z,ty=vL.y,f1=texture(uBruit,vec2(dx*4.1+.06*sin(ty*21.+uTps*2.),ty*.62+uTps*.30)).r,f2=texture(uBruit,vec2(dx*2.3+.3,ty*.21+uTps*.17)).g,f3=texture(uBruit,vec2(dx*1.1,ty*.9+uTps*.52)).r,f=smoothstep(.40,.66,f1*.42+f2*.40+f3*.24+.26*smoothstep(.34,.02,ty)-.10*smoothstep(.30,.40,ty));/* D1701 : l'eau tombe en rideaux fins et blanchit en tombant */float f4=texture(uBruit,vec2(dx*15.+.08*sin(ty*33.+uTps*3.),ty*1.05+uTps*.74)).g,f5=texture(uBruit,vec2(dx*31.,ty*2.1+uTps*1.05+.4)).r,vo=smoothstep(.40,.62,f4*.6+f5*.4);f=clamp(f*(.62+.62*vo)+.16*(vo-.5),0.,1.);a=mix(vec3(.022,.072,.080)*(.7+.7*f5),vec3(.60,.67,.69)*(.46+.34*f3+.44*vo),f);R=mix(.10,.72,f);M=0.;e=vec3(0.);O=mix(O,1.,.6);gd=vec3(0.);}
  // D1496 : le mucus de l'Essaim gagne les ruines de la colonie, du sol vers le haut
  if(uMucus.w>0.&&uRuine>0.&&uVille>0.){vec2 s7;vec3 g7=d3(2.,vL*uDens*2.3,w,s7);float bm=bordM(vP.xz)+(b.r-.5)*2.2+(c.g-.5)*.6-vH*1.25,fi=smoothstep(.40,.78,s7.y+.22*(c.g-.5)),m7=max(smoothstep(-.02,.30,bm),fi*smoothstep(-1.5,-.1,bm)*.92),bo=m7*smoothstep(.95,.2,bm);if(m7>0.){a=mix(a,mix(peauM(s7.x,s7.y,b.g),vec3(.120,.034,.040)*(.45+.85*s7.x),bo*.45),m7);gd=mix(gd,g7*.55,m7);R=mix(R,.40+.24*(1.-s7.x),m7);M*=1.-m7;S=mix(S,vec3(.34,.044,.058)*(.03+.26*s7.y),m7);O=mix(O,clamp(.35+.8*s7.x,0.,1.),m7);e*=1.-m7;e+=vec3(.9,.10,.17)*s7.y*s7.y*m7*.10*pow(.5+.5*sin(bm*2.4-uTps*1.6+b.r*8.),6.);}}
  O*=O;if(uVille>0.&&haut>.9&&(vM==11||vM==26||vM==6&&vH<.02)){ /* D1709 : une cour reste une cour : le sable s'y pose par plaques, il ne la recouvre pas */ float sa=smoothstep(.50,.72,b.r*.62+texture(uBruit,vP.xz*.11).g*.40);a=mix(a,uTerre*.60*(.7+.6*c.r),sa*.62);R=mix(R,.94,sa);h*=1.-sa;}else ancre(a,gd,R,M,O,S,e,w,N);if(dedans&&gl_FrontFacing){o=vec4(brume(vec3(.006,.005,.004)+e,vP),1.);return;}
  // D1724 : ce que ce point voit du ciel, et ce que les lampes voisines lui envoient
  if(uVille>0.||uChD>0.){vec3 n0=normalize(vLN);float vi=texture(uChC,((vL+n0*uChD*1.6-uChO)*uChT).xzy).r/max(.50+.50*n0.y,.42);vec3 g1=texture(uChL,((vL+n0*uChD*2.4-uChO)*uChT).xzy).rgb,g0=texture(uChL,((vL-n0*uChD*2.-uChO)*uChT).xzy).rgb;g1=max(g1*g1-g0*g0*.55,0.);g1/=1.+g1*1.6;
    O*=uVille>0.?.14+.86*pow(clamp(vi,0.,1.),1.25):.34+.66*smoothstep(.0,.9,vi);if(vM!=7&&vM!=14)e+=(a*(1.-.55*M)+.012)*(g1.x*mix(uLueur,vec3(dot(uLueur,vec3(.33))),.22)*LUEUR_A+g1.y*(uVille<0.?uLueur*2.2:vec3(3.2,.75,.12))*LUEUR_B+g1.z*vec3(1.,.72,.44)*LUEUR_C)*(1.-smoothstep(.0,.6,uFeu))*(1.-smoothstep(.05,.7,uRuine)*.94);}
  Ng=N;N=relief(vP,N,vL*vK,gd);if(vM==10&&usu>0.)N=bosse(vP,N,h*vK);vec3 q=eclaire(vP,N,Vv,a,clamp(R,.05,1.),M,clamp(O,.06,1.),S)+e;
  // D1725 : le sable en plein soleil éclaire par-dessous : le ventre d'un vaisseau, les flancs d'un char
  if(uVille<=0.){float bs=uJoint<.5?.72-.28*N.y:.5-.5*N.y,ht=uVille<0.?1.:smoothstep(.02,.75,vG/max(vK*uEch,.01));vec3 so=uTerre*uSolC*max(uSoleil.y,.2)*ht*O,ga=mix(vec3(dot(a,vec3(.33))),a,.72);q+=so*(ga*(1.-.5*M)*bs*(.55+.75*bs)*REBOND+mix(vec3(.05),a+.05,M)*smoothstep(.10,-.60,reflect(-Vv,N).y)*(1.-R)*.9);}
  if(ver>0.)q+=vernis(normalize(mix(N,Ng,.7)),Vv,.26,clamp(O,.06,1.))*ver;o=sortie(q,vP);}`;

/* D1710 : un seul programme pour toutes les matières se compile en neuf secondes sous Windows, et ce temps croît bien plus vite que le
   nombre de matières. On le découpe donc : une version par sorte de modèle (uVille) et par famille de matières, que la carte graphique prépare
   ensemble, et seulement si la scène s'en sert. Les triangles d'un modèle sont rangés dans l'ordre des familles (voir Moteur.modele). */
const FAMILLES = { V: [[5, 13, 9, 6, 15, 7, 14, 10, 8], [12, 27, 21, 22, 23, 25], [11, 26, 16, 28, 20, 17, 18, 19, 24]], E: [[5, 9, 13, 6, 7, 14, 15], [8, 10, 11, 12, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27]] };
/** La famille d'une matière, pour un ouvrage ou pour un engin. */
export const famille = (ville) => { const T = new Uint8Array(256); FAMILLES[ville > 0 ? 'V' : 'E'].forEach((L, k) => L.forEach((m) => (T[m] = k))); return T; };
const garde = (f, L) => { const S = new Set(L); return f.replace(/vM==(\d+)/g, (m, n) => (S.has(+n) ? m : 'false')).replace(/vM!=(\d+)/g, (m, n) => (S.has(+n) ? m : 'true')); };
/** Le texte d'un programme de modèle : 'machine|<uVille>|<famille>', 'herbe' ou 'vif'. */
export function matiere(k) {
  if (k === 'herbe') return garde(VIF_F, [20]); if (k === 'vif') return garde(VIF_F, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
  const [, v, g, infeste] = k.split('|'); let f = MACHINE_F.replace('uniform float uVille,uSale,uJoint;', `const float uVille=${(+v).toFixed(1)};uniform float uSale,uJoint;`);
  // un ouvrage ne se casse qu'en blocs, un engin qu'en pièces ; le mucus ne gagne que la colonie infestée
  f = v > 0 ? f.replace('bool casse=vD.x>9.5', 'bool casse=false').replace('else if(casse){float tr', 'else if(false){float tr') : f.replace('if(vD.x>59.){ //', 'if(false){ //'); if (!infeste) f = f.replace('if(uMucus.w>0.&&uRuine>0.', 'if(false&&uRuine>0.');
  return garde(f, FAMILLES[v > 0 ? 'V' : 'E'][g]);
}
/** Pour les petits appareils : moitié moins de lectures d'ombre et de lumières (les plus fortes sont rangées en tête). */
/* D1715 : bords lissés sur la lumière serrée, creux d'ombre à six points, image agrandie par une courbe ; en échange, ni frange de couleur ni mise au point, et des rayons de soleil en huit pas */
const LEGER = [
  ['SERRE=0.', 'SERRE=1.'],
  ['ivec2(gl_FragCoord.xy)&3;float g=(float((ij.x*4+ij.y*7+(ij.x^ij.y)*3)&15)+.5)/16.', 'ivec2(gl_FragCoord.xy)&1;float g=(float(ij.x*2+ij.y*3&3)+.5)/4.'],
  ['for(int i=0;i<12;i++){float r=(float(i)+.5)/12.', 'for(int i=0;i<6;i++){float r=(float(i)+.5)/6.'],
  ['s*uRayon*.24', 's*uRayon*.48'],
  ['for(int y=-2;y<=1;y++)for(int x=-2;x<=1;x++){vec2 u=vU+(vec2(x,y)+.5)*e;', 'for(int y=0;y<2;y++)for(int x=0;x<2;x++){vec2 u=vU+(vec2(x,y)-.5)*e;'],
  ['CREUX .52', 'CREUX .74'],
  ['const bool FIN=true;', 'const bool FIN=false;'],
  ['PENTE 1.', 'PENTE 1.45'],
  ['LISERE 0.', 'LISERE .30'],
  ['for(int i=0;i<8;i++)a+=', 'for(int i=0;i<4;i++)a+='],
  ['for(int i=0;i<8;i++)f+=', 'for(int i=0;i<4;i++)f+='],
  ['return a*.125;', 'return a*.25;'],
  ['for(int i=0;i<8;i++){vec4 L=uLum[i];', 'for(int i=0;i<4;i++){vec4 L=uLum[i];'],
  ['void main(){vec2 q=vU-.5', `/* agrandir par une courbe (Catmull-Rom, cinq lectures), bornée par les voisins : net, sans escalier ni liseré. v : la moyenne autour, pour le piqué */
vec3 grand(vec2 u,out vec3 v){vec2 p=u*uRes,b=floor(p-.5)+.5,f=p-b,w0=f*(-.5+f*(1.-.5*f)),w1=1.+f*f*(-2.5+1.5*f),w2=f*(.5+f*(2.-1.5*f)),w3=f*f*(-.5+.5*f),w=w1+w2,m=(b+w2/w)/uRes,a=(b-1.)/uRes,z=(b+2.)/uRes;vec3 C=serre(texture(uC,m).rgb),L=serre(texture(uC,vec2(a.x,m.y)).rgb),R=serre(texture(uC,vec2(z.x,m.y)).rgb),T=serre(texture(uC,vec2(m.x,a.y)).rgb),B=serre(texture(uC,vec2(m.x,z.y)).rgb);
  v=ouvre((L+R+T+B)*.25);vec3 c=C*w.x*w.y+L*w0.x*w.y+R*w3.x*w.y+T*w.x*w0.y+B*w.x*w3.y;c/=w.x*w.y+(w0.x+w3.x)*w.y+(w0.y+w3.y)*w.x;return ouvre(clamp(c,min(C,min(min(L,R),min(T,B))),max(C,max(max(L,R),max(T,B)))));}
void main(){vec2 q=vU-.5`],
  ['float z=texture(uProf,vU).r,co=cf(z),net=1.;vec3 c=texture(uC,vU).rgb,c0=c;', 'float co=0.,z=1.,net=1.;vec3 vm,c=grand(vU,vm),c0=c;'],
  ['vec2 e=1./uRes;vec3 v=(texture(uC,vU+vec2(e.x,0.)).rgb+texture(uC,vU-vec2(e.x,0.)).rgb+texture(uC,vU+vec2(0.,e.y)).rgb+texture(uC,vU-vec2(0.,e.y)).rgb)*.25;c+=clamp(c0-v,-.25*c0,.25*c0+.02)*.55*net;', 'c+=clamp(c0-vm,-.25*c0,.25*c0+.02)*.24;'],
  ['float ab=dot(q,q)*.0016;c.r+=(min(texture(uC,vU+q*ab).r,12.)-min(c0.r,12.))*.6*net;c.b+=(min(texture(uC,vU-q*ab).b,12.)-min(c0.b,12.))*.6*net;c=max(c,0.);', 'c=max(c,0.);'],
  // D1724 : les tôles gardent leurs joints et leurs trappes ; ni rivets, ni numéros, ni second grain
  ['if(pf>0.&&hh(k+8.)>.28){', 'if(false){'],
  ['else if(ty>.86&&ty<.925&&vM!=9&&abs(vLN.y)<.5){', 'else if(false){'],
  ['n2=pr>0.?b3(l*11.,w).g:.5', 'n2=c.r'],
  ['ra=smoothstep(.71,.77,texture(uBruit,vec2(u.x*.55,u.y*9.)/uEch).g*.7+c.g*.3)*pf', 'ra=0.'],
  ['g0=texture(uChL,((vL-n0*uChD*2.-uChO)*uChT).xzy).rgb;', 'g0=vec3(0.);'],
  ['if(pb>0.&&hh(k+8.)>.34){', 'if(false){'],
  ['vec2 d=(uSolE-vU)/22.', 'vec2 d=(uSolE-vU)/8.'],
  ['for(int i=0;i<22;i++)', 'for(int i=0;i<8;i++)'],
  ['uSolT*(s/22.)', 'uSolT*(s/8.)'],
];
export const allege = (f) => LEGER.reduce((g, [a, b]) => g.replace(a, () => b), f);

/* ------------------------------------------------------------------ fumées, flammes, traits */
export const EFF_V = V + `layout(location=0)in vec4 iP;layout(location=1)in vec4 iX;layout(location=2)in vec4 iC;layout(location=3)in vec4 iK;uniform mat4 uVP,uV;uniform vec3 uOeil,uSoleil;out vec2 vU;out vec4 vC;flat out vec4 vK;out vec3 vP;out float vZ,vT;
void main(){vT=iP.w;vec2 q=vec2[4](vec2(-1.,-1.),vec2(1.,-1.),vec2(-1.,1.),vec2(1.,1.))[gl_VertexID];vU=q;vC=iC;vK=iK;vec3 D=vec3(uV[0][0],uV[1][0],uV[2][0]),H=vec3(uV[0][1],uV[1][1],uV[2][1]),p=iP.xyz;int k=int(iK.x);
  if(k==2)vK.w=(vK.y!=3.?dot(D,uSoleil)>0.:iK.w>.5)?1.+iK.w:-1.-iK.w; /* D1738 : le signe, le miroir ; le reste, le tirage de cette bouffée */
  if(k==1||k==4){vec3 a=iX.xyz,c=cross(normalize(a),normalize(uOeil-p));float l=length(c);c=l>.02?c/l:D;p+=a*(q.y*.5+.5);float ec=length(uOeil-p),la=k==1&&iK.y<1.5?min(iP.w,ec*(iK.y>0.?.021:.0110)):iP.w;if(k==1&&iK.y<1.5){float mi=ec*.0021;if(la<mi){vC.rgb*=pow(la/mi,.55);la=mi;}}p+=c*q.x*la;}
  else if(k==3){vec3 n=normalize(iX.xyz),t=normalize(cross(n,abs(n.y)>.9?vec3(1.,0.,0.):vec3(0.,1.,0.))),b=cross(n,t);p+=(t*q.x+b*q.y)*iP.w;}
  else{float c=cos(iX.x),s=sin(iX.x);vec2 r=vec2(q.x*c-q.y*s,q.x*s+q.y*c);if(k==2&&iK.y>3.5)H=normalize(H+vec3(0.,1.6,0.));p+=(D*r.x+H*r.y)*iP.w;if(k==2){if(iK.y>3.5||iK.y<.5)p+=H*iP.w*.88;else if(iK.y<2.5)p+=H*iP.w*.22;}}
  vP=p;vZ=-(uV*vec4(p,1.)).z;gl_Position=uVP*vec4(p,1.);}`;
export const EFF_F = F + COMMUN + `in vec2 vU;in vec4 vC;flat in vec4 vK;in vec3 vP;in float vZ,vT;uniform sampler2D uProf;uniform sampler2DArray uPlanche;uniform vec2 uEcran;uniform float uSujet;out vec4 o;
vec3 braise(float b){return vec3(9.5,3.3,.45)*vec3(pow(b,2.05),pow(b,2.75),pow(b,4.4));}
vec4 pl(float i,vec2 u){vec2 c=vec2(mod(i,8.),floor(i/8.));return texture(uPlanche,vec3((c+clamp(u,.01,.99))/8.,vK.y));}
void main(){float prof=texture(uProf,gl_FragCoord.xy/uEcran).r,s=prof-vZ;int k=int(vK.x);float d=length(vU);vec4 c;
  if(k==0){float g=exp(-d*d*4.5)-.011;c=vec4(vC.rgb*max(g,0.)*smoothstep(.2,3.,vZ),0.);c*=smoothstep(-.02,max(.25,vK.w*.45),s);}
  /* D1725 : le jet d'un réacteur (2) : un cœur blanc, ses disques de choc, une gaine qui s'effile et tremble ; le souffle d'une nacelle (3) : un cône court qui s'ouvre et se perd */
  else if(k==1&&vK.y>1.5){float x=abs(vU.x),y=1.-(vU.y*.5+.5),ph=fract(dot(floor(vC.rgb*7.),vec3(1.7,2.3,.9)))*6.+vP.z*3.,n=texture(uBruit,vec2(vU.x*.10+ph,y*.45-uTps*2.3)).r-.5,g;vec3 e;
    if(vK.y<2.5){float w=mix(.40,.05,pow(y,.75))*(1.+n*.7),co=exp(-x*x/(w*w*.16)),ga=exp(-x*x/(w*w)),di=pow(.5+.5*cos(y*26.),6.)*smoothstep(.62,.05,y);e=vC.rgb*(ga*.30+co*.34*(1.-y))+vec3(dot(vC.rgb,vec3(.33)))*co*(smoothstep(.30,.0,y)*.22+di*.42);g=smoothstep(1.,.35,y+n*.35)*smoothstep(0.,.012,y);}
    else{float w=mix(.42,.95,y),ga=exp(-x*x/(w*w*.30));e=vC.rgb*ga*(.55+.45*smoothstep(.25,.0,y))*(1.+n*1.1);g=pow(max(1.-y,0.),2.1);}
    c=vec4(e*g*vC.a*smoothstep(1.,.80,x)*smoothstep(.35,2.4,vZ),0.);c*=smoothstep(-.02,.10,s);}
  else if(k==1){float x=abs(vU.x),y=vU.y*.5+.5;float g=exp(-x*x*9.)+exp(-x*x*90.)*2.2,l=smoothstep(0.,.75,y)*smoothstep(1.,.94,y);if(vK.y>0.)l=1.;l*=smoothstep(.35,2.4,vZ);c=vec4((vC.rgb*g+vec3(exp(-x*x*110.))*dot(vC.rgb,vec3(.3)))*l*vC.a,0.);c*=smoothstep(-.02,.08,s);}
  else if(k==4){float x=abs(vU.x),y=vU.y*.5+.5,n=texture(uBruit,vec2(vU.x*.10+vK.z,y*.22+vK.z*3.)).r,a=smoothstep(1.,.2,x+(1.-y)*.4)*smoothstep(0.,.35,y)*smoothstep(1.,.8,y)*smoothstep(.28,.62,n+.25*y)*vC.a*smoothstep(-.02,.12,s);vec3 L=uSolC*.20*(1.1-.7*vU.x)+mix(uCielB,uCielH,.5)*.6;c=vec4(brume(vC.rgb*L*(.5+n),vP)*a,a);}
  else if(k==3){float g=exp(-pow((d-.82)*14.,2.))+.35*smoothstep(.0,.82,d)*smoothstep(.90,.80,d);float n=texture(uBruit,vU*.35+vK.y).r;c=vec4(vC.rgb*g*(.4+1.2*n),0.)*vC.a;c.a=vK.z*g*n*vC.a;c*=smoothstep(-.02,.16,s);}
  else{vec2 u=vU*.5+.5;if(vK.w>0.)u.x=1.-u.x;u.y=1.-u.y;bool fl=vK.y>5.5;float i=fl?vK.z*64.:clamp(vK.z*63.,0.,62.99),f=fract(i),fe=0.;/* D1725 : au départ, la boule de feu des planches est trop ronde : on la tord et on l'entame par un bruit, elle devient langues et volutes */if(vK.y==4.||vK.y==0.){fe=smoothstep(.62,.10,vK.z);vec2 q=vU*.21+vec2(vK.w*.37,vK.z*.22),z=texture(uBruit,q).rg-.5,z2=texture(uBruit,q*2.7+.31).rg-.5;u+=(z*.34+z2*.17)*fe*(.35+.65*smoothstep(.1,.7,d));fe*=smoothstep(.10,-.34,z2.x+z.y*.8-.55*smoothstep(.2,.95,d)+.18);}
    c=mix(pl(mod(floor(i),64.),u),pl(mod(floor(i)+1.,64.),u),f);c*=1.-.92*fe;
    float bord=smoothstep(1.,.86,abs(vU.x))*smoothstep(1.,vK.y>2.5&&vK.y<3.5?.72:.90,abs(vU.y)),pro=vC.a*smoothstep(0.,mix(.10,.9,clamp(vC.a,0.,1.)),s)*smoothstep(.35,2.4,vZ)*(1.-.86*smoothstep(.20,.60,vT*(vK.y>3.5||vK.y<.5?.62:1.)/vZ));if(vK.y>.5&&vK.y<2.5)pro*=mix(.16,1.,smoothstep(.25,.90,vZ/uSujet)); /* D1499 : une fumée passe devant le sujet sans le cacher */
    vec3 S=mix(uSolC,vec3(dot(uSolC,vec3(.33))),.30)*(.45+.55*nuages(vP)),A=mix(uCielB,uCielH,.5),Q=vec3(0.);for(int j=0;j<8;j++){vec4 q=uLum[j];if(q.w<=0.)continue;vec3 v=q.xyz-vP;Q+=uLumC[j]*exp(-dot(v,v)/(q.w*q.w)*7.);}Q/=1.+.30*max(Q.r,max(Q.g,Q.b));/* D1738 : une fumée n'a pas de contour rond : un bruit propre à chaque bouffée en déchire le bord, de plus en plus à mesure qu'elle se dissipe ; et la fumée d'un foyer s'effiloche en haut au lieu de s'y couper */if(vK.y>.5&&vK.y<2.5||vK.y>5.5){float se=abs(vK.w)-1.;vec2 q=vU*(.105+.05*se)+vec2(se*7.3,se*3.1-(fl?uTps*.05:vK.z*.07));float z1=smoothstep(.36,.64,texture(uBruit,q).r),z2=smoothstep(.30,.70,texture(uBruit,q*3.1+.2).g),z=z1*.64+z2*.36;if(fl)c*=smoothstep(1.02,.30,vU.y+(z-.40)*.75)*smoothstep(1.,.72,abs(vU.x)+(z-.40)*.4);else{c*=smoothstep(1.,.18,d+z*(.42+.75*vK.z)*smoothstep(.05,.70,d))*smoothstep(1.,.84,d);c*=1.-.75*smoothstep(.25,1.,vK.z)*smoothstep(.45,.85,z);}}
    if(vK.y>2.5&&vK.y<3.5){c.rgb=pow(max(c.rgb/max(c.a,.02),0.),vec3(2.2))*c.a;c.rgb*=(S*.27+A*.7+Q*.22)*.85+.10;}
    else{vec3 g=pow(clamp(c.rgb/max(c.a,.02),0.,1.),vec3(1.667));vec3 al=vC.rgb*(vK.y>.5&&vK.y<1.5||vK.y>4.5&&vK.y<5.5?.27:.095);float ch=g.b*(vK.y>1.5&&vK.y<2.5?.55:1.);c.rgb=(al*(S*g.r*.62+A*g.g*1.05+Q*(.15+.35*g.r))+braise(ch)*step(.5,abs(vK.y-1.))*(vK.y>4.5&&vK.y<5.5?0.:1.))*c.a;c*=1.-smoothstep(.78,1.,fl?0.:vK.z);}
    c*=bord*pro;c.rgb=mix(c.rgb,brume(c.rgb/max(c.a,.001),vP)*c.a,.8);}
  o=c;}`;

/* ------------------------------------------------------------------ après l'image */
/** D1489 : les grosses fumées, dessinées en demi-définition, recollées sur l'image : chaque point prend ses voisins de même profondeur. */
export const RECOLLE_F = F + `in vec2 vU;uniform sampler2D uC,uProf;out vec4 o;void main(){ivec2 t=textureSize(uC,0);vec2 p=vU*vec2(t)-.5,b=floor(p),f=p-b;float z=texture(uProf,vU).r,W=0.;vec4 s=vec4(0.);for(int i=0;i<4;i++){vec2 d=vec2(i&1,i>>1),q=b+d,m=mix(1.-f,f,d);float zi=texture(uProf,(q+.5)/vec2(t)).r,w=(m.x*m.y+.0005)/(.015+abs(zi-z)/max(z,.1));s+=texelFetch(uC,clamp(ivec2(q),ivec2(0),t-1),0)*w;W+=w;}o=s/W;}`;
/** D1499 : le décor déjà peint (terrain, base, rochers), reposé tel quel ; seules l'ombre des unités et la lueur des explosions s'y ajoutent. */
export const FOND_F = F + COMMUN + `uniform sampler2D uC,uZ;uniform mat4 uInv;in vec2 vU;out vec4 o;
vec3 pt(ivec2 p){vec4 q=uInv*vec4((vec2(p)+.5)/vec2(textureSize(uZ,0))*2.-1.,texelFetch(uZ,p,0).r*2.-1.,1.);return q.xyz/q.w;}
/* la pente se lit du côté du voisin le plus proche : au bord d'une crête, jamais avec le ciel */
void main(){ivec2 p=ivec2(gl_FragCoord.xy),T=textureSize(uZ,0)-1;float z=texelFetch(uZ,p,0).r;vec4 c=texelFetch(uC,p,0);c.rgb=ouvre(c.rgb);gl_FragDepth=z;o=vec4(c.rgb,1.);vec3 P=pt(p),dx=pt(min(p+ivec2(1,0),T))-P,gx=P-pt(max(p-ivec2(1,0),ivec2(0))),dy=pt(min(p+ivec2(0,1),T))-P,gy=P-pt(max(p-ivec2(0,1),ivec2(0)));if(p.x>=T.x||(p.x>0&&dot(gx,gx)<dot(dx,dx)))dx=gx;if(p.y>=T.y||(p.y>0&&dot(gy,gy)<dot(dy,dy)))dy=gy;
  vec3 N=normalize(cross(dx,dy)+vec3(0.,1e-9,0.));if(z<1.){vec3 Vv=uOeil-P;if(dot(N,Vv)<0.)N=-N;
  float om=ombre(P,N);o.rgb*=1.-c.a*(1.-om);float lu=max(dot(c.rgb,vec3(.2126,.7152,.0722)),.004);vec3 A=c.rgb/lu*clamp(lu*mix(1.6,.42,c.a),.03,.55);
  N=normalize(N+vec3(0.,1.7*smoothstep(.45,.85,N.y),0.)); /* D1711 : à plat, la lueur glisse sur le sol sans en montrer les facettes */
  for(int i=0;i<8;i++){vec4 L=uLum[i];if(L.w<=0.)continue;vec3 v=L.xyz-P;float d=dot(v,v);if(d>L.w*L.w)continue;float e=1.-d/(L.w*L.w);v/=sqrt(d+1e-5);o.rgb+=uLumC[i]*(e*e/(1.+d*3.))*A*max(dot(N,v)*.85+.15,0.);}}o.rgb=serre(o.rgb);}`;
export const PROF_F = F + `in vec2 vU;uniform sampler2D uZ;uniform vec2 uNF;out float o;void main(){float z=texture(uZ,vU).r;o=uNF.x*uNF.y/(uNF.y-z*(uNF.y-uNF.x));}`;
export const SSAO_F = F + `in vec2 vU;uniform sampler2D uProf;uniform vec4 uProj;uniform float uRayon;out vec4 o;
vec3 pt(vec2 u){ivec2 t=textureSize(uProf,0),i=clamp(ivec2(u*vec2(t)),ivec2(0),t-1);u=(vec2(i)+.5)/vec2(t);float z=texelFetch(uProf,i,0).r;return vec3((u*2.-1.)*uProj.xy*z,-z);}
void main(){vec2 e=1./vec2(textureSize(uProf,0)),vU=(floor(gl_FragCoord.xy)*2.+.5)*e; /* au centre d'un pixel, jamais entre deux : sinon le sol se couvre de bandes */ vec3 P=pt(vU);if(-P.z>70.){o=vec4(1.);return;}vec3 a=pt(vU+vec2(e.x,0.))-P,b=P-pt(vU-vec2(e.x,0.)),c=pt(vU+vec2(0.,e.y))-P,d=P-pt(vU-vec2(0.,e.y));bool ga=vU.x<e.x*1.5||(vU.x<1.-e.x*2.5&&abs(a.z)<abs(b.z)),ba=vU.y<e.y*1.5||(vU.y<1.-e.y*2.5&&abs(c.z)<abs(d.z));vec3 N=normalize(cross(ga?a:b,ba?c:d));
  ivec2 ij=ivec2(gl_FragCoord.xy)&3;float g=(float((ij.x*4+ij.y*7+(ij.x^ij.y)*3)&15)+.5)/16.*6.283,s=0.;float R=clamp(uRayon/(-P.z)/uProj.y*.5,.004,.10);for(int i=0;i<12;i++){float r=(float(i)+.5)/12.,t=g+float(i)*2.4;vec2 u=vU+vec2(cos(t)*uProj.y/uProj.x,sin(t))*r*R;if(any(lessThan(u,vec2(0.)))||any(greaterThan(u,vec2(1.))))continue;vec3 v=pt(u)-P;float l=dot(v,v);s+=max(dot(v,N)-.012*(-P.z)*.12,0.)/(l+.004)*smoothstep(uRayon*uRayon*2.2,0.,l);}
  o=vec4(clamp(1.-s*uRayon*.24,0.,1.));}`;
/** D1710 : une planche de feu : la lumière en haut de l'image, l'épaisseur en bas. */
export const FILM_F = F + `uniform sampler2D uC;out vec4 o;void main(){ivec2 p=ivec2(gl_FragCoord.xy);o=vec4(texelFetch(uC,p,0).rgb,texelFetch(uC,p+ivec2(0,textureSize(uC,0).x),0).r);}`;
export const COMPO_F = F + `in vec2 vU;uniform sampler2D uC,uAo,uProf;uniform float uOn;out vec4 o;void main(){vec3 c=ouvre(texture(uC,vU).rgb);if(uOn>0.){vec2 e=1./vec2(textureSize(uAo,0));float z=texture(uProf,vU).r,s=0.,w=0.;for(int y=-2;y<=1;y++)for(int x=-2;x<=1;x++){vec2 u=vU+(vec2(x,y)+.5)*e;float k=exp(-abs(texture(uProf,u).r-z)*6./(z*.08+.2));s+=texture(uAo,u).r*k;w+=k;}float a=w>0.?s/w:1.;a=.24+.76*a;c*=mix(vec3(1.),pow(vec3(a),vec3(1.12,1.18,1.24)),.90);}o=vec4(min(c,vec3(60.)),1.);}`;
export const BAS_F = F + `in vec2 vU;uniform sampler2D uC;uniform float uSeuil;out vec4 o;void main(){vec2 e=1./vec2(textureSize(uC,0));vec3 s=vec3(0.);float W=0.;for(int y=-1;y<=1;y++)for(int x=-1;x<=1;x++){vec3 c=min(texture(uC,vU+vec2(x,y)*e*1.5).rgb,vec3(40.));float w=(2.-abs(float(x)))*(2.-abs(float(y)));if(uSeuil>0.){float l=max(c.r,max(c.g,c.b));w/=1.+l*.25;c*=smoothstep(uSeuil*.5,uSeuil*2.2,l);}s+=c*w;W+=w;}o=vec4(s/W,1.);}`;
export const HAUT_F = F + `in vec2 vU;uniform sampler2D uC,uD;uniform float uK;out vec4 o;void main(){vec2 e=1./vec2(textureSize(uC,0));vec3 s=vec3(0.);for(int y=-1;y<=1;y++)for(int x=-1;x<=1;x++)s+=texture(uC,vU+vec2(x,y)*e).rgb*(2.-abs(float(x)))*(2.-abs(float(y)))/16.;o=vec4(s*uK+texture(uD,vU).rgb,1.);}`;
/** D1715 : en qualité basse, la poussière et les creux d'ombre passent après le lissage des bords et y remettent des marches. On les suit le long du bord, sur l'image finie (d'après FXAA, T. Lottes). */
export const LISSE_F = F + `in vec2 vU;uniform sampler2D uC;uniform vec2 uRes;out vec4 o;float lu(vec3 c){return dot(c,vec3(.35,.5,.15));}
void main(){vec2 e=1./uRes;vec3 M=serre(texture(uC,vU).rgb);float m=lu(M),a=lu(serre(texture(uC,vU+vec2(-.5,-.5)*e).rgb)),b=lu(serre(texture(uC,vU+vec2(.5,-.5)*e).rgb)),c=lu(serre(texture(uC,vU+vec2(-.5,.5)*e).rgb)),d=lu(serre(texture(uC,vU+vec2(.5,.5)*e).rgb)),lo=min(m,min(min(a,b),min(c,d))),hi=max(m,max(max(a,b),max(c,d)));
  if(hi-lo<max(.012,hi*.07)){o=vec4(ouvre(M),1.);return;}
  vec2 g=vec2(-((a+b)-(c+d)),(a+c)-(b+d));g=clamp(g/(min(abs(g.x),abs(g.y))+max((a+b+c+d)*.03,.004)),-8.,8.)*e;
  vec3 A=.5*(serre(texture(uC,vU-g/6.).rgb)+serre(texture(uC,vU+g/6.).rgb)),B=A*.5+.25*(serre(texture(uC,vU-g*.5).rgb)+serre(texture(uC,vU+g*.5).rgb));float l=lu(B);o=vec4(ouvre(l<lo||l>hi?A:B),1.);}`;
export const FIN_F = F + `in vec2 vU;uniform sampler2D uC,uBloom,uProf;uniform float uTps,uMap,uOuv,uFlash,uFondu,uExpo,uZoom;uniform vec2 uRes,uSolE,uImage;uniform vec3 uSolT;out vec4 o;
vec3 aces(vec3 x){x=mat3(.59719,.07600,.02840,.35458,.90834,.13383,.04823,.01566,.83777)*x;x=(x*(x+.0245786)-.000090537)/(x*(.983729*x+.4329510)+.238081);return clamp(mat3(1.60475,-.10208,-.00327,-.53108,1.10813,-.07276,-.07367,-.00605,1.07602)*x,0.,1.);}
float cf(float z){return clamp(abs(z-uMap)/max(z,.1)*uOuv,0.,1.);}
void main(){vec2 q=vU-.5,vU=clamp(1.-abs(1.-abs(q*uZoom+.5+floor(uImage*uRes+.5)/uRes)),.0005,.9995);float z=texture(uProf,vU).r,co=cf(z),net=1.;vec3 c=texture(uC,vU).rgb,c0=c;
  if(uOuv>0.){float w=1.;float g=fract(52.98*fract(dot(gl_FragCoord.xy,vec2(.0671,.00584))))*6.283;for(int i=0;i<18;i++){float r=sqrt((float(i)+.5)/18.),t=g+float(i)*2.39996;vec2 u=vU+vec2(cos(t)*uRes.y/uRes.x,sin(t))*r*.011;float zi=texture(uProf,u).r,ci=cf(zi);float k=clamp(((zi<z?ci:min(ci,co))-r)*9.,0.,1.);c+=min(texture(uC,u).rgb,vec3(12.))*k;w+=k;}c/=w;net=1./w;}net*=1.-co; // ce que le flou d'un voisin recouvre n'a plus ni piqué ni frange
  {vec2 e=1./uRes;vec3 v=(texture(uC,vU+vec2(e.x,0.)).rgb+texture(uC,vU-vec2(e.x,0.)).rgb+texture(uC,vU+vec2(0.,e.y)).rgb+texture(uC,vU-vec2(0.,e.y)).rgb)*.25;c+=clamp(c0-v,-.25*c0,.25*c0+.02)*.55*net;} // le piqué : ce qui est net l'est franchement
  float ab=dot(q,q)*.0016;c.r+=(min(texture(uC,vU+q*ab).r,12.)-min(c0.r,12.))*.6*net;c.b+=(min(texture(uC,vU-q*ab).b,12.)-min(c0.b,12.))*.6*net;c=max(c,0.);
  vec3 bl=texture(uBloom,vU).rgb;c+=bl*.085;
  // rayons du soleil voilé
  if(uSolE.x>-9.){vec2 d=(uSolE-vU)/22.,u=vU+d*fract(sin(dot(gl_FragCoord.xy,vec2(12.9,78.2)))*437.);float s=0.;for(int i=0;i<22;i++){vec2 b=smoothstep(.5,.36,abs(u-.5));s+=step(120.,texture(uProf,clamp(u,0.,1.)).r)*b.x*b.y;u+=d;}c+=uSolT*(s/22.)*exp(-length((uSolE-vU)*vec2(uRes.x/uRes.y,1.))*2.1)*.13;}
  c*=uExpo;c*=1.+uFlash*1.6;c+=vec3(1.,.86,.66)*uFlash*uFlash*.35;c=aces(c*1.35);float l=dot(c,vec3(.2126,.7152,.0722));{float ch=clamp((c.r-c.b)*2.4,0.,1.)*(1.-smoothstep(.45,.75,l));c=mix(vec3(l),c,mix(1.26,1.02,ch));}c=mix(c,c*vec3(.76,.99,1.26),(1.-smoothstep(0.,.40,l))*.75);c=mix(c,c*vec3(1.05,1.,.95),smoothstep(.4,1.,l)*.6);c=pow(max(c,0.),vec3(1./2.2));c=mix(c,c*c*(3.-2.*c),.46);
  c*=1.-smoothstep(.30,1.05,length(q*vec2(1.,.86))*1.25)*.27;c+=(fract(sin(dot(gl_FragCoord.xy+fract(uTps)*61.,vec2(12.9898,78.233)))*43758.5453)-.5)*.011;o=vec4(c*(1.-uFondu),1.);}`;
