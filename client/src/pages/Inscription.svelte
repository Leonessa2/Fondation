<script lang="ts">
  import { api, texteErreur } from '../lib/api';
  import Champ from '../lib/Champ.svelte';
  import { session } from '../lib/etat.svelte';
  import Lien from '../lib/Lien.svelte';
  import Panneau from '../lib/Panneau.svelte';
  import textes from '../textes/fr.json';

  const t = textes.inscription;

  let email = $state('');
  let pseudo = $state('');
  let motDePasse = $state('');
  let codeInvitation = $state('');
  let envoi = $state(false);
  let erreur = $state('');
  let fait = $state(false);
  let renvoi = $state<'non' | 'en_cours' | 'fait'>('non');

  const invitation = $derived(session.infos?.invitation_requise ?? false);

  async function valider(evenement: SubmitEvent) {
    evenement.preventDefault();
    erreur = '';
    envoi = true;
    try {
      await api.inscription({
        email,
        pseudo,
        mot_de_passe: motDePasse,
        ...(invitation ? { code_invitation: codeInvitation } : {}),
      });
      motDePasse = '';
      fait = true;
    } catch (e) {
      erreur = texteErreur(e);
    } finally {
      envoi = false;
    }
  }

  async function renvoyer() {
    erreur = '';
    renvoi = 'en_cours';
    try {
      await api.renvoiConfirmation({ email });
      renvoi = 'fait';
    } catch (e) {
      erreur = texteErreur(e);
      renvoi = 'non';
    }
  }
</script>

{#if fait}
  <Panneau titre={t.fait_titre}>
    <p>{t.fait_texte.replace('{email}', email.trim())}</p>
    <p class="secondaire">{t.fait_spam}</p>
    {#if renvoi === 'fait'}
      <p class="message succes" role="status">{t.renvoye}</p>
    {:else}
      <button class="lien-bouton" onclick={renvoyer} disabled={renvoi === 'en_cours'}>{t.renvoyer}</button>
    {/if}
    {#if erreur}<p class="message erreur" role="alert">{erreur}</p>{/if}
    <Lien vers="/">{textes.commun.retour_accueil}</Lien>
  </Panneau>
{:else}
  <Panneau titre={t.titre}>
    <p class="secondaire">{t.intro}</p>
    <form class="pile" onsubmit={valider}>
      <Champ libelle={textes.commun.email} type="email" bind:valeur={email} autocomplete="email" maxlength={254} />
      <Champ libelle={t.pseudo} bind:valeur={pseudo} aide={t.pseudo_aide} autocomplete="off" minlength={3} maxlength={20} />
      <Champ
        libelle={textes.commun.mot_de_passe}
        type="password"
        bind:valeur={motDePasse}
        aide={t.mot_de_passe_aide}
        autocomplete="new-password"
        minlength={10}
        maxlength={200}
      />
      {#if invitation}
        <Champ libelle={t.code_invitation} bind:valeur={codeInvitation} aide={t.code_invitation_aide} autocomplete="off" />
      {/if}
      {#if erreur}<p class="message erreur" role="alert">{erreur}</p>{/if}
      <button class="bouton large" type="submit" disabled={envoi}>{t.valider}</button>
    </form>
    <p class="secondaire">{t.deja} <Lien vers="/connexion">{t.se_connecter}</Lien></p>
  </Panneau>
{/if}
