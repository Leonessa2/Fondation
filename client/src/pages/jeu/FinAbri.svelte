<script lang="ts">
  // D2044 : une colonie sortie de la prise en main est à l'abri quelques jours ; attaquer une autre planète y met fin. C'est dit
  // là où l'attaque se lance.
  import { jeu } from '../../lib/base.svelte';
  import { rebours, remplir } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const fin = $derived((vue.etat.premiere_horde_le ?? -Infinity) + jeu.catalogue!.flottes.combat.raid.abri_debut_s);
</script>

{#if !vue.etat.a_attaque && fin > vue.maintenant}
  <p class="note wa">{remplir(textes.jeu.raid.fin_abri, { temps: rebours(fin - vue.maintenant) })}</p>
{/if}
