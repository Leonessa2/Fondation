// D1750 (vue Surface vivante) : la passe animée de la carte, au-dessus du terrain posé par terrain-gl.ts.
// Le terrain (les tuiles) est gardé dans une image cachée, redessinée seulement quand la carte bouge ou qu'une tuile arrive ;
// chaque image animée ne coûte qu'un rectangle plein écran (decor.ts) et un petit carré par danger visible (dangers.ts).
// Rien ne passe par Svelte ni par le serveur.

import { BOURBES, type Bourbe, type Ciel, type Matiere, type Mer } from '../matiere-carte';
import type { Eclairage } from '../eclipse';
import { BRUIT, COTE_BRUIT, HASARD_GLSL, SOMMETS_PLEIN, VAGUES } from './commun';
import { DECOR } from './decor';
import { LUMIERES, SOMMETS_LUMIERES } from './eclipse-gl';

/** Où est la planète à l'écran : l'unité au coin haut gauche, et les pixels CSS par unité. */
export interface Vue {
  x: number;
  y: number;
  echelle: number;
}

export interface DangerPose {
  id: string;
  sorte: string;
  point: [number, number];
  rayon: number;
}

const MONDE: [number, number] = [4800, 3000];
const MERS: Record<Mer, number> = { eau: 0, sable: 1, lave: 2, boue: 3 };
/** Les programmes des dangers (dangers.ts), chargés au premier danger ; et ce que chacun déborde de son rayon. */
const SANS_LUEUR = [0, 0, 0, 0] as const;

export interface Effets {
  sources: Record<string, string>;
  marges: Record<string, number>;
  marge: number;
  lueurs: Record<string, [number, number, number, number]>;
}

interface Programme {
  p: WebGLProgram;
  pret: boolean;
  rate: boolean;
  u: Map<string, WebGLUniformLocation | null>;
}

/** Combien de fois la houle se répète sur la planète : toujours un nombre entier, pour boucler sans couture. */
function repetitions(k: number): [number, number] {
  if (k <= -2) return [2, 1];
  if (k === -1) return [4, 3];
  return [8 * 2 ** k, 5 * 2 ** k];
}

export class SurfaceGL {
  private decor: Programme;
  private dangers = new Map<string, Programme>();
  private enPreparation: Programme | null = null;
  private bruit: WebGLTexture;
  private vagues: WebGLTexture;
  /** Les bruits pas encore calculés : leur programme se prépare hors du fil du jeu, la carte s'anime dès qu'ils y sont. */
  private aFabriquer: { x: Programme; tex: WebGLTexture }[] = [];
  private terrain: WebGLTexture;
  private cadre: WebGLFramebuffer;
  private taille: [number, number] = [0, 0];
  private matiere: WebGLTexture | null = null;
  private cleMatiere = '';
  private arriveeMatiere = 0;
  /** La carte des matières qui attend que l'eau se calme, et l'instant où elle est arrivée. */
  private suivante: Matiere | null = null;
  private releve = 0;
  private mer: Mer = 'eau';
  private ciel: Ciel = { nuages: [1, 1, 1], part: 1 };
  private parallele: { COMPLETION_STATUS_KHR: number } | null;
  effets: Effets | null = null;
  /** D1755 : l'ombre d'une éclipse et ce qui s'allume dedans ; nul : plein jour partout. */
  eclairage: Eclairage | null = null;
  /** D1757 : les animations sont coupées : aucun fondu, et l'image sera redemandée si un programme se préparait encore. */
  fixe = false;
  attend = false;
  private lumieres: Programme | null = null;
  private arriveeOmbre = 0;
  private marais: WebGLTexture | null = null;
  bourbe: Bourbe = BOURBES.teide;

  constructor(
    private gl: WebGL2RenderingContext,
    private coins: WebGLBuffer,
    aniso: EXT_texture_filter_anisotropic | null,
  ) {
    this.parallele = gl.getExtension('KHR_parallel_shader_compile') as { COMPLETION_STATUS_KHR: number } | null;
    this.bruit = this.promettre(BRUIT, aniso);
    this.vagues = this.promettre(VAGUES, aniso);
    this.decor = this.compiler(DECOR);
    this.terrain = gl.createTexture()!;
    this.cadre = gl.createFramebuffer()!;
  }

  private compiler(pixels: string, sommets = SOMMETS_PLEIN): Programme {
    const gl = this.gl;
    const p = gl.createProgram()!;
    for (const [sorte, code] of [[gl.VERTEX_SHADER, sommets], [gl.FRAGMENT_SHADER, pixels]] as const) {
      const s = gl.createShader(sorte)!;
      gl.shaderSource(s, code);
      gl.compileShader(s);
      gl.attachShader(p, s);
    }
    gl.bindAttribLocation(p, 0, 'aCoin');
    gl.linkProgram(p);
    return { p, pret: false, rate: false, u: new Map() };
  }

  /** Vrai quand le programme peut servir. Sa préparation se fait hors du fil du jeu si le navigateur le permet. */
  private pret(x: Programme): boolean {
    if (x.pret) return true;
    if (x.rate) return false;
    const gl = this.gl;
    if (this.parallele !== null && !gl.getProgramParameter(x.p, this.parallele.COMPLETION_STATUS_KHR)) return false;
    if (!gl.getProgramParameter(x.p, gl.LINK_STATUS)) {
      x.rate = true;
      if (import.meta.env.DEV) {
        const erreurs = (gl.getAttachedShaders(x.p) ?? []).map((s) => gl.getShaderInfoLog(s)).join('\n');
        console.error('programme de la carte refusé :', erreurs, gl.getProgramInfoLog(x.p));
      }
      return false;
    }
    x.pret = true;
    return true;
  }

  private u(x: Programme, nom: string): WebGLUniformLocation | null {
    let l = x.u.get(nom);
    if (l === undefined) x.u.set(nom, (l = this.gl.getUniformLocation(x.p, nom)));
    return l;
  }

  private rectangle(combien = 1): void {
    const gl = this.gl;
    gl.bindBuffer(gl.ARRAY_BUFFER, this.coins);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    if (combien === 1) gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    else gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, combien);
  }

  /** Une texture de bruit, calculée une fois par la carte graphique (`fabriquer`). */
  private promettre(code: string, aniso: EXT_texture_filter_anisotropic | null): WebGLTexture {
    const gl = this.gl;
    const x = this.compiler(code);
    const tex = gl.createTexture()!;
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texStorage2D(gl.TEXTURE_2D, 10, gl.RGBA8, COTE_BRUIT, COTE_BRUIT);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.REPEAT);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.REPEAT);
    if (aniso !== null) gl.texParameterf(gl.TEXTURE_2D, aniso.TEXTURE_MAX_ANISOTROPY_EXT, 4);
    this.aFabriquer.push({ x, tex });
    return tex;
  }
  /** Calcule les bruits dont le programme est prêt ; vrai quand il n'en manque plus. */
  private fabriquer(): boolean {
    const gl = this.gl;
    this.aFabriquer = this.aFabriquer.filter(({ x, tex }) => {
      if (!this.pret(x) && !x.rate) return true;
      const cadre = gl.createFramebuffer();
      gl.bindFramebuffer(gl.FRAMEBUFFER, cadre);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
      gl.viewport(0, 0, COTE_BRUIT, COTE_BRUIT);
      gl.disable(gl.BLEND);
      gl.useProgram(x.p);
      this.rectangle();
      gl.enable(gl.BLEND);
      gl.bindFramebuffer(gl.FRAMEBUFFER, null);
      gl.deleteFramebuffer(cadre);
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, tex);
      gl.generateMipmap(gl.TEXTURE_2D);
      gl.deleteProgram(x.p);
      return false;
    });
    return this.aFabriquer.length === 0;
  }

  /** De quoi sont faits la mer et le ciel de la planète montrée. */
  regler(mer: Mer, ciel: Ciel): void {
    this.mer = mer;
    this.ciel = ciel;
  }

  /** La carte des matières ; nulle : le terrain reste immobile. */
  poserMatiere(m: Matiere | null, releve = false): void {
    const gl = this.gl;
    if (m === null) {
      if (this.matiere !== null) gl.deleteTexture(this.matiere);
      this.matiere = this.suivante = null;
      this.cleMatiere = '';
      return;
    }
    if (m.cle === this.cleMatiere) {
      // Revenue à la même marée avant l'échange : l'eau repart d'où elle en était.
      if (this.suivante !== null) this.arriveeMatiere = performance.now() - Math.max(0, 900 - (performance.now() - this.releve));
      this.suivante = null;
      return;
    }
    // Une autre marée ou une autre saison de la même planète : l'eau se calme, la carte change, l'eau repart (l'image de l'eau
    // se fond en 2,5 s, Planete.svelte). Changer d'un coup faisait sauter l'écume et les reflets.
    if (!releve && !this.fixe && this.matiere !== null && this.cleMatiere.split('/')[0] === m.cle.split('/')[0]) {
      if (this.suivante === null) this.releve = performance.now();
      this.suivante = m;
      return;
    }
    this.suivante = null;
    if (this.matiere !== null) gl.deleteTexture(this.matiere);
    this.matiere = gl.createTexture();
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.matiere);
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, m.largeur, m.hauteur, 0, gl.RGBA, gl.UNSIGNED_BYTE, m.donnees);
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
    gl.generateMipmap(gl.TEXTURE_2D);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.REPEAT);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.REPEAT);
    this.cleMatiere = m.cle;
    this.arriveeMatiere = 0;
  }

  /** D1756 (essai) : où sont les marais, case par case de 10 unités (255 : marais) ; nul : ils ne se dessinent pas. */
  poserMarais(cases: Uint8Array | null): void {
    const gl = this.gl;
    if (this.marais !== null) gl.deleteTexture(this.marais);
    this.marais = null;
    if (cases === null) return;
    this.marais = gl.createTexture();
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.marais);
    gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.R8, 480, 300, 0, gl.RED, gl.UNSIGNED_BYTE, adoucir(cases, 480, 300));
    gl.pixelStorei(gl.UNPACK_ALIGNMENT, 4);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.REPEAT);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.REPEAT);
  }

  /** Vrai s'il y a de quoi animer. */
  get vivante(): boolean {
    return this.matiere !== null && this.pret(this.decor) && this.fabriquer();
  }

  /** L'image cachée où poser le terrain, à cette taille. À appeler avant de dessiner les tuiles. */
  viserTerrain(w: number, h: number): void {
    const gl = this.gl;
    if (this.taille[0] !== w || this.taille[1] !== h) {
      this.taille = [w, h];
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, this.terrain);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, w, h, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      gl.bindFramebuffer(gl.FRAMEBUFFER, this.cadre);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, this.terrain, 0);
    }
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.cadre);
  }

  private lier(x: Programme): void {
    const gl = this.gl;
    gl.useProgram(x.p);
    for (const [i, nom, tex] of [[0, 'uTerrain', this.terrain], [1, 'uMatiere', this.matiere], [2, 'uBruit', this.bruit], [3, 'uVagues', this.vagues], [4, 'uMarais', this.marais ?? this.matiere]] as const) {
      const l = this.u(x, nom);
      if (l === null) continue;
      gl.activeTexture(gl.TEXTURE0 + i);
      gl.bindTexture(gl.TEXTURE_2D, tex);
      gl.uniform1i(l, i);
    }
    gl.activeTexture(gl.TEXTURE0);
  }

  /** Le décor animé, à l'écran. `temps` en secondes, `finesse` en points de la toile par pixel CSS, `voile` : les nuages vus de haut. */
  composer(vue: Vue, temps: number, finesse: number, nuages: boolean): void {
    const gl = this.gl;
    const [w, h] = this.taille;
    const x = this.decor;
    const calme = this.suivante === null ? 1 : 1 - (performance.now() - this.releve) / 900;
    if (this.suivante !== null && calme <= 0) this.poserMatiere(this.suivante, true);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(0, 0, w, h);
    gl.disable(gl.BLEND);
    this.lier(x);
    const echelle = vue.echelle * finesse;
    gl.uniform4f(this.u(x, 'uVue'), vue.x, vue.y, w / echelle, h / echelle);
    gl.uniform2f(this.u(x, 'uPixel'), 1 / w, 1 / h);
    gl.uniform1f(this.u(x, 'uEchelle'), echelle);
    gl.uniform1f(this.u(x, 'uTemps'), temps);
    // La houle garde la même taille à l'écran à tous les zooms : deux octaves voisines se relaient.
    const n = Math.max(-2, Math.log2((600 * echelle) / 512));
    const k = Math.floor(n);
    const [ax, ay] = repetitions(k);
    const [bx, by] = repetitions(k + 1);
    gl.uniform4f(this.u(x, 'uRep'), ax, ay, bx, by);
    gl.uniform1f(this.u(x, 'uOctave'), n - k);
    const niveau = (rep: number) => Math.max(0, Math.log2((512 * rep) / (echelle * MONDE[0])));
    gl.uniform2f(this.u(x, 'uNiveau'), niveau(ax), niveau(bx));
    this.attend = false;
    if (this.arriveeMatiere === 0) this.arriveeMatiere = this.fixe ? 1 : performance.now();
    gl.uniform1f(this.u(x, 'uForce'), this.fixe ? 1 : Math.min(1, (performance.now() - this.arriveeMatiere) / 900) * (calme > 0 ? calme : 1));
    this.uniOmbre(x);
    gl.uniform1i(this.u(x, 'uBourbe'), this.marais === null ? 0 : 1);
    for (const [i, nom] of (['uVase', 'uHerbe', 'uFlaque'] as const).entries()) gl.uniform3f(this.u(x, nom), this.bourbe[i][0] / 255, this.bourbe[i][1] / 255, this.bourbe[i][2] / 255);
    gl.uniform1i(this.u(x, 'uMer'), MERS[this.mer]);
    gl.uniform3f(this.u(x, 'uNuage'), ...this.ciel.nuages);
    gl.uniform1f(this.u(x, 'uPart'), nuages ? this.ciel.part : 0);
    // De haut (K), on voit les nuages ; ils s'ouvrent quand on descend.
    gl.uniform1f(this.u(x, 'uVoile'), Math.max(0, Math.min(1, (0.62 - vue.echelle) / 0.3)));
    this.rectangle();
    gl.enable(gl.BLEND);
  }

  private uniOmbre(x: Programme): void {
    const e = this.eclairage;
    const [milieu, part] = e === null ? [0, 0] : e.ombre();
    // Elle vient en fondu : la carte montre d'abord le terrain simple, le temps que les programmes soient prêts.
    if (e === null) this.arriveeOmbre = 0;
    else if (this.arriveeOmbre === 0) this.arriveeOmbre = performance.now();
    this.gl.uniform3f(this.u(x, 'uOmbre'), ((milieu % 1) + 1) % 1, part, e === null ? 0 : this.fixe ? 1 : Math.min(1, (performance.now() - this.arriveeOmbre) / 1200));
  }

  /** Les lumières des lieux habités, toutes en un seul dessin. Elles s'ajoutent au terrain, dans l'ombre seulement. */
  poserLumieres(vue: Vue, finesse: number): void {
    const e = this.eclairage;
    if (e === null || e.lumieres.length === 0 || e.ombre()[1] <= 0) return;
    this.lumieres ??= this.compiler(LUMIERES(HASARD_GLSL), SOMMETS_LUMIERES);
    const x = this.lumieres;
    if (!this.pret(x)) {
      this.attend = true;
      return;
    }
    const gl = this.gl;
    const [w, h] = this.taille;
    const echelle = vue.echelle * finesse;
    const place = (v: number, coin: number, cote: number, monde: number) => {
      const milieu = coin + cote / echelle / 2;
      return (((((v - milieu + monde / 2) % monde) + monde) % monde) - monde / 2 + milieu - coin) * echelle;
    };
    const lieux: number[] = [];
    for (const l of e.lumieres) {
      const cx = place(l.point[0], vue.x, w, MONDE[0]);
      const cy = place(l.point[1], vue.y, h, MONDE[1]);
      const demi = l.rayon * 1.7 * echelle;
      if (cx < -demi || cy < -demi || cx > w + demi || cy > h + demi) continue;
      lieux.push(cx, cy, l.rayon, l.sorte + (((l.point[0] * 0.0137 + l.point[1] * 0.0291) % 1) * 0.98 + 0.01));
      if (lieux.length === 96 * 4) break;
    }
    if (lieux.length === 0) return;
    this.lier(x);
    gl.uniform4fv(this.u(x, 'uLieux[0]'), lieux);
    gl.uniform2f(this.u(x, 'uToile'), w, h);
    gl.uniform1f(this.u(x, 'uFin'), finesse);
    gl.uniform3f(this.u(x, 'uVue'), vue.x, vue.y, echelle);
    this.uniOmbre(x);
    gl.enable(gl.BLEND);
    this.rectangle(lieux.length / 4);
  }

  /** Les dangers visibles, chacun dans son carré. */
  poserDangers(liste: DangerPose[], vue: Vue, temps: number, finesse: number): void {
    const effets = this.effets;
    if (effets === null || liste.length === 0) return;
    const gl = this.gl;
    const [w, h] = this.taille;
    const echelle = vue.echelle * finesse;
    gl.enable(gl.BLEND);
    for (const d of liste) {
      const code = effets.sources[d.sorte];
      if (code === undefined) continue;
      const r = d.rayon * echelle;
      const marge = effets.marges[d.sorte] ?? effets.marge;
      const demi = r * marge;
      // La planète boucle : au plus près du milieu de l'écran.
      const place = (v: number, coin: number, cote: number, monde: number) => {
        const milieu = coin + cote / echelle / 2;
        return (((((v - milieu + monde / 2) % monde) + monde) % monde) - monde / 2 + milieu - coin) * echelle;
      };
      const cx = place(d.point[0], vue.x, w, MONDE[0]);
      const cy = place(d.point[1], vue.y, h, MONDE[1]);
      if (cx < -demi || cy < -demi || cx > w + demi || cy > h + demi) continue;
      let x = this.dangers.get(d.sorte);
      if (x === undefined) {
        // Une seule sorte se prépare à la fois : tout préparer d'un coup retardait les images.
        if (this.enPreparation !== null && !this.enPreparation.rate && !this.pret(this.enPreparation)) {
          this.attend = true;
          continue;
        }
        this.dangers.set(d.sorte, (x = this.enPreparation = this.compiler(code)));
      }
      if (!this.pret(x)) {
        this.attend ||= !x.rate;
        continue;
      }
      const x0 = Math.floor(cx - demi), y0 = Math.floor(cy - demi), cote = Math.ceil(demi * 2);
      gl.viewport(x0, h - y0 - cote, cote, cote);
      this.lier(x);
      gl.uniform4f(this.u(x, 'uCarre'), x0, y0, cote, cote);
      gl.uniform3f(this.u(x, 'uCentre'), cx, cy, r);
      gl.uniform2f(this.u(x, 'uPixel'), 1 / w, 1 / h);
      gl.uniform3f(this.u(x, 'uVue'), vue.x, vue.y, echelle);
      gl.uniform1f(this.u(x, 'uTemps'), temps);
      gl.uniform1f(this.u(x, 'uGraine'), graineDe(d.id));
      gl.uniform1f(this.u(x, 'uFinesse'), finesse);
      this.uniOmbre(x);
      gl.uniform1i(this.u(x, 'uMer'), MERS[this.mer]);
      gl.uniform1f(this.u(x, 'uMarge'), marge);
      gl.uniform4f(this.u(x, 'uLueur'), ...(effets.lueurs[d.sorte] ?? SANS_LUEUR));
      this.rectangle();
    }
    gl.viewport(0, 0, w, h);
  }

  /** Vrai si toutes les sortes demandées sont prêtes (essais). */
  dangersPrets(sortes: string[]): boolean {
    return sortes.every((s) => {
      const x = this.dangers.get(s);
      return x !== undefined && (x.pret || x.rate);
    });
  }

  detruire(): void {
    const gl = this.gl;
    for (const t of [this.bruit, this.vagues, this.terrain, this.matiere, this.marais]) if (t !== null) gl.deleteTexture(t);
    gl.deleteFramebuffer(this.cadre);
  }
}

/** Un flou 1-2-1 dans chaque sens, deux fois : le contour n'a plus de marches. La planète boucle. */
function adoucir(cases: Uint8Array, l: number, h: number): Uint8Array {
  let a = Float32Array.from(cases);
  for (let tour = 0; tour < 2; tour++) {
    const b = new Float32Array(a.length), c = new Float32Array(a.length);
    for (let y = 0; y < h; y++) for (let x = 0; x < l; x++) b[y * l + x] = (a[y * l + ((x + l - 1) % l)] + 2 * a[y * l + x] + a[y * l + ((x + 1) % l)]) / 4;
    for (let y = 0; y < h; y++) for (let x = 0; x < l; x++) c[y * l + x] = (b[((y + h - 1) % h) * l + x] + 2 * b[y * l + x] + b[((y + 1) % h) * l + x]) / 4;
    a = c;
  }
  return Uint8Array.from(a);
}

/** Deux dangers de la même sorte ne se ressemblent pas : chacun a son tirage, tiré de son nom. */
function graineDe(id: string): number {
  let g = 7;
  for (let i = 0; i < id.length; i++) g = (g * 31 + id.charCodeAt(i)) % 9973;
  return g / 9973;
}
