<script lang="ts">
  // Le contenu d'une page de bâtiment (D550, revu en D551), le même sur PC et sur téléphone, en
  // parties bien séparées. Chaque partie a TOUJOURS la même couleur, d'un bâtiment à l'autre, pour
  // qu'on la reconnaisse d'un coup d'œil :
  //   État (couleur de la santé : vert, orange, rouge) : état, activité, énergie, ce qui freine ;
  //   Fonctionnement (bleu) : le rôle et tout ce qu'on y règle (lignes, cases…), en sous-parties
  //                           au même style, séparées par un trait ;
  //   Stockage (violet)     : ce qu'il garde, le poids dans le titre ;
  //   Fiche technique (gris): les chiffres de détail, repliés comme un menu.
  import { jeu } from '../../lib/base.svelte';
  import { A_LIGNES, type Portrait, PRODUCTION, ARRET, TEINTES } from '../../lib/batiments';
  import { nombre, poids } from '../../lib/format';
  import { coulee, SCENES } from '../../lib/scenes/choix';
  import { TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import { remplir } from '../../lib/format';
  import { echeance } from './institutions';
  import type { VueBase } from '../../types/VueBase';
  import Bras from './Bras.svelte';
  import Fabrique from './Fabrique.svelte';
  import FusionKits from './FusionKits.svelte';
  import BatimentDeLigue from './BatimentDeLigue.svelte';
  import Fonderie from './Fonderie.svelte';
  import Bloc from './Bloc.svelte';
  import Cases from './Cases.svelte';
  import Chargement from './Chargement.svelte';
  import ContenuEntrepot from './ContenuEntrepot.svelte';
  import Defense from './Defense.svelte';
  import Depots from './Depots.svelte';
  import Vague from './Vague.svelte';
  import Etages from './Etages.svelte';
  import EtatBatiment from './EtatBatiment.svelte';
  import Fret from './Fret.svelte';
  import Bourse from './Bourse.svelte';
  import Recherches from './Recherches.svelte';
  import LanceMissiles from './LanceMissiles.svelte';
  import Cuisine from './Cuisine.svelte';
  import Fusion from './Fusion.svelte';
  import Hangar from './Hangar.svelte';
  import Inventaire from './Inventaire.svelte';
  import Lignes from './Lignes.svelte';
  import LigneFaconneuse from './LigneFaconneuse.svelte';
  import { lignesCuisine } from '../../lib/cuisine';
  import { nbLignesFaconneuse } from '../../lib/faconneuse';
  import LignesChantier from './LignesChantier.svelte';
  import Operateurs from './Operateurs.svelte';
  import Quais from './Quais.svelte';
  import Raffinage from './Raffinage.svelte';
  import PageColis from './PageColis.svelte';
  import Rapports from './Rapports.svelte';
  import Recyclage from './Recyclage.svelte';
  import Reglage from './Reglage.svelte';
  import RobxDefense from './RobxDefense.svelte';
  import ResumeLignes from './ResumeLignes.svelte';
  import Stockage from './Stockage.svelte';
  import SceneFonctionnement from './SceneFonctionnement.svelte';

  // `onglet` (D558, PC) : la page a des onglets, on n'affiche que cette partie, sans cadre.
  // D917 : `ouvrir` ouvre un autre onglet (le résumé ouvre la sous-page d'une ligne) ; `toutes` (prise en main, sans
  // onglets) : le Fonctionnement montre toutes les lignes.
  let {
    vue,
    portrait,
    compact = false,
    onglet = null,
    ouvrir = () => {},
    toutes = false,
  }: {
    vue: VueBase;
    portrait: Portrait;
    compact?: boolean;
    onglet?: string | null;
    ouvrir?: (o: string) => void;
    toutes?: boolean;
  } = $props();
  /** D917 : la sous-page d'une ligne (« ligne_0 »…), ou aucune. */
  const seule = $derived(onglet?.startsWith('ligne_') ? Number(onglet.slice(6)) : null);
  /** D917 : le Fonctionnement résume les lignes, chacune a sa sous-page. */
  const resume = $derived(onglet === 'fonction' && !toutes && A_LIGNES.includes(portrait.id) && portrait.id !== 'cuisine');
  const voir = (partie: string) => onglet === null || onglet === partie;

  const t = textes.jeu.page_batiment;
  const roles: Record<string, { role: string }> = textes.jeu.batiments;
  const id = $derived(portrait.id);
  const stockage = $derived(vue.batiments.find((b) => b.id === id)?.stockage ?? null);

  /** Les couleurs des parties : les mêmes sur toutes les pages. */
  const FONCTION = '#43d1ff';
  const STOCKAGE = '#b48cff';
  const TECHNIQUE = '#6f88ad';
  const machine = $derived(vue.bilan.machines[id]);
  /** Couleur de la partie État : celle de la santé du bâtiment. */
  const sante = $derived(
    portrait.statut === 'danger' ? TEINTES.danger.point : portrait.statut === 'attention' ? TEINTES.attention.point : machine && machine.debit_h <= 0 ? ARRET : '#5fe0a0',
  );
  /** D1142 (Lot 21, D1220) : la scène animée en tête du Fonctionnement, pour les bâtiments de la chaîne qui en ont une. */
  // Sur PC, elle est derrière le titre (Batiment.svelte) ; ici, seulement au téléphone, qui n'a pas de bannière.
  const scene = $derived(compact && seule === null && onglet !== 'moules' ? SCENES[id] : undefined);
  /** Le mot d'état, dans le titre de la partie État. */
  const statut = $derived(
    machine && machine.debit_h <= 0 && portrait.statut === 'ok'
      ? t.arret
      : (textes.jeu.reglage.statuts as Record<string, string>)[portrait.statut],
  );
</script>

{#snippet motStatut()}<span style:color={sante}>{statut}</span>{/snippet}
{#snippet poidsStockage()}
  {#if stockage}{poids(stockage.poids_kg)} / {poids(stockage.capacite_kg)} · {nombre(
      stockage.capacite_kg > 0 ? (stockage.poids_kg / stockage.capacite_kg) * 100 : 0,
    )} %{/if}
{/snippet}

{#snippet partie(titre: string, couleur: string, contenu: import('svelte').Snippet, extra?: import('svelte').Snippet, repliable = false)}
  {#if onglet !== null}
    <div class="seule">{@render contenu()}</div>
  {:else if repliable}
    <Bloc {titre} {couleur} repliable ouvert={false}>{@render contenu()}</Bloc>
  {:else}
    <Bloc {titre} {couleur} {extra}>{@render contenu()}</Bloc>
  {/if}
{/snippet}
{#snippet etat()}<EtatBatiment {vue} {portrait} />{/snippet}
{#snippet contenu()}
  {#if onglet === null}<p class="role">{roles[id].role}</p>{/if}
  <!-- Les objets en cartes, sans vente directe (D626) ; pendant la prise en main, seulement ce que l'IA a
       répertorié (D870). -->
  <ContenuEntrepot {vue} />
  <!-- D1234 : au téléphone, la scène après le contenu ; sur PC, elle est derrière le titre. -->
  {#if scene}<SceneFonctionnement cle={scene} />{/if}
{/snippet}
{#snippet stock()}{#if stockage?.entree}<div class="sous-parties"><Stockage {vue} batiment={id} partie="entree" /><Stockage {vue} batiment={id} partie="sortie" /></div>{:else}<Stockage {vue} batiment={id} />{/if}{/snippet}
{#snippet technique()}<Reglage {vue} {portrait} partie="details" {compact} />{/snippet}
{#snippet fonction()}
      {#if onglet === null}<p class="role">{roles[id].role}</p>{/if}
      <div class="sous-parties">
        {#if id === 'chantier'}
          <!-- D1432 (B-CHA), D2001 : la maintenance d'abord, puis les lignes d'équipement. -->
          {#if resume}<LignesChantier {vue} seule="maintenance" />{/if}
          <!-- D2082 : les Robx de la défense : creuser, monter, fabriquer les pièges. -->
          <RobxDefense {vue} />
          <!-- D994 : la recherche en cours se réalise au Chantier. -->
          {#if vue.etat.recherche}<p class="recherche-chantier">{remplir(textes.jeu.recherches.en_cours_chantier, { nom: (textes.jeu.recherches.liste as Record<string, { nom: string }>)[vue.etat.recherche.id]?.nom ?? vue.etat.recherche.id, temps: echeance(vue.etat.recherche.fin - vue.maintenant) })}</p>{/if}
        {/if}
        <!-- D1607 : l'Assembleuse et le Constructeur disent leur commande et leur file dans leur écran ; D1610 : la
             Façonneuse aussi (son carnet de plans), avec ses lignes dessous. -->
        {#if id === 'faconneuse' || id === 'assembleuse' || id === 'constructeur'}<Fabrique {vue} batiment={id} />{/if}
        {#if id === 'assembleuse' || id === 'constructeur'}<!-- pas de lignes -->
        {:else if resume}
        <ResumeLignes {vue} batiment={id} {ouvrir} />
        {:else if id === 'foreuse'}<Lignes {vue} />{:else if id === 'commandement'}<Operateurs {vue} />{:else if id === 'cuisine'}<Cuisine {vue} partie="fonction" ouvrir={(o) => ouvrir(o === 'stockage' ? 'denrees' : o)} />{:else}<Cases {vue} batiment={id} />{/if}
        <!-- D1124 : sans onglets (prise en main, téléphone), les lignes de la Façonneuse l'une sous l'autre (règle D869). -->
        {#if id === 'faconneuse' && !resume && seule === null}{#each Array.from({ length: nbLignesFaconneuse(vue.etat.batiments.faconneuse?.niveau ?? 0) }, (_, i) => i) as i (i)}<LigneFaconneuse {vue} seule={i} />{/each}{/if}
        <!-- D1433 : la Cuisine sans onglets (téléphone) : ses lignes, son livre, ses denrées l'un sous l'autre. -->
        {#if id === 'cuisine' && onglet === null}
          {#each Array.from({ length: lignesCuisine(vue.etat.batiments.cuisine?.niveau ?? 0) }, (_, i) => i) as i (i)}<Cuisine {vue} partie={i} {ouvrir} />{/each}
          <Cuisine {vue} partie="livre" {ouvrir} /><Cuisine {vue} partie="stockage" {ouvrir} />
        {/if}
        {#if id === 'fonderie'}
          <Fonderie {vue} partie="fonction" />
          {#if onglet === null}<Fonderie {vue} partie="moules" />{/if}
        {/if}
        <!-- D1149 : les anciens assemblages de la Façonneuse sont à l'Assembleuse. -->
        {#if id === 'chantier' && !resume}<LignesChantier {vue} />{/if}
        {#if id === 'fusionneur'}<FusionKits {vue} /><Fusion {vue} />{/if}
        {#if id === 'bourse'}<Bourse {vue} />{/if}
        {#if id === 'lance_missiles'}<LanceMissiles {vue} />{/if}
        <!-- D988 : les recherches (nappes de la Centrale, Labo), en jeu libre. D1557 (Preda, 23/12) : celles de
             l'Excavation sont dans son onglet Niveau. -->
        {#if (id === 'centrale' || id === 'labo') && vue.etat.tutoriel >= TUTO.LIBRE}<Recherches {vue} batiment={id} />{/if}
        {#if id === 'spatioport'}<Hangar {vue} />{/if}
        {#if id === 'quai'}{#if vue.etat.tutoriel >= TUTO.LIBRE}<Quais {vue} {ouvrir} toutes={onglet === null} />{/if}<Depots {vue} /><Chargement {vue} />{#if vue.etat.tutoriel >= TUTO.LIBRE}<Fret {vue} />{/if}{/if}
        {#if id === 'caserne' || id === 'radar' || (id === 'gare' && vue.etat.ligue !== 'logistic')}<BatimentDeLigue {vue} batiment={id} planete={jeu.planete} />{/if}
        <!-- D1403 : le train du Logisticien et ses commandes, à sa Gare. -->
        {#if id === 'gare' && vue.etat.tutoriel >= TUTO.LIBRE}<Fret {vue} lieu="gare" partie={onglet} />{/if}
        <!-- D1432 (B-PER) : d'abord la prochaine vague et si la base est prête, puis les tourelles et le bouclier. -->
        {#if id === 'perimetre'}<Vague {vue} /><Defense {vue} />{#if onglet === null}<Rapports {vue} subis />{/if}{/if}
        {#if id === 'raffinerie' && !resume}<Raffinage {vue} />{/if}
        <!-- D1612 : la Raffinerie se recharge seule avec un Bras chargeur. -->
        {#if id === 'raffinerie' && vue.etat.tutoriel >= TUTO.LIBRE}<div class="bras-raffinerie"><Bras {vue} batiment="raffinerie" /><small>{textes.jeu.modules.aides.raffinerie}</small></div>{/if}
        {#if id === 'recycleur'}<Recyclage {vue} />{/if}
        <Reglage {vue} {portrait} partie="fonction" {compact} />
        {#if compact && onglet === null && (id === 'perimetre' || PRODUCTION.includes(id))}<Inventaire {vue} batiment={id} />{/if}
        <!-- D1432 (P1f) : la scène animée après les commandes. `{#key}` : une scène par bâtiment ; sans lui, l'Assembleuse
             ouverte depuis la Fonderie en gardait la coulée (B-ASS). -->
        {#if scene}
          {#key scene}
            <SceneFonctionnement cle={scene} moule={coulee(vue).moule} metal={coulee(vue).metal} />
          {/key}
        {/if}
      </div>
{/snippet}

<div class="page" class:onglet={onglet !== null}>
  <!-- Avec des onglets (D568), l'état complet est dans l'onglet Niveau ; le résumé est sous le nom. -->
  {#if onglet === null || onglet === 'niveau'}{@render partie(t.etat, sante, etat, motStatut)}{/if}

  {#if id === 'entrepot'}
    <!-- L'Entrepôt n'a rien à régler : son contenu est son fonctionnement. -->
    {#if voir('contenu')}{@render partie(t.contenu, STOCKAGE, contenu)}{/if}
  {:else}
    {#if voir('fonction')}{@render partie(t.fonctionnement, FONCTION, fonction)}{/if}
    {#if seule !== null}
      <!-- D917 : la sous-page d'une ligne. -->
      <div class="seule sous-parties">
        {#if id === 'foreuse'}<Lignes {vue} {seule} />{:else if id === 'raffinerie'}<Raffinage {vue} {seule} />{:else if id === 'chantier'}<LignesChantier {vue} {seule} />{:else if id === 'faconneuse'}<LigneFaconneuse {vue} {seule} />{:else if id === 'cuisine'}<Cuisine {vue} partie={seule} {ouvrir} />{:else if id === 'quai'}<Quais {vue} {seule} />{/if}
      </div>
    {/if}
    {#if id === 'gare' && (onglet === 'ravitailler' || onglet === 'fret')}<div class="seule"><Fret {vue} lieu="gare" partie={onglet} /></div>{/if}
    {#if id === 'cuisine' && (onglet === 'livre' || onglet === 'denrees')}<div class="seule sous-parties"><Cuisine {vue} partie={onglet === 'livre' ? 'livre' : 'stockage'} {ouvrir} /></div>{/if}
    <!-- D1651 : le sous-sol de la colonie : l'étage en chantier et le mécha. -->
    {#if id === 'foreuse' && voir('etages') && vue.etat.tutoriel >= TUTO.LIBRE}<div class="seule"><Etages {vue} {ouvrir} /></div>{/if}
    <!-- D1475 (Preda : « dans Périmètre, fais une sous-page Rapport pour y mettre toutes les attaques subies »). -->
    <!-- D1864 : les colis, au Chantier ; au téléphone, à la suite. -->
    {#if id === 'chantier' && voir('colis') && vue.etat.tutoriel >= TUTO.LIBRE}<div class="seule colis"><PageColis {vue} /></div>{/if}
    {#if id === 'perimetre' && onglet === 'rapports'}<div class="seule"><Rapports {vue} subis /></div>{/if}
    {#if id === 'fonderie' && onglet === 'moules'}<div class="seule sous-parties"><Fonderie {vue} partie="moules" /></div>{/if}
    {#if stockage && voir('stockage') && !(id === 'perimetre' && vue.etat.tutoriel >= TUTO.LIBRE)}{@render partie(t.stockage, STOCKAGE, stock, poidsStockage)}{/if}
  {/if}

  {#if voir('niveau')}{@render partie(t.technique, TECHNIQUE, technique, undefined, true)}{/if}
  {#if id === 'foreuse' && voir('niveau') && vue.etat.tutoriel >= TUTO.LIBRE}<div class="seule sous-parties"><Recherches {vue} batiment="foreuse" /></div>{/if}
  <!-- D1148 (maquette de l'atelier) : à la Façonneuse, les lignes que débloque chaque niveau. -->
  {#if id === 'faconneuse' && onglet === 'niveau'}
    {@const niveau = vue.etat.batiments.faconneuse?.niveau ?? 0}
    <div class="seule">
      <p class="lignes-niveaux-t">{t.lignes_par_niveau}</p>
      <div class="lignes-niveaux">
        {#each Array.from({ length: 11 }, (_, i) => i) as i (i)}
          <span class:ouverte={nbLignesFaconneuse(niveau) > i}>
            <b>{remplir(t.ligne_n, { n: i + 1 })}</b>{i === 0 ? t.a_la_construction : remplir(t.au_niveau, { n: i * 10 })}
          </span>
        {/each}
      </div>
    </div>
  {/if}
</div>

<style>
  .lignes-niveaux-t {
    margin: 12px 0 8px;
    color: #8fa6c2;
    font-size: 13px;
  }
  .lignes-niveaux {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 6px;
    max-width: 760px;
  }
  .lignes-niveaux span {
    display: flex;
    flex-direction: column;
    padding: 8px 12px;
    font-size: 12px;
    color: #6f86a3;
    border: 1px solid rgba(120, 190, 255, 0.12);
    background: rgba(4, 10, 22, 0.6);
  }
  .lignes-niveaux span.ouverte {
    color: #8fb0d3;
    border-color: rgba(67, 209, 255, 0.45);
  }
  .lignes-niveaux b {
    font: 600 11px var(--titre);
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: #cfe6f5;
  }
  .recherche-chantier {
    margin: 10px 0 0;
    padding: 8px 12px;
    border-left: 3px solid #3ec8ff;
    background: rgba(62, 200, 255, 0.06);
    color: #cfe6f5;
    font-size: 13px;
  }
  .page {
    display: flex;
    flex-direction: column;
    gap: 14px;
    max-width: 900px;
  }
  /* Sur la page aérée (D565) : des blocs simples, sans largeur maximale. */
  .page.onglet {
    display: block;
    max-width: none;
  }
  .page.onglet > :global(* + *) {
    margin-top: 14px;
  }
  .page.onglet .seule {
    display: block;
  }
  .page.onglet .seule > :global(* + *) {
    margin-top: 12px;
  }
  /* Sur PC, les circuits (D589) sont des panneaux comme sur la maquette v4. */
  .bras-raffinerie {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 14px;
    font-size: 14px;
    color: #8fb0d3;
  }
  .page.onglet .sous-parties > :global(:is(.atelier, .raffinage, .recherches, .lance)),
  .page.onglet :global(.panneau) {
    padding: 20px 28px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(4, 10, 22, 0.8);
    backdrop-filter: blur(12px);
  }
  :global(.fd.etroit) .page.onglet .sous-parties > :global(:is(.recherches, .lance)) {
    padding: 14px 12px;
  }
  .page.onglet .sous-parties > :global(* + *) {
    margin-top: 14px;
  }
  /* La commande en cours et sa file ont déjà leur cadre. */
  .page.onglet .sous-parties > :global(.enveloppe) {
    padding: 0;
    border: 0;
  }
  .page.onglet .sous-parties > :global(.verrou) {
    padding: 12px 24px;
    border: 1px dashed rgba(120, 190, 255, 0.2);
  }
  .seule {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .role {
    font-size: 14px;
    color: #c9dbef;
  }
  /* Les sous-parties du Fonctionnement (Opérateur, Personnel, Lignes, Hangar…) : le même titre,
     pas de cadre en plus, un trait entre elles. Les vides ne comptent pas. */
  .sous-parties {
    display: flex;
    flex-direction: column;
  }
  .sous-parties > :global(*:not(:empty)) {
    padding: 14px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.12);
  }
  .sous-parties > :global(*:not(:empty):last-child) {
    padding-bottom: 0;
  }
  .sous-parties :global(:is(.operateur, .maintenance)) {
    padding-inline: 0;
    border-width: 1px 0 0;
    background: none;
  }
  .sous-parties :global(:is(.operateur, .maintenance, .chargement) > h3),
  .sous-parties :global(.tete .titre) {
    margin: 0;
    font: 700 12px var(--titre);
    letter-spacing: 3px;
    color: #e8f3ff;
    text-transform: uppercase;
  }
</style>
