// Les programmes d'image de la mine, écrits pour elle seule : la lumière vient d'une carte à plat (LUX) refaite à chaque image, une lampe de tournage porte les ombres.
// uQ : 0 basse, 1 moyenne, 2 haute ; une constante posée à la compilation, pour que la carte ne garde que ce qui sert.
export const NL = 40;
export const V = `#version 300 es
precision highp float;precision highp int;precision highp sampler2D;
invariant gl_Position;
`;
export const F = `#version 300 es
precision highp float;precision highp int;precision highp sampler2D;precision highp sampler2DShadow;
`;
export const COMMUN = `
uniform vec3 uOeil,uCle;uniform float uTps,uAmb;uniform int uNP;uniform sampler2D uBruit,uLux,uLuxD;uniform vec4 uLuxR;uniform sampler2DShadow uOmbre;uniform mat4 uOmbreM;uniform vec4 uLum[8];uniform vec3 uLumC[8];uniform vec4 uPh,uPhD;uniform vec3 uPhC;uniform sampler2DShadow uOmbre2;uniform mat4 uOmbre2M;
vec3 Ng=vec3(0.);const vec3 JOUR=vec3(1.35,1.02,.80);
const vec2 DK[8]=vec2[8](vec2(-.33,-.29),vec2(.35,-.52),vec2(.62,.15),vec2(-.12,.41),vec2(-.71,.24),vec2(.28,.83),vec2(-.55,-.75),vec2(.93,-.28));
/* L'ombre portée. Basse : une lecture adoucie par la carte ; moyenne quatre ; haute huit. */
float ombre(vec3 P,vec3 N){vec3 u=(uOmbreM*vec4(P+N*.03*(1.+2.*(1.-clamp(dot(N,uCle),0.,1.))),1.)).xyz;if(max(abs(u.x),abs(u.y))>=.985||u.z>=1.)return 1.;u=u*.5+.5;if(uQ==0)return texture(uOmbre,vec3(u.xy,u.z-.0014));
  float g=fract(52.98*fract(dot(gl_FragCoord.xy,vec2(.0671,.00584))))*6.283,c=cos(g),z=sin(g),a=0.;mat2 m=mat2(c,z,-z,c);int n=uQ*4;for(int i=0;i<n;i++)a+=texture(uOmbre,vec3(u.xy+m*DK[i]*.0009,u.z-.0008));return a/float(n);}
float ggx(vec3 N,vec3 V,vec3 L,float a){vec3 H=normalize(L+V);float nh=max(dot(N,H),0.),d=nh*nh*(a*a-1.)+1.,k=a*.5+.03,nl=max(dot(N,L),0.),nv=max(dot(N,V),.02);return a*a/(3.1416*d*d+1e-6)*.25/((nl*(1.-k)+k)*(nv*(1.-k)+k));}
/* Le projecteur du mécha, et ce qu'il laisse dans l'ombre. uPh : place, portée ; uPhD : sens, bord du faisceau ; uPhC : couleur, nulle quand il est éteint. */
float cache2(vec3 P){vec4 q=uOmbre2M*vec4(P,1.);if(q.w<=.05)return 1.;vec3 u=q.xyz/q.w;if(max(abs(u.x),abs(u.y))>=.98||u.z>=1.)return 1.;u=u*.5+.5;u.z-=.0012;if(uQ<2)return texture(uOmbre2,u);vec2 e=vec2(.0016,.0009);return(texture(uOmbre2,u)*2.+texture(uOmbre2,vec3(u.xy+e.xy,u.z))+texture(uOmbre2,vec3(u.xy-e.xy,u.z))+texture(uOmbre2,vec3(u.xy+vec2(-e.y,e.x),u.z))+texture(uOmbre2,vec3(u.xy+vec2(e.y,-e.x),u.z)))/6.;}
vec3 projecteur(vec3 P,vec3 N,vec3 Gn,vec3 Vv,vec3 df,vec3 F0,float R){if(uPhC.r<=0.)return vec3(0.);vec3 v=uPh.xyz-P;float r=dot(v,v),e=1.-r/(uPh.w*uPh.w);if(e<=0.)return vec3(0.);float l=sqrt(r);v/=l;float k=dot(-v,uPhD.xyz),f=smoothstep(uPhD.w,mix(uPhD.w,1.,.42),k),n=max(dot(N,v),0.)*.86+.14*max(dot(Gn,v),0.);if(f*n<=0.)return vec3(0.);f*=.62+.38*smoothstep(mix(uPhD.w,1.,.55),1.,k);f*=e*e/(1.+r*.045);
  if(uQ>0)f*=cache2(P+Gn*.05);vec3 c=df;if(uQ>0)c+=F0*min(ggx(N,Vv,v,max(R*R,.03)),12.);return uPhC*c*n*f;}
vec3 lux(vec2 q){return texture(uLux,(q-uLuxR.xy)*uLuxR.zw).rgb*uAmb;}
/* La carte donne la couleur et le sens de la lumière ; une ombre portée donne le relief. */
vec3 eclaire(vec3 P,vec3 N,vec3 Vv,vec3 A,float R,float M,float O,vec3 S){
  if(uQ==0){ /* la même lumière en trois lectures : la carte, son sens, l'ombre */
    vec2 u=(P.xy+N.xy*.3-uLuxR.xy)*uLuxR.zw;vec3 L=texture(uLux,u).rgb*uAmb*(1.-clamp(-P.z*.075-.06,0.,.52));vec4 D=texture(uLuxD,u);vec3 l=normalize(vec3(D.xy/max(D.w,1e-4)*1.25,.62)),F0=mix(vec3(.04),A,M),df=A*(1.-M);
    float s=mix(.30,1.,ombre(P,N)),d1=max(dot(N,l),0.),d2=max(dot(N,uCle),0.),q=max(dot(reflect(-Vv,N),uCle),0.),k=1.-R,f=1.-max(dot(N,Vv),0.);q*=q;q*=q;f*=f;
    vec3 c=L*O*(df*((.30+.16*N.y+.14*N.z)*.95+1.15*mix(d2,d1,.6)*s)+(F0+k*.10*f)*(.26+(1.6+5.*k)*q*q*s*k+.45*d1*k));
    for(int i=0;i<uNP;i++){vec4 B=uLum[i];vec3 v=B.xyz-P;float r=dot(v,v),e=max(1.-r/(B.w*B.w),0.);c+=uLumC[i]*df*(O*e*e/(1.+r*2.2)*max(dot(N,v),0.)/sqrt(r+1e-4));}
    c+=projecteur(P,N,N,Vv,df,F0,R)*O;c+=S*L*.5+df*O*vec3(.0045,.0062,.0095);if(P.y>-3.)c+=df*O*JOUR*smoothstep(-3.,.2,P.y)*(.35+.65*max(N.y,0.)+.5*d2);return c;}
  vec2 u=(P.xy+N.xy*.42*smoothstep(-4.6,-2.2,P.z)-uLuxR.xy)*uLuxR.zw;vec3 L=texture(uLux,u).rgb;float vis=smoothstep(.0,.10,dot(L,vec3(.3,.5,.2)));L*=uAmb;vec4 D=texture(uLuxD,u);vec2 dd=D.xy/max(D.w,1e-4);float dir=length(dd);
  L*=mix(1.,.84,smoothstep(-.4,-3.2,P.z))*mix(1.,.56,smoothstep(-5.2,-6.7,P.z));vec3 l=normalize(vec3(dd*1.25,.62)),F0=mix(vec3(.04),A,M),df=A*(1.-M),Gn=dot(Ng,Ng)>.5?Ng:N;
  float sh=mix(.30,1.,ombre(P,Gn)),nv=max(dot(N,Vv),.02),d1=max(dot(N,l),0.),d2=max(dot(N,uCle),0.),am=.30+.16*N.y+.14*N.z,a=max(R*R,.02);
  vec3 c=L*df*O*(am*.95+1.15*mix(d2,d1,.35+.5*min(dir,1.))*sh),Fr=F0+(max(vec3(1.-R),F0)-F0)*pow(1.-nv,5.),Q=reflect(-Vv,N);
  c+=L*Fr*((uQ>0?min(ggx(N,Vv,l,a),16.)*d1:0.)+min(ggx(N,Vv,uCle,a),16.)*d2*.8)*sh*1.3*O;
  c+=(L*(.20+1.5*smoothstep(.1,.95,dot(Q,l))+.55*smoothstep(.55,.95,Q.y))+vec3(.010,.014,.022))*Fr*O*(1.-R*.5)+S*L*.5;
  for(int i=0;i<uNP;i++){vec4 B=uLum[i];vec3 v=B.xyz-P;float r=dot(v,v);if(r>B.w*B.w)continue;float e=1.-r/(B.w*B.w);v/=sqrt(r+1e-5);float n=max(dot(N,v),0.);c+=uLumC[i]*vis*(e*e/(1.+r*2.2))*O*n*(uQ>0?df+Fr*min(ggx(N,Vv,v,a),20.):df);}
  c+=projecteur(P,N,Gn,Vv,df,Fr,R)*O;
  if(uQ>0)c+=(vec3(.030,.046,.066)+L*.35)*pow(1.-max(dot(Gn,Vv),0.),3.)*(.2+.8*max(Gn.y,0.))*O*(.4+A*3.);
  c+=df*vec3(.0045,.0062,.0095)*(.6+.4*N.y)*O;if(P.y>-3.)c+=df*O*JOUR*smoothstep(-3.,.2,P.y)*(.35+.65*max(N.y,0.)+.5*d2);return c;}
`;
/** Le cercle de lumière : hors de lui, la roche est noire. uPhare : le mécha, son rayon, la nuit (0 ou 1) ; uLumi : ce que les lampes posées, les étages et la lave éclairent. */
export const CERCLE = `uniform vec4 uPhare;uniform sampler2D uLumi;float visi(vec2 c){if(uPhare.w<=0.)return 1.;vec2 q=c-.5,i=floor(q),f=smoothstep(0.,1.,q-i);float l=texture(uLumi,(i+f+.5)/vec2(textureSize(uLumi,0))).r,d=length(c-uPhare.xy),n=texture(uBruit,c*.07+uTps*.004).r-.5,m=smoothstep(uPhare.z+1.0+n*1.2,uPhare.z-1.1,d);return mix(1.,max(l,m),uPhare.w);}
`;
/* ——— Une image entière d'un coup. ——— */
export const PLEIN = `#version 300 es
precision highp float;precision highp int;precision highp sampler2D;
out vec2 vU;void main(){vec2 p=vec2(float((gl_VertexID<<1)&2),float(gl_VertexID&2));vU=p;gl_Position=vec4(p*2.-1.,1.,1.);}`;
export const BRUIT = F + `out vec4 o;
float h(vec2 p,float n){p=mod(p,n);return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453);}
float v(vec2 p,float n){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h(i,n),h(i+vec2(1,0),n),f.x),mix(h(i+vec2(0,1),n),h(i+vec2(1,1),n),f.x),f.y);}
float f(vec2 u,float n){float s=0.,a=.5;for(int i=0;i<6;i++){s+=a*v(u*n,n);n*=2.;a*=.5;}return s;}
float w(vec2 p,float n){vec2 i=floor(p),q=fract(p);float d=9.,e=9.;for(int y=-1;y<2;y++)for(int x=-1;x<2;x++){vec2 g=vec2(x,y),k=g+vec2(h(i+g,n),h(i+g+41.,n))-q;float l=dot(k,k);if(l<d){e=d;d=l;}else if(l<e)e=l;}return sqrt(e)-sqrt(d);}
void main(){vec2 u=gl_FragCoord.xy/512.;float r=f(u,4.),g=f(u+.37,32.);o=vec4(r,g,clamp(w(u*24.+(f(u,12.)-.5)*1.2,24.),0.,1.),v(vec2(u.x*256.,u.y*8.),256.)*.6+.4*v(u*vec2(16.,200.),400.));}`;
/** L'ombre portée : la place seule. */
export const OMB_F = F + 'void main(){}';
/** La lumière à plat : chaque lampe porte son ombre dans la mine. */
export const LUX_F = F + `in vec2 vU;uniform sampler2D uPleinT,uBruit;uniform vec4 uLuxR;uniform vec2 uGrille;uniform float uSolY;uniform int uNL;uniform vec4 uLp[${NL}],uLc[${NL}];uniform vec2 uLd[${NL}];layout(location=0)out vec4 o;layout(location=1)out vec4 d;
uniform int uPas;float pl(vec2 w){if(w.y>0.)return 0.;vec2 c=vec2(w.x+23.,uSolY-w.y),i=floor(c-.5),f=smoothstep(.22,.78,c-.5-i);return texture(uPleinT,(i+f+.5)/uGrille).r;}
void main(){vec2 p=uLuxR.xy+vU/uLuxR.zw;vec3 C=vec3(0.),D=vec3(0.);float g=fract(52.98*fract(dot(gl_FragCoord.xy,vec2(.0671,.00584))));
  for(int i=0;i<uNL;i++){vec2 v=uLp[i].xy-p;float q=length(v),r=uLp[i].z;if(q>r)continue;vec2 u=v/max(q,1e-3);float a=1.-q*q/(r*r);a=a*a/(1.+q*q*.20)*uLp[i].w;if(uLc[i].w>-1.){float k=dot(-u,uLd[i]);a*=smoothstep(uLc[i].w,mix(uLc[i].w,1.,.55),k)+.03;}if(a<.0015)continue;
    float s=0.,pas=min(q,16.)/float(uPas);for(int k=0;k<uPas;k++)s+=pl(p+u*pas*(float(k)+.15+.7*g));s=exp(-max(s*pas-.10,0.)*2.1);vec3 f=uLc[i].rgb*a*s;float y=dot(f,vec3(.3,.5,.2));C+=f;D+=vec3(u*min(q*1.6,1.)*y,y);}
  C/=1.+.42*max(C.r,max(C.g,C.b));o=vec4(C,1.);d=vec4(D.xy,0.,D.z);}`;
export const LUXB_F = F + `in vec2 vU;uniform sampler2D uC;uniform vec2 uS;out vec4 o;void main(){vec2 e=uS/vec2(textureSize(uC,0));vec4 s=texture(uC,vU)*.30;s+=(texture(uC,vU+e*1.3)+texture(uC,vU-e*1.3))*.23;s+=(texture(uC,vU+e*3.1)+texture(uC,vU-e*3.1))*.12;o=s;}`;
export const SSAO_F = F + `in vec2 vU;uniform sampler2D uZ;uniform vec2 uNF;float prof(vec2 u){float z=texture(uZ,u).r;return uNF.x*uNF.y/(uNF.y-z*(uNF.y-uNF.x));}
uniform vec4 uProj;uniform float uRayon;out vec4 o;
uniform vec4 uPh,uPhD;uniform highp sampler2DShadow uOmbre2;uniform mat4 uOmbre2M,uInv;uniform vec3 uOeil;uniform float uVol,uTps;uniform sampler2D uBruit;
/* Les rayons du projecteur dans l'air, coupés par ce qui les arrête. */
float rais(vec2 v,float g){if(uVol<=0.)return 0.;vec4 q=uInv*vec4(v*2.-1.,.5,1.),b=uInv*vec4(0.,0.,.5,1.);vec3 r=normalize(q.xyz/q.w-uOeil);float t=min(prof(v)/max(dot(r,normalize(b.xyz/b.w-uOeil)),.1),15.),s=0.;for(int i=0;i<26;i++){vec3 p=uOeil+r*t*(float(i)+g)/26.,d=p-uPh.xyz;float l=length(d),k=smoothstep(uPhD.w,mix(uPhD.w,1.,.55),dot(d,uPhD.xyz)/l)*max(0.,1.-l/uPh.w)*smoothstep(.2,3.4,l);if(k<=0.)continue;vec4 a=uOmbre2M*vec4(p,1.);if(a.w<=.05)continue;vec3 u=a.xyz/a.w*.5+.5;u.z-=.001;float n=texture(uBruit,p.xy*.11+vec2(uTps*.010,uTps*.016)+p.z*.07).r;s+=k*texture(uOmbre2,u)*(.30+2.8*n*n);}return sqrt(min(s/26.*t*uVol*4.,1.));}
vec3 pt(vec2 u){ivec2 t=textureSize(uZ,0),i=clamp(ivec2(u*vec2(t)),ivec2(0),t-1);u=(vec2(i)+.5)/vec2(t);float z=prof(u);return vec3((u*2.-1.)*uProj.xy*z,-z);}
void main(){vec2 e=1./vec2(textureSize(uZ,0)),vU=(floor(gl_FragCoord.xy)*2.+.5)*e; /* au centre d'un pixel, jamais entre deux : sinon le sol se couvre de bandes */ ivec2 ij=ivec2(gl_FragCoord.xy)&3;float g=(float((ij.x*4+ij.y*7+(ij.x^ij.y)*3)&15)+.5)/16.;vec3 P=pt(vU);o=vec4(1.,rais(vU,g),0.,1.);if(-P.z>uRayon*170.)return;vec3 a=pt(vU+vec2(e.x,0.))-P,b=P-pt(vU-vec2(e.x,0.)),c=pt(vU+vec2(0.,e.y))-P,d=P-pt(vU-vec2(0.,e.y));bool ga=vU.x<e.x*1.5||(vU.x<1.-e.x*2.5&&abs(a.z)<abs(b.z)),ba=vU.y<e.y*1.5||(vU.y<1.-e.y*2.5&&abs(c.z)<abs(d.z));vec3 N=normalize(cross(ga?a:b,ba?c:d));
  g*=6.283;float s=0.;float R=clamp(uRayon/(-P.z)/uProj.y*.5,.004,.10);for(int i=0;i<12;i++){float r=(float(i)+.5)/12.,t=g+float(i)*2.4;vec2 u=vU+vec2(cos(t)*uProj.y/uProj.x,sin(t))*r*R;if(any(lessThan(u,vec2(0.)))||any(greaterThan(u,vec2(1.))))continue;vec3 v=pt(u)-P;float l=dot(v,v);s+=max(dot(v,N)-.012*(-P.z)*.12,0.)/(l+.004)*smoothstep(uRayon*uRayon*2.2,0.,l);}
  o.r=clamp(1.-s*uRayon*.24,0.,1.);}`;
const OEIL = `vec3 axe(){vec4 q=uInv*vec4(0.,0.,.5,1.);return normalize(q.xyz/q.w-uOeil);}
vec3 lieu(vec2 u,vec3 ax){vec4 q=uInv*vec4(u*2.-1.,.5,1.);vec3 r=normalize(q.xyz/q.w-uOeil);return uOeil+r*(prof(u)/max(dot(r,ax),.1));}
/* Un sol lisse : à plat, sous terre, dans la profondeur d'une salle. */
bool sol(vec2 u,vec3 ax,float seuil,out vec3 p){p=lieu(u,ax);if(p.y>-2.||p.z>-.05||p.z<-7.)return false;vec2 e=1./vec2(textureSize(uZ,0));vec3 a=lieu(u+vec2(e.x,0.),ax)-p,a2=p-lieu(u-vec2(e.x,0.),ax),b=lieu(u+vec2(0.,e.y),ax)-p,b2=p-lieu(u-vec2(0.,e.y),ax);a=dot(a,a)<dot(a2,a2)?a:a2;b=dot(b,b)<dot(b2,b2)?b:b2;return normalize(cross(a,b)).y>seuil;}
`;
/** Le reflet des sols : on suit le rayon renvoyé dans l’image déjà peinte. À demi-définition, puis adouci : un métal brossé, pas un miroir. */
export const MIROIR_F = F + `in vec2 vU;uniform sampler2D uC,uBruit;uniform sampler2D uZ;uniform vec2 uNF;float prof(vec2 u){float z=texture(uZ,u).r;return uNF.x*uNF.y/(uNF.y-z*(uNF.y-uNF.x));}
uniform mat4 uInv,uVPc;uniform vec3 uOeil;uniform vec4 uEtages;out vec4 o;
` + OEIL + `
void main(){o=vec4(0.);vec3 ax=axe(),p;if(!sol(vU,ax,.90,p))return;vec4 he=abs(uEtages-p.y);if(min(min(he.x,he.y),min(he.z,he.w))>.3)return;vec2 e=1./vec2(textureSize(uZ,0));vec4 t2=textureLod(uBruit,p.xz*.22,2.);float mo=smoothstep(.30,.56,texture(uBruit,p.xz*.11).r);vec3 n=normalize(vec3((t2.r-.5)*.03,1.,(t2.b-.5)*.05)),v=normalize(p-uOeil),r=reflect(v,n),s=vec3(0.);float l=.05,av=0.;
  for(int i=0;i<44;i++){vec3 q=p+r*l;vec4 h=uVPc*vec4(q,1.);vec2 u=h.xy/h.w*.5+.5;if(abs(u.x-.5)>.5||abs(u.y-.5)>.5)break;float k=dot(q-uOeil,ax)-prof(u);if(k>.01&&k<.45+l*.25){float a=av,b=l;for(int j=0;j<4;j++){float m=(a+b)*.5;vec3 w=p+r*m;h=uVPc*vec4(w,1.);u=h.xy/h.w*.5+.5;if(dot(w-uOeil,ax)>prof(u))b=m;else a=m;}for(int j=0;j<9;j++)s+=min(texture(uC,u+e*2.*vec2(float(j%3)-1.,float(j/3)-1.)).rgb,vec3(2.4));s*=smoothstep(7.,2.,b)*smoothstep(.5,.42,abs(u.x-.5))/9.;break;}av=l;l=l*1.115+.012;}
  float F=.05+.75*pow(1.-max(dot(-v,n),0.),3.);o=vec4(s*F*mix(.45,1.7,mo),mo*F);}`;

/** L’air prend la lumière des lampes, sans jamais blanchir ; l’ombre des creux ; le reflet des sols. */
export const COMPO_F = F + `uniform vec3 uPhC;uniform float uVol;in vec2 vU;uniform sampler2D uC,uAo;uniform sampler2D uZ;uniform vec2 uNF;float prof(vec2 u){float z=texture(uZ,u).r;return uNF.x*uNF.y/(uNF.y-z*(uNF.y-uNF.x));}
uniform float uOn,uAir,uMir;uniform sampler2D uLux,uBruit,uRef;uniform vec4 uLuxR;uniform mat4 uInv;uniform vec3 uOeil;uniform float uTps;

out vec4 o;` + CERCLE + OEIL + `
void main(){vec3 c=texture(uC,vU).rgb;if(uOn>0.){vec2 e=1./vec2(textureSize(uAo,0));float z=prof(vU),w=0.;vec2 s=vec2(0.);for(int y=-2;y<=1;y++)for(int x=-2;x<=1;x++){vec2 u=vU+(vec2(x,y)+.5)*e;float k=exp(-abs(prof(u)-z)*6./(z*.08+.2))+1e-5;s+=texture(uAo,u).rg*k;w+=k;}s/=w;float a=s.r;a=.24+.76*a;c*=mix(vec3(1.),pow(vec3(a),vec3(1.12,1.18,1.24)),.90);if(uVol>0.)c+=uPhC*s.g*s.g*.25;}if(uMir>0.){vec4 m=texture(uRef,vU);vec3 p;if(m.a+m.r+m.g>.003&&sol(vU,axe(),.45,p))c=c*(1.-.65*m.a)+m.rgb*uMir;}if(uAir>0.){vec4 q=uInv*vec4(vU*2.-1.,.5,1.);vec3 r=normalize(q.xyz/q.w-uOeil);float zz=prof(vU),t1=zz/max(dot(r,axe()),.1),rz=abs(r.z)<1e-4?1e-4:r.z,za=(.9-uOeil.z)/rz,zb=(-6.6-uOeil.z)/rz,ta=max(0.,min(za,zb)),tb=min(t1,max(za,zb));if(tb>ta){vec3 s=vec3(0.);float g=fract(52.98*fract(dot(gl_FragCoord.xy,vec2(.0671,.00584))));for(int i=0;i<6;i++){vec3 p=uOeil+r*mix(ta,tb,(float(i)+g)/6.);if(p.y>0.)continue;float n=texture(uBruit,p.xy*.045+vec2(uTps*.006,uTps*.003)+p.z*.03).r;vec3 L=texture(uLux,(p.xy-uLuxR.xy)*uLuxR.zw).rgb;s+=L/(1.+.9*max(L.r,max(L.g,L.b)))*(.20+1.6*n*n*2.)*visi(vec2(p.x+23.,3.-p.y));}c+=s/6.*(tb-ta)*uAir;}}
  o=vec4(min(c,vec3(60.)),1.);}`;

/** Le halo : on réduit quatre points à la fois, puis on remonte. */
export const BAS_F = F + `in vec2 vU;uniform sampler2D uC;uniform float uSeuil;out vec4 o;void main(){vec2 e=1./vec2(textureSize(uC,0));vec3 s=vec3(0.);float W=0.;for(int i=0;i<4;i++){vec3 c=min(texture(uC,vU+vec2(i&1,i>>1)*e*2.-e).rgb,vec3(40.));float w=1.;if(uSeuil>0.){float l=max(c.r,max(c.g,c.b));w=1./(1.+l*.25);c*=smoothstep(uSeuil*.5,uSeuil*2.2,l);}s+=c*w;W+=w;}o=vec4(s/W,1.);}`;
export const HAUT_F = F + `in vec2 vU;uniform sampler2D uC,uD;uniform float uK;out vec4 o;void main(){vec2 e=.75/vec2(textureSize(uC,0));vec3 s=vec3(0.);for(int i=0;i<4;i++)s+=texture(uC,vU+vec2(i&1,i>>1)*e*2.-e).rgb;o=vec4(s*.25*uK+texture(uD,vU).rgb,1.);}`;
export const FIN_F = F + `in vec2 vU;uniform sampler2D uC,uBloom;uniform sampler2D uZ;uniform vec2 uNF;float prof(vec2 u){float z=texture(uZ,u).r;return uNF.x*uNF.y/(uNF.y-z*(uNF.y-uNF.x));}
uniform float uTps,uMap,uOuv,uFondu,uExpo,uLisse,uChaud,uBande;uniform vec4 uFile;uniform sampler2D uBruit;uniform vec2 uRes;out vec4 o;
vec3 aces(vec3 x){x=mat3(.59719,.07600,.02840,.35458,.90834,.13383,.04823,.01566,.83777)*x;x=(x*(x+.0245786)-.000090537)/(x*(.983729*x+.4329510)+.238081);return clamp(mat3(1.60475,-.10208,-.00327,-.53108,1.10813,-.07276,-.07367,-.00605,1.07602)*x,0.,1.);}
float cf(float z){return clamp(abs(z-uMap)/max(z,.1)*uOuv,0.,1.);}
vec3 ton(vec3 x){return x/(1.+max(x.r,max(x.g,x.b)));}
void main(){vec2 q=vU-.5,vU=clamp(vU,.0005,.9995);if(uChaud>0.){vec3 h=texture(uBloom,vU-vec2(0.,.035)).rgb;float k=clamp((h.r-h.b*3.-.25)*.9,0.,1.);if(k>0.)vU+=(vec2(texture(uBruit,vU*vec2(5.,3.)-vec2(0.,uTps*.16)).r,texture(uBruit,vU*vec2(6.,3.5)+vec2(.4,-uTps*.19)).r)-.5)*vec2(.0062,.0045)*k*uChaud;vU=clamp(vU,.0005,.9995);}float z=0.,co=0.,net=1.;vec3 c=texture(uC,vU).rgb,c0=c;
  if(uOuv>0.){vec2 p1=1./uRes;z=min(prof(vU),min(min(prof(vU+vec2(p1.x,0.)),prof(vU-vec2(p1.x,0.))),min(prof(vU+vec2(0.,p1.y)),prof(vU-vec2(0.,p1.y)))));co=cf(z);float R=co;for(int i=0;i<8;i++){float t=float(i)*.785;R=max(R,cf(prof(vU+vec2(cos(t)*uRes.y/uRes.x,sin(t))*(i%2==0?.0085:.0042))));}if(R>.07){R=min(R*1.08,1.);float w=1./(1.+.5*max(c.r,max(c.g,c.b)));c*=w;float g=fract(52.98*fract(dot(gl_FragCoord.xy,vec2(.0671,.00584))))*6.283;for(int i=0;i<18;i++){float r=sqrt((float(i)+.5)/18.)*R,t=g+float(i)*2.39996;vec2 u=vU+vec2(cos(t)*uRes.y/uRes.x,sin(t))*r*.011;float zi=prof(u),ci=cf(zi);float k=clamp(((zi<z?ci:co)-r)*9.+.5,0.,1.);vec3 a=texture(uC,u).rgb;k/=1.+.5*max(a.r,max(a.g,a.b));c+=min(a,vec3(12.))*k;w+=k;}c/=w;}net=1.;}net*=1.-co; // ce que le flou d'un voisin recouvre n'a plus ni piqué ni frange
vec2 f=(uFile.xy+q*uFile.z)*(uFile.w>0.?clamp(abs(prof(vU)-uMap)*.6-.45,0.,1.):1.);if(dot(f*uRes,f*uRes)>2.){vec3 s=ton(c);float g=fract(52.98*fract(dot(gl_FragCoord.xy,vec2(.0671,.00584))));for(int i=0;i<13;i++)s+=ton(min(texture(uC,vU+f*((float(i)+g)/13.-.5)).rgb,vec3(20.)));s/=14.;c=s/max(1.-max(s.r,max(s.g,s.b)),.03);net=0.;} // l'obturateur : ce que l'œil suit reste net
else if(uLisse>0.){vec2 e=.5/uRes;vec3 B=(ton(texture(uC,vU+e).rgb)+ton(texture(uC,vU-e).rgb)+ton(texture(uC,vU+vec2(e.x,-e.y)).rgb)+ton(texture(uC,vU+vec2(-e.x,e.y)).rgb))*.25;c=B/max(1.-max(B.r,max(B.g,B.b)),.02);c0=c;net=0.;}
  if(uLisse<=0.){vec2 e=1./uRes;vec3 v=(texture(uC,vU+vec2(e.x,0.)).rgb+texture(uC,vU-vec2(e.x,0.)).rgb+texture(uC,vU+vec2(0.,e.y)).rgb+texture(uC,vU-vec2(0.,e.y)).rgb)*.25;c+=clamp(c0-v,-.25*c0,.25*c0+.02)*.55*net;} // le piqué : ce qui est net l'est franchement
  if(uOuv>0.){float ab=dot(q,q)*.0003;c.r+=(min(texture(uC,vU+q*ab).r,12.)-min(c0.r,12.))*.6*net;c.b+=(min(texture(uC,vU-q*ab).b,12.)-min(c0.b,12.))*.6*net;}c=max(c,0.);
  vec3 bl=texture(uBloom,vU).rgb;c+=bl*.085;
  c*=uExpo;c=aces(c*1.35);float l=dot(c,vec3(.2126,.7152,.0722));{float ch=clamp((c.r-c.b)*2.4,0.,1.)*(1.-smoothstep(.45,.75,l));c=mix(vec3(l),c,mix(1.26,1.02,ch));}c=mix(c,c*vec3(.76,.99,1.26),(1.-smoothstep(0.,.40,l))*.75);c=mix(c,c*vec3(1.05,1.,.95),smoothstep(.4,1.,l)*.6);c=pow(max(c,0.),vec3(1./2.2));c=mix(c,c*c*(3.-2.*c),.24);
  c*=1.-smoothstep(.30,1.05,length(q*vec2(1.,.86))*1.25)*.27;c+=(fract(sin(dot(gl_FragCoord.xy+fract(uTps)*61.,vec2(12.9898,78.233)))*43758.5453)-.5)*.003;if(abs(q.y)>.5-uBande)c=vec3(0.);o=vec4(c*(1.-uFondu),1.);}`;
/* ——— Les machines : une matière par face, des tôles jointes, la crasse et l'usure ; rien de plus. ——— */
export const MOD_V = V + `layout(location=0)in vec3 aP;layout(location=1)in float aE;layout(location=2)in vec4 aN;layout(location=3)in vec3 aC;layout(location=4)in uvec4 aM;layout(location=5)in vec4 iA;layout(location=6)in vec4 iB;layout(location=7)in vec4 iC;layout(location=8)in vec4 iD;
uniform vec3 uMil;uniform float uDem;uniform mat4 uVP;out vec3 vP,vN,vL;out vec3 vA;out vec2 vG;flat out vec3 vLN;flat out int vM;flat out vec4 vD;
void main(){vG=vec2(aM.yz)/255.;vec3 p=aP*uDem+uMil,n=aN.xyz;vec4 h=vec4(p,1.);vP=vec3(dot(iA,h),dot(iB,h),dot(iC,h));vN=vec3(dot(iA.xyz,n),dot(iB.xyz,n),dot(iC.xyz,n));vL=p;vLN=normalize(n);vA=vec3(clamp(aN.w,0.,1.),aE,aC.y*aC.y);vM=int(aM.x);vD=iD;gl_Position=uVP*vec4(vP,1.);}`;
export const MODO_V = V + `layout(location=0)in vec3 aP;layout(location=5)in vec4 iA;layout(location=6)in vec4 iB;layout(location=7)in vec4 iC;uniform vec3 uMil;uniform float uDem;uniform mat4 uVP;void main(){vec4 h=vec4(aP*uDem+uMil,1.);gl_Position=uVP*vec4(dot(iA,h),dot(iB,h),dot(iC,h),1.);}`;
/** 5 peinture, 6 métal sombre, 7 lumière, 8 verre, 9 accent, 10 chenille, 11 sol, 13 coque claire, 14 lueur orange, 15 bronze, 16 roche, 22 bande de danger, 30 bulle. */
export const MACHINE_F = F + COMMUN + CERCLE + `in vec3 vP,vN,vL,vA;flat in vec3 vLN;flat in int vM;flat in vec4 vD;uniform float uEch,uSale,uLis,uNet;uniform vec3 uPeint,uCamp,uLueur,uTerre,uEmis;out vec4 o;
float hh(vec2 p){return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453);}
void main(){vec3 N=normalize(vN),Vv=normalize(uOeil-vP);if(!gl_FrontFacing)N=-N;Ng=N;
  if(vM==7){o=vec4(uLueur*2.35*(.62+.38*max(dot(N,Vv),0.))+uEmis,1.);return;}if(vM==14){o=vec4(vec3(3.2,.75,.12)+uEmis,1.);return;}
  if(vM==30){float q=1.-max(dot(N,Vv),0.);o=vec4(eclaire(vP,N,Vv,vec3(.008,.030,.040),.08,0.,1.,vec3(0.))+uLueur*vec3(.30,.62,.80)*(.16+.55*smoothstep(-.25,.85,vLN.y)+1.1*q*q*q)+uEmis,1.);return;}
  vec3 n=abs(vLN);bool mur=n.y<.6;vec2 u=n.y>n.x&&n.y>n.z?vL.xz:n.x>n.z?vL.zy:vL.xy;vec4 b=texture(uBruit,u*.34+vLN.xy*.37);float O=vA.x,use=vA.y,id=.5,p=1.,R=.62,M=0.,haut=max(vLN.y,0.);vec3 a=vec3(.1);
  // les tôles : des rangs décalés, un joint sombre
  if(vM==5||vM==13||vM==9||vM==11){vec2 q=u/uEch*(vM==11?6.:3.1)+1.3;float r=floor(q.y);q.x+=hh(vec2(r,3.))*3.;float L=1.7+2.6*hh(vec2(r,7.)),k=floor(q.x/L),w=max(fwidth(q.y),fwidth(q.x));id=hh(vec2(k,r)+.5);vec2 f=vec2(fract(q.x/L)*L,fract(q.y)),e=min(f,vec2(L,1.)-f);p=mix(smoothstep(.0,.026+w,min(e.x,e.y)),1.,smoothstep(.12,.5,w));}
  if(vM==5)a=uPeint*(.86+.30*id);else if(vM==13)a=mix(uPeint,vec3(.56,.555,.53),.88)*(.86+.22*id);else if(vM==9)a=uCamp*(.56+.14*id);
  else if(vM==6){a=vec3(.128,.150,.198);M=.28;R=.52;}else if(vM==8){a=vec3(.010,.016,.022);R=.06;}
  else if(vM==10){float z=fract(vA.z),k=smoothstep(.04,.14,z)*smoothstep(.98,.88,z);a=vec3(.055,.053,.052)*(.30+.95*k);R=.82;}
  else if(vM==11){a=vec3(.250,.285,.345)*(.90+.20*id);R=.76;}else if(vM==15){a=vec3(.33,.23,.10);M=.28;R=.45;}else if(vM==16)a=vec3(.20,.13,.10);
  else if(vM==22){float s=(u.x+u.y)/uEch*9.,w=max(fwidth(s),1e-4),z=mix(smoothstep(.5-w,.5+w,fract(s))*smoothstep(1.,1.-w,fract(s)),.5,smoothstep(.4,1.2,w));a=mix(vec3(.022),vec3(.56,.35,.035),z);}
  a*=mix(.42,1.,p);if(vM!=8){
    // la crasse : elle descend en coulures sur ce qui est debout, se pose sur ce qui est à plat, et monte du bas
    float co=mur&&uQ>0?texture(uBruit,vec2(u.x*1.9,u.y*.16+vLN.x)).g:b.g;a*=1.-(.16+.30*uSale)*(1.-uNet*(.45+.50*smoothstep(.0,.55,abs(u.y/uEch*3.1-floor(u.y/uEch*3.1)-.5)*2.)))*smoothstep(.46,.72,co)*(.55+.45*b.r);a*=.90+.22*b.r;
    float cre=(1.-O)*(1.-O);a=mix(a,vec3(.060,.040,.028),clamp(cre*(.35+.5*b.g)*uSale,0.,.55));
    // l'arête : la peinture y est partie, le métal y brille
    float ar=clamp(use*smoothstep(.30,.56,b.g+.10*use),0.,1.)*(vM==6||vM==11?.45:.85);a=mix(a,vec3(.40,.395,.39)*(.75+.5*b.r),ar);M=mix(M,.45,ar);R=mix(R,.40,ar);
    float po=clamp(smoothstep(.36,.0,vL.y/uEch)*(.25+.75*b.r)+haut*.20*b.g,0.,1.)*uSale;a=mix(a,uTerre*.62,po*.72);R=mix(R,.93,po*.7);M*=1.-po*.8;R=clamp(R+(b.g-.5)*.16,.06,1.);}
  O=mix(O*O,1.,.22);vec3 c=eclaire(vP,N,Vv,a,R,M,O,vec3(0.))+a*O*vec3(.040,.048,.070);if(uLis>0.){float q=1.-max(dot(N,Vv),0.);q*=q;c+=uLis*vec3(.34,.52,.86)*q*(.25+.75*q)*(.30+.70*max(N.y,0.)+.35*max(N.z,0.))*(.35+a*2.4)*O;}if(vP.z>-.9&&uPhare.w>0.)c*=mix(1.,visi(vec2(vP.x+23.,3.-vP.y)),.6);o=vec4(c+uEmis,1.);}`;
/** L'hologramme : des lignes de lumière. À part, car un pixel ignoré empêche la carte de sauter ce qui est caché. */
export const HOLO_F = F + `in vec3 vP,vN,vL,vA;uniform vec3 uOeil;uniform float uTps,uHolo;out vec4 o;void main(){if(fract(vP.y*7.-uTps*.35)<.42)discard;if(abs(vN.y)>.7&&min(fract(vP.x*1.5),fract(vP.z*1.5))>.07)discard;float h=1.-abs(dot(normalize(vN),normalize(uOeil-vP)));o=vec4(vec3(.10,.62,1.)*uHolo*(.10+1.15*h*h+.30*step(.94,fract(vP.y*.5-uTps*.22))),1.);}`;
/* ——— Les pierres posées par exemplaires. iA : place et taille ; iB : rotation ; iC : case, sorte, tirage. ——— */
const ROCHE_T = `layout(location=0)in vec3 aP;layout(location=1)in vec3 aN;layout(location=2)in float aU;layout(location=3)in vec4 iA;layout(location=4)in vec4 iB;layout(location=5)in vec4 iC;vec3 qr(vec4 q,vec3 v){return v+2.*cross(q.xyz,cross(q.xyz,v)+q.w*v);}`;
export const ROCHE_V = V + ROCHE_T + `uniform mat4 uVP;uniform sampler2D uCase,uCase2;out vec3 vP,vN,vL;out float vE;flat out vec4 vC,vS,vS2;void main(){vec3 l=aP*iA.w;vL=qr(iB,l);vP=vL+iA.xyz;vN=qr(iB,aN);vE=aU;vC=iC;ivec2 k=ivec2(iC.xy);ivec2 G=textureSize(uCase,0);bool d=k.x<0||k.x>=G.x||k.y<0||k.y>=G.y;vS=d?vec4(k.x==-9?1.:.18,0.,0.,0.):texelFetch(uCase,k,0);vS2=d?vec4(0.):texelFetch(uCase2,k,0);gl_Position=uVP*vec4(vP,1.);}`;
export const ROCHEO_V = V + ROCHE_T + `uniform mat4 uVP;void main(){gl_Position=uVP*vec4(qr(iB,aP*iA.w)+iA.xyz,1.);}`;
/** La lampe du mécha devant la coupe : elle rase la roche, et rend son relief. uLampe : place et portée. */
export const LAMPE = `const vec3 NUIT=vec3(.0026,.0038,.0060);uniform vec4 uLampe;uniform vec3 uLampeC;
vec3 rasante(vec3 P,vec3 N,vec3 A,float O){vec3 v=uLampe.xyz-P;float q=dot(v,v),l=sqrt(q);v/=l;float a=clamp(1.-pow(length(v.xy*l)/uLampe.w,4.),0.,1.);a*=a/(1.+q*.085);return uLampeC*a*O*A*max(dot(N,v),0.);}
`;
export const SALLE = `/* La pièce où tout se reflète : le projecteur du mécha devant, un panneau froid au-dessus, le noir de la galerie. */
vec3 salle(vec3 r){float y=r.y*.5+.5;vec3 c=mix(vec3(.030,.034,.050),vec3(.34,.42,.56),smoothstep(.40,.95,y));c+=vec3(1.75,1.60,1.35)*smoothstep(.16,.10,abs(r.y-.42-.25*r.x))*step(-.2,r.z);c+=vec3(.75,.55,.34)*smoothstep(.13,.07,abs(r.x+.48))*smoothstep(-.7,.1,r.y);return c+vec3(.05,.10,.20)*smoothstep(.10,.05,abs(r.x-.62));}
`;
/** Les minerais. vE : 0 à 1 sur l'arête, plus 2 pour la gangue, plus 4 pour le métal natif ; iC.z : sorte ; iC.w : tirage. Un cristal se lit en quatre couches : son fond saturé, ses plans de clivage vus par réfraction, sa pointe claire, et le reflet posé dessus. */
export const GEMME_V = V + ROCHE_T + `uniform mat4 uVP;out vec3 vP,vL;out float vE;flat out vec4 vC,vQ;void main(){vC=iC;vQ=iB;vP=qr(iB,aP*iA.w)+iA.xyz;vL=aP;vE=aU;gl_Position=uVP*vec4(vP,1.);}`;
export const GEMME_F = F + COMMUN + CERCLE + LAMPE + SALLE + `in vec3 vP,vL;in float vE;flat in vec4 vC,vQ;uniform vec3 uOre[11];out vec4 o;
float al(vec3 p){return fract(sin(dot(p,vec3(12.9,78.2,37.7)))*4375.5);}
void main(){vec3 Vv=normalize(uOeil-vP),N=normalize(cross(dFdx(vP),dFdy(vP)));if(dot(N,Vv)<0.)N=-N;Ng=N;int t=int(vC.z+.5);float k=floor(vE*.5+.01),ar=vE-2.*k,nv=max(dot(N,Vv),0.),h=al(floor(normalize(cross(dFdx(vL),dFdy(vL)))*5.+.5)+vC.w*17.),fr=pow(1.-nv,5.);
  vec3 K=uOre[t],L=lux(vP.xy),R=reflect(-Vv,N),c;
  if(k>.5&&k<1.5){vec3 a=vec3(.225,.200,.245)*(.84+.32*h)*(.55+.45*smoothstep(.12,.30,vL.z));if(h>.84)a=mix(a,K*.45,.7);a*=1.+.30*ar;c=eclaire(vP,N,Vv,a,.85,0.,1.,vec3(0.))+rasante(vP,N,a,1.)+a*vec3(.05,.055,.075);}
  else if(t==1){vec4 q=vec4(-vQ.xyz,vQ.w);vec3 d=refract(-Vv,N,.64);d+=2.*cross(q.xyz,cross(q.xyz,d)+q.w*d);float g=smoothstep(.10,.95,max(vL.z,length(vL)*.9-.05)),f=0.,li=0.;
    for(int i=0;i<(uQ==0?1:3);i++){vec3 n=i==0?vec3(.81,.33,.48):i==1?vec3(-.52,.79,.32):vec3(-.22,-.74,.63);float s=dot(vL,n)*5.2+dot(d,n)*1.35+vC.w*9.,b=fract(s);f+=al(vec3(floor(s),float(i),vC.w));li+=smoothstep(.955,.995,b);}f/=uQ==0?1.:3.;li*=uQ==0?1.:.5;
    vec3 fo=pow(K,vec3(2.6)),cl=mix(K,vec3(1.,.93,.97),.34),co=mix(fo*.80,cl,clamp(g*g*.62+(f-.42)*1.25,0.,1.));co=mix(co,cl,ar*.55);
    c=eclaire(vP,N,Vv,co*.62,.16,0.,1.,vec3(0.))+rasante(vP,N,co,1.)*.7+co*(L*(.42+.50*f)+.045)+cl*li*(L*.55+.01);c+=L*salle(R)*(.20+.95*fr)+L*vec3(.30,.42,1.)*pow(1.-nv,3.)*.20+cl*ar*(L*.30+.008)+K*K*(.030+.05*f)*(1.-g*.5);}
  else{float M=0.,Ru=.30,rf=.10+.9*fr,O=mix(.34,1.,smoothstep(.22,.46,max(vL.z,vC.x<-5.?1.:0.)));vec3 a;
    if(k>1.5){a=vec3(.93,.42,.21)*(.75+.4*h);M=1.;rf=.85;Ru=.24;}
    else if(t==2){float z=length(vL-vec3(0.,0.,.18))*17.+h*.9+.35*sin(vL.x*21.+vL.y*17.),b=fract(z);b=smoothstep(.0,.12,b)*smoothstep(1.,.72,b);a=mix(vec3(.010,.115,.080),vec3(.070,.540,.360),b);a=mix(a,vec3(.42,.86,.66),smoothstep(.80,1.,b)*step(.6,fract(floor(z)*.37)))*(.82+.3*h);Ru=.20;}
    else if(t==3){a=mix(vec3(.74,.235,.060),vec3(1.,.60,.27),h);a=mix(a,vec3(.62,.20,.26),step(.86,h)*.5);M=.88;rf=.80;Ru=.27;}
    else{float x=nv*.85+vL.z*.55+h*.30;vec3 ir=.5+.5*cos(6.283*(x+vec3(.02,.30,.58)));a=mix(vec3(.70,.81,1.),ir,.30)*(.80+.36*h);M=.92;rf=.90;Ru=.20;}
    a=mix(a,a*1.35+.05,ar*.8);c=eclaire(vP,N,Vv,a,Ru,M,O,vec3(0.))+rasante(vP,N,a,O)*mix(1.,.8,M)+a*vec3(.045,.050,.066)*O;c+=(L*1.15+uLampeC*.010)*salle(R)*mix(vec3(1.),a,M)*rf*O;}
  if(vC.x>-5.){float vz=visi(vec2(vP.x+23.,3.-vP.y));c=c*vz+vec3(.0040,.0056,.0088)*(.45+1.1*max(dot(N,uCle),0.)+.35*h)*(1.-vz)*uPhare.w;}o=vec4(c,1.);}`;
/* ——— Ce qui vole. ——— iP place et rayon ; iX axe et longueur ; iC couleur et opacité ; iK genre, tirage. */
export const VOL_V = V + `layout(location=0)in vec4 iP;layout(location=1)in vec4 iX;layout(location=2)in vec4 iC;layout(location=3)in vec4 iK;uniform mat4 uVP,uV;uniform vec3 uOeil;out vec2 vU;out vec4 vC;flat out vec4 vK;out vec3 vP;out float vZ;void main(){vec2 q=vec2[4](vec2(-1.,-1.),vec2(1.,-1.),vec2(-1.,1.),vec2(1.,1.))[gl_VertexID];vU=q;vC=iC;vK=iK;vec3 D=vec3(uV[0][0],uV[1][0],uV[2][0]),H=vec3(uV[0][1],uV[1][1],uV[2][1]),p=iP.xyz;int k=int(iK.x);
  if(k==1||k==5||k==8||k==9){vec3 a=iX.xyz,c=cross(normalize(a),normalize(uOeil-p));float l=length(c);c=l>.02?c/l:D;p+=a*(q.y*.5+.5)+c*q.x*iP.w*(k==5||k==8||k==9?mix(1.,iX.w,q.y*.5+.5):1.);}
  else if(k==3||k==4||k==6||k==7){p.xy+=q*iP.w;}
  else{float c=cos(iX.x),s=sin(iX.x);vec2 r=vec2(q.x*c-q.y*s,q.x*s+q.y*c);p+=(D*r.x+H*r.y)*iP.w;}
  vP=p;vZ=-(uV*vec4(p,1.)).z;gl_Position=uVP*vec4(p,1.);}`;
export const VOL_F = F + COMMUN + CERCLE + `/* L'ombre portée dans la vapeur n'a pas de bord : on la cherche tout autour. */
float voile(vec3 P){if(uQ<1)return .34;vec3 a=vec3(.42,.18,-.2),b=vec3(-.24,.62,.2),e=vec3(.85,-.30,.3);float s=cache2(P)+cache2(P+a)+cache2(P-a)+cache2(P+b)+cache2(P-b);if(uQ<2)return .24+.76*s/5.;return .24+.76*(s*1.4+cache2(P+e)+cache2(P-e)+cache2(P+b+a*1.4)+cache2(P-b-a*1.4))/11.;}
in vec2 vU;in vec4 vC;flat in vec4 vK;in vec3 vP;in float vZ;uniform sampler2D uZ;uniform vec2 uNF;float prof(vec2 u){float z=texture(uZ,u).r;return uNF.x*uNF.y/(uNF.y-z*(uNF.y-uNF.x));}
uniform vec2 uEcran;out vec4 o;
void main(){float s=prof(gl_FragCoord.xy/uEcran)-vZ,d=length(vU);int k=int(vK.x);vec4 c;
  if(k==0){float g=exp(-d*d*4.5)-.011;c=vec4(vC.rgb*max(g,0.)*vC.a,0.)*smoothstep(-.05,.35,s);}
  else if(k==1){float x=abs(vU.x),y=vU.y*.5+.5;c=vec4((vC.rgb*exp(-x*x*7.)+vec3(exp(-x*x*60.))*dot(vC.rgb,vec3(.4)))*smoothstep(0.,.3,y)*smoothstep(1.,.7,y)*vC.a,0.)*smoothstep(-.02,.06,s);}
  else if(k==2){ // poussière et fumée : un nuage de bruit, éclairé par les lampes de la mine
    vec2 u=vU*.16+vK.yz;float n=texture(uBruit,u+uTps*.004).r*.6+texture(uBruit,u*2.7-uTps*.006).r*.4,a=smoothstep(1.,.15,d+(.5-n)*1.25)*vC.a*smoothstep(0.,.55,s);if(a<.003)discard;vec3 lu=lux(vP.xy);float so=smoothstep(.10,-1.4,vP.y);a*=mix(1.,visi(vec2(vP.x+23.,3.-vP.y)),so);vec3 L=mix(JOUR*.8,lu/(1.+1.15*max(lu.r,max(lu.g,lu.b))),so)+vK.w;if(uPh.w>0.){vec3 d=vP-uPh.xyz;float l=length(d),q=smoothstep(uPhD.w,mix(uPhD.w,1.,.4),dot(d,uPhD.xyz)/l)*max(0.,1.-l/uPh.w);if(q>0.)L+=uPhC*q*voile(vP)*.16;}c=vec4(vC.rgb*L*(.55+.75*n)*a,a);}
  else if(k==3){float g=exp(-pow((d-.84)*44.,2.))+.10*smoothstep(.1,.84,d)*smoothstep(.92,.84,d);c=vec4(vC.rgb*g*vC.a,0.);}
  else if(k==4){ // une marque : quatre équerres et un voile
    vec2 a=abs(vU);float m=max(a.x,a.y),b=smoothstep(.80,.84,m)*smoothstep(.97,.93,m)*step(.42,min(a.x,a.y)),h=step(.5,fract((vU.x+vU.y)*2.2-uTps*.35))*smoothstep(.80,.74,m);c=vec4(vC.rgb*(b*1.6+h*.13+.03*step(m,.9))*vC.a,0.);}
  else if(k==5){float x=abs(vU.x),y=vU.y*.5+.5,n=texture(uBruit,vP.xy*.11+vec2(uTps*.013,-uTps*.008)).r;c=vec4(vC.rgb*exp(-x*x*5.)*(1.-x)*pow(1.-y,1.8)*smoothstep(0.,.05,y)*(.35+1.1*n)*vC.a*mix(1.,visi(vec2(vP.x+23.,3.-vP.y)),smoothstep(.10,-1.4,vP.y)),0.)*smoothstep(-.1,.8,s);}
  else if(k==6){float a=atan(vU.y,vU.x)/6.2832+.5,g=smoothstep(.70,.76,d)*smoothstep(.95,.89,d)*step(a,vK.y);c=vec4(vC.rgb*(g+.18*smoothstep(.70,.76,d)*smoothstep(.95,.89,d))*vC.a,0.);}
  else if(k==9){ // une flamme de tuyère : un cœur blanc, des nœuds de choc, une gaine bleue qui se déchire
    float x=abs(vU.x),y=vU.y*.5+.5,n=texture(uBruit,vec2(vU.x*.11+vK.y,y*.20-uTps*1.9)).r,b=(1.-y*y)*(.80+.55*(n-.5)*(.5+2.*y)),g=smoothstep(b,b*.25,x),k2=smoothstep(b*.50,0.,x)*smoothstep(1.,.35,y),no=.5+.5*cos(y*30.-1.2),bt=pow(1.-y,1.5);
    c=vec4((vC.rgb*g*(.25+1.3*bt)+(vec3(2.2,2.6,3.4)*(.35+.9*no*no)*exp(-y*2.6)+vec3(.5,.25,.10)*y)*k2)*vC.a,0.)*smoothstep(-.05,.1,s);}
  else if(k==8){ // le faisceau du mécha : il s'élargit, il porte la poussière, il s'arrête derrière ce qui le coupe
    float x=vU.x,y=vU.y*.5+.5,t=uTps,n=texture(uBruit,vP.xy*.075+vec2(t*.010,-t*.006)).r,n2=texture(uBruit,vP.xy*.26+vec2(-t*.021,t*.013)).r,ray=texture(uBruit,vec2(x*.09+.31,y*.012+t*.0045)).r;
    float p=1.-x*x;p*=mix(p,1.,.35);float g=p*pow(1.-y,1.05)/(.24+.86*y)*smoothstep(0.,.03,y)*(.22+1.5*n*n+.75*n2*n2)*(.50+1.1*ray);
    if(uQ>0)g*=.10+.90*(uQ>1?(cache2(vP)+cache2(vP+vec3(0.,0.,-.55))+cache2(vP+vec3(0.,0.,.45)))/3.:cache2(vP));c=vec4(vC.rgb*g*vC.a*visi(vec2(vP.x+23.,3.-vP.y)),0.)*smoothstep(.15,1.9,s);}
  else{float n=texture(uBruit,vU*.10+vK.yz).r,a=smoothstep(1.,.0,d+(n-.5)*.7)*vC.a;c=vec4(vC.rgb*a,a);}
  o=c;}`;
/* ——— La lave : une nappe par case. iA : place, hauteur, âge ; iB : hauteurs des bords, tirage, profondeur sous la surface. vF : la distance au bout de la coulée, qui finit en langue. ——— */
export const LAVE_V = V + `layout(location=0)in vec4 iA;layout(location=1)in vec4 iB;uniform mat4 uVP;uniform float uTps;out vec3 vP;out vec4 vH;flat out float vA;
/* Une coulée est une masse ronde : un ventre, une épaule, un dessus ; elle s'arrondit et meurt là où rien ne la retient. iB : hauteur à gauche, à droite, drapeaux (1, 2 : roche à gauche, à droite ; 4 : dessous ; 8, 16 : vide à gauche, à droite), lave au-dessus. */
void main(){int q=gl_VertexID/6;vec2 g=vec2[6](vec2(0.,0.),vec2(1.,0.),vec2(0.,1.),vec2(0.,1.),vec2(1.,0.),vec2(1.,1.))[gl_VertexID%6];float u=(float(q%4)+g.x)/4.;int j=q/4+int(g.y),k=int(iB.z+.5);bool pl=iB.w>.001,ch=pl&&(k&24)!=0;
  float d=min((k&8)!=0?u:9.,(k&16)!=0?1.-u:9.),E=d>.7?1.:sqrt(max(0.,1.-pow(1.-d/.7,2.))),e1=pl?.10:.26,X=iA.x+mix((k&1)!=0?-e1:0.,(k&2)!=0?1.+e1:1.,u),h=pl?1.:mix(iB.x,iB.y,u*u*(3.-2.*u))*pow(E,.55);
  vec2 f=pl?vec2(min(float(j)*.25,1.),j>4?-.02*float(j-4):.05*sin(float(j)*1.57)):vec2[8](vec2(0.,.08),vec2(.34,.12),vec2(.66,.03),vec2(.88,-.17),vec2(1.,-.52),vec2(1.02,-1.25),vec2(1.,-2.),vec2(.98,-2.75))[j];
  float Y=iA.y+f.x*h-(j==0&&(k&4)!=0?.22:0.),b=.12*sin(X*2.3+Y*1.9)+.07*sin(X*5.3-Y*3.1),z=-.60+f.y+b*(1.-smoothstep(-.9,-2.2,f.y));if(!pl&&j>3)Y+=(.035*sin(X*3.7+z*2.9)+.022*sin(uTps*.55+X*1.3+z*2.))*h;z=mix(-1.7,z,E);if(ch){/* une chute : un filet épais, qui ondule en tombant */float yy=Y*3.1+uTps*2.6;X=mix(X,iA.x+.5+(X-iA.x-.5)*.66*iB.x*((k&128)!=0?smoothstep(-.02,.75,1.-f.x):1.)*((k&256)!=0?smoothstep(-.02,.5,f.x):1.)+.05*sin(yy)+.03*sin(yy*2.3+1.),(k&8)!=0&&(k&16)!=0?1.:.35);float ou=max((k&32)!=0?1.-smoothstep(0.,.62,1.-f.x):0.,(k&64)!=0?1.-smoothstep(0.,.42,f.x):0.);X=mix(X,iA.x+.5+(u-.5)*1.42*iB.x,ou);if((k&64)!=0)Y-=iB.y*(1.-f.x)+.06*(1.-f.x);z+=.10*ou;z+=.05*sin(yy*1.7+X*4.);}
  vec3 p=vec3(X,Y,z);vP=p;vH=vec4(ch?.35:pl?.55:(1.-min(f.x,1.))*h,Y+max(0.,-.5-z),ch?1.:E,ch?-1.:pl?0.:smoothstep(.85,1.,f.x));vA=iA.w;gl_Position=uVP*vec4(p,1.);}`;
/* La croûte : des plaques de basalte qui dérivent, fendues d'un feu qui respire. Là où la coulée est vive, la croûte s'ouvre. */
export const LAVE_F = F + COMMUN + CERCLE + `in vec3 vP;in vec4 vH;flat in float vA;out vec4 o;
vec2 hl(vec2 p){vec3 q=fract(p.xyx*vec3(.1031,.1030,.0973));q+=dot(q,q.yzx+33.33);return fract((q.xx+q.yz)*q.zy);}
vec3 feu(float t){vec3 c=mix(vec3(.10,.008,.001),vec3(1.15,.115,.008),smoothstep(.0,.38,t));c=mix(c,vec3(2.7,.62,.045),smoothstep(.32,.68,t));return mix(c,vec3(3.8,1.75,.34),smoothstep(.70,1.05,t));}
void main(){vec3 F=normalize(cross(dFdx(vP),dFdy(vP)));if(dot(F,uOeil-vP)<0.)F=-F;float de=max(vH.w,0.),fi=step(vH.w,-.5),t=uTps,age=clamp(vA/13.+.45*(1.-smoothstep(.0,.55,vH.z)),0.,1.)*(1.-.7*fi);vec2 p=vec2(vP.x,vH.y*1.05);if(fi>.5)p=vec2(p.x*1.6,p.y*.42+t*.85);
  vec2 w=vec2(texture(uBruit,p*.055+t*.0011).r,texture(uBruit,p*.055+.37-t*.0013).r)-.5;vec2 q=p*.78+w*1.9+vec2(t*.030,0.),i=floor(q),f=q-i;float a=9.,b=9.;vec2 C=i;for(int k=0;k<9;k++){vec2 g=vec2(float(k%3)-1.,float(k/3)-1.),r=g+.10+.80*hl(i+g)-f;float d=dot(r,r);if(d<a){b=a;a=d;C=i+g;}else if(d<b)b=d;}
  vec2 H=hl(C+3.7),T=hl(C+9.1)-.5;float n=texture(uBruit,p*.42+w*.4).r,n2=texture(uBruit,p*.075+vec2(-t*.0045,t*.002)).r,resp=.86+.14*sin(t*.8+n2*9.);
  float e=(sqrt(b)-sqrt(a))+(n-.5)*.17,vive=smoothstep(.46,.70,n2+.10*H.x)*(1.-.85*age),fe=.030+.055*H.y*(1.-age*.6)+.34*vive,cr=smoothstep(fe,fe+.035+.10*vive,e);
  vec3 N=normalize(F+vec3(T.x,T.y*.5,T.y)*.55);
  vec3 A=mix(vec3(.022,.018,.020),vec3(.050,.038,.038),H.x)*(.66+.68*n),Vv=normalize(uOeil-vP),c=eclaire(vP,N,Vv,A,.92,0.,1.,vec3(0.))*.62;Ng=N;
  float ch=exp(-max(e-fe,0.)*(11.+9.*age));c+=vec3(.95,.085,.006)*ch*(1.-.55*age)*resp+vec3(.20,.018,.002)*(1.-age)*smoothstep(.35,.8,n);
  float co=1.-clamp(e/max(fe,.01),0.,1.);vec3 L=feu(clamp(.30+.62*co+.30*vive+.22*(n-.5)-.42*age,0.,1.1))*resp;c=mix(L,c,cr);
  c*=mix(mix(1.,.42,smoothstep(.05,1.1,vH.x)),1.,de);/* l'épaule de la coulée, où la croûte se tend et s'ouvre */c+=vec3(1.5,.30,.025)*exp(-pow((vH.x-.10)*7.,2.))*(1.-de)*(.25+.9*n)*(1.-age);
  o=vec4(c*mix(1.,.62,smoothstep(-.6,-3.,vP.z)),1.);}`;
/* ——— La colonie photographiée : un plan debout, à sa profondeur. uC4 : le cadre ; la grande plage de lumière est repliée dans l'image. ——— */
export const PLAN_V = V + `uniform mat4 uVP;uniform vec4 uC4;uniform float uZp,uBas;out vec2 vU;void main(){vec2 u=vec2(float(gl_VertexID&1),float(gl_VertexID>>1)),p=mix(uC4.xy,uC4.zw,u);if(u.y>.5)p.y-=uBas;vU=vec2(u.x,u.y>.5?1.+uBas/max(uC4.y-uC4.w,1e-3):0.);gl_Position=uVP*vec4(p,uZp,1.);}`;
const DEPLIE = `vec3 deplie(vec3 t){t=min(pow(t,vec3(2.2)),vec3(.985));return t/(1.-t);}`;
/** Une photo remise en relief : chaque point part de l'œil qui l'a prise, à sa profondeur. */
export const ENVOL_V = V + `uniform mat4 uVP;uniform sampler2D uRel;uniform vec3 uO,uX,uY,uZv;uniform float uPres,uPas,uDevant;out vec3 vT;void main(){ivec2 T=textureSize(uRel,0);ivec2 i=ivec2(gl_VertexID>>1,gl_InstanceID+(gl_VertexID&1))*int(uPas);vec2 u=vec2(i)/vec2(T-1);float q=texelFetch(uRel,i,0).r;float z=min(uPres/max(q,1e-5),1350.);vT=vec3(u*z,z);gl_Position=uVP*vec4(uO+z*(uZv+uX*(u.x*2.-1.)+uY*(1.-u.y*2.)),1.);gl_Position.z-=uDevant;}`;
export const ENVOL_F = F + DEPLIE + `in vec3 vT;uniform sampler2D uImg,uRel;uniform float uPas,uCoupe,uPres;out vec4 o;void main(){vec2 vU=vT.xy/vT.z;float vQ=uPres/vT.z;if(uCoupe>0.){vec2 T=vec2(textureSize(uRel,0)-1);float q=texelFetch(uRel,ivec2(floor(vU*T/uPas+.5)*uPas),0).r;if(abs(vQ-q)>.075*max(q,.0015))discard;}o=vec4(deplie(textureLod(uImg,vU,0.).rgb),1.);}`;
export const PLAN_F = F + DEPLIE + `in vec2 vU;uniform sampler2D uImg;out vec4 o;void main(){vec4 t=texture(uImg,vec2(vU.x,min(vU.y,.995)));if(t.a<.004)discard;o=vec4(deplie(t.rgb/t.a)*t.a,t.a);}`;
/** La coupe du terrain, de loin : la roche photographiée à plat, percée là où l'on a creusé, éclairée par les lampes de la mine. */
export const COUPE_F = F + COMMUN + DEPLIE + `in vec2 vU;uniform sampler2D uImg,uPleinT,uCase2;uniform vec4 uC4;uniform vec2 uGrille;uniform float uPart,uPlan;out vec4 o;
void main(){if(vU.y>1.)discard;if(uPart<1.&&fract(52.98*fract(dot(gl_FragCoord.xy,vec2(.0671,.00584))))>=uPart)discard;vec2 P=mix(uC4.xy,uC4.zw,vU),cs=vec2(P.x+23.,3.-P.y),k=cs-.5,i=floor(k),f=smoothstep(.12,.88,k-i);float pl=texture(uPleinT,(i+f+.5)/uGrille).r;if(pl<.5)discard;vec3 c=deplie(texture(uImg,vU).rgb);{float pr=clamp(-P.y/44.,0.,1.),st=texture(uBruit,vec2(P.x*.0042,P.y*.031)).r;c*=mix(vec3(.80,.70,.62),vec3(.17,.21,.34),pow(pr,.72))*(.70+.62*st);c*=mix(.30,1.,smoothstep(-.6,-5.5,P.y))*(1.06-.16*smoothstep(-40.,50.,P.x));c+=min(c*2.2,vec3(.30))*lux(P)*vec3(.62,.50,.40);}c*=mix(.34,1.,smoothstep(.5,.93,pl));
  if(uPlan>0.){ivec2 kp=ivec2(floor(cs)),G=textureSize(uCase2,0);int m=kp.x<0||kp.y<0||kp.x>=G.x||kp.y>=G.y?0:int(texelFetch(uCase2,kp,0).a*255.+.5);if(m>=128){vec2 q=fract(cs);float e=9.;if((m&1)>0)e=min(e,q.x);if((m&2)>0)e=min(e,1.-q.x);if((m&4)>0)e=min(e,q.y);if((m&8)>0)e=min(e,1.-q.y);float px=fwidth(cs.x);c=mix(c,c*vec3(.80,.92,1.06),uPlan*.35)+uPlan*vec3(.10,.60,1.)*(.90*smoothstep(px*2.2,px*.9,e)*step(.18,fract(q.x+q.y))+.05*smoothstep(.9,.0,e));}}
  o=vec4(c,1.);}`;
