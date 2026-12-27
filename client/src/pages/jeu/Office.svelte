<script lang="ts">
  // Les bâtiments en kit (D855), chez Agency depuis D984 (ex-Office des bâtiments de la Capitale) : la Fonderie, le
  // Recycleur, l'Atelier, la Bourse et les bâtiments de ligue.
  // Commandé ici, le kit arrive par cargo à l'Entrepôt ; un clic sur le kit l'installe s'il reste une place.
  // Les places : celles du Commandement, préinstallés compris.
  import { agir, jeu } from '../../lib/base.svelte';
  import { nombre, remplir } from '../../lib/format';
  import { BATIMENTS } from '../../lib/icones';
  import { BANNIERES } from '../../lib/images';
  import { coutAchat, ouvertA } from '../../lib/ventes.svelte';
  import MarqueBatiment from '../../lib/MarqueBatiment.svelte';
  import textes from '../../textes/fr.json';
  import type { IdBatiment } from '../../types/IdBatiment';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.office;
  const noms = textes.jeu.batiments;
  const catalogue = jeu.catalogue!;
  const kits = catalogue.batiments.batiment
    .filter((b) => b.objet)
    .map((b) => ({ id: b.id as IdBatiment, article: catalogue.metropole.article.find((a) => a.objet === b.objet) }))
    .filter((k) => k.article !== undefined);
  // D1432 (Z10) : d'abord ce qui s'achète, puis les kits en chemin, les bâtiments installés, ceux d'une autre ligue.
  const ranges = $derived(
    kits
      .map((k) => {
        const reserve = !ouvertA(k.article!, vue.etat.ligue);
        const ou = etat(k.id, k.article!.objet);
        return { ...k, rang: ou === null ? (reserve ? 3 : 0) : vue.etat.installes.includes(k.id) ? 2 : 1 };
      })
      .sort((a, b) => a.rang - b.rang),
  );
  /** Z9 : le niveau du Commandement qui ouvre la place suivante. */
  const regles = catalogue.batiments.regles;
  const prochain = $derived(
    (Math.floor((vue.etat.batiments.commandement?.niveau ?? 0) / regles.places_niveaux) + 1) * regles.places_niveaux,
  );
  const majuscule = (s: string) => s.charAt(0).toUpperCase() + s.slice(1);

  function etat(id: IdBatiment, objet: string): string | null {
    if (vue.etat.installes.includes(id)) return t.installe;
    // D1146 : endormi parce que le colon a quitté sa ligue ; il revient avec elle.
    if ((vue.etat.en_sommeil ?? []).includes(id)) return t.en_sommeil;
    if ((vue.etat.entrepot[objet] ?? 0) >= 1) return t.en_stock;
    if (vue.etat.commandes.some((c) => c.objet === objet)) return t.en_route;
    return null;
  }
</script>

<section class="office">
  <p class="aide">{t.aide}</p>
  <p class="places">
    <b>{t.places}</b> {vue.places.batiments_pris} / {vue.places.batiments}
    {#if prochain <= regles.niveau_max}<span>{remplir(t.places_suivante, { n: prochain })}</span>{/if}
  </p>
  <div class="cartes">
    {#each ranges as k (k.id)}
      {@const article = k.article!}
      {@const prix = coutAchat(vue, catalogue, article, vue.etat.metropole, 1)}
      {@const ou = etat(k.id, article.objet)}
      {@const reserve = !ouvertA(article, vue.etat.ligue)}
      <article class="carte" style:--teinte={BATIMENTS[k.id].couleur} class:installe={vue.etat.installes.includes(k.id)}>
        {#if BANNIERES[k.id]}<img src={BANNIERES[k.id]} alt="" />{/if}
        <header>
          <h3><MarqueBatiment objet={article.objet} taille={24} /> {noms[k.id].nom}</h3>
          {#if ou}<span class="etat">{ou}</span>{/if}
        </header>
        {#if article.ligue}<p class="ligue" class:wa={reserve}>{remplir(t.reserve, { ligue: [article.ligue, ...(article.aussi ?? [])].map(majuscule).join(' · ') })}</p>{/if}
        <!-- D746, D747 : un seul bouton désactivé, la raison écrite dedans ; le manque de TX en orange. -->
        {#if ou !== null}
          <!-- D984 : installé, à l'Entrepôt ou en livraison : un second kit ne servirait à rien. -->
        {:else if reserve}
          <button class="btn desactive" disabled>{t.reserve_bouton}</button>
        {:else if vue.etat.tx < prix}
          <button class="btn manque" disabled>{remplir(textes.jeu.capitale.manque_tx, { tx: nombre(prix - vue.etat.tx) })}</button>
        {:else}
          <button
            class="btn plein"
            disabled={jeu.occupe}
            onclick={() => void agir({ type: 'acheter', objet: article.objet, quantite: 1 }, t.commande)}
          >
            {remplir(t.commander, { tx: nombre(prix) })}
          </button>
        {/if}
      </article>
    {/each}
  </div>
</section>

<style>
  .office {
    display: flex;
    flex-direction: column;
    gap: 16px;
    /* Le visiophone est posé sur la page : une gouttière à droite, la marge du titre à gauche (D747). */
    padding: 0 14px 18px 18px;
  }
  .aide {
    max-width: 820px;
    margin: 0;
    font-size: 14px;
    color: #c9dbef;
  }
  .places {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 4px 10px;
    margin: 0;
    font-size: 15px;
    color: #e8f3ff;
  }
  .places b {
    font: 700 12px var(--titre);
    letter-spacing: 0.12em;
    color: #ffcf7a;
    text-transform: uppercase;
  }
  .places span {
    font-size: 13px;
    color: #8fb0d3;
  }
  .cartes {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(240px, 1fr));
    gap: 14px;
  }
  .carte {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 0 0 16px;
    background: rgba(4, 10, 22, 0.72);
    border: 1px solid rgba(120, 190, 255, 0.16);
    /* D1790 : la couleur du bâtiment que pose ce kit. */
    border-top: 3px solid var(--teinte);
    backdrop-filter: blur(10px);
  }
  .carte.installe {
    border-color: var(--teinte) rgba(95, 224, 160, 0.45) rgba(95, 224, 160, 0.45);
  }
  .carte img {
    width: 100%;
    height: 120px;
    object-fit: cover;
  }
  .carte > :not(img) {
    margin: 0 16px;
  }
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    justify-content: space-between;
    gap: 10px;
  }
  h3 {
    margin: 0;
    font: 700 18px var(--titre);
    letter-spacing: 0.1em;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .etat {
    font-size: 13px;
    color: #5fe0a0;
  }
  .ligue {
    font-size: 13px;
    color: #8fb0d3;
  }
  .ligue.wa {
    color: #ffb547;
  }
  @media (max-width: 900px) {
    .office {
      padding: 0 12px 18px;
    }
    .cartes {
      grid-template-columns: repeat(2, minmax(0, 1fr));
      gap: 10px;
    }
    .carte img {
      height: 84px;
    }
    .carte > :not(img) {
      margin: 0 10px;
    }
    header {
      flex-direction: column;
      gap: 4px;
    }
    h3 {
      font-size: 15px;
      letter-spacing: 0.04em;
    }
    .etat {
      white-space: normal;
    }
    .btn {
      height: auto;
      min-height: 44px;
      padding: 6px 8px;
      white-space: normal;
    }
  }
</style>
