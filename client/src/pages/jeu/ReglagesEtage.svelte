<script lang="ts">
  // D906 : la part des abonnements (eau, gaz) se règle dans les encarts de la Salle des machines ; ici, la
  // capacité de l'étage, la marche des pompes, l'ordre des combustibles.
  // D882 : les réglages d'un étage d'une ligne de la Centrale, pour toutes ses pièces à la fois (le bouton
  // « Réglages » en tête de la colonne). Pompes : l'eau de la Capitale (si le réseau d'eau dessert la base :
  // abonnement ou programme d'aide) ou le forage. Chaudières : le gaz de la Capitale (si l'abonnement au gaz
  // court) ou le combustible de l'Entrepôt, et l'ordre des combustibles de la ligne. Turbines : elles suivent la
  // puissance de la Centrale, réglée pour toutes les lignes (D881 : avant, une seule source pour toute la Centrale).
  import { agir, jeu } from '../../lib/base.svelte';
  import { etageDe, forceEtage } from '../../lib/batiments';
  import { nombre, remplir } from '../../lib/format';
  import { basculer } from '../../lib/interface.svelte';
  import { TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { Piece } from '../../types/Piece';
  import type { VueBase } from '../../types/VueBase';

  let { vue, ligne, piece }: { vue: VueBase; ligne: number; piece: Piece } = $props();

  const tc = textes.jeu.centrale;
  const t = tc.sources;
  const UNITES: Record<Piece, string> = { pompe: 'm³/h', chaudiere: 't/h', turbine: 't/h' };

  const l = $derived(vue.etat.centrale.lignes[ligne]);
  const posees = $derived(l ? etageDe(l, piece).filter((g) => g !== null).length : 0);
  const capacite = $derived(l ? forceEtage(jeu.catalogue!, l, piece) : 0);
  const libre = $derived(vue.etat.tutoriel >= TUTO.LIBRE);

</script>

<dl class="kvl">
  <dt>{tc.etages[piece]}</dt>
  <dd>{posees} / {vue.centrale.emplacements_etage}</dd>
  <dt>{t.capacite}</dt>
  <dd>{nombre(capacite)} {UNITES[piece]}</dd>
</dl>

{#if piece !== 'turbine'}
  <!-- D906 : la part de l'abonnement se règle dans l'encart sous la carte de l'étage, dans la Salle des machines. -->
  <p class="note">{piece === 'pompe' ? t.encart_eau : t.encart_gaz}</p>
  {#if !libre}<p class="note">{t.apres_prise_en_main}</p>{/if}
{/if}

{#if piece === 'pompe' && l}
  <!-- D905 : les pompes peuvent être arrêtées ; la ligne ne prend alors que l'eau de l'abonnement. -->
  <p class="lab">{t.marche}</p>
  <div class="choix" role="group" aria-label={t.marche}>
    {#each [false, true] as arretees (arretees)}
      {@const pris = l.pompes_arretees === arretees}
      <button class:pris aria-pressed={pris} disabled={jeu.occupe || pris || !libre} onclick={() => void agir({ type: 'arreter_pompes', ligne, arretees })}>
        {arretees ? t.arretees : t.en_marche}
      </button>
    {/each}
  </div>
  {#if l.pompes_arretees}<p class="note">{t.pompes_arretees}</p>{/if}
{/if}

{#if piece === 'chaudiere'}
  <button class="btn sm ghost bloc" onclick={() => basculer({ genre: 'combustibles', ligne })}>{t.ordre}</button>
{:else if piece === 'turbine'}
  <p class="note">{t.turbines}</p>
  <button class="btn sm ghost bloc" onclick={() => basculer({ genre: 'puissance' })}>{tc.reglages_generaux}</button>
{/if}

<p class="note">{remplir(t.toutes, { nom: tc.etages[piece].toLowerCase(), n: ligne + 1 })}</p>

<style>
  .kvl {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 6px 12px;
    margin: 0 0 12px;
  }
  .kvl dt {
    color: #8fb0d3;
  }
  .kvl dd {
    margin: 0;
    font: 600 14px var(--chiffres, inherit);
    color: #e6f1ff;
    text-align: right;
  }
  .lab {
    margin: 4px 0 6px;
    font: 600 11px var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  .choix {
    display: flex;
    border: 1px solid rgba(120, 190, 255, 0.25);
  }
  .choix button {
    flex: 1;
    padding: 7px 12px;
    font: 600 12px var(--titre);
    letter-spacing: 0.06em;
    color: #c9dbef;
    background: rgba(4, 10, 22, 0.6);
  }
  .choix button + button {
    border-left: 1px solid rgba(120, 190, 255, 0.25);
  }
  .choix button.pris {
    color: #04101c;
    background: #43d1ff;
  }
  .choix button:disabled:not(.pris) {
    color: #5d7590;
    cursor: not-allowed;
  }
  .note {
    margin: 8px 0;
    font-size: 13px;
    line-height: 1.45;
    color: #9fb6cf;
  }
  .bloc {
    width: 100%;
    margin-top: 6px;
  }
</style>
