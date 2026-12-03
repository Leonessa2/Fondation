<script lang="ts">
  // Un bloc « verre » des écrans de jeu : titre en capitales, note à droite, contenu.
  import type { Snippet } from 'svelte';
  import Icone from './Icone.svelte';
  import type { Dessin } from './icones';

  let { titre, note, dessin, children }: { titre: string; note?: string; dessin?: Dessin; children: Snippet } =
    $props();
</script>

<section class="bloc">
  <header>
    <h2>
      {#if dessin}<Icone trace={dessin.trace} couleur={dessin.couleur} taille={20} />{/if}
      {titre}
    </h2>
    {#if note}<span class="note mono">{note}</span>{/if}
  </header>
  {@render children()}
</section>

<style>
  .bloc {
    display: flex;
    flex-direction: column;
    gap: 0.85rem;
    padding: 1.1rem 1.15rem 1.2rem;
    background: var(--verre);
    border: 1px solid var(--lisere);
    border-top: 2px solid var(--lisere-fort);
    backdrop-filter: blur(12px);
    -webkit-backdrop-filter: blur(12px);
    min-width: 0;
  }
  header {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 0.75rem;
    flex-wrap: wrap;
  }
  h2 {
    display: flex;
    align-items: center;
    gap: 0.55rem;
    font-size: 1rem;
    letter-spacing: 0.22em;
    text-transform: uppercase;
    color: var(--accent);
  }
  .note {
    color: var(--secondaire);
    font-size: 0.82rem;
  }
  @media (max-width: 480px) {
    .bloc {
      padding: 0.95rem 0.85rem 1rem;
    }
  }
</style>
