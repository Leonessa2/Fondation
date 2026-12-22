<script lang="ts">
  // D1528 : raider une colonie depuis sa fiche : la flotte, ses trois ordres (ceux de la colonie ne se voient qu'après un
  // raid), et le départ. Avec une seule flotte à portée, rien à choisir.
  import { agir, jeu } from '../../lib/base.svelte';
  import { nomFlotte } from '../../lib/flottes';
  import { remplir } from '../../lib/format';
  import { ordresVus, type Ordres } from '../../lib/plan.svelte';
  import textes from '../../textes/fr.json';
  import type { Colonie } from '../../types/Colonie';
  import type { VueBase } from '../../types/VueBase';
  import PlanAssaut from './PlanAssaut.svelte';

  let { vue, colonie, numeros, duree, raider }: { vue: VueBase; colonie: Colonie; numeros: number[]; duree: (numero: number) => string; raider: (numero: number) => void } = $props();

  const t = textes.jeu.raid;
  let choisie = $state<number | null>(null);
  const numero = $derived(choisie !== null && numeros.includes(choisie) ? choisie : numeros[0]);
</script>

{#if numeros.length > 1}
  <div class="flottes" role="group" aria-label={textes.jeu.plan.raid.titre}>
    {#each numeros as n (n)}
      <button class:ici={n === numero} aria-pressed={n === numero} onclick={() => (choisie = n)}>{nomFlotte(vue, n)}</button>
    {/each}
  </div>
{/if}
<PlanAssaut ordres={vue.etat.flottes[numero].assaut as Ordres} vus={ordresVus(vue, colonie.nom)} occupe={jeu.occupe} changer={(ordres) => void agir({ type: 'plan_assaut', flotte: numero, ordres })} />
<button class="btn plein rouge" disabled={jeu.occupe} onclick={() => raider(numero)}>{remplir(t.raider, { nom: nomFlotte(vue, numero) })}{duree(numero)}</button>

<style>
  .flottes {
    align-self: stretch;
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .flottes button {
    flex: 1 1 0;
    min-height: 44px;
    padding: 0 10px;
    border: 1px solid rgba(120, 190, 255, 0.2);
    background: none;
    color: #c9dbef;
    font: 600 13px var(--titre);
    white-space: nowrap;
    cursor: pointer;
  }
  .flottes .ici {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.2);
    color: #e8f3ff;
  }
  .btn.rouge,
  .btn.rouge:hover:not(:disabled) {
    align-self: stretch;
    background: #c42a3a;
    border-color: #ff5263;
    color: #fff;
  }
</style>
