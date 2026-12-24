<script lang="ts">
  // D1829 : l'opération de la semaine, premier onglet de l'EDG : le rendez-vous commun aux ligues. Deux cartes : le Superviseur
  // que ma planète attaque, celui qu'elle défend, sur la vraie carte, avec la jauge de l'objectif et ceux qui se battent. Un
  // Support voit d'abord ce qu'il défend. Puis mes trois étoiles, les derniers combats, les semaines passées.
  import { onMount } from 'svelte';
  import { jeu } from '../../lib/base.svelte';
  import { nomFlotte } from '../../lib/flottes';
  import { nombre, rebours, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { menaces } from '../../lib/menaces.svelte';
  import { monnaie } from '../../lib/monnaie.svelte';
  import { flottesSurPlace, lireOperation, nomOperation, operation, voirCible } from '../../lib/operation.svelte';
  import { nomStructure } from '../../lib/villes';
  import textes from '../../textes/fr.json';
  import type { ColonOperation } from '../../types/ColonOperation';
  import type { Geste } from '../../types/Geste';
  import type { GesteOperation } from '../../types/GesteOperation';
  import type { VueBase } from '../../types/VueBase';
  import type { VueOperation } from '../../types/VueOperation';
  import CarteCible from './CarteCible.svelte';
  import EtoilesMontage from './EtoilesMontage.svelte';
  import { echeance } from './institutions';
  import Panne from './Panne.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.operation;
  const planetes: Record<string, string> = textes.jeu.planetes;
  const regles = $derived(jeu.catalogue!.operation);
  const page = $derived(operation.page);

  let ici = $state(Date.now() / 1000);
  const maintenant = $derived(ici + operation.retard);
  onMount(() => {
    void lireOperation();
    const tic = setInterval(() => (ici = Date.now() / 1000), 1000);
    return () => clearInterval(tic);
  });

  const TEINTES: Record<string, string> = { teide: '#43d1ff', aliare: '#e0803a', celean: '#b8ccff' };
  const teinte = (p: string) => TEINTES[p] ?? '#8fb0d3';
  const nomPlanete = (p: string) => planetes[p] ?? p;

  const cartes = $derived(page === null ? [] : vue.etat.ligue === 'support' ? [page.defense, page.attaque] : [page.attaque, page.defense]);
  const attaquee = (o: VueOperation) => o.attaquante === page!.planete;
  const part = (o: VueOperation) => (o.reussie ? 1 : Math.min(1, o.degats / o.objectif));
  /** Un chiffre avec une décimale tant qu'il est petit : une première attaque se voit. */
  const court = (n: number) => nombre(n, n < 10 && Math.abs(n - Math.round(n)) > 0.05 ? 1 : 0);

  /** Les attaques en route vers mon Superviseur, la plus proche d'abord. */
  const enApproche = $derived(
    page === null ? [] : menaces.liste.filter((m) => m.structure === page.defense.cible && !m.charge && m.arrivee > maintenant).sort((a, b) => a.arrivee - b.arrivee),
  );

  const paliers = $derived(regles.etoiles.paliers);
  const manque = $derived(page === null || page.etoiles >= 3 ? 0 : paliers[page.etoiles] - page.points);
  /** La jauge des étoiles : chaque palier en prend un tiers. */
  const avance = $derived.by(() => {
    if (page === null) return 0;
    if (page.etoiles >= 3) return 1;
    const bas = page.etoiles === 0 ? 0 : paliers[page.etoiles - 1];
    return (page.etoiles + (page.points - bas) / (paliers[page.etoiles] - bas)) / 3;
  });
  const VALEURS: [Geste, number, string][] = $derived([
    ['degat', regles.points.degat, 'M12 2v5 M12 17v5 M2 12h5 M17 12h5 M12 9.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 1 0 0-5'],
    ['ote', regles.points.ote * 100, 'M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z'],
    ['repare', regles.points.repare * 100, 'M14 4a4 4 0 0 0-3.8 5.2L4 15.4V20h4.6l6.2-6.2A4 4 0 0 0 20 10l-2.5 2.5-3-3L17 7a4 4 0 0 0-3-3z'],
    ['contremesure', regles.points.contremesure, 'M12 2c2 2 3 5 3 9v6H9v-6c0-4 1-7 3-9z M9 14l-3 4v3l3-2 M15 14l3 4v3l-3-2'],
  ]);

  const fil = $derived(
    page === null
      ? []
      : [page.attaque, page.defense]
          .flatMap((o) => o.gestes.map((g) => ({ g, o })))
          .sort((a, b) => b.g.instant - a.g.instant)
          .slice(0, 8),
  );
  function dire(g: GesteOperation, o: VueOperation): string {
    const cle = g.geste === 'contremesure' && g.valeur < 1.5 ? 'contremesure_une' : g.geste;
    return remplir(t.fait[cle], { qui: g.nom ?? t.disparu, contre: g.contre ?? t.disparu, n: court(g.valeur), cible: nomStructure(o.cible) });
  }
</script>

{#snippet camp(titre: string, liste: ColonOperation[], total: number, planete: string)}
  <div class="camp" style:--c={teinte(planete)}>
    <h5>{titre}</h5>
    <ul>
      {#each liste.slice(0, 4) as c (c.nom)}
        <li class:moi={c.moi}><span>{c.moi ? t.toi : c.nom}</span><b>{nombre(c.points)}</b></li>
      {:else}
        <li class="rien">{t.personne}</li>
      {/each}
      {#if total > 4}<li class="rien">{remplir(t.autres, { n: total - 4 })}</li>{/if}
    </ul>
  </div>
{/snippet}

{#if page === null && operation.erreur}
  <Panne texte={t.erreur} relire={lireOperation} />
{:else if page === null}
  <p class="vide">{t.charge}</p>
{:else}
  <div class="operation">
    <div class="cartes">
      {#each cartes as o (o.attaquante)}
        {@const mienne = attaquee(o)}
        <article style:--c={teinte(o.attaquante)} class:reussie={o.reussie}>
          <div class="vue">
            <CarteCible {vue} planete={o.visee} point={o.point} teinte={teinte(o.attaquante)} />
            <header>
              <p>{mienne ? remplir(t.attaque, { planete: nomPlanete(o.attaquante), visee: nomPlanete(o.visee) }) : remplir(t.defense, { planete: nomPlanete(o.visee), attaquante: nomPlanete(o.attaquante) })}</p>
              <h3>{nomOperation(page.semaine, o.attaquante)}</h3>
            </header>
            <p class="cible"><b>{nomStructure(o.cible)}</b> {remplir(t.etat, { pct: nombre(o.etat_pct) })}</p>
          </div>
          <div class="objectif">
            <p>
              <strong>{court(Math.min(o.degats, o.objectif))}</strong>
              <span>{o.reussie ? t.gagnee : remplir(t.ote, { n: nombre(o.objectif) })}</span>
              <em>{remplir(t.reste, { temps: echeance(page.cloture - maintenant) })}</em>
            </p>
            <div class="jauge" role="progressbar" aria-valuemin="0" aria-valuemax={Math.round(o.objectif)} aria-valuenow={Math.round(o.degats)}><i style:width="{part(o) * 100}%"></i></div>
          </div>
          <div class="camps">
            {@render camp(t.attaquants, o.attaquants, o.colons[0], o.attaquante)}
            {@render camp(t.defenseurs, o.defenseurs, o.colons[1], o.visee)}
          </div>
          <footer>
            {#if mienne}
              {#if o.en_route > 0}<p class="note">{o.en_route === 1 ? t.en_route_une : remplir(t.en_route, { n: o.en_route })}</p>{/if}
              {#each flottesSurPlace(vue, o) as n (n)}
                <button class="btn plein rouge" onclick={() => voirCible(o, page.planete, n)}>{remplir(t.frapper, { nom: nomFlotte(vue, n) })}</button>
              {:else}
                <button class="btn" onclick={() => voirCible(o, page.planete)}>{t.voir}</button>
              {/each}
            {:else}
              {#each enApproche.slice(0, 2) as m (m.id)}
                <p class="note alerte">{remplir(t.menace, { nom: m.pillard, temps: rebours(Math.max(0, m.arrivee - maintenant)) })}</p>
              {/each}
              <button class="btn" class:plein={enApproche.length > 0} onclick={() => voirCible(o, page.planete)}>{t.defendre}</button>
            {/if}
          </footer>
        </article>
      {/each}
    </div>

    <section class="moi">
      <div class="etoiles">
        <h4>{t.tes_etoiles}</h4>
        <p class="total"><EtoilesMontage n={page.etoiles} taille={34} /> <span>{remplir(t.points, { n: nombre(page.points) })}</span></p>
        <div class="paliers">
          <div class="jauge"><i style:width="{avance * 100}%"></i></div>
          <ol>
            {#each paliers as p, i (i)}
              <li class:gagnee={page.etoiles > i}><span>{nombre(p)}</span><b>{nombre(regles.etoiles.tx[i])} {monnaie.sigle}</b></li>
            {/each}
          </ol>
        </div>
        <p class="note">{page.etoiles >= 3 ? t.toutes : remplir(t.prochaine, { n: nombre(Math.ceil(manque)) })}</p>
      </div>
      <div class="compte">
        <h4>{t.compte}</h4>
        <ul>
          {#each VALEURS as [geste, points, trace] (geste)}
            <li><Icone {trace} taille={18} /><span>{t.gestes[geste]}</span><b>{remplir(t.vaut, { n: nombre(points) })}</b></li>
          {/each}
        </ul>
        <p class="note">{remplir(t.tresor, { tx: `${nombre(regles.tresor.tx)} ${monnaie.sigle}` })}</p>
      </div>
    </section>

    <div class="bas">
      <section>
        <h4>{t.fil}</h4>
        <ul class="recit">
          {#each fil as { g, o } (`${o.attaquante}${g.instant}${g.nom}${g.geste}${g.valeur}`)}
            <li style:--c={teinte(g.attaque ? o.attaquante : o.visee)}><span>{dire(g, o)}</span><small>{remplir(t.il_y_a, { temps: echeance(maintenant - g.instant) })}</small></li>
          {:else}
            <li class="rien">{t.fil_vide}</li>
          {/each}
        </ul>
      </section>
      {#if page.passees.length > 0}
        <section>
          <h4>{t.passees}</h4>
          <ul class="recit">
            {#each page.passees as p (`${p.semaine}${p.attaquante}`)}
              <li style:--c={teinte(p.reussie ? p.attaquante : p.visee)} class:perdue={(p.reussie ? p.attaquante : p.visee) !== page.planete}>
                <span><b>{nomOperation(p.semaine, p.attaquante)}</b> {remplir(p.reussie ? t.passee_reussie : t.passee_tenue, { planete: nomPlanete(p.attaquante), visee: nomPlanete(p.visee), cible: nomStructure(p.cible) })}</span>
                <small>{remplir(t.score, { n: court(Math.min(p.degats, p.objectif)), objectif: nombre(p.objectif) })}</small>
              </li>
            {/each}
          </ul>
        </section>
      {/if}
    </div>
  </div>
{/if}

<style>
  .vide {
    color: #8fb0d3;
  }
  .operation {
    display: flex;
    flex-direction: column;
    gap: 28px;
    padding: 0 14px 24px 18px;
  }
  :global(.etroit) .operation {
    padding: 0 12px 20px;
  }
  h4 {
    margin: 0 0 12px;
    font: 700 22px/1.1 var(--titre);
    color: #fff;
  }
  ul,
  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .note {
    margin: 0;
    font: 14px/1.45 var(--corps);
    color: #a9c3de;
  }

  .cartes {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 18px;
  }
  article {
    display: flex;
    flex-direction: column;
    border: 1px solid color-mix(in srgb, var(--c) 45%, transparent);
    background: rgba(5, 12, 24, 0.86);
  }
  .vue {
    position: relative;
    height: 250px;
    overflow: hidden;
  }
  .vue::after {
    content: '';
    position: absolute;
    inset: 0;
    background: linear-gradient(180deg, rgba(3, 8, 17, 0.82) 0, rgba(3, 8, 17, 0.1) 44%, rgba(3, 8, 17, 0.1) 62%, rgba(5, 12, 24, 0.94) 100%);
    pointer-events: none;
  }
  .vue header,
  .cible {
    position: absolute;
    z-index: 1;
    left: 18px;
    margin: 0;
    text-shadow: 0 1px 6px #000;
  }
  .vue header {
    top: 14px;
  }
  .vue header p {
    margin: 0;
    font: 600 14px var(--corps);
    color: #d9e6f5;
  }
  h3 {
    margin: 2px 0 0;
    font: 700 32px/1.05 var(--titre);
    color: #fff;
  }
  .cible {
    bottom: 10px;
    font: 15px var(--corps);
    color: #d9e6f5;
  }
  .cible b {
    font-weight: 700;
    color: #fff;
  }

  .objectif {
    padding: 6px 18px 0;
  }
  .objectif p {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 2px 10px;
    margin: 0 0 8px;
    font: 14px var(--corps);
    color: #c9dbef;
  }
  .objectif strong {
    font: 700 40px/1 var(--titre);
    color: #fff;
    font-variant-numeric: tabular-nums;
  }
  .objectif em {
    margin-left: auto;
    font-style: normal;
    color: #8fb0d3;
  }
  .jauge {
    height: 10px;
    background: rgba(120, 190, 255, 0.14);
    overflow: hidden;
  }
  .jauge i {
    display: block;
    height: 100%;
    background: var(--c, #ffcf5a);
    transition: width 0.6s cubic-bezier(0.2, 0.8, 0.2, 1);
  }
  .reussie .objectif span {
    font-weight: 700;
    color: var(--c);
  }

  .camps {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 18px;
    flex: 1;
    padding: 16px 18px 0;
  }
  h5 {
    margin: 0 0 6px;
    font: 700 15px var(--titre);
    color: var(--c);
  }
  .camp li {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    padding: 3px 0;
    font: 14px var(--corps);
    color: #c9dbef;
  }
  .camp li span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .camp li b {
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    color: #fff;
  }
  .camp .moi span {
    font-weight: 700;
    color: #fff;
  }
  li.rien {
    color: #8fb0d3;
  }
  footer {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px 14px;
    padding: 14px 18px 16px;
  }
  footer .note {
    flex: 1 1 180px;
  }
  footer .btn:only-child {
    flex: 1;
  }
  .alerte {
    font-weight: 600;
    color: #ff9a9a;
  }

  .moi {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 18px 36px;
  }
  .total {
    display: flex;
    align-items: center;
    gap: 14px;
    margin: 0 0 12px;
    font: 600 20px var(--titre);
    color: #e8f3ff;
  }
  .paliers {
    margin-bottom: 10px;
  }
  .paliers ol {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
  }
  .paliers li {
    display: flex;
    flex-direction: column;
    padding: 6px 8px 0 0;
    border-right: 1px solid rgba(255, 207, 90, 0.4);
    text-align: right;
    font: 13px var(--corps);
    color: #8fb0d3;
  }
  .paliers b {
    font: 700 16px var(--titre);
    color: #c9dbef;
  }
  .paliers .gagnee b {
    color: #ffcf5a;
  }
  .compte li {
    display: grid;
    grid-template-columns: 20px minmax(0, 1fr) auto;
    align-items: center;
    gap: 10px;
    padding: 7px 0;
    border-bottom: 1px solid rgba(120, 190, 255, 0.12);
    font: 14.5px/1.35 var(--corps);
    color: #c9dbef;
  }
  .compte li b {
    font: 700 16px var(--titre);
    color: #fff;
    white-space: nowrap;
  }
  .compte .note {
    margin-top: 10px;
  }

  .bas {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 340px), 1fr));
    gap: 24px 36px;
  }
  .recit li {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 14px;
    padding: 7px 0 7px 14px;
    background: radial-gradient(circle at 4px 17px, var(--c, transparent) 0 3.5px, transparent 4px);
    border-bottom: 1px solid rgba(120, 190, 255, 0.1);
    font: 14.5px/1.4 var(--corps);
    color: #d9e6f5;
  }
  .recit li b {
    color: #fff;
  }
  .recit li.rien {
    padding-left: 0;
    color: #8fb0d3;
  }
  .recit small {
    flex: none;
    font-size: 13px;
    color: #8fb0d3;
  }
  .perdue span {
    color: #a9c3de;
  }

  :global(.etroit) :is(.cartes, .moi) {
    grid-template-columns: minmax(0, 1fr);
  }
  :global(.etroit) .vue {
    height: 200px;
  }
  :global(.etroit) h3 {
    font-size: 26px;
  }
  :global(.etroit) footer .btn {
    flex: 1;
    min-height: 44px;
  }
  @media (max-width: 1100px) {
    h3 {
      font-size: 26px;
    }
    .objectif em {
      margin-left: 0;
      flex-basis: 100%;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .jauge i {
      transition: none;
    }
  }
</style>
