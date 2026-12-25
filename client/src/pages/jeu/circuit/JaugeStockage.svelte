<script lang="ts">
  // D1559 (Preda, 23/12 : « une jauge dans Stockage Entrée et Sortie pour représenter à combien de % mon stockage est
  // plein, pareil pour les autres stockages ») : la même jauge pour tous les stockages du jeu : le pourcentage en grand, une
  // barre graduée tous les quarts, et ce qu'elle garde sur ce qu'elle peut garder. Violette, orange dès 90 %, rouge au-delà
  // de 100 %.
  import { nombre, poids } from '../../../lib/format';
  import textes from '../../../textes/fr.json';

  // `nom` : ce que la jauge mesure (« Entrée », « Cuve »…), écrit au-dessus ; `couleur` : celle du stockage quand tout va bien.
  let { kg, max, nom = '', couleur = '#b48cff' }: { kg: number; max: number; nom?: string; couleur?: string } = $props();

  const part = $derived(max > 0 ? (kg / max) * 100 : 0);
  const teinte = $derived(part > 100 + 1e-6 ? '#ff6b6b' : part >= 90 ? '#ffb547' : couleur);
  // Un fond de cuve se voit : 0 % ne s'écrit que vide, 100 % que plein.
  const ecrit = $derived(part > 0 && part < 1 ? '< 1' : part >= 99.5 && part < 100 - 1e-6 ? '99' : nombre(part));
</script>

<div class="jauge-stock" style:--teinte={teinte}>
  <span class="haut">
    {#if nom}<span class="quoi">{nom}</span>{/if}
    <b>{ecrit}<small> %</small></b>
    <span class="sur">{poids(kg)} / {poids(max)}</span>
  </span>
  <span class="tube" role="meter" aria-label={nom || textes.jeu.stockage.rempli} aria-valuemin="0" aria-valuemax="100" aria-valuenow={Math.round(Math.min(100, part))}>
    {#if part > 100 + 1e-6}
      <!-- D1776 : en surcharge, la barre montre ce qui tient, puis ce qui dépasse. -->
      <span class="niveau tient" style:width="{10000 / part}%"></span>
      <span class="niveau trop" style:left="{10000 / part}%" style:width="{100 - 10000 / part}%"></span>
    {:else}
      <span class="niveau" class:mince={part > 0 && part < 2} style:width="{part}%"></span>
      <i style:left="25%"></i><i style:left="50%"></i><i style:left="75%"></i>
    {/if}
  </span>
</div>

<style>
  .jauge-stock {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }
  .haut {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 2px 10px;
  }
  .quoi {
    font: 700 12px var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #cfe6f5;
  }
  b {
    font: 700 24px/1 var(--titre);
    color: var(--teinte);
    font-variant-numeric: tabular-nums;
  }
  small {
    font-size: 14px;
  }
  .sur {
    margin-left: auto;
    font: 12px var(--mono);
    color: #9fb6d1;
    white-space: nowrap;
  }
  .tube {
    position: relative;
    display: block;
    height: 14px;
    overflow: hidden;
    border: 1px solid color-mix(in srgb, var(--teinte) 55%, transparent);
    background: rgba(2, 6, 14, 0.85);
    box-shadow: inset 0 2px 6px rgba(0, 0, 0, 0.7);
  }
  .niveau {
    position: absolute;
    inset: 0 auto 0 0;
    background: linear-gradient(180deg, color-mix(in srgb, var(--teinte) 75%, #fff), var(--teinte) 45%, color-mix(in srgb, var(--teinte) 60%, #02060e));
    box-shadow: 0 0 12px color-mix(in srgb, var(--teinte) 60%, transparent);
    transition: width 0.6s ease;
  }
  .niveau.tient {
    --teinte: #ffb547;
  }
  .niveau.trop {
    border-left: 2px solid #02060e;
    box-sizing: border-box;
  }
  .niveau.mince {
    min-width: 3px;
  }
  i {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 1px;
    background: rgba(232, 243, 255, 0.28);
  }
  @media (prefers-reduced-motion: reduce) {
    .niveau {
      transition: none;
    }
  }
</style>
