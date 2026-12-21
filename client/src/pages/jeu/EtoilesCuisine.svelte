<script lang="ts">
  // D1433 : les deux notes d'une version de recette, de 1 à 5.
  import { remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';

  let { x }: { x: { productivite: number; consommation: number } } = $props();
  const t = textes.jeu.cuisine;
  const notes = $derived([
    { nom: t.productivite, n: x.productivite },
    { nom: t.consommation, n: x.consommation },
  ]);
</script>

<span class="notes">
  {#each notes as v (v.nom)}
    <span class="k">{v.nom}</span>
    <span class="et" role="img" aria-label={remplir(t.etoiles, { nom: v.nom, n: v.n })}>{'★'.repeat(v.n)}<i>{'★'.repeat(5 - v.n)}</i></span>
  {/each}
</span>

<style>
  .notes {
    display: inline-flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 2px 8px;
  }
  .k {
    font: 600 11px var(--titre);
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: #8fa6c2;
  }
  .et {
    color: #ffcf5a;
    letter-spacing: 1px;
    white-space: nowrap;
    margin-right: 6px;
  }
  i {
    font-style: normal;
    color: rgba(255, 207, 90, 0.22);
  }
</style>
