<script lang="ts">
  // D1442 : une valeur du catalogue, dépliée à la demande (le wiki technique).
  import Moi from './ArbreValeurs.svelte';

  let { nom, valeur }: { nom: string; valeur: unknown } = $props();
  let ouvert = $state(false);
  const branche = $derived(valeur !== null && typeof valeur === 'object');
  const enfants = $derived(branche && ouvert ? Object.entries(valeur as Record<string, unknown>) : []);
  const taille = $derived(branche ? Object.keys(valeur as object).length : 0);
  /** Une liste s'annonce par l'identifiant de chaque élément, quand il en a un. */
  const libelle = (cle: string, v: unknown) => {
    const id = v !== null && typeof v === 'object' ? (v as { id?: unknown; objet?: unknown }).id ?? (v as { objet?: unknown }).objet : undefined;
    return typeof id === 'string' ? `${cle} · ${id}` : cle;
  };
</script>

{#if branche}
  <details bind:open={ouvert}>
    <summary>{nom} <small>{taille}</small></summary>
    {#each enfants as [cle, v] (cle)}<Moi nom={libelle(cle, v)} valeur={v} />{/each}
  </details>
{:else}
  <p><span>{nom}</span> {valeur === null ? '—' : String(valeur)}</p>
{/if}

<style>
  details {
    font: 13px var(--mono);
    color: #c9dbef;
  }
  details > :global(:not(summary)) {
    margin-left: 18px;
  }
  summary {
    padding: 4px 0;
    color: #9fdcff;
    cursor: pointer;
  }
  small {
    color: #7f98ba;
  }
  p {
    margin: 0;
    padding: 2px 0;
    font: 13px var(--mono);
    color: #e8f3ff;
    overflow-wrap: anywhere;
  }
  span {
    color: #7f98ba;
  }
</style>
