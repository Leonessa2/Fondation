<script lang="ts">
  // L'équipe de maintenance du Commandement (D530) : des robots retirés de la Foreuse (ou pris
  // dans l'Entrepôt) qui remontent peu à peu l'état de tous les bâtiments.
  import { agir, enStock, jeu } from '../../lib/base.svelte';
  import { remplir } from '../../lib/format';
  import { TUTO, visio } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.tutoriel.maintenance;
  const equipe = $derived(vue.etat.commandement.maintenance.length);
  const dispo = $derived(vue.etat.foreuse.robots.length > 0 || enStock('robx_0') >= 1);
  const viser = $derived(vue.etat.tutoriel === TUTO.AFFECTER_MAINTENANCE && visio.file.length === 0);
</script>

<section class="maintenance">
  <h3>{t.titre}</h3>
  <p class="note">{equipe === 0 ? t.vide : remplir(t.robots, { n: equipe })}</p>
  <div class="boutons">
    <button
      class="btn plein"
      class:clignote={viser}
      disabled={jeu.occupe || !dispo}
      onclick={() => void agir({ type: 'affecter_maintenance' }, t.affecte)}
    >
      {t.affecter}
    </button>
    {#if equipe > 0}
      <button
        class="btn ghost"
        disabled={jeu.occupe}
        onclick={() => void agir({ type: 'retirer_maintenance' }, t.retire)}
      >
        {t.retirer}
      </button>
    {/if}
  </div>
</section>

<style>
  .maintenance {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 12px;
    background: rgba(4, 10, 22, 0.6);
    border: 1px solid rgba(120, 190, 255, 0.14);
  }
  h3 {
    font-size: 12px;
    letter-spacing: 3px;
    color: #8fb0d3;
  }
  .boutons {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
</style>
