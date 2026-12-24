<script lang="ts">
  import { monnaie } from '../../lib/monnaie.svelte';
  // La vue Planète (maquette Planete, D78 à D90, D541) : la carte de Teide, ses repères, les trois
  // niveaux de zoom, les coordonnées, les filtres et la légende. Les bords de la carte sont reliés.
  import { untrack } from 'svelte';
  import { arrivees as flottesArrivees, rayonPlateforme } from '../../lib/arrivees';
  import { avisToxine, doseAuNid } from '../../lib/toxine.svelte';
  import { agir, apercuTrajet, bilanCarburant, casesAtteignables, casesCrue, demander, heure, jeu, nomObjet, objetCompte, publics } from '../../lib/base.svelte';
  import {
    coordonnees,
    lireCoordonnees,
    COUCHES,
    coucheVisible,
    ecart,
    NIVEAUX,
    RANG,
    TAILLES,
    TAILLES_INFRA,
    TAILLE_FLOTTE,
    TAILLE_HORDE,
    niveauDe,
    nomPoint,
    zoomMax,
    type Couche,
    type Point,
  } from '../../lib/carte';
  import { lireMenaces as lireRadars, menaces as radars } from '../../lib/menaces.svelte';
  import { silo, total } from '../../lib/missiles';
  import { mesVols, placeVol, rencontreHorde, rencontrePillard, volsVus, type Vol } from '../../lib/tirs';
  import { CHEMIN_CAPITALE, CHEMIN_ESPACE, CHEMIN_RESUME, cheminBastion, cheminCouvee, cheminInfrastructure, cheminSuperviseur, cheminVille, cheminVue, SUJET_BASE, type Sujet } from '../../lib/ecrans';
  import { bastions as bastionsCarte, COULEURS_FRONT, etatBastion, infecte, ravitaillement, statutBastion } from '../../lib/front';
    import AUTRES from '../../lib/planetes-carte.json';
  import {
    aPorteeDuFeu,
    aSec,
    cuves,
    destination,
    detectionDe,
    escale,
    porteDetecteur,
    estA,
    finRaid,
    flottesFormees,
    kilometres,
    nomFlotte,
    liquides,
    refusDepart,
    nomLieu,
    placeRaid,
    placeDe,
    poursuivantes,
    surPlace,
    vitesseRoute,
    vole,
  } from '../../lib/flottes';
  import CiblesRaid from './CiblesRaid.svelte';
  import { dessiner as dessinerCases, garder, lireCases, poserVeille, type Champ, type Dessin } from '../../lib/veille';
  import type { Veille } from '../../types/Veille';
  import { trace, type RouteTracee } from '../../lib/trace.svelte';
  import RaiderColonie from './RaiderColonie.svelte';
  import RoutesRaider from './RoutesRaider.svelte';
  import type { Colonie } from '../../types/Colonie';
  import type { EtatSuperviseur } from '../../types/EtatSuperviseur';
  import type { CibleTir } from '../../types/CibleTir';
  import type { Menace } from '../../types/Menace';
  import type { AppelDepannage } from '../../types/AppelDepannage';
  import type { Plateforme } from '../../types/Plateforme';
  import { appels, cleAppel, depanner, direBesoins, peutAider, prixAu } from '../../lib/depannages.svelte';
  import { IMAGES } from '../../lib/images';
  import type { Butin } from '../../types/Butin';
  import type { CampNoir } from '../../types/CampNoir';
  import type { Flotte } from '../../types/Flotte';
  import { JEU_PAR_REEL, de, duree, dureeJeu, dureeJeuReel, nombre, poids, rebours, remplir, taux, tauxFixe } from '../../lib/format';
  import Icone from '../../lib/Icone.svelte';
  import { SIGNES } from '../../lib/icones';
  import { fondDe } from '../../lib/images-carte';
  import {
    adresseFond,
    adresseTuile,
    aSesCalques,
    CALQUES,
    chargerManifeste,
    etatEau,
    GRILLES,
    imageFusionnee,
    nouveauDessin,
    quandUneImageArrive,
    resolutionPour,
    type Calque,
  } from '../../lib/tuiles';
  import { ui } from '../../lib/interface.svelte';
  import { dessinerZone } from '../../lib/masque-carte';
  import { TerrainGL, type Pose, type Source } from '../../lib/terrain-gl';
  import { chargerMatiere, cielDe, merDe } from '../../lib/matiere-carte';
  import { eclipses, ombre, type Lumiere } from '../../lib/eclipse';
  import { reglages } from '../../lib/reglages.svelte';
  import { choisir as choisirQualite, choix as choixQualite, descendre, FENETRE_IMAGES, qualite as qualiteDepart, REGLAGES, SEUIL_LENT_MS, type Choix, type Qualite } from '../../lib/qualite-carte';
  import { session } from '../../lib/etat.svelte';
  import { activerChronos, cause as causeImage, chrono, pris as causesPrises, suivre as suivreImagesLentes } from '../../lib/diagnostic-carte';
  import Lien from '../../lib/Lien.svelte';
  import Repere from '../../lib/Repere.svelte';
  import { nomCible, nomCouvert, nomStructure, nomVille, sousVille, trajet as temps } from '../../lib/villes';
  import { attente, lieuVise, montre, pret, repliqueSuivante, TUTO, visio } from '../../lib/visio.svelte';
  import textes from '../../textes/fr.json';
  import { api } from '../../lib/api';
  import type { Danger } from '../../types/Danger';
  import type { PointInteret } from '../../types/PointInteret';
  import type { Maree } from '../../types/Maree';
  import type { Saison } from '../../types/Saison';
  import type { Horde } from '../../types/Horde';
  import { cibleEnMots, fait as faitHorde, nombreUnites, ouEst, rayonHorde, texteHorde } from '../../lib/hordes';
  import '../../lib/dangers-dessins.css';
  import { PICTOS_DANGERS } from '../../lib/dangers-pictos';
  import { dessinVibration } from '../../lib/vibration-ver';
  import type { Trajet } from '../../types/Trajet';
  import type { Voisin } from '../../types/Voisin';
  import type { TrainVu } from '../../types/TrainVu';
  import type { CibleVue } from '../../types/CibleVue';
  import type { FicheInfrastructure } from '../../types/FicheInfrastructure';
  import type { PilleurVu } from '../../types/PilleurVu';
  import type { VueBase } from '../../types/VueBase';
  import { magasinEtat } from '../../lib/missiles';
  import { butinMine, journee, primeBetes } from '../../lib/gainsMetiers';
  import MarcheVille from './MarcheVille.svelte';
  import RaiderStructure from './RaiderStructure.svelte';
  import Salve from './Salve.svelte';
  import Ordres from './Ordres.svelte';
  import Attaque from './Attaque.svelte';
  import AttaquerRuche from './AttaquerRuche.svelte';
  import AchatStation from './AchatStation.svelte';
  import BilanCarburantTrajet from './BilanCarburant.svelte';
  import { nomInfra as nomDeInfra } from '../../lib/infrastructures';
  import { lieuDeStructure, ordre } from '../../lib/lieu-carte';
  import { CHEMIN_OPERATION, nomOperation, operation } from '../../lib/operation.svelte';
  import type { BilanCarburant } from '../../types/BilanCarburant';
  import type { StationVoisine } from '../../types/StationVoisine';
  import DemiTour from './DemiTour.svelte';
  import LivrerBastion from './LivrerBastion.svelte';
  import NettoyerBastion from './NettoyerBastion.svelte';
  import { combattants, niveauCouvee, niveauRuche, quandRepousse, repousse, santeRuche, toutesRuches } from '../../lib/combat.svelte';
  import { enRonde } from '../../lib/ronde';

  // `sujet` : la possession choisie dans la colonne ; la carte se centre sur elle (D569).
  // `planete` : une autre planète que celle du colon se visite depuis la vue Espace (D570, D684) : on la
  // regarde, sans flotte ni ordre ; ses ruches suivent la même règle (visibles en K42).
  let { vue, sujet = SUJET_BASE, planete = jeu.planete }: { vue: VueBase; sujet?: Sujet; planete?: string } = $props();
  const visite = $derived(planete !== jeu.planete);
  type Autre = { capitale: Point; metropoles: Point[]; superviseurs: Point[]; ruches: Point[] };
  const autre = $derived(visite ? ((AUTRES as unknown as Record<string, Autre>)[planete] ?? null) : null);
  const nomPlanete = $derived((textes.jeu.planetes as Record<string, string>)[planete] ?? planete);
  /** Les noms des Métropoles de la planète visitée, dans l'ordre de sa carte (D585). */
  const villesAutre = $derived(jeu.catalogue!.metropole.planete.find((p) => p.id === planete)?.villes ?? []);

  const t = textes.jeu.planete;
  const refusTextes: Record<string, string> = textes.jeu.refus;
  const tf = textes.jeu.flotte;
  const missions: Record<string, { titre: string; texte: string }> = textes.jeu.missions;
  const couchesTextes: Record<Couche, string> = t.couches;
  /** Le nom d'une couche ; « Ta ligue · Trader » pour les bases de ta ligue (D700). */
  const couches = $derived.by((): Record<Couche, string> => {
    const ligue = vue.etat.ligue;
    const nom = ligue ? (textes.jeu.ligues.liste as Record<string, { nom: string }>)[ligue]?.nom ?? ligue : '';
    return { ...couchesTextes, ligue: remplir(couchesTextes.ligue, { nom }) };
  });
  /** Les couches de la légende : « Ta ligue » seulement si le joueur en a une. */
  const couchesListees = $derived(COUCHES.filter((c) => c !== 'ligue' || vue.etat.ligue));
  const details = t.details;
  const carte = jeu.catalogue!.carte;
  /** Les bases des autres colons (D583), demandées une fois en jeu libre. */
  let voisins = $state<Voisin[]>([]);
  const libreCarte = $derived(vue.etat.tutoriel >= TUTO.LIBRE);
  $effect(() => {
    if (visite || !libreCarte) return;
    void api
      .voisins()
      .then((r) => {
        voisins = publics.colonies = r.voisins;
        publics.liste = r.interets;
        publics.pris = r.butins_pris;
        publics.raids = r.raids;
        publics.stations = r.stations;
        publics.abandonnees = r.voisins.filter((v) => v.abandonnee);
      })
      .catch(() => (voisins = []));
  });
  // Les points devenus publics (D631) changent vite : la carte les redemande chaque minute.
  $effect(() => {
    if (visite || !libreCarte) return;
    return enRonde(() => {
      void api
        .voisins()
        .then((r) => {
          voisins = publics.colonies = r.voisins;
          publics.liste = r.interets;
          publics.pris = r.butins_pris;
          publics.raids = r.raids;
          publics.stations = r.stations;
          publics.abandonnees = r.voisins.filter((v) => v.abandonnee);
        })
        .catch(() => {});
    }, 60_000);
  });
  // Les raids (D685) : sur une autre planète, les colonies de ses colons ; une flotte armée en escale
  // dans une de ses Métropoles peut partir en raider une.
  const tr = textes.jeu.raid;
  const abris: Record<string, string> = tr.abris;
  // D1822, D1823 : ce que le Raider ou le Support a déjà fait aujourd'hui.
  const fait = $derived(journee(vue.etat, vue.maintenant));
  /** D1833 : ce que paie la ligue Support, par geste : contre une horde sur un bastion, puis contre un pillard n'importe où. */
  const paieHorde = (): [string, string][] => [
    [ts.paie_epargne, `${nombre(jeu.catalogue!.metiers.support.bastion.tx_par_point)} ${monnaie.sigle}`],
    ...(fait.betes >= 1 ? [[ts.paie_deja, nombre(fait.betes)] as [string, string]] : []),
    [ts.paie_betes, `${nombre(primeBetes(jeu.catalogue!, 10, fait.betes))} ${monnaie.sigle}`],
  ];
  const paiePillard = (): [string, string][] => [
    [ts.paie_pillard, `${nombre(jeu.catalogue!.metiers.support.prime_par_point_tx, 1)} ${monnaie.sigle}`],
    [ts.paie_soin, ts.paie_soin_valeur],
  ];
  /** D1844 : mes salves en vol vers cette planète. */
  const mesTirs = $derived(mesVols(vue).filter((v) => v.planete === planete));
  let colonies = $state<Colonie[]>([]);
  $effect(() => {
    if (!visite || !libreCarte) return;
    const visitee = planete;
    // D1452 : relues quand un raid part ou s'achève : le délai avant d'y revenir a changé.
    void enRaid.length;
    // D1804 : et après une salve de mon Lance-missiles, sa défense.
    void mesTirs.length;
    void api
      .colonies(visitee)
      .then((r) => {
        if (visitee === planete) colonies = r.colonies;
      })
      .catch(() => (colonies = []));
  });
  // D952 : les trains chargés d'une course sur la planète visitée ; une flotte en escale peut en piller un.
  const tp = textes.jeu.pillage;
  let trainsVus = $state<TrainVu[]>([]);
  $effect(() => {
    if (!libreCarte) return;
    const visitee = planete;
    const lireTrains = () =>
      void api
        .trains(visitee)
        .then((r) => {
          if (visitee === planete) trainsVus = r.trains;
        })
        .catch(() => (trainsVus = []));
    lireTrains();
    return enRonde(lireTrains, 30_000);
  });
  /** Où est un train à cet instant, sur sa ligne (en gare avant son départ). */
  function placeTrain(tv: TrainVu, quand: number): Point {
    const part = Math.min(1, Math.max(0, (quand - tv.depart) / Math.max(1, tv.arrivee - tv.depart)));
    return [tv.point_de[0] + (tv.point_vers[0] - tv.point_de[0]) * part, tv.point_de[1] + (tv.point_vers[1] - tv.point_de[1]) * part];
  }
  // D1165 : l'état des infrastructures de l'État de sa planète (abîmées : liseré rouge, ce qu'elles coûtent à la Capitale).
  let fichesInfra = $state<Record<string, FicheInfrastructure>>({});
  $effect(() => {
    if (!libreCarte) return;
    const ici = planete;
    void api
      .infrastructures(ici)
      .then((r) => {
        if (ici === planete) fichesInfra = Object.fromEntries(r.map((f) => [f.id, f]));
      })
      .catch(() => (fichesInfra = {}));
  });
  // D1821 : les structures de l'État de la planète visitée, comme cibles : leur état, leur système contre-mesure, et ses bastions.
  let cibles = $state<Record<string, CibleVue>>({});
  $effect(() => {
    if (!visite || !libreCarte) return;
    const visitee = planete;
    // Relues après une salve, et quand une de mes flottes part ou revient.
    void mesTirs.length;
    void enRaid.length;
    void api
      .cibles(visitee)
      .then((r) => {
        if (visitee === planete) cibles = r;
      })
      .catch(() => (cibles = {}));
  });
  /** D1458 : l'état d'un barrage, et sa crue s'il a cédé. */
  function texteBarrage(f: FicheInfrastructure): string {
    if (f.crue_fin != null) return remplir(t.barrage_crue, { etat: nombre(f.etat_pct), temps: dureeJeuReel(Math.max(0, f.crue_fin - lent)) });
    return f.etat_pct < 99.5 ? remplir(t.barrage_abime, { etat: nombre(f.etat_pct) }) : t.barrage_tient;
  }
  /** D1311 : le nom d'un vaisseau vu sur la carte, selon sa sorte. */
  function nomTrain(tv: TrainVu): string {
    if (tv.course.startsWith('capitale:')) return tp.nom_capitale;
    if (tv.course.startsWith('convoi:')) return remplir(tp.nom_convoi, { colon: tv.logistic });
    if (tv.course.startsWith('ville:')) return remplir(tp.nom_ville, { ville: nomStructure(tv.logistic) });
    if (tv.course.startsWith('reparateurs:')) return tp.nom_reparateurs;
    if (tv.course.startsWith('flotte:')) return remplir(tp.nom_flotte, { colon: tv.logistic });
    if (tv.course.startsWith('cargo:')) return remplir(tp.nom_cargo, { colon: tv.logistic });
    return remplir(tp.nom, { logistic: tv.logistic });
  }
  function texteTrain(tv: TrainVu): string {
    const temps = dureeJeuReel(Math.max(0, tv.arrivee - lent));
    // D1311 : les autres vaisseaux de sa planète, dans son champ de détection.
    if (!visite && tv.course.startsWith('ville:')) {
      const objets = tv.objets.length ? tv.objets.map((o) => nomObjet(o)).join(', ') : tp.a_vide;
      return `${remplir(tp.texte_ville, { de: nomStructure(tv.de), vers: nomStructure(tv.vers), objets, temps })}`;
    }
    if (!visite && tv.course.startsWith('reparateurs:')) {
      return `${remplir(tp.texte_reparateurs, { vers: nomStructure(tv.vers), temps })}`;
    }
    if (!visite && tv.course.startsWith('flotte:')) {
      return `${remplir(tp.texte_flotte, { colon: tv.logistic, n: tv.tourelles, temps })}`;
    }
    if (!visite && tv.course.startsWith('cargo:')) {
      return `${remplir(tp.texte_cargo, { colon: tv.logistic, temps })}`;
    }
    // D1165 : un train d'État de sa planète : sa ligne et ce qu'il porte.
    if (!visite && tv.course.startsWith('capitale:')) {
      return remplir(tp.texte_etat, {
        de: nomStructure(tv.de),
        vers: nomStructure(tv.vers),
        objets: tv.objets.length ? tv.objets.map((o) => nomObjet(o)).join(', ') : tp.a_vide,
        temps: dureeJeuReel(Math.max(0, tv.arrivee - lent)),
      });
    }
    // D960 : un convoi de colis (une flotte) : ses véhicules armés, sa gare.
    if (tv.course.startsWith('convoi:')) {
      return remplir(tp.texte_convoi, {
        vers: nomStructure(tv.vers),
        poids: poids(tv.poids_kg),
        n: tv.tourelles,
        temps: dureeJeuReel(Math.max(0, tv.arrivee - lent)),
      });
    }
    return remplir(tp.texte, {
      de: nomStructure(tv.de),
      vers: nomStructure(tv.vers),
      poids: poids(tv.poids_kg),
      n: tv.tourelles,
      temps: dureeJeuReel(Math.max(0, tv.arrivee - lent)),
    });
  }
  async function pillerTrain(numero: number, tv: TrainVu): Promise<void> {
    await demander(
      () => api.pillerTrain({ flotte: numero, course: tv.course }),
      remplir(tp.parti, { nom: nomFlotte(vue, numero), logistic: tv.logistic }),
    );
  }
  const villesIci = $derived(jeu.catalogue!.metropole.planete.find((p) => p.id === planete)?.villes ?? []);
  /** Mes flottes en escale sur cette planète, armées : elles peuvent raider. */
  const raideuses = $derived(
    visite
      ? flottesFormees(vue).filter((f) => {
          const ville = escale(f.flotte, vue.maintenant);
          return ville !== null && villesIci.includes(ville) && combattants(f.flotte) > 0;
        })
      : [],
  );
  // L'état des Superviseurs de la planète montrée (D817) : l'autre planète peut les saboter.
  let etatsSup = $state<EtatSuperviseur[]>([]);
  // D829 : les structures d'État par rang (Superviseurs, puis Métropoles et Capitale).
  let structuresSup = $state<string[]>([]);
  let rayonSup = $state(0);
  // D847 : les structures d'État que l'Essaim de la planète montrée a prises.
  let prisesSup = $state<string[]>([]);
  const prises = $derived(new Set(libreCarte ? prisesSup : visite ? [] : (vue.etat.structures_prises ?? [])));
  $effect(() => {
    if (!libreCarte) return;
    const montree = planete;
    const lireSup = () =>
      void api
        .superviseurs(montree)
        .then((r) => {
          if (montree === planete) {
            etatsSup = r.etats;
            structuresSup = r.structures;
            prisesSup = r.prises;
            rayonSup = r.rayon_u;
          }
        })
        .catch(() => {});
    lireSup();
    return enRonde(lireSup, 60_000);
  });
  /** Le texte de la fiche d'un Superviseur, avec son état. */
  function texteSup(i: number): string {
    if (prises.has(`superviseur:${i}`)) return tr.prise_essaim;
    const e = etatsSup[i];
    // En visite, son état est sur la ligne de sa défense (D1821).
    if (!e || e.pct >= 100 || (visite && !e.infeste)) return '';
    const etat = e.infeste ? tr.superviseur_hs : remplir(tr.etat_superviseur, { pct: Math.round(e.pct) });
    return etat;
  }
  async function saboter(numero: number, rang: number, par: ParOu): Promise<void> {
    await demander(
      () => api.saboter({ flotte: numero, planete, superviseur: rang, etapes: par.map((p): [number, number] => [p[0], p[1]]) }),
      remplir(tr.sabote, { nom: nomFlotte(vue, numero), n: rang + 1 }),
    );
  }
  /** D829 : saboter une Métropole ou la Capitale de la planète visitée. */
  async function saboterStructure(numero: number, cible: string, par: ParOu): Promise<void> {
    await demander(
      () => api.saboter({ flotte: numero, planete, superviseur: 0, cible, etapes: par.map((p): [number, number] => [p[0], p[1]]) }),
      remplir(tr.sabote_structure, { nom: nomFlotte(vue, numero), cible: nomStructure(cible, planete) }),
    );
  }
  /** La structure de l'État que montre la fiche, sur la planète visitée ou la sienne : sa clé. */
  function cleStructure(f: NonNullable<typeof fiche>): string | null {
    if (f.infra === 'mine' || f.infra === 'barrage') return `infra:${f.id}`;
    return soutenable(f)?.cle ?? null;
  }
  /** L'état d'une Métropole ou de la Capitale sabotée (D829), s'il n'est pas à 100 %. */
  function etatStructure(cible: string): string | null {
    if (prises.has(cible)) return tr.prise_essaim;
    const e = etatsSup[structuresSup.indexOf(cible)];
    if (!e || e.pct >= 100) return null;
    return e.infeste ? tr.structure_hs : remplir(tr.etat_structure, { pct: Math.round(e.pct) });
  }
  /** Mes flottes parties raider une colonie de cette planète. */
  const enRaid = $derived(visite ? flottesFormees(vue).filter((f) => f.flotte.saut?.raid && villesIci.includes(f.flotte.saut.ville)) : []);
  /** D1452 : les colonies qu'on peut raider maintenant : cerclées de rouge sur la carte, et nommées dans le bandeau. */
  const raidables = $derived(visite && raideuses.length > 0 && vue.grade === 'major' ? colonies.filter((c) => !c.abri) : []);
  /** Les étapes de la route tracée par un Raider ; aucune : tout droit (D1840). */
  type ParOu = Point[];
  /** La Métropole où attend cette flotte, sur la planète visitée. */
  const escaleDe = (numero: number): Point | null => placeEscale(vue.etat.flottes[numero]);
  const placeEscale = (flotte: Flotte): Point | null => (autre?.metropoles[villesAutre.indexOf(escale(flotte, vue.maintenant) ?? '')] as Point | undefined) ?? null;
  /** D1452, D1840 : le temps de route de son escale à la cible, par ces étapes, comme le moteur (`raids::partir`). */
  function secondesRaid(flotte: Flotte, point: Point, etapes: Point[] = []): number | null {
    const depuis = placeEscale(flotte);
    const uS = (vitesseRoute(flotte) * JEU_PAR_REEL) / jeu.catalogue!.flottes.regles.km_par_u / 3600;
    if (!depuis || !(uS > 0)) return null;
    const lieux = [depuis, ...etapes, point];
    return Math.ceil(lieux.slice(1).reduce((long, p, i) => long + Math.hypot(...ecart(lieux[i], p)), 0) / uS);
  }
  const dureeVers = (point: Point) => (numero: number, etapes: Point[]) => secondesRaid(vue.etat.flottes[numero], point, etapes);
  // D1834 : la liste des cibles : ouverte d'elle-même quand une de mes flottes y attend un ordre (pas au téléphone, où elle
  // couvrirait la carte) ; choisir une cible la ferme.
  let listeCibles = $state(false);
  /** D1844 : de quoi attaquer ici : une flotte en escale, ou des missiles longue distance chargés chez moi. */
  const attaquant = $derived(visite && vue.grade === 'major' && (raideuses.length > 0 || (vue.etat.ligue === 'raider' && vue.etat.installes.includes('lance_missiles') && total(silo(jeu.catalogue!, vue)) > 0)));
  let cibleDemandee = '';
  $effect(() => {
    if (!attaquant || cibleDemandee === planete) return;
    cibleDemandee = planete;
    listeCibles = !ui.etroit && fiche === null && ui.ouvrirPoint === null;
  });
  function versCible(id: string) {
    const lieu = lieux.find((l) => l.id === id);
    if (!lieu) return;
    listeCibles = false;
    // D1837 : la cible et la flotte ensemble : la route se lit d'un coup d'œil.
    const depart = raideuses[0] ? placeEscale(raideuses[0].flotte) : null;
    if (depart && !ui.etroit) cadrerRoute([depart, lieu.point], true);
    else voyager(lieu.point, Math.max(z, NIVEAUX[1].z));
    choisir(lieu);
  }
  const versPoint = (point: Point): number | null => {
    const temps = raideuses.map((f) => secondesRaid(f.flotte, point)).filter((x) => x !== null);
    return temps.length > 0 ? Math.min(...temps) : null;
  };
  // D1837, D1838 : ce que voient les radars de cette planète : autour des détecteurs de mes flottes de Raider, chez les autres ;
  // partout chez moi, si je suis Support et que ma colonie a un bâtiment Radar.
  let veille = $state.raw<Veille | null>(null);
  const aVeille = $derived(
    libreCarte &&
      (visite
        ? vue.etat.ligue === 'raider' && flottesFormees(vue).some((f) => f.flotte.saut && !f.flotte.saut.retour && villesIci.includes(f.flotte.saut.ville) && f.flotte.saut.arrivee <= vue.maintenant && porteDetecteur(f.flotte))
        : vue.etat.ligue === 'support' && vue.etat.installes.includes('radar')),
  );
  $effect(() => {
    const ou = planete;
    if (!aVeille) {
      veille = null;
      return;
    }
    const lire = () =>
      void api
        .veille(ou)
        .then((r) => {
          if (ou === planete) veille = r.sol.length > 0 ? r : null;
        })
        .catch(() => {});
    lire();
    return enRonde(lire, 30_000);
  });
  /** Celles de mes flottes qui portent un détecteur ici. */
  const detecteurs = $derived(visite ? (veille?.detecteurs ?? []).map((d) => d.flotte) : []);
  /** Le Raider la voit d'office ; le Support l'allume dans les filtres : sa carte sert à tout le reste. */
  const veilleMontree = $derived(veille !== null && (ui.veille ?? visite));
  const regard = $derived(visite ? ('raider' as const) : ('support' as const));
  const casesVeille = $derived.by(() => {
    const cases = veille === null ? null : lireCases((visite ? veille.detecteurs[0]?.vole : ui.veilleVol) ? veille.air : veille.sol);
    return cases && veille && !visite ? garder(cases, veille.postes) : cases;
  });
  const dessinVeille = $derived(veilleMontree && casesVeille ? dessinerCases(casesVeille) : null);
  /** Le champ de chaque détecteur, autour de sa flotte ; nul : la planète entière. */
  const champs = $derived.by((): Champ[] | null => {
    if (!visite || veille === null) return null;
    return veille.detecteurs.flatMap((d) => {
      const raid = vue.etat.flottes[d.flotte]?.saut?.raid;
      const depuis = autre?.metropoles[villesAutre.indexOf(vue.etat.flottes[d.flotte]?.saut?.ville ?? '')] as Point | undefined;
      if (!depuis) return [];
      return [{ point: raid ? placeRaid(depuis, raid as Parameters<typeof placeRaid>[1], lent) : depuis, rayon: d.portee_u }];
    });
  });
  /** D952 : mes flottes parties piller un train de cette planète. */
  const enPillage = $derived(visite ? flottesFormees(vue).filter((f) => f.flotte.saut?.pillage && villesIci.includes(f.flotte.saut.ville)) : []);
  // Les pillards en route vers une base de la planète (D688) : le sonar des Superviseurs ne les montre
  // que dans leur rayon (D826), et un colon d'ici peut leur couper la route. Ils roulent vite : relus toutes les 10 s.
  const ti = textes.jeu.interception;
  const tm = textes.jeu.tirs;
  let menaces = $state<Menace[]>([]);
  const lireMenaces = () =>
    void lireRadars()
      .then((liste) => (menaces = liste))
      .catch(() => {});
  $effect(() => {
    if (visite || !libreCarte) return;
    lireMenaces();
    return enRonde(lireMenaces, 10_000);
  });
  // D957 : les pilleurs d'autres planètes en route vers un train d'ici ; une flotte armée peut leur couper la route.
  let pilleursTrains = $state<PilleurVu[]>([]);
  $effect(() => {
    if (visite || !libreCarte) return;
    const lire = () =>
      void api
        .pilleursTrains()
        .then((r) => (pilleursTrains = r.pilleurs))
        .catch(() => {});
    lire();
    return enRonde(lire, 15_000);
  });
  async function intercepterPilleur(numero: number, p: PilleurVu): Promise<void> {
    await demander(
      () => api.intercepterPilleur({ flotte: numero, pillage: p.pillage }),
      remplir(tp.intercepte, { nom: nomFlotte(vue, numero), pilleur: p.pilleur }),
    );
    pilleursTrains = pilleursTrains.filter((x) => x.pillage !== p.pillage);
  }
  /** Mes flottes armées sur la planète : elles peuvent couper la route d'un pillard. */
  const chasseurs = $derived(visite ? [] : flottesFormees(vue).filter((f) => f.flotte.saut === null && combattants(f.flotte) > 0));
  async function intercepter(numero: number, m: Menace): Promise<void> {
    await demander(() => api.intercepter({ raid: m.id, flotte: numero }), remplir(ti.parti, { nom: nomFlotte(vue, numero), pillard: m.pillard }));
    lireMenaces();
  }
  // Couvrir un voisin (D689, D60) : une flotte armée part défendre la base d'un colon d'ici.
  const tc = textes.jeu.couverture;
  async function couvrir(numero: number, v: Voisin): Promise<void> {
    await demander(() => api.couvrir({ flotte: numero, base: v.nom }), remplir(tc.parti, { nom: nomFlotte(vue, numero), base: v.nom }));
  }
  // D1122 : une flotte armée part en soutien d'une structure de la planète (bastion, Superviseur, Métropole, Capitale).
  const ts = textes.jeu.soutien;
  async function soutenir(numero: number, structure: string, nom: string): Promise<void> {
    await demander(() => api.soutenir({ flotte: numero, structure }), remplir(ts.parti, { nom: nomFlotte(vue, numero), cible: nom }));
  }
  /** D1410 : le soutien demandé, à confirmer : son explication ne se lit qu’à ce moment-là. */
  let soutienDemande = $state<{ flotte: number; cle: string } | null>(null);
  /** D1127 : une flotte sur place détruit la horde de l'Essaim en soutien sur la structure infestée. */
  async function desinfecter(numero: number, structure: string, nom: string): Promise<void> {
    await demander(() => api.desinfecter({ flotte: numero, structure }), remplir(ts.desinfection, { nom: nomFlotte(vue, numero), cible: nom }));
    // L'état des structures, relu tout de suite (la fiche montre la désinfection).
    const r = await api.superviseurs(planete).catch(() => null);
    if (r) etatsSup = r.etats;
  }
  /** D1127 : la structure d'État (pas un bastion) est infestée par l'Essaim. */
  function infestee(cle: string): boolean {
    return !cle.startsWith('bastion:') && (etatsSup[structuresSup.indexOf(cle)]?.infeste ?? false);
  }
  /** La structure de la planète que montre la fiche, qu'une flotte peut soutenir : sa clé et son nom. */
  function soutenable(f: NonNullable<typeof fiche>): { cle: string; nom: string } | null {
    // D1458 : ni l'Iris, ni une mine, ni un barrage (le bouton y envoyait la flotte à la Capitale).
    if (f.infra) return null;
    if (f.bastion !== undefined) return { cle: `bastion:${f.bastion}`, nom: f.nom };
    if (f.couche === 'superviseur' && !f.plateforme) {
      const cle = `superviseur:${Number(f.id.slice('superviseur'.length))}`;
      return { cle, nom: nomStructure(cle) };
    }
    if (f.couche === 'metropole') return { cle: `metropole:${f.id}`, nom: nomStructure(`metropole:${f.id}`) };
    if (f.couche === 'capitale') return { cle: 'capitale', nom: nomStructure('capitale') };
    return null;
  }
  /** D1420 : une flotte part couper la route d'une horde en marche (un essaimage, ou une autre). */
  async function couperHorde(numero: number, horde: number): Promise<void> {
    await agir({ type: 'intercepter_horde', flotte: numero, horde }, remplir(th.interception_lancee, { nom: nomFlotte(vue, numero) }));
  }
  // D1812 : les plateformes de surveillance du Support : un Radar de la soute, laissé là où la flotte s'arrête.
  const tpl = textes.jeu.plateforme;
  const td = textes.jeu.depannage;
  const plateformes = $derived(visite ? [] : (vue.etat.plateformes ?? []).filter((p) => p.fin > instant));
  const autresPostes = $derived(veilleMontree && !visite ? veille!.postes.filter((p) => p.base !== jeu.nom && p.fin > instant) : []);
  // L'embuscade (D691, D52) : sur un point choisi, la flotte attend le premier pillard qui passe.
  const te = textes.jeu.embuscade;
  async function embusquer(numero: number, [x, y]: Point): Promise<void> {
    await demander(() => api.embusquer({ flotte: numero, x, y }), remplir(te.parti, { nom: nomFlotte(vue, numero) }));
  }
  const etape = $derived(vue.etat.tutoriel);
  const guide = $derived(etape < TUTO.LIBRE);

  /** `interet` : le point d'intérêt (D611) que ce lieu montre. */
  type Lieu = {
    id: string;
    couche: Couche;
    nom: string;
    point: Point;
    texte: string;
    interet?: PointInteret;
    /** Pour le point d'un autre colon (D631) : le nom de sa base. */
    autre?: string;
    /** Où livrer la marchandise de la mission (vert, D701). */
    livraison?: boolean;
    /** Un danger de la carte (D615). */
    danger?: Danger;
    /** Un point quelconque de la carte, choisi avec « Se déplacer » (D633). */
    libre?: boolean;
    /** Le niveau d'une couvée de l'Essaim (D654) : son symbole. */
    couvee?: number;
    /** La sorte d'un point d'intérêt : son cristal (D635). */
    roche?: string;
    /** Le butin d'un événement public (D636). */
    butin?: Butin;
    /** Un camp de marché noir que tu as découvert (D638). */
    camp?: CampNoir;
    /** D989 : l'Iris ou une mine industrielle de la Capitale. */
    infra?: 'iris' | 'mine' | 'ferme' | 'barrage' | 'station';
    /** D1556 : la sorte d'une infrastructure de l'État, pour son symbole. */
    sorte?: string;
    /** D1461 : la station marchande déployée d'un autre colon. */
    station?: StationVoisine;
    /** Une illustration au lieu d'un pictogramme (le camp, D656). */
    photo?: string;
    /** La colonie d'un colon de la planète visitée (D685). */
    colonie?: Colonie;
    /** D952 : un train chargé d'une course sur la planète visitée. */
    trainVu?: TrainVu;
    /** D1165 : une infrastructure de l'État abîmée. */
    abimee?: boolean;
    /** D1814 : la flotte d'un voisin qui appelle un Logistic. */
    appel?: AppelDepannage;
    /** D1812 : une de mes plateformes de surveillance, ou celle d'un autre Support (D1838). */
    plateforme?: Plateforme;
    poseePar?: string;
    /** Un pillard en route vers une base d'ici (D688). */
    menace?: Menace;
    /** D957 : un pilleur d'une autre planète en route vers un train d'ici. */
    pilleurTrain?: PilleurVu;
    /** La base d'un autre colon de ta planète, qu'une flotte peut couvrir (D689). */
    voisin?: Voisin;
    /** D847 : la planète de l'Essaim d'une couvée venue d'ailleurs (sa couleur). */
    essaim?: string;
    /** D847 : une structure d'État prise par l'Essaim de cette planète. */
    prise?: string;
    /** Un bastion du front (D861) : son rang dans la carte, et la couleur de son état. */
    bastion?: number;
    front?: string;
    /** D896 : une horde de l'Essaim en marche. */
    horde?: Horde;
    /** D1844 : une salve de missiles en vol. */
    vol?: Vol;
  };
  type TexteDanger = { nom: string; famille: string; effet: string };
  const textesDangers: Record<string, TexteDanger> = t.dangers;
  /** Les dangers de la carte (D615). */
  /** Essais (développement seulement) : des dangers posés à la main, à la place de ceux du serveur. */
  let dangersEssai = $state<Danger[] | null>(null);
  const dangersCarte = $derived(dangersEssai ?? vue.dangers ?? []);
  /** Les vers des sables (D820) : sous terre, seulement des vibrations vues en K42 ; sortis, une grande zone. */
  let versEssai = $state<Point | null>(null);
  const versSurgis = $derived(versEssai !== null ? [{ id: 'essai', point: versEssai, surgi: true } as unknown as NonNullable<typeof vue.vers>[number]] : (vue.vers ?? []).filter((v) => v.surgi));
  const versSousTerre = $derived((vue.vers ?? []).filter((v) => !v.surgi));
  /** Le ver sorti soulève une zone bien plus grande que le danger « Vers » dessiné (D820). */
  const grandeurSurgi = $derived.by(() => {
    const r = jeu.catalogue!.dangers.ver;
    const s = r ? sorteDanger(r.sorte) : undefined;
    return r && s ? r.rayon_surgi_u / s.rayon_u : 3;
  });
  const texteDanger = (sorte: string): TexteDanger => textesDangers[sorte] ?? { nom: sorte, famille: '', effet: '' };
  const sorteDanger = (sorte: string) => jeu.catalogue!.dangers.sorte.find((s) => s.id === sorte);
  const sortesInteret: Record<string, string> = t.interets;
  // D299 : les trois temps de la marée. D1575 : la marée haute se dit par son côté sur la carte (« à l’est »), pas « côté A » ;
  // il tourne avec la saison, le même sur toutes les planètes (mesuré sur les grilles des cartes).
  const COTES_MAREE: Record<Saison, Record<'a' | 'b', keyof typeof t.maree_cotes>> = {
    printemps: { a: 'ouest', b: 'est' },
    ete: { a: 'nord_ouest', b: 'sud_est' },
    automne: { a: 'est', b: 'ouest' },
    hiver: { a: 'nord_est', b: 'sud_ouest' },
  };
  const mareeEnMots = (saison: Saison, m: Maree): { nom: string; aide: string } => {
    if (m === 'mi') return { nom: t.maree_mi, aide: t.maree_mi_aide };
    const cote = t.maree_cotes[COTES_MAREE[saison][m]];
    return { nom: remplir(t.maree_pleine, { cote }), aide: remplir(t.maree_pleine_aide, { cote }) };
  };
  const mer = $derived(mareeEnMots(vue.saison, vue.temps_maree));
  const nomInteret = (sorte: string) => sortesInteret[sorte] ?? sorte;
  const textesButins: Record<string, string> = t.butins;
  /** Le camp de marché noir (D638) : ce qu'il vend, la prime, l'amende. */
  const regles = jeu.catalogue!.marche_noir;
  /** La flotte de la Capitale en route vers un camp dénoncé : de la Capitale au camp, en ligne droite. */
  const raidsEnRoute = $derived(
    publics.raids
      .filter((r) => r.depart <= instant && instant < r.arrivee)
      .map((r) => {
        const part = (instant - r.depart) / Math.max(1, r.arrivee - r.depart);
        const [dx, dy] = ecart(carte.capitale, r.point);
        return { camp: r.camp, point: [carte.capitale[0] + dx * part, carte.capitale[1] + dy * part] as Point };
      }),
  );
  const textesButinsDetails: Record<string, string> = t.butins_details;
  /** Ce qu'on récupère sur un point d'intérêt (D611, D631) : « Ferraille 60 kg, Plaque ×10 ». */
  function contenuInteret(p: PointInteret): string {
    const fiche = jeu.catalogue!.flottes.point_interet.find((s) => s.id === p.sorte);
    const contenu = Object.keys(p.contenu ?? {}).length > 0 ? p.contenu : (fiche?.contenu ?? {});
    return Object.entries(contenu)
      .map(([objet, q]) => objetCompte(objet, q ?? 0))
      .join(', ');
  }
  const mission = $derived(visite ? null : (vue.missions.find((m) => m.id === vue.etat.mission) ?? null));
  // --- Les flottes (D544) ------------------------------------------------------------------------
  // Une flotte en saut ou en escale n'est sur aucune carte de surface (D598).
  const flottes = $derived(visite ? [] : flottesFormees(vue).filter((f) => !f.flotte.saut));
  /** Celle à qui l'on donne des ordres. D1462 (Preda, 21/12 : « j'aimerais être libre, sans avoir de flotte sélectionnée ») :
   *  aucune tant qu'on n'en a pas choisi une, sauf pendant la prise en main. */
  // D1572 : une seule flotte et un lieu ouvert : c'est elle, sans avoir à la choisir ; la carte s'ouvre toujours libre.
  const menee = $derived(flottes.find((f) => f.numero === ui.flotte) ?? (guide || (flottes.length === 1 && ui.lieuCarte !== null) ? flottes[0] : null) ?? null);
  untrack(() => {
    if (!ordre.garde) ui.flotte = -1;
    ordre.garde = false;
  });
  /** La marchandise de la mission est déjà dans une soute : il n'y a plus rien à aller chercher. */
  const chargee = $derived(flottes.some((f) => f.flotte.mission !== null && f.flotte.mission === vue.etat.mission));

  const lieux = $derived.by((): Lieu[] => chrono('liste des lieux', (): Lieu[] => {
    if (autre !== null) {
      return [
        ...autre.ruches.map((point, i) => ({ id: `essaim${i}`, couche: 'essaim' as const, nom: t.ruche, point, texte: details.essaim })),
        ...autre.superviseurs.map((point, i) => ({
          id: `superviseur${i}`,
          couche: 'superviseur' as const,
          nom: remplir(t.superviseur, { n: i + 1 }),
          point,
          texte: texteSup(i),
        })),
        { id: 'capitale', couche: 'capitale', nom: couches.capitale, point: autre.capitale, texte: details.capitale },
        // D1458 : ses infrastructures et ses barrages, qu'une flotte en escale peut attaquer.
        ...Object.values(fichesInfra).map((f) => ({
          id: f.id,
          couche: 'capitale' as const,
          nom: (t.mines as Record<string, string>)[f.id] ?? nomDeInfra(f.id),
          point: f.point as Point,
          texte: f.sorte === 'barrage' ? `${t.barrage_texte} ${texteBarrage(f)}` : '',
          infra: f.sorte === 'barrage' ? ('barrage' as const) : ('mine' as const),
          sorte: f.sorte,
          abimee: f.etat_pct < 99.5,
        })),
        // D1821 : ses bastions, des cibles aussi.
        ...Object.entries(cibles).flatMap(([cle, c]) =>
          c.bastion
            ? [{ id: cle.replace(':', ''), couche: 'front' as const, nom: c.bastion[0], point: c.bastion[1] as Point, texte: '', bastion: Number(cle.slice('bastion:'.length)) }]
            : [],
        ),
        ...autre.metropoles.map((point, i) => ({
          id: villesAutre[i] ?? `metropole${i}`,
          couche: 'metropole' as const,
          nom: villesAutre[i] === undefined ? remplir(t.visite_metropole, { n: i + 1 }) : nomVille(villesAutre[i]),
          point,
          texte: t.visite_texte,
        })),
        ...colonies.map((c, i) => ({
          id: `colon${i}`,
          couche: 'colon' as const,
          nom: c.nom,
          point: c.point,
          texte: '',
          colonie: c,
        })),
        ...trainsVus
          .filter((tv) => tv.arrivee > lent)
          .map((tv) => ({
            id: `train${tv.course}`,
            couche: 'colon' as const,
            nom: nomTrain(tv),
            point: placeTrain(tv, lent),
            texte: texteTrain(tv),
            trainVu: tv,
          })),
      ];
    }
    const liste: Lieu[] = [
      // Les couvées de la planète, partagées entre colons (D682), et celles nées des nids (D683).
      ...toutesRuches(vue).map(({ ruche: i, point, nid }) => {
        // Le repère de la carte suit l'âge de la couvée (1 à 5) ; D1152 : son niveau va de 5 à 25.
        const couvee = Math.ceil(niveauRuche(i, vue) / 5);
        const sante = santeRuche(i, vue);
        const entamee = sante < 1 && repousse(vue, i) === null;
        // D847 : une couvée débarquée d'une planète perdue, aux couleurs de son Essaim.
        const essaim = vue.etat.couvees?.[i]?.essaim;
        const texte = entamee ? `${details.essaim} ${remplir(textes.jeu.combat.entamee, { pct: Math.round(sante * 100) })}` : details.essaim;
        return {
          id: `essaim${i}`,
          couche: 'essaim' as const,
          nom: remplir(essaim ? textes.jeu.combat.couvee_debarquee : nid ? textes.jeu.combat.couvee_niveau : textes.jeu.combat.ruche_niveau, { n: niveauCouvee(i, vue) }),
          point,
          texte: essaim ? `${remplir(textes.jeu.combat.venue_d_ailleurs, { de_planete: de((textes.jeu.planetes as Record<string, string>)[essaim] ?? essaim) })} ${texte}` : texte,
          couvee,
          essaim,
        };
      }),
      // Les bastions du front de l'Essaim (D861), de la couleur de leur état.
      ...bastionsCarte().map((b, i) => {
        const e = etatBastion(vue, i, heure());
        const statut = statutBastion(vue, i, e);
        return {
          id: `bastion${i}`,
          couche: 'front' as const,
          nom: remplir(textes.jeu.front.titre, { nom: b.nom }),
          point: b.point as Point,
          texte: '',
          bastion: i,
          // D1556 : en noir et blanc ; son liseré ne se colore que s'il va mal.
          front: statut === 'ok' ? undefined : COULEURS_FRONT[statut],
        };
      }),
      ...carte.superviseurs.map((point, i) => ({
        id: `superviseur${i}`,
        couche: 'superviseur' as const,
        nom: remplir(t.superviseur, { n: i + 1 }),
        point,
        texte: texteSup(i),
        prise: prises.has(`superviseur:${i}`) ? planete : undefined,
      })),
      // D1814 : les flottes qui appellent un Logistic.
      ...(visite ? [] : appels.liste).map((a) => ({
        id: cleAppel(a),
        couche: 'mission' as const,
        nom: remplir(td.titre, { base: a.base }),
        point: a.point as Point,
        texte: td.texte,
        appel: a,
      })),
      // D1812 : mes plateformes de surveillance, avec les Superviseurs : elles voient là où eux ne voient pas.
      ...plateformes.map((p, i) => ({
        id: `plateforme${i}`,
        couche: 'superviseur' as const,
        nom: tpl.nom,
        point: p.point as Point,
        texte: tpl.texte,
        plateforme: p,
      })),
      // D1838 : celles des autres Supports de la planète, avec la veille.
      ...autresPostes.map((p, i) => ({
        id: `poste${i}`,
        couche: 'superviseur' as const,
        nom: tpl.nom,
        point: p.point as Point,
        texte: tpl.texte_autre,
        plateforme: { point: p.point, radar: '', fin: p.fin, rayon_u: p.rayon_u },
        poseePar: p.base,
      })),
      {
        id: 'capitale',
        couche: 'capitale',
        nom: couches.capitale,
        point: carte.capitale,
        texte: prises.has('capitale') ? `${details.capitale} ${tr.prise_essaim}` : details.capitale,
        prise: prises.has('capitale') ? planete : undefined,
      },
      // D989 : l'Iris et les mines industrielles de la Capitale, sur la couche de la Capitale.
      ...(vue.infrastructures
        ? [
            { id: 'iris', couche: 'capitale' as const, nom: t.iris, point: vue.infrastructures.iris, texte: remplir(t.iris_texte, { tx: nombre(jeu.catalogue!.capitale.iris.peage_tx), temps: duree(jeu.catalogue!.capitale.iris.duree_s) }), infra: 'iris' as const },
            ...vue.infrastructures.mines.map((m) => ({
              id: m.id,
              couche: 'capitale' as const,
              nom: (t.mines as Record<string, string>)[m.id] ?? nomDeInfra(m.id),
              point: m.point,
              // D1104 : une ferme hydroponique dit ce qu'elle vend cette saison, puis aux autres.
              texte: m.ferme
                ? remplir(t.ferme_texte, {
                    maintenant: m.article.filter((a) => a.saison === vue.saison).map((a) => `${nomObjet(a.objet)} ${tauxFixe(a.prix_tx)} ${monnaie.sigle}/kg`).join(', ') || '—',
                    saisons: m.article.map((a) => `${(t.saisons as Record<string, string>)[a.saison ?? ''] ?? ''} : ${nomObjet(a.objet)}`).join(', '),
                  })
                : m.sorte === 'barrage'
                  ? t.barrage_texte
                : m.sorte !== 'mine'
                  ? m.article.map((a) => `${nomObjet(a.objet)} ${tauxFixe(a.prix_tx)} ${monnaie.sigle}/kg`).join(', ')
                  : remplir(t.mine_texte, { roches: m.article.map((a) => `${nomObjet(a.objet)} ${tauxFixe(a.prix_tx)} ${monnaie.sigle}/kg`).join(', ') }),
              infra: m.ferme ? ('ferme' as const) : m.sorte === 'barrage' ? ('barrage' as const) : ('mine' as const),
              sorte: m.sorte,
              abimee: (fichesInfra[m.id]?.etat_pct ?? 100) < 99.5,
            })).map((l) => {
              const f = fichesInfra[l.id];
              // D1458 : un barrage abîmé retient encore ; rompu, sa crue inonde la carte jusqu'à sa réparation.
              if (f && l.infra === 'barrage') return { ...l, texte: `${l.texte} ${texteBarrage(f)}` };
              return f && f.etat_pct < 99.5
                ? { ...l, texte: `${l.texte} ${remplir(t.infra_abimee, { etat: nombre(f.etat_pct), perte: nombre(f.perte_pct) })}` }
                : l;
            }),
          ]
        : []),
      ...Object.entries(carte.villes).map(([id, point]) => ({
        id,
        couche: 'metropole' as const,
        nom: nomVille(id),
        point: point!,
        texte: prises.has(`metropole:${id}`) ? `${sousVille(id)} ${tr.prise_essaim}` : sousVille(id),
        prise: prises.has(`metropole:${id}`) ? planete : undefined,
      })),
      // Les bases de ta ligue ont l'anneau de sa couleur ; on ne sait rien des autres (D700).
      ...voisins.map((v, i) => {
        const allie = v.allie && vue.etat.ligue !== undefined && vue.etat.ligue !== null;
        return {
          id: `colon${i}`,
          couche: allie ? ('ligue' as const) : ('colon' as const),
          nom: v.nom,
          point: v.point,
          // D1180 : une colonie abandonnée le dit.
          texte: v.abandonnee ? t.details.abandonnee : allie ? t.details.ligue : '',
          voisin: v,
        };
      }),
      // D1461 : les stations marchandes déployées des autres colons.
      ...publics.stations.map((st) => ({
        id: `station-${st.base}-${st.flotte}`,
        couche: 'colon' as const,
        nom: remplir(textes.jeu.etal.station_de, { nom: st.nom }),
        point: st.point,
        texte: textes.jeu.etal.station_texte,
        station: st,
        infra: 'station' as const,
      })),
      ...vue.etat.points_interet.map((p) => ({
        id: `interet${p.numero}`,
        couche: 'interet' as const,
        nom: nomInteret(p.sorte),
        point: p.point,
        texte: p.prive ? t.details.interet_debut : details.interet,
        interet: p,
      })),
      ...publics.liste.map((p) => ({
        id: `public-${p.base}-${p.point.numero}`,
        couche: 'interet' as const,
        nom: nomInteret(p.point.sorte),
        point: p.point.point,
        texte: t.details.interet_public,
        interet: p.point,
        autre: p.repere_par,
      })),
      // Les butins des événements publics (D636) : crash, attaque de l'Essaim, pluie de météorites.
      ...(vue.butins ?? [])
        .filter((b) => !publics.pris.includes(b.id))
        .map((b) => ({
          id: `butin-${b.id}`,
          couche: 'interet' as const,
          nom: textesButins[b.sorte] ?? b.sorte,
          point: b.point,
          texte: textesButinsDetails[b.sorte] ?? '',
          butin: b,
          // Un morceau de météorite est du minerai raffiné : son cristal (D635).
          roche: b.sorte === 'meteorites' ? Object.keys(b.contenu)[0] : b.sorte === 'nid' ? 'nid' : undefined,
        })),
      // Les camps de marché noir que tu as découverts (D638) : toi seul les vois.
      ...(vue.camps ?? []).map((c) => ({
        id: c.id,
        couche: 'interet' as const,
        nom: t.camp,
        point: c.point,
        texte: t.camp_texte,
        camp: c,
        photo: IMAGES.campNoir,
      })),
      // Sur la carte, ta base s'appelle simplement « Base » (Preda, D618).
      { id: 'base', couche: 'base', nom: t.base_nom, point: vue.base, texte: details.base },
    ];
    if (vue.etat.horde !== null) {
      liste.push({ id: 'horde', couche: 'essaim', nom: t.horde, point: vue.etat.horde, texte: t.horde_texte });
    }
    // Les dangers de la carte (D615) : les mêmes pour tous les colons de Teide.
    for (const g of vue.dangers ?? []) {
      const td = texteDanger(g.sorte);
      liste.push({ id: `danger-${g.id}`, couche: 'danger', nom: td.nom, point: g.point, texte: td.effet, danger: g });
    }
    // Le ver sorti du sable, qui fonce sur une flotte au sol (D820).
    for (const v of versSurgis) {
      const g: Danger = { id: `ver-${v.id}`, sorte: 'vers', point: v.point, debut: lent, fin: lent };
      liste.push({ id: `ver-${v.id}`, couche: 'danger', nom: textes.jeu.vers.nom, point: v.point, texte: textes.jeu.vers.texte, danger: g });
    }
    if (mission !== null && !chargee) {
      liste.push({
        id: 'mission',
        couche: 'mission',
        nom: missions[mission.id].titre,
        point: mission.retrait,
        texte: missions[mission.id].texte,
      });
    }
    // D1165 (D1164), D1311 : les trains, convois, flottes et cargos qui passent dans le champ de détection de ta base ou
    // de tes véhicules.
    for (const tv of trainsVus.filter((x) => x.arrivee > lent)) {
      liste.push({ id: `train${tv.course}`, couche: 'colon', nom: nomTrain(tv), point: placeTrain(tv, lent), texte: texteTrain(tv), trainVu: tv });
    }
    // La marchandise est en soute : la carte montre où la livrer (vert, D701). Pas pendant la prise en main.
    if (mission !== null && chargee && !guide) {
      liste.push({
        id: 'livraison',
        couche: 'mission',
        nom: missions[mission.id].titre,
        point: mission.livraison,
        texte: missions[mission.id].texte,
        livraison: true,
      });
    }
    return liste;
  }));

  // --- Le point de vue : centre de l'écran et zoom -----------------------------------------------
  let largeur = $state(0);
  let hauteur = $state(0);
  let centre = $state<Point>([2400, 1500]);
  let z = $state(1);
  const echelle = $derived(Math.max(largeur / carte.largeur, hauteur / carte.hauteur) * z);
  const niveau = $derived(niveauDe(z));
  $effect(() => {
    ui.zoom = niveau;
  });

  /** L'IA n'a pas encore parlé du zoom : la carte reste en K (demande de Preda). */
  const bloque = $derived(
    guide &&
      (etape < TUTO.DECOUVRIR_CARTE || visio.etape !== etape || visio.file.slice(1).some((r) => r.attend === 'zoom:1')),
  );
  /** Sur PC, le visiophone est posé sur la droite de la carte. */
  const libre = $derived(ui.etroit ? largeur : largeur - 298);

  function boucler([x, y]: Point): Point {
    const dans = (v: number, taille: number) => ((v % taille) + taille) % taille;
    return [dans(x, carte.largeur), dans(y, carte.hauteur)];
  }
  const borneZ = (v: number) => Math.max(1, Math.min(zoomMax(Math.max(largeur / carte.largeur, hauteur / carte.hauteur)), v));
  const moinsDeMouvement = () => window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  /** Change de zoom en gardant sous le curseur le même endroit de la carte. */
  function zoomer(vers: number, sx = largeur / 2, sy = hauteur / 2) {
    if (bloque) return;
    arreter();
    poserZoom(vers, sx, sy);
  }
  function poserZoom(vers: number, sx: number, sy: number) {
    const avant = echelle;
    const x = centre[0] + (sx - largeur / 2) / avant;
    const y = centre[1] + (sy - hauteur / 2) / avant;
    z = borneZ(vers);
    centre = boucler([x - (sx - largeur / 2) / echelle, y - (sy - hauteur / 2) / echelle]);
  }
  // D1752 : le zoom glisse jusqu'à sa cible au lieu de sauter d'un cran à l'autre ; un cran de plus en route la repousse.
  let approche = $state(false);
  let trameZoom = 0;
  let zVise = 1;
  let ancreZoom: Point = [0, 0];
  function approcher(facteur: number, sx = largeur / 2, sy = hauteur / 2) {
    if (bloque) return;
    const depuis = approche ? zVise : z;
    if (moinsDeMouvement()) return zoomer(depuis * facteur, sx, sy);
    if (enVoyage || (elan && tenues.size === 0)) arreter();
    zVise = borneZ(depuis * facteur);
    ancreZoom = [sx, sy];
    if (approche) return;
    approche = true;
    let avant = performance.now();
    const pas = (t: number) => {
      const dt = Math.min(50, Math.max(0, t - avant));
      avant = t;
      const reste = Math.log(zVise / z);
      const fini = Math.abs(reste) < 0.002;
      poserZoom(fini ? zVise : z * Math.exp(reste * (1 - Math.exp(-dt / 65))), ...ancreZoom);
      if (fini) approche = false;
      else trameZoom = requestAnimationFrame(pas);
    };
    trameZoom = requestAnimationFrame(pas);
  }
  // D1752 : la carte lancée glisse encore un peu, et se déplace au clavier : flèches ou touches ZQSD (leur place sur le clavier).
  const SENS: Record<string, Point> = { ArrowLeft: [-1, 0], KeyA: [-1, 0], ArrowRight: [1, 0], KeyD: [1, 0], ArrowUp: [0, -1], KeyW: [0, -1], ArrowDown: [0, 1], KeyS: [0, 1] };
  const tenues = new Set<string>();
  let elan = $state(false);
  let trameElan = 0;
  /** En pixels par milliseconde. */
  let vitesse: Point = [0, 0];
  function pousser() {
    if (elan) return;
    elan = true;
    let avant = performance.now();
    const pas = (t: number) => {
      const dt = Math.min(50, Math.max(0, t - avant));
      avant = t;
      let [x, y] = [0, 0];
      for (const c of tenues) [x, y] = [x + SENS[c][0], y + SENS[c][1]];
      const n = Math.hypot(x, y) || 1;
      const k = 1 - Math.exp(-dt / (tenues.size > 0 ? 90 : 260));
      vitesse = [vitesse[0] + (x / n - vitesse[0]) * k, vitesse[1] + (y / n - vitesse[1]) * k];
      centre = boucler([centre[0] + (vitesse[0] * dt) / echelle, centre[1] + (vitesse[1] * dt) / echelle]);
      if (tenues.size === 0 && Math.hypot(...vitesse) < 0.02) elan = false;
      else trameElan = requestAnimationFrame(pas);
    };
    trameElan = requestAnimationFrame(pas);
  }

  // Le voyage vers un lieu : la carte glisse jusqu'à lui.
  let voyage = 0;
  let enVoyage = $state(false);
  function arreter() {
    enVoyage = approche = elan = false;
    vitesse = [0, 0];
    cancelAnimationFrame(voyage);
    cancelAnimationFrame(trameZoom);
    cancelAnimationFrame(trameElan);
  }
  function voyager(vers: Point, zoom: number) {
    arreter();
    const depart = untrack(() => centre);
    const z0 = untrack(() => z);
    const [dx, dy] = ecart(depart, vers);
    const debut = performance.now();
    // Un long voyage prend plus de temps : le joueur voit où il va.
    const route = Math.hypot(dx, dy) / carte.largeur + Math.abs(Math.log(zoom / z0)) / 4;
    const duree = moinsDeMouvement() ? 1 : 900 + Math.min(1, route * 2) * 1400;
    const pas = (maintenant: number) => {
      const brut = Math.min(1, Math.max(0, (maintenant - debut) / duree));
      const p = brut * brut * (3 - 2 * brut);
      z = z0 * (zoom / z0) ** p;
      centre = boucler([depart[0] + dx * p, depart[1] + dy * p]);
      if (brut < 1) voyage = requestAnimationFrame(pas);
      else enVoyage = false;
    };
    enVoyage = true;
    voyage = requestAnimationFrame(pas);
  }
  $effect(() => () => [voyage, trameZoom, trameElan].forEach(cancelAnimationFrame));

  /** Cadre plusieurs points dans la partie libre de la carte (`bas` : hauteur cachée en bas). */
  function cadrer(points: Point[], bas = 0, cote = 0) {
    if (largeur === 0 || hauteur === 0 || points.length === 0) return;
    const ecarts = points.map((p) => ecart(points[0], p));
    const xs = ecarts.map((e) => e[0]);
    const ys = ecarts.map((e) => e[1]);
    const [x0, x1, y0, y1] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
    const plein = Math.max(largeur / carte.largeur, hauteur / carte.hauteur);
    // D1518 : `cote`, ce que la fiche couvre à droite (téléphone couché) ; les marges y sont plus petites, la carte aussi.
    const [mx, my] = ui.couche ? [100, 130] : [180, 230];
    const tient = Math.min((libre - cote - mx) / Math.max(1, x1 - x0), (hauteur - bas - my) / Math.max(1, y1 - y0)) / plein;
    const zoom = Math.max(1, Math.min(NIVEAUX[2].z, tient));
    const decale = (largeur - libre + cote) / 2 / (plein * zoom);
    voyager([points[0][0] + (x0 + x1) / 2 + decale, points[0][1] + (y0 + y1) / 2 + bas / 2 / (plein * zoom)], zoom);
  }

  /** D1565 (un joueur, 23/12 : « sur mobile, désactiver le dézoom de la carte quand on veut envoyer quelqu'un ») : montre un
   *  point sans jamais toucher au zoom ; la carte glisse juste ce qu'il faut pour le sortir de dessous la fiche (`bas`,
   *  `cote` : ce qu'elle couvre en bas ou à droite), et ne bouge pas s'il est déjà bien en vue. */
  function degager(point: Point, bas = 0, cote = 0) {
    if (largeur === 0 || hauteur === 0) return;
    const echelle = Math.max(largeur / carte.largeur, hauteur / carte.hauteur) * z;
    const [dx, dy] = ecart(centre, point);
    const [x, y] = [largeur / 2 + dx * echelle, hauteur / 2 + dy * echelle];
    const borner = (v: number, de: number, a: number) => (a < de ? (de + a) / 2 : Math.min(a, Math.max(de, v)));
    const vx = borner(x, 60, libre - cote - 60);
    const vy = borner(y, ui.couche ? 70 : 110, hauteur - bas - 60);
    if (Math.hypot(vx - x, vy - y) < 2) return;
    voyager([centre[0] + (x - vx) / echelle, centre[1] + (y - vy) / echelle], z);
  }

  // --- Le sujet (D569) : la base, une flotte ou une Métropole ; en jeu libre, la carte s'ouvre sur lui,
  // au zoom de référence K4, et y retourne quand on choisit une autre possession dans la colonne.
  function pointDu(s: Sujet): Point {
    if (s.genre === 'flotte') {
      const flotte = vue.etat.flottes[s.numero];
      return flotte ? placeDe(flotte, heure()) : vue.base;
    }
    if (s.genre === 'metropole') return carte.villes[s.ville ?? vue.etat.metropole] ?? vue.base;
    return vue.base;
  }
  const cleSujet = $derived(JSON.stringify(sujet));
  let sujetVu: string | null = null;
  $effect(() => {
    const cle = cleSujet;
    if (largeur === 0) return;
    if (autre !== null) {
      // Une planète visitée s'ouvre en K4 (zoom de référence), sur la flotte qui y attend un ordre ou qui y est partie en
      // raid (D1837), sinon sur sa Capitale.
      if (sujetVu === planete) return;
      untrack(() => {
        arreter();
        const point = (raideuses[0] && placeEscale(raideuses[0].flotte)) ?? mesRaids[0]?.point ?? autre!.capitale;
        z = NIVEAUX[1].z;
        centre = boucler([point[0] + (largeur - libre) / 2 / (Math.max(largeur / carte.largeur, hauteur / carte.hauteur) * z), point[1]]);
      });
      sujetVu = planete;
      return;
    }
    if (guide || cle === sujetVu) return;
    untrack(() => {
      // Le visiophone couvre la droite de la carte sur PC : le sujet se place au milieu de la partie libre.
      const point = pointDu(sujet);
      const vers: Point = [point[0] + (largeur - libre) / 2 / (Math.max(largeur / carte.largeur, hauteur / carte.hauteur) * NIVEAUX[1].z), point[1]];
      if (sujetVu === null) {
        arreter();
        z = NIVEAUX[1].z;
        centre = boucler(vers);
      } else voyager(vers, NIVEAUX[1].z);
      sujetVu = cle;
    });
  });

  // L'IA présente un élément : la carte s'arrange pour qu'on le voie.
  const presente = $derived(visio.file[0]?.montre?.startsWith('carte:') ? visio.file[0].montre.slice(6) : null);
  // Ce qu'elle a ouvert, elle le referme : sur Celean, la légende restée là couvrait la Métropole à cliquer.
  let ouvertParElle = false;
  $effect(() => {
    if (presente === null) {
      untrack(() => {
        if (!ouvertParElle) return;
        ouvertParElle = false;
        legende = false;
        filtres = false;
      });
      return;
    }
    untrack(() => {
      if (presente === 'coordonnees') return;
      if (presente === 'maree') return voyager(vue.base, 1.8);
      if (presente === 'horde') return viser();
      ouvertParElle = true;
      filtres = true;
      // La légende se replie pour ne pas recouvrir la mission à cliquer.
      legende = presente !== 'mission';
      if (presente === 'base') return voyager(vue.base, NIVEAUX[1].z);
      if (presente === 'mission' && mission) return cadrer([vue.base, mission.retrait]);
      // L'Essaim : son plus grand nid vu de loin, puis de tout près (D545).
      if (presente === 'essaim') return voyager(carte.nid, NIVEAUX[1].z);
      if (presente === 'nid') return voyager(carte.nid, NIVEAUX[2].z);
      // Les forts du Front (D861) : le plus proche qui tient une ruche, en K4 ; puis de près, avec l'anneau de sa ruche.
      if (presente === 'front' || presente === 'front_anneau') {
        const fort = fortPresente();
        if (fort) return presente === 'front' ? voyager(fort.point, NIVEAUX[1].z) : cadrer([fort.point, fort.ruche]);
      }
      // La Capitale et les Superviseurs : on zoome sur le plus proche (K4).
      if (presente === 'capitale' || presente === 'superviseur') {
        const plus = lieux.filter((l) => l.couche === presente).sort((a, b) => Math.hypot(...ecart(vue.base, a.point)) - Math.hypot(...ecart(vue.base, b.point)))[0];
        if (plus) return voyager(plus.point, NIVEAUX[1].z);
      }
      // Les trois Métropoles, l'une après l'autre : la carte voyage de l'une à l'autre.
      const ville = carte.villes[presente];
      if (ville) return voyager(ville, 2.2);
      // Les autres éléments sont partout : on regarde la planète entière, autour du plus proche.
      const memes = lieux.filter((l) => l.couche === presente);
      const loin = (l: Lieu) => Math.hypot(...ecart(vue.base, l.point));
      const proche = memes.sort((a, b) => loin(a) - loin(b))[0];
      if (proche) voyager(proche.point, presente === 'capitale' ? 1 : 1.3);
    });
  });
  // La marée monte et descend sur la carte le temps que l'IA en parle (D545).
  let maree = $state(0);
  $effect(() => {
    if (presente !== 'maree') {
      maree = 0;
      return;
    }
    const debut = performance.now();
    let image = 0;
    const pas = (maintenant: number) => {
      // Un aller-retour en 5 secondes, avec un arrêt de chaque côté pour comparer.
      const onde = 0.5 - Math.cos(((maintenant - debut) / 5000) * 2 * Math.PI) * 0.9;
      maree = Math.max(0, Math.min(1, onde));
      image = requestAnimationFrame(pas);
    };
    image = requestAnimationFrame(pas);
    return () => cancelAnimationFrame(image);
  });

  // Les flottes en route avancent en continu, pas une fois par seconde.
  let instant = $state(heure());
  // D1308 (fluidité de la carte) : la liste des lieux (une soixantaine, avec les trains vus) et le rangement des repères
  // ne se refont plus à chaque image quand quelque chose roule, mais 10 fois par seconde (temps réel) ; les flèches des
  // flottes, les hordes, les pillards et les raids restent à chaque image.
  let lent = $state(heure());
  let lentVu = 0;
  /** D1844 : les salves qui survolent la planète montrée : les miennes, et chez moi celles que les radars voient. */
  const volsIci = $derived([...mesTirs, ...(visite ? [] : volsVus(radars.missiles).filter((v) => v.planete === planete))]);
  const roule = $derived(
    flottes.some((f) => f.flotte.trajet !== null) || enRaid.length > 0 || menaces.length > 0 || pilleursTrains.length > 0 || volsIci.some((v) => v.entree <= vue.maintenant && vue.maintenant < v.arrivee),
  );
  const volsCarte = $derived(
    volsIci.flatMap((v): Lieu[] => {
      const point = placeVol(v, instant);
      return point ? [{ id: `missiles${v.id}`, couche: 'colon', nom: v.emplacement === null ? remplir(tm.de, { nom: v.tireur }) : tm.miens, point, texte: '', vol: v }] : [];
    }),
  );
  /** Mes flottes en raid sur la carte visitée : de leur Métropole à la colonie, tout droit ou par leur route discrète (D1803). */
  const mesRaids = $derived([
    ...enPillage.map((f) => {
      const s = f.flotte.saut!;
      const p = s.pillage!;
      const depuis = autre?.metropoles[villesAutre.indexOf(s.ville)] ?? p.point;
      const part = Math.min(1, Math.max(0, (instant - p.depart) / Math.max(1, p.rencontre - p.depart)));
      return { numero: f.numero, nom: nomFlotte(vue, f.numero), point: [depuis[0] + (p.point[0] - depuis[0]) * part, depuis[1] + (p.point[1] - depuis[1]) * part] as Point };
    }),
    ...enRaid.flatMap((f) => {
      const s = f.flotte.saut!;
      const r = s.raid!;
      const depuis = autre?.metropoles[villesAutre.indexOf(s.ville)] ?? r.point;
      return [{ numero: f.numero, nom: nomFlotte(vue, f.numero), point: placeRaid(depuis, r, instant) }];
    }),
  ]);
  /** Où en est ce raid, en une phrase. */
  function suiviRaid(f: { numero: number; flotte: Flotte }): string {
    const r = f.flotte.saut!.raid!;
    const retour = r.demi_tour != null;
    const phrase = !retour ? (r.eclaireur ? tr.eclaireur.en_route : tr.en_route) : r.charge ? tr.retour_charge : r.eclaireur && r.demi_tour! >= r.arrivee ? tr.eclaireur.retour : tr.demi_tour;
    return remplir(phrase, { nom: nomFlotte(vue, f.numero), temps: rebours(Math.max(0, (retour ? finRaid(r) : r.arrivee) - instant)) });
  }
  /** Leurs routes : on voit par où elles passent, et ce qui les attend (D1837). */
  const routesRaid = $derived(
    enRaid.flatMap(({ flotte }) => {
      const { raid, ville } = flotte.saut!;
      const depuis = autre?.metropoles[villesAutre.indexOf(ville)] as Point | undefined;
      return raid && depuis ? [{ sorte: 'raid' as const, points: [depuis, ...((raid.detour ?? []) as Point[]), raid.point as Point] }] : [];
    }),
  );
  /** Le sonar (D826) : un Superviseur en service (pas à 0 %) dont le rayon couvre ce point. */
  function sonarVoit(p: Point): boolean {
    return carte.superviseurs.some((s, i) => (etatsSup[i]?.pct ?? 100) > 0 && Math.hypot(s[0] - p[0], s[1] - p[1]) <= rayonSup);
  }
  /** Les pillards (D688) : de leur Métropole d'escale à la base visée, en ligne droite. */
  const pillards = $derived(
    menaces
      .filter((m) => m.depart <= instant && instant < finRaid(m))
      .flatMap((m): Lieu[] => {
        const de_planete = de((textes.jeu.planetes as Record<string, string>)[m.planete] ?? m.planete);
        const point = placeRaid(m.depuis, m, instant);
        // D826 : hors du rayon d'un Superviseur en service, le sonar le perd (sauf si mes flottes le poursuivent, ou
        // si l'une d'elles l'a vu passer, D851).
        // D1189 : ou que le radar du Périmètre de ma colonie l'a repéré.
        const vu = m.poursuivants.length > 0 || m.vu_par != null || m.vu_radar || m.vu_plateforme || sonarVoit(point);
        const par = m.vu_par != null ? remplir(ti.vu_flotte, { nom: nomFlotte(vue, m.vu_par) }) : m.vu_radar ? ti.vu_colonie : m.vu_plateforme ? ti.vu_plateforme : ti.vu_radars;
        // D1827 : il vise une structure de l'État, pas une colonie.
        if (vu && m.structure) {
          return [{ id: `pillard${m.id}`, couche: 'colon', nom: m.pillard, point, texte: `${remplir(m.charge ? ti.texte_charge_mine : ti.attaque, { de_planete, cible: nomCible(m.structure, planete) })} ${par}`, menace: m }];
        }
        return vu ? [{ id: `pillard${m.id}`, couche: 'colon', nom: m.pillard, point, texte: m.charge ? ti.texte_charge : par, menace: m }] : [];
      })
      .concat(
        pilleursTrains
          .filter((p) => p.depart <= instant && instant < p.rencontre)
          .map((p): Lieu => {
            const part = (instant - p.depart) / Math.max(1, p.rencontre - p.depart);
            const point: Point = [p.depuis[0] + (p.point[0] - p.depuis[0]) * part, p.depuis[1] + (p.point[1] - p.depuis[1]) * part];
            const de_planete = de((textes.jeu.planetes as Record<string, string>)[p.planete] ?? p.planete);
            return { id: `pilleur${p.pillage}`, couche: 'colon', nom: p.pilleur, point, texte: remplir(tp.texte_pilleur, { de_planete, logistic: p.logistic }), pilleurTrain: p };
          }),
      ),
  );
  /** D896 : les hordes de l'Essaim en marche vers leur cible (bastion ou base), sur la couche Essaim. */
  const th = textes.jeu.hordes;
  const hordesCarte = $derived(
    visite || !coucheVisible('essaim')
      ? []
      : (vue.etat.hordes ?? [])
          .filter((h) => h.depart <= instant && instant < h.arrivee)
          .map(
            (h): Lieu => ({
              id: `horde-${h.id}`,
              couche: 'essaim',
              nom: h.essaimage != null ? th.nom_essaimage : h.aerienne ? th.nom_air : th.nom_sol,
              point: ouEst(h, instant),
              texte: texteHorde(h, instant),
              horde: h,
            }),
          ),
  );
  /** D1300 : vers où marche une horde, en degrés (0 : vers le haut), pour la pointe de son disque (D703). */
  function capDeHorde(h: Horde): number | null {
    const [dx, dy] = ecart(ouEst(h, instant), ouEst(h, instant + 60));
    return Math.hypot(dx, dy) < 0.01 ? null : Math.round((Math.atan2(dx, -dy) * 180) / Math.PI);
  }
  /** D991 : les Vers de l'Essaim d'où sortent les hordes au sol en marche (le début de leur chemin, sur un point de base). */
  const versCarte = $derived(
    hordesCarte
      .map((l) => l.horde!)
      .filter((h) => !h.aerienne && h.chemin.length > 0)
      .map((h) => ({ id: h.id, point: [h.chemin[0][0], h.chemin[0][1]] as Point }))
      .filter((v) => carte.emplacement.some((e) => Math.hypot(e.point[0] - v.point[0], e.point[1] - v.point[1]) < 0.5)),
  );
  /** Ce qui reste du chemin d'une horde, à l'écran (le chemin est déroulé : on suit ses écarts depuis la horde). */
  function resteHorde(h: Horde, ici: Point): string {
    // Dans le calque des repères (D1191).
    const debut = ecranPose(ici);
    const deja = faitHorde(h, instant);
    const points = [debut, ...h.chemin.filter((p) => p[2] > deja).map((p): Point => [debut[0] + (p[0] - ici[0]) * pose.echelle, debut[1] + (p[1] - ici[1]) * pose.echelle])];
    return points.map((p) => `${p[0].toFixed(1)},${p[1].toFixed(1)}`).join(' ');
  }
  $effect(() => {
    const maintenant = heure();
    instant = maintenant;
    lent = maintenant;
    if (!roule) return;
    let image = 0;
    const pas = (maintenant: number) => {
      instant = heure();
      if (maintenant - lentVu >= 100) {
        lentVu = maintenant;
        lent = instant;
      }
      image = requestAnimationFrame(pas);
    };
    image = requestAnimationFrame(pas);
    return () => cancelAnimationFrame(image);
  });

  /** La ligne de la légende d'un lieu que l'IA présente par son nom. */
  /** Le fort que l'IA présente : le plus proche de la base qui tient une ruche, et cette ruche. */
  function fortPresente(): { point: Point; ruche: Point } | null {
    const loin = (p: Point) => Math.hypot(...ecart(vue.base, p));
    const forts = bastionsCarte()
      .filter((b) => b.genre === 'actif' && b.ruches.length > 0 && carte.ruches[b.ruches[0]])
      .sort((a, b) => loin(a.point as Point) - loin(b.point as Point));
    const fort = forts[0];
    return fort ? { point: fort.point as Point, ruche: carte.ruches[fort.ruches[0]] as Point } : null;
  }

  function coucheDe(nom: string | null): Couche | null {
    if (nom === 'nid') return 'essaim';
    if (nom === 'front_anneau') return 'front';
    return nom !== null && nom in carte.villes ? 'metropole' : null;
  }

  // --- Le dessin du terrain ----------------------------------------------------------------------
  let toile = $state<HTMLCanvasElement | null>(null);
  /** Chaque image qui finit de charger demande un nouveau dessin. */
  let arrivees = $state(0);
  const images: Record<string, HTMLImageElement> = {};
  function image(adresse: string): HTMLImageElement | null {
    let im = images[adresse];
    if (im === undefined) {
      im = new Image();
      im.decoding = 'async';
      im.onload = () => (arrivees += 1);
      im.src = adresse;
      images[adresse] = im;
    }
    return im.complete && im.naturalWidth > 0 ? im : null;
  }

  // D1118 : les cartes rendues au K421, en calques, quand le serveur les a.
  let manifestePret = $state(false);
  quandUneImageArrive(() => (arrivees += 1));
  void chargerManifeste().then(() => (manifestePret = true));
  const enCalques = $derived(manifestePret && aSesCalques(planete));
  /** Le changement de marée : l'eau d'avant s'efface en 2,5 s sous la nouvelle. */
  let eauAvant = $state<string | null>(null);
  let fonduEau = $state(1);
  let eauActuelle: string | null = null;
  $effect(() => {
    const etat = etatEau(vue.saison, vue.temps_maree);
    if (eauActuelle === null || eauActuelle === etat) {
      eauActuelle = etat;
      return;
    }
    eauAvant = eauActuelle;
    eauActuelle = etat;
    const debut = performance.now();
    let image = 0;
    const pas = (maintenant: number) => {
      fonduEau = Math.min(1, (maintenant - debut) / 2500);
      if (fonduEau < 1) image = requestAnimationFrame(pas);
      else eauAvant = null;
    };
    fonduEau = 0;
    image = requestAnimationFrame(pas);
    return () => cancelAnimationFrame(image);
  });

  /** Ce que montrent les calques : la saison, l'eau, et celle qui s'efface. */
  interface EtatsCalques {
    saison: string;
    eau: string;
    avant: string | null;
    fondu: number;
  }
  function etatsCalques(): EtatsCalques {
    const saison = vue.saison;
    // La démonstration de l'IA (D545) : la mer monte de la mi-marée à la marée A et redescend.
    if (presente === 'maree') return { saison, eau: etatEau(saison, 'a'), avant: etatEau(saison, 'mi'), fondu: maree };
    // Pendant la prise en main, la mer reste à mi-marée (PROVISOIRE Q-K207).
    if (guide) return { saison, eau: etatEau(saison, 'mi'), avant: null, fondu: 1 };
    return { saison, eau: etatEau(saison, vue.temps_maree), avant: eauAvant, fondu: fonduEau };
  }

  type AdresseDe = (calque: Calque, etat: string) => string | null;
  /** D1308 : un morceau de carte prêt à dessiner : ses quatre calques fusionnés (cache de tuiles.ts), celui de l'eau
   *  d'avant pendant le fondu de marée, et s'il couvre tout son carré (il a un sol). */
  type Morceau = { image: Source; avant: Source | null; plein: boolean; fondu: number };
  // D1311 : ce que l'image en cours pose, dans l'ordre, et si une image est posable à cette image (en WebGL, sa texture
  // doit être sur la carte graphique ; sinon la résolution d'en dessous la remplace, comme une tuile pas encore chargée).
  let posesCourantes: Pose[] = [];
  let pretCourant: (source: Source) => boolean = () => true;
  // D1751 : une tuile qui arrive se fond sur sa version moins fine (WebGL seulement).
  let fonduCourant: (source: Source) => number = () => 1;
  function poser(source: Source, x: number, y: number, w: number, h: number, alpha = 1): void {
    if (pretCourant(source)) posesCourantes.push({ source, x, y, w: w + 0.5, h: h + 0.5, alpha });
  }
  function morceau(e: EtatsCalques, adresseDe: AdresseDe): Morceau | null {
    const fusion = (eau: string) => imageFusionnee(CALQUES.map((calque) => adresseDe(calque, calque === 'eau' ? eau : e.saison)));
    const image = fusion(e.eau);
    if (image === null || !pretCourant(image)) return null;
    const avantBrut = e.avant !== null && e.fondu < 1 ? fusion(e.avant) : null;
    const avant = avantBrut !== null && pretCourant(avantBrut) ? avantBrut : null;
    return { image, avant, plein: adresseDe('sol', e.saison) !== null, fondu: avant === null ? fonduCourant(image) : 1 };
  }
  function poserMorceau(m: Morceau, e: EtatsCalques, x: number, y: number, w: number, h: number): void {
    if (m.avant !== null) {
      poser(m.avant, x, y, w, h);
      poser(m.image, x, y, w, h, e.fondu);
    } else poser(m.image, x, y, w, h, m.fondu);
  }

  /** D1118 : un exemplaire de la planète en calques : le fond entier, puis de près les tuiles K42, puis K421.
   *  D1308 (fluidité) : seule la résolution voulue est dessinée ; celles d'en dessous ne le sont que sous ses trous (tuiles
   *  pas encore prêtes), au lieu de trois couches de quatre calques les unes sur les autres à chaque image. */
  function dessinerCalques(x: number, y: number, tw: number, th: number, pxParU: number, e: EtatsCalques): void {
    // Le fond est toujours demandé, pour être prêt quand on s'éloigne.
    const fond = morceau(e, (calque, etat) => adresseFond(planete, calque, etat));
    type Case = { r: number; c: number; x: number; y: number; w: number; h: number; m: Morceau | null };
    // D1751 : les tuiles du milieu de l'écran sont demandées les premières.
    const loin = (k: Case) => Math.hypot(k.x + k.w / 2 - largeur / 2, k.y + k.h / 2 - hauteur / 2);
    const cases = (niveau: 'k42' | 'k421', garder: (r: number, c: number) => boolean = () => true): Case[] => {
      const { rangees, colonnes } = GRILLES[niveau];
      const cw = tw / colonnes;
      const ch = th / rangees;
      const liste: Case[] = [];
      const autour: [number, number][] = [];
      for (let r = 0; r < rangees; r++) {
        for (let c = 0; c < colonnes; c++) {
          const tx = x + c * cw;
          const ty = y + r * ch;
          if (!garder(r, c)) continue;
          if (tx > largeur || ty > hauteur || tx + cw < 0 || ty + ch < 0) {
            // D1309 : l'anneau d'une tuile autour de l'écran est chargé d'avance (sans être dessiné).
            if (tx <= largeur + cw && ty <= hauteur + ch && tx + 2 * cw >= 0 && ty + 2 * ch >= 0) autour.push([r, c]);
            continue;
          }
          liste.push({ r, c, x: tx, y: ty, w: cw, h: ch, m: null });
        }
      }
      liste.sort((a, b) => loin(a) - loin(b));
      for (const k of liste) k.m = morceau(e, (calque, etat) => adresseTuile(planete, niveau, calque, etat, k.r, k.c));
      for (const [r, c] of autour) imageFusionnee(CALQUES.map((calque) => adresseTuile(planete, niveau, calque, calque === 'eau' ? e.eau : e.saison, r, c)), true);
      return liste;
    };
    const resolution = resolutionPour(pxParU);
    const troue = (k: Case) => k.m === null || !k.m.plein || k.m.fondu < 1;
    let fines: Case[] = [];
    let dessous: Case[] = [];
    let fondUtile = resolution === 'fond';
    if (resolution !== 'fond') {
      fines = cases(resolution);
      const trous = fines.filter(troue);
      if (trous.length > 0 && resolution === 'k421') {
        // Sous une tuile K421 pas prête, la tuile K42 qui la contient (une K42 couvre 2 × 2 K421).
        const parents = new Set(trous.map((k) => `${k.r >> 1}_${k.c >> 1}`));
        dessous = cases('k42', (r, c) => parents.has(`${r}_${c}`));
        fondUtile = dessous.some(troue);
      } else fondUtile = trous.length > 0;
    }
    if (fondUtile) {
      if (fond !== null) poserMorceau(fond, e, x, y, tw, th);
      else {
        // Le temps que le fond arrive : l'aperçu embarqué, tiré de la même carte (D1567).
        const avant = fondDe(planete, vue.saison);
        const im = avant ? image(avant) : null;
        if (im) poser(im, x, y, tw, th);
      }
    }
    for (const k of [...dessous, ...fines]) if (k.m !== null) poserMorceau(k.m, e, k.x, k.y, k.w, k.h);
  }

  /** Le sens de marche de la horde, en degrés (0 = vers le haut) : la horde du jeu ne bouge pas encore, elle
   *  menace ta base ; sa pointe la vise (PROVISOIRE, Q-K47). */
  const capHorde = $derived.by(() => {
    if (!vue.etat.horde) return null;
    const [dx, dy] = ecart(vue.etat.horde, vue.base);
    if (Math.hypot(dx, dy) < 1) return null;
    return Math.round((Math.atan2(dx, -dy) * 180) / Math.PI);
  });

  // D966 (Preda, 14/12) : pendant « Se déplacer » d'une flotte au sol, ce qu'elle ne peut pas atteindre par la terre
  // (l'eau, les autres terres) est grisé. Le masque se refait quand la flotte bouge, à la saison et à la marée.
  const masqueTerre = $derived.by((): HTMLCanvasElement | null => {
    if (!deplacement || menee === null || vole(menee.flotte)) return null;
    const numero = menee.numero;
    void menee.flotte.position;
    void vue.saison;
    void vue.maree;
    const cases = untrack(() => casesAtteignables(numero));
    if (cases === null) return null;
    return dessinerZone(cases, Math.round(carte.largeur / 10), (v) => (v === 0 ? [6, 10, 18, 175] : null));
  });

  // D1458 : la crue des barrages rompus, en bleu sur la carte : claire où l'on passe encore (lentement), sombre où l'on ne
  // passe plus. Refaite à la saison, à la marée, et quand un barrage cède ou est réparé.
  const cleCrue = $derived(visite || vue.ruptures.length === 0 ? null : JSON.stringify([vue.saison, vue.temps_maree, vue.ruptures.map((x) => x.barrage)]));
  const masqueCrue = $derived.by((): HTMLCanvasElement | null => {
    if (cleCrue === null) return null;
    const cases = untrack(casesCrue);
    if (cases.length === 0) return null;
    return dessinerZone(cases, Math.round(carte.largeur / 10), (v) => (v === 0 ? null : v === 2 ? [22, 96, 214, 205] : [92, 178, 255, 150]));
  });

  /** L'endroit de l'écran où se dessine le point le plus proche du centre. */
  function ecran(point: Point): Point {
    const [dx, dy] = ecart(centre, point);
    return [largeur / 2 + dx * echelle, hauteur / 2 + dy * echelle];
  }

  // D1191 (Preda, 18/12 : « de gros ralentissements quand je me déplace sur la carte ») : pendant qu'on fait glisser
  // la carte, les repères ne sont plus recalculés un à un à chaque image (9 ms en K pour 65 repères) : ils sont posés pour
  // un centre fixe (`pose`), et leur calque entier glisse d'un seul déplacement (`decalage`). Ils se reposent au lâcher,
  // au zoom, ou quand le calque a glissé d'un quart d'écran ; ceux d'un quart d'écran autour sont posés d'avance.
  let pose = $state<{ centre: Point; echelle: number }>({ centre: [2400, 1500], echelle: 0 });
  const margeX = $derived(largeur / 4);
  const margeY = $derived(hauteur / 4);
  $effect(() => {
    const c = centre;
    const e = echelle;
    // D1752 : au lâcher (élan), au clavier et en voyage aussi, le calque glisse d'un bloc.
    const enGlisse = glisse || elan || enVoyage;
    untrack(() => {
      const [dx, dy] = ecart(c, pose.centre);
      const loin = Math.abs(dx * e) > margeX || Math.abs(dy * e) > margeY;
      if (!enGlisse || e !== pose.echelle || loin) pose = { centre: c, echelle: e };
    });
  });
  const decalage = $derived.by((): Point => {
    const [dx, dy] = ecart(centre, pose.centre);
    return [dx * echelle, dy * echelle];
  });
  /** L'endroit d'un point dans le calque des repères (posé pour `pose`). */
  function ecranPose(point: Point): Point {
    const [dx, dy] = ecart(pose.centre, point);
    return [largeur / 2 + dx * pose.echelle, hauteur / 2 + dy * pose.echelle];
  }

  // D1137 (Preda, 16/12 : « ajouter à la carte le système de coordonnées de la maquette, je ne peux pas me repérer ») :
  // la grille des planches K et K42 de la maquette v4. Une case K fait 300 u : une lettre de colonne (en bas), une lettre
  // de ligne (à gauche), comme « K / C ». De plus près, les cases K4 de 30 u (« G6 »), les traits des cases K plus marqués.
  const CASE_K = 300;
  const CASE_K4 = 30;
  // D1191 : chaque trait garde sa clé (sa position en u), pour que glisser la carte déplace les traits au lieu de les
  // détruire et de les refaire à chaque image.
  type Trait = { u: number; ecran: number; nom: string; fort: boolean };
  // D1199 (Preda, 18/12, image de la maquette Planète : « les coordonnées devraient être comme ça ») : les noms dans
  // deux règles sombres, en haut (colonnes) et à gauche (lignes), au milieu de leur case ; de près, les dixièmes
  // (« K0 » à « K9 »), le premier plus clair.
  const nomsGrille = $derived.by(() => {
    const vide = { x: [] as Trait[], y: [] as Trait[] };
    if (largeur === 0 || hauteur === 0 || echelle <= 0) return vide;
    const fine = CASE_K4 * echelle >= 34;
    const pas = fine ? CASE_K4 : CASE_K;
    const noms = (milieu: number, demi: number, taille: number, cote: number): Trait[] => {
      const liste: Trait[] = [];
      const de = Math.floor((milieu - demi / echelle) / pas) * pas;
      for (let u = de; u <= milieu + demi / echelle; u += pas) {
        const v = ((u % taille) + taille) % taille;
        const lettre = String.fromCharCode(65 + Math.floor(v / CASE_K));
        const nom = fine ? lettre + Math.floor((v % CASE_K) / CASE_K4) : lettre;
        liste.push({ u, ecran: cote / 2 + (u + pas / 2 - milieu) * echelle, nom, fort: !fine || v % CASE_K === 0 });
      }
      return liste;
    };
    return { x: noms(centre[0], largeur / 2, carte.largeur, largeur), y: noms(centre[1], hauteur / 2, carte.hauteur, hauteur) };
  });
  const grille = $derived.by(() => {
    const vide = { x: [] as Trait[], y: [] as Trait[] };
    if (largeur === 0 || hauteur === 0 || echelle <= 0) return vide;
    const fine = CASE_K4 * echelle >= 34;
    const pas = fine ? CASE_K4 : CASE_K;
    const traits = (milieu: number, demi: number, taille: number, cote: number): Trait[] => {
      const liste: Trait[] = [];
      const de = Math.ceil((milieu - demi / echelle) / pas) * pas;
      for (let u = de; u <= milieu + demi / echelle; u += pas) {
        const v = ((u % taille) + taille) % taille;
        const lettre = String.fromCharCode(65 + Math.floor(v / CASE_K));
        const fort = v % CASE_K === 0;
        liste.push({ u, ecran: cote / 2 + (u - milieu) * echelle, nom: fine ? lettre + Math.floor((v % CASE_K) / CASE_K4) : lettre, fort });
      }
      return liste;
    };
    return { x: traits(centre[0], largeur / 2, carte.largeur, largeur), y: traits(centre[1], hauteur / 2, carte.hauteur, hauteur) };
  });

  // D1311 (plan WebGL, lots W1 et W5) : le terrain est posé par la carte graphique (`terrain-gl.ts`) dans une toile sous
  // celle-ci, qui ne garde que ce qui se dessine par-dessus (masque « Se déplacer », trajets) et les gestes. En qualité
  // « 2D » (sans WebGL2, rendu logiciel, carte trop lente, ou choix), tout se dessine ici comme avant.
  let toileGl = $state<HTMLCanvasElement | null>(null);
  let qualiteCarte = $state<Qualite>(qualiteDepart());
  let moteur: TerrainGL | null = null;
  let glActif = $state(false);
  $effect(() => {
    const t = toileGl;
    if (t === null) return;
    const m = untrack(() => TerrainGL.creer(t, qualiteCarte, (perdu) => {
      glActif = !perdu;
      arrivees += 1;
    }));
    if (m === null) {
      // Pas de WebGL2 ici : le dessin 2D, retenu pour cette machine.
      untrack(() => (qualiteCarte = descendre('basse') ?? '2d'));
      return;
    }
    moteur = m;
    glActif = true;
    return () => {
      m.detruire();
      if (moteur === m) moteur = null;
      glActif = false;
    };
  });
  $effect(() => {
    if (moteur !== null && qualiteCarte !== '2d') moteur.qualite = qualiteCarte;
  });
  /** La marée des matières animées ; dans la prise en main, celle que la démonstration montre (D1753). */
  const mareeMatiere = $derived(guide ? (presente === 'maree' && maree > 0.5 ? ('a' as const) : ('mi' as const)) : vue.temps_maree);
  const saisonMatiere = $derived(vue.saison);
  // D1750 : où sont l'eau, la forêt et le mucus, pour les animer : calculé ici, d'après les fonds que la carte charge déjà.
  $effect(() => {
    if (!glActif || !enCalques) return;
    const m = moteur;
    const [p, saison, eau, fine] = [planete, saisonMatiere, mareeMatiere, qualiteCarte === 'haute'];
    if (m === null) return;
    let vivant = true;
    void chargerMatiere(p, saison, eau, fine).then((matiere) => {
      if (vivant) m.regler(merDe(p), cielDe(p), matiere);
    });
    return () => (vivant = false);
  });
  $effect(() => {
    if (!glActif) return;
    const moins = matchMedia('(prefers-reduced-motion: reduce)');
    const oui = reglages.animations;
    const suivre = () => moteur?.animer(oui && !moins.matches);
    suivre();
    moins.addEventListener('change', suivre);
    return () => moins.removeEventListener('change', suivre);
  });
  // D1750 : les dangers et les vers sortis, dessinés par la carte graphique avec le terrain ; les dessins SVG restent au repli 2D.
  $effect(() => {
    if (!glActif) return;
    if (!coucheVisible('danger')) return moteur?.poserDangers([]);
    moteur?.poserDangers([
      ...dangersCarte.map((g) => ({ id: g.id, sorte: g.sorte, point: g.point, rayon: sorteDanger(g.sorte)?.rayon_u ?? 34 })),
      ...versSurgis.map((v) => ({ id: `ver-${v.id}`, sorte: 'ver_surgi', point: v.point, rayon: jeu.catalogue!.dangers.ver?.rayon_surgi_u ?? 90 })),
    ]);
  });
  // D1755 (Preda, 24/12) : la nuit ne tombe que lorsqu'une autre planète passe devant l'astre : l'éclipse, signal d'un saut
  // court (D1563). Développement : __carte.eclipse(0) la fixe (−1 à l'ouverture, 0 au plus sombre, 1 à la fermeture), null rend l'heure du jeu.
  let eclipseEssai = $state<number | null>(null);
  const eclipsesIci = $derived(
    eclipseEssai !== null ? [{ avec: 'aliare', avance: eclipseEssai, ferme: 4320, mini: 1764 }] : guide ? [] : eclipses(planete, vue.maintenant, jeu.catalogue!.flottes.saut),
  );
  const eclipse = $derived(eclipsesIci.length > 0);
  const LUEURS: Partial<Record<Lieu['couche'], [number, Lumiere['sorte']]>> = { capitale: [62, 0], metropole: [40, 0], superviseur: [13, 2], front: [13, 2], colon: [9, 1], base: [11, 1] };
  $effect(() => {
    if (!glActif) return;
    if (!eclipse) return moteur?.eclairer(null);
    const [p, saut, essai] = [planete, jeu.catalogue!.flottes.saut, eclipseEssai];
    const lumieres = lieux.flatMap((l): Lumiere[] => {
      const lueur = 'infra' in l && l.infra ? ([10, 2] as const) : LUEURS[l.couche];
      return lueur === undefined ? [] : [{ point: l.point, rayon: lueur[0], sorte: lueur[1] }];
    });
    // L'ombre traverse la planète d'est en ouest. Deux alignements à la fois : la plus sombre l'emporte, sans à-coup de l'une à l'autre.
    const lire = (): readonly [number, number] => {
      const parts = (essai === null ? eclipses(p, heure(), saut).map((e) => e.avance) : [essai]).map((a) => [0.5 - a * 0.45, ombre(a)] as const);
      const poids = parts.reduce((n, [, o]) => n + o ** 4, 0);
      return poids === 0 ? [0.5, 0] : [parts.reduce((n, [m, o]) => n + m * o ** 4, 0) / poids, Math.max(...parts.map(([, o]) => o))];
    };
    const e = { ombre: lire, lumieres };
    moteur?.eclairer(e);
    // Animations coupées : l'ombre avance quand même, une image par minute.
    const minuteur = window.setInterval(() => moteur?.eclairer(e), 60_000);
    return () => clearInterval(minuteur);
  });
  // W5 : en « auto », si la carte reste lente pendant le mouvement (médiane des images au-dessus de 34 ms sur 90 images),
  // un cran plus bas, retenu pour la suite. Fenêtre sans focus ou cachée : rien n'est compté (le navigateur y bride la page).
  $effect(() => {
    if (!bouge) return;
    let image = 0;
    let avant = 0;
    const ecarts: number[] = [];
    const pas = (t: number) => {
      if (avant > 0 && document.hasFocus() && document.visibilityState === 'visible' && t - avant < 250) ecarts.push(t - avant);
      avant = t;
      if (ecarts.length >= FENETRE_IMAGES) {
        const tries = [...ecarts].sort((a, b) => a - b);
        ecarts.length = 0;
        if (tries[tries.length >> 1] > SEUIL_LENT_MS) {
          const plus = descendre(qualiteCarte);
          if (plus !== null) qualiteCarte = plus;
        }
      }
      image = requestAnimationFrame(pas);
    };
    image = requestAnimationFrame(pas);
    return () => cancelAnimationFrame(image);
  });
  let dessusAvant = true;

  // D1311 (plan WebGL, lot W0) : le compteur d'images, pour mesurer sur son propre écran. [F3] l'ouvre et le ferme ; réservé
  // au développement et au compte admin (COMPTES_ADMIN, ignoré en production). Il permet aussi d'imposer une qualité.
  const compteurPermis = $derived(import.meta.env.DEV || session.moi?.admin === true);
  let compteur = $state(false);
  let mesure = $state({ ips: 0, pire: 0, memoire: 0, cause: '', detail: '', envois: '', anime: '' });
  let choixCarte = $state<Choix>(choixQualite());
  const QUALITES: Choix[] = ['auto', 'haute', 'moyenne', 'basse', '2d'];
  $effect(() => {
    const touche = (e: KeyboardEvent) => {
      if (e.key !== 'F3' || !compteurPermis) return;
      e.preventDefault();
      compteur = !compteur;
    };
    window.addEventListener('keydown', touche);
    return () => window.removeEventListener('keydown', touche);
  });
  $effect(() => {
    if (!compteur) return;
    let image = 0;
    let avant = 0;
    let dernier = performance.now();
    const ecarts: { t: number; d: number }[] = [];
    // D1312 : la cause de la pire image (script, rendu, style, ou hors du fil du jeu).
    const arreterSuivi = suivreImagesLentes();
    activerChronos(true);
    const pas = (t: number) => {
      if (avant > 0) ecarts.push({ t, d: t - avant });
      avant = t;
      while (ecarts.length > 0 && ecarts[0].t < t - 5000) ecarts.shift();
      if (t - dernier >= 250) {
        dernier = t;
        const seconde = ecarts.filter((x) => x.t >= t - 1000);
        const pire = ecarts.reduce((a, x) => (x.d > a.d ? x : a), { t: 0, d: 0 });
        const c = causeImage(pire.t, pire.d);
        mesure = {
          ips: seconde.length,
          pire: Math.round(pire.d),
          memoire: moteur?.memoireMo ?? 0,
          cause:
            pire.d < 50
              ? ''
              : !causesPrises
                ? textes.jeu.planete.compteur_cause_inconnue
                : c === null || c.horsFil
                  ? textes.jeu.planete.compteur_cause_hors
                  : remplir(textes.jeu.planete.compteur_cause, { script: c.script, rendu: c.rendu, style: c.style, ou: c.ou ? ` (${c.ou})` : '' }),
          detail:
            c !== null && c.detail.length > 0 && pire.d >= 50
              ? remplir(textes.jeu.planete.compteur_detail, {
                  parts: c.detail
                    .slice(0, 4)
                    .map(([n, ms, k]) => (k > 1 ? `${n} ${ms} ms (${k} fois)` : `${n} ${ms} ms`))
                    .join(', '),
                })
              : '',
          anime: moteur && moteur.coutMs > 0 ? remplir(textes.jeu.planete.compteur_anime, { ms: moteur.coutMs.toFixed(2).replace('.', ','), p: moteur.palier > 0 ? remplir(textes.jeu.planete.compteur_palier, { n: moteur.palier }) : '' }) : '',
          envois: moteur ? remplir(textes.jeu.planete.compteur_envois, { m: moteur.envoisEnMouvement, a: moteur.envoisDAvance }) : '',
        };
      }
      image = requestAnimationFrame(pas);
    };
    image = requestAnimationFrame(pas);
    return () => {
      cancelAnimationFrame(image);
      arreterSuivi();
      activerChronos(false);
    };
  });
  // Essais (développement seulement) : comparer l'image WebGL à celle du canevas 2D.
  if (import.meta.env.DEV) (window as unknown as Record<string, unknown>).__carte = { moteur: () => moteur, instantane: () => moteur?.instantane() ?? null, toile: () => toile, imposer: (c: Choix) => imposerQualite(c), viser: (p: Point, zoom: number) => (arreter(), (z = zoom), (centre = boucler(p))), ou: () => ({ centre, z, echelle, bouge }), eclipse: (a: number | null) => (eclipseEssai = a), dangers: (l?: Danger[] | null) => (l === undefined ? $state.snapshot(dangersCarte) : (dangersEssai = l)) };
  // Le panneau d'essai (développement seulement, /planete?essai) : Preda y juge les effets, les marais et l'éclipse.
  let haloHordes = $state(true);
  let essai = $state<Promise<typeof import('./EssaiSurface.svelte')> | null>(null);
  if (import.meta.env.DEV) {
    // Retenu pour l'onglet : le panneau reste là en passant d'une planète à l'autre.
    if (new URLSearchParams(location.search).has('essai')) sessionStorage.setItem('essai-surface', '1');
    if (sessionStorage.getItem('essai-surface') === '1') essai = import('./EssaiSurface.svelte');
  }
  function imposerQualite(c: Choix): void {
    choisirQualite(c);
    choixCarte = c;
    qualiteCarte = qualiteDepart();
  }

  $effect(() => chrono('choix des tuiles et toile 2D', () => {
    void arrivees;
    void enCalques;
    void fonduEau;
    if (toile === null || largeur === 0 || hauteur === 0) return;
    const gl = glActif ? moteur : null;
    // D1309 : pleine finesse à l'arrêt ; en mouvement, celle de l'écran sans le zoom de Windows (au plus 1). La résolution
    // des tuiles se choisit toujours sur la pleine finesse, pour ne pas changer de tuiles en cours de geste. D1311 : en
    // WebGL, la finesse en mouvement dépend de la qualité (pleine en Haute).
    const finesseRepos = Math.min(2, window.devicePixelRatio || 1);
    const finesse = bouge ? Math.min(gl ? REGLAGES[qualiteCarte].finesseMouvement : 1, finesseRepos) : finesseRepos;
    nouveauDessin();
    gl?.nouvelleImage();
    pretCourant = gl ? (source) => gl.pret(source) : () => true;
    fonduCourant = gl ? (source) => gl.fondu(source) : () => 1;
    posesCourantes = [];
    const tw = carte.largeur * echelle;
    const th = carte.hauteur * echelle;
    const x0 = largeur / 2 - centre[0] * echelle;
    const y0 = hauteur / 2 - centre[1] * echelle;
    // D1567 : le temps que la liste des cartes arrive (ou si le serveur n'en a pas), l'aperçu embarqué de la même carte.
    const adresse = enCalques ? undefined : fondDe(planete, vue.saison);
    const fond = adresse ? image(adresse) : null;
    // D1118 : les calques rendus au K421 ; une planète visitée montre elle aussi sa saison et sa marée.
    const calques = enCalques ? etatsCalques() : null;
    // Les bords sont reliés : la planète se répète autant de fois qu'il faut pour remplir l'écran.
    for (let ix = Math.floor(-x0 / tw); ix < Math.ceil((largeur - x0) / tw); ix++) {
      for (let iy = Math.floor(-y0 / th); iy < Math.ceil((hauteur - y0) / th); iy++) {
        const x = x0 + ix * tw;
        const y = y0 + iy * th;
        if (calques !== null) {
          dessinerCalques(x, y, tw, th, echelle * finesseRepos, calques);
          continue;
        }
        if (fond) poser(fond, x, y, tw, th);
      }
    }
    const poses = posesCourantes;
    posesCourantes = [];
    pretCourant = () => true;
    if (gl) gl.dessiner(poses, largeur, hauteur, finesse, { x: -x0 / echelle, y: -y0 / echelle, echelle });
    // Ce qui se dessine par-dessus le terrain.
    const missionVue = mission !== null && !chargee && coucheVisible('mission');
    const trajets = flottes.some(({ flotte }) => flotte.trajet !== null) || apercu !== null || survol !== null;
    const dessus = masqueTerre !== null || masqueCrue !== null || dessinVeille !== null || trace.routes.length > 0 || routesRaid.length > 0 || missionVue || trajets;
    // En WebGL, la toile du dessus reste vide (et n'est pas retouchée) tant qu'il n'y a rien à y mettre.
    if (gl && !dessus && !dessusAvant) return;
    // En 2D, la toile porte tout le terrain : elle devra être effacée au retour du WebGL.
    dessusAvant = dessus || !gl;
    const w = Math.round(largeur * finesse);
    const h = Math.round(hauteur * finesse);
    if (toile.width !== w || toile.height !== h) {
      toile.width = w;
      toile.height = h;
    }
    const ctx = toile.getContext('2d');
    if (ctx === null) return;
    ctx.setTransform(finesse, 0, 0, finesse, 0, 0);
    if (gl) ctx.clearRect(0, 0, largeur, hauteur);
    else {
      ctx.fillStyle = '#040c18';
      ctx.fillRect(0, 0, largeur, hauteur);
      // D1308 : lissage rapide pendant qu'on fait glisser la carte ou qu'elle voyage, le plus fin à l'arrêt.
      ctx.imageSmoothingQuality = bouge ? 'low' : 'high';
      for (const p of poses) {
        ctx.globalAlpha = p.alpha;
        ctx.drawImage(p.source, p.x, p.y, p.w, p.h);
      }
      ctx.globalAlpha = 1;
    }
    // D1458 : l'eau des barrages rompus, puis D966 : les zones hors de portée par la terre, grisées pendant « Se déplacer ».
    for (const masque of [masqueCrue, masqueTerre]) {
      if (masque === null) continue;
      for (let ix = Math.floor(-x0 / tw); ix < Math.ceil((largeur - x0) / tw); ix++) {
        for (let iy = Math.floor(-y0 / th); iy < Math.ceil((hauteur - y0) / th); iy++) {
          ctx.drawImage(masque, x0 + ix * tw, y0 + iy * th, tw + 0.5, th + 0.5);
        }
      }
    }
    // D1837, D1838 : ce que voient les radars, puis les routes de la cible ouverte.
    if (dessinVeille !== null) {
      const c = calqueVeille(dessinVeille, finesseRepos);
      const k = echelle / c.echelle;
      const [dx, dy] = ecart(centre, c.centre);
      ctx.drawImage(c.toile, largeur / 2 + dx * echelle - (c.largeur * k) / 2, hauteur / 2 + dy * echelle - (c.hauteur * k) / 2, c.largeur * k, c.hauteur * k);
    }
    for (const r of [...routesRaid, ...trace.routes]) tracerRoute(ctx, r);
    // Le trajet de la mission : du retrait à la livraison.
    if (missionVue) {
      const [ax, ay] = ecran(mission.retrait);
      const [dx, dy] = ecart(mission.retrait, mission.livraison);
      ctx.beginPath();
      ctx.moveTo(ax, ay);
      ctx.lineTo(ax + dx * echelle, ay + dy * echelle);
      ctx.setLineDash([7, 6]);
      ctx.lineWidth = 2;
      ctx.strokeStyle = 'rgba(255, 181, 71, 0.85)';
      ctx.stroke();
      ctx.setLineDash([]);
    }
    // Les trajets des flottes, et celui que l'IA propose.
    for (const { flotte } of flottes) if (flotte.trajet) tracer(ctx, flotte.trajet, false);
    if (apercu) tracer(ctx, apercu, true);
    if (survol) tracer(ctx, survol, true);
  }));
  /** La veille coûte cher à tracer : elle est dessinée à l'arrêt, un quart d'écran plus large de chaque côté, puis le geste ne
   *  fait que la déplacer (et l'étirer, au zoom). Elle se redessine en route si elle ne couvre plus l'écran. */
  interface CalqueVeille {
    toile: HTMLCanvasElement;
    centre: Point;
    echelle: number;
    finesse: number;
    largeur: number;
    hauteur: number;
    dessin: Dessin | null;
    champs: string;
  }
  let calque: CalqueVeille | null = null;
  function calqueVeille(dessin: Dessin, finesse: number): CalqueVeille {
    const [l, h] = [Math.round(largeur * 1.5), Math.round(hauteur * 1.5)];
    const cle = `${regard} ${JSON.stringify(champs)}`;
    if (calque && calque.dessin === dessin && calque.champs === cle && calque.largeur === l && calque.hauteur === h && calque.finesse === finesse) {
      const k = echelle / calque.echelle;
      const [dx, dy] = ecart(centre, calque.centre);
      if (k === 1 && dx === 0 && dy === 0) return calque;
      const couvre = Math.abs(dx * echelle) <= (l * k - largeur) / 2 && Math.abs(dy * echelle) <= (h * k - hauteur) / 2;
      if (bouge && couvre && k < 2.5) return calque;
    }
    const c = (calque ??= { toile: document.createElement('canvas'), centre, echelle, finesse, largeur: l, hauteur: h, dessin, champs: cle });
    Object.assign(c, { centre, echelle, finesse, largeur: l, hauteur: h, dessin, champs: cle });
    c.toile.width = Math.round(l * finesse);
    c.toile.height = Math.round(h * finesse);
    const ctx = c.toile.getContext('2d');
    if (ctx === null) return c;
    ctx.setTransform(finesse, 0, 0, finesse, 0, 0);
    const tw = carte.largeur * echelle;
    const th = carte.hauteur * echelle;
    const x0 = l / 2 - centre[0] * echelle;
    const y0 = h / 2 - centre[1] * echelle;
    for (let ix = Math.floor(-x0 / tw); ix < Math.ceil((l - x0) / tw); ix++)
      for (let iy = Math.floor(-y0 / th); iy < Math.ceil((h - y0) / th); iy++) poserVeille(ctx, dessin, regard, x0 + ix * tw, y0 + iy * th, tw, th, finesse, champs);
    return c;
  }
  /** Une route à l'écran, d'un seul tenant, même quand elle fait le tour de la planète. */
  function routeEcran(points: Point[]): Point[] {
    let [x, y] = ecran(points[0]);
    return points.map((p, i): Point => {
      if (i > 0) {
        const [dx, dy] = ecart(points[i - 1], p);
        x += dx * echelle;
        y += dy * echelle;
      }
      return [x, y];
    });
  }
  /** D1840 : une route d'attaque : la ligne droite en pointillé, celle que trace le Raider avec ses étapes. */
  function tracerRoute(ctx: CanvasRenderingContext2D, r: RouteTracee) {
    const dessine = routeEcran(r.points);
    const pleine = r.sorte !== 'directe';
    ctx.save();
    ctx.globalAlpha = pleine || trace.etapes.length === 0 ? 1 : 0.45;
    ctx.lineJoin = ctx.lineCap = 'round';
    ctx.beginPath();
    for (const p of dessine) ctx.lineTo(p[0], p[1]);
    ctx.lineWidth = 6;
    ctx.strokeStyle = 'rgba(2, 8, 18, 0.6)';
    ctx.stroke();
    ctx.setLineDash(pleine ? [] : [2, 8]);
    ctx.lineWidth = pleine ? 3 : 2.5;
    ctx.strokeStyle = r.sorte === 'tracee' ? '#ffd25a' : '#ffffff';
    ctx.stroke();
    if (r.sorte === 'tracee') {
      ctx.setLineDash([]);
      dessine.slice(1, -1).forEach(([px, py], i) => {
        ctx.beginPath();
        ctx.arc(px, py, trace.tenue === i ? 10 : trace.enCours ? 8 : 5, 0, 2 * Math.PI);
        ctx.fillStyle = trace.tenue === i ? '#ffd25a' : 'rgba(2, 8, 18, 0.85)';
        ctx.fill();
        ctx.lineWidth = 2.5;
        ctx.strokeStyle = '#ffd25a';
        ctx.stroke();
      });
    }
    ctx.restore();
  }
  /** L'étape sous le doigt ; sur le trait, une nouvelle étape qu'on tient aussitôt ; nul : rien à cet endroit. */
  function prendreEtape([x, y]: Point, doigt: boolean): number | null {
    const route = trace.routes.at(-1);
    if (!trace.enCours || !route) return null;
    const lieux = routeEcran(route.points);
    const prise = doigt ? 24 : 14;
    const i = lieux.slice(1, -1).findIndex((p) => Math.hypot(p[0] - x, p[1] - y) <= prise);
    if (i >= 0) return i;
    if (trace.etapes.length >= trace.max) return null;
    for (let k = 0; k + 1 < lieux.length; k++) {
      const [a, b] = [lieux[k], lieux[k + 1]];
      const [dx, dy] = [b[0] - a[0], b[1] - a[1]];
      const part = ((x - a[0]) * dx + (y - a[1]) * dy) / Math.max(1, dx * dx + dy * dy);
      if (part <= 0 || part >= 1 || Math.hypot(a[0] + dx * part - x, a[1] + dy * part - y) > prise / 2) continue;
      trace.etapes = [...trace.etapes.slice(0, k), surCarte([x, y]), ...trace.etapes.slice(k)];
      nouvelleEtape = true;
      return k;
    }
    return null;
  }
  let nouvelleEtape = false;
  const surCarte = (ici: Point): Point => boucler([centre[0] + (ici[0] - largeur / 2) / echelle, centre[1] + (ici[1] - hauteur / 2) / echelle]);
  function tracer(ctx: CanvasRenderingContext2D, trajet: Trajet, propose: boolean) {
    const [premier] = trajet.points;
    const [x, y] = ecran([premier[0], premier[1]]);
    ctx.beginPath();
    for (const p of trajet.points) ctx.lineTo(x + (p[0] - premier[0]) * echelle, y + (p[1] - premier[1]) * echelle);
    ctx.lineJoin = 'round';
    ctx.lineWidth = 6;
    ctx.strokeStyle = 'rgba(2, 8, 18, 0.65)';
    ctx.stroke();
    ctx.setLineDash(propose ? [10, 6] : []);
    ctx.lineWidth = 3;
    ctx.strokeStyle = '#43d1ff';
    ctx.stroke();
    ctx.setLineDash([]);
  }

  // --- Les gestes : glisser, molette, pincer -----------------------------------------------------
  let curseur = $state<Point | null>(null);
  const choisi = $derived(ui.lieuCarte);
  const doigts: Record<number, Point> = {};
  let ecartement = 0;
  let parcouru = 0;
  let glisse = $state(false);
  // D1309 : la carte bouge vraiment (glissée de plus de 6 px, pincée, zoomée à la molette, ou en voyage). Pendant ce
  // temps seulement, les flous d'arrière-plan des panneaux sont coupés (règle `carte-bouge` de styles.css) et le
  // terrain se dessine à la finesse normale de l'écran ; tout revient au lâcher. Un simple clic ne change rien.
  let enMouvement = $state(false);
  let molette = $state(false);
  let finMolette: ReturnType<typeof setTimeout> | undefined;
  const bouge = $derived(enMouvement || molette || enVoyage || approche || elan);
  $effect(() => {
    document.documentElement.classList.toggle('carte-bouge', bouge);
  });
  $effect(() => () => {
    clearTimeout(finMolette);
    document.documentElement.classList.remove('carte-bouge');
  });
  function position(e: MouseEvent): Point {
    const cadre = toile!.getBoundingClientRect();
    return [e.clientX - cadre.left, e.clientY - cadre.top];
  }
  /** Les dernières places du doigt, pour savoir à quelle vitesse la carte est lâchée. */
  let traces: { t: number; x: number; y: number }[] = [];
  function appuyer(e: PointerEvent) {
    // Un clic qui arrête une carte lancée n'est pas un clic sur la carte.
    const lancee = elan && Math.hypot(...vitesse) > 0.15;
    arreter();
    traces = [];
    doigts[e.pointerId] = position(e);
    toile!.setPointerCapture(e.pointerId);
    nouvelleEtape = false;
    trace.tenue = Object.keys(doigts).length === 1 ? prendreEtape(position(e), e.pointerType !== 'mouse') : null;
    parcouru = lancee ? 7 : 0;
    glisse = true;
    ecartement = distance();
  }
  function distance(): number {
    const [a, b] = Object.values(doigts);
    return a && b ? Math.hypot(a[0] - b[0], a[1] - b[1]) : 0;
  }
  function bouger(e: PointerEvent) {
    const ici = position(e);
    curseur = boucler([
      centre[0] + (ici[0] - largeur / 2) / echelle,
      centre[1] + (ici[1] - hauteur / 2) / echelle,
    ]);
    const avant = doigts[e.pointerId];
    if (avant === undefined) {
      if (deplacement && e.pointerType === 'mouse') survoler();
      return;
    }
    oublierSurvol();
    doigts[e.pointerId] = ici;
    const [a, b] = Object.values(doigts);
    if (b !== undefined) {
      const d = distance();
      if (ecartement > 0 && d > 0) zoomer((z * d) / ecartement, (a[0] + b[0]) / 2, (a[1] + b[1]) / 2);
      ecartement = d;
      parcouru = 99;
      enMouvement = true;
      traces = [];
      return;
    }
    parcouru += Math.abs(ici[0] - avant[0]) + Math.abs(ici[1] - avant[1]);
    if (trace.tenue !== null) {
      if (parcouru >= 6) trace.etapes[trace.tenue] = curseur;
      return;
    }
    if (parcouru >= 6) enMouvement = true;
    traces.push({ t: e.timeStamp, x: ici[0], y: ici[1] });
    if (traces.length > 12) traces.shift();
    centre = boucler([centre[0] - (ici[0] - avant[0]) / echelle, centre[1] - (ici[1] - avant[1]) / echelle]);
  }
  // D1432 : pendant « Se déplacer », la souris arrêtée montre le trajet, sa durée et son carburant. Un seul calcul, quand
  // elle s'arrête ; au doigt, la fiche du point touché dit la même chose.
  const SURVOL_MS = 160;
  let survol = $state.raw<Trajet | null>(null);
  /** D1462 : son carburant, et si elle en aura assez pour en revenir ; même quand elle n'en a pas assez pour y aller. */
  let survolBilan = $state.raw<{ point: Point; bilan: BilanCarburant } | null>(null);
  let survolMinuteur: ReturnType<typeof setTimeout> | undefined;
  function oublierSurvol() {
    clearTimeout(survolMinuteur);
    if (survol !== null) survol = null;
    if (survolBilan !== null) survolBilan = null;
  }
  function survoler() {
    oublierSurvol();
    survolMinuteur = setTimeout(() => {
      if (!deplacement || curseur === null || menee === null) return;
      survol = apercuTrajet(menee.numero, curseur);
      const bilan = bilanCarburant(menee.numero, curseur);
      survolBilan = bilan === null ? null : { point: curseur, bilan };
    }, SURVOL_MS);
  }
  $effect(() => {
    if (!deplacement) untrack(oublierSurvol);
  });
  $effect(() => () => clearTimeout(survolMinuteur));
  /** D1517 : la couvée dont on touche le mucus : de loin son repère ne se dessine pas (D569, D702), mais elle se voit. */
  function couveeSous(point: Point): string | null {
    if (guide || !coucheVisible('essaim')) return null;
    const loin = (l: Lieu) => Math.hypot(...ecart(l.point, point)) * echelle;
    const proche = lieux.filter((l) => l.couche === 'essaim' && l.id.startsWith('essaim') && !cache(l)).sort((a, b) => loin(a) - loin(b))[0];
    return proche && loin(proche) < 24 ? proche.id : null;
  }
  /** L'instant où un clic a choisi une destination : le second clic d'un double-clic ne l'annule pas et n'approche pas la carte. */
  let destinationChoisie = -Infinity;
  const vientDeChoisir = (e: Event) => e.timeStamp - destinationChoisie < 500;
  function lacher(e: PointerEvent) {
    // Un clic dans le vide ferme la fiche ; en mode « Se déplacer » (D633), il choisit la destination.
    if (e.type === 'pointerup' && parcouru < 6 && !vientDeChoisir(e)) {
      const ici = position(e);
      const point = boucler([centre[0] + (ici[0] - largeur / 2) / echelle, centre[1] + (ici[1] - hauteur / 2) / echelle]);
      if (trace.enCours) {
        // D1840 : une étape touchée s'enlève ; ailleurs, la route passe par ici.
        if (trace.tenue !== null) {
          if (!nouvelleEtape) trace.etapes = trace.etapes.filter((_, i) => i !== trace.tenue);
        } else if (trace.etapes.length < trace.max) trace.etapes = [...trace.etapes, point];
      } else if (deplacement && menee !== null) {
        pointLibre = point;
        destinationChoisie = e.timeStamp;
        deplacement = false;
        ui.lieuCarte = 'libre';
      } else ui.lieuCarte = couveeSous(point);
    }
    if (parcouru > 60 && attente() === 'glisser') repliqueSuivante();
    const tenait = trace.tenue !== null;
    trace.tenue = null;
    delete doigts[e.pointerId];
    ecartement = 0;
    glisse = Object.keys(doigts).length > 0;
    if (glisse) return;
    enMouvement = false;
    // La vitesse du dernier dixième de seconde ; un doigt arrêté avant de se lever ne lance rien.
    const recentes = traces.filter((p) => e.timeStamp - p.t < 100);
    traces = [];
    if (e.type !== 'pointerup' || tenait || recentes.length < 3 || moinsDeMouvement()) return;
    const [a, b] = [recentes[0], recentes[recentes.length - 1]];
    const dt = Math.max(8, e.timeStamp - a.t);
    vitesse = [(a.x - b.x) / dt, (a.y - b.y) / dt];
    const v = Math.hypot(...vitesse);
    if (v < 0.18) return void (vitesse = [0, 0]);
    if (v > 4) vitesse = [(vitesse[0] * 4) / v, (vitesse[1] * 4) / v];
    pousser();
  }
  /** D1752 : deux clics (ou deux touchers) sur le terrain : on s'approche de cet endroit. */
  function doubler(e: MouseEvent) {
    if (trace.enCours || deplacement || vientDeChoisir(e)) return;
    approcher(2, ...position(e));
  }
  function clavier(e: KeyboardEvent) {
    if (e.ctrlKey || e.altKey || e.metaKey || e.defaultPrevented) return;
    if ((e.target as HTMLElement).closest?.('input, select, textarea, dialog, [contenteditable], [role="listbox"], [role="slider"]') || document.querySelector('dialog[open]')) return;
    if (SENS[e.code]) {
      e.preventDefault();
      if (enVoyage) arreter();
      tenues.add(e.code);
      pousser();
    } else if (e.key === '+' || e.key === '=') approcher(1.6);
    else if (e.key === '-') approcher(1 / 1.6);
    else if (e.key === 'Home' && !e.repeat) recentrer();
  }
  function relacherTouche(e: KeyboardEvent) {
    if (tenues.delete(e.code) && tenues.size === 0 && attente() === 'glisser') repliqueSuivante();
  }
  // D1364 : un glissé qui commence sur un repère (la base, une trouvaille…) déplace aussi la carte : au doigt, elle semblait
  // bloquée. Tant que le doigt ne bouge pas, c'est un clic sur le repère ; ensuite, la carte prend la main.
  const depuisRepere = {
    onpointerdown(e: PointerEvent) {
      arreter();
      if (Object.keys(doigts).length === 0) parcouru = 0;
      doigts[e.pointerId] = position(e);
      ecartement = distance();
    },
    onpointermove(e: PointerEvent) {
      const avant = doigts[e.pointerId];
      if (avant === undefined) return;
      const ici = position(e);
      if (Math.hypot(ici[0] - avant[0], ici[1] - avant[1]) < 6 && Object.keys(doigts).length < 2) return;
      glisse = true;
      toile!.setPointerCapture(e.pointerId);
      bouger(e);
    },
    onpointerup: lacherRepere,
    onpointercancel: lacherRepere,
  };
  function lacherRepere(e: PointerEvent) {
    delete doigts[e.pointerId];
    ecartement = 0;
  }
  // La molette : écoutée « à la main » pour pouvoir empêcher la page de défiler.
  $effect(() => {
    // Sur toute la carte, repères compris : au-dessus de l'un d'eux, la molette ne faisait rien.
    const element = toile?.parentElement ?? null;
    if (element === null) return;
    const rouler = (e: WheelEvent) => {
      if (e.target !== toile && !(e.target as Element).closest('.calque-reperes')) return;
      if ((e.target as Element).closest('.liste-pile')) return;
      e.preventDefault();
      const delta = e.deltaY * (e.deltaMode === 1 ? 33 : e.deltaMode === 2 ? 400 : 1);
      // Le pavé tactile donne de petits pas continus : ils suivent les doigts, sans glissement ajouté.
      if (Math.abs(delta) < 40) zoomer(z * Math.exp(-delta * (e.ctrlKey ? 0.01 : 0.0025)), ...position(e));
      else approcher(Math.exp(-Math.max(-400, Math.min(400, delta)) * 0.0022), ...position(e));
      molette = true;
      clearTimeout(finMolette);
      finMolette = setTimeout(() => (molette = false), 250);
    };
    element.addEventListener('wheel', rouler, { passive: false });
    return () => element.removeEventListener('wheel', rouler);
  });

  // --- Les repères et la fiche -------------------------------------------------------------------
  /** Un repère à l'écran : `vraie` est sa place, `place` celle où il se montre (D702) ; `pile` : ceux qu'il regroupe. */
  // Les dessins des zones (329 Ko) ne se chargent que s'il y a un danger sur la carte (D615), et, depuis D1750, seulement
  // sans WebGL : la carte graphique dessine les siens. Le délai laisse le moteur démarrer.
  let dessins = $state<Record<string, string> | null>(null);
  $effect(() => {
    if (dessins !== null || glActif || (dangersCarte.length === 0 && versSurgis.length === 0)) return;
    const attente = setTimeout(() => void import('../../lib/dangers-dessins').then((m) => (dessins = m.DESSINS_DANGERS)), qualiteCarte === '2d' ? 0 : 1500);
    return () => clearTimeout(attente);
  });
  /** Chaque zone a ses propres noms de filtres et de dégradés : plusieurs peuvent être à l'écran. */
  function propre(html: string, prefixe: string): string {
    return html
      .replace(/id="([^"]+)"/g, `id="${prefixe}$1"`)
      .replace(/url\(#([^)]+)\)/g, `url(#${prefixe}$1)`)
      .replace(/href="#([^"]+)"/g, `href="#${prefixe}$1"`);
  }
  const zonesHtml = $derived.by(() => {
    const d = dessins;
    if (d === null) return new Map<string, string>();
    const liste = [...dangersCarte, ...versSurgis.map((v) => ({ id: `ver-${v.id}`, sorte: 'vers' }))];
    return new Map(liste.map((g) => [g.id, propre(d[g.sorte] ?? '', `dg${g.id.replace(/\W/g, '')}-`)]));
  });
  const zones = $derived(
    [
      ...dangersCarte.map((g) => ({ id: g.id, point: g.point, k: 1 })),
      ...versSurgis.map((v) => ({ id: `ver-${v.id}`, point: v.point, k: grandeurSurgi })),
    ]
      .map((g) => {
        const [x, y] = ecranPose(g.point);
        return { id: g.id, x, y, k: g.k, html: zonesHtml.get(g.id) ?? '' };
      })
      .filter(({ x, y, k }) => {
        const marge = 170 * k * (pose.echelle / 2);
        return x > -marge - margeX && y > -marge - margeY && x < largeur + marge + margeX && y < hauteur + marge + margeY;
      }),
  );
  /** D1309 : une zone de danger posée dans la marge du glissement (D1191) mais hors de l'écran : ses animations dorment. */
  function zoneHorsEcran(z: { x: number; y: number; k: number }): boolean {
    const marge = 170 * z.k * (pose.echelle / 2);
    const x = z.x + decalage[0];
    const y = z.y + decalage[1];
    return x < -marge || y < -marge || x > largeur + marge || y > hauteur + marge;
  }
  /** Si le système demande moins de mouvement, ou si le joueur a coupé les animations (D1757), celles des SVG s'arrêtent aussi (D713). */
  function immobile(noeud: HTMLElement) {
    if (!reglages.animations || matchMedia('(prefers-reduced-motion: reduce)').matches) {
      noeud.querySelectorAll('svg').forEach((svg) => svg.pauseAnimations());
    }
  }
  /** « Tempête : +12 min » ou « Vers : +4 min, −15 % d'état » (D615). */
  function effetsTraversee(g: { sorte: string; retard_s: number; degats_pct: number }): string {
    const effets = [
      g.retard_s > 0 ? remplir(t.danger_retard, { temps: dureeJeuReel(g.retard_s) }) : '',
      g.degats_pct > 0 ? remplir(t.danger_degats, { pct: nombre(g.degats_pct) }) : '',
    ].filter(Boolean);
    return `${texteDanger(g.sorte).nom} : ${effets.join(', ')}`;
  }
  /** Le cristal d'un point d'intérêt « cristaux » (D635). */
  const rocheDe = (l: Lieu) => l.roche ?? (l.interet?.sorte === 'cristaux' ? 'cristaux' : '');
  /**
   * D1199 : le cap de la flèche d'une flotte, en degrés (0 : vers le haut, dans le sens des aiguilles d'une montre).
   * En route, elle regarde où elle va ; arrêtée, elle garde sa dernière direction. Elle pivote vers son nouveau cap
   * (un demi-tour par seconde), sans à-coup (D637).
   */
  const caps = new Map<number, number>();
  const vus = new Map<number, { cap: number; t: number }>();
  function capDe(numero: number, flotte: Flotte): number {
    if (flotte.trajet !== null) {
      const [dx, dy] = ecart(placeDe(flotte, instant), placeDe(flotte, instant + 3));
      if (Math.hypot(dx, dy) > 0.05) caps.set(numero, Math.atan2(dx, -dy));
    }
    const voulu = caps.get(numero) ?? Math.PI / 2;
    const maintenant = performance.now();
    const vu = vus.get(numero);
    let cap = voulu;
    if (vu) {
      const reste = ((((voulu - vu.cap + Math.PI) % (2 * Math.PI)) + 2 * Math.PI) % (2 * Math.PI)) - Math.PI;
      const pas = ((maintenant - vu.t) / 1000) * Math.PI;
      cap = vu.cap + Math.max(-pas, Math.min(pas, reste));
    }
    vus.set(numero, { cap, t: maintenant });
    return (cap * 180) / Math.PI;
  }
  /** D1199 : l'état écrit sous la flèche : le temps qui lui reste, sinon « immobile » (maquette Planète). */
  function etatFlotte(flotte: Flotte): string {
    const trajet = flotte.trajet;
    // D1315 (Preda, 19/12 : « pas besoin de préciser immobile ») : rien pour une flotte arrêtée.
    return trajet === null ? '' : rebours(Math.max(0, trajet.arrivee - instant));
  }
  /** D1199 : la couleur de la flèche (maquette Planète) : rouge à l'attaque, verte qui rentre, cyan sinon. */
  function tonFlotte(flotte: Flotte): string {
    const trajet = flotte.trajet;
    if (trajet === null) return '';
    if (trajet.attaque != null) return 'attaque';
    const fin = destination(flotte);
    return fin !== null && surPlace(fin, vue.base) ? 'rentre' : '';
  }
  const pictoDe = (l: Lieu) => (l.danger ? (PICTOS_DANGERS[l.danger.sorte] ?? '') : '');

  type Place = Lieu & { place: Point; vraie: Point; taille: number; pile: Lieu[] };
  /** Ce qui garde sa place quand deux repères se touchent (D702) : ce que tu as choisi, ce que l'IA montre, la horde… */
  function rangDe(l: Lieu): number {
    if (l.id === choisi || l.id === vise) return 0;
    if (l.id === 'horde') return 2;
    return RANG[l.couche];
  }
  function tailleDe(l: Lieu): number {
    const t = (l.infra ? TAILLES_INFRA[l.infra] : l.id === 'horde' ? TAILLE_HORDE : TAILLES[l.couche])[niveau];
    return t > 0 ? t : 22;
  }
  /** Montré à ce zoom : les caisses et points d'intérêt à partir de K4, les ruches en K42 (D569, D702). */
  function montreA(l: Lieu): boolean {
    if (l.id === choisi || l.id === vise || l.id === 'horde' || presente === l.couche || presente === l.id) return true;
    if (l.couche === 'essaim' && (presente === 'essaim' || presente === 'nid')) return true;
    if (l.infra) return TAILLES_INFRA[l.infra][niveau] > 0;
    return TAILLES[l.couche][niveau] > 0;
  }
  /** Les dangers qui cachent ce qu'ils couvrent : brouillard, fumées, nuage magnétique (D615). */
  const caches = $derived(
    (vue.dangers ?? []).flatMap((g) => {
      const s = sorteDanger(g.sorte);
      return s?.cache ? [{ point: g.point, rayon: s.rayon_u }] : [];
    }),
  );
  function cache(l: Lieu): boolean {
    if (l.couche === 'base' || l.couche === 'danger' || l.id === 'horde' || l.id === choisi) return false;
    return caches.some((c) => Math.hypot(...ecart(c.point, l.point)) < c.rayon);
  }
  const reperes = $derived.by((): Place[] => chrono('placement des repères', (): Place[] => {
    const visibles = lieux
      .filter((l) => coucheVisible(l.couche) && montreA(l) && !cache(l))
      .map((l) => ({ ...l, place: ecranPose(l.point), taille: tailleDe(l) }))
      .filter(({ place: [x, y] }) => x > -30 - margeX && y > -30 - margeY && x < largeur + 30 + margeX && y < hauteur + 30 + margeY)
      .sort((a, b) => rangDe(a) - rangDe(b));
    // Les flottes gardent leur place : on range les repères autour (D702).
    const rayonFlotte = TAILLE_FLOTTE[niveau] / 2;
    const pris = flottes.map((f) => ({ c: ecranPose(placeDe(f.flotte, lent)), r: rayonFlotte }));
    const rayonMax = Math.max(rayonFlotte, ...pris.map((p) => p.r));
    const libre = (c: Point, r: number) => pris.every((o) => Math.hypot(c[0] - o.c[0], c[1] - o.c[1]) >= r + o.r + 3);
    const ranges: Place[] = [];
    const absorbes = new Set<string>();
    for (const l of visibles) {
      if (absorbes.has(l.id)) continue;
      // Trois repères ou plus au même point : une pile avec le nombre (D702).
      const memes =
        rangDe(l) === 0 ? [] : visibles.filter((o) => o !== l && !absorbes.has(o.id) && rangDe(o) > 0 && Math.hypot(o.place[0] - l.place[0], o.place[1] - l.place[1]) < 4);
      const pile = memes.length >= 2 ? [l, ...memes] : [];
      for (const o of memes) if (pile.length > 0) absorbes.add(o.id);
      const r = l.taille / 2 + 2;
      let place = l.place;
      if (!libre(place, r)) {
        let trouve: Point | null = null;
        for (let k = 1; k <= 3 && trouve === null; k++) {
          for (let a = 0; a < 8 && trouve === null; a++) {
            const angle = -Math.PI / 4 + (a * Math.PI) / 4;
            const ecartPx = k * (r + rayonMax + 4);
            const essai: Point = [l.place[0] + Math.cos(angle) * ecartPx, l.place[1] + Math.sin(angle) * ecartPx];
            if (libre(essai, r)) trouve = essai;
          }
        }
        place = trouve ?? place;
      }
      pris.push({ c: place, r });
      ranges.push({ ...l, place, vraie: l.place, pile });
    }
    return ranges;
  }));
  /** D1829 : l'opération de la semaine qui vise un Superviseur de cette planète, si la mienne y prend part. */
  const enOperation = $derived(operation.page === null ? null : ([operation.page.attaque, operation.page.defense].find((o) => o.visee === planete && !o.reussie) ?? null));
  const TEINTES_OPERATION: Record<string, string> = { teide: '#43d1ff', aliare: '#e0803a', celean: '#b8ccff' };
  /** La pile dont la liste est ouverte (D702). */
  let pileOuverte = $state<string | null>(null);
  // Un lieu ouvert depuis une autre page (la ruche d'une vague, D607) : la carte le montre avec la base.
  $effect(() => {
    if (ui.ouvrirLieu === null || largeur === 0) return;
    // D1336 : « la mission » ouvre son repère du moment (le retrait, ou la livraison une fois la marchandise en soute).
    const cible = ui.ouvrirLieu === 'mission' && chargee ? 'livraison' : ui.ouvrirLieu;
    const lieu = lieux.find((l) => l.id === cible);
    untrack(() => {
      ui.ouvrirLieu = null;
      // Une couche masquée par les filtres se remontre : on est venu la voir.
      if (lieu && !coucheVisible(lieu.couche)) ui.couchesCachees = ui.couchesCachees.filter((c) => c !== lieu.couche);
      if (lieu) {
        // Une mission se montre en entier : la base, le retrait et la livraison (Kewop, 20/12 : « je ne vois rien »).
        cadrer(lieu.couche === 'mission' && mission ? [vue.base, mission.retrait, mission.livraison] : [vue.base, lieu.point]);
        // Après la remise à zéro du changement de page (Jeu.svelte), qui passe dans le même tour.
        setTimeout(() => (ui.lieuCarte = lieu.id), 0);
      } else if (cible) {
        // Ce qui bouge (un pillard, une horde, une salve) n'est pas un lieu : la carte s'y met, et sa fiche s'ouvre sur lui.
        const mobile = [...pillards, ...hordesCarte, ...volsCarte].find((l) => l.id === cible);
        if (mobile) cadrer([mobile.point, (mobile.vol?.point ?? vue.base) as Point]);
        setTimeout(() => (ui.lieuCarte = cible), 0);
      }
    });
  });
  // D966 : un point venu du Canal Radio ou d'un avis (des coordonnées, une nouvelle NNN) : la carte s'y centre et ouvre
  // ce qui s'y trouve (le lieu à moins d'1 u), sinon la fiche du point, d'où l'on y envoie une flotte.
  $effect(() => {
    if (ui.ouvrirPoint === null || largeur === 0) return;
    const point = ui.ouvrirPoint;
    untrack(() => {
      ui.ouvrirPoint = null;
      const loin = (l: Lieu) => Math.hypot(...ecart(l.point, point));
      const proche = lieux.filter((l) => loin(l) <= 1).sort((x, y) => loin(x) - loin(y))[0];
      voyager(point, Math.max(z, NIVEAUX[1].z));
      setTimeout(() => {
        if (proche) ui.lieuCarte = proche.id;
        else {
          pointLibre = point;
          ui.lieuCarte = 'libre';
        }
      }, 0);
    });
  });
  /** Le lieu que l'IA demande de cliquer. */
  const vise = $derived.by(() => {
    if (etape === TUTO.DECOUVRIR_CARTE) return presente === 'mission' ? 'mission' : null;
    // Sur téléphone, on entre dans la Métropole depuis sa fiche.
    if (attente() === 'metropole') return ui.etroit ? jeu.catalogue!.metropole.ville[0].id : null;
    return pret() ? lieuVise(etape) : null;
  });
  // À chaque nouveau trajet, la carte montre la flotte et l'endroit où l'IA l'envoie.
  function viser() {
    const points = flottes.map((f) => placeDe(f.flotte, heure()));
    const lieu = lieux.find((l) => l.id === vise);
    if (lieu) points.push(lieu.point);
    // D1369 : l'IA montre où sont les caisses et la ligne qui y mène : la base et la mission, à l'écran ensemble.
    if (etape === TUTO.ACTIVER_SPATIOPORT && mission) points.push(vue.base, mission.retrait, mission.livraison);
    if (vue.etat.horde) points.push(vue.etat.horde);
    cadrer(points);
  }
  const aMontrer = $derived(
    largeur > 0 && guide && etape > TUTO.DECOUVRIR_CARTE && (vise !== null || etape === TUTO.ARRETER || (etape === TUTO.ACTIVER_SPATIOPORT && mission)) ? `${etape}` : null,
  );
  $effect(() => {
    if (aMontrer !== null) untrack(viser);
  });
  /** Le joueur a perdu de vue ce que l'IA lui montre : le bouton de recentrage clignote. */
  const perdu = $derived(vise !== null && !enVoyage && !reperes.some((l) => l.id === vise && l.place[0] < libre));
  function recentrer() {
    if (aMontrer !== null) viser();
    else if (vise === 'mission' && mission) cadrer([vue.base, mission.retrait]);
    else if (autre !== null) voyager(autre.capitale, 1);
    else if (!guide) {
      sujetVu = JSON.stringify(sujet);
      const point = pointDu(sujet);
      voyager([point[0] + (largeur - libre) / 2 / (Math.max(largeur / carte.largeur, hauteur / carte.hauteur) * NIVEAUX[1].z), point[1]], NIVEAUX[1].z);
    } else voyager(vue.base, bloque ? z : Math.max(z, NIVEAUX[1].z));
  }
  function choisir(lieu: Lieu) {
    soutienDemande = null;
    // D1336 : un lieu cliqué pendant « Se déplacer » est une destination : sa fiche va droit à l'envoi.
    versIci = deplacement ? lieu.id : null;
    deplacement = false;
    // D966 (Preda, 14/12) : un clic sur un Superviseur ouvre sa fiche sur la carte, qui propose « Voir l'intérieur »
    // (remplace D918, qui ouvrait sa page directement).
    ui.lieuCarte = lieu.id;
    if (lieu.couche === 'mission') ui.repereMission = true;
  }
  /** « Se déplacer » (D633) : le prochain clic sur la carte choisit où envoyer la flotte menée. */
  let deplacement = $state(false);
  /** D1336 : le lieu choisi comme destination de « Se déplacer » (sa fiche montre l'envoi sans les cours du marché). */
  let versIci = $state<string | null>(null);
  let pointLibre = $state<Point | null>(null);
  const lieuLibre = $derived<Lieu | null>(
    pointLibre === null ? null : { id: 'libre', couche: 'mission', nom: t.point_libre, point: pointLibre, texte: '', libre: true },
  );
  const fiche = $derived(
    choisi === 'libre'
      ? lieuLibre
      : (lieux.find((l) => l.id === choisi && coucheVisible(l.couche)) ??
          pillards.find((l) => l.id === choisi) ??
          hordesCarte.find((l) => l.id === choisi) ??
          volsCarte.find((l) => l.id === choisi) ??
          null),
  );
  /** D1845 : quand mes missiles courte distance rejoindraient ce que montre la fiche ; nul : hors de portée. */
  const interception = $derived.by((): { cible: CibleTir; quand: number } | null => {
    if (visite || vue.etat.ligue !== 'support' || fiche === null) return null;
    const { menace: m, horde: h, vol: v } = fiche;
    void Math.floor(instant / 5);
    return untrack(() => {
      const quand = m ? (m.demi_tour != null && !m.charge ? null : rencontrePillard(vue, m, instant)) : h ? rencontreHorde(vue, h, instant) : v && !v.courte && v.emplacement === null ? v.rencontre : null;
      if (quand === null) return null;
      return { quand, cible: m ? { type: 'flotte', raid: m.id } : h ? { type: 'horde', horde: h.id } : { type: 'missiles', tir: v!.id } };
    });
  });
  /** D1462 : un clic sur une flotte de la barre la choisit et la montre ; un second la relâche. */
  function choisirFlotte(numero: number) {
    if (menee?.numero === numero && !guide) {
      lacherFlotte();
      return;
    }
    ui.flotte = numero;
    const f = flottes.find((x) => x.numero === numero);
    if (f && fiche === null) voyager(placeDe(f.flotte, heure()), Math.max(z, NIVEAUX[1].z));
  }
  function lacherFlotte() {
    deplacement = false;
    ui.flotte = -1;
  }
  /** [Échap] : annule « Se déplacer », sinon relâche la flotte. */
  function touche(e: KeyboardEvent) {
    if (e.key !== 'Escape' || guide || e.defaultPrevented || (e.target as HTMLElement).closest?.('input, select, textarea, dialog')) return;
    if (trace.enCours) trace.enCours = false;
    else if (deplacement) deplacement = false;
    else if (menee !== null) lacherFlotte();
  }
  async function rentrer() {
    if (menee === null) return;
    deplacement = false;
    const [x, y] = vue.base;
    await agir({ type: 'deplacer', flotte: menee.numero, x, y });
  }
  /** D1452 : où et quand chaque flotte rattraperait le pillard ouvert, comme le moteur (`interceptions::rencontre`) : le premier
   * point de sa route qu'elle atteint avant lui. Nul : trop tard. Recalculé toutes les 5 s, car il roule. */
  const ESSAIS = 24;
  const tranche = $derived(fiche?.menace ? Math.floor(instant / 5) : 0);
  const rencontres = $derived.by((): Map<number, number | null> => {
    const m = fiche?.menace;
    const sortie = new Map<number, number | null>();
    if (!m || (m.demi_tour != null && !m.charge)) return sortie;
    void tranche;
    return untrack(() => {
      const debut = Math.max(instant, m.charge ? (m.demi_tour ?? m.depart) : m.depart);
      const fin = m.charge ? finRaid(m) : m.arrivee;
      for (const f of chasseurs) {
        sortie.set(f.numero, null);
        for (let k = 1; k < ESSAIS; k++) {
          const quand = debut + Math.trunc(((fin - debut) * k) / ESSAIS);
          if (quand <= instant) continue;
          const trajet = apercuTrajet(f.numero, placeRaid(m.depuis, m, quand));
          if (trajet && trajet.maree == null && trajet.arrivee <= quand) {
            sortie.set(f.numero, quand);
            break;
          }
        }
      }
      return sortie;
    });
  });
  /** D1827 : quand le pillard vise une structure, l'heure où chaque flotte y serait, avant lui (sinon absente). */
  const defenses = $derived.by((): Map<number, number> => {
    const m = fiche?.menace;
    const sortie = new Map<number, number>();
    // Une mine, une usine ou un barrage ne se soutiennent pas (D1458).
    if (!m?.structure || m.structure.startsWith('infra:') || m.demi_tour != null) return sortie;
    void tranche;
    return untrack(() => {
      for (const f of chasseurs) {
        if (estA(f.flotte, m.point)) sortie.set(f.numero, instant);
        else {
          const trajet = apercuTrajet(f.numero, m.point);
          if (trajet && trajet.maree == null && trajet.arrivee < m.arrivee) sortie.set(f.numero, trajet.arrivee);
        }
      }
      return sortie;
    });
  });
  /** Le meilleur trajet vers le lieu ouvert : recalculé quand le lieu ou la flotte change, pas chaque seconde. */
  const ordonnable = $derived(!guide || (fiche !== null && fiche.id === vise));
  const ici = $derived(fiche !== null && menee !== null && estA(menee.flotte, fiche.point));
  const demande = $derived(
    fiche !== null && !fiche.menace && !fiche.vol && menee !== null && ordonnable && !ici
      ? JSON.stringify([menee.numero, fiche.id, menee.flotte.position, menee.flotte.trajet?.depart])
      : null,
  );
  const apercu = $derived.by(() => {
    if (demande === null) return null;
    return untrack(() => apercuTrajet(menee!.numero, fiche!.point));
  });
  /** D1572 : plusieurs flottes : le temps de route de chacune, écrit sur son bouton (nul : pas de route). */
  // D1833 : sans trajet, ce qui l'empêche : le carburant, ou un lieu où elle ne passe pas.
  const durees = $derived.by((): Map<number, string> => {
    const sortie = new Map<number, string>();
    if (fiche === null || fiche.menace || fiche.vol || menee !== null || visite || !libreCarte) return sortie;
    const point = fiche.point;
    for (const f of flottes) {
      void f.flotte.position;
      if (estA(f.flotte, point)) continue;
      const a = untrack(() => apercuTrajet(f.numero, point));
      sortie.set(f.numero, a ? temps(a.arrivee - a.depart) : untrack(() => bilanCarburant(f.numero, point)) ? t.sans_carburant : t.sans_route);
    }
    return sortie;
  });
  // D1462 : son carburant : l'aller, puis de quoi rentrer ou faire le plein ; dit aussi quand elle n'a pas de quoi partir.
  const cleBilan = $derived(demande === null || visite ? null : `${demande} ${Math.round(liquides(menee!.flotte))}`);
  const bilanFiche = $derived.by(() => {
    if (cleBilan === null) return null;
    return untrack(() => bilanCarburant(menee!.numero, fiche!.point));
  });
  /** D1834 : l'exotique que tient la mine ouverte (kg) ; rien dans une raffinerie, une usine ou des habitations. */
  const exotiqueFiche = $derived((fiche && fichesInfra[fiche.id]?.exotique_kg) || 0);
  /** Les rations de la garnison du lieu ouvert (D1460). */
  const vivresFiche = $derived.by(() => {
    if (fiche === null || visite) return null;
    const cle = fiche.bastion !== undefined ? `bastion:${fiche.bastion}` : fiche.id === 'capitale' ? 'capitale' : `metropole:${fiche.id}`;
    return vue.etat.vivres?.[cle] ?? null;
  });
  /** Les contre-mesures de la structure de l'État ouverte, sur sa planète (D1820). */
  const contreFiche = $derived.by(() => {
    if (fiche === null || visite || !libreCarte) return null;
    return magasinEtat(vue, cleStructure(fiche) ?? '');
  });
  // Sur téléphone, la fiche couvre le bas de la carte (couché, la droite) : la destination se montre à côté d'elle, au zoom
  // du joueur (D1565).
  $effect(() => {
    if (!ui.etroit || apercu === null) return;
    // La hauteur vraie de la fiche, posée au-dessus de la barre des flottes.
    const [pied, plein] = [120, hauteur - 128];
    const bas = ui.couche ? 0 : pied + Math.min(hauteFiche, plein);
    untrack(() => degager(fiche!.point, bas, ui.couche ? 352 : 0));
  });
  async function envoyer() {
    if (fiche === null || menee === null) return;
    const [x, y] = fiche.point;
    const vise = { flotte: menee.numero, lieu: fiche.id };
    if (await agir({ type: 'deplacer', flotte: menee.numero, x, y })) {
      ui.lieuCarte = null;
      attendu = vise;
    }
  }
  // D966 : la flotte envoyée vers un lieu (une épave…) y arrive pendant qu'on regarde la carte, toujours menée : la fiche
  // du lieu se rouvre d'elle-même, avec ses ordres (« Récupérer »), sans recliquer dessus. Une autre fiche ouverte, une
  // autre flotte choisie ou un nouvel ordre l'annulent.
  let attendu = $state<{ flotte: number; lieu: string } | null>(null);
  $effect(() => {
    if (attendu === null) return;
    const f = flottes.find((x) => x.numero === attendu!.flotte);
    const lieu = lieux.find((l) => l.id === attendu!.lieu);
    if (!f || !lieu || menee?.numero !== attendu.flotte || (ui.lieuCarte !== null && ui.lieuCarte !== attendu.lieu)) {
      if (ui.lieuCarte !== null || menee?.numero !== attendu.flotte) attendu = null;
      return;
    }
    if (estA(f.flotte, lieu.point)) {
      const id = lieu.id;
      untrack(() => {
        attendu = null;
        ui.lieuCarte = id;
      });
    }
  });
  /** La ruche de la fiche ouverte, et l'ordre d'aller l'attaquer (D606). */
  const ruche = $derived(fiche?.couche === 'essaim' && fiche.id.startsWith('essaim') ? Number(fiche.id.slice(6)) : null);
  async function allerAttaquer() {
    if (ruche === null || menee === null) return;
    if (await agir({ type: 'aller_attaquer', flotte: menee.numero, ruche })) ui.lieuCarte = null;
  }
  // D827, D332 : un feu se coupe avec l'eau des Métropoles, portée dans une cuve : larguée en vol au-dessus de lui,
  // ou arrosée au sol depuis son bord.
  const solaire = jeu.catalogue!.dangers.tempete_solaire;
  const feuSolaire = $derived(solaire && fiche?.danger && fiche.danger.sorte === solaire.feu ? fiche.danger : null);
  /** Où la flotte s'arrête pour vider sa cuve : au-dessus du feu en vol, à son bord au sol, du côté d'où elle vient. */
  function bordDuFeu(g: Danger, f: Flotte): Point {
    if (vole(f)) return g.point;
    const depuis = f.position;
    const rayon = sorteDanger(g.sorte)?.rayon_u ?? 0;
    const [dx, dy] = [depuis[0] - g.point[0], depuis[1] - g.point[1]];
    const long = Math.hypot(dx, dy) || 1;
    const d = rayon + (solaire?.eau.portee_u ?? 0) / 2;
    return [g.point[0] + (dx / long) * d, g.point[1] + (dy / long) * d];
  }
  /** La flotte menée est arrêtée assez près du feu pour y vider sa cuve. */
  function auBord(g: Danger, f: Flotte): boolean {
    return aPorteeDuFeu(f, g.point, sorteDanger(g.sorte)?.rayon_u ?? 0);
  }
  /** La fiche d'un ver sorti : il ne se dissipe pas, il retourne sous le sable (D820). */
  const estVer = $derived(fiche?.id.startsWith('ver-') ?? false);
  /**
   * Les anneaux du front (D862, maquette « Front de l'Essaim », planche 1), seulement de tout près (K42) : autour de
   * chaque couvée tenue par un bastion actif, un cercle en pointillés qui passe par le bastion, de la couleur de son
   * état ; le trait se hache quand il flanche.
   */
  const anneaux = $derived.by(() => {
    if (niveau < 2 || !coucheVisible('front')) return [];
    const ruches = jeu.catalogue!.carte.ruches;
    const instant = heure();
    return bastionsCarte().flatMap((b, i) => {
      if (b.genre !== 'actif') return [];
      const statut = statutBastion(vue, i, etatBastion(vue, i, instant));
      return b.ruches
        .filter((r) => ruches[r])
        .map((r) => {
          const c = ruches[r];
          const [cx, cy] = ecranPose([c[0], c[1]]);
          const [dx, dy] = ecart([c[0], c[1]], b.point as Point);
          const rayon = Math.hypot(dx, dy) * pose.echelle;
          const tirets = statut === 'ok' ? '9 5' : statut === 'faible' ? '6 6' : '2 5';
          return { id: `${i}-${r}`, cx, cy, rayon, couleur: COULEURS_FRONT[statut], tirets };
        })
        .filter(({ cx, cy, rayon }) => cx > -rayon - margeX && cy > -rayon - margeY && cx < largeur + rayon + margeX && cy < hauteur + rayon + margeY);
    });
  });
  /** Les vibrations des vers sous terre, seulement de tout près (K42, D820). */
  // D1173 (Q-K213) : le sol qui tremble autour d'une de tes flottes, juste avant qu'un ver surgisse, se voit à tous les zooms.
  const vibrations = $derived(
    [
      ...(niveau < 2 ? [] : versSousTerre).map((v) => ({ id: v.id, point: v.point, k: echelle / 2 })),
      ...versSousTerre
        .filter((v) => v.tremble)
        .map((v) => ({ id: `t${v.id}`, point: v.tremble!, k: Math.max(echelle / 2, 0.7) })),
    ]
      .map((v) => {
        const [x, y] = ecranPose(v.point);
        return { id: v.id, x, y, k: v.k, html: dessinVibration(`vb${v.id.replace(/W/g, '')}-`) };
      })
          .filter(({ x, y }) => {
            const marge = 170 * (pose.echelle / 2);
            return x > -marge - margeX && y > -marge - margeY && x < largeur + marge + margeX && y < hauteur + marge + margeY;
          }),
  );
  /** La hauteur voulue par le contenu de la fiche (elle ne dépend pas de sa place à l'écran). */
  let hauteFiche = $state(348);
  function mesurerFiche(el: HTMLElement) {
    const lire = () => (hauteFiche = el.scrollHeight + 2);
    const taille = new ResizeObserver(lire);
    const contenu = new MutationObserver(lire);
    taille.observe(el);
    contenu.observe(el, { childList: true, subtree: true, characterData: true });
    lire();
    return {
      destroy() {
        taille.disconnect();
        contenu.disconnect();
      },
    };
  }
  /** D1516, D1528 : une couvée ou une colonie qu'une flotte peut attaquer montre ses ordres : la fiche est plus large. */
  // Ses flottes parties, le Raider garde la même fiche au même endroit : on suit sa route à côté.
  const attaquable = $derived(
    visite && raideuses.length + mesRaids.length > 0 && vue.grade === 'major' && fiche !== null && (fiche.colonie !== undefined || cleStructure(fiche) !== null),
  );
  const largeurFiche = $derived((ruche !== null && menee !== null && !guide) || attaquable ? 360 : 280);
  /** D1837 : la fiche d'une cible se range au bord droit : la carte montre toute la route, et la fiche ne bouge pas avec elle. */
  const bordFiche = $derived(ui.colonneRepliee ? largeur - 54 : libre);
  const rangee = $derived(bordFiche - largeurFiche - 8);
  /** Cadre un trajet dans la partie libre de la carte ; `fiche` : à gauche de la fiche rangée. */
  function cadrerRoute(points: Point[], aCote: boolean) {
    cadrer(points, aCote || ui.etroit ? 0 : 60, aCote && !ui.etroit ? libre - Math.max(0, bordFiche - 368) : 0);
  }
  /** La fiche s'ouvre à côté du point, sans sortir de la carte. */
  const ancre = $derived.by(() => {
    if (fiche === null || ui.etroit) return '';
    const [x, y] = ecran(fiche.point);
    if (attaquable && (x < rangee - 24 || x > rangee + largeurFiche + 24)) return `width:${largeurFiche}px;left:${rangee}px;top:60px;max-height:${hauteur - 72}px`;
    // Du côté opposé à la flotte, pour laisser voir le trajet proposé.
    const flotteADroite = apercu !== null && menee !== null && ecart(fiche.point, placeDe(menee.flotte, instant))[0] > 0;
    const droite = flotteADroite ? x - largeurFiche - 24 < 110 : x + 24 + largeurFiche < libre;
    const gauche = droite ? x + 24 : x - largeurFiche - 24;
    // D1462 : jamais par-dessus la barre des flottes, où l'on choisit celle qu'on envoie.
    const bas = flottes.length > 0 && !visite ? 62 : 12;
    // D1507 : elle monte assez pour tenir en entier quand la carte en a la place.
    const haut = Math.max(60, Math.min(hauteur - Math.max(200, hauteFiche) - bas, y - 40));
    // D1336 (Kewop, 20/12) : la fiche ne sort jamais par le bas ; plus longue que la place, elle défile. Sinon le bouton
    // « Envoyer », sous les cours d'une Métropole, restait hors de l'écran.
    // D1831 : ni sous les boutons des vues, posés sur le bord gauche de la carte, ni hors du bord droit.
    const cale = Math.max(haut < 160 ? 52 : 8, Math.min(gauche, libre - largeurFiche - 8));
    return `width:${largeurFiche}px;left:${cale}px;top:${haut}px;max-height:${Math.max(200, hauteur - haut - bas)}px`;
  });
  /** La fiche d'une cible est rangée au bord droit : le bandeau du bas se recentre dans ce qui reste. */
  const aDroite = $derived(attaquable && ancre.includes(`left:${rangee}px`));

  let filtres = $state(false);
  let legende = $state(false);
  // D1432 : au téléphone, une fiche ouverte ferme les filtres et « Aller à… » (et l'inverse, sur leurs boutons).
  $effect(() => {
    if (!ui.etroit || fiche === null) return;
    untrack(() => {
      filtres = false;
      allerOuvert = false;
    });
  });
  // D1432 : « Aller à… », ouvert en touchant les coordonnées : des coordonnées, ou le nom d'un lieu déjà sur la carte
  // (jamais les couvées, les dangers ni les points d'intérêt : ceux-là se trouvent).
  let allerOuvert = $state(false);
  let allerTexte = $state('');
  let champAller = $state<HTMLInputElement | null>(null);
  $effect(() => {
    if (allerOuvert) champAller?.focus();
  });
  const NOMMES: Couche[] = ['base', 'metropole', 'capitale', 'superviseur', 'front', 'colon', 'ligue'];
  const plat = (s: string) => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase().trim();
  const allerPoint = $derived(allerOuvert ? lireCoordonnees(allerTexte) : null);
  const allerLieux = $derived.by((): { id: string; nom: string; point: Point; lieu: Lieu | null }[] => {
    const cherche = plat(allerTexte);
    if (!allerOuvert || cherche === '') return [];
    const flottesIci = flottes.map((f) => ({ id: `flotte${f.numero}`, nom: nomFlotte(vue, f.numero), point: placeDe(f.flotte, lent), lieu: null }));
    const connus = lieux.filter((l) => NOMMES.includes(l.couche)).map((l) => ({ id: l.id, nom: l.nom, point: l.point, lieu: l }));
    return [...flottesIci, ...connus]
      .filter((l) => plat(l.nom).includes(cherche))
      .sort((a, b) => Number(plat(b.nom).startsWith(cherche)) - Number(plat(a.nom).startsWith(cherche)))
      .slice(0, 6);
  });
  function ouvrirAller() {
    allerOuvert = !allerOuvert;
    allerTexte = '';
    if (ui.etroit) {
      filtres = false;
      ui.lieuCarte = null;
    }
  }
  function allerA(point: Point, lieu: Lieu | null) {
    allerOuvert = false;
    if (lieu !== null) {
      if (!coucheVisible(lieu.couche)) ui.couchesCachees = ui.couchesCachees.filter((c) => c !== lieu.couche);
      ui.lieuCarte = lieu.id;
    }
    voyager(point, Math.max(z, NIVEAUX[1].z));
  }
  function validerAller() {
    const premier = allerLieux[0];
    if (allerPoint !== null) allerA(allerPoint, null);
    else if (premier) allerA(premier.point, premier.lieu);
  }
  // D1432 : une flotte qui ne peut pas partir le dit avant le clic ; à sec loin de la base, le remorquage est à côté.
  const refusMenee = $derived(menee === null || guide ? null : refusDepart(menee.flotte));
  const remorquable = $derived(menee !== null && !guide && !visite && aSec(menee.flotte) && !menee.flotte.trajet && !estA(menee.flotte, vue.base));
  const prixRemorquage = jeu.catalogue!.flottes.regles.remorquage_tx;
  const refusCourts: Record<string, string> = t.refus_courts;
  /** Au téléphone, le nom d'une infrastructure s'écrit dès K4 à moins d'une case K (300 u) de la base (D1432). */
  const nomInfra = (l: Lieu) => niveau === 2 || (ui.etroit && niveau === 1 && Math.hypot(...ecart(vue.base, l.point)) < CASE_K);
  function basculerCouche(couche: Couche) {
    ui.couchesCachees = ui.couchesCachees.includes(couche)
      ? ui.couchesCachees.filter((c) => c !== couche)
      : [...ui.couchesCachees, couche];
  }
  /** La fenêtre Livrer ouverte sur ce bastion (D861). */
  let livrerBastion = $state<number | null>(null);
  let nettoyerBastion = $state<number | null>(null);
</script>

<svelte:window onkeydown={(e) => (touche(e), clavier(e))} onkeyup={relacherTouche} onblur={() => tenues.clear()} />

<div class="planete" class:etroit={ui.etroit} class:vise={deplacement || trace.enCours} class:trace={trace.enCours} bind:clientWidth={largeur} bind:clientHeight={hauteur}>
  {#if qualiteCarte !== '2d'}
    <canvas class="terrain" bind:this={toileGl} aria-hidden="true"></canvas>
  {/if}
  {#if compteur}
    <div class="compteur" role="status">
      <b>{t.compteur_titre}</b>
      <span>{remplir(t.compteur_ips, { n: mesure.ips })}</span>
      <span>{remplir(t.compteur_pire, { n: mesure.pire })}</span>
      {#if mesure.cause}<span>{mesure.cause}</span>{/if}
      {#if mesure.detail}<span>{mesure.detail}</span>{/if}
      {#if mesure.envois}<span>{mesure.envois}</span>{/if}
      {#if mesure.anime}<span>{mesure.anime}</span>{/if}
      <span>{glActif ? remplir(t.compteur_webgl, { q: t.qualites[qualiteCarte], n: mesure.memoire }) : t.compteur_2d}</span>
      <label>
        {t.compteur_qualite}
        <select value={choixCarte} onchange={(e) => imposerQualite((e.currentTarget as HTMLSelectElement).value as Choix)}>
          {#each QUALITES as q (q)}
            <option value={q}>{q === 'auto' ? remplir(t.qualite_auto, { q: t.qualites[qualiteCarte] }) : t.qualites[q]}</option>
          {/each}
        </select>
      </label>
    </div>
  {/if}
  <canvas
    bind:this={toile}
    class:glisse
    aria-label={t.carte}
    onpointerdown={appuyer}
    onpointermove={bouger}
    onpointerup={lacher}
    onpointercancel={lacher}
    ondblclick={doubler}
    onpointerleave={() => {
      curseur = null;
      oublierSurvol();
    }}
  ></canvas>

  <!-- D1137 : la grille des coordonnées (maquette v4), sous les repères. D1199 (Preda, 18/12) : les noms des cases
       dans deux règles sombres, comme la maquette Planète. D1300 (Preda : « plutôt en haut et à droite ») : les
       colonnes en haut, les lignes à droite. -->
  <svg class="grille" class:loin={niveau === 0} aria-hidden="true">
    {#each grille.x as g (g.u)}
      <line x1={g.ecran} y1="0" x2={g.ecran} y2={hauteur} class:fort={g.fort} />
    {/each}
    {#each grille.y as g (g.u)}
      <line x1="0" y1={g.ecran} x2={largeur} y2={g.ecran} class:fort={g.fort} />
    {/each}
  </svg>
  <div class="regle haut" aria-hidden="true">
    {#each nomsGrille.x as g (g.u)}
      {#if g.ecran > 60 && g.ecran < largeur - 34}
        <span class:fort={g.fort} style:transform="translate({g.ecran}px, 0) translate(-50%, 0)">{g.nom}</span>
      {/if}
    {/each}
  </div>
  <div class="regle droite" aria-hidden="true">
    {#each nomsGrille.y as g (g.u)}
      {#if g.ecran > 30 && g.ecran < hauteur - 8}
        <span class:fort={g.fort} style:transform="translate(0, {g.ecran}px) translate(0, -50%)">{g.nom}</span>
      {/if}
    {/each}
  </div>

  <!-- D1191 : le calque des repères, qui glisse d'un bloc pendant qu'on fait glisser la carte. -->
  <div class="calque-reperes" class:fige={glisse} class:loin={niveau === 0} style:transform="translate({decalage[0]}px, {decalage[1]}px)">
  <!-- Les zones de danger, animées, toujours sous les repères (D702, D704 à D722) ; le dessin de la maquette, à
       2 px par unité, suit le zoom. -->
  {#if dessins && !glActif && coucheVisible('danger')}
    <div class="zones" aria-hidden="true">
      {#each zones as z (z.id)}
        <div class="zone" class:dort={zoneHorsEcran(z)} style:transform="translate({z.x}px, {z.y}px) scale({(z.k * pose.echelle) / 2})" use:immobile>{@html z.html}</div>
      {/each}
    </div>
  {/if}

  <!-- L'anneau d'un bastion autour de la couvée qu'il tient (D862), de tout près seulement (K42). -->
  {#if anneaux.length > 0}
    <svg class="anneaux" aria-hidden="true">
      {#each anneaux as a (a.id)}
        <circle cx={a.cx} cy={a.cy} r={a.rayon} fill="rgba(236, 91, 189, 0.08)" stroke={a.couleur} stroke-width="2" stroke-dasharray={a.tirets} />
      {/each}
    </svg>
  {/if}

  <!-- Un ver sous terre : le sol vibre, et rien d'autre (D820) ; on ne le voit que de tout près. -->
  {#if vibrations.length > 0 && coucheVisible('danger')}
    <div class="zones" aria-hidden="true">
      {#each vibrations as v (v.id)}
        <div class="zone" style:transform="translate({v.x}px, {v.y}px) scale({v.k})" use:immobile>{@html v.html}</div>
      {/each}
    </div>
  {/if}

  <!-- D1199 (Preda, 18/12 : « représente ma base par le même symbole que sur l'image, en incluant la portée du radar
       et l'animation ») : sa portée de vue (D1300 : sa vue, ou le radar du Périmètre s'il porte plus loin, D1189) et le
       balayage qui tourne (maquette Planète), sous les repères. D1315 : plus de signal qui s'élargit autour de la base. -->
  {#each reperes.filter((l) => l.couche === 'base') as l (l.id)}
    {@const r = Math.max(0, vue.bilan.vue_u) * pose.echelle}
    {#if r > 6}
      <span class="radar-base" aria-hidden="true" style:width="{2 * r}px" style:height="{2 * r}px" style:transform="translate({l.place[0]}px, {l.place[1]}px) translate(-50%, -50%)"></span>
    {/if}
  {/each}

  <!-- Un repère déplacé : un fil et un point marquent sa vraie place (D702). -->
  <svg class="fils" aria-hidden="true">
    {#each reperes.filter((l) => l.place !== l.vraie) as l (l.id)}
      <line x1={l.vraie[0]} y1={l.vraie[1]} x2={l.place[0]} y2={l.place[1]} />
      <circle cx={l.vraie[0]} cy={l.vraie[1]} r="2.5" />
    {/each}
  </svg>

  {#each reperes as l (l.id)}
    {#if l.pile.length > 0}
      <button
        {...depuisRepere}
        class="repere pile"
        class:ouverte={pileOuverte === l.id}
        class:raidable={l.pile.some((p) => raidables.some((c) => c === p.colonie))}
        style:transform="translate({l.place[0]}px, {l.place[1]}px) translate(-50%, -50%)"
        aria-label={remplir(t.pile, { n: l.pile.length })}
        aria-expanded={pileOuverte === l.id}
        title={l.pile.map((p) => p.nom).join(' · ')}
        onclick={() => (pileOuverte = pileOuverte === l.id ? null : l.id)}
      >
        <Repere couche={l.couche} {niveau} livraison={l.livraison} ligue={vue.etat.ligue ?? null} {planete} roche={rocheDe(l)} />
        <span class="nombre">{l.pile.length}</span>
      </button>
      {#if pileOuverte === l.id}
        <ul class="liste-pile" style:transform="translate({l.place[0] + l.taille / 2 + 10}px, {l.place[1] - 14}px)">
          {#each l.pile as p (p.id)}
            <li>
              <button
                onclick={() => {
                  pileOuverte = null;
                  choisir(p);
                }}
              >
                <span class="mini"><Repere couche={p.couche} petit couvee={p.couvee ?? 0} livraison={p.livraison} ligue={vue.etat.ligue ?? null} {planete} roche={rocheDe(p)} /></span>
                {p.nom}
              </button>
            </li>
          {/each}
        </ul>
      {/if}
    {:else}
    <button
      {...depuisRepere}
      class="repere"
      class:clignote={l.id === vise && l.id !== choisi}
      class:horde={l.id === 'horde'}
      class:raidable={raidables.some((c) => c === l.colonie)}
      class:neuf={guide && (presente === l.couche || presente === l.id || (presente === 'nid' && l.couche === 'essaim'))}
      class:choisi={l.id === choisi}
      class:vise={enOperation !== null && l.id === lieuDeStructure(enOperation.cible)}
      style:--vise={TEINTES_OPERATION[enOperation?.attaquante ?? '']}
      style:transform="translate({l.place[0]}px, {l.place[1]}px) translate(-50%, -50%)"
      aria-label={l.nom}
      title={l.nom}
      onclick={() => choisir(l)}
    >
      <Repere couche={l.couche} {niveau} horde={l.id === 'horde'} cap={l.id === 'horde' ? capHorde : null} livraison={l.livraison} ligue={vue.etat.ligue ?? null} planete={l.essaim ?? planete} picto={pictoDe(l)} roche={rocheDe(l)} photo={l.photo ?? ''} couvee={l.couvee ?? 0} front={l.front} prise={l.prise ?? null} infra={l.plateforme ? 'plateforme' : (l.infra ?? '')} sorte={l.sorte ?? ''} abimee={l.abimee ?? false} />
      <!-- D1191 (Preda, 18/12) : le nom des infrastructures de l'État (mines, usines…), de tout près seulement (K42). -->
      {#if (l.id === 'horde' || ['base', 'metropole', 'capitale', 'mission', 'interet'].includes(l.couche)) && (!l.infra || nomInfra(l))}<span class="nom" class:base={l.couche === 'base'}>{l.nom}</span>{/if}
      {#if enOperation && niveau > 0 && l.id === lieuDeStructure(enOperation.cible)}<span class="nom vise">{nomOperation(operation.page!.semaine, enOperation.attaquante)}</span>{/if}
    </button>
    {/if}
  {/each}

  <!-- La flotte de la Capitale envoyée contre un camp dénoncé (D638) : visible de tous. -->
  {#each raidsEnRoute as raid (raid.camp)}
    {@const place = ecranPose(raid.point)}
    <span class="raid" aria-label={t.raid} title={t.raid} style:transform="translate({place[0]}px, {place[1]}px) translate(-50%, -50%)">
      <span class="nom-raid">{t.raid}</span>
    </span>
  {/each}

  <!-- Les pillards en route vers une base d'ici (D688) : leur route, et eux qui avancent. -->
  {#if pillards.length > 0}
    <svg class="fils routes-pillards" aria-hidden="true">
      {#each pillards as p (p.id)}
        {@const a = ecranPose(p.point)}
        {@const b = ecranPose(p.menace?.point ?? p.pilleurTrain!.point)}
        <line x1={a[0]} y1={a[1]} x2={b[0]} y2={b[1]} />
        <circle cx={b[0]} cy={b[1]} r="5" />
      {/each}
    </svg>
  {/if}
  {#each pillards as p (p.id)}
    {@const place = ecranPose(p.point)}
    <button
      class="pillard"
      class:choisi={choisi === p.id}
      aria-label={p.nom}
      title={p.nom}
      style:transform="translate({place[0]}px, {place[1]}px) translate(-50%, -50%)"
      onclick={() => choisir(p)}
    >
      <span class="nom-raid">{p.nom}</span>
    </button>
  {/each}

  <!-- D1844 : les salves de missiles en vol : leur traînée, ce qui leur reste à faire, et leur cible. -->
  {#if volsCarte.length > 0}
    <svg class="fils routes-missiles" aria-hidden="true">
      {#each volsCarte as l (l.id)}
        {@const v = l.vol!}
        {@const a = ecranPose(l.point)}
        {@const e = ecart(l.point, v.point!)}
        {@const loin = Math.max(0.01, Math.hypot(e[0], e[1]))}
        {@const queue = Math.min(120, Math.hypot(...ecart(v.depuis!, l.point)) * pose.echelle)}
        {@const u = [e[0] / loin, e[1] / loin]}
        {@const b = [a[0] - u[0] * queue, a[1] - u[1] * queue]}
        {@const c = [a[0] + e[0] * pose.echelle, a[1] + e[1] * pose.echelle]}
        {@const teinte = v.emplacement === null ? '#ff5a50' : '#ffbe5c'}
        <linearGradient id="feu-{l.id}" gradientUnits="userSpaceOnUse" x1={a[0]} y1={a[1]} x2={b[0]} y2={b[1]}>
          <stop offset="0" stop-color="#fff6e6" stop-opacity="0.95" />
          <stop offset="0.18" stop-color={teinte} stop-opacity="0.8" />
          <stop offset="1" stop-color={teinte} stop-opacity="0" />
        </linearGradient>
        <line class="reste" style:stroke={teinte} x1={a[0]} y1={a[1]} x2={c[0]} y2={c[1]} />
        <path class="trainee" fill="url(#feu-{l.id})" d="M{a[0] - u[1] * 3.4} {a[1] + u[0] * 3.4}L{b[0]} {b[1]}L{a[0] + u[1] * 3.4} {a[1] - u[0] * 3.4}z" />
        <path class="impact" stroke={teinte} d="M{c[0] - 9} {c[1]}a9 9 0 1 0 18 0a9 9 0 1 0 -18 0M{c[0] - 14} {c[1]}h7M{c[0] + 7} {c[1]}h7M{c[0]} {c[1] - 14}v7M{c[0]} {c[1] + 7}v7" />
      {/each}
    </svg>
  {/if}
  {#each volsCarte as l (l.id)}
    {@const place = ecranPose(l.point)}
    {@const e = ecart(l.point, l.vol!.point!)}
    <button
      class="missile"
      class:mien={l.vol!.emplacement !== null}
      class:choisi={choisi === l.id}
      aria-label={l.nom}
      title={l.nom}
      style:transform="translate({place[0]}px, {place[1]}px) translate(-50%, -50%)"
      onclick={() => choisir(l)}
    >
      <svg width="26" height="26" viewBox="-13 -13 26 26" aria-hidden="true" style:transform="rotate({Math.round((Math.atan2(e[0], -e[1]) * 180) / Math.PI)}deg)">
        <path d="M0-11c2.2 2.6 3 5.4 3 8.6V5h-6v-7.4c0-3.2.8-6 3-8.6z" />
        <path d="M-3 1l-3.4 4.2V8L-3 6.4M3 1l3.4 4.2V8L3 6.4" />
      </svg>
      {#if niveau > 0}<span class="nom-raid">{l.vol!.nombre}</span>{/if}
    </button>
  {/each}

  {#if essai !== null}
    {#await essai then { default: EssaiSurface }}
      <EssaiSurface
        {planete}
        hordes={hordesCarte.map((l) => l.point as [number, number])}
        etat={`${saisonMatiere}_${{ a: 'A', b: 'B', mi: 'mi' }[mareeMatiere as string] ?? mareeMatiere}`}
        moteur={() => moteur}
        viser={(p, zoom) => (arreter(), (z = borneZ(zoom)), (centre = boucler(p)))}
        poser={(l) => (dangersEssai = l)}
        vers={(p) => (versEssai = p)}
        eclipse={(a) => (eclipseEssai = a)}
        halo={(oui) => (haloHordes = oui)}
      />
    {/await}
  {/if}

  <!-- D896 : les hordes de l'Essaim en marche, et ce qui leur reste de chemin. -->
  {#if hordesCarte.length > 0}
    <svg class="fils routes-hordes" aria-hidden="true">
      {#each hordesCarte as l (l.id)}
        <polyline points={resteHorde(l.horde!, l.point)} class:air={l.horde!.aerienne} class:moi={l.horde!.vers_moi} />
      {/each}
    </svg>
  {/if}
  <!-- D1300 (Preda, 18/12 : « c'était une image que j'avais créée pour les hordes ») : la tête de bête de profil dans
       son disque à pointes (D720), la pointe vers où elle marche ; autour, la zone qu'elle couvre, selon ses unités
       (`rayonHorde`) ; son nom dessous. -->
  {#each hordesCarte as l (l.id)}
    {@const place = ecranPose(l.point)}
    {@const r = rayonHorde(l.horde!) * pose.echelle}
    {#if r > 6}
      <span
        class="zone-horde"
        class:air={l.horde!.aerienne}
        class:moi={l.horde!.vers_moi}
        aria-hidden="true"
        style:width="{2 * r}px"
        style:height="{2 * r}px"
        style:transform="translate({place[0]}px, {place[1]}px) translate(-50%, -50%)"
      ></span>
    {/if}
    <button
      class="horde-marche"
      class:sans-halo={!haloHordes}
      class:moi={l.horde!.vers_moi}
      class:choisi={choisi === l.id}
      aria-label={l.nom}
      title={l.nom}
      style:transform="translate({place[0]}px, {place[1]}px) translate(-50%, -50%)"
      onclick={() => choisir(l)}
    >
      <Repere couche="essaim" {niveau} horde cap={capDeHorde(l.horde!)} {planete} />
      <!-- D1315 (Preda, 19/12) : le nom de la horde seulement en K42 ; de plus loin, le repère seul. -->
      {#if niveau === 2}<span class="nom-horde">{l.nom} · {nombre(nombreUnites(l.horde!))}</span>{/if}
    </button>
  {/each}

  <!-- D991 : le Ver de l'Essaim d'où sort une horde au sol. -->
  {#each versCarte as v (v.id)}
    {@const place = ecranPose(v.point)}
    <span class="ver-essaim" aria-label={th.ver} title={th.ver} style:transform="translate({place[0]}px, {place[1]}px) translate(-50%, -50%)">
      <svg width="22" height="22" viewBox="-12 -12 24 24" aria-hidden="true">
        <circle r="10" fill="#1a0d12" stroke="#c4475a" stroke-width="1.8" />
        {#each [0, 45, 90, 135, 180, 225, 270, 315] as a (a)}
          <path d="M0 -9.2L1.6 -5.4H-1.6z" fill="#e0a3ad" transform="rotate({a})" />
        {/each}
        <circle r="3.2" fill="#000" />
      </svg>
    </span>
  {/each}

  <!-- Mes flottes parties raider une colonie de la planète visitée (D685). -->
  {#each mesRaids as r (r.numero)}
    {@const place = ecranPose(r.point)}
    <span class="raid" aria-label={r.nom} title={r.nom} style:transform="translate({place[0]}px, {place[1]}px) translate(-50%, -50%)">
      <span class="nom-raid">{r.nom}</span>
    </span>
  {/each}

  <!-- D1199 (Preda, 18/12 : « représente-les avec une flèche et leur zone radar comme sur l'image ») : le rayon où
       chaque flotte voit passer une flotte ennemie (D851, doublé par un radar de bord). D1435 (Preda : « un seul suffit ») :
       plus de second cercle pour le cartographe (D633). -->
  {#each flottes as f (f.numero)}
    {@const r = detectionDe(f.flotte, vue.bilan.portee_radar_x) * pose.echelle}
    {#if r > 6}
      {@const place = ecranPose(placeDe(f.flotte, instant))}
      <span
        class="zone-radar"
        class:menee={f.numero === menee?.numero}
        aria-hidden="true"
        style:width="{2 * r}px"
        style:height="{2 * r}px"
        style:transform="translate({place[0]}px, {place[1]}px) translate(-50%, -50%)"
      ></span>
    {/if}
  {/each}
  <!-- D1812 : la zone que voit chacune de mes plateformes de surveillance. -->
  {#each [...plateformes, ...autresPostes.map((p) => ({ ...p, radar: '' }))] as p, i (i)}
    {@const r = rayonPlateforme(p) * pose.echelle}
    {@const place = ecranPose(p.point as Point)}
    <span
      class="zone-radar"
      aria-hidden="true"
      style:width="{2 * r}px"
      style:height="{2 * r}px"
      style:transform="translate({place[0]}px, {place[1]}px) translate(-50%, -50%)"
    ></span>
  {/each}
  {#each flottes as f, i (f.numero)}
    {@const place = ecranPose(placeDe(f.flotte, instant))}
    {@const ton = tonFlotte(f.flotte)}
    <!-- D1835 : des flottes au même endroit (deux flottes au même bastion) : leurs noms s'écrivent l'un sous l'autre. -->
    {@const rang = flottes.slice(0, i).filter((g) => {
      const autre = ecranPose(placeDe(g.flotte, instant));
      return Math.abs(autre[0] - place[0]) < 120 && Math.abs(autre[1] - place[1]) < 18;
    }).length}
    <!-- D1507 : un repère juste à droite (la base, le plus souvent) : le nom de la flotte passe à gauche, ils ne se croisent plus. -->
    {@const gauche = reperes.some((l) => l.place[0] - place[0] > -12 && l.place[0] - place[0] < 120 && Math.abs(l.place[1] - place[1]) < 54)}
    <!-- D1199 : une flèche tournée vers où la flotte va, comme la maquette Planète ; « F1 · 0:42 » ou « F1 · immobile ». -->
    <button
      class="fleche {ton}"
      class:gauche
      class:menee={f.numero === menee?.numero}
      style:width="{TAILLE_FLOTTE[niveau]}px"
      style:height="{TAILLE_FLOTTE[niveau]}px"
      style:transform="translate({place[0]}px, {place[1]}px) translate(-50%, -50%)"
      aria-label={nomFlotte(vue, f.numero)}
      title={nomFlotte(vue, f.numero)}
      aria-pressed={f.numero === menee?.numero}
      onclick={() => choisirFlotte(f.numero)}
    >
      <svg viewBox="-12 -12 24 24" aria-hidden="true">
        <path d="M0 -10L6 7L0 3.4L-6 7Z" transform="rotate({capDe(f.numero, f.flotte)})" />
      </svg>
      <span class="etiquette" style:margin-bottom={rang > 0 ? `${-20 * rang}px` : null}>{nomFlotte(vue, f.numero)}{f.flotte.trajet !== null ? ` · ${etatFlotte(f.flotte)}` : ''}</span>
    </button>
  {/each}

  {#if survol || survolBilan}
    {@const place = ecranPose(survol ? [survol.points[survol.points.length - 1][0], survol.points[survol.points.length - 1][1]] : survolBilan!.point)}
    <span class="survol" style:transform="translate({place[0]}px, {place[1]}px) translate(-50%, 16px)">
      {#if survol}<b>{remplir(t.deplacement_survol, { temps: dureeJeu(survol.arrivee - survol.depart), reel: temps(Math.round(survol.arrivee - survol.depart)) })}</b>{/if}
      {#if survolBilan}<BilanCarburantTrajet bilan={survolBilan.bilan} court />{/if}
    </span>
  {/if}
  {#if fiche?.libre}
    {@const place = ecranPose(fiche.point)}
    <span class="cible" aria-hidden="true" style:transform="translate({place[0]}px, {place[1]}px) translate(-50%, -50%)"></span>
  {/if}
  </div>

  {#if presente === 'maree'}
    <p class="maree" class:haute={maree > 0.5}>{maree > 0.5 ? t.maree_haute : t.maree_calme}</p>
  {/if}
  {#if attente() === 'glisser'}
    <span class="main" aria-hidden="true"><Icone trace="M3 12h18 M7 8l-4 4 4 4 M17 8l4 4-4 4" taille={34} /></span>
  {/if}

  <div class="outils">
    <div class="barre">
      {#if guide}
        <span class="ici" class:encadre={montre('carte:coordonnees')} title={t.curseur}>
          {coordonnees(curseur ?? centre, niveau)}
        </span>
      {:else}
        <button class="ici" class:actif={allerOuvert} aria-expanded={allerOuvert} aria-label={t.aller_a} title={t.aller_a} onclick={ouvrirAller}>
          {coordonnees(curseur ?? centre, niveau)}
        </button>
      {/if}
      <!-- D1432 : au doigt, on pince : − et + ne restent que sur PC. -->
      {#if !ui.etroit}<button aria-label={t.dezoomer} title={t.dezoomer} disabled={bloque} onclick={() => approcher(1 / 1.6)}><Icone trace={SIGNES.moins} taille={14} /></button>{/if}
      {#each NIVEAUX as n, i (n.nom)}
        <button
          class="niveau"
          class:actif={i === niveau}
          class:clignote={attente() === `zoom:${i}`}
          aria-pressed={i === niveau}
          disabled={bloque && i > 0}
          onclick={() => approcher(n.z / (approche ? zVise : z))}
        >
          {n.nom}
        </button>
      {/each}
      {#if !ui.etroit}<button aria-label={t.zoomer} title={t.zoomer} disabled={bloque} onclick={() => approcher(1.6)}><Icone trace={SIGNES.plus} taille={14} /></button>{/if}
      <button class="chezmoi" class:clignote={perdu} aria-label={t.ma_base} title={t.ma_base} onclick={recentrer}>
        <Icone trace="M12 3v4 M12 17v4 M3 12h4 M17 12h4 M12 9a3 3 0 100 6 3 3 0 000-6z" taille={16} />
      </button>
      <button class="filtres" class:actif={filtres} aria-pressed={filtres} aria-label={t.filtres} onclick={() => {
        filtres = !filtres;
        allerOuvert = false;
        if (filtres && ui.etroit) ui.lieuCarte = null;
      }}>
        <Icone trace="M4 5h16l-6 7v6l-4 2v-8z" taille={14} />
        {#if !ui.etroit}{t.filtres}{/if}
      </button>
      {#if !ui.etroit}{@render temps_mer()}{/if}
    </div>
    {#if ui.etroit && !visite && !guide}<div class="barre mer">{@render temps_mer()}</div>{/if}
    {#snippet temps_mer()}
      {#if !visite && !guide}
        <!-- La saison (D632) et la marée en 3 temps (D299), sans compte à rebours (D821) ; les barrages endommagés (D893). -->
        <span class="saison" class:haute={vue.maree} title={mer.aide}>{mer.nom}</span>
        <!-- D1755 : l'éclipse dit qu'un saut court est ouvert ; un clic mène à la vue Espace. -->
        {#if eclipse}
          <Lien vers={CHEMIN_ESPACE} classe="saison eclipse">{remplir(t.eclipse, { planetes: eclipsesIci.map((e) => `${(textes.jeu.planetes as Record<string, string>)[e.avec] ?? e.avec} ${duree(Math.ceil(e.ferme / 60) * 60)}`.replaceAll(' ', '\u00a0')).join(', ') })}</Lien>
        {/if}
        {#each vue.ruptures as r (r.barrage)}
          <!-- D1458 : un clic montre le barrage et sa fiche. -->
          <button class="saison haute rompu" title={t.barrage_rompu_aide} onclick={() => (ui.ouvrirLieu = `barrage_${r.barrage}`)}>{remplir(t.barrage_rompu, { n: r.barrage })}</button>
        {/each}
      {/if}
    {/snippet}

    {#if allerOuvert}
      <form
        class="aller"
        onsubmit={(e) => {
          e.preventDefault();
          validerAller();
        }}
      >
        <div class="saisie">
          <input bind:this={champAller} bind:value={allerTexte} type="search" autocomplete="off" aria-label={t.aller_champ} placeholder={t.aller_champ} onkeydown={(e) => e.key === 'Escape' && (allerOuvert = false)} />
          <button class="btn sm plein" disabled={allerPoint === null && allerLieux.length === 0}>{t.aller_a}</button>
        </div>
        {#each allerLieux as l (l.id)}
          <button type="button" class="resultat" onclick={() => allerA(l.point, l.lieu)}>{l.nom}<span>{coordonnees(l.point, 2)}</span></button>
        {/each}
        {#if allerTexte.trim().length > 1 && allerPoint === null && allerLieux.length === 0}<p>{t.aller_rien}</p>{/if}
      </form>
    {/if}

    {#if filtres}
      {#if !guide}
        <div class="couches">
          {#each couchesListees as couche (couche)}
            <button
              class:actif={coucheVisible(couche)}
              aria-pressed={coucheVisible(couche)}
              onclick={() => basculerCouche(couche)}
            >
              {couches[couche]}
            </button>
          {/each}
          {#if veille}<button class:actif={veilleMontree} aria-pressed={veilleMontree} onclick={() => (ui.veille = !veilleMontree)}>{visite ? t.veille.ennemis : t.veille.radars}</button>{/if}
          <button class:actif={legende} aria-pressed={legende} onclick={() => (legende = !legende)}>{t.legende}</button>
        </div>
      {/if}
      {#if legende}
        <div class="legende">
          <p class="lab">{t.legende}</p>
          {#each couchesListees.filter(coucheVisible) as couche (couche)}
            <p class="ligne" class:neuf={guide && (presente === couche || coucheDe(presente) === couche)}>
              <span class="signe"><Repere {couche} petit ligue={vue.etat.ligue ?? null} {planete} /></span>
              {couches[couche]}
            </p>
          {/each}
          {#if veilleMontree}
            <p class="ligne"><span class="signe"><i class="zone {regard} vu"></i></span>{visite ? t.veille.vu : t.veille.garde}</p>
            <p class="ligne"><span class="signe"><i class="zone {regard} libre"></i></span>{visite ? t.veille.couloir : ui.veilleVol ? t.veille.angle_mort_vol : t.veille.angle_mort}</p>
          {/if}
          {#if !ui.etroit}<p class="aide">{t.aide}</p>{/if}
        </div>
      {/if}
    {/if}
  </div>

  {#if fiche}
    <aside class="fiche" class:haute={flottes.length > 0} class:rangee={trace.enCours} style={ancre} use:mesurerFiche>
      <header>
        <strong>{fiche.nom}</strong>
        <span>
          {fiche.libre
            ? t.point_libre_sorte
            : fiche.vol
              ? fiche.vol.courte ? tm.courte : tm.longue
            : fiche.menace
              ? remplir(ti.sorte, { planete: (textes.jeu.planetes as Record<string, string>)[fiche.menace.planete] ?? fiche.menace.planete })
              : fiche.station
                ? textes.jeu.etal.sorte
                : fiche.plateforme
                  ? fiche.poseePar ? remplir(tpl.sorte_autre, { base: fiche.poseePar }) : tpl.sorte
                : fiche.infra === 'barrage'
                  ? textes.jeu.infra.sortes.barrage
                  : fiche.couche === 'interet'
                    ? t.un_interet
                    : couches[fiche.couche]}
        </span>
        <button aria-label={t.fermer} onclick={() => (ui.lieuCarte = null)}><Icone trace={SIGNES.croix} taille={14} /></button>
      </header>
      <dl>
        <div>
          <dt>{t.position}</dt>
          <dd>{coordonnees(fiche.point, 2)}</dd>
        </div>
        {#if fiche.couche === 'mission' && mission && !fiche.libre}
          <div>
            <dt>{mission.toxine ? textes.jeu.toxine.verser : t.livraison}</dt>
            <dd>{nomPoint(mission.livraison)}</dd>
          </div>
          {#if mission.toxine}
            <div>
              <dt>{textes.jeu.annonces.poids}</dt>
              <dd>{nombre(mission.poids_kg)} kg</dd>
            </div>
          {:else}
            <div>
              <dt>{t.prime}</dt>
              <dd>{nombre(mission.prime_tx)} {monnaie.sigle}</dd>
            </div>
          {/if}
        {/if}
        {#if fiche.vol}
          {@const v = fiche.vol}
          {#if v.cible}<div><dt>{tm.cible}</dt><dd class:alerte={v.mienne}>{v.cible}</dd></div>{/if}
          <div><dt>{ti.arrivee}</dt><dd class:alerte={v.emplacement === null && !v.courte}>{rebours(Math.max(0, v.arrivee - instant))}</dd></div>
          <div><dt>{tm.nom}</dt><dd>{v.nombre}</dd></div>
        {:else if fiche.menace}
          {@const m = fiche.menace}
          <div>
            <dt>{m.charge ? ti.cible_raidee : ti.cible}</dt>
            <dd class:alerte={m.mienne}>{m.mienne ? ti.ta_base : m.structure ? nomStructure(m.structure, planete) : m.cible}</dd>
          </div>
          <div>
            <dt>{m.charge ? ti.retour_charge : m.demi_tour != null ? ti.demi_tour : ti.arrivee}</dt>
            <dd class:alerte={m.demi_tour == null}>{rebours(Math.max(0, finRaid(m) - instant))}</dd>
          </div>
          <div>
            <dt>{ti.vehicules}</dt>
            <dd>{m.vehicules}</dd>
          </div>
          {#if m.prime_tx >= 1}
            <div>
              <dt>{ti.prime}</dt>
              <dd>{remplir(ti.prime_valeur, { tx: nombre(Math.round(m.prime_tx)) })}</dd>
            </div>
          {/if}
          {#if vue.etat.ligue === 'support' && !m.mienne}
            <div>
              <dt>{ti.prime_ligue}</dt>
              <dd>{remplir(ti.prime_ligue_valeur, { tx: taux(jeu.catalogue!.metiers.support.prime_par_point_tx) })}</dd>
            </div>
          {/if}
        {:else if !fiche.station && (fiche.couche === 'colon' || fiche.couche === 'ligue')}
          <div>
            <dt>{t.ligue}</dt>
            <dd>{fiche.couche === 'ligue' ? couches.ligue.split(' · ').pop() : t.ligue_inconnue}</dd>
          </div>
        {/if}
        {#if fiche.colonie}
          {@const c = fiche.colonie}
          {#if c.abri}
            <div>
              <dt>{tr.abri}</dt>
              <dd class="alerte">{remplir(abris[c.abri] ?? c.abri, { temps: c.jusqu_a ? rebours(Math.max(0, c.jusqu_a - instant)) : '' })}</dd>
            </div>
          {/if}
          {#if c.prime_tx > 0}
            <div>
              <dt>{tr.prime}</dt>
              <dd>{remplir(tr.prime_valeur, { tx: nombre(c.prime_tx) })}</dd>
            </div>
          {/if}
          {#each enRaid.filter((f) => f.flotte.saut?.raid?.nom === c.nom) as f (f.numero)}
            <div>
              <dt>{tr.titre}</dt>
              <dd class="alerte">
                {suiviRaid(f)}
              </dd>
            </div>
            {#each poursuivantes(vue, f.numero, f.flotte.saut!.raid!, instant) as p (p.intercepteur + p.rencontre)}
              <div>
                <dt>{tr.radar}</dt>
                <dd class="alerte">
                  {remplir(f.flotte.saut!.raid!.demi_tour != null && !f.flotte.saut!.raid!.charge ? tr.rattrape : p.embuscade ? tr.poursuivie_embuscade : tr.poursuivie, {
                    intercepteur: p.intercepteur,
                    temps: rebours(p.rencontre - instant),
                  })}
                </dd>
              </div>
            {/each}
          {/each}
        {/if}
        {#if fiche.appel}
          {@const b = fiche.appel.besoins}
          <div>
            <dt>{td.besoins}</dt>
            <dd>{direBesoins(b)}</dd>
          </div>
          <div>
            <dt>{td.paie}</dt>
            <dd>{prixAu(b)}</dd>
          </div>
        {/if}
        <!-- D1837, D1838 : ce Superviseur repère une flotte qu'il voit, une fois sur tant. -->
        {#if fiche.couche === 'superviseur' && !fiche.plateforme && veille?.chances[Number(fiche.id.slice('superviseur'.length))] != null}
          <div>
            <dt>{t.veille.chance}</dt>
            <dd>{nombre(veille.chances[Number(fiche.id.slice('superviseur'.length))]!)} %</dd>
          </div>
        {/if}
        {#if fiche.plateforme}
          {@const p = fiche.plateforme}
          <div>
            <dt>{tpl.rayon}</dt>
            <dd>{nombre(rayonPlateforme(p) / 10)} km</dd>
          </div>
          <div>
            <dt>{tpl.tient}</dt>
            <dd>{duree(Math.max(0, p.fin - instant))}</dd>
          </div>
        {/if}
        {#if fiche.interet}
          {@const p = fiche.interet}
          {#if !p.prive}
            <div>
              <dt>{t.repere_par}</dt>
              <!-- D1564 : la trouvaille d'un autre colon porte son nom à lui : « Savanah » faisait croire à la nôtre. -->
              <dd>{fiche.autre ?? nomObjet(p.equipier)}</dd>
            </div>
          {/if}
          <div>
            <dt>{t.contenu_estime}</dt>
            <dd>{contenuInteret(p)}</dd>
          </div>
          <div>
            <dt>{t.visibilite}</dt>
            {#if p.prive}
              <dd>{t.prive_debut}</dd>
            {:else if !fiche.autre && instant < p.repere + jeu.catalogue!.flottes.interet.prive_s}
              <dd>{remplir(t.prive_encore, { temps: rebours(p.repere + jeu.catalogue!.flottes.interet.prive_s - instant) })}</dd>
            {:else}
              <dd>{t.public}</dd>
            {/if}
          </div>
          <div>
            <dt>{t.expire}</dt>
            <dd class="alerte">{rebours(p.expire - instant)}</dd>
          </div>
        {/if}
        {#if fiche.butin}
          {@const b = fiche.butin}
          <div>
            <dt>{t.contenu_estime}</dt>
            <dd>{Object.entries(b.contenu).map(([o, q]) => objetCompte(o, q ?? 0)).join(', ')}</dd>
          </div>
          <div>
            <dt>{t.visibilite}</dt>
            <dd>{t.public}</dd>
          </div>
          <div>
            <dt>{b.sorte === 'nid' ? t.eclosion : t.expire}</dt>
            <dd class="alerte">{rebours(b.fin - instant)}</dd>
          </div>
        {/if}
        {#if fiche.camp}
          {@const c = fiche.camp}
          {@const raid = publics.raids.find((r) => r.camp === c.id)}
          <div>
            <dt>{t.camp_vend}</dt>
            <dd>
              {regles.article
                .map((a) => `${nomObjet(a.objet)}${a.prohibe ? ` (${t.interdit})` : ''}`)
                .join(', ')}
            </dd>
          </div>
          <div>
            <dt>{t.visibilite}</dt>
            <dd>{t.camp_secret}</dd>
          </div>
          {#if raid && raid.arrivee > instant}
            <div>
              <dt>{t.raid_arrive}</dt>
              <dd class="alerte">{rebours(raid.arrivee - instant)}</dd>
            </div>
          {:else if raid}
            <div>
              <dt>{t.camp_etat}</dt>
              <dd class="alerte">{t.camp_ferme_raid}</dd>
            </div>
          {:else}
            <div>
              <dt>{t.camp_part}</dt>
              <dd class="alerte">{rebours(c.fin - instant)}</dd>
            </div>
          {/if}
        {/if}
        {#if fiche.danger && !estVer}
          {@const g = fiche.danger}
          <div>
            <dt>{t.famille}</dt>
            <dd>{texteDanger(g.sorte).famille}</dd>
          </div>
          <div>
            <dt>{t.se_dissipe}</dt>
            <dd class="alerte">{rebours(g.fin - instant)}</dd>
          </div>
        {/if}
        {#if apercu}
          <div class="trajet">
            <dt>{tf.trajet}</dt>
            <dd>{remplir(tf.trajet_valeur, { km: nombre(kilometres(apercu)), temps: dureeJeu(apercu.arrivee - apercu.depart), reel: temps(apercu.arrivee - apercu.depart) })}</dd>
          </div>
          {#each apercu.dangers ?? [] as g (g.sorte)}
            <div class="trajet">
              <dt>{t.traverse}</dt>
              <dd class="alerte">{effetsTraversee(g)}</dd>
            </div>
          {/each}
        {/if}
        <!-- D1572 : pas de route, pas de carburant à compter ; à sec, le bilan reste (D1462). -->
        {#if bilanFiche && (apercu || refusMenee !== null)}
          <div class="trajet">
            <dt>{tf.carburant_trajet}</dt>
            <dd><BilanCarburantTrajet bilan={bilanFiche} /></dd>
          </div>
        {/if}
        {#if vivresFiche}
          <div>
            <dt>{textes.jeu.vivres.titre}</dt>
            <dd class:alerte={vivresFiche.rations <= 0}>{vivresFiche.rations <= 0 ? textes.jeu.vivres.aucune : remplir(textes.jeu.vivres.valeur, { n: nombre(vivresFiche.rations), max: nombre(vivresFiche.max) })}</dd>
          </div>
        {/if}
        {#if contreFiche}
          <div>
            <dt>{textes.jeu.contremesures_etat.titre}</dt>
            <dd class:alerte={contreFiche.n === 0}>{contreFiche.n === 0 ? textes.jeu.contremesures_etat.aucune : remplir(textes.jeu.contremesures_etat.valeur, contreFiche)}</dd>
          </div>
        {/if}
      </dl>
      {#if fiche.couche === 'mission' && mission && !fiche.libre && !mission.toxine && mission.niveau > jeu.catalogue!.missions.niveau_jouable}
        <!-- D1347 : une mission marquée avant qu'elles ne soient fermées : on prévient avant le voyage. -->
        <span class="flotte impossible" role="alert">{textes.jeu.annonces.bientot_aide}</span>
      {/if}
      {#if fiche.camp}<img class="illustration" src={IMAGES.campNoir} alt="" />{/if}
      {#if fiche.texte && (!ui.etroit || apercu === null)}<p>{fiche.texte}</p>{/if}
      {#if fiche.camp}
        {@const c = fiche.camp}
        {@const raid = publics.raids.find((r) => r.camp === c.id)}
        {#if raid}
          <p class="aide alerte">{remplir(t.raid_texte, { amende: regles.regles.amende_tx })}</p>
        {:else if !vue.etat.camps_denonces.includes(c.id)}
          <!-- Garder le secret, ou le dénoncer à la Capitale contre une prime (D638). -->
          <button
            class="btn ghost"
            disabled={jeu.occupe}
            onclick={() =>
              void agir({ type: 'denoncer_camp', camp: c.id }, remplir(t.camp_denonce, { prime: regles.regles.prime_tx }))}
          >
            {remplir(t.denoncer_camp, { prime: regles.regles.prime_tx })}
          </button>
        {/if}
      {/if}
      {#if fiche.couche === 'metropole' && libreCarte && (!ui.etroit || apercu === null) && versIci !== fiche.id}
        <MarcheVille {vue} ville={fiche.id} />
      {/if}
      {#if fiche.bastion !== undefined && !visite}
        <!-- Un bastion du front (D861, D862) : son état, sa page, et Livrer (deux voies), ou Nettoyer s'il est infecté. -->
        {@const n = fiche.bastion}
        {@const e = etatBastion(vue, n, heure())}
        <p class="aide">
          {#if infecte(e)}{textes.jeu.front.tombe}{:else if e.tombe_le != null}{textes.jeu.front.nettoye}{:else}{textes.jeu.front.etat} {Math.round(e.etat_pct)} % · {textes.jeu.front.ravitaillement} {Math.round(ravitaillement(e, n))} %{/if}
        </p>
        <Lien vers={cheminBastion(n)} classe="btn">{textes.jeu.front.carte}</Lien>
        {#if libreCarte && !guide}
          {#if infecte(e)}
            <button class="btn plein" disabled={jeu.occupe} onclick={() => (nettoyerBastion = n)}>{textes.jeu.front.nettoyer}</button>
          {:else}
            <button class="btn plein" disabled={jeu.occupe} onclick={() => (livrerBastion = n)}>{textes.jeu.front.livrer}</button>
          {/if}
        {/if}
      {/if}
      {#if fiche.id === 'libre' && menee && libreCarte && !guide && !visite && combattants(menee.flotte) > 0}
        <!-- L'embuscade (D691, D52) : aucune cible fixe, la flotte attend en posture d'attaque. -->
        {@const f = menee}
        {#if f.flotte.embuscade && estA(f.flotte, fiche.point) && !f.flotte.trajet}
          <span class="flotte alerte">{te.en_poste}</span>
        {:else}
          <!-- D1432 : éteinte si la flotte ne peut pas y aller ; la raison est dessous. -->
          <button class="btn plein rouge" disabled={jeu.occupe || (!ici && apercu === null)} onclick={() => void embusquer(f.numero, fiche!.point)}>
            {remplir(te.embusquer, { nom: nomFlotte(vue, f.numero) })}
          </button>
        {/if}
        <p class="aide">{te.aide}</p>
      {/if}
      {#if !visite && libreCarte && !guide && soutenable(fiche)}
        <!-- D1122 : soutenir une structure de la planète : sur place, la flotte se bat avec elle. -->
        {@const s = soutenable(fiche)!}
        {#if vue.etat.ligue === 'support' && !infestee(s.cle)}
          <!-- D1813, D1828 : l'appel de la Capitale, et un renfort contre un pillard. -->
          {@render bareme(ts.paie, [...(s.cle.startsWith('bastion:') ? paieHorde() : []), ...paiePillard()])}
        {/if}
        {#each chasseurs as f (f.numero)}
          {#if f.flotte.couverture?.structure && f.flotte.couverture.base === s.cle}
            <span class="flotte ok">{remplir(f.flotte.trajet ? ts.vers : ts.ici, { nom: nomFlotte(vue, f.numero) })}</span>
            {#if infestee(s.cle) && !f.flotte.trajet}
              <button class="btn plein rouge" disabled={jeu.occupe} onclick={() => void desinfecter(f.numero, s.cle, s.nom)}>
                {remplir(ts.desinfecter, { nom: nomFlotte(vue, f.numero) })}
              </button>
            {/if}
          {:else if soutienDemande?.flotte === f.numero && soutienDemande.cle === s.cle}
            {#if infestee(s.cle)}<p class="aide">{ts.aide_infestee}</p>{/if}
            <button
              class="btn plein"
              disabled={jeu.occupe}
              onclick={() => {
                soutienDemande = null;
                void soutenir(f.numero, s.cle, s.nom);
              }}
            >
              {ts.confirmer}
            </button>
            <button class="btn ghost" onclick={() => (soutienDemande = null)}>{ts.annuler}</button>
          {:else}
            {@const duree = durees.get(f.numero)}
            <button class="btn" disabled={jeu.occupe} onclick={() => (soutienDemande = { flotte: f.numero, cle: s.cle })}>
              {remplir(ts.soutenir, { nom: nomFlotte(vue, f.numero) })}{#if duree}{' · '}{duree}{/if}
            </button>
          {/if}
        {:else}
          <p class="aide">{ts.aucune_flotte}</p>
        {/each}
      {/if}
      {#if !visite && libreCarte && !guide && (fiche.infra === 'barrage' || (fiche.infra === 'mine' && fichesInfra[fiche.id]))}
        <Lien vers={cheminInfrastructure(fiche.id)} classe="btn">{fiche.infra === 'barrage' && fiche.abimee ? t.barrage_plaques : tr.fiche_infra}</Lien>
      {/if}
      {#if fiche.station}<AchatStation {vue} station={fiche.station} />{/if}
      {#if fiche.voisin && libreCarte && !guide}
        <!-- Couvrir un voisin (D689, D60) : la flotte armée part défendre sa base. -->
        {@const v = fiche.voisin}
        {#if vue.etat.ligue === 'support'}{@render bareme(ts.paie, paiePillard())}{/if}
        {#each chasseurs as f (f.numero)}
          {#if f.flotte.couverture?.nom === v.nom}
            <span class="flotte ok">{remplir(f.flotte.trajet ? tc.vers : tc.ici, { nom: nomFlotte(vue, f.numero) })}</span>
          {:else}
            {@const duree = durees.get(f.numero)}
            <button class="btn" disabled={jeu.occupe} onclick={() => void couvrir(f.numero, v)}>
              {remplir(tc.couvrir, { nom: nomFlotte(vue, f.numero) })}{#if duree}{' · '}{duree}{/if}
            </button>
          {/if}
        {:else}
          <span class="flotte">{tc.aucune_flotte}</span>
        {/each}
      {/if}
      {#if fiche.appel}
        <!-- D1814 : sur place, avec de quoi l'aider : la dépanner. -->
        {@const a = fiche.appel}
        {#each flottes.filter((f) => estA(f.flotte, a.point) && !f.flotte.trajet && !f.flotte.saut) as f (f.numero)}
          <button class="btn plein" disabled={jeu.occupe || !peutAider(f.flotte.soute, a.besoins)} onclick={() => void depanner(f.numero, a)}>
            {remplir(td.depanner_avec, { nom: nomFlotte(vue, f.numero) })}
          </button>
        {/each}
        <p class="aide">{remplir(td.aide, { points: jeu.catalogue!.metiers.logistic.depannage.points_par_plaque })}</p>
      {/if}
      {#if interception}
        <!-- D1845 : mes missiles courte distance vont à sa rencontre. -->
        <Salve {vue} ligue="support" effet={null} cibles={[{ libelle: tm.tirer, cible: interception.cible, mot: remplir(ti.ordre_intercepter_temps, { temps: rebours(Math.max(0, interception.quand - instant)) }) }]} />
      {/if}
      {#if fiche.menace}
        <!-- Couper la route du pillard (D688). -->
        {@const m = fiche.menace}
        {#each chasseurs as f (f.numero)}
          {#if f.flotte.poursuite?.raid === m.id}
            <span class="flotte alerte">
              {remplir(ti.poursuite, { nom: nomFlotte(vue, f.numero), temps: rebours(Math.max(0, f.flotte.poursuite.rencontre - instant)) })}
            </span>
          {:else if m.structure && f.flotte.couverture?.base === m.structure}
            <span class="flotte ok">{remplir(f.flotte.trajet ? ti.defendre_vers : ti.defendre_ici, { nom: nomFlotte(vue, f.numero) })}</span>
          {:else if m.demi_tour == null || m.charge}
            <!-- D1827 : lui couper la route, ou l'attendre sur place avec la structure qu'il vise. -->
            {@const quand = rencontres.get(f.numero)}
            {@const la = defenses.get(f.numero)}
            <div class="riposte">
              <b>{nomFlotte(vue, f.numero)}</b>
              {#if quand == null && la == null}
                <span>{ti.trop_tard}</span>
              {:else}
                <div>
                  {#if quand != null}
                    <button class="btn plein rouge" disabled={jeu.occupe} onclick={() => void intercepter(f.numero, m)}>
                      {ti.ordre_intercepter}<small>{remplir(ti.ordre_intercepter_temps, { temps: rebours(Math.max(0, quand - instant)) })}</small>
                    </button>
                  {/if}
                  {#if m.structure && la != null}
                    <button class="btn plein" disabled={jeu.occupe} onclick={() => void soutenir(f.numero, m.structure!, nomStructure(m.structure!, planete))}>
                      {ti.ordre_defendre}<small>{la > instant ? remplir(ti.ordre_defendre_temps, { temps: rebours(la - instant) }) : ti.ordre_defendre_la}</small>
                    </button>
                  {/if}
                </div>
              {/if}
            </div>
          {/if}
        {:else}
          <span class="flotte">{ti.aucune_flotte}</span>
        {/each}
        {#if !m.charge && m.demi_tour != null}<p class="aide">{ti.demi_tour_aide}</p>{/if}
      {:else if fiche.pilleurTrain}
        <!-- D957 : couper la route d'un pilleur de train. -->
        {@const p = fiche.pilleurTrain}
        {#each chasseurs as f (f.numero)}
          {#if f.flotte.chasse?.pillage === p.pillage}
            <span class="flotte alerte">{remplir(tp.chasse, { nom: nomFlotte(vue, f.numero), temps: rebours(Math.max(0, f.flotte.chasse.combat.instant - instant)) })}</span>
          {:else}
            <button class="btn plein rouge" disabled={jeu.occupe} onclick={() => void intercepterPilleur(f.numero, p)}>
              {remplir(tp.intercepter, { nom: nomFlotte(vue, f.numero) })}
            </button>
          {/if}
        {:else}
          <span class="flotte">{ti.aucune_flotte}</span>
        {/each}
        <p class="aide">{remplir(tp.aide_interception, { temps: rebours(Math.max(0, p.rencontre - instant)) })}</p>
      {:else if feuSolaire && solaire && menee && libreCarte && !visite && !guide}
        <!-- D827 : éteindre un feu de la Tempête solaire avec l'eau chargée en Métropole. -->
        {@const g = feuSolaire}
        {@const f = menee}
        {@const c = cuves(f.flotte)}
        {@const km = nombre((solaire.eau.rayon_u * jeu.catalogue!.flottes.regles.km_par_u))}
        {@const enVol = vole(f.flotte)}
        {#if c.cuves === 0}
          <span class="flotte">{remplir(t.sans_cuve, { nom: nomFlotte(vue, f.numero) })}</span>
        {:else if c.pleines === 0}
          <span class="flotte">{remplir(t.sans_eau, { nom: nomFlotte(vue, f.numero) })}</span>
        {:else if auBord(g, f.flotte)}
          <button class="btn plein" disabled={jeu.occupe} onclick={() => void agir({ type: 'eteindre', flotte: f.numero, feu: g.id }, t.feu_eteint)}>
            {remplir(enVol ? t.larguer_eau : t.jeter_eau, { nom: nomFlotte(vue, f.numero) })}
          </button>
        {:else}
          {@const [x, y] = bordDuFeu(g, f.flotte)}
          <button class="btn" disabled={jeu.occupe} onclick={() => void agir({ type: 'deplacer', flotte: f.numero, x, y })}>
            {remplir(enVol ? t.survoler_feu : t.aller_feu, { nom: nomFlotte(vue, f.numero) })}
          </button>
        {/if}
        <p class="aide">{remplir(g.id.startsWith('brasier-') ? t.feu_brasier : t.feu_solaire, { km, pleines: c.pleines })}</p>
      {:else if menee && ici}
        {#if !guide}<p class="aide">{remplir(tf.ici, { nom: nomFlotte(vue, menee.numero) })}</p>{/if}
        <Ordres {vue} numero={menee.numero} />
        {#if ruche !== null && !guide}<Attaque {vue} numero={menee.numero} />{/if}
      {:else if menee && apercu}
        <!-- Sur une ruche, « Envoyer » n'est qu'un bouton secondaire (D597). -->
        <!-- D1507 : toujours visible au bas de la fiche, même sous les cours d'une Métropole. -->
        <div class="partir" class:fixe={ruche === null || guide}>
        <button
          class="btn"
          class:plein={ruche === null || guide}
          class:ghost={ruche !== null && !guide}
          class:clignote={fiche.id === vise}
          disabled={jeu.occupe}
          onclick={envoyer}
        >
          {remplir(tf.envoyer, { nom: nomFlotte(vue, menee.numero) })}
        </button>
        </div>
        {#if ruche !== null && !guide}
          {@const reste = repousse(vue, ruche)}
          {#if reste !== null}
            <span class="flotte">{remplir(textes.jeu.combat.detruite_ici, { duree: quandRepousse(reste) })}</span>
          {:else}
            <AttaquerRuche {vue} numero={menee.numero} {ruche} libelle={remplir(textes.jeu.combat.aller_attaquer, { nom: nomFlotte(vue, menee.numero) })} attaquer={() => void allerAttaquer()} fixe />
          {/if}
        {/if}
      {:else if menee && demande}
        {@const refus = refusDepart(menee.flotte)}
        <!-- D965 : le départ impossible se voit : fond rouge (demande de Preda). -->
        <span class="flotte impossible" role="alert">{refus ? refusTextes[refus] : tf.inaccessible}</span>
        {#if remorquable}{@render remorquer()}{/if}
      {:else if menee === null && !visite && !fiche.vol && flottes.length > 0 && (libreCarte || guide)}
        <!-- D1507 : la flotte se choisit ici même, sans chercher la barre du bas (la carte s'ouvre toujours sans flotte, D1462). -->
        <!-- D1521 : une flotte déjà sur place : son geste d'abord, en un clic. -->
        <div class="partir fixe">
          {#each flottesArrivees(vue).filter((a) => estA(vue.etat.flottes[a.numero], fiche!.point)) as a (a.numero)}
            <button class="btn plein" disabled={jeu.occupe} onclick={() => void a.faire()}>{a.libelle} : {nomFlotte(vue, a.numero)}</button>
          {/each}
          <!-- D1831 : sous les ordres de soutien, ce second choix ne fait que déplacer la flotte. -->
          <span class="quelle">{!guide && libreCarte && chasseurs.length > 0 && (fiche.voisin || soutenable(fiche)) ? t.flotte_y_aller : t.flotte_a_choisir}</span>
          <div class="envois">
            {#each flottes as f (f.numero)}
              {@const s = durees.get(f.numero)}
              <button class="btn envoi" onclick={() => choisirFlotte(f.numero)}>{nomFlotte(vue, f.numero)}{#if s}<small>{s}</small>{/if}</button>
            {/each}
          </div>
        </div>
      {/if}
      {#if visite}
        <!-- Visite (D570) : on regarde ; une colonie se raide depuis une escale (D685). -->
        {#if fiche.colonie && libreCarte && !fiche.colonie.abri}
          {@const c = fiche.colonie}
          {@const rr = jeu.catalogue!.flottes.combat.raid}
          {#if vue.grade !== 'major'}
            <span class="flotte">{remplir(tr.pas_major, { points: nombre(rr.points_major) })}</span>
          {:else}
            <!-- D1802 à D1804 : tout droit, par la route discrète du Raider, et la salve de son Lance-missiles. -->
            <RaiderColonie {vue} colonie={c} flottes={raideuses.map((f) => f.numero)} {detecteurs} depuis={escaleDe} duree={dureeVers(c.point as Point)} oncadrer={cadrerRoute} />
            <!-- D1452 : pas quand ma flotte est justement en route vers elle. -->
            {#if raideuses.length === 0 && !enRaid.some((f) => f.flotte.saut?.raid?.nom === c.nom)}
              <span class="flotte">{remplir(tr.aucune_flotte, { de_planete: de(nomPlanete) })}</span>
            {/if}
          {/if}
          {#each enRaid.filter((f) => f.flotte.saut?.raid?.nom === c.nom) as f (f.numero)}
            <!-- Le demi-tour (D693), avec ce qu'en dit le radar de bord (D692). -->
            <DemiTour {vue} numero={f.numero} {instant} />
          {/each}
        {/if}
        <!-- D952 : un train chargé d'une course se pille depuis une escale. -->
        {#if fiche.trainVu && libreCarte && visite}
          {@const tv = fiche.trainVu}
          {@const rr = jeu.catalogue!.flottes.combat.raid}
          {#if vue.grade !== 'major'}
            <span class="flotte">{remplir(tr.pas_major, { points: nombre(rr.points_major) })}</span>
          {:else}
            {#each raideuses as f (f.numero)}
              <button class="btn plein rouge" disabled={jeu.occupe} onclick={() => void pillerTrain(f.numero, tv)}>
                {remplir(tp.piller, { nom: nomFlotte(vue, f.numero) })}
              </button>
            {:else}
              <span class="flotte">{remplir(tr.aucune_flotte, { de_planete: de(nomPlanete) })}</span>
            {/each}
          {/if}
          {#each enPillage.filter((f) => f.flotte.saut?.pillage?.course === tv.course) as f (f.numero)}
            <span class="flotte">{remplir(tp.en_route, { nom: nomFlotte(vue, f.numero), temps: dureeJeuReel(Math.max(0, f.flotte.saut!.pillage!.rencontre - instant)) })}</span>
          {/each}
        {/if}
        <!-- D891, D892 : la page d'un Superviseur, d'une couvée (leurs bâtiments, leurs organes). -->
        {#if fiche.couche === 'superviseur' && !fiche.plateforme}
          <Lien vers={cheminSuperviseur(Number(fiche.id.slice('superviseur'.length)))} classe="btn">{textes.jeu.reseau.ouvrir_sup}</Lien>
        {/if}
        {#if ruche !== null && repousse(vue, ruche) === null}
          <!-- D899 : la horde que cette couvée a lancée, si elle marche encore. -->
          {@const sienne = (vue.etat.hordes ?? []).find((h) => h.ruche === ruche && h.depart <= instant && instant < h.arrivee)}
          {#if sienne}
            <p class="aide">{remplir(th.sienne, { voie: sienne.aerienne ? th.voie_air : th.voie_sol, cible: cibleEnMots(sienne), temps: dureeJeuReel(sienne.arrivee - instant) })}</p>
          {/if}
          <Lien vers={cheminCouvee(ruche)} classe="btn">{textes.jeu.couvee.ouvrir}</Lien>
        {/if}
        <!-- D1821 : son état, son système contre-mesure, et la salve d'un Raider. -->
        {#if libreCarte && cibles[cleStructure(fiche) ?? '']}
          {@const cle = cleStructure(fiche)!}
          <RaiderStructure {vue} {planete} structure={cle} cible={cibles[cle]} />
        {/if}
        <!-- D862, D1821 : un bastion du front ennemi s'attaque depuis une escale. -->
        {#if fiche.bastion !== undefined && libreCarte}
          {#if vue.grade !== 'major'}
            <span class="flotte">{remplir(tr.pas_major, { points: nombre(jeu.catalogue!.flottes.combat.raid.points_major) })}</span>
          {:else}
            {#if raideuses.length > 0}
              {@render attaquer(`bastion:${fiche.bastion}`, fiche.point, (numero, par) => void saboterStructure(numero, `bastion:${fiche.bastion}`, par))}
            {:else}
              <span class="flotte">{remplir(tr.saboter_aucune, { de_planete: de(nomPlanete) })}</span>
            {/if}
          {/if}
        {/if}
        <!-- D1829 : la cible de l'opération de la semaine. -->
        {#if enOperation && fiche.id === lieuDeStructure(enOperation.cible)}
          <Lien vers={CHEMIN_OPERATION} classe="btn">{textes.jeu.operation.fiche}</Lien>
        {/if}
        <!-- D817 : un Superviseur se sabote depuis une escale, comme un raid. -->
        {#if fiche.couche === 'superviseur' && !fiche.plateforme && libreCarte}
          {@const rang = Number(fiche.id.slice('superviseur'.length))}
          {#if vue.grade !== 'major'}
            <span class="flotte">{remplir(tr.pas_major, { points: nombre(jeu.catalogue!.flottes.combat.raid.points_major) })}</span>
          {:else}
            {#if raideuses.length > 0}
              {@render attaquer(`superviseur:${rang}`, fiche.point, (numero, par) => void saboter(numero, rang, par))}
            {:else}
              <span class="flotte">{remplir(tr.saboter_aucune, { de_planete: de(nomPlanete) })}</span>
            {/if}
          {/if}
        {/if}
        <!-- D1157 : les infrastructures de la Capitale (mines, raffinerie, usine, habitations) : leur fiche, et sur une autre
             planète, l'attaque, comme un Superviseur. -->
        {#if fiche.infra === 'mine' || fiche.infra === 'barrage'}
          {#if !libreCarte}
            <Lien vers={cheminInfrastructure(fiche.id)} classe="btn">{tr.fiche_infra}</Lien>
          {:else if vue.grade !== 'major'}
            <span class="flotte">{remplir(tr.pas_major, { points: nombre(jeu.catalogue!.flottes.combat.raid.points_major) })}</span>
          {:else}
            {#if raideuses.length > 0}
              {@render attaquer(`infra:${fiche.id}`, fiche.point, (numero, par) => void saboterStructure(numero, `infra:${fiche.id}`, par))}
            {:else}
              <span class="flotte">{remplir(tr.saboter_aucune, { de_planete: de(nomPlanete) })}</span>
            {/if}
            {#if exotiqueFiche >= 1 && vue.etat.ligue === 'raider'}
              {@render bareme(tr.piller_titre, [
                [tr.piller_stock, `${nombre(exotiqueFiche)} kg`],
                [tr.piller_un, `${nombre(Math.min(exotiqueFiche, butinMine(jeu.catalogue!, 1, fait.points)))} kg`],
              ])}
            {/if}
            {#if fiche.infra === 'barrage'}<p class="aide">{tr.saboter_barrage}</p>{/if}
          {/if}
        {/if}
        <!-- D829 : les Métropoles et la Capitale se sabotent aussi, plus solides. -->
        {#if (fiche.couche === 'metropole' || (fiche.couche === 'capitale' && !fiche.infra)) && libreCarte && structuresSup.length > 0}
          {@const cible = fiche.couche === 'capitale' ? 'capitale' : `metropole:${fiche.id}`}
          {@const etatCible = (cibles[cible]?.etat_pct ?? 0) > 0 ? null : etatStructure(cible)}
          {#if etatCible}<span class="flotte">{etatCible}</span>{/if}
          {#if structuresSup.includes(cible)}
            {#if vue.grade !== 'major'}
              <span class="flotte">{remplir(tr.pas_major, { points: nombre(jeu.catalogue!.flottes.combat.raid.points_major) })}</span>
            {:else}
              {#if raideuses.length > 0}
                {@render attaquer(cible, fiche.point, (numero, par) => void saboterStructure(numero, cible, par))}
              {:else}
                <span class="flotte">{remplir(tr.saboter_aucune, { de_planete: de(nomPlanete) })}</span>
              {/if}
            {/if}
          {/if}
        {/if}
      {:else if guide && !(etape === TUTO.ACHETER_CARBURANT && fiche.id === jeu.catalogue!.metropole.ville[0].id)}
        <!-- Pendant la prise en main, les portes s'ouvrent quand l'IA y envoie le joueur. -->
      {:else if fiche.couche === 'base'}
        <Lien vers={CHEMIN_RESUME} classe="btn">{t.entrer}</Lien>
      {:else if fiche.couche === 'capitale' && libreCarte && !fiche.infra}
        <!-- D626, D628 : la Capitale s'ouvre ; la Chambre de Commerce (les ligues) y est. -->
        <Lien vers={CHEMIN_CAPITALE} classe="btn">{t.entrer}</Lien>
      {:else if fiche.couche === 'metropole'}
        <Lien vers={cheminVille(fiche.id)} classe={fiche.id === vise ? 'btn plein clignote' : 'btn'}>{t.entrer}</Lien>
      {:else if fiche.horde}
        <!-- D899 : une horde en marche : sa couvée, et le bastion qu'elle vise. -->
        <Lien vers={cheminCouvee(fiche.horde.ruche)} classe="btn">{th.voir_couvee}</Lien>
        {#if fiche.horde.bastion != null}
          <Lien vers={cheminBastion(fiche.horde.bastion)} classe="btn">{th.voir_bastion}</Lien>
        {:else if fiche.horde.superviseur != null}
          <Lien vers={cheminSuperviseur(fiche.horde.superviseur)} classe="btn">{th.voir_superviseur}</Lien>
        {:else if fiche.horde.infra != null}
          <Lien vers={cheminInfrastructure(fiche.horde.infra)} classe="btn">{tr.fiche_infra}</Lien>
        {/if}
        {#if libreCarte && !guide && !visite}
          {@const h = fiche.horde}
          {#each chasseurs as f (f.numero)}
            {#if f.flotte.horde === h.id}
              <span class="flotte alerte">{th.interception_en_cours}</span>
            {:else}
              <button class="btn plein rouge" disabled={jeu.occupe} onclick={() => void couperHorde(f.numero, h.id)}>
                {remplir(th.intercepter, { nom: nomFlotte(vue, f.numero) })}
              </button>
            {/if}
          {/each}
        {/if}
      {:else if fiche.menace || fiche.vol}
        <!-- Les boutons d'interception sont plus haut. -->
      {:else if menee === null && flottes.length === 0}
        <span class="flotte">{t.flotte_requise}</span>
      {/if}
    </aside>
  {/if}

  {#if listeCibles && attaquant && !trace.enCours}
    <CiblesRaid {vue} {planete} {lieux} {cibles} infras={fichesInfra} cleDe={(l) => cleStructure(l as Lieu)} secondes={versPoint} onvoir={versCible} onfermer={() => (listeCibles = false)} />
  {/if}
  {#if visite && trace.enCours}
    <div class="visite">
      <span class="mots"><b>{trace.temps}{trace.risque ? ` · ${remplir(trace.risque.entier ? tr.route_vue : tr.route_vue_min, { pct: nombre(trace.risque.chance_pct) })}` : ''}</b>{trace.etapes.length > 0 ? remplir(tr.route_etapes, { n: trace.etapes.length, max: trace.max }) : tr.route_aide}</span>
      {#if trace.etapes.length > 0}<button class="btn sm ghost" onclick={() => (trace.etapes = [])}>{tr.route_effacer}</button>{/if}
      <button class="btn sm plein" onclick={() => (trace.enCours = false)}>{tr.route_ok}</button>
    </div>
  {:else if visite}
    <div class="visite" style:left={aDroite ? `${rangee / 2}px` : null} style:max-width={aDroite ? `${rangee - 24}px` : null}>
      <span class="mots"><b>{remplir(t.visite, { planete: nomPlanete })}</b>{raidables.length > 0 ? remplir(raidables.length > 1 ? tr.cibles_n : tr.cible_1, { n: raidables.length }) : raideuses.length > 0 ? remplir(tr.liste.prete, { nom: nomFlotte(vue, raideuses[0].numero), ville: nomVille(escale(raideuses[0].flotte, vue.maintenant) ?? '') }) : enRaid.length > 0 ? suiviRaid(enRaid[0]) : ''}</span>
      {#if attaquant && !listeCibles}
        <button class="btn sm a-raider" onclick={() => (listeCibles = true)}>{tr.liste.titre}</button>
      {/if}
      <Lien vers={cheminVue('planete', sujet)} classe="btn sm">{t.visite_retour}</Lien>
    </div>
  {/if}

  <!-- D1840 : attaquer une structure de l'État : tout droit, ou par la route que trace le Raider. -->
  {#snippet attaquer(cible: string, arrivee: Point, onpartir: (numero: number, par: ParOu) => void)}
    <RoutesRaider {vue} cible={{ planete, cible }} {arrivee} flottes={raideuses.map((f) => f.numero)} {detecteurs} libelle={tr.saboter} depuis={escaleDe} duree={dureeVers(arrivee)} {onpartir} oncadrer={cadrerRoute} />
  {/snippet}
  <!-- D1833 : ce que paie sa ligue à cet endroit, une ligne par geste. -->
  {#snippet bareme(titre: string, lignes: [string, string][])}
    <section class="bareme">
      <h4>{titre}</h4>
      <dl>
        {#each lignes as [quoi, combien] (quoi)}<div><dt>{quoi}</dt><dd>{combien}</dd></div>{/each}
      </dl>
    </section>
  {/snippet}
  {#snippet remorquer()}
    <button
      class="btn sm"
      disabled={jeu.occupe || vue.etat.tx < prixRemorquage}
      title={vue.etat.tx < prixRemorquage ? refusTextes.tx_insuffisants : undefined}
      onclick={() => void agir({ type: 'remorquer', flotte: menee!.numero }, tf.remorquee)}
    >
      {remplir(textes.jeu.conseils.remorquer, { tx: nombre(prixRemorquage) })}
    </button>
  {/snippet}

  <!-- La barre rapide des flottes (D633) : on choisit une flotte, puis ce qu'elle fait. -->
  <div class="flottes" aria-label={tf.mes_flottes} hidden={visite}>
    {#if flottes.length > 0}
      <!-- D1432 : au téléphone, la consigne sur une ligne au-dessus de la barre. -->
      {#if ui.etroit && deplacement}<p class="consigne">{t.deplacement_aide_tel}</p>{/if}
      <div class="choix">
        {#each flottes as f (f.numero)}
          <button
            class="puce"
            class:menee={f.numero === menee?.numero}
            class:roule={f.flotte.trajet !== null}
            aria-pressed={f.numero === menee?.numero}
            title={f.numero === menee?.numero && !guide ? t.relacher : nomFlotte(vue, f.numero)}
            onclick={() => choisirFlotte(f.numero)}
          >
            <!-- D1432 : le même nom que dans la colonne et sur la carte. -->
            <span class="num">{nomFlotte(vue, f.numero)}</span>
            {#if f.flotte.trajet && f.flotte.trajet.barrage === null}<b>{rebours(f.flotte.trajet.arrivee - instant)}</b>{/if}
          </button>
        {/each}
      </div>
      {#if menee === null}
        <!-- D1572 : une flotte arrivée attend son geste : il est là, en un clic, comme dans « À faire » sur la base. -->
        {@const attendent = guide || visite ? [] : flottesArrivees(vue)}
        {#each attendent as a (a.numero)}
          <div class="ordre">
            <span class="quoi">{a.texte}</span>
            <button class="btn sm plein" disabled={jeu.occupe} onclick={() => void a.faire()}>{a.libelle}</button>
          </div>
        {:else}
          <!-- En jeu libre, un clic sur un lieu suffit (D1572) : la consigne cachait la carte pour rien. -->
          {#if guide}<p class="ordre">{t.choisir_flotte}</p>{/if}
        {/each}
      {:else}
      {@const but = destination(menee.flotte)}
      <div class="ordre">
        <span class="quoi">
          {#if deplacement && !ui.etroit}{masqueTerre !== null ? t.deplacement_aide_terre : t.deplacement_aide}
          {:else if menee.flotte.poursuite && menee.flotte.poursuite.rencontre > instant}
            {remplir(menee.flotte.poursuite.embuscade ? te.proie_court : textes.jeu.interception.statut_court, {
              temps: rebours(menee.flotte.poursuite.rencontre - instant),
            })}
          {:else if menee.flotte.horde != null}
            {th.statut}
          {:else if menee.flotte.embuscade}
            {menee.flotte.trajet ? te.en_route : te.en_poste}
          {:else if menee.flotte.couverture?.structure}
            {remplir(menee.flotte.trajet ? ts.en_route : ts.en_poste, { nom: nomCouvert(menee.flotte.couverture) })}
          {:else if menee.flotte.couverture}
            {remplir(menee.flotte.trajet ? tc.en_route : tc.en_poste, { base: menee.flotte.couverture.nom })}
          {:else}{but ? remplir(tf.en_route, { lieu: nomLieu(vue, but) }) : doseAuNid(vue, menee.flotte) && avisToxine() !== '' ? avisToxine() : remplir(tf.a_larret, { lieu: nomLieu(vue, menee.flotte.position) })}{/if}{#if refusMenee}<b class="refus">{' · '}{refusCourts[refusMenee] ?? refusTextes[refusMenee]}</b>{/if}
        </span>
        {#if !guide}
          <!-- D1459 : arrivée sans que le joueur regarde, la flotte propose quand même son geste ici. -->
          {#if fiche === null}<Ordres {vue} numero={menee.numero} barre />{/if}
          <button class="btn sm" class:plein={deplacement} aria-pressed={deplacement} disabled={jeu.occupe || (refusMenee !== null && !deplacement)} title={refusMenee ? refusTextes[refusMenee] : undefined} onclick={() => {
            deplacement = !deplacement;
            if (deplacement && ui.etroit) {
              ui.lieuCarte = null;
              filtres = allerOuvert = false;
            }
          }}>
            {deplacement ? t.annuler : t.se_deplacer}
          </button>
          {#if !estA(menee.flotte, vue.base) && (but === null || !surPlace(but, vue.base))}
            {#if remorquable}{@render remorquer()}{:else}<button class="btn sm" disabled={jeu.occupe || refusMenee !== null} onclick={rentrer}>{tf.rentrer}</button>{/if}
          {/if}
        {/if}
        {#if menee.flotte.trajet && (!guide || etape === TUTO.ARRETER)}
          <button
            class="btn sm"
            class:clignote={etape === TUTO.ARRETER && pret()}
            disabled={jeu.occupe}
            onclick={() => void agir({ type: 'arreter', flotte: menee!.numero })}
          >
            {tf.arreter}
          </button>
        {/if}
      </div>
      {/if}
    {:else if !guide}
      <p class="ordre">{t.aucune_flotte}</p>
    {/if}
  </div>
</div>

{#if livrerBastion !== null}<LivrerBastion {vue} numero={livrerBastion} fermer={() => (livrerBastion = null)} />{/if}
{#if nettoyerBastion !== null}<NettoyerBastion {vue} numero={nettoyerBastion} fermer={() => (nettoyerBastion = null)} />{/if}

<style>
  .flottes[hidden] {
    display: none;
  }
  .visite {
    position: absolute;
    left: 50%;
    bottom: 16px;
    z-index: 3;
    transform: translateX(-50%);
    display: flex;
    align-items: center;
    gap: 14px;
    /* Sans largeur, left: 50% ne lui laisse que la moitié de la carte. */
    width: max-content;
    max-width: calc(100% - 24px);
    padding: 8px 10px 8px 14px;
    background: rgba(4, 10, 22, 0.86);
    backdrop-filter: blur(12px);
    border: 1px solid rgba(120, 190, 255, 0.2);
    border-left: 2px solid #b998ff;
    font-size: 13px;
    color: #c9dbef;
  }
  .visite .mots {
    flex: 1 1 auto;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .etroit .visite {
    width: calc(100% - 24px);
    flex-wrap: wrap;
  }
  .visite b {
    font: 700 14px var(--titre);
    letter-spacing: 2px;
    color: #e8f3ff;
    text-transform: uppercase;
  }
  .planete {
    position: absolute;
    inset: 0;
    overflow: hidden;
    overflow: clip;
    background: #040c18;
  }
  .partir {
    display: grid;
    gap: 6px;
  }
  .partir.fixe {
    position: sticky;
    bottom: -12px;
    z-index: 1;
    margin: 0 -12px;
    padding: 8px 12px 10px;
    background: rgb(5, 11, 23);
    border-top: 1px solid rgba(120, 190, 255, 0.16);
  }
  .partir .btn {
    min-height: 44px;
  }
  .quelle {
    font: 600 13px var(--titre);
    letter-spacing: 0.04em;
    color: #b9cbe0;
  }
  .envois {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .envois .btn {
    flex: 1;
    min-height: 44px;
  }
  .envoi {
    display: inline-flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 2px;
  }
  .envoi small {
    font: 400 12px var(--mono, monospace);
    letter-spacing: 0;
    text-transform: none;
    color: #b9cbe0;
  }
  /* D1191 : le calque des repères ; il laisse passer les clics vers la carte, sauf sur ce qui se clique. */
  .calque-reperes {
    position: absolute;
    inset: 0;
    pointer-events: none;
    will-change: transform;
  }
  .calque-reperes > :is(.repere, .pillard, .missile, .horde-marche, .vol, .vehicule, .liste-pile, .fleche) {
    pointer-events: auto;
  }
  /* D1191 : les zones de danger coûtaient 5 ms par image, même carte immobile (neige : 140 flocons par zone, pluie : 240
     gouttes), redessinées avec leurs filtres. Pendant qu'on fait glisser la carte, elles s'arrêtent le temps du geste ;
     en K, où une zone fait 35 px et une particule moins d'un pixel, les particules s'arrêtent (la zone reste animée). */
  .calque-reperes.fige :global(.zone *) {
    animation-play-state: paused !important;
  }
  .calque-reperes.loin
    :global(.zone :is([style*='zFlocon'], [style*='zGoutte'], [style*='zFile'], [style*='zFlick'], [style*='zSpark'])) {
    animation-play-state: paused !important;
  }
  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    cursor: grab;
    touch-action: none;
  }
  canvas.glisse {
    cursor: grabbing;
  }
  .compteur {
    position: absolute;
    left: 12px;
    bottom: 64px;
    z-index: 6;
    display: grid;
    gap: 3px;
    padding: 8px 10px;
    font: 12px/1.35 'Share Tech Mono', monospace;
    color: #cfe8ff;
    background: rgba(4, 10, 22, 0.9);
    border: 1px solid rgba(120, 190, 255, 0.25);
    border-radius: 4px;
  }
  .compteur select {
    margin-left: 6px;
    font: inherit;
    color: inherit;
    background: #08142a;
    border: 1px solid rgba(120, 190, 255, 0.3);
  }
  /* D1311 : la toile WebGL du terrain, sous celle des gestes (qui reste transparente en WebGL). */
  canvas.terrain {
    pointer-events: none;
  }
  .detection {
    position: absolute;
    left: 0;
    top: 0;
    border: 1px dashed rgba(95, 224, 160, 0.55);
    border-radius: 50%;
    pointer-events: none;
  }
  .detection.travail {
    border: 1px solid rgba(95, 224, 160, 0.8);
    background: radial-gradient(circle, rgba(95, 224, 160, 0) 55%, rgba(95, 224, 160, 0.14) 100%);
    animation: balayage 2.4s ease-in-out infinite;
  }
  @keyframes balayage {
    50% {
      box-shadow: 0 0 0 3px rgba(95, 224, 160, 0.12);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .detection.travail {
      animation: none;
    }
  }
  /* La destination choisie avec « Se déplacer » (D633). */
  .cible {
    position: absolute;
    left: 0;
    top: 0;
    width: 22px;
    height: 22px;
    border: 2px solid #43d1ff;
    border-radius: 50%;
    box-shadow: 0 0 0 4px rgba(67, 209, 255, 0.18);
    pointer-events: none;
  }
  .cible::before,
  .cible::after {
    content: '';
    position: absolute;
    background: #43d1ff;
  }
  .cible::before {
    left: 50%;
    top: -8px;
    bottom: -8px;
    width: 2px;
    transform: translateX(-50%);
  }
  .cible::after {
    top: 50%;
    left: -8px;
    right: -8px;
    height: 2px;
    transform: translateY(-50%);
  }

  .maree {
    position: absolute;
    left: 50%;
    top: 74px;
    padding: 8px 18px;
    background: rgba(4, 10, 22, 0.88);
    border: 1px solid #43d1ff;
    color: #e8f3ff;
    font: 700 15px var(--titre);
    letter-spacing: 3px;
    text-transform: uppercase;
    transform: translateX(-50%);
    pointer-events: none;
  }
  .maree.haute {
    border-color: #ffb547;
    color: #ffb547;
  }

  .repere {
    touch-action: none;
    position: absolute;
    left: 0;
    top: 0;
    display: grid;
    place-items: center;
    padding: 4px;
    /* D1752 : une ombre douce derrière chaque symbole : il se détache de la neige, du sable et des nuages. */
    background: radial-gradient(closest-side, rgba(2, 8, 18, 0.62) 62%, transparent);
    border: 0;
    cursor: pointer;
  }
  .repere:hover {
    z-index: 2;
    filter: brightness(1.25);
  }
  /* Choisi : le symbole grandit un peu, liseré et halo cyan (D595) ; le liseré d'un danger reste rouge (D707). */
  /* D1452 : une colonie qu'on peut raider maintenant. */
  .repere.raidable::before {
    content: '';
    position: absolute;
    inset: -5px;
    border: 2px solid #ff5263;
    border-radius: 50%;
    pointer-events: none;
  }
  .visite .a-raider {
    border-color: #ff5263;
  }
  /* D1829 : le Superviseur que vise l'opération de la semaine, à la couleur de la planète qui l'attaque. */
  .repere.vise::before,
  .repere.vise::after {
    content: '';
    position: absolute;
    inset: -7px;
    border: 2px solid var(--vise);
    border-radius: 50%;
    pointer-events: none;
  }
  .repere.vise::after {
    animation: vise 2.8s ease-out infinite;
  }
  @keyframes vise {
    from {
      transform: scale(1);
      opacity: 0.9;
    }
    to {
      transform: scale(1.9);
      opacity: 0;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .repere.vise::after {
      animation: none;
    }
  }
  .nom.vise {
    top: calc(100% + 8px);
    border-color: var(--vise);
  }
  .repere.choisi {
    z-index: 3;
  }
  .repere.choisi :global(.signe) {
    transform: scale(1.15);
  }
  .repere.choisi::after {
    content: '';
    position: absolute;
    inset: -1px;
    border: 2px solid #43d1ff;
    border-radius: 50%;
    box-shadow: 0 0 10px rgba(67, 209, 255, 0.55);
    pointer-events: none;
  }
  /* La horde choisie : son liseré reste rouge, un halo cyan l'entoure (D707). */
  .repere.horde.choisi::after {
    inset: -5px;
    border-width: 1.5px;
    box-shadow:
      0 0 12px rgba(67, 209, 255, 0.7),
      inset 0 0 6px rgba(67, 209, 255, 0.35);
  }
  .zones {
    position: absolute;
    inset: 0;
    /* D1191 : les zones posées d'avance autour de l'écran ; la carte (.planete) coupe ce qui dépasse. */
    overflow: visible;
    pointer-events: none;
  }
  /* D1309 : hors de l'écran, une zone de danger ne s'anime plus (elle reprend où elle en était en revenant). */
  .zone.dort :global(*) {
    animation-play-state: paused !important;
  }
  .zone {
    position: absolute;
    left: 0;
    top: 0;
    width: 262px;
    height: 150px;
    margin: -75px 0 0 -131px;
    transform-origin: 131px 75px;
  }
  .anneaux {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    overflow: visible;
    pointer-events: none;
    opacity: 0.95;
  }
  /* D1137 : la grille des coordonnées, comme la maquette v4 (traits clairs, lettres sur un fond sombre). */
  .grille {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }
  .grille line {
    stroke: rgba(220, 235, 255, 0.1);
    stroke-width: 1;
  }
  .grille line.fort {
    stroke: rgba(220, 235, 255, 0.24);
  }
  /* D1752 : de haut, la planète d'abord ; la grille reste lisible sans la quadriller. */
  .grille.loin line.fort {
    stroke: rgba(220, 235, 255, 0.15);
  }
  /* D1199, D1300 : les règles de la maquette Planète : une bande sombre en haut (colonnes) après la colonne des vues
     (46 px), une à droite (lignes). */
  .regle {
    position: absolute;
    z-index: 2;
    overflow: hidden;
    pointer-events: none;
    background: rgba(2, 6, 14, 0.72);
    font-family: var(--mono);
    font-size: 12px;
    line-height: 20px;
    color: rgba(160, 210, 255, 0.5);
  }
  .regle.haut {
    left: 46px;
    right: 0;
    top: 0;
    height: 20px;
  }
  .regle.droite {
    right: 0;
    top: 20px;
    bottom: 0;
    width: 22px;
    text-align: center;
  }
  .regle span {
    position: absolute;
    left: 0;
    top: 0;
    white-space: nowrap;
  }
  .regle.haut span {
    left: -46px;
  }
  .regle.droite span {
    top: -20px;
    width: 22px;
  }
  .regle span.fort {
    color: rgba(160, 210, 255, 0.9);
  }
  .fils {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    overflow: visible;
    pointer-events: none;
  }
  .fils line {
    stroke: rgba(232, 243, 255, 0.55);
    stroke-width: 1;
  }
  .fils circle {
    fill: #e8f3ff;
  }
  /* Trois repères ou plus au même point (D702). */
  .pile .nombre {
    position: absolute;
    right: -4px;
    top: -4px;
    min-width: 17px;
    height: 17px;
    padding: 0 4px;
    border-radius: 9px;
    background: #02060e;
    border: 1px solid #e8f3ff;
    color: #e8f3ff;
    font: 600 11px/15px var(--mono);
    text-align: center;
  }
  .liste-pile {
    position: absolute;
    left: 0;
    top: 0;
    z-index: 4;
    display: flex;
    flex-direction: column;
    min-width: 180px;
    padding: 4px;
    background: rgba(4, 10, 22, 0.96);
    border: 1px solid rgba(120, 190, 255, 0.3);
    box-shadow: 0 6px 18px rgba(0, 0, 0, 0.6);
  }
  .liste-pile button {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 6px 8px;
    background: none;
    border: 0;
    color: #e8f3ff;
    font: 13px var(--texte, inherit);
    text-align: left;
    cursor: pointer;
  }
  .liste-pile button:hover {
    background: rgba(67, 209, 255, 0.12);
  }
  .liste-pile .mini {
    display: grid;
    place-items: center;
    width: 20px;
  }
  .repere.neuf :global(svg) {
    animation: surgir 0.7s ease-out;
  }
  @keyframes surgir {
    from {
      transform: scale(3.4);
      opacity: 0;
    }
  }
  .nom {
    position: absolute;
    top: 100%;
    padding: 1px 7px;
    background: rgba(2, 8, 18, 0.78);
    border: 1px solid rgba(120, 190, 255, 0.2);
    color: #e8f3ff;
    font: 600 12px var(--titre);
    letter-spacing: 1px;
    white-space: nowrap;
    pointer-events: none;
  }

  /* Le nom de ta base : contour noir, sans fond, sous la station (D635). */
  /* D1199 : le nom de ma base, comme « RIVERDALE » dans la maquette Planète. */
  .nom.base {
    top: calc(100% + 6px);
    border-color: rgba(67, 209, 255, 0.35);
    color: #43d1ff;
    text-transform: uppercase;
  }
  /* D896, D1300 : une horde de l'Essaim en marche : la tête de bête de Preda dans son disque (D720), son nom dessous,
     et la zone qu'elle couvre (selon ses unités), un cercle rouge en pointillé qui tourne ; plus pâle dans les airs, plus
     vive quand elle vient sur ta base. Son chemin restant en pointillé. */
  .horde-marche {
    position: absolute;
    left: 0;
    top: 0;
    z-index: 2;
    padding: 0;
    border: 0;
    background: none;
    cursor: pointer;
  }
  .horde-marche .nom-horde {
    position: absolute;
    left: 50%;
    top: calc(100% + 4px);
    transform: translateX(-50%);
    padding: 0 6px;
    background: rgba(2, 8, 18, 0.78);
    color: #ff8a95;
    font: 700 12px/17px Rajdhani, sans-serif;
    letter-spacing: 0.5px;
    text-transform: uppercase;
    white-space: nowrap;
    pointer-events: none;
  }
  .horde-marche.moi .nom-horde {
    animation: alerte-pillard 1.2s ease-in-out infinite;
  }
  .horde-marche.choisi .nom-horde {
    outline: 1px solid #fff;
  }
  .zone-horde {
    position: absolute;
    left: 0;
    top: 0;
    z-index: 1;
    border-radius: 50%;
    background: radial-gradient(circle, rgba(255, 77, 94, 0.2), rgba(255, 77, 94, 0.04) 70%, rgba(255, 77, 94, 0.08));
    pointer-events: none;
  }
  .sans-halo :global(.disque) {
    filter: drop-shadow(0 2px 3px #000);
  }
  .zone-horde::before {
    content: '';
    position: absolute;
    inset: 0;
    border: 1.5px dashed rgba(255, 77, 94, 0.85);
    border-radius: 50%;
    animation: tourne-horde 24s linear infinite;
  }
  .zone-horde.air {
    background: radial-gradient(circle, rgba(255, 140, 150, 0.14), rgba(255, 140, 150, 0.03) 70%);
  }
  .zone-horde.air::before {
    border-color: rgba(255, 160, 170, 0.75);
    border-style: dotted;
  }
  .zone-horde.moi::before {
    border: 2px solid #ff4d5e;
    animation: none;
  }
  @keyframes tourne-horde {
    to {
      transform: rotate(360deg);
    }
  }
  /* D1199 : la portée du radar de ma base et son balayage (un dixième de tour qui s'éteint, un tour en 10 s). */
  .radar-base {
    position: absolute;
    left: 0;
    top: 0;
    border: 1px solid rgba(67, 209, 255, 0.55);
    border-radius: 50%;
    background: rgba(67, 209, 255, 0.05);
    box-shadow: 0 0 0 1px rgba(2, 6, 14, 0.35);
    pointer-events: none;
    overflow: hidden;
  }
  .radar-base::before {
    content: '';
    position: absolute;
    inset: 0;
    border-radius: 50%;
    background: conic-gradient(from 0deg, rgba(67, 209, 255, 0.35) 0deg, rgba(67, 209, 255, 0) 43deg, rgba(67, 209, 255, 0) 360deg);
    animation: balayage-radar 10s linear infinite;
  }
  @keyframes balayage-radar {
    to {
      transform: rotate(360deg);
    }
  }
  /* D1315 (Preda, 19/12 : « l'effet de pulsation sur la base et les flottes peut être supprimé ») : plus d'anneau qui
     s'élargit autour de la base ni de la flotte choisie. */
  /* D1199 : une flotte, une flèche (maquette Planète) avec son halo, son nom et son état à côté ; sa zone radar. */
  .zone-radar {
    position: absolute;
    left: 0;
    top: 0;
    border: 1px solid rgba(67, 209, 255, 0.35);
    border-radius: 50%;
    background: radial-gradient(circle, rgba(67, 209, 255, 0.03) 60%, rgba(67, 209, 255, 0.1) 100%);
    pointer-events: none;
  }
  .zone-radar.menee {
    border-color: rgba(67, 209, 255, 0.6);
  }
  .fleche {
    --ton: #43d1ff;
    position: absolute;
    left: 0;
    top: 0;
    z-index: 1;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: radial-gradient(circle, rgba(67, 209, 255, 0.6), rgba(67, 209, 255, 0) 70%);
    cursor: pointer;
  }
  .fleche.attaque {
    --ton: #ff6b6b;
  }
  .fleche.rentre {
    --ton: #5fe0a0;
  }
  .fleche svg {
    width: 100%;
    height: 100%;
    overflow: visible;
  }
  .fleche path {
    fill: #e8f3ff;
    stroke: var(--ton);
    stroke-width: 1.5;
    stroke-linejoin: round;
  }
  .fleche .etiquette {
    position: absolute;
    left: calc(100% + 4px);
    bottom: calc(100% - 6px);
    padding: 0 6px;
    background: rgba(2, 8, 18, 0.78);
    color: var(--ton);
    font: 600 12px/18px var(--mono);
    text-transform: uppercase;
    white-space: nowrap;
    pointer-events: none;
  }

  .fleche.gauche .etiquette {
    left: auto;
    right: calc(100% + 4px);
  }

  .main {
    position: absolute;
    left: 50%;
    top: 50%;
    display: grid;
    place-items: center;
    width: 74px;
    height: 74px;
    margin: -37px;
    border: 2px solid #ffb547;
    border-radius: 50%;
    background: rgba(4, 10, 22, 0.8);
    color: #ffb547;
    pointer-events: none;
    animation: balader 2.2s ease-in-out infinite alternate;
  }
  @keyframes balader {
    from {
      transform: translateX(-70px);
    }
    to {
      transform: translateX(70px);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .main {
      animation: none;
    }
  }

  .outils {
    position: absolute;
    /* À droite de la colonne des vues, sous la règle des colonnes (D1199, D1300). */
    left: 60px;
    top: 30px;
    z-index: 3;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 6px;
    max-width: calc(100% - 370px);
    pointer-events: none;
  }
  .outils > * {
    pointer-events: auto;
  }
  .barre,
  .legende {
    background: rgba(4, 10, 22, 0.74);
    backdrop-filter: blur(10px);
    border: 1px solid rgba(120, 190, 255, 0.14);
  }
  .barre {
    display: flex;
    align-items: center;
    gap: 2px;
    height: 38px;
    padding: 0 4px;
  }
  .barre button {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    min-width: 30px;
    height: 30px;
    padding: 0 7px;
    background: none;
    border: 0;
    color: #c9dbef;
    font: 12px 'Share Tech Mono', monospace;
    cursor: pointer;
  }
  .barre button:hover,
  .barre button.actif {
    background: rgba(67, 209, 255, 0.18);
    color: #fff;
  }
  .barre button:disabled {
    opacity: 0.35;
    background: none;
    cursor: default;
  }
  .barre .chezmoi {
    color: #43d1ff;
  }
  .barre .filtres {
    font: 600 11px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
  }
  .saison {
    display: inline-flex;
    align-items: baseline;
    gap: 8px;
    padding: 0 10px;
    border-left: 1px solid rgba(120, 190, 255, 0.2);
    color: #e8f3ff;
    font: 600 11px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
    white-space: nowrap;
  }
  .saison.haute {
    color: #6fd0ff;
  }
  /* D1755 : l'or de la couronne ; le lien vient de Lien.svelte. */
  .barre :global(.saison.eclipse) {
    display: inline-flex;
    align-items: center;
    padding: 0 10px;
    border-left: 1px solid rgba(120, 190, 255, 0.2);
    color: #f0d08a;
    font: 600 11px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
    text-decoration: none;
    white-space: nowrap;
  }
  /* Deux alignements à la fois, sur un petit écran : l'éclipse passe à la ligne au lieu de glisser sous le visiophone. */
  @media (min-width: 900px) and (max-width: 1100px) {
    .barre {
      flex-wrap: wrap;
      height: auto;
      min-height: 38px;
      max-width: 800px;
    }
    .barre :global(.saison) {
      min-height: 30px;
      align-items: center;
    }
  }
  .barre :global(.saison.eclipse:hover),
  .barre :global(.saison.eclipse:focus-visible) {
    color: #fff0c8;
  }
  /* D1432 : « Aller à… ». */
  .aller {
    display: grid;
    gap: 4px;
    width: 300px;
    max-width: 100%;
    padding: 8px;
    background: rgba(4, 10, 22, 0.9);
    border: 1px solid rgba(120, 190, 255, 0.2);
    font-size: 13px;
  }
  .saisie {
    display: flex;
    gap: 6px;
  }
  .saisie input {
    flex: 1;
    min-width: 0;
    height: 34px;
    padding: 0 8px;
    background: rgba(2, 8, 18, 0.7);
    border: 1px solid rgba(120, 190, 255, 0.3);
    color: #e8f3ff;
    font: 14px var(--corps);
  }
  .aller p {
    margin: 0;
    color: #8fb0d3;
  }
  .resultat {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 10px;
    min-height: 32px;
    padding: 0 8px;
    background: none;
    border: 0;
    border-top: 1px solid rgba(120, 190, 255, 0.12);
    color: #c9dbef;
    font: 13px var(--corps);
    text-align: left;
    cursor: pointer;
  }
  .resultat:hover {
    background: rgba(67, 209, 255, 0.14);
    color: #fff;
  }
  .resultat span {
    color: #8fb0d3;
    font: 12px var(--mono);
    white-space: nowrap;
  }
  /* D1432 : la durée et le carburant sous la souris, pendant « Se déplacer ». */
  .survol {
    position: absolute;
    left: 0;
    top: 0;
    z-index: 3;
    display: grid;
    padding: 5px 10px;
    background: rgba(4, 10, 22, 0.88);
    border: 1px solid rgba(67, 209, 255, 0.5);
    color: #c9dbef;
    font: 13px var(--corps);
    white-space: nowrap;
    pointer-events: none;
  }
  .survol b {
    color: #e8f3ff;
  }
  .refus {
    color: #ffb547;
  }
  .barre button.ici {
    color: #9fdcff;
    font-size: 13px;
  }
  .ici {
    min-width: 96px;
    padding: 4px 8px;
    color: #9fdcff;
    font: 13px 'Share Tech Mono', monospace;
    white-space: nowrap;
  }
  .ici.encadre {
    outline: 2px solid #ffc414;
    outline-offset: -2px;
  }

  .couches {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .couches button {
    height: 28px;
    padding: 0 10px;
    background: rgba(4, 10, 22, 0.74);
    border: 1px solid rgba(120, 190, 255, 0.14);
    color: #8fb0d3;
    font: 600 11px var(--titre);
    letter-spacing: 1px;
    text-transform: uppercase;
    cursor: pointer;
  }
  .couches button.actif {
    border-color: #43d1ff;
    color: #e8f3ff;
  }

  .legende {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 10px 12px;
    font-size: 13px;
  }
  .legende p {
    margin: 0;
  }
  .ligne {
    display: flex;
    align-items: center;
    gap: 8px;
    color: #c9dbef;
  }
  .ligne.neuf {
    outline: 2px solid #ffc414;
    outline-offset: 3px;
    color: #fff;
  }
  .signe {
    display: grid;
    place-items: center;
    width: 20px;
  }
  .zone {
    width: 18px;
    height: 12px;
    border: 1.5px solid transparent;
  }
  .zone.raider.vu {
    background: repeating-linear-gradient(135deg, rgba(255, 104, 96, 0.8) 0 1px, rgba(58, 2, 16, 0.8) 1px 5px);
  }
  .zone.raider.libre {
    background: rgba(60, 235, 160, 0.3);
    border-color: #62ffb4;
  }
  .zone.support.vu {
    background: rgba(67, 209, 255, 0.2);
    border-color: #76deff;
  }
  .zone.support.libre {
    background: repeating-linear-gradient(135deg, rgba(255, 181, 71, 0.75) 0 1px, rgba(255, 170, 60, 0.12) 1px 5px);
  }
  .fiche.rangee {
    display: none;
  }
  .legende .aide {
    color: #8fb0d3;
    font-size: 12px;
  }

  .fiche {
    position: absolute;
    z-index: 4;
    overflow-y: auto;
    overscroll-behavior: contain;
    padding: 10px 12px 12px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    background: rgba(4, 10, 22, 0.86);
    backdrop-filter: blur(14px);
    border: 1px solid rgba(120, 190, 255, 0.2);
    font-size: 13px;
  }
  /* Bornée en hauteur, la fiche défile au lieu d'écraser ses lignes. */
  .fiche > :global(*) {
    flex-shrink: 0;
  }
  /* D1410 : un bouton au texte long (le nom d'une flotte…) passe à la ligne, il ne sort jamais de la fiche. */
  .fiche :global(.btn) {
    height: auto;
    min-height: 34px;
    padding: 7px 10px;
    line-height: 1.3;
    text-align: center;
    white-space: normal;
    overflow-wrap: anywhere;
  }
  .fiche header {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .fiche strong {
    font: 700 16px var(--titre);
    letter-spacing: 1px;
  }
  .fiche header span {
    margin-left: auto;
    color: #9fdcff;
    font: 600 11px var(--titre);
    letter-spacing: 1px;
    text-transform: uppercase;
  }
  .fiche header button {
    display: grid;
    place-items: center;
    flex: none;
    width: 28px;
    height: 28px;
    background: none;
    border: 1px solid rgba(120, 190, 255, 0.2);
    color: #c9dbef;
    cursor: pointer;
  }
  .fiche p,
  .fiche dl,
  .fiche dd {
    margin: 0;
  }
  /* Le temps qui reste avant qu'un point d'intérêt disparaisse (D611). */
  .fiche dd.alerte {
    color: #ffb547;
  }
  .fiche p {
    color: #c9dbef;
    line-height: 1.5;
  }
  .fiche dl div {
    display: flex;
    justify-content: space-between;
    gap: 10px;
    padding: 4px 0;
    border-bottom: 1px solid rgba(120, 190, 255, 0.1);
  }
  .fiche dt {
    color: #8fb0d3;
  }
  .bareme h4 {
    margin: 0 0 2px;
    font: 700 12px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
    color: #43d1ff;
  }
  .bareme dd {
    white-space: nowrap;
  }
  .flotte {
    padding: 10px;
    border: 1px dashed rgba(120, 190, 255, 0.35);
    color: #8fb0d3;
    font: 700 12px var(--titre);
    letter-spacing: 1.5px;
    text-align: center;
    text-transform: uppercase;
  }
  .flotte.alerte {
    border-color: rgba(255, 122, 122, 0.5);
    color: #ff9a9a;
  }
  .flotte.impossible {
    border: 1px solid #ff6b6b;
    background: rgba(196, 38, 46, 0.88);
    color: #fff;
  }
  .flotte.ok {
    border-color: rgba(95, 224, 160, 0.45);
    color: #5fe0a0;
  }
  /* D1827 : les ordres d'une flotte face à un pillard, côte à côte, chacun avec son temps. */
  .riposte {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .riposte b {
    font: 600 14px var(--corps);
    color: #e8f3ff;
  }
  .riposte > span {
    font-size: 13px;
    color: #ff9a9a;
  }
  .riposte > div {
    display: grid;
    grid-auto-flow: column;
    grid-auto-columns: minmax(0, 1fr);
    gap: 6px;
  }
  .riposte .btn {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    padding: 8px 6px;
    letter-spacing: 1px;
  }
  .riposte small {
    font: 500 12px var(--corps);
    letter-spacing: 0;
    text-transform: none;
    font-variant-numeric: tabular-nums;
  }

  .flottes {
    position: absolute;
    left: 50%;
    bottom: 14px;
    transform: translateX(-50%);
    z-index: 3;
    display: flex;
    align-items: stretch;
    gap: 4px;
    width: max-content;
    max-width: calc(100% - 16px);
  }
  .choix {
    display: flex;
    gap: 2px;
    padding: 3px;
    background: rgba(4, 10, 22, 0.88);
    border: 1px solid rgba(120, 190, 255, 0.2);
  }
  .puce {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 0 10px;
    background: none;
    border: 1px solid transparent;
    color: #8fa9c4;
    font: 700 12px var(--titre);
    letter-spacing: 1.5px;
    text-transform: uppercase;
    white-space: nowrap;
    cursor: pointer;
  }
  .puce:hover {
    color: #e8f3ff;
  }
  .puce.menee {
    border-color: #43d1ff;
    background: rgba(67, 209, 255, 0.12);
    color: #e8f3ff;
  }
  .puce .num {
    color: #43d1ff;
  }
  .puce.roule .num::after {
    content: ' ▸';
  }
  .puce b {
    font: 13px var(--mono);
    letter-spacing: 0;
  }
  .ordre {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 38px;
    padding: 4px 14px;
    background: rgba(4, 10, 22, 0.88);
    border: 1px solid rgba(120, 190, 255, 0.2);
    color: #c9dbef;
    font: 600 13px var(--titre);
    letter-spacing: 1px;
  }
  /* « Attaquer la ruche » (D606), comme sur la page de la flotte. */
  .fiche .rouge {
    background: #c42a3a;
    border-color: #ff5263;
    color: #fff;
  }
  .fiche .btn.rouge:hover:not(:disabled) {
    background: #df3b4d;
  }
  .ordre .quoi {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .repere.horde {
    z-index: 1;
  }
  /* La flotte de la Capitale (D638) : un losange or et rouge qui file vers le camp. */
  .raid {
    position: absolute;
    left: 0;
    top: 0;
    z-index: 1;
    width: 18px;
    height: 18px;
    pointer-events: none;
  }
  .raid::before {
    content: '';
    position: absolute;
    inset: 2px;
    transform: rotate(45deg);
    background: #e8b84a;
    border: 2px solid #c8322d;
    box-shadow: 0 0 6px rgba(232, 184, 74, 0.8);
  }
  /* Un pillard d'une autre planète en route vers une base d'ici (D688). */
  .pillard {
    position: absolute;
    left: 0;
    top: 0;
    z-index: 2;
    width: 22px;
    height: 22px;
    padding: 0;
    border: 0;
    background: none;
    cursor: pointer;
  }
  .pillard::before {
    content: '';
    position: absolute;
    inset: 3px;
    transform: rotate(45deg);
    background: #c8322d;
    border: 2px solid #ffd0c8;
    box-shadow: 0 0 10px rgba(255, 70, 60, 0.9);
    animation: alerte-pillard 1.2s ease-in-out infinite;
  }
  .pillard.choisi::before {
    border-color: #fff;
  }
  @keyframes alerte-pillard {
    50% {
      box-shadow:
        0 0 0 6px rgba(255, 70, 60, 0),
        0 0 16px rgba(255, 70, 60, 1);
    }
  }

  .ver-essaim {
    position: absolute;
    top: 0;
    left: 0;
    z-index: 3;
    pointer-events: none;
    filter: drop-shadow(0 1px 3px rgba(0, 0, 0, 0.7));
  }
  .routes-hordes polyline {
    fill: none;
    stroke: rgba(155, 224, 95, 0.8);
    stroke-width: 2;
    stroke-dasharray: 4 4;
  }
  .routes-hordes polyline.air {
    stroke-dasharray: 1 5;
    stroke-linecap: round;
  }
  .routes-hordes polyline.moi {
    stroke: rgba(255, 95, 180, 0.9);
  }
  .routes-pillards line {
    stroke: rgba(255, 90, 80, 0.85);
    stroke-width: 2;
    stroke-dasharray: 6 5;
  }
  .routes-pillards circle {
    fill: none;
    stroke: #ff5a50;
    stroke-width: 2;
  }
  /* D1844 : les missiles : rouges chez les autres, ambre chez moi. */
  .missile {
    position: absolute;
    left: 0;
    top: 0;
    z-index: 3;
    width: 26px;
    height: 26px;
    padding: 0;
    border: 0;
    background: none;
    cursor: pointer;
  }
  .missile::after {
    content: '';
    position: absolute;
    inset: -9px;
  }
  .missile svg {
    display: block;
    fill: #ffe7e2;
    stroke: #c8322d;
    stroke-width: 1.4;
    stroke-linejoin: round;
    filter: drop-shadow(0 0 5px rgba(255, 90, 70, 0.95));
  }
  .missile.mien svg {
    fill: #fff3d6;
    stroke: #b26a00;
    filter: drop-shadow(0 0 5px rgba(255, 190, 92, 0.95));
  }
  .missile.choisi svg {
    stroke: #fff;
  }
  .routes-missiles .reste {
    stroke-width: 2;
    stroke-dasharray: 7 6;
  }
  .routes-missiles .impact {
    fill: none;
    stroke-width: 1.8;
  }
  @media (prefers-reduced-motion: reduce) {
    .pillard::before {
      animation: none;
    }
  }
  .nom-raid {
    position: absolute;
    left: 50%;
    top: 100%;
    margin-top: 3px;
    transform: translateX(-50%);
    white-space: nowrap;
    color: #ffe3a0;
    font: 700 11px/13px Rajdhani, sans-serif;
    text-shadow:
      1px 0 #000,
      -1px 0 #000,
      0 1px #000,
      0 -1px #000;
  }
  @keyframes plane {
    50% {
      transform: translateY(-3px);
    }
  }
  @keyframes ombre-plane {
    50% {
      transform: translate(18%, 34%) scale(0.8);
      opacity: 0.32;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .corps-vol,
    .ombre-vol {
      animation: none;
    }
  }

  /* D1432 : la barre du téléphone tient dans l'écran, chaque bouton fait 44 px ; la marée passe dessous. */
  .etroit .barre {
    height: 46px;
    gap: 0;
    padding: 0;
  }
  .barre button.rompu {
    color: #6cc4ff;
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }
  .etroit .barre button {
    min-width: 44px;
    height: 44px;
  }
  .etroit .barre.mer {
    height: auto;
    min-height: 28px;
    flex-wrap: wrap;
  }
  .etroit .barre.mer :global(.saison) {
    align-items: center;
    min-height: 28px;
  }
  .etroit .barre.mer :global(.saison.eclipse) {
    min-height: 36px;
    border-left: 0;
    font-size: 12px;
    white-space: normal;
  }
  .etroit .barre.mer .saison:first-child {
    border-left: 0;
  }
  .etroit .saison,
  .etroit .couches button {
    font-size: 12px;
  }
  .etroit .couches button,
  .etroit .resultat {
    min-height: 44px;
  }
  .etroit .saisie input {
    height: 44px;
    font-size: 16px;
  }
  .etroit .saisie .btn {
    min-height: 44px;
  }
  .etroit .fiche header button {
    width: 44px;
    height: 44px;
  }
  .etroit .outils {
    left: 8px;
    top: 8px;
    max-width: calc(100% - 16px);
  }
  .etroit .legende {
    display: grid;
    grid-template-columns: repeat(3, auto);
    gap: 5px 12px;
    padding: 7px 9px;
    font-size: 12px;
  }
  .etroit .legende .lab {
    display: none;
  }
  .etroit .fiche {
    left: 8px;
    right: 8px;
    bottom: 8px;
    width: auto;
    max-height: calc(100% - 70px);
  }
  /* La barre des flottes reste visible sous la fiche. */
  .etroit .fiche :global(.btn),
  .etroit .flottes .btn {
    min-height: 44px;
  }
  .etroit .fiche.haute {
    bottom: 120px;
    max-height: calc(100% - 128px);
  }
  /* D1518 : téléphone couché, la fiche au-dessus de la barre des flottes n'avait plus de place (son bouton passait sous
     l'en-tête) : elle se tient à droite, sur toute la hauteur, et la barre des flottes à sa gauche. */
  :global(.cadre.couche) .etroit .fiche {
    --large: clamp(300px, 52%, 344px);
    left: auto;
    top: 8px;
    bottom: auto;
    width: var(--large);
    box-sizing: border-box;
    max-height: calc(100% - 16px);
  }
  :global(.cadre.couche) .etroit:has(> .fiche) .flottes {
    right: calc(clamp(300px, 52%, 344px) + 16px);
    max-width: none;
    width: auto;
  }
  :global(.cadre.couche) .etroit:has(> .fiche) .ordre {
    flex: 1 1 100%;
    max-width: 100%;
  }
  :global(.cadre.couche) .etroit:has(> .fiche) .ordre .quoi {
    flex-basis: 90px;
  }
  .etroit .ordre .btn {
    padding: 0 9px;
    letter-spacing: 0.5px;
  }
  .consigne {
    flex: 0 0 100%;
    margin: 0;
    padding: 6px 10px;
    background: rgba(4, 10, 22, 0.88);
    border: 1px solid rgba(67, 209, 255, 0.4);
    color: #e8f3ff;
    font-size: 13px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  /* Les flottes sur leur rangée, qui défile ; l'ordre et ses boutons sur la suivante. */
  .etroit .choix {
    flex: 0 1 auto;
    max-width: 100%;
    overflow-x: auto;
    overscroll-behavior-x: contain;
    scrollbar-width: none;
  }
  .etroit .puce {
    flex: none;
    min-width: 44px;
    height: 44px;
    letter-spacing: 0.5px;
  }
  .etroit .flottes {
    flex-wrap: wrap;
    left: 8px;
    right: 8px;
    bottom: 8px;
    transform: none;
  }
  .etroit .ordre {
    gap: 8px;
    padding: 4px 8px;
    font-size: 12px;
    letter-spacing: 0;
  }
  .etroit .ordre {
    flex: 1 0 100%;
    box-sizing: border-box;
    min-width: 0;
    /* D1459 : avec un geste de plus dans la barre, les boutons passent dessous plutôt que d'écraser le texte. */
    flex-wrap: wrap;
  }
  .etroit .ordre .quoi {
    flex: 1 1 130px;
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    line-height: 1.25;
  }
  .planete.vise canvas {
    cursor: crosshair;
  }
  /* D1840 : pendant qu'on trace, un clic sur un repère pose une étape : il n'ouvre pas une autre cible. */
  .planete.trace .repere {
    pointer-events: none;
  }
  .illustration {
    display: block;
    width: 100%;
    max-height: 160px;
    margin: 6px 0;
    object-fit: cover;
    border: 1px solid rgba(240, 180, 41, 0.45);
  }
</style>
