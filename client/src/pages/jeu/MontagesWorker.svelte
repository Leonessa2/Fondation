<script lang="ts">
  // D1525, D1549 : les douze montages d'entraînement des Workers, sous l'épreuve de la semaine. Le mini-jeu de la Façonneuse,
  // avec des machines prêtées : rien n'est produit, le montage seul est jugé. Un clic sur un montage ouvert ouvre l'éditeur.
  import { api } from '../../lib/api';
  import { onMount } from 'svelte';
  import { compter, type Epreuve, epreuves } from '../../lib/epreuves';
  import { nombre, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { monnaie } from '../../lib/monnaie.svelte';
  import textes from '../../textes/fr.json';
  import type { RecordsEpreuve } from '../../types/RecordsEpreuve';
  import type { VueBase } from '../../types/VueBase';
  import ImageObjet from './ImageObjet.svelte';
  import Medailles from './Medailles.svelte';
  import MontageEpreuve from './MontageEpreuve.svelte';
  import RecordsEpreuves from './RecordsEpreuves.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.epreuves;
  const te = textes.jeu.epreuves_ligue;
  const liste = $derived(epreuves(vue));
  const reussies = $derived(liste.filter((e) => e.etat !== null).length);
  const gagnees = $derived(liste.reduce((n, e) => n + compter(e.medailles), 0));

  /** D1529 : les records de tous les colons, pour les épreuves réussies ; sans eux, la page marche quand même. */
  let records = $state.raw<Record<string, RecordsEpreuve>>({});
  const lire = async (): Promise<void> => {
    records = await api.recordsEpreuves().catch(() => records);
  };
  onMount(() => void lire());

  let piece = $state<string | null>(null);
  const choisie = $derived(liste.find((e) => e.fiche.piece === piece) ?? null);
  const etat = (e: Epreuve): string => (e.etat !== null ? (compter(e.medailles) === 3 ? t.parfaite : remplir(t.reste, { tx: `${nombre(e.reste)} ${monnaie.sigle}` })) : e.ouverte ? remplir(t.prime, { tx: `${nombre(e.reste)} ${monnaie.sigle}` }) : t.fermee);
</script>

<section>
<header>
  <h4>{te.entrainement}</h4>
<dl class="bilan">
  <div><dt>{t.reussies}</dt><dd>{reussies}<small>/ {liste.length}</small></dd></div>
  <div><dt>{t.medailles}</dt><dd>{gagnees}<small>/ {liste.length * 3}</small></dd></div>
</dl>
</header>

<ol class="toutes">
  {#each liste as e (e.fiche.piece)}
    <li>
      <button class="tuile" class:reussie={e.etat !== null} disabled={!e.ouverte} onclick={() => (piece = e.fiche.piece)}>
        <ImageObjet objet={e.fiche.piece} taille={64} />
        <span class="nom">{e.nom}</span>
        {#if e.ouverte}
          <Medailles petit fiche={e.fiche} gagnees={e.medailles} />
        {:else}
          <span class="cadenas"><Icone trace={SIGNES.cadenas} taille={18} /></span>
        {/if}
        <span class="etat">{etat(e)}</span>
      </button>
    </li>
  {/each}
</ol>

<RecordsEpreuves {liste} {records} ouvrir={(p) => (piece = p)} />
</section>

{#if choisie}
  {#key piece}
    <MontageEpreuve {vue} epreuve={choisie} {records} relire={lire} ouvrir={(p) => (piece = p)} fermer={() => (piece = null)} />
  {/key}
{/if}

<style>
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    justify-content: space-between;
    gap: 10px 34px;
    margin-bottom: 14px;
  }
  h4 {
    margin: 0;
    font: 700 22px/1.1 var(--titre);
    color: #fff;
  }
  .bilan {
    display: flex;
    gap: 34px;
    margin: 0;
  }
  dt {
    font-size: 14px;
    color: #9db9d8;
  }
  dd {
    margin: 2px 0 0;
    font: 700 28px/1 var(--titre);
    color: #fff;
  }
  dd small {
    margin-left: 6px;
    font-size: 17px;
    font-weight: 500;
    color: #9db9d8;
  }
  .toutes {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(168px, 1fr));
    gap: 12px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .tuile {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    width: 100%;
    height: 100%;
    min-height: 178px;
    padding: 14px 8px 12px;
    border: 1px solid rgba(120, 190, 255, 0.22);
    background: rgba(4, 10, 22, 0.66);
    color: #e8f3ff;
    cursor: pointer;
  }
  .tuile:hover:not(:disabled) {
    border-color: #43d1ff;
    background: rgba(12, 30, 52, 0.8);
  }
  .tuile.reussie {
    border-color: rgba(230, 192, 106, 0.45);
  }
  .tuile:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .nom {
    font: 600 17px/1.15 var(--titre);
    text-align: center;
  }
  .etat {
    margin-top: auto;
    font-size: 13px;
    color: #b9cbe0;
  }
  .cadenas {
    height: 26px;
    color: #7f9cbd;
  }
  @media (max-width: 700px) {
    .toutes {
      grid-template-columns: repeat(2, minmax(0, 1fr));
      gap: 8px;
    }
  }
</style>
