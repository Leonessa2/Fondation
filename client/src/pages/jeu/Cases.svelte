<script lang="ts">
  // Les emplacements d'un bâtiment (maquette : rangée de cases) : ROBX de la Foreuse, personnel
  // et baies de calcul du Commandement. Un clic ouvre la fiche (poser, ranger).
  import { jeu } from '../../lib/base.svelte';
  import { RACINE, rangees } from '../../lib/batiments';
  import Icone from '../../lib/Icone.svelte';
  import { CATEGORIES, COULEURS_GENERATION, SIGNES } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import { basculer, estSelection, type Sorte } from '../../lib/interface.svelte';
  import { remplir } from '../../lib/format';
  import { montre, pret, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { VueBase } from '../../types/VueBase';

  // `titre` : sans lui, le panneau qui l'accueille donne déjà le titre (D591).
  // `cartes` : des cartes côte à côte, une par place libre, comme les opérateurs de la maquette v4 (D619).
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
  // Au Commandement, l'IA est le premier des Opérateurs (D572) : une seule rangée, pas deux sortes.
  const ia = $derived(batiment === 'commandement' && vue.etat.commandement.ia);
  const iaCpu = jeu.catalogue!.production.commandement.ia_cpu;
</script>

{#each liste as rangee (rangee.sorte)}
  {@const libres = rangee.total - rangee.occupes}
  <div class="rangee">
    {#if titre}
    <p class="tete">
      <span class="titre">{rangee.titre}</span>
      <span class="compte">{rangee.occupes + (ia && rangee.sorte === 'personnel' ? 1 : 0)} / {rangee.total + (ia && rangee.sorte === 'personnel' ? 1 : 0)}</span>
      <span class="note">{rangee.aide}</span>
    </p>
    {/if}
    <div class="cases" class:cartes>
      {#if ia && rangee.sorte === 'personnel' && cartes}
        <div class="case ia" class:encadre={montre('operateur')}>
          <span class="picto coeur"><Icone trace={SIGNES.hexagone} couleur="#43d1ff" taille={26} /></span>
          <span class="ligne"><span class="nom">{t.ia_court}</span><span class="sub">+{iaCpu} CPU</span></span>
          <span class="role">{t.operatrice}</span>
        </div>
      {:else if ia && rangee.sorte === 'personnel'}
        <div class="case ia" class:encadre={montre('operateur')}>
          <span class="picto coeur"><Icone trace={SIGNES.hexagone} couleur="#43d1ff" taille={30} /></span>
          <span class="corps">
            <span class="nom">{t.ia}</span>
            <span class="sub">+{iaCpu} CPU</span>
          </span>
        </div>
      {/if}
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
      {#if libres > 0 && cartes}
        {#each { length: libres }, n (n)}
          <button
            class="case libre"
            class:choisie={estSelection({ genre: 'libre', sorte: rangee.sorte })}
            onclick={() => basculer({ genre: 'libre', sorte: rangee.sorte })}
          >
            <Icone trace={SIGNES.plus} taille={16} />
            <span class="nom">{t.place_libre}</span>
            <span class="role">{rangee.sorte === 'personnel' ? t.humain_androide : rangee.aide}</span>
          </button>
        {/each}
      {:else if libres > 0}
        <button
          class="case libre"
          class:choisie={estSelection({ genre: 'libre', sorte: rangee.sorte })}
          onclick={() => basculer({ genre: 'libre', sorte: rangee.sorte })}
        >
          <Icone trace={SIGNES.plus} taille={20} />
          <span class="sub">{libres === 1 ? t.libre_une : remplir(t.libres, { n: libres })}</span>
        </button>
      {/if}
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
  .case.ia {
    cursor: default;
    border-color: rgba(67, 209, 255, 0.55);
    background: radial-gradient(circle at 20% 50%, rgba(67, 209, 255, 0.18), rgba(2, 6, 14, 0.4) 70%);
  }
  .coeur {
    animation: souffle 2.6s ease-in-out infinite;
  }
  @keyframes souffle {
    50% {
      opacity: 0.7;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .coeur {
      animation: none;
    }
  }
  .case.libre {
    min-width: 60px;
    justify-content: center;
    padding: 0 14px;
    border-style: dashed;
    border-color: rgba(120, 190, 255, 0.3);
    background: transparent;
    color: #8fb0d3;
  }
  .case.libre .sub {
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
  .cartes .case.ia {
    align-items: flex-start;
    text-align: left;
  }
  .cartes .case.ia .picto {
    align-self: center;
    width: 32px;
    height: 32px;
  }
  .ligne {
    display: flex;
    align-items: baseline;
    gap: 10px;
  }
  .role {
    font: 12px var(--corps);
    color: #8fb0d3;
  }
  .cartes .case.libre .nom {
    font-size: 13px;
    color: #c9dbef;
  }
  :global(.fd.etroit) .case:not(.libre) {
    flex: 1 1 100%;
  }
</style>
