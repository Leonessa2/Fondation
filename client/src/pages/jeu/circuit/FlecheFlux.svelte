<script lang="ts">
  // La flèche entre deux colonnes du circuit (maquette v4, D589), sans rien au-dessus ni en dessous (D626).
  // Cachée quand les colonnes passent l'une sous l'autre.
  let { haut = 22, col = 2 }: { haut?: number; col?: number } = $props();
</script>

<div class="fl" style:--col={col} style:margin-top="{haut}px" aria-hidden="true">
  <svg width="72" height="12" viewBox="0 0 72 12">
    <path d="M2 6h64" stroke="rgba(143,176,211,.55)" stroke-width="1.5" stroke-dasharray="4 4" />
    <path d="M62 1l6 5-6 5" fill="none" stroke="rgba(143,176,211,.8)" stroke-width="1.5" />
  </svg>
</div>

<style>
  .fl {
    display: flex;
    flex-direction: column;
    align-items: center;
    align-self: start;
    gap: 6px;
    text-align: center;
  }
  svg {
    width: 100%;
    max-width: 72px;
  }
</style>
