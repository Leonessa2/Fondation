<script lang="ts">
  // D1464 : un niveau gagné se fête : le bâtiment, son nouveau niveau, et ce qu'il vient d'apporter. Rien à cliquer ; la
  // carte s'efface seule et laisse passer les gestes.
  import { untrack } from 'svelte';
  import { jeu } from '../../lib/base.svelte';
  import { remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { route } from '../../lib/etat.svelte';
  import { BATIMENTS } from '../../lib/icones';
  import { BANNIERES } from '../../lib/images';
  import { ui } from '../../lib/interface.svelte';
  import { sonner } from '../../lib/son.svelte';
  import { vibrer } from '../../lib/vibration';
  import textes from '../../textes/fr.json';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { VueBatiment } from '../../types/VueBatiment';
  import Gains from './Gains.svelte';

  /** La hauteur du visiophone du téléphone : la carte se pose au-dessus, elle ne couvre pas l'IA. */
  let { bas = 0 }: { bas?: number } = $props();

  const t = textes.jeu.montee;
  const noms: Record<string, { nom: string }> = textes.jeu.batiments;

  let base: string | null = null;
  let avant = new Map<IdBatiment, VueBatiment>();
  let montee = $state<{ fiche: VueBatiment; niveau: number } | null>(null);
  let minuterie: ReturnType<typeof setTimeout> | undefined;

  $effect(() => {
    const vue = jeu.vue;
    if (vue === null) return;
    untrack(() => {
      const ici = `${jeu.planete}/${jeu.nom}`;
      // Un seul niveau de plus, sous les yeux du joueur : le reste (retour après une absence, autre planète) se tait.
      const gagnes = base === ici ? vue.batiments.filter((b) => b.niveau === (avant.get(b.id)?.niveau ?? b.niveau) + 1) : [];
      if (gagnes.length === 1) {
        montee = { fiche: avant.get(gagnes[0].id)!, niveau: gagnes[0].niveau };
        sonner('succes');
        vibrer([18, 40, 30]);
        clearTimeout(minuterie);
        minuterie = setTimeout(() => (montee = null), 3600);
      }
      base = ici;
      avant = new Map(vue.batiments.map((b) => [b.id, b]));
    });
  });

  // D2006 : le joueur est passé à autre chose : la carte s'efface, elle cachait la page suivante.
  $effect(() => {
    void route.chemin;
    untrack(() => (montee = null));
  });
</script>

{#if montee}
  {@const id = montee.fiche.id}
  {#key `${id}${montee.niveau}`}
    <div class="montee" class:etroit={ui.etroit} style:--bas="{Math.min(bas, 320)}px" role="status" aria-live="polite">
      <div class="vue">
        {#if BANNIERES[id]}
          <img src={BANNIERES[id]} alt="" />
        {:else}
          <Icone trace={BATIMENTS[id].trace} couleur={BATIMENTS[id].couleur} taille={44} />
        {/if}
        <span class="eclair" aria-hidden="true"></span>
      </div>
      <div class="corps">
        <p class="nom">{noms[id]?.nom ?? id}</p>
        <p class="niv">{remplir(t.niveau, { n: montee.niveau })}</p>
      </div>
      <div class="apport"><Gains fiche={montee.fiche} acquis /></div>
    </div>
  {/key}
{/if}

<style>
  .montee {
    position: fixed;
    z-index: 119;
    left: 50%;
    bottom: 84px;
    display: grid;
    grid-template-columns: 96px minmax(0, 1fr);
    width: min(400px, calc(100vw - 32px));
    transform: translateX(-50%);
    background: linear-gradient(180deg, #082228, #040c18);
    border: 1px solid rgba(95, 224, 160, 0.6);
    box-shadow:
      0 18px 50px rgba(0, 0, 0, 0.6),
      0 0 40px rgba(95, 224, 160, 0.22);
    pointer-events: none;
    animation: monter 3.6s cubic-bezier(0.2, 0.9, 0.3, 1) both;
  }
  .montee.etroit {
    bottom: calc(72px + var(--bas));
  }
  .vue {
    position: relative;
    display: grid;
    place-items: center;
    height: 72px;
    overflow: hidden;
  }
  .vue img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    animation: eclairer 1.3s ease-out both;
  }
  .eclair {
    position: absolute;
    inset: 0;
    background: linear-gradient(105deg, transparent 35%, rgba(220, 255, 240, 0.75) 50%, transparent 65%);
    transform: translateX(-100%);
    animation: balayer 0.9s 0.25s ease-out;
  }
  .corps {
    align-self: center;
    padding: 0 14px;
  }
  .nom {
    margin: 0;
    font: 600 13px var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #b9cfe6;
  }
  .niv {
    margin: 0;
    font: 700 26px var(--titre);
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: #5fe0a0;
  }
  .apport {
    grid-column: 1 / -1;
  }
  @keyframes monter {
    0% {
      opacity: 0;
      transform: translate(-50%, 26px);
    }
    10%,
    88% {
      opacity: 1;
      transform: translate(-50%, 0);
    }
    100% {
      opacity: 0;
      transform: translate(-50%, -8px);
    }
  }
  @keyframes eclairer {
    0% {
      filter: brightness(0.35) saturate(0.4);
    }
    45% {
      filter: brightness(1.7);
    }
    100% {
      filter: none;
    }
  }
  @keyframes balayer {
    to {
      transform: translateX(100%);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .montee,
    .vue img {
      animation: none;
    }
    .eclair {
      display: none;
    }
  }
</style>
