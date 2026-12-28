<script lang="ts">
  // D917 (Preda : « l'Excavation et les autres bâtiments doivent s'organiser comme la Centrale : une sous-page
  // Fonctionnement qui résume tout et des sous-pages pour leurs lignes ; le niveau de stockage sur la page de
  // fonctionnement de l'Excavation ») : une rangée par ligne (ce qu'elle traite, son débit, son état), un clic ouvre
  // sa sous-page ; dessous, le stockage du bâtiment et « Vider vers l'Entrepôt ».
  import { jeu } from '../../lib/base.svelte';
  import { nombreLignes } from '../../lib/batiments';
  import { rangeesLignes } from '../../lib/lignes';
  import { machinesDuColon } from '../../lib/faconneuse';
  import { nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { VueBase } from '../../types/VueBase';
  import BoiteStockage from './circuit/BoiteStockage.svelte';
  import Panneau from './circuit/Panneau.svelte';
  import VisForage from './VisForage.svelte';

  let { vue, batiment, ouvrir }: { vue: VueBase; batiment: IdBatiment; ouvrir: (o: string) => void } = $props();

  const t = textes.jeu.resume_lignes;
  const catalogue = jeu.catalogue!;

  const n = $derived(nombreLignes(catalogue, vue, batiment));
  const rangees = $derived(rangeesLignes(catalogue, vue, batiment));
  const total = $derived(rangees.reduce((s, r) => s + (r.a_part ? 0 : r.kg), batiment === 'foreuse' ? (vue.bilan.vis_kg_h ?? 0) : 0));
  const poidsStocke = $derived(vue.batiments.find((b) => b.id === batiment)?.stockage?.poids_kg ?? 0);
  /** D1475 : l'Entrée à ravitailler et la Sortie à vider, côte à côte. */
  const deux = $derived(vue.batiments.find((b) => b.id === batiment)?.stockage?.entree !== undefined);
  const aStockage = $derived(vue.batiments.some((b) => b.id === batiment && b.stockage));
  // D1148 (maquette de l'atelier) : à la Façonneuse, la ligne suivante, verrouillée, et les machines possédées (posées / stock).
  const suivante = $derived(batiment === 'faconneuse' && n < 11 ? n * 10 : null);
  const machines = $derived.by(() => {
    if (batiment !== 'faconneuse') return [];
    const stock = machinesDuColon(catalogue, vue);
    const posees: Record<string, number> = {};
    for (const l of vue.etat.lignes_faconneuse ?? []) for (const c of l?.montage.plan.grille ?? []) if (!c.de) posees[c.k] = (posees[c.k] ?? 0) + 1;
    return catalogue.faconneuse_lignes.machine
      .filter((m) => m.id === 'poubelle' || (stock[m.id] ?? 0) > 0)
      .map((m) => ({ m, posees: posees[m.id] ?? 0, stock: m.id === 'poubelle' ? null : stock[m.id] ?? 0 }));
  });
</script>

<Panneau titre={t.lignes} droite={remplir(batiment === 'faconneuse' ? (n === 1 ? t.total_pieces_1 : t.total_pieces) : n === 1 ? t.total_1 : t.total, { n, kg: nombre(total, total < 10 && total % 1 >= 0.05 ? 1 : 0) })}>
  <div class="table">
    {#if batiment === 'foreuse'}<VisForage {vue} {ouvrir} />{/if}
    {#each rangees as r (r.i)}
      <button class="rangee" onclick={() => ouvrir(`ligne_${r.i}`)}>
        <span class="nom">{remplir(t.ligne, { n: r.i + 1 })}</span>
        <span class="quoi"><b>{r.quoi}</b><small>{r.detail}</small></span>
        <span class="kg"><b>{nombre(r.kg, r.kg < 10 && r.kg % 1 >= 0.05 ? 1 : 0)}</b> {r.unite ?? 'kg/h'}</span>
        <span class="badge {r.ton}">{r.etat}</span>
        <span class="ouvrir">{t.ouvrir}</span>
      </button>
    {/each}
    {#if suivante !== null}
      <div class="rangee verrou">
        <span class="nom">{remplir(t.ligne, { n: n + 1 })}</span>
        <span class="quoi"><b>{t.verrouillee}</b><small>{remplir(t.debloquee, { n: suivante })}</small></span>
      </div>
    {/if}
  </div>
</Panneau>

{#if machines.length}
  <Panneau titre={t.machines} droite={t.posees_stock}>
    <div class="machines">
      {#each machines as x (x.m.id)}
        <div class="machine">
          <span><b>{x.m.nom}</b><small>{remplir(t.mw_chacune, { mw: nombre(x.m.mw, 1) })}</small></span>
          <span class="compte">{x.posees} / {x.stock === null ? '∞' : x.stock}</span>
        </div>
      {/each}
    </div>
  </Panneau>
{/if}

{#if aStockage}
  <Panneau titre={t.stockage}>
    <div class="stock" class:deux>
      {#if deux}
        <div><h4>{textes.jeu.stockage.entree}</h4><BoiteStockage {vue} {batiment} partie="entree" col={1} /></div>
        <div><h4>{textes.jeu.stockage.sortie}</h4><BoiteStockage {vue} {batiment} partie="sortie" col={1} /></div>
      {:else}<BoiteStockage {vue} {batiment} col={1} />{/if}
      <!-- P1e (D1432) : un vrai bouton, et seulement quand le stockage a quelque chose. D2010 (Preda) : pas à l'Excavation,
           son onglet Stockage suffit. -->
      {#if batiment !== 'foreuse' && poidsStocke >= 1}<button class="btn sm ghost" onclick={() => ouvrir('stockage')}>{t.voir_stockage}</button>{/if}
    </div>
  </Panneau>
{/if}

<style>
  .rangee.verrou {
    cursor: default;
    opacity: 0.6;
  }
  .machines {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(190px, 1fr));
    gap: 6px;
    max-width: 760px;
  }
  .machine {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 8px 12px;
    background: rgba(4, 10, 22, 0.6);
    border: 1px solid rgba(120, 190, 255, 0.16);
    font-size: 13px;
  }
  .machine span:first-child {
    display: flex;
    flex-direction: column;
  }
  .machine small,
  .note {
    color: #8fa6c2;
    font-size: 12px;
  }
  .compte {
    color: #e8f3ff;
    font-variant-numeric: tabular-nums;
  }
  /* À 1366, le visiophone passe par-dessus la droite de la page : la table reste à gauche. */
  .table {
    max-width: 760px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .rangee {
    display: grid;
    grid-template-columns: 80px minmax(0, 1fr) 100px 130px 80px;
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
    font: 600 max(11px, var(--texte-min, 0px)) var(--titre);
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
  /* P1e : « Ouvrir » a la forme d'un bouton ; toute la rangée se clique. */
  .ouvrir {
    padding: 5px 0;
    border: 1px solid rgba(67, 209, 255, 0.45);
    font: 600 12px var(--titre);
    letter-spacing: 1px;
    text-transform: uppercase;
    color: #43d1ff;
    text-align: center;
  }
  .rangee:hover .ouvrir {
    background: rgba(67, 209, 255, 0.14);
  }
  .stock {
    display: grid;
    grid-template-columns: minmax(220px, 360px);
    max-height: 420px;
    overflow: auto;
    gap: 8px;
  }
  /* Au téléphone, la rangée s'empile : le nom et l'état, ce qu'elle traite, puis le débit et « Ouvrir ». */
  :global(.fd.etroit) .rangee.verrou {
    grid-template-columns: auto minmax(0, 1fr);
    gap: 8px 12px;
  }
  :global(.fd.etroit) .rangee:not(.verrou) {
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 8px 12px;
  }
  :global(.fd.etroit) .rangee:not(.verrou) .quoi {
    grid-row: 2;
    grid-column: 1 / -1;
  }
  :global(.fd.etroit) .rangee .badge {
    grid-row: 1;
    grid-column: 2;
    justify-self: end;
  }
  :global(.fd.etroit) .rangee .kg {
    align-self: center;
    text-align: left;
  }
  :global(.fd.etroit) .ouvrir {
    padding: 12px 16px;
  }
  :global(.fd.etroit) .stock {
    grid-template-columns: minmax(0, 1fr);
    max-height: none;
  }
  :global(.fd.etroit) .stock :global(.btn) {
    min-height: 44px;
  }
  .stock.deux {
    grid-template-columns: repeat(auto-fit, minmax(220px, 340px));
    max-height: none;
    align-items: start;
    gap: 12px;
  }
  .stock.deux > :global(.btn) {
    grid-column: 1 / -1;
    justify-self: start;
  }
  h4 {
    margin-bottom: 6px;
    font: 700 12px var(--titre);
    letter-spacing: 0.14em;
    color: #c9dbef;
    text-transform: uppercase;
  }
</style>
