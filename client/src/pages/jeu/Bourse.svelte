<script lang="ts">
  // La Bourse des Traders (D983) : l'indice de chaque planète (le « S&NP »), le cours de chaque compagnie, ce que le
  // colon en a, et les ordres d'achat et de vente. Les cours viennent du moteur (vue.bourse), le même partout.
  import { api } from '../../lib/api';
  import { agir, demander, jeu } from '../../lib/base.svelte';
  import { nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { Prets } from '../../types/Prets';
  import type { VueBase } from '../../types/VueBase';
  import Panneau from './circuit/Panneau.svelte';
  import Change from './Change.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.bourse;
  const planetes: Record<string, string> = textes.jeu.planetes;
  const compagnies: Record<string, { nom: string }> = textes.jeu.compagnies;

  const bourse = $derived(vue.bourse ?? null);
  const listees = $derived(bourse?.planetes ?? []);
  let choisie = $state('');
  const planete = $derived(listees.includes(choisie) ? choisie : (listees[0] ?? ''));
  const lignes = $derived(bourse?.cours.filter((c) => c.planete === planete) ?? []);
  /** Le nombre d'actions de chaque ordre, par compagnie. */
  let quantites = $state<Record<string, number>>({});

  function signe(pct: number): string {
    return `${pct >= 0 ? '+' : ''}${nombre(pct, 2)} %`;
  }
  // D987 : les actions d'une autre planète se paient dans sa monnaie.
  const etrangere = $derived(planete !== vue.etat.planete);
  const caisse = $derived(etrangere ? (vue.etat.devises[planete] ?? 0) : vue.etat.tx);
  const unite = $derived(etrangere ? remplir(t.unite_etrangere, { planete: planetes[planete] ?? planete }) : 'TX');
  function position(compagnie: string) {
    return vue.etat.portefeuille[`${planete}:${compagnie}`] ?? null;
  }
  function quantite(compagnie: string): number {
    return Math.max(1, Math.floor(quantites[compagnie] ?? 10));
  }
  // D985 : le Trader prête ses TX ; ses offres paraissent chez Floresance.
  const tp = textes.jeu.prets_trader;
  const rp = jeu.catalogue!.capitale.prets;
  let prets = $state<Prets | null>(null);
  async function chargerPrets() {
    try {
      prets = await api.prets();
    } catch {
      prets = null;
    }
  }
  $effect(() => {
    void chargerPrets();
  });
  const miennes = $derived(prets?.offres.filter((o) => o.mienne) ?? []);
  let offre = $state({ montant: 5000, taux: 10, jours: 7 });
  async function offrir() {
    const demande = { montant_tx: Math.floor(offre.montant), taux_pct: offre.taux, jours: Math.floor(offre.jours) };
    await demander(() => api.offrirPret(demande), tp.offert);
    void chargerPrets();
  }
  async function retirer(id: number) {
    await demander(() => api.retirerPret({ offre: id }), tp.retire);
    void chargerPrets();
  }

  function ordre(achat: boolean, compagnie: string) {
    const n = quantite(compagnie);
    void agir(
      { type: achat ? 'acheter_actions' : 'vendre_actions', planete, compagnie, nombre: n },
      remplir(achat ? t.achete : t.vendu, { n, nom: compagnies[compagnie]?.nom ?? compagnie }),
    );
  }
</script>

{#if bourse}
  <Panneau titre={t.titre} badge={remplir(t.frais, { pct: nombre(bourse.frais_pct, 2) })} droite={t.aide}>
    <div class="planetes" role="tablist">
      {#each listees as p (p)}
        {@const variation = bourse.variations_indices[p] ?? 0}
        <button role="tab" aria-selected={p === planete} class="indice" class:choisi={p === planete} onclick={() => (choisie = p)}>
          <span>{remplir(t.indice, { planete: planetes[p] ?? p })}</span>
          <b>{nombre(bourse.indices[p] ?? 0, 1)}</b>
          <em class:hausse={variation >= 0} class:baisse={variation < 0}>{signe(variation)}</em>
        </button>
      {/each}
    </div>
    <table>
      <thead>
        <tr><th>{t.compagnie}</th><th>{t.cours}</th><th>{t.jour}</th><th>{t.detenues}</th><th>{t.valeur}</th><th>{t.ordre}</th></tr>
      </thead>
      <tbody>
        {#each lignes as c (c.compagnie)}
          {@const p = position(c.compagnie)}
          {@const valeur = p ? p.nombre * c.prix : 0}
          <tr>
            <td><b>{compagnies[c.compagnie]?.nom ?? c.compagnie}</b></td>
            <td class="nb">{nombre(c.prix, 2)} {unite}</td>
            <td class="nb" class:hausse={c.variation_pct >= 0} class:baisse={c.variation_pct < 0}>{signe(c.variation_pct)}</td>
            <td class="nb">{p ? nombre(p.nombre) : '—'}</td>
            <td class="nb">
              {#if p}
                {nombre(valeur)} {unite}
                <small class:hausse={valeur >= p.cout_tx} class:baisse={valeur < p.cout_tx}>{signe((valeur / Math.max(1, p.cout_tx) - 1) * 100)}</small>
              {:else}—{/if}
            </td>
            <td class="ordre">
              <input
                type="number"
                min="1"
                step="1"
                aria-label={t.nombre}
                value={quantite(c.compagnie)}
                oninput={(e) => (quantites[c.compagnie] = Number((e.currentTarget as HTMLInputElement).value))}
              />
              <button class="btn sm" disabled={jeu.occupe || caisse < c.prix * quantite(c.compagnie)} onclick={() => ordre(true, c.compagnie)}>{t.acheter}</button>
              <button class="btn sm" disabled={jeu.occupe || !p || p.nombre < quantite(c.compagnie)} onclick={() => ordre(false, c.compagnie)}>{t.vendre}</button>
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
    {#if etrangere}<p class="note">{remplir(t.caisse_etrangere, { tx: nombre(caisse), unite })}</p>{/if}
    <p class="note">{t.note}</p>
  </Panneau>
  {#if vue.change.frais_bourse_pct != null}<Change {vue} bourse />{/if}
  <Panneau titre={tp.titre} badge={remplir(tp.offres, { n: miennes.length, max: rp.trader_offres_max })} droite={tp.aide}>
    <div class="offre">
      <label>{tp.montant} <input type="number" min="1" max={rp.trader_montant_max_tx} step="100" bind:value={offre.montant} /></label>
      <label>{tp.taux} <input type="number" min={rp.trader_taux_min_pct} max={rp.trader_taux_max_pct} step="0.5" bind:value={offre.taux} /></label>
      <label>{tp.jours} <input type="number" min="1" max={rp.trader_jours_max} step="1" bind:value={offre.jours} /></label>
      <button
        class="btn sm"
        disabled={jeu.occupe || miennes.length >= rp.trader_offres_max || vue.etat.tx < offre.montant || offre.taux < rp.trader_taux_min_pct}
        onclick={() => void offrir()}
      >
        {tp.offrir}
      </button>
    </div>
    <h4>{tp.mes_offres}</h4>
    {#if miennes.length === 0}
      <p class="note">{tp.aucune}</p>
    {:else}
      <ul class="liste">
        {#each miennes as o (o.id)}
          <li>
            {remplir(tp.ligne, { montant: nombre(o.montant_tx), taux: nombre(o.taux_pct, 1), jours: o.jours })}
            <button class="btn sm" disabled={jeu.occupe} onclick={() => void retirer(o.id)}>{tp.retirer}</button>
          </li>
        {/each}
      </ul>
    {/if}
    {#if prets && prets.accordes.length > 0}
      <h4>{tp.accordes}</h4>
      <table>
        <thead><tr><th>{tp.emprunteur}</th><th>{tp.montant}</th><th>{tp.taux}</th><th>{tp.verse}</th></tr></thead>
        <tbody>
          {#each prets.accordes as a, i (i)}
            <tr>
              <td><b>{a.emprunteur}</b></td>
              <td class="nb">{nombre(a.montant_tx)} TX</td>
              <td class="nb">{nombre(a.taux_pct, 1)} %</td>
              <td class="nb">{nombre(a.verse_tx)} TX</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}
  </Panneau>
{/if}

<style>
  .planetes {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-bottom: 12px;
  }
  .indice {
    display: grid;
    gap: 2px;
    min-width: 140px;
    padding: 8px 12px;
    text-align: left;
    color: inherit;
    background: rgba(255, 255, 255, 0.03);
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 6px;
    cursor: pointer;
  }
  .indice.choisi {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.08);
  }
  .indice span {
    font: 600 11px var(--titre);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    opacity: 0.75;
  }
  .indice b {
    font: 18px var(--mono);
  }
  .indice em {
    font: normal 12px var(--mono);
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 13px;
  }
  th {
    text-align: left;
    font: 600 11px var(--titre);
    letter-spacing: 0.06em;
    text-transform: uppercase;
    opacity: 0.7;
    padding: 6px 8px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.1);
  }
  td {
    padding: 6px 8px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.05);
  }
  .nb {
    font-family: var(--mono);
    white-space: nowrap;
  }
  .nb small {
    display: block;
    font-size: 11px;
  }
  .hausse {
    color: #5be49b;
  }
  .baisse {
    color: #ff6b6b;
  }
  .ordre {
    display: flex;
    gap: 6px;
    align-items: center;
  }
  .ordre input {
    width: 64px;
    font: 13px var(--mono);
    color: inherit;
    background: rgba(0, 0, 0, 0.3);
    border: 1px solid rgba(255, 255, 255, 0.15);
    border-radius: 4px;
    padding: 4px 6px;
  }
  .offre {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
    align-items: center;
    font-size: 13px;
  }
  .offre input {
    width: 90px;
    margin-left: 4px;
    font: 13px var(--mono);
    color: inherit;
    background: rgba(0, 0, 0, 0.3);
    border: 1px solid rgba(255, 255, 255, 0.15);
    border-radius: 4px;
    padding: 4px 6px;
  }
  h4 {
    margin: 14px 0 6px;
    font: 600 11px var(--titre);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    opacity: 0.75;
  }
  .liste {
    display: grid;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .liste li {
    display: flex;
    gap: 12px;
    align-items: center;
    font: 13px var(--mono);
  }
  .note {
    margin-top: 10px;
    font-size: 12px;
    opacity: 0.75;
  }
</style>
