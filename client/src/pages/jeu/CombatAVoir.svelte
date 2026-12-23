<script lang="ts">
  // D1509 : le dernier combat que le joueur n'a pas encore vu, en tête de l'avant-poste. Avant, une horde repoussée en son
  // absence ne laissait qu'une ligne dans un panneau replié, sous « Rien à signaler ».
  import { ouvrirReplay } from '../../lib/combat.svelte';
  import { CHEMIN_HISTORIQUE, cheminRapport } from '../../lib/ecrans';
  import { duree, remplir } from '../../lib/format';
  import Lien from '../../lib/Lien.svelte';
  import { issue } from '../../lib/rapport';
  import { gains, nouveaux, titre } from '../../lib/rapports.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.rapport;
  const neufs = $derived(nouveaux(vue));
  const c = $derived(neufs[0] ?? null);
  const fin = $derived(c ? issue(c) : null);
</script>

{#if c && fin}
  <section class="combat {fin.ton}">
    <p class="lab">{titre(c)} <time>· {remplir(t.il_y_a, { duree: duree(Math.max(60, vue.maintenant - c.instant)) })}</time></p>
    <p class="issue">{fin.texte}</p>
    {#if gains(vue, c).length > 0}
      <ul>{#each gains(vue, c) as g (g.nom + g.valeur)}<li class:perte={g.perte}><b>{g.valeur}</b> {g.nom}</li>{/each}</ul>
    {/if}
    <div class="gestes">
      {#if c.salves.length > 0}<button class="btn plein" onclick={() => ouvrirReplay(vue, c)}>{t.voir_combat}</button>{/if}
      <Lien vers={cheminRapport(c.instant)} classe="btn ghost">{t.rapport}</Lien>
      {#if neufs.length > 1}<Lien vers={CHEMIN_HISTORIQUE} classe="suite">{remplir(neufs.length === 2 ? t.un_autre : t.n_autres, { n: neufs.length - 1 })} ›</Lien>{/if}
    </div>
  </section>
{/if}

<style>
  .combat {
    --ton: #ffb547;
    display: grid;
    gap: 8px;
    padding: 16px 20px 18px;
    border: 1px solid rgba(120, 190, 255, 0.18);
    border-left: 3px solid var(--ton);
    background: rgba(4, 10, 22, 0.78);
    backdrop-filter: blur(10px);
  }
  .combat.victoire {
    --ton: #5fe0a0;
  }
  .combat.defaite {
    --ton: #ff6b6b;
  }
  time {
    color: #9fb6d1;
  }
  .issue {
    font: 700 26px/1.15 var(--titre);
    letter-spacing: 0.02em;
    color: var(--ton);
  }
  ul {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 18px;
    font-size: 14px;
    color: #c9dbef;
  }
  li b {
    color: #ffd27a;
  }
  li.perte b {
    color: #ff9a9a;
  }
  .gestes {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
    margin-top: 4px;
  }
  .gestes :global(.btn) {
    min-height: 44px;
  }
  .gestes :global(.suite) {
    display: inline-flex;
    align-items: center;
    min-height: 44px;
    padding: 0 6px;
    color: #9fdcff;
    font-size: 14px;
    text-decoration: none;
  }
</style>
