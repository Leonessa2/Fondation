<script lang="ts">
  // D1880 (Preda, 26/12) : la grande vis de forage de l'Excavation, au-dessus de la ligne 1. Elle tourne sans ROBX : c'est elle
  // qui consomme quand aucune ligne ne travaille. D2002 (Preda, 27/12) : son bouton descend dans le sous-sol, aux commandes du
  // mécha.
  import { nomObjet } from '../../lib/base.svelte';
  import { nombre, remplir } from '../../lib/format';
  import { excavationPleine } from '../../lib/batiments';
  import { TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import EntrerSousSol from './EntrerSousSol.svelte';

  let { vue, ouvrir }: { vue: VueBase; ouvrir?: (o: string) => void } = $props();
  const t = textes.jeu.resume_lignes;

  const kg = $derived(vue.bilan.vis_kg_h ?? 0);
  const mw = $derived(vue.bilan.consommation_mw.foreuse ?? 0);
  const robots = $derived(vue.etat.foreuse.robots.length > 0);
</script>

{#if vue.etat.tutoriel >= TUTO.LIBRE}
  <div class="vis">
    <span class="nom">{t.vis}</span>
    <span class="quoi"><b>{nomObjet('roche_brute')}</b><small>{robots ? t.vis_detail : remplir(t.vis_detail_mw, { mw: nombre(mw, 1) })}</small></span>
    <span class="kg"><b>{nombre(kg, kg < 10 && kg % 1 >= 0.05 ? 1 : 0)}</b> kg/h</span>
    <span class="badge" class:vert={kg > 1e-6}>{kg > 1e-6 ? t.en_production : excavationPleine(vue) ? t.arret_plein : t.a_l_arret}</span>
    <span class="descendre"><EntrerSousSol {vue} classe="btn sm" {ouvrir} /></span>
  </div>
{/if}

<style>
  /* La même grille que les rangées de lignes (ResumeLignes) ; son bouton est dessous, sur toute la largeur. */
  .vis {
    max-width: 760px;
    box-sizing: border-box;
    display: grid;
    grid-template-columns: 80px minmax(0, 1fr) 100px 130px 80px;
    align-items: center;
    gap: 12px;
    padding: 10px 14px;
    border: 1px solid rgba(255, 181, 71, 0.28);
    background: rgba(4, 10, 22, 0.6);
    color: #e8f3ff;
  }
  .nom {
    font: 700 12px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
    color: #ffb547;
  }
  .quoi {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .quoi b {
    font-weight: 600;
    font-size: 14px;
  }
  .quoi small {
    font-size: 12px;
    color: #8fa6c2;
  }
  .kg {
    font: 12px var(--mono);
    color: #8fb0d3;
    text-align: right;
  }
  .kg b {
    font-size: 15px;
    font-weight: 400;
    color: #e8f3ff;
  }
  .badge {
    justify-self: start;
    padding: 3px 8px;
    border: 1px solid rgba(255, 181, 71, 0.5);
    font: 600 max(11px, var(--texte-min, 0px)) var(--titre);
    letter-spacing: 1.2px;
    text-transform: uppercase;
    color: #ffb547;
  }
  .badge.vert {
    border-color: rgba(95, 224, 160, 0.5);
    color: #5fe0a0;
  }
  .descendre {
    grid-column: 1 / -1;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 14px;
  }
  @media (max-width: 760px) {
    .vis {
      grid-template-columns: minmax(0, 1fr) auto;
      gap: 6px 12px;
    }
    .badge {
      grid-area: 1 / 2;
      justify-self: end;
    }
    .quoi {
      grid-area: 2 / 1 / auto / span 2;
    }
    .kg {
      grid-area: 3 / 1;
      text-align: left;
    }
  }
</style>
