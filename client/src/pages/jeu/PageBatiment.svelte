<script lang="ts">
  // Le contenu d'une page de bâtiment (D550, revu en D551), le même sur PC et sur téléphone, en
  // parties bien séparées. Chaque partie a TOUJOURS la même couleur, d'un bâtiment à l'autre, pour
  // qu'on la reconnaisse d'un coup d'œil :
  //   État (couleur de la santé : vert, orange, rouge) : état, activité, énergie, ce qui freine ;
  //   Fonctionnement (bleu) : le rôle et tout ce qu'on y règle (lignes, cases…), en sous-parties
  //                           au même style, séparées par un trait ;
  //   Stockage (violet)     : ce qu'il garde, le poids dans le titre ;
  //   Fiche technique (gris): les chiffres de détail, repliés comme un menu.
  import { type Portrait, TEINTES } from '../../lib/batiments';
  import { nombre, poids } from '../../lib/format';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import Bloc from './Bloc.svelte';
  import Cases from './Cases.svelte';
  import Chargement from './Chargement.svelte';
  import Defense from './Defense.svelte';
  import EtatBatiment from './EtatBatiment.svelte';
  import Hangar from './Hangar.svelte';
  import Inventaire from './Inventaire.svelte';
  import Lignes from './Lignes.svelte';
  import Maintenance from './Maintenance.svelte';
  import Operateur from './Operateur.svelte';
  import Raffinage from './Raffinage.svelte';
  import Recyclage from './Recyclage.svelte';
  import Reglage from './Reglage.svelte';
  import Stockage from './Stockage.svelte';

  // `onglet` (D558, PC) : la page a des onglets, on n'affiche que cette partie, sans cadre.
  let {
    vue,
    portrait,
    compact = false,
    onglet = null,
  }: { vue: VueBase; portrait: Portrait; compact?: boolean; onglet?: string | null } = $props();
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
  <p class="role">{roles[id].role}</p>
  <Inventaire {vue} batiment={id} grand />
{/snippet}
{#snippet stock()}<Stockage {vue} batiment={id} />{/snippet}
{#snippet technique()}<Reglage {vue} {portrait} partie="details" {compact} />{/snippet}
{#snippet fonction()}
      <p class="role">{roles[id].role}</p>
      <div class="sous-parties">
        {#if id === 'commandement'}<Operateur {vue} />{/if}
        {#if id === 'foreuse'}<Lignes {vue} />{:else}<Cases {vue} batiment={id} />{/if}
        {#if id === 'commandement'}<Maintenance {vue} />{/if}
        {#if id === 'spatioport'}<Hangar {vue} />{/if}
        {#if id === 'quai'}<Chargement {vue} />{/if}
        {#if id === 'perimetre'}<Defense {vue} />{/if}
        {#if id === 'raffinerie'}<Raffinage {vue} />{/if}
        {#if id === 'recycleur'}<Recyclage {vue} />{/if}
        <Reglage {vue} {portrait} partie="fonction" {compact} />
        {#if compact && (id === 'perimetre' || id === 'raffinerie' || id === 'recycleur')}<Inventaire {vue} batiment={id} />{/if}
      </div>
{/snippet}

<div class="page" class:onglet={onglet !== null}>
  <!-- Avec des onglets, l'état est dans l'Aperçu (Batiment.svelte). -->
  {#if onglet === null}{@render partie(t.etat, sante, etat, motStatut)}{/if}

  {#if id === 'entrepot'}
    <!-- L'Entrepôt n'a rien à régler : son contenu est son fonctionnement. -->
    {#if voir('contenu')}{@render partie(t.contenu, STOCKAGE, contenu)}{/if}
  {:else}
    {#if voir('fonction')}{@render partie(t.fonctionnement, FONCTION, fonction)}{/if}
    {#if stockage && voir('stockage')}{@render partie(t.stockage, STOCKAGE, stock, poidsStockage)}{/if}
  {/if}

  {#if voir('niveau')}{@render partie(t.technique, TECHNIQUE, technique, undefined, true)}{/if}
</div>

<style>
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
