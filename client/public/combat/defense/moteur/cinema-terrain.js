// D1711 : la terre garde la bataille. Chaque impact creuse un vrai cratère, avec son bourrelet, sa terre retournée et sa suie ; il reste jusqu'à la fin.
// La carte graphique tient une seule image de ce qui a été creusé (moteur : creuse), que le sol lit en un point ; ici, la même forme en
// calcul, pour que les engins, les épaves et les débris suivent le relief. Les deux profils doivent rester identiques.
import { peintRoute } from '../../cinema-abords.js';
const MOU = 3.2, CASE = .75, cle = (x, z) => (Math.floor(x / CASE) + 4000) * 4096 + Math.floor(z / CASE) + 2000;
/** Un creux n'est jamais plus profond que 1 / MOU : deux obus au même endroit élargissent le trou, ils ne percent pas le sol. */
const mou = (h) => h / (1 + Math.abs(h) * MOU);
const bord = (a, p) => 1 + .07 * Math.sin(3 * a + p) + .06 * Math.sin(5 * a + p * 2.3) + .035 * Math.sin(9 * a + p * 4.1);

export class Crateres {
  constructor() { this.g = new Map(); this.file = []; this.n = 0; }
  /** x, z, rayon jusqu'au bourrelet, profondeur ; suie, terre retournée (0 à 1), t : l'instant, 0 pour un vieux cratère. */
  pose(x, z, R, D, { suie = 1, terre = 1, t = 0, p = (this.n * 2.399) % 6.283 } = {}) {
    this.n++; this.file.push([x, z, R, D, p, suie, terre, t ? t + 1 : 0]); if (Math.abs(D) < .004) return; const m = R * 1.8, c = { x, z, R, D, p, m: m * m }, vus = new Set();
    for (let i = x - m; i < x + m + CASE; i += CASE) for (let j = z - m; j < z + m + CASE; j += CASE) { const k = cle(Math.min(i, x + m), Math.min(j, z + m)); if (vus.has(k)) continue; vus.add(k); const L = this.g.get(k); if (L) L.push(c); else this.g.set(k, [c]); }
  }
  h(x, z) {
    const L = this.g.get(cle(x, z)); if (!L) return 0; let s = 0;
    for (const c of L) { const X = x - c.x, Z = z - c.z, q = X * X + Z * Z; if (q > c.m) continue; const d = Math.sqrt(q) / (c.R * bord(Math.atan2(Z, X), c.p)), e = (d - 1.05) / (d < 1.05 ? .16 : .34); s += c.D * (.30 * Math.exp(-e * e) - (d < 1 ? (1 - d * d) ** 1.15 : 0)); }
    return mou(s);
  }
}

/** Chaque cratère est un carré posé à plat ; les creux s'ajoutent, l'instant le plus récent gagne (quatrième voie). */
export const CREUSE_V = `#version 300 es
precision highp float;layout(location=0)in vec4 iA;layout(location=1)in vec4 iB;uniform vec4 uTraceR;out vec2 vU;flat out vec4 vI;flat out float vD;
void main(){vec2 q=vec2[4](vec2(-1.,-1.),vec2(1.,-1.),vec2(-1.,1.),vec2(1.,1.))[gl_VertexID]*2.7;vU=q;vI=iB;vD=iA.w;gl_Position=vec4((iA.xy+q*iA.z-uTraceR.xy)*uTraceR.zw*2.-1.,0.,1.);}`;
export const CREUSE_F = `#version 300 es
precision highp float;in vec2 vU;flat in vec4 vI;flat in float vD;uniform sampler2D uBruit;out vec4 o;
void main(){float p=vI.x,a=atan(vU.y,vU.x),L=length(vU),d=L/(1.+.07*sin(3.*a+p)+.06*sin(5.*a+p*2.3)+.035*sin(9.*a+p*4.1)),e=(d-1.05)/(d<1.05?.16:.34);
  vec2 w=mat2(cos(p),sin(p),-sin(p),cos(p))*vU;w+=(texture(uBruit,w*.47+p*.6).rg-.5)*1.1; // tourné et troublé : sans cela, les taches ont des bords droits
  float n=texture(uBruit,w*.19+p).r,m=texture(uBruit,w*.71+p*1.7).r,r=texture(uBruit,vU/max(L,.001)*.21+p*.37).g; // r : les gerbes, en rayons
  float h=vD*(.30*exp(-e*e)-pow(max(0.,1.-d*d),1.15))+vD*(m-.5)*.34*smoothstep(1.9,1.1,d)*smoothstep(.1,.7,d);
  float f=texture(uBruit,vU*2.3+p).r-.5,ray=smoothstep(.47,.70,r+f*.25),x=d+(n-.5)*.8+(m-.5)*.7+f*.5,fin=smoothstep(2.62,2.05,L),s=fin*vI.y*(.80*smoothstep(1.10,.45,x)+.55*smoothstep(.95+.35*vI.y+.95*ray,.75+.25*ray,x+f*.4)),t=fin*vI.z*clamp(smoothstep(1.70,1.25,x)+ray*smoothstep(2.5,1.6,x)*.9,0.,1.);
  o=vec4(h,s,t,s+t>.02?vI.w:0.);}`;
/** Ce que le sol lit : r hauteur, g suie, b terre retournée, a l'instant de l'impact (+ 1). Pour la course du train, l'image tourne sur elle-même. */
export const OUVERT = `uniform sampler2D uOuv,uOuvL;uniform vec4 uOuvR,uOuvLR;vec4 ouv(vec2 q){vec2 u=(q-uOuvR.xy)*uOuvR.zw;if(min(u.x,u.y)>.004&&max(u.x,u.y)<.996)return textureLod(uOuv,u,0.);return textureLod(uOuvL,(q-uOuvLR.xy)*uOuvLR.zw,0.);}
`;
export const LIT_CREUX = OUVERT + `uniform sampler2D uCrat;uniform vec4 uTraceR;uniform float uTourne;
vec4 crat(vec2 q){vec2 u=(q-uTraceR.xy)*uTraceR.zw;if(uTourne>.5)u.x=abs(q.x-uOeil.x)<38.?fract(u.x):-1.;vec4 c=u.x<.003||u.y<.003||u.x>.997||u.y>.997?vec4(0.):textureLod(uCrat,u,0.);c.r/=1.+abs(c.r)*${MOU};vec4 o=ouv(q);return vec4(c.r+o.r,c.g+o.g,max(c.b,o.b),c.a);}
`;

/** Ce que le lieu a déjà vécu : de vieux cratères comblés par le sable, une piste vers la porte, des ornières. r : hasard propre au lieu. */
export function passe(B, M, r) {
  peintRoute(B, M);
  const s = B.s, G = B.sol.long, ec = .45 + .55 * B.ech, C = B.crat, X0 = G ? G[0] + 45 : -24, X1 = G ? G[1] - 45 : 24, nu = s?.genre === 'ruche' ? 13 : 0;
  const libre = (x, z, m) => !(s && Math.hypot(x - s.x, z - s.z) < Math.max(s.r * 1.12, nu) + m) && !(B.tr && Math.abs(z - B.cz) < 2.2 + m) && !B.eau?.(x, z) && !(B.sol.lac && B.sol.mouille(x, z)) && !B.tous.some((e) => e.fixe && Math.hypot(e.x - x, e.z - z) < m + .9);
  const n = G ? Math.round((X1 - X0) / 9) : 15; for (let i = 0; i < n; i++) { const cx = X0 + r() * (X1 - X0), cz = -12 + r() * 24, k = 1 + ((r() * 3.4) | 0); for (let j = 0; j < k; j++) { const R = (.24 + r() ** 2.2 * .85) * ec, a = r() * 6.283, d = j ? (1.1 + r() * 2.4) * ec : 0, x = cx + Math.cos(a) * d, z = cz + Math.sin(a) * d; if (libre(x, z, R * 1.6)) C.pose(x, z, R, R * (.17 + r() * .11), { suie: .12 + r() * .22, terre: .22 + r() * .30, p: r() * 6.283 }); } }
  if (G || B.sol.lac) return;
  // les ornières : deux roues, une trajectoire qui serpente, plus pâles là où le vent les a comblées
  const piste = (x0, z0, x1, z1, k, f, p, V) => { const L = Math.hypot(x1 - x0, z1 - z0), m = V ? V.length - 1 : Math.round(L / .34), at = (i) => { if (V) return V[i]; const u = i / m; return [x0 + (x1 - x0) * u, z0 + (z1 - z0) * u + Math.sin(u * 5.1 + p) * Math.sin(u * Math.PI) * 1.9]; }; for (let i = 0; i < m; i++) { const [x, z] = at(i), [u, v] = at(i + 1), a = Math.atan2(-(v - z), u - x), w = f * (.55 + .45 * Math.sin(i * .21 + p * 3) * Math.sin(i * .077 + p)); if (!libre(x, z, 0) && Math.hypot(x - (s?.x || 0), z - (s?.z || 0)) < (s?.r || 0)) continue; M.marque(x, z, a, i * .5, .19, k * .62, 1, w * .5); for (const c of [1, -1]) M.marque(x + Math.sin(a) * c * k * .46, z + Math.cos(a) * c * k * .46, a, i % 2 ? .3 : .8, .185, k * .095, 3, w); } };
  // D1732 : elles suivent la chaussée et le chemin de l'aire (cinema-abords.js) ; une autre coupe à travers la plaine
  const V = [1, 2].map((g) => (B.route || []).filter((q) => q[3] === g)); if (V[0].length) piste(0, 0, 0, 0, .36 * ec + .1, .62, r() * 6, V[0]); if (V[1].length) piste(0, 0, 0, 0, .30 * ec + .1, .5, r() * 6, V[1]);
  if (s && !nu) piste(s.x - s.r * 1.3, s.z + (r() < .5 ? 1.6 : -1.6), -22, (r() < .5 ? 1 : -1) * 15, .32 * ec + .1, .42, r() * 6);
  else { piste(-14 + r() * 8, -15.5, 4 + r() * 12, 17, .40, .36, r() * 6); }
}
