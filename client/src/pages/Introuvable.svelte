<script lang="ts">
  import Lien from '../lib/Lien.svelte';
  import Panneau from '../lib/Panneau.svelte';
  import textes from '../textes/fr.json';
</script>

<Panneau titre={textes.introuvable.titre}>
  <p class="secondaire">{textes.introuvable.texte}</p>
  <Lien vers="/" classe="bouton large">{textes.commun.retour_accueil}</Lien>
</Panneau>
