// La peau des bêtes du sous-sol : facettes unies, arêtes usées, corne polie, chair qui laisse passer la lumière, yeux d'ambre.
import { F, COMMUN, CERCLE, SALLE } from './programmes.js';
/** Matières : 1 carapace, 2 chair, 3 corne, 4 lueur, 5 œil, 6 dedans sombre, 7 pierre, 8 cuir. uPeint : la carapace ; uCamp : la chair ou le cuir ; uTache : l'usure et l'ivoire. vG : la teinte peinte, l'ombre propre. vD.x : mort (positif) ou ardeur (négatif). */
export const BETE_F = F + COMMUN + CERCLE + SALLE + `in vec3 vP,vN,vL,vA;in vec2 vG;flat in vec3 vLN;flat in int vM;flat in vec4 vD;uniform vec3 uPeint,uCamp,uLueur,uTache;uniform vec4 uPointe;out vec4 o;
void main(){vec3 Vv=normalize(uOeil-vP),N=normalize(cross(dFdx(vP),dFdy(vP)));if(dot(N,Vv)<0.)N=-N;Ng=N;vec3 l=normalize(cross(dFdx(vL),dFdy(vL)));float nv=max(dot(N,Vv),0.),mo=max(vD.x,0.),ch=max(-vD.x,0.),vz=uPhare.w>0.?visi(vec2(vP.x+23.,3.-vP.y)):1.,h=fract(sin(dot(floor(l*4.+.5),vec3(12.9,78.2,37.7)))*4375.5);
  vec3 a=vec3(0.),S=vec3(0.),e=vec3(0.);float R=.72,O=.24+.76*vG.y,t=vG.x,us=vA.y,fr=pow(1.-nv,5.),re=0.,mi=0.;
  /* la carapace : sombre à l'attache, plus vive vers la pointe ; son arête est usée, un vernis la couvre */
  if(vM==1){a=uPeint*mix(.55,1.45,t)*(.82+.32*h);a=mix(a,uTache,smoothstep(.55,1.,us)*(.45+.40*h));R=.34;re=.09+.9*fr;}
  /* la chair : pâle, humide ; là où elle est mince, la lumière la traverse, et la gorge rougeoie avant le souffle */
  else if(vM==2){a=uCamp*mix(.72,1.18,t)*(.88+.22*h);mi=.25+.75*t;S=a*vec3(1.1,.55,.42)*.55*mi;R=.46;re=.03+.45*fr;e=uLueur*ch*t*t*t*(.75+.45*h)*(.86+.14*sin(uTps*9.+vL.x*7.));}
  /* la corne : ivoire à la base, noire au bout */
  else if(vM==3){a=mix(uTache*1.02,vec3(.050,.038,.036),smoothstep(.22,.88,t))*(.86+.26*h);R=.26;re=.14+.84*fr;}
  else if(vM==4){a=uLueur*.10;e=uLueur*(.35+.15*sin(uTps*2.3+vD.y*9.)+1.6*ch)*(1.-mo);R=.3;}
  else if(vM==5){a=vec3(.02);R=.16;re=.25+.75*fr;e=uLueur*(.30+.80*nv*nv+.9*ch)*(1.-mo);}
  /* la pierre du dos : les mêmes tons que la paroi, et la poussière sur le dessus */
  else if(vM==7){a=(t<.42?vec3(.100,.100,.122):t<.60?vec3(.330,.165,.080):vec3(.190,.170,.175))*(.74+.52*h);a=mix(a,a*1.35+vec3(.060,.055,.056),smoothstep(.45,.95,N.y)*.75);a=mix(a,uTache*.8,us*.6);R=.86;re=.02;e=vec3(2.1,.46,.06)*ch*ch*step(.42,t)*step(t,.60)*(.65+.35*sin(uTps*8.+h*20.));}
  /* le cuir : sombre et plissé ; entre les dalles, une braise qui monte avec la colère */
  else if(vM==8){a=uCamp*(.80+.42*h);S=a*.18;R=.66;re=.02+.30*fr;e=vec3(1.9,.40,.05)*ch*ch*smoothstep(.35,.95,t)*step(.35,h)*(.8+.2*sin(uTps*7.+h*30.));}
  else{a=vec3(.105,.022,.026);S=vec3(.10,.02,.015)*.3;re=.10*fr;e=uLueur*.22*ch;}
  a*=1.-.35*mo;S*=1.-mo;/* brûlée par la lave : elle noircit, des braises courent dessus puis s'éteignent */float cu=floor(vD.w)*.01,br=fract(vD.w);a=mix(a,vec3(.034,.030,.029)*(.85+.3*h),.93*cu);S*=1.-cu;e=e*(1.-.8*cu)+vec3(1.5,.26,.03)*br*smoothstep(.90,.98,h)*(.15+.85*pow(.5+.5*sin(uTps*3.1+h*61.),2.));
  vec3 L=lux(vP.xy),c=eclaire(vP,N,Vv,a,R,0.,O,S)+L*salle(reflect(-Vv,N))*re*O*(1.-.8*max(cu,mo))+a*O*vec3(.055,.060,.080)+vec3(.55,.75,1.)*L*pow(1.-nv,3.)*.16*O;
  /* le phare du mécha passe à travers ce qui est mince */
  if(mi>0.&&uPhC.r>0.){vec3 v=uPh.xyz-vP;float q=dot(v,v),k=smoothstep(uPhD.w,mix(uPhD.w,1.,.42),dot(-v/sqrt(q),uPhD.xyz));c+=uPhC*uCamp*vec3(1.15,.45,.28)*mi*k*max(0.,1.-q/(uPh.w*uPh.w))/(1.+q*.09)*.055*(1.-cu)*(1.-mo);}
  /* dans le faisceau, la bête garde ses couleurs : l'éclat ne va jamais jusqu'au blanc */
  {float m=max(c.r,max(c.g,c.b));c*=m>.75?(.75+(m-.75)/(1.+(m-.75)*1.1))/m:1.;}
  float bo=pow(1.-nv,2.5);{/* une balle éclaire toute la bête, un instant ; la foreuse ne chauffe que ce qu'elle mord */float bal=smoothstep(.66,1.,vD.z);vec3 v=vP-uPointe.xyz;float q=dot(v,v),pl=vD.z*step(q,2.5)*exp(-q*3.4);c+=vec3(2.6,1.15,.42)*bal*(.10+1.1*bo+.5*a)+vec3(4.2,1.15,.22)*pl*(.35+.65*step(.45,h));c*=1.-.35*vD.z*exp(-q*1.1)*(1.-pl);}
  c=c*vz+(a*vec3(.055,.085,.140)*(.35+.65*max(N.y,0.)+.3*h)*O+vec3(.016,.027,.048)*bo*(.4+.6*max(N.y,0.)))*(1.-vz)*(1.-.5*mo);o=vec4(c+e*mix(.34,1.,vz),1.);}`;
