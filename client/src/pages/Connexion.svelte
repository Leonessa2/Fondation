<script lang="ts">
  import { api, ErreurApi, texteErreur } from '../lib/api';
  import Champ from '../lib/Champ.svelte';
  import { onMount } from 'svelte';
  import { preparerJeu, seSouvenir } from '../lib/depart';
  import { aller, session } from '../lib/etat.svelte';
  import Lien from '../lib/Lien.svelte';
  import Panneau from '../lib/Panneau.svelte';
  import textes from '../textes/fr.json';

  /** D1432 (M21) : ouverte à la place d'une page du jeu ; une fois connecté, le joueur y est déjà. */
  let { reprise = '' }: { reprise?: string } = $props();

  const t = textes.connexion;
  onMount(preparerJeu);

  let email = $state('');
  let motDePasse = $state('');
  let envoi = $state(false);
  let erreur = $state('');
  let nonConfirme = $state(false);
  let renvoi = $state<'non' | 'en_cours' | 'fait'>('non');

  async function valider(evenement: SubmitEvent) {
    evenement.preventDefault();
    erreur = '';
    nonConfirme = false;
    envoi = true;
    try {
      const moi = await api.connexion({ email, mot_de_passe: motDePasse });
      seSouvenir(false);
      session.moi = moi;
      if (!reprise) aller('/');
    } catch (e) {
      if (e instanceof ErreurApi && e.code === 'email_non_confirme') {
        nonConfirme = true;
        renvoi = 'non';
      } else {
        erreur = texteErreur(e);
      }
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

<Panneau titre={t.titre}>
  {#if reprise}<p class="secondaire">{reprise}</p>{/if}
  <form class="pile" onsubmit={valider}>
    <Champ libelle={textes.commun.email} type="email" bind:valeur={email} autocomplete="email" maxlength={254} />
    <Champ libelle={textes.commun.mot_de_passe} type="password" bind:valeur={motDePasse} autocomplete="current-password" maxlength={200} />
    {#if nonConfirme}
      <div class="message alerte pile" role="alert">
        <p>{t.non_confirme}</p>
        {#if renvoi === 'fait'}
          <p>{t.renvoye}</p>
        {:else}
          <button type="button" class="lien-bouton" onclick={renvoyer} disabled={renvoi === 'en_cours'}>{t.renvoyer}</button>
        {/if}
      </div>
    {/if}
    {#if erreur}<p class="message erreur" role="alert">{erreur}</p>{/if}
    <button class="bouton large" type="submit" disabled={envoi}>{t.valider}</button>
  </form>
  <p><Lien vers="/mot-de-passe-oublie">{t.oubli}</Lien></p>
  <p class="secondaire">{t.pas_de_compte} <Lien vers="/inscription">{t.creer}</Lien></p>
</Panneau>

<style>
  .message.pile {
    gap: 0.4rem;
    align-items: flex-start;
  }
</style>
