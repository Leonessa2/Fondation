<script lang="ts">
  // La vue Composant sur téléphone (maquette MobileGestion) : les lieux, les onglets de famille,
  // puis un accordéon par bâtiment — un seul ouvert à la fois, avec son contenu complet.
  import { untrack } from 'svelte';
  import { jeu } from '../../lib/base.svelte';
  import { nouveaux } from '../../lib/rapports.svelte';
  import { alertes, couleurEtat, nomFamille, ORDRE_FAMILLES, portraits, TEINTES } from '../../lib/batiments';
  import { CHEMIN_RESUME, cheminBatiment } from '../../lib/ecrans';
  import { aller, arrivee } from '../../lib/etat.svelte';
  import { nombre, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { BATIMENTS, SIGNES } from '../../lib/icones';
  import { BANNIERES, IMAGES } from '../../lib/images';
  import Lien from '../../lib/Lien.svelte';
  import { ongletVisible, resume } from '../../lib/onglets.svelte';
  import { batimentCache, batimentVise, pret, statutDebut, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { VueBase } from '../../types/VueBase';
  import Batiment from './Batiment.svelte';
  import BatimentAbsent from './BatimentAbsent.svelte';
  import ActionDebut from './ActionDebut.svelte';
  import Debut from './Debut.svelte';
  import Carnet from './Carnet.svelte';
  import Horde from './Horde.svelte';
  import Resume from './Resume.svelte';
  import Travaux from './Travaux.svelte';

  let { vue, batiment }: { vue: VueBase; batiment: IdBatiment | null } = $props();

  const t = textes.jeu.composant;
  const aFaire = $derived(alertes(vue));
  const nCombats = $derived(nouveaux(vue).length);

  // Prise en main (D529) : lieux et pages s'ouvrent un à un ; ce que l'IA montre clignote.
  const etape = $derived(vue.etat.tutoriel);
  const debut = $derived(etape < TUTO.LIBRE);
  const parle = $derived(!pret());
  const vise = $derived(parle ? null : batimentVise(etape));
  // Un bâtiment n'apparaît qu'au message où l'IA l'annonce (D531).
  const cache = $derived(debut ? batimentCache(etape) : null);
  const liste = $derived(portraits(vue, jeu.catalogue!).filter((p) => p.id !== cache));
  const familleVisee = $derived(liste.find((p) => p.id === vise)?.famille ?? null);
  const familles = $derived(ORDRE_FAMILLES.filter((famille) => liste.some((p) => p.famille === famille)));
  const ouvert = $derived(batiment === null ? null : (liste.find((p) => p.id === batiment) ?? null));

  /** L'onglet choisi à la main ; un bâtiment ouvert impose le sien. */
  let choisie = $state<string | null>(null);
  const famille = $derived(ouvert?.famille ?? choisie);
  const visibles = $derived(liste.filter((p) => p.famille === famille));
  $effect(() => {
    if (ouvert) choisie = ouvert.famille;
  });

  // D1459 : « À moi de jouer » et l'attaque annoncée ramènent au Résumé, même quand un autre onglet était ouvert.
  $effect(() => {
    if (resume.demandes > 0) choisie = null;
  });

  // D1432 : le bâtiment ouvert vient en haut de l'écran, sous les onglets.
  let cadreListe = $state<HTMLElement | null>(null);
  $effect(() => {
    if (batiment === null || debut || arrivee.parRetour) return;
    requestAnimationFrame(() => cadreListe?.querySelector('article.deplie')?.scrollIntoView({ block: 'start' }));
  });

  // D1505 : la prise en main finie (ou passée), la base s'ouvre sur son Résumé, pas sur le dernier bâtiment montré.
  let etaitDebut = untrack(() => debut);
  $effect(() => {
    if (etaitDebut && !debut) choisie = null;
    etaitDebut = debut;
  });

  /** D1505 : le signe de chaque famille : celui de son bâtiment le plus connu. */
  const SIGNE: Record<string, IdBatiment> = {
    essentiel: 'commandement',
    logistique: 'entrepot',
    production: 'foreuse',
    industrie: 'fonderie',
    craft: 'chantier',
    flottes: 'spatioport',
    defense: 'perimetre',
  };
  /** Ce qui ne va pas dans une famille se voit sur son onglet. */
  const souci = (nom: string) => (debut ? null : (['danger', 'attention'] as const).find((s) => liste.some((p) => p.famille === nom && p.statut === s)) ?? null);

  function choisir(nom: string | null) {
    choisie = nom;
    // Pendant la prise en main il n'y a pas de résumé : on ouvre le premier bâtiment de la famille.
    const siens = liste.filter((p) => p.famille === nom);
    const premier = siens[0];
    // D1505 : une famille d'un seul bâtiment l'ouvre tout de suite.
    if (premier && (debut || siens.length === 1)) aller(cheminBatiment(premier.id));
    else if (batiment !== null) aller(CHEMIN_RESUME);
  }
</script>

<div class="mobile">
  <nav class="onglets" aria-label={t.batiments} use:ongletVisible={famille}>
    {#if !debut}
      <button class="onglet" class:actif={famille === null} onclick={() => choisir(null)}><Icone trace={SIGNES.resume} taille={18} /><span>{t.resume}</span></button>
    {/if}
    {#each familles as nom (nom)}
      <button
        class="onglet"
        class:actif={famille === nom}
        class:clignote={nom === familleVisee && nom !== famille}
        onclick={() => choisir(nom)}
      >
        <Icone trace={BATIMENTS[SIGNE[nom]].trace} taille={18} />
        <span>{nomFamille(nom)}</span>
        {#if souci(nom)}<i class="point" style:background={TEINTES[souci(nom)!].point}></i>{/if}
      </button>
    {/each}
  </nav>

  <div class="liste" bind:this={cadreListe}>
    {#if batiment !== null && ouvert === null && !debut}<BatimentAbsent {batiment} />{/if}
    {#if famille === null}
      <!-- D1432 : « À faire » d'abord ; le carnet vient après. -->
      <!-- D1505 : la base en image, son nom et son état, avant le reste. -->
      <header class="accueil">
        <img src={IMAGES.base} alt="" />
        <h2>{jeu.nom}</h2>
        <p><span class="point" style:background={aFaire.length === 0 ? (nCombats > 0 ? '#43d1ff' : '#5fe0a0') : aFaire.some((a) => a.grave) ? '#ff6b6b' : '#ffb547'}></span>{aFaire.length === 0 ? (nCombats === 0 ? t.rien_a_signaler : nCombats === 1 ? t.un_combat : remplir(t.n_combats, { n: nCombats })) : aFaire.length === 1 ? t.une_alerte : remplir(t.alertes, { n: aFaire.length })}</p>
      </header>
      <Horde {vue} />
      <Resume {vue}><Carnet {vue} /></Resume>
    {:else}
      {#each visibles as p (p.id)}
        {@const deplie = p.id === batiment}
        {@const eteint = debut ? statutDebut(etape, p.id) : null}
        {@const teinte = eteint ? (eteint.ok ? { ...TEINTES.ok, texte: '#5fe0a0' } : TEINTES.attention) : TEINTES[p.statut]}
        <article class:deplie>
          <Lien
            vers={cheminBatiment(deplie && !debut ? null : p.id)}
            classe={p.id === vise && !deplie ? 'tete clignote' : 'tete'}
          >
            {#if BANNIERES[p.id]}
              <img src={BANNIERES[p.id]} alt="" />
            {:else}
              <span class="sans-image">
                <Icone trace={BATIMENTS[p.id].trace} couleur={BATIMENTS[p.id].couleur} taille={28} />
              </span>
            {/if}
            <span class="corps">
              <span class="nom">{p.nom} <span class="niv">{remplir(t.niv_court, { n: p.niveau })}</span></span>
              <span class="role" style:color={teinte.texte}>{eteint?.texte ?? p.texte}</span>
              {#if !debut}
              <span class="etat">
                <span class="fil"><span style:width="{Math.min(100, p.etat)}%" style:background={couleurEtat(p.etat)}></span></span>
                <span class="pct">{nombre(p.etat)} %</span>
              </span>
              {/if}
            </span>
            <span class="chiffre">
              {#if !debut}{p.chiffre}<small>{p.unite}</small>{/if}
              <Icone trace={deplie ? SIGNES.haut : SIGNES.bas} taille={16} />
            </span>
          </Lien>

          {#if deplie}
            <div class="dedans">
              {#if debut}
                {#if !(etape === TUTO.RETAPER && p.id === batimentVise(etape))}
                  <ActionDebut {vue} batiment={p.id} />
                {:else}
                  <Travaux fiche={p.fiche} vise={etape === TUTO.RETAPER && !parle && p.id === batimentVise(etape)} />
                {/if}
                <Debut {vue} batiment={p.id} compact />
              {:else}
                <!-- D1429, D1432 : les onglets du PC, dans l'accordéon. -->
                <Batiment {vue} portrait={p} compact />
              {/if}
            </div>
          {/if}
        </article>
      {/each}
    {/if}
  </div>
</div>

<style>
  .mobile {
    display: flex;
    flex-direction: column;
    min-height: 100%;
    background: rgba(2, 6, 14, 0.55);
  }

  /* Onglets de famille. */
  .onglets {
    position: sticky;
    top: 0;
    z-index: 4;
    display: flex;
    overflow-x: auto;
    scrollbar-width: none;
    background: #02060e;
    border-block: 1px solid rgba(120, 190, 255, 0.12);
  }
  /* D1505 : tous les onglets tiennent dans la largeur, un signe et un nom chacun. */
  .onglet {
    position: relative;
    flex: 1 0 auto;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 3px;
    height: 52px;
    padding: 0 3px;
    border: 0;
    border-bottom: 2px solid transparent;
    background: transparent;
    cursor: pointer;
    color: #8fb0d3;
    font: 600 12px var(--titre);
    white-space: nowrap;
  }
  .onglet.actif {
    border-bottom-color: #43d1ff;
    background: linear-gradient(0deg, rgba(67, 209, 255, 0.16), transparent);
    color: #e8f3ff;
  }
  .point {
    width: 7px;
    height: 7px;
    border-radius: 50%;
  }
  .onglet .point {
    position: absolute;
    top: 6px;
    left: calc(50% + 10px);
  }
  .accueil {
    position: relative;
    display: flex;
    flex-direction: column;
    justify-content: flex-end;
    gap: 2px;
    min-height: 168px;
    margin: -10px -10px 0;
    padding: 12px;
    isolation: isolate;
    overflow: hidden;
  }
  .accueil img {
    position: absolute;
    inset: 0;
    z-index: -2;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .accueil::before {
    content: '';
    position: absolute;
    inset: 0;
    z-index: -1;
    background: linear-gradient(180deg, rgba(2, 6, 14, 0.35), transparent 35%, rgba(2, 6, 14, 0.94));
  }
  .accueil h2 {
    font: 700 24px/1.1 var(--titre);
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: #fff;
    overflow-wrap: anywhere;
  }
  .accueil p {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 13.5px;
    color: #dcebfb;
  }

  .liste {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px 10px 24px;
  }
  article {
    scroll-margin-top: 58px;
    background: rgba(4, 10, 22, 0.82);
    border: 1px solid rgba(120, 190, 255, 0.16);
  }
  article.deplie {
    border-color: rgba(67, 209, 255, 0.45);
  }
  article :global(.tete) {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 10px 8px 8px;
    color: #c9dbef;
  }
  article :global(.tete img),
  .sans-image {
    width: 54px;
    height: 54px;
    flex: none;
    object-fit: cover;
  }
  .sans-image {
    display: grid;
    place-items: center;
    background: rgba(120, 190, 255, 0.06);
  }
  .corps {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .nom {
    font: 700 15px var(--titre);
    letter-spacing: 1.5px;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .niv {
    font: 12px var(--mono);
    letter-spacing: 0;
    color: #43d1ff;
    text-transform: none;
  }
  .role {
    font-size: 12px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .etat {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .etat .fil {
    flex: 1;
    height: 4px;
  }
  .pct {
    font: 12px var(--mono);
    color: #8fb0d3;
  }
  .chiffre {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 2px;
    font: 15px var(--mono);
    color: #e8f3ff;
    white-space: nowrap;
  }
  .chiffre small {
    font-size: 12px;
    color: #8fb0d3;
  }
  .dedans {
    display: flex;
    flex-direction: column;
    gap: 14px;
    padding: 10px 10px 14px;
    border-top: 1px solid rgba(120, 190, 255, 0.12);
  }
</style>
