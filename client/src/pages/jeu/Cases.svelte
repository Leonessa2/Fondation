<script lang="ts">
  // Les emplacements d'un bâtiment (maquette : rangée de cases) : ROBX de la Foreuse, personnel
  // et baies de calcul du Commandement. Un clic ouvre la fiche (poser, ranger).
  import { jeu } from '../../lib/base.svelte';
  import { RACINE, rangees } from '../../lib/batiments';
  import Icone from '../../lib/Icone.svelte';
  import { CATEGORIES, COULEURS_GENERATION } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import { basculer, estSelection, type Sorte } from '../../lib/interface.svelte';
  import { pret, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { VueBase } from '../../types/VueBase';

  // `titre` : sans lui, le panneau qui l'accueille donne déjà le titre (D591).
  // `cartes` : des cartes côte à côte, comme les opérateurs de la maquette v4 (D619).
  let {
    vue,
    batiment,
    titre = true,
    cartes = false,
  }: { vue: VueBase; batiment: IdBatiment; titre?: boolean; cartes?: boolean } = $props();

  const t = textes.jeu.cases;
  const DESSINS: Record<Sorte, string> = {
    robots: CATEGORIES.robot.trace,
    baies: CATEGORIES.baie.trace,
    personnel: CATEGORIES.personnel.trace,
  };

  const liste = $derived(rangees(vue, jeu.catalogue!, batiment));
</script>

{#each liste as rangee (rangee.sorte)}
  <div class="rangee">
    {#if titre}
    <p class="tete">
      <span class="titre">{rangee.titre}</span>
      <span class="compte">{rangee.occupes} / {rangee.total}</span>
      {#if rangee.aide}<span class="note">{rangee.aide}</span>{/if}
    </p>
    {/if}
    <div class="cases" class:cartes>
      {#each rangee.groupes as groupe (groupe.generation)}
        {@const photo = photoObjet(`${RACINE[rangee.sorte]}_${groupe.generation}`)}
        <button
          class="case"
          class:choisie={estSelection({ genre: 'pose', sorte: rangee.sorte, generation: groupe.generation })}
          class:clignote={vue.etat.tutoriel === TUTO.RETIRER_ROBOTS &&
            rangee.sorte === 'robots' &&
            pret() &&
            !estSelection({ genre: 'pose', sorte: rangee.sorte, generation: groupe.generation })}
          onclick={() => basculer({ genre: 'pose', sorte: rangee.sorte, generation: groupe.generation })}
        >
          <span class="picto">
            {#if photo}
              <img src={photo} alt="" />
            {:else}
              <Icone trace={DESSINS[rangee.sorte]} couleur={COULEURS_GENERATION[groupe.generation]} taille={28} />
            {/if}
          </span>
          <span class="corps">
            <span class="nom">
              {groupe.nom}{#if groupe.nombre > 1}<span class="fois">×{groupe.nombre}</span>{/if}
            </span>
            <span class="sub" class:wa={groupe.alerte !== undefined}>{groupe.alerte ?? groupe.detail}</span>
          </span>
        </button>
      {/each}
      <!-- D1551, D1560 (Preda, 23/12 : « pas besoin de signifier "Place libre" dans le Commandement, le joueur le voit ») :
           aucune place libre ; une rangée toute vide dit seulement d'où l'on pose (D1151). -->
      {#if rangee.occupes === 0}<p class="vide">{t.libre_par_inventaire}</p>{/if}
    </div>
  </div>
{/each}

<style>
  .rangee {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .tete {
    display: flex;
    align-items: baseline;
    flex-wrap: wrap;
    gap: 4px 12px;
  }
  .titre {
    font: 700 12px var(--titre);
    letter-spacing: 3px;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .compte {
    font: 13px var(--mono);
    color: #9fdcff;
  }
  .cases {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .case {
    display: flex;
    align-items: center;
    gap: 10px;
    height: calc(var(--vignette) + 10px);
    min-width: 200px;
    padding: 0 12px 0 4px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(255, 255, 255, 0.03);
    color: #c9dbef;
    text-align: left;
    cursor: pointer;
    transition:
      border-color 0.15s,
      background 0.15s;
  }
  .case:hover,
  .case.choisie {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.1);
  }
  .picto {
    flex: none;
    width: var(--vignette);
    height: var(--vignette);
    display: grid;
    place-items: center;
    overflow: hidden;
  }
  .picto img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .corps {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .nom {
    font: 500 14px var(--corps);
    color: #e8f3ff;
  }
  .fois {
    margin-left: 6px;
    font-family: var(--mono);
    color: #9fdcff;
  }
  .sub {
    font: 12px var(--mono);
    color: #7fe8ff;
  }
  .vide {
    font-size: 14px;
    color: #8fb0d3;
  }
  /* Cartes côte à côte (D619) : la lecture va de gauche à droite. */
  .cartes .case {
    flex-direction: column;
    justify-content: center;
    align-items: center;
    gap: 4px;
    width: 116px;
    min-width: 0;
    height: 98px;
    padding: 8px;
    text-align: center;
  }
  :global(.fd.etroit) .case:not(.libre) {
    flex: 1 1 100%;
  }
</style>
