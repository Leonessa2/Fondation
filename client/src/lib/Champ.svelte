<script lang="ts">
  // Un champ de formulaire : libellé, saisie, aide. Les mots de passe ont un bouton Afficher / Masquer.
  import textes from '../textes/fr.json';

  let {
    libelle,
    valeur = $bindable(''),
    type = 'text',
    aide,
    autocomplete,
    minlength,
    maxlength,
    requis = true,
  }: {
    libelle: string;
    valeur?: string;
    type?: 'text' | 'email' | 'password';
    aide?: string;
    autocomplete?: HTMLInputElement['autocomplete'];
    minlength?: number;
    maxlength?: number;
    requis?: boolean;
  } = $props();

  const id = $props.id();
  let visible = $state(false);
  const typeReel = $derived(type === 'password' && visible ? 'text' : type);
</script>

<div class="champ">
  <label for={id}>{libelle}</label>
  <div class="saisie">
    <input
      {id}
      type={typeReel}
      bind:value={valeur}
      {autocomplete}
      {minlength}
      {maxlength}
      required={requis}
      spellcheck="false"
      autocapitalize="off"
      aria-describedby={aide ? `${id}-aide` : undefined}
    />
    {#if type === 'password'}
      <button type="button" class="oeil" onclick={() => (visible = !visible)} aria-pressed={visible}>
        {visible ? textes.commun.masquer : textes.commun.afficher}
      </button>
    {/if}
  </div>
  {#if aide}<p class="discret" id="{id}-aide">{aide}</p>{/if}
</div>

<style>
  .champ {
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
  }
  label {
    font-family: var(--titre);
    font-weight: 600;
    font-size: 0.82rem;
    letter-spacing: 0.16em;
    text-transform: uppercase;
    color: var(--secondaire);
  }
  .saisie {
    display: flex;
    border: 1px solid var(--lisere-fort);
    background: rgba(2, 6, 14, 0.6);
    transition: border-color 0.15s;
  }
  .saisie:focus-within {
    border-color: var(--accent);
    box-shadow: 0 0 0 1px var(--accent);
  }
  input {
    flex: 1;
    min-width: 0;
    height: 46px;
    padding: 0 0.85rem;
    border: 0;
    background: transparent;
    color: var(--texte);
    /* 16 px au minimum : sinon iOS zoome sur le champ. */
    font: 400 1rem var(--corps);
    outline: none;
  }
  .oeil {
    border: 0;
    border-left: 1px solid var(--lisere);
    background: transparent;
    color: var(--secondaire);
    padding: 0 0.8rem;
    font: 600 0.75rem var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    cursor: pointer;
  }
  .oeil:hover {
    color: var(--accent);
  }
</style>
