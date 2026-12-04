<script lang="ts">
  // Le bloc « améliorer / rétrograder » d'un bâtiment (bannière sur PC, accordéon sur téléphone).
  // Le clic ouvre la fiche de confirmation ; rien n'est dépensé avant.
  import { duree, nombre, rebours, remplir } from '../../lib/format';
  import { basculer, estSelection } from '../../lib/interface.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBatiment } from '../../types/VueBatiment';

  // `vise` : la prise en main désigne ce bouton, il clignote.
  let { fiche, vise = false }: { fiche: VueBatiment; vise?: boolean } = $props();

  const t = textes.jeu.travaux;
  const blocages: Record<string, string> = textes.jeu.blocages;
</script>

<div class="travaux">
  {#if fiche.recharge_restante_s > 0}
    <button class="btn recharge" disabled>{t.recharge} · {rebours(fiche.recharge_restante_s)}</button>
  {:else if !fiche.amelioration}
    <button class="btn" disabled>{t.niveau_max}</button>
  {:else}
    <button
      class="btn"
      class:plein={fiche.refus === undefined}
      class:clignote={vise && !estSelection({ genre: 'travaux', batiment: fiche.id, sens: 1 })}
      onclick={() => basculer({ genre: 'travaux', batiment: fiche.id, sens: 1 })}
    >
      {t.ameliorer} · {remplir(t.niv, { n: fiche.niveau + 1 })}
    </button>
  {/if}
  {#if fiche.amelioration}
    <p class="info" class:wa={fiche.refus !== undefined && fiche.recharge_restante_s === 0}>
      {#if fiche.refus !== undefined && fiche.recharge_restante_s === 0}
        {blocages[fiche.refus] ?? fiche.refus}
      {:else}
        {nombre(fiche.amelioration.tx)} TX · {duree(fiche.amelioration.recharge_s)}
      {/if}
    </p>
  {/if}
  {#if fiche.niveau > 0 && fiche.recharge_restante_s === 0}
    <button class="retro" onclick={() => basculer({ genre: 'travaux', batiment: fiche.id, sens: -1 })}>
      {t.retrograder} · {remplir(t.niv, { n: fiche.niveau - 1 })}
    </button>
  {/if}
</div>

<style>
  .travaux {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 186px;
  }
  .btn.recharge:disabled {
    opacity: 1;
    border-color: rgba(255, 181, 71, 0.5);
    background: rgba(0, 0, 0, 0.6);
    color: #ffcf7a;
    font-family: var(--mono);
    font-weight: 400;
    letter-spacing: 1px;
  }
  .info {
    padding: 3px 8px;
    background: rgba(0, 0, 0, 0.55);
    font: 11px var(--mono);
    color: #c9dbef;
    text-align: center;
  }
  .retro {
    height: 24px;
    border: 1px solid rgba(120, 190, 255, 0.2);
    background: transparent;
    color: #8fb0d3;
    font: 700 10px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
    cursor: pointer;
  }
  .retro:hover {
    border-color: #ffb547;
    color: #ffcf7a;
  }
  :global(.fd.etroit) .retro {
    height: 36px;
  }
</style>
