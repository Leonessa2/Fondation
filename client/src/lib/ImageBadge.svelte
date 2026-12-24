<script lang="ts">
  // D1740 : l'épinglette d'un badge ; éteinte tant qu'il n'est pas obtenu. Son nom est toujours écrit à côté.
  import { imageBadge } from './badges';

  let { id, niveau = 0, taille = 88, eteint = false }: { id: string; niveau?: number; taille?: number; eteint?: boolean } = $props();
</script>

<img src={imageBadge(id, niveau)} alt="" width={taille} height={taille} loading="lazy" decoding="async" class:eteint />

<style>
  img {
    flex: none;
    display: block;
    object-fit: contain;
  }
  .eteint {
    filter: grayscale(1) brightness(0.34) contrast(1.2);
  }
</style>
