<script lang="ts">
  // Prise en main : le bouton qui remet un bâtiment en route (Allumer, Rebrancher, Réactiver…).
  // Il occupe la place du bouton « Retaper », en bas à droite de la bannière (D531).
  import { agir, jeu } from '../../lib/base.svelte';
  import { actionDebut, pret } from '../../lib/visio.svelte';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { VueBase } from '../../types/VueBase';

  let { vue, batiment }: { vue: VueBase; batiment: IdBatiment } = $props();

  const bouton = $derived(actionDebut(vue.etat.tutoriel, batiment));
</script>

{#if bouton}
  <button class="btn plein" class:clignote={pret()} disabled={jeu.occupe} onclick={() => void agir(bouton.action)}>
    {bouton.libelle}
  </button>
{/if}

<style>
  button {
    min-width: 186px;
    min-height: 40px;
  }
</style>
