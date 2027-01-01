// Les repères de pose, dessinés juste au-dessus du sol : les tuiles où la pièce peut aller, son contour, et la portée d'une tourelle. Rien n'y coule, rien n'y brûle.
import { SOL_V } from '../moteur/cinema-programmes.js';
import { BASE, DZ, GX, NB, P, RAYON } from './terrain.js';
const F = `#version 300 es
precision highp float;precision highp sampler2D;
in vec3 vP,vN,vB,vNb;in float vH,vR;uniform sampler2D uCases;uniform float uForce,uTps;uniform vec4 uRond;uniform float uLim;uniform vec3 uOeil;out vec4 o;
float et(ivec2 h){ivec2 k=h+${RAYON};return min(k.x,k.y)<0||max(k.x,k.y)>=${GX}?0.:floor(texelFetch(uCases,k,0).r*255./50.+.5);}
const vec2 D[6]=vec2[6](vec2(1.,0.),vec2(.5,.8660254),vec2(-.5,.8660254),vec2(-1.,0.),vec2(-.5,-.8660254),vec2(.5,-.8660254));float dh(ivec2 h){return float(max(max(abs(h.x),abs(h.y)),abs(h.x+h.y)));}
const ivec2 A[6]=ivec2[6](ivec2(1,0),ivec2(0,1),ivec2(-1,1),ivec2(-1,0),ivec2(0,-1),ivec2(1,-1));
void main(){vec2 q=vP.xz;vec3 k=vec3(0.);float a=0.;
  if(uForce>.01){float zr=(q.y-${BASE.z.toFixed(1)})/${DZ.toFixed(5)},xq=(q.x-${BASE.x.toFixed(1)})/${P.toFixed(3)}-zr*.5;vec3 w=vec3(xq,zr,-xq-zr),ro=floor(w+.5),de=abs(ro-w);if(de.x>de.y&&de.x>de.z)ro.x=-ro.y-ro.z;else if(de.y>de.z)ro.y=-ro.x-ro.z;ivec2 h=ivec2(ro.xy);vec2 l=q-vec2(${BASE.x.toFixed(1)}+${P.toFixed(3)}*(ro.x+ro.y*.5),${BASE.z.toFixed(1)}+${DZ.toFixed(5)}*ro.y);
    float s=et(h),e=9.,px=fwidth(q.x)+fwidth(q.y),b=9.,di=dh(h),li=9.,lf=0.;for(int i=0;i<6;i++){float d=${(P / 2).toFixed(4)}-dot(l,D[i]);e=min(e,d);if(s>=2.&&d<.4&&et(h+A[i])!=s)b=min(b,d);if(uLim>0.&&di>1.&&di<=uLim&&mod(di,4.)<.5&&dh(h+A[i])>di&&d<li){li=d;lf=di>uLim-.5?1.:.35;}}
    if(uLim>0.){float w=.06+px*.6,t=smoothstep(w+px,w,li);k+=vec3(.45,1.35,1.95)*t*lf;a+=t*.5*lf;if(di>uLim)a+=.34;}
    if(s==1.){float an=abs(fract(atan(l.y,l.x)*.9549297-.5+1.)-.5),w1=.035+px*.5,t=smoothstep(w1+px*.6,w1,abs(e-.17))*step(.30,an);k+=vec3(.55,.95,1.25)*t*.85+vec3(.10,.22,.30)*.12*step(.17,e);a+=t*.5+.03*step(.17,e);}
    if(s>=2.){float w2=.05+px*.4,t=smoothstep(w2+px,w2,abs(b-.07));vec3 co=s==2.?vec3(.35,1.35,2.0):s==3.?vec3(2.2,.40,.22):vec3(1.25,.95,.45);if(s==4.){t*=.42*step(.42,fract(atan(l.y,l.x)*2.8648));}else if(s==5.){co=vec3(1.9,.92,.18);t*=.30+.45*step(.5,fract(atan(l.y,l.x)*1.9099-uTps*.7));}k+=co*(t*1.15+(s==4.?.015:.045));a+=t*.6+(s==4.?.03:.08);}
  }
  if(uRond.z>0.){float r=length(q-uRond.xy),an=atan(q.y-uRond.y,q.x-uRond.x),e=1.-smoothstep(.0,.06,abs(r-uRond.z)),ti=.6+.4*step(.5,fract(an*14.-uTps*.25)),dd=step(r,uRond.z)*(.028+.06*smoothstep(uRond.z-1.6,uRond.z,r));k+=vec3(.30,1.45,2.2)*(e*.85*ti+dd);a+=e*.35+dd*.8;if(uRond.w>0.)k+=vec3(1.5,.55,.25)*(1.-smoothstep(0.,.05,abs(r-uRond.w)))*.6;}
  k*=mix(1.,uForce,step(uRond.z,0.));a*=mix(1.,uForce,step(uRond.z,0.));if(a+k.r+k.g+k.b<.004)discard;float br=exp(-max(0.,length(vP-uOeil)-30.)*.010);o=vec4(k*br,clamp(a,0.,.8)*br);}`;
export class Repere {
  constructor(M) { this.M = M; M.compile('repere', SOL_V, F); const g = M.g; this.C = new Uint8Array(NB * 4); this.t = M.texture(GX, GX, g.RGBA8, g.RGBA, g.UNSIGNED_BYTE, this.C); g.bindTexture(g.TEXTURE_2D, this.t); for (const p of [g.TEXTURE_MIN_FILTER, g.TEXTURE_MAG_FILTER]) g.texParameteri(g.TEXTURE_2D, p, g.NEAREST); if (M.lie) M.lie = []; this.force = 0; this.veut = 0; this.rond = [0, 0, 0, 0]; this.lim = 0; M.apresSol = (VP, S) => this.dessine(VP, S); }
  /** E : l'état de chaque dalle : 0 rien, 1 la pièce peut y aller, 2 la pièce tenue, 3 elle ne va pas là, 4 une tuile prévue, qui attend ; 5 une tuile qu'un Robx creuse. */
  cases(E) { let n = 0; for (let c = 0; c < NB; c++) { const v = E[c] * 50; if (this.C[c * 4] !== v) { this.C[c * 4] = v; n = 1; } } if (!n) return; const M = this.M, g = M.g; if (M.lie) M.lie = []; g.bindTexture(g.TEXTURE_2D, this.t); g.texSubImage2D(g.TEXTURE_2D, 0, 0, 0, GX, GX, g.RGBA, g.UNSIGNED_BYTE, this.C); }
  pas(dt) { this.force += (this.veut - this.force) * (1 - Math.exp(-dt * 9)); }
  dessine(VP, S) { if (this.force < .01 && !this.rond[2]) return; const M = this.M, g = M.g; M.use('repere', { uVP: VP, uCases: this.t, uForce: this.force, uTps: S.temps, uRond: this.rond, uLim: this.lim, uCrat: M.cra.t, uTraceR: M.trc.R, uTourne: 0 }); g.enable(g.BLEND); g.blendFunc(g.ONE, g.ONE_MINUS_SRC_ALPHA); g.depthMask(false); g.depthFunc(g.LEQUAL); g.enable(g.POLYGON_OFFSET_FILL); g.polygonOffset(-1, -1); M.dessineSol(0); g.disable(g.POLYGON_OFFSET_FILL); g.depthFunc(g.LESS); g.depthMask(true); g.disable(g.BLEND); }
}
