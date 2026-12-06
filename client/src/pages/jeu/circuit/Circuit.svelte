<script lang="ts">
  // La grille d'un circuit (maquette v4, D589, D590) : des colonnes reliées par des flèches, les têtes
  // sur la première rangée, le contenu dessous. `colonnes` donne la largeur de chaque colonne (les
  // flèches comprises, 88 px). Sous 620 px de large, tout passe l'un sous l'autre, sans les flèches ; entre 620 et
  // 900 px, les flèches se resserrent pour garder une seule ligne (D620).
  // Chaque enfant direct se place avec la variable --col ; les têtes ont la classe « ct ».
  import type { Snippet } from 'svelte';

  // `serre` : les colonnes entre 620 et 900 px de large (D620) ; sans lui, `colonnes`.
  let { colonnes, serre, children }: { colonnes: string; serre?: string; children: Snippet } = $props();
</script>

<div class="cw">
  <div class="circuit" style:--colonnes={colonnes} style:--serre={serre ?? colonnes}>{@render children()}</div>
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
  @container (max-width: 899.98px) {
    .circuit {
      --fleche: 52px;
    }
  }
  @container (min-width: 620px) and (max-width: 899.98px) {
    .circuit.circuit {
      grid-template-columns: var(--serre);
    }
  }
  .circuit > :global(*) {
    min-width: 0;
  }
  @container (min-width: 620px) {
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
