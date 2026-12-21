<script lang="ts">
  // D1433 : une denrée, une machine ou un plat de la Cuisine : son image, sinon une tuile qui dit son nom (une machine :
  // son verbe), comme la case « EAU » de la planche de Preda.
  import { cat, machineCuisine, VERBES } from '../../lib/cuisine';
  import { nomObjet } from '../../lib/base.svelte';
  import { photoObjet } from '../../lib/images';
  import textes from '../../textes/fr.json';

  let { objet, l = 44, h = 38 }: { objet: string; l?: number; h?: number } = $props();
  const photo = $derived(photoObjet(objet));
  const courts: Record<string, string> = textes.jeu.cuisine.courts;
  const machine = $derived(cat().machine.some((m) => m.id === objet) ? machineCuisine(objet) : null);
</script>

<span class="tuile" style:width="{l}px" style:height="{h}px" style:font-size="{Math.max(10, Math.round(l / 6.4))}px" title={nomObjet(objet)}>
  {#if photo}<img src={photo} alt="" loading="lazy" />{:else}<span>{machine ? VERBES[machine.famille] : (courts[objet] ?? nomObjet(objet))}{#if machine && machine.gen > 1}<small>Gen. II</small>{/if}</span>{/if}
</span>

<style>
  .tuile {
    flex: none;
    display: inline-grid;
    place-items: center;
    overflow: hidden;
    border: 1px solid rgba(120, 190, 255, 0.2);
    background: #000;
  }
  img {
    width: 100%;
    height: 100%;
    object-fit: contain;
    display: block;
  }
  span span {
    display: grid;
    place-content: center;
    width: 100%;
    height: 100%;
    background: #232b35;
    color: #b4c4d6;
    font: 700 1em/1.05 var(--titre);
    letter-spacing: 0.04em;
    text-transform: uppercase;
    text-align: center;
  }
  small {
    display: block;
    font-size: 0.85em;
    color: #43d1ff;
  }
</style>
