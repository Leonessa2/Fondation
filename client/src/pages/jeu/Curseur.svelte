<script lang="ts">
  // D1432 (K3) : un curseur avec − et + de part et d'autre, pour viser juste au doigt. `onglisse` suit la valeur pendant
  // le geste ; `onpose` la donne au lâcher (et à chaque appui sur − ou +).
  import textes from '../../textes/fr.json';

  let {
    valeur,
    min = 0,
    max,
    pas = 1,
    nom,
    disabled = false,
    onglisse = () => {},
    onpose = () => {},
  }: {
    valeur: number;
    min?: number;
    max: number;
    pas?: number;
    /** Ce que règle le curseur, lu par les lecteurs d'écran. */
    nom: string;
    disabled?: boolean;
    onglisse?: (n: number) => void;
    onpose?: (n: number) => void;
  } = $props();

  const t = textes.jeu.lot;
  /** Le cran voisin : une valeur entre deux crans rejoint d'abord le sien. */
  function bouger(sens: -1 | 1) {
    const cran = sens > 0 ? Math.floor(valeur / pas + 1e-9) + 1 : Math.ceil(valeur / pas - 1e-9) - 1;
    const n = Math.min(max, Math.max(min, cran * pas));
    onglisse(n);
    onpose(n);
  }
</script>

<span class="crans">
  <button type="button" aria-label={t.moins} disabled={disabled || valeur <= min} onclick={() => bouger(-1)}>−</button>
  <input
    type="range"
    aria-label={nom}
    {min}
    {max}
    step={pas}
    value={valeur}
    {disabled}
    oninput={(ev) => onglisse(Number(ev.currentTarget.value))}
    onchange={(ev) => onpose(Number(ev.currentTarget.value))}
  />
  <button type="button" aria-label={t.plus} disabled={disabled || valeur >= max} onclick={() => bouger(1)}>+</button>
</span>

<style>
  .crans {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: 8px;
  }
  button {
    width: 30px;
    height: 30px;
    padding: 0;
    border: 1px solid rgba(120, 190, 255, 0.3);
    background: rgba(8, 18, 34, 0.8);
    color: #e8f3ff;
    font: 700 16px/1 var(--corps);
    cursor: pointer;
  }
  button:hover:not(:disabled) {
    border-color: #43d1ff;
  }
  button:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }
  input {
    width: 100%;
    min-width: 0;
    margin: 0;
    accent-color: #4fb8ff;
  }
  :global(.fd.etroit) button {
    width: 44px;
    height: 44px;
  }
  :global(.fd.etroit) input {
    height: 44px;
  }
</style>
