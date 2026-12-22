<script lang="ts">
  // La carte illustrée d'une machine dans un circuit (maquette v4, D590) : une photo avec son état en
  // étiquette, puis son nom, son débit et une ligne de détail.
  let {
    image,
    tag = '',
    titre,
    valeur = '',
    unite = '',
    sous = '',
    hauteur = 100,
  }: { image?: string; tag?: string; titre: string; valeur?: string; unite?: string; sous?: string; hauteur?: number } =
    $props();
</script>

<article class="carte">
  <span class="photo" style:height="{hauteur}px">
    {#if image}<img src={image} alt="" />{/if}
    {#if tag}<span class="tag">{tag}</span>{/if}
  </span>
  <span class="nom">
    <b>{titre}</b>
    {#if valeur}<span class="v">{valeur}{#if unite}<small>&nbsp;{unite}</small>{/if}</span>{/if}
  </span>
  {#if sous}<span class="sous">{sous}</span>{/if}
</article>

<style>
  .carte {
    display: flex;
    flex-direction: column;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: rgba(4, 10, 22, 0.9);
  }
  .photo {
    position: relative;
    display: block;
    overflow: hidden;
    background: rgba(120, 190, 255, 0.08);
  }
  .photo img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .photo::after {
    content: '';
    position: absolute;
    inset: 0;
    background: linear-gradient(180deg, transparent 55%, rgba(4, 10, 22, 0.9));
  }
  .tag {
    position: absolute;
    left: 10px;
    bottom: 8px;
    z-index: 1;
    padding: 1px 7px;
    border: 1px solid rgba(120, 190, 255, 0.3);
    background: rgba(2, 6, 14, 0.8);
    font: 700 11px var(--titre);
    letter-spacing: 0.12em;
    color: #c9dbef;
    text-transform: uppercase;
  }
  .nom {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 8px;
    padding: 9px 12px 1px;
  }
  .nom b {
    font: 600 14px var(--corps);
    color: #e8f3ff;
  }
  .v {
    font: 17px var(--mono);
    color: #e8f3ff;
    white-space: nowrap;
  }
  .v small {
    font-size: 12px;
    color: #6f88ad;
  }
  .sous {
    padding: 0 12px 9px;
    font-size: 12px;
    color: #6f88ad;
  }
</style>
