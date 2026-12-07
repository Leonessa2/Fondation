<script lang="ts">
  // Le demi-tour du pillard (D693, D43) : sur la route de son raid, la flotte rentre à son escale au même
  // pas (le retour prend le temps déjà roulé). Un poursuivant qui arrive au point de rencontre avant ce
  // retour la rattrape quand même ; les autres sont semés. Avec le radar de bord (D692), on le sait avant
  // de choisir.
  import { demander, jeu } from '../../lib/base.svelte';
  import { finRaid, nomFlotte, poursuivantes, raidDe } from '../../lib/flottes';
  import { api } from '../../lib/api';
  import { rebours, remplir } from '../../lib/format';
  import { nomVille } from '../../lib/villes';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue, numero, instant }: { vue: VueBase; numero: number; instant: number } = $props();

  const t = textes.jeu.demi_tour;
  const flotte = $derived(vue.etat.flottes[numero]);
  const raid = $derived(flotte ? raidDe(flotte) : null);
  const ville = $derived(nomVille(flotte?.saut?.ville ?? ''));
  /** L'heure du retour si elle fait demi-tour maintenant (ou celle déjà fixée). */
  const retour = $derived(raid ? (raid.demi_tour != null ? finRaid(raid) : 2 * instant - raid.depart) : 0);
  const vues = $derived(raid ? poursuivantes(vue, numero, raid, instant) : []);
  function rentrer() {
    void demander(() => api.demiTour({ flotte: numero }), remplir(t.fait, { nom: nomFlotte(vue, numero), ville }));
  }
</script>

{#if raid && raid.arrivee > instant}
  <div class="demi-tour">
    {#if raid.demi_tour != null}
      <p class="etat">{remplir(t.en_cours, { ville, temps: rebours(Math.max(0, retour - instant)) })}</p>
      {#each vues as p (p.intercepteur + p.rencontre)}
        <p class="alerte">{remplir(t.rattrape_quand_meme, { intercepteur: p.intercepteur, temps: rebours(p.rencontre - instant) })}</p>
      {/each}
    {:else}
      {#each vues as p (p.intercepteur + p.rencontre)}
        {#if p.rencontre > retour}
          <p class="ok">{remplir(t.semerait, { intercepteur: p.intercepteur })}</p>
        {:else}
          <p class="alerte">{remplir(t.rattraperait, { intercepteur: p.intercepteur })}</p>
        {/if}
      {/each}
      <button class="btn" disabled={jeu.occupe} onclick={rentrer}>
        {remplir(t.bouton, { temps: rebours(Math.max(0, retour - instant)) })}
      </button>
      <p class="aide">{remplir(t.aide, { ville })}</p>
    {/if}
  </div>
{/if}

<style>
  .demi-tour {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 6px;
    margin: 6px 0;
  }
  p {
    margin: 0;
    font-size: 13px;
    line-height: 1.4;
  }
  .etat {
    color: #c9dbef;
  }
  .ok {
    color: #5fe0a0;
  }
  .alerte {
    color: #ffb35c;
  }
  .aide {
    font-size: 12px;
    color: #7d95b8;
  }
</style>
