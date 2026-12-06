<script lang="ts">
  // Les tourelles du Périmètre (BIBLE §5.4.3, D544) : posées depuis l'Entrepôt, elles gardent la base.
  // D575 : une tourelle se clique ; c'est la fiche (panneau d'interaction) qui propose de la retirer.
  // Dessin de la maquette v4 (D591) : un panneau « Tourelles · n / m », une carte par emplacement.
  import { jeu, nomObjet } from '../../lib/base.svelte';
  import { nombre } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import { basculer, estSelection } from '../../lib/interface.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Panneau from './circuit/Panneau.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.defense;
  const consommation = jeu.catalogue!.production.perimetre.tourelle_mw;
  const posees = $derived(vue.etat.tourelles);
  const libres = $derived(Math.max(0, vue.places.tourelles - posees.length));
</script>

<Panneau titre={t.titre} badge="{posees.length} / {vue.places.tourelles}" droite={t.poser} aide={t.protege}>
  <ul>
    {#each posees as generation, position (position)}
      {@const choisie = estSelection({ genre: 'tourelle', position })}
      <li>
        <button class="place" class:choisie aria-pressed={choisie} onclick={() => basculer({ genre: 'tourelle', position })}>
          <span class="photo"><img src={photoObjet('tourelle_0')} alt="" /></span>
          <span class="nom">
            <b>{nomObjet(`tourelle_${generation}`)}</b>
            <span class="v">{nombre(consommation[generation] ?? 0, 1)}<small> MW</small></span>
          </span>
          <span class="sous">{t.posee}</span>
        </button>
      </li>
    {/each}
    {#each { length: libres }, i (i)}
      <li class="place libre">
        <Icone trace={SIGNES.plus} taille={16} couleur="#6f88ad" />
        <span>{t.libre}</span>
        <small>{t.libre_sous}</small>
      </li>
    {/each}
  </ul>
</Panneau>

<style>
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(128px, 138px));
    gap: 10px;
  }
  .place {
    display: flex;
    flex-direction: column;
    width: 100%;
    height: 100%;
    min-height: 120px;
    padding: 0;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: rgba(4, 10, 22, 0.9);
    color: #e8f3ff;
    font: inherit;
    text-align: left;
  }
  button.place {
    cursor: pointer;
  }
  button.place:hover,
  .place.choisie {
    border-color: #43d1ff;
  }
  .photo {
    display: block;
    height: 64px;
    overflow: hidden;
  }
  .photo img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .nom {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 6px;
    padding: 8px 10px 0;
  }
  .nom b {
    font: 600 13px var(--corps);
  }
  .v {
    font: 14px var(--mono);
    white-space: nowrap;
  }
  .v small {
    font-size: 11px;
    color: #6f88ad;
  }
  .sous {
    padding: 2px 10px 8px;
    font-size: 12px;
    color: #6f88ad;
  }
  .place.libre {
    align-items: center;
    justify-content: center;
    gap: 5px;
    padding: 10px;
    border: 1px dashed rgba(120, 190, 255, 0.35);
    background: rgba(4, 10, 22, 0.4);
    color: #c9dbef;
    font-size: 13px;
    text-align: center;
  }
  .place.libre small {
    font-size: 12px;
    color: #6f88ad;
  }
</style>
