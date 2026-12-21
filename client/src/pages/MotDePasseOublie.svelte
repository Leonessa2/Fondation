<script lang="ts">
  import { api, texteErreur } from '../lib/api';
  import Champ from '../lib/Champ.svelte';
  import Lien from '../lib/Lien.svelte';
  import Panneau from '../lib/Panneau.svelte';
  import textes from '../textes/fr.json';

  const t = textes.oubli;

  let email = $state('');
  let envoi = $state(false);
  let erreur = $state('');
  let fait = $state(false);

  async function valider(evenement: SubmitEvent) {
    evenement.preventDefault();
    erreur = '';
    envoi = true;
    try {
      await api.motDePasseOublie({ email });
      fait = true;
    } catch (e) {
      erreur = texteErreur(e);
    } finally {
      envoi = false;
    }
  }
</script>

{#if fait}
  <Panneau titre={t.fait_titre}>
    <p>{t.fait_texte.replace('{email}', email.trim())}</p>
    <button class="lien-bouton" onclick={() => (fait = false)}>{t.recommencer}</button>
    <Lien vers="/connexion">{t.retour}</Lien>
  </Panneau>
{:else}
  <Panneau titre={t.titre}>
    <p class="secondaire">{t.intro}</p>
    <form class="pile" onsubmit={valider}>
      <Champ libelle={textes.commun.email} type="email" bind:valeur={email} autocomplete="email" maxlength={254} />
      {#if erreur}<p class="message erreur" role="alert">{erreur}</p>{/if}
      <button class="bouton large" type="submit" disabled={envoi}>{t.valider}</button>
    </form>
    <Lien vers="/connexion">{t.retour}</Lien>
  </Panneau>
{/if}
