<script lang="ts">
  // D1515 : le déroulé d'une défense, d'un assaut (D1516) ou d'un raid (D1528), temps par temps : ce qu'a fait l'adversaire,
  // l'ordre du joueur, et ce qui a été annulé.
  // Dans le bilan du replay (D1501) et dans le rapport du combat.
  import Icone from '../../lib/Icone.svelte';
  import { tempsJoues } from '../../lib/plan.svelte';
  import { campDuJoueur } from '../../lib/rapport';
  import textes from '../../textes/fr.json';
  import type { Combat } from '../../types/Combat';

  let { combat }: { combat: Combat } = $props();
  const t = textes.jeu.plan;
  const temps = $derived(tempsJoues(combat));
</script>

{#if temps.length > 0}
  <ol>
    {#if combat.duel}
      <!-- D1528 : deux colons, les mêmes ordres : qui a donné lesquels. -->
      <li class="tete">
        <span class="quand"></span>
        <span class="eux" style:--ton="#ff9a7a">{campDuJoueur(combat) === 'assaillant' ? t.raid.colonie : t.raid.assaillant}</span>
        <span class="nous">{t.raid.toi}</span>
      </li>
    {/if}
    {#each temps as x (x.k)}
      <li>
        <span class="quand">{t.temps[x.k]}</span>
        <span class="eux" style:--ton={x.eux.couleur}><Icone trace={x.eux.trace} taille={20} />{x.eux.nom}{#if x.eux.annule}<em>{combat.duel ? t.raid.annule : t.replay.annulee}</em>{/if}</span>
        <span class="nous"><Icone trace={x.nous.trace} taille={20} />{x.nous.nom}{#if x.nous.annule}<em class="perdu">{t.raid.annule}</em>{/if}</span>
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
  .tete {
    padding-top: 0;
    font-size: 13px;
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
  .perdu {
    color: #ffb547;
  }
  @media (max-height: 480px) and (min-width: 600px) {
    li {
      padding: 6px 0;
    }
  }
  @media (max-width: 560px) {
    li {
      grid-template-columns: 1fr 1fr;
    }
    .tete .quand {
      display: none;
    }
    .quand {
      grid-column: 1 / -1;
      color: #a9bfd8;
    }
  }
</style>
