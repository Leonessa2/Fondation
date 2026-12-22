<script lang="ts">
  // D1515 : le déroulé d'une défense ou d'un assaut (D1516), temps par temps : la manœuvre de la horde, l'ordre du joueur, et ce qu'il a annulé.
  // Dans le bilan du replay (D1501) et dans le rapport du combat.
  import Icone from '../../lib/Icone.svelte';
  import { COULEURS_MANOEUVRES, tempsJoues, TRACES_MANOEUVRES, TRACES_ORDRES } from '../../lib/plan.svelte';
  import textes from '../../textes/fr.json';
  import type { Combat } from '../../types/Combat';

  let { combat }: { combat: Combat } = $props();
  const t = textes.jeu.plan;
  const temps = $derived(tempsJoues(combat));
</script>

{#if temps.length > 0}
  <ol>
    {#each temps as x (x.k)}
      <li>
        <span class="quand">{t.temps[x.k]}</span>
        <span class="eux" style:--ton={COULEURS_MANOEUVRES[x.manoeuvre]}><Icone trace={TRACES_MANOEUVRES[x.manoeuvre]} taille={20} />{t.manoeuvres[x.manoeuvre].nom}{#if x.perce}<em>{t.replay.annulee}</em>{/if}</span>
        <span class="nous"><Icone trace={TRACES_ORDRES[x.ordre]} taille={20} />{t.ordres[x.ordre].nom}</span>
      </li>
    {/each}
  </ol>
{/if}

<style>
  ol {
    list-style: none;
    margin: 0;
    padding: 0;
    text-align: left;
    font: 500 15px var(--titre);
  }
  li {
    display: grid;
    grid-template-columns: 1fr 1.25fr 1.1fr;
    gap: 10px;
    align-items: center;
    padding: 9px 0;
    border-bottom: 1px solid rgba(120, 190, 255, 0.12);
  }
  .eux,
  .nous {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    white-space: nowrap;
  }
  .eux {
    color: var(--ton, #9fb6d1);
  }
  .nous {
    color: #7fd8ff;
  }
  em {
    font-style: normal;
    font-size: 13px;
    color: #5fe0a0;
  }
  @media (max-width: 560px) {
    li {
      grid-template-columns: 1fr 1fr;
    }
    .quand {
      grid-column: 1 / -1;
      color: #a9bfd8;
    }
  }
</style>
