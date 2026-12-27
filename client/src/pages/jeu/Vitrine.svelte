<script lang="ts">
  import { monnaie } from '../../lib/monnaie.svelte';
  // Le catalogue d'une enseigne qui vend, maquette V5 (D738 à D748) : des cartes au trait de la marque, sur
  // toute la largeur, rangées par famille. « Au panier » met l'article dans le panier de l'enseigne (D574) ;
  // un article déjà au panier montre « − n + » sur sa carte (23). Les Métropoles ne vendent que la Gen I (35).
  // Une flotte arrêtée en ville peut aussi emporter un article tout de suite (D544).
  import { onMount } from 'svelte';
  import { agir, contenuCargo, enStock, fiche, jeu, libelleQuantite, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { objetsManquants } from '../../lib/besoins';
  import { effetObjet, sorteDe } from '../../lib/batiments';
  import { nombre, poids, remplir, taux } from '../../lib/format';
  import { OBJET as MECHA, ouMonter } from '../../lib/excavation';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { flottesFormees, manquants, nomFlotte, PROPULSION, soute, souteMax, villeDe } from '../../lib/flottes';
  import { ui } from '../../lib/interface.svelte';
  import {
    achatDuJour,
    ajouterPanier,
    cherche,
    coutAchat,
    ouvertA,
    dansPanier,
    dernierPanier,
    fraisPort,
    pasPanier,
    pleinCentrale,
    rachatDuJour,
    reglerPanier,
    reprendrePanier,
    tendance,
  } from '../../lib/ventes.svelte';
  import QuantitePanier from './QuantitePanier.svelte';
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
  /** D1432 (Z13) : le rayon dit où l'objet se pose, pas son nom de famille technique. */
  const poses: Record<string, string> = t.poses;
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
      let titre = poses[categorie] ?? titresGroupes[categorie] ?? categories[categorie] ?? categorie;
      let sous = poses[categorie] ? '' : (sousTitres[categorie] ?? '');
      const nef = catalogue.flottes.vaisseau.find((v) => v.id === article.objet);
      if (/^(?:pompe|chaudiere|turbine)_\d$/.test(article.objet)) {
        cle = 'centrale';
        titre = tv.centrale;
        sous = tv.centrale_sous;
      } else if (enseigne.id === 'defense_steel' && /^tourelle_/.test(article.objet)) {
        // D1326 : une tourelle vise le sol et l'air ; un seul rayon.
        cle = 'tourelles';
        titre = tv.tourelles;
        sous = '';
      } else if (/^munitions_/.test(article.objet)) {
        cle = 'munitions';
        titre = tv.munitions;
        sous = '';
      } else if (nef && enseigne.id === 'open_security') {
        // D1788 : l'escouade, avec ce qui l'équipe.
        cle = 'unite';
        titre = poses.unite;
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
  // --- D1432 (Z6) : trier un long catalogue, par rayon, par usage et par moyens -------------------
  const LONG = 8;
  let rayonVu = $state<string | null>(null);
  let seulUtile = $state(false);
  let seulPayable = $state(false);

  const vehicules = $derived([...vue.etat.hangar, ...vue.etat.flottes.flatMap((f) => f.vaisseaux)]);
  /** Les tourelles posées de cette famille : au Périmètre et sur les véhicules. */
  function tourellesPosees(famille: string): number {
    const est = (o: string) => o.startsWith(`tourelle_${famille}_`);
    const surVehicules = vehicules.reduce(
      (n, v) =>
        n +
        Object.values(v.contenus)
          .flatMap((c) => Object.entries(c ?? {}))
          .filter(([o]) => est(o))
          .reduce((s, [, q]) => s + (q ?? 0), 0),
      0,
    );
    return vue.etat.tourelles.filter(est).length + surVehicules;
  }
  /** Z12 : « Pour tes 2 T-Magique » sur les munitions que tirent ses tourelles. */
  function pourTourelles(objet: string): string | null {
    const famille = /^munitions_([a-z]+)$/.exec(objet)?.[1];
    const n = famille ? tourellesPosees(famille) : 0;
    if (n < 1) return null;
    return remplir(n === 1 ? tv.pour_tourelle : tv.pour_tourelles, { n: nombre(n), nom: nomObjet(`tourelle_${famille}`) });
  }
  /** Utile à la colonie, telle qu'elle est : ce qu'elle brûle ou tire, et ce qui a une place libre où se poser. */
  function utile(objet: string): boolean {
    if (/^munitions_/.test(objet)) return pourTourelles(objet) !== null;
    if (/^tourelle_/.test(objet)) return vue.places.tourelles > vue.etat.tourelles.length;
    if (catalogue.production.perimetre.module.some((m) => m.id === objet)) return vue.places.perimetre.some((l) => l.tourelles.length > 0 && !l.module);
    if (fiche(objet)?.categorie === 'combustible') {
      return ((vue.bilan.centrale.combustibles_kg_h as Record<string, number | undefined>)[objet] ?? 0) > 0;
    }
    // D1652 : un équipement que le mécha n'a pas encore, et qui y trouve sa place.
    const mecha = vue.etat.excavation?.mecha;
    if (fiche(objet)?.categorie === 'mecha')
      return !!mecha && enStock(objet) < 1 && !mecha.equipements.some((e) => `${MECHA}${e.objet}` === objet) && !!ouMonter(catalogue.excavation, mecha, objet);
    const pose = sorteDe(objet);
    if (pose?.sorte === 'robots') return vue.places.robots > vue.etat.foreuse.robots.length;
    if (pose?.sorte === 'baies' || pose?.sorte === 'personnel')
      return vue.places.personnel > vue.etat.commandement.personnel.length + vue.etat.commandement.baies.length;
    if (catalogue.flottes.vaisseau.some((v) => v.id === objet)) return vue.places.vaisseaux > vue.etat.hangar.length;
    if (catalogue.flottes.equipement.some((e) => e.id === objet)) {
      const propulsion = objet === 'veh_moteur' || objet === 'veh_turbine';
      return vehicules.some((v) => manquants(v).some((m) => m === objet || (propulsion && m === PROPULSION)));
    }
    return false;
  }
  const long = $derived(libre && articles.length > LONG);
  const utiles = $derived(long ? articles.filter((a) => utile(a.objet)).length : 0);
  function garde(a: Article): boolean {
    if (!long) return true;
    if (seulUtile && !utile(a.objet)) return false;
    return !seulPayable || coutAchat(vue, catalogue, a, ville.id, pasPanier(a.objet)) <= vue.etat.tx;
  }
  /** D1790 : ce qui manque à la colonie passe devant, dans son rayon et parmi les rayons. */
  const manque = $derived(libre ? objetsManquants(vue, catalogue) : new Set<string>());
  const devant = (a: Article, b: Article) => Number(manque.has(b.objet)) - Number(manque.has(a.objet));
  const rayonDevant = (g: Groupe) => Number(g.articles.some((a) => manque.has(a.objet)));
  const triees = $derived(
    familles
      .filter((g) => !long || rayonVu === null || g.cle === rayonVu)
      .map((g) => ({ ...g, articles: g.articles.filter(garde).sort(devant) }))
      .sort((a, b) => rayonDevant(b) - rayonDevant(a))
      .filter((g) => g.articles.length > 0),
  );

  // Venu de « Où trouver… » : l'article cherché vient sous les yeux.
  let vise = $state<string | null>(null);
  onMount(() => {
    const objet = cherche.objet;
    cherche.objet = null;
    if (objet === null || !articles.some((a) => a.objet === objet)) return;
    vise = objet;
    requestAnimationFrame(() => document.getElementById(`article-${objet}`)?.scrollIntoView({ block: 'center' }));
  });

  // « Le même panier » (1.4) : il se remplit, le joueur valide.
  const dernier = $derived(libre ? dernierPanier(catalogue, enseigne.id) : []);
  const panierVide = $derived(articles.every((a) => dansPanier(enseigne.id, a.objet) === 0));

  /** D747 (47) : des rayons d'un ou deux articles se rangent dans une seule grille ; le rayon s'écrit sur l'image. */
  const fusion = $derived(familles.length >= 2 && familles.every((g) => g.articles.length <= 2));
  const groupes = $derived(
    fusion ? [{ cle: 'tout', titre: tv.catalogue, sous: '', articles: triees.flatMap((g) => g.articles).sort(devant) }] : triees,
  );
  /** Les petites familles se rangent côte à côte : la vitrine est une grille de `colonnes` cartes, et chaque famille en
   * prend autant qu'elle a d'articles. */
  let largeur = $state(0);
  const colonnes = $derived(ui.etroit ? 2 : Math.max(1, Math.floor((largeur + 12) / (172 + 12))));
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
  /** Ce que le joueur en a : Entrepôt, Centrale, mécha, et les véhicules du hangar (D750 : le Fox, ex-Buggy, est déjà là). */
  function possede(objet: string): number {
    const centrale = (vue.etat.centrale.stock as Record<string, number | undefined>)[objet] ?? 0;
    const hangar = vue.etat.hangar.filter((v) => v.modele === objet).length;
    const m = vue.etat.excavation?.mecha;
    const mecha = m ? [m.chassis, ...m.equipements.map((e) => e.objet)].filter((o) => `${MECHA}${o}` === objet).length : 0;
    return enStock(objet) + centrale + hangar + mecha;
  }
  /** D1770 : ce que l'enseigne reprend sans le vendre, quand le joueur en a. */
  const reprises = $derived(
    libre ? catalogue.metropole.article.filter((a) => a.compagnie === enseigne.id && a.vente != null && !articles.includes(a) && enStock(a.objet) >= 1) : [],
  );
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
  {#if dernier.length > 0 && panierVide}
    <button class="memes" onclick={() => reprendrePanier(catalogue, enseigne.id)}>
      <b>{t.meme_panier}</b>
      <span>{contenuCargo(dernier, true)}</span>
    </button>
  {/if}
  {#if long}
    <div class="filtres" role="group" aria-label={tv.filtres}>
      <button aria-pressed={rayonVu === null} onclick={() => (rayonVu = null)}>{tv.tout} <small>{articles.length}</small></button>
      {#if familles.length > 1}
        {#each familles as g (g.cle)}
          <button aria-pressed={rayonVu === g.cle} onclick={() => (rayonVu = rayonVu === g.cle ? null : g.cle)}>
            {g.titre} <small>{g.articles.length}</small>
          </button>
        {/each}
      {/if}
      {#if utiles > 0}
        <button class="usage" aria-pressed={seulUtile} onclick={() => (seulUtile = !seulUtile)}>{tv.utile} <small>{utiles}</small></button>
      {/if}
      <button class="usage" aria-pressed={seulPayable} onclick={() => (seulPayable = !seulPayable)}>{tv.payable}</button>
    </div>
    {#if groupes.length === 0}<p class="rien">{tv.aucun}</p>{/if}
  {/if}
  <div class="familles" bind:clientWidth={largeur} style:--cols={colonnes}>
  {#each groupes as groupe (groupe.cle)}
    <section aria-label={groupe.titre} style:--n={ui.etroit ? colonnes : Math.min(colonnes, groupe.articles.length)}>
      {#if !(sansTitre && groupes.length === 1)}
        <h2>
          <b>{groupe.titre}</b>
          {#if groupe.sous && groupe.articles.length > 2}<span class="sous">{groupe.sous}</span>{/if}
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
          <!-- Un prix de revente seulement sur les articles qui en ont un (D750, D1770). -->
          {@const revente = article.vente != null}
          {@const tours = pourTourelles(article.objet)}
          <article id={`article-${article.objet}`} class:dedans={dedans > 0} class:vise={vise === article.objet}>
            <span class="image">
              {#if photo}<img src={photo} alt="" loading="lazy" />{:else}{@const dessin = dessinObjet(article.objet, fiche(article.objet)?.categorie ?? '')}<span class="dessin"><Icone trace={dessin.trace} couleur={dessin.couleur} taille={46} /></span>{/if}
              {#if r}<span class="rayon">{r}</span>{/if}
              {#if manque.has(article.objet)}<i class="besoin" title={textes.jeu.ville_v5.annuaire.besoin}></i>{/if}
            </span>
            <div class="corps">
              <b class="nom">{nomObjet(article.objet)}</b>
              {#if e}<span class="effet">{e}</span>{/if}
              {#if tours}<span class="tours">{tours}</span>{/if}
              <span class="possede">
                {remplir(t.tu_en_as, { n: n >= 1 ? quantiteCourte(article.objet, n) : '0' })}{#if revente}{' · '}{remplir(t.rachat, { tx: prixFormat.format(rachatDuJour(vue, catalogue, article.objet, article.compagnie) ?? 0) })}{/if}
                {#if revente && enStock(article.objet) >= 1}
                  · <button class="lien" onclick={() => revendre(article)}>{t.revendre}</button>
                {/if}
              </span>
              <span class="bas">
                <span class="prix">
                  {prixFormat.format(achatDuJour(vue, article, ville.id))}<small>{vrac ? `${monnaie.sigle}/kg` : monnaie.sigle}</small>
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
                      <QuantitePanier enseigne={enseigne.id} objet={article.objet} quantite={dedans} />
                      <button aria-label={t.plus} onclick={() => ajouterPanier(enseigne.id, article.objet)}>
                        <Icone trace={SIGNES.plus} taille={14} />
                      </button>
                    </span>
                  </span>
                {:else}
                  <button class="ajout" disabled={!ouvertA(article, vue.etat.ligue)} onclick={() => ajouterPanier(enseigne.id, article.objet)}>
                    {#if ouvertA(article, vue.etat.ligue)}<Icone trace={SIGNES.plus} taille={14} /> {t.au_panier}{:else}{remplir(textes.jeu.office.reserve, { ligue: [article.ligue!, ...(article.aussi ?? [])].map((l) => l.charAt(0).toUpperCase() + l.slice(1)).join(' · ') })}{/if}
                  </button>
                {/if}
              </span>
              {#if libre && article.objet === 'charbon'}
                {@const plein = pleinCentrale(vue, catalogue, article, ville.id)}
                {#if plein >= pas && plein !== dedans}
                  <button class="lien plein" onclick={() => reglerPanier(enseigne.id, article.objet, plein)}>{remplir(t.le_plein, { kg: poids(plein) })}</button>
                {/if}
              {/if}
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
                  disabled={jeu.occupe || !ouvertA(article, vue.etat.ligue) || prix > vue.etat.tx || pas * (fiche(article.objet)?.poids_kg ?? 1) > libres + 1e-6}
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
  {#if reprises.length > 0}
    <section class="reprises" aria-label={tv.reprend}>
      <h2><b>{tv.reprend}</b><span class="n">{reprises.length}</span><span class="trait"></span></h2>
      <ul>
        {#each reprises as a (a.objet)}
          <li>
            <span class="nom">{libelleQuantite(a.objet, Math.floor(enStock(a.objet)))}</span>
            <span class="prix">{prixFormat.format(rachatDuJour(vue, catalogue, a.objet, a.compagnie) ?? 0)}<small>{fiche(a.objet)?.vrac ? `${monnaie.sigle}/kg` : monnaie.sigle}</small></span>
            <button class="lien" onclick={() => revendre(a)}>{t.revendre}</button>
          </li>
        {/each}
      </ul>
    </section>
  {/if}
  {#if libre && articles.length <= 3 && articles.some((a) => /_1$/.test(a.objet))}
    <!-- Z20 : une page de deux ou trois articles dit d'où vient la suite (D746, 36). -->
    <p class="rien">{textes.jeu.ville_v5.annuaire.gen_i}{textes.jeu.ville_v5.annuaire.gen_suite}</p>
  {/if}
</div>

<style>
  .besoin {
    position: absolute;
    top: 8px;
    right: 8px;
    width: 12px;
    height: 12px;
    border: 2px solid #08101c;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 0 10px 3px var(--b-vif);
  }
  .vitrine {
    display: flow-root;
    padding: 6px 18px 24px;
  }
  .familles {
    display: grid;
    grid-template-columns: repeat(var(--cols), minmax(0, 1fr));
    gap: 12px;
    margin-top: 18px;
  }
  /* Le titre et les cartes de deux familles voisines restent alignés. */
  section {
    grid-column: span var(--n);
    grid-row: span 2;
    display: grid;
    grid-template-rows: subgrid;
    min-width: 0;
  }
  .memes {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 4px 12px;
    max-width: 100%;
    margin-top: 14px;
    padding: 10px 14px;
    background: rgba(4, 10, 22, 0.82);
    border: 1px solid var(--b-clair);
    border-radius: var(--b-rayon);
    color: #a9bfdc;
    font: 500 13px/1.35 var(--corps);
    text-align: left;
    cursor: pointer;
  }
  .memes b {
    color: var(--b-clair);
    font-weight: 700;
  }
  .memes:hover {
    background: color-mix(in srgb, var(--b-clair) 14%, rgba(4, 10, 22, 0.82));
  }
  .filtres {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-top: 16px;
  }
  .filtres button {
    padding: 8px 12px;
    background: rgba(4, 10, 22, 0.82);
    border: 1px solid rgba(255, 255, 255, 0.16);
    color: #c9d6ea;
    font: 600 13px/1.1 var(--corps);
    cursor: pointer;
  }
  .filtres small {
    margin-left: 4px;
    font-size: 12px;
    color: #a9bfdc;
  }
  .filtres button:hover {
    border-color: rgba(255, 255, 255, 0.4);
  }
  .filtres button[aria-pressed='true'] {
    border-color: var(--b-clair);
    color: #fff;
    background: color-mix(in srgb, var(--b-clair) 16%, rgba(4, 10, 22, 0.82));
  }
  .filtres .usage {
    border-style: dashed;
  }
  .filtres .usage[aria-pressed='true'] {
    border-style: solid;
  }
  .reprises {
    margin-top: 22px;
  }
  .reprises ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 320px), 1fr));
    gap: 6px 12px;
  }
  .reprises li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    align-items: center;
    gap: 12px;
    min-height: 44px;
    padding: 0 12px;
    background: rgba(8, 18, 34, 0.82);
    border: 1px solid rgba(130, 170, 215, 0.2);
  }
  .reprises .prix {
    font-size: 15px;
  }
  .rien {
    margin: 18px 0 0;
    font: 400 13px/1.4 var(--corps);
    color: #a9bfdc;
  }
  .tours {
    font: 600 13px/1.3 var(--corps);
    color: #7ce0a8;
  }
  h2 {
    display: flex;
    align-items: center;
    gap: 10px;
    align-self: end;
    margin: 8px 0 0;
    font: 700 15px/1.15 var(--titre);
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
  h2 b {
    min-width: 0;
  }
  .cartes {
    display: grid;
    grid-template-columns: repeat(var(--n), minmax(0, 1fr));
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
  article.vise {
    border-color: var(--b-clair);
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
  /* D1790 : un article réservé à une autre ligue. */
  .ajout:disabled {
    padding: 0;
    border: 0;
    color: #ffb547;
    font-weight: 600;
    letter-spacing: 0;
    text-transform: none;
    text-align: left;
    cursor: default;
  }
  .ajout:hover:enabled {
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
  .plein {
    align-self: flex-start;
    font-weight: 600;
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
  /* Téléphone (M10, M16) : deux colonnes, des gestes au doigt. */
  @media (max-width: 900px) {
    .vitrine {
      padding: 2px 12px 20px;
    }
    .cartes {
      gap: 8px;
    }
    .image {
      height: 92px;
    }
    .corps {
      padding: 10px;
    }
    .filtres {
      flex-wrap: nowrap;
      margin-inline: -12px;
      padding: 0 12px;
      overflow-x: auto;
      scrollbar-width: none;
    }
    .filtres button {
      flex: none;
      min-height: 44px;
    }
    .ajout {
      height: 44px;
    }
    .ajout,
    .pas {
      width: 100%;
      justify-content: center;
    }
    .pas {
      align-items: stretch;
    }
    .lab {
      font-size: 12px;
    }
    .ctl {
      justify-content: space-between;
    }
    .ctl button {
      width: 44px;
      height: 44px;
    }
    .lien {
      min-height: 44px;
    }
    .soute {
      min-height: 44px;
      text-align: left;
    }
  }
</style>
