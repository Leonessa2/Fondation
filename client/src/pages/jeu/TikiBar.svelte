<script lang="ts">
  // Le Tiki Bar (BIBLE §9.2, D642) : un cadeau pour un autre colon de la planète. On choisit le
  // colon, puis le cadeau ; il le reçoit dans son dossier. Les images des cadeaux viendront de Jonathan.
  import { onMount } from 'svelte';
  import { api } from '../../lib/api';
  import { jeu, offrirCadeau } from '../../lib/base.svelte';
  import { nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.tiki_bar;
  const noms: Record<string, { nom: string; texte: string }> = t.cadeaux;
  const cadeaux = jeu.catalogue!.tiki.cadeau;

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
  });
</script>

<section class="tiki">
  <h2>{t.titre}</h2>
  {#if colons === null}
    <p class="vide" role="status">{t.charge}</p>
  {:else if colons.length === 0}
    <p class="vide">{t.personne}</p>
  {:else}
    <label class="pour">
      <span>{t.pour}</span>
      <select bind:value={choisi}>
        {#each colons as nom (nom)}<option value={nom}>{nom}</option>{/each}
      </select>
    </label>
    <ul class="cadeaux">
      {#each cadeaux as c (c.id)}
        <li>
          <h3>{noms[c.id]?.nom ?? c.id}</h3>
          <p>{noms[c.id]?.texte ?? ''}</p>
          <button
            class="cta"
            disabled={jeu.occupe || choisi === '' || vue.etat.tx < c.prix_tx}
            onclick={() =>
              void offrirCadeau({ base: choisi, cadeau: c.id }, remplir(t.offert, { nom: noms[c.id]?.nom ?? c.id, colon: choisi }))}
          >
            {remplir(t.offrir, { tx: nombre(c.prix_tx) })}
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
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
    opacity: 0.45;
    cursor: not-allowed;
  }
</style>
