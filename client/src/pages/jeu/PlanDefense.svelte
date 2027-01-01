<script lang="ts">
  // D2080, D2083 (Preda, 01/01 : « Périmètre commence à devenir trop compliqué, il faut revoir sa présentation » ; « les lignes
  // représentent l’hexagone dans lequel un champ d’action est possible ») : la colonie vue de haut, une couronne par ligne.
  // Une tourelle est un point : bleue, elle tire ; orange, sans munition ; en pointillé, les Robx y travaillent.
  import type { EtatTourelle } from '../../lib/defense';
  import { nomDistance } from '../../lib/defense';
  import { remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { LignePerimetre } from '../../types/LignePerimetre';

  let {
    lignes,
    etats,
    bouclier = 0,
    suivante,
    vue = null,
    survole,
    choisir,
  }: {
    lignes: LignePerimetre[];
    etats: EtatTourelle[];
    /** Ce qui reste du bouclier allumé, de 0 à 1 (0 : éteint). */
    bouclier?: number;
    /** Le niveau qui ouvre la ligne suivante. */
    suivante: number;
    vue?: number | null;
    survole: (n: number | null) => void;
    choisir: (tourelle: number) => void;
  } = $props();

  const t = textes.jeu.defense;
  /** La couronne fermée se dessine aussi. */
  const n = $derived(lignes.length + 1);
  const pas = $derived(Math.min(34, 104 / (n - 1)));
  const rayon = (k: number) => 30 + k * pas;
  /** Le dessin remplit son cadre, qu'il ait deux couronnes ou dix. */
  const cadre = $derived(rayon(n - 1) + 4);
  const hexa = (r: number) => Array.from({ length: 6 }, (_, i) => `${(150 + r * Math.cos((i * Math.PI) / 3)).toFixed(1)},${(150 + r * Math.sin((i * Math.PI) / 3)).toFixed(1)}`).join(' ');
  /** Les tourelles d'une ligne, réparties sur sa couronne. */
  function point(k: number, i: number, sur: number): [number, number] {
    const a = ((i + 0.5) / Math.max(1, sur)) * 2 * Math.PI - Math.PI / 2 + k * 0.5;
    const r = (k === 0 ? 20 : rayon(k) - pas / 2) * 0.94;
    return [150 + r * Math.cos(a), 150 + r * Math.sin(a)];
  }
</script>

<svg viewBox="{150 - cadre} {150 - cadre * 0.88} {cadre * 2} {cadre * 1.76}" role="img" aria-label={t.plan}>
  {#each { length: n }, j (j)}
    {@const k = n - 1 - j}
    {@const ouverte = k < lignes.length}
    <polygon
      class="couronne"
      class:ouverte
      class:colonie={k === 0}
      class:vue={vue === k}
      points={hexa(rayon(k))}
      role="presentation"
      onpointerenter={() => survole(ouverte ? k : null)}
      onpointerleave={() => survole(null)}
    ><title>{ouverte ? `${remplir(t.ligne, { n: k + 1 })} · ${nomDistance(k)}` : remplir(t.ligne_fermee, { n: k + 1, niveau: suivante })}</title></polygon>
  {/each}
  {#if bouclier > 0}<circle class="dome" cx="150" cy="150" r={rayon(0) + 5} style:opacity={0.35 + 0.65 * bouclier} />{/if}
  {#each lignes as l, k (k)}
    {#each l.tourelles as tourelle, i (tourelle)}
      {@const [x, y] = point(k, i, l.tourelles.length)}
      <circle class="tour {etats[tourelle]}" cx={x} cy={y} r="5.5" role="presentation" onclick={() => choisir(tourelle)} />
    {/each}
    {#if k > 0}<text x="150" y={150 + rayon(k) * 0.866 - pas * 0.28}>{k + 1}</text>{/if}
  {/each}
  <g class="cadenas" transform="translate({150 - 6} {150 + rayon(n - 1) * 0.866 - pas * 0.62})"><path d="M2 6V4a4 4 0 0 1 8 0v2M1 6h10v7H1z" /></g>
</svg>

<style>
  svg {
    display: block;
    width: 100%;
    height: auto;
  }
  .couronne {
    fill: rgba(6, 14, 28, 0.55);
    stroke: rgba(120, 190, 255, 0.22);
    stroke-dasharray: 3 5;
  }
  .couronne.ouverte {
    fill: rgba(67, 209, 255, 0.07);
    stroke: rgba(67, 209, 255, 0.5);
    stroke-dasharray: none;
  }
  .couronne.colonie {
    fill: rgba(67, 209, 255, 0.2);
    stroke: #43d1ff;
  }
  .couronne.vue {
    fill: rgba(67, 209, 255, 0.24);
  }
  .dome {
    fill: none;
    stroke: #7fe8ff;
    stroke-width: 3;
    pointer-events: none;
    filter: drop-shadow(0 0 5px #43d1ff);
  }
  .tour {
    fill: #43d1ff;
    stroke: #04101f;
    stroke-width: 1.5;
    cursor: pointer;
  }
  .tour.vide {
    fill: #ff8a3c;
  }
  .tour.court {
    fill: #ffcf5a;
  }
  .tour.monte,
  .tour.demonte {
    fill: #04101f;
    stroke: #c9dbef;
    stroke-dasharray: 3 2.4;
  }
  text {
    font: 600 10px var(--titre);
    text-anchor: middle;
    fill: rgba(201, 219, 239, 0.75);
    pointer-events: none;
  }
  .cadenas {
    fill: none;
    stroke: #6f88ad;
    stroke-width: 1.6;
  }
</style>
