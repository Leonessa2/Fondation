// Le guichet : toutes les demandes de l'interface au serveur passent par ici.
// Le serveur répond par un code d'erreur court ; la phrase affichée vient de textes/fr.json.

import textes from '../textes/fr.json';
import { versionLue } from './version';
import type { Action } from '../types/Action';
import type { OrdresPoses } from '../types/OrdresPoses';
import type { RapportGouvernement } from '../types/RapportGouvernement';
import type { Peuplement } from '../types/Peuplement';
import type { EtatPrologue } from '../types/EtatPrologue';
import type { FicheSortie } from '../types/FicheSortie';
import type { DemandeDepartTournee } from '../types/DemandeDepartTournee';
import type { DemandeEntretien } from '../types/DemandeEntretien';
import type { DemandePlacement } from '../types/DemandePlacement';
import type { OffreEscorte } from '../types/OffreEscorte';
import type { ReponseEntretiens } from '../types/ReponseEntretiens';
import type { ReponsePlacements } from '../types/ReponsePlacements';
import type { DemandeAdmin } from '../types/DemandeAdmin';
import type { PanneauAdmin } from '../types/PanneauAdmin';
import type { Classement } from '../types/Classement';
import type { DemandeConnexion } from '../types/DemandeConnexion';
import type { DemandeEmail } from '../types/DemandeEmail';
import type { DemandeInscription } from '../types/DemandeInscription';
import type { DemandeInteret } from '../types/DemandeInteret';
import type { CibleVue } from '../types/CibleVue';
import type { DemandeTir } from '../types/DemandeTir';
import type { RisqueRoute } from '../types/RisqueRoute';
import type { DemandeAbandonnee } from '../types/DemandeAbandonnee';
import type { DemandeReinstallation } from '../types/DemandeReinstallation';
import type { EmplacementLibre } from '../types/EmplacementLibre';
import type { DemandeButin } from '../types/DemandeButin';
import type { DemandeCadeau } from '../types/DemandeCadeau';
import type { DemandeDepot } from '../types/DemandeDepot';
import type { DemandeRefusDepot } from '../types/DemandeRefusDepot';
import type { DemandeJeton } from '../types/DemandeJeton';
import type { DemandeNouveauMotDePasse } from '../types/DemandeNouveauMotDePasse';
import type { DemandeVitesse } from '../types/DemandeVitesse';
import type { Fait } from '../types/Fait';
import type { CleAlertes } from '../types/CleAlertes';
import type { DemandeAlertes } from '../types/DemandeAlertes';
import type { DemandeSignalement } from '../types/DemandeSignalement';
import type { DossierPublic } from '../types/DossierPublic';
import type { ReglagesCompte } from '../types/ReglagesCompte';
import type { Moi } from '../types/Moi';
import type { ReponseBase } from '../types/ReponseBase';
import type { VueToxine } from '../types/VueToxine';
import type { Voisins } from '../types/Voisins';
import type { Comptoir } from '../types/Comptoir';
import type { DemandeOffre } from '../types/DemandeOffre';
import type { DemandePret } from '../types/DemandePret';
import type { CourbesBourse } from '../types/CourbesBourse';
import type { Prets } from '../types/Prets';
import type { DemandeEnvoi } from '../types/DemandeEnvoi';
import type { DemandeFret } from '../types/DemandeFret';
import type { DemandeColis } from '../types/DemandeColis';
import type { DemandeEmballer } from '../types/DemandeEmballer';
import type { MesColis } from '../types/MesColis';
import type { Courses } from '../types/Courses';
import type { DemandePillage } from '../types/DemandePillage';
import type { TrainsVus } from '../types/TrainsVus';
import type { RegistreEtat } from '../types/RegistreEtat';
import type { ChantierEtat } from '../types/ChantierEtat';
import type { Lignes } from '../types/Lignes';
import type { PilleursVus } from '../types/PilleursVus';
import type { DemandeInterceptionPilleur } from '../types/DemandeInterceptionPilleur';
import type { DemandeCourse } from '../types/DemandeCourse';
import type { DemandeExpedier } from '../types/DemandeExpedier';
import type { DemandeRetrait } from '../types/DemandeRetrait';
import type { Fret } from '../types/Fret';
import type { DemandeAnnonce } from '../types/DemandeAnnonce';
import type { DemandeComptoir } from '../types/DemandeComptoir';
import type { DemandeStation } from '../types/DemandeStation';
import type { DemandeRecyclage } from '../types/DemandeRecyclage';
import type { DemandeVote } from '../types/DemandeVote';
import type { Parlement } from '../types/Parlement';
import type { Decrets } from '../types/Decrets';
import type { EffortGuerre } from '../types/EffortGuerre';
import type { PageEtoiles } from '../types/PageEtoiles';
import type { PageOperation } from '../types/PageOperation';
import type { ClassementsCapitale } from '../types/ClassementsCapitale';
import type { TchatPlanete } from '../types/TchatPlanete';
import type { Chantiers } from '../types/Chantiers';
import type { FrontBastion } from '../types/FrontBastion';
import type { EtatBastion } from '../types/EtatBastion';
import type { GesteBastion } from '../types/GesteBastion';
import type { GesteCouvee } from '../types/GesteCouvee';
import type { GesteStructure } from '../types/GesteStructure';
import type { GestionCouvee } from '../types/GestionCouvee';
import type { GestionStructure } from '../types/GestionStructure';
import type { Production } from '../types/Production';
import type { RecordsEpreuve } from '../types/RecordsEpreuve';
import type { Session } from '../types/Session';
import type { Colonies } from '../types/Colonies';
import type { DemandeRaid } from '../types/DemandeRaid';
import type { DemandeRisque } from '../types/DemandeRisque';
import type { Veille } from '../types/Veille';
import type { DemandeSabotage } from '../types/DemandeSabotage';
import type { Superviseurs } from '../types/Superviseurs';
import type { FicheInfrastructure } from '../types/FicheInfrastructure';
import type { Pillards } from '../types/Pillards';
import type { Menaces } from '../types/Menaces';
import type { DemandeInterception } from '../types/DemandeInterception';
import type { DemandeCouverture } from '../types/DemandeCouverture';
import type { DemandeDepannage } from '../types/DemandeDepannage';
import type { ReponseAppels } from '../types/ReponseAppels';
import type { ReponseDepannage } from '../types/ReponseDepannage';
import type { DemandeSoutien } from '../types/DemandeSoutien';
import type { DemandeSuppression } from '../types/DemandeSuppression';
import type { DemandeDemiTour } from '../types/DemandeDemiTour';
import type { DemandeExode } from '../types/DemandeExode';
import type { GesteModeration } from '../types/GesteModeration';
import type { PageModeration } from '../types/PageModeration';
import type { DemandeTicket } from '../types/DemandeTicket';
import type { Loterie } from '../types/Loterie';

export class ErreurApi extends Error {
  constructor(
    public readonly code: string,
    public readonly statut: number,
  ) {
    super(code);
  }
}

/** La phrase à montrer au joueur pour une erreur. */
export function texteErreur(erreur: unknown): string {
  const phrases: Record<string, string> = textes.erreurs;
  const code = erreur instanceof ErreurApi ? erreur.code : 'inconnue';
  return phrases[code] ?? phrases.inconnue;
}

/** Le signal qu'une demande a été refusée faute de session (écouté par App.svelte). */
export const SESSION_EXPIREE = 'fondation:session-expiree';

/** D2040 : passé ce délai, la demande est abandonnée : une connexion figée ne laisse plus les boutons gris. */
const DELAI_MS = 15_000;

async function appel<T>(methode: 'GET' | 'POST', chemin: string, corps?: unknown, delai = DELAI_MS): Promise<T> {
  let reponse: Response;
  const arret = new AbortController();
  const minuteur = setTimeout(() => arret.abort(), delai);
  try {
    reponse = await fetch(`/api${chemin}`, {
      method: methode,
      credentials: 'same-origin',
      headers: corps === undefined ? undefined : { 'Content-Type': 'application/json' },
      body: corps === undefined ? undefined : JSON.stringify(corps),
      signal: arret.signal,
    });
  } catch {
    clearTimeout(minuteur);
    throw new ErreurApi('reseau', 0);
  }
  versionLue(reponse.headers.get('x-fondation-version'));
  let contenu: unknown = null;
  try {
    contenu = await reponse.json();
  } catch {
    // Réponse sans JSON : une panne du proxy est traitée plus bas, une réponse coupée en route est perdue.
    if (reponse.ok) throw new ErreurApi('reseau', 0);
  } finally {
    clearTimeout(minuteur);
  }
  if (!reponse.ok) {
    const code =
      contenu !== null && typeof contenu === 'object' && 'erreur' in contenu && typeof contenu.erreur === 'string'
        ? contenu.erreur
        : 'inconnue';
    // D1432 : la session a expiré en cours de jeu : l'application montre la connexion, puis revient à la page.
    if (code === 'non_connecte') window.dispatchEvent(new Event(SESSION_EXPIREE));
    throw new ErreurApi(code, reponse.status);
  }
  return contenu as T;
}

export const api = {
  session: () => appel<Session>('GET', '/session'),
  inscription: (demande: DemandeInscription) => appel<Fait>('POST', '/inscription', demande),
  /** D1141 : les planètes du système ouvert et celles qui accueillent encore. */
  peuplement: () => appel<Peuplement>('GET', '/peuplement'),
  /** D1352 : le prologue (fiche de sortie, planète), avant la création de la base. */
  prologue: () => appel<EtatPrologue>('GET', '/prologue'),
  signerFiche: (fiche: FicheSortie) => appel<Fait>('POST', '/prologue', fiche),
  confirmation: (demande: DemandeJeton) => appel<Moi>('POST', '/confirmation', demande),
  renvoiConfirmation: (demande: DemandeEmail) => appel<Fait>('POST', '/confirmation/renvoi', demande),
  connexion: (demande: DemandeConnexion) => appel<Moi>('POST', '/connexion', demande),
  deconnexion: () => appel<Fait>('POST', '/deconnexion'),
  /** D1714 : efface le compte et sa base, sans retour. */
  supprimerCompte: (demande: DemandeSuppression) => appel<Fait>('POST', '/compte/supprimer', demande),
  motDePasseOublie: (demande: DemandeEmail) => appel<Fait>('POST', '/mot-de-passe/oubli', demande),
  nouveauMotDePasse: (demande: DemandeNouveauMotDePasse) => appel<Fait>('POST', '/mot-de-passe/nouveau', demande),

  /** D1436 : les réglages de confort du compte (aucun : pas encore enregistrés). */
  reglages: () => appel<ReglagesCompte | null>('GET', '/reglages'),
  garderReglages: (r: ReglagesCompte) => appel<Fait>('POST', '/reglages', r),
  /** D1444 : les alertes sur l'appareil ; le dossier public d'un colon ; signaler un message du tchat. */
  cleAlertes: () => appel<CleAlertes>('GET', '/alertes/cle'),
  reglerAlertes: (demande: DemandeAlertes) => appel<Fait>('POST', '/alertes', demande),
  colon: (pseudo: string) => appel<DossierPublic>('GET', `/colons/${encodeURIComponent(pseudo)}`),
  signaler: (demande: DemandeSignalement) => appel<Fait>('POST', '/signaler', demande),
  /** La base du joueur (créée à la première visite). */
  base: () => appel<ReponseBase>('GET', '/base'),
  /** Une action sur la base : le serveur décide, puis renvoie le nouvel état. */
  action: (action: Action) => appel<ReponseBase>('POST', '/base/action', action),
  /** Outil de développement : remet la base à l'arrivée (absent en production). */
  recommencer: (miParcours = false) =>
    appel<ReponseBase>('POST', `/base/recommencer${miParcours ? '?mi_parcours=true' : ''}`),
  /** Outil d'essai (D556) : la vitesse du temps de la base (comptes autorisés, jamais en production). */
  vitesse: (demande: DemandeVitesse) => appel<ReponseBase>('POST', '/base/vitesse', demande),
  classement: () => appel<Classement>('GET', '/classement'),
  /** Les autres bases de la planète, à leur emplacement (D583). */
  voisins: () => appel<Voisins>('GET', '/voisins'),
  /** Récupérer un point d'intérêt qu'un autre colon a repéré, devenu public (D631). */
  /** D1545 : les bastions à soulager et le nid à réveiller pour chacun ; puis en réveiller un. */
  toxine: () => appel<VueToxine>('GET', '/toxine'),
  recupererInteret: (demande: DemandeInteret) => appel<ReponseBase>('POST', '/interet/recuperer', demande),
  recupererButin: (demande: DemandeButin) => appel<ReponseBase>('POST', '/butin/recuperer', demande),
  // D1180 : attaquer une colonie abandonnée de sa planète.
  attaquerAbandonnee: (demande: DemandeAbandonnee) => appel<ReponseBase>('POST', '/abandonnee/attaquer', demande),
  // D1188 : la colonie détruite, réinstallée à l'emplacement libre que le colon choisit.
  emplacementsLibres: () => appel<EmplacementLibre[]>('GET', '/abandonnee/emplacements'),
  reinstaller: (demande: DemandeReinstallation) => appel<ReponseBase>('POST', '/abandonnee/reinstaller', demande),
  offrirCadeau: (demande: DemandeCadeau) => appel<ReponseBase>('POST', '/cadeau/offrir', demande),
  // D1747 : laisser une cargaison au Quai d'un autre colon ; refuser ce qu'on a reçu.
  deposer: (demande: DemandeDepot) => appel<ReponseBase>('POST', '/depot/deposer', demande),
  refuserDepot: (demande: DemandeRefusDepot) => appel<ReponseBase>('POST', '/depot/refuser', demande),
  // D1101 : PredaMillion, la loterie de la planète.
  loterie: () => appel<Loterie>('GET', '/loterie'),
  jouerLoterie: (demande: DemandeTicket) => appel<ReponseBase>('POST', '/loterie/ticket', demande),
  // D985 : les prêts des Traders.
  prets: () => appel<Prets>('GET', '/prets'),
  /** D1850 : une compagnie (ou « indice », « monnaie ») sur chaque planète. */
  courbesBourse: (quoi: string, heures: number) =>
    appel<CourbesBourse>('GET', `/bourse/courbes?quoi=${encodeURIComponent(quoi)}&heures=${heures}`),
  offrirPret: (demande: DemandeOffre) => appel<ReponseBase>('POST', '/prets/offrir', demande),
  retirerPret: (demande: DemandePret) => appel<ReponseBase>('POST', '/prets/retirer', demande),
  emprunterPret: (demande: DemandePret) => appel<ReponseBase>('POST', '/prets/emprunter', demande),
  comptoir: () => appel<Comptoir>('GET', '/comptoir'),
  vendreComptoir: (demande: DemandeAnnonce) => appel<ReponseBase>('POST', '/comptoir/vendre', demande),
  acheterComptoir: (demande: DemandeComptoir) => appel<ReponseBase>('POST', '/comptoir/acheter', demande),
  acheterStation: (demande: DemandeStation) => appel<ReponseBase>('POST', '/station/acheter', demande),
  retirerComptoir: (demande: DemandeComptoir) => appel<ReponseBase>('POST', '/comptoir/retirer', demande),
  /** D945 : la bourse de fret et le train de la ligue Logistic. */
  fret: () => appel<Fret>('GET', '/fret'),
  envoyerFret: (demande: DemandeEnvoi) => appel<ReponseBase>('POST', '/fret/envoyer', demande),
  annulerFret: (demande: DemandeFret) => appel<ReponseBase>('POST', '/fret/annuler', demande),
  prendreFret: (demande: DemandeFret) => appel<ReponseBase>('POST', '/fret/prendre', demande),
  retirerFret: (demande: DemandeFret) => appel<ReponseBase>('POST', '/fret/retirer', demande),
  // D949 : les colis.
  colis: () => appel<MesColis>('GET', '/colis'),
  emballerColis: (demande: DemandeEmballer) => appel<ReponseBase>('POST', '/colis/emballer', demande),
  deballerColis: (demande: DemandeColis) => appel<ReponseBase>('POST', '/colis/deballer', demande),
  // D950 : les courses.
  courses: () => appel<Courses>('GET', '/courses'),
  expedierCourse: (demande: DemandeExpedier) => appel<ReponseBase>('POST', '/courses/expedier', demande),
  retraitCourse: (demande: DemandeRetrait) => appel<ReponseBase>('POST', '/courses/retrait', demande),
  annulerCourse: (demande: DemandeCourse) => appel<ReponseBase>('POST', '/courses/annuler', demande),
  prendreCourse: (demande: DemandeCourse) => appel<ReponseBase>('POST', '/courses/prendre', demande),
  retirerCourse: (demande: DemandeCourse) => appel<ReponseBase>('POST', '/courses/retirer', demande),
  parlement: () => appel<Parlement>('GET', '/parlement'),
  decrets: () => appel<Decrets>('GET', '/decrets'),
  effort: () => appel<EffortGuerre>('GET', '/effort'),
  /** D1549 : les épreuves de ligue de la semaine, les étoiles des planètes et des colons. */
  etoilesLigue: () => appel<PageEtoiles>('GET', '/epreuves/ligue'),
  operation: () => appel<PageOperation>('GET', '/operation'),
  classements: (sorte: string, portee: string, saison: boolean) =>
    appel<ClassementsCapitale>('GET', `/classements?sorte=${encodeURIComponent(sorte)}&portee=${encodeURIComponent(portee)}&saison=${saison}`),
  /** D2050 : quitter une planète perdue. */
  exode: (demande: DemandeExode) => appel<ReponseBase>('POST', '/exode', demande),
  /** D2049 : la modération. */
  moderation: () => appel<PageModeration>('GET', '/moderation'),
  moderer: (geste: GesteModeration) => appel<PageModeration>('POST', '/moderation', geste),
  /** D2056 : jouer comme un colon pour le débloquer, puis revenir à soi. */
  depannerCompte: (pseudo: string) => appel<Fait>('POST', '/depannage-compte', { pseudo }),
  quitterDepannage: () => appel<Fait>('POST', '/depannage-compte/quitter', {}),
  /** D1529 : par épreuve de l'Ordre réussie, ses records. */
  recordsEpreuves: () => appel<Record<string, RecordsEpreuve>>('GET', '/epreuves/records'),
  chantiers: () => appel<Chantiers>('GET', '/chantiers'),
  /** Les colons et les convois de chaque bastion du front (D861). */
  front: () => appel<FrontBastion[]>('GET', '/front'),
  /** D1198 : un geste d'un compte admin sur un bastion de sa planète. */
  // D1412 : sur la planète `planete` si elle est donnée (qui mène son Gouvernement), sinon celle de la base.
  gererBastion: (rang: number, geste: GesteBastion, planete?: string) =>
    appel<EtatBastion>('POST', `/etat/bastions/${rang}${planete ? `?planete=${encodeURIComponent(planete)}` : ''}`, geste),
  // D1301 : un geste d'un compte admin sur une structure à Chantier (`superviseur:2`, `metropole:x`, `capitale`, `infra:<id>`).
  // D1302 : un geste d'un compte admin sur une couvée de sa planète.
  gererCouvee: (ruche: number, geste: GesteCouvee) => appel<GestionCouvee>('POST', `/etat/couvees/${ruche}`, geste),
  gererStructure: (id: string, geste: GesteStructure, planete?: string) =>
    appel<{ gestion: GestionStructure; robots: number }>(
      'POST',
      `/etat/structures/${encodeURIComponent(id)}${planete ? `?planete=${encodeURIComponent(planete)}` : ''}`,
      geste,
    ),
  /** Les usines de la Capitale et le partage de leur production (D864). */
  usines: () => appel<Production>('GET', '/capitale/usines'),
  /** D1167 : le Chantier de chaque structure d'État d'une planète (robots, plaques, vitesses). */
  chantiersEtat: (planete: string) => appel<ChantierEtat[]>('GET', `/chantiers-etat/${planete}`),
  /** D1165 (D1164) : le registre de l'État de sa planète, pour /admin et la ligue Logistic. */
  registreEtat: (filtre: { objet?: string; lieu?: string; cause?: string; heures?: number }) =>
    appel<RegistreEtat>(
      'GET',
      `/capitale/registre?${new URLSearchParams(Object.entries(filtre).filter(([, v]) => v !== undefined && v !== '').map(([k, v]) => [k, String(v)])).toString()}`,
    ),
  /** D1405 : le rapport du Gouvernement d'une planète, pour qui le mène (COMPTES_GOUVERNEMENT). */
  rapportGouvernement: (planete: string) => appel<RapportGouvernement>('GET', `/rapports/${planete}?camp=gouvernement`),
  /** D1405 : poser les ordres du Gouvernement (bornés par le serveur, comme ceux du SDK). */
  poserOrdresGouvernement: (
    planete: string,
    o: { priorites: number[]; bulletin: string | null; motif: string; duree_s: number; seuil_reparateurs_pct: number | null; reserve_capitale_h: number | null },
  ) =>
    appel<OrdresPoses>('POST', `/ordres/${planete}`, {
      camp: 'gouvernement',
      // D1406 : ses réglages (absents : ceux des données).
      ordres: {
        priorites: o.priorites,
        bulletin: o.bulletin,
        motif: o.motif,
        seuil_reparateurs_pct: o.seuil_reparateurs_pct ?? undefined,
        reserve_capitale_h: o.reserve_capitale_h ?? undefined,
      },
      duree_s: o.duree_s,
    }),
  /** Le panneau admin des serveurs d'essai (D830). */
  admin: () => appel<PanneauAdmin>('GET', '/admin'),
  commanderAdmin: (demande: DemandeAdmin) => appel<ReponseBase>('POST', '/admin', demande, 30_000),
  /** Le tchat de la planète (D806). */
  tchat: () => appel<TchatPlanete>('GET', '/tchat'),
  parler: (texte: string, ligue = false, a?: string) => appel<TchatPlanete>('POST', '/tchat', { texte, ligue, a }),
  voter: (demande: DemandeVote) => appel<Parlement>('POST', '/parlement/voter', demande),
  cederRecyclage: (demande: DemandeRecyclage) => appel<ReponseBase>('POST', '/recyclage/ceder', demande),
  /** Les colonies d'une autre planète, à raider (D685). */
  colonies: (planete: string) => appel<Colonies>('GET', `/colonies/${encodeURIComponent(planete)}`),
  /** Les pillards recherchés par la planète du joueur (D673, D685). */
  pillards: () => appel<Pillards>('GET', '/pillards'),
  /** Envoyer une flotte en escale raider une colonie de cette planète (D685). */
  raid: (demande: DemandeRaid) => appel<ReponseBase>('POST', '/raid', demande),
  /** D1840 : ce que risque la route qu'un Raider vient de tracer (avec un détecteur de radar). */
  risqueRoute: (demande: DemandeRisque) => appel<RisqueRoute>('POST', '/raid/risque', demande),
  /** D1837, D1838 : ce que voient les radars d'une planète : autour des détecteurs d'un Raider, ou partout pour un Support. */
  veille: (planete: string) => appel<Veille>('GET', `/veille/${planete}`),
  /** D1844, D1845 : une salve part de mon Lance-missiles. */
  tirer: (demande: DemandeTir) => appel<ReponseBase>('POST', '/tirer', demande),
  /** D1821 : ce qu'on voit des structures de l'État d'une autre planète. */
  cibles: (planete: string) => appel<Record<string, CibleVue>>('GET', `/cibles/${planete}`),
  /** D953 : les lignes des Superviseurs de ma planète, et mon abonnement. */
  lignes: () => appel<Lignes>('GET', '/lignes'),
  abonnerLignes: () => appel<ReponseBase>('POST', '/lignes/abonner'),
  /** D1859 : le carnet de l'État d'un Logistic, à jour ; et son train qui part en tournée. */
  carnetTournees: () => appel<ReponseBase>('POST', '/tournees/carnet'),
  /** D1862 : les flottes qui s'offrent pour escorter son train. */
  escortes: () => appel<OffreEscorte[]>('GET', '/escortes'),
  /** D1861 : les contrats d'entretien. */
  placements: () => appel<ReponsePlacements>('GET', '/placements'),
  placer: (demande: DemandePlacement) => appel<ReponseBase>('POST', '/placements/placer', demande),
  reprendrePlacement: () => appel<ReponseBase>('POST', '/placements/reprendre'),
  entretiens: () => appel<ReponseEntretiens>('GET', '/entretiens'),
  signerEntretien: (demande: DemandeEntretien) => appel<ReponseBase>('POST', '/entretiens/signer', demande),
  rompreEntretien: () => appel<ReponseEntretiens>('POST', '/entretiens/rompre'),
  prendreExtermination: (horde: number) => appel<ReponseBase>('POST', '/exterminations/prendre', { horde }),
  partirTournee: (demande: DemandeDepartTournee) => appel<ReponseBase>('POST', '/tournees/partir', demande),
  /** D957 : les pilleurs d'autres planètes en route vers un train de ma planète, et les intercepter. */
  pilleursTrains: () => appel<PilleursVus>('GET', '/pilleurs-trains'),
  intercepterPilleur: (demande: DemandeInterceptionPilleur) => appel<ReponseBase>('POST', '/intercepter-pilleur', demande),
  /** D952 : les trains chargés d'une course sur une autre planète. */
  trains: (planete: string) => appel<TrainsVus>('GET', `/trains/${encodeURIComponent(planete)}`),
  /** D952 : envoyer une flotte en escale piller un train. */
  pillerTrain: (demande: DemandePillage) => appel<ReponseBase>('POST', '/piller-train', demande),
  /** L'état des Superviseurs d'une planète (D817). */
  superviseurs: (planete: string) => appel<Superviseurs>('GET', `/superviseurs/${encodeURIComponent(planete)}`),
  /** D1157 : les infrastructures de la carte (état, effet sur la Capitale, stock). */
  infrastructures: (planete: string) =>
    appel<FicheInfrastructure[]>('GET', `/infrastructures/${encodeURIComponent(planete)}`),
  /** Envoyer une flotte en escale saboter un Superviseur de cette planète (D817). */
  saboter: (demande: DemandeSabotage) => appel<ReponseBase>('POST', '/saboter', demande),
  /** Les pillards en route vers une base de la planète du joueur (D688). */
  menaces: () => appel<Menaces>('GET', '/menaces'),
  /** Une flotte armée part couper la route d'un pillard (D688). */
  /** D1814 : les flottes de la planète qui appellent un Logistic, et en dépanner une. */
  depannages: () => appel<ReponseAppels>('GET', '/depannages'),
  depanner: (demande: DemandeDepannage) => appel<ReponseDepannage>('POST', '/depanner', demande),
  intercepter: (demande: DemandeInterception) => appel<ReponseBase>('POST', '/intercepter', demande),
  couvrir: (demande: DemandeCouverture) => appel<ReponseBase>('POST', '/couvrir', demande),
  soutenir: (demande: DemandeSoutien) => appel<ReponseBase>('POST', '/soutenir', demande),
  // D1127 : désinfecter une structure d'État infestée de sa planète (même demande : la flotte et la structure).
  desinfecter: (demande: DemandeSoutien) => appel<ReponseBase>('POST', '/desinfecter', demande),
  /** Le pillard fait demi-tour sur la route de son raid (D693). */
  demiTour: (demande: DemandeDemiTour) => appel<ReponseBase>('POST', '/demi-tour', demande),
};
