// D1726 : les créatures de l'Essaim dans le replay en 3D. Des formes simples fondues entre elles, comme avant (D1466), avec trois outils
// de plus : la plaque à ourlet (une carapace a une épaisseur et une lèvre), la gaine (la même chose le long d'un membre) et les détails
// attachés (une dent suit son crâne : elle ne coûte pas un os de plus à chaque image).
// Matières : 0 chair, 1 chitine, 2 corne, 3 glande, 4 œil, 6 membrane d'aile. x vers l'avant, y vers le haut, s = -1 ou 1 pour le côté.
const PI = Math.PI, T = [-1, 1], mel = (a, b, t) => a + (b - a) * t, m3 = (a, b, t) => a.map((v, i) => v + (b[i] - v) * t), plus = (a, x, y, z) => [a[0] + x, a[1] + y, a[2] + z];
/** Combien de formes au plus, et celles qui sont des segments (deux bouts) plutôt que des volumes centrés. */
export const NF = 640, segment = (c) => c[0] % 6 === 0 || c[0] === 7;

export function forme() {
  const L = []; let p; const pose = (A, B, C, D) => { const s = [A, B, C, D]; if (p !== undefined) s.p = p; L.push(s); return f; };
  const f = { L,
    cone: (a, b, ra, rb, m, k = 0, lu = 0) => pose([...a, ra], [...b, rb], [0, m, k, -10 - lu], [0, 0, 0, 0]),
    ell: (c, r, m, k = 0, g = [0, 0, 0], lu = 0) => pose([...c, 0], [...r, 0], [1, m, k, -10 - lu], [...g, 0]),
    /** carapace : la calotte d'un ellipsoïde, coupée à la hauteur `bas`, d'épaisseur e, avec sa lèvre */
    plaque: (c, r, g, e, bas = 0, m = 1) => pose([...c, 0], [...r, e], [1, m, 0, bas], [...g, 0]),
    /** la même chose autour d'un membre, du côté `vers` */
    gaine: (a, b, ra, rb, vers, e, bas = 0, m = 1) => pose([...a, ra], [...b, rb], [7, m, 0, bas], [...vers, e]),
    /** un tronçon plat : lame (ep : épaisseur relative) ou membrane couchée */
    lame: (a, b, wa, wb, m, ep, couche = 0, k = .006) => pose([...a, wa], [...b, wb], [6, m, k, -10], [ep, couche, 0, 0]),
    /** tout ce que fn ajoute suit la dernière forme posée, sans os à lui */
    sur: (fn) => { const av = p; if (av === undefined) p = L[L.length - 1].p ?? L.length - 1; fn(f); p = av; return f; },
    /** corne courbe de a à c, tirée vers b */
    corne: (a, b, c, r, n = 3, m = 2, k = .012) => { const P = (t) => m3(m3(a, b, t), m3(b, c, t), t), R = (t) => r * Math.pow(1 - t, .75) + .0015; for (let i = 0; i < n; i++) f.cone(P(i / n), P((i + 1) / n), R(i / n), R((i + 1) / n), m, i ? .004 : k); return f; },
  };
  return f;
}

/** Le programme qui mesure, colore et range chaque point. uCara, uBord, uChair : les teintes de l'espèce. */
export const GLSL = `layout(std140) uniform Formes{vec4 A[${NF}];vec4 B[${NF}];vec4 C[${NF}];vec4 D[${NF}];};uniform int N,uZero;uniform vec3 uGlande,uCara,uBord,uChair,uIris;uniform float uRel;
float h3(vec3 p){p=fract(p*.3183099+.1);p*=17.;return fract(p.x*p.y*p.z*(p.x+p.y+p.z));}
float br(vec3 x){vec3 i=floor(x),f=fract(x);f=f*f*(3.-2.*f);return mix(mix(mix(h3(i),h3(i+vec3(1,0,0)),f.x),mix(h3(i+vec3(0,1,0)),h3(i+vec3(1,1,0)),f.x),f.y),mix(mix(h3(i+vec3(0,0,1)),h3(i+vec3(1,0,1)),f.x),mix(h3(i+vec3(0,1,1)),h3(i+vec3(1,1,1)),f.x),f.y),f.z);}
float fbm(vec3 p){float a=.5,s=0.;for(int i=uZero;i<5;i++){s+=a*br(p);p=p*2.03+7.1;a*=.5;}return s;}
float cone(vec3 p,vec3 a,vec3 b,float r1,float r2){vec3 ba=b-a;float l2=dot(ba,ba),rr=r1-r2,a2=l2-rr*rr,il2=1./l2;vec3 pa=p-a;float y=dot(pa,ba),z=y-l2;vec3 xv=pa*l2-ba*y;float x2=dot(xv,xv),y2=y*y*l2,z2=z*z*l2,k=sign(rr)*rr*rr*x2;
  if(sign(z)*a2*z2>k)return sqrt(x2+z2)*il2-r2;if(sign(y)*a2*y2<k)return sqrt(x2+y2)*il2-r1;return(sqrt(x2*a2*il2)+y*rr)*il2-r1;}
float ell(vec3 p,vec3 r){float k0=length(p/r),k1=length(p/(r*r));return k0<1e-4?-min(r.x,min(r.y,r.z)):k0*(k0-1.)/k1;}
vec3 tourne(vec3 p,vec3 g){float c=cos(g.x),s=sin(g.x);p.xy=vec2(p.x*c+p.y*s,p.y*c-p.x*s);c=cos(g.y);s=sin(g.y);p.xz=vec2(p.x*c+p.z*s,p.z*c-p.x*s);c=cos(g.z);s=sin(g.z);p.yz=vec2(p.y*c+p.z*s,p.z*c-p.y*s);return p;}
/* une carapace : x, l'écart à sa face du dehors ; y, la hauteur au-dessus de sa lèvre */
vec2 coque(int i,vec3 p){if(int(C[i].x)==1){vec3 q=tourne(p-A[i].xyz,D[i].xyz);return vec2(ell(q,B[i].xyz),q.y-C[i].w*B[i].y);}
  vec3 a=A[i].xyz,ba=B[i].xyz-a,pa=p-a;float l=dot(ba,ba),h=clamp(dot(pa,ba)/l,0.,1.),r=mix(A[i].w,B[i].w,h)*(1.+.10*sin(3.14159*h));vec3 ax=ba/sqrt(l),o=normalize(D[i].xyz-ax*dot(D[i].xyz,ax)),q=pa-ba*h;return vec2(length(q)-r,dot(q,o)-C[i].w*r);}
float prim(int i,vec3 p){int t=int(C[i].x);if(t==0)return cone(p,A[i].xyz,B[i].xyz,A[i].w,B[i].w);
  if(t==6){vec3 a=A[i].xyz,ba=B[i].xyz-a,pa=p-a;float l=dot(ba,ba),h=clamp(dot(pa,ba)/l,0.,1.);vec3 n=normalize(cross(ba,vec3(0.,1.,0.))+vec3(0.,0.,1e-5)),u=normalize(cross(n,ba)),q=pa-ba*h;if(D[i].y>.5){vec3 s=n;n=u;u=s;}float w=mix(A[i].w,B[i].w,h),lo=length(q-n*dot(q,n)-u*dot(q,u));vec2 v=vec2(length(vec2(dot(q,u),lo)),dot(q,n)),r=vec2(w,max(w*D[i].x+.0025,D[i].y*.0095));float x=length(v/r),y=length(v/(r*r));return x*(x-1.)/max(y,1e-3);}
  if(t==7||C[i].w>-9.){vec2 c=coque(i,p);float e=t==7?D[i].w:B[i].w;return min(max(c.x,-c.y),length(vec2(c.x+e*.5,c.y))-e*.66);}
  return ell(tourne(p-A[i].xyz,D[i].xyz),B[i].xyz);}
int mat;float ecart; /* la forme la plus proche, et de combien elle devance la suivante */
float scene(vec3 p){float d=1e5,m=1e5,m2=1e5;int mm=0;for(int i=uZero;i<N;i++){float q=prim(i,p),k=C[i].z;if(q<m){m2=m;m=q;mm=i;}else m2=min(m2,q);if(k>0.){float h=max(k-abs(d-q),0.)/k;d=min(d,q)-h*h*k*.25;}else d=min(d,q);}mat=mm;ecart=m2-m;return d;}
bool blinde(int i){int t=int(C[i].x);return t==7||(t==1&&C[i].w>-9.);}
float carte(vec3 p){float d=scene(p);if(d>.05*uRel)return d;int i=mat,t=int(C[i].x),m=int(C[i].y)&31;vec3 q=p/uRel;float n=fbm(q*7.),r=0.;
  if(m==0){r=.007*(n-.45);if(t==0){ /* la chair : des faisceaux couchés le long du membre */ vec3 a=A[i].xyz,ba=B[i].xyz-a,pa=p-a;float l=length(ba),g=max(A[i].w,B[i].w)/uRel;vec3 ax=ba/l,u=normalize(cross(ax,vec3(.13,.31,.94))),v=cross(ax,u);float an=atan(dot(pa,v),dot(pa,u)),h=dot(pa,ax)/l,s=.5+.5*sin(an*6.+n*4.5+h*1.6);r+=smoothstep(0.,.035,ecart/uRel)*min(g*.10,.010)*(s*s-.4);}else r+=smoothstep(0.,.035,ecart/uRel)*.012*(fbm(q*vec3(7.,20.,20.))-.45);}
  else if(m==1){if(blinde(i)){ /* une plaque : la lèvre lisse, un sillon, des stries de croissance qui s'effacent vers le dôme */ float s=coque(i,p).y/uRel,k=smoothstep(.012,.032,s),st=abs(fract(s*34.+n*1.1)-.5)*2.;r=-.0035*smoothstep(.008,.018,s)*smoothstep(.034,.022,s)+k*(.0040*(st-.5)*smoothstep(.16,.03,s)+(t==1?.016*(fbm(q*vec3(6.,19.,19.)+n)-.45):.006*(n-.45))+.005*(fbm(q*26.)-.45));}else r=.008*(n-.45)+.004*(fbm(q*24.)-.45);}
  else if(m==2)r=int(C[i].x)==6?.0022*(fbm(q*vec3(16.,16.,30.))-.45):.0025*sin(dot(q,vec3(80.,60.,50.))+n*6.);
  else if(m==3)r=.006*(n-.45);
  return d-r*uRel;}
void habit(vec3 p,vec3 no,out vec3 a,out float lu,out float ma){scene(p);int i=mat,t=int(C[i].x),m=int(C[i].y)&31;vec3 q=p/uRel;float n1=fbm(q*6.+3.),n2=fbm(q*13.),bas=smoothstep(0.,.35,q.y),h=0.;lu=0.;ma=float(m);
  vec3 z=abs(B[i].xyz-A[i].xyz);bool sg=t==0||t==6||t==7;if(sg){ma+=z.y>z.x&&z.y>z.z?32.:z.z>z.x?64.:0.;vec3 ba=B[i].xyz-A[i].xyz;h=clamp(dot(p-A[i].xyz,ba)/dot(ba,ba),0.,1.);}
  if(m==0){a=mix(uChair*.28,uChair*1.15,n1)*(.7+.6*n2)*(.62+.38*bas);a=mix(a,uChair*vec3(.55,.62,1.05),smoothstep(.45,.70,fbm(q*2.3+9.))*.6);a*=mix(1.12,.80,smoothstep(-.2,.8,no.y));lu=-10.-C[i].w;}
  else if(m==1){a=mix(uCara*.38,uCara*1.45,smoothstep(.28,.76,n1))*(.80+.40*n2);if(blinde(i)){float s=coque(i,p).y/uRel;a*=mix(1.45,.80,smoothstep(.01,.12,s))*mix(1.25,.70,smoothstep(.40,.62,fbm(q*vec3(6.,19.,19.)+fbm(q*7.))));a=mix(a,uBord*(.50+.9*n2),smoothstep(.026,.004,s+(n2-.5)*.024)*(t==1?.90:.55));}else a*=mix(.75,1.30,h);}
  else if(m==2){float r=.02;if(sg)r=mix(A[i].w,B[i].w,h);a=mix(vec3(.600,.465,.320),vec3(.080,.046,.040),smoothstep(.003,.040,r/uRel+(n1-.5)*.026))*(.70+.60*n2);
    if(t==6&&D[i].y<.5){ /* la faux : laquée à la racine et sur le dos, ambrée au milieu, ivoire au fil et à la pointe */ vec3 ba=B[i].xyz-A[i].xyz,nn=normalize(cross(ba,vec3(0.,1.,0.))+vec3(0.,0.,1e-5)),u=normalize(cross(nn,ba));float w=mix(A[i].w,B[i].w,h),s=dot(p-A[i].xyz-ba*h,u)/w,l=1.-smoothstep(.008,.060,r/uRel+(n1-.5)*.012),f=clamp(l*.75+smoothstep(.15,-.85,s)*.62-.16,0.,1.);a=mix(mix(vec3(.055,.028,.032),vec3(.290,.150,.080),smoothstep(0.,.45,f)),vec3(.740,.590,.420),smoothstep(.40,1.,f))*(.82+.36*n2);}}
  else if(m==3){a=uGlande*.30;lu=.55-10.-C[i].w;}else if(m==4){a=uIris;lu=1.;}
  else a=mix(vec3(.16,.050,.050),vec3(.30,.13,.09),n1);lu=clamp(lu,0.,1.);}
/* les deux os les plus proches (l'os d'une forme : C.y / 32). Le poids du second s'efface quand un troisième arrive à sa hauteur : sans
   cela, deux points voisins changent d'os d'un coup et la peau se troue là où trois muscles se rejoignent. */
vec4 os(vec3 p){float d0=9.,d1=9.,d2=9.;int i0=0,i1=0;for(int i=uZero;i<N;i++){float q=prim(i,p);int b=int(C[i].y)>>5;if(b==i0&&d0<9.)d0=min(d0,q);else if(q<d0){if(b!=i1)d2=d1;d1=d0;i1=i0;d0=q;i0=b;}else if(b==i1&&d1<9.)d1=min(d1,q);else if(q<d1){d2=d1;d1=q;i1=b;}else d2=min(d2,q);}
  float o=max(d0,0.),u=smoothstep(.07,0.,d1-o),v=smoothstep(.07,0.,d2-o);return vec4(float(i0),float(i1),(u-v)/(1.-v+u-v+1e-3),0.);}`;

/** Une faux : une seule lame de A à C, tirée vers B, rigide ; w largeur à la racine. Rend le point à t. */
const faux = (f, A, B, C, w, e = .30, n = 6) => { const P = (t) => m3(m3(A, B, t), m3(B, C, t), t), W = (t) => w * Math.pow(1 - t, .62) * (1 + .35 * Math.sin(PI * Math.min(1, t * 1.6))) + .0015; f.lame(P(0), P(1 / n), W(0), W(1 / n), 2, e).sur(() => { for (let i = 1; i < n; i++) f.lame(P(i / n), P((i + 1) / n), W(i / n), W((i + 1) / n), 2, e); }); return P; };

/** Patte : hanche, cuisse en faisceaux sous sa gaine, genou à éperon, tibia blindé, lame au mollet, griffes. Au sol pendant `sur` du cycle, le pied recule de `pas`. */
export function patte(f, h, s, pied, ph, pas, lev, R, o) {
  const t = ((ph % 1) + 1) % 1, S = o.sur || .55, sur = t < S, u = sur ? t / S : (t - S) / (1 - S), x = pied[0] + pas * (sur ? .5 - u : u - .5), y = sur ? 0 : Math.sin(u * PI) * lev, z = pied[1] * s, [r0, r1, r2, r3] = R, e = o.e ?? r1 * .30;
  const H = [h[0], h[1], h[2] * s], P = [x, y + r3, z], M = [mel(H[0], x, .42) + (o.av || 0), Math.max(H[1], y) + (o.genou ?? .2) + y * .4, mel(H[2], z, o.ec ?? .52)], Q = plus(m3(H, M, .50), 0, .012, 0), I = plus(m3(M, P, .40), (M[0] - P[0]) * .10 + .018, .02, s * .040), sol = (d) => Math.max(.004, P[1] - d);
  f.ell(H, [r0 * 1.30, r0 * 1.12, r0 * 1.20], 0, .07); f.cone(H, Q, r0 * .78, r0 * 1.06, 0, .045);
  f.cone(Q, M, r0 * 1.02, r1 * .74, 0, .025).sur(() => { f.cone(plus(m3(H, M, .22), -r0 * .55, -r0 * .20, 0), plus(m3(H, M, .84), -r1 * .55, -r1 * .1, 0), r0 * .56, r1 * .42, 0, .03); f.gaine(plus(m3(H, M, .24), 0, r0 * .12, s * r0 * .10), plus(M, (M[0] - H[0]) * .06, r1 * .30, (M[2] - H[2]) * .08), r0 * 1.10, r1 * 1.02, [.10, .90, s * .55], e, -.05); });
  f.cone(M, I, r1 * .66, r1 * .80, 0, .012).sur(() => { f.ell(M, [r1 * .92, r1 * .94, r1 * .84], 1, .008); f.corne(plus(M, -r1 * .1, r1 * .5, 0), plus(M, -.015, r1 + (o.epine ?? .08) * .7, s * .015), plus(M, -.055, r1 + (o.epine ?? .08) * 1.15, s * .035), r1 * .52, 2); f.gaine(plus(M, r1 * .10, -r1 * .35, 0), plus(I, r1 * .12, 0, 0), r1 * .98, r1 * 1.10, [.85, .30, s * .50], e, -.15); });
  f.cone(I, P, r1 * .84, r2 * .55, 1, .010).sur(() => { const b = m3(I, P, .10), c = m3(I, P, .62); f.corne(plus(b, -r1 * .3, 0, 0), plus(b, -r1 * 1.7, .004, s * .008), plus(c, -r1 * 1.45, -.004, s * .018), r1 * .50, 3, 2, .008); f.gaine(plus(I, r1 * .10, r1 * .1, 0), plus(m3(I, P, .70), r1 * .10, 0, 0), r1 * .98, r2 * .66, [.85, .20, s * .45], e * .85, -.10); });
  const g = (o.griffe ?? .06) * 1.35; f.corne(P, plus(P, g * .75, .012, s * .010), [P[0] + g * 1.15, sol(r3), P[2] + s * .040], r2 * .62, 2, 2, .004); f.L[f.L.length - 1].p = f.L.length - 2; f.sur(() => { f.corne(P, plus(P, g * .70, .010, -s * .012), [P[0] + g * 1.0, sol(r3), P[2] - s * .034], r2 * .54, 2, 2, .004); f.corne(P, plus(P, -g * .5, .006, 0), [P[0] - g * .72, sol(r3), P[2] + s * .008], r2 * .52, 2, 2, .008); });
}

/** Grouillant : coureur bas et sec, deux faux portées haut, crâne long sous une seule écaille. */
const gru = { gl: [1., .16, .30], cara: [.076, .037, .034], bord: [.50, .285, .145], chair: [.235, .062, .098], iris: [1., .50, .10], f(e) {
  const f = forme(), md = e.m, w = md ? 0 : e.marche ? e.t : 0, B = .34 + (md ? -.14 : e.marche ? Math.sin(e.t * 4 * PI) * .018 : Math.sin(e.t * 2 * PI) * .012), at = e.marche || md ? 0 : Math.sin(e.t * 2 * PI), dos = e.marche ? Math.sin(e.t * 2 * PI) * .03 : 0, gu = e.gu ?? (at * .5 + .5) * .5;
  f.ell([-.36, B, 0], [.23, .130, .150], 0, .02).ell([-.12, B - .005, 0], [.17, .082, .096], 0, .10).ell([.14, B + .060, 0], [.23, .180, .180], 0, .10).sur(() => T.forEach((s) => [0, 1, 2].forEach((i) => f.cone([.10 + .075 * i, B + .13, s * .158], [.13 + .080 * i, B - .055, s * .118], .024, .015, 0, .022)))).ell([.36, B + .085, 0], [.14, .112, .112], 0, .09);
  T.forEach((s) => f.cone([-.48, B + .01, s * .09], [-.10, B - .01, s * .075], .055, .030, 0, .05));
  // la queue : quatre anneaux sous leurs gaines, un dard
  const q = [[-.55, B + .02, dos], [-.70, B + .06, dos * 1.6], [-.84, B + .14, dos * 2.2], [-.95, B + .26, dos * 2.6], [-1.00, B + .40, dos * 2.8]];
  for (let i = 0; i < 4; i++) f.cone(q[i], q[i + 1], .074 - .016 * i, .056 - .015 * i, 0, .02).sur(() => { f.gaine(m3(q[i], q[i + 1], .10), m3(q[i], q[i + 1], 1.12), .088 - .017 * i, .066 - .015 * i, [-.55, .85, 0], .017, -.10); f.corne(plus(q[i + 1], -.01, .035, 0), plus(q[i + 1], -.05, .085, 0), plus(q[i + 1], -.115, .100, 0), .022 - .003 * i, 2); if (i === 3) f.corne(q[4], plus(q[4], -.01, .10, 0), plus(q[4], .05, .185, 0), .026, 3); });
  // le dos : sept écailles qui se recouvrent, la lèvre vers l'arrière, une seule crête
  [[-.53, .010, .150, .108, .134, -.20], [-.40, .016, .170, .128, .160, -.26], [-.26, .016, .165, .118, .142, -.24], [-.12, .022, .165, .124, .148, -.20], [.02, .044, .180, .150, .182, -.22], [.17, .074, .190, .168, .204, -.24], [.32, .096, .160, .140, .170, -.24]].forEach(([x, y, a, b, c, g], i) => f.plaque([x, B + y, 0], [a, b, c], [g, 0, 0], .026, -.10).sur(() => { const k = .055 + .020 * (3 - Math.abs(i - 3.5)); f.corne([x - .05, B + y + b * .92, 0], [x - .11, B + y + b + k * .80, 0], [x - .22, B + y + b + k * 1.1, 0], .030, 3); }));
  // la tête
  const hx = .56, hy = B + .095 + (md ? -.09 : at * .02);
  f.cone([.38, B + .09, 0], [hx - .04, hy, 0], .084, .070, 0, .05, .25);
  f.ell([hx + .02, hy - .004, 0], [.160, .070, .084], 0, .04, [-.16, 0, 0]).sur(() => {
    f.plaque([hx - .165, hy + .040, 0], [.185, .102, .142], [-.36, 0, 0], .026, -.05); f.plaque([hx - .015, hy + .022, 0], [.175, .090, .110], [-.38, 0, 0], .022, -.02); f.plaque([hx + .115, hy - .008, 0], [.125, .060, .070], [-.50, 0, 0], .018, -.02);
    f.corne([hx - .23, hy + .14, 0], [hx - .34, hy + .23, 0], [hx - .49, hy + .22, 0], .036, 3); f.cone([hx - .10, hy + .118, 0], [hx + .09, hy + .050, 0], .024, .012, 1, .020); f.cone([hx + .06, hy + .050, 0], [hx + .215, hy - .010, 0], .018, .010, 1, .012); T.forEach((s) => f.cone([hx - .10, hy + .092, s * .060], [hx + .085, hy + .026, s * .058], .020, .012, 1, .014));
    T.forEach((s) => {
      f.corne([hx - .22, hy + .075, s * .110], [hx - .33, hy + .13, s * .20], [hx - .49, hy + .12, s * .17], .034, 3);
      f.ell([hx + .062, hy - .034, s * .090], [.035, .018, .020], 4, 0, [-.30, 0, 0]); f.ell([hx + .000, hy - .014, s * .099], [.023, .014, .016], 4, 0, [-.30, 0, 0]); f.ell([hx + .116, hy - .046, s * .071], [.019, .012, .014], 4, 0, [-.36, 0, 0]);
      f.cone([hx + .02, hy - .034, s * .046], [hx + .20, hy - .050, s * .022], .034, .020, 0, .018); [.045, .085, .125, .160, .190].forEach((k, i) => f.cone([hx + k, hy - .056 - .006 * i, s * (.055 - .007 * i)], [hx + k + .010, hy - .096 - .003 * i, s * (.052 - .007 * i)], .0095, .0012, 2, .004));
      f.corne([hx - .055, hy - .070, s * .082], [hx + .10, hy - .085, s * .175], [hx + .27, hy - .085, s * .095], .028, 4); // les défenses
    });
    f.ell([hx + .070, hy - .070, 0], [.095, .024, .040], 3, .006, [-.16, 0, 0], -.30); });
  // la mâchoire, en deux moitiés qui s'écartent
  T.forEach((s) => { const j = -.050 * gu, A = [hx - .02, hy - .062, s * .056], C = [hx + .130, hy - .112 + j, s * (.060 + .020 * gu)], D = [hx + .265, hy - .082 + j * 1.4, s * (.018 + .030 * gu)]; f.cone(A, C, .034, .023, 1, .012).sur(() => { f.corne(C, m3(C, D, .55).map((v, i) => v + (i === 1 ? -.012 : 0)), D, .024, 3); [.35, .62, .88].forEach((k) => { const p = m3(A, C, k); f.cone(plus(p, 0, .014, -s * .004), plus(p, .012, .052, -s * .006), .009, .0012, 2, .004); }); }); });
  T.forEach((s) => {
    // la faux : l'épaule sous son écaille, le bras en deux faisceaux, le coude, la lame d'un seul tenant
    const lv = md ? -.25 : (e.lv || 0) + at * .10 + (e.marche ? Math.sin(e.t * 2 * PI + (s > 0 ? PI : 0)) * .03 : 0), A = [.24, B + .13, s * .15], C = [.28, B + .42 + lv * .5, s * .30], D = [.56, B + .56 + lv, s * .31], F = [.84, B + .40 + lv * 1.5, s * .285], G = [1.02, B + .02 + lv * 2, s * .23];
    f.ell(A, [.095, .088, .080], 0, .05).sur(() => f.plaque(plus(A, .005, .015, s * .012), [.125, .105, .098], [.15, 0, s * -.75], .020, .05));
    f.cone(A, C, .056, .044, 0, .03).sur(() => { f.cone(plus(m3(A, C, .18), .035, -.01, 0), plus(m3(A, C, .90), .025, 0, 0), .034, .026, 0, .02); f.gaine(plus(m3(A, C, .30), -.012, 0, s * .010), plus(m3(A, C, 1.06), -.010, 0, s * .006), .062, .058, [-.75, .30, s * .65], .015, -.05); f.corne(plus(C, -.02, .02, 0), plus(C, -.07, .08, s * .01), plus(C, -.08, .165, s * .025), .030, 3); });
    f.cone(C, D, .046, .036, 0, .012).sur(() => { f.gaine(m3(C, D, .02), m3(C, D, 1.02), .058, .048, [-.1, 1, s * .25], .015, -.15); f.corne(plus(D, 0, .02, 0), plus(D, .01, .07, 0), plus(D, .055, .110, 0), .022, 2); });
    const la = faux(f, D, plus(F, .14, .14, 0), G, .050, .28); f.sur(() => [.40, .56, .72].forEach((k) => { const p = la(k); f.corne(p, plus(p, -.045, -.012, 0), plus(p, -.085, -.055, 0), .015, 2); }));
    [-.36, .16].forEach((x, i) => patte(f, [x, B - .01, .12], s, [x + (i ? .20 : -.20) + (md ? (i ? .06 : -.06) : 0), md ? .62 : .47], e.course ? w + [0, .46][i] + (s > 0 ? .07 : 0) : e.marche ? w + ((i + (s > 0 ? 1 : 0)) % 2) * .5 : .27, e.course ? .62 : e.marche ? .52 : 0, e.course ? .20 : .17, i ? [.074, .046, .024, .014] : [.092, .054, .027, .016], { sur: e.course ? .38 : .55, genou: md ? .10 : .13, av: i ? .05 : -.07, epine: .07, ec: .62 }));
  }); return f.L; } };

/** Une écaille posée sur un volume : P le point de sa surface, n l'angle de sa normale (0 = l'avant, PI/2 = le haut), leve ce dont l'arrière se soulève. */
const tuile = (f, P, n, [a, b, c], leve, e, bas = .25, z = 0) => f.plaque([P[0] - Math.cos(n) * b * .80, P[1] - Math.sin(n) * b * .80, P[2] || 0], [a, b, c], [n - PI / 2 - leve, 0, z], e, bas);
/** Un point et sa normale sur le dessus d'un ellipsoïde couché (centre c, demi-axes a et b, penché de g), à l'angle u compté depuis l'avant. */
const dessus = (c, a, b, g, u) => { const x = a * Math.cos(u), y = b * Math.sin(u), nx = Math.cos(u) / a, ny = Math.sin(u) / b, C = Math.cos(g), S = Math.sin(g); return [[c[0] + x * C - y * S, c[1] + x * S + y * C, 0], Math.atan2(nx * S + ny * C, nx * C - ny * S)]; };

/** Cracheur : six pattes, une outre d'acide serrée par des côtes, un cou dressé, une collerette, une gueule à quatre crocs. */
const cra = { gl: [.50, 1., .08], cara: [.072, .042, .030], bord: [.48, .33, .130], chair: [.205, .062, .080], iris: [1., .62, .08], f(e) {
  const f = forme(), md = e.m, at = e.marche || md ? 0 : Math.max(0, Math.sin(e.t * 2 * PI)), B = .44 + (md ? -.22 : e.marche ? Math.sin(e.t * 4 * PI) * .02 : -at * .03), gon = e.gon ?? 1 + (e.marche || md ? 0 : .07 * Math.cos(e.t * 2 * PI)), mv = md ? -.16 : 0, gu = e.gu ?? at * .5;
  f.ell([.06, B, 0], [.29, .150, .185], 0).sur(() => T.forEach((s) => [0, 1, 2, 3].forEach((i) => f.cone([.24 - .13 * i, B + .02, s * .165], [.19 - .13 * i, B - .125, s * .070], .028, .016, 0, .02)))).ell([-.24, B + .01, 0], [.22, .130, .165], 0, .10);
  // l'outre : une grosse poche, deux bourses de côté, des pustules et ses écailles
  const O = [-.46, B + .20 + mv, 0], a = .35 * gon, b = .255 * gon;
  f.ell(O, [a, b, .26 * gon], 3, .05, [-.35, 0, 0]).sur(() => T.forEach((s) => { f.ell([-.24, B + .13 + mv, s * .20], [.105, .085, .075], 3, .03); f.ell([-.60, B + .15 + mv, s * .20], [.110, .100, .085], 3, .03); f.ell([-.42, B + .07 + mv, s * .215], [.075, .065, .055], 3, .025); f.ell([-.74, B + .21 + mv, s * .135], [.070, .065, .060], 3, .025); f.ell([-.50, B + .27 + mv, s * .225], [.060, .050, .045], 3, .02); }));
  [[.62, .150, .13, .150], [1.08, .175, .14, .175], [1.58, .185, .14, .180], [2.10, .175, .13, .165], [2.62, .140, .12, .140]].forEach(([u, p, q, c], i) => { const [P, n] = dessus(O, a, b, -.35, u); tuile(f, plus(P, 0, .012, 0), n, [p, q, c], .30, .030, .22).sur(() => { const k = .13 + .035 * (2 - Math.abs(i - 2)), d = (r, w) => [P[0] + Math.cos(n + w) * r, P[1] + Math.sin(n + w) * r, 0]; f.corne(d(-.01, 0), d(k * .6, .1), d(k, .55), .040, 3); }); });
  f.cone([-.74, B + .28 + mv, 0], [-.90, B + .33 + mv, 0], .080, .055, 0, .05).sur(() => { f.gaine([-.76, B + .29 + mv, 0], [-.93, B + .35 + mv, 0], .088, .062, [-.4, .9, 0], .018, -.1); f.corne([-.90, B + .33 + mv, 0], [-1.02, B + .38 + mv, 0], [-1.03, B + .56 + mv, 0], .048, 4); });
  // le cou : la gorge plissée devant, les écailles derrière
  const cx = .44 - at * .10, cy = B + .38 - at * .02 + (md ? -.36 : 0), N = [[.17, B + .01, 0], [.35, B + .11, 0], [.375, mel(B + .12, cy, .60), 0], [cx + .03, cy, 0]], R = [.170, .145, .112, .090];
  for (let i = 0; i < 3; i++) f.cone(N[i], N[i + 1], R[i], R[i + 1], 0, .07).sur(() => { const A = N[i], C = N[i + 1]; f.gaine(plus(m3(A, C, .06), -.012, 0, 0), plus(m3(A, C, 1.02), -.012, 0, 0), R[i] * 1.05, R[i + 1] * 1.10, [-.75, i ? .35 : 1, 0], .024, .28); [.25, .62].forEach((k) => { const p = m3(A, C, k), r = mel(R[i], R[i + 1], k); T.forEach((s) => f.cone(plus(p, r * .84, 0, 0), plus(p, r * .40, -.012, s * r * .80), .034, .022, 0, .034)); }); });
  // la collerette : trois doigts de carapace de chaque côté, qui s'ouvrent quand il crache
  T.forEach((s) => [0, 1, 2].forEach((i) => { const y = mel(B + .15, cy - .02, i / 2), o = .30 + .10 * gu - .030 * i, A = [.29 + .035 * i, y, s * .075], C = [.17 + .05 * i, y + .11 + .03 * i, s * o], D = [.07 + .055 * i, y + .20 + .04 * i, s * (o + .10)]; f.cone(A, C, .056, .034, 0, .03).sur(() => { f.gaine(m3(A, C, .10), m3(A, C, 1.05), .066, .044, [-.35, 1, s * .1], .016, -.12); f.corne(C, m3(C, D, .55).map((v, j) => v + (j === 1 ? .012 : 0)), D, .034, 3); }); }));
  // la tête
  const hx = cx + .15, hy = cy + .02;
  f.ell([hx - .02, hy, 0], [.165, .078, .098], 0, .06, [-.25, 0, 0]).sur(() => {
    f.plaque([hx - .175, hy + .070, 0], [.185, .100, .148], [-.46, 0, 0], .026, -.05); f.plaque([hx - .030, hy + .032, 0], [.170, .092, .122], [-.46, 0, 0], .022, -.02); f.plaque([hx + .098, hy - .012, 0], [.112, .060, .082], [-.60, 0, 0], .018, -.02);
    f.corne([hx - .23, hy + .16, 0], [hx - .33, hy + .28, 0], [hx - .49, hy + .30, 0], .040, 3); f.cone([hx - .11, hy + .125, 0], [hx + .075, hy + .046, 0], .024, .012, 1, .020);
    T.forEach((s) => {
      f.corne([hx - .22, hy + .125, s * .105], [hx - .33, hy + .22, s * .18], [hx - .47, hy + .23, s * .18], .034, 3); f.cone([hx - .10, hy + .100, s * .066], [hx + .070, hy + .022, s * .060], .020, .012, 1, .014);
      f.ell([hx + .036, hy - .024, s * .096], [.031, .017, .020], 4, 0, [-.38, 0, 0]); f.ell([hx - .022, hy - .002, s * .106], [.021, .013, .016], 4, 0, [-.38, 0, 0]); f.ell([hx + .086, hy - .044, s * .074], [.017, .011, .014], 4, 0, [-.42, 0, 0]); f.ell([hx - .062, hy + .020, s * .110], [.014, .010, .012], 4, 0, [-.38, 0, 0]);
      [.03, .07, .11, .145].forEach((k, i) => f.cone([hx + k, hy - .062 - .010 * i, s * (.066 - .009 * i)], [hx + k + .008, hy - .110 - .008 * i, s * (.060 - .009 * i)], .010, .0012, 2, .004)); });
    f.ell([hx + .070, hy - .080, 0], [.080 + .02 * gu, .034 + .02 * gu, .052], 3, .012, [-.25, 0, 0]); });
  T.forEach((s) => {
    const o = .10 * gu, U = [hx + .02, hy - .050, s * .092], V = [hx + .20, hy - .045 - .02 * gu, s * (.165 + o)], W = [hx + .335, hy - .120, s * (.045 + o * 1.1)]; f.cone(U, m3(U, V, .50), .042, .036, 1, .012).sur(() => { f.corne(m3(U, V, .44), V, W, .036, 4); f.gaine(m3(U, V, .02), m3(U, V, .52), .048, .042, [0, 1, s * .5], .012, -.1); });
    const L0 = [hx - .01, hy - .085, s * .055], L1 = [hx + .13, hy - .165 - .05 * gu, s * (.085 + o * .6)], L2 = [hx + .245, hy - .175 - .07 * gu, s * (.022 + o * .7)]; f.cone(L0, m3(L0, L1, .62), .034, .027, 1, .012).sur(() => { f.corne(m3(L0, L1, .58), L1, L2, .027, 4); [.30, .60].forEach((k) => { const p = m3(L0, L1, k); f.cone(plus(p, 0, .016, 0), plus(p, .014, .056, 0), .010, .0012, 2, .004); }); });
    [-.26, -.02, .22].forEach((x, i) => patte(f, [x, B - .04, .14], s, [x + (i - 1) * .34, md ? .76 : .68], e.marche ? e.t + ((i + (s > 0 ? 1 : 0)) % 2) * .5 : .27, e.marche ? .40 : 0, .16, [.084, .056, .027, .016], { genou: md ? .10 : .20, av: (i - 1) * .03, epine: .09 })); });
  return f.L; } };

/** Béhémoth : une montagne de carapace sur quatre piliers, une tête de bélier, deux grandes faux et deux petites. */
const beh = { gl: [1., .20, .10], cara: [.066, .038, .036], bord: [.46, .275, .145], chair: [.200, .050, .072], iris: [1., .34, .06], f(e) {
  const f = forme(), md = e.m, at = e.marche || md ? 0 : Math.sin(e.t * 2 * PI), B = .62 + (md ? -.28 : e.marche ? Math.sin(e.t * 4 * PI) * .018 : at * .012), gu = e.gu ?? (at * .5 + .5) * .4;
  f.ell([-.18, B, 0], [.64, .30, .35], 0).ell([.36, B + .05, 0], [.38, .29, .32], 0, .20).ell([-.62, B - .05, 0], [.34, .24, .27], 0, .15);
  T.forEach((s) => { f.cone([-.62, B - .06, s * .22], [.30, B - .10, s * .24], .10, .12, 0, .10); [0, 1, 2, 3].forEach((i) => f.cone([.16 - .15 * i, B + .04, s * .345], [.12 - .15 * i, B - .20, s * .22], .044, .026, 0, .035)); });
  // la queue : trois anneaux blindés, deux pointes en tenaille
  const q = [[-.86, B - .02, 0], [-1.06, B - .08, 0], [-1.25, B - .17, 0], [-1.42, B - .28, 0]], rq = [.165, .125, .090, .055];
  for (let i = 0; i < 3; i++) f.cone(q[i], q[i + 1], rq[i], rq[i + 1], 0, .06).sur(() => { f.gaine(m3(q[i], q[i + 1], .08), plus(m3(q[i], q[i + 1], 1.12), 0, .01, 0), rq[i] * 1.10, rq[i + 1] * 1.22, [-.3, 1, 0], .032, -.12); f.corne(plus(q[i], -.04, rq[i] * .95, 0), plus(q[i], -.12, rq[i] + .11, 0), plus(q[i], -.24, rq[i] + .13, 0), .044 - .006 * i, 3); if (i === 2) T.forEach((s) => f.corne(plus(q[3], .02, 0, s * .02), plus(q[3], -.10, -.01, s * .15), plus(q[3], -.26, -.02, s * .10), .050, 4)); });
  // le dos : six voûtes en dents de scie, leur crête, et une rangée d'écailles de flanc
  [[-.83, .02, .24, .235, .275, -.16], [-.62, .085, .27, .270, .345, -.20], [-.38, .130, .29, .290, .395, -.24], [-.12, .160, .30, .300, .420, -.26], [.15, .175, .30, .295, .415, -.30], [.40, .150, .27, .260, .365, -.34]].forEach(([x, y, a, b, c, g], i) => f.plaque([x, B + y, 0], [a, b, c], [g, 0, 0], .050, -.02).sur(() => {
    const h = .19 + .055 * (2.5 - Math.abs(i - 2.5)); f.corne([x - .07, B + y + b * .92, 0], [x - .16, B + y + b + h * .75, 0], [x - .36, B + y + b + h, 0], .072, 4);
    T.forEach((s) => { f.corne([x - .06, B + y + b * .74, s * c * .56], [x - .13, B + y + b + h * .30, s * c * .80], [x - .28, B + y + b + h * .42, s * c * .88], .050, 3); f.cone([x + a * .5, B + y + b * .74 - .06, s * c * .26], [x - a * .55, B + y + b * .84 + .05, s * c * .30], .030, .020, 1, .03); }); }));
  T.forEach((s) => [[-.70, .00, .20, .150], [-.40, .02, .22, .165], [-.08, .03, .22, .170], [.22, .04, .20, .155]].forEach(([x, y, a, c], i) => { f.plaque([x, B + y, s * (.27 + .055 * Math.sin(PI * (i + .8) / 4.4))], [a, .115, c], [-.16, 0, s * -.72], .034, -.05).sur(() => f.corne([x - .08, B + y + .02, s * .43], [x - .17, B + y + .05, s * .53], [x - .30, B + y + .04, s * .55], .044, 3)); }));
  T.forEach((s) => [-.55, -.24, .08].forEach((x) => f.ell([x, B - .085, s * .325], [.060, .055, .045], 3, .015)));
  // la tête de bélier
  const hx = .80, hy = B - .02 + (md ? -.10 : at * .02);
  f.cone([.44, B + .03, 0], [hx - .04, hy, 0], .235, .180, 0, .12); T.forEach((s) => f.cone([.42, B + .02, s * .20], [hx - .06, hy - .04, s * .13], .13, .10, 0, .08));
  f.ell([hx + .01, hy - .01, 0], [.235, .150, .180], 0, .08, [-.25, 0, 0]).sur(() => {
    f.plaque([hx - .16, hy + .105, 0], [.27, .180, .270], [-.52, 0, 0], .046, -.05); f.plaque([hx + .045, hy + .045, 0], [.235, .150, .205], [-.50, 0, 0], .038, -.02); f.plaque([hx + .195, hy - .035, 0], [.150, .095, .128], [-.66, 0, 0], .030, -.02);
    f.corne([hx + .13, hy + .13, 0], [hx + .26, hy + .22, 0], [hx + .33, hy + .44, 0], .070, 5); f.cone([hx - .06, hy + .235, 0], [hx + .15, hy + .125, 0], .042, .030, 1, .035); // la corne du front
    T.forEach((s) => {
      f.corne([hx - .20, hy + .21, s * .19], [hx - .36, hy + .36, s * .34], [hx - .62, hy + .38, s * .34], .066, 4); f.corne([hx - .12, hy + .10, s * .225], [hx - .20, hy + .16, s * .42], [hx - .42, hy + .15, s * .50], .058, 4);
      f.corne([hx + .01, hy - .09, s * .170], [hx + .30, hy - .16, s * .35], [hx + .52, hy + .02, s * .20], .066, 6); // les défenses
      f.ell([hx + .118, hy - .030, s * .152], [.036, .021, .024], 4, 0, [-.42, 0, 0]); f.ell([hx + .050, hy + .002, s * .172], [.026, .017, .020], 4, 0, [-.42, 0, 0]); f.ell([hx + .176, hy - .064, s * .118], [.022, .015, .018], 4, 0, [-.48, 0, 0]);
      [.06, .115, .165, .21, .245].forEach((k, i) => f.cone([hx + k, hy - .105 - .010 * i, s * (.120 - .018 * i)], [hx + k + .014, hy - .185 - .006 * i, s * (.110 - .018 * i)], .019, .002, 2, .006)); });
    f.ell([hx + .09, hy - .135, 0], [.13, .045, .080], 3, .010, [-.20, 0, 0], -.30); });
  T.forEach((s) => { const A = [hx - .06, hy - .13, s * .100], C = [hx + .17, hy - .235 - .08 * gu, s * .095], D = [hx + .33, hy - .195 - .11 * gu, s * .045]; f.cone(A, C, .066, .048, 1, .02).sur(() => { f.corne(C, m3(C, D, .55).map((v, j) => v + (j === 1 ? -.018 : 0)), D, .048, 3); [.25, .50, .75].forEach((k) => { const p = m3(A, C, k); f.cone(plus(p, 0, .030, 0), plus(p, .018, .100, 0), .018, .002, 2, .006); }); }); });
  // les piliers
  T.forEach((s) => { [[-.55, 0], [.38, .5]].forEach(([x, d], i) => { const t = ((e.marche ? e.t + d + (s > 0 ? .5 : 0) : .27) % 1 + 1) % 1, sur = t < .6, u = sur ? t / .6 : (t - .6) / .4, X = x + .04 + (e.marche ? .45 * (sur ? .5 - u : u - .5) : 0), Y = e.marche && !sur ? Math.sin(u * PI) * .11 : 0, Z = s * (md ? .62 : .42), K = [x + .06 * (i ? 1 : -1) + (X - x) * .5, Math.max(.30, B - .30) + Y * .7, Z], P = [X, .10 + Y, Z];
      f.ell([x, B - .02, s * .28], [.215, .200, .165], 0, .10); f.cone([x, B - .02, s * .30], K, .175, .120, 0, .08).sur(() => { f.cone([x - .14, B + .04, s * .33], plus(K, -.05, .03, s * .03), .100, .058, 0, .05); f.cone([x + .13, B + .03, s * .33], plus(K, .05, .04, s * .02), .096, .055, 0, .05); f.gaine([x + .01, B + .01, s * .32], plus(K, .02, .03, s * .015), .200, .142, [.25, .35, s], .038, .10); });
      f.cone(K, P, .116, .098, 0, .04).sur(() => { f.plaque(plus(K, .035, -.005, s * .02), [.135, .135, .125], [-.95, 0, s * -.35], .034, -.05); f.corne(plus(K, .10, .04, s * .03), plus(K, .20, .10, s * .07), plus(K, .23, .24, s * .09), .046, 3); f.gaine(plus(m3(K, P, .30), .015, 0, s * .010), plus(P, .020, .015, s * .010), .124, .118, [.90, .15, s * .45], .030, -.05); f.corne(plus(P, -.09, .03, 0), plus(P, -.15, -.02, s * .01), [X - .20, .012 + Y, Z + s * .02], .044, 3); });
      f.ell(plus(P, .03, -.035, 0), [.125, .062, .125], 0, .03).sur(() => [-.095, -.005, .085].forEach((k) => f.corne([X + .09, .065 + Y, Z + k], [X + .20, .085 + Y, Z + k * 1.25], [X + .27 - Math.abs(k) * .5, .008 + Y, Z + k * 1.5], .046, 4))); });
    // les quatre faux
    const bras = (A, C, D, E, F, r, g) => { f.ell(A, [r * 1.75, r * 1.65, r * 1.5], 0, .08).sur(() => f.plaque(plus(A, .01, r * .25, s * r * .3), [r * 2.0, r * 1.8, r * 1.7], [.1, 0, s * -.8], r * .34, .05)); f.cone(A, C, r * 1.12, r * .90, 0, .05).sur(() => { f.cone(plus(m3(A, C, .15), r * .7, -r * .2, 0), plus(m3(A, C, .90), r * .5, 0, 0), r * .66, r * .46, 0, .035); f.gaine(plus(m3(A, C, .34), -r * .2, 0, s * r * .15), plus(m3(A, C, 1.05), -r * .15, 0, s * r * .1), r * 1.22, r * 1.12, [-.75, .30, s * .65], r * .30, -.05); f.corne(plus(C, -r * .3, r * .4, 0), plus(C, -.13 * g, .16 * g, s * .02), plus(C, -.15 * g, .36 * g, s * .06), r * .62, 4); });
      f.cone(C, D, r * .95, r * .74, 0, .02).sur(() => { f.gaine(m3(C, D, .02), m3(C, D, 1.02), r * 1.20, r * .98, [-.1, 1, s * .25], r * .30, -.15); f.corne(plus(D, 0, r * .4, 0), plus(D, .02, .15 * g, 0), plus(D, .12 * g, .23 * g, s * .02), r * .48, 3); });
      const la = faux(f, D, plus(E, .20 * g, .16 * g, 0), F, r * 1.05, .28, 7); f.sur(() => [.34, .48, .62, .76].forEach((k) => { const p = la(k); f.corne(p, plus(p, -.08 * g, -.01 * g, 0), plus(p, -.17 * g, -.10 * g, 0), r * .32, 2); })); };
    const v = at * .03 + (e.lv || 0); bras([.40, B + .16, s * .34], [.44, B + .56 + v, s * .68], [.82, B + .78 + v * 2, s * .82], [1.32, B + .54 + v * 3, s * .84], [1.66, B - .06 + v * 3, s * .72], .088, 1); bras([.50, B - .06, s * .28], [.66, B + .08 + v, s * .56], [.94, B + .10 + v, s * .64], [1.22, B - .08 + v, s * .62], [1.40, B - .40 + v, s * .52], .056, .62); });
  return f.L; } };

/** D1499 : une aile. Le bras, le coude à griffe, des doigts qui rayonnent, la membrane tendue entre eux. k : envergure, r : largeur, g : grosseur des os. */
const voile = (f, s, O, k, a, a2, { r = 1, g = 1, ep = 1, av = .10, re = -.16, doigts = 1 } = {}) => {
  const E = [O[0] + av * k, O[1] + Math.sin(a) * .46 * k, O[2] + s * Math.cos(a) * .46 * k], W = [E[0] + re * k, E[1] + Math.sin(a2) * .86 * k, E[2] + s * Math.cos(a2) * .86 * k], P = (t) => plus(m3(E, W, t), .10 * k * Math.sin(PI * t), 0, 0), L = (t) => r * k * (t < 0 ? mel(.20, .27, t + 1) : .27 * Math.pow(1 - t, .62) + .012), G = g * k;
  const pan = (a_, b_, wa, wb) => f.lame(plus(a_, -wa * .94, 0, 0), plus(b_, -wb * .94, 0, 0), wa, wb, 6, .02, ep, .012), doigt = (t, l = L(t) * 2.06) => { const q = P(t); f.cone(q, plus(q, -l * .52, .010 * k, s * .04 * k * t), .021 * G, .015 * G, 1, .012); f.cone(plus(q, -l * .52, .010 * k, s * .04 * k * t), plus(q, -l * 1.04, -.010 * k, s * .10 * k * t), .015 * G, .003, 1, .006); };
  f.ell(O, [.088 * G, .083 * G, .078 * G], 0, .05).sur(() => f.plaque(plus(O, .01 * k, .020 * G, s * .02 * G), [.125 * G, .095 * G, .100 * G], [-.2, 0, s * -.4], .018 * g, .05));
  f.cone(O, E, .062 * G, .038 * G, 0, .03).sur(() => { pan(O, E, L(-1), L(0)); f.cone(plus(m3(O, E, .12), -.045 * G, .006 * G, 0), plus(m3(O, E, .84), -.030 * G, .004 * G, 0), .040 * G, .024 * G, 0, .03); f.gaine(plus(m3(O, E, .22), .008 * G, .006 * G, 0), plus(m3(O, E, 1.03), .006 * G, .004 * G, 0), .066 * G, .052 * G, [.55, 1, 0], .015 * g, -.05); f.corne(E, plus(E, .09 * k, .035 * k, s * .012 * k), plus(E, .15 * k, .10 * k, s * .02 * k), .034 * G, 3, 2, .008); });
  for (let i = 0; i < 4; i++) f.cone(P(i / 4), P((i + 1) / 4), mel(.034, .006, i / 4) * G, mel(.034, .006, (i + 1) / 4) * G, 1, .010).sur(() => { pan(P(i / 4), P((i + 1) / 4), L(i / 4), L((i + 1) / 4)); if (i < 3 + doigts - 1) doigt(i / 4); if (doigts > 1 && i < 3) doigt(i / 4 + .125); });
};
/** La tête commune aux volants : trois écailles, les yeux sous la lèvre, les dents, des crocs. h : [x, y], k : taille. */
const tete = (f, [hx, hy], k, gu, crocs = 1) => {
  const p = (x, y, z) => [hx + x * k, hy + y * k, z * k], v = (...r) => r.map((q) => q * k);
  f.ell(p(-.01, 0, 0), v(.165, .072, .086), 0, .05 * k, [-.20, 0, 0]).sur(() => {
    f.plaque(p(-.165, .044, 0), v(.185, .096, .134), [-.38, 0, 0], .025 * k, -.05); f.plaque(p(-.015, .022, 0), v(.170, .086, .106), [-.38, 0, 0], .021 * k, -.02); f.plaque(p(.112, -.010, 0), v(.120, .058, .068), [-.52, 0, 0], .017 * k, -.02);
    f.corne(p(-.22, .13, 0), p(-.34, .23, 0), p(-.52, .24, 0), .036 * k, 3); f.cone(p(-.10, .112, 0), p(.09, .046, 0), .023 * k, .012 * k, 1, .018 * k);
    T.forEach((s) => { f.corne(p(-.21, .085, s * .10), p(-.34, .15, s * .19), p(-.52, .15, s * .20), .034 * k, 3); f.cone(p(-.10, .088, s * .058), p(.080, .022, s * .056), .019 * k, .012 * k, 1, .013 * k);
      f.ell(p(.060, -.034, s * .086), v(.034, .018, .019), 4, 0, [-.32, 0, 0]); f.ell(p(.000, -.014, s * .096), v(.023, .014, .015), 4, 0, [-.32, 0, 0]); f.ell(p(.112, -.046, s * .068), v(.018, .012, .013), 4, 0, [-.38, 0, 0]);
      [.04, .08, .12, .155].forEach((x, i) => f.cone(p(x, -.056 - .008 * i, s * (.056 - .008 * i)), p(x + .010, -.100 - .005 * i, s * (.052 - .008 * i)), .0098 * k, .0013 * k, 2, .004 * k)); if (crocs) f.corne(p(-.05, -.060, s * .078), p(.10, -.075, s * .165), p(.255, -.080, s * .085), .027 * k, 4); });
    f.ell(p(.065, -.072, 0), v(.090, .024, .040), 3, .006 * k, [-.18, 0, 0], -.25); });
  T.forEach((s) => { const j = -.05 * gu, A = p(-.02, -.064, s * .054), C = p(.125, -.112 + j, s * (.058 + .02 * gu)), D = p(.255, -.090 + j * 1.4, s * (.016 + .03 * gu)); f.cone(A, C, .032 * k, .021 * k, 1, .012 * k).sur(() => { f.corne(C, m3(C, D, .55).map((q, i) => q + (i === 1 ? -.012 * k : 0)), D, .022 * k, 3); [.40, .75].forEach((t) => { const q = m3(A, C, t); f.cone(plus(q, 0, .014 * k, 0), plus(q, .012 * k, .050 * k, 0), .009 * k, .0012, 2, .004 * k); }); }); });
};

/** Ailé : le même sang que le Grouillant, taillé pour le vol ; quatre voiles qui battent. */
const ail = { gl: [1., .30, .16], cara: [.090, .034, .036], bord: [.52, .270, .140], chair: [.250, .055, .075], iris: [1., .46, .08], f(e) {
  const f = forme(), md = e.m, b = e.b ?? (md ? 1.1 : Math.cos(e.t * 2 * PI)), B = .30 - (md ? 0 : b * .035), S2 = Math.sin(e.t * 2 * PI) * (md ? 0 : 1);
  f.ell([-.10, B, 0], [.30, .115, .125], 0).ell([.20, B + .02, 0], [.18, .120, .125], 0, .10).sur(() => T.forEach((s) => [0, 1, 2].forEach((i) => f.cone([.24 - .09 * i, B + .04, s * .112], [.27 - .09 * i, B - .085, s * .060], .020, .012, 0, .018)))).cone([-.30, B - .01, 0], [-.62, B - .05, 0], .088, .054, 0, .06);
  [[-.46, -.030, .150, .082, .098, -.10], [-.31, -.006, .160, .108, .126, -.20], [-.15, .016, .165, .118, .140, -.24], [.02, .034, .170, .122, .146, -.26], [.18, .046, .160, .118, .142, -.28]].forEach(([x, y, a, h, c, g], i) => f.plaque([x, B + y, 0], [a, h, c], [g, 0, 0], .023, -.05).sur(() => f.corne([x - .05, B + y + h * .92, 0], [x - .11, B + y + h + .055, 0], [x - .23, B + y + h + .075, 0], .026 + .002 * (i > 0), 3)));
  const q = [[-.62, B - .05, 0], [-.79, B - .045, 0], [-.94, B + .005, 0]]; [0, 1].forEach((i) => f.cone(q[i], q[i + 1], .054 - .015 * i, .038 - .012 * i, 0, .02).sur(() => { f.gaine(m3(q[i], q[i + 1], .1), m3(q[i], q[i + 1], 1.1), .064 - .016 * i, .048 - .012 * i, [-.2, 1, 0], .014, -.1); f.corne(plus(q[i + 1], 0, .03, 0), plus(q[i + 1], -.04, .08, 0), plus(q[i + 1], -.11, .09, 0), .017, 2); if (i) { f.corne(q[2], plus(q[2], -.09, .05, 0), plus(q[2], -.17, -.05, 0), .026, 4); } }));
  f.cone([.30, B + .03, 0], [.40, B + .035, 0], .085, .066, 0, .05); tete(f, [.45, B + .035], .84, e.gu ?? 0);
  T.forEach((s) => {
    [.18, -.06].forEach((x, i) => { const A = [x, B - .06, s * .07], C = [x - .08, B - .19, s * .14], D = [x + .06, B - .29, s * .12]; f.cone(A, C, .038, .024, 0, .03).sur(() => f.gaine(m3(A, C, .25), m3(A, C, 1.05), .040, .031, [-.4, .1, s], .011, -.1)); f.cone(C, D, .021, .014, 1, .01).sur(() => { f.corne(C, plus(C, -.04, .01, s * .01), plus(C, -.08, .035, s * .02), .015, 2); f.corne(D, plus(D, .06, -.01, s * .01), plus(D, .105, -.065, -s * .01), .016, 3); f.corne(D, plus(D, .03, -.03, -s * .01), plus(D, .035, -.085, -s * .02), .013, 3); }); });
    const a = b * (md ? .3 : .52) + .16, a2 = a - S2 * .30 - .10, c = -b * (md ? .3 : .52) + .16, c2 = c + S2 * .30 - .10; voile(f, s, [.12, B + .08, s * .09], .74, a, a2, { r: 1.10, g: .84, doigts: 2 }); voile(f, s, [-.12, B + .07, s * .09], .52, c, c2, { r: 1.10, g: .84, av: -.04, re: -.30 });
    f.ell([-.22, B - .050, s * .088], [.055, .032, .028], 3, .012);
  }); return f.L; } };

/** Cracheur ailé : il se tient en l'air et crache. Le dos est voûté, l'abdomen se recourbe sous lui et pointe vers l'avant ; le venin y bout. */
const cral = { gl: [.50, 1., .08], cara: [.074, .044, .032], bord: [.48, .33, .130], chair: [.215, .060, .078], iris: [1., .60, .08], f(e) {
  const f = forme(), md = e.m, b = e.b ?? (md ? 1.1 : Math.cos(e.t * 2 * PI)), B = .42 - (md ? 0 : b * .035), gonfle = e.g || 0;
  f.ell([.04, B + .07, 0], [.28, .180, .190], 0).sur(() => T.forEach((s) => [0, 1, 2, 3].forEach((i) => f.cone([.24 - .11 * i, B + .10, s * .175], [.24 - .11 * i, B - .080, s * .090], .026, .015, 0, .02)))).ell([-.20, B + .06, 0], [.22, .160, .170], 0, .10); f.cone([.16, B + .10, 0], [.42, B + .20, 0], .125, .085, 0, .08);
  // l'abdomen : six anneaux qui s'enroulent, écaille dehors, venin dedans
  const q = [[-.36, B - .01], [-.50, B - .13], [-.53, B - .29], [-.44, B - .43], [-.27, B - .50], [-.09, B - .50], [.07, B - .45]], R = [.150, .165, .170, .155, .125, .092, .060].map((v, i) => v * (1 + gonfle * .22 * Math.sin(PI * i / 6)));
  for (let i = 0; i < 6; i++) { const A = [...q[i], 0], C = [...q[i + 1], 0], g = Math.atan2(C[1] - A[1], C[0] - A[0]), M = m3(A, C, .5), nx = Math.sin(g), ny = -Math.cos(g), r = m3([R[i]], [R[i + 1]], .5)[0];
    f.cone(A, C, R[i], R[i + 1], 0, .05).sur(() => { f.plaque([M[0] + nx * r * .22, M[1] + ny * r * .22, 0], [Math.hypot(C[0] - A[0], C[1] - A[1]) * .92, r * .92, r * 1.06], [g + PI + .24, 0, 0], .022, .05); f.corne([M[0] + nx * r * 1.05, M[1] + ny * r * 1.05, 0], [M[0] + nx * r * 1.45, M[1] + ny * r * 1.45, 0], [M[0] + nx * r * 1.65 - Math.cos(g) * .09, M[1] + ny * r * 1.65 - Math.sin(g) * .09, 0], .028, 3);
      if (i < 5) T.forEach((s) => f.ell([M[0] - nx * r * .42, M[1] - ny * r * .42, s * r * .60], [r * .64, r * .60, r * .58], 3, .012)); }); }
  // la buse : un anneau de crocs autour d'une gorge qui luit
  const N = [.07, B - .45, 0], Z = [.20, B - .39, 0]; f.cone(N, Z, .062, .074, 1, .015).sur(() => { f.ell(plus(Z, .008, .004, 0), [.034, .054, .054], 3, .004); for (let i = 0; i < 6; i++) { const a = i / 6 * 2 * PI, u = [-.42 * Math.sin(a) * .066, Math.sin(a) * .066, Math.cos(a) * .066]; f.corne(plus(Z, ...u), [Z[0] + .055 + u[0] * 1.3, Z[1] + .022 + u[1] * 1.35, u[2] * 1.35], [Z[0] + .115 + u[0] * .5, Z[1] + .045 + u[1] * .55, u[2] * .55], .021, 3); } });
  // le dos voûté
  [[-.35, .015, .165, .140, .165, .22], [-.22, .075, .180, .150, .185, .02], [-.07, .105, .190, .155, .200, -.18], [.09, .115, .185, .148, .192, -.26], [.24, .140, .155, .118, .152, -.10], [.36, .175, .125, .092, .116, .02]].forEach(([x, y, a, h, c, g], i) => f.plaque([x, B + y, 0], [a, h, c], [g, 0, 0], .025, -.05).sur(() => { const k = .10 + .03 * (2 - Math.abs(i - 2)); f.corne([x - .05, B + y + h * .92, 0], [x - .12, B + y + h + k * .8, 0], [x - .26, B + y + h + k, 0], .034, 3); if (i < 4) T.forEach((s) => f.corne([x - .05, B + y + h * .62, s * c * .72], [x - .11, B + y + h * .95, s * c * 1.05], [x - .23, B + y + h * 1.02, s * c * 1.12], .024, 3)); }));
  tete(f, [.57, B + .205], 1.02, gonfle * 1.2 + (e.gu || 0));
  T.forEach((s) => {
    // deux paires de pattes maigres, repliées sous le poitrail
    [.20, .02].forEach((x) => { const A = [x, B - .05, s * .12], C = [x + .02, B - .17, s * .25], D = [x + .16, B - .24, s * .20]; f.cone(A, C, .040, .026, 0, .03).sur(() => f.gaine(m3(A, C, .2), m3(A, C, 1.05), .046, .035, [-.3, .6, s], .012, -.1)); f.cone(C, D, .025, .017, 1, .01).sur(() => { f.corne(C, plus(C, -.04, .01, s * .02), plus(C, -.09, .04, s * .035), .017, 2); f.corne(D, plus(D, .06, -.03, 0), plus(D, .05, -.13, -s * .06), .019, 4); }); });
    const a = b * (md ? .3 : .46) + .26, a2 = a - Math.sin(e.t * 2 * PI) * .34 * (md ? 0 : 1) - .24; voile(f, s, [.06, B + .15, s * .13], 1.12, a, a2, { r: 1.08, doigts: 2 }); voile(f, s, [-.24, B + .10, s * .12], .60, -b * .22 + .10, -b * .22 - .12, { r: 1.05, av: -.10, re: -.40 });
  }); return f.L; } };

/** Béhémoth ailé : une baleine cuirassée. Sept voûtes, un ventre plein de poches à bombes, quatre voiles, des filaments qui traînent. */
const beha = { gl: [1., .30, .07], cara: [.070, .036, .036], bord: [.46, .270, .140], chair: [.205, .048, .070], iris: [1., .36, .06], f(e) {
  const f = forme(), md = e.m, t = e.t || 0, b = e.b ?? (md ? .9 : Math.cos(t * 2 * PI)), B = .70 - (md ? 0 : b * .030), g = e.g || 0;
  f.ell([-.78, B + .02, 0], [.46, .27, .34], 0).ell([-.26, B + .04, 0], [.52, .37, .50], 0, .16).ell([.32, B + .06, 0], [.50, .39, .53], 0, .18).sur(() => T.forEach((s) => [0, 1, 2, 3, 4].forEach((i) => f.cone([.60 - .17 * i, B + .02, s * .515], [.58 - .17 * i, B - .27, s * .28], .052, .030, 0, .04)))).ell([.80, B + .04, 0], [.32, .28, .36], 0, .14); f.cone([-1.05, B, 0], [-1.62, B - .06, 0], .21, .10, 0, .10);
  [[-1.44, -.045, .24, .120, .150, .06], [-1.18, .00, .30, .190, .240, -.06], [-.86, .045, .34, .265, .345, -.12], [-.50, .085, .36, .325, .445, -.17], [-.12, .115, .38, .355, .510, -.20], [.28, .125, .37, .345, .515, -.23], [.64, .105, .33, .300, .440, -.26]].forEach(([x, y, a, h, c, g_], i) => f.plaque([x, B + y, 0], [a, h, c], [g_, 0, 0], .056, -.02).sur(() => { const k = .14 + .045 * (3 - Math.abs(i - 3)); f.corne([x - .08, B + y + h * .93, 0], [x - .19, B + y + h + k * .8, 0], [x - .42, B + y + h + k, 0], .072, 4);
    T.forEach((s) => { f.corne([x - .08, B + y + h * .74, s * c * .56], [x - .17, B + y + h * 1.12, s * c * .76], [x - .36, B + y + h * 1.18, s * c * .80], .050, 3); f.corne([x - .06, B + y + h * .22, s * c * .97], [x - .16, B + y + h * .26, s * c * 1.24], [x - .36, B + y + h * .22, s * c * 1.26], .054, 3); f.cone([x + a * .48, B + y + h * .74 - .05, s * c * .28], [x - a * .55, B + y + h * .82 + .03, s * c * .32], .034, .022, 1, .03); }); }));
  // la queue : une nageoire en faux
  [[-1.62, -.06, -1.98, -.02, .10, .062], [-1.98, -.02, -2.28, .08, .062, .034]].forEach(([x, y, X, Y, r, r2], i) => f.cone([x, B + y, 0], [X, B + Y, 0], r, r2, 0, .03).sur(() => { f.gaine([x, B + y, 0], [X - .03, B + Y, 0], r * 1.16, r2 * 1.25, [-.1, 1, 0], .026, -.1); f.corne([X + .04, B + Y + r2 * .8, 0], [X - .04, B + Y + r2 + .08, 0], [X - .16, B + Y + r2 + .10, 0], .034, 3); if (i) { f.corne([-2.26, B + .08, 0], [-2.44, B + .12, 0], [-2.58, B + .34, 0], .046, 5); f.corne([-2.24, B + .06, 0], [-2.40, B + .00, 0], [-2.50, B - .14, 0], .036, 4); } }));
  // la tête, basse, sous un bouclier de corne
  const hx = 1.12, hy = B - .06, gu = e.gu ?? g; f.cone([.86, B + .02, 0], [hx, hy, 0], .25, .20, 0, .10);
  f.ell([hx + .10, hy - .01, 0], [.27, .155, .200], 0, .06, [-.10, 0, 0]).sur(() => {
    f.plaque([hx - .06, hy + .105, 0], [.32, .190, .300], [-.42, 0, 0], .048, -.05); f.plaque([hx + .150, hy + .045, 0], [.255, .150, .220], [-.40, 0, 0], .038, -.02); f.plaque([hx + .315, hy - .030, 0], [.160, .092, .135], [-.52, 0, 0], .030, -.02);
    [.02, .20].forEach((k, i) => f.corne([hx + k, hy + .25 - .10 * i, 0], [hx + k - .06, hy + .40 - .12 * i, 0], [hx + k - .26, hy + .46 - .14 * i, 0], .062 - .016 * i, 4));
    T.forEach((s) => { f.corne([hx - .12, hy + .20, s * .22], [hx - .30, hy + .38, s * .42], [hx - .60, hy + .40, s * .46], .080, 4); f.corne([hx - .08, hy + .08, s * .27], [hx - .22, hy + .12, s * .50], [hx - .50, hy + .10, s * .60], .064, 4);
      [[.215, -.030, .165, .040], [.120, .000, .190, .029], [.290, -.058, .128, .026], [.045, .028, .205, .022]].forEach(([x, y, z, r]) => f.ell([hx + x, hy + y, s * z], [r, r * .60, r * .66], 4, 0, [-.34, 0, 0])); [.12, .18, .24, .30, .345].forEach((k, i) => f.cone([hx + k, hy - .110 - .006 * i, s * (.135 - .020 * i)], [hx + k + .014, hy - .190 - .004 * i, s * (.122 - .020 * i)], .020, .002, 2, .006)); });
    f.ell([hx + .18, hy - .145, 0], [.15, .045, .085], 3, .012, [-.12, 0, 0], -.25); });
  T.forEach((s) => {
    // deux paires de mandibules
    const A = [hx + .08, hy - .08, s * .185], C = [hx + .36, hy - .13, s * (.30 + .05 * gu)], D = [hx + .68, hy - .17, s * (.07 + .10 * gu)]; f.cone(A, m3(A, C, .55), .076, .062, 1, .02).sur(() => { f.corne(m3(A, C, .5), C, D, .062, 5); f.gaine(m3(A, C, .05), m3(A, C, .58), .088, .072, [0, 1, s * .5], .022, -.1); });
    const A2 = [hx + .04, hy - .16, s * .095], C2 = [hx + .30, hy - .245 - .06 * gu, s * .105], D2 = [hx + .48, hy - .215 - .09 * gu, s * .03]; f.cone(A2, C2, .056, .038, 1, .015).sur(() => { f.corne(C2, m3(C2, D2, .5).map((v, j) => v + (j === 1 ? -.02 : 0)), D2, .038, 3); [.35, .65].forEach((k) => { const p = m3(A2, C2, k); f.cone(plus(p, 0, .025, 0), plus(p, .016, .095, 0), .016, .002, 2, .006); }); });
    // les poches à bombes : le sphincter de corne, la bombe qui luit dedans
    [[-.62, .20, .110], [-.30, .26, .135], [.06, .28, .145], [.42, .26, .130]].forEach(([x, z, r], i) => { const y = B - .30 - .02 * (i % 2), h = r * (1 + g * .30); f.ell([x, y, s * z], [r * 1.14, r * 1.05, r * 1.10], 0, .06); f.ell([x, y - r * .58, s * z], [h * .92, h * 1.08, h * .92], 3, .012).sur(() => { for (let j = 0; j < 4; j++) { const a = j / 4 * 2 * PI + i * .7, c = Math.cos(a), d = Math.sin(a); f.corne([x + c * r * .82, y - r * .30, s * z + d * r * .82], [x + c * r * 1.18, y - r * 1.05, s * z + d * r * 1.18], [x + c * r * .52, y - r * 1.72, s * z + d * r * .52], r * .24, 3); } }); });
    // filaments : ils traînent et ondulent
    [[-.10, .40, 0], [-.70, .26, .4]].forEach(([x, z, d]) => { let P0 = [x, B - .22, s * z]; for (let j = 0; j < 4; j++) { const w = md ? 0 : Math.sin(t * 2 * PI - j * .9 - d * 6), P1 = [P0[0] - .20 - .03 * j, P0[1] - .15 + .035 * j, P0[2] + s * (.03 + .035 * w)]; f.cone(P0, P1, .046 - .010 * j, .036 - .010 * j, 0, .02); if (j === 3) f.sur(() => f.ell(P1, [.032, .022, .022], 3, .01)); P0 = P1; } });
    const a = b * (md ? .25 : .30) + .20, a2 = a - Math.sin(t * 2 * PI) * .28 * (md ? 0 : 1) - .20; voile(f, s, [.42, B + .26, s * .36], 1.72, a, a2, { r: .98, g: 1.15, ep: 2.2, doigts: 2 }); const c = -b * .24 + .10; voile(f, s, [-.52, B + .18, s * .30], 1.12, c, c + Math.sin(t * 2 * PI) * .22 * (md ? 0 : 1) - .16, { r: .98, g: 1.15, ep: 2.2, re: -.34 });
  }); return f.L; } };

export const BETES = { gru, cra, beh, ail, cral, beha };
