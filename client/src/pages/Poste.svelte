<script lang="ts">
  // Écran d'un joueur connecté, en attendant la base (jalon J2).
  // Le tableau prouve que le moteur de règles tourne dans le navigateur (WebAssembly).
  import { onMount } from 'svelte';
  import { fermerSession, session } from '../lib/etat.svelte';
  import { chargerMoteur, duree, nombre, type Moteur } from '../lib/moteur';
  import Panneau from '../lib/Panneau.svelte';
  import textes from '../textes/fr.json';
  import type { Moi } from '../types/Moi';

  let { moi }: { moi: Moi } = $props();

  const t = textes.poste;
  const NIVEAUX = [1, 5, 10, 20, 30, 40, 50];
  const BASE_TX = 1000;

  let moteur = $state<Moteur | null>(null);
  let panne = $state(false);
  let sortie = $state(false);

  onMount(async () => {
    try {
      moteur = await chargerMoteur();
    } catch (e) {
      console.error('Chargement du moteur impossible', e);
      panne = true;
    }
  });

  const lignes = $derived(
    moteur
      ? NIVEAUX.map((niveau) => ({
          niveau,
          recharge: duree(moteur!.rechargeSecondes(niveau, 1)),
          cout: nombre(moteur!.coutAmelioration(BASE_TX, niveau)),
        }))
      : [],
  );
  const ecart = $derived(moteur !== null && session.infos !== null && moteur.version !== session.infos.moteur);

  async function deconnecter() {
    sortie = true;
    await fermerSession();
  }
</script>

<div class="poste">
  <Panneau surtitre={t.surtitre} titre={t.bienvenue.replace('{pseudo}', moi.pseudo)} large>
    <p>{t.texte}</p>
    <div>
      <button class="bouton fantome" onclick={deconnecter} disabled={sortie}>{t.deconnexion}</button>
    </div>
  </Panneau>

  <Panneau surtitre={t.moteur_titre} large>
    <p class="secondaire">{t.moteur_texte}</p>
    {#if panne}
      <p class="message erreur" role="alert">{t.moteur_panne}</p>
    {:else if !moteur}
      <p class="discret" role="status">{t.moteur_charge}</p>
    {:else}
      <table>
        <thead>
          <tr><th>{t.moteur_niveau}</th><th>{t.moteur_recharge}</th><th>{t.moteur_cout}</th></tr>
        </thead>
        <tbody>
          {#each lignes as ligne (ligne.niveau)}
            <tr><td>{ligne.niveau}</td><td>{ligne.recharge}</td><td>{ligne.cout} TX</td></tr>
          {/each}
        </tbody>
      </table>
      {#if ecart}<p class="message alerte" role="alert">{t.moteur_ecart}</p>{/if}
      <p class="discret mono">
        {t.versions
          .replace('{serveur}', session.infos?.version ?? '?')
          .replace('{moteur_serveur}', session.infos?.moteur ?? '?')
          .replace('{moteur_client}', moteur.version)}
      </p>
    {/if}
  </Panneau>
</div>

<style>
  .poste {
    width: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 1.25rem;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-family: var(--mono);
    font-size: 0.95rem;
  }
  th {
    font: 600 0.75rem var(--titre);
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: var(--secondaire);
    text-align: right;
    padding: 0.4rem 0.6rem;
    border-bottom: 1px solid var(--lisere-fort);
  }
  td {
    text-align: right;
    padding: 0.4rem 0.6rem;
    border-bottom: 1px solid var(--lisere);
    font-variant-numeric: tabular-nums;
  }
  th:first-child,
  td:first-child {
    text-align: left;
  }
  td:first-child {
    color: var(--accent);
  }
</style>
