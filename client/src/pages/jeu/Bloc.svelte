<script lang="ts">
  // Une partie d'une page de bâtiment (D550) : un cadre à sa couleur, un titre, son contenu. Chaque
  // partie a sa couleur pour qu'on la reconnaisse d'un coup d'œil (État, Fonctionnement, Stockage…).
  // Repliable : le titre ouvre et ferme la partie, comme un menu.
  import type { Snippet } from 'svelte';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';

  let {
    titre,
    couleur,
    trace,
    repliable = false,
    ouvert = true,
    extra,
    children,
  }: {
    titre: string;
    couleur: string;
    trace?: string;
    repliable?: boolean;
    /** Repliable : ouvert au départ ? */
    ouvert?: boolean;
    /** À droite du titre : un compte, un chiffre. */
    extra?: Snippet;
    children: Snippet;
  } = $props();
</script>

{#snippet tete()}
  {#if trace}<Icone {trace} couleur={couleur} taille={16} />{:else}<span class="marque"></span>{/if}
  <h3>{titre}</h3>
  {#if extra}<span class="extra">{@render extra()}</span>{/if}
{/snippet}

{#if repliable}
  <details class="bloc" style:--c={couleur} open={ouvert}>
    <summary class="tete">
      {@render tete()}
      <span class="chevron"><Icone trace={SIGNES.bas} taille={14} /></span>
    </summary>
    <div class="corps">{@render children()}</div>
  </details>
{:else}
  <section class="bloc" style:--c={couleur}>
    <header class="tete">{@render tete()}</header>
    <div class="corps">{@render children()}</div>
  </section>
{/if}

<style>
  .bloc {
    border: 1px solid color-mix(in srgb, var(--c) 22%, transparent);
    border-left: 3px solid var(--c);
    background: rgba(4, 10, 22, 0.55);
  }
  .tete {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 34px;
    padding: 6px 12px;
    background: linear-gradient(90deg, color-mix(in srgb, var(--c) 16%, transparent), transparent 75%);
    border-bottom: 1px solid color-mix(in srgb, var(--c) 18%, transparent);
    list-style: none;
  }
  summary.tete {
    cursor: pointer;
  }
  summary.tete::-webkit-details-marker {
    display: none;
  }
  details:not([open]) .tete {
    border-bottom: 0;
  }
  .marque {
    flex: none;
    width: 8px;
    height: 8px;
    background: var(--c);
    box-shadow: 0 0 8px var(--c);
  }
  h3 {
    margin: 0;
    font: 700 12px var(--titre);
    letter-spacing: 3px;
    color: var(--c);
    text-transform: uppercase;
  }
  .extra {
    margin-left: auto;
    font: 12px var(--mono);
    color: #c9dbef;
  }
  .chevron {
    display: grid;
    margin-left: auto;
    color: var(--c);
    transition: rotate 0.15s;
  }
  .extra + .chevron {
    margin-left: 10px;
  }
  details[open] .chevron {
    rotate: 180deg;
  }
  .corps {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 12px;
  }
</style>
