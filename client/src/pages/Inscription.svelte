<script lang="ts">
  import { onMount } from 'svelte';
  import { api, texteErreur } from '../lib/api';
  import type { Peuplement } from '../types/Peuplement';
  import Champ from '../lib/Champ.svelte';
  import { session } from '../lib/etat.svelte';
  import Lien from '../lib/Lien.svelte';
  import Panneau from '../lib/Panneau.svelte';
  import textes from '../textes/fr.json';

  const t = textes.inscription;

  // D1352 : la planète ne se choisit plus ici mais dans le prologue, depuis le vaisseau prison (idée de Preda).
  // D1141 : une planète pleine n'accueille plus ; toutes pleines, le serveur est complet (le système suivant arrive).
  let peuplement = $state<Peuplement | null>(null);
  /** D1436 : la place restante n'a pas pu être lue ; le joueur le sait et peut la redemander. */
  let illisible = $state(false);
  let lecture = $state(false);
  async function lirePeuplement() {
    lecture = true;
    try {
      peuplement = await api.peuplement();
      illisible = false;
    } catch {
      illisible = true;
    } finally {
      lecture = false;
    }
  }
  onMount(() => void lirePeuplement());
  const complet = $derived(peuplement?.complet ?? false);

  // D2051 : le lien d'un ami : sa planète, si elle a encore de la place.
  const lien = new URLSearchParams(window.location.search);
  const planetes: Record<string, string> = textes.jeu.planetes;
  const ami = (lien.get('ami') ?? '').slice(0, 20);
  const voulue = lien.get('planete') ?? '';
  const planete = $derived(peuplement?.planetes.some((p) => p.id === voulue && p.accueille) ? voulue : undefined);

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
        ...(planete ? { planete } : {}),
        ...(invitation ? { code_invitation: codeInvitation } : {}),
      });
      // D1459 : le mot de passe reste dans la page (jamais ailleurs) : corriger l'adresse ne le redemande pas.
      renvoi = 'non';
      fait = true;
    } catch (e) {
      erreur = texteErreur(e);
    } finally {
      envoi = false;
    }
  }

  /** D1459 : une adresse mal tapée : le formulaire revient, déjà rempli. */
  function corriger() {
    erreur = '';
    fait = false;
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
    <button class="lien-bouton" onclick={corriger}>{t.corriger}</button>
    <Lien vers="/">{textes.commun.retour_accueil}</Lien>
  </Panneau>
{:else}
  <Panneau titre={t.titre} large>
    <p class="secondaire">{t.intro}</p>
    {#if complet}<p class="message erreur" role="status">{t.complet}</p>{/if}
    {#if illisible}
      <p class="message erreur" role="status">
        {t.sans_peuplement}
        <button class="lien-bouton" type="button" disabled={lecture} onclick={lirePeuplement}>{textes.commun.reessayer}</button>
      </p>
    {/if}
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
      <p class="aide">{ami && planetes[voulue] && peuplement ? (planete ? t.ami : t.ami_pleine).replace('{ami}', ami).replace('{planete}', planetes[voulue]) : t.planete_prologue}</p>
      {#if erreur}<p class="message erreur" role="alert">{erreur}</p>{/if}
      <button class="bouton large" type="submit" disabled={envoi || complet}>{t.valider}</button>
    </form>
    <p class="secondaire">{t.deja} <Lien vers="/connexion">{t.se_connecter}</Lien></p>
  </Panneau>
{/if}

<style>
  .aide {
    font-size: 0.85rem;
    color: var(--secondaire);
  }
</style>
