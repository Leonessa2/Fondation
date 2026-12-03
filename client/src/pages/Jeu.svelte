<script lang="ts">
  // L'écran de jeu : la barre de ressources, les onglets, les alertes, puis l'écran choisi.
  import { onMount } from 'svelte';
  import { fermerBase, jeu, ouvrirBase } from '../lib/base.svelte';
  import { CHEMINS, ECRANS, type Ecran } from '../lib/ecrans';
  import { fermerSession } from '../lib/etat.svelte';
  import { duree, mw, nombre, poids, remplir } from '../lib/format';
  import Icone from '../lib/Icone.svelte';
  import { ONGLETS, SIGNES } from '../lib/icones';
  import Lien from '../lib/Lien.svelte';
  import Panneau from '../lib/Panneau.svelte';
  import textes from '../textes/fr.json';
  import type { Moi } from '../types/Moi';
  import Base from './jeu/Base.svelte';
  import Centrale from './jeu/Centrale.svelte';
  import Classement from './jeu/Classement.svelte';
  import Entrepot from './jeu/Entrepot.svelte';
  import Metropole from './jeu/Metropole.svelte';
  import Production from './jeu/Production.svelte';

  let { moi, ecran }: { moi: Moi; ecran: Ecran } = $props();

  const t = textes.jeu;
  const planetes: Record<string, string> = t.planetes;

  let sortie = $state(false);

  onMount(() => {
    void ouvrirBase();
    return fermerBase;
  });

  async function quitter() {
    sortie = true;
    await fermerSession();
  }

  type Ton = '' | 'ton-ok' | 'ton-attention' | 'ton-danger';
  type Mesure = { cle: keyof typeof t.barre; valeur: string; ton: Ton; vers: Ecran };

  const mesures = $derived.by((): Mesure[] => {
    const vue = jeu.vue;
    if (vue === null) return [];
    const b = vue.bilan;
    const remplissage = b.entrepot_capacite_kg > 0 ? b.entrepot_kg / b.entrepot_capacite_kg : 0;
    return [
      { cle: 'tx', valeur: nombre(vue.etat.tx), ton: '', vers: 'metropole' },
      {
        cle: 'energie',
        valeur: `${nombre(b.centrale.net_mw)} / ${mw(b.demande_mw)}`,
        ton: b.alimentation < 0.999 ? 'ton-danger' : 'ton-ok',
        vers: 'centrale',
      },
      {
        cle: 'entrepot',
        valeur: `${nombre(remplissage * 100)} % · ${poids(b.entrepot_kg)}`,
        ton: b.entrepot_bloque ? 'ton-danger' : remplissage > 1 ? 'ton-attention' : '',
        vers: 'entrepot',
      },
      { cle: 'cpu', valeur: `${b.cpu_utilise} / ${b.cpu_total}`, ton: '', vers: 'production' },
      {
        cle: 'gpu',
        valeur: `${b.gpu_utilise} / ${b.gpu_total}`,
        ton: b.robots_actifs < vue.etat.foreuse.robots.length ? 'ton-attention' : '',
        vers: 'production',
      },
      {
        cle: 'etat',
        valeur: `${nombre(b.etat_base_pct)} %`,
        ton: b.etat_base_pct < 50 ? 'ton-danger' : b.etat_base_pct < 80 ? 'ton-attention' : 'ton-ok',
        vers: 'base',
      },
    ];
  });

  type Alerte = { texte: string; grave: boolean; vers: Ecran };

  const alertes = $derived.by((): Alerte[] => {
    const vue = jeu.vue;
    if (vue === null) return [];
    const b = vue.bilan;
    const liste: Alerte[] = [];
    const a_sec = b.centrale.lignes.some((ligne) => ligne.besoin_combustible && ligne.combustible === null);
    if (a_sec) {
      liste.push({ texte: t.alertes.combustible_vide, grave: true, vers: 'centrale' });
    } else if (b.autonomie_h !== undefined && b.autonomie_h < 2) {
      liste.push({
        texte: remplir(t.alertes.combustible_bas, { duree: duree(b.autonomie_h * 3600) }),
        grave: false,
        vers: 'centrale',
      });
    }
    if (b.alimentation < 0.999) {
      liste.push({
        texte: remplir(t.alertes.energie, { part: nombre(b.alimentation * 100) }),
        grave: true,
        vers: 'centrale',
      });
    }
    if (b.entrepot_bloque) {
      liste.push({ texte: t.alertes.entrepot_bloque, grave: true, vers: 'metropole' });
    } else if (b.entrepot_surcharge_pct > 0) {
      liste.push({ texte: t.alertes.entrepot_surcharge, grave: false, vers: 'entrepot' });
    }
    if (b.robots_actifs < vue.etat.foreuse.robots.length) {
      liste.push({ texte: t.alertes.gpu, grave: false, vers: 'production' });
    }
    if (b.etat_base_pct < 60) {
      liste.push({
        texte: remplir(t.alertes.etat_bas, { pct: nombre(b.etat_base_pct) }),
        grave: b.etat_base_pct < 50,
        vers: 'centrale',
      });
    }
    return liste;
  });
</script>

{#if jeu.phase === 'charge'}
  <p class="etiquette attente" role="status">{t.ouverture}</p>
{:else if jeu.phase === 'panne' || jeu.vue === null}
  <Panneau titre={t.panne_titre}>
    <p class="secondaire">{t.panne_texte}</p>
    <button class="bouton large" onclick={() => void ouvrirBase()}>{t.reessayer}</button>
    <button class="lien-bouton" onclick={quitter} disabled={sortie}>{t.quitter}</button>
  </Panneau>
{:else}
  {@const vue = jeu.vue}
  <div class="jeu">
    <div class="entete">
      <div class="lieu">
        <p class="etiquette">{planetes[jeu.planete] ?? jeu.planete}</p>
        <h1>{jeu.nom}</h1>
      </div>
      <div class="compte">
        <span class="mono secondaire">{moi.pseudo}</span>
        <button class="bouton fantome petit" onclick={quitter} disabled={sortie}>{t.quitter}</button>
      </div>
    </div>

    <div class="collant">
      <ul class="barre" aria-label={t.barre.titre}>
        {#each mesures as mesure (mesure.cle)}
          <li>
            <Lien vers={CHEMINS[mesure.vers]} classe="mesure">
              <span class="libelle">{t.barre[mesure.cle]}</span>
              <span class="valeur mono {mesure.ton}">{mesure.valeur}</span>
            </Lien>
          </li>
        {/each}
      </ul>
    </div>

    <nav class="onglets" aria-label={t.navigation}>
      {#each ECRANS as nom (nom)}
        <Lien vers={CHEMINS[nom]} classe={nom === ecran ? 'onglet actif' : 'onglet'}>
          <Icone trace={ONGLETS[nom]} taille={20} />
          <span>{t.onglets[nom]}</span>
        </Lien>
      {/each}
    </nav>

    {#if alertes.length > 0}
      <ul class="alertes">
        {#each alertes as alerte (alerte.texte)}
          <li class="message {alerte.grave ? 'erreur' : 'alerte'}">
            <Icone trace={SIGNES.alerte} taille={18} couleur={alerte.grave ? 'var(--danger)' : 'var(--attention)'} />
            <span>{alerte.texte}</span>
            {#if alerte.vers !== ecran}
              <Lien vers={CHEMINS[alerte.vers]} classe="voir">{t.alertes.voir}</Lien>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}

    <div class="ecran">
      {#if ecran === 'base'}
        <Base {vue} />
      {:else if ecran === 'centrale'}
        <Centrale {vue} />
      {:else if ecran === 'production'}
        <Production {vue} />
      {:else if ecran === 'entrepot'}
        <Entrepot {vue} />
      {:else if ecran === 'metropole'}
        <Metropole {vue} />
      {:else}
        <Classement />
      {/if}
    </div>
  </div>

  {#if jeu.avis}
    <p class="avis message {jeu.avis.genre}" role="status">{jeu.avis.texte}</p>
  {/if}
{/if}

<style>
  .attente {
    margin: auto;
    animation: pouls 1.4s ease-in-out infinite;
  }
  @keyframes pouls {
    50% {
      opacity: 0.35;
    }
  }

  .jeu {
    width: 100%;
    max-width: 1180px;
    margin: 0 auto;
    display: flex;
    flex-direction: column;
    gap: 1rem;
  }

  .entete {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 1rem;
    flex-wrap: wrap;
  }
  .lieu {
    min-width: 0;
  }
  h1 {
    font-size: clamp(1.35rem, 4vw, 1.9rem);
    letter-spacing: 0.04em;
    text-transform: uppercase;
    overflow-wrap: anywhere;
  }
  .compte {
    display: flex;
    align-items: center;
    gap: 0.9rem;
  }

  /* La barre de ressources reste visible en haut de l'écran. */
  .collant {
    position: sticky;
    top: 0;
    z-index: 5;
    margin: 0 calc(-1 * clamp(0.9rem, 4vw, 2.5rem));
    padding: 0.5rem clamp(0.9rem, 4vw, 2.5rem);
    background: var(--fond);
    border-block: 1px solid var(--lisere);
  }
  .barre {
    list-style: none;
    margin: 0 auto;
    padding: 0;
    max-width: 1180px;
    display: grid;
    grid-template-columns: repeat(6, minmax(0, 1fr));
    gap: 0.4rem 1rem;
  }
  .barre :global(.mesure) {
    display: flex;
    flex-direction: column;
    gap: 0.05rem;
    min-width: 0;
    padding: 0.15rem 0;
    color: var(--texte);
  }
  .barre :global(.mesure:hover) {
    text-decoration: none;
  }
  .barre :global(.mesure:hover .libelle) {
    color: var(--accent);
  }
  .libelle {
    color: var(--secondaire);
    font: 600 0.7rem var(--titre);
    letter-spacing: 0.2em;
    text-transform: uppercase;
    transition: color 0.15s;
  }
  .valeur {
    font-size: 1.02rem;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .onglets {
    display: flex;
    gap: 0.25rem;
    border-bottom: 1px solid var(--lisere);
  }
  .onglets :global(.onglet) {
    display: inline-flex;
    align-items: center;
    gap: 0.5rem;
    min-height: 44px;
    padding: 0 0.95rem;
    border-bottom: 2px solid transparent;
    margin-bottom: -1px;
    color: var(--secondaire);
    font: 600 0.92rem var(--titre);
    letter-spacing: 0.14em;
    text-transform: uppercase;
    transition:
      color 0.15s,
      border-color 0.15s;
  }
  .onglets :global(.onglet:hover) {
    color: var(--texte);
    text-decoration: none;
  }
  .onglets :global(.onglet.actif) {
    color: var(--accent);
    border-bottom-color: var(--accent);
  }

  .alertes {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
  }
  .alertes li {
    display: flex;
    align-items: center;
    gap: 0.6rem;
  }
  .alertes span {
    flex: 1;
    min-width: 0;
  }
  .alertes :global(.voir) {
    font: 600 0.82rem var(--titre);
    letter-spacing: 0.14em;
    text-transform: uppercase;
    padding: 0.4rem 0.2rem;
  }

  .ecran {
    min-width: 0;
  }

  /* Compte rendu d'une action, posé au-dessus du contenu. */
  .avis {
    position: fixed;
    left: 50%;
    bottom: 1.25rem;
    transform: translateX(-50%);
    z-index: 20;
    width: max-content;
    max-width: min(92vw, 520px);
    background: rgba(4, 10, 22, 0.96);
    border: 1px solid var(--lisere-fort);
    border-left-width: 3px;
    box-shadow: 0 8px 30px rgba(0, 0, 0, 0.55);
  }
  .avis.erreur {
    border-left-color: var(--danger);
  }
  .avis.succes {
    border-left-color: var(--ok);
  }

  @media (max-width: 760px) {
    .jeu {
      gap: 0.8rem;
      /* Place pour les onglets collés en bas. */
      padding-bottom: 4.5rem;
    }
    .barre {
      grid-template-columns: repeat(3, minmax(0, 1fr));
      gap: 0.3rem 0.75rem;
    }
    .libelle {
      font-size: 0.64rem;
    }
    .valeur {
      font-size: 0.9rem;
    }
    .onglets {
      position: fixed;
      left: 0;
      right: 0;
      bottom: 0;
      z-index: 10;
      gap: 0;
      border-bottom: 0;
      border-top: 1px solid var(--lisere-fort);
      background: var(--fond);
      padding-bottom: env(safe-area-inset-bottom);
    }
    .onglets :global(.onglet) {
      flex: 1 1 0;
      min-width: 0;
      min-height: 56px;
      flex-direction: column;
      justify-content: center;
      gap: 0.2rem;
      padding: 0.3rem 0;
      margin: 0;
      border-bottom: 0;
      border-top: 2px solid transparent;
      font-size: 0.66rem;
      letter-spacing: 0.02em;
      text-transform: none;
    }
    .onglets :global(.onglet.actif) {
      border-top-color: var(--accent);
    }
    .avis {
      bottom: calc(4.6rem + env(safe-area-inset-bottom));
    }
  }
</style>
