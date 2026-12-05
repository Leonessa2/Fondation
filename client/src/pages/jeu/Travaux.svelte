<script lang="ts">
  // Le bloc « améliorer / rétrograder » d'un bâtiment (bannière sur PC, accordéon sur téléphone).
  // Le clic ouvre la fiche dans le visiophone (prix, durée, Rétrograder) ; rien n'est dépensé avant (D548).
  import { rebours, remplir } from '../../lib/format';
  import { basculer, estSelection } from '../../lib/interface.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBatiment } from '../../types/VueBatiment';

  // `vise` : la prise en main désigne ce bouton, il clignote.
  let { fiche, vise = false }: { fiche: VueBatiment; vise?: boolean } = $props();

  const t = textes.jeu.travaux;
</script>

<div class="travaux">
  {#if fiche.recharge_restante_s > 0}
    <button class="btn recharge" disabled>{t.recharge} · {rebours(fiche.recharge_restante_s)}</button>
  {:else if !fiche.amelioration}
    <button class="btn" onclick={() => basculer({ genre: 'travaux', batiment: fiche.id, sens: 1 })}>{t.niveau_max}</button>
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
</div>

<style>
  /* Toujours à droite (D549), même quand la bannière passe à la ligne ou sur téléphone. */
  .travaux {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 186px;
    margin-left: auto;
    align-self: flex-end;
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
</style>
