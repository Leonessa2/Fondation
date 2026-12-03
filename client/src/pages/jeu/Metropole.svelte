<script lang="ts">
  // La Métropole : acheter et vendre auprès des compagnies (immédiat dans cette première version).
  import { agir, enStock, fiche, jeu, libelleQuantite, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { nombre, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { dessinObjet } from '../../lib/icones';
  import textes from '../../textes/fr.json';
  import type { Article } from '../../types/Article';
  import type { VueBase } from '../../types/VueBase';

  let { vue }: { vue: VueBase } = $props();

  const t = textes.jeu.metropole;
  const commun = textes.jeu.commun;
  const compagnies: Record<string, { nom: string; metier: string }> = textes.jeu.compagnies;
  const articles = jeu.catalogue!.metropole.article;

  const ORDRE = ['sellr', 'total', 'coop_miniere', 'latter_electronics', 'agency'];
  const etals = ORDRE.map((compagnie) => ({
    compagnie,
    articles: articles.filter((article) => article.compagnie === compagnie),
  })).filter((etal) => etal.articles.length > 0);

  const prixFormat = new Intl.NumberFormat('fr-FR', { maximumFractionDigits: 2 });

  /** Quantité saisie pour chaque article (par défaut : 100 kg de vrac, ou 1 unité). */
  let saisies = $state<Record<string, number | null>>({});

  function vrac(objet: string): boolean {
    return fiche(objet)?.vrac ?? false;
  }
  function quantite(article: Article): number {
    const saisie = saisies[article.objet];
    if (saisie === undefined) return vrac(article.objet) ? 100 : 1;
    if (saisie === null || !Number.isFinite(saisie) || saisie <= 0) return 0;
    return Math.floor(saisie);
  }
  function coutAchat(article: Article): number {
    return Math.max(1, Math.ceil(quantite(article) * (article.achat ?? 0) - 1e-9));
  }
  function gainVente(article: Article): number {
    return Math.floor(quantite(article) * (article.vente ?? 0) + 1e-9);
  }

  function acheter(article: Article) {
    const q = quantite(article);
    void agir(
      { type: 'acheter', objet: article.objet, quantite: q },
      remplir(t.achete, { quoi: libelleQuantite(article.objet, q) }),
    );
  }
  function vendre(article: Article) {
    const q = quantite(article);
    void agir(
      { type: 'vendre', objet: article.objet, quantite: q },
      remplir(t.vendu, { quoi: libelleQuantite(article.objet, q), tx: nombre(gainVente(article)) }),
    );
  }
</script>

<div class="metropole">
  <p class="aide">{t.intro}</p>

  {#each etals as etal (etal.compagnie)}
    <section>
      <header>
        <h2>{compagnies[etal.compagnie]?.nom ?? etal.compagnie}</h2>
        <p class="aide">{compagnies[etal.compagnie]?.metier ?? ''}</p>
      </header>
      <ul>
        {#each etal.articles as article (article.objet)}
          {@const dessin = dessinObjet(article.objet, fiche(article.objet)?.categorie ?? '')}
          {@const stock = enStock(article.objet)}
          {@const q = quantite(article)}
          {@const unite = vrac(article.objet) ? t.par_kg : t.par_unite}
          <li>
            <div class="article">
              <Icone trace={dessin.trace} couleur={dessin.couleur} />
              <div class="corps">
                <p class="nom">{nomObjet(article.objet)}</p>
                <p class="mono prix">
                  {#if article.achat !== undefined}
                    <span>{t.prix_achat} {prixFormat.format(article.achat)} {unite}</span>
                  {/if}
                  {#if article.vente !== undefined}
                    <span>{t.prix_vente} {prixFormat.format(article.vente)} {unite}</span>
                  {/if}
                </p>
                <p class="discret">{remplir(t.possede, { n: quantiteCourte(article.objet, stock) })}</p>
              </div>
            </div>
            <div class="comptoir">
              <label class="saisie">
                <input
                  type="number"
                  inputmode="numeric"
                  min="1"
                  step="1"
                  aria-label={remplir(t.quantite, { nom: nomObjet(article.objet) })}
                  value={q === 0 ? '' : q}
                  oninput={(evenement) => {
                    const valeur = evenement.currentTarget.valueAsNumber;
                    saisies[article.objet] = Number.isNaN(valeur) ? null : valeur;
                  }}
                />
                <span class="mono">{vrac(article.objet) ? t.kg : t.unites}</span>
              </label>
              {#if article.vente !== undefined && stock >= 1}
                <button class="lien-bouton tout" onclick={() => (saisies[article.objet] = Math.floor(stock))}>
                  {commun.tout}
                </button>
              {/if}
              <div class="boutons">
                {#if article.achat !== undefined}
                  {@const cout = coutAchat(article)}
                  <button
                    class="bouton petit"
                    class:bloque={q === 0 || cout > vue.etat.tx}
                    disabled={jeu.occupe || q === 0 || cout > vue.etat.tx}
                    onclick={() => acheter(article)}
                  >
                    {t.acheter} · {nombre(cout)} TX
                  </button>
                {/if}
                {#if article.vente !== undefined}
                  <button
                    class="bouton petit fantome"
                    class:bloque={q === 0 || q > stock}
                    disabled={jeu.occupe || q === 0 || q > stock}
                    onclick={() => vendre(article)}
                  >
                    {t.vendre} · +{nombre(gainVente(article))} TX
                  </button>
                {/if}
              </div>
            </div>
          </li>
        {/each}
      </ul>
    </section>
  {/each}
</div>

<style>
  .metropole {
    display: flex;
    flex-direction: column;
    gap: 1.4rem;
    max-width: 860px;
  }
  section {
    display: flex;
    flex-direction: column;
    gap: 0.6rem;
  }
  h2 {
    font-size: 1.15rem;
    letter-spacing: 0.16em;
    text-transform: uppercase;
    color: var(--accent);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    background: var(--verre);
    border: 1px solid var(--lisere);
  }
  li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.6rem 1.25rem;
    flex-wrap: wrap;
    padding: 0.7rem 0.9rem;
  }
  li + li {
    border-top: 1px solid var(--lisere);
  }
  .article {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    flex: 1 1 220px;
    min-width: 0;
  }
  .corps {
    min-width: 0;
  }
  .nom {
    font-weight: 600;
  }
  .prix {
    display: flex;
    flex-wrap: wrap;
    gap: 0 0.9rem;
    font-size: 0.88rem;
    color: var(--secondaire);
  }
  .comptoir {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    flex-wrap: wrap;
    gap: 0.5rem 0.75rem;
  }
  .saisie {
    display: inline-flex;
    align-items: center;
    gap: 0.4rem;
    color: var(--secondaire);
  }
  input {
    width: 6.2rem;
    min-height: 40px;
    padding: 0 0.6rem;
    border: 1px solid var(--lisere-fort);
    border-radius: 3px;
    background: rgba(2, 6, 14, 0.7);
    color: var(--texte);
    font: 1rem var(--mono);
    text-align: right;
  }
  input:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 0;
  }
  .tout {
    align-self: center;
    padding: 0.5rem 0.1rem;
    font-size: 0.9rem;
  }
  .boutons {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 0.5rem;
  }
  @media (max-width: 560px) {
    .comptoir {
      flex: 1 1 100%;
      justify-content: flex-start;
    }
    .boutons {
      flex: 1 1 100%;
      justify-content: flex-start;
    }
  }
</style>
