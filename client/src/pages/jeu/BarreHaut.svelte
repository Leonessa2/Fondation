<script lang="ts">
  // La barre du haut (maquette TopBar / MobileHaut) : marque, ressources de la base, compte.
  import { api } from '../../lib/api';
  import { enStock, jeu } from '../../lib/base.svelte';
  import { CHEMIN_DOSSIER, CHEMIN_METROPOLE, cheminBatiment, type Lieu } from '../../lib/ecrans';
  import { session } from '../../lib/etat.svelte';
  import { nomFlotte } from '../../lib/flottes';
  import { nombre, poids } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { RESSOURCES, SIGNES } from '../../lib/icones';
  import { ui } from '../../lib/interface.svelte';
  import Lien from '../../lib/Lien.svelte';
  import { nomVille } from '../../lib/villes';
  import { montre, oublierLecture, pret, TUTO, visio } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { Moi } from '../../types/Moi';
  import type { VueBase } from '../../types/VueBase';

  let { moi, vue, lieu, quitter }: { moi: Moi; vue: VueBase; lieu: Lieu; quitter: () => void } = $props();

  const t = textes.jeu.cadre;
  const planetes: Record<string, string> = textes.jeu.planetes;

  let menu = $state(false);

  const heure = new Intl.DateTimeFormat('fr-FR', { hour: '2-digit', minute: '2-digit' });
  const horloge = $derived(heure.format(new Date(vue.maintenant * 1000)));
  const planete = $derived(planetes[jeu.planete] ?? jeu.planete);
  const pastille = $derived(
    session.infos?.environnement === 'test'
      ? textes.commun.serveur_test
      : session.infos?.environnement === 'local'
        ? textes.commun.serveur_local
        : null,
  );

  type Ressource = {
    cle: keyof typeof RESSOURCES;
    valeur: string;
    alerte: boolean;
    vers: string;
  };

  const ressources = $derived.by((): Ressource[] => {
    const b = vue.bilan;
    // Pendant la prise en main, une ressource ne s'affiche qu'une fois utile (D529).
    const etape = vue.etat.tutoriel;
    const depuis = { tx: TUTO.OUVRIR_METROPOLE, minerai: TUTO.OUVRIR_METROPOLE, watt: TUTO.REBRANCHER_COMMANDEMENT, cpu: TUTO.RETAPER };
    const toutes: Ressource[] = [
      { cle: 'tx', valeur: nombre(vue.etat.tx), alerte: false, vers: CHEMIN_METROPOLE },
      { cle: 'minerai', valeur: poids(enStock('minerai_brut')), alerte: false, vers: cheminBatiment('foreuse') },
      {
        cle: 'watt',
        valeur: `${nombre(b.demande_mw)} / ${nombre(b.centrale.net_mw)}`,
        alerte: b.alimentation < 0.999,
        vers: cheminBatiment('centrale'),
      },
      {
        cle: 'cpu',
        valeur: `${b.cpu_utilise} / ${b.cpu_total}`,
        alerte: b.cpu_utilise > b.cpu_total || b.robots_actifs < vue.etat.foreuse.robots.length,
        vers: cheminBatiment('commandement'),
      },
    ];
    return toutes.filter((r) => etape >= depuis[r.cle]);
  });
  const viserRadio = $derived(vue.etat.tutoriel === TUTO.OUVRIR_RADIO && pret());
  // Les dégâts généraux de la base (végétation, corrosion…) : connus dès que l'IA les a mesurés.
  const degats = $derived(vue.etat.tutoriel >= TUTO.ACTIVER_QUAI ? vue.etat.degats_pct : 0);

  const titre = $derived(
    lieu.vue === 'metropole' ? nomVille(lieu.ville ?? '') : lieu.vue === 'dossier' ? textes.jeu.dossier.titre : lieu.vue === 'planete' ? t.vues.planete : lieu.vue === 'flotte' ? nomFlotte(vue, lieu.numero) : jeu.nom,
  );
  // Sur téléphone la bande défile : on amène sous les yeux ce que l'IA encadre.
  let bande = $state<HTMLElement | null>(null);
  $effect(() => {
    if (visio.file[0]?.montre === undefined) return;
    bande?.querySelector('.encadre')?.scrollIntoView({ inline: 'center', block: 'nearest' });
  });

  let sur = $state<'debut' | 'milieu' | null>(null);
  let remise = $state(false);
  /** Au premier clic, on demande confirmation ; au second, la base repart du début ou du milieu. */
  async function recommencer(depuis: 'debut' | 'milieu') {
    if (sur !== depuis) {
      sur = depuis;
      return;
    }
    remise = true;
    try {
      await api.recommencer(depuis === 'milieu');
      oublierLecture();
      // On repart d'une page neuve : base, visiophone et sélection sont relus.
      window.location.assign('/');
    } catch (erreur) {
      console.error('Remise à zéro impossible', erreur);
      remise = false;
      sur = null;
    }
  }
  $effect(() => {
    if (!menu) sur = null;
  });
  // Changer de page referme le menu.
  $effect(() => {
    void lieu.vue;
    menu = false;
  });

  const initiale = $derived(moi.pseudo.slice(0, 1).toUpperCase());
</script>

{#snippet compte()}
  <button
    class="avatar"
    aria-expanded={menu}
    aria-label={t.menu}
    onclick={() => (menu = !menu)}
  >
    {initiale}
  </button>
  {#if menu}
    <button class="dehors" aria-label={t.fermer_menu} tabindex="-1" onclick={() => (menu = false)}></button>
    <div class="menu">
      <p class="pseudo">{moi.pseudo}</p>
      <p class="lab">{jeu.nom} · {planete}</p>
      {#if pastille}<p class="pastille">{pastille}</p>{/if}
      {#if vue.etat.tutoriel >= TUTO.LIBRE}
        <!-- Le seul chemin vers le dossier (D86) ; il s'ouvre avec le jeu libre. -->
        <Lien vers={CHEMIN_DOSSIER} classe="btn plein bloc">{t.mon_dossier}</Lien>
      {/if}
      {#if session.infos && session.infos.environnement !== 'prod'}
        <!-- Outil de développement (D528) : deux clics, pour ne pas tout effacer par erreur. -->
        <button class="btn warn bloc" disabled={remise} onclick={() => recommencer('debut')}>
          {sur === 'debut' ? t.recommencer_sur : t.recommencer}
        </button>
        <p class="note">{t.recommencer_note}</p>
        <button class="btn bloc" disabled={remise} onclick={() => recommencer('milieu')}>
          {sur === 'milieu' ? t.recommencer_sur : t.milieu}
        </button>
        <p class="note">{t.milieu_note}</p>
      {/if}
      <button class="btn ghost bloc" onclick={quitter}>{t.quitter}</button>
      {#if session.infos}<p class="version">v {session.infos.version}</p>{/if}
    </div>
  {/if}
{/snippet}

{#if ui.etroit}
  <header class="haut mobile">
    <div class="rang">
      {#if vue.etat.tutoriel > TUTO.OUVRIR_RADIO || viserRadio}
        <button class="radio" class:clignote={viserRadio} aria-label={textes.jeu.radio.ouvrir} onclick={() => (ui.radio = true)}>
          <Icone trace={SIGNES.radio} taille={22} />
          {#if jeu.non_lus > 0}<span class="badge">{jeu.non_lus > 9 ? '9+' : jeu.non_lus}</span>{/if}
        </button>
      {/if}
      <div class="titre">
        <h1>{titre}</h1>
        <p>{planete} · {horloge}</p>
      </div>
      {@render compte()}
    </div>
    <ul class="bande" bind:this={bande} aria-label={t.ressources_titre}>
      {#each ressources as r (r.cle)}
        <li class:ba={r.alerte} class:encadre={montre(r.cle)}>
          <span style:color={RESSOURCES[r.cle].couleur}>{t.ressources[r.cle]}</span>
          {r.valeur}
        </li>
      {/each}
      {#if degats > 0}<li class="ba" class:encadre={montre('degats')}><span>{t.degats}</span> {nombre(degats)} %</li>{/if}
    </ul>
  </header>
{:else}
  <header class="haut pc">
    <div class="marque">
      <svg viewBox="0 0 40 40" width="38" height="38" aria-hidden="true">
        <path
          d="M20 2.5 35.5 11.2v17.6L20 37.5 4.5 28.8V11.2z"
          fill="none"
          stroke="rgba(120,190,255,.6)"
          stroke-width="1.2"
          stroke-dasharray="3 3"
        />
        <path d="M20 11l8 4.5v9L20 29l-8-4.5v-9z" fill="none" stroke="#43d1ff" stroke-width="2" />
      </svg>
      <div>
        <p class="nom">{textes.commun.nom}</p>
        <p class="heure">{planete} · {horloge}</p>
      </div>
    </div>
    <span class="hachures" aria-hidden="true"></span>

    <ul class="ressources" aria-label={t.ressources_titre}>
      {#each ressources as r (r.cle)}
        <!-- Le cadre est sur la case : le bouton biseauté le couperait. -->
        <li class:encadre={montre(r.cle)}>
          <Lien vers={r.vers} classe={`jeton${r.alerte ? ' alerte' : ''}`}>
            <Icone trace={RESSOURCES[r.cle].trace} couleur={RESSOURCES[r.cle].couleur} taille={16} />
            <span class="lab">{t.ressources[r.cle]}</span>
            <span class="valeur">{r.valeur}</span>
          </Lien>
        </li>
      {/each}
      {#if degats > 0}
        <li class:encadre={montre('degats')}>
          <Lien vers={cheminBatiment('commandement')} classe="jeton alerte">
            <span class="lab">{t.degats}</span>
            <span class="valeur">{nombre(degats)} %</span>
          </Lien>
        </li>
      {/if}
    </ul>

    <span class="hachures droite" aria-hidden="true"></span>
    {#if pastille}<span class="pastille">{pastille}</span>{/if}
    <span class="joueur">{moi.pseudo}</span>
    {@render compte()}
  </header>
{/if}

<style>
  .haut {
    position: relative;
    z-index: 40;
    flex: none;
    background: linear-gradient(180deg, rgba(2, 6, 14, 0.94), rgba(4, 10, 22, 0.8));
    backdrop-filter: blur(12px);
    border-bottom: 1px solid rgba(120, 190, 255, 0.12);
  }

  /* --- PC ------------------------------------------------------------------------------------ */
  .pc {
    display: flex;
    align-items: center;
    gap: 14px;
    height: 64px;
    padding: 0 18px;
  }
  .marque {
    display: flex;
    align-items: center;
    gap: 12px;
    flex: none;
  }
  .nom {
    font: 700 22px/1 var(--titre);
    letter-spacing: 6px;
    color: #e8f3ff;
  }
  .heure {
    margin-top: 3px;
    font: 11px var(--mono);
    letter-spacing: 2px;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  .hachures {
    flex: 1 1 40px;
    min-width: 0;
    height: 14px;
    background: repeating-linear-gradient(90deg, rgba(120, 190, 255, 0.28) 0 1px, transparent 1px 7px);
    mask-image: linear-gradient(90deg, #000, transparent);
  }
  .hachures.droite {
    mask-image: linear-gradient(270deg, #000, transparent);
  }
  .ressources {
    display: flex;
    gap: 6px;
    min-width: 0;
  }
  .ressources :global(.jeton) {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 40px;
    padding: 0 12px 0 10px;
    background: rgba(120, 190, 255, 0.06);
    border: 1px solid rgba(120, 190, 255, 0.14);
    clip-path: polygon(8px 0, 100% 0, calc(100% - 8px) 100%, 0 100%);
    color: #e8f3ff;
    white-space: nowrap;
    transition: background 0.15s;
  }
  .ressources :global(.jeton:hover) {
    background: rgba(67, 209, 255, 0.14);
  }
  .valeur {
    font: 14px var(--mono);
  }
  .ressources :global(.jeton.alerte .valeur) {
    color: #ff9a9a;
  }
  .pastille {
    flex: none;
    padding: 2px 8px;
    border: 1px solid rgba(255, 181, 71, 0.5);
    color: #ffcf7a;
    font: 600 10px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
    white-space: nowrap;
  }
  .joueur {
    flex: none;
    max-width: 180px;
    overflow: hidden;
    text-overflow: ellipsis;
    font: 700 17px var(--titre);
    letter-spacing: 3px;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  @media (max-width: 1340px) {
    .pc .lab,
    .joueur {
      display: none;
    }
    /* Le chiffre dont parle l'IA garde son nom. */
    .pc .encadre .lab {
      display: inline;
    }
  }
  @media (max-width: 1080px) {
    .nom {
      display: none;
    }
    .hachures {
      display: none;
    }
    .ressources {
      margin: 0 auto;
    }
  }

  /* --- Compte -------------------------------------------------------------------------------- */
  .avatar {
    position: relative;
    z-index: 2;
    flex: none;
    width: 48px;
    height: 48px;
    border: 2px solid #43d1ff;
    border-radius: 50%;
    background: radial-gradient(circle at 50% 35%, #12314d, #050d1a);
    box-shadow: 0 0 14px rgba(67, 209, 255, 0.35);
    color: #e8f3ff;
    font: 700 20px var(--titre);
    cursor: pointer;
  }
  .dehors {
    position: fixed;
    inset: 0;
    z-index: 1;
    border: 0;
    background: transparent;
    cursor: default;
  }
  .menu {
    position: absolute;
    top: calc(100% + 6px);
    right: 12px;
    z-index: 2;
    width: 260px;
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 16px;
    background: rgba(4, 10, 22, 0.97);
    border: 1px solid rgba(120, 190, 255, 0.3);
    box-shadow: 0 16px 40px rgba(0, 0, 0, 0.7);
  }
  .menu .pastille {
    align-self: flex-start;
  }
  .pseudo {
    font: 700 18px var(--titre);
    letter-spacing: 3px;
    color: #e8f3ff;
    text-transform: uppercase;
    overflow-wrap: anywhere;
  }
  .version {
    font: 10px var(--mono);
    color: #5c7a9c;
    overflow-wrap: anywhere;
  }

  /* --- Téléphone ----------------------------------------------------------------------------- */
  .rang {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 56px;
    padding: 0 10px;
  }
  .radio {
    position: relative;
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    flex: none;
    border: 1px solid rgba(120, 190, 255, 0.2);
    background: rgba(120, 190, 255, 0.06);
    color: #9fdcff;
    cursor: pointer;
  }
  .badge {
    position: absolute;
    top: -5px;
    right: -5px;
    min-width: 18px;
    height: 18px;
    padding: 0 4px;
    border-radius: 9px;
    background: #ffb547;
    color: #03101c;
    font: 11px/18px var(--mono);
    text-align: center;
  }
  .titre {
    flex: 1;
    min-width: 0;
  }
  .titre h1 {
    font-size: 17px;
    letter-spacing: 3px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .titre p {
    font: 10px var(--mono);
    letter-spacing: 1.5px;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  .mobile .avatar {
    width: 40px;
    height: 40px;
    font-size: 17px;
  }
  .bande {
    display: flex;
    align-items: center;
    gap: 14px;
    height: 26px;
    padding: 0 12px;
    overflow-x: auto;
    scrollbar-width: none;
    border-top: 1px solid rgba(120, 190, 255, 0.1);
    font: 11px var(--mono);
    color: #e8f3ff;
    white-space: nowrap;
  }
  /* La bande coupe ce qui dépasse : le cadre reste à l'intérieur. */
  .bande .encadre {
    padding: 3px 8px;
    outline-offset: -2px;
    background: rgba(255, 196, 20, 0.22);
    box-shadow: none;
    animation: encadre-bande 1.2s ease-in-out infinite;
  }
  @keyframes encadre-bande {
    50% {
      background: rgba(255, 196, 20, 0.05);
    }
  }
</style>
