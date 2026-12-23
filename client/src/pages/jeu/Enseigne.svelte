<script lang="ts">
  import { monnaie } from '../../lib/monnaie.svelte';
  // La page d'une enseigne en jeu libre, maquette V5 (D738 à D751) : la barre des enseignes en haut (33), le
  // décor illustré sur toute la largeur, la plaque de la marque dans sa police et son slogan, l'encadré de ce
  // que l'enseigne fait pour toi (44, D750 : le solde reste dans la barre du haut), puis son catalogue ou ses
  // services. Le visiophone est posé sur la page (38) : la place qu'il occupe est gardée le long du bord droit.
  import { abonnementsOuverts } from '../../lib/abonnements';
  import { untrack } from 'svelte';
  import { pasEncoreRenouvelable } from '../../lib/renouvellement';
  import { agir, jeu, nomObjet } from '../../lib/base.svelte';
  import { cheminBatiment, cheminCompagnie, cheminFlotte, cheminVille } from '../../lib/ecrans';
  import {
    compteARebours,
    horaires,
    identite,
    ENSEIGNES_PROVISOIRES,
    IMAGES_ENSEIGNES,
    ouvreDans,
    QUARTIERS,
    SIGNES_ENSEIGNES,
    signeRond,
    varsMarque,
    venduEnMetropole,
    type Enseigne,
  } from '../../lib/enseignes';
  import { session } from '../../lib/etat.svelte';
  import { nomFlotte } from '../../lib/flottes';
  import { duree, nombre, remplir } from '../../lib/format';
  import { echeance } from './institutions';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { ui } from '../../lib/interface.svelte';
  import Lien from '../../lib/Lien.svelte';
  import {
    comptePanier,
    dureeRepair,
    enseignesAvecPanier,
    niveauBase,
    pointRepair,
    prixRepair as prixRepairDe,
    rachatDuJour,
    tendance,
  } from '../../lib/ventes.svelte';
  import { nomVille } from '../../lib/villes';
  import { pret, TUTO } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import type { Ville } from '../../types/Ville';
  import type { VueBase } from '../../types/VueBase';
  import CentreRecyclage from './CentreRecyclage.svelte';
  import ComptoirPage from './Comptoir.svelte';
  import OpenSecurity from './OpenSecurity.svelte';
  import PanierTelephone from './PanierTelephone.svelte';
  import Rachat from './Rachat.svelte';
  import TikiBar from './TikiBar.svelte';
  import Office from './Office.svelte';
  import Locations from './Locations.svelte';
  import Vitrine from './Vitrine.svelte';

  let {
    vue,
    ville,
    enseigne,
    toutes,
    ouvertes,
    cible = null,
    restreint = false,
  }: {
    vue: VueBase;
    ville: Ville;
    enseigne: Enseigne;
    toutes: Enseigne[];
    ouvertes: Enseigne[];
    /** Pendant la prise en main : l'enseigne où l'IA envoie le joueur clignote dans la barre (D870). */
    cible?: string | null;
    /** D875 : pendant la prise en main, les enseignes fermées sont en « Accès restreint ». */
    restreint?: boolean;
  } = $props();

  const t = textes.jeu.metropole;
  const tv = textes.jeu.ville_v5;
  const te = tv.enseigne;
  const compagnies: Record<string, { nom: string; metier: string; slogan: string }> = textes.jeu.compagnies;
  const catalogue = jeu.catalogue!;
  const articles = catalogue.metropole.article;

  const id = $derived(enseigne.id);
  const marque = $derived(identite(id));

  // Le visiophone sait quelle page d'enseigne est ouverte (D748 : liste des paniers, écran du Comptoir).
  // D1432 : au téléphone, ses paniers sont au bas de la page (PanierTelephone).
  $effect(() => {
    ui.enseigne = ui.etroit ? null : { id, ville: ville.id };
    return () => {
      ui.enseigne = null;
      ui.panierDemande = 0;
    };
  });
  // D1524 : commandé ou vidé, le panier n'est plus demandé : le visiophone revient comme le joueur l'avait laissé.
  let demandes = 0;
  $effect(() => {
    if (panier.lignes.length === 0) ui.panierDemande = 0;
  });

  /** L'heure réelle de l'appareil, relue à chaque battement : les horaires du Tiki Bar (D742). */
  const heure = $derived((void vue.maintenant, new Date()));
  const attente = $derived(ouvreDans(id, heure));
  const ferme = $derived(attente > 0 ? compteARebours(attente * 60) : null);

  // --- Ce que l'enseigne propose -----------------------------------------------------------------
  const siens = $derived(articles.filter((x) => x.compagnie === id));
  const vend = $derived(siens.some((x) => x.achat != null));
  const acheteur = $derived(!vend && siens.some((x) => x.vente != null));
  const catalogueN = $derived(siens.filter((x) => x.achat != null && venduEnMetropole(x.objet, id)).length);
  /** Les onglets Catalogue / Services (D746, 36) : seulement là où l'enseigne a les deux. */
  // D870 : pendant la prise en main, les services (contrats, abonnements) ne sont pas encore ouverts.
  const libre = $derived(vue.etat.tutoriel >= TUTO.LIBRE);
  /** D1435 : les abonnements s'ouvrent au grade Major. */
  const abonnements = $derived(abonnementsOuverts(vue, vue.etat.contrats?.[id] ?? 0));
  // D1432 (Z16) : un seul onglet ne sert à rien : le Centre de Recyclage n'a pas de catalogue tant qu'il est à 0.
  const onglets = $derived(libre && ((abonnements && (acheteur || id === 'total')) || (id === 'recyclage' && catalogueN > 0)));
  let onglet = $state<'catalogue' | 'services'>('catalogue');
  const servicesDabord = $derived(libre && ((id === 'total' && abonnements) || id === 'recyclage'));
  $effect(() => {
    // LePlein et le Centre de Recyclage ouvrent sur leurs services (D748).
    onglet = servicesDabord ? 'services' : 'catalogue';
  });
  const servicesN = $derived(id === 'recyclage' ? 3 : 1);

  // --- L'encadré (44) ----------------------------------------------------------------------------
  let miennes = $state(0);
  let kgDechets = $state(0);
  const panier = $derived(comptePanier(vue, catalogue, id, ville.id));
  const objetsEntrepot = $derived(
    siens.filter((x) => x.vente != null && (vue.etat.entrepot[x.objet] ?? 0) >= 1 - 1e-9 && (vue.etat.tutoriel >= TUTO.LIBRE || x.objet === 'minerai_brut')).length,
  );
  const gardes = $derived(
    vue.etat.securite && vue.etat.securite.fin > vue.maintenant ? vue.etat.securite.gardes : 0,
  );
  type Case = { titre: string; valeur: string; unite?: string; sous: string; vide?: boolean; orange?: boolean; panier?: boolean };
  const cadre = $derived.by((): Case => {
    const h = horaires(id);
    if (h && ferme) {
      const [n, ...u] = ferme.split(' ');
      return { titre: te.ouvre, valeur: n, unite: u.join(' '), sous: remplir(te.horaires, h), orange: true };
    }
    if (id === 'repair') return { titre: te.degats, valeur: nombre(vue.etat.degats_pct), unite: '%', sous: te.a_reparer };
    if (id === 'open_security') return { titre: te.gardes, valeur: nombre(gardes), sous: gardes > 0 ? te.contrat_en_cours : te.aucun_contrat };
    if (id === 'recyclage') {
      return { titre: te.enlever, valeur: nombre(Math.round(kgDechets)), unite: 'kg', sous: kgDechets > 0 ? te.dechets : te.aucun_dechet };
    }
    if (id === 'comptoir') return { titre: te.annonces, valeur: nombre(miennes), sous: miennes > 0 ? te.en_cours : te.aucune };
    if (acheteur) return { titre: te.a_vendre, valeur: nombre(objetsEntrepot), sous: te.objets_entrepot };
    if (panier.lignes.length > 0) {
      return {
        titre: te.panier,
        valeur: nombre(panier.total),
        unite: monnaie.sigle,
        sous: panier.lignes.length === 1 ? te.article_1 : remplir(te.articles_n, { n: panier.lignes.length }),
        panier: true,
      };
    }
    return { titre: te.panier, valeur: te.vide, sous: te.rien, vide: true };
  });

  // --- Le bandeau défilant : seulement chez l'acheteur, les cours du jour (D746, 31) --------------
  const defilant = $derived(
    acheteur
      ? siens
          .filter((x) => x.vente != null)
          .map((x) => ({
            objet: x.objet,
            cours: rachatDuJour(vue, catalogue, x.objet, id) ?? 0,
            pct: tendance(vue, ville.id, x.objet),
            possede: (vue.etat.entrepot[x.objet] ?? 0) >= 1,
          }))
          .sort((p, q) => Number(q.possede) - Number(p.possede))
          .slice(0, 12)
      : [],
  );
  const pctFormat = new Intl.NumberFormat('fr-FR', { minimumFractionDigits: 1, maximumFractionDigits: 1, signDisplay: 'always' });
  /** Les cours du bandeau défilant : 3 décimales fixes, comme le tableau « Tout ce que Sellr rachète » (Rachat). */
  const trois = new Intl.NumberFormat('fr-FR', { minimumFractionDigits: 3, maximumFractionDigits: 3 });

  // --- Repair : combien de points réparer (D748, 45) ----------------------------------------------
  const degatsMax = $derived(Math.max(0, Math.ceil(vue.etat.degats_pct - 1e-9)));
  // PROVISOIRE (Q8 de D750) : le prix affiché est arrondi à l'unité inférieure, comme dans la maquette ; le
  // serveur reste seul juge du montant débité.
  const prixPointRepair = $derived(pointRepair(vue, catalogue));
  /** Pendant la prise en main, le curseur part de tout ce que le joueur peut payer (D870). */
  const pointsDefaut = $derived(
    libre ? degatsMax : Math.max(1, Math.min(degatsMax, Math.floor(vue.etat.tx / prixPointRepair + 1e-9))),
  );
  let points = $state(0);
  $effect(() => {
    points = pointsDefaut;
  });
  const prixRepair = $derived(prixRepairDe(vue, catalogue, points));
  const travauxRepair = $derived(dureeRepair(vue, catalogue, points));
  const quaisPris = $derived(
    vue.etat.commandes.length >= catalogue.metropole.regles.quais_base + (vue.etat.batiments.quai?.niveau ?? 0),
  );
  function reparer() {
    void agir({ type: 'commander_repair', points });
  }
  const prixPoint = new Intl.NumberFormat('fr-FR', { minimumFractionDigits: 2, maximumFractionDigits: 2 });

  // --- LePlein : l'abonnement, le combustible choisi d'abord (D644, D748) ------------------------
  const reglesPlein = catalogue.metropole.leplein;
  const combustiblesPlein = articles.filter((x) => x.compagnie === 'total' && x.achat != null).map((x) => x.objet);
  const finPlein = $derived(vue.etat.contrats?.total ?? 0);
  const pleinActif = $derived(finPlein > vue.maintenant);
  // D964 : choisir le combustible ne fait rien tout seul ; il se valide (sinon, abonnement en cours, le plein partait
  // aussitôt). Sans abonnement, « Souscrire » envoie le choix avec l'abonnement.
  let choixPlein = $state<string | null>(null);
  /** D1432 (Z15) : avant de souscrire, le combustible que la Centrale brûle le plus est choisi d'office. */
  const brule = $derived(
    combustiblesPlein
      .map((c) => [c, (vue.bilan.centrale.combustibles_kg_h as Record<string, number | undefined>)[c] ?? 0] as const)
      .filter(([, kg]) => kg > 0)
      .sort((a, b) => b[1] - a[1])[0]?.[0] ?? '',
  );
  const pleinVoulu = $derived(choixPlein ?? vue.etat.plein ?? (pleinActif ? '' : brule));
  function choisirPlein(combustible: string) {
    choixPlein = combustible === (vue.etat.plein ?? '') ? null : combustible;
    pleinSur = false;
  }
  /** Payé, l'abonnement ne se résilie pas : il se confirme d'un second clic. */
  let pleinSur = $state(false);
  async function souscrirePlein() {
    const combustible = pleinVoulu;
    if (combustible === '') return;
    if (!pleinSur) {
      pleinSur = true;
      setTimeout(() => (pleinSur = false), 5000);
      return;
    }
    pleinSur = false;
    const abonner = { type: 'souscrire_contrat' as const, compagnie: 'total' };
    const ok = await agir(
      combustible === (vue.etat.plein ?? '')
        ? abonner
        : { type: 'lot', actions: [{ type: 'plein_automatique', combustible }, abonner] },
      t.plein.fait,
    );
    if (ok) choixPlein = null;
  }
  async function validerPlein() {
    if (choixPlein === null) return;
    const combustible = choixPlein;
    const ok = await agir(
      { type: 'plein_automatique', combustible: combustible === '' ? null : combustible },
      combustible === '' ? t.plein.arrete : remplir(t.plein.choisi, { nom: nomObjet(combustible) }),
    );
    if (ok) choixPlein = null;
  }

  // D1432 (Z14) : la flotte abîmée ne se répare pas ici ; la page dit où.
  const flottesAbimees = $derived(
    vue.etat.flottes.flatMap((f, n) => (f.vaisseaux.some((v) => v.degats_pct > 0.5) ? [n] : [])),
  );
  const enFlotte = $derived(vue.etat.flottes.reduce((n, f) => n + f.vaisseaux.filter((v) => v.degats_pct > 0.5).length, 0));
  const hangarAbime = $derived(vue.etat.hangar.filter((v) => v.degats_pct > 0.5).length > enFlotte);

  // D1432 (Z2) : l'enseigne ouverte vient au milieu de la barre.
  let barre = $state<HTMLElement | null>(null);
  $effect(() => {
    void id;
    const nav = barre;
    if (nav === null) return;
    untrack(() => {
      const ici = nav.querySelector<HTMLElement>('.racc.actif');
      if (ici) nav.scrollLeft += ici.getBoundingClientRect().left - nav.getBoundingClientRect().left - (nav.clientWidth - ici.offsetWidth) / 2;
    });
  });

  /** La barre des enseignes : les quartiers, dans l'ordre de la Métropole. */
  const groupes = $derived(
    QUARTIERS.map((q) => toutes.filter((e) => e.quartier === q.id)).filter((liste) => liste.length > 0),
  );
  const avecPanier = $derived(enseignesAvecPanier());
  const etape = $derived(vue.etat.tutoriel);
</script>

<div class="enseigne" data-ens={id} style={`${varsMarque(id)}; --vif: var(--b-clair); --fond: rgba(4, 10, 22, 0.82); --encre: #e6edf7`}>
  {#if IMAGES_ENSEIGNES[id]}
    <div class="decor" aria-hidden="true">
      <img src={IMAGES_ENSEIGNES[id]} alt="" />
      <span class="voile"></span>
    </div>
  {/if}
  <div class="place-visio" aria-hidden="true"></div>

  <!-- 33 : la barre des enseignes, comme la barre des bâtiments. -->
  <nav class="barre" aria-label={te.enseignes} bind:this={barre}>
    <Lien vers={cheminVille(ville.id)} classe="retour">
      <Icone trace={SIGNES.gauche} taille={14} />
      {nomVille(ville.id)}
    </Lien>
    {#each groupes as liste, rang (rang)}
      <span class="famille">
        {#each liste as e (e.id)}
          {@const ouverte = ouvertes.includes(e)}
          {@const dans = ouvreDans(e.id, heure)}
          {@const fermee = !ouverte || dans > 0}
          {@const nomE = compagnies[e.id]?.nom ?? e.id}
          {@const titreFerme =
            dans > 0
              ? remplir(te.racc_ferme, { nom: nomE, temps: compteARebours(dans * 60) })
              : !ouverte && restreint
                ? remplir(te.racc_restreint, { nom: nomE })
                : nomE}
          <!-- Maquette V5 : le titre dit si l'enseigne est fermée et si un panier y attend. -->
          <span
            class="racc"
            class:actif={e.id === id}
            class:fermee
            class:rond={signeRond(e.id)}
            data-ens={e.id}
            style={varsMarque(e.id)}
            title={avecPanier.includes(e.id) ? remplir(te.racc_panier, { nom: titreFerme }) : titreFerme}
          >
            {#snippet contenu()}
              <span class="signe"><Icone trace={SIGNES_ENSEIGNES[e.id] ?? ''} taille={16} /></span>
              {#if avecPanier.includes(e.id)}<span class="point" aria-hidden="true"></span>{/if}
              {#if fermee}<span class="cadenas"><Icone trace={SIGNES.cadenas} taille={9} couleur="#ffb547" /></span>{/if}
              <!-- D1432 (Z2, G8) : le nom de l'enseigne ouverte ; au téléphone, celui de chacune. -->
              {#if ui.etroit || e.id === id}<span class="nom-racc">{nomE}</span>{/if}
            {/snippet}
            <!-- D1435 : fermée à cette heure, on n'y entre pas. -->
            {#if !fermee}
              <Lien vers={cheminCompagnie(e.id, ville.id)} classe={cible === e.id && e.id !== id ? 'lien-racc clignote' : 'lien-racc'}>
                {@render contenu()}
              </Lien>
            {:else}
              <span class="lien-racc">{@render contenu()}</span>
            {/if}
          </span>
        {/each}
      </span>
    {/each}
  </nav>

  <!-- 21 : l'affiche, la plaque de la marque et son slogan à gauche, l'encadré à droite. -->
  <header class="affiche">
    <div class="gauche">
      <div class="plaque" class:rond={signeRond(id)}>
        <span class="signe"><Icone trace={SIGNES_ENSEIGNES[id] ?? ''} taille={32} /></span>
        <!-- D1345 : --lettres (la plus longue ligne) règle la taille pour que le mot tienne dans la plaque. -->
        <h1 class="mot" style:--lettres={Math.max(...marque.mot.split('\n').map((l) => l.length))}>
          {#each marque.mot.split('\n') as ligne, i (i)}{#if i > 0}<br />{/if}{ligne}{/each}
        </h1>
      </div>
      <p class="slogan">{compagnies[id]?.slogan}</p>
      {#if ENSEIGNES_PROVISOIRES.includes(id) && session.moi?.admin}
        <!-- D1176 (Q-K225) : un outil de développement, qui disparaîtra quand chaque objet aura sa compagnie. -->
        <p class="provisoire">{te.provisoire}</p>
      {/if}
    </div>
    <dl class="cadre">
      <div class:orange={cadre.orange}>
        <dt>{cadre.titre}</dt>
        <dd class:vide={cadre.vide}>{cadre.valeur}{#if cadre.unite}<small>{cadre.unite}</small>{/if}</dd>
        <span>{cadre.sous}</span>
        {#if cadre.panier && !ui.etroit}
          <button class="commander" onclick={() => (ui.panierDemande = ++demandes)}>{te.commander}<i aria-hidden="true">›</i></button>
        {/if}
      </div>
    </dl>
  </header>

  {#if defilant.length > 0}
    <div class="defilant" aria-hidden="true">
      <div class="piste">
        {#each [0, 1] as fois (fois)}
          <span class="tour">
            {#each defilant as d (d.objet)}
              <span>
                {nomObjet(d.objet)}
                {trois.format(d.cours)}&nbsp;{monnaie.sigle}/{(catalogue.objets.objet.find((o) => o.id === d.objet)?.vrac ?? false) ? 'kg' : 'pièce'}
                {#if d.pct !== null && Math.abs(d.pct) >= 0.05}{pctFormat.format(d.pct)}&nbsp;%{/if}
              </span>
            {/each}
          </span>
        {/each}
      </div>
    </div>
  {/if}

  {#if onglets}
    <div class="onglets" role="tablist">
      <button
        role="tab"
        aria-selected={onglet === 'catalogue'}
        class:actif={onglet === 'catalogue'}
        onclick={() => (onglet = 'catalogue')}
      >
        {acheteur ? te.rachat : te.catalogue}
        {#if !acheteur}<span class="compte">{catalogueN}</span>{/if}
      </button>
      <button role="tab" aria-selected={onglet === 'services'} class:actif={onglet === 'services'} onclick={() => (onglet = 'services')}>
        {te.services}
        <span class="compte">{servicesN}</span>
      </button>
    </div>
  {/if}

  <div class="contenu">
    <!-- D986 : les locations de Sellr, Open Security et Agency. -->
    {#if id === 'open_security' || id === 'agency'}<Locations {vue} compagnie={id} />{/if}
    {#if id === 'tiki_bar'}
      <TikiBar {vue} />
    {:else if id === 'comptoir'}
      <ComptoirPage {vue} bind:miennes />
    {:else if id === 'open_security'}
      <OpenSecurity {vue} {ville} />
    {:else if id === 'recyclage'}
      {#if onglet === 'services'}<div class="services"><CentreRecyclage {vue} bind:kg={kgDechets} /></div>{/if}
    {:else if id === 'total'}
      {#if onglet === 'services'}
        <!-- L'abonnement de LePlein (D644) : le combustible se choisit avant de souscrire (D748). -->
        <section class="panneau abonnement">
          <h2>{t.plein.titre}</h2>
          <p>
            {remplir(t.plein.texte, { jours: reglesPlein.contrat_jours, seuil: reglesPlein.seuil_pct })}
            {te.plein_definitif}
          </p>
          <p class="prix"><b>{nombre(reglesPlein.contrat_tx)}</b> {monnaie.sigle}</p>
          <label class="requis">
            <span>{te.plein_requis}</span>
            <select value={pleinVoulu} disabled={jeu.occupe} onchange={(e) => choisirPlein(e.currentTarget.value)}>
              <option value="">{pleinActif && vue.etat.plein ? te.plein_aucun : te.plein_choisis}</option>
              {#each combustiblesPlein as c (c)}<option value={c}>{nomObjet(c)}</option>{/each}
            </select>
          </label>
          {#if pleinActif && choixPlein !== null}
            <!-- Abonnement en cours : le changement se valide (D964). -->
            <div class="valider-plein">
              <p>
                {choixPlein === ''
                  ? te.plein_arret
                  : remplir(te.plein_change, { nom: nomObjet(choixPlein), seuil: reglesPlein.seuil_pct })}
              </p>
              <button class="cta" disabled={jeu.occupe} onclick={() => void validerPlein()}>
                {choixPlein === '' ? te.plein_valider_arret : remplir(te.plein_valider, { nom: nomObjet(choixPlein) })}
              </button>
              <button class="garder" disabled={jeu.occupe} onclick={() => (choixPlein = null)}>{te.plein_garder}</button>
            </div>
          {:else if pleinVoulu === ''}
            <button class="cta attend" disabled>{te.plein_attend}</button>
          {:else}
            <button
              class="cta"
              class:manque={vue.etat.tx < reglesPlein.contrat_tx}
              disabled={jeu.occupe || vue.etat.tx < reglesPlein.contrat_tx || pasEncoreRenouvelable(vue, finPlein) !== null}
              onclick={() => void souscrirePlein()}
            >
              {pasEncoreRenouvelable(vue, finPlein) ?? (vue.etat.tx < reglesPlein.contrat_tx
                ? remplir(tv.manque, { tx: nombre(reglesPlein.contrat_tx - vue.etat.tx) })
                : remplir(pleinSur ? te.plein_confirmer : pleinActif ? t.contrat.prolonger : t.contrat.souscrire, {
                    nom: nomObjet(pleinVoulu),
                    tx: nombre(reglesPlein.contrat_tx),
                    jours: reglesPlein.contrat_jours,
                  }))}
            </button>
          {/if}
          {#if pleinActif}
            <p class="meta">{remplir(t.contrat.en_cours, { temps: echeance(finPlein - vue.maintenant) })}</p>
          {/if}
        </section>
      {:else}
        <Vitrine {vue} {ville} {enseigne} sansTitre />
      {/if}
    {:else if acheteur}
      <Rachat {vue} {ville} {enseigne} onglet={onglet === 'services' ? 'services' : 'rachat'} />
      <!-- D1432 (Z7) : on vient chez Sellr pour vendre ; la location passe après. -->
      {#if id === 'sellr'}<div class="sous-rachat"><Locations {vue} compagnie="sellr" /></div>{/if}
    {:else if id === 'repair'}
      <!-- Repair : le joueur choisit combien de points réparer (D748, 45). -->
      <section class="panneau reparer">
        <h2>{t.repair.titre}</h2>
        <p>{te.repair_texte}</p>
        <p class="prix"><b>{prixPoint.format(prixPointRepair)}</b> {te.repair_le_point}</p>
        {#if degatsMax === 0}
          <p>{t.repair.rien}</p>
          {#if libre && (flottesAbimees.length > 0 || hangarAbime)}
            <p>{te.repair_vehicules}</p>
            <div class="vers-flottes">
              {#each flottesAbimees as n (n)}
                <Lien vers={cheminFlotte(n)} classe="vers-flotte">{nomFlotte(vue, n)} <Icone trace={SIGNES.droite} taille={14} /></Lien>
              {/each}
              {#if hangarAbime}
                <Lien vers={cheminBatiment('spatioport')} classe="vers-flotte">{textes.jeu.batiments.spatioport.nom} <Icone trace={SIGNES.droite} taille={14} /></Lien>
              {/if}
            </div>
          {/if}
        {:else}
          <label class="curseur">
            <span>{te.repair_points}</span>
            <!-- Pendant la prise en main, tout ce qu’on peut payer y passe (D870) : le curseur est réglé d’avance. -->
            <input type="range" min="1" max={degatsMax} step="1" bind:value={points} disabled={!libre} />
            <b>{points}</b>
          </label>
          <p class="calcul">
            {remplir(points <= 1 ? te.repair_calcul_un : te.repair_calcul, { n: points, prix: prixPoint.format(prixPointRepair) })}
            <b>{nombre(prixRepair)} {monnaie.sigle}</b>
          </p>
          {#if travauxRepair > 0}
            <p class="meta">{remplir(te.repair_duree, { duree: duree(travauxRepair), niveau: niveauBase(vue) })}</p>
          {/if}
          <button
            class="cta"
            class:clignote={etape === TUTO.COMMANDER_REPAIR && pret()}
            class:manque={vue.etat.tx < prixRepair}
            disabled={jeu.occupe || points < 1 || quaisPris || vue.etat.tx < prixRepair}
            onclick={reparer}
          >
            {vue.etat.tx < prixRepair
              ? remplir(tv.manque, { tx: nombre(prixRepair - vue.etat.tx) })
              : remplir(te.repair_bouton, { tx: nombre(prixRepair) })}
          </button>
          {#if quaisPris}<p class="meta">{t.quais_occupes}</p>{/if}
        {/if}
      </section>
    {:else if vend}
      <!-- D984 : Agency vend les bâtiments en kit (l'ancien Office des bâtiments de la Capitale). -->
      {#if id === 'agency'}<div class="kits"><Office {vue} /></div>{/if}
      <Vitrine {vue} {ville} {enseigne} />
    {/if}
  </div>
  {#if ui.etroit && libre && vend}<PanierTelephone {vue} {ville} enseigne={id} />{/if}
</div>

<style>
  .enseigne {
    position: relative;
    isolation: isolate;
    min-height: 100%;
    /* La page passe sous la colonne des vues (main.rue) : le contenu commence après elle. */
    padding: 0 0 32px 46px;
    color: #dfe8f5;
  }
  .decor {
    position: absolute;
    z-index: -1;
    left: 0;
    right: 0;
    top: 0;
    height: 430px;
    overflow: hidden;
    pointer-events: none;
    mask-image: linear-gradient(to bottom, #000 0, #000 52%, transparent 100%);
  }
  .decor img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: center 40%;
    filter: saturate(1.05) contrast(1.05);
  }
  [data-ens='coyotech'] .decor img,
  [data-ens='tiki_bar'] .decor img,
  [data-ens='latter_electronics'] .decor img {
    object-position: center 30%;
  }
  .voile {
    position: absolute;
    inset: 0;
    background:
      linear-gradient(90deg, rgba(3, 7, 14, 0.92) 0%, rgba(3, 7, 14, 0.74) 34%, rgba(3, 7, 14, 0.2) 68%, rgba(3, 7, 14, 0.35) 100%),
      linear-gradient(180deg, rgba(3, 7, 14, 0.55) 0%, rgba(3, 7, 14, 0) 26%);
  }
  .place-visio {
    float: right;
    width: var(--place-visio, 286px);
    /* D1521 : replié (hauteur 0), le visiophone ne garde plus de place : la barre du haut s’arrêtait 28 px avant le bord. */
    height: min(var(--haut-visio, 0px) * 2, var(--haut-visio, 0px) + 8px);
    margin-left: 18px;
  }

  /* --- 33 · La barre des enseignes ------------------------------------------------------------- */
  .barre {
    position: sticky;
    top: 0;
    z-index: 5;
    display: flex;
    align-items: stretch;
    height: 46px;
    padding: 0 12px;
    overflow-x: auto;
    scrollbar-width: none;
    background: rgba(4, 10, 22, 0.78);
    border-bottom: 1px solid rgba(255, 255, 255, 0.1);
    backdrop-filter: blur(10px);
  }
  .barre :global(.retour) {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 0 14px 0 4px;
    color: #b9c6d8;
    text-decoration: none;
    font: 600 13px/1 var(--titre);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    white-space: nowrap;
  }
  .barre :global(.retour:hover) {
    color: #fff;
  }
  .famille {
    display: flex;
    align-items: stretch;
    padding: 0 4px;
    border-left: 1px solid rgba(255, 255, 255, 0.12);
  }
  .racc {
    display: flex;
  }
  .racc :global(.lien-racc) {
    position: relative;
    display: flex;
    align-items: center;
    padding: 0 7px;
    color: var(--b-vif);
    text-decoration: none;
  }
  .racc .signe {
    width: 26px;
    height: 26px;
    display: grid;
    place-items: center;
    flex: none;
    border-radius: var(--b-rayon);
    opacity: 0.78;
  }
  .racc.rond .signe {
    border-radius: 50%;
  }
  .racc :global(a.lien-racc:hover .signe) {
    opacity: 1;
    background: rgba(255, 255, 255, 0.08);
  }
  .racc.actif :global(.lien-racc) {
    box-shadow: inset 0 -2px 0 var(--b-vif);
  }
  .racc.actif .signe {
    opacity: 1;
    background: var(--b-encre);
    color: var(--b-fond);
  }
  .racc.actif[data-ens='avis'] .signe {
    background: #c4161c;
    color: #e9e2d0;
  }
  .racc.actif[data-ens='tiki_bar'] .signe {
    background: #ff7a59;
    color: #2b0f1e;
  }
  .racc.fermee .signe {
    opacity: 0.35;
    filter: grayscale(1);
  }
  .point {
    position: absolute;
    top: 8px;
    right: 3px;
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: #43d1ff;
    border: 2px solid #050b17;
  }
  .nom-racc {
    margin-left: 6px;
    font: 700 13px/1 var(--titre);
    letter-spacing: 0.04em;
    color: #eef3fb;
    white-space: nowrap;
  }
  .vers-flottes {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .vers-flottes :global(.vers-flotte) {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: 36px;
    padding: 0 12px;
    border: 1px solid rgba(67, 209, 255, 0.45);
    color: #43d1ff;
    font: 600 13px/1 var(--corps);
    text-decoration: none;
  }
  .cadenas {
    position: absolute;
    bottom: 5px;
    left: 50%;
    transform: translateX(-50%);
    display: grid;
  }

  /* --- 21 · L'affiche ------------------------------------------------------------------------- */
  /* D1345 : page étroite (Canal Radio ouvert, petit écran) : l'encadré passe sous la plaque au lieu de l'écraser. */
  .enseigne {
    container: enseigne / inline-size;
  }
  .affiche {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: end;
    gap: 24px;
    min-height: 198px;
    padding: 22px 18px 22px;
    box-sizing: border-box;
  }
  @container enseigne (max-width: 640px) {
    .affiche {
      grid-template-columns: minmax(0, 1fr);
      min-height: 0;
    }
  }
  .gauche {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 14px;
    min-width: 0;
    /* D1345 : le mot de la marque se mesure à la place qu'il a (il débordait de sa plaque : « CASHCAILL »). */
    container-type: inline-size;
  }
  .plaque {
    display: inline-flex;
    align-items: center;
    gap: 16px;
    max-width: 100%;
    padding: 14px 22px 14px 14px;
    background: var(--b-fond);
    color: var(--b-encre);
    clip-path: polygon(0 0, calc(100% - 18px) 0, 100% 18px, 100% 100%, 0 100%);
  }
  [data-ens='agency'] .plaque,
  [data-ens='tiki_bar'] .plaque,
  [data-ens='recyclage'] .plaque {
    clip-path: none;
    border-radius: var(--b-rayon);
  }
  [data-ens='defense_steel'] .plaque {
    clip-path: polygon(0 0, 100% 0, 100% calc(100% - 18px), calc(100% - 18px) 100%, 0 100%);
  }
  [data-ens='avis'] .plaque {
    clip-path: none;
    outline: 3px double #1a1210;
    outline-offset: -8px;
    padding: 18px 24px 16px 18px;
  }
  .plaque .signe {
    flex: none;
    width: 52px;
    height: 52px;
    display: grid;
    place-items: center;
    background: var(--b-encre);
    color: var(--b-fond);
    border-radius: var(--b-rayon);
  }
  .plaque.rond .signe {
    border-radius: 50%;
  }
  [data-ens='defense_steel'] .plaque .signe {
    clip-path: polygon(0 0, 100% 0, 100% 100%, 10px 100%, 0 calc(100% - 10px));
  }
  [data-ens='avis'] .plaque .signe {
    background: #c4161c;
    color: #e9e2d0;
  }
  [data-ens='tiki_bar'] .plaque .signe {
    background: #ff7a59;
    color: #2b0f1e;
  }
  .mot {
    margin: 0;
    font-family: var(--b-police);
    font-weight: var(--b-poids);
    font-style: var(--b-style);
    font-size: var(--b-h);
    letter-spacing: var(--b-espace);
    text-transform: var(--b-casse);
    line-height: 0.92;
    white-space: nowrap;
    color: inherit;
    /* Signe (52 px), écart et marges de la plaque retirés ; environ 0,6 em par lettre. */
    font-size: min(var(--b-h), calc((100cqi - 110px) / var(--lettres, 8) * 1.6));
  }
  [data-ens='coyotech'] .mot {
    background: #c9a6ff;
    color: #170d2b;
    padding: 6px 10px 2px;
  }
  .provisoire {
    margin: 10px 0 0;
    padding: 4px 10px;
    display: inline-block;
    border: 1px dashed currentColor;
    border-radius: 3px;
    font: 600 11px/1.4 var(--mono, monospace);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    opacity: 0.85;
  }

  .slogan {
    margin: 0;
    max-width: 44ch;
    font: 500 17px/1.4 var(--corps);
    color: #eef3fb;
    text-shadow: 0 1px 2px rgba(0, 0, 0, 0.9);
  }

  /* L'encadré du joueur : même forme que l'encadré « Capacité / Énergie » des bâtiments. */
  .cadre {
    position: relative;
    display: grid;
    grid-template-columns: minmax(150px, auto);
    margin: 0;
    background: rgba(4, 10, 22, 0.78);
    border: 1px solid rgba(255, 255, 255, 0.12);
    backdrop-filter: blur(10px);
  }
  .cadre::before,
  .cadre::after {
    content: '';
    position: absolute;
    width: 12px;
    height: 12px;
    border: 2px solid var(--b-clair);
    pointer-events: none;
  }
  .cadre::before {
    left: -1px;
    top: -1px;
    border-right: 0;
    border-bottom: 0;
  }
  .cadre::after {
    right: -1px;
    bottom: -1px;
    border-left: 0;
    border-top: 0;
  }
  .cadre > div {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 14px 22px;
  }
  .cadre dt {
    font: 700 11px/1 var(--corps);
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: #a9bfdc;
  }
  .cadre dd {
    margin: 6px 0 0;
    font: 700 30px/1 var(--titre);
    color: #f2f6fc;
    font-variant-numeric: tabular-nums;
    letter-spacing: 0.02em;
  }
  .cadre dd small {
    margin-left: 4px;
    font-size: 15px;
    color: #a9bfdc;
  }
  .cadre dd.vide {
    font-size: 24px;
    color: #a9bfdc;
  }
  .cadre .orange dd {
    color: #ffb547;
  }
  .cadre span {
    font: 500 13px/1.3 var(--corps);
    color: #a9bfdc;
  }
  /* D1524 : le panier se commande dans le visiophone ; ce bouton l'ouvre quand il est replié. */
  .cadre .commander {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    min-height: 32px;
    margin-top: 8px;
    padding: 0 14px;
    border: 0;
    background: var(--b-clair);
    color: #fff;
    font: 700 12px/1 var(--corps);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    cursor: pointer;
  }
  .cadre .commander:hover {
    filter: brightness(1.12);
  }
  .cadre .commander i {
    font-style: normal;
  }
  .cadre :global(.case-lien) {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    margin-top: 6px;
    color: #43d1ff;
    font: 600 12px/1.2 var(--corps);
    text-decoration: none;
  }

  /* --- 31 · Le bandeau défilant de l'acheteur -------------------------------------------------- */
  .defilant {
    display: flow-root;
    margin: 0 18px;
    overflow: hidden;
    padding: 8px 12px;
    background: rgba(4, 10, 22, 0.8);
    border: 1px solid rgba(255, 255, 255, 0.1);
    backdrop-filter: blur(8px);
    color: var(--b-clair);
    font: 600 12px/1 var(--corps);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .piste {
    display: inline-flex;
    animation: defile 60s linear infinite;
  }
  .tour > span {
    padding-right: 40px;
  }
  @keyframes defile {
    to {
      transform: translateX(-50%);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .piste {
      animation: none;
    }
  }

  /* --- 36 · Les onglets ----------------------------------------------------------------------- */
  .onglets {
    display: flex;
    gap: 4px;
    margin: 16px 18px 0;
    border-bottom: 1px solid rgba(255, 255, 255, 0.12);
  }
  .onglets button {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    margin-bottom: -1px;
    padding: 10px 14px;
    background: none;
    border: 0;
    border-bottom: 2px solid transparent;
    color: #a9bfdc;
    font: 600 15px/1 var(--corps);
    cursor: pointer;
  }
  .onglets button:hover {
    color: #fff;
  }
  .onglets button.actif {
    color: #fff;
    border-bottom-color: var(--b-clair);
  }
  .compte {
    min-width: 20px;
    padding: 2px 6px;
    box-sizing: border-box;
    border-radius: 10px;
    background: rgba(255, 255, 255, 0.1);
    font: 600 12px/1.2 var(--corps);
    color: #dfe8f5;
    text-align: center;
  }
  .services {
    padding: 16px 0 0;
  }

  /* --- Les services : Repair, LePlein ---------------------------------------------------------- */
  .contenu {
    display: flow-root;
  }
  .panneau {
    display: grid;
    gap: 10px;
    max-width: 640px;
    margin: 18px 18px 0;
    padding: 18px 20px;
    background: rgba(4, 10, 22, 0.82);
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-top: 2px solid var(--b-clair);
    backdrop-filter: blur(12px);
  }
  .panneau h2 {
    margin: 0;
    font: 700 16px/1.2 var(--titre);
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: var(--b-clair);
  }
  .panneau p {
    margin: 0;
    font: 400 13px/1.45 var(--corps);
    color: #c9d6ea;
  }
  .panneau .prix b {
    font-family: var(--b-police);
    font-weight: var(--b-poids);
    font-style: var(--b-style);
    font-size: 26px;
    line-height: 1;
    color: var(--b-clair);
  }
  .meta {
    font-size: 12px !important;
    color: #a9bfdc !important;
  }
  .cta {
    justify-self: start;
    padding: 10px 16px;
    border: 1px solid var(--b-clair);
    border-radius: var(--b-rayon);
    background: var(--b-clair);
    color: #050b17;
    font: 700 12px/1 var(--corps);
    letter-spacing: 0.06em;
    text-transform: uppercase;
    cursor: pointer;
  }
  .cta:disabled {
    cursor: not-allowed;
  }
  .valider-plein {
    display: grid;
    gap: 8px;
    padding: 10px 12px;
    border: 1px solid var(--b-clair);
    border-radius: var(--b-rayon);
    background: rgba(67, 209, 255, 0.06);
  }
  .valider-plein p {
    margin: 0;
  }
  .garder {
    justify-self: start;
    padding: 0;
    border: 0;
    background: none;
    color: #b9c9dc;
    font: 500 12px/1.4 var(--corps);
    text-decoration: underline;
    cursor: pointer;
  }
  .cta.attend:disabled {
    background: rgba(255, 255, 255, 0.05);
    color: #b9c9dc;
    border: 1px dashed rgba(185, 201, 220, 0.55);
  }
  .requis {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 6px;
  }
  .requis span {
    font: 600 12px/1.2 var(--corps);
    letter-spacing: 0.04em;
    color: #ffd2a8;
  }
  .requis select {
    min-width: 280px;
    padding: 8px 10px;
    border: 1px solid rgba(255, 138, 31, 0.75);
    background: #0a1220;
    color: #fff;
    font: 500 14px/1.2 var(--corps);
  }
  .curseur {
    display: flex;
    align-items: center;
    gap: 12px;
    font: 500 13px/1.2 var(--corps);
    color: #cfdcec;
  }
  .curseur span {
    white-space: nowrap;
  }
  .curseur input {
    flex: 1;
    min-width: 0;
    accent-color: var(--b-clair);
  }
  .curseur b {
    min-width: 2ch;
    font: 700 20px/1 var(--titre);
    color: #fff;
    text-align: right;
  }
  .calcul b {
    color: #fff;
  }

  .kits {
    margin: 18px 18px 0;
  }

  /* Un seul modèle de bouton désactivé (D746, D748) : « Il te manque N TX » en orange hachuré. */
  .enseigne :global(button.manque:disabled) {
    background: repeating-linear-gradient(135deg, rgba(255, 138, 31, 0.1) 0 6px, transparent 6px 12px) !important;
    color: #ffb27a !important;
    border: 1px dashed rgba(255, 138, 31, 0.75) !important;
    opacity: 1 !important;
    cursor: not-allowed;
  }
  .enseigne :global(button.off:disabled) {
    background: transparent !important;
    color: #a9bcd3 !important;
    border: 1px dashed rgba(169, 188, 211, 0.55) !important;
    opacity: 1 !important;
    text-transform: none;
    letter-spacing: 0;
  }
  .enseigne[data-ens='tiki_bar'] :global(button.off:disabled) {
    color: #ffb547 !important;
    border-color: rgba(255, 181, 71, 0.6) !important;
  }
  /* Téléphone : le visiophone n'est pas posé sur la page, et la colonne des vues est en bas. */
  @media (max-width: 900px) {
    .enseigne {
      padding-left: 0;
    }
    /* Le panier passe sous la plaque ; le mot de la marque à moitié taille tient dans l'écran. */
    .affiche {
      grid-template-columns: minmax(0, 1fr);
      min-height: 0;
    }
    .mot {
      font-size: min(calc(var(--b-h) * 0.5), calc((100cqi - 110px) / var(--lettres, 8) * 1.6));
    }
    .place-visio {
      display: none;
    }
    /* D1432 (G8, M10) : le nom sous chaque icône, et de la place pour le doigt. */
    .barre {
      height: 62px;
      padding: 0 6px;
    }
    .racc :global(.lien-racc) {
      flex-direction: column;
      justify-content: center;
      gap: 3px;
      min-width: 56px;
    }
    .nom-racc {
      margin: 0;
      font-size: 12px;
      letter-spacing: 0;
      color: #a9bfdc;
    }
    .racc.actif .nom-racc {
      color: #fff;
    }
    .point {
      right: 14px;
    }
    .cadenas {
      bottom: 20px;
    }
    .affiche {
      gap: 14px;
      padding: 16px 12px;
    }
    .cadre dt {
      font-size: 12px;
    }
    .panneau {
      margin-inline: 12px;
      padding: 14px;
    }
    .onglets {
      margin-inline: 12px;
    }
    .onglets button,
    .cta,
    .garder,
    .vers-flottes :global(.vers-flotte) {
      min-height: 44px;
    }
    .requis {
      align-items: stretch;
    }
    .requis select {
      min-width: 0;
      min-height: 44px;
      font-size: 16px;
    }
    .curseur {
      flex-wrap: wrap;
    }
    .curseur input {
      height: 44px;
    }
  }
  /* D1521 : la location, sous le rachat de Sellr, dans les mêmes marges que lui. */
  .sous-rachat {
    padding: 0 18px;
  }
  @media (max-width: 900px) {
    .sous-rachat {
      padding: 0;
    }
  }
</style>
