<script lang="ts">
  // La Métropole (maquettes Metropole et Compagnie) : la rue des enseignes, puis le « site » de
  // chaque compagnie à ses couleurs, avec son catalogue. Achats et ventes sont immédiats dans
  // cette première version ; le trajet en Buggy arrivera avec la carte.
  import { agir, enStock, fiche, jeu, libelleQuantite, nomObjet, quantiteCourte } from '../../lib/base.svelte';
  import { effetObjet } from '../../lib/batiments';
  import { CHEMIN_RESUME, cheminCompagnie, cheminVille } from '../../lib/ecrans';
  import { ANNONCES, ENSEIGNES } from '../../lib/enseignes';
  import { nombre, remplir } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { dessinObjet, SIGNES } from '../../lib/icones';
  import { IMAGES } from '../../lib/images';
  import Lien from '../../lib/Lien.svelte';
  import Repere from '../../lib/Repere.svelte';
  import { flottesFormees, nomFlotte, soute, souteMax, villeDe } from '../../lib/flottes';
  import { ui } from '../../lib/interface.svelte';
  import { nomVille, sousVille, trajet, villeProche } from '../../lib/villes';
  import { attente, batimentVise, choixVille, pret, TUTO, TUTO_FINI } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { Article } from '../../types/Article';
  import type { Ville } from '../../types/Ville';
  import type { VueBase } from '../../types/VueBase';

  let { vue, ville, compagnie }: { vue: VueBase; ville: Ville; compagnie: string | null } = $props();

  const t = textes.jeu.metropole;
  const compagnies: Record<string, { nom: string; metier: string; slogan: string }> = textes.jeu.compagnies;
  const quartiers: Record<string, { nom: string; devise: string }> = t.quartiers;
  const categories: Record<string, string> = textes.jeu.categories;
  const catalogue = jeu.catalogue!;
  const articles = catalogue.metropole.article;

  const QUARTIERS = [
    { id: 'marchand', numero: '01', couleur: '#43d1ff' },
    { id: 'industrie', numero: '02', couleur: '#f0b429' },
    { id: 'promenade', numero: '03', couleur: '#b48cff' },
  ];

  // Chaque Métropole a sa propre compagnie d'achat de minerai ; les autres enseignes sont partout (D539).
  const toutes = $derived(
    ENSEIGNES.filter(
      (enseigne) =>
        enseigne.id === 'repair' ||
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
            (e.id === 'sellr' && vue.etat.tutoriel >= TUTO.LIBRE),
        )
      : toutes,
  );
  const enseigne = $derived(ouvertes.find((e) => e.id === compagnie) ?? null);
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
  const repair = catalogue.metropole.repair;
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
              article.objet === (etape === TUTO.ACHETER_CARBURANT ? 'carburant' : 'minerai_brut')),
        ),
  );

  const prixFormat = new Intl.NumberFormat('fr-FR', { maximumFractionDigits: 2 });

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

  function acheter(article: Article) {
    const q = quantite(article);
    void agir(
      { type: 'acheter', objet: article.objet, quantite: q },
      remplir(t.achete, { quoi: libelleQuantite(article.objet, q) }),
    );
  }
</script>

{#if enseigne === null}
  <div class="rue">
    <header class="hero">
      <img src={IMAGES.metropole} alt="" />
      <div class="ombre"></div>
      <div class="dessus">
        <!-- Sur PC, pas de retour vers l'avant-poste pendant la prise en main : on y revient par BASE. -->
        {#if etape >= TUTO.LIBRE || ui.etroit}
          <Lien vers={CHEMIN_RESUME} classe={retourBase ? 'retour clignote' : 'retour'}>
            <Icone trace={SIGNES.gauche} taille={14} />
            {t.retour_base}
          </Lien>
        {/if}
        <p class="surtitre"><span class="point"></span>{t.surtitre} · {sousVille(ville.id)}</p>
        <h1>{nomVille(ville.id)}</h1>
        <dl class="chiffres">
          <div>
            <dt>{t.solde}</dt>
            <dd>{nombre(vue.etat.tx)} <small>TX</small></dd>
          </div>
          <div>
            <dt>{t.enseignes}</dt>
            <dd>{ouvertes.length}</dd>
          </div>
          <div>
            <dt>{t.trajet}</dt>
            <dd class="petit">{trajet(ville.delai_s)}</dd>
          </div>
        </dl>
      </div>
    </header>

    {#each QUARTIERS as quartier (quartier.id)}
      {@const boutiques = ouvertes.filter((e) => e.quartier === quartier.id)}
      {#if boutiques.length > 0}
        <section class="quartier" style:--q={quartier.couleur}>
          <header>
            <span class="numero">{quartier.numero}</span>
            <h2>{quartiers[quartier.id]?.nom}</h2>
            <p>{quartiers[quartier.id]?.devise}</p>
          </header>
          <div class="boutiques">
            {#each boutiques as e (e.id)}
              <Lien vers={cheminCompagnie(e.id, ville.id)} classe={(e.id === ville.acheteur ? viser : e.id === ANNONCES ? viserAnnonces : e.id === 'total' ? viserTotal : e.id === 'repair' && viserRepair) ? 'boutique clignote' : 'boutique'}>
                <span class="vitrine" style:background={e.fond} style:color={e.encre}>
                  <span class="mot">{compagnies[e.id]?.nom}</span>
                </span>
                <span class="barre" style:background={e.vif}></span>
                <span class="texte">
                  <span class="sigle" style:color={e.vif}>
                    <Icone trace={SIGNES.hexagone} taille={40} />
                    <b>{e.sigle}</b>
                  </span>
                  <span class="nom">{compagnies[e.id]?.nom}</span>
                  <span class="slogan">{compagnies[e.id]?.slogan}</span>
                  <span class="entrer">{t.entrer} →</span>
                </span>
              </Lien>
            {/each}
          </div>
        </section>
      {/if}
    {/each}
    <p class="note pied">{t.provisoire}</p>
  </div>
{:else}
  <div class="compagnie" style:--vif={enseigne.vif} style:--fond={enseigne.fond} style:--encre={enseigne.encre}>
    <header class="bandeau">
      <Lien vers={cheminVille(ville.id)} classe={(viserRepair && enseigne.id !== 'repair') || viserAnnonces || viserTotal || retourBase ? 'retour clignote' : 'retour'}>
        <Icone trace={SIGNES.gauche} taille={14} />
        {nomVille(ville.id)}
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
          <div class="prix"><p><b>{remplir(t.repair.prix, { tx: prixFormat.format(repair.tx_par_point) })}</b></p></div>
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
        {@const q = quantite(article)}
        {@const unite = vrac(article.objet) ? t.par_kg : t.par_unite}
        {@const effet = effetObjet(catalogue, article.objet)}
        <li>
          <p class="ref">
            <span>{enseigne.sigle}-{String(rang + 1).padStart(3, '0')}</span>
            <span>{categories[f?.categorie ?? ''] ?? ''}</span>
          </p>
          <div class="produit">
            <span class="picto"><Icone trace={dessin.trace} couleur={dessin.couleur} taille={28} /></span>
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
          <p class="meta">{remplir(t.possede, { n: quantiteCourte(article.objet, stock) })}</p>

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
                disabled={jeu.occupe || q === 0 || prix > vue.etat.tx || q * (f?.poids_kg ?? 1) > libres + 1e-6}
                onclick={() => emporter(article, flotte.numero)}
              >
                {remplir(t.emporter, { nom: nomFlotte(vue, flotte.numero), tx: nombre(prix) })}
              </button>
              <p class="meta">{remplir(t.soute_note, { a: nombre(libres) })}</p>
            {/if}
            <button
              class="cta"
              class:second={flotte !== null}
              disabled={jeu.occupe || q === 0 || cout > vue.etat.tx || etape < TUTO.LIBRE}
              onclick={() => acheter(article)}
            >
              {camion > 0 ? remplir(t.livraison, { tx: nombre(cout) }) : `${t.acheter} · ${nombre(cout)} TX`}
            </button>
            {#if camion > 0}<p class="meta">{remplir(t.livraison_note, { tx: nombre(camion) })}</p>{/if}
            {#if q > 0 && cout > vue.etat.tx}<p class="manque">{t.trop_cher}</p>{/if}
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

  /* --- La rue -------------------------------------------------------------------------------- */
  .hero {
    position: relative;
    min-height: 300px;
    display: flex;
    overflow: hidden;
    clip-path: polygon(0 0, calc(100% - 36px) 0, 100% 36px, 100% 100%, 36px 100%, 0 calc(100% - 36px));
    border: 1px solid rgba(120, 190, 255, 0.16);
  }
  .hero img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .ombre {
    position: absolute;
    inset: 0;
    background:
      linear-gradient(90deg, rgba(2, 6, 14, 0.92), rgba(2, 6, 14, 0.5) 55%, rgba(2, 6, 14, 0.2)),
      linear-gradient(0deg, rgba(2, 6, 14, 0.9), transparent 55%);
  }
  .dessus {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    justify-content: flex-end;
    gap: 8px;
    width: 100%;
    padding: 18px 28px 24px 44px;
  }
  .dessus :global(.retour) {
    margin-bottom: auto;
    margin-left: -26px;
  }
  .surtitre {
    display: flex;
    align-items: center;
    gap: 8px;
    font: 600 12px var(--titre);
    letter-spacing: 4px;
    color: #5fe0a0;
    text-transform: uppercase;
  }
  .point {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: #5fe0a0;
  }
  h1 {
    font-size: clamp(34px, 6.2vw, 68px);
    line-height: 1;
    letter-spacing: clamp(5px, 1vw, 12px);
  }
  .chiffres {
    display: flex;
    flex-wrap: wrap;
    gap: 8px 32px;
    margin: 8px 0 0;
  }
  .chiffres dt {
    font: 600 10px var(--titre);
    letter-spacing: 2.5px;
    color: #8fb0d3;
    text-transform: uppercase;
  }
  .chiffres dd {
    margin: 0;
    font: 20px var(--mono);
    color: #e8f3ff;
  }
  .chiffres dd.petit {
    font: 13px/1.6 var(--corps);
    color: #c9dbef;
  }
  .chiffres small {
    font-size: 12px;
    color: #8fb0d3;
  }

  .quartier {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .quartier header {
    display: flex;
    align-items: baseline;
    flex-wrap: wrap;
    gap: 4px 12px;
    padding-bottom: 6px;
    border-bottom: 1px solid color-mix(in srgb, var(--q) 40%, transparent);
  }
  .numero {
    font: 14px var(--mono);
    color: var(--q);
  }
  h2 {
    font-size: 18px;
    letter-spacing: 4px;
  }
  .quartier header p {
    font-size: 12px;
    color: #8fb0d3;
  }
  .boutiques {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 250px), 1fr));
    gap: 12px;
  }
  .boutiques :global(.boutique) {
    display: flex;
    flex-direction: column;
    min-height: 248px;
    background: rgba(4, 10, 22, 0.82);
    border: 1px solid rgba(120, 190, 255, 0.16);
    clip-path: polygon(0 0, calc(100% - 18px) 0, 100% 18px, 100% 100%, 0 100%);
    color: #c9dbef;
    transition:
      border-color 0.15s,
      transform 0.15s;
  }
  .boutiques :global(.boutique.clignote) {
    outline: none;
    animation: enseigne 0.9s ease-in-out infinite;
  }
  @keyframes enseigne {
    0%,
    100% {
      border-color: #ffb547;
      background: rgba(255, 181, 71, 0.28);
    }
    50% {
      border-color: rgba(120, 190, 255, 0.16);
      background: rgba(4, 10, 22, 0.82);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .boutiques :global(.boutique.clignote) {
      animation: none;
      border-color: #ffb547;
      background: rgba(255, 181, 71, 0.2);
    }
  }
  .boutiques :global(.boutique:hover) {
    border-color: var(--q);
    transform: translateY(-2px);
  }
  .vitrine {
    position: relative;
    height: 96px;
    display: grid;
    place-items: center;
    overflow: hidden;
  }
  .vitrine::after {
    content: '';
    position: absolute;
    inset: 0;
    background: repeating-linear-gradient(135deg, rgba(0, 0, 0, 0.12) 0 2px, transparent 2px 9px);
  }
  .vitrine .mot {
    font: 700 26px var(--titre);
    letter-spacing: 4px;
    text-transform: uppercase;
    text-align: center;
    line-height: 1;
  }
  .barre {
    height: 2px;
  }
  .texte {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 12px 14px 14px;
  }
  .sigle {
    position: relative;
    display: grid;
    place-items: center;
    width: 40px;
    height: 40px;
    margin-top: -32px;
    background: rgba(4, 10, 22, 0.95);
    border-radius: 50%;
  }
  .sigle b {
    position: absolute;
    font: 700 12px var(--titre);
    letter-spacing: 1px;
  }
  .texte .nom {
    font: 700 16px var(--titre);
    letter-spacing: 3px;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .texte .slogan {
    font-size: 12px;
    color: #9fb6d1;
  }
  .entrer {
    margin-top: auto;
    padding-top: 8px;
    font: 700 11px var(--titre);
    letter-spacing: 3px;
    color: var(--q);
    text-transform: uppercase;
  }
  .pied {
    max-width: 640px;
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
  }
  .affiche .mot {
    font: 700 clamp(40px, 11vw, 120px) / 0.9 var(--titre);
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
    .rue {
      padding: 10px 10px 24px;
      gap: 18px;
    }
    .hero {
      min-height: 220px;
    }
    .dessus {
      padding: 12px 16px 18px 22px;
    }
    .dessus :global(.retour) {
      margin-left: -10px;
    }
    .catalogue {
      padding: 14px 10px 0;
    }
    .bandeau {
      padding: 8px 10px;
    }
  }
</style>
