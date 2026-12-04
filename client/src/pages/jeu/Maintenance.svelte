<script lang="ts">
  // L'équipe de maintenance du Commandement (D531) : des robots d'entretien pris dans l'Entrepôt
  // qui, une fois l'ordre donné, réparent peu à peu les dégâts généraux de la base.
  import { agir, enStock, jeu, lot } from '../../lib/base.svelte';
  import { duree, nombre, remplir } from '../../lib/format';
  import { pret, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Lot from './Lot.svelte';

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

  {#if dispo > 0 && degats > 0}<p class="note">{t.aide}</p>{/if}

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
    {#if etape >= TUTO.LIBRE || etape === TUTO.REPRENDRE_ROBOTS}
      <Lot
        max={equipe}
        depart={etape === TUTO.REPRENDRE_ROBOTS ? undefined : 1}
        clignote={etape === TUTO.REPRENDRE_ROBOTS && pret()}
        classe="ghost"
        libelle={t.retirer}
        onvalide={(n) => void agir(lot(Array(n).fill({ type: 'retirer_maintenance' })))}
      />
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
</style>
