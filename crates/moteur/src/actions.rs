//! Les actions du joueur sur sa base. Le serveur est l'arbitre : il fait avancer la base jusqu'à
//! « maintenant », applique l'action si elle est permise, sinon répond par un [`Refus`].
//!
//! Une action refusée ne change rien à l'état.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::batiments;
use crate::bilan;
use crate::donnees::{donnees, objet_equipement, Donnees, Point, SOUS_SOL};
use crate::etat::*;
use crate::flottes::{self, Flotte, Vaisseau};
use crate::stockage;
use crate::temps;
use crate::trajets;
use crate::types::{Combustible, IdBatiment, Mode, Outil, Piece};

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

    /// Poser (ou remplacer) un équipement de l'Entrepôt sur une ligne de la Centrale.
    PoserEquipement {
        ligne: usize,
        piece: Piece,
        generation: u8,
    },
    RetirerEquipement {
        ligne: usize,
        piece: Piece,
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
    /// Au Quai, charger un objet de l'Entrepôt dans la soute d'une flotte posée à la base (D545).
    ChargerSoute {
        flotte: usize,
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
    DemonterEquipement {
        flotte: usize,
        position: usize,
        objet: String,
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
    /// Décharger la soute à la base.
    Decharger {
        flotte: usize,
    },
    /// Prospecter le gisement où la flotte est arrêtée (D555) : la mine pourra y puiser sa roche.
    Prospecter {
        flotte: usize,
    },

    /// Poser une tourelle de l'Entrepôt au Périmètre.
    PoserTourelle {
        generation: u8,
    },
    RetirerTourelle {
        position: usize,
    },
    /// Charger du minerai brut dans la Raffinerie (au plus `kg`).
    ChargerRaffinerie {
        kg: f64,
    },
    /// Donner des scories de l'Entrepôt au Recycleur (au plus `kg`) : elles vont dans son stockage
    /// (D552).
    ChargerRecycleur {
        kg: f64,
    },
    /// Le Recycleur se sert lui-même dans les scories de l'Entrepôt, ou non (D552).
    RecyclageAuto {
        actif: bool,
    },

    /// Choisir la recette de la Fonderie ou de la Façonneuse (aucune = arrêt).
    ChoisirRecette {
        batiment: IdBatiment,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        recette: Option<String>,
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
    /// Choisir la Métropole favorite : celle qui s'ouvre d'un clic (D539).
    ChoisirMetropole {
        ville: String,
    },
    /// Prendre (ou prolonger) un contrat avec l'acheteur d'une Métropole : plus de course (D554).
    SouscrireContrat {
        compagnie: String,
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
    /// Affecter un robot d'entretien de l'Entrepôt à l'équipe de maintenance du Commandement.
    AffecterMaintenance,
    /// Donner à l'équipe de maintenance l'ordre de réparer la base.
    ReparerBase,
    /// Renvoyer le dernier robot de l'équipe de maintenance dans l'Entrepôt.
    RetirerMaintenance,
    /// Vider le stockage de la Foreuse vers l'Entrepôt (D533).
    ViderForeuse,
    /// Changer la source d'une ligne du Centre d'exploitation minière (D548).
    ChoisirSource {
        ligne: usize,
        source: String,
    },
    /// Choisir ce que traite une ligne de la Raffinerie : le minerai brut chargé ou une roche
    /// (aucune : à l'arrêt) (D549).
    ChoisirEntreeRaffinerie {
        ligne: usize,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        entree: Option<String>,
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
    NiveauMax,
    NiveauMin,
    RechargeEnCours,
    TxInsuffisants,
    MateriauxInsuffisants,
    CpuInsuffisant,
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
    RienAReparer,
    RecetteInconnue,
    PasEnVente,
    PasRachete,
    QuantiteInvalide,
    QuaisOccupes,
    FlotteEnRoute,
    PasSurPlace,
    SoutePleine,
    LieuInaccessible,
    MissionTropDure,
    MissionDejaFaite,
    FlotteMixte,
    VehiculeIncomplet,
    DejaMonte,
    StockagePlein,
    EnergieInsuffisante,
    TropLourd,
    SourceFermee,
    /// D555 : ce gisement est déjà à la base.
    GisementConnu,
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

/// Prix demandé par Repair pour réparer `points` points de dégâts.
pub fn prix_repair(d: &Donnees, points: u32) -> i64 {
    (f64::from(points) * d.metropole.repair.tx_par_point - 1e-9).ceil() as i64
}

/// Dit si l'amélioration d'un bâtiment est possible maintenant, sans rien changer.
pub fn peut_ameliorer(
    d: &Donnees,
    etat: &EtatBase,
    batiment: IdBatiment,
    maintenant: i64,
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
    // Le Chantier raccourcit les recharges (D546).
    let regles = &d.batiments.regles;
    let reduction = (f64::from(etat.niveau(IdBatiment::Chantier))
        * regles.chantier_reduction_par_niveau)
        .min(regles.chantier_reduction_max);
    cout.recharge_s = (cout.recharge_s as f64 * (1.0 - reduction)).round() as i64;
    if maintenant < actuel.fin_recharge {
        return Err(Refus::RechargeEnCours);
    }
    // Sauf pendant la prise en main : il faut toujours pouvoir la finir (D538).
    if etat.tutoriel >= TUTO_LIBRE
        && bilan::calculer_avec(d, etat).etat_base_pct < regles.etat_min_ameliorations_pct
    {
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
        .any(|m| etat.stock(&m.objet) + EPSILON < m.quantite)
    {
        return Err(Refus::MateriauxInsuffisants);
    }
    Ok(cout)
}

/// Fait avancer la base jusqu'à `maintenant`, puis applique l'action.
pub fn jouer(etat: &mut EtatBase, action: &Action, maintenant: i64) -> Result<(), Refus> {
    jouer_avec(donnees(), etat, action, maintenant)
}

pub fn jouer_avec(
    d: &Donnees,
    etat: &mut EtatBase,
    action: &Action,
    maintenant: i64,
) -> Result<(), Refus> {
    temps::avancer_avec(d, etat, maintenant);
    // On travaille sur une copie : une action refusée à mi-chemin ne laisse aucune trace.
    let mut essai = etat.clone();
    appliquer(d, &mut essai, action, maintenant)?;
    essai.avancer_tutoriel(d);
    *etat = essai;
    Ok(())
}

/// Prix d'un achat, arrondi au TX du dessus.
fn prix_achat(quantite: f64, prix: f64) -> i64 {
    (quantite * prix - 1e-9).ceil().max(1.0) as i64
}

fn quantite_valide(q: f64) -> bool {
    q.is_finite() && q > 0.0 && q <= 1e9
}

/// Retire `quantite` d'un objet de l'Entrepôt, ou refuse s'il n'y en a pas assez.
fn prendre(etat: &mut EtatBase, objet: &str, quantite: f64) -> Result<(), Refus> {
    if etat.stock(objet) + EPSILON < quantite {
        return Err(Refus::ObjetAbsent);
    }
    etat.ajouter(objet, -quantite);
    Ok(())
}

/// Places du hangar du Spatioport au niveau actuel.
fn places_hangar(d: &Donnees, etat: &EtatBase) -> usize {
    d.production
        .spatioport
        .places(etat.niveau(IdBatiment::Spatioport))
}

/// Places du hangar occupées : un vaisseau en flotte garde la sienne.
fn vaisseaux_actifs(etat: &EtatBase) -> usize {
    etat.hangar.len()
        + etat
            .flottes
            .iter()
            .map(|f| f.vaisseaux.len())
            .sum::<usize>()
}

/// Une flotte formée et à l'arrêt.
fn flotte_arretee(etat: &mut EtatBase, flotte: usize) -> Result<&mut Flotte, Refus> {
    let flotte = etat
        .flottes
        .get_mut(flotte)
        .filter(|f| !f.vaisseaux.is_empty())
        .ok_or(Refus::EmplacementVide)?;
    if flotte.trajet.is_some() {
        return Err(Refus::FlotteEnRoute);
    }
    Ok(flotte)
}

/// Une flotte arrêtée à cet endroit précis.
fn flotte_sur_place<'a>(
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
fn destination_attendue(d: &Donnees, etape: u8) -> Option<Point> {
    let mission = d.mission(&d.missions.tutoriel)?;
    match etape {
        TUTO_ALLER_MISSION => Some(mission.retrait),
        TUTO_PARTIR_LIVRER | TUTO_CONTOURNER => Some(mission.livraison),
        TUTO_RENTRER => Some(d.carte.base),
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
    if vaisseaux_actifs(etat) < places_hangar(d, etat) {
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

/// Les pièces du Buggy à remonter pendant la prise en main (D545, D546).
fn pieces_du_buggy(d: &Donnees) -> Vec<String> {
    d.flottes
        .vaisseau("buggy")
        .map(|f| f.pieces.clone())
        .unwrap_or_default()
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

fn case_de(ligne: &mut Ligne, piece: Piece) -> &mut Option<u8> {
    match piece {
        Piece::Pompe => &mut ligne.pompe,
        Piece::Chaudiere => &mut ligne.chaudiere,
        Piece::Turbine => &mut ligne.turbine,
    }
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

fn limite_entrepot_kg(d: &Donnees, etat: &EtatBase) -> f64 {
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
    if etape >= TUTO_LIBRE {
        // D540 : pas de surcadence tant que la prise en main n'est pas tout à fait finie.
        let surcadence =
            matches!(action, Action::ReglerPuissance { charge_pct, .. } if *charge_pct > 100);
        return etape >= TUTO_FINI || !surcadence;
    }
    match action {
        Action::PasserTutoriel
        | Action::TransfererIa
        | Action::Visiter { .. }
        | Action::AllumerCentrale
        | Action::Relancer { .. }
        | Action::CommanderRepair { .. }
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
        Action::PoserRobot { generation } => {
            matches!(etape, TUTO_POSER_ROBOTS | TUTO_REMETTRE_FOREUSE) && *generation == 0
        }
        Action::ViderForeuse => etape == TUTO_VIDER_FOREUSE,
        Action::RetirerRobot { .. } => etape == TUTO_RETIRER_ROBOTS,
        Action::AffecterMaintenance => etape == TUTO_AFFECTER_MAINTENANCE,
        Action::RetirerMaintenance => etape == TUTO_REPRENDRE_ROBOTS,
        Action::FormerFlotte { flotte, .. } => etape == TUTO_FORMER_FLOTTE && *flotte == 0,
        Action::ChargerSoute { objet, .. } => {
            etape == TUTO_CHARGER_PIECES && pieces_du_buggy(d).contains(objet)
        }
        Action::MonterEquipement { .. } => etape == TUTO_MONTER,
        Action::Deplacer { x, y, .. } => destination_attendue(d, etape)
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
        Action::ChargerRecycleur { .. } => etape == TUTO_CHARGER_SCORIES,
        Action::RecyclageAuto { actif } => etape == TUTO_RECYCLAGE_AUTO && *actif,
        Action::ReparerBase => etape == TUTO_REPARER_BASE,
        Action::Ameliorer { batiment } => etape == TUTO_RETAPER && *batiment == IdBatiment::Foreuse,
        Action::ReglerPuissance { mode, charge_pct } => {
            etape >= TUTO_REGLER_CHARGE
                && *mode == Mode::Manuel
                && *charge_pct > etat.centrale.charge_pct
                && *charge_pct <= 100
        }
        _ => false,
    }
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
            // Et Repair est réputé passé : la base est jouable.
            etat.degats_pct = etat.degats_pct.min(d.metropole.repair.degats_passe_pct);
            etat.livrer_scriptes(d);
            // Et le joueur a ce que la suite lui aurait donné (D544).
            if etat.tutoriel <= TUTO_ACTIVER_SPATIOPORT {
                donner_buggy(d, etat);
            }
            if etat.tutoriel <= TUTO_RELANCER_PERIMETRE {
                etat.ajouter("tourelle_0", d.depart.arrivee.tourelles);
            }
            etat.horde = None;
            for trajet in etat.flottes.iter_mut().filter_map(|f| f.trajet.as_mut()) {
                trajet.barrage = None;
            }
            etat.recycleur.auto = true;
            etat.tutoriel = TUTO_FINI;
            Ok(())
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
                (TUTO_FERMER_RADIO, LieuVisite::RadioFermee) => {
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
            etat.tutoriel = TUTO_REBRANCHER_COMMANDEMENT;
            Ok(())
        }
        Action::Relancer { batiment } => {
            let suite = match (etat.tutoriel, batiment) {
                (TUTO_REBRANCHER_COMMANDEMENT, IdBatiment::Commandement) => TUTO_ACTIVER_QUAI,
                (TUTO_ACTIVER_QUAI, IdBatiment::Quai) => TUTO_OUVRIR_ENTREPOT,
                (TUTO_RELANCER_FOREUSE, IdBatiment::Foreuse) => TUTO_VOIR_ROBOTS,
                (TUTO_ACTIVER_SPATIOPORT, IdBatiment::Spatioport) => {
                    donner_buggy(d, etat);
                    TUTO_FORMER_FLOTTE
                }
                (TUTO_RELANCER_PERIMETRE, IdBatiment::Perimetre) => {
                    etat.ajouter("tourelle_0", d.depart.arrivee.tourelles);
                    TUTO_POSER_TOURELLES
                }
                (TUTO_RELANCER_RECYCLEUR, IdBatiment::Recycleur) => {
                    // Il faut des scories à lui donner. Si celles du premier lot ont quitté
                    // l'Entrepôt (dans une soute…), le fond des cuves de la Raffinerie en a gardé.
                    let scories = &d.production.recycleur.objet;
                    if etat.stock(scories) < 1.0 {
                        let part: f64 = d
                            .production
                            .raffinerie
                            .sorties
                            .iter()
                            .filter(|s| &s.objet == scories)
                            .map(|s| s.part)
                            .sum();
                        etat.ajouter(
                            scories,
                            (d.depart.arrivee.raffinage_minerai * part).max(1.0),
                        );
                    }
                    TUTO_CHARGER_SCORIES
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
            let prix = prix_repair(d, *points);
            if etat.tx < prix {
                return Err(Refus::TxInsuffisants);
            }
            etat.tx -= prix;
            let delai = delai_cargo(d, etat, "repair");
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
            });
            if etat.tutoriel == TUTO_COMMANDER_REPAIR {
                etat.tutoriel = TUTO_RELANCER_FOREUSE;
            }
            Ok(())
        }
        Action::ViderForeuse => {
            if etat.foreuse.stock <= EPSILON {
                return Err(Refus::DemandeInvalide);
            }
            let minerai = etat.foreuse.stock;
            etat.foreuse.stock = 0.0;
            etat.ajouter("minerai_brut", minerai);
            Ok(())
        }
        Action::AffecterMaintenance => {
            if etat.tutoriel < TUTO_AFFECTER_MAINTENANCE {
                return Err(Refus::DemandeInvalide);
            }
            prendre(etat, "robx_0", 1.0)?;
            etat.commandement.maintenance.push(0);
            Ok(())
        }
        Action::ReparerBase => {
            if etat.tutoriel < TUTO_REPARER_BASE || etat.commandement.maintenance.is_empty() {
                return Err(Refus::DemandeInvalide);
            }
            if etat.degats_pct <= 0.0 {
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
        Action::Ameliorer { batiment } => {
            if !etat.connecte(*batiment) || etat.tutoriel < TUTO_RETAPER {
                return Err(Refus::DemandeInvalide);
            }
            let cout = peut_ameliorer(d, etat, *batiment, maintenant)?;
            etat.tx -= cout.tx;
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
            generation,
        } => {
            let niveau = etat.niveau(IdBatiment::Centrale);
            if *generation as usize >= d.centrale.generations.len() {
                return Err(Refus::DemandeInvalide);
            }
            if *generation > d.centrale.generation_max(niveau) {
                return Err(Refus::GenerationTropHaute);
            }
            ligne_libre(etat, *ligne, maintenant)?;
            prendre(etat, &objet_equipement(*piece, *generation), 1.0)?;
            let ligne = ligne_libre(etat, *ligne, maintenant)?;
            ligne.fin_installation = maintenant + d.centrale.installation_s;
            let ancien = case_de(ligne, *piece).replace(*generation);
            if let Some(ancien) = ancien {
                etat.ajouter(&objet_equipement(*piece, ancien), 1.0);
            }
            Ok(())
        }
        Action::RetirerEquipement { ligne, piece } => {
            let ligne = ligne_libre(etat, *ligne, maintenant)?;
            let ancien = case_de(ligne, *piece)
                .take()
                .ok_or(Refus::EmplacementVide)?;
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
            if etat.foreuse.robots.len() >= places {
                return Err(Refus::PlusDePlace);
            }
            prendre(etat, &format!("robx_{generation}"), 1.0)?;
            etat.foreuse.robots.push(*generation);
            Ok(())
        }
        Action::ChoisirSource { ligne, source } => {
            let regles = &d.production.foreuse;
            if *ligne >= regles.lignes(etat.niveau(IdBatiment::Foreuse)) {
                return Err(Refus::EmplacementInconnu);
            }
            if source != SOUS_SOL {
                if d.roches.roche(source).is_none() {
                    return Err(Refus::DemandeInvalide);
                }
                if !etat.foreuse.gisements.contains(source) {
                    return Err(Refus::SourceFermee);
                }
            }
            let defaut = SOUS_SOL.to_string();
            let sources = &mut etat.foreuse.sources;
            if sources.len() <= *ligne {
                sources.resize(*ligne + 1, defaut);
            }
            sources[*ligne] = source.clone();
            Ok(())
        }
        Action::ChoisirEntreeRaffinerie { ligne, entree } => {
            let r = &d.production.raffinerie;
            if *ligne >= r.lignes(etat.niveau(IdBatiment::Raffinerie)) {
                return Err(Refus::EmplacementInconnu);
            }
            if let Some(objet) = entree {
                if *objet != r.entree && d.roches.roche(objet).is_none() {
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
            let generation = etat.foreuse.robots.remove(*position);
            etat.ajouter(&format!("robx_{generation}"), 1.0);
            Ok(())
        }
        Action::PoserBaie { generation } => {
            if d.production.commandement.gpu(*generation) == 0 {
                return Err(Refus::DemandeInvalide);
            }
            let places = d
                .production
                .commandement
                .places_baies(etat.niveau(IdBatiment::Commandement));
            if etat.commandement.baies.len() >= places {
                return Err(Refus::PlusDePlace);
            }
            prendre(etat, &format!("baie_{generation}"), 1.0)?;
            etat.commandement.baies.push(*generation);
            Ok(())
        }
        Action::RetirerBaie { position } => {
            if *position >= etat.commandement.baies.len() {
                return Err(Refus::EmplacementInconnu);
            }
            let generation = etat.commandement.baies.remove(*position);
            etat.ajouter(&format!("baie_{generation}"), 1.0);
            Ok(())
        }
        Action::PoserAndroide { generation } => {
            if *generation == 0 || d.production.commandement.cpu(*generation) == 0 {
                return Err(Refus::DemandeInvalide);
            }
            let places = d
                .production
                .commandement
                .places_personnel(etat.niveau(IdBatiment::Commandement));
            if etat.commandement.personnel.len() >= places {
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
            if vaisseaux_actifs(etat) >= places_hangar(d, etat) {
                return Err(Refus::PlusDePlace);
            }
            prendre(etat, objet, 1.0)?;
            etat.hangar.push(Vaisseau::carcasse(objet));
            Ok(())
        }
        Action::DesactiverVaisseau { position } => {
            if *position >= etat.hangar.len() {
                return Err(Refus::EmplacementInconnu);
            }
            // La carcasse et ses équipements se rangent séparément.
            let vaisseau = etat.hangar.remove(*position);
            for objet in std::iter::once(&vaisseau.modele).chain(&vaisseau.equipements) {
                etat.ajouter(objet, 1.0);
            }
            for (objet, quantite) in vaisseau.contenus.values().flatten() {
                etat.ajouter(objet, *quantite);
            }
            if etat.poids_entrepot_kg(d) > limite_entrepot_kg(d, etat) + 1e-6 {
                return Err(Refus::EntrepotPlein);
            }
            Ok(())
        }

        Action::FormerFlotte { flotte, position } => {
            let nombre = d
                .production
                .spatioport
                .flottes(etat.niveau(IdBatiment::Spatioport)) as usize;
            if *flotte >= nombre {
                return Err(Refus::EmplacementInconnu);
            }
            if *position >= etat.hangar.len() {
                return Err(Refus::EmplacementVide);
            }
            while etat.flottes.len() <= *flotte {
                etat.flottes.push(Flotte::vide(d));
            }
            let choisie = &etat.flottes[*flotte];
            if choisie.vaisseaux.is_empty() {
                etat.flottes[*flotte] = Flotte::vide(d);
            } else if !choisie.est_a(d, d.carte.base) {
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
            let choisie = flotte_sur_place(d, etat, *flotte, d.carte.base)?;
            if *position >= choisie.vaisseaux.len() {
                return Err(Refus::EmplacementInconnu);
            }
            let vaisseau = choisie.vaisseaux.remove(*position);
            if choisie.soute_kg(d) > choisie.soute_max_kg(d) + EPSILON {
                return Err(Refus::SoutePleine);
            }
            if !flottes::melange_possible(d, &choisie.vaisseaux) {
                return Err(Refus::FlotteMixte);
            }
            etat.hangar.push(vaisseau);
            Ok(())
        }
        Action::ChargerSoute {
            flotte,
            objet,
            quantite,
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
            flotte_sur_place(d, etat, *flotte, d.carte.base)?;
            prendre(etat, objet, *quantite)?;
            let choisie = &mut etat.flottes[*flotte];
            *choisie.soute.entry(objet.clone()).or_insert(0.0) += quantite;
            if choisie.soute_kg(d) > choisie.soute_max_kg(d) + EPSILON {
                return Err(Refus::SoutePleine);
            }
            if etat.tutoriel == TUTO_CHARGER_PIECES
                && !pieces_du_buggy(d)
                    .iter()
                    .any(|p| etat.stock(p) >= 1.0 - EPSILON)
            {
                etat.tutoriel = TUTO_MONTER;
            }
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
            if d.flottes.equipement(objet).is_some() {
                if vaisseau.equipements.contains(objet) {
                    return Err(Refus::DejaMonte);
                }
                prendre_en_soute(choisie, objet)?;
                choisie.vaisseaux[*position].equipements.push(objet.clone());
            } else {
                // Ce qui fait marcher un équipement se range dans son stockage (D546).
                prendre_en_soute(choisie, objet)?;
                choisie.vaisseaux[*position].ranger(d, objet)?;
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
            let rang = vaisseau.equipements.iter().position(|e| e == objet);
            vaisseau.equipements.remove(rang.ok_or(Refus::ObjetAbsent)?);
            // Ce qu'il contenait part avec lui dans la soute.
            let contenu = vaisseau.vider(objet);
            for (o, q) in contenu {
                *choisie.soute.entry(o).or_insert(0.0) += q;
            }
            *choisie.soute.entry(objet.clone()).or_insert(0.0) += 1.0;
            if choisie.soute_kg(d) > choisie.soute_max_kg(d) + EPSILON {
                return Err(Refus::SoutePleine);
            }
            Ok(())
        }
        Action::AmeliorerEquipement {
            flotte,
            position,
            equipement,
        } => {
            let tx = etat.tx;
            let choisie = flotte_sur_place(d, etat, *flotte, d.carte.base)?;
            let vaisseau = choisie
                .vaisseaux
                .get_mut(*position)
                .ok_or(Refus::EmplacementInconnu)?;
            if equipement != flottes::SOUTE && !vaisseau.equipements.contains(equipement) {
                return Err(Refus::ObjetAbsent);
            }
            let niveau = vaisseau.niveau(d, equipement);
            if niveau >= d.flottes.regles.niveau_max {
                return Err(Refus::NiveauMax);
            }
            let cout = vaisseau.cout_amelioration(d, equipement);
            if tx < cout {
                return Err(Refus::TxInsuffisants);
            }
            vaisseau.niveaux.insert(equipement.clone(), niveau + 1);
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
            *choisie.soute.entry(objet.clone()).or_insert(0.0) += 1.0;
            if choisie.soute_kg(d) > choisie.soute_max_kg(d) + EPSILON {
                return Err(Refus::SoutePleine);
            }
            Ok(())
        }
        Action::Deplacer { flotte, x, y } => {
            if flotte_arretee(etat, *flotte).is_err_and(|refus| refus != Refus::FlotteEnRoute) {
                return Err(Refus::EmplacementVide);
            }
            etat.flottes[*flotte].depart_possible(d)?;
            let mut trajet = flottes::preparer(d, etat, *flotte, [*x, *y], maintenant)
                .ok_or(Refus::LieuInaccessible)?;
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
                    etat.tutoriel = TUTO_REPRENDRE_ROBOTS;
                }
                _ => {}
            }
            let flotte = &mut etat.flottes[*flotte];
            flotte.position = flotte.position_a(maintenant);
            flotte.trajet = Some(trajet);
            Ok(())
        }
        Action::Arreter { flotte } => {
            let flotte = etat
                .flottes
                .get_mut(*flotte)
                .filter(|f| f.trajet.is_some())
                .ok_or(Refus::DemandeInvalide)?;
            flotte.position = flotte.position_a(maintenant);
            flotte.trajet = None;
            if etat.tutoriel == TUTO_ARRETER {
                etat.tutoriel = TUTO_CONTOURNER;
            }
            Ok(())
        }
        Action::Recuperer { flotte } => {
            let mission = etat.mission.as_ref().and_then(|id| d.mission(id));
            let mission = mission.ok_or(Refus::DemandeInvalide)?;
            // PROVISOIRE : les missions plus dures demandent des combats, pas encore écrits.
            if mission.niveau > 1 {
                return Err(Refus::MissionTropDure);
            }
            let flotte = flotte_sur_place(d, etat, *flotte, mission.retrait)?;
            if flotte.mission.is_some() {
                return Err(Refus::DemandeInvalide);
            }
            if flotte.soute_kg(d) + mission.poids_kg > flotte.soute_max_kg(d) + EPSILON {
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
                .and_then(|id| d.mission(&id))
                .ok_or(Refus::DemandeInvalide)?;
            flotte_sur_place(d, etat, *flotte, mission.livraison)?.mission = None;
            etat.tx += mission.prime_tx;
            etat.ranger(d, "charbon", mission.charbon_kg);
            etat.missions_faites.push(mission.id.clone());
            if etat.mission.as_ref() == Some(&mission.id) {
                etat.mission = None;
            }
            if etat.tutoriel == TUTO_LIVRER {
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
            let prix = d
                .article(objet)
                .and_then(|a| a.achat)
                .ok_or(Refus::PasEnVente)?;
            if !quantite_valide(*quantite) || (!fiche.vrac && quantite.fract() != 0.0) {
                return Err(Refus::QuantiteInvalide);
            }
            let cout = prix_achat(*quantite, prix);
            if etat.tx < cout {
                return Err(Refus::TxInsuffisants);
            }
            let choisie = flotte_arretee(etat, *flotte)?;
            if !d
                .carte
                .villes
                .values()
                .any(|&ville| choisie.est_a(d, ville))
            {
                return Err(Refus::PasSurPlace);
            }
            let poids = quantite * fiche.poids_kg;
            if choisie.soute_kg(d) + poids > choisie.soute_max_kg(d) + EPSILON {
                return Err(Refus::SoutePleine);
            }
            *choisie.soute.entry(objet.clone()).or_insert(0.0) += quantite;
            etat.tx -= cout;
            if etat.tutoriel == TUTO_ACHETER_CARBURANT {
                etat.tutoriel = TUTO_RENTRER;
            }
            Ok(())
        }
        Action::Decharger { flotte } => {
            let choisie = flotte_sur_place(d, etat, *flotte, d.carte.base)?;
            if choisie.soute.is_empty() {
                return Err(Refus::EmplacementVide);
            }
            for (objet, quantite) in std::mem::take(&mut choisie.soute) {
                etat.ranger(d, &objet, quantite);
            }
            if etat.poids_entrepot_kg(d) > limite_entrepot_kg(d, etat) + 1e-6 {
                return Err(Refus::EntrepotPlein);
            }
            if etat.tutoriel == TUTO_DECHARGER {
                etat.tutoriel = TUTO_RELANCER_PERIMETRE;
            }
            Ok(())
        }
        Action::Prospecter { flotte } => {
            let position = flotte_arretee(etat, *flotte)?.position;
            let gisement = d.gisement_a(position).ok_or(Refus::PasSurPlace)?;
            if etat.foreuse.gisements.contains(&gisement.roche) {
                return Err(Refus::GisementConnu);
            }
            etat.foreuse.gisements.push(gisement.roche.clone());
            Ok(())
        }

        Action::PoserTourelle { generation } => {
            let places = d
                .production
                .perimetre
                .places(etat.niveau(IdBatiment::Perimetre));
            if !etat.connecte(IdBatiment::Perimetre) {
                return Err(Refus::DemandeInvalide);
            }
            if etat.tourelles.len() >= places {
                return Err(Refus::PlusDePlace);
            }
            prendre(etat, &format!("tourelle_{generation}"), 1.0)?;
            etat.tourelles.push(*generation);
            Ok(())
        }
        Action::RetirerTourelle { position } => {
            if *position >= etat.tourelles.len() {
                return Err(Refus::EmplacementInconnu);
            }
            let generation = etat.tourelles.remove(*position);
            etat.ajouter(&format!("tourelle_{generation}"), 1.0);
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
                etat.tutoriel = TUTO_RELANCER_RECYCLEUR;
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
            if etat.tutoriel == TUTO_CHARGER_SCORIES {
                // Le premier lot est broyé tout de suite : le joueur voit ce qui en sort.
                for sortie in &regles.sorties {
                    etat.ajouter(&sortie.objet, quantite * sortie.part);
                }
                etat.tutoriel = TUTO_RECYCLAGE_AUTO;
            } else {
                etat.ajouter(&regles.charge, quantite);
            }
            Ok(())
        }
        Action::RecyclageAuto { actif } => {
            if !etat.connecte(IdBatiment::Recycleur) {
                return Err(Refus::DemandeInvalide);
            }
            etat.recycleur.auto = *actif;
            if etat.tutoriel == TUTO_RECYCLAGE_AUTO {
                etat.tutoriel = TUTO_LIBRE;
            }
            Ok(())
        }

        Action::ChoisirRecette { batiment, recette } => {
            let p = &d.production;
            match batiment {
                IdBatiment::Fonderie => {
                    if let Some(id) = recette {
                        if !p.fonderie.recettes.iter().any(|r| &r.id == id) {
                            return Err(Refus::RecetteInconnue);
                        }
                    }
                    etat.fonderie.recette = recette.clone();
                }
                IdBatiment::Faconneuse => {
                    if let Some(id) = recette {
                        if !p.faconneuse.recettes.iter().any(|r| &r.id == id) {
                            return Err(Refus::RecetteInconnue);
                        }
                    }
                    etat.faconneuse.recette = recette.clone();
                }
                _ => return Err(Refus::DemandeInvalide),
            }
            Ok(())
        }

        Action::Acheter {
            objet,
            quantite,
            ville,
        } => {
            let fiche = d.objet(objet).ok_or(Refus::PasEnVente)?;
            let article = d.article(objet).ok_or(Refus::PasEnVente)?;
            let prix = article.achat.ok_or(Refus::PasEnVente)?;
            if !quantite_valide(*quantite) || (!fiche.vrac && quantite.fract() != 0.0) {
                return Err(Refus::QuantiteInvalide);
            }
            // Les combustibles se font livrer : un camion à payer (D544).
            let livraison = if fiche.categorie == "combustible" {
                d.metropole.regles.livraison_tx
            } else {
                0
            };
            let cout = prix_achat(*quantite, prix) + livraison;
            if etat.tx < cout {
                return Err(Refus::TxInsuffisants);
            }
            // D553 : la marchandise arrive par cargo, un Quai occupé ; on lui garde sa place.
            if etat.commandes.len() >= etat.quais(d) {
                return Err(Refus::QuaisOccupes);
            }
            let poids_apres =
                etat.poids_entrepot_kg(d) + etat.poids_attendu_kg(d) + quantite * fiche.poids_kg;
            if poids_apres > limite_entrepot_kg(d, etat) + 1e-6 {
                return Err(Refus::EntrepotPlein);
            }
            etat.tx -= cout;
            // Le cargo part de la Métropole où l'on achète (la favorite par défaut) : les enseignes
            // sont les mêmes partout.
            let ville = ville
                .as_deref()
                .or(Some(etat.metropole.as_str()))
                .and_then(|v| d.ville(v))
                .unwrap_or_else(|| d.ville_proche());
            let delai = if etat.tutoriel < TUTO_FINI {
                ville.delai_tutoriel_s
            } else {
                ville.delai_s
            };
            etat.commandes.push(Commande {
                compagnie: article.compagnie.clone(),
                objet: objet.clone(),
                quantite: *quantite,
                brut_tx: cout - livraison,
                course_tx: livraison,
                taxe_tx: 0,
                net_tx: 0,
                decote_tx: 0,
                scripte: false,
                depart: maintenant,
                arrivee: maintenant + delai,
                achat: true,
            });
            Ok(())
        }
        Action::SouscrireContrat { compagnie } => {
            let ville = d
                .metropole
                .villes
                .iter()
                .find(|v| &v.acheteur == compagnie)
                .ok_or(Refus::DemandeInvalide)?;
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
            let fiche = d.objet(objet).ok_or(Refus::PasRachete)?;
            let prix = d.rachat(objet, compagnie).ok_or(Refus::PasRachete)?;
            if !quantite_valide(*quantite) || (!fiche.vrac && quantite.fract() != 0.0) {
                return Err(Refus::QuantiteInvalide);
            }
            // Pendant la prise en main, on ne vend qu'à l'étape prévue.
            let premiere = etat.tutoriel == TUTO_VENDRE_MINERAI;
            let deuxieme = etat.tutoriel == TUTO_REVENDRE;
            if etat.tutoriel < TUTO_LIBRE && !premiere && !deuxieme {
                return Err(Refus::DemandeInvalide);
            }
            let regles = &d.metropole.regles;
            prendre(etat, objet, *quantite)?;
            if etat.commandes.len() >= etat.quais(d) {
                return Err(Refus::QuaisOccupes);
            }
            // La compagnie envoie un cargo : il paie à son arrivée, course et taxe déduites (D529).
            let brut_tx = (quantite * prix + 1e-9).floor() as i64;
            // Première vente de la prise en main : le pilote rabote le prix (qualité, cours).
            let decote_tx = if premiere {
                brut_tx * (regles.decote_qualite_pct + regles.baisse_cours_pct) / 100
            } else {
                0
            };
            let paye_tx = brut_tx - decote_tx;
            let taxe_tx = paye_tx * regles.taxe_pct / 100;
            // Deuxième vente : la nouvelle compagnie offre la course (D539). Sous contrat, pas de
            // course non plus (D554).
            let course_tx = if deuxieme || etat.contrat_actif(compagnie, maintenant) {
                0
            } else {
                d.ville_de(compagnie).course_tx.min(paye_tx - taxe_tx)
            };
            let delai = delai_cargo(d, etat, compagnie);
            etat.commandes.push(Commande {
                compagnie: compagnie.clone(),
                objet: objet.clone(),
                quantite: *quantite,
                brut_tx,
                course_tx,
                taxe_tx,
                net_tx: paye_tx - taxe_tx - course_tx,
                decote_tx,
                depart: maintenant,
                arrivee: maintenant + delai,
                scripte: etat.tutoriel < TUTO_LIBRE,
                achat: false,
            });
            if premiere {
                etat.tutoriel = TUTO_OUVRIR_RADIO;
            } else if deuxieme {
                etat.tutoriel = TUTO_RETAPER;
            }
            Ok(())
        }
    }
}

/// Temps de trajet du vaisseau d'une compagnie (secondes) : selon sa Métropole.
fn delai_cargo(d: &Donnees, etat: &EtatBase, compagnie: &str) -> i64 {
    let ville = d.ville_de(compagnie);
    if etat.tutoriel < TUTO_FINI {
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
            let ligne_vide =
                |l: &Ligne| l.pompe.is_none() && l.chaudiere.is_none() && l.turbine.is_none();
            if c.lignes.iter().skip(lignes).any(|l| !ligne_vide(l)) {
                return occupe;
            }
            if c.outils
                .iter()
                .skip(d.centrale.outils(nouveau))
                .any(|o| o.is_some())
            {
                return occupe;
            }
            let generation_max = d.centrale.generation_max(nouveau);
            let trop_haute = |g: Option<u8>| matches!(g, Some(g) if g > generation_max);
            if c.lignes
                .iter()
                .any(|l| trop_haute(l.pompe) || trop_haute(l.chaudiere) || trop_haute(l.turbine))
            {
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
            let formees = etat.flottes.iter().skip(regles.flottes(nouveau) as usize);
            if vaisseaux_actifs(etat) > regles.places(nouveau)
                || formees.into_iter().any(|f| !f.vaisseaux.is_empty())
            {
                return occupe;
            }
        }
        IdBatiment::Perimetre => {
            if etat.tourelles.len() > d.production.perimetre.places(nouveau) {
                return occupe;
            }
        }
        IdBatiment::Commandement => {
            let regles = &d.production.commandement;
            if etat.commandement.personnel.len() > regles.places_personnel(nouveau)
                || etat.commandement.baies.len() > regles.places_baies(nouveau)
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
                .find(|&p| prix_repair(d, p) <= etat.tx)
                .unwrap_or(1),
        },
        TUTO_RELANCER_FOREUSE => relancer(IdBatiment::Foreuse),
        TUTO_POSER_ROBOTS => Action::PoserRobot { generation: 0 },
        TUTO_VIDER_FOREUSE => Action::ViderForeuse,
        TUTO_RETIRER_ROBOTS => Action::RetirerRobot { position: 0 },
        TUTO_AFFECTER_MAINTENANCE => Action::AffecterMaintenance,
        TUTO_REPARER_BASE => Action::ReparerBase,
        TUTO_RETAPER => Action::Ameliorer {
            batiment: IdBatiment::Foreuse,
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
        TUTO_REPRENDRE_ROBOTS => Action::RetirerMaintenance,
        TUTO_REMETTRE_FOREUSE => Action::PoserRobot { generation: 0 },
        TUTO_DECHARGER => Action::Decharger { flotte: 0 },
        TUTO_RELANCER_PERIMETRE => relancer(IdBatiment::Perimetre),
        TUTO_POSER_TOURELLES => Action::PoserTourelle { generation: 0 },
        TUTO_RAFFINER => Action::ChargerRaffinerie {
            kg: etat.stock("minerai_brut"),
        },
        TUTO_RELANCER_RECYCLEUR => relancer(IdBatiment::Recycleur),
        TUTO_CHARGER_SCORIES => Action::ChargerRecycleur {
            kg: etat.stock(&d.production.recycleur.objet),
        },
        TUTO_RECYCLAGE_AUTO => Action::RecyclageAuto { actif: true },
        etape => {
            let [x, y] = destination_attendue(d, etape).unwrap_or(d.carte.base);
            Action::Deplacer { flotte: 0, x, y }
        }
    }
}

/// Une partie jouée d'une traite jusqu'à la moitié de la prise en main (D541) : la base est
/// retapée, il reste la Centrale à pousser. Outil de test, pour ne pas tout rejouer.
pub fn mi_parcours(maintenant: i64) -> Result<EtatBase, Refus> {
    let d = donnees();
    let mut etat = EtatBase::arrivee_avec(d, maintenant);
    while etat.tutoriel < TUTO_REGLER_CHARGE {
        let geste = geste_attendu(d, &etat);
        jouer(&mut etat, &geste, maintenant)?;
    }
    etat.metropole = d.ville_proche().id.clone();
    Ok(etat)
}

#[cfg(test)]
mod tests {
    use super::*;

    const T0: i64 = 1_000_000;

    fn base() -> EtatBase {
        EtatBase::neuve(T0)
    }

    #[test]
    fn premiere_amelioration_puis_recharge() {
        let mut etat = base();
        let action = Action::Ameliorer {
            batiment: IdBatiment::Centrale,
        };
        jouer(&mut etat, &action, T0).expect("permise");
        assert_eq!(etat.niveau(IdBatiment::Centrale), 1);
        assert_eq!(etat.tx, 5000 - 300);
        // Recharge vers le niveau 1 : 1 minute.
        assert_eq!(
            jouer(&mut etat, &action, T0 + 59),
            Err(Refus::RechargeEnCours)
        );
        // Vers le niveau 2 : 354 TX et 6 kg de lingots de fer, que la base n'a pas encore.
        assert_eq!(
            jouer(&mut etat, &action, T0 + 60),
            Err(Refus::MateriauxInsuffisants)
        );
        etat.ajouter("lingot_fer", 6.0);
        jouer(&mut etat, &action, T0 + 60).expect("permise");
        assert_eq!(etat.niveau(IdBatiment::Centrale), 2);
        assert_eq!(etat.tx, 5000 - 300 - 354);
        assert_eq!(etat.stock("lingot_fer"), 0.0);
    }

    #[test]
    fn le_cpu_limite_les_ameliorations() {
        let mut etat = base();
        etat.tx = 1_000_000;
        // 2 humains = 6 CPU : six bâtiments au niveau 1, pas un de plus.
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

    #[test]
    fn monter_la_premiere_ligne_gen_1() {
        let mut etat = base();
        let poser = |piece| Action::PoserEquipement {
            ligne: 0,
            piece,
            generation: 1,
        };
        // Gen I demande une Centrale de niveau 1.
        assert_eq!(
            jouer(&mut etat, &poser(Piece::Pompe), T0),
            Err(Refus::GenerationTropHaute)
        );
        jouer(
            &mut etat,
            &Action::Ameliorer {
                batiment: IdBatiment::Centrale,
            },
            T0,
        )
        .unwrap();
        // Un équipement à la fois : la ligne attend entre deux installations (D537).
        let delai = donnees().centrale.installation_s;
        let mut quand = T0;
        for piece in Piece::TOUTES {
            jouer(&mut etat, &poser(piece), quand).unwrap();
            quand += delai;
        }
        // L'équipement d'origine est rangé à l'Entrepôt (D317).
        assert_eq!(etat.stock("pompe_0"), 1.0);
        assert_eq!(etat.stock("chaudiere_1"), 0.0);
        let bilan = bilan::calculer(&etat);
        assert!((bilan.centrale.net_mw - 78.0).abs() < 1e-9);
        // Plus de pompe Gen I à l'Entrepôt.
        assert_eq!(
            jouer(&mut etat, &poser(Piece::Pompe), quand),
            Err(Refus::ObjetAbsent)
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

    /// D540 : pas de surcadence pendant la prise en main, chapitre libre compris.
    #[test]
    fn pas_de_surcadence_pendant_la_prise_en_main() {
        let mut etat = base();
        let regler = |charge_pct| Action::ReglerPuissance {
            mode: Mode::Manuel,
            charge_pct,
        };
        etat.tutoriel = TUTO_LIBRE;
        assert_eq!(
            jouer(&mut etat, &regler(105), T0),
            Err(Refus::DemandeInvalide)
        );
        jouer(&mut etat, &regler(95), T0).unwrap();
        etat.tutoriel = TUTO_FINI;
        jouer(&mut etat, &regler(105), T0 + 300).unwrap();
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
        // Retirer le Régulateur ramène en MANUEL, à la charge du moment.
        jouer(&mut etat, &Action::RetirerOutil { emplacement: 0 }, T0 + 10).unwrap();
        assert_eq!(etat.centrale.mode, Mode::Manuel);
        assert_eq!(etat.centrale.charge_pct, 100);
        assert_eq!(etat.stock("regulateur"), 1.0);
    }

    #[test]
    fn combustible_entre_entrepot_et_centrale() {
        let mut etat = base();
        // Stock déjà plein (1 t) : on peut dépasser jusqu'à 130 %, pas plus.
        etat.ajouter("charbon", 500.0);
        jouer(
            &mut etat,
            &Action::AjouterCombustible {
                combustible: Combustible::Charbon,
                kg: 500.0,
            },
            T0,
        )
        .unwrap();
        assert!((etat.centrale.stock_de(Combustible::Charbon) - 1300.0).abs() < 1e-9);
        assert!((etat.stock("charbon") - 200.0).abs() < 1e-9);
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
        assert!((etat.stock("charbon") - 1500.0).abs() < 1e-9);
    }

    #[test]
    fn acheter_et_vendre() {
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
        // Une heure plus tard, la Raffinerie en a sorti 20 kg de ferrite, vendus 1 TX le kg (arrondi en dessous).
        jouer(
            &mut etat,
            &Action::Vendre {
                objet: "ferrite".into(),
                compagnie: "sellr".into(),
                quantite: 20.0,
            },
            T0 + 3600,
        )
        .unwrap();
        // Le cargo de Sellr est en route : 20 TX bruts, 4 de taxe (20 %), le reste part en course.
        assert_eq!(etat.tx, 5000 - 800);
        assert_eq!(etat.commandes.len(), 1);
        assert_eq!(etat.commandes[0].brut_tx, 20);
        assert_eq!(etat.commandes[0].taxe_tx, 4);
        assert_eq!(etat.commandes[0].net_tx, 0);
        assert_eq!(
            jouer(
                &mut etat,
                &Action::Vendre {
                    objet: "ferrite".into(),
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

    /// D553 : un combustible acheté arrive par cargo, avec sa livraison ; il va droit dans la Centrale
    /// tant qu'elle a de la place, le reste à l'Entrepôt.
    #[test]
    fn un_combustible_achete_arrive_dans_la_centrale() {
        let mut etat = base();
        etat.centrale.stock.insert(Combustible::Charbon, 200.0);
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
        temps::avancer(&mut etat, T0 + 90);
        let d = donnees();
        let capacite = d.centrale.capacite_stock_kg(0);
        assert!((etat.centrale.stock_total_kg() - capacite).abs() < 1e-6);
        assert!(etat.stock("charbon") > 150.0 && etat.stock("charbon") < 200.0);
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
            jouer(&mut etat, &contrat("total"), T0),
            Err(Refus::DemandeInvalide)
        );
        jouer(&mut etat, &contrat("sellr"), T0).unwrap();
        assert_eq!(etat.tx, 5000 - 150);
        assert!(etat.contrat_actif("sellr", T0));
        jouer(&mut etat, &vendre(1000.0), T0).unwrap();
        assert_eq!(etat.commandes[0].course_tx, 0);
        assert_eq!(etat.commandes[0].net_tx, 400);
        jouer(&mut etat, &contrat("sellr"), T0 + 100).unwrap();
        assert_eq!(etat.contrats["sellr"], T0 + 14 * 86_400);
        // À la fin du contrat, la course revient.
        let apres = T0 + 14 * 86_400;
        jouer(&mut etat, &vendre(1000.0), apres).unwrap();
        assert_eq!(etat.commandes.last().unwrap().course_tx, 20);
        let mut pauvre = base();
        pauvre.tx = 100;
        assert_eq!(
            jouer(&mut pauvre, &contrat("cashcaillou"), T0),
            Err(Refus::TxInsuffisants)
        );
    }

    #[test]
    fn robots_et_places() {
        let mut etat = base();
        etat.ajouter("robx_1", 10.0);
        // Niveau 0 : 3 places, 2 déjà prises. Un lot qui ne tient pas en entier ne pose rien.
        let poser = Action::PoserRobot { generation: 1 };
        let deux = Action::Lot {
            actions: vec![poser.clone(); 2],
        };
        assert_eq!(jouer(&mut etat, &deux, T0), Err(Refus::PlusDePlace));
        assert_eq!(etat.foreuse.robots.len(), 2);
        jouer(&mut etat, &poser, T0).unwrap();
        jouer(&mut etat, &Action::RetirerRobot { position: 0 }, T0).unwrap();
        assert_eq!(etat.foreuse.robots.len(), 2);
        assert_eq!(etat.stock("robx_1"), 10.0);
        // Dès le niveau 1 : une case de 6.
        assert_eq!(donnees().production.foreuse.places_robots(1), 6);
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
        // Une base enregistrée avant le hangar se relit sans erreur.
        let mut ancien = serde_json::to_value(base()).unwrap();
        // D545 : seul le nom du véhicule était enregistré ; il est complet.
        ancien["hangar"] = serde_json::json!(["buggy"]);
        let relu: EtatBase = serde_json::from_value(ancien.clone()).unwrap();
        assert!(relu.hangar[0].complet(d));
        ancien.as_object_mut().unwrap().remove("hangar");
        assert_eq!(serde_json::from_value::<EtatBase>(ancien).unwrap(), base());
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
            generation: 1,
        };
        jouer(&mut etat, &poser(0), T0).unwrap();
        let retirer = Action::RetirerEquipement {
            ligne: 0,
            piece: Piece::Turbine,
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
                generation: 1,
            },
            T0,
        )
        .unwrap();
        // Une pompe Gen I est posée : impossible de redescendre au niveau 0.
        assert_eq!(
            jouer(
                &mut etat,
                &Action::Retrograder { batiment: centrale },
                T0 + 60
            ),
            Err(Refus::EmplacementsOccupes)
        );
        jouer(
            &mut etat,
            &Action::RetirerEquipement {
                ligne: 0,
                piece: Piece::Pompe,
            },
            T0 + 60,
        )
        .unwrap();
        jouer(
            &mut etat,
            &Action::Retrograder { batiment: centrale },
            T0 + 60,
        )
        .unwrap();
        assert_eq!(etat.niveau(centrale), 0);
        // 80 % des 300 TX du niveau 1 sont rendus.
        assert_eq!(etat.tx, 5000 - 300 + 240);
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
        // Le Commandement, puis les Quais : sans eux, aucune société ne peut venir.
        assert!(!etat.connecte(IdBatiment::Quai));
        jouer(&mut etat, &relancer(IdBatiment::Commandement), 5).unwrap();
        assert!(etat.connecte(IdBatiment::Quai));
        assert!(!etat.connecte(IdBatiment::Entrepot));
        jouer(&mut etat, &relancer(IdBatiment::Quai), 5).unwrap();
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
        assert_eq!(etat.tx, 0);
        assert_eq!(etat.tutoriel, TUTO_RELANCER_FOREUSE);
        let poser = Action::PoserRobot { generation: 0 };
        assert_eq!(jouer(&mut etat, &poser, 5003), Err(Refus::DemandeInvalide));
        jouer(&mut etat, &relancer(IdBatiment::Foreuse), 5003).unwrap();
        jouer(&mut etat, &visiter(LieuVisite::Entrepot), 5004).unwrap();
        jouer(&mut etat, &poser, 5005).unwrap();
        jouer(&mut etat, &poser, 5006).unwrap();
        assert_eq!(etat.tutoriel, TUTO_POSER_ROBOTS);
        assert_eq!(etat.degats_pct, 99.0);
        // Au troisième robot posé, Repair arrive : 99 − 74 = 25 % de dégâts.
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
        assert_eq!(etat.tutoriel, TUTO_RETIRER_ROBOTS);

        // Les trois robots quittent la Foreuse pour l'équipe de maintenance.
        let retirer = trois(Action::RetirerRobot { position: 0 });
        jouer(&mut etat, &retirer, 5008).unwrap();
        assert_eq!(etat.tutoriel, TUTO_AFFECTER_MAINTENANCE);
        // Ils ne peuvent plus retourner à la Foreuse : l'étape suivante serait impossible (D538).
        assert_eq!(jouer(&mut etat, &poser, 5008), Err(Refus::DemandeInvalide));
        jouer(&mut etat, &trois(Action::AffecterMaintenance), 5009).unwrap();
        assert_eq!(etat.commandement.maintenance.len(), 3);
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
        assert_eq!(etat.tx, 80);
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

        // L'équipe de maintenance répare : 3 robots × 2 points par heure.
        crate::temps::avancer(&mut etat, 5010 + 3600);
        assert!((etat.degats_pct - 19.0).abs() < 0.05, "{}", etat.degats_pct);

        // D544 : le Buggy, la première flotte, la mission.
        let mut t = 10_000;
        assert!(etat.connecte(IdBatiment::Spatioport));
        jouer(&mut etat, &relancer(IdBatiment::Spatioport), t).unwrap();
        assert_eq!(etat.hangar[0].equipements, vec!["veh_poste"]);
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
        // Générateur, turbine, deux cellules d'énergie, un moteur Z8 (D546).
        while etat.tutoriel == TUTO_CHARGER_PIECES {
            let geste = geste_attendu(d, &etat);
            jouer(&mut etat, &geste, t).unwrap();
        }
        assert_eq!(etat.tutoriel, TUTO_MONTER);
        assert_eq!(etat.flottes[0].soute_kg(d), 460.0);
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
        jouer(&mut etat, &monter("veh_turbine"), t).unwrap();
        assert_eq!(
            etat.flottes[0].depart_possible(d),
            Err(Refus::EnergieInsuffisante)
        );
        jouer(&mut etat, &monter("cellule_energie"), t).unwrap();
        jouer(&mut etat, &monter("cellule_energie"), t).unwrap();
        assert_eq!(etat.flottes[0].depart_possible(d), Err(Refus::TropLourd));
        assert_eq!(etat.tutoriel, TUTO_MONTER);
        jouer(&mut etat, &monter("moteur_z8"), t).unwrap();
        let buggy = &etat.flottes[0].vaisseaux[0];
        assert_eq!(buggy.apports(d).cpu, 6);
        assert!((buggy.apports(d).mw - 12.0).abs() < 1e-9);
        assert!((buggy.masse_kg(d) - 1785.0).abs() < 1e-9);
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
        assert_eq!(etat.tx, 80 + 60);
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
        assert_eq!(etat.tx, 140 - 90);
        jouer(&mut etat, &aller(d.carte.base), t).unwrap();

        // Pendant le retour : la base est réparée, les robots reprennent la Foreuse.
        assert_eq!(etat.degats_pct, 0.0);
        jouer(&mut etat, &trois(Action::RetirerMaintenance), t).unwrap();
        jouer(&mut etat, &trois(poser.clone()), t).unwrap();
        assert_eq!(etat.foreuse.robots.len(), 3);
        assert_eq!(etat.tutoriel, TUTO_DECHARGER);
        let decharger = Action::Decharger { flotte: 0 };
        assert_eq!(jouer(&mut etat, &decharger, t), Err(Refus::FlotteEnRoute));
        t += 300;
        jouer(&mut etat, &decharger, t).unwrap();
        assert!(etat.centrale.stock_de(Combustible::Carburant) > 250.0);

        // Le Périmètre, puis la Raffinerie.
        jouer(&mut etat, &relancer(IdBatiment::Perimetre), t).unwrap();
        let tourelle = Action::PoserTourelle { generation: 0 };
        jouer(&mut etat, &trois(tourelle), t).unwrap();
        assert_eq!(etat.horde, None);
        assert_eq!(etat.tutoriel, TUTO_RAFFINER);
        let bilan = bilan::calculer(&etat);
        assert!(bilan.alimentation_prioritaire > 0.999);
        let charger = Action::ChargerRaffinerie { kg: 150.0 };
        jouer(&mut etat, &charger, t).unwrap();
        assert_eq!(etat.stock("teidite"), 15.0);
        assert_eq!(etat.stock("scories"), 37.5);
        assert_eq!(etat.tutoriel, TUTO_RELANCER_RECYCLEUR);

        // D552 : les déchets. Le Recycleur se rebranche, on lui donne les scories, il les broie.
        assert_eq!(
            jouer(&mut etat, &Action::ChargerRecycleur { kg: 10.0 }, t),
            Err(Refus::DemandeInvalide)
        );
        jouer(&mut etat, &relancer(IdBatiment::Recycleur), t).unwrap();
        assert_eq!(etat.tutoriel, TUTO_CHARGER_SCORIES);
        jouer(&mut etat, &Action::ChargerRecycleur { kg: 1000.0 }, t).unwrap();
        assert_eq!(etat.stock("scories"), 0.0);
        assert!((etat.stock("ferraille") - 37.5 * 0.1).abs() < 1e-9);
        assert_eq!(etat.tutoriel, TUTO_RECYCLAGE_AUTO);
        assert_eq!(
            jouer(&mut etat, &Action::RecyclageAuto { actif: false }, t),
            Err(Refus::DemandeInvalide)
        );
        assert!(!etat.recycleur.auto);
        jouer(&mut etat, &Action::RecyclageAuto { actif: true }, t).unwrap();
        assert!(etat.recycleur.auto);
        assert_eq!(etat.tutoriel, TUTO_LIBRE);

        // Ensuite on marque la mission qu'on veut, sauf celle déjà faite.
        assert_eq!(
            jouer(&mut etat, &suivre("caisses_perdues"), t),
            Err(Refus::MissionDejaFaite)
        );
        jouer(&mut etat, &suivre("courrier_urgent"), t).unwrap();
        // D545 : un véhicule désossé ne part plus ; ses pièces sont dans la soute, puis à l'Entrepôt.
        let demonter = Action::DemonterEquipement {
            flotte: 0,
            position: 0,
            objet: "veh_turbine".into(),
        };
        jouer(&mut etat, &demonter, t).unwrap();
        assert_eq!(
            jouer(&mut etat, &aller(caisses.livraison), t),
            Err(Refus::VehiculeIncomplet)
        );
        jouer(&mut etat, &decharger, t).unwrap();
        assert_eq!(etat.stock("veh_turbine"), 1.0);
        // La Raffinerie ne prend que ce qu'on lui donne.
        assert_eq!(
            bilan::calculer(&etat).machines[&IdBatiment::Raffinerie].debit_h,
            0.0
        );
    }

    /// D547 : les équipements d'un véhicule et sa soute s'améliorent, à la base, en TX.
    /// D548 : chaque ligne du Centre d'exploitation minière choisit sa source ; seule celle du
    /// sous-sol est ouverte pour l'instant.
    #[test]
    fn une_ligne_de_la_mine_change_de_source() {
        let mut etat = base();
        etat.tutoriel = TUTO_LIBRE;
        let choisir = |ligne, source: &str| Action::ChoisirSource {
            ligne,
            source: source.into(),
        };
        assert_eq!(
            jouer(&mut etat, &choisir(0, "hematite"), T0),
            Err(Refus::SourceFermee)
        );
        assert_eq!(
            jouer(&mut etat, &choisir(5, "sous_sol"), T0),
            Err(Refus::EmplacementInconnu)
        );
        jouer(&mut etat, &choisir(0, "sous_sol"), T0).unwrap();
        assert_eq!(etat.foreuse.sources, vec!["sous_sol".to_string()]);
        // D549 : avec son gisement, la ligne puise une seule roche.
        etat.foreuse.gisements.push("hematite".into());
        jouer(&mut etat, &choisir(0, "hematite"), T0).unwrap();
        assert_eq!(etat.foreuse.sources, vec!["hematite".to_string()]);
        assert_eq!(
            jouer(&mut etat, &choisir(0, "mine_fer"), T0),
            Err(Refus::DemandeInvalide)
        );
    }

    /// D555 : une flotte arrêtée sur un gisement le prospecte ; la mine peut alors y puiser.
    #[test]
    fn un_gisement_se_prospecte() {
        let d = donnees();
        let mut etat = base();
        etat.tutoriel = TUTO_FINI;
        if etat.flottes.is_empty() {
            etat.flottes.push(Flotte::vide(d));
        }
        etat.flottes[0]
            .vaisseaux
            .push(Vaisseau::d_usine(d, "buggy"));
        let prospecter = Action::Prospecter { flotte: 0 };
        assert_eq!(jouer(&mut etat, &prospecter, T0), Err(Refus::PasSurPlace));
        let charbon = d.carte.gisements.iter().find(|g| g.roche == "charbon_brut");
        let [x, y] = charbon.unwrap().point;
        jouer(&mut etat, &Action::Deplacer { flotte: 0, x, y }, T0).unwrap();
        assert_eq!(
            jouer(&mut etat, &prospecter, T0 + 1),
            Err(Refus::FlotteEnRoute)
        );
        let arrivee = etat.flottes[0].trajet.as_ref().unwrap().arrivee;
        assert!(arrivee - T0 < 3600, "{} s", arrivee - T0);
        jouer(&mut etat, &prospecter, arrivee).unwrap();
        assert_eq!(etat.foreuse.gisements, vec!["charbon_brut".to_string()]);
        assert_eq!(
            jouer(&mut etat, &prospecter, arrivee),
            Err(Refus::GisementConnu)
        );
        let choisir = Action::ChoisirSource {
            ligne: 0,
            source: "charbon_brut".into(),
        };
        jouer(&mut etat, &choisir, arrivee).unwrap();
        assert_eq!(etat.foreuse.sources[0], "charbon_brut");
    }

    /// D552 : le Recycleur broie d'abord ce qu'on lui donne (son stockage, pas l'Entrepôt), puis, en
    /// automatique, les scories de l'Entrepôt. Il en récupère 10 % en ferraille.
    #[test]
    fn le_recycleur_broie_ce_qu_on_lui_donne_puis_l_entrepot() {
        let d = donnees();
        let mut etat = base();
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
        assert!((etat.stock("ferraille") - 2000.0 * 0.1).abs() < 1e-6);
        // En automatique, il se sert dans l'Entrepôt.
        jouer(
            &mut etat,
            &Action::RecyclageAuto { actif: true },
            T0 + 100 * 3600,
        )
        .unwrap();
        assert!(bilan::calculer(&etat).machines[&IdBatiment::Recycleur].debit_h > 0.0);
        temps::avancer(&mut etat, T0 + 300 * 3600);
        assert!(etat.stock("scories") < 1e-6);
        assert!((etat.stock("ferraille") - (2000.0 + scories) * 0.1).abs() < 1e-6);
    }

    #[test]
    fn un_equipement_de_vehicule_s_ameliore() {
        let d = donnees();
        let mut etat = base();
        etat.tutoriel = TUTO_FINI;
        if etat.flottes.is_empty() {
            etat.flottes.push(Flotte::vide(d));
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
        etat.tx = 10;
        assert_eq!(
            jouer(&mut etat, &up("soute"), T0),
            Err(Refus::TxInsuffisants)
        );
    }

    /// D123, D545 : une flotte roule ou vole ; les véhicules terrestres volent en soute, ou pas du tout.
    #[test]
    fn pas_de_flotte_mixte() {
        let mut d = donnees().clone();
        let mut cargo = d.flottes.vaisseaux[0].clone();
        cargo.id = "cargo".into();
        cargo.domaine = crate::donnees::Domaine::Air;
        cargo.transporte = 1;
        d.flottes.vaisseaux.push(cargo);
        let possible = |modeles: &[&str]| {
            let vaisseaux: Vec<_> = modeles.iter().map(|m| Vaisseau::carcasse(m)).collect();
            flottes::melange_possible(&d, &vaisseaux)
        };
        assert!(possible(&["buggy", "buggy"]));
        assert!(possible(&["cargo", "buggy"]));
        assert!(!possible(&["cargo", "buggy", "buggy"]));
    }

    /// D541 : la reprise à mi-parcours rend la base qu'on aurait en jouant.
    #[test]
    fn la_reprise_a_mi_parcours() {
        let etat = mi_parcours(T0).unwrap();
        assert_eq!(etat.tutoriel, TUTO_REGLER_CHARGE);
        assert_eq!(etat.tx, 80);
        assert_eq!(etat.degats_pct, 25.0);
        assert_eq!(etat.niveau(IdBatiment::Foreuse), 1);
        assert_eq!(etat.commandement.maintenance.len(), 3);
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
            clics.push(Action::RetirerEquipement { ligne: 0, piece });
        }
        for objet in ["minerai_brut", "robx_0", "charbon"] {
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
            Action::PoserRobot { generation: 0 },
            Action::RetirerRobot { position: 0 },
            Action::ViderForeuse,
            Action::AffecterMaintenance,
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
            Action::Prospecter { flotte: 0 },
            Action::AcheterSurPlace {
                flotte: 0,
                objet: "carburant".into(),
                quantite: 1.0,
            },
            Action::PoserTourelle { generation: 0 },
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
}
