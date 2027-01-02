//! Les raisons d’un refus : ce que le jeu répond quand une action est impossible.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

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
    /// D2052 : le colon est en vacances : il rentre d'abord.
    EnVacances,
    /// D2052 : rentré depuis trop peu de temps pour repartir.
    VacancesTropTot,
    /// D2052 : toutes les flottes rentrent avant.
    FlottesDehors,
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
    /// D1792 : ses tourelles n'ont aucune munition à tirer.
    SansMunitions,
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
    /// D2035 : ses véhicules volants ne peuvent pas porter tous les autres : elle roule, et aucun chemin n'y mène.
    TropAPorter,
    /// D2035 : elle porte un colis : elle ne va qu'à sa gare (D959).
    ColisABord,
    /// D2032 : aucune route n’évite le groupe de l’Essaim repéré.
    AucunDetour,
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
    /// D2045 : un colon en propose au Comptoir : l'État n'en vend plus.
    AuComptoir,
    /// Au Comptoir, un prix sans rapport avec ce que vaut l'objet.
    PrixHorsBornes,
    /// D645 : trop d'annonces au Comptoir en même temps.
    TropDAnnonces,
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
    /// D2080 : cette ligne du Périmètre n'est pas encore ouverte : trop loin de la colonie.
    LigneFermee,
    /// D2080 : aucune tuile de cette ligne n'a de place pour une tourelle.
    SansSocle,
    /// D2089 : un terrier de l'Essaim tient encore cette mine.
    Terrier,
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
