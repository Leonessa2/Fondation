<script lang="ts">
  // L'Aide de camp (D875) : l'IA du joueur, un module ajouté au Commandement (avant : son Opérateur, D539), et
  // les CPU qu'elle gère.
  import { jeu } from '../../lib/base.svelte';
  import { remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { montre } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  // `titre` : sans lui, le panneau « Modules » qui l'accueille le donne déjà (D881).
  let { vue, titre = true }: { vue: VueBase; titre?: boolean } = $props();

  const t = textes.jeu.operateur;
  const total = jeu.catalogue!.production.commandement.ia_cpu;
  const occupes = $derived(Math.min(total, vue.bilan.cpu_utilise));
</script>

<section class="operateur" class:encadre={montre('operateur')}>
  {#if titre}<h3>{t.titre}</h3>{/if}
  <div class="poste">
    <div class="objet">
      <span class="coeur"><Icone trace={SIGNES.hexagone} couleur="#43d1ff" taille={42} /></span>
      <span class="nom">{t.ia}</span>
    </div>
    <div class="gestion">
      <p class="role">{t.role}</p>
      <p class="cpu"><b>{total}</b> CPU</p>
      <p class="cellules" aria-hidden="true">
        {#each Array(total) as _, rang (rang)}<span class:pris={rang < occupes}></span>{/each}
      </p>
      <p class="note">{remplir(t.gestion, { pris: occupes, libres: total - occupes })}</p>
    </div>
  </div>
</section>

<style>
  .operateur {
    align-self: stretch;
    padding: 12px;
    background: rgba(4, 10, 22, 0.6);
    border: 1px solid rgba(120, 190, 255, 0.14);
  }
  h3 {
    margin-bottom: 10px;
    font-size: 12px;
    letter-spacing: 3px;
    color: #8fb0d3;
  }
  .poste {
    display: flex;
    align-items: center;
    gap: 16px;
  }
  .objet {
    flex: none;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 4px;
    width: 92px;
    height: 92px;
    background: radial-gradient(circle at 50% 40%, rgba(67, 209, 255, 0.22), rgba(2, 6, 14, 0.7) 70%);
    border: 1px solid rgba(67, 209, 255, 0.55);
  }
  .coeur {
    display: grid;
    animation: souffle 2.6s ease-in-out infinite;
  }
  @keyframes souffle {
    50% {
      transform: scale(1.1);
      opacity: 0.75;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .coeur {
      animation: none;
    }
  }
  .nom {
    font: 700 13px var(--titre);
    letter-spacing: 1px;
    color: #e8f3ff;
  }
  .gestion {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 7px;
  }
  .role {
    font: 13px/1.4 var(--corps);
    color: #c9dbef;
  }
  .cpu {
    font: 13px var(--mono);
    color: #9fdcff;
  }
  .cpu b {
    font-size: 20px;
    color: #e8f3ff;
  }
  .cellules {
    display: flex;
    gap: 4px;
  }
  .cellules span {
    width: 16px;
    height: 16px;
    border: 1px solid rgba(67, 209, 255, 0.5);
  }
  .cellules .pris {
    background: #43d1ff;
  }
</style>
