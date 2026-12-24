<script lang="ts">
  // D1829 : l'opération de la semaine sur le résumé de la base, pour les trois ligues qui s'y battent : une ligne par camp, avec
  // sa jauge. Un clic ouvre l'opération.
  import { nombre, remplir } from '../../lib/format';
  import Lien from '../../lib/Lien.svelte';
  import { CHEMIN_OPERATION, nomOperation, operation } from '../../lib/operation.svelte';
  import { nomStructure } from '../../lib/villes';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import EtoilesMontage from './EtoilesMontage.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.operation;
  const planetes: Record<string, string> = textes.jeu.planetes;
  const TEINTES: Record<string, string> = { teide: '#43d1ff', aliare: '#e0803a', celean: '#b8ccff' };
  const page = $derived(operation.page);
  const concerne = $derived(['raider', 'support', 'logistic'].includes(vue.etat.ligue ?? ''));
  const lignes = $derived(
    page === null
      ? []
      : [
          { o: page.attaque, quoi: t.bandeau_attaque },
          { o: page.defense, quoi: t.bandeau_defense },
        ],
  );
</script>

{#if page && concerne}
  <Lien vers={CHEMIN_OPERATION} classe="bandeau-operation">
    <span class="titre">
      <b>{nomOperation(page.semaine, vue.etat.ligue === 'support' ? page.defense.attaquante : page.attaque.attaquante)}</b>
      <EtoilesMontage n={page.etoiles} taille={16} />
    </span>
    {#each vue.etat.ligue === 'support' ? [...lignes].reverse() : lignes as { o, quoi } (o.attaquante)}
      <span class="camp" style:--c={TEINTES[o.attaquante] ?? '#8fb0d3'}>
        <span class="dit"><em>{quoi}</em> {nomStructure(o.cible)}, {planetes[o.visee] ?? o.visee}<small>{o.reussie ? t.gagnee : remplir(t.score, { n: nombre(Math.min(o.degats, o.objectif)), objectif: nombre(o.objectif) })}</small></span>
        <i class="jauge"><i style:width="{Math.min(1, o.degats / o.objectif) * 100}%"></i></i>
      </span>
    {/each}
  </Lien>
{/if}

<style>
  :global(.bandeau-operation) {
    display: grid;
    grid-template-columns: minmax(180px, auto) repeat(2, minmax(0, 1fr));
    align-items: center;
    gap: 12px 26px;
    padding: 14px 18px;
    border: 1px solid rgba(120, 190, 255, 0.24);
    background: linear-gradient(90deg, rgba(12, 28, 50, 0.92), rgba(6, 14, 28, 0.86));
    color: #d9e6f5;
    text-decoration: none;
  }
  :global(.bandeau-operation:hover) {
    border-color: rgba(120, 190, 255, 0.6);
  }
  .titre {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .titre b {
    font: 700 20px/1.1 var(--titre);
    color: #fff;
  }
  .camp {
    display: flex;
    flex-direction: column;
    gap: 7px;
    min-width: 0;
  }
  .dit {
    display: flex;
    flex-wrap: wrap;
    gap: 0 6px;
    font: 14px var(--corps);
  }
  em {
    font-style: normal;
    font-weight: 700;
    color: var(--c);
  }
  small {
    margin-left: auto;
    font-size: 13.5px;
    font-variant-numeric: tabular-nums;
    color: #a9c3de;
  }
  .jauge {
    display: block;
    height: 6px;
    background: rgba(120, 190, 255, 0.14);
  }
  .jauge i {
    display: block;
    height: 100%;
    background: var(--c);
  }
  :global(.fd.etroit .bandeau-operation) {
    grid-template-columns: minmax(0, 1fr);
  }
  :global(.fd.etroit) .titre {
    flex-direction: row;
    justify-content: space-between;
    align-items: center;
  }
</style>
