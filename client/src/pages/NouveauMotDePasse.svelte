<script lang="ts">
  // Page ouverte par le lien du mail « mot de passe oublié ».
  import { onMount } from 'svelte';
  import { api, ErreurApi, texteErreur } from '../lib/api';
  import Champ from '../lib/Champ.svelte';
  import { prendreJeton } from '../lib/etat.svelte';
  import Lien from '../lib/Lien.svelte';
  import Panneau from '../lib/Panneau.svelte';
  import textes from '../textes/fr.json';

  const t = textes.nouveau_mdp;

  let jeton = $state<string | null>(null);
  let pret = $state(false);
  let motDePasse = $state('');
  let envoi = $state(false);
  let erreur = $state('');
  let fait = $state(false);
  /** D1432 : un lien périmé ne se répare pas ici : on en demande un autre. */
  let perime = $state(false);

  onMount(() => {
    jeton = prendreJeton();
    pret = true;
  });

  async function valider(evenement: SubmitEvent) {
    evenement.preventDefault();
    if (!jeton) return;
    erreur = '';
    envoi = true;
    try {
      await api.nouveauMotDePasse({ jeton, mot_de_passe: motDePasse });
      motDePasse = '';
      fait = true;
    } catch (e) {
      erreur = texteErreur(e);
      perime = e instanceof ErreurApi && e.code === 'lien_invalide';
    } finally {
      envoi = false;
    }
  }
</script>

{#if fait}
  <Panneau titre={t.fait_titre}>
    <p class="message succes" role="status">{t.fait_texte}</p>
    <Lien vers="/connexion" classe="bouton large">{t.se_connecter}</Lien>
  </Panneau>
{:else if pret && !jeton}
  <Panneau titre={t.titre}>
    <p class="secondaire">{t.sans_jeton}</p>
    <Lien vers="/mot-de-passe-oublie">{textes.oubli.titre}</Lien>
  </Panneau>
{:else if pret}
  <Panneau titre={t.titre}>
    <form class="pile" onsubmit={valider}>
      <Champ libelle={t.champ} type="password" bind:valeur={motDePasse} aide={t.aide} autocomplete="new-password" minlength={10} maxlength={200} />
      {#if erreur}<p class="message erreur" role="alert">{erreur}</p>{/if}
      {#if perime}
        <Lien vers="/mot-de-passe-oublie" classe="bouton large">{t.nouveau_lien}</Lien>
      {:else}
        <button class="bouton large" type="submit" disabled={envoi}>{t.valider}</button>
      {/if}
    </form>
  </Panneau>
{/if}
