<script lang="ts">
  import { monnaie } from '../../lib/monnaie.svelte';
  // Le visiophone / minimap (maquette MiniCarte) : en veille il montre le plan de la base ;
  // quand quelqu'un appelle (l'IA du joueur, une compagnie), son visage prend l'écran et sa
  // réplique s'affiche dessous, avec son numéro (« E1M3 »). Il montre aussi le détail de ce que
  // le joueur examine (son Hexatag, une offre de rachat) et, dessous, les cargos en route (D529).
  import { agir, contenuCargo, enStock, fiche, jeu, nomObjet } from '../../lib/base.svelte';
  import { nomPoint } from '../../lib/carte';
  import { flottesFormees, nomFlotte, soute, souteMax, villeDe as villeDeFlotte } from '../../lib/flottes';
  import { CHEMIN_HISTORIQUE, CHEMIN_PLANETE, cheminRapport, cheminCompagnie, cheminVille } from '../../lib/ecrans';
  import {
    deMarque,
    enseigneDe,
    illustrationVitrine,
    IMAGES_ENSEIGNES,
    PICTOS,
    SIGNES_ENSEIGNES,
    signeRond,
    varsMarque,
  } from '../../lib/enseignes';
  import { nombre, rebours, remplir, taux } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { BATIMENTS, SIGNES } from '../../lib/icones';
  import { morceauxAvecBatiments } from '../../lib/batiments';
  import { conseils as conseilsDe } from '../../lib/conseils';
  import { IMAGES, photoObjet } from '../../lib/images';
  import { dessinObjet } from '../../lib/icones';
  import { oublierTus, selectionner, taireConseil, ui } from '../../lib/interface.svelte';
  import Lien from '../../lib/Lien.svelte';
  import { aller, session } from '../../lib/etat.svelte';
  import { tick, type Snippet } from 'svelte';
  import {
    aBouton,
    aDire,
    explicationsAPasser,
    montre,
    objectif,
    passerExplications,
    pret,
    progression,
    alerte,
    attente,
    choixPose,
    repondre,
    couperCourant,
    repliqueSuivante,
    TUTO,
    visio,
    type Replique,
  } from '../../lib/visio.svelte';
  import { sonner } from '../../lib/son.svelte';
  import textes from '../../textes/fr.json';
  import type { OptionChoix } from '../../types/OptionChoix';
  import type { VueBase } from '../../types/VueBase';
  import {
    compteLot,
    comptePanier,
    fraisPort,
    rachatDuJour,
    enseignesAvecPanier,
    envois,
    lot,
    pasPanier,
    reglerPanier,
    viderLot,
    noterPanier,
    viderPanier,
    suiteCombustible,
  } from '../../lib/ventes.svelte';
  import { nomVille, trajet } from '../../lib/villes';
  import QuantitePanier from './QuantitePanier.svelte';
  import VersSellr from './VersSellr.svelte';
  import Rapports from './Rapports.svelte';
  import { nouveaux } from '../../lib/rapports.svelte';

  // `children` : la fiche de ce que le joueur a sélectionné. Tout s'ouvre ici, jamais ailleurs (D531).
  // D566 : `replier` donné, l'en-tête porte le bouton qui replie la colonne, à la place de « En veille ».
  let {
    vue,
    compact = false,
    sansRapports = false,
    replier,
    children,
  }: { vue: VueBase; compact?: boolean; sansRapports?: boolean; replier?: () => void; children?: Snippet } = $props();

  const t = textes.jeu.tutoriel;
  const voix: Record<string, { nom: string; role: string }> = t.voix;
  const compagnies: Record<string, { nom: string }> = textes.jeu.compagnies;
  /** Le Fixer ne montre pas son visage (D544). */
  const ANONYME = { sigle: '?', fond: '#15171d', encre: '#b48cff' };
  const prixFormat = { format: taux };

  const etape = $derived(vue.etat.tutoriel);
  /** Combien de messages en arrière le joueur relit (0 : le message du moment). */
  let recul = $state(0);
  $effect(() => {
    void visio.passees;
    void visio.file[0]?.code;
    recul = 0;
    if (visio.file.length > 0) sonner('message');
  });
  const replique = $derived((recul > 0 ? visio.passees.at(-recul) : visio.file[0]) ?? null);
  // D1365 : le choix que l'IA pose, et ses réponses.
  const motsChoix: Record<string, Record<string, { nom: string; effet: string }>> = t.choix;
  const choix = $derived(jeu.catalogue!.depart.choix.find((c) => c.id === choixPose()) ?? null);
  function gain(o: OptionChoix): string {
    const objets = Object.entries(o.objets).map(([objet, quantite]) => ({ objet, quantite: quantite ?? 0 }));
    const recu = [...(o.tx > 0 ? [`+${nombre(o.tx)} ${monnaie.sigle}`] : []), ...(objets.length > 0 ? [contenuCargo(objets, true)] : [])].join(' · ');
    return recu && o.a_la_livraison ? `${recu} ${t.choix_livraison}` : recu;
  }
  async function choisir(id: string, option: string): Promise<void> {
    if (await agir({ type: 'choisir', choix: id, option })) repondre(id, option);
  }
  const avancee = $derived(progression(etape));
  const but = $derived(objectif(etape));
  const reste = $derived(aDire(visio.file) - 1);
  // D966 : hors de la prise en main, les livraisons sont en bas à droite de l'écran (Livraisons.svelte) ; le visiophone
  // ne les garde que sur téléphone.
  const cargos = $derived(compact || vue.etat.tutoriel < TUTO.LIBRE ? vue.etat.commandes : []);
  /** Téléphone : « À faire » se replie en une ligne, pour laisser voir la page (D548). */
  let replie = $state(localStorage.getItem('fondation-afaire-replie') === '1');
  function plier() {
    replie = !replie;
    localStorage.setItem('fondation-afaire-replie', replie ? '1' : '0');
  }

  // --- Ce que le joueur examine ---------------------------------------------------------------
  const hexatag = $derived(
    ui.selection?.genre === 'objet' && ui.selection.objet === 'hexatag' && etape === TUTO.TRANSFERER_IA,
  );
  /** L'annonce de mission ouverte (D541). */
  const mission = $derived(/* D1364 : située pour la base */ vue.missions.find((m) => m.id === ui.mission) ?? null);
  const annonces: Record<string, { titre: string; texte: string }> = textes.jeu.missions;
  const a = textes.jeu.annonces;
  const article = $derived(
    ui.offre === null
      ? null
      : (jeu.catalogue!.metropole.article.find(
          (a) => a.objet === ui.offre && a.compagnie === ui.acheteur && a.vente != null,
        ) ?? null),
  );
  const regles = $derived(jeu.catalogue!.metropole.regles);
  /** La Métropole de la compagnie : son trajet et le prix de sa course. */
  const ville = $derived(
    jeu.catalogue!.metropole.ville.find((v) => v.acheteur === article?.compagnie) ?? jeu.catalogue!.metropole.ville[0],
  );
  const stock = $derived(article === null ? 0 : Math.floor(enStock(article.objet) + 1e-9));
  const vrac = $derived(article !== null && (fiche(article.objet)?.vrac ?? false));
  const pas = $derived(vrac ? 100 : 1);
  /** Pendant la prise en main, la quantité est fixée : tout le stock. */
  const verrou = $derived(etape < TUTO.LIBRE);
  // D1336 (Kewop, 20/12 : « je clique sur Marquer sur la carte mais je ne vois rien ») : la mission marquée s'ouvre
  // sur la carte, cadrée de la base au retrait et à la livraison, sa fiche ouverte (D568 : pas de clic de plus).
  function voirMission(): void {
    ui.mission = null;
    ui.ouvrirLieu = 'mission';
    aller(CHEMIN_PLANETE);
  }
  async function marquerMission(id: string): Promise<void> {
    if (await agir({ type: 'suivre_mission', mission: id })) voirMission();
  }
  let saisie = $state<number | null>(null);
  $effect(() => {
    void ui.offre;
    saisie = null;
  });
  const quantite = $derived(verrou || saisie === null ? stock : Math.max(0, Math.min(stock, Math.floor(saisie))));
  /** Au cours du jour de la Métropole de l'acheteur (D582). */
  const brut = $derived(
    article === null ? 0 : Math.floor(quantite * (rachatDuJour(vue, jeu.catalogue!, article.objet, article.compagnie) ?? 0) + 1e-9),
  );
  const taxe = $derived(Math.floor((brut * regles.taxe_pct) / 100));
  /** Sous contrat (D554), l'acheteur ne fait pas payer la course. */
  const contrat = $derived((vue.etat.contrats?.[ville.acheteur] ?? 0) > vue.maintenant);
  const course = $derived(contrat ? 0 : Math.min(fraisPort(vue, jeu.catalogue!, ville.course_tx), brut - taxe));
  const net = $derived(brut - taxe - course);
  const delai = $derived(etape < TUTO.LIBRE ? ville.delai_tutoriel_s : ville.delai_s);

  // --- Le lot de vente (D571) : les objets cochés, vendus en un seul cargo ---------------------
  const tv = textes.jeu.ventes;
  const tv5 = textes.jeu.ville_v5;
  // D1152 : les conseils de l'Aide de camp (une flotte à sec ou enlisée, un bâtiment en peine), avec leurs solutions.
  const tc = textes.jeu.conseils;
  // D1171 (Q-K237) : « OK, compris » fait taire un conseil tant que sa situation dure.
  const tousLesConseils = $derived(ui.conseils ? conseilsDe(vue) : []);
  // D1432 : au téléphone aussi, sur une ligne qu'on déplie.
  const lesConseils = $derived(tousLesConseils.filter((c) => !ui.conseilsTus.includes(c.id)));
  let conseilsOuverts = $state(false);
  // D1448 : les rapports de combat pas encore ouverts s'annoncent ici, sur toutes les pages.
  const neufs = $derived(sansRapports ? [] : nouveaux(vue));
  $effect(() => {
    if (ui.conseils) oublierTus(tousLesConseils.map((c) => c.id));
  });
  // D870 : les deux ventes de la prise en main passent aussi par le lot, comme en jeu libre.
  const lotOuvert = $derived(
    lot.ouvert &&
      lot.compagnie !== null &&
      lot.objets.length > 0 &&
      (etape >= TUTO.LIBRE || etape === TUTO.VENDRE_MINERAI || etape === TUTO.REVENDRE),
  );
  const compte = $derived(lotOuvert && lot.compagnie !== null ? compteLot(vue, jeu.catalogue!, lot.compagnie, lot.objets) : null);
  // D1345 : à la première vente, le pilote rabote le prix (D531) : la fiche annonce une estimation, pas une promesse.
  const estimation = $derived(etape === TUTO.VENDRE_MINERAI);
  async function vendreLot() {
    if (compte === null || lot.compagnie === null || compte.articles.length === 0) return;
    const compagnie = lot.compagnie;
    // Pendant la prise en main, le serveur attend une vente d'un seul objet.
    const [seul] = compte.articles;
    const ok = await agir(
      etape < TUTO.LIBRE && compte.articles.length === 1
        ? { type: 'vendre', objet: seul.objet, quantite: seul.quantite, compagnie }
        : { type: 'vendre_lot', compagnie, articles: compte.articles },
      remplir(estimation ? tv.fait_estime : tv.fait, { compagnie: nomCompagnie(compagnie), tx: nombre(compte.net), temps: trajet(compte.delai) }),
    );
    if (ok) viderLot();
  }

  // --- Le panier de l'enseigne ouverte (D574) : un cargo pour tout le panier -----------------
  const panier = $derived(ui.panier !== null && etape >= TUTO.LIBRE ? ui.panier : null);
  const villePanier = $derived(
    jeu.catalogue!.metropole.ville.find((v) => v.id === panier?.ville) ?? jeu.catalogue!.metropole.ville[0],
  );
  /** Au cours du jour de la ville où l'on est (D582). */
  const comptePan = $derived(panier === null ? null : comptePanier(vue, jeu.catalogue!, panier.enseigne, villePanier.id));
  const autresPaniers = $derived(panier === null ? [] : enseignesAvecPanier().filter((e) => e !== panier.enseigne));
  // D748 : le panier de l'enseigne ne s'ouvre que s'il a des articles ; sinon, la liste de tes paniers.
  const voirPanier = $derived(panier !== null && (comptePan?.lignes.length ?? 0) > 0);

  // D1583 (Preda, 23/12 : « l'aide prend un tiers de l'écran au téléphone ») : la consigne qui attend un geste se replie sur sa
  // dernière phrase dès que le joueur fait glisser la page ; un appui dessus la rouvre, un nouveau message aussi.
  let consignePliee = $state(false);
  /** « Passer… » ouvre ses deux choix : passer les explications, ou toute la prise en main. */
  let passerOuvert = $state(false);
  /** Une fiche ou une offre ouverte dessous : le joueur fait le geste, la consigne lui laisse la place. */
  const auGeste = $derived(children !== undefined || article !== null || lotOuvert || voirPanier || mission !== null);
  $effect(() => {
    void replique?.code;
    consignePliee = auGeste;
    passerOuvert = false;
  });
  const peutPlier = $derived(
    compact && replique !== null && recul === 0 && choix === null && !aBouton(etape) && attente() !== 'silence' && attente() !== 'combat',
  );
  $effect(() => {
    if (!peutPlier || consignePliee) return;
    let [x, y] = [0, 0];
    const debut = (e: TouchEvent) => ([x, y] = [e.touches[0].clientX, e.touches[0].clientY]);
    const glisse = (e: TouchEvent) => {
      if (e.target instanceof Element && e.target.closest('.visio')) return;
      if (Math.hypot(e.touches[0].clientX - x, e.touches[0].clientY - y) > 24) consignePliee = true;
    };
    const options = { capture: true, passive: true };
    document.addEventListener('touchstart', debut, options);
    document.addEventListener('touchmove', glisse, options);
    return () => {
      document.removeEventListener('touchstart', debut, options);
      document.removeEventListener('touchmove', glisse, options);
    };
  });
  /** La dernière phrase d'une consigne : c'est elle qui dit le geste. */
  const geste = (texte: string) => texte.split(/(?<=[.!?…])\s+(?=[A-ZÀÉÈÊ])/).at(-1) ?? texte;
  /** Sur la page de la Métropole : tous les paniers, chacun avec son bouton « Commander » (D746, 25). */
  const villePaniers = $derived(ui.paniersVille !== null && etape >= TUTO.LIBRE ? ui.paniersVille : null);
  /** Sur la page d'une enseigne sans panier ici (D748) : la liste de tes paniers ; pas au Comptoir ni chez l'acheteur. */
  const enseigneIci = $derived(ui.enseigne !== null && etape >= TUTO.LIBRE ? ui.enseigne : null);
  const listeEnseigne = $derived(
    enseigneIci !== null &&
      !voirPanier &&
      !lotOuvert &&
      enseigneIci.id !== 'comptoir' &&
      !jeu.catalogue!.metropole.ville.some((v) => v.acheteur === enseigneIci.id)
      ? enseigneIci.ville
      : null,
  );
  const villeListe = $derived(villePaniers ?? listeEnseigne);
  const tousPaniers = $derived(
    villeListe === null
      ? []
      : enseignesAvecPanier().map((id) => ({ id, compte: comptePanier(vue, jeu.catalogue!, id, villeListe) })),
  );
  /** D748 (42) : les paniers commandés depuis la Métropole, montrés « envoyés » tant que leur cargo roule. */
  const envoyes = $derived(
    villePaniers === null
      ? []
      : Object.entries(envois).flatMap(([id, tx]) => {
          const c = vue.etat.commandes
            .filter((x) => x.achat && x.compagnie === id)
            .sort((p, q) => p.arrivee - q.arrivee)[0];
          return c && !tousPaniers.some((p) => p.id === id) ? [{ id, tx, reste: Math.max(0, c.arrivee - vue.maintenant) }] : [];
        }),
  );
  $effect(() => {
    for (const id of Object.keys(envois)) {
      if (!vue.etat.commandes.some((x) => x.achat && x.compagnie === id)) delete envois[id];
    }
  });
  /** Ce qui manque pour chaque panier : la sortie vers l'acheteur de la ville est juste dessous (D746, 41). */
  const manquesVille = $derived(
    tousPaniers
      .filter((p) => p.compte.total > vue.etat.tx)
      .map((p): [string, number] => [nomCompagnie(p.id), p.compte.total - vue.etat.tx]),
  );
  const villeObjet = $derived(
    jeu.catalogue!.metropole.ville.find((v) => v.id === villeListe) ?? jeu.catalogue!.metropole.ville[0],
  );
  /** « 2 articles », ou le contenu d'un panier d'un seul article. */
  function detailPanier(lignes: { objet: string; quantite: number }[]): string {
    return lignes.length > 1 ? remplir(tv5.visio.articles_n, { n: lignes.length }) : contenuCargo(lignes, true);
  }
  /** Commander un panier depuis la liste de la Métropole (D746, 25). */
  async function commanderDepuisVille(id: string) {
    if (villePaniers === null) return;
    const vp = villePaniers;
    const c = comptePanier(vue, jeu.catalogue!, id, vp);
    if (c.lignes.length === 0) return;
    const delaiVille = jeu.catalogue!.metropole.ville.find((v) => v.id === vp)?.delai_s ?? 0;
    const ok = await agir(
      {
        type: 'commander_panier',
        compagnie: id,
        articles: c.lignes.map(({ objet, quantite }) => ({ objet, quantite })),
        ville: vp,
      },
      remplir(tv.commande_faite, { compagnie: nomCompagnie(id), temps: trajet(delaiVille) }),
    );
    if (ok) {
      envois[id] = c.total;
      viderPanier(id);
    }
  }
  /** Un panier occupe un Quai le temps du trajet (D530, D574). */
  const quaisPris = $derived(
    vue.etat.commandes.length >= jeu.catalogue!.metropole.regles.quais_base + (vue.etat.batiments.quai?.niveau ?? 0),
  );
  async function commanderPanier() {
    if (panier === null || comptePan === null || comptePan.lignes.length === 0) return;
    const enseigne = panier.enseigne;
    const ok = await agir(
      {
        type: 'commander_panier',
        compagnie: enseigne,
        articles: comptePan.lignes.map(({ objet, quantite }) => ({ objet, quantite })),
        ville: villePanier.id,
      },
      remplir(tv.commande_faite, { compagnie: nomCompagnie(enseigne), temps: trajet(villePanier.delai_s) }) + suiteCombustible(vue, comptePan.lignes),
    );
    if (ok) viderPanier(enseigne);
  }
  // D964 : une flotte arrêtée dans la ville du panier l'emporte dans sa soute, sans livraison (D544) ; le panier n'est
  // plus livré d'office à la base.
  const flottePanier = $derived(
    panier === null ? null : (flottesFormees(vue).find((f) => villeDeFlotte(f.flotte) === villePanier.id) ?? null),
  );
  const poidsPanier = $derived(
    comptePan === null ? 0 : comptePan.lignes.reduce((s, l) => s + l.quantite * (fiche(l.objet)?.poids_kg ?? 1), 0),
  );
  const libresPanier = $derived(flottePanier === null ? 0 : souteMax(flottePanier.flotte) - soute(flottePanier.flotte));
  const coutEmporter = $derived(comptePan === null ? 0 : comptePan.total - comptePan.livraison);
  async function emporterPanier() {
    if (panier === null || comptePan === null || flottePanier === null || comptePan.lignes.length === 0) return;
    const enseigne = panier.enseigne;
    const numero = flottePanier.numero;
    const ok = await agir(
      {
        type: 'lot',
        actions: comptePan.lignes.map(({ objet, quantite }) => ({ type: 'acheter_sur_place' as const, flotte: numero, objet, quantite })),
      },
      remplir(tv.panier_emporte, { nom: nomFlotte(vue, numero) }),
    );
    if (!ok) return;
    // D1432 : « Le même panier » retient aussi ce qu’une flotte emporte.
    noterPanier(enseigne, vue.maintenant);
    viderPanier(enseigne);
  }
  /** Le bandeau de l'enseigne sur l'écran du visiophone : elle « appelle » avec son offre. */
  const bandeau = $derived(
    article !== null || ui.appel !== null
      ? null
      : lotOuvert && lot.compagnie !== null
        ? {
            compagnie: lot.compagnie,
            titre: remplir(tv.ton_lot_pour, { compagnie: nomCompagnie(lot.compagnie) }),
            sous: lot.objets.length === 1 ? tv.lot_un : remplir(tv.lot_n, { n: lot.objets.length }),
          }
        : voirPanier && panier !== null
          ? {
              compagnie: panier.enseigne,
              titre: remplir(tv5.visio.ton_panier_chez, { nom: nomCompagnie(panier.enseigne) }),
              sous:
                (comptePan?.lignes.length ?? 0) === 1
                  ? tv.panier_un
                  : remplir(tv.panier_n, { n: comptePan?.lignes.length ?? 0 }),
            }
          : null,
  );

  // « Passer la prise en main » saute tout le chapitre : on demande confirmation (D532).
  let passerSur = $state(false);
  $effect(() => {
    void replique?.code;
    passerSur = false;
  });
  function passer() {
    if (!passerSur) {
      passerSur = true;
      // Sans second clic, la demande s'annule d'elle-même.
      setTimeout(() => (passerSur = false), 5000);
      return;
    }
    passerSur = false;
    void agir({ type: 'passer_tutoriel' }, t.passe);
  }

  async function transferer() {
    if (await agir({ type: 'transferer_ia' })) selectionner(null);
  }
  async function vendre() {
    if (article === null) return;
    // Pas de message de réussite : la commande s'inscrit d'elle-même dans le Canal Radio.
    const ok = await agir({ type: 'vendre', objet: article.objet, quantite, compagnie: article.compagnie });
    if (ok) ui.offre = null;
  }
  function nomCompagnie(id: string): string {
    return compagnies[id]?.nom ?? id;
  }
  /** Ce qui appelle (D550) : la fiche ouverte, ou l'objet d'une offre de rachat. Son illustration
   * prend l'écran, comme une communication entrante. */
  const appelant = $derived(
    ui.appel ??
      (article
        ? {
            cle: 'offre:' + article.objet,
            photo: photoObjet(article.objet),
            trace: dessinObjet(article.objet, fiche(article.objet)?.categorie ?? '').trace,
            couleur: dessinObjet(article.objet, fiche(article.objet)?.categorie ?? '').couleur,
            nom: nomObjet(article.objet),
            sous: nomCompagnie(article.compagnie),
          }
        : null),
  );
  const seulBut = $derived(
    compact && replique === null && appelant === null && but !== null && !hexatag && article === null && mission === null && !lotOuvert && !voirPanier && !children,
  );
</script>

{#snippet visage(r: Replique)}
  {#key r.code}
    {#if r.voix === 'ia'}
      <div class="visage glitch ia">
        <span class="coeur"><Icone trace={SIGNES.hexagone} taille={compact ? 18 : 44} /></span>
      </div>
    {:else}
      {@const enseigne = r.voix === 'fixer' ? ANONYME : enseigneDe(r.voix === 'pilote' ? 'cashcaillou' : r.voix)}
      <div class="visage glitch societe" style:--fond={enseigne.fond} style:--encre={enseigne.encre}>
        <span class="logo">{enseigne.sigle}</span>
      </div>
    {/if}
  {/key}
{/snippet}

{#snippet passerTout()}
  <button class="passer" class:sur={passerSur} disabled={jeu.occupe} onclick={passer}>
    {passerSur ? t.passer_sur : t.passer}
  </button>
{/snippet}

{#if !compact || replique || but || hexatag || article || lotOuvert || voirPanier || mission || children || cargos.length > 0 || lesConseils.length > 0 || neufs.length > 0}
  <section
    class="visio"
    class:compact
    class:devant={ui.radio && etape === TUTO.FERMER_RADIO}
    class:large={hexatag || article !== null || lotOuvert || voirPanier || mission !== null || children !== undefined}
    class:appel={replique !== null || appelant !== null || bandeau !== null}
    class:replie={seulBut && replie}
    aria-label={t.titre}
  >
    {#if !compact}
      <header>
        <span class="lab">{t.titre}</span>
        {#if replier}
          <button class="replier" onclick={replier} title={textes.jeu.colonne.replier}>
            {textes.jeu.colonne.court}<Icone trace={SIGNES.droite} taille={12} />
          </button>
        {:else}
          <span class="etat" class:actif={replique !== null || appelant !== null || bandeau !== null}>{replique || appelant || bandeau ? t.en_ligne : t.veille}</span>
        {/if}
      </header>
    {/if}

    {#if avancee}
      <div class="avancee" title={remplir(t.chapitre, { n: avancee.numero, total: avancee.parts.length })}>
        {#if !compact}<p><b>{avancee.numero}/{avancee.parts.length}</b> {avancee.titre}</p>{/if}
        <span class="parts">
          {#each avancee.parts as part, i (i)}
            <span class:en-cours={i + 1 === avancee.numero}><i style:width="{part * 100}%"></i></span>
          {/each}
        </span>
      </div>
    {/if}

    <!-- D1432 : au téléphone, sans personne à l'écran, il ne prend pas de place. -->
    {#if !compact || replique || but || hexatag || appelant || bandeau || article || mission}
    <div class="rangee">
      <!-- D1583 : au téléphone, celui qui parle signe sous son texte : la réplique prend toute la largeur. -->
      {#if !(compact && replique)}
      <div class="ecran" class:compacte={bandeau !== null && etape >= TUTO.LIBRE && replique === null && !hexatag}>
        {#if replique}
          {@render visage(replique)}
          <span class="parasites" aria-hidden="true"></span>
          <p class="qui">
            <strong>{voix[replique.voix].nom}</strong>
            {#if voix[replique.voix].role}<span>{voix[replique.voix].role}</span>{/if}
          </p>
        {:else if hexatag}
          <div class="visage ia"><Icone trace={SIGNES.hexagone} taille={compact ? 22 : 44} /></div>
          <p class="qui">
            <strong>{t.hexatag.nom}</strong>
            <span>{t.hexatag.role}</span>
          </p>
        {:else if bandeau && etape >= TUTO.LIBRE}
          <!-- D746 (24) : l'en-tête du panier ou du lot, compact, aux couleurs de la marque. -->
          <div class="tete-marque" style={varsMarque(bandeau.compagnie)}>
            <span class="signe" class:rond={signeRond(bandeau.compagnie)} data-ens={bandeau.compagnie}>
              <Icone trace={SIGNES_ENSEIGNES[bandeau.compagnie] ?? ''} taille={22} />
            </span>
            <span class="qui-marque">
              <b>{bandeau.titre}</b>
              <span>{bandeau.sous}</span>
            </span>
          </div>
        {:else if bandeau}
          {@const e = enseigneDe(bandeau.compagnie)}
          {#key bandeau.compagnie}
            <div class="enseigne glitch" style:--fond={e.fond} style:--encre={e.encre}>
              <span class="nom">{nomCompagnie(bandeau.compagnie)}</span>
            </div>
          {/key}
          <span class="parasites" aria-hidden="true"></span>
          <p class="qui">
            <strong>{remplir(tv.offre_de, { de: deMarque(nomCompagnie(bandeau.compagnie)) })}</strong>
            <span>{bandeau.sous}</span>
          </p>
        {:else if appelant}
          <!-- L'item ou le bouton cliqué « appelle » : son illustration prend l'écran (D550). -->
          {#key appelant.cle}
            <div class="appelant glitch">
              {#if appelant.photo}
                <img class="illustration" src={appelant.photo} alt="" />
              {:else}
                <span class="dessin" style:--teinte={appelant.couleur ?? '#43d1ff'}>
                  <Icone trace={appelant.trace} couleur={appelant.couleur} taille={compact ? 30 : 64} />
                </span>
              {/if}
            </div>
          {/key}
          <span class="parasites" aria-hidden="true"></span>
          <p class="qui">
            <strong>{appelant.nom}</strong>
            <span>{appelant.sous}</span>
          </p>
        {:else if enseigneIci?.id === 'comptoir'}
          <!-- D748 (48) : au Comptoir, l'annonce se prépare ici. -->
          <img class="illustration" src={IMAGES_ENSEIGNES.comptoir} alt="" />
          <p class="qui ville-qui">
            <strong>{tv5.visio.comptoir}</strong>
            <span>{tv5.visio.mettre_en_vente}</span>
          </p>
        {:else if villeListe !== null}
          <img class="illustration" src={IMAGES.metropole} alt="" />
          <p class="qui ville-qui">
            <strong>{nomVille(villeListe)}</strong>
            <span>{tv5.visio.metropole}</span>
          </p>
        {:else}
          <img src={IMAGES.base} alt="" />
          <p class="qui">
            <strong>{jeu.nom}</strong>
            <span>{t.plan}</span>
          </p>
        {/if}
      </div>
      {/if}

      {#if replique && peutPlier && consignePliee}
        <button class="consigne" aria-expanded="false" title={t.consigne_deplier} onclick={() => (consignePliee = false)}>
          <span>{geste(replique.texte)}</span>
          <span class="chevron" aria-hidden="true">▴</span>
        </button>
      {:else if replique}
        <div class="parole" aria-live="polite">
          {#key replique.code}<p class="glitch-texte"
            ><!-- D1345 : le numéro de la réplique ne sert qu'aux retouches de Preda (comptes admin). -->{#if session.moi?.admin}<span
                class="code">{replique.code}</span
              >{/if}{#each morceauxAvecBatiments(replique.texte) as m, i (i)}{#if m.batiment}<span class="nom-bat"
                  ><Icone trace={BATIMENTS[m.batiment].trace} couleur={BATIMENTS[m.batiment].couleur} taille={13} />{m.texte}</span
                >{:else}{m.texte}{/if}{/each}</p>{/key}
          <div class="suite">
              {#if recul < visio.passees.length}
                <button class="relire" aria-label={t.relire} title={t.relire} onclick={() => (recul += 1)}>
                  <Icone trace={SIGNES.gauche} taille={16} />
                </button>
              {/if}
              {#if recul > 0}
                <button class="btn sm" onclick={() => (recul = 0)}>{t.revenir}</button>
              {:else if choix}
                <!-- D1365 : le joueur choisit ; chaque réponse dit ce qu'elle rapporte. -->
                <div class="choix">
                  {#each choix.option as o (o.id)}
                    {@const mots = motsChoix[choix.id][o.id]}
                    <button class="reponse" disabled={jeu.occupe} onclick={() => void choisir(choix.id, o.id)}>
                      <strong>{mots.nom}</strong>
                      {#if gain(o)}<b class="gain">{gain(o)}</b>{/if}
                      <span>{remplir(mots.effet, { degats: nombre(o.degats_pct) })}</span>
                    </button>
                  {/each}
                </div>
              {:else if attente() === 'silence'}
                <!-- D1360 : l’alerte du chapitre 4. -->
                <button class="btn plein clignote" disabled={alerte.noir} onclick={couperCourant}>{t.couper_courant}</button>
              {:else if aBouton(etape)}
                <button class="btn sm clignote" onclick={repliqueSuivante}>
                  {reste > 0 ? t.suite : t.compris}
                  {#if visio.total > 1}
                    <!-- D1478 : des points de progression, au lieu d'un chiffre sans explication (H15). -->
                    {@const rang = Math.max(1, visio.total - reste)}
                    <span class="points" role="img" aria-label={remplir(t.message_sur, { n: rang, total: visio.total })}>
                      {#each { length: visio.total } as _, i (i)}<i class:lu={i < rang}></i>{/each}
                    </span>
                  {/if}
                </button>
              {/if}
              {#if peutPlier}
                <button class="relire" aria-expanded="true" aria-label={t.consigne_plier} title={t.consigne_plier} onclick={() => (consignePliee = true)}>
                  <span aria-hidden="true">▾</span>
                </button>
              {/if}
          </div>
          {#if compact}
            <div class="signe">
              {@render visage(replique)}
              <div>
                <strong>{voix[replique.voix].nom}</strong>
                {#if recul === 0 && etape < TUTO.LIBRE && !passerOuvert && !passerSur}
                  {#if explicationsAPasser()}
                    <button class="passer" aria-expanded="false" onclick={() => (passerOuvert = true)}>{t.passer_court}</button>
                  {:else}
                    {@render passerTout()}
                  {/if}
                {/if}
              </div>
            </div>
          {/if}
          {#if recul === 0 && etape < TUTO.LIBRE && (!compact || passerOuvert || passerSur)}
            <!-- D1345 : on peut toujours sauter les explications, ou toute la prise en main (avec confirmation). -->
            <div class="liens">
              {#if explicationsAPasser()}
                <button class="passer" onclick={passerExplications}>{t.passer_explications}</button>
              {/if}
              {@render passerTout()}
            </div>
          {/if}
        </div>
      {:else if appelant && compact}
        <!-- Téléphone : l'écran est petit, le nom de ce qui appelle s'écrit à côté (D550). -->
        <div class="parole appel-nom">
          <strong>{appelant.nom}</strong>
          <span>{appelant.sous}</span>
        </div>
      {:else if but && !hexatag && article === null && !lotOuvert && !voirPanier && mission === null}
        <div class="but">
          {#if compact}
            <button class="plier" aria-expanded={!replie} title={replie ? t.objectif_deplier : t.objectif_plier} onclick={plier}>
              <span class="lab">{t.objectif}</span>
              {#if replie}<span class="resume">{but}</span>{/if}
              <span class="chevron" aria-hidden="true">{replie ? '▴' : '▾'}</span>
            </button>
          {:else}
            <p class="lab">{t.objectif}</p>
          {/if}
          {#if !(compact && replie)}
          <p class="texte">{#each morceauxAvecBatiments(but) as m, i (i)}{#if m.batiment}<span class="nom-bat"><Icone trace={BATIMENTS[m.batiment].trace} couleur={BATIMENTS[m.batiment].couleur} taille={13} />{m.texte}</span>{:else}{m.texte}{/if}{/each}</p>
          <button class="passer" disabled={jeu.occupe} onclick={() => void agir({ type: 'passer_tutoriel' }, t.passe)}>
            {t.passer}
          </button>
          {/if}
        </div>
      {/if}
    </div>
    {/if}

    {#if hexatag}
      <div class="panneau">
        <p class="texte">{t.hexatag.texte}</p>
        <button class="btn plein" class:clignote={pret()} disabled={jeu.occupe} onclick={transferer}>
          {t.hexatag.transferer}
        </button>
      </div>
    {:else if article}
      <div class="panneau">
        <p class="lab">{remplir(t.offre.titre, { de: deMarque(nomCompagnie(article.compagnie)) })}</p>
        <p class="objet">{nomObjet(article.objet)}</p>
        <div class="quantite">
          <span class="lab">{t.offre.quantite}</span>
          {#if verrou}
            <b>{nombre(quantite)}</b>
          {:else}
            <button aria-label={t.offre.moins} disabled={quantite <= pas} onclick={() => (saisie = quantite - pas)}>
              <Icone trace={SIGNES.moins} taille={14} />
            </button>
            <input
              type="number"
              inputmode="numeric"
              min="1"
              max={stock}
              aria-label={t.offre.quantite}
              value={quantite === 0 ? '' : quantite}
              oninput={(e) => (saisie = Number.isNaN(e.currentTarget.valueAsNumber) ? 0 : e.currentTarget.valueAsNumber)}
            />
            <button aria-label={t.offre.plus} disabled={quantite >= stock} onclick={() => (saisie = quantite + pas)}>
              <Icone trace={SIGNES.plus} taille={14} />
            </button>
            <button class="tout" onclick={() => (saisie = stock)}>{t.offre.tout}</button>
          {/if}
        </div>
        {#if verrou}<p class="petit">{t.offre.verrou}</p>{/if}
        <dl class="compte">
          <div>
            <dt>
              {remplir(t.offre.cours, {
                taux: prixFormat.format(rachatDuJour(vue, jeu.catalogue!, article.objet, article.compagnie) ?? 0),
                unite: fiche(article.objet)?.vrac ? t.offre.unite_kg : t.offre.unite_piece,
              })}
            </dt>
            <dd>{nombre(brut)} {monnaie.sigle}</dd>
          </div>
          <div class="moins">
            <dt>{remplir(t.offre.taxe, { pct: regles.taxe_pct })}</dt>
            <dd>− {nombre(taxe)} {monnaie.sigle}</dd>
          </div>
          <div class="moins">
            <dt>{contrat ? t.offre.course_contrat : t.offre.course}</dt>
            <dd>− {nombre(course)} {monnaie.sigle}</dd>
          </div>
          <div class="total">
            <dt>{t.offre.net}</dt>
            <dd>{nombre(net)} {monnaie.sigle}</dd>
          </div>
        </dl>
        <!-- Pendant la prise en main, le cargo arrive quand l'IA le dit : pas de délai à annoncer. -->
        <p class="petit">{verrou ? t.offre.delai_tuto : remplir(t.offre.delai, { temps: rebours(delai) })}</p>
        <div class="boutons">
          <button class="btn ghost sm" onclick={() => (ui.offre = null)}>{t.offre.fermer}</button>
          <button
            class="btn plein"
            class:clignote={(etape === TUTO.VENDRE_MINERAI || etape === TUTO.REVENDRE) && pret()}
            disabled={jeu.occupe || quantite < 1}
            onclick={vendre}
          >
            {t.offre.vendre}
          </button>
        </div>
      </div>
    {:else if lotOuvert && compte !== null && lot.compagnie !== null}
      <div class="panneau">
        <p class="lab">{remplir(tv.lot_pour, { compagnie: nomCompagnie(lot.compagnie) })}</p>
        <p class="petit contenu">{contenuCargo(compte.articles, true)}</p>
        <dl class="compte">
          <div>
            <dt>{tv.cours}</dt>
            <dd>{nombre(compte.brut)} {monnaie.sigle}</dd>
          </div>
          <div class="moins">
            <dt>{remplir(tv.taxe, { pct: regles.taxe_pct })}</dt>
            <dd>− {nombre(compte.taxe)} {monnaie.sigle}</dd>
          </div>
          <div class="moins">
            <dt>{compte.contrat ? tv.course_contrat : tv.course}</dt>
            <dd>− {nombre(compte.course)} {monnaie.sigle}</dd>
          </div>
          <div class="total">
            <dt>{estimation ? tv.net_estime : tv.net}</dt>
            <dd>{estimation ? '≈ ' : ''}{nombre(compte.net)} {monnaie.sigle}</dd>
          </div>
        </dl>
        <p class="petit">
          {estimation ? tv.delai_estime : remplir(tv.delai, { temps: trajet(compte.delai), tx: nombre(vue.etat.tx + compte.net) })}
        </p>
        <div class="boutons">
          <button class="btn ghost sm" onclick={viderLot}>{tv.vider_lot}</button>
          <!-- D1350 : à la vente que l’IA demande, le bouton clignote comme tout ce qu’elle désigne. -->
          <button
            class="btn plein"
            class:clignote={(etape === TUTO.VENDRE_MINERAI || etape === TUTO.REVENDRE) && pret() && compte.articles.length > 0}
            disabled={jeu.occupe || compte.articles.length === 0}
            onclick={vendreLot}
          >
            {estimation ? tv.vendre : remplir(tv5.visio.vendre_lot, { tx: nombre(compte.net) })}
          </button>
        </div>
      </div>
    {:else if mission}
      <div class="panneau">
        <p class="lab">{remplir(a.titre, { n: mission.niveau })}</p>
        <p class="objet">{annonces[mission.id].titre}</p>
        <p class="petit">{annonces[mission.id].texte}</p>
        <dl class="compte">
          <div>
            <dt>{a.retrait}</dt>
            <dd>{nomPoint(mission.retrait)}</dd>
          </div>
          <div>
            <dt>{a.livraison}</dt>
            <dd>{nomPoint(mission.livraison)}</dd>
          </div>
          {#if mission.poids_kg > 0}
            <div>
              <dt>{a.poids}</dt>
              <dd>{nombre(mission.poids_kg)} kg</dd>
            </div>
          {/if}
          {#if mission.charbon_kg > 0}
            <div>
              <dt>{a.charbon}</dt>
              <dd>{remplir(a.charbon_kg, { n: nombre(mission.charbon_kg) })}</dd>
            </div>
          {/if}
          <!-- D1588 : la quête de la toxine ne paie rien. -->
          {#if mission.prime_tx > 0}
            <div class="total">
              <dt>{a.prime}</dt>
              <dd>{nombre(mission.prime_tx)} {monnaie.sigle}</dd>
            </div>
          {/if}
        </dl>
        {#if !verrou}
          <div class="boutons">
            <button class="btn ghost sm" onclick={() => (ui.mission = null)}>{a.fermer}</button>
            {#if vue.etat.missions_faites.includes(mission.id)}
              <span class="petit">{a.faite}</span>
            {:else if mission.niveau > jeu.catalogue!.missions.niveau_jouable}
              <span class="petit">{a.bientot_aide}</span>
            {:else if vue.etat.mission === mission.id}
              <button class="btn plein" onclick={voirMission}>{a.carte}</button>
            {:else}
              <button class="btn plein" disabled={jeu.occupe} onclick={() => void marquerMission(mission.id)}>
                {a.marquer}
              </button>
            {/if}
          </div>
        {/if}
      </div>
    {:else if voirPanier && panier !== null && comptePan !== null}
      <div class="panneau panier">
        <ul class="lignes">
          {#each comptePan.lignes as l (l.objet)}
            {@const photo = illustrationVitrine(l.objet)}
            {@const pas = pasPanier(l.objet)}
            <li>
              <span class="vignette">
                {#if photo}<img src={photo} alt="" />{:else}<Icone trace={dessinObjet(l.objet, fiche(l.objet)?.categorie ?? '').trace} taille={20} />{/if}
              </span>
              <span class="nom">{nomObjet(l.objet)}</span>
              <span class="prix">{nombre(l.prix)} {monnaie.sigle}</span>
              <!-- D748 (F58) : « − » à 1 retire l'article ; pas de bouton « Retirer » en double. -->
              <span class="pas">
                <button aria-label={tv.moins} onclick={() => reglerPanier(panier.enseigne, l.objet, l.quantite - pas)}>
                  <Icone trace={SIGNES.moins} taille={12} />
                </button>
                <QuantitePanier enseigne={panier.enseigne} objet={l.objet} quantite={l.quantite} />
                <button aria-label={tv.plus} onclick={() => reglerPanier(panier.enseigne, l.objet, l.quantite + pas)}>
                  <Icone trace={SIGNES.plus} taille={12} />
                </button>
              </span>
            </li>
          {/each}
        </ul>
        <dl class="compte">
          {#if comptePan.taxe > 0}
            <div>
              <dt>{remplir(tv.taxe_combustible, { pct: jeu.catalogue!.metropole.regles.taxe_combustible_pct })}</dt>
              <dd>{nombre(comptePan.taxe)} {monnaie.sigle}</dd>
            </div>
          {/if}
          {#if comptePan.livraison > 0}
            <div>
              <dt>{tv.livraison}</dt>
              <dd>{nombre(comptePan.livraison)} {monnaie.sigle}</dd>
            </div>
          {/if}
          <div class="total">
            <dt>{tv.total}</dt>
            <dd>{nombre(comptePan.total)} {monnaie.sigle}</dd>
          </div>
          <!-- D746 (25) : le solde à côté du total. -->
          <div class="solde">
            <dt>{tv5.visio.ton_solde}</dt>
            <dd>{nombre(vue.etat.tx)} {monnaie.sigle}</dd>
          </div>
        </dl>
        {#if quaisPris}<p class="petit"><span class="manque">{textes.jeu.metropole.quais_occupes}</span></p>{/if}
        {#if comptePan.total > vue.etat.tx}
          <button class="btn plein bloque" disabled>
            {remplir(tv5.manque, { tx: nombre(comptePan.total - vue.etat.tx) })}
          </button>
          <VersSellr {vue} ville={villePanier} manques={[['', comptePan.total - vue.etat.tx]]} />
        {:else}
          {#if flottePanier !== null}
            <!-- D964 : la flotte à quai emporte le panier ; la livraison à la base reste possible dessous. -->
            <button
              class="btn plein"
              disabled={jeu.occupe || coutEmporter > vue.etat.tx || poidsPanier > libresPanier + 1e-6}
              onclick={() => void emporterPanier()}
            >
              {remplir(tv.panier_emporter, { nom: nomFlotte(vue, flottePanier.numero), tx: nombre(coutEmporter) })}
            </button>
            {#if poidsPanier > libresPanier + 1e-6}
              <p class="petit"><span class="manque">{remplir(tv.panier_soute, { kg: nombre(Math.ceil(poidsPanier)), libres: nombre(Math.max(0, Math.floor(libresPanier))) })}</span></p>
            {/if}
          {/if}
          <button class={flottePanier === null ? 'btn plein' : 'btn'} disabled={jeu.occupe || quaisPris} onclick={commanderPanier}>
            {remplir(flottePanier === null ? tv.commander : tv.commander_base, { tx: nombre(comptePan.total) })}
          </button>
        {/if}
        {#if autresPaniers.length > 0}
          <p class="lab">{tv.autres}</p>
          <ul class="autres">
            {#each autresPaniers as id (id)}
              {@const c = comptePanier(vue, jeu.catalogue!, id, villePanier.id)}
              <li>
                <Lien vers={cheminCompagnie(id, panier.ville)} classe="autre">
                  <span class="signe-marque" class:rond={signeRond(id)} data-ens={id} style={varsMarque(id)}>
                    <Icone trace={SIGNES_ENSEIGNES[id] ?? ''} taille={14} />
                  </span>
                  <span class="quoi">
                    <b>{nomCompagnie(id)}</b>
                    <span>{detailPanier(c.lignes)}</span>
                  </span>
                  <span class="prix">{nombre(c.total)} {monnaie.sigle}</span>
                  <Icone trace={SIGNES.droite} taille={12} />
                </Lien>
              </li>
            {/each}
          </ul>
        {/if}
      </div>
    {:else if villeListe !== null && (tousPaniers.length > 0 || envoyes.length > 0)}
      <div class="panneau panier">
        <p class="lab">{remplir(tv.tes_paniers, { n: tousPaniers.length })}</p>
        <ul class="autres">
          {#each envoyes as p (p.id)}
            <!-- D748 (42) : la commande est partie ; elle ne s'annule plus. -->
            <li class="envoye">
              <span class="en-route">
                <Icone trace={PICTOS.camion} taille={20} couleur="#6fe39a" />
                <span>
                  <b>{remplir(tv5.visio.envoyee, { nom: nomCompagnie(p.id), tx: nombre(p.tx) })}</b>
                  <small>{tv5.visio.payee} <b class="decompte">{rebours(p.reste)}</b>.</small>
                </span>
              </span>
            </li>
          {/each}
          {#each tousPaniers as p (p.id)}
            <li class:ligne-panier={villePaniers !== null}>
              <Lien vers={cheminCompagnie(p.id, villeListe)} classe="autre">
                <span class="signe-marque" class:rond={signeRond(p.id)} data-ens={p.id} style={varsMarque(p.id)}>
                  <Icone trace={SIGNES_ENSEIGNES[p.id] ?? ''} taille={14} />
                </span>
                <span class="quoi">
                  <b>{nomCompagnie(p.id)}</b>
                  <span>{detailPanier(p.compte.lignes)}</span>
                </span>
                <span class="prix">{nombre(p.compte.total)} {monnaie.sigle}</span>
                <Icone trace={SIGNES.droite} taille={12} />
              </Lien>
              {#if villePaniers !== null}
                {#if p.compte.total > vue.etat.tx}
                  <button class="commander" disabled>{remplir(tv5.manque, { tx: nombre(p.compte.total - vue.etat.tx) })}</button>
                {:else}
                  <button class="commander" disabled={jeu.occupe || quaisPris} onclick={() => void commanderDepuisVille(p.id)}>
                    {remplir(tv.commander, { tx: nombre(p.compte.total) })}
                  </button>
                {/if}
              {/if}
            </li>
          {/each}
        </ul>
        {#if villePaniers !== null && manquesVille.length > 0}
          <VersSellr {vue} ville={villeObjet} manques={manquesVille} />
        {/if}
        {#if tousPaniers.length > 0}
          <dl class="compte">
            <div class="total">
              <dt>{tousPaniers.length > 1 ? remplir(tv.les_paniers, { n: tousPaniers.length }) : tv.le_panier}</dt>
              <dd>{nombre(tousPaniers.reduce((somme, p) => somme + p.compte.total, 0))} {monnaie.sigle}</dd>
            </div>
          </dl>
        {/if}
        {#if listeEnseigne !== null && villePaniers === null}
          <Lien vers={cheminVille(listeEnseigne)} classe="depuis">
            {remplir(tv5.visio.commander_depuis, { ville: nomVille(listeEnseigne) })}
            <Icone trace={SIGNES.droite} taille={12} />
          </Lien>
        {/if}
      </div>
    {:else if children}
      <div class="dedans">{@render children()}</div>
    {/if}

    {#if neufs.length > 0 && replique === null}
      {#if compact}
        <!-- D1448 : au téléphone, une ligne : le dernier rapport, ou l'historique s'il y en a plusieurs. -->
        <Lien vers={neufs.length === 1 ? cheminRapport(neufs[0].instant) : CHEMIN_HISTORIQUE} classe="a-lire">
          <span class="lab">{neufs.length === 1 ? textes.jeu.cadre.rapport_un : remplir(textes.jeu.cadre.rapports_n, { n: neufs.length })}</span>
          <span aria-hidden="true">›</span>
        </Lien>
      {:else}
        <Rapports {vue} />
      {/if}
    {/if}

    {#if lesConseils.length > 0 && replique === null}
      <div class="conseils" aria-label={tc.titre}>
        {#if compact}
          <button class="plier" aria-expanded={conseilsOuverts} onclick={() => (conseilsOuverts = !conseilsOuverts)}>
            <span class="lab">{lesConseils.length === 1 ? textes.jeu.cadre.conseil_un : remplir(textes.jeu.cadre.conseils_n, { n: lesConseils.length })}</span>
            {#if !conseilsOuverts}<span class="resume">{lesConseils[0].texte}</span>{/if}
            <span class="chevron" aria-hidden="true">{conseilsOuverts ? '▾' : '▴'}</span>
          </button>
        {:else}
          <p class="lab">{tc.titre}</p>
        {/if}
        {#if !compact || conseilsOuverts}
        <ul>
          {#each lesConseils as c (c.id)}
            <li class:grave={c.grave}>
              <p>{c.texte}</p>
              <span class="solutions">
                {#each c.solutions as s (s.libelle)}
                  {#if s.action}
                    <button class="btn sm" disabled={jeu.occupe || (s.prix ?? 0) > vue.etat.tx} onclick={() => void agir(s.action!, s.reussite)}>
                      {s.libelle}
                    </button>
                  {:else if s.lieu && s.vers}
                    <button
                      class="btn sm"
                      onclick={() => {
                        aller(s.vers!);
                        // Changer de page ferme la fiche ouverte (Jeu.svelte) : on l'ouvre juste après.
                        void tick().then(() => (ui.ouvrirLieu = s.lieu!));
                      }}
                    >
                      {s.libelle}
                    </button>
                  {:else if s.vers}
                    <Lien vers={s.vers} classe="btn sm ghost">{s.libelle}</Lien>
                  {/if}
                {/each}
                <button class="btn sm ghost" title={tc.compris_aide} onclick={() => taireConseil(c.id)}>{tc.compris}</button>
              </span>
              {#each c.solutions.filter((s) => s.prix) as s (s.libelle)}<small class="apres">{remplir(textes.jeu.cadre.solde_apres, { tx: nombre(vue.etat.tx - (s.prix ?? 0)) })}</small>{/each}
            </li>
          {/each}
        </ul>
        {/if}
      </div>
    {/if}

    {#if cargos.length > 0}
      <!-- Les cargos en route, avec leur décompte : les notifications du visiophone. -->
      <ul class="cargos" aria-label={t.cargos}>
        {#each cargos as c (c.depart + c.objet)}
          {@const enseigne = enseigneDe(c.compagnie)}
          <li class:encadre={montre('cargos')}>
            <span class="pastille-se" style:background={enseigne.fond} style:color={enseigne.encre}>{enseigne.sigle}</span>
            {#if c.compagnie === 'repair'}
              <span class="quoi">{t.cargo_repair}</span>
            {:else}
              <span class="quoi">
                {remplir(t.cargo, {
                  compagnie: nomCompagnie(c.compagnie),
                  objet: c.lignes.length > 1 ? remplir(c.achat ? tv.cargo_panier : tv.cargo_lot, { n: c.lignes.length }) : nomObjet(c.objet),
                })}
              </span>
            {/if}
            <span class="temps">{c.scripte ? t.en_cours : rebours(Math.max(0, c.arrivee - vue.maintenant))}</span>
          </li>
        {/each}
      </ul>
    {/if}
  </section>
{/if}

<style>
  .conseils {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 10px 12px;
    border-top: 1px solid rgba(120, 190, 255, 0.14);
  }
  .conseils ul {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .conseils li {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 7px 9px;
    background: rgba(0, 0, 0, 0.25);
    border-left: 2px solid #ffb547;
    font-size: 12px;
    color: #e8f3ff;
  }
  .conseils li.grave {
    border-left-color: #ff6b6b;
  }
  .conseils :global(.btn) {
    max-width: 100%;
    white-space: normal;
  }
  .conseils .apres {
    display: block;
    font: 11px var(--mono);
    opacity: 0.75;
  }
  .visio :global(.a-lire) {
    display: flex;
    align-items: center;
    justify-content: space-between;
    min-height: 44px;
    padding: 0 14px;
    border-top: 1px solid rgba(120, 190, 255, 0.14);
    color: #43d1ff;
    text-decoration: none;
  }
  .visio :global(.a-lire .lab) {
    color: #43d1ff;
  }
  .compact .conseils {
    padding: 0;
    border-top: 0;
  }
  .compact .conseils > .plier {
    min-height: 44px;
    padding: 0 12px;
  }
  .compact .conseils > ul {
    max-height: 40vh;
    overflow-y: auto;
    padding: 0 10px 10px;
  }
  .compact .conseils :global(.btn) {
    min-height: 44px;
  }
  .conseils .solutions {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .visio {
    flex: none;
    display: flex;
    flex-direction: column;
    background: rgba(4, 10, 22, 0.82);
    border: 1px solid rgba(120, 190, 255, 0.16);
    backdrop-filter: blur(12px);
  }
  .visio.appel {
    border-color: rgba(67, 209, 255, 0.55);
    box-shadow: 0 0 22px rgba(67, 209, 255, 0.14);
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 8px 12px;
    border-bottom: 1px solid rgba(120, 190, 255, 0.12);
  }
  .replier {
    display: flex;
    align-items: center;
    gap: 3px;
    margin: -3px -6px -3px 0;
    padding: 3px 4px 3px 8px;
    border: 1px solid rgba(120, 190, 255, 0.2);
    background: none;
    color: #8fb0d3;
    font: 700 11px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
    cursor: pointer;
  }
  .replier:hover {
    color: #e8f3ff;
    border-color: rgba(120, 190, 255, 0.45);
    background: rgba(67, 209, 255, 0.08);
  }
  .etat {
    font: 700 11px var(--titre);
    letter-spacing: 1.5px;
    color: #6f88ad;
    text-transform: uppercase;
  }
  .etat.actif {
    color: #5fe0a0;
    animation: pouls 1.4s ease-in-out infinite;
  }
  @keyframes pouls {
    50% {
      opacity: 0.4;
    }
  }

  /* L'écran : plan de la base en veille, visage de celui qui appelle sinon. */
  .ecran {
    position: relative;
    height: 150px;
    display: grid;
    place-items: center;
    overflow: hidden;
    /* V5 (14) : plus de lignes de balayage. */
    background: radial-gradient(circle at 50% 40%, rgba(67, 209, 255, 0.16), rgba(2, 6, 14, 0.9) 72%);
  }
  .ecran img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    filter: saturate(0.5) brightness(0.55);
  }
  .appel-nom {
    justify-content: center;
  }
  .appel-nom strong {
    font: 700 14px var(--titre);
    letter-spacing: 2px;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .appel-nom span {
    font: 11px var(--mono);
    color: #8fb0d3;
  }
  .appelant {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
  }
  .ecran .illustration {
    filter: none;
  }
  .dessin {
    display: grid;
    place-items: center;
    width: 104px;
    height: 104px;
    margin-bottom: 22px;
    border: 1px solid color-mix(in srgb, var(--teinte) 60%, transparent);
    background: radial-gradient(circle, color-mix(in srgb, var(--teinte) 22%, transparent), transparent 70%);
    box-shadow: 0 0 30px color-mix(in srgb, var(--teinte) 30%, transparent);
  }
  .compact .dessin {
    width: 48px;
    height: 48px;
    margin: 0;
  }
  .qui {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 8px;
    padding: 5px 10px;
    background: rgba(2, 6, 14, 0.82);
  }
  .qui strong {
    font: 700 12px var(--titre);
    letter-spacing: 2px;
    color: #e8f3ff;
    text-transform: uppercase;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .qui span {
    flex: none;
    font: 11px var(--mono);
    color: #8fb0d3;
  }
  .visage {
    display: grid;
    place-items: center;
    width: 84px;
    height: 84px;
    margin-bottom: 22px;
    border-radius: 50%;
  }
  .visage.ia {
    color: #43d1ff;
    border: 1px solid rgba(67, 209, 255, 0.6);
    box-shadow:
      0 0 0 8px rgba(67, 209, 255, 0.08),
      0 0 30px rgba(67, 209, 255, 0.35);
  }
  .coeur {
    display: grid;
    animation: souffle 2.6s ease-in-out infinite;
  }
  @keyframes souffle {
    50% {
      transform: scale(1.12);
      opacity: 0.7;
    }
  }
  .visage.societe {
    border-radius: 0;
    background: var(--fond);
    color: var(--encre);
    box-shadow: 0 0 30px color-mix(in srgb, var(--fond) 35%, transparent);
  }
  .logo {
    font: 800 34px var(--titre);
    letter-spacing: 1px;
  }

  /* Communications : l'image saute à chaque prise de parole, des parasites la traversent (D533). */
  .glitch {
    animation: glitch 0.6s steps(1, end) 1;
  }
  @keyframes glitch {
    0% {
      transform: translate(-7px, 2px) skewX(-14deg);
      clip-path: inset(8% 0 58% 0);
      filter: hue-rotate(70deg) saturate(2.4);
      opacity: 0.7;
    }
    14% {
      transform: translate(6px, -3px) skewX(10deg);
      clip-path: inset(62% 0 6% 0);
      filter: hue-rotate(-50deg) saturate(2);
    }
    28% {
      transform: translate(-3px, 1px);
      clip-path: inset(30% 0 34% 0);
      filter: none;
      opacity: 1;
    }
    42% {
      transform: translate(4px, 0) skewX(-5deg);
      clip-path: inset(0 0 72% 0);
      filter: hue-rotate(30deg);
    }
    56% {
      transform: translate(-2px, 0);
      clip-path: inset(48% 0 0 0);
    }
    70%,
    100% {
      transform: none;
      clip-path: inset(0);
      filter: none;
      opacity: 1;
    }
  }
  .parasites {
    position: absolute;
    left: 0;
    right: 0;
    top: 0;
    height: 14%;
    background: linear-gradient(180deg, transparent, rgba(160, 225, 255, 0.22), transparent);
    mix-blend-mode: screen;
    pointer-events: none;
    animation: parasites 3.4s linear infinite;
  }
  @keyframes parasites {
    0% {
      transform: translateY(-120%);
      opacity: 0;
    }
    8% {
      opacity: 1;
    }
    38% {
      transform: translateY(760%);
      opacity: 1;
    }
    39%,
    100% {
      transform: translateY(760%);
      opacity: 0;
    }
  }
  /* D879 : le nom d'un bâtiment porte son symbole, le même que dans la barre des bâtiments. */
  .nom-bat {
    white-space: nowrap;
  }
  .nom-bat :global(svg) {
    display: inline-block;
    vertical-align: -2px;
    margin-right: 3px;
  }
  .glitch-texte {
    animation: glitch-texte 0.36s steps(1, end) 1;
  }
  @keyframes glitch-texte {
    0% {
      transform: translateX(-5px);
      text-shadow:
        3px 0 #ff3b6b,
        -3px 0 #43d1ff;
      opacity: 0.5;
    }
    33% {
      transform: translateX(4px);
      text-shadow:
        -2px 0 #ff3b6b,
        2px 0 #43d1ff;
      opacity: 0.85;
    }
    66% {
      transform: translateX(-1px);
      text-shadow: 1px 0 #43d1ff;
    }
    100% {
      transform: none;
      text-shadow: none;
      opacity: 1;
    }
  }
  .parole,
  .but {
    display: flex;
    flex-direction: column;
    gap: 9px;
    padding: 11px 12px 12px;
  }
  .parole p,
  .texte {
    color: #e8f3ff;
    font-size: 13.5px;
    line-height: 1.45;
  }
  .parole .btn {
    align-self: flex-end;
  }
  .suite {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  /* D1365 : les réponses d'un choix, l'une sous l'autre. */
  .suite:has(.choix) {
    flex-wrap: wrap;
  }
  .choix {
    display: grid;
    flex: 1 0 100%;
    order: -1;
    gap: 6px;
    min-width: 0;
  }
  .reponse {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 2px 10px;
    min-height: 44px;
    padding: 7px 10px;
    background: rgba(67, 209, 255, 0.07);
    border: 1px solid rgba(67, 209, 255, 0.45);
    color: #b9cfe6;
    font: inherit;
    font-size: 12px;
    line-height: 1.3;
    text-align: left;
    cursor: pointer;
  }
  .reponse:hover:not(:disabled),
  .reponse:focus-visible {
    background: rgba(67, 209, 255, 0.18);
    border-color: #43d1ff;
  }
  .reponse strong {
    color: #fff;
    font-size: 13.5px;
  }
  .reponse .gain {
    grid-column: 1 / -1;
    color: #ffb84a;
    font-weight: 600;
  }
  .reponse span {
    grid-column: 1 / -1;
  }
  .suite:empty {
    display: none;
  }
  .liens {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 4px 14px;
  }
  .suite .btn {
    margin-left: auto;
  }
  .relire {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    background: none;
    border: 1px solid rgba(120, 190, 255, 0.2);
    color: #8fb0d3;
    cursor: pointer;
  }
  .relire:hover {
    border-color: #43d1ff;
    color: #fff;
  }
  .avancee {
    padding: 8px 12px 9px;
    border-top: 1px solid rgba(120, 190, 255, 0.1);
  }
  .avancee p {
    margin: 0 0 6px;
    color: #c9dbef;
    font: 600 13px var(--titre);
  }
  .avancee b {
    margin-right: 5px;
    color: #43d1ff;
  }
  .parts {
    display: flex;
    gap: 3px;
  }
  .parts > span {
    flex: 1;
    height: 4px;
    background: rgba(120, 190, 255, 0.16);
  }
  .parts > .en-cours {
    background: rgba(67, 209, 255, 0.34);
  }
  .parts i {
    display: block;
    height: 100%;
    background: #43d1ff;
    transition: width 0.6s ease-out;
  }
  .compact .avancee {
    flex: none;
    width: 100%;
    padding: 0;
    border: 0;
  }
  .compact .parts > span {
    height: 3px;
  }
  /* Petit écran de portable : le visage laisse la place aux boutons. */
  @media (max-height: 760px) {
    .visio:not(.compact) .ecran {
      height: 92px;
    }
    .visio:not(.compact) .visage {
      scale: 0.72;
    }
  }
  .points {
    display: inline-flex;
    gap: 4px;
    margin-left: 10px;
    vertical-align: middle;
  }
  .points i {
    width: 5px;
    height: 5px;
    border-radius: 50%;
    background: currentColor;
    opacity: 0.3;
  }
  .points i.lu {
    opacity: 1;
  }
  .but .lab {
    color: #ffb547;
  }
  .plier {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    min-height: 28px;
    padding: 0;
    border: 0;
    background: none;
    color: #8fb0d3;
    text-align: left;
    cursor: pointer;
  }
  .plier .resume {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 12px;
    color: #c9dbef;
  }
  .plier .chevron {
    margin-left: auto;
    font-size: 14px;
    color: #9fdcff;
  }
  /* Replié : une seule ligne, sans le portrait. */
  .compact.replie .ecran {
    display: none;
  }
  .compact.replie .but {
    padding: 4px 12px;
  }
  .passer {
    align-self: flex-start;
    padding: 0;
    border: 0;
    background: none;
    color: #6f88ad;
    font: 11px var(--corps);
    text-decoration: underline;
    text-underline-offset: 3px;
    cursor: pointer;
  }
  .passer.sur {
    color: #ffcf7a;
  }
  .passer:hover {
    color: #c9dbef;
  }

  /* Téléphone : une bande au-dessus de la barre du bas. */
  .compact {
    flex-direction: row;
    align-items: stretch;
    border-width: 1px 0 0;
    background: rgba(2, 6, 14, 0.96);
  }
  .compact .ecran {
    flex: none;
    width: 64px;
    height: auto;
    min-height: 64px;
  }
  .compact .qui {
    display: none;
  }
  .compact .visage {
    width: 44px;
    height: 44px;
    margin: 0;
  }
  .compact .logo {
    font-size: 18px;
  }
  .compact .parole,
  .compact .but {
    flex: 1;
    min-width: 0;
    gap: 6px;
    padding: 8px 10px;
  }
  .compact .parole p,
  .compact .texte {
    font-size: 13px;
  }
  .compact .passer {
    min-height: 28px;
  }
  /* D1583 : le texte sur toute la largeur, puis une seule rangée : qui parle, « Passer », et le bouton (D1464). */
  .compact .parole:has(.signe) {
    flex-flow: row wrap;
    align-items: center;
    gap: 4px 8px;
    padding: 7px 12px 8px;
  }
  .compact .parole:has(.signe) > p {
    flex: 1 0 100%;
    line-height: 1.4;
  }
  .compact .signe {
    display: flex;
    flex: 1;
    order: 2;
    align-items: center;
    gap: 9px;
    min-width: 0;
  }
  .compact .signe .visage {
    flex: none;
    width: 32px;
    height: 32px;
  }
  .compact .signe .visage.ia {
    box-shadow: 0 0 14px rgba(67, 209, 255, 0.35);
  }
  .compact .signe .logo {
    font-size: 14px;
  }
  .compact .signe > div:last-child {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    min-width: 0;
  }
  .compact .signe strong {
    color: #c9dbef;
    font: 700 12px var(--titre);
    letter-spacing: 0.06em;
  }
  .compact .signe .passer {
    min-height: 26px;
    text-align: left;
  }
  .compact .parole:has(.signe) > .suite {
    order: 3;
    margin-left: auto;
  }
  /* Téléphone couché : la hauteur manque, tout tient sur une rangée. */
  @media (max-height: 500px) {
    .compact .parole:has(.signe):not(:has(.choix, .liens)) {
      flex-wrap: nowrap;
      gap: 4px 14px;
    }
    .compact .parole:has(.signe):not(:has(.choix, .liens)) > p {
      flex: 1;
      order: 1;
    }
    .compact .parole:has(.signe):not(:has(.choix, .liens)) > .signe {
      flex: none;
      order: 0;
    }
  }
  .consigne {
    display: flex;
    flex: 1;
    align-items: center;
    gap: 10px;
    min-width: 0;
    min-height: 40px;
    padding: 6px 12px;
    border: 0;
    background: none;
    color: #e8f3ff;
    font: 13px/1.35 var(--corps);
    text-align: left;
    cursor: pointer;
  }
  .consigne > span:first-child {
    display: -webkit-box;
    flex: 1;
    overflow: hidden;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
  }
  .consigne .chevron {
    color: #9fdcff;
    font-size: 14px;
  }
  /* L'IA explique déjà l'objet : sa description attend le jeu libre, le geste tient à l'écran. */
  .compact:has(.signe .passer, .liens) :global(.zone.descr) {
    display: none;
  }
  .compact .parole > .liens {
    flex: 1 0 100%;
    order: 1;
  }
  .compact .parole:has(.signe) > .suite:has(.choix) {
    display: contents;
  }
  /* Deux réponses côte à côte : une rangée au lieu de deux. */
  .compact .parole .choix {
    grid-template-columns: 1fr 1fr;
    order: 0;
  }
  .compact .parole:has(.choix) .relire {
    order: 3;
  }
  @media (prefers-reduced-motion: reduce) {
    .coeur,
    .glitch,
    .glitch-texte,
    .parasites,
    .etat.actif {
      animation: none;
    }
  }

  .rangee {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .compact .rangee {
    flex: 1;
    flex-direction: row;
    align-items: stretch;
  }
  /* Téléphone : l'IA commente le Canal Radio ouvert, elle reste lisible par-dessus (D538). */
  .compact.devant {
    position: relative;
    z-index: 51;
    background: #040a16;
  }
  .compact.large {
    flex-direction: column;
  }
  /* Téléphone : les cargos en route ont leur propre ligne, sous la réplique (sinon ils l'écrasent). */
  .compact:not(.large) {
    flex-wrap: wrap;
  }
  .compact:not(.large) .rangee {
    flex: 1 1 100%;
  }
  .compact:not(.large) .cargos {
    flex: 0 0 100%;
  }
  .code {
    margin-right: 7px;
    padding: 1px 5px;
    border: 1px solid rgba(120, 190, 255, 0.3);
    color: #8fb0d3;
    font: 700 11px var(--mono);
    vertical-align: 1px;
  }
  .panneau {
    display: flex;
    flex-direction: column;
    gap: 9px;
    padding: 11px 12px 12px;
    border-top: 1px solid rgba(120, 190, 255, 0.12);
  }
  .panneau .objet {
    font: 700 15px var(--titre);
    letter-spacing: 2px;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .panneau .petit {
    font-size: 11.5px;
    color: #8fb0d3;
  }
  .quantite {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .quantite .lab {
    margin-right: auto;
  }
  .quantite b {
    font: 700 15px var(--mono);
    color: #e8f3ff;
  }
  .quantite button {
    display: grid;
    place-items: center;
    min-width: 28px;
    height: 28px;
    padding: 0 6px;
    border: 1px solid rgba(120, 190, 255, 0.3);
    background: none;
    color: #c9dbef;
    font: 11px var(--corps);
    cursor: pointer;
  }
  .quantite button:disabled {
    opacity: 0.35;
    cursor: default;
  }
  .quantite input {
    width: 70px;
    height: 28px;
    padding: 0 6px;
    border: 1px solid rgba(120, 190, 255, 0.3);
    background: rgba(2, 6, 14, 0.7);
    color: #e8f3ff;
    font: 13px var(--mono);
    text-align: right;
  }
  .compte {
    display: flex;
    flex-direction: column;
    gap: 4px;
    margin: 0;
    font-size: 12.5px;
  }
  .compte div {
    display: flex;
    justify-content: space-between;
    gap: 10px;
    color: #c9dbef;
  }
  .compte dd {
    margin: 0;
    font-family: var(--mono);
    white-space: nowrap;
  }
  .compte .moins dd {
    color: #ffb547;
  }
  .compte .total {
    margin-top: 3px;
    padding-top: 6px;
    border-top: 1px solid rgba(120, 190, 255, 0.2);
    color: #5fe0a0;
    font-weight: 700;
  }
  .boutons {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 8px;
  }
  .dedans {
    border-top: 1px solid rgba(120, 190, 255, 0.12);
  }
  /* L'enseigne qui fait l'offre (D571, D574) : son nom sur ses couleurs, comme sur sa page. */
  .enseigne {
    position: absolute;
    inset: 0 0 26px;
    display: flex;
    align-items: center;
    padding: 0 18px;
    background: var(--fond);
    color: var(--encre);
  }
  .enseigne .nom {
    font: 800 34px var(--titre);
    letter-spacing: 1px;
    text-transform: uppercase;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .compact .enseigne .nom {
    font-size: 18px;
  }
  .contenu {
    color: #c9dbef;
  }
  .manque {
    color: #ffb547;
  }
  .panier .lignes,
  .panier .autres {
    display: flex;
    flex-direction: column;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .panier .lignes li {
    display: grid;
    grid-template-columns: 40px 1fr auto;
    grid-template-areas: 'v nom prix' 'v pas retirer';
    align-items: center;
    gap: 4px 10px;
    padding: 8px 0;
    border-bottom: 1px solid rgba(120, 190, 255, 0.1);
  }
  .panier .vignette {
    grid-area: v;
    display: grid;
    place-items: center;
    width: 40px;
    height: 40px;
    overflow: hidden;
    background: rgba(2, 6, 14, 0.7);
    color: #8fb0d3;
  }
  .panier .vignette img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .panier .nom {
    grid-area: nom;
    font: 600 13px var(--corps);
    color: #e8f3ff;
  }
  .panier .lignes .prix {
    grid-area: prix;
    font: 13px var(--mono);
    color: #e8f3ff;
    text-align: right;
  }
  .panier .pas {
    grid-area: pas;
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .panier .pas button {
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    padding: 0;
    border: 1px solid rgba(120, 190, 255, 0.25);
    background: none;
    color: #c9dbef;
    cursor: pointer;
  }
  .panier > .btn {
    width: 100%;
  }
  .panier .autres :global(.autre) {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 7px 0;
    border-bottom: 1px solid rgba(120, 190, 255, 0.1);
    color: #c9dbef;
  }
  /* Le signe de la marque (D746) : carré à ses couleurs, rond pour l'Avis, AstroCasse et le Tiki Bar. */
  .signe-marque {
    display: grid;
    place-items: center;
    flex: none;
    width: 26px;
    height: 26px;
    background: var(--b-encre);
    color: var(--b-fond);
    border-radius: var(--b-rayon);
  }
  .signe-marque.rond,
  .tete-marque .signe.rond {
    border-radius: 50%;
  }
  .signe-marque[data-ens='avis'],
  .tete-marque .signe[data-ens='avis'] {
    background: #c4161c;
    color: #e9e2d0;
  }
  .signe-marque[data-ens='tiki_bar'],
  .tete-marque .signe[data-ens='tiki_bar'] {
    background: #ff7a59;
    color: #2b0f1e;
  }
  /* 24 : l'en-tête compact du panier, aux couleurs de la marque. */
  .ecran.compacte {
    height: auto;
    display: block;
    background: none;
  }
  .tete-marque {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 14px;
    background: var(--b-fond);
    color: var(--b-encre);
  }
  .tete-marque .signe {
    display: grid;
    place-items: center;
    flex: none;
    width: 36px;
    height: 36px;
    background: var(--b-encre);
    color: var(--b-fond);
    border-radius: var(--b-rayon);
  }
  .qui-marque {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
  }
  .qui-marque b {
    font: 700 15px/1.15 var(--corps);
  }
  .qui-marque span {
    font: 500 12px/1.2 var(--corps);
    opacity: 0.85;
  }
  .ville-qui strong {
    font: 600 15px var(--corps);
    letter-spacing: 0;
    text-transform: none;
  }
  .ville-qui span {
    font: 500 14px var(--corps);
    color: #e8f3ff;
  }
  /* 25 : le solde sous le total ; le bouton dit ce qui manque. */
  .compte .solde {
    font: 500 13px/1.4 var(--corps);
    color: #a9bfdc;
  }
  .panier .bloque:disabled {
    background: repeating-linear-gradient(135deg, rgba(255, 138, 31, 0.1) 0 6px, transparent 6px 12px);
    color: #ffb27a;
    border: 1px dashed rgba(255, 138, 31, 0.75);
    opacity: 1;
    font-size: 12px;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    cursor: not-allowed;
  }
  /* 26 : commander chaque panier depuis la liste de la Métropole. */
  .panier .ligne-panier {
    display: grid;
    gap: 6px;
    padding-bottom: 10px;
    border-bottom: 1px solid rgba(120, 190, 255, 0.1);
  }
  .panier .ligne-panier :global(.autre) {
    border-bottom: 0;
  }
  .commander {
    justify-self: end;
    height: 30px;
    padding: 0 12px;
    border: 1px solid #43d1ff;
    background: #43d1ff;
    color: #03121c;
    font: 700 12px/1 var(--corps);
    letter-spacing: 0.06em;
    text-transform: uppercase;
    cursor: pointer;
  }
  .commander:hover:not(:disabled) {
    background: #7fe1ff;
  }
  .commander:disabled {
    background: transparent;
    color: #a9bcd3;
    border: 1px dashed rgba(169, 188, 211, 0.55);
    text-transform: none;
    letter-spacing: 0;
    cursor: not-allowed;
  }
  /* 42 : la commande est partie. */
  .envoye {
    padding: 6px 0;
  }
  .en-route {
    display: flex;
    gap: 10px;
    align-items: center;
    padding: 8px 10px;
    border: 1px solid rgba(98, 222, 140, 0.45);
    background: rgba(98, 222, 140, 0.1);
  }
  .en-route > span {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .en-route b {
    font: 600 13px/1.2 var(--corps);
    color: #eafff1;
  }
  .en-route small {
    font: 400 12px/1.25 var(--corps);
    color: #b6e8c8;
  }
  .en-route .decompte {
    font-family: var(--mono);
    color: #7ee08a;
  }
  .panier :global(.depuis) {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 9px 12px;
    border: 1px solid rgba(67, 209, 255, 0.45);
    color: #e8f3ff;
    font: 600 13px/1.2 var(--corps);
    text-decoration: none;
  }
  .panier :global(.depuis:hover) {
    border-color: #43d1ff;
  }
  .panier .quoi {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
  }
  .panier .quoi b {
    font: 600 13px var(--corps);
    color: #e8f3ff;
  }
  .panier .quoi span {
    font-size: 11.5px;
    color: #8fb0d3;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .panier .autres .prix {
    font: 12.5px var(--mono);
    color: #e8f3ff;
  }
  .compact .dedans {
    max-height: 52vh;
    overflow-y: auto;
  }
  .cargos {
    display: flex;
    flex-direction: column;
    margin: 0;
    padding: 0;
    list-style: none;
    border-top: 1px solid rgba(67, 209, 255, 0.35);
  }
  .cargos li {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 8px 12px;
    font-size: 12.5px;
    color: #e8f3ff;
  }
  .pastille-se {
    flex: none;
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    font: 800 11px var(--titre);
  }
  .quoi {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .temps {
    font: 700 14px var(--mono);
    color: #43d1ff;
  }
  /* V5 (4) : écran bas, le visiophone prend moins de hauteur. */
  @media (max-height: 860px) {
    .ecran {
      height: 96px;
    }
  }
</style>
