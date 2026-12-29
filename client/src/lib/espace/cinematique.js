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

// D2042 : ces vues travaillaient sans arrêt, même sans personne devant. Quatre secondes sans un geste : 30 images par seconde ;
// une minute et demie : la dernière image reste, jusqu'au prochain geste. Rien ne change à l'image.
const CALME_MS = 4000, SOMMEIL_MS = 90_000, IMAGE_MS = 30;
const GESTES = ['pointermove', 'pointerdown', 'wheel', 'keydown', 'touchstart', 'focus'];
function veilleur() {
  let geste = performance.now();
  const vu = () => { geste = performance.now(); };
  GESTES.forEach((g) => window.addEventListener(g, vu, { passive: true, capture: true }));
  document.addEventListener('visibilitychange', vu);
  return {
    saute: (now, derniere) => { const c = now - geste; return c > SOMMEIL_MS || (c > CALME_MS && now - derniere < IMAGE_MS); },
    fin: () => { GESTES.forEach((g) => window.removeEventListener(g, vu, { capture: true })); document.removeEventListener('visibilitychange', vu); },
  };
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
    // ciel de chaque système : hydrogène, oxygène, étoiles fondues ; lumière du ciel sur les faces de nuit
    [[[0.60, 0.17, 0.24], [0.06, 0.40, 0.60], [0.58, 0.40, 0.33], [0.03, 0.038, 0.062], [1.42, 0.80, 0.58]], [[0.62, 0.1, 0.05], [0.25, 0.07, 0.27], [0.62, 0.42, 0.34], [0.052, 0.026, 0.03], [0.98, 0.42, 0.24]], [[0.16, 0.18, 0.5], [0.03, 0.36, 0.46], [0.48, 0.55, 0.7], [0.026, 0.04, 0.066], [0.55, 0.72, 1.05]]].forEach((v, i) => { const S = this.SYS[i]; S.pA = v[0]; S.pB = v[1]; S.pC = v[2]; S.pD = v[4]; S.amb = v[3]; });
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
    // couleur des nuages, puis des feux : coulées de lave et veines de l'Essaim (Teide), lacs d'acide (Méride)
    const CLC = { aliare: [0.90, 0.62, 0.40], teide: [0.95, 1.0, 1.08], jademe: [0.80, 0.86, 0.86], meride: [0.74, 0.68, 0.42], naesepe: [0.97, 0.98, 1] };
    const FEU = { teide: [[1, 0.26, 0.035], [0.064, 0.013, 0.088]], meride: [[0.008, 0.023, 0.0025], [0, 0, 0]] };
    this.P.forEach((p) => { p.clc = CLC[p.id] || [1, 1, 1]; p.em = FEU[p.id] || [[0, 0, 0], [0, 0, 0]]; });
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
    // CH : préparation seule, d'avance, sur une toile hors de la page (lib/espace/chauffe.ts, D757) ; sinon la vraie vue
    const CH = self.chauffe || null, root = CH ? CH.racine : $('es-root'), cv = CH ? CH.toile : $('es-cv');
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
    // qualité : 2 haute, 1 moyenne (téléphone, puce graphique intégrée, ou images trop lentes), 0 basse (LOW)
    let QL = 2, SOFT = false; { const e = gl.getExtension('WEBGL_debug_renderer_info'), nom = String(gl.getParameter(e ? e.UNMASKED_RENDERER_WEBGL : gl.RENDERER) || ''); SOFT = /SwiftShader|llvmpipe|Microsoft Basic/i.test(nom); // sans carte graphique : ciel plus petit, moins de pas
      const m = /qualite=([012])/.exec(HASH); if (m) { QL = +m[1]; if (!QL) LOW = true; } else if (LOW) QL = 0; else if (MOB || /Intel|UHD|Iris|Mali|Adreno|PowerVR|SwiftShader|llvmpipe|Microsoft Basic/i.test(nom) && !/Arc/.test(nom)) QL = 1; }
    if (QL === 1) { scale = Math.min(scale, 1); setSize(); }
    window.__esQualite = () => QL;
    const LI = 1.46; // force de l'étoile sur les mondes

    // ---------- GLSL ----------
    const NOISE = `
// bornes en variables (8 et 27) : le compilateur ne déroule pas ces boucles, les programmes se préparent trois fois plus vite
uniform int uOct,uN8,uN27,uQ5,uQ6;
float h21(vec2 p){p=fract(p*vec2(123.34,456.21));p+=dot(p,p+45.32);return fract(p.x*p.y);}
float vn(vec2 p){vec2 i=floor(p),f=fract(p);vec2 u=f*f*(3.-2.*f);return mix(mix(h21(i),h21(i+vec2(1,0)),u.x),mix(h21(i+vec2(0,1)),h21(i+vec2(1,1)),u.x),u.y);}
float fbm(vec2 p){float a=.5,s=0.;for(int i=0;i<uQ5;i++){s+=a*vn(p);p=mat2(1.6,1.2,-1.2,1.6)*p+vec2(17.1,9.2);a*=.5;}return s/.97;}
mat2 rot(float a){float c=cos(a),s=sin(a);return mat2(c,s,-s,c);}
float h31(vec3 p){p=fract(p*.1031);p+=dot(p,p.zyx+31.32);return fract((p.x+p.y)*p.z);}
float vn3(vec3 p){vec3 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);
 return mix(mix(mix(h31(i),h31(i+vec3(1,0,0)),f.x),mix(h31(i+vec3(0,1,0)),h31(i+vec3(1,1,0)),f.x),f.y),
            mix(mix(h31(i+vec3(0,0,1)),h31(i+vec3(1,0,1)),f.x),mix(h31(i+vec3(0,1,1)),h31(i+vec3(1,1,1)),f.x),f.y),f.z);}
float fbm3(vec3 p){int oc=uOct>0?uOct:5;float a=.5,s=0.,n=0.;for(int i=0;i<uQ6;i++){if(i>=oc)break;s+=a*vn3(p);n+=a;p=p*2.03+vec3(5.3,1.7,9.1);a*=.5;}return s/n;}
vec3 vor3(vec3 p){vec3 i=floor(p),f=fract(p);float d1=8.,d2=8.,hh=0.;
 for(int k=0;k<uN27;k++){vec3 g=vec3(k%3,(k/3)%3,k/9)-1.;vec3 c=i+g;vec3 r=g+vec3(h31(c),h31(c+7.1),h31(c+13.7))-f;float d=dot(r,r);
  if(d<d1){d2=d1;d1=d;hh=h31(c+3.3);}else if(d<d2){d2=d;}}
 return vec3(sqrt(d1),sqrt(d2),hh);}
`;
    const NOISE2 = `
// bruit de gradient (sans les blocs du bruit de valeur), sa somme d'octaves (moyenne .5), ses crêtes, sa déformation
vec3 h33(vec3 p){p=fract(p*vec3(.1031,.1030,.0973));p+=dot(p,p.yxz+33.33);return fract((p.xxy+p.yxx)*p.zyx)*2.-1.;}
float gn(vec3 p){vec3 i=floor(p),f=fract(p),u=f*f*f*(f*(f*6.-15.)+10.);float s=0.;
 for(int c=0;c<uN8;c++){vec3 q=vec3(c&1,(c>>1)&1,c>>2);vec3 w=mix(1.-u,u,q);s+=w.x*w.y*w.z*dot(h33(i+q),f-q);}return s;}
float fg(vec3 p,int oc){float a=.5,s=0.;for(int i=0;i<oc;i++){s+=a*gn(p);p=p*2.03+vec3(5.3,1.7,9.1);a*=.5;}return .5+s*.95;}
float rg(vec3 p,int oc){float a=.5,s=0.,w=1.;for(int i=0;i<oc;i++){float n=max(1.-abs(gn(p))*1.9,0.);n*=n*w;w=clamp(n*1.8,0.,1.);s+=n*a;p=p*2.07+vec3(3.1,7.3,1.9);a*=.5;}return s;}
vec3 wp(vec3 p){return vec3(gn(p),gn(p+vec3(19.1,7.7,3.3)),gn(p+vec3(5.7,31.3,11.9)));}
`;
    const RINGA = `
// anneaux : zones, lacunes et sillons de plus en plus fins, effacés quand ils passent sous la taille d'un pixel
float h11(float x){return fract(sin(x*127.1)*43758.5453);}
float rn(float x){float i=floor(x),f=fract(x);f=f*f*(3.-2.*f);return mix(h11(i),h11(i+1.),f);}
float ringA(float rx,float fw){float x=(rx-1.36)/.94;if(x<0.||x>1.)return 0.;
 float a=mix(.30,.92,smoothstep(.20,.27,x));a=mix(a,.62,smoothstep(.66,.70,x));
 float k1=1.-smoothstep(.25,.8,fw*42.),k2=1.-smoothstep(.25,.8,fw*130.),k3=1.-smoothstep(.25,.8,fw*380.);
 a*=.78+.62*(rn(rx*17.)-.5)+.80*(rn(rx*42.+7.)-.5)*k1+.70*(rn(rx*130.+3.)-.5)*k2+.55*(rn(rx*380.)-.5)*k3;
 a*=1.-.94*smoothstep(.022+fw,.010,abs(x-.655))*1.;a*=1.-.85*smoothstep(.006+fw,.002,abs(x-.875));a*=1.-.7*smoothstep(.010+fw,.004,abs(x-.235));
 return clamp(a*smoothstep(0.,.03,x)*(1.-smoothstep(.975,1.,x)),0.,1.);}
`;
    const VS_FULL = `#version 300 es
const vec2 P[3]=vec2[3](vec2(-1,-1),vec2(3,-1),vec2(-1,3));
out vec2 vN;void main(){vN=P[gl_VertexID];gl_Position=vec4(vN,0,1);}`;
    // fond : nébuleuses et étoiles lointaines (moteur Galaxie), teintées selon le système regardé
    const FS_BG = `#version 300 es
precision highp float;in vec2 vN;out vec4 o;
precision highp sampler3D;
uniform vec3 uF,uR,uU,uPA,uPB,uPC,uPD,uRo,uAn;uniform vec2 uTan,uShift;uniform float uFade,uK;uniform samplerCube uSky;uniform sampler3D uN3;uniform vec3 uLn[13];
// galaxies lointaines : quelques spirales minuscules, inclinées au hasard, voilées par la poussière
vec3 loin(vec3 d){vec3 c=vec3(0);for(int i=0;i<13;i++){vec3 g=uLn[i];if(dot(d,g)<.9985)continue;float f=float(i);
  vec3 a=normalize(cross(g,vec3(sin(f*7.1),cos(f*3.7),.3))),b=cross(g,a);vec2 q=vec2(dot(d,a),dot(d,b));float sz=.007+.012*fract(f*.377+.2);q.y/=.28+.62*fract(f*.731);float r=length(q)/sz;if(r>3.)continue;
  float an=atan(q.y,q.x),ar=.5+.5*cos(2.*an-log(r+.12)*4.6);c+=(vec3(1.,.82,.62)*exp(-r*r*14.)*1.1+mix(vec3(.62,.72,1.),vec3(1.,.86,.72),fract(f*.53))*exp(-r*2.6)*(.22+.85*ar*ar))*(.16+.22*fract(f*.917));}
 return c*.75;}
// chaque système voit sa part du ciel : la même nébuleuse, tournée le long de la Voie lactée ; les trois se fondent pendant le vol
vec4 ciel(vec3 d,float a){const vec3 AX=vec3(.284,.947,.151);float c=cos(a),s=sin(a);vec3 q=d*c+cross(AX,d)*s+AX*dot(AX,d)*(1.-c);vec4 b1=texture(uN3,q*2.3),b2=texture(uN3,q*7.1+(b1.rgb-.5)*.22);
 vec4 k=texture(uSky,normalize(q+(b2.rgr-.5)*.004));k.rgb*=k.rgb*2.;k.r*=clamp(1.+(b2.r-.5)*.9,.6,1.4);k.r=1.30*pow(max(k.r,0.),1.22);k.rgb*=.50+.50*smoothstep(-.88,-.42,dot(d,AX));return k;}
void main(){vec2 n=vN-uShift;vec3 d=normalize(uF+uR*n.x*uTan.x+uU*n.y*uTan.y);
 vec4 s=vec4(0);for(int i=0;i<3;i++)if(uRo[i]>.004)s+=uRo[i]*ciel(d,uAn[i]);
 vec3 T=vec3(pow(s.a,.72),s.a,pow(s.a,1.35));
 // la poussière dans l'ombre garde la couleur du système, ses bords éclairés tirent vers la lumière
 vec3 c=mix(uPA,uPD,smoothstep(.04,.80,s.r))*s.r+uPB*s.g+uPC*s.b;
 c+=loin(d)*T;o=vec4((vec3(.0035,.0048,.0105)+c*uK)*uFade,1.);}`;
    // directions des galaxies lointaines, préparées une fois
    const LOIN = new Float32Array(39); for (let i = 0; i < 13; i++) { const a = i * 2.399 + 0.7, y = -0.60 + 0.806 * ((i * 0.618 + 0.31) % 1), l = Math.hypot(1, y); LOIN.set([Math.sin(a) / l, y / l, Math.cos(a) / l], i * 3); }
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
    // chaque monde est cuit une fois dans trois cubes (D754) : couleur et reflet, relief et terres, nuages et feux ; un petit programme par biome
    const FS_UZ = `#version 300 es
precision highp float;precision highp usampler2D;in vec2 vN;layout(location=0) out vec4 oA;layout(location=1) out vec4 oB;layout(location=2) out vec4 oC;uniform usampler2D uZ;uniform ivec2 uOf;
vec4 de(uint b){return vec4(uvec4(b,b>>8,b>>16,b>>24)&255u)/255.;}
void main(){uvec4 z=texelFetch(uZ,ivec2(gl_FragCoord.xy)-uOf,0);oA=de(z.x);oB=de(z.y);oC=de(z.z);}`;
    const FS_CU = (K) => `#version 300 es
#define KIND ${K}
// une seule sortie (les trois images rangées dans des entiers) : avec trois sorties, Direct3D refait le programme au premier dessin et la page se fige de 1 à 4 s par monde (D756)
precision highp float;in vec2 vN;out highp uvec4 oZ;vec4 oA,oB,oC;uint rg8(vec4 v){uvec4 b=uvec4(clamp(v,0.,1.)*255.+.5);return b.x|(b.y<<8)|(b.z<<16)|(b.w<<24);}
uniform int uFace,uN4,uQ19;uniform float uSd,uEp,uDet;
const float uT=0.;
${NOISE}
${NOISE2}
vec3 rotY(vec3 p,float a){float c=cos(a),s=sin(a);return vec3(c*p.x-s*p.z,p.y,s*p.x+c*p.z);}
vec3 al;float spc,cld,fac,lnd,em1,em2,clt=.6;
// cratères : cuvette, rebord ; un par case, de tailles variées
float crat(vec3 p,float th){vec3 i=floor(p),f=fract(p);float s=0.;
 for(int k=0;k<uN27;k++){vec3 g=vec3(k%3,(k/3)%3,k/9)-1.,c=i+g;float h=h31(c);if(h>th)continue;
  vec3 r=g+vec3(h31(c+1.7),h31(c+5.1),h31(c+9.3))-f;float R=.09+.37*h31(c+3.3)*h31(c+4.4);float d=length(r)/R;
  if(d<2.2)s+=(d<1.?mix(-.34,.15,smoothstep(.5,1.,d)):.15*exp(-(d-1.)*3.4))*R;}
 return s;}
float ligne(float v,float l){return 1.-smoothstep(0.,l,abs(v));}
// relief de chaque monde (0 à 1) : la même hauteur donne la couleur et accroche la lumière ; m = de quoi peindre
// la déformation (W1, W2) varie lentement : calculée une fois pour les trois lectures du relief
vec3 W1=vec3(0),W2=vec3(0);
void defo(vec3 p){
#if KIND==0
 W1=wp(p*1.4+uSd)*.34+wp(p*4.1+uSd)*.10;
#elif KIND==1
 W1=wp(p*1.15+uSd)*.44+wp(p*3.3+uSd)*.13;
#elif KIND==2
 W1=wp(p*1.1+uSd)*.55;W2=wp(p*2.1+5.)*.10+wp(p*7.)*.022;
#elif KIND==3
 W1=wp(p*1.6+uSd)*.4;W2=wp(p*9.)*.22;
#elif KIND==4
 W1=wp(p*1.2+uSd)*.42+wp(p*3.4+uSd)*.13;
#elif KIND==6
 W1=wp(p*1.5+uSd)*.6;
#elif KIND==7
 W1=wp(p*1.7+uSd)*.6;
#elif KIND==8
 W1=wp(p*1.4+uSd)*.5;
#endif
}
float H(vec3 p,out vec4 m){int O=uOct;m=vec4(0);vec3 w=W1;
#if KIND==0
 float b=fg(p*1.5+w+uSd,O);float r=rg(p*2.6+w*1.7+uSd*.7,O);
 float ca=ligne(gn(p*1.9+w*3.1+4.),.030)*smoothstep(.47,.56,b)*smoothstep(.62,.54,b);float cr=crat(p*3.3+uSd,.20)+crat(p*9.1+7.,.30)*.5;
 m=vec4(b,r,ca,cr);return b*.7+r*.24-ca*.05+cr*.55;
#elif KIND==1
 float h=fg(p*1.45+w+uSd,O);float la=smoothstep(.500,.505,h);float r=la>0.?rg(p*3.5+w*1.8+2.,O):0.;
 m=vec4(h,la,r,0.);return .5+la*((h-.5)*.9+r*.30*smoothstep(.0,.075,h-.5));
#elif KIND==2
 float b=fg(p*1.7+w+uSd,O);
 vec3 w3=W2;float l1=0.,l2=0.;
 for(int i=0;i<uQ19;i++){float fi=float(i);vec3 nn=normalize(vec3(h31(vec3(fi,3.1,7.7)),h31(vec3(fi,9.2,1.3)),h31(vec3(fi,5.5,2.9)))-.5);vec3 q=p+w3*(.6+.8*h31(vec3(fi,1.,4.)));float of=(h31(vec3(fi,8.,6.))-.5)*1.1;
  float s=dot(q,nn)-of;float k=ligne(s,i<4?.0085:(i<11?.0042:.0022))*smoothstep(.30,.52,fg(p*1.6+fi*3.7,3));if(i<4){l1=max(l1,k);l1=max(l1,ligne(abs(s)-.013,.0025)*.7*k);}else l2=max(l2,k*.75);}
 vec3 vv=vor3(p*13.+w3*22.);float l3=(1.-smoothstep(.0,.07,vv.y-vv.x))*.34*smoothstep(.56,.70,fg(p*1.5+70.,3));
 float cr=crat(p*3.7+uSd,.16)+crat(p*9.7+5.,.22)*.45;m=vec4(b,max(l1,max(l2,l3)),l1,cr);
 return b*.5+fg(p*9.+w,O-1)*.14+l1*.035+l2*.02-l3*.02+cr*.5;
#elif KIND==3
 float b=fg(p*2.1+w+uSd,O);float r=rg(p*4.2+w*1.5,O);vec3 vv=vor3(p*4.6+w*2.6+W2);float l=(1.-smoothstep(.0,.030,vv.y-vv.x))*smoothstep(.36,.56,b+.1);m=vec4(b,r,l,vv.z);return b*.55+r*.15-l*.018;
#elif KIND==4
 float h=fg(p*1.5+w+uSd,O);float la=smoothstep(.455,.461,h);float r=rg(p*4.1+w*1.6+5.,O);
 float ri=ligne(gn(p*2.7+w*2.6+9.),.03)*la;m=vec4(h,la,r,ri);return .455+la*((h-.455)*.8+r*.20*smoothstep(.0,.06,h-.455))-ri*.02;
#elif KIND==5
 return .5;
#elif KIND==6
 float b=fg(p*1.7+w+uSd,O);float r=rg(p*3.6+w*1.5+4.,O);float lk=smoothstep(.60,.612,fg(p*2.6+w*1.4+7.,O));
 float ve=crat(p*2.7+3.,.34);m=vec4(b,r,lk,ve);return mix(b*.55+r*.17*(1.-smoothstep(.54,.60,fg(p*2.6+w*1.4+7.,3))*.6)+ve*.5,.40,lk);
#elif KIND==7
 float h=fg(p*2.5+w+uSd,O);float isl=smoothstep(.655,.665,h);m=vec4(h,isl,0.,0.);return .5+isl*(h-.655)*1.6;
#else
 // Thalys : des plaques aux bords rongés ; dans chacune, une gerbe de lames de cristal couchées dans le même sens ; du givre le long des failles
 vec3 we=wp(p*5.+uSd)*.085+wp(p*14.+3.)*.030;vec3 v=vor3((p+we)*vec3(2.9,4.1,2.9)+w*2.2+uSd);
 vec3 ax=normalize(vec3(h31(vec3(v.z*71.,2.,9.)),h31(vec3(v.z*37.,5.,1.)),h31(vec3(v.z*53.,8.,4.)))-.5+1e-3);vec3 q=(p+we*.55)*21.;q-=ax*dot(q,ax)*.80;vec3 v2=vor3(q+v.z*9.);
 float b=fg(p*1.9+w,O),r=rg(p*7.+w*2.,O);float e1=(1.-smoothstep(.0,.028+.05*r,v.y-v.x))*smoothstep(.30,.60,b+r*.25);
 m=vec4(b,e1,v.z,v2.z);return b*.34+r*.07+(1.-v2.x)*.055*smoothstep(.42,.60,b)+e1*.020;
#endif
}
// nuages de chaque monde (servent aussi à leur ombre au sol et à leur modelé)
vec3 WN=vec3(0);int nN=0;
float nua(vec3 pc,float et,float f,float lo,float hi){int O=max(uOct-nN,3);if(nN==0){vec3 g=wp(pc*1.5+uSd);WN=g*.36+wp(pc*3.9+g*.5+uSd*1.3)*.13;}vec3 w=WN;nN+=2;vec3 q=vec3(pc.x,pc.y*et,pc.z)*f+w*f,k=vec3(pc.x,pc.y*1.25,pc.z)*f+w*f*.42;
 float a=fg(q+uSd*1.7,O),b=fg(k*4.1+3.,O-1),r=fg(k*13.7+(b-.5)*.9+11.,max(O-2,1));float fi=1.-smoothstep(.006,.022,uEp);float c=a*.66+mix(.5,b,.35+.65*fi)*.34+(r-.5)*.17*fi;clt=clamp((c-lo)/(hi-lo)*.55+(b-.5)*1.2+(r-.5)*1.1*fi,0.,1.);return smoothstep(lo,hi,c)*(1.-.30*smoothstep(.62,.36,r)*fi);}
float cloudAt(vec3 pc){int O=uOct;
#if KIND==0
 vec3 w=wp(pc*1.3+uSd+uT*.003)*.9;float a=fg(vec3(pc.x*1.5,pc.y*3.4,pc.z*1.5)+w+uSd*1.3,O);return smoothstep(.57,.80,a)*.62;
#elif KIND==1
 return nua(pc,1.7,1.75,.505,.655)*.96;
#elif KIND==4
 return nua(pc,1.6,1.65,.475,.63)*.95;
#elif KIND==6
 vec3 w=wp(pc*1.2+uSd)*.9;float a=fg(vec3(pc.x*1.4,pc.y*4.4,pc.z*1.4)+w+uSd,O);clt=clamp((a-.40)*2.2,0.,1.);return smoothstep(.42,.76,a)*.80;
#elif KIND==7
 vec3 w=wp(pc*1.6+uSd)*.8;float n=fg(pc*8.+w*2.4,O-1);float a=fg(vec3(pc.x*2.,pc.y*3.,pc.z*2.)+w+uSd,O);float cl=smoothstep(.56,.74,a*.7+n*.32)*.85;
 for(int i=0;i<uN4;i++){float fi=float(i);vec3 cc=normalize(vec3(cos(fi*2.2+.4),(fi-1.)*.42,sin(fi*2.2+.4)));
  vec3 t1=normalize(cross(vec3(0,1,0),cc)),t2=cross(cc,t1);vec2 lq=vec2(dot(pc,t1),dot(pc,t2));float rr=length(lq);if(dot(pc,cc)<0.||rr>.42)continue;
  float an=atan(lq.y,lq.x)*(cc.y>0.?1.:-1.)+log(rr+.02)*3.4-uT*.012;float arm=.5+.5*sin(an*2.+(n-.5)*9.);arm=mix(arm,.5+.5*sin(an*5.+(n-.5)*14.),.3);
  float cy=smoothstep(.40,.06,rr)*smoothstep(.012,.032,rr);cl=max(cl,cy*clamp(.20+1.05*arm*arm+smoothstep(.13,.04,rr)*.7,0.,1.));}
 return cl;
#else
 return 0.;
#endif
}
vec3 pal(float t,vec3 a,vec3 b,vec3 c,vec3 d){t=clamp(t,0.,1.)*3.;return t<1.?mix(a,b,t):(t<2.?mix(b,c,t-1.):mix(c,d,t-2.));}
void surf(vec3 p,vec3 nw,vec3 L,vec4 m){int O=uOct;
 spc=0.;fac=0.;lnd=0.;em1=0.;em2=0.;float g=fg(p*17.+3.,max(O-2,2));
#if KIND==0
 al=pal((m.x-.32)/.38,vec3(.105,.055,.042),vec3(.33,.150,.080),vec3(.60,.335,.180),vec3(.82,.62,.42));
 float st=fg(vec3(p.x*4.,p.y*13.,p.z*4.)+wp(p*2.7)*.9,O-1);al=mix(al,vec3(.42,.225,.130),smoothstep(.50,.68,st)*.55);al*=.72+.56*st;al*=.62+.85*m.y;al=mix(al,vec3(.10,.045,.035),m.z*.55);
 al=mix(al,vec3(.085,.050,.045),smoothstep(.57,.66,fg(p*2.9+21.,O-1))*.6);
 al=mix(al,vec3(.95,.80,.66),smoothstep(.86,.95,abs(p.y)+(g-.5)*.16)*.7);al*=.88+.26*g;spc=.02;lnd=1.;
#elif KIND==1
 float h=m.x,la=m.y;float dp=clamp((.505-h)/.15,0.,1.);
 float pr=max(.505-h,0.);vec3 oce=mix(vec3(.020,.082,.200),vec3(.028,.150,.285),exp(-pr*22.));oce=mix(oce,vec3(.055,.290,.340),exp(-pr*70.)*.85);oce=mix(oce,vec3(.22,.44,.40),exp(-pr*260.)*.50);oce*=.92+.16*g;
 float al1=clamp((h-.5)/.17,0.,1.);
 float zn=fg(p*4.6+9.,O-1);vec3 rk=pal(al1*.8+(g-.5)*.4+(zn-.5)*1.3,vec3(.135,.150,.080),vec3(.225,.185,.115),vec3(.175,.130,.100),vec3(.33,.29,.255));
 rk*=.55+.95*m.z;rk=mix(rk,vec3(.60,.59,.58),smoothstep(.55,.95,m.z*al1*2.1)*.7);
 float vol=smoothstep(.55,.70,fg(p*2.3+31.,O-2));rk=mix(rk,vec3(.060,.052,.050),vol*.85);
 // l'Essaim au nord : nappes violettes veinées
 float no=smoothstep(.40,.74,p.y+(fg(p*2.6+13.,O)-.5)*1.5);vec3 wv=wp(p*5.)*.35+wp(p*13.)*.10;float ve=max(ligne(gn(p*9.+wv*2.),.035),ligne(gn(p*21.+wv*4.),.06)*.6);
 rk=mix(rk,mix(vec3(.085,.040,.100),vec3(.230,.110,.260),g*.5+m.z*.6),no*.80);rk+=vec3(.20,.06,.24)*ve*no*.55;
 al=mix(oce,rk,la);al=mix(al,vec3(.52,.46,.36),smoothstep(.010,.0,abs(h-.508))*la*.30);
 float lv=ligne(gn(p*7.+wp(p*3.)*1.2+uSd),.045)*vol*la*(1.-no);em1=lv;em2=ve*no*la;
 spc=(1.-la)*.95;lnd=la*(1.-no);
#elif KIND==2
 al=pal((m.x-.30)/.42,vec3(.24,.38,.54),vec3(.46,.60,.74),vec3(.62,.72,.80),vec3(.78,.82,.86));al*=.70+.38*g;al=mix(al,vec3(.40,.35,.33),smoothstep(.54,.68,fg(p*2.3+33.,O-1))*.42);
 vec3 lc=mix(vec3(.12,.27,.44),vec3(.34,.22,.17),smoothstep(.45,.6,fg(p*1.9+50.,3)));al=mix(al,lc,m.y*.78);
 al*=1.+clamp(m.w,-.12,.12)*1.6;al=mix(al,vec3(1.),smoothstep(.0,.05,m.w)*.18);spc=.30;
#elif KIND==3
 float sd=dot(nw,L)+(fg(p*3.2+3.,O-1)-.5)*.30;
 vec3 v=vor3(p*22.);float poly=smoothstep(.0,.09,v.y-v.x);
 vec3 salt=pal((m.x-.3)/.42,vec3(.36,.24,.18),vec3(.52,.40,.31),vec3(.66,.56,.46),vec3(.76,.70,.62))*(.80+.36*m.w)*mix(1.,mix(.80,1.03,poly),uDet)*(.82+.36*g);salt=mix(salt,vec3(.55,.33,.24),m.z*.5);
 vec3 ice=pal((m.x-.3)/.42,vec3(.10,.17,.36),vec3(.22,.36,.62),vec3(.48,.64,.88),vec3(.80,.90,1.));ice=mix(ice,vec3(.08,.14,.32),m.z*.6);
 vec3 life=pal(m.y*1.3,vec3(.06,.13,.07),vec3(.17,.27,.09),vec3(.36,.40,.16),vec3(.55,.48,.27));
 al=mix(ice,salt,smoothstep(-.02,.20,sd));al=mix(al,life,exp(-sd*sd*38.)*smoothstep(.34,.52,fg(p*4.5+2.,O-1)));spc=(1.-smoothstep(-.1,.1,sd))*.5;
#elif KIND==4
 float h=m.x,la=m.y;float dp=clamp((.46-h)/.14,0.,1.);
 vec3 oce=pal(1.-dp,vec3(.008,.028,.038),vec3(.012,.055,.060),vec3(.025,.110,.095),vec3(.10,.25,.17));
 float t=(h-.46)/.20;vec3 jg=pal(t+(g-.5)*.8,vec3(.055,.130,.050),vec3(.080,.200,.062),vec3(.050,.125,.042),vec3(.20,.24,.115));jg*=.58+.95*m.z;
 float ma=smoothstep(.55,.60,fg(p*3.4+4.,O-1));jg=mix(jg,vec3(.075,.135,.105),ma*.75);jg=mix(jg,vec3(.05,.13,.13),m.w);
 al=mix(oce,jg,la);spc=max((1.-la)*.85,max(ma*.35,m.w*.6)*la);
#elif KIND==5
 // Ossane : bandes qui se cisaillent et s'enroulent, tempête rouge, petits ovales clairs
 float lt=p.y;vec3 q=rotY(p,sin(lt*9.)*.35+uT*.0015*sin(lt*13.));vec3 w1=wp(vec3(q.x*2.4,q.y*5.,q.z*2.4)+uSd)*.30;
 vec3 q2=q+w1*vec3(.9,.16,.9);vec3 w2=wp(vec3(q2.x*6.,q2.y*14.,q2.z*6.)+uSd*2.)*.12;vec3 w3=wp(vec3(q2.x*17.,q2.y*40.,q2.z*17.)+w2*6.)*.030;w2+=w3;float ly=q2.y+w2.y*.62+w1.y*.12;
 vec3 sc=normalize(vec3(cos(.6),-.3,sin(.6))),t1=normalize(cross(vec3(0,1,0),sc)),t2=cross(sc,t1);
 vec2 lq=vec2(dot(p,t1),dot(p,t2))*vec2(1.,1.75);float rr=length(lq);float on=step(0.,dot(p,sc));float ed=smoothstep(.36,.20,rr)*on;ly+=ed*(lq.y>0.?1.:-1.)*.05;
 float b1=.5+.5*sin(ly*19.+1.),b2=.5+.5*sin(ly*43.+2.6),b3=fg(vec3(q2.x*3.,ly*26.,q2.z*3.)+w2*3.,O);
 al=mix(vec3(.23,.12,.40),vec3(.56,.38,.80),smoothstep(.15,.85,b1));al=mix(al,vec3(.88,.76,.94),smoothstep(.45,1.,b2)*.42);al=mix(al,vec3(.62,.30,.52),smoothstep(.35,0.,b2)*b1*.45);
 float b4=.5+.5*sin(ly*97.+b3*5.),b5=fg(vec3(q2.x*9.,ly*70.,q2.z*9.)+w3*20.,O-1);al=mix(al,al*vec3(1.28,1.12,1.02),b4*.55);al=mix(al,vec3(.80,.62,.80),smoothstep(.60,.82,b5)*.30);al*=(.50+.62*b3+.42*b5)*1.12;al=mix(al,vec3(.30,.20,.48),smoothstep(.72,.95,abs(lt))*.7);
 float an=atan(lq.y,lq.x)+log(rr+.03)*4.5;float sw=.5+.5*sin(an*2.+(b3-.5)*7.);float sm=smoothstep(.25,.17,rr+(b3-.5)*.05)*on;
 al=mix(al,mix(vec3(.55,.13,.09),vec3(.97,.52,.34),sw*.8+.2*b3),sm);al=mix(al,vec3(.95,.84,.92),smoothstep(.055,.0,abs(rr-.235))*on*.35);
#elif KIND==6
 al=pal((m.x-.29)/.42,vec3(.22,.115,.045),vec3(.44,.29,.095),vec3(.60,.49,.20),vec3(.70,.65,.44));al*=.62+.80*m.y;al=mix(al,vec3(.38,.36,.30),smoothstep(.55,.70,fg(p*3.1+51.,O-1))*.5);al=mix(al,vec3(.17,.09,.05),smoothstep(-.03,-.11,m.w)*.85);
 al=mix(al,vec3(.78,.28,.08),smoothstep(.0,.06,m.w)*.6);al*=.86+.28*g;float pf=fg(p*2.6+W1*1.4+7.,O);al=mix(al,mix(vec3(.14,.24,.045),vec3(.022,.085,.030),smoothstep(.612,.72,pf)),m.z);spc=m.z*.9;em1=m.z;
#elif KIND==7
 float h=m.x;float cu=fg(vec3(p.x*3.,p.y*7.,p.z*3.)+wp(p*2.)*1.2,O-1);
 al=pal((h-.36)/.29,vec3(.008,.030,.120),vec3(.010,.075,.230),vec3(.016,.180,.370),vec3(.14,.62,.66));al*=.82+.36*cu;
 al=mix(al,mix(vec3(.85,.80,.64),vec3(.16,.30,.14),smoothstep(.0,.035,h-.668)),m.y);spc=1.-m.y;
#else
 float k2=m.w;float zc=smoothstep(.34,.52,m.x+(g-.5)*.20);float t=clamp((fg(p*2.3+wp(p*3.1)*.5+4.,4)-.5)*2.6+.46+(m.z-.5)*.30,0.,1.);
 vec3 cr=pal(t,vec3(.085,.165,.40),vec3(.20,.34,.60),vec3(.30,.27,.56),vec3(.52,.56,.78))*(.60+.62*k2);vec3 ne=mix(vec3(.24,.31,.48),vec3(.56,.64,.80),smoothstep(.36,.64,g));
 al=mix(ne,cr,zc*.94);al=mix(al,vec3(.62,.72,.90),m.y*.50);al=mix(al,vec3(.66,.74,.88),smoothstep(.82,.98,abs(p.y)+(g-.5)*.22)*.8);spc=.22+.62*zc;fac=(k2*.96+.02)*step(.25,zc);
#endif
}
vec3 dirOf(vec2 p){if(uFace==0)return vec3(1.,-p.y,-p.x);if(uFace==1)return vec3(-1.,-p.y,p.x);if(uFace==2)return vec3(p.x,1.,p.y);
 if(uFace==3)return vec3(p.x,-1.,-p.y);if(uFace==4)return vec3(p.x,-p.y,1.);return vec3(-p.x,-p.y,-1.);}
void main(){vec3 p=normalize(dirOf(vN));float e=clamp(uEp*1.3,.0009,.03);float hs[3];vec4 m,mm;
 vec3 e1=normalize(cross(p,abs(p.y)<.9?vec3(0,1,0):vec3(1,0,0))),e2=cross(p,e1);defo(p);
 for(int i=0;i<uN4;i++){float v=H(p+(i==1?e1*e:(i==2?e2*e:vec3(0))),mm);hs[i]=v;if(i==0)m=mm;}
 vec3 g=(e1*(hs[1]-hs[0])+e2*(hs[2]-hs[0]))/e;vec3 pt=-g*.115;
 surf(p,p,vec3(-1.,0.,0.),m); // Veyra, seule à dépendre du jour, montre toujours la même face à son étoile
 if(fac>0.)pt+=(vec3(h31(vec3(fac*91.)),h31(vec3(fac*37.,1.,2.)),h31(vec3(fac*53.,5.,3.)))-.5)*.40;
 pt-=p*dot(pt,p);cld=cloudAt(p);
 vec3 t=(vec3(h31(gl_FragCoord.xyx),h31(gl_FragCoord.yxy+7.),h31(gl_FragCoord.xyy+13.))-.5)/255.; // tramage : pas de paliers dans les tons sombres
 oA=vec4(sqrt(clamp(al,0.,1.))+t,spc);oB=vec4(sign(pt)*sqrt(min(abs(pt),1.))*.5+.5+t,lnd);oC=vec4(cld,clt,em1,em2);oZ=uvec4(rg8(oA),rg8(oB),rg8(oC),0u);}`;
    // la lumière d'un monde : ses textures cuites, son étoile, son ciel, son air ; un seul programme pour les neuf
    const FS_PLA = `#version 300 es
precision highp float;precision highp sampler3D;in vec3 vW;in vec2 vQ;out vec4 o;
uniform mat4 uVP;uniform vec3 uE,uC,uL,uLc,uAtm,uRn,uAmb,uClc,uEm1,uEm2,uFl;uniform vec2 uRr;uniform float uR,uT,uSpin,uTilt,uPass,uPx,uAtk,uFade,uAh,uDet,uCS,uCity,uSd,uSunA,uFin,uPt,uGr,uFlow,uIr;uniform int uNO;uniform vec4 uOcc[3];
uniform samplerCube uA0,uB0,uC0,uA1,uB1,uC1;uniform sampler3D uN3;
${NOISE}
vec3 rotY(vec3 p,float a){float c=cos(a),s=sin(a);return vec3(c*p.x-s*p.z,p.y,s*p.x+c*p.z);}
vec3 rotX(vec3 p,float a){float c=cos(a),s=sin(a);return vec3(p.x,c*p.y-s*p.z,s*p.y+c*p.z);}
${RINGA}
// diffusion de l'air (Rayleigh) : le bleu s'éteint d'abord, d'où le liseré bleuté et le crépuscule orangé
const vec3 BR=vec3(.16,.40,1.);
// petite image d'office, grande image en gros plan : l'une fond dans l'autre
vec4 lA(vec3 p){vec4 a=texture(uA0,p);return uGr>0.?mix(a,texture(uA1,p),uGr):a;}
vec4 lB(vec3 p){vec4 a=texture(uB0,p);return uGr>0.?mix(a,texture(uB1,p),uGr):a;}
vec4 lC(vec3 p){vec4 a=texture(uC0,p);return uGr>0.?mix(a,texture(uC1,p),uGr):a;}
// villes des mondes colonisés, allumées sur la face de nuit (trois métropoles et leurs environs)
float cityAt(vec3 p){float s=0.;
 for(int i=0;i<3;i++){float fi=float(i);vec3 c=normalize(vec3(cos(fi*2.1+uSd),-.15+.35*sin(fi*1.7+uSd),sin(fi*2.1+uSd)));
  float d=1.-dot(p,c);s+=exp(-d*320.)*1.2+exp(-d*70.)*.3;}
 s+=smoothstep(.68,.74,fbm3(p*7.+11.))*.08;
 vec3 a=vor3(p*80.),b=vor3(p*210.);float pts=exp(-a.x*a.x*70.)*step(.4,a.z)+exp(-b.x*b.x*60.)*step(.55,b.z)*.55;
 return s*pts*1.5+s*s*.05;}
// ombre d'une autre planète (éclipse), avec pénombre selon la taille apparente de l'étoile
float occl(vec3 P,vec3 L){float s=1.;for(int i=0;i<3;i++){if(i>=uNO)break;vec3 oc=uOcc[i].xyz-P;float t=dot(oc,L);if(t<=0.)continue;
  float dp=length(oc-L*t);float pw=max(t*uSunA,uOcc[i].w*.04);s*=smoothstep(uOcc[i].w-pw,uOcc[i].w+pw,dp);}return s;}
// la lumière traverse l'air : intégrée en 8 pas le long du regard, de ta à tb
vec3 scat(vec3 d,float ta,float tb,vec3 L,out vec3 tv){
 float Hh=uR*uAh;float dt=(tb-ta)/float(uN8);vec3 s=vec3(0),od=vec3(0);
 for(int i=0;i<uN8;i++){vec3 x=uE+d*(ta+dt*(float(i)+.5));float r=length(x-uC);float h=max(r-uR,0.)/Hh;float den=exp(-h*5.2)*1.55;
  float mu=dot((x-uC)/r,L);float sh=smoothstep(-.24,.08,mu);
  vec3 sunT=exp(-BR*1.6*exp(-h*2.)/(max(mu,0.)+.09));
  float dd=den*dt/Hh;od+=BR*dd;s+=dd*sh*sunT*exp(-od*.25);}
 tv=exp(-od*.3);return s*mix(BR,vec3(1.),.36);}
vec3 atmCol(){return mix(vec3(.30,.55,1.),uAtm,.6);}
float phase(vec3 d,vec3 L){float c=dot(d,L);return .5*(1.+c*c)+2.2*pow(max(c,0.),10.);}
void main(){
 vec3 d=normalize(vW-uE);vec3 oc=uE-uC;float b=dot(oc,d);vec3 cp=oc-b*d;float dm=length(cp);
 float Ra=uR*(1.+uAh);float ha=sqrt(max(Ra*Ra-dm*dm,0.));
 if(uPass<.5){
  if(dm>uR+uPx||b>0.){discard;}
  float h=uR*uR-dm*dm;float tH=h>0.?-b-sqrt(h):-b;vec3 cu=cp/max(dm,1e-4);vec3 P=h>0.?uE+d*tH:uC+cu*uR;
  vec3 n=normalize(P-uC);vec3 V=-d;vec3 L=normalize(uL-P);float nv=max(dot(n,V),0.);
  vec3 nb=rotX(n,uTilt);vec3 p=rotY(nb,uSpin);float cs=uSpin*1.18+uT*.004;vec3 pc=rotY(nb,cs);
  vec4 A,B;
  if(uFlow>0.){ // géante de gaz : les bandes glissent l'une contre l'autre, deux images décalées se relaient
   float ph=fract(uT/uFlow),w=(sin(p.y*13.)*.0045+sin(p.y*29.+1.)*.0020)*uFlow;vec3 p1=rotY(p,w*(ph-.5)),p2=rotY(p,w*(fract(ph+.5)-.5));float k=abs(2.*ph-1.);A=mix(lA(p1),lA(p2),k);B=mix(lB(p1),lB(p2),k);
  }else{A=lA(p);B=lB(p);}
  vec3 al=A.rgb*A.rgb;float spc=A.a,lnd=B.a;vec3 g=B.rgb*2.-1.;g*=abs(g);
  // de tout près, la texture s'étire : un grain fin prend le relais
  if(uFin>0.){vec4 f1=texture(uN3,p*7.),f2=texture(uN3,p*23.+f1.rgb*.12);float k=(f2.b-.5)*.62+(f1.a-.5)*.34;al*=max(1.+k*uFin*mix(.35,1.,lnd),.2);g+=(f2.rgb-.5)*.16*uFin*(1.-spc*.7);}
  g=rotX(rotY(g,-uSpin),-uTilt);g-=n*dot(g,n);vec3 ns=normalize(n+g);
  // nuages : ils se déforment lentement ; leur ombre se lit deux fois vers l'étoile
  vec3 dr=(texture(uN3,pc*.9+vec3(uT*.0011,0.,uT*.0007)).rgb-.5)*.050;vec3 tl=L-n*dot(n,L);
  vec4 Cg=lC(pc+dr);float cld=Cg.r,clt=Cg.g;vec4 Ce=lC(p);
  float cv1=0.,cv2=0.,rl=0.;if(uCS>0.){vec4 c1=lC(rotY(rotX(normalize(n+tl*.013),uTilt),cs)+dr);cv1=c1.r;rl=clamp((clt-c1.g)*2.2,-.5,.5)*uCS;cv2=lC(rotY(rotX(normalize(n+tl*.034),uTilt),cs)+dr).r;}
  vec3 nn=ns;
  // houle sur les océans : mille petits reflets
  if(uDet>0.&&spc>.5&&uIr<.5){nn=normalize(nn+(vec3(vn3(p*70.+uT*.05),vn3(p*70.+5.3-uT*.04),vn3(p*70.+9.1))-.5)*.035*uDet);}
  // au bord, la lumière se moyenne sur la largeur du pixel : le croissant ne fait plus d'escalier
  float nl=dot(n,L),di=max(dm-uPx,0.);float ndl=.45*nl+.55*dot((cu*di-d*sqrt(max(uR*uR-di*di,0.)))/uR,L);float dif=clamp((dot(nn,L)+ndl-nl)*1.04+.03,0.,1.)*smoothstep(-.09,.10,ndl);float difn=clamp(ndl*1.05+.04,0.,1.);
  float rs=1.;
  if(uRr.y>0.){float den=dot(L,uRn);if(abs(den)>1e-3){float t=-dot(P-uC,uRn)/den;if(t>0.){float rx=length(P+L*t-uC)/uR;rs=1.-.82*ringA(rx,.012);}}}
  rs*=occl(P,L);
  // ombre des nuages au sol (décalée vers l'étoile)
  float csh=1.-mix(cv1,cv2,.45)*.74*uCS;
  vec3 sunT=exp(-BR*.15*uAtk/(max(ndl,0.)+.06));
  vec3 lc=uLc*sunT*dif*rs;vec3 Hv=normalize(L+V);
  float nh=max(dot(nn,Hv),0.),nhs=max(dot(ns,Hv),0.);float sp=(uIr>.5?pow(nh,170.)*.80:pow(nhs,120.)*.13+pow(nh,400.)*.20*uDet+pow(nhs,26.)*.060+pow(nhs,7.)*.024)*spc*step(0.,ndl)*rs;
  vec3 col=al*lc*csh*(1.-cld*.35);
  // lumière du ciel : la face de nuit garde un modelé, teinté par la nébuleuse et par l'air du monde
  vec3 amb=uAmb*2.3*(.50+.50*dot(ns,V))+uAmb*atmCol()*pow(1.-nv,3.)*3.2*uAtk;
  // vu de loin, un monde côté nuit reste un monde : un contre-jour doux de la nébuleuse, qui s'efface en gros plan
  vec3 fl=uFl*(.30+.70*max(dot(ns,V),0.))*(.62+.38*smoothstep(-.9,.3,ndl));amb+=fl;
  col+=al*(1.-.55*al)*amb+amb*.05;
  {vec3 ps=vec3(0.);for(int i=0;i<uNO;i++){vec3 od=uOcc[i].xyz-P;float dl=max(length(od),1e-3);float k=min(1.,uOcc[i].w*uOcc[i].w/(dl*dl)*160.);
   vec3 Lo=normalize(uL-uOcc[i].xyz);float ph=.5+.5*dot(Lo,-od/dl);ps+=vec3(max(dot(ns,od/dl),0.)*k*ph);}
   col+=al*uLc*ps*.06;}
  col+=uLc*sunT*sp*(1.-cld)*csh;
  float fr=.02+.98*pow(clamp(1.-dot(nn,V),0.,1.),5.);col+=atmCol()*(uLc*dif*.22+amb)*fr*spc*(1.-cld);
  if(uIr>.5&&B.a<.5){float ir=dot(nn,V);col+=(.5+.5*cos(6.2831*(ir*2.2+vec3(0.,.33,.67))))*sp*1.5;}
  float night=smoothstep(.1,-.14,ndl);
  col+=(uEm1*Ce.b*(1.1+.5*sin(uT*.6+al.g*60.))+uEm2*Ce.a)*(1.-difn*.8)*(1.-cld*.85);
  if(uCity>0.&&night*lnd>.01){col+=vec3(1.,.7,.36)*cityAt(p)*lnd*night*(1.-cld*.7)*1.25*uCity;}
  // nuages modelés : leur bord côté étoile s'éclaire, l'autre s'ombre
  float md=uCS>0.?clamp((cld-cv1)*1.35+(cld-cv2)*.55,-.48,.60):0.;
  col=mix(col,uClc*(uLc*sunT*difn*rs*(.30+.36*clt+md*.58+rl*.62)+amb*1.1),cld);
  // l'air vu à travers : surface un peu voilée, lumière diffusée par-dessus
  vec3 tv;vec3 Lc=normalize(uL-uC);vec3 sc=scat(d,max(0.,-b-ha),tH,Lc,tv);
  col=col*mix(vec3(1.),tv,min(1.,uAtk))+atmCol()*uLc*sc*phase(d,Lc)*uAtk*.40;
  col+=mix(uAtm,vec3(1.),.25)*pow(1.-nv,2.6)*uPt*.16*uAtk; // de loin, l'air dessine le tour du monde
  float cov=clamp((uR-dm)/uPx+.5,0.,1.);
  vec4 cl=uVP*vec4(P,1.);gl_FragDepth=cl.z/cl.w*.5+.5;
  o=vec4(col*cov*uFade,cov);return;}
 {vec4 cl=uVP*vec4(uE+d*(max(-b,0.)-uR*.05),1.);gl_FragDepth=b<0.?cl.z/cl.w*.5+.5:gl_FragCoord.z;}
 float hors=1.-clamp((uR-dm)/uPx+.5,0.,1.);float x=max((dm-uR)/uR,0.);bool inside=length(oc)<Ra;
 if(hors<=0.||(b>0.&&!inside)){o=vec4(0);return;}
 vec3 L=normalize(uL-uC);vec3 col=vec3(0);
 if(dm<Ra){vec3 tv;vec3 sc=scat(d,max(0.,-b-ha),-b+ha,L,tv);col+=atmCol()*uLc*sc*phase(d,L)*uAtk*(.80-.22*uDet)*(1.+uPt*.45);col+=atmCol()*uAmb*exp(-x/uAh*3.)*1.2*uAtk;}
 vec3 n=cp/dm;float lit=smoothstep(-.35,.55,dot(n,L));
 float g=exp(-x*7.)*lit*.055*uAtk;
 float fw=pow(max(dot(d,L),0.),6.)*exp(-x*14.)*1.6*uAtk;
 col+=uAtm*uLc*(g+fw)+uAtm*exp(-x*9.)*uPt*.055*uAtk;
 o=vec4(col*uFade*hors,0.);}`;
    // anneaux de glace de Celean : un disque dans le plan de l'équateur, ombre de la planète
    const FS_RING = `#version 300 es
precision highp float;in vec3 vW;in vec2 vQ;out vec4 o;
uniform vec3 uE,uC,uL,uLc,uRn,uAmb;uniform float uR,uFade,uSd;
${NOISE}
${RINGA}
void main(){float rx=length(vQ)*2.35;float fw=fwidth(rx);float a=ringA(rx,fw);if(a<.004)discard;
 vec3 L=normalize(uL-vW);vec3 oc=vW-uC;float b=dot(oc,L);float c=dot(oc,oc)-uR*uR;float hh=b*b-c;
 float sh=(b<0.)?smoothstep(-uR*uR*.05,uR*uR*.10,hh):0.;sh=1.-sh*.97;
 vec3 V=normalize(uE-vW);float cv=dot(V,L);
 // de près : des blocs de glace qui scintillent
 float an=atan(vQ.y,vQ.x);float gr=1.;float kg=1.-smoothstep(.0008,.004,fw);if(kg>0.){vec2 g=vec2(rx*420.,an*420.*rx*.32);gr=mix(1.,.78+.44*h21(floor(g)),kg);}
 float same=step(0.,dot(uRn,L)*dot(uRn,V));float dif=mix(.34*(1.-a*.5),.62+.38*abs(dot(uRn,L)),same);
 float fwd=pow(max(-cv,0.),9.)*1.9*(1.-a*.4),bk=pow(max(cv,0.),12.)*.35;
 float tn=rn(rx*9.+2.);vec3 base=mix(mix(vec3(.55,.60,.68),vec3(.93,.90,.84),smoothstep(.2,.75,tn)),vec3(.80,.86,.96),smoothstep(1.98,2.1,rx)*.6);
 vec3 col=base*gr*(uLc*(dif+fwd+bk)*sh+uAmb*1.2);
 float al=1.-exp(-a*(1.2+4.2*a));col*=.32+.50*smoothstep(.10,.95,a);o=vec4(col*al*uFade,al*uFade);}`;
    // portes de saut : ouvrage blindé, éclairé par l'étoile, qui se porte ombre à lui-même ; feux de position éteints (porte inactive)
    const VS_GATE = `#version 300 es
in vec3 aP;in vec3 aN;in vec2 aU;uniform mat4 uVP;uniform vec3 uO,uX,uY,uZ;uniform float uS;out vec3 vW,vNl,vP;flat out vec2 vU;
void main(){vP=aP;vNl=aN;vW=uO+(uX*aP.x+uY*aP.y+uZ*aP.z)*uS;vU=aU;gl_Position=uVP*vec4(vW,1.);}`;
    const VS_GS = `#version 300 es
in vec3 aP;void main(){gl_Position=vec4(aP.xy/1.95,aP.z/1.05,1.);}`;
    const FS_GS = `#version 300 es
precision mediump float;void main(){}`;
    const FS_GATE = `#version 300 es
precision highp float;precision highp sampler3D;precision highp sampler2DShadow;in vec3 vW,vNl,vP;flat in vec2 vU;out vec4 o;
uniform vec3 uE,uL,uLc,uGc,uAmb,uX,uY,uZ,uPA,uPB,uPC;uniform vec4 uDu;uniform float uT,uFade,uSel,uS,uAg;uniform samplerCube uSky;uniform sampler3D uGA;uniform sampler2DShadow uGS;
${NOISE}
float oc(vec3 p,float l){return textureLod(uGA,vec3(p.xy/3.8+.5,p.z/1.9+.5),l).r;}
vec3 ciel(vec3 d,float l){const vec3 AX=vec3(.284,.947,.151);float c=cos(uAg),s=sin(uAg);vec3 k=textureLod(uSky,d*c+cross(AX,d)*s+AX*dot(AX,d)*(1.-c),l).rgb;k*=k*2.;return uPA*k.r+uPB*k.g+uPC*k.b;}
// panneaux : grandes tôles recoupées au hasard ; rend l'écart signé au joint le plus proche (xy) et le numéro de la tôle (z)
vec3 tole(vec2 u){vec2 c=floor(u),f=u-c;float h=h21(c+3.1),k=.32+.36*h21(c+9.7);vec2 a=vec2(0),b=vec2(1);
 if(h<.42){if(f.x<k){b.x=k;}else{a.x=k;c+=.37;}}else if(h<.80){if(f.y<k){b.y=k;}else{a.y=k;c+=.61;}}
 vec2 lo=f-a,hi=b-f;return vec3(lo.x<hi.x?lo.x:-hi.x,lo.y<hi.y?lo.y:-hi.y,h21(c+17.3));}
void main(){int K=int(vU.y+.5);vec3 nl=normalize(vNl);vec3 V=normalize(uE-vW);vec3 Vl=vec3(dot(V,uX),dot(V,uY),dot(V,uZ));if(dot(nl,Vl)<0.)nl=-nl;vec3 ng=nl;
 float r=length(vP.xy),an=atan(vP.y,vP.x);vec3 R=vec3(vP.xy/max(r,1e-3),0.),T=vec3(-R.y,R.x,0.),Z=vec3(0,0,1);float px=max(length(fwidth(vP)),1e-5);
 // repère de la face : sur l'anneau, les tôles suivent la courbe
 float aR=abs(dot(nl,R)),aT=abs(dot(nl,T)),aZ=abs(nl.z);vec2 uv;vec3 U1,V1;if(aZ>aR&&aZ>aT){uv=vec2(an*1.0,r);U1=T;V1=R;}else if(aR>aT){uv=vec2(an*1.0,vP.z);U1=T;V1=Z;}else{uv=vec2(r,vP.z);U1=R;V1=Z;}
 vec3 A=tole(uv*vec2(5.4,5.2)+vU.y*3.7),B=tole(uv*vec2(17.,19.)+A.z*31.);float fa=1.-smoothstep(.006,.030,px),fb=1.-smoothstep(.0015,.0090,px);
 vec2 ja=vec2(1)-smoothstep(vec2(.004),vec2(.022),abs(A.xy)),jb=vec2(1)-smoothstep(vec2(.008),vec2(.045),abs(B.xy));float sa=max(ja.x,ja.y)*fa,sb=max(jb.x,jb.y)*fb*step(.62,fract(A.z*7.)),na=1.-smoothstep(.0009,.0032,px),nb=1.-smoothstep(.0006,.0022,px),mat=max(sa*(1.-na),sb*(1.-nb)); // un joint plus fin qu'un pixel garde son trait sombre, pas l'éclat de son biseau
 nl=normalize(nl+(U1*sign(A.x)*ja.x+V1*sign(A.y)*ja.y)*-.42*fa*na+(U1*sign(B.x)*jb.x+V1*sign(B.y)*jb.y)*-.20*fb*nb*step(.62,fract(A.z*7.))+(U1*(h21(vec2(A.z,1.))-.5)+V1*(h21(vec2(A.z,2.))-.5))*.035);
 vec3 n=normalize(uX*nl.x+uY*nl.y+uZ*nl.z),L=normalize(uL-vW);
 // usure : la peinture part sur les arêtes et par plaques, l'acier dessous brille davantage
 float u1=vn3(vP*13.+3.),u2=vn3(vP*41.),u3=vn3(vP*120.)*fb+.5*(1.-fb);float us=smoothstep(.60,.78,u1*.45+u2*.35+u3*.20+(A.z-.5)*.10);
 vec3 acier=mix(vec3(.118,.125,.138),vec3(.205,.212,.224),A.z*.65+B.z*.35*fb)*mix(vec3(1),vec3(1.06,.93,.80),step(.80,fract(A.z*13.))*.8);
 vec3 clair=mix(vec3(.36,.365,.37),vec3(.52,.515,.50),A.z*.7+B.z*.3*fb);vec3 base=acier;float ro=mix(.30,.52,fract(A.z*5.)),me=.75;
 if(K==5){base=mix(clair,acier*1.1,us);ro=mix(.58,.36,us);me=mix(.15,.8,us);}else if(K==4){base=acier*.42;ro=.55;me=.5;}else if(K==6){base=mix(uGc*vec3(.42,.40,.42)+.03,acier,us*.9);ro=.5;me=.2;}
 else if(K==3){base=vec3(.020,.024,.032);ro=.16;me=.1;}else if(K==1){base=vec3(.10,.05,.03);ro=.3;me=.1;}
 else if(K==2){vec2 w=fract(uv*vec2(58.,46.));float g=step(.18,w.x)*step(.30,w.y)*fb;base=mix(acier*.8,vec3(.012,.016,.022),g);ro=mix(.45,.08,g);me=mix(.7,.0,g);}
 base*=1.-.55*sa-.30*sb;base*=.84+.32*u2;
 // poussière du système : elle s'accroche aux creux et aux faces tournées vers le large
 float du=uDu.a*smoothstep(.35,.85,u1*.55+u2*.25+.30*max(nl.z,0.)+.22*(1.-abs(nl.z)));base=mix(base,uDu.rgb,du);ro=mix(ro,.85,du);me*=1.-du;
 ro=mix(ro,.78,smoothstep(.012,.06,px));
 // recoins (petit volume) et ombre portée de l'étoile
 vec3 q=vP+ng*.045;float ao=1.-clamp(oc(q,.6)*.42+oc(vP+ng*.10,1.4)*.62+oc(vP+ng*.20,2.3)*.95-.10,0.,.92);
 vec3 sp0=vec3(vP.xy/1.95*.5+.5,vP.z/1.05*.5+.5)-vec3(0,0,.0022);sp0.xy+=ng.xy*.0016;float om=0.;for(int i=0;i<uN8;i++){float a=float(i)*2.399+u3*6.;om+=texture(uGS,sp0+vec3(cos(a),sin(a),0.)*sqrt(float(i)+.5)*.00075);}om/=float(uN8);
 vec3 H=normalize(L+V);float nd=max(dot(n,L),0.),nh=max(dot(n,H),0.),nv=max(dot(n,V),.02);float a2=ro*ro;a2*=a2;float dn=nh*nh*(a2-1.)+1.,D=min(a2/(3.1416*dn*dn),24.),k=(ro+1.);k=k*k*.125;float G=1./((nd*(1.-k)+k)*(nv*(1.-k)+k));
 vec3 F0=mix(vec3(.04),base*1.5+.10,me);float f5=1.-nv;f5=f5*f5*f5*f5*f5;vec3 F=F0+(1.-F0)*f5;
 vec3 S=uLc*nd*om;vec3 col=base*(1.-me*.55)*S*1.15+min(D*G*.25,mix(5.,2.4,smoothstep(.002,.010,px)))*(1.-.9*mat)*F0*S*1.3;
 // le ciel éclaire le côté nuit et se reflète dans l'acier ; la lumière de l'étoile rebondit dans les creux
 vec3 rf=reflect(-V,n);float wr=.5+.5*dot(n,L);vec3 am=mix(vec3(dot(uAmb,vec3(.33))),uAmb,.62)*(.30+1.0*wr*wr);vec3 cd=ciel(n,7.)*1.9+am*1.7,cr=ciel(rf,ro*7.)*1.7+am*.9;col+=(base*cd*(1.-me*.5)+cr*F*1.25*mix(.35,1.,ao))*ao;col+=base*uLc*.045*ao*(.6+.4*dot(n,-uZ));
 // liseré d'étoile : vue à contre-jour, la structure se découpe
 float bk=max(dot(-V,L),0.);col+=uLc*pow(bk,6.)*f5*1.1*ao*ao*om*smoothstep(.0,.30,nd)*(1.-.8*smoothstep(.004,.03,px));
 // veilles : les émetteurs gardent un souffle de la couleur du système ; les feux de position battent à peine
 if(K==3)col+=uGc*(.030+.020*sin(uT*.6+vU.x*2.)+.10*uSel);if(K==1){float le=pow(nv,3.);col=col*.5+mix(vec3(.75,.16,.03),vec3(1.,.62,.30),le)*(.12+le*.9)*(.30+.70*pow(.5+.5*sin(uT*1.1+vU.x*3.),6.))*2.4;}
 col+=uGc*uSel*(.012+.10*f5);o=vec4(col*uFade,1.);}`;
    // reste de champ dans l'anneau d'une porte éteinte : un film à peine visible, qui ondule (D401)
    const FS_HALO = `#version 300 es
precision highp float;in vec3 vW;in vec2 vQ;out vec4 o;uniform vec3 uGc;uniform float uT,uFade,uSel;
${NOISE}
void main(){float r=length(vQ)*1.6;if(r>.80)discard;float an=atan(vQ.y,vQ.x),pu=.6+.4*sin(uT*1.1);
 vec2 q=vQ*1.6;float a=vn3(vec3(q*2.2,uT*.05)),b=vn3(vec3(q*5.5+a*2.2,uT*.09+4.)),c=vn3(vec3(q*13.+b*2.,uT*.12));float fi=pow(1.-abs(b*2.-1.),5.)*(.4+.6*c);
 float g=smoothstep(.10,.78,r)*(.006+.040*fi*a)+exp(-(.80-r)*26.)*(.050+.030*pu)*(.35+.65*b);
 g*=1.+uSel*1.3;o=vec4(uGc*g*uFade,0.);}`;
    const CEIN = `// densité d'une ceinture : grandes masses, grumeaux, sillons fins ; le bruit en volume se referme sans couture autour de l'étoile
float cein(sampler3D n3,float x,float a,float si,float l){vec4 b=textureLod(n3,vec3(a*5.,x*.10+si,.21),l),c=textureLod(n3,vec3(a*19.+b.g*.10,x*.42,.63),l),s=textureLod(n3,vec3(a*3.+si,x*.70,.42),l);
 float d=b.r*.52+c.r*.42+s.a*.16,g=smoothstep(.30,.72,textureLod(n3,vec3(a*3.+si,.77,si),2.).r);x*=mix(1.35,.72,g);
 return exp(-x*x*.85)*(.10+1.55*pow(smoothstep(.38,.86,d),1.35))*mix(.38,1.45,g);}`;
    // plan d'un système : poussière d'Orvande, voile de la ceinture d'Hélia, puis la brume au-delà des portes (D116, D148)
    const VS_SYS = `#version 300 es
in vec2 aP;uniform mat4 uVP;uniform vec3 uC;uniform float uY,uSz;out vec2 vP;
void main(){vP=aP*uSz;gl_Position=uVP*vec4(uC.x+vP.x,uC.y+uY,uC.z+vP.y,1.);}`;
    const FS_SYS = `#version 300 es
precision highp float;in vec2 vP;out vec4 o;
precision highp sampler3D;
uniform float uT,uSim,uGR,uFade,uK,uSR,uKN;uniform vec3 uLc,uC,uE;uniform vec4 uPS[3];uniform sampler3D uN3;
${NOISE}
${CEIN}

// plan d'un système : la poussière que l'étoile éclaire ; chaque planète y laisse une traînée d'ombre
void main(){float r=length(vP),th=atan(vP.y,vP.x);vec3 W=uC+vec3(vP.x,0.,vP.y);vec3 V=W-uE;float dv=length(V);V/=dv;
 vec3 L=(uC-W)/max(r,1e-3);float fwd=pow(max(dot(V,L),0.),6.)*1.6+.55;float gz=min(1./max(abs(V.y),.08),5.);
 float fw=fwidth(r);float sh=1.,cl=1.;
 for(int i=0;i<3;i++){vec3 oc=uPS[i].xyz-W;float R=uPS[i].w;if(R<=0.)continue;float t=dot(oc,L);cl*=smoothstep(R*.96,R*1.7,length(oc));if(t<=0.)continue;
  float dp=length(oc-L*t);float pw=max(t*uSR/max(r,1.),R*.08);sh*=mix(1.,smoothstep(R-pw,R+pw*.7,dp),exp(-t/(R*22.)));}
 vec3 col=vec3(0);float fall=1./(1.+r*r/16000.);
 if(uK>.5&&uK<1.5){
  // Orvande : le disque de poussière rouge, en spires fines, plus chaud près de l'étoile
  float sw=th-log(r+20.)*2.3+uSim*.02;vec2 q=vec2(cos(sw),sin(sw))*r;
  float d=fbm(q*.021+3.)*.55+fbm(q*.062+9.)*.30+fbm(q*.17)*.15*(1.-smoothstep(1.,4.,fw));float dens=smoothstep(.36,.80,d);dens=dens*.65+dens*dens*.8;
  float gap=1.-.75*exp(-pow((r-92.)/9.,2.))-.75*exp(-pow((r-150.)/11.,2.))-.7*exp(-pow((r-228.)/14.,2.));
  dens*=smoothstep(34.,70.,r)*(1.-smoothstep(205.,312.,r))*gap;
  col+=mix(vec3(1.,.20,.07),vec3(1.,.52,.22),exp(-r/75.))*dens*.40*(.30+1.5*exp(-r/95.))*uLc*min(gz,2.6)*fwd;
 }else{
  float zo=(.35+.65*fbm(vP*.02+uK*3.))*smoothstep(40.,95.,r)*(1.-smoothstep(uGR*.55,uGR*.8,r));
  col+=uLc*mix(vec3(1.,.80,.58),vec3(.55,.75,1.),step(1.5,uK))*zo*.030*fall*2.2*gz*fwd;}
 // ceintures : la lumière se diffuse dans la poussière ; de tout près, la nappe s'efface et laisse la place aux cailloux
 float pres=smoothstep(24.,190.,dv),gzc=min(gz,2.6);
 if(uK<.5&&abs(r-288.)<46.){float x=(r-288.)/15.;float a=th/6.2831853-uKN*pow(288.,-1.5)*uSim/24.;col+=uLc*vec3(1.,.74,.50)*cein(uN3,x,a,.13,max(log2(fw*2.8),0.))*.150*gzc*fwd*pres;}
 {float w=uGR*.052,x=(r-uGR*.86)/w;if(abs(x)<3.){float a=th/6.2831853-uKN*pow(uGR*.86,-1.5)*uSim/24.;vec3 tc=uK<.5?vec3(.90,.72,.54):(uK<1.5?vec3(.92,.60,.42):vec3(.60,.78,1.));
  col+=uLc*tc*cein(uN3,x,a,.37+uK*.21,max(log2(fw*42./w),0.))*(uK>1.5?.185:.160)*gzc*fwd*pres;}}
 o=vec4(col*sh*cl*uFade,0.);}`;
    // points : cailloux des ceintures (relief éclairé) et poussières
    const VS_RK = `#version 300 es
precision highp sampler3D;in vec4 aP;in vec4 aC;uniform mat4 uVP;uniform sampler3D uN3;uniform float uGRs[3];uniform vec3 uSC[3],uLC[3],uRC[3];uniform float uSK[3];uniform float uSim,uPx,uMode,uFade,uMx;uniform vec3 uBR,uBU,uBB,uE;
out vec3 vC,vL;out float vSd,vA;${CEIN}
void main(){int s=int(aC.x+.5);vec3 C=uSC[s];float an=aP.y+6.2831853*uSK[s]*pow(aP.x,-1.5)*uSim/24.;
 vec3 w=C+vec3(cos(an)*aP.x,aP.z,sin(an)*aP.x);vec4 c=uVP*vec4(w,1.);gl_Position=c;
 float px=aP.w*uPx/max(c.w,.1);vSd=aC.y;vec3 ld=normalize(C-w);vL=vec3(dot(ld,uBR),dot(ld,uBU),dot(ld,uBB));
 if(uMode<.5){if(px<.12||px>uMx){gl_Position=vec4(2.,2.,2.,1.);}gl_PointSize=clamp(px,1.,26.);vA=min(1.,px*px*1.1);vC=uRC[s]*(.5+.7*aC.y)*uLC[s]*1.5;}
 else{float he=step(aP.x,uGRs[s]*.72)*step(float(s),.5);float r0=mix(uGRs[s]*.86,288.,he),w=mix(uGRs[s]*.052,15.,he);
  float dn=cein(uN3,(aP.x-r0)/w,aP.y/6.2831853,he>.5?.13:.37+float(s)*.21,1.);float sz=clamp(px*2.,1.3,3.2);gl_PointSize=sz;float fw=.55+1.5*pow(max(dot(normalize(w-uE),ld),0.),5.);
  vA=aC.w*min(1.,max(px*px*4./(sz*sz),px*1.7)+.05)*min(1.,3./sz);vA*=(.18+1.75*dn)*mix(1.,.42,smoothstep(.45,1.5,px));vC=uLC[s]*(s==0?vec3(1.,.82,.63):(s==1?vec3(.92,.74,.60):vec3(.78,.90,1.)))*fw*vA*uFade;}}`;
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
out vec3 vW,vN,vC,vO;flat out int vS;out float vD;
vec3 rr(vec3 v,vec3 k,float a){return v*cos(a)+cross(k,v)*sin(a)+k*dot(k,v)*(1.-cos(a));}
void main(){float sd=aJ.x;int s=int(aJ.y+.5);vS=s;vD=fract(sd*7.7)*20.;vO=aV;
 vec3 ax=normalize(vec3(sin(sd*12.9),cos(sd*7.3),sin(sd*3.1+1.)));float an=sd*6.2831+uT*(.04+.12*fract(sd*13.));
 vec3 sc=vec3(1.+.7*fract(sd*3.7),.55+.45*fract(sd*5.3),.72+.5*fract(sd*9.1));
 vec3 w=aI.xyz+rr(aV*sc,ax,an)*aI.w*.5;vW=w;vN=rr(aNm/sc,ax,an);vC=uRC[s]*(.55+.6*fract(sd*17.));gl_Position=uVP*vec4(w,1.);}`;
    const FS_RM = `#version 300 es
precision highp float;in vec3 vW,vN,vC,vO;flat in int vS;in float vD;out vec4 o;uniform vec3 uSC[3],uLC[3],uE,uAmb;uniform float uFade;
${NOISE}
${NOISE2}
void main(){vec3 n=normalize(vN);vec3 V=normalize(uE-vW);if(dot(n,V)<0.)n=-n;
 vec3 sc=vS==0?uSC[0]:(vS==1?uSC[1]:uSC[2]);vec3 lc=vS==0?uLC[0]:(vS==1?uLC[1]:uLC[2]);
 // grain et fractures de la roche : pente d'un bruit posé sur le caillou
 float e=.02;float h0=rg(vO*2.3+vD,4);vec3 g=vec3(rg((vO+vec3(e,0,0))*2.3+vD,4)-h0,rg((vO+vec3(0,e,0))*2.3+vD,4)-h0,rg((vO+vec3(0,0,e))*2.3+vD,4)-h0)/e;g-=n*dot(g,n);n=normalize(n-g*.22);
 vec3 L=normalize(sc-vW);float dif=max(dot(n,L),0.);float rim=pow(clamp(1.-dot(n,V),0.,1.),3.);
 vec3 al=mix(vec3(dot(vC,vec3(.33))),vC,.45)*(.35+.95*h0)*mix(vec3(.92,.96,1.04),vec3(1.10,.94,.80),vn3(vO*1.7+vD));
 float dos=pow(max(dot(-V,L),0.),2.);vec3 col=al*lc*dif*1.35+al*(uAmb*4.+lc*.11)+lc*rim*(dif*.10+dos*.20)+uAmb*rim*.5;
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
void main(){vec2 p=gl_PointCoord-.5;float d=length(p)*2.;float a=(exp(-d*d*9.)*1.25+.16*exp(-d*d*1.8))*max(0.,1.-d*d);o=vec4(vC*a,0.);}`;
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
 else{float e=pow(1.-min(abs(q.x),1.),3.5);a=exp(-q.y*q.y*18.)*e*.75;}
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
    const FS_SKB = `#version 300 es
precision highp float;precision highp sampler3D;in vec2 vN;out vec4 o;uniform int uFace,uOb,uNl,uNs,uNj;uniform float uSd,uEt,uRe,uCo;uniform sampler3D uN3;uniform vec4 uLu[12];
// le ciel, cuit une fois dans un cube : une nébuleuse en volume, éclairée de l'intérieur par des amas d'étoiles chaudes.
// poussière éclairée (r), gaz chaud des cavités (v), Voie lactée (b), transparence (a)
vec3 dirOf(vec2 p){if(uFace==0)return vec3(1.,-p.y,-p.x);if(uFace==1)return vec3(-1.,-p.y,p.x);if(uFace==2)return vec3(p.x,1.,p.y);
 if(uFace==3)return vec3(p.x,-1.,-p.y);if(uFace==4)return vec3(p.x,-p.y,1.);return vec3(-p.x,-p.y,-1.);}
float hs(vec2 p){vec3 q=fract(vec3(p.xyx)*.1031);q+=dot(q,q.yzx+33.33);return fract((q.x+q.y)*q.z);}
vec4 tx(vec3 p){return textureLod(uN3,p,0.);}
// lecture lissée : sans elle, les grandes masses montrent les facettes de la petite texture
vec4 tl(vec3 p){vec3 x=p*64.-.5,i=floor(x),f=x-i;f=f*f*f*(f*(f*6.-15.)+10.);return textureLod(uN3,(i+f+.5)/64.,0.);}
// densité : grandes masses près du plan de la Voie lactée, creusées autour des amas (la cavité s'ouvre vers nous), rongées en piliers
const vec3 AX=vec3(.284,.947,.151);
// le bruit est tourné de travers, à deux angles différents : sinon les grandes masses ont des bords droits, en boîte
const mat3 MR=mat3(0.,.80,.60,-.80,.36,-.48,-.60,-.48,.64),MS=mat3(.36,.48,-.80,-.80,.60,0.,.48,.64,.60);
float dn(vec3 p,int fin){float R=length(p);vec4 a=tl(MR*p*.23+uSd);vec3 w=a.rgb-.5;vec3 m=(p*uEt+AX*dot(p,AX)*(1.-uEt))*1.25+w*uRe;m=MS*m;vec4 b=tl(m*.60+uSd*2.);
 float lb=dot(p,AX)/R+.37+w.b*.45+(b.b-.5)*.20;float ba=exp(-lb*lb/.055);
 float dm=9.;for(int i=0;i<uNl;i++){vec3 q=p-uLu[i].xyz;vec3 lh=normalize(uLu[i].xyz);float ax=dot(q,lh);q-=lh*ax*(ax<0.?.80:.55);q=q*.60+AX*dot(q,AX)*.75;dm=min(dm,dot(q,q)/(uLu[i].w*uLu[i].w));}
 float cv=sqrt(dm)-(b.r-.5)*1.05-(b.a-.5)*.45-(a.r-.5)*.95;float cr=smoothstep(.10,.62,cv);
 float s=((b.r-.5)*1.25+(a.r-.5)*.85+ba*.50-uCo+exp(-(cv-.46)*(cv-.46)*16.)*.20)*cr;if(fin==0)return clamp(s*3.,0.,1.);if(s<-.16)return 0.;
 vec4 c=tx(m*1.75+(b.rgr-.5)*.34),e=tx(m*4.9+(c.rgr-.5)*.22),g=tx(m*12.3+(e.rgr-.5)*.12);
 s+=((c.r-.5)*.60+(c.a-.55)*.34+(e.r-.5)*.34+(e.a-.55)*.16+(g.r-.5)*.20)*cr;return clamp(s*6.,0.,1.)+smoothstep(-.13,.10,s)*.035*cr;}
void main(){vec3 d=normalize(dirOf(vN));float t0=.80,t1=3.1;float dt=(t1-t0)/float(uOb),j0=hs(gl_FragCoord.xy+float(uFace)*31.),j=j0,Tm=0.;vec3 em=vec3(0);
 for(int n=0;n<uNj;n++){j=fract(j0+float(n)/float(uNj));float T=1.;
 for(int i=0;i<uOb;i++){vec3 p=d*(t0+dt*(float(i)+j));float r=dn(p,1);
  float I=0.,mx=0.,ne=9.,fl=1.;float dv=0.;vec3 lp=vec3(0);for(int k=0;k<uNl;k++){vec3 q=uLu[k].xyz-p;float d2=dot(q,q),v=uLu[k].w*uLu[k].w/(d2+.42);I+=v;lp+=q*v*v;if(v>mx){mx=v;ne=d2;fl=uLu[k].w;dv=dot(q,d);}}
  float l=sqrt(ne);
  // gaz chaud qui remplit la cavité, surtout derrière les amas : la poussière du premier plan garde sa couleur
  {vec4 g0=tx(p*.5+uSd),ga=tx(p*1.1+(g0.rgb-.5)*.6);em.g+=T*dt*mix(.22,1.,smoothstep(.30,-.25,dv))*exp(-ne/(fl*fl)*1.3)*(.16+1.5*smoothstep(.34,.78,ga.r*.6+ga.a*.4))*1.05;}
  if(r>.004){vec3 u=normalize(lp+1e-4);float s=0.,w=0.,h=.010;for(int k=0;k<uNs;k++){w+=h*(.6+.4*j);s+=dn(p+u*min(w,l*.9),k<uNs/2?1:0)*h;h*=uNs<7?2.2:1.55;}
   float sh=exp(-s*30.)*.96+.05*exp(-s*3.);float al=1.-exp(-r*dt*70.);
   em.r+=T*al*(I*sh*.40+.040);em.g+=T*al*I*sh*exp(-l*3.)*.10;T*=1.-al;}
  if(T<.01)break;}
 Tm+=T;}
 em/=float(uNj);float T=Tm/float(uNj);
 // la Voie lactée au fond : étoiles fondues, serrées, coupées par la poussière du premier plan
 vec4 a=tx(d*.62+uSd*.7),b=tx(d*1.7+(a.rgb-.5)*.35),c=tx(d*4.9+(b.rgb-.5)*.3);float lb=dot(d,AX)+.37+(a.b-.5)*.30;
 float wi=exp(-lb*lb/.085),co=exp(-lb*lb/.016);float st=wi*(.10+.26*smoothstep(.35,.75,b.r))+co*(.16+.60*smoothstep(.34,.80,b.r*.5+c.r*.5));
 st*=1.-.62*smoothstep(.50,.86,b.a*.6+c.a*.4)*co;em.b+=T*st*.46;
 em/=1.+em*.45;vec3 e=clamp(em*.5,0.,1.);o=vec4(sqrt(e)+(fract(j*7.13+vN.x*91.7)-.5)/255.,T);}`;
    // le ciel est calculé avec un peu de hasard par point : un seul lissage à la fin, qui s'arrête aux bords des nuages, enlève le grain de sable (D757)
    const FS_LS = `#version 300 es
precision highp float;in vec2 vN;out vec4 o;uniform int uFace,uQ16;uniform float uPa;uniform samplerCube uSky;
vec3 dirOf(vec2 p){if(uFace==0)return vec3(1.,-p.y,-p.x);if(uFace==1)return vec3(-1.,-p.y,p.x);if(uFace==2)return vec3(p.x,1.,p.y);
 if(uFace==3)return vec3(p.x,-1.,-p.y);if(uFace==4)return vec3(p.x,-p.y,1.);return vec3(-p.x,-p.y,-1.);}
vec4 l(vec2 e){return textureLod(uSky,dirOf(vN+e*uPa),0.);}
void main(){vec4 g=(l(vec2(1.,.5))+l(vec2(-.5,1.))+l(vec2(-1.,-.5))+l(vec2(.5,-1.)))*.25;vec4 s=vec4(0);float w=0.;
 for(int i=0;i<uQ16;i++){float f=float(i),r=sqrt((f+.5)/16.)*3.1,a=f*2.39996;vec4 q=l(vec2(cos(a),sin(a))*r),d=q-g;float k=exp(-dot(d,d)*150.-r*r*.16);s+=q*k;w+=k;}
 o=w>.02?s/w:g;}`;
    const FS_N3 = `#version 300 es
precision highp float;in vec2 vN;out vec4 o;uniform float uZ;uniform int uN8,uN27;
// bruit en volume, cuit une fois, qui se répète sans couture : nuages (r), cellules (v), détail (b), crêtes (a)
vec3 hh(vec3 p,float n){p=mod(p,n);p=fract(p*vec3(.1031,.1030,.0973));p+=dot(p,p.yxz+33.33);return fract((p.xxy+p.yxx)*p.zyx);}
float g3(vec3 p,float n){vec3 i=floor(p),f=fract(p),u=f*f*f*(f*(f*6.-15.)+10.);float s=0.;
 for(int k=0;k<uN8;k++){vec3 c=vec3(k&1,(k>>1)&1,(k>>2)&1);vec3 w=mix(1.-u,u,c);s+=dot(hh(i+c,n)*2.-1.,f-c)*w.x*w.y*w.z;}return s;}
float wo(vec3 p,float n){vec3 i=floor(p),f=fract(p);float m=9.;for(int k=0;k<uN27;k++){vec3 g=vec3(k%3,(k/3)%3,k/9)-1.;vec3 r=g+hh(i+g,n)-f;m=min(m,dot(r,r));}return 1.-min(sqrt(m),1.);}
void main(){vec3 p=vec3(vN*.5+.5,uZ);
 float f=g3(p*4.,4.)*.5+g3(p*8.+.5,8.)*.27+g3(p*16.+.3,16.)*.14+g3(p*32.+.7,32.)*.08;
 float w=wo(p*4.,4.)*.55+wo(p*8.,8.)*.29+wo(p*16.,16.)*.16;
 float d=g3(p*12.,12.)*.55+g3(p*24.,24.)*.3+g3(p*48.,48.)*.15;
 float r=(1.-abs(g3(p*5.,5.))*1.8)*.55+(1.-abs(g3(p*10.,10.))*1.8)*.3+(1.-abs(g3(p*20.,20.))*1.8)*.15;
 float pw=clamp((.5+f*.95)*.62+w*.55-.05,0.,1.);
 o=vec4(pw,w,.5+d*.95,clamp(r,0.,1.));}`;
    const VS_SK = `#version 300 es
in vec4 aP;in vec4 aC;uniform mat4 uVP;uniform vec3 uE;uniform float uPt,uFade,uT,uRM,uAg;uniform samplerCube uSky;out vec3 vC;out float vS;
void main(){gl_Position=uVP*vec4(uE+aP.xyz*8000.,1.);const vec3 AX=vec3(.284,.947,.151);float cg=cos(uAg),sg=sin(uAg);vec4 sk=textureLod(uSky,aP.xyz*cg+cross(AX,aP.xyz)*sg+AX*dot(AX,aP.xyz)*(1.-cg),1.);sk.b*=sk.b;float a=sk.a;
 float tw=uRM>.5?1.:.9+.1*sin(uT*(.6+aC.a*2.)+aC.a*90.);float f=aP.w*mix(.34,1.25,a*a)*(.95+1.6*sk.b)*tw;
 float s=clamp(1.55+1.9*sqrt(max(f-.55,0.)),1.55,17.);gl_PointSize=s*uPt;vS=s;vC=aC.rgb*f*uFade*(s<1.6?1.:min(1.15,3.6/s));}`;
    const FS_SK = `#version 300 es
precision mediump float;in vec3 vC;in float vS;out vec4 o;
void main(){vec2 p=gl_PointCoord*2.-1.;float d=dot(p,p);if(vS<2.4){o=vec4(vC*exp(-d*2.6)*max(0.,1.-d),0.);return;}
 float k=vS*.47;float c=exp(-d*k*k*1.9)*1.7,a=.15*exp(-d*8.)+.036*exp(-d*2.2);float cr=smoothstep(6.,11.,vS);if(cr>0.){vec2 q=abs(p);a+=cr*.42*(exp(-q.y*vS*1.5)*exp(-q.x*4.2)+exp(-q.x*vS*1.5)*exp(-q.y*4.2));}
 // le cœur blanchit, le halo garde la couleur de l'étoile
 float l=dot(vC,vec3(.33));o=vec4((mix(vC,vec3(l),.35)*c+max(mix(vec3(l),vC,1.7),vec3(0.))*a)*max(0.,1.-d),0.);}`;
    const FS_VOL = `#version 300 es
precision highp float;precision highp sampler3D;in vec2 vN;out vec4 o;
uniform vec3 uE,uF,uR,uU,uAmb;uniform vec2 uTan,uShift;uniform vec3 uSC[3],uLC[3],uFC[3];uniform float uGR[3],uLo[3];uniform vec4 uSph[12];uniform int uNS,uSt;uniform float uT,uFade;uniform sampler3D uN3;
// brume au-delà des portes : un anneau de poussière en volume, éclairé par son étoile, qui se fait de l'ombre à lui-même
float ign(vec2 p){return fract(52.9829189*fract(dot(p,vec2(.06711056,.00583715))));}
float LO=0.;
float den(vec3 p,float g,float r,int fin){float m=smoothstep(1.00,mix(1.38,1.95,LO),r)*(1.-smoothstep(mix(1.75,1.15,LO),2.55,r));if(m<=0.)return 0.;
 float h=g*(.045+.115*smoothstep(1.,1.7,r));float v=p.y/h;v=exp(-v*v*1.6);
 vec3 q=p/(g*1.15);vec4 a=texture(uN3,q*vec3(1.,1.5,1.));float n=a.r*.62+a.g*.38;
 if(fin>0){vec4 b=texture(uN3,q*3.3+a.rgb*.22);n=n*.70+(b.r*.55+b.a*.45)*.30;}
 return m*v*mix(smoothstep(.47,.80,n),smoothstep(.34,1.05,n)*1.15,LO);}
// t0 à t1 en sautant le vide de i0 à i1 : le pas change sans à-coup d'un rayon à l'autre, donc aucune arête dans le ciel
void seg(vec3 o3,vec3 d,float t0,float t1,float i0,float i1,int s,float g,float j,inout vec3 col,inout float tr){
 if(t1<=t0||tr<.02)return;i0=clamp(i0,t0,t1);i1=clamp(i1,i0,t1);float dt=(t1-t0-(i1-i0))/float(uSt);vec3 lc=uLC[s],fc=uFC[s];
 for(int i=0;i<uSt;i++){float t=t0+dt*(float(i)+j);if(t>i0)t+=i1-i0;vec3 p=o3+d*t;float r=length(p.xz)/g;float k=den(p,g,r,1);if(k<.003)continue;
  vec3 L=-normalize(p);float s1=den(p+L*g*.10,g,length((p+L*g*.10).xz)/g,0),s2=den(p+L*g*.26,g,length((p+L*g*.26).xz)/g,0);
  float sh=exp(-(s1*1.3+s2*1.6));float c=dot(d,L);float ph=.42+2.6*pow(max(c,0.),7.)+.25*c*c;float at=1.35/(.35+r*r*.75);
  vec3 li=fc*lc*(sh*ph*at*1.15)+uAmb*fc*1.1;float ex=k*dt/g*2.6;float a=1.-exp(-ex);col+=tr*a*li;tr*=1.-a;if(tr<.02)break;}
}
void main(){vec2 n=vN-uShift;vec3 d=normalize(uF+uR*n.x*uTan.x+uU*n.y*uTan.y);
 float tm=1e6,br=0.;for(int i=0;i<uNS;i++){vec3 c=uSph[i].xyz-uE;float b=dot(c,d),q=dot(c,c)-b*b,R=abs(uSph[i].w);if(b>0.&&q<R*R*1.3){if(uSph[i].w<0.)br=max(br,smoothstep(1.3,.9,q/(R*R)));if(q<R*R)tm=min(tm,b-sqrt(R*R-q));}}
 vec3 col=vec3(0);float tr=1.;float j=ign(gl_FragCoord.xy);
 for(int s=0;s<3;s++){float g=uGR[s];LO=uLo[s];vec3 p=uE-uSC[s];float H=g*.26;
  float iy=1./(abs(d.y)<1e-4?1e-4:d.y);float a=(-H-p.y)*iy,b=(H-p.y)*iy;float t0=max(min(a,b),0.),t1=min(max(a,b),tm);
  float A=dot(d.xz,d.xz),B=dot(p.xz,d.xz),D=dot(p.xz,p.xz);float R2=g*2.55,q=B*B-A*(D-R2*R2);if(q<=0.)continue;q=sqrt(q);t0=max(t0,(-B-q)/A);t1=min(t1,(-B+q)/A);if(t1<=t0)continue;
  float R1=g*1.0,qi=B*B-A*(D-R1*R1);
  qi=sqrt(max(qi,0.));seg(p,d,t0,t1,(-B-qi)/A,(-B+qi)/A,s,g,j,col,tr);}
 // une étoile perce la brume qui passe devant elle
 o=vec4(col*uFade,(1.-tr)*(1.-br*.92));}`;
    const FS_VMIX = `#version 300 es
precision highp float;in vec2 vN;out vec4 o;uniform sampler2D uS;uniform vec2 uTx;
void main(){vec2 u=vN*.5+.5;vec4 c=texture(uS,u)*.25;c+=(texture(uS,u+uTx*vec2(1.2,.4))+texture(uS,u+uTx*vec2(-.4,1.2))+texture(uS,u+uTx*vec2(-1.2,-.4))+texture(uS,u+uTx*vec2(.4,-1.2)))*.1875;o=c;}`;
    const FS_RAY = `#version 300 es
precision highp float;in vec2 vN;out vec4 o;uniform sampler2D uS;uniform vec2 uP;uniform float uK;
// rayons : la lumière de l'étoile tirée vers l'extérieur ; ce qui passe devant y creuse son ombre
void main(){vec2 u=vN*.5+.5;vec2 dr=(uP-u)*.94/24.;float j=fract(52.9829189*fract(dot(gl_FragCoord.xy,vec2(.06711056,.00583715))));vec2 p=u+dr*j;float w=1.;vec3 c=vec3(0);
 for(int i=0;i<24;i++){vec2 e=step(vec2(0.),p)*step(p,vec2(1.));c+=min(texture(uS,p).rgb,vec3(4.))*w*e.x*e.y;w*=.935;p+=dr;}
 o=vec4(c/24.*uK,1.);}`;
    const FS_COMP = `#version 300 es
precision highp float;in vec2 vN;out vec4 o;uniform sampler2D uS,uB,uRy;uniform int uQ20;uniform float uBI,uBlur,uDive,uDT,uAsp,uWash,uGn,uRI;uniform vec2 uBC;uniform vec3 uDC,uGrade,uLift;
${NOISE}
// hautes lumières : la courbe d'origine (les soleils sont validés), avec un soupçon de débordement vers le blanc
vec3 film(vec3 c){float l=dot(c,vec3(.2126,.7152,.0722));float lt=l<.78?l:.78+.22*(1.-exp(-(l-.78)/.22));c*=lt/max(l,1e-4);vec3 x=max(c-1.,vec3(0.));return min(c,vec3(1.))+(x.r+x.g+x.b)*.05;}
// hasard par pixel sans trame visible
float pcg(uvec2 v){v=v*1664525u+1013904223u;v.x+=v.y*1664525u;v.y+=v.x*1664525u;v^=v>>16u;v.x+=v.y*1664525u;v.y+=v.x*1664525u;v^=v>>16u;return float(v.x&0xffffffu)/16777216.;}
void main(){vec2 uv=vN*.5+.5;vec3 c;
 if(uBlur>.002){vec2 dr=uv-uBC;c=vec3(0);float j=h21(gl_FragCoord.xy+fract(uDT*7.)*91.);for(int i=0;i<uQ20;i++){float t=(float(i)+j)/20.;vec2 q=uv-dr*t*uBlur*.065;c+=texture(uS,q).rgb+texture(uB,q).rgb*uBI;}c/=20.;}
 else c=texture(uS,uv).rgb+texture(uB,uv).rgb*uBI;
 {vec2 e=.8/vec2(textureSize(uRy,0));c+=(texture(uRy,uv+e*vec2(1.,1.)).rgb+texture(uRy,uv+e*vec2(-1.,1.)).rgb+texture(uRy,uv+e*vec2(1.,-1.)).rgb+texture(uRy,uv-e).rgb)*.25*uRI;}
 if(any(isnan(c))||any(isinf(c)))c=vec3(0.);
 float l=dot(c,vec3(.2126,.7152,.0722));c=film(c);
 c=c*uGrade+uLift*(1.-smoothstep(0.,.45,l));
 // un peu de contraste dans les tons moyens, ombres légèrement froides
 c=min(c,vec3(1.));c=mix(c,c*c*(3.-2.*c),.16*(1.-smoothstep(.45,.85,l)));l=min(l,1.);
 if(uWash>0.){c=mix(c,c*vec3(.86,.8,1.12)+vec3(.05,.035,.1)*(1.-smoothstep(0.,.6,l)),uWash);}
 c=min(c,vec3(1.));
 if(uDive>0.){vec2 q=(uv-uBC)*vec2(uAsp,1.);float cl=0.;
  float k0=smoothstep(.52,.74,uDive),k1=smoothstep(.62,.86,uDive),k2=smoothstep(.80,1.,uDive);vec3 cc=mix(uDC,vec3(1.),.62),so=cc*vec3(.40,.47,.58),sC=vec3(0);
  for(int i=0;i<uQ5;i++){float fi=float(i);float ph=fract(uDT*.42+fi*.2);float sc=exp2(ph*3.6)*.35;
   float a=smoothstep(0.,.30,ph)*(1.-smoothstep(.60,1.,ph));vec2 z=q/sc*2.0+fi*7.3;z+=(vec2(vn(z*1.3),vn(z*1.3+9.))-.5)*.5;
   float n=fbm(z)*.68+fbm(z*2.9+3.)*.32,n2=fbm(z+vec2(-.13,.17))*.68+.16;float d=smoothstep(.47-.16*k1,.80-.10*k1,n)*a;
   sC+=mix(so,vec3(1.),clamp(.52+(n-n2)*2.9+(n-.55)*.5,0.,1.))*d;cl+=d;}
  c=mix(c,cc*.72,k0*.30);c=mix(c,sC/max(cl,.001),1.-exp(-cl*2.6*k0));
  c=mix(c,mix(cc,vec3(1.),.35)*(.93-.10*dot(uv-uBC,uv-uBC)),k2*(.55+.33*smoothstep(1.2,.2,cl)));}
 // grain de pellicule, tiré à chaque image (jamais de motif répété), et tramage contre les paliers
 uvec2 gp=uvec2(gl_FragCoord.xy)+uint(uGn*4096.)*uvec2(7u,13u);float gr=pcg(gp)+pcg(gp+uvec2(911u,377u))-1.;c+=gr*(.006+.012*(1.-l)*smoothstep(0.,.10,l));
 o=vec4(c,1.);}`;

    // ---------- programmes : tous lancés d'un coup, le pilote les compile pendant qu'on fabrique le reste (comme la Galaxie) ----------
    // ---------- calculs d'abord, programmes ensuite : une fois la compilation lancée, elle prend tous les cœurs et ces calculs durent dix fois plus (D757) ----------
    // porte de saut (D756) : douze blocs blindés, trois mâchoires tournées vers l'étoile et vers l'autre système, un tunnel à ailettes,
    // un module de contrôle sous l'anneau. L'axe z de la porte suit la ligne étoile → autre système : l'étoile l'éclaire donc toujours de -z.
    // calculée une fois, gardée pour les visites suivantes
    const MOT = self.constructor, PORTE = MOT.PORTE || (MOT.PORTE = (() => {
      const TAU = Math.PI * 2;
      let gv = new Float32Array(840000), nv = 0;
      const push = (x, y, z, n, u, f) => { if (nv + 8 > gv.length) { const g2 = new Float32Array(gv.length * 2); g2.set(gv); gv = g2; } gv[nv] = x; gv[nv + 1] = y; gv[nv + 2] = z; gv[nv + 3] = n[0]; gv[nv + 4] = n[1]; gv[nv + 5] = n[2]; gv[nv + 6] = u; gv[nv + 7] = f; nv += 8; };
      const pol = (r, a, z) => [Math.cos(a) * r, Math.sin(a) * r, z], v3s = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]], v3a = (a, b, k) => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k];
      const v3x = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]], v3n = (a) => { const l = Math.sqrt(a[0] * a[0] + a[1] * a[1] + a[2] * a[2]) || 1; return [a[0] / l, a[1] / l, a[2] / l]; };
      // quatre coins pris dans un tableau plat, deux triangles ; la normale se calcule une fois
      const quad = (P, a, b, c, d, u, f, na, nb) => { if (!na) { const x1 = P[c] - P[a], y1 = P[c + 1] - P[a + 1], z1 = P[c + 2] - P[a + 2], x2 = P[d] - P[b], y2 = P[d + 1] - P[b + 1], z2 = P[d + 2] - P[b + 2]; na = nb = v3n([y1 * z2 - z1 * y2, z1 * x2 - x1 * z2, x1 * y2 - y1 * x2]); }
        push(P[a], P[a + 1], P[a + 2], na, u, f); push(P[b], P[b + 1], P[b + 2], nb, u, f); push(P[c], P[c + 1], P[c + 2], nb, u, f); push(P[a], P[a + 1], P[a + 2], na, u, f); push(P[c], P[c + 1], P[c + 2], nb, u, f); push(P[d], P[d + 1], P[d + 2], na, u, f); };
      const Q = new Float64Array(6000);
      // bloc courbe : un profil (rayon, z) étiré le long de l'anneau, aux deux bouts biseautés
      const arc = (pr, a0, a1, n, f, bv) => { const m = pr.length, cr = pr.reduce((s, q) => s + q[0], 0) / m, cz = pr.reduce((s, q) => s + q[1], 0) / m, L = [];
        if (bv) L.push([a0, 0.80]); for (let i = 0; i <= n; i++) L.push([a0 + (bv || 0) + (a1 - a0 - 2 * (bv || 0)) * i / n, 1]); if (bv) L.push([a1, 0.80]); const l = L.length, C = L.map((q) => Math.cos(q[0])), D = L.map((q) => Math.sin(q[0]));
        for (let i = 0; i < l; i++) for (let k = 0; k < m; k++) { const s = L[i][1], r = cr + (pr[k][0] - cr) * s, o = (i * m + k) * 3; Q[o] = C[i] * r; Q[o + 1] = D[i] * r; Q[o + 2] = cz + (pr[k][1] - cz) * s; }
        for (let k = 0; k < m; k++) { const k1 = (k + 1) % m, dr = pr[k1][0] - pr[k][0], dz = pr[k1][1] - pr[k][1], le = Math.sqrt(dr * dr + dz * dz) || 1, nr = dz / le, nz = -dr / le; let A = [C[0] * nr, D[0] * nr, nz];
          for (let i = 0; i < l - 1; i++) { const B = [C[i + 1] * nr, D[i + 1] * nr, nz], li = L[i][1] === 1 && L[i + 1][1] === 1; quad(Q, (i * m + k) * 3, ((i + 1) * m + k) * 3, ((i + 1) * m + k1) * 3, (i * m + k1) * 3, L[i][0], f, li ? A : null, B); A = B; } }
        if (a1 - a0 < TAU - 0.01) [0, l - 1].forEach((i) => { const o = i * m * 3, V = (k) => [Q[o + k * 3], Q[o + k * 3 + 1], Q[o + k * 3 + 2]]; for (let k = 1; k < m - 1; k++) { const a = V(0), b = V(k), c = V(k + 1), nr = v3n(v3x(v3s(b, a), v3s(c, a))); push(a[0], a[1], a[2], nr, L[i][0], f); push(b[0], b[1], b[2], nr, L[i][0], f); push(c[0], c[1], c[2], nr, L[i][0], f); } }); };
      const oct = (r0, r1, z0, z1, c) => [[r0 + c, z0], [r1 - c, z0], [r1, z0 + c], [r1, z1 - c], [r1 - c, z1], [r0 + c, z1], [r0, z1 - c], [r0, z0 + c]];
      // poutre à huit pans, effilée, entre deux points
      const beam = (p0, p1, up, s0, s1, f, c, u) => { const d = v3n(v3s(p1, p0)), x = v3n(v3x(d, up)), y = v3x(x, d), k = 1 - (c === undefined ? 0.28 : c), X = [1, k, -k, -1, -1, -k, k, 1], Y = [k, 1, 1, k, -k, -1, -1, -k]; u = u || 0;
        for (let e = 0; e < 2; e++) { const p = e ? p1 : p0, s = e ? s1 : s0; for (let i = 0; i < 8; i++) for (let j = 0; j < 3; j++) Q[(e * 8 + i) * 3 + j] = p[j] + x[j] * X[i] * s[0] + y[j] * Y[i] * s[1]; }
        for (let i = 0; i < 8; i++) { const j = (i + 1) % 8; quad(Q, i * 3, j * 3, (8 + j) * 3, (8 + i) * 3, u, f); }
        for (let e = 0; e < 2; e++) for (let i = 1; i < 7; i++) { const o = e * 24; push(Q[o], Q[o + 1], Q[o + 2], d, u, f); push(Q[o + i * 3], Q[o + i * 3 + 1], Q[o + i * 3 + 2], d, u, f); push(Q[o + i * 3 + 3], Q[o + i * 3 + 4], Q[o + i * 3 + 5], d, u, f); } };
      const Zp = [0, 0, 1], DG = Math.PI / 180;
      // matières : 0 acier, 1 feu de position, 2 vitrages éteints, 3 émetteur éteint, 4 cœur sombre, 5 blindage clair, 6 liseré à la couleur du système
      arc(oct(0.90, 1.02, -0.11, 0.11, 0.02), 0, TAU, 96, 4);
      arc(oct(0.80, 0.862, -0.22, 0.22, 0.015), 0, TAU, 96, 4);
      arc(oct(0.782, 0.885, -0.262, -0.205, 0.016), 0, TAU, 96, 0); arc(oct(0.782, 0.885, 0.205, 0.262, 0.016), 0, TAU, 96, 0);
      [-0.12, 0, 0.12].forEach((z) => arc(oct(0.776, 0.80, z - 0.013, z + 0.013, 0.005), 0, TAU, 72, 3));
      for (let k = 0; k < 12; k++) { const a = (k * 30 + 15) * DG, big = k % 2 === 0, w = 13.6 * DG; // bloc fort aux 30°, 90°, 150°…
        const m = a + (big ? 15 : 15) * DG; if (big) { arc(oct(0.872, 1.125, -0.175, 0.175, 0.045), m - w, m + w, 6, 5, 0.018); arc(oct(1.10, 1.158, -0.105, 0.105, 0.02), m - w * 0.72, m + w * 0.72, 5, 0, 0.012);
          [-1, 1].forEach((s) => [-1, 1].forEach((z) => arc(oct(0.925, 1.07, Math.min(z * 0.165, z * 0.202), Math.max(z * 0.165, z * 0.202), 0.012), m + s * w * 0.47 - w * 0.36, m + s * w * 0.47 + w * 0.36, 3, 0, 0.012)));
        } else { arc(oct(0.888, 1.078, -0.135, 0.135, 0.03), m - w, m + w, 6, 0, 0.016); [-1, 1].forEach((z) => { for (let i = -3; i <= 3; i++) { const b = m + i * w * 0.2; beam(pol(0.915, b, z * 0.137), pol(1.045, b, z * 0.137), Zp, [0.010, 0.012], [0.010, 0.012], 4, 0.3); } });
          arc(oct(1.06, 1.102, -0.06, 0.06, 0.012), m - w * 0.55, m - w * 0.08, 2, 5, 0.01); arc(oct(1.06, 1.102, -0.06, 0.06, 0.012), m + w * 0.08, m + w * 0.55, 2, 5, 0.01); } }
      // les trois mâchoires
      [90, 210, 330].forEach((dg, i) => { const a = dg * DG, T = [-Math.sin(a), Math.cos(a), 0], R = [Math.cos(a), Math.sin(a), 0], at = (r, t, z) => v3a(pol(r, a, z), T, t);
        beam(at(0.93, 0, 0), at(1.27, 0, 0), Zp, [0.135, 0.235], [0.105, 0.20], 5, 0.22, a); beam(at(1.25, 0, 0), at(1.40, 0, 0), Zp, [0.082, 0.15], [0.06, 0.10], 0, 0.25, a); beam(at(1.38, 0, 0), at(1.80, 0, 0), Zp, [0.036, 0.055], [0.008, 0.012], 0, 0.3, a);
        [-1, 1].forEach((s) => { beam(at(0.98, s * 0.155, 0), at(1.20, s * 0.150, 0), Zp, [0.016, 0.17], [0.012, 0.12], 0, 0.15, a); beam(at(1.04, s * 0.098, -0.243), at(1.22, s * 0.080, -0.215), T, [0.016, 0.010], [0.012, 0.008], 6, 0.2, a); });
        [[-1, 0.92], [1, 0.66]].forEach(([z, l]) => { beam(at(1.19, 0, z * 0.17), at(1.255, 0, z * 0.40), R, [0.092, 0.085], [0.074, 0.075], 5, 0.25, a); beam(at(1.255, 0, z * 0.385), at(1.145, 0, z * (0.40 + (l - 0.40) * 0.55)), R, [0.066, 0.066], [0.045, 0.046], 0, 0.28, a);
          beam(at(1.148, 0, z * (0.39 + (l - 0.40) * 0.55)), at(0.985, 0, z * l), R, [0.044, 0.045], [0.008, 0.010], 5, 0.28, a); beam(at(1.185, 0, z * 0.42), at(1.088, 0, z * (0.40 + (l - 0.40) * 0.55)), R, [0.016, 0.012], [0.012, 0.010], 3, 0.2, a);
          beam(at(0.985, 0, z * l), at(0.978, 0, z * (l + 0.018)), R, [0.007, 0.007], [0.004, 0.004], 1, 0.3, a + z); });
        beam(at(1.80, 0, 0), at(1.822, 0, 0), Zp, [0.007, 0.007], [0.004, 0.004], 1, 0.3, a); });
      // deux mâts, et le module de contrôle sous l'anneau
      [30, 150].forEach((dg) => { const a = dg * DG, T = [-Math.sin(a), Math.cos(a), 0]; beam(pol(1.14, a, 0), pol(1.24, a, 0), Zp, [0.05, 0.07], [0.03, 0.04], 0, 0.25, a); beam(pol(1.22, a, 0), pol(1.62, a, 0), Zp, [0.011, 0.011], [0.004, 0.004], 0, 0.3, a);
        [[1.33, 0.075], [1.43, 0.05], [1.50, 0.03]].forEach(([r, l]) => { const p = pol(r, a, 0); beam(v3a(p, T, -l), v3a(p, T, l), Zp, [0.005, 0.005], [0.005, 0.005], 0, 0.2, a); beam(v3a(p, Zp, -l), v3a(p, Zp, l), T, [0.005, 0.005], [0.005, 0.005], 0, 0.2, a); }); beam(pol(1.62, a, 0), pol(1.637, a, 0), Zp, [0.006, 0.006], [0.004, 0.004], 1, 0.3, a); });
      { const a = 270 * DG, T = [1, 0, 0], at = (r, t, z) => [t, -r, z]; beam(at(1.06, 0, 0), at(1.22, 0, 0), Zp, [0.235, 0.17], [0.19, 0.145], 5, 0.2, a); beam(at(1.21, 0, 0), at(1.30, 0, 0), Zp, [0.155, 0.12], [0.11, 0.10], 0, 0.25, a);
        beam(at(1.29, 0, 0), at(1.86, 0, 0), Zp, [0.040, 0.040], [0.016, 0.016], 4, 0.3, a); [[1.335, 0.150, 0.125, 0.022], [1.40, 0.118, 0.105, 0.020], [1.46, 0.128, 0.112, 0.016], [1.555, 0.078, 0.072, 0.018], [1.615, 0.055, 0.052, 0.012]].forEach(([r, w, h, e], i) => { beam(at(r - e, 0, 0), at(r + e, 0, 0), Zp, [w, h], [w * 0.93, h * 0.93], i % 2 ? 5 : 2, 0.42, a); });
        [-1, 1].forEach((s) => { beam(at(1.255, s * 0.13, 0), at(1.285, s * 0.40, 0), Zp, [0.020, 0.030], [0.010, 0.014], 0, 0.25, a); beam(at(1.255, s * 0.40, 0), at(1.33, s * 0.40, 0), Zp, [0.022, 0.05], [0.018, 0.04], 5, 0.25, a); beam(at(1.33, s * 0.40, 0), at(1.345, s * 0.40, 0), Zp, [0.006, 0.006], [0.004, 0.004], 1, 0.3, a + s); });
        beam(at(1.86, 0, 0), at(1.88, 0, 0), Zp, [0.007, 0.007], [0.004, 0.004], 1, 0.3, a); }
      const nLoin = nv / 8; // de loin, on s'arrête ici : les petites pièces ne se dessinent que de près
      { let g = 977; const h = () => { g = (g * 16807) % 2147483647; return g / 2147483647; }; for (let k = 0; k < 48; k++) { const a = (k + 0.5) * TAU / 48; beam(pol(0.802, a, 0), pol(0.752, a, 0), Zp, [0.0055, 0.165], [0.0035, 0.12], 0, 0.2, a); }
        for (let k = 0; k < 420; k++) { const a = h() * TAU, kb = Math.floor(((a / DG + 360) % 360) / 30 + 0.0), big = (kb + 1) % 2 === 1 ? 0 : 0, f = [0, 0, 4, 5][Math.floor(h() * 4)], w = 0.007 + 0.020 * h() * h(), l = 0.008 + 0.034 * h(), e = 0.004 + 0.012 * h(), T = [-Math.sin(a), Math.cos(a), 0], R = [Math.cos(a), Math.sin(a), 0], c = h();
          const seg = Math.round((a / DG - 30) / 60) * 60 + 30, fort = Math.abs(a / DG - seg) < 13 || Math.abs(a / DG - seg - 360) < 13, zf = fort ? 0.172 : 0.133, rf = fort ? 1.122 : 1.076;
          if (c < 0.62) { const s = c < 0.36 ? -1 : 1, r = 0.93 + 0.13 * h(), p = pol(r, a, s * (zf + (fort && r > 0.92 && r < 1.07 ? 0.028 : 0))); beam(v3a(p, Zp, -s * 0.01), v3a(p, Zp, s * e), h() < 0.5 ? T : R, [w, l], [w * 0.86, l * 0.9], f, 0.15, a); }
          else { const p = pol(rf - 0.004, a, (h() - 0.5) * 0.22); beam(p, v3a(p, R, e + (fort ? 0.004 : 0)), h() < 0.5 ? T : Zp, [w, l], [w * 0.86, l * 0.9], f, 0.15, a); } } }
      // le volume des creux : chaque triangle est semé de points, une case touchée est pleine
      const NX = 128, NZ = 64, occ = new Uint8Array(NX * NX * NZ);
      for (let i = 0; i < nv; i += 24) { const ax = gv[i], ay = gv[i + 1], az = gv[i + 2], bx = gv[i + 8] - ax, by = gv[i + 9] - ay, bz = gv[i + 10] - az, cx = gv[i + 16] - ax, cy = gv[i + 17] - ay, cz = gv[i + 18] - az;
        const n = Math.max(1, Math.min(70, Math.ceil(Math.sqrt(Math.max(bx * bx + by * by + bz * bz, cx * cx + cy * cy + cz * cz)) / 0.026)));
        for (let u = 0; u <= n; u++) for (let v = 0; v <= n - u; v++) { const X = ((ax + (bx * u + cx * v) / n) / 3.8 + 0.5) * NX | 0, Y = ((ay + (by * u + cy * v) / n) / 3.8 + 0.5) * NX | 0, Z = ((az + (bz * u + cz * v) / n) / 1.9 + 0.5) * NZ | 0; if (X >= 0 && Y >= 0 && Z >= 0 && X < NX && Y < NX && Z < NZ) occ[(Z * NX + Y) * NX + X] = 255; } }
      return { gv: gv.slice(0, nv), nLoin, nGate: nv / 8, occ, NX, NZ };
    })()), { nLoin, nGate } = PORTE;
    const nrm0 = (a) => { const l = Math.hypot(a[0], a[1], a[2]) || 1; return [a[0] / l, a[1] / l, a[2] / l]; }, cross0 = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    // tirages (étoiles, ceintures) : dans leur propre petite fonction, que le navigateur accélère tout de suite, et gardés d'une visite à l'autre (D757)
    const semis = () => {
    let sd = 4242; const rnd = () => { sd = (sd * 16807) % 2147483647; return sd / 2147483647; }; const gs = () => (rnd() + rnd() + rnd() - 1.5) / 1.5;
    // étoiles en relief : une coquille autour du secteur
    const NST = 5200, st = new Float32Array(NST * 8);
    for (let i = 0; i < NST; i++) { const th = rnd() * Math.PI * 2, ph = Math.acos(2 * rnd() - 1), R = 9000 + rnd() * 7000; const b = Math.pow(rnd(), 7), te = rnd(), I = 0.20 + b * 1.7, cw = te < 0.22 ? [1, 0.74, 0.50] : te < 0.46 ? [1, 0.90, 0.76] : te < 0.74 ? [0.90, 0.94, 1] : [0.62, 0.76, 1];
      st.set([-700 + Math.cos(th) * Math.sin(ph) * R, Math.cos(ph) * R * 0.8, 1200 + Math.sin(th) * Math.sin(ph) * R, 7 + b * 25, cw[0] * I, cw[1] * I, cw[2] * I, rnd()], i * 8); }
    // étoiles à l'infini : beaucoup de très faibles, peu de brillantes, serrées dans la Voie lactée, couleurs selon leur température
    const NSK = QL > 1 ? 84000 : 24000, sk = new Float32Array(NSK * 8), AX = nrm0([0.30, 1, 0.16]);
    { const TC = [[0.62, 0.74, 1], [0.78, 0.86, 1], [1, 0.97, 0.93], [1, 0.87, 0.70], [1, 0.72, 0.50]]; let n = 0; while (n < NSK) { const z = 2 * rnd() - 1, a = rnd() * Math.PI * 2, s = Math.sqrt(1 - z * z), d = [Math.cos(a) * s, z, Math.sin(a) * s];
        const la = d[0] * AX[0] + d[1] * AX[1] + d[2] * AX[2] + 0.37; if (rnd() > 0.20 + 0.80 * Math.exp(-la * la / 0.05)) continue;
        const f = Math.min(20, 0.185 * Math.pow(Math.max(rnd(), 1e-5), -0.63)), k = Math.min(4, Math.floor(Math.pow(rnd(), 0.9) * 5)), c = TC[k];
        sk.set([d[0], d[1], d[2], f, c[0], c[1], c[2], rnd()], n * 8); n++; } }
    // ceintures : celle d'Hélia (entre Teide et Celean, comme le jeu) et le nuage d'astéroïdes juste avant les portes de chaque système (D148)
    const rocks = [], dust = [];
    const belt = (si, r0, w, nR, nD, h, g = 1) => { const amas = []; for (let i = 0; i < 26; i++) amas.push([rnd() * 6.2832, 0.12 + rnd() * 0.4]);
      const ang = () => { if (rnd() < 0.62) return rnd() * 6.2832; const q = amas[Math.floor(rnd() * amas.length)]; return q[0] + gs() * q[1]; };
      for (let i = 0; i < nR; i++) rocks.push(r0 + gs() * w, ang(), gs() * h, 0.16 + Math.pow(rnd(), 3) * 0.5 + Math.pow(rnd(), 14) * 3.2, si, rnd(), 0, 1);
      for (let i = 0; i < nD; i++) dust.push(r0 + gs() * w * 1.35, ang(), gs() * h * 1.3, (0.18 + Math.pow(rnd(), 3) * 0.7) * g, si, rnd(), 0, (0.10 + rnd() * 0.32) * g); };
    const KB = QL > 1 ? 1 : 0.5;
    belt(0, 288, 13, Math.round(5200 * KB), Math.round(24000 * KB), 4);
    SYS.forEach((S) => belt(S.i, S.gR * 0.86, S.gR * 0.055, Math.round(2600 * KB), Math.round(20000 * KB), 9, 1.5)); // le nuage des portes se regarde de loin : grains deux fois plus gros
    const nRk = rocks.length / 8, nDu = dust.length / 8;
    const NND = 420, nd = new Float32Array(NND * 4); for (let i = 0; i < NND; i++) nd.set([rnd(), rnd(), rnd(), 0.5 + rnd()], i * 4);
      return { QL, NST, NSK, NND, st, sk, rocks: new Float32Array(rocks), dust: new Float32Array(dust), nRk, nDu, nd }; };
    const SEMIS = MOT.SEMIS && MOT.SEMIS.QL === QL ? MOT.SEMIS : (MOT.SEMIS = semis()), { NST, NSK, NND, st, sk, rocks, dust, nRk, nDu, nd } = SEMIS;
    mk('calculs'); if (CH && (CH.refus = !!(LOW || SOFT), CH.refus || CH.etape === 'calculs')) return;
    const HF = !!gl.getExtension('EXT_color_buffer_float'), anisC = gl.getExtension('EXT_texture_filter_anisotropic'), ANI = anisC ? gl.getParameter(anisC.MAX_TEXTURE_MAX_ANISOTROPY_EXT) : 1; // demandé avant les programmes : après, chaque question attend tout ce qui est en file (D757)
    const KPC = gl.getExtension('KHR_parallel_shader_compile'), PROGS = [];
    const shd = (t, s) => { const o = gl.createShader(t); gl.shaderSource(o, s); gl.compileShader(o); return o; };
    // en préparation seule, chaque programme attend son tour dans une file au lieu d'être demandé tout de suite
    const prog = (vs, fs) => (CH ? (CH.file.push(() => lier(vs, fs)), { u: {} }) : lier(vs, fs));
    const lier = (vs, fs) => {
      const p = gl.createProgram(), a = shd(gl.VERTEX_SHADER, vs), b = shd(gl.FRAGMENT_SHADER, fs); gl.attachShader(p, a); gl.attachShader(p, b);
      gl.bindAttribLocation(p, 0, 'aP'); gl.bindAttribLocation(p, 0, 'aQ'); gl.bindAttribLocation(p, 1, 'aC'); gl.bindAttribLocation(p, 1, 'aN'); gl.bindAttribLocation(p, 2, 'aD'); gl.bindAttribLocation(p, 2, 'aU'); gl.bindAttribLocation(p, 0, 'aV'); gl.bindAttribLocation(p, 1, 'aNm'); gl.bindAttribLocation(p, 2, 'aI'); gl.bindAttribLocation(p, 3, 'aJ');
      gl.linkProgram(p); const o = { p, u: {}, a, b }; PROGS.push(o); return o;
    };
    const progsReady = () => !KPC || PROGS.slice(0, LANCES).every((o) => gl.getProgramParameter(o.p, KPC.COMPLETION_STATUS_KHR));
    // le ciel (unité 4) et le bruit en volume (unité 5) gardent toujours la même place
    const finishOne = (o) => { if (!gl.getProgramParameter(o.p, gl.LINK_STATUS)) throw new Error(gl.getShaderInfoLog(o.a) || gl.getShaderInfoLog(o.b) || gl.getProgramInfoLog(o.p));
      const n = gl.getProgramParameter(o.p, gl.ACTIVE_UNIFORMS); for (let i = 0; i < n; i++) { const a = gl.getActiveUniform(o.p, i); o.u[a.name.replace('[0]', '')] = gl.getUniformLocation(o.p, a.name); }
      gl.useProgram(o.p); if (o.u.uSky) gl.uniform1i(o.u.uSky, 4); if (o.u.uN3) gl.uniform1i(o.u.uN3, 5); if (o.u.uN8) gl.uniform1i(o.u.uN8, 8); if (o.u.uN27) gl.uniform1i(o.u.uN27, 27); for (const k in o.u) if (/^uQ\d+$/.test(k)) gl.uniform1i(o.u[k], +k.slice(2)); if (o.u.uN4) gl.uniform1i(o.u.uN4, 3); if (o.u.uGA) gl.uniform1i(o.u.uGA, 13); if (o.u.uGS) gl.uniform1i(o.u.uGS, 14);
      if (o.u.uA0) ['uA0', 'uB0', 'uC0', 'uA1', 'uB1', 'uC1'].forEach((n2, i) => { if (o.u[n2]) gl.uniform1i(o.u[n2], 6 + i); }); };
    const progsFinish = () => PROGS.slice(0, LANCES).forEach(finishOne);
    const P_SUN = prog(VS_IMP, FS_SUN), P_BG = prog(VS_FULL, FS_BG), P_SYS = prog(VS_SYS, FS_SYS), P_RK = prog(VS_RK, FS_RK);
    const P_RI = prog(VS_IMP, FS_RING), P_GA = prog(VS_GATE, FS_GATE), P_GS = prog(VS_GS, FS_GS), P_HA = prog(VS_IMP, FS_HALO), P_ST = prog(VS_ST, FS_ST), P_LN = prog(VS_LN, FS_LN), P_SP = prog(VS_SPR, FS_SPR);
    const P_ND = prog(VS_ND, FS_ND), P_RM = prog(VS_RM, FS_RM), P_DN = prog(VS_FULL, FS_DOWN), P_UP = prog(VS_FULL, FS_UP), P_CO = prog(VS_FULL, FS_COMP);
    const P_SB = prog(VS_FULL, FS_SKB), P_N3 = prog(VS_FULL, FS_N3), P_LS = prog(VS_FULL, FS_LS), P_SK = prog(VS_SK, FS_SK), P_VO = prog(VS_FULL, FS_VOL), P_VM = prog(VS_FULL, FS_VMIX), P_RY = prog(VS_FULL, FS_RAY);
    // les planètes en dernier et à part : l'image démarre sans elles (au début de l'arrivée elles ne font que quelques pixels), chacune apparaît dès qu'elle est prête
    const P_UZ = prog(VS_FULL, FS_UZ), P_CUS = []; let P_PLA = { ok: false };
    // demandés seulement après la première image, pour ne pas lui voler les cœurs : d'abord les mondes du système où l'on arrive, puis les autres (D757)
    const ORDRE = (() => { const la = [CHEZ].concat(PL.filter((p) => p.sys === self.PM[CHEZ].sys && p.id !== CHEZ).map((p) => p.id)).map((id) => self.PM[id].k); return la.concat([0, 1, 2, 3, 4, 5, 6, 7, 8].filter((k) => !la.includes(k))); })();
    // d'abord les mondes du système où l'on arrive, puis les autres quand ceux-là sont prêts
    // D1769 (Preda, 25/12 : « ma planète met du temps à s'afficher ») : la sienne seule d'abord, et dès l'ouverture quand la vue s'ouvre posée sur elle
    const demander = (n) => { if (!P_PLA.p) P_PLA = prog(VS_IMP, FS_PLA); ORDRE.slice(0, n).forEach((k) => { if (!P_CUS[k]) P_CUS[k] = prog(VS_FULL, FS_CU(k)); }); };
    const premiers = PL.filter((p) => p.sys === self.PM[CHEZ].sys).length;
    let nPla = 0; const plaReady = () => { [P_PLA].concat(P_CUS).forEach((o) => { if (!o || !o.p || o.ok || (KPC && !gl.getProgramParameter(o.p, KPC.COMPLETION_STATUS_KHR))) return; finishOne(o); o.ok = true; }); };
    const LANCES = PROGS.length; if (!CH && root.dataset.fin === '1') demander(1);
    if (CH) { demander(9); CH.pret = (o) => (!KPC || gl.getProgramParameter(o.p, KPC.COMPLETION_STATUS_KHR)) && (gl.getProgramParameter(o.p, gl.LINK_STATUS), true); return; }
    mk('shaders');

    // ---------- cibles de rendu : image en demi-flottants + profondeur, six niveaux d'éclat ----------
    const mkRT = (w, h, depth) => { const t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t);
      gl.texImage2D(gl.TEXTURE_2D, 0, HF ? gl.RGBA16F : gl.RGBA8, w, h, 0, gl.RGBA, HF ? gl.HALF_FLOAT : gl.UNSIGNED_BYTE, null);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      const f = gl.createFramebuffer(); gl.bindFramebuffer(gl.FRAMEBUFFER, f); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, t, 0);
      let rb = null; if (depth) { rb = gl.createRenderbuffer(); gl.bindRenderbuffer(gl.RENDERBUFFER, rb); gl.renderbufferStorage(gl.RENDERBUFFER, gl.DEPTH_COMPONENT24, w, h); gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, rb); }
      gl.bindFramebuffer(gl.FRAMEBUFFER, null); return { t, f, w, h, rb }; };
    let RT = null;
    // en haute qualité, la scène se dessine avec quatre points par pixel (portes, rochers, astres sans escalier), puis se résout
    const mkMS = (w, h) => { if (QL < 2) return null; const ff = HF ? gl.RGBA16F : gl.RGBA8, mx = gl.getInternalformatParameter(gl.RENDERBUFFER, ff, gl.SAMPLES), n = Math.min(4, mx && mx.length ? mx[0] : 0); if (n < 2) return null;
      const f = gl.createFramebuffer(), c = gl.createRenderbuffer(), d = gl.createRenderbuffer(); gl.bindFramebuffer(gl.FRAMEBUFFER, f);
      gl.bindRenderbuffer(gl.RENDERBUFFER, c); gl.renderbufferStorageMultisample(gl.RENDERBUFFER, n, ff, w, h); gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.RENDERBUFFER, c);
      gl.bindRenderbuffer(gl.RENDERBUFFER, d); gl.renderbufferStorageMultisample(gl.RENDERBUFFER, n, gl.DEPTH_COMPONENT24, w, h); gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, d);
      const ok = gl.checkFramebufferStatus(gl.FRAMEBUFFER) === gl.FRAMEBUFFER_COMPLETE; gl.bindFramebuffer(gl.FRAMEBUFFER, null); if (ok) return { f, c, d }; gl.deleteFramebuffer(f); gl.deleteRenderbuffer(c); gl.deleteRenderbuffer(d); return null; };
    const mkAll = () => { gl.activeTexture(gl.TEXTURE0); if (RT) { [RT.sc, RT.vo, RT.ry].concat(RT.lv).forEach((x) => { gl.deleteTexture(x.t); gl.deleteFramebuffer(x.f); if (x.rb) gl.deleteRenderbuffer(x.rb); });
        if (RT.ms) { gl.deleteFramebuffer(RT.ms.f); gl.deleteRenderbuffer(RT.ms.c); gl.deleteRenderbuffer(RT.ms.d); } }
      const W0 = cv.width, H0 = cv.height, dv = QL > 1 ? 2 : 3; const ms = mkMS(W0, H0);
      RT = { ms, sc: mkRT(W0, H0, !ms), vo: mkRT(Math.max(1, Math.round(W0 / dv)), Math.max(1, Math.round(H0 / dv)), false), ry: mkRT(Math.max(1, W0 >> 2), Math.max(1, H0 >> 2), false), lv: [] };
      let w = W0, h = H0; for (let i = 0; i < 6; i++) { w = Math.max(1, w >> 1); h = Math.max(1, h >> 1); RT.lv.push(mkRT(w, h, false)); } };
    mkAll(); mk('fbo');

    // ---------- géométrie ----------
    const vao = (fn) => { const v = gl.createVertexArray(); gl.bindVertexArray(v); fn(); gl.bindVertexArray(null); return v; };
    const buf = (data, usage) => { const b = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.bufferData(gl.ARRAY_BUFFER, data, usage || gl.STATIC_DRAW); return b; };
    const vQd = vao(() => { buf(new Float32Array([-1, -1, 1, -1, -1, 1, -1, 1, 1, -1, 1, 1])); gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0); });
    const vBg = gl.createVertexArray();
    const vGa = vao(() => { buf(PORTE.gv); gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 32, 0); gl.enableVertexAttribArray(1); gl.vertexAttribPointer(1, 3, gl.FLOAT, false, 32, 12); gl.enableVertexAttribArray(2); gl.vertexAttribPointer(2, 2, gl.FLOAT, false, 32, 24); });
    // creux et recoins : la porte est rangée une fois dans un petit volume, que le programme consulte autour de chaque point
    { const { NX, NZ, occ } = PORTE;
      const t = gl.createTexture(); gl.activeTexture(gl.TEXTURE13); gl.bindTexture(gl.TEXTURE_3D, t); gl.texStorage3D(gl.TEXTURE_3D, 5, gl.R8, NX, NX, NZ); gl.texSubImage3D(gl.TEXTURE_3D, 0, 0, 0, 0, NX, NX, NZ, gl.RED, gl.UNSIGNED_BYTE, occ); gl.generateMipmap(gl.TEXTURE_3D);
      gl.texParameteri(gl.TEXTURE_3D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR); gl.texParameteri(gl.TEXTURE_3D, gl.TEXTURE_MAG_FILTER, gl.LINEAR); [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T, gl.TEXTURE_WRAP_R].forEach((w) => gl.texParameteri(gl.TEXTURE_3D, w, gl.CLAMP_TO_EDGE)); gl.activeTexture(gl.TEXTURE0); }
    // ombre portée : l'étoile est toujours dans l'axe, une seule carte d'ombre suffit aux six portes, dessinée une fois
    const GSN = QL > 1 ? 2048 : 1024, tGS = gl.createTexture(), fGS = gl.createFramebuffer(); gl.activeTexture(gl.TEXTURE14); gl.bindTexture(gl.TEXTURE_2D, tGS); gl.texStorage2D(gl.TEXTURE_2D, 1, gl.DEPTH_COMPONENT24, GSN, GSN);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_COMPARE_MODE, gl.COMPARE_REF_TO_TEXTURE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_COMPARE_FUNC, gl.LEQUAL); gl.activeTexture(gl.TEXTURE0);
    const ombrePorte = () => { gl.bindFramebuffer(gl.FRAMEBUFFER, fGS); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, tGS, 0); gl.drawBuffers([gl.NONE]); gl.readBuffer(gl.NONE); gl.viewport(0, 0, GSN, GSN); gl.enable(gl.DEPTH_TEST); gl.depthMask(true); gl.depthFunc(gl.LEQUAL); gl.clearDepth(1); gl.clear(gl.DEPTH_BUFFER_BIT);
      gl.enable(gl.POLYGON_OFFSET_FILL); gl.polygonOffset(1.5, 2); gl.useProgram(P_GS.p); gl.bindVertexArray(vGa); gl.drawArrays(gl.TRIANGLES, 0, nGate); gl.disable(gl.POLYGON_OFFSET_FILL); gl.disable(gl.DEPTH_TEST); };
    const vSt = vao(() => { buf(st); gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 4, gl.FLOAT, false, 32, 0); gl.enableVertexAttribArray(1); gl.vertexAttribPointer(1, 4, gl.FLOAT, false, 32, 16); });
    const vNd = vao(() => { buf(nd); gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 4, gl.FLOAT, false, 16, 0); });
    const ptsVao = (arr) => vao(() => { buf(arr); gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 4, gl.FLOAT, false, 32, 0); gl.enableVertexAttribArray(1); gl.vertexAttribPointer(1, 4, gl.FLOAT, false, 32, 16); });
    const vRk = ptsVao(rocks), vDu = ptsVao(dust), vSk = ptsVao(sk);
    const rkMesh = ((NIT) => { const t = (1 + Math.sqrt(5)) / 2; let V = [[-1, t, 0], [1, t, 0], [-1, -t, 0], [1, -t, 0], [0, -1, t], [0, 1, t], [0, -1, -t], [0, 1, -t], [t, 0, -1], [t, 0, 1], [-t, 0, -1], [-t, 0, 1]].map(nrm0);
      let F = [[0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8], [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1]];
      for (let it = 0; it < NIT; it++) { const mid = {}, NF = []; const m = (a, b) => { const k = a < b ? a + '_' + b : b + '_' + a; if (mid[k] === undefined) { mid[k] = V.length; V.push(nrm0([(V[a][0] + V[b][0]) / 2, (V[a][1] + V[b][1]) / 2, (V[a][2] + V[b][2]) / 2])); } return mid[k]; };
        F.forEach(([a, b, c]) => { const ab = m(a, b), bc = m(b, c), ca = m(c, a); NF.push([a, ab, ca], [b, bc, ab], [c, ca, bc], [ab, bc, ca]); }); F = NF; }
      const bump = (p) => 1 + 0.2 * Math.sin(3.1 * p[0] + 1.3) * Math.sin(2.7 * p[1] + 0.4) * Math.sin(3.3 * p[2] + 2.1) + 0.09 * Math.sin(7.1 * p[0] + 2.) * Math.sin(6.3 * p[1] + 1.) * Math.sin(6.9 * p[2]) - 0.12 * Math.max(0, Math.cos(4 * p[0] + 1.7 * p[2]) - 0.6);
      V = V.map((p) => p.map((v) => v * bump(p))); const out = [];
      F.forEach(([a, b, c]) => { const A = V[a], B = V[b], C = V[c]; const n = nrm0(cross0([B[0] - A[0], B[1] - A[1], B[2] - A[2]], [C[0] - A[0], C[1] - A[1], C[2] - A[2]])); [A, B, C].forEach((p) => out.push(p[0], p[1], p[2], n[0], n[1], n[2])); });
      return new Float32Array(out); });
    const mkRm = (NIT, RMAX) => { const me = rkMesh(NIT), RI = new Float32Array(RMAX * 8), riBuf = gl.createBuffer(); return { n: me.length / 6, RMAX, RI, riBuf, v: vao(() => { buf(me); gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 24, 0); gl.enableVertexAttribArray(1); gl.vertexAttribPointer(1, 3, gl.FLOAT, false, 24, 12);
      gl.bindBuffer(gl.ARRAY_BUFFER, riBuf); gl.bufferData(gl.ARRAY_BUFFER, RI.byteLength, gl.DYNAMIC_DRAW);
      gl.enableVertexAttribArray(2); gl.vertexAttribPointer(2, 4, gl.FLOAT, false, 32, 0); gl.vertexAttribDivisor(2, 1); gl.enableVertexAttribArray(3); gl.vertexAttribPointer(3, 4, gl.FLOAT, false, 32, 16); gl.vertexAttribDivisor(3, 1); }) }; };
    const RMG = mkRm(2, 500), RMP = mkRm(1, QL > 1 ? 1500 : 500);
    // ---------- cuissons du démarrage : le bruit en volume, puis le ciel (six faces, par tuiles pour ne jamais figer une petite machine) ----------
    const N3 = 64, tN3 = gl.createTexture(); gl.activeTexture(gl.TEXTURE5); gl.bindTexture(gl.TEXTURE_3D, tN3); gl.texStorage3D(gl.TEXTURE_3D, 7, gl.RGBA8, N3, N3, N3);
    gl.texParameteri(gl.TEXTURE_3D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR); gl.texParameteri(gl.TEXTURE_3D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    const SKN = SOFT ? 256 : QL > 1 ? 1280 : (QL ? 768 : 512), SKM = Math.floor(Math.log2(SKN)) + 1; let tSky = gl.createTexture(); gl.activeTexture(gl.TEXTURE4); gl.bindTexture(gl.TEXTURE_CUBE_MAP, tSky); gl.texStorage2D(gl.TEXTURE_CUBE_MAP, SKM, gl.RGBA8, SKN, SKN);
    gl.texParameteri(gl.TEXTURE_CUBE_MAP, gl.TEXTURE_MIN_FILTER, gl.LINEAR); gl.texParameteri(gl.TEXTURE_CUBE_MAP, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_CUBE_MAP, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_CUBE_MAP, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE); gl.activeTexture(gl.TEXTURE0);
    const AMAS = [[0.8, -0.44, 1.8, 0.72], [1.62, -0.6, 1.95, 0.52], [2.2, -0.2, 1.9, 0.55], [2.754, -0.42, 1.85, 0.72], [3.594, -0.6, 1.95, 0.5], [4.144, -0.22, 1.8, 0.6], [5.168, -0.44, 1.8, 0.72], [4.488, -0.62, 1.95, 0.45], [5.938, -0.24, 1.9, 0.6], [6.75, -0.55, 1.9, 0.5]];
    // amas d'étoiles chaudes qui allument la nébuleuse : le long de la Voie lactée (position, force)
    const LUM = (() => { const A = [0.284, 0.947, 0.151], n = (v) => { const l = Math.hypot(...v); return v.map((x) => x / l); }, X = n([A[1], -A[0], 0]), Y = [A[1] * X[2] - A[2] * X[1], A[2] * X[0] - A[0] * X[2], A[0] * X[1] - A[1] * X[0]];
      return new Float32Array(AMAS.flatMap(([th, la, R, f]) => { const c = Math.sqrt(1 - la * la); return [0, 1, 2].map((i) => (A[i] * la + c * (Math.cos(th) * X[i] + Math.sin(th) * Y[i])) * R).concat(f); })); })();
    const ANG = [3.1, 5.6, 0.3]; // part du ciel de chaque système
    const bkF = gl.createFramebuffer(); const tBk = performance.now(); let nBk = -1, skyK = 0, nTu = QL > 1 ? 6 : 2; const TU = 4, NBK = 6 * TU * TU;
    const lisser = () => { const t = gl.createTexture(); gl.activeTexture(gl.TEXTURE12); gl.bindTexture(gl.TEXTURE_CUBE_MAP, t); gl.texStorage2D(gl.TEXTURE_CUBE_MAP, SKM, gl.RGBA8, SKN, SKN);
      [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]].forEach(([k, v]) => gl.texParameteri(gl.TEXTURE_CUBE_MAP, k, v)); gl.bindTexture(gl.TEXTURE_CUBE_MAP, null);
      gl.useProgram(P_LS.p); gl.uniform1f(P_LS.u.uPa, 2 / SKN); gl.viewport(0, 0, SKN, SKN); for (let f = 0; f < 6; f++) { gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_CUBE_MAP_POSITIVE_X + f, t, 0); gl.uniform1i(P_LS.u.uFace, f); gl.drawArrays(gl.TRIANGLES, 0, 3); }
      gl.activeTexture(gl.TEXTURE4); gl.bindTexture(gl.TEXTURE_CUBE_MAP, t); gl.deleteTexture(tSky); tSky = t; gl.activeTexture(gl.TEXTURE0); };
    const cuire = (nb) => { if (nBk >= NBK) return; gl.bindFramebuffer(gl.FRAMEBUFFER, bkF); gl.disable(gl.BLEND); gl.disable(gl.DEPTH_TEST); gl.bindVertexArray(vBg);
      if (nBk < 0) { gl.viewport(0, 0, N3, N3); gl.useProgram(P_N3.p); for (let z = 0; z < N3; z++) { gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, tN3, 0, z); gl.uniform1f(P_N3.u.uZ, (z + 0.5) / N3); gl.drawArrays(gl.TRIANGLES, 0, 3); }
        gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, null, 0, 0); gl.activeTexture(gl.TEXTURE5); gl.generateMipmap(gl.TEXTURE_3D); gl.activeTexture(gl.TEXTURE0); nBk = 0; ombrePorte(); gl.bindFramebuffer(gl.FRAMEBUFFER, bkF); gl.bindVertexArray(vBg); }
      gl.useProgram(P_SB.p); gl.uniform1i(P_SB.u.uOb, SOFT ? 36 : QL > 1 ? 90 : (QL ? 72 : 56)); gl.uniform1i(P_SB.u.uNj, SOFT ? 1 : QL > 1 ? 3 : 2); gl.uniform1f(P_SB.u.uSd, 0.84); gl.uniform1f(P_SB.u.uEt, 0.5); gl.uniform1f(P_SB.u.uRe, 0.55); gl.uniform4fv(P_SB.u.uLu, LUM); gl.uniform1i(P_SB.u.uNl, AMAS.length); gl.uniform1f(P_SB.u.uCo, 0.545); gl.uniform1i(P_SB.u.uNs, SOFT ? 4 : 6); gl.viewport(0, 0, SKN, SKN); gl.enable(gl.SCISSOR_TEST); const c = SKN / TU;
      for (let i = 0; i < nb && nBk < NBK; i++, nBk++) { const fa = Math.floor(nBk / (TU * TU)), t = nBk % (TU * TU); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_CUBE_MAP_POSITIVE_X + fa, tSky, 0); gl.scissor((t % TU) * c, Math.floor(t / TU) * c, c, c); gl.uniform1i(P_SB.u.uFace, fa); gl.drawArrays(gl.TRIANGLES, 0, 3); }
      gl.disable(gl.SCISSOR_TEST);
      if (nBk >= NBK) { lisser(); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, null, 0); gl.activeTexture(gl.TEXTURE4); gl.generateMipmap(gl.TEXTURE_CUBE_MAP); gl.texParameteri(gl.TEXTURE_CUBE_MAP, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR); gl.activeTexture(gl.TEXTURE0); mk('ciel'); } };
    // mondes : une petite image de chacun d'office, une grande pour celui qu'on regarde de près ; par tuiles, jamais tout d'un coup
    const NB = QL > 1 ? 256 : 128, NG = QL > 1 ? 1024 : (QL ? 512 : 256), TC = QL > 1 ? 256 : 128;
    const mkMonde = (n) => { const t = [0, 1, 2].map(() => { const x = gl.createTexture(); gl.activeTexture(gl.TEXTURE12); gl.bindTexture(gl.TEXTURE_CUBE_MAP, x); gl.texStorage2D(gl.TEXTURE_CUBE_MAP, Math.floor(Math.log2(n)) + 1, gl.RGBA8, n, n);
        [[gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]].forEach(([k, v]) => gl.texParameteri(gl.TEXTURE_CUBE_MAP, k, v));
        if (anisC) gl.texParameterf(gl.TEXTURE_CUBE_MAP, anisC.TEXTURE_MAX_ANISOTROPY_EXT, Math.min(4, ANI)); return x; }); gl.activeTexture(gl.TEXTURE0); return { n, t, i: 0, ok: false }; };
    const tUZ = gl.createTexture(), uzF = gl.createFramebuffer(); gl.activeTexture(gl.TEXTURE12); gl.bindTexture(gl.TEXTURE_2D, tUZ); gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA32UI, TC, TC); [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER].forEach((k) => gl.texParameteri(gl.TEXTURE_2D, k, gl.NEAREST)); gl.activeTexture(gl.TEXTURE0); gl.bindFramebuffer(gl.FRAMEBUFFER, uzF); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tUZ, 0); gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    const cuF = gl.createFramebuffer(), GROS = { M: null, p: null, k: 0 };
    // une tuile du monde p dans l'image M ; vrai quand la dernière est posée
    const cuireMonde = (p, M) => { const nt = M.n / Math.min(TC, M.n), P = P_CUS[p.k], u = P.u, fa = Math.floor(M.i / (nt * nt)), q = M.i % (nt * nt), c = M.n / nt, tx = (q % nt) * c, ty = Math.floor(q / nt) * c;
      gl.disable(gl.BLEND); gl.disable(gl.DEPTH_TEST); gl.bindVertexArray(vBg); gl.bindFramebuffer(gl.FRAMEBUFFER, uzF); gl.viewport(-tx, -ty, M.n, M.n);
      gl.useProgram(P.p); gl.uniform1i(u.uFace, fa); gl.uniform1f(u.uSd, p.seed); gl.uniform1f(u.uEp, Math.PI / 2 / M.n); gl.uniform1f(u.uDet, M.n >= 512 ? 1 : 0); gl.uniform1i(u.uOct, M.n >= 1024 ? 8 : (M.n >= 512 ? 7 : (M.n >= 256 ? 6 : 5)));
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      gl.bindFramebuffer(gl.FRAMEBUFFER, cuF); M.t.forEach((t, j) => gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0 + j, gl.TEXTURE_CUBE_MAP_POSITIVE_X + fa, t, 0)); gl.drawBuffers([gl.COLOR_ATTACHMENT0, gl.COLOR_ATTACHMENT1, gl.COLOR_ATTACHMENT2]);
      gl.viewport(tx, ty, c, c); gl.useProgram(P_UZ.p); gl.activeTexture(gl.TEXTURE12); gl.bindTexture(gl.TEXTURE_2D, tUZ); gl.activeTexture(gl.TEXTURE0); gl.uniform1i(P_UZ.u.uZ, 12); gl.uniform2i(P_UZ.u.uOf, tx, ty); gl.drawArrays(gl.TRIANGLES, 0, 3); M.i++;
      if (M.i < 6 * nt * nt) return false;
      M.t.forEach((t, j) => { gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0 + j, gl.TEXTURE_CUBE_MAP_POSITIVE_X, null, 0); gl.activeTexture(gl.TEXTURE12); gl.bindTexture(gl.TEXTURE_CUBE_MAP, t); gl.generateMipmap(gl.TEXTURE_CUBE_MAP); }); gl.activeTexture(gl.TEXTURE0); M.ok = true; return true; };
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
    const view = { suivi: CHEZ, gate: null, get follow() { return this.suivi; }, set follow(v) { this.suivi = v; this.gate = null; }, focus: self.PM[CHEZ].sys.id, sel: CHEZ, hov: null };
    const SYSD = (S) => S.rmax * 3.0;
    const FOLD = MOB ? 700 : 480, FOLE = MOB ? 0.98 : 0.42;
    const GM = {}; self.G.forEach((g) => { GM[g.id] = g; });
    // une porte se regarde du côté de son étoile, un peu de travers : on voit l'autre système dans l'anneau
    const GD = MOB ? 172 : 88, azG = (g) => Math.atan2(-g.u[0], -g.u[2]) + 0.42;
    const tgt = (h) => view.follow ? posAt(view.follow && self.PM[view.follow], h) : view.gate ? GM[view.gate].pos.slice() : self.SYSM[view.focus].c.slice();
    const azFor = (id, h) => { const p = self.PM[id], th = Math.PI * 2 * lonT(p, h), ph = MOB ? 0.3 : 1.0; const a = th + Math.PI - ph; return Math.atan2(Math.cos(a), Math.sin(a)); };
    const cs = { t: [0, 0, 0], az: 0, el: FOLE, dist: FOLD }, ct = { az: 0, el: FOLE, dist: FOLD };
    // options de la planche (captures) : #sys=kessir, #sel=celean, #z=0.5
    { const m1 = /sys=(\w+)/.exec(HASH), m2 = /sel=([\w-]+)/.exec(HASH), m3 = /z=([0-9.]+)/.exec(HASH);
      if (m1 && self.SYSM[m1[1]]) { view.follow = null; view.focus = m1[1]; view.sel = null; ct.dist = SYSD(self.SYSM[m1[1]]); ct.el = 0.62; }
      if (m2 && self.PM[m2[1]]) { view.follow = m2[1]; view.sel = m2[1]; view.focus = self.PM[m2[1]].sys.id; ct.dist = 300; }
      else if (m2 && self.FI[m2[1]]) { view.sel = m2[1]; if (m3) { view.follow = null; view.gate = m2[1]; view.focus = GM[m2[1]].S.id; ct.dist = GD; ct.el = 0.15; } }
      if (m3) ct.dist *= +m3[1]; }
    ct.az = view.follow ? azFor(view.follow, sim) : view.gate ? azG(GM[view.gate]) : -0.5; { const m = /az=([-0-9.]+)/.exec(HASH); if (m) ct.az += +m[1]; }
    const PG = /plonge=([0-9.]+)/.exec(HASH), PV = /vol=([0-9.]+)/.exec(HASH), PS = /sortie=([0-9.]+)/.exec(HASH);
    if (view.follow === CHEZ && !/z=/.test(HASH)) ct.dist = FOLD;
    Object.assign(cs, ct); cs.t = tgt(sim);
    const minD = () => view.follow ? self.PM[view.follow].R * 3.2 : view.gate ? 34 : 120, maxD = () => SYSD(self.SYSM[view.focus]) * 1.6;

    // ---------- interface par-dessus ----------
    const card = $('es-card'), cName = $('es-c-name'), cTag = $('es-c-tag'), cIci = $('es-c-ici'), cInfo = $('es-c-info'), cRows = $('es-c-rows'), cGo = $('es-c-go'), cFol = $('es-c-follow');
    const lead = $('es-ld'), leadD = $('es-ldd'), selC = $('es-sc'), selT = $('es-tk'), clockEl = $('es-clock'), playIc = $('es-play-ic'), playB = $('es-play');
    const LB_ = {}; PL.forEach((p) => { LB_[p.id] = { box: $('es-lb-' + p.id), mk: $('es-mk-' + p.id) }; });
    const SL = {}; SYS.forEach((S) => { SL[S.id] = $('es-sl-' + S.id); });
    const tabs = SYS.map((S) => $('es-tab-' + S.id));
    const grain = $('es-grain');
    { const g = document.createElement('canvas'); g.width = g.height = 160; const c = g.getContext('2d'); const im = c.createImageData(160, 160); for (let i = 0; i < im.data.length; i += 4) { const v = Math.random() * 255; im.data[i] = im.data[i + 1] = im.data[i + 2] = v; im.data[i + 3] = 255; } c.putImageData(im, 0, 0); grain.style.display = 'none'; } // le grain est tiré dans l'image finale, sans motif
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
      const gate = !!F.gate; cFol.style.display = 'flex';
      cGo.textContent = gate ? 'INACTIVE' : 'VUE SURFACE'; cGo.setAttribute('href', gate ? '#' : (F.href || '#'));
      cGo.style.background = gate ? 'transparent' : '#43d1ff'; cGo.style.borderColor = gate ? 'rgba(120,190,255,.2)' : '#43d1ff'; cGo.style.color = gate ? '#6f88ad' : '#03101c';
      cGo.setAttribute('aria-disabled', gate ? 'true' : 'false'); cardH = card.offsetHeight || 170;
    };
    let dirty = true; const touch = () => { dirty = true; };
    const calme = veilleur();

    // mise en scène : arrivée (on plonge sur le système et on se pose sur Teide), voyage d'un système à l'autre par les onglets
    const FIN = /fin/.test(HASH) || /sys=|sel=/.test(HASH) || root.dataset.fin === '1', INTRO_D = RM || FIN || LOW ? 0 : (window.__fondationVue || '').includes('versEspace') ? 4400 : 5600, FLY_D = 3200, FLY_FAR = 4600, DIVE_D = 3600;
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
    let fromExit = null, passGal = false, partir = false, entrer = false;
    const vig = Array.from(root.children).find((e) => /radial-gradient/.test(e.getAttribute('style') || ''));
    // relais (D756) : la dernière image de la vue qu'on quitte reste à l'écran jusqu'à ce que la suivante soit prête, puis les deux se fondent ; plus de trou noir entre l'Espace et la Galaxie
    const donner = (vers) => { try { const c = document.createElement('canvas'); c.width = cv.width; c.height = cv.height; c.getContext('2d').drawImage(cv, 0, 0); window.__fondationRelais = { c, vers, t: Date.now() }; } catch (e) {} };
    let tLache = -1e9, relais = ((R) => { window.__fondationRelais = null; if (!R || R.vers !== 'espace' || Date.now() - R.t > 5000 || RM) return null; R.c.style.cssText = 'position:absolute;left:0;top:0;width:100%;height:100%;pointer-events:none'; cv.insertAdjacentElement('afterend', R.c); return R.c; })(window.__fondationRelais);
    const lacher = () => { const c = relais; relais = null; if (!c) return; tLache = performance.now(); c.style.transition = 'opacity .75s ease-in-out'; c.style.opacity = '0'; setTimeout(() => c.remove(), 850); };
    const sendGal = () => { const S = self.SYSM[view.focus]; sendVue({ k: 'versGalaxie', sys: S.id, az: cs.az, el: cs.el, dist: cs.dist / KD }); };
    const startSortie = () => { fromExit = { st: snap(), ct: Object.assign({}, ct), follow: view.follow, gate: view.gate, sel: view.sel }; fromSt = snap(); view.follow = null; view.sel = null; fillCard(); phase = 'sortie'; tPh = performance.now(); touch(); };
    const endSortie = () => { if (fromExit) { Object.assign(cs, fromExit.st); Object.assign(ct, fromExit.ct); view.follow = fromExit.follow; view.gate = fromExit.gate; view.sel = fromExit.sel; fillCard(); }
      phase = 'rest'; blur = 0; fade = 0; uiA = 1; wash = 0; touch(); };
    const goSys = (id) => { const S = self.SYSM[id]; if (!S) return; const was = self.SYSM[view.focus]; fromSt = snap();
      const same = S === was && !view.follow && !view.gate; view.follow = null; view.focus = id; view.sel = null; fillCard(); setTabs();
      ct.dist = SYSD(S); ct.el = 0.62; if (!same) { const dv = sub(S.c, fromSt.t); ct.az = Math.atan2(-dv[0], -dv[2]) + 0.35; }
      if (RM || LOW || same) { phase = 'rest'; } else { phase = 'vol'; tPh = performance.now(); } touch(); };
    const followSel = () => { const g = GM[view.sel]; if (g) { fromSt = snap(); view.follow = null; view.gate = g.id; if (view.focus !== g.S.id) { view.focus = g.S.id; setTabs(); } ct.dist = GD; ct.az = azG(g); ct.el = 0.15; if (!RM && !LOW) { phase = 'vol'; tPh = performance.now(); } touch(); return; }
      const p = self.PM[view.sel]; if (!p) return; fromSt = snap(); view.follow = p.id; if (view.focus !== p.sys.id) { view.focus = p.sys.id; setTabs(); }
      ct.dist = Math.max(minD(), p.R * 14); ct.az = azFor(p.id, sim); ct.el = 0.36; if (!RM && !LOW) { phase = 'vol'; tPh = performance.now(); } touch(); };
    const recadrer = () => { fromSt = snap(); view.follow = CHEZ; view.focus = self.PM[CHEZ].sys.id; view.sel = CHEZ; setTabs(); fillCard(); ct.dist = FOLD; ct.el = FOLE; ct.az = azFor(CHEZ, sim);
      if (!RM && !LOW) { phase = 'vol'; tPh = performance.now(); } touch(); };

    const startDive = () => { const p = self.PM[view.sel]; if (!p) return false; fromDive = { st: snap(), ct: Object.assign({}, ct), follow: view.follow, gate: view.gate, focus: view.focus };
      divePla = p; fromSt = snap(); view.follow = p.id; if (view.focus !== p.sys.id) { view.focus = p.sys.id; setTabs(); } phase = 'plonge'; tPh = performance.now(); touch(); return true; };
    const endDive = () => { if (fromDive) { Object.assign(cs, fromDive.st); Object.assign(ct, fromDive.ct); view.follow = fromDive.follow; view.gate = fromDive.gate; view.focus = fromDive.focus; setTabs(); }
      phase = 'rest'; dive = 0; blur = 0; fade = 0; uiA = 1; divePla = null; touch(); };
    // la carte sort des nuages : la dernière image de la plongée reste au-dessus de la page suivante, grandit et s'ouvre (D756)
    const percer = () => { try { const c = document.createElement('canvas'), b = cv.getBoundingClientRect(); c.width = Math.round(cv.width / 2); c.height = Math.round(cv.height / 2); c.getContext('2d').drawImage(cv, 0, 0, c.width, c.height);
        c.style.cssText = 'position:fixed;z-index:15;pointer-events:none;left:' + b.left + 'px;top:' + b.top + 'px;width:' + b.width + 'px;height:' + b.height + 'px;clip-path:inset(0)'; document.body.appendChild(c); setTimeout(() => c.remove(), 2600);
        const g = () => { const a = c.animate([{ opacity: 1, transform: 'scale(1)' }, { opacity: 0.86, transform: 'scale(1.12)', offset: 0.3 }, { opacity: 0, transform: 'scale(1.75)' }], { duration: 1500, easing: 'cubic-bezier(.35,.05,.45,1)', fill: 'forwards' }); a.onfinish = () => c.remove(); }; requestAnimationFrame(() => requestAnimationFrame(g)); } catch (e) {} };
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
      if (s) { view.sel = s.id; fillCard(); if (dbl && (self.PM[s.id] || GM[s.id])) followSel(); } else if (!dbl) { view.sel = null; fillCard(); } touch(); };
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
    if (galA) { const h = (e) => { if (passGal) { passGal = false; return; } if (RM || LOW) { sendGal(); return; } e.preventDefault(); if (phase === 'rest' || phase === 'intro' || phase === 'vol') { if (relais) lacher(); startSortie(); } }; galA.addEventListener('click', h); clicks.push([galA, h]); }
    this.off = () => { root.removeEventListener('pointerdown', onDown); root.removeEventListener('pointermove', onMove); root.removeEventListener('pointerup', onUp); root.removeEventListener('pointerleave', onLeave);
      root.removeEventListener('wheel', onWheel); window.removeEventListener('keydown', onKey); calme.fin(); clicks.forEach(([el, h]) => el.removeEventListener('click', h)); };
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
      if (checked && phase === 'rest' && !relais && !down && calme.saute(now, lastT)) return;
      if (!ready) {
        if (!progsReady() && now - T00 < 8000) { if (waited) return; waited = true; gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.clearColor(0, 0, 0, 1); gl.clear(gl.COLOR_BUFFER_BIT); return; }
        try { progsFinish(); } catch (e) { cancelAnimationFrame(self.raf); self.fail(e); return; }
        ready = true; mk('pret'); t0 = tPh = lastT = now;
      }
      if (nPla < 9) { try { if (PM.img1) { const la = (n) => P_PLA.ok && ORDRE.slice(0, n).every((k) => P_CUS[k] && P_CUS[k].ok); demander(la(premiers) ? 9 : la(1) ? premiers : 1); } plaReady(); } catch (e) { cancelAnimationFrame(self.raf); self.fail(e); return; } }
      if (!PM.img1) mk('img1'); else if (!PM.img2) mk('img2');
      const lastT0 = lastT, dt = Math.min(0.05, (now - lastT) / 1000); lastT = now; const still = RM || LOW; const T = still ? 0 : (now - t0) / 1000;
      if (!checked) { const raw = (now - lastT0) / 1000; if (!document.hidden && raw < 0.25) { nF++; if (nF > 20) dts.push(raw); } if (nF === 80) { dts.sort((a, b) => a - b); acc = dts[dts.length >> 1]; nF = 0; dts.length = 0;
          if (QL > 1 && acc > 0.021) { QL = 1; scale = Math.min(scale, 1); setSize(); mkAll(); } else if (acc > 0.03 && scale > 0.7) { scale = 0.7; setSize(); mkAll(); } else { checked = true; if (acc > 0.05) { LOW = true; QL = 0; } } } }
      if (playing) simV += dt * 0.4;
      // À l'arrivée, elles finissent leur course (les deux dernières heures) et s'arrêtent à leur place.
      if (self.heure) sim = self.heure() - (phase === 'intro' ? 2 * (1 - ease(Math.min(1, (now - tPh) / INTRO_D))) : 0); else sim = simV;
      if (now - lastClock > 500) { lastClock = now; const dd = Math.floor(sim / 24), hh = sim - dd * 24, h = Math.floor(hh), m = Math.floor((hh - h) * 60);
        if (clockEl) clockEl.textContent = ['LUN', 'MAR', 'MER', 'JEU', 'VEN', 'SAM', 'DIM'][((dd % 7) + 7) % 7] + ' · ' + String(h).padStart(2, '0') + ' h ' + String(m).padStart(2, '0'); if (view.sel) fillCard(); }
      // caméra
      const k = 1 - Math.exp(-dt * 5);
      const drift = still ? 0 : 0.04 * Math.sin(T * 2 * Math.PI / 90);
      const goal = { t: tgt(sim), az: ct.az + drift, el: ct.el, dist: ct.dist };
      if (relais) { if (nBk < NBK && now - t0 < 1500) tPh = now; else lacher(); } else if (phase === 'intro' && now - tLache < 380) tPh = now;
      if (phase === 'intro') {
        const PF = /p=([0-9.]+)/.exec(HASH); if (PF) tPh = now - (+PF[1]) * INTRO_D;
        const p = Math.min(PF ? 0.999 : 1, (now - tPh) / INTRO_D), e = ease(p);
        const C0 = [-693, -10, 1200], from = VUE ? { t: C0, az: VUE.az, el: VUE.el, dist: VUE.dist } : { t: C0, az: goal.az - 1.1, el: 0.92, dist: MOB ? 7400 : 5600 };
        let daz = goal.az - from.az; daz = Math.atan2(Math.sin(daz), Math.cos(daz));
        cs.t = [0, 1, 2].map((i) => lerp(from.t[i], goal.t[i], ease(Math.min(1, p * 1.15)))); cs.az = goal.az - daz * (1 - e); cs.el = lerp(from.el, goal.el, e); cs.dist = Math.exp(lerp(Math.log(from.dist), Math.log(goal.dist), e));
        fade = VUE ? 1 : Math.min(1, (now - tPh) / 1000); uiA = Math.max(0, Math.min(1, (p - 0.78) / 0.2)); if (p >= 1) phase = 'rest';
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
        if (phase === 'plonge' && p >= 1 && !PG) { phase = 'parti'; tPh = now; entrer = true; }
        if (phase === 'parti' && now - tPh > 1500) endDive();
      } else if (phase === 'sortie' || phase === 'partiG') {
        const S = self.SYSM[view.focus]; if (PS) tPh = now - Math.min(0.999, +PS[1]) * EXIT_D;
        const p = phase === 'partiG' ? 1 : Math.min(PS ? 0.999 : 1, (now - tPh) / EXIT_D), e = ease(p);
        cs.t = [0, 1, 2].map((i) => lerp(fromSt.t[i], S.c[i], ease(Math.min(1, p / 0.5)))); cs.az = fromSt.az + 0.3 * e; cs.el = lerp(fromSt.el, 0.92, e);
        cs.dist = Math.exp(lerp(Math.log(fromSt.dist), Math.log(Math.max(fromSt.dist, EXD(S))), p * p * (3 - 2 * p))); // le recul finit en douceur : la Galaxie reprend la même image, à l'arrêt
        uiA = Math.max(0, 1 - p * 4); blur = still ? 0 : Math.sin(Math.PI * p) * 0.3; fade = 1; wash = Math.max(0, Math.min(1, (p - 0.4) / 0.5)) * 0.85;
        if (phase === 'sortie' && p >= 1 && !PS) { phase = 'partiG'; tPh = now; partir = true; }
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

      if (still) { const key = [cs.t.join(','), cs.az, cs.el, cs.dist, fade, uiA, view.sel, view.hov, sim.toFixed(3), cv.width, phase, nPla, GROS.k].join('|'); if (key === lastKey && !dirty) return; lastKey = key; dirty = false; }

      if (blur > 0) { const bt = divePla ? posAt(divePla, sim) : goal.t, q = proj(bt); if (q.ok) blurC = [q.x / W, 1 - q.y / HH]; }
      // ---------- rendu ----------
      if (nBk < NBK) { nTu = still ? NBK : SOFT ? 16 : dt < 0.030 ? Math.min(16, nTu * 1.6) : Math.max(performance.now() - tBk > 2500 ? 8 : 2, nTu * 0.6); cuire(Math.round(nTu)); dirty = true; } else if (skyK < 1) { skyK = still ? 1 : Math.min(1, skyK + dt * 2.2); dirty = true; }
      const visible = (it, m) => it.q.w > -it.R * m && (it.q.ok ? (it.q.x > -it.R * it.q.k * m - 40 && it.q.x < W + it.R * it.q.k * m + 40 && it.q.y > -it.R * it.q.k * m - 40 && it.q.y < HH + it.R * it.q.k * m + 40) : false);
      // les mondes se cuisent un peu à chaque image : d'abord ceux du système regardé, puis la grande image de celui qui s'approche
      { let nb = QL > 1 ? 4 : (LOW ? 6 : SOFT ? 10 : 2); const dv = (it) => it.R * it.q.k * scale;
        if (nPla < 9 && P_PLA.ok) for (const p of PL.slice().sort((a, b) => (a.id === CHEZ ? 0 : a.sys.id === view.focus ? 1 : 2) - (b.id === CHEZ ? 0 : b.sys.id === view.focus ? 1 : 2))) { if (!P_CUS[p.k] || !P_CUS[p.k].ok) continue; if (!p.M) p.M = mkMonde(NB);
          while (nb > 0 && !p.M.ok) { nb--; if (cuireMonde(p, p.M)) { nPla++; if (p.id === CHEZ) mk('chez'); if (nPla === 9) mk('planetes'); } dirty = true; } if (nb <= 0) break; }
        let g = null; items.forEach((it) => { if (it.kind === 'pla' && it.p.M && it.p.M.ok && it.q.ok && dv(it) > NB * 0.36 && visible(it, 1) && (!g || dv(it) > dv(g))) g = it; });
        if (g && g.p !== GROS.p) { if (GROS.p && GROS.M.ok && GROS.k > 0) { GROS.k = still ? 0 : Math.max(0, GROS.k - dt * 6); dirty = true; } else { if (!GROS.M) GROS.M = mkMonde(NG); GROS.p = g.p; GROS.k = 0; GROS.M.i = 0; GROS.M.ok = false; } }
        else if (GROS.p && !GROS.M.ok && nPla > 2) { while (nb > 0 && !GROS.M.ok) { nb--; cuireMonde(GROS.p, GROS.M); } dirty = true; }
        else if (GROS.p && GROS.M.ok && GROS.k < 1) { GROS.k = still ? 1 : Math.min(1, GROS.k + dt * 2.5); dirty = true; } }
      gl.bindFramebuffer(gl.FRAMEBUFFER, RT.ms ? RT.ms.f : RT.sc.f); gl.viewport(0, 0, cv.width, cv.height);
      gl.depthMask(true); gl.clearDepth(1); gl.clear(gl.DEPTH_BUFFER_BIT); gl.disable(gl.DEPTH_TEST); gl.disable(gl.BLEND);
      const foc = self.SYSM[view.focus];
      // teinte du fond : celle du système le plus proche de la caméra
      const sw = SYS.map((S) => 1 / Math.pow(Math.max(200, Math.hypot(...sub(S.c, cam.e))), 3)), wsum = sw.reduce((a, b) => a + b, 0), ms = (k) => [0, 1, 2].map((j) => SYS.reduce((a, S, i) => a + S[k][j] * sw[i] / wsum, 0)), AMB = ms('amb');
      gl.useProgram(P_BG.p); gl.bindVertexArray(vBg); { const u = P_BG.u;
        gl.uniform3fv(u.uF, cam.F); gl.uniform3fv(u.uR, cam.R); gl.uniform3fv(u.uU, cam.U); gl.uniform3fv(u.uPA, ms('pA')); gl.uniform3fv(u.uPB, ms('pB')); gl.uniform3fv(u.uPC, ms('pC')); gl.uniform3fv(u.uPD, ms('pD')); gl.uniform3fv(u.uRo, sw.map((v) => v / wsum)); gl.uniform2f(u.uTan, tanX, tanY); gl.uniform2f(u.uShift, SHX, SHY);
        gl.uniform3fv(u.uAn, ANG); gl.uniform1f(u.uK, skyK * 0.92); gl.uniform3fv(u.uLn, LOIN); gl.uniform1f(u.uFade, fade); }
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE);
      gl.useProgram(P_SK.p); gl.bindVertexArray(vSk); gl.uniformMatrix4fv(P_SK.u.uVP, false, cam.VP); gl.uniform3fv(P_SK.u.uE, cam.e); gl.uniform1f(P_SK.u.uPt, Math.max(0.8, scale * HH / 900)); gl.uniform1f(P_SK.u.uFade, fade * skyK); gl.uniform1f(P_SK.u.uT, T); gl.uniform1f(P_SK.u.uRM, still ? 1 : 0); gl.uniform1f(P_SK.u.uAg, ANG[sw.indexOf(Math.max(...sw))]);
      gl.drawArrays(gl.POINTS, 0, NSK);
      gl.useProgram(P_ST.p); gl.bindVertexArray(vSt); gl.uniformMatrix4fv(P_ST.u.uVP, false, cam.VP); gl.uniform1f(P_ST.u.uPx, cam.py * HH * scale / 2); gl.uniform1f(P_ST.u.uT, T); gl.uniform1f(P_ST.u.uFade, fade); gl.uniform1f(P_ST.u.uRM, still ? 1 : 0);
      gl.drawArrays(gl.POINTS, 0, NST);

      // passe A : ce qui est plein (astres, portes, cailloux), avec profondeur ; de l'arrière vers l'avant pour lisser les bords
      gl.enable(gl.DEPTH_TEST); gl.depthFunc(gl.LEQUAL); gl.depthMask(true); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
      const SC = new Float32Array([].concat(...SYS.map((S) => S.c))), LC = new Float32Array([].concat(...SYS.map((S) => S.light))), RC = new Float32Array([].concat(...SYS.map((S) => S.rock))), SK = new Float32Array(SYS.map((S) => S.kN));
      const ptsU = (mode) => { const u = P_RK.u; gl.useProgram(P_RK.p); gl.uniformMatrix4fv(u.uVP, false, cam.VP); gl.uniform3fv(u.uSC, SC); gl.uniform3fv(u.uLC, LC); gl.uniform3fv(u.uRC, RC); gl.uniform1fv(u.uSK, SK); gl.uniform1fv(u.uGRs, new Float32Array(SYS.map((S) => S.gR)));
        gl.uniform1f(u.uSim, simV); gl.uniform1f(u.uPx, cam.py * HH * scale / 2); gl.uniform1f(u.uMode, mode); gl.uniform1f(u.uFade, fade); gl.uniform3fv(u.uBR, cam.R); gl.uniform3fv(u.uBU, cam.U); gl.uniform3fv(u.uBB, cam.B); gl.uniform3fv(u.uE, cam.e); gl.uniform1i(u.uOct, 3); };
      // rochers proches en relief : ceux qui dépassent quelques pixels (les plus gros d'abord, 700 au plus)
      const uPxv = cam.py * HH * scale / 2, cand = [], candP = []; let mx = 1e9;
      if (!LOW) { const M = cam.VP; for (let i = 0; i < nRk; i++) { const o = i * 8, r = rocks[o], si = rocks[o + 4], S = SYS[si], an = rocks[o + 1] + 6.2831853 * S.kN * Math.pow(r, -1.5) * simV / 24;
          const x = S.c[0] + Math.cos(an) * r, y = S.c[1] + rocks[o + 2], z = S.c[2] + Math.sin(an) * r, w = M[3] * x + M[7] * y + M[11] * z + M[15]; if (w < 0.5) continue;
          const px = rocks[o + 3] * uPxv / w; if (px > 2.4) (px > 9 ? cand : candP).push([px, x, y, z, rocks[o + 3], rocks[o + 5], si]); }
        const tri = (l, n) => { if (l.length > n) { l.sort((a, b) => b[0] - a[0]); l.length = n; return l[n - 1][0]; } return 0; }; mx = 2.4; if (tri(cand, RMG.RMAX)) mx = 9; mx = Math.max(mx, tri(candP, RMP.RMAX)); }
      ptsU(0); gl.uniform1f(P_RK.u.uMx, mx); gl.bindVertexArray(vRk); gl.drawArrays(gl.POINTS, 0, nRk);
      [[cand, RMG], [candP, RMP]].forEach(([l, G]) => { if (!l.length) return; l.forEach((c, i) => G.RI.set([c[1], c[2], c[3], c[4], c[5], c[6], 0, 0], i * 8)); gl.useProgram(P_RM.p); const u = P_RM.u;
        gl.uniformMatrix4fv(u.uVP, false, cam.VP); gl.uniform3fv(u.uRC, RC); gl.uniform3fv(u.uSC, SC); gl.uniform3fv(u.uLC, LC); gl.uniform3fv(u.uE, cam.e); gl.uniform1f(u.uT, T); gl.uniform1f(u.uFade, fade); gl.uniform3fv(u.uAmb, AMB); gl.uniform1i(u.uOct, 3);
        gl.bindVertexArray(G.v); gl.bindBuffer(gl.ARRAY_BUFFER, G.riBuf); gl.bufferSubData(gl.ARRAY_BUFFER, 0, G.RI, 0, l.length * 8); gl.disable(gl.BLEND); gl.drawArraysInstanced(gl.TRIANGLES, 0, G.n, l.length); gl.enable(gl.BLEND); });
      items.sort((a, b) => b.z - a.z);
      gl.bindVertexArray(vQd);
      const pxW = (it) => 1 / Math.max(1e-4, it.q.k * scale);
      const cover = (it, f, S0) => { const D = Math.hypot(...sub(it.C, cam.e)), Rr = it.R * f; return D > Rr * 1.002 ? Math.min(400, Math.max(S0, 1.1 * f * D / Math.sqrt(D * D - Rr * Rr))) : 400; };
      const imp = (P, it, S, pass) => { const u = P.u; const [bx, by] = bb(it.C); gl.uniformMatrix4fv(u.uVP, false, cam.VP); gl.uniform3fv(u.uC, it.C); gl.uniform3fv(u.uBx, bx); gl.uniform3fv(u.uBy, by); gl.uniform3fv(u.uE, cam.e);
        gl.uniform1f(u.uR, it.R); gl.uniform1f(u.uS, it.R * S); gl.uniform1f(u.uT, T); gl.uniform1f(u.uPass, pass); gl.uniform1f(u.uPx, pxW(it)); gl.uniform1f(u.uFade, fade); };
      const pxR = (it) => it.R * it.q.k;
      const OCC = new Float32Array(12);
      const lum = (S) => S.light.map((v) => v * LI);
      const gE = (it) => { if (it.g.S.id === view.focus) return 1; const v = Math.max(0, Math.min(1, (pxR(it) - 20) / 16)); return v * v * (3 - 2 * v); };
    const loin = (S) => (1 - gradeW[S.i]) * Math.max(0, Math.min(1, Math.hypot(...sub(S.c, cam.e)) / S.gR - 1.6)); // les halos d'un système lointain se perdent dans sa brume
      const petit = (r) => 1 - Math.max(0, Math.min(1, (r - 46) / 170)); // 1 : un monde vu de loin, 0 : en gros plan
      const plaU = (u, it) => { const p = it.p, S = p.sys, r = pxR(it), pt = petit(r), lk = 1.02 - 0.80 * (1 - pt); gl.uniform3fv(u.uLc, lum(S).map((v) => v * (1 + 0.10 * pt))); gl.uniform3fv(u.uAmb, S.amb); gl.uniform1f(u.uAh, p.ah); gl.uniform1f(u.uDet, LOW ? 0 : Math.max(0, Math.min(1, (r - 60) / 290)));
        gl.uniform1f(u.uCS, LOW ? 0 : Math.max(0, Math.min(1, (r - 25) / 55))); gl.uniform1f(u.uCity, p.city); gl.uniform1f(u.uSunA, S.sR / Math.max(1, Math.hypot(...sub(it.C, S.c)))); gl.uniform1f(u.uPt, pt); gl.uniform3fv(u.uFl, S.fog.map((v, i) => (v * 0.62 + 0.13 + 0.05 * i * 0) * lk));
        const gros = GROS.p === p && GROS.M && GROS.M.ok ? GROS.k : 0, n0 = gros > 0.5 ? NG : NB; gl.uniform1f(u.uGr, gros); gl.uniform1f(u.uFin, LOW ? 0 : Math.max(0, Math.min(1, (r * scale * 1.57 / n0 - 0.75) / 1.6)));
        p.M.t.forEach((t, j) => { gl.activeTexture(gl.TEXTURE6 + j); gl.bindTexture(gl.TEXTURE_CUBE_MAP, t); }); (gros > 0 ? GROS.M : p.M).t.forEach((t, j) => { gl.activeTexture(gl.TEXTURE9 + j); gl.bindTexture(gl.TEXTURE_CUBE_MAP, t); }); gl.activeTexture(gl.TEXTURE0);
        gl.uniform3fv(u.uClc, p.clc); gl.uniform3fv(u.uEm1, p.em[0]); gl.uniform3fv(u.uEm2, p.em[1]); gl.uniform1f(u.uFlow, p.k === 5 && !LOW ? 44 : 0); gl.uniform1f(u.uIr, p.k === 8 ? 1 : 0);
        let n = 0; items.forEach((o) => { if (o.kind === 'pla' && o.p !== p && o.p.sys === S && n < 3) { OCC.set([o.C[0], o.C[1], o.C[2], o.R], n * 4); n++; } }); gl.uniform1i(u.uNO, n); gl.uniform4fv(u.uOcc, OCC); };
      const ringOf = (p, C) => { const t = p.tilt + 0.2; const n = nrm([Math.sin(t) * 0.3, Math.cos(t), Math.sin(t)]); let x = nrm(cross(n, [0, 0, 1])); const y = cross(n, x); return { n, x, y }; };
      items.forEach((it) => {
        if (it.kind === 'sun') { if (!visible(it, 1.2) || pxR(it) < 0.4) return; const S = it.S; gl.useProgram(P_SUN.p); imp(P_SUN, it, cover(it, 1, 1.25), 0);
          gl.uniform3fv(P_SUN.u.uK1, S.k1); gl.uniform3fv(P_SUN.u.uK2, S.k2); gl.uniform1f(P_SUN.u.uSd, S.i * 7.3); gl.uniform1f(P_SUN.u.uCor, S.cor); gl.uniform1f(P_SUN.u.uStr, S.str); gl.uniform1i(P_SUN.u.uOct, LOW ? 4 : 5); gl.drawArrays(gl.TRIANGLES, 0, 6); }
        else if (it.kind === 'pla') { if (!P_PLA.ok || !it.p.M || !it.p.M.ok || !visible(it, 1.3) || pxR(it) < 0.6) return; const p = it.p, S = p.sys; gl.useProgram(P_PLA.p); imp(P_PLA, it, cover(it, 1, 1.25), 0); const u = P_PLA.u; plaU(u, it);
          const th = Math.PI * 2 * lonT(p, sim); const spin = p.tidal ? -th : p.spin * simV * 0.34 + p.seed; // un monde tourne lentement : c'est ce qui lui donne sa masse (D756)
          gl.uniform3fv(u.uL, S.c); gl.uniform3fv(u.uAtm, p.atmo); gl.uniform1f(u.uSpin, spin); gl.uniform1f(u.uTilt, p.tidal ? 0 : p.tilt); gl.uniform1f(u.uSd, p.seed); gl.uniform1f(u.uAtk, p.atk);
          if (p.ring) { const rg = ringOf(p, it.C); gl.uniform3fv(u.uRn, rg.n); gl.uniform2f(u.uRr, 1.36, 2.3); } else { gl.uniform3f(u.uRn, 0, 1, 0); gl.uniform2f(u.uRr, 0, 0); }
          gl.drawArrays(gl.TRIANGLES, 0, 6);
          if (p.ring) { const rg = ringOf(p, it.C); gl.useProgram(P_RI.p); const r = P_RI.u; gl.uniformMatrix4fv(r.uVP, false, cam.VP); gl.uniform3fv(r.uC, it.C); gl.uniform3fv(r.uBx, rg.x); gl.uniform3fv(r.uBy, rg.y); gl.uniform1f(r.uS, p.R * 2.35);
            gl.uniform3fv(r.uE, cam.e); gl.uniform3fv(r.uL, S.c); gl.uniform3fv(r.uLc, lum(S)); gl.uniform3fv(r.uAmb, S.amb); gl.uniform3fv(r.uRn, rg.n); gl.uniform1f(r.uR, p.R); gl.uniform1f(r.uFade, fade); gl.uniform1f(r.uSd, p.seed); gl.drawArrays(gl.TRIANGLES, 0, 6); } }
        else { if (!visible(it, 2.1) || pxR(it) < 0.8) return; const gr = gE(it); if (gr < 0.02) return; const g = it.g, S = g.S; gl.useProgram(P_GA.p); gl.bindVertexArray(vGa); const u = P_GA.u;
          const z = g.u, y = [0, 1, 0], x = cross(y, z);
          gl.uniformMatrix4fv(u.uVP, false, cam.VP); gl.uniform3fv(u.uO, g.pos); gl.uniform3fv(u.uX, x); gl.uniform3fv(u.uY, y); gl.uniform3fv(u.uZ, z); gl.uniform1f(u.uS, 15 * gr);
          gl.uniform3fv(u.uE, cam.e); gl.uniform3fv(u.uL, S.c); gl.uniform3fv(u.uLc, lum(S)); gl.uniform3fv(u.uAmb, S.amb); gl.uniform3fv(u.uGc, S.gc); gl.uniform1f(u.uT, T); gl.uniform1f(u.uFade, fade); gl.uniform1f(u.uSel, view.sel === g.id || view.hov === g.id ? 1 : 0);
          gl.uniform3fv(u.uPA, S.pA); gl.uniform3fv(u.uPB, S.pB); gl.uniform3fv(u.uPC, S.pC); gl.uniform1f(u.uAg, ANG[S.i]); gl.uniform4fv(u.uDu, [[0.30, 0.25, 0.20, 0.35], [0.33, 0.15, 0.09, 0.62], [0.42, 0.50, 0.62, 0.45]][S.i]);
          gl.disable(gl.BLEND); gl.drawArrays(gl.TRIANGLES, 0, pxR(it) > 42 ? nGate : nLoin); gl.enable(gl.BLEND); gl.bindVertexArray(vQd); }
      });

      // passe B : lumière et voiles (sans écrire la profondeur) : brume, poussières, orbites, halos, couronnes
      gl.depthMask(false);
      gl.useProgram(P_SYS.p); gl.bindVertexArray(vQd);
      SYS.forEach((S) => { const u = P_SYS.u; const dS = Math.hypot(...sub(S.c, cam.e)); if (dS > 9000) return;
        gl.uniformMatrix4fv(u.uVP, false, cam.VP); gl.uniform3fv(u.uC, S.c); gl.uniform1f(u.uSim, simV); gl.uniform1f(u.uGR, S.gR); gl.uniform1f(u.uFade, fade); gl.uniform1f(u.uK, S.i); gl.uniform3fv(u.uLc, S.light); gl.uniform3fv(u.uE, cam.e); gl.uniform1f(u.uSR, S.sR); gl.uniform1f(u.uKN, S.kN);
        const PSH = new Float32Array(12); let n = 0; items.forEach((o) => { if (o.kind === 'pla' && o.p.sys === S && n < 3) { PSH.set([o.C[0], o.C[1], o.C[2], o.R], n * 4); n++; } }); gl.uniform4fv(u.uPS, PSH);
        gl.blendFunc(gl.ONE, gl.ONE); gl.uniform1f(u.uY, 0); gl.uniform1f(u.uSz, S.gR * 1.02); gl.drawArrays(gl.TRIANGLES, 0, 6); });
      // la brume est calculée à part, en plus petit, puis fondue dans la scène
      { const u = P_VO.u, cible = RT.ms ? RT.ms.f : RT.sc.f; gl.bindFramebuffer(gl.FRAMEBUFFER, RT.vo.f); gl.viewport(0, 0, RT.vo.w, RT.vo.h); gl.disable(gl.BLEND); gl.disable(gl.DEPTH_TEST); gl.useProgram(P_VO.p); gl.bindVertexArray(vBg);
        gl.uniform3fv(u.uE, cam.e); gl.uniform3fv(u.uF, cam.F); gl.uniform3fv(u.uR, cam.R); gl.uniform3fv(u.uU, cam.U); gl.uniform2f(u.uTan, tanX, tanY); gl.uniform2f(u.uShift, SHX, SHY); gl.uniform3fv(u.uAmb, AMB);
        gl.uniform3fv(u.uSC, SC); gl.uniform3fv(u.uLC, LC); gl.uniform3fv(u.uFC, new Float32Array([].concat(...SYS.map((S) => S.fog)))); gl.uniform1fv(u.uGR, new Float32Array(SYS.map((S) => S.gR))); gl.uniform1fv(u.uLo, new Float32Array(SYS.map(loin))); gl.uniform1i(u.uSt, QL > 1 ? 24 : (QL ? 13 : 9)); gl.uniform1f(u.uT, T); gl.uniform1f(u.uFade, fade);
        const SP = new Float32Array(48); let n = 0; items.forEach((o) => { if (o.kind !== 'gate' && n < 12 && pxR(o) > 1) { SP.set([o.C[0], o.C[1], o.C[2], o.kind === 'sun' ? -o.R : o.R], n * 4); n++; } }); gl.uniform4fv(u.uSph, SP); gl.uniform1i(u.uNS, n);
        gl.drawArrays(gl.TRIANGLES, 0, 3);
        gl.bindFramebuffer(gl.FRAMEBUFFER, cible); gl.viewport(0, 0, cv.width, cv.height); gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA); gl.useProgram(P_VM.p); gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, RT.vo.t); gl.uniform1i(P_VM.u.uS, 0); gl.uniform2f(P_VM.u.uTx, 1 / RT.vo.w, 1 / RT.vo.h); gl.drawArrays(gl.TRIANGLES, 0, 3);
        gl.enable(gl.DEPTH_TEST); gl.bindVertexArray(vQd); }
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
          const da = Math.min(i, N - i) / N * 6.2832 * p.a, gp = Math.max(0, Math.min(1, (da / p.R - 1.25) / 2.2)), tr = Math.exp(-i / N * 9) * 0.50; const b = (base * 0.85 + tr) * fk * uiA * gp; cols.push([c[0] * b, c[1] * b, c[2] * b]); }
        poly(pts, cols, null, act ? 0.9 : 0.6, 6); });
      if (nL) { gl.useProgram(P_LN.p); gl.uniform1f(P_LN.u.uFade, fade); gl.bindVertexArray(vLn); gl.bindBuffer(gl.ARRAY_BUFFER, lnBuf); gl.bufferSubData(gl.ARRAY_BUFFER, 0, LB, 0, nL * 10); gl.drawArrays(gl.TRIANGLES, 0, nL); }
      gl.bindVertexArray(vQd);
      items.forEach((it) => {
        if (it.kind === 'pla') { if (!P_PLA.ok || !it.p.M || !it.p.M.ok || !visible(it, 1.6) || pxR(it) < 0.6) return; const p = it.p; gl.useProgram(P_PLA.p); imp(P_PLA, it, cover(it, 1 + p.ah, 1.7), 1); const u = P_PLA.u; plaU(u, it);
          gl.uniform3fv(u.uL, p.sys.c); gl.uniform3fv(u.uAtm, p.atmo); gl.uniform1f(u.uAtk, p.atk * (1 - 0.9 * loin(p.sys))); gl.drawArrays(gl.TRIANGLES, 0, 6); }
        else if (it.kind === 'sun') { if (!visible(it, 6 * it.S.cor) || pxR(it) < 0.3) return; gl.useProgram(P_SUN.p); imp(P_SUN, it, cover(it, 5.6 * it.S.cor, 6.5 * it.S.cor), 1); gl.uniform3fv(P_SUN.u.uK1, it.S.k1); gl.uniform3fv(P_SUN.u.uK2, it.S.k2); gl.uniform1f(P_SUN.u.uSd, it.S.i * 7.3); gl.uniform1f(P_SUN.u.uCor, it.S.cor); gl.uniform1f(P_SUN.u.uStr, it.S.str); gl.uniform1i(P_SUN.u.uOct, 4); gl.drawArrays(gl.TRIANGLES, 0, 6); }
        else if (it.kind === 'gate') { if (!visible(it, 2) || pxR(it) < 0.8) return; const gr = gE(it); if (gr < 0.02) return; const g = it.g; gl.useProgram(P_HA.p); const u = P_HA.u; const z = g.u, x = cross([0, 1, 0], z);
          gl.uniformMatrix4fv(u.uVP, false, cam.VP); gl.uniform3fv(u.uC, g.pos); gl.uniform3fv(u.uBx, x); gl.uniform3fv(u.uBy, [0, 1, 0]); gl.uniform1f(u.uS, 15 * 1.6 * gr); gl.uniform3fv(u.uGc, g.S.gc); gl.uniform1f(u.uT, T); gl.uniform1f(u.uFade, fade * (1 - 0.9 * loin(g.S)));
          gl.uniform1f(u.uSel, view.sel === g.id || view.hov === g.id ? 1 : 0); gl.drawArrays(gl.TRIANGLES, 0, 6); }
      });
      // éclat des étoiles et trait d'objectif, caché quand une planète passe devant
      gl.disable(gl.DEPTH_TEST); gl.useProgram(P_SP.p); gl.uniform2f(P_SP.u.uV, W * scale, HH * scale);
      const spr = (kk, c, sx, sy, a, col) => { gl.uniform1i(P_SP.u.uK2, kk); gl.uniform2f(P_SP.u.uC, c.x * scale, c.y * scale); gl.uniform2f(P_SP.u.uS, sx * scale, sy * scale); gl.uniform1f(P_SP.u.uA, a); gl.uniform3f(P_SP.u.uCo, col[0] * fade, col[1] * fade, col[2] * fade); gl.drawArrays(gl.TRIANGLES, 0, 6); };
      items.forEach((it) => { if (it.kind !== 'sun' || !it.q.ok) return; const q = it.q, rs = Math.max(3, it.R * q.k); let occ = 1;
        items.forEach((o) => { if (o.kind !== 'pla' || !o.q.ok || o.z > it.z) return; const r = o.R * o.q.k, d = Math.hypot(o.q.x - q.x, o.q.y - q.y); occ *= Math.max(0, Math.min(1, (d - r * 0.85) / Math.max(1, r * 0.3))); });
        if (occ < 0.01) return; const S = it.S, gk = Math.min(1, 40 / Math.max(rs, 1)), nb = Math.pow(1 - Math.max(0, Math.min(1, (rs - 50) / 170)), 2);
        spr(0, q, Math.min(900, rs * 9), Math.min(900, rs * 9), 0, S.k2.map((v) => v * 0.13 * occ));
        spr(1, q, Math.min(W * 0.42, Math.max(90, rs * 13)), Math.max(5, Math.min(22, rs * 0.34)), 0, S.k2.map((v, i) => (v * 0.6 + S.k1[i] * 0.4) * 0.17 * occ * nb * (0.6 + 0.4 * gk))); });
      // résolution des quatre points par pixel
      if (RT.ms) { gl.bindFramebuffer(gl.READ_FRAMEBUFFER, RT.ms.f); gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, RT.sc.f); gl.blitFramebuffer(0, 0, cv.width, cv.height, 0, 0, cv.width, cv.height, gl.COLOR_BUFFER_BIT, gl.NEAREST); gl.invalidateFramebuffer(gl.READ_FRAMEBUFFER, [gl.COLOR_ATTACHMENT0, gl.DEPTH_ATTACHMENT]); }
      // éclat (moteur Galaxie) : seuil 1, puis courbe douce
      gl.disable(gl.BLEND); gl.bindVertexArray(vBg); gl.useProgram(P_DN.p);
      let src = RT.sc;
      RT.lv.forEach((Lv, i) => { gl.bindFramebuffer(gl.FRAMEBUFFER, Lv.f); gl.viewport(0, 0, Lv.w, Lv.h); gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, src.t); gl.uniform1i(P_DN.u.uS, 0);
        gl.uniform2f(P_DN.u.uTx, 1 / src.w, 1 / src.h); gl.uniform1f(P_DN.u.uThr, i === 0 ? 1.0 : 0); gl.drawArrays(gl.TRIANGLES, 0, 3); src = Lv; });
      let rayI = 0; { const it = items.find((x) => x.kind === 'sun' && x.S === foc), q = it.q, rs = it.R * q.k; gl.bindFramebuffer(gl.FRAMEBUFFER, RT.ry.f); gl.viewport(0, 0, RT.ry.w, RT.ry.h); gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT);
        if (QL > 0 && q.ok && q.x > -W * 0.6 && q.x < W * 1.6 && q.y > -HH * 0.6 && q.y < HH * 1.6) { const bord = Math.max(0, -q.x / W, q.x / W - 1, -q.y / HH, q.y / HH - 1); rayI = Math.max(0, 1 - bord / 0.6) * Math.max(0, Math.min(1, rs / 14)) * (1 - Math.max(0, Math.min(0.85, (rs - 150) / 300)));
          gl.useProgram(P_RY.p); gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, RT.lv[1].t); gl.uniform1i(P_RY.u.uS, 0); gl.uniform2f(P_RY.u.uP, q.x / W, 1 - q.y / HH); gl.uniform1f(P_RY.u.uK, rayI); gl.drawArrays(gl.TRIANGLES, 0, 3); } }
      gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE); gl.useProgram(P_UP.p);
      for (let i = RT.lv.length - 1; i > 0; i--) { const S2 = RT.lv[i], D2 = RT.lv[i - 1]; gl.bindFramebuffer(gl.FRAMEBUFFER, D2.f); gl.viewport(0, 0, D2.w, D2.h);
        gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, S2.t); gl.uniform1i(P_UP.u.uS, 0); gl.uniform2f(P_UP.u.uTx, 1 / S2.w, 1 / S2.h); gl.drawArrays(gl.TRIANGLES, 0, 3); }
      gl.disable(gl.BLEND); gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.viewport(0, 0, cv.width, cv.height); gl.useProgram(P_CO.p);
      gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, RT.sc.t); gl.uniform1i(P_CO.u.uS, 0);
      gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, RT.lv[0].t); gl.uniform1i(P_CO.u.uB, 1); gl.uniform1f(P_CO.u.uBI, 0.5); gl.activeTexture(gl.TEXTURE2); gl.bindTexture(gl.TEXTURE_2D, RT.ry.t); gl.uniform1i(P_CO.u.uRy, 2); gl.uniform1f(P_CO.u.uRI, 0.32); gl.uniform1f(P_CO.u.uGn, still ? 0.37 : (now * 0.024 % 1)); gl.activeTexture(gl.TEXTURE0);
      { const g = [0, 0, 0], lf = [0, 0, 0]; gradeW.forEach((w, i) => { for (let j = 0; j < 3; j++) { g[j] += GRADE[i][0][j] * w; lf[j] += GRADE[i][1][j] * w; } });
        gl.uniform3fv(P_CO.u.uGrade, g); gl.uniform3fv(P_CO.u.uLift, lf); gl.uniform1f(P_CO.u.uWash, wash); }
      gl.uniform1f(P_CO.u.uBlur, blur); gl.uniform2f(P_CO.u.uBC, blurC[0], blurC[1]); gl.uniform1f(P_CO.u.uDive, dive); gl.uniform1f(P_CO.u.uDT, diveT); gl.uniform1f(P_CO.u.uAsp, W / HH);
      { const a = divePla ? divePla.atmo : [1, 1, 1]; gl.uniform3f(P_CO.u.uDC, a[0] * 0.8 + 0.15, a[1] * 0.8 + 0.15, a[2] * 0.8 + 0.15); } gl.uniform1i(P_CO.u.uOct, 4);
      gl.drawArrays(gl.TRIANGLES, 0, 3);

      // ---------- repères du jeu : coins, nom et statut des planètes, cercle de la planète choisie, fiche qui la suit ----------
      const ui = uiA.toFixed(3);
      let ss = null;
      PL.forEach((p) => { const it = items.find((x) => x.p === p), L = LB_[p.id]; if (!L.box) return; const q = it.q;
        const r = Math.max(3, p.R * q.k), sel = view.sel === p.id, show = q.ok && (p.sys.id === view.focus || r > 24) && q.x > -60 && q.x < W + 60 && q.y > -60 && q.y < HH + 60;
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
        selC.setAttribute('cx', ss.x.toFixed(1)); selC.setAttribute('cy', ss.y.toFixed(1)); selC.setAttribute('r', (ss.r + 12).toFixed(1)); selC.setAttribute('stroke', ss.c); selC.style.strokeDashoffset = String(-(now / 40) % 100); const pres = Math.max(0, Math.min(1, (0.27 - ss.r / HH) / 0.09)), uiC = (uiA * pres).toFixed(3); selC.style.opacity = uiC;
        let d = ''; for (let i = 0; i < 4; i++) { const an = i * Math.PI / 2 + now / 3000; d += 'M' + (ss.x + Math.cos(an) * (ss.r + 16)).toFixed(1) + ' ' + (ss.y + Math.sin(an) * (ss.r + 16)).toFixed(1) + 'L' + (ss.x + Math.cos(an) * (ss.r + 23)).toFixed(1) + ' ' + (ss.y + Math.sin(an) * (ss.r + 23)).toFixed(1); }
        selT.setAttribute('d', d); selT.style.opacity = uiC;
        const cw = 250, ch = cardH, x0 = MOB ? 12 : 176, maxX = W - cw - (MOB ? 12 : 28), y0 = MOB ? 104 : 168;
        let x = ss.x + ss.r + 34, y = ss.y + ss.r + 10; if (x > maxX) x = ss.x - ss.r - 34 - cw; x = Math.max(x0, Math.min(maxX, x)); y = Math.max(y0, Math.min(HH - ch - (MOB ? 16 : 96), y)); if (MOB) { x = 12; y = 104; }
        card.style.transform = 'translate(' + Math.round(x) + 'px,' + Math.round(y) + 'px)'; card.style.opacity = ui;
        const ax = x < ss.x ? x + cw : x, ay = y + 16, sx = ss.x + (ax > ss.x ? 1 : -1) * (ss.r + 12) * 0.75, sy = ss.y + (ss.r + 12) * 0.66;
        lead.setAttribute('d', 'M' + sx.toFixed(1) + ' ' + sy.toFixed(1) + 'L' + ax.toFixed(1) + ' ' + ay.toFixed(1)); lead.style.opacity = ui; leadD.setAttribute('x', (ax - 2).toFixed(1)); leadD.setAttribute('y', (ay - 2).toFixed(1)); leadD.style.opacity = ui;
      } else { selC.style.opacity = '0'; selT.style.opacity = '0'; lead.style.opacity = '0'; leadD.style.opacity = '0'; if (view.sel && !ss) card.style.opacity = '0'; }
      // dans le jeu (D816) : ce qu'il dessine par-dessus (les flottes en saut, D600), avec la même caméra
      if (vig) { const v = dive > 0 ? Math.max(0, 1 - Math.max(0, dive - 0.5) / 0.25) : 1; if (vig._v !== v) { vig._v = v; vig.style.opacity = String(v); } }
      if (entrer) { entrer = false; percer(); passThru = true; if (cGo) cGo.click(); if (self.dead) return; }
      if (partir) { partir = false; donner('galaxie'); sendGal(); passGal = true; if (galA) galA.click(); if (self.dead) return; }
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
    // CH : préparation seule, d'avance, sur une toile hors de la page (lib/espace/chauffe.ts, D757) ; sinon la vraie vue
    const CH = self.chauffe || null, root = CH ? CH.racine : document.getElementById('gx-root'), cv = CH ? CH.toile : document.getElementById('gx-cv');
    const gl = cv.getContext('webgl2', { antialias: false, alpha: false, premultipliedAlpha: true, powerPreference: 'high-performance' });
    if (!gl) throw new Error('WebGL2 indisponible sur ce navigateur.');
    const W = +root.dataset.w || 1920, HH = +root.dataset.h || 1080, MOB = root.dataset.mob === '1'; let scale = Math.max(1, Math.min(window.devicePixelRatio || 1, 1.5, Math.sqrt(3.3e6 / (W * HH))));
    const setSize = () => { cv.width = Math.round(W * scale); cv.height = Math.round(HH * scale); };
    setSize();
    const RM = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    // appareil très limité : annoncé (peu de mémoire ou de cœurs) ou constaté (images trop lentes au démarrage)
    let LOW = (navigator.deviceMemory && navigator.deviceMemory <= 2) || (navigator.hardwareConcurrency && navigator.hardwareConcurrency <= 2) || /bas/.test(location.hash || '');
    if (LOW) { scale = 0.75; setSize(); }
    // qualité : 2 haute, 1 moyenne (téléphone, puce graphique intégrée, ou images trop lentes), 0 basse (LOW)
    let QL = 2, NOM = ''; { const e = gl.getExtension('WEBGL_debug_renderer_info'), nom = NOM = String(gl.getParameter(e ? e.UNMASKED_RENDERER_WEBGL : gl.RENDERER) || '');
      const m = /qualite=([012])/.exec(location.hash || ''); if (m) { QL = +m[1]; if (!QL) LOW = true; } else if (LOW) QL = 0; else if (MOB || /Intel|UHD|Iris|Mali|Adreno|PowerVR|SwiftShader|llvmpipe|Microsoft Basic/i.test(nom) && !/Arc/.test(nom)) QL = 1; }
    if (QL === 1) { scale = Math.min(scale, 1); setSize(); }
    window.__gxQualite = () => QL;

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
precision highp sampler3D;
uniform vec3 uE,uF,uR,uU,uPA,uPB,uPC,uPD;uniform vec2 uTan,uShift;uniform float uFade,uK;uniform samplerCube uSky;uniform sampler3D uN3;uniform vec3 uLn[13];uniform vec4 uSat[2];
// galaxies voisines : deux spirales vues de trois quarts, avec leur cœur chaud, leurs bras bleus et leurs bandes de poussière
vec3 sat(vec3 d,vec4 s,float f){float z=s.w;if(dot(d,s.xyz)<1.-z*z*4.5)return vec3(0);
 vec3 a=normalize(cross(s.xyz,vec3(sin(f),.55,cos(f)))),b=cross(s.xyz,a);vec2 h=vec2(dot(d,a),dot(d,b))/z;float inc=.30+.22*fract(f*.61);vec2 q=vec2(h.x,h.y/inc);
 vec4 n=texture(uN3,vec3(q*.55,f)),m=texture(uN3,vec3(q*1.9+n.rg*.3,f+.4));float r=length(q),an=atan(q.y,q.x)+(n.r-.5)*.8;
 float ph=2.*an-6.6*log(r+.16),ar=pow(.5+.5*cos(ph),2.2),po=pow(.5+.5*cos(ph+1.15),3.)*smoothstep(.10,.30,r)*(.45+.9*m.g);
 float di=exp(-r*1.75)*(1.-smoothstep(1.2,1.95,r)),gr=texture(uN3,vec3(q*7.5,f)).a;
 vec3 c=vec3(1.,.84,.66)*(exp(-dot(h*vec2(1.,1.7),h*vec2(1.,1.5))*230.)*1.15+exp(-r*7.5)*.42)+mix(vec3(1.,.86,.74),vec3(.46,.62,1.),smoothstep(.10,.55,r))*di*(.13+1.35*ar*(.35+1.2*m.a*m.a)*(.45+1.1*gr));
 c+=vec3(1.,.34,.50)*di*ar*smoothstep(.62,.80,m.b)*.8;return c*exp(-po*vec3(.7,1.,1.35)*1.25*smoothstep(1.4,.5,r))*.62;}
// galaxies lointaines : quelques spirales minuscules, inclinées au hasard, voilées par la poussière
vec3 loin(vec3 d){vec3 c=vec3(0);for(int i=0;i<13;i++){vec3 g=uLn[i];if(dot(d,g)<.9985)continue;float f=float(i);
  vec3 a=normalize(cross(g,vec3(sin(f*7.1),cos(f*3.7),.3))),b=cross(g,a);vec2 q=vec2(dot(d,a),dot(d,b));float sz=.007+.012*fract(f*.377+.2);q.y/=.28+.62*fract(f*.731);float r=length(q)/sz;if(r>3.)continue;
  float an=atan(q.y,q.x),ar=.5+.5*cos(2.*an-log(r+.12)*4.6);c+=(vec3(1.,.82,.62)*exp(-r*r*14.)*1.1+mix(vec3(.62,.72,1.),vec3(1.,.86,.72),fract(f*.53))*exp(-r*2.6)*(.22+.85*ar*ar))*(.16+.22*fract(f*.917));}
 return c*.75;}
void main(){vec2 n=vN-uShift;vec3 d=normalize(uF+uR*n.x*uTan.x+uU*n.y*uTan.y);
 vec4 b1=texture(uN3,d*2.3),b2=texture(uN3,d*7.1+(b1.rgb-.5)*.22);
 vec4 s=texture(uSky,normalize(d+(b2.rgr-.5)*.004));s.rgb*=s.rgb*2.;s.r*=clamp(1.+(b2.r-.5)*.9,.6,1.4);
 vec3 T=vec3(pow(s.a,.72),s.a,pow(s.a,1.35));
 vec3 c=mix(uPA,uPD,smoothstep(.04,.80,s.r))*s.r+uPB*s.g+uPC*s.b;
 c+=loin(d)*T+(sat(d,uSat[0],1.7)+sat(d,uSat[1],4.1))*mix(.55,1.,s.a);
 // sous le disque, le ciel s'efface : la nébuleuse du fond ne se mêle pas aux bras
 if(d.y<0.){float r=length(uE.xz-d.xz*(uE.y/d.y));c*=mix(1.,mix(.16,1.,smoothstep(480.,840.,r)),smoothstep(120.,420.,uE.y));}
 o=vec4((vec3(.0035,.0048,.0105)+c*uK)*uFade,1.);}`;
    // directions des galaxies lointaines, préparées une fois
    const LOIN = new Float32Array(39); for (let i = 0; i < 13; i++) { const a = i * 2.399 + 5.12, y = -0.52 + 0.806 * ((i * 0.618 + 0.31) % 1), l = Math.hypot(1, y); LOIN.set([Math.sin(a) / l, y / l, Math.cos(a) / l], i * 3); }
    const VS_PLANE = `#version 300 es
in vec2 aP;uniform mat4 uVP;uniform float uY;out vec2 vP;
void main(){vP=aP;gl_Position=uVP*vec4(aP.x,uY,aP.y,1.);}`;
    const FS_PLANE = `#version 300 es
precision highp float;in vec2 vP;out vec4 o;
uniform float uT,uScan,uMode,uRM,uFade,uHolo;uniform vec2 uH;uniform ivec2 uHov;
uniform sampler2D uMask,uLab,uSec,uGal;uniform highp sampler3D uN3;uniform vec3 uCol[13];uniform float uFA[13];uniform float uLA[4],uLR[4];uniform vec3 uLC[4];
uniform float uRB[9];uniform float uNS[8];uniform float uOFF[8];uniform float uLod;
${NOISE}
float aa(float d,float w,float px){return 1.-smoothstep(w*.5,w*.5+px,d);}
float hatch(float q,float sp,float w,float px){float d=abs(q-sp*floor(q/sp+.5));return aa(d,w,px)*smoothstep(sp*.5,sp*.2,px);}
int fAt(int rj,float t){if(rj<1||rj>7)return 0;float n=uNS[rj];float f=(t+1.5707963)/(6.2831853/n)-uOFF[rj];int id=int(mod(floor(f),n)+.5)%int(n);return int(texelFetch(uSec,ivec2(id,rj),0).r*255.+.5);}
// étoiles nettes du disque : une par case au plus, de taille constante à l'écran ; serrées dans les bras, dorées vers le cœur
vec3 astres(vec2 p,float s,float px,float de,float bl){vec2 c=floor(p/s),f=p-(c+.5)*s;float h=h21(c+.5);if(h>de)return vec3(0);vec2 w=vec2(h21(c+17.5),h21(c+41.5));float w0=s*.050,wi=max(px*.62,w0),d=length(f-(w-.5)*s*.66);
 float b=w0/wi;b*=b;return mix(vec3(1.,.66,.40),mix(vec3(1.,.93,.84),vec3(.55,.72,1.),bl),smoothstep(.10,.62,w.x*.6+bl*.62))*exp(-d*d/(wi*wi))*b*(.16+2.5*pow(w.y,9.))*smoothstep(s*.50,s*.20,px);}
// puissances : l'Empire et ses peuples, l'Essaim, les Purificateurs, Hélia ; le reste n'a pas de frontière
int grp(int f){return f==0?-1:(f<=3?1:(f==8||f==9||f==12?f:0));}
void main(){
 float r=length(vP),th=atan(vP.y,vP.x);float px=length(fwidth(vP))*.75;
 vec2 uv=vP/1600.+.5;float m=texture(uMask,uv).r*(1.-smoothstep(780.,815.,r));
 float dH=distance(vP,uH);float rev=1.-smoothstep(uScan-90.,uScan,dH);
 int ri=0;for(int i=1;i<9;i++){if(r>=uRB[i])ri=i;}
 vec3 hol=vec3(0),top=vec3(0);float som=0.;
 if(ri>=1&&ri<=7){
  float nS=uNS[ri],wA=6.2831853/nS;float f=(th+1.5707963)/wA-uOFF[ri];float fi=floor(f);int n_=int(nS);int idx=int(mod(fi,nS)+.5)%n_;float fr=f-fi;
  vec4 sc=texelFetch(uSec,ivec2(idx,ri),0);int fid=int(sc.r*255.+.5);int und=int(sc.g*255.+.5);vec3 c=uCol[fid];
  // distance aux quatre bords du secteur, et à la frontière de la puissance qui le tient
  float dl=fr*wA*r,dr=(1.-fr)*wA*r,di=r-uRB[ri],de=uRB[ri+1]-r;float d=min(min(dl,dr),min(di,de));
  int g0=grp(fid);int ga_=grp(int(texelFetch(uSec,ivec2((idx-1+n_)%n_,ri),0).r*255.+.5)),gr_=grp(int(texelFetch(uSec,ivec2((idx+1)%n_,ri),0).r*255.+.5)),gi=grp(fAt(ri-1,th)),ge=grp(fAt(ri+1,th));
  float dF=1e3;bool guerre=false;
  if(ga_!=g0&&dl<dF){dF=dl;guerre=ga_>0;}if(gr_!=g0&&dr<dF){dF=dr;guerre=gr_>0;}if(gi!=g0&&gi>=0&&di<dF){dF=di;guerre=gi>0;}if(ge!=g0&&de<dF){dF=de;guerre=ge>0;}
  bool hov=(ivec2(idx,ri)==uHov);vec2 v=vP;
  float fin=smoothstep(3.2,.9,px); // les textures fines s'effacent au loin au lieu de scintiller
  if(fid!=11&&fid!=7){
   float ln=aa(d,max(px*.7,.35),px);
   if(g0>0){som=.13;
    float br=guerre?1.25:1.;
    hol+=c*(.034+.105*exp(-dF/34.)+.20*exp(-dF/8.)*br);
    hol+=mix(c,vec3(1.),.14)*aa(dF,max(px*1.4,1.),px)*.84*br;
    hol+=c*ln*.20;
   }else{hol+=vec3(.46,.55,.70)*ln*.13+c*.010;som=.12;}
   if(fid==12){som=mix(.13,.62,smoothstep(.10,.70,px));float pul=.5+.5*sin(uT*1.7);hol+=c*(.05+.05*pul)*exp(-dF/20.)*2.+vec3(.55,.92,1.)*aa(dF,max(px*1.7,1.2),px)*.9;}
   if(fid==8){float vn_=vn(v*.11+3.)*.6+vn(v*.31)*.4;hol+=c*.13*smoothstep(.10,.0,abs(vn_-.5))*fin;}
   if(fid==9){vec2 cg=floor(v/5.);float hh=h21(cg);hol+=vec3(1.,.82,.45)*step(.93,hh)*aa(length(fract(v/5.)-.5)*5.,.9,px)*.30*fin;}
   if(fid==2){hol+=vec3(.75,.86,1.)*.10*hatch(v.y,4.8,.7,px);}
   if(fid==3){float row=floor(v.y/8.);vec2 g2=vec2(v.x+mod(row,2.)*4.,v.y);vec2 ce=fract(g2/8.)-.5;hol+=vec3(.75,.86,1.)*.18*aa(length(ce)*8.,1.4,px)*fin;}
   if(fid==4){hol+=vec3(.86,.88,.91)*.045*max(hatch((v.x-v.y)*.7071,8.,.8,px),hatch((v.x+v.y)*.7071,8.,.8,px));}
   if(fid==5){float ds=step(.42,fract((v.x-v.y)*.7071/7.));hol+=vec3(.86,.88,.91)*.055*hatch((v.x+v.y)*.7071,7.,1.2,px)*ds;}
   if(fid==6){hol+=vec3(.86,.88,.91)*.04*max(hatch(v.x,8.,.8,px),hatch(v.y,8.,.8,px));vec2 ce=fract(v/16.)-.5;hol+=vec3(.9,.92,.96)*.08*aa(length(ce)*16.,2.4,px)*fin;}
  }else if(fid==7){
   float pul=.75+.25*sin(uT/1.8);float along=(d==dl||d==dr)?r:th*r;float pt=step(.55,fract(along/7.));
   top+=vec3(.78,.43,.92)*.24*aa(d,max(px*.7,.4),px)*mix(.5,pt,smoothstep(3.,1.,px))+vec3(.70,.28,.84)*.030*pul;
  }else top+=vec3(.72,.78,.94)*.085*aa(d,max(px*.7,.35),px);
  if(hov&&fid!=12){vec3 hc=mix(fid==11?vec3(.7,.78,.94):c,vec3(1.),.45);top+=hc*(.85*aa(d,max(px*1.6,1.),px)+.16*exp(-d/9.)+.05);}
  if(ri==1&&fid!=12){float cf=smoothstep(70.,132.,r);hol*=.12+.88*cf;top*=cf;}
 }
 hol*=uHolo*rev;top*=rev;som*=rev;
 // front du balayage (la carte s'allume depuis Hélia), puis les échos qui en partent
 float scanOn=1.-smoothstep(1250.,1500.,uScan);
 vec3 onde=vec3(.35,.85,1.)*exp(-abs(dH-uScan)/7.)*step(dH,uScan+40.)*scanOn*(r<660.?1.:.25)*.7;
 if(uRM<.5){for(int k=0;k<2;k++){float pp=fract(uT/4.2+float(k)*.5);float pr=pp*130.;onde+=vec3(.3,.85,1.)*exp(-abs(dH-pr)/1.1)*(1.-pp)*(1.-pp)*.26*rev;}}
 vec2 lb=texture(uLab,uv).rg;
 if(uMode>.5){
  vec3 lc=uLC[0];float best=1e9;for(int i=0;i<4;i++){float da=abs(atan(sin(th-uLA[i]),cos(th-uLA[i])));float sc_=da*uLR[i]+abs(r-uLR[i]);if(sc_<best){best=sc_;lc=uLC[i];}}
  o=vec4((top+onde+mix(lc,vec3(1.),.18)*.95*lb.r*rev)*uFade,clamp(lb.g*.55*rev+lb.r*.4*rev,0.,1.));return;}
 // ----- la galaxie : lumière des bras, nébuleuses, vieilles étoiles, tout vu à travers la poussière
 // de près (à l'arrivée), l'image cuite serait floue : du bruit la déchire en filaments et la nébuleuse se fait discrète
 float pr=smoothstep(.10,.80,px);vec2 q=vP;vec4 fl=vec4(1.);
 if(pr<1.){vec4 b1=texture(uN3,vec3(vP*.010,.31)),b2=texture(uN3,vec3(vP*.034+b1.xy*.35,.67)),b3=texture(uN3,vec3(vP*.12+b2.xy*.30,.13));
  q+=((b1.xy-.5)*13.+(b2.xy-.5)*7.+(b3.xy-.5)*2.6)*(1.-pr);float k=clamp((b1.b*.42+b2.b*.34+b3.b*.24-.36)*3.6,0.,1.);fl=mix(vec4(vec3(.05+.62*k*k),1.),vec4(1.),pr);fl.a=fl.r;}
 vec4 G=textureGrad(uGal,q/1640.+.5,dFdx(vP)/1640.,dFdy(vP)/1640.);G.rga*=G.rga*fl.rga;float tau=G.b*2.9;vec3 T=exp(-tau*vec3(.62,1.,1.55));
 vec3 ac=mix(vec3(1.,.82,.66),mix(vec3(.60,.70,1.),vec3(.26,.44,1.),smoothstep(180.,520.,r)),smoothstep(50.,230.,r));ac=mix(ac,vec3(.80,.88,1.),smoothstep(.45,.95,G.r)*.6);
 vec3 g=ac*G.r*2.15+vec3(1.,.24,.40)*G.g*1.9+vec3(1.,.70,.42)*G.a*.40;
 // la lumière des bras déborde sur leurs abords : un halo doux qui relie les amas
 vec4 Gs=textureLod(uGal,vP/1640.+.5,uLod);Gs*=Gs;vec3 ha=(mix(ac,vec3(.42,.56,1.),.35)*Gs.r*.44+vec3(1.,.26,.44)*Gs.g*1.3+vec3(1.,.66,.40)*Gs.a*.015)*pr;
 g=g*T+ha*mix(T,vec3(1.),.35)+vec3(.34,.17,.09)*(1.-T.g)*(exp(-r/150.)*.30+.010)*fl.r;
 {float bl=smoothstep(60.,300.,r)*clamp(.25+G.r*2.2,0.,1.),de=clamp(.05+G.r*1.05+G.a*.55,0.,.85)*pr*(1.-smoothstep(560.,770.,r));g+=(astres(vP,2.7,px,de,bl)*2.6+astres(vP*mat2(.8,.6,-.6,.8)+31.,5.3,px,de*.85,bl)*3.4+astres(vP*mat2(.28,.96,-.96,.28)+77.,14.,px,de*.45,bl)*3.0)*(.25+.75*T);}
 g*=1.-.45*m;
 vec3 col=g*(1.-som)+hol;
 o=vec4(col*uFade,clamp((1.-T.g)*.75*(1.-smoothstep(560.,740.,r)),0.,1.));}`;
    const VS_PTS = `#version 300 es
in vec4 aP;in vec4 aC;uniform mat4 uVP;uniform float uPx,uT,uFade,uRM;uniform sampler2D uMask,uGal;out vec3 vC;out float vS;
void main(){vec4 c=uVP*vec4(aP.xyz,1.);gl_Position=c;float s=aP.w*uPx/max(c.w,1.);
 float m=textureLod(uMask,aP.xz/1600.+.5,1.).r;vec4 G=textureLod(uGal,aP.xz/1640.+.5,1.);float tw=uRM>.5?1.:.86+.14*sin(uT*(.6+aC.a*2.2)+aC.a*90.);
 float a=(1.-.80*m)*tw*uFade*mix(.6,2.1,G.r)*exp(-G.b*mix(2.2,.6,step(4.,aP.y)));
 float sz=max(s,1.7);a*=min(1.,(s*s)/(1.7*1.7));a*=smoothstep(4.,40.,c.w);float mx=min(sz,11.);vS=mx;vC=aC.rgb*a*min(1.,(11.*11.)/(sz*sz)+.35);gl_PointSize=mx;}`;
    const FS_PTS = `#version 300 es
precision mediump float;in vec3 vC;in float vS;out vec4 o;
void main(){vec2 p=gl_PointCoord*2.-1.;float d=dot(p,p);float a=vS<2.6?exp(-d*2.2):exp(-d*7.)+.20*exp(-d*1.7);o=vec4(vC*a*max(0.,1.-d),0.);}`;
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

    // calculs d'abord, programmes ensuite : une fois la compilation lancée, elle prend tous les cœurs (D757)
    // étoiles : mêmes bras que l'ancienne carte (th = s × 5,2 + bras × π, rayon = 25 + s × 500)
    // tirées dans leur propre petite fonction, que le navigateur accélère tout de suite, et gardées d'une visite à l'autre (D757)
    const semis = () => {
    let sd = 4242; const rnd = () => { sd = (sd * 16807) % 2147483647; return sd / 2147483647; }; const gs = () => (rnd() + rnd() + rnd() - 1.5) / 1.5;
    const KS = QL > 1 ? 1 : 0.55, L8 = [], TC = [[0.60, 0.73, 1], [0.76, 0.85, 1], [1, 0.96, 0.92], [1, 0.86, 0.68], [1, 0.70, 0.48]];
    const add = (x, y, z, s, c, I) => { L8.push(x, y, z, s, c[0] * I, c[1] * I, c[2] * I, rnd()); };
    // éclat en loi de puissance : une foule de faibles, quelques-unes qui percent
    const ecl = (k, mx) => Math.min(mx, k * Math.pow(Math.max(rnd(), 1e-5), -0.55));
    // amas des bras : jeunes, bleus, serrés ; puis le semis des bras, les vieilles étoiles du disque, le cœur, les géantes, le halo
    for (let i = 0; i < 520 * KS; i++) { const s = Math.pow(rnd(), 0.78), th = s * 5.2 + (i % 2) * Math.PI + gs() * 0.26, rad = 45 + s * 520, cx = Math.cos(th) * rad, cz = Math.sin(th) * rad, R = 2.5 + rnd() * rnd() * 17, n = Math.round((14 + rnd() * rnd() * 110) * KS + 4), y0 = gs() * 4, chaud = rnd() > 0.82;
      for (let j = 0; j < n; j++) { const a = rnd() * 6.2832, u = R * Math.pow(rnd(), 0.75); add(cx + Math.cos(a) * u, y0 + gs() * R * 0.4, cz + Math.sin(a) * u, 1.1 + rnd() * 0.7, TC[chaud ? 3 : (rnd() > 0.8 ? 2 : (rnd() > 0.5 ? 1 : 0))], ecl(0.16, 1.7)); } }
    for (let i = 0; i < 24000 * KS; i++) { const s = Math.pow(rnd(), 0.72), rad = 25 + s * 560, th = s * 5.4 + (i % 2) * Math.PI + gs() * 0.62, sc = 12 + rad * 0.07; add(Math.cos(th) * rad + gs() * sc, gs() * (3 + 8 * (1 - rad / 650)), Math.sin(th) * rad + gs() * sc, 1.2, TC[Math.floor(rnd() * 4)], ecl(0.085, 1.1)); }
    for (let i = 0; i < 16000 * KS; i++) { const th = rnd() * 6.2832, rad = Math.min(740, -Math.log(1 - rnd() * 0.985) * 175); add(Math.cos(th) * rad, gs() * 11, Math.sin(th) * rad, 1.1, TC[2 + Math.floor(rnd() * 3)], ecl(0.075, 0.9)); }
    for (let i = 0; i < 6000 * KS; i++) { const R = Math.pow(rnd(), 1.7) * 85, th = rnd() * 6.2832, ph = Math.acos(2 * rnd() - 1); add(Math.cos(th) * Math.sin(ph) * R, Math.cos(ph) * R * 0.55, Math.sin(th) * Math.sin(ph) * R, 1.1, TC[2 + Math.floor(rnd() * 3)], ecl(0.10, 0.9)); }
    for (let i = 0; i < 230; i++) { const s = Math.pow(rnd(), 0.8), th = s * 5.2 + (i % 2) * Math.PI + gs() * 0.3, rad = 60 + s * 500; add(Math.cos(th) * rad + gs() * 8, gs() * 5, Math.sin(th) * rad + gs() * 8, 3 + rnd() * rnd() * 5, TC[rnd() < 0.3 ? 4 : (rnd() < 0.5 ? 0 : 1)], 0.75 + rnd() * 0.75); }
    for (let i = 0; i < 1500 * KS; i++) { const th = rnd() * 6.2832, rad = 60 + rnd() * 700; add(Math.cos(th) * rad, gs() * 200, Math.sin(th) * rad, 1.4, TC[Math.floor(rnd() * 4)], 0.12 + rnd() * 0.4); }
    const pts = new Float32Array(L8), nPts = pts.length / 8;
    // étoiles à l'infini, derrière tout
    const NSK = Math.round(30000 * KS), sk = new Float32Array(NSK * 8);
    for (let i = 0; i < NSK; i++) { const z = 2 * rnd() - 1, a = rnd() * 6.2832, s = Math.sqrt(1 - z * z), c = TC[Math.min(4, Math.floor(rnd() * 5))]; sk.set([Math.cos(a) * s, z, Math.sin(a) * s, Math.min(9, 0.60 * Math.pow(Math.max(rnd(), 1e-5), -0.52)), c[0], c[1], c[2], rnd()], i * 8); }
      return { QL, pts, nPts, sk, NSK }; };
    const MOT = self.constructor, { pts, nPts, sk, NSK } = MOT.SEMIS && MOT.SEMIS.QL === QL ? MOT.SEMIS : (MOT.SEMIS = semis());
    mk('calculs'); if (CH && (CH.refus = !!(LOW || /SwiftShader|llvmpipe|Microsoft Basic/i.test(NOM)), CH.refus || CH.etape === 'calculs')) return;
    const HF = !!gl.getExtension('EXT_color_buffer_float'), aniso = gl.getExtension('EXT_texture_filter_anisotropic'), ANI = aniso ? gl.getParameter(aniso.MAX_TEXTURE_MAX_ANISOTROPY_EXT) : 1; // demandé avant les programmes : après, chaque question attend tout ce qui est en file (D757)
    const KPC = gl.getExtension('KHR_parallel_shader_compile'), PROGS = [];
    const shd = (t, s) => { const o = gl.createShader(t); gl.shaderSource(o, s); gl.compileShader(o); return o; };
    // en préparation seule, chaque programme attend son tour dans une file au lieu d'être demandé tout de suite
    const prog = (vs, fs) => (CH ? (CH.file.push(() => lier(vs, fs)), { u: {} }) : lier(vs, fs));
    const lier = (vs, fs) => {
      const p = gl.createProgram(), a = shd(gl.VERTEX_SHADER, vs), b = shd(gl.FRAGMENT_SHADER, fs); gl.attachShader(p, a); gl.attachShader(p, b);
      gl.bindAttribLocation(p, 0, 'aP'); gl.bindAttribLocation(p, 0, 'aQ'); gl.bindAttribLocation(p, 1, 'aC'); gl.linkProgram(p);
      const o = { p, u: {}, a, b }; PROGS.push(o); return o;
    };
    // la liaison n'est vérifiée qu'une fois les shaders prêts : la page n'attend pas le pilote graphique
    const progsReady = () => !KPC || PROGS.every((o) => gl.getProgramParameter(o.p, KPC.COMPLETION_STATUS_KHR));
    // le ciel (unité 4), le bruit en volume (5) et la galaxie cuite (6) gardent toujours la même place
    const progsFinish = () => PROGS.forEach((o) => {
      if (!gl.getProgramParameter(o.p, gl.LINK_STATUS)) throw new Error(gl.getShaderInfoLog(o.a) || gl.getShaderInfoLog(o.b) || gl.getProgramInfoLog(o.p));
      const n = gl.getProgramParameter(o.p, gl.ACTIVE_UNIFORMS); for (let i = 0; i < n; i++) { const a = gl.getActiveUniform(o.p, i); o.u[a.name.replace('[0]', '')] = gl.getUniformLocation(o.p, a.name); }
      gl.useProgram(o.p); if (o.u.uSky) gl.uniform1i(o.u.uSky, 4); if (o.u.uN3) gl.uniform1i(o.u.uN3, 5); if (o.u.uGal) gl.uniform1i(o.u.uGal, 6); if (o.u.uN8) gl.uniform1i(o.u.uN8, 8); if (o.u.uN27) gl.uniform1i(o.u.uN27, 27); for (const k in o.u) if (/^uQ\d+$/.test(k)) gl.uniform1i(o.u[k], +k.slice(2));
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
    const NOISE3 = `
// bornes en variables (8 et 27) : le compilateur ne déroule pas ces boucles, les programmes se préparent trois fois plus vite
uniform int uOct,uN8,uN27,uQ5,uQ6;
float h21(vec2 p){p=fract(p*vec2(123.34,456.21));p+=dot(p,p+45.32);return fract(p.x*p.y);}
float vn(vec2 p){vec2 i=floor(p),f=fract(p);vec2 u=f*f*(3.-2.*f);return mix(mix(h21(i),h21(i+vec2(1,0)),u.x),mix(h21(i+vec2(0,1)),h21(i+vec2(1,1)),u.x),u.y);}
float fbm(vec2 p){float a=.5,s=0.;for(int i=0;i<uQ5;i++){s+=a*vn(p);p=mat2(1.6,1.2,-1.2,1.6)*p+vec2(17.1,9.2);a*=.5;}return s/.97;}
mat2 rot(float a){float c=cos(a),s=sin(a);return mat2(c,s,-s,c);}
float h31(vec3 p){p=fract(p*.1031);p+=dot(p,p.zyx+31.32);return fract((p.x+p.y)*p.z);}
float vn3(vec3 p){vec3 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);
 return mix(mix(mix(h31(i),h31(i+vec3(1,0,0)),f.x),mix(h31(i+vec3(0,1,0)),h31(i+vec3(1,1,0)),f.x),f.y),
            mix(mix(h31(i+vec3(0,0,1)),h31(i+vec3(1,0,1)),f.x),mix(h31(i+vec3(0,1,1)),h31(i+vec3(1,1,1)),f.x),f.y),f.z);}
float fbm3(vec3 p){int oc=uOct>0?uOct:5;float a=.5,s=0.,n=0.;for(int i=0;i<uQ6;i++){if(i>=oc)break;s+=a*vn3(p);n+=a;p=p*2.03+vec3(5.3,1.7,9.1);a*=.5;}return s/n;}
vec3 vor3(vec3 p){vec3 i=floor(p),f=fract(p);float d1=8.,d2=8.,hh=0.;
 for(int k=0;k<uN27;k++){vec3 g=vec3(k%3,(k/3)%3,k/9)-1.;vec3 c=i+g;vec3 r=g+vec3(h31(c),h31(c+7.1),h31(c+13.7))-f;float d=dot(r,r);
  if(d<d1){d2=d1;d1=d;hh=h31(c+3.3);}else if(d<d2){d2=d;}}
 return vec3(sqrt(d1),sqrt(d2),hh);}
`;
    const NOISE2 = `
// bruit de gradient (sans les blocs du bruit de valeur), sa somme d'octaves (moyenne .5), ses crêtes, sa déformation
vec3 h33(vec3 p){p=fract(p*vec3(.1031,.1030,.0973));p+=dot(p,p.yxz+33.33);return fract((p.xxy+p.yxx)*p.zyx)*2.-1.;}
float gn(vec3 p){vec3 i=floor(p),f=fract(p),u=f*f*f*(f*(f*6.-15.)+10.);float s=0.;
 for(int c=0;c<uN8;c++){vec3 q=vec3(c&1,(c>>1)&1,c>>2);vec3 w=mix(1.-u,u,q);s+=w.x*w.y*w.z*dot(h33(i+q),f-q);}return s;}
float fg(vec3 p,int oc){float a=.5,s=0.;for(int i=0;i<oc;i++){s+=a*gn(p);p=p*2.03+vec3(5.3,1.7,9.1);a*=.5;}return .5+s*.95;}
float rg(vec3 p,int oc){float a=.5,s=0.,w=1.;for(int i=0;i<oc;i++){float n=max(1.-abs(gn(p))*1.9,0.);n*=n*w;w=clamp(n*1.8,0.,1.);s+=n*a;p=p*2.07+vec3(3.1,7.3,1.9);a*=.5;}return s;}
vec3 wp(vec3 p){return vec3(gn(p),gn(p+vec3(19.1,7.7,3.3)),gn(p+vec3(5.7,31.3,11.9)));}
`;
    const FS_SKB = `#version 300 es
precision highp float;precision highp sampler3D;in vec2 vN;out vec4 o;uniform int uFace,uOb,uNl,uNs,uNj;uniform float uSd,uEt,uRe,uCo;uniform sampler3D uN3;uniform vec4 uLu[12];
// le ciel, cuit une fois dans un cube : une nébuleuse en volume, éclairée de l'intérieur par des amas d'étoiles chaudes.
// poussière éclairée (r), gaz chaud des cavités (v), Voie lactée (b), transparence (a)
vec3 dirOf(vec2 p){if(uFace==0)return vec3(1.,-p.y,-p.x);if(uFace==1)return vec3(-1.,-p.y,p.x);if(uFace==2)return vec3(p.x,1.,p.y);
 if(uFace==3)return vec3(p.x,-1.,-p.y);if(uFace==4)return vec3(p.x,-p.y,1.);return vec3(-p.x,-p.y,-1.);}
float hs(vec2 p){vec3 q=fract(vec3(p.xyx)*.1031);q+=dot(q,q.yzx+33.33);return fract((q.x+q.y)*q.z);}
vec4 tx(vec3 p){return textureLod(uN3,p,0.);}
// lecture lissée : sans elle, les grandes masses montrent les facettes de la petite texture
vec4 tl(vec3 p){vec3 x=p*64.-.5,i=floor(x),f=x-i;f=f*f*f*(f*(f*6.-15.)+10.);return textureLod(uN3,(i+f+.5)/64.,0.);}
// densité : grandes masses près du plan de la Voie lactée, creusées autour des amas (la cavité s'ouvre vers nous), rongées en piliers
const vec3 AX=vec3(.284,.947,.151);
// le bruit est tourné de travers, à deux angles différents : sinon les grandes masses ont des bords droits, en boîte
const mat3 MR=mat3(0.,.80,.60,-.80,.36,-.48,-.60,-.48,.64),MS=mat3(.36,.48,-.80,-.80,.60,0.,.48,.64,.60);
float dn(vec3 p,int fin){float R=length(p);vec4 a=tl(MR*p*.23+uSd);vec3 w=a.rgb-.5;vec3 m=(p*uEt+AX*dot(p,AX)*(1.-uEt))*1.25+w*uRe;m=MS*m;vec4 b=tl(m*.60+uSd*2.);
 float lb=dot(p,AX)/R+.37+w.b*.45+(b.b-.5)*.20;float ba=exp(-lb*lb/.055);
 float dm=9.;for(int i=0;i<uNl;i++){vec3 q=p-uLu[i].xyz;vec3 lh=normalize(uLu[i].xyz);float ax=dot(q,lh);q-=lh*ax*(ax<0.?.80:.55);q=q*.60+AX*dot(q,AX)*.75;dm=min(dm,dot(q,q)/(uLu[i].w*uLu[i].w));}
 float cv=sqrt(dm)-(b.r-.5)*1.05-(b.a-.5)*.45-(a.r-.5)*.95;float cr=smoothstep(.10,.62,cv);
 float s=((b.r-.5)*1.25+(a.r-.5)*.85+ba*.50-uCo+exp(-(cv-.46)*(cv-.46)*16.)*.20)*cr;if(fin==0)return clamp(s*3.,0.,1.);if(s<-.16)return 0.;
 vec4 c=tx(m*1.75+(b.rgr-.5)*.34),e=tx(m*4.9+(c.rgr-.5)*.22),g=tx(m*12.3+(e.rgr-.5)*.12);
 s+=((c.r-.5)*.60+(c.a-.55)*.34+(e.r-.5)*.34+(e.a-.55)*.16+(g.r-.5)*.20)*cr;return clamp(s*6.,0.,1.)+smoothstep(-.13,.10,s)*.035*cr;}
void main(){vec3 d=normalize(dirOf(vN));float t0=.80,t1=3.1;float dt=(t1-t0)/float(uOb),j0=hs(gl_FragCoord.xy+float(uFace)*31.),j=j0,Tm=0.;vec3 em=vec3(0);
 for(int n=0;n<uNj;n++){j=fract(j0+float(n)/float(uNj));float T=1.;
 for(int i=0;i<uOb;i++){vec3 p=d*(t0+dt*(float(i)+j));float r=dn(p,1);
  float I=0.,mx=0.,ne=9.,fl=1.;float dv=0.;vec3 lp=vec3(0);for(int k=0;k<uNl;k++){vec3 q=uLu[k].xyz-p;float d2=dot(q,q),v=uLu[k].w*uLu[k].w/(d2+.42);I+=v;lp+=q*v*v;if(v>mx){mx=v;ne=d2;fl=uLu[k].w;dv=dot(q,d);}}
  float l=sqrt(ne);
  // gaz chaud qui remplit la cavité, surtout derrière les amas : la poussière du premier plan garde sa couleur
  {vec4 g0=tx(p*.5+uSd),ga=tx(p*1.1+(g0.rgb-.5)*.6);em.g+=T*dt*mix(.22,1.,smoothstep(.30,-.25,dv))*exp(-ne/(fl*fl)*1.3)*(.16+1.5*smoothstep(.34,.78,ga.r*.6+ga.a*.4))*1.05;}
  if(r>.004){vec3 u=normalize(lp+1e-4);float s=0.,w=0.,h=.010;for(int k=0;k<uNs;k++){w+=h*(.6+.4*j);s+=dn(p+u*min(w,l*.9),k<uNs/2?1:0)*h;h*=uNs<7?2.2:1.55;}
   float sh=exp(-s*30.)*.96+.05*exp(-s*3.);float al=1.-exp(-r*dt*70.);
   em.r+=T*al*(I*sh*.40+.040);em.g+=T*al*I*sh*exp(-l*3.)*.10;T*=1.-al;}
  if(T<.01)break;}
 Tm+=T;}
 em/=float(uNj);float T=Tm/float(uNj);
 // la Voie lactée au fond : étoiles fondues, serrées, coupées par la poussière du premier plan
 vec4 a=tx(d*.62+uSd*.7),b=tx(d*1.7+(a.rgb-.5)*.35),c=tx(d*4.9+(b.rgb-.5)*.3);float lb=dot(d,AX)+.37+(a.b-.5)*.30;
 float wi=exp(-lb*lb/.085),co=exp(-lb*lb/.016);float st=wi*(.10+.26*smoothstep(.35,.75,b.r))+co*(.16+.60*smoothstep(.34,.80,b.r*.5+c.r*.5));
 st*=1.-.62*smoothstep(.50,.86,b.a*.6+c.a*.4)*co;em.b+=T*st*.46;
 em/=1.+em*.45;vec3 e=clamp(em*.5,0.,1.);o=vec4(sqrt(e)+(fract(j*7.13+vN.x*91.7)-.5)/255.,T);}`;
    // le ciel est calculé avec un peu de hasard par point : un seul lissage à la fin, qui s'arrête aux bords des nuages, enlève le grain de sable (D757)
    const FS_LS = `#version 300 es
precision highp float;in vec2 vN;out vec4 o;uniform int uFace,uQ16;uniform float uPa;uniform samplerCube uSky;
vec3 dirOf(vec2 p){if(uFace==0)return vec3(1.,-p.y,-p.x);if(uFace==1)return vec3(-1.,-p.y,p.x);if(uFace==2)return vec3(p.x,1.,p.y);
 if(uFace==3)return vec3(p.x,-1.,-p.y);if(uFace==4)return vec3(p.x,-p.y,1.);return vec3(-p.x,-p.y,-1.);}
vec4 l(vec2 e){return textureLod(uSky,dirOf(vN+e*uPa),0.);}
void main(){vec4 g=(l(vec2(1.,.5))+l(vec2(-.5,1.))+l(vec2(-1.,-.5))+l(vec2(.5,-1.)))*.25;vec4 s=vec4(0);float w=0.;
 for(int i=0;i<uQ16;i++){float f=float(i),r=sqrt((f+.5)/16.)*3.1,a=f*2.39996;vec4 q=l(vec2(cos(a),sin(a))*r),d=q-g;float k=exp(-dot(d,d)*150.-r*r*.16);s+=q*k;w+=k;}
 o=w>.02?s/w:g;}`;
    const FS_N3 = `#version 300 es
precision highp float;in vec2 vN;out vec4 o;uniform float uZ;uniform int uN8,uN27;
// bruit en volume, cuit une fois, qui se répète sans couture : nuages (r), cellules (v), détail (b), crêtes (a)
vec3 hh(vec3 p,float n){p=mod(p,n);p=fract(p*vec3(.1031,.1030,.0973));p+=dot(p,p.yxz+33.33);return fract((p.xxy+p.yxx)*p.zyx);}
float g3(vec3 p,float n){vec3 i=floor(p),f=fract(p),u=f*f*f*(f*(f*6.-15.)+10.);float s=0.;
 for(int k=0;k<uN8;k++){vec3 c=vec3(k&1,(k>>1)&1,(k>>2)&1);vec3 w=mix(1.-u,u,c);s+=dot(hh(i+c,n)*2.-1.,f-c)*w.x*w.y*w.z;}return s;}
float wo(vec3 p,float n){vec3 i=floor(p),f=fract(p);float m=9.;for(int k=0;k<uN27;k++){vec3 g=vec3(k%3,(k/3)%3,k/9)-1.;vec3 r=g+hh(i+g,n)-f;m=min(m,dot(r,r));}return 1.-min(sqrt(m),1.);}
void main(){vec3 p=vec3(vN*.5+.5,uZ);
 float f=g3(p*4.,4.)*.5+g3(p*8.+.5,8.)*.27+g3(p*16.+.3,16.)*.14+g3(p*32.+.7,32.)*.08;
 float w=wo(p*4.,4.)*.55+wo(p*8.,8.)*.29+wo(p*16.,16.)*.16;
 float d=g3(p*12.,12.)*.55+g3(p*24.,24.)*.3+g3(p*48.,48.)*.15;
 float r=(1.-abs(g3(p*5.,5.))*1.8)*.55+(1.-abs(g3(p*10.,10.))*1.8)*.3+(1.-abs(g3(p*20.,20.))*1.8)*.15;
 float pw=clamp((.5+f*.95)*.62+w*.55-.05,0.,1.);
 o=vec4(pw,w,.5+d*.95,clamp(r,0.,1.));}`;
    const VS_SK = `#version 300 es
in vec4 aP;in vec4 aC;uniform mat4 uVP;uniform vec3 uE;uniform float uPt,uFade,uT,uRM;uniform samplerCube uSky;out vec3 vC;out float vS;
void main(){gl_Position=uVP*vec4(uE+aP.xyz*8000.,1.);vec4 sk=textureLod(uSky,aP.xyz,1.);float a=sk.a;
 float tw=uRM>.5?1.:.9+.1*sin(uT*(.6+aC.a*2.)+aC.a*90.);float f=aP.w*mix(.38,1.15,a)*(.85+1.1*sk.b)*tw;
 // derrière le disque, elles s'effacent : sur la carte, un point brillant passerait pour un repère
 if(aP.y<0.)f*=mix(.30,1.,smoothstep(640.,800.,length(uE.xz-aP.xz*uE.y/min(aP.y,-.001))));
 float s=clamp(1.55+1.9*sqrt(max(f-.55,0.)),1.55,17.);gl_PointSize=s*uPt;vS=s;vC=aC.rgb*f*uFade*(s<1.6?1.:min(1.15,3.6/s));}`;
    const FS_SK = `#version 300 es
precision mediump float;in vec3 vC;in float vS;out vec4 o;
void main(){vec2 p=gl_PointCoord*2.-1.;float d=dot(p,p);if(vS<2.4){o=vec4(vC*exp(-d*2.6)*max(0.,1.-d),0.);return;}
 float k=vS*.47;float c=exp(-d*k*k*1.9)*1.7,a=.15*exp(-d*8.)+.036*exp(-d*2.2);float cr=smoothstep(6.,11.,vS);if(cr>0.){vec2 q=abs(p);a+=cr*.42*(exp(-q.y*vS*1.5)*exp(-q.x*4.2)+exp(-q.x*vS*1.5)*exp(-q.y*4.2));}
 // le cœur blanchit, le halo garde la couleur de l'étoile
 float l=dot(vC,vec3(.33));o=vec4((mix(vC,vec3(l),.35)*c+max(mix(vec3(l),vC,1.7),vec3(0.))*a)*max(0.,1.-d),0.);}`;
    const FS_GAL = `#version 300 es
precision highp float;in vec2 vN;out vec4 o;uniform int uOb;
${NOISE3}
${NOISE2}
// spirale logarithmique : le cisaillement est le même partout, les nuages s'allongent sans devenir des coups de pinceau
vec2 tw(vec2 q,float r,float k){float a=-k*log(max(r,14.)/60.);float c=cos(a),s=sin(a);return mat2(c,s,-s,c)*q;}
// la galaxie, cuite une fois : jeunes étoiles bleues des bras (r), nébuleuses roses (v), épaisseur de poussière (b), vieilles étoiles (a)
void main(){vec2 P=vN*820.;int O=uOb;
 vec2 w=vec2(fg(vec3(P*.0075,1.),O-2),fg(vec3(P*.0075,7.),O-2))-.5,w2=vec2(fg(vec3(P*.028,3.),O-2),fg(vec3(P*.028,9.),O-2))-.5;
 vec2 Q=P+w*72.+w2*13.;float r=length(Q);float ph=atan(Q.y,Q.x)-.0104*(r-25.);vec2 U=tw(Q,r,1.0),V=tw(Q,r,.55);
 float c=cos(2.*ph+.22*sin(2.*ph));float A=pow(.5+.5*c,2.1),Ac=pow(.5+.5*c,7.),B=pow(.5-.5*c,4.);
 float n1=fg(vec3(U*.0125,2.),O-2),n2=fg(vec3(U*.036,5.),O-3),n3=fg(vec3(P*.095+w2*.8,8.),O);
 float disk=smoothstep(26.,110.,r)*(1.-smoothstep(400.,770.,r));
 float cl=smoothstep(.36,.70,n1*.40+n2*.36+n3*.24+.06*A);
 float gr=smoothstep(.38,.74,fg(vec3(P*.26,21.),max(O-2,3)));
 // amas : des nœuds d'étoiles serrés, semés là où les nuages sont denses
 vec3 k1=vor3(vec3(U*.055,14.)),k2=vor3(vec3(P*.17,16.));
 float am=exp(-k1.x*k1.x*34.)*step(.42,k1.z)*k1.z+exp(-k2.x*k2.x*20.)*step(.55,k2.z)*.55;
 float blue=disk*(A*(.24+1.05*cl*cl+.44*cl)*(.74+.52*gr)+Ac*(.16+am*(.45+1.0*cl))+B*.30*smoothstep(.42,.74,n2*.55+n1*.45)*(.75+.5*gr)+.075*(.35+1.1*n1)*(.8+.4*gr));
 vec3 v=vor3(vec3(Q*.050,4.)),v2=vor3(vec3(Q*.120,6.));
 float kn=exp(-v.x*v.x*(20.+30.*n3))*step(.50,v.z)+exp(-v2.x*v2.x*24.)*step(.62,v2.z)*.7;
 float pink=disk*(Ac+.22*B)*(kn*(.55+2.2*n3*n3)+.10*smoothstep(.46,.74,n3*.6+n2*.4))*smoothstep(.34,.56,n1);
 // poussière : un liseré mince à l'intérieur de chaque bras, d'où partent des plumes plus fines
 float rd=rg(vec3(tw(Q,r,1.7)*.0165,11.),O-2),rd2=rg(vec3(V*.040+w2*1.6,13.),O-2),rd3=rg(vec3(P*.074+w2*1.2,17.),O-1);
 float Ld=pow(.5+.5*cos(2.*(ph-.31)),11.),Lw=pow(.5+.5*cos(2.*(ph-.36)),4.);
 float du=smoothstep(16.,60.,r)*(1.-smoothstep(430.,700.,r))*(Ld*(.30+1.05*smoothstep(.20,.66,rd*.62+rd2*.48))+Lw*.42*smoothstep(.26,.74,rd2*.7+rd3*.4)+A*.46*smoothstep(.36,.80,rd2*.72+rd3*.42)+.15*smoothstep(.36,.84,rd*.6+rd3*.5));
 float old=exp(-r/120.)*(.75+.5*n2)+.34*exp(-r/290.)*(.45+1.0*n1);
 o=vec4(sqrt(clamp(vec2(blue*.60,pink),0.,1.)),clamp(du*.62,0.,1.),sqrt(clamp(old*.85,0.,1.)));}`;
    const FS_VOL = `#version 300 es
precision highp float;precision highp sampler3D;in vec2 vN;out highp uvec4 oZ;vec4 oB,oF; // une seule sortie rangée dans des entiers : avec deux, Direct3D refait le programme au premier dessin et la page se fige (D756)
uniform vec3 uE,uF,uR,uU;uniform vec2 uTan,uShift;uniform float uT,uFade,uLod;uniform int uSt;uniform sampler3D uN3;uniform sampler2D uMask,uTint,uGal;
// brume de guerre en volume, éclairée par le cœur ; coupée en deux par le plan de la carte (dessous, dessus) ; et le bulbe
float ign(vec2 p){return fract(52.9829189*fract(dot(p,vec2(.06711056,.00583715))));}
// la brume tourne avec la galaxie : ses masses suivent les bras (k fort), ses détails restent bourgeonnants (k faible), sinon elle fait « coup de pinceau »
vec3 bras(vec3 p,float k){float a=k*log(max(length(p.xz),60.)/300.),c=cos(a),s=sin(a);return vec3(c*p.x+s*p.z,p.y,c*p.z-s*p.x);}
float gD=.6,dv=1e3;
float den(vec3 p,int fin){float r=length(p.xz);if(r>812.)return 0.;float m=textureLod(uMask,p.xz/1600.+.5,1.).r*(1.-smoothstep(745.,812.,r));if(m<.01)return 0.;vec3 pd=bras(p,.30);p=bras(p,.80);
 vec3 q=p/680.+vec3(uT*.0009,0.,uT*.0005);vec4 a=textureLod(uN3,q*vec3(1.,1.7,1.),0.);float n=a.r*.60+a.g*.40;
 vec3 q2=vec3(p.x*.8-p.z*.6,p.y*1.4,p.x*.6+p.z*.8)/210.+a.rgb*.42-vec3(uT*.0016,0.,0.);vec4 b=textureLod(uN3,q2,0.);n=n*.60+(b.r*.55+b.g*.45)*.40;
 vec3 q3=vec3(pd.x*.8-pd.z*.6,pd.y*1.4,pd.x*.6+pd.z*.8)/210.+a.rgb*.42-vec3(uT*.0016,0.,0.);
 float ba=smoothstep(.36,.68,n),de=b.a*.6+b.r*.4;if(fin>0){vec4 c=textureLod(uN3,q3*3.1+b.rgb*.32,0.);de=de*.52+(c.a*.62+c.b*.38)*.48;if(fin>1){vec4 e=textureLod(uN3,q3*9.3+c.rgb*.34,0.);de+=((e.a-.60)*.62+(e.b-.5)*.45)*.44;float nr=smoothstep(980.,520.,dv);if(nr>0.)de+=(textureLod(uN3,q3*22.+e.rgb*.22,0.).a-.56)*.34*nr;}gD=de;}
 float h=p.y>0.?p.y/(8.+50.*ba):-p.y/26.;float k=ba*(1.-smoothstep(.25,1.,h));k=clamp(k-(1.-de)*.98*(1.-.50*k),0.,1.)*2.3;return m*(k+.045*(1.-smoothstep(.2,1.,h)));}
void brume(){vec2 n=vN-uShift;vec3 d=normalize(uF+uR*n.x*uTan.x+uU*n.y*uTan.y);oB=vec4(0);oF=vec4(0);
 float iy=1./(abs(d.y)<1e-4?1e-4:d.y),a=(-50.-uE.y)*iy,b=(58.-uE.y)*iy;float t0=max(min(a,b),0.),t1=max(a,b);
 float A=dot(d.xz,d.xz),B=dot(uE.xz,d.xz),D=dot(uE.xz,uE.xz)-812.*812.,q=B*B-A*D;if(q<=0.)return;q=sqrt(q);t0=max(t0,(-B-q)/A);t1=min(t1,(-B+q)/A);if(t1<=t0)return;
 float dt=(t1-t0)/float(uSt),j=ign(gl_FragCoord.xy);vec3 cB=vec3(0),cF=vec3(0);float tB=1.,tF=1.;
 for(int i=0;i<uSt;i++){vec3 p=uE+d*(t0+dt*(float(i)+j));float r=length(p.xz);vec3 add=vec3(0);float al=0.;
  float bl=length(p*vec3(1.,1.55,1.));if(bl<230.)add+=(vec3(1.,.78,.52)*exp(-bl/19.)*.0165+vec3(1.,.60,.34)*exp(-bl/56.)*.0026)*dt;
  dv=distance(p,uE);float k=den(p,uSt>20?2:1),dk=smoothstep(.42,.86,gD);
  if(k>.004){vec3 Lc=normalize(vec3(0.,70.,0.)-p);float s1=den(p+Lc*20.,0),s2=den(p+vec3(0.,20.,0.),0);float sh=exp(-s1*2.7),st=exp(-s2*3.1);
   vec4 tn=textureLod(uTint,p.xz/1600.+.5,0.);float ta=clamp(tn.a,0.,1.);vec3 tc=tn.rgb/max(tn.a,.02);tc=mix(tc,vec3(dot(tc,vec3(.33))),.16);
   // une brume dense garde sa couleur dans l'ombre et pâlit sur ses crêtes
   vec3 so=mix(vec3(.048,.074,.175),tc*tc*mix(vec3(.62),vec3(.80,.55,.5),step(tc.b,tc.g)),ta*.94),cr=mix(vec3(.42,.52,.74),mix(tc*1.02,vec3(dot(tc,vec3(.4))),.16),ta*.94);so*=.30+.86*dk;cr*=.58+.82*dk;
   float fa=1./(1.+r*r/62000.),lu=clamp(sh*fa*1.1+st*st*.72-.10,0.,1.);vec3 ba=mix(so,cr,lu);
   vec3 li=mix(vec3(1.,.74,.52),vec3(1.),ta*.55)*fa*1.60*sh+mix(vec3(.56,.66,.92),vec3(.88),ta*.5)*.62*st+.10;
   li+=vec3(1.,.8,.6)*pow(max(dot(d,Lc),0.),5.)*fa*sh*.8;
   vec4 gs=textureLod(uGal,p.xz/1640.+.5,uLod);gs*=gs;vec3 ar=(mix(vec3(1.,.78,.60),vec3(.36,.52,1.),smoothstep(60.,240.,r))*gs.r+vec3(1.,.25,.42)*gs.g*1.6)*exp(-max(p.y,0.)*.05);
   al=1.-exp(-k*dt*.052);add+=(ba*li+ar*(.08+.20*(1.-ta)))*al;}
  if(p.y>0.){cF+=tF*add;tF*=1.-al;}else{cB+=tB*add;tB*=1.-al;}
 }
 oB=vec4(cB*uFade,1.-tB);oF=vec4(cF*uFade,1.-tF);}
void main(){brume();oZ=uvec4(packHalf2x16(oB.rg),packHalf2x16(oB.ba),packHalf2x16(oF.rg),packHalf2x16(oF.ba));}`;
    const FS_VZ = `#version 300 es
precision highp float;precision highp usampler2D;in vec2 vN;layout(location=0) out vec4 oB;layout(location=1) out vec4 oF;uniform usampler2D uZ;
void main(){uvec4 z=texelFetch(uZ,ivec2(gl_FragCoord.xy),0);oB=vec4(unpackHalf2x16(z.x),unpackHalf2x16(z.y));oF=vec4(unpackHalf2x16(z.z),unpackHalf2x16(z.w));}`;
    const FS_VMIX = `#version 300 es
precision highp float;precision highp sampler3D;in vec2 vN;out vec4 o;uniform sampler2D uS;uniform vec2 uTx,uTan,uShift;uniform sampler3D uN3;uniform vec3 uE,uF,uR,uU;uniform float uT,uK;
void main(){vec2 u=vN*.5+.5;vec4 c=texture(uS,u)*.25;c+=(texture(uS,u+uTx*vec2(1.2,.4))+texture(uS,u+uTx*vec2(-.4,1.2))+texture(uS,u+uTx*vec2(-1.2,-.4))+texture(uS,u+uTx*vec2(.4,-1.2)))*.1875;
 // la brume est calculée en petit : ses filaments sont repris ici à pleine définition, posés sur la carte et emportés par la même dérive
 vec2 n=vN-uShift;vec3 d=uF+uR*n.x*uTan.x+uU*n.y*uTan.y;vec3 p=uE+d*((14.-uE.y)/min(d.y,-.02));float lo=distance(p,uE);{float a=.30*log(max(length(p.xz),60.)/300.),cs=cos(a),sn=sin(a);p=vec3(cs*p.x+sn*p.z,p.y,cs*p.z-sn*p.x);}
 vec3 q=vec3(p.x*.8-p.z*.6,20.,p.x*.6+p.z*.8)/210.-vec3(uT*.0016,0.,0.);float w=log2(max(length(dFdx(q)),length(dFdy(q)))*64.+1e-6);
 // mo : valeur moyenne du bruit, pour que l'effet n'ajoute ni n'enlève de lumière ; le bulbe (lumière sans brume, a = 0) n'est pas touché
 vec4 me=vec4(.34,.22,.18,.26);float mo=dot(textureLod(uN3,vec3(.5),6.),me);vec4 a=textureLod(uN3,q*2.9,max(w+1.54,0.)),b=textureLod(uN3,q*8.1+a.rgb*.60,max(w+3.02,0.));
 float f=((dot(a,me)-mo)*1.75+(dot(b,me)-mo)*1.15)*uK*mix(1.,.55,smoothstep(700.,1250.,lo))*smoothstep(-.02,-.10,d.y)*smoothstep(.02,.22,c.a);float al=clamp(c.a+f*1.9*c.a*(1.10-c.a),0.,1.);
 o=vec4(c.rgb*mix(1.,al/max(c.a,.02),smoothstep(.02,.10,c.a))*clamp(1.+f*.80,.45,1.5),al);}`;
    const FS_COMP = `#version 300 es
precision highp float;in vec2 vN;out vec4 o;uniform sampler2D uS,uB;uniform float uBI,uGn;
float pcg(uvec2 v){v=v*1664525u+1013904223u;v.x+=v.y*1664525u;v.y+=v.x*1664525u;v^=v>>16u;v.x+=v.y*1664525u;v.y+=v.x*1664525u;v^=v>>16u;return float(v.x&0xffffffu)/16777216.;}
void main(){vec2 uv=vN*.5+.5;vec3 c=texture(uS,uv).rgb+texture(uB,uv).rgb*uBI;if(any(isnan(c))||any(isinf(c)))c=vec3(0.);
 float l=dot(c,vec3(.2126,.7152,.0722));float lt=l<.70?l:.70+.30*(1.-exp(-(l-.70)/.30));c*=lt/max(l,1e-4);vec3 x=max(c-1.,vec3(0.));c=min(c,vec3(1.));c=min(c+(x.r+x.g+x.b)*.16,vec3(1.));
 l=min(dot(c,vec3(.2126,.7152,.0722)),1.);c=mix(c,c*c*(3.-2.*c),.18*(1.-smoothstep(.45,.85,l)));
 uvec2 gp=uvec2(gl_FragCoord.xy)+uint(uGn*4096.)*uvec2(7u,13u);float gr=pcg(gp)+pcg(gp+uvec2(911u,377u))-1.;c+=gr*(.006+.012*(1.-l)*smoothstep(0.,.10,l));
 o=vec4(c,1.);}`;
    const P_DN = prog(VS_FULL, FS_DOWN), P_UP = prog(VS_FULL, FS_UP), P_CO = prog(VS_FULL, FS_COMP);
    const mkRT = (w, h, en) => { const t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t);
      if (en) gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32UI, w, h, 0, gl.RGBA_INTEGER, gl.UNSIGNED_INT, null); else gl.texImage2D(gl.TEXTURE_2D, 0, HF ? gl.RGBA16F : gl.RGBA8, w, h, 0, gl.RGBA, HF ? gl.HALF_FLOAT : gl.UNSIGNED_BYTE, null);
      [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER].forEach((k) => gl.texParameteri(gl.TEXTURE_2D, k, en ? gl.NEAREST : gl.LINEAR));
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      const f = gl.createFramebuffer(); gl.bindFramebuffer(gl.FRAMEBUFFER, f); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, t, 0); gl.bindFramebuffer(gl.FRAMEBUFFER, null);
      return { t, f, w, h }; };
    let RT = null;
    const mkAll = () => { gl.activeTexture(gl.TEXTURE0); if (RT) [RT.sc, RT.va, RT.vb, RT.vz].concat(RT.lv).forEach((x) => { gl.deleteTexture(x.t); gl.deleteFramebuffer(x.f); });
      const dv = QL > 1 ? 2 : 3, vw = Math.max(1, Math.round(cv.width / dv)), vh = Math.max(1, Math.round(cv.height / dv));
      RT = { sc: mkRT(cv.width, cv.height), va: mkRT(vw, vh), vb: mkRT(vw, vh), vz: mkRT(vw, vh, 1), lv: [] };
      // la brume s'écrit d'un coup dans deux images : sous la carte (va) et au-dessus (vb)
      gl.bindFramebuffer(gl.FRAMEBUFFER, RT.va.f); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT1, gl.TEXTURE_2D, RT.vb.t, 0); gl.drawBuffers([gl.COLOR_ATTACHMENT0, gl.COLOR_ATTACHMENT1]); gl.bindFramebuffer(gl.FRAMEBUFFER, null); let w = cv.width, h = cv.height; for (let i = 0; i < 6; i++) { w = Math.max(1, w >> 1); h = Math.max(1, h >> 1); RT.lv.push(mkRT(w, h)); } };
    mkAll();
    mk('fbo');
    const VS_ORB = `#version 300 es
in vec2 aP;uniform mat4 uVP;uniform vec4 uO;
void main(){gl_Position=uVP*vec4(uO.xyz+vec3(aP.x,0.,aP.y)*uO.w,1.);}`;
    const FS_ORB = `#version 300 es
precision mediump float;uniform vec3 uCo;out vec4 o;void main(){o=vec4(uCo,0.);}`;
    const P_OR = prog(VS_ORB, FS_ORB);
    const P_BG = prog(VS_FULL, FS_BG), P_PL = prog(VS_PLANE, FS_PLANE), P_PT = prog(VS_PTS, FS_PTS), P_SP = prog(VS_SPR, FS_SPR);
    const P_SB = prog(VS_FULL, FS_SKB), P_N3 = prog(VS_FULL, FS_N3), P_LS = prog(VS_FULL, FS_LS), P_GL = prog(VS_FULL, FS_GAL), P_SK = prog(VS_SK, FS_SK), P_VO = prog(VS_FULL, FS_VOL), P_VZ = prog(VS_FULL, FS_VZ), P_VM = prog(VS_FULL, FS_VMIX);
    if (CH) { CH.pret = (o) => (!KPC || gl.getProgramParameter(o.p, KPC.COMPLETION_STATUS_KHR)) && (gl.getProgramParameter(o.p, gl.LINK_STATUS), true); return; }
    mk('shaders');

    // ---------- géométrie ----------
    const vao = (fn) => { const v = gl.createVertexArray(); gl.bindVertexArray(v); fn(); gl.bindVertexArray(null); return v; };
    const buf = (data) => { const b = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW); return b; };
    const E = 840; const quadPl = new Float32Array([-E, -E, E, -E, -E, E, -E, E, E, -E, E, E]);
    const vPl = vao(() => { buf(quadPl); const l = 0; gl.enableVertexAttribArray(l); gl.vertexAttribPointer(l, 2, gl.FLOAT, false, 0, 0); });
    const vOr = vao(() => { const a = new Float32Array(256); for (let i = 0; i < 128; i++) { a[i * 2] = Math.cos(i / 128 * Math.PI * 2); a[i * 2 + 1] = Math.sin(i / 128 * Math.PI * 2); } buf(a); gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0); });
    const vSp = vao(() => { buf(new Float32Array([-1, -1, 1, -1, -1, 1, -1, 1, 1, -1, 1, 1])); const l = 0; gl.enableVertexAttribArray(l); gl.vertexAttribPointer(l, 2, gl.FLOAT, false, 0, 0); });
    const vBg = gl.createVertexArray();

    mk('etoiles');
    const vPt = vao(() => { buf(pts); const a = 0, c = 1; gl.enableVertexAttribArray(a); gl.vertexAttribPointer(a, 4, gl.FLOAT, false, 32, 0); gl.enableVertexAttribArray(c); gl.vertexAttribPointer(c, 4, gl.FLOAT, false, 32, 16); });
    const vSk = vao(() => { buf(sk); gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 4, gl.FLOAT, false, 32, 0); gl.enableVertexAttribArray(1); gl.vertexAttribPointer(1, 4, gl.FLOAT, false, 32, 16); });

    // ---------- cuissons du démarrage : bruit en volume, galaxie, ciel ; par tuiles, pour ne jamais figer une petite machine ----------
    const N3 = 64, tN3 = gl.createTexture(); gl.activeTexture(gl.TEXTURE5); gl.bindTexture(gl.TEXTURE_3D, tN3); gl.texStorage3D(gl.TEXTURE_3D, 7, gl.RGBA8, N3, N3, N3);
    gl.texParameteri(gl.TEXTURE_3D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR); gl.texParameteri(gl.TEXTURE_3D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    const SKN = QL > 1 ? 1024 : 512, SKM = Math.floor(Math.log2(SKN)) + 1; let tSky = gl.createTexture(); gl.activeTexture(gl.TEXTURE4); gl.bindTexture(gl.TEXTURE_CUBE_MAP, tSky); gl.texStorage2D(gl.TEXTURE_CUBE_MAP, Math.floor(Math.log2(SKN)) + 1, gl.RGBA8, SKN, SKN);
    [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]].forEach(([k, v]) => gl.texParameteri(gl.TEXTURE_CUBE_MAP, k, v));
    const GLN = QL > 1 ? 2048 : 1024, tGal = gl.createTexture(); gl.activeTexture(gl.TEXTURE6); gl.bindTexture(gl.TEXTURE_2D, tGal); gl.texStorage2D(gl.TEXTURE_2D, Math.floor(Math.log2(GLN)) + 1, gl.RGBA8, GLN, GLN);
    [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]].forEach(([k, v]) => gl.texParameteri(gl.TEXTURE_2D, k, v)); gl.activeTexture(gl.TEXTURE0);
    const AMAS = [[0.4, -0.1, 1.9, 0.7], [1.5, -0.3, 2, 0.5], [2.5, -0.12, 1.8, 0.7], [3.6, -0.3, 2, 0.5], [4.6, -0.1, 1.9, 0.7], [5.6, -0.3, 2, 0.5]];
    // amas d'étoiles chaudes qui allument la nébuleuse : le long de la Voie lactée (position, force)
    const LUM = (() => { const A = [0.284, 0.947, 0.151], n = (v) => { const l = Math.hypot(...v); return v.map((x) => x / l); }, X = n([A[1], -A[0], 0]), Y = [A[1] * X[2] - A[2] * X[1], A[2] * X[0] - A[0] * X[2], A[0] * X[1] - A[1] * X[0]];
      return new Float32Array(AMAS.flatMap(([th, la, R, f]) => { const c = Math.sqrt(1 - la * la); return [0, 1, 2].map((i) => (A[i] * la + c * (Math.cos(th) * X[i] + Math.sin(th) * Y[i])) * R).concat(f); })); })();
    const bkF = gl.createFramebuffer(), TG = 8, NG = TG * TG, TU = 4, NBK = NG + 6 * TU * TU; let nBk = -1, galK = 0;
    const lisser = () => { const t = gl.createTexture(); gl.activeTexture(gl.TEXTURE12); gl.bindTexture(gl.TEXTURE_CUBE_MAP, t); gl.texStorage2D(gl.TEXTURE_CUBE_MAP, SKM, gl.RGBA8, SKN, SKN);
      [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]].forEach(([k, v]) => gl.texParameteri(gl.TEXTURE_CUBE_MAP, k, v)); gl.bindTexture(gl.TEXTURE_CUBE_MAP, null);
      gl.useProgram(P_LS.p); gl.uniform1f(P_LS.u.uPa, 2 / SKN); gl.viewport(0, 0, SKN, SKN); for (let f = 0; f < 6; f++) { gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_CUBE_MAP_POSITIVE_X + f, t, 0); gl.uniform1i(P_LS.u.uFace, f); gl.drawArrays(gl.TRIANGLES, 0, 3); }
      gl.activeTexture(gl.TEXTURE4); gl.bindTexture(gl.TEXTURE_CUBE_MAP, t); gl.deleteTexture(tSky); tSky = t; gl.activeTexture(gl.TEXTURE0); };
    const cuire = (nb) => { if (nBk >= NBK) return; gl.bindFramebuffer(gl.FRAMEBUFFER, bkF); gl.disable(gl.BLEND); gl.disable(gl.DEPTH_TEST); gl.bindVertexArray(vBg);
      if (nBk < 0) { gl.viewport(0, 0, N3, N3); gl.useProgram(P_N3.p); for (let z = 0; z < N3; z++) { gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, tN3, 0, z); gl.uniform1f(P_N3.u.uZ, (z + 0.5) / N3); gl.drawArrays(gl.TRIANGLES, 0, 3); }
        gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, null, 0, 0); gl.activeTexture(gl.TEXTURE5); gl.generateMipmap(gl.TEXTURE_3D); gl.activeTexture(gl.TEXTURE0); nBk = 0; }
      gl.enable(gl.SCISSOR_TEST);
      for (let i = 0; i < nb && nBk < NBK; i++, nBk++) {
        if (nBk < NG) { const c = GLN / TG; gl.useProgram(P_GL.p); gl.uniform1i(P_GL.u.uOb, QL > 1 ? 7 : 6); gl.viewport(0, 0, GLN, GLN); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tGal, 0); gl.scissor((nBk % TG) * c, Math.floor(nBk / TG) * c, c, c); }
        else { const q = nBk - NG, c = SKN / TU, fa = Math.floor(q / (TU * TU)), t = q % (TU * TU); gl.useProgram(P_SB.p); gl.uniform1i(P_SB.u.uOb, QL > 1 ? 80 : 56); gl.uniform1i(P_SB.u.uNj, QL > 1 ? 3 : 2); gl.uniform1f(P_SB.u.uSd, 0.84); gl.uniform1f(P_SB.u.uEt, 0.5); gl.uniform1f(P_SB.u.uRe, 0.55); gl.uniform4fv(P_SB.u.uLu, LUM); gl.uniform1i(P_SB.u.uNl, AMAS.length); gl.uniform1f(P_SB.u.uCo, 0.78); gl.uniform1i(P_SB.u.uNs, 6); gl.uniform1i(P_SB.u.uFace, fa); gl.viewport(0, 0, SKN, SKN); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_CUBE_MAP_POSITIVE_X + fa, tSky, 0); gl.scissor((t % TU) * c, Math.floor(t / TU) * c, c, c); }
        gl.drawArrays(gl.TRIANGLES, 0, 3);
        if (nBk === NG - 1) { gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, null, 0); gl.activeTexture(gl.TEXTURE6); gl.generateMipmap(gl.TEXTURE_2D); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR); if (aniso) gl.texParameterf(gl.TEXTURE_2D, aniso.TEXTURE_MAX_ANISOTROPY_EXT, Math.min(8, ANI)); gl.activeTexture(gl.TEXTURE0); mk('galaxie'); }
      }
      gl.disable(gl.SCISSOR_TEST);
      if (nBk >= NBK) { lisser(); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, null, 0); gl.activeTexture(gl.TEXTURE4); gl.generateMipmap(gl.TEXTURE_CUBE_MAP); gl.texParameteri(gl.TEXTURE_CUBE_MAP, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR); gl.activeTexture(gl.TEXTURE0); mk('ciel'); } };

    // ---------- textures ----------
    const tex = (src, mip) => {
      const t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t); gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, src);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      if (mip) { gl.generateMipmap(gl.TEXTURE_2D); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR); if (aniso) gl.texParameterf(gl.TEXTURE_2D, aniso.TEXTURE_MAX_ANISOTROPY_EXT, Math.min(8, ANI)); }
      else gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR); return t;
    };
    const tMask = tex(this.makeMask(), true), tTint = tex(this.makeTint(), true); mk('brume');
    const azR = Math.atan2(Hs.cx, Hs.cy) - 0.5 + (MOB ? 0.1 : 0), CZ = [Math.sin(azR), Math.cos(azR)];
    const texRG = (src) => { const t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t); gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
      if (src instanceof Uint8Array) gl.texImage2D(gl.TEXTURE_2D, 0, gl.RG8, 1, 1, 0, gl.RG, gl.UNSIGNED_BYTE, src); else gl.texImage2D(gl.TEXTURE_2D, 0, gl.RG8, gl.RG, gl.UNSIGNED_BYTE, src);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      gl.generateMipmap(gl.TEXTURE_2D); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
      if (aniso) gl.texParameterf(gl.TEXTURE_2D, aniso.TEXTURE_MAX_ANISOTROPY_EXT, Math.min(16, ANI)); return t; };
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
    const SHX0 = MOB ? 0 : (1034 - 960) / 960, SHY0 = MOB ? 0.2 : -(568 - 540) / 540, SHXE = MOB ? 0 : (1100 - 960) / 960, SHYE = MOB ? 0.04 : -(600 - 540) / 540; // …E : le centre d'image de la vue Espace
    let SHX = SHX0, SHY = SHY0; // de l'un à l'autre pendant les passages, pour que les étoiles se superposent exactement (D756)
    const H3 = [Hs.cx, 0, Hs.cy]; const azH = Math.atan2(Hs.cx, Hs.cy);
    const REST = MOB ? { tx: Hs.cx * 0.5 + Math.cos(azH - 0.4) * 70, tz: Hs.cy * 0.5 - Math.sin(azH - 0.4) * 70, dist: 980 / ASP, el: 0.8, az: azH - 0.4 } /* D1432 : recadré sur la largeur */ : { tx: Hs.cx * 0.42, tz: Hs.cy * 0.42, dist: 1090, el: 0.52, az: azH - 0.5 };
    // trois systèmes en triangle (D145, D401) ; étoiles : Hélia jaune, Orvande naine rouge, Kessir géante bleue (D145, D400)
    const PLAN = root.dataset.planetes === '1';
    // galaxies satellites : placées dans le ciel d'après la caméra au repos (x, y à l'écran de -1 à 1, taille en radians)
    const SATS = new Float32Array((MOB ? [[-0.30, -0.56, 0.060], [0.52, -0.80, 0.024]] : [[0.70, 0.69, 0.058], [-0.19, 0.75, 0.026]]).flatMap(([sx, sy, z]) => {
      const ca = Math.cos(REST.az), sa = Math.sin(REST.az), ce = Math.cos(REST.el), se = Math.sin(REST.el), F = [-sa * ce, -se, -ca * ce], Rv = [ca, 0, -sa], U = [-sa * se, ce, -ca * se];
      const d = [0, 1, 2].map((i) => F[i] + Rv[i] * (sx - SHX) * tanX + U[i] * (sy - SHY) * tanY), l = Math.hypot(d[0], d[1], d[2]); return [d[0] / l, d[1] / l, d[2] / l, z]; }));
    const INTRO = { sh: PLAN ? 1 : 0, ty: PLAN ? 1.435 : 0, tx: Hs.cx, tz: Hs.cy, dist: PLAN ? (MOB ? 56 : 31) : 44, el: 0.92, az: azH - 1.5 };
    const hx = (h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16) / 255);
    const PLA = {
      // Hélia : Aliare (désert ferreux, orange #e0803a) → Teide (volcans et mers) → Celean (glace) ; ceinture d'astéroïdes
      'HÉLIA': { st: 1, belt: 3.15, p: [[1.0, 0.15, '#e0803a', '#7a3414', 0], [1.75, 0.2, '#2f6fa8', '#5a4a36', 0], [2.5, 0.17, '#dbe8f6', '#8fb2d2', 0]] },
      // Orvande : naine rouge, orbites serrées, disque de poussière rouge ; Veyra (sel face à l'étoile, glace de nuit) → Jademe (jungle) → Ossane (géante violette, tempête rouge)
      'ORVANDE': { st: 0.72, dust: 1, p: [[0.68, 0.13, '#f2ebe0', '#4f73b8', 2], [1.15, 0.18, '#3f9a4c', '#1f4a3a', 0], [1.85, 0.36, '#8a5bc8', '#d8402e', 1]] },
      // Kessir : géante bleue, orbites larges ; Méride (soufre et acide) → Naesepe (océan, coraux) → Thalys (cristaux irisés)
      'KESSIR': { st: 1.5, p: [[1.6, 0.17, '#d8cc4a', '#7fa032', 0], [2.7, 0.21, '#1f62c8', '#e0ecf4', 0], [3.75, 0.17, '#b8dcff', '#e0a8f2', 0]] }
    };
    const SYS = [{ n: 'ORVANDE', a: 3.67, c: [1.0, 0.5, 0.36] }, { n: 'HÉLIA', a: 1.57, c: [1.0, 0.86, 0.6] }, { n: 'KESSIR', a: 5.76, c: [0.55, 0.72, 1.0] }].map((o) => Object.assign(o, { pl: PLA[o.n], p: [Hs.cx + Math.cos(o.a + azH) * 9, 1.5 + (o.n === 'ORVANDE' ? -0.97 : o.n === 'KESSIR' ? 0.78 : 0), Hs.cy + Math.sin(o.a + azH) * 9], el: document.getElementById('gx-sys-' + o.n.normalize('NFD').replace(/[^A-Z]/g, '').toLowerCase()) }));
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
      if (o) { const az = V ? V.az - RHO : REST.az - 1.2; INTRO0 = { sh: V ? 1 : 0, ty: o.p[1], tx: o.p[0], tz: o.p[2], dist: V ? Math.max(6, V.dist) : 30, el: V ? V.el : 0.92, az: REST.az + Math.atan2(Math.sin(az - REST.az), Math.cos(az - REST.az)) }; } }
    const user = { az: 0, el: 0, zoom: 1, vaz: 0 }, userT = { az: 0, el: 0, zoom: 1 };
    let cam = null;
    const camera = (st) => {
      const e = [st.tx + st.dist * Math.cos(st.el) * Math.sin(st.az), (st.ty || 0) + st.dist * Math.sin(st.el), st.tz + st.dist * Math.cos(st.el) * Math.cos(st.az)];
      const c = [st.tx, st.ty || 0, st.tz]; SHX = lerp(SHX0, SHXE, st.sh || 0); SHY = lerp(SHY0, SHYE, st.sh || 0); const z = nrm(sub(e, c)), x = nrm(cross([0, 1, 0], z)), y = cross(z, x);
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
    { const g = document.createElement('canvas'); g.width = g.height = 160; const c = g.getContext('2d'); const im = c.createImageData(160, 160); for (let i = 0; i < im.data.length; i += 4) { const v = Math.random() * 255; im.data[i] = im.data[i + 1] = im.data[i + 2] = v; im.data[i + 3] = 255; } c.putImageData(im, 0, 0); grain.style.display = 'none'; } // le grain est tiré dans l'image finale, sans motif
    let hov = null, mouse = null, down = null, last = null;
    const calme = veilleur();
    const loc = (e) => { const rc = root.getBoundingClientRect(); return [(e.clientX - rc.left) * W / rc.width, (e.clientY - rc.top) * HH / rc.height]; };
    const free = (e) => !(e.target.closest && e.target.closest('header,nav,a,button,aside,#gx-bar'));
    const onDown = (e) => { if (!free(e)) return; down = loc(e); last = down; user.vaz = 0; root.setPointerCapture && root.setPointerCapture(e.pointerId); };
    const onMove = (e) => {
      const p = loc(e); mouse = p;
    };
    const onUp = (e) => { const p = loc(e); const d = down; down = null; if (!d) return; if (Math.hypot(p[0] - d[0], p[1] - d[1]) < 8) { const g = cam && pick(p[0], p[1]); const s2 = g && self.hit(g[0], g[1]); if (s2 === Hs && phase === 'rest') retour(); else if (MOB) mouse = p; } };
    const onLeave = () => { mouse = null; };
    const onWheel = (e) => { if (!free(e)) return; e.preventDefault(); if (phase !== 'rest') return; if (e.deltaY < 0 && userT.zoom <= 0.47) { retour(); return; } userT.zoom = Math.max(0.46, Math.min(1, userT.zoom * Math.exp(e.deltaY * 0.0011))); }; // pas plus loin que la vue d'ensemble
    const onKey = (e) => { if (e.key === 'Escape' && (phase === 'rest' || phase === 'intro')) retour(); };
    root.addEventListener('pointerdown', onDown); root.addEventListener('pointermove', onMove); root.addEventListener('pointerup', onUp); root.addEventListener('pointerleave', onLeave);
    root.addEventListener('wheel', onWheel, { passive: false }); window.addEventListener('keydown', onKey);
    const btn = document.getElementById('gx-back'); const onBtn = (e) => { e.preventDefault(); if (phase === 'rest' || phase === 'intro') { if (relais) lacher(); retour(); } }; btn.addEventListener('click', onBtn);
    this.off = () => { root.removeEventListener('pointerdown', onDown); root.removeEventListener('pointermove', onMove); root.removeEventListener('pointerup', onUp); root.removeEventListener('pointerleave', onLeave); root.removeEventListener('wheel', onWheel); window.removeEventListener('keydown', onKey); calme.fin(); btn.removeEventListener('click', onBtn); };

    // ---------- mise en scène : on recule depuis Hélia jusqu'à la galaxie entière, et on y replonge au retour ----------
    let ready = false, waited = false, phase = 'intro', t0 = performance.now(), tPhase = t0, fromSt = null;
    const ease = (x) => x < 0.5 ? 4 * x * x * x : 1 - Math.pow(-2 * x + 2, 3) / 2;
    const lerp = (a, b, k) => a + (b - a) * k;
    const mix = (A, B, k) => ({ sh: lerp(A.sh || 0, B.sh || 0, k), ty: lerp(A.ty || 0, B.ty || 0, k), tx: lerp(A.tx, B.tx, k), tz: lerp(A.tz, B.tz, k), dist: Math.exp(lerp(Math.log(A.dist), Math.log(B.dist), k)), el: lerp(A.el, B.el, k), az: lerp(A.az, B.az, k) });
    const retour = () => { phase = 'retour'; tPhase = performance.now(); fromSt = Object.assign({}, curSt); tip.style.display = 'none'; hov = null; };
    const FIN = /fin/.test(location.hash || '') || root.dataset.fin === '1', INTRO_D = RM || FIN || LOW ? 0 : INTRO0 === INTRO ? 6800 : 5600, BACK_D = 2400;
    // relais (D756) : la dernière image de la vue qu'on quitte reste à l'écran jusqu'à ce que la suivante soit prête, puis les deux se fondent
    const donner = (vers) => { try { const c = document.createElement('canvas'); c.width = cv.width; c.height = cv.height; c.getContext('2d').drawImage(cv, 0, 0); window.__fondationRelais = { c, vers, t: Date.now() }; } catch (e) {} };
    let tLache = -1e9, relais = ((R) => { window.__fondationRelais = null; if (!R || R.vers !== 'galaxie' || Date.now() - R.t > 5000 || RM) return null; R.c.style.cssText = 'position:absolute;left:0;top:0;width:100%;height:100%;pointer-events:none'; cv.insertAdjacentElement('afterend', R.c); return R.c; })(window.__fondationRelais);
    const lacher = () => { const c = relais; relais = null; if (!c) return; tLache = performance.now(); c.style.transition = 'opacity .75s ease-in-out'; c.style.opacity = '0'; setTimeout(() => c.remove(), 850); };
    let lastKey = '', sentEsp = false; // au bout du retour sur Hélia, on ouvre la vue Espace (si elle n'ouvre pas, la Galaxie rejoue son arrivée)
    let curSt = Object.assign({}, INTRO0), fade = 0, scan = -100, callA = INTRO_D ? 0 : 1, lastT = performance.now(), acc = 0, nF = 0, checked = false; const dts = [];

    const frame = (now) => {
      if (self.dead) return; self.raf = requestAnimationFrame(frame);
      if (checked && phase === 'rest' && !relais && !down && calme.saute(now, lastT)) return;
      if (!ready) {
        // le pilote compile pendant la fabrication des étoiles et de la brume ; le signal « fini » de Chrome arrive tard (≈ 1 s), on n'attend donc pas plus d'une image
        if (!progsReady() && now - T00 < 8000) { if (waited) return; waited = true; gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.clearColor(0, 0, 0, 1); gl.clear(gl.COLOR_BUFFER_BIT); return; }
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
      if (relais) { if (nBk < NBK && now - t0 < 1500) tPhase = now; else lacher(); } else if (phase === 'intro' && now - tLache < 380) tPhase = now;
      if (phase === 'intro') {
        const PF = /p=([0-9.]+)/.exec(location.hash || ''); if (PF) tPhase = now - (+PF[1]) * INTRO_D;
        const p = INTRO_D ? Math.min(PF ? 0.999 : 1, (now - tPhase) / INTRO_D) : 1; const e = ease(p);
        curSt = mix(INTRO0, rest, e); fade = INTRO0 === INTRO ? Math.min(1, (now - tPhase) / 350) : 1; if (still || !INTRO_D) fade = 1;
        scan = !INTRO_D ? 2000 : lerp(-100, 1600, Math.max(0, Math.min(1, ((now - tPhase) / INTRO_D - 0.12) / 0.62)));
        if (p >= 1) { phase = 'rest'; }
      } else if (phase === 'rest') { curSt = rest; scan = 2000; fade = 1; }
      else if (phase === 'retour') {
        const p = Math.min(1, (now - tPhase) / BACK_D); const q = Math.pow(p, 1.45), e = q * q * q * (q * (q * 6 - 15) + 10); // la plongée accélère, puis se pose : l'Espace reprend la même image, à l'arrêt
        curSt = mix(fromSt, Object.assign({}, INTRO, { az: fromSt.az - 0.4 }), e); fade = 1;
        if (p >= 1) { phase = 'noir'; tPhase = now; }
      } else if (phase === 'noir') { fade = 1; if (now - tPhase > 1100) { sentEsp = false; INTRO0 = INTRO; phase = 'intro'; tPhase = now; user.az = userT.az = 0; user.el = userT.el = 0; user.zoom = userT.zoom = 1; } }
      cam = camera(curSt);
      // les cuissons du démarrage avancent d'un cran par image ; la galaxie s'allume quand elle est prête
      if (nBk < NBK) cuire(nBk < 0 ? 24 : nBk >= NG ? (QL > 1 ? 9 : 3) : (QL > 1 ? 40 : 6)); if (nBk >= NBK) galK = still || !INTRO_D ? 1 : Math.min(1, galK + dt * 1.4);

      // survol
      let nh = null;
      if (mouse && phase === 'rest' && !down) { const g = pick(mouse[0], mouse[1]); if (g) nh = self.hit(g[0], g[1]); }
      hov = nh; root.style.cursor = (hov === Hs ? 'pointer' : 'default');
      if (hov) { tipN.textContent = hov.name; tipF.textContent = self.F[hov.f].f; tipF.style.color = self.F[hov.f].h; tip.style.borderLeftColor = self.F[hov.f].h; tip.style.display = 'flex'; tip.style.transform = 'translate(' + Math.round(Math.max(8, Math.min(W - (MOB ? 250 : 300), mouse[0] + 18))) + 'px,' + Math.round(Math.min(HH - 80, mouse[1] + 16)) + 'px)'; }
      else tip.style.display = 'none';

      if (still) { const key = [nBk, curSt.tx, curSt.tz, curSt.dist, curSt.el, curSt.az, fade, scan, hov ? hov.id : '', labV, cv.width, phase].join('|'); if (key === lastKey && (callA > 0.99 || callA < 0.01)) return; lastKey = key; }
      // ---------- rendu ----------
      gl.bindFramebuffer(gl.FRAMEBUFFER, RT.sc.f); gl.viewport(0, 0, cv.width, cv.height); gl.disable(gl.DEPTH_TEST);
      gl.disable(gl.BLEND); gl.useProgram(P_BG.p); gl.bindVertexArray(vBg);
      { const u = P_BG.u; gl.uniform3fv(u.uE, cam.e); gl.uniform3fv(u.uF, cam.F); gl.uniform3fv(u.uR, cam.R); gl.uniform3fv(u.uU, cam.U); gl.uniform2f(u.uTan, tanX, tanY); gl.uniform2f(u.uShift, SHX, SHY); gl.uniform1f(u.uFade, fade); gl.uniform1f(u.uK, (1.25 + 0.95 * Math.max(0, Math.min(1, (cam.e[1] - 120) / 300))) * galK);
        gl.uniform3fv(u.uLn, LOIN); gl.uniform4fv(u.uSat, SATS); gl.uniform3f(u.uPA, 0.22, 0.11, 0.33); gl.uniform3f(u.uPB, 0.08, 0.30, 0.52); gl.uniform3f(u.uPC, 0.13, 0.16, 0.24); gl.uniform3f(u.uPD, 0.62, 0.44, 0.78); }
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE);
      gl.useProgram(P_SK.p); gl.bindVertexArray(vSk); gl.uniformMatrix4fv(P_SK.u.uVP, false, cam.VP); gl.uniform3fv(P_SK.u.uE, cam.e); gl.uniform1f(P_SK.u.uPt, Math.max(0.8, scale * HH / 900)); gl.uniform1f(P_SK.u.uFade, fade * galK); gl.uniform1f(P_SK.u.uT, T); gl.uniform1f(P_SK.u.uRM, still ? 1 : 0); gl.drawArrays(gl.POINTS, 0, sk.length / 8);
      // brume et bulbe, calculés à part et en plus petit
      const voile = (rt) => { gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA); gl.useProgram(P_VM.p); gl.bindVertexArray(vBg); gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, rt.t); gl.uniform1i(P_VM.u.uS, 0); { const v = P_VM.u; gl.uniform2f(v.uTx, 1 / rt.w, 1 / rt.h); gl.uniform1i(v.uN3, 5); gl.uniform3fv(v.uE, cam.e); gl.uniform3fv(v.uF, cam.F); gl.uniform3fv(v.uR, cam.R); gl.uniform3fv(v.uU, cam.U); gl.uniform2f(v.uTan, tanX, tanY); gl.uniform2f(v.uShift, SHX, SHY); gl.uniform1f(v.uT, T); gl.uniform1f(v.uK, QL > 0 ? 1 : 0); } gl.drawArrays(gl.TRIANGLES, 0, 3); };
      { const u = P_VO.u; gl.bindFramebuffer(gl.FRAMEBUFFER, RT.vz.f); gl.viewport(0, 0, RT.va.w, RT.va.h); gl.disable(gl.BLEND); gl.useProgram(P_VO.p); gl.bindVertexArray(vBg);
        gl.uniform3fv(u.uE, cam.e); gl.uniform3fv(u.uF, cam.F); gl.uniform3fv(u.uR, cam.R); gl.uniform3fv(u.uU, cam.U); gl.uniform2f(u.uTan, tanX, tanY); gl.uniform2f(u.uShift, SHX, SHY); gl.uniform1f(u.uT, T + 40); gl.uniform1f(u.uFade, fade); gl.uniform1i(u.uSt, QL > 1 ? 30 : (QL ? 16 : 14)); gl.uniform1f(u.uLod, Math.log2(GLN) - 5.6);
        gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, tMask); gl.uniform1i(u.uMask, 0); gl.activeTexture(gl.TEXTURE3); gl.bindTexture(gl.TEXTURE_2D, tTint); gl.uniform1i(u.uTint, 3); gl.drawArrays(gl.TRIANGLES, 0, 3);
        gl.bindFramebuffer(gl.FRAMEBUFFER, RT.va.f); gl.useProgram(P_VZ.p); gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, RT.vz.t); gl.uniform1i(P_VZ.u.uZ, 0); gl.drawArrays(gl.TRIANGLES, 0, 3);
        gl.bindFramebuffer(gl.FRAMEBUFFER, RT.sc.f); gl.viewport(0, 0, cv.width, cv.height); gl.enable(gl.BLEND); }
      voile(RT.va);
      gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
      const plane = (mode, y) => {
        gl.useProgram(P_PL.p); gl.bindVertexArray(vPl); const u = P_PL.u;
        gl.uniformMatrix4fv(u.uVP, false, cam.VP); gl.uniform1f(u.uY, y); gl.uniform1f(u.uMode, mode);
        gl.uniform1f(u.uT, T); gl.uniform1f(u.uScan, scan); gl.uniform1f(u.uRM, still ? 1 : 0); gl.uniform1f(u.uFade, fade); gl.uniform1f(u.uHolo, .95); gl.uniform1f(u.uLod, Math.log2(GLN) - 6.2);
        gl.uniform2f(u.uH, Hs.cx, Hs.cy); gl.uniform2i(u.uHov, hov ? hov.i : -1, hov ? hov.ri : -1);
        gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, tMask); gl.uniform1i(u.uMask, 0);
        gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, tLab); gl.uniform1i(u.uLab, 1);
        gl.activeTexture(gl.TEXTURE2); gl.bindTexture(gl.TEXTURE_2D, tSec); gl.uniform1i(u.uSec, 2);
        gl.uniform3fv(u.uCol, COL); gl.uniform1fv(u.uFA, FA); gl.uniform1fv(u.uRB, self.RB); gl.uniform1fv(u.uNS, self.NS); gl.uniform1fv(u.uOFF, self.OFF); gl.uniform1fv(u.uLA, LA); gl.uniform1fv(u.uLR, LR); gl.uniform3fv(u.uLC, LC);
        gl.drawArrays(gl.TRIANGLES, 0, 6);
      };
      plane(0, 0);
      gl.blendFunc(gl.ONE, gl.ONE);
      gl.useProgram(P_PT.p); gl.bindVertexArray(vPt);
      gl.uniformMatrix4fv(P_PT.u.uVP, false, cam.VP); gl.uniform1f(P_PT.u.uPx, cam.py * HH * scale / 2); gl.uniform1f(P_PT.u.uT, T); gl.uniform1f(P_PT.u.uFade, fade); gl.uniform1f(P_PT.u.uRM, RM ? 1 : 0);
      gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, tMask); gl.uniform1i(P_PT.u.uMask, 0);
      gl.drawArrays(gl.POINTS, 0, nPts);
      voile(RT.vb); plane(1, 0); // la brume du dessus, puis les limites inconnues et les noms, toujours lisibles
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
      if (c0.ok) { const R = 210 * pxu(c0); spr(0, c0, R, R, 0, [0.045, 0.034, 0.024]); }
      const hp = proj([Hs.cx, 1.5, Hs.cy]);
      if (hp.ok) {
        const R = Math.max(18, Math.min(90, 26 * pxu(hp)));
        const close = Math.max(0, Math.min(1, (300 - curSt.dist) / 180));
        const eh = 1 - close; if (eh > 0.01) { spr(0, hp, R, R, 0, [0.75 * eh, 0.65 * eh, 0.47 * eh]); spr(1, hp, Math.max(140, R * 8), Math.max(3, R * 0.12), 0, [0.3 * eh, 0.65 * eh, 0.9 * eh]); } // aucun éclat au milieu du vide entre les trois systèmes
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
        if (tp.ok) { const dx = tp.x - hp.x, dy = tp.y - hp.y, L = Math.hypot(dx, dy); const mid = { x: (hp.x + tp.x) / 2, y: (hp.y + tp.y) / 2 }; spr(2, mid, 16, L / 2, Math.atan2(-dx, dy), [0.5 * eh, 0.9 * eh, 1.2 * eh]);
          spr(3, hp, R * 0.9, R * 0.9 * Math.abs(Math.sin(curSt.el)), 0, [0.25 * eh, 0.7 * eh, eh]);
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
      gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, RT.lv[0].t); gl.uniform1i(P_CO.u.uB, 1); gl.uniform1f(P_CO.u.uBI, 0.5); gl.uniform1f(P_CO.u.uGn, still ? 0.37 : (now * 0.024 % 1));
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      if (phase === 'noir' && !sentEsp) { sentEsp = true; donner('espace'); sendVue({ k: 'versEspace', az: curSt.az + RHO, el: curSt.el, dist: curSt.dist * KD }); const ae = document.getElementById('gx-esp'); if (ae) ae.click(); }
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
