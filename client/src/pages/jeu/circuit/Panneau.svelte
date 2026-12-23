<script lang="ts">
  // Un panneau du Fonctionnement (maquette v4, D590) : un titre, un badge, un mot à droite, le
  // contenu, et l'aide au pied, derrière un trait.
  import type { Snippet } from 'svelte';
  import Icone from '../../../lib/Icone.svelte';
  import { SIGNES } from '../../../lib/icones';

  let {
    titre,
    badge = '',
    ton = 'neutre',
    droite = '',
    ligue = '',
    aide = '',
    children,
  }: {
    titre: string;
    badge?: string;
    ton?: 'vert' | 'orange' | 'neutre';
    droite?: string;
    ligue?: string;
    aide?: string;
    children: Snippet;
  } = $props();
</script>

<section class="panneau">
  <header>
    <h3>{titre}</h3>
    {#if badge}<span class="badge {ton}">{badge}</span>{/if}
    {#if droite}<span class="droite">{droite}</span>{/if}
    {#if ligue}<span class="ligue">{ligue}</span>{/if}
  </header>
  {@render children()}
  {#if aide}
    <p class="aide"><Icone trace={SIGNES.info} taille={14} />{aide}</p>
  {/if}
</section>

<style>
  .panneau {
    container-type: inline-size;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }
  /* Entre 620 et 900 px, les flèches des circuits se resserrent : tout reste sur une ligne (D620). */
  @container (max-width: 899.98px) {
    .panneau > :global(*) {
      --fleche: 52px;
    }
  }
  header {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px 14px;
  }
  h3 {
    font: 700 14px var(--titre);
    letter-spacing: 0.16em;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .badge {
    padding: 2px 8px;
    border: 1px solid rgba(143, 176, 211, 0.5);
    font: 700 11px var(--mono);
    letter-spacing: 0.12em;
    color: #c9dbef;
    text-transform: uppercase;
  }
  .badge.vert {
    border-color: rgba(95, 224, 160, 0.6);
    color: #5fe0a0;
  }
  .badge.orange {
    border-color: rgba(255, 181, 71, 0.6);
    color: #ffb547;
  }
  .droite,
  .ligue {
    margin-left: auto;
  }
  /* D1581 : posé sur la photo du bâtiment : clair, avec son ombre. */
  .droite {
    font-size: 14px;
    color: #c9dbef;
    text-shadow: 0 1px 4px rgba(2, 6, 14, 0.95);
  }
  .ligue {
    padding: 3px 9px;
    border: 1px solid rgba(255, 181, 71, 0.55);
    color: #ffcf7a;
    font: 600 11px var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
  }
  .droite + .ligue {
    margin-left: 0;
  }
  .aide {
    display: flex;
    align-items: center;
    gap: 8px;
    padding-top: 14px;
    border-top: 1px solid rgba(120, 190, 255, 0.12);
    font-size: 14px;
    color: #c9dbef;
  }
</style>
