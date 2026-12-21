<script lang="ts">
  // D1462 (Preda, 21/12 : « savoir combien de carburant cela représente quand je fais un trajet, et si je vais en avoir assez
  // pour rentrer ou aller vers le point le plus proche pour me ravitailler ») : l'aller, puis le verdict, sous la souris
  // et dans la fiche de la destination.
  import { nombre, remplir } from '../../lib/format';
  import { nomInfra } from '../../lib/infrastructures';
  import { jeu } from '../../lib/base.svelte';
  import { nomVille } from '../../lib/villes';
  import textes from '../../textes/fr.json';
  import type { BilanCarburant } from '../../types/BilanCarburant';

  let { bilan: b, court = false }: { bilan: BilanCarburant; court?: boolean } = $props();
  const t = textes.jeu.carburant_trajet;
  const kg = (q: number) => nombre(Math.ceil(q - 1e-6));
  const reste = $derived(b.bord_kg - b.aller_kg);
  const nomPlein = $derived(
    b.plein_id === 'base' ? t.la_base : b.plein_id && b.plein_id in jeu.catalogue!.carte.villes ? nomVille(b.plein_id) : nomInfra(b.plein_id ?? ''),
  );
  const rentre = $derived(b.retour_kg !== undefined && reste + 1e-6 >= b.retour_kg);
  const atteint = $derived(b.plein_kg !== undefined && reste + 1e-6 >= b.plein_kg);
  /** Le plein le plus proche ne se dit pas quand c'est la base et que le retour le dit déjà. */
  const ailleurs = $derived(b.plein_id !== undefined && b.plein_id !== 'base');
</script>

<div class="bilan" class:court>
  <span class:mal={reste < -1e-6}>{remplir(t.aller, { kg: kg(b.aller_kg), bord: nombre(Math.floor(b.bord_kg)) })}</span>
  {#if reste < -1e-6}
    <b class="mal">{remplir(t.trop_court, { kg: kg(-reste) })}</b>
  {:else}
    {#if !court}<span>{remplir(t.reste, { kg: nombre(Math.floor(reste)) })}</span>{/if}
    {#if b.retour_kg === undefined}
      <span class="mal">{t.sans_retour}</span>
    {:else}
      <span class:bon={rentre} class:mal={!rentre && !atteint} class:juste={!rentre && atteint}>
        {remplir(rentre ? t.retour_ok : t.retour_non, { kg: kg(b.retour_kg), manque: kg(b.retour_kg - reste) })}
      </span>
    {/if}
    {#if ailleurs && b.plein_kg !== undefined && (!court || !rentre)}
      <span class:bon={atteint} class:mal={!atteint}>
        {remplir(atteint ? t.plein_ok : t.plein_non, { lieu: nomPlein, kg: kg(b.plein_kg), manque: kg(b.plein_kg - reste) })}
      </span>
    {/if}
    {#if !rentre && !atteint}<b class="mal">{t.bloquee}</b>{/if}
  {/if}
</div>

<style>
  .bilan {
    display: grid;
    gap: 3px;
    font-size: 13px;
    line-height: 1.4;
    color: #c9dbef;
  }
  .bilan.court {
    gap: 0;
  }
  .bon {
    color: #5fe0a0;
  }
  .juste {
    color: #ffb547;
  }
  .mal {
    color: #ff8a8a;
  }
</style>
