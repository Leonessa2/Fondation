<script lang="ts">
  // D1802 à D1804 : raider une colonie d'une autre planète, dans sa fiche. Tout colon y envoie une flotte tout droit ; un
  // Raider choisit aussi la route discrète, qui contourne les Superviseurs, et tire une salve de son Lance-missiles sur le
  // bouclier ou sur les flottes en renfort que sa flotte voit de là-bas.
  import { untrack } from 'svelte';
  import { api } from '../../lib/api';
  import { demander, jeu } from '../../lib/base.svelte';
  import { nomFlotte } from '../../lib/flottes';
  import { nombre, rebours, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { CibleFrappe } from '../../types/CibleFrappe';
  import type { Colonie } from '../../types/Colonie';
  import type { RouteRaid } from '../../types/RouteRaid';
  import type { RoutesRaid } from '../../types/RoutesRaid';
  import type { VueBase } from '../../types/VueBase';

  let {
    vue,
    colonie,
    flottes,
    instant,
    dureeDroite,
  }: { vue: VueBase; colonie: Colonie; flottes: number[]; instant: number; dureeDroite: (numero: number) => string } = $props();

  const t = textes.jeu.raid;
  const raider = $derived(vue.etat.ligue === 'raider');
  const cle = $derived(raider ? `${colonie.nom}|${flottes.join(',')}` : '');
  let routes = $state<Record<number, RoutesRaid>>({});
  $effect(() => {
    if (!cle) return;
    const demandee = cle;
    // Une demande par colonie et par flotte : la liste des flottes, elle, est refaite à chaque seconde.
    untrack(() => {
      routes = {};
      for (const flotte of flottes)
        void api
          .routesRaid({ flotte, base: colonie.nom })
          .then((r) => {
            if (demandee === cle) routes[flotte] = r;
          })
          // Sans réponse, il reste le départ tout droit.
          .catch(() => {});
    });
  });
  const partir = (flotte: number, discrete: boolean) =>
    void demander(() => api.raid({ flotte, base: colonie.nom, discrete }), remplir(t.parti, { nom: nomFlotte(vue, flotte), cible: colonie.nom }));
  const detail = (r: RouteRaid, s: number) => remplir(r.superviseurs > 0 ? t.route_vue : t.route_libre, { temps: rebours(s), pct: nombre(r.chance_pct) });

  // La salve (D1804).
  const regles = jeu.catalogue!.metiers.raider.frappe;
  const lance = $derived(raider && vue.etat.installes.includes('lance_missiles'));
  const niveau = $derived(vue.etat.batiments.lance_missiles?.niveau ?? 0);
  const enStock = $derived(
    jeu.catalogue!.flottes.combat.missiles.assaut.reduce((n, o) => n + Math.floor(vue.etat.entrepot[`lance_missiles:${o}`] ?? 0), 0),
  );
  const salve = $derived(Math.min(enStock, regles.salve + Math.floor(niveau / Math.max(1, regles.salve_tous_les))));
  const attente = $derived(vue.etat.frappe_le == null ? 0 : vue.etat.frappe_le + regles.recharge_s - instant);
  const d = $derived(colonie.defense);
  const derniere = $derived.by(() => {
    const m = vue.etat.journal.filter((x) => x.quoi.type === 'frappe_menee' && x.quoi.base === colonie.nom).at(-1);
    return m && m.quoi.type === 'frappe_menee' && m.instant === vue.etat.frappe_le ? m.quoi : null;
  });
  const frapper = (sur: CibleFrappe) =>
    void demander(async () => (await api.frapper({ base: colonie.nom, sur })).base, remplir(t.salve_partie, { cible: colonie.nom }));
</script>

{#if d}
  <p class="defense">
    <b>{t.defense}</b>
    {#if d.bouclier}<span>{remplir(t.bouclier, { pv: nombre(d.bouclier[0]), max: nombre(d.bouclier[1]) })}</span>{/if}
    {#if d.renforts > 0}<span>{remplir(d.renforts === 1 ? t.renfort : t.renforts, { n: d.renforts })}</span>{/if}
    {#if !d.bouclier && d.renforts === 0}<span>{t.sans_defense}</span>{/if}
  </p>
  {#if lance && (d.bouclier || d.renforts > 0)}
    {#if attente > 0}
      <p class="note">{remplir(t.recharge, { temps: rebours(attente) })}</p>
    {:else if salve === 0}
      <p class="note">{t.sans_missile}</p>
    {:else}
      <div class="choix">
        {#if d.bouclier && d.bouclier[0] > 0}
          <button class="btn" disabled={jeu.occupe} onclick={() => frapper('bouclier')}>{t.frapper_bouclier}<small>{remplir(t.salve_de, { n: salve })}</small></button>
        {/if}
        {#if d.renforts > 0}
          <button class="btn" disabled={jeu.occupe} onclick={() => frapper('renforts')}>{t.frapper_renforts}<small>{remplir(t.salve_de, { n: salve })}</small></button>
        {/if}
      </div>
    {/if}
  {/if}
  {#if derniere}
    <p class="note">
      {remplir(derniere.sur === 'bouclier' ? t.derniere_bouclier : t.derniere_renforts, {
        n: derniere.issue.tires,
        i: derniere.issue.interceptes,
        pv: nombre(derniere.issue.bouclier_pv),
        pct: nombre(derniere.issue.renforts_pct),
      })}
    </p>
  {/if}
{/if}
{#each flottes as f (f)}
  {@const r = routes[f]}
  {#if r}
    <div class="route">
      <span>{remplir(t.raider, { nom: nomFlotte(vue, f) })}</span>
      <div class="choix">
        <button class="btn plein rouge" disabled={jeu.occupe} onclick={() => partir(f, false)}>{t.route_directe}<small>{detail(r.directe, r.directe_s)}</small></button>
        <button class="btn plein rouge" disabled={jeu.occupe} onclick={() => partir(f, true)}>{t.route_discrete}<small>{detail(r.discrete, r.discrete_s)}</small></button>
      </div>
    </div>
  {:else}
    <button class="btn plein rouge" disabled={jeu.occupe} onclick={() => partir(f, false)}>
      {remplir(t.raider, { nom: nomFlotte(vue, f) })}{dureeDroite(f)}
    </button>
  {/if}
{/each}

<style>
  p {
    margin: 0;
  }
  .defense {
    display: flex;
    flex-wrap: wrap;
    gap: 2px 10px;
    font-size: 13px;
  }
  .defense b {
    font-weight: 600;
  }
  .note {
    color: #9fb6cf;
    font-size: 12px;
  }
  .route {
    display: grid;
    gap: 4px;
    font-size: 13px;
  }
  .choix {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(130px, 1fr));
    gap: 6px;
  }
  .choix .btn {
    display: grid;
    gap: 2px;
    justify-items: center;
    height: auto;
    min-height: 44px;
    padding: 6px 8px;
    line-height: 1.2;
    white-space: normal;
  }
  small {
    font: 400 12px var(--mono, monospace);
    letter-spacing: 0;
    text-transform: none;
    opacity: 0.85;
  }
</style>
