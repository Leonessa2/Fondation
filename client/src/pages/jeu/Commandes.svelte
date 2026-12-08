<script lang="ts">
  // Les commandes du lundi (D289), passées par la Capitale depuis D839 (Jonathan : « les commandes du lundi
  // seront plutôt dans la Capitale »). Chaque lundi, la Capitale de la planète publie ses commandes ; tous les
  // colons livrent par cargo jusqu'à la quantité demandée, la barre est commune.
  import { agir, commandesVille, jeu, nomObjet } from '../../lib/base.svelte';
  import { duree, poids, remplir, taux } from '../../lib/format';
  import { photoObjet } from '../../lib/images';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.ventes;
  const commandes = $derived(commandesVille(vue.etat.metropole));
  function livrer(commande: string, objet: string, kg: number) {
    void agir({ type: 'livrer_commande', commande, quantite: kg }, remplir(t.livree, { quoi: poids(kg), objet: nomObjet(objet).toLowerCase() }));
  }
</script>

<section class="commandes" aria-label={t.commandes}>
  <div class="tete">
    <h2>
      {t.commandes}
      {#if commandes.length > 0}<span>· {remplir(t.commandes_fin, { temps: duree(commandes[0].fin - vue.maintenant) })}</span>{/if}
    </h2>
  </div>
  {#if commandes.length === 0}
    <p class="note">{t.commandes_aucune}</p>
  {:else}
    <ul>
      {#each commandes as c (c.id)}
        {@const fait = Math.min(c.quantite_kg, vue.etat.commandes_livrees?.[c.id] ?? 0)}
        {@const aLivrer = Math.min(vue.etat.entrepot[c.objet] ?? 0, c.quantite_kg - fait)}
        {@const photo = photoObjet(c.objet)}
        <li>
          <span class="photo">{#if photo}<img src={photo} alt="" />{/if}</span>
          <span class="objet">{nomObjet(c.objet)}{#if c.rare}<em>{t.rare}</em>{/if}</span>
          <span class="barre" role="progressbar" aria-valuemin={0} aria-valuemax={c.quantite_kg} aria-valuenow={fait}>
            <span style:width="{Math.min(100, (fait / c.quantite_kg) * 100)}%"></span>
          </span>
          <span class="mono">{remplir(t.commande_avance, { fait: poids(fait), total: poids(c.quantite_kg) })}</span>
          <span class="mono doux">{remplir(t.commande_prix, { prix: taux(c.prix_tx_kg) })}</span>
          {#if fait >= c.quantite_kg - 1e-6}
            <span class="remplie">{t.remplie}</span>
          {:else}
            <button class="btn sm plein" disabled={jeu.occupe || aLivrer < 0.001} onclick={() => livrer(c.id, c.objet, aLivrer)}>
              {aLivrer < 0.001 ? t.rien_a_livrer : remplir(t.livrer, { quoi: poids(aLivrer) })}
            </button>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
  <p class="note">{t.commandes_note}</p>
</section>

<style>
  .commandes {
    margin: 0 20px;
    background: rgba(4, 10, 22, 0.74);
    border: 1px solid rgba(255, 207, 122, 0.4);
  }
  .tete {
    padding: 12px 12px 6px;
  }
  h2 {
    font: 700 14px var(--titre);
    letter-spacing: 2px;
    color: #ffcf7a;
    text-transform: uppercase;
  }
  h2 span {
    font: 400 13px var(--corps);
    letter-spacing: 0;
    color: #8fb0d3;
    text-transform: none;
  }
  ul {
    margin: 0;
    padding: 0 12px;
    list-style: none;
  }
  li {
    display: grid;
    grid-template-columns: 44px minmax(120px, 1fr) minmax(120px, 2fr) auto auto 150px;
    align-items: center;
    gap: 12px;
    padding: 6px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.08);
    color: #e8f3ff;
  }
  .photo {
    width: 44px;
    height: 44px;
    background: #07111f;
  }
  .photo img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  em {
    margin-left: 6px;
    font-size: 11px;
    font-style: normal;
    color: #ffc414;
    text-transform: uppercase;
  }
  .barre {
    height: 8px;
    background: rgba(120, 190, 255, 0.12);
  }
  .barre span {
    display: block;
    height: 100%;
    background: #ffcf7a;
  }
  .mono {
    font-family: var(--mono);
    white-space: nowrap;
  }
  .doux {
    color: #8fb0d3;
  }
  .remplie {
    color: #7be08a;
    text-align: center;
  }
  .note {
    margin: 0;
    padding: 8px 12px 12px;
    font-size: 13px;
    color: #8fb0d3;
  }
</style>
