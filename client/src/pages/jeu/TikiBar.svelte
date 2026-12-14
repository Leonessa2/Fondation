<script lang="ts">
  // Le Tiki Bar (BIBLE §9.2, D642) : un cadeau pour un autre colon de la planète. On choisit le
  // colon, puis le cadeau ; il le reçoit dans son dossier. Les images des cadeaux viendront de Jonathan.
  import { onMount } from 'svelte';
  import TeideMillion from './TeideMillion.svelte';
  import { api } from '../../lib/api';
  import { jeu, offrirCadeau } from '../../lib/base.svelte';
  import { nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  // D742 (34) : hors de ses heures (20 h à 2 h, heure réelle), le bar est fermé : « Ouvre dans 52 min ».
  let { vue, ferme = null }: { vue: VueBase; ferme?: string | null } = $props();
  const tv = textes.jeu.ville_v5.tiki;

  const t = textes.jeu.tiki_bar;
  const noms: Record<string, { nom: string; texte: string }> = t.cadeaux;
  const cadeaux = jeu.catalogue!.tiki.cadeau;

  // D1101 : deux onglets, les cadeaux et TeideMillion.
  let onglet = $state<'cadeaux' | 'loterie'>('cadeaux');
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

<div class="onglets" role="tablist">
  <button role="tab" aria-selected={onglet === 'cadeaux'} class:actif={onglet === 'cadeaux'} onclick={() => (onglet = 'cadeaux')}>{t.onglet_cadeaux}</button>
  <button role="tab" aria-selected={onglet === 'loterie'} class:actif={onglet === 'loterie'} onclick={() => (onglet = 'loterie')}>{textes.jeu.teidemillion.titre}</button>
</div>
{#if onglet === 'loterie'}
  <TeideMillion {vue} {ferme} />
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
        <select bind:value={choisi} disabled={ferme !== null} class:off={ferme !== null}>
          {#each colons as nom (nom)}<option value={nom}>{nom}</option>{/each}
        </select>
      </label>
    {/if}
    <!-- Maquette V5 : la liste des cadeaux reste affichée ; sans colon à qui offrir, les boutons le disent. -->
    <ul class="cadeaux">
      {#each cadeaux as c (c.id)}
        {@const personne = colons.length === 0}
        <li>
          <h3>{noms[c.id]?.nom ?? c.id}</h3>
          <p>{noms[c.id]?.texte ?? ''}</p>
          <!-- D750 (Q20) : les cadeaux sont des badges décoratifs, payés en TX. -->
          <span class="deco">{remplir(tv.badge, { tx: nombre(c.prix_tx) })}</span>
          <button
            class="cta"
            class:off={ferme !== null || personne}
            class:manque={ferme === null && !personne && vue.etat.tx < c.prix_tx}
            disabled={jeu.occupe || ferme !== null || personne || choisi === '' || vue.etat.tx < c.prix_tx}
            onclick={() =>
              void offrirCadeau({ base: choisi, cadeau: c.id }, remplir(t.offert, { nom: noms[c.id]?.nom ?? c.id, colon: choisi }))}
          >
            {ferme !== null
              ? remplir(tv.ouvre, { temps: ferme })
              : personne
                ? tv.personne
                : vue.etat.tx < c.prix_tx
                  ? remplir(textes.jeu.ville_v5.manque, { tx: nombre(c.prix_tx - vue.etat.tx) })
                  : remplir(t.offrir, { tx: nombre(c.prix_tx) })}
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</section>
{/if}

<style>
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
  .cta.off {
    background: transparent;
    color: #ffb547;
    border: 1px dashed rgba(255, 181, 71, 0.6);
  }
  select.off {
    opacity: 0.5;
    cursor: not-allowed;
    border-style: dashed;
  }
  .deco {
    font: 600 12px/1.3 var(--corps);
    color: #f2b27a;
  }
</style>
