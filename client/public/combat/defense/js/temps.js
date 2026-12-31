// Le temps qu'il fait, peint par-dessus la scène : brouillard, pluie, sable. Il lit la profondeur de l'image : il passe devant, derrière et entre les choses.
import { BASE } from './sim.js';
import { OUVERT } from '../moteur/cinema-terrain.js';
const PLEIN = `#version 300 es
out vec2 vU;void main(){vec2 p=vec2(float((gl_VertexID<<1)&2),float(gl_VertexID&2));vU=p;gl_Position=vec4(p*2.-1.,0.,1.);}`;
const TEMPS_F = `#version 300 es
precision highp float;precision highp sampler2D;
in vec2 vU;${OUVERT}uniform sampler2D uProf,uBruit;uniform mat4 uInv;uniform vec3 uOeil,uAv,uSolC,uCielB,uCielH;uniform vec4 uK,uBase;uniform float uTps,uY,uPas,uRap;out vec4 o;
float br(vec2 q){return texture(uBruit,q).r;}
float h1(vec2 p){return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453);}
void main(){
  vec4 a=uInv*vec4(vU*2.-1.,1.,1.);vec3 d=normalize(a.xyz/a.w-uOeil);float t1=min(texture(uProf,vU).r/max(dot(d,uAv),.05),1400.);vec3 P=uOeil+d*t1;
  vec3 c=vec3(0.);float al=0.;float g=fract(52.98*fract(dot(gl_FragCoord.xy,vec2(.0671,.00584))));
  // l'eau : le sol brille, des flaques se forment au fond des tranchées, les gouttes piquent
  if(uK.y>.01){float cr=ouv(P.xz).r,e=smoothstep(-.78,-.90,cr)*smoothstep(.49,.60,br(P.xz*.10+.3)*.55+br(P.xz*.31)*.45)*smoothstep(.26,.12,P.y-uY-cr)*.8;
    float on=br(P.xz*.071+uTps*vec2(.004,.006))*.55+br(mat2(.8,.6,-.6,.8)*P.xz*.193-uTps*.012)*.45;vec3 eau=mix(vec3(.050,.043,.036),uCielB*.62+uCielH*.3,.30+.5*smoothstep(.45,.62,on));float ae=e*.86*uK.y;c=eau*ae;al=ae;
    float bas=1.-smoothstep(.5,1.4,abs(P.y-uY));for(int i=0;i<2;i++){vec2 q=P.xz*(2.6+float(i)*1.9)+float(i)*17.;vec2 id=floor(q);float ph=fract(uTps*(1.3+.4*float(i))+h1(id)),r=length(fract(q)-.5-(vec2(h1(id+3.),h1(id+7.))-.5)*.5);float an=smoothstep(.035,.0,abs(r-ph*.20))*(1.-ph)*step(.66,h1(id+11.));c+=(uCielB*.9+.12)*an*.30*bas*uK.y;}
    float som=.17*uK.y;c=c*(1.-som);al=al+som*(1.-al);
    // les filets de pluie
    for(int i=0;i<3;i++){float k=1.+float(i)*.7;vec2 q=vec2(vU.x*uRap,vU.y)*vec2(46.,5.5)*k;q.x+=q.y*.20;q.y+=uTps*(9.+3.*float(i));vec2 id=vec2(floor(q.x),0.);q.y+=h1(id+float(i)*9.)*40.;id.y=floor(q.y);float s=step(.72,h1(id+float(i)*31.)),x=abs(fract(q.x)-.5),y=fract(q.y);float f=s*smoothstep(.09,.0,x)*smoothstep(0.,.35,y)*smoothstep(1.,.75,y);c+=(uCielB+.22)*f*.20/k*uK.y;al+=f*.05*uK.y;}
  }
  // le brouillard et le sable : une nappe épaisse que l'on traverse du regard
  float br0=uK.x,sa=uK.z;if(br0+sa>.01){
    float H=sa>br0?5.5:3.0,y1=uY+H,y0=uY-.6;float ta=d.y<-.001?max(0.,(y1-uOeil.y)/d.y):0.,tb=t1;if(uOeil.y<y1)ta=0.;else if(d.y>=-.001)ta=1e5;float tm=min(tb,ta+46.);
    if(tm>ta){float n=uPas,dt=(tm-ta)/n,T=1.;vec3 col=mix(uCielB*.95+uSolC*.055,uCielB*.74+uSolC*.07,step(br0,sa));vec3 S=vec3(0.);
      for(float i=0.;i<n;i++){vec3 q=uOeil+d*(ta+(i+.30+g*.40)*dt);float r=length(q.xz-uBase.xy),hh=clamp((q.y-uY)/H,0.,1.);float D0;
        if(sa>br0){vec2 w=q.xz*vec2(.030,.085)-uTps*vec2(.30,.02);float a1=br(w+hh*.13),a2=br(q.xz*vec2(.09,.27)-uTps*vec2(.95,.03)+hh*.3);D0=smoothstep(.36,.72,a1*.62+a2*.38)*(1.-hh*.75)*sa*.30*mix(.22,1.,smoothstep(9.,21.,r))*uK.w;}
        else{vec2 w=q.xz*.034+uTps*vec2(.0055,.003);float a1=br(w+hh*.05),a2=br(q.xz*.115-uTps*vec2(.011,-.006)-hh*.10);D0=smoothstep(.34,.66,a1*.66+a2*.34+.02)*exp(-hh*2.1)*br0*.62*mix(.045,1.,smoothstep(uBase.z-1.6,uBase.z+3.2,r));}
        float ab=exp(-D0*dt);vec3 k=col*(.72+.42*hh+.20*br(q.xz*.21));S+=T*(1.-ab)*k;T*=ab;if(T<.03)break;}
      float A=1.-T;c=c*T+S;al=al*T+A;}
    if(sa>.01){for(int i=0;i<3;i++){float k=1.+float(i)*.8;vec2 q=vec2(vU.x*uRap,vU.y)*vec2(3.2,70.)*k;q.x-=uTps*(3.6+float(i)*1.3);q.x+=h1(vec2(floor(q.y),float(i)))*30.;vec2 id=floor(q);float f=step(.80,h1(id+float(i)*13.))*smoothstep(.5,.1,abs(fract(q.y)-.5))*smoothstep(0.,.5,fract(q.x))*smoothstep(1.,.6,fract(q.x));c+=uCielB*f*.15*sa/k;al+=f*.05*sa;}}
  }
  if(al<.002&&c.r<.002)discard;o=vec4(c,clamp(al,0.,1.));}`;
/** K : brouillard, pluie, sable, chacun de 0 à 1 ; il glisse vers ce qu'on lui demande. */
export class Temps {
  constructor(M, y0) { this.M = M; this.y0 = y0; this.K = [0, 0, 0, 0]; this.but = [0, 0, 0, 0]; M.compile('temps', PLEIN, TEMPS_F); M.apresTout = (VP, inv, S, D) => this.dessine(inv, S, D); }
  veut(ciel, vite) { this.but = [ciel === 'brouillard' ? 1 : 0, ciel === 'pluie' ? 1 : 0, ciel === 'tempete' ? 1 : 0, 0]; if (vite) this.K = [...this.but]; }
  pas(dt) { this.voile = (this.voile ?? 1) + ((this.perce ? .30 : 1) - (this.voile ?? 1)) * (this.perce ? 1 : 1 - Math.exp(-dt * .9)); const u = 1 - Math.exp(-dt * 1.6); this.K = this.K.map((k, i) => k + (this.but[i] - k) * u); this.pres = (this.pres ?? 1) + ((this.combat ? .62 : 1) - (this.pres ?? 1)) * u; }
  dessine(inv, S, D) {
    const K = [this.K[0] * (this.voile ?? 1), this.K[1], this.K[2] * (.5 + .5 * (this.voile ?? 1)), this.pres ?? 1];
    if (Math.max(this.K[0], this.K[1], this.K[2]) < .01) return; const M = this.M, C = S.cam, v = [0, 1, 2].map((i) => C.vise[i] - C.oeil[i]), l = Math.hypot(...v), L = S.ciel;
    M.plein('temps', { uProf: D.p, uBruit: M.bruit, uOuv: M.terrain.uOuv, uOuvR: M.terrain.uOuvR, uOuvL: M.terrain.uOuvL, uOuvLR: M.terrain.uOuvLR, uInv: inv, uOeil: C.oeil, uAv: v.map((x) => x / l), uSolC: L.solc, uCielB: L.bas, uCielH: L.haut, uK: K, uBase: [BASE.x, BASE.z, BASE.r + 5.6, 0], uTps: S.temps, uY: this.y0, uPas: [12, 10, 7, 5, 4][M.niveau] ?? 6, uRap: D.W / D.H });
  }
}
