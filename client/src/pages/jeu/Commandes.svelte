<script lang="ts">
  import { monnaie } from '../../lib/monnaie.svelte';
  // Le Bureau des commandes de la Capitale (D289, D839), maquette V5 (D746, D750, D751) : la commande du jour,
  // plusieurs minerais, se livre en entier ; le premier colon qui la livre complète la remporte. Chaque ligne
  // dit ce qui est déjà réuni et le prix du kilo ; dessous, ce que vaut la commande complète et un seul
  // bouton pour la livrer.
  // D857 : le serveur publie une commande par jour (ses minerais) ; « livrer_commande_du_jour » l'envoie en
  // entier, dans un seul cargo. Dès qu'un minerai est livré, la commande est remportée (par toi ou un autre).
  import { agir, commandesVille, fiche, jeu, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { cheminBatiment, cheminCompagnie, cheminSurface } from '../../lib/ecrans';
  import { nombre, poids, remplir, taux } from '../../lib/format';
  import { photoObjet } from '../../lib/images';
  import Lien from '../../lib/Lien.svelte';
  import { enStock } from '../../lib/vivres';
  import textes from '../../textes/fr.json';
  import type { VueBase } from '../../types/VueBase';
  import { echeance } from './institutions';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.ventes;
  const tc = textes.jeu.capitale.commande;
  const commandes = $derived(commandesVille(vue.etat.metropole));
  const lignes = $derived(
    commandes.map((c) => {
      const fait = Math.min(c.quantite_kg, vue.etat.commandes_livrees?.[c.id] ?? 0);
      const reste = Math.max(0, c.quantite_kg - fait);
      return { c, fait, reste, manque: Math.max(0, reste - (vue.etat.entrepot[c.objet] ?? 0) - 1e-6) };
    }),
  );
  const remportee = $derived(lignes.some((l) => l.fait > 1e-6));
  const aLivrer = $derived(remportee ? [] : lignes);
  // Ce que vaut ce qui reste de la commande, au prix de la Capitale (avant la taxe de la vente).
  const valeur = $derived(Math.floor(aLivrer.reduce((s, l) => s + l.reste * l.c.prix_tx_kg, 0) + 1e-9));
  // D1432 (A16) : combien il en manque, objet par objet, et où en trouver.
  const manquent = $derived(aLivrer.filter((l) => l.manque > 0));

  function texteManque(): string {
    if (manquent.length > 1) return remplir(manquent.length === aLivrer.length ? tc.manque_tous : tc.manque_n, { n: manquent.length });
    return texteReste(manquent[0].c.objet, manquent[0].manque);
  }
  function texteReste(objet: string, q: number): string {
    const nom = nomObjet(objet);
    const phrase = /^[aeiouyâéèêîôû]/i.test(nom) ? tc.manque_d : tc.manque_de;
    return remplir(phrase, { q: quantiteCourte(objet, fiche(objet)?.vrac ? q : Math.ceil(q)), nom });
  }
  /** Où l'objet se trouve : dans un gisement de la base, chez une enseigne, sinon sur la carte de la planète. */
  function source(objet: string): { vers: string; nom: string } {
    const cat = jeu.catalogue!;
    const donne = (roche: string) =>
      roche === objet || (cat.roches.roche.find((r) => r.id === roche)?.sortie.some((s) => s.objet === objet) ?? false);
    // Le minerai brut du sous-sol en donne aussi, une fois raffiné.
    const duSousSol = cat.production.raffinerie.sortie.some((s) => s.objet === objet);
    if (duSousSol || vue.etat.foreuse.gisements.some(donne)) return { vers: cheminBatiment('foreuse'), nom: textes.jeu.batiments.foreuse.nom };
    const article = cat.metropole.article.find((a) => a.objet === objet && a.achat != null);
    if (article) {
      const noms: Record<string, { nom: string }> = textes.jeu.compagnies;
      return { vers: cheminCompagnie(article.compagnie), nom: noms[article.compagnie]?.nom ?? article.compagnie };
    }
    return { vers: cheminSurface(jeu.planete), nom: textes.jeu.annonces.carte };
  }
  function livrer() {
    void agir({ type: 'livrer_commande_du_jour' }, tc.livree);
  }
  // D1161 : les besoins du jour de la Capitale (le décideur de l'État), chacun livré en entier.
  const besoins = $derived(
    (vue.etat.besoins_capitale ?? [])
      .filter((b) => b.debut <= vue.maintenant && vue.maintenant < b.fin)
      .map((b) => ({
        b,
        remporte: (vue.etat.commandes_livrees?.[b.id] ?? 0) > 1e-6,
        manque: Math.max(0, b.quantite - enStock(vue.etat.entrepot, b.objet) - 1e-6),
        tx: Math.floor(b.quantite * (b.prix_tx + b.prime_tx) + 1e-9),
      })),
  );
  /** D1452 : une prime nulle ne s'écrit pas. */
  function prixBesoin(b: { objet: string; prix_tx: number; prime_tx: number }): string {
    const kg = fiche(b.objet)?.vrac;
    const phrase = b.prime_tx > 1e-9 ? (kg ? tc.besoin_prix_kg : tc.besoin_prix) : kg ? tc.besoin_seul_kg : tc.besoin_seul;
    return remplir(phrase, { prix: taux(b.prix_tx), prime: taux(b.prime_tx) });
  }
  function livrerBesoin(objet: string) {
    void agir({ type: 'livrer_besoin', objet }, tc.besoin_livre);
  }
</script>

{#snippet trouver(objet: string, q: number)}
  {@const s = source(objet)}
  <span class="reste">{texteReste(objet, q)} <Lien vers={s.vers} classe="ou">{s.nom} →</Lien></span>
{/snippet}

<section class="commandes" aria-label={tc.titre}>
  <h2>
    {tc.titre}
    {#if commandes.length > 0}<span>· {remplir(tc.nouvelle, { temps: echeance(commandes[0].fin - vue.maintenant) })}</span>{/if}
  </h2>
  {#if commandes.length === 0}
    <p class="note">{tc.aucune}</p>
  {:else}
    <ul>
      {#each lignes as { c, fait, manque } (c.id)}
        {@const photo = photoObjet(c.objet)}
        <li>
          <span class="photo">{#if photo}<img src={photo} alt="" />{/if}</span>
          <span class="objet">{nomObjet(c.objet)}{#if c.rare}<em>{t.rare}</em>{/if}</span>
          <span class="barre" role="progressbar" aria-valuemin={0} aria-valuemax={c.quantite_kg} aria-valuenow={fait}>
            <span style:width="{Math.min(100, (fait / c.quantite_kg) * 100)}%"></span>
          </span>
          <span class="mono">{remplir(t.commande_avance, { fait: poids(fait), total: poids(c.quantite_kg) })}</span>
          <span class="mono doux">
            {#if fait >= c.quantite_kg - 1e-6}<b class="remplie">{tc.remplie}</b>{:else}{remplir(t.commande_prix, { prix: taux(c.prix_tx_kg) })}{/if}
          </span>
          {#if manque > 0 && !remportee}{@render trouver(c.objet, manque)}{/if}
        </li>
      {/each}
    </ul>
    {#if remportee}
      <p class="note">{tc.remportee}</p>
    {:else}
      <div class="total">
        <div>
          <span class="lib">{tc.complete}</span>
          <b>{nombre(valeur)} {monnaie.sigle}</b>
          <small>{tc.premier}</small>
        </div>
        {#if manquent.length > 0}
          <button class="btn desactive" disabled>{texteManque()}</button>
        {:else}
          <button class="btn plein" disabled={jeu.occupe} onclick={livrer}>{remplir(tc.livrer, { tx: nombre(valeur) })}</button>
        {/if}
      </div>
    {/if}
  {/if}
  <p class="note">{tc.note}</p>
  {#if besoins.length > 0}
    <h2>{tc.besoins_titre}</h2>
    <ul>
      {#each besoins as { b, remporte, manque, tx } (b.id)}
        {@const photo = photoObjet(b.objet)}
        <li class="besoin">
          <span class="photo">{#if photo}<img src={photo} alt="" />{/if}</span>
          <span class="objet">{nomObjet(b.objet)}</span>
          <span class="mono">{quantiteCourte(b.objet, b.quantite)}</span>
          <span class="mono doux">{prixBesoin(b)}{#if !remporte && manque > 0}{' '}<b class="vaut">· {remplir(tc.besoin_vaut, { tx: nombre(tx) })}</b>{/if}</span>
          {#if remporte}
            <b class="remplie">{tc.besoin_remporte}</b>
          {:else if manque > 0}
            {@render trouver(b.objet, manque)}
            <!-- D1452 : livré en entier, il doit tenir dans l'Entrepôt. -->
            {#if b.quantite * (fiche(b.objet)?.vrac ? 1 : (fiche(b.objet)?.poids_kg ?? 1)) > vue.bilan.entrepot_capacite_kg}
              <span class="reste trop">{remplir(tc.besoin_trop, { kg: poids(vue.bilan.entrepot_capacite_kg) })}</span>
            {/if}
          {:else}
            <button class="btn plein" disabled={jeu.occupe} onclick={() => livrerBesoin(b.objet)}>{remplir(tc.besoin_livrer, { tx: nombre(tx) })}</button>
          {/if}
        </li>
      {/each}
    </ul>
    <p class="note">{tc.besoins_note}</p>
  {/if}
</section>

<style>
  .vaut {
    color: #ffcf7a;
  }
  li.besoin .trop {
    grid-column: 2 / -1;
    color: #ff9a9a;
  }
  .commandes {
    margin: 0 20px;
    background: rgba(4, 10, 22, 0.74);
    border: 1px solid rgba(255, 207, 122, 0.4);
  }
  h2 {
    padding: 14px 12px 8px;
    font: 700 14px var(--titre);
    letter-spacing: 2px;
    color: #ffcf7a;
    text-transform: uppercase;
  }
  h2 span {
    color: #ffcf7a;
  }
  ul {
    margin: 0;
    padding: 0 12px;
    list-style: none;
  }
  li {
    display: grid;
    grid-template-columns: 44px minmax(120px, 1fr) minmax(120px, 2fr) auto 110px;
    align-items: center;
    gap: 12px;
    padding: 6px 0;
    border-top: 1px solid rgba(120, 190, 255, 0.08);
    color: #e8f3ff;
  }
  .reste {
    grid-column: 2 / -1;
    font-size: 13px;
    color: #ffb27a;
  }
  .besoin .reste {
    grid-column: auto;
    text-align: right;
  }
  .commandes :global(.ou) {
    display: inline-block;
    margin-left: 8px;
    color: #43d1ff;
    text-decoration: none;
  }
  .commandes :global(.ou:hover) {
    text-decoration: underline;
  }
  li.besoin {
    grid-template-columns: 44px minmax(120px, 1fr) auto auto auto;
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
    font-weight: 400;
    color: #7be08a;
  }
  .total {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 18px;
    margin: 10px 0 4px;
    padding: 12px 14px;
    border-top: 1px solid rgba(255, 255, 255, 0.12);
  }
  .total > div {
    display: grid;
    gap: 2px;
  }
  .lib {
    font: 700 11px/1 var(--corps);
    letter-spacing: 0.12em;
    color: #a9bcd3;
    text-transform: uppercase;
  }
  .total b {
    font: 700 22px/1.1 var(--mono);
    color: #f5c451;
  }
  .total small {
    font-size: 12px;
    line-height: 1.35;
    color: #a9bcd3;
  }
  .total .btn {
    flex: none;
    letter-spacing: 0.06em;
  }
  .note {
    margin: 0;
    padding: 8px 12px 14px;
    font-size: 13px;
    line-height: 1.55;
    color: #a9bcd3;
  }
  /* Téléphone : chaque minerai sur deux rangées (nom et prix, puis barre et avancée). */
  @media (max-width: 900px) {
    li {
      grid-template-columns: 44px minmax(0, 1fr) auto;
      grid-template-areas:
        'photo objet prix'
        'photo barre avance';
      gap: 6px 10px;
    }
    .photo {
      grid-area: photo;
    }
    .objet {
      grid-area: objet;
    }
    .barre {
      grid-area: barre;
    }
    li > .mono:not(.doux) {
      grid-area: avance;
    }
    li > .mono.doux {
      grid-area: prix;
    }
  }
  @media (max-width: 900px) {
    .commandes {
      margin: 0 12px;
    }
    .total {
      flex-wrap: wrap;
    }
    .total .btn {
      flex: 1 1 100%;
    }
    li.besoin {
      grid-template-columns: 44px minmax(0, 1fr) auto;
      grid-template-areas:
        'photo objet avance'
        'photo prix prix';
    }
    li .reste,
    li.besoin .reste,
    li.besoin .btn,
    li.besoin .remplie {
      grid-column: 1 / -1;
      text-align: left;
    }
    li.besoin .btn {
      text-align: center;
    }
    li.besoin .mono {
      white-space: normal;
    }
    .commandes :global(.ou) {
      padding: 13px 0;
    }
    em,
    .lib {
      font-size: 12px;
    }
  }
</style>
