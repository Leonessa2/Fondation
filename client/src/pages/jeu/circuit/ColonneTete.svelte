<script lang="ts">
  // La tête d'une colonne du circuit (maquette v4, D589) : son nom, un chiffre à droite, un trait de
  // couleur dessous.
  let {
    titre,
    valeur = '',
    unite = '',
    couleur = '',
    col = 1,
  }: { titre: string; valeur?: string; unite?: string; couleur?: string; col?: number } = $props();
</script>

<div class="ct" style:--col={col} style:--c={couleur || 'rgba(143,176,211,.7)'} style:--t={couleur || '#8fb0d3'}>
  <span class="haut">
    <span class="k">{titre}</span>
    {#if valeur}<span class="v">{valeur}{#if unite}<small>&nbsp;{unite}</small>{/if}</span>{/if}
  </span>
  <span class="trait"></span>
</div>

<style>
  .ct {
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-width: 0;
  }
  .haut {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 8px;
    min-height: 24px;
  }
  .k {
    font: 600 12px var(--titre);
    letter-spacing: 0.12em;
    color: var(--t);
    text-transform: uppercase;
  }
  .v {
    font: 20px var(--mono);
    color: #e8f3ff;
    white-space: nowrap;
  }
  small {
    font-size: 13px;
    color: #6f88ad;
  }
  .trait {
    height: 3px;
    background: var(--c);
  }
</style>
