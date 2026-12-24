// La peau des bêtes du sous-sol : facettes unies, bords usés, corne polie, yeux d'ambre.
import { F, COMMUN, CERCLE, SALLE } from './programmes.js';
/** Matières : 1 carapace, 2 chair, 3 corne, 4 lueur, 5 œil, 6 dedans sombre. uPeint : la carapace ; uCamp : la chair. */
export const BETE_F = F + COMMUN + CERCLE + SALLE + `in vec3 vP,vN,vL,vA;flat in vec3 vLN;flat in int vM;flat in vec4 vD;uniform vec3 uPeint,uCamp,uLueur,uTache;uniform vec4 uPointe;out vec4 o;
void main(){vec3 Vv=normalize(uOeil-vP),N=normalize(cross(dFdx(vP),dFdy(vP)));if(dot(N,Vv)<0.)N=-N;Ng=N;vec3 l=normalize(cross(dFdx(vL),dFdy(vL)));float nv=max(dot(N,Vv),0.),mo=vD.x,vz=uPhare.w>0.?visi(vec2(vP.x+23.,3.-vP.y)):1.,h=fract(sin(dot(floor(l*4.+.5),vec3(12.9,78.2,37.7)))*4375.5);
  vec3 a=vec3(0.),S=vec3(0.),e=vec3(0.);float R=.72,O=.55+.45*vA.x;
  float fr=pow(1.-nv,5.),re=0.;/* la cuirasse : chaque facette a son ton, le bord des plaques est usé, un vernis pâle la couvre */
  if(vM==1){a=uPeint*(.80+.36*h)*(h>.84?.70:1.)*mix(vec3(.22,.21,.27),vec3(1.),smoothstep(-.04,.25,vL.y))*(.74+.26*smoothstep(-.5,.5,N.y));a=mix(a,uTache,vA.y*(.55+.35*h));R=.42;re=.10+.9*fr;}
  else if(vM==2){a=uCamp*(.90+.20*h);S=uCamp*vec3(.9,.5,.4)*.5;}
  else if(vM==3){a=mix(uTache,vec3(.060,.046,.044),smoothstep(.10,.55,length(vL)))*(.88+.24*h);R=.26;re=.16+.84*fr;}
  else if(vM==4){a=uLueur*.10;e=uLueur*(.85+.25*sin(uTps*2.3+vD.y*9.))*(1.-mo);R=.3;}
  else if(vM==5){a=vec3(.02);R=.20;e=uLueur*(.35+.75*pow(nv,2.))*(1.-mo);}
  else{a=vec3(.120,.030,.035);S=vec3(.12,.03,.02)*.3;}
  a*=1.-.35*mo;S*=1.-mo;/* brûlée par la lave : elle noircit, des braises courent dessus puis s'éteignent */float cu=floor(vD.w)*.01,br=fract(vD.w);a=mix(a,vec3(.034,.030,.029)*(.85+.3*h),.93*cu);S*=1.-cu;e=e*(1.-.8*cu)+vec3(1.5,.26,.03)*br*smoothstep(.90,.98,h)*(.15+.85*pow(.5+.5*sin(uTps*3.1+h*61.),2.));vec3 c=eclaire(vP,N,Vv,a,R,0.,O,S)+lux(vP.xy)*salle(reflect(-Vv,N))*re*O*(1.-.8*max(cu,mo))+a*O*vec3(.055,.060,.080)+vec3(.55,.75,1.)*lux(vP.xy)*pow(1.-nv,3.)*.10*O;float bo=pow(1.-nv,2.5);{/* une balle éclaire toute la bête, un instant ; la foreuse ne chauffe que ce qu'elle mord */float bal=smoothstep(.66,1.,vD.z);vec3 v=vP-uPointe.xyz;float q=dot(v,v),pl=vD.z*step(q,2.5)*exp(-q*3.4);c+=vec3(2.6,1.15,.42)*bal*(.10+1.1*bo+.5*a)+vec3(4.2,1.15,.22)*pl*(.35+.65*step(.45,h));c*=1.-.35*vD.z*exp(-q*1.1)*(1.-pl);}c=c*vz+(a*vec3(.050,.075,.125)*(.35+.65*max(N.y,0.)+.3*h)+vec3(.012,.020,.036)*bo*(.4+.6*max(N.y,0.)))*(1.-vz)*(1.-.5*mo);o=vec4(c+e*mix(.30,1.,vz),1.);}`;
