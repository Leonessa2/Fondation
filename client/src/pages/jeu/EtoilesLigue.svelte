<script lang="ts">
  // D1549 : les trois étoiles d'une épreuve de ligue : leur nom, leur objectif, et la valeur du colon. En petit, trois étoiles
  // allumées ou non.
  import { direCourt, mots, objectif } from '../../lib/epreuves-ligue';
  import { remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { EpreuveSemaine } from '../../types/EpreuveSemaine';

  let { epreuve, gagnees, valeurs = null, mieux = null, petit = false }: { epreuve: EpreuveSemaine; gagnees: boolean[]; valeurs?: number[] | null; mieux?: number[] | null; petit?: boolean } = $props();

  const t = textes.jeu.epreuves_ligue;
  const ETOILE = 'M12 2.6l2.9 6.1 6.6.9-4.8 4.6 1.2 6.6L12 17.6l-5.9 3.2 1.2-6.6L2.5 9.6l6.6-.9z';
  const lignes = $derived(mots(epreuve.ligue).objectifs.map((nom, i) => ({ nom, cible: objectif(epreuve, i), valeur: valeurs ? direCourt(epreuve.ligue, i, valeurs[i]) : null, mieux: mieux ? direCourt(epreuve.ligue, i, mieux[i]) : null })));
</script>

<ul class:petit>
  {#each lignes as l, i (i)}
    <li class:gagnee={gagnees[i]} title={petit ? `${l.nom} : ${l.cible}` : undefined}>
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d={ETOILE} /></svg>
      {#if petit}
        <span class="lu">{l.nom} : {l.cible}</span>
      {:else}
        <span class="dit"><b>{l.nom}</b><span>{l.cible}</span></span>
        {#if l.valeur}<span class="valeur">{l.valeur}</span>{:else if l.mieux}<span class="valeur ancien">{remplir(t.ton_mieux, { v: l.mieux })}</span>{/if}
      {/if}
    </li>
  {/each}
</ul>

<style>
  ul {
    display: flex;
    flex-direction: column;
    gap: 10px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  ul.petit {
    flex-direction: row;
    gap: 4px;
  }
  li {
    display: flex;
    align-items: center;
    gap: 12px;
    min-width: 0;
  }
  svg {
    flex: none;
    width: 30px;
    height: 30px;
    fill: rgba(143, 176, 211, 0.1);
    stroke: #6f88ad;
    stroke-width: 1.4;
    stroke-linejoin: round;
  }
  .petit svg {
    width: 20px;
    height: 20px;
  }
  .gagnee svg {
    fill: #f2c14e;
    stroke: #ffe09a;
    filter: drop-shadow(0 0 7px rgba(242, 193, 78, 0.55));
  }
  .dit {
    display: flex;
    flex-direction: column;
    gap: 1px;
    min-width: 0;
    font-size: 14px;
    line-height: 1.3;
    color: #b9cbe0;
  }
  b {
    font: 600 16px/1.2 var(--titre);
    color: #e8f3ff;
  }
  .valeur {
    margin-left: auto;
    padding-left: 10px;
    font: 700 20px/1.1 var(--titre);
    white-space: nowrap;
    text-align: right;
    color: #e8f3ff;
  }
  .gagnee .valeur {
    color: #ffd97a;
  }
  .ancien {
    font: 500 14px var(--corps);
    color: #9db9d8;
  }
  .lu {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }
</style>
