// Le hall de montage en 3D : WebGL2, une lampe qui porte ombre, des boîtes à lumière pour les reflets, le plan en
// hologramme, les étincelles. Rien ne se redessine tant que rien ne bouge.
import { cross, dot, nrm, sub } from './atelier3d.js';
const V3 = `#version 300 es
precision highp float; precision highp sampler2D;
layout(location=0) in vec3 aP; layout(location=1) in vec3 aN; layout(location=2) in vec3 aE;
uniform mat4 uVP, uL, uM; uniform sampler2D uT; uniform int uMode;
out vec3 vP, vN, vO; out vec2 vM; out vec4 vL; out vec2 vG; flat out int vK;
void main(){
  vec4 a=vec4(0.,0.,0.,1.), b=vec4(0.);
  if(uMode==0){ int k=int(aE.z+.5); a=texelFetch(uT,ivec2(k,0),0); b=texelFetch(uT,ivec2(k,1),0); }
  vec4 w=uM*vec4(aP,1.); w.xyz+=a.xyz;
  vP=w.xyz; vO=aP; vN=mat3(uM)*aN; vM=aE.xy; vG=vec2(a.w,b.x); vK=int(b.y+.5); vL=uL*w;
  gl_Position=uVP*w;
}`;
const COMMUN = `
uniform vec3 uE, uS; uniform highp sampler2DShadow uO; uniform vec4 uTorche; uniform float uFeux, uExpo;
float h3(vec3 p){ p=fract(p*.3183+.1); p*=17.; return fract(p.x*p.y*p.z*(p.x+p.y+p.z)); }
float bruit(vec3 x){ vec3 i=floor(x), f=fract(x); f=f*f*(3.-2.*f); return mix(mix(mix(h3(i),h3(i+vec3(1,0,0)),f.x),mix(h3(i+vec3(0,1,0)),h3(i+vec3(1,1,0)),f.x),f.y),mix(mix(h3(i+vec3(0,0,1)),h3(i+vec3(1,0,1)),f.x),mix(h3(i+vec3(0,1,1)),h3(i+vec3(1,1,1)),f.x),f.y),f.z); }
float ombre(vec4 l, float d){ vec3 p=l.xyz/l.w*.5+.5; if(p.x<0.||p.x>1.||p.y<0.||p.y>1.) return 1.; float s=0.; for(int i=-1;i<=1;i++) for(int j=-1;j<=1;j++) s+=texture(uO,vec3(p.xy+vec2(i,j)*.0009,p.z-d)); return s/9.; }
float rect(vec3 r, vec3 n, vec3 u, vec2 t, float f){ float k=dot(r,n); if(k<=0.) return 0.; vec3 q=r/k-n; vec2 a=vec2(dot(q,u),dot(q,cross(n,u))); vec2 d=smoothstep(t+f,t-f,abs(a)); return d.x*d.y; }
// Le hall vu par une pièce polie : deux grandes boîtes à lumière au plafond, une rampe froide, des murs sombres.
vec3 hall(vec3 r, float f){
  vec3 c=mix(vec3(.010,.013,.018),vec3(.030,.040,.055),smoothstep(-.3,.8,r.y));
  c+=vec3(1.,.96,.90)*2.1*rect(r,normalize(vec3(.25,1.,.42)),vec3(1,0,0),vec2(.62,.10+f*.2),.04+f*.5);
  c+=vec3(.92,.96,1.)*1.6*rect(r,normalize(vec3(-.2,1.,-.55)),vec3(1,0,0),vec2(.62,.10+f*.2),.04+f*.5);
  c+=vec3(.30,.55,.80)*.7*rect(r,normalize(vec3(-1.,.28,.1)),vec3(0,0,1),vec2(.9,.05+f*.2),.05+f*.5);
  c+=vec3(.70,.80,.90)*.35*rect(r,normalize(vec3(.6,.25,1.)),vec3(1,0,0),vec2(.7,.18+f*.2),.08+f*.5);
  return c;
}
vec3 ton(vec3 c){ c*=1.18*uExpo; c=(c*(2.51*c+.03))/(c*(2.43*c+.59)+.14); return pow(clamp(c,0.,1.),vec3(1./2.2)); }
vec3 torche(vec3 p, vec3 n){ vec3 d=uTorche.xyz-p; float q=dot(d,d); return vec3(.55,.75,1.)*uTorche.w*max(dot(n,normalize(d)),0.)/(q*9.+.10); }
`;
const F3 = `#version 300 es
precision highp float;
in vec3 vP, vN, vO; in vec2 vM; in vec4 vL; in vec2 vG; flat in int vK; out vec4 o;
uniform float uH; uniform int uMode; ${COMMUN}
void main(){
  if(vG.x<.5) discard;
  int m=int(vM.x+.5); vec3 n=normalize(vN), v=normalize(uE-vP); if(dot(n,v)<0.) n=-n;
  vec3 b=vec3(.05); float ru=.45, me=.5; vec3 em=vec3(0.);
  if(m==5){ b=vec3(.105,.125,.145); ru=.42; me=.35; }
  else if(m==6){ b=vec3(.040,.044,.050); ru=.36; me=.85; }
  else if(m==7){ b=vec3(.02); em=vec3(.32,.78,1.)*2.4*uFeux; ru=.2; }
  else if(m==8){ b=vec3(.006,.010,.014); ru=.05; me=.0; }
  else if(m==9){ b=vec3(.03,.30,.44); ru=.35; me=.2; em=vec3(.02,.18,.26)*uFeux; }
  else if(m==10){ b=vec3(.016,.016,.017); ru=.88; me=0.; }
  else if(m==11){ b=vec3(.06); ru=.8; me=0.; }
  else if(m==13){ b=vec3(.30,.32,.335); ru=.34; me=.15; }
  else if(m==14){ b=vec3(.03,.01,.01); em=vec3(1.,.16,.05)*1.9*uFeux; }
  else if(m==15){ b=vec3(.30,.17,.07); ru=.30; me=.9; }
  else if(m==17){ b=vec3(.60,.25,.03); ru=.40; me=.1; }
  else if(m==18){ b=vec3(.42,.15,.03); ru=.55; me=.0; }
  else if(m==19){ b=vec3(.24,.26,.28); ru=.22; me=.95; }
  float g=bruit(vO*7.)*.6+bruit(vO*31.)*.4;
  b*=.82+.36*g; ru=clamp(ru+(g-.5)*.22,.04,1.);
  if(vM.y>.5 && m!=7 && m!=8 && m!=10 && m!=14){ float u=smoothstep(.42,.70,g); b=mix(b,vec3(.36,.38,.40),u*.55); me=mix(me,.95,u*.5); }
  vec3 f0=mix(vec3(.04),b*1.6,me), d=b*(1.-me*.75), r=reflect(-v,n);
  float nl=max(dot(n,uS),0.), om=ombre(vL,.0016+.002*(1.-nl)), nv=max(dot(n,v),0.);
  vec3 hv=normalize(uS+v); float nh=max(dot(n,hv),0.), a=ru*ru, a2=a*a, D=a2/(3.1416*pow(nh*nh*(a2-1.)+1.,2.));
  vec3 F=f0+(1.-f0)*pow(1.-max(dot(hv,v),0.),5.), Fr=f0+(max(vec3(1.-ru),f0)-f0)*pow(1.-nv,5.);
  float sol=smoothstep(-.02,.42,vP.y), ao=mix(.42,1.,sol)*(.72+.28*clamp(n.y+.6,0.,1.));
  vec3 L=vec3(3.1,2.95,2.75)*nl*om;
  vec3 c=d*(L+vec3(.20,.24,.30)*(.55+.45*n.y)*ao+vec3(.05,.10,.15)*max(dot(n,normalize(vec3(-1.,.2,.1))),0.));
  c+=F*D*.25*L+hall(r,ru)*Fr*ao*mix(1.,om,.25);
  c+=(d+.08*f0)*torche(vP,n)*3.;
  float ch=vG.y; c+=vec3(2.6,.70,.12)*ch*ch*(.35+.65*g)*(vM.y>.5?1.7:.10);
  c+=em; if(vK==1) c+=vec3(.05,.22,.30)*(.35+pow(1.-nv,2.));
  c=mix(vec3(.012,.018,.028),c,exp(-max(0.,length(uE-vP)-6.)*.10));
  o=vec4(ton(c),1.);
}`;
const FH = `#version 300 es
precision highp float; in vec3 vP, vN, vO; in vec2 vM; in vec4 vL; in vec2 vG; flat in int vK; uniform vec3 uE; out vec4 o;
void main(){ if(vG.x>.5) discard; vec3 v=normalize(uE-vP); float f=pow(1.-abs(dot(normalize(vN),v)),2.2), a=vM.y>.5?.16:.0; float k=vK==1?2.6:(vK==2?.0:.62);
  vec3 c=vK==1?vec3(.45,.90,1.):vec3(.20,.55,.80); o=vec4(c*(f*.95+a*2.4+.050)*k,1.); }`;
const FO = `#version 300 es
precision highp float; in vec2 vG; void main(){ if(vG.x<.5) discard; }`;
const VS = `#version 300 es
precision highp float; layout(location=0) in vec2 a; uniform mat4 uVP, uL; out vec3 vP; out vec4 vL; void main(){ vP=vec3(a.x*9.,0.,a.y*9.); vL=uL*vec4(vP,1.); gl_Position=uVP*vec4(vP,1.); }`;
const FS = `#version 300 es
precision highp float; in vec3 vP; in vec4 vL; out vec4 o; ${COMMUN}
uniform vec4 uQuai;
void main(){ vec3 n=vec3(0,1,0), v=normalize(uE-vP); float g=bruit(vP*2.3)*.5+bruit(vP*9.)*.3+bruit(vP*41.)*.2;
  vec2 q=abs(fract(vP.xz/1.2+.5)-.5)*1.2; float j=smoothstep(.012,.004,min(q.x,q.y));
  vec2 p=abs(vP.xz)-uQuai.xy; float dq=max(p.x,p.y), quai=smoothstep(.01,-.01,dq), bord=smoothstep(.035,.03,abs(dq+.03));
  vec3 b=mix(vec3(.021,.024,.028),vec3(.013,.015,.018),quai)*(.65+.7*g); float ru=mix(.52,.34,quai)+.3*(g-.5);
  b*=1.-.7*j*(1.-quai); if(bord>.5){ float h=step(.5,fract((vP.x+vP.z)*5.)); b=mix(b,mix(vec3(.02),vec3(.42,.25,.05),h),.55*(.5+g)); ru=.6; }
  float om=ombre(vL,.0012), nv=max(dot(n,v),0.); vec3 f0=vec3(.045), Fr=f0+(max(vec3(1.-ru),f0)-f0)*pow(1.-nv,5.);
  float sous=1.-.62*smoothstep(uQuai.z*1.25,uQuai.z*.35,abs(vP.x))*smoothstep(uQuai.w*1.5,uQuai.w*.3,abs(vP.z));
  vec3 c=b*(vec3(3.1,2.95,2.75)*uS.y*om+vec3(.22,.26,.32)*sous)+hall(reflect(-v,n),ru)*Fr*1.1*sous*(.35+.65*om)+b*torche(vP,n)*3.;
  float d=length(vP.xz); c=mix(c,vec3(.0022,.0040,.0078),smoothstep(2.4,7.4,d)); o=vec4(ton(c),1.); }`;
const VE = `#version 300 es
precision highp float; layout(location=0) in vec3 a; layout(location=1) in vec4 c; layout(location=2) in vec2 t; uniform mat4 uVP; out vec4 vC; out vec2 vT; void main(){ vC=c; vT=t; gl_Position=uVP*vec4(a,1.); }`;
const FE = `#version 300 es
precision highp float; in vec4 vC; in vec2 vT; out vec4 o; void main(){ float d=length(vT); o=vec4(vC.rgb*vC.a*pow(max(0.,1.-d),2.),1.); }`;

export const mul = (a, b) => { const o = new Float32Array(16); for (let i = 0; i < 4; i++) for (let j = 0; j < 4; j++) o[j * 4 + i] = a[i] * b[j * 4] + a[4 + i] * b[j * 4 + 1] + a[8 + i] * b[j * 4 + 2] + a[12 + i] * b[j * 4 + 3]; return o; };
export const vue = (e, c, haut = [0, 1, 0]) => { const n = nrm(sub(e, c)), r = nrm(cross(haut, n)), u = cross(n, r); return new Float32Array([r[0], u[0], n[0], 0, r[1], u[1], n[1], 0, r[2], u[2], n[2], 0, -dot(r, e), -dot(u, e), -dot(n, e), 1]); };
const persp = (f, a, n, l) => new Float32Array([f / a, 0, 0, 0, 0, f, 0, 0, 0, 0, (l + n) / (n - l), -1, 0, 0, (2 * l * n) / (n - l), 0]);
const ortho = (r, h, n, l) => new Float32Array([1 / r, 0, 0, 0, 0, 1 / h, 0, 0, 0, 0, -2 / (l - n), 0, 0, 0, -(l + n) / (l - n), 1]);
export const UN = new Float32Array([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);

export class Rendu {
  constructor(toile, ombre = 2048) {
    this.toile = toile;
    const gl = (this.gl = toile.getContext('webgl2', { antialias: true, alpha: false, powerPreference: 'low-power' }));
    if (!gl) return;
    const prog = (v, f) => { const p = gl.createProgram(); for (const [t, s] of [[gl.VERTEX_SHADER, v], [gl.FRAGMENT_SHADER, f]]) { const x = gl.createShader(t); gl.shaderSource(x, s); gl.compileShader(x); if (!gl.getShaderParameter(x, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(x)); gl.attachShader(p, x); } gl.linkProgram(p); if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p)); const u = {}; const n = gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS); for (let i = 0; i < n; i++) { const a = gl.getActiveUniform(p, i).name; u[a] = gl.getUniformLocation(p, a); } return { p, u }; };
    this.plein = prog(V3, F3); this.holo = prog(V3, FH); this.omb = prog(V3, FO); this.solP = prog(VS, FS); this.etin = prog(VE, FE);
    this.TO = ombre; this.tO = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, this.tO); gl.texStorage2D(gl.TEXTURE_2D, 1, gl.DEPTH_COMPONENT24, this.TO, this.TO);
    for (const [a, b] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_COMPARE_MODE, gl.COMPARE_REF_TO_TEXTURE], [gl.TEXTURE_COMPARE_FUNC, gl.LEQUAL], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) gl.texParameteri(gl.TEXTURE_2D, a, b);
    this.fO = gl.createFramebuffer(); gl.bindFramebuffer(gl.FRAMEBUFFER, this.fO); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, this.tO, 0); gl.drawBuffers([gl.NONE]); gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    this.vS = gl.createVertexArray(); gl.bindVertexArray(this.vS); gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer()); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW); gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    this.vE = gl.createVertexArray(); gl.bindVertexArray(this.vE); this.bE = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, this.bE); [[0, 3, 0], [1, 4, 12], [2, 2, 28]].forEach(([l, n, d]) => { gl.enableVertexAttribArray(l); gl.vertexAttribPointer(l, n, gl.FLOAT, false, 36, d); });
    gl.bindVertexArray(null);
    this.soleil = nrm([.42, 1, .46]); this.quai = [1.5, .9, .95, .6];
  }
  /** Une géométrie de l'atelier. suivi : chaque morceau a sa place et son état (le véhicule), sinon c'est un bloc (un bras). */
  charger(m, suivi) {
    const gl = this.gl, n = m.P.length / 3, B = new Float32Array(n * 9);
    for (let i = 0; i < n; i++) { for (let k = 0; k < 3; k++) { B[i * 9 + k] = m.P[i * 3 + k]; B[i * 9 + 3 + k] = m.N[i * 3 + k]; } B[i * 9 + 6] = m.E[i * 4]; B[i * 9 + 7] = m.E[i * 4 + 1]; B[i * 9 + 8] = m.K[i]; }
    const v = gl.createVertexArray(); gl.bindVertexArray(v); gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer()); gl.bufferData(gl.ARRAY_BUFFER, B, gl.STATIC_DRAW);
    [[0, 3, 0], [1, 3, 12], [2, 3, 24]].forEach(([l, c, d]) => { gl.enableVertexAttribArray(l); gl.vertexAttribPointer(l, c, gl.FLOAT, false, 36, d); });
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer()); gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint32Array(m.I), gl.STATIC_DRAW); gl.bindVertexArray(null);
    const g = { v, n: m.I.length, morceaux: m.morceaux };
    if (suivi) { g.D = new Float32Array(m.morceaux * 8); g.t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, g.t); gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA32F, m.morceaux, 2); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST); }
    return g;
  }
  liberer(g) { const gl = this.gl; gl.deleteVertexArray(g.v); if (g.t) gl.deleteTexture(g.t); }
  /** Rend la carte graphique à la fermeture. */
  fermer() { this.gl?.getExtension('WEBGL_lose_context')?.loseContext(); this.gl = null; }
  taille(dpr) { const r = this.toile.getBoundingClientRect(), w = Math.max(2, Math.round(r.width * dpr)), h = Math.max(2, Math.round(r.height * dpr)); if (this.toile.width !== w || this.toile.height !== h) { this.toile.width = w; this.toile.height = h; } }
  /** cam : { oeil, cible, haut?, f?, ortho? } ; blocs : [{ g, M }] ; veh : le véhicule ; torche : [x, y, z, force] ; feux : 0 à 1 ; etincelles : sommets. */
  image({ cam, blocs, veh, torche, feux, etincelles, holo = true }) {
    const gl = this.gl, W = this.toile.width, H = this.toile.height, S = this.soleil, c = [0, .5, 0];
    const L = mul(ortho(3.4, 3.4, .1, 14), vue([c[0] + S[0] * 7, c[1] + S[1] * 7, c[2] + S[2] * 7], c, [1, 0, 0])), VP = mul(cam.ortho ? ortho(cam.ortho * W / H, cam.ortho, .1, 30) : persp(cam.f ?? 2.6, W / H, .05, 40), vue(cam.oeil, cam.cible, cam.haut)); this.VP = VP;
    if (veh?.t) { gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, veh.t); gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, veh.morceaux, 2, gl.RGBA, gl.FLOAT, veh.D); }
    const poser = (P, vp) => { gl.useProgram(P.p); const u = P.u; gl.uniformMatrix4fv(u.uVP, false, vp); if (u.uL) gl.uniformMatrix4fv(u.uL, false, L); if (u.uT) gl.uniform1i(u.uT, 0); if (u.uO) gl.uniform1i(u.uO, 1); if (u.uE) gl.uniform3fv(u.uE, cam.oeil); if (u.uS) gl.uniform3fv(u.uS, S); if (u.uTorche) gl.uniform4fv(u.uTorche, torche ?? [0, 0, 0, 0]); if (u.uFeux) gl.uniform1f(u.uFeux, feux ?? 1); if (u.uExpo) gl.uniform1f(u.uExpo, cam.expo ?? 1); if (u.uQuai) gl.uniform4fv(u.uQuai, this.quai); return u; };
    const objets = (u, seul) => { if (veh) { gl.uniform1i(u.uMode, 0); gl.uniformMatrix4fv(u.uM, false, UN); gl.bindVertexArray(veh.v); gl.drawElements(gl.TRIANGLES, veh.n, gl.UNSIGNED_INT, 0); } if (seul) return; gl.uniform1i(u.uMode, 1); for (const b of blocs ?? []) { gl.uniformMatrix4fv(u.uM, false, b.M); gl.bindVertexArray(b.g.v); gl.drawElements(gl.TRIANGLES, b.g.n, gl.UNSIGNED_INT, 0); } };
    gl.enable(gl.DEPTH_TEST); gl.disable(gl.BLEND); gl.depthMask(true); gl.disable(gl.CULL_FACE);
    gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, null);
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.fO); gl.viewport(0, 0, this.TO, this.TO); gl.clear(gl.DEPTH_BUFFER_BIT); gl.enable(gl.POLYGON_OFFSET_FILL); gl.polygonOffset(1.5, 3); objets(poser(this.omb, L)); gl.disable(gl.POLYGON_OFFSET_FILL);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.viewport(0, 0, W, H); gl.bindTexture(gl.TEXTURE_2D, this.tO); gl.clearColor(.0196, .0353, .0588, 1); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    if (!cam.sansSol) { poser(this.solP, VP); gl.bindVertexArray(this.vS); gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4); }
    objets(poser(this.plein, VP));
    gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE); gl.depthMask(false);
    // Le plan : sa seule face visible, sans les couches de dessous.
    if (holo && veh) { const u = poser(this.holo, VP); gl.colorMask(false, false, false, false); gl.depthMask(true); objets(u, true); gl.colorMask(true, true, true, true); gl.depthMask(false); gl.depthFunc(gl.LEQUAL); objets(u, true); gl.depthFunc(gl.LESS); }
    if (etincelles?.length) { poser(this.etin, VP); gl.bindVertexArray(this.vE); gl.bindBuffer(gl.ARRAY_BUFFER, this.bE); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(etincelles), gl.DYNAMIC_DRAW); gl.drawArrays(gl.TRIANGLES, 0, etincelles.length / 9); }
    gl.depthMask(true); gl.disable(gl.BLEND); gl.bindVertexArray(null);
  }
  /** Où un point du hall tombe sur la page (pixels CSS, relatifs à la toile). */
  ecran(p) { const m = this.VP, w = m[3] * p[0] + m[7] * p[1] + m[11] * p[2] + m[15], r = this.toile.getBoundingClientRect(); return [((m[0] * p[0] + m[4] * p[1] + m[8] * p[2] + m[12]) / w * .5 + .5) * r.width, (.5 - (m[1] * p[0] + m[5] * p[1] + m[9] * p[2] + m[13]) / w * .5) * r.height]; }
}
