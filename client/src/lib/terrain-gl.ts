// D1310 (plan docs/PLAN-CARTE-WEBGL.md, lot W1) : le terrain de la carte Planète dessiné par la carte graphique (WebGL2).
// Même image que le canevas 2D (mêmes morceaux, mêmes places, même ordre), mais chaque morceau devient une texture avec
// ses versions réduites (mipmaps) et, si possible, un filtrage en biais (anisotrope) : plus de scintillement en reculant,
// et un glissement au rythme de l'écran. La carte choisit quoi poser (Planete.svelte) ; ce module ne fait que poser.

import { OMBRE_GLSL } from './surface/eclipse-gl';
import { REGLAGES, type Qualite } from './qualite-carte';
import { quandUneFusionArrive, quiALesTextures } from './tuiles';
import { chrono } from './diagnostic-carte';
import { SurfaceGL, type DangerPose, type Vue } from './surface/surface-gl';
import { BOURBES, type Ciel, type Matiere, type Mer } from './matiere-carte';
import type { Eclairage } from './eclipse';

/** Un morceau de carte à poser : son image, sa place en pixels CSS, son opacité. */
/** Une image de carte : fusionnée par le worker (ImageBitmap), au fil du jeu (toile) ou embarquée (image). */
export type Source = ImageBitmap | HTMLCanvasElement | HTMLImageElement;

export interface Pose {
  source: Source;
  x: number;
  y: number;
  w: number;
  h: number;
  alpha: number;
}

interface Texture {
  tex: WebGLTexture;
  octets: number;
  vue: number;
  /** D1751 : depuis quand elle est à l'écran sans interruption : une tuile arrive en fondu. */
  depuis: number;
}
/** Le fondu d'une tuile qui arrive sur sa version moins fine. */
const FONDU_MS = 240;

const SOMMETS = `#version 300 es
in vec2 aCoin;
uniform vec4 uRect;
uniform vec2 uEcran;
out vec2 vUv;
out vec2 vP;
void main() {
  vec2 p = uRect.xy + aCoin * uRect.zw;
  vP = p;
  vec2 c = p / uEcran * 2.0 - 1.0;
  gl_Position = vec4(c.x, -c.y, 0.0, 1.0);
  vUv = aCoin;
}`;

const PIXELS = `#version 300 es
precision highp float;
in vec2 vUv;
in vec2 vP;
uniform sampler2D uImage;
uniform float uAlpha;
/** Le coin de l'écran sur la carte, et l'échelle. */
uniform vec3 uCoin;
${OMBRE_GLSL}
out vec4 couleur;
void main() {
  couleur = texture(uImage, vUv) * uAlpha;
  // D1774 : pendant une éclipse, le terrain simple (avant que le décor animé soit prêt) est déjà dans l'ombre.
  if (uOmbre.z > 0.0) couleur.rgb = mix(couleur.rgb, dansLOmbre(couleur.rgb), nuitA(hauteur((uCoin.xy + vP / uCoin.z) / vec2(4800.0, 3000.0))));
}`;

/** Au plus tant d'octets envoyés à la carte graphique par image (au moins un morceau passe toujours). */
const ENVOI_PAR_IMAGE = 12 * 1024 * 1024;

/** D2004 (Preda, 27/12 : « quand je passe de la vue Planète à Espace puis que je reviens, le marais se recharge ») : la carte
 *  quittée garde ce temps sa toile, ses tuiles, son eau et ses marais, puis rend la mémoire vidéo. */
const VEILLE_MS = 180_000;
let enVeille: { moteur: TerrainGL; planete: string; minuteur: number } | null = null;
/** Le moteur qui répond aux tuiles (`quiALesTextures`). */
let repond: TerrainGL | null = null;

export class TerrainGL {
  private gl: WebGL2RenderingContext;
  private programme: WebGLProgram | null = null;
  private tampon: WebGLBuffer | null = null;
  private uRect: WebGLUniformLocation | null = null;
  private uEcran: WebGLUniformLocation | null = null;
  private uAlpha: WebGLUniformLocation | null = null;
  private uCoin: WebGLUniformLocation | null = null;
  private uOmbre: WebGLUniformLocation | null = null;
  private aniso: EXT_texture_filter_anisotropic | null = null;
  private anisoMax = 1;
  private textures = new Map<Source, Texture>();
  private octets = 0;
  private image = 0;
  private envoiRestant = 0;
  private envoisCetteImage = 0;
  private derniere: { poses: Pose[]; largeur: number; hauteur: number; finesse: number } | null = null;
  // D1312 : les images fusionnées arrivées du worker (tuiles de l'écran ou de l'anneau chargé d'avance) sont envoyées à la
  // carte graphique pendant les temps morts, carte immobile, une à la fois : en glissant, elles sont déjà prêtes au lieu
  // d'être envoyées au moment où elles entrent à l'écran (image plus longue en plein mouvement).
  private aEnvoyer: ImageBitmap[] = [];
  private envoiPrevu = 0;
  private dernierMouvement = 0;
  private dernierEnvoiMouvement = 0;
  private relance = 0;
  private signature = '';
  private arreterEcoute: () => void;
  // D1750 : la passe animée (eau, forêt, nuages, dangers). Elle tourne toute seule, sans repasser par la page.
  private surface: SurfaceGL | null = null;
  private vue: Vue | null = null;
  private trame = 0;
  private derniereTrame = 0;
  private derniereActivite = performance.now();
  private readonly naissance = performance.now();
  private dangers: DangerPose[] = [];
  private eclairage: Eclairage | null = null;
  private reglage: { mer: Mer; ciel: Ciel; matiere: Matiere | null } | null = null;
  private marais: { cases: Uint8Array | null; planete: string } | null = null;
  /** Faux : l'image reste fixe (le système demande moins de mouvement). */
  private anime = true;
  /** Le temps de la carte graphique par image animée, en ms ; le palier monte (moins d'images, puis plus de nuages) s'il est trop long. */
  private chrono: { ext: { TIME_ELAPSED_EXT: number; GPU_DISJOINT_EXT: number }; enCours: WebGLQuery | null } | null = null;
  private durees: number[] = [];
  private numeroTrame = 0;
  palier = 0;
  coutMs = 0;
  /** Pour le compteur [F3] : envois à la carte graphique (pendant un mouvement / d'avance), depuis le début. */
  envoisEnMouvement = 0;
  envoisDAvance = 0;
  /** Vrai entre la perte du contexte (veille, pilote) et son retour. */
  perdu = false;
  qualite: Qualite;

  /** D2004 : la page de la carte est fermée : plus rien ne tourne. */
  private dort = false;

  private constructor(
    readonly toile: HTMLCanvasElement,
    gl: WebGL2RenderingContext,
    qualite: Qualite,
    private surPerte: (perdu: boolean) => void,
  ) {
    this.gl = gl;
    this.qualite = qualite;
    this.arreterEcoute = quandUneFusionArrive((image) => {
      this.aEnvoyer.push(image);
      if (this.aEnvoyer.length > 24) this.aEnvoyer.shift();
      this.prevoirEnvoi(0);
    });
    // D2008 : endormi, il ne prête plus ses tuiles : la carte passée en « 2D » les redemande, au lieu de rester noire.
    quiALesTextures((image) => !this.dort && this.textures.has(image));
    repond = this;
    toile.addEventListener('webglcontextlost', this.perte);
    toile.addEventListener('webglcontextrestored', this.retour);
    for (const geste of ['pointermove', 'pointerdown', 'keydown'] as const) window.addEventListener(geste, this.reveiller, { passive: true });
    this.preparer();
  }

  /** Le moteur de la carte dans ce cadre, réveillé s'il dormait ; null si le navigateur n'a pas de WebGL2. */
  static ouvrir(cadre: HTMLElement, planete: string, qualite: Qualite, surPerte: (perdu: boolean) => void): TerrainGL | null {
    const v = enVeille;
    enVeille = null;
    if (v !== null) {
      clearTimeout(v.minuteur);
      const m = v.moteur;
      if (!m.perdu) {
        cadre.append(m.toile);
        m.reveil(qualite, surPerte, v.planete !== planete);
        return m;
      }
      m.detruire();
    }
    const toile = document.createElement('canvas');
    cadre.append(toile);
    const m = TerrainGL.creer(toile, qualite, surPerte);
    if (m === null) toile.remove();
    return m;
  }

  /** La page se ferme : la carte s'endort telle quelle. */
  endormir(planete: string): void {
    this.toile.remove();
    if (enVeille !== null || repond !== this || this.perdu) return this.detruire();
    this.dort = true;
    this.arreterBoucle();
    clearTimeout(this.relance);
    this.relance = 0;
    this.surPerte = (perdu) => {
      if (!perdu || enVeille?.moteur !== this) return;
      clearTimeout(enVeille.minuteur);
      enVeille = null;
      this.detruire();
    };
    const minuteur = window.setTimeout(() => {
      if (enVeille?.moteur === this) enVeille = null;
      this.detruire();
    }, VEILLE_MS);
    enVeille = { moteur: this, planete, minuteur };
  }

  private reveil(qualite: Qualite, surPerte: (perdu: boolean) => void, ailleurs: boolean): void {
    this.dort = false;
    this.qualite = qualite;
    this.surPerte = surPerte;
    this.derniere = null;
    this.signature = '';
    this.dangers = [];
    this.eclairage = null;
    if (this.surface !== null) this.surface.eclairage = null;
    this.derniereActivite = performance.now();
    if (ailleurs) {
      this.regler('eau', { nuages: [1, 1, 1], part: 1 }, null);
      this.poserMarais(null);
    }
    this.prevoirEnvoi(0);
  }

  private static creer(toile: HTMLCanvasElement, qualite: Qualite, surPerte: (perdu: boolean) => void): TerrainGL | null {
    const gl = toile.getContext('webgl2', {
      alpha: false,
      antialias: false,
      depth: false,
      stencil: false,
      premultipliedAlpha: true,
      preserveDrawingBuffer: false,
      powerPreference: 'high-performance',
    });
    if (gl === null) return null;
    const moteur = new TerrainGL(toile, gl, qualite, surPerte);
    return moteur.programme === null ? null : moteur;
  }

  private perte = (e: Event) => {
    e.preventDefault();
    this.perdu = true;
    this.surface = null;
    this.arreterBoucle();
    this.textures.clear();
    this.octets = 0;
    this.surPerte(true);
  };

  private retour = () => {
    this.perdu = false;
    this.preparer();
    this.surPerte(false);
  };

  private preparer(): void {
    const gl = this.gl;
    const shader = (sorte: number, code: string) => {
      const s = gl.createShader(sorte)!;
      gl.shaderSource(s, code);
      gl.compileShader(s);
      return s;
    };
    const p = gl.createProgram()!;
    gl.attachShader(p, shader(gl.VERTEX_SHADER, SOMMETS));
    gl.attachShader(p, shader(gl.FRAGMENT_SHADER, PIXELS));
    gl.bindAttribLocation(p, 0, 'aCoin');
    gl.linkProgram(p);
    if (!gl.getProgramParameter(p, gl.LINK_STATUS)) {
      this.programme = null;
      return;
    }
    this.programme = p;
    this.uRect = gl.getUniformLocation(p, 'uRect');
    this.uEcran = gl.getUniformLocation(p, 'uEcran');
    this.uAlpha = gl.getUniformLocation(p, 'uAlpha');
    this.uCoin = gl.getUniformLocation(p, 'uCoin');
    this.uOmbre = gl.getUniformLocation(p, 'uOmbre');
    this.tampon = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, this.tampon);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    this.aniso = gl.getExtension('EXT_texture_filter_anisotropic');
    // D1910 : demandé une fois, avant tout envoi. Le redemander après chaque image obligeait la page à attendre la carte graphique
    // (0,7 s à l'ouverture de la carte).
    if (this.aniso !== null) this.anisoMax = gl.getParameter(this.aniso.MAX_TEXTURE_MAX_ANISOTROPY_EXT) as number;
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
    gl.disable(gl.DEPTH_TEST);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    this.surface = new SurfaceGL(gl, this.tampon, this.aniso);
    if (this.reglage !== null) this.regler(this.reglage.mer, this.reglage.ciel, this.reglage.matiere);
    this.surface.eclairage = this.eclairage;
    if (this.marais !== null) this.poserMarais(this.marais.cases, this.marais.planete);
    this.surface.fixe = !this.anime;
    void this.chargerDangers();
    const ext = gl.getExtension('EXT_disjoint_timer_query_webgl2') as { TIME_ELAPSED_EXT: number; GPU_DISJOINT_EXT: number } | null;
    this.chrono = ext === null ? null : { ext, enCours: null };
  }

  /** De quoi est faite la planète montrée, et la carte de ses matières (nulle : rien ne bouge). */
  regler(mer: Mer, ciel: Ciel, matiere: Matiere | null): void {
    this.reglage = { mer, ciel, matiere };
    this.surface?.regler(mer, ciel);
    this.surface?.poserMatiere(matiere);
    this.relancerApres(0);
  }

  /** Les dangers à dessiner, avec leur place et leur rayon en unités. */
  poserDangers(liste: DangerPose[]): void {
    if (!this.anime && JSON.stringify(liste) === JSON.stringify(this.dangers)) return;
    this.dangers = liste;
    void this.chargerDangers();
    this.recomposer();
  }
  private async chargerDangers(): Promise<void> {
    if (this.dangers.length === 0 || this.surface === null || this.surface.effets !== null) return;
    const { DANGERS, LUEURS, MARGES, MARGE } = await import('./surface/dangers');
    if (this.surface !== null) this.surface.effets = { sources: DANGERS, marges: MARGES, marge: MARGE, lueurs: LUEURS };
    this.recomposer();
  }

  /** D1755 : l'éclipse en cours ; nul : plein jour. */
  eclairer(e: Eclairage | null): void {
    this.eclairage = e;
    if (this.surface !== null) this.surface.eclairage = e;
    this.recomposer();
  }

  /** D1780 : où sont les marais de la planète montrée ; nul : aucun. Un décor, sans effet sur les déplacements. */
  poserMarais(cases: Uint8Array | null, planete = 'teide'): void {
    this.marais = { cases, planete };
    if (this.surface !== null) this.surface.bourbe = BOURBES[planete] ?? BOURBES.teide;
    this.surface?.poserMarais(cases);
    this.recomposer();
  }

  /** D1757 : le réglage du joueur (ou celui de son système). Coupées, la carte montre une image fixe et ne calcule plus rien à l'arrêt. */
  animer(oui: boolean): void {
    this.anime = oui;
    if (this.surface !== null) this.surface.fixe = !oui;
    if (!oui) this.coutMs = 0;
    this.recomposer();
  }

  /** Quelqu'un joue : la carte reprend sa pleine cadence. */
  private reveiller = (): void => {
    this.derniereActivite = performance.now();
  };

  /** À appeler avant de choisir les morceaux d'une image : rend le droit d'envoyer des textures. */
  nouvelleImage(): void {
    this.image += 1;
    this.envoiRestant = ENVOI_PAR_IMAGE;
    this.envoisCetteImage = 0;
  }

  /** Vrai si ce morceau peut être posé à cette image : sa texture existe, ou elle vient d'être envoyée. Faux s'il attend
   *  l'image suivante (trop d'envois déjà) : la carte pose alors la résolution d'en dessous. */
  pret(source: Source): boolean {
    if (this.perdu) return false;
    const deja = this.textures.get(source);
    if (deja !== undefined) {
      if (deja.vue < this.image - 1) deja.depuis = performance.now();
      deja.vue = this.image;
      return true;
    }
    const [w, h] = taille(source);
    if (w === 0 || h === 0) return false;
    const octets = Math.round(w * h * 4 * 1.34);
    // D1336 : trop d'envois pour cette image : la tuile attend la suivante, qu'on demande (sinon, carte immobile, rien ne
    // la redemandait et sa place restait noire).
    if (this.envoisCetteImage > 0 && octets > this.envoiRestant) {
      this.relancerApres(16);
      return false;
    }
    // D1317 : pendant un mouvement, la carte graphique ne reçoit presque rien (un envoi la retardait de 50 à 150 ms) : au
    // plus un envoi par demi-seconde, en secours ; la tuile manquante est remplacée par sa version moins fine, et arrive
    // dès que la carte s'arrête. Rien sur la carte graphique encore (ouverture) : on envoie.
    const bouge = this.enMouvement();
    if (bouge && this.octets > 0 && performance.now() - this.dernierEnvoiMouvement < 500) {
      this.relancerApres(300);
      return false;
    }
    if (!this.envoyer(source, w, h)) return false;
    if (bouge) {
      this.envoisEnMouvement += 1;
      this.dernierEnvoiMouvement = performance.now();
    }
    this.envoiRestant -= octets;
    this.envoisCetteImage += 1;
    return true;
  }

  /** D1751 : l'opacité d'une tuile qui vient d'arriver à l'écran (1 : posée). Tant qu'elle monte, la carte se redessine. */
  fondu(source: Source): number {
    const t = this.textures.get(source);
    if (t === undefined || !this.anime) return 1;
    const p = (performance.now() - t.depuis) / FONDU_MS;
    if (p >= 1) return 1;
    this.relancerApres(0);
    return p * p * (3 - 2 * p);
  }

  /** Vrai si la carte a bougé il y a moins de 200 ms. */
  private enMouvement(): boolean {
    return performance.now() - this.dernierMouvement < 200;
  }

  private prevoirEnvoi(delai: number): void {
    if (this.dort || this.envoiPrevu !== 0 || this.aEnvoyer.length === 0) return;
    const lancer = () => {
      this.envoiPrevu = 0;
      this.envoyerDAvance();
    };
    this.envoiPrevu = window.setTimeout(() => {
      if ('requestIdleCallback' in window) this.envoiPrevu = requestIdleCallback(lancer, { timeout: 1000 });
      else lancer();
    }, delai);
  }

  /** Demande à la carte de se redessiner (une tuile refusée en mouvement, ou arrivée d'avance). Le rappel de perte du
   *  contexte sert aussi à ça : appelé avec l'état actuel, il ne change rien d'autre que redessiner. */
  private relancerApres(delai: number): void {
    if (this.dort || this.relance !== 0) return;
    this.relance = window.setTimeout(() => {
      this.relance = 0;
      if (!this.perdu) this.surPerte(false);
    }, delai);
  }

  /** Un envoi d'avance, si la carte est immobile ; sinon plus tard. */
  private envoyerDAvance(): void {
    if (this.perdu || this.dort) return;
    if (this.enMouvement()) return this.prevoirEnvoi(250);
    while (this.aEnvoyer.length > 0) {
      const image = this.aEnvoyer.shift()!;
      // Déjà envoyée, ou libérée entre-temps par la réserve des images fusionnées (largeur 0).
      if (this.textures.has(image) || image.width === 0) continue;
      // D1317 : un envoi d'avance ne chasse jamais une texture : il garde un dixième de la réserve libre, sinon il attend.
      const octets = Math.round(image.width * image.height * 4 * 1.34);
      if (this.octets + octets > REGLAGES[this.qualite].reserveMo * 1024 * 1024 * 0.9) {
        this.aEnvoyer.unshift(image);
        return this.prevoirEnvoi(1000);
      }
      if (this.envoyer(image, image.width, image.height)) {
        this.envoisDAvance += 1;
        // La tuile attendait peut-être à l'écran (remplacée par sa version moins fine) : la carte se redessine.
        this.relancerApres(0);
      }
      break;
    }
    this.prevoirEnvoi(16);
  }

  /** Envoie une image à la carte graphique, avec ses versions réduites et le filtrage de la qualité. */
  private envoyer(source: Source, w: number, h: number): boolean {
    return chrono('envoi de texture', () => this.envoyerTexture(source, w, h));
  }
  private envoyerTexture(source: Source, w: number, h: number): boolean {
    const octets = Math.round(w * h * 4 * 1.34);
    const gl = this.gl;
    const tex = gl.createTexture();
    if (tex === null) return false;
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, source);
    gl.generateMipmap(gl.TEXTURE_2D);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    const biais = REGLAGES[this.qualite].anisotropie;
    if (this.aniso !== null && biais > 1) {
      gl.texParameterf(gl.TEXTURE_2D, this.aniso.TEXTURE_MAX_ANISOTROPY_EXT, Math.min(biais, this.anisoMax));
    }
    if (source instanceof ImageBitmap) source.close();
    this.textures.set(source, { tex, octets, vue: this.image, depuis: performance.now() });
    this.octets += octets;
    this.liberer();
    return true;
  }

  /** Les textures les plus anciennes partent quand la réserve de la qualité est dépassée (jamais celles de l'image). */
  private liberer(): void {
    const max = REGLAGES[this.qualite].reserveMo * 1024 * 1024;
    if (this.octets <= max) return;
    const anciennes = [...this.textures.entries()].filter(([, t]) => t.vue < this.image).sort((a, b) => a[1].vue - b[1].vue);
    for (const [source, t] of anciennes) {
      if (this.octets <= max) break;
      this.gl.deleteTexture(t.tex);
      this.textures.delete(source);
      this.octets -= t.octets;
    }
  }

  /** Pose les morceaux, dans l'ordre, sur le fond de la carte. */
  dessiner(poses: Pose[], largeur: number, hauteur: number, finesse: number, vue: Vue | null = null): void {
    this.vue = vue;
    chrono('dessin WebGL', () => this.poserTout(poses, largeur, hauteur, finesse));
  }

  /** Le temps entre deux images animées : selon la qualité, plus long sans joueur devant ou si la machine peine. D1757 : 30 images
   *  par seconde au plus à l'arrêt (chaque image oblige le navigateur à recomposer toute la page, bien plus cher que le dessin) ;
   *  en mouvement, la carte se redessine à chaque image de l'écran, comme avant. */
  private get pas(): number {
    const base = this.qualite === 'basse' ? 50 : 33;
    const lent = [0, 50, 66, 100][this.palier];
    const endormie = performance.now() - this.derniereActivite > 90_000 || !document.hasFocus() ? 50 : 0;
    return Math.max(base, lent, endormie);
  }

  /** Entre deux images, rien ne tourne : le navigateur n'est réveillé que pour dessiner. */
  private prevoir(): void {
    if (this.dort || this.trame !== 0 || this.attente !== 0) return;
    const reste = this.pas - (performance.now() - this.derniereTrame) - 10;
    if (reste < 4) this.trame = requestAnimationFrame(this.boucle);
    else {
      this.attente = window.setTimeout(() => {
        this.attente = 0;
        this.trame = requestAnimationFrame(this.boucle);
      }, reste);
    }
  }
  private boucle = (): void => {
    this.trame = 0;
    this.surveiller(performance.now() - this.derniereTrame);
    this.recomposer();
  };
  private arreterBoucle(): void {
    cancelAnimationFrame(this.trame);
    clearTimeout(this.attente);
    this.trame = 0;
    this.attente = 0;
  }

  /** D1757 : le processeur ne suit pas (la plupart des images arrivent bien après l'heure) : les animations ralentissent d'un cran. */
  private surveiller(ecart: number): void {
    const pas = this.pas;
    if (this.palier >= 3 || document.hidden || !document.hasFocus() || ecart > 1000) return;
    this.rythme[0] += 1;
    if (ecart > pas * 1.7) this.rythme[1] += 1;
    if (this.rythme[0] < 90) return;
    if (this.rythme[1] > 45) this.palier += 1;
    this.rythme = [0, 0];
  }
  private rythme: [number, number] = [0, 0];
  private attente = 0;

  /** Une image animée de plus, sur le terrain déjà posé. */
  private recomposer(): void {
    if (this.perdu || this.dort || this.surface === null || this.derniere === null || this.vue === null) return;
    if (!this.surface.vivante) return this.relancerApres(120);
    if (!this.surPose) return this.relancerApres(0);
    const { finesse } = this.derniere;
    const maintenant = performance.now();
    this.derniereTrame = maintenant;
    const temps = this.anime ? (maintenant - this.naissance) / 1000 + 40 : 40;
    this.mesurer(() => {
      this.surface!.composer(this.vue!, temps, finesse, this.anime && this.palier < 2 && this.qualite !== 'basse');
      this.surface!.poserLumieres(this.vue!, finesse);
      this.surface!.poserDangers(this.dangers, this.vue!, temps, finesse);
    });
    if (this.anime) this.prevoir();
    else this.arreterBoucle();
    if (!this.anime && this.surface.attend) this.relancerApres(150);
  }

  /** Une image sur cinq est chronométrée par la carte graphique elle-même ; trop lente, la carte s'allège toute seule. */
  private mesurer(dessin: () => void): void {
    const gl = this.gl;
    const c = this.chrono;
    this.numeroTrame += 1;
    if (c === null) return dessin();
    if (c.enCours !== null) {
      if (gl.getQueryParameter(c.enCours, gl.QUERY_RESULT_AVAILABLE)) {
        if (!gl.getParameter(c.ext.GPU_DISJOINT_EXT)) this.durees.push((gl.getQueryParameter(c.enCours, gl.QUERY_RESULT) as number) / 1e6);
        gl.deleteQuery(c.enCours);
        c.enCours = null;
        if (this.durees.length >= 24) {
          const tri = this.durees.sort((a, b) => a - b);
          this.coutMs = tri[tri.length >> 1];
          this.durees = [];
          const budget = [6, 9, 12, Infinity][this.palier];
          if (this.coutMs > budget) this.palier += 1;
        }
      }
      return dessin();
    }
    if (this.numeroTrame % 5 !== 0) return dessin();
    c.enCours = gl.createQuery();
    if (c.enCours === null) return dessin();
    gl.beginQuery(c.ext.TIME_ELAPSED_EXT, c.enCours);
    dessin();
    gl.endQuery(c.ext.TIME_ELAPSED_EXT);
  }
  /** Vrai si le terrain de la dernière image est dans l'image cachée (sinon il est allé droit à l'écran). */
  private surPose = false;

  private poserTout(poses: Pose[], largeur: number, hauteur: number, finesse: number): void {
    if (this.perdu || this.programme === null) return;
    this.derniere = { poses, largeur, hauteur, finesse };
    // La carte bouge si la place du premier morceau a changé depuis l'image d'avant.
    const p0 = poses[0];
    const signature = p0 ? `${p0.x.toFixed(1)},${p0.y.toFixed(1)},${p0.w.toFixed(1)}` : '';
    if (signature !== this.signature) {
      this.signature = signature;
      this.dernierMouvement = performance.now();
      this.derniereActivite = this.dernierMouvement;
    }
    const gl = this.gl;
    const w = Math.round(largeur * finesse);
    const h = Math.round(hauteur * finesse);
    if (this.toile.width !== w || this.toile.height !== h) {
      this.toile.width = w;
      this.toile.height = h;
    }
    this.surPose = this.vue !== null && this.surface !== null && this.surface.vivante;
    if (this.surPose) this.surface!.viserTerrain(w, h);
    else gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(0, 0, w, h);
    gl.clearColor(4 / 255, 12 / 255, 24 / 255, 1);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.useProgram(this.programme);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.tampon);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    gl.uniform2f(this.uEcran, largeur, hauteur);
    // Dans l'image cachée, le terrain reste de jour : le décor animé pose l'ombre lui-même.
    const [milieu, part] = this.eclairage === null || this.surPose || this.vue === null ? [0, 0] : this.eclairage.ombre();
    gl.uniform3f(this.uOmbre, ((milieu % 1) + 1) % 1, part, part > 0 ? 1 : 0);
    gl.uniform3f(this.uCoin, this.vue?.x ?? 0, this.vue?.y ?? 0, this.vue?.echelle ?? 1);
    gl.activeTexture(gl.TEXTURE0);
    for (const p of poses) {
      const t = this.textures.get(p.source);
      if (t === undefined) continue;
      t.vue = this.image;
      gl.bindTexture(gl.TEXTURE_2D, t.tex);
      gl.uniform4f(this.uRect, p.x, p.y, p.w, p.h);
      gl.uniform1f(this.uAlpha, p.alpha);
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    }
    this.recomposer();
  }

  /** Mémoire vidéo prise par les textures, en Mo (pour le compteur [F3]). */
  get memoireMo(): number {
    return Math.round(this.octets / (1024 * 1024));
  }

  /** La dernière image, redessinée et copiée dans une toile 2D (essais : comparer au canevas 2D). */
  instantane(): HTMLCanvasElement | null {
    if (this.derniere === null) return null;
    const { poses, largeur, hauteur, finesse } = this.derniere;
    this.dessiner(poses, largeur, hauteur, finesse, this.vue);
    const copie = document.createElement('canvas');
    copie.width = this.toile.width;
    copie.height = this.toile.height;
    copie.getContext('2d')?.drawImage(this.toile, 0, 0);
    return copie;
  }

  detruire(): void {
    this.arreterEcoute();
    if (repond === this) {
      quiALesTextures(null);
      repond = null;
    }
    for (const geste of ['pointermove', 'pointerdown', 'keydown'] as const) window.removeEventListener(geste, this.reveiller);
    this.arreterBoucle();
    this.surface?.detruire();
    this.surface = null;
    clearTimeout(this.envoiPrevu);
    clearTimeout(this.relance);
    if ('cancelIdleCallback' in window) cancelIdleCallback(this.envoiPrevu);
    this.aEnvoyer = [];
    this.toile.removeEventListener('webglcontextlost', this.perte);
    this.toile.removeEventListener('webglcontextrestored', this.retour);
    for (const t of this.textures.values()) this.gl.deleteTexture(t.tex);
    this.textures.clear();
    this.octets = 0;
    this.gl.getExtension('WEBGL_lose_context')?.loseContext();
  }
}

function taille(source: Source): [number, number] {
  if (source instanceof HTMLImageElement) return [source.naturalWidth, source.naturalHeight];
  return [source.width, source.height];
}
