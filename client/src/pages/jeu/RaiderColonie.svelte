<script lang="ts">
  // D1802 à D1804 : raider une colonie d'une autre planète, dans sa fiche. Tout colon y envoie une flotte tout droit ; un
  // Raider choisit aussi la route discrète, qui contourne les Superviseurs, et tire une salve de son Lance-missiles sur le
  // bouclier ou sur les flottes en renfort que sa flotte voit de là-bas ; D1816 : de la génération qu'il choisit. D1830 : il
  // peut d'abord y envoyer un éclaireur : ce qu'il a vu reste une journée sur la fiche.
  import { untrack } from 'svelte';
  import { api } from '../../lib/api';
  import { demander, jeu, nomObjet } from '../../lib/base.svelte';
  import { nomFlotte } from '../../lib/flottes';
  import { de, duree, nombre, rebours, remplir } from '../../lib/format';
  import { gen } from '../../lib/missiles';
  import { ouvrirSalve, seRejoue, tirerEtMontrer } from '../../lib/salves';
  import textes from '../../textes/fr.json';
  import type { CibleFrappe } from '../../types/CibleFrappe';
  import type { Colonie } from '../../types/Colonie';
  import type { RouteRaid } from '../../types/RouteRaid';
  import type { RoutesRaid } from '../../types/RoutesRaid';
  import type { VueBase } from '../../types/VueBase';
  import Salve from './Salve.svelte';

  let {
    vue,
    colonie,
    flottes,
    dureeDroite,
  }: { vue: VueBase; colonie: Colonie; flottes: number[]; dureeDroite: (numero: number) => string } = $props();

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
  /** D1830 : l'éclaireur prend toujours la route discrète. */
  const observer = (flotte: number) =>
    void demander(() => api.raid({ flotte, base: colonie.nom, discrete: true, eclaireur: true }), remplir(t.eclaireur.parti, { nom: nomFlotte(vue, flotte), cible: colonie.nom }));
  const vu = $derived(vue.etat.reconnaissances?.find((r) => r.nom === colonie.nom && vue.maintenant - r.instant < jeu.catalogue!.metiers.raider.eclaireur.garde_s) ?? null);
  const exotique = $derived(jeu.catalogue!.metropole.planete.find((p) => p.id === vu?.planete)?.exotique ?? '');
  /** Un stock vu de loin : le chiffre rond du moteur, sans fausse décimale. */
  const gros = (kg: number) => (kg >= 1000 ? `${nombre(kg / 1000)} t` : `${nombre(kg)} kg`);
  const familles: Record<string, string> = textes.jeu.armes.familles;
  const tourelles = $derived(vu?.tourelles.map(([type, n]) => `${n} ${familles[type] ?? type}`).join(' · ') ?? '');
  const detail = (r: RouteRaid, s: number) => remplir(r.superviseurs > 0 ? t.route_vue : t.route_libre, { temps: rebours(s), pct: nombre(r.chance_pct) });

  // La salve (D1804).
  const d = $derived(colonie.defense);
  const derniere = $derived.by(() => {
    const m = vue.etat.journal.filter((x) => x.quoi.type === 'frappe_menee' && x.quoi.base === colonie.nom).at(-1);
    return m && m.quoi.type === 'frappe_menee' && m.instant === vue.etat.frappe_le ? m.quoi : null;
  });
  const frapper = (sur: CibleFrappe) => (generation: number) =>
    void tirerEtMontrer(() => demander(async () => (await api.frapper({ base: colonie.nom, sur, generation })).base, remplir(t.salve_partie, { cible: colonie.nom })));
  const cibles = $derived([
    ...(d?.bouclier && d.bouclier[0] > 0 ? [{ libelle: t.frapper_bouclier, tirer: frapper('bouclier') }] : []),
    ...(d && d.renforts > 0 ? [{ libelle: t.frapper_renforts, tirer: frapper('renforts') }] : []),
  ]);
</script>

{#if d}
  <p class="defense">
    <b>{t.defense}</b>
    {#if d.bouclier}<span>{remplir(t.bouclier, { pv: nombre(d.bouclier[0]), max: nombre(d.bouclier[1]) })}</span>{/if}
    {#if d.renforts > 0}<span>{remplir(d.renforts === 1 ? t.renfort : t.renforts, { n: d.renforts })}</span>{/if}
    {#if d.contremesures}<span>{t.contremesures}</span>{/if}
    {#if !d.bouclier && d.renforts === 0}<span>{t.sans_defense}</span>{/if}
  </p>
  <Salve {vue} {cibles} />
  {#if derniere}
    <p class="note">
      {remplir(derniere.sur === 'bouclier' ? t.derniere_bouclier : t.derniere_renforts, {
        n: derniere.issue.tires,
        gen: derniere.issue.generation > 0 ? ` ${gen(derniere.issue.generation)}` : '',
        i: derniere.issue.interceptes,
        pv: nombre(derniere.issue.bouclier_pv),
        pct: nombre(derniere.issue.renforts_pct),
      })}
      {#if seRejoue(derniere)}<button class="btn sm ghost" onclick={() => ouvrirSalve(vue, derniere)}>{t.salve.revoir}</button>{/if}
    </p>
  {/if}
{/if}
{#if vu}
  <section class="vu">
    <h4>{remplir(t.eclaireur.vu, { temps: duree(Math.max(60, vue.maintenant - vu.instant)) })}</h4>
    <dl>
      <div><dt>{t.eclaireur.etat}</dt><dd>{nombre(vu.etat_pct)} %</dd></div>
      <!-- Une flotte en escale voit le bouclier en direct, plus haut. -->
      {#if !d}<div><dt>{t.eclaireur.bouclier}</dt><dd>{vu.bouclier ? remplir(t.eclaireur.pv, { pv: nombre(vu.bouclier[0]) }) : t.eclaireur.aucun}</dd></div>{/if}
      <div><dt>{t.eclaireur.vehicules}</dt><dd>{vu.vehicules || t.eclaireur.aucun}</dd></div>
      <div><dt>{t.eclaireur.gardes}</dt><dd>{vu.gardes || t.eclaireur.aucun}</dd></div>
      <div class:large={!d}><dt>{t.eclaireur.tourelles}</dt><dd>{tourelles || t.eclaireur.aucune}</dd></div>
      <div class="large butin"><dt>{t.eclaireur.minerai}</dt><dd>{vu.minerai_kg > 0 ? remplir(t.eclaireur.environ, { kg: gros(vu.minerai_kg) }) : t.eclaireur.aucun}{#if vu.exotique_kg > 0}<small>{remplir(t.eclaireur.dont, { kg: gros(vu.exotique_kg), objet: de(nomObjet(exotique)) })}</small>{/if}</dd></div>
    </dl>
  </section>
{/if}
{#each flottes as f (f)}
  {@const r = routes[f]}
  {#if r}
    <div class="route">
      <span>{remplir(t.raider, { nom: nomFlotte(vue, f) })}</span>
      <div class="choix">
        <button class="btn plein rouge" disabled={jeu.occupe} onclick={() => partir(f, false)}>{t.route_directe}<small>{detail(r.directe, r.directe_s)}</small></button>
        <button class="btn plein rouge" disabled={jeu.occupe} onclick={() => partir(f, true)}>{t.route_discrete}<small>{detail(r.discrete, r.discrete_s)}</small></button>
        <button class="btn eclaireur" disabled={jeu.occupe} onclick={() => observer(f)}>{vu ? t.eclaireur.encore : t.eclaireur.bouton}<small>{detail(r.discrete, r.discrete_s)}</small></button>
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
  .note .btn {
    display: block;
    margin-top: 8px;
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
  .choix .eclaireur {
    grid-column: 1 / -1;
  }
  .vu {
    padding: 10px 12px;
    border: 1px solid rgba(67, 209, 255, 0.35);
    background: rgba(10, 26, 46, 0.7);
  }
  .vu h4 {
    margin: 0 0 6px;
    font: 600 13px var(--corps);
    color: #43d1ff;
  }
  .vu dl {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 4px 16px;
    margin: 0;
  }
  .vu div {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 8px;
    font-size: 13px;
  }
  .vu .large {
    grid-column: 1 / -1;
  }
  .vu dt {
    color: #9fb6cf;
  }
  .vu dd {
    margin: 0;
    font-weight: 600;
    text-align: right;
    color: #e8f3ff;
  }
  .butin dd {
    color: #ffcf5a;
  }
  .butin small {
    display: block;
  }
  small {
    font: 400 12px var(--mono, monospace);
    letter-spacing: 0;
    text-transform: none;
    opacity: 0.85;
  }
</style>
