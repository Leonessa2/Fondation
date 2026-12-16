<script lang="ts">
  // Le contenu d'une page de bâtiment (D550, revu en D551), le même sur PC et sur téléphone, en
  // parties bien séparées. Chaque partie a TOUJOURS la même couleur, d'un bâtiment à l'autre, pour
  // qu'on la reconnaisse d'un coup d'œil :
  //   État (couleur de la santé : vert, orange, rouge) : état, activité, énergie, ce qui freine ;
  //   Fonctionnement (bleu) : le rôle et tout ce qu'on y règle (lignes, cases…), en sous-parties
  //                           au même style, séparées par un trait ;
  //   Stockage (violet)     : ce qu'il garde, le poids dans le titre ;
  //   Fiche technique (gris): les chiffres de détail, repliés comme un menu.
  import { A_LIGNES, type Portrait, PRODUCTION, TEINTES } from '../../lib/batiments';
  import { nombre, poids } from '../../lib/format';
  import { TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import { remplir } from '../../lib/format';
  import { echeance } from './institutions';
  import type { VueBase } from '../../types/VueBase';
  import Atelier from './Atelier.svelte';
  import Bloc from './Bloc.svelte';
  import Cases from './Cases.svelte';
  import Chargement from './Chargement.svelte';
  import ContenuEntrepot from './ContenuEntrepot.svelte';
  import Defense from './Defense.svelte';
  import Vague from './Vague.svelte';
  import Drones from './Drones.svelte';
  import EtatBatiment from './EtatBatiment.svelte';
  import Fret from './Fret.svelte';
  import Bourse from './Bourse.svelte';
  import Recherches from './Recherches.svelte';
  import Fusion from './Fusion.svelte';
  import Hangar from './Hangar.svelte';
  import Inventaire from './Inventaire.svelte';
  import Lignes from './Lignes.svelte';
  import LigneFaconneuse from './LigneFaconneuse.svelte';
  import { nbLignesFaconneuse } from '../../lib/faconneuse';
  import Maintenance from './Maintenance.svelte';
  import LignesChantier from './LignesChantier.svelte';
  import Operateurs from './Operateurs.svelte';
  import Raffinage from './Raffinage.svelte';
  import Recyclage from './Recyclage.svelte';
  import Reglage from './Reglage.svelte';
  import ResumeLignes from './ResumeLignes.svelte';
  import Stockage from './Stockage.svelte';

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
  const resume = $derived(onglet === 'fonction' && !toutes && A_LIGNES.includes(portrait.id));
  const voir = (partie: string) => onglet === null || onglet === partie;

  const t = textes.jeu.page_batiment;
  const roles: Record<string, { role: string }> = textes.jeu.batiments;
  const id = $derived(portrait.id);
  const stockage = $derived(vue.batiments.find((b) => b.id === id)?.stockage ?? null);

  /** Les couleurs des parties : les mêmes sur toutes les pages. */
  const FONCTION = '#43d1ff';
  const STOCKAGE = '#b48cff';
  const TECHNIQUE = '#6f88ad';
  /** Couleur de la partie État : celle de la santé du bâtiment. */
  const sante = $derived(
    portrait.statut === 'danger' ? TEINTES.danger.point : portrait.statut === 'attention' ? TEINTES.attention.point : '#5fe0a0',
  );
  const machine = $derived(vue.bilan.machines[id]);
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
{/snippet}
{#snippet stock()}<Stockage {vue} batiment={id} />{/snippet}
{#snippet technique()}<Reglage {vue} {portrait} partie="details" {compact} />{/snippet}
{#snippet fonction()}
      {#if onglet === null}<p class="role">{roles[id].role}</p>{/if}
      <div class="sous-parties">
        {#if resume}
        <ResumeLignes {vue} batiment={id} {ouvrir} />
        {:else if id === 'foreuse'}<Lignes {vue} />{:else if id === 'commandement'}<Operateurs {vue} />{:else}<Cases {vue} batiment={id} />{/if}
        <!-- D1124 : sans onglets (prise en main, téléphone), les lignes de la Façonneuse l'une sous l'autre (règle D869). -->
        {#if id === 'faconneuse' && !resume && seule === null}{#each Array.from({ length: nbLignesFaconneuse(vue.etat.batiments.faconneuse?.niveau ?? 0) }, (_, i) => i) as i (i)}<LigneFaconneuse {vue} seule={i} />{/each}{/if}
        {#if id === 'fonderie' || id === 'faconneuse'}<Atelier {vue} batiment={id} />{/if}
        {#if id === 'chantier' && !resume}<LignesChantier {vue} />{/if}
        {#if id === 'chantier'}<Maintenance {vue} />{/if}
        <!-- D994 : la recherche en cours se réalise au Chantier. -->
        {#if id === 'chantier' && vue.etat.recherche}<p class="recherche-chantier">{remplir(textes.jeu.recherches.en_cours_chantier, { nom: (textes.jeu.recherches.liste as Record<string, { nom: string }>)[vue.etat.recherche.id]?.nom ?? vue.etat.recherche.id, temps: echeance(vue.etat.recherche.fin - vue.maintenant) })}</p>{/if}
        {#if id === 'fusionneur'}<Fusion {vue} />{/if}
        {#if id === 'bourse'}<Bourse {vue} />{/if}
        <!-- D988 : la profondeur et les recherches (Excavation, nappes de la Centrale), en jeu libre. -->
        {#if (id === 'foreuse' || id === 'centrale') && vue.etat.tutoriel >= TUTO.LIBRE}<Recherches {vue} batiment={id} />{/if}
        {#if id === 'spatioport'}<Hangar {vue} />{/if}
        {#if id === 'quai'}<Chargement {vue} />{#if vue.etat.tutoriel >= TUTO.LIBRE}<Fret {vue} />{/if}{/if}
        {#if id === 'perimetre'}<Defense {vue} /><Vague {vue} />{/if}
        {#if id === 'tour_drones'}<Drones />{/if}
        {#if id === 'raffinerie' && !resume}<Raffinage {vue} />{/if}
        {#if id === 'recycleur'}<Recyclage {vue} />{/if}
        <Reglage {vue} {portrait} partie="fonction" {compact} />
        {#if compact && (id === 'perimetre' || PRODUCTION.includes(id))}<Inventaire {vue} batiment={id} />{/if}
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
        {#if id === 'foreuse'}<Lignes {vue} {seule} />{:else if id === 'raffinerie'}<Raffinage {vue} {seule} />{:else if id === 'chantier'}<LignesChantier {vue} {seule} />{:else if id === 'faconneuse'}<LigneFaconneuse {vue} {seule} />{/if}
      </div>
    {/if}
    {#if stockage && voir('stockage')}{@render partie(t.stockage, STOCKAGE, stock, poidsStockage)}{/if}
  {/if}

  {#if voir('niveau')}{@render partie(t.technique, TECHNIQUE, technique, undefined, true)}{/if}
</div>

<style>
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
  .page.onglet .sous-parties > :global(:is(.atelier, .raffinage)),
  .page.onglet :global(.panneau) {
    padding: 20px 28px;
    border: 1px solid rgba(120, 190, 255, 0.16);
    background: rgba(4, 10, 22, 0.8);
    backdrop-filter: blur(12px);
  }
  .page.onglet .sous-parties > :global(* + *) {
    margin-top: 14px;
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
