<script lang="ts">
  // D1804, D1816, D1821 : la salve du Lance-missiles d'un Raider, dans la fiche de ce qu'elle vise (une colonie, une structure
  // de l'État ennemi) : sa recharge, la génération qui part, et un bouton par cible.
  import { jeu } from '../../lib/base.svelte';
  import { nombre, rebours, remplir } from '../../lib/format';
  import { aTirer, gen, silo } from '../../lib/missiles';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import ChoixMissile from './ChoixMissile.svelte';

  let {
    vue,
    cibles,
    effet,
  }: {
    vue: VueBase;
    cibles: { libelle: string; tirer: (generation: number) => void }[];
    /** Ce qu'un missile de cette génération lui ôte. */
    effet?: (generation: number) => string;
  } = $props();

  const t = textes.jeu.raid;
  const regles = jeu.catalogue!.metiers.raider.frappe;
  const lance = $derived(vue.etat.ligue === 'raider' && vue.etat.installes.includes('lance_missiles'));
  const niveau = $derived(vue.etat.batiments.lance_missiles?.niveau ?? 0);
  const charges = $derived(silo(jeu.catalogue!, vue));
  let voulue = $state<number | null>(null);
  const tir = $derived(aTirer(charges, voulue));
  const salve = $derived(Math.min(tir?.n ?? 0, regles.salve + Math.floor(niveau / Math.max(1, regles.salve_tous_les))));
  const attente = $derived(vue.etat.frappe_le == null ? 0 : vue.etat.frappe_le + regles.recharge_s - vue.maintenant);
</script>

{#if lance && cibles.length > 0}
  {#if attente > 0}
    <p class="note">{remplir(t.recharge, { temps: rebours(attente) })}</p>
  {:else if !tir}
    <p class="note">{t.sans_missile}</p>
  {:else}
    {#if effet || charges.filter((x) => x.n > 0).length > 1}<ChoixMissile {charges} choisie={tir.generation} {effet} onchoix={(g) => (voulue = g)} />{/if}
    <div class="choix">
      {#each cibles as c (c.libelle)}
        <button class="btn" disabled={jeu.occupe} onclick={() => c.tirer(tir.generation)}>{c.libelle}<small>{remplir(t.salve_de, { n: nombre(salve), gen: gen(tir.generation) })}</small></button>
      {/each}
    </div>
  {/if}
{/if}

<style>
  .note {
    margin: 0;
    color: #9fb6cf;
    font-size: 12px;
  }
  .choix {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(130px, 1fr));
    gap: 6px;
  }
  .btn {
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
