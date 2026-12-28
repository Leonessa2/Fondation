// Le terrain de la carte Planète sur la carte graphique (D1311) : sa toile, sa qualité, et ce qui l'anime (eau, marais,
// dangers, éclipse). Sans WebGL2, `qualite` vaut « 2d » et la page dessine tout elle-même.
import { untrack } from 'svelte';
import type { Danger } from '../../types/Danger';
import type { VueBase } from '../../types/VueBase';
import { heure, jeu } from '../base.svelte';
import { coucheVisible, type Couche, type Point } from '../carte';
import { eclipses, ombre, type Lumiere } from '../eclipse';
import { chargerMatiere, cielDe, merDe } from '../matiere-carte';
import { choisir as choisirQualite, choix as choixQualite, descendre, FENETRE_IMAGES, qualite as qualiteDepart, SEUIL_LENT_MS, type Choix, type Qualite } from '../qualite-carte';
import { reglages } from '../reglages.svelte';
import { TerrainGL } from '../terrain-gl';

interface Contexte {
  readonly planete: string;
  readonly vue: VueBase;
  /** Ce que présente l'Aide de camp pendant la prise en main. */
  readonly presente: string | null;
  readonly maree: number;
  readonly guide: boolean;
  readonly enCalques: boolean;
  readonly dangersCarte: Danger[];
  readonly versSurgis: NonNullable<VueBase['vers']>;
  readonly lieux: { couche: Couche; point: Point; infra?: unknown }[];
  /** La carte bouge (geste, zoom ou voyage). */
  readonly bouge: boolean;
  sorteDanger(sorte: string): { rayon_u: number } | undefined;
  redessiner(): void;
}

export type Terrain = ReturnType<typeof creerTerrain>;

/** À créer pendant l'ouverture de la page. */
export function creerTerrain(contexte: Contexte) {
  let cadre = $state<HTMLElement | null>(null);
  let qualite = $state<Qualite>(qualiteDepart());
  let moteur: TerrainGL | null = null;
  let actif = $state(false);
  $effect(() => {
    const t = cadre;
    if (t === null) return;
    const m = untrack(() => TerrainGL.ouvrir(t, contexte.planete, qualite, (perdu) => {
      actif = !perdu;
      contexte.redessiner();
    }));
    if (m === null) {
      // Pas de WebGL2 ici : le dessin 2D, retenu pour cette machine.
      untrack(() => (qualite = descendre('basse') ?? '2d'));
      return;
    }
    moteur = m;
    actif = true;
    return () => {
      // D2004 : quittée, la carte s'endort ; au retour, l'eau et les marais sont déjà là.
      m.endormir(untrack(() => contexte.planete));
      if (moteur === m) moteur = null;
      actif = false;
    };
  });
  $effect(() => {
    if (moteur !== null && qualite !== '2d') moteur.qualite = qualite;
  });
  /** La marée des matières animées ; dans la prise en main, celle que la démonstration montre (D1753). */
  const mareeMatiere = $derived(contexte.guide ? (contexte.presente === 'maree' && contexte.maree > 0.5 ? ('a' as const) : ('mi' as const)) : contexte.vue.temps_maree);
  const saisonMatiere = $derived(contexte.vue.saison);
  // D1750 : où sont l'eau, la forêt et le mucus, pour les animer : calculé ici, d'après les fonds que la carte charge déjà.
  $effect(() => {
    if (!actif || !contexte.enCalques) return;
    const m = moteur;
    const [p, saison, eau, fine] = [contexte.planete, saisonMatiere, mareeMatiere, qualite === 'haute'];
    if (m === null) return;
    let vivant = true;
    void chargerMatiere(p, saison, eau, fine).then((matiere) => {
      if (vivant) m.regler(merDe(p), cielDe(p), matiere);
    });
    return () => (vivant = false);
  });
  // D1780 : les marais, un simple décor ; l'eau les recouvre avec la marée, l'hiver ils disparaissent.
  $effect(() => {
    if (!actif || !contexte.enCalques) return;
    const m = moteur;
    const [p, saison] = [contexte.planete, saisonMatiere];
    if (m === null) return;
    let vivant = true;
    void import('../marais').then(({ maraisDe }) => {
      if (vivant) m.poserMarais(maraisDe(p, saison), p);
    });
    return () => (vivant = false);
  });
  $effect(() => {
    if (!actif) return;
    const moins = matchMedia('(prefers-reduced-motion: reduce)');
    const oui = reglages.animations;
    const suivre = () => moteur?.animer(oui && !moins.matches);
    suivre();
    moins.addEventListener('change', suivre);
    return () => moins.removeEventListener('change', suivre);
  });
  // D1750 : les dangers et les vers sortis, dessinés par la carte graphique avec le terrain ; les dessins SVG restent au repli 2D.
  $effect(() => {
    if (!actif) return;
    if (!coucheVisible('danger')) return moteur?.poserDangers([]);
    moteur?.poserDangers([
      ...contexte.dangersCarte.map((g) => ({ id: g.id, sorte: g.sorte, point: g.point, rayon: contexte.sorteDanger(g.sorte)?.rayon_u ?? 34 })),
      ...contexte.versSurgis.map((v) => ({ id: `ver-${v.id}`, sorte: 'ver_surgi', point: v.point, rayon: jeu.catalogue!.dangers.ver?.rayon_surgi_u ?? 90 })),
    ]);
  });
  // D1755 (Preda, 24/12) : la nuit ne tombe que lorsqu'une autre planète passe devant l'astre : l'éclipse, signal d'un saut
  // court (D1563). Développement : __carte.eclipse(0) la fixe (−1 à l'ouverture, 0 au plus sombre, 1 à la fermeture), null rend l'heure du jeu.
  let eclipseEssai = $state<number | null>(null);
  const eclipsesIci = $derived(
    eclipseEssai !== null ? [{ avec: 'aliare', avance: eclipseEssai, ferme: 4320, mini: 1764 }] : contexte.guide ? [] : eclipses(contexte.planete, contexte.vue.maintenant, jeu.catalogue!.flottes.saut),
  );
  const eclipse = $derived(eclipsesIci.length > 0);
  const LUEURS: Partial<Record<Couche, [number, Lumiere['sorte']]>> = { capitale: [62, 0], metropole: [40, 0], superviseur: [13, 2], front: [13, 2], colon: [9, 1], base: [11, 1] };
  $effect(() => {
    if (!actif) return;
    if (!eclipse) return moteur?.eclairer(null);
    const [p, saut, essai] = [contexte.planete, jeu.catalogue!.flottes.saut, eclipseEssai];
    const lumieres = contexte.lieux.flatMap((l): Lumiere[] => {
      const lueur = 'infra' in l && l.infra ? ([10, 2] as const) : LUEURS[l.couche];
      return lueur === undefined ? [] : [{ point: l.point, rayon: lueur[0], sorte: lueur[1] }];
    });
    // L'ombre traverse la planète d'est en ouest. Deux alignements à la fois : la plus sombre l'emporte, sans à-coup de l'une à l'autre.
    const lire = (): readonly [number, number] => {
      const parts = (essai === null ? eclipses(p, heure(), saut).map((e) => e.avance) : [essai]).map((a) => [0.5 - a * 0.45, ombre(a)] as const);
      const poids = parts.reduce((n, [, o]) => n + o ** 4, 0);
      return poids === 0 ? [0.5, 0] : [parts.reduce((n, [m, o]) => n + m * o ** 4, 0) / poids, Math.max(...parts.map(([, o]) => o))];
    };
    const e = { ombre: lire, lumieres };
    moteur?.eclairer(e);
    // Animations coupées : l'ombre avance quand même, une image par minute.
    const minuteur = window.setInterval(() => moteur?.eclairer(e), 60_000);
    return () => clearInterval(minuteur);
  });
  // W5 : en « auto », si la carte reste lente pendant le mouvement (médiane des images au-dessus de 34 ms sur 90 images),
  // un cran plus bas, retenu pour la suite. Fenêtre sans focus ou cachée : rien n'est compté (le navigateur y bride la page).
  $effect(() => {
    if (!contexte.bouge) return;
    let image = 0;
    let avant = 0;
    const ecarts: number[] = [];
    const pas = (t: number) => {
      if (avant > 0 && document.hasFocus() && document.visibilityState === 'visible' && t - avant < 250) ecarts.push(t - avant);
      avant = t;
      if (ecarts.length >= FENETRE_IMAGES) {
        const tries = [...ecarts].sort((a, b) => a - b);
        ecarts.length = 0;
        if (tries[tries.length >> 1] > SEUIL_LENT_MS) {
          const plus = descendre(qualite);
          if (plus !== null) qualite = plus;
        }
      }
      image = requestAnimationFrame(pas);
    };
    image = requestAnimationFrame(pas);
    return () => cancelAnimationFrame(image);
  });

  let choix = $state<Choix>(choixQualite());
  function imposer(c: Choix): void {
    choisirQualite(c);
    choix = c;
    qualite = qualiteDepart();
  }

  return {
    imposer,
    get moteur() {
      return moteur;
    },
    get actif() {
      return actif;
    },
    get qualite() {
      return qualite;
    },
    get choix() {
      return choix;
    },
    get eclipsesIci() {
      return eclipsesIci;
    },
    get eclipse() {
      return eclipse;
    },
    get cadre() {
      return cadre;
    },
    set cadre(v) {
      cadre = v;
    },
    get eclipseEssai() {
      return eclipseEssai;
    },
    set eclipseEssai(v) {
      eclipseEssai = v;
    },
  };
}
