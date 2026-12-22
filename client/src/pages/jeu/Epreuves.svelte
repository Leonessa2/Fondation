<script lang="ts">
  // D1525 : les épreuves de montage de l'Ordre des Bénédictrices, à la Capitale. Le mini-jeu de la Façonneuse, ouvert à
  // tous dès le jeu libre, avec des machines prêtées : rien n'est produit, le montage seul est jugé. En haut, l'épreuve à
  // faire ; dessous, les douze. Un clic sur une épreuve ouverte ouvre l'éditeur.
  import { api } from '../../lib/api';
  import { onMount } from 'svelte';
  import { jeu } from '../../lib/base.svelte';
  import { compter, type Epreuve, epreuves, prochaine } from '../../lib/epreuves';
  import { nombre, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { ui } from '../../lib/interface.svelte';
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
  const mots: Record<string, string> = t.mots;
  const liste = $derived(epreuves(vue));
  const aFaire = $derived(prochaine(liste));
  const reussies = $derived(liste.filter((e) => e.etat !== null).length);
  const gagnees = $derived(liste.reduce((n, e) => n + compter(e.medailles), 0));
  const machines = $derived(
    aFaire
      ? Object.entries(aFaire.fiche.machines)
          .filter(([id]) => id !== 'tapis' && id !== 'tuyau')
          .map(([id, n]) => {
            const m = jeu.catalogue!.faconneuse_lignes.machine.find((x) => x.id === id);
            return `${n} × ${m?.nom ?? id}${m && m.gen === 2 ? ` ${t.gen2}` : ''}`;
          })
      : [],
  );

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

<div class="epreuves">
<dl class="bilan">
  <div><dt>{t.reussies}</dt><dd>{reussies}<small>/ {liste.length}</small></dd></div>
  <div><dt>{t.medailles}</dt><dd>{gagnees}<small>/ {liste.length * 3}</small></dd></div>
</dl>

{#if aFaire}
  {@const e = aFaire}
  <section class="une">
    <ImageObjet objet={e.fiche.piece} taille={ui.etroit ? 84 : 168} />
    <div class="dit">
      <p class="sur">{remplir(t.titre_n, { n: e.rang, total: liste.length })}</p>
      <h3>{e.nom}</h3>
      <blockquote>{mots[e.fiche.piece]}<cite>{t.editeur.voix}</cite></blockquote>
      <p class="pret"><span>{t.pretees}</span>{machines.join(' · ')}</p>
    </div>
    <div class="but">
      <Medailles fiche={e.fiche} gagnees={e.medailles} valeurs={e.etat} records={records[e.fiche.piece]} />
      <button class="btn plein bloc" onclick={() => (piece = e.fiche.piece)}>{e.etat ? t.ameliorer : t.monter}</button>
      <p class="prime">{etat(e)}</p>
    </div>
  </section>
{:else}
  <p class="fini">{t.fini}</p>
{/if}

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
</div>

{#if choisie}
  {#key piece}
    <MontageEpreuve {vue} epreuve={choisie} {records} relire={lire} ouvrir={(p) => (piece = p)} fermer={() => (piece = null)} />
  {/key}
{/if}

<style>
  .epreuves {
    padding: 0 14px 18px 18px;
  }
  :global(.etroit) .epreuves {
    padding: 0 12px 18px;
  }
  .bilan {
    display: flex;
    gap: 34px;
    margin: 0 0 18px;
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
  .une {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) minmax(280px, 340px);
    gap: 24px;
    align-items: center;
    padding: 20px;
    border: 1px solid rgba(230, 192, 106, 0.4);
    background: linear-gradient(100deg, rgba(230, 192, 106, 0.1), rgba(4, 10, 22, 0.72) 45%);
  }
  .sur {
    margin: 0;
    font-size: 14px;
    color: #e6c06a;
  }
  h3 {
    margin: 2px 0 12px;
    font: 700 34px/1.05 var(--titre);
    color: #fff;
  }
  blockquote {
    margin: 0 0 14px;
    font-size: 16px;
    font-style: italic;
    line-height: 1.5;
    color: #f3e3bd;
  }
  cite {
    display: block;
    margin-top: 4px;
    font-size: 14px;
    font-style: normal;
    color: #c9ad6b;
  }
  .pret {
    margin: 0;
    font-size: 14px;
    line-height: 1.5;
    color: #b9cbe0;
  }
  .pret span {
    margin-right: 8px;
    color: #7f9cbd;
  }
  .but {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .but .btn {
    min-height: 52px;
  }
  .prime {
    margin: -6px 0 0;
    text-align: center;
    font-size: 14px;
    color: #ffd98a;
  }
  .fini {
    padding: 20px;
    border: 1px solid rgba(230, 192, 106, 0.4);
    font-size: 17px;
    color: #f3e3bd;
  }
  .toutes {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(168px, 1fr));
    gap: 12px;
    margin: 18px 0 0;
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
  @media (max-width: 1180px) {
    .une {
      grid-template-columns: auto minmax(0, 1fr);
    }
    .but {
      grid-column: 1 / -1;
    }
  }
  @media (max-width: 700px) {
    .une {
      display: block;
      padding: 14px;
    }
    .une > :global(.image) {
      float: left;
      margin-right: 14px;
    }
    h3 {
      padding-top: 6px;
      font-size: 30px;
    }
    blockquote {
      clear: left;
    }
    .but {
      margin-top: 14px;
    }
    .toutes {
      grid-template-columns: repeat(2, minmax(0, 1fr));
      gap: 8px;
    }
  }
</style>
