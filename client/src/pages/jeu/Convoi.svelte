<script lang="ts">
  // Le train du Logisticien en images, en haut de sa Gare : la motrice, ses wagons, où il est, ce qu'il porte. Atteler et
  // dételer se font au bout du convoi.
  import { agir, fiche, jeu, nomObjet } from '../../lib/base.svelte';
  import { duree, nombre, poids, remplir } from '../../lib/format';
  import { photoObjet } from '../../lib/images';
  import { nomStructure } from '../../lib/villes';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();
  const t = textes.jeu.fret;
  const r = jeu.catalogue!.ligues.train;
  const train = $derived(vue.etat.train!);
  const occupe = $derived(train.libre_a > vue.maintenant);
  const capacite = $derived(train.wagons * r.wagon_kg);
  const reservoir = $derived(((train.carburant_kg ?? r.reservoir_kg) / r.reservoir_kg) * 100);
  const enStock = $derived((vue.etat.entrepot as Record<string, number>)[r.wagon] ?? 0);
  // D951, D952 : la vitesse selon la charge ; les tourelles et leurs munitions comptent.
  const arme = $derived(
    train.tourelles.reduce((s, o) => s + (fiche(o)?.poids_kg ?? 0), 0) +
      Object.entries(train.munitions ?? {}).reduce((s, [o, kg]) => s + (kg as number) * (fiche(o)?.poids_kg ?? 1), 0),
  );
  const vitesse = (kg: number) => nombre(Math.round(r.vitesse_kmh * (1 - (r.charge_pct / 100) * Math.min(1, (kg + arme) / Math.max(1, capacite)))));
  const atteler = (n: number) => void agir({ type: 'atteler_wagons', wagons: n }, t.attele);
</script>

<section class="convoi" aria-label={t.train}>
  <div class="rame">
    <figure class="voiture motrice">
      <img src={photoObjet(r.moteur)} alt="" />
      <figcaption>{t.motrice}</figcaption>
    </figure>
    {#each { length: train.wagons }, i (i)}
      <figure class="voiture">
        <img src={photoObjet(r.wagon)} alt="" />
        <figcaption>{nomObjet(r.wagon)} {i + 1}<small>{poids(r.wagon_kg)}</small></figcaption>
      </figure>
    {/each}
    <span class="bout">
      <button class="btn sm" disabled={jeu.occupe || occupe || train.wagons >= r.wagons_max || enStock < 1} onclick={() => atteler(train.wagons + 1)}>{t.atteler}</button>
      <button class="btn sm ghost" disabled={jeu.occupe || occupe || train.wagons <= 1} onclick={() => atteler(train.wagons - 1)}>{t.deteler}</button>
    </span>
  </div>
  <dl class="faits">
    <div>
      <dt>{occupe ? t.en_chemin : t.en_attente}</dt>
      <dd>{nomStructure(train.gare)}{#if occupe}<small>{remplir(t.libre_dans, { temps: duree(train.libre_a - vue.maintenant) })}</small>{/if}</dd>
    </div>
    <div><dt>{t.charge}</dt><dd>{poids(capacite)}</dd></div>
    <!-- D1172 : son réservoir, rempli à chaque Métropole où il s'arrête. -->
    <div>
      <dt>{t.reservoir}</dt>
      <dd>{nombre(reservoir)} %</dd>
      <span class="jauge" aria-hidden="true"><span class:bas={reservoir < 25} style:width="{Math.min(100, reservoir)}%"></span></span>
    </div>
    <div><dt>{t.vitesse}</dt><dd>{vitesse(0)} km/h<small>{remplir(t.vitesse_plein, { n: vitesse(capacite) })}</small></dd></div>
    <div><dt>{t.tourelles_titre}</dt><dd>{train.tourelles.length} / {r.tourelles_max}</dd></div>
  </dl>
</section>

<style>
  .convoi {
    display: grid;
    gap: 14px;
    padding: 16px 18px;
    background: rgba(4, 10, 22, 0.8);
    border: 1px solid rgba(120, 190, 255, 0.16);
    border-left: 3px solid #9d6bff;
  }
  .rame {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px 0;
  }
  .voiture {
    position: relative;
    flex: 0 1 118px;
    min-width: 84px;
    margin: 0 12px 0 0;
    border: 1px solid rgba(120, 190, 255, 0.24);
    background: #050b16;
  }
  /* L'attelage entre deux voitures. */
  .voiture + .voiture::before {
    content: '';
    position: absolute;
    top: 50%;
    left: -13px;
    width: 12px;
    height: 4px;
    background: #6f88ad;
  }
  .motrice {
    flex-basis: 150px;
    border-color: #9d6bff;
  }
  .voiture img {
    display: block;
    width: 100%;
    height: 72px;
    object-fit: cover;
    filter: saturate(0.45) brightness(0.72) contrast(1.1);
  }
  .motrice img {
    height: 72px;
  }
  figcaption {
    display: flex;
    justify-content: space-between;
    gap: 6px;
    padding: 5px 8px;
    font: 600 12px var(--corps);
    color: #e8f3ff;
    white-space: nowrap;
  }
  small {
    font: 12px var(--mono);
    color: #8fb0d3;
  }
  .bout {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-left: 6px;
  }
  .faits {
    display: flex;
    flex-wrap: wrap;
    gap: 10px 34px;
    margin: 0;
  }
  dt {
    font: 600 12px/1.2 var(--titre);
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  dd {
    display: flex;
    align-items: baseline;
    gap: 8px;
    margin: 3px 0 0;
    font: 18px/1.1 var(--mono);
    color: #e8f3ff;
  }
  .jauge {
    display: block;
    width: 110px;
    height: 4px;
    margin-top: 5px;
    background: rgba(120, 190, 255, 0.15);
  }
  .jauge span {
    display: block;
    height: 100%;
    background: #43d1ff;
  }
  .jauge .bas {
    background: #ffb547;
  }
  :global(.fd.etroit) .bout .btn {
    min-height: 44px;
  }
</style>
