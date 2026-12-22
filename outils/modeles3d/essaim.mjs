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
const COULEURS = `
void habit(vec3 p,vec3 n,out vec3 a,out float lu,out float ma){carte(p);ma=gM;lu=0.;float n1=fb(p*5.+3.),n2=fb(p*12.),n3=fb(p*2.1+9.);
  if(ma<.5){a=mix(vec3(.042,.018,.025),vec3(.150,.060,.060),n1);a=mix(a,vec3(.110,.055,.075),smoothstep(.45,.7,n3)*.7);a*=.65+.7*n2;a*=.60+.40*smoothstep(-.05,.35,p.y);}
  else if(ma<1.5){a=mix(vec3(.020,.014,.021),vec3(.085,.048,.050),smoothstep(.25,.75,n1));a=mix(a,vec3(.33,.215,.150)*(.6+.8*n2),gI.x*.80);}
  else if(ma<2.5){a=mix(vec3(.055,.034,.034),vec3(.50,.385,.270),smoothstep(.12,.92,gI.x+(n1-.5)*.30));a*=.75+.5*n2;}
  else{a=vec3(.30,.10,.06);lu=.35+.45*n1;}}
vec4 os(vec3 p){carte(p);float s=gM>2.5?1.:gM<.5?.55*smoothstep(.02,.30,p.y):0.;return vec4(0.,0.,s,0.);}`;

/** La couvée. Devant : +x. Une bête énorme, à demi enfouie : gueule en pétales, dos en écailles, côtes plantées dans le sol,
 *  poches de ponte entre les côtes, dards dressés sur l'échine. gI : x usure, z lueur sous la peau. */
const COUVEE = OUTILS + `
float ventre(vec3 p){float d=ell(p-vec3(.02,.42,0.),vec3(.56,.46,.46));d=su(d,ell(p-vec3(-.20,.62,.02),vec3(.44,.40,.38)),.18);d=su(d,ell(p-vec3(-.62,.26,.03),vec3(.44,.32,.36)),.20);d=su(d,ell(p-vec3(.36,.30,.0),vec3(.36,.36,.40)),.16);d=su(d,ell(p-vec3(-.10,.22,.40),vec3(.52,.26,.30)),.14);d=su(d,ell(p-vec3(-.06,.22,-.42),vec3(.54,.27,.30)),.14);return d;}
float dos(float x){return .62+.44*exp(-pow((x+.12)/.42,2.))-.10*smoothstep(-.3,-1.,x);}
float carte(vec3 p){gD=9.;gM=0.;gI=vec4(0.);float grain=fb(p*6.),fin=fb(p*15.+4.),an=atan(p.z,p.x);float cz=abs(p.z),sz=p.z<0.?-1.:1.;
  float v=ventre(p),socle=ell(p-vec3(-.05,-.08,0.),vec3(1.08,.24,1.00));
  // muscles : de longs faisceaux qui descendent du dos, plus creusés vers le sol
  float fa=an*15.+sin(p.y*5.+an*3.)*.9+grain*3.,fais=abs(sin(fa));v-=(.040*sqrt(fais)-.018)*smoothstep(.98,.30,p.y)+.045*(grain-.5)+.012*(fin-.5);gI.z=smoothstep(.22,.0,fais)*smoothstep(.75,.25,p.y)*smoothstep(.02,.16,p.y);
  v+=.055*smoothstep(.45,.80,p.y);float ch=su(v,socle-.05*(grain-.4),.22);ch=su(ch,racines(p,9.,.50,1.60,.165,1.),.14);ch=su(ch,racines(p,17.,.62,1.50,.070,2.),.07);ch=su(ch,racines(p,31.,.80,1.45,.030,3.),.04);
  // la gueule : un entonnoir qui s'enfonce, anneaux de gorge, bourrelet
  vec3 mu=normalize(vec3(1.,.30,0.)),mv=vec3(-mu.y,mu.x,0.),q=p-vec3(.64,.40,0.);float ma=dot(q,mu),mh=dot(q,mv),mr=length(vec2(mh*.86,q.z)),mt=atan(q.z,mh*.86);
  float re=.245+.09*smoothstep(-.10,.10,ma)-.20*smoothstep(-.05,-.85,ma)+.012*sin(ma*52.)*smoothstep(.05,-.10,ma)+.014*sin(mt*9.+ma*8.);
  float man=max(mr-re-.085-.030*sin(mt*5.+1.57),abs(ma+.12)-.20);ch=su(ch,man,.13);float levre=length(vec2(mr-.335-.028*sin(mt*5.+1.57),ma-.075))-.046-.010*sin(mt*34.);ch=su(ch,levre,.05);
  float gorge=max(mr-re,-(ma+.80));gorge=max(gorge,ma-.5);ch=ss(ch,gorge,.035);float pro=smoothstep(.02,-.55,ma)*step(mr,re+.07);if(ma<.05&&mr<re+.05)gI.z=pro*(.75+.25*sin(ma*52.+2.));
  // terriers au ras du sol
  for(int i=uZero;i<4;i++){float f=float(i),a=i==0?1.05:i==1?-1.0:i==2?2.35:-2.3;vec3 u=vec3(cos(a),0.,sin(a)),c=u*(.90+.05*h1(f))+vec3(0.,.07,0.),e=p-c;e=vec3(dot(e,u),e.y,dot(e,vec3(-u.z,0.,u.x)));float t=ell(e,vec3(.24,.105+.03*h1(f+2.),.115)),bo=abs(ell(e-vec3(.02,0.,0.),vec3(.18,.140,.150)))-.022;ch=su(ch,max(bo,-(e.x+.06)),.06);ch=ss(ch,t,.04);if(t<.03)gI.z=smoothstep(.05,-.16,e.x);}
  // cheminées : des cous annelés, évasés, une vraie bouche
  for(int i=uZero;i<6;i++){float f=float(i),a=1.45+f*.68,r=.34+.16*h1(f+4.),S=.75+.6*h1(f+11.);vec3 u=vec3(cos(a),0.,sin(a)),b=u*(r-.12)+vec3(-.16,.46,0.),m=u*(r+.12*S)+vec3(-.16,.80,0.),t=u*(r+.02)+vec3(-.20,.86+.30*S,0.);vec2 k=arc(p,b,m,t);float ra=S*(.092-.050*smoothstep(0.,.62,k.y)+.060*smoothstep(.62,1.,k.y)*smoothstep(.62,1.,k.y))+.007*sin(k.y*46.);vec3 ax=normalize(t-m);float bt=dot(p-t,ax)+.03*sin(atan(p.z-t.z,p.x-t.x)*5.+f);float corps_=max(k.x-ra,bt),trou=max(k.x-ra+.016+.012*S,-(bt+.26*S));ch=su(ch,corps_,.06);ch=ss(ch,trou,.015);if(trou<.015&&bt>-.3)gI.z=smoothstep(-.02,-.20,bt)*.9;}
  // poches de ponte entre les côtes, sous une résille de chair
  float oe=9.;for(int i=uZero;i<10;i++){float f=float(i),x=.30-floor(f*.5)*.250+(h1(f)-.5)*.05,s=mod(f,2.)<.5?1.:-1.,R=.105+.055*h1(f+3.);vec3 c=vec3(x,.17+.12*h1(f+6.),s*(.70+.06*h1(f+9.)-.16*pow(abs(x+.15),2.)));oe=min(oe,ell(p-c-vec3(0.,-.03*sin((p.y-c.y)*9.),0.),vec3(R,R*1.35,R*.95)));}
  for(int i=uZero;i<26;i++){float f=float(i),gr=floor(f/5.),a=.75+gr*1.02+(h1(f)-.5)*.50,r=.98+.16*h1(f+3.);vec3 c=vec3(cos(a)*r,.035+.05*h1(f+5.),sin(a)*r);float R=.030+.034*h1(f+8.);oe=min(oe,ell(p-c,vec3(R,R*1.25,R)));}
  float resi=abs(oe-.006)-.004+.045*smoothstep(.30,.62,fb(p*8.+2.));ch=su(ch,resi,.030);
  pose(ch,0.);pose(oe,3.);
  // le fond de la gorge luit
  // écailles du dos : rangs qui se chevauchent, chacun découpé en plaques pointues vers l'arrière
  for(int i=uZero;i<9;i++){float f=float(i),x=.36-f*.150,H=dos(x)+.075,W=.66-.20*pow(abs(x+.12)/1.0,1.6);vec3 l=p-vec3(x,.02,0.);l.xy=ro(.10+.055*f)*l.xy;float th=atan(l.y/H,abs(l.z)/W),mi=min(H,W),e=length(vec2(l.y/H,l.z/W)),dr=(e-1.)*mi*mix(1.,1.16,smoothstep(.4,1.4,th));
    float N=4.,o=mod(f,2.)*.5,ta=(1.5708-th)/1.5708*3.6+o,k=floor(ta),u=fract(ta)-.5;if(k<.5&&o<.25){u=ta*.5;k=0.;}float id=h1(k*7.+f*13.+(k<.5&&o<.25?0.:sz*3.)),bas=smoothstep(3.75,3.2,ta-o);float la=.105+.055*(1.-4.*u*u)+.030*(id-.5);float s=l.x/.105;
    float lev=-.040*s+.018*(id-.5)-.030*u*u+.004*sin((l.x+.05*u*u*4.)*150.+id*9.)*smoothstep(-.2,-1.1,s);float ep=.026*(1.-.25*s);vec2 b=abs(vec2(dr-lev,l.x))-vec2(ep,la);b.y=l.x>0.?l.x-.10:-l.x-la;float d=length(max(b+.012,0.))+min(max(b.x,b.y)+.012,0.)-.012;d=max(d,(abs(u)-.47)*mi*.42);d=max(d,(ta-o-3.70)*.4*mi);d+=.012*(fin-.5)+.008*(grain-.5);
    if(d<gD){gI.x=clamp(smoothstep(-.35,-1.35,s)*.75+smoothstep(.36,.47,abs(u))*.35+smoothstep(.64,.80,fin)*.20,0.,1.);gI.z=0.;}pose(d*.62,1.);}
  // sous les écailles, la chair luit
  // les côtes : elles sortent du dos, s'écartent et se plantent dans le sol
  for(int i=uZero;i<5;i++){float f=float(i),x=.34-f*.290,j=h1(f+40.+sz),W=.50+.10*exp(-pow((x+.15)/.5,2.));vec3 P=vec3(p.x,p.y,cz),A=vec3(x,dos(x)*.70,W*.70),B=vec3(x+.06-.05*f+.08*(j-.5),dos(x)*1.18+.10*j,W+.62+.10*j),C=vec3(x+.10-.10*f,-.08,W+.40+.10*j);vec2 d=arc(P,A,B,C);float r=.070*(1.-.62*d.y*d.y)*(.85+.3*j)*(1.+.045*sin(d.y*70.))+.010*smoothstep(.30,.42,d.y)*smoothstep(.56,.44,d.y);
    float mus=(d.x-.125*(1.-smoothstep(.02,.30,d.y))-.012-.012*abs(sin(an*30.)))*.85;if(d.y<.30&&mus<gD){float g=su(gD,mus,.05);if(gM<.5||mus<gD-.01){gD=g;gM=0.;gI.z=0.;}}
    float pied=ell(P-C-vec3(0.,.07,0.),vec3(.16,.13,.16))-.02*(grain-.4);if(pied<gD){gD=pied;gM=0.;gI.z=0.;}
    float c=(d.x-r)*.88;if(c<gD)gI.x=mix(.05,.75,smoothstep(.10,.9,d.y));pose(c,1.+step(.5,1.));
    vec3 K=mix(mix(A,B,.42),mix(B,C,.42),.42);vec2 er=arc(P,K,K+vec3(-.02,.13,.05),K+vec3(-.10,.24+.10*j,.02));float ce=(er.x-.036*(1.-er.y)-.002)*.88;if(ce<gD)gI.x=er.y;pose(ce,2.);}
  // l'échine : de grands dards couchés vers l'arrière
  for(int i=uZero;i<6;i++){float f=float(i),x=.26-f*.215,L=(.26+.34*exp(-pow((x+.25)/.34,2.)))*(.75+.5*h1(f+60.)),z=(mod(f,2.)<.5?1.:-1.)*(.07+.10*h1(f+61.));vec3 A=vec3(x,dos(x)-.10,z),B=A+vec3(.05,L*.75,0.),C=A+vec3(-.50*L-.10,L*1.12,z*1.6);vec2 d=arc(p,A,B,C);float c=(d.x-(.070*L+.026)*pow(1.-d.y,.8)*(1.+.04*sin(d.y*60.))-.002)*.88;if(c<gD)gI.x=d.y;pose(c,2.);}
  // cinq mâchoires en pétales, et trois couronnes de crocs
  for(int i=uZero;i<5;i++){float f=float(i),a=f/5.*6.28318,c=cos(a),s=sin(a);vec3 o=mv*c*1.12+vec3(0.,0.,s),e=vec3(.64,.40,0.),A=e+o*.33+mu*.02,B=e+o*(.62+.05*h1(f))+mu*.24,C=e+o*(.17+.04*h1(f+5.))+mu*(.50+.05*h1(f+8.));if(i==2||i==3){C.y=max(C.y,.13);B.y=max(B.y,.10);}vec2 d=arc(p,A,B,C);float g=(d.x-.088*(1.-smoothstep(.0,.52,d.y))-.006-.006*sin(d.y*60.))*.85;if(d.y<.52&&g<gD){gD=su(gD,g,.03);gM=0.;gI.z=0.;}float k=(d.x-.060*pow(1.-d.y,.62)*(1.+.04*sin(d.y*52.))-.002)*.88;if(k<gD)gI.x=smoothstep(.2,.95,d.y);pose(k,2.);}
  for(int i=uZero;i<3;i++){float f=float(i),N=13.-f*2.,a=mt/6.28318*N+f*.5,k=floor(a+.5);a=(a-k)/N*6.28318;float x0=.03-f*.15,r0=.318-f*.040,lg=.125-.018*f+.03*h1(k+f*20.);vec2 w=vec2(mr*cos(a),mr*sin(a));vec3 t=vec3(ma,w);float c=cone(t,vec3(x0,r0,0.),vec3(x0+.035,r0-lg*.55,0.),.024,.014),c2=cone(t,vec3(x0+.035,r0-lg*.55,0.),vec3(x0+.015,r0-lg,0.),.014,.002);c=min(c,c2);if(c<gD)gI.x=.45+.55*clamp((r0-mr)/lg,0.,1.);pose(c*.8,2.);}
  // filaments entre la gueule et le sol, tendons entre côtes et corps
  for(int i=uZero;i<6;i++){float f=float(i),a=-.9+f*.36;vec3 A=vec3(.62,.16+.10*h1(f),(f-2.5)*.115),C=vec3(1.02+.16*h1(f+3.),-.02,(f-2.5)*.21),B=mix(A,C,.5)+vec3(.05,-.06,0.);vec2 d=arc(p,A,B,C);float c=d.x-.013-.020*pow(abs(d.y*2.-1.),2.);if(c<gD){gD=su(gD,c,.03);if(c<gD+.01){gM=0.;gI.z=0.;}}}
  return max(gD,-p.y-.10)*.80;}
void habit(vec3 p,vec3 n,out vec3 a,out float lu,out float ma){carte(p);ma=gM;lu=0.;float n1=fb(p*5.+3.),n2=fb(p*12.),n3=fb(p*2.1+9.),n4=fb(p*26.);
  if(ma<.5){a=mix(vec3(.040,.014,.022),vec3(.165,.052,.052),n1);a=mix(a,vec3(.090,.040,.082),smoothstep(.42,.68,n3)*.8);a=mix(a,vec3(.26,.095,.075),smoothstep(.55,.8,n4)*.45);a*=.60+.8*n2;a*=.55+.45*smoothstep(-.05,.40,p.y);lu=clamp(gI.z,0.,1.);}
  else if(ma<1.5){a=mix(vec3(.012,.010,.017),vec3(.062,.034,.046),smoothstep(.25,.75,n1));a=mix(a,vec3(.045,.050,.075),smoothstep(.5,.75,n3)*.5);a=mix(a,vec3(.30,.175,.120)*(.5+.9*n2),smoothstep(.35,.95,gI.x+(n4-.5)*.5)*.72);}
  else if(ma<2.5){float t=clamp(gI.x+(n1-.5)*.35,0.,1.);a=mix(vec3(.030,.020,.024),vec3(.20,.125,.085),smoothstep(.05,.45,t));a=mix(a,vec3(.60,.49,.36),smoothstep(.45,1.,t));a*=.65+.7*n2;}
  else{a=vec3(.30,.10,.06);lu=.35+.55*n1;}}
vec4 os(vec3 p){carte(p);float s=gM>2.5?1.:gM<.5?.55*smoothstep(.02,.30,p.y):0.;return vec4(0.,0.,s,0.);}`;

/** L'aiguillon : un tronc d'anneaux, une tête qui lance. */
const AIGUILLON = OUTILS + `
float carte(vec3 p){gD=9.;gM=0.;gI=vec4(0.);float grain=fb(p*7.),fin=fb(p*17.);float an=atan(p.z,p.x);
  float ch=racines(p,8.,.10,.62,.095,4.);ch=su(ch,ell(p-vec3(0.,.02,0.),vec3(.30,.20,.30))-.03*(grain-.4),.12);
  // le tronc, cambré
  vec3 A=vec3(0.,.05,0.),B=vec3(-.24,.62,0.),C=vec3(.10,1.06,0.);vec2 t=arc(p,A,B,C);float r=.185-.085*t.y+.010*sin(t.y*46.)+.018*(grain-.5)+.010*sin(an*14.+t.y*9.);ch=su(ch,t.x-r,.10);
  float oe=9.;for(int i=uZero;i<7;i++){float f=float(i),a=f*2.4;vec3 c=vec3(cos(a)*.17-.12,.20+.055*f,sin(a)*.17);oe=min(oe,length(p-c)-.040-.014*h1(f));}ch=su(ch,abs(oe-.008)-.003+.02*smoothstep(.35,.6,fb(p*13.)),.03);pose(ch,0.);pose(oe,3.);
  // collerettes de carapace
  for(int i=uZero;i<6;i++){float f=float(i),s=.16+f*.145;vec3 c=mix(mix(A,B,s),mix(B,C,s),s),d=normalize(mix(B-A,C-B,s)),q=p-c;float y=dot(q,d);vec3 l=q-d*y;float rr=length(l),R=.215-.018*f,a2=atan(q.z,dot(l,normalize(cross(d,vec3(0.,0.,1.)))));float den=.045*abs(sin(a2*3.5+f*.7));float ou=smoothstep(-.09,.09,y);float e=max(abs(rr-(R-.035+.075*ou))-.016,abs(y)-.085+den);e-=.006;e+=.010*(fin-.5);if(e<gD)gI.x=clamp(smoothstep(.2,.95,y/.085)+.2*smoothstep(.6,.8,fin),0.,1.);pose(e*.8,1.);
    float sg=1.;vec3 bk=c-vec3(R,0.,0.);vec2 k=arc(p,bk+vec3(.03,.02,0.),bk+vec3(-.10,.06,0.),bk+vec3(-.16,.20,0.));float kc=(k.x-.030*(1.-k.y)-.002)*.9;if(kc<gD)gI.x=k.y;pose(kc,2.);}
  // la tête : le grand dard et ses quatre crochets
  vec3 T=C;vec2 da=arc(p,T+vec3(-.10,-.03,0.),T+vec3(.12,.34,0.),T+vec3(.66,.16,0.));float ddt=(da.x-.098*pow(1.-da.y,.8)*(1.+.04*sin(da.y*50.))-.002)*.88;if(ddt<gD)gI.x=da.y;pose(ddt,2.);
  float tt=ell(p-T-vec3(-.02,.0,0.),vec3(.17,.14,.15))-.015*(grain-.5);if(tt<gD){gM=1.;gI.x=smoothstep(.55,.75,fin)*.5;}gD=su(gD,tt,.05);
  for(int i=0;i<2;i++){float f=float(i);vec3 q=vec3(p.x,p.y,abs(p.z));vec2 m=arc(q,T+vec3(.02,-.05+.10*f,.09),T+vec3(.18,-.10+.16*f,.24+.04*f),T+vec3(.40,-.08+.12*f,.08));float c=(m.x-.036*(1.-m.y)-.002)*.9;if(c<gD)gI.x=m.y;pose(c,2.);vec3 e=q-T-vec3(.10,.045,.115);float o=length(e)-.020;pose(o,3.);}
  return max(gD,-p.y-.10)*.82;}` + COULEURS;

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
    vec3 m=u*.415+vec3(0.,.62*g+.06,0.);float pq=ell(p-m-u*.02,vec3(.075,.19,.115));pq=max(pq,-(ell(p-m+u*.045,vec3(.085,.20,.13))));if(pq<gD)gI.x=smoothstep(.5,.75,fin)*.7+.3*smoothstep(.10,.18,abs(p.y-m.y));pose(pq*.8-.004,1.);}
  return max(gD,-p.y-.10)*.82;}` + COULEURS;

const G = (nom, glsl, R, H, pas, tri, bas) => ({ nom, glsl, u: { uZero: 0 }, ent: ['uZero'], min: [-R, -.10, -R], max: [R, H, R], pas, tri, bas, ao: 3.2 });
export const ESSAIM = [() => G('ruche', COUVEE, 1.72, 1.86, .0105, 190000, 34000), () => G('aig', AIGUILLON, .82, 1.50, .0100, 26000, 6000), () => G('spo', SPORULEUR, .82, 1.36, .0100, 26000, 6000)];
