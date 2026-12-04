<script lang="ts">
  // Un bouton et, à sa droite, un petit − / + pour choisir combien d'objets sont concernés (D538).
  import { untrack } from 'svelte';
  import { jeu } from '../../lib/base.svelte';
  import textes from '../../textes/fr.json';

  let {
    max,
    libelle,
    onvalide,
    depart,
    classe = 'plein',
    clignote = false,
    disabled = false,
  }: {
    /** Le plus qu'on puisse faire d'un coup. */
    max: number;
    libelle: string;
    onvalide: (combien: number) => void;
    /** Quantité proposée au départ (par défaut : tout). */
    depart?: number;
    classe?: string;
    clignote?: boolean;
    disabled?: boolean;
  } = $props();

  const t = textes.jeu.lot;
  /** Le choix du joueur (null : la quantité proposée). */
  let choix = $state<number | null>(untrack(() => depart ?? null));
  const combien = $derived(Math.max(1, Math.min(choix ?? max, max)));
  const bloque = $derived(disabled || jeu.occupe || max < 1);
</script>

<div class="lot">
  <button class="btn {classe}" class:clignote disabled={bloque} onclick={() => onvalide(combien)}>{libelle}</button>
  {#if max > 1}
    <div class="nombre" role="group" aria-label={t.quantite}>
      <button aria-label={t.moins} disabled={bloque || combien <= 1} onclick={() => (choix = combien - 1)}>−</button>
      <output>{combien}</output>
      <button aria-label={t.plus} disabled={bloque || combien >= max} onclick={() => (choix = combien + 1)}>+</button>
    </div>
  {/if}
</div>

<style>
  .lot {
    display: flex;
    align-items: stretch;
    gap: 6px;
  }
  .lot > .btn {
    flex: 1;
    min-width: 0;
    height: auto;
    min-height: 34px;
    padding-block: 6px;
    white-space: normal;
  }
  .nombre {
    flex: none;
    display: flex;
    align-items: stretch;
    border: 1px solid rgba(120, 190, 255, 0.3);
  }
  .nombre button {
    width: 26px;
    border: 0;
    background: transparent;
    color: #9fdcff;
    font: 700 16px var(--mono);
    cursor: pointer;
  }
  .nombre button:hover:not(:disabled) {
    background: rgba(67, 209, 255, 0.16);
  }
  .nombre button:disabled {
    opacity: 0.3;
    cursor: not-allowed;
  }
  output {
    display: grid;
    place-items: center;
    min-width: 22px;
    font: 700 13px var(--mono);
    color: #e8f3ff;
  }
  :global(.fd.etroit) .nombre button {
    width: 40px;
    min-height: 40px;
  }
</style>
