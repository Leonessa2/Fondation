// D1466 : les bâtiments de l'Essaim, sculptés pour le replay en 3D (champ de distance -> maillage, voir modeles3d.mjs).
// Trois organismes de la même souche : la couvée (gueule, arceaux de carapace, cheminées, œufs, racines), l'aiguillon et le sporuleur.
// Matières : 0 chair, 1 chitine, 2 corne, 3 poche translucide. os().z : souplesse (la chair respire, la corne non).
const OUTILS = `uniform int uZero;
float h1(float n){return fract(sin(n*91.3458)*47453.5453);}
float h3(vec3 p){p=fract(p*.3183099+.1);p*=17.;return fract(p.x*p.y*p.z*(p.x+p.y+p.z));}
float vn(vec3 x){vec3 i=floor(x),f=fract(x);f=f*f*(3.-2.*f);return mix(mix(mix(h3(i),h3(i+vec3(1,0,0)),f.x),mix(h3(i+vec3(0,1,0)),h3(i+vec3(1,1,0)),f.x),f.y),mix(mix(h3(i+vec3(0,0,1)),h3(i+vec3(1,0,1)),f.x),mix(h3(i+vec3(0,1,1)),h3(i+vec3(1,1,1)),f.x),f.y),f.z);}
float fb(vec3 p){return vn(p)*.55+vn(p*2.1+3.)*.29+vn(p*4.3+7.)*.16;}
float su(float a,float b,float k){float h=max(k-abs(a-b),0.)/k;return min(a,b)-h*h*k*.25;}
float ss(float a,float b,float k){return -su(-a,b,k);}
float ell(vec3 p,vec3 r){float a=length(p/r),b=length(p/(r*r));return a*(a-1.)/max(b,1e-4);}
float cone(vec3 p,vec3 a,vec3 b,float ra,float rb){vec3 pa=p-a,ba=b-a;float h=clamp(dot(pa,ba)/dot(ba,ba),0.,1.);return length(pa-ba*h)-mix(ra,rb,h);}
/* corne : arc de parabole de a à c, tiré vers b ; section qui s'affine, légèrement aplatie */
vec2 arc(vec3 p,vec3 a,vec3 b,vec3 c){vec3 q=a;float d=9.,t=0.;for(int i=1;i<=9;i++){float s=float(i)/9.;vec3 r=mix(mix(a,b,s),mix(b,c,s),s),pa=p-q,ba=r-q;float h=clamp(dot(pa,ba)/dot(ba,ba),0.,1.),e=length(pa-ba*h);if(e<d){d=e;t=(float(i)-1.+h)/9.;}q=r;}return vec2(d,t);}
mat2 ro(float a){float c=cos(a),s=sin(a);return mat2(c,-s,s,c);}
float gM,gD;vec4 gI; // matière, distance de la matière, infos : usure, œil
void pose(float d,float m){if(d<gD){gD=d;gM=m;}}
/* racines : n par tour, de r0 à r1, elles serpentent et s'amincissent */
float racines(vec3 p,float n,float r0,float r1,float e,float g){float a=atan(p.z,p.x)/6.28318*n,r=length(p.xz),d=9.;for(int k=-1;k<2;k++){float i=floor(a+.5)+float(k),id=mod(i,n)+g*13.,L=mix(r1*.72,r1,h1(id)),t=clamp((r-r0)/(L-r0),0.,1.);float an=(i+(h1(id+3.)-.5)*.6)/n*6.28318+(sin(t*5.+h1(id+5.)*6.)*.16+sin(t*11.+id)*.05)*t;vec2 u=vec2(cos(an),sin(an));float la=dot(p.xz,vec2(-u.y,u.x)),av=dot(p.xz,u);float w=e*(1.-.82*t)*(.75+.5*h1(id+7.))*(1.+.16*sin(av*34.+id)*(1.-t)),y=e*.95*(1.-t)*(1.-t)+.05*sin(t*7.+id*2.)*(1.-t)*step(.5,h1(id+9.))-.012-t*.03;float ex=max(r-L,0.);d=min(d,length(vec3(la,p.y-y,ex))-w);}return d*.72;}
`;

/** D1484 : palette commune des bâtiments de l'Essaim. Chair prune, carapace violacée aux bords usés, corne sombre à la racine et
 *  pâle à la pointe, poches lumineuses. gI : x usure (carapace) ou avancée (corne), z lueur sous la peau. */
const PALETTE = `
void habit(vec3 p,vec3 n,out vec3 a,out float lu,out float ma){carte(p);ma=gM;lu=0.;float n1=fb(p*5.+3.),n2=fb(p*12.),n3=fb(p*2.1+9.),n4=fb(p*26.);
  if(ma<.5){a=mix(vec3(.070,.022,.040),vec3(.250,.080,.092),n1);a=mix(a,vec3(.140,.058,.125),smoothstep(.42,.68,n3)*.75);a=mix(a,vec3(.40,.170,.135),smoothstep(.56,.8,n4)*.40);a*=.62+.76*n2;a*=.60+.40*smoothstep(-.05,.45,p.y);lu=clamp(gI.z,0.,1.);}
  else if(ma<1.5){a=mix(vec3(.040,.022,.050),vec3(.145,.074,.122),smoothstep(.25,.75,n1));a=mix(a,vec3(.080,.072,.135),smoothstep(.5,.75,n3)*.45);a=mix(a,vec3(.46,.315,.250)*(.55+.8*n2),smoothstep(.35,.95,gI.x+(n4-.5)*.5)*.80);}
  else if(ma<2.5){float t=clamp(gI.x+(n1-.5)*.30,0.,1.);a=mix(vec3(.060,.036,.046),vec3(.300,.195,.140),smoothstep(.04,.42,t));a=mix(a,vec3(.80,.68,.52),smoothstep(.42,1.,t));a*=.68+.64*n2;}
  else{a=vec3(.30,.10,.06);lu=.40+.55*n1;}}
vec4 os(vec3 p){carte(p);float s=gM>2.5?1.:gM<.5?.55*smoothstep(.02,.30,p.y):0.;return vec4(0.,0.,s,0.);}`;
/** La griffe : une lame courbe dans un plan vertical (u : direction au sol). Large dans ce plan, mince de profil, un fil de chaque côté. */
const GRIFFES = `
vec3 arc2(vec2 p,vec2 a,vec2 b,vec2 c){vec2 q=a;float d=9.,t=0.,s=1.;for(int i=1;i<=11;i++){float k=float(i)/11.;vec2 r=mix(mix(a,b,k),mix(b,c,k),k),pa=p-q,ba=r-q;float h=clamp(dot(pa,ba)/dot(ba,ba),0.,1.),e=length(pa-ba*h);if(e<d){d=e;t=(float(i)-1.+h)/11.;s=ba.x*pa.y-ba.y*pa.x<0.?-1.:1.;}q=r;}return vec3(d,t,s);}
vec4 griffe(vec3 p,vec2 u,vec2 a,vec2 b,vec2 c,float W,float E){vec2 q=vec2(dot(p.xz,u),p.y);float n=dot(p.xz,vec2(-u.y,u.x));vec3 k=arc2(q,a,b,c);float f=pow(max(1.-k.y,0.),.66),w=W*f+.004,e=E*f*(1.+.10*sin(k.y*58.)*(1.-k.y))+.003;vec2 v=vec2(k.x,n);float x=length(v/vec2(w,e)),y=length(v/vec2(w*w,e*e));return vec4(x*(x-1.)/max(y,1e-3),k.y,k.z*k.x/w,n/e);}
/* plaque de carapace posée sur un dôme : pointe en bas, arête au milieu, bord inférieur soulevé */
vec3 plaque(vec3 q,vec3 r,float a0,float y0,float y1,float w,float lev,float id){float a=atan(q.z,q.x)-a0;a-=6.28318*floor(a/6.28318+.5);float v=(y0-q.y)/(y0-y1),R=length(q.xz),la=w*mix(.70,1.,smoothstep(0.,.32,v))*sqrt(max(.0,1.-pow(clamp((v-.30)/.70,0.,1.),2.3)))+.004,u=clamp(abs(a)/la,0.,2.);float l=lev*v*v+.045*(1.-min(u,1.))*(1.-.4*v)-.030*u*u+.006*sin(v*34.+id*7.+u*2.5)*smoothstep(.15,.8,v)+.018*(id-.5);float d=abs(ell(q,r+vec3(.050+l)))-.030*(1.-.35*v);d=max(d,(abs(a)-la)*R*.80);d=max(d,(v-1.)*(y0-y1)*.8);d=max(d,-v*(y0-y1));return vec3(d,u,v);}
`;

/** D1484 : la Couvée, mère et porte de la colonie. Au sommet, un puits de naissance cerclé de crocs et couronné de grandes griffes ;
 *  sur les flancs, la carapace et les poches où mûrissent les larves ; au ras du sol, trois terriers d'où sort la horde (le plus grand
 *  devant, +x) ; derrière, l'abdomen de la reine, qui pond. */
const COUVEE = OUTILS + GRIFFES + `
float carte(vec3 p){gD=9.;gM=0.;gI=vec4(0.);float grain=fb(p*6.),fin=fb(p*15.+4.),an=atan(p.z,p.x),rr=length(p.xz);
  vec3 c0=vec3(-.04,.36,0.),r0=vec3(.80,.60,.77),q0=p-c0;
  // le corps : un dôme large, une jupe de muscles qui descend dans le mucus
  float v=ell(q0,r0);v=su(v,ell(p-vec3(-.02,.02,0.),vec3(1.10,.34,1.05)),.26);
  float fa=an*13.+sin(p.y*5.+an*2.)*.9+grain*3.,fais=abs(sin(fa));v-=(.050*sqrt(fais)-.022)*smoothstep(.95,.25,p.y)+.050*(grain-.5)+.012*(fin-.5);gI.z=smoothstep(.20,.0,fais)*smoothstep(.70,.25,p.y)*smoothstep(.02,.16,p.y)*.8;
  float ch=v;ch=su(ch,racines(p,9.,.55,1.46,.215,1.),.16);
  // l'abdomen de la reine, derrière : anneaux de plus en plus fins, puis l'orifice de ponte
  {vec3 A=vec3(-.50,.46,0.),B=vec3(-1.22,.70,.10),C=vec3(-1.46,.13,.16);vec2 k=arc(p,A,B,C);float an_=sin(k.y*44.),r=mix(.36,.135,pow(k.y,.9))+.018*abs(an_)-.02;float g=k.x-r+.02*(grain-.5);ch=su(ch,g,.12);float b=length(p-C-vec3(-.02,-.03,0.))-.105;ch=ss(ch,b,.05);if(b<.02)gI.z=.8;if(k.x<r+.05&&k.y>.15)gI.z=max(gI.z,smoothstep(.55,.0,abs(an_))*.55*step(p.y,.42));}
  // le puits : un bourrelet, une gorge à anneaux qui luit de plus en plus bas
  {vec3 q=p-vec3(-.04,.90,0.);float R=length(q.xz),t=atan(q.z,q.x),re=.300-.150*smoothstep(.02,-.50,q.y)+.016*sin(q.y*58.)*smoothstep(.02,-.08,q.y)+.012*sin(t*11.+q.y*7.);ch=su(ch,length(vec2(R-.385-.018*sin(t*7.),q.y-.005))-.080-.012*sin(t*40.),.09);ch=ss(ch,max(R-re,-(q.y+.50)),.040);if(R<re+.05&&q.y<.06)gI.z=smoothstep(.04,-.30,q.y)*(.72+.28*sin(q.y*58.+2.));
    for(int i=uZero;i<2;i++){float f=float(i),N=15.-f*3.,a=t/6.28318*N+f*.5,k=floor(a+.5);a=(a-k)/N*6.28318;vec3 w=vec3(R*cos(a),q.y+f*.11,R*sin(a));float lg=.150-.035*f+.05*h1(k+f*20.),r1=.335-f*.055;float c=cone(w,vec3(r1,.045,0.),vec3(r1-lg*.45,.115,0.),.027,.016),c2=cone(w,vec3(r1-lg*.45,.115,0.),vec3(r1-lg,.095,0.),.016,.002);c=min(c,c2);if(c<gD)gI.x=.35+.65*clamp((r1-R)/lg,0.,1.);pose(c*.85,2.);}}
  // les trois terriers : un museau de chair, une lèvre, le noir puis la braise au fond
  for(int i=uZero;i<3;i++){float f=float(i),a=i==0?0.:i==1?1.06:-1.06,S=i==0?1.62:1.02;vec2 u=vec2(cos(a),sin(a));vec3 e=vec3(dot(p.xz,u),p.y,dot(p.xz,vec2(-u.y,u.x)));float x0=.80+.14*S;vec3 l=e-vec3(x0,.10,0.);
    float mus=ell(l-vec3(-.22*S,.02*S,0.),vec3(.36,.29,.30)*S),arche=length(vec2(length(vec2(l.z,max(l.y,0.)*.92))-.225*S,l.x-.10*S+l.y*.30))-.058*S-.010*sin(atan(l.y,l.z)*19.);mus=su(mus,arche,.07);ch=su(ch,mus,.10);
    float tr=max(length(vec2(l.z,max(l.y,-.02)*.95))-.205*S+.06*S*smoothstep(.0,-.55,l.x),-(l.x+.62*S));tr=max(tr,-l.y-.03);ch=ss(ch,tr,.035);if(tr<.05*S&&l.x<.12)gI.z=smoothstep(.08*S,-.30*S,l.x);
    for(int j=uZero;j<7;j++){float g=float(j),b=(g+.5)/7.*3.1416;vec3 D=vec3(0.,sin(b),cos(b)),P0=vec3(.12*S,0.,0.)+D*.235*S,P1=P0+vec3(.13*S,0.,0.)-D*.01*S,P2=P0+vec3(.12*S,0.,0.)-D*(.115+.03*h1(g+f*9.))*S;vec2 k=arc(l,P0,P1,P2);float c=(k.x-.027*S*pow(1.-k.y,.7)-.002)*.88;if(c<gD)gI.x=.15+.85*k.y;pose(c,2.);}}
  // poches où mûrissent les larves : grappes entre les terriers, tenues par une résille de chair
  float oe=9.;for(int i=uZero;i<8;i++){float f=float(i),a=i<2?(i==0?.60:-.60):1.62+(f-2.)*.61;if(i>1&&abs(a-3.1416)<.30)continue;float R=(i<2?.150:.185)+.030*h1(f);vec3 c=vec3(cos(a)*(1.00+.05*h1(f+2.)),.16+.06*h1(f+4.),sin(a)*(.97+.05*h1(f+3.)));oe=min(oe,ell(p-c,vec3(R,R*1.22,R)));vec3 t=vec3(-sin(a),0.,cos(a));oe=min(oe,ell(p-c-t*.21+vec3(0.,.07,0.)-vec3(cos(a),0.,sin(a))*.05,vec3(.115,.135,.115)));oe=min(oe,ell(p-c+t*.19+vec3(0.,.09,0.)-vec3(cos(a),0.,sin(a))*.09,vec3(.085,.105,.085)));}
  float resi=abs(oe-.006)-.004+.050*smoothstep(.30,.62,fb(p*7.+2.));ch=su(ch,resi,.030);
  pose(ch,0.);pose(oe,3.);
  // la carapace : deux rangs de grandes plaques, pointe en bas, chacune soulevée au-dessus de la suivante
  for(int k=uZero;k<2;k++){float K=float(k),N=k==0?9.:8.;for(int i=uZero;i<9;i++){float f=float(i);if(f>=N)continue;float a=(f+(k==0?.5:.0))/N*6.28318,id=h1(f+K*20.);if(k==1&&(abs(cos(a)-1.)<.02||abs(a-1.02)<.32||abs(a-5.263)<.32))continue;vec3 e=plaque(q0,k==0?r0:r0+vec3(.10,.0,.10),a,k==0?.545:.250,k==0?.045+.17*exp(-pow((a>3.1416?a-6.28318:a)/.55,2.)):-.205,k==0?.375:.330,(k==0?.125:.100)+(k==0?.10*exp(-pow((a>3.1416?a-6.28318:a)/.55,2.)):0.),id);if(e.x<gD){gI.x=clamp(smoothstep(.62,.98,e.y)*.75+smoothstep(.80,.99,e.z)*.7+smoothstep(.10,.0,e.y)*.30+smoothstep(.62,.82,fin)*.25,0.,1.);gI.z=0.;}pose((e.x+.008*(fin-.5))*.70,1.);}}
  // la couronne : neuf grandes griffes ; elles sortent de fourreaux de carapace et se referment au-dessus du puits
  for(int i=uZero;i<9;i++){float f=float(i),a=(f+.5)/9.*6.28318,g=mod(f,2.)<.5?1.:.80;if(i==4)g=.70;g*=.94+.12*h1(f+70.);vec2 u=vec2(cos(a),sin(a));vec3 pp=p-vec3(-.04,0.,0.);vec2 A=vec2(.66,.50),B=vec2(1.24,.62+.52*g),C=vec2(.60-.20*g,.72+1.02*g);vec4 k=griffe(pp,u,A,B,C,.118*(.6+.4*g),.062*(.6+.4*g));
    float mus=(k.x-.050*(1.-smoothstep(.05,.40,k.y)))*.9-.010*abs(sin(k.w*3.+k.y*30.))*(1.-smoothstep(.2,.4,k.y));if(k.y<.40&&mus<gD){float d=su(gD,mus,.07);if(gM<.5||mus<gD-.012){gD=d;gM=0.;gI.z=0.;}}
    float d=k.x*.86;if(d<gD)gI.x=smoothstep(.10,.92,k.y);pose(d,2.);
    // le fourreau : trois anneaux de carapace ouverts vers l'intérieur, l'un dans l'autre
    for(int j=uZero;j<4;j++){float J=float(j),fi=atan(k.w,(-k.z)),t0=.04+.115*J,s=(k.y-t0)/.20,bo=1.06-.62*pow(min(abs(fi)/1.75,1.4),1.6);float ex=.026+(.050-.007*J)*clamp(s,0.,1.)*clamp(s,0.,1.)+.012*exp(-fi*fi*9.);float sh=abs(k.x-ex)-.015*(1.-.35*s);sh=max(sh,(s-bo)*.20);sh=max(sh,-(s+.1)*.20);sh=max(sh,(abs(fi)-1.95)*.10);sh*=.62;if(sh<gD){gI.x=clamp(smoothstep(.30,.02,bo-s)*.9+.30*smoothstep(.62,.8,fin),0.,1.);gI.z=0.;}pose(sh,1.);}
    // un ergot au dos de la griffe
    {vec2 m=mix(mix(A,B,.52),mix(B,C,.52),.52);vec4 e=griffe(pp,u,m,m+vec2(.12,.10),m+vec2(.17,.27*g),.040,.026);if(e.x<gD)gI.x=.2+.8*e.y;pose(e.x*.86,2.);}}
  // échine de l'abdomen : demi-anneaux de carapace et dards couchés
  for(int i=uZero;i<5;i++){float t=.12+float(i)*.165;vec3 A=vec3(-.50,.46,0.),B=vec3(-1.22,.70,.10),C=vec3(-1.46,.13,.16),c=mix(mix(A,B,t),mix(B,C,t),t),d=normalize(mix(B-A,C-B,t)),q=p-c;float y=dot(q,d);vec3 l=q-d*y,up=normalize(vec3(0.,1.,0.)-d*d.y);float R=length(l),r=mix(.36,.135,pow(t,.9))+.045,ou=dot(l,up)/max(R,1e-3),s=y/.095;float e=abs(R-r-.030*s)-.018;e=max(e,abs(y)-.095-.03*ou);e=max(e,-(ou+.05)*r);if(e<gD){gI.x=clamp(smoothstep(.45,1.1,s)*.8+smoothstep(.25,.05,ou)*.5+.25*smoothstep(.62,.8,fin),0.,1.);gI.z=0.;}pose(e*.72,1.);vec2 k=arc(p,c+up*r*.9,c+up*(r+.16)+d*.02,c+up*(r+.21)+d*.17);float n=(k.x-.034*(1.-k.y)-.002)*.88;if(n<gD)gI.x=.15+.85*k.y;pose(n,2.);}
  return max(gD,-p.y-.10)*.80;}` + PALETTE;

/** L'Extracteur : il pompe la biomasse du sol. Cinq pattes creuses plantées dans le mucus, trois estomacs pleins, un clapet au sommet, et le
 *  gros boyau (−x) qui repart vers la Couvée. */
const EXTRACTEUR = OUTILS + GRIFFES + `
float carte(vec3 p){gD=9.;gM=0.;gI=vec4(0.);float grain=fb(p*7.),fin=fb(p*17.),an=atan(p.z,p.x);
  float ch=racines(p,10.,.25,1.02,.100,4.);ch=su(ch,ell(p-vec3(0.,.0,0.),vec3(.62,.20,.62))-.04*(grain-.4),.14);
  float y=clamp(p.y/1.05,0.,1.),pl=abs(sin(an*7.+p.y*6.+grain*2.));ch=su(ch,ell(p-vec3(0.,.52,0.),vec3(.34,.50,.34))-(.032*sqrt(pl)-.014)-.03*(grain-.5),.14);gI.z=smoothstep(.22,.0,pl)*smoothstep(.95,.5,p.y)*.6;
  // le clapet
  {vec3 q=p-vec3(0.,1.02,0.);float R=length(q.xz),re=.125+.10*smoothstep(-.05,.16,q.y)+.008*sin(an*9.);ch=su(ch,max(abs(R-re)-.026,abs(q.y-.03)-.13-.02*sin(an*5.)),.06);ch=ss(ch,max(R-re+.025,-(q.y+.16)),.03);if(R<re&&q.y<.10)gI.z=smoothstep(.12,-.14,q.y);for(int i=uZero;i<6;i++){float a=float(i)*1.0472+.3;vec2 u=vec2(cos(a),sin(a));vec4 k=griffe(q,u,vec2(.20,.02),vec2(.34,.18),vec2(.20,.33),.040,.024);if(k.x<gD)gI.x=.1+.9*k.y;pose(k.x*.86,2.);}}
  // le boyau vers la Couvée, à anneaux
  {vec2 k=arc(p,vec3(-.18,.55,0.),vec3(-.88,.98,.06),vec3(-1.08,-.10,.02));float r=.135+.022*abs(sin(k.y*36.))-.02*k.y;ch=su(ch,k.x-r,.08);if(k.x<r+.03)gI.z=max(gI.z,.45*smoothstep(.45,.0,abs(sin(k.y*36.))));}
  // les estomacs : trois grosses poches, leur résille
  float oe=9.;for(int i=uZero;i<3;i++){float a=i==0?0.:i==1?1.98:-1.98;vec3 c=vec3(cos(a)*.40,.47,sin(a)*.40);oe=min(oe,ell(p-c,vec3(.235,.300,.235))-.010*sin(p.y*30.));oe=min(oe,ell(p-c*vec3(1.22,.42,1.22),vec3(.145,.15,.145)));}
  ch=su(ch,abs(oe-.006)-.004+.055*smoothstep(.30,.60,fb(p*6.+1.)),.03);pose(ch,0.);pose(oe,3.);
  // cinq pattes : la cuisse gonflée, le genou de carapace, la trompe plantée
  for(int i=uZero;i<5;i++){float f=float(i),a=i<4?-1.85+f*1.233+.62*step(1.5,f)-.31+.0:9.;if(i==4)a=2.62;if(i==0)a=-2.62;if(i==1)a=-1.02;if(i==2)a=1.02;if(i==3)a=0.;float g=i==3?.92:1.;vec3 u=vec3(cos(a),0.,sin(a)),A=u*.20+vec3(0.,.70*g,0.),B=u*.70+vec3(0.,1.42*g,0.),C=u*.98+vec3(0.,-.14,0.);vec2 k=arc(p,A,B,C);float r=.085+.042*exp(-pow((k.y-.28)/.18,2.))-.030*smoothstep(.5,1.,k.y)+.009*sin(k.y*64.);float d=(k.x-r)*.9;if(d<gD){float g2=su(gD,d,.05);if(gM<.5||d<gD-.01){gD=g2;gM=0.;gI.z=.35*smoothstep(.4,.9,sin(k.y*64.+1.6))*smoothstep(.45,.7,k.y);}}
    for(int j=uZero;j<3;j++){float t=.26+.17*float(j),s=(k.y-t)/.15;vec3 c=mix(mix(A,B,t+.07),mix(B,C,t+.07),t+.07);float ou=dot(normalize(p-c),normalize(u*(.4+.6*t)+vec3(0.,1.-t*.9,0.)));float bo=1.10-.75*pow(clamp(1.-ou,0.,1.),1.4),e=abs(k.x-r-.018-.040*s*s-.012*smoothstep(.85,1.,ou))-.015*(1.-.3*s);e=max(e,(s-bo)*.15);e=max(e,-(s+.12)*.15);e=max(e,-(ou+.10)*.12);if(e<gD)gI.x=clamp(smoothstep(.32,.02,bo-s)*.9+.3*smoothstep(.6,.8,fin),0.,1.);pose(e*.65,1.);}
    vec4 k2=griffe(p,u.xz,vec2(.90,.52),vec2(1.20,.34),vec2(1.12,-.10),.060,.036);if(k2.x<gD)gI.x=.1+.8*k2.y;pose(k2.x*.86,2.);}
  return max(gD,-p.y-.10)*.80;}` + PALETTE;

/** Le Bassin génétique : une vasque de chair où larves et biomasse deviennent des unités. Sept griffes la gardent, trois cordons y plongent. */
const BASSIN = OUTILS + GRIFFES + `
float carte(vec3 p){gD=9.;gM=0.;gI=vec4(0.);float grain=fb(p*7.),fin=fb(p*17.),an=atan(p.z,p.x),R=length(p.xz);
  float ch=racines(p,13.,.55,1.12,.105,6.);float mu=length(vec2((R-.70-.035*sin(an*7.+1.))/1.15,p.y-.14))-.190-.022*sqrt(abs(sin(an*19.+p.y*9.)))-.05*(grain-.45);ch=su(ch,mu,.10);ch=su(ch,max(ell(p-vec3(0.,-.05,0.),vec3(.80,.22,.80)),p.y-.12),.05);
  // la lèvre intérieure luit au ras du liquide
  gI.z=smoothstep(.74,.55,R)*smoothstep(.36,.20,p.y);
  // le liquide, ses bulles et les formes qui y poussent
  float li=max(R-.66,abs(p.y-.10)-.145-.005*sin(p.x*17.+p.z*9.)*sin(p.z*13.));for(int i=uZero;i<16;i++){float f=float(i),a=f*2.4,r=.10+.034*f;vec3 c=vec3(cos(a)*r,.225,sin(a)*r);float s=.030+.060*h1(f+3.);li=su(li,ell(p-c,vec3(s,s*.75,s)),.035);}
  // la matrice, au centre : un cœur de chair fendu, d'où sort l'embryon
  {vec3 q=p-vec3(0.,.33,0.);float d=ell(q,vec3(.185,.23,.185))-.018*sqrt(abs(sin(an*5.+p.y*7.)))-.02*(grain-.5);d=ss(d,ell(q-vec3(.11,.06,0.),vec3(.13,.17,.07)),.03);ch=su(ch,d,.05);if(length(q)<.25)gI.z=smoothstep(.02,-.05,ell(q-vec3(.11,.06,0.),vec3(.15,.19,.09)));}
  for(int i=uZero;i<3;i++){float a=float(i)*2.094+.5;vec3 u=vec3(cos(a),0.,sin(a));vec2 k=arc(p,u*.74+vec3(0.,.24,0.),u*.50+vec3(0.,1.02,0.),u*.12+vec3(0.,.42,0.));ch=su(ch,k.x-.036-.030*pow(abs(k.y*2.-1.),3.)-.007*sin(k.y*70.),.05);if(k.x<.06)gI.z=.35*smoothstep(.2,.9,sin(k.y*70.+1.6));}
  pose(ch,0.);pose(li,3.);
  for(int i=uZero;i<7;i++){float f=float(i),a=(f+.18*h1(f))/7.*6.28318+.22,g=mod(f,2.)<.5?1.:.72;vec2 u=vec2(cos(a),sin(a));vec4 k=griffe(p,u,vec2(.80,.10),vec2(1.16,.72*g+.10),vec2(.56,1.12*g+.06),.098*(.5+.5*g),.052*(.5+.5*g));float m=(k.x-.045*(1.-smoothstep(.02,.34,k.y)))*.9;if(k.y<.34&&m<gD){float d=su(gD,m,.06);if(gM<.5||m<gD-.01){gD=d;gM=0.;gI.z=0.;}}if(k.x*.86<gD)gI.x=smoothstep(.08,.90,k.y);pose(k.x*.86,2.);
    for(int j=uZero;j<3;j++){float J=float(j),fi=atan(k.w,(-k.z)),t0=.04+.12*J,s=(k.y-t0)/.20,bo=1.06-.62*pow(min(abs(fi)/1.75,1.4),1.6),sh=abs(k.x-.022-(.042-.006*J)*clamp(s,0.,1.)*clamp(s,0.,1.)-.010*exp(-fi*fi*9.))-.013*(1.-.35*s);sh=max(sh,(s-bo)*.20);sh=max(sh,-(s+.1)*.20);sh=max(sh,(abs(fi)-1.95)*.08);if(sh*.62<gD)gI.x=clamp(smoothstep(.30,.02,bo-s)*.9+.30*smoothstep(.62,.8,fin),0.,1.);pose(sh*.62,1.);}}
  // écailles basses, à l'extérieur, entre les griffes
  for(int i=uZero;i<7;i++){float f=float(i),a=(f+.5)/7.*6.28318+.24;vec3 e=plaque(p-vec3(0.,.02,0.),vec3(.90,.32,.90),a,.25,.02,.30,.07,h1(f+4.));if(e.x<gD)gI.x=clamp(smoothstep(.62,.98,e.y)*.7+smoothstep(.8,1.,e.z)*.6+.25*smoothstep(.62,.8,fin),0.,1.);pose(e.x*.7,1.);}
  return max(gD,-p.y-.10)*.80;}` + PALETTE;

/** L'Essaimoir : la flèche qui appelle les hordes et les tient ensemble. Trois troncs tressés, des cosses où mûrissent les messagers, et trois
 *  grandes ailes de corne ouvertes au vent, au sommet. */
const ESSAIMOIR = OUTILS + GRIFFES + `
float carte(vec3 p){gD=9.;gM=0.;gI=vec4(0.);float grain=fb(p*7.),fin=fb(p*17.),an=atan(p.z,p.x);
  float ch=racines(p,9.,.12,.98,.120,8.);ch=su(ch,ell(p-vec3(0.,.02,0.),vec3(.46,.24,.46))-.04*(grain-.4),.14);
  float Y=clamp(p.y/1.80,0.,1.);
  for(int i=uZero;i<3;i++){float a=float(i)*2.0944+p.y*1.75,o=.165*(1.-.45*Y)+.06*exp(-p.y*4.);vec2 c=vec2(cos(a),sin(a))*o;float r=.158*(1.-.48*Y)+.008*sin(p.y*60.+a)+.012*sin(atan(p.z-c.y,p.x-c.x)*8.);float d=max(length(p.xz-c)-r,p.y-1.80);ch=su(ch,d*.85,.045);}
  {float s=9.;for(int i=0;i<3;i++){float a=float(i)*2.0944+p.y*1.75+1.047;s=min(s,length(p.xz-vec2(cos(a),sin(a))*.16*(1.-.45*Y)));}gI.z=smoothstep(.11,.03,s)*smoothstep(1.7,1.2,p.y)*smoothstep(.1,.35,p.y)*.85;}
  // les cosses : une poche pendue, une coiffe de carapace
  float oe=9.;for(int i=uZero;i<11;i++){float f=float(i),a=f*2.4,h=.42+f*.093,r=.345-.09*(h/1.5);vec3 u=vec3(cos(a),0.,sin(a)),c=u*r+vec3(0.,h,0.);float S=1.15-.35*f/11.;oe=min(oe,ell(p-c,vec3(.090,.135,.090)*S));vec2 k=arc(p,u*.10+vec3(0.,h+.13,0.),u*r*.9+vec3(0.,h+.26*S,0.),c+vec3(0.,.10*S,0.));ch=su(ch,k.x-.030,.04);vec3 q=p-c-vec3(0.,.035,0.);float e=max(abs(ell(q,vec3(.108,.148,.108)*S))-.012,-(q.y-.018-.03*sin(atan(q.z,q.x)*3.)));if(e<gD)gI.x=clamp(smoothstep(.07,.02,q.y)*.8+.3*smoothstep(.6,.8,fin),0.,1.);pose(e*.75,1.);}
  ch=su(ch,abs(oe-.005)-.003+.04*smoothstep(.32,.6,fb(p*9.)),.02);
  // le calice, au sommet
  {vec3 q=p-vec3(0.,1.80,0.);float R=length(q.xz),re=.10+.12*smoothstep(-.10,.16,q.y);ch=su(ch,max(abs(R-re)-.028,abs(q.y-.02)-.15),.06);ch=ss(ch,max(R-re+.02,-(q.y+.13)),.03);if(R<re&&q.y<.14)gI.z=smoothstep(.16,-.12,q.y);}
  pose(ch,0.);pose(oe,3.);
  // arcs-boutants : quatre côtes plantées
  for(int i=uZero;i<4;i++){float a=float(i)*1.5708+.6;vec2 u=vec2(cos(a),sin(a));vec4 k=griffe(p,u,vec2(.86,-.10),vec2(.74,.72),vec2(.14,1.18),.100,.050);float rg=pow(abs(sin(k.y*21.)),.5),dd_=k.x*.86-.020*rg+.010+.006*(fin-.5);if(dd_<gD)gI.x=clamp(smoothstep(.55,.0,rg)*.75+.25*smoothstep(.6,.8,fin),0.,1.);pose(dd_*.8,1.);vec4 e=griffe(p,u,vec2(.70,.42),vec2(.92,.50),vec2(.98,.78),.044,.028);if(e.x<gD)gI.x=.15+.85*e.y;pose(e.x*.86,2.);}
  // les trois ailes de corne, chacune doublée d'une plus petite
  for(int i=uZero;i<6;i++){float f=float(i),a=f*1.0472+.35,g=mod(f,2.)<.5?1.:.55;vec2 u=vec2(cos(a),sin(a));vec4 k=griffe(p-vec3(0.,1.72,0.),u,vec2(.10,-.05),vec2(.30+.05*g,.62*g+.06),vec2(.92*g,.46*g+.02),.150*g+.02,.034*g+.008);if(k.x*.80<gD)gI.x=smoothstep(.05,.95,k.y)*.95;pose(k.x*.80,2.);if(g>.9)for(int j=uZero;j<3;j++){float t=.42+.17*float(j);vec2 A=vec2(.10,-.05),B=vec2(.35,.68),C=vec2(.92,.48),m=mix(mix(A,B,t),mix(B,C,t),t);vec4 e=griffe(p-vec3(0.,1.72,0.),u,m,m+vec2(.02,-.12),m+vec2(-.06,-.26+.04*float(j)),.034,.018);if(e.x<gD)gI.x=.4+.6*e.y;pose(e.x*.84,2.);}}
  return max(gD,-p.y-.10)*.78;}` + PALETTE;

/** L'aiguillon : un tronc d'anneaux, une tête qui lance. */
const AIGUILLON = OUTILS + `
float carte(vec3 p){gD=9.;gM=0.;gI=vec4(0.);float grain=fb(p*7.),fin=fb(p*17.);float an=atan(p.z,p.x);
  float ch=racines(p,8.,.10,.62,.095,4.);ch=su(ch,ell(p-vec3(0.,.02,0.),vec3(.30,.20,.30))-.03*(grain-.4),.12);
  // le tronc, cambré
  vec3 A=vec3(0.,.05,0.),B=vec3(-.24,.62,0.),C=vec3(.10,1.06,0.);vec2 t=arc(p,A,B,C);float r=.185-.085*t.y+.010*sin(t.y*46.)+.018*(grain-.5)+.010*sin(an*14.+t.y*9.);ch=su(ch,t.x-r,.10);
  float oe=9.;for(int i=uZero;i<7;i++){float f=float(i),a=f*2.4;vec3 c=vec3(cos(a)*.17-.12,.20+.055*f,sin(a)*.17);oe=min(oe,length(p-c)-.040-.014*h1(f));}ch=su(ch,abs(oe-.008)-.003+.02*smoothstep(.35,.6,fb(p*13.)),.03);pose(ch,0.);pose(oe,3.);
  // collerettes de carapace
  for(int i=uZero;i<6;i++){float f=float(i),s=.16+f*.145;vec3 c=mix(mix(A,B,s),mix(B,C,s),s),d=normalize(mix(B-A,C-B,s)),q=p-c;float y=dot(q,d);vec3 l=q-d*y;float rr=length(l),R=.215-.018*f,a2=atan(q.z,dot(l,normalize(cross(d,vec3(0.,0.,1.)))));float lo=abs(fract(a2/6.28318*7.+f*.5)-.5)*2.,bas=-.150+.085*pow(lo,1.5),ou=smoothstep(.10,-.15,y),are=.016*(1.-smoothstep(0.,.30,lo))*ou;/* D1726 : des écailles en pointe, tournées vers le bas, à lèvre d'os */float e=max(abs(rr-(R-.050+.090*ou+are))-.020*(1.-.35*ou),max(y-.095,bas-y));e-=.006;e+=.006*(fin-.5);if(e<gD)gI.x=clamp(smoothstep(bas+.055,bas+.004,y)+.12*smoothstep(.6,.8,fin),0.,1.);pose(e*.72,1.);
    float sg=1.;vec3 bk=c-vec3(R,0.,0.);vec2 k=arc(p,bk+vec3(.03,.02,0.),bk+vec3(-.10,.06,0.),bk+vec3(-.16,.20,0.));float kc=(k.x-.030*(1.-k.y)-.002)*.9;if(kc<gD)gI.x=k.y;pose(kc,2.);}
  // la tête : le grand dard et ses quatre crochets
  vec3 T=C;vec2 da=arc(p,T+vec3(-.10,-.03,0.),T+vec3(.12,.34,0.),T+vec3(.66,.16,0.));float ddt=(da.x-.098*pow(1.-da.y,.8)*(1.+.04*sin(da.y*50.))-.002)*.88;if(ddt<gD)gI.x=da.y;pose(ddt,2.);
  float tt=ell(p-T-vec3(-.02,.0,0.),vec3(.17,.14,.15))-.015*(grain-.5);if(tt<gD){gM=1.;gI.x=smoothstep(.55,.75,fin)*.5;}gD=su(gD,tt,.05);
  for(int i=0;i<2;i++){float f=float(i);vec3 q=vec3(p.x,p.y,abs(p.z));vec2 m=arc(q,T+vec3(.02,-.05+.10*f,.09),T+vec3(.18,-.10+.16*f,.24+.04*f),T+vec3(.40,-.08+.12*f,.08));float c=(m.x-.036*(1.-m.y)-.002)*.9;if(c<gD)gI.x=m.y;pose(c,2.);vec3 e=q-T-vec3(.10,.045,.115);float o=length(e)-.020;pose(o,3.);}
  return max(gD,-p.y-.10)*.82;}` + PALETTE;

/** Le sporuleur : une coupe de griffes autour d'une poche d'acide. */
const SPORULEUR = OUTILS + `
float carte(vec3 p){gD=9.;gM=0.;gI=vec4(0.);float grain=fb(p*7.),fin=fb(p*17.),an=atan(p.z,p.x);
  float ch=racines(p,9.,.10,.66,.095,7.);ch=su(ch,ell(p-vec3(0.,.02,0.),vec3(.32,.20,.32))-.03*(grain-.4),.12);
  float y=clamp((p.y-.05)/.42,0.,1.),r=.19-.09*sin(y*3.1416)+.05*y+.012*sin(p.y*60.)+.014*sin(an*16.+p.y*12.);ch=su(ch,max(length(p.xz)-r,abs(p.y-.26)-.24)*.8,.10);
  ch=su(ch,ell(p-vec3(0.,.52,0.),vec3(.27,.12,.27))-.02*(grain-.5),.08);
  // la poche et ses bulles
  float oe=ell(p-vec3(0.,.80,0.),vec3(.265,.31,.265))-.012*sin(an*5.+p.y*9.);for(int i=uZero;i<9;i++){float f=float(i),a=f*2.4,h=.62+.040*f;vec3 c=vec3(cos(a)*.215,h,sin(a)*.215);oe=su(oe,length(p-c)-.055-.030*h1(f),.04);}
  // un réseau de chair retient la poche
  float re=abs(oe-.006)-.004+.055*smoothstep(.42,.60,fb(p*6.5+1.))+.10*smoothstep(.70,.95,p.y);ch=su(ch,re,.03);
  // évents, en haut
  for(int i=uZero;i<3;i++){float f=float(i),a=f*2.1+.5;vec3 b=vec3(cos(a)*.08,1.05,sin(a)*.08),d=normalize(vec3(cos(a)*.5,1.,sin(a)*.5));float t=clamp(dot(p-b,d),0.,.15);float c=length(p-b-d*t);ch=su(ch,max(abs(c-.040-.09*t)-.012,dot(p-b,d)-.13-.03*fin),.03);}
  pose(ch,0.);pose(oe,3.);
  // sept griffes, deux tailles
  for(int i=uZero;i<7;i++){float f=float(i),a=(f+.25*h1(f+3.))/7.*6.28318,g=mod(f,2.)<.5?1.:.74;vec3 u=vec3(cos(a),0.,sin(a));vec2 d=arc(p,u*.20+vec3(0.,.42,0.),u*.60+vec3(0.,.70*g+.12,0.),u*.16*(2.-g)+vec3(0.,1.24*g+.04,0.));vec3 tg=vec3(-u.z,0.,u.x);float la=abs(dot(p,tg));float w=.066*pow(1.-d.y,.6)*(1.+.05*sin(d.y*44.))+.003;float c=(length(vec2(d.x,la*-.0))-w)*.9;if(c<gD)gI.x=d.y*1.05;pose(c,2.);
    // plaque dorsale de la griffe
    vec3 m=u*.415+vec3(0.,.62*g+.06,0.);/* D1726 : un bouclier de carapace dans l'axe de la griffe, arête au milieu, pointe en bas, lèvre d'os */vec3 v=vec3(dot(p-m,u),p.y-m.y,dot(p-m,tg));v.x+=.22*v.y;v.z/=mix(1.,.40,smoothstep(.04,-.21,v.y));float pq=ell(v-vec3(.022+.020*max(1.-abs(v.z)/.05,0.),0.,0.),vec3(.078,.215,.128)*g),dd=ell(v+vec3(.040,0.,0.),vec3(.088,.226,.140)*g);pq=max(pq,-dd)*.62;if(pq<gD)gI.x=clamp(smoothstep(.030,.004,dd)+.12*smoothstep(.6,.8,fin),0.,1.);pose(pq-.004,1.);}
  return max(gD,-p.y-.10)*.82;}` + PALETTE;

const G = (nom, glsl, R, H, pas, tri, bas) => ({ nom, glsl, u: { uZero: 0 }, ent: ['uZero'], min: [-R, -.10, -R], max: [R, H, R], pas, tri, bas, ao: 3.2 });
export const ESSAIM = [() => G('ruche', COUVEE, 1.78, 1.86, .0105, 170000, 32000), () => G('extracteur', EXTRACTEUR, 1.24, 1.42, .0092, 52000, 11000), () => G('bassin', BASSIN, 1.22, 1.24, .0092, 52000, 11000), () => G('essaimoir', ESSAIMOIR, 1.06, 2.42, .0092, 52000, 11000), () => G('aig', AIGUILLON, .82, 1.50, .0100, 26000, 6000), () => G('spo', SPORULEUR, .82, 1.36, .0100, 26000, 6000)];
