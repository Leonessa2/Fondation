<script lang="ts">
  // D2083 (Preda, 01/01 : « Radar va partir dans Commandement ») : ce que la colonie voit venir. Un clic sur le radar ouvre sa
  // fiche, qui le retire (D575). D1189 (Q-K268) : un radar l'étend. D1300 : sans lui, à l'œil nu.
  import { jeu, nomObjet } from '../../lib/base.svelte';
  import { mw, nombre, remplir } from '../../lib/format';
  import { basculer, estSelection } from '../../lib/interface.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Panneau from './circuit/Panneau.svelte';
  import ImageObjet from './ImageObjet.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.defense;
  const b = $derived(vue.bilan);
  const radar = $derived(vue.etat.radar_perimetre ?? null);
  const fiche = $derived(jeu.catalogue!.production.perimetre.radar.find((x) => x.id === radar));
  const choisie = $derived(estSelection({ genre: 'radar' }));
  const marche = $derived(radar !== null && b.radar_u > 0);
</script>

<Panneau titre={t.radar} badge={radar ? t.radar_actif : t.radar_absent} ton={marche ? 'vert' : 'neutre'}>
  <div class="radar">
    <svg class:marche viewBox="0 0 100 100" aria-hidden="true">
      <circle cx="50" cy="50" r="46" /><circle cx="50" cy="50" r="30" /><circle cx="50" cy="50" r="14" />
      <path class="balai" d="M50 50L50 4A46 46 0 0 1 89.8 27z" />
      <circle class="base" cx="50" cy="50" r="4" />
    </svg>
    <div class="mots">
      <b>{nombre((marche ? b.radar_u : b.vue_u) / 10)}<small>&nbsp;km</small></b>
      <p>{marche ? t.radar_effet : radar ? t.radar_coupe : remplir(t.vue_colonie, { pct: nombre(b.vue_pct) })}</p>
    </div>
    {#if radar}
      <button class:choisie aria-pressed={choisie} title={nomObjet(radar)} onclick={() => basculer({ genre: 'radar' })}>
        <ImageObjet objet={radar} taille={72} />
        <span><b>{nomObjet(radar)}</b>{#if fiche}<small>{remplir(t.radar_fiche, { x: nombre(fiche.vue_x, 1), mw: mw(fiche.mw) })}</small>{/if}</span>
      </button>
    {/if}
  </div>
</Panneau>

<style>
  .radar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 14px 24px;
  }
  svg {
    flex: none;
    width: 92px;
    fill: none;
    stroke: rgba(67, 209, 255, 0.3);
  }
  .marche {
    stroke: rgba(67, 209, 255, 0.6);
  }
  .base {
    fill: #43d1ff;
    stroke: none;
  }
  .balai {
    display: none;
    fill: rgba(67, 209, 255, 0.3);
    stroke: none;
    transform-origin: 50px 50px;
  }
  .marche .balai {
    display: block;
    animation: tour 5s linear infinite;
  }
  @keyframes tour {
    to {
      transform: rotate(360deg);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .marche .balai {
      animation: none;
    }
  }
  .mots {
    flex: 1 1 200px;
  }
  .mots b {
    font: 28px/1 var(--mono);
    color: #e8f3ff;
  }
  .mots small {
    font-size: 15px;
    color: #8fb0d3;
  }
  p {
    margin: 6px 0 0;
    font-size: 14px;
    color: #c9dbef;
  }
  button {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 6px 14px 6px 6px;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: rgba(4, 10, 22, 0.9);
    color: #e8f3ff;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  button:hover,
  .choisie {
    border-color: #43d1ff;
  }
  button span {
    display: grid;
    gap: 3px;
  }
  button b {
    font: 400 14px var(--corps);
  }
  button small {
    font: 13px var(--mono);
    color: #8fb0d3;
  }
</style>
