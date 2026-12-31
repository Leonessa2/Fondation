<script lang="ts">
  // D2075 : le signe d'une flotte, à sa couleur : le même sur la carte, dans la barre des flottes et dans la colonne.
  import { couleurFlotte } from '../../lib/flottes';

  let { numero, taille = 12 }: { numero: number; taille?: number } = $props();
</script>

<svg class="marque" viewBox="-8 -11 16 19" width={taille} height={taille} aria-hidden="true">
  <path d="M0 -10L6 7L0 3.4L-6 7Z" fill={couleurFlotte(numero)} stroke="#02060e" stroke-width="1.6" stroke-linejoin="round" paint-order="stroke" />
</svg>

<style>
  .marque {
    flex: none;
    overflow: visible;
  }
</style>
