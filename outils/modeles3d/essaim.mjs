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

/** La couvée. Devant : +x. */
const COUVEE = OUTILS + `
float ventre(vec3 p){vec3 q=p;q.x+=.05*sin(p.y*5.);float d=ell(q-vec3(-.02,.50,0.),vec3(.50,.58,.46));d=su(d,ell(q-vec3(-.40,.34,.30),vec3(.36,.38,.32)),.16);d=su(d,ell(q-vec3(-.34,.28,-.38),vec3(.38,.33,.30)),.16);d=su(d,ell(q-vec3(.30,.26,.36),vec3(.30,.30,.26)),.14);d=su(d,ell(q-vec3(.34,.24,-.34),vec3(.27,.27,.27)),.14);d=su(d,ell(q-vec3(-.10,.78,.02),vec3(.27,.26,.27)),.16);return d;}
float carte(vec3 p){gD=9.;gM=0.;gI=vec4(0.);float grain=fb(p*6.),fin=fb(p*15.+4.);
  // le corps : muscles en faisceaux, plis
  float v=ventre(p),socle=ell(p-vec3(0.,-.08,0.),vec3(1.02,.26,.98));float an=atan(p.z,p.x);
  float fais=.5+.5*sin(an*26.+p.y*7.+grain*9.);v-=.020*fais*smoothstep(.95,.35,p.y)+.050*(grain-.5)+.014*(fin-.5);
  float ch=su(v,socle-.05*(grain-.4),.22);ch=su(ch,racines(p,11.,.42,1.58,.150,1.),.13);ch=su(ch,racines(p,19.,.60,1.42,.062,2.),.07);
  // la gueule : fente verticale, gencives gonflées, gorge qui luit
  vec3 g=p-vec3(.50,.40,0.);g.z+=.03*sin(g.y*9.);float bouche=ell(g,vec3(.30,.33,.115)),gen=abs(ell(g-vec3(-.06,0.,0.),vec3(.27,.36,.165)))-.028;ch=su(ch,max(gen,-(g.x+.16)),.07);ch=ss(ch,bouche,.05);
  // terriers, au ras du sol : d'où sort la couvée
  float ter=9.;for(int i=uZero;i<5;i++){float f=float(i),a=i==0?.62:i==1?-.70:i==2?1.75:i==3?-1.9:3.0;vec3 u=vec3(cos(a),0.,sin(a)),c=u*(.80+.05*h1(f))+vec3(0.,.07,0.);vec3 q=p-c;q=vec3(dot(q,u),q.y,dot(q,vec3(-u.z,0.,u.x)));float e=ell(q,vec3(.24,.115+.03*h1(f+2.),.115+.03*h1(f+4.))),bo=abs(ell(q-vec3(.02,0.,0.),vec3(.18,.145,.150)))-.020;ch=su(ch,max(bo,-(q.x+.06)),.06);ch=ss(ch,e,.04);ter=min(ter,max(e-.012,q.x+.05));}
  // cheminées à spores : cols plissés, bords déchirés
  float chm=9.,trou=9.;for(int i=uZero;i<7;i++){float f=float(i),a=1.25+f*.63+h1(f)*.35,r=.20+.34*h1(f+4.);vec3 b=vec3(cos(a)*r-.10,.66+.12*h1(f+2.)-r*.50,sin(a)*r),t=b+vec3(cos(a)*(.12+r*.50),.46+.36*h1(f+6.)-r*.20,sin(a)*(.12+r*.50));vec3 ba=t-b;float h=clamp(dot(p-b,ba)/dot(ba,ba),0.,1.);vec3 c=b+ba*h;float ra=.082*(1.-.50*h)+.034*smoothstep(.76,1.,h)+.007*sin(h*38.);float dc=length(p-c),ep=.020+.016*fin;float col=max(abs(dc-ra)-ep*(1.-.4*h),dot(p-t,normalize(ba))-.03+.05*fb(vec3(an*3.+f,f,p.y*4.)));float ple=max(dc-ra,dot(p-t,normalize(ba)));if(h<.75)col=min(col,dc-ra);chm=min(chm,col);}
  ch=su(ch,chm,.055);
  // poches d'œufs, tenues par la chair
  float oe=9.;for(int i=uZero;i<34;i++){float f=float(i),gr=floor(f/6.),a=.95+gr*1.05+(h1(f)-.5)*.62,r=.62+.20*h1(f+3.)+.05*h1(gr),y=.10+.26*h1(f+5.)*(1.-.4*h1(gr+2.));if(abs(mod(a+3.14159,6.28318)-3.14159)<.42)continue;vec3 c=vec3(cos(a)*r,y,sin(a)*r);float R=.036+.040*h1(f+8.);oe=min(oe,ell(p-c,vec3(R,R*1.22,R)));}
  ch=su(ch,abs(oe-.012)-.004+.030*smoothstep(.35,.62,fb(p*9.+2.)),.035);
  pose(ch,0.);pose(oe,3.);float go=max(bouche+.055,ch-.004);if(p.x<.60&&bouche<.03)pose(max(ell(g,vec3(.36,.31,.108)),g.x+.02),3.);pose(ter,3.);
  // arceaux de carapace : des lames qui se recouvrent, crête dressée vers l'arrière
  for(int i=uZero;i<8;i++){float f=float(i),x=.40-f*.165,H=.86+.24*sin((f+.7)*.55)-.045*f,W=.60+.07*sin(f*1.3+.6)-.026*f;vec3 q=p-vec3(x,.04,0.);q.xy=ro(.16+.085*f)*q.xy;float e=length(vec2(q.y/H,q.z/W)),th=atan(q.y/H,abs(q.z)/W);float mi=min(H,W),dr=(e-1.)*mi*mix(1.,1.18,smoothstep(.4,1.4,th));
    float la=.120*smoothstep(-.06,.45,th)*(1.-.35*smoothstep(1.1,1.57,th))+.012,fes=.030*abs(sin(th*7.+f));float s=(q.x+la*.2)/la;float ep=.040*(1.-.55*s*s)*smoothstep(-.12,.2,th)+.010;float d=max(abs(dr-.045*s*step(0.,-s)*-1.*0.-.050*(-s*.5+.5)*smoothstep(.3,1.3,th))-ep,abs(q.x+la*.2)-la+fes);d=max(d,-q.y-.05);d-=.010;d+=.010*(fin-.5);if(d<gD){gI.x=clamp(smoothstep(.45,1.05,abs(s))*.9+smoothstep(.62,.80,fin)*.25,0.,1.);}pose(d*.80,1.);
    // épines de l'arceau
    for(int k=0;k<3;k++){float t=k==0?1.5708:k==1?1.02:.58;float sg=p.z<0.?-1.:1.;if(k==0)sg=1.;vec3 b=vec3(-la*.7,sin(t)*(H+.03),cos(t)*(W+.03)*(k==0?0.:1.));vec3 qq=vec3(q.x,q.y,k==0?q.z:abs(q.z));vec3 o=normalize(vec3(-.95,sin(t)*1.0,cos(t)*.9*(k==0?0.:1.)));float L=(k==0?.24:.17)*(1.-.10*f)*(.8+.4*h1(f+float(k)));float c1=cone(qq,b,b+o*L*.55,.034,.022),c2=cone(qq,b+o*L*.55,b+o*L+vec3(-.02,.05,0.),.022,.003);float c=min(c1,c2);if(c<gD)gI.x=clamp(dot(qq-b,o)/L,0.,1.);pose(c*.9,2.);}}
  // les défenses : elles sortent des racines et se referment sur le corps
  for(int i=uZero;i<9;i++){float f=float(i),a=(f+.5)/9.*6.28318+(h1(f+20.)-.5)*.30;if(i==0||i==8)a+=(i==0?.16:-.16);float R=.86+.10*h1(f+21.),Hh=.50+.72*h1(f+22.);vec3 u=vec3(cos(a),0.,sin(a)),A=u*R+vec3(0.,-.02,0.),B=u*(R+.26)+vec3(0.,Hh*.62,0.),C=u*(R-.20)+vec3(0.,Hh,0.)+vec3(-u.z,0.,u.x)*(h1(f+23.)-.5)*.30;vec2 d=arc(p,A,B,C);float r=(.052+.030*h1(f+24.))*pow(1.-d.y,.72)*(1.+.05*sin(d.y*60.))+.003,c=(d.x-r)*.9;
    float ga=(d.x-.115*(1.-smoothstep(.0,.34,d.y))-.004)*.9;if(d.y<.33&&ga<gD){gD=ga;gM=0.;}if(c<gD)gI.x=d.y;pose(c,2.);}
  // dents de la gueule
  for(int i=uZero;i<9;i++){float f=float(i),y=.17+f*.058,sg=p.z<0.?-1.:1.;float ou=.115*sqrt(max(0.,1.-pow((y-.40)/.33,2.)));vec3 A=vec3(.545-.10*pow((y-.40)/.3,2.),y,(ou+.030)),B=vec3(.60-.10*pow((y-.40)/.3,2.),y-.015,.012+.010*h1(f));float c=cone(vec3(p.x,p.y,abs(p.z)+.008*sg),A,B,.017,.002);if(c<gD)gI.x=.5+.5*clamp((A.z-abs(p.z))/ou,0.,1.);pose(c*.9,2.);}
  // tendons entre les défenses et le corps
  for(int i=uZero;i<9;i++){float f=float(i),a=(f+.5)/9.*6.28318;vec3 u=vec3(cos(a),0.,sin(a));vec2 d=arc(p,u*1.0+vec3(0.,.30+.12*h1(f),0.),u*.70+vec3(0.,.26,0.),u*.36+vec3(0.,.52+.16*h1(f+3.),0.));float c=d.x-.016-.012*abs(d.y*2.-1.);if(c<gD){gD=su(gD,c,.03);gM=0.;}}
  return max(gD,-p.y-.10)*.82;}` + COULEURS;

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
export const ESSAIM = [() => G('ruche', COUVEE, 1.70, 1.52, .0115, 150000, 30000), () => G('aig', AIGUILLON, .82, 1.50, .0100, 26000, 6000), () => G('spo', SPORULEUR, .82, 1.36, .0100, 26000, 6000)];
