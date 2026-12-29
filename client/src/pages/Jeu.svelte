<script lang="ts">
  // Le cadre du jeu (maquette « Base · vue Composant ») : barre du haut, Canal Radio, rail des
  // lieux, puis le lieu ouvert. Sur téléphone : en-tête, contenu, barre du bas.
  import { onMount, untrack } from 'svelte';
  import { agir, fermerBase, jeu, nomObjet, ouvrirBase, voitSuperviseurs } from '../lib/base.svelte';
  import { CHEMIN_ADMIN, sujetDe, type Lieu } from '../lib/ecrans';
  import { voitEtat } from '../lib/acces';
  import Lien from '../lib/Lien.svelte';
  import { conseils } from '../lib/conseils';
  import { preparerVues } from '../lib/espace/chauffe';
  import { fermerSession, ouvertures, panneau, route } from '../lib/etat.svelte';
  import { dejaConnu } from '../lib/depart';
  import { IMAGES } from '../lib/images';
  import { replierColonne, selectionner, suivreLien, ui } from '../lib/interface.svelte';
  import { reglages } from '../lib/reglages.svelte';
  import { suivreAlertes } from '../lib/alertes.svelte';
  import DossierColon from './jeu/DossierColon.svelte';
  import { nouveaux } from '../lib/rapports.svelte';
  import { suivreReglages } from '../lib/reglages-compte.svelte';
  import { ecouter, messagesNonLus } from '../lib/radio.svelte';
  import { suivreAppels } from '../lib/depannages.svelte';
  import { suivreMenaces } from '../lib/menaces.svelte';
  import { suivreOperation } from '../lib/operation.svelte';
  import { nombre, remplir } from '../lib/format';
  import { lirePaniers, lot, viderLot } from '../lib/ventes.svelte';
  import { villeOuverte, villeProche } from '../lib/villes';
  import {
    attente,
    batimentCache,
    flottesOuvertes,
    oublierVisio,
    lireVisio,
    planeteOuverte,
    pret,
    repliqueSuivante,
    suivreTutoriel,
    TUTO,
    visio,
  } from '../lib/visio.svelte';
  import type { Action } from '../types/Action';
  import type { LieuVisite } from '../types/LieuVisite';
  import textes from '../textes/fr.json';
  import type { Moi } from '../types/Moi';
  import BarreBas from './jeu/BarreBas.svelte';
  import BarreHaut from './jeu/BarreHaut.svelte';
  import AnnonceComptoir from './jeu/AnnonceComptoir.svelte';
  import Carnet from './jeu/Carnet.svelte';
  import Reinstaller from './jeu/Reinstaller.svelte';
  import Radio from './jeu/Radio.svelte';
  import Rail from './jeu/Rail.svelte';
  import Lieux from './jeu/Lieux.svelte';
  import Replay from './jeu/Replay.svelte';
  import Visio from './jeu/Visio.svelte';
  import Livraisons from './jeu/Livraisons.svelte';
  import Arrivee from './jeu/Arrivee.svelte';
  import Prologue from './jeu/Prologue.svelte';
  import Exode from './jeu/Exode.svelte';
  import { api } from '../lib/api';
  import { afficherSignal, signalerTchat } from '../lib/tchat.svelte';
  import { session } from '../lib/etat.svelte';
  import type { EtatPrologue } from '../types/EtatPrologue';
  import FinChapitre from './jeu/FinChapitre.svelte';
  import GrandMoment from './jeu/GrandMoment.svelte';
  import BadgeObtenu from './jeu/BadgeObtenu.svelte';
  import Montee from './jeu/Montee.svelte';
  import { deplierBarres, tasser } from '../lib/tasser.svelte';
  import Alerte from './jeu/Alerte.svelte';
  import { preparerCarte } from '../lib/images-carte';
  import { avancerPages, demanderFiche, demanderPage, pageDe, pagePrete, pages, telechargement } from '../lib/pages.svelte';
  import { cleToxine, doseAuNid, lireToxine } from '../lib/toxine.svelte';

  let { moi, lieu: demande }: { moi: Moi; lieu: Lieu } = $props();

  const t = textes.jeu;

  let sortie = $state(false);

  // D1351 : l’arrivée cinématique, une seule fois par compte, avant le premier geste de la prise en main.
  let arriveeVue = $state(lireArrivee());
  function lireArrivee(): boolean {
    try {
      return localStorage.getItem(`fondation.arrivee.${moi.pseudo}`) !== null;
    } catch {
      return true;
    }
  }
  const arrivee = $derived(!arriveeVue && jeu.vue?.etat.tutoriel === TUTO.TRANSFERER_IA);
  let prologue = $state<EtatPrologue | null>(null);
  let apresPrologue = $state(false);
  function finirPrologue(nom: string) {
    if (session.moi) session.moi.pseudo = nom;
    apresPrologue = true;
    lirePaniers(nom);
    lireVisio(nom);
    // D1369 : la capsule écrasée reste à l'écran tant que la base s'ouvre : aucun chargement ne coupe le film.
    void ouvrirBase().finally(() => (prologue = null));
  }
  function passerPrologue() {
    // Ni fiche ni arrivée : droit au jeu, sur la planète proposée.
    prologue = null;
    finirArrivee();
    void ouvrirBase();
  }
  function finirArrivee() {
    arriveeVue = true;
    try {
      localStorage.setItem(`fondation.arrivee.${moi.pseudo}`, '1');
    } catch {
      // Navigateur sans stockage : elle ne reviendra pas pendant cette visite.
    }
  }

  // D1436 : ses réglages le suivent d'un appareil à l'autre.
  // D2056 : qui joue à sa place garde les siens.
  onMount(() => (moi.depanne_par ? undefined : suivreReglages(moi.email)));
  // D1444 : les alertes demandées sur cet appareil.
  onMount(() => (moi.depanne_par ? undefined : suivreAlertes(moi.pseudo)));
  onMount(() => {
    lirePaniers(moi.pseudo);
    lireVisio(moi.pseudo);
    // D1352 : un compte sans base ni fiche signée joue d’abord le prologue ; la base est créée après.
    // D1903 : ce joueur-ci a déjà ouvert sa base sur cet appareil : on n'attend pas la réponse.
    if (dejaConnu()) void ouvrirBase();
    else api.prologue().then(
      (p) => {
        if (p.a_faire) prologue = p;
        else void ouvrirBase();
      },
      () => void ouvrirBase(),
    );
    return () => {
      fermerBase();
      oublierVisio();
    };
  });

  // La prise en main : chaque étape atteinte fait parler l'IA dans le visiophone.
  $effect(() => {
    const etape = jeu.vue?.etat.tutoriel;
    if (etape === undefined) return;
    untrack(() => {
      // Le Canal Radio reste replié tant que l'IA ne l'a pas présenté.
      if (etape < TUTO.OUVRIR_RADIO || (visio.etape === null && etape === TUTO.OUVRIR_RADIO)) ui.radio = false;
      // Page rechargée pendant que l'IA montre le Canal Radio : il est ouvert.
      if (visio.etape === null && etape === TUTO.FERMER_RADIO) ui.radio = true;
      // Le pilote détaille sa facture : celle du minerai trouvé à l'arrivée, vendu à la Métropole
      // la plus éloignée.
      const d = jeu.catalogue!;
      const loin = d.metropole.ville[d.metropole.ville.length - 1];
      const cours = (compagnie: string) =>
        d.metropole.article.find((a) => a.objet === 'minerai_brut' && a.compagnie === compagnie)?.vente ?? 0;
      const quantite = d.depart.arrivee.entrepot.minerai_brut ?? 0;
      const r = d.metropole.regles;
      const annonce = Math.floor(quantite * cours(loin.acheteur) + 1e-9);
      const brut = annonce - Math.floor((annonce * (r.decote_qualite_pct + r.baisse_cours_pct)) / 100);
      const taxe = Math.floor((brut * r.taxe_pct) / 100);
      const course = Math.min(loin.course_tx, brut - taxe);
      suivreTutoriel(etape, {
        pseudo: moi.pseudo,
        quantite: nombre(quantite),
        brut: nombre(brut),
        course: nombre(course),
        pct: d.metropole.regles.taxe_pct,
        net: nombre(brut - taxe - course),
        cours: r.baisse_cours_pct,
        // D1365 : les vrais dégâts, que l'avance négociée change.
        degats: nombre(jeu.vue?.etat.degats_pct ?? d.metropole.repair.degats_passe_pct),
        prime: nombre(d.missions.mission.find((m) => m.id === d.missions.tutoriel)?.prime_tx ?? 0),
        livraison: nombre(r.livraison_tx),
        // D1191 : le prêt de départ et ses modalités de remboursement.
        pret: nombre(d.capitale.prets.depart_tx),
        part: nombre(d.capitale.prets.depart_part_pct),
        taux: nombre(d.capitale.prets.depart_taux_pct),
      }, {
        ...jeu.vue!.etat.choix,
        // La charge que le joueur a donnée à la Centrale vaut un choix : l'IA la commente.
        charge: jeu.vue!.etat.centrale.charge_pct >= 90 ? 'forte' : 'douce',
      });
    });
  });

  // Pendant la prise en main, on ne va que là où l'IA a déjà rouvert le passage (D529) : ni page
  // de l'avant-poste, ni bâtiment débranché ; la Métropole et le dossier du joueur viennent à leur heure.
  const voulu = $derived.by((): Lieu => {
    const vue = jeu.vue;
    if (vue === null) return demande;
    const etape = vue.etat.tutoriel;
    if (demande.vue === 'metropole' && etape >= TUTO.OUVRIR_METROPOLE) {
      return { ...demande, ville: villeOuverte(vue, demande.ville, demande.compagnie).id };
    }
    // D984 : la Capitale ouvre à l'étape des annonces (Preum's) ; ses institutions se gardent elles-mêmes.
    if (demande.vue === 'capitale' && etape >= TUTO.OUVRIR_ANNONCES) return demande;
    if (demande.vue === 'flotte') {
      const connue = flottesOuvertes(etape) && demande.numero < Math.max(1, vue.places.flottes);
      return connue ? demande : { vue: 'composant', batiment: 'commandement' };
    }
    if (etape >= TUTO.LIBRE || (demande.vue === 'planete' && planeteOuverte(etape))) return demande;
    const repli: Lieu = { vue: 'composant', batiment: 'commandement' };
    if (demande.vue !== 'composant') return repli;
    const connu = vue.batiments.some((b) => b.id === demande.batiment && b.connecte);
    return connu && demande.batiment !== batimentCache(etape) ? demande : repli;
  });
  // D1901 : la page demandée se télécharge ; celle qu'on quitte reste à l'écran jusque-là.
  let affiche: Lieu | null = null;
  const lieu = $derived.by((): Lieu => (pagePrete(pageDe(voulu, ui.etroit)) ? (affiche = voulu) : (affiche ?? voulu)));
  const page = $derived(pageDe(voulu, ui.etroit));
  $effect(() => demanderPage(page));
  const ouverte = $derived(jeu.phase === 'pret' && pagePrete(pageDe(lieu, ui.etroit)));
  $effect(() => {
    if (!ouverte) return;
    const pagesFinies = untrack(() => avancerPages(ui.etroit));
    // D757 : puis les vues Espace et Galaxie se préparent, pour s'ouvrir d'un coup.
    const vuesFinies = preparerVues();
    return () => (pagesFinies(), vuesFinies());
  });
  $effect(() => {
    if (ui.selection !== null) demanderFiche();
  });

  // La possession choisie dans la colonne : les vues Espace, Planète et Composant sont les siennes (D569).
  $effect(() => {
    const sujet = sujetDe(lieu);
    if (sujet !== null) ui.sujet = sujet;
  });

  // D1588 : une flotte attend au nid, sa toxine à bord : ce qui en sortira se lit partout où le geste est proposé.
  const auNid = $derived(jeu.vue?.etat.flottes.some((f) => doseAuNid(jeu.vue!, f)) ? cleToxine(jeu.vue) : '');
  $effect(() => {
    if (auNid !== '') void lireToxine();
  });

  // Ouvrir la page que l'IA vient de montrer fait avancer la prise en main.
  let dernierEssai = '';
  let reessai = $state(0);
  $effect(() => {
    const etape = jeu.vue?.etat.tutoriel;
    if (etape === undefined || etape >= TUTO.LIBRE) return;
    // Aller plus vite que l'IA ne saute rien : la visite compte quand elle a fini de parler (D538).
    if (visio.etape !== etape || visio.file.length > 1) return;
    void reessai;
    const batiment = lieu.vue === 'composant' ? lieu.batiment : null;
    let visite: LieuVisite | null = null;
    if (etape === TUTO.OUVRIR_CENTRALE && batiment === 'centrale') visite = 'centrale';
    if ((etape === TUTO.OUVRIR_ENTREPOT || etape === TUTO.VOIR_ROBOTS) && batiment === 'entrepot') visite = 'entrepot';
    if (etape === TUTO.OUVRIR_METROPOLE && lieu.vue === 'metropole') visite = 'metropole';
    if (etape === TUTO.OUVRIR_RADIO && ui.radio) visite = 'radio';
    // D1345 : l'IA montre le Canal Radio sans le faire ouvrir ; « Compris » vaut le canal refermé.
    if (etape === TUTO.OUVRIR_RADIO && !ui.radio && visio.file.length === 0) visite = 'radio_fermee';
    if (etape === TUTO.FERMER_RADIO && !ui.radio) visite = 'radio_fermee';
    if (etape === TUTO.OUVRIR_PLANETE && lieu.vue === 'planete') visite = 'planete';
    if (etape === TUTO.DECOUVRIR_CARTE && ui.repereMission) visite = 'repere_mission';
    let geste: Action | null = visite === null ? null : { type: 'visiter', lieu: visite };
    // Lire la mission que l'IA a repérée la marque sur la carte (D541).
    const mission = jeu.catalogue!.missions.tutoriel;
    if (etape === TUTO.OUVRIR_ANNONCES && ui.mission === mission) geste = { type: 'suivre_mission', mission };
    // D1369 : une partie plus ancienne a déjà son crédit : n'importe quel geste la fait passer au jeu libre.
    if (etape === TUTO.CREDIT && jeu.vue?.etat.pret_depart) geste = { type: 'visiter', lieu: 'planete' };
    if (geste === null || jeu.occupe) return;
    const essai = `${etape}:${geste.type}`;
    if (essai === dernierEssai) return;
    dernierEssai = essai;
    const action = geste;
    untrack(async () => {
      if (await agir(action)) return;
      // Coupure de réseau : on retente un peu plus tard, sinon la suite ne viendrait jamais.
      setTimeout(() => {
        dernierEssai = '';
        reessai += 1;
      }, 3000);
    });
  });

  // Les répliques qui attendent un geste passent d'elles-mêmes quand le joueur l'a fait (D531).
  $effect(() => {
    const geste = attente();
    if (geste === null) return;
    const selection = ui.selection;
    const fait =
      (geste === 'base' && lieu.vue === 'composant') ||
      (geste === lieu.vue && ['metropole', 'planete', 'flotte'].includes(geste)) ||
      (geste === 'vehicule' && lieu.vue === 'flotte' && (lieu.vehicule !== null || jeu.vue?.etat.flottes[lieu.numero]?.vaisseaux.length === 1)) ||
      (lieu.vue === 'planete' && geste === `lieu:${ui.lieuCarte}`) ||
      (geste === 'offre' && (ui.offre !== null || lot.ouvert)) ||
      (lieu.vue === 'planete' && geste === `zoom:${ui.zoom}`) ||
      // D1191 : ouvrir Port-Sélène (sa page porte le bouton favori) ; sur téléphone, la liste des Métropoles.
      (geste === 'villes' && (ui.villes || (lieu.vue === 'metropole' && (lieu.ville ?? jeu.vue?.etat.metropole) === villeProche().id))) ||
      (geste === 'favori' && jeu.vue?.etat.metropole === villeProche().id) ||
      (geste === 'puissance' && selection?.genre === 'puissance') ||
      (geste === 'carcasse' && selection?.genre === 'vaisseau' && selection.position !== null) ||
      (geste === 'hexatag' && selection?.genre === 'objet' && selection.objet === 'hexatag') ||
      (lieu.vue === 'composant' && geste === `batiment:${lieu.batiment}`) ||
      (lieu.vue === 'metropole' && geste === `compagnie:${lieu.compagnie ?? ''}`) ||
      // D984 : Preum's est à la Capitale.
      (geste === 'capitale' && lieu.vue === 'capitale') ||
      (lieu.vue === 'capitale' && geste === `service:${lieu.service ?? ''}`) ||
      // D985 : le prêt de départ, pris chez Floresance.
      (geste === 'pret_depart' && jeu.vue?.etat.pret_depart === true);
    if (!fait) return;
    // D1361 : une flotte formée ouvre sa page juste après : « reviens à la base » n'est pas déjà fait pour autant.
    if (geste === 'base') {
      const attendre = setTimeout(repliqueSuivante, 500);
      return () => clearTimeout(attendre);
    }
    untrack(repliqueSuivante);
  });

  // D2006 : à la Centrale, l'étape de la charge ouvre elle-même son réglage, une fois.
  let reglageOuvert = false;
  $effect(() => {
    if (reglageOuvert || jeu.vue?.etat.tutoriel !== TUTO.REGLER_CHARGE) return;
    if (lieu.vue !== 'composant' || lieu.batiment !== 'centrale') return;
    reglageOuvert = true;
    setTimeout(() => selectionner({ genre: 'puissance' }), 250);
  });

  // Sur un petit écran, ce que le joueur doit cliquer peut être hors de vue : on le ramène sous ses
  // yeux, une seule fois, pour ne pas se battre avec lui s'il fait défiler la page.
  const guide = $derived((jeu.vue?.etat.tutoriel ?? TUTO.LIBRE) < TUTO.LIBRE);
  $effect(() => {
    if (!guide) return;
    let dernier: Element | undefined;
    let combien = 0;
    const doux = !window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    const ronde = setInterval(() => {
      const cibles = [...document.querySelectorAll<HTMLElement>('.clignote:not(.repere)')].filter((e) => e.offsetParent !== null);
      const cible = cibles.at(-1);
      // D1361 : quand l'une des cibles est faite (un abonnement pris), la page bouge : on ramène la suivante.
      if (cible === dernier && cibles.length === combien) return;
      dernier = cible;
      combien = cibles.length;
      // D1360 : sur téléphone, au milieu : au ras du bas, le visiophone et la barre du bas le recouvraient.
      if (cible?.closest('.rangee, .haut')) deplierBarres();
      cible?.scrollIntoView({ block: ui.etroit ? 'center' : 'nearest', inline: 'nearest', behavior: doux ? 'smooth' : 'auto' });
    }, 400);
    return () => clearInterval(ronde);
  });

  // D1434 : un nouveau message du tchat se voit sur l'onglet du navigateur (citoyens seulement, comme le tchat).
  $effect(() => {
    const ids = citoyen ? messagesNonLus() : [];
    untrack(() => signalerTchat(ids));
  });
  $effect(() => () => afficherSignal(0));
  // D1573 : l'aperçu de la carte, une fois la page affichée ; pas quand le joueur a demandé d'économiser ses données.
  const saisonCarte = $derived(jeu.vue?.saison ?? null);
  $effect(() => {
    if (saisonCarte === null || (navigator as { connection?: { saveData?: boolean } }).connection?.saveData) return;
    const [planete, saison] = [jeu.planete, saisonCarte];
    const attente = setTimeout(() => preparerCarte(planete, saison), 1500);
    return () => clearTimeout(attente);
  });

  // Le Canal Radio arrive avec le jeu libre (D2006) ; avant, seule une partie arrêtée aux anciennes étapes 8 et 9 le voit.
  const radioOuverte = $derived.by(() => {
    const etape = jeu.vue?.etat.tutoriel ?? 0;
    return etape >= TUTO.LIBRE || etape === TUTO.FERMER_RADIO || (etape === TUTO.OUVRIR_RADIO && pret());
  });

  async function quitter() {
    sortie = true;
    await fermerSession();
  }

  // En changeant de lieu, la fiche ouverte se referme — sauf un objet de l'inventaire, que l'on
  // garde « en main » pour aller le poser dans un autre bâtiment.
  const cleLieu = $derived(JSON.stringify(lieu));
  let enMainPlie = $state(false);
  $effect(() => {
    void ui.selection;
    enMainPlie = false;
  });
  $effect(() => {
    void cleLieu;
    untrack(() => {
      if (ui.selection !== null && ui.selection.genre !== 'objet') selectionner(null);
      ui.offre = null;
      ui.mission = null;
      ui.villes = false;
      // Le lot coché ne suit pas le joueur d'une page à l'autre (D571).
      // D1432 : sauf en arrivant chez l’acheteur choisi à l’Entrepôt.
      if (!(lieu.vue === 'metropole' && lieu.compagnie !== null && lieu.compagnie === lot.compagnie)) viderLot();
      ui.lieuCarte = null;
      // D1432 : au téléphone, l'objet en main ne tient plus qu'une ligne sur la page suivante.
      enMainPlie = true;
    });
  });
  // D1577 : pendant la prise en main, la fiche de l’objet se ferme avec le geste fait : elle poussait la consigne suivante hors
  // de l’écran, et un second clic sur le même objet la fermait au lieu de l’ouvrir.
  // L’étape seule : la vue de la base, elle, change à chaque seconde.
  const etapeTuto = $derived(jeu.vue?.etat.tutoriel ?? TUTO.LIBRE);
  $effect(() => {
    if (etapeTuto >= TUTO.LIBRE) return;
    untrack(() => {
      if (ui.selection?.genre === 'objet') selectionner(null);
    });
  });
  // La page d'un bâtiment (D558, D560) : le décor prend toute la largeur, le visiophone est posé dessus (D561).
  // D565 : la hauteur occupée par le visiophone posé sur la page ; la page ne lui réserve que cette hauteur.
  let hautVisio = $state(0);
  /** D1432 : au téléphone, un avis se pose au-dessus de ce que dit le visiophone, jamais dessus. */
  let hautBas = $state(0);
  // D869 : pendant la prise en main aussi, la même présentation qu'en jeu libre.
  // D1165 : les Composants de la Capitale ont la mise en page d'une colonie (décor, barre des bâtiments).
  const pageBatiment = $derived(lieu.vue === 'composant' || (lieu.vue === 'capitale' && lieu.service === 'composants'));
  // D566 : la colonne du visiophone se replie sur le bord droit, une fois la prise en main finie (c'est elle qui la guide).
  // Elle se rouvre d'elle-même quand quelque chose doit s'y afficher : une fiche, une offre, une annonce, un appel.
  // D1152 (Preda : « le visiophone doit venir par-dessus les éléments de la page, sinon les petites résolutions n'ont pas
  // une expérience de jeu qualitative ») : sur toutes les pages, la colonne passe par-dessus la page. Une fois la prise en
  // main finie, la page ne lui garde que la bande de l'onglet repliée (66 px) : ouvrir ou fermer le visiophone, ou y
  // ouvrir une fiche, ne déplace plus rien. Pendant la prise en main, il reste ouvert et la page lui garde sa place.
  const dessus = true;
  const decor = $derived(
    lieu.vue === 'planete' || lieu.vue === 'espace' || lieu.vue === 'galaxie' || lieu.vue === 'surface' || lieu.vue === 'metropole' || lieu.vue === 'capitale' || pageBatiment,
  );
  const repliable = $derived(!guide);
  // D1432 : replié = replié. Ce que le joueur vient d'ouvrir (une fiche, une offre) s'y montre le temps de le lire, puis
  // la colonne revient comme il l'avait laissée ; un conseil, lui, ne fait qu'allumer la pastille de l'onglet.
  const demandeVisio = $derived(
    ui.selection !== null || ui.offre !== null || ui.mission !== null || ui.panierDemande > 0 || visio.file.length > 0
      ? JSON.stringify([ui.selection, ui.offre, ui.mission, ui.panierDemande, visio.file[0]?.code])
      : '',
  );
  let demandeFermee = $state('');
  const colonneCachee = $derived(repliable && (demandeVisio !== '' ? demandeFermee === demandeVisio : ui.colonneRepliee));
  function plierColonne() {
    if (demandeVisio !== '') demandeFermee = demandeVisio;
    else replierColonne(true);
  }
  function deplierColonne() {
    demandeFermee = '';
    if (demandeVisio === '') replierColonne(false);
    // Sur un petit écran, la radio et le visiophone ne tiennent pas ensemble.
    if (window.innerWidth < 1280) ui.radio = false;
  }
  const replier = $derived(repliable ? plierColonne : undefined);
  // D1432 : sauf sur les cartes, le visiophone replié est une bande au bord droit, comme la radio à gauche : la page
  // s'arrête avant elle, et rien n'est plus couvert.
  const surCarte = $derived(['planete', 'espace', 'galaxie', 'surface'].includes(lieu.vue));
  const bande = $derived(repliable && !ui.etroit && !surCarte);
  // D1464 : une autre page rend les barres du haut.
  $effect(() => {
    void route.chemin;
    deplierBarres();
  });
  // D1440 (Preda, 21/12) : sur un grand écran, le visiophone ouvert prend toute la colonne de droite, et la page s'arrête avant.
  const colonne = $derived(ui.grand && !ui.etroit && !surCarte && !colonneCachee);
  $effect(() => {
    if (ui.radio && !ui.etroit && repliable && window.innerWidth < 1280) untrack(plierColonne);
  });
  // D1432 : au téléphone, Retour ferme d'abord le panneau ouvert.
  const panneauOuvert = $derived(
    ui.etroit && !guide && (ui.radio || ui.offre !== null || ui.mission !== null || ouvertures.liste.length > 0 || (ui.selection !== null && !(ui.selection.genre === 'objet' && enMainPlie))),
  );
  $effect(() => {
    // D2041 : deux choses ouvertes : chacune se ferme à son tour.
    void ouvertures.liste.length;
    panneau(panneauOuvert);
  });
  const nRapports = $derived(jeu.vue ? nouveaux(jeu.vue).length : 0);
  const nConseils = $derived(ui.conseils && jeu.vue ? conseils(jeu.vue).filter((c) => !ui.conseilsTus.includes(c.id)).length : 0);
  // D1432 : la radio est écoutée même fermée, pour que sa pastille dise vrai.
  const citoyen = $derived((jeu.vue?.etat.tutoriel ?? 0) >= TUTO.LIBRE);
  $effect(() => {
    if (citoyen) return ecouter(ui.radio);
  });
  $effect(() => {
    if (citoyen) return suivreMenaces();
  });
  // D1829 : l'opération de la semaine.
  $effect(() => {
    if (citoyen) return suivreOperation();
  });
  // D1814 : les flottes qui appellent un Logistic.
  const logistic = $derived(citoyen && jeu.vue?.etat.ligue === 'logistic');
  $effect(() => {
    if (logistic) return suivreAppels();
  });
  // D1432 : le bouton touché montre qu'il travaille.
  let touche: Element | null = null;
  $effect(() => {
    if (!jeu.occupe || !touche) return;
    const bouton = touche;
    bouton.classList.add('travaille');
    return () => bouton.classList.remove('travaille');
  });
  // D1191 (Preda, 18/12 : « les boutons qu'on ne peut pas encore cliquer pendant le tuto doivent être grisés, afin de
  // ne pas perdre le joueur ») : tant que l'IA n'a pas fini de parler, le jeu refuse les actions (D538) ; leurs boutons
  // sont grisés et ne se cliquent pas. Ceux de la parole de l'IA (suite, relire, passer) restent actifs.
  // D1360 : le courant de la Capitale revient : toute la base se rallume d’un coup, bâtiment après bâtiment.
  let rallume = $state(false);
  let etapeAvant: number | null = null;
  $effect(() => {
    const etape = jeu.vue?.etat.tutoriel;
    if (etape === undefined) return;
    if (etapeAvant === TUTO.ALLUMER_CENTRALE && etape > TUTO.ALLUMER_CENTRALE && etape < TUTO.LIBRE) {
      rallume = true;
      setTimeout(() => (rallume = false), 2600);
    }
    etapeAvant = etape;
  });
  const attendIa = $derived(jeu.vue !== null && jeu.vue.etat.tutoriel < TUTO.LIBRE && visio.file.length > 1 && attente() === null);
</script>

<svelte:document onclickcapture={(e) => (touche = (e.target as Element | null)?.closest('button') ?? null)} />

<div
  class="fd cadre"
  class:attend-ia={attendIa}
  class:etroit={ui.etroit}
  class:couche={ui.couche}
  class:sous-carte={lieu.vue === 'planete'}
  class:rallume
  class:eteint={jeu.vue !== null && jeu.vue.etat.tutoriel <= TUTO.ALLUMER_CENTRALE}
>
  <img class="fond" src={IMAGES.fond} alt="" />
  <div class="voile"></div>
  {#if prologue}<Prologue pseudo={moi.pseudo} planeteProposee={prologue.planete} fin={finirPrologue} passer={passerPrologue} />{/if}

  {#if telechargement.panne}
    <!-- D1901 : la page n'a pas pu se télécharger (coupure, ou nouvelle version en ligne) : tout se relit. -->
    <div class="panne">
      <h1>{textes.commun.panne_titre}</h1>
      <p class="note">{textes.erreurs.reseau}</p>
      <button class="btn plein" onclick={() => window.location.reload()}>{t.reessayer}</button>
    </div>
  {:else if jeu.phase === 'charge' || (jeu.vue !== null && !pagePrete(pageDe(lieu, ui.etroit)))}
    <p class="lab attente" role="status">{t.ouverture}</p>
  {:else if jeu.phase === 'panne' || jeu.vue === null}
    <div class="panne">
      <h1>{t.panne_titre}</h1>
      <p class="note">{t.panne_texte}</p>
      <button class="btn plein" onclick={() => void ouvrirBase()}>{t.reessayer}</button>
      <button class="btn ghost" onclick={quitter} disabled={sortie}>{t.quitter}</button>
    </div>
  {:else if jeu.vue.etat.perdue && lieu.vue !== 'admin'}
    <!-- D847 : la seule mauvaise fin. L'Essaim a colonisé toute la planète ; ses colons ne jouent plus. -->
    {@const perdue = jeu.vue.etat.perdue}
    <div class="panne fin" role="alert">
      <p class="lab">{t.perdue_k}</p>
      <h1>{t.perdue_titre}</h1>
      <p class="note">{remplir(t.perdue_texte, { planete: textes.jeu.planetes[perdue.planete as keyof typeof textes.jeu.planetes] ?? perdue.planete })}</p>
      <p class="note">{t.perdue_purificateurs}</p>
      <Exode />
      {#if jeu.tempsReglable}
        <Lien vers={CHEMIN_ADMIN} classe="btn ghost">{textes.jeu.admin.ouvrir}</Lien>
      {/if}
      <button class="btn ghost" onclick={quitter} disabled={sortie}>{t.quitter}</button>
    </div>
  {:else if (jeu.vue.etat.vacances?.fin ?? 0) > jeu.vue.maintenant && lieu.vue !== 'admin'}
    <!-- D2052 : en vacances, la colonie attend ; un toucher pour rentrer. -->
    <div class="panne">
      <h1>{t.vacances.titre}</h1>
      <p class="note">{remplir(t.vacances.jusqu_au, { date: new Date((Date.now() / 1000 + jeu.vue.etat.vacances!.fin - jeu.vue.maintenant) * 1000).toLocaleDateString('fr-FR', { weekday: 'long', day: 'numeric', month: 'long' }) })}</p>
      <button class="btn plein" disabled={jeu.occupe} onclick={() => void agir({ type: 'rentrer_de_vacances' })}>{t.vacances.revenir}</button>
      <button class="btn ghost" onclick={quitter} disabled={sortie}>{t.quitter}</button>
    </div>
  {:else if jeu.vue.etat.detruite_le != null && lieu.vue !== 'admin'}
    <!-- D1188 : la colonie détruite attend que son colon choisisse où la réinstaller. -->
    <Reinstaller {quitter} {sortie} />
  {:else}
    {@const vue = jeu.vue}
    <BarreHaut {moi} {vue} {lieu} {quitter} />
    {#if ui.etroit}
      <Lieux {lieu} {vue} admin={moi.admin} gouvernement={moi.gouvernement.includes(jeu.planete)} mene={moi.gouvernement.length > 0} />
    {/if}

    <div class="corps" class:avec-bande={bande} class:avec-colonne={colonne} style:--haut-visio={repliable || colonne ? '0px' : `${hautVisio}px`} style:--place-visio={bande || colonne ? '14px' : repliable ? '66px' : null}>
      {#if !ui.etroit}
        {#if radioOuverte}<Radio {vue} />{/if}
        <Rail {lieu} {vue} admin={moi.admin} gouvernement={moi.gouvernement.includes(jeu.planete)} mene={moi.gouvernement.length > 0} />
      {/if}

      <main use:tasser={ui.etroit && !ui.couche && !surCarte} class:page={lieu.vue !== 'planete' && lieu.vue !== 'espace' && lieu.vue !== 'galaxie' && lieu.vue !== 'surface' && ((lieu.vue !== 'composant' && !pageBatiment) || ui.etroit)} class:carte={lieu.vue === 'planete' || lieu.vue === 'espace' || lieu.vue === 'galaxie' || lieu.vue === 'surface'}
        class:rue={!ui.etroit && (lieu.vue === 'metropole' || (lieu.vue === 'capitale' && !lieu.service) || pageBatiment)}
        class:sous-visio={!ui.etroit && !decor}
        style:zoom={reglages.texte === 100 || lieu.vue === 'planete' || lieu.vue === 'espace' || lieu.vue === 'galaxie' || lieu.vue === 'surface' ? null : reglages.texte / 100}
      >
        {#if lieu.vue === 'composant'}
          {#if ui.etroit}
            <pages.mobile {vue} batiment={lieu.batiment} />
          {:else}
            <pages.composant {vue} batiment={lieu.batiment} />
          {/if}
        {:else if lieu.vue === 'metropole'}
          <pages.metropole {vue} ville={villeOuverte(vue, lieu.ville, lieu.compagnie)} compagnie={lieu.compagnie} />
        {:else if lieu.vue === 'planete'}
          <pages.planete {vue} sujet={lieu.sujet} />
        {:else if lieu.vue === 'surface'}
          <pages.planete {vue} sujet={ui.sujet} planete={lieu.planete} />
        {:else if lieu.vue === 'espace'}
          <pages.espace {vue} sujet={lieu.sujet} />
        {:else if lieu.vue === 'galaxie'}
          <pages.galaxie sujet={lieu.sujet} />
        {:else if lieu.vue === 'flotte'}
          <pages.flotte {vue} numero={lieu.numero} vehicule={lieu.vehicule} />
        {:else if lieu.vue === 'capitale'}
          <pages.capitale {vue} service={lieu.service} composant={lieu.composant ?? null} />
        {:else if lieu.vue === 'admin'}
          <pages.admin />
        {:else if lieu.vue === 'wiki' && moi.admin}
          <!-- Le wiki technique (D549) : D1325, réservé au compte de Preda. -->
          {#await import('./jeu/Wiki.svelte') then { default: Wiki }}<Wiki />{/await}
        {:else if lieu.vue === 'wiki'}
          <p class="note">{t.reserve_admin}</p>
        {:else if lieu.vue === 'rapport'}
          <pages.rapport {vue} instant={lieu.instant} />
        {:else if (lieu.vue === 'bastion' || (lieu.vue === 'reseau' && lieu.sorte === 'bastions')) && !voitEtat(vue)}
          <!-- D1767 : les bastions et les Superviseurs, à la ligue Logistic et à qui les gère. -->
          <p class="note">{t.reserve_logistic}</p>
        {:else if (lieu.vue === 'superviseur' || (lieu.vue === 'reseau' && lieu.sorte === 'superviseurs')) && !voitEtat(vue) && !voitSuperviseurs(vue)}
          <p class="note">{t.reserve_logistic}</p>
        {:else if lieu.vue === 'bastion'}
          <!-- D1407 : ses gestes, aussi pour qui mène le Gouvernement de la planète. -->
          <pages.bastion {vue} numero={lieu.numero} admin={moi.admin || moi.gouvernement.includes(jeu.planete)} />
        {:else if lieu.vue === 'superviseur'}
          <pages.superviseur {vue} numero={lieu.numero} />
        {:else if (lieu.vue === 'couvee' || lieu.vue === 'marchenoir' || (lieu.vue === 'reseau' && lieu.sorte === 'couvees')) && !moi.admin}
          <!-- Le camp de marché noir et les couvées : des outils de suivi réservés au compte de Preda. -->
          <p class="note">{t.reserve_admin}</p>
        {:else if lieu.vue === 'couvee'}
          <pages.couvee {vue} ruche={lieu.numero} />
        {:else if lieu.vue === 'marchenoir'}
          <pages.marchenoir {vue} />
        {:else if lieu.vue === 'reseau'}
          <pages.distribution {vue} sorte={lieu.sorte} />
        {:else if lieu.vue === 'infrastructures'}
          <pages.infrastructures {vue} />
        {:else if lieu.vue === 'gouvernement' && moi.gouvernement.length > 0}
          <!-- D1405 : la page de qui mène le Gouvernement ; D1412 : la planète s'y choisit. -->
          <pages.gouvernement {vue} />
        {:else if lieu.vue === 'gouvernement'}
          <p class="note">{textes.jeu.gouvernement.reserve}</p>
        {:else if lieu.vue === 'infrastructure'}
          <pages.infrastructure {vue} id={lieu.id} />
        {:else}
          <pages.dossier {vue} {moi} page={lieu.vue === 'dossier' ? lieu.page : undefined} />
        {/if}
      </main>

      {#if !ui.etroit}
        <!-- Le visiophone reste en place d'une page à l'autre (D524). -->
        <!-- Sur la carte, dans la rue d'une Métropole (D557) et sur les pages bâtiment (D561), il est posé sur
             la page, qui prend toute la largeur. -->
        <aside
          class="droite"
          class:dessus
          class:cachee={colonneCachee}
          class:bande
          class:colonne
          class:repliable
          bind:offsetHeight={hautVisio}
        >
          {#if colonneCachee}
            <!-- Repliée, la bande qui dépasse rouvre la colonne d'un clic. -->
            <!-- D915 (Preda : « quand j'ouvre et je ferme le visiophone, ça me déforme la page ») : repliée, la colonne ne
                 laisse plus dépasser des bouts de texte coupés ; un onglet « Visiophone » sur le bord droit la rouvre. -->
            <button class="rouvrir" onclick={deplierColonne} title={t.colonne.deplier} aria-label={t.colonne.deplier}>
              <span class="fl" aria-hidden="true">‹</span>
              <span class="mot">{t.colonne.onglet}</span>
              {#if nRapports > 0}<span class="compte-conseils neufs" title={nRapports === 1 ? t.cadre.rapport_un : remplir(t.cadre.rapports_n, { n: nRapports })}>{nRapports}</span>{/if}
              {#if nConseils > 0}<span class="compte-conseils" title={nConseils === 1 ? t.cadre.conseil_un : remplir(t.cadre.conseils_n, { n: nConseils })}>{nConseils}</span>{/if}
            </button>
          {/if}
          <!-- Ce que le joueur examine s'ouvre dans le visiophone, jamais ailleurs (D531). -->
          {#if lieu.vue === 'composant' && ui.selection && !(ui.selection.genre === 'objet' && ui.selection.objet === 'hexatag')}
            <Visio {vue} replier={replier}>{#if pages.fiche}<pages.fiche {vue} batiment={lieu.batiment} />{/if}</Visio>
          {:else if lieu.vue === 'flotte' && (ui.selection?.genre === 'equipement' || ui.selection?.genre === 'contenu' || ui.selection?.genre === 'installer' || ui.selection?.genre === 'soute' || ui.selection?.genre === 'vaisseau')}
            <Visio {vue} replier={replier}>{#if pages.fiche}<pages.fiche {vue} />{/if}</Visio>
          {:else if lieu.vue === 'metropole' && lieu.compagnie === 'comptoir' && !ui.selection}
            <!-- D748 (48) : au Comptoir, l'annonce se prépare dans le visiophone. -->
            <Visio {vue} replier={replier}><AnnonceComptoir {vue} /></Visio>
          {:else}
            <Visio {vue} replier={replier} />
            {#if lieu.vue === 'composant' && vue.etat.tutoriel >= TUTO.LIBRE}<Carnet {vue} />{/if}
          {/if}
        </aside>
      {/if}
    </div>

    {#if ui.etroit}
      <div class="bas-visio" bind:offsetHeight={hautBas}>
      {#if ui.selection?.genre === 'objet' && ui.selection.objet !== 'hexatag' && enMainPlie && !guide}
        <div class="en-main">
          <button class="deplier" onclick={() => (enMainPlie = false)}><span class="lab">{t.cadre.en_main}</span> {nomObjet(ui.selection.objet)} <span aria-hidden="true">▴</span></button>
          <button class="poser" onclick={() => selectionner(null)}>{t.cadre.reposer}</button>
        </div>
      {:else if ui.selection && !(ui.selection.genre === 'objet' && ui.selection.objet === 'hexatag')}
        <Visio {vue} compact>{#if pages.fiche}<pages.fiche {vue} batiment={lieu.vue === 'composant' ? lieu.batiment : null} />{/if}</Visio>
      {:else}
        <!-- D1509 : le résumé de la base montre déjà le combat à voir. -->
        <Visio {vue} compact sansRapports={lieu.vue === 'composant' && lieu.batiment === null} />
      {/if}
      </div>
      <BarreBas {lieu} {vue} />
      {#if radioOuverte}<Radio {vue} />{/if}
    {/if}

    <Replay />
    {#if arrivee}<Arrivee planete={jeu.planete} depuis={apresPrologue ? 2 : 0} fin={finirArrivee} />{/if}
    <FinChapitre />
    <Montee bas={ui.etroit ? hautBas : 0} />
    <GrandMoment />
    <BadgeObtenu />
    <Alerte />
    {#if ui.colon !== null}{#key ui.colon}<DossierColon pseudo={ui.colon} />{/key}{/if}

    <!-- D966 : les livraisons en cours, discrètement, en bas à droite (sur téléphone : dans le visiophone). -->
    <!-- D1359 : pas pendant la prise en main, où le visiophone les montre déjà (elle recouvrait ses boutons). -->
    {#if !ui.etroit && !guide}<Livraisons vue={jeu.vue} />{/if}

    {#if jeu.avis?.lien}
      <!-- D966 : un avis du journal mène où il parle (une position NNN : la carte s'y centre). -->
      {@const lien = jeu.avis.lien}
      <div class="avis lien" class:haut={!ui.etroit && !guide && jeu.vue.etat.commandes.length > 0} class:erreur={jeu.avis.genre === 'erreur'} aria-live="polite">
        {#if ui.etroit}
          <!-- D2041 : il surgit sous le doigt : seul son lien emmène, le reste laisse passer le geste. -->
          <span class="vers">{jeu.avis.texte} <button class="aller" onclick={() => { suivreLien(lien); jeu.avis = null; }}>{lien.libelle} ›</button></span>
        {:else}
          <button class="vers" onclick={() => { suivreLien(lien); jeu.avis = null; }}>{jeu.avis.texte} <span class="aller">{lien.libelle} ›</span></button>
        {/if}
        <button class="fermer" aria-label={t.annonces.fermer} onclick={() => (jeu.avis = null)}>✕</button>
      </div>
    {:else if jeu.avis?.danger}
      <button class="avis lien seul erreur" class:haut={!ui.etroit && !guide && jeu.vue.etat.commandes.length > 0} aria-live="polite" onclick={() => (jeu.avis = null)}>{jeu.avis.texte}</button>
    {:else if jeu.avis}
      <p class="avis" class:haut={!ui.etroit && !guide && jeu.vue.etat.commandes.length > 0} class:erreur={jeu.avis.genre === 'erreur'} role="status">{jeu.avis.texte}</p>
    {/if}
  {/if}
</div>

<style>
  .cadre {
    position: fixed;
    inset: 0;
    display: flex;
    flex-direction: column;
    /* « clip » et non « hidden » : rien ne doit pouvoir faire défiler le cadre lui-même. */
    overflow: hidden;
    overflow: clip;
    background: #02060e;
  }
  /* Tant que la Centrale est éteinte, la console est grise ; le bleu revient avec le courant. */
  .bas-visio {
    flex: none;
  }
  .cadre > :global(*) {
    transition: filter 1.6s ease;
  }
  .cadre.eteint > :global(*) {
    filter: grayscale(1) brightness(0.8);
  }
  /* D1360 : le courant revient. Deux creux seulement, pas de clignotement rapide. */
  @media (prefers-reduced-motion: no-preference) {
    .cadre.rallume > :global(*) {
      animation: courant 1.5s ease-out;
    }
    .cadre.rallume :global(.barre-noms .nom) {
      animation: allume 0.7s ease-out backwards;
      animation-delay: 0.3s;
    }
    .cadre.rallume :global(.barre-noms .fam-noms .nom + .nom) {
      animation-delay: 0.65s;
    }
    .cadre.rallume :global(.barre-noms .fam-noms + .fam-noms .nom) {
      animation-delay: 1s;
    }
    .cadre.rallume :global(.barre-noms .fam-noms + .fam-noms .nom + .nom) {
      animation-delay: 1.35s;
    }
  }
  @keyframes courant {
    0% {
      filter: grayscale(1) brightness(0.8);
    }
    22% {
      filter: grayscale(0.4) brightness(1.25);
    }
    40% {
      filter: grayscale(0.8) brightness(0.7);
    }
    100% {
      filter: grayscale(0) brightness(1);
    }
  }
  @keyframes allume {
    from {
      opacity: 0.12;
      background-color: rgba(67, 209, 255, 0);
    }
    45% {
      opacity: 1;
      background-color: rgba(67, 209, 255, 0.4);
    }
  }
  /* D1351 : l’arrivée cinématique garde ses couleurs. */
  .cadre.eteint > :global(.arrivee) {
    filter: none;
  }
  .fond {
    position: absolute;
    inset: -3%;
    width: 106%;
    height: 106%;
    object-fit: cover;
    animation: derive 60s ease-in-out infinite alternate;
  }
  /* D1309 : sur la carte Planète, le fond n'est vu qu'à travers le flou des colonnes : sa lente dérive y est arrêtée,
     sinon ce flou se recalcule à chaque image même quand la carte est immobile. */
  .sous-carte .fond {
    animation-play-state: paused;
  }
  @keyframes derive {
    to {
      transform: translate(-1.5%, -1.5%) scale(1.03);
    }
  }
  .voile {
    position: absolute;
    inset: 0;
    background: linear-gradient(180deg, rgba(2, 6, 14, 0.74), rgba(2, 6, 14, 0.84) 50%, rgba(2, 6, 14, 0.95));
  }

  /* D1571 : au milieu de l'écran partout ; téléphone couché, la grille le tassait en trois lignes dans le coin. */
  .attente {
    position: absolute;
    inset: 0;
    display: grid;
    place-content: center;
    font-size: 12px;
    color: #43d1ff;
    animation: pouls 1.4s ease-in-out infinite;
  }
  @keyframes pouls {
    50% {
      opacity: 0.35;
    }
  }
  /* D1519 : jamais ceux du replay, affiché par-dessus tout : « Passer » et « Continuer » restaient morts pendant la prise en main. */
  .attend-ia :global(button.btn:not(.parole button):not(.replay-defense button):not(.clignote)) {
    opacity: 0.4;
    filter: grayscale(0.6);
    pointer-events: none;
  }
  .panne {
    position: relative;
    margin: auto;
    width: min(92vw, 420px);
    display: flex;
    flex-direction: column;
    gap: 14px;
    padding: 24px;
    background: rgba(4, 10, 22, 0.78);
    border: 1px solid rgba(120, 190, 255, 0.16);
    backdrop-filter: blur(12px);
  }
  .fin .lab {
    color: #e0569a;
  }
  .panne h1 {
    font-size: 22px;
    letter-spacing: 4px;
  }

  .corps {
    position: relative;
    overflow-x: clip;
    flex: 1;
    min-height: 0;
    display: flex;
  }
  main {
    flex: 1;
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
    padding: 16px 14px 0 18px;
  }
  /* Métropole, dossier et téléphone : une page qui défile. */
  main.page {
    display: block;
    padding: 0;
    /* La bannière d'un bâtiment déborde à droite, sous le visiophone : jamais de défilement en largeur. */
    overflow-x: hidden;
    overflow-y: auto;
    overscroll-behavior: contain;
  }
  /* D1152 : les autres pages laissent à droite la place du visiophone replié (ou ouvert, pendant la prise en main). */
  main.sous-visio {
    padding-right: var(--place-visio, 286px);
  }
  /* La carte prend toute la largeur : le visiophone est posé dessus (maquette Planete). */
  main.carte {
    position: relative;
    /* Elle passe aussi sous la colonne des vues, transparente (Rail). */
    margin-left: -46px;
    padding: 0;
  }
  /* La rue d'une Métropole aussi : son image passe sous la colonne des vues (D557). */
  main.rue {
    margin-left: -46px;
    padding: 0;
  }
  /* D1508 : téléphone couché. Cinq barres empilées ne laissaient que 148 px de page sur 390 : les lieux passent dans une
     colonne à gauche, les vues dans une colonne à droite, sous les pouces. */
  .cadre.couche {
    display: grid;
    grid-template: auto minmax(0, 1fr) auto / calc(84px + env(safe-area-inset-left)) minmax(0, 1fr) calc(76px + env(safe-area-inset-right));
  }
  .couche > :global(header) {
    grid-area: 1 / 1 / 2 / -1;
  }
  .couche > .panne {
    grid-area: 1 / 1 / -1 / -1;
  }
  .couche > :global(.rangee) {
    grid-area: 2 / 1 / 4 / 2;
  }
  .couche > .corps,
  .couche > :global(.villes) {
    grid-area: 2 / 2 / 3 / 3;
  }
  .couche > .bas-visio {
    grid-area: 3 / 2 / 4 / 3;
    min-width: 0;
  }
  .couche > :global(nav.bas) {
    grid-area: 2 / 3 / 4 / 4;
  }
  /* Une seule ligne à dire (des rapports à lire…) : elle tient dans l'en-tête, à côté du portrait. */
  @media (min-width: 800px) {
    .couche > .bas-visio:has(:global(.visio > .a-lire:only-child)) {
      position: relative;
      z-index: 41;
      height: 45px;
      grid-area: 1 / 2 / 2 / 3;
      align-self: center;
      justify-self: end;
      width: max-content;
      max-width: 262px;
      overflow: hidden;
      white-space: nowrap;
    }
  }
  .etroit main.carte {
    margin-left: 0;
  }
  .droite {
    width: 284px;
    flex: none;
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 16px 14px 14px 0;
    overflow-y: auto;
  }

  /* D566 : la colonne repliable glisse vers la droite ; le bouton « Replier » est dans l'en-tête du visiophone (Visio). */
  .droite.repliable {
    position: relative;
    transition: margin-right 0.25s ease;
  }
  .droite.dessus {
    position: absolute;
    right: 0;
    top: 0;
    max-height: 100%;
    z-index: 4;
    pointer-events: none;
  }
  .droite.dessus > :global(*) {
    pointer-events: auto;
  }
  /* Repliée, elle ne dépasse plus que de 60 px : son contenu est caché (D915), seul l'onglet « Visiophone » se voit. */
  .droite.cachee {
    margin-right: -224px;
  }
  .droite.cachee > :global(:not(.rouvrir)) {
    visibility: hidden;
    pointer-events: none;
  }
  .corps.avec-bande {
    padding-right: 36px;
  }
  /* D1440 : la colonne entière, sur grand écran. */
  .corps.avec-colonne {
    padding-right: 340px;
  }
  .droite.colonne {
    width: 340px;
    height: 100%;
    gap: 0;
    padding: 0;
    background: rgba(4, 10, 22, 0.82);
    border-left: 1px solid rgba(120, 190, 255, 0.16);
    backdrop-filter: blur(12px);
    pointer-events: auto;
  }
  .droite.colonne > :global(*) {
    border-width: 0 0 1px;
    backdrop-filter: none;
  }
  .droite.cachee.bande {
    width: 36px;
    height: 100%;
    margin-right: 0;
    padding: 0;
    overflow: hidden;
    transition: none;
  }
  .droite.cachee.bande > :global(:not(.rouvrir)) {
    display: none;
  }
  .droite.cachee.bande .rouvrir {
    top: 0;
    width: 36px;
    height: 100%;
    border-width: 0 0 0 1px;
    background: rgba(2, 6, 14, 0.72);
  }
  .rouvrir {
    position: absolute;
    top: 16px;
    /* D1300 : contre le bord de la colonne, pour laisser voir la règle des lignes de la carte. */
    left: 0;
    z-index: 2;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    width: 34px;
    padding: 12px 0;
    border: 1px solid rgba(120, 190, 255, 0.3);
    background: rgba(4, 10, 22, 0.9);
    color: #c9dbef;
    cursor: pointer;
    pointer-events: auto;
  }
  .rouvrir:hover {
    border-color: #43d1ff;
    color: #43d1ff;
  }
  .rouvrir .fl {
    font-size: 16px;
    line-height: 1;
  }
  .rouvrir .mot {
    writing-mode: vertical-rl;
    font: 600 11px var(--titre);
    letter-spacing: 0.18em;
    text-transform: uppercase;
  }
  /* Compte rendu d'une action, sous la barre du haut. */
  .avis {
    position: absolute;
    /* Il passe au-dessus des boutons sans les bloquer. */
    pointer-events: none;
    /* V5 (1) : en bas de la colonne de droite, sur sa largeur, au-dessus de la barre d'inventaire ;
       il ne couvre plus la zone de travail. */
    bottom: 64px;
    right: 15px;
    z-index: 60;
    width: 268px;
    margin: 0;
    padding: 9px 16px;
    background: #040a16;
    border: 1px solid rgba(95, 224, 160, 0.5);
    color: #e8f3ff;
    font-size: 13px;
    box-shadow: 0 8px 30px rgba(0, 0, 0, 0.6);
  }
  .avis.haut {
    bottom: 100px;
  }
  .avis.lien {
    pointer-events: auto;
    display: flex;
    align-items: flex-start;
    gap: 6px;
    padding-right: 4px;
    text-align: left;
    font: inherit;
    font-size: 13px;
  }
  .avis.seul {
    cursor: pointer;
  }
  .avis .vers,
  .avis .fermer {
    border: 0;
    padding: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .avis .vers {
    flex: 1;
  }
  .avis .fermer {
    flex: none;
    width: 32px;
    height: 32px;
    margin: -6px 0;
    text-align: center;
  }
  /* D1432 : le bouton touché, le temps de la réponse. */
  .cadre :global(button.travaille) {
    animation: travaille 0.8s ease-in-out infinite;
  }
  @keyframes travaille {
    50% {
      opacity: 0.45;
    }
  }
  .compte-conseils {
    min-width: 18px;
    height: 18px;
    border-radius: 9px;
    background: #ffb547;
    color: #03101c;
    font: 11px/18px var(--mono);
    text-align: center;
  }
  /* D1448 : les rapports de combat pas encore ouverts. */
  .compte-conseils.neufs {
    background: #43d1ff;
  }
  /* D1432 : l'objet en main, en une ligne au-dessus de la barre du bas (téléphone). */
  .en-main {
    position: relative;
    z-index: 20;
    flex: none;
    display: flex;
    height: 44px;
    background: rgba(4, 10, 22, 0.97);
    border-top: 1px solid rgba(67, 209, 255, 0.45);
  }
  .en-main button {
    padding: 0 12px;
    border: 0;
    background: none;
    color: #e8f3ff;
    font: 600 13px var(--titre);
    text-align: left;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    cursor: pointer;
  }
  .en-main .deplier {
    flex: 1;
    min-width: 0;
  }
  .en-main .poser {
    flex: none;
    border-left: 1px solid rgba(120, 190, 255, 0.2);
    color: #43d1ff;
  }
  .avis .aller {
    color: #43d1ff;
    font: 700 11px var(--titre);
    letter-spacing: 1px;
    text-transform: uppercase;
    white-space: nowrap;
  }
  .avis.erreur {
    border-color: rgba(255, 181, 71, 0.5);
    color: #ffcf7a;
  }
  .etroit .avis {
    /* D2041 : sous les barres du haut, jamais sur la navigation, ni sur ce qu'on fait en bas (le panier, la fiche). */
    top: calc(124px + env(safe-area-inset-top));
    bottom: auto;
    right: auto;
    left: 50%;
    transform: translateX(-50%);
    width: max-content;
    max-width: min(92vw, 520px);
  }
  .couche .avis {
    top: 60px;
  }
  .etroit .avis.lien {
    pointer-events: none;
  }
  .etroit .avis.lien button,
  .etroit .avis.seul {
    pointer-events: auto;
  }
  .etroit .avis button.aller {
    min-height: 32px;
    padding: 0 6px;
    border: 0;
    background: none;
    cursor: pointer;
  }
  /* Au téléphone, un bouton se touche du doigt, sur toutes les pages (D1432) ; la classe en double passe avant leurs styles. */
  :global(.fd.etroit.etroit) :global(.btn) {
    min-height: 44px;
  }
</style>
