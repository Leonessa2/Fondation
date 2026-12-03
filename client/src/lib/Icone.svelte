<script lang="ts">
  // Un pictogramme au trait (tracé SVG 24 × 24), purement décoratif.
  let { trace, couleur = 'currentColor', taille = 22 }: { trace: string; couleur?: string; taille?: number } = $props();
</script>

<svg
  viewBox="0 0 24 24"
  width={taille}
  height={taille}
  fill="none"
  stroke={couleur}
  stroke-width="1.7"
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  <path d={trace} />
</svg>

<style>
  svg {
    flex: none;
    display: block;
  }
</style>
