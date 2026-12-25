<script lang="ts">
  // D1865 : l'argent confié à un Trader. `cote` : « client », chez Floresance ; « trader », à sa Bourse.
  import { onMount } from 'svelte';
  import { api } from '../../lib/api';
  import { agir, demander, jeu } from '../../lib/base.svelte';
  import { duree, nombre, remplir } from '../../lib/format';
  import { monnaie } from '../../lib/monnaie.svelte';
  import textes from '../../textes/fr.json';
  import type { ReponsePlacements } from '../../types/ReponsePlacements';
  import type { VueBase } from '../../types/VueBase';

  let { vue, cote }: { vue: VueBase; cote: 'client' | 'trader' } = $props();

  const t = textes.jeu.placement;
  const r = jeu.catalogue!.metiers.trader.placements;
  let lu = $state<ReponsePlacements | null>(null);
  const charger = () =>
    api
      .placements()
      .then((x) => (lu = x))
      .catch(() => {});
  onMount(() => void charger());

  const ouvert = $derived(vue.etat.placements_ouverts === true);
  const reste = (fin: number) => duree(Math.max(0, fin - Date.now() / 1000));
  const tx = (n: number) => `${nombre(n)} ${monnaie.sigle}`;
  const pct = (n: number) => `${n > 0 ? '+' : ''}${nombre(n, 1)} %`;

  /** Ce que le colon confie à chaque Trader ; sans saisie, tout ce qu'il peut. */
  let montants = $state<Record<string, number>>({});
  const montant = (base: string, max: number) => Math.min(max, Math.floor(montants[base] ?? Math.min(max, vue.etat.tx)));

  async function placer(base: string, montant_tx: number) {
    await demander(() => api.placer({ base, montant_tx }), remplir(t.place, { base }));
    void charger();
  }
  async function reprendre() {
    await demander(() => api.reprendrePlacement(), t.repris);
    void charger();
  }
</script>

{#if cote === 'trader'}
  <section class="bloc">
    <p class="note">{remplir(t.aide_trader, { jours: r.jours, part: nombre(r.part_pct) })}</p>
    <button class="btn sm" class:plein={!ouvert} aria-pressed={ouvert} disabled={jeu.occupe} onclick={() => void agir({ type: 'ouvrir_placements', oui: !ouvert }).then(charger)}>{ouvert ? t.fermer : t.ouvrir}</button>
    <h4>{t.clients}{lu ? ` · ${lu.clients.length} / ${lu.clients_max}` : ''}</h4>
    {#if lu && lu.clients.length > 0}
      <ul>
        {#each lu.clients as c (c.base)}
          <li>
            <b>{c.base}</b>
            <span class="nb">{tx(c.montant_tx)}</span>
            <span class="nb" class:gain={c.part_tx > 0}>{remplir(t.ta_part, { tx: tx(c.part_tx) })}</span>
            <small>{remplir(t.reste, { temps: reste(c.fin) })}</small>
          </li>
        {/each}
      </ul>
    {:else}
      <p class="note">{t.aucun_client}</p>
    {/if}
  </section>
{:else if lu}
  <section class="bloc">
    {#if lu.mien}
      {@const m = lu.mien}
      {@const attente = m.reprise - Date.now() / 1000}
      <ul>
        <li>
          <b>{m.trader}</b>
          <span class="nb">{remplir(t.confie, { tx: tx(m.montant_tx) })}</span>
          <span class="nb" class:gain={m.vaut_tx > m.montant_tx} class:perte={m.vaut_tx < m.montant_tx}>{remplir(t.vaut, { tx: tx(m.vaut_tx) })}</span>
          <small>{remplir(t.reste, { temps: reste(m.fin) })}</small>
          <button class="btn sm" disabled={jeu.occupe || attente > 0} onclick={() => void reprendre()}>{attente > 0 ? remplir(t.reprendre_dans, { temps: duree(attente) }) : t.reprendre}</button>
        </li>
      </ul>
    {:else}
      <p class="note">{remplir(t.aide_client, { jours: r.jours, suivi: nombre(r.suivi_pct), max: nombre(r.gain_max_pct), part: nombre(r.part_pct) })}</p>
      {#if lu.offres.length === 0}
        <p class="note">{t.aucune_offre}</p>
      {:else}
        <ul>
          {#each lu.offres as o (o.base)}
            {@const n = montant(o.base, o.max_tx)}
            <li>
              <b>{o.base}</b>
              <span class="nb" class:gain={(o.semaine_pct ?? 0) > 0} class:perte={(o.semaine_pct ?? 0) < 0}>{o.semaine_pct == null ? t.nouveau : remplir(t.semaine, { pct: pct(o.semaine_pct) })}</span>
              <small>{remplir(t.max, { tx: tx(o.max_tx) })}</small>
              <span class="ordre">
                <input type="number" min={r.min_tx} max={o.max_tx} step="100" aria-label={t.montant} value={n} oninput={(e) => (montants[o.base] = Number((e.currentTarget as HTMLInputElement).value))} />
                <button class="btn sm" disabled={jeu.occupe || n < r.min_tx || vue.etat.tx < n} onclick={() => void placer(o.base, n)}>{t.placer}</button>
              </span>
            </li>
          {/each}
        </ul>
      {/if}
    {/if}
  </section>
{/if}

<style>
  .bloc {
    display: grid;
    justify-items: start;
    gap: 10px;
  }
  h4 {
    margin: 6px 0 0;
    font: 700 13px/1.2 var(--titre);
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--secondaire);
  }
  ul {
    display: grid;
    width: 100%;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 16px;
    padding: 8px 0;
    border-bottom: 1px solid rgba(255, 255, 255, 0.07);
  }
  li > .btn,
  .ordre {
    margin-left: auto;
  }
  .ordre {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  input {
    width: 100px;
    box-sizing: border-box;
    padding: 4px 6px;
    font: 13px var(--mono);
    color: inherit;
    background: rgba(0, 0, 0, 0.3);
    border: 1px solid rgba(255, 255, 255, 0.15);
    border-radius: 4px;
  }
  .note {
    margin: 0;
  }
  .nb {
    font-family: var(--mono);
    white-space: nowrap;
  }
  small {
    color: var(--secondaire);
    font: 12px var(--mono);
  }
  .gain {
    color: #8fe3a8;
  }
  .perte {
    color: #ff6b6b;
  }
  @media (max-width: 900px) {
    li > .btn,
    .ordre {
      width: 100%;
      margin-left: 0;
    }
    .ordre .btn {
      flex: 1;
    }
    input {
      width: 120px;
      height: 44px;
      font-size: 16px;
    }
  }
</style>
