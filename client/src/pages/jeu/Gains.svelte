<script lang="ts">
  // D1459 : ce que le niveau suivant apporte, avant ce qu'il coûte, puis le prochain niveau qui ouvre une place ou une
  // ligne. Les valeurs viennent du moteur (`moteur/src/gains.rs`), avec les règles du jeu.
  import { nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { Gain } from '../../types/Gain';
  import type { VueBatiment } from '../../types/VueBatiment';

  // `acquis` (D1464) : ce qui vient d'être gagné, sans cadre ni titre, au plus trois lignes.
  let { fiche, acquis = false }: { fiche: VueBatiment; acquis?: boolean } = $props();

  const t = textes.jeu.page_batiment.niveau;
  const noms = t.gains as Record<string, { nom: string; unite?: string }>;
  const gains = $derived(acquis ? (fiche.gains ?? []).slice(0, 3) : (fiche.gains ?? []));

  function court(n: number): string {
    return nombre(n, n < 100 && Math.abs(n - Math.round(n)) >= 0.05 ? 1 : 0);
  }
  const unite = (g: Gain) => (noms[g.quoi]?.unite ? ` ${noms[g.quoi].unite}` : '');
  const ouvre = (g: Gain) => g.quoi === 'recherches' ? noms.recherches.nom : `${noms[g.quoi]?.nom ?? g.quoi} ${court(g.avant)} → ${court(g.apres)}${unite(g)}`;
</script>

{#if gains.length > 0 || (fiche.palier && !acquis)}
  <div class="gains" class:acquis>
    {#if !acquis}<p class="titre">{t.tu_gagnes}</p>{/if}
    {#if gains.length > 0}
      <dl>
        {#each gains as g (g.quoi)}
          <dt>{noms[g.quoi]?.nom ?? g.quoi}</dt>
          <dd>{#if g.quoi === 'recherches'}<b>✓</b>{:else}{court(g.avant)} → <b>{court(g.apres)}{unite(g)}</b>{/if}</dd>
        {/each}
      </dl>
    {:else}
      <p class="note">{t.rien_de_neuf}</p>
    {/if}
    {#if fiche.palier && !acquis}
      <p class="note">{remplir(t.palier, { n: fiche.palier.niveau })} <b>{fiche.palier.gains.map(ouvre).join(' · ')}</b></p>
    {/if}
  </div>
{/if}

<style>
  .gains {
    padding: 10px 12px;
    border: 1px solid rgba(95, 224, 160, 0.45);
    background: rgba(95, 224, 160, 0.06);
  }
  .gains.acquis {
    padding: 2px 14px 8px;
    border-width: 1px 0 0;
  }
  .acquis dl {
    max-width: none;
  }
  .titre {
    margin: 0;
    font: 600 12px var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #5fe0a0;
  }
  dl {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    column-gap: 12px;
    max-width: 420px;
    margin: 4px 0 0;
    font-size: 14px;
  }
  dt,
  dd {
    margin: 0;
    padding: 7px 0;
    border-bottom: 1px solid rgba(120, 190, 255, 0.1);
    color: #c9dbef;
  }
  dd {
    font-family: var(--mono);
    text-align: right;
  }
  dd b {
    font-weight: 600;
    color: #5fe0a0;
  }
  .note {
    margin: 8px 0 0;
    font-size: 13px;
    line-height: 1.4;
    color: #a9c3df;
  }
  .note b {
    font-weight: 600;
    color: #e8f3ff;
  }
</style>
