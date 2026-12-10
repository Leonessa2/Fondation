<script lang="ts">
  // L'équipe de maintenance du Chantier (D531, D572) : des robots pris dans l'Entrepôt
  // qui, une fois l'ordre donné, réparent peu à peu les dégâts généraux de la base.
  // D575 : l'équipe se clique ; c'est la fiche (panneau d'interaction) qui renvoie ses robots à l'Entrepôt.
  import { agir, enStock, jeu } from '../../lib/base.svelte';
  import { duree, nombre, remplir } from '../../lib/format';
  import { photoObjet } from '../../lib/images';
  import { basculer, estSelection } from '../../lib/interface.svelte';
  import { pret, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.tutoriel.maintenance;
  const etape = $derived(vue.etat.tutoriel);
  const equipe = $derived(vue.etat.commandement.maintenance.length);
  const dispo = $derived([0, 1, 2, 3, 4, 5].reduce((n, g) => n + Math.floor(enStock(`robx_${g}`) + 1e-9), 0));
  // D696 : l'équipe purge d'abord les bâtiments pris par l'Essaim, puis répare la base.
  const pris = $derived(vue.batiments.filter((b) => b.corrompu));
  const degats = $derived(vue.etat.degats_pct);
  const travail = $derived(degats + pris.reduce((n, b) => n + Math.max(0, 100 - b.etat_pct), 0));
  const enCours = $derived(vue.etat.commandement.reparation);
  // D879, D880 : après la prise en main, la base se répare aussi toute seule (100 % en 5 h), même
  // pendant que l'équipe purge ; la purge d'un bâtiment pris par l'Essaim, elle, reste lente.
  const regles = jeu.catalogue!.production.commandement;
  const seule = $derived(etape >= TUTO.LIBRE ? regles.reparation_seule_pct_h : 0);
  const lente = $derived(seule > 0 && degats > 0 ? duree((degats / seule) * 3600) : '');
  const aPurger = $derived(travail - degats);
  const heures = $derived.by(() => {
    if (equipe === 0) return 0;
    const purge = aPurger / (equipe * regles.purge_pct_h);
    const reste = Math.max(0, degats - seule * purge);
    return purge + reste / (equipe * regles.maintenance_pct_h + seule);
  });
  const temps = $derived(heures > 0 ? duree(heures * 3600) : '');
</script>

<section class="maintenance">
  <h3>{t.titre}</h3>
  {#if equipe === 0}
    <p class="note">{t.vide}</p>
  {:else}
    {@const choisie = estSelection({ genre: 'maintenance' })}
    <button
      class="equipe"
      class:choisie
      class:clignote={etape === TUTO.REPRENDRE_ROBOTS && pret() && !choisie}
      aria-pressed={choisie}
      onclick={() => basculer({ genre: 'maintenance' })}
    >
      <img src={photoObjet('robx_0')} alt="" />
      <span>{remplir(equipe === 1 ? t.robots_un : t.robots, { n: equipe })}</span>
    </button>
  {/if}

  {#if lente && !(equipe > 0 && enCours)}<p class="note">{remplir(t.lente, { temps: lente, degats: nombre(degats) })}</p>{/if}
  {#if dispo > 0 && travail > 0}<p class="note">{t.aide}</p>{/if}
  {#if pris.length > 0}
    <p class="note">{remplir(t.purge, { noms: pris.map((b) => textes.jeu.batiments[b.id].nom).join(', ') })}</p>
  {/if}

  {#if equipe > 0}
    {#if travail <= 0}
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
  .equipe {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 4px 12px 4px 4px;
    border: 1px solid rgba(67, 209, 255, 0.45);
    background: rgba(67, 209, 255, 0.06);
    color: #e8f3ff;
    font: 500 14px var(--corps);
    cursor: pointer;
  }
  .equipe:hover {
    border-color: rgba(67, 209, 255, 0.8);
  }
  .equipe.choisie {
    border-color: #43d1ff;
    box-shadow: 0 0 16px rgba(67, 209, 255, 0.4);
  }
  .equipe img {
    width: 44px;
    height: 44px;
    object-fit: cover;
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
