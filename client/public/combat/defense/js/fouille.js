// Ce qui est creusé, peint par la carte graphique dans une image qui suit la caméra : une fenêtre fine autour de ce que l'on regarde, et une image de tout le pays pour le lointain.
// Le même profil existe en calcul (creuse), pour que les troupes et les socles touchent le fond. Les deux doivent rester identiques.
import { ANNEAU, BASE, DIR, DOUVE, FOND, HAUT, RAMPES, MUR, NB, P as PAS, ROUTE, RP, cel, hexa, loin, mil, milieu, voisine } from './terrain.js';
import { PAYS } from './pays.js';
const br = (x, z) => Math.sin(x * 2.3 + z * 1.7 + Math.sin(z * 1.1) * 1.4) * .45 + Math.sin(x * 4.9 - z * 3.7 + 1.7 + Math.sin(x * 1.9 + z) * 1.8) * .35 + Math.sin(x * 9.1 + z * 7.3 + Math.sin(z * 3.3 - x * 2.1) * 2.2) * .2, lis = (a, b, v) => { const t = Math.min(1, Math.max(0, (v - a) / (b - a))); return t * t * (3 - 2 * t); }, pente = (a, b, v) => { const t = Math.min(1, Math.max(0, (v - a) / (b - a))); return t * .6 + t * t * (3 - 2 * t) * .4; };
const H2 = PAS / 2, RAMPE = 1.75, f_ = (v) => { const s = String(+v.toFixed(6)); return s.includes('.') ? s : s + '.'; };
/** Le terre-plein : l'anneau de route autour de la colonie, au niveau du sol, et les six rampes qui descendent dans les tranchées. */
const socle = (x, z) => {
  const n = br(x, z), X = x - BASE.x, Z = z - BASE.z, h = hexa(X, Z), g = n * .05, r = 1 - lis(ROUTE - .20, ROUTE - .02, ROUTE - Math.min(DOUVE.A - h, Math.hypot(X, Z) - DOUVE.de) + g); let R = HAUT * (1 - lis(g, MUR + .05 + TALUS * HAUT / FOND + g, h - DOUVE.A)) - .02 * r;
  for (const [a, b] of DIR) { const t = X * a + Z * b; if (t < RAMPES.t0 - .8 || t > RAMPES.fin) continue; const k = -(HAUT - (HAUT + FOND) * pente(RAMPES.t0, RAMPES.t1, t)) / FOND, C = coupe(Math.abs(X * b - Z * a), n, k, 1); if (t > 9.8 || (k < 0 ? C > R : C < R)) R = C; } return R;
};
/** Une tuile que l'on creuse s'ouvre d'un bout à l'autre : fr dit par quel côté (1 à 6) on y entre, P où en est le front de taille. Au-delà, elle n'est que tracée. */
import { COURSE, TRACE } from './leger.js'; export { COURSE, TRACE };
/** À quelle profondeur une tuile s'ouvre sur son côté s. */
const bord = (T, P, c, s) => { const q = T.d[c], p = P[c]; return !q.fr || p >= 1 ? p : s === q.fr - 1 ? Math.max(TRACE, Math.min(1, p * 8)) : TRACE + (1 - TRACE) * lis(.86, 1, p); };
/** De combien un talus s'étale en plus d'une paroi. */
const TALUS = .55;
/** La hauteur creusée au point (x, z). Une tranchée aux parois raides ; elle remonte en rampe là où elle débouche. */
export function creuse(T, P, x, z) {
  const c = cel(x, z); if (c < 0) return 0; if (ANNEAU[c] <= 3) return socle(x, z);
  const q = T.d[c], p = P[c]; if (!q || p <= 0) { if (T.b[c]) return 0; let R = 0, X, Z, n; for (let s = 0; s < 6; s++) { const v = voisine(c, s), w = v >= 0 ? T.d[v] : null; if (!w || !((w.m >> ((s + 3) % 6)) & 1)) continue; if (X === undefined) { [X, Z] = mil(c); n = br(x, z); } const e = H2 - (x - X) * DIR[s][0] - (z - Z) * DIR[s][1]; if (e > RAMPE + .1) continue; R = Math.min(R, coupe(Math.abs((x - X) * DIR[s][1] - (z - Z) * DIR[s][0]), n, bord(T, P, v, (s + 3) % 6) * pente(RAMPE, 0, e + n * .06), bord(T, P, v, (s + 3) % 6))); } return R; }
  const n = br(x, z), [mx, mz] = mil(c), u = x - mx, v = z - mz; if (!q.m) { const g = n * .028, bk = q.o === 'bunker', d = q.o !== 'depot' ? Math.hypot(u, v) - (bk ? .66 : .92) : Math.max(Math.abs(v) - 1.10, Math.abs(u) - 1.36); return -(bk ? .20 : q.o !== 'depot' ? .30 : .46) * (1 - lis(g, .24 + g, d)) * p; }
  const fr = q.fr && p < 1, p1 = fr ? 1 : p; let k = p1; for (let s = 0; s < 6; s++) { if (!((q.m >> s) & 1)) continue; const e = H2 - u * DIR[s][0] - v * DIR[s][1], w = voisine(c, s); if (w >= 0 && T.d[w]) { const o = Math.min(bord(T, P, c, s), bord(T, P, w, (s + 3) % 6)); k = Math.min(k, o + (p1 - o) * lis(0, 1.4, e)); } else if (w < 0) k = Math.min(k, p1 * pente(-.05, 1.45, e)); } if (!fr) return coupe(loin(q.m, u, v), n, k, p);
  const E = DIR[q.fr - 1], r = Math.hypot(u - E[0] * H2, v - E[1] * H2) + n * .10, t = p * COURSE, a = 1 - lis(t - .18, t + .30, r), b = Math.min(k, TRACE); return coupe(loin(q.m, u, v), n, b + (k - b) * a, TRACE + (1 - TRACE) * a);
}
const coupe = (d, n, k, p) => { const g = n * .05, f = 1 - lis(ROUTE + g, ROUTE + MUR + .05 + g + TALUS * Math.max(0, -k), d), r = 1 - lis(ROUTE - .20, ROUTE - .02, d + n * .05), le = Math.exp(-(((d - ROUTE - MUR - .12) / .10) ** 2)) * Math.min(1, Math.max(0, k) * 2); return -FOND * f * k - .02 * r * p + le * .02 * (.6 + n); };

const V = `#version 300 es
precision highp float;layout(location=0)in vec4 iA;layout(location=1)in vec4 iB;layout(location=2)in vec4 iC;layout(location=3)in vec4 iD;layout(location=4)in vec4 iE;uniform vec4 uR;flat out vec4 A,B,C,D,E;out vec2 vQ;
void main(){A=iA;B=iB;C=iC;D=iD;E=iE;vec2 c=vec2[4](vec2(-1.,-1.),vec2(1.,-1.),vec2(-1.,1.),vec2(1.,1.))[gl_VertexID];vQ=iA.xy+c*(iA.w>3.5?vec2(${f_(RAMPES.fin * 1.05)}):vec2(${f_(H2 + .01)},${f_(RP + .01)}));gl_Position=vec4((vQ-uR.xy)*uR.zw*2.-1.,0.,1.);}`;
const F = `#version 300 es
precision highp float;flat in vec4 A,B,C,D,E;in vec2 vQ;out vec4 o;
const vec2 K[6]=vec2[6](${DIR.map((d) => `vec2(${f_(d[0])},${f_(d[1])})`).join(',')});const float H=${f_(H2)},RO=${f_(ROUTE)},MU=${f_(MUR)};
float br(vec2 p){return sin(p.x*2.3+p.y*1.7+sin(p.y*1.1)*1.4)*.45+sin(p.x*4.9-p.y*3.7+1.7+sin(p.x*1.9+p.y)*1.8)*.35+sin(p.x*9.1+p.y*7.3+sin(p.y*3.3-p.x*2.1)*2.2)*.2;}
float li(float a,float b,float v){float t=clamp((v-a)/(b-a),0.,1.);return t*t*(3.-2.*t);}float pe(float a,float b,float v){float t=clamp((v-a)/(b-a),0.,1.);return t*.6+t*t*(3.-2.*t)*.4;}float g2(float v){return exp(-v*v);}
float cote(int k){return k<4?C[k]:D[k-4];}
float loin(int m,vec2 p){float d=9.;for(int a=0;a<6;a++){if(((m>>a)&1)==0)continue;for(int b=a+1;b<6;b++){if(((m>>b)&1)==0)continue;if(b-a==3)d=min(d,abs(p.x*K[a].y-p.y*K[a].x));else{vec2 X=K[a]+K[b];X*=H/(1.+dot(K[a],K[b]));d=min(d,abs(length(p-X)-length(X-K[a]*H)));}}}return d;}
/* la coupe d'une tranchée : hauteur, ombre au pied des parois, terre à nu, chaussée */
vec4 coupe(float d,float n,float k,float p){float g=n*.05,f=1.-li(RO+g,RO+MU+.05+g+${f_(TALUS)}*max(0.,-k),d),r=1.-li(RO-.20,RO-.02,d+n*.05),a=g2((d-.42)/.13),l=g2((d-RO-MU-.12)/.10)*min(1.,max(k,0.)*2.),q=g2((d-RO+.02)/.17)*max(k,0.);return vec4(-${f_(FOND)}*f*k-.02*r*p+l*.02*(.6+n),max(r*.34*a*p,q*.55),max(f*(1.-r)*p,l*.6),r*p*.50);}
void main(){vec2 p=vQ-A.xy;float n=br(vQ);int m=int(A.z+.5),t=int(A.w+.5);
  if(t==4){vec2 r=p;float s=0.;for(int k=0;k<6;k++){float a=(float(k)+.5)*1.0471976;s+=pow(max(dot(r,vec2(cos(a),sin(a))),0.),${f_(DOUVE.n)});}float h=pow(s,${f_(1 / DOUVE.n)}),g=n*.05,d=RO-min(${f_(DOUVE.A)}-h,length(r)-${f_(DOUVE.de)}),ro=1.-li(RO-.20,RO-.02,d+g),f=1.-li(g,MU+${f_(.05 + TALUS * HAUT / FOND)}+g,h-${f_(DOUVE.A)});
    vec4 R=vec4(${f_(HAUT)}*f-.02*ro,ro*.34*g2((d-.42)/.13),length(r)<${f_(DOUVE.de)}?0.:f*(1.-ro),ro*.50);
    for(int k=0;k<6;k++){float t_=dot(r,K[k]);if(t_<${f_(RAMPES.t0 - .8)}||t_>${f_(RAMPES.fin)})continue;float q=-(${f_(HAUT)}-${f_(HAUT + FOND)}*pe(${f_(RAMPES.t0)},${f_(RAMPES.t1)},t_))/${f_(FOND)};vec4 c=coupe(abs(r.x*K[k].y-r.y*K[k].x),n,q,1.);if(t_>9.8||(q<0.?c.x>R.x+1e-3:c.x<R.x-1e-4))R=c;else{R.w=max(R.w,c.w);R.z=min(R.z,1.-c.w*2.);}}
    o=R;return;}

  float b=9.;for(int k=0;k<6;k++)b=min(b,H-dot(p,K[k]));if(b<-.0005)discard;
  if(t==3){vec4 R=vec4(0.);for(int s=0;s<6;s++){float P=cote(s);if(P<-5.)continue;float e=H-dot(p,K[s]);if(e>${f_(RAMPE + .1)})continue;float k=P*pe(${f_(RAMPE)},0.,e+n*.06);vec4 c=coupe(abs(p.x*K[s].y-p.y*K[s].x),n,k,P);if(c.x<R.x-1e-4)R=vec4(c.x,c.y*li(1.6,.8,e),c.z*li(0.,.3,k),c.w*li(1.5,.7,e+n*.12));}o=R;return;}
  float q=B.x,g=n*.028;if(t>0){float d=t==1?length(p)-.92:t==5?length(p)-.66:max(abs(p.y)-1.10,abs(p.x)-1.36),f=1.-li(g,.24+g,d),h=t==1?.30:t==5?.20:.46;o=vec4(-h*f*q,0.,max(d>0.?f:f*.55,g2((d-.30)/.10)*.5)*q,d<0.?.5*q*li(0.,-.2,d):0.);return;}
  bool fr=B.z>.5&&q<1.;if(fr)q=1.;float k=q,bo=9.;for(int s=0;s<6;s++){if(((m>>s)&1)==0)continue;float e=H-dot(p,K[s]),w=cote(s);if(w>5.)continue;if(w>-.5){float u=min(q,w);k=min(k,u+(q-u)*li(0.,1.4,e));}else if(w>-1.5)k=min(k,q*pe(.45,2.15,e));else{k=min(k,q*pe(-.05,1.45,e));bo=min(bo,e);}}
  float a=1.,z=0.;if(fr){float r=length(p-K[int(B.z+.5)-1]*H)+n*.10,t=B.x*${f_(COURSE)};a=1.-li(t-.18,t+.30,r);z=g2((r-t-.05)/.36);float b=min(k,${f_(TRACE)});k=mix(b,k,a);q=mix(${f_(TRACE)},1.,a);}
  float lo=loin(m,p);vec4 R=coupe(lo,n,k,q);if(fr){float d=1.-li(RO-.05,RO+MU,lo);R.w*=li(.92,1.,B.x);R.z=max(R.z,max(z,a*(.55+.35*n))*d);R.y=max(R.y,(z*.30+a*.10)*d);}R.yw*=li(0.,.5,bo+n*.12);if(B.y>.5){vec2 u=p-E.xy;float w=(1.-li(1.02,1.34,abs(dot(u,E.zw))+n*.16))*min(1.,R.w*2.4);if(B.y<1.5){R.y=max(R.y,w);R.w*=1.-w;}else R.y=max(R.y,w*.8);}o=R;}`;

export class Fouille {
  constructor(M) {
    const g = (this.g = M.g); this.M = M; M.compile('fouille', V, F); this.n = 0; this.neuf = 1; this.vu = ''; const f = (w, h) => { const t = M.texture(w, h, g.RGBA16F, g.RGBA, g.HALF_FLOAT, null), b = g.createFramebuffer(); g.bindFramebuffer(g.FRAMEBUFFER, b); g.framebufferTexture2D(g.FRAMEBUFFER, g.COLOR_ATTACHMENT0, g.TEXTURE_2D, t, 0); g.bindFramebuffer(g.FRAMEBUFFER, null); return { t, b, w, h, R: [0, 0, 1, 1] }; };
    this.pres = f(M.leger ? 1024 : 1536, M.leger ? 1024 : 1536); this.tout = f(M.leger ? 1024 : 2048, M.leger ? 906 : 1812); this.tout.R = [PAYS.x, PAYS.z, 1 / PAYS.L, 1 / PAYS.H]; this.a = g.createVertexArray(); this.b = g.createBuffer(); g.bindVertexArray(this.a); g.bindBuffer(g.ARRAY_BUFFER, this.b); for (let i = 0; i < 5; i++) { g.enableVertexAttribArray(i); g.vertexAttribPointer(i, 4, g.FLOAT, false, 80, i * 16); g.vertexAttribDivisor(i, 1); } g.bindVertexArray(null);
    Object.assign(M.terrain, { uOuv: this.pres.t, uOuvR: this.pres.R, uOuvL: this.tout.t, uOuvLR: this.tout.R });
  }
  /** T : le terrain montré. P : l'avancement de chaque tuile, de 0 à 1. */
  range(T, P) {
    const L = [[BASE.x, BASE.z, 0, 4, ...Array(16).fill(0)]], R = new Map(); for (let c = 0; c < NB; c++) { const q = T.d[c], p = P[c]; if (!q || p <= 0) continue; const [x, z] = mil(c), S = []; for (let s = 0; s < 6; s++) { const v = voisine(c, s); if (!((q.m >> s) & 1)) { S.push(9); continue; } if (v < 0) S.push(-2); else if (T.d[v]) S.push(Math.min(bord(T, P, c, s), bord(T, P, v, (s + 3) % 6))); else { S.push(9); if (!T.b[v]) { const A = R.get(v) || R.set(v, Array(6).fill(-9)).get(v); A[(s + 3) % 6] = bord(T, P, c, s); } } }
      if (ANNEAU[c] === 3) continue; /* une rampe : déjà peinte avec le terre-plein */ let f = 0, E = [0, 0, 1, 0]; if (q.f === 'goudron' || q.f === 'feu') { const o = milieu(q.m, q.e); f = q.f === 'feu' ? 2 : 1; E = [o.u, o.v, o.c, o.s]; } L.push([x, z, q.m, q.m ? 0 : q.o === 'bunker' ? 5 : q.o !== 'depot' ? 1 : 2, p, f, q.m ? q.fr || 0 : 0, 0, ...S, 0, 0, ...E]); }
    for (const [c, S] of R) { const [x, z] = mil(c); L.push([x, z, 0, 3, 0, 0, 0, 0, ...S, 0, 0, 0, 0, 0, 0]); } this.n = L.length; const g = this.g; g.bindBuffer(g.ARRAY_BUFFER, this.b); g.bufferData(g.ARRAY_BUFFER, new Float32Array(L.flat()), g.DYNAMIC_DRAW); this.neuf = 1;
  }
  peint(o) { const g = this.g, M = this.M; if (M.lie) M.lie = []; g.bindFramebuffer(g.FRAMEBUFFER, o.b); g.viewport(0, 0, o.w, o.h); g.disable(g.DEPTH_TEST); g.disable(g.CULL_FACE); g.disable(g.BLEND); g.clearColor(0, 0, 0, 0); g.clear(g.COLOR_BUFFER_BIT); g.clearColor(0, 0, 0, 1); M.use('fouille', { uR: o.R }); g.bindVertexArray(this.a); g.drawArraysInstanced(g.TRIANGLE_STRIP, 0, 4, this.n); g.bindVertexArray(null); g.bindFramebuffer(g.FRAMEBUFFER, null); }
  /** Avant chaque image : la fenêtre suit le regard, et l'on ne repeint que si elle a bougé ou si l'on a creusé. */
  suit(x, z, d) { const k = Math.max(-2, Math.ceil(Math.log(d * 2.3 / 40) / Math.log(1.3))), S = Math.min(PAYS.L, 40 * 1.3 ** k), p = S / 16, X = Math.round(x / p) * p - S / 2, Z = Math.round(z / p) * p - S / 2, cle = X.toFixed(3) + Z.toFixed(3) + k; if (!this.neuf && cle === this.vu) return; this.vu = cle; this.pres.R = [X, Z, 1 / S, 1 / S]; this.peint(this.pres); if (this.neuf) this.peint(this.tout); this.neuf = 0; this.M.terrain.uOuvR = this.pres.R; }
}
