<script lang="ts">
  // D1524 : la quantité d'un article au panier se tape au clavier, entre « − » et « + ». Sur la carte de l'article, dans le
  // panier du visiophone et dans celui du téléphone. Le vrac se comptait par pas de 100 kg : 40 clics pour un plein.
  import { fiche, nomObjet } from '../../lib/base.svelte';
  import { reglerPanier } from '../../lib/ventes.svelte';
  import textes from '../../textes/fr.json';

  let { enseigne, objet, quantite }: { enseigne: string; objet: string; quantite: number } = $props();

  function saisir(champ: HTMLInputElement) {
    const n = Math.floor(Number(champ.value));
    if (Number.isFinite(n) && n >= 1) reglerPanier(enseigne, objet, Math.min(n, 1_000_000));
    else champ.value = String(quantite);
  }
</script>

<span class="saisie">
  <input
    type="number"
    inputmode="numeric"
    min="1"
    value={quantite}
    style:width="{String(quantite).length + 1.5}ch"
    aria-label="{textes.jeu.colis.quantite} · {nomObjet(objet)}"
    onfocus={(e) => e.currentTarget.select()}
    onchange={(e) => saisir(e.currentTarget)}
  />{#if fiche(objet)?.vrac}<span>kg</span>{/if}
</span>

<style>
  .saisie {
    display: inline-flex;
    align-items: baseline;
    justify-content: center;
    gap: 4px;
    font: 700 15px/1.3 var(--corps);
    color: #e8f3ff;
    font-variant-numeric: tabular-nums;
  }
  input {
    min-width: 30px;
    padding: 2px 0;
    border: 0;
    text-decoration: underline dashed rgba(120, 190, 255, 0.55);
    text-underline-offset: 4px;
    background: none;
    color: inherit;
    font: inherit;
    text-align: center;
    appearance: textfield;
    -moz-appearance: textfield;
  }
  input:focus-visible {
    outline: 2px solid #43d1ff;
    outline-offset: 2px;
  }
  input::-webkit-inner-spin-button,
  input::-webkit-outer-spin-button {
    appearance: none;
    margin: 0;
  }
  @media (max-width: 900px) {
    input {
      height: 44px;
      min-width: 44px;
      /* 16 px : en dessous, certains téléphones agrandissent la page quand on touche le champ. */
      font-size: 16px;
    }
  }
</style>
