//! Le journal du Canal Radio (D610) : ce qui arrive à la base, noté à l'heure où ça arrive, même
//! quand le joueur n'est pas là. Le Canal Radio le relit à chaque ouverture du jeu.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::etat::{Commande, EtatBase};

/// Les derniers messages gardés.
pub const MESSAGES_MAX: usize = 50;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Evenement {
    /// Un cargo est arrivé : vente payée, achat livré, ou réparation de Repair.
    Cargo { commande: Commande },
    /// Une flotte est arrivée là où on l'envoyait (rentrée d'un saut : à la base).
    FlotteArrivee { flotte: usize },
    /// La marée a coupé la route de la flotte (D695) : arrêtée au bord de l'eau, ou prise dedans.
    RouteCoupee { flotte: usize, prise: bool },
    /// La mer a changé et recouvert la flotte arrêtée (D695) : prise jusqu'à `liberation`.
    PriseParLaMaree {
        flotte: usize,
        #[ts(type = "number")]
        liberation: i64,
    },
    /// Un combat contre une ruche (D603, D606).
    Combat {
        flotte: usize,
        ruche: usize,
        ruche_detruite: bool,
        flotte_detruite: bool,
    },
    /// D1420 : une flotte s'est battue contre une horde en marche (attaquée par elle, ou l'attendant sur son chemin).
    RencontreHorde {
        flotte: usize,
        elle_attaque: bool,
        tuees: usize,
        reste: usize,
        flotte_detruite: bool,
        /// D1426 : la biomasse ramassée.
        #[serde(default)]
        biomasse_kg: f64,
        /// D2032 : un petit groupe qui rôdait.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        #[ts(as = "Option<bool>", optional)]
        maraude: bool,
    },
    /// D1537 : un imprévu, la réponse du joueur, et ce qui est arrivé.
    Incident {
        id: String,
        option: String,
        issue: usize,
        /// Gagnés, moins ce que la réponse a coûté.
        #[ts(type = "number")]
        tx: i64,
    },
    /// D1588 : la horde d'un nid réveillé par la toxine est passée ; le bastion qu'il pressait souffle.
    NidReveille {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        mission: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        bastion: Option<usize>,
        repoussee: bool,
    },
    /// Une vague de l'Essaim est arrivée sur la base (D607).
    Vague {
        repoussee: bool,
        degats_pct: f64,
        /// Les bâtiments que la horde a pris (D694).
        #[serde(default)]
        corrompus: Vec<crate::types::IdBatiment>,
        /// D1426 : la biomasse des unités tuées, entrée à l'Entrepôt.
        #[serde(default)]
        biomasse_kg: f64,
    },
    /// La ruche d'une vague est tombée avant son arrivée : la vague n'a pas eu lieu.
    VagueArretee { ruche: usize },
    /// D2089 : le terrier de cette ligne de l'Excavation est vidé : sa mine est ouverte.
    MineOuverte { ligne: usize },
    /// Les bots d'une autre planète ont intercepté la flotte à l'approche (D599).
    Interception { flotte: usize, ville: String },
    /// L'équipage a rejoint la colonie (D609).
    Equipage,
    /// La saison a changé sur la planète (D632).
    Saison { saison: crate::saisons::Saison },
    /// Un ver des sables a surgi sous la flotte et l'a attrapée (D820) : véhicules à 0 %, soute perdue, retour à la base.
    VerAttaque { flotte: usize },
    /// Un ver a surgi et chassé la flotte, qui l'a semé (D820).
    VerSeme { flotte: usize },
    /// Tempête solaire sur la planète (D815) : des feux partout jusqu'à `fin`, puis une pluie.
    TempeteSolaire {
        #[ts(type = "number")]
        fin: i64,
    },
    /// Mortier Mucus (D814, retiré) : plus noté ; gardé pour relire les anciens journaux.
    MortierMucus {
        #[ts(type = "number")]
        fin: i64,
        perte_pct: f64,
    },
    /// D917 : le stockage d'un bâtiment atteint 90 % de sa capacité.
    StockagePresquePlein {
        batiment: crate::types::IdBatiment,
        pct: f64,
    },
    /// Blackout à la Capitale (D811) : radars aveugles jusqu'à `fin` ; `abonne` si la base était branchée
    /// à l'électricité ou au gaz (son abonnement continue de la fournir, Q-K86).
    Blackout {
        #[ts(type = "number")]
        fin: i64,
        abonne: bool,
    },
    /// D1130 (Preda, 16/12, Q-K86 : « si cause météo, Blackout annoncé la veille ») : l'orage de demain fera tomber
    /// les réseaux de la Capitale de `debut` à `fin`.
    BlackoutAnnonce {
        #[ts(type = "number")]
        debut: i64,
        #[ts(type = "number")]
        fin: i64,
    },
    /// La facture du jour d'un réseau de la Capitale (D860) : ce qui a été consommé et ce qu'il coûte (taxe
    /// comprise), le trop-perçu rendu sur l'avance de la veille, l'avance du jour qui vient. `coupe` : le
    /// colon n'avait pas de quoi payer l'avance, le réseau est coupé ; `fin` : l'abonnement a pris fin.
    /// D876 : le colon atteint le palier voté au Parlement et sort du programme d'aide aux nouveaux de la
    /// Capitale ; l'électricité et l'eau offertes s'arrêtent à `fin`.
    FinAideNouveaux {
        #[ts(type = "number")]
        fin: i64,
        points: u32,
    },
    FactureReseau {
        reseau: String,
        conso: f64,
        #[ts(type = "number")]
        cout_tx: i64,
        #[ts(type = "number")]
        rendu_tx: i64,
        #[ts(type = "number")]
        avance_tx: i64,
        coupe: bool,
        fin: bool,
    },
    /// D864 : la Capitale sert d'abord ses bastions ; ce réseau ne reçoit plus que `pct` % de ce qu'il demande.
    Delestage { reseau: String, pct: f64 },
    /// De l'eau chargée gratuitement dans une Métropole pendant la Tempête solaire (D827).
    EauChargee { litres: f64 },
    /// Un feu de la Tempête solaire éteint par une flotte, ou un brasier entier (D827).
    FeuEteint { brasier: bool },
    /// D1139 : la réputation a changé (une tâche accomplie, ou une prise au casier).
    Reputation {
        motif: String,
        #[ts(type = "number")]
        points: i64,
    },
    /// Des survivants déposés dans une Métropole (D636), et la prime payée.
    Survivants {
        nombre: u32,
        #[ts(type = "number")]
        prime_tx: i64,
    },
    /// D2074 : le délai est passé : un transport de l'État a repris les survivants à bord de cette flotte.
    SurvivantsRepris { flotte: usize, nombre: u32 },
    /// Un événement public commence (D636) : crash, attaque de l'Essaim, pluie de météorites.
    Annonce {
        sorte: String,
        point: crate::donnees::Point,
    },
    /// D2053 : une étape de la quête de métier est faite, sa prime est due par le Trésor.
    QueteLigue {
        ligue: crate::types::Ligue,
        etape: String,
        #[ts(type = "number")]
        tx: i64,
        #[serde(default)]
        objets: std::collections::BTreeMap<String, f64>,
    },
    /// D1871 : une étape de quête commence, son point est sur la carte ; sans étape, la quête est finie.
    Quete {
        quete: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        etape: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        point: Option<crate::donnees::Point>,
    },
    /// Un nid de l'Essaim a éclos sans être détruit (D639) ; `menace` : près de la base, la vague
    /// arrive plus tôt.
    Eclosion {
        point: crate::donnees::Point,
        menace: bool,
    },
    /// Une inspection de la Capitale à l'arrivée d'une flotte en ville (D640) : ce qui a été saisi,
    /// et l'amende (rien si la soute était en règle).
    Inspection {
        flotte: usize,
        saisi: std::collections::BTreeMap<String, f64>,
        #[ts(type = "number")]
        amende_tx: i64,
    },
    /// Une annonce du Comptoir achetée par un autre colon : ce qu'il reste, taxe payée (D645).
    VenteComptoir {
        objet: String,
        quantite: f64,
        #[ts(type = "number")]
        net_tx: i64,
        acheteur: String,
    },
    /// D1460 : des rations livrées à une garnison de l'État, et ce que le Trésor en a payé.
    RationsGarnison {
        structure: String,
        rations: f64,
        #[ts(type = "number")]
        tx: i64,
    },
    /// D1821 : sa salve sur une structure de l'État d'une autre planète (`superviseur:1`, `infra:x`…).
    StructureFrappee {
        planete: String,
        structure: String,
        issue: crate::frappes::IssueFrappe,
    },
    /// D1820 : des missiles contre-mesure posés sur une structure de l'État, et ce que le Trésor en a payé.
    ContremesuresPosees {
        structure: String,
        nombre: usize,
        #[ts(type = "number")]
        tx: i64,
    },
    /// D1461 : un colon a acheté à ma station marchande : ce qu'il me reste, taxe payée, dans la monnaie de mon prix.
    VenteStation {
        objet: String,
        quantite: f64,
        #[ts(type = "number")]
        net: i64,
        monnaie: String,
        acheteur: String,
    },
    /// Le drone d'espionnage est revenu avec son rapport (D648).
    Espionnage { cible: String },
    /// Un drone d'espionnage repéré au-dessus de la base, et d'où il venait (D648).
    DroneRepere { de: String },
    /// Le drone d'exploration a trouvé un gisement (D648).
    Exploration { roche: String, distance_km: f64 },
    /// Un versement du Trésor de la planète : la prime Support (D804). Les aides de l'Ambassade
    /// (D650, retirées par D824) ont laissé ce nom dans les anciens journaux.
    AidePublique {
        aide: String,
        #[ts(type = "number")]
        tx: i64,
    },
    /// D1362 : un but du carnet de colonie atteint, et l'aide au développement que la Capitale verse.
    AideDeveloppement {
        but: String,
        #[ts(type = "number")]
        tx: i64,
        objets: std::collections::BTreeMap<String, f64>,
    },
    /// Une livraison à un bastion du front (D861) : entrée au dépôt à `arrivee` (tout de suite si le colon l'a portée).
    Ravitaillement {
        bastion: usize,
        voie: crate::front::Voie,
        munitions_kg: f64,
        carburant_kg: f64,
        plaques: f64,
        #[ts(type = "number")]
        arrivee: i64,
        /// D862 : le coût d'acheminement payé au Superviseur.
        #[serde(default)]
        #[ts(type = "number")]
        acheminement_tx: i64,
    },
    /// D1115 : des unités de la flotte (escouades de Prédaciens) sont mortes au combat ; `vidée` : il n'en reste rien.
    UnitesMortes {
        flotte: usize,
        n: usize,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        videe: bool,
    },
    /// D1428, D1431 : `n` unités de la flotte marchent sans ration : moins vite, et leur état baisse.
    Affamees { flotte: usize, n: usize },
    /// D1433 : une série de la Cuisine est finie, ses rations sont à l'Entrepôt.
    RationsPretes { ligne: usize, objet: String, n: u32 },
    /// D1433 : des denrées de l'Entrepôt ont péri : elles sont devenues du compost.
    DenreesPerimees { objet: String, kg: f64 },
    /// D862 : une flotte armée a nettoyé un bastion infecté. D1113 : `manque`, elle a perdu le combat contre l'infection.
    Nettoyage {
        flotte: usize,
        bastion: usize,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        manque: bool,
    },
    /// D1127 : une flotte a désinfecté une structure d'État (`superviseur:N`, `metropole:ID`, `capitale`) ;
    /// `manque` : elle a perdu le combat contre la horde en soutien.
    Desinfection {
        flotte: usize,
        structure: String,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        manque: bool,
        /// D1181 : la part de l'infection que la flotte a enlevée, et ce qu'il en reste (points, de 0 à 100).
        #[serde(default)]
        enleve_pct: f64,
        #[serde(default)]
        reste_pct: f64,
    },
    /// D1181 : la part de la prime de désinfection d'une structure (partagée selon l'infection enlevée), versée par le
    /// Trésor quand elle est désinfectée.
    PrimeDesinfection {
        structure: String,
        part_pct: f64,
        #[ts(type = "number")]
        tx: i64,
    },
    /// D1873, D1874, D1876 : un filon extrait, un convoi ravitaillé, une réparation pour l'État.
    Ouvrage {
        flotte: usize,
        sorte: String,
        contenu: std::collections::BTreeMap<String, f64>,
        #[ts(type = "number")]
        prime_tx: i64,
    },
    /// D1875 : le véhicule du fugitif est tombé à 0 % ; perdu, il file toujours.
    Fugitif { flotte: usize, gagne: bool },
    /// D1875 : le fugitif livré, contre la prime.
    FugitifLivre {
        #[ts(type = "number")]
        prime_tx: i64,
    },
    /// D1877 : un médicament livré à temps à ce lieu de l'État, contre la prime ; ou trop tard.
    Course {
        flotte: usize,
        structure: String,
        livre: bool,
        #[ts(type = "number")]
        prime_tx: i64,
    },
    /// D1186 : une flotte a attaqué un camp de bandits de ce niveau ; perdu, le camp reste là.
    Bandits {
        flotte: usize,
        niveau: usize,
        gagne: bool,
    },
    /// La prime du Trésor pour une livraison au front (D861), versée par le serveur.
    PrimeFront {
        bastion: usize,
        #[ts(type = "number")]
        tx: i64,
        #[ts(type = "number")]
        civisme: i64,
    },
    /// D1427 : des plaques données ou posées par un Réparateur sur une structure d'État : leur civisme.
    CivismePlaques {
        plaques: f64,
        #[ts(type = "number")]
        civisme: i64,
    },
    /// LePlein a fait le plein de la Centrale (D644).
    PleinAutomatique { objet: String, quantite: f64 },
    /// Un cadeau offert au Tiki Bar à un autre colon (D642).
    CadeauOffert { cadeau: String, a: String },
    /// Un cadeau reçu d'un autre colon (D642).
    CadeauRecu { cadeau: String, de: String },
    /// D1747 : un allié a laissé un dépôt au Quai.
    DepotRecu { de: String, kg: f64 },
    /// D1747 : ce que `par` n'a pas gardé de ton dépôt est rentré : refusé, ou resté sans réponse.
    DepotRendu { par: String, kg: f64, refuse: bool },
    /// Un haut fait obtenu (D641). D1740 : `niveau`, le métal d'un badge à paliers (1 bronze, 2 argent, 3 or ; 0 : sans).
    HautFait {
        id: String,
        #[serde(default)]
        niveau: u8,
    },
    /// Une flotte a découvert un camp de marché noir en passant (D638).
    CampDecouvert {
        flotte: usize,
        point: crate::donnees::Point,
    },
    /// Le camp dénoncé à la Capitale, et la prime reçue (D638).
    CampDenonce {
        #[ts(type = "number")]
        prime_tx: i64,
    },
    /// Les forces de l'ordre ont trouvé des flottes au camp : l'amende, et ces flottes tombées à 0 %,
    /// leur cargaison perdue (D638, D656).
    Amende {
        #[ts(type = "number")]
        amende_tx: i64,
        #[serde(default)]
        flottes: u32,
    },
    /// La Capitale mobilise ses flottes contre un camp dénoncé (D656) : le Canal Radio le dit à
    /// demi-mot, à tous les colons de la planète, sans dire où.
    Mobilisation,
    /// La Capitale a inspecté la base (D657, D658) : la contrebande saisie, les déchets qui manquent,
    /// et l'amende (rien si tout était en règle).
    InspectionBase {
        saisi: std::collections::BTreeMap<String, f64>,
        manque_kg: f64,
        #[ts(type = "number")]
        amende_tx: i64,
    },
    /// La police de Teide prend une flotte en chasse (D672).
    PoliceEnChasse { flotte: usize },
    /// Un colon d'une autre planète a raidé la base (D685) : l'état qui lui reste, ce qu'il a pillé.
    RaidSubi {
        attaquant: String,
        base_pct: f64,
        pille_kg: f64,
        /// D1426 : les débris de sa flotte, entrés à l'Entrepôt.
        #[serde(default)]
        debris_kg: f64,
    },
    /// D959 : une flotte a déposé son colis en gare.
    ColisDepose { flotte: usize, gare: String },
    /// D959 : la flotte qui portait un colis est tombée en route : il est perdu.
    ColisPerdu { flotte: usize },
    /// D1866 : un colis attend ce colon en gare, jusqu'à `limite`. `de` : l'expéditeur, si ce n'est pas lui.
    ColisArrive {
        gare: String,
        #[ts(type = "number")]
        limite: i64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        de: Option<String>,
    },
    /// D1865 : l'argent confié à un Trader est revenu.
    PlacementFini {
        trader: String,
        #[ts(type = "number")]
        montant_tx: i64,
        #[ts(type = "number")]
        rendu_tx: i64,
    },
    /// D1859 : le train rentre de tournée : ses livraisons, celles à l'heure, celles perdues en route, sa paie.
    TourneeFinie {
        livrees: u32,
        a_l_heure: u32,
        perdues: u32,
        #[ts(type = "number")]
        paie_tx: i64,
    },
    /// D1479 : le train du Logistic a été attaqué par un pilleur.
    TrainAttaque {
        pilleur: String,
        pille: bool,
        flotte_detruite: bool,
    },
    /// D952 : une flotte a attaqué le train d'un Logistic : pillé ou non, ce qu'elle emporte, à 0 % ou non.
    TrainPille {
        flotte: usize,
        logistic: String,
        pille: bool,
        pille_kg: f64,
        flotte_detruite: bool,
    },
    /// D1180 : une flotte a attaqué une colonie abandonnée de sa planète : son état après, le pillage, détruite ou non.
    AbandonneeAttaquee {
        flotte: usize,
        cible: String,
        base_pct: f64,
        pille_kg: f64,
        flotte_detruite: bool,
        detruite: bool,
        /// D1188 : les débris pillés en plus en la détruisant (kg).
        #[serde(default)]
        debris_kg: f64,
    },
    /// D1180 : la colonie détruite pendant l'absence du colon est réinstallée à son retour.
    Reinstallee {
        #[ts(type = "number")]
        perdue_le: i64,
    },
    /// D2050 : la colonie a quitté une planète perdue (`depuis`) pour celle-ci.
    Exode { depuis: String },
    /// Une flotte revient de son raid (D685) : pillage, flotte à 0 %, prime touchée (D673).
    RaidMene {
        flotte: usize,
        cible: String,
        pille_kg: f64,
        flotte_detruite: bool,
        #[ts(type = "number")]
        prime_tx: i64,
        /// D1135 : l'heure où la flotte chargée sera de retour à son escale.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional, type = "number")]
        retour: Option<i64>,
    },
    /// Effort de Guerre (D699) : le raid a pris un drapeau ; il voyage dans la soute jusqu'à la base.
    DrapeauPris {
        flotte: usize,
        colon: String,
        cible: String,
    },
    /// Effort de Guerre (D800) : la planète du colon a gagné la semaine ; ses bonus commencent.
    Victoire {
        #[ts(type = "number")]
        semaine: i64,
    },
    /// Effort de Guerre (D699) : un pillard a emporté un drapeau de la base.
    DrapeauVole { par: String, colon: String },
    /// Effort de Guerre (D699) : la flotte est rentrée, ses drapeaux sont à la base.
    DrapeauxDeposes { flotte: usize, n: u32 },
    /// Effort de Guerre (D699) : la flotte qui portait des drapeaux est tombée ; ils rentrent chez
    /// leurs colons.
    DrapeauxPerdus { flotte: usize, n: u32 },
    /// Arrivée, la flotte a trouvé la base hors d'atteinte (sécurisée, protégée) : pas de combat.
    RaidAnnule { flotte: usize, cible: String },
    /// D980 (Preda, R11) : arrivée après la minute du train sur une base tombée, la flotte trouve les forces de
    /// sécurité de la planète : elles la mettent à 0 %.
    RaidRepousse { flotte: usize, cible: String },
    /// D1804 : sa salve sur une colonie d'une autre planète : missiles tirés, interceptés, PV ôtés au bouclier, points ôtés
    /// aux flottes en renfort.
    FrappeMenee {
        base: String,
        sur: crate::frappes::CibleFrappe,
        issue: crate::frappes::IssueFrappe,
    },
    /// D1804 : un Raider a tiré sur sa colonie, ou sur la flotte qu'il a en renfort à `base`.
    FrappeSubie {
        attaquant: String,
        base: String,
        sur: crate::frappes::CibleFrappe,
        issue: crate::frappes::IssueFrappe,
        #[serde(default)]
        renfort: bool,
        /// D1817 : son système contre-mesure y a tiré ses derniers missiles.
        #[serde(default)]
        a_sec: bool,
    },
    /// D1844 : sa salve n'a rien trouvé à frapper : la cible (une colonie, ou `couvee:3`) était à l'abri, sans bouclier ou
    /// partie.
    TirPerdu {
        planete: String,
        cible: String,
        n: usize,
    },
    /// D1844 : sa salve sur une couvée de sa planète, et la santé qu'elle lui a ôtée (points, de 0 à 100).
    CouveeFrappee {
        ruche: usize,
        n: usize,
        generation: u8,
        pct: f64,
    },
    /// D1845 : ce qu'a fait sa salve courte distance : des missiles abattus, des points d'état ôtés à la flotte de `nom`, ou
    /// des unités d'une horde tuées ; ce qu'il en reste, et la prime de sa ligue.
    TirCourt {
        contre: crate::tirs::ContreTir,
        nom: String,
        n: usize,
        generation: u8,
        touches: f64,
        reste: f64,
        #[ts(type = "number")]
        tx: i64,
    },
    /// D1845 : un Support a abattu des missiles de sa salve en route.
    MissilesAbattus {
        par: String,
        planete: String,
        cible: String,
        abattus: usize,
        reste: usize,
    },
    /// D1845 : un Support a frappé sa flotte en route, sur une autre planète.
    FlotteFrappee {
        par: String,
        flotte: usize,
        n: usize,
        points: f64,
    },
    /// D1845 : un Support a arrêté toute une salve qui venait sur sa colonie.
    SalveArretee {
        attaquant: String,
        par: String,
        n: usize,
    },
    /// D1810 : la ligue Support paie les points ôtés à un pillard par une flotte en renfort.
    PrimeDefense {
        base: String,
        pillard: String,
        points: f64,
        #[ts(type = "number")]
        tx: i64,
        /// D1824 : dont les réparations de ses véhicules.
        #[serde(default)]
        #[ts(type = "number")]
        soin: i64,
    },
    /// D1813 : la Capitale paie le soutien d'un Support à un bastion attaqué.
    PrimeBastion {
        bastion: String,
        #[ts(type = "number")]
        tx: i64,
        /// Dont les réparations de ses véhicules.
        #[ts(type = "number")]
        soin: i64,
    },
    /// D1830 : l'éclaireur `flotte` a observé cette colonie d'une autre planète ; il rentre.
    Reconnaissance {
        flotte: usize,
        base: String,
        planete: String,
    },
    /// D1830 : la colonie a vu un éclaireur de cette base l'observer.
    Observee { par: String },
    /// D1829 : le colon a maintenant tant d'étoiles à l'opération de la semaine ; les nouvelles sont payées.
    EtoileOperation {
        etoiles: usize,
        #[ts(type = "number")]
        tx: i64,
    },
    /// D1814 : cette flotte du Logistic a dépanné celle de `base`.
    DepannageMene {
        flotte: usize,
        base: String,
        fait: crate::depannages::Depannage,
    },
    /// D1814 : un Logistic a dépanné cette flotte.
    DepannageRecu {
        flotte: usize,
        logistic: String,
        fait: crate::depannages::Depannage,
    },
    /// D1862 : la flotte d'un Support a défendu le train d'un Logistic ; ce que sa ligue lui verse.
    EscorteAttaquee {
        flotte: usize,
        logistic: String,
        pilleur: String,
        pille: bool,
        detruite: bool,
        #[ts(type = "number")]
        prime_tx: i64,
    },
    /// D1862 : l'escorte est rentrée ; la part de la tournée qu'elle a touchée.
    EscorteFinie {
        flotte: usize,
        logistic: String,
        #[ts(type = "number")]
        tx: i64,
    },
    /// D1861 : le Logistic a remis en état une flotte de ce client.
    EntretienMene {
        base: String,
        fait: crate::depannages::Depannage,
    },
    /// D1861 : le Logistic du contrat a remis cette flotte en état.
    EntretienRecu {
        flotte: usize,
        logistic: String,
        fait: crate::depannages::Depannage,
    },
    /// D1805 : la flotte a pillé une mine d'une autre planète.
    MinePillee {
        flotte: usize,
        mine: String,
        objet: String,
        kg: f64,
    },
    /// D988 : une recherche est finie.
    RechercheFinie { recherche: String },
    /// D1651 : un étage est ouvert : ce que le mécha n'avait pas remonté est donné, en kg.
    EtageOuvert {
        m: u32,
        reste: BTreeMap<String, f64>,
    },
    /// D1625 : tous les matériaux de la prochaine amélioration de ce bâtiment sont de côté.
    PreparationFinie { batiment: crate::types::IdBatiment },
    /// D1627 : un objet sort pour la première fois du Constructeur, ou une fusion atteint un palier.
    PremiereSortie { objet: String },
    /// D986 : une location est finie (les ROBX loués ont quitté la Foreuse).
    LocationFinie {
        loue: crate::locations::Loue,
        nombre: u32,
    },
    /// D985 : un prêt est entièrement remboursé.
    PretRembourse {
        preteur: String,
        #[ts(type = "number")]
        capital_tx: i64,
    },
    /// D985 : un Trader reçoit ce que ses emprunteurs lui ont remboursé.
    RemboursementsRecus {
        #[ts(type = "number")]
        tx: i64,
    },
    /// D1447 : l'emprunteur d'un Trader est inactif : l'assurance lui rend le capital qui manquait.
    AssurancePret {
        #[ts(type = "number")]
        tx: i64,
    },
    /// D1101 : un ticket de PredaMillion a gagné (rang 0 : le premier).
    LoterieGagnee {
        rang: u8,
        #[ts(type = "number")]
        tx: i64,
    },
    /// Une flotte a coupé la route d'un pillard (D688) : pillard à 0 % ou non, flotte à 0 %, prime.
    InterceptionMenee {
        flotte: usize,
        pillard: String,
        pillard_detruit: bool,
        flotte_detruite: bool,
        #[ts(type = "number")]
        prime_tx: i64,
        /// D1810 : la prime de la ligue Support, réparations comprises (D1824).
        #[serde(default)]
        #[ts(type = "number")]
        prime_ligue_tx: i64,
        /// D1824 : dont ces réparations.
        #[serde(default)]
        #[ts(type = "number")]
        soin_ligue_tx: i64,
        /// D1173 (Q-K216) : le minerai volé repris au pillard abattu sur le chemin du retour, chargé dans la soute.
        #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
        #[ts(as = "Option<BTreeMap<String, f64>>", optional)]
        repris: BTreeMap<String, f64>,
        /// D1831 : le pillard rentrait déjà, chargé.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        #[ts(as = "Option<bool>", optional)]
        charge: bool,
    },
    /// En route vers sa cible, la flotte s'est fait intercepter par un colon d'ici (D688).
    Interceptee {
        flotte: usize,
        intercepteur: String,
        cible: String,
        flotte_detruite: bool,
        /// D1831 : le pillard rentrait déjà, chargé.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        #[ts(as = "Option<bool>", optional)]
        charge: bool,
    },
    /// La flotte a saboté un Superviseur d'une autre planète (D817), laissé à `etat_pct` % ; son globe a
    /// riposté, `riposte_pct` points d'état de moins par véhicule (D822) : elle rentre à son escale.
    Sabotage {
        flotte: usize,
        superviseur: usize,
        etat_pct: u32,
        #[serde(default)]
        riposte_pct: u32,
        /// D829 : une Métropole (`metropole:ID`) ou la Capitale (`capitale`) plutôt qu'un Superviseur.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        cible: Option<String>,
    },
    /// La flotte a fait demi-tour sur la route de son raid (D693) : de retour à son escale à `retour`.
    DemiTour {
        flotte: usize,
        cible: String,
        #[ts(type = "number")]
        retour: i64,
    },
    /// Le pillard que la flotte poursuivait a fait demi-tour à temps : elle ne le rattrapera pas (D693).
    PillardEchappe { flotte: usize, pillard: String },
    /// Son radar de bord (D692, D43) prévient la flotte en route qu'un colon la prend en chasse :
    /// qui, et l'heure de la rencontre.
    Poursuivie {
        flotte: usize,
        intercepteur: String,
        #[ts(type = "number")]
        rencontre: i64,
    },
    /// Le Superviseur qui a repéré un pillard d'une autre planète en route vers la base donne l'alerte
    /// (D605, D808) : lequel (rang sur la carte), qui, d'où, combien de véhicules, l'heure d'arrivée.
    AlerteSuperviseur {
        superviseur: usize,
        pillard: String,
        planete: String,
        vehicules: usize,
        #[ts(type = "number")]
        arrivee: i64,
    },
    /// La flotte en couverture chez un allié a défendu sa base contre un pillard (D689).
    CouvertureCombat {
        flotte: usize,
        base: String,
        attaquant: String,
        /// Le pillard est tombé à 0 %.
        repousse: bool,
        flotte_detruite: bool,
    },
    /// Un colon a coupé la route du pillard qui venait raider la base (D688).
    RaidIntercepte {
        intercepteur: String,
        pillard: String,
        pillard_detruit: bool,
        /// D1831 : le pillard rentrait déjà, chargé.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        #[ts(as = "Option<bool>", optional)]
        charge: bool,
    },
    /// L'issue de la poursuite : semée, ou rattrapée (saisie, amende).
    Poursuite {
        flotte: usize,
        semee: bool,
        saisi: std::collections::BTreeMap<String, f64>,
        #[ts(type = "number")]
        amende_tx: i64,
    },
    /// Le Centre de recyclage a enlevé des déchets, facture à l'appui (D664).
    DechetsEnleves {
        kg: f64,
        #[ts(type = "number")]
        tx: i64,
    },
    /// Le casier effacé au marché noir (D656).
    CasierEfface {
        #[ts(type = "number")]
        tx: i64,
    },
    /// La marée change (D299) : haute d'un côté (`haute`, côté A ou B) ou à l'équilibre ; `maree` : le temps qui
    /// commence (absent dans les messages d'avant les 12 états).
    Maree {
        haute: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        maree: Option<crate::marees::Maree>,
    },
    /// Les Métropoles de la planète publient leurs commandes de la semaine (D289).
    CommandesPubliees {
        #[ts(type = "number")]
        semaine: i64,
    },
    /// Une commande d'une Métropole de la planète est remplie à 80 % (D289).
    CommandeRemplie {
        ville: String,
        objet: String,
        pct: f64,
    },
    /// Un gisement repéré en route par la cartographie (D609).
    Gisement { roche: String, equipier: String },
    /// Un point d'intérêt repéré en route (D611).
    PointInteret {
        sorte: String,
        equipier: String,
        flotte: usize,
        point: crate::donnees::Point,
    },
    /// D1131 : le sol vibre sous la flotte : un ver des sables va surgir derrière elle.
    Vibrations { flotte: usize },
    /// Une flotte arrivée après avoir traversé un danger (D615) : le temps perdu, l'état perdu par véhicule.
    DangerTraverse {
        flotte: usize,
        sorte: String,
        #[ts(type = "number")]
        retard_s: i64,
        degats_pct: f64,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Message {
    #[ts(type = "number")]
    pub instant: i64,
    pub quoi: Evenement,
}

/// Note un événement au journal, à son heure ; les plus anciens s'effacent.
pub fn noter(etat: &mut EtatBase, instant: i64, quoi: Evenement) {
    let badges = crate::badges::du_journal(etat, &quoi);
    let rang = etat.journal.partition_point(|m| m.instant <= instant);
    etat.journal.insert(rang, Message { instant, quoi });
    let trop = etat.journal.len().saturating_sub(MESSAGES_MAX);
    etat.journal.drain(..trop);
    // D1740 : ce que l'événement vaut de badges (un badge s'annonce à son tour, et n'en donne pas d'autre).
    for id in badges.into_iter().flatten() {
        crate::capitale::accorder(etat.donnees(), etat, id, instant);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;
    use crate::etat::TUTO_LIBRE;

    #[test]
    fn le_journal_reste_dans_l_ordre_et_garde_les_derniers() {
        let mut etat = EtatBase::neuve(0);
        for i in (0..MESSAGES_MAX as i64 + 10).rev() {
            noter(&mut etat, i * 10, Evenement::Equipage);
        }
        noter(&mut etat, 105, Evenement::VagueArretee { ruche: 3 });
        assert_eq!(etat.journal.len(), MESSAGES_MAX);
        assert!(etat
            .journal
            .windows(2)
            .all(|m| m[0].instant <= m[1].instant));
        assert_eq!(
            etat.journal.last().unwrap().instant,
            (MESSAGES_MAX as i64 + 9) * 10
        );
    }

    #[test]
    fn l_arrivee_de_l_equipage_est_notee_meme_hors_connexion() {
        let d = donnees();
        let mut etat = EtatBase::neuve(1000);
        etat.tutoriel = 0;
        crate::temps::avancer_avec(d, &mut etat, 1010);
        etat.tutoriel = TUTO_LIBRE;
        crate::temps::avancer_avec(d, &mut etat, 90_000);
        // La marée (D633) et les événements publics (D636) ont pu venir entre-temps : seul compte l'équipage.
        let equipage: Vec<_> = etat
            .journal
            .iter()
            .filter(|m| !matches!(m.quoi, Evenement::Maree { .. } | Evenement::Annonce { .. }))
            .cloned()
            .collect();
        assert_eq!(
            equipage,
            vec![Message {
                instant: 1010,
                quoi: Evenement::Equipage
            }]
        );
    }
}
