<script lang="ts">
  // Le suivi (maquette : colonne de droite) : les premiers pas d'une base neuve, cochés tout
  // seuls d'après l'état de la base.
  import { premiersPas } from '../../lib/batiments';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import Lien from '../../lib/Lien.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.pas;

  const pas = $derived(premiersPas(vue));
  const prochain = $derived(pas.findIndex((etape) => !etape.fait));
  const faits = $derived(pas.filter((etape) => etape.fait).length);

  // Repliable (D565) : replié, il ne garde que son titre et son compte, pour laisser la place à la page.
  // Le choix est gardé sur cet appareil.
  const CLE = 'fondation.premiers-pas.replie';
  let replie = $state(lireReplie());
  function lireReplie(): boolean {
    try {
      return localStorage.getItem(CLE) === '1';
    } catch {
      return false;
    }
  }
  function basculerReplie() {
    replie = !replie;
    try {
      localStorage.setItem(CLE, replie ? '1' : '0');
    } catch {
      // Stockage refusé : le choix vaut pour la session.
    }
  }
</script>

<section class="suivi" class:replie>
  <button class="tete" aria-expanded={!replie} onclick={basculerReplie} title={replie ? t.deplier : t.replier}>
    <h3>{t.titre}</h3>
    <span class="compte">{faits} / {pas.length}</span>
    <span class="fleche"><Icone trace={replie ? SIGNES.bas : SIGNES.haut} taille={14} /></span>
  </button>
  {#if replie}
    <!-- Replié : rien d'autre. -->
  {:else if prochain < 0}
    <p class="note">{t.suite}</p>
  {:else}
    <ol>
      {#each pas as etape, i (etape.texte)}
        <li class:fait={etape.fait} class:prochain={i === prochain}>
          <span class="coche">
            {#if etape.fait}<Icone trace={SIGNES.coche} taille={14} />{:else}{i + 1}{/if}
          </span>
          <span class="texte">{etape.texte}</span>
          {#if i === prochain}
            <Lien vers={etape.vers} classe="btn sm">{etape.action}</Lien>
          {/if}
        </li>
      {/each}
    </ol>
  {/if}
</section>

<style>
  .suivi {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 12px 14px 14px;
    background: rgba(4, 10, 22, 0.78);
    border: 1px solid rgba(120, 190, 255, 0.16);
    backdrop-filter: blur(12px);
  }
  .suivi.replie {
    padding-bottom: 12px;
  }
  .tete {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    text-align: left;
    cursor: pointer;
  }
  .tete h3 {
    flex: 1;
  }
  .fleche {
    display: flex;
    color: #8fb0d3;
  }
  .tete:hover .fleche {
    color: #e8f3ff;
  }
  h3 {
    font-size: 12px;
    letter-spacing: 3px;
  }
  .compte {
    font: 12px var(--mono);
    color: #9fdcff;
  }
  ol {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  li {
    display: grid;
    grid-template-columns: 22px minmax(0, 1fr);
    gap: 6px 8px;
    align-items: start;
    padding: 7px 8px;
    background: rgba(0, 0, 0, 0.25);
    border-left: 2px solid rgba(120, 190, 255, 0.2);
    font-size: 12px;
    color: #9fb6d1;
  }
  li.prochain {
    border-left-color: #43d1ff;
    color: #e8f3ff;
  }
  li.fait {
    border-left-color: #5fe0a0;
    color: #93abcc;
  }
  li :global(.btn) {
    grid-column: 2;
    justify-self: start;
  }
  .coche {
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    border: 1px solid currentColor;
    font: 11px var(--mono);
  }
  li.fait .coche {
    color: #5fe0a0;
  }
</style>
