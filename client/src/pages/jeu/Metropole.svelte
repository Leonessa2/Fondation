<script lang="ts">
  // La Métropole (maquettes Metropole et Compagnie) : la rue des enseignes, puis le « site » de
  // chaque compagnie à ses couleurs, avec son catalogue. Ventes et achats partent par cargo (D529,
  // D553) ; une flotte en ville emporte ses achats tout de suite (D544).
  import { agir, enStock, fiche, jeu, libelleQuantite, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { effetObjet } from '../../lib/batiments';
  import { CHEMIN_RESUME, cheminCompagnie, cheminVille } from '../../lib/ecrans';
  import { ANNONCES, enseigneDe, ENSEIGNES, QUARTIERS } from '../../lib/enseignes';
  import { duree, nombre, rebours, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { dessinObjet, SIGNES } from '../../lib/icones';
  import { IMAGES, photoObjet } from '../../lib/images';
  import Lien from '../../lib/Lien.svelte';
  import Repere from '../../lib/Repere.svelte';
  import { flottesFormees, nomFlotte, soute, souteMax, villeDe } from '../../lib/flottes';
  import { ui } from '../../lib/interface.svelte';
  import { nomVille, trajet, villeProche, villesConnues } from '../../lib/villes';
  import { ecart } from '../../lib/carte';
  import { pointRepair } from '../../lib/ventes.svelte';
  import { attente, batimentVise, choixVille, pret, TUTO, TUTO_FINI } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { Article } from '../../types/Article';
  import AvisRecherche from './AvisRecherche.svelte';
  import TikiBar from './TikiBar.svelte';
  import ComptoirPage from './Comptoir.svelte';
  import CentreRecyclage from './CentreRecyclage.svelte';
  import OpenSecurity from './OpenSecurity.svelte';
  import CoyoTech from './CoyoTech.svelte';
  import Ligues from './Ligues.svelte';
  import Annuaire from './Annuaire.svelte';
  import EnseignePage from './Enseigne.svelte';
  import Rachat from './Rachat.svelte';
  import Vitrine from './Vitrine.svelte';
  import type { Ville } from '../../types/Ville';
  import type { VueBase } from '../../types/VueBase';

  let { vue, ville, compagnie }: { vue: VueBase; ville: Ville; compagnie: string | null } = $props();

  const t = textes.jeu.metropole;
  const compagnies: Record<string, { nom: string; metier: string; slogan: string }> = textes.jeu.compagnies;
  const quartiers: Record<string, { nom: string; devise: string }> = t.quartiers;
  const categories: Record<string, string> = textes.jeu.categories;
  const catalogue = jeu.catalogue!;
  const articles = catalogue.metropole.article;

  // D864 : un menu rapide vers les deux autres Métropoles, à leur distance de la base (à vol d'oiseau).
  // Seulement celles que le joueur connaît déjà : pendant la prise en main, il n'en a qu'une.
  const autres = $derived(
    villesConnues(vue)
      .filter((v) => v.id !== ville.id)
      .map((v) => {
        const p = catalogue.carte.villes[v.id];
        const [dx, dy] = p ? ecart(vue.base, p) : [0, 0];
        return { id: v.id, km: Math.hypot(dx, dy) * catalogue.flottes.regles.km_par_u };
      }),
  );

  const planetes: Record<string, string> = textes.jeu.planetes;
  const planete = $derived(planetes[jeu.planete] ?? jeu.planete);

  // Chaque Métropole a sa propre compagnie d'achat de minerai ; les autres enseignes sont partout (D539).
  const toutes = $derived(
    ENSEIGNES.filter(
      (enseigne) =>
        enseigne.id === 'repair' ||
        (['chambre', 'avis', 'tiki_bar', 'comptoir', 'recyclage', 'open_security'].includes(enseigne.id) &&
          vue.etat.tutoriel >= TUTO.LIBRE) ||
        (enseigne.id === ANNONCES && vue.etat.tutoriel >= TUTO.OUVRIR_ANNONCES && catalogue.missions.villes.includes(ville.id)) ||
        (articles.some((article) => article.compagnie === enseigne.id) &&
          (enseigne.id === ville.acheteur || !catalogue.metropole.ville.some((v) => v.acheteur === enseigne.id))),
    ),
  );
  // Pendant la prise en main, seul l'acheteur de minerai répond (D524), puis Repair ; et pour la
  // deuxième vente, seulement celui de la Métropole la plus proche.
  const acheteurOuvert = $derived(
    vue.etat.tutoriel < TUTO.REVENDRE ||
      vue.etat.tutoriel >= TUTO.LIBRE ||
      (vue.etat.tutoriel < TUTO.OUVRIR_ANNONCES && ville.id === villeProche().id),
  );
  const debut = $derived(vue.etat.tutoriel < TUTO_FINI);
  const ouvertes = $derived(
    debut
      ? toutes.filter(
          (e) =>
            e.id === ANNONCES ||
            (e.id === ville.acheteur && acheteurOuvert) ||
            (e.id === 'repair' && vue.etat.tutoriel >= TUTO.COMMANDER_REPAIR) ||
            // Total ouvre quand on vient chercher du carburant, Sellr pour vendre les minerais raffinés (D544).
            (e.id === 'total' && vue.etat.tutoriel >= TUTO.ACHETER_CARBURANT) ||
            (e.id === 'sellr' && vue.etat.tutoriel >= TUTO.LIBRE) ||
            (['chambre', 'avis', 'tiki_bar', 'comptoir', 'recyclage', 'open_security'].includes(e.id) &&
              vue.etat.tutoriel >= TUTO.LIBRE),
        )
      : toutes,
  );
  const enseigne = $derived(ouvertes.find((e) => e.id === compagnie) ?? null);
  // D626 : la Chambre de Commerce est à la Capitale (on y entre depuis la carte), plus dans les quartiers.
  const enVille = $derived(toutes.filter((e) => e.id !== 'chambre'));
  const ouvertesEnVille = $derived(ouvertes.filter((e) => e.id !== 'chambre'));
  // En jeu libre, maquette V5 (D740) : toutes les enseignes sur la page de la Métropole, rangées par quartier,
  // et chaque enseigne a sa page à ses couleurs (Enseigne.svelte). Pendant la prise en main, la rue d'avant
  // reste : l'IA y fait clignoter l'enseigne visée.
  const libre = $derived(vue.etat.tutoriel >= TUTO.LIBRE);
  // Le visiophone y montre tous les paniers en cours.
  $effect(() => {
    ui.paniersVille = libre && enseigne === null ? ville.id : null;
    return () => {
      ui.paniersVille = null;
    };
  });

  // --- La rue (D557, sur l'exemple de Jonathan) ------------------------------------------------
  /** « de Teide », « d'Aliare ». */
  const de = $derived(/^[aeiouyâéèêîôû]/i.test(planete) ? 'd’' : 'de ');
  /** Les cargos en route vers la base, le plus proche d'abord. */
  const enRoute = $derived([...vue.etat.commandes].sort((x, y) => x.arrivee - y.arrivee));
  function libelleRoute(c: (typeof vue.etat.commandes)[number]): string {
    if (c.compagnie === 'repair') return remplir(t.route_repair, { points: nombre(c.quantite) });
    const quoi = libelleQuantite(c.objet, c.quantite);
    return c.achat ? quoi : remplir(t.route_vente, { quoi });
  }
  /** Un conseil par quartier quand il répond à la situation du joueur (D72), sinon rien. */
  function conseil(quartier: string): string | null {
    const ouverte = (id: string) => ouvertes.some((e) => e.id === id);
    const nom = (id: string) => compagnies[id]?.nom ?? id;
    if (quartier === 'marchand' && ouverte(ville.acheteur)) {
      return contratActif
        ? remplir(t.conseils.contrat, { nom: nom(ville.acheteur), temps: duree(finContrat - vue.maintenant) })
        : remplir(t.conseils.acheteur, { nom: nom(ville.acheteur) });
    }
    if (quartier === 'industrie' && etape >= TUTO.LIBRE) return remplir(t.conseils.cargo, { temps: trajet(delaiAchat) });
    if (quartier === 'promenade') {
      const combustible = Object.values(vue.etat.centrale.stock as Record<string, number>).reduce((n, q) => n + q, 0);
      if (ouverte('total') && combustible < 200) return t.conseils.combustible;
      const restent = catalogue.missions.mission.filter((m) => !vue.etat.missions_faites.includes(m.id)).length;
      if (ouverte(ANNONCES) && restent > 0) return remplir(t.conseils.missions, { n: restent });
    }
    return null;
  }
  /** Le lien d'une enseigne clignote quand la prise en main y envoie le joueur. */
  function visee(id: string): boolean {
    return Boolean(id === ville.acheteur ? viser : id === ANNONCES ? viserAnnonces : id === 'total' ? viserTotal : id === 'repair' && viserRepair);
  }
  // Tant que le premier chapitre n'est pas fini, l'acheteur n'a qu'une offre : le minerai brut (D529).
  const etape = $derived(vue.etat.tutoriel);
  const viser = $derived((etape === TUTO.VENDRE_MINERAI || etape === TUTO.REVENDRE) && pret() && !choixVille());
  // Sur téléphone, le chemin du retour à la base passe par ces liens : ils clignotent quand l'IA le demande.
  const retourBase = $derived(
    ui.etroit &&
      (attente() === 'base' ||
        (pret() && batimentVise(etape) !== null) ||
        choixVille() || (etape === TUTO.REVENDRE && pret() && ville.id !== vue.etat.metropole)),
  );
  // Les annonces de missions (D541) : le détail s'ouvre dans le visiophone.
  const viserAnnonces = $derived(
    etape === TUTO.OUVRIR_ANNONCES && pret() && compagnie !== ANNONCES,
  );
  const annonces: Record<string, { titre: string; texte: string }> = textes.jeu.missions;
  const a = textes.jeu.annonces;
  /** L'IA envoie le joueur acheter du carburant chez Total. */
  const viserTotal = $derived(etape === TUTO.ACHETER_CARBURANT && pret() && compagnie !== 'total');
  /** La flotte arrêtée dans cette ville : on peut y charger ce qu'on achète (D544). */
  const flotte = $derived(flottesFormees(vue).find((f) => villeDe(f.flotte) === ville.id) ?? null);
  const viserRepair = $derived(etape === TUTO.COMMANDER_REPAIR && pret());
  // Repair : répare les dégâts généraux de la base ; le détail s'ouvre dans le visiophone (D531).
  const dejaBon = $derived(vue.etat.degats_pct <= 0);
  const quaiOccupe = $derived(
    vue.etat.commandes.length >= catalogue.metropole.regles.quais_base + (vue.etat.batiments.quai?.niveau ?? 0),
  );
  const etal = $derived(
    enseigne === null
      ? []
      : articles.filter(
          (article) =>
            article.compagnie === enseigne.id &&
            (etape >= TUTO.LIBRE ||
              // Le carburant reste en vitrine une fois le plein fait : la page ne se vide pas sous les yeux.
              article.objet === (etape >= TUTO.ACHETER_CARBURANT ? 'carburant' : 'minerai_brut')),
        ),
  );

  const prixFormat = new Intl.NumberFormat('fr-FR', { maximumFractionDigits: 2 });

  // --- Jeu libre : la maquette v4 (D577). Les enseignes qui vendent montrent leurs cartes et leur
  // panier (D574) ; les acheteurs, ce que le joueur peut leur vendre en un lot (D571). Pendant la
  // prise en main, le catalogue d'avant reste, avec ses boutons guidés.
  const vitrine = $derived.by((): 'vente' | 'rachat' | null => {
    if (enseigne === null || etape < TUTO.LIBRE || enseigne.id === 'repair' || enseigne.id === ANNONCES) return null;
    const siens = articles.filter((a) => a.compagnie === enseigne.id);
    if (siens.some((a) => a.achat != null)) return 'vente';
    return siens.some((a) => a.vente != null) ? 'rachat' : null;
  });
  // Le visiophone montre le panier de l'enseigne ouverte.
  $effect(() => {
    ui.panier = vitrine === 'vente' && enseigne !== null ? { enseigne: enseigne.id, ville: ville.id } : null;
    return () => {
      ui.panier = null;
    };
  });

  // --- Quantités -------------------------------------------------------------------------------

  /** Quantité saisie pour chaque article (par défaut : 100 kg de vrac, ou 1 unité). */
  let saisies = $state<Record<string, number | null>>({});

  function vrac(objet: string): boolean {
    return fiche(objet)?.vrac ?? false;
  }
  function pas(objet: string): number {
    return vrac(objet) ? 100 : 1;
  }
  function quantite(article: Article): number {
    const saisie = saisies[article.objet];
    // Par défaut : tout le stock pour une vente (le joueur n'a plus qu'à cliquer), sinon un lot.
    if (saisie === undefined) {
      const stock = Math.floor(enStock(article.objet) + 1e-9);
      return article.vente !== undefined && article.vente !== null && stock >= 1 ? stock : pas(article.objet);
    }
    if (saisie === null || !Number.isFinite(saisie) || saisie <= 0) return 0;
    return Math.floor(saisie);
  }
  function ajouter(article: Article, sens: -1 | 1) {
    saisies[article.objet] = Math.max(pas(article.objet), quantite(article) + sens * pas(article.objet));
  }
  function coutAchat(article: Article): number {
    return Math.max(1, Math.ceil(quantite(article) * (article.achat ?? 0) - 1e-9));
  }
  /** Les combustibles achetés ici sont livrés à la base par camion : un supplément (D544). */
  function livraison(article: Article): number {
    return fiche(article.objet)?.categorie === 'combustible' ? catalogue.metropole.regles.livraison_tx : 0;
  }
  function emporter(article: Article, numero: number) {
    const q = quantite(article);
    void agir(
      { type: 'acheter_sur_place', flotte: numero, objet: article.objet, quantite: q },
      remplir(t.emporte, { nom: nomFlotte(vue, numero), quoi: libelleQuantite(article.objet, q) }),
    );
  }

  /** D553 : un achat arrive par cargo, depuis cette Métropole ; il occupe un Quai. */
  const delaiAchat = $derived(etape < TUTO_FINI ? ville.delai_tutoriel_s : ville.delai_s);
  function acheter(article: Article) {
    const q = quantite(article);
    void agir(
      { type: 'acheter', objet: article.objet, quantite: q, ville: ville.id },
      remplir(t.commande_achat, { quoi: libelleQuantite(article.objet, q), temps: trajet(delaiAchat) }),
    );
  }
  /** D554 : le contrat de transport de l'acheteur de cette Métropole. */
  const finContrat = $derived(vue.etat.contrats?.[ville.acheteur] ?? 0);
  const contratActif = $derived(finContrat > vue.maintenant);
  function souscrire() {
    void agir(
      { type: 'souscrire_contrat', compagnie: ville.acheteur },
      remplir(t.contrat.fait, { nom: compagnies[ville.acheteur]?.nom ?? ville.acheteur }),
    );
  }
  /** D644 : l'abonnement de LePlein, le plein automatique de la Centrale. */
  const reglesPlein = catalogue.metropole.leplein;
  const combustiblesPlein = catalogue.metropole.article
    .filter((a) => a.compagnie === 'total' && a.achat != null)
    .map((a) => a.objet);
  const finPlein = $derived(vue.etat.contrats?.total ?? 0);
  const pleinActif = $derived(finPlein > vue.maintenant);
  function souscrirePlein() {
    void agir({ type: 'souscrire_contrat', compagnie: 'total' }, t.plein.fait);
  }
  function choisirPlein(combustible: string) {
    void agir(
      { type: 'plein_automatique', combustible: combustible === '' ? null : combustible },
      combustible === '' ? t.plein.arrete : remplir(t.plein.choisi, { nom: nomObjet(combustible) }),
    );
  }
</script>

{#if enseigne === null && libre}
  <Annuaire {vue} {ville} toutes={enVille} ouvertes={ouvertesEnVille} />
{:else if enseigne !== null && libre}
  {#key enseigne.id}
    <EnseignePage {vue} {ville} {enseigne} toutes={enVille} ouvertes={ouvertesEnVille} />
  {/key}
{:else if enseigne === null}
  <div class="rue">
    <!-- L'image de la ville fait le décor de toute la page (D557). -->
    <img class="decor" src={IMAGES.metropole} alt="" />
    <div class="voile"></div>
    <header class="tete">
      <!-- Pas de bouton vers la base, sauf sur téléphone quand la prise en main y renvoie. -->
      {#if ui.etroit && retourBase}
        <Lien vers={CHEMIN_RESUME} classe="retour clignote">
          <Icone trace={SIGNES.gauche} taille={14} />
          {t.retour_base}
        </Lien>
      {/if}
      <p class="surtitre">{remplir(t.surtitre_planete, { de, planete })}</p>
      <h1>{nomVille(ville.id)}</h1>
      {#if autres.length > 0}
        <nav class="autres" aria-label={t.autres}>
          <span class="k">{t.autres}</span>
          {#each autres as a (a.id)}
            <Lien vers={cheminVille(a.id)} classe="autre">
              <b>{nomVille(a.id)}</b>
              <small>{remplir(t.autre_km, { km: nombre(a.km) })}</small>
              <Icone trace={SIGNES.droite} taille={14} />
            </Lien>
          {/each}
        </nav>
      {/if}
      <p class="resume">
        {remplir(ouvertes.length === 1 ? t.resume_un : t.resume, {
          n: ouvertes.length,
          trajet: trajet(delaiAchat),
          taxe: catalogue.metropole.regles.taxe_pct,
        })}
      </p>
      <!-- Sur téléphone, le visiophone du bas les montre déjà. -->
      {#if enRoute.length > 0 && !ui.etroit}
        <section class="route" aria-label={t.en_route}>
          <h2>{t.en_route}</h2>
          <ul>
            {#each enRoute as c (c.depart + c.objet)}
              {@const e = enseigneDe(c.compagnie)}
              <li style:--vif={e.vif}>
                <span class="qui">{compagnies[c.compagnie]?.nom ?? c.compagnie}</span>
                <span class="quoi">{libelleRoute(c)}</span>
                <span class="quand">{c.scripte ? t.route_scripte : rebours(c.arrivee - vue.maintenant)}</span>
              </li>
            {/each}
          </ul>
        </section>
      {/if}
    </header>

    <div class="quartiers">
      {#each QUARTIERS as quartier (quartier.id)}
        {@const boutiques = enVille.filter((e) => e.quartier === quartier.id)}
        {@const aide = conseil(quartier.id)}
        {#if boutiques.length > 0}
          <section class="quartier" style:--q={quartier.couleur}>
            <div class="vue">
              {#if quartier.image}<img src={quartier.image} alt="" />{/if}
              {#if aide}<p class="conseil"><span class="point"></span>{aide}</p>{/if}
            </div>
            <div class="corps">
              <header>
                <h2>{quartiers[quartier.id]?.nom}</h2>
                <span class="nombre">{boutiques.length}</span>
              </header>
              <p class="devise">{quartiers[quartier.id]?.devise}</p>
              <ul class="enseignes">
                {#each boutiques as e (e.id)}
                  <li>
                    {#if ouvertes.includes(e)}
                      <Lien vers={cheminCompagnie(e.id, ville.id)} classe={visee(e.id) ? 'enseigne clignote' : 'enseigne'}>
                        {compagnies[e.id]?.nom}
                      </Lien>
                    {:else}
                      <span class="enseigne fermee" title={`${compagnies[e.id]?.nom} · ${t.ferme}`}>
                        <Icone trace={SIGNES.cadenas} taille={12} />
                        {compagnies[e.id]?.nom}
                      </span>
                    {/if}
                  </li>
                {/each}
              </ul>
            </div>
          </section>
        {/if}
      {/each}
    </div>
    <p class="note pied">{t.note}</p>
  </div>
{:else}
  <div class="compagnie" style:--vif={enseigne.vif} style:--fond={enseigne.fond} style:--encre={enseigne.encre}>
    <header class="bandeau">
      <Lien
        vers={libre ? cheminCompagnie(enseigne.quartier, ville.id) : cheminVille(ville.id)}
        classe={(viserRepair && enseigne.id !== 'repair') || viserAnnonces || viserTotal || retourBase ? 'retour clignote' : 'retour'}
      >
        <Icone trace={SIGNES.gauche} taille={14} />
        {nomVille(ville.id)}{#if libre}&nbsp;· {quartiers[enseigne.quartier]?.nom}{/if}
      </Lien>
      <span class="solde">{t.solde} <b>{nombre(vue.etat.tx)} TX</b></span>
    </header>

    <div class="affiche">
      <p class="mot">{compagnies[enseigne.id]?.nom}</p>
      <p class="slogan">{compagnies[enseigne.id]?.slogan}</p>
    </div>
    <p class="defilant" aria-hidden="true">
      {#each [0, 1, 2, 3] as fois (fois)}<span>{compagnies[enseigne.id]?.metier} ///</span>{/each}
    </p>

    {#if enseigne.id === 'coyotech' && etape >= TUTO.LIBRE}
      <CoyoTech {vue} />
    {/if}
    {#if enseigne.id === 'total' && etape >= TUTO.LIBRE}
      <!-- L'abonnement de LePlein (D644) : le plein automatique de la Centrale. -->
      <ul class="catalogue abonnement">
        <li class="contrat">
          <p class="ref"><span>{enseigne.sigle}-ABO</span></p>
          <div class="produit">
            <span class="picto"><Icone trace={SIGNES.hexagone} couleur={enseigne.vif} taille={28} /></span>
            <div>
              <h3>{t.plein.titre}</h3>
              <p class="effet">{remplir(t.plein.texte, { jours: reglesPlein.contrat_jours, seuil: reglesPlein.seuil_pct })}</p>
            </div>
          </div>
          <div class="prix"><p><b>{nombre(reglesPlein.contrat_tx)}</b> TX</p></div>
          <button class="cta" disabled={jeu.occupe || vue.etat.tx < reglesPlein.contrat_tx} onclick={souscrirePlein}>
            {remplir(pleinActif ? t.contrat.prolonger : t.contrat.souscrire, {
              tx: nombre(reglesPlein.contrat_tx),
              jours: reglesPlein.contrat_jours,
            })}
          </button>
          <label class="meta choix-plein">
            <span>{t.plein.combustible}</span>
            <select
              value={vue.etat.plein ?? ''}
              disabled={jeu.occupe}
              onchange={(e) => choisirPlein(e.currentTarget.value)}
            >
              <option value="">{t.plein.aucun}</option>
              {#each combustiblesPlein as c (c)}<option value={c}>{nomObjet(c)}</option>{/each}
            </select>
          </label>
          {#if pleinActif}
            <p class="meta">{remplir(t.contrat.en_cours, { temps: duree(finPlein - vue.maintenant) })}</p>
          {:else if vue.etat.tx < reglesPlein.contrat_tx}
            <p class="manque">{t.trop_cher}</p>
          {/if}
        </li>
      </ul>
    {/if}
    {#if enseigne.id === 'chambre'}
      <Ligues {vue} />
    {:else if enseigne.id === 'avis'}
      <AvisRecherche {vue} />
    {:else if enseigne.id === 'tiki_bar'}
      <TikiBar {vue} />
    {:else if enseigne.id === 'comptoir'}
      <ComptoirPage {vue} />
    {:else if enseigne.id === 'open_security'}
      <OpenSecurity {vue} {ville} />
    {:else if enseigne.id === 'recyclage'}
      <CentreRecyclage {vue} />
    {:else if vitrine === 'vente'}
      <Vitrine {vue} {ville} {enseigne} />
    {:else if vitrine === 'rachat'}
      <Rachat {vue} {ville} {enseigne} />
    {:else}

    {#if enseigne.id === ville.acheteur && etape >= TUTO.LIBRE}
      <!-- Le contrat de transport (D554) : plus de course à payer sur les ventes, pendant quelques jours. -->
      <ul class="catalogue">
        <li class="contrat">
          <p class="ref"><span>{enseigne.sigle}-PRO</span></p>
          <div class="produit">
            <span class="picto"><Icone trace={SIGNES.hexagone} couleur={enseigne.vif} taille={28} /></span>
            <div>
              <h3>{t.contrat.titre}</h3>
              <p class="effet">
                {remplir(t.contrat.texte, { jours: ville.contrat_jours, course: nombre(ville.course_tx) })}
              </p>
            </div>
          </div>
          <div class="prix"><p><b>{nombre(ville.contrat_tx)}</b> TX</p></div>
          <button class="cta" disabled={jeu.occupe || vue.etat.tx < ville.contrat_tx} onclick={souscrire}>
            {remplir(contratActif ? t.contrat.prolonger : t.contrat.souscrire, {
              tx: nombre(ville.contrat_tx),
              jours: ville.contrat_jours,
            })}
          </button>
          {#if contratActif}
            <p class="meta">{remplir(t.contrat.en_cours, { temps: duree(finContrat - vue.maintenant) })}</p>
          {:else if vue.etat.tx < ville.contrat_tx}
            <p class="manque">{t.trop_cher}</p>
          {/if}
        </li>
      </ul>
    {/if}
    {#if enseigne.id === 'repair'}
      <ul class="catalogue">
        <li>
          <p class="ref"><span>RE-001</span></p>
          <div class="produit">
            <span class="picto"><Icone trace={SIGNES.hexagone} couleur={enseigne.vif} taille={28} /></span>
            <div>
              <h3>{t.repair.titre}</h3>
              <p class="effet">{t.repair.texte}</p>
            </div>
          </div>
          <div class="prix"><p><b>{remplir(t.repair.prix, { tx: prixFormat.format(pointRepair(vue, jeu.catalogue!)) })}</b></p></div>
          <button
            class="cta"
            class:clignote={viserRepair && ui.offre === null}
            disabled={dejaBon || quaiOccupe}
            onclick={() => (ui.offre = 'reparation')}
          >
            {t.repair.titre}
          </button>
          {#if dejaBon}<p class="manque">{t.repair.rien}</p>{/if}
        </li>
      </ul>
    {/if}
    {#if enseigne.id === ANNONCES}
      <p class="regle">{a.intro}</p>
      <ul class="catalogue">
        {#each catalogue.missions.mission as m, rang (m.id)}
          <li>
            <p class="ref">
              <span>{enseigne.sigle}-{String(rang + 1).padStart(3, '0')}</span>
              <span>{remplir(a.niveau, { n: m.niveau })}</span>
            </p>
            <div class="produit">
              <span class="picto"><Repere couche="mission" /></span>
              <div>
                <h3>{annonces[m.id].titre}</h3>
                <p class="effet">{annonces[m.id].texte}</p>
              </div>
            </div>
            <div class="prix"><p>{a.prime} <b>{nombre(m.prime_tx)}</b> TX</p></div>
            <button
              class="cta"
              class:clignote={etape === TUTO.OUVRIR_ANNONCES && pret() && m.id === catalogue.missions.tutoriel && ui.mission !== m.id}
              onclick={() => (ui.mission = m.id)}
            >
              {a.voir}
            </button>
            {#if vue.etat.missions_faites.includes(m.id)}
              <p class="meta">{a.faite}</p>
            {:else if vue.etat.mission === m.id}
              <p class="meta">{a.marquee}</p>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
    <ul class="catalogue">
      {#each etal as article, rang (article.objet)}
        {@const f = fiche(article.objet)}
        {@const dessin = dessinObjet(article.objet, f?.categorie ?? '')}
        {@const stock = enStock(article.objet)}
        {@const photo = photoObjet(article.objet)}
        <!-- Un combustible acheté va d'abord dans la Centrale (D553) : on le compte aussi. -->
        {@const centrale = (vue.etat.centrale.stock as Record<string, number | undefined>)[article.objet] ?? 0}
        {@const q = quantite(article)}
        {@const unite = vrac(article.objet) ? t.par_kg : t.par_unite}
        {@const effet = effetObjet(catalogue, article.objet)}
        <li>
          <p class="ref">
            <span>{enseigne.sigle}-{String(rang + 1).padStart(3, '0')}</span>
            <span>{categories[f?.categorie ?? ''] ?? ''}</span>
          </p>
          <div class="produit" class:illustre={photo !== undefined}>
            {#if photo}
              <img class="illu" src={photo} alt="" loading="lazy" />
            {:else}
              <span class="picto"><Icone trace={dessin.trace} couleur={dessin.couleur} taille={28} /></span>
            {/if}
            <div>
              <h3>{nomObjet(article.objet)}</h3>
              {#if effet}<p class="effet">{effet}</p>{/if}
            </div>
          </div>
          <div class="prix">
            {#if article.achat !== undefined}
              <p><b>{prixFormat.format(article.achat)}</b> {unite}</p>
            {/if}
            {#if article.vente !== undefined}
              <p class:rachat={article.achat !== undefined}>
                {#if article.achat !== undefined}{t.rachat}{/if}
                <b>{prixFormat.format(article.vente)}</b>
                {unite}
              </p>
            {/if}
          </div>
          <p class="meta">
            {centrale >= 1
              ? remplir(t.possede_centrale, {
                  n: quantiteCourte(article.objet, stock),
                  centrale: quantiteCourte(article.objet, centrale),
                })
              : remplir(t.possede, { n: quantiteCourte(article.objet, stock) })}
          </p>

          {#if article.achat !== undefined}
          <div class="comptoir">
            <div class="pas">
              <button aria-label={t.moins} disabled={q <= pas(article.objet)} onclick={() => ajouter(article, -1)}>
                <Icone trace={SIGNES.moins} taille={16} />
              </button>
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
              <span class="unite">{vrac(article.objet) ? t.kg : t.unites}</span>
              <button aria-label={t.plus} onclick={() => ajouter(article, 1)}>
                <Icone trace={SIGNES.plus} taille={16} />
              </button>
            </div>
            {#if article.vente !== undefined && stock >= 1}
              <button class="tout" onclick={() => (saisies[article.objet] = Math.floor(stock))}>{t.tout}</button>
            {/if}
          </div>
            {@const prix = coutAchat(article)}
            {@const camion = livraison(article)}
            {@const cout = prix + camion}
            {#if flotte}
              {@const libres = souteMax(flotte.flotte) - soute(flotte.flotte)}
              <button
                class="cta"
                class:clignote={etape === TUTO.ACHETER_CARBURANT && pret()}
                disabled={jeu.occupe ||
                  q === 0 ||
                  prix > vue.etat.tx ||
                  q * (f?.poids_kg ?? 1) > libres + 1e-6 ||
                  (etape < TUTO.LIBRE && etape !== TUTO.ACHETER_CARBURANT)}
                onclick={() => emporter(article, flotte.numero)}
              >
                {remplir(t.emporter, { nom: nomFlotte(vue, flotte.numero), tx: nombre(prix) })}
              </button>
              <p class="meta">{remplir(t.soute_note, { a: nombre(libres) })}</p>
            {/if}
            <button
              class="cta"
              class:second={flotte !== null}
              disabled={jeu.occupe || q === 0 || cout > vue.etat.tx || etape < TUTO.LIBRE || quaiOccupe}
              onclick={() => acheter(article)}
            >
              {camion > 0 ? remplir(t.livraison, { tx: nombre(cout) }) : remplir(t.commander, { tx: nombre(cout) })}
            </button>
            <p class="meta">
              {remplir(t.cargo_note, { temps: trajet(delaiAchat) })}{#if camion > 0}
                · {remplir(t.livraison_note, { tx: nombre(camion) })}{/if}
            </p>
            {#if q > 0 && cout > vue.etat.tx}<p class="manque">{t.trop_cher}</p>{/if}
            {#if quaiOccupe && etape >= TUTO.LIBRE}<p class="manque">{t.quais_occupes}</p>{/if}
          {/if}
          {#if article.vente !== undefined}
            <!-- La vente se règle dans le visiophone : quantité, taxe et course du cargo (D529). -->
            <button
              class="cta"
              class:second={article.achat !== undefined}
              class:clignote={viser && ui.offre !== article.objet}
              disabled={stock < 1}
              onclick={() => {
                ui.acheteur = article.compagnie;
                ui.offre = article.objet;
              }}
            >
              {t.voir_offre}
            </button>
          {/if}
        </li>
      {/each}
    </ul>
    {/if}
  </div>
{/if}

<style>
  .regle {
    margin: 0 20px;
    color: #e8f3ff;
  }
  .rue,
  .compagnie {
    min-height: 100%;
    padding: 16px 18px 28px;
    display: flex;
    flex-direction: column;
    gap: 22px;
  }
  .rue :global(.retour),
  .compagnie :global(.retour) {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    height: 32px;
    padding: 0 12px 0 8px;
    background: rgba(0, 0, 0, 0.6);
    border: 1px solid rgba(120, 190, 255, 0.25);
    color: #e8f3ff;
    font: 700 11px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
  }

  /* --- La rue (D557) ------------------------------------------------------------------------- */
  .rue {
    position: relative;
    isolation: isolate;
    gap: 0;
    padding: 0 0 28px;
  }
  .decor,
  .voile {
    position: absolute;
    inset: 0;
    z-index: -1;
    width: 100%;
    height: 100%;
  }
  .decor {
    object-fit: cover;
    object-position: center top;
  }
  .voile {
    background:
      linear-gradient(90deg, rgba(2, 6, 14, 0.8), rgba(2, 6, 14, 0.25) 50%, rgba(2, 6, 14, 0.05)),
      linear-gradient(0deg, rgba(2, 6, 14, 0.9), rgba(2, 6, 14, 0.3) 45%, transparent 70%);
  }
  /* Le haut de page laisse la place du visiophone, posé à droite (comme sur l'exemple de Jonathan). */
  .tete {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 6px;
    min-height: 440px;
    /* 46 px de plus à gauche : la colonne des vues est posée sur le décor. */
    padding: 26px 314px 28px 72px;
  }
  .tete :global(.retour) {
    margin-bottom: 10px;
  }
  .surtitre {
    font: 600 11px var(--titre);
    letter-spacing: 3px;
    color: #c9dbef;
    text-transform: uppercase;
  }
  h1 {
    font-size: clamp(38px, 6vw, 64px);
    line-height: 1;
    letter-spacing: clamp(5px, 0.9vw, 10px);
    color: #f4f8ff;
    text-shadow: 0 2px 18px rgba(0, 0, 0, 0.6);
  }
  .resume {
    font-size: 14px;
    color: #c9dbef;
  }
  .autres {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    margin: 4px 0 2px;
  }
  .autres .k {
    font: 600 11px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
    color: #8fb0d3;
  }
  .autres :global(.autre) {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    padding: 6px 10px;
    border: 1px solid rgba(67, 209, 255, 0.35);
    background: rgba(2, 6, 14, 0.6);
    color: #e8f3ff;
    text-decoration: none;
  }
  .autres :global(.autre:hover) {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.12);
  }
  .autres :global(.autre b) {
    font: 600 14px var(--titre);
    letter-spacing: 1px;
    text-transform: uppercase;
  }
  .autres :global(.autre small) {
    font-family: var(--mono, 'Share Tech Mono', monospace);
    font-size: 12px;
    color: #8fb0d3;
  }
  .route {
    width: min(100%, 426px);
    margin-top: auto;
    padding-top: 28px;
  }
  .route h2 {
    margin-bottom: 8px;
    font: 600 11px var(--titre);
    letter-spacing: 2.5px;
    color: #c9dbef;
  }
  .route ul {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .route li {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 38px;
    padding: 0 14px 0 12px;
    background: rgba(2, 6, 14, 0.72);
    border-left: 2px solid var(--vif);
  }
  .qui {
    flex: none;
    font: 700 10px var(--titre);
    letter-spacing: 1.5px;
    color: var(--vif);
    text-transform: uppercase;
  }
  .quoi {
    flex: 1;
    min-width: 0;
    font-size: 13px;
    color: #e8f3ff;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .quand {
    flex: none;
    font: 13px var(--mono);
    letter-spacing: 1px;
    color: #e8f3ff;
  }

  .quartiers {
    position: relative;
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 240px), 1fr));
    gap: 12px;
    padding: 0 22px 0 68px;
  }
  .quartier {
    display: flex;
    flex-direction: column;
    background: #0a1322;
    border: 1px solid rgba(120, 190, 255, 0.14);
    border-top: 3px solid var(--q);
  }
  .vue {
    position: relative;
    height: 150px;
    overflow: hidden;
  }
  .vue img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .vue::after {
    content: '';
    position: absolute;
    inset: 0;
    background: linear-gradient(0deg, #0a1322, rgba(10, 19, 34, 0.25) 60%, rgba(10, 19, 34, 0.1));
  }
  .conseil {
    position: absolute;
    z-index: 1;
    top: 12px;
    left: 12px;
    right: 12px;
    width: fit-content;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 10px;
    background: rgba(2, 6, 14, 0.85);
    border: 1px solid rgba(255, 255, 255, 0.16);
    font-size: 12px;
    color: #e8f3ff;
  }
  .point {
    flex: none;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--q);
  }
  .corps {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin-top: -40px;
    padding: 0 16px 16px;
  }
  .corps header {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 10px;
  }
  .corps h2 {
    font-size: 19px;
    letter-spacing: 2.5px;
    color: #f4f8ff;
  }
  .nombre {
    font: 12px var(--mono);
    color: #8fb0d3;
  }
  .devise {
    font-size: 14px;
    color: #c9dbef;
  }
  .enseignes {
    display: flex;
    flex-wrap: wrap;
    gap: 2px 4px;
    margin: 4px 0 0 -6px;
  }
  .enseignes :global(.enseigne) {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    min-height: 30px;
    padding: 0 6px;
    font-size: 13px;
    color: #8fc4ff;
    border: 1px solid transparent;
  }
  .enseignes :global(a.enseigne:hover) {
    color: #e8f3ff;
    border-color: color-mix(in srgb, var(--q) 60%, transparent);
  }
  .enseignes :global(.enseigne.clignote) {
    color: #ffd58a;
    animation: enseigne 0.9s ease-in-out infinite;
  }
  @keyframes enseigne {
    0%,
    100% {
      border-color: #ffb547;
      background: rgba(255, 181, 71, 0.28);
    }
    50% {
      border-color: transparent;
      background: transparent;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .enseignes :global(.enseigne.clignote) {
      animation: none;
      border-color: #ffb547;
      background: rgba(255, 181, 71, 0.2);
    }
  }
  .fermee {
    color: #5d7393;
  }
  .pied {
    max-width: 640px;
    margin: 18px 24px 0 72px;
  }

  /* --- Le site d'une compagnie ---------------------------------------------------------------- */
  .compagnie {
    gap: 0;
    padding: 0 0 28px;
    background: rgba(2, 6, 14, 0.88);
  }
  .bandeau {
    position: sticky;
    top: 0;
    z-index: 4;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 8px 18px;
    background: rgba(2, 6, 14, 0.96);
    border-bottom: 2px solid var(--vif);
  }
  .solde {
    font: 600 11px var(--titre);
    letter-spacing: 2px;
    color: #8fb0d3;
    text-transform: uppercase;
    white-space: nowrap;
  }
  .solde b {
    font: 14px var(--mono);
    letter-spacing: 0;
    color: #e8f3ff;
  }
  .affiche {
    padding: clamp(20px, 5vw, 44px) 22px;
    background: var(--fond);
    color: var(--encre);
    overflow: hidden;
    /* Le nom se règle sur la largeur de l'affiche, pas de l'écran : CASHCAILLOU tient sur une ligne même
       quand le Canal Radio est ouvert. */
    container-type: inline-size;
  }
  .affiche .mot {
    font: 700 clamp(30px, 12cqi, 120px) / 0.9 var(--titre);
    letter-spacing: -1px;
    text-transform: uppercase;
    overflow-wrap: anywhere;
  }
  .affiche .slogan {
    max-width: 520px;
    margin-top: 12px;
    font: 500 15px var(--corps);
  }
  .defilant {
    display: flex;
    gap: 18px;
    padding: 6px 0;
    background: var(--encre);
    color: var(--fond);
    font: 12px var(--mono);
    text-transform: uppercase;
    white-space: nowrap;
    overflow: hidden;
  }
  .defilant span {
    flex: none;
    animation: defile 26s linear infinite;
  }
  @keyframes defile {
    to {
      transform: translateX(calc(-100% - 18px));
    }
  }

  .catalogue {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 280px), 1fr));
    gap: 12px;
    padding: 20px 18px 0;
  }
  .catalogue li {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px;
    background: rgba(255, 255, 255, 0.03);
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-top: 2px solid var(--vif);
  }
  .ref {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    font: 10px var(--mono);
    letter-spacing: 1px;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  .produit {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .picto {
    width: 46px;
    height: 46px;
  }
  /* Un objet qui a son image la montre en grand (vaisseaux, pièces, robots : D573). */
  .illu {
    flex: none;
    width: 96px;
    aspect-ratio: 4 / 3;
    object-fit: cover;
    border: 1px solid color-mix(in srgb, var(--vif) 35%, transparent);
  }
  h3 {
    font-size: 18px;
    letter-spacing: 1.5px;
  }
  .effet {
    font: 12px var(--mono);
    color: #9fb6d1;
  }
  .prix p {
    font: 12px var(--mono);
    color: #8fb0d3;
  }
  .prix b {
    font: 700 24px var(--mono);
    color: var(--vif);
  }
  .prix .rachat b {
    font-size: 15px;
    color: #e8f3ff;
  }
  .meta {
    font: 11px var(--mono);
    color: #6f88ad;
  }
  .comptoir {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: auto;
  }
  .pas {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    border: 1px solid rgba(255, 255, 255, 0.18);
    background: rgba(0, 0, 0, 0.4);
  }
  .pas button {
    display: grid;
    place-items: center;
    width: 40px;
    height: 44px;
    flex: none;
    border: 0;
    background: transparent;
    color: #e8f3ff;
    cursor: pointer;
  }
  .pas button:hover:not(:disabled) {
    background: rgba(255, 255, 255, 0.08);
  }
  .pas button:disabled {
    opacity: 0.3;
    cursor: not-allowed;
  }
  .pas input {
    flex: 1;
    width: 0;
    min-width: 0;
    height: 44px;
    padding: 0 4px;
    border: 0;
    background: transparent;
    color: #e8f3ff;
    font: 16px var(--mono);
    text-align: right;
    appearance: textfield;
  }
  .pas input::-webkit-outer-spin-button,
  .pas input::-webkit-inner-spin-button {
    appearance: none;
  }
  .unite {
    padding: 0 6px;
    font: 12px var(--mono);
    color: #8fb0d3;
  }
  .tout {
    height: 44px;
    padding: 0 10px;
    border: 1px solid rgba(255, 255, 255, 0.18);
    background: transparent;
    color: #c9dbef;
    font: 700 11px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
    cursor: pointer;
  }
  .cta {
    height: 44px;
    border: 1px solid var(--vif);
    background: var(--vif);
    color: #0b0b0b;
    font: 700 13px var(--titre);
    letter-spacing: 2px;
    text-transform: uppercase;
    cursor: pointer;
    transition: filter 0.15s;
  }
  .cta:hover:not(:disabled) {
    filter: brightness(1.12);
  }
  .cta.second {
    background: transparent;
    color: var(--vif);
  }
  .cta:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }
  .manque {
    margin-top: -4px;
    font-size: 11px;
    color: #ffcf7a;
  }

  @media (max-width: 900px) {
    .tete {
      min-height: 0;
      padding: 14px 12px 22px;
    }
    .quartiers {
      padding: 0 10px;
    }
    .vue {
      height: 120px;
    }
    .pied {
      margin: 16px 12px 0;
    }
    .catalogue {
      padding: 14px 10px 0;
    }
    .bandeau {
      padding: 8px 10px;
    }
  }
  .abonnement {
    margin-bottom: 14px;
  }
  .choix-plein {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .choix-plein select {
    padding: 4px 6px;
    background: rgba(6, 13, 26, 0.85);
    border: 1px solid currentColor;
    color: inherit;
    font: inherit;
  }
</style>
