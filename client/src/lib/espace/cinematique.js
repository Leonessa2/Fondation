// @ts-nocheck
// FABRIQUÉ par maquettes/audit-ui/v4/sources/gen_client.js depuis les moteurs de la maquette v4 (espace_moteur.js,
// galaxie_moteur.js) : ne pas modifier ici, retoucher les moteurs puis relancer « node gen_client.js » (D816).

/** Ce que les moteurs attendent de leur cadre (le même que dans les copies jouables des planches). */
class DCLogic {
  constructor(p) {
    this.props = p || {};
    this.state = {};
  }
  setState(s) {
    Object.assign(this.state, s);
  }
}

/** La vue Espace cinématique (D726–D729). */
export const MoteurEspace = (function () {
class Component extends DCLogic {
  // Vue Espace cinématique (D7xx) : le secteur Hélia en 3D, même contenu que la vue Espace du jeu (D145, D148, D149, D400, D401,
  // D569, D570 ; ancien moteur du jeu : systeme.js ; copié dans le jeu par gen_client.js, D816). Rendu WebGL2 repris du moteur Galaxie (D710, D725) :
  // fond nébuleux, étoiles en relief, éclat, brume ; ici des astres en vrai relief (sphères calculées au pixel, éclairées par leur étoile).
  constructor(p) {
    super(p);
    const hx = (h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16) / 255);
    // Trois systèmes en triangle (D401) ; positions, rayons des portes et couleurs repris du jeu.
    this.SYS = [
      { id: 'helia', name: 'HÉLIA', c: [0, 0, 0], col: '#ffb547', gc: [0.5, 0.91, 1], light: [1, 0.97, 0.9], gR: 470, rmax: 400, sR: 34,
        k1: [1, 0.9, 0.66], k2: [1, 0.55, 0.18], fog: [0.38, 0.42, 0.6], neb: [1, 1, 1], kN: 0.5 * Math.pow(248, 1.5), rock: [0.42, 0.38, 0.34], tip: 'Étoile jaune · Teide, Aliare, Celean' },
      { id: 'orvande', name: 'ORVANDE', c: [0, -150, 2400], col: '#ff6a4a', gc: [1, 0.67, 0.43], light: [1.14, 0.8, 0.64], gR: 330, rmax: 260, sR: 22,
        k1: [1, 0.5, 0.3], k2: [1, 0.22, 0.08], fog: [0.6, 0.32, 0.22], neb: [1.4, 0.45, 1.7], kN: 0.7 * Math.pow(150, 1.5), rock: [0.5, 0.33, 0.27], tip: 'Naine rouge · Veyra, Jademe, Ossane' },
      { id: 'kessir', name: 'KESSIR', c: [-2078, 120, 1200], col: '#8fc4ff', gc: [0.75, 0.63, 1], light: [0.84, 0.95, 1.18], gR: 620, rmax: 520, sR: 56,
        k1: [0.82, 0.92, 1], k2: [0.32, 0.55, 1], fog: [0.3, 0.45, 0.78], neb: [0.65, 1.6, 0.55], kN: 0.33 * Math.pow(345, 1.5), rock: [0.4, 0.42, 0.47], tip: 'Géante bleue · Méride, Naesepe, Thalys' }
    ];
    // couronne : taille et grands jets (la géante bleue a la plus vaste)
    [[1, 0.25], [0.9, 0.12], [1.28, 0.5]].forEach(([c, s], i) => { this.SYS[i].cor = c; this.SYS[i].str = s; });
    this.SYSM = {}; this.SYS.forEach((S, i) => { S.i = i; this.SYSM[S.id] = S; });
    // Deux portes par système, chacune tournée vers l'un des deux autres ; aucun trait entre les portes (D728).
    this.G = [];
    this.SYS.forEach((S) => this.SYS.forEach((O) => { if (O === S) return; const dx = O.c[0] - S.c[0], dz = O.c[2] - S.c[2], l = Math.hypot(dx, dz);
      this.G.push({ id: 'gate-' + S.id + '-' + O.id, S, O, u: [dx / l, 0, dz / l], pos: [S.c[0] + dx / l * S.gR, S.c[1] - 30, S.c[2] + dz / l * S.gR] }); }));
    // Planètes, de la plus chaude à la plus froide (D400). Orbites, tailles, vitesses et couleurs du jeu ; k = biome dessiné.
    const P = [
      ['aliare', 'helia', 'ALIARE', 150, 0.07, 13, '#e0803a', [255, 150, 90], 0.18, 5 / 6, 0.31, 0, { st: 'COLONISÉE' }],
      ['teide', 'helia', 'TEIDE', 248, 0.03, 15, '#43d1ff', [90, 180, 255], 0.25, 1 / 2, 0.31 - 1 / 6, 1, { st: 'MA PLANÈTE' }],
      ['celean', 'helia', 'CELEAN', 345, 0.05, 11, '#7f9bb0', [150, 220, 230], 0.12, 1 / 6, 0.31, 2, { st: 'NON COLONISÉE', ring: 1 }],
      ['veyra', 'orvande', 'VEYRA', 92, 0.02, 10, '#e6d3c0', [255, 205, 170], 0, 1.25, 0.55, 3, { st: 'HORS DE PORTÉE', tidal: 1 }],
      ['jademe', 'orvande', 'JADEME', 150, 0.05, 12, '#5fbf6a', [120, 220, 140], 0.22, 0.7, 0.08, 4, { st: 'HORS DE PORTÉE' }],
      ['ossane', 'orvande', 'OSSANE', 228, 0.09, 15, '#b48ad6', [200, 150, 255], 0.55, 0.28, 0.8, 5, { st: 'HORS DE PORTÉE' }],
      ['meride', 'kessir', 'MÉRIDE', 215, 0.06, 15, '#c9d34a', [215, 230, 90], 0.1, 0.55, 0.93, 6, { st: 'HORS DE PORTÉE' }],
      ['naesepe', 'kessir', 'NAESEPE', 345, 0.04, 14, '#3fd6c8', [100, 230, 255], 0.3, 0.33, 0.2, 7, { st: 'HORS DE PORTÉE' }],
      ['thalys', 'kessir', 'THALYS', 475, 0.12, 11, '#d7b8ff', [230, 200, 255], 0.15, 0.14, 0.62, 8, { st: 'HORS DE PORTÉE' }]
    ];
    // force de l'atmosphère dessinée (halo, bord) : Méride sous sa brume de soufre, Celean presque nue
    const ATK = { aliare: 0.8, teide: 1, celean: 0.45, veyra: 0.55, jademe: 1, ossane: 0.9, meride: 1.35, naesepe: 1.05, thalys: 0.7 };
    // épaisseur de l'air (fraction du rayon) ; villes allumées la nuit sur les deux mondes colonisés (Teide, Aliare)
    const AH = { aliare: 0.07, teide: 0.09, celean: 0.04, veyra: 0.05, jademe: 0.09, ossane: 0.11, meride: 0.1, naesepe: 0.08, thalys: 0.05 };
    const CITY = { teide: 1, aliare: 1 };
    this.P = P.map(([id, sys, name, a, inc, size, color, atmo, spin, N, L0, k, x]) => Object.assign({ id, sys: this.SYSM[sys], name, a, inc, R: size * 1.15, color, rgb: hx(color),
      atmo: atmo.map((v) => v / 255), spin, N, L0, k, atk: ATK[id], ah: AH[id], city: CITY[id] || 0, tilt: 0.22 + (k % 3) * 0.12, seed: 3.1 + k * 7.7 }, x));
    this.PM = {}; this.P.forEach((p) => { this.PM[p.id] = p; });
    // Fiches : textes repris du jeu (systeme.js, D569 sans chiffres inventés).
    const far = (sys, bio) => [['Système', sys], ['Biome', bio], ['Statut', 'Hors de portée', '#7f9bb0']];
    this.FI = {
      teide: { tag: 'MA PLANÈTE', info: 'Monde volcanique, océans peu profonds. Infesté par l’Essaim au nord. Siège de votre Avant-poste.', rows: [['Métropoles', '3']], href: 'Planete.dc.html' },
      aliare: { tag: 'PLANÈTE RIVALE', info: 'Désert ferreux balayé par les tempêtes. Son minerai exotique se revend cher sur Teide.', rows: [['Métropoles', '3']] },
      celean: { tag: 'NON COLONISÉE', info: 'Monde glacé, cerclé d’anneaux de glace. Ouverture prévue avec une future mise à jour.', rows: [['Statut', 'Verrouillée', '#7f9bb0'], ['Température', '−142 °C']] },
      jademe: { tag: 'HORS DE PORTÉE', info: 'Jungle continentale sous une naine rouge : forêts presque noires, marais tièdes, pluie quasi permanente.', rows: far('Orvande', 'Jungle et marais') },
      veyra: { tag: 'HORS DE PORTÉE', info: 'La plus proche d’Orvande, elle lui montre toujours la même face : un désert de sel brûlant d’un côté, une nuit de glace de l’autre. La vie ne tient que sur la bande du crépuscule.', rows: far('Orvande', 'Sel et crépuscule') },
      ossane: { tag: 'HORS DE PORTÉE', info: 'Géante de gaz violette, bandes de nuages et tempête rouge plus large que Teide. Pas de sol : on ne s’y pose pas.', rows: far('Orvande', 'Géante gazeuse') },
      naesepe: { tag: 'HORS DE PORTÉE', info: 'Un océan sans fin, des archipels de corail, trois cyclones qui ne s’arrêtent jamais.', rows: far('Kessir', 'Océan et archipels') },
      thalys: { tag: 'HORS DE PORTÉE', info: 'La plus lointaine et la plus froide : une croûte de cristaux gelés qui renvoie la lumière bleue de Kessir. Le sol chante quand le vent passe.', rows: far('Kessir', 'Cristaux') },
      meride: { tag: 'HORS DE PORTÉE', info: 'La plus proche de Kessir, écrasée de chaleur : brume de soufre et lacs d’acide vert. Les sondes y fondent en quelques heures.', rows: far('Kessir', 'Soufre et acide'), href: 'SurfaceMeride.dc.html' }
    };
    const GI = { helia: 'Construite par l’Empire bien avant les colons.', orvande: 'Mangée de poussière rouge, elle n’a pas servi depuis des siècles.', kessir: 'La lumière bleue de Kessir fait vibrer son anneau.' };
    const nm = (x) => x.charAt(0) + x.slice(1).toLowerCase();
    this.G.forEach((g) => { this.FI[g.id] = { gate: 1, name: 'PORTE DE SAUT', tag: g.S.name + ' → ' + g.O.name, color: 'rgb(' + g.S.gc.map((v) => Math.round(v * 255)).join(',') + ')',
      info: 'Porte impériale ' + (/^[AEIOUÉH]/.test(g.S.name) ? 'd’' : 'de ') + nm(g.S.name) + ', tournée vers ' + nm(g.O.name) + '. ' + GI[g.S.id] + ' Inactive pour l’instant.',
      rows: [['Statut', 'inactive', '#7f9bb0'], ['Vers', nm(g.O.name)], ['Distance', '2 400 UA']] }; });
  }
  renderVals() { return {}; }
  componentDidMount() { try { this.start(); } catch (e) { this.fail(e); } }
  componentWillUnmount() { this.dead = true; cancelAnimationFrame(this.raf); if (this.off) this.off(); }
  fail(e) { const el = document.getElementById('es-nogl'); if (el) { el.style.display = 'flex'; el.lastChild.textContent = String(e && e.message || e).slice(0, 400); } }

  start() {
    const self = this, SYS = this.SYS, PL = this.P, GT = this.G;
    const T00 = performance.now(), PM = {}; const mk = (k) => { PM[k] = Math.round(performance.now() - T00); }; window.__esPerf = PM; PM.debut = Math.round(T00);
    const $ = (id) => document.getElementById(id);
    const root = $('es-root'), cv = $('es-cv');
    const gl = cv.getContext('webgl2', { antialias: false, alpha: false, premultipliedAlpha: true, powerPreference: 'high-performance' });
    if (!gl) throw new Error('WebGL2 indisponible sur ce navigateur.');
    const W = +root.dataset.w || 1920, HH = +root.dataset.h || 1080, MOB = root.dataset.mob === '1';
    // dans le jeu (D816) : la planète du colon (data-chez, Teide dans les planches) et l'arrivée déjà jouée (data-fin)
    const CHEZ = self.PM[root.dataset.chez] ? root.dataset.chez : 'teide';
    let scale = Math.max(1, Math.min(window.devicePixelRatio || 1, 1.5, Math.sqrt(3.3e6 / (W * HH))));
    const setSize = () => { cv.width = Math.round(W * scale); cv.height = Math.round(HH * scale); };
    setSize();
    const HASH = location.hash || '';
    const RM = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    // appareil très limité (comme D725) : annoncé (peu de mémoire ou de cœurs) ou constaté (images trop lentes au démarrage)
    let LOW = !!((navigator.deviceMemory && navigator.deviceMemory <= 2) || (navigator.hardwareConcurrency && navigator.hardwareConcurrency <= 2) || /bas/.test(HASH));
    if (LOW) { scale = 0.75; setSize(); }

    // ---------- GLSL ----------
    const NOISE = `
uniform int uOct;
float h21(vec2 p){p=fract(p*vec2(123.34,456.21));p+=dot(p,p+45.32);return fract(p.x*p.y);}
float vn(vec2 p){vec2 i=floor(p),f=fract(p);vec2 u=f*f*(3.-2.*f);return mix(mix(h21(i),h21(i+vec2(1,0)),u.x),mix(h21(i+vec2(0,1)),h21(i+vec2(1,1)),u.x),u.y);}
float fbm(vec2 p){float a=.5,s=0.;for(int i=0;i<5;i++){s+=a*vn(p);p=mat2(1.6,1.2,-1.2,1.6)*p+vec2(17.1,9.2);a*=.5;}return s/.97;}
mat2 rot(float a){float c=cos(a),s=sin(a);return mat2(c,s,-s,c);}
float h31(vec3 p){p=fract(p*.1031);p+=dot(p,p.zyx+31.32);return fract((p.x+p.y)*p.z);}
float vn3(vec3 p){vec3 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);
 return mix(mix(mix(h31(i),h31(i+vec3(1,0,0)),f.x),mix(h31(i+vec3(0,1,0)),h31(i+vec3(1,1,0)),f.x),f.y),
            mix(mix(h31(i+vec3(0,0,1)),h31(i+vec3(1,0,1)),f.x),mix(h31(i+vec3(0,1,1)),h31(i+vec3(1,1,1)),f.x),f.y),f.z);}
float fbm3(vec3 p){int oc=uOct>0?uOct:5;float a=.5,s=0.,n=0.;for(int i=0;i<6;i++){if(i>=oc)break;s+=a*vn3(p);n+=a;p=p*2.03+vec3(5.3,1.7,9.1);a*=.5;}return s/n;}
vec3 vor3(vec3 p){vec3 i=floor(p),f=fract(p);float d1=8.,d2=8.,hh=0.;
 for(int z=-1;z<=1;z++)for(int y=-1;y<=1;y++)for(int x=-1;x<=1;x++){vec3 g=vec3(x,y,z);vec3 c=i+g;vec3 r=g+vec3(h31(c),h31(c+7.1),h31(c+13.7))-f;float d=dot(r,r);
  if(d<d1){d2=d1;d1=d;hh=h31(c+3.3);}else if(d<d2){d2=d;}}
 return vec3(sqrt(d1),sqrt(d2),hh);}
`;
    const VS_FULL = `#version 300 es
const vec2 P[3]=vec2[3](vec2(-1,-1),vec2(3,-1),vec2(-1,3));
out vec2 vN;void main(){vN=P[gl_VertexID];gl_Position=vec4(vN,0,1);}`;
    // fond : nébuleuses et étoiles lointaines (moteur Galaxie), teintées selon le système regardé
    const FS_BG = `#version 300 es
precision highp float;in vec2 vN;out vec4 o;
uniform vec3 uF,uR,uU,uNeb;uniform vec2 uTan,uShift;uniform float uT,uFade;
${NOISE}
vec3 stars(vec3 d,float sc,float thr,float sz){vec3 p=d*sc;vec3 c=floor(p);float h=h31(c);if(h<thr)return vec3(0);
 vec3 off=vec3(h31(c+1.7),h31(c+5.3),h31(c+9.1))*.5+.25;float dd=length(fract(p)-off);
 float k=(h-thr)/(1.-thr);float tw=.7+.3*sin(uT*(.7+k*2.5)+h*80.);
 vec3 col=mix(vec3(.7,.8,1.),vec3(1.,.85,.7),fract(h*37.));
 return col*smoothstep(sz,0.,dd)*(.35+1.6*k*k)*tw;}
void main(){vec2 n=vN-uShift;vec3 d=normalize(uF+uR*n.x*uTan.x+uU*n.y*uTan.y);
 float a=fbm3(d*2.1+vec3(0,0,uT*.002));float b=fbm3(d*4.3+3.1);float du=fbm3(d*7.5+8.);
 float band=pow(max(0.,1.-abs(dot(d,normalize(vec3(.32,1.,.18))))*1.45),3.);
 vec3 c=vec3(.004,.006,.014)+vec3(.022,.026,.05)*band;
 c+=vec3(.16,.05,.24)*uNeb.x*pow(smoothstep(.42,.86,a),1.6)*.72;
 c+=vec3(.02,.12,.19)*uNeb.y*pow(smoothstep(.48,.9,b),1.5)*.8;
 c+=vec3(.25,.08,.12)*uNeb.z*pow(smoothstep(.62,.95,a*b*1.6),2.)*.35;
 c*=.45+.75*smoothstep(.32,.72,du);
 c+=stars(d,240.,.978,.2)+stars(d,620.,.955,.16)*.6+stars(d,90.,.995,.12)*1.5;
 o=vec4(c*uFade,1.);}`;
    // astres : un carré tourné vers l'œil, la sphère est calculée au pixel (relief, bord net et lissé, profondeur juste)
    const VS_IMP = `#version 300 es
in vec2 aQ;uniform mat4 uVP;uniform vec3 uC,uBx,uBy;uniform float uS;out vec3 vW;out vec2 vQ;
void main(){vQ=aQ;vec3 w=uC+(uBx*aQ.x+uBy*aQ.y)*uS;vW=w;gl_Position=uVP*vec4(w,1.);}`;
    const FS_SUN = `#version 300 es
precision highp float;in vec3 vW;in vec2 vQ;out vec4 o;
uniform mat4 uVP;uniform vec3 uE,uC,uBx,uBy,uK1,uK2;uniform float uR,uT,uPass,uPx,uSd,uFade,uCor,uStr;
${NOISE}
void main(){
 vec3 d=normalize(vW-uE);vec3 oc=uE-uC;float b=dot(oc,d);vec3 cp=oc-b*d;float dm=length(cp);
 if(uPass<.5){
  if(dm>uR+uPx||b>0.){discard;}
  float h=uR*uR-dm*dm;vec3 P=h>0.?uE+d*(-b-sqrt(h)):uC+cp/max(dm,1e-4)*uR;
  vec3 n=normalize(P-uC);float mu=clamp(dot(n,-d),0.,1.);
  float sp=uT*(.03+.02*(1.-n.y*n.y));float cs=cos(sp),sn=sin(sp);vec3 q=vec3(cs*n.x-sn*n.z,n.y,sn*n.x+cs*n.z);
  float wa=fbm3(q*2.2+uSd*1.7+vec3(0.,uT*.012,0.));
  float g1=fbm3(q*4.5+uSd+vec3(0.,0.,uT*.03)+wa*1.1);
  float big=smoothstep(.22,.82,fbm3(q*1.4+uSd*2.3+wa*.7+vec3(uT*.006,0.,0.)));
  // granulation qui bouillonne : les cellules naissent et meurent (on traverse le bruit dans le temps), deux tailles
  float kd=smoothstep(140.,480.,uR/max(uPx,1e-4));float gr=(.62+.7*g1)*(.84+.3*big);
  if(kd>0.){vec3 vo=vor3(q*20.+vec3(0.,0.,uT*.11));float cell=smoothstep(.0,.6,vo.y-vo.x);
   vec3 vf=vor3(q*54.+vec3(uT*.07,uT*.19,0.));float cf=smoothstep(.0,.5,vf.y-vf.x);
   gr*=mix(1.,mix(.93,1.,cell)*(.97+.03*cf),kd);}
  vec3 col=mix(uK2*.62,uK1*1.22,clamp(gr,0.,1.)*pow(mu,.3));
  col*=.48+.52*pow(mu,.5);
  col=mix(col,uK2*.5*(.7+.3*gr),pow(1.-mu,2.2)*.45);
  col+=uK2*pow(1.-mu,5.)*1.1;
  // facules : filaments clairs près du bord
  col+=uK1*smoothstep(.58,.8,fbm3(q*11.+uSd+vec3(uT*.02)))*pow(1.-mu,1.5)*.3;
  col*=1.05*(1.-.17*kd);
  float cov=clamp((uR-dm)/uPx+.5,0.,1.);
  vec4 cl=uVP*vec4(P,1.);gl_FragDepth=cl.z/cl.w*.5+.5;
  o=vec4(col*cov*uFade,cov);return;}
 {vec4 cf=uVP*vec4(uC-d*uR*1.02,1.);gl_FragDepth=clamp(cf.z/cf.w*.5+.5,0.,1.);}
 float x=dm/uR-1.;if(x<-.03){o=vec4(0);return;}x=max(x,0.);float xc=x/uCor;
 vec2 dv=vec2(dot(cp,uBx),dot(cp,uBy))/max(dm,1e-4);
 float br=1.+.07*sin(uT*.55);
 float r1=fbm3(vec3(dv*3.,xc*1.1-uT*.035+uSd));float r2=fbm3(vec3(dv*7.+3.,xc*.55-uT*.02));
 float ray=r1*r2;
 float jets=pow(vn3(vec3(dv*34.,uT*.25+uSd)),6.)*exp(-x*16.);
 // grands jets de la couronne (géante bleue surtout) : irréguliers, lents
 float stm=pow(fbm3(vec3(dv*1.7+uSd,uT*.012)),2.6)*exp(-xc*.75)*uStr*2.;
 float g=exp(-xc*4.4/br)*1.15+exp(-xc*1.15)*.2+ray*ray*exp(-xc*1.7/br)*2.3+jets*2.2+stm;
 g*=1.-smoothstep(3.6,5.6,xc);
 o=vec4(uK2*g*uFade,0.);}`;
    // un programme par planète (biome fixé à la compilation) : neuf petits programmes compilés en parallèle au lieu d'un gros (3,9 s à froid sur D3D)
    const FS_PLA = (K) => `#version 300 es
#define KIND ${K}
#define CITY ${K < 2 ? 1 : 0}
#define uK KIND
precision highp float;in vec3 vW;in vec2 vQ;out vec4 o;
uniform mat4 uVP;uniform vec3 uE,uC,uL,uLc,uAtm,uRn;uniform vec2 uRr;uniform float uR,uT,uSpin,uTilt,uPass,uPx,uSd,uAtk,uFade,uAh,uDet,uCS,uCity,uSunA;uniform int uNO,uN4,uN8,uNC;uniform vec4 uOcc[3];
${NOISE}
vec3 rotY(vec3 p,float a){float c=cos(a),s=sin(a);return vec3(c*p.x-s*p.z,p.y,s*p.x+c*p.z);}
vec3 rotX(vec3 p,float a){float c=cos(a),s=sin(a);return vec3(p.x,c*p.y-s*p.z,s*p.y+c*p.z);}
float ringA(float rx){float a=.25+.5*vn(vec2(rx*22.,.5))+.25*vn(vec2(rx*70.,3.));a*=smoothstep(1.36,1.44,rx)*(1.-smoothstep(2.15,2.3,rx));a*=1.-.85*smoothstep(.045,.01,abs(rx-1.83));return a*.8;}
// diffusion de l'air (Rayleigh) : le bleu s'éteint d'abord, d'où le liseré bleuté et le crépuscule orangé
const vec3 BR=vec3(.16,.40,1.);
vec3 al;float spc,cld,fac,bmp,lnd;vec3 emi,clc;
// nuages de chaque monde (servent aussi à leur ombre au sol)
float cloudAt(vec3 pc){
 if(uK==0){float st=fbm3(vec3(pc.x*2.2,pc.y*6.,pc.z*2.2)+uSd);return smoothstep(.56,.8,st)*.7;}
 if(uK==1){float c=fbm3(pc*3.+uSd),c2=fbm3(pc*9.);float c3=uDet>0.?(fbm3(pc*30.+uSd*.5)-.5)*.1*uDet:0.;return smoothstep(.52,.74,c*.75+c2*.25+c3)*.85;}
 if(uK==4){float c=fbm3(pc*2.6+uSd),c2=fbm3(pc*8.);float c3=uDet>0.?(fbm3(pc*28.+uSd*.5)-.5)*.1*uDet:0.;return smoothstep(.40,.66,c*.7+c2*.3+c3)*.88;}
 if(uK==6){float c=fbm3(vec3(pc.x*2.,pc.y*5.,pc.z*2.)+uSd);return smoothstep(.45,.75,c)*.55;}
 if(uK==7){float c=fbm3(pc*3.4+uSd);float cl=smoothstep(.58,.78,c)*.65;
  for(int i=0;i<3;i++){float fi=float(i);vec3 cc=normalize(vec3(cos(fi*2.2+.4),(fi-1.)*.42,sin(fi*2.2+.4)));
   vec3 t1=normalize(cross(vec3(0,1,0),cc)),t2=cross(cc,t1);vec2 lq=vec2(dot(pc,t1),dot(pc,t2));float rr=length(lq);
   float an=atan(lq.y,lq.x)*(cc.y>0.?1.:-1.)+log(rr+.02)*3.2;float arm=.5+.5*sin(an*2.+fbm3(pc*10.)*2.);
   float cy=smoothstep(.34,.05,rr)*step(0.,dot(pc,cc))*smoothstep(.015,.05,rr);cl=max(cl,cy*(.25+.75*arm));}
  return cl;}
 return 0.;}
void surf(vec3 p,vec3 pc,vec3 nw,vec3 L){
 spc=0.;cld=0.;fac=0.;bmp=0.;lnd=0.;emi=vec3(0);clc=vec3(1);
 if(uK==0){ // Aliare : désert ferreux, tempêtes de poussière
  float n=fbm3(p*2.8+uSd),d=fbm3(p*8.+uSd*2.),m=fbm3(p*19.);
  al=mix(vec3(.30,.11,.04),vec3(.88,.50,.23),smoothstep(.32,.72,n));al*=.78+.45*d;al=mix(al,vec3(.5,.18,.07),smoothstep(.6,.75,m)*.35);
  al*=.94+.06*sin(p.y*90.+n*30.);spc=.03;bmp=.9;lnd=1.;clc=vec3(.86,.6,.4);
 }else if(uK==1){ // Teide : volcans, mers peu profondes, l'Essaim au nord
  float h=fbm3(p*2.4+uSd)*.75+fbm3(p*6.5+uSd*1.7)*.25;float land=smoothstep(.5,.512,h);float shal=smoothstep(.40,.5,h);
  vec3 oce=mix(vec3(.012,.05,.13),vec3(.03,.24,.34),shal);
  vec3 rk=mix(vec3(.09,.085,.08),vec3(.33,.27,.2),smoothstep(.35,.75,fbm3(p*13.+3.)));
  float north=smoothstep(.5,.85,p.y+(fbm3(p*4.)-.5)*.35);rk=mix(rk,vec3(.24,.1,.28),north*.5);
  al=mix(oce,rk,land);
  float lava=smoothstep(.79,.86,fbm3(p*15.+uSd))*land*(1.-north*.6);emi=vec3(1.,.3,.05)*lava*1.1;
  spc=(1.-land)*.9;bmp=land;lnd=land*(1.-north);clc=vec3(.95);
 }else if(uK==2){ // Celean : glace et failles
  float n=fbm3(p*3.+uSd);vec3 v=vor3(p*5.);float cr=1.-smoothstep(.0,.05,v.y-v.x);
  al=mix(vec3(.52,.65,.78),vec3(.90,.94,.98),smoothstep(.3,.7,n));al=mix(al,vec3(.22,.42,.7),cr*.6);spc=.35;bmp=.5;
 }else if(uK==3){ // Veyra : sel face à l'étoile, glace de nuit, vie sur la bande du crépuscule
  float sd=dot(nw,L)+(fbm3(p*4.)-.5)*.14;vec3 v=vor3(p*9.);float poly=smoothstep(.0,.06,v.y-v.x);
  vec3 salt=mix(vec3(.6,.53,.45),vec3(.98,.95,.88),poly)*(.9+.15*fbm3(p*20.));
  vec3 ice=mix(vec3(.16,.26,.5),vec3(.42,.58,.85),fbm3(p*6.));
  vec3 life=mix(vec3(.16,.25,.09),vec3(.36,.42,.17),fbm3(p*12.));
  al=mix(ice,salt,smoothstep(-.1,.15,sd));al=mix(al,life,exp(-sd*sd*60.)*smoothstep(.3,.6,fbm3(p*7.+2.)));spc=(1.-smoothstep(-.1,.1,sd))*.4;bmp=.6;
 }else if(uK==4){ // Jademe : jungle noire, marais, pluie
  float f=fbm3(p*11.);vec3 jg=mix(vec3(.025,.09,.035),vec3(.09,.24,.08),smoothstep(.3,.75,f));
  float marsh=smoothstep(.56,.6,fbm3(p*5.+4.));al=mix(jg,vec3(.05,.12,.11),marsh*.8);
  float sea=smoothstep(.62,.64,1.-fbm3(p*3.+uSd));al=mix(al,vec3(.02,.05,.06),sea);spc=max(marsh*.5,sea*.8);bmp=.45*(1.-sea);
  clc=vec3(.64,.68,.68);
 }else if(uK==5){ // Ossane : géante de gaz violette, tempête rouge
  float w=fbm3(p*vec3(1.5,5.,1.5)+uSd)*2.;float lat=p.y+(w-1.)*.06;
  float b1=.5+.5*sin(lat*22.+fbm3(p*vec3(3.,10.,3.))*2.5),b2=.5+.5*sin(lat*55.+w*3.);
  al=mix(vec3(.28,.15,.46),vec3(.62,.42,.86),b1);al=mix(al,vec3(.82,.7,.95),b2*.25);
  vec3 sc=normalize(vec3(cos(.6),-.3,sin(.6)));vec3 t1=normalize(cross(vec3(0,1,0),sc)),t2=cross(sc,t1);
  vec2 lq=vec2(dot(p,t1),dot(p,t2))*vec2(1.,1.7);float rr=length(lq);float an=atan(lq.y,lq.x)+rr*16.;
  float sw=.5+.5*sin(an*2.+fbm3(p*12.)*3.);float stm=smoothstep(.27,.12,rr)*step(0.,dot(p,sc));
  al=mix(al,mix(vec3(.6,.12,.08),vec3(.95,.42,.26),sw),stm);
 }else if(uK==6){ // Méride : soufre, lacs d'acide vert
  float n=fbm3(p*3.2+uSd);float lk=smoothstep(.6,.63,fbm3(p*4.5+7.));
  vec3 sul=mix(vec3(.55,.47,.11),vec3(.92,.86,.32),smoothstep(.3,.75,n))*(.85+.25*fbm3(p*16.));
  al=mix(sul,vec3(.28,.55,.09),lk);spc=lk*.95;emi=vec3(.25,.6,.05)*lk*.04;bmp=.75*(1.-lk);clc=vec3(.86,.82,.48);
 }else if(uK==7){ // Naesepe : océan, archipels de corail, trois cyclones
  float h=fbm3(p*7.+uSd);float isl=smoothstep(.70,.72,h),reef=smoothstep(.6,.7,h);
  al=mix(vec3(.01,.06,.2),vec3(.03,.34,.5),reef);al=mix(al,vec3(.86,.88,.8),isl);spc=1.-isl;bmp=isl*.7;clc=vec3(.96);
 }else{ // Thalys : croûte de cristaux gelés, irisée
  vec3 v=vor3(p*7.+uSd);float edge=smoothstep(.0,.05,v.y-v.x);
  al=mix(vec3(.5,.68,.95),vec3(.84,.62,.94),v.z)*(.65+.35*edge);spc=1.;fac=v.z+.01;bmp=.25;
 }}

#if CITY
// villes des mondes colonisés, allumées sur la face de nuit (trois métropoles et leurs environs)
float cityAt(vec3 p){float s=0.;
 for(int i=0;i<3;i++){float fi=float(i);vec3 c=normalize(vec3(cos(fi*2.1+uSd),-.15+.35*sin(fi*1.7+uSd),sin(fi*2.1+uSd)));
  float d=1.-dot(p,c);s+=exp(-d*320.)*1.2+exp(-d*70.)*.3;}
 s+=smoothstep(.68,.74,fbm3(p*7.+11.))*.08;
 vec3 a=vor3(p*80.),b=vor3(p*210.);float pts=exp(-a.x*a.x*70.)*step(.4,a.z)+exp(-b.x*b.x*60.)*step(.55,b.z)*.55;
 return s*pts*1.5+s*s*.05;}
#endif

// relief au pixel (de près) : pente du terrain, en différences finies
float hgt(vec3 p){return fbm3(p*15.+uSd*1.3);}
// ombre d'une autre planète (éclipse), avec pénombre selon la taille apparente de l'étoile
float occl(vec3 P,vec3 L){float s=1.;for(int i=0;i<3;i++){if(i>=uNO)break;vec3 oc=uOcc[i].xyz-P;float t=dot(oc,L);if(t<=0.)continue;
  float dp=length(oc-L*t);float pw=max(t*uSunA,uOcc[i].w*.04);s*=smoothstep(uOcc[i].w-pw,uOcc[i].w+pw,dp);}return s;}
// la lumière traverse l'air : intégrée en 8 pas le long du regard, de ta à tb
vec3 scat(vec3 d,float ta,float tb,vec3 L,out vec3 tv){
 float H=uR*uAh;float dt=(tb-ta)/float(uN8);vec3 s=vec3(0),od=vec3(0);
 for(int i=0;i<uN8;i++){vec3 x=uE+d*(ta+dt*(float(i)+.5));float r=length(x-uC);float h=max(r-uR,0.)/H;float den=exp(-h*2.8);
  float mu=dot((x-uC)/r,L);float sh=smoothstep(-.22,.06,mu);
  vec3 sunT=exp(-BR*1.6*exp(-h*2.)/(max(mu,0.)+.09));
  float dd=den*dt/H;od+=BR*dd;s+=dd*sh*sunT*exp(-od*.25);}
 tv=exp(-od*.3);return s*mix(BR,vec3(1.),.42);}
vec3 atmCol(){return mix(vec3(.30,.55,1.),uAtm,.6);}
float phase(vec3 d,vec3 L){float c=dot(d,L);return .45*(1.+c*c)+1.2*pow(max(c,0.),10.);}
void main(){
 vec3 d=normalize(vW-uE);vec3 oc=uE-uC;float b=dot(oc,d);vec3 cp=oc-b*d;float dm=length(cp);
 float Ra=uR*(1.+uAh);float ha=sqrt(max(Ra*Ra-dm*dm,0.));
 if(uPass<.5){
  if(dm>uR+uPx||b>0.){discard;}
  float h=uR*uR-dm*dm;float tH=h>0.?-b-sqrt(h):-b;vec3 P=h>0.?uE+d*tH:uC+cp/max(dm,1e-4)*uR;
  vec3 n=normalize(P-uC);vec3 V=-d;vec3 L=normalize(uL-P);
  vec3 nb=rotX(n,uTilt);vec3 p=rotY(nb,uSpin);float cs=uSpin*1.18+uT*.004;vec3 pc=rotY(nb,cs);
  surf(p,pc,n,L);
  vec3 nsh=normalize(n+(L-n*dot(n,L))*.022);vec3 pcs=rotY(rotX(nsh,uTilt),cs);float cv[2];cv[1]=0.;
  for(int i=0;i<uNC;i++){cv[i]=cloudAt(i==0?pc:pcs);}cld=cv[0];
  // relief : la lumière rasante accroche les pentes (seulement de près)
  vec3 ns=n;
  if(uDet>0.&&bmp>0.){float e=.0025;float hs[4];for(int i=0;i<uN4;i++){hs[i]=hgt(p+(i==1?vec3(e,0,0):(i==2?vec3(0,e,0):(i==3?vec3(0,0,e):vec3(0)))));}vec3 g=vec3(hs[1]-hs[0],hs[2]-hs[0],hs[3]-hs[0])/e;
   g=rotX(rotY(g,-uSpin),-uTilt);g-=n*dot(g,n);ns=normalize(n-g*bmp*uDet*.03);}
  vec3 nn=ns;if(fac>0.){nn=normalize(ns+(vec3(h31(vec3(fac*91.)),h31(vec3(fac*37.,1.,2.)),h31(vec3(fac*53.,5.,3.)))-.5)*.55);}
  // houle sur les océans : mille petits reflets
  if(uDet>0.&&spc>.5&&fac<=0.){nn=normalize(nn+(vec3(vn3(p*70.+uT*.05),vn3(p*70.+5.3-uT*.04),vn3(p*70.+9.1))-.5)*.035*uDet);}
  float ndl=dot(n,L);float dif=clamp(dot(ns,L)*1.06+.02,0.,1.)*smoothstep(-.1,.08,ndl);
  float rs=1.;
  if(uRr.y>0.){float den=dot(L,uRn);if(abs(den)>1e-3){float t=-dot(P-uC,uRn)/den;if(t>0.){float rx=length(P+L*t-uC)/uR;rs=1.-.7*ringA(rx);}}}
  rs*=occl(P,L);
  // ombre des nuages au sol (décalée vers l'étoile)
  float csh=1.-cv[1]*.6*uCS;
  vec3 sunT=exp(-BR*.07*uAtk/(max(ndl,0.)+.06));
  vec3 lc=uLc*sunT*dif*rs;vec3 H=normalize(L+V);
  float nh=max(dot(nn,H),0.);
  float nhs=max(dot(ns,H),0.);float sp=(fac>0.?pow(nh,160.):pow(nhs,55.)*.4+pow(nh,420.)*.55*uDet)*spc*step(0.,ndl)*rs;
  vec3 col=al*lc*csh*(1.-cld*.45)+al*.03*max(dot(n,V),0.);
  {vec3 ps=vec3(0.);for(int i=0;i<uNO;i++){vec3 od=uOcc[i].xyz-P;float dl=max(length(od),1e-3);float k=min(1.,uOcc[i].w*uOcc[i].w/(dl*dl)*160.);
   vec3 Lo=normalize(uL-uOcc[i].xyz);float ph=.5+.5*dot(Lo,-od/dl);ps+=vec3(max(dot(ns,od/dl),0.)*k*ph);}
   col+=al*uLc*(ps*.06+.012*smoothstep(.15,-.3,ndl));}
  col+=uLc*sunT*sp*(1.-cld)*(fac>0.?1.5:.75)*csh;
  float fr=.02+.98*pow(clamp(1.-dot(nn,V),0.,1.),5.);col+=atmCol()*uLc*fr*spc*dif*.18*(1.-cld);
  if(fac>0.){float ir=dot(nn,V);col+=(.5+.5*cos(6.2831*(ir*2.2+vec3(0.,.33,.67))))*sp*1.3+al*.05*smoothstep(.8,1.,h31(vec3(floor(p*40.))))*dif;}
  float night=smoothstep(.1,-.14,ndl);
  col+=emi*(1.-dif*.75);

#if CITY
  if(uCity>0.){col+=vec3(1.,.7,.36)*cityAt(p)*lnd*night*(1.-cld*.7)*1.1*uCity;}
#endif

  col=mix(col,clc*(uLc*sunT*dif*rs*(.8+.32*cld)+.02),cld);
  // l'air vu à travers : surface un peu voilée, lumière diffusée par-dessus
  vec3 tv;vec3 sc=scat(d,max(0.,-b-ha),tH,normalize(uL-uC),tv);
  col=col*mix(vec3(1.),tv,min(1.,uAtk))+atmCol()*uLc*sc*phase(d,normalize(uL-uC))*uAtk*.42;
  float cov=clamp((uR-dm)/uPx+.5,0.,1.);
  vec4 cl=uVP*vec4(P,1.);gl_FragDepth=cl.z/cl.w*.5+.5;
  o=vec4(col*cov*uFade,cov);return;}
 gl_FragDepth=gl_FragCoord.z;
 float x=(dm-uR)/uR;bool inside=length(oc)<Ra;
 if(x<0.||(b>0.&&!inside)){o=vec4(0);return;}
 vec3 L=normalize(uL-uC);vec3 col=vec3(0);
 if(dm<Ra){vec3 tv;vec3 sc=scat(d,max(0.,-b-ha),-b+ha,L,tv);col+=atmCol()*uLc*sc*phase(d,L)*uAtk*.42;}
 vec3 n=cp/dm;float lit=smoothstep(-.35,.55,dot(n,L));
 float g=exp(-x*5.)*lit*.05*uAtk;
 float fw=pow(max(dot(d,L),0.),6.)*exp(-x*12.)*1.2*uAtk;
 col+=uAtm*(g+fw);
 o=vec4(col*uFade,0.);}`;
    // anneaux de glace de Celean : un disque dans le plan de l'équateur, ombre de la planète
    const FS_RING = `#version 300 es
precision highp float;in vec3 vW;in vec2 vQ;out vec4 o;
uniform vec3 uE,uC,uL,uLc,uRn;uniform float uR,uFade,uSd;
${NOISE}
float ringA(float rx){float a=.25+.5*vn(vec2(rx*22.,.5))+.25*vn(vec2(rx*70.,3.));a*=smoothstep(1.36,1.44,rx)*(1.-smoothstep(2.15,2.3,rx));a*=1.-.85*smoothstep(.045,.01,abs(rx-1.83));return a*.8;}
void main(){float rx=length(vQ)*2.35;float a=ringA(rx);if(a<.01)discard;
 vec3 L=normalize(uL-vW);vec3 oc=vW-uC;float b=dot(oc,L);float c=dot(oc,oc)-uR*uR;float hh=b*b-c;
 float sh=(b<0.&&hh>0.)?smoothstep(0.,uR*uR*.08,hh):0.;sh=1.-sh*.92;
 vec3 V=normalize(uE-vW);float dif=abs(dot(uRn,L))*.6+.42;float fw=pow(max(dot(-V,L),0.),8.)*.8;
 vec3 col=mix(vec3(.6,.7,.8),vec3(.88,.93,.99),.5+.5*sin(rx*71.+uSd))*uLc*(dif+fw)*sh;
 o=vec4(col*a*uFade,a*uFade);}`;
    // portes de saut : un anneau en métal, éclairé par l'étoile, feux de position éteints (porte inactive)
    const VS_GATE = `#version 300 es
in vec3 aP;in vec3 aN;in vec2 aU;uniform mat4 uVP;uniform vec3 uO,uX,uY,uZ;uniform float uS;out vec3 vW,vNn;out vec2 vU;
void main(){vec3 w=uO+(uX*aP.x+uY*aP.y+uZ*aP.z)*uS;vNn=normalize(uX*aN.x+uY*aN.y+uZ*aN.z);vW=w;vU=aU;gl_Position=uVP*vec4(w,1.);}`;
    const FS_GATE = `#version 300 es
precision highp float;in vec3 vW,vNn;in vec2 vU;out vec4 o;
uniform vec3 uE,uL,uLc,uGc;uniform float uT,uFade,uSel;
void main(){vec3 n=normalize(vNn);vec3 L=normalize(uL-vW),V=normalize(uE-vW);if(dot(n,V)<0.)n=-n;
 float pan=step(.06,fract(vU.x*48./6.2831853));
 vec3 base=mix(vec3(.07,.075,.09),vec3(.2,.21,.25),pan)*(1.+vU.y*.6);
 float dif=max(dot(n,L),0.);float sp=pow(max(dot(n,normalize(L+V)),0.),40.)*.22*(.6+.4*sin(vU.x*37.+vW.y*.4));
 vec3 col=base*(dif*uLc*1.4+.045)+uLc*sp*pan;
 float rim=pow(clamp(1.-dot(n,V),0.,1.),3.);col+=uGc*rim*.08;
 float node=vU.y*(.55+.45*sin(uT*1.3+vU.x*3.));col+=vec3(1.,.5,.18)*node*.35;
 col+=uGc*uSel*.12;
 o=vec4(col*uFade,1.);}`;
    // halo d'une porte (pulse lentement, D401) : dessiné dans le plan de l'anneau
    const FS_HALO = `#version 300 es
precision highp float;in vec3 vW;in vec2 vQ;out vec4 o;uniform vec3 uGc;uniform float uT,uFade,uSel;
void main(){float r=length(vQ)*1.6;float pu=.55+.45*sin(uT*1.6);
 float g=exp(-abs(r-1.)*22.)*(.22+.25*pu)+exp(-abs(r-1.)*5.)*.05*pu+smoothstep(1.,0.,r)*.015;
 g*=1.+uSel*1.2;o=vec4(uGc*g*uFade,0.);}`;
    // plan d'un système : poussière d'Orvande, voile de la ceinture d'Hélia, puis la brume au-delà des portes (D116, D148)
    const VS_SYS = `#version 300 es
in vec2 aP;uniform mat4 uVP;uniform vec3 uC;uniform float uY,uSz;out vec2 vP;
void main(){vP=aP*uSz;gl_Position=uVP*vec4(uC.x+vP.x,uC.y+uY,uC.z+vP.y,1.);}`;
    const FS_SYS = `#version 300 es
precision highp float;in vec2 vP;out vec4 o;
uniform float uT,uSim,uGR,uMode,uFade,uK,uY;uniform vec3 uFog,uLc,uC,uE;
${NOISE}
void main(){float r=length(vP),th=atan(vP.y,vP.x);float gR=uGR;
 if(uMode<.5){vec3 col=vec3(0);
  if(uK>.5&&uK<1.5){float sw=th-r*.012+uSim*.02;vec2 q=vec2(cos(sw),sin(sw))*r;
   float d=fbm(q*.02+3.)*.6+fbm(q*.06)*.4;float dens=smoothstep(.38,.8,d)*smoothstep(45.,90.,r)*(1.-smoothstep(215.,300.,r));
   col+=vec3(1.,.3,.16)*dens*.32*(.4+.6*exp(-r/160.))*uLc;}
  if(uK<.5){float bd=exp(-pow(abs(r-288.)/17.,2.))*(.4+.6*fbm(vP*.05+2.));col+=vec3(.9,.72,.55)*bd*.05;}
  float oc=exp(-pow(abs(r-gR*.86)/(gR*.06),2.))*fbm(vP/(gR*.05)+uK*5.);col+=uLc*vec3(.6,.55,.5)*oc*.04;
  o=vec4(col*uFade,0.);return;}
 float m=smoothstep(gR*.99,gR*1.42,r)*(1.-smoothstep(gR*1.95,gR*2.55,r));
 if(m<.002){o=vec4(0);return;}
 float hf=1.-smoothstep(.0012,.005,fwidth(r)/gR);
 float sg=uMode>1.5?-1.:1.;vec2 q=rot(uT*.004*sg+uMode)*vP;float w=fbm(q/(gR*.5)+7.+uMode);
 float n=fbm(q/(gR*.2)+vec2(cos(th+w*3.),sin(th+w*3.))*1.1);float n2=hf>.01?fbm(rot(-uT*.008*sg)*vP/(gR*.09)+11.+uMode*3.):.5;
 n2=mix(.5,n2,hf);float fd=smoothstep(.2,.86,n*.72+n2*.28);fd=fd*fd*(3.-2.*fd);
 vec3 W=uC+vec3(vP.x,uY,vP.y);vec3 V=normalize(W-uE),Ld=normalize(W-uC);
 float lit=.42+.9*exp(-(r-gR)/(gR*.5));float fw=pow(max(dot(Ld,V),0.),5.)*1.4+.25*pow(max(dot(Ld,V),0.),1.5);
 vec3 fc=uFog*(.025+.4*fd)*lit*(1.+fw)*mix(vec3(1.),uLc,.35);
 float a=m*(.14+.46*fd)*.6;o=vec4(fc*a*uFade,a*uFade);}`;
    // points : cailloux des ceintures (relief éclairé) et poussières
    const VS_RK = `#version 300 es
in vec4 aP;in vec4 aC;uniform mat4 uVP;uniform vec3 uSC[3],uLC[3],uRC[3];uniform float uSK[3];uniform float uSim,uPx,uMode,uFade,uMx;uniform vec3 uBR,uBU,uBB,uE;
out vec3 vC,vL;out float vSd,vA;
void main(){int s=int(aC.x+.5);vec3 C=uSC[s];float an=aP.y+6.2831853*uSK[s]*pow(aP.x,-1.5)*uSim/24.;
 vec3 w=C+vec3(cos(an)*aP.x,aP.z,sin(an)*aP.x);vec4 c=uVP*vec4(w,1.);gl_Position=c;
 float px=aP.w*uPx/max(c.w,.1);vSd=aC.y;vec3 ld=normalize(C-w);vL=vec3(dot(ld,uBR),dot(ld,uBU),dot(ld,uBB));
 if(uMode<.5){if(px<.3||px>uMx){gl_Position=vec4(2.,2.,2.,1.);}gl_PointSize=clamp(px,1.,26.);vA=min(1.,px*px);vC=uRC[s]*(.55+.5*aC.y)*uLC[s];}
 else{float sz=clamp(px*2.6,1.2,14.);gl_PointSize=sz;float fw=.6+.9*pow(max(dot(normalize(w-uE),ld*-1.),0.),4.);
  vA=aC.w*min(1.,px*2.6/1.2)*min(1.,9./sz);vC=uLC[s]*vec3(.9,.8,.7)*fw*vA*uFade;}}`;
    const FS_RK = `#version 300 es
precision highp float;in vec3 vC,vL;in float vSd,vA;out vec4 o;uniform float uMode,uFade;
${NOISE}
void main(){vec2 q=gl_PointCoord*2.-1.;q.y=-q.y;
 if(uMode>.5){float d=dot(q,q);o=vec4(vC*(exp(-d*4.)+.2*exp(-d*1.2))*max(0.,1.-d),0.);return;}
 float an=atan(q.y,q.x);float ed=.82+.18*vn(vec2(an*1.6+vSd*40.,vSd*13.));float r=length(q);if(r>ed)discard;
 vec3 n=normalize(vec3(q/ed,sqrt(max(0.,1.-r*r/(ed*ed)))));float l=max(dot(n,normalize(vL)),0.);
 float cr=.8+.3*vn(q*3.+vSd*20.);vec3 col=vC*(l*1.25+.025)*cr;float cov=vA*smoothstep(ed,ed-.15,r);
 o=vec4(col*cov*uFade,cov);}`;
    // rochers proches : de vrais cailloux à facettes (instances), éclairés par leur étoile ; les lointains restent des points
    const VS_RM = `#version 300 es
in vec3 aV;in vec3 aNm;in vec4 aI;in vec4 aJ;uniform mat4 uVP;uniform vec3 uRC[3];uniform float uT;
out vec3 vW,vN,vC;flat out int vS;
vec3 rr(vec3 v,vec3 k,float a){return v*cos(a)+cross(k,v)*sin(a)+k*dot(k,v)*(1.-cos(a));}
void main(){float sd=aJ.x;int s=int(aJ.y+.5);vS=s;
 vec3 ax=normalize(vec3(sin(sd*12.9),cos(sd*7.3),sin(sd*3.1+1.)));float an=sd*6.2831+uT*(.04+.12*fract(sd*13.));
 vec3 sc=vec3(1.+.55*fract(sd*3.7),.62+.4*fract(sd*5.3),.8+.45*fract(sd*9.1));
 vec3 w=aI.xyz+rr(aV*sc,ax,an)*aI.w*.5;vW=w;vN=rr(aNm/sc,ax,an);vC=uRC[s]*(.55+.5*fract(sd*17.));gl_Position=uVP*vec4(w,1.);}`;
    const FS_RM = `#version 300 es
precision highp float;in vec3 vW,vN,vC;flat in int vS;out vec4 o;uniform vec3 uSC[3],uLC[3],uE;uniform float uFade;
${NOISE}
void main(){vec3 n=normalize(vN);vec3 V=normalize(uE-vW);if(dot(n,V)<0.)n=-n;
 vec3 sc=vS==0?uSC[0]:(vS==1?uSC[1]:uSC[2]);vec3 lc=vS==0?uLC[0]:(vS==1?uLC[1]:uLC[2]);
 vec3 L=normalize(sc-vW);float dif=max(dot(n,L),0.);float rim=pow(clamp(1.-dot(n,V),0.,1.),3.)*.12;
 float cr=.78+.35*vn3(vW*3.1);vec3 col=vC*cr*lc*(dif*1.3+.028)+lc*rim*dif*.4;
 o=vec4(col*uFade,1.);}`;
    // poussières proches : une boîte de grains qui suit la caméra (repliée sur elle-même), donc elles défilent au premier plan
    const VS_ND = `#version 300 es
in vec4 aP;uniform mat4 uVP;uniform vec3 uE,uCol;uniform float uS,uPx,uFade;out vec3 vC;
void main(){vec3 rel=(fract(aP.xyz-uE/uS)-.5)*uS;vec4 c=uVP*vec4(uE+rel,1.);gl_Position=c;
 float dd=length(rel)/uS;float e=(1.-smoothstep(.3,.5,dd))*smoothstep(.02,.07,dd);
 float sz=aP.w*uS*.0022*uPx/max(c.w,1e-3);float ps=clamp(sz,1.,6.);
 vC=uCol*e*uFade*min(1.,sz*sz)*min(1.,2.4/ps)*step(0.,c.w);gl_PointSize=ps;}`;
    const FS_ND = `#version 300 es
precision mediump float;in vec3 vC;out vec4 o;
void main(){float d=length(gl_PointCoord-.5)*2.;o=vec4(vC*exp(-d*d*4.)*max(0.,1.-d*d),0.);}`;
    // étoiles en relief tout autour du secteur (parallaxe quand on passe d'un système à l'autre)
    const VS_ST = `#version 300 es
in vec4 aP;in vec4 aC;uniform mat4 uVP;uniform float uPx,uT,uFade,uRM;out vec3 vC;
void main(){vec4 c=uVP*vec4(aP.xyz,1.);gl_Position=c;float s=aP.w*uPx/max(c.w,1.);
 float tw=uRM>.5?1.:.78+.22*sin(uT*(1.2+aC.a*3.)+aC.a*90.);float sz=max(s,1.4);
 vC=aC.rgb*tw*uFade*min(1.,(s*s)/(1.4*1.4))*min(1.,(7.*7.)/(sz*sz)+.35);gl_PointSize=min(sz,7.);}`;
    const FS_ST = `#version 300 es
precision mediump float;in vec3 vC;out vec4 o;
void main(){vec2 p=gl_PointCoord-.5;float d=length(p)*2.;float a=(exp(-d*d*5.)+.25*exp(-d*d*1.4))*max(0.,1.-d*d);o=vec4(vC*a,0.);}`;
    // traits lissés à l'écran : orbites
    const VS_LN = `#version 300 es
in vec4 aP;in vec4 aC;in vec2 aD;out vec4 vC;out vec2 vD;void main(){gl_Position=aP;vC=aC;vD=aD;}`;
    const FS_LN = `#version 300 es
precision highp float;in vec4 vC;in vec2 vD;out vec4 o;uniform float uFade;
void main(){float x=abs(vC.a);float core=1.-smoothstep(vD.y-.55,vD.y+.55,x);float glow=exp(-x/2.)*.32;
 float da=1.;if(vD.x>=0.){float f=fract(vD.x);da=smoothstep(0.,.04,f)*(1.-smoothstep(.5,.54,f));}
 o=vec4(vC.rgb*(core+glow)*da*uFade,0.);}`;
    // halos à l'écran : éclat d'étoile et trait d'objectif (moteur Galaxie)
    const VS_SPR = `#version 300 es
in vec2 aQ;uniform vec2 uC,uS,uV;uniform float uA;out vec2 vQ;
void main(){vQ=aQ;float c=cos(uA),s=sin(uA);vec2 p=uC+mat2(c,s,-s,c)*(aQ*uS);vec2 n=p/uV*2.-1.;gl_Position=vec4(n.x,-n.y,0,1);}`;
    const FS_SPR = `#version 300 es
precision highp float;in vec2 vQ;out vec4 o;uniform int uK2;uniform vec3 uCo;
void main(){float a=0.;vec2 q=vQ;
 if(uK2==0){float r=length(q);a=exp(-r*r*7.)+.35*exp(-r*r*2.2)+.06/(1.+r*r*60.);a*=1.-smoothstep(.8,1.,r);}
 else{a=exp(-abs(q.y)*abs(q.y)*60.)*pow(1.-min(abs(q.x),1.),3.);a+=exp(-q.y*q.y*900.)*pow(1.-min(abs(q.x),1.),6.)*.8;}
 o=vec4(uCo*a,0.);}`;
    const FS_DOWN = `#version 300 es
precision highp float;in vec2 vN;out vec4 o;uniform sampler2D uS;uniform vec2 uTx;uniform float uThr;
void main(){vec2 uv=vN*.5+.5;vec3 c=texture(uS,uv).rgb*4.;
 c+=texture(uS,uv+uTx*vec2(-1,-1)).rgb+texture(uS,uv+uTx*vec2(1,-1)).rgb+texture(uS,uv+uTx*vec2(-1,1)).rgb+texture(uS,uv+uTx*vec2(1,1)).rgb;c/=8.;
 if(any(isnan(c))||any(isinf(c))||c.r+c.g+c.b>3e4)c=vec3(0.);
 if(uThr>0.){float l=max(c.r,max(c.g,c.b));float kn=.28;float sq=clamp(l-uThr+kn,0.,2.*kn);sq=sq*sq/(4.*kn);c*=max(sq,l-uThr)/max(l,1e-4);}
 o=vec4(c,1.);}`;
    const FS_UP = `#version 300 es
precision highp float;in vec2 vN;out vec4 o;uniform sampler2D uS;uniform vec2 uTx;
void main(){vec2 uv=vN*.5+.5;vec3 c=texture(uS,uv).rgb*4.;
 c+=(texture(uS,uv+uTx*vec2(0,-1)).rgb+texture(uS,uv+uTx*vec2(-1,0)).rgb+texture(uS,uv+uTx*vec2(1,0)).rgb+texture(uS,uv+uTx*vec2(0,1)).rgb)*2.;
 c+=texture(uS,uv+uTx*vec2(-1,-1)).rgb+texture(uS,uv+uTx*vec2(1,-1)).rgb+texture(uS,uv+uTx*vec2(-1,1)).rgb+texture(uS,uv+uTx*vec2(1,1)).rgb;
 o=vec4(c/16.,1.);}`;
    const FS_COMP = `#version 300 es
precision highp float;in vec2 vN;out vec4 o;uniform sampler2D uS,uB;uniform float uBI,uBlur,uDive,uDT,uAsp,uWash;uniform vec2 uBC;uniform vec3 uDC,uGrade,uLift;
${NOISE}
void main(){vec2 uv=vN*.5+.5;vec3 c;
 if(uBlur>.002){vec2 dr=uv-uBC;c=vec3(0);float j=h21(gl_FragCoord.xy+fract(uDT*7.)*91.);for(int i=0;i<20;i++){float t=(float(i)+j)/20.;vec2 q=uv-dr*t*uBlur*.065;c+=texture(uS,q).rgb+texture(uB,q).rgb*uBI;}c/=20.;}
 else c=texture(uS,uv).rgb+texture(uB,uv).rgb*uBI;
 if(any(isnan(c))||any(isinf(c)))c=vec3(0.);
 float l=dot(c,vec3(.2126,.7152,.0722));float lt=l<.78?l:.78+.22*(1.-exp(-(l-.78)/.22));c*=lt/max(l,1e-4);
 c=c*uGrade+uLift*(1.-smoothstep(0.,.45,l));
 if(uWash>0.){c=mix(c,c*vec3(.86,.8,1.12)+vec3(.05,.035,.1)*(1.-smoothstep(0.,.6,l)),uWash);}
 c=min(c,vec3(1.));
 if(uDive>0.){vec2 q=(uv-uBC)*vec2(uAsp,1.);float cl=0.;
  for(int i=0;i<5;i++){float fi=float(i);float ph=fract(uDT*.5+fi*.2);float sc=exp2(ph*3.6)*.35;
   float a=smoothstep(0.,.35,ph)*(1.-smoothstep(.62,1.,ph));vec2 z=q/sc*2.4+fi*7.3;
   float n=fbm(z)*.65+fbm(z*2.7+3.)*.35;cl+=smoothstep(.46,.78,n)*a;}
  float k1=smoothstep(.6,.78,uDive),k2=smoothstep(.8,.92,uDive),k3=smoothstep(.92,1.,uDive);
  vec3 cc=mix(uDC,vec3(1.),.55);c=mix(c,cc*(.82+.3*cl),clamp(cl*.78*k1+k1*.2,0.,1.));
  c=mix(c,mix(cc,vec3(1.),.4),k2);c=mix(c,vec3(.012,.04,.07),k3);}
 o=vec4(c,1.);}`;

    // ---------- programmes : tous lancés d'un coup, le pilote les compile pendant qu'on fabrique le reste (comme la Galaxie) ----------
    const KPC = gl.getExtension('KHR_parallel_shader_compile'), PROGS = [];
    const shd = (t, s) => { const o = gl.createShader(t); gl.shaderSource(o, s); gl.compileShader(o); return o; };
    const prog = (vs, fs) => {
      const p = gl.createProgram(), a = shd(gl.VERTEX_SHADER, vs), b = shd(gl.FRAGMENT_SHADER, fs); gl.attachShader(p, a); gl.attachShader(p, b);
      gl.bindAttribLocation(p, 0, 'aP'); gl.bindAttribLocation(p, 0, 'aQ'); gl.bindAttribLocation(p, 1, 'aC'); gl.bindAttribLocation(p, 1, 'aN'); gl.bindAttribLocation(p, 2, 'aD'); gl.bindAttribLocation(p, 2, 'aU'); gl.bindAttribLocation(p, 0, 'aV'); gl.bindAttribLocation(p, 1, 'aNm'); gl.bindAttribLocation(p, 2, 'aI'); gl.bindAttribLocation(p, 3, 'aJ');
      gl.linkProgram(p); const o = { p, u: {}, a, b }; PROGS.push(o); return o;
    };
    const progsReady = () => !KPC || PROGS.every((o) => gl.getProgramParameter(o.p, KPC.COMPLETION_STATUS_KHR));
    const finishOne = (o) => { if (!gl.getProgramParameter(o.p, gl.LINK_STATUS)) throw new Error(gl.getShaderInfoLog(o.a) || gl.getShaderInfoLog(o.b) || gl.getProgramInfoLog(o.p));
      const n = gl.getProgramParameter(o.p, gl.ACTIVE_UNIFORMS); for (let i = 0; i < n; i++) { const a = gl.getActiveUniform(o.p, i); o.u[a.name.replace('[0]', '')] = gl.getUniformLocation(o.p, a.name); } };
    const progsFinish = () => PROGS.forEach(finishOne);
    const P_SUN = prog(VS_IMP, FS_SUN), P_BG = prog(VS_FULL, FS_BG), P_SYS = prog(VS_SYS, FS_SYS), P_RK = prog(VS_RK, FS_RK);
    const P_RI = prog(VS_IMP, FS_RING), P_GA = prog(VS_GATE, FS_GATE), P_HA = prog(VS_IMP, FS_HALO), P_ST = prog(VS_ST, FS_ST), P_LN = prog(VS_LN, FS_LN), P_SP = prog(VS_SPR, FS_SPR);
    const P_ND = prog(VS_ND, FS_ND), P_RM = prog(VS_RM, FS_RM), P_DN = prog(VS_FULL, FS_DOWN), P_UP = prog(VS_FULL, FS_UP), P_CO = prog(VS_FULL, FS_COMP);
    // les planètes en dernier et à part : l'image démarre sans elles (au début de l'arrivée elles ne font que quelques pixels), chacune apparaît dès qu'elle est prête
    const P_PLAS = [0, 1, 2, 3, 4, 5, 6, 7, 8].map((k) => prog(VS_IMP, FS_PLA(k))); PROGS.splice(PROGS.length - 9, 9);
    let nPla = 0; const plaReady = () => { P_PLAS.forEach((o) => { if (o.ok || (KPC && !gl.getProgramParameter(o.p, KPC.COMPLETION_STATUS_KHR))) return; finishOne(o); o.ok = true; nPla++; }); };
    mk('shaders');

    // ---------- cibles de rendu : image en demi-flottants + profondeur, six niveaux d'éclat ----------
    const HF = !!gl.getExtension('EXT_color_buffer_float');
    const mkRT = (w, h, depth) => { const t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t);
      gl.texImage2D(gl.TEXTURE_2D, 0, HF ? gl.RGBA16F : gl.RGBA8, w, h, 0, gl.RGBA, HF ? gl.HALF_FLOAT : gl.UNSIGNED_BYTE, null);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      const f = gl.createFramebuffer(); gl.bindFramebuffer(gl.FRAMEBUFFER, f); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, t, 0);
      let rb = null; if (depth) { rb = gl.createRenderbuffer(); gl.bindRenderbuffer(gl.RENDERBUFFER, rb); gl.renderbufferStorage(gl.RENDERBUFFER, gl.DEPTH_COMPONENT24, w, h); gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, rb); }
      gl.bindFramebuffer(gl.FRAMEBUFFER, null); return { t, f, w, h, rb }; };
    let RT = null;
    const mkAll = () => { if (RT) [RT.sc].concat(RT.lv).forEach((x) => { gl.deleteTexture(x.t); gl.deleteFramebuffer(x.f); if (x.rb) gl.deleteRenderbuffer(x.rb); });
      RT = { sc: mkRT(cv.width, cv.height, true), lv: [] }; let w = cv.width, h = cv.height; for (let i = 0; i < 6; i++) { w = Math.max(1, w >> 1); h = Math.max(1, h >> 1); RT.lv.push(mkRT(w, h, false)); } };
    mkAll(); mk('fbo');

    // ---------- géométrie ----------
    const vao = (fn) => { const v = gl.createVertexArray(); gl.bindVertexArray(v); fn(); gl.bindVertexArray(null); return v; };
    const buf = (data, usage) => { const b = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.bufferData(gl.ARRAY_BUFFER, data, usage || gl.STATIC_DRAW); return b; };
    const vQd = vao(() => { buf(new Float32Array([-1, -1, 1, -1, -1, 1, -1, 1, 1, -1, 1, 1])); gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0); });
    const vBg = gl.createVertexArray();
    // porte de saut en relief : anneau blindé à panneaux, anneau intérieur et rayons, deux anneaux de renfort, huit mâchoires,
    // quatre antennes ; les feux de position (éteints, porte inactive) sont au bout des mâchoires et des antennes
    const gv = [];
    const V3 = (a, b, k) => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k];
    const push = (p, n, u, f) => gv.push(p[0], p[1], p[2], n[0], n[1], n[2], u, f);
    const torus = (R0, tube, zo, sq, UU, VV) => { const pt = (u, v) => { const x = Math.cos(u), y = Math.sin(u), cx = Math.cos(v), cz = Math.sin(v);
        return { p: [x * (R0 + tube * cx), y * (R0 + tube * cx), zo + tube * cz * sq], n: [x * cx, y * cx, cz] }; };
      for (let i = 0; i < UU; i++) for (let j = 0; j < VV; j++) { const u0 = i / UU * Math.PI * 2, u1 = (i + 1) / UU * Math.PI * 2, v0 = j / VV * Math.PI * 2, v1 = (j + 1) / VV * Math.PI * 2;
        [[u0, v0], [u1, v0], [u0, v1], [u0, v1], [u1, v0], [u1, v1]].forEach(([u, v]) => { const q = pt(u, v); push(q.p, q.n, u, 0); }); } };
    const box = (c, e1, e2, e3, u, f) => { const E = [e1, e2, e3];
      for (let i = 0; i < 3; i++) for (const s of [-1, 1]) { const a = E[i], b = E[(i + 1) % 3], d = E[(i + 2) % 3], l = Math.hypot(a[0], a[1], a[2]) || 1, n = [a[0] * s / l, a[1] * s / l, a[2] * s / l];
        const fc = V3(c, a, s), q = [V3(V3(fc, b, -1), d, -1), V3(V3(fc, b, 1), d, -1), V3(V3(fc, b, 1), d, 1), V3(V3(fc, b, -1), d, 1)];
        [0, 1, 2, 0, 2, 3].forEach((k) => push(q[k], n, u, f)); } };
    const radial = (an, r0, r1, ht, hz, z0, f) => { const R = [Math.cos(an), Math.sin(an), 0], T = [-Math.sin(an), Math.cos(an), 0];
      box(V3([0, 0, z0], R, (r0 + r1) / 2), R.map((v) => v * (r1 - r0) / 2), T.map((v) => v * ht), [0, 0, hz], an, f); };
    torus(1, 0.07, 0, 1.6, 160, 10);
    torus(0.84, 0.022, 0, 1, 120, 6);
    torus(1, 0.018, 0.17, 1, 120, 6); torus(1, 0.018, -0.17, 1, 120, 6);
    for (let k = 0; k < 8; k++) { const an = (k + 0.5) * Math.PI / 4; radial(an, 0.8, 1.18, 0.05, 0.2, 0, 0); radial(an, 1.18, 1.23, 0.03, 0.05, 0, 1); }
    for (let k = 0; k < 16; k++) radial(k * Math.PI / 8, 0.85, 0.94, 0.008, 0.008, 0, 0);
    for (let k = 0; k < 4; k++) { const an = k * Math.PI / 2; radial(an, 1.06, 1.44, 0.011, 0.011, 0, 0); radial(an, 1.44, 1.47, 0.022, 0.022, 0, 1); }
    const nGate = gv.length / 8;
    const vGa = vao(() => { buf(new Float32Array(gv)); gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 32, 0); gl.enableVertexAttribArray(1); gl.vertexAttribPointer(1, 3, gl.FLOAT, false, 32, 12); gl.enableVertexAttribArray(2); gl.vertexAttribPointer(2, 2, gl.FLOAT, false, 32, 24); });
    const nrm0 = (a) => { const l = Math.hypot(a[0], a[1], a[2]) || 1; return [a[0] / l, a[1] / l, a[2] / l]; }, cross0 = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let sd = 4242; const rnd = () => { sd = (sd * 16807) % 2147483647; return sd / 2147483647; }; const gs = () => (rnd() + rnd() + rnd() - 1.5) / 1.5;
    // étoiles en relief : une coquille autour du secteur
    const NST = 5200, st = new Float32Array(NST * 8);
    for (let i = 0; i < NST; i++) { const th = rnd() * Math.PI * 2, ph = Math.acos(2 * rnd() - 1), R = 9000 + rnd() * 7000; const b = Math.pow(rnd(), 3), warm = rnd() > 0.7, I = 0.25 + b * 1.1;
      st.set([-700 + Math.cos(th) * Math.sin(ph) * R, Math.cos(ph) * R * 0.8, 1200 + Math.sin(th) * Math.sin(ph) * R, 16 + b * 36, (warm ? 1 : 0.74) * I, (warm ? 0.88 : 0.84) * I, (warm ? 0.74 : 1) * I, rnd()], i * 8); }
    const vSt = vao(() => { buf(st); gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 4, gl.FLOAT, false, 32, 0); gl.enableVertexAttribArray(1); gl.vertexAttribPointer(1, 4, gl.FLOAT, false, 32, 16); });
    // ceintures : celle d'Hélia (entre Teide et Celean, comme le jeu) et le nuage d'astéroïdes juste avant les portes de chaque système (D148)
    const rocks = [], dust = [];
    const belt = (si, r0, w, nR, nD, h) => { for (let i = 0; i < nR; i++) rocks.push(r0 + gs() * w, rnd() * 6.2832, gs() * h, 0.32 + Math.pow(rnd(), 5) * 2.3, si, rnd(), 0, 1);
      for (let i = 0; i < nD; i++) dust.push(r0 + gs() * w * 1.4, rnd() * 6.2832, gs() * h * 1.6, 1.4 + rnd() * 2.4, si, rnd(), 0, 0.04 + rnd() * 0.08); };
    belt(0, 288, 13, 2600, 5200, 4);
    SYS.forEach((S) => belt(S.i, S.gR * 0.86, S.gR * 0.055, 1500, 2600, 9));
    const nRk = rocks.length / 8, nDu = dust.length / 8;
    const NND = 420, nd = new Float32Array(NND * 4); for (let i = 0; i < NND; i++) nd.set([rnd(), rnd(), rnd(), 0.5 + rnd()], i * 4);
    const vNd = vao(() => { buf(nd); gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 4, gl.FLOAT, false, 16, 0); });
    const ptsVao = (arr) => vao(() => { buf(new Float32Array(arr)); gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 4, gl.FLOAT, false, 32, 0); gl.enableVertexAttribArray(1); gl.vertexAttribPointer(1, 4, gl.FLOAT, false, 32, 16); });
    const vRk = ptsVao(rocks), vDu = ptsVao(dust);
    const rkMesh = (() => { const t = (1 + Math.sqrt(5)) / 2; let V = [[-1, t, 0], [1, t, 0], [-1, -t, 0], [1, -t, 0], [0, -1, t], [0, 1, t], [0, -1, -t], [0, 1, -t], [t, 0, -1], [t, 0, 1], [-t, 0, -1], [-t, 0, 1]].map(nrm0);
      let F = [[0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8], [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1]];
      for (let it = 0; it < 2; it++) { const mid = {}, NF = []; const m = (a, b) => { const k = a < b ? a + '_' + b : b + '_' + a; if (mid[k] === undefined) { mid[k] = V.length; V.push(nrm0([(V[a][0] + V[b][0]) / 2, (V[a][1] + V[b][1]) / 2, (V[a][2] + V[b][2]) / 2])); } return mid[k]; };
        F.forEach(([a, b, c]) => { const ab = m(a, b), bc = m(b, c), ca = m(c, a); NF.push([a, ab, ca], [b, bc, ab], [c, ca, bc], [ab, bc, ca]); }); F = NF; }
      const bump = (p) => 1 + 0.2 * Math.sin(3.1 * p[0] + 1.3) * Math.sin(2.7 * p[1] + 0.4) * Math.sin(3.3 * p[2] + 2.1) + 0.09 * Math.sin(7.1 * p[0] + 2.) * Math.sin(6.3 * p[1] + 1.) * Math.sin(6.9 * p[2]) - 0.12 * Math.max(0, Math.cos(4 * p[0] + 1.7 * p[2]) - 0.6);
      V = V.map((p) => p.map((v) => v * bump(p))); const out = [];
      F.forEach(([a, b, c]) => { const A = V[a], B = V[b], C = V[c]; const n = nrm0(cross0([B[0] - A[0], B[1] - A[1], B[2] - A[2]], [C[0] - A[0], C[1] - A[1], C[2] - A[2]])); [A, B, C].forEach((p) => out.push(p[0], p[1], p[2], n[0], n[1], n[2])); });
      return new Float32Array(out); })();
    const nRm = rkMesh.length / 6, RMAX = 700, RI = new Float32Array(RMAX * 8), riBuf = gl.createBuffer();
    const vRm = vao(() => { buf(rkMesh); gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 24, 0); gl.enableVertexAttribArray(1); gl.vertexAttribPointer(1, 3, gl.FLOAT, false, 24, 12);
      gl.bindBuffer(gl.ARRAY_BUFFER, riBuf); gl.bufferData(gl.ARRAY_BUFFER, RI.byteLength, gl.DYNAMIC_DRAW);
      gl.enableVertexAttribArray(2); gl.vertexAttribPointer(2, 4, gl.FLOAT, false, 32, 0); gl.vertexAttribDivisor(2, 1); gl.enableVertexAttribArray(3); gl.vertexAttribPointer(3, 4, gl.FLOAT, false, 32, 16); gl.vertexAttribDivisor(3, 1); });
    // traits : tampon refait à chaque image (orbites, projetées à l'écran)
    const LNMAX = 60000, LB = new Float32Array(LNMAX * 10); let nL = 0;
    const lnBuf = gl.createBuffer();
    const vLn = vao(() => { gl.bindBuffer(gl.ARRAY_BUFFER, lnBuf); gl.bufferData(gl.ARRAY_BUFFER, LB.byteLength, gl.DYNAMIC_DRAW);
      gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 4, gl.FLOAT, false, 40, 0); gl.enableVertexAttribArray(1); gl.vertexAttribPointer(1, 4, gl.FLOAT, false, 40, 16); gl.enableVertexAttribArray(2); gl.vertexAttribPointer(2, 2, gl.FLOAT, false, 40, 32); });
    mk('geometrie');

    // ---------- temps du système (horloge du jeu : orbites simulées, D569) ----------
    // D1563 : dans le jeu, `sim` est la vraie heure (heures réelles depuis l'instant zéro) : les planètes sont là où la règle
    // du saut les met. `simV` ne sert qu'à l'œil : la rotation des mondes, les roches de la ceinture.
    let sim = self.heure ? self.heure() : 6, simV = 6, playing = !LOW;
    const lonT = (p, h) => p.L0 + p.N * h / 24;
    const posAt = (p, h) => { const th = Math.PI * 2 * lonT(p, h), x = p.a * Math.cos(th), z = p.a * Math.sin(th), C = p.sys.c; return [C[0] + x, C[1] + z * Math.sin(p.inc), C[2] + z * Math.cos(p.inc)]; };
    const EVTS = [{ k: 'teide-celean', h: 12 }, { k: 'aliare-celean', h: 36 }, { k: 'teide-aliare', h: 60 }, { k: 'aliare-celean', h: 72 }];
    const DN = ['lun.', 'mar.', 'mer.', 'jeu.', 'ven.', 'sam.', 'dim.'];
    const fmt = (x) => { const mm = Math.round(x * 60); return Math.floor(mm / 60) + ' h ' + String(mm % 60).padStart(2, '0'); };
    const when = (k) => { const hod = ((sim % 72) + 72) % 72; let b = 999; EVTS.forEach((e) => { if (e.k === k) { const d = ((e.h - hod) % 72 + 72) % 72; if (d < b) b = d; } });
      if (b < 2 || b > 70) return 'maintenant · saut express'; const at = sim + b, dn = DN[((Math.floor(at / 24) % 7) + 7) % 7], hr = Math.round(at % 24); return dn + ' ' + String(hr).padStart(2, '0') + ' h · dans ' + fmt(b); };
    const EVR = { teide: [['Face à Aliare', 'teide-aliare'], ['Face à Celean', 'teide-celean']], aliare: [['Face à Teide', 'teide-aliare'], ['Face à Celean', 'aliare-celean']], celean: [['Face à Teide', 'teide-celean'], ['Face à Aliare', 'aliare-celean']] };

    // ---------- caméra ----------
    const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]], cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2], nrm = (a) => { const l = Math.hypot(a[0], a[1], a[2]) || 1; return [a[0] / l, a[1] / l, a[2] / l]; };
    const mul = (a, b) => { const o = new Float32Array(16); for (let c = 0; c < 4; c++) for (let r = 0; r < 4; r++) { let s = 0; for (let k = 0; k < 4; k++) s += a[k * 4 + r] * b[c * 4 + k]; o[c * 4 + r] = s; } return o; };
    const lerp = (a, b, k) => a + (b - a) * k;
    const FOV = (MOB ? 58 : 40) * Math.PI / 180, ASP = W / HH, tanY = Math.tan(FOV / 2), tanX = tanY * ASP;
    // la cible se place dans la zone libre (après la colonne de gauche et l'en-tête), un peu à gauche pour laisser la fiche à droite
    const SHX = MOB ? 0 : (1100 - 960) / 960, SHY = MOB ? 0.04 : -(600 - 540) / 540;
    const camera = (st) => {
      const e = [st.t[0] + st.dist * Math.cos(st.el) * Math.sin(st.az), st.t[1] + st.dist * Math.sin(st.el), st.t[2] + st.dist * Math.cos(st.el) * Math.cos(st.az)];
      const z = nrm(sub(e, st.t)), x = nrm(cross([0, 1, 0], z)), y = cross(z, x);
      const V = new Float32Array([x[0], y[0], z[0], 0, x[1], y[1], z[1], 0, x[2], y[2], z[2], 0, -dot(x, e), -dot(y, e), -dot(z, e), 1]);
      const n = Math.max(0.5, st.dist * 0.01), f = 40000, t = 1 / tanY;
      const P = new Float32Array([t / ASP, 0, 0, 0, 0, t, 0, 0, -SHX, -SHY, (f + n) / (n - f), -1, 0, 0, 2 * f * n / (n - f), 0]);
      return { e, F: [-z[0], -z[1], -z[2]], R: x, U: y, B: z, VP: mul(P, V), py: t };
    };
    let cam = null;
    const proj = (p) => { const M = cam.VP; const x = M[0] * p[0] + M[4] * p[1] + M[8] * p[2] + M[12], y = M[1] * p[0] + M[5] * p[1] + M[9] * p[2] + M[13], w = M[3] * p[0] + M[7] * p[1] + M[11] * p[2] + M[15];
      return { x: (x / w + 1) / 2 * W, y: (1 - y / w) / 2 * HH, w, ok: w > 0.5, k: cam.py * HH / 2 / Math.max(w, 1e-3) }; };
    const clip = (p) => { const M = cam.VP; return [M[0] * p[0] + M[4] * p[1] + M[8] * p[2] + M[12], M[1] * p[0] + M[5] * p[1] + M[9] * p[2] + M[13], M[2] * p[0] + M[6] * p[1] + M[10] * p[2] + M[14], M[3] * p[0] + M[7] * p[1] + M[11] * p[2] + M[15]]; };
    const bb = (C) => { const f = nrm(sub(C, cam.e)); let x = cross(f, cam.U); if (Math.hypot(x[0], x[1], x[2]) < 1e-4) x = cam.R; x = nrm(x); return [x, nrm(cross(x, f))]; };

    // état de la vue : suivre une planète ou regarder un système (comme le jeu) ; l'angle d'arrivée éclaire Teide de trois quarts
    const view = { follow: CHEZ, focus: self.PM[CHEZ].sys.id, sel: CHEZ, hov: null };
    const SYSD = (S) => S.rmax * 3.0;
    const FOLD = MOB ? 700 : 480, FOLE = MOB ? 0.98 : 0.42;
    const tgt = (h) => view.follow ? posAt(view.follow && self.PM[view.follow], h) : self.SYSM[view.focus].c.slice();
    const azFor = (id, h) => { const p = self.PM[id], th = Math.PI * 2 * lonT(p, h), ph = MOB ? 0.3 : 1.0; const a = th + Math.PI - ph; return Math.atan2(Math.cos(a), Math.sin(a)); };
    const cs = { t: [0, 0, 0], az: 0, el: FOLE, dist: FOLD }, ct = { az: 0, el: FOLE, dist: FOLD };
    // options de la planche (captures) : #sys=kessir, #sel=celean, #z=0.5
    { const m1 = /sys=(\w+)/.exec(HASH), m2 = /sel=([\w-]+)/.exec(HASH), m3 = /z=([0-9.]+)/.exec(HASH);
      if (m1 && self.SYSM[m1[1]]) { view.follow = null; view.focus = m1[1]; view.sel = null; ct.dist = SYSD(self.SYSM[m1[1]]); ct.el = 0.62; }
      if (m2 && self.PM[m2[1]]) { view.follow = m2[1]; view.sel = m2[1]; view.focus = self.PM[m2[1]].sys.id; ct.dist = 300; }
      else if (m2 && self.FI[m2[1]]) { view.sel = m2[1]; }
      if (m3) ct.dist *= +m3[1]; }
    ct.az = view.follow ? azFor(view.follow, sim) : -0.5;
    const PG = /plonge=([0-9.]+)/.exec(HASH), PV = /vol=([0-9.]+)/.exec(HASH), PS = /sortie=([0-9.]+)/.exec(HASH);
    if (view.follow === CHEZ && !/z=/.test(HASH)) ct.dist = FOLD;
    Object.assign(cs, ct); cs.t = tgt(sim);
    const minD = () => view.follow ? self.PM[view.follow].R * 3.2 : 120, maxD = () => SYSD(self.SYSM[view.focus]) * 1.6;

    // ---------- interface par-dessus ----------
    const card = $('es-card'), cName = $('es-c-name'), cTag = $('es-c-tag'), cIci = $('es-c-ici'), cInfo = $('es-c-info'), cRows = $('es-c-rows'), cGo = $('es-c-go'), cFol = $('es-c-follow');
    const lead = $('es-ld'), leadD = $('es-ldd'), selC = $('es-sc'), selT = $('es-tk'), clockEl = $('es-clock'), playIc = $('es-play-ic'), playB = $('es-play');
    const LB_ = {}; PL.forEach((p) => { LB_[p.id] = { box: $('es-lb-' + p.id), mk: $('es-mk-' + p.id) }; });
    const SL = {}; SYS.forEach((S) => { SL[S.id] = $('es-sl-' + S.id); });
    const tabs = SYS.map((S) => $('es-tab-' + S.id));
    const grain = $('es-grain');
    { const g = document.createElement('canvas'); g.width = g.height = 160; const c = g.getContext('2d'); const im = c.createImageData(160, 160); for (let i = 0; i < im.data.length; i += 4) { const v = Math.random() * 255; im.data[i] = im.data[i + 1] = im.data[i + 2] = v; im.data[i + 3] = 255; } c.putImageData(im, 0, 0); grain.style.backgroundImage = 'url(' + g.toDataURL() + ')'; }
    const PLAY = 'M6 5h4v14H6z M14 5h4v14h-4z', PAUSE = 'M8 5l11 7-11 7z';
    const setPlay = () => { if (!playB || !playIc) return; playIc.setAttribute('d', playing ? PLAY : PAUSE); playB.setAttribute('aria-label', playing ? 'Mettre en pause' : 'Reprendre'); };
    setPlay();
    const setTabs = () => SYS.forEach((S, i) => { const on = S.id === view.focus, b = tabs[i]; if (!b) return; b.setAttribute('aria-selected', on ? 'true' : 'false');
      b.style.background = on ? 'rgba(67,209,255,.1)' : 'transparent'; b.style.color = on ? '#e8f3ff' : '#9fb6d2'; b.style.borderBottomColor = on ? S.col : 'transparent'; });
    setTabs();
    let cardKey = '', cardH = 170;
    const fillCard = () => {
      const id = view.sel; if (!id) { card.style.display = 'none'; cardKey = ''; return; }
      const F = self.FI[id], p = self.PM[id]; const rows = (F.rows || []).concat(self.face ? self.face(id) : (EVR[id] || []).map(([k, e]) => [k, when(e), '#ffd696'])); // D1432 : dans le jeu, le vrai saut le plus court
      const key = id + '|' + rows.map((r) => r[1]).join('|'); if (key === cardKey) return; cardKey = key;
      card.style.display = 'flex'; card.style.borderLeftColor = p ? p.color : F.color;
      cName.textContent = p ? p.name : F.name; cTag.textContent = F.tag; cTag.style.color = p ? p.color : F.color;
      cIci.style.display = id === CHEZ && cIci.textContent ? 'block' : 'none'; cInfo.textContent = F.info;
      while (cRows.firstChild) cRows.removeChild(cRows.firstChild);
      rows.forEach(([k, v, c]) => { const s = document.createElement('span'); s.textContent = k + ' '; const b = document.createElement('b'); b.textContent = v; b.style.fontWeight = '600'; b.style.color = c || '#e8f3ff'; s.appendChild(b); cRows.appendChild(s); });
      const gate = !!F.gate; cFol.style.display = gate ? 'none' : 'flex';
      cGo.textContent = gate ? 'INACTIVE' : 'VUE SURFACE'; cGo.setAttribute('href', gate ? '#' : (F.href || '#'));
      cGo.style.background = gate ? 'transparent' : '#43d1ff'; cGo.style.borderColor = gate ? 'rgba(120,190,255,.2)' : '#43d1ff'; cGo.style.color = gate ? '#6f88ad' : '#03101c';
      cGo.setAttribute('aria-disabled', gate ? 'true' : 'false'); cardH = card.offsetHeight || 170;
    };
    let dirty = true; const touch = () => { dirty = true; };

    // mise en scène : arrivée (on plonge sur le système et on se pose sur Teide), voyage d'un système à l'autre par les onglets
    const FIN = /fin/.test(HASH) || /sys=|sel=/.test(HASH) || root.dataset.fin === '1', INTRO_D = RM || FIN || LOW ? 0 : 5600, FLY_D = 3200, FLY_FAR = 4600, DIVE_D = 3600;
    // vol d'un système à l'autre : on accélère, on file, puis on freine longuement avant d'arriver (profil de vitesse intégré)
    const FV = [], FT = [0]; { const N = 400; for (let i = 0; i < N; i++) { const x = (i + 0.5) / N, up = Math.min(1, x / 0.28), dn = Math.min(1, (1 - x) / 0.52); FV.push(Math.pow(Math.sin(up * Math.PI / 2), 2) * Math.pow(Math.sin(dn * Math.PI / 2), 1.6)); }
      let s0 = 0; FV.forEach((v) => { s0 += v; FT.push(s0); }); for (let i = 0; i < FT.length; i++) FT[i] /= s0; const vm = Math.max(...FV); for (let i = 0; i < N; i++) FV[i] /= vm; }
    const flyE = (p) => { const f = p * 400, i = Math.min(399, Math.floor(f)); return FT[i] + (FT[i + 1] - FT[i]) * (f - i); }, flyV = (p) => FV[Math.min(399, Math.floor(p * 400))];
    // étalonnage par système : Hélia chaude, Orvande rouge, Kessir froide (multiplicateur, puis relèvement léger des ombres)
    const GRADE = [[[1.03, 1.0, 0.95], [0.004, 0.003, 0.001]], [[1.05, 0.96, 0.93], [0.005, 0.002, 0.002]], [[0.95, 0.99, 1.06], [0.001, 0.003, 0.006]]];
    let gradeW = [0, 1, 0], gradeInit = false, wash = 0;
    let blur = 0, blurC = [0.5, 0.5], dive = 0, diveT = 0, divePla = null, passThru = false, fromDive = null;
    let phase = INTRO_D ? 'intro' : 'rest', tPh = 0, fromSt = null, fade = INTRO_D ? 0 : 1, uiA = INTRO_D ? 0 : 1;
    const ease = (x) => x < 0.5 ? 4 * x * x * x : 1 - Math.pow(-2 * x + 2, 3) / 2;
    const snap = () => ({ t: cs.t.slice(), az: cs.az, el: cs.el, dist: cs.dist });
    // Espace ↔ Galaxie (D728) : le point de vue passe d'une planche à l'autre (stockage de la session, nom de la fenêtre en secours)
    const HK = 'fondation-vue:';
    const sendVue = (o) => { o.t = Date.now(); const v = JSON.stringify(o); window.__fondationVue = v; try { sessionStorage.setItem(HK, v); } catch (e) {} try { localStorage.setItem(HK, v); } catch (e) {} try { window.name = HK + v; } catch (e) {} };
    const takeVue = (k) => { let v = window.__fondationVue || null; if (!v) { try { v = sessionStorage.getItem(HK); } catch (e) {} } if (!v) { try { v = localStorage.getItem(HK); } catch (e) {} }
      if (!v && typeof window.name === 'string' && window.name.indexOf(HK) === 0) v = window.name.slice(HK.length);
      let o = null; try { o = v ? JSON.parse(v) : null; } catch (e) {} if (!o || o.k !== k || !(Date.now() - o.t < 10000)) return null;
      try { sessionStorage.removeItem(HK); } catch (e) {} try { localStorage.removeItem(HK); } catch (e) {} try { window.name = ''; } catch (e) {} window.__fondationVue = null; return o; };
    // arrivée depuis la Galaxie : on reprend exactement son dernier plan (les trois systèmes vus de loin)
    const VUE = takeVue('versEspace');
    // sortie vers la Galaxie : on recule depuis le système regardé ; la Galaxie reprend ce plan et continue de reculer (même échelle : 1 unité Galaxie = KD unités Espace)
    const EXIT_D = 2600, KD = MOB ? 148 : 146, EXD = (S) => SYSD(S) * 4, galA = $('es-gal');
    let fromExit = null, passGal = false;
    const sendGal = () => { const S = self.SYSM[view.focus]; sendVue({ k: 'versGalaxie', sys: S.id, az: cs.az, el: cs.el, dist: cs.dist / KD }); };
    const startSortie = () => { fromExit = { st: snap(), ct: Object.assign({}, ct), follow: view.follow, sel: view.sel }; fromSt = snap(); view.follow = null; view.sel = null; fillCard(); phase = 'sortie'; tPh = performance.now(); touch(); };
    const endSortie = () => { if (fromExit) { Object.assign(cs, fromExit.st); Object.assign(ct, fromExit.ct); view.follow = fromExit.follow; view.sel = fromExit.sel; fillCard(); }
      phase = 'rest'; blur = 0; fade = 0; uiA = 1; wash = 0; touch(); };
    const goSys = (id) => { const S = self.SYSM[id]; if (!S) return; const was = self.SYSM[view.focus]; fromSt = snap();
      const same = S === was && !view.follow; view.follow = null; view.focus = id; view.sel = null; fillCard(); setTabs();
      ct.dist = SYSD(S); ct.el = 0.62; if (!same) { const dv = sub(S.c, fromSt.t); ct.az = Math.atan2(-dv[0], -dv[2]) + 0.35; }
      if (RM || LOW || same) { phase = 'rest'; } else { phase = 'vol'; tPh = performance.now(); } touch(); };
    const followSel = () => { const p = self.PM[view.sel]; if (!p) return; fromSt = snap(); view.follow = p.id; if (view.focus !== p.sys.id) { view.focus = p.sys.id; setTabs(); }
      ct.dist = Math.max(minD(), p.R * 14); ct.az = azFor(p.id, sim); ct.el = 0.36; if (!RM && !LOW) { phase = 'vol'; tPh = performance.now(); } touch(); };
    const recadrer = () => { fromSt = snap(); view.follow = CHEZ; view.focus = self.PM[CHEZ].sys.id; view.sel = CHEZ; setTabs(); fillCard(); ct.dist = FOLD; ct.el = FOLE; ct.az = azFor(CHEZ, sim);
      if (!RM && !LOW) { phase = 'vol'; tPh = performance.now(); } touch(); };

    const startDive = () => { const p = self.PM[view.sel]; if (!p) return false; fromDive = { st: snap(), ct: Object.assign({}, ct), follow: view.follow, focus: view.focus };
      divePla = p; fromSt = snap(); view.follow = p.id; if (view.focus !== p.sys.id) { view.focus = p.sys.id; setTabs(); } phase = 'plonge'; tPh = performance.now(); touch(); return true; };
    const endDive = () => { if (fromDive) { Object.assign(cs, fromDive.st); Object.assign(ct, fromDive.ct); view.follow = fromDive.follow; view.focus = fromDive.focus; setTabs(); }
      phase = 'rest'; dive = 0; blur = 0; fade = 0; uiA = 1; divePla = null; touch(); };
    let mouse = null, down = null, moved = false, screen = [], lastClick = 0;
    const loc = (e) => { const rc = root.getBoundingClientRect(); return [(e.clientX - rc.left) * W / rc.width, (e.clientY - rc.top) * HH / rc.height]; };
    const free = (e) => !(e.target.closest && e.target.closest('header,nav,a,button,aside,#es-bar,#es-tabs,.es-sl'));
    const pickAt = (x, y) => { let best = null, bd = 1e9; screen.forEach((s) => { const d = Math.hypot(x - s.x, y - s.y); if (d < (MOB ? Math.max(s.r + 14, 30) : s.r + 14) && d < bd && s.z <= bd + 1e9) { bd = d; best = s; } }); return best; };
    const onDown = (e) => { if (!free(e)) return; down = loc(e); moved = false; if (root.setPointerCapture) root.setPointerCapture(e.pointerId); };
    const onMove = (e) => { const p = loc(e); mouse = p; if (down) { const dx = p[0] - down[0], dy = p[1] - down[1]; if (Math.hypot(dx, dy) > 4) moved = true;
      if (moved && phase === 'rest') { ct.az -= dx * 0.005; ct.el = Math.max(0.08, Math.min(1.35, ct.el + dy * 0.004)); down = p; } } touch(); };
    const onUp = (e) => { const p = loc(e); const d = down; down = null; if (!d || moved || phase === 'plonge' || phase === 'parti' || phase === 'sortie' || phase === 'partiG') return;
      if (phase === 'intro') { phase = 'rest'; fade = 1; uiA = 1; return; }
      const s = pickAt(p[0], p[1]); const now = performance.now(), dbl = now - lastClick < 320; lastClick = now;
      if (s && s.sys) { goSys(s.sys); return; }
      if (s) { view.sel = s.id; fillCard(); if (dbl && self.PM[s.id]) followSel(); } else if (!dbl) { view.sel = null; fillCard(); } touch(); };
    const onLeave = () => { mouse = null; touch(); };
    let wheelOut = 0;
    const onWheel = (e) => { if (!free(e)) return; e.preventDefault(); if (phase !== 'rest') return;
      const nd = ct.dist * Math.exp(e.deltaY * 0.0012), mx = maxD();
      // au-delà du dézoom maximal, la molette ouvre la vue Galaxie (D400)
      if (nd > mx && ct.dist >= mx * 0.98) { wheelOut += e.deltaY; if (wheelOut > 260) { wheelOut = 0; const g = $('es-gal'); if (g) g.click(); } } else wheelOut = 0;
      ct.dist = Math.max(minD(), Math.min(mx, nd)); touch(); };
    const onKey = (e) => { if (e.key === 'Escape' && view.sel) { view.sel = null; fillCard(); touch(); } };
    root.addEventListener('pointerdown', onDown); root.addEventListener('pointermove', onMove); root.addEventListener('pointerup', onUp); root.addEventListener('pointerleave', onLeave);
    root.addEventListener('wheel', onWheel, { passive: false }); window.addEventListener('keydown', onKey);
    const clicks = [];
    const on = (el, fn) => { if (!el) return; const h = (e) => { e.preventDefault(); fn(e); }; el.addEventListener('click', h); clicks.push([el, h]); };
    on(playB, () => { playing = !playing; setPlay(); touch(); });
    on($('es-recadrer'), recadrer);
    on(cFol, followSel);
    if (cGo) { const h = (e) => { const v = cGo.getAttribute('href'); if (!v || v === '#') { e.preventDefault(); return; }
        if (passThru) { passThru = false; return; } if (RM || LOW || phase !== 'rest') return; e.preventDefault(); startDive(); }; cGo.addEventListener('click', h); clicks.push([cGo, h]); }
    SYS.forEach((S, i) => { on(tabs[i], () => goSys(S.id)); on(SL[S.id], () => goSys(S.id)); });
    if (galA) { const h = (e) => { if (passGal) { passGal = false; return; } if (RM || LOW || phase !== 'rest') { sendGal(); return; } e.preventDefault(); startSortie(); }; galA.addEventListener('click', h); clicks.push([galA, h]); }
    this.off = () => { root.removeEventListener('pointerdown', onDown); root.removeEventListener('pointermove', onMove); root.removeEventListener('pointerup', onUp); root.removeEventListener('pointerleave', onLeave);
      root.removeEventListener('wheel', onWheel); window.removeEventListener('keydown', onKey); clicks.forEach(([el, h]) => el.removeEventListener('click', h)); };
    fillCard();
    if (PG && !RM && !LOW) startDive();
    if (PV && !RM && !LOW) goSys('kessir');
    if (PS && !RM && !LOW) startSortie();

    // ---------- traits à l'écran ----------
    const EPS = 0.6;
    const seg = (a, b, ca, cb, da, db, cw, hw) => {
      if (a[3] < EPS && b[3] < EPS) return; if (nL + 6 > LNMAX) return;
      if (a[3] < EPS) { const k = (EPS - a[3]) / (b[3] - a[3]); a = a.map((v, i) => v + (b[i] - v) * k); da += (db - da) * k; }
      else if (b[3] < EPS) { const k = (EPS - b[3]) / (a[3] - b[3]); b = b.map((v, i) => v + (a[i] - v) * k); db += (da - db) * k; }
      const ax = a[0] / a[3] * W, ay = a[1] / a[3] * HH, bx = b[0] / b[3] * W, by = b[1] / b[3] * HH; let dx = bx - ax, dy = by - ay; const l = Math.hypot(dx, dy); if (l < 1e-4) return; dx /= l; dy /= l;
      const nx = -dy * 2 / W, ny = dx * 2 / HH;
      const V = (c, s, col, d) => { const o = nL * 10; LB[o] = c[0] + nx * s * hw * c[3]; LB[o + 1] = c[1] + ny * s * hw * c[3]; LB[o + 2] = c[2]; LB[o + 3] = c[3];
        LB[o + 4] = col[0]; LB[o + 5] = col[1]; LB[o + 6] = col[2]; LB[o + 7] = s * hw; LB[o + 8] = d; LB[o + 9] = cw; nL++; };
      V(a, -1, ca, da); V(b, -1, cb, db); V(a, 1, ca, da); V(a, 1, ca, da); V(b, -1, cb, db); V(b, 1, cb, db);
    };
    const poly = (pts, cols, dsh, cw, hw) => { let pa = clip(pts[0]); for (let i = 1; i < pts.length; i++) { const pb = clip(pts[i]); seg(pa, pb, cols[i - 1], cols[i], dsh ? dsh[i - 1] : -1, dsh ? dsh[i] : -1, cw, hw); pa = pb; } };

    // ---------- boucle ----------
    let ready = false, waited = false, t0 = performance.now(), lastT = t0, lastKey = '', nF = 0, acc = 0, checked = false, lastClock = 0; const dts = [];
    const frame = (now) => {
      if (self.dead) return; self.raf = requestAnimationFrame(frame);
      if (!ready) {
        if (!progsReady() && !waited) { waited = true; gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.clearColor(0, 0, 0, 1); gl.clear(gl.COLOR_BUFFER_BIT); return; }
        try { progsFinish(); } catch (e) { cancelAnimationFrame(self.raf); self.fail(e); return; }
        ready = true; mk('pret'); t0 = tPh = lastT = now;
      }
      if (nPla < 9) { try { plaReady(); } catch (e) { cancelAnimationFrame(self.raf); self.fail(e); return; } if (nPla === 9) { mk('planetes'); dirty = true; } }
      if (!PM.img1) mk('img1'); else if (!PM.img2) mk('img2');
      const lastT0 = lastT, dt = Math.min(0.05, (now - lastT) / 1000); lastT = now; const still = RM || LOW; const T = still ? 0 : (now - t0) / 1000;
      if (!checked) { const raw = (now - lastT0) / 1000; if (!document.hidden && raw < 0.25) { nF++; if (nF > 20) dts.push(raw); } if (nF === 110) { checked = true; dts.sort((a, b) => a - b); acc = dts[dts.length >> 1]; if (acc > 0.03 && scale > 0.7) { scale = 0.7; setSize(); mkAll(); } if (acc > 0.05) { LOW = true; } } }
      if (playing) simV += dt * 0.4;
      // À l'arrivée, elles finissent leur course (les deux dernières heures) et s'arrêtent à leur place.
      if (self.heure) sim = self.heure() - (phase === 'intro' ? 2 * (1 - ease(Math.min(1, (now - tPh) / INTRO_D))) : 0); else sim = simV;
      if (now - lastClock > 500) { lastClock = now; const dd = Math.floor(sim / 24), hh = sim - dd * 24, h = Math.floor(hh), m = Math.floor((hh - h) * 60);
        if (clockEl) clockEl.textContent = ['LUN', 'MAR', 'MER', 'JEU', 'VEN', 'SAM', 'DIM'][((dd % 7) + 7) % 7] + ' · ' + String(h).padStart(2, '0') + ' h ' + String(m).padStart(2, '0'); if (view.sel) fillCard(); }
      // caméra
      const k = 1 - Math.exp(-dt * 5);
      const drift = still ? 0 : 0.04 * Math.sin(T * 2 * Math.PI / 90);
      const goal = { t: tgt(sim), az: ct.az + drift, el: ct.el, dist: ct.dist };
      if (phase === 'intro') {
        const PF = /p=([0-9.]+)/.exec(HASH); if (PF) tPh = now - (+PF[1]) * INTRO_D;
        const p = Math.min(PF ? 0.999 : 1, (now - tPh) / INTRO_D), e = ease(p);
        const C0 = [-693, -10, 1200], from = VUE ? { t: C0, az: VUE.az, el: VUE.el, dist: VUE.dist } : { t: C0, az: goal.az - 1.1, el: 0.92, dist: MOB ? 7400 : 5600 };
        let daz = goal.az - from.az; daz = Math.atan2(Math.sin(daz), Math.cos(daz));
        cs.t = [0, 1, 2].map((i) => lerp(from.t[i], goal.t[i], ease(Math.min(1, p * 1.15)))); cs.az = goal.az - daz * (1 - e); cs.el = lerp(from.el, goal.el, e); cs.dist = Math.exp(lerp(Math.log(from.dist), Math.log(goal.dist), e));
        fade = Math.min(1, (now - tPh) / (VUE ? 320 : 1000)); uiA = Math.max(0, Math.min(1, (p - 0.78) / 0.2)); if (p >= 1) phase = 'rest';
      } else if (phase === 'vol') {
        const far = Math.hypot(...sub(goal.t, fromSt.t)) > 900; if (PV) tPh = now - (+PV[1]) * (far ? FLY_FAR : FLY_D); const p = Math.min(PV ? 0.999 : 1, (now - tPh) / (far ? FLY_FAR : FLY_D)), e = far ? flyE(p) : ease(p);
        const bump = far ? Math.sin(Math.PI * Math.min(1, e * 1.08)) : 0; blur = far && !still ? flyV(p) * 0.85 : 0;
        cs.t = [0, 1, 2].map((i) => lerp(fromSt.t[i], goal.t[i], e));
        let daz = goal.az - fromSt.az; daz = Math.atan2(Math.sin(daz), Math.cos(daz)); cs.az = fromSt.az + daz * e;
        cs.el = lerp(fromSt.el, goal.el, e) + bump * 0.22; cs.dist = Math.exp(lerp(Math.log(fromSt.dist), Math.log(goal.dist), e)) * (1 + bump * 1.6);
        uiA = far ? Math.max(0, Math.abs(1 - 2 * e) * 1.4 - 0.4) : 1; if (p >= 1) { phase = 'rest'; uiA = 1; blur = 0; }
      } else if (phase === 'plonge' || phase === 'parti') {
        const p = PG ? Math.min(0.999, +PG[1]) : Math.min(1, (now - tPh) / DIVE_D), P = divePla, C = posAt(P, sim), S = P.sys;
        if (PG) tPh = now - p * DIVE_D;
        const v = sub(S.c, C), azS = Math.atan2(v[0], v[2]) + 0.45, k2 = ease(Math.min(1, p / 0.55)), kd = p < 0.72 ? Math.pow(p / 0.72, 1.5) : 1;
        let daz = azS - fromSt.az; daz = Math.atan2(Math.sin(daz), Math.cos(daz));
        cs.t = [0, 1, 2].map((i) => lerp(fromSt.t[i], C[i], Math.min(1, ease(Math.min(1, p / 0.35))))); cs.az = fromSt.az + daz * k2; cs.el = lerp(fromSt.el, 0.32, k2);
        cs.dist = Math.exp(lerp(Math.log(fromSt.dist), Math.log(P.R * 1.07), kd)) * (p > 0.72 ? 1 - 0.05 * (p - 0.72) / 0.28 : 1); fade = 1;
        uiA = Math.max(0, 1 - p * 5); dive = p; diveT = (now - tPh) / 1000; blur = still ? 0 : Math.max(0, (p - 0.3) / 0.7) * 0.7;
        if (phase === 'plonge' && p >= 1 && !PG) { phase = 'parti'; tPh = now; passThru = true; if (cGo) cGo.click(); }
        if (phase === 'parti' && now - tPh > 1500) endDive();
      } else if (phase === 'sortie' || phase === 'partiG') {
        const S = self.SYSM[view.focus]; if (PS) tPh = now - Math.min(0.999, +PS[1]) * EXIT_D;
        const p = phase === 'partiG' ? 1 : Math.min(PS ? 0.999 : 1, (now - tPh) / EXIT_D), e = ease(p);
        cs.t = [0, 1, 2].map((i) => lerp(fromSt.t[i], S.c[i], ease(Math.min(1, p / 0.5)))); cs.az = fromSt.az + 0.3 * e; cs.el = lerp(fromSt.el, 0.92, e);
        cs.dist = Math.exp(lerp(Math.log(fromSt.dist), Math.log(Math.max(fromSt.dist, EXD(S))), Math.pow(p, 1.8)));
        uiA = Math.max(0, 1 - p * 4); blur = still ? 0 : Math.sin(Math.PI * p) * 0.3; fade = 1 - Math.max(0, (p - 0.86) / 0.14); wash = Math.max(0, Math.min(1, (p - 0.4) / 0.5)) * 0.85;
        if (phase === 'sortie' && p >= 1 && !PS) { phase = 'partiG'; tPh = now; sendGal(); passGal = true; if (galA) galA.click(); }
        if (phase === 'partiG' && now - tPh > 1500) endSortie();
      } else {
        cs.t = cs.t.map((v, i) => lerp(v, goal.t[i], view.follow ? 1 : k)); let daz = goal.az - cs.az; daz = Math.atan2(Math.sin(daz), Math.cos(daz)); cs.az += daz * k; cs.el = lerp(cs.el, goal.el, k); cs.dist = Math.exp(lerp(Math.log(cs.dist), Math.log(goal.dist), k)); fade = Math.min(1, fade + dt * 2.5);
      }
      cam = camera(cs);
      { const tw = SYS.map((S) => 1 / Math.pow(Math.max(250, Math.hypot(...sub(S.c, cs.t))), 2)), ts = tw.reduce((a, b) => a + b, 0), kg = 1 - Math.exp(-dt * 3);
        gradeW = gradeW.map((w, i) => w + (tw[i] / ts - w) * (gradeInit ? kg : 1)); gradeInit = true; }
      if (phase === 'parti') { dive = 1; diveT = (now - tPh) / 1000 + DIVE_D / 1000; }

      // positions des astres, survol, étiquettes
      const items = [];
      SYS.forEach((S) => { const q = proj(S.c); items.push({ kind: 'sun', S, C: S.c, R: S.sR, q, z: q.w }); });
      PL.forEach((p) => { const C = posAt(p, sim), q = proj(C); items.push({ kind: 'pla', p, C, R: p.R, q, z: q.w }); });
      GT.forEach((g) => { const q = proj(g.pos); items.push({ kind: 'gate', g, C: g.pos, R: 15, q, z: q.w }); });
      screen = [];
      items.forEach((it) => { if (!it.q.ok) return; const r = Math.max(4, it.R * it.q.k); if (it.kind === 'pla') screen.push({ id: it.p.id, x: it.q.x, y: it.q.y, r, z: it.z });
        else if (it.kind === 'gate') { if (it.g.S.id === view.focus || r > 9) screen.push({ id: it.g.id, x: it.q.x, y: it.q.y, r: Math.max(12, r * 1.3), z: it.z }); }
        else if (it.S.id !== view.focus) screen.push({ sys: it.S.id, x: it.q.x, y: it.q.y, r: Math.max(10, r), z: it.z }); });
      let nh = null; if (mouse && !down && phase === 'rest') { const s = pickAt(mouse[0], mouse[1]); nh = s ? (s.id || 'sys-' + s.sys) : null; }
      view.hov = nh; root.style.cursor = down && moved ? 'grabbing' : (nh ? 'pointer' : 'grab');

      if (still) { const key = [cs.t.join(','), cs.az, cs.el, cs.dist, fade, uiA, view.sel, view.hov, sim.toFixed(3), cv.width, phase, nPla].join('|'); if (key === lastKey && !dirty) return; lastKey = key; dirty = false; }

      if (blur > 0) { const bt = divePla ? posAt(divePla, sim) : goal.t, q = proj(bt); if (q.ok) blurC = [q.x / W, 1 - q.y / HH]; }
      // ---------- rendu ----------
      gl.bindFramebuffer(gl.FRAMEBUFFER, RT.sc.f); gl.viewport(0, 0, cv.width, cv.height);
      gl.depthMask(true); gl.clearDepth(1); gl.clear(gl.DEPTH_BUFFER_BIT); gl.disable(gl.DEPTH_TEST); gl.disable(gl.BLEND);
      const foc = self.SYSM[view.focus];
      // teinte du fond : celle du système le plus proche de la caméra
      const nb = [0, 0, 0]; let wsum = 0; SYS.forEach((S) => { const d = Math.hypot(...sub(S.c, cam.e)); const w = 1 / Math.pow(Math.max(200, d), 3); wsum += w; S.neb.forEach((v, i) => { nb[i] += v * w; }); });
      gl.useProgram(P_BG.p); gl.bindVertexArray(vBg); { const u = P_BG.u;
        gl.uniform3fv(u.uF, cam.F); gl.uniform3fv(u.uR, cam.R); gl.uniform3fv(u.uU, cam.U); gl.uniform3f(u.uNeb, nb[0] / wsum, nb[1] / wsum, nb[2] / wsum); gl.uniform2f(u.uTan, tanX, tanY); gl.uniform2f(u.uShift, SHX, SHY);
        gl.uniform1f(u.uT, T); gl.uniform1f(u.uFade, fade); gl.uniform1i(u.uOct, LOW ? 4 : 5); }
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE);
      gl.useProgram(P_ST.p); gl.bindVertexArray(vSt); gl.uniformMatrix4fv(P_ST.u.uVP, false, cam.VP); gl.uniform1f(P_ST.u.uPx, cam.py * HH * scale / 2); gl.uniform1f(P_ST.u.uT, T); gl.uniform1f(P_ST.u.uFade, fade); gl.uniform1f(P_ST.u.uRM, still ? 1 : 0);
      gl.drawArrays(gl.POINTS, 0, NST);

      // passe A : ce qui est plein (astres, portes, cailloux), avec profondeur ; de l'arrière vers l'avant pour lisser les bords
      gl.enable(gl.DEPTH_TEST); gl.depthFunc(gl.LEQUAL); gl.depthMask(true); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
      const SC = new Float32Array([].concat(...SYS.map((S) => S.c))), LC = new Float32Array([].concat(...SYS.map((S) => S.light))), RC = new Float32Array([].concat(...SYS.map((S) => S.rock))), SK = new Float32Array(SYS.map((S) => S.kN));
      const ptsU = (mode) => { const u = P_RK.u; gl.useProgram(P_RK.p); gl.uniformMatrix4fv(u.uVP, false, cam.VP); gl.uniform3fv(u.uSC, SC); gl.uniform3fv(u.uLC, LC); gl.uniform3fv(u.uRC, RC); gl.uniform1fv(u.uSK, SK);
        gl.uniform1f(u.uSim, simV); gl.uniform1f(u.uPx, cam.py * HH * scale / 2); gl.uniform1f(u.uMode, mode); gl.uniform1f(u.uFade, fade); gl.uniform3fv(u.uBR, cam.R); gl.uniform3fv(u.uBU, cam.U); gl.uniform3fv(u.uBB, cam.B); gl.uniform3fv(u.uE, cam.e); gl.uniform1i(u.uOct, 3); };
      // rochers proches en relief : ceux qui dépassent quelques pixels (les plus gros d'abord, 700 au plus)
      const uPxv = cam.py * HH * scale / 2, cand = []; let mx = 1e9;
      if (!LOW) { const M = cam.VP; for (let i = 0; i < nRk; i++) { const o = i * 8, r = rocks[o], si = rocks[o + 4], S = SYS[si], an = rocks[o + 1] + 6.2831853 * S.kN * Math.pow(r, -1.5) * simV / 24;
          const x = S.c[0] + Math.cos(an) * r, y = S.c[1] + rocks[o + 2], z = S.c[2] + Math.sin(an) * r, w = M[3] * x + M[7] * y + M[11] * z + M[15]; if (w < 0.5) continue;
          const px = rocks[o + 3] * uPxv / w; if (px > 7) cand.push([px, x, y, z, rocks[o + 3], rocks[o + 5], si]); }
        if (cand.length > RMAX) { cand.sort((a, b) => b[0] - a[0]); cand.length = RMAX; mx = cand[RMAX - 1][0]; } else mx = 7; }
      ptsU(0); gl.uniform1f(P_RK.u.uMx, mx); gl.bindVertexArray(vRk); gl.drawArrays(gl.POINTS, 0, nRk);
      if (cand.length) { cand.forEach((c, i) => RI.set([c[1], c[2], c[3], c[4], c[5], c[6], 0, 0], i * 8)); gl.useProgram(P_RM.p); const u = P_RM.u;
        gl.uniformMatrix4fv(u.uVP, false, cam.VP); gl.uniform3fv(u.uRC, RC); gl.uniform3fv(u.uSC, SC); gl.uniform3fv(u.uLC, LC); gl.uniform3fv(u.uE, cam.e); gl.uniform1f(u.uT, T); gl.uniform1f(u.uFade, fade); gl.uniform1i(u.uOct, 3);
        gl.bindVertexArray(vRm); gl.bindBuffer(gl.ARRAY_BUFFER, riBuf); gl.bufferSubData(gl.ARRAY_BUFFER, 0, RI, 0, cand.length * 8); gl.disable(gl.BLEND); gl.drawArraysInstanced(gl.TRIANGLES, 0, nRm, cand.length); gl.enable(gl.BLEND); }
      items.sort((a, b) => b.z - a.z);
      gl.bindVertexArray(vQd);
      const pxW = (it) => 1 / Math.max(1e-4, it.q.k * scale);
      const cover = (it, f, S0) => { const D = Math.hypot(...sub(it.C, cam.e)), Rr = it.R * f; return D > Rr * 1.002 ? Math.min(400, Math.max(S0, 1.1 * f * D / Math.sqrt(D * D - Rr * Rr))) : 400; };
      const imp = (P, it, S, pass) => { const u = P.u; const [bx, by] = bb(it.C); gl.uniformMatrix4fv(u.uVP, false, cam.VP); gl.uniform3fv(u.uC, it.C); gl.uniform3fv(u.uBx, bx); gl.uniform3fv(u.uBy, by); gl.uniform3fv(u.uE, cam.e);
        gl.uniform1f(u.uR, it.R); gl.uniform1f(u.uS, it.R * S); gl.uniform1f(u.uT, T); gl.uniform1f(u.uPass, pass); gl.uniform1f(u.uPx, pxW(it)); gl.uniform1f(u.uFade, fade); };
      const pxR = (it) => it.R * it.q.k;
      const OCC = new Float32Array(12);
      const plaU = (u, it) => { const p = it.p, S = p.sys, r = pxR(it); gl.uniform1f(u.uAh, p.ah); gl.uniform1f(u.uDet, LOW ? 0 : Math.max(0, Math.min(1, (r - 60) / 290)));
        gl.uniform1f(u.uCS, LOW ? 0 : Math.max(0, Math.min(1, (r - 25) / 55))); gl.uniform1f(u.uCity, p.city); gl.uniform1f(u.uSunA, S.sR / Math.max(1, Math.hypot(...sub(it.C, S.c))));
        let n = 0; items.forEach((o) => { if (o.kind === 'pla' && o.p !== p && o.p.sys === S && n < 3) { OCC.set([o.C[0], o.C[1], o.C[2], o.R], n * 4); n++; } }); gl.uniform1i(u.uNO, n); gl.uniform4fv(u.uOcc, OCC); gl.uniform1i(u.uN4, 4); gl.uniform1i(u.uN8, 8); gl.uniform1i(u.uNC, !LOW && r > 25 ? 2 : 1); };
      const visible = (it, m) => it.q.w > -it.R * m && (it.q.ok ? (it.q.x > -it.R * it.q.k * m - 40 && it.q.x < W + it.R * it.q.k * m + 40 && it.q.y > -it.R * it.q.k * m - 40 && it.q.y < HH + it.R * it.q.k * m + 40) : false);
      const ringOf = (p, C) => { const t = p.tilt + 0.2; const n = nrm([Math.sin(t) * 0.3, Math.cos(t), Math.sin(t)]); let x = nrm(cross(n, [0, 0, 1])); const y = cross(n, x); return { n, x, y }; };
      items.forEach((it) => {
        if (it.kind === 'sun') { if (!visible(it, 1.2) || pxR(it) < 0.4) return; const S = it.S; gl.useProgram(P_SUN.p); imp(P_SUN, it, cover(it, 1, 1.25), 0);
          gl.uniform3fv(P_SUN.u.uK1, S.k1); gl.uniform3fv(P_SUN.u.uK2, S.k2); gl.uniform1f(P_SUN.u.uSd, S.i * 7.3); gl.uniform1f(P_SUN.u.uCor, S.cor); gl.uniform1f(P_SUN.u.uStr, S.str); gl.uniform1i(P_SUN.u.uOct, LOW ? 4 : 5); gl.drawArrays(gl.TRIANGLES, 0, 6); }
        else if (it.kind === 'pla') { if (!P_PLAS[it.p.k].ok || !visible(it, 1.3) || pxR(it) < 0.6) return; const p = it.p, S = p.sys; gl.useProgram(P_PLAS[it.p.k].p); imp(P_PLAS[it.p.k], it, cover(it, 1, 1.25), 0); const u = P_PLAS[it.p.k].u; plaU(u, it);
          const th = Math.PI * 2 * lonT(p, sim); const spin = p.tidal ? -th : p.spin * simV * 0.8 + p.seed;
          gl.uniform3fv(u.uL, S.c); gl.uniform3fv(u.uLc, S.light); gl.uniform3fv(u.uAtm, p.atmo); gl.uniform1f(u.uSpin, spin); gl.uniform1f(u.uTilt, p.tidal ? 0 : p.tilt); gl.uniform1f(u.uSd, p.seed); gl.uniform1f(u.uAtk, p.atk);
          gl.uniform1i(u.uOct, LOW ? 4 : (pxR(it) < 30 ? 4 : (pxR(it) > 520 ? 6 : 5)));
          if (p.ring) { const rg = ringOf(p, it.C); gl.uniform3fv(u.uRn, rg.n); gl.uniform2f(u.uRr, 1.36, 2.3); } else { gl.uniform3f(u.uRn, 0, 1, 0); gl.uniform2f(u.uRr, 0, 0); }
          gl.drawArrays(gl.TRIANGLES, 0, 6);
          if (p.ring) { const rg = ringOf(p, it.C); gl.useProgram(P_RI.p); const r = P_RI.u; gl.uniformMatrix4fv(r.uVP, false, cam.VP); gl.uniform3fv(r.uC, it.C); gl.uniform3fv(r.uBx, rg.x); gl.uniform3fv(r.uBy, rg.y); gl.uniform1f(r.uS, p.R * 2.35);
            gl.uniform3fv(r.uE, cam.e); gl.uniform3fv(r.uL, S.c); gl.uniform3fv(r.uLc, S.light); gl.uniform3fv(r.uRn, rg.n); gl.uniform1f(r.uR, p.R); gl.uniform1f(r.uFade, fade); gl.uniform1f(r.uSd, p.seed); gl.drawArrays(gl.TRIANGLES, 0, 6); } }
        else { if (!visible(it, 1.5) || pxR(it) < 0.8) return; const g = it.g, S = g.S; gl.useProgram(P_GA.p); gl.bindVertexArray(vGa); const u = P_GA.u;
          const z = g.u, y = [0, 1, 0], x = cross(y, z);
          gl.uniformMatrix4fv(u.uVP, false, cam.VP); gl.uniform3fv(u.uO, g.pos); gl.uniform3fv(u.uX, x); gl.uniform3fv(u.uY, y); gl.uniform3fv(u.uZ, z); gl.uniform1f(u.uS, 15);
          gl.uniform3fv(u.uE, cam.e); gl.uniform3fv(u.uL, S.c); gl.uniform3fv(u.uLc, S.light); gl.uniform3fv(u.uGc, S.gc); gl.uniform1f(u.uT, T); gl.uniform1f(u.uFade, fade); gl.uniform1f(u.uSel, view.sel === g.id || view.hov === g.id ? 1 : 0);
          gl.disable(gl.BLEND); gl.drawArrays(gl.TRIANGLES, 0, nGate); gl.enable(gl.BLEND); gl.bindVertexArray(vQd); }
      });

      // passe B : lumière et voiles (sans écrire la profondeur) : brume, poussières, orbites, halos, couronnes
      gl.depthMask(false);
      gl.useProgram(P_SYS.p); gl.bindVertexArray(vQd);
      SYS.forEach((S) => { const u = P_SYS.u; const dS = Math.hypot(...sub(S.c, cam.e)); if (dS > 9000) return;
        gl.uniformMatrix4fv(u.uVP, false, cam.VP); gl.uniform3fv(u.uC, S.c); gl.uniform1f(u.uT, T + 40); gl.uniform1f(u.uSim, simV); gl.uniform1f(u.uGR, S.gR); gl.uniform1f(u.uFade, fade); gl.uniform1f(u.uK, S.i); gl.uniform3fv(u.uFog, S.fog); gl.uniform3fv(u.uLc, S.light); gl.uniform3fv(u.uE, cam.e);
        gl.blendFunc(gl.ONE, gl.ONE); gl.uniform1f(u.uMode, 0); gl.uniform1f(u.uY, 0); gl.uniform1f(u.uSz, S.gR * 0.98); gl.drawArrays(gl.TRIANGLES, 0, 6);
        gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA); gl.uniform1f(u.uSz, S.gR * 2.6);
        gl.uniform1f(u.uMode, 1); gl.uniform1f(u.uY, -26); gl.drawArrays(gl.TRIANGLES, 0, 6); gl.uniform1f(u.uMode, 2); gl.uniform1f(u.uY, 22); gl.drawArrays(gl.TRIANGLES, 0, 6); });
      gl.blendFunc(gl.ONE, gl.ONE);
      ptsU(1); gl.uniform1f(P_RK.u.uMx, 1e9); gl.bindVertexArray(vDu); gl.drawArrays(gl.POINTS, 0, nDu);
      { const u = P_ND.u, lc = gradeW.reduce((a, w, i) => a.map((v, j) => v + SYS[i].light[j] * w), [0, 0, 0]); gl.useProgram(P_ND.p); gl.bindVertexArray(vNd); gl.uniformMatrix4fv(u.uVP, false, cam.VP); gl.uniform3fv(u.uE, cam.e);
        gl.uniform1f(u.uS, Math.max(60, cs.dist * 0.8)); gl.uniform1f(u.uPx, cam.py * HH * scale / 2); gl.uniform1f(u.uFade, fade * uiA); gl.uniform3f(u.uCol, lc[0] * 0.16, lc[1] * 0.16, lc[2] * 0.16); gl.drawArrays(gl.POINTS, 0, NND); }
      // orbites (traînée plus claire derrière la planète)
      nL = 0;
      PL.forEach((p) => { const S = p.sys, dS = Math.hypot(...sub(S.c, cam.e)); const fk = S.id === view.focus ? 1 : Math.max(0, Math.min(1, 1600 / dS - 0.25)); if (fk < 0.02) return;
        const N = 200, th0 = Math.PI * 2 * lonT(p, sim), act = view.sel === p.id || view.follow === p.id || view.hov === p.id, pts = [], cols = [];
        const base = act ? 0.32 : 0.13, c = p.rgb.map((v, i) => v * 0.6 + [0.26, 0.82, 1][i] * 0.4);
        for (let i = 0; i <= N; i++) { const th = th0 - i / N * Math.PI * 2, x = p.a * Math.cos(th), z = p.a * Math.sin(th); pts.push([S.c[0] + x, S.c[1] + z * Math.sin(p.inc), S.c[2] + z * Math.cos(p.inc)]);
          const tr = Math.exp(-i / N * 9) * 0.55; const b = (base + tr) * fk * uiA; cols.push([c[0] * b, c[1] * b, c[2] * b]); }
        poly(pts, cols, null, act ? 0.9 : 0.6, 6); });
      if (nL) { gl.useProgram(P_LN.p); gl.uniform1f(P_LN.u.uFade, fade); gl.bindVertexArray(vLn); gl.bindBuffer(gl.ARRAY_BUFFER, lnBuf); gl.bufferSubData(gl.ARRAY_BUFFER, 0, LB, 0, nL * 10); gl.drawArrays(gl.TRIANGLES, 0, nL); }
      gl.bindVertexArray(vQd);
      items.forEach((it) => {
        if (it.kind === 'pla') { if (!P_PLAS[it.p.k].ok || !visible(it, 1.6) || pxR(it) < 0.6) return; const p = it.p; gl.useProgram(P_PLAS[it.p.k].p); imp(P_PLAS[it.p.k], it, cover(it, 1 + p.ah, 1.7), 1); const u = P_PLAS[it.p.k].u; plaU(u, it);
          gl.uniform3fv(u.uL, p.sys.c); gl.uniform3fv(u.uAtm, p.atmo); gl.uniform1f(u.uAtk, p.atk); gl.drawArrays(gl.TRIANGLES, 0, 6); }
        else if (it.kind === 'sun') { if (!visible(it, 6 * it.S.cor) || pxR(it) < 0.3) return; gl.useProgram(P_SUN.p); imp(P_SUN, it, cover(it, 5.6 * it.S.cor, 6.5 * it.S.cor), 1); gl.uniform3fv(P_SUN.u.uK1, it.S.k1); gl.uniform3fv(P_SUN.u.uK2, it.S.k2); gl.uniform1f(P_SUN.u.uSd, it.S.i * 7.3); gl.uniform1f(P_SUN.u.uCor, it.S.cor); gl.uniform1f(P_SUN.u.uStr, it.S.str); gl.uniform1i(P_SUN.u.uOct, 4); gl.drawArrays(gl.TRIANGLES, 0, 6); }
        else if (it.kind === 'gate') { if (!visible(it, 2) || pxR(it) < 0.8) return; const g = it.g; gl.useProgram(P_HA.p); const u = P_HA.u; const z = g.u, x = cross([0, 1, 0], z);
          gl.uniformMatrix4fv(u.uVP, false, cam.VP); gl.uniform3fv(u.uC, g.pos); gl.uniform3fv(u.uBx, x); gl.uniform3fv(u.uBy, [0, 1, 0]); gl.uniform1f(u.uS, 15 * 1.6); gl.uniform3fv(u.uGc, g.S.gc); gl.uniform1f(u.uT, T); gl.uniform1f(u.uFade, fade);
          gl.uniform1f(u.uSel, view.sel === g.id || view.hov === g.id ? 1 : 0); gl.drawArrays(gl.TRIANGLES, 0, 6); }
      });
      // éclat des étoiles et trait d'objectif, caché quand une planète passe devant
      gl.disable(gl.DEPTH_TEST); gl.useProgram(P_SP.p); gl.uniform2f(P_SP.u.uV, W * scale, HH * scale);
      const spr = (kk, c, sx, sy, a, col) => { gl.uniform1i(P_SP.u.uK2, kk); gl.uniform2f(P_SP.u.uC, c.x * scale, c.y * scale); gl.uniform2f(P_SP.u.uS, sx * scale, sy * scale); gl.uniform1f(P_SP.u.uA, a); gl.uniform3f(P_SP.u.uCo, col[0] * fade, col[1] * fade, col[2] * fade); gl.drawArrays(gl.TRIANGLES, 0, 6); };
      items.forEach((it) => { if (it.kind !== 'sun' || !it.q.ok) return; const q = it.q, rs = Math.max(3, it.R * q.k); let occ = 1;
        items.forEach((o) => { if (o.kind !== 'pla' || !o.q.ok || o.z > it.z) return; const r = o.R * o.q.k, d = Math.hypot(o.q.x - q.x, o.q.y - q.y); occ *= Math.max(0, Math.min(1, (d - r * 0.85) / Math.max(1, r * 0.3))); });
        if (occ < 0.01) return; const S = it.S, gk = Math.min(1, 40 / Math.max(rs, 1)), nb = Math.pow(1 - Math.max(0, Math.min(1, (rs - 50) / 170)), 2);
        spr(0, q, Math.min(900, rs * 9), Math.min(900, rs * 9), 0, S.k2.map((v) => v * 0.13 * occ));
        spr(1, q, Math.min(1700, Math.max(120, rs * 22)), Math.max(2, Math.min(10, rs * 0.12)), 0, S.k2.map((v, i) => (v * 0.6 + S.k1[i] * 0.4) * 0.3 * occ * nb * (0.6 + 0.4 * gk))); });
      // éclat (moteur Galaxie) : seuil 1, puis courbe douce
      gl.disable(gl.BLEND); gl.bindVertexArray(vBg); gl.useProgram(P_DN.p);
      let src = RT.sc;
      RT.lv.forEach((Lv, i) => { gl.bindFramebuffer(gl.FRAMEBUFFER, Lv.f); gl.viewport(0, 0, Lv.w, Lv.h); gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, src.t); gl.uniform1i(P_DN.u.uS, 0);
        gl.uniform2f(P_DN.u.uTx, 1 / src.w, 1 / src.h); gl.uniform1f(P_DN.u.uThr, i === 0 ? 1.0 : 0); gl.drawArrays(gl.TRIANGLES, 0, 3); src = Lv; });
      gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE); gl.useProgram(P_UP.p);
      for (let i = RT.lv.length - 1; i > 0; i--) { const S2 = RT.lv[i], D2 = RT.lv[i - 1]; gl.bindFramebuffer(gl.FRAMEBUFFER, D2.f); gl.viewport(0, 0, D2.w, D2.h);
        gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, S2.t); gl.uniform1i(P_UP.u.uS, 0); gl.uniform2f(P_UP.u.uTx, 1 / S2.w, 1 / S2.h); gl.drawArrays(gl.TRIANGLES, 0, 3); }
      gl.disable(gl.BLEND); gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.viewport(0, 0, cv.width, cv.height); gl.useProgram(P_CO.p);
      gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, RT.sc.t); gl.uniform1i(P_CO.u.uS, 0);
      gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, RT.lv[0].t); gl.uniform1i(P_CO.u.uB, 1); gl.uniform1f(P_CO.u.uBI, 0.55);
      { const g = [0, 0, 0], lf = [0, 0, 0]; gradeW.forEach((w, i) => { for (let j = 0; j < 3; j++) { g[j] += GRADE[i][0][j] * w; lf[j] += GRADE[i][1][j] * w; } });
        gl.uniform3fv(P_CO.u.uGrade, g); gl.uniform3fv(P_CO.u.uLift, lf); gl.uniform1f(P_CO.u.uWash, wash); }
      gl.uniform1f(P_CO.u.uBlur, blur); gl.uniform2f(P_CO.u.uBC, blurC[0], blurC[1]); gl.uniform1f(P_CO.u.uDive, dive); gl.uniform1f(P_CO.u.uDT, diveT); gl.uniform1f(P_CO.u.uAsp, W / HH);
      { const a = divePla ? divePla.atmo : [1, 1, 1]; gl.uniform3f(P_CO.u.uDC, a[0] * 0.8 + 0.15, a[1] * 0.8 + 0.15, a[2] * 0.8 + 0.15); } gl.uniform1i(P_CO.u.uOct, 4);
      gl.drawArrays(gl.TRIANGLES, 0, 3);

      // ---------- repères du jeu : coins, nom et statut des planètes, cercle de la planète choisie, fiche qui la suit ----------
      const ui = uiA.toFixed(3);
      let ss = null;
      PL.forEach((p) => { const it = items.find((x) => x.p === p), L = LB_[p.id]; if (!L.box) return; const q = it.q;
        const r = Math.max(3, p.R * q.k), sel = view.sel === p.id, show = q.ok && (p.sys.id === view.focus || r > 9) && q.x > -60 && q.x < W + 60 && q.y > -60 && q.y < HH + 60;
        if (sel && q.ok) ss = { x: q.x, y: q.y, r, c: p.color };
        if (!show || sel) { L.box.style.opacity = '0'; L.mk.setAttribute('d', ''); return; }
        const b = r + 7, l = 6, hv = view.hov === p.id;
        if (!L.w) L.w = L.box.offsetWidth || 110; const fl = q.x + b + 30 + L.w > W - 8 ? -1 : 1;
        let d = ''; [[-1, -1], [1, -1], [1, 1], [-1, 1]].forEach(([sx, sy]) => { d += 'M' + (q.x + sx * b).toFixed(1) + ' ' + (q.y + sy * (b - l)).toFixed(1) + 'L' + (q.x + sx * b).toFixed(1) + ' ' + (q.y + sy * b).toFixed(1) + 'L' + (q.x + sx * (b - l)).toFixed(1) + ' ' + (q.y + sy * b).toFixed(1); });
        d += 'M' + (q.x + fl * b).toFixed(1) + ' ' + (q.y - b).toFixed(1) + 'L' + (q.x + fl * (b + 18)).toFixed(1) + ' ' + (q.y - b - 14).toFixed(1) + 'L' + (q.x + fl * (b + 30)).toFixed(1) + ' ' + (q.y - b - 14).toFixed(1);
        L.mk.setAttribute('d', d); L.mk.style.opacity = ui; L.mk.setAttribute('stroke', hv ? '#ffffff' : p.color);
        L.box.style.opacity = ui; L.box.style.transform = 'translate(' + Math.round(fl > 0 ? q.x + b + 30 : q.x - b - 30 - L.w) + 'px,' + Math.round(q.y - b - 34) + 'px)'; });
      SYS.forEach((S) => { const el = SL[S.id]; if (!el) return; const it = items.find((x) => x.S === S), q = it.q;
        const show = S.id !== view.focus && q.ok && q.x > 0 && q.y > 0 && q.x < W - 40 && q.y < HH - 40 && phase !== 'intro';
        el.style.opacity = show ? ui : '0'; el.style.pointerEvents = show ? 'auto' : 'none'; if (show) el.style.transform = 'translate(' + Math.round(q.x + 16) + 'px,' + Math.round(q.y + 18) + 'px)'; });
      if (!ss && view.sel && self.FI[view.sel].gate) { const it = items.find((x) => x.g && x.g.id === view.sel); if (it && it.q.ok) ss = { x: it.q.x, y: it.q.y, r: Math.max(10, 15 * it.q.k * 1.2), c: self.FI[view.sel].color }; }
      if (ss && view.sel && uiA > 0.02) {
        selC.setAttribute('cx', ss.x.toFixed(1)); selC.setAttribute('cy', ss.y.toFixed(1)); selC.setAttribute('r', (ss.r + 12).toFixed(1)); selC.setAttribute('stroke', ss.c); selC.style.strokeDashoffset = String(-(now / 40) % 100); selC.style.opacity = ui;
        let d = ''; for (let i = 0; i < 4; i++) { const an = i * Math.PI / 2 + now / 3000; d += 'M' + (ss.x + Math.cos(an) * (ss.r + 16)).toFixed(1) + ' ' + (ss.y + Math.sin(an) * (ss.r + 16)).toFixed(1) + 'L' + (ss.x + Math.cos(an) * (ss.r + 23)).toFixed(1) + ' ' + (ss.y + Math.sin(an) * (ss.r + 23)).toFixed(1); }
        selT.setAttribute('d', d); selT.style.opacity = ui;
        const cw = 250, ch = cardH, x0 = MOB ? 12 : 176, maxX = W - cw - (MOB ? 12 : 28), y0 = MOB ? 104 : 168;
        let x = ss.x + ss.r + 34, y = ss.y + ss.r + 10; if (x > maxX) x = ss.x - ss.r - 34 - cw; x = Math.max(x0, Math.min(maxX, x)); y = Math.max(y0, Math.min(HH - ch - (MOB ? 16 : 96), y)); if (MOB) { x = 12; y = 104; }
        card.style.transform = 'translate(' + Math.round(x) + 'px,' + Math.round(y) + 'px)'; card.style.opacity = ui;
        const ax = x < ss.x ? x + cw : x, ay = y + 16, sx = ss.x + (ax > ss.x ? 1 : -1) * (ss.r + 12) * 0.75, sy = ss.y + (ss.r + 12) * 0.66;
        lead.setAttribute('d', 'M' + sx.toFixed(1) + ' ' + sy.toFixed(1) + 'L' + ax.toFixed(1) + ' ' + ay.toFixed(1)); lead.style.opacity = ui; leadD.setAttribute('x', (ax - 2).toFixed(1)); leadD.setAttribute('y', (ay - 2).toFixed(1)); leadD.style.opacity = ui;
      } else { selC.style.opacity = '0'; selT.style.opacity = '0'; lead.style.opacity = '0'; leadD.style.opacity = '0'; if (view.sel && !ss) card.style.opacity = '0'; }
      // dans le jeu (D816) : ce qu'il dessine par-dessus (les flottes en saut, D600), avec la même caméra
      if (self.parImage) self.parImage({ proj, pos: (id) => posAt(self.PM[id], sim), ui: uiA, now });
    };
    this.raf = requestAnimationFrame(frame);
  }
}

  return Component;
})();

/** La vue Galaxie cinématique (D710, D717, D719, D725, D728). */
export const MoteurGalaxie = (function () {
class Component extends DCLogic {
  // Vue Galaxie cinématique (D710, validée le 06/12) : même carte que D114, D115, D401, D404, D405 (secteurs, territoires, brume),
  // vue en perspective par une caméra qui glisse. Rendu WebGL2 : fond nébuleux, disque spiral, carte holographique, étoiles en relief.
  constructor(p) {
    super(p);
    this.RB = [0, 70, 140, 215, 295, 380, 470, 560, 650];
    this.NS = [0, 7, 11, 15, 19, 23, 27, 31];
    this.OFF = [0, 0.35, 0.1, 0.5, 0.25, 0.6, 0.15, 0.45];
    this.F = {
      empire: { c: '80,150,255', h: '#6fb0ff', n: 'PRÉDACIENS', f: 'PRÉDACIENS · EMPIRE DE L’IMPÉRATRICE PREDA' },
      synth: { c: '80,150,255', h: '#8fc4ff', n: '', f: 'SYNTHÉTIQUES · consciences humaines en corps de synthèse' },
      augm: { c: '80,150,255', h: '#8fc4ff', n: '', f: 'AUGMENTÉS · humains à prothèses' },
      resist: { c: '150,156,168', h: '#b4bac6', n: '', f: 'RÉSISTANTS · contre l’Impératrice Preda' },
      contreb: { c: '150,156,168', h: '#b4bac6', n: '', f: 'CONTREBANDIERS · secteur pirate' },
      omni: { c: '150,156,168', h: '#b4bac6', n: '', f: 'OMNIAQUES · empire automate' },
      essaimP: { c: '178,72,214', h: '#c77de6', n: '', f: 'NON CARTOGRAPHIÉ · ESSAIM PROBABLE, NON CONFIRMÉ' },
      essaim: { c: '178,72,214', h: '#c77de6', n: 'ESSAIM', f: 'SOUS L’ESSAIM' },
      purif: { c: '226,178,74', h: '#e6bb62', n: 'PURIFICATEURS', f: 'DOMAINE PURIFICATEUR' },
      neutre: { c: '110,130,160', h: '#8fa3c0', n: '', f: 'SANS MAÎTRE' },
      inconnu: { c: '120,130,160', h: '#8a93ad', n: '', f: 'HORS DES CARTES' },
      helia: { c: '67,209,255', h: '#43d1ff', n: 'HÉLIA', f: 'VOTRE SECTEUR' }
    };
    this.FID = { empire: 1, synth: 2, augm: 3, resist: 4, contreb: 5, omni: 6, essaimP: 7, essaim: 8, purif: 9, neutre: 10, inconnu: 11, helia: 12 };
    this.build();
  }
  // ---------- La carte : reprise telle quelle de Galaxie.dc.html (même graine, mêmes noms, mêmes territoires) ----------
  build() {
    let sd = 1789; const r = () => { sd = (sd * 16807) % 2147483647; return sd / 2147483647; };
    const SY = ['Ar', 'Vel', 'Mor', 'Tess', 'Kai', 'Or', 'Dra', 'Lun', 'Sev', 'Ix', 'Cal', 'Nor', 'Thal', 'Ves', 'Bra', 'Eon', 'Kor', 'Pel', 'Zir', 'Ul', 'Ner', 'Aut'];
    const SU = ['ia', 'on', 'is', 'ar', 'eth', 'ax', 'une', 'ora', 'ide', 'os'];
    const S = [];
    for (let ri = 1; ri <= 7; ri++) {
      const n = this.NS[ri], w = Math.PI * 2 / n;
      for (let i = 0; i < n; i++) {
        const a0 = (i + this.OFF[ri]) * w - Math.PI / 2, a1 = a0 + w, am = (a0 + a1) / 2, rm = (this.RB[ri] + this.RB[ri + 1]) / 2;
        const nm = (SY[Math.floor(r() * SY.length)] + SU[Math.floor(r() * SU.length)]).toUpperCase() + '-' + (10 + Math.floor(r() * 89));
        S.push({ id: ri + '-' + i, ri, i, a0, a1, am, r0: this.RB[ri], r1: this.RB[ri + 1], cx: Math.cos(am) * rm, cy: Math.sin(am) * rm, name: 'SECTEUR ' + nm });
      }
    }
    let H = null, bd = 9;
    S.forEach((s) => { if (s.ri !== 3) return; const d = Math.abs(Math.atan2(Math.sin(s.am + 0.62), Math.cos(s.am + 0.62))); if (d < bd) { bd = d; H = s; } });
    H.f = 'helia'; H.name = 'SECTEUR HÉLIA'; this.H = H;
    const base = Math.atan2(H.cy, H.cx) + Math.PI;
    S.forEach((s) => {
      if (s === H) return;
      const dx = s.cx - H.cx, dy = s.cy - H.cy; let ph = Math.atan2(dy, dx) - base; ph = Math.atan2(Math.sin(ph), Math.cos(ph)) * 180 / Math.PI;
      const own = Math.abs(ph) < 32 ? 'essaim' : (Math.hypot(dx, dy) > 430 ? 'neutre' : (ph > 0 ? 'empire' : 'purif'));
      const reach = { empire: 615, neutre: 430, purif: 350, essaim: 295 }[own] + 48 * Math.sin(s.am * 5 + 1.3) + 30 * Math.sin(s.am * 11 + 0.4) + 26 * (r() - 0.5);
      s.ph = ph; s.dH = Math.hypot(dx, dy);
      const known = !['SECTEUR DRAIS-19', 'SECTEUR DRAAR-67', 'SECTEUR LUNIDE-95', 'SECTEUR ULETH-63'].includes(s.name) && (s.r0 + s.r1) / 2 < reach;
      if (!known) { s.f = 'inconnu'; s.under = own; s.orig = s.name; s.name = 'SECTEUR NON CARTOGRAPHIÉ'; } else s.f = own;
    });
    this.S = S;
    const used = new Set(); const take = (list, n) => { const out = []; for (const s of list) { if (out.length >= n) break; if (used.has(s.id)) continue; used.add(s.id); out.push(s); } return out; };
    const E = S.filter((s) => s.f === 'empire');
    take(E.filter((s) => s.ri >= 5).sort((a, b) => b.dH - a.dH), 1).forEach((s) => { s.f = 'synth'; });
    take(E.filter((s) => s.ri === 4 || s.ri === 5).sort((a, b) => Math.abs(a.ph - 95) - Math.abs(b.ph - 95)), 1).forEach((s) => { s.f = 'augm'; });
    const near = (a, b) => { if (a === b || Math.abs(a.ri - b.ri) > 1) return false; const ma = (a.a0 + a.a1) / 2, mb = (b.a0 + b.a1) / 2, d = Math.abs(Math.atan2(Math.sin(ma - mb), Math.cos(ma - mb))); return d < (a.a1 - a.a0) / 2 + (b.a1 - b.a0) / 2 + 0.001; };
    const lonely = (s) => s.f === 'inconnu' && S.every((o) => !near(s, o) || o.f === 'inconnu');
    const lost = (want, f, name) => { const c = S.filter((s) => !used.has(s.id) && lonely(s) && want(s)).sort((a, b) => a.dH - b.dH)[0]; if (!c) return; used.add(c.id); c.f = f; c.name = name || c.orig || c.name; };
    lost((s) => s.ph > 34 && s.ph < 75, 'resist');
    lost((s) => s.ph > 34 && s.ph < 90, 'contreb');
    lost((s) => Math.abs(s.ph) > 150, 'omni', 'SECTEUR CALOS-92');
    S.forEach((s) => { if (s.f === 'inconnu' && s.under === 'essaim') s.f = 'essaimP'; });
    this.labels = ['empire', 'essaim', 'purif'].filter((f) => S.some((s) => s.f === f)).map((f) => { const mine = S.filter((s) => s.f === f); const top = Math.max.apply(null, mine.map((s) => s.ri)); let x = 0, y = 0; mine.forEach((s) => { if (s.ri === top) { x += Math.cos(s.am); y += Math.sin(s.am); } }); return { f, a: Math.atan2(y, x), r: (this.RB[top] + this.RB[top + 1]) / 2 }; });
    // D719 : l'Empire prédacien gagne quatre secteurs côté Purificateurs, sous son nom (demande de Preda) ; le nom garde sa place
    ['7-3', '7-4', '6-3', '5-2'].forEach((id) => { const s = S.find((x) => x.id === id); if (s && s.f === 'inconnu') { s.f = 'empire'; s.name = s.orig; delete s.under; } });
  }
  hit(x, y) {
    const r = Math.hypot(x, y); if (r < this.RB[1] || r >= this.RB[8]) return null;
    const a = Math.atan2(y, x);
    return this.S.find((s) => { if (r < s.r0 || r >= s.r1) return false; let d = a; while (d < s.a0) d += Math.PI * 2; while (d >= s.a0 + Math.PI * 2) d -= Math.PI * 2; return d < s.a1; }) || null;
  }
  renderVals() { return {}; }
  componentDidMount() { try { this.start(); } catch (e) { const el = document.getElementById('gx-nogl'); if (el) { el.style.display = 'flex'; el.lastChild.textContent = String(e && e.message || e).slice(0, 300); } } }
  componentWillUnmount() { this.dead = true; cancelAnimationFrame(this.raf); if (this.off) this.off(); }

  // ---------- Textures dessinées une fois ----------
  arcText(g, txt, R, ang, size, sp, near, halo) {
    g.save(); g.font = '700 ' + size + 'px Rajdhani, sans-serif'; g.fillStyle = halo ? 'rgb(0,255,0)' : 'rgb(255,0,0)'; g.strokeStyle = 'rgb(0,255,0)'; g.lineWidth = size * 0.28; g.lineJoin = 'round'; g.textAlign = 'center'; g.textBaseline = 'middle';
    const ws = [...txt].map((ch) => g.measureText(ch).width + sp); const tot = ws.reduce((a, b) => a + b, 0) / R;
    const bottom = near != null ? near(ang) : Math.sin(ang) > 0.05; let a = bottom ? ang + tot / 2 : ang - tot / 2;
    [...txt].forEach((ch, i) => { const da = ws[i] / R; a += (bottom ? -da : da) / 2; g.save(); g.translate(Math.cos(a) * R, Math.sin(a) * R); g.rotate(bottom ? a - Math.PI / 2 : a + Math.PI / 2); if (halo) g.strokeText(ch, 0, 0); g.fillText(ch, 0, 0); g.restore(); a += (bottom ? -da : da) / 2; });
    g.restore();
  }
  makeMask() {
    const N = 512, k = N / 1600; const c = document.createElement('canvas'); c.width = N; c.height = N; const g = c.getContext('2d');
    g.fillStyle = '#000'; g.fillRect(0, 0, N, N); g.translate(N / 2, N / 2); g.fillStyle = '#fff';
    g.beginPath(); g.arc(0, 0, 790 * k, 0, 7); g.arc(0, 0, this.RB[8] * k, 0, 7, true); g.fill();
    for (const s of this.S) { if (s.f !== 'inconnu' && s.f !== 'essaimP') continue; g.beginPath(); g.arc(0, 0, s.r1 * k + 0.8, s.a0 - 0.004, s.a1 + 0.004); g.arc(0, 0, s.r0 * k - 0.8, s.a1 + 0.004, s.a0 - 0.004, true); g.closePath(); g.fill(); }
    const b = document.createElement('canvas'); b.width = N; b.height = N; const bg = b.getContext('2d'); bg.filter = 'blur(3.5px)'; bg.drawImage(c, 0, 0);
    return b;
  }
  makeTint() {
    // couleur de la race sous la brume : on reprend la faction du secteur (ou celle qu'il cache, pour un secteur hors des cartes)
    const N = 256, k = N / 1600; const c = document.createElement('canvas'); c.width = N; c.height = N; const g = c.getContext('2d'); g.translate(N / 2, N / 2);
    const keep = { empire: 1, synth: 1, augm: 1, essaim: 1, purif: 1, helia: 1 };
    for (const s of this.S) { let key = s.f === 'inconnu' ? s.under : (s.f === 'essaimP' ? 'essaim' : s.f); if (!keep[key]) continue; if (key === 'synth' || key === 'augm') key = 'empire';
      g.fillStyle = 'rgb(' + this.F[key].c + ')'; g.beginPath(); g.arc(0, 0, s.r1 * k + 0.6, s.a0 - 0.006, s.a1 + 0.006); g.arc(0, 0, s.r0 * k - 0.6, s.a1 + 0.006, s.a0 - 0.006, true); g.closePath(); g.fill(); }
    const b = document.createElement('canvas'); b.width = N; b.height = N; const bg = b.getContext('2d'); bg.filter = 'blur(7px)'; bg.drawImage(c, 0, 0);
    return b;
  }
  makeLabels(cz, N) {
    const near = (a) => Math.cos(a) * cz[0] + Math.sin(a) * cz[1] > 0;
    const k = N / 1600; const c = document.createElement('canvas'); c.width = N; c.height = N; const g = c.getContext('2d');
    g.fillStyle = '#000'; g.fillRect(0, 0, N, N);
    const all = (ctx, n, halo) => { const kk = n / 1600; ctx.save(); ctx.translate(n / 2, n / 2); ctx.scale(kk, kk);
      this.labels.forEach((L) => this.arcText(ctx, this.F[L.f].n, L.r, L.a, 30, 10, near, halo));
      this.arcText(ctx, 'LIMITES INCONNUES', 615, Math.PI * 0.62, 17, 7, near, halo); ctx.restore(); };
    const hn = N / 4, hc = document.createElement('canvas'); hc.width = hn; hc.height = hn; const hg = hc.getContext('2d');
    hg.fillStyle = '#000'; hg.fillRect(0, 0, hn, hn); hg.filter = 'blur(' + Math.max(1, Math.round(k)) + 'px)'; all(hg, hn, true);
    g.drawImage(hc, 0, 0, N, N);
    g.globalCompositeOperation = 'lighter'; all(g, N, false);
    return c;
  }
  labelMeta() {
    const m = this.labels.map((L) => ({ a: L.a, r: L.r, c: this.F[L.f].c.split(',').map((v) => +v / 255) }));
    m.push({ a: Math.PI * 0.62, r: 615, c: [0.6, 0.64, 0.74] });
    while (m.length < 4) m.push({ a: 0, r: 99999, c: [0, 0, 0] });
    return m.slice(0, 4);
  }

  start() {
    const self = this, S = this.S, Hs = this.H;
    const T00 = performance.now(), PM = {}; const mk = (k) => { PM[k] = Math.round(performance.now() - T00); }; window.__gxPerf = PM; PM.debut = Math.round(T00);
    const root = document.getElementById('gx-root'), cv = document.getElementById('gx-cv');
    const gl = cv.getContext('webgl2', { antialias: false, alpha: false, premultipliedAlpha: true, powerPreference: 'high-performance' });
    if (!gl) throw new Error('WebGL2 indisponible sur ce navigateur.');
    const W = +root.dataset.w || 1920, HH = +root.dataset.h || 1080, MOB = root.dataset.mob === '1'; let scale = Math.max(1, Math.min(window.devicePixelRatio || 1, 1.5, Math.sqrt(3.3e6 / (W * HH))));
    const setSize = () => { cv.width = Math.round(W * scale); cv.height = Math.round(HH * scale); };
    setSize();
    const RM = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    // appareil très limité : annoncé (peu de mémoire ou de cœurs) ou constaté (images trop lentes au démarrage)
    let LOW = (navigator.deviceMemory && navigator.deviceMemory <= 2) || (navigator.hardwareConcurrency && navigator.hardwareConcurrency <= 2) || /bas/.test(location.hash || '');
    if (LOW) { scale = 0.75; setSize(); }

    // ---------- GLSL ----------
    const NOISE = `
float h21(vec2 p){p=fract(p*vec2(123.34,456.21));p+=dot(p,p+45.32);return fract(p.x*p.y);}
float vn(vec2 p){vec2 i=floor(p),f=fract(p);vec2 u=f*f*(3.-2.*f);return mix(mix(h21(i),h21(i+vec2(1,0)),u.x),mix(h21(i+vec2(0,1)),h21(i+vec2(1,1)),u.x),u.y);}
float fbm(vec2 p){float a=.5,s=0.;for(int i=0;i<5;i++){s+=a*vn(p);p=mat2(1.6,1.2,-1.2,1.6)*p+vec2(17.1,9.2);a*=.5;}return s/.97;}
mat2 rot(float a){float c=cos(a),s=sin(a);return mat2(c,s,-s,c);}
`;
    const VS_FULL = `#version 300 es
const vec2 P[3]=vec2[3](vec2(-1,-1),vec2(3,-1),vec2(-1,3));
out vec2 vN;void main(){vN=P[gl_VertexID];gl_Position=vec4(vN,0,1);}`;
    const FS_BG = `#version 300 es
precision highp float;in vec2 vN;out vec4 o;
uniform vec3 uF,uR,uU;uniform vec2 uTan,uShift;uniform float uT,uFade;
float h31(vec3 p){p=fract(p*.1031);p+=dot(p,p.zyx+31.32);return fract((p.x+p.y)*p.z);}
float vn3(vec3 p){vec3 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);
 return mix(mix(mix(h31(i),h31(i+vec3(1,0,0)),f.x),mix(h31(i+vec3(0,1,0)),h31(i+vec3(1,1,0)),f.x),f.y),
            mix(mix(h31(i+vec3(0,0,1)),h31(i+vec3(1,0,1)),f.x),mix(h31(i+vec3(0,1,1)),h31(i+vec3(1,1,1)),f.x),f.y),f.z);}
float fbm3(vec3 p){float a=.5,s=0.;for(int i=0;i<5;i++){s+=a*vn3(p);p=p*2.02+vec3(5.3,1.7,9.1);a*=.5;}return s/.97;}
vec3 stars(vec3 d,float sc,float thr,float sz){vec3 p=d*sc;vec3 c=floor(p);float h=h31(c);if(h<thr)return vec3(0);
 vec3 off=vec3(h31(c+1.7),h31(c+5.3),h31(c+9.1))*.5+.25;float dd=length(fract(p)-off);
 float k=(h-thr)/(1.-thr);float tw=.7+.3*sin(uT*(.7+k*2.5)+h*80.);
 vec3 col=mix(vec3(.7,.8,1.),vec3(1.,.85,.7),fract(h*37.));
 return col*smoothstep(sz,0.,dd)*(.35+1.6*k*k)*tw;}
void main(){vec2 n=vN-uShift;vec3 d=normalize(uF+uR*n.x*uTan.x+uU*n.y*uTan.y);
 float a=fbm3(d*2.1+vec3(0,0,uT*.002));float b=fbm3(d*4.3+3.1);float du=fbm3(d*7.5+8.);
 vec3 c=vec3(.005,.008,.018)+vec3(.02,.025,.05)*pow(max(0.,1.-abs(d.y)*1.6),3.);
 c+=vec3(.16,.05,.24)*pow(smoothstep(.42,.86,a),1.6)*.8;
 c+=vec3(.02,.12,.19)*pow(smoothstep(.48,.9,b),1.5)*.85;
 c+=vec3(.25,.08,.12)*pow(smoothstep(.62,.95,a*b*1.6),2.)*.35;
 c*=.45+.75*smoothstep(.32,.72,du);
 c+=stars(d,240.,.978,.2)+stars(d,620.,.955,.16)*.6+stars(d,90.,.995,.12)*1.5;
 o=vec4(c*uFade,1.);}`;
    const VS_PLANE = `#version 300 es
in vec2 aP;uniform mat4 uVP;uniform float uY;out vec2 vP;
void main(){vP=aP;gl_Position=uVP*vec4(aP.x,uY,aP.y,1.);}`;
    const FS_PLANE = `#version 300 es
precision highp float;in vec2 vP;out vec4 o;
uniform float uT,uFT,uScan,uMode,uRM,uFade,uHolo;uniform vec2 uH;uniform ivec2 uHov;
uniform sampler2D uMask,uLab,uSec,uTint;uniform vec3 uCol[13];uniform float uFA[13];uniform float uLA[4],uLR[4];uniform vec3 uLC[4];
uniform float uRB[9];uniform float uNS[8];uniform float uOFF[8];
${NOISE}
float aa(float d,float w,float px){return 1.-smoothstep(w*.5,w*.5+px,d);}
float hatch(float q,float sp,float w,float px){float d=abs(q-sp*floor(q/sp+.5));return aa(d,w,px)*smoothstep(sp*.5,sp*.2,px);}
void main(){
 float r=length(vP),th=atan(vP.y,vP.x);float px=length(fwidth(vP))*.75;
 vec2 uv=vP/1600.+.5;float m=texture(uMask,uv).r*(1.-smoothstep(780.,815.,r));
 float t=uFT;
 float aL=0.;
 if(uMode>.5){
  if(m<.002){o=vec4(0);return;}
  float sg=mod(uMode,2.)>.5?1.:-1.;
  float lay=fbm(rot(t*(.003+.0015*uMode)*sg+uMode)*vP/(70.+20.*uMode)+uMode*7.3);
  float lay2=fbm(vP/(30.+6.*uMode)+uMode*3.1+t*.01);
  aL=m*smoothstep(.44,.86,lay*.8+lay2*.2)*(.15+.03*uMode)*uFade;
  if(aL<.0004){o=vec4(0);return;}}
 vec3 fogc=vec3(0);float fd=0.;
 if(m>.002){
 vec2 q=rot(t*.006)*vP;float w=fbm(q/170.+7.);float n=fbm(q/72.+vec2(cos(th+w*3.),sin(th+w*3.))*1.4);
 float n2=fbm(rot(-t*.011+1.3)*vP/46.+11.);
 fd=smoothstep(.3,.78,n*.62+n2*.38);
 fogc=mix(vec3(.022,.032,.07),vec3(.38,.42,.6),fd*fd*(3.-2.*fd));
 fogc+=(vec3(1.,.66,.42)*.16*exp(-r/240.)+vec3(.5,.3,.8)*.06*exp(-r/420.))*(.4+.6*fd);
 fogc+=vec3(.25,.12,.32)*smoothstep(.62,.9,n2)*.25;
 {vec4 tn=texture(uTint,uv);vec3 tc=tn.rgb/max(tn.a,.002);float lu=dot(fogc,vec3(.3,.5,.2));
  fogc=mix(fogc,tc*lu*1.8+tc*.02,clamp(tn.a,0.,1.)*.92);}
 }
 if(uMode>.5){o=vec4(fogc*(1.+.06*uMode)*aL,aL);return;}
 // ----- lumière du disque : bras spiraux (mêmes bras que les étoiles), poussières, bulbe -----
 float ph=th-.0104*(r-25.);float wob=fbm(vP*.011)*1.1;
 float arm=pow(.5+.5*cos(2.*ph+wob),2.6);float armT=pow(.5+.5*cos(2.*ph+wob),9.);
 float disk=smoothstep(28.,110.,r)*(1.-smoothstep(500.,740.,r));
 float nA=0.,nB=0.,nC=0.;if(disk>0.){nA=fbm(vP*.018+3.);nB=fbm(vP*.055+9.);nC=fbm(vP*.13+1.);}
 vec3 g=vec3(0);
 vec3 armCol=mix(vec3(.30,.50,1.),vec3(.62,.42,1.),smoothstep(.35,.7,nA));
 g+=armCol*arm*smoothstep(.28,.8,nA*.6+nB*.4)*disk*1.15;
 g+=vec3(1.,.42,.66)*pow(smoothstep(.6,.86,nB*.55+nC*.45),3.)*armT*disk*1.5;
 g+=vec3(.55,.68,1.)*pow(smoothstep(.55,.9,nC),4.)*arm*disk*.8;
 g+=vec3(.42,.5,.8)*.17*exp(-r/320.)*(.6+.4*arm);
 float dust=pow(.5+.5*cos(2.*(ph-.3)+wob),7.)*smoothstep(.42,.72,nB)*smoothstep(60.,160.,r)*(1.-smoothstep(460.,620.,r));
 g*=1.-.8*dust;
 float bul=exp(-r*r/(2.*58.*58.));
 g+=vec3(1.,.84,.6)*bul*.48+vec3(1.,.6,.32)*exp(-r/120.)*.22*(1.-.5*dust)+vec3(.9,.55,.7)*exp(-r/230.)*.08;
 // ----- carte holographique : secteurs, territoires, textures des factions -----
 vec3 hol=vec3(0),top=vec3(0);
 float dH=distance(vP,uH);
 float rev=1.-smoothstep(uScan-90.,uScan,dH);
 int ri=0;for(int i=1;i<9;i++){if(r>=uRB[i])ri=i;}
 if(ri>=1&&ri<=7){
  float nS=uNS[ri],wA=6.2831853/nS;float f=(th+1.5707963)/wA-uOFF[ri];float fi=floor(f);int idx=int(mod(fi,nS)+.5)%int(nS);float fr=f-fi;
  float dRad=min(fr,1.-fr)*wA*r;float dRing=min(r-uRB[ri],uRB[ri+1]-r);float d=min(dRad,dRing);
  vec4 sc=texelFetch(uSec,ivec2(idx,ri),0);int fid=int(sc.r*255.+.5);int und=int(sc.g*255.+.5);
  vec3 c=uCol[fid];float fa=uFA[fid];
  if(fid==11){c=uCol[und];fa=und==10?.03:.12;}
  float eg=exp(-d/16.);
  float lw=max(px*1.1,.7);
  bool hov=(ivec2(idx,ri)==uHov);
  int grp=fid<=3?1:(fid==8?8:(fid==9?9:0));int nfid=0;
  if(dRad<dRing){int n_=int(nS);int ni=fr<.5?(idx-1+n_)%n_:(idx+1)%n_;nfid=int(texelFetch(uSec,ivec2(ni,ri),0).r*255.+.5);}
  else{int rj=(r-uRB[ri]<uRB[ri+1]-r)?ri-1:ri+1;if(rj>=1&&rj<=7){float nS2=uNS[rj],wA2=6.2831853/nS2;float f2=(th+1.5707963)/wA2-uOFF[rj];int id2=int(mod(floor(f2),nS2)+.5)%int(nS2);nfid=int(texelFetch(uSec,ivec2(id2,rj),0).r*255.+.5);}}
  int ngrp=(nfid>=1&&nfid<=3)?1:(nfid==8?8:(nfid==9?9:0));
  if(grp!=0&&ngrp!=0&&grp!=ngrp){vec3 fc=mix(c,uCol[nfid],.5)*1.15+.06;float fw=max(px*2.2,1.8);
   hol+=fc*(aa(d,fw,px)*.85+exp(-d/5.)*.32+exp(-d/18.)*.08)*(.85+.15*sin(uT*1.1+r*.02));}
  if(fid!=11&&fid!=7){
   hol+=c*fa*(.18+.8*eg);
   float ln=aa(d,lw,px);
   if(fid==12){
    float pul=.10+.06*sin(uT*1.7);
    hol+=c*pul*1.6+c*exp(-d/5.)*.55;
    hol+=vec3(.26,.82,1.)*aa(d,max(px*1.8,1.2),px)*1.4;
   }else{
    hol+=(fid==10?vec3(.59,.69,.84)*.12:c*.42)*ln+(fid==10?vec3(0):c*.09*exp(-d/2.6));
   }
   vec2 v=vP;
   if(fid==8){hol+=vec3(.78,.43,.92)*.13*hatch((v.x-v.y)*.7071,7.,1.,px);}
   if(fid==9){hol+=vec3(1.,.84,.51)*mix(.16,.03,smoothstep(100.,400.,r));
     vec2 cg=floor(v/5.);float hh=h21(cg);hol+=vec3(1.,.82,.45)*step(.9,hh)*aa(length(fract(v/5.)-.5)*5.,.9,px)*.35;}
   if(fid==2){hol+=vec3(.75,.86,1.)*.16*hatch(v.y,4.8,.8,px);}
   if(fid==3){float row=floor(v.y/8.);vec2 g2=vec2(v.x+mod(row,2.)*4.,v.y);vec2 ce=fract(g2/8.)-.5;hol+=vec3(.75,.86,1.)*.26*aa(length(ce)*8.,1.8,px)*smoothstep(4.,1.6,px);}
   if(fid==4){hol+=vec3(.86,.88,.91)*.05*max(hatch((v.x-v.y)*.7071,8.,1.,px),hatch((v.x+v.y)*.7071,8.,1.,px));}
   if(fid==5){float ds=step(.42,fract((v.x-v.y)*.7071/7.));hol+=vec3(.86,.88,.91)*.06*hatch((v.x+v.y)*.7071,7.,1.4,px)*ds;}
   if(fid==6){hol+=vec3(.86,.88,.91)*.045*max(hatch(v.x,8.,1.,px),hatch(v.y,8.,1.,px));
     vec2 ce=fract(v/16.)-.5;hol+=vec3(.9,.92,.96)*.08*aa(length(ce)*16.,2.4,px)*smoothstep(5.,2.,px);}
  }else if(fid==7){
   float pul=.75+.25*sin(uT/1.8);vec2 v=vP;
   top+=vec3(.70,.28,.84)*.10*pul;
   float ds=step(.72,fract((v.x+v.y)*.7071/12.));
   top+=vec3(.78,.43,.92)*.17*pul*hatch((v.x-v.y)*.7071,18.,1.1,px)*ds;
   float along=d==dRad?r:th*r;float dot_=step(.55,fract(along/7.));
   top+=vec3(.78,.43,.92)*.34*aa(d,lw,px)*dot_;
  }else{
   top+=vec3(.78,.82,.94)*.16*aa(d,lw,px);
  }
  if(hov&&fid!=12){hol+=vec3(1.)*.75*aa(d,max(px*1.6,1.),px)+c*.06;top+=vec3(1.)*.6*aa(d,max(px*1.6,1.),px);}
  if(ri==1&&fid!=12){float cf=smoothstep(70.,132.,r);hol*=.12+.88*cf;top*=cf;}
  hol*=.94+.06*sin(r*.32-uT*1.2);
 }
 hol*=uHolo*rev;top*=rev;
 // front du balayage (la carte s'allume depuis Hélia)
 float scanOn=1.-smoothstep(1250.,1500.,uScan);
 vec3 wave=vec3(.35,.85,1.)*exp(-abs(dH-uScan)/7.)*step(dH,uScan+40.)*scanOn*(r<660.?1.:.25)*.7;
 // échos qui partent d'Hélia
 vec3 ping=vec3(0);
 if(uRM<.5){for(int k=0;k<2;k++){float pp=fract(uT/3.4+float(k)*.5);float pr=pp*150.;ping+=vec3(.3,.85,1.)*exp(-abs(dH-pr)/1.6)*(1.-pp)*(1.-pp)*.55;}}
 ping*=rev;
 float fa=m*(.5+.46*fd);
 vec3 base=g+hol;
 vec3 col=base*(1.-fa)+fogc*fa+g*fa*.32;
 vec2 lb=texture(uLab,uv).rg;
 vec3 lc=uLC[0];float best=1e9;for(int i=0;i<4;i++){float da=abs(atan(sin(th-uLA[i]),cos(th-uLA[i])));float sc_=da*uLR[i]+abs(r-uLR[i]);if(sc_<best){best=sc_;lc=uLC[i];}}
 col*=1.-lb.g*.62*rev;
 col+=top+lc*1.05*lb.r*rev+wave+ping;
 float alpha=clamp(fa,0.,1.);
 o=vec4(col*uFade,alpha*uFade);}`;
    const VS_PTS = `#version 300 es
in vec4 aP;in vec4 aC;uniform mat4 uVP;uniform float uPx,uT,uFade,uRM;uniform sampler2D uMask;out vec3 vC;
void main(){vec4 c=uVP*vec4(aP.xyz,1.);gl_Position=c;float s=aP.w*uPx/max(c.w,1.);
 float m=texture(uMask,aP.xz/1600.+.5).r;float tw=uRM>.5?1.:.78+.22*sin(uT*(1.2+aC.a*3.)+aC.a*90.);
 float a=(1.-.86*m)*tw*uFade;if(aP.y<0.)a*=.7;
 float sz=max(s,1.6);a*=min(1.,(s*s)/(1.6*1.6));
 a*=smoothstep(4.,40.,c.w);vC=aC.rgb*a*min(1.,(9.*9.)/(sz*sz)+.35);gl_PointSize=min(sz,9.);}`;
    const FS_PTS = `#version 300 es
precision mediump float;in vec3 vC;out vec4 o;
void main(){vec2 p=gl_PointCoord-.5;float d=length(p)*2.;float a=exp(-d*d*5.)+.25*exp(-d*d*1.4);o=vec4(vC*a,0.);}`;
    const VS_SPR = `#version 300 es
in vec2 aQ;uniform vec2 uC,uS,uV;uniform float uA;out vec2 vQ;
void main(){vQ=aQ;float c=cos(uA),s=sin(uA);vec2 p=uC+mat2(c,s,-s,c)*(aQ*uS);vec2 n=p/uV*2.-1.;gl_Position=vec4(n.x,-n.y,0,1);}`;
    const FS_SPR = `#version 300 es
precision highp float;in vec2 vQ;out vec4 o;uniform int uK;uniform vec3 uCo,uC2;uniform float uB,uSd;
${NOISE}
void main(){float a=0.;vec2 q=vQ;
 if(uK==4){float r=length(q);if(r>1.){o=vec4(0);return;}float dk=smoothstep(1.,.93,r);
  vec3 n=vec3(q,sqrt(max(0.,1.-r*r)));vec3 l=normalize(vec3(1.,0.,.3));float lam=max(0.,dot(n,l));
  vec2 s=q/(.6+.4*n.z);vec3 c;
  if(uB<.5){float v=fbm(s*2.3+uSd);c=mix(uCo,uC2,smoothstep(.38,.66,v));}
  else if(uB<1.5){float v=sin(s.y*15.+fbm(s*3.+uSd)*4.);c=mix(uCo,uCo*.62,.5+.5*v);float sp=length((s-vec2(.15,-.32))*vec2(1.,1.8));c=mix(c,uC2,smoothstep(.2,.1,sp));}
  else{float v=fbm(s*3.+uSd)*.15;c=mix(uC2*.55,uCo,smoothstep(-.12,.2,q.x+v));c+=vec3(1.,.55,.25)*.5*exp(-abs(q.x+v-.02)*14.);}
  float night=uB>1.5?.22:.035;
  vec3 col=c*(lam*1.15+night)+uCo*.55*pow(r,6.)*smoothstep(-.4,.6,q.x);
  o=vec4(col*dk,dk);return;}
 if(uK==0){float r=length(q);a=exp(-r*r*7.)+.35*exp(-r*r*2.2)+.06/(1.+r*r*60.);a*=1.-smoothstep(.8,1.,r);}
 else if(uK==1){a=exp(-abs(q.y)*abs(q.y)*60.)*pow(1.-min(abs(q.x),1.),3.);a+=exp(-q.y*q.y*900.)*pow(1.-min(abs(q.x),1.),6.)*.8;}
 else if(uK==2){float f=(q.y+1.)*.5;a=(exp(-q.x*q.x*40.)+.35*exp(-q.x*q.x*6.))*pow(1.-f,1.6)*smoothstep(0.,.04,f);}
 else{float r=length(q);a=smoothstep(.06,.0,abs(r-.82))*.9+smoothstep(.5,.0,abs(r-.82))*.12;}
 o=vec4(uCo*a,0.);}`;

    const KPC = gl.getExtension('KHR_parallel_shader_compile'), PROGS = [];
    const shd = (t, s) => { const o = gl.createShader(t); gl.shaderSource(o, s); gl.compileShader(o); return o; };
    const prog = (vs, fs) => {
      const p = gl.createProgram(), a = shd(gl.VERTEX_SHADER, vs), b = shd(gl.FRAGMENT_SHADER, fs); gl.attachShader(p, a); gl.attachShader(p, b);
      gl.bindAttribLocation(p, 0, 'aP'); gl.bindAttribLocation(p, 0, 'aQ'); gl.bindAttribLocation(p, 1, 'aC'); gl.linkProgram(p);
      const o = { p, u: {}, a, b }; PROGS.push(o); return o;
    };
    // la liaison n'est vérifiée qu'une fois les shaders prêts : la page n'attend pas le pilote graphique
    const progsReady = () => !KPC || PROGS.every((o) => gl.getProgramParameter(o.p, KPC.COMPLETION_STATUS_KHR));
    const progsFinish = () => PROGS.forEach((o) => {
      if (!gl.getProgramParameter(o.p, gl.LINK_STATUS)) throw new Error(gl.getShaderInfoLog(o.a) || gl.getShaderInfoLog(o.b) || gl.getProgramInfoLog(o.p));
      const n = gl.getProgramParameter(o.p, gl.ACTIVE_UNIFORMS); for (let i = 0; i < n; i++) { const a = gl.getActiveUniform(o.p, i); o.u[a.name.replace('[0]', '')] = gl.getUniformLocation(o.p, a.name); }
    });
    const FS_DOWN = `#version 300 es
precision highp float;in vec2 vN;out vec4 o;uniform sampler2D uS;uniform vec2 uTx;uniform float uThr;
void main(){vec2 uv=vN*.5+.5;vec3 c=texture(uS,uv).rgb*4.;
 c+=texture(uS,uv+uTx*vec2(-1,-1)).rgb+texture(uS,uv+uTx*vec2(1,-1)).rgb+texture(uS,uv+uTx*vec2(-1,1)).rgb+texture(uS,uv+uTx*vec2(1,1)).rgb;c/=8.;
 if(any(isnan(c))||any(isinf(c))||c.r+c.g+c.b>3e4)c=vec3(0.);
 if(uThr>0.){float l=max(c.r,max(c.g,c.b));float kn=.28;float sq=clamp(l-uThr+kn,0.,2.*kn);sq=sq*sq/(4.*kn);c*=max(sq,l-uThr)/max(l,1e-4);}
 o=vec4(c,1.);}`;
    const FS_UP = `#version 300 es
precision highp float;in vec2 vN;out vec4 o;uniform sampler2D uS;uniform vec2 uTx;uniform float uK;
void main(){vec2 uv=vN*.5+.5;vec3 c=texture(uS,uv).rgb*4.;
 c+=(texture(uS,uv+uTx*vec2(0,-1)).rgb+texture(uS,uv+uTx*vec2(-1,0)).rgb+texture(uS,uv+uTx*vec2(1,0)).rgb+texture(uS,uv+uTx*vec2(0,1)).rgb)*2.;
 c+=texture(uS,uv+uTx*vec2(-1,-1)).rgb+texture(uS,uv+uTx*vec2(1,-1)).rgb+texture(uS,uv+uTx*vec2(-1,1)).rgb+texture(uS,uv+uTx*vec2(1,1)).rgb;
 o=vec4(c/16.*uK,1.);}`;
    const FS_COMP = `#version 300 es
precision highp float;in vec2 vN;out vec4 o;uniform sampler2D uS,uB;uniform float uBI;
void main(){vec2 uv=vN*.5+.5;vec3 c=texture(uS,uv).rgb+texture(uB,uv).rgb*uBI;
 float l=dot(c,vec3(.2126,.7152,.0722));float lt=l<.78?l:.78+.22*(1.-exp(-(l-.78)/.22));c*=lt/max(l,1e-4);
 c=min(c,vec3(1.));o=vec4(c,1.);}`;
    const P_DN = prog(VS_FULL, FS_DOWN), P_UP = prog(VS_FULL, FS_UP), P_CO = prog(VS_FULL, FS_COMP);
    const HF = !!gl.getExtension('EXT_color_buffer_float');
    const mkRT = (w, h) => { const t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t);
      gl.texImage2D(gl.TEXTURE_2D, 0, HF ? gl.RGBA16F : gl.RGBA8, w, h, 0, gl.RGBA, HF ? gl.HALF_FLOAT : gl.UNSIGNED_BYTE, null);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      const f = gl.createFramebuffer(); gl.bindFramebuffer(gl.FRAMEBUFFER, f); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, t, 0); gl.bindFramebuffer(gl.FRAMEBUFFER, null);
      return { t, f, w, h }; };
    let RT = null;
    const mkAll = () => { if (RT) [RT.sc].concat(RT.lv).forEach((x) => { gl.deleteTexture(x.t); gl.deleteFramebuffer(x.f); });
      RT = { sc: mkRT(cv.width, cv.height), lv: [] }; let w = cv.width, h = cv.height; for (let i = 0; i < 6; i++) { w = Math.max(1, w >> 1); h = Math.max(1, h >> 1); RT.lv.push(mkRT(w, h)); } };
    mkAll();
    mk('fbo');
    const VS_ORB = `#version 300 es
in vec2 aP;uniform mat4 uVP;uniform vec4 uO;
void main(){gl_Position=uVP*vec4(uO.xyz+vec3(aP.x,0.,aP.y)*uO.w,1.);}`;
    const FS_ORB = `#version 300 es
precision mediump float;uniform vec3 uCo;out vec4 o;void main(){o=vec4(uCo,0.);}`;
    const P_OR = prog(VS_ORB, FS_ORB);
    const P_BG = prog(VS_FULL, FS_BG), P_PL = prog(VS_PLANE, FS_PLANE), P_PT = prog(VS_PTS, FS_PTS), P_SP = prog(VS_SPR, FS_SPR);
    mk('shaders');

    // ---------- géométrie ----------
    const vao = (fn) => { const v = gl.createVertexArray(); gl.bindVertexArray(v); fn(); gl.bindVertexArray(null); return v; };
    const buf = (data) => { const b = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW); return b; };
    const E = 840; const quadPl = new Float32Array([-E, -E, E, -E, -E, E, -E, E, E, -E, E, E]);
    const vPl = vao(() => { buf(quadPl); const l = 0; gl.enableVertexAttribArray(l); gl.vertexAttribPointer(l, 2, gl.FLOAT, false, 0, 0); });
    const vOr = vao(() => { const a = new Float32Array(256); for (let i = 0; i < 128; i++) { a[i * 2] = Math.cos(i / 128 * Math.PI * 2); a[i * 2 + 1] = Math.sin(i / 128 * Math.PI * 2); } buf(a); gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0); });
    const vSp = vao(() => { buf(new Float32Array([-1, -1, 1, -1, -1, 1, -1, 1, 1, -1, 1, 1])); const l = 0; gl.enableVertexAttribArray(l); gl.vertexAttribPointer(l, 2, gl.FLOAT, false, 0, 0); });
    const vBg = gl.createVertexArray();

    // étoiles : mêmes bras que l'ancienne carte (th = s × 5,2 + bras × π, rayon = 25 + s × 500)
    let sd = 4242; const rnd = () => { sd = (sd * 16807) % 2147483647; return sd / 2147483647; }; const gs = () => (rnd() + rnd() + rnd() - 1.5) / 1.5;
    const pts = new Float32Array((30000 + 9000 + 7000 + 520 + 1800) * 8); let np = 0;
    const add = (x, y, z, s, cr, cg, cb) => { pts[np++] = x; pts[np++] = y; pts[np++] = z; pts[np++] = s; pts[np++] = cr; pts[np++] = cg; pts[np++] = cb; pts[np++] = rnd(); };
    for (let i = 0; i < 30000; i++) {
      const s = Math.pow(rnd(), 0.75), arm = i % 2, th = s * 5.2 + arm * Math.PI + gs() * 0.42, rad = 25 + s * 500, sc = 10 + rad * 0.09;
      const x = Math.cos(th) * rad + gs() * sc, z = Math.sin(th) * rad + gs() * sc, y = gs() * (3 + 9 * (1 - rad / 650));
      const b = rnd(); const warm = b > 0.72; const I = 0.25 + b * 0.75;
      add(x, y, z, 1.0 + b * 1.4, (warm ? 1 : 0.72) * I, (warm ? 0.9 : 0.82) * I, (warm ? 0.78 : 1) * I);
    }
    for (let i = 0; i < 9000; i++) { const th = rnd() * Math.PI * 2, rad = Math.pow(rnd(), 0.6) * 640; const I = 0.12 + rnd() * 0.35; add(Math.cos(th) * rad, gs() * 10, Math.sin(th) * rad, 1.1, 0.75 * I, 0.82 * I, I); }
    for (let i = 0; i < 7000; i++) { const R = Math.abs(gs()) * 95, th = rnd() * Math.PI * 2, ph = Math.acos(2 * rnd() - 1); const I = (0.35 + rnd() * 0.6) * 0.55; add(Math.cos(th) * Math.sin(ph) * R, Math.cos(ph) * R * 0.55, Math.sin(th) * Math.sin(ph) * R, 1.2 + rnd(), I, 0.82 * I, 0.62 * I); }
    for (let i = 0; i < 520; i++) {
      const s = Math.pow(rnd(), 0.8), arm = i % 2, th = s * 5.2 + arm * Math.PI + gs() * 0.22, rad = 60 + s * 470;
      const pink = rnd() < 0.35; const I = 0.7 + rnd() * 0.6;
      add(Math.cos(th) * rad + gs() * 8, gs() * 4, Math.sin(th) * rad + gs() * 8, 3 + rnd() * 4, (pink ? 1 : 0.62) * I, (pink ? 0.5 : 0.78) * I, (pink ? 0.78 : 1) * I);
    }
    for (let i = 0; i < 1800; i++) { const th = rnd() * Math.PI * 2, rad = 60 + rnd() * 700; const I = 0.2 + rnd() * 0.5; add(Math.cos(th) * rad, gs() * 220, Math.sin(th) * rad, 1.4, 0.8 * I, 0.86 * I, I); }
    const nPts = pts.length / 8; mk('etoiles');
    const vPt = vao(() => { buf(pts); const a = 0, c = 1; gl.enableVertexAttribArray(a); gl.vertexAttribPointer(a, 4, gl.FLOAT, false, 32, 0); gl.enableVertexAttribArray(c); gl.vertexAttribPointer(c, 4, gl.FLOAT, false, 32, 16); });

    // ---------- textures ----------
    const aniso = gl.getExtension('EXT_texture_filter_anisotropic');
    const tex = (src, mip) => {
      const t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t); gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, src);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      if (mip) { gl.generateMipmap(gl.TEXTURE_2D); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR); if (aniso) gl.texParameterf(gl.TEXTURE_2D, aniso.TEXTURE_MAX_ANISOTROPY_EXT, Math.min(8, gl.getParameter(aniso.MAX_TEXTURE_MAX_ANISOTROPY_EXT))); }
      else gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR); return t;
    };
    const tMask = tex(this.makeMask(), true), tTint = tex(this.makeTint(), true); mk('brume');
    const azR = Math.atan2(Hs.cx, Hs.cy) - 0.5 + (MOB ? 0.1 : 0), CZ = [Math.sin(azR), Math.cos(azR)];
    const texRG = (src) => { const t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t); gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
      if (src instanceof Uint8Array) gl.texImage2D(gl.TEXTURE_2D, 0, gl.RG8, 1, 1, 0, gl.RG, gl.UNSIGNED_BYTE, src); else gl.texImage2D(gl.TEXTURE_2D, 0, gl.RG8, gl.RG, gl.UNSIGNED_BYTE, src);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      gl.generateMipmap(gl.TEXTURE_2D); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
      if (aniso) gl.texParameterf(gl.TEXTURE_2D, aniso.TEXTURE_MAX_ANISOTROPY_EXT, Math.min(16, gl.getParameter(aniso.MAX_TEXTURE_MAX_ANISOTROPY_EXT))); return t; };
    const LN = MOB ? 2048 : 4096;
    let tLab = texRG(new Uint8Array(2)); let labAsked = false, labV = 0;
    const askLabels = () => { if (labAsked) return; labAsked = true;
      const fontP = document.fonts && document.fonts.load ? document.fonts.load('700 30px Rajdhani').catch(() => {}) : Promise.resolve();
      Promise.race([fontP, new Promise((r) => setTimeout(r, 1500))]).then(() => setTimeout(() => { if (self.dead) return; gl.deleteTexture(tLab); tLab = texRG(self.makeLabels(CZ, LN)); labV++; mk('noms'); }, 0)); };
    const LM = this.labelMeta(), LA = new Float32Array(LM.map((x) => x.a)), LR = new Float32Array(LM.map((x) => x.r)), LC = new Float32Array([].concat(...LM.map((x) => x.c)));
    const sec = new Uint8Array(32 * 8 * 4);
    S.forEach((s) => { const o = (s.ri * 32 + s.i) * 4; sec[o] = this.FID[s.f]; sec[o + 1] = s.under ? this.FID[s.under] : 0; sec[o + 3] = 255; });
    const tSec = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, tSec); gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 32, 8, 0, gl.RGBA, gl.UNSIGNED_BYTE, sec);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
    const COL = new Float32Array(13 * 3), FA = new Float32Array(13);
    const FAv = { empire: 0.24, essaim: 0.22, purif: 0.24, neutre: 0.05, inconnu: 0.03, helia: 0.36, synth: 0.24, augm: 0.24, resist: 0.07, contreb: 0.07, omni: 0.07, essaimP: 0.1 };
    Object.keys(this.FID).forEach((k) => { const id = this.FID[k]; const c = this.F[k].c.split(',').map((v) => +v / 255); COL.set(c, id * 3); FA[id] = FAv[k]; });

    // ---------- caméra ----------
    const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]], cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2], nrm = (a) => { const l = Math.hypot(a[0], a[1], a[2]); return [a[0] / l, a[1] / l, a[2] / l]; };
    const mul = (a, b) => { const o = new Float32Array(16); for (let c = 0; c < 4; c++) for (let r = 0; r < 4; r++) { let s = 0; for (let k = 0; k < 4; k++) s += a[k * 4 + r] * b[c * 4 + k]; o[c * 4 + r] = s; } return o; };
    const FOV = (MOB ? 56 : 38) * Math.PI / 180, ASP = W / HH, tanY = Math.tan(FOV / 2), tanX = tanY * ASP;
    // l'image se centre sur la zone libre (hors colonne de gauche et hors en-tête)
    const SHX = MOB ? 0 : (1034 - 960) / 960, SHY = MOB ? 0.2 : -(568 - 540) / 540;
    const H3 = [Hs.cx, 0, Hs.cy]; const azH = Math.atan2(Hs.cx, Hs.cy);
    const REST = MOB ? { tx: Hs.cx * 0.5 + Math.cos(azH - 0.4) * 70, tz: Hs.cy * 0.5 - Math.sin(azH - 0.4) * 70, dist: 980 / ASP, el: 0.8, az: azH - 0.4 } /* D1432 : recadré sur la largeur */ : { tx: Hs.cx * 0.42, tz: Hs.cy * 0.42, dist: 1090, el: 0.52, az: azH - 0.5 };
    // trois systèmes en triangle (D145, D401) ; étoiles : Hélia jaune, Orvande naine rouge, Kessir géante bleue (D145, D400)
    const PLAN = root.dataset.planetes === '1';
    const INTRO = { tx: Hs.cx, tz: Hs.cy, dist: PLAN ? (MOB ? 56 : 31) : 44, el: 0.92, az: azH - 1.5 };
    const hx = (h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16) / 255);
    const PLA = {
      // Hélia : Aliare (désert ferreux, orange #e0803a) → Teide (volcans et mers) → Celean (glace) ; ceinture d'astéroïdes
      'HÉLIA': { st: 1, belt: 3.15, p: [[1.0, 0.15, '#e0803a', '#7a3414', 0], [1.75, 0.2, '#2f6fa8', '#5a4a36', 0], [2.5, 0.17, '#dbe8f6', '#8fb2d2', 0]] },
      // Orvande : naine rouge, orbites serrées, disque de poussière rouge ; Veyra (sel face à l'étoile, glace de nuit) → Jademe (jungle) → Ossane (géante violette, tempête rouge)
      'ORVANDE': { st: 0.72, dust: 1, p: [[0.68, 0.13, '#f2ebe0', '#4f73b8', 2], [1.15, 0.18, '#3f9a4c', '#1f4a3a', 0], [1.85, 0.36, '#8a5bc8', '#d8402e', 1]] },
      // Kessir : géante bleue, orbites larges ; Méride (soufre et acide) → Naesepe (océan, coraux) → Thalys (cristaux irisés)
      'KESSIR': { st: 1.5, p: [[1.6, 0.17, '#d8cc4a', '#7fa032', 0], [2.7, 0.21, '#1f62c8', '#e0ecf4', 0], [3.75, 0.17, '#b8dcff', '#e0a8f2', 0]] }
    };
    const SYS = [{ n: 'ORVANDE', a: 3.67, c: [1.0, 0.5, 0.36] }, { n: 'HÉLIA', a: 1.57, c: [1.0, 0.86, 0.6] }, { n: 'KESSIR', a: 5.76, c: [0.55, 0.72, 1.0] }].map((o) => Object.assign(o, { pl: PLA[o.n], p: [Hs.cx + Math.cos(o.a + azH) * 9, 1.5, Hs.cy + Math.sin(o.a + azH) * 9], el: document.getElementById('gx-sys-' + o.n.normalize('NFD').replace(/[^A-Z]/g, '').toLowerCase()) }));
    // Espace ↔ Galaxie (D728) : les deux vues ont la même disposition des trois systèmes, tournée de RHO et à l'échelle KD (1 unité ici = KD unités dans l'Espace)
    const RHO = 1.57 + azH + Math.PI / 3, KD = MOB ? 148 : 146;
    const HK = 'fondation-vue:';
    const sendVue = (o) => { o.t = Date.now(); const v = JSON.stringify(o); window.__fondationVue = v; try { sessionStorage.setItem(HK, v); } catch (e) {} try { localStorage.setItem(HK, v); } catch (e) {} try { window.name = HK + v; } catch (e) {} };
    const takeVue = (k) => { let v = window.__fondationVue || null; if (!v) { try { v = sessionStorage.getItem(HK); } catch (e) {} } if (!v) { try { v = localStorage.getItem(HK); } catch (e) {} }
      if (!v && typeof window.name === 'string' && window.name.indexOf(HK) === 0) v = window.name.slice(HK.length);
      let o = null; try { o = v ? JSON.parse(v) : null; } catch (e) {} if (!o || o.k !== k || !(Date.now() - o.t < 10000)) return null;
      try { sessionStorage.removeItem(HK); } catch (e) {} try { localStorage.removeItem(HK); } catch (e) {} try { window.name = ''; } catch (e) {} window.__fondationVue = null; return o; };
    // en sortant de l'Espace, l'arrivée part du système qu'on regardait, au plan exact où l'Espace s'est arrêté (#de=kessir pour l'essayer)
    let INTRO0 = INTRO;
    { const m = /de=([a-z]+)(?:,(-?[0-9.]+),([0-9.]+),([0-9.]+))?/.exec(location.hash || ''), V = takeVue('versGalaxie') || (m && m[2] ? { sys: m[1], az: +m[2], el: +m[3], dist: +m[4] } : null); const id = V ? V.sys : (m ? m[1] : null);
      const o = id && SYS.find((x) => x.n.normalize('NFD').replace(/[^A-Z]/g, '').toLowerCase() === id);
      if (o) { const az = V ? V.az - RHO : REST.az - 1.2; INTRO0 = { tx: o.p[0], tz: o.p[2], dist: V ? Math.max(6, V.dist) : 30, el: V ? V.el : 0.92, az: REST.az + Math.atan2(Math.sin(az - REST.az), Math.cos(az - REST.az)) }; } }
    const user = { az: 0, el: 0, zoom: 1, vaz: 0 }, userT = { az: 0, el: 0, zoom: 1 };
    let cam = null;
    const camera = (st) => {
      const e = [st.tx + st.dist * Math.cos(st.el) * Math.sin(st.az), st.dist * Math.sin(st.el), st.tz + st.dist * Math.cos(st.el) * Math.cos(st.az)];
      const c = [st.tx, 0, st.tz]; const z = nrm(sub(e, c)), x = nrm(cross([0, 1, 0], z)), y = cross(z, x);
      const V = new Float32Array([x[0], y[0], z[0], 0, x[1], y[1], z[1], 0, x[2], y[2], z[2], 0, -dot(x, e), -dot(y, e), -dot(z, e), 1]);
      const n = Math.max(2, st.dist * 0.02), f = 9000, t = 1 / tanY;
      const P = new Float32Array([t / ASP, 0, 0, 0, 0, t, 0, 0, -SHX, -SHY, (f + n) / (n - f), -1, 0, 0, 2 * f * n / (n - f), 0]);
      return { e, F: [-z[0], -z[1], -z[2]], R: x, U: y, VP: mul(P, V), py: t };
    };
    const proj = (p) => { const M = cam.VP; const x = M[0] * p[0] + M[4] * p[1] + M[8] * p[2] + M[12], y = M[1] * p[0] + M[5] * p[1] + M[9] * p[2] + M[13], w = M[3] * p[0] + M[7] * p[1] + M[11] * p[2] + M[15]; return { x: (x / w + 1) / 2 * W, y: (1 - y / w) / 2 * HH, w, ok: w > 0 }; };
    const pick = (mx, my) => {
      const nx = mx / W * 2 - 1 - SHX, ny = 1 - my / HH * 2 - SHY;
      const d = [0, 1, 2].map((i) => cam.F[i] + cam.R[i] * nx * tanX + cam.U[i] * ny * tanY);
      if (d[1] >= -1e-4) return null; const t = -cam.e[1] / d[1]; return [cam.e[0] + d[0] * t, cam.e[2] + d[2] * t];
    };

    // ---------- interface par-dessus ----------
    const tip = document.getElementById('gx-tip'), tipN = document.getElementById('gx-tip-n'), tipF = document.getElementById('gx-tip-f');
    const call = document.getElementById('gx-call'), lead = document.getElementById('gx-lead');
    const grain = document.getElementById('gx-grain');
    { const g = document.createElement('canvas'); g.width = g.height = 160; const c = g.getContext('2d'); const im = c.createImageData(160, 160); for (let i = 0; i < im.data.length; i += 4) { const v = Math.random() * 255; im.data[i] = im.data[i + 1] = im.data[i + 2] = v; im.data[i + 3] = 255; } c.putImageData(im, 0, 0); grain.style.backgroundImage = 'url(' + g.toDataURL() + ')'; }
    let hov = null, mouse = null, down = null, last = null;
    const loc = (e) => { const rc = root.getBoundingClientRect(); return [(e.clientX - rc.left) * W / rc.width, (e.clientY - rc.top) * HH / rc.height]; };
    const free = (e) => !(e.target.closest && e.target.closest('header,nav,a,button,aside,#gx-bar'));
    const onDown = (e) => { if (!free(e)) return; down = loc(e); last = down; user.vaz = 0; root.setPointerCapture && root.setPointerCapture(e.pointerId); };
    const onMove = (e) => {
      const p = loc(e); mouse = p;
    };
    const onUp = (e) => { const p = loc(e); const d = down; down = null; if (!d) return; if (Math.hypot(p[0] - d[0], p[1] - d[1]) < 8) { const g = cam && pick(p[0], p[1]); const s2 = g && self.hit(g[0], g[1]); if (s2 === Hs && phase === 'rest') retour(); else if (MOB) mouse = p; } };
    const onLeave = () => { mouse = null; };
    const onWheel = (e) => { if (!free(e)) return; e.preventDefault(); if (phase !== 'rest') return; if (e.deltaY < 0 && userT.zoom <= 0.47) { retour(); return; } userT.zoom = Math.max(0.46, Math.min(1, userT.zoom * Math.exp(e.deltaY * 0.0011))); }; // pas plus loin que la vue d'ensemble
    const onKey = (e) => { if (e.key === 'Escape' && phase === 'rest') retour(); };
    root.addEventListener('pointerdown', onDown); root.addEventListener('pointermove', onMove); root.addEventListener('pointerup', onUp); root.addEventListener('pointerleave', onLeave);
    root.addEventListener('wheel', onWheel, { passive: false }); window.addEventListener('keydown', onKey);
    const btn = document.getElementById('gx-back'); const onBtn = (e) => { e.preventDefault(); if (phase === 'rest') retour(); }; btn.addEventListener('click', onBtn);
    this.off = () => { root.removeEventListener('pointerdown', onDown); root.removeEventListener('pointermove', onMove); root.removeEventListener('pointerup', onUp); root.removeEventListener('pointerleave', onLeave); root.removeEventListener('wheel', onWheel); window.removeEventListener('keydown', onKey); btn.removeEventListener('click', onBtn); };

    // ---------- mise en scène : on recule depuis Hélia jusqu'à la galaxie entière, et on y replonge au retour ----------
    let ready = false, waited = false, phase = 'intro', t0 = performance.now(), tPhase = t0, fromSt = null;
    const ease = (x) => x < 0.5 ? 4 * x * x * x : 1 - Math.pow(-2 * x + 2, 3) / 2;
    const lerp = (a, b, k) => a + (b - a) * k;
    const mix = (A, B, k) => ({ tx: lerp(A.tx, B.tx, k), tz: lerp(A.tz, B.tz, k), dist: Math.exp(lerp(Math.log(A.dist), Math.log(B.dist), k)), el: lerp(A.el, B.el, k), az: lerp(A.az, B.az, k) });
    const retour = () => { phase = 'retour'; tPhase = performance.now(); fromSt = Object.assign({}, curSt); tip.style.display = 'none'; hov = null; };
    const FIN = /fin/.test(location.hash || '') || root.dataset.fin === '1', INTRO_D = RM || FIN || LOW ? 0 : 6800, BACK_D = 2300;
    let lastKey = '', sentEsp = false; // au bout du retour sur Hélia, on ouvre la vue Espace (si elle n'ouvre pas, la Galaxie rejoue son arrivée)
    let curSt = Object.assign({}, INTRO0), fade = 0, scan = -100, callA = INTRO_D ? 0 : 1, lastT = performance.now(), acc = 0, nF = 0, checked = false; const dts = [];

    const frame = (now) => {
      if (self.dead) return; self.raf = requestAnimationFrame(frame);
      if (!ready) {
        // le pilote compile pendant la fabrication des étoiles et de la brume ; le signal « fini » de Chrome arrive tard (≈ 1 s), on n'attend donc pas plus d'une image
        if (!progsReady() && !waited) { waited = true; gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.clearColor(0, 0, 0, 1); gl.clear(gl.COLOR_BUFFER_BIT); return; }
        try { progsFinish(); } catch (e) { cancelAnimationFrame(self.raf); const el = document.getElementById('gx-nogl'); el.style.display = 'flex'; el.lastChild.textContent = String(e && e.message || e).slice(0, 300); return; }
        ready = true; mk('pret'); t0 = tPhase = lastT = now; askLabels();
      } if (!PM.img1) mk('img1'); else if (!PM.img2) mk('img2'); else if (!PM.img3) mk('img3');
      const lastT0 = lastT, dt = Math.min(0.05, (now - lastT) / 1000); lastT = now; const still = RM || LOW; const T = still ? 0 : (now - t0) / 1000;
      if (!checked) { const raw = (now - lastT0) / 1000; if (!document.hidden && raw < 0.25) { nF++; if (nF > 20) dts.push(raw); } if (nF === 110) { checked = true; dts.sort((a, b) => a - b); acc = dts[dts.length >> 1]; if (acc > 0.03 && scale > 0.7) { scale = 0.7; setSize(); mkAll(); } if (acc > 0.05) LOW = true; } }
      // dérive lente de la caméra (comme un plan-séquence), sauf si « moins de mouvement »
      const k = 1 - Math.exp(-dt * 5);
      if (!down) { userT.az += user.vaz; user.vaz *= Math.pow(0.04, dt); }
      user.az = lerp(user.az, userT.az, k); user.el = lerp(user.el, userT.el, k); user.zoom = lerp(user.zoom, userT.zoom, k * 0.8);
      const par = [0, 0]; // pas de changement d'angle par le joueur
      const drift = still ? [0, 0] : [0.11 * Math.sin(T * 2 * Math.PI / 80), 0.035 * Math.sin(T * 2 * Math.PI / 57 + 1)];
      const rest = { tx: REST.tx, tz: REST.tz, dist: REST.dist * user.zoom, el: REST.el + user.el + drift[1] + par[1], az: REST.az + user.az + drift[0] - par[0] };
      if (phase === 'intro') {
        const PF = /p=([0-9.]+)/.exec(location.hash || ''); if (PF) tPhase = now - (+PF[1]) * INTRO_D;
        const p = INTRO_D ? Math.min(PF ? 0.999 : 1, (now - tPhase) / INTRO_D) : 1; const e = ease(p);
        curSt = mix(INTRO0, rest, e); fade = Math.min(1, (now - tPhase) / (INTRO0 === INTRO ? 350 : 220)); if (still || !INTRO_D) fade = 1;
        scan = !INTRO_D ? 2000 : lerp(-100, 1600, Math.max(0, Math.min(1, ((now - tPhase) / INTRO_D - 0.12) / 0.62)));
        if (p >= 1) { phase = 'rest'; }
      } else if (phase === 'rest') { curSt = rest; scan = 2000; fade = 1; }
      else if (phase === 'retour') {
        const p = Math.min(1, (now - tPhase) / BACK_D); const e = p * p * p;
        curSt = mix(fromSt, Object.assign({}, INTRO, { az: fromSt.az - 0.4 }), e); fade = 1 - Math.max(0, (p - 0.85) / 0.15);
        if (p >= 1) { phase = 'noir'; tPhase = now; }
      } else if (phase === 'noir') { fade = 0; if (!sentEsp) { sentEsp = true; sendVue({ k: 'versEspace', az: curSt.az + RHO, el: curSt.el, dist: curSt.dist * KD }); const ae = document.getElementById('gx-esp'); if (ae) ae.click(); } if (now - tPhase > 1100) { sentEsp = false; INTRO0 = INTRO; phase = 'intro'; tPhase = now; user.az = userT.az = 0; user.el = userT.el = 0; user.zoom = userT.zoom = 1; } }
      cam = camera(curSt);

      // survol
      let nh = null;
      if (mouse && phase === 'rest' && !down) { const g = pick(mouse[0], mouse[1]); if (g) nh = self.hit(g[0], g[1]); }
      hov = nh; root.style.cursor = (hov === Hs ? 'pointer' : 'default');
      if (hov) { tipN.textContent = hov.name; tipF.textContent = self.F[hov.f].f; tipF.style.color = self.F[hov.f].h; tip.style.borderLeftColor = self.F[hov.f].h; tip.style.display = 'flex'; tip.style.transform = 'translate(' + Math.round(Math.max(8, Math.min(W - (MOB ? 250 : 300), mouse[0] + 18))) + 'px,' + Math.round(Math.min(HH - 80, mouse[1] + 16)) + 'px)'; }
      else tip.style.display = 'none';

      if (still) { const key = [curSt.tx, curSt.tz, curSt.dist, curSt.el, curSt.az, fade, scan, hov ? hov.id : '', labV, cv.width, phase].join('|'); if (key === lastKey && (callA > 0.99 || callA < 0.01)) return; lastKey = key; }
      // ---------- rendu ----------
      gl.bindFramebuffer(gl.FRAMEBUFFER, RT.sc.f); gl.viewport(0, 0, cv.width, cv.height); gl.disable(gl.DEPTH_TEST);
      gl.disable(gl.BLEND); gl.useProgram(P_BG.p); gl.bindVertexArray(vBg);
      gl.uniform3fv(P_BG.u.uF, cam.F); gl.uniform3fv(P_BG.u.uR, cam.R); gl.uniform3fv(P_BG.u.uU, cam.U); gl.uniform2f(P_BG.u.uTan, tanX, tanY); gl.uniform2f(P_BG.u.uShift, SHX, SHY);
      gl.uniform1f(P_BG.u.uT, T); gl.uniform1f(P_BG.u.uFade, fade);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
      const plane = (mode, y) => {
        gl.useProgram(P_PL.p); gl.bindVertexArray(vPl); const u = P_PL.u;
        gl.uniformMatrix4fv(u.uVP, false, cam.VP); gl.uniform1f(u.uY, y); gl.uniform1f(u.uMode, mode);
        gl.uniform1f(u.uT, T); gl.uniform1f(u.uFT, T + 40); gl.uniform1f(u.uScan, scan); gl.uniform1f(u.uRM, still ? 1 : 0); gl.uniform1f(u.uFade, fade); gl.uniform1f(u.uHolo, .95);
        gl.uniform2f(u.uH, Hs.cx, Hs.cy); gl.uniform2i(u.uHov, hov ? hov.i : -1, hov ? hov.ri : -1);
        gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, tMask); gl.uniform1i(u.uMask, 0);
        gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, tLab); gl.uniform1i(u.uLab, 1);
        gl.activeTexture(gl.TEXTURE2); gl.bindTexture(gl.TEXTURE_2D, tSec); gl.uniform1i(u.uSec, 2);
        gl.activeTexture(gl.TEXTURE3); gl.bindTexture(gl.TEXTURE_2D, tTint); gl.uniform1i(u.uTint, 3);
        gl.uniform3fv(u.uCol, COL); gl.uniform1fv(u.uFA, FA); gl.uniform1fv(u.uRB, self.RB); gl.uniform1fv(u.uNS, self.NS); gl.uniform1fv(u.uOFF, self.OFF); gl.uniform1fv(u.uLA, LA); gl.uniform1fv(u.uLR, LR); gl.uniform3fv(u.uLC, LC);
        gl.drawArrays(gl.TRIANGLES, 0, 6);
      };
      plane(1, -36); plane(2, -15);
      plane(0, 0);
      gl.blendFunc(gl.ONE, gl.ONE);
      gl.useProgram(P_PT.p); gl.bindVertexArray(vPt);
      gl.uniformMatrix4fv(P_PT.u.uVP, false, cam.VP); gl.uniform1f(P_PT.u.uPx, cam.py * HH * scale / 2); gl.uniform1f(P_PT.u.uT, T); gl.uniform1f(P_PT.u.uFade, fade); gl.uniform1f(P_PT.u.uRM, RM ? 1 : 0);
      gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, tMask); gl.uniform1i(P_PT.u.uMask, 0);
      gl.drawArrays(gl.POINTS, 0, nPts);
      gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA); plane(3, 17); plane(4, 38);
      const hpc = proj([Hs.cx, 1.5, Hs.cy]); const closeP = Math.max(0, Math.min(1, (300 - curSt.dist) / 180));
      const PV = PLAN && phase === 'intro' && INTRO0 === INTRO;
      if (PV && hpc.ok && closeP > 0.01) {
        gl.blendFunc(gl.ONE, gl.ONE); gl.useProgram(P_OR.p); gl.bindVertexArray(vOr); gl.uniformMatrix4fv(P_OR.u.uVP, false, cam.VP);
        const ring = (o, r, k) => { gl.uniform4f(P_OR.u.uO, o.p[0], o.p[1], o.p[2], r); gl.uniform3f(P_OR.u.uCo, o.c[0] * k * fade * closeP, o.c[1] * k * fade * closeP, o.c[2] * k * fade * closeP); gl.drawArrays(gl.LINE_LOOP, 0, 128); };
        SYS.forEach((o) => { o.pl.p.forEach((P) => ring(o, P[0], 0.16));
          if (o.pl.belt) for (let i = 0; i < 5; i++) ring(o, o.pl.belt + i * 0.05, 0.07);
          if (o.pl.dust) for (let i = 0; i < 9; i++) ring(o, 0.45 + i * 0.2, 0.045); });
      }
      // halos : noyau, étoile d'Hélia, faisceau de repère
      gl.blendFunc(gl.ONE, gl.ONE); gl.useProgram(P_SP.p); gl.bindVertexArray(vSp); gl.uniform2f(P_SP.u.uV, W, HH);
      const spr = (k, c, sx, sy, a, col) => { gl.uniform1i(P_SP.u.uK, k); gl.uniform2f(P_SP.u.uC, c.x * scale, c.y * scale); gl.uniform2f(P_SP.u.uS, sx * scale, sy * scale); gl.uniform1f(P_SP.u.uA, a); gl.uniform3f(P_SP.u.uCo, col[0] * fade, col[1] * fade, col[2] * fade); gl.drawArrays(gl.TRIANGLES, 0, 6); };
      gl.uniform2f(P_SP.u.uV, W * scale, HH * scale);
      const pxu = (p) => cam.py * HH / 2 / p.w;
      const c0 = proj([0, 0, 0]);
      if (c0.ok) { const R = 210 * pxu(c0); spr(0, c0, R, R, 0, [0.09, 0.07, 0.05]); spr(1, c0, Math.min(1500, R * 4.2), Math.max(6, R * 0.08), 0, [0.08, 0.06, 0.04]); }
      const hp = proj([Hs.cx, 1.5, Hs.cy]);
      if (hp.ok) {
        const R = Math.max(18, Math.min(90, 26 * pxu(hp)));
        const close = Math.max(0, Math.min(1, (300 - curSt.dist) / 180));
        spr(0, hp, R, R, 0, [0.75 * (1 - close * 0.7), 0.65 * (1 - close * 0.7), 0.47 * (1 - close * 0.7)]); spr(1, hp, Math.max(140, R * 8), Math.max(3, R * 0.12), 0, [0.3, 0.65, 0.9]);
        SYS.forEach((o) => { const q = proj(o.p); if (!q.ok) { o.el.style.opacity = '0'; return; } const rs = Math.max(5, Math.min(60, 2.6 * pxu(q))) * (PLAN ? o.pl.st * 0.62 : 1);
          spr(0, q, rs, rs, 0, o.c); spr(1, q, rs * 5, Math.max(2, rs * 0.1), 0, o.c.map((v) => v * 0.35));
          if (PV && close > 0.01) {
            gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
            o.pl.p.forEach((P, j) => { const an = T * 0.16 / Math.pow(P[0], 1.5) + j * 2.1 + o.a * 3;
              const pp = proj([o.p[0] + Math.cos(an) * P[0], o.p[1], o.p[2] + Math.sin(an) * P[0]]); if (!pp.ok) return;
              const pr = Math.max(3, Math.min(56, P[1] * 1.7 * pxu(pp))); const k2 = close * fade; const c2 = hx(P[3]);
              gl.uniform3f(P_SP.u.uC2, c2[0] * k2, c2[1] * k2, c2[2] * k2); gl.uniform1f(P_SP.u.uB, P[4]); gl.uniform1f(P_SP.u.uSd, j * 7.3 + o.a * 5);
              spr(4, pp, pr, pr, Math.atan2(q.y - pp.y, q.x - pp.x), hx(P[2]).map((v) => v * close)); });
            gl.blendFunc(gl.ONE, gl.ONE);
          }
          o.el.style.opacity = (close * fade).toFixed(3); o.el.style.transform = 'translate(' + Math.round(q.x - 60) + 'px,' + Math.round(q.y + rs * (PLAN ? 0.4 : 0.6) + (PLAN ? 30 : 6)) + 'px)'; });
        const tp = proj([Hs.cx, 95, Hs.cy]);
        if (tp.ok) { const dx = tp.x - hp.x, dy = tp.y - hp.y, L = Math.hypot(dx, dy); const mid = { x: (hp.x + tp.x) / 2, y: (hp.y + tp.y) / 2 }; spr(2, mid, 16, L / 2, Math.atan2(-dx, dy), [0.5, 0.9, 1.2]);
          spr(3, hp, R * 0.9, R * 0.9 * Math.abs(Math.sin(curSt.el)), 0, [0.25, 0.7, 1.0]);
          // étiquette d'Hélia, accrochée au sommet du faisceau
          callA = lerp(callA, phase === 'rest' || (phase === 'intro' && (now - tPhase) > INTRO_D * 0.72) ? 1 : 0, 1 - Math.exp(-dt * 4));
          call.style.opacity = callA.toFixed(3); lead.style.opacity = callA.toFixed(3);
          const bx = Math.min(W - 150, tp.x + 26), by = tp.y - 30; call.style.transform = 'translate(' + Math.round(bx) + 'px,' + Math.round(by) + 'px)';
          lead.setAttribute('d', 'M' + tp.x.toFixed(1) + ' ' + tp.y.toFixed(1) + 'L' + (bx - 2).toFixed(1) + ' ' + (by + 21).toFixed(1));
        }
      }
      // éclat : on garde ce qui brille, on le diffuse sur six niveaux, puis on recompose avec une courbe douce
      gl.disable(gl.BLEND); gl.bindVertexArray(vBg); gl.useProgram(P_DN.p);
      let src = RT.sc;
      RT.lv.forEach((L, i) => { gl.bindFramebuffer(gl.FRAMEBUFFER, L.f); gl.viewport(0, 0, L.w, L.h);
        gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, src.t); gl.uniform1i(P_DN.u.uS, 0);
        gl.uniform2f(P_DN.u.uTx, 1 / src.w, 1 / src.h); gl.uniform1f(P_DN.u.uThr, i === 0 ? 0.9 : 0); gl.drawArrays(gl.TRIANGLES, 0, 3); src = L; });
      gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE); gl.useProgram(P_UP.p);
      for (let i = RT.lv.length - 1; i > 0; i--) { const S2 = RT.lv[i], D2 = RT.lv[i - 1]; gl.bindFramebuffer(gl.FRAMEBUFFER, D2.f); gl.viewport(0, 0, D2.w, D2.h);
        gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, S2.t); gl.uniform1i(P_UP.u.uS, 0); gl.uniform2f(P_UP.u.uTx, 1 / S2.w, 1 / S2.h); gl.uniform1f(P_UP.u.uK, 1); gl.drawArrays(gl.TRIANGLES, 0, 3); }
      gl.disable(gl.BLEND); gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.viewport(0, 0, cv.width, cv.height); gl.useProgram(P_CO.p);
      gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, RT.sc.t); gl.uniform1i(P_CO.u.uS, 0);
      gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, RT.lv[0].t); gl.uniform1i(P_CO.u.uB, 1); gl.uniform1f(P_CO.u.uBI, 0.6);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    };
    this.raf = requestAnimationFrame(frame);
  }
}

  return Component;
})();

/** Le DOM des planches, sans le cadre du jeu ; __W__ et __H__ : la taille de l'écran. */
export const DOM_ESPACE = {"pc":"<canvas id=\"es-cv\" width=\"__W__\" height=\"__H__\" style=\"position:absolute;left:0;top:0;width:__W__px;height:__H__px;display:block;z-index:0\"></canvas>\n<span aria-hidden=\"true\" style=\"position:absolute;inset:0;z-index:1;pointer-events:none;background:linear-gradient(180deg,rgba(1,3,9,.55),transparent 90px),radial-gradient(ellipse 78% 72% at 52% 54%,transparent 55%,rgba(1,3,9,.7) 100%)\"></span>\n<span id=\"es-grain\" aria-hidden=\"true\" style=\"position:absolute;inset:0;z-index:1;pointer-events:none;opacity:.04;mix-blend-mode:screen;animation:esg .9s steps(6) infinite\"></span>\n<svg aria-hidden=\"true\" width=\"__W__\" height=\"__H__\" style=\"position:absolute;left:0;top:0;z-index:3;pointer-events:none;overflow:visible\">\n<path id=\"es-mk-aliare\" d=\"\" stroke=\"#e0803a\" stroke-width=\"1\" fill=\"none\" style=\"opacity:0\"/><path id=\"es-mk-teide\" d=\"\" stroke=\"#43d1ff\" stroke-width=\"1\" fill=\"none\" style=\"opacity:0\"/><path id=\"es-mk-celean\" d=\"\" stroke=\"#7f9bb0\" stroke-width=\"1\" fill=\"none\" style=\"opacity:0\"/><path id=\"es-mk-veyra\" d=\"\" stroke=\"#e6d3c0\" stroke-width=\"1\" fill=\"none\" style=\"opacity:0\"/><path id=\"es-mk-jademe\" d=\"\" stroke=\"#5fbf6a\" stroke-width=\"1\" fill=\"none\" style=\"opacity:0\"/><path id=\"es-mk-ossane\" d=\"\" stroke=\"#b48ad6\" stroke-width=\"1\" fill=\"none\" style=\"opacity:0\"/><path id=\"es-mk-meride\" d=\"\" stroke=\"#c9d34a\" stroke-width=\"1\" fill=\"none\" style=\"opacity:0\"/><path id=\"es-mk-naesepe\" d=\"\" stroke=\"#3fd6c8\" stroke-width=\"1\" fill=\"none\" style=\"opacity:0\"/><path id=\"es-mk-thalys\" d=\"\" stroke=\"#d7b8ff\" stroke-width=\"1\" fill=\"none\" style=\"opacity:0\"/>\n<circle id=\"es-sc\" cx=\"-99\" cy=\"-99\" r=\"10\" fill=\"none\" stroke=\"#43d1ff\" stroke-width=\"1.4\" stroke-dasharray=\"4 6\" style=\"opacity:0\"/><path id=\"es-tk\" d=\"\" stroke=\"rgba(255,255,255,.8)\" stroke-width=\"1\" fill=\"none\" style=\"opacity:0\"/>\n<path id=\"es-ld\" d=\"\" stroke=\"rgba(200,230,255,.35)\" stroke-width=\"1\" fill=\"none\" style=\"opacity:0\"/><rect id=\"es-ldd\" x=\"-99\" y=\"-99\" width=\"4\" height=\"4\" fill=\"rgba(200,230,255,.7)\" style=\"opacity:0\"/>\n</svg>\n<div id=\"es-lb-aliare\" aria-hidden=\"true\" style=\"position:absolute;left:0;top:0;z-index:4;opacity:0;pointer-events:none;display:flex;flex-direction:column;justify-content:center;height:34px;padding:0 8px;background:rgba(2,8,18,.72);border-left:2px solid #e0803a;white-space:nowrap\"><b style=\"font:700 14px/1 Rajdhani,sans-serif;color:#e0803a\">ALIARE</b><span style=\"margin-top:3px;font:11px/1 'Share Tech Mono',monospace;color:rgba(160,190,220,.85)\">COLONISÉE</span></div><div id=\"es-lb-teide\" aria-hidden=\"true\" style=\"position:absolute;left:0;top:0;z-index:4;opacity:0;pointer-events:none;display:flex;flex-direction:column;justify-content:center;height:34px;padding:0 8px;background:rgba(2,8,18,.72);border-left:2px solid #43d1ff;white-space:nowrap\"><b style=\"font:700 14px/1 Rajdhani,sans-serif;color:#43d1ff\">TEIDE</b><span style=\"margin-top:3px;font:11px/1 'Share Tech Mono',monospace;color:rgba(160,190,220,.85)\">MA PLANÈTE</span></div><div id=\"es-lb-celean\" aria-hidden=\"true\" style=\"position:absolute;left:0;top:0;z-index:4;opacity:0;pointer-events:none;display:flex;flex-direction:column;justify-content:center;height:34px;padding:0 8px;background:rgba(2,8,18,.72);border-left:2px solid #7f9bb0;white-space:nowrap\"><b style=\"font:700 14px/1 Rajdhani,sans-serif;color:#7f9bb0\">CELEAN</b><span style=\"margin-top:3px;font:11px/1 'Share Tech Mono',monospace;color:rgba(160,190,220,.85)\">NON COLONISÉE</span></div><div id=\"es-lb-veyra\" aria-hidden=\"true\" style=\"position:absolute;left:0;top:0;z-index:4;opacity:0;pointer-events:none;display:flex;flex-direction:column;justify-content:center;height:34px;padding:0 8px;background:rgba(2,8,18,.72);border-left:2px solid #e6d3c0;white-space:nowrap\"><b style=\"font:700 14px/1 Rajdhani,sans-serif;color:#e6d3c0\">VEYRA</b><span style=\"margin-top:3px;font:11px/1 'Share Tech Mono',monospace;color:rgba(160,190,220,.85)\">HORS DE PORTÉE</span></div><div id=\"es-lb-jademe\" aria-hidden=\"true\" style=\"position:absolute;left:0;top:0;z-index:4;opacity:0;pointer-events:none;display:flex;flex-direction:column;justify-content:center;height:34px;padding:0 8px;background:rgba(2,8,18,.72);border-left:2px solid #5fbf6a;white-space:nowrap\"><b style=\"font:700 14px/1 Rajdhani,sans-serif;color:#5fbf6a\">JADEME</b><span style=\"margin-top:3px;font:11px/1 'Share Tech Mono',monospace;color:rgba(160,190,220,.85)\">HORS DE PORTÉE</span></div><div id=\"es-lb-ossane\" aria-hidden=\"true\" style=\"position:absolute;left:0;top:0;z-index:4;opacity:0;pointer-events:none;display:flex;flex-direction:column;justify-content:center;height:34px;padding:0 8px;background:rgba(2,8,18,.72);border-left:2px solid #b48ad6;white-space:nowrap\"><b style=\"font:700 14px/1 Rajdhani,sans-serif;color:#b48ad6\">OSSANE</b><span style=\"margin-top:3px;font:11px/1 'Share Tech Mono',monospace;color:rgba(160,190,220,.85)\">HORS DE PORTÉE</span></div><div id=\"es-lb-meride\" aria-hidden=\"true\" style=\"position:absolute;left:0;top:0;z-index:4;opacity:0;pointer-events:none;display:flex;flex-direction:column;justify-content:center;height:34px;padding:0 8px;background:rgba(2,8,18,.72);border-left:2px solid #c9d34a;white-space:nowrap\"><b style=\"font:700 14px/1 Rajdhani,sans-serif;color:#c9d34a\">MÉRIDE</b><span style=\"margin-top:3px;font:11px/1 'Share Tech Mono',monospace;color:rgba(160,190,220,.85)\">HORS DE PORTÉE</span></div><div id=\"es-lb-naesepe\" aria-hidden=\"true\" style=\"position:absolute;left:0;top:0;z-index:4;opacity:0;pointer-events:none;display:flex;flex-direction:column;justify-content:center;height:34px;padding:0 8px;background:rgba(2,8,18,.72);border-left:2px solid #3fd6c8;white-space:nowrap\"><b style=\"font:700 14px/1 Rajdhani,sans-serif;color:#3fd6c8\">NAESEPE</b><span style=\"margin-top:3px;font:11px/1 'Share Tech Mono',monospace;color:rgba(160,190,220,.85)\">HORS DE PORTÉE</span></div><div id=\"es-lb-thalys\" aria-hidden=\"true\" style=\"position:absolute;left:0;top:0;z-index:4;opacity:0;pointer-events:none;display:flex;flex-direction:column;justify-content:center;height:34px;padding:0 8px;background:rgba(2,8,18,.72);border-left:2px solid #d7b8ff;white-space:nowrap\"><b style=\"font:700 14px/1 Rajdhani,sans-serif;color:#d7b8ff\">THALYS</b><span style=\"margin-top:3px;font:11px/1 'Share Tech Mono',monospace;color:rgba(160,190,220,.85)\">HORS DE PORTÉE</span></div>\n<div id=\"es-sl-orvande\" class=\"es-sl\" role=\"button\" tabindex=\"0\" aria-label=\"Aller au système ORVANDE\" style=\"position:absolute;left:0;top:0;z-index:4;opacity:0;pointer-events:none;display:flex;flex-direction:column;justify-content:center;height:32px;padding:0 8px;background:rgba(2,8,18,.66);border-left:2px solid #ff6a4a;white-space:nowrap;cursor:pointer\"><b style=\"font:700 13px/1 Rajdhani,sans-serif;color:#e8f3ff\">ORVANDE</b><span style=\"margin-top:3px;font:11px/1 'Share Tech Mono',monospace;color:rgba(160,190,220,.85)\">SYSTÈME · 3 PLANÈTES</span></div><div id=\"es-sl-helia\" class=\"es-sl\" role=\"button\" tabindex=\"0\" aria-label=\"Aller au système HÉLIA\" style=\"position:absolute;left:0;top:0;z-index:4;opacity:0;pointer-events:none;display:flex;flex-direction:column;justify-content:center;height:32px;padding:0 8px;background:rgba(2,8,18,.66);border-left:2px solid #ffb547;white-space:nowrap;cursor:pointer\"><b style=\"font:700 13px/1 Rajdhani,sans-serif;color:#e8f3ff\">HÉLIA</b><span style=\"margin-top:3px;font:11px/1 'Share Tech Mono',monospace;color:rgba(160,190,220,.85)\">SYSTÈME · 3 PLANÈTES</span></div><div id=\"es-sl-kessir\" class=\"es-sl\" role=\"button\" tabindex=\"0\" aria-label=\"Aller au système KESSIR\" style=\"position:absolute;left:0;top:0;z-index:4;opacity:0;pointer-events:none;display:flex;flex-direction:column;justify-content:center;height:32px;padding:0 8px;background:rgba(2,8,18,.66);border-left:2px solid #8fc4ff;white-space:nowrap;cursor:pointer\"><b style=\"font:700 13px/1 Rajdhani,sans-serif;color:#e8f3ff\">KESSIR</b><span style=\"margin-top:3px;font:11px/1 'Share Tech Mono',monospace;color:rgba(160,190,220,.85)\">SYSTÈME · 3 PLANÈTES</span></div>\n<div id=\"es-bar\" title=\"Glisser pour tourner autour du système · molette pour zoomer (au-delà : vue Galaxie) · double-clic sur une planète pour la suivre\" style=\"position:absolute;left:164px;top:72px;z-index:6;display:flex;align-items:center;gap:2px;height:36px;padding:0 4px;background:rgba(4,10,22,.62);backdrop-filter:blur(10px);border:1px solid rgba(120,190,255,.12)\"><button id=\"es-recadrer\" style=\"height:30px;display:flex;align-items:center;padding:0 7px;background:transparent;border:0;color:#8fb0d3;font:600 11px Rajdhani,sans-serif;letter-spacing:1.5px;text-transform:uppercase;cursor:pointer\">Recadrer</button><span aria-hidden=\"true\" style=\"width:1px;height:18px;margin:0 6px 0 4px;background:rgba(120,190,255,.15)\"></span><span style=\"font:700 13px Rajdhani,sans-serif;letter-spacing:3px;color:#c9dbef;text-transform:uppercase;white-space:nowrap\">Secteur Hélia</span><span aria-hidden=\"true\" style=\"width:1px;height:18px;margin:0 8px;background:rgba(120,190,255,.15)\"></span><a id=\"es-gal\" href=\"Galaxie.dc.html\" title=\"Vue Galaxie (ou molette au-delà du dézoom maximal)\" style=\"height:30px;display:flex;align-items:center;padding:0 7px;background:transparent;border:0;color:#8fb0d3;font:600 11px Rajdhani,sans-serif;letter-spacing:1.5px;text-transform:uppercase;cursor:pointer;gap:6px;color:#43d1ff;text-decoration:none\"><svg width=\"11\" height=\"11\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.6\" aria-hidden=\"true\"><path d=\"M15 5l-7 7 7 7\"/></svg>Galaxie</a></div>\n<div id=\"es-tabs\" role=\"tablist\" aria-label=\"Systèmes du secteur Hélia\" style=\"position:absolute;left:164px;top:114px;z-index:6;display:flex;align-items:center;background:rgba(4,10,22,.62);backdrop-filter:blur(10px);border:1px solid rgba(120,190,255,.12)\"><button id=\"es-tab-orvande\" role=\"tab\" aria-selected=\"false\" title=\"Naine rouge · Veyra, Jademe, Ossane\" style=\"display:flex;align-items:center;gap:7px;height:30px;padding:0 11px;border:0;border-bottom:2px solid transparent;background:transparent;color:#9fb6d2;font:700 11px Rajdhani,sans-serif;letter-spacing:2px;cursor:pointer\"><span aria-hidden=\"true\" style=\"width:7px;height:7px;border-radius:50%;background:#ff6a4a;box-shadow:0 0 6px #ff6a4a\"></span>ORVANDE</button><button id=\"es-tab-helia\" role=\"tab\" aria-selected=\"true\" title=\"Étoile jaune · Teide, Aliare, Celean\" style=\"display:flex;align-items:center;gap:7px;height:30px;padding:0 11px;border:0;border-bottom:2px solid transparent;background:transparent;color:#9fb6d2;font:700 11px Rajdhani,sans-serif;letter-spacing:2px;cursor:pointer\"><span aria-hidden=\"true\" style=\"width:7px;height:7px;border-radius:50%;background:#ffb547;box-shadow:0 0 6px #ffb547\"></span>HÉLIA</button><button id=\"es-tab-kessir\" role=\"tab\" aria-selected=\"false\" title=\"Géante bleue · Méride, Naesepe, Thalys\" style=\"display:flex;align-items:center;gap:7px;height:30px;padding:0 11px;border:0;border-bottom:2px solid transparent;background:transparent;color:#9fb6d2;font:700 11px Rajdhani,sans-serif;letter-spacing:2px;cursor:pointer\"><span aria-hidden=\"true\" style=\"width:7px;height:7px;border-radius:50%;background:#8fc4ff;box-shadow:0 0 6px #8fc4ff\"></span>KESSIR</button></div>\n<aside id=\"es-card\" aria-label=\"Planète sélectionnée\" style=\"position:absolute;left:0;top:0;z-index:6;width:250px;display:none;flex-direction:column;gap:6px;padding:10px 12px;transform:translate(-600px,-600px);background:rgba(4,10,22,.66);backdrop-filter:blur(14px);border:1px solid rgba(120,190,255,.14);border-left:2px solid #43d1ff;box-shadow:0 12px 32px rgba(0,0,0,.45)\"><div style=\"display:flex;align-items:baseline;gap:8px\"><h2 id=\"es-c-name\" style=\"margin:0;font:700 20px Rajdhani,sans-serif;letter-spacing:4px\">TEIDE</h2><span id=\"es-c-tag\" style=\"font:600 11px Rajdhani,sans-serif;letter-spacing:2px;color:#43d1ff\">MA PLANÈTE</span></div><p id=\"es-c-ici\" style=\"margin:0;font:600 12px 'Exo 2',sans-serif;color:#43d1ff\">Avant-poste de Leonessa est ici</p><p id=\"es-c-info\" style=\"margin:0;font-size:12px;line-height:1.45;color:#a9bfd8\"></p><div id=\"es-c-rows\" style=\"display:flex;flex-wrap:wrap;gap:4px 12px;font-size:12px;color:#8fb0d3\"></div><div style=\"display:flex;gap:6px;margin-top:2px\"><button id=\"es-c-follow\" style=\"flex:1;height:32px;display:flex;align-items:center;justify-content:center;border:1px solid rgba(120,190,255,.18);background:transparent;color:#e8f3ff;font:700 11px Rajdhani,sans-serif;letter-spacing:2px;text-transform:uppercase;cursor:pointer\">Suivre</button><a id=\"es-c-go\" href=\"Planete.dc.html\" style=\"flex:1;height:32px;display:flex;align-items:center;justify-content:center;background:#43d1ff;border:1px solid #43d1ff;color:#03101c;font:700 11px Rajdhani,sans-serif;letter-spacing:2px;text-transform:uppercase;text-decoration:none\">Vue surface</a></div></aside>\n<div id=\"es-nogl\" style=\"position:absolute;inset:0;z-index:8;display:none;flex-direction:column;align-items:center;justify-content:center;gap:8px;background:#02060e\"><b style=\"font:700 20px Rajdhani,sans-serif;letter-spacing:.14em\">VUE ESPACE · WEBGL2 REQUIS</b><span class=\"m\" style=\"max-width:80%;font-size:12px;color:#8fb0d3\"></span></div>","mob":"<canvas id=\"es-cv\" width=\"__W__\" height=\"__H__\" style=\"position:absolute;left:0;top:0;width:__W__px;height:__H__px;display:block;z-index:0\"></canvas>\n<span aria-hidden=\"true\" style=\"position:absolute;inset:0;z-index:1;pointer-events:none;background:linear-gradient(180deg,rgba(1,3,9,.55),transparent 90px),radial-gradient(ellipse 78% 72% at 50% 50%,transparent 55%,rgba(1,3,9,.7) 100%)\"></span>\n<span id=\"es-grain\" aria-hidden=\"true\" style=\"position:absolute;inset:0;z-index:1;pointer-events:none;opacity:.04;mix-blend-mode:screen;animation:esg .9s steps(6) infinite\"></span>\n<svg aria-hidden=\"true\" width=\"__W__\" height=\"__H__\" style=\"position:absolute;left:0;top:0;z-index:3;pointer-events:none;overflow:visible\">\n<path id=\"es-mk-aliare\" d=\"\" stroke=\"#e0803a\" stroke-width=\"1\" fill=\"none\" style=\"opacity:0\"/><path id=\"es-mk-teide\" d=\"\" stroke=\"#43d1ff\" stroke-width=\"1\" fill=\"none\" style=\"opacity:0\"/><path id=\"es-mk-celean\" d=\"\" stroke=\"#7f9bb0\" stroke-width=\"1\" fill=\"none\" style=\"opacity:0\"/><path id=\"es-mk-veyra\" d=\"\" stroke=\"#e6d3c0\" stroke-width=\"1\" fill=\"none\" style=\"opacity:0\"/><path id=\"es-mk-jademe\" d=\"\" stroke=\"#5fbf6a\" stroke-width=\"1\" fill=\"none\" style=\"opacity:0\"/><path id=\"es-mk-ossane\" d=\"\" stroke=\"#b48ad6\" stroke-width=\"1\" fill=\"none\" style=\"opacity:0\"/><path id=\"es-mk-meride\" d=\"\" stroke=\"#c9d34a\" stroke-width=\"1\" fill=\"none\" style=\"opacity:0\"/><path id=\"es-mk-naesepe\" d=\"\" stroke=\"#3fd6c8\" stroke-width=\"1\" fill=\"none\" style=\"opacity:0\"/><path id=\"es-mk-thalys\" d=\"\" stroke=\"#d7b8ff\" stroke-width=\"1\" fill=\"none\" style=\"opacity:0\"/>\n<circle id=\"es-sc\" cx=\"-99\" cy=\"-99\" r=\"10\" fill=\"none\" stroke=\"#43d1ff\" stroke-width=\"1.4\" stroke-dasharray=\"4 6\" style=\"opacity:0\"/><path id=\"es-tk\" d=\"\" stroke=\"rgba(255,255,255,.8)\" stroke-width=\"1\" fill=\"none\" style=\"opacity:0\"/>\n<path id=\"es-ld\" d=\"\" stroke=\"rgba(200,230,255,.35)\" stroke-width=\"1\" fill=\"none\" style=\"opacity:0\"/><rect id=\"es-ldd\" x=\"-99\" y=\"-99\" width=\"4\" height=\"4\" fill=\"rgba(200,230,255,.7)\" style=\"opacity:0\"/>\n</svg>\n<div id=\"es-lb-aliare\" aria-hidden=\"true\" style=\"position:absolute;left:0;top:0;z-index:4;opacity:0;pointer-events:none;display:flex;flex-direction:column;justify-content:center;height:34px;padding:0 8px;background:rgba(2,8,18,.72);border-left:2px solid #e0803a;white-space:nowrap\"><b style=\"font:700 14px/1 Rajdhani,sans-serif;color:#e0803a\">ALIARE</b><span style=\"margin-top:3px;font:11px/1 'Share Tech Mono',monospace;color:rgba(160,190,220,.85)\">COLONISÉE</span></div><div id=\"es-lb-teide\" aria-hidden=\"true\" style=\"position:absolute;left:0;top:0;z-index:4;opacity:0;pointer-events:none;display:flex;flex-direction:column;justify-content:center;height:34px;padding:0 8px;background:rgba(2,8,18,.72);border-left:2px solid #43d1ff;white-space:nowrap\"><b style=\"font:700 14px/1 Rajdhani,sans-serif;color:#43d1ff\">TEIDE</b><span style=\"margin-top:3px;font:11px/1 'Share Tech Mono',monospace;color:rgba(160,190,220,.85)\">MA PLANÈTE</span></div><div id=\"es-lb-celean\" aria-hidden=\"true\" style=\"position:absolute;left:0;top:0;z-index:4;opacity:0;pointer-events:none;display:flex;flex-direction:column;justify-content:center;height:34px;padding:0 8px;background:rgba(2,8,18,.72);border-left:2px solid #7f9bb0;white-space:nowrap\"><b style=\"font:700 14px/1 Rajdhani,sans-serif;color:#7f9bb0\">CELEAN</b><span style=\"margin-top:3px;font:11px/1 'Share Tech Mono',monospace;color:rgba(160,190,220,.85)\">NON COLONISÉE</span></div><div id=\"es-lb-veyra\" aria-hidden=\"true\" style=\"position:absolute;left:0;top:0;z-index:4;opacity:0;pointer-events:none;display:flex;flex-direction:column;justify-content:center;height:34px;padding:0 8px;background:rgba(2,8,18,.72);border-left:2px solid #e6d3c0;white-space:nowrap\"><b style=\"font:700 14px/1 Rajdhani,sans-serif;color:#e6d3c0\">VEYRA</b><span style=\"margin-top:3px;font:11px/1 'Share Tech Mono',monospace;color:rgba(160,190,220,.85)\">HORS DE PORTÉE</span></div><div id=\"es-lb-jademe\" aria-hidden=\"true\" style=\"position:absolute;left:0;top:0;z-index:4;opacity:0;pointer-events:none;display:flex;flex-direction:column;justify-content:center;height:34px;padding:0 8px;background:rgba(2,8,18,.72);border-left:2px solid #5fbf6a;white-space:nowrap\"><b style=\"font:700 14px/1 Rajdhani,sans-serif;color:#5fbf6a\">JADEME</b><span style=\"margin-top:3px;font:11px/1 'Share Tech Mono',monospace;color:rgba(160,190,220,.85)\">HORS DE PORTÉE</span></div><div id=\"es-lb-ossane\" aria-hidden=\"true\" style=\"position:absolute;left:0;top:0;z-index:4;opacity:0;pointer-events:none;display:flex;flex-direction:column;justify-content:center;height:34px;padding:0 8px;background:rgba(2,8,18,.72);border-left:2px solid #b48ad6;white-space:nowrap\"><b style=\"font:700 14px/1 Rajdhani,sans-serif;color:#b48ad6\">OSSANE</b><span style=\"margin-top:3px;font:11px/1 'Share Tech Mono',monospace;color:rgba(160,190,220,.85)\">HORS DE PORTÉE</span></div><div id=\"es-lb-meride\" aria-hidden=\"true\" style=\"position:absolute;left:0;top:0;z-index:4;opacity:0;pointer-events:none;display:flex;flex-direction:column;justify-content:center;height:34px;padding:0 8px;background:rgba(2,8,18,.72);border-left:2px solid #c9d34a;white-space:nowrap\"><b style=\"font:700 14px/1 Rajdhani,sans-serif;color:#c9d34a\">MÉRIDE</b><span style=\"margin-top:3px;font:11px/1 'Share Tech Mono',monospace;color:rgba(160,190,220,.85)\">HORS DE PORTÉE</span></div><div id=\"es-lb-naesepe\" aria-hidden=\"true\" style=\"position:absolute;left:0;top:0;z-index:4;opacity:0;pointer-events:none;display:flex;flex-direction:column;justify-content:center;height:34px;padding:0 8px;background:rgba(2,8,18,.72);border-left:2px solid #3fd6c8;white-space:nowrap\"><b style=\"font:700 14px/1 Rajdhani,sans-serif;color:#3fd6c8\">NAESEPE</b><span style=\"margin-top:3px;font:11px/1 'Share Tech Mono',monospace;color:rgba(160,190,220,.85)\">HORS DE PORTÉE</span></div><div id=\"es-lb-thalys\" aria-hidden=\"true\" style=\"position:absolute;left:0;top:0;z-index:4;opacity:0;pointer-events:none;display:flex;flex-direction:column;justify-content:center;height:34px;padding:0 8px;background:rgba(2,8,18,.72);border-left:2px solid #d7b8ff;white-space:nowrap\"><b style=\"font:700 14px/1 Rajdhani,sans-serif;color:#d7b8ff\">THALYS</b><span style=\"margin-top:3px;font:11px/1 'Share Tech Mono',monospace;color:rgba(160,190,220,.85)\">HORS DE PORTÉE</span></div>\n<div id=\"es-sl-orvande\" class=\"es-sl\" role=\"button\" tabindex=\"0\" aria-label=\"Aller au système ORVANDE\" style=\"position:absolute;left:0;top:0;z-index:4;opacity:0;pointer-events:none;display:flex;flex-direction:column;justify-content:center;height:32px;padding:0 8px;background:rgba(2,8,18,.66);border-left:2px solid #ff6a4a;white-space:nowrap;cursor:pointer\"><b style=\"font:700 13px/1 Rajdhani,sans-serif;color:#e8f3ff\">ORVANDE</b><span style=\"margin-top:3px;font:11px/1 'Share Tech Mono',monospace;color:rgba(160,190,220,.85)\">SYSTÈME · 3 PLANÈTES</span></div><div id=\"es-sl-helia\" class=\"es-sl\" role=\"button\" tabindex=\"0\" aria-label=\"Aller au système HÉLIA\" style=\"position:absolute;left:0;top:0;z-index:4;opacity:0;pointer-events:none;display:flex;flex-direction:column;justify-content:center;height:32px;padding:0 8px;background:rgba(2,8,18,.66);border-left:2px solid #ffb547;white-space:nowrap;cursor:pointer\"><b style=\"font:700 13px/1 Rajdhani,sans-serif;color:#e8f3ff\">HÉLIA</b><span style=\"margin-top:3px;font:11px/1 'Share Tech Mono',monospace;color:rgba(160,190,220,.85)\">SYSTÈME · 3 PLANÈTES</span></div><div id=\"es-sl-kessir\" class=\"es-sl\" role=\"button\" tabindex=\"0\" aria-label=\"Aller au système KESSIR\" style=\"position:absolute;left:0;top:0;z-index:4;opacity:0;pointer-events:none;display:flex;flex-direction:column;justify-content:center;height:32px;padding:0 8px;background:rgba(2,8,18,.66);border-left:2px solid #8fc4ff;white-space:nowrap;cursor:pointer\"><b style=\"font:700 13px/1 Rajdhani,sans-serif;color:#e8f3ff\">KESSIR</b><span style=\"margin-top:3px;font:11px/1 'Share Tech Mono',monospace;color:rgba(160,190,220,.85)\">SYSTÈME · 3 PLANÈTES</span></div>\n<div id=\"es-bar\" title=\"Glisser pour tourner autour du système · molette pour zoomer (au-delà : vue Galaxie) · double-clic sur une planète pour la suivre\" style=\"position:absolute;left:10px;top:12px;z-index:6;display:flex;align-items:center;gap:2px;height:36px;padding:0 4px;background:rgba(4,10,22,.62);backdrop-filter:blur(10px);border:1px solid rgba(120,190,255,.12)\"><button id=\"es-recadrer\" style=\"height:30px;display:flex;align-items:center;padding:0 7px;background:transparent;border:0;color:#8fb0d3;font:600 11px Rajdhani,sans-serif;letter-spacing:1.5px;text-transform:uppercase;cursor:pointer;padding:0 5px;letter-spacing:1px\">Recadrer</button><span aria-hidden=\"true\" style=\"width:1px;height:18px;margin:0 4px 0 2px;background:rgba(120,190,255,.15)\"></span><span style=\"font:700 12px Rajdhani,sans-serif;letter-spacing:2px;color:#c9dbef;text-transform:uppercase;white-space:nowrap\">Secteur Hélia</span><span aria-hidden=\"true\" style=\"width:1px;height:18px;margin:0 6px;background:rgba(120,190,255,.15)\"></span><a id=\"es-gal\" href=\"GalaxieMobile.dc.html\" title=\"Vue Galaxie (ou molette au-delà du dézoom maximal)\" style=\"height:30px;display:flex;align-items:center;padding:0 7px;background:transparent;border:0;color:#8fb0d3;font:600 11px Rajdhani,sans-serif;letter-spacing:1.5px;text-transform:uppercase;cursor:pointer;gap:6px;color:#43d1ff;text-decoration:none;padding:0 5px;letter-spacing:1px\"><svg width=\"11\" height=\"11\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.6\" aria-hidden=\"true\"><path d=\"M15 5l-7 7 7 7\"/></svg>Galaxie</a></div>\n<div id=\"es-tabs\" role=\"tablist\" aria-label=\"Systèmes du secteur Hélia\" style=\"position:absolute;left:10px;top:54px;z-index:6;display:flex;align-items:center;background:rgba(4,10,22,.62);backdrop-filter:blur(10px);border:1px solid rgba(120,190,255,.12)\"><button id=\"es-tab-orvande\" role=\"tab\" aria-selected=\"false\" title=\"Naine rouge · Veyra, Jademe, Ossane\" style=\"display:flex;align-items:center;gap:7px;height:30px;padding:0 11px;border:0;border-bottom:2px solid transparent;background:transparent;color:#9fb6d2;font:700 11px Rajdhani,sans-serif;letter-spacing:2px;cursor:pointer\"><span aria-hidden=\"true\" style=\"width:7px;height:7px;border-radius:50%;background:#ff6a4a;box-shadow:0 0 6px #ff6a4a\"></span>ORVANDE</button><button id=\"es-tab-helia\" role=\"tab\" aria-selected=\"true\" title=\"Étoile jaune · Teide, Aliare, Celean\" style=\"display:flex;align-items:center;gap:7px;height:30px;padding:0 11px;border:0;border-bottom:2px solid transparent;background:transparent;color:#9fb6d2;font:700 11px Rajdhani,sans-serif;letter-spacing:2px;cursor:pointer\"><span aria-hidden=\"true\" style=\"width:7px;height:7px;border-radius:50%;background:#ffb547;box-shadow:0 0 6px #ffb547\"></span>HÉLIA</button><button id=\"es-tab-kessir\" role=\"tab\" aria-selected=\"false\" title=\"Géante bleue · Méride, Naesepe, Thalys\" style=\"display:flex;align-items:center;gap:7px;height:30px;padding:0 11px;border:0;border-bottom:2px solid transparent;background:transparent;color:#9fb6d2;font:700 11px Rajdhani,sans-serif;letter-spacing:2px;cursor:pointer\"><span aria-hidden=\"true\" style=\"width:7px;height:7px;border-radius:50%;background:#8fc4ff;box-shadow:0 0 6px #8fc4ff\"></span>KESSIR</button></div>\n<aside id=\"es-card\" aria-label=\"Planète sélectionnée\" style=\"position:absolute;left:0;top:0;z-index:6;width:250px;display:none;flex-direction:column;gap:6px;padding:10px 12px;transform:translate(-600px,-600px);background:rgba(4,10,22,.66);backdrop-filter:blur(14px);border:1px solid rgba(120,190,255,.14);border-left:2px solid #43d1ff;box-shadow:0 12px 32px rgba(0,0,0,.45)\"><div style=\"display:flex;align-items:baseline;gap:8px\"><h2 id=\"es-c-name\" style=\"margin:0;font:700 20px Rajdhani,sans-serif;letter-spacing:4px\">TEIDE</h2><span id=\"es-c-tag\" style=\"font:600 11px Rajdhani,sans-serif;letter-spacing:2px;color:#43d1ff\">MA PLANÈTE</span></div><p id=\"es-c-ici\" style=\"margin:0;font:600 12px 'Exo 2',sans-serif;color:#43d1ff\">Avant-poste de Leonessa est ici</p><p id=\"es-c-info\" style=\"margin:0;font-size:12px;line-height:1.45;color:#a9bfd8\"></p><div id=\"es-c-rows\" style=\"display:flex;flex-wrap:wrap;gap:4px 12px;font-size:12px;color:#8fb0d3\"></div><div style=\"display:flex;gap:6px;margin-top:2px\"><button id=\"es-c-follow\" style=\"flex:1;height:32px;display:flex;align-items:center;justify-content:center;border:1px solid rgba(120,190,255,.18);background:transparent;color:#e8f3ff;font:700 11px Rajdhani,sans-serif;letter-spacing:2px;text-transform:uppercase;cursor:pointer\">Suivre</button><a id=\"es-c-go\" href=\"Planete.dc.html\" style=\"flex:1;height:32px;display:flex;align-items:center;justify-content:center;background:#43d1ff;border:1px solid #43d1ff;color:#03101c;font:700 11px Rajdhani,sans-serif;letter-spacing:2px;text-transform:uppercase;text-decoration:none\">Vue surface</a></div></aside>\n<div id=\"es-nogl\" style=\"position:absolute;inset:0;z-index:8;display:none;flex-direction:column;align-items:center;justify-content:center;gap:8px;background:#02060e\"><b style=\"font:700 20px Rajdhani,sans-serif;letter-spacing:.14em\">VUE ESPACE · WEBGL2 REQUIS</b><span class=\"m\" style=\"max-width:80%;font-size:12px;color:#8fb0d3\"></span></div>"};
export const DOM_GALAXIE = {"pc":"<canvas id=\"gx-cv\" width=\"__W__\" height=\"__H__\" style=\"position:absolute;left:0;top:0;width:__W__px;height:__H__px;display:block;z-index:0\"></canvas>\n<span aria-hidden=\"true\" style=\"position:absolute;inset:0;z-index:1;pointer-events:none;background:radial-gradient(ellipse 75% 70% at 54% 54%,transparent 55%,rgba(0,0,0,.62) 100%)\"></span>\n<span id=\"gx-grain\" aria-hidden=\"true\" style=\"position:absolute;inset:0;z-index:1;pointer-events:none;opacity:.045;mix-blend-mode:screen;animation:gxg .9s steps(6) infinite\"></span>\n<svg aria-hidden=\"true\" width=\"__W__\" height=\"__H__\" style=\"position:absolute;left:0;top:0;z-index:4;pointer-events:none\"><path id=\"gx-lead\" d=\"\" stroke=\"rgba(200,235,255,.75)\" stroke-width=\"1\" fill=\"none\" style=\"opacity:0\"/></svg>\n<span id=\"gx-sys-orvande\" aria-hidden=\"true\" style=\"position:absolute;left:0;top:0;z-index:4;width:120px;text-align:center;opacity:0;pointer-events:none;font:700 13px Rajdhani,sans-serif;letter-spacing:.2em;color:#e8f3ff;text-shadow:0 1px 6px #000\">ORVANDE</span><span id=\"gx-sys-helia\" aria-hidden=\"true\" style=\"position:absolute;left:0;top:0;z-index:4;width:120px;text-align:center;opacity:0;pointer-events:none;font:700 13px Rajdhani,sans-serif;letter-spacing:.2em;color:#e8f3ff;text-shadow:0 1px 6px #000\">HÉLIA</span><span id=\"gx-sys-kessir\" aria-hidden=\"true\" style=\"position:absolute;left:0;top:0;z-index:4;width:120px;text-align:center;opacity:0;pointer-events:none;font:700 13px Rajdhani,sans-serif;letter-spacing:.2em;color:#e8f3ff;text-shadow:0 1px 6px #000\">KESSIR</span>\n<div id=\"gx-call\" style=\"position:absolute;left:0;top:0;z-index:5;opacity:0;pointer-events:none;display:flex;flex-direction:column;gap:1px;padding:7px 14px 8px 12px;background:rgba(2,8,18,.82);border:1px solid rgba(67,209,255,.75);border-left:3px solid #43d1ff;backdrop-filter:blur(8px)\"><b style=\"font:700 17px Rajdhani,sans-serif;letter-spacing:.14em\">HÉLIA</b><span class=\"m\" style=\"font-size:11px;color:rgba(159,220,255,.9);letter-spacing:.08em\">VOUS ÊTES ICI</span></div>\n<div id=\"gx-tip\" role=\"status\" style=\"position:absolute;left:0;top:0;z-index:7;display:none;flex-direction:column;gap:3px;max-width:300px;padding:8px 12px;background:rgba(4,10,22,.84);backdrop-filter:blur(10px);border:1px solid rgba(120,190,255,.16);border-left:2px solid #43d1ff;pointer-events:none\"><b id=\"gx-tip-n\" style=\"font:700 15px Rajdhani,sans-serif;letter-spacing:.12em\"></b><span id=\"gx-tip-f\" style=\"font:600 11px Rajdhani,sans-serif;letter-spacing:.1em\"></span></div>\n<a id=\"gx-esp\" href=\"Espace.dc.html\" hidden aria-hidden=\"true\" tabindex=\"-1\"></a>\n<div id=\"gx-bar\" style=\"position:absolute;left:164px;top:72px;z-index:6;display:flex;align-items:center;gap:2px;height:40px;padding:0 6px 0 14px;background:rgba(4,10,22,.62);backdrop-filter:blur(10px);border:1px solid rgba(120,190,255,.14)\"><span style=\"font:700 14px Rajdhani,sans-serif;letter-spacing:.24em;color:#c9dbef\">GALAXIE</span><a id=\"gx-back\" href=\"#\" class=\"btn2\" style=\"height:30px;margin-left:12px;padding:0 12px;font:700 12px Rajdhani,sans-serif;letter-spacing:.12em;color:#9fdcff\">↩ HÉLIA</a></div>\n<div id=\"gx-nogl\" style=\"position:absolute;inset:0;z-index:8;display:none;flex-direction:column;align-items:center;justify-content:center;gap:8px;background:#02060e\"><b style=\"font:700 20px Rajdhani,sans-serif;letter-spacing:.14em\">VUE GALAXIE · WEBGL2 REQUIS</b><span class=\"m\" style=\"font-size:12px;color:#8fb0d3\"></span></div>","mob":"<canvas id=\"gx-cv\" width=\"__W__\" height=\"__H__\" style=\"position:absolute;left:0;top:0;width:__W__px;height:__H__px;display:block;z-index:0\"></canvas>\n<span aria-hidden=\"true\" style=\"position:absolute;inset:0;z-index:1;pointer-events:none;background:radial-gradient(ellipse 75% 70% at 50% 50%,transparent 55%,rgba(0,0,0,.62) 100%)\"></span>\n<span id=\"gx-grain\" aria-hidden=\"true\" style=\"position:absolute;inset:0;z-index:1;pointer-events:none;opacity:.045;mix-blend-mode:screen;animation:gxg .9s steps(6) infinite\"></span>\n<svg aria-hidden=\"true\" width=\"__W__\" height=\"__H__\" style=\"position:absolute;left:0;top:0;z-index:4;pointer-events:none\"><path id=\"gx-lead\" d=\"\" stroke=\"rgba(200,235,255,.75)\" stroke-width=\"1\" fill=\"none\" style=\"opacity:0\"/></svg>\n<span id=\"gx-sys-orvande\" aria-hidden=\"true\" style=\"position:absolute;left:0;top:0;z-index:4;width:120px;text-align:center;opacity:0;pointer-events:none;font:700 13px Rajdhani,sans-serif;letter-spacing:.2em;color:#e8f3ff;text-shadow:0 1px 6px #000\">ORVANDE</span><span id=\"gx-sys-helia\" aria-hidden=\"true\" style=\"position:absolute;left:0;top:0;z-index:4;width:120px;text-align:center;opacity:0;pointer-events:none;font:700 13px Rajdhani,sans-serif;letter-spacing:.2em;color:#e8f3ff;text-shadow:0 1px 6px #000\">HÉLIA</span><span id=\"gx-sys-kessir\" aria-hidden=\"true\" style=\"position:absolute;left:0;top:0;z-index:4;width:120px;text-align:center;opacity:0;pointer-events:none;font:700 13px Rajdhani,sans-serif;letter-spacing:.2em;color:#e8f3ff;text-shadow:0 1px 6px #000\">KESSIR</span>\n<div id=\"gx-call\" style=\"position:absolute;left:0;top:0;z-index:5;opacity:0;pointer-events:none;display:flex;flex-direction:column;gap:1px;padding:7px 14px 8px 12px;background:rgba(2,8,18,.82);border:1px solid rgba(67,209,255,.75);border-left:3px solid #43d1ff;backdrop-filter:blur(8px)\"><b style=\"font:700 17px Rajdhani,sans-serif;letter-spacing:.14em\">HÉLIA</b><span class=\"m\" style=\"font-size:11px;color:rgba(159,220,255,.9);letter-spacing:.08em\">VOUS ÊTES ICI</span></div>\n<div id=\"gx-tip\" role=\"status\" style=\"position:absolute;left:0;top:0;z-index:7;display:none;flex-direction:column;gap:3px;max-width:240px;padding:8px 12px;background:rgba(4,10,22,.84);backdrop-filter:blur(10px);border:1px solid rgba(120,190,255,.16);border-left:2px solid #43d1ff;pointer-events:none\"><b id=\"gx-tip-n\" style=\"font:700 15px Rajdhani,sans-serif;letter-spacing:.12em\"></b><span id=\"gx-tip-f\" style=\"font:600 11px Rajdhani,sans-serif;letter-spacing:.1em\"></span></div>\n<a id=\"gx-esp\" href=\"EspaceMobile.dc.html\" hidden aria-hidden=\"true\" tabindex=\"-1\"></a>\n<div id=\"gx-bar\" style=\"position:absolute;left:12px;top:12px;z-index:6;display:flex;align-items:center;gap:2px;height:40px;padding:0 6px 0 14px;background:rgba(4,10,22,.62);backdrop-filter:blur(10px);border:1px solid rgba(120,190,255,.14)\"><span style=\"font:700 14px Rajdhani,sans-serif;letter-spacing:.24em;color:#c9dbef\">GALAXIE</span><a id=\"gx-back\" href=\"#\" class=\"btn2\" style=\"height:30px;margin-left:12px;padding:0 12px;font:700 12px Rajdhani,sans-serif;letter-spacing:.12em;color:#9fdcff\">↩ HÉLIA</a></div>\n<div id=\"gx-nogl\" style=\"position:absolute;inset:0;z-index:8;display:none;flex-direction:column;align-items:center;justify-content:center;gap:8px;background:#02060e\"><b style=\"font:700 20px Rajdhani,sans-serif;letter-spacing:.14em\">VUE GALAXIE · WEBGL2 REQUIS</b><span class=\"m\" style=\"font-size:12px;color:#8fb0d3\"></span></div>"};
/** Les images clés du grain, sans la balise <style>. */
export const STYLE = "@keyframes esg{0%{background-position:0 0}20%{background-position:-40px 30px}40%{background-position:60px -20px}60%{background-position:-70px -50px}80%{background-position:30px 70px}100%{background-position:0 0}}@keyframes gxg{0%{background-position:0 0}20%{background-position:-40px 30px}40%{background-position:60px -20px}60%{background-position:-70px -50px}80%{background-position:30px 70px}100%{background-position:0 0}}";
