<script lang="ts">
  // La vue Composant sur téléphone (maquette MobileGestion) : les lieux, les onglets de famille,
  // puis un accordéon par bâtiment — un seul ouvert à la fois, avec son contenu complet.
  import { jeu } from '../../lib/base.svelte';
  import { couleurEtat, nomFamille, ORDRE_FAMILLES, portraits, TEINTES } from '../../lib/batiments';
  import { CHEMIN_METROPOLE, CHEMIN_RESUME, cheminBatiment, cheminFlotte } from '../../lib/ecrans';
  import { nomFlotte } from '../../lib/flottes';
  import { aller } from '../../lib/etat.svelte';
  import { nombre, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { BATIMENTS, SIGNES } from '../../lib/icones';
  import { BANNIERES, IMAGES } from '../../lib/images';
  import Lien from '../../lib/Lien.svelte';
  import { ui } from '../../lib/interface.svelte';
  import { villesConnues } from '../../lib/villes';
  import { batimentCache, batimentVise, choixVille, flottesOuvertes, flotteVisee, metropoleVisee, pret, statutDebut, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { VueBase } from '../../types/VueBase';
  import Cases from './Cases.svelte';
  import Centrale from './Centrale.svelte';
  import Chargement from './Chargement.svelte';
  import Stockage from './Stockage.svelte';
  import ActionDebut from './ActionDebut.svelte';
  import Debut from './Debut.svelte';
  import Defense from './Defense.svelte';
  import Hangar from './Hangar.svelte';
  import Inventaire from './Inventaire.svelte';
  import Maintenance from './Maintenance.svelte';
  import PremiersPas from './PremiersPas.svelte';
  import Raffinage from './Raffinage.svelte';
  import Reglage from './Reglage.svelte';
  import Resume from './Resume.svelte';
  import Operateur from './Operateur.svelte';
  import Travaux from './Travaux.svelte';
  import Villes from './Villes.svelte';

  let { vue, batiment }: { vue: VueBase; batiment: IdBatiment | null } = $props();

  const t = textes.jeu.composant;
  const cadre = textes.jeu.cadre;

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

  // L'IA envoie le joueur à la Métropole : on ramène les lieux sous ses yeux s'il a fait défiler la page.
  let lieux = $state<HTMLElement | null>(null);
  const viseMetropole = $derived(metropoleVisee(etape) && !parle);
  $effect(() => {
    if (viseMetropole) lieux?.scrollIntoView({ block: 'center' });
  });

  function choisir(nom: string | null) {
    choisie = nom;
    // Pendant la prise en main il n'y a pas de résumé : on ouvre le premier bâtiment de la famille.
    const premier = liste.find((p) => p.famille === nom);
    if (debut && premier) aller(cheminBatiment(premier.id));
    else if (batiment !== null) aller(CHEMIN_RESUME);
  }
</script>

<div class="mobile">
  <nav class="lieux" bind:this={lieux} aria-label={cadre.lieux}>
    <span class="lieu actif"><img src={IMAGES.base} alt="" />{cadre.base}</span>
    {#if flottesOuvertes(etape)}
      <Lien vers={cheminFlotte(0)} classe={flotteVisee(etape) ? 'lieu flotte clignote' : 'lieu flotte'}>
        {nomFlotte(vue, 0)}
      </Lien>
    {/if}
    {#if etape > TUTO.OUVRIR_METROPOLE || (etape === TUTO.OUVRIR_METROPOLE && !parle)}
      <Lien vers={CHEMIN_METROPOLE} classe={viseMetropole && !choixVille() ? 'lieu clignote' : 'lieu'}>
        <img src={IMAGES.metropole} alt="" />{cadre.metro}
      </Lien>
      {#if villesConnues(vue).length > 1}
        <button
          class="deplier"
          class:clignote={choixVille() && !ui.villes}
          aria-label={textes.jeu.villes_liste.ouvrir}
          aria-expanded={ui.villes}
          onclick={() => (ui.villes = !ui.villes)}
        >
          <Icone trace={ui.villes ? SIGNES.haut : SIGNES.bas} taille={18} />
        </button>
      {/if}
    {/if}
  </nav>
  {#if ui.villes}<div class="villes"><Villes {vue} /></div>{/if}

  <nav class="onglets" aria-label={t.batiments}>
    {#if !debut}
      <button class="onglet" class:actif={famille === null} onclick={() => choisir(null)}>{t.resume}</button>
    {/if}
    {#each familles as nom (nom)}
      <button
        class="onglet"
        class:actif={famille === nom}
        class:clignote={nom === familleVisee && nom !== famille}
        onclick={() => choisir(nom)}
      >
        {nomFamille(nom)}
      </button>
    {/each}
  </nav>

  <div class="liste">
    {#if famille === null}
      <PremiersPas {vue} />
      <Resume {vue} />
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
                {#if !(etape === TUTO.RETAPER && p.id === 'foreuse')}
                  <ActionDebut {vue} batiment={p.id} />
                {:else}
                  <Travaux fiche={p.fiche} vise={etape === TUTO.RETAPER && !parle && p.id === batimentVise(etape)} />
                {/if}
                <Debut {vue} batiment={p.id} compact />
              {:else}
              <Travaux fiche={p.fiche} />
              {#if p.id === 'centrale'}
                <Centrale {vue} compact />
              {:else}
                {#if p.id !== 'entrepot'}<Stockage {vue} batiment={p.id} />{/if}
                {#if p.id === 'commandement'}<Operateur {vue} />{/if}
                <Cases {vue} batiment={p.id} />
                {#if p.id === 'commandement'}<Maintenance {vue} />{/if}
                {#if p.id === 'spatioport'}<Hangar {vue} />{/if}
                {#if p.id === 'quai'}<Chargement {vue} />{/if}
                {#if p.id === 'perimetre'}<Defense {vue} />{/if}
                {#if p.id === 'raffinerie'}<Raffinage />{/if}
                {#if p.id === 'perimetre' || p.id === 'raffinerie'}<Inventaire {vue} batiment={p.id} />{/if}
                {#if p.id === 'entrepot'}
                  <Inventaire {vue} batiment={p.id} grand />
                {/if}
                <Reglage {vue} portrait={p} compact />
              {/if}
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

  /* Les lieux du joueur (le rail de gauche du PC, couché). */
  .lieux {
    display: flex;
    gap: 6px;
    padding: 8px 10px;
  }
  .lieux :global(.lieu),
  .lieu {
    flex: 1 1 0;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 8px;
    height: 44px;
    padding-right: 6px;
    border: 1px solid rgba(120, 190, 255, 0.2);
    background: rgba(4, 10, 22, 0.7);
    color: #c9dbef;
    font: 700 11px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
    overflow: hidden;
  }
  .lieux :global(.lieu img),
  .lieu img {
    width: 42px;
    height: 42px;
    flex: none;
    object-fit: cover;
  }
  .lieux :global(.lieu.flotte) {
    justify-content: center;
    padding: 0 6px;
  }
  .lieu.actif {
    border-color: #43d1ff;
    color: #e8f3ff;
    box-shadow: inset 3px 0 0 #43d1ff;
  }

  .deplier {
    flex: none;
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    border: 1px solid rgba(120, 190, 255, 0.2);
    background: rgba(4, 10, 22, 0.7);
    color: #e8f3ff;
    cursor: pointer;
  }
  .villes {
    padding: 0 10px 8px;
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
  .onglet {
    flex: none;
    height: 40px;
    padding: 0 14px;
    border: 0;
    border-bottom: 2px solid transparent;
    background: transparent;
    cursor: pointer;
    color: #8fb0d3;
    font: 700 12px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
    white-space: nowrap;
  }
  .onglet.actif {
    border-bottom-color: #43d1ff;
    color: #e8f3ff;
  }

  .liste {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px 10px 24px;
  }
  article {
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
    font-size: 11px;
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
    font: 10px var(--mono);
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
    font-size: 10px;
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
