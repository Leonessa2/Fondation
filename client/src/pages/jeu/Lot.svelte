<script lang="ts">
  // Un bouton et, à sa droite, un petit − / + pour choisir combien d'objets sont concernés (D538),
  // et « Tout » (D550). Le même réglage partout : ranger, poser, charger au Quai.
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
    pas = 1,
    format = String,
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
    /** De combien − et + changent la quantité (100 pour ce qui se compte en kg). */
    pas?: number;
    /** Comment afficher la quantité (par défaut : le nombre). */
    format?: (n: number) => string;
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
      <button aria-label={t.moins} disabled={bloque || combien <= 1} onclick={() => (choix = Math.max(1, combien - pas))}>−</button>
      <output>{format(combien)}</output>
      <button aria-label={t.plus} disabled={bloque || combien >= max} onclick={() => (choix = Math.min(max, combien + pas))}>+</button>
      <button class="tout" aria-pressed={combien === max} disabled={bloque} onclick={() => (choix = max)}>{t.tout}</button>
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
  .nombre .tout {
    width: auto;
    padding: 0 8px;
    border-left: 1px solid rgba(120, 190, 255, 0.3);
    font: 700 10px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
  }
  .nombre .tout[aria-pressed='true'] {
    background: rgba(67, 209, 255, 0.16);
    color: #e8f3ff;
  }
  output {
    display: grid;
    place-items: center;
    min-width: 22px;
    padding: 0 4px;
    font: 700 13px var(--mono);
    color: #e8f3ff;
  }
  :global(.fd.etroit) .nombre button:not(.tout) {
    width: 40px;
  }
  :global(.fd.etroit) .nombre button {
    min-height: 40px;
  }
</style>
