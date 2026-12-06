<script lang="ts">
  // La grille d'un circuit (maquette v4, D589, D590) : des colonnes reliées par des flèches, les têtes
  // sur la première rangée, le contenu dessous. `colonnes` donne la largeur de chaque colonne (les
  // flèches comprises, 88 px). Sous 900 px de large, tout passe l'un sous l'autre, sans les flèches.
  // Chaque enfant direct se place avec la variable --col ; les têtes ont la classe « ct ».
  import type { Snippet } from 'svelte';

  let { colonnes, children }: { colonnes: string; children: Snippet } = $props();
</script>

<div class="cw">
  <div class="circuit" style:--colonnes={colonnes}>{@render children()}</div>
</div>

<style>
  .cw {
    container-type: inline-size;
  }
  .circuit {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 10px;
  }
  .circuit > :global(.fl) {
    display: none;
  }
  .circuit > :global(*) {
    min-width: 0;
  }
  @container (min-width: 900px) {
    .circuit {
      grid-template-columns: var(--colonnes);
      grid-template-rows: auto auto;
      column-gap: 0;
      row-gap: 14px;
    }
    .circuit > :global(*) {
      grid-row: 2;
      grid-column: var(--col);
    }
    .circuit > :global(.ct) {
      grid-row: 1;
    }
    .circuit > :global(.fl) {
      display: flex;
    }
  }
</style>
