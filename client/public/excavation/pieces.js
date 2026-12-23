// Les modèles Synty dans le moteur : dépliés, montés par groupes, et rendus avec nos matières.
// Un modèle à facettes devient un objet usiné : chaque arête vive est chanfreinée au pixel, la peinture s'y use, la crasse se loge dans les creux.
import { V, F, COMMUN, CERCLE } from './programmes.js';
import { SYNTY, brut as lireBrut } from './synty.js';
import { grossir } from './niveaux.js';
export const OS = SYNTY.os, LOTS_MECHA = SYNTY.chassis;
const LIEUX = `layout(location=0)in vec3 aP;layout(location=1)in vec4 aN;layout(location=2)in vec2 aU;layout(location=3)in vec4 aE;layout(location=4)in vec4 aB0;layout(location=10)in vec4 aB1;layout(location=11)in vec4 aB2;layout(location=5)in vec4 iA;layout(location=6)in vec4 iB;layout(location=7)in vec4 iC;uniform mat4 uVP;`;
export const SYN_V = V + LIEUX + `out vec3 vP,vN,vL,vE;out vec2 vU;out float vO;flat out float vT;flat out vec4 vB0,vB1,vB2;vec3 tn(vec3 n){return vec3(dot(iA.xyz,n),dot(iB.xyz,n),dot(iC.xyz,n));}
void main(){vec4 h=vec4(aP,1.);vP=vec3(dot(iA,h),dot(iB,h),dot(iC,h));vN=tn(aN.xyz);vL=aP;vE=aE.xyz*16.;vT=floor(aE.w*65535.+.5);vU=aU;vO=aN.w;vB0=vec4(normalize(tn(aB0.xyz)+1e-5),aB0.w);vB1=vec4(normalize(tn(aB1.xyz)+1e-5),aB1.w);vB2=vec4(normalize(tn(aB2.xyz)+1e-5),aB2.w);gl_Position=uVP*vec4(vP,1.);}`;
export const SYNO_V = V + LIEUX + `void main(){vec4 h=vec4(aP,1.);gl_Position=uVP*vec4(dot(iA,h),dot(iB,h),dot(iC,h),1.);}`;
/** uPeint : la peinture ; uCamp : la seconde couleur ; uLueur : ce qui luit ; uSale : crasse et poussière ; uUse : l'usure des arêtes ; uChant : la largeur d'un chanfrein, en cases. */
export const SYN_F = F + COMMUN + CERCLE + `in vec3 vP,vN,vL,vE;in vec2 vU;in float vO;flat in float vT;flat in vec4 vB0,vB1,vB2;uniform sampler2DArray uSynC,uSynG;uniform vec3 uPeint,uCamp,uLueur;uniform float uSale,uUse,uChant,uHolo;uniform vec3 uEmis;out vec4 o;
void arete(float d,vec4 B,float w,inout vec3 N,inout float vif,inout float creux){if(B.w==0.)return;float k=smoothstep(w,0.,d);if(B.w>0.){N+=B.xyz*k*.95;vif=max(vif,smoothstep(w*5.+.02,0.,d));}else creux=max(creux,smoothstep(w*2.+.03,0.,d));}
void main(){vec3 N0=normalize(vN),Vv=normalize(uOeil-vP);if(!gl_FrontFacing&&dot(N0,Vv)<0.)N0=-N0;
  float vif=0.,creux=0.;vec3 N=N0;if(uQ>0){float px=length(fwidth(vP))*.6,w=max(uChant,px*1.25);arete(vE.x,vB0,w,N,vif,creux);arete(vE.y,vB1,w,N,vif,creux);arete(vE.z,vB2,w,N,vif,creux);N=normalize(N);}Ng=N0;
  int t=int(vT);vec2 u=vec2(vU.x,1.-vU.y);vec3 c=texture(uSynC,vec3(u,vT)).rgb;vec4 g=texture(uSynG,vec3(u,vT));float l=dot(c,vec3(.30,.55,.15)),mx=max(c.r,max(c.g,c.b)),sa=(mx-min(c.r,min(c.g,c.b)))/max(mx,1e-3);
  // la peinture du dessin prend nos couleurs ; ses marques restent, plus sombres
  vec3 a=c*.72;float M=0.,R=.50,pe=0.;
  if(t==0){if(u.x<.25&&u.y<.25){a=uCamp*clamp(l/.44,0.,1.25);pe=1.;}else if(u.x<.25&&u.y<.5){a=uPeint*clamp(l/.50,0.,1.2);pe=1.;}else if(sa<.25){a=c*vec3(.62,.64,.68);M=.25;R=.55;}}
  else{bool ja=c.r>c.b*1.9&&c.r>.22&&sa>.45;if(ja){a=uPeint*clamp(l/.46,0.,1.25);pe=1.;}else if(sa<.22){if(l>.42){a=uCamp*clamp(l/.62,0.,1.2);pe=1.;}else{a=c*vec3(.66,.68,.74)+.030;M=.22;R=.58;}}else a=c*.55;}
  float em=g.b*step(.5,sa+step(.75,l));vec3 lu=uLueur*em;if(em>.2)a*=.25;
  // le relief du dessin
  if(t==0&&uQ>0){vec3 p1=dFdx(vP),p2=dFdy(vP);vec2 u1=dFdx(vU),u2=dFdy(vU);vec3 q2=cross(p2,N0),q1=cross(N0,p1),T=q2*u1.x+q1*u2.x,B=q2*u1.y+q1*u2.y;float im=1./sqrt(max(max(dot(T,T),dot(B,B)),1e-12));vec2 n=(g.rg*2.-1.);N=normalize(N+(T*n.x+B*n.y)*im*.85);}
  // l'arête prend la lumière, le creux la perd : rien d'autre
  a=mix(a,min(a*1.55+.03,vec3(.9)),clamp(vif*.55,0.,1.)*uUse);a*=mix(1.,.55,clamp(creux*.8,0.,1.));a*=mix(.86,1.06,smoothstep(-.7,.8,N0.y));
  float O=mix(.34,1.,vO*vO)*(1.-.35*creux);
  vec3 q=eclaire(vP,N,Vv,a,R,M,O,vec3(0.))+lu+a*O*vec3(.040,.048,.070);if(vP.z>-.9&&uPhare.w>0.)q*=mix(1.,visi(vec2(vP.x+23.,3.-vP.y)),.6);
  o=vec4(q+uEmis,1.);}`;
/* ——— Le dépliage ——— */
let brut = null;
export async function ouvrir() { brut ??= await lireBrut(); return brut; }
const cache = new Map();
/** Une pièce : points, normales, dessin, ombre, triangles. Une pièce « reflet » est lue sur sa jumelle. */
function piece(nom) {
  if (cache.has(nom)) return cache.get(nom); const t = SYNTY.tete[nom]; if (!t) throw new Error('pièce absente : ' + nom); let o;
  if (t.r) { const s = piece(t.r), p = s.p.slice(), n = s.n.slice(), I = s.I.slice(); for (let i = 2; i < p.length; i += 3) { p[i] = -p[i]; n[i] = -n[i]; } for (let i = 0; i < I.length; i += 3) { const a = I[i + 1]; I[i + 1] = I[i + 2]; I[i + 2] = a; } o = { ...s, p, n, I }; }
  else {
    const N = SYNTY.nv, P = (k) => k * N, B = brut, p = new Float32Array(t.n * 3), n = new Float32Array(t.n * 3), u = new Float32Array(t.n * 2), a = new Uint8Array(t.n), I = new Uint32Array(t.k), A = [0, 0, 0], U = [0, 0];
    for (let i = 0; i < t.n; i++) { const q = t.v + i; for (let k = 0; k < 3; k++) { A[k] = (A[k] + (B[P(k * 2) + q] << 8) + B[P(k * 2 + 1) + q]) & 65535; p[i * 3 + k] = ((A[k] - 2047) / 2047) * t.dem + t.mil[k]; } let x = B[P(6) + q] / 100 - 1, y = B[P(7) + q] / 100 - 1; const z = 1 - Math.abs(x) - Math.abs(y); if (z < 0) { const e = x; x = (1 - Math.abs(y)) * (e < 0 ? -1 : 1); y = (1 - Math.abs(e)) * (y < 0 ? -1 : 1); } const l = Math.hypot(x, y, z) || 1; n[i * 3] = x / l; n[i * 3 + 1] = y / l; n[i * 3 + 2] = z / l; a[i] = Math.min(255, B[P(8) + q] * 8.23); for (let k = 0; k < 2; k++) { U[k] = (U[k] + (B[P(9 + k) + q] << 8) + B[P(11) + q * 2 + k]) & 65535; u[i * 2 + k] = U[k] / 4095; } }
    let haut = 0; const d0 = P(13); for (let q = 0; q < t.k; q++) { const j = d0 + (t.i + q) * 2, d = B[j] | (B[j + 1] << 8); I[q] = haut - d; if (!d) haut++; } o = { p, n, u, a, I, t: t.t };
  }
  cache.set(nom, o); return o;
}
/** Un groupe de pièces en un seul maillage : trois sommets par triangle, chacun sait à quelle distance passe chaque arête vive, et vers où tourne la face voisine. */
export function maillage(noms, garde) {
  const L = noms.map((n) => { const q = piece(n); if (!garde) return q; const I = []; for (let i = 0; i < q.I.length; i += 3) if (garde([0, 1, 2].map((k) => [0, 1, 2].map((c) => q.p[q.I[i + k] * 3 + c])))) I.push(q.I[i], q.I[i + 1], q.I[i + 2]); return { ...q, I }; }), nt = L.reduce((s, q) => s + q.I.length / 3, 0), B = new ArrayBuffer(nt * 3 * 40), F32 = new Float32Array(B), I8 = new Int8Array(B), U8 = new Uint8Array(B), U16 = new Uint16Array(B); let v = 0;
  for (const q of L) {
    const { p, n, u, a, I } = q, np = p.length / 3, W = new Uint32Array(np), vus = new Map(); for (let i = 0; i < np; i++) { const c = Math.round(p[i * 3] * 900 + 8192) * 268435456 + Math.round(p[i * 3 + 1] * 900 + 8192) * 16384 + Math.round(p[i * 3 + 2] * 900 + 8192); let e = vus.get(c); if (e === undefined) vus.set(c, (e = i)); W[i] = e; }
    const E = new Map(); for (let i = 0; i < I.length; i++) { const s = i - (i % 3), x = W[I[i]], y = W[I[s + ((i % 3) + 1) % 3]]; if (x !== y) E.set(x * np + y, i); }
    const d = [0, 0, 0], vb = new Float32Array(12);
    for (let i = 0; i < I.length; i += 3) {
      const g = [I[i], I[i + 1], I[i + 2]]; vb.fill(0);
      for (let k = 0; k < 3; k++) { // l'arête k va du sommet k au suivant ; en face, le sommet k + 2
        const x = g[k], y = g[(k + 1) % 3], z = g[(k + 2) % 3], ex = p[y * 3] - p[x * 3], ey = p[y * 3 + 1] - p[x * 3 + 1], ez = p[y * 3 + 2] - p[x * 3 + 2], l = Math.hypot(ex, ey, ez) || 1e-6, j = E.get(W[y] * np + W[x]); d[k] = -1; if (j === undefined || l < 0.004) continue;
        const s = j - (j % 3), x2 = I[s + ((j % 3) + 1) % 3], y2 = I[j], z2 = I[s + ((j % 3) + 2) % 3]; let ax = n[x * 3] + n[y * 3], ay = n[x * 3 + 1] + n[y * 3 + 1], az = n[x * 3 + 2] + n[y * 3 + 2], bx = n[x2 * 3] + n[y2 * 3], by = n[x2 * 3 + 1] + n[y2 * 3 + 1], bz = n[x2 * 3 + 2] + n[y2 * 3 + 2]; const la = Math.hypot(ax, ay, az) || 1, lb = Math.hypot(bx, by, bz) || 1, co = (ax * bx + ay * by + az * bz) / la / lb; if (co > 0.955) continue;
        const cx = p[z * 3] - p[x * 3], cy = p[z * 3 + 1] - p[x * 3 + 1], cz = p[z * 3 + 2] - p[x * 3 + 2]; d[k] = Math.hypot(ey * cz - ez * cy, ez * cx - ex * cz, ex * cy - ey * cx) / l; const dehors = (p[z2 * 3] - p[x * 3]) * ax + (p[z2 * 3 + 1] - p[x * 3 + 1]) * ay + (p[z2 * 3 + 2] - p[x * 3 + 2]) * az; vb[k * 4] = bx / lb; vb[k * 4 + 1] = by / lb; vb[k * 4 + 2] = bz / lb; vb[k * 4 + 3] = dehors < 0 ? 1 : -1;
      }
      for (let k = 0; k < 3; k++) { const s = g[k], o = v * 40; F32[o / 4] = p[s * 3]; F32[o / 4 + 1] = p[s * 3 + 1]; F32[o / 4 + 2] = p[s * 3 + 2]; for (let c = 0; c < 3; c++) I8[o + 12 + c] = n[s * 3 + c] * 127; I8[o + 15] = a[s] >> 1; U16[o / 2 + 8] = u[s * 2] * 65535; U16[o / 2 + 9] = u[s * 2 + 1] * 65535; for (let c = 0; c < 3; c++) U16[o / 2 + 10 + c] = d[c] < 0 ? 65535 : (k === (c + 2) % 3 ? Math.min(15.9, d[c]) / 16 : 0) * 65535; U16[o / 2 + 13] = q.t; for (let c = 0; c < 12; c++) I8[o + 28 + c] = vb[c] * 127; v++; }
    }
  }
  return { B: U8, n: v };
}
/** Le modèle, prêt pour le moteur. genre 9 : ce programme-ci. */
export function poser(E, nom, noms, u = {}, garde = null) {
  const g = E.g, m = maillage(noms, garde), a = g.createVertexArray(), b = g.createBuffer(); g.bindVertexArray(a); g.bindBuffer(g.ARRAY_BUFFER, b); g.bufferData(g.ARRAY_BUFFER, m.B, g.STATIC_DRAW); const A = (k, n, t, norm, o) => { g.enableVertexAttribArray(k); g.vertexAttribPointer(k, n, t, norm, 40, o); }; A(0, 3, g.FLOAT, false, 0); A(1, 4, g.BYTE, true, 12); A(2, 2, g.UNSIGNED_SHORT, true, 16); A(3, 4, g.UNSIGNED_SHORT, true, 20); A(4, 4, g.BYTE, true, 28); A(10, 4, g.BYTE, true, 32); A(11, 4, g.BYTE, true, 36);
  E.exemplairesSur(a); g.bindVertexArray(null); let r = 0; const P = new Float32Array(m.B.buffer), N = { P, N: new Int8Array(m.B.buffer), nv: m.n, kp: 10, kn: 40, on: 12 }; for (let i = 0; i < m.n; i++) r = Math.max(r, Math.hypot(P[i * 10], P[i * 10 + 1], P[i * 10 + 2])); const niv = [{ i: null, n: m.n }, ...[0.03, 0.10].map((p) => E.liste(grossir(N, null, p), m.n))]; return (E.modeles[nom] = { a, niv, r, mil: [0, 0, 0], dem: 1, u: { uSale: 0.7, uUse: 1, uChant: 0.010, uPeint: [0.5, 0.25, 0.05], uCamp: [0.36, 0.36, 0.35], uLueur: [0.42, 0.9, 1], uEmis: [0, 0, 0], ...u }, genre: 9 });
}
export const DESSINS = SYNTY.images;
