// Le terrain de la carte Planète, en calques (D1118) : les tuiles à poser pour l'image en cours, et le fondu des marées.
import type { VueBase } from '../../types/VueBase';
import { fondDe } from '../images-carte';
import type { Pose, Source, TerrainGL } from '../terrain-gl';
import {
  adresseFond,
  adresseTuile,
  aSesCalques,
  CALQUES,
  chargerManifeste,
  etatEau,
  GRILLES,
  imageFusionnee,
  quandUneImageArrive,
  resolutionPour,
  type Calque,
} from '../tuiles';

interface Contexte {
  readonly planete: string;
  readonly vue: VueBase;
  /** Ce que présente l'Aide de camp pendant la prise en main. */
  readonly presente: string | null;
  readonly maree: number;
  readonly guide: boolean;
  readonly largeur: number;
  readonly hauteur: number;
}

/** À créer pendant l'ouverture de la page. */
export function creerCalques(contexte: Contexte) {
  /** Chaque image qui finit de charger demande un nouveau dessin. */
  let arrivees = $state(0);
  const images: Record<string, HTMLImageElement> = {};
  function image(adresse: string): HTMLImageElement | null {
    let im = images[adresse];
    if (im === undefined) {
      im = new Image();
      im.decoding = 'async';
      im.onload = () => (arrivees += 1);
      im.src = adresse;
      images[adresse] = im;
    }
    return im.complete && im.naturalWidth > 0 ? im : null;
  }

  // D1118 : les cartes rendues au K421, en calques, quand le serveur les a.
  let manifestePret = $state(false);
  quandUneImageArrive(() => (arrivees += 1));
  void chargerManifeste().then(() => (manifestePret = true));
  const enCalques = $derived(manifestePret && aSesCalques(contexte.planete));
  /** Le changement de marée : l'eau d'avant s'efface en 2,5 s sous la nouvelle. */
  let eauAvant = $state<string | null>(null);
  let fonduEau = $state(1);
  let eauActuelle: string | null = null;
  $effect(() => {
    const etat = etatEau(contexte.vue.saison, contexte.vue.temps_maree);
    if (eauActuelle === null || eauActuelle === etat) {
      eauActuelle = etat;
      return;
    }
    eauAvant = eauActuelle;
    eauActuelle = etat;
    const debut = performance.now();
    let image = 0;
    const pas = (maintenant: number) => {
      fonduEau = Math.min(1, (maintenant - debut) / 2500);
      if (fonduEau < 1) image = requestAnimationFrame(pas);
      else eauAvant = null;
    };
    fonduEau = 0;
    image = requestAnimationFrame(pas);
    return () => cancelAnimationFrame(image);
  });

  /** Ce que montrent les calques : la saison, l'eau, et celle qui s'efface. */
  interface EtatsCalques {
    saison: string;
    eau: string;
    avant: string | null;
    fondu: number;
  }
  function etatsCalques(): EtatsCalques {
    const saison = contexte.vue.saison;
    // La démonstration de l'IA (D545) : la mer monte de la mi-marée à la marée A et redescend.
    if (contexte.presente === 'maree') return { saison, eau: etatEau(saison, 'a'), avant: etatEau(saison, 'mi'), fondu: contexte.maree };
    // Pendant la prise en main, la mer reste à mi-marée (PROVISOIRE Q-K207).
    if (contexte.guide) return { saison, eau: etatEau(saison, 'mi'), avant: null, fondu: 1 };
    return { saison, eau: etatEau(saison, contexte.vue.temps_maree), avant: eauAvant, fondu: fonduEau };
  }

  type AdresseDe = (calque: Calque, etat: string) => string | null;
  /** D1308 : un morceau de carte prêt à dessiner : ses quatre calques fusionnés (cache de tuiles.ts), celui de l'eau
   *  d'avant pendant le fondu de marée, et s'il couvre tout son carré (il a un sol). */
  type Morceau = { image: Source; avant: Source | null; plein: boolean; fondu: number };
  // D1311 : ce que l'image en cours pose, dans l'ordre, et si une image est posable à cette image (en WebGL, sa texture
  // doit être sur la carte graphique ; sinon la résolution d'en dessous la remplace, comme une tuile pas encore chargée).
  let posesCourantes: Pose[] = [];
  let pretCourant: (source: Source) => boolean = () => true;
  // D1751 : une tuile qui arrive se fond sur sa version moins fine (WebGL seulement).
  let fonduCourant: (source: Source) => number = () => 1;
  function poser(source: Source, x: number, y: number, w: number, h: number, alpha = 1): void {
    if (pretCourant(source)) posesCourantes.push({ source, x, y, w: w + 0.5, h: h + 0.5, alpha });
  }
  function morceau(e: EtatsCalques, adresseDe: AdresseDe): Morceau | null {
    const fusion = (eau: string) => imageFusionnee(CALQUES.map((calque) => adresseDe(calque, calque === 'eau' ? eau : e.saison)));
    const image = fusion(e.eau);
    if (image === null || !pretCourant(image)) return null;
    const avantBrut = e.avant !== null && e.fondu < 1 ? fusion(e.avant) : null;
    const avant = avantBrut !== null && pretCourant(avantBrut) ? avantBrut : null;
    return { image, avant, plein: adresseDe('sol', e.saison) !== null, fondu: avant === null ? fonduCourant(image) : 1 };
  }
  function poserMorceau(m: Morceau, e: EtatsCalques, x: number, y: number, w: number, h: number): void {
    if (m.avant !== null) {
      poser(m.avant, x, y, w, h);
      poser(m.image, x, y, w, h, e.fondu);
    } else poser(m.image, x, y, w, h, m.fondu);
  }

  /** D1118 : un exemplaire de la planète en calques : le fond entier, puis de près les tuiles K42, puis K421.
   *  D1308 (fluidité) : seule la résolution voulue est dessinée ; celles d'en dessous ne le sont que sous ses trous (tuiles
   *  pas encore prêtes), au lieu de trois couches de quatre calques les unes sur les autres à chaque image. */
  function dessinerCalques(x: number, y: number, tw: number, th: number, pxParU: number, e: EtatsCalques): void {
    // Le fond est toujours demandé, pour être prêt quand on s'éloigne.
    const { planete, vue, largeur, hauteur } = contexte;
    const fond = morceau(e, (calque, etat) => adresseFond(planete, calque, etat));
    type Case = { r: number; c: number; x: number; y: number; w: number; h: number; m: Morceau | null };
    // D1751 : les tuiles du milieu de l'écran sont demandées les premières.
    const loin = (k: Case) => Math.hypot(k.x + k.w / 2 - largeur / 2, k.y + k.h / 2 - hauteur / 2);
    const cases = (niveau: 'k42' | 'k421', garder: (r: number, c: number) => boolean = () => true): Case[] => {
      const { rangees, colonnes } = GRILLES[niveau];
      const cw = tw / colonnes;
      const ch = th / rangees;
      const liste: Case[] = [];
      const autour: [number, number][] = [];
      for (let r = 0; r < rangees; r++) {
        for (let c = 0; c < colonnes; c++) {
          const tx = x + c * cw;
          const ty = y + r * ch;
          if (!garder(r, c)) continue;
          if (tx > largeur || ty > hauteur || tx + cw < 0 || ty + ch < 0) {
            // D1309 : l'anneau d'une tuile autour de l'écran est chargé d'avance (sans être dessiné).
            if (tx <= largeur + cw && ty <= hauteur + ch && tx + 2 * cw >= 0 && ty + 2 * ch >= 0) autour.push([r, c]);
            continue;
          }
          liste.push({ r, c, x: tx, y: ty, w: cw, h: ch, m: null });
        }
      }
      liste.sort((a, b) => loin(a) - loin(b));
      for (const k of liste) k.m = morceau(e, (calque, etat) => adresseTuile(planete, niveau, calque, etat, k.r, k.c));
      for (const [r, c] of autour) imageFusionnee(CALQUES.map((calque) => adresseTuile(planete, niveau, calque, calque === 'eau' ? e.eau : e.saison, r, c)), true);
      return liste;
    };
    const resolution = resolutionPour(pxParU);
    const troue = (k: Case) => k.m === null || !k.m.plein || k.m.fondu < 1;
    let fines: Case[] = [];
    let dessous: Case[] = [];
    let fondUtile = resolution === 'fond';
    if (resolution !== 'fond') {
      fines = cases(resolution);
      const trous = fines.filter(troue);
      if (trous.length > 0 && resolution === 'k421') {
        // Sous une tuile K421 pas prête, la tuile K42 qui la contient (une K42 couvre 2 × 2 K421).
        const parents = new Set(trous.map((k) => `${k.r >> 1}_${k.c >> 1}`));
        dessous = cases('k42', (r, c) => parents.has(`${r}_${c}`));
        fondUtile = dessous.some(troue);
      } else fondUtile = trous.length > 0;
    }
    if (fondUtile) {
      if (fond !== null) poserMorceau(fond, e, x, y, tw, th);
      else {
        // Le temps que le fond arrive : l'aperçu embarqué, tiré de la même carte (D1567).
        const avant = fondDe(planete, vue.saison);
        const im = avant ? image(avant) : null;
        if (im) poser(im, x, y, tw, th);
      }
    }
    for (const k of [...dessous, ...fines]) if (k.m !== null) poserMorceau(k.m, e, k.x, k.y, k.w, k.h);
  }

  /** Commence une image : avec la carte graphique, seules les textures déjà envoyées se posent. */
  function ouvrir(gl: TerrainGL | null): void {
    pretCourant = gl ? (source) => gl.pret(source) : () => true;
    fonduCourant = gl ? (source) => gl.fondu(source) : () => 1;
    posesCourantes = [];
  }
  /** Finit l'image : ce qu'elle pose, dans l'ordre. */
  function fermer(): Pose[] {
    const poses = posesCourantes;
    posesCourantes = [];
    pretCourant = () => true;
    return poses;
  }

  return {
    image,
    poser,
    etatsCalques,
    dessinerCalques,
    ouvrir,
    fermer,
    redessiner: () => void (arrivees += 1),
    get arrivees() {
      return arrivees;
    },
    get enCalques() {
      return enCalques;
    },
    get fonduEau() {
      return fonduEau;
    },
  };
}
