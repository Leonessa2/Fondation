<script lang="ts">
  // La Bourse des Traders (D983) : l'indice de chaque planète (le « S&NP »), le cours de chaque compagnie, ce que le
  // colon en a, et les ordres d'achat et de vente. Les cours viennent du moteur (vue.bourse), le même partout.
  import { agir, jeu } from '../../lib/base.svelte';
  import { nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Panneau from './circuit/Panneau.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.bourse;
  const planetes: Record<string, string> = textes.jeu.planetes;
  const compagnies: Record<string, { nom: string }> = textes.jeu.compagnies;

  const bourse = $derived(vue.bourse ?? null);
  const listees = $derived(bourse ? Object.keys(bourse.indices) : []);
  let choisie = $state('');
  const planete = $derived(listees.includes(choisie) ? choisie : listees.includes(jeu.planete) ? jeu.planete : (listees[0] ?? ''));
  const lignes = $derived(bourse?.cours.filter((c) => c.planete === planete) ?? []);
  /** Le nombre d'actions de chaque ordre, par compagnie. */
  let quantites = $state<Record<string, number>>({});

  function signe(pct: number): string {
    return `${pct >= 0 ? '+' : ''}${nombre(pct, 2)} %`;
  }
  function position(compagnie: string) {
    return vue.etat.portefeuille[`${planete}:${compagnie}`] ?? null;
  }
  function quantite(compagnie: string): number {
    return Math.max(1, Math.floor(quantites[compagnie] ?? 10));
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
            <td class="nb">{nombre(c.prix, 2)} TX</td>
            <td class="nb" class:hausse={c.variation_pct >= 0} class:baisse={c.variation_pct < 0}>{signe(c.variation_pct)}</td>
            <td class="nb">{p ? nombre(p.nombre) : '—'}</td>
            <td class="nb">
              {#if p}
                {nombre(valeur)} TX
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
              <button class="btn sm" disabled={jeu.occupe || vue.etat.tx < c.prix * quantite(c.compagnie)} onclick={() => ordre(true, c.compagnie)}>{t.acheter}</button>
              <button class="btn sm" disabled={jeu.occupe || !p || p.nombre < quantite(c.compagnie)} onclick={() => ordre(false, c.compagnie)}>{t.vendre}</button>
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
    <p class="note">{t.note}</p>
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
  .note {
    margin-top: 10px;
    font-size: 12px;
    opacity: 0.75;
  }
</style>
