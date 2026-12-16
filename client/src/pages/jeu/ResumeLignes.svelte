<script lang="ts">
  // D917 (Jonathan : « l'Excavation et les autres bâtiments doivent s'organiser comme la Centrale : une sous-page
  // Fonctionnement qui résume tout et des sous-pages pour leurs lignes ; le niveau de stockage sur la page de
  // fonctionnement de l'Excavation ») : une rangée par ligne (ce qu'elle traite, son débit, son état), un clic ouvre
  // sa sous-page ; dessous, le stockage du bâtiment et « Vider vers l'Entrepôt ».
  import { jeu } from '../../lib/base.svelte';
  import { nombreLignes } from '../../lib/batiments';
  import { rangeesLignes } from '../../lib/lignes';
  import { nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { VueBase } from '../../types/VueBase';
  import BoiteStockage from './circuit/BoiteStockage.svelte';
  import Panneau from './circuit/Panneau.svelte';

  let { vue, batiment, ouvrir }: { vue: VueBase; batiment: IdBatiment; ouvrir: (o: string) => void } = $props();

  const t = textes.jeu.resume_lignes;
  const catalogue = jeu.catalogue!;

  const n = $derived(nombreLignes(catalogue, vue, batiment));
  const rangees = $derived(rangeesLignes(catalogue, vue, batiment));
  const total = $derived(rangees.reduce((s, r) => s + r.kg, 0));
  const aStockage = $derived(vue.batiments.some((b) => b.id === batiment && b.stockage));
</script>

<Panneau titre={t.lignes} droite={remplir(batiment === 'faconneuse' ? (n === 1 ? t.total_pieces_1 : t.total_pieces) : n === 1 ? t.total_1 : t.total, { n, kg: nombre(total, total < 10 && total % 1 >= 0.05 ? 1 : 0) })}>
  <div class="table">
    {#each rangees as r (r.i)}
      <button class="rangee" onclick={() => ouvrir(`ligne_${r.i}`)}>
        <span class="nom">{remplir(t.ligne, { n: r.i + 1 })}</span>
        <span class="quoi"><b>{r.quoi}</b><small>{r.detail}</small></span>
        <span class="kg"><b>{nombre(r.kg, r.kg < 10 && r.kg % 1 >= 0.05 ? 1 : 0)}</b> {r.unite ?? 'kg/h'}</span>
        <span class="badge {r.ton}">{r.etat}</span>
        <span class="ouvrir">{t.ouvrir} ›</span>
      </button>
    {/each}
  </div>
</Panneau>

{#if aStockage}
  <Panneau titre={t.stockage}>
    <div class="stock">
      <BoiteStockage {vue} {batiment} col={1} />
      <button class="lien" onclick={() => ouvrir('stockage')}>{t.voir_stockage} ›</button>
    </div>
  </Panneau>
{/if}

<style>
  /* À 1366, le visiophone passe par-dessus la droite de la page : la table reste à gauche. */
  .table {
    max-width: 760px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .rangee {
    display: grid;
    grid-template-columns: 80px minmax(0, 1fr) 110px 120px 70px;
    align-items: center;
    gap: 12px;
    padding: 10px 14px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(4, 10, 22, 0.6);
    color: #e8f3ff;
    text-align: left;
    cursor: pointer;
  }
  .rangee:hover {
    border-color: #43d1ff;
  }
  .nom {
    font: 700 12px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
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
    border: 1px solid rgba(120, 190, 255, 0.25);
    font: 600 10px var(--titre);
    letter-spacing: 1.2px;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  .badge.vert {
    border-color: rgba(95, 224, 160, 0.5);
    color: #5fe0a0;
  }
  .badge.orange {
    border-color: rgba(255, 181, 71, 0.5);
    color: #ffb547;
  }
  .ouvrir {
    font-size: 12px;
    color: #43d1ff;
    text-align: right;
  }
  .stock {
    display: grid;
    grid-template-columns: minmax(220px, 360px);
    max-height: 420px;
    overflow: auto;
    gap: 8px;
  }
  .lien {
    justify-self: start;
    padding: 0;
    border: 0;
    background: none;
    color: #43d1ff;
    font: inherit;
    font-size: 12.5px;
    cursor: pointer;
  }
</style>
