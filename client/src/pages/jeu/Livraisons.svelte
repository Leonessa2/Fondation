<script lang="ts">
  // D966 (Jonathan, 14/12) : toutes les commandes en cours de livraison, discrètement, en bas à droite de l'écran : les
  // cargos des achats, des ventes, de Repair, de LePlein, du Comptoir. Replié, une ligne ; un clic déplie la liste.
  import { nomObjet } from '../../lib/base.svelte';
  import { enseigneDe } from '../../lib/enseignes';
  import { rebours, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();
  const t = textes.jeu.tutoriel;
  const tv = textes.jeu.ventes;
  const tl = textes.jeu.livraisons;
  const compagnies: Record<string, { nom: string }> = textes.jeu.compagnies;

  let ouvert = $state(false);
  const cargos = $derived([...vue.etat.commandes].sort((a, b) => a.arrivee - b.arrivee));
  const prochaine = $derived(cargos[0]);

  function quoi(c: (typeof cargos)[number]): string {
    if (c.compagnie === 'repair') return t.cargo_repair;
    return remplir(t.cargo, {
      compagnie: compagnies[c.compagnie]?.nom ?? c.compagnie,
      objet: c.lignes.length > 1 ? remplir(c.achat ? tv.cargo_panier : tv.cargo_lot, { n: c.lignes.length }) : nomObjet(c.objet),
    });
  }
  function reste(c: (typeof cargos)[number]): string {
    return c.scripte ? t.en_cours : rebours(Math.max(0, c.arrivee - vue.maintenant));
  }
</script>

{#if prochaine}
  <section class="livraisons" class:ouvert aria-label={tl.titre}>
    <button class="tete" aria-expanded={ouvert} onclick={() => (ouvert = !ouvert)}>
      <span>{remplir(cargos.length === 1 ? tl.une : tl.plusieurs, { n: cargos.length })}</span>
      <span class="temps">{reste(prochaine)}</span>
    </button>
    {#if ouvert}
      <ul>
        {#each cargos as c (c.depart + c.compagnie + c.objet)}
          {@const enseigne = enseigneDe(c.compagnie)}
          <li>
            <span class="sigle" style:background={enseigne.fond} style:color={enseigne.encre}>{enseigne.sigle}</span>
            <span class="quoi">{quoi(c)}</span>
            <span class="temps">{reste(c)}</span>
          </li>
        {/each}
      </ul>
    {/if}
  </section>
{/if}

<style>
  .livraisons {
    position: absolute;
    right: 15px;
    bottom: 64px;
    z-index: 55;
    width: 268px;
    background: rgba(4, 10, 22, 0.72);
    border: 1px solid rgba(120, 190, 255, 0.18);
    color: #b9c9dc;
    font-size: 12px;
  }
  .tete {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    width: 100%;
    padding: 6px 10px;
    border: 0;
    background: none;
    color: inherit;
    font: 600 11px var(--titre);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    text-align: left;
    cursor: pointer;
  }
  .temps {
    font: 12px var(--mono);
    color: #9fdcff;
    white-space: nowrap;
  }
  ul {
    display: grid;
    gap: 4px;
    max-height: 220px;
    margin: 0;
    padding: 0 10px 8px;
    overflow-y: auto;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .sigle {
    flex: none;
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    font: 800 9px var(--titre);
  }
  .quoi {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
