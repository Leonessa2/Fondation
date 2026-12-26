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
        /// D994 : louer les robots ouvriers à Agency au lieu de prendre ceux de l'inventaire.
        #[serde(default)]
        louer: bool,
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
    /// D986 : Sellr loue `nombre` ROBX de cette génération, sur la durée de rang `duree`.
    LouerRobots {
        generation: u8,
        nombre: u32,
        duree: usize,
    },
    /// D986 : Open Security loue `nombre` tourelles.
    LouerTourelles {
        objet: String,
        nombre: u32,
        duree: usize,
    },
    /// D986 : une équipe d'Agency écourte l'attente de ce bâtiment.
    EquipeBatiment {
        batiment: IdBatiment,
    },
    /// D986 : une équipe d'Agency au Chantier, quelques heures.
    EquipeChantier,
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
    /// D976 : remplir le Réservoir de la flotte, à la base, avec le carburant de la Cuve.
    RemplirReservoir {
        flotte: usize,
    },
    /// D976 : vider le Réservoir de la flotte dans la Cuve (le carburant va d'abord à la Centrale, comme au déchargement).
    ViderReservoir {
        flotte: usize,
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
    /// Vider le stockage d'un bâtiment de production vers l'Entrepôt (D572) ; D1475 : ou seulement son Entrée ou sa Sortie.
    Vider {
        batiment: IdBatiment,
        #[serde(default)]
        partie: Option<stockage::Partie>,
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

    /// D1148 (Preda, 17/12 : « chaque ligne doit pouvoir choisir son moule de sortie ») : le moule du poste de coulée
    /// de la Fonderie qui nourrit la ligne `poste` de la Façonneuse.
    ChoisirMoulePoste {
        poste: u8,
        moule: String,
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
    /// D1558 : ce que fait la ligne 1 du Chantier.
    ChoisirTacheChantier {
        tache: TacheChantier,
    },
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
    /// Choisir ce que traite une ligne de la Raffinerie : le minerai brut chargé ou une roche
    /// (aucune : à l'arrêt) (D549).
    ChoisirEntreeRaffinerie {
        ligne: usize,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        entree: Option<String>,
    },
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

/// Pourquoi une action est refusée. L'interface traduit ces codes (`client/src/textes/fr.json`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Refus {
    DemandeInvalide,
    /// La commande de la Métropole est remplie, finie ou inconnue (D289).
    CommandeFermee,
    NiveauMax,
    NiveauMin,
    RechargeEnCours,
    /// D1812 : déjà trop de plateformes de surveillance.
    PlateformesMax,
    /// D1812 : une de ses plateformes surveille déjà cet endroit.
    DejaSurveille,
    /// D1812 : pas de Radar dans la soute de cette flotte.
    RadarManquant,
    /// D1814 : cette flotte n'appelle plus de Logistic (repartie, ou déjà dépannée).
    DepannageFini,
    /// D1814 : rien d'utile à cette flotte dans la soute du Logistic.
    RienPourElle,
    /// D1860 : il manque des plaques ou du carburant pour ce convoi.
    ConvoiIncomplet,
    /// D1862 : l'escorte choisie n'est plus disponible à ce prix.
    EscortePartie,
    /// D1814 : le propriétaire de la flotte n'a plus de TX pour payer.
    VoisinSansTx,
    /// On ne change de ligue qu'une fois tous les 7 jours (D584).
    LigueTropTot,
    /// Les ligues s'ouvrent à la moitié du jeu : Commandement au niveau voulu (D614).
    LiguePasEncore,
    TxInsuffisants,
    MateriauxInsuffisants,
    CpuInsuffisant,
    /// D1475 : cet atelier n'a pas de plan choisi qui prend cette matière.
    PlanRequis,
    /// D1603 : cette recette demande un atelier d'un niveau plus haut.
    AtelierTropBas,
    /// D1606 : l'emplacement est déjà au niveau de ce kit, ou plus haut.
    KitTropBas,
    /// D1607 : la file de l'atelier est pleine.
    FilePleine,
    /// D1610 : aucun plan de cette pièce dans le carnet de la Façonneuse.
    PlanManquant,
    /// D1610 : le plan demande des machines que le colon n'a pas, ou qu'une autre ligne emploie.
    MachinesManquantes,
    EtatTropBas,
    EmplacementsOccupes,
    EmplacementInconnu,
    EmplacementVide,
    PlusDePlace,
    ObjetAbsent,
    GenerationTropHaute,
    OutilDejaPose,
    RegulateurRequis,
    ReglageVerrouille,
    InstallationEnCours,
    StockPlein,
    EntrepotPlein,
    /// D976 : la Cuve de l'Entrepôt (les liquides) est pleine, ou n'a plus de ligne libre.
    CuvePleine,
    RienAReparer,
    /// D861 : le dépôt du bastion n'a plus de place pour ce que porte la flotte.
    DepotPlein,
    /// D1436 : la flotte n'a que le carburant qu'il lui faut pour rentrer.
    ReserveRetour,
    /// D862 : le bastion n'est pas infecté, il n'y a rien à nettoyer.
    BastionSain,
    /// D862 : réservé à une autre ligue (les munitions : les Workers).
    LigueRequise,
    RecetteInconnue,
    /// D1433 : une combinaison du plat n'a jamais été goûtée.
    PlatPasGoute,
    /// D1433 : le plat n'a pas les signes de la ration.
    PasLaRecette,
    /// D1433 : la ligne de la Cuisine finit d'abord ses fournées.
    LigneEnProduction,
    PasEnVente,
    PasRachete,
    QuantiteInvalide,
    QuaisOccupes,
    FlotteEnRoute,
    PasSurPlace,
    /// D1458 : un barrage ne s'attaque qu'avec une charge de brèche (marché noir) dans la soute.
    ChargeRequise,
    /// D1188 : la colonie détruite attend que son colon choisisse où la réinstaller.
    ColonieDetruite,
    /// D1191 : ce qui court (abonnement, contrat, location) ne se renouvelle qu'à l'approche de sa fin.
    RenouvellementTropTot,
    /// D1435 : les abonnements s'ouvrent au grade Major.
    GradeRequis,
    /// Pas de Tempête solaire en ce moment : les Métropoles ne donnent pas d'eau (D827). Plus servi
    /// depuis D853 (on charge l'eau dès qu'un feu brûle) ; gardé pour les textes.
    PasDeTempete,
    /// D853 : aucun feu ne brûle sur la planète, les Métropoles ne donnent pas d'eau.
    AucunFeu,
    /// D332 : aucun véhicule de la flotte ne porte de cuve.
    PasDeCuve,
    /// D332 : toutes les cuves de la flotte sont déjà pleines.
    CuvesPleines,
    /// D332 : ce module ne se pose pas sur cette structure.
    ModuleIncompatible,
    /// D973 : le châssis de ce véhicule ne porte pas cette famille de tourelles, ou cette plaque de blindage.
    ChassisIncompatible,
    /// D829 : la Métropole ou la Capitale est hors service (sabotée à 0 %).
    StructureHorsService,
    /// D1427 : ce projet de région est en travaux : on ne le finance pas de nouveau avant leur fin.
    TravauxEnCours,
    /// Aucune cuve pleine dans la flotte pour éteindre ce feu (D827, D334).
    PasAssezDEau,
    /// Aucun véhicule terrestre armé et debout dans la flotte (D603).
    SansArme,
    /// D1873 : ni Extracteur au sol, ni Foreuse de bord dans la flotte.
    ForeuseRequise,
    /// D1873 : un astéroïde demande un Extracteur qui vole.
    ExtracteurVolantRequis,
    /// D1875 : la flotte n'atteint aucune halte du fugitif à temps.
    FugitifHorsDePortee,
    /// D1877 : un médicament ne se confie qu'à un Intercepteur.
    IntercepteurRequis,
    /// D1877 : cette flotte est trop lente pour livrer à temps.
    TropLent,
    /// Cette ruche est détruite ; elle repoussera (D603).
    RucheDetruite,
    SoutePleine,
    /// D976 : le Réservoir de la flotte (ses liquides) est plein.
    ReservoirPlein,
    /// D985 : un prêt de Floresance est déjà en cours (ou le prêt de départ a été pris).
    PretEnCours,
    /// D988 : une recherche est déjà en cours.
    RechercheEnCours,
    /// D1651 : la colonie n'a pas de mécha.
    PasDeMecha,
    /// D1651 : le mécha est en panne : il attend la fin de ses réparations.
    MechaEnPanne,
    /// D1651 : ses équipements demandent plus que son générateur.
    MechaSansEnergie,
    /// D1651 : aucun étage à creuser : le chantier est fini.
    EtageFini,
    /// D986 : un ROBX loué ne se retire pas de la Foreuse avant la fin de sa location.
    RobotLoue,
    /// D986 : une équipe d'Agency est déjà au Chantier.
    DejaFait,
    /// D981 : la station est déployée : la replier d'abord.
    StationDeployee,
    /// D981 : une station ne saute pas vers une autre planète.
    StationSansSaut,
    /// D993 : l'Iris ne laisse passer que les flottes faites de véhicules Logistique.
    IrisLogistique,
    /// D1850 : le portefeuille atteint ce que permet le niveau de la Bourse.
    PlafondBourse,
    /// D1851 : déjà tous les ordres en attente que permet la Bourse.
    OrdresPleins,
    /// D1849 : l'Iris est fermée.
    IrisFermee,
    /// D994 : la mine n'a plus assez de cette roche (stock partagé par la planète).
    MineVide,
    /// D1104 : une ferme hydroponique ne vend ce produit qu'en sa saison.
    HorsSaison,
    /// D994 : une recherche se réalise au Chantier : il faut l'avoir construit, et assez de robots ouvriers.
    ChantierRequis,
    /// D1338 : un Marine demande dix recrues de la Caserne.
    RecruesManquantes,
    /// D1339 : il faut le Lance-missiles installé, un missile d'assaut chargé, une couvée à portée.
    LanceMissilesRequis,
    MissileManquant,
    /// D1403 : le train d'un Logisticien et ses commandes se gèrent depuis sa Gare : il faut l'avoir installée.
    GareRequise,
    /// D1332 : une recherche se choisit au Labo : il faut l'avoir construit (niveau 1 au moins).
    LaboRequis,
    /// D1101 : déjà tous ses tickets de PredaMillion cette semaine.
    TicketsEpuises,
    OuvriersManquants,
    /// D993 : un véhicule Logistique ne saute pas dans l'hyperespace (il passe l'Iris).
    SansHyperespace,
    LieuInaccessible,
    /// Prise par la marée (D695) : elle attend que la mer change, ou le remorquage.
    PriseParLaMaree,
    /// La flotte n'est pas prise par la marée : rien à remorquer.
    PasPrise,
    /// D1129 : pas assez de carburant pour tout le trajet : ravitailler la flotte, ou la faire remorquer.
    ASec,
    MissionTropDure,
    MissionDejaFaite,
    /// D1588 : une horde vient déjà sur la base : la dose attend.
    HordeDejaLa,
    /// D1588 : la dernière dose est trop récente.
    ToxineRepos,
    /// D1588 : ce nid n'a aucune unité prête : rien n'en sortirait.
    NidVide,
    FlotteMixte,
    VehiculeIncomplet,
    DejaMonte,
    /// D840 : le véhicule a déjà sa propulsion (Moteur ou Propulseur) ; démonter l'autre d'abord.
    PropulsionMontee,
    StockagePlein,
    EnergieInsuffisante,
    TropLourd,
    /// D978 : il faut le Packageur posé au Chantier pour emballer un colis.
    PackageurRequis,
    SourceFermee,
    /// D838 : cette ligne vient de changer de source, elle attend avant d'en changer encore.
    SourceTropTot,
    /// D572 : il faut d'abord poser le module qui ouvre cette fonction.
    ModuleRequis,
    /// D572 : ce bâtiment ne prend pas cet objet.
    ObjetRefuse,
    /// D598 : pour sauter, la flotte doit voler.
    NeVolePas,
    /// D598 : cette planète n'est pas à portée de saut.
    HorsDePortee,
    /// D598 : pas assez de carburant dans la soute pour ce saut.
    CarburantInsuffisant,
    /// D631 : ce point d'intérêt a déjà été récupéré, ou il a disparu.
    InteretPerdu,
    /// D638 : ce camp est déjà dénoncé ; les forces de l'ordre y sont passées.
    CampDenonce,
    /// D645 : cette annonce du Comptoir n'est plus là (achetée ou retirée).
    AnnoncePartie,
    /// D645 : trop d'annonces au Comptoir en même temps.
    TropDAnnonces,
    /// D646 : le Centre de recyclage n'en a plus autant d'occasion.
    PlusEnStock,
    /// D649 : le Parlement de cette planète interdit aux Traders étrangers d'acheter à ses compagnies.
    TradersInterdits,
    /// D660 : ce colon a déjà reçu ce cadeau de toi il y a peu.
    CadeauTropTot,
    /// D664 : le Comptoir est surveillé : ni humains ni contrebande.
    InterditAuComptoir,
    /// D664 : aucun déchet à faire enlever.
    RienAEnlever,
    /// D656 : le casier est déjà vierge.
    CasierVierge,
    /// D855 : ce bâtiment est préinstallé (ou cet objet n'installe rien).
    PasInstallable,
    /// D855 : ce bâtiment est déjà installé.
    DejaInstalle,
    /// D855 : ce bâtiment n'est pas installé.
    PasInstalle,
    /// D855 : on ne désinstalle qu'un bâtiment redescendu au niveau 0.
    NiveauPasZero,
    /// D855 : on ne désinstalle qu'un bâtiment vide (stock, charge et modules).
    BatimentPasVide,
    /// D666, D855 : cet article est réservé aux membres d'une ligue.
    ReserveLigue,
    /// D741 : le Tiki Bar est fermé à cette heure (ouvert de 20 h à 2 h, heure réelle).
    TikiFerme,
    /// D847 : l'Essaim a colonisé toute la planète ; ses colons ne jouent plus.
    PlanetePerdue,
    /// D916 : il faut d'abord une recherche.
    RechercheRequise,
    /// D945 : pas de train en service.
    TrainAbsent,
    /// D945 : le train est en route ; il faut attendre qu'il ait fini ses courses.
    TrainOccupe,
    /// D1152 : pas assez de carburant à l'Entrepôt pour la course du train.
    TrainASec,
    /// D945 : cet envoi n'est plus à la bourse (pris, annulé, ou fini par les Superviseurs).
    EnvoiParti,
    /// D945 : cet envoi n'est pas encore arrivé en gare.
    EnvoiEnRoute,
    /// D945 : aucun colon de ce nom sur la planète.
    DestinataireInconnu,
    /// D949 : trop de colis en cours pour un même colon.
    TropDeColis,
    /// D949 : ce colis n'est pas à toi, ou il n'est plus à ta base.
    ColisAbsent,
    /// D1747 : ce dépôt n'attend plus au Quai.
    DepotAbsent,
    /// D1747 : cette colonie ne reçoit pas de dépôt (prise en main, ou colon parti).
    DepotFerme,
    /// D950 : le train ne livrerait pas ce colis dans le délai de sa course.
    CourseTropLongue,
    /// D950 : cette course n'est plus à prendre (prise, réservée à un autre, ou confiée au service public).
    CoursePrise,
    /// D950 : tu ne peux pas retirer ce colis.
    RetraitInterdit,
    /// D951 : le train prend le dernier emplacement de flotte, et une flotte y est formée.
    EmplacementTrainPris,
    /// D1844 : tous les emplacements de flotte sont pris (flottes, train, missiles en vol).
    AucunEmplacement,
    /// D1844 : des missiles en vol occupent cet emplacement.
    EmplacementOccupe,
    /// D952 : la flotte est déjà partie raider ou piller.
    FlotteOccupee,
    /// D1775 : ses véhicules chargent ou déchargent encore.
    AuQuai,
    /// D952 : la flotte n'atteint aucun point de la ligne avant le train.
    TrainTropRapide,
    /// D953 : aucune route de lignes ouvertes entre ces gares (Superviseurs trop abîmés).
    LigneCoupee,
    /// D957 : ta flotte n'atteint aucun point de la route du pilleur avant lui.
    PilleurHorsAtteinte,
    /// D957 : ce pilleur est déjà intercepté, ou il a fini.
    PilleurParti,
    /// D1124 : le test de la ligne n'est pas conforme : la pièce voulue n'arrive pas seule à la sortie (D342).
    LigneNonConforme,
    /// D1549 : la réponse ne réussit pas l'épreuve de la semaine.
    EpreuveManquee,
    /// D1628 : il manque des étapes au plan de montage, ou deux bras s'attendent.
    MontageIncomplet,
    /// D1170 : il faut un Réparateur dans la flotte.
    ReparateurRequis,
}

impl Refus {
    /// Le code envoyé à l'interface.
    pub fn code(self) -> String {
        serde_json::to_value(self)
            .ok()
            .and_then(|v| v.as_str().map(str::to_string))
            .unwrap_or_else(|| "demande_invalide".to_string())
    }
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
        IdBatiment::Perimetre => crate::armes::est_munition(&d.flottes.tourelles, objet),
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
        // D1558 : en maintenance, la ligne 1 ne prend pas d'équipement.
        IdBatiment::Chantier => {
            let maintenance = etat.chantier_tache == TacheChantier::Maintenance;
            d.production.chantier.places(etat.niveau(batiment)) - usize::from(maintenance)
        }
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

fn places_commandement_libres(d: &Donnees, etat: &EtatBase) -> usize {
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
    // D1557, D1558 : un robot à l'Excavation, les autres à la maintenance.
    faire(etat, Action::PoserRobot { generation: 1 });
    while faire(etat, Action::AffecterMaintenance { generation: None }) {}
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
    let (liquides, solides): (Vec<_>, Vec<_>) = articles.iter().partition(|(o, _)| d.liquide(o));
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
        Action::PasserTutoriel => {
            // L'IA s'installe d'office si le joueur ne l'avait pas encore transférée.
            if etat.tutoriel == TUTO_TRANSFERER_IA {
                etat.ajouter("hexatag", -1.0);
                etat.installer_ia(d);
            }
            if etat.tutoriel < TUTO_REVENDRE {
                etat.metropole = d.ville_proche().id.clone();
            }
            etat.livrer_scriptes(d);
            let etape = etat.tutoriel;
            // Et le joueur a ce que la suite lui aurait donné (D544).
            if etat.tutoriel <= TUTO_ACTIVER_SPATIOPORT {
                donner_buggy(d, etat);
            }
            if etat.tutoriel <= TUTO_RELANCER_PERIMETRE {
                etat.ajouter(crate::armes::VIEUX_STOCK, d.depart.arrivee.tourelles);
                etat.ajouter(
                    &cle_dans(IdBatiment::Perimetre, "munitions_magique"),
                    d.depart.arrivee.munitions_magique_kg,
                );
            }
            etat.horde = None;
            for trajet in etat.flottes.iter_mut().filter_map(|f| f.trajet.as_mut()) {
                trajet.barrage = None;
            }
            etat.recycleur.auto = true;
            etat.tutoriel = TUTO_FINI;
            if etape < TUTO_LIBRE {
                finir_d_office(d, etat, maintenant);
            }
            Ok(())
        }
        Action::Choisir { choix, option } => crate::choix::choisir(d, etat, choix, option),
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
        Action::Visiter { lieu } => {
            // Sans effet hors de l'étape qui l'attend : ouvrir une page n'est jamais une faute.
            let suite = match (etat.tutoriel, lieu) {
                (TUTO_OUVRIR_CENTRALE, LieuVisite::Centrale) => Some(TUTO_ALLUMER_CENTRALE),
                (TUTO_OUVRIR_ENTREPOT, LieuVisite::Entrepot) => Some(TUTO_OUVRIR_METROPOLE),
                (TUTO_OUVRIR_METROPOLE, LieuVisite::Metropole) => Some(TUTO_VENDRE_MINERAI),
                (TUTO_OUVRIR_RADIO, LieuVisite::Radio) => Some(TUTO_FERMER_RADIO),
                // D1345 : l’IA montre le Canal Radio sans le faire ouvrir ; « Compris » vaut le canal refermé.
                (TUTO_OUVRIR_RADIO | TUTO_FERMER_RADIO, LieuVisite::RadioFermee) => {
                    // Le cargo de l'acheteur se pose à ce moment-là.
                    etat.livrer_scriptes(d);
                    Some(TUTO_COMMANDER_REPAIR)
                }
                (TUTO_VOIR_ROBOTS, LieuVisite::Entrepot) => Some(TUTO_POSER_ROBOTS),
                (TUTO_OUVRIR_PLANETE, LieuVisite::Planete) => Some(TUTO_DECOUVRIR_CARTE),
                (TUTO_DECOUVRIR_CARTE, LieuVisite::RepereMission) => Some(TUTO_ACTIVER_SPATIOPORT),
                _ => None,
            };
            if let Some(etape) = suite {
                etat.tutoriel = etape;
            }
            Ok(())
        }
        Action::AllumerCentrale => {
            if etat.tutoriel != TUTO_ALLUMER_CENTRALE {
                return Err(Refus::DemandeInvalide);
            }
            // D1360 (Preda, 21/12 : « on peut rallumer toute la base d'un seul coup si c'est mieux ») : le courant de la
            // Capitale relance d'un coup la Centrale, le Commandement, le Quai et l'Entrepôt. Les étapes 3 et 4 ne se
            // jouent plus, sauf pour les parties qui s'y trouvent déjà.
            etat.tutoriel = TUTO_OUVRIR_ENTREPOT;
            Ok(())
        }
        Action::Relancer { batiment } => {
            let suite = match (etat.tutoriel, batiment) {
                (TUTO_REBRANCHER_COMMANDEMENT, IdBatiment::Commandement) => TUTO_ACTIVER_QUAI,
                (TUTO_ACTIVER_QUAI, IdBatiment::Quai) => TUTO_OUVRIR_ENTREPOT,
                // D1350 : plus d'aller-retour par l'Entrepôt pour « voir » les robots : ils sont dans la barre rapide de
                // l'Excavation. `TUTO_VOIR_ROBOTS` ne sert plus qu'aux bases déjà arrêtées à cette étape.
                (TUTO_RELANCER_FOREUSE, IdBatiment::Foreuse) => TUTO_POSER_ROBOTS,
                (TUTO_ACTIVER_SPATIOPORT, IdBatiment::Spatioport) => {
                    donner_buggy(d, etat);
                    TUTO_FORMER_FLOTTE
                }
                (TUTO_RELANCER_PERIMETRE, IdBatiment::Perimetre) => {
                    etat.ajouter(crate::armes::VIEUX_STOCK, d.depart.arrivee.tourelles);
                    etat.ajouter(
                        &cle_dans(IdBatiment::Perimetre, "munitions_magique"),
                        d.depart.arrivee.munitions_magique_kg,
                    );
                    TUTO_POSER_TOURELLES
                }
                _ => return Err(Refus::DemandeInvalide),
            };
            etat.tutoriel = suite;
            Ok(())
        }
        Action::CommanderRepair { points } => {
            // Pendant la prise en main, Repair ne se commande qu'à l'étape prévue.
            if etat.tutoriel < TUTO_LIBRE && etat.tutoriel != TUTO_COMMANDER_REPAIR {
                return Err(Refus::DemandeInvalide);
            }
            if etat.degats_pct <= 0.0 {
                return Err(Refus::RienAReparer);
            }
            if *points == 0 || f64::from(*points) > etat.degats_pct.ceil() {
                return Err(Refus::QuantiteInvalide);
            }
            if etat.commandes.len() >= etat.quais(d) {
                return Err(Refus::QuaisOccupes);
            }
            let niveau = etat.niveau_base();
            let prix = prix_repair(d, niveau, *points);
            if etat.tx < prix {
                return Err(Refus::TxInsuffisants);
            }
            etat.tx -= prix;
            // D859 : les travaux durent selon le niveau de la base ; pas pendant la prise en main.
            let travaux = if etat.tutoriel < TUTO_LIBRE {
                0
            } else {
                duree_repair(d, niveau, *points)
            };
            let delai = delai_cargo(d, etat, "repair") + travaux;
            etat.commandes.push(Commande {
                compagnie: "repair".to_string(),
                objet: "reparation".to_string(),
                quantite: f64::from(*points),
                brut_tx: prix,
                course_tx: 0,
                taxe_tx: 0,
                net_tx: 0,
                decote_tx: 0,
                depart: maintenant,
                arrivee: maintenant + delai,
                scripte: etat.tutoriel < TUTO_LIBRE,
                achat: false,
                plein: false,
                lignes: Vec::new(),
            });
            if etat.tutoriel == TUTO_COMMANDER_REPAIR {
                etat.tutoriel = TUTO_RELANCER_FOREUSE;
            }
            Ok(())
        }
        Action::ViderForeuse => {
            // D887 : les roches forées en jeu libre sortent aussi.
            let cles: Vec<String> = etat
                .entrepot
                .keys()
                .filter(|cle| objet_dans(IdBatiment::Foreuse, cle).is_some())
                .cloned()
                .collect();
            if etat.foreuse.stock <= EPSILON && cles.is_empty() {
                return Err(Refus::DemandeInvalide);
            }
            for cle in cles {
                let objet = objet_dans(IdBatiment::Foreuse, &cle)
                    .unwrap_or_default()
                    .to_string();
                let quantite = etat.stock(&cle);
                etat.entrepot.remove(&cle);
                etat.ajouter(&objet, quantite);
            }
            let minerai = etat.foreuse.stock;
            etat.foreuse.stock = 0.0;
            if minerai > EPSILON {
                etat.ajouter("minerai_brut", minerai);
            }
            Ok(())
        }
        Action::AffecterMaintenance { generation } => {
            let generation = generation.unwrap_or(1);
            if etat.tutoriel < TUTO_AFFECTER_MAINTENANCE
                || d.production.foreuse.robx(generation).is_none()
            {
                return Err(Refus::DemandeInvalide);
            }
            // D1558 : l'équipe tient dans la ligne 1 du Chantier, quand elle est en maintenance.
            if etat.chantier_tache != TacheChantier::Maintenance {
                return Err(Refus::DemandeInvalide);
            }
            let regles = &d.production.chantier;
            if etat.commandement.maintenance.len()
                >= regles.places_robots(etat.niveau(IdBatiment::Chantier))
            {
                return Err(Refus::PlusDePlace);
            }
            prendre(etat, &format!("robx_{generation}"), 1.0)?;
            etat.commandement.maintenance.push(generation);
            Ok(())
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
        Action::ChoisirTacheChantier { tache } => {
            if etat.tutoriel < TUTO_LIBRE || etat.chantier_tache == *tache {
                return Err(Refus::DemandeInvalide);
            }
            etat.chantier_tache = *tache;
            match tache {
                // L'équipe rentre à l'Entrepôt.
                TacheChantier::Fabrication => {
                    etat.commandement.reparation = false;
                    for g in std::mem::take(&mut etat.commandement.maintenance) {
                        etat.ajouter(&format!("robx_{g}"), 1.0);
                    }
                }
                // L'équipement de la ligne 1 laisse sa place, si les autres lignes sont prises.
                TacheChantier::Maintenance => {
                    let id = IdBatiment::Chantier;
                    let poses = etat.modules.get(&id).cloned().unwrap_or_default();
                    if poses.len() > places_modules(d, etat, id) {
                        let objet = poses[0].clone();
                        let batiment = id;
                        appliquer(
                            d,
                            etat,
                            &Action::RetirerModule { batiment, objet },
                            maintenant,
                        )?;
                    }
                }
            }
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
        Action::InstallerBatiment { objet } => {
            let id = d
                .batiments
                .installe_par(objet)
                .ok_or(Refus::PasInstallable)?;
            if etat.installes.contains(&id) {
                return Err(Refus::DejaInstalle);
            }
            if etat.stock(objet) < 1.0 - EPSILON {
                return Err(Refus::ObjetAbsent);
            }
            let (prises, total) = etat.places_batiments(d);
            if prises >= total {
                return Err(Refus::PlusDePlace);
            }
            etat.ajouter(objet, -1.0);
            etat.installes.push(id);
            Ok(())
        }
        Action::DesinstallerBatiment { batiment } => {
            let objet = d
                .batiments
                .fiche(*batiment)
                .objet
                .clone()
                .ok_or(Refus::PasInstallable)?;
            if !etat.installes.contains(batiment) {
                return Err(Refus::PasInstalle);
            }
            if etat.niveau(*batiment) > 0 {
                return Err(Refus::NiveauPasZero);
            }
            if !stockage::contenu(d, etat, *batiment).is_empty()
                || etat.modules.get(batiment).is_some_and(|m| !m.is_empty())
            {
                return Err(Refus::BatimentPasVide);
            }
            crate::preparations::rendre(etat, *batiment);
            etat.installes.retain(|b| b != batiment);
            etat.ajouter(&objet, 1.0);
            Ok(())
        }
        Action::Ameliorer { batiment } => {
            if !etat.connecte(*batiment) || etat.tutoriel < TUTO_RETAPER {
                return Err(Refus::DemandeInvalide);
            }
            let cout = peut_ameliorer(d, etat, *batiment, maintenant)?;
            etat.tx -= cout.tx;
            crate::preparations::rendre(etat, *batiment);
            for m in &cout.materiaux {
                etat.ajouter(&m.objet, -m.quantite);
            }
            let b = etat
                .batiments
                .get_mut(batiment)
                .ok_or(Refus::DemandeInvalide)?;
            b.niveau += 1;
            b.fin_recharge = maintenant + cout.recharge_s;
            ajuster_emplacements(d, etat);
            Ok(())
        }
        Action::Retrograder { batiment } => {
            let actuel = etat
                .batiments
                .get(batiment)
                .ok_or(Refus::DemandeInvalide)?
                .clone();
            if actuel.niveau == 0 {
                return Err(Refus::NiveauMin);
            }
            if maintenant < actuel.fin_recharge {
                return Err(Refus::RechargeEnCours);
            }
            let nouveau = actuel.niveau - 1;
            verifier_retrogradation(d, etat, *batiment, nouveau)?;
            let fiche = d.batiments.fiche(*batiment);
            let rendu = batiments::remboursement_retrogradation(fiche.base_tx, actuel.niveau)
                .ok_or(Refus::DemandeInvalide)? as i64;
            let recharge = batiments::recharge_secondes(actuel.niveau, fiche.recharge)
                .ok_or(Refus::DemandeInvalide)? as f64
                * d.batiments.regles.part_recharge_retrogradation;
            etat.tx += rendu;
            let b = etat
                .batiments
                .get_mut(batiment)
                .ok_or(Refus::DemandeInvalide)?;
            b.niveau = nouveau;
            b.fin_recharge = maintenant + recharge.round() as i64;
            ajuster_emplacements(d, etat);
            Ok(())
        }

        Action::PoserEquipement {
            ligne,
            piece,
            place,
            generation,
        } => {
            let niveau = etat.niveau(IdBatiment::Centrale);
            if *generation as usize >= d.centrale.generations.len() {
                return Err(Refus::DemandeInvalide);
            }
            if *generation > d.centrale.generation_max(niveau) {
                return Err(Refus::GenerationTropHaute);
            }
            if *place >= d.centrale.emplacements_etage(niveau) {
                return Err(Refus::EmplacementInconnu);
            }
            ligne_libre(etat, *ligne, maintenant)?;
            prendre(etat, &objet_equipement(*piece, *generation), 1.0)?;
            let ligne = ligne_libre(etat, *ligne, maintenant)?;
            ligne.fin_installation = maintenant + d.centrale.installation_s;
            let etage = ligne.etage_mut(*piece);
            if etage.len() <= *place {
                etage.resize(*place + 1, None);
            }
            let ancien = etage[*place].replace(*generation);
            if let Some(ancien) = ancien {
                etat.ajouter(&objet_equipement(*piece, ancien), 1.0);
            }
            Ok(())
        }
        Action::RetirerEquipement {
            ligne,
            piece,
            place,
        } => {
            let ligne = ligne_libre(etat, *ligne, maintenant)?;
            let etage = ligne.etage_mut(*piece);
            let ancien = etage
                .get_mut(*place)
                .and_then(Option::take)
                .ok_or(Refus::EmplacementVide)?;
            while etage.last() == Some(&None) {
                etage.pop();
            }
            ligne.fin_installation = maintenant + d.centrale.installation_s;
            etat.ajouter(&objet_equipement(*piece, ancien), 1.0);
            Ok(())
        }
        Action::PoserOutil { emplacement, outil } => {
            if *emplacement >= etat.centrale.outils.len() {
                return Err(Refus::EmplacementInconnu);
            }
            if etat.centrale.a_outil(*outil) {
                return Err(Refus::OutilDejaPose);
            }
            prendre(etat, outil.nom(), 1.0)?;
            let charge_avant = charge_actuelle(d, etat);
            let ancien = etat.centrale.outils[*emplacement].replace(*outil);
            if let Some(ancien) = ancien {
                etat.ajouter(ancien.nom(), 1.0);
                if ancien == Outil::Regulateur {
                    quitter_auto(etat, charge_avant);
                }
            }
            Ok(())
        }
        Action::RetirerOutil { emplacement } => {
            let charge_avant = charge_actuelle(d, etat);
            let case = etat
                .centrale
                .outils
                .get_mut(*emplacement)
                .ok_or(Refus::EmplacementInconnu)?;
            let ancien = case.take().ok_or(Refus::EmplacementVide)?;
            etat.ajouter(ancien.nom(), 1.0);
            if ancien == Outil::Regulateur {
                quitter_auto(etat, charge_avant);
            }
            Ok(())
        }
        Action::AjouterCombustible { combustible, kg } => {
            if !quantite_valide(*kg) {
                return Err(Refus::QuantiteInvalide);
            }
            let capacite = d
                .centrale
                .capacite_stock_kg(etat.niveau(IdBatiment::Centrale));
            let place = capacite * (1.0 + d.batiments.regles.surcharge_blocage)
                - etat.centrale.stock_total_kg();
            if place <= EPSILON {
                return Err(Refus::StockPlein);
            }
            let en_stock = etat.stock(combustible.nom());
            if en_stock <= EPSILON {
                return Err(Refus::ObjetAbsent);
            }
            let quantite = kg.min(en_stock).min(place);
            etat.ajouter(combustible.nom(), -quantite);
            *etat.centrale.stock.entry(*combustible).or_insert(0.0) += quantite;
            Ok(())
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
            if *charge_pct > d.centrale.charge_max_pct {
                return Err(Refus::DemandeInvalide);
            }
            if maintenant < etat.centrale.fin_verrou {
                return Err(Refus::ReglageVerrouille);
            }
            if *mode == Mode::Auto && !etat.centrale.a_outil(Outil::Regulateur) {
                return Err(Refus::RegulateurRequis);
            }
            etat.centrale.mode = *mode;
            if *mode == Mode::Manuel {
                etat.centrale.charge_pct = *charge_pct;
            }
            etat.centrale.fin_verrou = maintenant + d.centrale.verrou_s;
            if etat.tutoriel == TUTO_REGLER_CHARGE {
                etat.tutoriel = TUTO_OUVRIR_ANNONCES;
            }
            Ok(())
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
            let fiche = d
                .centrale
                .nappes
                .get(*nappe as usize)
                .ok_or(Refus::DemandeInvalide)?;
            // D988 : une nappe profonde attend sa recherche.
            if !crate::recherches::faite(etat, fiche.recherche.as_deref()) {
                return Err(Refus::RechercheRequise);
            }
            let l = etat
                .centrale
                .lignes
                .get_mut(*ligne)
                .ok_or(Refus::EmplacementInconnu)?;
            if l.nappe == *nappe {
                return Ok(());
            }
            // D917 : un délai avant de pouvoir changer de nouveau de nappe.
            if maintenant < l.nappe_fin {
                return Err(Refus::ReglageVerrouille);
            }
            l.nappe = *nappe;
            l.nappe_fin = maintenant + d.centrale.delai_nappe_s;
            Ok(())
        }
        Action::CouperAbonnementEau { ligne, coupe } => {
            let l = etat
                .centrale
                .lignes
                .get_mut(*ligne)
                .ok_or(Refus::EmplacementInconnu)?;
            if l.abo_eau_coupe == *coupe {
                return Ok(());
            }
            // D932 (Q-K142) : Activé / Désactivé bloque l'abonnement eau de la ligne comme un changement de part.
            if maintenant < l.abo_eau_fin {
                return Err(Refus::ReglageVerrouille);
            }
            l.abo_eau_coupe = *coupe;
            l.abo_eau_fin = maintenant + d.centrale.delai_abonnement_s;
            Ok(())
        }
        Action::ReparerCentrale => {
            let centrale = etat
                .batiments
                .get(&IdBatiment::Centrale)
                .ok_or(Refus::DemandeInvalide)?;
            let manque = (100.0 - centrale.integrite).ceil().max(0.0) as i64;
            if manque == 0 {
                return Err(Refus::RienAReparer);
            }
            let prix = manque * d.centrale.reparation_tx_par_pct;
            if etat.tx < prix {
                return Err(Refus::TxInsuffisants);
            }
            etat.tx -= prix;
            if let Some(centrale) = etat.batiments.get_mut(&IdBatiment::Centrale) {
                centrale.integrite = 100.0;
            }
            Ok(())
        }

        Action::PoserRobot { generation } => {
            if d.production.foreuse.robx(*generation).is_none() {
                return Err(Refus::DemandeInvalide);
            }
            // Pendant la prise en main, les robots ne se posent qu'à l'étape prévue.
            if etat.tutoriel < TUTO_POSER_ROBOTS {
                return Err(Refus::DemandeInvalide);
            }
            let places = d
                .production
                .foreuse
                .places_robots(etat.niveau(IdBatiment::Foreuse));
            // D1630 : plus de place, il prend celle du plus ancien (un robot loué reste où il est).
            let remplace = if etat.foreuse.robots.len() < places {
                None
            } else {
                let loues = |g| crate::locations::robots_loues(etat, g) as usize;
                Some(
                    plus_ancien(&etat.foreuse.robots, *generation, loues)
                        .ok_or(Refus::PlusDePlace)?,
                )
            };
            prendre(etat, &format!("robx_{generation}"), 1.0)?;
            if let Some(i) = remplace {
                let ancien = std::mem::replace(&mut etat.foreuse.robots[i], *generation);
                etat.ajouter(&format!("robx_{ancien}"), 1.0);
            } else {
                etat.foreuse.robots.push(*generation);
            }
            Ok(())
        }
        Action::ChoisirSource {
            ligne,
            source,
            profondeur,
        } => {
            let regles = &d.production.foreuse;
            if *ligne >= regles.lignes(etat.niveau(IdBatiment::Foreuse)) {
                return Err(Refus::EmplacementInconnu);
            }
            if source != SOUS_SOL {
                if d.roches.roche(source).is_none() {
                    return Err(Refus::DemandeInvalide);
                }
                // Les deux gisements de la base s'ouvrent à la fin de la prise en main (D279).
                if !etat.foreuse.gisements.contains(source) || etat.tutoriel < TUTO_LIBRE {
                    return Err(Refus::SourceFermee);
                }
            }
            // D993 : la profondeur choisie doit exister pour cette source et être ouverte par les recherches.
            let niveaux = crate::recherches::niveaux(d, source);
            let m = match profondeur {
                Some(m) => {
                    let n = niveaux
                        .iter()
                        .find(|n| n.m == *m)
                        .ok_or(Refus::DemandeInvalide)?;
                    if !crate::recherches::faite(etat, n.recherche.as_deref()) {
                        return Err(Refus::RechercheRequise);
                    }
                    *m
                }
                None => niveaux.iter().map(|n| n.m).min().unwrap_or(0),
            };
            let defaut = SOUS_SOL.to_string();
            let pareille = etat.foreuse.sources.get(*ligne).unwrap_or(&defaut) == source
                && crate::recherches::m_ligne(d, etat, *ligne) == m;
            if pareille {
                return Ok(());
            }
            let profondeurs = &mut etat.foreuse.profondeurs;
            if profondeurs.len() <= *ligne {
                profondeurs.resize(*ligne + 1, 0);
            }
            let ancienne = profondeurs[*ligne];
            profondeurs[*ligne] = m;
            let sources = &mut etat.foreuse.sources;
            // D838 : après un changement, la ligne attend avant d'en changer encore.
            let changements = &mut etat.foreuse.changements;
            if changements.get(*ligne).is_some_and(|&fin| maintenant < fin) {
                etat.foreuse.profondeurs[*ligne] = ancienne;
                return Err(Refus::SourceTropTot);
            }
            if sources.len() <= *ligne {
                sources.resize(*ligne + 1, defaut);
            }
            sources[*ligne] = source.clone();
            if changements.len() <= *ligne {
                changements.resize(*ligne + 1, 0);
            }
            changements[*ligne] = maintenant + regles.delai_source_s;
            Ok(())
        }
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
        Action::RepartirProfondeurs => {
            let choix = crate::recherches::repartition(d, etat, maintenant);
            if choix.is_empty() {
                return Err(Refus::DemandeInvalide);
            }
            for (ligne, m) in choix {
                let choisir = Action::ChoisirSource {
                    ligne,
                    source: SOUS_SOL.to_string(),
                    profondeur: Some(m),
                };
                appliquer(d, etat, &choisir, maintenant)?;
            }
            Ok(())
        }
        Action::LivrerCommandeDuJour => livrer_commande_du_jour(d, etat, maintenant),
        Action::LivrerBesoin { objet } => livrer_besoin(d, etat, objet, maintenant),
        Action::ReparerStructure { flotte, cible } => {
            crate::reparateurs_etat::engager(d, etat, *flotte, cible)
        }
        Action::QuitterChantier { flotte } => crate::reparateurs_etat::quitter(etat, *flotte),
        Action::DonnerPlaquesInfra { infra, plaques } => {
            crate::infrastructures::donner_plaques(d, etat, infra, *plaques, maintenant).map(|_| ())
        }
        Action::ChoisirEntreeRaffinerie { ligne, entree } => {
            let r = &d.production.raffinerie;
            if *ligne >= r.lignes(etat.niveau(IdBatiment::Raffinerie)) {
                return Err(Refus::EmplacementInconnu);
            }
            if let Some(objet) = entree {
                if r.sorties_de(&d.roches, objet).is_none() {
                    return Err(Refus::RecetteInconnue);
                }
            }
            let lignes = &mut etat.raffinerie.lignes;
            while lignes.len() <= *ligne {
                // Les lignes encore jamais réglées gardent leur choix par défaut.
                lignes.push(if lignes.is_empty() {
                    Some(r.entree.clone())
                } else {
                    None
                });
            }
            lignes[*ligne] = entree.clone();
            Ok(())
        }
        Action::RetirerRobot { position } => {
            if *position >= etat.foreuse.robots.len() {
                return Err(Refus::EmplacementInconnu);
            }
            // D986 : les ROBX loués restent jusqu'à la fin de leur location.
            let generation = etat.foreuse.robots[*position];
            let poses = etat
                .foreuse
                .robots
                .iter()
                .filter(|&&g| g == generation)
                .count();
            if poses as u32 <= crate::locations::robots_loues(etat, generation) {
                return Err(Refus::RobotLoue);
            }
            etat.foreuse.robots.remove(*position);
            etat.ajouter(&format!("robx_{generation}"), 1.0);
            Ok(())
        }
        Action::PoserBaie { generation } => {
            if d.production.commandement.cpu_baie(*generation) == 0 {
                return Err(Refus::DemandeInvalide);
            }
            // D1630 : plus de place, elle prend celle de la plus ancienne. Sans cela, un Commandement plein ne pouvait plus
            // s'améliorer : retirer une baie était refusé, faute de processeurs.
            let remplace = if places_commandement_libres(d, etat) > 0 {
                None
            } else {
                Some(
                    plus_ancien(&etat.commandement.baies, *generation, |_| 0)
                        .ok_or(Refus::PlusDePlace)?,
                )
            };
            prendre(etat, &format!("baie_{generation}"), 1.0)?;
            if let Some(i) = remplace {
                let ancienne = std::mem::replace(&mut etat.commandement.baies[i], *generation);
                etat.ajouter(&format!("baie_{ancienne}"), 1.0);
            } else {
                etat.commandement.baies.push(*generation);
            }
            Ok(())
        }
        Action::RetirerBaie { position } => {
            if *position >= etat.commandement.baies.len() {
                return Err(Refus::EmplacementInconnu);
            }
            let generation = etat.commandement.baies[*position];
            let cpu_apres =
                bilan::cpu_total(d, etat) - d.production.commandement.cpu_baie(generation);
            if cpu_apres < bilan::cpu_utilise(d, etat) {
                return Err(Refus::CpuInsuffisant);
            }
            etat.commandement.baies.remove(*position);
            etat.ajouter(&format!("baie_{generation}"), 1.0);
            Ok(())
        }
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
        Action::RetirerAndroide { position } => {
            let generation = *etat
                .commandement
                .personnel
                .get(*position)
                .ok_or(Refus::EmplacementInconnu)?;
            // Les humains ne se rangent pas à l'Entrepôt.
            if generation == 0 {
                return Err(Refus::DemandeInvalide);
            }
            let cpu_apres = bilan::cpu_total(d, etat) - d.production.commandement.cpu(generation);
            if cpu_apres < bilan::cpu_utilise(d, etat) {
                return Err(Refus::CpuInsuffisant);
            }
            etat.commandement.personnel.remove(*position);
            etat.ajouter(&format!("androide_{generation}"), 1.0);
            Ok(())
        }

        Action::ActiverVaisseau { objet } => {
            if !d.objet(objet).is_some_and(|fiche| fiche.est_vaisseau()) {
                return Err(Refus::DemandeInvalide);
            }
            // D981 : un véhicule de ligue (une station) ne sert qu'à ses membres.
            if let Some(ligue) = d.flottes.vaisseau(objet).and_then(|f| f.ligue) {
                if etat.ligue != Some(ligue) {
                    return Err(Refus::LigueRequise);
                }
            }
            if etat.hangar.len() >= places_hangar(d, etat) {
                return Err(Refus::PlusDePlace);
            }
            prendre(etat, objet, 1.0)?;
            // D1116 : une unité est formée avec ses Bâtiments-Unités, et son Expérience reçoit « Recrue » ; D1417 : le
            // reste est vide, on la monte ensuite.
            let forme = if d.flottes.vaisseau(objet).is_some_and(|f| f.unite) {
                Vaisseau::recrue(d, objet)
            } else {
                Vaisseau::carcasse(objet)
            };
            etat.hangar.push(forme);
            // D1136 (Preda, Q-K188 : « Prem's au premier qui réalise la première création d'un type de châssis ») :
            // mettre en service un véhicule de ce type, une première possible sur la planète. PROVISOIRE (Q-K217) : au
            // Constructeur quand les châssis s'y feront.
            etat.premieres.push(format!("chassis:{objet}"));
            Ok(())
        }
        Action::DesactiverVaisseau { position } => {
            if *position >= etat.hangar.len() {
                return Err(Refus::EmplacementInconnu);
            }
            // D1116 : une unité formée ne se range pas en pièces à l'Entrepôt.
            if etat.hangar[*position].est_unite(d) {
                return Err(Refus::DemandeInvalide);
            }
            // La carcasse et ses équipements se rangent séparément.
            let vaisseau = etat.hangar.remove(*position);
            for objet in std::iter::once(&vaisseau.modele).chain(&vaisseau.equipements) {
                etat.ajouter(objet, 1.0);
            }
            for (objet, quantite) in vaisseau.contenus.values().flatten() {
                etat.ajouter(objet, *quantite);
            }
            verifier_entrepot(d, etat)?;
            Ok(())
        }

        Action::FormerFlotte { flotte, position } => {
            // D951 : sans le dernier emplacement si le train est en service.
            let nombre = crate::fret::emplacements_flottes(d, etat);
            if *flotte >= nombre {
                return Err(Refus::EmplacementInconnu);
            }
            if *position >= etat.hangar.len() {
                return Err(Refus::EmplacementVide);
            }
            if vaisseaux_en_flotte(etat)
                >= crate::metiers::vehicules_max(d, etat, places_hangar(d, etat))
            {
                return Err(Refus::PlusDePlace);
            }
            let base = etat.position(d);
            while etat.flottes.len() <= *flotte {
                etat.flottes.push(Flotte::vide(base));
            }
            let choisie = &etat.flottes[*flotte];
            if choisie.tir.is_some() {
                return Err(Refus::EmplacementOccupe);
            }
            if choisie.vaisseaux.is_empty() {
                etat.flottes[*flotte] = Flotte::vide(base);
            } else if !choisie.est_a(d, base) {
                return Err(Refus::PasSurPlace);
            }
            let vaisseau = etat.hangar.remove(*position);
            etat.flottes[*flotte].vaisseaux.push(vaisseau);
            if !flottes::melange_possible(d, &etat.flottes[*flotte].vaisseaux) {
                return Err(Refus::FlotteMixte);
            }
            if etat.tutoriel == TUTO_FORMER_FLOTTE {
                etat.tutoriel = TUTO_CHARGER_PIECES;
            }
            Ok(())
        }
        Action::RendreVaisseau { flotte, position } => {
            if etat.hangar.len() >= places_hangar(d, etat) {
                return Err(Refus::PlusDePlace);
            }
            let choisie = {
                let base = etat.position(d);
                flotte_sur_place(d, etat, *flotte, base)?
            };
            // D959 : une flotte qui porte un colis ne se défait pas.
            if choisie.colis.is_some() {
                return Err(Refus::FlotteOccupee);
            }
            if *position >= choisie.vaisseaux.len() {
                return Err(Refus::EmplacementInconnu);
            }
            let mut vaisseau = choisie.vaisseaux.remove(*position);
            // D1424 : ce qu'il portait passe aux autres ; D1475 : le reste, à l'Entrepôt.
            vaisseau.soute.clear();
            if !flottes::melange_possible(d, &choisie.vaisseaux) {
                return Err(Refus::FlotteMixte);
            }
            etat.hangar.push(vaisseau);
            decharger_le_trop(d, etat, *flotte)
        }
        Action::EchangerVaisseau {
            flotte,
            position,
            hangar,
        } => {
            if *hangar >= etat.hangar.len() {
                return Err(Refus::EmplacementVide);
            }
            let base = etat.position(d);
            let choisie = flotte_sur_place(d, etat, *flotte, base)?;
            if choisie.colis.is_some() || choisie.mission.is_some() {
                return Err(Refus::FlotteOccupee);
            }
            if *position >= choisie.vaisseaux.len() {
                return Err(Refus::EmplacementInconnu);
            }
            std::mem::swap(
                &mut etat.flottes[*flotte].vaisseaux[*position],
                &mut etat.hangar[*hangar],
            );
            etat.hangar[*hangar].soute.clear();
            if !flottes::melange_possible(d, &etat.flottes[*flotte].vaisseaux) {
                return Err(Refus::FlotteMixte);
            }
            decharger_le_trop(d, etat, *flotte)
        }
        Action::ChargerSoute {
            flotte,
            objet,
            quantite,
            position,
        } => {
            let fiche = d.objet(objet).ok_or(Refus::DemandeInvalide)?;
            // Un véhicule ne voyage pas en pièce détachée, ni l'IA du joueur.
            if fiche.est_vaisseau()
                || matches!(fiche.categorie.as_str(), "ia" | "machine")
                || !etat.connecte(IdBatiment::Quai)
            {
                return Err(Refus::DemandeInvalide);
            }
            if !quantite_valide(*quantite) || (!fiche.vrac && quantite.fract() != 0.0) {
                return Err(Refus::QuantiteInvalide);
            }
            {
                let base = etat.position(d);
                flotte_sur_place(d, etat, *flotte, base)?
            };
            prendre(etat, objet, *quantite)?;
            let choisie = &mut etat.flottes[*flotte];
            if let Some(p) = position {
                choisie.charger_vehicule(d, *p, objet, *quantite)?;
                pieces_chargees(d, etat);
                return Ok(());
            }
            *choisie.soute.entry(objet.clone()).or_insert(0.0) += quantite;
            // D1197, D1438 : la soute se surcharge jusqu'à une limite (la flotte va moins vite) ; le Réservoir, jamais.
            choisie.debordee(d)?;
            pieces_chargees(d, etat);
            Ok(())
        }
        Action::MonterEquipement {
            flotte,
            position,
            objet,
        } => {
            let choisie = flotte_arretee(etat, *flotte)?;
            let vaisseau = choisie
                .vaisseaux
                .get(*position)
                .ok_or(Refus::EmplacementInconnu)?;
            if let Some(fiche) = d.flottes.equipement(objet) {
                if vaisseau.equipements.contains(objet) {
                    return Err(Refus::DejaMonte);
                }
                // D840 : une seule propulsion, Moteur ou Propulseur ; D1114 : aucune sur une escouade à pied.
                let unite = d
                    .flottes
                    .vaisseau(&vaisseau.modele)
                    .is_some_and(|f| f.unite);
                // D1116 : un Bâtiment-Unité ne va que sur une unité, un Bâtiment-Véhicule jamais sur une unité.
                if fiche.unite != unite {
                    return Err(Refus::DemandeInvalide);
                }
                if fiche.propulsion.is_some() && (unite || vaisseau.domaine(d).is_some()) {
                    return Err(Refus::PropulsionMontee);
                }
                // D332 : un module ne se pose que sur certaines structures (la cuve).
                if fiche
                    .sur
                    .as_ref()
                    .is_some_and(|sur| !sur.contains(&vaisseau.modele))
                {
                    return Err(Refus::ModuleIncompatible);
                }
                prendre_en_soute(choisie, objet)?;
                choisie.vaisseaux[*position].equipements.push(objet.clone());
            } else {
                // Ce qui fait marcher un équipement se range dans son stockage (D546). D1417 : à la base, l'équipement
                // d'une unité vient aussi de l'Entrepôt (nue, elle n'a pas de sac où le mettre).
                let en_soute = choisie
                    .soute
                    .get(objet)
                    .is_some_and(|q| *q >= 1.0 - EPSILON);
                if !en_soute && choisie.vaisseaux[*position].est_unite(d) {
                    let base = etat.position(d);
                    flotte_sur_place(d, etat, *flotte, base).map_err(|_| Refus::ObjetAbsent)?;
                    prendre(etat, objet, 1.0)?;
                } else {
                    prendre_en_soute(choisie, objet)?;
                }
                etat.flottes[*flotte].vaisseaux[*position].ranger(d, objet)?;
            }
            if etat.tutoriel == TUTO_MONTER && etat.flottes[*flotte].prete(d) {
                etat.tutoriel = TUTO_ALLER_MISSION;
            }
            Ok(())
        }
        Action::DemonterEquipement {
            flotte,
            position,
            objet,
        } => {
            let choisie = flotte_arretee(etat, *flotte)?;
            let vaisseau = choisie
                .vaisseaux
                .get_mut(*position)
                .ok_or(Refus::EmplacementInconnu)?;
            // D1116 : un Bâtiment-Unité fait partie de l'unité : il ne se démonte pas.
            if d.flottes.equipement(objet).is_some_and(|e| e.unite) {
                return Err(Refus::DemandeInvalide);
            }
            let rang = vaisseau.equipements.iter().position(|e| e == objet);
            vaisseau.equipements.remove(rang.ok_or(Refus::ObjetAbsent)?);
            // Ce qu'il contenait part avec lui dans la soute.
            let contenu = vaisseau.vider(objet);
            for (o, q) in contenu {
                *choisie.soute.entry(o).or_insert(0.0) += q;
            }
            *choisie.soute.entry(objet.clone()).or_insert(0.0) += 1.0;
            choisie.debordee(d)?;
            Ok(())
        }
        Action::AmeliorerEquipement {
            flotte,
            position,
            equipement,
        } => {
            let tx = etat.tx;
            let tutoriel = etat.tutoriel;
            // D979 : l'Atelier (et non plus le Chantier) accélère les améliorations des véhicules. D1328 : l'Atelier n'est
            // plus un bâtiment de la colonie ; c'est le Spatioport qui les accélère. PROVISOIRE (Q-K324).
            let atelier = if etat.connecte(IdBatiment::Spatioport) {
                f64::from(etat.niveau(IdBatiment::Spatioport))
            } else {
                0.0
            };
            let vitesse_chantier =
                (1.0 + atelier * d.batiments.regles.atelier_vitesse_par_niveau).max(1e-9);
            let choisie = {
                let base = etat.position(d);
                flotte_sur_place(d, etat, *flotte, base)?
            };
            let vaisseau = choisie
                .vaisseaux
                .get_mut(*position)
                .ok_or(Refus::EmplacementInconnu)?;
            // D1417 : la soute d'une unité est son Sac.
            let soute = equipement == flottes::SOUTE && !vaisseau.est_unite(d);
            if !soute && !vaisseau.equipements.contains(equipement) {
                return Err(Refus::ObjetAbsent);
            }
            let niveau = vaisseau.niveau(d, equipement);
            // Sans stockage, rien à améliorer ; D1775 : sauf le Quai, qui charge et décharge plus vite.
            let sans_stockage = equipement != flottes::QUAI
                && d.flottes
                    .equipement(equipement)
                    .is_some_and(|e| e.stockage_kg <= 0.0);
            if sans_stockage || niveau >= d.flottes.regles.niveau_max {
                return Err(Refus::NiveauMax);
            }
            // D969 : une recharge entre deux améliorations, comme les bâtiments de la colonie.
            if vaisseau
                .recharges
                .get(equipement)
                .is_some_and(|&fin| maintenant < fin)
            {
                return Err(Refus::RechargeEnCours);
            }
            let cout = vaisseau.cout_amelioration(d, equipement);
            if tx < cout {
                return Err(Refus::TxInsuffisants);
            }
            // D971 (Preda, Q-K171) : pendant la prise en main, seul le passage du niveau 0 au niveau 1 est
            // immédiat, comme pour la colonie ; ensuite, la recharge s'applique toujours.
            let recharge = if tutoriel < TUTO_LIBRE && niveau == 0 {
                0
            } else {
                (vaisseau.recharge_amelioration_s(d, equipement) / vitesse_chantier).round() as i64
            };
            vaisseau.niveaux.insert(equipement.clone(), niveau + 1);
            vaisseau.recharges.retain(|_, &mut fin| fin > maintenant);
            if recharge > 0 {
                vaisseau
                    .recharges
                    .insert(equipement.clone(), maintenant + recharge);
            }
            etat.tx -= cout;
            Ok(())
        }
        Action::RetirerContenu {
            flotte,
            position,
            equipement,
            objet,
        } => {
            let choisie = flotte_arretee(etat, *flotte)?;
            let vaisseau = choisie
                .vaisseaux
                .get_mut(*position)
                .ok_or(Refus::EmplacementInconnu)?;
            vaisseau.sortir(equipement, objet)?;
            // D1417 : à la base, l'équipement d'une unité retourne à l'Entrepôt.
            let unite = vaisseau.est_unite(d);
            let base = etat.position(d);
            if unite && etat.flottes[*flotte].est_a(d, base) {
                etat.flottes[*flotte].debordee(d)?;
                etat.ajouter(objet, 1.0);
                return Ok(());
            }
            let choisie = &mut etat.flottes[*flotte];
            *choisie.soute.entry(objet.clone()).or_insert(0.0) += 1.0;
            choisie.debordee(d)?;
            Ok(())
        }
        Action::TransfererContenu {
            flotte,
            position,
            equipement,
            objet,
            vers,
        } => {
            let choisie = flotte_arretee(etat, *flotte)?;
            if position == vers {
                return Err(Refus::DemandeInvalide);
            }
            if *position >= choisie.vaisseaux.len() || *vers >= choisie.vaisseaux.len() {
                return Err(Refus::EmplacementInconnu);
            }
            choisie.vaisseaux[*position].sortir(equipement, objet)?;
            choisie.vaisseaux[*vers].ranger(d, objet)
        }
        Action::Deplacer { flotte, x, y } => {
            if flotte_arretee(etat, *flotte).is_err_and(|refus| refus != Refus::FlotteEnRoute) {
                return Err(Refus::EmplacementVide);
            }
            // Pendant un saut ou en escale, la flotte n'est pas sur la carte de Teide (D598).
            if etat.flottes[*flotte].saut.is_some() {
                return Err(Refus::FlotteEnRoute);
            }
            etat.flottes[*flotte].depart_possible(d)?;
            // D959 : avec un colis à bord, elle ne va qu'à sa gare.
            if crate::fret::colis_retient(d, &etat.flottes[*flotte], [*x, *y]) {
                return Err(Refus::FlotteOccupee);
            }
            if etat.flottes[*flotte]
                .prise_par_la_maree(d, etat.tutoriel, &etat.ruptures, maintenant)
                .is_some()
            {
                return Err(Refus::PriseParLaMaree);
            }
            // D1129 : à sec, elle ne part pas.
            let mut trajet = flottes::trajet_ou_refus(d, etat, *flotte, [*x, *y], maintenant)?;
            match etat.tutoriel {
                TUTO_ALLER_MISSION => etat.tutoriel = TUTO_EN_ROUTE_MISSION,
                TUTO_PARTIR_LIVRER => {
                    // Une horde est sur le chemin : le Buggy n'ira jamais jusqu'à elle.
                    let total = trajets::longueur(&trajet.points);
                    let rayon = d.flottes.regles.rayon_horde_u;
                    etat.horde = Some(trajets::point_a(&trajet.points, total * 0.6));
                    trajet.barrage = Some((total * 0.6 - rayon - 20.0).max(0.0));
                    etat.tutoriel = TUTO_ARRETER;
                }
                TUTO_CONTOURNER => etat.tutoriel = TUTO_EN_ROUTE_VILLE,
                TUTO_RENTRER => {
                    // L'équipe de maintenance a fini de réparer la base pendant le voyage.
                    etat.degats_pct = 0.0;
                    etat.commandement.reparation = false;
                    // D1357 (Preda, 20/12 : « si tu penses que c'est un point noir de les enlever puis les remettre, on peut
                    // éviter ; c'était pour apprendre au joueur à réparer sa base ») : la réparation reste à faire par le
                    // joueur (étapes 16 et 17) ; l'équipe reste au Chantier (D1558).
                    // D1369 : le temps du retour, le joueur raffine ce que les robots ont sorti.
                    etat.ajouter("minerai_brut", d.depart.arrivee.raffinage_minerai);
                    etat.tutoriel = TUTO_RAFFINER;
                }
                _ => {}
            }
            let flotte = &mut etat.flottes[*flotte];
            flotte.partir(trajet, maintenant);
            Ok(())
        }
        Action::Sauter {
            flotte,
            ville,
            zone: _,
        } => {
            let planete = d.planete_de_ville(ville).ok_or(Refus::DemandeInvalide)?;
            let destination = d
                .flottes
                .saut
                .destination(&planete.id)
                .ok_or(Refus::HorsDePortee)?;
            let choisie = flotte_arretee(etat, *flotte)?;
            // D959 : pas de saut avec un colis à porter en gare.
            if choisie.colis.is_some() {
                return Err(Refus::FlotteOccupee);
            }
            // D981 : une station reste sur sa planète.
            if crate::stations::station(d, choisie).is_some() {
                return Err(Refus::StationSansSaut);
            }
            // D993 (Preda : « Logistique : pas d'hyperespace, peut utiliser l'Iris »).
            if crate::infrastructures::sans_hyperespace(d, choisie) {
                return Err(Refus::SansHyperespace);
            }
            if !choisie.vole(d) {
                return Err(Refus::NeVolePas);
            }
            choisie.depart_possible(d)?;
            // D1775 : encore au Quai, elle saute quand il a fini.
            let maintenant = maintenant.max(choisie.fin_du_quai());
            let duree = destination.duree_s(maintenant);
            // On ne part qu'avec de quoi revenir : le retour, s'il partait dès l'arrivée.
            // Puis le vol depuis le point où elle se pose jusqu'à la Métropole (D852).
            let arrivee = maintenant + d.flottes.saut.charge_s + duree + d.flottes.saut.approche_s;
            let retour = choisie.carburant_saut_kg(d, destination.duree_s(arrivee));
            // D1152 (Q-K236 : « tous les véhicules terrans consomment du carburant ») : le vol d'approche aussi.
            let aller = duree + d.flottes.saut.approche_s;
            if choisie.carburant_a_bord(d, "carburant") + EPSILON
                < choisie.carburant_saut_kg(d, aller) + retour
            {
                return Err(Refus::CarburantInsuffisant);
            }
            bruler_carburant(d, choisie, aller)?;
            // D852 : elle se pose au hasard sur la planète (toujours au même point pour ce départ).
            let atterrissage = flottes::point_d_arrivee(d, ville, maintenant, *flotte)
                .ok_or(Refus::DemandeInvalide)?;
            // D844 : en volant de là à la Métropole, les Superviseurs de la planète la repèrent peut-être ; elle peut
            // passer derrière le relief (D326). Seule une flotte repérée qui donne l'alerte risque l'interception par
            // les bots (D599). D1174 (Q-K84) : tout en Furtif, ils la repèrent aussi, mais avec une chance extrêmement
            // basse.
            let repere = approche_reperee(
                d,
                ville,
                atterrissage,
                (arrivee, maintenant + *flotte as i64),
                choisie.facteur_reperage(d),
            );
            let alerte = repere && choisie.alerte_si_reperee(d, &planete.id);
            let risque_pct = if alerte {
                choisie.risque_si_reperee(d, &planete.id)
            } else {
                0.0
            };
            choisie.interception = None;
            choisie.saut = Some(flottes::Saut {
                ville: ville.clone(),
                depart: maintenant,
                arrivee,
                retour: false,
                alerte,
                risque_pct,
                resolu: false,
                zone: None,
                raid: None,
                pillage: None,
                iris: false,
            });
            Ok(())
        }
        Action::AcheterCamp {
            flotte,
            camp,
            objet,
            quantite,
        } => crate::marche_noir::acheter(d, etat, *flotte, camp, objet, *quantite, maintenant),
        Action::DenoncerCamp { camp } => crate::marche_noir::denoncer(d, etat, camp, maintenant),
        Action::RepartirChargement { flotte, actif } => {
            let rang = *flotte;
            let f = etat.flottes.get_mut(rang).ok_or(Refus::DemandeInvalide)?;
            f.repartir = *actif;
            let en_route = f.saut.is_none()
                && !f.en_escorte()
                && f.trajet
                    .as_ref()
                    .is_some_and(|t| t.barrage.is_none() && t.arrivee > maintenant);
            if en_route {
                let ancien = f.trajet.clone().unwrap_or_else(|| unreachable!());
                let but = ancien.points.last().map_or([0.0, 0.0], |p| [p[0], p[1]]);
                // Le carburant pas encore brûlé revient d'abord dans la soute.
                let mut essai = etat.clone();
                essai.flottes[rang].arreter(maintenant);
                if let Some(mut trajet) = flottes::preparer(d, &essai, rang, but, maintenant) {
                    trajet.attaque = ancien.attaque;
                    essai.flottes[rang].partir(trajet, maintenant);
                    etat.flottes[rang] = essai.flottes.swap_remove(rang);
                }
            }
            Ok(())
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
        } => {
            if etat.tutoriel < TUTO_LIBRE || flottes::imperdable(d, objet) {
                return Err(Refus::DemandeInvalide);
            }
            // D640 : des déchets jetés à la base ou en ville, non ; dans la nature, cela se sait.
            let dechet = d.capitale.inspection.dechets.contains(objet);
            if dechet && !crate::capitale::dans_la_nature(d, etat, *flotte) {
                return Err(Refus::DemandeInvalide);
            }
            sortir_de_soute(d, etat, *flotte, *position, objet, *quantite)?;
            if dechet {
                crate::capitale::accorder(d, etat, "pollueur", maintenant);
            }
            Ok(())
        }
        Action::ChargerEau { flotte } => {
            crate::incendies::charger_eau(d, etat, *flotte, maintenant).map(|_| ())
        }
        Action::Eteindre { flotte, feu } => {
            crate::incendies::eteindre(d, etat, *flotte, feu, maintenant).map(|_| ())
        }
        Action::DeposerSurvivants { flotte } => {
            let choisie = flotte_arretee(etat, *flotte)?;
            // D1178 (Preda, 18/12 : « ramener à la Métropole ou à la Capitale ») : la Capitale les reçoit aussi.
            if !d
                .carte
                .villes
                .values()
                .copied()
                .chain(std::iter::once(d.carte.capitale))
                // D1778 (Preda, 25/12) : et les Résidences de l'État.
                .chain(crate::infrastructures::residences(d))
                .any(|lieu| choisie.est_a(d, lieu))
            {
                return Err(Refus::PasSurPlace);
            }
            let n = choisie.soute.remove("survivant").unwrap_or(0.0).round() as i64;
            if n <= 0 {
                return Err(Refus::EmplacementVide);
            }
            let prime = n * d.evenements.regles.prime_survivant_tx;
            etat.tx += prime;
            crate::capitale::accorder(d, etat, "bon_samaritain", maintenant);
            // D1139 : un sauvetage rapporte de la réputation.
            let gain = n * d.capitale.reputation.survivant;
            crate::capitale::reputation(etat, "survivants", gain, maintenant);
            let note = crate::journal::Evenement::Survivants {
                nombre: n as u32,
                prime_tx: prime,
            };
            crate::journal::noter(etat, maintenant, note);
            Ok(())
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
            let choisie = flotte_arretee(etat, *flotte)?;
            let mut lieux = d.carte.villes.values().chain([&d.carte.capitale]);
            if !lieux.any(|lieu| choisie.est_a(d, *lieu)) {
                return Err(Refus::PasSurPlace);
            }
            let n = choisie.soute.remove(crate::ouvrages::FUGITIF);
            let n = n.unwrap_or(0.0).round() as i64;
            if n <= 0 {
                return Err(Refus::EmplacementVide);
            }
            let prime = n * d.evenements.regles.prime_fugitif_tx;
            etat.tx += prime;
            let note = crate::journal::Evenement::FugitifLivre { prime_tx: prime };
            crate::journal::noter(etat, maintenant, note);
            Ok(())
        }
        Action::VendreEscale { flotte } => {
            // D630 : une flotte arrêtée dans une Métropole de Teide vend sa soute à l'acheteur de la
            // ville, au cours du jour (D582) ; pas de cargo, donc pas de course ni de Quai.
            let ici = etat.flottes.get(*flotte).and_then(|f| {
                if f.vaisseaux.is_empty() || f.escale(maintenant).is_some() {
                    return None;
                }
                d.carte
                    .villes
                    .iter()
                    .find(|(_, lieu)| f.est_a(d, **lieu))
                    .map(|(id, _)| id.clone())
            });
            if let Some(ville) = ici {
                // D829 : une Métropole sabotée à 0 % ne rachète plus rien.
                if etat
                    .structures_hs
                    .contains(&crate::superviseurs::metropole(&ville))
                {
                    return Err(Refus::StructureHorsService);
                }
                let acheteur = d.ville(&ville).ok_or(Refus::PasSurPlace)?.acheteur.clone();
                let mut prix_du_jour = std::collections::BTreeMap::new();
                for objet in etat.flottes[*flotte].soute.keys() {
                    if let Some(prix) = d.rachat(objet, &acheteur).filter(|_| objet != "carburant")
                    {
                        prix_du_jour.insert(
                            objet.clone(),
                            prix * cours_du_jour(d, etat, &ville, objet, maintenant),
                        );
                    }
                }
                if prix_du_jour.is_empty() {
                    return Err(Refus::PasRachete);
                }
                let soute = &mut etat.flottes[*flotte].soute;
                let mut valeur = 0.0;
                let mut dechets = 0.0;
                for (objet, prix) in &prix_du_jour {
                    let q = soute.remove(objet).unwrap_or(0.0);
                    valeur += q * prix;
                    dechets += crate::capitale::dechets_attendus(d, objet, q);
                }
                // D658 : ces ventes à Teide laissent supposer des déchets.
                etat.dechets_attendus_kg += dechets;
                let brut_tx = (valeur + 1e-9).floor() as i64;
                // D985 : une part de la vente rembourse les prêts.
                etat.tx += crate::prets::sur_vente(
                    d,
                    etat,
                    brut_tx - brut_tx * d.metropole.regles.taxe_pct / 100,
                    maintenant,
                );
                return Ok(());
            }
            let (choisie, ville) = flotte_en_escale(etat, *flotte, maintenant)?;
            let soute = choisie.soute.clone();
            // L'exotique étranger au cours du stock de la Métropole (D287), qu'il fait monter ; celui de
            // la planète à son prix fixe (D283) ; le reste à son prix chez Sellr, au cours du jour de la
            // ville. Pas de cargo : pas de course.
            let mut valeur = 0.0;
            let mut vendus = Vec::new();
            for (objet, &quantite) in &soute {
                if objet == "carburant" {
                    continue;
                }
                let v = crate::exotique::vendre(d, etat, &ville, objet, quantite, maintenant)
                    .or_else(|| {
                        d.rachat_exotique(&ville, objet, 0.0)
                            .or_else(|| {
                                d.rachat(objet, "sellr")
                                    .map(|p| p * d.cours(&ville, objet, maintenant))
                            })
                            .map(|p| p * quantite)
                    });
                if let Some(v) = v {
                    valeur += v;
                    vendus.push(objet.clone());
                }
            }
            if vendus.is_empty() {
                return Err(Refus::PasRachete);
            }
            for objet in vendus {
                etat.flottes[*flotte].soute.remove(&objet);
            }
            let brut_tx = (valeur + 1e-9).floor() as i64;
            // D985 : une part de la vente rembourse les prêts.
            etat.tx += crate::prets::sur_vente(
                d,
                etat,
                brut_tx - brut_tx * d.metropole.regles.taxe_pct / 100,
                maintenant,
            );
            Ok(())
        }
        Action::IntercepterHorde { flotte, horde } => {
            crate::rencontres::intercepter(d, etat, *flotte, *horde, maintenant)
        }
        Action::Attaquer { flotte, ruche } => {
            let lieu = crate::combat::lieu_ruche(d, etat, *ruche).ok_or(Refus::DemandeInvalide)?;
            if crate::combat::repousse(d, etat, *ruche, maintenant) {
                return Err(Refus::RucheDetruite);
            }
            let choisie = flotte_arretee(etat, *flotte)?;
            if !choisie.est_a(d, lieu) {
                return Err(Refus::PasSurPlace);
            }
            if crate::combat::combattants(d, choisie).is_empty() {
                return Err(Refus::SansArme);
            }
            crate::combat::livrer(d, etat, *flotte, *ruche, maintenant);
            Ok(())
        }
        Action::Equipage { equipier, actif } => {
            let e = etat
                .equipage
                .get_mut(equipier)
                .ok_or(Refus::DemandeInvalide)?;
            e.actif = *actif;
            let en_route = crate::equipage::flotte_de(etat, equipier)
                .map(|(rang, _)| rang)
                .filter(|&rang| {
                    let f = &etat.flottes[rang];
                    f.saut.is_none()
                        && f.trajet
                            .as_ref()
                            .is_some_and(|t| t.barrage.is_none() && t.arrivee > maintenant)
                });
            if let Some(rang) = en_route {
                let ancien = etat.flottes[rang]
                    .trajet
                    .clone()
                    .unwrap_or_else(|| unreachable!());
                let but = ancien.points.last().map_or([0.0, 0.0], |p| [p[0], p[1]]);
                if let Some(mut trajet) = flottes::preparer_en_route(d, etat, rang, but, maintenant)
                {
                    trajet.attaque = ancien.attaque;
                    let flotte = &mut etat.flottes[rang];
                    flotte.partir(trajet, maintenant);
                }
            }
            Ok(())
        }
        Action::RavitaillerBastion { flotte, bastion } => {
            let fiche = d
                .carte
                .bastions
                .get(*bastion)
                .ok_or(Refus::DemandeInvalide)?;
            let lieu = fiche.point;
            if !flotte_arretee(etat, *flotte)?.est_a(d, lieu) {
                return Err(Refus::PasSurPlace);
            }
            crate::front::livrer(
                d,
                etat,
                *flotte,
                *bastion,
                crate::front::Voie::Moi,
                lieu,
                maintenant,
            )
        }
        Action::DeposerBastion { flotte, bastion } => {
            if d.carte.bastions.get(*bastion).is_none() {
                return Err(Refus::DemandeInvalide);
            }
            let choisie = flotte_arretee(etat, *flotte)?;
            let ici = d
                .carte
                .superviseurs
                .iter()
                .copied()
                .find(|&s| choisie.est_a(d, s))
                .ok_or(Refus::PasSurPlace)?;
            crate::front::livrer(
                d,
                etat,
                *flotte,
                *bastion,
                crate::front::Voie::Superviseur,
                ici,
                maintenant,
            )
        }
        Action::AllerRavitailler {
            flotte,
            bastion,
            voie,
        } => {
            let choisie = etat.flottes.get(*flotte).ok_or(Refus::DemandeInvalide)?;
            if choisie.vaisseaux.is_empty() {
                return Err(Refus::EmplacementVide);
            }
            if choisie.saut.is_some() {
                return Err(Refus::FlotteEnRoute);
            }
            let porte = ["munitions", "carburant", "plaque"]
                .iter()
                .any(|o| choisie.soute.get(*o).is_some_and(|&n| n > 0.0));
            if !porte {
                return Err(Refus::ObjetAbsent);
            }
            // D1436 : seulement le carburant de son retour : rien à livrer.
            let reserve = crate::front::reserve_retour(d, d.front.bastion(*bastion), choisie);
            if ["munitions", "plaque"]
                .iter()
                .all(|o| choisie.soute.get(*o).is_none_or(|&n| n <= 0.0))
                && choisie.soute.get("carburant").copied().unwrap_or(0.0) <= reserve
            {
                return Err(Refus::ReserveRetour);
            }
            choisie.depart_possible(d)?;
            if choisie
                .prise_par_la_maree(d, etat.tutoriel, &etat.ruptures, maintenant)
                .is_some()
            {
                return Err(Refus::PriseParLaMaree);
            }
            let depuis = choisie.position_a(maintenant);
            let but = crate::front::destination(d, depuis, *bastion, *voie)
                .ok_or(Refus::DemandeInvalide)?;
            let mut trajet = flottes::trajet_ou_refus(d, etat, *flotte, but, maintenant)?;
            trajet.front = Some(crate::flottes::MissionFront {
                bastion: *bastion,
                voie: *voie,
                nettoyer: false,
            });
            etat.flottes[*flotte].partir(trajet, maintenant);
            Ok(())
        }
        Action::NettoyerBastion { flotte, bastion } => {
            let lieu = d
                .carte
                .bastions
                .get(*bastion)
                .ok_or(Refus::DemandeInvalide)?
                .point;
            if !flotte_arretee(etat, *flotte)?.est_a(d, lieu) {
                return Err(Refus::PasSurPlace);
            }
            crate::front::nettoyer(d, etat, *flotte, *bastion, maintenant)
        }
        Action::AllerNettoyer { flotte, bastion } => {
            let lieu = d
                .carte
                .bastions
                .get(*bastion)
                .ok_or(Refus::DemandeInvalide)?
                .point;
            if !crate::front::connu(d, etat, *bastion, maintenant).infecte() {
                return Err(Refus::BastionSain);
            }
            let choisie = etat.flottes.get(*flotte).ok_or(Refus::DemandeInvalide)?;
            if choisie.saut.is_some() {
                return Err(Refus::FlotteEnRoute);
            }
            if crate::combat::combattants(d, choisie).is_empty() {
                return Err(Refus::SansArme);
            }
            choisie.depart_possible(d)?;
            if choisie
                .prise_par_la_maree(d, etat.tutoriel, &etat.ruptures, maintenant)
                .is_some()
            {
                return Err(Refus::PriseParLaMaree);
            }
            let mut trajet = flottes::trajet_ou_refus(d, etat, *flotte, lieu, maintenant)?;
            trajet.front = Some(crate::flottes::MissionFront {
                bastion: *bastion,
                voie: crate::front::Voie::Moi,
                nettoyer: true,
            });
            etat.flottes[*flotte].partir(trajet, maintenant);
            Ok(())
        }
        Action::AllerAttaquer { flotte, ruche } => {
            let lieu = crate::combat::lieu_ruche(d, etat, *ruche).ok_or(Refus::DemandeInvalide)?;
            if crate::combat::repousse(d, etat, *ruche, maintenant) {
                return Err(Refus::RucheDetruite);
            }
            let choisie = etat.flottes.get(*flotte).ok_or(Refus::DemandeInvalide)?;
            if choisie.saut.is_some() {
                return Err(Refus::FlotteEnRoute);
            }
            if crate::combat::combattants(d, choisie).is_empty() {
                return Err(Refus::SansArme);
            }
            choisie.depart_possible(d)?;
            if choisie
                .prise_par_la_maree(d, etat.tutoriel, &etat.ruptures, maintenant)
                .is_some()
            {
                return Err(Refus::PriseParLaMaree);
            }
            let mut trajet = flottes::trajet_ou_refus(d, etat, *flotte, lieu, maintenant)?;
            trajet.attaque = Some(*ruche);
            let flotte = &mut etat.flottes[*flotte];
            flotte.partir(trajet, maintenant);
            Ok(())
        }
        Action::Remorquer { flotte } => {
            let base = etat.position(d);
            let f = etat
                .flottes
                .get(*flotte)
                .filter(|f| !f.vaisseaux.is_empty())
                .ok_or(Refus::EmplacementVide)?;
            // D1129 : prise par la marée, ou à sec (pas assez de carburant pour rentrer).
            let prise = f
                .prise_par_la_maree(d, etat.tutoriel, &etat.ruptures, maintenant)
                .is_some();
            if !prise
                && (f.trajet.is_some()
                    || f.est_a(d, base)
                    || !flottes::a_sec_pour(d, etat, *flotte, base, maintenant))
            {
                return Err(Refus::PasPrise);
            }
            let prix = d.flottes.regles.remorquage_tx;
            if etat.tx < prix {
                return Err(Refus::TxInsuffisants);
            }
            etat.tx -= prix;
            let f = &mut etat.flottes[*flotte];
            f.arreter(maintenant);
            f.position = base;
            // D1129 (Preda, Q-K188 : « Galérien automatique pour une flotte bloquée ») : à sec, remorquée.
            if !prise {
                crate::capitale::accorder(d, etat, "galerien", maintenant);
            }
            Ok(())
        }
        Action::ReparerVehicules { flotte } => {
            let base = etat.position(d);
            let points: f64 = {
                let choisie = flotte_arretee(etat, *flotte)?;
                if !choisie.est_a(d, base) {
                    return Err(Refus::PasSurPlace);
                }
                choisie.vaisseaux.iter().map(|v| v.degats_pct).sum()
            };
            if points <= 0.0 {
                return Err(Refus::RienAReparer);
            }
            let cout = (points * d.flottes.combat.reparation_tx_par_point - 1e-9).ceil() as i64;
            if etat.tx < cout {
                return Err(Refus::TxInsuffisants);
            }
            etat.tx -= cout;
            for v in &mut etat.flottes[*flotte].vaisseaux {
                v.degats_pct = 0.0;
            }
            Ok(())
        }
        Action::RentrerSaut { flotte } => {
            let (choisie, ville) = flotte_en_escale(etat, *flotte, maintenant)?;
            // D992 : venue par l'Iris sans voler, elle rentre par l'Iris.
            if !choisie.vole(d) {
                return Err(Refus::NeVolePas);
            }
            // D993 : un Logistique non plus.
            if crate::infrastructures::sans_hyperespace(d, choisie) {
                return Err(Refus::SansHyperespace);
            }
            let planete = d.planete_de_ville(&ville).ok_or(Refus::DemandeInvalide)?;
            let destination = d
                .flottes
                .saut
                .destination(&planete.id)
                .ok_or(Refus::HorsDePortee)?;
            choisie.depart_possible(d)?;
            let maintenant = maintenant.max(choisie.fin_du_quai());
            let duree = destination.duree_s(maintenant);
            bruler_carburant(d, choisie, duree)?;
            choisie.saut = Some(flottes::Saut {
                ville,
                depart: maintenant,
                arrivee: maintenant + d.flottes.saut.charge_s + duree,
                retour: true,
                alerte: false,
                risque_pct: 0.0,
                resolu: true,
                zone: None,
                raid: None,
                pillage: None,
                iris: false,
            });
            Ok(())
        }
        Action::Arreter { flotte } => {
            let flotte = etat
                .flottes
                .get_mut(*flotte)
                .filter(|f| f.trajet.is_some())
                .ok_or(Refus::DemandeInvalide)?;
            if flotte.en_escorte() {
                return Err(Refus::FlotteOccupee);
            }
            flotte.arreter(maintenant);
            if etat.tutoriel == TUTO_ARRETER {
                etat.tutoriel = TUTO_CONTOURNER;
            }
            Ok(())
        }
        Action::Recuperer { flotte } => {
            let mission = etat
                .mission
                .as_ref()
                .and_then(|id| crate::missions::trouver(d, etat, id, maintenant));
            let mission = mission.ok_or(Refus::DemandeInvalide)?;
            // PROVISOIRE : les missions plus dures demandent des combats, pas encore écrits (D1347 : marquées avant).
            if mission.niveau > d.missions.niveau_jouable && mission.toxine.is_none() {
                return Err(Refus::MissionTropDure);
            }
            let flotte = flotte_sur_place(d, etat, *flotte, mission.retrait)?;
            if flotte.mission.is_some() {
                return Err(Refus::DemandeInvalide);
            }
            // D1438 : une flotte pleine prend quand même la caisse, en surcharge.
            if flotte.fret_kg(d) + mission.poids_kg > flotte.soute_limite_kg(d) + EPSILON {
                return Err(Refus::SoutePleine);
            }
            flotte.mission = Some(mission.id.clone());
            if etat.tutoriel == TUTO_RECUPERER {
                etat.tutoriel = TUTO_PARTIR_LIVRER;
            }
            Ok(())
        }
        Action::Livrer { flotte } => {
            let portee = flotte_arretee(etat, *flotte)?.mission.clone();
            let mission = portee
                .and_then(|id| crate::missions::trouver(d, etat, &id, maintenant))
                .ok_or(Refus::DemandeInvalide)?;
            // D1588 : une dose de toxine : versée dans le nid, elle réveille une horde ; l'étape n'est faite qu'une fois
            // cette horde repoussée.
            if let Some(dose) = &mission.toxine {
                flotte_sur_place(d, etat, *flotte, mission.livraison)?;
                match crate::toxine::empeche(d, etat, dose, maintenant) {
                    Some(crate::toxine::EmpecheToxine::Attaque) => return Err(Refus::HordeDejaLa),
                    Some(crate::toxine::EmpecheToxine::Repos) => return Err(Refus::ToxineRepos),
                    None => {}
                }
                let ruche =
                    crate::toxine::nid(d, etat, dose, maintenant).ok_or(Refus::DemandeInvalide)?;
                etat.flottes[*flotte].mission = None;
                if etat.mission.as_ref() == Some(&mission.id) {
                    etat.mission = None;
                }
                etat.toxine = crate::toxine::EtatToxine {
                    nid: None,
                    versee: Some(crate::toxine::DoseVersee {
                        mission: mission.id.clone(),
                        ruche,
                        le: maintenant,
                    }),
                    le: Some(maintenant),
                };
                return Ok(());
            }
            flotte_sur_place(d, etat, *flotte, mission.livraison)?.mission = None;
            etat.tx += mission.prime_tx;
            // D1435 : pendant la prise en main seulement, droit à la Centrale.
            if etat.tutoriel < TUTO_LIBRE {
                etat.ranger_centrale(d, "charbon", mission.charbon_kg);
            } else {
                etat.ajouter("charbon", mission.charbon_kg);
            }
            etat.missions_faites.push(mission.id.clone());
            if etat.mission.as_ref() == Some(&mission.id) {
                etat.mission = None;
            }
            if etat.tutoriel == TUTO_LIVRER {
                crate::choix::livrer(d, etat);
                etat.tutoriel = TUTO_ACHETER_CARBURANT;
            }
            Ok(())
        }
        Action::AcheterSurPlace {
            flotte,
            objet,
            quantite,
        } => {
            let fiche = d.objet(objet).ok_or(Refus::PasEnVente)?;
            let prix = d.article_achat(objet).and_then(|a| a.achat);
            if !quantite_valide(*quantite) || (!fiche.vrac && quantite.fract() != 0.0) {
                return Err(Refus::QuantiteInvalide);
            }
            // La ville où la flotte est arrêtée : son cours du jour (D582). Pas de livraison, mais
            // la taxe sur les combustibles reste due.
            let escale = etat
                .flottes
                .get(*flotte)
                .and_then(|f| f.escale(maintenant))
                .map(str::to_string);
            let en_escale = escale.is_some();
            let ici = if let Some(ville) = escale {
                ville
            } else {
                let choisie = flotte_arretee(etat, *flotte)?;
                d.carte
                    .villes
                    .iter()
                    .find(|(_, lieu)| choisie.est_a(d, **lieu))
                    .map(|(id, _)| id.clone())
                    .ok_or(Refus::PasSurPlace)?
            };
            // Sans article en vente : l'exotique de la planète, seulement pour une flotte venue
            // d'ailleurs, en escale dans une de ses Métropoles (D601).
            let unitaire = match prix {
                Some(prix) => prix * cours_du_jour(d, etat, &ici, objet, maintenant),
                None if en_escale
                    && d.planete_de_ville(&ici)
                        .is_some_and(|p| p.exotique == *objet) =>
                {
                    d.metropole.exotique.achat_chez_soi_tx
                }
                None => return Err(Refus::PasEnVente),
            };
            let montant = prix_achat(*quantite, unitaire);
            // D649 : une flotte d'une autre planète, aux compagnies de celle-ci : la loi de son Parlement.
            let planete_ici = d.planete_de_ville(&ici).map(|p| p.id.clone());
            let taxe_parlement = match (&planete_ici, prix.is_some() && en_escale) {
                (Some(p), true) => {
                    let lois = crate::parlement::lois_de(etat, p);
                    if !lois.traders_ouverts {
                        return Err(Refus::TradersInterdits);
                    }
                    montant * i64::from(lois.taxe_traders_pct) / 100
                }
                _ => 0,
            };
            let cout = montant
                + taxe_parlement
                + if fiche.categorie == "combustible" {
                    taxe_combustible(d, etat, montant)
                } else {
                    0
                };
            if etat.tx < cout {
                return Err(Refus::TxInsuffisants);
            }
            let choisie = etat
                .flottes
                .get_mut(*flotte)
                .ok_or(Refus::EmplacementVide)?;
            let poids = quantite * fiche.poids_kg;
            if !choisie.a_la_place(d, objet, poids) {
                return Err(if fiche.liquide {
                    Refus::ReservoirPlein
                } else {
                    Refus::SoutePleine
                });
            }
            *choisie.soute.entry(objet.clone()).or_insert(0.0) += quantite;
            etat.tx -= cout;
            if let Some(p) = planete_ici {
                crate::parlement::verser(etat, &p, taxe_parlement);
            }
            if etat.tutoriel == TUTO_ACHETER_CARBURANT {
                etat.tutoriel = TUTO_RENTRER;
            }
            Ok(())
        }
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
        Action::Rechercher { recherche, louer } => {
            crate::recherches::lancer(d, etat, recherche, *louer, maintenant)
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
        Action::LouerRobots {
            generation,
            nombre,
            duree,
        } => crate::locations::louer_robots(d, etat, *generation, *nombre, *duree, maintenant),
        Action::LouerTourelles {
            objet,
            nombre,
            duree,
        } => crate::locations::louer_tourelles(d, etat, objet, *nombre, *duree, maintenant),
        Action::EquipeBatiment { batiment } => {
            crate::locations::equipe_batiment(d, etat, *batiment, maintenant)
        }
        Action::EquipeChantier => crate::locations::equipe_chantier(d, etat, maintenant),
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
        Action::RemplirReservoir { flotte } => {
            let base = etat.position(d);
            let objet = d
                .flottes
                .vitesse
                .carburants
                .iter()
                .map(|c| c.objet.clone())
                .find(|o| etat.stock(o) > EPSILON)
                .ok_or(Refus::ObjetAbsent)?;
            let stock = etat.stock(&objet);
            let choisie = flotte_sur_place(d, etat, *flotte, base)?;
            let poids = d.poids_kg(&objet).max(1e-9);
            let place = (choisie.reservoir_max_kg(d) - choisie.liquides_kg(d)).max(0.0) / poids;
            let quantite = stock.min(place).floor();
            if quantite < 1.0 {
                return Err(Refus::ReservoirPlein);
            }
            *choisie.soute.entry(objet.clone()).or_insert(0.0) += quantite;
            etat.ajouter(&objet, -quantite);
            Ok(())
        }
        Action::ViderReservoir { flotte } => {
            let base = etat.position(d);
            let choisie = flotte_sur_place(d, etat, *flotte, base)?;
            let (liquides, reste): (
                std::collections::BTreeMap<String, f64>,
                std::collections::BTreeMap<String, f64>,
            ) = std::mem::take(&mut choisie.soute)
                .into_iter()
                .partition(|(objet, _)| d.liquide(objet));
            choisie.soute = reste;
            if liquides.is_empty() {
                return Err(Refus::EmplacementVide);
            }
            for (objet, quantite) in liquides {
                etat.ajouter(&objet, quantite);
            }
            verifier_entrepot(d, etat)?;
            Ok(())
        }
        Action::RenommerVaisseau {
            flotte,
            position,
            nom,
        } => {
            let nom: String = nom.chars().filter(|c| !c.is_control()).collect();
            let nom = nom.trim();
            if nom.chars().count() > NOM_VAISSEAU_MAX {
                return Err(Refus::DemandeInvalide);
            }
            let vaisseau = etat
                .flottes
                .get_mut(*flotte)
                .and_then(|f| f.vaisseaux.get_mut(*position))
                .ok_or(Refus::DemandeInvalide)?;
            vaisseau.nom = (!nom.is_empty()).then(|| nom.to_string());
            Ok(())
        }
        Action::PasserStock {
            flotte,
            de,
            vers,
            objet,
            quantite,
        } => {
            let fiche = d.objet(objet).ok_or(Refus::DemandeInvalide)?;
            if !quantite_valide(*quantite) || (!fiche.vrac && quantite.fract() != 0.0) {
                return Err(Refus::QuantiteInvalide);
            }
            let choisie = etat
                .flottes
                .get_mut(*flotte)
                .ok_or(Refus::EmplacementVide)?;
            if choisie.trajet.is_some() || choisie.colis.is_some() {
                return Err(Refus::FlotteOccupee);
            }
            choisie.passer(d, *de, *vers, objet, *quantite)
        }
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
        } => {
            if !etat.connecte(IdBatiment::Quai) {
                return Err(Refus::DemandeInvalide);
            }
            let base = etat.position(d);
            flotte_sur_place(d, etat, *flotte, base)?;
            sortir_de_soute(d, etat, *flotte, *position, objet, *quantite)?;
            // À la Cuve pour un liquide, à l'Entrepôt pour le reste.
            etat.ajouter(objet, *quantite);
            // D1450 : l'Entrepôt prend toujours, en surcharge ; la Cuve, elle, ne déborde pas.
            if d.liquide(objet) {
                verifier_cuve(d, etat)?;
            }
            Ok(())
        }
        Action::Decharger { flotte } => {
            let tutoriel = etat.tutoriel;
            let choisie = {
                let base = etat.position(d);
                flotte_sur_place(d, etat, *flotte, base)?
            };
            if choisie.soute.is_empty() {
                return Err(Refus::EmplacementVide);
            }
            // Les survivants (D636) restent à bord : on les ramène dans une Métropole. D976 : hors prise en main, les
            // liquides restent au Réservoir (on les vide à part).
            let garde = |objet: &str| {
                flottes::passager(objet) || (tutoriel >= TUTO_LIBRE && d.liquide(objet))
            };
            let (gardes, soute): (
                std::collections::BTreeMap<String, f64>,
                std::collections::BTreeMap<String, f64>,
            ) = std::mem::take(&mut choisie.soute)
                .into_iter()
                .partition(|(objet, _)| garde(objet));
            choisie.soute = gardes;
            if soute.is_empty() {
                return Err(Refus::EmplacementVide);
            }
            // D1307 : pendant la prise en main, son carburant va à la Centrale (après, les liquides restent à bord).
            // D1435 : ensuite, tout va à l'Entrepôt ; le joueur ravitaille sa Centrale lui-même.
            for (objet, quantite) in soute {
                if tutoriel < TUTO_LIBRE {
                    etat.ranger_centrale(d, &objet, quantite);
                } else {
                    etat.ajouter(&objet, quantite);
                }
            }
            // D1450 (Preda, 21/12 : « on doit pouvoir décharger à la base même si ça la surcharge ») : pas de limite ; l'état de
            // l'Entrepôt baisse avec sa surcharge, et celui de la colonie avec lui (bilan).
            if etat.tutoriel == TUTO_DECHARGER {
                etat.tutoriel = TUTO_RELANCER_PERIMETRE;
            }
            Ok(())
        }
        Action::RecupererInteret { flotte, numero } => {
            let rang = etat
                .points_interet
                .iter()
                .position(|p| p.numero == *numero)
                .ok_or(Refus::DemandeInvalide)?;
            let mut point = etat.points_interet[rang].clone();
            // D1133 : un autre colon a déjà ramassé le trésor de cette tempête.
            if point
                .tempete
                .as_ref()
                .is_some_and(|t| etat.tresors_pris.contains(t))
            {
                return Err(Refus::InteretPerdu);
            }
            // D1870, D1878 : un camp perdu reste à prendre, un moment.
            if crate::appels::recuperer(d, etat, *flotte, &mut point)? {
                etat.points_interet.retain(|p| p.numero != *numero);
                crate::quetes::point_pris(d, etat, &point, maintenant);
            } else {
                // D1873 : un filon garde ce qui n'en est pas sorti.
                etat.points_interet[rang] = point;
            }
            Ok(())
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
        Action::PoserGenerateur { objet } => {
            if !etat.connecte(IdBatiment::Perimetre) {
                return Err(Refus::DemandeInvalide);
            }
            if crate::dome::generateur(d, objet).is_none() {
                return Err(Refus::DemandeInvalide);
            }
            if etat.dome.len() >= crate::dome::places(d, etat) {
                return Err(Refus::PlusDePlace);
            }
            prendre(etat, objet, 1.0)?;
            etat.dome.push(objet.clone());
            Ok(())
        }
        Action::PoserRadar { objet } => {
            if !etat.connecte(IdBatiment::Perimetre) {
                return Err(Refus::DemandeInvalide);
            }
            if crate::dome::fiche_radar(d, objet).is_none() {
                return Err(Refus::DemandeInvalide);
            }
            prendre(etat, objet, 1.0)?;
            if let Some(ancien) = etat.radar_perimetre.replace(objet.clone()) {
                etat.ajouter(&ancien, 1.0);
            }
            Ok(())
        }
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
        Action::ChargerRaffinerie { kg } => {
            let regles = &d.production.raffinerie;
            if !etat.connecte(IdBatiment::Raffinerie) {
                return Err(Refus::DemandeInvalide);
            }
            if !quantite_valide(*kg) {
                return Err(Refus::QuantiteInvalide);
            }
            if etat.stock(&regles.entree) <= EPSILON {
                return Err(Refus::ObjetAbsent);
            }
            // Pas plus que ce que son stockage accepte (D546).
            let place = stockage::place_kg(d, etat, IdBatiment::Raffinerie);
            let quantite = kg.min(etat.stock(&regles.entree)).min(place);
            if quantite <= EPSILON {
                return Err(Refus::StockagePlein);
            }
            etat.ajouter(&regles.entree, -quantite);
            if etat.tutoriel == TUTO_RAFFINER {
                // Le premier lot sort tout de suite : le joueur voit ce que la machine donne.
                for sortie in &regles.sorties {
                    etat.ajouter(&sortie.objet, quantite * sortie.part);
                }
                // D855 : le Recycleur s'achète à la Capitale ; ses étapes ont quitté la prise en main.
                etat.tutoriel = TUTO_DECHARGER;
            } else {
                etat.ajouter(&regles.charge, quantite);
            }
            Ok(())
        }
        Action::ChargerRecycleur { kg } => {
            let regles = &d.production.recycleur;
            if !etat.connecte(IdBatiment::Recycleur) {
                return Err(Refus::DemandeInvalide);
            }
            if !quantite_valide(*kg) {
                return Err(Refus::QuantiteInvalide);
            }
            if etat.stock(&regles.objet) <= EPSILON {
                return Err(Refus::ObjetAbsent);
            }
            // Pas plus que ce que son stockage accepte (D546) : c'est autant de place rendue à
            // l'Entrepôt.
            let place = stockage::place_kg(d, etat, IdBatiment::Recycleur);
            let quantite = kg.min(etat.stock(&regles.objet)).min(place);
            if quantite <= EPSILON {
                return Err(Refus::StockagePlein);
            }
            etat.ajouter(&regles.objet, -quantite);
            etat.ajouter(&regles.charge, quantite);
            Ok(())
        }
        Action::RecyclageAuto { actif } => {
            if !etat.connecte(IdBatiment::Recycleur) {
                return Err(Refus::DemandeInvalide);
            }
            if *actif
                && !etat.module_pose(IdBatiment::Recycleur, &d.production.recycleur.module_auto)
            {
                return Err(Refus::ModuleRequis);
            }
            etat.recycleur.auto = *actif;
            Ok(())
        }

        Action::Charger {
            batiment,
            objet,
            quantite,
        } => {
            if !etat.connecte(*batiment) {
                return Err(Refus::DemandeInvalide);
            }
            if !accepte(d, *batiment, objet) {
                return Err(Refus::ObjetRefuse);
            }
            if *batiment == IdBatiment::LanceMissiles
                && !crate::missiles::colonie::a_sa_ligue(d, etat, objet)
            {
                return Err(Refus::LigueRequise);
            }
            if !demande(d, etat, *batiment, objet) {
                return Err(Refus::PlanRequis);
            }
            let fiche = d.objet(objet).ok_or(Refus::ObjetAbsent)?;
            if !quantite_valide(*quantite) || (!fiche.vrac && quantite.fract() != 0.0) {
                return Err(Refus::QuantiteInvalide);
            }
            // Pas plus que ce que le stockage du bâtiment accepte (D546).
            let place = stockage::place_kg(d, etat, *batiment);
            let mut combien = quantite.min(etat.stock(objet));
            if fiche.poids_kg > 0.0 {
                combien = combien.min(place / fiche.poids_kg);
            }
            if !fiche.vrac {
                combien = (combien + EPSILON).floor();
            }
            if combien <= EPSILON {
                return Err(if etat.stock(objet) <= EPSILON {
                    Refus::ObjetAbsent
                } else {
                    Refus::StockagePlein
                });
            }
            etat.ajouter(objet, -combien);
            etat.ajouter(&cle_dans(*batiment, objet), combien);
            if *batiment == IdBatiment::Raffinerie {
                // D1100 : une matière qui n'était plus chargée prend la fin de la file.
                let file = file_raffinerie(d, etat);
                etat.raffinerie.ordre.retain(|o| file.contains(o));
                if !etat.raffinerie.ordre.contains(objet) {
                    etat.raffinerie.ordre.push(objet.clone());
                }
            }
            Ok(())
        }
        Action::ChargerMinerai => {
            let roches: Vec<(String, f64)> = etat
                .entrepot
                .iter()
                .filter(|(o, &q)| {
                    q > EPSILON
                        && d.objet(o).is_some_and(|f| f.categorie == "roche")
                        && accepte(d, IdBatiment::Raffinerie, o)
                })
                .map(|(o, &q)| (o.clone(), q))
                .collect();
            if roches.is_empty() {
                return Err(Refus::ObjetAbsent);
            }
            let mut charge = false;
            for (objet, quantite) in roches {
                let une = Action::Charger {
                    batiment: IdBatiment::Raffinerie,
                    objet,
                    quantite,
                };
                match appliquer(d, etat, &une, maintenant) {
                    Ok(()) => charge = true,
                    Err(Refus::StockagePlein) => break,
                    Err(refus) => return Err(refus),
                }
            }
            if charge {
                Ok(())
            } else {
                Err(Refus::StockagePlein)
            }
        }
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
        Action::Vider { batiment, partie } => {
            let mut rendu = false;
            // D1475 : l'Entrée ou la Sortie seule.
            let garde = |etat: &EtatBase, objet: &str| {
                partie.is_some_and(|p| stockage::partie_de(d, etat, *batiment, objet) != Some(p))
            };
            let cles: Vec<String> = etat.entrepot.keys().cloned().collect();
            for cle in cles {
                let objet = match objet_dans(*batiment, &cle) {
                    Some(objet) => objet.to_string(),
                    None => continue,
                };
                if garde(etat, &objet) {
                    continue;
                }
                let quantite = etat.stock(&cle);
                etat.entrepot.remove(&cle);
                etat.ajouter(&objet, quantite);
                rendu = true;
            }
            // Ce qu'on chargeait avant D572 (minerai brut, scories) revient aussi.
            let anciens = match batiment {
                IdBatiment::Raffinerie => Some((
                    &d.production.raffinerie.charge,
                    &d.production.raffinerie.entree,
                )),
                IdBatiment::Recycleur => Some((
                    &d.production.recycleur.charge,
                    &d.production.recycleur.objet,
                )),
                _ => None,
            };
            // D887 : l'Excavation rend aussi le minerai brut de la prise en main.
            if *batiment == IdBatiment::Foreuse && etat.foreuse.stock > EPSILON {
                let minerai = etat.foreuse.stock;
                etat.foreuse.stock = 0.0;
                etat.ajouter(&d.production.foreuse.objet, minerai);
                rendu = true;
            }
            if let Some((charge, objet)) = anciens {
                let quantite = etat.stock(charge);
                if quantite > EPSILON && *partie != Some(stockage::Partie::Sortie) {
                    etat.entrepot.remove(charge);
                    etat.ajouter(objet, quantite);
                    rendu = true;
                }
            }
            if rendu {
                Ok(())
            } else {
                Err(Refus::EmplacementVide)
            }
        }
        Action::PoserModule { batiment, objet } => {
            let places = places_modules(d, etat, *batiment);
            if !module_pour(d, *batiment, objet) {
                return Err(Refus::ObjetRefuse);
            }
            if etat.module_pose(*batiment, objet) {
                return Err(Refus::DejaMonte);
            }
            if etat.modules.get(batiment).map_or(0, Vec::len) >= places {
                return Err(Refus::PlusDePlace);
            }
            prendre(etat, objet, 1.0)?;
            etat.modules
                .entry(*batiment)
                .or_default()
                .push(objet.clone());
            Ok(())
        }
        Action::RetirerModule { batiment, objet } => {
            let liste = etat
                .modules
                .get_mut(batiment)
                .ok_or(Refus::EmplacementVide)?;
            let position = liste
                .iter()
                .position(|m| m == objet)
                .ok_or(Refus::EmplacementVide)?;
            liste.remove(position);
            if liste.is_empty() {
                etat.modules.remove(batiment);
            }
            if *batiment == IdBatiment::Recycleur && *objet == d.production.recycleur.module_auto {
                etat.recycleur.auto = false;
            }
            etat.ajouter(objet, 1.0);
            Ok(())
        }
        Action::PoserModuleTir { ligne, objet } => {
            crate::perimetre::poser_module(d, etat, *ligne, objet)
        }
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
        Action::Fusionner { objet, fois } => {
            let regles = &d.production.fusionneur;
            let fb = IdBatiment::Fusionneur;
            if !etat.connecte(fb) || *fois == 0 || *fois > 1000 {
                return Err(Refus::DemandeInvalide);
            }
            let (racine, generation) = generation_de(objet).ok_or(Refus::ObjetRefuse)?;
            let vers = generation + regles.saut;
            if vers > regles.generation_max {
                return Err(Refus::GenerationTropHaute);
            }
            let resultat = format!("{racine}_{vers}");
            if d.objet(&resultat).is_none() {
                return Err(Refus::ObjetRefuse);
            }
            let besoin = f64::from(regles.nombre(generation) * fois);
            let cle = cle_dans(fb, objet);
            if etat.stock(&cle) + EPSILON < besoin {
                return Err(Refus::MateriauxInsuffisants);
            }
            etat.ajouter(&cle, -besoin);
            etat.ajouter(&cle_dans(fb, &resultat), f64::from(*fois));
            Ok(())
        }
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
        Action::ChoisirPlanFusion { objet } => {
            let regles = &d.production.fusionneur;
            if !etat.connecte(IdBatiment::Fusionneur) {
                return Err(Refus::DemandeInvalide);
            }
            let (racine, generation) = generation_de(objet).ok_or(Refus::ObjetRefuse)?;
            let vers = generation + regles.saut;
            if vers > regles.generation_max {
                return Err(Refus::GenerationTropHaute);
            }
            if d.objet(objet).is_none() || d.objet(&format!("{racine}_{vers}")).is_none() {
                return Err(Refus::ObjetRefuse);
            }
            etat.plan_fusion = Some(objet.clone());
            Ok(())
        }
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
        Action::ChoisirMoulePoste { poste, moule } => {
            crate::faconneuse::choisir_moule_poste(d, etat, usize::from(*poste), moule)
        }
        Action::ChoisirRecette {
            batiment,
            recette,
            quantite,
        } => {
            let p = &d.production;
            let connue = |id: &String| match batiment {
                IdBatiment::Fonderie => p.fonderie.recettes.iter().any(|r| &r.id == id),
                IdBatiment::Faconneuse => {
                    p.faconneuse.recettes.iter().any(|r| &r.id == id)
                        || crate::faconneuse::ligne(etat, id).is_some()
                }
                IdBatiment::Chantier => p.chantier.recettes.iter().any(|r| &r.id == id),
                IdBatiment::Assembleuse => p.assembleuse.recettes.iter().any(|r| &r.id == id),
                IdBatiment::Constructeur => p.constructeur.recettes.iter().any(|r| &r.id == id),
                _ => false,
            };
            if let Some(id) = recette {
                if !connue(id) {
                    return Err(Refus::RecetteInconnue);
                }
            }
            // D1144 : couler dans un autre moule que le lingot demande d'avoir ce moule.
            if *batiment == IdBatiment::Fonderie {
                let moule = recette
                    .as_ref()
                    .and_then(|id| p.fonderie.recettes.iter().find(|r| &r.id == id))
                    .and_then(|r| r.moule.clone());
                if moule.is_some_and(|m| !crate::faconneuse::moule_possede(etat, &m)) {
                    return Err(Refus::ObjetAbsent);
                }
            }
            if *batiment == IdBatiment::Chantier {
                let module = recette
                    .as_ref()
                    .and_then(|id| p.chantier.recettes.iter().find(|r| &r.id == id))
                    .and_then(|r| r.module.clone());
                if module.is_some_and(|m| !etat.module_pose(IdBatiment::Chantier, &m)) {
                    return Err(Refus::ModuleRequis);
                }
            }
            // D862 : les munitions, aux Workers seulement.
            let ligue = recette.as_ref().and_then(|id| match batiment {
                IdBatiment::Faconneuse => p.faconneuse.recettes.iter().find(|r| &r.id == id),
                IdBatiment::Chantier => p.chantier.recettes.iter().find(|r| &r.id == id),
                IdBatiment::Assembleuse => p.assembleuse.recettes.iter().find(|r| &r.id == id),
                IdBatiment::Constructeur => p.constructeur.recettes.iter().find(|r| &r.id == id),
                _ => None,
            });
            if let Some(l) = ligue.and_then(|r| r.ligue) {
                if etat.ligue != Some(l) {
                    return Err(Refus::LigueRequise);
                }
            }
            // D1603 : les objets complexes attendent que l'atelier ait le niveau.
            if ligue
                .and_then(|r| r.niveau)
                .is_some_and(|n| etat.niveau(*batiment) < n)
            {
                return Err(Refus::AtelierTropBas);
            }
            if quantite.is_some_and(|q| q == 0 || q > 1_000_000) {
                return Err(Refus::QuantiteInvalide);
            }
            let machine = match batiment {
                IdBatiment::Fonderie => &mut etat.fonderie,
                IdBatiment::Faconneuse => &mut etat.faconneuse,
                IdBatiment::Chantier => &mut etat.chantier,
                IdBatiment::Assembleuse => &mut etat.assembleuse,
                IdBatiment::Constructeur => &mut etat.constructeur,
                _ => return Err(Refus::DemandeInvalide),
            };
            machine.recette = recette.clone();
            machine.quantite = if recette.is_some() { *quantite } else { None };
            // Le compteur de ce qui reste à fabriquer repart du nombre commandé.
            let cle = cle_commande(*batiment);
            let reste = machine.quantite.map_or(0.0, f64::from);
            etat.entrepot.remove(&cle);
            if reste > 0.0 {
                etat.entrepot.insert(cle, reste);
            }
            // D1183 : une ligne qui devient la principale ne tourne plus en parallèle.
            if *batiment == IdBatiment::Faconneuse {
                if let Some(id) = recette {
                    etat.faconneuse_paralleles
                        .retain(|m| m.recette.as_ref() != Some(id));
                    etat.entrepot
                        .remove(&crate::faconneuse::cle_commande_ligne(id));
                }
            }
            Ok(())
        }

        Action::FaireTournerLigne {
            ligne,
            marche,
            quantite,
        } => {
            let id = format!("{}{ligne}", crate::faconneuse::PREFIXE);
            if *marche {
                if crate::faconneuse::ligne(etat, &id).is_none() {
                    return Err(Refus::RecetteInconnue);
                }
                if etat.faconneuse.recette.as_deref() == Some(id.as_str()) {
                    return Err(Refus::DemandeInvalide);
                }
                if quantite.is_some_and(|q| q == 0 || q > 1_000_000) {
                    return Err(Refus::QuantiteInvalide);
                }
            }
            let cle = crate::faconneuse::cle_commande_ligne(&id);
            etat.faconneuse_paralleles
                .retain(|m| m.recette.as_deref() != Some(id.as_str()));
            etat.entrepot.remove(&cle);
            if *marche {
                etat.faconneuse_paralleles.push(EtatRecette {
                    recette: Some(id),
                    quantite: *quantite,
                    ..EtatRecette::default()
                });
                if let Some(q) = quantite {
                    etat.entrepot.insert(cle, f64::from(*q));
                }
            }
            Ok(())
        }

        Action::Acheter {
            objet,
            quantite,
            ville,
        } => {
            let fiche = d.objet(objet).ok_or(Refus::PasEnVente)?;
            let article = d.article_achat(objet).ok_or(Refus::PasEnVente)?;
            let prix = article.achat.ok_or(Refus::PasEnVente)?;
            if !article.ouvert_a(etat.ligue) {
                return Err(Refus::ReserveLigue);
            }
            if !quantite_valide(*quantite) || (!fiche.vrac && quantite.fract() != 0.0) {
                return Err(Refus::QuantiteInvalide);
            }
            // Les combustibles se font livrer : un camion à payer (D544), moins cher pour un Trader.
            let livraison = if fiche.categorie == "combustible" {
                frais_port(d, etat, d.metropole.regles.livraison_tx)
            } else {
                0
            };
            // Le cargo part de la Métropole où l'on achète (la favorite par défaut) : les enseignes
            // sont les mêmes partout, au cours du jour de la ville (D582).
            let ville = ville
                .as_deref()
                .or(Some(etat.metropole.as_str()))
                .and_then(|v| d.ville(v))
                .unwrap_or_else(|| d.ville_proche());
            let montant = prix_achat(
                *quantite,
                prix * cours_du_jour(d, etat, &ville.id, objet, maintenant),
            );
            let taxe = if fiche.categorie == "combustible" {
                taxe_combustible(d, etat, montant)
            } else {
                0
            };
            let cout = montant + taxe + livraison;
            if etat.tx < cout {
                return Err(Refus::TxInsuffisants);
            }
            // D553 : la marchandise arrive par cargo, un Quai occupé ; on lui garde sa place.
            if etat.commandes.len() >= etat.quais(d) {
                return Err(Refus::QuaisOccupes);
            }
            // D1338 : une unité terrane se forme avec les recrues de la Caserne.
            let recrues = if crate::caserne::demande_recrues(d, objet) {
                quantite * crate::caserne::par_unite(d)
            } else {
                0.0
            };
            if crate::caserne::recrues(etat) < recrues - EPSILON {
                return Err(Refus::RecruesManquantes);
            }
            place_commande(d, etat, &[(objet.as_str(), quantite * fiche.poids_kg)])?;
            if recrues > 0.0 {
                etat.ajouter(&crate::caserne::cle(), -recrues);
            }
            etat.tx -= cout;
            let delai = if etat.tutoriel < TUTO_LIBRE {
                ville.delai_tutoriel_s
            } else {
                ville.delai_s
            };
            etat.commandes.push(Commande {
                compagnie: article.compagnie.clone(),
                objet: objet.clone(),
                quantite: *quantite,
                brut_tx: montant,
                course_tx: livraison,
                taxe_tx: taxe,
                net_tx: 0,
                decote_tx: 0,
                scripte: false,
                depart: maintenant,
                arrivee: maintenant + delai,
                achat: true,
                plein: false,
                lignes: Vec::new(),
            });
            Ok(())
        }
        Action::RejoindreLigue { ligue } => {
            let fiche = d.ligue(*ligue).ok_or(Refus::DemandeInvalide)?;
            if etat.ligue == Some(*ligue) {
                return Err(Refus::DemandeInvalide);
            }
            if etat.niveau(IdBatiment::Commandement) < d.ligues.niveau_commandement {
                return Err(Refus::LiguePasEncore);
            }
            let delai = i64::from(d.ligues.changement_jours) * 86_400;
            if etat.ligue.is_some() && maintenant < etat.ligue_depuis + delai {
                return Err(Refus::LigueTropTot);
            }
            etat.ligue = Some(*ligue);
            etat.ligue_depuis = maintenant;
            // D1146 : les bâtiments de l'ancienne ligue s'endorment, ceux de la nouvelle se réveillent.
            crate::sommeil::appliquer(d, etat);
            // Les cadeaux d'adhésion : une fois par compte et par ligue (D24).
            if !etat.cadeaux_ligue.contains(ligue) {
                etat.cadeaux_ligue.push(*ligue);
                for c in &fiche.cadeaux {
                    etat.ajouter(&c.objet, c.quantite);
                }
            }
            Ok(())
        }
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
            let ville = d
                .metropole
                .villes
                .iter()
                .find(|v| &v.acheteur == compagnie)
                .ok_or(Refus::DemandeInvalide)?;
            abonnement_permis(etat, etat.contrat_actif(compagnie, maintenant))?;
            crate::reseaux::renouvelable(
                d,
                etat,
                etat.contrats.get(compagnie.as_str()).copied().unwrap_or(0),
                maintenant,
            )?;
            if etat.tx < ville.contrat_tx {
                return Err(Refus::TxInsuffisants);
            }
            etat.tx -= ville.contrat_tx;
            // Prolonger ajoute la durée à la fin du contrat en cours.
            let fin = etat
                .contrats
                .get(compagnie)
                .copied()
                .unwrap_or(0)
                .max(maintenant);
            etat.contrats.insert(
                compagnie.clone(),
                fin + i64::from(ville.contrat_jours) * 86_400,
            );
            Ok(())
        }
        Action::ChoisirMetropole { ville } => {
            let ville = d.ville(ville).ok_or(Refus::DemandeInvalide)?;
            etat.metropole = ville.id.clone();
            Ok(())
        }
        Action::SuivreMission { mission } => {
            let mission = d.mission(mission).ok_or(Refus::DemandeInvalide)?;
            if etat.missions_faites.contains(&mission.id) {
                return Err(Refus::MissionDejaFaite);
            }
            // D1347 (Kewop, 20/12 : « j'aurais aimé être prévenu avant d'envoyer mon Fox ») : une mission pas encore
            // jouable ne se marque pas ; on l'apprenait au chargement, sur place.
            if mission.niveau > d.missions.niveau_jouable && mission.toxine.is_none() {
                return Err(Refus::MissionTropDure);
            }
            // D1588 : la dose du moment seulement, une fois la prise en main finie ; son nid ne change plus en route.
            if let Some(dose) = &mission.toxine {
                if etat.tutoriel < TUTO_LIBRE
                    || crate::toxine::du_moment(d, etat).is_none_or(|m| m.id != mission.id)
                {
                    return Err(Refus::DemandeInvalide);
                }
                // Sans dose à bord, le nid se choisit à nouveau : celui d'avant a pu grandir ou tomber.
                if !etat
                    .flottes
                    .iter()
                    .any(|f| f.mission.as_ref() == Some(&mission.id))
                {
                    etat.toxine.nid = None;
                }
                etat.toxine.nid = crate::toxine::nid(d, etat, dose, maintenant);
            }
            etat.mission = Some(mission.id.clone());
            if etat.tutoriel == TUTO_OUVRIR_ANNONCES {
                etat.tutoriel = TUTO_OUVRIR_PLANETE;
            }
            Ok(())
        }
        Action::Vendre {
            objet,
            quantite,
            compagnie,
        } => {
            let article = Materiau {
                objet: objet.clone(),
                quantite: *quantite,
            };
            vendre(
                d,
                etat,
                compagnie,
                std::slice::from_ref(&article),
                maintenant,
            )
        }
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
    for a in articles {
        let fiche = d.objet(&a.objet).ok_or(Refus::PasEnVente)?;
        let prix = d
            .metropole
            .articles
            .iter()
            .find(|x| x.objet == a.objet && x.compagnie == compagnie)
            .and_then(|x| x.achat)
            .ok_or(Refus::PasEnVente)?;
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
    place_commande(d, etat, &poids)?;
    etat.tx -= cout;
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
mod tests {
    use super::*;
    use crate::donnees::donnees;

    /// D1183 (Q-K211, Q-K276) : une ligne sauvegardée tourne en même temps que la principale ; elle ajoute ses MW et
    /// son CPU (selon ses machines), passe avant les robots de l'Excavation, s'arrête une fois sa commande faite, et
    /// ralentit si le CPU manque.
    #[test]
    fn deux_lignes_de_la_faconneuse_tournent_en_meme_temps() {
        let d = donnees();
        let mut etat = EtatBase::neuve(T0);
        etat.tutoriel = TUTO_LIBRE;
        if !etat.installes.contains(&IdBatiment::Faconneuse) {
            etat.installes.push(IdBatiment::Faconneuse);
        }
        etat.batiments
            .get_mut(&IdBatiment::Faconneuse)
            .unwrap()
            .niveau = 10;
        for m in &d.faconneuse_lignes.machine {
            etat.ajouter(&format!("machine_{}", m.id), 20.0);
        }
        etat.commandement.personnel.extend([0, 0, 0]);
        etat.foreuse.robots = vec![1; 6];
        // Une Centrale qui tourne (comme la base active des tests du temps), des bâtiments en état.
        for b in etat.batiments.values_mut() {
            b.integrite = 100.0;
        }
        etat.batiments
            .get_mut(&IdBatiment::Centrale)
            .unwrap()
            .niveau = 1;
        etat.centrale.lignes[0] = crate::etat::Ligne::simple(1, 1, 1);

        let barres = crate::faconneuse::exemple("barres_g1").unwrap();
        crate::faconneuse::sauvegarder(d, &mut etat, 0, &barres).unwrap();
        crate::faconneuse::sauvegarder(d, &mut etat, 1, &barres).unwrap();
        etat.ajouter(&cle_dans(IdBatiment::Faconneuse, "lingot_fer"), 100_000.0);
        jouer(
            &mut etat,
            &Action::ChoisirRecette {
                batiment: IdBatiment::Faconneuse,
                recette: Some("ligne:0".into()),
                quantite: None,
            },
            T0,
        )
        .unwrap();
        let avant = crate::bilan::calculer(&etat);
        // La principale ne tourne pas une seconde fois ; une ligne pas sauvegardée non plus.
        let tourner = |ligne, quantite| Action::FaireTournerLigne {
            ligne,
            marche: true,
            quantite,
        };
        assert_eq!(
            jouer(&mut etat.clone(), &tourner(0, None), T0),
            Err(Refus::DemandeInvalide)
        );
        assert_eq!(
            jouer(&mut etat.clone(), &tourner(1, Some(0)), T0),
            Err(Refus::QuantiteInvalide)
        );
        assert_eq!(
            jouer(&mut etat.clone(), &tourner(2, None), T0),
            Err(Refus::RecetteInconnue)
        );
        jouer(&mut etat, &tourner(1, Some(10)), T0).unwrap();
        let l = crate::faconneuse::ligne(&etat, "ligne:1").unwrap().clone();
        let cpu = crate::faconneuse::cpu_ligne(&d.faconneuse_lignes, &l);
        assert!(cpu >= 1);
        let b = crate::bilan::calculer(&etat);
        assert_eq!(b.lignes_paralleles.len(), 1);
        assert_eq!(b.lignes_paralleles[0].cpu, cpu);
        assert!(b.lignes_paralleles[0].machine.debit_h > 0.0);
        let mw = |b: &crate::bilan::Bilan| b.consommation_mw[&IdBatiment::Faconneuse];
        assert!((mw(&b) - mw(&avant) - l.mesures.mw).abs() < 1e-9);
        assert_eq!(b.cpu_utilise.min(b.cpu_total), b.cpu_utilise);
        assert!(b.robots_actifs + cpu >= avant.robots_actifs);
        // Sa commande faite, elle ne prend plus ni CPU ni MW.
        crate::temps::avancer(&mut etat, T0 + 24 * 3600);
        let cle = crate::faconneuse::cle_commande_ligne("ligne:1");
        assert!(etat.stock(&cle) <= 1e-9);
        let fin = crate::bilan::calculer(&etat);
        assert_eq!(fin.lignes_paralleles[0].cpu, 0);
        assert_eq!(
            fin.lignes_paralleles[0].machine.frein,
            Some(crate::bilan::Frein::CommandeFinie)
        );
        // Sans CPU libre, elle ralentit : la colonie est dans le rouge.
        let mut rouge = etat.clone();
        jouer(&mut rouge, &tourner(1, None), T0 + 24 * 3600).unwrap();
        rouge.commandement.personnel.clear();
        rouge.commandement.baies.clear();
        assert!(crate::faconneuse::part_cpu(d, &rouge) < 1.0);
        let b = crate::bilan::calculer(&rouge);
        // D1475 : les robots, eux, tournent toujours.
        assert_eq!(b.robots_actifs as usize, rouge.foreuse.robots.len());
        assert_eq!(
            b.lignes_paralleles[0].machine.frein,
            Some(crate::bilan::Frein::SansCpu)
        );
        // Choisie comme principale, elle ne tourne plus en parallèle.
        jouer(
            &mut rouge,
            &Action::ChoisirRecette {
                batiment: IdBatiment::Faconneuse,
                recette: Some("ligne:1".into()),
                quantite: None,
            },
            T0,
        )
        .unwrap();
        assert!(rouge.faconneuse_paralleles.is_empty());
    }

    const T0: i64 = 1_000_000;

    fn base() -> EtatBase {
        EtatBase::neuve(T0)
    }

    /// D973 : le châssis décide des familles de tourelles et des plaques de blindage ; la plaque la plus lourde donne
    /// l'armure, et ses points le blindage.
    #[test]
    fn le_chassis_decide_des_tourelles_et_des_plaques() {
        let d = donnees();
        let mut etat = base();
        etat.tutoriel = TUTO_LIBRE;
        let mut flotte = flottes::Flotte::vide(etat.position(d));
        flotte
            .vaisseaux
            .push(flottes::Vaisseau::d_usine(d, "buggy"));
        let n = etat.flottes.len();
        etat.flottes.push(flotte);
        let monter = |etat: &mut EtatBase, objet: &str| {
            etat.flottes[n].soute.insert(objet.into(), 1.0);
            let r = jouer(
                etat,
                &Action::MonterEquipement {
                    flotte: n,
                    position: 0,
                    objet: objet.into(),
                },
                T0,
            );
            etat.flottes[n].soute.remove(objet);
            r
        };
        monter(&mut etat, "veh_structure").unwrap();
        monter(&mut etat, "veh_combat").unwrap();
        // Le Buggy (Intercepteur) : plaques légères, tourelles Perçante et Normale.
        assert_eq!(
            monter(&mut etat, "blindage_lourde"),
            Err(Refus::ChassisIncompatible)
        );
        assert_eq!(
            monter(&mut etat, "tourelle_siege_1"),
            Err(Refus::ChassisIncompatible)
        );
        monter(&mut etat, "tourelle_percante_1").unwrap();
        let buggy = &etat.flottes[n].vaisseaux[0];
        assert_eq!(
            buggy.armure_et_plaques(d),
            (crate::armes::Armure::Legere, 0.0)
        );
        monter(&mut etat, "blindage_legere").unwrap();
        let buggy = &etat.flottes[n].vaisseaux[0];
        assert_eq!(
            buggy.armure_et_plaques(d),
            (crate::armes::Armure::Legere, 15.0)
        );
        // Un Maraudeur (armure lourde de type) qui porte une plaque moyenne devient moyen.
        let mut m = flottes::Vaisseau::d_usine(d, "maraudeur");
        m.equipements.push("veh_structure".into());
        m.ranger(d, "blindage_moyenne").unwrap();
        assert_eq!(
            m.armure_et_plaques(d),
            (crate::armes::Armure::Moyenne, 30.0)
        );
        assert!(!m.porte(d, "blindage_legere"));
    }

    /// D968 : un objet passe du stockage d'un véhicule à celui d'un autre de la même flotte, sans la soute.
    #[test]
    fn un_contenu_passe_d_un_vehicule_a_l_autre() {
        let d = donnees();
        let mut etat = base();
        etat.tutoriel = TUTO_LIBRE;
        let mut flotte = flottes::Flotte::vide(etat.position(d));
        for _ in 0..2 {
            flotte
                .vaisseaux
                .push(flottes::Vaisseau::d_usine(d, "buggy"));
        }
        let n = etat.flottes.len();
        etat.flottes.push(flotte);
        let (equipement, objet) = etat.flottes[n].vaisseaux[0]
            .contenus
            .iter()
            .find_map(|(e, c)| c.keys().next().map(|o| (e.clone(), o.clone())))
            .expect("un équipement d'usine porte quelque chose");
        let compte = |etat: &EtatBase, v: usize| {
            etat.flottes[n].vaisseaux[v]
                .contenus
                .get(&equipement)
                .and_then(|c| c.get(&objet))
                .copied()
                .unwrap_or(0.0)
        };
        // Le second véhicule a une place libre.
        etat.flottes[n].vaisseaux[1]
            .sortir(&equipement, &objet)
            .unwrap();
        let (a, b) = (compte(&etat, 0), compte(&etat, 1));
        let passer = |de: usize, vers: usize| Action::TransfererContenu {
            flotte: n,
            position: de,
            equipement: equipement.clone(),
            objet: objet.clone(),
            vers,
        };
        assert_eq!(
            jouer(&mut etat, &passer(0, 0), T0),
            Err(Refus::DemandeInvalide)
        );
        assert_eq!(
            jouer(&mut etat, &passer(0, 5), T0),
            Err(Refus::EmplacementInconnu)
        );
        jouer(&mut etat, &passer(0, 1), T0).unwrap();
        assert_eq!((compte(&etat, 0), compte(&etat, 1)), (a - 1.0, b + 1.0));
        assert!(etat.flottes[n].soute.is_empty());
        // Jusqu'à ce que le stockage d'arrivée soit plein ou celui de départ vide : rien ne se perd ni ne se crée.
        let refus = loop {
            if let Err(refus) = jouer(&mut etat, &passer(0, 1), T0) {
                break refus;
            }
        };
        assert!(
            matches!(refus, Refus::StockagePlein | Refus::ObjetAbsent),
            "{refus:?}"
        );
        assert!((compte(&etat, 0) + compte(&etat, 1) - (a + b)).abs() < 1e-9);
    }

    #[test]
    fn premiere_amelioration_puis_recharge() {
        let mut etat = base();
        let action = Action::Ameliorer {
            batiment: IdBatiment::Centrale,
        };
        jouer(&mut etat, &action, T0).expect("permise");
        assert_eq!(etat.niveau(IdBatiment::Centrale), 1);
        // D1313 : le niveau 1 à 20 % de ses 300 TX.
        assert_eq!(etat.tx, 5000 - 60);
        // Recharge vers le niveau 1 : 1 min 30 (D854).
        assert_eq!(
            jouer(&mut etat, &action, T0 + 89),
            Err(Refus::RechargeEnCours)
        );
        // Vers le niveau 2 : D1313, 50 % de 354 TX, sans lingot.
        jouer(&mut etat, &action, T0 + 90).expect("permise");
        assert_eq!(etat.niveau(IdBatiment::Centrale), 2);
        assert_eq!(etat.tx, 5000 - 60 - 177);
        // Vers le niveau 3 : un lingot de fer (D1148 : 16 kg), que la base n'a pas encore.
        let apres = T0 + 90 + 816;
        assert_eq!(
            jouer(&mut etat, &action, apres),
            Err(Refus::MateriauxInsuffisants)
        );
        etat.ajouter("lingot_fer", 1.0);
        jouer(&mut etat, &action, apres).expect("permise");
        assert_eq!(etat.niveau(IdBatiment::Centrale), 3);
        assert_eq!(etat.stock("lingot_fer"), 0.0);
    }

    /// D854 : le Chantier niveau 10 accélère de 10 % : attente ÷ 1,1.
    #[test]
    fn le_chantier_accelere_les_ameliorations() {
        let d = donnees();
        let mut etat = base();
        etat.tutoriel = TUTO_LIBRE;
        let sans = peut_ameliorer(d, &etat, IdBatiment::Centrale, T0)
            .unwrap()
            .recharge_s;
        assert_eq!(sans, 90);
        etat.batiments
            .get_mut(&IdBatiment::Chantier)
            .unwrap()
            .niveau = 10;
        let avec = peut_ameliorer(d, &etat, IdBatiment::Centrale, T0)
            .map(|c| c.recharge_s)
            .unwrap_or_else(|r| panic!("{r:?}"));
        assert_eq!(avec, (90.0_f64 / 1.1).round() as i64);
    }

    #[test]
    fn le_cpu_limite_les_ameliorations() {
        let mut etat = base();
        etat.tx = 1_000_000;
        // 2 humains = 6 CPU : six bâtiments au niveau 1, pas un de plus.
        etat.commandement.baies.clear();
        let six = [
            IdBatiment::Centrale,
            IdBatiment::Entrepot,
            IdBatiment::Foreuse,
            IdBatiment::Raffinerie,
            IdBatiment::Fonderie,
            IdBatiment::Recycleur,
        ];
        for batiment in six {
            jouer(&mut etat, &Action::Ameliorer { batiment }, T0).expect("permise");
        }
        assert_eq!(
            jouer(
                &mut etat,
                &Action::Ameliorer {
                    batiment: IdBatiment::Quai
                },
                T0
            ),
            Err(Refus::CpuInsuffisant)
        );
        // Le Commandement n'occupe pas de CPU.
        jouer(
            &mut etat,
            &Action::Ameliorer {
                batiment: IdBatiment::Commandement,
            },
            T0,
        )
        .expect("permise");
    }

    /// D578 : au niveau 3, chaque étage a deux emplacements. D911 : une ligne Gen I (1 pompe, 2 chaudières, 2 turbines),
    /// à pleine charge : 40 m³ d'eau pour 80 de chaudières, 88 t de vapeur, 44 par turbine, 86 MW nets.
    #[test]
    fn monter_une_ligne_en_etages() {
        let d = donnees();
        let delai = d.centrale.installation_s;
        let centrale = IdBatiment::Centrale;
        let mut etat = base();
        etat.batiments.get_mut(&centrale).unwrap().niveau = 3;
        ajuster_emplacements(d, &mut etat);
        assert_eq!(d.centrale.emplacements_etage(3), 2);
        for objet in ["pompe_1", "chaudiere_1", "turbine_1"] {
            etat.ajouter(objet, 1.0);
        }
        let poser = |piece, place| Action::PoserEquipement {
            ligne: 0,
            piece,
            place,
            generation: 1,
        };
        // Pas de troisième emplacement au niveau 3.
        assert_eq!(
            jouer(&mut etat, &poser(Piece::Chaudiere, 2), T0),
            Err(Refus::EmplacementInconnu)
        );
        let mut quand = T0;
        for action in [
            poser(Piece::Pompe, 0),
            poser(Piece::Chaudiere, 1),
            poser(Piece::Turbine, 1),
        ] {
            jouer(&mut etat, &action, quand).unwrap();
            quand += delai;
        }
        assert_eq!(etat.centrale.lignes[0].chaudieres, vec![Some(1), Some(1)]);
        // La pompe remplacée est rangée à l'Entrepôt (D317).
        assert_eq!(etat.stock("pompe_1"), 2.0);
        let bilan = bilan::calculer(&etat);
        assert!(
            (bilan.centrale.net_mw - 86.0).abs() < 1e-9,
            "{}",
            bilan.centrale.net_mw
        );
        // Au niveau 2, un seul emplacement par étage : les secondes pièces empêchent de redescendre.
        let retrograder = Action::Retrograder { batiment: centrale };
        assert_eq!(
            jouer(&mut etat, &retrograder, quand),
            Err(Refus::EmplacementsOccupes)
        );
        for piece in [Piece::Chaudiere, Piece::Turbine] {
            let retirer = Action::RetirerEquipement {
                ligne: 0,
                piece,
                place: 1,
            };
            jouer(&mut etat, &retirer, quand).unwrap();
            quand += delai;
        }
        assert_eq!(etat.centrale.lignes[0].turbines, vec![Some(1)]);
        jouer(&mut etat, &retrograder, quand).unwrap();
    }

    /// D916 : la nappe de surface pour commencer ; les plus profondes attendent une recherche.
    #[test]
    fn choisir_la_nappe() {
        let mut etat = base();
        assert_eq!(etat.centrale.lignes[0].nappe, 0);
        let choisir = |nappe| Action::ChoisirNappe { ligne: 0, nappe };
        assert_eq!(
            jouer(&mut etat, &choisir(1), T0),
            Err(Refus::RechercheRequise)
        );
        assert_eq!(
            jouer(&mut etat, &choisir(9), T0),
            Err(Refus::DemandeInvalide)
        );
        jouer(&mut etat, &choisir(0), T0).unwrap();
        let ailleurs = Action::ChoisirNappe { ligne: 5, nappe: 0 };
        assert_eq!(
            jouer(&mut etat, &ailleurs, T0),
            Err(Refus::EmplacementInconnu)
        );
        // D917 : après un changement, la nappe ne se change pas de nouveau avant la fin du délai.
        let delai = donnees().centrale.delai_nappe_s;
        etat.centrale.lignes[0].nappe = 1;
        jouer(&mut etat, &choisir(0), T0).unwrap();
        assert_eq!(etat.centrale.lignes[0].nappe_fin, T0 + delai);
        etat.centrale.lignes[0].nappe = 1;
        assert_eq!(
            jouer(&mut etat, &choisir(0), T0 + delai - 1),
            Err(Refus::ReglageVerrouille)
        );
        jouer(&mut etat, &choisir(0), T0 + delai).unwrap();
        // D917 : l'abonnement eau d'une ligne s'active et se désactive.
        let couper = |coupe| Action::CouperAbonnementEau { ligne: 0, coupe };
        jouer(&mut etat, &couper(true), T0).unwrap();
        assert!(etat.centrale.lignes[0].abo_eau_coupe);
        // D932 : puis 5 min de blocage avant de le réactiver.
        let apres = donnees().centrale.delai_abonnement_s;
        assert_eq!(apres, 300);
        assert_eq!(
            jouer(&mut etat, &couper(false), T0 + apres - 1),
            Err(Refus::ReglageVerrouille)
        );
        jouer(&mut etat, &couper(false), T0 + apres).unwrap();
        assert!(!etat.centrale.lignes[0].abo_eau_coupe);
    }

    /// D911 (Preda : « départ en Gen I, supprime d'origine ») : la ligne de départ est Gen I ; une pièce Gen I se
    /// pose dès le niveau 0 (la remplacée va à l'Entrepôt), une Gen II demande le niveau 8.
    #[test]
    fn la_ligne_de_depart_est_gen_1() {
        let mut etat = base();
        let ligne = &etat.centrale.lignes[0];
        assert_eq!(
            (
                ligne.pompes.clone(),
                ligne.chaudieres.clone(),
                ligne.turbines.clone()
            ),
            (vec![Some(1)], vec![Some(1)], vec![Some(1)])
        );
        let poser = |generation| Action::PoserEquipement {
            ligne: 0,
            piece: Piece::Pompe,
            place: 0,
            generation,
        };
        jouer(&mut etat, &poser(1), T0).unwrap();
        assert_eq!(etat.stock("pompe_1"), 1.0);
        etat.ajouter("pompe_2", 1.0);
        let apres = T0 + donnees().centrale.installation_s;
        assert_eq!(
            jouer(&mut etat, &poser(2), apres),
            Err(Refus::GenerationTropHaute)
        );
    }

    /// PLAN-RUST §8 : un second réglage avant 5 min est refusé.
    #[test]
    fn verrou_de_puissance() {
        let mut etat = base();
        let regler = |charge_pct| Action::ReglerPuissance {
            mode: Mode::Manuel,
            charge_pct,
        };
        jouer(&mut etat, &regler(70), T0).unwrap();
        assert_eq!(etat.centrale.charge_pct, 70);
        assert_eq!(
            jouer(&mut etat, &regler(90), T0 + 299),
            Err(Refus::ReglageVerrouille)
        );
        jouer(&mut etat, &regler(90), T0 + 300).unwrap();
        assert_eq!(
            jouer(&mut etat, &regler(151), T0 + 900),
            Err(Refus::DemandeInvalide)
        );
        assert_eq!(
            jouer(
                &mut etat,
                &Action::ReglerPuissance {
                    mode: Mode::Auto,
                    charge_pct: 100
                },
                T0 + 900
            ),
            Err(Refus::RegulateurRequis)
        );
    }

    /// D598 : une flotte qui vole saute vers Aliare avec son carburant, vend sa téidite au cours
    /// étranger en escale, puis rentre se poser à la base. Orvande est hors de portée.
    /// D630 : une flotte arrêtée à Port-Sélène vend sa soute à Sellr, au cours du jour, taxe déduite ;
    /// le carburant reste, et une flotte loin de toute Métropole ne vend rien.
    #[test]
    fn la_vitesse_suit_l_etat_la_charge_et_le_carburant() {
        let d = donnees();
        let mut etat = base();
        etat.tutoriel = TUTO_LIBRE;
        let mut flotte = Flotte::vide(etat.position(d));
        flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        etat.flottes.push(flotte);
        let n = etat.flottes.len() - 1;
        let but = d.carte.villes["port_selene"];
        // D1129 : le trajet se mesure le réservoir plein (à sec, elle ne part pas).
        let duree = |etat: &EtatBase| {
            let mut e = etat.clone();
            e.flottes[n]
                .soute
                .entry("carburant".into())
                .or_insert(1000.0);
            let t = flottes::preparer(d, &e, n, but, T0).unwrap();
            (t.arrivee - t.depart) as f64
        };
        let normale = duree(&etat);
        // À 100 % de dégâts, elle tombe au plancher.
        etat.flottes[n].vaisseaux[0].degats_pct = 100.0;
        let abimee = duree(&etat);
        let plancher = d.flottes.vitesse.plancher_pct / 100.0;
        assert!(
            (abimee * plancher - normale).abs() <= 2.0,
            "{abimee} {normale}"
        );
        etat.flottes[n].vaisseaux[0].degats_pct = 0.0;
        // D1129 : sans carburant, la flotte ne part pas ; avec, à sa vitesse, et il se brûle au départ.
        assert!(!etat.flottes[n].soute.contains_key("carburant"));
        let aller = Action::Deplacer {
            flotte: n,
            x: but[0],
            y: but[1],
        };
        assert_eq!(jouer(&mut etat.clone(), &aller, T0), Err(Refus::ASec));
        etat.flottes[n].soute.insert("carburant".into(), 1000.0);
        let pleine = duree(&etat);
        assert!((pleine - normale).abs() <= 2.0, "{pleine} {normale}");
        jouer(
            &mut etat,
            &Action::Deplacer {
                flotte: n,
                x: but[0],
                y: but[1],
            },
            T0,
        )
        .unwrap();
        let brule = 1000.0 - etat.flottes[n].soute["carburant"];
        assert!(brule > 0.0);
        // Arrêtée en route, le carburant pas encore brûlé revient dans la soute.
        let trajet = etat.flottes[n].trajet.clone().unwrap();
        let milieu = (trajet.depart + trajet.arrivee) / 2;
        jouer(&mut etat, &Action::Arreter { flotte: n }, milieu).unwrap();
        let rendu = etat.flottes[n].soute["carburant"] - (1000.0 - brule);
        assert!((rendu - brule / 2.0).abs() < brule * 0.1, "{rendu} {brule}");
        // Le réservoir vide, loin de la base : elle ne peut plus rentrer ; le remorquage la ramène.
        etat.flottes[n].soute.remove("carburant");
        assert!(flottes::preparer(d, &etat, n, etat.position(d), milieu).is_none());
        let tx = etat.tx;
        jouer(&mut etat, &Action::Remorquer { flotte: n }, milieu + 10).unwrap();
        assert_eq!(etat.tx, tx - d.flottes.regles.remorquage_tx);
        assert!(etat.flottes[n].est_a(d, etat.position(d)));
    }

    /// D1152 : répartir le chargement fait aller la flotte à la vitesse de son plus lent la plus haute possible : un
    /// véhicule abîmé porte moins, un neuf davantage. D1424 : sans lui, un seul véhicule porte tout et ralentit les autres.
    #[test]
    fn repartir_le_chargement_accelere_la_flotte() {
        let d = donnees();
        let mut etat = base();
        etat.tutoriel = TUTO_LIBRE;
        let mut flotte = Flotte::vide(etat.position(d));
        flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        let max = flotte.soute_max_kg(d);
        flotte.soute.insert("minerai_brut".into(), max * 0.5);
        etat.flottes.push(flotte);
        let n = etat.flottes.len() - 1;
        let v = |e: &EtatBase| e.flottes[n].vitesse_route_kmh(d);
        etat.flottes[n].repartir = false;
        let pareil = v(&etat);
        jouer(
            &mut etat,
            &Action::RepartirChargement {
                flotte: n,
                actif: true,
            },
            T0,
        )
        .unwrap();
        assert!(v(&etat) > pareil + 1e-6, "{} {pareil}", v(&etat));
        etat.flottes[n].vaisseaux[0].degats_pct = 60.0;
        let reparti = v(&etat);
        etat.flottes[n].repartir = false;
        let a_parts_egales = v(&etat);
        assert!(
            reparti > a_parts_egales + 1e-6,
            "{reparti} {a_parts_egales}"
        );
    }

    /// D1318, D1438 : surchargée, avec ou sans répartition, la flotte va à la même vitesse (jamais à l'arrêt).
    #[test]
    fn surchargee_et_repartie_elle_va_a_la_meme_vitesse() {
        let d = donnees();
        let mut etat = base();
        etat.tutoriel = TUTO_LIBRE;
        let mut flotte = Flotte::vide(etat.position(d));
        flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        let max = flotte.soute_max_kg(d);
        flotte.soute.insert("ferraille".into(), max * 1.45);
        flotte.soute.insert("carburant".into(), 1000.0);
        etat.flottes.push(flotte);
        let n = etat.flottes.len() - 1;
        let sans = etat.flottes[n].vitesse_route_kmh(d);
        etat.flottes[n].repartir = true;
        let avec = etat.flottes[n].vitesse_route_kmh(d);
        assert!(sans > 0.0 && (avec - sans).abs() < 1e-6, "{avec} {sans}");
        let t = flottes::preparer(d, &etat, n, d.carte.villes["port_selene"], T0).unwrap();
        assert!(t.arrivee > T0 + 60, "{}", t.arrivee - T0);
    }

    /// D1151 : seuls les véhicules terrans brûlent du carburant : une escouade de Prédaciens marche, réservoir vide ; un
    /// trajet recalculé en route compte le carburant pris pour l'ancien (un réservoir juste assez plein suffit).
    #[test]
    fn le_carburant_des_vehicules_seulement() {
        let d = donnees();
        let mut etat = base();
        etat.tutoriel = TUTO_LIBRE;
        let mut a_pied = Flotte::vide(etat.position(d));
        a_pied
            .vaisseaux
            .push(Vaisseau::d_usine(d, crate::combat::ESCOUADE));
        etat.flottes.push(a_pied);
        let n = etat.flottes.len() - 1;
        let but = d.carte.villes["port_selene"];
        assert!(flottes::preparer(d, &etat, n, but, T0).is_some());
        // Un Buggy avec juste le carburant du trajet : recalculé à mi-chemin, il repart.
        let mut flotte = Flotte::vide(etat.position(d));
        flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        etat.flottes.push(flotte);
        let b = etat.flottes.len() - 1;
        etat.flottes[b].soute.insert("carburant".into(), 1000.0);
        let t = flottes::preparer(d, &etat, b, but, T0).unwrap();
        let juste = t.carburant.as_ref().unwrap().kg;
        etat.flottes[b]
            .soute
            .insert("carburant".into(), juste + 0.01);
        let t = flottes::preparer(d, &etat, b, but, T0).unwrap();
        etat.flottes[b].partir(t.clone(), T0);
        // Au départ, le réservoir est presque vide : seul le calcul qui rend le carburant pris le voit assez plein.
        assert!(flottes::preparer(d, &etat, b, but, T0).is_none());
        assert!(flottes::preparer_en_route(d, &etat, b, but, T0).is_some());
        let milieu = (t.depart + t.arrivee) / 2;
        // Le refus d'un ordre dit « à sec » quand seul le carburant manque.
        etat.flottes[b].trajet = None;
        etat.flottes[b].soute.remove("carburant");
        assert_eq!(
            flottes::trajet_ou_refus(d, &etat, b, but, milieu).err(),
            Some(Refus::ASec)
        );
    }

    /// D976 : la Cuve de l'Entrepôt (les liquides) et le Réservoir des flottes.
    #[test]
    fn la_cuve_et_le_reservoir() {
        let d = donnees();
        let mut etat = base();
        etat.tutoriel = TUTO_LIBRE;
        let mut flotte = Flotte::vide(etat.position(d));
        flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        flotte.soute.insert("ferraille".into(), 10.0);
        flotte.soute.insert("carburant".into(), 30.0);
        etat.flottes.push(flotte);
        let n = etat.flottes.len() - 1;
        // Les liquides ne comptent pas dans la soute, mais dans le Réservoir.
        let f = &etat.flottes[n];
        assert_eq!(f.fret_kg(d), 10.0 * d.poids_kg("ferraille"));
        assert_eq!(f.liquides_kg(d), 30.0);
        assert_eq!(f.reservoir_max_kg(d), 500.0);
        // Décharger laisse le carburant au Réservoir ; le vider l'envoie à la base.
        jouer(&mut etat, &Action::Decharger { flotte: n }, T0).unwrap();
        assert_eq!(etat.flottes[n].soute.get("carburant"), Some(&30.0));
        assert!(!etat.flottes[n].soute.contains_key("ferraille"));
        // Remplir à la Cuve : jusqu'à la contenance du Réservoir.
        etat.ajouter("carburant", 1000.0);
        let avant = etat.stock("carburant");
        jouer(&mut etat, &Action::RemplirReservoir { flotte: n }, T0).unwrap();
        assert_eq!(etat.flottes[n].soute["carburant"], 500.0);
        assert_eq!(etat.stock("carburant"), avant - 470.0);
        assert_eq!(
            jouer(&mut etat, &Action::RemplirReservoir { flotte: n }, T0),
            Err(Refus::ReservoirPlein)
        );
        // La Cuve n'a qu'une ligne au départ : un deuxième liquide ne rentre pas.
        assert_eq!(etat.liquides_entrepot(d).len(), 1);
        etat.ajouter("eau", 10.0);
        assert_eq!(verifier_entrepot(d, &etat), Err(Refus::CuvePleine));
        etat.ajouter("eau", -10.0);
        // Ni plus que sa contenance.
        let niveau = etat.niveau(IdBatiment::Entrepot);
        etat.ajouter("carburant", d.production.entrepot.cuve_kg(niveau));
        assert_eq!(verifier_entrepot(d, &etat), Err(Refus::CuvePleine));
        assert_eq!(
            place_commande(d, &etat, &[("carburant", 1.0)]),
            Err(Refus::CuvePleine)
        );
    }

    #[test]
    fn la_soute_se_vend_en_metropole() {
        let d = donnees();
        let mut etat = base();
        etat.tutoriel = TUTO_LIBRE;
        let mut flotte = Flotte::vide(etat.position(d));
        flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        flotte.soute.insert("teidite".into(), 100.0);
        flotte.soute.insert("carburant".into(), 20.0);
        etat.flottes.push(flotte);
        let n = etat.flottes.len() - 1;
        let vendre = Action::VendreEscale { flotte: n };
        assert_eq!(jouer(&mut etat, &vendre, T0), Err(Refus::PasSurPlace));
        etat.flottes[n].position = d.carte.villes["port_selene"];
        let avant = etat.tx;
        let prix = d.rachat("teidite", "sellr").unwrap()
            * cours_du_jour(d, &etat, "port_selene", "teidite", T0);
        let brut = (100.0 * prix + 1e-9).floor() as i64;
        jouer(&mut etat, &vendre, T0).unwrap();
        assert_eq!(
            etat.tx - avant,
            brut - brut * d.metropole.regles.taxe_pct / 100
        );
        assert!(!etat.flottes[n].soute.contains_key("teidite"));
        assert_eq!(etat.flottes[n].soute["carburant"], 20.0);
        assert_eq!(jouer(&mut etat, &vendre, T0), Err(Refus::PasRachete));
    }

    /// D695, D299 : un instant de marée suivi d'un changement de marée dans la même saison, et un point du
    /// gué que la mer recouvre à ce changement.
    fn gue(d: &Donnees) -> (i64, i64, Point) {
        let mut basse = T0;
        while crate::saisons::saison(basse)
            != crate::saisons::saison(crate::marees::fin_maree(basse))
        {
            basse += 3_600;
        }
        let haute = crate::marees::fin_maree(basse);
        let (a, b) = (d.terrain(basse), d.terrain(haute));
        let point = (0..480 * 300)
            .map(|i| {
                [
                    f64::from(i % 480) * 10.0 + 5.0,
                    f64::from(i / 480) * 10.0 + 5.0,
                ]
            })
            .find(|&p| trajets::praticable(p, a) && !trajets::praticable(p, b))
            .expect("la mer recouvre des gués");
        (basse, haute, point)
    }

    /// D695 : la mer monte et prend la flotte au sol arrêtée sur un gué (pas F1, qui survole, D637) ; elle attend la marée suivante ou
    /// se fait remorquer jusqu'à la base.
    #[test]
    fn la_maree_prend_la_flotte_sur_un_gue() {
        let d = donnees();
        let (basse, haute, point) = gue(d);
        let mut etat = EtatBase::neuve(basse);
        etat.tutoriel = TUTO_FINI;
        let mut flotte = Flotte::vide(point);
        flotte.vaisseaux.push(Vaisseau::d_usine(d, "maraudeur"));
        etat.flottes.push(flotte);
        let n = etat.flottes.len() - 1;
        assert_eq!(
            etat.flottes[n].prise_par_la_maree(d, etat.tutoriel, &[], basse),
            None
        );
        let apres = haute + 60;
        // Libérée au premier changement de marée où sa case redevient praticable (D299).
        let liberation = etat.flottes[n]
            .prise_par_la_maree(d, etat.tutoriel, &[], apres)
            .expect("prise par la marée");
        assert!(liberation >= crate::marees::fin_maree(apres));
        assert!(trajets::praticable(point, d.terrain(liberation)));
        assert!(!trajets::praticable(point, d.terrain(liberation - 1)));
        // Pendant la prise en main, la marée ne prend personne.
        assert_eq!(
            etat.flottes[n].prise_par_la_maree(d, TUTO_LIBRE - 1, &[], apres),
            None
        );
        crate::temps::avancer_avec(d, &mut etat, apres);
        assert!(etat.journal.iter().any(|m| m.quoi
            == crate::journal::Evenement::PriseParLaMaree {
                flotte: n,
                liberation,
            }));
        let base = etat.position(d);
        let partir = Action::Deplacer {
            flotte: n,
            x: base[0],
            y: base[1],
        };
        assert_eq!(
            jouer(&mut etat, &partir, apres),
            Err(Refus::PriseParLaMaree)
        );
        // Le remorquage : payant, jusqu'à la base.
        let remorquer = Action::Remorquer { flotte: n };
        let prix = d.flottes.regles.remorquage_tx;
        etat.tx = prix - 1;
        assert_eq!(
            jouer(&mut etat, &remorquer, apres),
            Err(Refus::TxInsuffisants)
        );
        etat.tx = prix;
        jouer(&mut etat, &remorquer, apres).unwrap();
        assert_eq!(etat.tx, 0);
        assert_eq!(etat.flottes[n].position, base);
        assert_eq!(
            etat.flottes[n].prise_par_la_maree(d, etat.tutoriel, &[], apres),
            None
        );
        assert_eq!(jouer(&mut etat, &remorquer, apres), Err(Refus::PasPrise));
    }

    /// D299 : à chaque changement de marée en route, la suite du trajet se recalcule sur la nouvelle carte : la
    /// route ne passe jamais sous l'eau (sauf si la mer l'a coupée, D695), et des trajets changent de chemin.
    #[test]
    fn la_maree_recalcule_les_trajets() {
        let d = donnees();
        let (_, change, _) = gue(d);
        let depart = change - 120;
        let mut etat = EtatBase::neuve(depart);
        etat.tutoriel = TUTO_FINI;
        let base = etat.position(d);
        let mut flotte = Flotte::vide(base);
        // D1129 : à sec, une flotte ne part pas.
        flotte.soute.insert("carburant".into(), 200.0);
        flotte.vaisseaux.push(Vaisseau::d_usine(d, "maraudeur"));
        etat.flottes.push(flotte);
        let n = etat.flottes.len() - 1;
        let actifs = crate::dangers::actifs_sans(d, &etat.feux_eteints, depart);
        let obstacles = crate::dangers::obstacles(d, &actifs, false);
        let (mut recalcules, mut essais) = (0, 0);
        for e in d.carte.emplacements.iter().step_by(5) {
            let Some(t) = flottes::preparer(d, &etat, n, e.point, depart) else {
                continue;
            };
            essais += 1;
            let fin = t.fin().unwrap_or(t.arrivee);
            let mut c = crate::marees::fin_maree(depart);
            while c < fin && t.maree.is_none() {
                let terrain = d.terrain(c);
                let total = trajets::longueur(&t.points);
                let mut x = t.parcouru(c as f64);
                while x < total {
                    let p = trajets::point_a(&t.points, x);
                    // (Une ligne droite du chemin lissé peut frôler le coin d'une case : 1 u de marge.)
                    let au_sec = [
                        [0.0, 0.0],
                        [1.0, 1.0],
                        [-1.0, 1.0],
                        [1.0, -1.0],
                        [-1.0, -1.0],
                    ]
                    .iter()
                    .any(|e| trajets::praticable([p[0] + e[0], p[1] + e[1]], terrain));
                    assert!(au_sec, "lieu {} : sous l'eau en {p:?}", e.lieu);
                    x += 5.0;
                }
                c = crate::marees::fin_maree(c);
            }
            let premier =
                trajets::chercher_autour(base, e.point, &obstacles, d.terrain(depart)).unwrap();
            if t.points != premier {
                recalcules += 1;
            }
        }
        assert!(essais > 5 && recalcules > 0, "{recalcules} sur {essais}");
    }

    /// D942 : un barrage qui cède en route fait repartir les flottes au sol déjà lancées, d'où elles sont, sur la
    /// nouvelle carte et avec la même mission.
    #[test]
    fn un_barrage_qui_cede_refait_les_trajets_en_route() {
        let d = donnees();
        let depart = 2_000_000;
        let mut etat = EtatBase::neuve(depart);
        etat.tutoriel = TUTO_FINI;
        let base = etat.position(d);
        let buts: Vec<_> = d
            .carte
            .emplacements
            .iter()
            .step_by(3)
            .map(|e| e.point)
            .collect();
        for _ in &buts {
            let mut flotte = Flotte::vide(base);
            // D1129 : à sec, une flotte ne part pas.
            flotte.soute.insert("carburant".into(), 200.0);
            flotte.vaisseaux.push(Vaisseau::d_usine(d, "maraudeur"));
            etat.flottes.push(flotte);
        }
        let mut lances = Vec::new();
        for (n, but) in buts.iter().enumerate() {
            if let Some(mut t) = flottes::preparer(d, &etat, n, *but, depart) {
                t.attaque = Some(7);
                etat.flottes[n].partir(t, depart);
                lances.push(n);
            }
        }
        let avant: Vec<_> = etat.flottes.iter().map(|f| f.trajet.clone()).collect();
        let cede = depart + 600;
        etat.ruptures = (1..=trajets::barrages(d.rang_planete()))
            .map(|barrage| crate::marees::Rupture {
                barrage,
                debut: cede,
                fin: cede + 10_000_000,
            })
            .collect();
        flottes::barrages_en_route(d, &mut etat, &[]);
        let mut refaits = 0;
        for &n in &lances {
            let ancien = avant[n].as_ref().unwrap();
            let Some(t) = etat.flottes[n].trajet.as_ref() else {
                continue;
            };
            if t.points == ancien.points || ancien.fin().is_some_and(|f| f <= cede) {
                continue;
            }
            refaits += 1;
            assert_eq!((t.depart, t.attaque), (cede, Some(7)));
            let la = trajets::point_a(&ancien.points, ancien.parcouru(cede as f64));
            assert!(trajets::distance([t.points[0][0], t.points[0][1]], la) < 1.0);
        }
        assert!(refaits > 0, "{} trajets lancés", lances.len());
    }

    /// D695 : la mer change en chemin ; la flotte qui roule sur le gué y reste prise (aucun autre chemin ne la
    /// sort de l'eau), et une attaque prévue au bout n'a pas lieu.
    #[test]
    fn la_maree_coupe_la_route() {
        let d = donnees();
        let (_, haute, point) = gue(d);
        let mut trajet = flottes::Trajet {
            points: vec![
                [point[0], point[1], 0.0],
                [point[0] + 100.0, point[1], 100.0],
            ],
            depart: haute - 1,
            arrivee: haute + 99,
            barrage: None,
            attaque: Some(0),
            front: None,
            vers: Vec::new(),
            equipe: Vec::new(),
            elan: None,
            elans: Vec::new(),
            marche_u: 0.0,
            dangers: Vec::new(),
            carburant: None,
            maree: None,
        };
        crate::flottes::suivre_la_maree(d, &[], &mut trajet, |_, _, _| None);
        assert_eq!(trajet.maree, Some(haute));
        let b = trajet.barrage.expect("la route est coupée");
        assert!(b <= 1.0 + 1e-9, "prise là où elle est : {b}");
        assert_eq!(trajet.fin(), Some(haute));
        // Elle s'arrête là, prise dans l'eau : pas de combat, la route coupée au Canal Radio.
        let mut etat = EtatBase::neuve(haute - 1);
        etat.tutoriel = TUTO_FINI;
        let mut flotte = Flotte::vide(point);
        flotte.vaisseaux.push(Vaisseau::d_usine(d, "maraudeur"));
        flotte.trajet = Some(trajet);
        etat.flottes.push(flotte);
        let n = etat.flottes.len() - 1;
        crate::temps::avancer_avec(d, &mut etat, haute + 200);
        assert!(etat.flottes[n].trajet.is_none());
        assert!(etat.combats.is_empty());
        assert!(etat.journal.iter().any(|m| m.quoi
            == crate::journal::Evenement::RouteCoupee {
                flotte: n,
                prise: true
            }));
        assert!(etat.flottes[n]
            .prise_par_la_maree(d, etat.tutoriel, &[], haute + 200)
            .is_some());
        // Une route qui ne croise pas de changement de marée n'est pas coupée.
        let mut courte = flottes::Trajet {
            points: vec![
                [point[0], point[1], 0.0],
                [point[0] + 100.0, point[1], 100.0],
            ],
            depart: haute + 10,
            arrivee: haute + 110,
            barrage: None,
            attaque: None,
            front: None,
            vers: Vec::new(),
            equipe: Vec::new(),
            elan: None,
            elans: Vec::new(),
            marche_u: 0.0,
            dangers: Vec::new(),
            carburant: None,
            maree: None,
        };
        crate::flottes::suivre_la_maree(d, &[], &mut courte, |_, _, _| None);
        assert_eq!(courte.maree, None);
    }

    /// D636 : les survivants d'un appel de détresse restent à bord à la base, et la Métropole paie
    /// une prime pour chacun.
    #[test]
    fn les_survivants_se_deposent_en_metropole() {
        let d = donnees();
        let mut etat = base();
        etat.tutoriel = TUTO_LIBRE;
        let mut flotte = Flotte::vide(etat.position(d));
        flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        flotte.soute.insert("survivant".into(), 4.0);
        flotte.soute.insert("ferraille".into(), 10.0);
        etat.flottes.push(flotte);
        let n = etat.flottes.len() - 1;
        let deposer = Action::DeposerSurvivants { flotte: n };
        assert_eq!(jouer(&mut etat, &deposer, T0), Err(Refus::PasSurPlace));
        jouer(&mut etat, &Action::Decharger { flotte: n }, T0).unwrap();
        assert_eq!(etat.flottes[n].soute.get("survivant"), Some(&4.0));
        assert!(!etat.flottes[n].soute.contains_key("ferraille"));
        etat.flottes[n].position = d.carte.villes["port_selene"];
        let avant = etat.tx;
        jouer(&mut etat, &deposer, T0).unwrap();
        assert_eq!(etat.tx - avant, 4 * d.evenements.regles.prime_survivant_tx);
        assert!(etat.flottes[n].soute.is_empty());
        assert_eq!(jouer(&mut etat, &deposer, T0), Err(Refus::EmplacementVide));
        // D1178 : la Capitale les reçoit aussi.
        etat.flottes[n].soute.insert("survivant".into(), 2.0);
        etat.flottes[n].position = d.carte.capitale;
        let avant = etat.tx;
        jouer(&mut etat, &deposer, T0).unwrap();
        assert_eq!(etat.tx - avant, 2 * d.evenements.regles.prime_survivant_tx);
        // D1778 : les Résidences aussi.
        let residences: Vec<_> = crate::infrastructures::residences(d).collect();
        assert_eq!(residences.len(), 3);
        for lieu in residences {
            etat.flottes[n].soute.insert("survivant".into(), 1.0);
            etat.flottes[n].position = lieu;
            jouer(&mut etat, &deposer, T0).unwrap();
        }
    }

    /// D1775 (Preda, 25/12 : « le quai des véhicules détermine à quelle vitesse on charge / décharge ») : charger prend le temps
    /// du Quai, un départ donné entre-temps attend la fin, et un Quai amélioré va plus vite.
    #[test]
    fn le_quai_d_un_vehicule_charge_a_sa_vitesse() {
        let d = donnees();
        let mut etat = base();
        etat.tutoriel = TUTO_LIBRE;
        etat.tx = 100_000;
        let mut flotte = Flotte::vide(etat.position(d));
        flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        flotte.soute.insert("carburant".into(), 40.0);
        etat.flottes = vec![flotte];
        etat.ajouter("ferraille", 1_000.0);
        let charger = Action::ChargerSoute {
            flotte: 0,
            objet: "ferraille".into(),
            quantite: 250.0,
            position: None,
        };
        let debit = d.flottes.regles.quai_kg_s;
        let passe = (250.0 / debit).ceil() as i64;
        jouer(&mut etat, &charger, T0).unwrap();
        assert_eq!(etat.flottes[0].fin_du_quai(), T0 + passe);
        // Le suivant passe derrière.
        jouer(&mut etat, &charger, T0).unwrap();
        assert_eq!(etat.flottes[0].fin_du_quai(), T0 + 2 * passe);
        let but = [etat.position(d)[0] + 20.0, etat.position(d)[1]];
        if let Some(t) = flottes::preparer(d, &etat, 0, but, T0) {
            assert_eq!(t.depart, T0 + 2 * passe);
        }
        let apres = T0 + 2 * passe;
        let mieux = Action::AmeliorerEquipement {
            flotte: 0,
            position: 0,
            equipement: flottes::QUAI.into(),
        };
        jouer(&mut etat, &mieux, apres).unwrap();
        assert!(etat.flottes[0].vaisseaux[0].quai_kg_s(d) > debit);
        jouer(&mut etat, &Action::Decharger { flotte: 0 }, apres).unwrap();
        assert!(etat.flottes[0].fin_du_quai() < apres + 2 * passe);
        assert!(etat.flottes[0].fin_du_quai() > apres);
    }

    /// D1171 (Preda, 17/12, Q-K239 : « les vaisseaux de combat doivent pouvoir faire l'aller-retour avec une marge pour
    /// attaquer une colonie ») : le réservoir de bord d'un vaisseau de combat tient l'aller (saut et approche) et le retour
    /// du plus long saut, avec un quart de marge au moins.
    #[test]
    fn un_vaisseau_de_combat_fait_l_aller_retour_du_plus_long_saut() {
        let d = donnees();
        let s = &d.flottes.saut;
        let plus_long = s.plus_long_h();
        // Par véhicule qui vole : l'aller (saut et approche), puis le retour.
        let heures = plus_long * 2.0 + s.approche_s as f64 / 3600.0;
        let besoin = heures * s.carburant_kg_h;
        for id in [
            "maraudeur",
            "chasseur",
            "bombardier",
            "furtif",
            "porte_vaisseaux",
            "destroyer",
            "cuirasse",
            "eclaireur",
        ] {
            let fiche = d.flottes.vaisseau(id).unwrap();
            assert!(
                fiche.reservoir_kg >= 1.25 * besoin,
                "{id} : {} < 1,25 × {besoin}",
                fiche.reservoir_kg
            );
        }
    }

    #[test]
    fn le_saut_vers_aliare() {
        let d = donnees();
        let mut etat = base();
        etat.tutoriel = TUTO_LIBRE;
        let ici = etat.position(d);
        let mut flotte = Flotte::vide(ici);
        flotte.vaisseaux.push(Vaisseau::d_usine(d, "chasseur"));
        flotte.soute.insert("teidite".into(), 100.0);
        etat.flottes.push(flotte);
        let n = etat.flottes.len() - 1;
        let sauter = |ville: &str| Action::Sauter {
            flotte: n,
            ville: ville.into(),
            zone: None,
        };
        assert_eq!(
            jouer(&mut etat, &sauter("cendrelune"), T0),
            Err(Refus::CarburantInsuffisant)
        );
        assert_eq!(
            jouer(&mut etat, &sauter("salinor"), T0),
            Err(Refus::HorsDePortee)
        );
        // Une heure de saut au moins dans chaque sens (et le vol d'approche) : 39 kg ne suffisent pas.
        etat.flottes[n].soute.insert("carburant".into(), 39.0);
        assert_eq!(
            jouer(&mut etat, &sauter("cendrelune"), T0),
            Err(Refus::CarburantInsuffisant)
        );
        etat.flottes[n].soute.insert("carburant".into(), 450.0);
        jouer(&mut etat, &sauter("cendrelune"), T0).unwrap();
        // 100 kg de téidite, pas de canon : 20 + 10 × 0,1 = 21 % de risque (D599), si les Superviseurs la
        // repèrent pendant l'approche (D844). Ici, on passe.
        let saut = etat.flottes[n].saut.clone().unwrap();
        let atterrissage = flottes::point_d_arrivee(d, "cendrelune", T0, n).unwrap();
        let repere = approche_reperee(
            d,
            "cendrelune",
            atterrissage,
            (saut.arrivee, T0 + n as i64),
            1.0,
        );
        assert_eq!(saut.alerte, repere);
        assert!(!saut.retour);
        assert_eq!(saut.zone, None);
        // D852 : elle se pose au hasard sur la terre ferme d'Aliare, toujours au même point pour ce départ ; un
        // autre départ, ailleurs.
        let aliare = crate::donnees::donnees_de("aliare");
        assert!(trajets::praticable(atterrissage, aliare.terrain(T0)));
        assert_eq!(
            flottes::point_d_arrivee(d, "cendrelune", T0, n),
            Some(atterrissage)
        );
        let points: Vec<_> = (0..20)
            .filter_map(|k| flottes::point_d_arrivee(d, "cendrelune", T0 + k * 3600, n))
            .collect();
        assert!(points
            .iter()
            .all(|&p| trajets::praticable(p, aliare.terrain(T0))));
        assert!(points
            .iter()
            .any(|&p| trajets::distance(p, atterrissage) > 1000.0));
        let risque = if repere { 21.0 } else { 0.0 };
        assert!(
            (saut.risque_pct - risque).abs() < 1e-9,
            "{}",
            saut.risque_pct
        );
        // D844, D326 : chaque point d'arrivée a sa route ; selon les graines, une partie des approches passe.
        let passees = (0..100)
            .filter(|&g| {
                let p = flottes::point_d_arrivee(d, "cendrelune", g * 3600, 0).unwrap();
                !approche_reperee(d, "cendrelune", p, (saut.arrivee, g), 1.0)
            })
            .count();
        assert!(
            (1..100).contains(&passees),
            "{passees} approches passées sur 100"
        );
        // D1174 (Q-K84) : tout en Furtif, les Superviseurs la repèrent aussi, mais très rarement.
        let facteur = d.flottes.saut.furtif_reperage_pct / 100.0;
        assert!(facteur > 0.0 && facteur <= 0.1);
        let furtives = (0..100)
            .filter(|&g| {
                let p = flottes::point_d_arrivee(d, "cendrelune", g * 3600, 0).unwrap();
                !approche_reperee(d, "cendrelune", p, (saut.arrivee, g), facteur)
            })
            .count();
        assert!(
            furtives > passees && furtives >= 90,
            "{furtives} / {passees}"
        );
        etat.flottes[n].saut.as_mut().unwrap().risque_pct = 0.0;
        let duree = saut.arrivee - T0 - d.flottes.saut.charge_s - d.flottes.saut.approche_s;
        assert!((3600..=3 * 3600).contains(&duree), "{duree}");
        // D1152 : le saut et le vol d'approche.
        let brule = (d.flottes.saut.carburant_kg_h * (duree + d.flottes.saut.approche_s) as f64
            / 3600.0)
            .ceil();
        assert_eq!(etat.flottes[n].soute["carburant"], 450.0 - brule);
        // En plein saut : ni vente, ni déplacement, ni déchargement à la base.
        let vendre = Action::VendreEscale { flotte: n };
        assert_eq!(jouer(&mut etat, &vendre, T0 + 60), Err(Refus::PasSurPlace));
        let aller = Action::Deplacer {
            flotte: n,
            x: ici[0] + 50.0,
            y: ici[1],
        };
        assert_eq!(jouer(&mut etat, &aller, T0 + 60), Err(Refus::FlotteEnRoute));
        // En escale : 100 kg à 7,5 TX, le cours baissant à mesure que le stock monte (D287) :
        // 7,5 × 10 t × ln(10,1 / 10) = 746 TX, moins 20 % de taxe ; le carburant reste à bord.
        let tx = etat.tx;
        jouer(&mut etat, &vendre, saut.arrivee).unwrap();
        assert_eq!(etat.tx, tx + 746 - 149);
        assert_eq!(etat.ventes_exotiques.len(), 1);
        assert!(!etat.flottes[n].soute.contains_key("teidite"));
        assert!(etat.flottes[n].soute.contains_key("carburant"));
        assert_eq!(
            jouer(&mut etat, &vendre, saut.arrivee),
            Err(Refus::PasRachete)
        );
        // D600 : en escale, on charge du carburant au cours de la ville.
        let carburant = etat.flottes[n].soute["carburant"];
        let tx = etat.tx;
        let plein = Action::AcheterSurPlace {
            flotte: n,
            objet: "carburant".into(),
            quantite: 10.0,
        };
        jouer(&mut etat, &plein, saut.arrivee).unwrap();
        assert_eq!(etat.flottes[n].soute["carburant"], carburant + 10.0);
        assert!(etat.tx < tx);
        let vue = crate::vue::construire(&etat, saut.arrivee);
        assert!(vue.cours.iter().any(|c| c.ville == "cendrelune"));
        // Le retour : la flotte se pose à la base.
        jouer(&mut etat, &Action::RentrerSaut { flotte: n }, saut.arrivee).unwrap();
        let retour = etat.flottes[n].saut.clone().unwrap();
        assert!(retour.retour);
        temps::avancer(&mut etat, retour.arrivee);
        assert!(etat.flottes[n].saut.is_none());
        assert!(etat.flottes[n].est_a(d, ici));
        // Tout en Furtif : l'alerte seulement si les Superviseurs la repèrent, très rarement (D1174) ; un Buggy seul ne
        // saute pas.
        let mut furtif = Flotte::vide(ici);
        furtif.vaisseaux.push(Vaisseau::d_usine(d, "furtif"));
        furtif.soute.insert("teidite".into(), 10.0);
        furtif.soute.insert("carburant".into(), 800.0);
        etat.flottes[n] = furtif;
        jouer(&mut etat, &sauter("givremont"), retour.arrivee).unwrap();
        let saut = etat.flottes[n].saut.clone().unwrap();
        let p = flottes::point_d_arrivee(d, "givremont", retour.arrivee, n).unwrap();
        let vue_furtif = approche_reperee(
            d,
            "givremont",
            p,
            (saut.arrivee, retour.arrivee + n as i64),
            etat.flottes[n].facteur_reperage(d),
        );
        assert_eq!(saut.alerte, vue_furtif);
        assert_eq!(saut.risque_pct > 0.0, vue_furtif);
        let mut buggy = Flotte::vide(ici);
        buggy.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        buggy.soute.insert("carburant".into(), 200.0);
        etat.flottes[n] = buggy;
        assert_eq!(
            jouer(&mut etat, &sauter("cendrelune"), retour.arrivee),
            Err(Refus::NeVolePas)
        );
    }

    /// D599 : à l'approche, les bots interceptent la flotte qui donne l'alerte : soute perdue,
    /// retour forcé à la base. Le tirage ne change pas d'une lecture à l'autre.
    #[test]
    fn l_interception_a_l_approche() {
        let d = donnees();
        let mut etat = base();
        etat.tutoriel = TUTO_LIBRE;
        let ici = etat.position(d);
        let mut flotte = Flotte::vide(ici);
        flotte.vaisseaux.push(Vaisseau::d_usine(d, "chasseur"));
        flotte.soute.insert("teidite".into(), 3000.0);
        flotte.soute.insert("carburant".into(), 1000.0);
        // 3 t : 20 + 30 = 50 % ; 7 t : plafond de 80 %.
        assert!((flotte.risque_interception(d, "aliare") - 50.0).abs() < 1e-9);
        flotte.soute.insert("teidite".into(), 7000.0);
        assert!((flotte.risque_interception(d, "aliare") - 80.0).abs() < 1e-9);
        // Sur sa propre planète, pas d'alerte.
        assert_eq!(flotte.risque_interception(d, "teide"), 0.0);
        flotte.soute.insert("teidite".into(), 1000.0);
        etat.flottes.push(flotte);
        let n = etat.flottes.len() - 1;
        let sauter = Action::Sauter {
            flotte: n,
            ville: "ferrocq".into(),
            zone: None,
        };
        jouer(&mut etat, &sauter, T0).unwrap();
        let saut = etat.flottes[n].saut.clone().unwrap();
        assert_eq!(
            flottes::tirage(saut.depart, &saut.ville, n),
            flottes::tirage(saut.depart, &saut.ville, n)
        );
        etat.flottes[n].saut.as_mut().unwrap().risque_pct = 100.0;
        temps::avancer(&mut etat, saut.arrivee);
        let f = &etat.flottes[n];
        let retour = f.saut.clone().unwrap();
        assert!(retour.retour && f.soute.is_empty());
        let perte = &f.interception.as_ref().unwrap().perte;
        assert_eq!(perte["teidite"], 1000.0);
        assert_eq!(
            jouer(&mut etat, &Action::VendreEscale { flotte: n }, saut.arrivee),
            Err(Refus::PasSurPlace)
        );
        temps::avancer(&mut etat, retour.arrivee);
        assert!(etat.flottes[n].saut.is_none() && etat.flottes[n].est_a(d, ici));
        assert!(etat.flottes[n].interception.is_some());
    }

    /// D603, D604 : attaquer une ruche, puis réparer les véhicules à la base.
    #[test]
    fn attaquer_une_ruche_puis_reparer() {
        let d = donnees();
        let mut etat = base();
        etat.tutoriel = TUTO_LIBRE;
        etat.tx = 10_000;
        let ruche = d.carte.ruches[0];
        let mut flotte = Flotte::vide(ruche);
        flotte.soute.insert("munitions_magique".into(), 1_000.0);
        for _ in 0..3 {
            let mut v = Vaisseau::d_usine(d, "buggy");
            v.equipements.push("veh_combat".into());
            v.contenus.insert(
                "veh_combat".into(),
                [(crate::armes::VIEUX_STOCK.to_string(), 2.0)].into(),
            );
            flotte.vaisseaux.push(v);
        }
        etat.flottes.push(flotte);
        let n = etat.flottes.len() - 1;
        let attaquer = |ruche| Action::Attaquer { flotte: n, ruche };
        // Pas à la bonne ruche.
        assert_eq!(jouer(&mut etat, &attaquer(1), T0), Err(Refus::PasSurPlace));
        // D1125 : une couvée demande plusieurs flottes ; trois Buggys seuls ne l'abattent pas.
        let mut seul = etat.clone();
        jouer(&mut seul, &attaquer(0), T0).unwrap();
        assert!(!seul.combats.last().unwrap().ruche_detruite);
        assert_eq!(seul.faits_armes.unwrap().victoires, 0);
        // Déjà presque abattue par d'autres colons (sa santé est partagée, D682), ils l'achèvent.
        etat.couvees.insert(
            0,
            crate::combat::Couvee {
                nee_le: T0,
                sante: 0.01,
                point: None,
                essaim: None,
                gestion: None,
                garde: None,
                tourelles: None,
                detruite: false,
            },
        );
        jouer(&mut etat, &attaquer(0), T0).unwrap();
        let combat = etat.combats.last().unwrap().clone();
        // D1436 : une ruche abattue est une victoire au dossier.
        assert_eq!(etat.faits_armes.unwrap().victoires, 1);
        assert!(
            combat.ruche_detruite,
            "3 véhicules armés achèvent une ruche entamée"
        );
        assert_eq!(etat.ruches_detruites.get(&0), Some(&T0));
        assert_eq!(
            jouer(&mut etat, &attaquer(0), T0 + 60),
            Err(Refus::RucheDetruite)
        );
        let degats: f64 = etat.flottes[n].vaisseaux.iter().map(|v| v.degats_pct).sum();
        assert!(degats > 0.0);
        // Réparer : seulement à la base, 3 TX par point.
        let reparer = Action::ReparerVehicules { flotte: n };
        assert_eq!(jouer(&mut etat, &reparer, T0), Err(Refus::PasSurPlace));
        etat.flottes[n].position = etat.position(d);
        let avant = etat.tx;
        jouer(&mut etat, &reparer, T0).unwrap();
        assert_eq!(avant - etat.tx, (degats * 3.0 - 1e-9).ceil() as i64);
        assert!(etat.flottes[n]
            .vaisseaux
            .iter()
            .all(|v| v.degats_pct == 0.0));
        assert_eq!(jouer(&mut etat, &reparer, T0), Err(Refus::RienAReparer));
        // Une flotte sans arme ne se bat pas.
        etat.flottes.push(Flotte::vide(d.carte.ruches[1]));
        let m = etat.flottes.len() - 1;
        etat.flottes[m]
            .vaisseaux
            .push(Vaisseau::d_usine(d, "buggy"));
        assert_eq!(
            jouer(
                &mut etat,
                &Action::Attaquer {
                    flotte: m,
                    ruche: 1
                },
                T0
            ),
            Err(Refus::SansArme)
        );
    }

    /// D861, D862 : une flotte part ravitailler un bastion elle-même, livre en arrivant (dans la limite du dépôt) ;
    /// une autre passe par le Superviseur le plus proche, paie l'acheminement, et le convoi emporte sa soute.
    #[test]
    fn aller_ravitailler_un_bastion() {
        use crate::front::Voie;
        let d = donnees();
        let mut etat = base();
        etat.tutoriel = TUTO_LIBRE;
        let ici = etat.position(d);
        let mut proches: Vec<usize> = (0..d.carte.bastions.len()).collect();
        proches.sort_by(|&a, &b| {
            crate::trajets::distance(d.carte.bastions[a].point, ici)
                .total_cmp(&crate::trajets::distance(d.carte.bastions[b].point, ici))
        });
        for _ in 0..2 {
            let mut flotte = Flotte::vide(ici);
            flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
            flotte.soute.insert("munitions".into(), 2000.0);
            flotte.soute.insert("carburant".into(), 300.0);
            etat.flottes.push(flotte);
        }
        let n = etat.flottes.len() - 2;
        let vide = Flotte::vide(ici);
        etat.flottes.push(vide);
        assert_eq!(
            jouer(
                &mut etat,
                &Action::AllerRavitailler {
                    flotte: n + 2,
                    bastion: proches[0],
                    voie: Voie::Moi
                },
                T0
            ),
            Err(Refus::EmplacementVide)
        );
        let moi = Action::AllerRavitailler {
            flotte: n,
            bastion: proches[0],
            voie: Voie::Moi,
        };
        jouer(&mut etat, &moi, T0).unwrap();
        let arrivee = etat.flottes[n].trajet.as_ref().unwrap().arrivee;
        etat.arriver(d, arrivee + 30);
        let l = etat
            .livraisons_bastions
            .last()
            .expect("livré à l'arrivée")
            .clone();
        // Le dépôt part à 60 % : il reste 1600 kg de place en munitions, 800 en carburant.
        assert_eq!(
            (l.bastion, l.voie, l.arrivee),
            (proches[0], Voie::Moi, arrivee)
        );
        // D976 : la flotte a brûlé un peu du carburant de sa soute en route ; D1436 : elle garde celui de son retour.
        assert_eq!(l.munitions_kg, 1600.0);
        assert!(
            l.carburant_kg > 259.0 && l.carburant_kg < 260.0,
            "{}",
            l.carburant_kg
        );
        // La moitié de la valeur : 1600 × 0,6 / 2 + 259,4 × 0,3 / 2.
        assert_eq!((l.prime_tx, l.civisme, l.acheminement_tx), (518, 11, 0));
        assert_eq!(etat.flottes[n].soute.get("munitions"), Some(&400.0));
        assert_eq!(
            etat.flottes[n].soute.get("carburant").copied(),
            Some(d.front.reserve_retour_kg)
        );
        // Sur place, le dépôt est plein en munitions et il ne reste que le carburant du retour.
        assert_eq!(
            jouer(
                &mut etat,
                &Action::RavitaillerBastion {
                    flotte: n,
                    bastion: proches[0]
                },
                arrivee + 60
            ),
            Err(Refus::DepotPlein)
        );
        // Par le Superviseur : le lot va de Superviseur en Superviseur (D864) ; D1173 : la Capitale paie l'acheminement.
        let confort = Action::AllerRavitailler {
            flotte: n + 1,
            bastion: proches[1],
            voie: Voie::Superviseur,
        };
        jouer(&mut etat, &confort, T0).unwrap();
        let arrivee = etat.flottes[n + 1].trajet.as_ref().unwrap().arrivee;
        let tx = etat.tx;
        etat.arriver(d, arrivee + 30);
        let l = etat.livraisons_bastions.last().unwrap().clone();
        assert_eq!((l.bastion, l.voie), (proches[1], Voie::Superviseur));
        assert!(l.arrivee > arrivee);
        assert!(l.superviseur.is_some());
        assert_eq!((l.prime_tx, l.civisme), (518, 11));
        assert!(l.acheminement_tx > 0);
        assert_eq!(etat.tx, tx);
        assert_eq!(
            crate::front::part_capitale(&d.front, l.acheminement_tx),
            l.acheminement_tx
        );
    }

    /// D1127 : une flotte armée à la Capitale infestée se bat contre la horde en soutien sur elle ; ailleurs, refusé.
    #[test]
    fn desinfecter_une_structure() {
        let d = donnees();
        let mut etat = base();
        etat.tutoriel = TUTO_LIBRE;
        let lieu = crate::superviseurs::structures(d)
            .into_iter()
            .find(|(id, _)| id == crate::superviseurs::CAPITALE)
            .unwrap()
            .1;
        let mut flotte = Flotte::vide(lieu);
        for _ in 0..6 {
            let mut v = Vaisseau::d_usine(d, "buggy");
            v.contenus
                .get_mut("veh_poste")
                .unwrap()
                .insert("androide_1".into(), 1.0);
            v.contenus
                .get_mut("veh_generateur")
                .unwrap()
                .insert("cellule_energie".into(), 3.0);
            v.equipements.push("veh_combat".into());
            v.contenus.insert(
                "veh_combat".into(),
                [(crate::armes::objet("percante", 2), 2.0)].into(),
            );
            flotte.vaisseaux.push(v);
        }
        etat.flottes.push(flotte);
        let n = etat.flottes.len() - 1;
        let id = crate::superviseurs::CAPITALE;
        // Pas sur place : refusé.
        let mut ailleurs = etat.clone();
        ailleurs.flottes[n].position = d.carte.bastions[0].point;
        assert_eq!(
            crate::superviseurs::desinfecter(d, &mut ailleurs, n, id, T0, 100.0),
            Err(Refus::PasSurPlace)
        );
        // Sur place : un vrai combat ; la flotte en garde les dégâts, et le journal le dit.
        let (enleve, gagne) =
            crate::superviseurs::desinfecter(d, &mut etat, n, id, T0, 100.0).unwrap();
        assert!(etat.flottes[n].vaisseaux.iter().any(|v| v.degats_pct > 0.0));
        // D1181 : elle enlève une part de l'infection ; tout, si elle gagne.
        assert!(enleve > 0.0 && enleve <= 100.0, "{enleve}");
        assert_eq!(gagne, (enleve - 100.0).abs() < 1e-9);
        assert!(etat.journal.iter().any(|m| matches!(
            &m.quoi,
            crate::journal::Evenement::Desinfection { structure, manque, .. }
                if structure == id && *manque == !gagne
        )));
    }

    /// D862 : un bastion infecté se nettoie avec une flotte armée assez forte ; un bastion sain, non. D1113 : un vrai
    /// combat contre l'infection ; perdu, la flotte garde ses dégâts et le journal le dit.
    #[test]
    fn nettoyer_un_bastion_infecte() {
        let d = donnees();
        let mut etat = base();
        etat.tutoriel = TUTO_LIBRE;
        let lieu = d.carte.bastions[0].point;
        let mut flotte = Flotte::vide(lieu);
        for _ in 0..3 {
            let mut v = Vaisseau::d_usine(d, "buggy");
            v.contenus
                .get_mut("veh_poste")
                .unwrap()
                .insert("androide_1".into(), 1.0);
            v.contenus
                .get_mut("veh_generateur")
                .unwrap()
                .insert("cellule_energie".into(), 3.0);
            v.equipements.push("veh_combat".into());
            v.contenus.insert(
                "veh_combat".into(),
                [(crate::armes::objet("percante", 2), 2.0)].into(),
            );
            flotte.vaisseaux.push(v);
        }
        etat.flottes.push(flotte);
        let n = etat.flottes.len() - 1;
        let nettoyer = Action::NettoyerBastion {
            flotte: n,
            bastion: 0,
        };
        assert_eq!(jouer(&mut etat, &nettoyer, T0), Err(Refus::BastionSain));
        let mut tombe = crate::front::EtatBastion::neuf(&d.front, T0);
        crate::front::subir(&mut tombe, 200.0, T0);
        etat.bastions.insert(0, tombe);
        // Trois Buggys armés ne font pas le poids contre l'infection : le combat est perdu, leurs dégâts gardés.
        let mut seul = etat.clone();
        jouer(&mut seul, &nettoyer, T0 + 10).unwrap();
        assert!(!seul.livraisons_bastions.iter().any(|l| l.nettoyage));
        assert!(seul.flottes[n].vaisseaux.iter().any(|v| v.degats_pct > 0.0));
        assert!(seul.journal.iter().any(|m| matches!(
            m.quoi,
            crate::journal::Evenement::Nettoyage { manque: true, .. }
        )));
        // Six la nettoient.
        let renfort = etat.flottes[n].vaisseaux.clone();
        etat.flottes[n].vaisseaux.extend(renfort);
        jouer(&mut etat, &nettoyer, T0 + 10).unwrap();
        let l = etat.livraisons_bastions.last().unwrap();
        assert!(l.nettoyage);
        assert_eq!(l.civisme, d.front.nettoyage_civisme);
        assert!(etat.flottes[n].vaisseaux.iter().any(|v| v.degats_pct > 0.0));
        // Nettoyé : il n'y a plus rien à nettoyer, il attend ses plaques.
        assert_eq!(
            jouer(&mut etat, &nettoyer, T0 + 20),
            Err(Refus::BastionSain)
        );
    }

    /// D606 : envoyer une flotte attaquer une ruche ; le combat a lieu à l'arrivée.
    #[test]
    fn aller_attaquer_une_ruche() {
        let d = donnees();
        let mut etat = base();
        etat.tutoriel = TUTO_LIBRE;
        let mut flotte = Flotte::vide(etat.position(d));
        // D1129 : à sec, une flotte ne part pas.
        flotte.soute.insert("carburant".into(), 200.0);
        for _ in 0..3 {
            let mut v = Vaisseau::d_usine(d, "buggy");
            // Un androïde de plus au poste de bord : de quoi piloter les tourelles.
            v.contenus
                .get_mut("veh_poste")
                .unwrap()
                .insert("androide_1".into(), 1.0);
            // Et une cellule d'énergie de plus pour les alimenter.
            v.contenus
                .get_mut("veh_generateur")
                .unwrap()
                .insert("cellule_energie".into(), 3.0);
            v.equipements.push("veh_combat".into());
            v.contenus.insert(
                "veh_combat".into(),
                [(crate::armes::VIEUX_STOCK.to_string(), 2.0)].into(),
            );
            flotte.vaisseaux.push(v);
        }
        etat.flottes.push(flotte);
        let n = etat.flottes.len() - 1;
        let aller = Action::AllerAttaquer {
            flotte: n,
            ruche: 0,
        };
        jouer(&mut etat, &aller, T0).unwrap();
        let arrivee = etat.flottes[n].trajet.as_ref().unwrap().arrivee;
        assert_eq!(etat.flottes[n].trajet.as_ref().unwrap().attaque, Some(0));
        // En route : pas encore de combat.
        etat.arriver(d, arrivee - 1);
        assert!(etat.combats.is_empty());
        etat.arriver(d, arrivee + 30);
        let combat = etat
            .combats
            .last()
            .expect("le combat a eu lieu à l'arrivée");
        assert_eq!(
            (combat.instant, combat.ruche, combat.flotte),
            (arrivee, 0, n)
        );
        // Le Canal Radio le raconte, à l'heure du combat (D610) ; les badges gagnés viennent après (D1748).
        let badge = |m: &&crate::journal::Message| {
            !matches!(m.quoi, crate::journal::Evenement::HautFait { .. })
        };
        let raconte = etat.journal.iter().rev().find(badge).unwrap();
        assert_eq!(raconte.instant, arrivee);
        assert!(matches!(
            raconte.quoi,
            crate::journal::Evenement::Combat { ruche: 0, .. }
        ));
        assert!(etat.flottes[n].trajet.is_none());
        // Ruche détruite : on ne peut plus y aller l'attaquer avant qu'elle repousse.
        if combat.ruche_detruite {
            assert_eq!(
                jouer(&mut etat, &aller, arrivee + 60),
                Err(Refus::RucheDetruite)
            );
        }
    }

    /// D601 : acheter l'aliarium en escale, le rapporter, peut-être repéré par les Superviseurs.
    #[test]
    fn la_contrebande_au_retour() {
        let d = donnees();
        let mut etat = base();
        etat.tutoriel = TUTO_LIBRE;
        etat.tx = 10_000;
        let ici = etat.position(d);
        // Elle part de Port-Sélène : sur Teide, pas de téidite à acheter.
        let mut flotte = Flotte::vide(d.carte.villes["port_selene"]);
        flotte.vaisseaux.push(Vaisseau::d_usine(d, "chasseur"));
        flotte.soute.insert("carburant".into(), 1000.0);
        etat.flottes.push(flotte);
        let n = etat.flottes.len() - 1;
        let acheter = |objet: &str| Action::AcheterSurPlace {
            flotte: n,
            objet: objet.into(),
            quantite: 40.0,
        };
        // Sur Teide, pas d'exotique à acheter : seulement en escale, chez sa planète.
        assert_eq!(
            jouer(&mut etat, &acheter("teidite"), T0),
            Err(Refus::PasEnVente)
        );
        let sauter = Action::Sauter {
            flotte: n,
            ville: "ferrocq".into(),
            zone: None,
        };
        jouer(&mut etat, &sauter, T0).unwrap();
        let aller = etat.flottes[n].saut.clone().unwrap();
        temps::avancer(&mut etat, aller.arrivee);
        let avant = etat.tx;
        jouer(&mut etat, &acheter("aliarium"), aller.arrivee).unwrap();
        assert_eq!(avant - etat.tx, 100);
        assert_eq!(
            jouer(&mut etat, &acheter("celeanium"), aller.arrivee),
            Err(Refus::PasEnVente)
        );
        jouer(&mut etat, &Action::RentrerSaut { flotte: n }, aller.arrivee).unwrap();
        let retour = etat.flottes[n].saut.clone().unwrap();
        temps::avancer(&mut etat, retour.arrivee);
        let f = &etat.flottes[n];
        assert!(f.saut.is_none() && f.est_a(d, ici));
        assert_eq!(f.soute["aliarium"], 40.0);
        // Sur Teide, le Sellr la rachète au prix d'ailleurs (D287) ; pas sa propre téidite.
        assert_eq!(d.rachat_etranger("sellr", "aliarium"), Some(7.5));
        assert_eq!(d.rachat_etranger("orebay", "teidite"), None);
        // D1128, D1788 : CoyoTech, qui vend les pompes et les chaudières, ne les reprend pas.
        assert_eq!(d.rachat("pompe_1", "coyotech"), None);
        assert_eq!(d.rachat("chaudiere_1", "coyotech"), None);
        // Vendu sans cours du jour, au stock de la Métropole (D287) : 7,5 × 10 t × ln(10,04 / 10) = 299 TX bruts.
        etat.ajouter("aliarium", 40.0);
        let vente = Action::Vendre {
            compagnie: "sellr".into(),
            objet: "aliarium".into(),
            quantite: 40.0,
        };
        let avant = etat.ventes_tx;
        jouer(&mut etat, &vente, retour.arrivee).unwrap();
        assert_eq!(etat.commandes.last().unwrap().brut_tx, 299);
        // D801 : le volume des ventes, pour le classement des Traders.
        assert!((etat.ventes_tx - avant - 299.0).abs() < 1e-9);
    }

    /// D540, D1530 : pas de surcadence pendant la prise en main ; elle s'ouvre avec le jeu libre.
    #[test]
    fn pas_de_surcadence_pendant_la_prise_en_main() {
        let mut etat = base();
        let regler = |charge_pct| Action::ReglerPuissance {
            mode: Mode::Manuel,
            charge_pct,
        };
        etat.tutoriel = TUTO_REGLER_CHARGE;
        assert_eq!(
            jouer(&mut etat, &regler(105), T0),
            Err(Refus::DemandeInvalide)
        );
        etat.tutoriel = TUTO_LIBRE;
        jouer(&mut etat, &regler(105), T0).unwrap();
    }

    #[test]
    fn regulateur_et_mode_auto() {
        let mut etat = base();
        etat.ajouter("regulateur", 1.0);
        jouer(
            &mut etat,
            &Action::PoserOutil {
                emplacement: 0,
                outil: Outil::Regulateur,
            },
            T0,
        )
        .unwrap();
        jouer(
            &mut etat,
            &Action::ReglerPuissance {
                mode: Mode::Auto,
                charge_pct: 100,
            },
            T0,
        )
        .unwrap();
        assert_eq!(etat.centrale.mode, Mode::Auto);
        // Retirer le Régulateur ramène en MANUEL, à la charge du moment (D911 : la ligne Gen I couvre la base
        // neuve à mi-charge).
        jouer(&mut etat, &Action::RetirerOutil { emplacement: 0 }, T0 + 10).unwrap();
        assert_eq!(etat.centrale.mode, Mode::Manuel);
        assert!(etat.centrale.charge_pct < 100);
        assert_eq!(etat.stock("regulateur"), 1.0);
    }

    #[test]
    fn combustible_entre_entrepot_et_centrale() {
        let mut etat = base();
        // Stock déjà plein : on peut dépasser jusqu'à 130 %, pas plus.
        let cap = crate::donnees::donnees()
            .centrale
            .capacite_stock_kg(etat.niveau(IdBatiment::Centrale));
        etat.centrale.stock.insert(Combustible::Charbon, cap);
        etat.ajouter("charbon", 0.5 * cap);
        jouer(
            &mut etat,
            &Action::AjouterCombustible {
                combustible: Combustible::Charbon,
                kg: 0.5 * cap,
            },
            T0,
        )
        .unwrap();
        assert!((etat.centrale.stock_de(Combustible::Charbon) - 1.3 * cap).abs() < 1e-6);
        assert!((etat.stock("charbon") - 0.2 * cap).abs() < 1e-6);
        assert_eq!(
            jouer(
                &mut etat,
                &Action::AjouterCombustible {
                    combustible: Combustible::Charbon,
                    kg: 1.0
                },
                T0
            ),
            Err(Refus::StockPlein)
        );
        jouer(
            &mut etat,
            &Action::RetirerCombustible {
                combustible: Combustible::Charbon,
            },
            T0,
        )
        .unwrap();
        assert!((etat.stock("charbon") - 1.5 * cap).abs() < 1e-6);
    }

    /// D1307 : le carburant acheté arrive à la Cuve, pas à la Centrale.
    #[test]
    fn le_carburant_commande_arrive_a_la_cuve() {
        let d = &prix_de_base();
        let mut etat = base();
        etat.tx = 100_000;
        etat.centrale.stock.clear();
        let achat = Action::Acheter {
            objet: "carburant".into(),
            quantite: 100.0,
            ville: None,
        };
        jouer_avec(d, &mut etat, &achat, T0).unwrap();
        let arrivee = etat.commandes[0].arrivee;
        temps::avancer(&mut etat, arrivee + 1);
        assert!(etat.commandes.is_empty());
        assert!(
            (etat.stock("carburant") - 100.0).abs() < 1e-6,
            "{:?}",
            etat.entrepot
        );
        assert_eq!(etat.centrale.stock_de(Combustible::Carburant), 0.0);
    }

    #[test]
    fn acheter_et_vendre() {
        let d = &prix_de_base();
        let jouer = |etat: &mut EtatBase, action: &Action, t: i64| jouer_avec(d, etat, action, t);
        let mut etat = base();
        jouer(
            &mut etat,
            &Action::Acheter {
                objet: "robx_1".into(),
                quantite: 2.0,
                ville: None,
            },
            T0,
        )
        .unwrap();
        assert_eq!(etat.tx, 5000 - 800);
        // D553 : l'achat arrive par cargo, depuis la Métropole favorite ; il occupe un Quai.
        assert_eq!(etat.stock("robx_1"), 0.0);
        assert!(etat.commandes[0].achat);
        assert_eq!(etat.commandes[0].compagnie, "coop_miniere");
        assert_eq!(etat.commandes[0].arrivee - T0, 90);
        let encore = Action::Acheter {
            objet: "robx_1".into(),
            quantite: 1.0,
            ville: None,
        };
        assert_eq!(jouer(&mut etat, &encore, T0 + 10), Err(Refus::QuaisOccupes));
        temps::avancer(&mut etat, T0 + 90);
        assert_eq!(etat.stock("robx_1"), 2.0);
        assert!(etat.commandes.is_empty());
        etat.ajouter("minerai_charge", 50.0);
        assert_eq!(
            jouer(
                &mut etat,
                &Action::Acheter {
                    objet: "robx_1".into(),
                    quantite: 1.5,
                    ville: None,
                },
                T0
            ),
            Err(Refus::QuantiteInvalide)
        );
        assert_eq!(
            jouer(
                &mut etat,
                &Action::Acheter {
                    objet: "ferrite".into(),
                    quantite: 10.0,
                    ville: None,
                },
                T0
            ),
            Err(Refus::PasEnVente)
        );
        // Une heure plus tard, la Raffinerie en a sorti 20 kg de téidite (40 %, D282), rachetés 1,5 TX le kg (D286).
        // On vide d'abord son stockage vers l'Entrepôt (D572).
        jouer(
            &mut etat,
            &Action::Vider {
                batiment: IdBatiment::Raffinerie,
                partie: None,
            },
            T0 + 3600,
        )
        .unwrap();
        jouer(
            &mut etat,
            &Action::Vendre {
                objet: "teidite".into(),
                compagnie: "sellr".into(),
                quantite: 20.0,
            },
            T0 + 3600,
        )
        .unwrap();
        // Le cargo de Sellr est en route : 30 TX bruts, 6 de taxe (20 %), 20 de course : 4 nets.
        assert_eq!(etat.tx, 5000 - 800);
        assert_eq!(etat.commandes.len(), 1);
        assert_eq!(etat.commandes[0].brut_tx, 30);
        assert_eq!(etat.commandes[0].taxe_tx, 6);
        assert_eq!(etat.commandes[0].net_tx, 4);
        assert_eq!(
            jouer(
                &mut etat,
                &Action::Vendre {
                    objet: "teidite".into(),
                    compagnie: "sellr".into(),
                    quantite: 1.0
                },
                T0 + 3600
            ),
            Err(Refus::ObjetAbsent)
        );
        // Chaque Métropole a son cours, sa course et son trajet (D539).
        let vendre = |compagnie: &str| Action::Vendre {
            objet: "minerai_brut".into(),
            compagnie: compagnie.into(),
            quantite: 1000.0,
        };
        for (compagnie, brut, course, trajet) in [
            ("sellr", 500, 20, 90),
            ("orebay", 520, 25, 300),
            ("cashcaillou", 550, 30, 480),
        ] {
            let mut essai = base();
            essai.ajouter("minerai_brut", 1000.0);
            jouer(&mut essai, &vendre(compagnie), T0).unwrap();
            let c = &essai.commandes[0];
            assert_eq!((c.brut_tx, c.course_tx), (brut, course));
            assert_eq!(c.arrivee - c.depart, trajet);
        }
        assert_eq!(
            jouer(&mut etat, &vendre("total"), T0 + 3600),
            Err(Refus::PasRachete)
        );
        // Et une seule s'ouvre d'un clic.
        let favorite = |ville: &str| Action::ChoisirMetropole {
            ville: ville.into(),
        };
        jouer(&mut etat, &favorite("hautbourg"), T0 + 3600).unwrap();
        assert_eq!(etat.metropole, "hautbourg");
        assert_eq!(
            jouer(&mut etat, &favorite("paris"), T0 + 3600),
            Err(Refus::DemandeInvalide)
        );
    }

    /// D553 : un combustible acheté arrive par cargo, avec sa livraison. D1435 : il va à l'Entrepôt, jamais droit dans
    /// la Centrale, même si elle a de la place.
    #[test]
    fn un_combustible_achete_arrive_a_l_entrepot() {
        let d = &prix_de_base();
        let jouer = |etat: &mut EtatBase, action: &Action, t: i64| jouer_avec(d, etat, action, t);
        let mut etat = base();
        // D1311 : la Centrale a 800 kg de place.
        etat.centrale.stock.insert(
            Combustible::Charbon,
            d.centrale.capacite_stock_kg(0) - 800.0,
        );
        let acheter = |quantite| Action::Acheter {
            objet: "charbon".into(),
            quantite,
            ville: None,
        };
        jouer(&mut etat, &acheter(1000.0), T0).unwrap();
        // 100 TX de charbon, 15 de livraison.
        assert_eq!(etat.tx, 5000 - 115);
        assert_eq!(
            (etat.commandes[0].brut_tx, etat.commandes[0].course_tx),
            (100, 15)
        );
        assert_eq!(etat.stock("charbon"), 0.0);
        let avant = etat.centrale.stock_total_kg();
        temps::avancer(&mut etat, T0 + 90);
        assert!(etat.centrale.stock_total_kg() <= avant);
        assert_eq!(etat.stock("charbon"), 1000.0);
        // Acheté à Val-Nadir : le cargo en vient, il met 8 minutes.
        let mut loin = base();
        let achat = Action::Acheter {
            objet: "charbon".into(),
            quantite: 100.0,
            ville: Some("val_nadir".into()),
        };
        jouer(&mut loin, &achat, T0).unwrap();
        assert_eq!(loin.commandes[0].arrivee - T0, 480);
        // La place des achats en route est gardée à l'Entrepôt.
        let mut plein = base();
        let limite = d.production.entrepot.capacite_kg(0) * 1.3;
        plein.ajouter("minerai_brut", limite - plein.poids_entrepot_kg(d) - 500.0);
        plein.batiments.get_mut(&IdBatiment::Quai).unwrap().niveau = 1;
        jouer(&mut plein, &acheter(400.0), T0).unwrap();
        assert_eq!(
            jouer(&mut plein, &acheter(400.0), T0),
            Err(Refus::EntrepotPlein)
        );
    }

    /// D554 : un contrat avec un acheteur supprime la course de ses cargos pendant 7 jours ;
    /// le prolonger ajoute 7 jours à la fin.
    #[test]
    fn un_contrat_supprime_la_course() {
        let d = &prix_de_base();
        let jouer = |etat: &mut EtatBase, action: &Action, t: i64| jouer_avec(d, etat, action, t);
        let mut etat = base();
        etat.ajouter("minerai_brut", 3000.0);
        let vendre = |quantite| Action::Vendre {
            objet: "minerai_brut".into(),
            compagnie: "sellr".into(),
            quantite,
        };
        let contrat = |compagnie: &str| Action::SouscrireContrat {
            compagnie: compagnie.into(),
        };
        assert_eq!(
            jouer(&mut etat, &contrat("agency"), T0),
            Err(Refus::DemandeInvalide)
        );
        // D1435 : les contrats s'ouvrent au grade Major ; celui qui court se renouvelle sans.
        assert_eq!(
            jouer(&mut etat, &contrat("sellr"), T0),
            Err(Refus::GradeRequis)
        );
        let recrue = etat.batiments.clone();
        for b in etat.batiments.values_mut() {
            b.niveau = b.niveau.max(6);
        }
        assert_eq!(crate::vue::grade(&etat), crate::vue::Grade::Major);
        jouer(&mut etat, &contrat("sellr"), T0).unwrap();
        etat.batiments = recrue;
        assert_eq!(etat.tx, 5000 - 150);
        assert!(etat.contrat_actif("sellr", T0));
        jouer(&mut etat, &vendre(1000.0), T0).unwrap();
        assert_eq!(etat.commandes[0].course_tx, 0);
        assert_eq!(etat.commandes[0].net_tx, 400);
        // D1191 : il ne se prolonge qu'à l'approche de sa fin.
        assert_eq!(
            jouer(&mut etat, &contrat("sellr"), T0 + 100),
            Err(Refus::RenouvellementTropTot)
        );
        jouer(&mut etat, &contrat("sellr"), T0 + 6 * 86_400).unwrap();
        assert_eq!(etat.contrats["sellr"], T0 + 14 * 86_400);
        // À la fin du contrat, la course revient.
        let apres = T0 + 14 * 86_400;
        jouer(&mut etat, &vendre(1000.0), apres).unwrap();
        assert_eq!(etat.commandes.last().unwrap().course_tx, 20);
        let mut pauvre = base();
        pauvre.tx = 100;
        for b in pauvre.batiments.values_mut() {
            b.niveau = b.niveau.max(6);
        }
        assert_eq!(
            jouer(&mut pauvre, &contrat("cashcaillou"), T0),
            Err(Refus::TxInsuffisants)
        );
    }

    /// D584 : on adhère à une ligue en jeu libre ; les cadeaux une fois par compte et par ligue ; on
    /// ne change qu'une fois tous les 7 jours. Un Trader paie moins de course, un Worker fabrique plus vite.
    #[test]
    fn les_ligues() {
        let d = donnees();
        let rejoindre = |ligue| Action::RejoindreLigue { ligue };
        let mut etat = base();
        // D614 : pas avant la moitié du jeu.
        assert_eq!(
            jouer(&mut etat, &rejoindre(Ligue::Trader), T0),
            Err(Refus::LiguePasEncore)
        );
        let mi_jeu = |e: &mut EtatBase| {
            e.batiments
                .get_mut(&IdBatiment::Commandement)
                .unwrap()
                .niveau = d.ligues.niveau_commandement
        };
        mi_jeu(&mut etat);
        let cargos = etat.stock("cargo");
        jouer(&mut etat, &rejoindre(Ligue::Trader), T0).unwrap();
        assert_eq!(etat.ligue, Some(Ligue::Trader));
        assert_eq!(etat.stock("cargo"), cargos + 1.0);
        assert_eq!(
            jouer(&mut etat, &rejoindre(Ligue::Trader), T0),
            Err(Refus::DemandeInvalide)
        );
        assert_eq!(
            jouer(&mut etat, &rejoindre(Ligue::Worker), T0 + 86_400),
            Err(Refus::LigueTropTot)
        );
        // Un Trader : la course de Sellr (20 TX) baisse de 15 %.
        etat.ajouter("minerai_brut", 1000.0);
        let vendre = Action::Vendre {
            objet: "minerai_brut".into(),
            compagnie: "sellr".into(),
            quantite: 1000.0,
        };
        jouer(&mut etat, &vendre, T0).unwrap();
        assert_eq!(etat.commandes[0].course_tx, 17);
        // Sept jours plus tard : Worker, deux ROBX v2, et des machines plus rapides.
        let robots = etat.stock("robx_2");
        let avant = bilan::calculer_avec(d, &etat).machines[&IdBatiment::Fonderie].capacite_h;
        let semaine = T0 + 7 * 86_400;
        jouer(&mut etat, &rejoindre(Ligue::Worker), semaine).unwrap();
        assert_eq!(etat.stock("robx_2"), robots + 2.0);
        let apres = bilan::calculer_avec(d, &etat).machines[&IdBatiment::Fonderie].capacite_h;
        assert!(
            avant > 0.0 && (apres / avant - 1.1).abs() < 1e-9,
            "{avant} {apres}"
        );
        // Revenir chez les Traders : pas un second Cargo.
        let cargos = etat.stock("cargo");
        jouer(&mut etat, &rejoindre(Ligue::Trader), semaine + 7 * 86_400).unwrap();
        assert_eq!(etat.stock("cargo"), cargos);
        // Pas de ligue pendant la prise en main.
        let mut debut = base();
        debut.tutoriel = TUTO_VENDRE_MINERAI;
        assert!(jouer(&mut debut, &rejoindre(Ligue::Raider), T0).is_err());
        assert_eq!(debut.ligue, None);
        // D593, D1815 : un Raider et un Support reçoivent chacun un Chasseur, un Logistic un Ravitailleur, une seule fois.
        let mut raider = base();
        mi_jeu(&mut raider);
        let chasseurs = raider.stock("chasseur");
        jouer(&mut raider, &rejoindre(Ligue::Raider), T0).unwrap();
        assert_eq!(raider.stock("chasseur"), chasseurs + 1.0);
        jouer(&mut raider, &rejoindre(Ligue::Support), semaine).unwrap();
        assert_eq!(raider.stock("chasseur"), chasseurs + 2.0);
        let ravitailleurs = raider.stock("ravitailleur");
        jouer(
            &mut raider,
            &rejoindre(Ligue::Logistic),
            semaine + 7 * 86_400,
        )
        .unwrap();
        assert_eq!(raider.stock("ravitailleur"), ravitailleurs + 1.0);
        jouer(
            &mut raider,
            &rejoindre(Ligue::Raider),
            semaine + 14 * 86_400,
        )
        .unwrap();
        assert_eq!(raider.stock("chasseur"), chasseurs + 2.0);
    }

    /// Les données du jeu sans cours du jour ni taxe sur les combustibles : les prix de base (D582).
    fn prix_de_base() -> Donnees {
        let mut d = donnees().clone();
        d.metropole.cours.amplitude_pct = 0.0;
        d.metropole.regles.taxe_combustible_pct = 0;
        d
    }

    /// D582 : chaque Métropole a son cours du jour pour les combustibles et les matières premières ;
    /// il glisse doucement, reste dans l'amplitude, et vaut 1 pendant la prise en main. Les
    /// combustibles achetés aux enseignes paient la taxe de l'Imperium, livrés ou non.
    #[test]
    fn le_cours_du_jour_et_la_taxe_carburant() {
        let d = donnees();
        let amplitude = d.metropole.cours.amplitude_pct / 100.0;
        let mut ecarts = 0;
        for ville in &d.metropole.villes {
            for heure in 0..200 {
                let t = T0 + heure * 3600;
                let c = d.cours(&ville.id, "carburant", t);
                assert!((c - 1.0).abs() <= amplitude + 1e-9, "{c}");
                // Pas de saut : une minute plus tard, presque le même cours.
                assert!((d.cours(&ville.id, "carburant", t + 60) - c).abs() <= 0.002);
                if (c - d.cours("port_selene", "carburant", t)).abs() > 0.01 {
                    ecarts += 1;
                }
            }
        }
        // Les villes n'ont pas le même cours : de quoi acheter ici et revendre là.
        assert!(ecarts > 100, "{ecarts}");
        assert_ne!(
            d.cours("port_selene", "charbon", T0),
            d.cours("port_selene", "charbon", T0 + 86_400)
        );
        // Ce qui n'est pas une matière première garde son prix.
        assert_eq!(d.cours("port_selene", "pompe_1", T0), 1.0);

        // Du charbon acheté livré à Hautbourg : cours de la ville, taxe, livraison.
        let mut etat = base();
        let regles = &d.metropole.regles;
        jouer(
            &mut etat,
            &Action::Acheter {
                objet: "charbon".into(),
                quantite: 1000.0,
                ville: Some("hautbourg".into()),
            },
            T0,
        )
        .unwrap();
        let montant = prix_achat(1000.0, 0.1 * d.cours("hautbourg", "charbon", T0));
        let taxe = montant * regles.taxe_combustible_pct / 100;
        assert!(taxe > 0);
        let c = &etat.commandes[0];
        assert_eq!(
            (c.brut_tx, c.taxe_tx, c.course_tx),
            (montant, taxe, regles.livraison_tx)
        );
        assert_eq!(etat.tx, 5000 - montant - taxe - regles.livraison_tx);
        // Le minerai vendu à Sellr : au cours de Port-Sélène.
        let mut vente = base();
        vente.ajouter("minerai_brut", 1000.0);
        jouer(
            &mut vente,
            &Action::Vendre {
                objet: "minerai_brut".into(),
                compagnie: "sellr".into(),
                quantite: 1000.0,
            },
            T0,
        )
        .unwrap();
        let attendu = (1000.0 * (0.5 * d.cours("port_selene", "minerai_brut", T0)) + 1e-9).floor();
        assert_eq!(vente.commandes[0].brut_tx, attendu as i64);
        // La vue donne les cours de chaque ville, et rien pendant la prise en main.
        let vue = crate::vue::construire(&etat, T0);
        assert!(vue
            .cours
            .iter()
            .any(|c| c.ville == "val_nadir" && c.objet == "carburant"));
        let mut debut = base();
        debut.tutoriel = TUTO_VENDRE_MINERAI;
        assert_eq!(
            cours_du_jour(d, &debut, "port_selene", "carburant", T0),
            1.0
        );
        assert_eq!(taxe_combustible(d, &debut, 100), 0);
        assert!(crate::vue::construire(&debut, T0).cours.is_empty());
    }

    fn articles(liste: &[(&str, f64)]) -> Vec<Materiau> {
        liste
            .iter()
            .map(|&(objet, quantite)| Materiau {
                objet: objet.into(),
                quantite,
            })
            .collect()
    }

    /// D571 : un lot part en un seul cargo ; une course, la taxe sur le total, un seul arrondi.
    #[test]
    fn un_lot_de_vente_en_un_cargo() {
        let d = &prix_de_base();
        let jouer = |etat: &mut EtatBase, action: &Action, t: i64| jouer_avec(d, etat, action, t);
        let mut etat = base();
        etat.ajouter("ferrite", 60.0);
        etat.ajouter("cuprite", 38.0);
        etat.ajouter("teidite", 15.0);
        let lot = |liste: &[(&str, f64)]| Action::VendreLot {
            compagnie: "sellr".into(),
            articles: articles(liste),
        };
        // Un objet que Sellr ne rachète pas : rien ne part.
        assert_eq!(
            jouer(&mut etat, &lot(&[("ferrite", 60.0), ("charbon", 1.0)]), T0),
            Err(Refus::PasRachete)
        );
        assert_eq!(etat.stock("ferrite"), 60.0);
        // Deux fois le même objet, ou un lot vide : demande invalide.
        for liste in [&[("ferrite", 10.0), ("ferrite", 10.0)][..], &[][..]] {
            assert_eq!(
                jouer(&mut etat, &lot(liste), T0),
                Err(Refus::DemandeInvalide)
            );
        }
        let tout = [("ferrite", 60.0), ("cuprite", 38.0), ("teidite", 15.0)];
        jouer(&mut etat, &lot(&tout), T0).unwrap();
        assert_eq!(etat.commandes.len(), 1);
        let c = &etat.commandes[0];
        // 60 + 60,8 + 22,5 (téidite à 1,5, D286) = 143,3 → 143 TX ; taxe 20 % → 28 ; une course → 20.
        assert_eq!(
            (c.brut_tx, c.taxe_tx, c.course_tx, c.net_tx),
            (143, 28, 20, 95)
        );
        assert_eq!(c.articles().len(), 3);
        assert_eq!(
            etat.stock("ferrite") + etat.stock("cuprite") + etat.stock("teidite"),
            0.0
        );
        let arrivee = c.arrivee;
        temps::avancer_avec(d, &mut etat, arrivee);
        assert_eq!(etat.tx, 5000 + 95);
        assert!(etat.commandes.is_empty());
        // Pendant la prise en main, pas de lot.
        let mut debut = base();
        debut.tutoriel = TUTO_VENDRE_MINERAI;
        debut.ajouter("minerai_brut", 10.0);
        assert_eq!(
            jouer(&mut debut, &lot(&[("minerai_brut", 10.0)]), T0),
            Err(Refus::DemandeInvalide)
        );
    }

    /// D574 : le panier d'une enseigne, payé à la commande, arrive en un seul cargo ; la livraison
    /// d'un combustible est comptée une fois.
    #[test]
    fn un_panier_en_un_cargo() {
        let d = &prix_de_base();
        let jouer = |etat: &mut EtatBase, action: &Action, t: i64| jouer_avec(d, etat, action, t);
        let mut etat = base();
        let panier = |compagnie: &str, liste: &[(&str, f64)]| Action::CommanderPanier {
            compagnie: compagnie.into(),
            articles: articles(liste),
            ville: None,
        };
        // Le charbon ne se vend pas chez CoyoTech.
        assert_eq!(
            jouer(
                &mut etat,
                &panier("coyotech", &[("pompe_1", 1.0), ("charbon", 100.0)]),
                T0
            ),
            Err(Refus::PasEnVente)
        );
        let ligne = [("pompe_1", 1.0), ("chaudiere_1", 1.0), ("turbine_1", 1.0)];
        let avant: Vec<f64> = ligne.iter().map(|(objet, _)| etat.stock(objet)).collect();
        // D1788 : les équipements de la Centrale sont chez CoyoTech, plus chez Agency.
        assert_eq!(
            jouer(&mut etat, &panier("agency", &ligne), T0),
            Err(Refus::PasEnVente)
        );
        jouer(&mut etat, &panier("coyotech", &ligne), T0).unwrap();
        assert_eq!(etat.tx, 5000 - 1100);
        assert_eq!(etat.commandes.len(), 1);
        let arrivee = etat.commandes[0].arrivee;
        temps::avancer_avec(d, &mut etat, arrivee);
        for ((objet, _), avant) in ligne.iter().zip(avant) {
            assert_eq!(etat.stock(objet), avant + 1.0, "{objet}");
        }
        // LePlein : charbon et carburant, une seule livraison.
        let livraison = d.metropole.regles.livraison_tx;
        let avant = etat.tx;
        jouer(
            &mut etat,
            &panier("total", &[("charbon", 200.0), ("carburant", 100.0)]),
            T0 + 1000,
        )
        .unwrap();
        assert_eq!(avant - etat.tx, 20 + 30 + livraison);
        assert_eq!(etat.commandes[0].course_tx, livraison);
        // Plus de Quai libre : refusé, et rien n'est payé.
        let avant = etat.tx;
        assert_eq!(
            jouer(
                &mut etat,
                &panier("coyotech", &[("pompe_1", 1.0)]),
                T0 + 1000
            ),
            Err(Refus::QuaisOccupes)
        );
        assert_eq!(etat.tx, avant);
    }

    #[test]
    fn robots_et_places() {
        let mut etat = base();
        etat.ajouter("robx_1", 10.0);
        // D1557 : une place, déjà prise. Un lot qui ne tient pas en entier ne pose rien.
        let poser = Action::PoserRobot { generation: 1 };
        let deux = Action::Lot {
            actions: vec![poser.clone(); 2],
        };
        assert_eq!(jouer(&mut etat, &poser, T0), Err(Refus::PlusDePlace));
        jouer(&mut etat, &Action::RetirerRobot { position: 0 }, T0).unwrap();
        assert_eq!(jouer(&mut etat, &deux, T0), Err(Refus::PlusDePlace));
        assert!(etat.foreuse.robots.is_empty());
        jouer(&mut etat, &poser, T0).unwrap();
        assert_eq!(etat.foreuse.robots.len(), 1);
        assert_eq!(etat.stock("robx_1"), 10.0);
        // Une place de plus tous les dix niveaux.
        let foreuse = &donnees().production.foreuse;
        assert_eq!(
            [0, 1, 9, 10, 25, 100].map(|n| foreuse.places_robots(n)),
            [1, 1, 1, 2, 3, 11]
        );
    }

    /// D1558 : la ligne 1 du Chantier est en maintenance ou en fabrication ; ce qui l'occupait rentre à l'Entrepôt.
    #[test]
    fn la_ligne_1_du_chantier_choisit_sa_tache() {
        let mut etat = base();
        etat.tutoriel = TUTO_FINI;
        etat.ajouter("robx_1", 5.0);
        etat.ajouter("presse", 1.0);
        let id = IdBatiment::Chantier;
        let affecter = Action::AffecterMaintenance { generation: None };
        for _ in 0..3 {
            jouer(&mut etat, &affecter, T0).unwrap();
        }
        assert_eq!(jouer(&mut etat, &affecter, T0), Err(Refus::PlusDePlace));
        // L'équipe répare d'elle-même, sans ordre : 60 points par heure, et 20 pour la base seule.
        etat.degats_pct = 80.0;
        temps::avancer(&mut etat, T0 + 1800);
        assert!((etat.degats_pct - 40.0).abs() < 1e-6, "{}", etat.degats_pct);
        let t = T0 + 1800;
        let presse = Action::PoserModule {
            batiment: id,
            objet: "presse".into(),
        };
        assert_eq!(jouer(&mut etat, &presse, t), Err(Refus::PlusDePlace));
        let tache = |tache| Action::ChoisirTacheChantier { tache };
        jouer(&mut etat, &tache(TacheChantier::Fabrication), t).unwrap();
        assert!(etat.commandement.maintenance.is_empty());
        assert_eq!(etat.stock("robx_1"), 5.0);
        assert_eq!(jouer(&mut etat, &affecter, t), Err(Refus::DemandeInvalide));
        jouer(&mut etat, &presse, t).unwrap();
        jouer(&mut etat, &tache(TacheChantier::Maintenance), t).unwrap();
        assert!(!etat.module_pose(id, "presse"));
        assert_eq!(etat.stock("presse"), 1.0);
        // Au niveau 5, une deuxième ligne garde l'équipement.
        etat.batiments.get_mut(&id).unwrap().niveau = 5;
        jouer(&mut etat, &presse, t).unwrap();
        jouer(&mut etat, &tache(TacheChantier::Fabrication), t).unwrap();
        jouer(&mut etat, &tache(TacheChantier::Maintenance), t).unwrap();
        assert!(etat.module_pose(id, "presse"));
    }

    /// D1475 : à quai, un véhicule se range au Spatioport ou laisse sa place à un autre ; ce qui ne tient plus à bord va à
    /// l'Entrepôt. Les véhicules en flotte ne prennent plus de place au hangar.
    #[test]
    fn varier_sa_flotte_au_spatioport() {
        let d = donnees();
        let mut etat = base();
        etat.tutoriel = TUTO_FINI;
        etat.entrepot.clear();
        etat.flottes = vec![Flotte::vide(etat.position(d))];
        etat.flottes[0]
            .vaisseaux
            .push(Vaisseau::d_usine(d, "buggy"));
        etat.flottes[0].soute = [("carburant".to_string(), 50.0), ("plaque".into(), 3.0)].into();
        etat.hangar = vec![Vaisseau::d_usine(d, "cargo"), Vaisseau::d_usine(d, "buggy")];
        let echanger = |hangar| Action::EchangerVaisseau {
            flotte: 0,
            position: 0,
            hangar,
        };
        assert_eq!(
            jouer(&mut etat, &echanger(2), T0),
            Err(Refus::EmplacementVide)
        );
        let rendre = Action::RendreVaisseau {
            flotte: 0,
            position: 0,
        };
        // Deux places, deux véhicules rangés : on échange, on ne range pas de plus.
        assert_eq!(jouer(&mut etat, &rendre, T0), Err(Refus::PlusDePlace));
        jouer(&mut etat, &echanger(0), T0).unwrap();
        assert_eq!(etat.flottes[0].vaisseaux[0].modele, "cargo");
        assert_eq!(etat.hangar[0].modele, "buggy");
        assert!(etat.hangar[0].soute.is_empty());
        etat.hangar.pop();
        jouer(&mut etat, &rendre, T0).unwrap();
        assert!(etat.flottes[0].vaisseaux.is_empty() && etat.flottes[0].soute.is_empty());
        assert_eq!((etat.stock("carburant"), etat.stock("plaque")), (50.0, 3.0));
        // En route, rien ne s'échange.
        etat.flottes[0].vaisseaux.push(etat.hangar[0].clone());
        etat.flottes[0].position = [1.0, 1.0];
        assert_eq!(jouer(&mut etat, &echanger(0), T0), Err(Refus::PasSurPlace));
    }

    /// D1475 : une place du Commandement reçoit un opérateur ou une baie de calcul, qui donne du CPU.
    #[test]
    fn une_baie_prend_une_place_du_commandement() {
        let mut etat = base();
        etat.commandement.personnel.clear();
        etat.commandement.baies.clear();
        let avant = bilan::cpu_total(donnees(), &etat);
        etat.ajouter("baie_1", 5.0);
        let poser = Action::PoserBaie { generation: 1 };
        for _ in 0..3 {
            jouer(&mut etat, &poser, T0).unwrap();
        }
        assert_eq!(bilan::cpu_total(donnees(), &etat), avant + 9);
        assert_eq!(jouer(&mut etat, &poser, T0), Err(Refus::PlusDePlace));
        etat.ajouter("androide_1", 1.0);
        let androide = Action::PoserAndroide { generation: 1 };
        assert_eq!(jouer(&mut etat, &androide, T0), Err(Refus::PlusDePlace));
        jouer(&mut etat, &Action::RetirerBaie { position: 0 }, T0).unwrap();
        jouer(&mut etat, &androide, T0).unwrap();
    }

    /// D536, D537 : un vaisseau est actif au Spatioport (2 places, +1 tous les 10 niveaux), inactif à l'Entrepôt.
    #[test]
    fn le_hangar_du_spatioport() {
        let d = donnees();
        let activer = |objet: &str| Action::ActiverVaisseau {
            objet: objet.into(),
        };
        let mut etat = base();
        etat.ajouter("buggy", 3.0);
        jouer(&mut etat, &activer("buggy"), T0).unwrap();
        jouer(&mut etat, &activer("buggy"), T0).unwrap();
        let carcasse = Vaisseau::carcasse("buggy");
        assert_eq!(etat.hangar, vec![carcasse.clone(), carcasse]);
        assert_eq!(etat.stock("buggy"), 1.0);
        // Plein : le troisième reste à l'Entrepôt. Et seul un vaisseau entre au hangar.
        assert_eq!(
            jouer(&mut etat, &activer("buggy"), T0),
            Err(Refus::PlusDePlace)
        );
        assert_eq!(
            jouer(&mut etat, &activer("charbon"), T0),
            Err(Refus::DemandeInvalide)
        );
        // Désactiver : retour à l'Entrepôt, si son poids y tient.
        let desactiver = Action::DesactiverVaisseau { position: 0 };
        jouer(&mut etat, &desactiver, T0).unwrap();
        assert_eq!((etat.hangar.len(), etat.stock("buggy")), (1, 2.0));
        let mut plein = etat.clone();
        plein.ajouter("minerai_brut", 1e6);
        assert_eq!(
            jouer(&mut plein, &desactiver, T0),
            Err(Refus::EntrepotPlein)
        );
        jouer(&mut etat, &activer("buggy"), T0).unwrap();

        let niveau = |etat: &mut EtatBase, n| {
            etat.batiments
                .get_mut(&IdBatiment::Spatioport)
                .unwrap()
                .niveau = n;
        };
        niveau(&mut etat, 9);
        assert_eq!(places_hangar(d, &etat), 2);
        assert_eq!(d.production.spatioport.flottes(9), 2);
        niveau(&mut etat, 10);
        assert_eq!(places_hangar(d, &etat), 3);
        assert_eq!(d.production.spatioport.flottes(10), 3);
        jouer(&mut etat, &activer("buggy"), T0).unwrap();
        // Trois vaisseaux : impossible de redescendre au niveau 9.
        let retrograder = Action::Retrograder {
            batiment: IdBatiment::Spatioport,
        };
        assert_eq!(
            jouer(&mut etat, &retrograder, T0),
            Err(Refus::EmplacementsOccupes)
        );
    }

    /// D537 : après un changement d'équipement, la ligne attend avant le suivant ; pas les autres lignes.
    #[test]
    fn delai_d_installation() {
        let delai = donnees().centrale.installation_s;
        let mut etat = base();
        etat.batiments
            .get_mut(&IdBatiment::Centrale)
            .unwrap()
            .niveau = 5;
        ajuster_emplacements(donnees(), &mut etat);
        etat.ajouter("pompe_1", 2.0);
        let poser = |ligne| Action::PoserEquipement {
            ligne,
            piece: Piece::Pompe,
            place: 0,
            generation: 1,
        };
        jouer(&mut etat, &poser(0), T0).unwrap();
        let retirer = Action::RetirerEquipement {
            ligne: 0,
            piece: Piece::Turbine,
            place: 0,
        };
        assert_eq!(
            jouer(&mut etat, &retirer, T0 + delai - 1),
            Err(Refus::InstallationEnCours)
        );
        jouer(&mut etat, &poser(1), T0).unwrap();
        jouer(&mut etat, &retirer, T0 + delai).unwrap();
    }

    /// D537 : une ligne peut avoir son propre ordre de combustibles, ou suivre les réglages généraux.
    #[test]
    fn combustibles_par_ligne() {
        let mut etat = base();
        let regler = |ordre| Action::CombustiblesLigne { ligne: 0, ordre };
        let mut ordre = Combustible::TOUS.to_vec();
        ordre.reverse();
        jouer(&mut etat, &regler(Some(ordre.clone())), T0).unwrap();
        assert_eq!(etat.centrale.lignes[0].priorites, Some(ordre));
        assert_eq!(
            jouer(&mut etat, &regler(Some(vec![Combustible::Charbon])), T0),
            Err(Refus::DemandeInvalide)
        );
        jouer(&mut etat, &regler(None), T0).unwrap();
        assert_eq!(etat.centrale.lignes[0].priorites, None);
    }

    #[test]
    fn retrogradation() {
        let mut etat = base();
        let centrale = IdBatiment::Centrale;
        assert_eq!(
            jouer(&mut etat, &Action::Retrograder { batiment: centrale }, T0),
            Err(Refus::NiveauMin)
        );
        jouer(&mut etat, &Action::Ameliorer { batiment: centrale }, T0).unwrap();
        jouer(
            &mut etat,
            &Action::PoserEquipement {
                ligne: 0,
                piece: Piece::Pompe,
                place: 0,
                generation: 1,
            },
            T0,
        )
        .unwrap();
        // D911 : une pompe Gen I est acceptée au niveau 0 : la Centrale peut redescendre.
        jouer(
            &mut etat,
            &Action::Retrograder { batiment: centrale },
            T0 + 90,
        )
        .unwrap();
        assert_eq!(etat.niveau(centrale), 0);
        // 80 % des 60 TX du niveau 1 (D1313 : 20 % de 300) sont rendus.
        assert_eq!(etat.tx, 5000 - 60 + 48);
    }

    #[test]
    fn une_action_refusee_ne_change_rien_sauf_le_temps() {
        let mut etat = base();
        let mut temoin = base();
        temps::avancer(&mut temoin, T0 + 500);
        let refus = jouer(
            &mut etat,
            &Action::Vendre {
                objet: "ferrite".into(),
                compagnie: "sellr".into(),
                quantite: 1e6,
            },
            T0 + 500,
        );
        assert_eq!(refus, Err(Refus::ObjetAbsent));
        assert_eq!(etat, temoin);
    }

    #[test]
    fn les_actions_voyagent_en_json() {
        let texte = r#"{"type":"poser_equipement","ligne":0,"piece":"chaudiere","generation":1}"#;
        let action: Action = serde_json::from_str(texte).unwrap();
        assert_eq!(
            action,
            Action::PoserEquipement {
                ligne: 0,
                piece: Piece::Chaudiere,
                place: 0,
                generation: 1
            }
        );
        assert_eq!(Refus::TxInsuffisants.code(), "tx_insuffisants");
    }

    /// D529 à D531 : la prise en main, de l'Hexatag au Spatioport.
    #[test]
    fn la_prise_en_main_se_joue_de_bout_en_bout() {
        let mut etat = EtatBase::arrivee(0);
        let visiter = |lieu| Action::Visiter { lieu };
        let relancer = |batiment| Action::Relancer { batiment };
        let vendre = |compagnie: &str, quantite| Action::Vendre {
            objet: "minerai_brut".into(),
            compagnie: compagnie.into(),
            quantite,
        };
        let retaper = Action::Ameliorer {
            batiment: IdBatiment::Foreuse,
        };
        let trois = |action: Action| Action::Lot {
            actions: vec![action; 3],
        };
        // Rien n'est permis avant l'heure ; ouvrir une page au mauvais moment ne change rien.
        assert_eq!(
            jouer(&mut etat, &vendre("cashcaillou", 300.0), 1),
            Err(Refus::DemandeInvalide)
        );
        assert_eq!(
            jouer(&mut etat, &Action::AllumerCentrale, 1),
            Err(Refus::DemandeInvalide)
        );
        jouer(&mut etat, &visiter(LieuVisite::Radio), 1).unwrap();
        assert_eq!(etat.tutoriel, TUTO_TRANSFERER_IA);

        jouer(&mut etat, &Action::TransfererIa, 2).unwrap();
        assert_eq!(etat.stock("hexatag"), 0.0);
        assert!(etat.commandement.ia);
        assert_eq!(bilan::cpu_total(donnees(), &etat), 9);
        jouer(&mut etat, &visiter(LieuVisite::Centrale), 3).unwrap();
        jouer(&mut etat, &Action::AllumerCentrale, 4).unwrap();
        assert!(!etat.centrale_eteinte());
        assert_eq!(etat.centrale.charge_pct, 50);
        // D1360 : tout repart d'un seul geste, le Commandement, le Quai et l'Entrepôt compris.
        assert_eq!(etat.tutoriel, TUTO_OUVRIR_ENTREPOT);
        assert!(etat.connecte(IdBatiment::Quai));
        assert!(etat.connecte(IdBatiment::Entrepot));
        jouer(&mut etat, &visiter(LieuVisite::Entrepot), 6).unwrap();
        jouer(&mut etat, &visiter(LieuVisite::Metropole), 7).unwrap();
        // L'IA ne connaît que la Métropole la plus éloignée.
        assert_eq!(etat.metropole, "val_nadir");
        assert_eq!(
            jouer(&mut etat, &vendre("sellr", 300.0), 10),
            Err(Refus::DemandeInvalide)
        );
        jouer(&mut etat, &vendre("cashcaillou", 300.0), 10).unwrap();
        assert_eq!(etat.tutoriel, TUTO_OUVRIR_RADIO);
        jouer(&mut etat, &visiter(LieuVisite::Radio), 11).unwrap();
        assert_eq!(etat.tutoriel, TUTO_FERMER_RADIO);

        // Le cargo n'arrive pas à l'heure mais quand le scénario le dit : à la fermeture du canal.
        crate::temps::avancer(&mut etat, 5000);
        assert_eq!(etat.tx, 0);
        assert_eq!(etat.commandes.len(), 1);
        // 165 annoncés, 24 rabotés par le pilote (qualité, cours), 28 de taxe, 30 de course.
        jouer(&mut etat, &visiter(LieuVisite::RadioFermee), 5001).unwrap();
        assert_eq!(etat.tx, 83);
        assert_eq!(etat.tutoriel, TUTO_COMMANDER_REPAIR);

        // Tout juste de quoi payer 74 points de réparation.
        let repair = |points| Action::CommanderRepair { points };
        assert_eq!(
            jouer(&mut etat, &repair(80), 5002),
            Err(Refus::TxInsuffisants)
        );
        jouer(&mut etat, &repair(74), 5002).unwrap();
        // D750 : 82,88 TX arrondis au TX inférieur.
        assert_eq!(etat.tx, 1);
        assert_eq!(etat.tutoriel, TUTO_RELANCER_FOREUSE);
        let poser = Action::PoserRobot { generation: 1 };
        assert_eq!(jouer(&mut etat, &poser, 5003), Err(Refus::DemandeInvalide));
        jouer(&mut etat, &relancer(IdBatiment::Foreuse), 5003).unwrap();
        // D1350 : les robots se posent tout de suite, sans passer par l'Entrepôt.
        assert_eq!(etat.tutoriel, TUTO_POSER_ROBOTS);
        assert_eq!(etat.degats_pct, 99.0);
        // D1557 : l'Excavation n'a qu'une place. Le robot posé, Repair arrive : 99 − 74 = 25 % de dégâts.
        jouer(&mut etat, &poser, 5007).unwrap();
        assert_eq!(etat.degats_pct, 25.0);
        assert_eq!(etat.integrite(IdBatiment::Entrepot), 100.0);
        assert_eq!(etat.tutoriel, TUTO_VIDER_FOREUSE);

        // Le stockage de la Foreuse est plein : on le vide vers l'Entrepôt.
        assert_eq!(etat.foreuse.stock, 200.0);
        jouer(&mut etat, &Action::ViderForeuse, 5008).unwrap();
        assert_eq!(etat.foreuse.stock, 0.0);
        assert!(etat.stock("minerai_brut") >= 200.0);
        assert_eq!(
            jouer(&mut etat, &Action::ViderForeuse, 5008),
            Err(Refus::DemandeInvalide)
        );
        // D1557 : les deux robots restés à l'Entrepôt feront l'équipe de maintenance ; celui de la Foreuse y reste.
        assert_eq!(etat.tutoriel, TUTO_AFFECTER_MAINTENANCE);
        assert_eq!(etat.stock("robx_1"), 2.0);
        // Ils ne peuvent plus retourner à la Foreuse : l'étape suivante serait impossible (D538).
        assert_eq!(jouer(&mut etat, &poser, 5008), Err(Refus::DemandeInvalide));
        jouer(
            &mut etat,
            &Action::Lot {
                actions: vec![Action::AffecterMaintenance { generation: None }; 2],
            },
            5009,
        )
        .unwrap();
        assert_eq!(etat.commandement.maintenance.len(), 2);
        assert_eq!(etat.tutoriel, TUTO_REPARER_BASE);
        jouer(&mut etat, &Action::ReparerBase, 5010).unwrap();
        assert_eq!(etat.tutoriel, TUTO_REVENDRE);
        assert!(etat.stock("minerai_brut") >= 200.0);
        // Une Métropole plus proche s'est construite : elle devient la favorite (D539).
        let favorite = Action::ChoisirMetropole {
            ville: "port_selene".into(),
        };
        jouer(&mut etat, &favorite, 5011).unwrap();
        assert_eq!(etat.metropole, "port_selene");
        jouer(&mut etat, &vendre("sellr", 200.0), 5011).unwrap();
        assert_eq!(etat.tutoriel, TUTO_RETAPER);

        // Retaper : le premier niveau ne coûte rien ; le deuxième cargo paie à ce moment-là
        // (100 annoncés, 20 de taxe, course offerte).
        jouer(&mut etat, &retaper, 5012).unwrap();
        assert_eq!(etat.niveau(IdBatiment::Foreuse), 1);
        // Pas de recharge : elle se termine à l'instant même.
        assert_eq!(etat.batiments[&IdBatiment::Foreuse].fin_recharge, 5012);
        assert_eq!(etat.tx, 81);
        assert_eq!(etat.tutoriel, TUTO_REGLER_CHARGE);
        let charge = Action::ReglerPuissance {
            mode: Mode::Manuel,
            charge_pct: 75,
        };
        jouer(&mut etat, &charge, 5013).unwrap();
        assert_eq!(etat.tutoriel, TUTO_OUVRIR_ANNONCES);

        // Les annonces de missions, puis la carte (D541).
        let suivre = |mission: &str| Action::SuivreMission {
            mission: mission.into(),
        };
        assert_eq!(
            jouer(&mut etat, &suivre("courrier_urgent"), 5015),
            Err(Refus::DemandeInvalide)
        );
        jouer(&mut etat, &suivre("caisses_perdues"), 5015).unwrap();
        assert_eq!(etat.tutoriel, TUTO_OUVRIR_PLANETE);
        jouer(&mut etat, &visiter(LieuVisite::Planete), 5016).unwrap();
        jouer(&mut etat, &visiter(LieuVisite::RepereMission), 5017).unwrap();
        assert_eq!(etat.tutoriel, TUTO_ACTIVER_SPATIOPORT);

        // L'équipe de maintenance répare : 2 robots × 20 points par heure (D880), 25 % en 38 min.
        crate::temps::avancer(&mut etat, 5010 + 900);
        assert!((etat.degats_pct - 15.0).abs() < 0.05, "{}", etat.degats_pct);

        // D544 : le Buggy, la première flotte, la mission.
        let mut t = 10_000;
        assert!(etat.connecte(IdBatiment::Spatioport));
        jouer(&mut etat, &relancer(IdBatiment::Spatioport), t).unwrap();
        assert_eq!(
            etat.hangar[0].equipements,
            vec!["veh_poste", "veh_quai", "veh_cuve"]
        );
        let former = Action::FormerFlotte {
            flotte: 0,
            position: 0,
        };
        jouer(&mut etat, &former, t).unwrap();
        assert!(etat.hangar.is_empty());
        // D545 : on remonte le Buggy, pièce par pièce, par sa soute.
        assert_eq!(etat.tutoriel, TUTO_CHARGER_PIECES);
        let d = donnees();
        assert!(flottes::preparer(d, &etat, 0, d.carte.base, t).is_none());
        // Générateur, moteur, deux cellules d'énergie, un Moteur M4 (D546, D840).
        let avant_chargement = etat.clone();
        while etat.tutoriel == TUTO_CHARGER_PIECES {
            let geste = geste_attendu(d, &etat);
            jouer(&mut etat, &geste, t).unwrap();
        }
        assert_eq!(etat.tutoriel, TUTO_MONTER);
        assert_eq!(etat.flottes[0].soute_kg(d), 460.0);
        // D1430 : le Quai charge un véhicule précis (D1424) ; la prise en main avance pareil.
        let mut precis = avant_chargement;
        while precis.tutoriel == TUTO_CHARGER_PIECES {
            let Action::ChargerSoute { objet, .. } = geste_attendu(d, &precis) else {
                panic!("{}", precis.tutoriel)
            };
            let geste = Action::ChargerSoute {
                flotte: 0,
                objet,
                quantite: 1.0,
                position: Some(0),
            };
            jouer(&mut precis, &geste, t).unwrap();
        }
        assert_eq!(precis.tutoriel, TUTO_MONTER);
        // Une base restée bloquée là repart à sa mise à jour.
        precis.tutoriel = TUTO_CHARGER_PIECES;
        precis.mettre_a_jour();
        assert_eq!(precis.tutoriel, TUTO_MONTER);
        // Le générateur sans ses cellules ne donne rien.
        let monter = |objet: &str| Action::MonterEquipement {
            flotte: 0,
            position: 0,
            objet: objet.into(),
        };
        assert_eq!(
            jouer(&mut etat, &monter("cellule_energie"), t),
            Err(Refus::DemandeInvalide)
        );
        jouer(&mut etat, &monter("veh_generateur"), t).unwrap();
        assert!(jouer(&mut etat, &monter("veh_generateur"), t).is_err());
        jouer(&mut etat, &monter("veh_moteur"), t).unwrap();
        // D840 : une seule propulsion.
        etat.flottes[0].soute.insert("veh_turbine".into(), 1.0);
        assert_eq!(
            jouer(&mut etat, &monter("veh_turbine"), t),
            Err(Refus::PropulsionMontee)
        );
        etat.flottes[0].soute.remove("veh_turbine");
        assert!(!etat.flottes[0].vaisseaux[0].vole(d));
        assert_eq!(
            etat.flottes[0].depart_possible(d),
            Err(Refus::EnergieInsuffisante)
        );
        jouer(&mut etat, &monter("cellule_energie"), t).unwrap();
        jouer(&mut etat, &monter("cellule_energie"), t).unwrap();
        assert_eq!(etat.flottes[0].depart_possible(d), Err(Refus::TropLourd));
        assert_eq!(etat.tutoriel, TUTO_MONTER);
        jouer(&mut etat, &monter("moteur_m4"), t).unwrap();
        let buggy = &etat.flottes[0].vaisseaux[0];
        assert_eq!(buggy.apports(d).cpu, 6);
        assert!((buggy.apports(d).mw - 12.0).abs() < 1e-9);
        assert!((buggy.masse_kg(d) - 1825.0).abs() < 1e-9);
        assert!(etat.flottes[0].soute.is_empty());
        assert_eq!(etat.tutoriel, TUTO_ALLER_MISSION);
        let aller = |[x, y]: Point| Action::Deplacer { flotte: 0, x, y };
        let caisses = d.mission("caisses_perdues").unwrap();
        assert_eq!(
            jouer(&mut etat, &aller(caisses.livraison), t),
            Err(Refus::DemandeInvalide)
        );
        jouer(&mut etat, &aller(caisses.retrait), t).unwrap();
        assert_eq!(etat.tutoriel, TUTO_EN_ROUTE_MISSION);
        let duree = etat.flottes[0].trajet.as_ref().unwrap().arrivee - t;
        assert!((4..60).contains(&duree), "{duree} s");
        t += duree;
        let recuperer = Action::Recuperer { flotte: 0 };
        assert!(jouer(&mut etat, &recuperer, t - 1).is_err());
        jouer(&mut etat, &recuperer, t).unwrap();
        jouer(&mut etat, &aller(caisses.livraison), t).unwrap();

        // Une horde barre la route : le Buggy ne l'atteint jamais, même si le joueur attend.
        let horde = etat.horde.unwrap();
        assert_eq!(etat.tutoriel, TUTO_ARRETER);
        t += 100_000;
        jouer(&mut etat, &Action::Arreter { flotte: 0 }, t).unwrap();
        let rayon = d.flottes.regles.rayon_horde_u;
        assert!(trajets::distance(etat.flottes[0].position, horde) > rayon);
        jouer(&mut etat, &aller(caisses.livraison), t).unwrap();
        t = etat.flottes[0].trajet.as_ref().unwrap().arrivee;
        temps::avancer(&mut etat, t);
        assert_eq!(etat.tutoriel, TUTO_LIVRER);
        jouer(&mut etat, &Action::Livrer { flotte: 0 }, t).unwrap();
        assert_eq!(etat.tx, 81 + 60);
        assert_eq!(etat.mission, None);

        // Du carburant de Total dans la soute : pas de livraison à payer.
        let acheter = |quantite| Action::AcheterSurPlace {
            flotte: 0,
            objet: "carburant".into(),
            quantite,
        };
        assert_eq!(
            jouer(&mut etat, &acheter(501.0), t),
            Err(Refus::TxInsuffisants)
        );
        jouer(&mut etat, &acheter(300.0), t).unwrap();
        assert_eq!(etat.tx, 141 - 90);
        jouer(&mut etat, &aller(d.carte.base), t).unwrap();

        // Pendant le retour : la base est réparée ; l'équipe reste au Chantier (D1558).
        assert_eq!(etat.degats_pct, 0.0);
        assert_eq!(etat.commandement.maintenance.len(), 2);
        assert_eq!(etat.foreuse.robots.len(), 1);
        // D1369 : le temps du retour, la Raffinerie.
        assert_eq!(etat.tutoriel, TUTO_RAFFINER);
        let charger = Action::ChargerRaffinerie { kg: 150.0 };
        jouer(&mut etat, &charger, t).unwrap();
        assert!((etat.stock("teidite") - 60.0).abs() < 1e-9);
        assert!((etat.stock("scories") - 67.2).abs() < 1e-9);
        assert_eq!(etat.tutoriel, TUTO_DECHARGER);
        let decharger = Action::Decharger { flotte: 0 };
        assert_eq!(jouer(&mut etat, &decharger, t), Err(Refus::FlotteEnRoute));
        t += 300;
        jouer(&mut etat, &decharger, t).unwrap();
        assert!(etat.centrale.stock_de(Combustible::Carburant) > 250.0);

        // Le Périmètre, la horde, puis le crédit de la Capitale (D1369).
        jouer(&mut etat, &relancer(IdBatiment::Perimetre), t).unwrap();
        let tourelle = Action::PoserTourelle {
            objet: crate::armes::VIEUX_STOCK.into(),
            ligne: None,
        };
        jouer(&mut etat, &trois(tourelle), t).unwrap();
        assert_eq!(etat.horde, None);
        assert_eq!(etat.tutoriel, TUTO_CREDIT);
        let bilan = bilan::calculer(&etat);
        assert!(bilan.alimentation_prioritaire > 0.999);
        jouer(&mut etat, &Action::EmprunterDepart, t).unwrap();
        // D855 : le Recycleur n'est plus dans la prise en main ; il s'achète en kit à la Capitale.
        assert_eq!(etat.tutoriel, TUTO_LIBRE);
        assert!(!etat.relie(IdBatiment::Recycleur));
        // D1354 : la horde attaque peu après la pose des tourelles, et les tourelles la repoussent.
        let vague = etat.vague.clone().expect("la horde du tutoriel arrive");
        assert!(
            !vague.unites.is_empty()
                && vague.unites.iter().all(|(_, n)| *n <= HORDE_TUTO_PAR_SORTE)
        );
        let mut apres = etat.clone();
        temps::avancer(&mut apres, vague.arrivee + 5);
        assert!(apres.vague.is_none());
        let combat = apres.combats.last().expect("la horde a frappé");
        let defense = combat.defense.as_ref().expect("une défense de la base");
        assert!(
            defense.repoussee,
            "les tourelles repoussent la horde du tutoriel"
        );
        assert!(defense.tutoriel);
        assert!(apres.degats_pct < 5.0, "{}", apres.degats_pct);

        // Ensuite on marque la mission qu'on veut, sauf celle déjà faite.
        assert_eq!(
            jouer(&mut etat, &suivre("caisses_perdues"), t),
            Err(Refus::MissionDejaFaite)
        );
        // D1347 : une mission pas encore jouable (niveau 2 et plus) ne se marque pas.
        assert_eq!(
            jouer(&mut etat, &suivre("pieces_superviseur"), t),
            Err(Refus::MissionTropDure)
        );
        jouer(&mut etat, &suivre("courrier_urgent"), t).unwrap();
        // D545 : un véhicule désossé ne part plus ; ses pièces sont dans la soute, puis à l'Entrepôt.
        let demonter = Action::DemonterEquipement {
            flotte: 0,
            position: 0,
            objet: "veh_moteur".into(),
        };
        jouer(&mut etat, &demonter, t).unwrap();
        assert_eq!(
            jouer(&mut etat, &aller(caisses.livraison), t),
            Err(Refus::VehiculeIncomplet)
        );
        // D840 : la même structure vole avec un Propulseur à la place du Moteur, puis se démonte encore.
        assert_eq!(etat.flottes[0].vaisseaux[0].domaine(d), None);
        etat.flottes[0].soute.insert("veh_turbine".into(), 1.0);
        jouer(&mut etat, &monter("veh_turbine"), t).unwrap();
        assert!(etat.flottes[0].vaisseaux[0].vole(d));
        let demonter_propulseur = Action::DemonterEquipement {
            flotte: 0,
            position: 0,
            objet: "veh_turbine".into(),
        };
        jouer(&mut etat, &demonter_propulseur, t).unwrap();
        etat.flottes[0].soute.remove("veh_turbine");
        jouer(&mut etat, &decharger, t).unwrap();
        assert_eq!(etat.stock("veh_moteur"), 1.0);
        // La Raffinerie ne prend que ce qu'on lui donne.
        assert_eq!(
            bilan::calculer(&etat).machines[&IdBatiment::Raffinerie].debit_h,
            0.0
        );
    }

    /// D1345 : le Canal Radio se montre sans s’ouvrir ; « Compris » fait poser le cargo comme le canal refermé.
    #[test]
    fn le_canal_radio_se_montre_sans_aller_retour() {
        let mut etat = EtatBase::arrivee(0);
        etat.tutoriel = TUTO_TRANSFERER_IA;
        let mut t = 1;
        while etat.tutoriel < TUTO_OUVRIR_RADIO {
            let action = geste_attendu(donnees(), &etat);
            jouer(&mut etat, &action, t).unwrap();
            t += 1;
        }
        assert_eq!(etat.tutoriel, TUTO_OUVRIR_RADIO);
        jouer(
            &mut etat,
            &Action::Visiter {
                lieu: LieuVisite::RadioFermee,
            },
            t,
        )
        .unwrap();
        assert_eq!(etat.tutoriel, TUTO_COMMANDER_REPAIR);
        assert_eq!(etat.tx, 83);
    }

    /// D859 : plus la base est grosse, plus Repair coûte et dure.
    #[test]
    fn repair_coute_et_dure_selon_le_niveau_de_la_base() {
        let d = donnees();
        assert_eq!(prix_repair(d, 0, 100), 112);
        assert_eq!(prix_repair(d, 10, 100), 112);
        assert_eq!(prix_repair(d, 110, 100), 224);
        assert_eq!(duree_repair(d, 0, 100), 3600);
        assert_eq!(duree_repair(d, 110, 100), 7200);
        // Une base de niveau 110 hors prise en main : le cargo arrive après son trajet et les travaux.
        let t = 1_000_000;
        let mut etat = EtatBase::neuve(t);
        etat.tutoriel = TUTO_FINI;
        for b in etat.batiments.values_mut() {
            b.niveau = 0;
        }
        for (b, n) in etat.batiments.values_mut().zip([50, 50, 10]) {
            b.niveau = n;
        }
        assert_eq!(etat.niveau_base(), 110);
        etat.degats_pct = 50.0;
        etat.tx = 1000;
        jouer(&mut etat, &Action::CommanderRepair { points: 50 }, t).unwrap();
        assert_eq!(etat.tx, 1000 - 112);
        let c = etat.commandes.last().unwrap();
        assert_eq!(c.arrivee - t, d.ville_de("repair").delai_s + 3600);
    }

    /// D1161 : un besoin du jour de la Capitale se livre en entier ; payé comme une vente, plus la prime du Trésor
    /// (dans la limite de sa caisse) ; le premier qui le livre le remporte.
    #[test]
    fn un_besoin_de_la_capitale_se_livre() {
        let d = donnees();
        let t = crate::saisons::PRINTEMPS_0 + 2 * crate::saisons::SEMAINE_S + 12 * 3600;
        let periode = crate::commandes_metropoles::semaine(d, t);
        let debut = crate::commandes_metropoles::debut(d, periode);
        let besoin = crate::decideur_etat::BesoinCapitale {
            id: format!("besoin-{periode}-teide-plaque"),
            objet: "plaque".into(),
            quantite: 40.0,
            prix_tx: 6.0,
            prime_tx: 3.0,
            debut,
            fin: debut + d.metropole.commandes.periode_s,
        };
        let livrer = Action::LivrerBesoin {
            objet: "plaque".into(),
        };
        let mut etat = EtatBase::neuve(t);
        etat.tutoriel = TUTO_LIBRE;
        assert_eq!(jouer(&mut etat, &livrer, t), Err(Refus::CommandeFermee));
        etat.besoins_capitale = vec![besoin.clone()];
        etat.ajouter("plaque", 39.0);
        assert_eq!(jouer(&mut etat, &livrer, t), Err(Refus::ObjetAbsent));
        etat.ajouter("plaque", 1.0);
        etat.caisse.tresor_tx = 100;
        let tx = etat.tx;
        jouer(&mut etat, &livrer, t).unwrap();
        // La caisse ne couvre que 100 des 120 TX de prime ; la vente, elle, est payée à l'arrivée du cargo.
        assert_eq!(etat.tx - tx, 100);
        assert_eq!(etat.caisse.verse_tx, 100);
        let cargo = etat.commandes.last().unwrap();
        assert_eq!(cargo.brut_tx, 240);
        assert_eq!(cargo.compagnie, "capitale");
        assert_eq!(etat.livraisons.len(), 1);
        assert_eq!(etat.livraisons[0].commande, besoin.id);
        // Remporté : fermé pour tout le monde ; et plus rien le jour suivant.
        let mut autre = EtatBase::neuve(t);
        autre.tutoriel = TUTO_LIBRE;
        autre.besoins_capitale = vec![besoin.clone()];
        autre.ajouter("plaque", 40.0);
        autre.commandes_livrees.insert(besoin.id.clone(), 40.0);
        assert_eq!(jouer(&mut autre, &livrer, t), Err(Refus::CommandeFermee));
        autre.commandes_livrees.clear();
        assert_eq!(
            jouer(&mut autre, &livrer, besoin.fin),
            Err(Refus::CommandeFermee)
        );
    }

    /// D750, D751 : la commande du jour de la Capitale se livre en entier, dans un seul cargo ; le premier qui
    /// la livre la remporte.
    #[test]
    fn une_commande_de_la_capitale_se_livre() {
        let d = donnees();
        let t = crate::saisons::PRINTEMPS_0 + 2 * crate::saisons::SEMAINE_S + 12 * 3600;
        let mut etat = EtatBase::neuve(t);
        let commandes = crate::commandes_metropoles::de_la_planete_de(d, &etat.metropole, t);
        assert_eq!(commandes.len(), 3);
        let c = commandes[0].clone();
        let livrer = Action::LivrerCommandeDuJour;
        etat.tutoriel = 0;
        assert_eq!(jouer(&mut etat, &livrer, t), Err(Refus::DemandeInvalide));
        etat.tutoriel = TUTO_LIBRE;
        // Il manque un minerai : rien ne part.
        for k in &commandes[..2] {
            etat.ajouter(&k.objet, k.quantite_kg);
        }
        assert_eq!(jouer(&mut etat, &livrer, t), Err(Refus::ObjetAbsent));
        etat.ajouter(&commandes[2].objet, commandes[2].quantite_kg + 7.0);
        // Capitale sabotée : plus de livraison.
        etat.structures_hs
            .insert(crate::superviseurs::CAPITALE.to_string());
        assert_eq!(
            jouer(&mut etat, &livrer, t),
            Err(Refus::StructureHorsService)
        );
        etat.structures_hs.clear();
        jouer(&mut etat, &livrer, t).unwrap();
        assert!((etat.stock(&commandes[2].objet) - 7.0).abs() < 1e-6);
        assert_eq!(etat.livraisons.len(), 3);
        let cargo = etat.commandes.last().unwrap();
        let valeur: f64 = commandes.iter().map(|k| k.quantite_kg * k.prix_tx_kg).sum();
        assert_eq!(cargo.brut_tx, (valeur + 1e-9).floor() as i64);
        assert_eq!(cargo.compagnie, "capitale");
        // Remportée : fermée pour tout le monde.
        let mut autre = EtatBase::neuve(t);
        autre.tutoriel = TUTO_LIBRE;
        for k in &commandes {
            autre.ajouter(&k.objet, k.quantite_kg);
        }
        autre.commandes_livrees.insert(c.id.clone(), c.quantite_kg);
        assert_eq!(jouer(&mut autre, &livrer, t), Err(Refus::CommandeFermee));
        etat.commandes_livrees.clear();
        for k in &commandes {
            etat.commandes_livrees.insert(k.id.clone(), k.quantite_kg);
        }
        // Le Canal Radio annonce la publication (chaque jour, D750), puis la commande remportée.
        etat.journal.clear();
        crate::commandes_metropoles::annoncer(d, &mut etat, t - d.metropole.commandes.periode_s, t);
        assert!(etat
            .journal
            .iter()
            .any(|m| matches!(m.quoi, crate::journal::Evenement::CommandesPubliees { .. })));
        assert!(
            etat.journal
                .iter()
                .filter(|m| matches!(&m.quoi, crate::journal::Evenement::CommandeRemplie { .. }))
                .count()
                == 1
        );
        let avant = etat.journal.len();
        crate::commandes_metropoles::annoncer(d, &mut etat, t, t + 60);
        assert_eq!(etat.journal.len(), avant);
    }

    /// D547 : les équipements d'un véhicule et sa soute s'améliorent, à la base, en TX.
    /// D548 : chaque ligne de l'Excavation choisit sa source : le sous-sol, ou un
    /// des deux gisements de la base (D279), jamais une autre roche.
    #[test]
    fn une_ligne_de_la_mine_change_de_source() {
        // D1107 : les 21 roches des gisements sont retirées en attendant la nouvelle carte de Preda : une base n'a
        // plus de gisement, et seule le sous-sol s'ouvre à ses lignes.
        let mut etat = base();
        etat.tutoriel = TUTO_LIBRE;
        etat.poser_gisements();
        assert!(etat.foreuse.gisements.is_empty());
        let choisir = |ligne, source: &str| Action::ChoisirSource {
            ligne,
            source: source.into(),
            profondeur: None,
        };
        assert_eq!(
            jouer(&mut etat, &choisir(0, "roche_brute"), T0),
            Err(Refus::SourceFermee)
        );
        assert_eq!(
            jouer(&mut etat, &choisir(5, "sous_sol"), T0),
            Err(Refus::EmplacementInconnu)
        );
        // Reprendre la source déjà choisie ne change rien et ne lance pas d'attente.
        jouer(&mut etat, &choisir(0, "sous_sol"), T0).unwrap();
        assert!(etat.foreuse.changements.is_empty());
        assert_eq!(
            jouer(&mut etat, &choisir(0, "mine_fer"), T0),
            Err(Refus::DemandeInvalide)
        );
    }

    /// D552 : le Recycleur broie d'abord ce qu'on lui donne (son stockage, pas l'Entrepôt), puis, en
    /// automatique, les scories de l'Entrepôt. Il en récupère 10 % en ferraille.
    #[test]
    fn le_recycleur_broie_ce_qu_on_lui_donne_puis_l_entrepot() {
        let d = donnees();
        let mut etat = base();
        // D911 : la ligne Gen I brûle son charbon en quelques heures ; pour 300 h sans ravitailler, une ligne qui
        // tourne sans combustible (la règle d'origine, D535, reste dans le moteur).
        etat.centrale.lignes[0] = Ligne::simple(0, 0, 0);
        etat.recycleur.auto = false;
        etat.ajouter("scories", 1000.0);
        let poids = etat.poids_entrepot_kg(d);
        jouer(&mut etat, &Action::ChargerRecycleur { kg: 300.0 }, T0).unwrap();
        assert_eq!(etat.stock("scories"), 700.0);
        assert_eq!(etat.stock("scories_chargees"), 300.0);
        assert!((etat.poids_entrepot_kg(d) - (poids - 300.0)).abs() < 1e-6);
        let r = stockage::stockage(d, &etat, IdBatiment::Recycleur).unwrap();
        assert!((r.poids_kg - 300.0).abs() < 1e-9);
        // Pas plus que la place du stockage (2 t au niveau 0).
        etat.ajouter("scories", 5000.0);
        jouer(&mut etat, &Action::ChargerRecycleur { kg: 5000.0 }, T0).unwrap();
        assert!((etat.stock("scories_chargees") - 2000.0).abs() < 1e-9);
        assert_eq!(
            jouer(&mut etat, &Action::ChargerRecycleur { kg: 10.0 }, T0),
            Err(Refus::StockagePlein)
        );
        let scories = etat.stock("scories");
        // À la main : seules les scories données sont broyées.
        temps::avancer(&mut etat, T0 + 100 * 3600);
        assert!(etat.stock("scories_chargees") < 1e-6);
        assert!((etat.stock("scories") - scories).abs() < 1e-6);
        // La ferraille sort dans son stockage (D572).
        let ferraille = cle_dans(IdBatiment::Recycleur, "ferraille");
        assert!((etat.stock(&ferraille) - 2000.0 * 0.1).abs() < 1e-6);
        // En automatique, il se sert dans l'Entrepôt : il lui faut le bras chargeur (D572).
        let t = T0 + 100 * 3600;
        let auto = Action::RecyclageAuto { actif: true };
        assert_eq!(jouer(&mut etat, &auto, t), Err(Refus::ModuleRequis));
        let bras = Action::PoserModule {
            batiment: IdBatiment::Recycleur,
            objet: "bras_chargeur".into(),
        };
        assert_eq!(jouer(&mut etat, &bras, t), Err(Refus::ObjetAbsent));
        etat.ajouter("bras_chargeur", 1.0);
        jouer(&mut etat, &bras, t).unwrap();
        jouer(&mut etat, &auto, t).unwrap();
        assert!(bilan::calculer(&etat).machines[&IdBatiment::Recycleur].debit_h > 0.0);
        temps::avancer(&mut etat, T0 + 300 * 3600);
        assert!(etat.stock("scories") < 1e-6);
        assert!((etat.stock(&ferraille) - (2000.0 + scories) * 0.1).abs() < 1e-6);
        // Vider : la ferraille rejoint l'Entrepôt.
        jouer(
            &mut etat,
            &Action::Vider {
                batiment: IdBatiment::Recycleur,
                partie: None,
            },
            T0 + 300 * 3600,
        )
        .unwrap();
        assert_eq!(etat.stock(&ferraille), 0.0);
        assert!((etat.stock("ferraille") - (2000.0 + scories) * 0.1).abs() < 1e-6);
    }

    /// D572 : la Raffinerie traite ce qu'on charge dans son stockage, sans menu, et garde ce qui
    /// en sort jusqu'à ce qu'on la vide.
    #[test]
    fn la_raffinerie_suit_sa_file() {
        // D1100 : chaque chargement prend la fin de la file ; la ligne traite la première ; le joueur la réordonne.
        let d = donnees();
        let mut etat = base();
        etat.tutoriel = TUTO_FINI;
        etat.ajouter("minerai_brut", 100.0);
        etat.ajouter("roche_brute", 100.0);
        let charger = |objet: &str| Action::Charger {
            batiment: IdBatiment::Raffinerie,
            objet: objet.into(),
            quantite: 100.0,
        };
        jouer(&mut etat, &charger("minerai_brut"), T0).unwrap();
        jouer(&mut etat, &charger("roche_brute"), T0).unwrap();
        assert_eq!(
            file_raffinerie(d, &etat),
            vec!["minerai_brut", "roche_brute"]
        );
        let dans = |etat: &EtatBase, o: &str| etat.stock(&cle_dans(IdBatiment::Raffinerie, o));
        temps::avancer(&mut etat, T0 + 600);
        assert!(dans(&etat, "minerai_brut") < 100.0);
        assert_eq!(dans(&etat, "roche_brute"), 100.0);
        let monter = Action::OrdonnerRaffinerie {
            objet: "roche_brute".into(),
            rang: 0,
        };
        jouer(&mut etat, &monter, T0 + 600).unwrap();
        assert_eq!(
            file_raffinerie(d, &etat),
            vec!["roche_brute", "minerai_brut"]
        );
        let minerai = dans(&etat, "minerai_brut");
        temps::avancer(&mut etat, T0 + 1200);
        assert!(dans(&etat, "roche_brute") < 100.0);
        assert!((dans(&etat, "minerai_brut") - minerai).abs() < 1e-9);
        let absente = Action::OrdonnerRaffinerie {
            objet: "calcaire".into(),
            rang: 0,
        };
        assert_eq!(
            jouer(&mut etat, &absente, T0 + 1200),
            Err(Refus::ObjetAbsent)
        );
    }

    #[test]
    fn la_raffinerie_prend_tout_le_minerai_d_un_coup() {
        // D1105 : toutes les roches de l'Entrepôt, dans la file, jusqu'à ce que le stockage soit plein.
        let d = donnees();
        let mut etat = base();
        etat.tutoriel = TUTO_FINI;
        assert_eq!(
            jouer(&mut etat, &Action::ChargerMinerai, T0),
            Err(Refus::ObjetAbsent)
        );
        etat.ajouter("roche_brute", 60.0);
        etat.ajouter("minerai_brut", 50.0);
        etat.ajouter("charbon", 10.0);
        jouer(&mut etat, &Action::ChargerMinerai, T0).unwrap();
        assert_eq!(file_raffinerie(d, &etat), vec!["roche_brute"]);
        assert!(etat.stock("roche_brute") <= EPSILON);
        // Ce qui n'est pas une roche reste à l'Entrepôt.
        assert_eq!(etat.stock("charbon"), 10.0);
        assert_eq!(etat.stock("minerai_brut"), 50.0);
        // Stockage plein : ce qui ne rentre pas reste à l'Entrepôt.
        etat.ajouter("roche_brute", 1e9);
        jouer(&mut etat, &Action::ChargerMinerai, T0).unwrap();
        assert!(etat.stock("roche_brute") > 0.0);
        assert_eq!(
            jouer(&mut etat, &Action::ChargerMinerai, T0),
            Err(Refus::StockagePlein)
        );
    }

    #[test]
    fn la_raffinerie_traite_ce_qu_on_lui_charge() {
        let mut etat = base();
        etat.tutoriel = TUTO_FINI;
        etat.ajouter("roche_brute", 100.0);
        let charger = |objet: &str, quantite: f64| Action::Charger {
            batiment: IdBatiment::Raffinerie,
            objet: objet.into(),
            quantite,
        };
        assert_eq!(
            jouer(&mut etat, &charger("lingot_fer", 1.0), T0),
            Err(Refus::ObjetRefuse)
        );
        jouer(&mut etat, &charger("roche_brute", 100.0), T0).unwrap();
        assert_eq!(etat.stock("roche_brute"), 0.0);
        let r = stockage::stockage(donnees(), &etat, IdBatiment::Raffinerie).unwrap();
        assert!((r.contenu["roche_brute"] - 100.0).abs() < 1e-9);
        temps::avancer(&mut etat, T0 + 10 * 3600);
        assert!(etat.stock(&cle_dans(IdBatiment::Raffinerie, "roche_brute")) < 1e-6);
        let sorti: f64 = etat
            .entrepot
            .iter()
            .filter(|(cle, _)| objet_dans(IdBatiment::Raffinerie, cle).is_some())
            .map(|(_, q)| q)
            .sum();
        assert!(sorti > 0.0);
        jouer(
            &mut etat,
            &Action::Vider {
                batiment: IdBatiment::Raffinerie,
                partie: None,
            },
            T0 + 10 * 3600,
        )
        .unwrap();
        assert!(etat
            .entrepot
            .keys()
            .all(|cle| objet_dans(IdBatiment::Raffinerie, cle).is_none()));
    }

    /// D628 : le plan du Fusionneur est gardé par le jeu ; un plan impossible est refusé.
    #[test]
    fn le_plan_du_fusionneur_est_garde() {
        let mut etat = base();
        etat.tutoriel = TUTO_FINI;
        let plan = |o: &str| Action::ChoisirPlanFusion { objet: o.into() };
        jouer(&mut etat, &plan("pompe_1"), T0).unwrap();
        assert_eq!(etat.plan_fusion.as_deref(), Some("pompe_1"));
        // D1630 : la Gen V est la dernière ; un androïde s'arrête à la Gen II.
        assert_eq!(
            jouer(&mut etat, &plan("pompe_5"), T0),
            Err(Refus::GenerationTropHaute)
        );
        assert_eq!(
            jouer(&mut etat, &plan("androide_2"), T0),
            Err(Refus::ObjetRefuse)
        );
        assert_eq!(
            jouer(&mut etat, &plan("plaque"), T0),
            Err(Refus::ObjetRefuse)
        );
        assert_eq!(etat.plan_fusion.as_deref(), Some("pompe_1"));
    }

    /// D572, D1605 : cinq pompes Gen I donnent une pompe Gen II ; D1630 : puis trois donnent la suivante.
    #[test]
    fn le_fusionneur_combine_cinq_equipements() {
        let mut etat = base();
        etat.tutoriel = TUTO_FINI;
        etat.ajouter("pompe_1", 10.0);
        let charger = Action::Charger {
            batiment: IdBatiment::Fusionneur,
            objet: "pompe_1".into(),
            quantite: 10.0,
        };
        jouer(&mut etat, &charger, T0).unwrap();
        let fusion = |objet: &str, fois| Action::Fusionner {
            objet: objet.into(),
            fois,
        };
        assert_eq!(
            jouer(&mut etat, &fusion("pompe_1", 3), T0),
            Err(Refus::MateriauxInsuffisants)
        );
        jouer(&mut etat, &fusion("pompe_1", 2), T0).unwrap();
        let dans = |o: &str| etat.stock(&cle_dans(IdBatiment::Fusionneur, o));
        assert_eq!(dans("pompe_2"), 2.0);
        assert_eq!(dans("pompe_1"), 0.0);
        assert_eq!(
            jouer(&mut etat, &fusion("pompe_2", 1), T0),
            Err(Refus::MateriauxInsuffisants)
        );
        etat.ajouter(&cle_dans(IdBatiment::Fusionneur, "pompe_2"), 1.0);
        jouer(&mut etat, &fusion("pompe_2", 1), T0).unwrap();
        let dans = |o: &str| etat.stock(&cle_dans(IdBatiment::Fusionneur, o));
        assert_eq!((dans("pompe_2"), dans("pompe_3")), (0.0, 1.0));
        assert_eq!(
            jouer(&mut etat, &fusion("pompe_5", 1), T0),
            Err(Refus::GenerationTropHaute)
        );
    }

    /// D1630 : sur un Commandement ou une Excavation pleins, un meilleur équipement prend la place du plus ancien, même
    /// quand tous les processeurs servent ; un moins bon est refusé, un robot loué reste.
    #[test]
    fn un_meilleur_equipement_prend_la_place_du_plus_ancien() {
        let d = donnees();
        let mut etat = base();
        etat.tutoriel = TUTO_FINI;
        etat.commandement.personnel.clear();
        let places = places_commandement_libres(d, &etat) + etat.commandement.baies.len();
        etat.commandement.baies = vec![2; places];
        etat.commandement.baies[1] = 1;
        for g in [1, 3] {
            etat.ajouter(&format!("baie_{g}"), 1.0);
        }
        let baie = |generation| Action::PoserBaie { generation };
        assert_eq!(
            jouer(&mut etat, &baie(1), T0),
            Err(Refus::PlusDePlace),
            "pas mieux que ce qui est posé"
        );
        jouer(&mut etat, &baie(3), T0).unwrap();
        assert_eq!(etat.commandement.baies.len(), places);
        assert_eq!(etat.commandement.baies[1], 3);
        assert_eq!(etat.stock("baie_1"), 2.0);

        let places = d
            .production
            .foreuse
            .places_robots(etat.niveau(IdBatiment::Foreuse));
        etat.foreuse.robots = vec![1; places];
        etat.locations = vec![crate::locations::Location {
            loue: crate::locations::Loue::Robot { generation: 1 },
            nombre: places as u32 - 1,
            fin: T0 + 86_400,
        }];
        etat.ajouter("robx_4", 2.0);
        let robot = Action::PoserRobot { generation: 4 };
        jouer(&mut etat, &robot, T0).unwrap();
        assert_eq!(etat.stock("robx_1"), 1.0);
        assert_eq!(jouer(&mut etat, &robot, T0), Err(Refus::PlusDePlace));
        assert_eq!(etat.foreuse.robots.len(), places);
    }

    /// D572 : avec la presse, le Chantier fabrique des pièces.
    #[test]
    fn la_presse_du_chantier_fabrique_des_pieces() {
        let mut etat = base();
        etat.tutoriel = TUTO_FINI;
        let commande = Action::ChoisirRecette {
            batiment: IdBatiment::Chantier,
            recette: Some("pompe_1".into()),
            quantite: Some(2),
        };
        assert_eq!(jouer(&mut etat, &commande, T0), Err(Refus::ModuleRequis));
        etat.chantier_tache = TacheChantier::Fabrication;
        etat.ajouter("presse", 1.0);
        jouer(
            &mut etat,
            &Action::PoserModule {
                batiment: IdBatiment::Chantier,
                objet: "presse".into(),
            },
            T0,
        )
        .unwrap();
        jouer(&mut etat, &commande, T0).unwrap();
        let chantier = |o: &str| cle_dans(IdBatiment::Chantier, o);
        etat.ajouter(&chantier("plaque"), 40.0);
        etat.ajouter(&chantier("fil"), 20.0);
        temps::avancer(&mut etat, T0 + 10 * 3600);
        assert!((etat.stock(&chantier("pompe_1")) - 2.0).abs() < 1e-6);
        assert!((etat.stock(&chantier("plaque")) - 36.0).abs() < 1e-6);
        // D802 : les deux pompes comptent pour le classement des Workers, pas les plaques consommées.
        assert!((etat.pieces_fabriquees - 2.0).abs() < 1e-6);
    }

    #[test]
    fn un_equipement_de_vehicule_s_ameliore() {
        let d = donnees();
        let mut etat = base();
        etat.tutoriel = TUTO_FINI;
        if etat.flottes.is_empty() {
            etat.flottes.push(Flotte::vide(etat.position(d)));
        }
        etat.flottes[0]
            .vaisseaux
            .push(Vaisseau::d_usine(d, "buggy"));
        etat.tx = 1000;
        let up = |e: &str| Action::AmeliorerEquipement {
            flotte: 0,
            position: 0,
            equipement: e.into(),
        };
        let soute = etat.flottes[0].soute_max_kg(d);
        jouer(&mut etat, &up("soute"), T0).unwrap();
        assert_eq!(etat.tx, 880);
        assert!((etat.flottes[0].soute_max_kg(d) - soute * 1.12).abs() < 1e-6);
        let stockage = etat.flottes[0].vaisseaux[0].stockage_kg(d, "veh_generateur");
        jouer(&mut etat, &up("veh_generateur"), T0).unwrap();
        let buggy = &etat.flottes[0].vaisseaux[0];
        assert_eq!(buggy.niveau(d, "veh_generateur"), 2);
        assert!((buggy.stockage_kg(d, "veh_generateur") - stockage * 1.12).abs() < 1e-6);
        assert_eq!(buggy.cout_amelioration(d, "veh_generateur"), 192);
        assert_eq!(
            jouer(&mut etat, &up("veh_combat"), T0),
            Err(Refus::ObjetAbsent)
        );
        // D969 : une recharge avant la suivante (1 min vers le niveau 2, sans Chantier plus rapide).
        assert_eq!(
            jouer(&mut etat, &up("soute"), T0),
            Err(Refus::RechargeEnCours)
        );
        let fin = etat.flottes[0].vaisseaux[0].recharges["soute"];
        assert!(fin > T0 && fin <= T0 + 60, "{}", fin - T0);
        etat.tx = 10;
        assert_eq!(
            jouer(&mut etat, &up("soute"), fin),
            Err(Refus::TxInsuffisants)
        );
        // D979 : l'Atelier des véhicules, au niveau 10, raccourcit la recharge (le Chantier ne compte plus).
        let recharge = |etat: &mut EtatBase, quand: i64| {
            etat.tx = 100_000;
            jouer(etat, &up("veh_moteur"), quand).unwrap();
            etat.flottes[0].vaisseaux[0].recharges["veh_moteur"] - quand
        };
        let mut sans = etat.clone();
        sans.batiments
            .get_mut(&IdBatiment::Chantier)
            .unwrap()
            .niveau = 20;
        sans.batiments
            .get_mut(&IdBatiment::Spatioport)
            .unwrap()
            .niveau = 0;
        let lent = recharge(&mut sans, fin);
        let mut avec = etat.clone();
        avec.batiments
            .get_mut(&IdBatiment::Spatioport)
            .unwrap()
            .niveau = 10;
        let rapide = recharge(&mut avec, fin);
        let vitesse = 1.0 + 10.0 * d.batiments.regles.atelier_vitesse_par_niveau;
        assert!(
            ((lent as f64) / vitesse - rapide as f64).abs() <= 1.0,
            "{lent} {rapide}"
        );
    }

    /// D123, D545 : une flotte roule ou vole ; les véhicules terrestres volent en soute, ou pas du tout.
    #[test]
    fn pas_de_flotte_mixte() {
        // D840 : le Cargo vole (Propulseur d'usine) et embarque un véhicule ; le Buggy roule.
        let d = donnees();
        let possible = |modeles: &[&str]| {
            let vaisseaux: Vec<_> = modeles.iter().map(|m| Vaisseau::d_usine(d, m)).collect();
            flottes::melange_possible(d, &vaisseaux)
        };
        assert!(possible(&["buggy", "buggy"]));
        assert!(possible(&["cargo", "buggy"]));
        assert!(!possible(&["cargo", "buggy", "buggy"]));
    }

    /// D541 : la reprise à mi-parcours rend la base qu'on aurait en jouant.
    #[test]
    fn la_reprise_a_mi_parcours() {
        let etat = mi_parcours("teide", T0).unwrap();
        assert_eq!(etat.tutoriel, TUTO_REGLER_CHARGE);
        assert_eq!(etat.tx, 81);
        assert_eq!(etat.degats_pct, 25.0);
        assert_eq!(etat.niveau(IdBatiment::Foreuse), 1);
        assert_eq!(etat.commandement.maintenance.len(), 2);
        assert!(etat.commandement.ia && etat.commandement.reparation);
        assert_eq!(etat.metropole, "port_selene");
        assert_eq!(etat.centrale.charge_pct, 50);
        assert!(etat.commandes.is_empty());
    }

    /// D538 : quoi que le joueur clique, et quel que soit le temps qu'il prend, la prise en main
    /// peut toujours se finir.
    #[test]
    fn aucun_clic_ne_bloque_la_prise_en_main() {
        let visites = [
            LieuVisite::Centrale,
            LieuVisite::Entrepot,
            LieuVisite::Metropole,
            LieuVisite::Radio,
            LieuVisite::RadioFermee,
            LieuVisite::Planete,
            LieuVisite::RepereMission,
        ];
        let mut clics: Vec<Action> = visites.map(|lieu| Action::Visiter { lieu }).to_vec();
        for &batiment in IdBatiment::TOUS.iter() {
            clics.push(Action::Relancer { batiment });
            clics.push(Action::Ameliorer { batiment });
            clics.push(Action::Retrograder { batiment });
        }
        for piece in Piece::TOUTES {
            clics.push(Action::RetirerEquipement {
                ligne: 0,
                piece,
                place: 0,
            });
        }
        for objet in ["minerai_brut", "robx_1", "charbon"] {
            for quantite in [1.0, 50.0, 200.0] {
                let objet = objet.to_string();
                for compagnie in ["sellr", "cashcaillou"] {
                    clics.push(Action::Vendre {
                        objet: objet.clone(),
                        compagnie: compagnie.into(),
                        quantite,
                    });
                }
                clics.push(Action::Acheter {
                    objet,
                    quantite,
                    ville: None,
                });
            }
        }
        for ville in ["port_selene", "val_nadir"] {
            clics.push(Action::ChoisirMetropole {
                ville: ville.into(),
            });
        }
        for mission in &donnees().missions.missions {
            clics.push(Action::SuivreMission {
                mission: mission.id.clone(),
            });
        }
        for charge_pct in [0, 50, 100, 150] {
            clics.push(Action::ReglerPuissance {
                mode: Mode::Manuel,
                charge_pct,
            });
        }
        clics.extend([
            Action::TransfererIa,
            Action::AllumerCentrale,
            Action::CommanderRepair { points: 1 },
            Action::PoserRobot { generation: 1 },
            Action::RetirerRobot { position: 0 },
            Action::ViderForeuse,
            Action::AffecterMaintenance { generation: None },
            Action::RetirerMaintenance,
            Action::ReparerBase,
            Action::RetirerCombustible {
                combustible: Combustible::Charbon,
            },
            Action::RetirerAndroide { position: 0 },
            Action::FormerFlotte {
                flotte: 0,
                position: 0,
            },
            Action::RendreVaisseau {
                flotte: 0,
                position: 0,
            },
            Action::ChargerSoute {
                flotte: 0,
                objet: "veh_turbine".into(),
                quantite: 1.0,
                position: None,
            },
            Action::MonterEquipement {
                flotte: 0,
                position: 0,
                objet: "veh_generateur".into(),
            },
            Action::DemonterEquipement {
                flotte: 0,
                position: 0,
                objet: "veh_poste".into(),
            },
            Action::Arreter { flotte: 0 },
            Action::Recuperer { flotte: 0 },
            Action::Livrer { flotte: 0 },
            Action::Decharger { flotte: 0 },
            Action::AcheterSurPlace {
                flotte: 0,
                objet: "carburant".into(),
                quantite: 1.0,
            },
            Action::PoserTourelle {
                objet: crate::armes::VIEUX_STOCK.into(),
                ligne: None,
            },
            Action::RetirerTourelle { position: 0 },
            Action::ChargerRaffinerie { kg: 1.0 },
            Action::ChargerRecycleur { kg: 1.0 },
            Action::RecyclageAuto { actif: false },
            Action::RecyclageAuto { actif: true },
        ]);
        let m = donnees().mission("caisses_perdues").unwrap();
        for [x, y] in [m.retrait, m.livraison, donnees().carte.base, [0.0, 0.0]] {
            clics.push(Action::Deplacer { flotte: 0, x, y });
        }

        let mut hasard = 12345_u64;
        let mut tirer = |max: usize| {
            hasard = hasard
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((hasard >> 33) as usize) % max
        };
        for partie in 0..150 {
            let mut etat = EtatBase::arrivee(0);
            let mut quand = 1;
            let mut gestes = 0;
            while etat.tutoriel < TUTO_LIBRE {
                for _ in 0..tirer(12) {
                    quand += [1, 60, 7200][tirer(3)];
                    let _ = jouer(&mut etat, &clics[tirer(clics.len())], quand);
                }
                // Les trajets se terminent avec le temps.
                if matches!(
                    etat.tutoriel,
                    TUTO_EN_ROUTE_MISSION | TUTO_EN_ROUTE_VILLE | TUTO_DECHARGER
                ) {
                    quand += 120;
                    temps::avancer(&mut etat, quand);
                }
                if etat.tutoriel < TUTO_LIBRE {
                    let etape = etat.tutoriel;
                    let geste = geste_attendu(donnees(), &etat);
                    let fait = jouer(&mut etat, &geste, quand);
                    assert!(fait.is_ok(), "partie {partie}, étape {etape} : {fait:?}");
                }
                gestes += 1;
                assert!(
                    gestes < 100,
                    "partie {partie} bloquée à l'étape {}",
                    etat.tutoriel
                );
            }
        }
    }

    /// D1369 : l'ordre des étapes de la fin a changé : une partie arrêtée au milieu va quand même au bout.
    #[test]
    fn une_prise_en_main_commencee_avant_d1369_se_termine() {
        // 38 : l'équipe encore au Chantier ; 39 : les robots à remettre ; 40 à 43 : le crédit déjà pris ou non.
        for etape in 38..=43 {
            for pret in [false, true] {
                let mut etat = EtatBase::arrivee(0);
                let mut quand = 1;
                while etat.tutoriel < TUTO_RENTRER {
                    if matches!(etat.tutoriel, TUTO_EN_ROUTE_MISSION | TUTO_EN_ROUTE_VILLE) {
                        quand += 120;
                        temps::avancer(&mut etat, quand);
                    }
                    let geste = geste_attendu(donnees(), &etat);
                    jouer(&mut etat, &geste, quand).unwrap();
                }
                let retour = geste_attendu(donnees(), &etat);
                jouer(&mut etat, &retour, quand).unwrap();
                quand += 300;
                temps::avancer(&mut etat, quand);
                if etape >= TUTO_POSER_TOURELLES {
                    etat.ajouter(crate::armes::VIEUX_STOCK, 3.0);
                }
                etat.tutoriel = etape;
                etat.pret_depart = pret;
                let reste = etat.stock("minerai_brut");
                etat.ajouter("minerai_brut", -reste);
                let ouvrir = Action::Visiter {
                    lieu: LieuVisite::Planete,
                };
                jouer(&mut etat, &ouvrir, quand).unwrap();
                for _ in 0..12 {
                    if etat.tutoriel >= TUTO_LIBRE {
                        break;
                    }
                    let geste = geste_attendu(donnees(), &etat);
                    let _ = jouer(&mut etat, &geste, quand);
                    let _ = jouer(&mut etat, &ouvrir, quand);
                }
                assert_eq!(etat.tutoriel, TUTO_LIBRE, "étape {etape}, crédit {pret}");
                assert!(etat.pret_depart);
            }
        }
    }

    /// D1530 : la prise en main finie, plus rien ne reste débranché : le Labo est relié, la Centrale peut surcadencer.
    #[test]
    fn la_prise_en_main_finie_ouvre_tout() {
        let (mut etat, t) = prise_en_main_jouee("teide", 1_797_206_400).expect("jouée");
        assert_eq!(etat.tutoriel, TUTO_LIBRE);
        for b in &donnees().batiments.batiments {
            assert_eq!(etat.relie(b.id), b.objet.is_none(), "{:?}", b.id);
        }
        assert!(etat.recycleur.auto);
        let pousser = Action::ReglerPuissance {
            mode: Mode::Manuel,
            charge_pct: 110,
        };
        jouer(&mut etat, &pousser, t + 3600).unwrap();
    }

    /// D1531 : passer la prise en main, à n'importe quelle étape, laisse la même base que la finir.
    #[test]
    fn passer_la_prise_en_main_vaut_la_finir() {
        let d = donnees();
        let depart = 1_797_206_400;
        let (jouee, _) = prise_en_main_jouee("teide", depart).expect("jouée");
        let mut etat = EtatBase::arrivee_avec(d, depart);
        let mut quand = depart;
        let mut vues = std::collections::BTreeSet::new();
        while etat.tutoriel < TUTO_LIBRE {
            if vues.insert(etat.tutoriel) {
                let etape = etat.tutoriel;
                let mut p = etat.clone();
                jouer(&mut p, &Action::PasserTutoriel, quand).unwrap();
                assert_eq!(p.tutoriel, TUTO_FINI);
                assert_eq!(p.foreuse.robots, jouee.foreuse.robots, "étape {etape}");
                assert_eq!(p.tourelles, jouee.tourelles, "étape {etape}");
                assert_eq!(p.degats_pct, 0.0, "étape {etape}");
                assert_eq!(p.centrale.charge_pct, 75, "étape {etape}");
                assert!(p.pret_depart && p.prets.len() == 1, "étape {etape}");
                assert!(p.tx >= jouee.tx - 1, "étape {etape} : {} TX", p.tx);
                assert!(p.batiments.values().any(|b| b.niveau > 0), "étape {etape}");
                let fox = &p.flottes[0].vaisseaux[0];
                let modele = &jouee.flottes[0].vaisseaux[0];
                let mut pieces = fox.equipements.clone();
                pieces.sort();
                let mut attendues = modele.equipements.clone();
                attendues.sort();
                assert_eq!(pieces, attendues, "étape {etape}");
                assert_eq!(fox.contenus, modele.contenus, "étape {etape}");
                let b = bilan::calculer(&p);
                assert!(b.alimentation > 0.999, "étape {etape} : {}", b.alimentation);
            }
            let geste = geste_attendu(d, &etat);
            if jouer(&mut etat, &geste, quand).is_err() {
                quand += 20;
                temps::avancer(&mut etat, quand);
            }
        }
        assert!(vues.len() > 30);
    }

    /// D684 : la prise en main se joue aussi sur Aliare et sur Celean, avec leurs Métropoles.
    #[test]
    fn la_prise_en_main_se_joue_sur_les_autres_planetes() {
        for planete in ["aliare", "celean"] {
            let d = crate::donnees::donnees_de(planete);
            let mut etat = EtatBase::arrivee_sur(planete, 0);
            assert_eq!(etat.planete, planete);
            assert_eq!(etat.metropole, d.ville_eloignee().id);
            let mut quand = 1;
            let mut gestes = 0;
            while etat.tutoriel < TUTO_LIBRE {
                if matches!(
                    etat.tutoriel,
                    TUTO_EN_ROUTE_MISSION | TUTO_EN_ROUTE_VILLE | TUTO_DECHARGER
                ) {
                    quand += 120;
                    temps::avancer(&mut etat, quand);
                }
                let etape = etat.tutoriel;
                let geste = geste_attendu(d, &etat);
                let fait = jouer(&mut etat, &geste, quand);
                assert!(fait.is_ok(), "{planete}, étape {etape} : {fait:?}");
                gestes += 1;
                assert!(
                    gestes < 200,
                    "{planete} bloquée à l'étape {}",
                    etat.tutoriel
                );
            }
        }
    }

    /// D855 : 12 places, les préinstallés y comptent ; un kit s'installe depuis l'Entrepôt, se désinstalle au
    /// niveau 0 ; un préinstallé ne se désinstalle pas ; la Façonneuse est réservée aux Workers.
    #[test]
    fn les_batiments_en_kit_s_installent_dans_les_places() {
        let d = donnees();
        let mut etat = EtatBase::arrivee(T0);
        etat.tutoriel = TUTO_FINI;
        etat.tx = 100_000;
        assert!(!etat.relie(IdBatiment::Fonderie));
        assert_eq!(etat.places_batiments(d), (9, 12));
        assert_eq!(
            jouer(
                &mut etat,
                &Action::InstallerBatiment {
                    objet: "kit_fonderie".into()
                },
                T0
            ),
            Err(Refus::ObjetAbsent)
        );
        for kit in [
            "kit_fonderie",
            "kit_recycleur",
            "kit_faconneuse",
            "kit_fusionneur",
        ] {
            etat.ajouter(kit, 1.0);
        }
        for kit in ["kit_fonderie", "kit_recycleur", "kit_faconneuse"] {
            jouer(
                &mut etat,
                &Action::InstallerBatiment { objet: kit.into() },
                T0,
            )
            .unwrap();
        }
        assert!(etat.relie(IdBatiment::Fonderie) && etat.relie(IdBatiment::Recycleur));
        assert_eq!(etat.places_batiments(d), (12, 12));
        assert_eq!(
            jouer(
                &mut etat,
                &Action::InstallerBatiment {
                    objet: "kit_fusionneur".into()
                },
                T0
            ),
            Err(Refus::PlusDePlace)
        );
        assert_eq!(
            jouer(
                &mut etat,
                &Action::DesinstallerBatiment {
                    batiment: IdBatiment::Raffinerie
                },
                T0
            ),
            Err(Refus::PasInstallable)
        );
        // Au niveau 1, la Fonderie ne se désinstalle pas.
        etat.batiments
            .get_mut(&IdBatiment::Fonderie)
            .unwrap()
            .niveau = 1;
        let enlever = Action::DesinstallerBatiment {
            batiment: IdBatiment::Fonderie,
        };
        assert_eq!(jouer(&mut etat, &enlever, T0), Err(Refus::NiveauPasZero));
        etat.batiments
            .get_mut(&IdBatiment::Fonderie)
            .unwrap()
            .niveau = 0;
        jouer(&mut etat, &enlever, T0).unwrap();
        assert!(!etat.relie(IdBatiment::Fonderie));
        assert_eq!(etat.stock("kit_fonderie"), 1.0);
        jouer(
            &mut etat,
            &Action::InstallerBatiment {
                objet: "kit_fusionneur".into(),
            },
            T0,
        )
        .unwrap();
        // Le Commandement au niveau 10 ouvre une place de plus.
        etat.batiments
            .get_mut(&IdBatiment::Commandement)
            .unwrap()
            .niveau = 10;
        assert_eq!(etat.places_batiments(d), (12, 13));
        // La Façonneuse est un bâtiment de ligue : son kit est réservé aux Workers.
        let acheter = Action::Acheter {
            objet: "kit_faconneuse".into(),
            quantite: 1.0,
            ville: None,
        };
        assert_eq!(jouer(&mut etat, &acheter, T0), Err(Refus::ReserveLigue));
        etat.ligue = Some(crate::types::Ligue::Worker);
        jouer(&mut etat, &acheter, T0).unwrap();
        assert_eq!(etat.commandes[0].objet, "kit_faconneuse");
    }

    /// D1149 : l'Assembleuse assemble les recettes de la maquette : un circuit = une plaque, deux câbles bleus, deux vis.
    #[test]
    fn l_assembleuse_assemble_un_circuit() {
        let d = crate::donnees::donnees();
        let mut etat = base();
        // D1475 : sans plan qui s'en serve, une matière reste à l'Entrepôt.
        etat.ajouter("plaque", 1.0);
        let sans_plan = Action::Charger {
            batiment: IdBatiment::Assembleuse,
            objet: "plaque".into(),
            quantite: 1.0,
        };
        assert_eq!(jouer(&mut etat, &sans_plan, T0), Err(Refus::PlanRequis));
        etat.ajouter("plaque", -1.0);
        jouer(
            &mut etat,
            &Action::ChoisirRecette {
                batiment: IdBatiment::Assembleuse,
                recette: Some("circuit".into()),
                quantite: Some(8),
            },
            T0,
        )
        .unwrap();
        for (objet, q) in [("plaque", 2.0), ("cable_b", 4.0), ("vis", 4.0)] {
            etat.ajouter(objet, q);
            jouer(
                &mut etat,
                &Action::Charger {
                    batiment: IdBatiment::Assembleuse,
                    objet: objet.into(),
                    quantite: q,
                },
                T0,
            )
            .unwrap();
        }
        temps::avancer_avec(d, &mut etat, T0 + 4 * 3600);
        let dans = |o: &str| etat.stock(&crate::etat::cle_dans(IdBatiment::Assembleuse, o));
        // D1602 : quatre circuits par plaque.
        assert!((dans("circuit") - 8.0).abs() < 1e-6, "{}", dans("circuit"));
        assert!(dans("plaque") < 1e-6 && dans("vis") < 1e-6);
    }

    /// D1176 (Preda, 17/12, Q-K226 : « les moules se fabriquent au Constructeur ») : le Constructeur fait un moule disque
    /// comme un atelier ; l'Assembleuse ne fait plus de moules. D1187 : pour un Worker seulement.
    #[test]
    fn le_constructeur_fait_les_moules() {
        let d = crate::donnees::donnees();
        let mut etat = base();
        if !etat.installe(IdBatiment::Constructeur) {
            etat.installes.push(IdBatiment::Constructeur);
        }
        assert!(!d
            .production
            .assembleuse
            .recettes
            .iter()
            .any(|r| r.sortie.starts_with("moule_")));
        let recette = d
            .production
            .constructeur
            .recettes
            .iter()
            .find(|r| r.id == "moule_disque")
            .unwrap();
        // D1187 (Q-K271) : les moules, aux Workers seulement.
        let commande = Action::ChoisirRecette {
            batiment: IdBatiment::Constructeur,
            recette: Some("moule_disque".into()),
            quantite: Some(1),
        };
        assert_eq!(
            jouer(&mut etat.clone(), &commande, T0),
            Err(Refus::LigueRequise)
        );
        etat.ligue = Some(crate::types::Ligue::Worker);
        jouer(
            &mut etat,
            &Action::ChoisirRecette {
                batiment: IdBatiment::Constructeur,
                recette: Some("moule_disque".into()),
                quantite: Some(1),
            },
            T0,
        )
        .unwrap();
        for i in &recette.entrees {
            etat.ajouter(&i.objet, i.quantite);
            jouer(
                &mut etat,
                &Action::Charger {
                    batiment: IdBatiment::Constructeur,
                    objet: i.objet.clone(),
                    quantite: i.quantite,
                },
                T0,
            )
            .unwrap();
        }
        temps::avancer_avec(d, &mut etat, T0 + 4 * 3600);
        let dans = |o: &str| etat.stock(&crate::etat::cle_dans(IdBatiment::Constructeur, o));
        assert!(
            (dans("moule_disque") - 1.0).abs() < 1e-6,
            "{}",
            dans("moule_disque")
        );
    }

    /// D862 : les munitions, par les Workers seulement ; D1149 : à l'Assembleuse.
    #[test]
    fn les_munitions_aux_workers() {
        let mut etat = base();
        let choisir = Action::ChoisirRecette {
            batiment: IdBatiment::Assembleuse,
            recette: Some("munitions_percante".into()),
            quantite: None,
        };
        assert_eq!(jouer(&mut etat, &choisir, T0), Err(Refus::LigueRequise));
        etat.ligue = Some(crate::types::Ligue::Worker);
        jouer(&mut etat, &choisir, T0).unwrap();
        assert_eq!(
            etat.assembleuse.recette.as_deref(),
            Some("munitions_percante")
        );
    }
}

#[cfg(test)]
mod prise_en_main_du_simulateur {
    /// D871 : le simulateur d'équilibrage joue toute la prise en main ; elle doit aboutir au jeu libre.
    #[test]
    fn la_prise_en_main_se_joue_jusqu_au_bout() {
        let (etat, fin) = super::prise_en_main_jouee("teide", 1_797_206_400).expect("jouée");
        assert_eq!(etat.tutoriel, crate::etat::TUTO_LIBRE);
        assert!(fin > 1_797_206_400);
    }
}

#[cfg(test)]
mod sortie_de_prise_en_main {
    /// D1195 : à la sortie de la prise en main, le Fox a son réservoir plein et peut partir.
    #[test]
    fn le_fox_sort_de_la_prise_en_main_le_reservoir_plein() {
        let (etat, _) = super::prise_en_main_jouee("teide", 1_797_206_400).expect("jouée");
        let d = etat.donnees();
        let fox = etat.flottes.first().expect("le Fox");
        assert!(fox.reservoir_max_kg(d) > 0.0);
        assert!(fox.liquides_kg(d) + d.poids_kg("carburant") > fox.reservoir_max_kg(d));
        assert!(fox.carburant_utilisable(d).is_some());
        assert!(fox.debordee(d).is_ok());
    }
}

#[cfg(test)]
mod decharger_un_objet {
    use super::*;

    /// D1196 : au Quai, on décharge une quantité choisie : le carburant du Réservoir va à la Cuve (pas à la Centrale), un
    /// objet à l'Entrepôt ; on ne décharge pas plus qu'il n'y a à bord.
    #[test]
    fn on_decharge_une_quantite_choisie_de_la_cuve_a_la_cuve() {
        let (mut etat, t) = prise_en_main_jouee("teide", 1_797_206_400).expect("jouée");
        let d = etat.donnees();
        let a_bord = etat.flottes[0]
            .soute
            .get("carburant")
            .copied()
            .unwrap_or(0.0);
        assert!(a_bord >= 100.0);
        let cuve = etat.stock("carburant");
        let centrale = etat.centrale.stock_total_kg();
        jouer(
            &mut etat,
            &Action::DechargerObjet {
                flotte: 0,
                objet: "carburant".into(),
                quantite: 100.0,
                position: None,
            },
            t,
        )
        .expect("déchargé");
        assert!((etat.stock("carburant") - cuve - 100.0).abs() < 1e-6);
        assert!((etat.centrale.stock_total_kg() - centrale).abs() < 1e-6);
        let reste = etat.flottes[0]
            .soute
            .get("carburant")
            .copied()
            .unwrap_or(0.0);
        assert!((a_bord - 100.0 - reste).abs() < 1e-6);
        // Puis on le recharge, de la Cuve au Réservoir.
        jouer(
            &mut etat,
            &Action::ChargerSoute {
                flotte: 0,
                objet: "carburant".into(),
                quantite: 100.0,
                position: None,
            },
            t,
        )
        .expect("rechargé");
        assert!((etat.flottes[0].soute["carburant"] - a_bord).abs() < 1e-6);
        // Pas plus qu'à bord.
        let trop = Action::DechargerObjet {
            flotte: 0,
            objet: "carburant".into(),
            quantite: a_bord + 1.0,
            position: None,
        };
        assert_eq!(jouer(&mut etat, &trop, t), Err(Refus::ObjetAbsent));
        let _ = d;
    }
}

#[cfg(test)]
mod renommer_un_vaisseau {
    use super::*;

    /// D1197 : on renomme un véhicule ; un nom vide lui rend celui de son modèle ; pas plus de 24 caractères.
    #[test]
    fn on_renomme_un_vehicule() {
        let (mut etat, t) = prise_en_main_jouee("teide", 1_797_206_400).expect("jouée");
        let renommer = |nom: &str| Action::RenommerVaisseau {
            flotte: 0,
            position: 0,
            nom: nom.into(),
        };
        jouer(&mut etat, &renommer("  Renard roux "), t).expect("renommé");
        assert_eq!(
            etat.flottes[0].vaisseaux[0].nom.as_deref(),
            Some("Renard roux")
        );
        assert_eq!(
            jouer(&mut etat, &renommer(&"x".repeat(NOM_VAISSEAU_MAX + 1)), t),
            Err(Refus::DemandeInvalide)
        );
        jouer(&mut etat, &renommer(""), t).expect("nom effacé");
        assert_eq!(etat.flottes[0].vaisseaux[0].nom, None);
    }
}

#[cfg(test)]
mod raffinerie_lente_sur_les_roches {
    use super::*;

    /// D1197 : la Raffinerie traite une roche brute à `part_roches` de son débit, le minerai brut à plein.
    #[test]
    fn la_roche_brute_se_raffine_lentement() {
        let mesure = |objet: &str| {
            let (mut etat, t) = prise_en_main_jouee("teide", 1_797_206_400).expect("jouée");
            etat.ajouter(objet, 1000.0);
            let charger = Action::Charger {
                batiment: IdBatiment::Raffinerie,
                objet: objet.into(),
                quantite: 1000.0,
            };
            jouer(&mut etat, &charger, t).expect("chargé");
            let cle = cle_dans(IdBatiment::Raffinerie, objet);
            let avant = etat.stock(&cle);
            temps::avancer(&mut etat, t + 3600);
            avant - etat.stock(&cle)
        };
        let d = crate::donnees::donnees_de("teide");
        let roche = mesure("roche_brute");
        let minerai = mesure("minerai_brut");
        assert!(roche > 0.0);
        assert!((roche / minerai - d.production.raffinerie.part_roches).abs() < 0.02);
        // Une tonne de roche brute demande plus d'une demi-journée au niveau d'arrivée.
        assert!(1000.0 / roche > 12.0);
    }
}

#[cfg(test)]
mod decharger_en_surcharge {
    use super::*;

    /// D1450 : on décharge toujours, même au-delà de la limite de l'Entrepôt : il passe en surcharge, son état et celui de la
    /// colonie baissent ; le carburant reste dans la Cuve du véhicule.
    #[test]
    fn on_decharge_meme_quand_l_entrepot_deborde() {
        let (mut etat, t) = prise_en_main_jouee("teide", 1_797_206_400).expect("jouée");
        let d = etat.donnees();
        let plein = limite_entrepot_kg(d, &etat) - etat.poids_entrepot_kg(d);
        etat.ajouter("ferraille", (plein / d.poids_kg("ferraille")).floor());
        let avant = crate::bilan::calculer(&etat);
        let essence = etat.flottes[0].liquides_kg(d);
        assert!(essence > 0.0);
        etat.flottes[0].soute.insert("ferraille".into(), 300.0);
        jouer(&mut etat, &Action::Decharger { flotte: 0 }, t).expect("déchargé");
        assert!(etat.poids_entrepot_kg(d) > limite_entrepot_kg(d, &etat));
        assert_eq!(etat.flottes[0].liquides_kg(d), essence);
        let apres = crate::bilan::calculer(&etat);
        assert!(apres.entrepot_surcharge_pct > avant.entrepot_surcharge_pct);
        assert!(apres.etat_base_pct < avant.etat_base_pct);
        // Objet par objet aussi ; un achat, lui, attend de la place.
        etat.flottes[0].soute.insert("ferraille".into(), 10.0);
        let un = Action::DechargerObjet {
            flotte: 0,
            objet: "ferraille".into(),
            quantite: 10.0,
            position: None,
        };
        jouer(&mut etat, &un, t).expect("déchargé");
        assert_eq!(
            place_commande(d, &etat, &[("ferraille", 1.0)]),
            Err(Refus::EntrepotPlein)
        );
    }

    /// D1450 : le carburant est dans la Cuve : sans elle, pas de contenance, et le véhicule ne part pas ; améliorée, elle
    /// contient plus.
    #[test]
    fn la_cuve_porte_le_carburant() {
        let d = crate::donnees::donnees();
        let mut fox = Vaisseau::d_usine(d, "buggy");
        assert!(fox.complet(d));
        assert_eq!(fox.reservoir_max_kg(d), 500.0);
        fox.niveaux.insert(crate::flottes::CUVE.into(), 2);
        assert!(fox.reservoir_max_kg(d) > 500.0);
        fox.equipements.retain(|e| e != crate::flottes::CUVE);
        assert_eq!(fox.reservoir_max_kg(d), 0.0);
        assert!(!fox.complet(d));
    }
}

#[cfg(test)]
mod surcharge_au_quai {
    use super::*;

    /// D1197, D1438 : on surcharge la soute jusqu'à une limite ; la flotte part quand même, moins vite ; allégée, elle va
    /// comme pleine.
    #[test]
    fn une_flotte_surchargee_va_moins_vite() {
        let (mut etat, t) = prise_en_main_jouee("teide", 1_797_206_400).expect("jouée");
        let d = etat.donnees();
        let place = etat.flottes[0].soute_max_kg(d) - etat.flottes[0].fret_kg(d);
        let n = (place / d.poids_kg("ferrite")).floor() + 10.0;
        etat.ajouter("ferrite", n);
        let charger = Action::ChargerSoute {
            flotte: 0,
            objet: "ferrite".into(),
            quantite: n,
            position: None,
        };
        jouer(&mut etat, &charger, t).expect("surchargée");
        assert_eq!(etat.flottes[0].surcharge_pct(d), 10.0);
        assert_eq!(etat.flottes[0].depart_possible(d), Ok(()));
        let lente = etat.flottes[0].vitesse_route_kmh(d);
        let alleger = Action::DechargerObjet {
            flotte: 0,
            objet: "ferrite".into(),
            quantite: 10.0,
            position: None,
        };
        jouer(&mut etat, &alleger, t).expect("allégée");
        assert_eq!(etat.flottes[0].surcharge_pct(d), 0.0);
        let pleine = etat.flottes[0].vitesse_route_kmh(d);
        assert!((lente - 0.9 * pleine).abs() < 0.05, "{lente} {pleine}");
        // Au-delà de la limite, refusé.
        let trop =
            etat.flottes[0].soute_max_kg(d) * (2.0 + d.flottes.regles.surcharge_soute_pct / 100.0);
        etat.ajouter("ferrite", trop);
        let charger = Action::ChargerSoute {
            flotte: 0,
            objet: "ferrite".into(),
            quantite: trop.floor(),
            position: None,
        };
        assert_eq!(jouer(&mut etat, &charger, t), Err(Refus::SoutePleine));
    }

    /// D1438 : une flotte pleine ramasse quand même, en surcharge ; le Réservoir ne déborde pas ; puis on jette ce qu'on
    /// veut, à la quantité voulue, sauf ce qui ne se perd jamais.
    #[test]
    fn pleine_elle_ramasse_puis_on_jette() {
        let (mut etat, t) = prise_en_main_jouee("teide", 1_797_206_400).expect("jouée");
        let d = etat.donnees();
        let ici = etat.position(d);
        let loin = [ici[0] + 200.0, ici[1] + 200.0];
        let f = &mut etat.flottes[0];
        f.position = loin;
        let place = f.soute_max_kg(d) - f.fret_kg(d);
        *f.soute.entry("ferrite".into()).or_insert(0.0) += place / d.poids_kg("ferrite");
        let point = |contenu: &[(&str, f64)]| crate::interet::PointInteret {
            prive: false,
            quete: None,
            course: None,
            entame: None,
            numero: 1,
            sorte: "conteneur".into(),
            point: loin,
            equipier: String::new(),
            expire: t + 1_000,
            repere: t,
            contenu: contenu.iter().map(|(o, q)| (o.to_string(), *q)).collect(),
            tempete: None,
        };
        recuperer_dans(
            d,
            &mut etat,
            0,
            &point(&[("teidite", 5.0), ("carburant", 1e6)]),
        )
        .expect("ramassé en surcharge");
        let f = &etat.flottes[0];
        assert!(f.surcharge_pct(d) >= 10.0);
        assert!((f.liquides_kg(d) - f.reservoir_max_kg(d)).abs() < 1e-3);
        assert_eq!(f.depart_possible(d), Ok(()));
        // Rien d'autre que du liquide, Réservoir plein : le point reste là.
        let seul = recuperer_dans(d, &mut etat, 0, &point(&[("carburant", 10.0)]));
        assert_eq!(seul, Err(Refus::ReservoirPlein));
        let jeter = |objet: &str, quantite: f64| Action::JeterObjet {
            flotte: 0,
            objet: objet.into(),
            quantite,
            position: Some(0),
        };
        let avant = etat.flottes[0].soute["ferrite"];
        jouer(&mut etat, &jeter("ferrite", 6.0), t).expect("jeté");
        assert!((etat.flottes[0].soute["ferrite"] - (avant - 6.0)).abs() < 1e-6);
        assert_eq!(etat.flottes[0].surcharge_pct(d), 0.0);
        assert_eq!(
            jouer(&mut etat, &jeter("ferrite", 1e6), t),
            Err(Refus::ObjetAbsent)
        );
        etat.flottes[0].soute.insert("survivant".into(), 1.0);
        assert_eq!(
            jouer(&mut etat, &jeter("survivant", 1.0), t),
            Err(Refus::DemandeInvalide)
        );
    }
}
