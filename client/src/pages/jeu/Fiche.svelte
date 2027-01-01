<script lang="ts">
  import { monnaie } from '../../lib/monnaie.svelte';
  // La fiche de ce qui est sélectionné (maquette : colonne de droite sur PC, « écran de bord » en
  // bas sur téléphone) : un objet de l'inventaire, un emplacement, une case de la Centrale, un
  // combustible, ou une amélioration à confirmer. C'est ici que se font poser, ranger, valider.
  import {
    agir,
    enStock,
    fiche,
    generationsEnStock,
    jeu,
    lot,
    descriptionObjet, lireKit, nomObjet, objetCompte,
    quantiteCourte, unites
  } from '../../lib/base.svelte';
  import {
    accepte,
    demande,
    apport,
    batimentsDuModule,
    capacitePiece,
    destination,
    effetObjet,
    etageDe,
    nomPose,
    placesDome,
    kgRobot,
    placesMaintenance,
    placesModules,
    PRODUCTION,
    RACINE,
    sorteDe,
  } from '../../lib/batiments';
  import { aCharger } from '../../lib/a-charger.svelte';
  import { colonieIci, deposer, imperdable } from '../../lib/depots';
  import { cheminBatiment, cheminFlotte } from '../../lib/ecrans';
  import { aller } from '../../lib/etat.svelte';
  import { debit, duree, mw, nombre, poids, rebours, remplir } from '../../lib/format';
  import { OBJET as MECHA, ouMonter } from '../../lib/excavation';
  import { arret, chargerMagasin, chargerSilo, gen, ligueDuMissile, magasin, placeMagasin, placeSilo } from '../../lib/missiles';
  import Icone from '../../lib/Icone.svelte';
  import {
    BATIMENTS,
    CATEGORIES,
    COMBUSTIBLES,
    COULEURS_GENERATION,
    dessinObjet,
    type Dessin,
    OUTIL_VIDE,
    OUTILS,
    PIECES,
    SIGNES,
  } from '../../lib/icones';
  import {
    coutAmelioration,
    croissance,
    rechargeVers,
    estA,
    flottesFormees,
    ficheEquipement,
    debitQuai,
    QUAI,
    ficheVaisseau,
    manquants,
    nomManque,
    melangePossible,
    niveauDe,
    nomFlotte,
    nomVaisseau,
    rangementDe,
    refusMontage,
    souteVehicule,
    stockageKg,
  } from '../../lib/flottes';
  import { ouvrirDefense } from '../../lib/combat.svelte';
  import { auPerimetre, enReserve, garde } from '../../lib/defense';
  import { BANNIERES, IMAGES, photoObjet, PHOTOS_PIECES } from '../../lib/images';
  import { type Appel, basculer, selectionner, type Sorte, ui } from '../../lib/interface.svelte';
  import { pret, TUTO, visio } from '../../lib/visio.svelte';
  import type { IdBatiment } from '../../types/IdBatiment';
  import Lien from '../../lib/Lien.svelte';
  import { VIEUX_STOCK, generationTourelle, lireTourelle } from '../../lib/tourelles';
  import textes from '../../textes/fr.json';
  import type { Action } from '../../types/Action';
  import type { Combustible } from '../../types/Combustible';
  import type { Outil } from '../../types/Outil';
  import type { Piece } from '../../types/Piece';
  import type { VueBase } from '../../types/VueBase';
  import { actif, auTravail, couleurForme, epuise, ficheEquipier, formeDe } from '../../lib/equipage';
  import Gains from './Gains.svelte';
  import Materiaux from './Materiaux.svelte';
  import Lot from './Lot.svelte';
  import { ouSUtilise, sertAFabriquer, usageObjet } from '../../lib/usages';
  import Puissance from './Puissance.svelte';
  import ReglagesEtage from './ReglagesEtage.svelte';
  import ReglagesNappe from './ReglagesNappe.svelte';
  import ReglagesAboEau from './ReglagesAboEau.svelte';
  import ReglagesSource from './ReglagesSource.svelte';
  import ModuleLigne from './ModuleLigne.svelte';

  // `batiment` : le bâtiment ouvert, qui décide de ce qu'on propose pour l'objet sélectionné.
  let { vue, batiment = null }: { vue: VueBase; batiment?: IdBatiment | null } = $props();
  const etape = $derived(vue.etat.tutoriel);
  const debut = $derived(etape < TUTO.LIBRE);
  /** Prise en main : les moments où les robots vont à la Foreuse. */
  const poseRobots = $derived(etape === TUTO.POSER_ROBOTS);

  const t = textes.jeu.fiche;
  const te = textes.jeu.equipage;
  const noms = textes.jeu.batiments;
  const categories: Record<string, string> = textes.jeu.categories;
  const blocages: Record<string, string> = textes.jeu.blocages;
  const generations = textes.jeu.generations;
  const catalogue = jeu.catalogue!;
  const regles = catalogue.centrale;

  const TOUS_OUTILS: Outil[] = ['regulateur', 'economiseur', 'refroidisseur'];
  const ICONE_SORTE: Record<Sorte, Dessin> = {
    robots: CATEGORIES.robot,
    baies: CATEGORIES.baie,
    personnel: CATEGORIES.personnel,
  };

  const s = $derived(ui.selection);
  const centrale = $derived(vue.etat.centrale);

  function fermer() {
    selectionner(null);
  }

  // --- Emplacements des bâtiments --------------------------------------------------------------

  function places(sorte: Sorte): number[] {
    if (sorte === 'robots') return vue.etat.foreuse.robots;
    if (sorte === 'baies') return vue.etat.commandement.baies;
    return vue.etat.commandement.personnel;
  }

  function actionPoser(sorte: Sorte, generation: number): Action {
    if (sorte === 'robots') return { type: 'poser_robot', generation };
    if (sorte === 'baies') return { type: 'poser_baie', generation };
    return { type: 'poser_androide', generation };
  }

  /** Emplacements encore libres pour cette sorte d'objets. */
  function placesLibres(sorte: Sorte): number {
    if (sorte === 'robots') return vue.places.robots - places('robots').length;
    // D1475 : les opérateurs et les baies de calcul se partagent les places du Commandement.
    return vue.places.personnel - places('personnel').length - places('baies').length;
  }
  /** D1630 : les ROBX et les baies plus anciens qu'un meilleur peut remplacer ; un robot loué reste où il est. */
  function plusAnciens(sorte: Sorte, generation: number): number[] {
    if (sorte === 'personnel') return [];
    const loues = (g: number) =>
      sorte !== 'robots'
        ? 0
        : (vue.etat.locations ?? []).reduce((n, l) => n + (l.loue.genre === 'robot' && l.loue.generation === g ? l.nombre : 0), 0);
    const poses = places(sorte);
    return Array.from({ length: Math.max(0, generation - 1) }, (_, i) => i + 1).flatMap((g) =>
      Array<number>(Math.max(0, poses.filter((x) => x === g).length - loues(g))).fill(g),
    );
  }
  /** Combien on peut en poser d'un coup, à une place libre ou à celle d'un plus ancien. */
  function posables(sorte: Sorte, generation: number): number {
    return Math.min(
      Math.max(0, placesLibres(sorte)) + plusAnciens(sorte, generation).length,
      Math.floor(enStock(`${RACINE[sorte]}_${generation}`)),
    );
  }
  /** D1323 : la fiche d'un ROBX (robx_1, robx_2), ou rien. */
  function ficheRobx(objet: string) {
    return /^robx_\d+$/.test(objet) ? catalogue.production.foreuse.robx[Number(objet.slice(5)) - 1] : undefined;
  }
  /** « 3 × ROBX Gen I », ou le nom seul. */
  function fois(nom: string, combien: number): string {
    return combien > 1 ? `${combien} × ${nom}` : nom;
  }

  async function poser(sorte: Sorte, generation: number, combien: number) {
    const actions: Action[] = Array(combien).fill(actionPoser(sorte, generation));
    await agir(lot(actions), remplir(t.pose, { nom: fois(nomPose(sorte, generation), combien) }));
  }

  /** Pose l'objet sélectionné ; la fiche se referme quand il n'en reste plus en stock. */
  async function poserObjet(objet: string, sorte: Sorte, generation: number, combien: number) {
    await poser(sorte, generation, combien);
    if (enStock(objet) < 1 - 1e-9) fermer();
  }
  /** Depuis le Chantier, des robots rejoignent l'équipe de maintenance (D533, D572). */
  async function affecterMaintenance(objet: string, combien: number) {
    const generation = Number(objet.slice(-1));
    const actions: Action[] = Array(combien).fill({ type: 'affecter_maintenance', generation });
    await agir(lot(actions), remplir(t.affecte, { nom: fois(nomObjet(objet), combien) }));
    if (enStock(objet) < 1 - 1e-9) fermer();
  }

  /** D1189 : un radar de l'Entrepôt va dans le Périmètre ; celui qui y était retourne à l'Entrepôt. */
  async function poserRadar(objet: string) {
    await agir({ type: 'poser_radar', objet }, remplir(t.radar_pose, { nom: nomObjet(objet) }));
    if (enStock(objet) < 1 - 1e-9) fermer();
  }
  async function retirerRadar(objet: string) {
    const fait = await agir({ type: 'retirer_radar' }, remplir(t.range, { nom: nomObjet(objet) }));
    if (fait) fermer();
  }
  /** D974 : des générateurs de bouclier de l'Entrepôt vont dans le Dôme. */
  async function poserGenerateurs(objet: string, combien: number) {
    const actions: Action[] = Array(combien).fill({ type: 'poser_generateur', objet });
    await agir(lot(actions), remplir(t.generateur_pose, { nom: fois(nomObjet(objet), combien) }));
    if (enReserve(vue, objet) < 1 - 1e-9) fermer();
  }
  async function retirerGenerateur(position: number, objet: string) {
    const fait = await agir({ type: 'retirer_generateur', position }, remplir(t.range, { nom: nomObjet(objet) }));
    if (fait) fermer();
  }
  /** D1816, D1817 : des missiles d'assaut vont au Lance-missiles, des contre-mesures dans le système du Périmètre. */
  async function chargerMissiles(objet: string, n: number, contre: boolean) {
    const charge = [{ objet, generation: 0, n }];
    const vers = contre ? textes.jeu.defense.contre : noms.lance_missiles.nom;
    if (await agir(contre ? chargerMagasin(charge) : chargerSilo(charge), remplir(t.charge_dans_fait, { nom: fois(nomObjet(objet), n), batiment: vers }))) {
      if (enStock(objet) < 1 - 1e-9) fermer();
    }
  }
  async function retirerContremesures(objet: string, quantite: number) {
    await agir({ type: 'retirer_contremesures', objet, quantite }, remplir(t.range, { nom: fois(nomObjet(objet), quantite) }));
    if (!(vue.etat.contremesures?.[objet] ?? 0)) fermer();
  }
  /** D1548 : un module de tir va sur une ligne du Périmètre. */
  const cpuLibres = $derived(Math.max(0, vue.bilan.cpu_total - vue.bilan.cpu_utilise + vue.bilan.robots_actifs));
  async function poserModuleTir(ligne: number, objet: string) {
    if (await agir({ type: 'poser_module_tir', ligne, objet }, remplir(textes.jeu.defense.module_pose, { nom: nomObjet(objet), n: ligne + 1 }))) fermer();
  }
  /** Des tourelles de l'Entrepôt vont au Périmètre (D545). */
  /** D1551 : les lignes du Périmètre qui ont de la place ; à plusieurs, on choisit la sienne. */
  const lignesOuvertes = $derived(vue.places.perimetre.flatMap((l, n) => (Math.min(l.places, l.socles) > l.tourelles.length ? [{ n, libres: Math.min(l.places, l.socles) - l.tourelles.length }] : [])));
  let ligneVoulue = $state<number | null>(null);
  const ligneVisee = $derived(lignesOuvertes.find((l) => l.n === ligneVoulue) ?? lignesOuvertes[0] ?? null);
  async function poserTourelles(objet: string, combien: number) {
    const actions: Action[] = Array(combien).fill({ type: 'poser_tourelle', objet, ...(ligneVisee ? { ligne: ligneVisee.n } : {}) });
    await agir(lot(actions), remplir(vue.etat.tranchees.ouvertes ? t.au_montage : t.pose, { nom: fois(nomObjet(objet), combien) }));
    if (enReserve(vue, objet) < 1 - 1e-9) fermer();
  }
  async function chargerRaffinerie(kg: number) {
    // D2006 : le premier lot sort aussitôt : l'avis dit ce qu'il a donné, au lieu de laisser une Raffinerie vide.
    const premier = vue.etat.tutoriel === TUTO.RAFFINER;
    const [exotique, ...autres] = catalogue.production.raffinerie.sortie.filter((s) => s.objet !== 'scories');
    const lot1 = { nom: nomObjet(exotique.objet), kg: poids(kg * exotique.part), reste: poids(kg * autres.reduce((n, s) => n + s.part, 0)) };
    if (await agir({ type: 'charger_raffinerie', kg }, premier ? remplir(t.premier_lot, lot1) : remplir(t.charge_fait, { kg: poids(kg) }))) fermer();
  }
  /** Des scories pour le Recycleur (D552) : elles vont dans son stockage. */
  async function chargerRecycleur(kg: number) {
    if (await agir({ type: 'charger_recycleur', kg }, remplir(t.donne_recycleur, { kg: poids(kg) }))) fermer();
  }
  /** D572 : charger un objet dans le stockage d'un bâtiment de production. */
  async function chargerDans(id: IdBatiment, objet: string, quantite: number) {
    const fait = await agir(
      { type: 'charger', batiment: id, objet, quantite },
      remplir(t.charge_dans_fait, { nom: fois(nomObjet(objet), quantite), batiment: noms[id].nom }),
    );
    if (fait && enStock(objet) < 1 - 1e-9) fermer();
  }
  /** D1746 : les munitions d'une famille de tourelles (pas celles des bastions du front). */
  const estMunition = (objet: string) => catalogue.flottes.tourelles.famille.some((f) => objet === `munitions_${f.id}`);
  /** D1746 : ce qui se monte sur un véhicule ou s'y tire : sa fiche mène au Quai, où il arrive coché (B-ENT3). */
  const pourVehicule = (objet: string) =>
    fiche(objet)?.categorie === 'vehicule' ||
    lireTourelle(catalogue, objet) !== null ||
    estMunition(objet) ||
    // D2019 : une baie de calcul, un androïde, une cellule : ce qu'un équipement de véhicule prend.
    catalogue.flottes.equipement.some((e) => !e.unite && !fiche(objet)?.liquide && e.accepte.includes(objet));
  const flotteIci = $derived(flottesFormees(vue).some((f) => estA(f.flotte, vue.base)));
  function versQuai(objet: string) {
    aCharger.objets = [objet];
    fermer();
    aller(cheminBatiment('quai'));
  }
  /** D572 : poser un module dans son bâtiment. */
  async function poserModule(id: IdBatiment, objet: string) {
    if (await agir({ type: 'poser_module', batiment: id, objet }, remplir(t.pose, { nom: nomObjet(objet) }))) fermer();
  }
  // --- Ce qui est posé dans un emplacement (D575) -------------------------------------------------
  // Un objet en place ne se retire jamais d'un bouton dans son emplacement : on clique l'emplacement,
  // et c'est ici, dans la fiche, que se trouve « Retirer vers l'Entrepôt ».
  async function retirerTourelle(position: number, objet: string) {
    const fait = await agir({ type: 'retirer_tourelle', position }, remplir(vue.etat.tranchees.ouvertes ? t.au_demontage : t.range, { nom: nomObjet(objet) }));
    if (fait) fermer();
  }
  async function retirerModuleTir(ligne: number, objet: string) {
    if (await agir({ type: 'retirer_module_tir', ligne }, remplir(t.range, { nom: nomObjet(objet) }))) fermer();
  }
  async function retirerModule(id: IdBatiment, objet: string) {
    const fait = await agir({ type: 'retirer_module', batiment: id, objet }, remplir(t.range, { nom: nomObjet(objet) }));
    if (fait) fermer();
  }
  async function retirerMaintenance(combien: number) {
    const fait = await agir(
      lot(Array(combien).fill({ type: 'retirer_maintenance' })),
      remplir(t.range, { nom: fois(nomObjet(`robx_${vue.etat.commandement.maintenance.at(-1) ?? 1}`), combien) }),
    );
    if (fait && vue.etat.commandement.maintenance.length === 0) fermer();
  }
  const tm = textes.jeu.tutoriel.maintenance;
  /** D546, D575 : ce qui est rangé dans un équipement de véhicule repart dans la soute de sa flotte. */
  /** Allumer ou couper la compétence d'un équipier (D609). */
  async function basculerEquipier(equipier: string, allume: boolean) {
    const f = ficheEquipier(catalogue, equipier);
    const nom = f ? textes.jeu.equipage.competences[f.competence] : '';
    await agir(
      { type: 'equipage', equipier, actif: allume },
      remplir(allume ? te.allumer : te.couper, { competence: nom.toLowerCase() }),
    );
  }

  /** D968 : passer l'objet au stockage d'un autre véhicule de la même flotte, sans la soute. */
  async function passerContenu(flotte: number, position: number, id: string, objet: string, vers: number) {
    const v = vue.etat.flottes[flotte]?.vaisseaux[vers];
    await agir(
      { type: 'transferer_contenu', flotte, position, equipement: id, objet, vers },
      remplir(textes.jeu.stockage.passe, { nom: nomObjet(objet), vehicule: v ? nomVaisseau(v) : '' }),
    );
  }
  async function sortirContenu(flotte: number, position: number, id: string, objet: string) {
    const fait = await agir(
      { type: 'retirer_contenu', flotte, position, equipement: id, objet },
      remplir(textes.jeu.vehicule.demonte, { nom: nomObjet(objet) }),
    );
    if (fait) fermer();
  }

  /** La place libre dans le stockage d'un bâtiment, en kg. */
  function placeDans(id: IdBatiment): number {
    const entier = vue.batiments.find((b) => b.id === id)?.stockage;
    const s = entier?.entree ?? entier;
    return s ? Math.max(0, s.capacite_kg - s.poids_kg) : 0;
  }

  async function ranger(sorte: Sorte, generation: number, combien: number) {
    // Du dernier au premier : retirer une place ne décale pas celles qui restent à retirer.
    const positions = places(sorte)
      .flatMap((occupant, position) => (occupant === generation ? [position] : []))
      .reverse()
      .slice(0, combien);
    if (positions.length === 0) return;
    const actions = positions.map((position): Action => {
      if (sorte === 'robots') return { type: 'retirer_robot', position };
      return sorte === 'baies' ? { type: 'retirer_baie', position } : { type: 'retirer_androide', position };
    });
    const fait = await agir(lot(actions), remplir(t.range, { nom: fois(nomPose(sorte, generation), positions.length) }));
    if (fait && !places(sorte).includes(generation)) fermer();
  }

  // --- Objet de l'inventaire -------------------------------------------------------------------

  function capacite(piece: Piece, generation: number): string {
    return capacitePiece(catalogue, piece, generation);
  }
  function effet(objet: string): string {
    return effetObjet(catalogue, objet);
  }


  async function chargerCombustible(combustible: Combustible) {
    const reserve = enStock(combustible);
    if (reserve <= 0) return;
    await agir({ type: 'ajouter_combustible', combustible, kg: reserve }, textes.jeu.centrale.charge_fait);
  }

  const emplacementLibre = $derived(centrale.outils.indexOf(null));

  // --- Centrale --------------------------------------------------------------------------------

  const outilsDisponibles = $derived(
    TOUS_OUTILS.filter((outil) => enStock(outil) >= 1 && !centrale.outils.includes(outil)),
  );

  /** D884 : la pièce de ligne qu'est un objet (pompe_1 → pompe, Gen I), s'il en est une. */
  function pieceDeLigne(objet: string): { piece: Piece; generation: number } | null {
    const m = /^(pompe|chaudiere|turbine)_(\d+)$/.exec(objet);
    return m ? { piece: m[1] as Piece, generation: Number(m[2]) } : null;
  }
  /** D885 : pour chaque ligne qui a une place libre à cet étage, la première (et l'attente d'une installation en cours). */
  function placesLibresCentrale(piece: Piece): { ligne: number; place: number; attente: number }[] {
    const libres: { ligne: number; place: number; attente: number }[] = [];
    for (const [ligne, l] of centrale.lignes.entries()) {
      const etage = etageDe(l, piece);
      for (let place = 0; place < vue.centrale.emplacements_etage; place++) {
        if ((etage[place] ?? null) === null) {
          libres.push({ ligne, place, attente: l.fin_installation - vue.maintenant });
          break;
        }
      }
    }
    return libres;
  }

  async function poserPiece(ligne: number, piece: Piece, place: number, generation: number) {
    await agir({ type: 'poser_equipement', ligne, piece, place, generation }, textes.jeu.centrale.pose);
  }

  // --- Ordre des combustibles : une ligne, ou les réglages généraux (D537) -----------------------

  function reglerCombustibles(ligne: number | null, ordre: Combustible[] | null) {
    if (ligne === null) {
      if (ordre) void agir({ type: 'ordre_combustibles', ordre });
    } else {
      void agir({ type: 'combustibles_ligne', ligne, ...(ordre ? { ordre } : {}) });
    }
  }
  function deplacer(ligne: number | null, actuel: Combustible[], position: number, sens: -1 | 1) {
    const ordre = [...actuel];
    [ordre[position], ordre[position + sens]] = [ordre[position + sens], ordre[position]];
    reglerCombustibles(ligne, ordre);
  }

  // --- Vaisseaux : actifs au Spatioport, désactivés à l'Entrepôt (D537) --------------------------

  const th = textes.jeu.hangar;
  const tmat = textes.jeu.materiaux;
  const vaisseauxRanges = $derived(
    catalogue.objets.objet.filter((o) => o.categorie === 'vaisseau' && enStock(o.id) >= 1 - 1e-9),
  );
  async function activer(objet: string) {
    const fait = await agir({ type: 'activer_vaisseau', objet }, remplir(th.active, { nom: nomObjet(objet) }));
    if (fait) fermer();
  }
  /** D1151 : les flottes où mettre un véhicule du Spatioport : celles qui sont à la base et l'acceptent (terre ou air), puis
   *  la première place de flotte libre (la former). La formation passe par cette fiche, jamais par une case vide. */
  function ciblesFlotte(position: number): { numero: number; existe: boolean; possible: boolean }[] {
    const v = vue.etat.hangar[position];
    if (!v) return [];
    const liste: { numero: number; existe: boolean; possible: boolean }[] = [];
    let libreVue = false;
    for (let numero = 0; numero < Math.max(1, vue.places.flottes); numero++) {
      const f = vue.etat.flottes[numero];
      if (f && f.vaisseaux.length > 0) {
        liste.push({ numero, existe: true, possible: enFlotte < vue.places.en_flotte && estA(f, vue.base) && melangePossible([...f.vaisseaux, v]) });
      } else if (!libreVue) {
        libreVue = true;
        liste.push({ numero, existe: false, possible: enFlotte < vue.places.en_flotte });
      }
    }
    // Pendant la prise en main, seulement la formation de la première flotte.
    return etape >= TUTO.LIBRE ? liste : liste.filter((c) => c.numero === 0 && etape === TUTO.FORMER_FLOTTE);
  }
  /** D1475 : autant de véhicules en flotte que le Spatioport a de places ; ceux qu'il range n'y comptent pas. */
  const enFlotte = $derived(vue.etat.flottes.reduce((n, f) => n + f.vaisseaux.length, 0));
  /** D1475 : les véhicules à quai dont celui du Spatioport peut prendre la place. */
  function remplacables(hangar: number): { flotte: number; position: number; nom: string }[] {
    const v = vue.etat.hangar[hangar];
    if (!v || etape < TUTO.LIBRE) return [];
    return vue.etat.flottes.flatMap((f, flotte) =>
      estA(f, vue.base)
        ? f.vaisseaux.flatMap((autre, position) =>
            melangePossible(f.vaisseaux.map((x, i) => (i === position ? v : x)))
              ? [{ flotte, position, nom: f.vaisseaux.length > 1 ? `${nomVaisseau(autre)} ${position + 1}` : nomVaisseau(autre) }]
              : [],
          )
        : [],
    );
  }
  async function echanger(flotte: number, position: number, hangar: number, nom: string) {
    const v = vue.etat.hangar[hangar];
    if (await agir({ type: 'echanger_vaisseau', flotte, position, hangar }, remplir(th.echange, { nom: v ? nomVaisseau(v) : '', autre: nom }))) {
      fermer();
      aller(cheminFlotte(flotte));
    }
  }
  async function mettreEnFlotte(numero: number, position: number, objet: string) {
    const fait = await agir({ type: 'former_flotte', flotte: numero, position }, remplir(textes.jeu.flotte.formee, { nom: nomObjet(objet) }));
    if (fait) {
      fermer();
      // D1353 : la flotte formée s’ouvre tout de suite (son résumé, là où l’IA enchaîne pendant la prise en main).
      aller(cheminFlotte(numero));
    }
  }
  async function desactiver(position: number, objet: string) {
    const fait = await agir({ type: 'desactiver_vaisseau', position }, remplir(th.desactive, { nom: nomObjet(objet) }));
    if (fait) fermer();
  }
  async function retirerPiece(ligne: number, piece: Piece, place: number) {
    // D913 : la case vidée n'a plus rien à proposer : la fiche se ferme.
    if (await agir({ type: 'retirer_equipement', ligne, piece, place }, textes.jeu.centrale.retire)) fermer();
  }
  async function poserOutil(emplacement: number, outil: Outil) {
    await agir({ type: 'poser_outil', emplacement, outil }, textes.jeu.centrale.pose);
  }
  async function retirerOutil(emplacement: number) {
    await agir({ type: 'retirer_outil', emplacement }, textes.jeu.centrale.retire);
  }

  const tc = textes.jeu.centrale;

  // --- Travaux ---------------------------------------------------------------------------------

  const chantier = $derived(s?.genre === 'travaux' ? (vue.batiments.find((x) => x.id === s.batiment) ?? null) : null);

  // --- Équipement d'un véhicule (D548) -------------------------------------------------------------
  const equipement = $derived(
    s?.genre === 'equipement' ? (vue.etat.flottes[s.flotte]?.vaisseaux[s.position] ?? null) : null,
  );
  async function ameliorerEquipement(flotte: number, position: number, id: string, niveau: number) {
    const nomEmplacement = id === 'soute' ? textes.jeu.vehicule.soute : nomObjet(id);
    await agir(
      { type: 'ameliorer_equipement', flotte, position, equipement: id },
      remplir(textes.jeu.vehicule.ameliore, { nom: nomEmplacement, n: niveau + 1 }),
    );
  }
  const flotteALaBase = (n: number) => !!vue.etat.flottes[n] && !!vue.base && estA(vue.etat.flottes[n], vue.base) && vue.etat.flottes[n].trajet === null;
  /** D1606 : les kits de l'Entrepôt qui mettraient cet emplacement plus haut, du plus haut au plus bas ; à la base. */
  function kitsPour(flotte: number, id: string, niveau: number): string[] {
    const f = vue.etat.flottes[flotte];
    if (!f || !vue.base || !estA(f, vue.base)) return [];
    return Object.keys(vue.etat.entrepot)
      .map((o): [string, ReturnType<typeof lireKit>] => [o, lireKit(o)])
      .filter(([o, k]) => k !== null && k.equipement === id && k.niveau > niveau && enStock(o) >= 1)
      .sort((a, b) => b[1]!.niveau - a[1]!.niveau)
      .slice(0, 4)
      .map(([o]) => o);
  }
  async function poserKit(flotte: number, position: number, kit: string) {
    await agir({ type: 'poser_kit', flotte, position, kit }, remplir(textes.jeu.kits.pose, { nom: nomObjet(kit) }));
  }
  // --- D969 : installer ou activer une pièce de la soute -----------------------------------------------
  // --- Jeter de la soute (D1438, Preda : « cliquer sur les items dans mon stockage pour décider de quoi jeter ») ---
  function aBord(flotte: number, position: number | null, objet: string): number {
    const f = vue.etat.flottes[flotte];
    return (position === null ? f?.soute[objet] : f?.vaisseaux[position]?.soute?.[objet]) ?? 0;
  }
  /** Des déchets ne se jettent que dans la nature (D640). */
  function ouJeter(flotte: number, objet: string): boolean {
    const f = vue.etat.flottes[flotte];
    if (!f || !catalogue.recyclage.enleve.includes(objet)) return true;
    return ![vue.base, catalogue.carte.capitale, ...Object.values(catalogue.carte.villes)].some((l) => l && estA(f, l));
  }
  /** D1747 (Preda, 24/12 : « jeter doit demander une confirmation ») : la quantité à confirmer, pour cette fiche seulement. */
  let aJeter = $state<{ cle: string; quantite: number } | null>(null);
  $effect(() => {
    void s;
    aJeter = null;
  });
  async function jeterObjet(flotte: number, position: number | null, objet: string, quantite: number) {
    const fait = await agir(
      { type: 'jeter_objet', flotte, objet, quantite, ...(position === null ? {} : { position }) },
      remplir(textes.jeu.vehicule.jete, { nom: nomObjet(objet) }),
    );
    if (fait && aBord(flotte, position, objet) <= 0) fermer();
  }

  const aInstaller = $derived(
    s?.genre === 'installer' ? (vue.etat.flottes[s.flotte]?.vaisseaux[s.position] ?? null) : null,
  );
  async function installerPiece(flotte: number, position: number, objet: string, dans: string | null) {
    const fait = await agir(
      { type: 'monter_equipement', flotte, position, objet },
      dans
        ? remplir(textes.jeu.vehicule.range, { nom: nomObjet(objet), dans: nomObjet(dans) })
        : remplir(textes.jeu.vehicule.monte, { nom: nomObjet(objet) }),
    );
    if (fait) fermer();
  }
  /** D969 : la recharge qui suivra l'amélioration de cet emplacement (secondes réelles). D979 : l'Atelier l'accélère. */
  function rechargeApres(v: NonNullable<typeof equipement>, id: string): number {
    const atteint = Math.max(1, niveauDe(v, id)) + 1;
    // D1328 : le Spatioport (et non plus l'Atelier, retiré de la colonie) accélère les améliorations des véhicules.
    const atelier = vue.batiments.find((b) => b.id === 'spatioport' && b.connecte)?.niveau ?? 0;
    const vitesse = Math.max(1e-9, 1 + atelier * catalogue.batiments.regles.atelier_vitesse_par_niveau);
    return etape < TUTO.LIBRE && niveauDe(v, id) === 0 ? 0 : Math.round(rechargeVers(atteint) / vitesse);
  }
  async function demonterEquipement(flotte: number, position: number, id: string) {
    const fait = await agir(
      { type: 'demonter_equipement', flotte, position, objet: id },
      remplir(textes.jeu.vehicule.demonte, { nom: nomObjet(id) }),
    );
    if (fait) fermer();
  }

  /** D1625 : les matériaux mis de côté pour le prochain niveau de ce bâtiment. */
  const preparation = $derived(vue.etat.preparations?.find((p) => p.batiment === chantier?.id) ?? null);
  const materiaux = $derived(
    (chantier?.amelioration?.materiaux ?? []).map((m) => ({ ...m, a: (vue.etat.entrepot[m.objet] ?? 0) + (preparation?.mis[m.objet] ?? 0) })),
  );
  const incomplet = $derived(materiaux.some((m) => m.a + 1e-6 < m.quantite));

  async function ameliorer() {
    if (!chantier) return;
    // D1464 : la carte du niveau gagné (Montee) remplace le message.
    const fait = await agir({ type: 'ameliorer', batiment: chantier.id });
    if (fait) fermer();
  }
  // D855 : les bâtiments en kit.
  const kitDe = (id: IdBatiment) => catalogue.batiments.batiment.find((b) => b.id === id)?.objet;
  const kitPour = (objet: string) => catalogue.batiments.batiment.find((b) => b.objet === objet)?.id;
  async function installer(objet: string, id: IdBatiment) {
    const fait = await agir({ type: 'installer_batiment', objet }, remplir(t.installe, { nom: noms[id].nom }));
    if (fait) fermer();
  }
  async function desinstaller(id: IdBatiment) {
    const fait = await agir({ type: 'desinstaller_batiment', batiment: id }, remplir(t.desinstalle, { nom: noms[id].nom }));
    if (fait) fermer();
  }
  async function retrograder() {
    if (!chantier) return;
    const fait = await agir(
      { type: 'retrograder', batiment: chantier.id },
      remplir(t.retrograde, { nom: noms[chantier.id].nom, n: chantier.niveau - 1 }),
    );
    if (fait) fermer();
  }

  const titre = $derived(
    s === null
      ? ''
      : s.genre === 'travaux'
        ? s.sens === 1
          ? t.titre_ameliorer
          : t.titre_retrograder
        : s.genre === 'libre'
          ? t.titre_libre
          : s.genre === 'objet'
            ? t.titre_objet
            : s.genre === 'puissance'
              ? t.titre_puissance
              : s.genre === 'etage'
                ? tc.sources.titre
                : s.genre === 'source'
                  ? textes.jeu.mine.titre_reglages
                : s.genre === 'module_ligne'
                  ? textes.jeu.modules_ligne.titre
                : s.genre === 'nappe'
                  ? tc.abos.nappe
                : s.genre === 'abo_eau'
                  ? tc.abos.eau
              : s.genre === 'combustibles'
                ? t.titre_combustibles
                : s.genre === 'equipement'
                  ? t.titre_equipement
                : s.genre === 'module_tir'
                  ? textes.jeu.defense.module
                : s.genre === 'generateur'
                  ? t.titre_generateur
                : s.genre === 'radar'
                  ? t.titre_radar
                : s.genre === 'contremesure'
                  ? textes.jeu.defense.contre
                : s.genre === 'munition'
                  ? textes.jeu.stockage.munitions
                : s.genre === 'soute'
                  ? textes.jeu.vehicule.soute
                : s.genre === 'installer'
                  ? ficheEquipement(s.objet)
                    ? t.titre_installer
                    : t.titre_activer
                  : t.titre_place,
  );

  // --- L'appel du visiophone (D550) --------------------------------------------------------------
  // Ce que le joueur a cliqué « appelle » : son illustration prend l'écran du visiophone, avec son
  // nom et ce qu'il est. La fiche, dessous, ne garde que la description, les chiffres et les actions.
  const entete = $derived.by((): Appel | null => {
    if (s === null) return null;
    const cle = JSON.stringify(s);
    const a = (dessin: Dessin, nom: string, sous: string, couleur?: string, photo?: string): Appel => ({
      cle,
      trace: dessin.trace,
      couleur: couleur ?? dessin.couleur,
      nom,
      sous,
      photo,
    });
    switch (s.genre) {
      case 'objet': {
        const categorie = fiche(s.objet)?.categorie ?? '';
        return a(dessinObjet(s.objet, categorie), nomObjet(s.objet), categories[categorie] ?? categorie, undefined, photoObjet(s.objet));
      }
      case 'libre':
        return a({ trace: SIGNES.plus, couleur: '#8fb0d3' }, t.titre_libre, t.titre_place);
      case 'pose': {
        const n = places(s.sorte).filter((generation) => generation === s.generation).length;
        return a(
          ICONE_SORTE[s.sorte],
          nomPose(s.sorte, s.generation),
          n > 1 ? remplir(t.en_place_n, { n }) : t.en_place,
          COULEURS_GENERATION[s.generation],
          photoObjet(`${RACINE[s.sorte]}_${s.generation}`),
        );
      }
      case 'piece': {
        const ligne = centrale.lignes[s.ligne];
        const actuelle = ligne ? (etageDe(ligne, s.piece)[s.place] ?? null) : null;
        const ou =
          vue.centrale.emplacements_etage > 1
            ? remplir(t.ligne_place, { n: s.ligne + 1, k: s.place + 1 })
            : remplir(t.ligne_n, { n: s.ligne + 1 });
        return a(PIECES[s.piece], nomObjet(s.piece), ou, actuelle === null ? '#5c7a9c' : undefined, PHOTOS_PIECES[s.piece]);
      }
      case 'outil': {
        const actuel = centrale.outils[s.emplacement] ?? null;
        const sous = remplir(t.emplacement_n, { n: s.emplacement + 1 });
        return actuel === null
          ? a({ trace: OUTIL_VIDE, couleur: '#5c7a9c' }, t.outil_libre, sous)
          : a(OUTILS[actuel], nomObjet(actuel), sous, undefined, photoObjet(actuel));
      }
      case 'combustible':
        return a(COMBUSTIBLES[s.combustible], nomObjet(s.combustible), categories.combustible, undefined, photoObjet(s.combustible));
      case 'combustibles':
        return a(BATIMENTS.centrale, t.titre_combustibles, s.ligne === null ? tc.reglages_generaux : remplir(t.ligne_n, { n: s.ligne + 1 }), undefined, BANNIERES.centrale);
      case 'puissance':
        return a(BATIMENTS.centrale, t.titre_puissance, tc.reglages_generaux, undefined, BANNIERES.centrale);
      case 'source':
        return a(BATIMENTS.foreuse, noms.foreuse.nom, remplir(t.ligne_n, { n: s.ligne + 1 }), undefined, BANNIERES.foreuse);
      case 'module_ligne': {
        const objet = s.batiment === 'foreuse' ? catalogue.production.modules_ligne.vidage : catalogue.production.modules_ligne.ravitaillement;
        return a(dessinObjet(objet, 'module'), nomObjet(objet), `${noms[s.batiment].nom} · ${remplir(t.ligne_n, { n: s.ligne + 1 })}`, undefined, photoObjet(objet));
      }
      case 'nappe':
        return a(PIECES.pompe, tc.abos.nappe, remplir(t.ligne_n, { n: s.ligne + 1 }), undefined, PHOTOS_PIECES.pompe);
      case 'abo_eau':
        return a(PIECES.pompe, tc.abos.eau, remplir(t.ligne_n, { n: s.ligne + 1 }), undefined, PHOTOS_PIECES.pompe);
      case 'etage':
        return a(PIECES[s.piece], tc.etages[s.piece], remplir(t.ligne_n, { n: s.ligne + 1 }), undefined, PHOTOS_PIECES[s.piece]);
      case 'vaisseau': {
        const v = s.position === null ? null : (vue.etat.hangar[s.position] ?? null);
        if (v === null) return a({ trace: SIGNES.plus, couleur: '#8fb0d3' }, t.titre_libre, th.titre ?? '');
        return a(dessinObjet(v.modele, 'vaisseau'), nomObjet(v.modele), manquants(v).length > 0 ? th.carcasse : th.actif, undefined, photoObjet(v.modele));
      }
      case 'travaux':
        return a(
          BATIMENTS[s.batiment],
          noms[s.batiment].nom,
          chantier ? remplir(t.passage, { de: chantier.niveau, a: chantier.niveau + s.sens }) : '',
          undefined,
          BANNIERES[s.batiment],
        );
      case 'radar': {
        const objet = vue.etat.radar_perimetre ?? 'radar_perimetre_1';
        return a(dessinObjet(objet, 'defense'), nomObjet(objet), t.titre_radar, undefined, photoObjet(objet));
      }
      case 'contremesure':
        return a(dessinObjet(s.objet, 'munition'), nomObjet(s.objet), textes.jeu.defense.contre, undefined, photoObjet(s.objet));
      case 'munition':
        return a(dessinObjet(s.objet, 'munition'), nomObjet(s.objet), noms.perimetre.nom, undefined, photoObjet(s.objet));
      case 'generateur': {
        const objet = (vue.etat.dome ?? [])[s.position] ?? 'gen_bouclier_1';
        return a(dessinObjet(objet, 'defense'), nomObjet(objet), remplir(t.emplacement_n, { n: s.position + 1 }), undefined, photoObjet(objet));
      }
      case 'module_tir': {
        const objet = vue.etat.modules_tir[s.ligne] ?? catalogue.production.perimetre.module[0].id;
        return a(dessinObjet(objet, 'module'), nomObjet(objet), remplir(t.ligne_n, { n: s.ligne + 1 }), undefined, photoObjet(objet));
      }
      case 'tourelle': {
        const objet = vue.etat.tourelles[s.position] ?? VIEUX_STOCK;
        const generation = generationTourelle(objet);
        return a(dessinObjet(objet, 'defense'), nomObjet(objet), remplir(t.ligne_n, { n: vue.places.perimetre.findIndex((l) => l.tourelles.includes(s.position)) + 1 }), COULEURS_GENERATION[generation], photoObjet(objet));
      }
      case 'module':
        return a(dessinObjet(s.objet, 'module'), nomObjet(s.objet), noms[s.batiment].nom, undefined, photoObjet(s.objet));
      case 'maintenance': {
        const n = vue.etat.commandement.maintenance.length;
        return a(CATEGORIES.robot, tm.titre, remplir(n === 1 ? tm.robots_un : tm.robots, { n }), undefined, photoObjet('robx_1'));
      }
      case 'contenu': {
        const v = vue.etat.flottes[s.flotte]?.vaisseaux[s.position];
        return a(
          dessinObjet(s.objet, fiche(s.objet)?.categorie ?? ''),
          nomObjet(s.objet),
          v ? remplir(t.contenu_de, { equipement: nomObjet(s.equipement), vehicule: nomObjet(v.modele) }) : '',
          undefined,
          photoObjet(s.objet),
        );
      }
      case 'installer': {
        const v = vue.etat.flottes[s.flotte]?.vaisseaux[s.position];
        return a(
          dessinObjet(s.objet, fiche(s.objet)?.categorie ?? ''),
          nomObjet(s.objet),
          v ? remplir(t.equipement_role, { vehicule: nomVaisseau(v) }) : '',
          undefined,
          photoObjet(s.objet),
        );
      }
      case 'soute': {
        const v = s.position === null ? null : vue.etat.flottes[s.flotte]?.vaisseaux[s.position];
        return a(dessinObjet(s.objet, fiche(s.objet)?.categorie ?? ''), nomObjet(s.objet), v ? nomVaisseau(v) : nomFlotte(vue, s.flotte), undefined, photoObjet(s.objet));
      }
      case 'equipement': {
        const id = s.equipement;
        const v = equipement;
        return a(
          id === 'soute' ? dessinObjet('soute', 'vaisseau') : dessinObjet(id, fiche(id)?.categorie ?? ''),
          id === 'soute' ? textes.jeu.vehicule.soute : nomObjet(id),
          v ? remplir(t.equipement_role, { vehicule: nomObjet(v.modele) }) : '',
          undefined,
          id === 'soute' ? IMAGES.soute : photoObjet(id),
        );
      }
    }
  });
  $effect(() => {
    ui.appel = entete;
  });
  $effect(() => () => {
    ui.appel = null;
  });

  /** Quand l'IA parle, l'écran du visiophone reste à elle : le nom de ce qu'on a cliqué passe dans le titre. */
  const titreVu = $derived(visio.file.length > 0 && entete !== null ? entete.nom : titre);
</script>

{#snippet donnerOuJeter(flotte: number, position: number | null, objet: string)}
  {@const f = vue.etat.flottes[flotte]}
  {@const n = aBord(flotte, position, objet)}
  {@const vrac = fiche(objet)?.vrac ?? false}
  {#if etape >= TUTO.LIBRE && f && n > 0 && !imperdable(objet)}
    {@const cle = `${flotte}:${position}:${objet}`}
    {@const colonie = colonieIci(f)}
    {@const pas = vrac ? (n > 5000 ? 500 : n > 500 ? 100 : 10) : 1}
    {#if colonie}
      <!-- D1747 : arrêtée chez un autre colon : lui laisser cet objet. -->
      {#key objet}
        <Lot
          max={vrac ? n : Math.floor(n + 1e-9)}
          {pas}
          libelle={remplir(textes.jeu.depots.deposer, { nom: colonie.nom })}
          format={(q) => quantiteCourte(objet, q)}
          onvalide={async (q) => {
            if ((await deposer(flotte, position, colonie, { [objet]: q })) && aBord(flotte, position, objet) <= 0) fermer();
          }}
        />
      {/key}
    {/if}
    {#if aJeter?.cle === cle}
      {@const q = Math.min(aJeter.quantite, n)}
      <p class="note ba" role="alert">{remplir(textes.jeu.vehicule.jeter_sur, { quoi: objetCompte(objet, q) })}</p>
      <div class="choix-ligne">
        <button
          class="btn warn"
          disabled={jeu.occupe}
          onclick={() => {
            // La quantité se lit avant de fermer la confirmation : `q` en dépend.
            void jeterObjet(flotte, position, objet, q);
            aJeter = null;
          }}>{textes.jeu.vehicule.jeter_oui}</button
        >
        <button class="btn ghost" onclick={() => (aJeter = null)}>{textes.jeu.vehicule.jeter_non}</button>
      </div>
    {:else}
      {#key objet}
        <Lot
          max={vrac ? n : Math.floor(n + 1e-9)}
          depart={pas}
          {pas}
          classe="ghost"
          libelle={textes.jeu.vehicule.jeter}
          disabled={f.trajet !== null || !!f.saut || !ouJeter(flotte, objet)}
          format={(q) => quantiteCourte(objet, q)}
          onvalide={(quantite) => (aJeter = { cle, quantite })}
        />
      {/key}
      {#if !ouJeter(flotte, objet)}<p class="note">{textes.jeu.vehicule.jeter_dechets_non}</p>{/if}
    {/if}
  {/if}
{/snippet}

<!-- D914 (Preda : « je ne dois jamais avoir de bouton, quel qu'il soit, qui m'oriente vers les infrastructures de la
     Métropole dans le panneau ») : ni « En acheter chez… », ni « Vendre à… », ni « Aller à la Métropole ». -->

{#if s}
  <section class="fiche" aria-label={titreVu}>
    <header>
      <h3>{titreVu}</h3>
      <button class="fermer" aria-label={t.fermer} onclick={fermer}>
        <Icone trace={SIGNES.croix} taille={16} />
      </button>
    </header>

    <div class="corps">
      {#if s.genre === 'objet'}
        {@const f = fiche(s.objet)}
        {@const categorie = f?.categorie ?? ''}
        {@const stock = batiment === 'perimetre' && !debut && !estMunition(s.objet) && garde(catalogue, s.objet) ? unites(s.objet, enReserve(vue, s.objet)) : enStock(s.objet)}
        {@const variation = vue.bilan.debits[s.objet] ?? 0}
        {@const place = sorteDe(s.objet)}
        {@const cible = destination(categorie)}
        {@const lieux = ouSUtilise(catalogue, s.objet)}
        {@const sel = s}
        <div class="zone descr" data-titre={t.zone_description}>
        {#if descriptionObjet(s.objet)}<p class="humour">{descriptionObjet(s.objet)}</p>{/if}
        {#if effet(s.objet)}<p class="effet">{effet(s.objet)}</p>{/if}
        <p class="note">{usageObjet(catalogue, s.objet)}</p>
        {#if sertAFabriquer(catalogue, s.objet)}<p class="note">{sertAFabriquer(catalogue, s.objet)}</p>{/if}
        </div>
        <div class="zone" data-titre={t.zone_information}>
        <dl class="kvl">
          <!-- D970 : où l'objet s'utilise, lu dans les données du jeu. -->
          <dt class="long">{textes.jeu.usages.titre}</dt>
          <dd class="long">{lieux.length > 0 ? lieux.join(' · ') : textes.jeu.usages.aucun}</dd>
          <dt>{t.en_stock}</dt>
          <dd>{quantiteCourte(s.objet, stock)}</dd>
          {#if f && !f.vrac}
            <dt>{t.poids}</dt>
            <dd>{poids(stock * f.poids_kg)}</dd>
          {/if}
          {#if ficheRobx(s.objet)}
            <!-- D1323 : un ROBX : ce qu'il vaut à la Foreuse, et à l'équipe de maintenance. -->
            <dt class="long">{t.robot_foreuse}</dt>
            <dd class="long">
              {remplir(t.robot_foreuse_valeur, {
                kg: nombre(kgRobot(catalogue, vue, Number(s.objet.slice(5)))),
                mw: mw(ficheRobx(s.objet)!.mw),
              })}
            </dd>
            <dt class="long">{t.robot_maintenance}</dt>
            <dd class="long">{remplir(t.robot_maintenance_valeur, { n: nombre(catalogue.production.commandement.maintenance_pct_h) })}</dd>
          {/if}
          {#if Math.abs(variation) > 1e-6}
            <dt>{t.variation}</dt>
            <dd class={variation > 0 ? 'ok' : 'wa'}>{debit(variation, f?.vrac ? 'kg' : 'u.')}</dd>
          {/if}
        </dl>
        </div>

        <div class="zone actions" data-titre={t.zone_actions}>
        {#if stock < 1}
          <p class="note wa">{t.plus_en_stock}</p>
        {:else if s.objet.startsWith('robx_') && batiment === 'chantier'}
          {@const placesEquipe = placesMaintenance(catalogue, vue) - vue.etat.commandement.maintenance.length}
          <Lot
            max={Math.min(Math.floor(stock), Math.max(0, placesEquipe))}
            libelle={t.affecter_maintenance}
            clignote={etape === TUTO.AFFECTER_MAINTENANCE && pret()}
            disabled={etape < TUTO.AFFECTER_MAINTENANCE}
            onvalide={(n) => void affecterMaintenance(s.objet, n)}
          />
          {#if placesEquipe <= 0}<p class="note wa">{t.equipe_pleine}</p>{/if}
        {:else if !debut && batiment !== null && (PRODUCTION.includes(batiment) || batiment === 'perimetre') && accepte(catalogue, batiment, s.objet)}
          <!-- D572 : la barre rapide charge le bâtiment ouvert ; ses lignes s'y servent. -->
          {@const vrac = fiche(s.objet)?.vrac ?? false}
          {@const unite = Math.max(1e-9, catalogue.objets.objet.find((o) => o.id === s.objet)?.poids_kg ?? 1)}
          {@const max = Math.floor(Math.min(stock, placeDans(batiment) / unite) + 1e-9)}
          {@const cibleCharge = batiment}
          <Lot
            max={demande(catalogue, vue, cibleCharge, s.objet) ? max : 0}
            libelle={remplir(t.charger_dans, { nom: noms[cibleCharge].nom })}
            pas={vrac ? 100 : 1}
            format={vrac ? poids : String}
            onvalide={(n) => void chargerDans(cibleCharge, s.objet, n)}
          />
          {#if !demande(catalogue, vue, cibleCharge, s.objet)}<p class="note wa">{textes.jeu.refus.plan_requis}</p>{:else if max < 1}<p class="note wa">{t.plus_de_place}</p>{/if}
        {:else if !debut && estMunition(s.objet) && vue.batiments.some((b) => b.id === 'perimetre')}
          <!-- D1746 : les munitions des tourelles de la base vont dans le stockage du Périmètre (D1435). -->
          {@const place = Math.floor(Math.min(stock, placeDans('perimetre')) + 1e-9)}
          <Lot
            max={place}
            libelle={remplir(t.mettre_dans, { nom: noms.perimetre.nom })}
            pas={100}
            format={poids}
            onvalide={(n) => void chargerDans('perimetre', s.objet, n)}
          />
          {#if place < 1}<p class="note wa">{t.plus_de_place}</p>{/if}
        {:else if !debut && pieceDeLigne(s.objet)}
          <!-- D884 : une pompe, une chaudière ou une turbine de l'Entrepôt se pose dans le premier emplacement
               libre de la Centrale ; sans emplacement libre, on remplace depuis la salle des machines. -->
          {@const p = pieceDeLigne(s.objet)!}
          {@const choixLignes = placesLibresCentrale(p.piece)}
          {#if p.generation > vue.centrale.generation_max}
            <p class="note wa">{remplir(t.niveau_requis, { n: regles.generation[p.generation]?.niveau_requis ?? 0 })}</p>
          {:else if choixLignes.length > 0}
            <!-- D885 : le joueur choisit la ligne où l'activer, selon les places libres. -->
            <p class="lab">{t.activer_ou}</p>
            {#each choixLignes as ou (ou.ligne)}
              <button
                class="btn plein bloc"
                disabled={jeu.occupe || ou.attente > 0}
                onclick={() => poserPiece(ou.ligne, p.piece, ou.place, p.generation)}
              >
                {remplir(t.poser_ligne, { n: ou.ligne + 1, k: ou.place + 1 })}
              </button>
              {#if ou.attente > 0}<p class="note wa">{remplir(t.installation, { rebours: rebours(ou.attente) })}</p>{/if}
            {/each}
          {:else}
            <p class="note">{t.pas_d_emplacement_libre}</p>
          {/if}
        {:else if !debut && categorie === 'module'}
          <!-- D1612 : un bouton par bâtiment qui le prend et n'en a pas encore. -->
          {@const possibles = batimentsDuModule(catalogue, s.objet).filter((b) => vue.batiments.some((x) => x.id === b))}
          {@const libres = possibles.filter((b) => placesModules(catalogue, vue, b) > (vue.etat.modules?.[b]?.length ?? 0))}
          {#each libres as ou (ou)}
            <button class="btn plein bloc" disabled={jeu.occupe} onclick={() => poserModule(ou, s.objet)}>
              {remplir(t.mettre_dans, { nom: noms[ou].nom })}
            </button>
          {/each}
          {#if possibles.length > 0 && libres.length === 0}<p class="note wa">{t.plus_de_place}</p>{/if}
        {:else if !debut && categorie === 'kit' && kitPour(s.objet)}
          {@const pour = kitPour(s.objet)!}
          {@const plein = vue.places.batiments_pris >= vue.places.batiments}
          {#if vue.etat.installes.includes(pour)}
            <p class="note">{remplir(t.deja_installe, { nom: noms[pour].nom })}</p>
          {:else}
            <button class="btn plein bloc" disabled={jeu.occupe || plein} onclick={() => installer(s.objet, pour)}>
              {remplir(t.installer, { nom: noms[pour].nom })}
            </button>
            <p class="note" class:wa={plein}>
              {plein ? t.plus_de_place_batiment : remplir(t.places_batiments, { pris: vue.places.batiments_pris, total: vue.places.batiments })}
            </p>
          {/if}
        {:else if categorie === 'mecha' && !debut}
          <!-- D1652 : un châssis prend la place de l'ancien ; un équipement va à son emplacement, ou au premier qui est libre. -->
          {@const mecha = vue.etat.excavation?.mecha}
          {@const chassis = catalogue.excavation.chassis.some((x) => `${MECHA}${x.id}` === s.objet)}
          {@const place = mecha && !chassis ? ouMonter(catalogue.excavation, mecha, s.objet) : undefined}
          {#if !mecha}<p class="note wa">{textes.jeu.refus.pas_de_mecha}</p>
          {:else if chassis}
            <button class="btn plein bloc" disabled={jeu.occupe || stock < 1 || `${MECHA}${mecha.chassis}` === s.objet} onclick={() => void agir({ type: 'changer_chassis', objet: s.objet }, remplir(textes.jeu.excavation.change_chassis, { nom: nomObjet(s.objet) }))}>
              {textes.jeu.excavation.changer_chassis}
            </button>
            <p class="note">{remplir(t.radar_remplace, { nom: nomObjet(`${MECHA}${mecha.chassis}`) })}</p>
          {:else}
            <button class="btn plein bloc" disabled={jeu.occupe || stock < 1 || !place} onclick={() => void agir({ type: 'equiper_mecha', objet: s.objet }, remplir(textes.jeu.excavation.monte, { nom: nomObjet(s.objet) }))}>
              {textes.jeu.excavation.monter}
            </button>
            {#if !place}<p class="note wa">{textes.jeu.excavation.sans_place}</p>{/if}
          {/if}
        {:else if s.objet.startsWith('radar_perimetre_')}
          <!-- D1189 : un seul radar dans le Périmètre ; un autre prend sa place. -->
          {@const ancien = vue.etat.radar_perimetre}
          <button class="btn plein bloc" disabled={jeu.occupe || stock < 1} onclick={() => void poserRadar(s.objet)}>
            {t.radar_poser}
          </button>
          {#if ancien}<p class="note">{remplir(t.radar_remplace, { nom: nomObjet(ancien) })}</p>{/if}
          <p class="note">{t.radar_vehicule}</p>
        {:else if s.objet.startsWith('detecteur_radar_')}
          <p class="note">{vue.etat.ligue === 'raider' ? t.detecteur_vehicule : t.detecteur_ligue}</p>
        {:else if !debut && s.objet.startsWith('contremesure_')}
          {@const place = placeMagasin(catalogue, vue)}
          <Lot
            max={Math.min(place, Math.floor(stock))}
            libelle={remplir(t.mettre_dans, { nom: textes.jeu.defense.contre })}
            onvalide={(n) => void chargerMissiles(s.objet, n, true)}
          />
          {#if place <= 0}<p class="note wa">{textes.jeu.defense.contre_plein}</p>{/if}
        {:else if !debut && ligueDuMissile(catalogue, s.objet)}
          {#if vue.etat.installes.includes('lance_missiles') && vue.etat.ligue === ligueDuMissile(catalogue, s.objet)}
            {@const place = placeSilo(catalogue, vue, s.objet)}
            <Lot
              max={Math.min(place, Math.floor(stock))}
              libelle={remplir(t.mettre_dans, { nom: noms.lance_missiles.nom })}
              onvalide={(n) => void chargerMissiles(s.objet, n, false)}
            />
            {#if place <= 0}<p class="note wa">{t.plus_de_place}</p>{/if}
          {:else}<p class="note">{remplir(textes.jeu.lance_missiles.requis, { ligue: textes.jeu.ligues.liste[ligueDuMissile(catalogue, s.objet)!].nom })}</p>{/if}
        {:else if s.objet.startsWith('gen_bouclier_')}
          {@const libres = placesDome(catalogue, vue) - (vue.etat.dome ?? []).length}
          <Lot
            max={Math.min(libres, Math.floor(stock))}
            libelle={remplir(t.mettre_dans, { nom: t.dome })}
            onvalide={(n) => void poserGenerateurs(s.objet, n)}
          />
          {#if libres <= 0}<p class="note wa">{t.plus_de_place}</p>{/if}
        {:else if catalogue.production.perimetre.module.some((m) => m.id === s.objet)}
          <!-- D1548 : un module de tir par ligne ; celui qui y est revient à l'Entrepôt. -->
          {#each vue.places.perimetre as l, n (n)}
            {#if l.module !== s.objet}
              <button class="btn plein bloc" disabled={jeu.occupe || stock < 1 || (!l.module && cpuLibres < catalogue.production.perimetre.module_cpu)} onclick={() => void poserModuleTir(n, s.objet)}>
                {remplir(t.mettre_dans, { nom: remplir(t.ligne_n, { n: n + 1 }) })}
              </button>
              {#if l.module}<p class="note">{remplir(t.radar_remplace, { nom: nomObjet(l.module) })}</p>{/if}
            {/if}
          {/each}
          {#if cpuLibres < catalogue.production.perimetre.module_cpu}<p class="note wa">{remplir(textes.jeu.modules_ligne.cpu_manque, { cpu: catalogue.production.perimetre.module_cpu, libres: cpuLibres })}</p>{/if}
        {:else if categorie === 'defense'}
          {@const libres = lignesOuvertes.reduce((n, l) => n + l.libres, 0)}
          {#if lignesOuvertes.length > 1}
            <div class="choix-ligne" role="radiogroup" aria-label={noms.perimetre.nom}>
              {#each lignesOuvertes as l (l.n)}
                <button class="btn sm" role="radio" aria-checked={ligneVisee?.n === l.n} onclick={() => (ligneVoulue = l.n)}>{remplir(t.ligne_n, { n: l.n + 1 })}</button>
              {/each}
            </div>
          {/if}
          <Lot
            max={Math.min(lignesOuvertes.length > 1 ? (ligneVisee?.libres ?? 0) : libres, Math.floor(stock))}
            libelle={lignesOuvertes.length > 1 ? t.poser : remplir(t.mettre_dans, { nom: noms.perimetre.nom })}
            clignote={etape === TUTO.POSER_TOURELLES && pret()}
            onvalide={(n) => void poserTourelles(s.objet, n)}
          />
          {#if libres <= 0}<p class="note wa">{vue.etat.tourelles.length < vue.places.tourelles ? textes.jeu.refus.sans_socle : t.plus_de_place}</p>{/if}
        {:else if s.objet.startsWith('piege_') && !debut}
          <button class="btn plein bloc" onclick={ouvrirDefense}>{t.piege_terrain}</button>
        {:else if s.objet === catalogue.production.raffinerie.entree && etape >= TUTO.RAFFINER}
          <!-- Le même réglage partout : − n +, et Tout (D550, D552). -->
          {@const place = placeDans('raffinerie')}
          <Lot
            max={Math.min(Math.floor(stock), Math.floor(place))}
            libelle={remplir(t.mettre_dans, { nom: noms.raffinerie.nom })}
            pas={100}
            format={poids}
            clignote={etape === TUTO.RAFFINER && pret()}
            onvalide={(n) => void chargerRaffinerie(n)}
          />
          {#if place < 1}<p class="note wa">{t.plus_de_place}</p>{/if}
        {:else if s.objet === catalogue.production.recycleur.objet && !debut}
          {@const place = placeDans('recycleur')}
          <Lot
            max={Math.min(Math.floor(stock), Math.floor(place))}
            libelle={remplir(t.mettre_dans, { nom: noms.recycleur.nom })}
            pas={100}
            format={poids}
            onvalide={(n) => void chargerRecycleur(n)}
          />
          {#if place < 1}<p class="note wa">{t.plus_de_place}</p>{/if}
        {:else if debut && !poseRobots}
          <!-- Ces robots ont un autre travail qui les attend : on ne les remet pas à la Foreuse (D538). -->
          {#if etape === TUTO.AFFECTER_MAINTENANCE}<p class="note wa">{t.va_commandement}</p>{/if}
        {:else if place}
          {@const libres = placesLibres(place.sorte)}
          <Lot
            max={posables(place.sorte, place.generation)}
            libelle={remplir(t.mettre_dans, { nom: cible ? noms[cible].nom : '' })}
            clignote={poseRobots && place.sorte === 'robots' && pret()}
            onvalide={(n) => void poserObjet(s.objet, place.sorte, place.generation, n)}
          />
          {#if libres <= 0}
            {@const ancien = plusAnciens(place.sorte, place.generation)[0]}
            {#if ancien}<p class="note">{remplir(t.prend_la_place, { nom: nomPose(place.sorte, ancien) })}</p>
            {:else}<p class="note wa">{t.plus_de_place}</p>{/if}
          {/if}
        {:else if categorie === 'vaisseau'}
          {@const libres = vue.places.vaisseaux - vue.etat.hangar.length}
          <button class="btn plein bloc" disabled={jeu.occupe || libres <= 0} onclick={() => activer(s.objet)}>
            {remplir(t.mettre_dans, { nom: noms.spatioport.nom })}
          </button>
          {#if libres <= 0}<p class="note wa">{t.plus_de_place}</p>{/if}
        {:else if categorie === 'combustible'}
          <button class="btn plein bloc" disabled={jeu.occupe} onclick={() => chargerCombustible(s.objet as Combustible)}>
            {t.charger_centrale}
          </button>
        {:else if categorie === 'outil' && emplacementLibre >= 0 && !centrale.outils.includes(s.objet as Outil)}
          <button
            class="btn plein bloc"
            disabled={jeu.occupe}
            onclick={() => poserOutil(emplacementLibre, s.objet as Outil)}
          >
            {remplir(t.mettre_dans, { nom: noms.centrale.nom })}
          </button>
        {:else if cible === 'centrale'}
          <Lien vers={cheminBatiment('centrale')} classe="btn bloc">{t.ouvrir_centrale}</Lien>
          <p class="note">{t.choisir_case}</p>
        {/if}
        <!-- D2081 (Preda, 01/01) : ce qui sert à la défense se garde au stockage du Périmètre, prêt à servir. -->
        {#if batiment === 'perimetre' && !debut && !estMunition(s.objet) && garde(catalogue, s.objet)}
          {@const dehors = enStock(s.objet)}
          {@const dedans = unites(s.objet, auPerimetre(vue, s.objet))}
          {@const place = Math.floor(Math.min(dehors, placeDans('perimetre') / Math.max(1e-9, f?.poids_kg ?? 1)) + 1e-9)}
          {#if dehors >= 1}
            <Lot max={place} classe="ghost" libelle={t.garder_perimetre} onvalide={(n) => void chargerDans('perimetre', sel.objet, n)} />
            {#if place < 1}<p class="note wa">{t.plus_de_place}</p>{/if}
          {/if}
          {#if dedans >= 1}
            <button class="btn ghost bloc" disabled={jeu.occupe} onclick={() => void agir({ type: 'vider', batiment: 'perimetre', partie: null, objet: sel.objet }, remplir(t.range, { nom: nomObjet(sel.objet) }))}>{t.generateur_ranger}</button>
          {/if}
        {/if}
        {#if !debut && stock >= 1 && flotteIci && pourVehicule(s.objet) && !(batiment !== null && (PRODUCTION.includes(batiment) || batiment === 'perimetre'))}
          <button class="btn bloc" onclick={() => versQuai(sel.objet)}>{t.charger_vehicule}</button>
        {/if}
        </div>
      {:else if s.genre === 'libre'}
        {@const choix = generationsEnStock(RACINE[s.sorte]).filter((generation) => generation >= 1 || s.sorte === 'robots')}
        {@const ferme = debut && !poseRobots}
        <div class="zone descr" data-titre={t.zone_description}><p class="note">{ferme ? t.place_attend : t.libre_aide[s.sorte]}</p></div>
        <div class="zone actions" data-titre={t.zone_actions}>
        {#if !ferme}
        <ul class="choix">
          {#each choix as generation (generation)}
            <li class="large">
              <span class="quoi">
                <span class="nom" style:color={COULEURS_GENERATION[generation]}>{nomPose(s.sorte, generation)}</span>
                <span class="detail">{apport(catalogue, s.sorte, generation)}</span>
                <span class="stock">{remplir(t.dispo, { n: enStock(`${RACINE[s.sorte]}_${generation}`) })}</span>
              </span>
              <Lot
                max={posables(s.sorte, generation)}
                classe="sm"
                libelle={t.poser}
                onvalide={(n) => void poser(s.sorte, generation, n)}
              />
            </li>
          {:else}
            <li class="rien">{t.rien_en_stock}</li>
          {/each}
        </ul>
        {/if}
        </div>
      {:else if s.genre === 'pose'}
        {@const nombrePoses = places(s.sorte).filter((generation) => generation === s.generation).length}
        <div class="zone descr" data-titre={t.zone_description}>
        <p class="effet">{apport(catalogue, s.sorte, s.generation)}</p>
        </div>
        <div class="zone actions" data-titre={t.zone_actions}>
        {#if s.sorte === 'personnel' && s.generation === 0}
          <p class="note">{t.humain_fixe}</p>
        {:else}
          <!-- Un androïde rangé retire du CPU : on en propose un seul, les robots partent tous ensemble. -->
          <Lot
            max={nombrePoses}
            depart={s.sorte === 'robots' ? undefined : 1}
            classe=""
            libelle={t.ranger}
            clignote={etape === TUTO.RETIRER_ROBOTS && s.sorte === 'robots' && pret()}
            disabled={debut && etape !== TUTO.RETIRER_ROBOTS}
            onvalide={(n) => void ranger(s.sorte, s.generation, n)}
          />
          <p class="note">{t.ranger_aide}</p>
        {/if}
        </div>
      {:else if s.genre === 'piece'}
        {@const ligne = centrale.lignes[s.ligne]}
        {@const actuelle = ligne ? (etageDe(ligne, s.piece)[s.place] ?? null) : null}
        {@const attente = (ligne?.fin_installation ?? 0) - vue.maintenant}
        {#if actuelle === null}
          <!-- D884 : une ligne réglée sur l'eau de la Capitale tourne sans pompe. -->
          {#if s.piece !== 'pompe' || (vue.bilan.centrale.lignes[s.ligne]?.eau_reseau_m3h ?? 0) <= 0}<p class="note">{t.case_vide}</p>{/if}
        {:else}
          <dl class="kvl">
            <dt>{t.generation}</dt>
            <dd style:color={COULEURS_GENERATION[actuelle]}>{generations[actuelle]}</dd>
            <dt>{t.capacite}</dt>
            <dd>{capacite(s.piece, actuelle)}</dd>
          </dl>
          <button
            class="btn sm ghost bloc"
            disabled={jeu.occupe || attente > 0}
            onclick={() => retirerPiece(s.ligne, s.piece, s.place)}
          >
            {t.ranger}
          </button>
        {/if}
        <!-- D910 (Preda) : une pièce posée ne propose que « Retirer » : ni remplacement, ni achat. D913 : une case
             vide ne propose rien non plus ; on pose une pièce depuis sa fiche, dans l'inventaire de la bonne sous-page. -->
        {#if attente > 0}<p class="note wa">{remplir(t.installation, { rebours: rebours(attente) })}</p>{/if}
      {:else if s.genre === 'outil'}
        {@const actuel = centrale.outils[s.emplacement] ?? null}
        <div class="zone descr" data-titre={t.zone_description}>
        {#if actuel === null}
          <p class="note">{t.outil_libre}</p>
        {:else}
          <p class="effet">{textes.jeu.outils[actuel]}</p>
        {/if}
        </div>
        <div class="zone actions" data-titre={t.zone_actions}>
        {#if actuel !== null}
          <button class="btn sm ghost bloc" disabled={jeu.occupe} onclick={() => retirerOutil(s.emplacement)}>
            {t.ranger}
          </button>
        {/if}
        <p class="lab">{actuel === null ? t.poser_titre : t.remplacer_titre}</p>
        <ul class="choix">
          {#each outilsDisponibles as outil (outil)}
            <li>
              <span class="quoi">
                <span class="nom">{nomObjet(outil)}</span>
                <span class="detail">{textes.jeu.outils[outil]}</span>
              </span>
              <button class="btn sm" disabled={jeu.occupe} onclick={() => poserOutil(s.emplacement, outil)}>
                {t.poser}
              </button>
            </li>
          {:else}
            <li class="rien">{t.rien_en_stock}</li>
          {/each}
        </ul>
        </div>
      {:else if s.genre === 'combustible'}
        {@const enCentrale = centrale.stock[s.combustible] ?? 0}
        {@const reserve = enStock(s.combustible)}
        {@const brule = vue.bilan.centrale.combustibles_kg_h[s.combustible] ?? 0}
        {@const regle = regles.combustible.find((c) => c.id === s.combustible)}
                <div class="zone" data-titre={t.zone_information}>
        <dl class="kvl">
          <dt>{t.dans_centrale}</dt>
          <dd>{poids(enCentrale)}</dd>
          <dt>{t.dans_entrepot}</dt>
          <dd>{poids(reserve)}</dd>
          {#if brule > 0}
            <dt>{t.brule}</dt>
            <dd class="wa">−{nombre(brule)} kg/h</dd>
          {/if}
          {#if regle}
            <dt>{t.par_tonne}</dt>
            <dd>{nombre(regle.kg_par_t, regle.kg_par_t < 10 ? 1 : 0)} kg</dd>
          {/if}
        </dl>
        {#if regle && regle.chaudiere_min > 1}
          <p class="note">{remplir(t.chaudiere_min, { gen: generations[regle.chaudiere_min] ?? '' })}</p>
        {/if}
        </div>
        <div class="zone actions" data-titre={t.zone_actions}>
        <button class="btn plein bloc" disabled={jeu.occupe || reserve <= 0} onclick={() => chargerCombustible(s.combustible)}>
          {t.charger}
        </button>
        {#if enCentrale > 0}
          <button
            class="btn sm ghost bloc"
            disabled={jeu.occupe}
            onclick={() => void agir({ type: 'retirer_combustible', combustible: s.combustible }, textes.jeu.centrale.vide_fait)}
          >
            {t.renvoyer}
          </button>
        {/if}
        </div>
      {:else if s.genre === 'combustibles'}
        {@const propre = s.ligne === null ? null : (centrale.lignes[s.ligne]?.priorites ?? null)}
        {@const ordre = propre ?? centrale.priorites}
        {@const fige = s.ligne !== null && propre === null}
        {@const aPart = centrale.lignes.flatMap((ligne, i) => (ligne.priorites === null ? [] : [i + 1]))}
        <p class="nom-reglage">{s.ligne === null ? tc.reglages_generaux : remplir(t.ligne_n, { n: s.ligne + 1 })}</p>
        {#if s.ligne === null}
          <p class="note">{tc.generaux_aide}</p>
          {#if aPart.length > 0}<p class="note">{remplir(tc.lignes_a_part, { lignes: aPart.join(', ') })}</p>{/if}
        {:else}
          <label class="suivre">
            <input
              type="checkbox"
              checked={propre === null}
              disabled={jeu.occupe}
              onchange={(e) => reglerCombustibles(s.ligne, e.currentTarget.checked ? null : [...centrale.priorites])}
            />
            {tc.suivre_generaux}
          </label>
        {/if}
        <p class="lab">{tc.priorite}</p>
        <ol class="pr" class:fige>
          {#each ordre as combustible, position (combustible)}
            {@const enCours =
              s.ligne === null
                ? (vue.bilan.centrale.combustibles_kg_h[combustible] ?? 0) > 0
                : vue.bilan.centrale.lignes[s.ligne]?.combustible === combustible}
            <li>
              <span class="rang">{position + 1}</span>
              <span class="nom">{nomObjet(combustible)}</span>
              {#if enCours}<span class="en-cours">{tc.en_cours}</span>{/if}
              {#if !fige}
                <button
                  class="fleche"
                  disabled={position === 0 || jeu.occupe}
                  aria-label={remplir(tc.monter, { nom: nomObjet(combustible) })}
                  onclick={() => deplacer(s.ligne, ordre, position, -1)}
                >
                  <Icone trace={SIGNES.haut} taille={16} />
                </button>
                <button
                  class="fleche"
                  disabled={position === ordre.length - 1 || jeu.occupe}
                  aria-label={remplir(tc.descendre, { nom: nomObjet(combustible) })}
                  onclick={() => deplacer(s.ligne, ordre, position, 1)}
                >
                  <Icone trace={SIGNES.bas} taille={16} />
                </button>
              {/if}
            </li>
          {/each}
        </ol>
      {:else if s.genre === 'vaisseau'}
        {@const vaisseau = s.position === null ? null : (vue.etat.hangar[s.position] ?? null)}
        {#if s.position !== null && vaisseau !== null}
          {@const position = s.position}
          {@const objet = vaisseau.modele}
          {@const manque = manquants(vaisseau)}
          <div class="zone descr" data-titre={t.zone_description}>
          {#if manque.length > 0}<p class="note">{remplir(th.incomplet, { liste: manque.map(nomManque).join(', ') })}</p>{:else}<p class="note">{th.actif}</p>{/if}
          </div>
          <!-- D1151 : la flotte se forme d'ici (le véhicule cliqué au Spatioport ou sur la page d'une flotte). -->
          {#if ciblesFlotte(position).length > 0}
          <div class="zone actions" data-titre={th.flottes_titre}>
            {#each ciblesFlotte(position) as c (c.numero)}
              <button
                class="btn bloc"
                class:clignote={etape === TUTO.FORMER_FLOTTE && c.numero === 0}
                disabled={jeu.occupe || !c.possible}
                onclick={() => mettreEnFlotte(c.numero, position, objet)}
              >
                {remplir(c.existe ? th.ajouter_a : th.former, { nom: nomFlotte(vue, c.numero) })}
              </button>
            {/each}
            <p class="note">{textes.jeu.flotte.regle}{#if enFlotte >= vue.places.en_flotte} {remplir(th.flottes_pleines, { n: vue.places.en_flotte })}{/if}</p>
          </div>
          {/if}
          {#if remplacables(position).length > 0}
          <div class="zone actions" data-titre={th.echanger_titre}>
            {#each remplacables(position) as c (`${c.flotte}:${c.position}`)}
              <button class="btn bloc" disabled={jeu.occupe} onclick={() => echanger(c.flotte, c.position, position, c.nom)}>
                {remplir(th.a_la_place, { nom: c.nom, flotte: nomFlotte(vue, c.flotte) })}
              </button>
            {/each}
            <p class="note">{th.echanger_aide}</p>
          </div>
          {/if}
          <!-- D1116 : une unité formée ne se range pas en pièces à l'Entrepôt. -->
          {#if !ficheVaisseau(objet)?.unite}
          <div class="zone actions" data-titre={t.zone_actions}>
          <button class="btn bloc" disabled={jeu.occupe || debut} onclick={() => desactiver(position, objet)}>
            {th.desactiver}
          </button>
          </div>
          {/if}
        {:else}
          <p class="note">{th.choisir}</p>
          <ul class="choix">
            {#each vaisseauxRanges as vaisseau (vaisseau.id)}
              <li>
                <span class="quoi">
                  <span class="nom">{nomObjet(vaisseau.id)}</span>
                  <span class="stock">{remplir(t.dispo, { n: quantiteCourte(vaisseau.id, enStock(vaisseau.id)) })}</span>
                </span>
                <button class="btn sm" disabled={jeu.occupe} onclick={() => activer(vaisseau.id)}>{th.activer}</button>
              </li>
            {:else}
              <li class="rien">{th.aucun}</li>
            {/each}
          </ul>
        {/if}
      {:else if s.genre === 'puissance'}
        <p class="nom-reglage">{tc.reglages_generaux}</p>
        <Puissance {vue} />
        <!-- D914 : l'ordre général des combustibles se règle d'ici (les réglages généraux sont sur Machines). -->
        <button class="btn sm ghost bloc" onclick={() => basculer({ genre: 'combustibles', ligne: null })}>{tc.ordre_combustibles}</button>
      {:else if s.genre === 'source'}
        <ReglagesSource {vue} ligne={s.ligne} />
      {:else if s.genre === 'module_ligne'}
        <ModuleLigne {vue} batiment={s.batiment} ligne={s.ligne} />
      {:else if s.genre === 'nappe'}
        <ReglagesNappe {vue} ligne={s.ligne} />
      {:else if s.genre === 'abo_eau'}
        <ReglagesAboEau {vue} ligne={s.ligne} />
      {:else if s.genre === 'etage'}
        <ReglagesEtage {vue} ligne={s.ligne} piece={s.piece} />
      {:else if chantier && s.genre === 'travaux'}
        <div class="zone descr" data-titre={t.zone_description}>
        <p class="note">{s.sens === 1 ? noms[chantier.id].role : remplir(t.rendu_texte, { pct: nombre(catalogue.batiments.regles.part_retrogradation * 100) })}</p>
        </div>
        {#if s.sens === 1}
          {#if chantier.amelioration}
            {@const cout = chantier.amelioration}
            <div class="zone" data-titre={t.zone_information}>
            <p class="lab">{t.cout}</p>
            <dl class="kvl">
              <dt>{monnaie.sigle}</dt>
              <dd class:ba={vue.etat.tx < cout.tx}>{nombre(cout.tx)}</dd>
              <dt>{t.recharge}</dt>
              <dd>{duree(cout.recharge_s)}</dd>
            </dl>
            {#if materiaux.length > 0}
              <Materiaux {vue} liste={materiaux} libre={!debut} />
              {#if preparation && incomplet}<p class="note">{tmat.en_preparation}</p>{/if}
            {/if}
            <Gains fiche={chantier} />
            <p class="lab">{t.ensuite}</p>
            <dl class="kvl">
              {#if chantier.consommation_suivante_mw !== undefined}
                <dt>{t.energie_seul}</dt>
                <dd>{mw(chantier.consommation_suivante_mw)}</dd>
              {/if}
              <dt>CPU</dt>
              <dd class:ba={chantier.refus === 'cpu_insuffisant'}>{chantier.cpu} → {chantier.cpu_suivant}</dd>
            </dl>
            {#if chantier.refus !== undefined}
              <p class="note wa">{blocages[chantier.refus] ?? chantier.refus}</p>
            {/if}
            </div>
          {/if}
          <div class="zone actions" data-titre={t.zone_actions}>
            {#if chantier.amelioration}
              <button
                class="btn plein bloc"
                class:clignote={etape === TUTO.RETAPER && pret()}
                disabled={jeu.occupe || chantier.refus !== undefined}
                onclick={ameliorer}
              >
                {t.ameliorer}
              </button>
              <!-- D1625 : les ateliers mangent les mêmes lingots : d'un geste, la base les garde pour ce niveau. -->
              {#if !debut && chantier.recharge_restante_s === 0 && incomplet && !preparation}
                <button
                  class="btn bloc"
                  disabled={jeu.occupe}
                  onclick={() => void agir({ type: 'preparer_amelioration', batiment: chantier.id }, remplir(tmat.prepare, { nom: noms[chantier.id].nom }))}
                >
                  {tmat.mettre_de_cote}
                </button>
              {:else if preparation}
                <button
                  class="btn sm ghost bloc"
                  disabled={jeu.occupe}
                  onclick={() => void agir({ type: 'abandonner_preparation', batiment: chantier.id }, tmat.rendu)}
                >
                  {tmat.renoncer}
                </button>
              {/if}
            {:else}
              <p class="note">{t.niveau_max}</p>
            {/if}
            {#if chantier.niveau > 0 && chantier.recharge_restante_s === 0 && !debut}
              <button class="btn sm ghost bloc" onclick={() => basculer({ genre: 'travaux', batiment: chantier.id, sens: -1 })}>
                {remplir(t.passer_retrograder, { n: chantier.niveau - 1 })}
              </button>
            {/if}
            {#if chantier.niveau === 0 && kitDe(chantier.id) && !debut}
              {@const id = chantier.id}
              <button class="btn sm warn bloc" disabled={jeu.occupe} onclick={() => desinstaller(id)}>{t.desinstaller}</button>
              <p class="note">{t.desinstaller_aide}</p>
            {/if}
            <button class="btn sm ghost bloc" onclick={fermer}>{t.annuler}</button>
          </div>
        {:else}
          <div class="zone" data-titre={t.zone_information}>
            <p class="note wa">{t.retro_attention}</p>
          </div>
          <div class="zone actions" data-titre={t.zone_actions}>
            <button
              class="btn warn bloc"
              disabled={jeu.occupe || chantier.niveau <= 0 || chantier.recharge_restante_s > 0}
              onclick={retrograder}
            >
              {t.retrograder}
            </button>
            <button class="btn sm ghost bloc" onclick={fermer}>{t.annuler}</button>
          </div>
        {/if}
      {:else if s.genre === 'radar'}
        {@const posee = vue.etat.radar_perimetre}
        {#if posee == null}
          <p class="note">{blocages.emplacement_vide}</p>
        {:else}
          {@const r = catalogue.production.perimetre.radar.find((x) => x.id === posee)}
          <div class="zone" data-titre={t.zone_information}>
            <dl class="kvl">
              <dt>{t.radar_portee}</dt>
              <dd>× {nombre(r?.vue_x ?? 1, 1)}</dd>
              <dt>{t.consomme}</dt>
              <dd>{mw(r?.mw ?? 0)}</dd>
            </dl>
          </div>
          <div class="zone actions" data-titre={t.zone_actions}>
            <button class="btn bloc" disabled={jeu.occupe} onclick={() => void retirerRadar(posee)}>{t.radar_ranger}</button>
            <p class="note">{t.radar_aide}</p>
          </div>
        {/if}
      {:else if s.genre === 'munition'}
        <!-- D2024 (Preda, 28/12) : retirer un seul type de munitions du Périmètre. -->
        {@const objet = s.objet}
        {@const garde = vue.batiments.find((b) => b.id === 'perimetre')?.stockage?.contenu[objet] ?? 0}
        {#if garde <= 1e-6}
          <p class="note">{blocages.emplacement_vide}</p>
        {:else}
          <div class="zone" data-titre={t.zone_information}>
            <dl class="kvl">
              <dt>{textes.jeu.stockage.garde}</dt>
              <dd>{quantiteCourte(objet, garde)}</dd>
            </dl>
          </div>
          <div class="zone actions" data-titre={t.zone_actions}>
            <button
              class="btn plein bloc"
              disabled={jeu.occupe}
              onclick={async () => {
                if (await agir({ type: 'vider', batiment: 'perimetre', partie: null, objet }, remplir(t.range, { nom: nomObjet(objet) }))) fermer();
              }}>{t.generateur_ranger}</button
            >
          </div>
        {/if}
      {:else if s.genre === 'contremesure'}
        {@const objet = s.objet}
        {@const chargee = magasin(catalogue, vue).find((x) => x.objet === objet)}
        {#if !chargee || chargee.n === 0}
          <p class="note">{blocages.emplacement_vide}</p>
        {:else}
          <div class="zone" data-titre={t.zone_information}>
            <dl class="kvl">
              <dt>{t.contremesure_chargees}</dt>
              <dd>{chargee.n}</dd>
              {#each catalogue.flottes.combat.missiles.assaut as missile, i (missile)}
                <dt>{remplir(t.contremesure_arret, { gen: gen(i + 1) })}</dt>
                <dd>{nombre(arret(catalogue, chargee.generation, i + 1))} %</dd>
              {/each}
            </dl>
          </div>
          <div class="zone actions" data-titre={t.zone_actions}>
            <Lot classe="" max={chargee.n} libelle={t.generateur_ranger} onvalide={(n) => void retirerContremesures(objet, n)} />
          </div>
        {/if}
      {:else if s.genre === 'generateur'}
        {@const posee = (vue.etat.dome ?? [])[s.position]}
        {#if posee === undefined}
          <p class="note">{blocages.emplacement_vide}</p>
        {:else}
          {@const position = s.position}
          {@const g = catalogue.production.perimetre.generateur.find((x) => x.id === posee)}
          <div class="zone" data-titre={t.zone_information}>
            <dl class="kvl">
              <dt>PV</dt>
              <dd>{nombre(g?.pv ?? 0)}</dd>
              <dt>{t.generateur_recharge}</dt>
              <dd>+{nombre(g?.recharge_pv_h ?? 0, 1)} PV/h</dd>
              <dt>{t.consomme}</dt>
              <dd>{mw(g?.mw ?? 0)}</dd>
            </dl>
          </div>
          <div class="zone actions" data-titre={t.zone_actions}>
            <button class="btn bloc" disabled={jeu.occupe} onclick={() => retirerGenerateur(position, posee)}>{t.generateur_ranger}</button>
            <p class="note">{t.generateur_aide}</p>
          </div>
        {/if}
      {:else if s.genre === 'module_tir'}
        {@const ligne = s.ligne}
        {@const objet = vue.etat.modules_tir[ligne]}
        {#if !objet}
          <p class="note">{blocages.emplacement_vide}</p>
        {:else}
          <div class="zone descr" data-titre={t.zone_description}>
            {#if effet(objet)}<p class="effet">{effet(objet)}</p>{/if}
            <p class="note">{usageObjet(catalogue, objet)}</p>
          </div>
          <div class="zone" data-titre={t.zone_information}>
            <dl class="kvl">
              <dt>CPU</dt>
              <dd>{catalogue.production.perimetre.module_cpu}</dd>
            </dl>
          </div>
          <div class="zone actions" data-titre={t.zone_actions}>
            <button class="btn bloc" disabled={jeu.occupe} onclick={() => void retirerModuleTir(ligne, objet)}>{t.ranger}</button>
          </div>
        {/if}
      {:else if s.genre === 'tourelle'}
        {@const posee = vue.etat.tourelles[s.position]}
        {#if posee === undefined}
          <p class="note">{blocages.emplacement_vide}</p>
        {:else}
          {@const position = s.position}
          {@const generation = generationTourelle(posee)}
          {#if effet(posee)}
            <div class="zone descr" data-titre={t.zone_description}>
              <p class="effet">{effet(posee)}</p>
            </div>
          {/if}
          <div class="zone" data-titre={t.zone_information}>
            <dl class="kvl">
              <dt>{t.generation}</dt>
              <dd style:color={COULEURS_GENERATION[generation]}>{generations[generation]}</dd>
              <dt>{t.consomme}</dt>
              <dd>{mw(catalogue.production.perimetre.tourelle_mw[generation] ?? 0)}</dd>
            </dl>
          </div>
          <div class="zone actions" data-titre={t.zone_actions}>
            {#if debut}
              <p class="note">{t.place_attend}</p>
            {:else}
              <button class="btn bloc" disabled={jeu.occupe} onclick={() => retirerTourelle(position, posee)}>{t.ranger}</button>
              <p class="note">{t.ranger_aide}</p>
            {/if}
          </div>
        {/if}
      {:else if s.genre === 'module'}
        {@const id = s.batiment}
        {@const objet = s.objet}
        {#if !(vue.etat.modules?.[id] ?? []).includes(objet)}
          <p class="note">{blocages.emplacement_vide}</p>
        {:else}
          <div class="zone descr" data-titre={t.zone_description}>
            {#if effet(objet)}<p class="effet">{effet(objet)}</p>{/if}
            <p class="note">{usageObjet(catalogue, objet)}</p>
          </div>
          <div class="zone actions" data-titre={t.zone_actions}>
            {#if debut}
              <p class="note">{t.place_attend}</p>
            {:else}
              <button class="btn bloc" disabled={jeu.occupe} onclick={() => retirerModule(id, objet)}>{t.ranger}</button>
              <p class="note">{t.ranger_aide}</p>
            {/if}
          </div>
        {/if}
      {:else if s.genre === 'maintenance'}
        {@const equipe = vue.etat.commandement.maintenance.length}
        {@const ouvert = etape >= TUTO.LIBRE}
        <div class="zone descr" data-titre={t.zone_description}>
          <p class="note">{tm.aide}</p>
        </div>
        <div class="zone" data-titre={t.zone_information}>
          <dl class="kvl">
            <dt>{t.en_place}</dt>
            <dd>{equipe}</dd>
          </dl>
        </div>
        <div class="zone actions" data-titre={t.zone_actions}>
          {#if equipe === 0}
            <p class="note">{tm.vide}</p>
          {:else if !ouvert}
            <p class="note">{t.place_attend}</p>
          {:else}
            <Lot
              max={equipe}
              depart={1}
              classe=""
              libelle={t.ranger}
              onvalide={(n) => void retirerMaintenance(n)}
            />
            <p class="note">{t.ranger_aide}</p>
          {/if}
        </div>
      {:else if s.genre === 'contenu'}
        {@const v = vue.etat.flottes[s.flotte]?.vaisseaux[s.position]}
        {@const quantite = v?.contenus[s.equipement]?.[s.objet] ?? 0}
        {@const sel = s}
        {#if quantite <= 0}
          <p class="note">{blocages.emplacement_vide}</p>
        {:else}
          {#if effet(s.objet)}
            <div class="zone descr" data-titre={t.zone_description}><p class="effet">{effet(s.objet)}</p></div>
          {/if}
          {@const equipier = ficheEquipier(catalogue, s.objet)}
          {#if equipier}
            {@const forme = formeDe(vue, s.objet)}
            {@const allume = actif(vue, s.objet)}
            {@const nom = te.competences[equipier.competence]}
            <div class="zone" data-titre={t.zone_information}>
              <dl class="kvl">
                <dt>{te.competence}</dt>
                <dd>{nom} · {epuise(catalogue, vue, s.objet) ? te.epuise : allume ? te.active : te.coupee}</dd>
                <dt>{te.forme}</dt>
                <dd class="forme">
                  <span class="jauge"><span style:width="{forme}%" style:background={couleurForme(forme)}></span></span>
                  <span style:color={couleurForme(forme)}>{nombre(forme)} %</span>
                </dd>
              </dl>
              <p class="note">{auTravail(vue, s.objet) ? te.au_travail : te.regle}</p>
            </div>
          {:else}
            <div class="zone" data-titre={t.zone_information}>
              <dl class="kvl">
                <dt>{t.en_place}</dt>
                <dd>{quantiteCourte(s.objet, quantite)}</dd>
              </dl>
            </div>
          {/if}
          <div class="zone actions" data-titre={t.zone_actions}>
            {#if equipier}
              {@const allume = actif(vue, s.objet)}
              {@const nom = te.competences[equipier.competence].toLowerCase()}
              <button
                class="btn bloc"
                class:plein={!allume}
                disabled={jeu.occupe}
                aria-pressed={allume}
                onclick={() => basculerEquipier(sel.objet, !allume)}
              >
                {remplir(allume ? te.couper : te.allumer, { competence: nom })}
              </button>
              <p class="note">{te.aide_couper}</p>
            {/if}
            <button
              class="btn bloc"
              disabled={jeu.occupe || vue.etat.flottes[s.flotte]?.trajet !== null}
              onclick={() => sortirContenu(sel.flotte, sel.position, sel.equipement, sel.objet)}
            >
              {textes.jeu.stockage.sortir}
            </button>
            <!-- D968 (Preda, 14/12) : au quai, les véhicules d'une même flotte s'échangent ce qu'ils portent. -->
            {#each vue.etat.flottes[s.flotte]?.vaisseaux ?? [] as autre, k (k)}
              {#if k !== s.position && rangementDe(autre, s.objet) !== null}
                <button
                  class="btn bloc"
                  disabled={jeu.occupe || vue.etat.flottes[s.flotte]?.trajet !== null}
                  onclick={() => void passerContenu(sel.flotte, sel.position, sel.equipement, sel.objet, k)}
                >
                  {remplir(textes.jeu.stockage.passer, { vehicule: `${nomVaisseau(autre)} ${k + 1}` })}
                </button>
              {/if}
            {/each}
          </div>
        {/if}
      {:else if aInstaller && s.genre === 'installer'}
        {@const v = aInstaller}
        {@const sel = s}
        {@const tv = textes.jeu.vehicule}
        {@const piece = ficheEquipement(s.objet)}
        {@const dans = piece ? null : rangementDe(v, s.objet)}
        {@const possible = piece ? !v.equipements.includes(s.objet) : dans !== null}
        <!-- D1417 : à la base, l'équipement d'un Marine vient aussi de l'Entrepôt. -->
        {@const enSoute =
          (vue.etat.flottes[s.flotte]?.soute[s.objet] ?? 0) > 0 ||
          (!!ficheVaisseau(v.modele)?.unite && estA(vue.etat.flottes[s.flotte], vue.base) && enStock(s.objet) >= 1 - 1e-9)}
        {#if effet(s.objet) || descriptionObjet(s.objet) || usageObjet(catalogue, s.objet)}
          <div class="zone descr" data-titre={t.zone_description}>
            {#if descriptionObjet(s.objet)}<p class="humour">{descriptionObjet(s.objet)}</p>{/if}
            {#if effet(s.objet)}<p class="effet">{effet(s.objet)}</p>{/if}
            <p class="note">{usageObjet(catalogue, s.objet)}</p>
          </div>
        {/if}
        <div class="zone" data-titre={t.zone_information}>
          <dl class="kvl">
            <dt>{tv.va_dans}</dt>
            <dd>{piece ? remplir(tv.monte_sur, { nom: nomObjet(s.objet) }) : dans ? nomObjet(dans) : '—'}</dd>
            <dt>{t.poids}</dt>
            <dd>{poids(fiche(s.objet)?.poids_kg ?? 0)}</dd>
          </dl>
          {#if !possible}<p class="note wa">{refusMontage(v, s.objet) ?? tv.pas_de_place}</p>{/if}
        </div>
        <div class="zone actions" data-titre={t.zone_actions}>
          <button
            class="btn plein bloc"
            class:clignote={etape === TUTO.MONTER && pret() && possible}
            disabled={jeu.occupe || !possible || !enSoute || vue.etat.flottes[s.flotte]?.trajet !== null}
            onclick={() => void installerPiece(sel.flotte, sel.position, sel.objet, dans)}
          >
            {piece ? remplir(tv.installer_bouton, { vehicule: nomVaisseau(v) }) : remplir(tv.activer_bouton, { equipement: dans ? nomObjet(dans) : '—' })}
          </button>
          {@render donnerOuJeter(sel.flotte, sel.position, sel.objet)}
        </div>
      {:else if s.genre === 'soute'}
        {@const sel = s}
        {@const porteur = s.position === null ? undefined : vue.etat.flottes[s.flotte]?.vaisseaux[s.position]}
        {@const refus = porteur ? refusMontage(porteur, s.objet) : null}
        {#if effet(s.objet) || descriptionObjet(s.objet) || usageObjet(catalogue, s.objet)}
          <div class="zone descr" data-titre={t.zone_description}>
            {#if descriptionObjet(s.objet)}<p class="humour">{descriptionObjet(s.objet)}</p>{/if}
            {#if effet(s.objet)}<p class="effet">{effet(s.objet)}</p>{/if}
            <p class="note">{usageObjet(catalogue, s.objet)}</p>
          </div>
        {/if}
        <div class="zone" data-titre={t.zone_information}>
          <dl class="kvl">
            <dt>{textes.jeu.vehicule.a_bord}</dt>
            <dd>{quantiteCourte(s.objet, aBord(s.flotte, s.position, s.objet))}</dd>
            <dt>{t.poids}</dt>
            <dd>{poids(aBord(s.flotte, s.position, s.objet) * (fiche(s.objet)?.poids_kg ?? 0))}</dd>
          </dl>
          <!-- D1746 : une pièce qui ne se monte pas dit pourquoi, au lieu de ne proposer que « Jeter ». -->
          {#if refus}<p class="note wa">{refus}</p>{/if}
        </div>
        <div class="zone actions" data-titre={t.zone_actions}>{@render donnerOuJeter(sel.flotte, sel.position, sel.objet)}</div>
      {:else if equipement && s.genre === 'equipement'}
        {@const v = equipement}
        {@const id = s.equipement}
        {@const niveau = niveauDe(v, id)}
        {@const cout = coutAmelioration(v, id)}
        {@const capacite = id === 'soute' ? souteVehicule(v) : stockageKg(v, id)}
        <div class="zone descr" data-titre={t.zone_description}>
        {#if descriptionObjet(id)}<p class="humour">{descriptionObjet(id)}</p>{/if}
        <p class="note">{id === 'soute' ? textes.jeu.vehicule.soute_aide : (effet(id) ?? '')}</p>
        </div>
        <div class="zone" data-titre={t.zone_information}>
        <dl class="kvl">
          <dt>{t.niveau}</dt>
          <dd>{cout === null ? niveau : `${niveau} → ${niveau + 1}`}</dd>
          {#if id === QUAI}
            <dt>{textes.jeu.vehicule.quai_vitesse}</dt>
            <dd>{cout === null ? '' : `${nombre(debitQuai(niveau))} → `}{remplir(textes.jeu.vehicule.quai_debit, { v: nombre(debitQuai(cout === null ? niveau : niveau + 1)) })}</dd>
          {/if}
          {#if capacite > 0}<dt>{t.stockage}</dt>{/if}
          {#if capacite > 0}<dd>{cout === null ? poids(capacite) : `${poids(capacite)} → ${poids((capacite * croissance(niveau + 1)) / croissance(niveau))}`}</dd>{/if}
          {#if cout !== null}
            <dt>{monnaie.sigle}</dt>
            <dd class:ba={vue.etat.tx < cout}>{nombre(cout)}</dd>
            {#if rechargeApres(v, id) > 0}
              <dt>{textes.jeu.vehicule.delai_apres}</dt>
              <dd>{duree(rechargeApres(v, id))}</dd>
            {/if}
          {/if}
        </dl>
        {#if (v.recharges?.[id] ?? 0) > vue.maintenant}
          <p class="note wa">{remplir(textes.jeu.vehicule.recharge_en_cours, { temps: rebours((v.recharges?.[id] ?? 0) - vue.maintenant) })}</p>
        {/if}
        {#if cout !== null && vue.etat.tx < cout}<p class="note wa">{blocages.tx_insuffisants ?? ''}</p>{/if}
        {#if cout !== null && !flotteALaBase(s.flotte)}<p class="note wa">{textes.jeu.vehicule.ameliorer_base}</p>{/if}
        </div>
        <div class="zone actions" data-titre={t.zone_actions}>
        {#if cout === null}
          {#if capacite > 0}<p class="note">{textes.jeu.vehicule.niveau_max}</p>{/if}
        {:else}
          <button
            class="btn plein bloc"
            disabled={jeu.occupe || vue.etat.tx < cout || (v.recharges?.[id] ?? 0) > vue.maintenant || !flotteALaBase(s.flotte)}
            onclick={() => ameliorerEquipement(s.flotte, s.position, id, niveau)}
          >
            {textes.jeu.vehicule.ameliorer_fiche}
          </button>
        {/if}
        <!-- D1606 : un kit de l'Entrepôt met l'emplacement à son niveau, sans TX ni attente. -->
        {#each kitsPour(s.flotte, id, niveau) as kit (kit)}
          <button class="btn bloc" disabled={jeu.occupe} onclick={() => poserKit(s.flotte, s.position, kit)}>{remplir(textes.jeu.kits.poser, { nom: nomObjet(kit), stock: poids((capacite * croissance(lireKit(kit)!.niveau)) / croissance(niveau)) })}</button>
        {/each}
        <!-- D1116 : un Bâtiment-Unité fait partie de l'unité : il ne se démonte pas. -->
        {#if id !== 'soute' && !ficheEquipement(id)?.unite}
          <button class="btn sm ghost bloc" disabled={jeu.occupe} onclick={() => demonterEquipement(s.flotte, s.position, id)}>
            {textes.jeu.vehicule.demonter}
          </button>
          <p class="note">{t.demonter_aide}</p>
        {/if}
        </div>
      {/if}
    </div>

  </section>
{/if}

<style>
  .choix-ligne {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .choix-ligne .btn {
    flex: 1;
    min-height: 44px;
  }
  .choix-ligne .btn[aria-checked='true'] {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.18);
    color: #fff;
  }
  .fiche {
    display: flex;
    flex-direction: column;
    background: rgba(4, 10, 22, 0.94);
    border: 1px solid rgba(67, 209, 255, 0.35);
    backdrop-filter: blur(12px);
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 4px 4px 4px 14px;
    border-bottom: 1px solid rgba(120, 190, 255, 0.12);
    background: rgba(67, 209, 255, 0.06);
  }
  h3 {
    font-size: 12px;
    letter-spacing: 3px;
    color: #9fdcff;
  }
  .fermer {
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    border: 0;
    background: transparent;
    color: #8fb0d3;
    cursor: pointer;
  }
  .fermer:hover {
    color: #e8f3ff;
  }
  .corps {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 12px 14px 14px;
  }
  /* Trois zones dans chaque fiche (D548) : description, informations, boutons d'action. */
  .zone {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .zone + .zone {
    padding-top: 10px;
    border-top: 1px solid rgba(120, 190, 255, 0.12);
  }
  .zone::before {
    content: attr(data-titre);
    font: 700 10px var(--titre);
    letter-spacing: 2px;
    color: #6f88ad;
    text-transform: uppercase;
  }
  .effet {
    font: 12px var(--mono);
    color: #7fe8ff;
  }

  /* Colonne étroite : l'intitulé reste sur une ligne, c'est la valeur qui passe à la suivante. */
  .corps dl.kvl {
    grid-template-columns: auto minmax(0, 1fr);
  }
  .nom-reglage {
    font: 700 16px var(--titre);
    letter-spacing: 2px;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .suivre {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 40px;
    font-size: 13px;
    color: #e8f3ff;
    cursor: pointer;
  }
  .suivre input {
    width: 18px;
    height: 18px;
    accent-color: #43d1ff;
  }
  .pr.fige {
    opacity: 0.6;
  }
  .pr {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .pr li {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
    padding-left: 8px;
    background: rgba(0, 0, 0, 0.25);
    font-size: 12px;
  }
  .rang {
    font: 12px var(--mono);
    color: #6f88ad;
  }
  .pr .nom {
    flex: 1;
    min-width: 0;
    color: #e8f3ff;
  }
  .en-cours {
    font: 700 10px var(--titre);
    letter-spacing: 1px;
    color: #5fe0a0;
    text-transform: uppercase;
    white-space: nowrap;
  }
  .fleche {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    border: 0;
    border-left: 1px solid rgba(120, 190, 255, 0.12);
    background: transparent;
    color: #9fdcff;
    cursor: pointer;
  }
  .fleche:disabled {
    opacity: 0.25;
    cursor: not-allowed;
  }

  .choix {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .choix li {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 44px;
    padding: 6px 6px 6px 10px;
    background: rgba(0, 0, 0, 0.3);
    border-left: 2px solid rgba(67, 209, 255, 0.5);
  }
  /* Avec un choix de quantité : le bouton passe dessous, il n'y a pas la place à côté. */
  .choix li.large {
    flex-direction: column;
    align-items: stretch;
  }
  .choix li.rien {
    border-left-color: rgba(120, 190, 255, 0.2);
    font-size: 12px;
    color: #8fb0d3;
  }
  .quoi {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .quoi .nom {
    font: 500 13px var(--corps);
    color: #e8f3ff;
  }
  .quoi .nom::first-letter {
    text-transform: uppercase;
  }
  .detail {
    font: 11px var(--mono);
    color: #7fe8ff;
  }
  .stock {
    font-size: 11px;
    color: #6f88ad;
  }
  /* La forme d'un équipier (D609), comme la jauge de la maquette. */
  .forme {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .forme .jauge {
    flex: 1;
    min-width: 60px;
    height: 4px;
    background: rgba(120, 190, 255, 0.12);
  }
  .forme .jauge span {
    display: block;
    height: 100%;
  }
  /* Un libellé long : la valeur passe dessous, en pleine largeur, plutôt que d'être coupée mot à mot. */
  .kvl .long {
    grid-column: 1 / -1;
  }
  .kvl dd.long {
    margin-top: -4px;
    text-align: left;
  }
  .humour {
    margin: 0 0 8px;
    color: #c9d8ea;
    font-size: 13px;
    font-style: italic;
    line-height: 1.45;
  }
</style>
