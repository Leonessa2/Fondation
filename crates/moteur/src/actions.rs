//! Les actions du joueur sur sa base. Le serveur est l'arbitre : il fait avancer la base jusqu'à
//! « maintenant », applique l'action si elle est permise, sinon répond par un [`Refus`].
//!
//! Une action refusée ne change rien à l'état.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::batiments;
use crate::bilan;
use crate::donnees::{objet_equipement, Donnees, Point, SOUS_SOL};
use crate::etat::*;
use crate::flottes::{self, Flotte, Vaisseau};
use crate::stockage;
use crate::temps;
use crate::trajets;
use crate::types::{Combustible, IdBatiment, Ligue, Mode, Outil, Piece};

mod ateliers;
mod bastions;
mod colonie;
mod commerce;
mod deplacements;
mod energie;
mod excavation;
mod hangar;
mod refus;
mod tranchees;
mod tutoriel;

pub use hangar::{pieces_utiles, plein_complet};
pub use refus::Refus;
pub use tranchees::OrdreTranchees;

/// Ce que le joueur peut demander.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Action {
    /// Monter un bâtiment d'un niveau (immédiat, puis recharge : D301).
    Ameliorer {
        batiment: IdBatiment,
    },
    /// Descendre un bâtiment d'un niveau (rend 80 % des TX du dernier niveau).
    Retrograder {
        batiment: IdBatiment,
    },

    /// Poser (ou remplacer) un équipement de l'Entrepôt sur une ligne de la Centrale, à un
    /// emplacement de l'étage de la pièce (0 = le premier, D578).
    PoserEquipement {
        ligne: usize,
        piece: Piece,
        #[serde(default)]
        place: usize,
        generation: u8,
    },
    RetirerEquipement {
        ligne: usize,
        piece: Piece,
        #[serde(default)]
        place: usize,
    },
    /// Ordre des combustibles d'une seule ligne (aucun = elle suit les réglages généraux).
    CombustiblesLigne {
        ligne: usize,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        ordre: Option<Vec<Combustible>>,
    },
    PoserOutil {
        emplacement: usize,
        outil: Outil,
    },
    RetirerOutil {
        emplacement: usize,
    },
    /// Verser du combustible de l'Entrepôt dans la Centrale (au plus `kg`).
    AjouterCombustible {
        combustible: Combustible,
        kg: f64,
    },
    /// Remettre tout le stock d'un combustible à l'Entrepôt.
    RetirerCombustible {
        combustible: Combustible,
    },
    /// Réglages généraux : l'ordre des combustibles des lignes qui n'ont pas le leur.
    OrdreCombustibles {
        ordre: Vec<Combustible>,
    },
    /// Valider un réglage de puissance (verrouillé 5 min ensuite : D323).
    ReglerPuissance {
        mode: Mode,
        charge_pct: u32,
    },
    /// D906 : la part de l'abonnement (« eau » en m³/h, « gaz » en kg/h) réservée à une ligne ; ramenée à ce que
    /// l'abonnement laisse après les autres lignes.
    AllouerAbonnement {
        ligne: usize,
        reseau: String,
        quantite: f64,
    },
    /// D905 : arrêter les pompes d'une ligne (elle ne prend que l'eau de l'abonnement), ou les remettre en marche.
    ArreterPompes {
        ligne: usize,
        arretees: bool,
    },
    /// D907 : couper le combustible chargé des chaudières d'une ligne (seul le gaz de l'abonnement), ou le rouvrir.
    CouperCombustible {
        ligne: usize,
        coupe: bool,
    },
    /// D917 : activer ou désactiver l'abonnement eau d'une ligne.
    CouperAbonnementEau {
        ligne: usize,
        coupe: bool,
    },
    /// D916 : choisir la nappe phréatique où aspirent les pompes d'une ligne.
    ChoisirNappe {
        ligne: usize,
        nappe: u8,
    },
    /// Réparer la Centrale chez Linoi Repair.
    ReparerCentrale,

    /// Poser un ROBX de l'Entrepôt dans la Foreuse.
    PoserRobot {
        generation: u8,
    },
    RetirerRobot {
        position: usize,
    },
    /// Poser une baie de calcul de l'Entrepôt au Commandement.
    PoserBaie {
        generation: u8,
    },
    RetirerBaie {
        position: usize,
    },
    /// Affecter un androïde de l'Entrepôt au Commandement.
    PoserAndroide {
        generation: u8,
    },
    RetirerAndroide {
        position: usize,
    },

    /// Activer un vaisseau : il passe de l'Entrepôt au hangar du Spatioport (D537).
    ActiverVaisseau {
        objet: String,
    },
    /// Désactiver un vaisseau : il quitte le Spatioport pour l'Entrepôt.
    DesactiverVaisseau {
        position: usize,
    },

    /// Faire entrer un vaisseau du hangar dans une flotte (D544).
    FormerFlotte {
        flotte: usize,
        position: usize,
    },
    /// Renvoyer un vaisseau d'une flotte au hangar.
    RendreVaisseau {
        flotte: usize,
        position: usize,
    },
    /// D1475 : à la base, mettre le véhicule `hangar` du Spatioport à la place du véhicule `position` d'une flotte.
    EchangerVaisseau {
        flotte: usize,
        position: usize,
        hangar: usize,
    },
    /// Au Quai, charger un objet de l'Entrepôt dans la soute d'une flotte posée à la base (D545).
    ChargerSoute {
        flotte: usize,
        objet: String,
        quantite: f64,
        /// D1424 : dans le stockage de ce véhicule ; absent : le jeu choisit celui qui a la place.
        #[serde(default)]
        #[ts(optional)]
        position: Option<usize>,
    },
    /// D1424 : passer une quantité du stockage d'un véhicule à celui d'un autre de la même flotte, arrêtée.
    PasserStock {
        flotte: usize,
        de: usize,
        vers: usize,
        objet: String,
        quantite: f64,
    },
    /// Installer un équipement de la soute dans un véhicule de la flotte, ou le démonter.
    MonterEquipement {
        flotte: usize,
        position: usize,
        objet: String,
    },
    /// Sortir un objet du stockage d'un équipement, vers la soute (D546).
    RetirerContenu {
        flotte: usize,
        position: usize,
        equipement: String,
        objet: String,
    },
    /// D968 : passer un objet du stockage d'un véhicule à celui d'un autre véhicule de la même flotte, arrêtée, sans
    /// passer par la soute (il se range dans le premier équipement du véhicule `vers` qui l'accepte et a la place).
    TransfererContenu {
        flotte: usize,
        position: usize,
        equipement: String,
        objet: String,
        vers: usize,
    },
    DemonterEquipement {
        flotte: usize,
        position: usize,
        objet: String,
    },
    /// D1607 : en un geste, un atelier (Chantier, Assembleuse, Constructeur) change de plan, rend les matières de l'ancien et
    /// charge celles du nouveau depuis l'Entrepôt, puis fabrique.
    LancerAtelier {
        batiment: IdBatiment,
        recette: String,
        quantite: u32,
        /// À la suite de la commande en cours, dans la file de l'atelier.
        #[serde(default)]
        ensuite: bool,
    },
    /// D1613 : lancer un produit et tout ce qu'il demande : chaque atelier reçoit sa part, dans l'ordre.
    LancerChaine {
        batiment: IdBatiment,
        recette: String,
        quantite: u32,
    },
    /// D1618 : refaire les pièces que des commandes attendent et que plus rien ne prépare.
    CompleterChaine,
    /// D1616 : livrer la commande de cet objet qu'une compagnie a passée.
    LivrerCommandeJour {
        objet: String,
    },
    /// D1607 : retirer une commande qui attend dans la file d'un atelier.
    RetirerCommande {
        batiment: IdBatiment,
        rang: usize,
    },
    /// D1611 : garder `stock` de cet objet à l'Entrepôt (zéro : ne plus s'en occuper) ; l'atelier a son Bras chargeur.
    GarderEnStock {
        batiment: IdBatiment,
        recette: String,
        stock: u32,
    },
    /// D1606 : poser un kit à niveau de l'Entrepôt sur un véhicule à la base : son emplacement passe au niveau du kit.
    PoserKit {
        flotte: usize,
        position: usize,
        kit: String,
    },
    /// D1606 : fusionner des kits de l'Entrepôt (« kit_soute ») en un kit du niveau voulu.
    FusionnerKits {
        kit: String,
        niveau: u32,
    },
    /// Améliorer un équipement monté, ou la soute (« soute »), d'un véhicule à la base (D547).
    AmeliorerEquipement {
        flotte: usize,
        position: usize,
        equipement: String,
    },
    /// Envoyer une flotte vers un point de la carte, par le meilleur chemin.
    Deplacer {
        flotte: usize,
        x: f64,
        y: f64,
    },
    Arreter {
        flotte: usize,
    },
    /// Charger la marchandise de la mission, sur place ; puis la livrer.
    Recuperer {
        flotte: usize,
    },
    Livrer {
        flotte: usize,
    },
    /// Acheter en Métropole et charger dans la soute : pas de livraison à payer.
    AcheterSurPlace {
        flotte: usize,
        objet: String,
        quantite: f64,
    },
    /// D1197 : donner un nom à un véhicule d'une flotte (vide : il reprend celui de son modèle).
    RenommerVaisseau {
        flotte: usize,
        position: usize,
        nom: String,
    },
    /// Décharger la soute à la base. D976 : hors prise en main, les liquides restent au Réservoir.
    Decharger {
        flotte: usize,
    },
    /// D1196 : au Quai, décharger une quantité d'un objet de la soute d'une flotte posée à la base : un objet physique à
    /// l'Entrepôt, un liquide (eau, carburant) de son Réservoir à la Cuve.
    DechargerObjet {
        flotte: usize,
        objet: String,
        quantite: f64,
        /// D1424 : du stockage de ce véhicule ; absent : de toute la flotte.
        #[serde(default)]
        #[ts(optional)]
        position: Option<usize>,
    },
    /// D1747 : garder ce qu'un allié a déposé au Quai : un objet, ou tout. Le refuser passe par le serveur.
    GarderDepot {
        /// La base du donneur (`Depot::base`).
        base: String,
        #[serde(default)]
        #[ts(optional)]
        objet: Option<String>,
    },
    /// D989 : passer l'Iris vers une Métropole d'une autre planète.
    FranchirIris {
        flotte: usize,
        ville: String,
    },
    /// D989 : revenir par l'Iris depuis une escale.
    RentrerIris {
        flotte: usize,
    },
    /// D989 : acheter une roche à une mine industrielle, avec une flotte arrêtée devant.
    AcheterMine {
        flotte: usize,
        mine: String,
        objet: String,
        quantite: f64,
    },
    /// D988 : lancer une recherche (profondeur de l'Excavation, nappe de la Centrale).
    Rechercher {
        recherche: String,
        /// D2022 : acheter à la Coop Minière les robots ouvriers qui manquent ; ils restent à la base.
        #[serde(default)]
        acheter: bool,
    },
    /// D1651 : prendre les commandes du mécha : il descend dans l'étage en chantier.
    DescendreMecha,
    /// D1651 : le mécha rapporte ce qu'il a à bord ; avec `fini`, il se range.
    RemonterMecha {
        remontee: crate::excavation::Remontee,
    },
    /// D1651 : monter un équipement du mécha, ou le ranger en réserve.
    MonterMecha {
        equipement: u32,
        monte: bool,
        /// D1652 : l'équipement qui lui laisse sa place.
        #[serde(default)]
        #[ts(optional)]
        remplace: Option<u32>,
    },
    /// D1652 : monter un équipement du mécha pris à l'Entrepôt.
    EquiperMecha {
        objet: String,
        #[serde(default)]
        #[ts(optional)]
        remplace: Option<u32>,
    },
    /// D1652 : passer le mécha sur un autre châssis, pris à l'Entrepôt.
    ChangerChassis {
        objet: String,
    },
    /// D1651 : un niveau de plus à un équipement du mécha.
    AmeliorerMecha {
        equipement: u32,
    },
    /// D987 : changer `montant` de la monnaie `de` (une planète ou « px ») en `vers`, à la Capitale ou à sa Bourse.
    Changer {
        de: String,
        vers: String,
        #[ts(type = "number")]
        montant: i64,
        bourse: bool,
    },
    /// D985 : emprunter à Floresance `montant` TX ; D1191 : au taux du jour, sans échéance.
    EmprunterFloresance {
        #[ts(type = "number")]
        montant: i64,
    },
    /// D985 : le prêt de départ de la prise en main, chez Floresance.
    EmprunterDepart,
    /// D985 : rembourser à la main `tx` TX du prêt de rang `pret`.
    Rembourser {
        pret: usize,
        #[ts(type = "number")]
        tx: i64,
    },
    /// D983 : acheter des actions à la Bourse.
    AcheterActions {
        planete: String,
        compagnie: String,
        nombre: u32,
    },
    /// D983 : vendre des actions à la Bourse.
    VendreActions {
        planete: String,
        compagnie: String,
        nombre: u32,
    },
    /// D1850 : faire passer des actions d'une planète à une autre.
    PasserActions {
        planete: String,
        vers: String,
        compagnie: String,
        nombre: u32,
    },
    /// D1851 : laisser un ordre attendre son prix (acheter à `limite` ou moins, vendre à `limite` ou plus).
    PoserOrdre {
        achat: bool,
        planete: String,
        compagnie: String,
        nombre: u32,
        limite: f64,
    },
    /// D1851 : retirer un ordre en attente.
    RetirerOrdre {
        numero: u32,
    },
    /// D981 : déployer la station de la flotte (arrêtée) : elle sert, mais ne bouge plus.
    DeployerStation {
        flotte: usize,
    },
    /// D981 : replier la station pour la déplacer.
    ReplierStation {
        flotte: usize,
    },
    /// D1460 : laisser à une garnison de l'État les rations d'une flotte arrêtée devant.
    LivrerRations {
        flotte: usize,
        /// `bastion:3`, `metropole:x`, `capitale`.
        structure: String,
    },
    /// D1820 : poser sur une structure de l'État les missiles contre-mesure d'une flotte arrêtée devant.
    InstallerContremesures {
        flotte: usize,
        /// `bastion:3`, `superviseur:1`, `metropole:x`, `capitale`, `infra:barrage_1`.
        structure: String,
    },
    /// D1461 : mettre en vente un objet de la soute de ma station marchande, à ce prix par unité ; sans prix, le retirer.
    FixerPrix {
        flotte: usize,
        objet: String,
        #[serde(default)]
        prix: Option<f64>,
        monnaie: String,
    },
    /// D976, D2017 : le plein complet d'une flotte à la base : carburant, munitions, rations, pris à l'Entrepôt.
    RemplirReservoir {
        flotte: usize,
    },
    /// D2038 : à la base, monter en un geste ce qui manque à un véhicule pour partir et pour tirer (`VueBase::utiles`), puis
    /// son plein complet.
    EquiperVehicule {
        flotte: usize,
        position: usize,
    },
    /// D1812 : la flotte arrêtée laisse là un Radar de sa soute : une plateforme de surveillance (les Supports).
    PoserPlateforme {
        flotte: usize,
    },
    /// D1814 : la flotte, arrêtée loin de la base, appelle un Logistic, ou retire son appel.
    AppelerDepannage {
        flotte: usize,
        oui: bool,
    },
    /// D1862 : cette flotte du Support s'offre pour escorter un train, pour cette part de sa paie (aucune : elle ne s'offre plus).
    ProposerEscorte {
        flotte: usize,
        #[serde(default)]
        part_pct: Option<f64>,
    },
    /// D1861 : ce Logistic prend de nouveaux clients pour l'entretien de leurs flottes, ou n'en prend plus.
    OuvrirEntretien {
        oui: bool,
    },
    /// D1865 : ce Trader prend l'argent des colons, ou n'en prend plus.
    OuvrirPlacements {
        oui: bool,
    },
    /// D1860 : la flotte d'un Logistic remet en route un convoi de l'État en panne.
    DepannerConvoi {
        flotte: usize,
        #[ts(type = "number")]
        convoi: i64,
    },
    /// D1871 : remonter la pièce de l'étape de quête avec ce qu'il y a à l'Entrepôt.
    RemonterPiece,
    /// Récupérer le point d'intérêt où la flotte est arrêtée (D611) : son contenu va en soute.
    RecupererInteret {
        flotte: usize,
        numero: u32,
    },
    /// Sauter vers une Métropole d'une autre planète (D598) : la flotte vole, le carburant est
    /// pris dans sa soute ; arrivée, elle y est en escale.
    Sauter {
        flotte: usize,
        ville: String,
        /// Ignorée depuis D852 : la flotte se pose au hasard sur la planète (avant : la zone des étrangers, D288).
        #[serde(default)]
        #[ts(optional)]
        zone: Option<u8>,
    },
    /// En escale, vendre au Sellr de la ville tout ce qu'il rachète dans la soute (D598). D630 : aussi
    /// pour une flotte arrêtée dans une Métropole de sa planète, chez l'acheteur de cette ville.
    VendreEscale {
        flotte: usize,
    },
    /// Déposer les survivants de la soute dans la Métropole où la flotte est arrêtée (D636) : la
    /// Métropole paie une prime par survivant.
    DeposerSurvivants {
        flotte: usize,
    },
    /// D1873, D1876 : arrêter d'extraire ou de réparer : la flotte garde ce qui est fait et peut repartir.
    ArreterOuvrage {
        flotte: usize,
    },
    /// D1875 : partir attendre ce fugitif à la première halte que la flotte atteint avant lui.
    Intercepter {
        flotte: usize,
        butin: String,
    },
    /// D1875 : livrer un fugitif à une Métropole ou à la Capitale, contre la prime.
    LivrerFugitif {
        flotte: usize,
    },
    /// Acheter au camp de marché noir où la flotte est arrêtée (D638).
    AcheterCamp {
        flotte: usize,
        camp: String,
        objet: String,
        quantite: f64,
    },
    /// Jeter les déchets de la soute dans la nature, loin de la base et des villes (D640).
    Jeter {
        flotte: usize,
    },
    /// D1438 (Preda, 21/12 : « pouvoir cliquer sur les items dans mon stockage pour décider de quoi jeter et en combien de
    /// quantité ») : jeter une quantité d'un objet de la soute ; il est perdu.
    JeterObjet {
        flotte: usize,
        objet: String,
        quantite: f64,
        /// Du stockage de ce véhicule ; absent : de toute la flotte.
        #[serde(default)]
        #[ts(optional)]
        position: Option<usize>,
    },
    /// Charger de l'eau dans une Métropole pendant une Tempête solaire, gratuitement (D827).
    ChargerEau {
        flotte: usize,
    },
    /// Jeter l'eau de la soute sur un feu de la Tempête solaire, au bord duquel la flotte est arrêtée (D827).
    Eteindre {
        flotte: usize,
        feu: String,
    },
    /// Dénoncer un camp de marché noir à la Capitale, contre une prime (D638).
    DenoncerCamp {
        camp: String,
    },
    /// Faire enlever ses déchets par le Centre de recyclage, facture à l'appui (D664) : ceux de
    /// l'Entrepôt (`None`, course payée) ou ceux d'une flotte arrêtée dans une Métropole.
    EnleverDechets {
        flotte: Option<usize>,
    },
    /// D1152 : répartir le chargement de la flotte pour que le plus lent aille le plus vite possible (remplace le réglage
    /// D671 du carburant). En route, la flotte repart du point où elle est, à sa nouvelle vitesse.
    RepartirChargement {
        flotte: usize,
        actif: bool,
    },
    /// Effacer son casier au camp de marché noir où la flotte est arrêtée (D656).
    EffacerCasier {
        flotte: usize,
        camp: String,
    },
    /// En escale, rentrer à la base par un nouveau saut (D598).
    RentrerSaut {
        flotte: usize,
    },
    /// D2032 : en route, passer au large des groupes de l'Essaim repérés, vers le même but.
    Contourner {
        flotte: usize,
    },
    /// D1420 : partir couper la route d'une horde en marche ; la flotte l'attend sur son chemin et la combat.
    IntercepterHorde {
        flotte: usize,
        #[ts(type = "number")]
        horde: i64,
    },
    /// Attaquer la ruche de l'Essaim où la flotte est arrêtée (D603).
    Attaquer {
        flotte: usize,
        ruche: usize,
    },
    /// Envoyer une flotte attaquer une ruche : elle s'y rend et combat en arrivant (D606).
    AllerAttaquer {
        flotte: usize,
        ruche: usize,
    },
    /// D861 : livrer au bastion où la flotte est arrêtée les munitions, le carburant et les plaques de sa soute.
    RavitaillerBastion {
        flotte: usize,
        bastion: usize,
    },
    /// D861 : déposer au Superviseur où la flotte est arrêtée ce qu'elle porte pour un bastion ; le convoi de
    /// l'Intendance l'emporte à heure fixe (le confort : une taxe sur la prime).
    DeposerBastion {
        flotte: usize,
        bastion: usize,
    },
    /// D861 : envoyer une flotte ravitailler un bastion, elle-même (`moi`) ou par le Superviseur le plus proche ;
    /// elle livre ou dépose en arrivant.
    AllerRavitailler {
        flotte: usize,
        bastion: usize,
        voie: crate::front::Voie,
    },
    /// D862 : une flotte armée arrêtée à un bastion infecté le nettoie.
    NettoyerBastion {
        flotte: usize,
        bastion: usize,
    },
    /// D862 : envoyer une flotte armée nettoyer un bastion infecté ; elle le nettoie en arrivant.
    AllerNettoyer {
        flotte: usize,
        bastion: usize,
    },
    /// Allumer ou couper la compétence d'un équipier (D609). En route, la flotte repart du point où
    /// elle est, à sa nouvelle vitesse.
    Equipage {
        equipier: String,
        actif: bool,
    },
    /// Réparer les véhicules d'une flotte, à la base (D604).
    ReparerVehicules {
        flotte: usize,
    },
    /// D1365 : répondre à un choix de la prise en main.
    Choisir {
        choix: String,
        option: String,
    },
    /// D1537 : répondre à l'imprévu de la colonie.
    RepondreIncident {
        incident: String,
        option: String,
    },
    /// Faire remorquer jusqu'à la base une flotte prise par la marée (D695).
    Remorquer {
        flotte: usize,
    },

    /// Poser une tourelle de l'Entrepôt au Périmètre.
    /// D841 : une tourelle (son objet : famille, catégorie, génération).
    PoserTourelle {
        objet: String,
        /// D1548 : la ligne du Périmètre où la mettre (aucune : la première qui a de la place).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        ligne: Option<usize>,
    },
    RetirerTourelle {
        position: usize,
    },
    /// D2052 : s'absenter tant de jours, à l'abri des autres joueurs ; rentrer plus tôt.
    PartirEnVacances {
        #[ts(type = "number")]
        jours: i64,
    },
    RentrerDeVacances,
    /// Allumer ou éteindre le bouclier dôme du Périmètre (D627).
    Bouclier {
        actif: bool,
    },
    /// D1817 : armer ou désarmer le système contre-mesure du Périmètre, le ravitailler depuis l'Entrepôt, ou l'y vider.
    ArmerContremesures {
        actif: bool,
    },
    ChargerContremesures {
        objet: String,
        quantite: usize,
    },
    RetirerContremesures {
        objet: String,
        quantite: usize,
    },
    /// D1525 : présenter un montage à une épreuve de l'Ordre des Bénédictrices.
    PresenterEpreuve {
        piece: String,
        montage: crate::faconneuse::MontageLigne,
    },
    /// D1549 : présenter une réponse à l'épreuve de la semaine de sa ligue.
    PresenterEpreuveLigue {
        reponse: crate::epreuves_ligue::Reponse,
    },
    /// D974 : poser un générateur de bouclier de l'Entrepôt dans le Dôme, ou l'y reprendre.
    PoserGenerateur {
        objet: String,
    },
    RetirerGenerateur {
        position: usize,
    },
    /// D1189 : poser un radar de l'Entrepôt dans le Périmètre (celui qui y était retourne à l'Entrepôt), ou l'y reprendre.
    PoserRadar {
        objet: String,
    },
    RetirerRadar,
    /// Charger du minerai brut dans la Raffinerie (au plus `kg`).
    ChargerRaffinerie {
        kg: f64,
    },
    /// Donner des scories de l'Entrepôt au Recycleur (au plus `kg`) : elles vont dans son stockage
    /// (D552).
    ChargerRecycleur {
        kg: f64,
    },
    /// Le Recycleur se sert lui-même dans les scories de l'Entrepôt, ou non (D552). Il lui faut le
    /// bras chargeur (D572).
    RecyclageAuto {
        actif: bool,
    },
    /// Charger un objet de l'Entrepôt dans le stockage d'un bâtiment de production, pour ses lignes
    /// (D572) : Raffinerie (minerai brut, roches), Fonderie, Façonneuse, Chantier (ingrédients de
    /// ses recettes), Recycleur (déchets), Fusionneur (équipements à génération).
    Charger {
        batiment: IdBatiment,
        objet: String,
        quantite: f64,
    },
    /// D1105 : charger dans la Raffinerie toutes les roches de l'Entrepôt, dans l'ordre de l'Entrepôt, tant que son
    /// stockage a de la place.
    ChargerMinerai,
    /// D1435 : charger au Périmètre les munitions de ses tourelles, tout ce que l'Entrepôt en a.
    ChargerMunitions,
    /// D1100 : placer une matière chargée dans la Raffinerie au rang `rang` de sa file (0 : la première).
    OrdonnerRaffinerie {
        objet: String,
        rang: usize,
    },
    /// Vider le stockage d'un bâtiment de production vers l'Entrepôt (D572) ; D1475 : ou seulement son Entrée ou sa Sortie ;
    /// D2024 : ou un seul objet.
    Vider {
        batiment: IdBatiment,
        #[serde(default)]
        partie: Option<stockage::Partie>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        objet: Option<String>,
    },
    /// D855 : installer le bâtiment d'un kit de l'Entrepôt, s'il reste une place de bâtiment.
    InstallerBatiment {
        objet: String,
    },
    /// D855 : désinstaller un bâtiment en kit, au niveau 0 et vide ; le kit revient à l'Entrepôt.
    DesinstallerBatiment {
        batiment: IdBatiment,
    },
    /// Poser un module de l'Entrepôt dans un bâtiment (D572) : la presse au Chantier, le bras
    /// chargeur au Recycleur.
    PoserModule {
        batiment: IdBatiment,
        objet: String,
    },
    RetirerModule {
        batiment: IdBatiment,
        objet: String,
    },
    /// D945 : mettre en service la locomotive et des wagons de l'Entrepôt (ligue Logistic).
    MettreTrainEnService {
        wagons: u32,
    },
    /// D945 : atteler ou dételer des wagons, le train à l'arrêt.
    AttelerWagons {
        wagons: u32,
    },
    /// D945 : retirer le train du service, vers l'Entrepôt.
    RangerTrain,
    /// D951 : monter une tourelle de l'Entrepôt sur le train à l'arrêt.
    MonterTourelleTrain {
        objet: String,
    },
    /// D951 : démonter une tourelle du train à l'arrêt, vers l'Entrepôt.
    DemonterTourelleTrain {
        position: usize,
    },
    /// D952 : régler les munitions à bord du train à l'arrêt (prises à l'Entrepôt ou rendues).
    MunitionsTrain {
        objet: String,
        kg: f64,
    },
    /// D946 : le train ravitaille un bastion depuis l'Entrepôt (ligue Logistic).
    RavitaillerBastionTrain {
        bastion: usize,
        munitions_kg: f64,
        carburant_kg: f64,
        plaques: f64,
    },
    /// D2061 : un ordre du chantier des tranchées.
    Tranchees {
        #[serde(flatten)]
        ordre: OrdreTranchees,
    },
    /// D1548 : poser un module de tir de l'Entrepôt sur une ligne du Périmètre (celui qui y était y revient).
    PoserModuleTir {
        ligne: usize,
        objet: String,
    },
    /// D1548 : retirer le module de tir d'une ligne vers l'Entrepôt.
    RetirerModuleTir {
        ligne: usize,
    },
    /// D943 : poser un module de ligne de l'Entrepôt (vidage : Excavation ; ravitaillement : Centrale).
    PoserModuleLigne {
        batiment: IdBatiment,
        ligne: usize,
    },
    /// D943 : retirer le module d'une ligne vers l'Entrepôt.
    RetirerModuleLigne {
        batiment: IdBatiment,
        ligne: usize,
    },
    /// D943 : régler le module de ravitaillement d'une ligne de la Centrale : son seuil (en % de la capacité) et ce
    /// qu'il apporte à chaque fois (aucun : jusqu'à pleine capacité).
    ReglerRavitaillement {
        ligne: usize,
        seuil_pct: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        quantite_kg: Option<f64>,
    },
    /// Fusionner des équipements chargés dans le Fusionneur (D572) : « nombre » objets de génération
    /// n donnent un objet de génération n + « saut ». `fois` : combien de fusions d'un coup.
    Fusionner {
        objet: String,
        fois: u32,
    },
    /// Choisir le plan de la ligne du Fusionneur (D628) : l'équipement de départ.
    ChoisirPlanFusion {
        objet: String,
    },

    /// D1124 : sauvegarder le montage d'une ligne de la Façonneuse (D342) ; le moteur rejoue ses 12 coulées.
    SauvegarderLigne {
        ligne: u8,
        montage: crate::faconneuse::MontageLigne,
    },

    /// D1610 : mettre un plan au carnet de la Façonneuse, sans toucher aux lignes.
    SauvegarderPlan {
        montage: crate::faconneuse::MontageLigne,
    },

    /// D1628 : sauvegarder le plan de montage d'un objet du Constructeur.
    SauvegarderMontage {
        recette: String,
        plan: crate::montages::PlanMontage,
    },

    /// D1632 : sauvegarder le programme des bras de l'Assembleuse pour une recette ; le moteur rejoue son prototype.
    SauvegarderProgramme {
        recette: String,
        programme: crate::programmes::Programme,
    },

    /// D1636 : rendre le prototype d'une commande spéciale.
    RendreSpeciale {
        commande: String,
        prototype: crate::speciales::Prototype,
    },

    /// D1433 : goûter un plat à la Cuisine : le carnet garde ce que donne chaque combinaison.
    GouterPlat {
        montage: crate::cuisine::MontageCuisine,
    },
    /// D1433 : la recette que suit la ligne `ligne` de la Cuisine (trouvée au plan de travail, ou reprise du livre).
    SauvegarderCuisine {
        ligne: u8,
        montage: crate::cuisine::MontageCuisine,
    },
    /// D1433 : lancer des fournées sur une ligne de la Cuisine.
    LancerCuisine {
        ligne: u8,
        fournees: u32,
    },

    /// D1183 (Preda, 18/12, Q-K211 : « les lignes produisent en même temps si le joueur le décide, mais cela coûte des
    /// MW et du CPU ») : faire tourner la ligne sauvegardée `ligne` de la Façonneuse en même temps que la principale,
    /// jusqu'à `quantite` pièces (aucune : sans fin) ; `marche` faux : l'arrêter.
    FaireTournerLigne {
        ligne: u8,
        marche: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        quantite: Option<u32>,
    },

    /// Choisir le plan de la Fonderie, de la Façonneuse ou du Chantier (aucun = arrêt) et le nombre
    /// à fabriquer (D572 ; aucun : sans fin). D1124 : à la Façonneuse, `ligne:N` produit avec la ligne N sauvegardée.
    ChoisirRecette {
        batiment: IdBatiment,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        recette: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        quantite: Option<u32>,
    },

    /// Acheter à la Métropole (kg si vrac, sinon unités entières). Le cargo part de `ville`, ou de la
    /// Métropole favorite (D553).
    Acheter {
        objet: String,
        quantite: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        ville: Option<String>,
    },
    /// Vendre à une compagnie d'une Métropole.
    Vendre {
        objet: String,
        quantite: f64,
        compagnie: String,
    },
    /// Vendre plusieurs objets en un lot à l'acheteur d'une Métropole (D571) : un seul cargo, une
    /// seule course, la taxe sur le total.
    VendreLot {
        compagnie: String,
        articles: Vec<Materiau>,
    },
    /// Commander le panier d'une enseigne (D574) : plusieurs articles payés à la commande et livrés
    /// par un seul cargo, depuis `ville` ou la Métropole favorite.
    CommanderPanier {
        compagnie: String,
        articles: Vec<Materiau>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        ville: Option<String>,
    },
    /// Choisir la Métropole favorite : celle qui s'ouvre d'un clic (D539).
    ChoisirMetropole {
        ville: String,
    },
    /// Adhérer à une ligue à la Chambre de Commerce (D584) : en jeu libre, une fois tous les 7 jours.
    RejoindreLigue {
        ligue: Ligue,
    },
    /// Prendre (ou prolonger) un contrat avec l'acheteur d'une Métropole : plus de course (D554).
    SouscrireContrat {
        compagnie: String,
    },
    /// Contribuer à un chantier planétaire de la Capitale, en TX et en pièces de l'Entrepôt (D651).
    ContribuerChantier {
        chantier: String,
        #[ts(type = "number")]
        tx: i64,
        quantite: f64,
    },
    /// S'abonner une semaine (ou prolonger) à un réseau de la Capitale (D697).
    AbonnerReseau {
        reseau: String,
    },
    /// Signer un contrat de défense temporaire avec Open Security (D647).
    ContratSecurite {
        contrat: String,
    },
    /// Choisir le combustible du plein automatique de LePlein, ou l'arrêter (D644).
    PleinAutomatique {
        combustible: Option<String>,
    },

    /// Marquer une mission sur la carte (D541). Elle reste ouverte à tous.
    SuivreMission {
        mission: String,
    },

    /// Passer la prise en main (D525) : tous les bâtiments sont connectés d'un coup.
    PasserTutoriel,
    /// Prise en main : transférer l'IA de l'Hexatag dans le Commandement (D529).
    TransfererIa,
    /// Prise en main : le joueur a ouvert la page ou le panneau que l'IA lui a montré.
    Visiter {
        lieu: LieuVisite,
    },
    /// Prise en main : rallumer la Centrale.
    AllumerCentrale,
    /// Prise en main : réactiver un bâtiment que l'IA vient de rebrancher (Quai, Foreuse, Spatioport).
    Relancer {
        batiment: IdBatiment,
    },
    /// Commander à Repair la réparation de `points` points de dégâts : son vaisseau occupe un Quai.
    CommanderRepair {
        points: u32,
    },
    /// Affecter un robot de l'Entrepôt à l'équipe de maintenance du Chantier (D572) : un ROBX de la génération
    /// donnée (aucune : Gen I, D1323).
    AffecterMaintenance {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        generation: Option<u8>,
    },
    /// Donner à l'équipe de maintenance l'ordre de réparer la base.
    ReparerBase,
    /// Renvoyer le dernier robot de l'équipe de maintenance dans l'Entrepôt.
    RetirerMaintenance,
    /// Vider le stockage de la Foreuse vers l'Entrepôt (D533).
    ViderForeuse,
    /// Changer la source d'une ligne de l'Excavation (D548), et D993 sa profondeur (en m ; aucune : la moins
    /// profonde).
    ChoisirSource {
        ligne: usize,
        source: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        profondeur: Option<u32>,
    },
    /// D1625 : mettre de côté les matériaux du prochain niveau d'un bâtiment, et lancer ce qui manque.
    PreparerAmelioration {
        batiment: IdBatiment,
    },
    /// D1625 : y renoncer : ils retournent à l'Entrepôt.
    AbandonnerPreparation {
        batiment: IdBatiment,
    },
    /// D1624 : répartir toutes les lignes du sous-sol entre les profondeurs ouvertes, au mieux de leurs plafonds.
    RepartirProfondeurs,
    /// Livrer la commande du jour de la Capitale (D750, D751) : en entier, tous ses minerais dans un seul
    /// cargo. Le premier colon qui la livre la remporte ; elle est ensuite fermée jusqu'à la suivante.
    LivrerCommandeDuJour,
    /// D1161 (lot T7) : livrer un besoin du jour de la Capitale, en entier, dans un seul cargo : payé comme une vente,
    /// plus la prime du Trésor. Le premier colon qui le livre le remporte.
    LivrerBesoin {
        objet: String,
    },
    /// D1166 (D1164) : donner des plaques de son Entrepôt à une infrastructure abîmée de sa planète (posées tout de suite,
    /// autant qu'il lui en manque).
    DonnerPlaquesInfra {
        infra: String,
        plaques: f64,
    },
    /// D1170 : mettre au Chantier d'une structure d'État abîmée (`bastion:3`, `superviseur:2`, `metropole:<ville>`,
    /// `capitale`, `infra:<id>`) une flotte arrêtée sur place : ses Réparateurs y travaillent comme des robots ouvriers,
    /// avec les plaques et le carburant de sa soute.
    ReparerStructure {
        flotte: usize,
        cible: String,
    },
    /// D1170 : rappeler une flotte du Chantier ; ce qui reste dans sa soute lui revient.
    QuitterChantier {
        flotte: usize,
    },
    /// Plusieurs actions d'un coup (« poser les 3 robots ») : toutes passent, ou aucune (D538).
    Lot {
        actions: Vec<Action>,
    },
}

/// Ce que le joueur ouvre pendant la prise en main.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum LieuVisite {
    Centrale,
    Entrepot,
    Metropole,
    Radio,
    /// Le Canal Radio refermé.
    RadioFermee,
    /// La vue Planète, puis le lieu de la mission sur la carte (D541).
    Planete,
    RepereMission,
}

/// Le prix d'une amélioration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Cout {
    #[ts(type = "number")]
    pub tx: i64,
    pub materiaux: Vec<Materiau>,
    /// Recharge lancée sur le bâtiment, en secondes.
    #[ts(type = "number")]
    pub recharge_s: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Materiau {
    pub objet: String,
    pub quantite: f64,
}

/// Coût de l'amélioration d'un bâtiment **vers** `niveau_vise` (TX, matériaux, recharge).
pub fn cout_amelioration(d: &Donnees, batiment: IdBatiment, niveau_vise: u32) -> Option<Cout> {
    let fiche = d.batiments.fiche(batiment);
    let tx = batiments::cout_amelioration(fiche.base_tx, niveau_vise)? as i64;
    let recharge_s = batiments::recharge_secondes(niveau_vise, fiche.recharge)? as i64;
    let materiaux = d
        .batiments
        .materiaux
        .iter()
        .filter(|m| niveau_vise >= m.depuis_niveau)
        .map(|m| Materiau {
            objet: m.objet.clone(),
            quantite: crate::calcul::arrondi(
                fiche.base_tx * m.par_tx * (niveau_vise - m.depuis_niveau + 1) as f64,
            ) as f64,
        })
        .filter(|m| m.quantite > 0.0)
        .collect();
    Some(Cout {
        tx,
        materiaux,
        recharge_s,
    })
}

/// Le facteur de Repair pour une base de niveau `niveau` (D859) : 1 jusqu'aux niveaux offerts, puis la hausse
/// par niveau, sur le prix du point comme sur la durée des travaux.
pub fn facteur_repair(d: &Donnees, niveau: u32) -> f64 {
    let r = &d.metropole.repair;
    1.0 + f64::from(niveau.saturating_sub(r.niveaux_offerts)) * r.hausse_pct_par_niveau / 100.0
}

/// Le prix d'un point chez Repair pour une base de niveau `niveau` (D859).
pub fn tx_point_repair(d: &Donnees, niveau: u32) -> f64 {
    d.metropole.repair.tx_par_point * facteur_repair(d, niveau)
}

/// Prix demandé par Repair pour réparer `points` points de dégâts : arrondi au TX inférieur (D750).
pub fn prix_repair(d: &Donnees, niveau: u32, points: u32) -> i64 {
    (f64::from(points) * tx_point_repair(d, niveau) + 1e-9).floor() as i64
}

/// La durée des travaux de Repair à la base, en secondes, après le trajet du cargo (D859).
pub fn duree_repair(d: &Donnees, niveau: u32, points: u32) -> i64 {
    (f64::from(points) * d.metropole.repair.s_par_point * facteur_repair(d, niveau)).round() as i64
}

/// Dit si l'amélioration d'un bâtiment est possible maintenant, sans rien changer.
pub fn peut_ameliorer(
    d: &Donnees,
    etat: &EtatBase,
    batiment: IdBatiment,
    maintenant: i64,
) -> Result<Cout, Refus> {
    let etat_base_pct = || bilan::calculer_avec(d, etat).etat_base_pct;
    peut_ameliorer_avec(d, etat, batiment, maintenant, etat_base_pct)
}

/// D1902 : la même question quand l'état de la base est déjà connu : la vue la pose pour chaque bâtiment, chaque seconde.
pub(crate) fn peut_ameliorer_avec(
    d: &Donnees,
    etat: &EtatBase,
    batiment: IdBatiment,
    maintenant: i64,
    etat_base_pct: impl FnOnce() -> f64,
) -> Result<Cout, Refus> {
    let actuel = etat
        .batiments
        .get(&batiment)
        .ok_or(Refus::DemandeInvalide)?;
    let regles = &d.batiments.regles;
    if actuel.niveau >= regles.niveau_max {
        return Err(Refus::NiveauMax);
    }
    let mut cout = cout_amelioration(d, batiment, actuel.niveau + 1).ok_or(Refus::NiveauMax)?;
    // Prise en main : le premier coup de neuf se fait « sans trop d'effort », sans TX (D530) et
    // sans recharge : rien ne fait attendre le joueur pendant le chapitre (D532).
    if etat.tutoriel < TUTO_LIBRE && actuel.niveau == 0 {
        cout.tx = 0;
        cout.recharge_s = 0;
    }
    // Le Chantier accélère les améliorations (D546, D854) : T / (1 + C × b).
    let regles = &d.batiments.regles;
    let vitesse =
        1.0 + f64::from(etat.niveau(IdBatiment::Chantier)) * regles.chantier_vitesse_par_niveau;
    cout.recharge_s = (cout.recharge_s as f64 / vitesse.max(1e-9)).round() as i64;
    // Et, depuis D572, le coût en TX : moins vite, jusqu'à un plafond.
    let remise = (f64::from(etat.niveau(IdBatiment::Chantier))
        * regles.chantier_remise_tx_par_niveau)
        .min(regles.chantier_remise_tx_max);
    cout.tx = (cout.tx as f64 * (1.0 - remise)).round() as i64;
    if maintenant < actuel.fin_recharge {
        return Err(Refus::RechargeEnCours);
    }
    // Sauf pendant la prise en main : il faut toujours pouvoir la finir (D538).
    if etat.tutoriel >= TUTO_LIBRE && etat_base_pct() < regles.etat_min_ameliorations_pct {
        return Err(Refus::EtatTropBas);
    }
    if batiment != IdBatiment::Commandement {
        let tranche = regles.cpu_tranche_niveaux;
        let apres = bilan::cpu_utilise(d, etat) - bilan::cpu_du_niveau(actuel.niveau, tranche)
            + bilan::cpu_du_niveau(actuel.niveau + 1, tranche);
        if apres > bilan::cpu_total(d, etat) {
            return Err(Refus::CpuInsuffisant);
        }
    }
    if etat.tx < cout.tx {
        return Err(Refus::TxInsuffisants);
    }
    if cout
        .materiaux
        .iter()
        // D1625 : ce qui est déjà de côté pour lui compte.
        .any(|m| {
            let de_cote = crate::preparations::mis(etat, batiment, &m.objet);
            etat.stock(&m.objet) + de_cote + EPSILON < m.quantite
        })
    {
        return Err(Refus::MateriauxInsuffisants);
    }
    Ok(cout)
}

/// D1197 : la longueur maximale du nom d'un véhicule.
pub const NOM_VAISSEAU_MAX: usize = 24;

/// L'objet carburant (D671).
const CARBURANT: &str = "carburant";

/// Fait avancer la base jusqu'à `maintenant`, puis applique l'action.
pub fn jouer(etat: &mut EtatBase, action: &Action, maintenant: i64) -> Result<(), Refus> {
    jouer_avec(etat.donnees(), etat, action, maintenant)
}

pub fn jouer_avec(
    d: &Donnees,
    etat: &mut EtatBase,
    action: &Action,
    maintenant: i64,
) -> Result<(), Refus> {
    temps::avancer_avec(d, etat, maintenant);
    // D1188 : détruite, la colonie ne fait rien avant d'être réinstallée.
    if etat.detruite_le.is_some() {
        return Err(Refus::ColonieDetruite);
    }
    if !matches!(action, Action::RentrerDeVacances)
        && crate::vacances::en_cours(etat, maintenant).is_some()
    {
        return Err(Refus::EnVacances);
    }
    // On travaille sur une copie : une action refusée à mi-chemin ne laisse aucune trace.
    let mut essai = etat.clone();
    let avant = essai.tutoriel;
    appliquer(d, &mut essai, action, maintenant)?;
    crate::transactions::relever_action(&mut essai, action, maintenant);
    essai.avancer_tutoriel(d);
    // D1354 : les tourelles posées, la horde du chapitre 8 attaque vraiment, et les défenses la repoussent.
    if avant == TUTO_POSER_TOURELLES && essai.tutoriel == TUTO_CREDIT {
        lancer_horde_du_tutoriel(d, &mut essai, maintenant);
    }
    // D1195 : à la sortie de la prise en main, ses flottes repartent le réservoir plein.
    if avant < TUTO_LIBRE && essai.tutoriel >= TUTO_LIBRE {
        plein_de_sortie(d, &mut essai);
    }
    // D1424 : ce que l'ordre a mis dans une flotte, ou pris, se range dans ses véhicules.
    for f in &mut essai.flottes {
        f.ranger(d);
    }
    // D1775 : le Quai de chaque véhicule met du temps à charger et à décharger.
    if avant >= TUTO_LIBRE && au_quai(action) {
        for (n, f) in essai.flottes.iter_mut().enumerate() {
            if let Some(a) = etat.flottes.get(n) {
                f.passer_au_quai(d, a, maintenant);
            }
        }
    }
    // D1433 : les denrées déchargées prennent leur date de péremption.
    crate::cuisine::conserver(d, &mut essai, maintenant);
    crate::stockage::deja_su(d, etat, &mut essai);
    // D1748 : les badges que vaut ce geste.
    for id in crate::badges::de_l_action(etat, &essai, action) {
        crate::capitale::accorder(d, &mut essai, id, maintenant);
    }
    *etat = essai;
    Ok(())
}

/// D1775 : les ordres qui font passer une cargaison par le Quai des véhicules : à la base, dans une ville, à une mine.
fn au_quai(action: &Action) -> bool {
    match action {
        Action::Lot { actions } => actions.iter().any(au_quai),
        Action::ChargerSoute { .. }
        | Action::DechargerObjet { .. }
        | Action::Decharger { .. }
        | Action::VendreEscale { .. }
        | Action::AcheterSurPlace { .. }
        | Action::AcheterMine { .. } => true,
        _ => false,
    }
}

/// D1354 : secondes entre les tourelles posées et l'arrivée de la horde (le temps que l'IA l'annonce).
pub const HORDE_TUTO_DELAI_S: i64 = 12;
/// D1354 : au plus tant d'unités par sorte dans la horde du tutoriel (une démonstration que les tourelles gagnent).
pub const HORDE_TUTO_PAR_SORTE: usize = 3;

/// D1354 (Preda, 20/12 : « oui, poursuis l'amélioration », après l'audit : « la horde ne vient jamais ») : la horde
/// repérée au chapitre 8 attaque la base peu après la pose des tourelles. C'est une vague ordinaire (D607), jouée par
/// le moteur à son arrivée : le ralenti du combat s'ouvre de lui-même chez le joueur (D603). Petite, au sol, de la
/// ruche la plus proche : les tourelles du Périmètre la repoussent.
pub fn lancer_horde_du_tutoriel(d: &Donnees, etat: &mut EtatBase, maintenant: i64) {
    if etat.vague.is_some() {
        return;
    }
    let Some(ruche) = crate::combat::ruche_proche(d, etat, maintenant) else {
        return;
    };
    let unites: Vec<(String, usize)> = crate::hordes::unites(d, 1, false)
        .into_iter()
        .map(|(g, n)| (g, n.min(HORDE_TUTO_PAR_SORTE)))
        .filter(|(_, n)| *n > 0)
        .collect();
    if unites.is_empty() {
        return;
    }
    etat.vague = Some(crate::combat::Vague {
        ruche,
        arrivee: maintenant + HORDE_TUTO_DELAI_S,
        unites,
        aerienne: false,
        tutoriel: true,
        toxine: None,
        depuis: None,
    });
}

/// D1195 (Preda, 18/12 : « à la sortie du tuto tu dois avoir un Fox fonctionnel, or ce n'est pas le cas ») : pendant
/// la prise en main, le joueur décharge le carburant du Fox pour rallumer le Périmètre ; il en sortait le réservoir vide,
/// sa flotte à sec. L'IA lui fait le plein : chaque flotte reçoit du carburant jusqu'à remplir son Réservoir.
pub fn plein_de_sortie(d: &Donnees, etat: &mut EtatBase) {
    let poids = d.poids_kg(CARBURANT).max(1e-9);
    for f in &mut etat.flottes {
        let place = (f.reservoir_max_kg(d) - f.liquides_kg(d)).max(0.0);
        let q = (place / poids).floor();
        if q > 0.0 {
            *f.soute.entry(CARBURANT.to_string()).or_insert(0.0) += q;
        }
    }
}

/// Le cours du jour d'un objet dans une Métropole (D582) : le prix de base pendant la prise en main.
pub fn cours_du_jour(
    d: &Donnees,
    etat: &EtatBase,
    ville: &str,
    objet: &str,
    maintenant: i64,
) -> f64 {
    if etat.tutoriel < TUTO_LIBRE {
        1.0
    } else {
        d.cours(ville, objet, maintenant)
    }
}

/// La taxe de l'Imperium sur des combustibles achetés aux enseignes (D582), arrondie au TX du
/// dessous ; aucune pendant la prise en main.
pub fn taxe_combustible(d: &Donnees, etat: &EtatBase, montant_tx: i64) -> i64 {
    if etat.tutoriel < TUTO_LIBRE {
        0
    } else {
        montant_tx * d.metropole.regles.taxe_combustible_pct / 100
    }
}

/// Une course ou une livraison, moins les frais de port de la ligue du joueur (Trader, D584).
pub fn frais_port(d: &Donnees, etat: &EtatBase, tx: i64) -> i64 {
    let pct = etat.fiche_ligue(d).map_or(0, |l| l.frais_port_pct);
    // D892 : le Port des cargos des Métropoles (chantier de la Capitale) baisse aussi les frais de port ; D937 : celui
    // de la Métropole la plus proche de la base.
    let ville = crate::regions::metropole_proche(d, etat.position(d)).unwrap_or_default();
    let port = crate::batiments_etat::baisse_port_pct(
        d,
        &crate::batiments_etat::niveaux(&etat.chantiers),
        &ville,
    );
    let reste = (100 - pct) as f64 * (1.0 - port / 100.0);
    (tx as f64 * reste / 100.0).floor() as i64
}

/// Prix d'un achat, arrondi au TX du dessus.
pub(crate) fn prix_achat(quantite: f64, prix: f64) -> i64 {
    (quantite * prix - 1e-9).ceil().max(1.0) as i64
}

pub(crate) fn quantite_valide(q: f64) -> bool {
    q.is_finite() && q > 0.0 && q <= 1e9
}

/// La racine et la génération d'un objet « pompe_3 » (aucune s'il n'en a pas).
pub fn generation_de(objet: &str) -> Option<(&str, u8)> {
    let (racine, chiffre) = objet.rsplit_once('_')?;
    let generation = chiffre.parse::<u8>().ok()?;
    (chiffre.len() == 1).then_some((racine, generation))
}

/// Vrai si ce bâtiment prend cet objet dans son stockage, pour ses lignes (D572).
/// D1100 : les matières chargées dans la Raffinerie (minerai brut, roches), dans l'ordre de sa file : celles de
/// `ordre` d'abord, les autres ensuite par ordre alphabétique.
pub fn file_raffinerie(d: &Donnees, etat: &EtatBase) -> Vec<String> {
    let p = &d.production.raffinerie;
    let mut file: Vec<String> = etat
        .entrepot
        .iter()
        .filter(|(_, q)| **q > EPSILON)
        .filter_map(|(cle, _)| objet_dans(IdBatiment::Raffinerie, cle))
        .filter(|o| p.traite(&d.roches, &etat.raffinerie.ordre, o).is_some())
        .map(str::to_string)
        .collect();
    let rang = |o: &String| {
        etat.raffinerie
            .ordre
            .iter()
            .position(|x| x == o)
            .unwrap_or(usize::MAX)
    };
    file.sort_by_key(rang);
    file
}

pub fn accepte(d: &Donnees, batiment: IdBatiment, objet: &str) -> bool {
    let p = &d.production;
    match batiment {
        IdBatiment::Raffinerie => p.raffinerie.sorties_de(&d.roches, objet).is_some(),
        // D1148 : la Fonderie prend son minerai à l'Entrepôt (maquette) ; on ne la charge plus.
        IdBatiment::Fonderie => false,
        IdBatiment::Faconneuse => {
            p.faconneuse
                .recettes
                .iter()
                .any(|r| r.entrees.iter().any(|i| i.objet == objet))
                || crate::faconneuse::lingot_accepte(d, objet)
        }
        IdBatiment::Assembleuse => p
            .assembleuse
            .recettes
            .iter()
            .any(|r| r.entrees.iter().any(|i| i.objet == objet)),
        IdBatiment::Constructeur => p
            .constructeur
            .recettes
            .iter()
            .any(|r| r.entrees.iter().any(|i| i.objet == objet)),
        IdBatiment::Chantier => p
            .chantier
            .recettes
            .iter()
            .any(|r| r.entrees.iter().any(|i| i.objet == objet)),
        IdBatiment::Recycleur => p.recycleur.broyables.iter().any(|b| b == objet),
        // D1339 : le Lance-missiles prend ses missiles d'assaut (D1818 : plus de contre-mesures).
        IdBatiment::LanceMissiles => crate::missiles::colonie::accepte(d, objet),
        // D1435 : le Périmètre garde les munitions que tirent ses tourelles.
        // D2081 : et ses pièges, ses tourelles, ses modules, ses générateurs, ses contre-mesures.
        IdBatiment::Perimetre => crate::perimetre::garde(d, objet),
        // D1332 : le Labo réunit les composants des recherches.
        IdBatiment::Labo => p
            .recherche
            .iter()
            .any(|r| r.materiaux.iter().any(|m| m.objet == objet)),
        IdBatiment::Fusionneur => {
            generation_de(objet).is_some() && d.objet(objet).is_some_and(|o| !o.vrac)
        }
        _ => false,
    }
}

/// D1475 (Preda, 21/12 : « je ne vois pas pourquoi je peux mettre du carburant dans le Chantier alors que je n'ai aucun
/// projet de lancé ») : un atelier à plans ne se charge que des matières du plan choisi.
pub fn demande(d: &Donnees, etat: &EtatBase, batiment: IdBatiment, objet: &str) -> bool {
    let p = &d.production;
    let (recettes, choisi) = match batiment {
        IdBatiment::Chantier => (&p.chantier.recettes, &etat.chantier.recette),
        IdBatiment::Assembleuse => (&p.assembleuse.recettes, &etat.assembleuse.recette),
        IdBatiment::Constructeur => (&p.constructeur.recettes, &etat.constructeur.recette),
        _ => return true,
    };
    recettes
        .iter()
        .filter(|r| choisi.as_ref() == Some(&r.id))
        .any(|r| r.entrees.iter().any(|i| i.objet == objet))
}

/// D1435 (Preda, 21/12 : « les abonnements de livraison et autres ne seront disponibles qu'à un certain grade ») : au
/// grade Major. Ce qui court déjà (`deja`) se renouvelle.
pub fn abonnement_permis(etat: &EtatBase, deja: bool) -> Result<(), Refus> {
    if deja || crate::vue::grade(etat) == crate::vue::Grade::Major {
        Ok(())
    } else {
        Err(Refus::GradeRequis)
    }
}

/// D1435 : les munitions de l'Entrepôt que tirent les tourelles posées, chargées d'un coup dans le Périmètre ; la place
/// est partagée entre les familles.
fn charger_munitions(d: &Donnees, etat: &mut EtatBase, maintenant: i64) -> Result<(), Refus> {
    let familles: std::collections::BTreeSet<String> = etat
        .tourelles
        .iter()
        .filter_map(|t| crate::armes::munition(&d.flottes.tourelles, t))
        .collect();
    // La moins fournie d'abord : ce qu'elle laisse de sa part va aux suivantes.
    let mut familles: Vec<(f64, String)> = familles
        .into_iter()
        .map(|m| (etat.stock(&m), m))
        .filter(|(q, _)| *q > EPSILON)
        .collect();
    if familles.is_empty() {
        return Err(Refus::ObjetAbsent);
    }
    familles.sort_by(|a, b| a.0.total_cmp(&b.0));
    if stockage::place_kg(d, etat, IdBatiment::Perimetre) <= EPSILON {
        return Err(Refus::StockagePlein);
    }
    let n = familles.len();
    for (i, (quantite, objet)) in familles.into_iter().enumerate() {
        let part = stockage::place_kg(d, etat, IdBatiment::Perimetre) / (n - i) as f64;
        let une = Action::Charger {
            batiment: IdBatiment::Perimetre,
            objet,
            quantite: quantite.min(part),
        };
        appliquer(d, etat, &une, maintenant)?;
    }
    Ok(())
}

/// Emplacements de modules d'un bâtiment à son niveau (D572) ; 0 : il n'en prend pas.
pub fn places_modules(d: &Donnees, etat: &EtatBase, batiment: IdBatiment) -> usize {
    match batiment {
        // D2001 : l'équipe de maintenance a sa ligne à elle, à part de celles-ci.
        IdBatiment::Chantier => d.production.chantier.places(etat.niveau(batiment)),
        IdBatiment::Recycleur => 1,
        // D1607, D1612 : le Bras chargeur.
        IdBatiment::Raffinerie
        | IdBatiment::Fonderie
        | IdBatiment::Faconneuse
        | IdBatiment::Assembleuse
        | IdBatiment::Constructeur => 1,
        _ => 0,
    }
}

/// Vrai si ce module se pose dans ce bâtiment (D572).
fn module_pour(d: &Donnees, batiment: IdBatiment, objet: &str) -> bool {
    match batiment {
        IdBatiment::Chantier => {
            objet == d.production.chantier.packageur
                || d.production
                    .chantier
                    .recettes
                    .iter()
                    .any(|r| r.module.as_deref() == Some(objet))
        }
        IdBatiment::Recycleur => objet == d.production.recycleur.module_auto,
        IdBatiment::Raffinerie
        | IdBatiment::Fonderie
        | IdBatiment::Faconneuse
        | IdBatiment::Assembleuse
        | IdBatiment::Constructeur => objet == d.production.file_ateliers.bras,
        _ => false,
    }
}

/// Retire `quantite` d'un objet de l'Entrepôt, ou refuse s'il n'y en a pas assez.
pub(crate) fn prendre(etat: &mut EtatBase, objet: &str, quantite: f64) -> Result<(), Refus> {
    if etat.stock(objet) + EPSILON < quantite {
        return Err(Refus::ObjetAbsent);
    }
    etat.ajouter(objet, -quantite);
    Ok(())
}

/// D1475 : les places libres du Commandement, pour un opérateur ou une baie de calcul.
/// D1630 : celui que ce nouveau venu peut remplacer : le plus ancien, d'une génération plus basse, qui n'est pas retenu.
fn plus_ancien(poses: &[u8], nouvelle: u8, retenus: impl Fn(u8) -> usize) -> Option<usize> {
    (1..nouvelle)
        .find(|g| poses.iter().filter(|x| *x == g).count() > retenus(*g))
        .and_then(|g| poses.iter().position(|x| *x == g))
}

pub(crate) fn places_commandement_libres(d: &Donnees, etat: &EtatBase) -> usize {
    d.production
        .commandement
        .places(etat.niveau(IdBatiment::Commandement))
        .saturating_sub(etat.commandement.personnel.len() + etat.commandement.baies.len())
}

/// Places du hangar du Spatioport au niveau actuel.
fn places_hangar(d: &Donnees, etat: &EtatBase) -> usize {
    d.production
        .spatioport
        .places(etat.niveau(IdBatiment::Spatioport))
}

/// D1475 (Preda, 21/12 : « le Spatioport doit permettre de stocker des véhicules, afin de faire varier les flottes ») :
/// les véhicules en flotte ne prennent plus de place au hangar ; il y en a au plus autant qu'il a de places.
fn vaisseaux_en_flotte(etat: &EtatBase) -> usize {
    etat.flottes.iter().map(|f| f.vaisseaux.len()).sum()
}

/// D1475 : un véhicule vient de quitter cette flotte, à la base : ce que les autres ne peuvent pas porter va à
/// l'Entrepôt (un liquide, à la Cuve). Les survivants, eux, ne se déchargent pas ici.
fn decharger_le_trop(d: &Donnees, etat: &mut EtatBase, flotte: usize) -> Result<(), Refus> {
    for liquide in [false, true] {
        let choisie = &mut etat.flottes[flotte];
        let trop = if liquide {
            choisie.liquides_kg(d) > choisie.reservoir_max_kg(d) + 1e-6
        } else {
            choisie.fret_kg(d) > choisie.soute_max_kg(d) + 1e-6
        };
        if !trop {
            continue;
        }
        let sort = |o: &String| !flottes::passager(o) && d.liquide(o) == liquide;
        let rendus: Vec<(String, f64)> = choisie
            .soute
            .iter()
            .filter(|(o, _)| sort(o))
            .map(|(o, q)| (o.clone(), *q))
            .collect();
        choisie.soute.retain(|o, _| !sort(o));
        for (objet, quantite) in rendus {
            etat.ajouter(&objet, quantite);
        }
    }
    etat.flottes[flotte].debordee(d)
}

/// D1196, D1438 : retire cette quantité d'un objet de la soute d'une flotte arrêtée (d'un de ses véhicules, si `position`).
pub(crate) fn sortir_de_soute(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: usize,
    position: Option<usize>,
    objet: &str,
    quantite: f64,
) -> Result<(), Refus> {
    let fiche = d.objet(objet).ok_or(Refus::DemandeInvalide)?;
    if !quantite_valide(quantite) || (!fiche.vrac && quantite.fract() != 0.0) {
        return Err(Refus::QuantiteInvalide);
    }
    let choisie = flotte_arretee(etat, flotte)?;
    let a_bord = choisie.soute.get(objet).copied().unwrap_or(0.0);
    if a_bord + EPSILON < quantite {
        return Err(Refus::ObjetAbsent);
    }
    if let Some(p) = position {
        choisie.prendre_au_vehicule(d, p, objet, quantite)?;
    }
    let reste = a_bord - quantite;
    if reste <= EPSILON {
        choisie.soute.remove(objet);
    } else {
        choisie.soute.insert(objet.to_string(), reste);
    }
    Ok(())
}

/// Charge dans la soute d'une flotte arrêtée dessus le contenu d'un point d'intérêt : le sien, ou
/// celui qu'un autre colon a repéré et qui est devenu public (D611, D631).
pub fn recuperer_dans(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: usize,
    point: &crate::interet::PointInteret,
) -> Result<(), Refus> {
    let instant = etat.calcule_le;
    let choisie = flotte_arretee(etat, flotte)?;
    if trajets::distance(choisie.position, point.point) > d.flottes.regles.portee_u {
        return Err(Refus::PasSurPlace);
    }
    let contenu = point.contenu(d);
    if contenu.is_empty() {
        etat.trouvailles += 1;
        return Ok(());
    }
    // D1438 : une flotte pleine ramasse en surcharge ; le Réservoir, lui, ne déborde pas. D1777 : ce qui ne tient pas reste
    // sur place, au lieu de tout refuser (l'appel de détresse d'un colon avancé dépassait la limite d'un seul véhicule).
    let pris = crate::evenements::ce_qui_tient(d, choisie, &contenu);
    if pris.is_empty() {
        return Err(if contenu.keys().all(|o| d.liquide(o)) {
            Refus::ReservoirPlein
        } else {
            Refus::SoutePleine
        });
    }
    // D2074 : le temps de les ramener part maintenant.
    if pris.contains_key("survivant") {
        choisie.survivants_avant = Some(instant + d.evenements.regles.delai_survivants_s);
    }
    for (objet, quantite) in pris {
        *choisie.soute.entry(objet).or_insert(0.0) += quantite;
    }
    etat.trouvailles += 1;
    Ok(())
}

/// D844, D852 : la flotte qui saute vers `ville` et se pose en `atterrissage` est-elle repérée par les
/// Superviseurs pendant son vol jusqu'à la Métropole (qui finit à `arrivee`) ? Posée, elle ne bouge pas : seul ce vol
/// compte. Les états des Superviseurs ne sont pas connus ici : tous comptent comme en service.
fn approche_reperee(
    d: &Donnees,
    ville: &str,
    atterrissage: Point,
    (arrivee, graine): (i64, i64),
    // D1174 : la part de leur chance normale (un Furtif : très basse).
    facteur: f64,
) -> bool {
    let Some(planete) = d.planete_de_ville(ville) else {
        return false;
    };
    let ici = crate::donnees::donnees_de(&planete.id);
    let Some(&vers) = ici.carte.villes.get(ville) else {
        return false;
    };
    let chemin = trajets::voler(atterrissage, vers, &[]);
    let longueur = trajets::longueur(&chemin).max(10.0);
    let approche = d.flottes.saut.approche_s.max(1);
    let debut = arrivee - approche;
    let pas_s = (approche as f64 * 10.0 / longueur).ceil() as i64;
    // D850 : le moteur ne connaît pas les projets de l'autre planète : ses radars sont comptés au niveau 1.
    let mut r = d.flottes.combat.sabotage.au_niveau(0);
    r.reperage_pct *= facteur;
    let r = &r;
    let couverts = crate::dangers::couverts(ici, debut, arrivee);
    let ou = |t: i64| trajets::point_a(&chemin, longueur * (t - debut) as f64 / approche as f64);
    crate::superviseurs::reperage(
        ici,
        r,
        debut,
        arrivee,
        pas_s,
        true,
        graine,
        &[],
        &couverts,
        ou,
    )
    .is_some()
}

pub(crate) fn flotte_arretee(etat: &mut EtatBase, flotte: usize) -> Result<&mut Flotte, Refus> {
    let flotte = etat
        .flottes
        .get_mut(flotte)
        .filter(|f| !f.vaisseaux.is_empty())
        .ok_or(Refus::EmplacementVide)?;
    if flotte.trajet.is_some() || flotte.saut.is_some() {
        return Err(Refus::FlotteEnRoute);
    }
    Ok(flotte)
}

/// Une flotte en escale sur une autre planète (D598), et la Métropole où elle est.
pub(crate) fn flotte_en_escale(
    etat: &mut EtatBase,
    flotte: usize,
    maintenant: i64,
) -> Result<(&mut Flotte, String), Refus> {
    let flotte = etat
        .flottes
        .get_mut(flotte)
        .filter(|f| !f.vaisseaux.is_empty())
        .ok_or(Refus::EmplacementVide)?;
    let ville = flotte
        .escale(maintenant)
        .ok_or(Refus::PasSurPlace)?
        .to_string();
    Ok((flotte, ville))
}

/// Brûle le carburant d'un saut de `duree_s` secondes, pris dans la soute.
fn bruler_carburant(d: &Donnees, flotte: &mut Flotte, duree_s: i64) -> Result<(), Refus> {
    let besoin = flotte.carburant_saut_kg(d, duree_s);
    let reste = flotte.soute.get("carburant").copied().unwrap_or(0.0) - besoin;
    if flotte.carburant_a_bord(d, "carburant") - besoin < -EPSILON {
        return Err(Refus::CarburantInsuffisant);
    }
    if reste <= EPSILON {
        flotte.soute.remove("carburant");
    } else {
        flotte.soute.insert("carburant".into(), reste);
    }
    Ok(())
}

/// Une flotte arrêtée à cet endroit précis.
pub(crate) fn flotte_sur_place<'a>(
    d: &Donnees,
    etat: &'a mut EtatBase,
    flotte: usize,
    lieu: Point,
) -> Result<&'a mut Flotte, Refus> {
    let flotte = flotte_arretee(etat, flotte)?;
    if !flotte.est_a(d, lieu) {
        return Err(Refus::PasSurPlace);
    }
    Ok(flotte)
}

/// Prise en main : où la flotte doit aller à cette étape.
fn destination_attendue(d: &Donnees, etat: &EtatBase, etape: u8) -> Option<Point> {
    let mission = d.mission(&d.missions.tutoriel)?;
    match etape {
        TUTO_ALLER_MISSION => Some(mission.retrait),
        TUTO_PARTIR_LIVRER | TUTO_CONTOURNER => Some(mission.livraison),
        TUTO_RENTRER => Some(etat.position(d)),
        _ => None,
    }
}

/// La carcasse de Buggy retrouvée au Spatioport, et les pièces pour la remonter (D545).
fn donner_buggy(d: &Donnees, etat: &mut EtatBase) {
    let Some(fiche) = d.flottes.vaisseau("buggy") else {
        return;
    };
    for piece in &fiche.pieces {
        etat.ajouter(piece, 1.0);
    }
    if etat.hangar.len() < places_hangar(d, etat) {
        let mut buggy = Vaisseau::carcasse(&fiche.id);
        buggy.equipements = fiche.trouve_avec.clone();
        buggy.contenus = fiche.trouve_contenu.clone();
        etat.hangar.push(buggy);
    } else {
        etat.ajouter(&fiche.id, 1.0);
        for piece in &fiche.trouve_avec {
            etat.ajouter(piece, 1.0);
        }
        for (objet, quantite) in fiche.trouve_contenu.values().flatten() {
            etat.ajouter(objet, *quantite);
        }
    }
}

/// D1531 : ce qui restait à faire dans la prise en main est réputé fait. Passer laisse la même base que finir : robots à
/// l'Excavation et au Chantier, base réparée, un bâtiment retapé, Centrale montée, Fox remonté et ravitaillé, tourelles posées, ventes
/// encaissées et crédit de départ versé. Ce que le joueur a déjà fait reste tel quel ; un geste impossible est laissé.
fn finir_d_office(d: &Donnees, etat: &mut EtatBase, maintenant: i64) {
    let gains = &d.depart.arrivee.passee;
    let faire = |etat: &mut EtatBase, action: Action| {
        let mut essai = etat.clone();
        let fait = appliquer(d, &mut essai, &action, maintenant).is_ok();
        if fait {
            *etat = essai;
        }
        fait
    };
    // D2090 : deux robots à la maintenance ; le troisième attend la première mine.
    while etat.commandement.maintenance.len() < 2
        && faire(etat, Action::AffecterMaintenance { generation: None })
    {}
    etat.commandement.reparation = false;
    etat.degats_pct = 0.0;
    if etat.batiments.values().all(|b| b.niveau == 0) {
        let retape = crate::choix::a_retaper(d, etat);
        if let Some(b) = etat.batiments.get_mut(&retape) {
            b.niveau = 1;
        }
    }
    etat.centrale.charge_pct = etat.centrale.charge_pct.max(gains.charge_pct);
    if etat.flottes.iter().all(|f| f.vaisseaux.is_empty()) {
        let former = Action::FormerFlotte {
            flotte: 0,
            position: 0,
        };
        if faire(etat, former) {
            etat.ajouter("carburant", gains.carburant_fox_kg);
            faire(
                etat,
                Action::ChargerSoute {
                    flotte: 0,
                    objet: "carburant".into(),
                    quantite: gains.carburant_fox_kg,
                    position: None,
                },
            );
            etat.ranger_centrale(d, "carburant", gains.carburant_centrale_kg);
        }
    }
    for objet in pieces_du_buggy(d) {
        let charger = Action::ChargerSoute {
            flotte: 0,
            objet: objet.clone(),
            quantite: 1.0,
            position: None,
        };
        faire(etat, charger);
        let monter = Action::MonterEquipement {
            flotte: 0,
            position: 0,
            objet,
        };
        faire(etat, monter);
    }
    let tourelle = Action::PoserTourelle {
        objet: crate::armes::VIEUX_STOCK.into(),
        ligne: None,
    };
    while faire(etat, tourelle.clone()) {}
    if !etat.pret_depart {
        etat.tx = etat.tx.max(gains.tx);
        faire(etat, Action::EmprunterDepart);
    }
}

/// Les pièces du Buggy à remonter pendant la prise en main (D545, D546).
fn pieces_du_buggy(d: &Donnees) -> Vec<String> {
    d.flottes
        .vaisseau("buggy")
        .map(|f| f.pieces.clone())
        .unwrap_or_default()
}

/// D1430 : à la prise en main, toutes les pièces du Buggy à bord (d'où qu'elles soient chargées), on passe au montage.
/// Lu aussi à la mise à jour d'une base : celle qui a chargé son véhicule avant cette correction repart d'elle-même.
pub(crate) fn pieces_chargees(d: &Donnees, etat: &mut EtatBase) {
    if etat.tutoriel == TUTO_CHARGER_PIECES
        && !etat.flottes.is_empty()
        && !pieces_du_buggy(d)
            .iter()
            .any(|p| etat.stock(p) >= 1.0 - EPSILON)
    {
        etat.tutoriel = TUTO_MONTER;
    }
}

/// Un équipement de la soute, retiré de là. Aucun si la flotte n'en a pas.
fn prendre_en_soute(flotte: &mut Flotte, objet: &str) -> Result<(), Refus> {
    let quantite = flotte.soute.get_mut(objet).ok_or(Refus::ObjetAbsent)?;
    *quantite -= 1.0;
    if *quantite <= EPSILON {
        flotte.soute.remove(objet);
    }
    Ok(())
}

/// La ligne de la Centrale à modifier, si elle existe et n'a pas d'installation en cours.
fn ligne_libre(etat: &mut EtatBase, ligne: usize, maintenant: i64) -> Result<&mut Ligne, Refus> {
    let ligne = etat
        .centrale
        .lignes
        .get_mut(ligne)
        .ok_or(Refus::EmplacementInconnu)?;
    if maintenant < ligne.fin_installation {
        return Err(Refus::InstallationEnCours);
    }
    Ok(ligne)
}

/// Un ordre de combustibles les contient tous, une fois chacun.
fn ordre_complet(ordre: &[Combustible]) -> bool {
    ordre.len() == Combustible::TOUS.len() && Combustible::TOUS.iter().all(|c| ordre.contains(c))
}

/// D976 : refuse si l'Entrepôt (sans les liquides) dépasse sa limite, ou si la Cuve déborde (contenance ou lignes).
pub(crate) fn verifier_entrepot(d: &Donnees, etat: &EtatBase) -> Result<(), Refus> {
    if etat.poids_entrepot_kg(d) > limite_entrepot_kg(d, etat) + 1e-6 {
        return Err(Refus::EntrepotPlein);
    }
    verifier_cuve(d, etat)
}

/// D976 : refuse si la Cuve de l'Entrepôt déborde (contenance ou lignes).
fn verifier_cuve(d: &Donnees, etat: &EtatBase) -> Result<(), Refus> {
    let niveau = etat.niveau(IdBatiment::Entrepot);
    let r = &d.production.entrepot;
    if etat.poids_cuve_kg(d) > r.cuve_kg(niveau) + 1e-6
        || etat.liquides_entrepot(d).len() > r.cuve_lignes(niveau) as usize
    {
        return Err(Refus::CuvePleine);
    }
    Ok(())
}

/// D976 : la place pour une commande (objet, kg) : à la Cuve pour les liquides (contenance et lignes libres), à
/// l'Entrepôt pour le reste ; ce qui est déjà commandé compte.
pub(crate) fn place_commande(
    d: &Donnees,
    etat: &EtatBase,
    articles: &[(&str, f64)],
) -> Result<(), Refus> {
    let (liquides, solides): (Vec<_>, Vec<_>) = articles
        .iter()
        .filter(|(o, _)| !etat.range_a_la_fonderie(o))
        .partition(|(o, _)| d.liquide(o));
    let solide_kg: f64 = solides.iter().map(|(_, kg)| kg).sum();
    if !solides.is_empty()
        && etat.poids_entrepot_kg(d) + etat.poids_attendu_kg(d) + solide_kg
            > limite_entrepot_kg(d, etat) + 1e-6
    {
        return Err(Refus::EntrepotPlein);
    }
    if !liquides.is_empty() {
        let niveau = etat.niveau(IdBatiment::Entrepot);
        let r = &d.production.entrepot;
        let mut lignes = etat.liquides_entrepot(d);
        lignes.extend(etat.liquides_attendus(d));
        lignes.extend(liquides.iter().map(|(o, _)| o.to_string()));
        let kg: f64 = liquides.iter().map(|(_, kg)| kg).sum();
        if etat.poids_cuve_kg(d) + etat.cuve_attendue_kg(d) + kg > r.cuve_kg(niveau) + 1e-6
            || lignes.len() > r.cuve_lignes(niveau) as usize
        {
            return Err(Refus::CuvePleine);
        }
    }
    Ok(())
}

/// D1435 : la place qui reste pour un combustible, à l'Entrepôt ou à la Cuve, commandes en route comprises.
pub(crate) fn place_libre_kg(d: &Donnees, etat: &EtatBase, objet: &str) -> f64 {
    if place_commande(d, etat, &[(objet, 0.0)]).is_err() {
        return 0.0;
    }
    if d.liquide(objet) {
        let cuve = d
            .production
            .entrepot
            .cuve_kg(etat.niveau(IdBatiment::Entrepot));
        (cuve - etat.poids_cuve_kg(d) - etat.cuve_attendue_kg(d)).max(0.0)
    } else {
        (limite_entrepot_kg(d, etat) - etat.poids_entrepot_kg(d) - etat.poids_attendu_kg(d))
            .max(0.0)
    }
}

pub(crate) fn limite_entrepot_kg(d: &Donnees, etat: &EtatBase) -> f64 {
    d.production
        .entrepot
        .capacite_kg(etat.niveau(IdBatiment::Entrepot))
        * (1.0 + d.batiments.regles.surcharge_blocage)
}

/// Nombre d'actions au plus dans un lot.
const LOT_MAX: usize = 200;

/// Prise en main : seul le geste attendu à chaque étape est permis, pour qu'aucun clic ne puisse
/// bloquer le joueur (D538). Les actions du scénario vérifient elles-mêmes leur étape.
fn permise(d: &Donnees, etat: &EtatBase, action: &Action) -> bool {
    let etape = etat.tutoriel;
    // D1530 : la prise en main finie, tout est permis, la surcadence de la Centrale comprise.
    if etape >= TUTO_LIBRE {
        return true;
    }
    match action {
        Action::PasserTutoriel
        | Action::TransfererIa
        | Action::Visiter { .. }
        | Action::AllumerCentrale
        | Action::Relancer { .. }
        | Action::CommanderRepair { .. }
        | Action::Choisir { .. }
        | Action::Lot { .. } => true,
        // On vend tout le minerai (sinon il manquerait des TX pour la suite), et à la bonne
        // compagnie : d'abord la Métropole la plus éloignée, puis la plus proche (D539).
        Action::Vendre {
            objet,
            quantite,
            compagnie,
        } => {
            let ville = if etape < TUTO_REVENDRE {
                d.ville_eloignee()
            } else {
                d.ville_proche()
            };
            objet == "minerai_brut"
                && *compagnie == ville.acheteur
                && *quantite + EPSILON >= etat.stock(objet).floor()
        }
        Action::ChoisirMetropole { ville } => {
            etape >= TUTO_REVENDRE && *ville == d.ville_proche().id
        }
        Action::SuivreMission { mission } => {
            etape >= TUTO_OUVRIR_ANNONCES && *mission == d.missions.tutoriel
        }
        Action::PoserRobot { generation } => etape == TUTO_POSER_ROBOTS && *generation == 1,
        Action::ViderForeuse => etape == TUTO_VIDER_FOREUSE,
        // D1369 : le crédit de développement se prend chez Floresance, une fois la horde repoussée.
        Action::EmprunterDepart => etape == TUTO_CREDIT,
        Action::RetirerRobot { .. } => etape == TUTO_RETIRER_ROBOTS,
        Action::AffecterMaintenance { .. } => etape == TUTO_AFFECTER_MAINTENANCE,
        Action::FormerFlotte { flotte, .. } => etape == TUTO_FORMER_FLOTTE && *flotte == 0,
        Action::ChargerSoute { objet, .. } => {
            etape == TUTO_CHARGER_PIECES && pieces_du_buggy(d).contains(objet)
        }
        Action::MonterEquipement { .. } => etape == TUTO_MONTER,
        Action::Deplacer { x, y, .. } => destination_attendue(d, etat, etape)
            .is_some_and(|lieu| trajets::distance(lieu, [*x, *y]) <= d.flottes.regles.portee_u),
        Action::Arreter { .. } => etape == TUTO_ARRETER,
        Action::Recuperer { .. } => etape == TUTO_RECUPERER,
        Action::Livrer { .. } => etape == TUTO_LIVRER,
        Action::AcheterSurPlace { objet, .. } => {
            etape == TUTO_ACHETER_CARBURANT && objet == "carburant"
        }
        Action::Decharger { .. } => etape == TUTO_DECHARGER,
        Action::PoserTourelle { .. } => etape == TUTO_POSER_TOURELLES,
        Action::ChargerRaffinerie { .. } => etape == TUTO_RAFFINER,
        Action::ReparerBase => etape == TUTO_REPARER_BASE,
        Action::Ameliorer { batiment } => {
            etape == TUTO_RETAPER && *batiment == crate::choix::a_retaper(d, etat)
        }
        Action::ReglerPuissance { mode, charge_pct } => {
            etape >= TUTO_REGLER_CHARGE
                && *mode == Mode::Manuel
                && *charge_pct > etat.centrale.charge_pct
                && *charge_pct <= 100
        }
        _ => false,
    }
}

/// Une action jouée par une autre (D1607), sans refaire le calcul du temps.
pub(crate) fn jouer_dans(
    d: &Donnees,
    etat: &mut EtatBase,
    action: &Action,
    maintenant: i64,
) -> Result<(), Refus> {
    appliquer(d, etat, action, maintenant)
}

fn appliquer(
    d: &Donnees,
    etat: &mut EtatBase,
    action: &Action,
    maintenant: i64,
) -> Result<(), Refus> {
    if !permise(d, etat, action) {
        return Err(Refus::DemandeInvalide);
    }
    match action {
        Action::Lot { actions } => {
            let imbrique = actions.iter().any(|a| matches!(a, Action::Lot { .. }));
            if actions.is_empty() || actions.len() > LOT_MAX || imbrique {
                return Err(Refus::DemandeInvalide);
            }
            for action in actions {
                appliquer(d, etat, action, maintenant)?;
                crate::transactions::relever_action(etat, action, maintenant);
            }
            Ok(())
        }
        Action::PasserTutoriel => tutoriel::passer_tutoriel(d, etat, maintenant),
        Action::Choisir { choix, option } => {
            crate::choix::choisir(d, etat, choix, option)?;
            // D2005 : le geste obtenu du pilote, son cargo se pose : plus de détour par le Canal Radio.
            if matches!(etat.tutoriel, TUTO_OUVRIR_RADIO | TUTO_FERMER_RADIO) {
                etat.livrer_scriptes(d);
                etat.tutoriel = TUTO_COMMANDER_REPAIR;
            }
            Ok(())
        }
        Action::RepondreIncident { incident, option } => {
            crate::incidents::repondre(d, etat, incident, option, maintenant)
        }
        Action::TransfererIa => {
            if etat.tutoriel != TUTO_TRANSFERER_IA {
                return Err(Refus::DemandeInvalide);
            }
            prendre(etat, "hexatag", 1.0)?;
            etat.installer_ia(d);
            etat.tutoriel = TUTO_OUVRIR_CENTRALE;
            Ok(())
        }
        Action::Visiter { lieu } => tutoriel::visiter(d, etat, lieu),
        Action::AllumerCentrale => {
            if etat.tutoriel != TUTO_ALLUMER_CENTRALE {
                return Err(Refus::DemandeInvalide);
            }
            // D1360 (Preda, 21/12 : « on peut rallumer toute la base d'un seul coup si c'est mieux ») : le courant de la
            // Capitale relance d'un coup la Centrale, le Commandement, le Quai et l'Entrepôt. Les étapes 3, 4 et 5
            // (D2005 : ouvrir l'Entrepôt) ne se jouent plus, sauf pour les parties qui s'y trouvent déjà.
            etat.tutoriel = TUTO_OUVRIR_METROPOLE;
            Ok(())
        }
        Action::Relancer { batiment } => tutoriel::relancer(d, etat, batiment),
        Action::CommanderRepair { points } => {
            colonie::commander_repair(d, etat, points, maintenant)
        }
        Action::ViderForeuse => excavation::vider_foreuse(etat),
        Action::PartirEnVacances { jours } => crate::vacances::partir(d, etat, *jours, maintenant),
        Action::RentrerDeVacances => {
            crate::vacances::rentrer(etat, maintenant);
            Ok(())
        }
        Action::AffecterMaintenance { generation } => {
            colonie::affecter_maintenance(d, etat, generation)
        }
        Action::ReparerBase => {
            if etat.tutoriel < TUTO_REPARER_BASE || etat.commandement.maintenance.is_empty() {
                return Err(Refus::DemandeInvalide);
            }
            if etat.degats_pct <= 0.0 && etat.a_purger().is_none() {
                return Err(Refus::RienAReparer);
            }
            etat.commandement.reparation = true;
            Ok(())
        }
        Action::RetirerMaintenance => {
            let generation = etat
                .commandement
                .maintenance
                .pop()
                .ok_or(Refus::EmplacementVide)?;
            etat.ajouter(&format!("robx_{generation}"), 1.0);
            Ok(())
        }
        Action::InstallerBatiment { objet } => colonie::installer_batiment(d, etat, objet),
        Action::DesinstallerBatiment { batiment } => {
            colonie::desinstaller_batiment(d, etat, batiment)
        }
        Action::Ameliorer { batiment } => colonie::ameliorer(d, etat, batiment, maintenant),
        Action::Retrograder { batiment } => colonie::retrograder(d, etat, batiment, maintenant),
        Action::PoserEquipement {
            ligne,
            piece,
            place,
            generation,
        } => energie::poser_equipement(d, etat, ligne, piece, place, generation, maintenant),
        Action::RetirerEquipement {
            ligne,
            piece,
            place,
        } => energie::retirer_equipement(d, etat, ligne, piece, place, maintenant),
        Action::PoserOutil { emplacement, outil } => {
            excavation::poser_outil(d, etat, emplacement, outil)
        }
        Action::RetirerOutil { emplacement } => excavation::retirer_outil(d, etat, emplacement),
        Action::AjouterCombustible { combustible, kg } => {
            energie::ajouter_combustible(d, etat, combustible, kg)
        }
        Action::RetirerCombustible { combustible } => {
            let quantite = etat.centrale.stock.remove(combustible).unwrap_or(0.0);
            if quantite <= EPSILON {
                return Err(Refus::EmplacementVide);
            }
            etat.ajouter(combustible.nom(), quantite);
            Ok(())
        }
        Action::OrdreCombustibles { ordre } => {
            if !ordre_complet(ordre) {
                return Err(Refus::DemandeInvalide);
            }
            etat.centrale.priorites = ordre.clone();
            Ok(())
        }
        Action::CombustiblesLigne { ligne, ordre } => {
            if matches!(ordre, Some(o) if !ordre_complet(o)) {
                return Err(Refus::DemandeInvalide);
            }
            etat.centrale
                .lignes
                .get_mut(*ligne)
                .ok_or(Refus::EmplacementInconnu)?
                .priorites = ordre.clone();
            Ok(())
        }
        Action::ReglerPuissance { mode, charge_pct } => {
            energie::regler_puissance(d, etat, mode, charge_pct, maintenant)
        }
        Action::AllouerAbonnement {
            ligne,
            reseau,
            quantite,
        } => crate::reseaux::allouer(d, etat, *ligne, reseau, *quantite, maintenant),
        Action::ArreterPompes { ligne, arretees } => {
            etat.centrale
                .lignes
                .get_mut(*ligne)
                .ok_or(Refus::EmplacementInconnu)?
                .pompes_arretees = *arretees;
            Ok(())
        }
        Action::CouperCombustible { ligne, coupe } => {
            etat.centrale
                .lignes
                .get_mut(*ligne)
                .ok_or(Refus::EmplacementInconnu)?
                .combustible_coupe = *coupe;
            Ok(())
        }
        Action::ChoisirNappe { ligne, nappe } => {
            energie::choisir_nappe(d, etat, ligne, nappe, maintenant)
        }
        Action::CouperAbonnementEau { ligne, coupe } => {
            energie::couper_abonnement_eau(d, etat, ligne, coupe, maintenant)
        }
        Action::ReparerCentrale => energie::reparer_centrale(d, etat),
        Action::PoserRobot { generation } => excavation::poser_robot(d, etat, generation),
        Action::ChoisirSource {
            ligne,
            source,
            profondeur,
        } => excavation::choisir_source(d, etat, ligne, source, profondeur, maintenant),
        Action::PreparerAmelioration { batiment } => {
            crate::preparations::preparer(d, etat, *batiment, maintenant)
        }
        Action::AbandonnerPreparation { batiment } => {
            if crate::preparations::rendre(etat, *batiment) {
                Ok(())
            } else {
                Err(Refus::DemandeInvalide)
            }
        }
        Action::RepartirProfondeurs => excavation::repartir_profondeurs(d, etat, maintenant),
        Action::LivrerCommandeDuJour => livrer_commande_du_jour(d, etat, maintenant),
        Action::LivrerBesoin { objet } => livrer_besoin(d, etat, objet, maintenant),
        Action::ReparerStructure { flotte, cible } => {
            crate::reparateurs_etat::engager(d, etat, *flotte, cible)
        }
        Action::QuitterChantier { flotte } => crate::reparateurs_etat::quitter(etat, *flotte),
        Action::DonnerPlaquesInfra { infra, plaques } => {
            crate::infrastructures::donner_plaques(d, etat, infra, *plaques, maintenant).map(|_| ())
        }
        Action::RetirerRobot { position } => excavation::retirer_robot(etat, position),
        Action::PoserBaie { generation } => excavation::poser_baie(d, etat, generation),
        Action::RetirerBaie { position } => excavation::retirer_baie(d, etat, position),
        Action::PoserAndroide { generation } => {
            if *generation == 0 || d.production.commandement.cpu(*generation) == 0 {
                return Err(Refus::DemandeInvalide);
            }
            if places_commandement_libres(d, etat) == 0 {
                return Err(Refus::PlusDePlace);
            }
            prendre(etat, &format!("androide_{generation}"), 1.0)?;
            etat.commandement.personnel.push(*generation);
            Ok(())
        }
        Action::RetirerAndroide { position } => colonie::retirer_androide(d, etat, position),
        Action::ActiverVaisseau { objet } => hangar::activer_vaisseau(d, etat, objet),
        Action::DesactiverVaisseau { position } => hangar::desactiver_vaisseau(d, etat, position),
        Action::FormerFlotte { flotte, position } => {
            hangar::former_flotte(d, etat, flotte, position)
        }
        Action::RendreVaisseau { flotte, position } => {
            hangar::rendre_vaisseau(d, etat, flotte, position)
        }
        Action::EchangerVaisseau {
            flotte,
            position,
            hangar,
        } => hangar::echanger_vaisseau(d, etat, flotte, position, hangar),
        Action::ChargerSoute {
            flotte,
            objet,
            quantite,
            position,
        } => hangar::charger_soute(d, etat, flotte, objet, quantite, position),
        Action::MonterEquipement {
            flotte,
            position,
            objet,
        } => hangar::monter_equipement(d, etat, flotte, position, objet),
        Action::DemonterEquipement {
            flotte,
            position,
            objet,
        } => hangar::demonter_equipement(d, etat, flotte, position, objet),
        Action::AmeliorerEquipement {
            flotte,
            position,
            equipement,
        } => hangar::ameliorer_equipement(d, etat, flotte, position, equipement, maintenant),
        Action::RetirerContenu {
            flotte,
            position,
            equipement,
            objet,
        } => hangar::retirer_contenu(d, etat, flotte, position, equipement, objet),
        Action::TransfererContenu {
            flotte,
            position,
            equipement,
            objet,
            vers,
        } => hangar::transferer_contenu(d, etat, flotte, position, equipement, objet, vers),
        Action::Deplacer { flotte, x, y } => {
            deplacements::deplacer(d, etat, flotte, x, y, maintenant)
        }
        Action::Sauter {
            flotte,
            ville,
            zone: _,
        } => deplacements::sauter(d, etat, flotte, ville, maintenant),
        Action::AcheterCamp {
            flotte,
            camp,
            objet,
            quantite,
        } => crate::marche_noir::acheter(d, etat, *flotte, camp, objet, *quantite, maintenant),
        Action::DenoncerCamp { camp } => crate::marche_noir::denoncer(d, etat, camp, maintenant),
        Action::RepartirChargement { flotte, actif } => {
            hangar::repartir_chargement(d, etat, flotte, actif, maintenant)
        }
        Action::EnleverDechets { flotte } => {
            crate::capitale::enlever(d, etat, *flotte, maintenant).map(|_| ())
        }
        Action::EffacerCasier { flotte, camp } => {
            crate::marche_noir::effacer_casier(d, etat, *flotte, camp, maintenant).map(|_| ())
        }
        Action::Jeter { flotte } => crate::capitale::jeter(d, etat, *flotte, maintenant),
        Action::JeterObjet {
            flotte,
            objet,
            quantite,
            position,
        } => colonie::jeter_objet(d, etat, flotte, objet, quantite, position, maintenant),
        Action::ChargerEau { flotte } => {
            crate::incendies::charger_eau(d, etat, *flotte, maintenant).map(|_| ())
        }
        Action::Eteindre { flotte, feu } => {
            crate::incendies::eteindre(d, etat, *flotte, feu, maintenant).map(|_| ())
        }
        Action::DeposerSurvivants { flotte } => {
            deplacements::deposer_survivants(d, etat, flotte, maintenant)
        }
        Action::ArreterOuvrage { flotte } => crate::ouvrages::arreter(etat, *flotte, maintenant),
        Action::Intercepter { flotte, butin } => {
            let [x, y] = crate::ouvrages::ou_l_attendre(d, etat, *flotte, butin, maintenant)?;
            let aller = Action::Deplacer {
                flotte: *flotte,
                x,
                y,
            };
            appliquer(d, etat, &aller, maintenant)
        }
        Action::LivrerFugitif { flotte } => {
            deplacements::livrer_fugitif(d, etat, flotte, maintenant)
        }
        Action::VendreEscale { flotte } => deplacements::vendre_escale(d, etat, flotte, maintenant),
        Action::Contourner { flotte } => crate::maraudes::contourner(d, etat, *flotte, maintenant),
        Action::IntercepterHorde { flotte, horde } => {
            crate::rencontres::intercepter(d, etat, *flotte, *horde, maintenant)
        }
        Action::Attaquer { flotte, ruche } => {
            deplacements::attaquer(d, etat, flotte, ruche, maintenant)
        }
        Action::Equipage { equipier, actif } => {
            colonie::equipage(d, etat, equipier, actif, maintenant)
        }
        Action::RavitaillerBastion { flotte, bastion } => {
            bastions::ravitailler_bastion(d, etat, flotte, bastion, maintenant)
        }
        Action::DeposerBastion { flotte, bastion } => {
            bastions::deposer_bastion(d, etat, flotte, bastion, maintenant)
        }
        Action::AllerRavitailler {
            flotte,
            bastion,
            voie,
        } => bastions::aller_ravitailler(d, etat, flotte, bastion, voie, maintenant),
        Action::NettoyerBastion { flotte, bastion } => {
            bastions::nettoyer_bastion(d, etat, flotte, bastion, maintenant)
        }
        Action::AllerNettoyer { flotte, bastion } => {
            bastions::aller_nettoyer(d, etat, flotte, bastion, maintenant)
        }
        Action::AllerAttaquer { flotte, ruche } => {
            deplacements::aller_attaquer(d, etat, flotte, ruche, maintenant)
        }
        Action::Remorquer { flotte } => deplacements::remorquer(d, etat, flotte, maintenant),
        Action::ReparerVehicules { flotte } => deplacements::reparer_vehicules(d, etat, flotte),
        Action::RentrerSaut { flotte } => deplacements::rentrer_saut(d, etat, flotte, maintenant),
        Action::Arreter { flotte } => deplacements::arreter(etat, flotte, maintenant),
        Action::Recuperer { flotte } => deplacements::recuperer(d, etat, flotte, maintenant),
        Action::Livrer { flotte } => deplacements::livrer(d, etat, flotte, maintenant),
        Action::AcheterSurPlace {
            flotte,
            objet,
            quantite,
        } => deplacements::acheter_sur_place(d, etat, flotte, objet, quantite, maintenant),
        Action::FranchirIris { flotte, ville } => {
            crate::infrastructures::franchir(d, etat, *flotte, ville, maintenant)
        }
        Action::RentrerIris { flotte } => {
            crate::infrastructures::rentrer(d, etat, *flotte, maintenant)
        }
        Action::AcheterMine {
            flotte,
            mine,
            objet,
            quantite,
        } => crate::infrastructures::acheter(d, etat, *flotte, mine, objet, *quantite, maintenant),
        Action::Rechercher { recherche, acheter } => {
            crate::recherches::lancer(d, etat, recherche, *acheter, maintenant)
        }
        Action::DescendreMecha => crate::excavation::descendre(d, etat, maintenant),
        Action::RemonterMecha { remontee } => {
            crate::excavation::remonter(d, etat, remontee, maintenant)
        }
        Action::MonterMecha {
            equipement,
            monte,
            remplace,
        } => crate::excavation::monter(d, etat, *equipement, *monte, *remplace),
        Action::EquiperMecha { objet, remplace } => {
            crate::excavation::equiper(d, etat, objet, *remplace)
        }
        Action::ChangerChassis { objet } => crate::excavation::changer_chassis(d, etat, objet),
        Action::AmeliorerMecha { equipement } => crate::excavation::ameliorer(d, etat, *equipement),
        Action::Changer {
            de,
            vers,
            montant,
            bourse,
        } => crate::change::changer(d, etat, de, vers, *montant, *bourse, maintenant),
        Action::EmprunterFloresance { montant } => {
            crate::prets::emprunter_floresance(d, etat, *montant, maintenant)
        }
        Action::EmprunterDepart => crate::prets::emprunter_depart(d, etat, maintenant),
        Action::Rembourser { pret, tx } => crate::prets::rembourser(etat, *pret, *tx, maintenant),
        Action::AcheterActions {
            planete,
            compagnie,
            nombre,
        } => crate::bourse::acheter(d, etat, planete, compagnie, *nombre, maintenant),
        Action::VendreActions {
            planete,
            compagnie,
            nombre,
        } => crate::bourse::vendre(d, etat, planete, compagnie, *nombre, maintenant),
        Action::PasserActions {
            planete,
            vers,
            compagnie,
            nombre,
        } => crate::bourse::faire_passer(d, etat, (planete, vers), compagnie, *nombre, maintenant),
        Action::PoserOrdre {
            achat,
            planete,
            compagnie,
            nombre,
            limite,
        } => crate::bourse::poser_ordre(
            d,
            etat,
            (planete, compagnie),
            *nombre,
            *limite,
            *achat,
            maintenant,
        ),
        Action::RetirerOrdre { numero } => crate::bourse::retirer_ordre(etat, *numero),
        Action::DeployerStation { flotte } => {
            let choisie = flotte_arretee(etat, *flotte)?;
            if crate::stations::station(d, choisie).is_none() || choisie.deployee {
                return Err(Refus::DemandeInvalide);
            }
            choisie.deployee = true;
            Ok(())
        }
        Action::LivrerRations { flotte, structure } => {
            crate::vivres::livrer(d, etat, *flotte, structure, maintenant)
        }
        Action::InstallerContremesures { flotte, structure } => {
            crate::contremesures_etat::installer(d, etat, *flotte, structure, maintenant)
        }
        Action::FixerPrix {
            flotte,
            objet,
            prix,
            monnaie,
        } => crate::stations::fixer_prix(d, etat, *flotte, objet, *prix, monnaie),
        Action::ReplierStation { flotte } => {
            let choisie = flotte_arretee(etat, *flotte)?;
            if !choisie.deployee {
                return Err(Refus::DemandeInvalide);
            }
            choisie.deployee = false;
            Ok(())
        }
        Action::RemplirReservoir { flotte } => hangar::remplir_reservoir(d, etat, flotte),
        Action::EquiperVehicule { flotte, position } => {
            hangar::equiper_vehicule(d, etat, *flotte, *position)
        }
        Action::RenommerVaisseau {
            flotte,
            position,
            nom,
        } => hangar::renommer_vaisseau(etat, flotte, position, nom),
        Action::PasserStock {
            flotte,
            de,
            vers,
            objet,
            quantite,
        } => hangar::passer_stock(d, etat, flotte, de, vers, objet, quantite),
        Action::GarderDepot { base, objet } => {
            if etat.tutoriel < TUTO_LIBRE || !etat.connecte(IdBatiment::Quai) {
                return Err(Refus::DemandeInvalide);
            }
            crate::depots::garder(d, etat, base, objet.as_deref())
        }
        Action::DechargerObjet {
            flotte,
            objet,
            quantite,
            position,
        } => hangar::decharger_objet(d, etat, flotte, objet, quantite, position),
        Action::Decharger { flotte } => hangar::decharger(d, etat, flotte),
        Action::RecupererInteret { flotte, numero } => {
            deplacements::recuperer_interet(d, etat, flotte, numero, maintenant)
        }
        Action::RemonterPiece => crate::quetes::remonter(d, etat, maintenant),
        Action::PoserPlateforme { flotte } => {
            crate::metiers::poser_plateforme(d, etat, *flotte, maintenant)
        }
        Action::AppelerDepannage { flotte, oui } => {
            crate::depannages::appeler(d, etat, *flotte, *oui)
        }
        Action::ProposerEscorte { flotte, part_pct } => {
            crate::escortes::proposer(d, etat, *flotte, *part_pct)
        }
        Action::OuvrirEntretien { oui } => crate::entretiens::ouvrir(etat, *oui),
        Action::OuvrirPlacements { oui } => crate::placements::ouvrir(etat, *oui),
        Action::DepannerConvoi { flotte, convoi } => {
            crate::pannes::depanner(d, etat, *flotte, *convoi, maintenant)
        }
        Action::PoserTourelle { objet, ligne } => {
            if !etat.connecte(IdBatiment::Perimetre) {
                return Err(Refus::DemandeInvalide);
            }
            if crate::armes::lire(&d.flottes.tourelles, objet).is_none() {
                return Err(Refus::DemandeInvalide);
            }
            crate::perimetre::poser_tourelle(d, etat, objet, *ligne)
        }
        Action::RetirerTourelle { position } => {
            crate::perimetre::retirer_tourelle(d, etat, *position)
        }
        Action::Bouclier { actif } => {
            if !etat.connecte(IdBatiment::Perimetre) {
                return Err(Refus::DemandeInvalide);
            }
            etat.bouclier = *actif;
            Ok(())
        }
        Action::ArmerContremesures { actif } => {
            if etat.tutoriel < TUTO_LIBRE || !etat.connecte(IdBatiment::Perimetre) {
                return Err(Refus::DemandeInvalide);
            }
            etat.contremesures_coupees = !*actif;
            Ok(())
        }
        Action::ChargerContremesures { objet, quantite } => {
            crate::contremesures::charger(d, etat, objet, *quantite)
        }
        Action::RetirerContremesures { objet, quantite } => {
            crate::contremesures::retirer(etat, objet, *quantite)
        }
        Action::PresenterEpreuve { piece, montage } => {
            crate::epreuves::presenter(d, etat, piece, montage, maintenant)
        }
        Action::PresenterEpreuveLigue { reponse } => {
            crate::epreuves_ligue::presenter(etat, reponse, maintenant)
        }
        Action::PoserGenerateur { objet } => colonie::poser_generateur(d, etat, objet),
        Action::PoserRadar { objet } => colonie::poser_radar(d, etat, objet),
        Action::RetirerRadar => {
            let objet = etat
                .radar_perimetre
                .take()
                .ok_or(Refus::EmplacementInconnu)?;
            etat.ajouter(&objet, 1.0);
            Ok(())
        }
        Action::RetirerGenerateur { position } => {
            if *position >= etat.dome.len() {
                return Err(Refus::EmplacementInconnu);
            }
            let objet = etat.dome.remove(*position);
            etat.ajouter(&objet, 1.0);
            // Le bouclier ne garde pas plus de PV que ses générateurs n'en donnent.
            etat.bouclier_pv = etat.bouclier_pv.min(crate::dome::pv_max(d, etat));
            Ok(())
        }
        Action::ChargerRaffinerie { kg } => ateliers::charger_raffinerie(d, etat, kg),
        Action::ChargerRecycleur { kg } => ateliers::charger_recycleur(d, etat, kg),
        Action::RecyclageAuto { actif } => ateliers::recyclage_auto(d, etat, actif),
        Action::Charger {
            batiment,
            objet,
            quantite,
        } => energie::charger(d, etat, batiment, objet, quantite),
        Action::ChargerMinerai => ateliers::charger_minerai(d, etat, maintenant),
        Action::ChargerMunitions => charger_munitions(d, etat, maintenant),
        Action::OrdonnerRaffinerie { objet, rang } => {
            let mut file = file_raffinerie(d, etat);
            let Some(i) = file.iter().position(|o| o == objet) else {
                return Err(Refus::ObjetAbsent);
            };
            let o = file.remove(i);
            file.insert((*rang).min(file.len()), o);
            etat.raffinerie.ordre = file;
            Ok(())
        }
        Action::Vider {
            batiment,
            partie,
            objet,
        } => ateliers::vider(d, etat, batiment, partie, objet.as_deref()),
        Action::PoserModule { batiment, objet } => colonie::poser_module(d, etat, batiment, objet),
        Action::RetirerModule { batiment, objet } => {
            colonie::retirer_module(d, etat, batiment, objet)
        }
        Action::PoserModuleTir { ligne, objet } => {
            crate::perimetre::poser_module(d, etat, *ligne, objet)
        }
        Action::Tranchees { ordre } => tranchees::ordonner(d, etat, ordre, maintenant),
        Action::RetirerModuleTir { ligne } => crate::perimetre::retirer_module(etat, *ligne),
        Action::PoserModuleLigne { batiment, ligne } => {
            crate::modules_ligne::poser(d, etat, *batiment, *ligne)
        }
        Action::MettreTrainEnService { wagons } => {
            crate::fret::mettre_en_service(d, etat, *wagons, maintenant)
        }
        Action::AttelerWagons { wagons } => crate::fret::atteler(d, etat, *wagons, maintenant),
        Action::RangerTrain => crate::fret::ranger(d, etat, maintenant),
        Action::MonterTourelleTrain { objet } => {
            crate::fret::monter_tourelle(d, etat, objet, maintenant)
        }
        Action::DemonterTourelleTrain { position } => {
            crate::fret::demonter_tourelle(d, etat, *position, maintenant)
        }
        Action::MunitionsTrain { objet, kg } => {
            crate::fret::regler_munitions(d, etat, objet, *kg, maintenant)
        }
        Action::RavitaillerBastionTrain {
            bastion,
            munitions_kg,
            carburant_kg,
            plaques,
        } => crate::fret::livrer_bastion(
            d,
            etat,
            *bastion,
            *munitions_kg,
            *carburant_kg,
            *plaques,
            maintenant,
        )
        .map(|_| ()),
        Action::RetirerModuleLigne { batiment, ligne } => {
            crate::modules_ligne::retirer(d, etat, *batiment, *ligne)
        }
        Action::ReglerRavitaillement {
            ligne,
            seuil_pct,
            quantite_kg,
        } => crate::modules_ligne::regler(etat, *ligne, *seuil_pct, *quantite_kg),
        Action::Fusionner { objet, fois } => ateliers::fusionner(d, etat, objet, fois),
        Action::LancerAtelier {
            batiment,
            recette,
            quantite,
            ensuite,
        } => crate::ateliers::lancer(d, etat, *batiment, recette, *quantite, *ensuite, maintenant),
        Action::LancerChaine {
            batiment,
            recette,
            quantite,
        } => crate::chaine::lancer(d, etat, *batiment, recette, *quantite, maintenant),
        Action::CompleterChaine => crate::chaine::completer(d, etat, maintenant),
        Action::LivrerCommandeJour { objet } => {
            crate::commandes_jour::livrer(d, etat, objet, maintenant)
        }
        Action::RetirerCommande { batiment, rang } => {
            crate::ateliers::retirer(etat, *batiment, *rang)
        }
        Action::GarderEnStock {
            batiment,
            recette,
            stock,
        } => crate::ateliers::garder(d, etat, *batiment, recette, *stock, maintenant),
        Action::PoserKit {
            flotte,
            position,
            kit,
        } => crate::kits::poser(d, etat, *flotte, *position, kit),
        Action::FusionnerKits { kit, niveau } => crate::kits::fusionner(d, etat, kit, *niveau),
        Action::ChoisirPlanFusion { objet } => ateliers::choisir_plan_fusion(d, etat, objet),
        Action::SauvegarderLigne { ligne, montage } => {
            crate::faconneuse::sauvegarder(d, etat, usize::from(*ligne), montage)
        }
        Action::SauvegarderPlan { montage } => {
            crate::faconneuse::sauvegarder_plan(d, etat, montage)
        }
        Action::SauvegarderMontage { recette, plan } => {
            crate::montages::sauvegarder(d, etat, recette, plan)
        }
        Action::SauvegarderProgramme { recette, programme } => {
            crate::programmes::sauvegarder(d, etat, recette, programme)
        }
        Action::RendreSpeciale {
            commande,
            prototype,
        } => crate::speciales::rendre(d, etat, commande, prototype, maintenant),
        Action::GouterPlat { montage } => crate::cuisine::gouter(d, etat, montage, maintenant),
        Action::SauvegarderCuisine { ligne, montage } => {
            crate::cuisine::sauvegarder(d, etat, usize::from(*ligne), montage, maintenant)
        }
        Action::LancerCuisine { ligne, fournees } => {
            crate::cuisine::lancer(d, etat, usize::from(*ligne), *fournees)
        }
        Action::ChoisirRecette {
            batiment,
            recette,
            quantite,
        } => ateliers::choisir_recette(d, etat, batiment, recette, quantite),
        Action::FaireTournerLigne {
            ligne,
            marche,
            quantite,
        } => ateliers::faire_tourner_ligne(etat, ligne, marche, quantite),
        Action::Acheter {
            objet,
            quantite,
            ville,
        } => commerce::acheter(d, etat, objet, quantite, ville, maintenant),
        Action::RejoindreLigue { ligue } => tutoriel::rejoindre_ligue(d, etat, ligue, maintenant),
        Action::SouscrireContrat { compagnie } if compagnie == crate::leplein::COMPAGNIE => {
            abonnement_permis(etat, etat.contrat_actif(compagnie, maintenant))?;
            crate::leplein::souscrire(d, etat, maintenant)
        }
        Action::ContribuerChantier {
            chantier,
            tx,
            quantite,
        } => crate::chantiers::contribuer(d, etat, chantier, *tx, *quantite, maintenant),
        Action::AbonnerReseau { reseau } => {
            // Le programme d'aide (réseaux offerts) finit avant le grade : le colon qui en sort peut s'abonner.
            abonnement_permis(
                etat,
                etat.sortie_aide.is_some() || crate::reseaux::actif(etat, reseau, maintenant),
            )?;
            crate::reseaux::abonner(d, etat, reseau, maintenant)
        }
        Action::ContratSecurite { contrat } => {
            crate::securite::signer(d, etat, contrat, maintenant)
        }
        Action::PleinAutomatique { combustible } => {
            crate::leplein::choisir(d, etat, combustible.as_deref(), maintenant)
        }
        Action::SouscrireContrat { compagnie } => {
            commerce::souscrire_contrat(d, etat, compagnie, maintenant)
        }
        Action::ChoisirMetropole { ville } => {
            let ville = d.ville(ville).ok_or(Refus::DemandeInvalide)?;
            etat.metropole = ville.id.clone();
            Ok(())
        }
        Action::SuivreMission { mission } => tutoriel::suivre_mission(d, etat, mission, maintenant),
        Action::Vendre {
            objet,
            quantite,
            compagnie,
        } => commerce::vendre(d, etat, objet, quantite, compagnie, maintenant),
        Action::VendreLot {
            compagnie,
            articles,
        } => {
            // Les lots viennent après la prise en main, qui fait vendre un objet à la fois.
            if etat.tutoriel < TUTO_LIBRE {
                return Err(Refus::DemandeInvalide);
            }
            vendre(d, etat, compagnie, articles, maintenant)
        }
        Action::CommanderPanier {
            compagnie,
            articles,
            ville,
        } => commander_panier(d, etat, compagnie, articles, ville.as_deref(), maintenant),
    }
}

/// Articles d'un lot ou d'un panier : au moins un, chaque objet une seule fois, au plus `LOT_MAX`.
fn articles_valides(articles: &[Materiau]) -> Result<(), Refus> {
    if articles.is_empty() || articles.len() > LOT_MAX {
        return Err(Refus::DemandeInvalide);
    }
    for (i, a) in articles.iter().enumerate() {
        if articles[..i].iter().any(|b| b.objet == a.objet) {
            return Err(Refus::DemandeInvalide);
        }
    }
    Ok(())
}

/// Vend un ou plusieurs objets à une compagnie (D529, D571) : elle envoie un seul cargo, qui paie à
/// son arrivée ; la taxe porte sur le total, la course est comptée une fois.
fn vendre(
    d: &Donnees,
    etat: &mut EtatBase,
    compagnie: &str,
    articles: &[Materiau],
    maintenant: i64,
) -> Result<(), Refus> {
    articles_valides(articles)?;
    // Pendant la prise en main, on ne vend qu'à l'étape prévue, un objet à la fois.
    let premiere = etat.tutoriel == TUTO_VENDRE_MINERAI;
    let deuxieme = etat.tutoriel == TUTO_REVENDRE;
    if etat.tutoriel < TUTO_LIBRE && (!(premiere || deuxieme) || articles.len() > 1) {
        return Err(Refus::DemandeInvalide);
    }
    // Le cours du jour de la Métropole de l'acheteur (D582).
    let ville = &d.ville_de(compagnie).id;
    let planete_ville = d.planete_de_ville(ville).map(|p| p.id.clone());
    let taxe_exotique = planete_ville
        .as_deref()
        .map_or(0, |p| crate::parlement::lois_de(etat, p).taxe_exotique_pct);
    let mut valeur = 0.0;
    let mut taxe_parlement = 0.0;
    for a in articles {
        let fiche = d.objet(&a.objet).ok_or(Refus::PasRachete)?;
        // L'exotique d'une autre planète : son prix ne suit que le stock, pas le cours (D287, D601).
        // D800 : la victoire à l'Effort de Guerre fait racheter l'exotique plus cher.
        let bonus = crate::effort::facteur_rachat(d, etat, &a.objet, maintenant);
        let prix = match d.rachat(&a.objet, compagnie) {
            Some(prix) => prix * cours_du_jour(d, etat, ville, &a.objet, maintenant) * bonus,
            None => {
                d.rachat_etranger(compagnie, &a.objet)
                    .ok_or(Refus::PasRachete)?;
                // D287 : le prix suit le stock de la Métropole, kilo après kilo, et la vente l'augmente.
                let q = a.quantite.max(0.0);
                let total = crate::exotique::vendre(d, etat, ville, &a.objet, q, maintenant)
                    .ok_or(Refus::PasRachete)?;
                // D290 : la taxe du Parlement se retire du cours ; elle va au Trésor public.
                let prix = if q > 0.0 { total / q } else { 0.0 } * bonus;
                let taxe = prix * f64::from(taxe_exotique) / 100.0;
                taxe_parlement += a.quantite * taxe;
                prix - taxe
            }
        };
        if !quantite_valide(a.quantite) || (!fiche.vrac && a.quantite.fract() != 0.0) {
            return Err(Refus::QuantiteInvalide);
        }
        prendre(etat, &a.objet, a.quantite)?;
        valeur += a.quantite * prix;
    }
    if etat.commandes.len() >= etat.quais(d) {
        return Err(Refus::QuaisOccupes);
    }
    if let Some(p) = &planete_ville {
        crate::parlement::verser(etat, p, (taxe_parlement + 1e-9).floor() as i64);
    }
    // D658 : vendre du minerai à un acheteur de sa planète laisse supposer des déchets.
    let chez_soi = d.planete_de_ville(&etat.metropole).map(|p| p.id.clone());
    if planete_ville.is_some() && planete_ville == chez_soi {
        for a in articles {
            etat.dechets_attendus_kg += crate::capitale::dechets_attendus(d, &a.objet, a.quantite);
        }
    }
    envoyer_vente(
        d, etat, compagnie, articles, valeur, maintenant, premiere, deuxieme,
    );
    if premiere {
        etat.tutoriel = TUTO_OUVRIR_RADIO;
    } else if deuxieme {
        etat.tutoriel = TUTO_RETAPER;
    }
    Ok(())
}

/// Le cargo d'une vente (D529, D571) : un arrondi pour tout le lot, la décote de la première vente, la
/// taxe, la course ; il part vers la base et paie à son arrivée.
#[allow(clippy::too_many_arguments)]
fn envoyer_vente(
    d: &Donnees,
    etat: &mut EtatBase,
    compagnie: &str,
    articles: &[Materiau],
    valeur: f64,
    maintenant: i64,
    premiere: bool,
    deuxieme: bool,
) {
    let regles = &d.metropole.regles;
    // Un seul arrondi pour tout le lot, au TX du dessous.
    let brut_tx = (valeur + 1e-9).floor() as i64;
    // Première vente de la prise en main : le pilote rabote le prix (qualité, cours).
    let decote_tx = if premiere {
        brut_tx * (regles.decote_qualite_pct + regles.baisse_cours_pct) / 100
    } else {
        0
    };
    let paye_tx = brut_tx - decote_tx;
    // Le classement des Traders compte le volume des ventes (D801).
    etat.ventes_tx += paye_tx as f64;
    let taxe_tx = paye_tx * regles.taxe_pct / 100;
    // Deuxième vente : la nouvelle compagnie offre la course (D539). Sous contrat, pas de course
    // non plus (D554). Sinon, une seule course pour tout le lot (D571).
    let course_tx = if deuxieme || etat.contrat_actif(compagnie, maintenant) {
        0
    } else {
        frais_port(d, etat, d.ville_de(compagnie).course_tx).min(paye_tx - taxe_tx)
    };
    let delai = delai_cargo(d, etat, compagnie);
    let premier = &articles[0];
    etat.commandes.push(Commande {
        compagnie: compagnie.to_string(),
        objet: premier.objet.clone(),
        quantite: premier.quantite,
        brut_tx,
        course_tx,
        taxe_tx,
        net_tx: paye_tx - taxe_tx - course_tx,
        decote_tx,
        depart: maintenant,
        arrivee: maintenant + delai,
        scripte: etat.tutoriel < TUTO_LIBRE,
        achat: false,
        plein: false,
        lignes: if articles.len() > 1 {
            articles.to_vec()
        } else {
            Vec::new()
        },
    });
}

/// Livre la commande du jour de la Capitale (D289, D839, D750, D751), comme une vente : tous ses minerais, en
/// entier, dans un seul cargo. Une commande dont un minerai a déjà été livré est remportée : fermée.
fn livrer_commande_du_jour(d: &Donnees, etat: &mut EtatBase, maintenant: i64) -> Result<(), Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    // D839 : la commande est celle de la Capitale de sa planète.
    let commandes = crate::commandes_metropoles::de_la_planete_de(d, &etat.metropole, maintenant);
    if commandes.is_empty()
        || commandes
            .iter()
            .any(|c| crate::commandes_metropoles::livre(&etat.commandes_livrees, &c.id) > 1e-6)
    {
        return Err(Refus::CommandeFermee);
    }
    if etat.structures_hs.contains(crate::superviseurs::CAPITALE) {
        return Err(Refus::StructureHorsService);
    }
    if etat.commandes.len() >= etat.quais(d) {
        return Err(Refus::QuaisOccupes);
    }
    if commandes
        .iter()
        .any(|c| etat.stock(&c.objet) + EPSILON < c.quantite_kg)
    {
        return Err(Refus::ObjetAbsent);
    }
    let mut articles = Vec::new();
    let mut valeur = 0.0;
    for c in &commandes {
        prendre(etat, &c.objet, c.quantite_kg)?;
        // D658 : vendre du minerai laisse supposer des déchets.
        etat.dechets_attendus_kg += crate::capitale::dechets_attendus(d, &c.objet, c.quantite_kg);
        articles.push(Materiau {
            objet: c.objet.clone(),
            quantite: c.quantite_kg,
        });
        valeur += c.quantite_kg * c.prix_tx_kg;
    }
    // Le cargo va à la Capitale : son trajet et sa course sont ceux de la Métropole la plus proche.
    let compagnie = crate::superviseurs::CAPITALE.to_string();
    envoyer_vente(
        d, etat, &compagnie, &articles, valeur, maintenant, false, false,
    );
    for c in commandes {
        etat.commandes_livrees.insert(c.id.clone(), c.quantite_kg);
        etat.livraisons
            .push(crate::commandes_metropoles::Livraison {
                commande: c.id,
                kg: c.quantite_kg,
            });
    }
    Ok(())
}

/// D1161 : livre un besoin du jour de la Capitale : en entier, dans un cargo ; payé au prix de la Capitale (une vente,
/// avec sa taxe), plus la prime du Trésor de la planète (dans la limite de sa caisse, versée au départ).
fn livrer_besoin(
    d: &Donnees,
    etat: &mut EtatBase,
    objet: &str,
    maintenant: i64,
) -> Result<(), Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    let Some(besoin) = etat
        .besoins_capitale
        .iter()
        .find(|b| b.objet == objet && b.debut <= maintenant && maintenant < b.fin)
        .cloned()
    else {
        return Err(Refus::CommandeFermee);
    };
    if crate::commandes_metropoles::livre(&etat.commandes_livrees, &besoin.id) > 1e-6 {
        return Err(Refus::CommandeFermee);
    }
    if etat.structures_hs.contains(crate::superviseurs::CAPITALE) {
        return Err(Refus::StructureHorsService);
    }
    if etat.commandes.len() >= etat.quais(d) {
        return Err(Refus::QuaisOccupes);
    }
    let articles: Vec<Materiau> = if objet == d.flottes.unites.repas.objet {
        // D1460 : des rations simples ; les plats de la Cuisine en valent plusieurs.
        crate::vivres::prendre(d, &mut etat.entrepot, besoin.quantite, true)
            .ok_or(Refus::ObjetAbsent)?
            .0
            .into_iter()
            .map(|(objet, quantite)| Materiau { objet, quantite })
            .collect()
    } else {
        if etat.stock(objet) + EPSILON < besoin.quantite {
            return Err(Refus::ObjetAbsent);
        }
        prendre(etat, objet, besoin.quantite)?;
        vec![Materiau {
            objet: objet.to_string(),
            quantite: besoin.quantite,
        }]
    };
    let compagnie = crate::superviseurs::CAPITALE.to_string();
    envoyer_vente(
        d,
        etat,
        &compagnie,
        &articles,
        besoin.quantite * besoin.prix_tx,
        maintenant,
        false,
        false,
    );
    // La prime du Trésor, dans la limite de sa caisse.
    let caisse = (etat.caisse.tresor_tx - etat.caisse.verse_tx).max(0);
    let prime = ((besoin.quantite * besoin.prime_tx + 1e-9).floor() as i64).min(caisse);
    if prime > 0 {
        etat.tx += prime;
        etat.caisse.verse_tx += prime;
        crate::journal::noter(
            etat,
            maintenant,
            crate::journal::Evenement::AidePublique {
                aide: "besoin_capitale".into(),
                tx: prime,
            },
        );
    }
    etat.commandes_livrees
        .insert(besoin.id.clone(), besoin.quantite);
    etat.livraisons
        .push(crate::commandes_metropoles::Livraison {
            commande: besoin.id,
            kg: besoin.quantite,
        });
    Ok(())
}

/// Commande le panier d'une enseigne (D574) : payé à la commande, un seul cargo, un seul Quai. Un
/// combustible se fait livrer : la livraison est comptée une fois pour tout le panier (D544).
/// Les recrues que demande cet achat (D1338 : une unité terrane se forme avec celles de la Caserne).
fn recrues_voulues(d: &Donnees, objet: &str, quantite: f64) -> f64 {
    if crate::caserne::demande_recrues(d, objet) {
        quantite * crate::caserne::par_unite(d)
    } else {
        0.0
    }
}

/// Refuse l'achat si la Caserne n'a pas ces recrues.
fn verifier_recrues(etat: &EtatBase, recrues: f64) -> Result<(), Refus> {
    if crate::caserne::recrues(etat) < recrues - EPSILON {
        return Err(Refus::RecruesManquantes);
    }
    Ok(())
}

fn commander_panier(
    d: &Donnees,
    etat: &mut EtatBase,
    compagnie: &str,
    articles: &[Materiau],
    ville: Option<&str>,
    maintenant: i64,
) -> Result<(), Refus> {
    articles_valides(articles)?;
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    let ville = ville
        .or(Some(etat.metropole.as_str()))
        .and_then(|v| d.ville(v))
        .unwrap_or_else(|| d.ville_proche());
    let mut prix_tx = 0;
    let mut combustibles_tx = 0;
    let mut poids = Vec::new();
    let mut recrues = 0.0;
    for a in articles {
        let fiche = d.objet(&a.objet).ok_or(Refus::PasEnVente)?;
        let article = d
            .metropole
            .articles
            .iter()
            .filter(|x| x.objet == a.objet && x.compagnie == compagnie)
            .max_by_key(|x| x.achat.is_some())
            .ok_or(Refus::PasEnVente)?;
        let prix = article.achat.ok_or(Refus::PasEnVente)?;
        if !article.ouvert_a(etat.ligue) {
            return Err(Refus::ReserveLigue);
        }
        article.encore_vendu(etat)?;
        recrues += recrues_voulues(d, &a.objet, a.quantite);
        if !quantite_valide(a.quantite) || (!fiche.vrac && a.quantite.fract() != 0.0) {
            return Err(Refus::QuantiteInvalide);
        }
        let ligne = prix_achat(
            a.quantite,
            prix * cours_du_jour(d, etat, &ville.id, &a.objet, maintenant),
        );
        prix_tx += ligne;
        poids.push((a.objet.as_str(), a.quantite * fiche.poids_kg));
        if fiche.categorie == "combustible" {
            combustibles_tx += ligne;
        }
    }
    // Des combustibles : une livraison pour tout le panier, et la taxe sur leur montant (D582).
    let (livraison, taxe) = if combustibles_tx > 0 {
        (
            frais_port(d, etat, d.metropole.regles.livraison_tx),
            taxe_combustible(d, etat, combustibles_tx),
        )
    } else {
        (0, 0)
    };
    let cout = prix_tx + taxe + livraison;
    if etat.tx < cout {
        return Err(Refus::TxInsuffisants);
    }
    if etat.commandes.len() >= etat.quais(d) {
        return Err(Refus::QuaisOccupes);
    }
    verifier_recrues(etat, recrues)?;
    place_commande(d, etat, &poids)?;
    if recrues > 0.0 {
        etat.ajouter(&crate::caserne::cle(), -recrues);
    }
    etat.tx -= cout;
    crate::tresor::percevoir(etat, taxe);
    let premier = &articles[0];
    etat.commandes.push(Commande {
        compagnie: compagnie.to_string(),
        objet: premier.objet.clone(),
        quantite: premier.quantite,
        brut_tx: prix_tx,
        course_tx: livraison,
        taxe_tx: taxe,
        net_tx: 0,
        decote_tx: 0,
        scripte: false,
        depart: maintenant,
        arrivee: maintenant + ville.delai_s,
        achat: true,
        plein: false,
        lignes: if articles.len() > 1 {
            articles.to_vec()
        } else {
            Vec::new()
        },
    });
    Ok(())
}

/// Temps de trajet du vaisseau d'une compagnie (secondes) : selon sa Métropole.
fn delai_cargo(d: &Donnees, etat: &EtatBase, compagnie: &str) -> i64 {
    let ville = d.ville_de(compagnie);
    if etat.tutoriel < TUTO_LIBRE {
        ville.delai_tutoriel_s
    } else {
        ville.delai_s
    }
}

/// Charge appliquée en ce moment, en pourcentage entier.
fn charge_actuelle(d: &Donnees, etat: &EtatBase) -> u32 {
    (bilan::calculer_avec(d, etat).charge * 100.0).round() as u32
}

/// Sans Régulateur, plus de mode AUTO : retour en MANUEL à la charge du moment.
fn quitter_auto(etat: &mut EtatBase, charge_avant: u32) {
    if etat.centrale.mode == Mode::Auto {
        etat.centrale.charge_pct = charge_avant;
        etat.centrale.mode = Mode::Manuel;
    }
}

/// Après un changement de niveau : la Centrale gagne ses nouvelles lignes et ses emplacements d'outils.
fn ajuster_emplacements(d: &Donnees, etat: &mut EtatBase) {
    let niveau = etat.niveau(IdBatiment::Centrale);
    etat.centrale
        .lignes
        .resize(d.centrale.lignes(niveau), Ligne::default());
    etat.centrale.outils.resize(d.centrale.outils(niveau), None);
}

/// On ne rétrograde pas un bâtiment dont les emplacements à perdre sont encore occupés.
fn verifier_retrogradation(
    d: &Donnees,
    etat: &EtatBase,
    batiment: IdBatiment,
    nouveau: u32,
) -> Result<(), Refus> {
    let occupe = Err(Refus::EmplacementsOccupes);
    match batiment {
        IdBatiment::Centrale => {
            let c = &etat.centrale;
            let lignes = d.centrale.lignes(nouveau);
            if c.lignes.iter().skip(lignes).any(|l| !l.est_vide()) {
                return occupe;
            }
            if c.outils
                .iter()
                .skip(d.centrale.outils(nouveau))
                .any(|o| o.is_some())
            {
                return occupe;
            }
            // Ni pièce au-delà des emplacements du niveau visé, ni génération trop haute pour lui (D578).
            let generation_max = d.centrale.generation_max(nouveau);
            let places = d.centrale.emplacements_etage(nouveau);
            let de_trop = |l: &Ligne| {
                Piece::TOUTES.iter().any(|&piece| {
                    l.etage(piece).iter().enumerate().any(
                        |(place, g)| matches!(g, Some(g) if place >= places || *g > generation_max),
                    )
                })
            };
            if c.lignes.iter().any(de_trop) {
                return occupe;
            }
        }
        IdBatiment::Foreuse => {
            if etat.foreuse.robots.len() > d.production.foreuse.places_robots(nouveau) {
                return occupe;
            }
        }
        IdBatiment::Spatioport => {
            let regles = &d.production.spatioport;
            // D951 : le train en service garde le dernier emplacement.
            let libres = (regles.flottes(nouveau) as usize)
                .saturating_sub(usize::from(etat.train.is_some()));
            let formees = etat.flottes.iter().skip(libres);
            let places = regles.places(nouveau);
            if etat.hangar.len() > places
                || vaisseaux_en_flotte(etat) > crate::metiers::vehicules_max(d, etat, places)
                || formees.into_iter().any(|f| !f.vaisseaux.is_empty())
            {
                return occupe;
            }
        }
        IdBatiment::Perimetre => {
            // D1548 : un module de tir ne reste pas dans une ligne qui se ferme.
            let lignes = crate::perimetre::places(d, nouveau).len();
            if etat.tourelles.len() > d.production.perimetre.places(nouveau)
                || etat.modules_tir.keys().any(|&l| l >= lignes)
            {
                return occupe;
            }
        }
        IdBatiment::Commandement => {
            let regles = &d.production.commandement;
            if etat.commandement.personnel.len() + etat.commandement.baies.len()
                > regles.places(nouveau)
                || etat.places_batiments(d).0 > d.batiments.regles.places(nouveau)
            {
                return occupe;
            }
        }
        _ => {}
    }
    Ok(())
}

/// Le geste attendu à l'étape en cours de la prise en main.
fn geste_attendu(d: &Donnees, etat: &EtatBase) -> Action {
    let visiter = |lieu| Action::Visiter { lieu };
    let relancer = |batiment| Action::Relancer { batiment };
    match etat.tutoriel {
        TUTO_TRANSFERER_IA => Action::TransfererIa,
        TUTO_OUVRIR_CENTRALE => visiter(LieuVisite::Centrale),
        TUTO_ALLUMER_CENTRALE => Action::AllumerCentrale,
        TUTO_REBRANCHER_COMMANDEMENT => relancer(IdBatiment::Commandement),
        TUTO_ACTIVER_QUAI => relancer(IdBatiment::Quai),
        TUTO_OUVRIR_ENTREPOT | TUTO_VOIR_ROBOTS => visiter(LieuVisite::Entrepot),
        TUTO_OUVRIR_METROPOLE => visiter(LieuVisite::Metropole),
        etape @ (TUTO_VENDRE_MINERAI | TUTO_REVENDRE) => Action::Vendre {
            objet: "minerai_brut".into(),
            compagnie: if etape == TUTO_REVENDRE {
                d.ville_proche().acheteur.clone()
            } else {
                d.ville_eloignee().acheteur.clone()
            },
            quantite: etat.stock("minerai_brut").floor(),
        },
        TUTO_OUVRIR_RADIO => visiter(LieuVisite::Radio),
        TUTO_FERMER_RADIO => visiter(LieuVisite::RadioFermee),
        TUTO_COMMANDER_REPAIR => Action::CommanderRepair {
            points: (1..=99)
                .rev()
                .find(|&p| prix_repair(d, etat.niveau_base(), p) <= etat.tx)
                .unwrap_or(1),
        },
        TUTO_RELANCER_FOREUSE => relancer(IdBatiment::Foreuse),
        TUTO_POSER_ROBOTS => Action::PoserRobot { generation: 1 },
        TUTO_VIDER_FOREUSE => Action::ViderForeuse,
        TUTO_RETIRER_ROBOTS => Action::RetirerRobot { position: 0 },
        TUTO_AFFECTER_MAINTENANCE => Action::AffecterMaintenance { generation: None },
        TUTO_REPARER_BASE => Action::ReparerBase,
        TUTO_RETAPER => Action::Ameliorer {
            batiment: crate::choix::a_retaper(d, etat),
        },
        TUTO_REGLER_CHARGE => Action::ReglerPuissance {
            mode: Mode::Manuel,
            charge_pct: 75,
        },
        TUTO_OUVRIR_ANNONCES => Action::SuivreMission {
            mission: d.missions.tutoriel.clone(),
        },
        TUTO_OUVRIR_PLANETE => visiter(LieuVisite::Planete),
        TUTO_DECOUVRIR_CARTE => visiter(LieuVisite::RepereMission),
        TUTO_ACTIVER_SPATIOPORT => relancer(IdBatiment::Spatioport),
        TUTO_FORMER_FLOTTE => Action::FormerFlotte {
            flotte: 0,
            position: 0,
        },
        etape @ (TUTO_CHARGER_PIECES | TUTO_MONTER) => {
            // Dans l'ordre : les équipements, puis ce qui va dedans.
            let manque = |objet: &&String| match etape {
                TUTO_MONTER => etat.flottes[0].soute.contains_key(*objet),
                _ => etat.stock(objet) >= 1.0,
            };
            let pieces = pieces_du_buggy(d);
            let objet = pieces.iter().find(manque).cloned();
            let objet = objet.unwrap_or_default();
            if etape == TUTO_MONTER {
                Action::MonterEquipement {
                    flotte: 0,
                    position: 0,
                    objet,
                }
            } else {
                Action::ChargerSoute {
                    flotte: 0,
                    objet,
                    quantite: 1.0,
                    position: None,
                }
            }
        }
        TUTO_ARRETER => Action::Arreter { flotte: 0 },
        TUTO_RECUPERER => Action::Recuperer { flotte: 0 },
        TUTO_LIVRER => Action::Livrer { flotte: 0 },
        TUTO_ACHETER_CARBURANT => Action::AcheterSurPlace {
            flotte: 0,
            objet: "carburant".into(),
            quantite: 300.0,
        },
        TUTO_DECHARGER => Action::Decharger { flotte: 0 },
        TUTO_RELANCER_PERIMETRE => relancer(IdBatiment::Perimetre),
        TUTO_POSER_TOURELLES => Action::PoserTourelle {
            objet: crate::armes::VIEUX_STOCK.into(),
            ligne: None,
        },
        TUTO_RAFFINER => Action::ChargerRaffinerie {
            kg: etat.stock("minerai_brut"),
        },
        TUTO_CREDIT => Action::EmprunterDepart,
        etape => {
            let [x, y] = destination_attendue(d, etat, etape).unwrap_or(etat.position(d));
            Action::Deplacer { flotte: 0, x, y }
        }
    }
}

/// Une partie jouée d'une traite jusqu'à la moitié de la prise en main (D541) : la base est
/// retapée, il reste la Centrale à pousser. Outil de test, pour ne pas tout rejouer.
pub fn mi_parcours(planete: &str, maintenant: i64) -> Result<EtatBase, Refus> {
    let d = crate::donnees::donnees_de(planete);
    let mut etat = EtatBase::arrivee_avec(d, maintenant);
    while etat.tutoriel < TUTO_REGLER_CHARGE {
        let geste = geste_attendu(d, &etat);
        jouer(&mut etat, &geste, maintenant)?;
    }
    etat.metropole = d.ville_proche().id.clone();
    Ok(etat)
}

/// Toute la prise en main jouée comme un joueur pressé (le simulateur d'équilibrage, D871) : chaque geste dès
/// qu'il est possible, sinon on attend 20 s (un trajet, un cargo). Rend la base en jeu libre et l'heure de la fin.
pub fn prise_en_main_jouee(planete: &str, debut: i64) -> Result<(EtatBase, i64), Refus> {
    prise_en_main_choisie(planete, debut, 0)
}

/// La même, en prenant à chaque choix (D1365) l'option de ce rang, ou la dernière.
pub fn prise_en_main_choisie(
    planete: &str,
    debut: i64,
    rang: usize,
) -> Result<(EtatBase, i64), Refus> {
    let d = crate::donnees::donnees_de(planete);
    let mut etat = EtatBase::arrivee_avec(d, debut);
    let fin = prise_en_main_par(&mut etat, debut, rang, &mut |e, a, t| jouer(e, a, t))?;
    Ok((etat, fin))
}

/// La même, chaque geste passant par `geste` : le simulateur y met les demandes au vrai serveur.
pub fn prise_en_main_par(
    etat: &mut EtatBase,
    debut: i64,
    rang: usize,
    geste: &mut dyn FnMut(&mut EtatBase, &Action, i64) -> Result<(), Refus>,
) -> Result<i64, Refus> {
    let d = etat.donnees();
    let mut maintenant = debut;
    // Garde-fou : une semaine au plus.
    while etat.tutoriel < TUTO_LIBRE {
        if maintenant > debut + 7 * 86_400 {
            return Err(Refus::DemandeInvalide);
        }
        if let Some(c) = crate::choix::ouvert(d, etat) {
            let choisir = Action::Choisir {
                choix: c.id.clone(),
                option: c.option[rang.min(c.option.len() - 1)].id.clone(),
            };
            geste(etat, &choisir, maintenant)?;
        }
        let avant = etat.tutoriel;
        let attendu = geste_attendu(d, etat);
        if geste(etat, &attendu, maintenant).is_err() || etat.tutoriel == avant {
            maintenant += 20;
            temps::avancer_avec(d, etat, maintenant);
        }
    }
    Ok(maintenant)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod essais_vehicules;
