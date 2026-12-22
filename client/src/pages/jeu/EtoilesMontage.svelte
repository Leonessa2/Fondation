<script lang="ts">
  // D1628 : ce que vaut un plan de montage, de 0 à 3 étoiles.
  import { remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';

  let { n, taille = 14 }: { n: number; taille?: number } = $props();
</script>

<span class="et" style:font-size="{taille}px" role="img" aria-label={remplir(textes.jeu.montage.etoiles, { n })}>{'★'.repeat(n)}<i>{'★'.repeat(3 - n)}</i></span>

<style>
  .et {
    color: #ffcf5a;
    letter-spacing: 1px;
    line-height: 1;
    white-space: nowrap;
  }
  i {
    font-style: normal;
    color: rgba(255, 207, 90, 0.22);
  }
</style>
