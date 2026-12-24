<script lang="ts">
  // La tendance d'un cours du jour sur la dernière heure (D582) : une flèche et un pourcentage.
  // Rien pour un prix qui ne bouge pas.
  import { remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import textes from '../../textes/fr.json';

  let { pct }: { pct: number | null } = $props();

  const format = new Intl.NumberFormat('fr-FR', { minimumFractionDigits: 1, maximumFractionDigits: 1, signDisplay: 'always' });
  const sens = $derived(pct === null ? null : pct >= 0.05 ? 'monte' : pct <= -0.05 ? 'baisse' : 'stable');
</script>

{#if pct !== null && sens !== null}
  <span class="tendance {sens}" title={remplir(textes.jeu.ventes.tendance, { pct: format.format(pct) })}>
    {#if sens === 'stable'}
      {textes.jeu.ventes.stable}
    {:else}
      <Icone trace={sens === 'monte' ? SIGNES.haut : SIGNES.bas} taille={10} />{format.format(pct)} %
    {/if}
  </span>
{/if}

<style>
  .tendance {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    font: 500 12px var(--mono);
    color: #8fb0d3;
    white-space: nowrap;
  }
  /* Les couleurs du Bureau de change et de la Bourse. */
  .monte {
    color: #5fe0a0;
  }
  .baisse {
    color: #ff8a8a;
  }
</style>
