<script lang="ts">
  // D1790 (Preda, 27/12) : la marque du bâtiment qui se sert d'un objet, à sa couleur. C'est celle de l'entreprise qui le
  // vend : le joueur la retrouve dans la Métropole. Rien sur un objet qui ne s'achète pas.
  import { batimentDeObjet } from './enseignes';
  import Icone from './Icone.svelte';
  import { BATIMENTS } from './icones';
  import textes from '../textes/fr.json';

  let { objet, taille = 18, coin = false }: { objet: string; taille?: number; /** Posée dans le coin haut droit de l'image. */ coin?: boolean } = $props();

  const batiment = $derived(batimentDeObjet(objet));
</script>

{#if batiment}
  <span class="marque-batiment" class:coin style:--c={BATIMENTS[batiment].couleur} style:--t="{taille}px" title={textes.jeu.batiments[batiment].nom}>
    <Icone trace={BATIMENTS[batiment].trace} couleur={BATIMENTS[batiment].couleur} taille={Math.round(taille * 0.72)} />
  </span>
{/if}

<style>
  .marque-batiment {
    display: inline-grid;
    place-items: center;
    flex: none;
    width: var(--t);
    height: var(--t);
    box-sizing: border-box;
    border: 1px solid color-mix(in srgb, var(--c) 55%, transparent);
    border-radius: 3px;
    background: rgba(2, 6, 14, 0.88);
    vertical-align: -0.25em;
  }
  .coin {
    position: absolute;
    top: 3px;
    right: 3px;
  }
</style>
