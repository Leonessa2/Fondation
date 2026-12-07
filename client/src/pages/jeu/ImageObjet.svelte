<script lang="ts">
  // L'image d'un objet pour les listes des compagnies (Comptoir, Centre de recyclage) : sa photo
  // provisoire, sinon son dessin au trait, jamais une case vide (Jonathan, 07/12 : « toujours très
  // visuel »).
  import { fiche } from '../../lib/base.svelte';
  import Icone from '../../lib/Icone.svelte';
  import { dessinObjet } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';

  let { objet, taille = 56 }: { objet: string; taille?: number } = $props();

  const photo = $derived(photoObjet(objet));
  const dessin = $derived(dessinObjet(objet, fiche(objet)?.categorie ?? ''));
</script>

<span class="image" style:--taille="{taille}px" style:--teinte={dessin.couleur ?? '#e0803a'}>
  {#if photo}
    <img src={photo} alt="" loading="lazy" />
  {:else}
    <Icone trace={dessin.trace} couleur={dessin.couleur} taille={Math.round(taille * 0.55)} />
  {/if}
</span>

<style>
  .image {
    display: grid;
    place-items: center;
    width: var(--taille);
    height: var(--taille);
    background: radial-gradient(circle at 50% 40%, color-mix(in srgb, var(--teinte) 18%, transparent), rgba(4, 10, 22, 0.85) 70%);
    overflow: hidden;
    border: 1px solid color-mix(in srgb, var(--teinte) 35%, transparent);
  }
  img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
</style>
