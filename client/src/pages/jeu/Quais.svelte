<script lang="ts">
  // D2030 (Preda, 29/12) : le Quai s'organise comme les autres bâtiments : une rangée par quai ouvert, le suivant et le niveau
  // qui l'ouvre ; la sous-page d'un quai (`seule`) dit tout ce que portent ses cargos.
  import { objetCompte } from '../../lib/base.svelte';
  import { enseigneDe } from '../../lib/enseignes';
  import { rebours, remplir } from '../../lib/format';
  import { niveauQuaiSuivant, quaisDe } from '../../lib/quais';
  import textes from '../../textes/fr.json';
  import type { Commande } from '../../types/Commande';
  import type { VueBase } from '../../types/VueBase';
  import Panneau from './circuit/Panneau.svelte';

  let { vue, seule = null, toutes = false, ouvrir = () => {} }: { vue: VueBase; seule?: number | null; toutes?: boolean; ouvrir?: (o: string) => void } = $props();

  const t = textes.jeu.quais;
  const tl = textes.jeu.resume_lignes;
  const compagnies: Record<string, { nom: string }> = textes.jeu.compagnies;

  const quais = $derived(quaisDe(vue));
  const suivant = $derived(niveauQuaiSuivant(vue));
  const nom = (c: Commande) => compagnies[c.compagnie]?.nom ?? c.compagnie;
  const reste = (c: Commande) => rebours(Math.max(0, c.arrivee - vue.maintenant));
  const part = (c: Commande) => Math.min(100, Math.max(0, ((vue.maintenant - c.depart) / Math.max(1, c.arrivee - c.depart)) * 100));
  const articles = (c: Commande) => (c.compagnie === 'repair' ? [] : c.lignes.length > 0 ? c.lignes : [c]).map((l) => objetCompte(l.objet, l.quantite));
</script>

{#snippet cargo(c: Commande)}
  {@const e = enseigneDe(c.compagnie)}
  <li>
    <span class="sigle" style:background={e.fond} style:color={e.encre}>{e.sigle}</span>
    <div class="charge">
      <b>{c.compagnie === 'repair' ? textes.jeu.tutoriel.cargo_repair : `${nom(c)} · ${c.achat ? t.achat : t.vente}`}</b>
      {#if articles(c).length > 0}<span>{articles(c).join(', ')}</span>{/if}
      <span class="fil" aria-hidden="true"><i style:width="{part(c)}%"></i></span>
    </div>
    <span class="temps">{reste(c)}</span>
  </li>
{/snippet}

{#if seule !== null}
  {@const q = quais[seule]}
  {#if q}
    <Panneau titre={remplir(t.quai, { n: q.n })} droite={remplir(t.cargos, { n: q.cargos.length, total: q.places })}>
      {#if q.cargos.length > 0}
        <ul>{#each q.cargos as c (c.depart + c.compagnie + c.objet)}{@render cargo(c)}{/each}</ul>
      {:else}<p class="vide">{t.aucun}</p>{/if}
    </Panneau>
  {/if}
{:else}
  <Panneau titre={t.titre} droite={remplir(t.cargos, { n: vue.etat.commandes.length, total: quais.reduce((s, q) => s + q.places, 0) })}>
    <div class="table">
      {#each quais as q (q.n)}
        {@const c = q.cargos[0]}
        <svelte:element this={toutes ? 'div' : 'button'} class="rangee" role={toutes ? undefined : 'button'} onclick={() => (toutes ? undefined : ouvrir(`ligne_${q.n - 1}`))}>
          <span class="nom">{remplir(t.quai, { n: q.n })}</span>
          <span class="quoi">
            {#if c}
              <b>{c.compagnie === 'repair' ? textes.jeu.tutoriel.cargo_repair : nom(c)}</b>
              <small>{reste(c)}{#if q.cargos.length > 1}&nbsp;· {remplir(t.et_autres, { n: q.cargos.length - 1 })}{/if}</small>
            {:else}<b>{t.aucun}</b>{/if}
          </span>
          <span class="nombre">{remplir(t.cargos, { n: q.cargos.length, total: q.places })}</span>
          <span class="badge" class:vert={c}>{c ? t.livraison : t.attente}</span>
          {#if !toutes}<span class="ouvrir">{tl.ouvrir}</span>{/if}
        </svelte:element>
      {/each}
      {#if suivant !== null}
        <div class="rangee verrou">
          <span class="nom">{remplir(t.quai, { n: quais.length + 1 })}</span>
          <span class="quoi"><b>{tl.verrouillee}</b><small>{remplir(tl.debloquee, { n: suivant })}</small></span>
        </div>
      {/if}
    </div>
  </Panneau>
{/if}

<style>
  /* Les mêmes rangées que le résumé des lignes (ResumeLignes.svelte). */
  .table {
    display: flex;
    flex-direction: column;
    gap: 6px;
    max-width: 760px;
  }
  .rangee {
    display: grid;
    grid-template-columns: 80px minmax(0, 1fr) 100px 130px 80px;
    align-items: center;
    gap: 12px;
    padding: 10px 14px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(4, 10, 22, 0.6);
    color: #e8f3ff;
    text-align: left;
  }
  button.rangee {
    cursor: pointer;
  }
  button.rangee:hover {
    border-color: #43d1ff;
  }
  .verrou {
    opacity: 0.6;
  }
  .nom {
    font: 700 12px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
  }
  .quoi {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .quoi b {
    font-weight: 600;
    font-size: 14px;
  }
  .quoi small {
    font-size: 12px;
    color: #8fa6c2;
  }
  .nombre {
    font: 12px var(--mono);
    color: #8fb0d3;
    text-align: right;
  }
  .badge {
    justify-self: start;
    padding: 3px 8px;
    border: 1px solid rgba(120, 190, 255, 0.25);
    font: 600 max(11px, var(--texte-min, 0px)) var(--titre);
    letter-spacing: 1.2px;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  .badge.vert {
    border-color: rgba(95, 224, 160, 0.5);
    color: #5fe0a0;
  }
  .ouvrir {
    padding: 5px 0;
    border: 1px solid rgba(67, 209, 255, 0.45);
    font: 600 12px var(--titre);
    letter-spacing: 1px;
    text-transform: uppercase;
    color: #43d1ff;
    text-align: center;
  }
  .rangee:hover .ouvrir {
    background: rgba(67, 209, 255, 0.14);
  }
  ul {
    display: flex;
    flex-direction: column;
    gap: 6px;
    max-width: 760px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 14px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(4, 10, 22, 0.6);
    color: #e8f3ff;
  }
  .sigle {
    flex: none;
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    font: 800 13px var(--titre);
  }
  .charge {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
    font-size: 14px;
  }
  .charge > span:not(.fil) {
    font-size: 13px;
    color: #b9c9dc;
  }
  .fil {
    height: 3px;
    background: rgba(120, 190, 255, 0.16);
  }
  .fil i {
    display: block;
    height: 100%;
    background: #3fd6c8;
  }
  .temps {
    font: 13px var(--mono);
    color: #9fdcff;
    white-space: nowrap;
  }
  .vide {
    margin: 0;
    color: #8fa6c2;
  }
  :global(.fd.etroit) .rangee {
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 8px 12px;
  }
  :global(.fd.etroit) .rangee .quoi {
    grid-row: 2;
    grid-column: 1 / -1;
  }
  :global(.fd.etroit) .rangee .badge {
    grid-row: 1;
    grid-column: 2;
    justify-self: end;
  }
  :global(.fd.etroit) .rangee .nombre {
    align-self: center;
    text-align: left;
  }
  :global(.fd.etroit) .ouvrir {
    padding: 12px 16px;
  }
</style>
