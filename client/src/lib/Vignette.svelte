<script lang="ts">
  // L'image d'un item à côté d'un texte (D550) : la même taille sur toutes les pages (--vignette).
  // Une photo si l'item en a une, sinon son dessin au trait, centré.
  import Icone from './Icone.svelte';

  let {
    photo,
    trace,
    couleur,
  }: {
    photo?: string;
    trace: string;
    couleur?: string;
  } = $props();
</script>

<span class="vignette">
  {#if photo}
    <img src={photo} alt="" />
  {:else}
    <Icone {trace} {couleur} taille={26} />
  {/if}
</span>

<style>
  .vignette {
    flex: none;
    display: grid;
    place-items: center;
    width: var(--vignette);
    height: var(--vignette);
    overflow: hidden;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: radial-gradient(circle at 50% 38%, rgba(120, 190, 255, 0.12), rgba(2, 6, 14, 0.6) 75%);
  }
  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
</style>
