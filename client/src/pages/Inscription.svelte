<script lang="ts">
  import { onMount } from 'svelte';
  import { api, texteErreur } from '../lib/api';
  import type { Peuplement } from '../types/Peuplement';
  import Champ from '../lib/Champ.svelte';
  import { session } from '../lib/etat.svelte';
  import Lien from '../lib/Lien.svelte';
  import Panneau from '../lib/Panneau.svelte';
  import textes from '../textes/fr.json';
  import teide from '../images/planetes/teide.webp';
  import aliare from '../images/planetes/aliare.webp';
  import celean from '../images/planetes/celean.webp';

  const t = textes.inscription;

  // Les trois planètes où s'installer (D684, PROVISOIRE Q-K70 : pas de maquette). Aucune choisie : la
  // moins peuplée. Un second clic sur la carte choisie la relâche.
  const PLANETES = [
    { id: 'teide', image: teide },
    { id: 'aliare', image: aliare },
    { id: 'celean', image: celean },
  ] as const;
  const noms = textes.jeu.planetes as Record<string, string>;
  const descriptions = t.planetes as Record<string, string>;
  let planete = $state<string | null>(null);
  // D1141 : une planète pleine n'accueille plus ; toutes pleines, le serveur est complet (le système suivant arrive).
  let peuplement = $state<Peuplement | null>(null);
  onMount(() => {
    api.peuplement().then((p) => (peuplement = p), () => {});
  });
  const pleine = (id: string) => peuplement?.planetes.some((p) => p.id === id && !p.accueille) ?? false;
  const complet = $derived(peuplement?.complet ?? false);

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
        ...(planete ? { planete } : {}),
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
  <Panneau titre={t.titre} large>
    <p class="secondaire">{t.intro}</p>
    {#if complet}<p class="message erreur" role="status">{t.complet}</p>{/if}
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
      <fieldset class="planetes">
        <legend>{t.planete}</legend>
        <div class="cartes">
          {#each PLANETES as p (p.id)}
            <button
              type="button"
              class="carte"
              class:choisie={planete === p.id}
              aria-pressed={planete === p.id}
              disabled={pleine(p.id)}
              onclick={() => (planete = planete === p.id ? null : p.id)}
            >
              <img src={p.image} alt="" width="480" height="300" loading="lazy" />
              <span class="nom">{noms[p.id]}{#if pleine(p.id)} · {t.pleine}{/if}</span>
              <span class="description">{descriptions[p.id]}</span>
            </button>
          {/each}
        </div>
        <p class="aide">{t.planete_aide}</p>
      </fieldset>
      {#if erreur}<p class="message erreur" role="alert">{erreur}</p>{/if}
      <button class="bouton large" type="submit" disabled={envoi || complet}>{t.valider}</button>
    </form>
    <p class="secondaire">{t.deja} <Lien vers="/connexion">{t.se_connecter}</Lien></p>
  </Panneau>
{/if}

<style>
  .planetes {
    border: 0;
    padding: 0;
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }
  legend {
    padding: 0;
    margin-bottom: 0.5rem;
    font-family: var(--titre);
    font-size: 0.85rem;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--secondaire);
  }
  .cartes {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 0.6rem;
  }
  .carte {
    display: flex;
    flex-direction: column;
    gap: 0.3rem;
    padding: 0 0 0.6rem;
    text-align: left;
    color: var(--texte);
    background: rgba(4, 10, 22, 0.6);
    border: 1px solid var(--lisere);
    cursor: pointer;
    overflow: hidden;
    transition:
      border-color 0.15s,
      box-shadow 0.15s,
      transform 0.15s;
  }
  .carte:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
  .carte:hover {
    border-color: var(--lisere-fort);
    transform: translateY(-2px);
  }
  .carte.choisie {
    border-color: var(--accent);
    box-shadow: 0 0 0 1px var(--accent), 0 0 18px rgba(67, 209, 255, 0.25);
  }
  .carte img {
    width: 100%;
    height: auto;
    aspect-ratio: 8 / 5;
    object-fit: cover;
    display: block;
    filter: saturate(0.85);
  }
  .carte.choisie img {
    filter: none;
  }
  .nom {
    padding: 0 0.6rem;
    font-family: var(--titre);
    font-size: 1.15rem;
    font-weight: 600;
    letter-spacing: 0.05em;
    text-transform: uppercase;
  }
  .carte.choisie .nom {
    color: var(--accent);
  }
  .description {
    padding: 0 0.6rem;
    font-size: 0.8rem;
    line-height: 1.35;
    color: var(--secondaire);
  }
  .aide {
    font-size: 0.8rem;
    color: var(--discret);
  }
  @media (max-width: 560px) {
    .cartes {
      grid-template-columns: 1fr;
    }
    .carte {
      flex-direction: row;
      flex-wrap: wrap;
      align-items: center;
      padding: 0;
    }
    .carte img {
      width: 38%;
      aspect-ratio: 8 / 5;
    }
    .nom {
      flex: 1;
    }
    .description {
      flex-basis: 100%;
      padding-bottom: 0.6rem;
    }
  }
</style>
