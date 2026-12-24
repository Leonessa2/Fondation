<script lang="ts">
  import { tick } from 'svelte';
  // D1714 : supprimer son compte. Le premier toucher ouvre, le mot de passe confirme ; rien ne se rattrape ensuite.
  import Champ from '../../lib/Champ.svelte';
  import { texteErreur } from '../../lib/api';
  import { supprimerCompte } from '../../lib/etat.svelte';
  import textes from '../../textes/fr.json';

  const t = textes.jeu.suppression;
  let ouvert = $state(false);
  let motDePasse = $state('');
  let erreur = $state('');
  let envoi = $state(false);
  let formulaire = $state<HTMLFormElement>();

  async function ouvrir() {
    ouvert = true;
    await tick();
    formulaire?.scrollIntoView({ block: 'nearest' });
  }

  function fermer() {
    ouvert = false;
    motDePasse = '';
    erreur = '';
  }

  async function supprimer(e: SubmitEvent) {
    e.preventDefault();
    if (envoi) return;
    envoi = true;
    erreur = '';
    try {
      await supprimerCompte(motDePasse);
    } catch (souci) {
      erreur = texteErreur(souci);
    }
    envoi = false;
  }
</script>

{#if ouvert}
  <form class="suppression" bind:this={formulaire} onsubmit={supprimer}>
    <p>{t.effet}</p>
    <Champ libelle={textes.commun.mot_de_passe} type="password" bind:valeur={motDePasse} autocomplete="current-password" maxlength={200} />
    {#if erreur}<p class="erreur" role="alert">{erreur}</p>{/if}
    <button class="btn warn bloc" type="submit" disabled={envoi || !motDePasse}>{t.confirmer}</button>
    <button class="btn ghost bloc" type="button" disabled={envoi} onclick={fermer}>{t.garder}</button>
  </form>
{:else}
  <button class="btn ghost bloc" onclick={ouvrir}>{t.ouvrir}</button>
{/if}

<style>
  .suppression {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  p {
    margin: 0;
    font-size: 13px;
    line-height: 1.45;
    color: #c9dbef;
  }
  .erreur {
    color: #ffb3b3;
  }
</style>
