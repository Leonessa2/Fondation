<script lang="ts">
  // Le catalogue d'une enseigne qui vend (maquette v4, planches Agency, Coop Minière, Latter,
  // AstroCasse, LePlein ; D574, D577) : des cartes illustrées rangées par famille. « Au panier » met
  // l'article dans le panier de l'enseigne, qui se règle dans le visiophone ; un panier commandé
  // part en un seul cargo. Une flotte arrêtée en ville peut aussi emporter un article tout de suite.
  import { agir, enStock, fiche, jeu, libelleQuantite, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { effetObjet } from '../../lib/batiments';
  import { nombre, remplir, taux } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { photoObjet } from '../../lib/images';
  import { flottesFormees, nomFlotte, soute, souteMax, villeDe } from '../../lib/flottes';
  import { ui } from '../../lib/interface.svelte';
  import { TUTO } from '../../lib/visio.svelte';
  import {
    achatDuJour,
    ajouterPanier,
    coutAchat,
    dansPanier,
    fraisPort,
    pasPanier,
    rachatDuJour,
    tendance,
  } from '../../lib/ventes.svelte';
  import Tendance from './Tendance.svelte';
  import type { Enseigne } from '../../lib/enseignes';
  import textes from '../../textes/fr.json';
  import type { Article } from '../../types/Article';
  import type { Ville } from '../../types/Ville';
  import type { VueBase } from '../../types/VueBase';

  let { vue, ville, enseigne }: { vue: VueBase; ville: Ville; enseigne: Enseigne } = $props();

  const t = textes.jeu.ventes;
  const categories: Record<string, string> = textes.jeu.categories;
  const sousTitres: Record<string, string> = t.groupes;
  const titresGroupes: Record<string, string> = t.titres_groupes;
  const generations: string[] = textes.jeu.generations;
  const catalogue = jeu.catalogue!;
  const prixFormat = { format: taux };

  const articles = $derived(catalogue.metropole.article.filter((a) => a.compagnie === enseigne.id && a.achat != null));
  /** Peu d'articles : de grandes cartes, deux par ligne (Coop Minière, Latter, LePlein). */
  const grandes = $derived(articles.length <= 3);

  type Groupe = { cle: string; titre: string; sous: string; articles: Article[] };
  /** Les familles de la vitrine : générations pour les équipements de Centrale, domaine pour les
   * vaisseaux, catégorie pour le reste ; dans l'ordre du catalogue. */
  const groupes = $derived.by((): Groupe[] => {
    const liste: Groupe[] = [];
    for (const article of articles) {
      const f = fiche(article.objet);
      const categorie = f?.categorie ?? '';
      let cle = categorie;
      let titre = titresGroupes[categorie] ?? categories[categorie] ?? categorie;
      let sous = sousTitres[categorie] ?? '';
      const gen = /^(?:pompe|chaudiere|turbine)_(\d)$/.exec(article.objet);
      const nef = catalogue.flottes.vaisseau.find((v) => v.id === article.objet);
      if (gen) {
        cle = `gen${gen[1]}`;
        titre = generations[Number(gen[1])] ?? titre;
        sous = '';
      } else if (nef) {
        // D840 : une structure de véhicule n'est ni terrestre ni aérienne, c'est sa propulsion qui décide.
        cle = 'nef';
        titre = sousTitres.structures ?? titre;
      }
      const groupe = liste.find((g) => g.cle === cle);
      if (groupe) groupe.articles.push(article);
      else liste.push({ cle, titre, sous, articles: [article] });
    }
    return liste;
  });

  /** La flotte arrêtée dans cette ville : elle peut emporter un article tout de suite (D544). */
  const flotte = $derived(flottesFormees(vue).find((f) => villeDe(f.flotte) === ville.id) ?? null);
  function emporter(article: Article, numero: number) {
    const q = pasPanier(article.objet);
    void agir(
      { type: 'acheter_sur_place', flotte: numero, objet: article.objet, quantite: q },
      remplir(textes.jeu.metropole.emporte, { nom: nomFlotte(vue, numero), quoi: libelleQuantite(article.objet, q) }),
    );
  }
  function possede(objet: string): number {
    const centrale = (vue.etat.centrale.stock as Record<string, number | undefined>)[objet] ?? 0;
    return enStock(objet) + centrale;
  }
  function revendre(article: Article) {
    ui.acheteur = article.compagnie;
    ui.offre = article.objet;
  }
</script>

<div class="vitrine" class:grandes>
  {#each groupes as groupe (groupe.cle)}
    <section aria-label={groupe.titre}>
      <h2><b>{groupe.titre}</b>{#if groupe.sous}<span>{groupe.sous}</span>{/if}</h2>
      <div class="cartes">
        {#each groupe.articles as article (article.objet)}
          {@const photo = photoObjet(article.objet)}
          {@const vrac = fiche(article.objet)?.vrac ?? false}
          {@const dedans = dansPanier(enseigne.id, article.objet)}
          {@const effet = effetObjet(catalogue, article.objet)}
          {@const n = possede(article.objet)}
          {@const combustible = fiche(article.objet)?.categorie === 'combustible'}
          <article class:dedans={dedans > 0} style:--vif={enseigne.vif}>
            <span class="image">
              {#if photo}<img src={photo} alt="" loading="lazy" />{:else}<span class="sans">{groupe.titre}</span>{/if}
            </span>
            <div class="corps">
              <b class="nom">{nomObjet(article.objet)}</b>
              {#if effet}<span class="effet">{effet}</span>{/if}
              <span class="possede">
                {remplir(t.tu_en_as, { n: n >= 1 ? quantiteCourte(article.objet, n) : '0' })}{#if article.vente != null}
                  · {remplir(t.rachat, { tx: prixFormat.format(rachatDuJour(vue, catalogue, article.objet, article.compagnie) ?? 0) })}{/if}
                {#if article.vente != null && enStock(article.objet) >= 1}
                  · <button class="lien" onclick={() => revendre(article)}>{t.revendre}</button>
                {/if}
              </span>
              <span class="bas">
                <span class="prix">
                  {prixFormat.format(achatDuJour(vue, article, ville.id))}<small> {vrac ? 'TX/kg' : 'TX'}</small>
                  <Tendance pct={tendance(vue, ville.id, article.objet)} />
                </span>
                {#if dedans > 0}
                  <button class="dans" onclick={() => ajouterPanier(enseigne.id, article.objet)}>
                    <Icone trace={SIGNES.coche} taille={14} />
                    {remplir(t.dans_panier, { n: vrac ? `${nombre(dedans)} kg` : nombre(dedans) })}
                  </button>
                {:else}
                  <button class="btn ghost ajout" onclick={() => ajouterPanier(enseigne.id, article.objet)}>
                    <Icone trace={SIGNES.plus} taille={14} />
                    {t.au_panier}
                  </button>
                {/if}
              </span>
              {#if combustible && vue.etat.tutoriel >= TUTO.LIBRE}
                <span class="frais">
                  {remplir(t.frais_combustible, { pct: catalogue.metropole.regles.taxe_combustible_pct, tx: fraisPort(vue, catalogue, catalogue.metropole.regles.livraison_tx) })}
                </span>
              {/if}
              {#if flotte}
                {@const q = pasPanier(article.objet)}
                {@const prix = coutAchat(vue, catalogue, article, ville.id, q)}
                {@const libres = souteMax(flotte.flotte) - soute(flotte.flotte)}
                <button
                  class="lien soute"
                  disabled={jeu.occupe || prix > vue.etat.tx || q * (fiche(article.objet)?.poids_kg ?? 1) > libres + 1e-6}
                  onclick={() => emporter(article, flotte.numero)}
                >
                  {remplir(t.emporter, { nom: nomFlotte(vue, flotte.numero), tx: nombre(prix) })}
                </button>
              {/if}
            </div>
          </article>
        {/each}
      </div>
    </section>
  {/each}
</div>

<style>
  .vitrine {
    display: flex;
    flex-direction: column;
    gap: 22px;
    padding: 0 20px;
  }
  section {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  h2 {
    display: flex;
    align-items: baseline;
    gap: 12px;
    margin: 0;
  }
  h2 b {
    font: 700 16px var(--titre);
    letter-spacing: 0.14em;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  h2 span {
    font: 400 13px var(--corps);
    color: #8fb0d3;
  }
  .cartes {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(330px, 1fr));
    gap: 12px;
  }
  article {
    display: grid;
    grid-template-columns: 128px minmax(0, 1fr);
    min-height: 146px;
    background: rgba(4, 10, 22, 0.86);
    border: 1px solid rgba(120, 190, 255, 0.18);
  }
  article.dedans {
    border-color: rgba(95, 224, 160, 0.45);
  }
  .image {
    position: relative;
    display: block;
    overflow: hidden;
    background: radial-gradient(ellipse at 50% 60%, color-mix(in srgb, var(--vif) 14%, transparent), rgba(2, 6, 14, 0.95) 70%);
  }
  .image img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .sans {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    padding: 8px;
    color: var(--vif);
    font: 700 13px var(--titre);
    letter-spacing: 0.16em;
    text-align: center;
    text-transform: uppercase;
  }
  .corps {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
    padding: 12px 14px;
  }
  .nom {
    font: 600 16px var(--corps);
    color: #e8f3ff;
  }
  .effet {
    display: -webkit-box;
    overflow: hidden;
    font-size: 13px;
    line-height: 1.35;
    color: #8fb0d3;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
  }
  .possede {
    font-size: 12px;
    color: #7d95b8;
  }
  .bas {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    margin-top: auto;
    padding-top: 6px;
  }
  .prix {
    display: inline-flex;
    align-items: baseline;
    gap: 4px 8px;
    flex-wrap: wrap;
    font: 19px var(--mono);
    color: #e8f3ff;
    white-space: nowrap;
  }
  .prix small {
    font-size: 12px;
    color: #8fb0d3;
  }
  .ajout,
  .dans {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 34px;
    padding: 0 12px;
    white-space: nowrap;
  }
  .dans {
    border: 1px solid rgba(95, 224, 160, 0.5);
    background: rgba(95, 224, 160, 0.08);
    color: #5fe0a0;
    font: 600 13px var(--corps);
    cursor: pointer;
  }
  .lien {
    padding: 0;
    border: 0;
    background: none;
    color: #8fb0d3;
    font: inherit;
    text-decoration: underline;
    text-underline-offset: 2px;
    cursor: pointer;
  }
  .lien:hover:not(:disabled) {
    color: #e8f3ff;
  }
  .lien:disabled {
    opacity: 0.45;
    cursor: default;
  }
  .soute {
    align-self: flex-start;
    font-size: 12px;
  }
  .frais {
    font-size: 12px;
    line-height: 1.35;
    color: #7d95b8;
  }

  /* Peu d'articles : grandes cartes illustrées, deux par ligne. */
  .grandes .cartes {
    grid-template-columns: repeat(auto-fill, minmax(380px, 1fr));
  }
  .grandes article {
    grid-template-columns: none;
    grid-template-rows: auto 1fr;
  }
  .grandes .image {
    aspect-ratio: 16 / 10;
    max-height: 330px;
  }
  .grandes .image::after {
    content: '';
    position: absolute;
    inset: 0;
    background: linear-gradient(180deg, transparent 60%, rgba(4, 10, 22, 0.9));
  }
  .grandes .corps {
    gap: 6px;
    padding: 18px 22px 20px;
  }
  .grandes .nom {
    font-size: 22px;
  }
  .grandes .prix {
    font-size: 26px;
  }
  @media (max-width: 900px) {
    .vitrine {
      padding: 0 12px;
    }
    .cartes,
    .grandes .cartes {
      grid-template-columns: 1fr;
    }
    article {
      grid-template-columns: 96px minmax(0, 1fr);
    }
  }
</style>
