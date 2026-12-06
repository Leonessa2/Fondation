<script lang="ts">
  // Vider le stockage d'un bâtiment de production vers l'Entrepôt (D572) : ce qu'il a fabriqué, et
  // ce qu'on y avait chargé. Un seul clic, comme pour la Foreuse.
  import { agir, jeu } from '../../lib/base.svelte';
  import { poids, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { VueBase } from '../../types/VueBase';

  let { vue, batiment }: { vue: VueBase; batiment: IdBatiment } = $props();

  const t = textes.jeu.production;
  const noms: Record<string, { nom: string }> = textes.jeu.batiments;
  const s = $derived(vue.batiments.find((b) => b.id === batiment)?.stockage ?? null);
  const plein = $derived(s !== null && s.capacite_kg > 0 && s.poids_kg >= s.capacite_kg * 0.9);
</script>

{#if s && s.poids_kg > 1e-6}
  <div class="vider" class:plein>
    <p class="note">
      {remplir(t.dans_stockage, { kg: poids(s.poids_kg), max: poids(s.capacite_kg) })}
      {#if plein}<b>{t.presque_plein}</b>{/if}
    </p>
    <button
      class="btn sm"
      disabled={jeu.occupe}
      onclick={() => void agir({ type: 'vider', batiment }, remplir(t.vide_fait, { nom: noms[batiment].nom }))}
    >
      {t.vider}
    </button>
  </div>
{/if}

<style>
  .vider {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px 14px;
  }
  .vider .note {
    margin: 0;
  }
  .plein b {
    margin-left: 6px;
    color: #ffcf7a;
  }
</style>
