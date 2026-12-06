<script lang="ts">
  // CoyoTech (BIBLE §9.2 et §11.1, D648) : au-dessus de son catalogue, on lance les drones achetés.
  // Le drone d'espionnage rapporte les défenses d'un autre colon (il peut être repéré) ; le drone
  // d'exploration trouve le gisement inconnu le plus proche de la base.
  import { onMount } from 'svelte';
  import { api } from '../../lib/api';
  import { agir, demander, enStock, jeu, nomObjet } from '../../lib/base.svelte';
  import { duree, nombre, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.coyotech;
  const generations: string[] = textes.jeu.generations;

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

  const espions = $derived(enStock('drone_espion'));
  const explos = $derived(enStock('drone_explo'));
  const rapports = $derived([...vue.etat.espionnages].reverse());

  /** « 2 × Gen I, 1 × d'origine » : les tourelles par génération. */
  function tourelles(liste: number[]): string {
    if (liste.length === 0) return t.aucune_tourelle;
    const parGen = new Map<number, number>();
    for (const g of liste) parGen.set(g, (parGen.get(g) ?? 0) + 1);
    return [...parGen.entries()]
      .sort((a, b) => b[0] - a[0])
      .map(([g, n]) => `${n} × ${generations[g] ?? g}`)
      .join(', ');
  }
</script>

<section class="coyotech">
  <h2>{t.titre}</h2>
  <div class="lancers">
    <div class="lancer">
      <h3>{nomObjet('drone_espion')} <span class="stock">{remplir(t.en_stock, { n: nombre(espions) })}</span></h3>
      <p>{t.espion_texte}</p>
      {#if colons === null}
        <p class="note" role="status">{t.charge}</p>
      {:else if colons.length === 0}
        <p class="note">{t.personne}</p>
      {:else}
        <div class="ligne">
          <select bind:value={choisi} aria-label={t.cible}>
            {#each colons as nom (nom)}<option value={nom}>{nom}</option>{/each}
          </select>
          <button
            class="cta"
            disabled={jeu.occupe || espions < 1 || choisi === ''}
            onclick={() => void demander(() => api.espionner({ base: choisi }), remplir(t.espion_fait, { colon: choisi }))}
          >
            {t.espionner}
          </button>
        </div>
      {/if}
    </div>
    <div class="lancer">
      <h3>{nomObjet('drone_explo')} <span class="stock">{remplir(t.en_stock, { n: nombre(explos) })}</span></h3>
      <p>{t.explo_texte}</p>
      <div class="ligne">
        <button
          class="cta"
          disabled={jeu.occupe || explos < 1}
          onclick={() => void agir({ type: 'lancer_drone_exploration' }, t.explo_fait)}
        >
          {t.explorer}
        </button>
      </div>
    </div>
  </div>
  {#if espions < 1 && explos < 1}
    <p class="note">{t.sans_drone}</p>
  {/if}

  {#if rapports.length > 0}
    <h2>{t.rapports}</h2>
    <ul class="rapports">
      {#each rapports as r (r.instant + r.cible)}
        <li>
          <header>
            <b>{r.cible}</b>
            <span>{remplir(t.il_y_a, { temps: duree(Math.max(0, vue.maintenant - r.instant)) })}</span>
            {#if r.repere}<span class="repere">{t.repere}</span>{/if}
          </header>
          <dl>
            <dt>{t.tourelles}</dt>
            <dd>{tourelles(r.tourelles)}</dd>
            <dt>{t.gardes}</dt>
            <dd>{r.gardes}</dd>
            <dt>{t.bouclier}</dt>
            <dd>{r.bouclier ? t.oui : t.non}</dd>
            <dt>{t.flottes}</dt>
            <dd>{r.flottes}</dd>
            <dt>{t.puissance}</dt>
            <dd>{remplir(t.environ, { n: nombre(r.puissance) })}</dd>
          </dl>
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  .coyotech {
    display: grid;
    gap: 12px;
    padding: 18px 18px 4px;
  }
  h2 {
    margin: 6px 0 0;
    color: var(--vif);
    font: 700 18px/1.2 Rajdhani, sans-serif;
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }
  .lancers {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
    gap: 12px;
  }
  .lancer,
  .rapports li {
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
    font: 700 16px/1.2 Rajdhani, sans-serif;
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }
  .stock {
    margin-left: 6px;
    color: var(--vif);
    font-weight: 600;
    text-transform: none;
  }
  .lancer p,
  .note {
    margin: 0;
    color: #c9d8ea;
    font-size: 13px;
  }
  .ligne {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
  }
  select {
    min-width: 200px;
    padding: 6px 8px;
    background: rgba(6, 13, 26, 0.85);
    border: 1px solid rgba(120, 190, 255, 0.35);
    color: #f2f6fb;
    font: inherit;
  }
  .cta {
    padding: 7px 14px;
    background: var(--vif);
    border: 0;
    color: #0c0618;
    font: 700 13px/1 Rajdhani, sans-serif;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    cursor: pointer;
  }
  .cta:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
  .rapports {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
    gap: 10px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .rapports header {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 4px 10px;
    color: #8fb0d3;
    font-size: 12px;
  }
  .rapports header b {
    color: #e8f3ff;
    font: 700 15px/1.2 Rajdhani, sans-serif;
  }
  .repere {
    color: #ff9a6b;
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
</style>
