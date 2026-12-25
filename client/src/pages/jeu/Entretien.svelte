<script lang="ts">
  // D1861 : le contrat d'entretien. `cote` : « client », sur la page de ses flottes ; « logistic », à sa Gare.
  import { onMount } from 'svelte';
  import { api } from '../../lib/api';
  import { agir, demander, jeu } from '../../lib/base.svelte';
  import { direBesoins } from '../../lib/depannages.svelte';
  import { duree, nombre, remplir } from '../../lib/format';
  import { monnaie } from '../../lib/monnaie.svelte';
  import textes from '../../textes/fr.json';
  import type { ReponseEntretiens } from '../../types/ReponseEntretiens';
  import type { VueBase } from '../../types/VueBase';

  let { vue, cote }: { vue: VueBase; cote: 'client' | 'logistic' } = $props();

  const t = textes.jeu.entretien;
  const regles = jeu.catalogue!.metiers.logistic;
  let lu = $state<ReponseEntretiens | null>(null);
  const charger = () =>
    api
      .entretiens()
      .then((r) => (lu = r))
      .catch(() => {});
  onMount(() => void charger());

  const ouvert = $derived(vue.etat.entretien_ouvert === true);
  const reste = (fin: number) => duree(Math.max(0, fin - Date.now() / 1000));

  async function signer(base: string) {
    await demander(() => api.signerEntretien({ base }), remplir(t.signe, { base }));
    void charger();
  }
  async function rompre() {
    lu = await api.rompreEntretien().catch(() => lu);
  }
</script>

{#if cote === 'logistic'}
  <section class="bloc">
    <h4>{t.clients}{lu ? ` · ${lu.clients.length} / ${lu.clients_max}` : ''}</h4>
    <p class="note">{remplir(t.aide_logistic, { jours: regles.entretien.jours })}</p>
    {#if lu && lu.clients.length > 0}
      <ul>
        {#each lu.clients as c (c.base)}
          <li>
            <b>{c.base}</b>
            <span class:manque={c.attend}>{c.attend ? remplir(t.attend, { quoi: direBesoins(c.attend) }) : t.pretes}</span>
            <small>{remplir(t.reste, { temps: reste(c.jusqu_a) })}</small>
          </li>
        {/each}
      </ul>
    {/if}
    <button class="btn" class:plein={!ouvert} aria-pressed={ouvert} disabled={jeu.occupe} onclick={() => void agir({ type: 'ouvrir_entretien', oui: !ouvert })}>{ouvert ? t.fermer : t.ouvrir}</button>
  </section>
{:else if lu && (lu.contrat || lu.offres.length > 0)}
  <section class="carte">
    {#if lu.contrat}
      <div>
        <h3>{t.titre}</h3>
        <p class="note"><b>{lu.contrat.base}</b> · {remplir(t.reste, { temps: reste(lu.contrat.jusqu_a) })}</p>
      </div>
      <div class="rangee">
        <button class="btn sm ghost" onclick={() => void rompre()}>{t.rompre}</button>
      </div>
    {:else}
      <div>
        <h3>{t.titre}</h3>
        <p class="note">
          {remplir(t.aide_client, { jours: regles.entretien.jours, tx: nombre(regles.depannage.tx_par_point), base: nombre(jeu.catalogue!.flottes.combat.reparation_tx_par_point), sigle: monnaie.sigle })}
        </p>
      </div>
      <div class="rangee">
        {#each lu.offres as o (o.base)}
          <button class="btn sm" disabled={jeu.occupe} onclick={() => void signer(o.base)}>{remplir(t.signer, { base: o.base })}</button>
        {/each}
      </div>
    {/if}
  </section>
{/if}

<style>
  .bloc {
    display: grid;
    justify-items: start;
    gap: 10px;
    padding: 14px;
    border: 1px solid var(--lisere);
    background: rgba(6, 13, 26, 0.5);
  }
  .carte {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 12px 14px;
    border: 1px solid rgba(120, 190, 255, 0.14);
    background: rgba(4, 10, 22, 0.78);
  }
  h3 {
    margin: 0;
    font: 700 12px var(--titre);
    letter-spacing: 3px;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  h4 {
    margin: 0;
    font: 700 13px/1.2 var(--titre);
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--secondaire);
  }
  ul {
    display: grid;
    gap: 6px;
    width: 100%;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li,
  .rangee {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 14px;
  }
  .note {
    margin: 0;
  }
  .carte .note {
    margin-top: 4px;
  }
  small {
    color: var(--secondaire);
    font: 12px var(--mono);
  }
  .manque {
    color: var(--attention);
  }
</style>
