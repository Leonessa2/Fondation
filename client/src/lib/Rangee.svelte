<script module lang="ts">
  export type Place = { nom: string; generation: number; detail: string; alerte?: string; fixe?: boolean };
  export type Option = { generation: number; nom: string; detail: string; stock: number };
</script>

<script lang="ts">
  // Une rangée d'emplacements (ROBX de la Foreuse, personnel, baies de calcul) : ce qui est en
  // place, les places libres, et de quoi ajouter un objet pris dans l'Entrepôt.
  import textes from '../textes/fr.json';
  import { jeu } from './base.svelte';
  import { CHEMINS } from './ecrans';
  import { remplir } from './format';
  import Icone from './Icone.svelte';
  import { COULEURS_GENERATION, SIGNES } from './icones';
  import Lien from './Lien.svelte';

  let {
    titre,
    note,
    places,
    libres,
    options,
    texteAjouter,
    ajouter,
    retirer,
  }: {
    titre: string;
    note: string;
    places: Place[];
    libres: number;
    options: Option[];
    texteAjouter: string;
    ajouter: (generation: number) => Promise<boolean>;
    retirer: (position: number) => void;
  } = $props();

  const commun = textes.jeu.commun;
  let ouvert = $state(false);

  async function choisir(generation: number) {
    if (await ajouter(generation)) ouvert = false;
  }
</script>

<div class="rangee">
  <div class="tete">
    <h3>{titre}</h3>
    <span class="mono note">{note}</span>
  </div>
  <ul>
    {#each places as place, position (position)}
      <li class:alerte={place.alerte !== undefined}>
        <span class="pastille" style:background={COULEURS_GENERATION[place.generation]}></span>
        <span class="corps">
          <span class="nom">{place.nom}</span>
          <span class="mono detail">{place.alerte ?? place.detail}</span>
        </span>
        {#if !place.fixe}
          <button
            class="bouton-icone"
            disabled={jeu.occupe}
            aria-label="{commun.retirer} : {place.nom}"
            onclick={() => retirer(position)}
          >
            <Icone trace={SIGNES.croix} taille={16} />
          </button>
        {/if}
      </li>
    {/each}
    {#if libres > 0}
      <li class="libre">
        <button class="ajout" aria-expanded={ouvert} onclick={() => (ouvert = !ouvert)}>
          <Icone trace={SIGNES.plus} taille={16} />
          <span>{texteAjouter}</span>
        </button>
      </li>
    {/if}
  </ul>
  {#if ouvert && libres > 0}
    <div class="choix">
      {#each options as option (option.generation)}
        <button class="option" disabled={jeu.occupe} onclick={() => choisir(option.generation)}>
          <span style:color={COULEURS_GENERATION[option.generation]}>{option.nom}</span>
          <span class="mono">{option.detail}</span>
          <span class="discret">{remplir(commun.en_stock, { n: option.stock })}</span>
        </button>
      {:else}
        <p class="aide">
          {commun.rien_en_stock}
          <Lien vers={CHEMINS.metropole}>{commun.acheter_metropole}</Lien>
        </p>
      {/each}
    </div>
  {/if}
</div>

<style>
  .rangee {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }
  .tete {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 0.75rem;
    flex-wrap: wrap;
  }
  h3 {
    font-size: 0.86rem;
    letter-spacing: 0.18em;
    text-transform: uppercase;
    color: var(--secondaire);
  }
  .note {
    font-size: 0.85rem;
    color: var(--secondaire);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 200px), 1fr));
    gap: 0.4rem;
  }
  li {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    min-height: 52px;
    padding: 0.3rem 0.4rem 0.3rem 0.65rem;
    border: 1px solid var(--lisere-fort);
    background: rgba(2, 6, 14, 0.55);
  }
  li.alerte {
    border-color: rgba(255, 181, 71, 0.5);
  }
  li.alerte .detail {
    color: var(--attention);
  }
  li.libre {
    padding: 0;
    border-style: dashed;
  }
  .pastille {
    width: 6px;
    align-self: stretch;
    margin: 0.2rem 0;
    flex: none;
  }
  .corps {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    line-height: 1.25;
  }
  .nom {
    font-weight: 600;
    font-size: 0.95rem;
  }
  .detail {
    font-size: 0.8rem;
    color: var(--secondaire);
  }
  .ajout {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 0.5rem;
    min-height: 50px;
    padding: 0 0.6rem;
    border: 0;
    background: transparent;
    color: var(--accent);
    font: 600 0.84rem var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    cursor: pointer;
  }
  .ajout:hover,
  .ajout[aria-expanded='true'] {
    background: rgba(67, 209, 255, 0.08);
  }
  .choix {
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
    padding: 0.75rem;
    border: 1px solid var(--lisere-fort);
    background: rgba(2, 6, 14, 0.7);
  }
  .option {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0.2rem 0.9rem;
    min-height: 44px;
    padding: 0.5rem 0.75rem;
    border: 1px solid var(--lisere);
    border-radius: 3px;
    background: transparent;
    color: var(--texte);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .option:hover:not(:disabled) {
    border-color: var(--accent);
    background: rgba(67, 209, 255, 0.08);
  }
  .option:disabled {
    cursor: progress;
    opacity: 0.6;
  }
</style>
