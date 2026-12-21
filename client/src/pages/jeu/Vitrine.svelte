<script lang="ts">
  // Le catalogue d'une enseigne qui vend, maquette V5 (D738 à D748) : des cartes au trait de la marque, sur
  // toute la largeur, rangées par famille. « Au panier » met l'article dans le panier de l'enseigne (D574) ;
  // un article déjà au panier montre « − n + » sur sa carte (23). Les Métropoles ne vendent que la Gen I (35).
  // Une flotte arrêtée en ville peut aussi emporter un article tout de suite (D544).
  import { agir, enStock, fiche, jeu, libelleQuantite, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { effetObjet } from '../../lib/batiments';
  import { nombre, remplir, taux } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { flottesFormees, nomFlotte, soute, souteMax, villeDe } from '../../lib/flottes';
  import { ui } from '../../lib/interface.svelte';
  import {
    achatDuJour,
    ajouterPanier,
    coutAchat,
    dansPanier,
    fraisPort,
    pasPanier,
    rachatDuJour,
    reglerPanier,
    tendance,
  } from '../../lib/ventes.svelte';
  import Tendance from './Tendance.svelte';
  import { dessinObjet } from '../../lib/icones';
  import { pret, TUTO } from '../../lib/visio.svelte';
  import { illustrationVitrine, venduEnMetropole, type Enseigne } from '../../lib/enseignes';
  import textes from '../../textes/fr.json';
  import type { Article } from '../../types/Article';
  import type { Ville } from '../../types/Ville';
  import type { VueBase } from '../../types/VueBase';

  let {
    vue,
    ville,
    enseigne,
    sansTitre = false,
  }: {
    vue: VueBase;
    ville: Ville;
    enseigne: Enseigne;
    /** Les onglets de la page disent déjà « Catalogue » : pas de titre en double (D747, 47). */
    sansTitre?: boolean;
  } = $props();

  const t = textes.jeu.ventes;
  const tv = textes.jeu.ville_v5.vitrine;
  const categories: Record<string, string> = textes.jeu.categories;
  const sousTitres: Record<string, string> = t.groupes;
  const titresGroupes: Record<string, string> = t.titres_groupes;
  const catalogue = jeu.catalogue!;
  const prixFormat = { format: taux };
  const libre = $derived(vue.etat.tutoriel >= TUTO.LIBRE);

  const articles = $derived(
    catalogue.metropole.article.filter(
      (a) =>
        a.compagnie === enseigne.id &&
        a.achat != null &&
        venduEnMetropole(a.objet, enseigne.id) &&
        // D984 : les kits d'Agency ont leurs cartes (places, installé, en route) au-dessus de la vitrine.
        catalogue.objets.objet.find((o) => o.id === a.objet)?.categorie !== 'kit' &&
        // D870 : pendant la prise en main, LePlein ne montre que le carburant, qu'on emporte dans la soute.
        (libre || a.objet === 'carburant'),
    ),
  );

  type Groupe = { cle: string; titre: string; sous: string; articles: Article[] };
  /** Les familles de la vitrine, dans l'ordre du catalogue : la Centrale (pompes, chaudières, turbines),
   * contre sol et contre air chez Defense Steel (D748), les structures de véhicule, la catégorie sinon. */
  const familles = $derived.by((): Groupe[] => {
    const liste: Groupe[] = [];
    for (const article of articles) {
      const f = fiche(article.objet);
      const categorie = f?.categorie ?? '';
      let cle = categorie;
      let titre = titresGroupes[categorie] ?? categories[categorie] ?? categorie;
      let sous = sousTitres[categorie] ?? '';
      const nef = catalogue.flottes.vaisseau.find((v) => v.id === article.objet);
      if (/^(?:pompe|chaudiere|turbine)_\d$/.test(article.objet)) {
        cle = 'centrale';
        titre = tv.centrale;
        sous = tv.centrale_sous;
      } else if (enseigne.id === 'defense_steel' && /^tourelle_/.test(article.objet)) {
        const air = /_air(_|$)/.test(article.objet);
        cle = air ? 'air' : 'sol';
        titre = air ? tv.contre_air : tv.contre_sol;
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
  /** D747 (47) : des rayons d'un ou deux articles se rangent dans une seule grille ; le rayon s'écrit sur l'image. */
  const fusion = $derived(familles.length >= 2 && familles.every((g) => g.articles.length <= 2));
  const groupes = $derived(
    fusion ? [{ cle: 'tout', titre: tv.catalogue, sous: '', articles: familles.flatMap((g) => g.articles) }] : familles,
  );
  function rayon(objet: string): string | null {
    return fusion ? (familles.find((g) => g.articles.some((a) => a.objet === objet))?.titre ?? null) : null;
  }

  /** La flotte arrêtée dans cette ville : elle peut emporter un article tout de suite (D544). */
  const flotte = $derived(flottesFormees(vue).find((f) => villeDe(f.flotte) === ville.id) ?? null);
  function emporter(article: Article, numero: number) {
    const q = pasPanier(article.objet);
    void agir(
      { type: 'acheter_sur_place', flotte: numero, objet: article.objet, quantite: q },
      remplir(textes.jeu.metropole.emporte, { nom: nomFlotte(vue, numero), quoi: libelleQuantite(article.objet, q) }),
    );
  }
  /** Ce que le joueur en a : Entrepôt, Centrale, et les véhicules du hangar (D750 : le Fox, ex-Buggy, est déjà là). */
  function possede(objet: string): number {
    const centrale = (vue.etat.centrale.stock as Record<string, number | undefined>)[objet] ?? 0;
    const hangar = vue.etat.hangar.filter((v) => v.modele === objet).length;
    return enStock(objet) + centrale + hangar;
  }
  function revendre(article: Article) {
    ui.acheteur = article.compagnie;
    ui.offre = article.objet;
  }
  /** D750 : la puissance d'une turbine dépend de la chaudière qui l'alimente. */
  function effet(objet: string): string | null {
    const e = effetObjet(catalogue, objet);
    if (e === null || !/^turbine_/.test(objet)) return e;
    return e.replace(/\s*·\s*[\d\s,.]+MW\/t/, ` · ${tv.turbine}`);
  }
</script>

<div class="vitrine">
  {#each groupes as groupe (groupe.cle)}
    <section aria-label={groupe.titre}>
      {#if !(sansTitre && groupes.length === 1)}
        <h2>
          <b>{groupe.titre}</b>
          {#if groupe.sous}<span class="sous">{groupe.sous}</span>{/if}
          <span class="n">{groupe.articles.length}</span>
          <span class="trait"></span>
        </h2>
      {/if}
      <div class="cartes">
        {#each groupe.articles as article (article.objet)}
          {@const photo = illustrationVitrine(article.objet)}
          {@const vrac = fiche(article.objet)?.vrac ?? false}
          {@const dedans = dansPanier(enseigne.id, article.objet)}
          {@const pas = pasPanier(article.objet)}
          {@const e = effet(article.objet)}
          {@const n = possede(article.objet)}
          {@const r = rayon(article.objet)}
          {@const combustible = fiche(article.objet)?.categorie === 'combustible'}
          <!-- Agency ne reprend que les pompes Gen I (D750, D935) : un prix de revente seulement sur les articles qui en ont un. -->
          {@const revente = article.vente != null}
          <article class:dedans={dedans > 0}>
            <span class="image">
              {#if photo}<img src={photo} alt="" loading="lazy" />{:else}{@const dessin = dessinObjet(article.objet, fiche(article.objet)?.categorie ?? '')}<span class="dessin"><Icone trace={dessin.trace} couleur={dessin.couleur} taille={46} /></span>{/if}
              {#if r}<span class="rayon">{r}</span>{/if}
            </span>
            <div class="corps">
              <b class="nom">{nomObjet(article.objet)}</b>
              {#if e}<span class="effet">{e}</span>{/if}
              <span class="possede">
                {remplir(t.tu_en_as, { n: n >= 1 ? quantiteCourte(article.objet, n) : '0' })}{#if revente}{' · '}{remplir(t.rachat, { tx: prixFormat.format(rachatDuJour(vue, catalogue, article.objet, article.compagnie) ?? 0) })}{/if}
                {#if revente && enStock(article.objet) >= 1}
                  · <button class="lien" onclick={() => revendre(article)}>{t.revendre}</button>
                {/if}
              </span>
              <span class="bas">
                <span class="prix">
                  {prixFormat.format(achatDuJour(vue, article, ville.id))}<small>{vrac ? 'TX/kg' : 'TX'}</small>
                  <Tendance pct={tendance(vue, ville.id, article.objet)} />
                </span>
                {#if !libre}
                  <!-- Pendant la prise en main, pas de panier : le carburant part dans la soute de la flotte. -->
                {:else if dedans > 0}
                  <span class="pas">
                    <span class="lab">{tv.dans_ton_panier}</span>
                    <span class="ctl">
                      <button aria-label={t.moins} onclick={() => reglerPanier(enseigne.id, article.objet, dedans - pas)}>
                        <Icone trace={SIGNES.moins} taille={14} />
                      </button>
                      <b>{nombre(dedans)}{vrac ? ' kg' : ''}</b>
                      <button aria-label={t.plus} onclick={() => ajouterPanier(enseigne.id, article.objet)}>
                        <Icone trace={SIGNES.plus} taille={14} />
                      </button>
                    </span>
                  </span>
                {:else}
                  <button class="ajout" onclick={() => ajouterPanier(enseigne.id, article.objet)}>
                    <Icone trace={SIGNES.plus} taille={14} />
                    {t.au_panier}
                  </button>
                {/if}
              </span>
              {#if combustible}
                <span class="frais">
                  {remplir(t.frais_combustible, { pct: catalogue.metropole.regles.taxe_combustible_pct, tx: fraisPort(vue, catalogue, catalogue.metropole.regles.livraison_tx) })}
                </span>
              {/if}
              {#if flotte}
                {@const prix = coutAchat(vue, catalogue, article, ville.id, pas)}
                {@const libres = souteMax(flotte.flotte) - soute(flotte.flotte)}
                <button
                  class="lien soute"
                  class:clignote={vue.etat.tutoriel === TUTO.ACHETER_CARBURANT && pret()}
                  disabled={jeu.occupe || prix > vue.etat.tx || pas * (fiche(article.objet)?.poids_kg ?? 1) > libres + 1e-6}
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
    display: flow-root;
    padding: 6px 18px 24px;
  }
  section {
    display: flow-root;
    margin-top: 18px;
  }
  h2 {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 0 0 12px;
    font: 700 15px/1 var(--titre);
    letter-spacing: 0.16em;
    text-transform: uppercase;
    color: #f2f6fc;
  }
  h2 b {
    color: var(--b-clair);
  }
  .sous {
    font: 400 13px/1.2 var(--corps);
    letter-spacing: 0;
    text-transform: none;
    color: #a9bfdc;
  }
  .n {
    font: 700 12px/1 var(--corps);
    letter-spacing: 0;
    color: #a9bfdc;
    padding: 4px 7px;
    border: 1px solid rgba(255, 255, 255, 0.16);
  }
  .trait {
    flex: 1;
    min-width: 20px;
    height: 1px;
    background: linear-gradient(90deg, var(--b-clair), rgba(255, 255, 255, 0.06) 60%);
    opacity: 0.6;
  }
  .cartes {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(196px, 1fr));
    gap: 12px;
  }
  article {
    position: relative;
    display: flex;
    flex-direction: column;
    min-width: 0;
    background: rgba(4, 10, 22, 0.82);
    border: 1px solid rgba(255, 255, 255, 0.1);
    clip-path: polygon(0 0, calc(100% - 14px) 0, 100% 14px, 100% 100%, 0 100%);
    backdrop-filter: blur(12px);
    overflow: hidden;
  }
  article::before {
    content: '';
    position: absolute;
    z-index: 2;
    left: 0;
    top: 0;
    width: 42px;
    height: 2px;
    background: var(--b-clair);
  }
  article.dedans {
    border-color: rgba(95, 224, 160, 0.55);
  }
  .image {
    position: relative;
    display: block;
    height: 112px;
    flex: none;
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
    background: #0b1220;
  }
  .dessin {
    display: grid;
    place-items: center;
    height: 100%;
  }
  .image img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .rayon {
    position: absolute;
    left: 8px;
    top: 8px;
    padding: 3px 7px;
    background: rgba(4, 10, 22, 0.88);
    color: #e8f0fa;
    font: 600 12px/1.2 var(--corps);
    letter-spacing: 0.04em;
  }
  .corps {
    display: flex;
    flex-direction: column;
    gap: 4px;
    flex: 1;
    min-width: 0;
    padding: 12px 14px 14px;
  }
  .nom {
    font: 700 15px/1.2 var(--corps);
    color: #f2f6fc;
  }
  .effet {
    font: 500 13px/1.3 var(--corps);
    color: #c9d6ea;
  }
  .possede {
    font: 500 12px/1.3 var(--corps);
    color: #a9bfdc;
  }
  .bas {
    margin-top: auto;
    padding-top: 10px;
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 8px;
    flex-wrap: wrap;
  }
  .prix {
    display: inline-flex;
    align-items: baseline;
    gap: 4px;
    font-family: var(--b-police);
    font-weight: var(--b-poids);
    font-style: var(--b-style);
    color: var(--b-clair);
    font-size: var(--b-prix, 24px);
    line-height: 1;
    white-space: nowrap;
  }
  .prix small {
    font: 700 12px/1 var(--corps);
    color: #a9bfdc;
  }
  .ajout {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 32px;
    padding: 0 12px;
    border: 1px solid var(--b-clair);
    border-radius: var(--b-rayon);
    background: transparent;
    color: var(--b-clair);
    font: 700 12px/1 var(--corps);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    cursor: pointer;
  }
  .ajout:hover {
    background: color-mix(in srgb, var(--b-clair) 14%, transparent);
  }
  .pas {
    display: inline-flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 4px;
  }
  .lab {
    font: 600 11px/1 var(--corps);
    color: #7ce0a8;
    letter-spacing: 0.02em;
  }
  .ctl {
    display: inline-flex;
    align-items: center;
    border: 1px solid #5fe0a0;
    border-radius: var(--b-rayon, 0);
    background: rgba(95, 224, 160, 0.1);
  }
  .ctl button {
    width: 34px;
    height: 32px;
    display: grid;
    place-items: center;
    background: none;
    border: 0;
    color: #c9f5dd;
    cursor: pointer;
  }
  .ctl button:hover {
    background: rgba(95, 224, 160, 0.18);
  }
  .ctl b {
    min-width: 30px;
    text-align: center;
    font: 700 15px/1 var(--corps);
    color: #e8fff2;
    font-variant-numeric: tabular-nums;
  }
  .lien {
    padding: 0;
    border: 0;
    background: none;
    color: #43d1ff;
    font: inherit;
    text-decoration: underline;
    cursor: pointer;
  }
  .lien:disabled {
    color: #6d7f95;
    cursor: not-allowed;
  }
  .soute {
    align-self: flex-start;
    margin-top: 6px;
    font-size: 12px;
  }
  .frais {
    margin-top: 6px;
    font: 400 12px/1.3 var(--corps);
    color: #a9bfdc;
  }
</style>
