<script lang="ts">
  // D1829 : un morceau de la vraie carte autour d'un lieu d'une planète, comme une vue de reconnaissance : l'aperçu tout de suite,
  // puis les tuiles du serveur. Le lieu est au milieu ; la carte boucle, ses bords aussi.
  import { jeu } from '../../lib/base.svelte';
  import { coordonnees, type Point } from '../../lib/carte';
  import { fondDe } from '../../lib/images-carte';
  import Repere from '../../lib/Repere.svelte';
  import { adresseTuile, CALQUES, chargerManifeste, etatEau, GRILLES } from '../../lib/tuiles';
  import type { VueBase } from '../../types/VueBase';

  let {
    vue,
    planete,
    point,
    teinte,
    echelle = 0.95,
  }: {
    vue: VueBase;
    planete: string;
    point: Point;
    /** La couleur de ceux qui le visent. */
    teinte: string;
    /** Les pixels de l'écran par unité de la carte. */
    echelle?: number;
  } = $props();

  /** Les cartes des douze planètes ont la même taille. */
  const CARTE = jeu.catalogue!.carte;
  let largeur = $state(0);
  let hauteur = $state(0);
  let pret = $state(false);
  void chargerManifeste().then(() => (pret = true));

  const saison = $derived(vue.saison);
  /** Le coin en haut à gauche, en unités ; il peut dépasser la carte, qui boucle. */
  const coin = $derived<Point>([point[0] - largeur / 2 / echelle, point[1] - hauteur / 2 / echelle]);
  const { rangees, colonnes } = GRILLES.k42;
  const [lu, hu] = [CARTE.largeur / colonnes, CARTE.hauteur / rangees];

  type Tuile = { cle: string; x: number; y: number; calques: string[] };
  const tuiles = $derived.by<Tuile[]>(() => {
    if (!pret || largeur === 0) return [];
    const eau = etatEau(saison, vue.temps_maree);
    const liste: Tuile[] = [];
    for (let r = Math.floor(coin[1] / hu); r * hu < coin[1] + hauteur / echelle; r += 1)
      for (let c = Math.floor(coin[0] / lu); c * lu < coin[0] + largeur / echelle; c += 1) {
        const [rr, cc] = [((r % rangees) + rangees) % rangees, ((c % colonnes) + colonnes) % colonnes];
        const calques = CALQUES.flatMap((k) => adresseTuile(planete, 'k42', k, k === 'eau' ? eau : saison, rr, cc) ?? []);
        liste.push({ cle: `${r}:${c}`, x: (c * lu - coin[0]) * echelle, y: (r * hu - coin[1]) * echelle, calques });
      }
    return liste;
  });
  const montrer = (e: Event) => (e.currentTarget as HTMLElement).classList.add('la');
</script>

<div class="carte" bind:clientWidth={largeur} bind:clientHeight={hauteur} style:--c={teinte} aria-hidden="true">
  <div
    class="fond"
    style:background-image="url({fondDe(planete, saison)})"
    style:background-size="{CARTE.largeur * echelle}px {CARTE.hauteur * echelle}px"
    style:background-position="{-coin[0] * echelle}px {-coin[1] * echelle}px"
  ></div>
  {#each tuiles as t (t.cle)}
    {#each t.calques as adresse (adresse)}
      <img src={adresse} alt="" decoding="async" onload={montrer} style:left="{t.x}px" style:top="{t.y}px" style:width="{lu * echelle + 0.6}px" style:height="{hu * echelle + 0.6}px" />
    {/each}
  {/each}
  <div class="mire">
    <i class="v"></i><i class="h"></i>
    <span class="onde"></span>
    <span class="signe"><Repere couche="superviseur" niveau={2} /></span>
  </div>
  <span class="lieu">{coordonnees(point, 2)}</span>
</div>

<style>
  .carte {
    position: absolute;
    inset: 0;
    overflow: hidden;
    background: #071019;
  }
  .fond {
    position: absolute;
    inset: 0;
    filter: blur(1.5px);
  }
  img {
    position: absolute;
    max-width: none;
    opacity: 0;
    transition: opacity 0.4s;
  }
  img:global(.la) {
    opacity: 1;
  }
  .mire {
    position: absolute;
    left: 50%;
    top: 50%;
  }
  .mire i {
    position: absolute;
    background: linear-gradient(90deg, transparent, color-mix(in srgb, var(--c) 75%, transparent), transparent);
  }
  .mire .h {
    left: -140px;
    top: 0;
    width: 280px;
    height: 1px;
  }
  .mire .v {
    left: 0;
    top: -90px;
    width: 1px;
    height: 180px;
    background: linear-gradient(180deg, transparent, color-mix(in srgb, var(--c) 75%, transparent), transparent);
  }
  .signe {
    position: absolute;
    transform: translate(-50%, -50%);
  }
  .onde {
    position: absolute;
    left: -34px;
    top: -34px;
    width: 68px;
    height: 68px;
    border: 1.5px solid var(--c);
    border-radius: 50%;
    animation: onde 3.2s ease-out infinite;
  }
  @keyframes onde {
    from {
      transform: scale(0.45);
      opacity: 0.95;
    }
    to {
      transform: scale(1.5);
      opacity: 0;
    }
  }
  .lieu {
    position: absolute;
    right: 12px;
    top: 10px;
    font: 13px var(--mono);
    color: #e8f3ff;
    text-shadow: 0 1px 4px #000;
  }
  @media (prefers-reduced-motion: reduce) {
    .onde {
      animation: none;
    }
    img {
      transition: none;
    }
  }
</style>
