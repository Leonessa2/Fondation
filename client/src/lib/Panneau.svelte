<script lang="ts">
  // Panneau « verre » aux coins en équerre lumineux (charte v3).
  import type { Snippet } from 'svelte';

  let { titre, surtitre, large = false, children }: { titre?: string; surtitre?: string; large?: boolean; children: Snippet } =
    $props();
</script>

<section class="panneau" class:large>
  {#if surtitre}<p class="etiquette">{surtitre}</p>{/if}
  {#if titre}<h1>{titre}</h1>{/if}
  {@render children()}
</section>

<style>
  .panneau {
    position: relative;
    width: 100%;
    max-width: 440px;
    padding: 2rem 1.75rem;
    display: flex;
    flex-direction: column;
    gap: 1.1rem;
    background: var(--verre);
    border: 1px solid var(--lisere);
    backdrop-filter: blur(14px);
    -webkit-backdrop-filter: blur(14px);
    animation: apparition 0.35s ease-out both;
  }
  .panneau.large {
    max-width: 720px;
  }
  /* Équerres lumineuses : haut-gauche et bas-droite. */
  .panneau::before,
  .panneau::after {
    content: '';
    position: absolute;
    width: 22px;
    height: 22px;
    pointer-events: none;
  }
  .panneau::before {
    top: -1px;
    left: -1px;
    border-top: 2px solid var(--accent);
    border-left: 2px solid var(--accent);
  }
  .panneau::after {
    bottom: -1px;
    right: -1px;
    border-bottom: 2px solid var(--accent);
    border-right: 2px solid var(--accent);
  }
  h1 {
    font-size: 1.9rem;
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }
  @keyframes apparition {
    /* Seulement un glissement : le contenu reste lisible même si l'animation ne démarre pas. */
    from {
      transform: translateY(8px);
    }
  }
  @media (max-width: 480px) {
    .panneau {
      padding: 1.5rem 1.15rem;
    }
    h1 {
      font-size: 1.6rem;
    }
  }
</style>
