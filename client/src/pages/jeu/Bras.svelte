<script lang="ts">
  // D1607, D1612 : le Bras chargeur d'un bâtiment, posé ou retiré en un clic.
  import { agir, enStock, jeu, nomObjet } from '../../lib/base.svelte';
  import textes from '../../textes/fr.json';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { VueBase } from '../../types/VueBase';

  let { vue, batiment }: { vue: VueBase; batiment: IdBatiment } = $props();

  const t = textes.jeu.atelier;
  const objet = jeu.catalogue!.production.file_ateliers.bras;
  const pose = $derived(vue.etat.modules?.[batiment]?.includes(objet) ?? false);
</script>

<span class="bras" class:pose>
  {nomObjet(objet)}
  {#if pose}
    <button class="btn sm ghost" disabled={jeu.occupe} onclick={() => void agir({ type: 'retirer_module', batiment, objet })}>{t.bras_retirer}</button>
  {:else if enStock(objet) >= 1}
    <button class="btn sm" disabled={jeu.occupe} onclick={() => void agir({ type: 'poser_module', batiment, objet })}>{t.bras_poser}</button>
  {:else}<small title={t.bras_aide}>{t.bras_absent}</small>{/if}
</span>

<style>
  .bras {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    margin-left: auto;
    color: #8fb0d3;
  }
  .bras.pose {
    color: #5fe0a0;
  }
  .bras small {
    color: #6f88ad;
  }
  :global(.fd.etroit) .btn {
    min-height: 44px;
  }
</style>
