<script lang="ts">
  // L'équipe de maintenance du Chantier (D531, D572) : des ROBX pris dans l'Entrepôt qui réparent les dégâts généraux de la
  // base. D1558 (Preda, 23/12) : elle est la tâche de base de la ligne 1 et s'y met toute seule ; l'ordre « Réparer la base »
  // ne sert plus qu'à la prise en main.
  // D575 : l'équipe se clique ; c'est la fiche (panneau d'interaction) qui renvoie ses robots à l'Entrepôt.
  import { agir, enStock, jeu, nomObjet } from '../../lib/base.svelte';
  import { placesMaintenance } from '../../lib/batiments';
  import { duree, nombre, remplir } from '../../lib/format';
  import { photoObjet } from '../../lib/images';
  import { basculer, estSelection } from '../../lib/interface.svelte';
  import { pret, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  // `titre` : sans lui, le panneau de la ligne donne déjà le titre.
  let { vue, titre = true }: { vue: VueBase; titre?: boolean } = $props();

  const t = textes.jeu.tutoriel.maintenance;
  const etape = $derived(vue.etat.tutoriel);
  const robots = $derived(vue.etat.commandement.maintenance);
  const equipe = $derived(robots.length);
  const places = $derived(placesMaintenance(jeu.catalogue!, vue));
  const dispo = $derived([1, 2, 3, 4, 5].reduce((n, g) => n + Math.floor(enStock(`robx_${g}`) + 1e-9), 0));
  // D696, D1127 : l'équipe remet d'abord la base en état, puis désinfecte les bâtiments infestés par l'Essaim.
  const pris = $derived(vue.batiments.filter((b) => b.corrompu));
  const degats = $derived(vue.etat.degats_pct);
  const travail = $derived(degats + pris.reduce((n, b) => n + Math.max(0, 100 - b.etat_pct), 0));
  const libre = $derived(etape >= TUTO.LIBRE);
  const enCours = $derived(equipe > 0 && travail > 0 && (libre || vue.etat.commandement.reparation));
  // D879, D880 : après la prise en main, la base se répare aussi toute seule (100 % en 5 h), même
  // pendant que l'équipe purge ; la purge d'un bâtiment pris par l'Essaim, elle, reste lente.
  const regles = jeu.catalogue!.production.commandement;
  const seule = $derived(libre ? regles.reparation_seule_pct_h : 0);
  const lente = $derived(seule > 0 && degats > 0 ? duree((degats / seule) * 3600) : '');
  const aPurger = $derived(travail - degats);
  const heures = $derived.by(() => {
    if (equipe === 0) return 0;
    return degats / (equipe * regles.maintenance_pct_h + seule) + aPurger / (equipe * regles.purge_pct_h);
  });
  const temps = $derived(heures > 0 ? duree(heures * 3600) : '');
  const choisie = $derived(estSelection({ genre: 'maintenance' }));
</script>

<section class="maintenance" class:cadre={titre}>
  {#if titre}<h3>{t.titre} <small>{equipe} / {places}</small></h3>{/if}
  <div class="corps">
    {#if equipe > 0}
      <div class="robots">
        {#each robots as g, i (i)}
          <button class="robot" class:choisie class:travaille={enCours} aria-pressed={choisie} title={nomObjet(`robx_${g}`)} onclick={() => basculer({ genre: 'maintenance' })}>
            <span class="photo"><img src={photoObjet(`robx_${g}`) ?? photoObjet('robx_1')} alt="" /></span>
            <span class="nom">{nomObjet(`robx_${g}`)}</span>
            <span class="v">{remplir(t.vitesse, { n: nombre(regles.maintenance_pct_h) })}</span>
          </button>
        {/each}
      </div>
    {/if}
    <div class="suivi">
      <!-- Les dégâts à réparer, comme dans l'en-tête. -->
      <p class="base" class:abimee={degats > 0}><span>{t.degats_base}</span><b>{nombre(degats)} %</b></p>
      <span class="tube"><span style:width="{Math.min(100, degats)}%"></span></span>
      {#if enCours}
        <p class="etat">{remplir(t.en_cours, { temps })}</p>
      {:else if equipe === 0}
        <p class="note">{dispo > 0 ? t.aide : t.aide_sans}</p>
        {#if lente}<p class="note">{remplir(t.lente, { temps: lente, degats: nombre(degats) })}</p>{/if}
      {:else if travail <= 0}
        <p class="note">{libre ? t.veille : t.fini}</p>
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
      {#if pris.length > 0}
        <p class="note">{remplir(t.purge, { noms: pris.map((b) => textes.jeu.batiments[b.id].nom).join(', ') })}</p>
      {/if}
    </div>
  </div>
</section>

<style>
  .maintenance {
    align-self: stretch;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .maintenance.cadre {
    padding: 12px;
    background: rgba(4, 10, 22, 0.6);
    border: 1px solid rgba(120, 190, 255, 0.14);
  }
  h3 {
    font-size: 12px;
    letter-spacing: 3px;
    color: #8fb0d3;
  }
  h3 small {
    font: 13px var(--mono);
    letter-spacing: 0;
    color: #9fdcff;
  }
  .corps {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-start;
    gap: 14px 24px;
  }
  .robots {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .robot {
    display: flex;
    flex-direction: column;
    width: var(--item-largeur);
    height: var(--item-hauteur);
    padding: 6px;
    border: 1px solid rgba(67, 209, 255, 0.35);
    background: rgba(4, 10, 22, 0.9);
    color: #e8f3ff;
    text-align: left;
    cursor: pointer;
  }
  .robot:hover,
  .robot.choisie {
    border-color: #43d1ff;
  }
  .robot.choisie {
    box-shadow: 0 0 16px rgba(67, 209, 255, 0.4);
  }
  .robot.travaille {
    border-color: rgba(95, 224, 160, 0.6);
  }
  .photo {
    flex: none;
    height: var(--item-photo);
    overflow: hidden;
    background: radial-gradient(circle at 50% 45%, rgba(67, 209, 255, 0.12), rgba(4, 10, 22, 0.95) 70%);
  }
  .photo img {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
  .nom {
    padding-top: 4px;
    overflow: hidden;
    font-size: 13px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .v {
    font: 12px var(--mono);
    color: #7fe8ff;
    white-space: nowrap;
  }
  .suivi {
    flex: 1 1 260px;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 8px;
    max-width: 460px;
  }
  .base {
    align-self: stretch;
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    font-size: 14px;
    color: #c9dbef;
  }
  .base b {
    font: 700 22px var(--titre);
    color: #5fe0a0;
  }
  .base.abimee b {
    color: #ffb547;
  }
  .tube {
    align-self: stretch;
    height: 10px;
    overflow: hidden;
    border: 1px solid rgba(120, 190, 255, 0.3);
    background: rgba(95, 224, 160, 0.14);
  }
  .tube span {
    display: block;
    height: 100%;
    background: #ff8a6c;
    transition: width 0.6s ease;
  }
  .note {
    font-size: 14px;
    color: #c9dbef;
  }
  .etat {
    color: #5fe0a0;
    font: 700 13px var(--mono);
  }
</style>
