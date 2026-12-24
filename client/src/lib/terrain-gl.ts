// D1310 (plan docs/PLAN-CARTE-WEBGL.md, lot W1) : le terrain de la carte Planète dessiné par la carte graphique (WebGL2).
// Même image que le canevas 2D (mêmes morceaux, mêmes places, même ordre), mais chaque morceau devient une texture avec
// ses versions réduites (mipmaps) et, si possible, un filtrage en biais (anisotrope) : plus de scintillement en reculant,
// et un glissement au rythme de l'écran. La carte choisit quoi poser (Planete.svelte) ; ce module ne fait que poser.

import { REGLAGES, type Qualite } from './qualite-carte';
import { quandUneFusionArrive } from './tuiles';
import { chrono } from './diagnostic-carte';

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
}

const SOMMETS = `#version 300 es
in vec2 aCoin;
uniform vec4 uRect;
uniform vec2 uEcran;
out vec2 vUv;
void main() {
  vec2 p = uRect.xy + aCoin * uRect.zw;
  vec2 c = p / uEcran * 2.0 - 1.0;
  gl_Position = vec4(c.x, -c.y, 0.0, 1.0);
  vUv = aCoin;
}`;

const PIXELS = `#version 300 es
precision highp float;
in vec2 vUv;
uniform sampler2D uImage;
uniform float uAlpha;
out vec4 couleur;
void main() {
  couleur = texture(uImage, vUv) * uAlpha;
}`;

/** Au plus tant d'octets envoyés à la carte graphique par image (au moins un morceau passe toujours). */
const ENVOI_PAR_IMAGE = 12 * 1024 * 1024;

export class TerrainGL {
  private gl: WebGL2RenderingContext;
  private programme: WebGLProgram | null = null;
  private tampon: WebGLBuffer | null = null;
  private uRect: WebGLUniformLocation | null = null;
  private uEcran: WebGLUniformLocation | null = null;
  private uAlpha: WebGLUniformLocation | null = null;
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
  /** Pour le compteur [F3] : envois à la carte graphique (pendant un mouvement / d'avance), depuis le début. */
  envoisEnMouvement = 0;
  envoisDAvance = 0;
  /** Vrai entre la perte du contexte (veille, pilote) et son retour. */
  perdu = false;
  qualite: Qualite;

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
    toile.addEventListener('webglcontextlost', this.perte);
    toile.addEventListener('webglcontextrestored', this.retour);
    this.preparer();
  }

  /** Le moteur sur cette toile, ou null si le navigateur n'a pas de WebGL2. */
  static creer(toile: HTMLCanvasElement, qualite: Qualite, surPerte: (perdu: boolean) => void): TerrainGL | null {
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
  }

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

  /** Vrai si la carte a bougé il y a moins de 200 ms. */
  private enMouvement(): boolean {
    return performance.now() - this.dernierMouvement < 200;
  }

  private prevoirEnvoi(delai: number): void {
    if (this.envoiPrevu !== 0 || this.aEnvoyer.length === 0) return;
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
    if (this.relance !== 0) return;
    this.relance = window.setTimeout(() => {
      this.relance = 0;
      if (!this.perdu) this.surPerte(false);
    }, delai);
  }

  /** Un envoi d'avance, si la carte est immobile ; sinon plus tard. */
  private envoyerDAvance(): void {
    if (this.perdu) return;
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
    this.textures.set(source, { tex, octets, vue: this.image });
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
  dessiner(poses: Pose[], largeur: number, hauteur: number, finesse: number): void {
    chrono('dessin WebGL', () => this.poserTout(poses, largeur, hauteur, finesse));
  }
  private poserTout(poses: Pose[], largeur: number, hauteur: number, finesse: number): void {
    if (this.perdu || this.programme === null) return;
    this.derniere = { poses, largeur, hauteur, finesse };
    // La carte bouge si la place du premier morceau a changé depuis l'image d'avant.
    const p0 = poses[0];
    const signature = p0 ? `${p0.x.toFixed(1)},${p0.y.toFixed(1)},${p0.w.toFixed(1)}` : '';
    if (signature !== this.signature) {
      this.signature = signature;
      this.dernierMouvement = performance.now();
    }
    const gl = this.gl;
    const w = Math.round(largeur * finesse);
    const h = Math.round(hauteur * finesse);
    if (this.toile.width !== w || this.toile.height !== h) {
      this.toile.width = w;
      this.toile.height = h;
    }
    gl.viewport(0, 0, w, h);
    gl.clearColor(4 / 255, 12 / 255, 24 / 255, 1);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.useProgram(this.programme);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.tampon);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    gl.uniform2f(this.uEcran, largeur, hauteur);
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
  }

  /** Mémoire vidéo prise par les textures, en Mo (pour le compteur [F3]). */
  get memoireMo(): number {
    return Math.round(this.octets / (1024 * 1024));
  }

  /** La dernière image, redessinée et copiée dans une toile 2D (essais : comparer au canevas 2D). */
  instantane(): HTMLCanvasElement | null {
    if (this.derniere === null) return null;
    const { poses, largeur, hauteur, finesse } = this.derniere;
    this.dessiner(poses, largeur, hauteur, finesse);
    const copie = document.createElement('canvas');
    copie.width = this.toile.width;
    copie.height = this.toile.height;
    copie.getContext('2d')?.drawImage(this.toile, 0, 0);
    return copie;
  }

  detruire(): void {
    this.arreterEcoute();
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
