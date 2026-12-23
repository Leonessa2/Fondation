<script lang="ts">
  // D1616 : les commandes que des compagnies passent au Worker (pour demain, sous deux jours, sous trois jours), sur la page de
  // ses ateliers. Prête, elle se livre d'ici ; sinon un clic ouvre le produit avec le nombre qui manque.
  import { agir, enStock, jeu, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { commande, type Atelier } from '../../lib/ateliers';
  import { aller } from '../../lib/etat.svelte';
  import { duree, nombre, remplir } from '../../lib/format';
  import { monnaie } from '../../lib/monnaie.svelte';
  import { viser } from '../../lib/viser.svelte';
  import textes from '../../textes/fr.json';
  import type { CommandeJour } from '../../types/CommandeJour';
  import type { VueBase } from '../../types/VueBase';
  import ImageObjet from './ImageObjet.svelte';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.commandes_worker;
  const compagnies: Record<string, { nom: string }> = textes.jeu.compagnies;
  const batiments: Record<string, { nom: string }> = textes.jeu.batiments;
  const liste = $derived(vue.etat.commandes_jour?.liste ?? []);
  /** Ce qui sera payé, la taxe de la vente retirée. */
  const net = (c: CommandeJour) => c.prix_tx - Math.floor((c.prix_tx * jeu.catalogue!.metropole.regles.taxe_pct) / 100);

  function ouvrir(c: CommandeJour) {
    viser(c.batiment, c.objet, c.quantite - enStock(c.objet));
    aller(`/b/${c.batiment}`);
  }
  function livrer(c: CommandeJour) {
    const lot = c.lot ? ` + ${quantiteCourte(c.lot.objet, c.lot.quantite)} ${nomObjet(c.lot.objet)}` : '';
    void agir({ type: 'livrer_commande_jour', objet: c.objet }, remplir(t.livree, { nom: nomObjet(c.objet), gain: `${nombre(net(c))} ${monnaie.sigle}${lot}` }));
  }
</script>

{#if liste.length > 0}
  <section class="commandes" aria-label={t.titre}>
    {#each liste as c (c.rang)}
      {@const ai = enStock(c.objet)}
      {@const prete = ai + 1e-6 >= c.quantite}
      {@const enCours = commande(jeu.catalogue!, vue, c.batiment as Atelier, c.objet)}
      <article class:prete={prete && !c.livree} class:faite={c.livree}>
        <button class="objet" disabled={c.livree} title={remplir(t.ouvrir, { nom: batiments[c.batiment].nom })} onclick={() => ouvrir(c)}>
          <ImageObjet objet={c.objet} taille={44} />
          <span class="texte">
            <small>{compagnies[c.client]?.nom ?? c.client}{#if !c.livree}&nbsp;· <span class="mono">{duree(Math.max(0, c.fin - vue.maintenant))}</span>{/if}</small>
            <b>{nombre(c.quantite)} × {nomObjet(c.objet)}</b>
            <span class="gain mono">{nombre(net(c))} {monnaie.sigle}{#if c.lot}<span class="lot">&nbsp;+ {quantiteCourte(c.lot.objet, c.lot.quantite)} {nomObjet(c.lot.objet)}</span>{/if}</span>
          </span>
        </button>
        {#if c.livree}<span class="etat">{t.faite}</span>
        {:else if prete}<button class="btn sm" disabled={jeu.occupe} onclick={() => livrer(c)}>{t.livrer}</button>
        {:else}
          <span class="etat">
            <span class="mono">{quantiteCourte(c.objet, Math.floor(ai + 1e-6))} / {nombre(c.quantite)}</span>
            {#if enCours > 0}<small>{remplir(t.en_cours, { n: nombre(enCours) })}</small>{/if}
          </span>
        {/if}
      </article>
    {/each}
  </section>
{/if}

<style>
  .commandes {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(270px, 1fr));
    gap: 8px;
  }
  article {
    display: flex;
    align-items: center;
    gap: 10px;
    padding-right: 12px;
    border: 1px solid rgba(255, 207, 122, 0.24);
    background: rgba(28, 22, 10, 0.55);
    min-width: 0;
  }
  article.prete {
    border-color: rgba(95, 224, 160, 0.6);
    background: rgba(95, 224, 160, 0.1);
  }
  article.faite {
    opacity: 0.5;
  }
  .objet {
    flex: 1;
    display: grid;
    grid-template-columns: 44px minmax(0, 1fr);
    align-items: center;
    gap: 10px;
    padding: 8px;
    border: 0;
    background: none;
    color: #c9dbef;
    text-align: left;
    cursor: pointer;
    min-width: 0;
  }
  .objet:hover:not(:disabled) b {
    color: #43d1ff;
  }
  .texte {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .texte small {
    font: 12px var(--corps);
    color: #8fb0d3;
  }
  .texte b {
    font: 600 14px/1.2 var(--corps);
    color: #e8f3ff;
  }
  .mono {
    font-family: var(--mono);
  }
  .gain {
    font-size: 13px;
    color: #ffcf7a;
  }
  .lot {
    font-family: var(--corps);
    color: #b48cff;
  }
  .etat {
    font-size: 13px;
    color: #8fb0d3;
    text-align: right;
    white-space: nowrap;
  }
  .etat small {
    display: block;
    font-size: 12px;
    color: #5fe0a0;
  }
  :global(.fd.etroit) .btn {
    min-height: 44px;
  }
</style>
