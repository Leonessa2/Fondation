/* ================== rendu en volume (D1453, refait D1457) ==================
   Inséré dans replay.js par outils/replay-combat.mjs. Le sol est la vraie carte du lieu (rendu K421 des planètes, repris deux
   fois plus fin par outils/decor3d-replay.mjs) posée sur son vrai relief ; les unités, les explosions et la base sont des
   images calculées d'avance (outils/unites-replay.mjs, effets-replay.mjs, colonie-replay.mjs), posées dans la scène à chaque
   image. Si l'image traîne : moins de points, puis un sol figé, puis les mêmes images sans la carte graphique. `?points` force
   le dessin sans carte graphique. */
const GLSL_CAM=`
uniform vec4 uCam;uniform vec2 uCentre,uAng;uniform vec3 uOeil;
vec4 ecran(vec3 p){p-=uOeil;float zc=-p.y*uAng.y+p.z*uAng.x,yc=p.y*uAng.x+p.z*uAng.y;
  return vec4(uCentre.x*zc+uCam.x*p.x,uCentre.y*zc+uCam.y*yc,(zc*8.1-.6)/7.9,zc);}
const vec3 SOL=vec3(-.7137,.5065,.4835);
vec3 ton(vec3 c){c=c*(2.51*c+.03)/(c*(2.43*c+.59)+.14);return pow(clamp(c,0.,1.),vec3(1./2.2));}
float h1(vec2 p){p=fract(p*vec2(.1031,.1030));p+=dot(p,p.yx+33.33);return fract((p.x+p.y)*p.x);}
float bruit(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h1(i),h1(i+vec2(1,0)),f.x),mix(h1(i+vec2(0,1)),h1(i+vec2(1,1)),f.x),f.y);}
float fbm(vec2 p){p+=91.7;float a=.5,s=0.;for(int i=0;i<5;i++){s+=a*bruit(p);p=mat2(1.6,1.2,-1.2,1.6)*p+17.;a*=.5;}return s;}
`;
const GLSL={
cielV:`in vec2 a;void main(){gl_Position=vec4(a,.9999,1.);}`,
cielF:`uniform vec2 uPx;uniform float uHor,uTps,uPan;uniform vec3 uHaut,uBas,uSoleil,uAstre;out vec4 o;
void main(){vec2 p=gl_FragCoord.xy/uPx.y;float asp=uPx.x/uPx.y,y=max(0.,p.y-uHor);vec2 c=vec2(p.x-asp*.5+uPan,y);
  float g=exp(-pow((c.x+asp*.62)*.95,2.));vec3 col=mix(uBas*.52,uHaut*.62,1.-exp(-y*12.));
  col+=uSoleil*g*exp(-y*6.)*.55;
  // les étoiles percent en haut, là où le ciel est le plus sombre
  vec2 q=c*120.+400.,id=floor(q),f=fract(q)-.5;float r=h1(id);if(r>.965)col+=vec3(.8,.9,1.)*exp(-dot(f,f)*90.)*(r-.965)*18.*smoothstep(.10,.34,y);
  // la planète voisine, dans la lumière du jour
  vec2 a=c-vec2(asp*.235,.215);float R=.145,d=length(a)/R;if(d<1.){vec3 N=vec3(a/R,sqrt(1.-d*d));float l=smoothstep(-.12,.75,dot(N,normalize(vec3(-.80,.34,.42))));
    float b=fbm(vec2(N.y*6.+fbm(N.xy*3.+4.)*1.6,N.x*1.3+2.));vec3 t=mix(uAstre,vec3(.62,.58,.56),smoothstep(.3,.7,b))*(.75+.5*fbm(N.xy*9.));col=mix(col,col*.55+t*l*.40,smoothstep(1.,.985,d));}
  col+=uAstre*exp(-max(0.,d-1.)*22.)*.10*step(1.,d)*smoothstep(.6,-1.,a.x/R);
  // cirrus étirés, dorés du côté du soleil
  vec2 u=vec2(c.x*1.5,y*6.5)/(.35+y*1.4)+vec2(uTps*.006,0.);float n=fbm(u*vec2(1.,1.7)+fbm(u*.7)*1.4),k=smoothstep(.50,.86,n)*smoothstep(.0,.05,y)*(1.-smoothstep(.30,.55,y)*.6);
  col=mix(col,(uBas*.42+uSoleil*(.10+.55*g))*exp(-y*2.6)+uHaut*.35,k*.62);
  o=vec4(ton(col),1.);}`,
solV:`in vec2 a;uniform sampler2D uH;uniform vec4 uZone;uniform vec2 uLarge;out vec3 vP;
void main(){float z=mix(uLarge.y,3.55,pow(a.y,1.5)),zc=max(.25,(uOeil.y-.1)*uAng.y+(z-uOeil.z)*uAng.x);float x=clamp(uOeil.x+a.x*(uLarge.x*zc*1.22+.05),uZone.x+.02,uZone.x+uZone.z-.02);
  float y=textureLod(uH,(vec2(x,z)-uZone.xy)/uZone.zw,0.).r;vP=vec3(x,y,z);gl_Position=ecran(vP);}`,
solF:`in vec3 vP;uniform sampler2D uH,uPres,uLoin,uEau;uniform vec4 uZone,uZp;uniform vec3 uBas,uSoleil,uBase;uniform float uTps,uDetail;uniform vec4 uLum[8];uniform vec3 uLumC[8];out vec4 o;
float ht(vec2 p){return textureLod(uH,(p-uZone.xy)/uZone.zw,0.).r;}
void main(){vec2 p=vP.xz,t=(p-uZone.xy)/uZone.zw,q=(p-uZp.xy)/uZp.zw;vec2 b=min(q,1.-q);float w=smoothstep(0.,.035,min(b.x,b.y));
  vec3 a=texture(uLoin,vec2(t.x,1.-t.y)).rgb,pr=texture(uPres,clamp(vec2(q.x,1.-q.y),0.,1.)).rgb;a=mix(a,pr,w);a=pow(a,vec3(2.2));
  float e=.012,hx=ht(p-vec2(e,0))-ht(p+vec2(e,0)),hz=ht(p-vec2(0,e))-ht(p+vec2(0,e));vec3 N=normalize(vec3(hx,2.*e,hz));
  float loin=length(vP-uOeil),px=length(fwidth(p)),eau=smoothstep(.35,.7,texture(uEau,t).r);
  // au plus près, un grain de terre et de cailloux prend le relais de la carte
  if(uDetail>0.){float d1=clamp(1.5-px*230.,0.,1.)*(1.-eau),d2=clamp(1.4-px*620.,0.,1.)*(1.-eau);if(d1>0.){vec2 k=vec2(.0016,0.);float g0=fbm(p*95.),gx=fbm((p+k)*95.),gz=fbm((p+k.yx)*95.);float l=(gx-g0)*SOL.x+(gz-g0)*SOL.z;
      a*=1.-clamp(l*3.1,-.42,.42)*d1;a*=1.+(bruit(p*430.)-.5)*.34*d2;float c=smoothstep(.80,.90,bruit(p*160.+7.));a=mix(a,a*1.35+.012,c*.35*d1);}}
  float par=smoothstep(.80,.56,N.y)*(1.-eau);if(par>0.){float lo=abs(N.x)>abs(N.z)?p.y:p.x,s=vP.y*46.+fbm(vec2(lo*5.,vP.y*7.))*2.6,st=fbm(vec2(s,lo*3.)),fi=fbm(vec2(lo*46.,vP.y*13.+3.)),gr=fbm(vec2(lo*90.,vP.y*170.));
    vec3 m=mix(a,textureLod(uLoin,vec2(t.x,1.-t.y),4.).rgb,.55);m=mix(m,pow(textureLod(uLoin,vec2(t.x,1.-t.y),5.).rgb,vec3(2.2)),.75);vec3 r=m*(.42+1.05*st)*(.62+.75*fi)*(.70+.6*gr);r*=1.-.45*smoothstep(.40,.30,fi);a=mix(a,r,par*.85);}
  float gy=dot(a,vec3(.3,.59,.11));a=mix(vec3(gy),a,.80)*vec3(1.02,.98,1.);
  float nl=dot(N,SOL);a*=clamp(.72+.62*nl,.45,1.35);                          // le relief en volume reprend l'éclairage de la carte
  float nu=smoothstep(.36,.62,fbm(p*.62+vec2(uTps*.011,uTps*.004)));          // ombres de nuages qui passent
  vec3 c=a*mix(vec3(1.34,1.17,.98),vec3(.58,.66,.82),nu*.85);
  vec3 V=normalize(uOeil-vP);
  if(eau>0.){vec2 u=p*vec2(60.,95.);float w0=fbm(u+uTps*.35),w1=fbm(u*1.3-uTps*.28);vec3 Nw=normalize(vec3((w0-.47)*.5,1.,(w1-.47)*.5));float f=.03+.97*pow(1.-max(0.,dot(Nw,V)),5.);vec3 R=reflect(-V,Nw);
    c=mix(c,c*.72+uBas*f*.9+uSoleil*pow(max(0.,dot(R,SOL)),60.)*2.2*(1.-nu*.7),eau);}
  if(uBase.z>0.){float d=length((p-uBase.xy)*vec2(1.,1.04));c*=mix(1.,.30,smoothstep(uBase.z*1.10,uBase.z*.86,d));c*=mix(1.,.62,smoothstep(uBase.z*1.35,uBase.z*.9,length((p-uBase.xy-vec2(.10,-.07))*vec2(1.,1.04))));}
  for(int i=0;i<8;i++){if(uLum[i].w<=0.)continue;vec3 d=uLum[i].xyz-vP;float r=dot(d,d);c+=a*uLumC[i]*uLum[i].w*(.35+.65*max(0.,dot(N,normalize(d))))/(1.+r*190.);}
  float br=1.-exp(-pow(max(0.,loin-2.3)*.40,1.7));vec3 bc=uBas*.60+uSoleil*.26*smoothstep(1.5,-3.5,p.x);c=mix(c,bc,br*.86);
  o=vec4(ton(c),1.);}`,
// Les unités : une image posée debout dans la scène, son ombre comprise.
uniV:`in vec3 aP;in vec4 aU;in vec4 aE;in vec3 aC;out vec2 vU;out vec4 vE;out vec3 vC;out vec2 vL;uniform vec2 uPx;void main(){vU=aU.xy;vL=aU.zw;vE=aE;vC=aC;gl_Position=vec4(aP.x/uPx.x*2.-1.,1.-aP.y/uPx.y*2.,0.,1.);}`,
uniF:`in vec2 vU,vL;in vec4 vE;in vec3 vC;uniform sampler2D uT[8];out vec4 o;
vec4 lit(int i,vec2 u,vec2 x,vec2 y){if(i==0)return textureGrad(uT[0],u,x,y);if(i==1)return textureGrad(uT[1],u,x,y);if(i==2)return textureGrad(uT[2],u,x,y);if(i==3)return textureGrad(uT[3],u,x,y);
  if(i==4)return textureGrad(uT[4],u,x,y);if(i==5)return textureGrad(uT[5],u,x,y);if(i==6)return textureGrad(uT[6],u,x,y);return textureGrad(uT[7],u,x,y);}
void main(){int i=int(vE.x+.5);vec2 dx=dFdx(vU)*.8,dy=dFdy(vU)*.8;vec4 c=lit(i,vU,dx,dy);if(c.a<.004)discard;
  float ap=vE.y;if(ap<.995){float n=bruit(vL*46.),s=ap*1.25-.12-vL.y*.55-n*.35;if(s<0.)discard;c.rgb+=c.a*vC*exp(-s*22.)*1.6;}
  // un liseré à la couleur du camp, côté ciel
  float cl=max(c.r,max(c.g,c.b)),h=lit(i,vU-dy*2.6,dx,dy).a;float corps=smoothstep(.10,.22,cl/max(c.a,.01))*c.a;c.rgb+=vC*corps*smoothstep(.75,.15,h)*.34*vE.w;
  c.rgb+=c.rgb*vE.z*vec3(.75,.45,.22);o=c;}`,
baseF:`uniform vec2 uCentrePx;uniform float uRes,uEch,uTps;uniform vec4 uEtat;uniform vec3 uCoul;uniform sampler2D uA,uB,uD,uS;out vec4 o;
void main(){vec2 q=(vec2(gl_FragCoord.x,uRes-gl_FragCoord.y)-uCentrePx)*uEch,v=(q/.0119+vec2(117.,154.))/240.;
  if(v.x<0.||v.x>1.||v.y<0.||v.y>1.)discard;
  float s=uEtat.x,n=fbm(v*9.),k1=smoothstep(.97,.55,s+(n-.5)*.25),k2=smoothstep(.34,.02,s+(n-.5)*.16);
  vec4 c=mix(mix(texture(uA,v),texture(uB,v),k1),texture(uD,v),k2);
  c.rgb*=vec3(1.06,.97,.90);
  // Sa signalisation à la couleur du camp, et les foyers quand elle brûle.
  float sg=texture(uS,v).a*(1.-k2)*(s<.5?.55+.45*step(.3,h1(vec2(floor(uTps*9.),3.))):1.);c.rgb=mix(c.rgb,uCoul*1.5,sg*.75);
  float d=length(vec2(q.x,(q.y-.14)/.46)),feu=smoothstep(.60,.72,fbm(v*vec2(40.,19.)+vec2(0.,uTps*1.1)))*smoothstep(.75,.1,s)*step(d,.98)*c.a;
  c.rgb+=mix(vec3(1.,.20,.03),vec3(1.,.62,.22),feu)*feu*(.42+.20*sin(uTps*9.+v.x*70.));
  o=c*uEtat.y;}`,
};
/* La base du replay (D1455) : la colonie de la vue Surface, rendue sous l'angle du replay par outils/colonie-replay.mjs, et
   son bouclier v6, le même programme que là-bas. RB : le rayon de la colonie sur la scène. */
const RB=.47,BASE={};
if(REEL&&REEL.base)['neuve','attaquee','detruite','signal'].forEach(k=>{const i=BASE[k]=new Image();i.src='colonie_'+k+'.webp';});
/** Où tombe l'image de la colonie : son centre et la taille d'une de ses unités, en points d'écran. */
function cadreBase(){const p=proj(BC.x,H(BC.x,BC.z),BC.z),e=p[2]*RB;return{x:p[0],y:p[1]-.16*.891*e,e};}
/** Sans la carte graphique : la même image, sans fondu. */
function baseImage(ctx,v,appear){const i=BASE[v<=.08?'detruite':v<.75?'attaquee':'neuve'];if(!i||!i.complete||!i.naturalWidth)return;
  const c=cadreBase(),t=.0119*c.e;ctx.save();ctx.globalCompositeOperation='source-over';ctx.globalAlpha=appear;ctx.drawImage(i,c.x-117*t,c.y-154*t,240*t,240*t);ctx.restore();}
/** Les tourelles sont sur l'anneau de la colonie, du côté d'où vient l'ennemi. */
function placeTour(i,n){const a=Math.PI+(n>1?(i/(n-1)-.5)*2.5:0);return{x:BC.x+Math.cos(a)*RB*.86,z:BC.z+Math.sin(a)*RB*.86};}
/* Les lots (D1455, Preda : « il faut qu'une unité représente un lot d'unités ») : une unité du calcul est montrée par tout un
   groupe, qui se vide à mesure qu'elle perd sa santé. */
const LOT={gru:8,cra:5,beh:2,inf:6,tank:3},LARGE={gru:.21,cra:.23,beh:.21,inf:.12,tank:.22},MAXI=230;
/** Les planches : côté d'une case en unités du modèle, hauteur du sol dans la case, images de marche et de pose, orientations
 *  par camp, et taille d'une unité de modèle sur la scène. Mêmes chiffres que outils/unites-replay.mjs et .html. */
const PLANCHE={gru:{t:2.5,h:.62,m:8,p:5,l:4,e:.066,v:1.7},cra:{t:2.5,h:.58,m:8,p:5,l:4,e:.088,v:1.2},beh:{t:3.3,h:.74,m:8,p:5,l:4,e:.122,v:.8},tank:{t:3.1,h:.62,m:2,p:4,l:4,e:.092,v:6},inf:{t:1.9,h:.48,m:8,p:4,l:4,e:.062,v:1.3},
  aig:{t:2.4,h:.42,m:0,p:6,l:1,e:.066,v:0},spo:{t:2.4,h:.42,m:0,p:6,l:1,e:.066,v:0},ruche:{t:4.2,h:.80,m:0,p:1,l:1,e:.200,v:0}};
const PLIMG={},EFFET={},ORGANIQUE={gru:1,cra:1,beh:1,aig:1,spo:1,ruche:1};
const image=n=>{const i=new Image();i.src=n+'.webp';return i;},prete=i=>i&&i.complete&&i.naturalWidth>0;
if(REEL){REEL.unites.forEach(u=>{if(PLANCHE[u.type]&&!PLIMG[u.type])PLIMG[u.type]=image('unite_'+u.type);});['boum','acide','fumee','noire'].forEach(k=>EFFET[k]=image('effet_'+k));}
function lot(u){
  if(u.lot)return u.lot;let n=LOT[u.type]||1;if(n>1&&G&&G.U){if(!G.serre)G.serre=Math.min(1,MAXI/G.U.reduce((t,x)=>t+(x.deco?0:LOT[x.type]||1),0));n=Math.max(1,Math.round(n*G.serre));}
  const r=rng(31+u.i*17),R=LARGE[u.type]||0,L=[];
  for(let j=0;j<n;j++){const a=j*2.4+r()*.8+u.ph,d=n>1?R*Math.sqrt((j+.35)/n):0;L.push({x:Math.cos(a)*d*1.15,z:Math.sin(a)*d,ph:u.ph+r()*6,t:.86+r()*.28,r:r()});}
  return u.lot=L;}
const debout=(n,v)=>v<=0?0:Math.max(1,Math.ceil(n*v-1e-6));
/** Un membre du lot, encore debout, pour un tir. */
function membre(u,v,s){const L=lot(u),n=debout(L.length,v)||L.length;return L[Math.floor((s||0)*977)%n];}
/** La case de la planche pour un membre du lot : marche, pose (tir, souffle) ou corps à terre. */
function posture(u,q,mort,bouge,time){const P=PLANCHE[u.type],n=P.m+P.p+1,rg=P.l===1?0:(u.side==='A'?0:2)+(q.r>.5?1:0);let i=n-1;
  if(!mort){if(bouge&&P.m)i=Math.floor((time*P.v+q.ph)%1*P.m);else{const d=u.tirT?(time-u.tirT-q.r*.12)*1.9:9;i=P.m+(ORGANIQUE[u.type]?Math.floor((d>=0&&d<1?d+.05:time*.42+q.ph)%1*P.p):d>=0&&d<1?Math.floor(d*P.p):P.p-1);}}
  return{u0:i/n,u1:(i+1)/n,v0:rg/P.l,v1:(rg+1)/P.l};}
/** Les membres debout et à terre de toutes les unités, du fond vers l'avant. */
function figurants(items,hp,o){const L=[];
  items.forEach(it=>{const u=it.u,v=hp[it.i],P=PLANCHE[u.type];if(!P||u.air)return;const st=T[u.type].st,lt=lot(u),n=debout(lt.length,v),bouge=!st&&(o.appear<1||o.mv>0&&o.mv<1&&Math.abs(it.dx||0)>1e-4);
    lt.forEach((q,j)=>{const x=it.x+q.x,z=it.z+q.z,p=proj(x,H(x,z),z),e=p[2]*P.e*q.t*P.t;L.push({z,x,u,q,mort:j>=n,p,e,h:P.h/P.t,...posture(u,q,j>=n,bouge,o.time)});});});
  return L.sort((a,b)=>b.z-a.z);}
/** Sans la carte graphique : les mêmes images, posées une à une. */
function figurants2D(g,items,hp,o){g.globalCompositeOperation='source-over';g.globalAlpha=o.appear;figurants(items,hp,o).forEach(f=>{const i=PLIMG[f.u.type];if(!prete(i))return;const w=i.naturalWidth,h=i.naturalHeight;
    g.drawImage(i,f.u0*w,f.v0*h,(f.u1-f.u0)*w,(f.v1-f.v0)*h,f.p[0]-f.e/2,f.p[1]-f.e*(1-f.h),f.e,f.e);});g.globalAlpha=1;}

/* Le vrai relief du lieu (sol_<lieu>.bin) : une grille unique, lue aussi par le jeu pour poser les unités au sol. */
let RELIEF=null;const SOLS={};
const ZONE=[-6.6,-1.5,13.2,5.1],ZP=[-2.4,-.5,4.8,2.5],RX=1320,RZ=510,HAUTEUR=1.75;
function hRelief(x,z){const R=RELIEF,a=Math.min(RX-1.001,Math.max(0,(x-ZONE[0])/ZONE[2]*RX-.5)),b=Math.min(RZ-1.001,Math.max(0,(z-ZONE[1])/ZONE[3]*RZ-.5)),i=a|0,j=b|0,u=a-i,v=b-j,k=j*RX+i;
  return(R[k]*(1-u)+R[k+1]*u)*(1-v)+(R[k+RX]*(1-u)+R[k+RX+1]*u)*v;}
function chargerSol(id,plat){
  if(SOLS[id])return SOLS[id];const s=SOLS[id]={pres:image('sol_'+id+'_pres'),loin:image('sol_'+id+'_loin'),pret:false};
  fetch('sol_'+id+'.bin').then(r=>{if(!r.ok)throw Error(r.status);return r.arrayBuffer();}).then(b=>{const A=new Int16Array(b,0,528*204),B=new Int16Array(b,528*204*2,480*250);s.eau=new Uint8Array(b,(528*204+480*250)*2,528*204);
    const lire=(D,n,m,x,y)=>{x=Math.min(n-1.001,Math.max(0,x*n-.5));y=Math.min(m-1.001,Math.max(0,y*m-.5));const i=x|0,j=y|0,u=x-i,v=y-j,k=j*n+i;return((D[k]*(1-u)+D[k+1]*u)*(1-v)+(D[k+n]*(1-u)+D[k+n+1]*u)*v)/32000;};
    const R=new Float32Array(RX*RZ);for(let j=0;j<RZ;j++)for(let i=0;i<RX;i++){const x=ZONE[0]+ZONE[2]*(i+.5)/RX,z=ZONE[1]+ZONE[3]*(j+.5)/RZ;let y=lire(A,528,204,(i+.5)/RX,(j+.5)/RZ);
      const a=(x-ZP[0])/ZP[2],c=(z-ZP[1])/ZP[3],w=ss(0,.035,Math.min(a,1-a,c,1-c));if(w>0)y+=(lire(B,480,250,a,c)-y)*w;R[j*RX+i]=y;}
    // Le replat sous la base ou la ruche, raccordé en pente douce ; puis l'horizon, qui s'arrondit.
    if(plat){let m=0,n=0;const f=(i,j)=>{const x=ZONE[0]+ZONE[2]*(i+.5)/RX,z=ZONE[1]+ZONE[3]*(j+.5)/RZ;return Math.hypot(x-plat.x,z-plat.z);};
      for(let j=0;j<RZ;j++)for(let i=0;i<RX;i++)if(f(i,j)<plat.r){m+=R[j*RX+i];n++;}m/=n||1;for(let j=0;j<RZ;j++)for(let i=0;i<RX;i++){const w=1-ss(plat.r,plat.r*1.7,f(i,j));if(w>0)R[j*RX+i]+=(m-R[j*RX+i])*w;}}
    for(let j=0;j<RZ;j++){const z=ZONE[1]+ZONE[3]*(j+.5)/RZ,c=z>1.9?.17*(z-1.9)**2:0;for(let i=0;i<RX;i++)R[j*RX+i]=R[j*RX+i]*HAUTEUR-c;}
    s.relief=R;}).catch(e=>{s.echec=1;console.error('Replay : relief indisponible',e);});
  return s;}

let GL3=null;
/* Le bouclier v6 de la vue Surface (bouclier_rendu.html), repris par outils/replay-combat.mjs. */
const BOUCLIER=`__BOUCLIER__`;
// Ses 56 morceaux : la même spirale que là-bas.
const GRAINES=(()=>{const L=new Float32Array(192);let s=7;const r=()=>(s=s*16807%2147483647)/2147483647;for(let i=0;i<56;i++){const y=Math.min(.995,1-(i+.5)/56*1.1+(r()-.5)*.03),q=Math.sqrt(Math.max(0,1-y*y)),a=i*2.39996+(r()-.5)*.5;L.set([q*Math.cos(a),y,q*Math.sin(a)],i*3);}return L;})();
const HUIT=new Float32Array(32),HUITC=new Float32Array(24);
function rendu3D(){
  if(new URLSearchParams(location.search).has('points'))return null;
  const c=document.createElement('canvas');let g=null;
  try{g=c.getContext('webgl2',{alpha:true,premultipliedAlpha:true,antialias:true,failIfMajorPerformanceCaveat:true});}catch(e){}
  if(!g)return null;
  const prog=(v,f)=>{const p=g.createProgram();
    [[g.VERTEX_SHADER,v||GLSL.cielV],[g.FRAGMENT_SHADER,f]].forEach(([t,s])=>{const o=g.createShader(t);g.shaderSource(o,s===BOUCLIER?s:'#version 300 es\nprecision highp float;precision highp sampler2D;\n'+GLSL_CAM+s);g.compileShader(o);
      if(!g.getShaderParameter(o,g.COMPILE_STATUS))throw Error(g.getShaderInfoLog(o));g.attachShader(p,o);});
    [['a',0],['aP',0],['aU',1],['aE',2],['aC',3]].forEach(([n,i])=>g.bindAttribLocation(p,i,n));g.linkProgram(p);
    if(!g.getProgramParameter(p,g.LINK_STATUS))throw Error(g.getProgramInfoLog(p));
    const u={};for(let i=0,n=g.getProgramParameter(p,g.ACTIVE_UNIFORMS);i<n;i++){const x=g.getActiveUniform(p,i).name;u[x.replace('[0]','')]=g.getUniformLocation(p,x);}return{p,u};};
  const R={c,g,e:1,lent:0,vu:0,T:{}};
  try{R.ciel=prog(GLSL.cielV,GLSL.cielF);R.sol=prog(GLSL.solV,GLSL.solF);R.uni=prog(GLSL.uniV,GLSL.uniF);R.base=prog(GLSL.cielV,GLSL.baseF);R.bou=prog(null,BOUCLIER);}
  catch(e){console.error('Replay : rendu en volume indisponible',e);return null;}
  c.addEventListener('webglcontextlost',e=>{e.preventDefault();enPoints();});
  const vao=(d,ix,at,dyn)=>{const a=g.createVertexArray();g.bindVertexArray(a);const b=g.createBuffer();g.bindBuffer(g.ARRAY_BUFFER,b);g.bufferData(g.ARRAY_BUFFER,d,dyn?g.DYNAMIC_DRAW:g.STATIC_DRAW);
    let o=0;const t=at.reduce((x,y)=>x+y,0)*4;at.forEach((n,i)=>{g.enableVertexAttribArray(i);g.vertexAttribPointer(i,n,g.FLOAT,false,t,o);o+=n*4;});
    const i=g.createBuffer();g.bindBuffer(g.ELEMENT_ARRAY_BUFFER,i);g.bufferData(g.ELEMENT_ARRAY_BUFFER,ix,g.STATIC_DRAW);return{a,b,n:ix.length};};
  R.plein=vao(new Float32Array([-1,-1,3,-1,-1,3]),new Uint32Array([0,1,2]),[2]);
  {const nx=520,nz=460,v=new Float32Array((nx+1)*(nz+1)*2),x=new Uint32Array(nx*nz*6);let k=0;for(let j=0;j<=nz;j++)for(let i=0;i<=nx;i++){v[k++]=i/nx*2-1;v[k++]=j/nz;}
   k=0;for(let j=0;j<nz;j++)for(let i=0;i<nx;i++){const q=j*(nx+1)+i;x.set([q,q+1,q+nx+2,q,q+nx+2,q+nx+1],k);k+=6;}R.nappe=vao(v,x,[2]);}
  {const n=600,x=new Uint32Array(n*6);for(let i=0;i<n;i++)x.set([i*4,i*4+1,i*4+2,i*4,i*4+2,i*4+3],i*6);R.tas=new Float32Array(n*4*14);R.quads=vao(R.tas,x,[3,4,4,3],1);}
  const an=g.getExtension('EXT_texture_filter_anisotropic');
  R.tex=(src,premul)=>{const t=g.createTexture();g.bindTexture(g.TEXTURE_2D,t);g.pixelStorei(g.UNPACK_PREMULTIPLY_ALPHA_WEBGL,!!premul);g.texImage2D(g.TEXTURE_2D,0,g.RGBA8,g.RGBA,g.UNSIGNED_BYTE,src);g.pixelStorei(g.UNPACK_PREMULTIPLY_ALPHA_WEBGL,false);g.generateMipmap(g.TEXTURE_2D);
    [[g.TEXTURE_MIN_FILTER,g.LINEAR_MIPMAP_LINEAR],[g.TEXTURE_WRAP_S,g.CLAMP_TO_EDGE],[g.TEXTURE_WRAP_T,g.CLAMP_TO_EDGE]].forEach(([a,b])=>g.texParameteri(g.TEXTURE_2D,a,b));if(an&&!premul)g.texParameterf(g.TEXTURE_2D,an.TEXTURE_MAX_ANISOTROPY_EXT,8);return t;};
  R.grille=(w,h,d,relief)=>{const t=g.createTexture();g.bindTexture(g.TEXTURE_2D,t);g.pixelStorei(g.UNPACK_ALIGNMENT,1);if(relief)g.texImage2D(g.TEXTURE_2D,0,g.R16F,w,h,0,g.RED,g.FLOAT,d);else g.texImage2D(g.TEXTURE_2D,0,g.R8,w,h,0,g.RED,g.UNSIGNED_BYTE,d);
    [[g.TEXTURE_MIN_FILTER,g.LINEAR],[g.TEXTURE_MAG_FILTER,g.LINEAR],[g.TEXTURE_WRAP_S,g.CLAMP_TO_EDGE],[g.TEXTURE_WRAP_T,g.CLAMP_TO_EDGE]].forEach(([a,b])=>g.texParameteri(g.TEXTURE_2D,a,b));return t;};
  return R;
}
/** Plus de carte graphique, ou trop lente : le dernier sol figé reste, les images se posent sans elle. */
function enPoints(){if(!GL3)return;const f=GL3.fige;GL3=null;if(f)bg=f;else{RELIEF=null;if(G)bg=renderBG();}}
/** Tout est là ? Le replay attend ses décors et ses unités avant de commencer. */
function decorPret(){if(!REEL)return true;const t=performance.now();if(!decorPret.t)decorPret.t=t;const s=GL3&&SOLS[lieu.id];
  const ok=Object.values(PLIMG).concat(Object.values(EFFET),Object.values(BASE)).every(i=>i.complete)&&(!s||s.echec||s.relief&&s.pres.complete&&s.loin.complete);
  if(s&&s.relief&&prete(s.pres)&&prete(s.loin)&&!s.pret){s.pret=true;RELIEF=s.relief;}
  if(s&&!s.pret&&(s.echec||ok||t-decorPret.t>12000)){enPoints();return true;}
  return ok||t-decorPret.t>12000;}
/** La caméra : elle s'approche au début, respire pendant le combat, et se tend vers la base quand le bouclier cède. */
const CAM0={x:0,y:1.08,z:-1.20,a:.50};
function camera(time){if(!GL3||GL3.fige||GL3.figer||!RELIEF){Object.assign(CAM,CAM0);return;}
  const q=1-ss(-1.4,1.9,clock),c=G.tombe?Math.max(0,1-(time-G.tombe)/2.6)*ss(0,.35,time-G.tombe):0,f=finished?1:0;GL3.fin=(GL3.fin||0)+(f-(GL3.fin||0))*.012;
  CAM.x=.035*Math.sin(time*.19)-.42*q+.10*c+.05*GL3.fin;CAM.y=CAM0.y+.014*Math.sin(time*.23+1)-.26*q-.05*c;CAM.z=CAM0.z+.020*Math.sin(time*.15)+.30*q+.12*c+.06*GL3.fin;CAM.a=CAM0.a-.055*q-.01*c;}
function camera3D(P){const g=GL3.g,w=W+2*MARGE,h=Hc+2*MARGE;g.useProgram(P.p);g.uniform4f(P.u.uCam,2*F/w,2*F/h,0,0);g.uniform2f(P.u.uCentre,2*(CX+MARGE)/w-1,1-2*(CY+MARGE)/h);g.uniform2f(P.u.uAng,Math.cos(CAM.a),Math.sin(CAM.a));g.uniform3f(P.u.uOeil,CAM.x,CAM.y,CAM.z);}
function taille3D(e){const c=GL3.c,w=Math.round((W+2*MARGE)*e),h=Math.round((Hc+2*MARGE)*e);if(c.width!==w||c.height!==h){c.width=w;c.height=h;}GL3.g.viewport(0,0,w,h);}
/** Les ciels : haut, horizon, soleil, planète voisine. */
const CIELS={'teide-ete':[[.030,.095,.215],[.52,.40,.33],[1.35,.62,.20],[.42,.36,.34]],'teide-essaim':[[.045,.085,.19],[.50,.50,.60],[.95,.66,.50],[.40,.42,.52]],aliare:[[.085,.055,.115],[.66,.38,.26],[1.2,.56,.22],[.50,.30,.26]],celean:[[.020,.070,.150],[.34,.44,.52],[.85,.66,.46],[.34,.42,.46]]};
/** Le ciel et le sol. Une fois par image, ou une seule fois si la machine est trop lente. */
function sol3D(ctx,time){
  const w=W+2*MARGE,h=Hc+2*MARGE;if(!GL3||!RELIEF)return;if(GL3.fige){ctx.drawImage(GL3.fige,-MARGE,-MARGE,w,h);return;}
  const g=GL3.g,s=SOLS[lieu.id],C=CIELS[lieu.id]||CIELS['teide-ete'],S=G.S;if(!s.t)s.t=[GL3.grille(RX,RZ,s.relief,1),GL3.tex(s.pres),GL3.tex(s.loin),GL3.grille(528,204,s.eau)];
  taille3D(DPR*GL3.e);g.disable(g.BLEND);g.disable(g.SCISSOR_TEST);g.depthMask(true);g.clearColor(0,0,0,1);g.clear(g.COLOR_BUFFER_BIT|g.DEPTH_BUFFER_BIT);g.enable(g.DEPTH_TEST);g.depthFunc(g.LEQUAL);
  let P=GL3.sol,u=P.u;camera3D(P);g.uniform4fv(u.uZone,ZONE);g.uniform4fv(u.uZp,ZP);
  // le bord proche de la nappe : le pied de l'écran, un peu en deçà
  const pied=CAM.a+Math.atan((h-CY-MARGE)/F),zb=CAM.z+(CAM.y-.25)/Math.tan(Math.min(1.5,pied))-.10;g.uniform2f(u.uLarge,(W/2+MARGE)/F,Math.max(ZONE[1]+.02,zb));
  g.uniform3fv(u.uBas,C[1]);g.uniform3fv(u.uSoleil,C[2]);g.uniform3f(u.uBase,BC.x,BC.z,S.base?RB:0);g.uniform1f(u.uTps,time);g.uniform1f(u.uDetail,GL3.e>.6?1:0);
  HUIT.fill(0);parts.filter(q=>q.k==='f').slice(-8).forEach((q,i)=>{const a=1-q.t/q.life;HUIT.set([q.x,q.y+.05,q.z,a*a*(q.big?15:6)],i*4);HUITC.set(q.c==='acide'?[.35,1.,.15]:[1.,.50,.18],i*3);});g.uniform4fv(u.uLum,HUIT);g.uniform3fv(u.uLumC,HUITC);
  s.t.forEach((t,i)=>{g.activeTexture(g.TEXTURE0+i);g.bindTexture(g.TEXTURE_2D,t);g.uniform1i(u[['uH','uPres','uLoin','uEau'][i]],i);});
  g.bindVertexArray(GL3.nappe.a);g.drawElements(g.TRIANGLES,GL3.nappe.n,g.UNSIGNED_INT,0);
  P=GL3.ciel;u=P.u;g.useProgram(P.p);g.uniform2f(u.uPx,GL3.c.width,GL3.c.height);g.uniform1f(u.uHor,1-(proj(CAM.x,hRelief(0,2.9),2.9)[1]+MARGE)/h);g.uniform1f(u.uTps,time);g.uniform1f(u.uPan,CAM.x*.05);
  g.uniform3fv(u.uHaut,C[0]);g.uniform3fv(u.uBas,C[1]);g.uniform3fv(u.uSoleil,C[2]);g.uniform3fv(u.uAstre,C[3]);g.bindVertexArray(GL3.plein.a);g.drawElements(g.TRIANGLES,3,g.UNSIGNED_INT,0);
  if(GL3.figer){const f=document.createElement('canvas');f.width=GL3.c.width;f.height=GL3.c.height;f.getContext('2d').drawImage(GL3.c,0,0);GL3.fige=f;GL3.figer=0;}
  ctx.drawImage(GL3.c,-MARGE,-MARGE,w,h);
}
/** Les unités, la base et le bouclier de cette image. */
function objets3D(ctx,items,hp,o){
  if(!RELIEF)return;const g=GL3.g,S=G.S,{time,appear}=o,w=W+2*MARGE,h=Hc+2*MARGE;
  // Trop lent deux secondes durant : moins de points, puis le sol figé, puis sans la carte graphique. Un onglet au repos ne compte pas.
  const ici=performance.now()/1000,dt=ici-GL3.vu;GL3.vu=ici;if(dt<.25&&!window.__fixe){GL3.lent=dt>.040?GL3.lent+dt:Math.max(0,GL3.lent-dt*2);if(GL3.lent>2){GL3.lent=0;if(GL3.e>.55)GL3.e-=.25;else if(!GL3.fige)GL3.figer=1;else{enPoints();return;}}}
  taille3D(DPR*GL3.e);g.clearColor(0,0,0,0);g.clear(g.COLOR_BUFFER_BIT|g.DEPTH_BUFFER_BIT);
  const L=figurants(items,hp,o),derriere=S.base?L.findIndex(f=>f.z<BC.z+.12):0,k=derriere<0?L.length:derriere,types=Object.keys(PLIMG),T0=GL3.tas;let n=0;
  L.slice(0,600).forEach(f=>{const x0=f.p[0]+MARGE-f.e/2,y0=f.p[1]+MARGE-f.e*(1-f.h),x1=x0+f.e,y1=y0+f.e,c=sideCol(f.u.side).map(v=>v/255),e=[types.indexOf(f.u.type),appear,f.u.tirT&&time-f.u.tirT<.09&&!f.mort&&!ORGANIQUE[f.u.type]?1:0,f.mort?0:.9];
    [[x0,y0,f.u0,f.v0,0,1],[x1,y0,f.u1,f.v0,1,1],[x1,y1,f.u1,f.v1,1,0],[x0,y1,f.u0,f.v1,0,0]].forEach(q=>{T0.set([q[0],q[1],0,q[2],q[3],q[4],q[5],...e,...c],n);n+=14;});});
  const poser=(a,b)=>{if(b<=a)return;const P=GL3.uni,u=P.u;g.useProgram(P.p);g.disable(g.DEPTH_TEST);g.enable(g.BLEND);g.blendFunc(g.ONE,g.ONE_MINUS_SRC_ALPHA);g.uniform2f(u.uPx,w,h);
    const un=[];types.forEach((t,i)=>{if(!GL3.T[t]&&prete(PLIMG[t]))GL3.T[t]=GL3.tex(PLIMG[t],1);g.activeTexture(g.TEXTURE0+i);g.bindTexture(g.TEXTURE_2D,GL3.T[t]||null);});for(let i=0;i<8;i++)un.push(Math.min(i,types.length-1));g.uniform1iv(u.uT,un);
    g.bindVertexArray(GL3.quads.a);g.bindBuffer(g.ARRAY_BUFFER,GL3.quads.b);g.bufferSubData(g.ARRAY_BUFFER,0,T0,0,n);g.drawElements(g.TRIANGLES,(b-a)*6,g.UNSIGNED_INT,a*24);};
  const N=Math.min(600,L.length);poser(0,Math.min(N,k));if(S.base)base3D(hp,o,0);poser(Math.min(N,k),N);if(S.base)base3D(hp,o,1);
  ctx.globalCompositeOperation='source-over';ctx.drawImage(GL3.c,-MARGE,-MARGE,w,h);ctx.globalCompositeOperation='lighter';
}
/** La colonie et l'arrière de son bouclier (devant=0), puis l'avant du bouclier (devant=1), par-dessus les unités. */
function base3D(hp,o,devant){
  const g=GL3.g,{time,appear,dm,coups,tombe}=o,e=DPR*GL3.e,c=cadreBase(),b=G.U.find(u=>u.type==='bat'&&!u.deco),v=b?hp[b.i]:1,X=(c.x+MARGE)*e,Y=(c.y+MARGE)*e,E=c.e*e,HT=GL3.c.height;
  const plein=REEL.bouclier?Math.max(...REEL.bouclier,1e-6):1,q=tombe?(time-tombe)/1.5:-1,etat=dm>0?13:q>=0&&q<1?5:0;
  const bout=P=>{g.useProgram(P.p);g.disable(g.DEPTH_TEST);g.depthMask(false);g.enable(g.BLEND);g.blendFunc(g.ONE,g.ONE_MINUS_SRC_ALPHA);g.enable(g.SCISSOR_TEST);
    const l=1.5*E;g.scissor(Math.floor(X-l),Math.floor(HT-Y-l),Math.ceil(2*l),Math.ceil(2*l));g.bindVertexArray(GL3.plein.a);};
  const coque=face=>{if(!etat)return;const P=GL3.bou,u=P.u;bout(P);g.uniform2f(u.uRes,GL3.c.width,HT);g.uniform1f(u.uScale,1/E);g.uniform2f(u.uCenter,X,Y);g.uniform3fv(u.uSeed,GRAINES);g.uniform1i(u.uNS,56);g.uniform1i(u.uSS,e>=1.25||GL3.e<1?1:2);
    g.uniform1i(u.uEtat,etat);g.uniform1i(u.uFace,face);g.uniform1f(u.uFr,Math.floor(time*12));g.uniform1f(u.uPh,etat===5?.34+.66*q:time/2.7%1);g.uniform1f(u.uUsure,.9*(1-Math.min(1,dm/plein)));
    const T=new Float32Array(20).fill(-1),d=G.dernier||[-.7,.4,-.5];coups.slice(0,5).forEach((k,i)=>T.set([...k.n,Math.min(1,k.q)],i*4));if(coups.length)G.dernier=coups[0].n;g.uniform4fv(u.uTir,T);const l=Math.hypot(...d);g.uniform3f(u.IMP,d[0]/l,d[1]/l,d[2]/l);
    g.drawElements(g.TRIANGLES,3,g.UNSIGNED_INT,0);};
  if(devant)coque(1);else{coque(0);
    if(!GL3.im&&['neuve','attaquee','detruite','signal'].every(k=>BASE[k]&&BASE[k].complete&&BASE[k].naturalWidth)){g.pixelStorei(g.UNPACK_PREMULTIPLY_ALPHA_WEBGL,true);
      GL3.im=['neuve','attaquee','detruite','signal'].map(k=>{const t=g.createTexture();g.bindTexture(g.TEXTURE_2D,t);g.texImage2D(g.TEXTURE_2D,0,g.RGBA8,g.RGBA,g.UNSIGNED_BYTE,BASE[k]);g.generateMipmap(g.TEXTURE_2D);
        [[g.TEXTURE_MIN_FILTER,g.LINEAR_MIPMAP_LINEAR],[g.TEXTURE_WRAP_S,g.CLAMP_TO_EDGE],[g.TEXTURE_WRAP_T,g.CLAMP_TO_EDGE]].forEach(([a,z])=>g.texParameteri(g.TEXTURE_2D,a,z));return t;});g.pixelStorei(g.UNPACK_PREMULTIPLY_ALPHA_WEBGL,false);}
    if(GL3.im){const P=GL3.base,u=P.u;bout(P);g.uniform2f(u.uCentrePx,X,Y);g.uniform1f(u.uRes,HT);g.uniform1f(u.uEch,1/E);g.uniform1f(u.uTps,time);g.uniform4f(u.uEtat,v,appear,0,0);g.uniform3fv(u.uCoul,RGB.D.map(x=>x/255));
      GL3.im.forEach((t,i)=>{g.activeTexture(g.TEXTURE0+i);g.bindTexture(g.TEXTURE_2D,t);g.uniform1i(u[['uA','uB','uD','uS'][i]],i);});g.activeTexture(g.TEXTURE0);g.drawElements(g.TRIANGLES,3,g.UNSIGNED_INT,0);}}
  g.disable(g.SCISSOR_TEST);g.enable(g.DEPTH_TEST);g.depthMask(true);g.disable(g.BLEND);
}
/* Explosions et fumées : 64 images calculées en volume. */
function bouffee(g,k,u,x,y,r,a){const i=EFFET[k];if(!prete(i))return;const n=Math.min(63,u*64|0);g.globalCompositeOperation='source-over';g.globalAlpha=a;g.drawImage(i,(n&7)*160,(n>>3)*160,160,160,x-r,y-r,r*2,r*2);g.globalAlpha=1;g.globalCompositeOperation='lighter';}
/* Le voile de lumière du côté du soleil, et l'étalonnage de l'image. */
function etalonnage(g){const a=g.createLinearGradient(0,0,W*.75,Hc*.9);a.addColorStop(0,'rgba(255,196,120,.11)');a.addColorStop(.5,'rgba(255,170,90,.045)');a.addColorStop(1,'rgba(255,160,90,0)');g.globalCompositeOperation='screen';g.fillStyle=a;g.fillRect(-MARGE,-MARGE,W+2*MARGE,Hc+2*MARGE);
  const v=g.createRadialGradient(W*.5,Hc*.52,Math.min(W,Hc)*.45,W*.5,Hc*.52,Math.hypot(W,Hc)*.62);v.addColorStop(0,'rgba(8,10,20,0)');v.addColorStop(1,'rgba(8,10,20,.52)');g.globalCompositeOperation='source-over';g.fillStyle=v;g.fillRect(-MARGE,-MARGE,W+2*MARGE,Hc+2*MARGE);}
