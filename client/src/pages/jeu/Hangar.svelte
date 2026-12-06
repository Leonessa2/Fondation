<script lang="ts">
  // Le hangar du Spatioport (D536, D537) : les vaisseaux actifs, les seuls à pouvoir former une
  // flotte. Un clic sur un emplacement ouvre sa fiche dans le visiophone (activer, désactiver).
  // Les emplacements et les flottes viennent avec le niveau du bâtiment.
  import { jeu, nomObjet } from '../../lib/base.svelte';
  import { remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { dessinObjet, SIGNES } from '../../lib/icones';
  import { manquants } from '../../lib/flottes';
  import { attente } from '../../lib/visio.svelte';
  import { photoObjet } from '../../lib/images';
  import { basculer, estSelection } from '../../lib/interface.svelte';
  import textes from '../../textes/fr.json';
  import Panneau from './circuit/Panneau.svelte';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.hangar;
  const vaisseaux = $derived(vue.etat.hangar);
  const libres = $derived(Math.max(0, vue.places.vaisseaux - vaisseaux.length));
  const pas = jeu.catalogue!.production.spatioport.places_tous_les;
  const prochain = $derived((Math.floor((vue.etat.batiments.spatioport?.niveau ?? 0) / pas) + 1) * pas);
</script>

<Panneau
  titre={t.titre}
  badge="{vaisseaux.length} / {vue.places.vaisseaux}"
  droite={remplir(t.flottes, { n: vue.places.flottes })}
  aide={t.aide}
>
  <ul>
    {#each vaisseaux as vaisseau, i (i)}
      <li>
        <button
          class="place"
          class:carcasse={manquants(vaisseau).length > 0}
          class:clignote={attente() === 'carcasse'}
          class:choisie={estSelection({ genre: 'vaisseau', position: i })}
          onclick={() => basculer({ genre: 'vaisseau', position: i })}
        >
          {#if photoObjet(vaisseau.modele)}
            <img src={photoObjet(vaisseau.modele)} alt="" />
          {:else}
            {@const dessin = dessinObjet(vaisseau.modele, 'vaisseau')}
            <Icone trace={dessin.trace} couleur={dessin.couleur} taille={46} />
          {/if}
          <span class="nom">{nomObjet(vaisseau.modele)}</span>
          {#if manquants(vaisseau).length > 0}<span class="nom petit">{t.carcasse}</span>{/if}
        </button>
      </li>
    {/each}
    {#each { length: libres }, i (i)}
      <li>
        <button
          class="place libre"
          class:choisie={i === 0 && estSelection({ genre: 'vaisseau', position: null })}
          onclick={() => basculer({ genre: 'vaisseau', position: null })}
        >
          <Icone trace={SIGNES.plus} taille={16} couleur="#6f88ad" />
          <span>{t.libre}</span>
          <small>{t.libre_sous}</small>
        </button>
      </li>
    {/each}
    {#if prochain <= jeu.catalogue!.batiments.regles.niveau_max}
      <li class="place ferme">
        <Icone trace={SIGNES.cadenas} taille={20} />
        {remplir(t.prochain, { n: prochain })}
      </li>
    {/if}
  </ul>
</Panneau>

<style>
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(130px, 140px));
    gap: 10px;
    gap: 8px;
  }
  .place {
    position: relative;
    width: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    height: 100px;
    padding: 8px;
    overflow: hidden;
    border: 1px solid rgba(95, 224, 160, 0.4);
    background: rgba(95, 224, 160, 0.06);
    color: #c9dbef;
    font-size: 12px;
    text-align: center;
  }
  button {
    cursor: pointer;
  }
  .place img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    opacity: 0.75;
  }
  .carcasse {
    border-color: #ffb547;
  }
  .carcasse img {
    filter: grayscale(0.8) brightness(0.6);
  }
  .nom.petit {
    color: #ffb547;
    font-size: 11px;
  }
  .nom {
    position: relative;
    font: 700 13px var(--titre);
    letter-spacing: 2px;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .libre {
    gap: 5px;
    border: 1px dashed rgba(120, 190, 255, 0.35);
    background: rgba(4, 10, 22, 0.4);
    color: #c9dbef;
    font-size: 13px;
  }
  .libre small {
    font-size: 12px;
    color: #6f88ad;
  }
  button:hover,
  .choisie {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.1);
  }
  .ferme {
    border-color: rgba(120, 190, 255, 0.12);
    background: rgba(0, 0, 0, 0.25);
    color: #6f88ad;
  }
</style>
