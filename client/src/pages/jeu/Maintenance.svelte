<script lang="ts">
  // L'équipe de maintenance du Commandement (D531) : des robots d'entretien pris dans l'Entrepôt
  // qui, une fois l'ordre donné, réparent peu à peu les dégâts généraux de la base.
  import { agir, enStock, jeu, nomObjet } from '../../lib/base.svelte';
  import { duree, nombre, remplir } from '../../lib/format';
  import { photoObjet } from '../../lib/images';
  import { pret, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.tutoriel.maintenance;
  const etape = $derived(vue.etat.tutoriel);
  const equipe = $derived(vue.etat.commandement.maintenance.length);
  const dispo = $derived(Math.floor(enStock('robx_0') + 1e-9));
  const degats = $derived(vue.etat.degats_pct);
  const enCours = $derived(vue.etat.commandement.reparation);
  const vitesse = $derived(equipe * jeu.catalogue!.production.commandement.maintenance_pct_h);
  const temps = $derived(vitesse > 0 ? duree((degats / vitesse) * 3600) : '');
</script>

<section class="maintenance">
  <h3>{t.titre}</h3>
  <p class="note">{equipe === 0 ? t.vide : remplir(t.robots, { n: equipe })}</p>

  {#if dispo > 0}
    <p class="lab">{t.dispo}</p>
    <div class="tuiles">
      {#each Array.from({ length: dispo }, (_, rang) => rang) as rang (rang)}
        <button
          class="tuile"
          class:clignote={etape === TUTO.AFFECTER_MAINTENANCE && pret()}
          disabled={jeu.occupe || etape < TUTO.AFFECTER_MAINTENANCE}
          title={nomObjet('robx_0')}
          onclick={() => void agir({ type: 'affecter_maintenance' })}
        >
          <img src={photoObjet('robx_0')} alt="" />
          <span>{nomObjet('robx_0')}</span>
        </button>
      {/each}
    </div>
  {/if}

  {#if equipe > 0}
    {#if degats <= 0}
      <p class="note">{t.fini}</p>
    {:else if enCours}
      <p class="etat">{remplir(t.en_cours, { temps })}</p>
    {:else}
      <p class="note">{remplir(t.estime, { temps, degats: nombre(degats) })}</p>
      <button
        class="btn plein"
        class:clignote={etape === TUTO.REPARER_BASE && pret()}
        disabled={jeu.occupe || etape < TUTO.REPARER_BASE}
        onclick={() => void agir({ type: 'reparer_base' })}
      >
        {t.reparer}
      </button>
    {/if}
    {#if etape >= TUTO.LIBRE}
      <button class="btn ghost" disabled={jeu.occupe} onclick={() => void agir({ type: 'retirer_maintenance' })}>
        {t.retirer}
      </button>
    {/if}
  {/if}
</section>

<style>
  .maintenance {
    align-self: stretch;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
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
  .etat {
    color: #5fe0a0;
    font: 700 13px var(--mono);
  }
  .tuiles {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .tuile {
    position: relative;
    display: flex;
    align-items: flex-end;
    justify-content: center;
    width: 92px;
    height: 92px;
    padding: 5px;
    overflow: hidden;
    background: rgba(2, 6, 14, 0.7);
    border: 1px solid rgba(120, 190, 255, 0.22);
    color: #e8f3ff;
    font: 11px var(--corps);
    cursor: pointer;
  }
  .tuile:disabled {
    cursor: default;
    opacity: 0.6;
  }
  .tuile img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    opacity: 0.75;
  }
  .tuile span {
    position: relative;
    padding: 0 4px;
    background: rgba(2, 6, 14, 0.8);
  }
</style>
