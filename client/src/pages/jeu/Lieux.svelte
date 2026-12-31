<script lang="ts">
  // D1432 : la rangée des lieux du téléphone, sur toutes les pages : la base à un toucher d'où que l'on soit, puis les
  // flottes, la Métropole, la Capitale et, pour qui les mène, les pages de l'État. Elle n'existait que sur la base.
  import { pointBase, pointFlotte } from '../../lib/etat-sujets';
  import { CHEMIN_CAPITALE, CHEMIN_METROPOLE, CHEMIN_RESUME, cheminFlotte, type Lieu } from '../../lib/ecrans';
  import { nomFlotte } from '../../lib/flottes';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { ui } from '../../lib/interface.svelte';
  import Lien from '../../lib/Lien.svelte';
  import { barres } from '../../lib/tasser.svelte';
  import { villesConnues } from '../../lib/villes';
  import { attente, baseVisee, capitaleVisee, choixVille, flottesOuvertes, flotteVisee, metropoleVisee, montre, pret, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import MarqueFlotte from './MarqueFlotte.svelte';
  import PagesEtat from './PagesEtat.svelte';
  import Villes from './Villes.svelte';

  let { lieu, vue, admin, gouvernement, mene }: { lieu: Lieu; vue: VueBase; admin: boolean; gouvernement: boolean; mene: boolean } = $props();

  const cadre = textes.jeu.cadre;
  const etape = $derived(vue.etat.tutoriel);
  const parle = $derived(!pret());
  const flottes = $derived(flottesOuvertes(etape) ? Math.max(1, vue.places.flottes) : 0);
  const viseBase = $derived(lieu.vue !== 'composant' && (baseVisee(etape) || montre('base')));
  // D1367 : comme la colonne du PC (Rail) : MÉTRO ouvre la favorite ; la flèche reste pour voir les autres villes.
  const ailleurs = $derived(lieu.vue !== 'metropole' || (etape === TUTO.REVENDRE && lieu.ville !== null && lieu.ville !== vue.etat.metropole));
  const viseMetropole = $derived(choixVille() ? attente() === 'villes' && lieu.vue !== 'metropole' : ailleurs && metropoleVisee(etape) && !parle);
  const viseCapitale = $derived(capitaleVisee(etape) && !parle && lieu.vue !== 'capitale');
  const metropole = $derived(etape > TUTO.OUVRIR_METROPOLE || (etape === TUTO.OUVRIR_METROPOLE && !parle));

  function classe(ici: boolean, vise: boolean): string {
    return `lieu${ici ? ' actif' : ''}${vise ? ' clignote' : ''}`;
  }
</script>

{#snippet point(couleur: string | null)}{#if couleur}<span class="point" style:background={couleur}></span>{/if}{/snippet}

<div class="rangee" class:rangees={barres.rangees} inert={barres.rangees}>
  <nav class="lieux" aria-label={cadre.lieux}>
    <Lien vers={CHEMIN_RESUME} classe={classe(lieu.vue === 'composant', viseBase)}>{cadre.base}{@render point(pointBase(vue))}</Lien>
    {#each { length: flottes }, numero (numero)}
      <Lien vers={cheminFlotte(numero)} classe={classe(lieu.vue === 'flotte' && lieu.numero === numero, numero === 0 && lieu.vue !== 'flotte' && flotteVisee(etape))}>
        <span class="nom-flotte"><MarqueFlotte {numero} />{nomFlotte(vue, numero)}</span>{@render point(pointFlotte(vue, numero))}
      </Lien>
    {/each}
    {#if metropole}
      <Lien vers={CHEMIN_METROPOLE} classe={classe(lieu.vue === 'metropole', viseMetropole)}>{cadre.metro}</Lien>
      {#if etape < TUTO.LIBRE && villesConnues(vue).length > 1}
        <button class="lieu deplier" aria-label={textes.jeu.villes_liste.ouvrir} aria-expanded={ui.villes} onclick={() => (ui.villes = !ui.villes)}>
          <Icone trace={ui.villes ? SIGNES.haut : SIGNES.bas} taille={18} />
        </button>
      {/if}
    {/if}
    {#if etape >= TUTO.OUVRIR_ANNONCES}
      <Lien vers={CHEMIN_CAPITALE} classe={classe(lieu.vue === 'capitale', viseCapitale)}>{cadre.capitale}</Lien>
    {/if}
  </nav>
  <PagesEtat {lieu} {vue} {admin} {gouvernement} {mene} couche />
</div>
{#if ui.villes}<div class="villes"><Villes {vue} /></div>{/if}

<style>
  .rangee {
    position: relative;
    z-index: 30;
    flex: none;
    display: flex;
    gap: 6px;
    padding: 5px 8px;
    background: rgba(2, 6, 14, 0.9);
    border-bottom: 1px solid rgba(120, 190, 255, 0.12);
    transition: margin-top 0.2s ease;
  }
  /* D1464 : rangée sous l'en-tête (44 px de boutons, 10 de marges, 1 de trait). */
  .rangee.rangees {
    margin-top: -55px;
    z-index: 1;
  }
  .lieux {
    flex: 1;
    min-width: 0;
    display: flex;
    gap: 4px;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .nom-flotte {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .lieux :global(.lieu),
  .lieu {
    position: relative;
    flex: 1 0 auto;
    display: grid;
    place-items: center;
    min-width: 48px;
    height: 44px;
    padding: 0 7px;
    border: 1px solid rgba(120, 190, 255, 0.2);
    background: rgba(4, 10, 22, 0.7);
    color: #c9dbef;
    font: 700 12px var(--titre);
    letter-spacing: 0.5px;
    text-transform: uppercase;
    white-space: nowrap;
  }
  .lieux :global(.lieu.actif) {
    border-color: #43d1ff;
    color: #e8f3ff;
    box-shadow: inset 0 -3px 0 #43d1ff;
  }
  .deplier {
    flex: none;
    width: 44px;
    min-width: 44px;
    padding: 0;
  }
  .point {
    position: absolute;
    top: 5px;
    right: 5px;
    width: 7px;
    height: 7px;
    border-radius: 50%;
  }
  @media (max-height: 480px) and (min-width: 600px) {
    /* D1508 : une colonne à gauche. */
    .rangee,
    .rangee.rangees {
      flex-direction: column;
      margin: 0;
      padding: 6px 6px 6px calc(6px + env(safe-area-inset-left));
      border-right: 1px solid rgba(120, 190, 255, 0.12);
      border-bottom: 0;
      overflow: hidden;
    }
    .lieux {
      flex-direction: column;
      overflow: hidden auto;
    }
    .lieux :global(.lieu) {
      flex: 0 0 44px;
      width: 100%;
      overflow: hidden;
      text-overflow: ellipsis;
    }
    .lieux :global(.lieu.actif) {
      box-shadow: inset 3px 0 0 #43d1ff;
    }
  }
  .villes {
    position: relative;
    z-index: 5;
    padding: 0 10px 8px;
    background: rgba(2, 6, 14, 0.95);
  }
</style>
