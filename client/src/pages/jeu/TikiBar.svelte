<script lang="ts">
  // Le Tiki Bar (BIBLE §9.2, D642) : un cadeau pour un autre colon de la planète. On choisit le
  // colon, puis le cadeau ; il le reçoit dans son dossier. Les images des cadeaux viendront de Preda.
  import { onMount } from 'svelte';
  import PredaMillion from './PredaMillion.svelte';
  import { api } from '../../lib/api';
  import { jeu, offrirCadeau } from '../../lib/base.svelte';
  import { nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { Loterie } from '../../types/Loterie';
  import type { VueBase } from '../../types/VueBase';

  // D742 (34) : hors de ses heures (20 h à 2 h, heure réelle), le bar est fermé : « Ouvre dans 52 min ».
  let { vue, ferme = null }: { vue: VueBase; ferme?: string | null } = $props();
  const tv = textes.jeu.ville_v5.tiki;

  const t = textes.jeu.tiki_bar;
  const noms: Record<string, { nom: string; texte: string }> = t.cadeaux;
  const cadeaux = jeu.catalogue!.tiki.cadeau;

  // D1101, D1102 : une page d'accueil qui résume les services du bar, puis une page par service.
  let onglet = $state<'accueil' | 'cadeaux' | 'loterie'>('accueil');
  const tp = textes.jeu.predamillion;
  const r = jeu.catalogue!.tiki.predamillion;
  let loterie = $state<Loterie | null>(null);
  const prix = cadeaux.map((c) => c.prix_tx);
  const recus = $derived(vue.etat.cadeaux.length);
  const miens = $derived((loterie?.mes_tickets ?? []).filter((k) => k.semaine === loterie?.semaine).length);
  function quand(sec: number): string {
    return new Date(sec * 1000).toLocaleString('fr-FR', { weekday: 'long', hour: '2-digit', minute: '2-digit' });
  }
  let colons = $state<string[] | null>(null);
  let choisi = $state('');
  onMount(() => {
    api
      .voisins()
      .then((r) => {
        colons = r.voisins.map((v) => v.nom);
        choisi = colons[0] ?? '';
      })
      .catch(() => (colons = []));
    api
      .loterie()
      .then((l) => (loterie = l))
      .catch(() => (loterie = null));
  });
</script>

<div class="onglets" role="tablist">
  <button role="tab" aria-selected={onglet === 'accueil'} class:actif={onglet === 'accueil'} onclick={() => (onglet = 'accueil')}>{t.onglet_accueil}</button>
  <button role="tab" aria-selected={onglet === 'cadeaux'} class:actif={onglet === 'cadeaux'} onclick={() => (onglet = 'cadeaux')}>{t.onglet_cadeaux}</button>
  <button role="tab" aria-selected={onglet === 'loterie'} class:actif={onglet === 'loterie'} onclick={() => (onglet = 'loterie')}>{textes.jeu.predamillion.titre}</button>
</div>
{#if onglet === 'accueil'}
  <section class="accueil">
    <h2>{t.services}</h2>
    <div class="cartes">
      <button class="carte" onclick={() => (onglet = 'cadeaux')}>
        <h3>{t.titre}</h3>
        <p>{remplir(t.resume_cadeaux, { n: cadeaux.length, min: nombre(Math.min(...prix)), max: nombre(Math.max(...prix)) })}</p>
        <dl>
          <div><dt>{t.resume_colons}</dt><dd>{colons === null ? '…' : nombre(colons.length)}</dd></div>
          <div><dt>{t.resume_recus}</dt><dd>{nombre(recus)}</dd></div>
        </dl>
        <span class="aller">{t.aller_cadeaux} →</span>
      </button>
      <button class="carte" onclick={() => (onglet = 'loterie')}>
        <h3>{tp.titre}</h3>
        <p>{remplir(tp.resume, { choix: r.choix, max: r.numeros_max, tx: nombre(r.prix_tx) })}</p>
        <dl>
          <div><dt>{tp.cagnotte}</dt><dd class="or">{loterie ? nombre(loterie.cagnotte_tx) + ' TX' : '…'}</dd></div>
          <div><dt>{tp.prochain}</dt><dd>{loterie ? quand(loterie.tirage_le) : '…'}</dd></div>
          <div><dt>{tp.mes}</dt><dd>{loterie ? remplir(tp.sur, { n: miens, max: r.tickets_semaine }) : '…'}</dd></div>
          {#if loterie?.dernier}<div><dt>{tp.dernier}</dt><dd>{loterie.dernier.numeros.join(' · ')}</dd></div>{/if}
        </dl>
        <span class="aller">{tp.aller} →</span>
      </button>
    </div>
  </section>
{:else if onglet === 'loterie'}
  <PredaMillion {vue} {ferme} />
{:else}
<section class="tiki">
  <h2>{t.titre}</h2>
  {#if colons === null}
    <p class="vide" role="status">{t.charge}</p>
  {:else}
    {#if colons.length === 0}
      <p class="vide">{t.personne}</p>
    {:else}
      <label class="pour">
        <span>{t.pour}</span>
        <select bind:value={choisi}>
          {#each colons as nom (nom)}<option value={nom}>{nom}</option>{/each}
        </select>
      </label>
    {/if}
    <!-- D1432 (Z20) : fermé, le bar le dit une fois ; la liste des cadeaux reste affichée, sans bouton. -->
    {#if ferme !== null}<p class="ferme" role="status">{remplir(tv.ouvre, { temps: ferme })}</p>{/if}
    <ul class="cadeaux">
      {#each cadeaux as c (c.id)}
        <li>
          <h3>{noms[c.id]?.nom ?? c.id}</h3>
          <p>{noms[c.id]?.texte ?? ''}</p>
          <!-- D750 (Q20) : les cadeaux sont des badges décoratifs, payés en TX. -->
          <span class="deco">{remplir(tv.badge, { tx: nombre(c.prix_tx) })}</span>
          {#if ferme === null && colons.length > 0}<button
            class="cta"
            class:manque={vue.etat.tx < c.prix_tx}
            disabled={jeu.occupe || choisi === '' || vue.etat.tx < c.prix_tx}
            onclick={() =>
              void offrirCadeau({ base: choisi, cadeau: c.id }, remplir(t.offert, { nom: noms[c.id]?.nom ?? c.id, colon: choisi }))}
          >
            {vue.etat.tx < c.prix_tx
              ? remplir(textes.jeu.ville_v5.manque, { tx: nombre(c.prix_tx - vue.etat.tx) })
              : remplir(t.offrir, { tx: nombre(c.prix_tx) })}
          </button>{/if}
        </li>
      {/each}
    </ul>
  {/if}
</section>
{/if}

<style>
  .accueil {
    display: grid;
    gap: 14px;
    padding: 18px;
  }
  .cartes {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
    gap: 14px;
  }
  .carte {
    display: grid;
    gap: 10px;
    align-content: start;
    padding: 16px;
    background: rgba(6, 13, 26, 0.75);
    border: 1px solid var(--vif);
    color: #c9d8ea;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .carte:hover {
    background: rgba(40, 14, 26, 0.85);
  }
  .carte p {
    margin: 0;
    font-size: 13px;
  }
  .carte dl {
    display: grid;
    gap: 4px;
    margin: 0;
  }
  .carte dl div {
    display: flex;
    justify-content: space-between;
    gap: 10px;
    padding: 3px 0;
    border-bottom: 1px solid rgba(255, 255, 255, 0.06);
    font-size: 13px;
  }
  .carte dd {
    margin: 0;
    color: #f2f6fb;
    font-family: var(--mono);
  }
  .carte dd.or {
    color: #ffd27a;
    font-weight: 700;
  }
  .aller {
    justify-self: start;
    color: var(--vif);
    font: 700 14px/1 Rajdhani, sans-serif;
    letter-spacing: 0.05em;
    text-transform: uppercase;
  }
  .onglets {
    display: flex;
    gap: 4px;
    padding: 14px 18px 0;
    border-bottom: 1px solid rgba(255, 181, 71, 0.3);
  }
  .onglets button {
    padding: 8px 14px;
    background: transparent;
    border: 0;
    border-bottom: 2px solid transparent;
    color: #c9d8ea;
    font: 700 14px/1 Rajdhani, sans-serif;
    letter-spacing: 0.05em;
    text-transform: uppercase;
    cursor: pointer;
  }
  .onglets button.actif {
    color: var(--vif);
    border-bottom-color: var(--vif);
  }
  .tiki {
    display: grid;
    gap: 14px;
    padding: 18px;
  }
  h2 {
    margin: 0;
    color: var(--vif);
    font: 700 18px/1.2 Rajdhani, sans-serif;
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }
  .vide {
    margin: 0;
    color: #c9d8ea;
  }
  .pour {
    display: flex;
    align-items: center;
    gap: 10px;
    color: #c9d8ea;
    font-size: 14px;
  }
  select {
    min-width: 240px;
    padding: 6px 8px;
    background: rgba(6, 13, 26, 0.85);
    border: 1px solid var(--vif);
    color: #f2f6fb;
    font: inherit;
  }
  .cadeaux {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
    gap: 12px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .cadeaux li {
    display: grid;
    gap: 8px;
    align-content: start;
    padding: 14px;
    background: rgba(6, 13, 26, 0.7);
    border: 1px solid var(--vif);
  }
  h3 {
    margin: 0;
    color: #ffe0b8;
    font: 700 16px/1.2 Rajdhani, sans-serif;
  }
  .cadeaux p {
    margin: 0;
    color: #c9d8ea;
    font-size: 13px;
  }
  .cta {
    justify-self: start;
    padding: 6px 12px;
    background: var(--vif);
    border: 0;
    color: #1a0b05;
    font: 700 13px/1 Rajdhani, sans-serif;
    cursor: pointer;
  }
  .cta:disabled {
    cursor: not-allowed;
  }
  .ferme {
    margin: 0;
    padding: 12px 14px;
    background: rgba(6, 13, 26, 0.85);
    border: 1px dashed rgba(255, 181, 71, 0.6);
    color: #ffb547;
    font: 600 15px/1.2 var(--corps);
  }
  .deco {
    font: 600 12px/1.3 var(--corps);
    color: #f2b27a;
  }
  @media (max-width: 900px) {
    .accueil,
    .tiki {
      padding: 14px 12px;
    }
    .cartes {
      grid-template-columns: minmax(0, 1fr);
    }
    .cadeaux {
      grid-template-columns: repeat(2, minmax(0, 1fr));
      gap: 8px;
    }
    .cadeaux li {
      padding: 10px;
    }
    .onglets {
      padding: 10px 12px 0;
      overflow-x: auto;
    }
    .onglets button {
      min-height: 44px;
      padding: 8px 10px;
      white-space: nowrap;
    }
    .cta {
      justify-self: stretch;
      min-height: 44px;
    }
    select {
      flex: 1;
      min-width: 0;
      min-height: 44px;
      font-size: 16px;
    }
  }
</style>
