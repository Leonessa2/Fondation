<script lang="ts">
  // D1157 (Preda, 17/12 : « un bouton dans la colonne de la Métropole, Bastions, etc. pour accéder à la fiche de chaque
  // bâtiment d'infrastructure ; même système que les Superviseurs ») : les infrastructures de la carte, les plus proches
  // de la base en tête. Une carte ouvre sa fiche.
  import { voitEtat } from '../../lib/acces';
  import { api } from '../../lib/api';
  import { jeu } from '../../lib/base.svelte';
  import { ecart, type Point } from '../../lib/carte';
  import { cheminInfrastructure } from '../../lib/ecrans';
  import { nombre, remplir } from '../../lib/format';
  import { IMAGES_INFRA, imageInfra, nomAtelier, nomInfra, nomSorteInfra } from '../../lib/infrastructures';
  import Lien from '../../lib/Lien.svelte';
  import { enRonde } from '../../lib/ronde';
  import textes from '../../textes/fr.json';
  import type { FicheInfrastructure } from '../../types/FicheInfrastructure';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();
  const t = textes.jeu.infra;
  /** D1767 : ce qu'elles produisent pour la Capitale. */
  const vu = $derived(voitEtat(vue));

  let liste = $state<FicheInfrastructure[] | null>(null);
  let erreur = $state(false);
  let essai = $state(0);
  $effect(() => {
    void essai;
    const planete = jeu.planete;
    const lire = () =>
      void api
        .infrastructures(planete)
        .then((r) => {
          liste = r;
          erreur = false;
        })
        .catch(() => (erreur = true));
    lire();
    return enRonde(lire, 60_000);
  });

  /** La distance à la base, en km (1 u = 100 m, D831). */
  function km(p: Point): number {
    const e = ecart(vue.base as Point, p);
    return Math.hypot(e[0], e[1]) / 10;
  }
  const triees = $derived((liste ?? []).slice().sort((a, b) => km(a.point as Point) - km(b.point as Point)));
</script>

<section class="infras">
  <!-- D1579 : le même en-tête que les Superviseurs et les Bastions. -->
  <header class="hero">
    <img class="fond" src={IMAGES_INFRA.raffinerie} alt="" />
    <div class="voile"></div>
    <div class="contenu">
      <h1>{t.titre}</h1>
      <p class="role">{t.aide}</p>
    </div>
  </header>
  {#if erreur && liste === null}
    <p class="note" role="alert">{t.erreur}</p>
    <button class="btn relire" onclick={() => (essai += 1)}>{textes.jeu.reessayer}</button>
  {:else if liste === null}
    <p class="note">{t.charge}</p>
  {:else}
    <div class="cartes">
      {#each triees as f (f.id)}
        {@const k = km(f.point as Point)}
        <Lien vers={cheminInfrastructure(f.id)} classe={`carte${f.etat_pct < 100 ? ' abimee' : ''}`}>
          <div class="image"><img src={imageInfra(f.id, f.sorte)} alt="" /></div>
          <div class="corps">
            <h3>{nomInfra(f.id)}</h3>
            <p class="sorte">{nomSorteInfra(f.sorte)} · {remplir(t.km, { km: nombre(k, k < 10 ? 1 : 0) })}</p>
            <div class="jauge" aria-label={t.etat}><span style:width={`${Math.max(0, Math.min(100, f.etat_pct))}%`}></span></div>
            <p class="ligne"><span>{t.etat}</span><b>{nombre(f.etat_pct)} %</b></p>
            {#if f.sorte === 'barrage'}
              <p class={f.crue_fin != null ? 'perte' : 'ligne'}>{f.crue_fin != null ? t.barrage_rompu : t.barrage_retient}</p>
            {:else if vu}
            <p class="ligne">
              <span>{t.sert}</span>
              <b>{f.ateliers.length ? f.ateliers.map(nomAtelier).join(', ') : t.sert_rien}</b>
            </p>
            {/if}
            {#if vu && f.perte_pct > 0.05}
              <p class="perte">{remplir(t.effet_val, { p: nombre(f.perte_pct, 1) })}</p>
            {/if}
          </div>
        </Lien>
      {/each}
    </div>
  {/if}
</section>

<style>
  .infras {
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding: 0 14px 18px 18px;
  }
  .hero {
    position: relative;
    min-height: 220px;
    overflow: hidden;
    border: 1px solid rgba(120, 190, 255, 0.18);
  }
  .fond {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .voile {
    position: absolute;
    inset: 0;
    background: linear-gradient(90deg, rgba(3, 8, 18, 0.94) 0%, rgba(3, 8, 18, 0.72) 45%, rgba(3, 8, 18, 0.1) 100%);
  }
  .contenu {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 10px;
    max-width: 620px;
    padding: 18px 22px 20px;
  }
  h1 {
    margin: 0;
    font-size: 48px;
    line-height: 1;
    letter-spacing: 4px;
    text-transform: uppercase;
  }
  .role,
  .note {
    margin: 0;
    font-size: 14px;
    line-height: 1.45;
    color: #c9dbef;
  }
  .note {
    max-width: 820px;
    color: #8fb0d3;
  }
  .relire {
    align-self: flex-start;
  }
  .cartes {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(240px, 1fr));
    gap: 14px;
  }
  .cartes :global(.carte) {
    display: flex;
    flex-direction: column;
    border: 1px solid rgba(120, 190, 255, 0.18);
    background: rgba(8, 18, 32, 0.72);
    color: inherit;
    text-decoration: none;
  }
  .cartes :global(.carte:hover) {
    border-color: rgba(67, 209, 255, 0.55);
  }
  .cartes :global(.carte.abimee) {
    border-color: rgba(255, 181, 71, 0.55);
  }
  .image {
    height: 110px;
    overflow: hidden;
    background: rgba(120, 190, 255, 0.06);
  }
  .image img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    filter: saturate(0.75) brightness(0.85);
  }
  .corps {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 10px 14px 14px;
  }
  h3 {
    margin: 0;
    font: 600 16px/1.2 var(--corps);
    color: #fff;
  }
  .sorte {
    margin: 0;
    font-size: 12px;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  .jauge {
    height: 6px;
    background: rgba(120, 190, 255, 0.12);
  }
  .jauge span {
    display: block;
    height: 100%;
    background: #43d1ff;
  }
  .ligne {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    margin: 0;
    font-size: 13px;
    color: #8fb0d3;
  }
  .ligne b {
    font-weight: 400;
    color: #e8f3ff;
    text-align: right;
  }
  .perte {
    margin: 0;
    font-size: 13px;
    color: #ffb547;
  }
  @media (max-width: 900px) {
    .hero {
      min-height: 0;
    }
    h1 {
      font-size: clamp(28px, 9.4vw, 40px);
      letter-spacing: 2px;
    }
  }
</style>
