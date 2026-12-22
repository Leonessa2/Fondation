<script lang="ts">
  // D1432 (audit ergonomie, W1, W2) : avant d'attaquer une ruche, qui est en face (ses Aiguillons et ses Sporuleurs
  // compris), les chances que donne le moteur et ce qu'on risque ; puis l'attaque, confirmée dans son bouton. Le même bloc
  // sur la page de la flotte et sur la carte.
  import { untrack } from 'svelte';
  import { agir, jeu } from '../../lib/base.svelte';
  import { nomGenre, santeRuche } from '../../lib/combat.svelte';
  import { cleEstimation, estimerAttaque } from '../../lib/estimation';
  import { nombre, remplir } from '../../lib/format';
  import type { Ordres } from '../../lib/plan.svelte';
  import textes from '../../textes/fr.json';
  import type { Estimation } from '../../types/Estimation';
  import type { VueBase } from '../../types/VueBase';
  import PlanAssaut from './PlanAssaut.svelte';

  /** `fixe` : dans une fiche qui défile, le bouton reste au bas. */
  let { vue, numero, ruche, libelle, attaquer, fixe = false }: { vue: VueBase; numero: number; ruche: number; libelle: string; attaquer: () => void; fixe?: boolean } = $props();

  const t = textes.jeu.combat;
  let estimation = $state.raw<Estimation | null>(null);
  let sur = $state(false);
  const cle = $derived(cleEstimation(vue, numero, ruche));
  $effect(() => {
    void cle;
    let abandon = false;
    untrack(() => {
      sur = false;
      void estimerAttaque(vue, numero, ruche).then((e) => {
        if (!abandon) estimation = e;
      });
    });
    return () => (abandon = true);
  });
  const ennemis = $derived(
    (estimation?.ennemis ?? []).map(([g, n]) => (g === 'ruche' ? nomGenre(g, 1) : `${n} ${nomGenre(g, n)}`)).join(' · '),
  );
</script>

{#if estimation}
  {@const e = estimation}
  <p class="ennemis">{ennemis}</p>
  {#if e.vehicules > 0}
    <!-- D1516 : les ordres se donnent avant l'attaque ; les chances, dessous, en tiennent compte. -->
    <PlanAssaut ordres={vue.etat.flottes[numero].assaut as Ordres} manoeuvres={e.manoeuvres} occupe={jeu.occupe} changer={(ordres) => void agir({ type: 'plan_assaut', flotte: numero, ordres })} />
  {/if}
  {#if e.vehicules === 0}
    <p class="manque">{t.sans_arme}</p>
  {:else}
    <dl class="estimation">
      <div><dt>{remplir(e.vehicules > 1 ? t.combattants_n : t.combattant_1, { n: e.vehicules })}</dt><dd>{remplir(t.forces, { puissance: nombre(e.puissance), pv: nombre(e.pv) })}</dd></div>
      <div><dt>{t.en_face}</dt><dd>{remplir(t.forces, { puissance: nombre(e.puissance_ennemie), pv: nombre(e.pv_ennemis) })}</dd></div>
      <div class="avis {e.avis}"><dt>{t.avis[e.avis]}</dt><dd>{e.avis === 'usure' && e.victoires_pct < 1 ? t.chances_usure : remplir(t.chances, { pct: nombre(e.victoires_pct) })}</dd></div>
    </dl>
    <p class="risque">
      {remplir(t.pertes, { n: nombre(e.perdus, e.perdus < 1 ? 1 : 0), total: e.vehicules, pct: nombre(santeRuche(ruche) * 100 - e.reste_ruche_pct, 1) })}
      {#if e.defaites_pct >= 1}{remplir(t.risque_soute, { pct: nombre(e.defaites_pct) })}{/if}
    </p>
  {/if}
  <div class="lancer" class:fixe>
  <button
    class="btn plein attaquer"
    disabled={jeu.occupe || e.vehicules === 0}
    onclick={() => {
      if (!sur) {
        sur = true;
        return;
      }
      sur = false;
      attaquer();
    }}
    onblur={() => (sur = false)}
  >
    {sur ? t.attaquer_sur : libelle}
  </button>
  </div>
{/if}

<style>
  p,
  dl,
  dd {
    margin: 0;
  }
  .ennemis::first-letter {
    text-transform: uppercase;
  }
  p {
    font-size: 13px;
    line-height: 1.45;
    color: #c9dbef;
  }
  .manque {
    color: #ffb547;
  }
  .estimation {
    align-self: stretch;
    border: 1px solid rgba(120, 190, 255, 0.16);
  }
  .estimation div {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 2px 10px;
    padding: 6px 10px;
    border-bottom: 1px solid rgba(120, 190, 255, 0.1);
    font-size: 13px;
  }
  .estimation div:last-child {
    border-bottom: 0;
  }
  dt {
    color: #9db6d8;
  }
  dd {
    color: #e8f3ff;
  }
  .avis {
    --ton: #ffb547;
    background: color-mix(in srgb, var(--ton) 10%, transparent);
  }
  .avis.perdu {
    --ton: #ff7a7a;
  }
  .avis.favorable {
    --ton: #5fe0a0;
  }
  .avis dt {
    color: var(--ton);
    font: 700 14px var(--titre);
    letter-spacing: 1px;
    text-transform: uppercase;
  }
  .lancer {
    display: grid;
  }
  .lancer.fixe {
    position: sticky;
    bottom: -12px;
    z-index: 1;
    margin: 0 -12px;
    padding: 8px 12px 10px;
    background: rgb(5, 11, 23);
    border-top: 1px solid rgba(120, 190, 255, 0.16);
  }
  .lancer.fixe .btn {
    min-height: 44px;
  }
  .btn.plein.attaquer,
  .btn.plein.attaquer:hover:not(:disabled) {
    background: #c42a3a;
    border-color: #ff5263;
    color: #fff;
  }
</style>
