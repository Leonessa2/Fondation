<script lang="ts">
  // Open Security (BIBLE §9.2, D647) : des contrats de défense temporaire. Les gardes tiennent le
  // Périmètre avec les tourelles quand une vague de l'Essaim arrive, jusqu'à la fin du contrat.
  import { agir, jeu } from '../../lib/base.svelte';
  import { duree, nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.open_security;
  const noms: Record<string, { nom: string; texte: string }> = t.contrats;
  const contrats = jeu.catalogue!.securite.contrat;
  const enPoste = $derived(
    vue.etat.securite && vue.etat.securite.fin > vue.maintenant ? vue.etat.securite : null,
  );
  const vague = $derived(vue.etat.vague);
</script>

<section class="securite">
  <div class="etat" class:actif={enPoste}>
    {#if enPoste}
      <b>{remplir(t.en_poste, { n: enPoste.gardes })}</b>
      <span>{remplir(t.reste, { temps: duree(enPoste.fin - vue.maintenant) })}</span>
    {:else}
      <b>{t.aucun}</b>
    {/if}
    {#if vague}
      <span class="vague">{remplir(t.vague, { temps: duree(Math.max(0, vague.arrivee - vue.maintenant)) })}</span>
    {/if}
  </div>
  <h2>{t.titre}</h2>
  <ul class="contrats">
    {#each contrats as c (c.id)}
      <li>
        <h3>{noms[c.id]?.nom ?? c.id}</h3>
        <p>{noms[c.id]?.texte ?? ''}</p>
        <dl>
          <dt>{t.gardes}</dt>
          <dd>{c.gardes}</dd>
          <dt>{t.duree}</dt>
          <dd>{duree(c.duree_h * 3600)}</dd>
        </dl>
        <button
          class="cta"
          disabled={jeu.occupe || vue.etat.tx < c.prix_tx}
          onclick={() =>
            void agir({ type: 'contrat_securite', contrat: c.id }, remplir(t.signe, { nom: noms[c.id]?.nom ?? c.id }))}
        >
          {remplir(enPoste ? t.prolonger : t.signer, { tx: nombre(c.prix_tx) })}
        </button>
      </li>
    {/each}
  </ul>
  <p class="note">{t.note}</p>
</section>

<style>
  .securite {
    display: grid;
    gap: 12px;
    padding: 18px;
  }
  .etat {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 6px 16px;
    padding: 10px 14px;
    background: rgba(6, 13, 26, 0.7);
    border-left: 3px solid #6f88ad;
    color: #c9d8ea;
    font-size: 14px;
  }
  .etat.actif {
    border-left-color: var(--vif);
  }
  .etat b {
    color: #e8f3ff;
    font: 700 16px/1.2 Rajdhani, sans-serif;
    letter-spacing: 0.04em;
  }
  .vague {
    color: #ff9a6b;
  }
  h2 {
    margin: 6px 0 0;
    color: var(--vif);
    font: 700 18px/1.2 Rajdhani, sans-serif;
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }
  .contrats {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
    gap: 12px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .contrats li {
    display: grid;
    gap: 8px;
    align-content: start;
    padding: 14px;
    background: rgba(6, 13, 26, 0.7);
    border: 1px solid rgba(120, 190, 255, 0.2);
    border-top: 2px solid var(--vif);
  }
  h3 {
    margin: 0;
    color: #e8f3ff;
    font: 700 17px/1.2 Rajdhani, sans-serif;
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }
  .contrats p,
  .note {
    margin: 0;
    color: #c9d8ea;
    font-size: 13px;
  }
  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 2px 12px;
    margin: 0;
    font-size: 13px;
  }
  dt {
    color: #8fb0d3;
  }
  dd {
    margin: 0;
    color: #e8f3ff;
  }
  .cta {
    justify-self: start;
    padding: 7px 14px;
    background: var(--vif);
    border: 0;
    color: #04101c;
    font: 700 13px/1 Rajdhani, sans-serif;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    cursor: pointer;
  }
  .cta:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
</style>
