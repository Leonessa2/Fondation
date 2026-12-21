<script lang="ts">
  import { onMount } from 'svelte';
  import { SESSION_EXPIREE } from './lib/api';
  import { lieuDe } from './lib/ecrans';
  import { aller, ouvrirSession, route, session } from './lib/etat.svelte';
  import Lien from './lib/Lien.svelte';
  import Panneau from './lib/Panneau.svelte';
  import Accueil from './pages/Accueil.svelte';
  import Confirmer from './pages/Confirmer.svelte';
  import Connexion from './pages/Connexion.svelte';
  import Inscription from './pages/Inscription.svelte';
  import Introuvable from './pages/Introuvable.svelte';
  import MotDePasseOublie from './pages/MotDePasseOublie.svelte';
  import NouveauMotDePasse from './pages/NouveauMotDePasse.svelte';
  import textes from './textes/fr.json';

  // Le jeu (et ses images) ne se télécharge qu'une fois le joueur connecté : l'accueil s'ouvre plus vite (D573).
  let moduleJeu: Promise<typeof import('./pages/Jeu.svelte')> | null = null;
  function chargerJeu() {
    return (moduleJeu ??= import('./pages/Jeu.svelte'));
  }
  /** D1432 : le jeu n'a pas pu se télécharger (coupure, ou nouvelle version en ligne) : tout se relit. */
  const recharger = () => window.location.reload();

  // D1432 (M21) : session expirée en cours de jeu, ou page du jeu ouverte sans être connecté : la connexion, à la même
  // adresse, puis la page demandée.
  let expiree = $state(false);
  onMount(() => {
    void ouvrirSession();
    const fin = () => {
      if (session.moi === null) return;
      session.moi = null;
      expiree = true;
    };
    window.addEventListener(SESSION_EXPIREE, fin);
    return () => window.removeEventListener(SESSION_EXPIREE, fin);
  });
  $effect(() => {
    if (session.moi) expiree = false;
  });
  let relecture = $state(false);
  async function relire() {
    relecture = true;
    await ouvrirSession();
    relecture = false;
  }

  const chemin = $derived(route.chemin.replace(/\/+$/, '') || '/');
  /** Le lieu du jeu demandé, si le joueur est connecté et que l’adresse en est un. */
  const lieu = $derived(session.moi ? lieuDe(chemin) : null);
  // D1432 : déjà connecté, les pages de connexion et d'inscription n'ont plus d'objet : le jeu s'ouvre.
  $effect(() => {
    if (session.prete && session.moi && (chemin === '/connexion' || chemin === '/inscription')) aller('/');
  });
  const pastille = $derived(
    session.infos?.environnement === 'test'
      ? textes.commun.serveur_test
      : session.infos?.environnement === 'local'
        ? textes.commun.serveur_local
        : null,
  );
</script>

{#if session.prete && session.moi && lieu !== null}
  {#await chargerJeu()}
    <p class="etiquette attente ouverture" role="status">{textes.commun.chargement}</p>
  {:then module}
    <module.default moi={session.moi} {lieu} />
  {:catch}
    <div class="ouverture">
      <Panneau titre={textes.commun.panne_titre}>
        <p class="message erreur" role="alert">{textes.erreurs.reseau}</p>
        <button class="bouton large" onclick={recharger}>{textes.commun.reessayer}</button>
      </Panneau>
    </div>
  {/await}
{:else}
  <div class="ciel" aria-hidden="true">
    <div class="etoiles"></div>
    <div class="planete"></div>
  </div>

  <div class="coque">
    <header>
      <Lien vers="/" classe="marque">
        <svg viewBox="0 0 64 64" width="26" height="26" aria-hidden="true">
          <path d="M32 6 55 19v26L32 58 9 45V19z" fill="none" stroke="currentColor" stroke-width="3" />
          <path d="M24 44V21h17v5H30v5h9v5h-9v8z" fill="currentColor" />
        </svg>
        <span>{textes.commun.nom}</span>
      </Lien>
      {#if pastille}<span class="pastille">{pastille}</span>{/if}
    </header>

    <main>
      {#if !session.prete}
        <p class="etiquette attente" role="status">{textes.commun.chargement}</p>
      {:else if session.infos === null && session.moi === null}
        <!-- D1432 : le serveur n'a pas répondu : ce n'est pas « déconnecté ». -->
        <Panneau titre={textes.commun.panne_titre}>
          <p class="message erreur" role="alert">{textes.erreurs.reseau}</p>
          <button class="bouton large" onclick={() => void relire()} disabled={relecture}>{textes.commun.reessayer}</button>
        </Panneau>
      {:else if expiree && session.moi === null && lieuDe(chemin) !== null}
        <Connexion reprise={textes.connexion.expiree} />
      {:else if chemin === '/'}
        <Accueil />
      {:else if chemin === '/inscription'}
        <Inscription />
      {:else if chemin === '/connexion'}
        <Connexion />
      {:else if chemin === '/confirmer'}
        <Confirmer />
      {:else if chemin === '/mot-de-passe-oublie'}
        <MotDePasseOublie />
      {:else if chemin === '/nouveau-mot-de-passe'}
        <NouveauMotDePasse />
      {:else if session.moi === null && lieuDe(chemin) !== null}
        <Connexion reprise={textes.connexion.reprise} />
      {:else}
        <Introuvable />
      {/if}
    </main>

    <footer class="discret mono">
      {#if session.infos}v {session.infos.version}{/if}
    </footer>
  </div>
{/if}

<style>
  /* Décor : ciel étoilé et limbe d'une planète, entièrement en CSS (aucune image à charger). */
  .ciel {
    position: fixed;
    inset: 0;
    overflow: hidden;
    background:
      radial-gradient(ellipse 90% 60% at 75% -10%, rgba(40, 90, 170, 0.28), transparent 70%),
      radial-gradient(ellipse 70% 50% at 10% 20%, rgba(120, 70, 190, 0.12), transparent 70%), var(--fond);
  }
  .etoiles {
    position: absolute;
    inset: -50%;
    background-image:
      radial-gradient(1px 1px at 12% 18%, #fff, transparent), radial-gradient(1px 1px at 27% 63%, #cfe6ff, transparent),
      radial-gradient(1.5px 1.5px at 41% 29%, #fff, transparent), radial-gradient(1px 1px at 58% 81%, #bcd9ff, transparent),
      radial-gradient(1px 1px at 66% 12%, #fff, transparent), radial-gradient(1.5px 1.5px at 79% 47%, #d9ecff, transparent),
      radial-gradient(1px 1px at 88% 71%, #fff, transparent), radial-gradient(1px 1px at 5% 88%, #cfe6ff, transparent),
      radial-gradient(1px 1px at 34% 91%, #fff, transparent), radial-gradient(1px 1px at 95% 24%, #bcd9ff, transparent);
    background-size: 520px 520px;
    opacity: 0.55;
    animation: derive 240s linear infinite;
  }
  .planete {
    position: absolute;
    left: 50%;
    bottom: -118vmax;
    width: 150vmax;
    height: 150vmax;
    transform: translateX(-50%);
    border-radius: 50%;
    background: radial-gradient(circle at 50% 0%, #13233c 0%, #070f1d 22%, #02060e 45%);
    box-shadow:
      0 -2px 0 rgba(120, 200, 255, 0.55),
      0 -14px 60px rgba(67, 209, 255, 0.28),
      0 -60px 160px rgba(67, 130, 255, 0.16);
  }
  @keyframes derive {
    to {
      transform: translate(-520px, -260px);
    }
  }

  .coque {
    position: relative;
    min-height: 100dvh;
    display: flex;
    flex-direction: column;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    padding: 0.9rem clamp(1rem, 4vw, 2.5rem);
    border-bottom: 1px solid var(--lisere);
    background: linear-gradient(rgba(2, 6, 14, 0.85), rgba(2, 6, 14, 0.4));
  }
  header :global(.marque) {
    display: inline-flex;
    align-items: center;
    gap: 0.6rem;
    color: var(--accent);
    font: 700 1.15rem var(--titre);
    letter-spacing: 0.34em;
  }
  header :global(.marque:hover) {
    text-decoration: none;
    color: #7be0ff;
  }
  .pastille {
    padding: 0.2rem 0.6rem;
    border: 1px solid rgba(255, 181, 71, 0.5);
    color: var(--attention);
    font: 600 0.72rem var(--titre);
    letter-spacing: 0.18em;
    text-transform: uppercase;
    white-space: nowrap;
  }
  main {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: clamp(1.25rem, 5vw, 3rem) clamp(0.9rem, 4vw, 2.5rem);
  }
  .ouverture {
    min-height: 100dvh;
    margin: 0;
    padding: 0 16px;
    display: grid;
    place-items: center;
  }
  /* D1432 : au téléphone, les liens de ces pages se touchent au doigt et rien n'est sous 12 px. */
  @media (max-width: 900px) {
    header :global(.marque) {
      min-height: 44px;
    }
    main :global(.panneau a:not(.bouton)),
    main :global(.lien-bouton) {
      display: inline-flex;
      align-items: center;
      min-height: 44px;
    }
    main :global(.panneau .bouton) {
      min-height: 44px;
    }
    header .pastille,
    .coque footer {
      font-size: 12px;
    }
  }
  .attente {
    animation: pouls 1.4s ease-in-out infinite;
  }
  @keyframes pouls {
    50% {
      opacity: 0.35;
    }
  }
  footer {
    padding: 0.6rem clamp(1rem, 4vw, 2.5rem) max(0.6rem, env(safe-area-inset-bottom));
    text-align: right;
    font-size: 0.72rem;
    min-height: 2rem;
  }
</style>
