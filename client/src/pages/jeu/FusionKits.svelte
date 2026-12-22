<script lang="ts">
  // D1606 : les kits de véhicule au Fusionneur. On choisit l'emplacement (soute, moteur…), puis le niveau voulu sur la
  // réglette : ce que la fusion prend, ce qu'elle rend et ce qu'elle brûle se lit à côté. Un seul geste, quel que soit le
  // nombre de kits.
  import { agir, enStock, fusionsKit, jeu, nomEmplacement, nomObjet } from '../../lib/base.svelte';
  import { cheminBatiment } from '../../lib/ecrans';
  import { aller } from '../../lib/etat.svelte';
  import { croissance } from '../../lib/flottes';
  import { nombre, remplir } from '../../lib/format';
  import { photoObjet } from '../../lib/images';
  import { viser } from '../../lib/viser.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Panneau from './circuit/Panneau.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.kits;
  const catalogue = jeu.catalogue!;
  const r = catalogue.production.fusionneur.kits;
  const max = catalogue.flottes.regles.niveau_max;
  const possible = $derived(Math.min(max, r.niveau_base + (vue.etat.batiments.fusionneur?.niveau ?? 0)));

  /** Les kits d'une sorte à l'Entrepôt : [niveau, quantité], du plus haut au plus bas. */
  const reserve = (kit: string): [number, number][] =>
    Array.from({ length: max }, (_, i) => max - i)
      .map((n): [number, number] => [n, enStock(`${kit}_n${n}`)])
      .filter(([, q]) => q > 0);
  const unites = (liste: [number, number][]) => liste.reduce((s, [n, q]) => s + (q * n * (n + 1)) / 2, 0);

  let choisi = $state<string | null>(null);
  const kit = $derived(r.kit.find((k) => k.id === choisi) ?? r.kit.find((k) => unites(reserve(k.id)) > 1) ?? r.kit[0]);
  const stock = $derived(reserve(kit.id));
  const fusions = $derived((vue.etat, fusionsKit(kit.id)));
  const cellules = $derived(enStock(r.cellule));
  const faisable = (n: number) => {
    const f = fusions[n - 2];
    return n <= possible && f !== undefined && f.manque === 0 && f.cellules <= cellules;
  };
  /** Le plus haut niveau faisable, proposé au départ. */
  const meilleur = $derived(fusions.reduce((m, f) => (faisable(f.niveau) ? f.niveau : m), 0));
  let vise = $state<number | null>(null);
  const niveau = $derived(vise ?? (meilleur || 2));
  const fusion = $derived(fusions[niveau - 2]);
  const liste = (x: Partial<Record<number, number>>) =>
    Object.entries(x)
      .sort((a, b) => Number(b[0]) - Number(a[0]))
      .map(([n, q]) => remplir(t.part, { q: nombre(q ?? 0), n }))
      .join(' + ');

  /** Le Constructeur s'ouvre sur ce kit, avec le nombre qui manque. */
  function fabriquer(n: number) {
    viser('constructeur', `${kit.id}_n1`, n);
    aller(cheminBatiment('constructeur'));
  }
  function fusionner() {
    void agir({ type: 'fusionner_kits', kit: kit.id, niveau }, remplir(t.fait, { nom: nomObjet(`${kit.id}_n${niveau}`) }));
    vise = null;
  }
</script>

<Panneau titre={t.titre} badge={remplir(t.jusqua, { n: possible })} aide={remplir(t.aide, { cellules: nombre(r.unites_par_cellule) })}>
  <div class="cadre">
    <div class="sortes" role="radiogroup" aria-label={t.emplacement}>
      {#each r.kit as k (k.id)}
        {@const a = reserve(k.id)}
        <button role="radio" aria-checked={k.id === kit.id} class:vide={a.length === 0} onclick={() => ((choisi = k.id), (vise = null))}>
          <img src={photoObjet(`${k.id}_n1`)} alt="" loading="lazy" />
          <span class="nom">{nomEmplacement(k.equipement)}</span>
          <small>{a.length === 0 ? t.aucun : a.slice(0, 3).map(([n, q]) => remplir(t.part, { q: nombre(q), n })).join(' · ')}</small>
        </button>
      {/each}
    </div>

    <div class="reglette">
      <div class="crans" role="radiogroup" aria-label={t.niveau}>
        {#each Array.from({ length: max }, (_, i) => i + 1) as n (n)}
          {@const q = enStock(`${kit.id}_n${n}`)}
          <button
            role="radio"
            aria-checked={n === niveau}
            aria-label={remplir(t.niv, { n })}
            class:fait={faisable(n)}
            class:ferme={n > possible}
            class:garde={q > 0}
            disabled={n < 2}
            onclick={() => (vise = n)}
          >
            {n}{#if q > 0}<small>{nombre(q)}</small>{/if}
          </button>
        {/each}
      </div>

      {#if fusion}
        <div class="detail">
          <img src={photoObjet(`${kit.id}_n1`)} alt="" />
          <div class="texte">
            <h4>{nomObjet(`${kit.id}_n${niveau}`)}</h4>
            <p class="effet">{remplir(t.effet, { x: nombre(croissance(niveau), 1) })}</p>
            {#if niveau > possible}
              <p class="wa">{remplir(t.trop_haut, { n: niveau - r.niveau_base })}</p>
            {:else if fusion.manque > 0}
              <p class="wa">{remplir(t.manque, { n: nombre(fusion.manque) })}</p>
            {:else}
              <dl>
                <dt>{t.prend}</dt>
                <dd>{liste(fusion.prend)}</dd>
                {#if Object.keys(fusion.rend).length > 0}<dt>{t.rend}</dt><dd class="gain">{liste(fusion.rend)}</dd>{/if}
                {#if fusion.cellules > 0}<dt>{nomObjet(r.cellule)}</dt><dd class:wa={fusion.cellules > cellules}>{nombre(fusion.cellules)} / {nombre(cellules)}</dd>{/if}
              </dl>
            {/if}
          </div>
          {#if niveau <= possible && fusion.manque > 0 && vue.etat.batiments.constructeur}
            <button class="btn plein" onclick={() => fabriquer(fusion.manque)}>{remplir(t.fabriquer, { n: nombre(fusion.manque) })}</button>
          {:else}
            <button class="btn plein" disabled={jeu.occupe || !faisable(niveau)} onclick={fusionner}>{remplir(t.fusionner, { n: niveau })}</button>
          {/if}
        </div>
      {/if}
      {#if stock.length === 0}<p class="note">{t.vide}</p>{/if}
    </div>
  </div>
</Panneau>

<style>
  .cadre {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 18px;
  }
  .sortes {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(190px, 1fr));
    gap: 6px;
    align-content: start;
  }
  .sortes button {
    display: grid;
    grid-template-columns: 46px minmax(0, 1fr);
    align-items: center;
    column-gap: 10px;
    padding: 0 10px 0 0;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(4, 10, 22, 0.65);
    color: #c9dbef;
    text-align: left;
    cursor: pointer;
  }
  .sortes img {
    grid-row: 1 / 3;
    width: 46px;
    height: 46px;
    object-fit: cover;
  }
  .sortes .nom {
    align-self: end;
    font: 600 14px/1.2 var(--corps);
  }
  .sortes small {
    align-self: start;
    overflow: hidden;
    font: 12px/1.3 var(--mono);
    color: #5fe0a0;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .sortes .vide small {
    color: #6f88ad;
  }
  .sortes button:hover {
    border-color: rgba(67, 209, 255, 0.45);
  }
  .sortes button[aria-checked='true'] {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.12);
    color: #e8f3ff;
  }
  .reglette {
    display: flex;
    flex-direction: column;
    gap: 14px;
    min-width: 0;
  }
  .crans {
    display: grid;
    grid-template-columns: repeat(10, minmax(0, 1fr));
    gap: 4px;
  }
  .crans button {
    position: relative;
    height: 40px;
    border: 1px solid rgba(120, 190, 255, 0.14);
    background: rgba(4, 10, 22, 0.6);
    color: #6f88ad;
    font: 15px var(--mono);
    cursor: pointer;
  }
  .crans button:disabled {
    cursor: default;
  }
  .crans .ferme {
    background: repeating-linear-gradient(135deg, rgba(120, 190, 255, 0.07) 0 4px, transparent 4px 9px);
    color: #4d6384;
  }
  .crans .fait {
    border-color: rgba(95, 224, 160, 0.5);
    background: rgba(95, 224, 160, 0.1);
    color: #bff5dc;
  }
  .crans .garde {
    color: #e8f3ff;
  }
  .crans button[aria-checked='true'] {
    border-color: #43d1ff;
    box-shadow: inset 0 0 0 1px #43d1ff;
    color: #fff;
  }
  .crans small {
    position: absolute;
    top: 1px;
    right: 3px;
    font: 11px var(--mono);
    color: #5fe0a0;
  }
  .detail {
    display: grid;
    grid-template-columns: 96px minmax(0, 1fr);
    align-items: center;
    gap: 10px 16px;
    padding: 14px;
    border: 1px solid rgba(67, 209, 255, 0.35);
    background: linear-gradient(90deg, rgba(67, 209, 255, 0.09), rgba(4, 10, 22, 0.7) 60%);
  }
  .detail img {
    width: 96px;
    height: 96px;
    object-fit: cover;
  }
  .detail .btn {
    grid-column: 1 / -1;
  }
  .texte {
    display: flex;
    flex-direction: column;
    gap: 5px;
    min-width: 0;
  }
  h4 {
    font: 700 18px var(--titre);
    color: #e8f3ff;
  }
  .effet {
    color: #a9c0da;
    font-size: 14px;
  }
  dl {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: 2px 12px;
    font-size: 14px;
  }
  dt {
    color: #8fb0d3;
  }
  dd {
    font-family: var(--mono);
    color: #e8f3ff;
  }
  .gain {
    color: #5fe0a0;
  }
  .wa {
    color: #ffcf7a;
    font-size: 14px;
  }
  .note {
    font-size: 14px;
    color: #8fb0d3;
  }
  @container (min-width: 820px) {
    .cadre {
      grid-template-columns: minmax(200px, 250px) minmax(0, 1fr);
    }
    .sortes {
      grid-template-columns: minmax(0, 1fr);
    }
    .detail {
      grid-template-columns: 96px minmax(0, 1fr) auto;
    }
    .detail .btn {
      grid-column: auto;
    }
  }
  :global(.fd.etroit) .crans {
    grid-template-columns: repeat(6, minmax(0, 1fr));
  }
  :global(.fd.etroit) .crans button {
    height: 46px;
  }
</style>
