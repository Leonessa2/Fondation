<script lang="ts">
  // Le bloc « améliorer / rétrograder » d'un bâtiment (bannière sur PC, accordéon sur téléphone).
  // Le clic ouvre la fiche dans le visiophone (prix, durée, Rétrograder) ; rien n'est dépensé avant (D548).
  import { jeu } from '../../lib/base.svelte';
  import { rebours, remplir } from '../../lib/format';
  import { basculer, estSelection } from '../../lib/interface.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBatiment } from '../../types/VueBatiment';

  // `vise` : la prise en main désigne ce bouton, il clignote.
  let { fiche, vise = false }: { fiche: VueBatiment; vise?: boolean } = $props();
  /** D1625 : la base met de côté les matériaux de ce niveau : combien sont réunis. */
  const cote = $derived.by(() => {
    const p = jeu.vue?.etat.preparations?.find((x) => x.batiment === fiche.id);
    const m = fiche.amelioration?.materiaux ?? [];
    return p && m.length > 0 ? { n: m.filter((x) => (p.mis[x.objet] ?? 0) + 1e-6 >= x.quantite).length, total: m.length } : null;
  });

  const t = textes.jeu.travaux;
  const tmat = textes.jeu.materiaux;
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
    {#if cote}<span class="cote" class:pret={cote.n === cote.total}>{cote.n === cote.total ? tmat.pret : remplir(tmat.de_cote, cote)}</span>{/if}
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
  .cote {
    font: 12px var(--mono);
    color: #ffcf7a;
    text-align: right;
  }
  .cote.pret {
    color: #5be49b;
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
