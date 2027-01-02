//! L'état d'une base : tout ce que le serveur garde en mémoire pour un joueur.
//!
//! C'est un seul document (enregistré tel quel en base de données, D516). Le moteur le fait
//! avancer dans le temps ([`crate::temps`]) et lui applique les actions du joueur
//! ([`crate::actions`]). Quantités : kg (ou unités) en `f64`, temps en secondes, TX en entiers.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Materiau;
use crate::donnees::{donnees, Donnees, Point, SOUS_SOL};
use crate::flottes::{Flotte, Vaisseau};
use crate::types::{Combustible, IdBatiment, Ligue, Mode, Outil, Piece};

/// Version du format de l'état (pour le faire évoluer sans casser les bases existantes).
pub const VERSION_ETAT: u32 = 28;

/// D1107 : les roches brutes retirées du jeu (il ne reste que la roche brute du sous-sol).
pub const ROCHES_RETIREES: [&str; 21] = [
    "hematite",
    "chalcopyrite",
    "charbon_brut",
    "uraninite",
    "minerai_aurifere",
    "minerai_platinifere",
    "bauxite",
    "ilmenite",
    "spodumene",
    "monazite",
    "kimberlite",
    "sulfure_polymetallique",
    "quartz_aurifere",
    "pegmatite_complexe",
    "roche_titanifere",
    "roche_uranifere",
    "polymetallique_argentifere",
    "terres_rares_complexe",
    "roche_carbonee",
    "minerai_diamantifere",
    "sulfure_aurifere",
];

/// En dessous de cette quantité (kg ou unités), un stock est considéré comme vide.
pub const EPSILON: f64 = 1e-9;

/// Étapes de la prise en main (D529 à D531). L'IA du joueur le guide ; chaque étape se valide par
/// un geste dans le jeu ([`crate::actions`]).
pub const TUTO_TRANSFERER_IA: u8 = 0;
pub const TUTO_OUVRIR_CENTRALE: u8 = 1;
pub const TUTO_ALLUMER_CENTRALE: u8 = 2;
pub const TUTO_REBRANCHER_COMMANDEMENT: u8 = 3;
pub const TUTO_ACTIVER_QUAI: u8 = 4;
pub const TUTO_OUVRIR_ENTREPOT: u8 = 5;
pub const TUTO_OUVRIR_METROPOLE: u8 = 6;
pub const TUTO_VENDRE_MINERAI: u8 = 7;
pub const TUTO_OUVRIR_RADIO: u8 = 8;
pub const TUTO_FERMER_RADIO: u8 = 9;
pub const TUTO_COMMANDER_REPAIR: u8 = 10;
pub const TUTO_RELANCER_FOREUSE: u8 = 11;
pub const TUTO_VOIR_ROBOTS: u8 = 12;
pub const TUTO_POSER_ROBOTS: u8 = 13;
/// Le stockage de la Foreuse est plein : le vider vers l'Entrepôt (D533).
pub const TUTO_VIDER_FOREUSE: u8 = 14;
pub const TUTO_RETIRER_ROBOTS: u8 = 15;
pub const TUTO_AFFECTER_MAINTENANCE: u8 = 16;
pub const TUTO_REPARER_BASE: u8 = 17;
pub const TUTO_REVENDRE: u8 = 18;
pub const TUTO_RETAPER: u8 = 19;
pub const TUTO_REGLER_CHARGE: u8 = 20;
/// Les annonces de missions, en Métropole : choisir celle que l'IA a repérée (D541).
pub const TUTO_OUVRIR_ANNONCES: u8 = 21;
pub const TUTO_OUVRIR_PLANETE: u8 = 22;
/// L'IA présente la carte ; le joueur finit par cliquer sur le lieu de la mission.
pub const TUTO_DECOUVRIR_CARTE: u8 = 23;
/// Il faut un véhicule pour y aller : le Buggy du Spatioport, puis la première flotte (D544).
pub const TUTO_ACTIVER_SPATIOPORT: u8 = 24;
pub const TUTO_FORMER_FLOTTE: u8 = 25;
/// Remonter le Buggy (D545) : charger ses pièces au Quai, puis les installer.
pub const TUTO_CHARGER_PIECES: u8 = 26;
pub const TUTO_MONTER: u8 = 27;
pub const TUTO_ALLER_MISSION: u8 = 28;
/// Se valide à l'arrivée.
pub const TUTO_EN_ROUTE_MISSION: u8 = 29;
pub const TUTO_RECUPERER: u8 = 30;
pub const TUTO_PARTIR_LIVRER: u8 = 31;
/// Une horde de l'Essaim est sur le chemin : s'arrêter, puis la contourner.
pub const TUTO_ARRETER: u8 = 32;
pub const TUTO_CONTOURNER: u8 = 33;
pub const TUTO_EN_ROUTE_VILLE: u8 = 34;
pub const TUTO_LIVRER: u8 = 35;
pub const TUTO_ACHETER_CARBURANT: u8 = 36;
pub const TUTO_RENTRER: u8 = 37;
/// D1369 : pendant que le Fox rentre, le joueur raffine son minerai. L'étape 39 (remettre les robots à la Foreuse,
/// retirée en D1357) ne se joue plus.
pub const TUTO_RAFFINER: u8 = 38;
pub const TUTO_DECHARGER: u8 = 40;
pub const TUTO_RELANCER_PERIMETRE: u8 = 41;
pub const TUTO_POSER_TOURELLES: u8 = 42;
/// D1369 : la horde attaque ; repoussée, la Capitale accorde le crédit de développement, et le jeu libre commence.
pub const TUTO_CREDIT: u8 = 43;
// 44 à 46 : les anciennes étapes du Recycleur (D552), retirées en D855.
/// Fin de ce qui est écrit : le joueur joue librement avec ce qui est rebranché. Les autres
/// bâtiments attendent la suite du scénario.
pub const TUTO_LIBRE: u8 = 47;
pub const TUTO_FINI: u8 = 100;

fn tuto_fini() -> u8 {
    TUTO_FINI
}

fn teide() -> String {
    "teide".into()
}

fn ville_proche() -> String {
    donnees().ville_proche().id.clone()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EtatBase {
    pub version: u32,
    /// La planète de la base (D684) : Teide, Aliare ou Celean. Ses chiffres : `donnees_de`.
    #[serde(default = "teide")]
    pub planete: String,
    /// Instant (secondes depuis 1970) jusqu'où l'état a été calculé.
    #[ts(type = "number")]
    pub calcule_le: i64,
    #[ts(type = "number")]
    pub tx: i64,
    pub batiments: BTreeMap<IdBatiment, EtatBatiment>,
    pub centrale: EtatCentrale,
    pub commandement: EtatCommandement,
    pub foreuse: EtatForeuse,
    #[serde(default)]
    pub raffinerie: EtatRaffinerie,
    /// Le Recycleur (D552) : automatique ou non.
    #[serde(default)]
    pub recycleur: EtatRecycleur,
    /// Le plan choisi pour la ligne du Fusionneur (D628) : l'équipement de départ (ex. « pompe_1 »).
    #[serde(default)]
    pub plan_fusion: Option<String>,
    pub fonderie: EtatRecette,
    pub faconneuse: EtatRecette,
    /// D1124 : les lignes de la Façonneuse, sauvegardées (une tous les 10 niveaux) ; vide : aucune.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lignes_faconneuse: Vec<Option<crate::faconneuse::LigneSauvee>>,
    /// D1610 : le carnet de plans de la Façonneuse : le dernier montage sauvegardé de chaque pièce, à relancer d'un geste.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub plans_faconneuse: BTreeMap<String, crate::faconneuse::LigneSauvee>,
    /// D1628 : les plans de montage du Constructeur, un par objet.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub plans_montage: BTreeMap<String, crate::montages::PlanMontage>,
    /// D1632 : les programmes des bras de l'Assembleuse, un par recette.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub programmes: BTreeMap<String, crate::programmes::ProgrammeSauve>,
    /// D1636 : les commandes spéciales de la semaine (ligue Worker).
    #[serde(default, skip_serializing_if = "crate::speciales::Speciales::vide")]
    #[ts(as = "Option<crate::speciales::Speciales>", optional)]
    pub speciales: crate::speciales::Speciales,
    /// D1625 : les matériaux mis de côté pour les prochaines améliorations, dans l'ordre où le colon les a demandées.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub preparations: Vec<crate::preparations::Preparation>,
    /// D1627 : les objets sortis du Constructeur et les paliers de fusion atteints, avec l'instant de la première fois.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[ts(type = "Record<string, number>", optional)]
    pub sorties_faites: BTreeMap<String, i64>,
    /// D1616 : les commandes du jour du Worker.
    #[serde(
        default,
        skip_serializing_if = "crate::commandes_jour::CommandesJour::vide"
    )]
    pub commandes_jour: crate::commandes_jour::CommandesJour,
    /// D1183 (Preda, 18/12, Q-K211, Q-K276) : les lignes sauvegardées qui tournent en même temps que la principale
    /// (`faconneuse`), chacune avec sa commande (`faconneuse::cle_commande_ligne`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub faconneuse_paralleles: Vec<EtatRecette>,
    /// Ce que fabrique le Chantier avec sa presse (D572).
    #[serde(default)]
    pub chantier: EtatRecette,
    /// D1149 : ce qu'assemble l'Assembleuse.
    #[serde(default)]
    pub assembleuse: EtatRecette,
    /// D1176 : le Constructeur, atelier des moules.
    #[serde(default)]
    pub constructeur: EtatRecette,
    /// D1433 : la Cuisine (lignes, carnet, livre de recettes) et la fraîcheur des denrées de l'Entrepôt.
    #[serde(default, skip_serializing_if = "crate::cuisine::EtatCuisine::vide")]
    pub cuisine: crate::cuisine::EtatCuisine,
    /// Les modules posés dans les bâtiments (D572) : la presse au Chantier, le bras chargeur au
    /// Recycleur…
    #[serde(default)]
    pub modules: BTreeMap<IdBatiment, Vec<String>>,
    /// D855 : les bâtiments installés depuis l'Entrepôt (ceux qui ont un objet, `FicheBatiment::objet`). Les
    /// préinstallés n'y sont pas : ils sont toujours là.
    #[serde(default)]
    pub installes: Vec<IdBatiment>,
    /// D1146 : les bâtiments de ligue endormis parce que le colon a quitté leur ligue ; ils se réveillent à son retour.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub en_sommeil: Vec<IdBatiment>,
    /// L'Entrepôt : quantité de chaque objet (kg si vrac, sinon unités).
    pub entrepot: BTreeMap<String, f64>,
    /// Le hangar du Spatioport : les vaisseaux actifs, un par emplacement (D536, D537).
    #[serde(default)]
    pub hangar: Vec<Vaisseau>,
    /// Les flottes, par emplacement (D544). Un vaisseau en flotte garde sa place au hangar.
    #[serde(default)]
    pub flottes: Vec<Flotte>,
    /// La horde de l'Essaim repérée sur la carte.
    #[serde(default)]
    pub horde: Option<Point>,
    /// Les ruches détruites (rang sur la carte → instant) : elles repoussent (D603).
    #[serde(default)]
    #[ts(type = "Record<number, number>")]
    pub ruches_detruites: BTreeMap<usize, i64>,
    /// Les derniers combats, de quoi les rejouer (D603).
    #[serde(default)]
    pub combats: Vec<crate::combat::Combat>,
    /// La prochaine vague de l'Essaim contre la base (D607).
    #[serde(default)]
    pub vague: Option<crate::combat::Vague>,
    /// D1525 : les épreuves de montage réussies à la Capitale, par pièce.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[ts(
        type = "Record<string, import(\"./EtatEpreuve\").EtatEpreuve>",
        optional
    )]
    pub epreuves: BTreeMap<String, crate::epreuves::EtatEpreuve>,
    /// D1549 : ce que le colon a fait cette semaine à l'épreuve de sa ligue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub semaine_ligue: Option<crate::epreuves_ligue::SemaineLigue>,
    /// D1549 : ses étoiles de ligue, depuis toujours.
    #[serde(default)]
    pub etoiles_ligue: u32,
    /// D1537 : ses imprévus.
    #[serde(default)]
    pub incidents: crate::incidents::EtatIncidents,
    /// D1588 : la quête de la toxine : le nid visé, la dose versée.
    #[serde(default)]
    pub toxine: crate::toxine::EtatToxine,
    /// D1320 (lot L1) : les hordes jouées contre la base, pas encore rendues à leur couvée par le serveur : (couvée, heure
    /// du combat, unités parties, unités encore debout).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(type = "Array<[number, number, number, number]>", optional)]
    pub survivantes_hordes: Vec<(usize, i64, f64, f64)>,
    /// Les gardes d'Open Security en poste (D647), jusqu'à la fin de leur contrat.
    #[serde(default)]
    pub securite: Option<crate::securite::Gardes>,
    /// Les lois en vigueur sur chaque planète (D649) : le serveur les écrit avant chaque action.
    #[serde(default)]
    pub lois: BTreeMap<String, crate::parlement::Lois>,
    /// Le volume de ses ventes aux compagnies, en TX (D801) : le classement des Traders. Compté depuis
    /// le 07/12/2026.
    #[serde(default)]
    pub ventes_tx: f64,
    /// Les pièces et équipements sortis de ses machines (D802) : le classement des Workers. Compté
    /// depuis le 07/12/2026.
    #[serde(default)]
    pub pieces_fabriquees: f64,
    /// Les heures passées par ses flottes en couverture, en poste chez un voisin (D802) : le classement
    /// des Supports. Compté depuis le 07/12/2026.
    #[serde(default)]
    pub couverture_h: f64,
    /// La victoire de la planète à l'Effort de Guerre (D800) : le serveur l'écrit avant chaque action ;
    /// ses bonus durent jusqu'à sa fin.
    #[serde(default)]
    pub victoire: Option<crate::effort::Victoire>,
    /// Les taxes votées par le Parlement, payées et pas encore versées au Trésor public de leur
    /// planète (D649) : le serveur les verse après chaque action.
    #[serde(default)]
    #[ts(type = "Record<string, number>")]
    pub taxes_tresor: BTreeMap<String, i64>,
    /// D2034 : les primes gagnées que le Trésor n'a pas encore payées, par motif du relevé.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[ts(as = "Option<BTreeMap<String, i32>>", optional)]
    pub primes_dues: BTreeMap<String, i64>,
    /// D2034 : les primes déjà touchées, que le serveur n'a pas encore retirées du Trésor.
    #[serde(default)]
    #[ts(skip)]
    pub primes_versees: i64,
    /// D2034 : ce que le Trésor avait à la dernière lecture : l'interface montre tout de suite une prime qu'il peut payer.
    #[serde(default)]
    #[ts(type = "number")]
    pub tresor_vu: i64,
    /// Ce que le Trésor de la planète peut payer (prime Support, D804) : le serveur l'écrit avant
    /// chaque action et débite le Trésor de ce qui a été versé. Jamais enregistré.
    #[serde(skip)]
    #[ts(skip)]
    pub caisse: crate::tresor::Caisse,
    /// Les structures d'État de la planète hors service (D829 : `metropole:ID`, `capitale`) : le serveur les écrit
    /// avant chaque action. Jamais enregistré.
    #[serde(skip)]
    #[ts(skip)]
    pub structures_hs: std::collections::BTreeSet<String>,
    /// Les barrages endommagés de la planète (D1000) : le serveur les écrit avant chaque action et à chaque lecture de
    /// la base ; les trajets au sol roulent alors sur leur grille de rupture (D299).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ruptures: Vec<crate::marees::Rupture>,
    /// L'avancement des chantiers planétaires de la planète (D651) : le serveur l'écrit avant chaque
    /// action.
    #[serde(default)]
    pub chantiers: BTreeMap<String, crate::chantiers::Avancement>,
    /// Les dons aux chantiers faits pendant l'action (D651) : le serveur les compte après.
    #[serde(default)]
    pub dons_chantiers: Vec<crate::chantiers::Don>,
    /// L'équipage du joueur (D609), par identifiant.
    #[serde(default)]
    pub equipage: BTreeMap<String, crate::equipage::Equipier>,
    /// Le journal du Canal Radio (D610), du plus ancien au plus récent.
    #[serde(default)]
    pub journal: Vec<crate::journal::Message>,
    /// D1768 : le relevé des TX, du plus ancien au plus récent, et le solde au dernier relevé.
    #[serde(default)]
    pub transactions: Vec<crate::transactions::Transaction>,
    #[serde(default)]
    #[ts(type = "number | null")]
    pub solde_releve: Option<i64>,
    /// D917 : les bâtiments dont le stockage a passé 90 % (déjà annoncé au Canal Radio) ; retirés sous 85 %.
    #[serde(default)]
    pub stockages_alertes: Vec<IdBatiment>,
    /// Les points d'intérêt repérés sur la carte (D611), et combien en tout.
    #[serde(default)]
    pub points_interet: Vec<crate::interet::PointInteret>,
    #[serde(default)]
    pub points_interet_vus: u32,
    /// D1870 : combien de camps, de sauvetages et de points de quête sont nés pour ce colon.
    #[serde(default)]
    pub appels_vus: u32,
    /// D1872 : les camps pris de suite sans rien d'utile en plus.
    #[serde(default)]
    pub camps_vides: u32,
    /// D1871 : la quête en cours, et celles qui sont finies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub quete: Option<crate::quetes::EtatQuete>,
    #[serde(default)]
    pub quetes_faites: Vec<String>,
    /// D2053 : la quête de métier de sa ligue, et les ligues dont elle est finie.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub quete_ligue: Option<crate::quetes_ligue::EtatQueteLigue>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<Ligue>>", optional)]
    pub quetes_ligue_faites: Vec<Ligue>,
    /// D2053 : les livraisons de ses trains en tournée.
    #[serde(default)]
    pub livraisons_train: u32,
    /// Les tempêtes dont l'équipage a déjà déterré le trésor (D813), les plus récentes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tresors_vus: Vec<String>,
    /// D1133 : les tempêtes dont un colon de la planète a déjà ramassé le trésor (tenu par le serveur).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tresors_pris: Vec<String>,
    /// Les camps de marché noir découverts, ceux que ce colon a dénoncés, et ceux où les forces de
    /// l'ordre sont déjà passées pour lui (D638).
    #[serde(default)]
    pub camps_connus: Vec<String>,
    #[serde(default)]
    pub camps_denonces: Vec<String>,
    #[serde(default)]
    pub camps_amendes: Vec<String>,
    /// L'horloge des couvées de l'Essaim pour ce colon (D654) : leur âge part de son arrivée.
    #[serde(default)]
    #[ts(type = "number")]
    pub couvees_depuis: i64,
    /// Les couvées de la planète telles que le serveur les tient (D682) : naissance, santé. Vide :
    /// chaque colon a ses propres couvées (hors ligne, tests).
    #[serde(default)]
    pub couvees: BTreeMap<usize, crate::combat::Couvee>,
    /// Les coups portés aux couvées depuis la dernière fois que le serveur les a comptés (D682).
    #[serde(default)]
    pub coups_couvees: Vec<crate::combat::Coup>,
    /// Les bastions du front tels que le serveur les tient (D861), par rang dans la carte. Vide : hors ligne.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub bastions: BTreeMap<usize, crate::front::EtatBastion>,
    /// D896 : les hordes de l'Essaim en marche sur la planète, telles que le serveur les tient. Vide : hors ligne.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hordes: Vec<crate::hordes::Horde>,
    /// D1420 : les hordes que ses flottes ont combattues en route, pas encore reprises par le serveur.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<crate::rencontres::Rencontre>>", optional)]
    pub rencontres: Vec<crate::rencontres::Rencontre>,
    /// D1420 : (horde, flotte) qui se sont déjà battues : une horde n'attaque pas deux fois la même flotte.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(type = "Array<[number, number]>", optional)]
    pub hordes_croisees: Vec<(i64, usize)>,
    /// D2032 : les groupes de l'Essaim qui courent après une de ses flottes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<crate::maraudes::Traque>>", optional)]
    pub traques: Vec<crate::maraudes::Traque>,
    /// D847 : les structures d'État de la planète que l'Essaim a prises (hors service), tenues par le serveur.
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub structures_prises: std::collections::BTreeSet<String>,
    /// D2045 : ce que l'État ne vend pas en ce moment (`Article::secours`), parce qu'un colon en propose au Comptoir ; tenu par le
    /// serveur.
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    #[ts(optional, as = "Option<std::collections::BTreeSet<String>>")]
    pub au_comptoir: std::collections::BTreeSet<String>,
    /// D847 : la planète est perdue (colonisation totale) : plus aucune action.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub perdue: Option<crate::essaims::PlanetePerdue>,
    /// Les livraisons aux bastions que le serveur n'a pas encore comptées (D861).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub livraisons_bastions: Vec<crate::front::LivraisonBastion>,
    /// Le casier (D657) : amendes, saisies, infractions.
    #[serde(default)]
    pub casier: Vec<crate::capitale::Infraction>,
    /// D1139 : les points de réputation (tâches accomplies, moins les prises au casier).
    #[serde(default)]
    #[ts(type = "number")]
    pub reputation: i64,
    /// Les déchets que les ventes de minerai laissent supposer depuis la dernière inspection, et ceux
    /// que le Centre de recyclage a enlevés (factures), en kg (D658).
    #[serde(default)]
    pub dechets_attendus_kg: f64,
    #[serde(default)]
    pub dechets_factures_kg: f64,
    /// Le nombre d'événements à ramasser de chaque période récente, fixé par le serveur pour toute la
    /// planète selon l'activité des colons (D652). Le serveur le remet à jour à chaque lecture.
    #[serde(default)]
    #[ts(type = "Record<string, number>")]
    pub activite: crate::evenements::Activite,
    /// Les feux de la Tempête solaire éteints sur la planète, et quand (D827) : le serveur les écrit à
    /// chaque lecture et avant chaque action, et garde ceux que l'action a éteints.
    #[serde(default)]
    #[ts(type = "Record<string, number>")]
    pub feux_eteints: crate::dangers::Eteints,
    /// Le stock d'exotique étranger de chaque Métropole (D287), par `ville/exotique` : le serveur
    /// l'écrit à chaque lecture et avant chaque action.
    #[serde(default)]
    pub stocks_exotiques: crate::exotique::Stocks,
    /// D994 : ce que la planète a acheté aux mines industrielles ; le serveur l'écrit à chaque lecture et avant
    /// chaque action.
    #[serde(default)]
    pub manques_mines: crate::infrastructures::ManquesMines,
    /// Ce que l'action a acheté aux mines : le serveur l'ajoute aux manques de la planète. Jamais enregistré.
    #[serde(skip)]
    #[ts(skip)]
    pub achats_mines: Vec<crate::infrastructures::AchatMine>,
    /// Ce qui a été livré aux commandes des Métropoles de la semaine (D289), par commande : le serveur
    /// l'écrit à chaque lecture et avant chaque action.
    #[serde(default)]
    pub commandes_livrees: BTreeMap<String, f64>,
    /// D1161 (lot T7) : les besoins du jour de la Capitale de sa planète ; le serveur les écrit à chaque lecture et avant
    /// chaque action.
    #[serde(default)]
    pub besoins_capitale: Vec<crate::decideur_etat::BesoinCapitale>,
    /// D1166 : l'état (en %) des infrastructures de sa planète ; le serveur l'écrit avant chaque action.
    #[serde(default)]
    pub infras_pct: BTreeMap<String, f64>,
    /// D1166 : ses dons de plaques aux infrastructures, que le serveur inscrit après l'action.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dons_infra: Vec<crate::infrastructures::DonInfra>,
    /// D1460 : les rations des garnisons de sa planète (`bastion:3`, `metropole:x`, `capitale`) ; le serveur les écrit.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub vivres: BTreeMap<String, crate::vivres::Vivres>,
    /// D1460 : ses livraisons de rations, que le serveur porte aux garnisons après l'action.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(skip)]
    pub dons_rations: Vec<crate::vivres::DonRations>,
    /// D1820 : les contre-mesures des structures d'État de sa planète, par structure (`bastion:3`, `superviseur:1`,
    /// `metropole:x`, `capitale`, `infra:barrage_1`) ; le serveur les écrit. Absente : elle ne peut pas en avoir, ou elle
    /// est tombée.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub contremesures_etat: BTreeMap<String, crate::contremesures_etat::MagasinEtat>,
    /// D1820 : celles que le colon vient d'y poser, que le serveur y porte après l'action.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(skip)]
    pub dons_contremesures: Vec<crate::contremesures_etat::DonContremesures>,
    /// D1427 : les plaques données ou posées sur les structures d'État et leur civisme, que le serveur doit inscrire.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(skip)]
    pub plaques_civisme: Vec<(f64, i64)>,
    /// D1170 : l'état (en %) des structures d'État de sa planète (`bastion:3`, `superviseur:2`, `infra:<id>`…) ; le
    /// serveur l'écrit avant une action de réparation.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub chantiers_pct: BTreeMap<String, f64>,
    /// D1170 : ses flottes mises au Chantier d'une structure, ou rappelées, que le serveur traite après l'action.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub engagements_chantier: Vec<crate::reparateurs_etat::Engagement>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rappels_chantier: Vec<usize>,
    /// Les commandes déjà annoncées remplies à 80 % au Canal Radio (D289).
    #[serde(default)]
    pub commandes_annoncees: Vec<String>,
    /// Ce que l'action a livré aux commandes : le serveur l'ajoute à leur total. Jamais enregistré.
    #[serde(skip)]
    #[ts(skip)]
    pub livraisons: Vec<crate::commandes_metropoles::Livraison>,
    /// Ce que l'action a vendu d'exotique étranger aux Métropoles : le serveur l'ajoute à leur stock.
    /// Jamais enregistré.
    #[serde(skip)]
    #[ts(skip)]
    pub ventes_exotiques: Vec<crate::exotique::VenteExotique>,
    /// D1136 : les « premières » que l'action vient de faire (`chassis:buggy`…) : le serveur décerne Prem's au premier
    /// colon de la planète. Jamais enregistré.
    #[serde(skip)]
    #[ts(skip)]
    pub premieres: Vec<String>,
    /// Les raids de la Capitale déjà annoncés à demi-mot au Canal Radio (D656).
    #[serde(default)]
    pub camps_mobilises: Vec<String>,
    /// Les nids de l'Essaim éclos déjà pris en compte (D639).
    #[serde(default)]
    pub nids_eclos: Vec<String>,
    /// D1436 : ses faits d'armes depuis le début (aucun : une base d'avant, repris à sa mise à jour).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub faits_armes: Option<crate::faits::FaitsArmes>,
    /// D1749 : l'instant de sa dernière défaite (badge Tête baissée).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub derniere_defaite: Option<i64>,
    /// Les hauts faits obtenus (D641).
    #[serde(default)]
    pub hauts_faits: Vec<crate::capitale::HautFait>,
    /// Les cadeaux reçus d'autres colons, au Tiki Bar (D642).
    #[serde(default)]
    pub cadeaux: Vec<crate::tiki::CadeauRecu>,
    /// D1747 : ce que des alliés ont déposé au Quai et qui attend sa réponse ; ne compte pas dans l'Entrepôt.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub depots: Vec<crate::depots::Depot>,
    /// D990 : tous les cadeaux reçus depuis toujours (la liste n'en garde que 50), pour le haut fait Général.
    #[serde(default)]
    pub cadeaux_total: u32,
    /// Le combustible du plein automatique de LePlein (D644) ; aucun = pas de plein.
    #[serde(default)]
    pub plein: Option<String>,
    /// Les tourelles posées au Périmètre : leurs objets (D841 ; des générations avant).
    #[serde(default)]
    pub tourelles: Vec<String>,
    /// D1548 : la ligne du Périmètre où le joueur a mis chacune (`perimetre::rangs`), et le module de tir de chaque ligne.
    #[serde(default)]
    pub lignes_tourelles: Vec<usize>,
    #[serde(default)]
    pub modules_tir: BTreeMap<usize, String>,
    /// Le bouclier dôme du Périmètre est allumé (D627).
    #[serde(default)]
    pub bouclier: bool,
    /// D974 : les générateurs de bouclier posés dans le Dôme, et les PV du bouclier en ce moment.
    #[serde(default)]
    pub dome: Vec<String>,
    /// D1189 : le radar posé dans le Périmètre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub radar_perimetre: Option<String>,
    #[serde(default)]
    pub bouclier_pv: f64,
    /// D1817 : les missiles contre-mesure chargés dans le système du Périmètre (objet → nombre), et s'il est désarmé.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[ts(as = "Option<BTreeMap<String, f64>>", optional)]
    pub contremesures: BTreeMap<String, f64>,
    #[serde(default)]
    pub contremesures_coupees: bool,
    /// D2061 : les tranchées de la colonie : ce qui est creusé, ce qui se creuse, les pièges, les bunkers.
    #[serde(default)]
    pub tranchees: crate::tranchees::chantier::Tranchees,
    /// D1822, D1823 : ce que le Raider ou le Support a déjà fait dans la journée ; ses gains se comptent dessus.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub journee_metier: Option<crate::metiers::JourneeMetier>,
    /// D1830 : ce que ses éclaireurs ont vu des colonies d'autres planètes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<crate::reconnaissances::Reconnaissance>>", optional)]
    pub reconnaissances: Vec<crate::reconnaissances::Reconnaissance>,
    /// D1812 : les plateformes de surveillance du Support.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<crate::metiers::Plateforme>>", optional)]
    pub plateformes: Vec<crate::metiers::Plateforme>,
    /// Étape de la prise en main (`TUTO_*`). Les bases d'avant le scénario sont « finies ».
    #[serde(default = "tuto_fini")]
    pub tutoriel: u8,
    /// D876 : le programme d'aide aux nouveaux colons de la Capitale (électricité et eau offertes, D875). Absent :
    /// le colon y est encore ; sinon l'instant où il en sort (préavis compris), pour toujours.
    #[serde(default)]
    #[ts(optional, type = "number")]
    pub sortie_aide: Option<i64>,
    /// Ventes parties par cargo : payées à l'arrivée du vaisseau (D529). Les achats aussi
    /// arrivent par cargo (D553).
    #[serde(default)]
    pub commandes: Vec<Commande>,
    /// Contrats en cours avec les acheteurs (D554) : compagnie → fin (secondes).
    #[serde(default)]
    #[ts(type = "Record<string, number>")]
    pub contrats: BTreeMap<String, i64>,
    /// Les comptes des abonnements aux réseaux (D860) : l'avance payée, la consommation depuis la facture.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub reseaux: BTreeMap<String, crate::reseaux::CompteReseau>,
    /// D864 : la part de sa demande que la Capitale fournit aux abonnés de chaque réseau (sous 1 : délestage),
    /// donnée par le serveur. Absente : tout.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[ts(optional, type = "Record<string, number>")]
    pub parts_reseaux: BTreeMap<String, f64>,
    /// La Métropole favorite : celle qui s'ouvre d'un clic (D539).
    #[serde(default = "ville_proche")]
    pub metropole: String,
    /// L'emplacement de la base sur la carte (D292) : un lieu de `carte.emplacements`, donné par le
    /// serveur à la création. 0 : l'emplacement d'essai commun (`carte.base`, Q-K15).
    #[serde(default)]
    pub emplacement: u32,
    /// D1180 : la dernière action du colon (heure du jeu), écrite par le serveur ; 0 : inconnue (jamais abandonnée).
    #[serde(default)]
    #[ts(type = "number")]
    pub vu_le: i64,
    /// D1180 : abandonnée et tombée à 0 %, la colonie a été détruite et retirée de la planète à cette heure ; le colon la
    /// réinstalle à son retour.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub detruite_le: Option<i64>,
    /// Partie sans combat : sa place est allée à un nouveau colon, rien n'a été pillé.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<bool>", optional)]
    pub place_cedee: bool,
    /// D2052 : ses dernières vacances, en cours ou finies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub vacances: Option<crate::vacances::Vacances>,
    /// La ligue du joueur (D584) ; aucune au départ (D171).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub ligue: Option<Ligue>,
    /// D988 : les recherches finies, et celle en cours.
    #[serde(default)]
    pub recherches: std::collections::BTreeSet<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub recherche: Option<crate::recherches::RechercheEnCours>,
    /// D1651 : l'étage qui se creuse sous la colonie, et son mécha.
    #[serde(
        default,
        skip_serializing_if = "crate::excavation::EtatExcavation::vide"
    )]
    #[ts(as = "Option<crate::excavation::EtatExcavation>", optional)]
    pub excavation: crate::excavation::EtatExcavation,
    /// D987 : les TX des autres planètes et les Px que tient le colon (ses TX à lui sont dans `tx`).
    #[serde(default)]
    #[ts(type = "Record<string, number>")]
    pub devises: BTreeMap<String, i64>,
    /// D986 : les locations en cours (ROBX de Sellr, tourelles d'Open Security, équipe d'Agency).
    #[serde(default)]
    pub locations: Vec<crate::locations::Location>,
    /// D985 : les prêts en cours (Floresance, Traders).
    #[serde(default)]
    pub prets: Vec<crate::prets::Pret>,
    /// D985 : le prêt de départ a été pris.
    #[serde(default)]
    pub pret_depart: bool,
    /// D985 : les remboursements dus aux Traders, que le serveur leur verse.
    #[serde(default)]
    pub versements_traders: Vec<crate::prets::Versement>,
    /// D983 : les actions achetées à la Bourse (« planète:compagnie »).
    #[serde(default)]
    pub portefeuille: BTreeMap<String, crate::bourse::Position>,
    /// D996 : les derniers gestes à la Bourse (ordres, prêts, remboursements, changes), le plus récent à la fin.
    #[serde(default)]
    pub historique_bourse: Vec<crate::bourse::GesteBourse>,
    /// D1850 : ses actions en route vers une autre planète, ses dividendes gagnés mais pas encore versés (par planète), ce
    /// que ses ordres pèsent encore sur ses cours, et (D1851) ses ordres en attente.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub passages_bourse: Vec<crate::bourse::Passage>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub dividendes: BTreeMap<String, f64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub poids_bourse: BTreeMap<String, crate::bourse::Poids>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ordres_bourse: Vec<crate::bourse::OrdreBourse>,
    /// D1850 : le marché commun des actions et des monnaies ; le serveur l'écrit à chaque lecture et avant chaque action.
    #[serde(default)]
    pub marche: crate::cotations::MarcheVu,
    /// Le poids de ses ordres, que le serveur ajoute au marché après l'action. Jamais enregistré.
    #[serde(skip)]
    #[ts(skip)]
    pub mouvements_bourse: Vec<(String, f64)>,
    /// Depuis quand (secondes) : on ne change qu'une fois tous les 7 jours.
    #[serde(default)]
    #[ts(type = "number")]
    pub ligue_depuis: i64,
    /// Les ligues dont le joueur a déjà reçu les cadeaux d'adhésion (une fois par compte).
    #[serde(default)]
    pub cadeaux_ligue: Vec<Ligue>,
    /// D945 : le train en service (ligue Logistic).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub train: Option<crate::fret::Train>,
    /// D1859 : les demandes de fret de l'État qui l'attendent à sa Gare, et la tournée en cours de son train.
    #[serde(default)]
    pub carnet_fret: crate::tournees::CarnetFret,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub tournee: Option<crate::tournees::Tournee>,
    /// D1862 : les trains que ses flottes escortent.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<crate::escortes::MissionEscorte>>", optional)]
    pub escortes: Vec<crate::escortes::MissionEscorte>,
    /// D1861 : ce Logistic prend des clients pour l'entretien de leurs flottes.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub entretien_ouvert: bool,
    /// D1865 : ce Trader prend l'argent des colons.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub placements_ouverts: bool,
    /// D1865 : tout ce que sa Bourse lui a rendu, moins tout ce qu'il y a mis (TX de sa planète).
    #[serde(default)]
    #[ts(skip)]
    pub flux_bourse: f64,
    /// D1860 : les convois de l'État déjà dépannés, par période.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(type = "Array<number>")]
    pub pannes_faites: Vec<i64>,
    /// D953 : l'abonnement aux lignes des Superviseurs court jusqu'à cet instant (plus de péage).
    #[serde(default)]
    #[ts(type = "number")]
    pub abonnement_lignes: i64,
    /// D959 : les colis que ses flottes ont déposés en gare (ou perdus en route), pour le serveur ; les derniers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub colis_deposes: Vec<crate::fret::ColisDepose>,
    /// La mission marquée sur la carte (D541).
    #[serde(default)]
    pub mission: Option<String>,
    /// Les missions déjà accomplies (D544).
    #[serde(default)]
    pub missions_faites: Vec<String>,
    /// D1362 : les buts du carnet de colonie atteints, dont l'aide de la Capitale est versée.
    #[serde(default)]
    pub carnet: Vec<String>,
    /// D1365 : les choix du joueur pendant la prise en main (choix → option).
    #[serde(default)]
    pub choix: BTreeMap<String, String>,
    /// D1362, D1588 : l'Essaim connaît la base : ses hordes peuvent venir (la prise en main finie).
    #[serde(default)]
    pub premiere_horde: bool,
    /// D1368, D1588 : depuis quand : les hordes partent plus petites et montent.
    #[serde(default)]
    #[ts(type = "number | null")]
    pub premiere_horde_le: Option<i64>,
    /// D2044 : ce colon a attaqué une autre planète : l'abri des débuts est fini pour lui.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub a_attaque: bool,
    /// D1364 : les trouvailles ramassées sur la carte, et celles des débuts déjà posées autour de la base.
    #[serde(default)]
    pub trouvailles: u32,
    #[serde(default)]
    pub premieres_trouvailles: bool,
    /// Dégâts généraux de la base, en % (D531) : végétation, corrosion, passage de l'Essaim.
    /// Repair et l'équipe de maintenance les réparent ; à part de l'état de chaque bâtiment.
    #[serde(default)]
    pub degats_pct: f64,
}

/// Une vente en route : la compagnie envoie un cargo, qui paie en arrivant. Ou un achat (D553) : payé
/// à la commande, la marchandise arrive avec le cargo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Commande {
    pub compagnie: String,
    pub objet: String,
    pub quantite: f64,
    /// Prix de vente brut, puis ce qui en est retenu : la course et la taxe de l'Imperium.
    #[ts(type = "number")]
    pub brut_tx: i64,
    #[ts(type = "number")]
    pub course_tx: i64,
    #[ts(type = "number")]
    pub taxe_tx: i64,
    #[ts(type = "number")]
    pub net_tx: i64,
    /// Ce que le pilote a raboté à l'arrivée (qualité, cours) : première vente de la prise en main.
    #[serde(default)]
    #[ts(type = "number")]
    pub decote_tx: i64,
    /// Vrai pendant la prise en main : le vaisseau arrive quand le scénario le dit, pas à l'heure.
    #[serde(default)]
    pub scripte: bool,
    #[ts(type = "number")]
    pub depart: i64,
    #[ts(type = "number")]
    pub arrivee: i64,
    /// Vrai pour un achat (D553) : à l'arrivée, la marchandise est rangée à la base.
    #[serde(default)]
    pub achat: bool,
    /// Tous les articles du cargo quand il en porte plusieurs : un lot de vente (D571) ou un
    /// panier (D574). Vide pour un seul article ; `objet` et `quantite` disent alors le premier.
    #[serde(default)]
    pub lignes: Vec<Materiau>,
    /// D1307 : la livraison du plein automatique de LePlein : elle seule remplit la Centrale à l'arrivée.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<bool>", optional)]
    pub plein: bool,
}

impl Commande {
    /// Les articles que porte le cargo, un ou plusieurs.
    pub fn articles(&self) -> Vec<(&str, f64)> {
        if self.lignes.is_empty() {
            vec![(self.objet.as_str(), self.quantite)]
        } else {
            self.lignes
                .iter()
                .map(|l| (l.objet.as_str(), l.quantite))
                .collect()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EtatBatiment {
    pub niveau: u32,
    /// Usure durable, de 0 à 100 % ; ne remonte qu'à la réparation.
    pub integrite: f64,
    /// Fin de la recharge en cours (0 = aucune).
    #[ts(type = "number")]
    pub fin_recharge: i64,
    /// Pris par l'Essaim (D694) : à 0 %, il ne fonctionne plus jusqu'à ce qu'on le reprenne.
    #[serde(default)]
    pub corrompu: bool,
}

/// Une ligne de la Centrale en trois étages : pompes → chaudières → turbines (D578). Chaque étage a
/// ses emplacements (voir `FichierCentrale::emplacements_etage`) ; chacun porte une génération
/// (0 = d'origine, 1 à 5 = Gen I à V) ou reste vide.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Ligne {
    pub pompes: Vec<Option<u8>>,
    pub chaudieres: Vec<Option<u8>>,
    pub turbines: Vec<Option<u8>>,
    /// Ordre des combustibles propre à cette ligne ; aucun = les réglages généraux (D537).
    #[serde(default)]
    pub priorites: Option<Vec<Combustible>>,
    /// Fin de l'installation en cours (0 = aucune) : pas d'autre changement avant.
    #[serde(default)]
    #[ts(type = "number")]
    pub fin_installation: i64,
    /// D906 (Preda : « le réglage de combien je veux allouer par rapport à la capacité que me permet mon
    /// abonnement ») : l'eau de l'abonnement réservée à la ligne, en m³/h ; elle complète celle de ses pompes.
    #[serde(default)]
    pub abo_eau_m3h: f64,
    /// D906 : le gaz de l'abonnement réservé aux chaudières de la ligne, en kg/h (0 : le combustible chargé).
    #[serde(default)]
    pub abo_gaz_kg_h: f64,
    /// D905 : les pompes de la ligne sont arrêtées (elle ne prend que l'eau de l'abonnement).
    #[serde(default)]
    pub pompes_arretees: bool,
    /// D907 (Preda : « pour la chaudière je dois pouvoir couper l'alimentation en carburant ») : les chaudières
    /// de la ligne ne prennent plus le combustible chargé dans la Centrale, seulement le gaz de l'abonnement, au plus
    /// la part de la ligne.
    #[serde(default)]
    pub combustible_coupe: bool,
    /// D916 : la nappe phréatique où aspirent les pompes de la ligne (rang dans `centrale.toml`, 0 = surface).
    #[serde(default)]
    pub nappe: u8,
    /// D917 : fin de l'attente avant de pouvoir changer de nouveau de nappe.
    #[serde(default)]
    #[ts(type = "number")]
    pub nappe_fin: i64,
    /// D917 : l'abonnement eau désactivé pour la ligne (sa part reste réservée).
    #[serde(default)]
    pub abo_eau_coupe: bool,
    /// D917 : fin de l'attente avant de pouvoir changer de nouveau la part d'eau de la ligne.
    #[serde(default)]
    #[ts(type = "number")]
    pub abo_eau_fin: i64,
    /// D943 : le module de ravitaillement posé dans la ligne, et son réglage.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub ravitaillement: Option<crate::modules_ligne::Ravitaillement>,
}

impl Ligne {
    /// Une ligne d'une pièce par étage (la ligne de D316).
    pub fn simple(pompe: u8, chaudiere: u8, turbine: u8) -> Ligne {
        Ligne {
            pompes: vec![Some(pompe)],
            chaudieres: vec![Some(chaudiere)],
            turbines: vec![Some(turbine)],
            ..Ligne::default()
        }
    }

    /// Les emplacements d'un étage, dans l'ordre (les derniers, vides, peuvent manquer).
    pub fn etage(&self, piece: Piece) -> &[Option<u8>] {
        match piece {
            Piece::Pompe => &self.pompes,
            Piece::Chaudiere => &self.chaudieres,
            Piece::Turbine => &self.turbines,
        }
    }

    pub fn etage_mut(&mut self, piece: Piece) -> &mut Vec<Option<u8>> {
        match piece {
            Piece::Pompe => &mut self.pompes,
            Piece::Chaudiere => &mut self.chaudieres,
            Piece::Turbine => &mut self.turbines,
        }
    }

    /// Les générations posées sur un étage.
    pub fn pieces(&self, piece: Piece) -> impl Iterator<Item = u8> + '_ {
        self.etage(piece).iter().flatten().copied()
    }

    /// Aucune pièce sur aucun étage.
    pub fn est_vide(&self) -> bool {
        Piece::TOUTES
            .iter()
            .all(|&piece| self.pieces(piece).next().is_none())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EtatCentrale {
    pub lignes: Vec<Ligne>,
    pub outils: Vec<Option<Outil>>,
    /// Stock de combustible de la Centrale (kg), séparé de l'Entrepôt (D318).
    pub stock: BTreeMap<Combustible, f64>,
    /// Ordre dans lequel les chaudières brûlent les combustibles.
    pub priorites: Vec<Combustible>,
    pub mode: Mode,
    /// Charge réglée en MANUEL, de 0 à 150 %.
    pub charge_pct: u32,
    /// Fin du verrou de réglage (0 = aucun).
    #[ts(type = "number")]
    pub fin_verrou: i64,
}

impl EtatCentrale {
    pub fn a_outil(&self, outil: Outil) -> bool {
        self.outils.contains(&Some(outil))
    }

    pub fn stock_total_kg(&self) -> f64 {
        self.stock.values().sum()
    }

    pub fn stock_de(&self, combustible: Combustible) -> f64 {
        self.stock.get(&combustible).copied().unwrap_or(0.0)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EtatCommandement {
    /// Vrai quand l'IA du joueur est installée : elle est l'Opérateur de la base (D539).
    #[serde(default)]
    pub ia: bool,
    /// Personnel en place : 0 = humain, 1 à 5 = androïde de cette génération.
    pub personnel: Vec<u8>,
    /// Baies de calcul posées (générations 1 à 5).
    pub baies: Vec<u8>,
    /// Équipe de maintenance : les robots qui remontent peu à peu l'état de la base (D530). Elle
    /// travaille au Chantier depuis D572 ; le champ reste ici pour les bases déjà enregistrées.
    #[serde(default)]
    pub maintenance: Vec<u8>,
    /// Vrai quand l'équipe de maintenance a reçu l'ordre de réparer la base.
    #[serde(default)]
    pub reparation: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EtatForeuse {
    /// ROBX posés, dans l'ordre de pose (générations 1 à 5). Si le GPU manque, ce sont les
    /// derniers posés qui restent à l'arrêt.
    pub robots: Vec<u8>,
    /// Minerai brut en attente dans le stockage de la Foreuse, à vider vers l'Entrepôt : la prise en
    /// main le remplit (D533). D887 : en jeu libre, les roches forées vont aussi dans son stockage
    /// (clés « foreuse:roche » de l'Entrepôt), jusqu'à ce que le joueur le vide.
    #[serde(default)]
    pub stock: f64,
    /// La source de chaque ligne (D548) : « sous_sol » ou une roche dont la base a le gisement ; une
    /// ligne absente puise dans le sous-sol.
    #[serde(default)]
    pub sources: Vec<String>,
    /// Les deux gisements de la base (D277, D279) : les roches de son emplacement, celle de volume puis
    /// la rare. Ils sont dans la base : une ligne les choisit comme source, sans aller nulle part.
    #[serde(default)]
    pub gisements: Vec<String>,
    /// D838 : l'heure du jeu, par ligne, avant laquelle on ne peut plus changer sa source (une ligne
    /// absente se change tout de suite).
    #[serde(default)]
    #[ts(type = "Array<number>")]
    pub changements: Vec<i64>,
    /// D993 : la profondeur (en m) que creuse chaque ligne, choisie avec sa source parmi celles ouvertes par les
    /// recherches (absente : la moins profonde).
    #[serde(default)]
    #[ts(type = "Array<number>")]
    pub profondeurs: Vec<u32>,
    /// D943 : les lignes où est posé un module de vidage (rangs, dans l'ordre).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(type = "Array<number>")]
    pub vidages: Vec<usize>,
}

/// Les lignes de la Raffinerie (D549) : la roche que traite chacune (aucune : à l'arrêt). Une ligne
/// absente : la première traite le minerai brut chargé, les autres sont à l'arrêt.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EtatRaffinerie {
    pub lignes: Vec<Option<String>>,
    /// D1100 : l'ordre où les matières chargées passent dans les lignes (une file : chaque chargement prend la fin ;
    /// le joueur la réordonne). Une matière chargée absente de la liste passe après, dans l'ordre alphabétique.
    #[serde(default)]
    pub ordre: Vec<String>,
}

impl EtatRaffinerie {
    /// Ce que traite la ligne `i`.
    pub fn entree<'a>(&'a self, i: usize, minerai_brut: &'a str) -> Option<&'a str> {
        match self.lignes.get(i) {
            Some(choix) => choix.as_deref(),
            None if i == 0 => Some(minerai_brut),
            None => None,
        }
    }
}

/// Le Recycleur (D552). En automatique, il se sert lui-même dans les scories de l'Entrepôt, une fois
/// broyées celles qu'on lui a données. Les bases d'avant D552 l'étaient (c'était son seul mode).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EtatRecycleur {
    pub auto: bool,
}

impl Default for EtatRecycleur {
    fn default() -> Self {
        EtatRecycleur { auto: true }
    }
}

/// La recette choisie d'une machine (aucune = à l'arrêt).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EtatRecette {
    pub recette: Option<String>,
    /// Le nombre commandé (D572) : la machine s'arrête une fois ce nombre fabriqué. Aucun (bases
    /// d'avant D572) : elle tourne sans fin. Ce qui reste à faire est dans les stocks, à la clé
    /// [`cle_commande`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub quantite: Option<u32>,
    /// D1607 : les commandes qui attendent leur tour (Chantier, Assembleuse, Constructeur).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<crate::ateliers::CommandeAtelier>>", optional)]
    pub suite: Vec<crate::ateliers::CommandeAtelier>,
    /// D1611 : ce que l'atelier garde en stock tout seul, avec son Bras chargeur.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<crate::ateliers::Consigne>>", optional)]
    pub consignes: Vec<crate::ateliers::Consigne>,
}

/// La clé d'un objet rangé dans le stockage d'un bâtiment (D572), parmi les stocks de la base :
/// « raffinerie:ferrite ». Ces stocks ne pèsent rien dans l'Entrepôt (objet inconnu du catalogue).
pub fn cle_dans(batiment: IdBatiment, objet: &str) -> String {
    format!("{}:{objet}", batiment.cle())
}

/// La clé de ce qui reste à fabriquer d'une commande (D572).
pub fn cle_commande(batiment: IdBatiment) -> String {
    format!("{}:#commande", batiment.cle())
}

/// L'objet d'une clé de stockage de bâtiment, s'il en est une de ce bâtiment (pas un compteur).
pub fn objet_dans(batiment: IdBatiment, cle: &str) -> Option<&str> {
    cle.strip_prefix(batiment.cle())
        .and_then(|reste| reste.strip_prefix(':'))
        .filter(|objet| !objet.starts_with('#'))
}

impl EtatBase {
    /// La carte où roulent ses flottes à l'instant `t` : saison, marée (D299) et barrages endommagés (D1000).
    pub fn terrain(&self, d: &Donnees, t: i64) -> crate::marees::Terrain {
        d.terrain_rompu(t, &self.ruptures)
    }

    /// L'avantage de la ligue du joueur (D584), s'il en a une.
    pub fn fiche_ligue<'a>(&self, d: &'a Donnees) -> Option<&'a crate::donnees::FicheLigue> {
        self.ligue.and_then(|l| d.ligue(l))
    }

    /// Où est la base sur la carte (D292) : son emplacement, sinon l'emplacement d'essai commun.
    /// D1115 (Preda, 16/12 : « les Châssis-Units meurent lorsque leur état tombe à 0 % ») : les unités à 0 % de
    /// chaque flotte meurent et la quittent ; une flotte qui n'a plus rien redevient un emplacement vide à la base. Le
    /// journal le dit.
    pub fn enterrer(&mut self, d: &Donnees, instant: i64) {
        let base = self.position(d);
        for rang in 0..self.flottes.len() {
            let n = self.flottes[rang].enterrer(d);
            if n == 0 {
                continue;
            }
            let videe = self.flottes[rang].vaisseaux.is_empty();
            if videe {
                self.flottes[rang] = crate::flottes::Flotte::vide(base);
            }
            crate::journal::noter(
                self,
                instant,
                crate::journal::Evenement::UnitesMortes {
                    flotte: rang,
                    n,
                    videe,
                },
            );
        }
    }

    pub fn position(&self, d: &Donnees) -> Point {
        d.emplacement(self.emplacement)
            .map_or(d.carte.base, |e| e.point)
    }

    /// La base offerte à l'arrivée (D317, D321, `donnees/depart.toml`).
    pub fn neuve(maintenant: i64) -> EtatBase {
        Self::neuve_avec(donnees(), maintenant)
    }

    pub fn neuve_avec(d: &Donnees, maintenant: i64) -> EtatBase {
        let batiments = IdBatiment::TOUS
            .into_iter()
            .map(|id| {
                (
                    id,
                    EtatBatiment {
                        niveau: 0,
                        integrite: 100.0,
                        fin_recharge: 0,
                        corrompu: false,
                    },
                )
            })
            .collect();
        let mut lignes = vec![Ligne::default(); d.centrale.lignes(0)];
        // D911 (Preda : « départ en Gen I, supprime d'origine »).
        lignes[0] = Ligne::simple(1, 1, 1);
        let mut base = EtatBase {
            planete: d.planete.clone(),
            version: VERSION_ETAT,
            calcule_le: maintenant,
            tx: d.depart.tx,
            batiments,
            centrale: EtatCentrale {
                lignes,
                outils: vec![None; d.centrale.outils(0)],
                stock: d.depart.centrale_stock.clone(),
                priorites: d.centrale.combustibles.iter().map(|c| c.id).collect(),
                mode: Mode::Manuel,
                charge_pct: 100,
                fin_verrou: 0,
            },
            commandement: EtatCommandement {
                ia: false,
                personnel: d.depart.personnel.clone(),
                baies: d.depart.baies.clone(),
                maintenance: Vec::new(),
                reparation: false,
            },
            foreuse: EtatForeuse {
                robots: d.depart.robots.clone(),
                stock: 0.0,
                sources: Vec::new(),
                gisements: Vec::new(),
                changements: Vec::new(),
                profondeurs: Vec::new(),
                vidages: Vec::new(),
            },
            raffinerie: EtatRaffinerie::default(),
            recycleur: EtatRecycleur::default(),
            plan_fusion: None,
            fonderie: EtatRecette::default(),
            faconneuse: EtatRecette::default(),
            lignes_faconneuse: Vec::new(),
            plans_faconneuse: BTreeMap::new(),
            preparations: Vec::new(),
            plans_montage: BTreeMap::new(),
            programmes: BTreeMap::new(),
            speciales: Default::default(),
            sorties_faites: BTreeMap::new(),
            commandes_jour: Default::default(),
            faconneuse_paralleles: Vec::new(),
            chantier: EtatRecette::default(),
            assembleuse: EtatRecette::default(),
            constructeur: EtatRecette::default(),
            cuisine: Default::default(),
            modules: BTreeMap::new(),
            // La base d'essai a tout ; le colon qui arrive n'a que les préinstallés (`arrivee_avec`).
            en_sommeil: Vec::new(),
            installes: d
                .batiments
                .batiments
                .iter()
                .filter(|b| b.objet.is_some())
                .map(|b| b.id)
                .collect(),
            entrepot: d.depart.entrepot.clone(),
            hangar: Vec::new(),
            flottes: Vec::new(),
            horde: None,
            ruches_detruites: BTreeMap::new(),
            combats: Vec::new(),
            vague: None,
            survivantes_hordes: Vec::new(),
            securite: None,
            lois: BTreeMap::new(),
            victoire: None,
            ventes_tx: 0.0,
            pieces_fabriquees: 0.0,
            couverture_h: 0.0,
            taxes_tresor: BTreeMap::new(),
            primes_dues: BTreeMap::new(),
            primes_versees: 0,
            tresor_vu: 0,
            caisse: Default::default(),
            structures_hs: Default::default(),
            ruptures: Vec::new(),
            chantiers: BTreeMap::new(),
            dons_chantiers: Vec::new(),
            equipage: BTreeMap::new(),
            journal: Vec::new(),
            transactions: Vec::new(),
            solde_releve: None,
            stockages_alertes: Vec::new(),
            points_interet: Vec::new(),
            points_interet_vus: 0,
            appels_vus: 0,
            camps_vides: 0,
            quete: None,
            quetes_faites: Vec::new(),
            quete_ligue: None,
            quetes_ligue_faites: Vec::new(),
            livraisons_train: 0,
            tresors_vus: Vec::new(),
            tresors_pris: Vec::new(),
            camps_connus: Vec::new(),
            camps_denonces: Vec::new(),
            camps_amendes: Vec::new(),
            camps_mobilises: Vec::new(),
            activite: Default::default(),
            feux_eteints: Default::default(),
            stocks_exotiques: Default::default(),
            commandes_livrees: BTreeMap::new(),
            besoins_capitale: Vec::new(),
            infras_pct: BTreeMap::new(),
            dons_infra: Vec::new(),
            vivres: BTreeMap::new(),
            dons_rations: Vec::new(),
            contremesures_etat: BTreeMap::new(),
            dons_contremesures: Vec::new(),
            plaques_civisme: Vec::new(),
            chantiers_pct: BTreeMap::new(),
            engagements_chantier: Vec::new(),
            rappels_chantier: Vec::new(),
            commandes_annoncees: Vec::new(),
            livraisons: Vec::new(),
            ventes_exotiques: Vec::new(),
            premieres: Vec::new(),
            manques_mines: Default::default(),
            achats_mines: Vec::new(),
            casier: Vec::new(),
            reputation: 0,
            couvees: BTreeMap::new(),
            coups_couvees: Vec::new(),
            bastions: BTreeMap::new(),
            hordes: Vec::new(),
            rencontres: Vec::new(),
            hordes_croisees: Vec::new(),
            traques: Vec::new(),
            structures_prises: std::collections::BTreeSet::new(),
            au_comptoir: std::collections::BTreeSet::new(),
            a_attaque: false,
            perdue: None,
            livraisons_bastions: Vec::new(),
            couvees_depuis: maintenant,
            dechets_attendus_kg: 0.0,
            dechets_factures_kg: 0.0,
            nids_eclos: Vec::new(),
            faits_armes: Some(Default::default()),
            derniere_defaite: None,
            hauts_faits: Vec::new(),
            cadeaux: Vec::new(),
            depots: Vec::new(),
            cadeaux_total: 0,
            plein: None,
            tourelles: Vec::new(),
            lignes_tourelles: Vec::new(),
            modules_tir: BTreeMap::new(),
            bouclier: false,
            dome: d.depart.arrivee.dome.clone(),
            radar_perimetre: None,
            bouclier_pv: 0.0,
            contremesures: BTreeMap::new(),
            contremesures_coupees: false,
            tranchees: Default::default(),
            journee_metier: None,
            reconnaissances: Vec::new(),
            plateformes: Vec::new(),
            tutoriel: TUTO_FINI,
            // Une base d'avant le scénario n'est pas dans le programme d'aide (D876).
            sortie_aide: Some(0),
            commandes: Vec::new(),
            contrats: BTreeMap::new(),
            reseaux: BTreeMap::new(),
            parts_reseaux: BTreeMap::new(),
            metropole: d.ville_proche().id.clone(),
            emplacement: 0,
            vu_le: 0,
            detruite_le: None,
            place_cedee: false,
            vacances: None,
            ligue: None,
            portefeuille: BTreeMap::new(),
            historique_bourse: Vec::new(),
            passages_bourse: Vec::new(),
            dividendes: BTreeMap::new(),
            poids_bourse: BTreeMap::new(),
            ordres_bourse: Vec::new(),
            marche: Default::default(),
            mouvements_bourse: Vec::new(),
            prets: Vec::new(),
            locations: Vec::new(),
            devises: BTreeMap::new(),
            recherches: Default::default(),
            recherche: None,
            pret_depart: false,
            versements_traders: Vec::new(),
            ligue_depuis: 0,
            cadeaux_ligue: Vec::new(),
            train: None,
            carnet_fret: Default::default(),
            tournee: None,
            pannes_faites: Vec::new(),
            escortes: Vec::new(),
            entretien_ouvert: false,
            placements_ouverts: false,
            flux_bourse: 0.0,
            abonnement_lignes: 0,
            colis_deposes: Vec::new(),
            mission: None,
            missions_faites: Vec::new(),
            carnet: Vec::new(),
            choix: BTreeMap::new(),
            premiere_horde: false,
            premiere_horde_le: None,
            epreuves: BTreeMap::new(),
            semaine_ligue: None,
            etoiles_ligue: 0,
            incidents: Default::default(),
            excavation: Default::default(),
            toxine: Default::default(),
            trouvailles: 0,
            premieres_trouvailles: false,
            degats_pct: 0.0,
        };
        // D279 : ses deux gisements, ceux de son emplacement.
        base.poser_gisements();
        base
    }

    /// La base d'un nouveau joueur : l'arrivée scénarisée (D529). Rien ne tourne ; le joueur n'a
    /// que son Hexatag en main.
    pub fn arrivee(maintenant: i64) -> EtatBase {
        Self::arrivee_avec(donnees(), maintenant)
    }

    /// L'arrivée sur une planète ouverte aux colons (D684).
    pub fn arrivee_sur(planete: &str, maintenant: i64) -> EtatBase {
        Self::arrivee_avec(crate::donnees::donnees_de(planete), maintenant)
    }

    /// Les chiffres du jeu vus de la planète de la base (D684).
    pub fn donnees(&self) -> &'static Donnees {
        crate::donnees::donnees_de(&self.planete)
    }

    pub fn arrivee_avec(d: &Donnees, maintenant: i64) -> EtatBase {
        let a = &d.depart.arrivee;
        let mut base = Self::neuve_avec(d, maintenant);
        base.sortie_aide = None;
        base.tx = a.tx;
        base.centrale.stock = a.centrale_stock.clone();
        base.commandement.personnel.clear();
        base.commandement.baies.clear();
        base.foreuse.robots.clear();
        base.entrepot = a.entrepot.clone();
        base.degats_pct = a.degats_pct;
        // L'IA ne connaît d'abord que la plus éloignée : ses données datent.
        base.metropole = d.ville_eloignee().id.clone();
        base.centrale.charge_pct = a.charge_pct;
        base.tutoriel = TUTO_TRANSFERER_IA;
        base.recycleur.auto = false;
        // D855 : la Fonderie, le Recycleur et les bâtiments de ligue s'achètent en kit.
        base.installes.clear();
        base
    }

    /// D279 : les gisements de la base sont ceux de son emplacement (ils remplacent ceux qu'une flotte
    /// prospectait, D555) ; une ligne qui puisait ailleurs revient au sous-sol.
    pub fn poser_gisements(&mut self) {
        let gisements = self.donnees().gisements_de(self.emplacement);
        if self.foreuse.gisements != gisements {
            for source in &mut self.foreuse.sources {
                if !gisements.contains(source) {
                    *source = SOUS_SOL.to_string();
                }
            }
            self.foreuse.gisements = gisements;
        }
    }

    /// Met à jour une base enregistrée par une version précédente du jeu. D867 : la base de données a été vidée,
    /// aucune base d'avant la version `VERSION_ETAT` ne reste ; les prochaines migrations d'état viendront ici
    /// (`if self.version < …`).
    pub fn mettre_a_jour(&mut self) {
        self.poser_gisements();
        // D1610 : les lignes sauvegardées avant le carnet y entrent.
        for l in self.lignes_faconneuse.iter().flatten() {
            if !self.plans_faconneuse.contains_key(&l.montage.piece) {
                self.plans_faconneuse
                    .insert(l.montage.piece.clone(), l.clone());
            }
        }
        // D979 : un bâtiment ajouté au jeu (l'Atelier) apparaît au niveau 0 dans les bases d'avant.
        for id in IdBatiment::TOUS {
            self.batiments.entry(id).or_insert(EtatBatiment {
                niveau: 0,
                integrite: 100.0,
                fin_recharge: 0,
                corrompu: false,
            });
        }
        if self.version < 11 {
            self.ramener_a_la_gen_2();
        }
        if self.version < 12 {
            self.relever_l_origine();
        }
        if self.version < 13 {
            // D974 : le Dôme reçoit le générateur d'origine (le bouclier d'avant marchait sans générateur).
            if self.dome.is_empty() {
                self.dome = self.donnees().depart.arrivee.dome.clone();
            }
        }
        if self.version < 14 {
            self.retirer_les_roches();
        }
        if self.version < 15 {
            self.lingots_de_16_kg();
        }
        if self.version < 16 {
            self.robots_en_gen_1();
        }
        if self.version < 18 {
            self.retirer_radar_et_lance_missiles();
        }
        if self.version < 19 {
            self.retirer_tour_et_atelier();
        }
        if self.version < 17 {
            // D1326 : une seule tourelle par arme, contre le sol et l'air.
            self.changer_objets(&crate::armes::sans_contre, &|g| g, false);
        }
        if self.version < 20 {
            self.reservoir_en_cuve();
        }
        if self.version < 21 {
            self.kit_gare_aux_logisticiens();
        }
        if self.version < 22 {
            self.marines_en_batiments();
        }
        self.retirer_drones();
        self.retirer_huile();
        // D1475 : le Sonar et l'ancien radar sont le Radar. À chaque lecture : un cargo parti avant peut encore en livrer.
        self.changer_objets(
            &|o| matches!(o, "sonar" | "radar").then(|| crate::flottes::OBJET_RADAR.to_string()),
            &|g| g,
            false,
        );
        // D1799 : les munitions sans type sont des munitions normales. À chaque lecture aussi : un colis en route en porte encore.
        self.changer_objets(
            &|o| (o == "munitions").then(|| "munitions_normale".to_string()),
            &|g| g,
            false,
        );
        // D1425 : « Équilibrer le chargement » est enclenché de base.
        if self.version < 23 {
            for f in &mut self.flottes {
                f.repartir = true;
            }
        }
        if self.version < 24 {
            self.munitions_au_perimetre();
        }
        if self.version < 25 {
            self.monter_partout(crate::flottes::QUAI);
        }
        // D1450 : et la Cuve.
        if self.version < 26 {
            self.monter_partout(crate::flottes::CUVE);
        }
        if self.version < 27 {
            self.plaques_de_32_kg();
        }
        if self.version < 28 {
            self.un_robot_par_ligne();
        }
        crate::actions::pieces_chargees(donnees(), self);
        // D1818 : les contre-mesures quittent le Lance-missiles pour le Périmètre.
        crate::contremesures::quitter_le_lance_missiles(self.donnees(), self);
        crate::faits::reprendre(self);
        self.version = VERSION_ETAT;
    }

    /// D1557, D1558 : l'Excavation ne reçoit plus qu'un ROBX, et un de plus tous les dix niveaux ; l'équipe de maintenance
    /// tient dans sa ligne du Chantier. D'une base d'avant, les meilleurs robots restent en place, les loués d'abord ;
    /// les autres, et les modules des lignes fermées, vont à l'Entrepôt.
    fn un_robot_par_ligne(&mut self) {
        let d = self.donnees();
        let places = d
            .production
            .foreuse
            .places_robots(self.niveau(IdBatiment::Foreuse));
        let mut siens = std::mem::take(&mut self.foreuse.robots);
        let mut gardes = Vec::new();
        for l in &mut self.locations {
            let crate::locations::Loue::Robot { generation } = l.loue else {
                continue;
            };
            let poses = siens.iter().filter(|&&g| g == generation).count();
            for _ in 0..(l.nombre as usize).min(poses) {
                if let Some(i) = siens.iter().position(|&g| g == generation) {
                    siens.remove(i);
                }
            }
            l.nombre = l.nombre.min((places - gardes.len()) as u32);
            gardes.extend(std::iter::repeat_n(generation, l.nombre as usize));
        }
        self.locations.retain(|l| l.nombre > 0);
        siens.sort_unstable_by(|a, b| b.cmp(a));
        let libres = places - gardes.len();
        gardes.extend(siens.iter().take(libres));
        self.foreuse.robots = gardes;
        let mut rendus: Vec<String> = siens
            .iter()
            .skip(libres)
            .map(|g| format!("robx_{g}"))
            .collect();

        let lignes = d
            .production
            .foreuse
            .lignes(self.niveau(IdBatiment::Foreuse));
        let avant = self.foreuse.vidages.len();
        self.foreuse.vidages.retain(|&l| l < lignes);
        for _ in self.foreuse.vidages.len()..avant {
            rendus.push(d.production.modules_ligne.vidage.clone());
        }
        self.foreuse.sources.truncate(lignes);
        self.foreuse.profondeurs.truncate(lignes);
        self.foreuse.changements.truncate(lignes);

        let equipe = d
            .production
            .chantier
            .places_robots(self.niveau(IdBatiment::Chantier));
        let maintenance = &mut self.commandement.maintenance;
        maintenance.sort_unstable_by(|a, b| b.cmp(a));
        let reste = maintenance.split_off(equipe.min(maintenance.len()));
        rendus.extend(reste.iter().map(|g| format!("robx_{g}")));
        for objet in rendus {
            self.ajouter(&objet, 1.0);
        }
    }

    /// D1439, D1450 : le Quai, puis la Cuve, deviennent indispensables : tous les véhicules d'avant en reçoivent un, monté ; ceux de l'Entrepôt aussi, à
    /// côté d'eux.
    fn monter_partout(&mut self, equipement: &str) {
        let d = self.donnees();
        let ranges: f64 = d
            .flottes
            .vaisseaux
            .iter()
            .filter(|f| !f.unite)
            .filter_map(|f| self.entrepot.get(&f.id))
            .sum();
        if ranges > 0.0 {
            *self.entrepot.entry(equipement.into()).or_insert(0.0) += ranges;
        }
        let montes = self.flottes.iter_mut().flat_map(|f| &mut f.vaisseaux);
        for v in montes.chain(&mut self.hangar) {
            if !v.est_unite(d) && !v.equipements.iter().any(|e| e == equipement) {
                v.equipements.push(equipement.into());
            }
        }
    }

    /// D1435 : les tourelles tirent maintenant les munitions du Périmètre : celles de l'Entrepôt y passent, tant qu'il y a
    /// de la place. Les réseaux et contrats en cours, eux, courent jusqu'à leur fin.
    fn munitions_au_perimetre(&mut self) {
        let d = self.donnees();
        let mut place = crate::stockage::place_kg(d, self, IdBatiment::Perimetre);
        let familles: std::collections::BTreeSet<String> = self
            .tourelles
            .iter()
            .filter_map(|t| crate::armes::munition(&d.flottes.tourelles, t))
            .collect();
        for m in familles {
            let q = self.stock(&m).min(place).max(0.0);
            if q > EPSILON {
                self.ajouter(&m, -q);
                self.ajouter(&cle_dans(IdBatiment::Perimetre, &m), q);
                place -= q;
            }
        }
    }

    /// D1418 (Preda, 21/12 : « supprime les drones pour l'instant ») : les drones rangés sont remboursés au prix de
    /// CoyoTech. À chaque lecture : un cargo parti avant peut encore en livrer.
    fn retirer_drones(&mut self) {
        const PRIX: f64 = 250.0;
        let mut rembourse = 0.0;
        self.entrepot.retain(|cle, q| {
            let seul = cle.rsplit_once(':').map_or(cle.as_str(), |(_, o)| o);
            let drone = seul == "drone_espion" || seul == "drone_explo";
            if drone {
                rembourse += *q * PRIX;
            }
            !drone
        });
        self.tx += rembourse.round() as i64;
    }

    /// D1435 (Preda, 21/12 : « l'huile, il faut la retirer, c'était une erreur ») : elle est remboursée au prix d'Agency, et
    /// les rations « supérieures » redeviennent des rations. À chaque lecture : un cargo parti avant peut encore en livrer.
    fn retirer_huile(&mut self) {
        const PRIX: f64 = 10.0;
        if let Some(q) = self.entrepot.remove("huile") {
            self.tx += (q * PRIX).round() as i64;
        }
        let rations = &self.donnees().cuisine.rations;
        let sans = |o: &str| {
            let base = o.strip_suffix("_sup")?;
            rations
                .iter()
                .any(|r| r.id == base)
                .then(|| base.to_string())
        };
        self.changer_objets(&sans, &|g| g, false);
        for l in &mut self.cuisine.lignes {
            if let Some(s) = &mut l.serie {
                if let Some(o) = sans(&s.objet) {
                    s.objet = o;
                }
            }
        }
    }

    /// D1417 : les Marines formés reçoivent les bottes (ou le réacteur dorsal, pour un ancien Preda-Air) et le sac qui
    /// leur rendent leurs chiffres d'avant ; ceux de l'Entrepôt aussi, à côté d'eux. Le Preda-Air n'est plus un châssis.
    pub fn marines_en_batiments(&mut self) {
        use crate::flottes::{DEPLACEMENT, ESCOUADE, SAC, SOUTE};
        const AIR: &str = "preda_air";
        for (avant, pas) in [(ESCOUADE, "bottes"), (AIR, "reacteur_dorsal")] {
            let n = self.entrepot.get(avant).copied().unwrap_or(0.0);
            if n > 0.0 {
                *self.entrepot.entry(pas.into()).or_insert(0.0) += n;
                *self.entrepot.entry("sac_dos_1".into()).or_insert(0.0) += n;
            }
        }
        let monter = |v: &mut Vaisseau| {
            let pas = match v.modele.as_str() {
                ESCOUADE => "bottes",
                AIR => "reacteur_dorsal",
                _ => return,
            };
            v.modele = ESCOUADE.into();
            for (b, objet) in [(SAC, "sac_dos_1"), (DEPLACEMENT, pas)] {
                if !v.equipements.iter().any(|e| e == b) {
                    v.equipements.push(b.into());
                }
                v.contenus
                    .insert(b.into(), BTreeMap::from([(objet.to_string(), 1.0)]));
            }
            if let Some(n) = v.niveaux.remove(SOUTE) {
                v.niveaux.insert(SAC.into(), n);
            }
        };
        self.hangar.iter_mut().for_each(monter);
        for f in &mut self.flottes {
            f.vaisseaux.iter_mut().for_each(monter);
        }
        for c in &mut self.combats {
            for m in c.modeles.iter_mut().flatten().filter(|m| *m == AIR) {
                *m = ESCOUADE.into();
            }
        }
        self.changer_objets(
            &|nom| {
                let seul = nom.rsplit_once(':').map_or(nom, |(_, o)| o);
                (seul == AIR).then(|| nom.replace(AIR, ESCOUADE))
            },
            &|g| g,
            false,
        );
    }

    /// D1323 (Preda, 20/12 : « supprime le Robot d'entretien par ROBX Gen I ») : les robots d'entretien deviennent des
    /// ROBX Gen I, rangés (Entrepôt, bâtiments, flottes, véhicules) ou posés (Foreuse, équipe de maintenance).
    pub fn robots_en_gen_1(&mut self) {
        let objet = |nom: &str| -> Option<String> {
            let (avant, seul) = match nom.rsplit_once(':') {
                Some((b, o)) => (format!("{b}:"), o),
                None => (String::new(), nom),
            };
            (seul == "robx_0").then(|| format!("{avant}robx_1"))
        };
        self.changer_objets(&objet, &|g| g, false);
        for g in self
            .foreuse
            .robots
            .iter_mut()
            .chain(self.commandement.maintenance.iter_mut())
        {
            *g = (*g).max(1);
        }
    }

    /// D1328 (Preda, 20/12 : la liste des Bâtiments-Terran de la colonie) : la Tour de drones et l'Atelier des véhicules
    /// quittent la colonie. Leur niveau se perd ; ce qu'ils rangeaient va à l'Entrepôt ; un Atelier installé (et un kit
    /// rangé) est remboursé au prix du kit (3 000 TX).
    pub fn retirer_tour_et_atelier(&mut self) {
        const KIT: f64 = 3000.0;
        let mut rembourse = 0.0;
        if self.installes.contains(&IdBatiment::AtelierVehicules)
            || self.en_sommeil.contains(&IdBatiment::AtelierVehicules)
        {
            rembourse += KIT;
        }
        for id in IdBatiment::RETIRES {
            self.batiments.remove(&id);
            self.installes.retain(|b| *b != id);
            self.en_sommeil.retain(|b| *b != id);
        }
        let prefixes: Vec<String> = IdBatiment::RETIRES
            .iter()
            .map(|b| format!("{}:", b.cle()))
            .collect();
        let ranges: Vec<String> = self
            .entrepot
            .keys()
            .filter(|k| prefixes.iter().any(|p| k.starts_with(p.as_str())) || *k == "kit_atelier")
            .cloned()
            .collect();
        for cle in ranges {
            let q = self.entrepot.remove(&cle).unwrap_or(0.0);
            if cle == "kit_atelier" {
                rembourse += q * KIT;
            } else if let Some((_, objet)) = cle.split_once(':') {
                *self.entrepot.entry(objet.to_string()).or_insert(0.0) += q;
            }
        }
        self.tx += rembourse.round() as i64;
    }

    /// D1327 (Preda, 20/12 : « pas de radar de bord, pas de lance-missiles ») : ces deux Bâtiments-Véhicule quittent le
    /// jeu. Ceux d'une base (montés sur un véhicule ou rangés) lui sont remboursés à leur prix d'achat ; ce qu'ils
    /// contenaient (radar, missiles) va à l'Entrepôt.
    pub fn retirer_radar_et_lance_missiles(&mut self) {
        const RETIRES: [(&str, i64); 2] = [("veh_radar", 700), ("veh_lance_missiles", 3000)];
        let prix = |nom: &str| {
            let seul = nom.rsplit_once(':').map_or(nom, |(_, o)| o);
            RETIRES.iter().find(|(id, _)| *id == seul).map(|(_, p)| *p)
        };
        let mut rembourse = 0.0;
        let mut rendus: Vec<(String, f64)> = Vec::new();
        let stocks = |m: &mut BTreeMap<String, f64>, rembourse: &mut f64| {
            m.retain(|k, q| match prix(k) {
                Some(p) => {
                    *rembourse += *q * p as f64;
                    false
                }
                None => true,
            });
        };
        stocks(&mut self.entrepot, &mut rembourse);
        let vaisseau = |v: &mut Vaisseau, rembourse: &mut f64, rendus: &mut Vec<(String, f64)>| {
            v.equipements.retain(|e| match prix(e) {
                Some(p) => {
                    *rembourse += p as f64;
                    false
                }
                None => true,
            });
            for (id, _) in RETIRES {
                if let Some(contenu) = v.contenus.remove(id) {
                    rendus.extend(contenu);
                }
            }
            for contenu in v.contenus.values_mut() {
                stocks(contenu, rembourse);
            }
        };
        for v in &mut self.hangar {
            vaisseau(v, &mut rembourse, &mut rendus);
        }
        for f in &mut self.flottes {
            stocks(&mut f.soute, &mut rembourse);
            for v in &mut f.vaisseaux {
                vaisseau(v, &mut rembourse, &mut rendus);
            }
        }
        for (objet, q) in rendus {
            self.ajouter(&objet, q);
        }
        self.tx += rembourse.round() as i64;
    }

    /// D1148 : un lingot pesait 1 kg, il en pèse 16 (une coulée) : les lingots rangés (Entrepôt et bâtiments) sont comptés
    /// à nouveau, au même poids de métal.
    pub fn lingots_de_16_kg(&mut self) {
        for (cle, q) in self.entrepot.iter_mut() {
            let objet = cle.rsplit_once(':').map_or(cle.as_str(), |(_, o)| o);
            if objet == "lingot_fer" || objet == "lingot_cuivre" {
                *q /= 16.0;
            }
        }
    }

    /// D1601 : la plaque est passée de 2 à 32 kg (D1156), et son prix suit enfin (× 8) : les plaques rangées sont comptées à
    /// nouveau, à la même valeur (arrondies au-dessus), comme les coûts des bâtiments.
    pub fn plaques_de_32_kg(&mut self) {
        let est_plaque = |cle: &str| cle.rsplit_once(':').map_or(cle, |(_, o)| o) == "plaque";
        for (cle, q) in self.entrepot.iter_mut() {
            if est_plaque(cle) {
                *q = (*q / 8.0).ceil();
            }
        }
        for f in &mut self.flottes {
            if let Some(q) = f.soute.get_mut("plaque") {
                *q = (*q / 8.0).ceil();
            }
        }
    }

    /// D1107 (Preda, 15/12 : « supprime tout et garde seulement la liste que je t'avais donnée ») : les 21 roches brutes
    /// retirées du jeu deviennent de la roche brute, au même poids, partout où une base les range ; la file de la Raffinerie
    /// et les manques des mines les oublient.
    pub fn retirer_les_roches(&mut self) {
        let objet = |nom: &str| -> Option<String> {
            let (avant, seul) = match nom.rsplit_once(':') {
                Some((b, o)) => (format!("{b}:"), o),
                None => (String::new(), nom),
            };
            ROCHES_RETIREES
                .contains(&seul)
                .then(|| format!("{avant}roche_brute"))
        };
        self.changer_objets(&objet, &|g| g, false);
        self.raffinerie
            .ordre
            .retain(|o| !ROCHES_RETIREES.contains(&o.as_str()));
        self.manques_mines.retain(|cle, _| {
            !cle.split('/')
                .nth(1)
                .is_some_and(|o| ROCHES_RETIREES.contains(&o))
        });
    }

    /// D904 (Preda, 11/12 : « Gen. 2 partout ») : les générations III à V quittent le jeu. Ce qu'une base en
    /// avait devient sa version Gen II : objets rangés (Entrepôt, bâtiments, flottes, véhicules), équipements de la
    /// Centrale, robots de la Foreuse, baies, androïdes et équipe de maintenance.
    pub fn ramener_a_la_gen_2(&mut self) {
        let d = self.donnees();
        let objet = move |nom: &str| -> Option<String> {
            // Une clé « batiment:objet » garde son bâtiment.
            let (avant, seul) = match nom.rsplit_once(':') {
                Some((b, o)) => (format!("{b}:"), o),
                None => (String::new(), nom),
            };
            if d.objet(seul).is_some() {
                return None;
            }
            let (racine, g) = crate::actions::generation_de(seul)?;
            let gen2 = format!("{racine}_2");
            (g > 2 && d.objet(&gen2).is_some()).then(|| format!("{avant}{gen2}"))
        };
        self.changer_objets(&objet, &|g| g.min(2), true);
    }

    /// D911 (Preda, 11/12 : « départ en Gen I, supprime d'origine ») : les pièces de Centrale d'origine
    /// (pompe, chaudière, turbine) deviennent des Gen I, posées ou rangées.
    pub fn relever_l_origine(&mut self) {
        let objet = |nom: &str| -> Option<String> {
            let (avant, seul) = match nom.rsplit_once(':') {
                Some((b, o)) => (format!("{b}:"), o),
                None => (String::new(), nom),
            };
            ["pompe", "chaudiere", "turbine"]
                .into_iter()
                .find(|p| seul == format!("{p}_0"))
                .map(|p| format!("{avant}{p}_1"))
        };
        self.changer_objets(&objet, &|g| g.max(1), false);
    }

    /// D1403 : le train et la bourse de fret se gèrent depuis la Gare ; un Logisticien qui ne l'a pas encore reçoit son
    /// kit dans l'Entrepôt, pour l'installer (son train en service continue de rouler en attendant).
    fn kit_gare_aux_logisticiens(&mut self) {
        if self.ligue == Some(crate::types::Ligue::Logistic)
            && !self.installes.contains(&IdBatiment::Gare)
            && self.stock("kit_gare") < 1.0
        {
            self.ajouter("kit_gare", 1.0);
        }
    }

    /// D1340 (Preda, 20/12 : « le réservoir est la cuve ») : le Réservoir monté devient une Cuve ; un véhicule qui avait
    /// déjà sa Cuve rend le Réservoir à l'Entrepôt, en Cuve. Les Réservoirs rangés deviennent des Cuves.
    fn reservoir_en_cuve(&mut self) {
        const VIEUX: &str = "veh_reservoir";
        const CUVE: &str = "veh_cuve";
        let mut rendues = 0.0;
        let mut monter = |v: &mut Vaisseau| {
            let Some(i) = v.equipements.iter().position(|e| e == VIEUX) else {
                return;
            };
            let contenu = v.contenus.remove(VIEUX).unwrap_or_default();
            if v.equipements.iter().any(|e| e == CUVE) {
                v.equipements.remove(i);
                rendues += 1.0;
            } else {
                v.equipements[i] = CUVE.to_string();
            }
            let cuve = v.contenus.entry(CUVE.to_string()).or_default();
            for (objet, q) in contenu {
                *cuve.entry(objet).or_insert(0.0) += q;
            }
        };
        self.hangar.iter_mut().for_each(&mut monter);
        for f in &mut self.flottes {
            f.vaisseaux.iter_mut().for_each(&mut monter);
        }
        if rendues > 0.0 {
            self.ajouter(CUVE, rendues);
        }
        self.changer_objets(&|o| (o == VIEUX).then(|| CUVE.to_string()), &|g| g, false);
    }

    /// Remplace des objets partout où une base les range (`objet` donne le nouveau nom, ou rien), et la génération
    /// des pièces de la Centrale (`piece`) ; avec `commandement`, aussi le personnel, les baies, la maintenance et les
    /// robots.
    fn changer_objets(
        &mut self,
        objet: &dyn Fn(&str) -> Option<String>,
        piece: &dyn Fn(u8) -> u8,
        commandement: bool,
    ) {
        let stocks = |m: &mut BTreeMap<String, f64>| {
            let vieux: Vec<String> = m.keys().filter(|k| objet(k).is_some()).cloned().collect();
            for k in vieux {
                let q = m.remove(&k).unwrap_or(0.0);
                *m.entry(objet(&k).unwrap_or(k)).or_insert(0.0) += q;
            }
        };
        let liste = |v: &mut Vec<String>| {
            for nom in v.iter_mut() {
                if let Some(n) = objet(nom) {
                    *nom = n;
                }
            }
        };
        let vaisseau = |v: &mut Vaisseau| {
            liste(&mut v.equipements);
            for contenu in v.contenus.values_mut() {
                stocks(contenu);
            }
            stocks(&mut v.soute);
        };
        stocks(&mut self.entrepot);
        stocks(&mut self.commandes_livrees);
        liste(&mut self.tourelles);
        for v in self.modules.values_mut() {
            liste(v);
        }
        for o in [
            &mut self.plan_fusion,
            &mut self.faconneuse.recette,
            &mut self.chantier.recette,
            &mut self.assembleuse.recette,
            &mut self.constructeur.recette,
        ] {
            if let Some(n) = o.as_deref().and_then(objet) {
                *o = Some(n);
            }
        }
        self.hangar.iter_mut().for_each(vaisseau);
        for f in &mut self.flottes {
            stocks(&mut f.soute);
            f.vaisseaux.iter_mut().for_each(vaisseau);
        }
        for ligne in &mut self.centrale.lignes {
            for g in ligne
                .pompes
                .iter_mut()
                .chain(ligne.chaudieres.iter_mut())
                .chain(ligne.turbines.iter_mut())
                .flatten()
            {
                *g = piece(*g);
            }
        }
        if !commandement {
            return;
        }
        let c = &mut self.commandement;
        for g in c
            .personnel
            .iter_mut()
            .chain(c.baies.iter_mut())
            .chain(c.maintenance.iter_mut())
            .chain(self.foreuse.robots.iter_mut())
        {
            *g = piece(*g);
        }
    }

    /// L'IA du joueur s'installe au Commandement et devient l'Opérateur de la base.
    pub fn installer_ia(&mut self, d: &Donnees) {
        self.commandement.ia = true;
        self.commandement.personnel = d.depart.arrivee.personnel.clone();
    }

    /// Vrai si le bâtiment est connecté à la base. Pendant la prise en main ils reviennent un à
    /// un : Commandement, puis Centrale, Entrepôt, Foreuse ; ensuite tous.
    /// Le bâtiment fonctionne : reconnecté pendant la prise en main (D524), et pas corrompu par
    /// l'Essaim (D694).
    pub fn connecte(&self, id: IdBatiment) -> bool {
        self.relie(id) && !self.corrompu(id)
    }

    /// D1337 : le rayon de vue de la base (unités) : celui où elle voit passer les trains d'État (D1165), élargi par son
    /// Radar installé et connecté (Preda, 20/12 : « le radar permet d'augmenter le rayon de vue de ce qui le possède »).
    pub fn rayon_vue_u(&self, d: &Donnees) -> f64 {
        let base = d.front.logistique.trains.detection_base_u;
        if !self.connecte(IdBatiment::Radar) {
            return base;
        }
        let r = &d.batiments.regles;
        base * (1.0
            + r.radar_vue_base
            + r.radar_vue_par_niveau * self.niveau(IdBatiment::Radar) as f64)
    }

    /// Le bâtiment a été pris par l'Essaim (D694).
    pub fn corrompu(&self, id: IdBatiment) -> bool {
        self.batiments.get(&id).is_some_and(|b| b.corrompu)
    }

    /// Le bâtiment a été reconnecté pendant la prise en main (D524), corrompu ou non.
    pub fn relie(&self, id: IdBatiment) -> bool {
        // D855 : un bâtiment en kit est relié dès qu'il est installé.
        if self.donnees().batiments.fiche(id).objet.is_some() {
            return self.installes.contains(&id);
        }
        let depuis = match id {
            IdBatiment::Commandement => TUTO_TRANSFERER_IA,
            IdBatiment::Centrale => TUTO_OUVRIR_CENTRALE,
            IdBatiment::Quai => TUTO_ACTIVER_QUAI,
            IdBatiment::Entrepot => TUTO_OUVRIR_ENTREPOT,
            IdBatiment::Foreuse => TUTO_RELANCER_FOREUSE,
            IdBatiment::Spatioport => TUTO_ACTIVER_SPATIOPORT,
            IdBatiment::Perimetre => TUTO_RELANCER_PERIMETRE,
            IdBatiment::Raffinerie => TUTO_RAFFINER,
            // L'équipe de maintenance est au Chantier (D572) : il revient avec elle.
            IdBatiment::Chantier => TUTO_AFFECTER_MAINTENANCE,
            // D1530 : la prise en main finie, plus rien ne reste débranché.
            _ => TUTO_LIBRE,
        };
        self.tutoriel >= depuis
    }

    /// D855 : le bâtiment est dans la base : préinstallé, ou installé depuis l'Entrepôt.
    pub fn installe(&self, id: IdBatiment) -> bool {
        self.donnees().batiments.fiche(id).objet.is_none() || self.installes.contains(&id)
    }

    /// D855 : les places de bâtiments prises (préinstallés compris) et celles qu'ouvre le Commandement.
    pub fn places_batiments(&self, d: &Donnees) -> (u32, u32) {
        let prises = d
            .batiments
            .batiments
            .iter()
            .filter(|b| !b.hors_places && (b.objet.is_none() || self.installes.contains(&b.id)))
            .count() as u32;
        let total = d
            .batiments
            .regles
            .places(self.niveau(IdBatiment::Commandement));
        (prises, total)
    }

    /// Vrai tant que la Centrale n'a pas été rallumée (début de la prise en main).
    pub fn centrale_eteinte(&self) -> bool {
        self.tutoriel <= TUTO_ALLUMER_CENTRALE
    }

    /// Les étapes qui se valident toutes seules, d'après ce que le joueur a posé ou retiré.
    pub fn avancer_tutoriel(&mut self, d: &Donnees) {
        let robots_en_stock = self.stock("robx_1") >= 1.0 - EPSILON;
        // D2090 : deux robots suffisent à la maintenance ; le troisième attend la première mine.
        let equipe_prete = self.commandement.maintenance.len() >= 2;
        if self.tutoriel == TUTO_POSER_ROBOTS && !self.foreuse.robots.is_empty() {
            // D1557 : l'Excavation n'a qu'une place ; les autres robots attendent leur tour. C'est le moment où Repair
            // arrive. D2005 : plus de stockage à vider ici, ni de deuxième vente à Sellr (étapes 14 et 18).
            self.livrer_scriptes(d);
            self.tutoriel = TUTO_RETIRER_ROBOTS;
        }
        if self.tutoriel == TUTO_VIDER_FOREUSE && self.foreuse.stock <= EPSILON {
            self.tutoriel = TUTO_RETIRER_ROBOTS;
        }
        // D1557 : les robots restés à l'Entrepôt feront l'équipe de maintenance ; celui de l'Excavation y reste.
        if self.tutoriel == TUTO_RETIRER_ROBOTS
            && (robots_en_stock || self.foreuse.robots.is_empty())
        {
            self.tutoriel = TUTO_AFFECTER_MAINTENANCE;
        }
        if self.tutoriel == TUTO_AFFECTER_MAINTENANCE
            && (!robots_en_stock || equipe_prete)
            && !self.commandement.maintenance.is_empty()
        {
            self.tutoriel = TUTO_REPARER_BASE;
        }
        if self.tutoriel == TUTO_REPARER_BASE && self.commandement.reparation {
            // D1359 : l'IA met elle-même la Métropole voisine en favorite : MÉTRO l'ouvre d'un clic.
            self.metropole = d.ville_proche().id.clone();
            // D2005 : la nuée arrive aussitôt ; la deuxième vente ne se joue plus.
            self.tutoriel = TUTO_RETAPER;
        }
        if self.tutoriel == TUTO_RETAPER && self.batiments.values().any(|b| b.niveau >= 1) {
            // Le cargo de la deuxième vente est passé entre-temps.
            self.livrer_scriptes(d);
            self.tutoriel = TUTO_REGLER_CHARGE;
        }
        // D1369 : une partie arrêtée à l'ancienne étape 39 reprend au déchargement du Fox.
        if self.tutoriel == TUTO_RAFFINER + 1 {
            self.tutoriel = TUTO_DECHARGER;
        }
        // Raffiner demande du minerai : il ne peut pas manquer.
        if self.tutoriel == TUTO_RAFFINER && self.stock("minerai_brut") < 1.0 {
            self.ajouter("minerai_brut", d.depart.arrivee.raffinage_minerai);
        }
        // Le crédit pris, le jeu libre commence (une partie plus ancienne l'a parfois pris avant la mission).
        if self.tutoriel == TUTO_CREDIT && self.pret_depart {
            self.recycleur.auto = true;
            self.tutoriel = TUTO_LIBRE;
        }
        if self.tutoriel == TUTO_POSER_TOURELLES && !self.tourelles.is_empty() {
            let reste = self.stock(crate::armes::VIEUX_STOCK) >= 1.0 - EPSILON;
            let places = d
                .production
                .perimetre
                .places(self.niveau(IdBatiment::Perimetre));
            if !reste || self.tourelles.len() >= places {
                // Les défenses sont prêtes : la horde quitte la carte, elle attaque la base.
                self.horde = None;
                self.tutoriel = TUTO_CREDIT;
            }
        }
    }

    /// Nombre de commandes (ventes, interventions) possibles en même temps : un Quai au niveau 0,
    /// un de plus par niveau du bâtiment.
    pub fn quais(&self, d: &Donnees) -> usize {
        // D981 : les stations marchandes déployées reçoivent aussi des cargos.
        (d.metropole.regles.quais_base + self.niveau(IdBatiment::Quai)) as usize
            + crate::stations::quais_marchands(d, self)
    }

    /// Répare `points` points de dégâts généraux.
    pub fn reparer(&mut self, points: f64) {
        self.degats_pct = (self.degats_pct - points).max(0.0);
    }

    /// Le premier bâtiment pris par l'Essaim (D694), que l'équipe de maintenance purge d'abord (D696).
    pub fn a_purger(&self) -> Option<IdBatiment> {
        self.batiments
            .iter()
            .find(|(_, b)| b.corrompu)
            .map(|(id, _)| *id)
    }

    /// L'équipe de maintenance travaille (D696) : D1127 (Preda, Q-K75 : « remise en état, puis désinfection ») : elle
    /// répare d'abord les dégâts de la base, puis désinfecte les bâtiments pris par l'Essaim, un à un (leur état remonte
    /// de 0 à 100 %, et ils repartent).
    pub fn entretenir(&mut self, points: f64) {
        let repare = points.min(self.degats_pct).max(0.0);
        self.reparer(repare);
        let mut reste = points - repare;
        while reste > 0.0 {
            let Some(id) = self.a_purger() else {
                break;
            };
            let Some(b) = self.batiments.get_mut(&id) else {
                break;
            };
            let pris = reste.min(100.0 - b.integrite).max(0.0);
            b.integrite += pris;
            reste -= pris;
            if b.integrite >= 100.0 - 1e-9 {
                b.integrite = 100.0;
                b.corrompu = false;
            } else {
                break;
            }
        }
    }

    fn recevoir(&mut self, d: &Donnees, commande: Commande) {
        // D985 : une part de chaque vente encaissée rembourse les prêts.
        let vente = !commande.achat && commande.compagnie != "repair";
        self.tx += if vente {
            crate::prets::sur_vente(d, self, commande.net_tx, commande.arrivee)
        } else {
            commande.net_tx
        };
        let motif = if vente { "vente" } else { "cargo" };
        crate::transactions::relever(self, commande.arrivee, motif, Some(&commande.objet));
        if vente {
            crate::tresor::percevoir(self, commande.taxe_tx);
        }
        if commande.achat {
            for (objet, quantite) in commande.articles() {
                // D1435 (Preda, 21/12) : toute livraison va à l'Entrepôt ou à la Cuve, le plein de LePlein compris.
                self.ajouter(objet, quantite);
            }
        } else if commande.compagnie == "repair" {
            self.reparer(commande.quantite);
        }
    }

    /// Fait arriver les vaisseaux dont l'heure est passée : un cargo paie ou livre, Repair répare.
    pub fn livrer(&mut self, d: &Donnees, maintenant: i64) {
        let (arrivees, en_route): (Vec<Commande>, Vec<Commande>) =
            std::mem::take(&mut self.commandes)
                .into_iter()
                .partition(|c| !c.scripte && c.arrivee <= maintenant);
        self.commandes = en_route;
        for commande in arrivees {
            let instant = commande.arrivee;
            let cargo = crate::journal::Evenement::Cargo {
                commande: commande.clone(),
            };
            crate::journal::noter(self, instant, cargo);
            self.recevoir(d, commande);
        }
    }

    /// Fait arriver les vaisseaux de la prise en main, au moment voulu par le scénario.
    pub fn livrer_scriptes(&mut self, d: &Donnees) {
        let (arrivees, en_route): (Vec<Commande>, Vec<Commande>) =
            std::mem::take(&mut self.commandes)
                .into_iter()
                .partition(|c| c.scripte);
        self.commandes = en_route;
        for commande in arrivees {
            self.recevoir(d, commande);
        }
    }

    /// Prise en main seulement : range un combustible d'abord dans la Centrale, le reste à l'Entrepôt. D1435 (Preda,
    /// 21/12 : « c'est au joueur de ravitailler sa Centrale ») : ensuite, tout ce qui arrive va à l'Entrepôt ou à la
    /// Cuve, et la Centrale se remplit par le joueur ou par le module de ravitaillement d'une ligne.
    pub fn ranger_centrale(&mut self, d: &Donnees, objet: &str, quantite: f64) {
        let mut reste = quantite;
        if let Some(combustible) = Combustible::TOUS.into_iter().find(|c| c.nom() == objet) {
            let capacite = d
                .centrale
                .capacite_stock_kg(self.niveau(IdBatiment::Centrale));
            let verse = (capacite - self.centrale.stock_total_kg()).clamp(0.0, reste);
            if verse > 0.0 {
                *self.centrale.stock.entry(combustible).or_insert(0.0) += verse;
                reste -= verse;
            }
        }
        if reste > EPSILON {
            self.ajouter(objet, reste);
        }
    }

    /// Poids des achats en route vers la base (D553), en kg.
    pub fn poids_attendu_kg(&self, d: &Donnees) -> f64 {
        self.commandes
            .iter()
            .filter(|c| c.achat)
            .flat_map(|c| c.articles())
            .filter(|(objet, _)| !d.liquide(objet) && !self.range_a_la_fonderie(objet))
            .map(|(objet, quantite)| quantite * d.poids_kg(objet))
            .sum()
    }

    /// Vrai si un contrat avec cette compagnie court encore (D554).
    pub fn contrat_actif(&self, compagnie: &str, maintenant: i64) -> bool {
        self.contrats
            .get(compagnie)
            .is_some_and(|&fin| fin > maintenant)
    }

    /// Fait arriver les flottes dont le trajet est fini.
    pub fn arriver(&mut self, d: &Donnees, maintenant: i64) {
        // L'approche d'un saut (D599) : les bots de la planète interceptent peut-être la flotte ;
        // elle perd sa soute et elle est rapatriée.
        let mut interceptions = Vec::new();
        for (rang, flotte) in self.flottes.iter_mut().enumerate() {
            let Some(saut) = flotte.saut.as_mut() else {
                continue;
            };
            if saut.retour || saut.resolu || saut.arrivee > maintenant {
                continue;
            }
            saut.resolu = true;
            if crate::flottes::tirage(saut.depart, &saut.ville, rang) >= saut.risque_pct {
                continue;
            }
            let ville = saut.ville.clone();
            let instant = saut.arrivee;
            let duree = d
                .planete_de_ville(&ville)
                .and_then(|p| d.flottes.saut.destination(&p.id))
                .map_or(0, |p| p.duree_s(instant));
            interceptions.push((instant, rang, ville.clone()));
            flotte.interception = Some(crate::flottes::Interception {
                ville: ville.clone(),
                instant,
                perte: std::mem::take(&mut flotte.soute),
            });
            flotte.mission = None;
            flotte.saut = Some(crate::flottes::Saut {
                ville,
                depart: instant,
                arrivee: instant + d.flottes.saut.charge_s + duree,
                retour: true,
                alerte: false,
                risque_pct: 0.0,
                resolu: true,
                zone: None,
                raid: None,
                pillage: None,
                iris: false,
            });
        }
        // Le retour d'un saut (D598) : la flotte se pose à la base. Avec de l'exotique d'ailleurs à
        // bord, les Superviseurs la repèrent peut-être : Avis de Recherche (D601).
        let base = self.position(d);
        let chez_soi = d
            .planete_de_ville(&self.metropole)
            .map(|p| p.id.clone())
            .unwrap_or_default();
        for (instant, flotte, ville) in interceptions {
            crate::journal::noter(
                self,
                instant,
                crate::journal::Evenement::Interception { flotte, ville },
            );
        }
        // L'équipage se repose dès que la flotte est posée (D609).
        for rang in 0..self.flottes.len() {
            if let Some(s) = self.flottes[rang]
                .saut
                .as_ref()
                .filter(|s| s.retour && s.arrivee <= maintenant)
            {
                let arrivee = s.arrivee;
                crate::equipage::regler_flotte(d, self, rang, arrivee);
                let rentree = crate::journal::Evenement::FlotteArrivee { flotte: rang };
                crate::journal::noter(self, arrivee, rentree);
            }
        }
        // D651 : les radars des Superviseurs de la planète repèrent mieux. Une flotte repérée risque la
        // police de Teide (D672) ; l'Avis de Recherche vise désormais les pillards d'autres planètes (D673).
        let detection = crate::chantiers::detection_pct(d, self);
        let mut reperees = Vec::new();
        for (rang, flotte) in self.flottes.iter_mut().enumerate() {
            if let Some(arrivee) = flotte
                .saut
                .as_ref()
                .filter(|s| s.retour && s.arrivee <= maintenant)
                .map(|s| s.arrivee)
            {
                let par_iris = flotte.saut.as_ref().is_some_and(|s| s.iris);
                let kg = flotte.exotique_etranger_kg(d, &chez_soi);
                // D1174 (Q-K84) : tout en Furtif, les Superviseurs la repèrent aussi, avec une chance extrêmement basse.
                if kg > 1e-6
                    && !par_iris
                    && crate::flottes::tirage(arrivee, "superviseurs", rang)
                        < detection * flotte.facteur_reperage(d)
                {
                    reperees.push((rang, arrivee));
                }
                flotte.saut = None;
                flotte.trajet = None;
                // D992 : par l'Iris, elle ressort à l'Iris, près de la Capitale.
                flotte.position = if par_iris {
                    crate::infrastructures::point_iris(d)
                } else {
                    base
                };
            }
        }
        if self.tutoriel >= TUTO_LIBRE {
            for (rang, arrivee) in reperees {
                crate::capitale::poursuivre(d, self, rang, arrivee);
            }
        }
        // L'équipage finit sa route à l'heure d'arrivée (D609).
        for rang in 0..self.flottes.len() {
            if let Some(t) = self.flottes[rang]
                .trajet
                .as_ref()
                .filter(|t| t.fin().is_some_and(|f| f <= maintenant))
            {
                let (arrivee, attaque) = (t.fin().unwrap_or(t.arrivee), t.attaque);
                let coupee = t.maree.is_some();
                let (croquee, semes) = (
                    crate::vers::attrapee(t),
                    t.vers.iter().filter(|c| !c.prise).count(),
                );
                let traverses = t.dangers.clone();
                crate::equipage::regler_flotte(d, self, rang, arrivee);
                // Les dangers traversés (D615) : les véhicules arrivent abîmés, jamais détruits.
                let plafond = d.dangers.regles.degats_max_pct;
                for g in &traverses {
                    for v in &mut self.flottes[rang].vaisseaux {
                        if g.degats_pct > 0.0 && v.degats_pct < plafond {
                            v.degats_pct = (v.degats_pct + g.degats_pct).min(plafond);
                        }
                    }
                    let ev = crate::journal::Evenement::DangerTraverse {
                        flotte: rang,
                        sorte: g.sorte.clone(),
                        retard_s: g.retard_s,
                        degats_pct: g.degats_pct,
                    };
                    crate::journal::noter(self, arrivee, ev);
                }
                // Une attaque se raconte par son combat ; la prise en main a ses propres messages.
                if coupee {
                    // La marée a coupé la route (D695) : arrêtée au bord de l'eau, ou prise dedans.
                    let flotte = &self.flottes[rang];
                    let ici = flotte.position_a(arrivee);
                    let prise = !crate::trajets::praticable(ici, self.terrain(d, arrivee));
                    let ev = crate::journal::Evenement::RouteCoupee {
                        flotte: rang,
                        prise,
                    };
                    crate::journal::noter(self, arrivee, ev);
                } else if croquee {
                    // Le ver la raconte (plus bas).
                } else if attaque.is_none() && self.tutoriel >= TUTO_LIBRE {
                    if semes > 0 {
                        let ev = crate::journal::Evenement::VerSeme { flotte: rang };
                        crate::journal::noter(self, arrivee, ev);
                    }
                    let arrivee_ev = crate::journal::Evenement::FlotteArrivee { flotte: rang };
                    crate::journal::noter(self, arrivee, arrivee_ev);
                }
            }
        }
        let mut attaques = Vec::new();
        let mut fronts = Vec::new();
        let mut croquees = Vec::new();
        for (rang, flotte) in self.flottes.iter_mut().enumerate() {
            let fini = matches!(&flotte.trajet,
                Some(t) if t.fin().is_some_and(|f| f <= maintenant));
            if fini {
                if let Some(t) = &flotte.trajet {
                    // Une route coupée par la marée n'arrive pas jusqu'à la ruche (D695).
                    if let Some(ruche) = t.attaque.filter(|_| t.maree.is_none()) {
                        attaques.push((t.arrivee, rang, ruche));
                    }
                    // D861 : partie ravitailler un bastion, elle livre ou dépose en arrivant.
                    if let Some(m) = t
                        .front
                        .filter(|_| t.maree.is_none() && !crate::vers::attrapee(t))
                    {
                        fronts.push((t.fin().unwrap_or(t.arrivee), rang, m));
                    }
                    // Attrapée par un ver (D820) : elle tombe à 0 % et rentre à la base.
                    if crate::vers::attrapee(t) {
                        croquees.push((t.fin().unwrap_or(t.arrivee), rang));
                    }
                }
                flotte.position = flotte.position_a(maintenant);
                flotte.trajet = None;
                self.tutoriel = match self.tutoriel {
                    TUTO_EN_ROUTE_MISSION => TUTO_RECUPERER,
                    TUTO_EN_ROUTE_VILLE => TUTO_LIVRER,
                    etape => etape,
                };
            }
        }
        let base = self.position(d);
        for (instant, rang) in croquees {
            self.flottes[rang].tomber(d, base);
            crate::journal::noter(
                self,
                instant,
                crate::journal::Evenement::VerAttaque { flotte: rang },
            );
        }
        // Arrivée sur une ruche avec l'ordre de l'attaquer (D606) : le combat, à l'heure d'arrivée.
        // Si elle a été détruite entre-temps, ou si plus personne ne peut se battre, la flotte
        // s'arrête simplement là.
        attaques.sort();
        for (instant, rang, ruche) in attaques {
            if !crate::combat::repousse(d, self, ruche, instant)
                && !crate::combat::combattants(d, &self.flottes[rang]).is_empty()
            {
                crate::combat::livrer(d, self, rang, ruche, instant);
            }
        }
        for (instant, rang, m) in fronts {
            let ici = self.flottes[rang].position;
            let depuis = match m.voie {
                crate::front::Voie::Moi => d.carte.bastions.get(m.bastion).map(|b| b.point),
                crate::front::Voie::Superviseur => crate::front::superviseur_proche(d, ici),
                crate::front::Voie::Train => None,
            };
            let arrivee = depuis.filter(|&p| self.flottes[rang].est_a(d, p));
            if let Some(p) = arrivee {
                // Rien à livrer, dépôt plein ou bastion déjà nettoyé : la flotte reste là, le joueur voit sa soute.
                let _ = if m.nettoyer {
                    crate::front::nettoyer(d, self, rang, m.bastion, instant)
                } else {
                    crate::front::livrer(d, self, rang, m.bastion, m.voie, p, instant)
                };
            }
        }
    }

    pub fn niveau(&self, id: IdBatiment) -> u32 {
        self.batiments.get(&id).map(|b| b.niveau).unwrap_or(0)
    }

    /// Le niveau de la base : la somme des niveaux de ses bâtiments (D750, D859).
    pub fn niveau_base(&self) -> u32 {
        self.batiments.values().map(|b| b.niveau).sum()
    }

    pub fn integrite(&self, id: IdBatiment) -> f64 {
        self.batiments
            .get(&id)
            .map(|b| b.integrite)
            .unwrap_or(100.0)
    }

    /// Vrai si ce module est posé dans ce bâtiment (D572).
    pub fn module_pose(&self, batiment: IdBatiment, module: &str) -> bool {
        self.modules
            .get(&batiment)
            .is_some_and(|liste| liste.iter().any(|m| m == module))
    }

    /// Quantité d'un objet dans l'Entrepôt.
    pub fn stock(&self, objet: &str) -> f64 {
        self.entrepot.get(objet).copied().unwrap_or(0.0)
    }

    /// Ajoute (ou retire, si négatif) une quantité à l'Entrepôt ; un stock vide disparaît de la liste.
    pub fn ajouter(&mut self, objet: &str, quantite: f64) {
        let nouveau = self.stock(objet) + quantite;
        if nouveau <= EPSILON {
            self.entrepot.remove(objet);
        } else {
            self.entrepot.insert(objet.to_string(), nouveau);
        }
    }

    /// D2012 (Preda, 28/12) : les moules sont rangés à la Fonderie, dans son onglet Moules : ni place ni case à
    /// l'Entrepôt. Sans Fonderie, ils y restent.
    pub fn range_a_la_fonderie(&self, objet: &str) -> bool {
        objet.starts_with("moule_") && self.installes.contains(&IdBatiment::Fonderie)
    }

    /// Poids total de l'Entrepôt, en kg.
    pub fn poids_entrepot_kg(&self, d: &Donnees) -> f64 {
        // Ce qui est déjà chargé dans une machine ne prend pas de place à l'Entrepôt (D546). D976 : les liquides sont
        // à la Cuve.
        self.entrepot
            .iter()
            .filter(|(objet, _)| {
                d.objet(objet)
                    .is_none_or(|o| o.categorie != "machine" && !o.liquide)
                    && !self.range_a_la_fonderie(objet)
            })
            .map(|(objet, quantite)| quantite * d.poids_kg(objet))
            .sum()
    }

    /// D976 : les liquides de l'Entrepôt, dans la Cuve (un par ligne).
    pub fn liquides_entrepot(&self, d: &Donnees) -> std::collections::BTreeSet<String> {
        self.entrepot
            .iter()
            .filter(|(objet, q)| **q > 1e-9 && d.liquide(objet))
            .map(|(objet, _)| objet.clone())
            .collect()
    }

    /// D976 : le poids des liquides de la Cuve.
    pub fn poids_cuve_kg(&self, d: &Donnees) -> f64 {
        self.entrepot
            .iter()
            .filter(|(objet, _)| d.liquide(objet))
            .map(|(objet, quantite)| quantite * d.poids_kg(objet))
            .sum()
    }

    /// D976 : les liquides commandés, en route vers la Cuve.
    pub fn liquides_attendus(&self, d: &Donnees) -> std::collections::BTreeSet<String> {
        self.commandes
            .iter()
            .filter(|c| c.achat)
            .flat_map(|c| c.articles())
            .filter(|(objet, _)| d.liquide(objet))
            .map(|(objet, _)| objet.to_string())
            .collect()
    }

    pub fn cuve_attendue_kg(&self, d: &Donnees) -> f64 {
        self.commandes
            .iter()
            .filter(|c| c.achat)
            .flat_map(|c| c.articles())
            .filter(|(objet, _)| d.liquide(objet))
            .map(|(objet, quantite)| quantite * d.poids_kg(objet))
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D1148 : une base d'avant la version 15 compte ses lingots en kg : 32 kg font 2 lingots de 16 kg.
    #[test]
    fn les_lingots_passent_a_16_kg() {
        let mut base = EtatBase::neuve(0);
        base.version = 14;
        base.entrepot.insert("lingot_fer".into(), 32.0);
        base.entrepot
            .insert("faconneuse:lingot_cuivre".into(), 16.0);
        base.mettre_a_jour();
        assert_eq!(base.stock("lingot_fer"), 2.0);
        assert_eq!(base.stock("faconneuse:lingot_cuivre"), 1.0);
        assert_eq!(base.version, VERSION_ETAT);
    }

    /// D1439 : les véhicules d'avant reçoivent leur Quai une seule fois ; démonté ensuite, il manque et rien ne part.
    #[test]
    fn les_vehicules_d_avant_recoivent_leur_quai() {
        use crate::flottes::{Vaisseau, ESCOUADE, QUAI};
        let mut base = EtatBase::neuve(0);
        let d = base.donnees();
        let mut fox = Vaisseau::d_usine(d, "buggy");
        assert!(fox.complet(d));
        fox.equipements.retain(|e| e != QUAI);
        assert!(!fox.complet(d));
        base.hangar = vec![fox, Vaisseau::d_usine(d, ESCOUADE)];
        base.entrepot.insert("cargo".into(), 2.0);
        base.version = 24;
        base.mettre_a_jour();
        assert!(base.hangar[0].complet(d));
        assert!(!base.hangar[1].equipements.iter().any(|e| e == QUAI));
        assert_eq!(base.stock(QUAI), 2.0);
        base.hangar[0].equipements.retain(|e| e != QUAI);
        base.mettre_a_jour();
        assert!(!base.hangar[0].complet(d));
    }

    /// D911 : une base d'avant la version 12 voit ses pièces de Centrale d'origine devenir des Gen I, posées ou rangées.
    #[test]
    fn les_pieces_d_origine_deviennent_des_gen_1() {
        let mut base = EtatBase::neuve(0);
        base.version = 11;
        base.centrale.lignes[0] = Ligne::simple(0, 1, 0);
        base.entrepot.insert("pompe_0".into(), 2.0);
        base.entrepot.insert("pompe_1".into(), 1.0);
        base.entrepot.insert("robx_0".into(), 3.0);
        base.mettre_a_jour();
        assert_eq!(base.version, VERSION_ETAT);
        let l = &base.centrale.lignes[0];
        assert_eq!(
            (l.pompes[0], l.chaudieres[0], l.turbines[0]),
            (Some(1), Some(1), Some(1))
        );
        assert_eq!(base.stock("pompe_0"), 0.0);
        assert_eq!(base.stock("pompe_1"), 3.0);
        // Le robot d'entretien n'est pas une pièce de Centrale ; D1323 : il devient un ROBX Gen I.
        assert_eq!(base.stock("robx_0"), 0.0);
        assert_eq!(base.stock("robx_1"), 3.0);
    }

    /// D1475 : le Sonar et l'ancien radar deviennent des Radars Gen I, qui marchent aussi dans un véhicule.
    #[test]
    fn le_sonar_devient_un_radar() {
        let d = donnees();
        let mut base = EtatBase::neuve(0);
        for o in ["sonar", "radar", "radar_perimetre_1"] {
            base.entrepot.insert(o.into(), 1.0);
        }
        let mut v = Vaisseau::d_usine(d, "buggy");
        v.equipements.push(crate::flottes::RADAR.into());
        v.contenus.insert(
            crate::flottes::RADAR.into(),
            [("sonar".to_string(), 1.0)].into(),
        );
        base.hangar.push(v);
        base.mettre_a_jour();
        assert_eq!(base.stock("radar_perimetre_1"), 3.0);
        assert_eq!(base.stock("sonar"), 0.0);
        assert!(base.hangar.last().unwrap().radar());
    }

    /// D1327 : le radar de bord et le Lance-missiles quittent les véhicules : remboursés, leur contenu à l'Entrepôt.
    #[test]
    fn le_radar_de_bord_est_rembourse() {
        let mut base = EtatBase::neuve(0);
        base.version = 17;
        base.tx = 0;
        base.entrepot.insert("veh_radar".into(), 1.0);
        let mut v = Vaisseau::carcasse("buggy");
        v.equipements.push("veh_lance_missiles".into());
        v.contenus.insert(
            "veh_lance_missiles".into(),
            [("missile_assaut_1".to_string(), 2.0)].into(),
        );
        base.hangar.push(v);
        base.mettre_a_jour();
        assert_eq!(base.tx, 3_700);
        assert_eq!(base.stock("veh_radar"), 0.0);
        assert_eq!(base.stock("missile_assaut_1"), 2.0);
        assert!(base
            .hangar
            .last()
            .unwrap()
            .equipements
            .iter()
            .all(|e| e != "veh_lance_missiles"));
    }

    /// D1326 : une base d'avant la version 17 voit ses tourelles contre Sol et contre Air réunies (rangées, posées).
    #[test]
    fn les_tourelles_n_ont_plus_de_cible() {
        let mut base = EtatBase::neuve(0);
        base.version = 16;
        base.entrepot.insert("tourelle_normale_sol_1".into(), 2.0);
        base.entrepot.insert("tourelle_normale_air_1".into(), 3.0);
        base.entrepot
            .insert("faconneuse:tourelle_siege_sol_2".into(), 1.0);
        base.tourelles = vec![
            "tourelle_magique_sol_0".into(),
            "tourelle_percante_air_2".into(),
        ];
        base.mettre_a_jour();
        assert_eq!(base.stock("tourelle_normale_1"), 5.0);
        assert_eq!(base.stock("faconneuse:tourelle_siege_2"), 1.0);
        assert_eq!(
            base.tourelles,
            ["tourelle_magique_0", "tourelle_percante_2"]
        );
    }

    /// D904 : une base d'avant garde ses objets ; ce qui n'existe qu'en Gen II y est ramené. D1630 : les pompes, chaudières,
    /// turbines, ROBX et baies rangés gardent leur génération, elle existe de nouveau.
    #[test]
    fn les_gen_3_a_5_deviennent_des_gen_2() {
        let mut base = EtatBase::neuve(0);
        base.version = 10;
        base.entrepot.insert("pompe_2".into(), 1.0);
        base.entrepot.insert("pompe_5".into(), 2.0);
        base.entrepot.insert("robx_4".into(), 1.0);
        base.entrepot.insert("fusionneur:turbine_3".into(), 3.0);
        base.tourelles = vec!["tourelle_percante_4".into(), "tourelle_magique_0".into()];
        base.centrale.lignes[0].chaudieres = vec![Some(5), Some(1)];
        base.foreuse.robots = vec![3];
        base.commandement.personnel = vec![0, 5];
        base.mettre_a_jour();
        assert_eq!(base.version, VERSION_ETAT);
        assert_eq!(base.stock("pompe_2"), 1.0);
        assert_eq!(base.stock("pompe_5"), 2.0);
        assert_eq!(base.stock("robx_4"), 1.0);
        assert_eq!(base.stock("fusionneur:turbine_3"), 3.0);
        assert_eq!(
            base.tourelles,
            ["tourelle_percante_2", "tourelle_magique_0"]
        );
        assert_eq!(base.centrale.lignes[0].chaudieres, vec![Some(2), Some(1)]);
        assert_eq!(base.foreuse.robots, vec![2]);
        assert_eq!(base.commandement.personnel, vec![0, 2]);
    }

    /// D1557, D1558 : d'une base d'avant, l'Excavation garde les robots loués puis les meilleurs, le reste va à l'Entrepôt ;
    /// un Chantier plein garde sa ligne 1 en fabrication.
    #[test]
    fn les_robots_en_trop_rentrent_a_l_entrepot() {
        use crate::locations::{Location, Loue};
        let avant = || {
            let mut b = EtatBase::neuve(0);
            b.tutoriel = TUTO_LIBRE;
            b.version = 27;
            b.entrepot.clear();
            b.batiments.get_mut(&IdBatiment::Foreuse).unwrap().niveau = 12;
            b.foreuse.robots = vec![1, 1, 1, 2, 1, 4];
            b.foreuse.vidages = vec![0, 3];
            b.foreuse.sources = vec!["sous_sol".into(); 5];
            b.commandement.maintenance = vec![1, 1, 2, 1];
            b
        };
        let mut base = avant();
        base.mettre_a_jour();
        assert_eq!(base.foreuse.robots, vec![4, 2]);
        assert_eq!(base.commandement.maintenance, vec![2, 1, 1]);
        assert_eq!(base.stock("robx_1"), 5.0);
        assert_eq!(base.foreuse.vidages, vec![0]);
        assert_eq!(base.stock("module_vidage"), 1.0);
        assert_eq!(base.foreuse.sources.len(), 2);

        let mut base = avant();
        base.locations = vec![Location {
            loue: Loue::Robot { generation: 1 },
            nombre: 3,
            fin: 1_000,
        }];
        base.modules
            .insert(IdBatiment::Chantier, vec!["presse".into()]);
        base.mettre_a_jour();
        assert_eq!(base.foreuse.robots, vec![1, 1]);
        assert_eq!(base.locations[0].nombre, 2);
        assert_eq!(base.stock("robx_1"), 1.0 + 1.0);
        assert_eq!((base.stock("robx_4"), base.stock("robx_2")), (1.0, 1.0));
        assert_eq!(base.commandement.maintenance, vec![2, 1, 1]);
    }

    /// D1430 : une base pas encore remise à jour garde une Tour de drones ; elle ne compte pas aux points, et n'arrête rien.
    #[test]
    fn un_batiment_retire_ne_compte_pas_aux_points() {
        let mut base = EtatBase::neuve(0);
        let avant = crate::vue::points(&base);
        base.version = 18;
        for id in IdBatiment::RETIRES {
            base.batiments.insert(
                id,
                EtatBatiment {
                    niveau: 4,
                    integrite: 100.0,
                    fin_recharge: 0,
                    corrompu: false,
                },
            );
        }
        assert_eq!(crate::vue::points(&base), avant);
        let _ = crate::vue::grade(&base);
    }

    /// D1328 : la Tour de drones et l'Atelier quittent les bases d'avant ; l'Atelier installé est remboursé.
    #[test]
    fn la_tour_et_l_atelier_quittent_la_colonie() {
        let mut base = EtatBase::neuve(0);
        base.version = 18;
        base.tx = 0;
        for id in IdBatiment::RETIRES {
            base.batiments.insert(
                id,
                EtatBatiment {
                    niveau: 4,
                    integrite: 100.0,
                    fin_recharge: 0,
                    corrompu: false,
                },
            );
        }
        base.installes.push(IdBatiment::AtelierVehicules);
        base.entrepot.insert("tour_drones:drone_espion".into(), 2.0);
        base.mettre_a_jour();
        // D1418 : les drones aussi sont remboursés.
        assert_eq!(base.tx, 3_500);
        assert!(IdBatiment::RETIRES
            .iter()
            .all(|b| !base.batiments.contains_key(b) && !base.installes.contains(b)));
        assert_eq!(base.stock("drone_espion"), 0.0);
    }

    /// D1340 : le Réservoir monté devient une Cuve ; s'il y avait déjà une Cuve, il revient à l'Entrepôt en Cuve.
    #[test]
    fn le_reservoir_devient_la_cuve() {
        let d = crate::donnees::donnees();
        let mut base = EtatBase::neuve(0);
        let mut seul = Vaisseau::d_usine(d, "buggy");
        // Une base d'avant D1450 : pas de Cuve d'usine.
        seul.equipements.retain(|e| e != crate::flottes::CUVE);
        seul.equipements.push("veh_reservoir".into());
        let mut double = seul.clone();
        double.equipements.push("veh_cuve".into());
        base.hangar = vec![seul, double];
        base.entrepot.insert("veh_reservoir".into(), 2.0);
        base.version = 19;
        base.mettre_a_jour();
        assert!(base
            .hangar
            .iter()
            .all(|v| !v.equipements.iter().any(|e| e == "veh_reservoir")
                && v.equipements.iter().filter(|e| *e == "veh_cuve").count() == 1));
        assert_eq!(base.stock("veh_cuve"), 3.0);
        assert_eq!(base.stock("veh_reservoir"), 0.0);
    }

    /// D1450 : les véhicules d'avant reçoivent leur Cuve, une seule ; les unités, non.
    #[test]
    fn les_vehicules_d_avant_recoivent_leur_cuve() {
        use crate::flottes::{CUVE, ESCOUADE};
        let mut base = EtatBase::neuve(0);
        let d = base.donnees();
        let mut fox = Vaisseau::d_usine(d, "buggy");
        let avec = fox.clone();
        fox.equipements.retain(|e| e != CUVE);
        base.hangar = vec![fox, avec, Vaisseau::d_usine(d, ESCOUADE)];
        base.version = 25;
        base.mettre_a_jour();
        let cuves = |v: &Vaisseau| v.equipements.iter().filter(|e| *e == CUVE).count();
        assert_eq!(
            base.hangar.iter().map(cuves).collect::<Vec<_>>(),
            vec![1, 1, 0]
        );
    }

    /// D1403 : un Logisticien sans Gare reçoit son kit ; les autres, rien.
    #[test]
    fn le_logisticien_recoit_le_kit_de_la_gare() {
        let mut base = EtatBase::arrivee(0);
        base.ligue = Some(crate::types::Ligue::Logistic);
        let mut autre = base.clone();
        autre.ligue = None;
        for b in [&mut base, &mut autre] {
            b.version = 20;
            b.mettre_a_jour();
        }
        assert_eq!(base.stock("kit_gare"), 1.0);
        assert_eq!(autre.stock("kit_gare"), 0.0);
    }

    #[test]
    fn la_base_neuve_a_tout_au_niveau_0() {
        let base = EtatBase::neuve(1_000);
        assert_eq!(base.batiments.len(), 22);
        assert!(base.batiments.values().all(|b| b.niveau == 0));
        assert_eq!(base.centrale.lignes.len(), 1);
        assert_eq!(base.centrale.lignes[0].chaudieres, vec![Some(1)]);
        assert_eq!(base.centrale.stock_de(Combustible::Charbon), 1000.0);
        assert_eq!(base.calcule_le, 1_000);
    }

    #[test]
    fn a_l_arrivee_seul_le_commandement_est_la() {
        let base = EtatBase::arrivee(0);
        assert_eq!(base.tx, 0);
        assert_eq!(base.tutoriel, TUTO_TRANSFERER_IA);
        assert!(base.commandement.personnel.is_empty());
        assert_eq!(base.stock("hexatag"), 1.0);
        assert!(base.connecte(IdBatiment::Commandement));
        assert!(!base.connecte(IdBatiment::Centrale));
        assert!(!base.connecte(IdBatiment::Entrepot));
        assert!(base.centrale_eteinte());
        // La base est à 99 % de dommages.
        assert_eq!(base.degats_pct, 99.0);
        assert_eq!(base.integrite(IdBatiment::Entrepot), 100.0);
    }

    #[test]
    fn une_base_d_avant_le_scenario_est_finie() {
        let mut json = serde_json::to_value(EtatBase::neuve(0)).unwrap();
        json.as_object_mut().unwrap().remove("tutoriel");
        json.as_object_mut().unwrap().remove("commandes");
        let relu: EtatBase = serde_json::from_value(json).unwrap();
        assert_eq!(relu.tutoriel, TUTO_FINI);
        assert!(relu.commandes.is_empty());
    }

    #[test]
    fn l_etat_fait_l_aller_retour_en_json() {
        let base = EtatBase::neuve(42);
        let texte = serde_json::to_string(&base).expect("sérialisable");
        let relu: EtatBase = serde_json::from_str(&texte).expect("relisible");
        assert_eq!(base, relu);
    }

    #[test]
    fn ajouter_et_retirer_de_l_entrepot() {
        let mut base = EtatBase::neuve(0);
        base.ajouter("ferrite", 12.5);
        assert_eq!(base.stock("ferrite"), 12.5);
        base.ajouter("ferrite", -12.5);
        assert!(!base.entrepot.contains_key("ferrite"));
    }
}
