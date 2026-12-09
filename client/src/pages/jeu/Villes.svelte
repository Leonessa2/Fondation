<script lang="ts">
  // La liste des Métropoles (maquette NavRail) : une case par Métropole, avec le cœur qui choisit
  // celle qui s'ouvre d'un clic sur MÉTRO (D539).
  import { agir, jeu } from '../../lib/base.svelte';
  import { cheminVille } from '../../lib/ecrans';
  import { remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { IMAGES } from '../../lib/images';
  import Lien from '../../lib/Lien.svelte';
  import { nomVille, sousVille, trajet, villeProche, villesConnues } from '../../lib/villes';
  import { attente, TUTO, TUTO_FINI } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import { rachatDuJour } from '../../lib/ventes.svelte';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.villes_liste;
  const compagnies: Record<string, { nom: string }> = textes.jeu.compagnies;
  const prix = new Intl.NumberFormat('fr-FR', { minimumFractionDigits: 2, maximumFractionDigits: 2 });
  const debut = $derived(vue.etat.tutoriel < TUTO.LIBRE);

  /** Le minerai brut au cours du jour de la Métropole (D582). */
  function cours(compagnie: string): string {
    const taux = rachatDuJour(vue, jeu.catalogue!, 'minerai_brut', compagnie) ?? 0;
    return remplir(t.cours, { compagnie: compagnies[compagnie]?.nom ?? compagnie, prix: prix.format(taux) });
  }
</script>

<div class="villes">
  <p class="titre">{t.titre}</p>
  <ul>
    {#each villesConnues(vue) as ville (ville.id)}
      {@const favorite = vue.etat.metropole === ville.id}
      <li class:favorite>
        <Lien vers={cheminVille(ville.id)} classe="ville">
          <img src={IMAGES.metropole} alt="" />
          <span class="texte">
            <b>{nomVille(ville.id)}</b>
            <span>{sousVille(ville.id)}</span>
            <span>{cours(ville.acheteur)}</span>
            <span class="temps">{remplir(t.trajet, { temps: trajet(vue.etat.tutoriel < TUTO_FINI ? ville.delai_tutoriel_s : ville.delai_s) })}</span>
          </span>
        </Lien>
        <button
          class="coeur"
          class:clignote={attente() === 'favori' && ville.id === villeProche().id}
          aria-pressed={favorite}
          aria-label={remplir(t.favorite, { nom: nomVille(ville.id) })}
          title={t.favorite_aide}
          disabled={jeu.occupe || (debut && ville.id !== villeProche().id)}
          onclick={() => void agir({ type: 'choisir_metropole', ville: ville.id })}
        >
          <Icone trace={SIGNES.coeur} taille={17} />
        </button>
      </li>
    {/each}
  </ul>
</div>

<style>
  .villes {
    padding: 12px;
    background: rgba(4, 10, 22, 0.97);
    border: 1px solid rgba(120, 190, 255, 0.3);
    box-shadow: 0 16px 40px rgba(0, 0, 0, 0.7);
  }
  .titre {
    margin-bottom: 8px;
    font: 700 11px var(--titre);
    letter-spacing: 3px;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  ul {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  li {
    position: relative;
    border: 1px solid rgba(120, 190, 255, 0.18);
    background: rgba(120, 190, 255, 0.05);
  }
  li.favorite {
    border-color: rgba(255, 110, 150, 0.6);
  }
  li:hover {
    background: rgba(67, 209, 255, 0.12);
  }
  li :global(.ville) {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 44px 8px 8px;
    color: #c9dbef;
  }
  li :global(.ville img) {
    flex: none;
    width: 54px;
    height: 54px;
    object-fit: cover;
  }
  .texte {
    display: flex;
    flex-direction: column;
    gap: 1px;
    min-width: 0;
    font-size: 12px;
  }
  .texte b {
    font: 700 15px var(--titre);
    letter-spacing: 1px;
    color: #e8f3ff;
  }
  .temps {
    color: #9fdcff;
  }
  .coeur {
    position: absolute;
    top: 2px;
    right: 2px;
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    border: 0;
    background: transparent;
    color: #8fb0d3;
    cursor: pointer;
  }
  .coeur:hover:not(:disabled),
  .coeur[aria-pressed='true'] {
    color: #ff6e96;
  }
  .coeur[aria-pressed='true'] :global(path) {
    fill: currentColor;
  }
  .coeur:disabled {
    cursor: default;
  }
</style>
