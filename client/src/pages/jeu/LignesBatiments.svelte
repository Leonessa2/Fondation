<script lang="ts" module>
  /** Une ligne : un bâtiment d'une structure d'État, présenté comme ceux d'un Superviseur (D1193). */
  export type LigneBatiment = {
    id: string;
    image: string | undefined;
    nom: string;
    /** « niv 30 / 100 », « projet »… ; rien pour un bâtiment sans niveau. */
    niveau?: string;
    role: string;
    etat: string;
    pouvoir: string;
    ok: boolean;
    /** Un module d'un autre bâtiment (le Chantier) : rangé sous lui. */
    module?: string;
    /** Sa page, s'il en a une. */
    vers?: string;
    jauge?: { lib: string; val: string; pct: number; couleur?: string };
    gros?: { val: string; lib: string };
  };
</script>

<script lang="ts">
  // D1193 (Preda, 18/12 : « les composants de la Capitale doivent être présentés comme ceux des Superviseurs ») : les
  // bâtiments d'une structure d'État en lignes, comme les équipements d'un véhicule : image, nom et niveau, état, rôle et
  // pouvoir, puis une mesure. Le Superviseur, la Capitale, les Métropoles et les infrastructures.
  import type { Snippet } from 'svelte';
  import Lien from '../../lib/Lien.svelte';

  let {
    titre,
    lignes,
    voir = '',
    apres,
    pied,
  }: {
    titre: string;
    lignes: LigneBatiment[];
    /** Le texte du lien vers la page d'un bâtiment. */
    voir?: string;
    /** Ce qui suit les apports d'une ligne (un bouton), par son id. */
    apres?: Snippet<[string]>;
    pied?: Snippet;
  } = $props();
</script>

<section class="equipements">
  <h3>{titre}</h3>
  {#each lignes as c (c.id)}
    <article class:absent={!c.ok} class:module={c.module}>
      <span class="vue"><img src={c.image} alt="" /></span>
      <div class="nom">
        <b>
          {c.nom}
          {#if c.module}<span class="niv module-du">{c.module}</span>{/if}
          {#if c.niveau}<span class="niv">{c.niveau}</span>{/if}
        </b>
        <span>{c.etat}</span>
      </div>
      <div class="apports">
        <span>{c.role}</span>
        <span class="pouvoir">{c.pouvoir}</span>
        {#if c.vers}<Lien vers={c.vers} classe="voir">{voir} →</Lien>{/if}
        {@render apres?.(c.id)}
      </div>
      <div class="stock">
        {#if c.jauge}
          <div class="jauge">
            <p><span>{c.jauge.lib}</span><b>{c.jauge.val}</b></p>
            <span class="fil"><span style:width="{Math.min(100, Math.max(0, c.jauge.pct))}%" style:background={c.jauge.couleur ?? '#43d1ff'}></span></span>
          </div>
        {:else if c.gros}
          <div class="gros"><b>{c.gros.val}</b> <span>{c.gros.lib}</span></div>
        {/if}
      </div>
    </article>
  {/each}
  {@render pied?.()}
</section>

<style>
  .equipements {
    --item: 88px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  h3 {
    margin: 4px 0 2px;
    font: 700 13px var(--titre);
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: #7fe8ff;
  }
  article {
    position: relative;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 16px;
    padding: 0 14px 0 0;
    background: rgba(4, 10, 22, 0.82);
    border: 1px solid rgba(120, 190, 255, 0.16);
  }
  .absent {
    border: 1px dashed rgba(255, 181, 71, 0.6);
  }
  article.module {
    margin-left: 28px;
  }
  .vue {
    flex: none;
    display: grid;
    place-items: center;
    width: var(--item);
    height: var(--item);
    overflow: hidden;
    background: #02060e;
  }
  .vue img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .nom {
    flex: 0 1 210px;
    display: flex;
    flex-direction: column;
    font: 12px var(--mono);
    color: #7fe8ff;
  }
  .nom b {
    font: 700 16px var(--titre);
    letter-spacing: 1px;
    color: #e8f3ff;
  }
  .niv {
    margin-left: 6px;
    padding: 1px 5px;
    border: 1px solid rgba(67, 209, 255, 0.45);
    font: 600 10px var(--mono);
    letter-spacing: 0.06em;
    color: #7fe8ff;
    vertical-align: middle;
  }
  .module-du {
    border-color: rgba(255, 181, 71, 0.5);
    color: #ffcf85;
  }
  .apports {
    flex: 1 1 160px;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 2px 14px;
    padding: 4px 0;
    font-size: 13px;
    color: #c9dbef;
  }
  .pouvoir {
    color: #7fe8ff;
  }
  .apports :global(.voir) {
    font: 600 11px var(--mono);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: #43d1ff;
  }
  /* D1432 (A13) : toute la carte ouvre la page du bâtiment ; ses autres boutons restent au-dessus. */
  .apports :global(.voir)::after {
    content: '';
    position: absolute;
    inset: 0;
  }
  .apports :global(button),
  .apports :global(input),
  .apports :global(select),
  .apports :global(a:not(.voir)) {
    position: relative;
    z-index: 1;
  }
  .stock {
    flex: 0 1 220px;
    min-width: 160px;
    padding: 6px 0;
  }
  .jauge p {
    display: flex;
    justify-content: space-between;
    margin: 0 0 4px;
    font: 11px var(--mono);
    color: #8fb3d6;
  }
  .jauge b {
    color: #e8f3ff;
  }
  .fil {
    display: block;
    height: 6px;
    background: rgba(120, 190, 255, 0.12);
  }
  .fil > span {
    display: block;
    height: 100%;
  }
  .gros b {
    font: 700 22px var(--titre);
    color: #e8f3ff;
  }
  .gros span {
    font: 11px var(--mono);
    color: #8fb3d6;
  }
  @media (max-width: 900px) {
    article {
      --item: 72px;
      gap: 8px 12px;
      padding: 0 10px 0 0;
    }
    article.module {
      margin-left: 12px;
    }
    .nom {
      flex: 1 1 0;
      min-width: 0;
    }
    .apports,
    .stock {
      flex: 1 1 100%;
      min-width: 0;
      padding-left: 12px;
    }
    .apports :global(.voir) {
      padding: 12px 0;
      font-size: 14px;
    }
    .niv,
    .jauge p,
    .gros span {
      font-size: 12px;
    }
  }
</style>
