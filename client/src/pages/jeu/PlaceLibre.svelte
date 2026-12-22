<script lang="ts">
  // D1535 : une place libre se touche. Un seul objet qui va là dans l'Entrepôt : il s'y pose ; plusieurs : on choisit entre
  // eux ici ; aucun : la case le dit.
  import { enStock, jeu, nomObjet } from '../../lib/base.svelte';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import textes from '../../textes/fr.json';

  let { objets, sous, nom, poser }: { objets: string[]; sous: string; nom?: string; poser: (objet: string) => void } = $props();

  const t = textes.jeu.defense;
  const stock = $derived(objets.filter((o) => enStock(o) >= 1 - 1e-9));
  let ouvert = $state(false);
  function toucher(): void {
    if (stock.length === 1) poser(stock[0]);
    else ouvert = !ouvert;
  }
</script>

{#if stock.length === 0}
  <div class="libre vide">
    <Icone trace={SIGNES.plus} taille={16} couleur="#6f88ad" />
    <span>{nom ?? t.libre}</span>
    <small>{t.rien_a_poser}</small>
  </div>
{:else if ouvert && stock.length > 1}
  <div class="libre choix">
    {#each stock as o (o)}
      <button disabled={jeu.occupe} onclick={() => { ouvert = false; poser(o); }}>
        {#if photoObjet(o)}<img src={photoObjet(o)} alt="" />{/if}<span>{nomObjet(o)} <i>× {enStock(o)}</i></span>
      </button>
    {/each}
  </div>
{:else}
  <button class="libre" disabled={jeu.occupe} aria-expanded={stock.length > 1 ? ouvert : undefined} onclick={toucher}>
    <Icone trace={SIGNES.plus} taille={18} couleur="#43d1ff" />
    <span>{nom ?? t.libre}</span>
    <small>{stock.length === 1 ? nomObjet(stock[0]) : sous}</small>
  </button>
{/if}

<style>
  .libre {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 5px;
    box-sizing: border-box;
    width: var(--item-largeur);
    min-height: var(--item-hauteur);
    padding: 10px;
    border: 1px dashed rgba(67, 209, 255, 0.55);
    background: rgba(4, 10, 22, 0.4);
    color: #e8f3ff;
    font: 400 13px var(--corps);
    text-align: center;
  }
  button.libre {
    cursor: pointer;
  }
  button.libre:hover {
    border-style: solid;
    background: rgba(67, 209, 255, 0.1);
  }
  .vide {
    border-color: rgba(120, 190, 255, 0.35);
    color: #c9dbef;
  }
  .libre small {
    font-size: 12px;
    color: #8fb0d3;
  }
  .choix {
    align-items: stretch;
    justify-content: flex-start;
    gap: 4px;
    padding: 4px;
    border-style: solid;
  }
  .choix button {
    display: flex;
    align-items: center;
    gap: 6px;
    min-height: 44px;
    padding: 3px 6px 3px 3px;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: rgba(4, 10, 22, 0.9);
    color: #e8f3ff;
    font: 400 12px/1.2 var(--corps);
    text-align: left;
    cursor: pointer;
  }
  .choix button:hover {
    border-color: #43d1ff;
  }
  .choix img {
    flex: none;
    width: 34px;
    height: 34px;
    object-fit: cover;
  }
  .choix i {
    font-style: normal;
    color: #8fb0d3;
    white-space: nowrap;
  }
</style>
