<script lang="ts">
  // Les trois étoiles d'un palier de l'Appeau (D1502).
  let { n, taille = 18 }: { n: number; taille?: number } = $props();
</script>

<span class="etoiles" role="img" aria-label="{n} / 3">
  {#each [1, 2, 3] as k (k)}
    <svg viewBox="0 0 24 24" width={taille} height={taille} class:pleine={k <= n} aria-hidden="true"><path d="M12 2.6l2.9 6 6.6.9-4.8 4.6 1.2 6.5L12 17.5l-5.9 3.1 1.2-6.5L2.5 9.5l6.6-.9z" /></svg>
  {/each}
</span>

<style>
  .etoiles {
    display: inline-flex;
    gap: 2px;
  }
  svg {
    fill: rgba(143, 176, 211, 0.12);
    stroke: rgba(143, 176, 211, 0.5);
    stroke-width: 1.4;
    stroke-linejoin: round;
  }
  .pleine {
    fill: #ffd36b;
    stroke: #ffd36b;
    filter: drop-shadow(0 0 5px rgba(255, 211, 107, 0.45));
  }
</style>
