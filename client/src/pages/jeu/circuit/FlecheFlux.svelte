<script lang="ts">
  // La flèche entre deux colonnes du circuit (maquette v4, D589), avec ce qui y passe dessous.
  // Cachée quand les colonnes passent l'une sous l'autre.
  let { texte = '', valeur = '', haut = 22, col = 2 }: { texte?: string; valeur?: string; haut?: number; col?: number } = $props();
</script>

<div class="fl" style:--col={col} style:margin-top="{haut}px" aria-hidden="true">
  {#if valeur}<b>{valeur}</b>{/if}
  <svg width="72" height="12" viewBox="0 0 72 12">
    <path d="M2 6h64" stroke="rgba(143,176,211,.55)" stroke-width="1.5" stroke-dasharray="4 4" />
    <path d="M62 1l6 5-6 5" fill="none" stroke="rgba(143,176,211,.8)" stroke-width="1.5" />
  </svg>
  <span>{texte}</span>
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
  b {
    font: 14px var(--mono);
    color: #c9dbef;
    white-space: nowrap;
  }
  span {
    font-size: 12px;
    color: #6f88ad;
  }
</style>
