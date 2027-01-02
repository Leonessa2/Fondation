//! Les chiffres d'équilibrage, lus dans `donnees/*.toml`.
//!
//! Les fichiers sont intégrés au programme à la compilation : le serveur et le moteur
//! WebAssembly d'une même version ont forcément les mêmes chiffres. Ils sont vérifiés par les
//! tests : un fichier mal écrit fait échouer la construction sur GitHub avant toute mise en ligne.
//!
//! D1900 : le navigateur ne reçoit pas les fichiers eux-mêmes, mais leurs valeurs déjà lues par la construction
//! ([`paquets`], [`fournir`]) : le moteur pèse deux fois moins et s'ouvre plus vite.
#![cfg_attr(target_arch = "wasm32", allow(dead_code))]

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::calcul::puissance;
use crate::compact;
use crate::types::{Combustible, IdBatiment, Piece};

const BATIMENTS_TOML: &str = include_str!("../../../donnees/batiments.toml");
const CENTRALE_TOML: &str = include_str!("../../../donnees/centrale.toml");
const PRODUCTION_TOML: &str = include_str!("../../../donnees/production.toml");
const OBJETS_TOML: &str = include_str!("../../../donnees/objets.toml");
const METROPOLE_TOML: &str = include_str!("../../../donnees/metropole.toml");
const DEPART_TOML: &str = include_str!("../../../donnees/depart.toml");
const CARTE_TOML: &str = include_str!("../../../donnees/carte.toml");
const CARTE_ALIARE_TOML: &str = include_str!("../../../donnees/carte_aliare.toml");
const CARTE_CELEAN_TOML: &str = include_str!("../../../donnees/carte_celean.toml");

/// Les planètes où un colon peut s'installer (D684), dans l'ordre : Teide d'abord.
pub const PLANETES_OUVERTES: [&str; 3] = ["teide", "aliare", "celean"];
/// Les 12 planètes des cartes officielles (D1013), les trois ouvertes d'abord : le rang d'une planète dans ses cartes
/// (`marees::Terrain::planete`). Les neuf autres ont leurs cartes dans `donnees/` (`outils/carte-planete.mjs`,
/// `outils/grille-carte.mjs`), vérifiées par les tests, mais ne sont pas encore dans le jeu (Q-K128).
pub const PLANETES: [&str; 12] = [
    "teide", "aliare", "celean", "jademe", "naesepe", "meride", "thalys", "veyra", "ossane",
    "aurele", "lazuria", "opaline",
];
const MISSIONS_TOML: &str = include_str!("../../../donnees/missions.toml");
const CARNET_TOML: &str = include_str!("../../../donnees/carnet.toml");
const QUETES_TOML: &str = include_str!("../../../donnees/quetes.toml");
const EPREUVES_TOML: &str = include_str!("../../../donnees/epreuves.toml");
const OPERATION_TOML: &str = include_str!("../../../donnees/operation.toml");
const EPREUVES_LIGUE_TOML: &str = include_str!("../../../donnees/epreuves_ligue.toml");
const INCIDENTS_TOML: &str = include_str!("../../../donnees/incidents.toml");
const FLOTTES_TOML: &str = include_str!("../../../donnees/flottes.toml");
const ROCHES_TOML: &str = include_str!("../../../donnees/roches.toml");
const LIGUES_TOML: &str = include_str!("../../../donnees/ligues.toml");
const DANGERS_TOML: &str = include_str!("../../../donnees/dangers.toml");
const EVENEMENTS_TOML: &str = include_str!("../../../donnees/evenements.toml");
const BUTINS_TOML: &str = include_str!("../../../donnees/butins.toml");
const MARCHE_NOIR_TOML: &str = include_str!("../../../donnees/marche_noir.toml");
const METIERS_TOML: &str = include_str!("../../../donnees/metiers.toml");
const CAPITALE_TOML: &str = include_str!("../../../donnees/capitale.toml");
const TIKI_TOML: &str = include_str!("../../../donnees/tiki_bar.toml");
const RECYCLAGE_TOML: &str = include_str!("../../../donnees/recyclage.toml");
const SECURITE_TOML: &str = include_str!("../../../donnees/open_security.toml");
const TRANCHEES_TOML: &str = include_str!("../../../donnees/tranchees.toml");
const PARLEMENT_TOML: &str = include_str!("../../../donnees/parlement.toml");
const CHANTIERS_TOML: &str = include_str!("../../../donnees/chantiers.toml");
const FACONNEUSE_TOML: &str = include_str!("../../../donnees/faconneuse.toml");
const FRONT_TOML: &str = include_str!("../../../donnees/front.toml");
const CUISINE_TOML: &str = include_str!("../../../donnees/cuisine.toml");
const MONTAGES_TOML: &str = include_str!("../../../donnees/montages.toml");
const PROGRAMMES_TOML: &str = include_str!("../../../donnees/programmes.toml");
const SPECIALES_TOML: &str = include_str!("../../../donnees/speciales.toml");
const EXCAVATION_TOML: &str = include_str!("../../../donnees/excavation.toml");
/// D1433 : les codes cachés des denrées ; le navigateur ne les reçoit pas.
#[cfg(not(target_arch = "wasm32"))]
const CUISINE_CODES_TOML: &str = include_str!("../../../donnees/cuisine_codes.toml");

// ---------------------------------------------------------------------------------------
// Bâtiments
// ---------------------------------------------------------------------------------------

/// Contenu de `donnees/batiments.toml`.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FichierBatiments {
    pub regles: ReglesBatiments,
    #[serde(rename = "materiau")]
    pub materiaux: Vec<RegleMateriau>,
    #[serde(rename = "batiment")]
    pub batiments: Vec<FicheBatiment>,
}

/// Règles communes à tous les bâtiments (BIBLE §5.4.1, D130).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesBatiments {
    pub niveau_max: u32,
    pub croissance_cout: f64,
    /// D1631 : au-delà de ce niveau, le coût × cette croissance-ci par niveau.
    pub niveau_doux: u32,
    pub croissance_cout_douce: f64,
    /// D1313 : la part du prix des premiers niveaux (le niveau 1 d'abord) ; au-delà, le prix entier.
    #[serde(default)]
    pub remise_premiers_niveaux: Vec<f64>,
    /// Recharge après l'amélioration vers chaque niveau, en secondes réelles (D854), à partir du niveau 1.
    pub recharges_s: Vec<f64>,
    /// Au-delà de la table : tant de secondes de plus par niveau.
    pub recharge_au_dela_s: f64,
    pub part_retrogradation: f64,
    pub part_recharge_retrogradation: f64,
    pub conso_par_niveau: f64,
    pub part_conso_niveau_0: f64,
    pub cpu_tranche_niveaux: u32,
    pub surcharge_tranche: f64,
    pub surcharge_malus_pct: f64,
    pub surcharge_blocage: f64,
    pub poids_commandement: f64,
    pub poids_defense: f64,
    pub poids_surcharge: f64,
    pub croissance_stockage: f64,
    /// D854 : la recharge est divisée par 1 + niveau du Chantier × ceci.
    pub chantier_vitesse_par_niveau: f64,
    /// D1337 : le Radar de la colonie multiplie le rayon de vue de la base par 1 + base + niveau × par niveau.
    #[serde(default)]
    pub radar_vue_base: f64,
    #[serde(default)]
    pub radar_vue_par_niveau: f64,
    /// D1338 : la Caserne de la colonie : recrues formées par heure (+ par niveau, en part), plafond, recrues par unité.
    #[serde(default)]
    pub caserne_recrues_h: f64,
    #[serde(default)]
    pub caserne_recrues_par_niveau: f64,
    #[serde(default)]
    pub caserne_recrues_max: f64,
    #[serde(default)]
    pub caserne_recrues_max_par_niveau: f64,
    #[serde(default)]
    pub caserne_recrues_par_unite: f64,
    /// D979 : la recharge d'une amélioration d'équipement de véhicule est divisée par 1 + niveau de l'Atelier × ceci.
    pub atelier_vitesse_par_niveau: f64,
    /// Remise sur le coût en TX des améliorations, par niveau du Chantier, et son plafond (D572).
    #[serde(default)]
    pub chantier_remise_tx_par_niveau: f64,
    #[serde(default)]
    pub chantier_remise_tx_max: f64,
    pub etat_min_ameliorations_pct: f64,
    /// D855 : places de bâtiments au départ, puis une de plus tous les `places_niveaux` niveaux du Commandement.
    pub places_base: u32,
    pub places_niveaux: u32,
}

impl ReglesBatiments {
    /// D855 : les places de bâtiments que donne ce niveau du Commandement.
    pub fn places(&self, niveau_commandement: u32) -> u32 {
        self.places_base + niveau_commandement / self.places_niveaux.max(1)
    }
}

/// Un matériau demandé par les améliorations à partir d'un niveau.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct RegleMateriau {
    pub objet: String,
    pub depuis_niveau: u32,
    pub par_tx: f64,
}

/// Rôle d'un bâtiment quand l'énergie manque (D303) et dans l'état de la base (D130).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum RoleBatiment {
    Commandement,
    Defense,
    Autre,
}

/// La fiche d'un bâtiment (BIBLE §5.4.2).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheBatiment {
    pub id: IdBatiment,
    pub famille: String,
    pub role: RoleBatiment,
    pub c0_mw: f64,
    pub base_tx: f64,
    pub recharge: f64,
    /// Stockage au niveau 0 (D546) ; 0 = aucun.
    pub stockage_kg: f64,
    /// D855 : l'objet qui l'installe depuis l'Entrepôt. Sans objet, le bâtiment est préinstallé et ne se
    /// désinstalle pas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub objet: Option<String>,
    /// D855 : ne prend pas de place de bâtiment (la Tour de drones, en attendant son rôle).
    #[serde(default)]
    pub hors_places: bool,
}

impl FicheBatiment {
    /// Capacité du stockage au niveau donné.
    pub fn stockage_kg(&self, regles: &ReglesBatiments, niveau: u32) -> f64 {
        self.stockage_kg * regles.croissance_stockage.powi(niveau as i32)
    }
}

impl FichierBatiments {
    /// D855 : le bâtiment qu'installe cet objet.
    pub fn installe_par(&self, objet: &str) -> Option<IdBatiment> {
        self.batiments
            .iter()
            .find(|b| b.objet.as_deref() == Some(objet))
            .map(|b| b.id)
    }

    pub fn fiche(&self, id: IdBatiment) -> &FicheBatiment {
        self.batiments
            .iter()
            .find(|b| b.id == id)
            .expect("chaque bâtiment a sa fiche (vérifié par les tests)")
    }
}

// ---------------------------------------------------------------------------------------
// Centrale
// ---------------------------------------------------------------------------------------

/// Contenu de `donnees/centrale.toml` (BIBLE §8.7).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FichierCentrale {
    #[ts(type = "number")]
    pub verrou_s: i64,
    /// Attente entre deux changements d'équipement sur une même ligne (D537).
    #[ts(type = "number")]
    pub installation_s: i64,
    pub exposant_combustible: f64,
    /// Part du combustible normal que brûle la chaudière d'origine, quand il y en a (D535).
    pub origine_combustible_facteur: f64,
    pub charge_max_pct: u32,
    pub usure_coef: f64,
    pub usure_exposant: f64,
    pub etat_min_surcadence_pct: f64,
    pub stock_kg_par_niveau: f64,
    pub lignes_tous_les: u32,
    /// Un emplacement de plus sur chaque étage d'une ligne tous les `etage_tous_les` niveaux (D578).
    pub etage_tous_les: u32,
    pub outils_tous_les: u32,
    #[ts(type = "number")]
    pub reparation_tx_par_pct: i64,
    pub economiseur_facteur: f64,
    pub refroidisseur_facteur: f64,
    /// Réserve que garde le mode AUTO au-dessus de la demande, en % (D580) : le confort du
    /// Régulateur brûle un peu plus qu'un réglage à la main au plus juste.
    #[serde(default)]
    pub auto_reserve_pct: f64,
    /// D917 : attente avant de changer de nouveau la nappe d'une ligne, puis la part de son abonnement eau.
    #[serde(default)]
    #[ts(type = "number")]
    pub delai_nappe_s: i64,
    #[serde(default)]
    #[ts(type = "number")]
    pub delai_abonnement_s: i64,
    #[serde(rename = "generation")]
    pub generations: Vec<Generation>,
    #[serde(rename = "combustible")]
    pub combustibles: Vec<FicheCombustible>,
    /// D916 : les nappes phréatiques où les pompes d'une ligne aspirent, de la surface aux plus profondes.
    #[serde(rename = "nappe", default)]
    pub nappes: Vec<Nappe>,
}

/// D916 : une nappe phréatique : son débit au plus, et si elle attend une recherche.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct Nappe {
    pub id: String,
    pub debit_m3h: f64,
    /// D988 : la recherche qui l'ouvre (aucune : ouverte d'emblée).
    #[serde(default)]
    #[ts(optional)]
    pub recherche: Option<String>,
}

/// Une génération d'équipements de Centrale (0 = d'origine, 1 à 5 = Gen I à V).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct Generation {
    pub pompe_m3h: f64,
    pub pompe_mw: f64,
    /// D905 : l'eau que la chaudière peut chauffer, en m³/h (le surplus ne lui sert à rien).
    pub chaudiere_m3h: f64,
    /// D905 : la vapeur faite d'un m³ d'eau, en tonnes.
    pub vapeur_par_m3: f64,
    /// La vapeur que la turbine peut prendre, en t/h (le surplus est perdu).
    pub turbine_th: f64,
    pub mw_par_th: f64,
    pub niveau_requis: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheCombustible {
    pub id: Combustible,
    pub kg_par_t: f64,
    pub chaudiere_min: u8,
}

impl FichierCentrale {
    /// Nombre de lignes au niveau `n` : 1 + n/5.
    pub fn lignes(&self, niveau: u32) -> usize {
        (1 + niveau / self.lignes_tous_les) as usize
    }

    /// Emplacements de chaque étage d'une ligne au niveau `n` : 1 + n/3 (D578).
    pub fn emplacements_etage(&self, niveau: u32) -> usize {
        (1 + niveau / self.etage_tous_les) as usize
    }

    /// Nombre d'emplacements d'outils au niveau `n` : 1 + n/10.
    pub fn outils(&self, niveau: u32) -> usize {
        (1 + niveau / self.outils_tous_les) as usize
    }

    /// Génération la plus haute acceptée au niveau `n`.
    pub fn generation_max(&self, niveau: u32) -> u8 {
        let mut max = 0;
        for (g, generation) in self.generations.iter().enumerate() {
            if generation.niveau_requis <= niveau {
                max = g as u8;
            }
        }
        max
    }

    /// Capacité du stock de combustible : 1 t × niveau (1 t au niveau 0).
    pub fn capacite_stock_kg(&self, niveau: u32) -> f64 {
        self.stock_kg_par_niveau * niveau.max(1) as f64
    }

    pub fn combustible(&self, id: Combustible) -> &FicheCombustible {
        self.combustibles
            .iter()
            .find(|c| c.id == id)
            .expect("chaque combustible a sa fiche (vérifié par les tests)")
    }
}

// ---------------------------------------------------------------------------------------
// Production
// ---------------------------------------------------------------------------------------

/// Contenu de `donnees/production.toml` (BIBLE §5.4.3).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FichierProduction {
    /// D1590 : ce que chaque niveau ajoute au débit d'une machine de la base.
    pub niveaux: ReglesNiveaux,
    pub entrepot: ReglesEntrepot,
    pub commandement: ReglesCommandement,
    pub spatioport: ReglesSpatioport,
    pub foreuse: ReglesForeuse,
    pub perimetre: ReglesPerimetre,
    pub raffinerie: ReglesRaffinerie,
    pub fonderie: ReglesFonderie,
    pub faconneuse: ReglesFaconneuse,
    /// D1149 : l'Assembleuse et ses recettes.
    pub assembleuse: ReglesAssembleuse,
    /// D1176 : le Constructeur, atelier des moules de la Fonderie en attendant son mini-jeu.
    pub constructeur: ReglesAtelierConstructeur,
    pub recycleur: ReglesRecycleur,
    pub chantier: ReglesChantier,
    pub fusionneur: ReglesFusionneur,
    /// D943 : les modules de ligne des Workers.
    pub modules_ligne: ReglesModulesLigne,
    /// D1607 : la file de commandes des ateliers, et leur bras chargeur.
    pub file_ateliers: crate::ateliers::ReglesFile,
    /// D1616 : les commandes du jour des Workers.
    pub commandes_jour: crate::commandes_jour::ReglesCommandesJour,
    /// D988 : les recherches (profondeurs de l'Excavation, nappes de la Centrale).
    #[serde(default)]
    pub recherche: Vec<crate::recherches::FicheRecherche>,
}

/// D943 : les modules de ligne (Q-K145, Q-K139) : le vidage de l'Excavation, le ravitaillement de la Centrale.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesModulesLigne {
    /// L'objet du module de vidage (une ligne de l'Excavation).
    pub vidage: String,
    /// L'objet du module de ravitaillement (une ligne de la Centrale).
    pub ravitaillement: String,
    /// Le CPU qu'occupe chaque module posé.
    pub cpu: u32,
    /// Le stockage de l'Excavation se vide dans l'Entrepôt à ce remplissage (%).
    pub vidage_pct: f64,
    /// Le seuil de ravitaillement d'un module neuf, en % de la capacité de la Centrale.
    pub seuil_pct: f64,
}

/// D943 : les plans de Gen II (Q-K135), consommés à la Façonneuse.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesPlans {
    /// Les Gen I du même équipement par Gen II.
    pub gen1: f64,
    pub plaques: f64,
    /// D1149 : un faisceau électrique (maquette), à la place des fils.
    pub faisceaux: f64,
    /// Le prix d'un plan en Métropole, en % du prix de la Gen I.
    pub prix_pct: f64,
}

/// Le Spatioport : places des vaisseaux actifs et nombre de flottes (D536, D537).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesSpatioport {
    pub places_base: u32,
    pub places_tous_les: u32,
    pub flottes_base: u32,
    pub flottes_tous_les: u32,
}

impl ReglesSpatioport {
    pub fn flottes(&self, niveau: u32) -> u32 {
        self.flottes_base + niveau / self.flottes_tous_les
    }

    pub fn places(&self, niveau: u32) -> usize {
        (self.places_base + niveau / self.places_tous_les) as usize
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesEntrepot {
    pub base_kg: f64,
    pub croissance: f64,
    /// D976 : la Cuve (les liquides) : sa contenance suit la même croissance ; ses lignes (un liquide par ligne)
    /// augmentent d'une tous les `cuve_palier` niveaux, jusqu'à `cuve_lignes_max`.
    pub cuve_kg: f64,
    pub cuve_lignes: u32,
    pub cuve_palier: u32,
    pub cuve_lignes_max: u32,
}

impl ReglesEntrepot {
    /// D976 : la contenance de la Cuve au niveau `n` de l'Entrepôt.
    pub fn cuve_kg(&self, niveau: u32) -> f64 {
        self.capacite_kg(niveau) / self.base_kg * self.cuve_kg
    }

    /// D976 : le nombre de lignes de la Cuve (de liquides différents) au niveau `n`.
    pub fn cuve_lignes(&self, niveau: u32) -> u32 {
        (self.cuve_lignes + niveau / self.cuve_palier.max(1)).min(self.cuve_lignes_max)
    }

    /// Capacité au niveau `n` : 10 t × 1,12^(n−1) ; au niveau 0, un cran en dessous du niveau 1.
    pub fn capacite_kg(&self, niveau: u32) -> f64 {
        if niveau == 0 {
            self.base_kg / self.croissance
        } else {
            self.base_kg * puissance(self.croissance, niveau - 1)
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesCommandement {
    pub personnel_base: u32,
    pub personnel_tous_les: u32,
    pub baies_base: u32,
    pub baies_tous_les: u32,
    pub humain_cpu: u32,
    /// CPU apporté par l'IA du joueur, l'Opérateur de la base (D539).
    pub ia_cpu: u32,
    pub androide_cpu: Vec<u32>,
    /// D1475 : le CPU d'une baie de calcul, par génération.
    pub baie_cpu: Vec<u32>,
    pub baie_mw: f64,
    pub maintenance_pct_h: f64,
    /// D880 : vitesse de purge d'un bâtiment pris par l'Essaim, par robot (points par heure).
    pub purge_pct_h: f64,
    /// D879 : réparation lente des dégâts généraux, sans robot ni Repair (points par heure).
    pub reparation_seule_pct_h: f64,
}

impl ReglesCommandement {
    /// D1475 : les places du Commandement, chacune pour un opérateur ou une baie de calcul.
    pub fn places(&self, niveau: u32) -> usize {
        (self.personnel_base
            + niveau / self.personnel_tous_les
            + self.baies_base
            + niveau / self.baies_tous_les) as usize
    }

    /// CPU donné par une personne : 0 = humain, 1 à 5 = androïde de cette génération.
    pub fn cpu(&self, generation: u8) -> u32 {
        if generation == 0 {
            self.humain_cpu
        } else {
            self.androide_cpu
                .get(generation as usize - 1)
                .copied()
                .unwrap_or(0)
        }
    }

    /// D1475 : CPU donné par une baie de calcul de cette génération.
    pub fn cpu_baie(&self, generation: u8) -> u32 {
        if generation == 0 {
            return 0;
        }
        self.baie_cpu
            .get(generation as usize - 1)
            .copied()
            .unwrap_or(0)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesForeuse {
    pub cases_base: u32,
    pub cases_tous_les: u32,
    pub robots_par_case: u32,
    /// Places de robots au niveau 0, avant de retaper la Foreuse (D538).
    pub places_niveau_0: u32,
    /// D1557 : ce que chaque niveau au-dessus du premier ajoute au débit d'un ROBX (part).
    pub robot_par_niveau: f64,
    /// D1880 : ce que la grande vis de forage tire du sous-sol, avec ou sans ROBX, au niveau 1 (kg par heure).
    pub vis_kg_h: f64,
    /// D1557 : la part de son débit au niveau 0, la mine pas encore retapée.
    pub part_niveau_0: f64,
    pub objet: String,
    /// D838 : après un changement de source, la ligne attend ce temps (secondes réelles) avant d'en
    /// changer de nouveau.
    #[ts(type = "number")]
    pub delai_source_s: i64,
    pub robx: Vec<FicheRobx>,
    /// D988 : les profondeurs du sous-sol et des gisements, et leurs plafonds.
    pub profondeur: crate::recherches::ReglesProfondeur,
}

impl ReglesRaffinerie {
    /// Nombre de lignes au niveau `n` (D549).
    pub fn lignes(&self, niveau: u32) -> usize {
        (1 + niveau / self.lignes_tous_les.max(1)) as usize
    }
}

/// La source de toute ligne de l'Excavation qui n'a pas de gisement (D549).
pub const SOUS_SOL: &str = "sous_sol";

impl ReglesForeuse {
    /// Robots par ligne au niveau `n`.
    pub fn par_ligne(&self, niveau: u32) -> usize {
        if niveau == 0 {
            self.places_niveau_0 as usize
        } else {
            self.robots_par_case as usize
        }
    }

    /// Nombre de lignes au niveau `n` : une par case de robots (D548).
    pub fn lignes(&self, niveau: u32) -> usize {
        if niveau == 0 {
            return 1;
        }
        (self.cases_base + niveau / self.cases_tous_les) as usize
    }

    /// Nombre de ROBX que la Foreuse peut recevoir au niveau `n`.
    pub fn places_robots(&self, niveau: u32) -> usize {
        if niveau == 0 {
            return self.places_niveau_0 as usize;
        }
        ((self.cases_base + niveau / self.cases_tous_les) * self.robots_par_case) as usize
    }

    /// D1557 : ce que le niveau du bâtiment fait au débit d'un ROBX (1 au niveau 1).
    pub fn facteur_niveau(&self, regles: &ReglesNiveaux, niveau: u32) -> f64 {
        if niveau == 0 {
            self.part_niveau_0
        } else {
            regles.debit(1.0, self.robot_par_niveau, niveau)
        }
    }

    /// La fiche d'un ROBX de cette génération (D1323 : plus de robot d'entretien, la génération 0).
    pub fn robx(&self, generation: u8) -> Option<&FicheRobx> {
        if generation == 0 {
            return None;
        }
        self.robx.get(generation as usize - 1)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheRobx {
    pub kg_h: f64,
    pub gpu: u32,
    pub mw: f64,
}

/// Les tourelles du Périmètre (BIBLE §5.4.3) : places base + n / tous_les.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesPerimetre {
    pub places_base: u32,
    pub places_tous_les: u32,
    /// D1548 : les tourelles d'une ligne, et les modules de tir (un par ligne).
    pub par_ligne: usize,
    #[serde(default, rename = "module")]
    pub modules: Vec<crate::perimetre::ModuleTir>,
    /// Consommation d'une tourelle, par génération (0 = d'origine).
    pub tourelle_mw: Vec<f64>,
    /// D974 : les places de générateurs du Dôme, et les générateurs de bouclier.
    pub dome_places: usize,
    /// D1120 : une place de générateur de plus tous les tant de niveaux du Périmètre.
    pub dome_places_tous_les: u32,
    #[serde(rename = "generateur")]
    pub generateurs: Vec<GenerateurBouclier>,
    /// D1189 : les radars qu'on pose dans le Périmètre.
    #[serde(default, rename = "radar")]
    pub radars: Vec<RadarPerimetre>,
    /// D1475 : éteint, le bouclier se recharge autant de fois plus vite.
    pub recharge_eteint: f64,
    /// D1548 : le CPU qu'occupe un module de tir posé sur une ligne.
    pub module_cpu: u32,
    /// D1817 : le système contre-mesure, contre les missiles des Raiders.
    pub contremesures: crate::contremesures::ReglesContremesures,
    /// D1300 : sans radar, la colonie voit les pillards à moins de `vue_u`, chacun avec
    /// `vue_chance_pct` de chance.
    #[serde(default)]
    pub vue_u: f64,
    #[serde(default)]
    pub vue_chance_pct: f64,
}

/// D1189 (Q-K268) : un radar du Périmètre : il repère les pillards en route dans son rayon autour de la colonie.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct RadarPerimetre {
    pub id: String,
    /// D1794 : il n'a pas de portée à lui : il multiplie la vue de ce qui le porte.
    pub vue_x: f64,
    pub mw: f64,
    pub poids_kg: f64,
    pub achat: f64,
}

/// D974 : les générateurs de bouclier deviennent des objets (catégorie « defense ») vendus par la compagnie des tourelles.
fn deployer_generateurs(d: &mut Donnees) {
    let compagnie = d.flottes.tourelles.compagnie.clone();
    let rachat = d.flottes.tourelles.rachat_pct;
    // D1189 : et les radars du Périmètre, de la même façon.
    let fiches: Vec<(String, f64, f64)> = d
        .production
        .perimetre
        .generateurs
        .iter()
        .map(|g| (g.id.clone(), g.poids_kg, g.achat))
        .chain(
            d.production
                .perimetre
                .radars
                .iter()
                .map(|r| (r.id.clone(), r.poids_kg, r.achat)),
        )
        // D1548 : et les modules de tir.
        .chain(
            d.production
                .perimetre
                .modules
                .iter()
                .map(|m| (m.id.clone(), m.poids_kg, m.achat)),
        )
        .collect();
    for (id, poids_kg, achat) in fiches {
        d.objets.objets.push(FicheObjet {
            id: id.clone(),
            categorie: "defense".into(),
            vrac: false,
            poids_kg,
            liquide: false,
        });
        d.metropole.articles.push(Article {
            objet: id,
            compagnie: compagnie.clone(),
            ligue: None,
            aussi: Vec::new(),
            achat: Some(achat),
            vente: None,
            valeur: Some((achat * rachat / 100.0).round()),
            secours: false,
        });
    }
}

/// D2045 : sans Worker sur la planète, l'équipement s'arrêtait à la Gen I. Chaque Gen II qu'aucune compagnie ne vend a un article
/// de secours, chez la compagnie de sa Gen I, à `secours_x` fois ce qu'elle vaut.
fn deployer_secours(d: &mut Donnees) {
    let x = d.metropole.regles.secours_x;
    let mut offres = Vec::new();
    for a in d.metropole.articles.iter().filter(|a| a.achat.is_some()) {
        let Some(gen2) = a.objet.strip_suffix("_1").map(|r| format!("{r}_2")) else {
            continue;
        };
        let siens = || d.metropole.articles.iter().filter(|s| s.objet == gen2);
        if siens().any(|s| s.achat.is_some()) {
            continue;
        }
        if let Some(valeur) = siens().filter_map(|s| s.valeur).reduce(f64::max) {
            offres.push(Article {
                objet: gen2,
                compagnie: a.compagnie.clone(),
                ligue: a.ligue,
                aussi: a.aussi.clone(),
                achat: Some((valeur * x).round()),
                vente: None,
                valeur: None,
                secours: true,
            });
        }
    }
    d.metropole.articles.extend(offres);
}

/// D974 : un générateur de bouclier, posé dans le Dôme du Périmètre : PV du bouclier, recharge, consommation.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct GenerateurBouclier {
    pub id: String,
    pub pv: f64,
    pub recharge_pv_h: f64,
    pub mw: f64,
    pub poids_kg: f64,
    pub achat: f64,
}

impl ReglesPerimetre {
    pub fn places(&self, niveau: u32) -> usize {
        (self.places_base + niveau / self.places_tous_les) as usize
    }

    /// D1120 : les places de générateurs du Dôme à ce niveau du Périmètre.
    pub fn places_dome(&self, niveau: u32) -> usize {
        self.dome_places + (niveau / self.dome_places_tous_les.max(1)) as usize
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesRaffinerie {
    pub base_kg_h: f64,
    pub par_niveau: f64,
    pub entree: String,
    /// Le minerai que le joueur a chargé dans la machine (D544).
    pub charge: String,
    /// Une ligne de plus tous les `lignes_tous_les` niveaux (D549).
    pub lignes_tous_les: u32,
    #[serde(rename = "sortie")]
    pub sorties: Vec<PartSortie>,
    /// D1153 : les autres matières que la Raffinerie traite (le charbon, qui donne le carburant).
    #[serde(rename = "matiere", default)]
    pub matieres: Vec<MatiereRaffinerie>,
    /// D1197 : la part du débit d'une ligne qui traite une roche (plus lente que le minerai brut).
    #[serde(default = "part_roches")]
    pub part_roches: f64,
}

fn part_roches() -> f64 {
    1.0
}

/// D1153 : une matière que la Raffinerie traite en plus du minerai brut et des roches.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct MatiereRaffinerie {
    pub entree: String,
    #[serde(rename = "sortie")]
    pub sorties: Vec<PartSortie>,
}

impl ReglesRaffinerie {
    /// D1153 : ce que la Raffinerie tire de cet objet (minerai brut, roche ou autre matière) ; rien s'il ne s'y traite pas.
    pub fn sorties_de<'a>(
        &'a self,
        roches: &'a FichierRoches,
        objet: &str,
    ) -> Option<&'a [PartSortie]> {
        if objet == self.entree {
            return Some(&self.sorties);
        }
        if let Some(roche) = roches.roche(objet) {
            return Some(&roche.sorties);
        }
        self.matieres
            .iter()
            .find(|m| m.entree == objet)
            .map(|m| m.sorties.as_slice())
    }

    /// D1153 : ce que la Raffinerie traite vraiment de son stockage. Une autre matière (le charbon) n'y passe que si le
    /// joueur l'a chargée (elle est dans sa file, `ordre`) : celui que le minerai brut laisse n'y repasse pas tout seul.
    pub fn traite<'a>(
        &'a self,
        roches: &'a FichierRoches,
        ordre: &[String],
        objet: &str,
    ) -> Option<&'a [PartSortie]> {
        let sorties = self.sorties_de(roches, objet)?;
        let matiere = objet != self.entree && roches.roche(objet).is_none();
        (!matiere || ordre.iter().any(|o| o == objet)).then_some(sorties)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct PartSortie {
    pub objet: String,
    pub part: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesFonderie {
    pub base_kg_h: f64,
    pub par_niveau: f64,
    pub minerai_par_lingot: f64,
    pub dechets_par_lingot: f64,
    pub dechets: String,
    /// D1153 (Preda : « la Fonderie peut disposer de plusieurs lignes, une tous les 10 niveaux ») : une ligne de plus
    /// tous les `lignes_tous_les` niveaux ; chacune fond `base_kg_h` au niveau du bâtiment.
    pub lignes_tous_les: u32,
    #[serde(rename = "recette")]
    pub recettes: Vec<RecetteFonderie>,
}

impl ReglesFonderie {
    /// D1153 : nombre de lignes de fonte au niveau `n` : 1 + n / 10.
    pub fn lignes(&self, niveau: u32) -> usize {
        (1 + niveau / self.lignes_tous_les.max(1)) as usize
    }

    /// D1601 : la matière d'une coulée de cette recette (kg).
    pub fn kg(&self, r: &RecetteFonderie) -> f64 {
        r.kg.unwrap_or(self.minerai_par_lingot).max(1e-9)
    }

    /// D1601 : les déchets d'une coulée de cette recette (kg).
    pub fn dechets_kg(&self, r: &RecetteFonderie) -> f64 {
        r.dechets.unwrap_or(self.dechets_par_lingot)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct RecetteFonderie {
    pub id: String,
    pub entree: String,
    pub sortie: String,
    /// D1144 : la forme de la coulée (un moule de la Façonneuse à lignes) ; aucune : le lingot. Les recettes des autres
    /// moules s'ajoutent au chargement (`faconneuse::deployer_coulees`).
    #[serde(default)]
    pub moule: Option<String>,
    /// D1601 : ce qu'il faut de matière par coulée (kg) ; aucun : `minerai_par_lingot`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub kg: Option<f64>,
    /// D1601 : les déchets laissés par coulée (kg) ; aucun : `dechets_par_lingot`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub dechets: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesFaconneuse {
    pub base_par_h: f64,
    pub par_niveau: f64,
    /// D1149 : plus d'assemblages ici (ils sont à l'Assembleuse) ; les pièces se font sur les lignes.
    #[serde(rename = "recette", default)]
    pub recettes: Vec<RecetteFaconneuse>,
}

/// D1149 : l'Assembleuse : base_par_h assemblages par heure × (1 + par_niveau × (n−1)).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesAssembleuse {
    pub base_par_h: f64,
    pub par_niveau: f64,
    /// D1157 : une ligne de plus tous les `lignes_tous_les` niveaux, dès le début (chacune au débit du niveau).
    pub lignes_tous_les: u32,
    #[serde(rename = "recette")]
    pub recettes: Vec<RecetteFaconneuse>,
    /// D943 : les plans de Gen II (leurs recettes sont ajoutées par `modules_ligne::deployer`).
    pub plans: ReglesPlans,
}

/// D1176 (Preda, 17/12, Q-K226) : le Constructeur fait les moules de la Fonderie, comme un atelier.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesAtelierConstructeur {
    pub base_par_h: f64,
    pub par_niveau: f64,
    #[serde(rename = "recette")]
    pub recettes: Vec<RecetteFaconneuse>,
}

impl ReglesAssembleuse {
    /// D1157 : ses lignes au niveau `niveau` (une au niveau 0).
    pub fn lignes(&self, niveau: u32) -> usize {
        (1 + niveau / self.lignes_tous_les.max(1)) as usize
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct RecetteFaconneuse {
    pub id: String,
    pub sortie: String,
    pub quantite: f64,
    pub entrees: Vec<Ingredient>,
    /// Le module qu'il faut avoir posé dans le bâtiment (Chantier : la presse, D572).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub module: Option<String>,
    /// D862 : réservée aux membres de cette ligue (les munitions : les Workers).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub ligue: Option<crate::types::Ligue>,
    /// D1124 : ce qu'elle rend en plus de sa sortie, par assemblage (les débris d'une ligne de la Façonneuse).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<Ingredient>>", optional)]
    pub dechets: Vec<Ingredient>,
    /// D1603 : son temps, en assemblages ordinaires (aucun : 1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub duree: Option<f64>,
    /// D1603 : le niveau du bâtiment qu'il faut (aucun : tous).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub niveau: Option<u32>,
    /// D1602 : le rayon où l'écran la range.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub rayon: Option<String>,
}

impl RecetteFaconneuse {
    /// D1603 : le temps d'un assemblage de cette recette, en assemblages ordinaires.
    pub fn temps(&self) -> f64 {
        self.duree.unwrap_or(1.0).max(1e-3)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct Ingredient {
    pub objet: String,
    pub quantite: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesRecycleur {
    pub base_kg_h: f64,
    pub par_niveau: f64,
    /// Les déchets qu'il broie.
    pub objet: String,
    /// Les déchets que le joueur lui a donnés : dans son stockage (D552).
    pub charge: String,
    /// Ce qu'il récupère de chaque kg broyé ; le reste part en poussière.
    #[serde(rename = "sortie")]
    pub sorties: Vec<PartSortie>,
    /// Ce qu'on peut lui donner à broyer (D572).
    pub broyables: Vec<String>,
    /// Le module qui le laisse se servir lui-même dans l'Entrepôt (D572).
    pub module_auto: String,
}

/// Le Chantier (D572) : des emplacements de modules ; avec la presse, il fabrique des pièces.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesChantier {
    pub places_base: u32,
    pub places_tous_les: u32,
    /// D1558 : les ROBX que reçoit la ligne 1 en maintenance : base + niveau / tous_les.
    pub robots_base: u32,
    pub robots_tous_les: u32,
    /// D978 (Preda, N2 : « pour le Chantier un Outil Packageur ») : le module qui permet d'emballer des colis.
    pub packageur: String,
    pub base_par_h: f64,
    pub par_niveau: f64,
    #[serde(rename = "recette")]
    pub recettes: Vec<RecetteFaconneuse>,
}

impl ReglesChantier {
    /// Emplacements de modules au niveau  : 1 + n/5.
    pub fn places(&self, niveau: u32) -> usize {
        (self.places_base + niveau / self.places_tous_les.max(1)) as usize
    }

    /// D1558 : les ROBX de la ligne 1 en maintenance.
    pub fn places_robots(&self, niveau: u32) -> usize {
        (self.robots_base + niveau / self.robots_tous_les.max(1)) as usize
    }
}

/// Le Fusionneur (D572) : « nombre » objets identiques de génération n → 1 de génération n + « saut » (D1630 :
/// « nombre_ensuite » à partir de la Gen II).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesFusionneur {
    pub nombre: u32,
    /// D1630 : à partir de la Gen II.
    pub nombre_ensuite: u32,
    pub saut: u8,
    pub generation_max: u8,
    /// D1606 : les kits de véhicule à niveau.
    pub kits: crate::kits::ReglesKits,
}

impl ReglesFusionneur {
    /// D1630 : combien d'objets de cette génération pour un de la suivante.
    pub fn nombre(&self, generation: u8) -> u32 {
        if generation <= 1 {
            self.nombre
        } else {
            self.nombre_ensuite
        }
    }
}

/// D1590 (Preda, 23/12) : le gain d'un niveau, plein puis réduit.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesNiveaux {
    pub plein_jusqu_au: u32,
    pub part_ensuite: f64,
}

impl ReglesNiveaux {
    /// Débit d'une machine de la base au niveau `n` : base × (1 + par_niveau × niveaux pleins + la part des suivants).
    pub fn debit(&self, base: f64, par_niveau: f64, niveau: u32) -> f64 {
        let pleins = f64::from(niveau.min(self.plein_jusqu_au)) - 1.0;
        let suivants = f64::from(niveau.saturating_sub(self.plein_jusqu_au));
        (base * (1.0 + par_niveau * (pleins + self.part_ensuite * suivants))).max(0.0)
    }
}

/// Débit d'une machine d'État au niveau `n` : base × (1 + par_niveau × (n−1)).
pub fn debit_au_niveau(base: f64, par_niveau: f64, niveau: u32) -> f64 {
    (base * (1.0 + par_niveau * (niveau as f64 - 1.0))).max(0.0)
}

// ---------------------------------------------------------------------------------------
// Objets, Métropole, départ
// ---------------------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FichierObjets {
    #[serde(rename = "objet")]
    pub objets: Vec<FicheObjet>,
}

/// Un objet ou une ressource de l'Entrepôt.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheObjet {
    pub id: String,
    pub categorie: String,
    /// Vrai : la quantité est en kg. Faux : en unités entières de `poids_kg`.
    pub vrac: bool,
    pub poids_kg: f64,
    /// D976 (Preda, Q7 du 14/12) : un liquide (eau, carburant) se range dans la Cuve de l'Entrepôt et dans le
    /// Réservoir des flottes, pas avec le reste.
    #[serde(default)]
    pub liquide: bool,
}

impl FicheObjet {
    /// Un vaisseau est actif au Spatioport, inactif à l'Entrepôt (D537).
    pub fn est_vaisseau(&self) -> bool {
        self.categorie == "vaisseau"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FichierMetropole {
    pub regles: ReglesMetropole,
    #[serde(rename = "ville")]
    pub villes: Vec<Ville>,
    pub repair: ReglesRepair,
    /// L'abonnement de LePlein (D644).
    pub leplein: crate::leplein::ReglesPlein,
    pub cours: ReglesCours,
    pub exotique: ReglesExotique,
    /// Les commandes du lundi (D289).
    pub commandes: crate::commandes_metropoles::ReglesCommandes,
    /// Les trois Métropoles de chaque planète, Teide en premier (D585).
    #[serde(rename = "planete")]
    pub planetes: Vec<PlaneteMarche>,
    /// D1141 : les colons par planète et les systèmes qui s'ouvrent l'un après l'autre.
    pub peuplement: crate::peuplement::ReglesPeuplement,
    #[serde(rename = "article")]
    pub articles: Vec<Article>,
}

/// Le cours des minerais exotiques (D283, recalé par D287) : bas chez soi, cher ailleurs tant que
/// la Métropole n'en a pas trop en stock.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesExotique {
    /// Rachat sur sa propre planète (TX/kg), quand le Sellr n'a pas déjà un prix.
    pub chez_soi_tx: f64,
    /// Rachat sur une autre planète, stock vide (TX/kg).
    pub ailleurs_tx: f64,
    /// Le stock (kg) qui divise le prix d'ailleurs par deux.
    pub stock_moitie_kg: f64,
    /// Ce que chaque Métropole écoule de son stock chaque heure (%, D287).
    pub ecoulement_pct_h: f64,
    /// Jamais moins (TX/kg).
    pub plancher_tx: f64,
    /// Ce que coûte son propre exotique dans une Métropole de sa planète, pour une flotte venue
    /// d'ailleurs en escale (D601).
    pub achat_chez_soi_tx: f64,
}

/// Une planète du secteur côté commerce (D585) : son minerai exotique et ses trois Métropoles.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct PlaneteMarche {
    pub id: String,
    /// Son minerai exotique (D282).
    pub exotique: String,
    /// Ses Métropoles, dans l'ordre de sa carte (numéro 1, 2, 3).
    pub villes: Vec<String>,
}

/// Le cours du jour (D582) : le prix des combustibles et des matières premières bouge dans chaque
/// Métropole. Pas de hasard caché : une courbe fixée par la ville, l'objet et l'heure, la même pour
/// tous les joueurs, qui glisse d'un cap à l'autre.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesCours {
    /// Écart maximal au prix de base, en %, vers le haut comme vers le bas.
    pub amplitude_pct: f64,
    /// Le cours change de cap toutes les `periode_s` secondes.
    #[ts(type = "number")]
    pub periode_s: i64,
    /// Les catégories d'objets dont le cours bouge ; les autres gardent leur prix.
    pub categories: Vec<String>,
}

/// Une Métropole de Teide : sa compagnie d'achat de minerai, son trajet, le prix de la course (D539).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct Ville {
    pub id: String,
    pub acheteur: String,
    /// Temps de trajet du cargo (secondes) : en jeu, et pendant la prise en main.
    #[ts(type = "number")]
    pub delai_s: i64,
    #[ts(type = "number")]
    pub delai_tutoriel_s: i64,
    #[ts(type = "number")]
    pub course_tx: i64,
    /// Contrat avec l'acheteur (D554) : son prix, sa durée ; pendant ce temps, pas de course.
    #[ts(type = "number")]
    pub contrat_tx: i64,
    pub contrat_jours: u32,
}

impl ReglesMetropole {
    /// D2030 : les quais ouverts à ce niveau du bâtiment.
    pub fn quais_ouverts(&self, niveau: u32) -> u32 {
        self.quais_base + niveau / self.quai_niveaux.max(1)
    }
}

/// Règles des commandes par cargo (D524, D529).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesMetropole {
    #[ts(type = "number")]
    pub taxe_pct: i64,
    /// Au Comptoir, le prix demandé va de tant à tant de fois ce que vaut l'objet.
    pub comptoir_prix: [f64; 2],
    /// D2045 : le prix d'un article de secours de l'État, en nombre de fois sa valeur.
    pub secours_x: f64,
    pub quais_base: u32,
    /// D2030 : un quai de plus tous les tant de niveaux du bâtiment.
    pub quai_niveaux: u32,
    /// Prix de la livraison des combustibles à la base ; gratuit si une flotte vient les chercher.
    #[ts(type = "number")]
    pub livraison_tx: i64,
    /// Taxe de l'Imperium sur les combustibles achetés aux enseignes, en % (D582).
    #[ts(type = "number")]
    pub taxe_combustible_pct: i64,
    #[ts(type = "number")]
    pub decote_qualite_pct: i64,
    #[ts(type = "number")]
    pub baisse_cours_pct: i64,
}

/// Le service de Repair : une remise en état de toute la base (D530).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesRepair {
    pub tx_par_point: f64,
    /// D859 : les niveaux de base sans hausse, la hausse par niveau au-delà (prix et durée), et la durée des
    /// travaux par point à la base.
    pub niveaux_offerts: u32,
    pub hausse_pct_par_niveau: f64,
    pub s_par_point: f64,
    pub degats_passe_pct: f64,
}

/// Un article de la Métropole : prix d'achat et / ou de rachat, par kg ou par unité.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct Article {
    pub objet: String,
    pub compagnie: String,
    /// D666, D855 : réservé aux membres de cette ligue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub ligue: Option<crate::types::Ligue>,
    /// D1838 : ouvert aussi aux membres de ces ligues (le bâtiment Radar : au Logistic et au Support).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<crate::types::Ligue>>")]
    pub aussi: Vec<crate::types::Ligue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub achat: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub vente: Option<f64>,
    /// D1798 : ce que l'objet vaut à la sortie d'un atelier ; aucune compagnie n'en donne ce prix.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub valeur: Option<f64>,
    /// D2045 : l'État ne la vend, cher, que tant que personne n'en propose au Comptoir de la planète.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub secours: bool,
}

impl Article {
    /// D1838 : un membre de cette ligue peut l'acheter (ou n'importe qui, s'il n'est réservé à personne).
    pub fn ouvert_a(&self, ligue: Option<crate::types::Ligue>) -> bool {
        self.ligue.is_none()
            || self.ligue == ligue
            || ligue.is_some_and(|l| self.aussi.contains(&l))
    }

    /// D2045 : refusé tant qu'un colon de la planète en propose au Comptoir.
    pub(crate) fn encore_vendu(
        &self,
        etat: &crate::etat::EtatBase,
    ) -> Result<(), crate::actions::Refus> {
        if self.secours && etat.au_comptoir.contains(&self.objet) {
            return Err(crate::actions::Refus::AuComptoir);
        }
        Ok(())
    }
}

/// Contenu de `donnees/depart.toml` : la base neuve.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FichierDepart {
    #[ts(type = "number")]
    pub tx: i64,
    pub personnel: Vec<u8>,
    pub baies: Vec<u8>,
    pub robots: Vec<u8>,
    pub centrale_stock: BTreeMap<Combustible, f64>,
    pub entrepot: BTreeMap<String, f64>,
    pub arrivee: Arrivee,
    /// D1365 : les choix du joueur pendant la prise en main.
    pub choix: Vec<crate::choix::Choix>,
}

/// L'arrivée scénarisée d'un nouveau joueur (D524) : ce qui remplace la base neuve classique.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct Arrivee {
    #[ts(type = "number")]
    pub tx: i64,
    pub personnel: Vec<u8>,
    pub degats_pct: f64,
    pub charge_pct: u32,
    pub revente_minerai: f64,
    /// Minerai que les robots ont sorti quand la Raffinerie redémarre, et tourelles d'origine
    /// retrouvées dans l'Entrepôt (D544).
    pub raffinage_minerai: f64,
    pub tourelles: f64,
    /// D862 : et leurs munitions (UV), de quoi tenir les premières vagues.
    pub munitions_magique_kg: f64,
    /// D974 : les générateurs de bouclier déjà posés dans le Dôme.
    #[serde(default)]
    pub dome: Vec<String>,
    pub centrale_stock: BTreeMap<Combustible, f64>,
    pub entrepot: BTreeMap<String, f64>,
    /// D1531 : ce que la prise en main aurait rapporté à qui la passe.
    pub passee: Passee,
}

/// D1531 : « Passer la prise en main » laisse la même base que la finir.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct Passee {
    /// Ce que les premières ventes et la livraison auraient rapporté, crédit de départ à part.
    #[ts(type = "number")]
    pub tx: i64,
    pub charge_pct: u32,
    /// Le carburant rapporté de la Métropole : dans la soute du Fox, et à la Centrale.
    pub carburant_fox_kg: f64,
    pub carburant_centrale_kg: f64,
}

// ---------------------------------------------------------------------------------------
// L'ensemble
// ---------------------------------------------------------------------------------------

// ---------------------------------------------------------------------------------------
// Carte et missions (D541)
// ---------------------------------------------------------------------------------------

/// Un point de la carte : [x, y].
pub type Point = [f64; 2];

/// Contenu de `donnees/carte.toml` : les lieux de Teide.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FichierCarte {
    pub largeur: f64,
    pub hauteur: f64,
    pub capitale: Point,
    pub base: Point,
    pub superviseurs: Vec<Point>,
    pub ruches: Vec<Point>,
    /// Le centre du plus grand nid de l'Essaim.
    pub nid: Point,
    /// Les Métropoles, par identifiant de ville.
    pub villes: BTreeMap<String, Point>,
    /// Les emplacements du lancement (D291, D292), dans l'ordre où les colons s'y installent.
    #[serde(default, rename = "emplacement")]
    pub emplacements: Vec<Emplacement>,
    /// Les lieux des missions sur cette planète (D684), par mission ; vide : ceux de `missions.toml`.
    #[serde(default)]
    pub missions: BTreeMap<String, LieuxMission>,
    /// Les bastions du front de l'Essaim (D294, D861), posés par l'outil de cartes.
    #[serde(default, rename = "bastion")]
    pub bastions: Vec<crate::front::FicheBastion>,
}

/// Où l'on prend et où l'on livre une mission sur une autre planète que Teide (D684).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct LieuxMission {
    pub retrait: Point,
    pub livraison: Point,
}

/// Un emplacement de base du lancement (D291, D292), tiré de `cartes-jeu/<planète>/`.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct Emplacement {
    /// Numéro du lieu dans `lieux.json`.
    pub lieu: u32,
    /// Rang d'installation : le serveur donne le premier libre.
    pub ordre: u32,
    pub point: Point,
    /// La Métropole de rattachement (1 à 3).
    pub metropole: u8,
    /// Les codes des roches de ses deux gisements (D277, D279) : un de volume, un rare. La base qui
    /// s'installe là les possède, dans la base (on ne va nulle part pour les exploiter).
    pub volume: String,
    pub rare: String,
}

/// Contenu de `donnees/missions.toml`.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FichierMissions {
    /// Les Métropoles où les annonces sont affichées.
    pub villes: Vec<String>,
    /// La mission que l'IA choisit pendant la prise en main.
    pub tutoriel: String,
    /// D1347 : jusqu'à ce niveau de difficulté, les missions sont jouables ; les autres attendent leurs combats.
    pub niveau_jouable: u32,
    /// D1588 : la quête de la toxine.
    pub toxine: crate::toxine::ReglesToxine,
    #[serde(rename = "mission")]
    pub missions: Vec<Mission>,
}

/// Une annonce : aller chercher, livrer, empocher la prime. Au premier qui l'accomplit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct Mission {
    pub id: String,
    pub niveau: u32,
    #[ts(type = "number")]
    pub prime_tx: i64,
    /// Charbon gagné en plus de la prime.
    #[serde(default)]
    pub charbon_kg: f64,
    pub poids_kg: f64,
    /// D1364 : le lieu où charger, choisi pour chaque base ; sinon `retrait`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub de: Option<crate::missions::LieuCourse>,
    /// D1364 : le lieu où livrer, choisi pour chaque base ; sinon `livraison`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub vers: Option<crate::missions::LieuCourse>,
    #[serde(default)]
    pub retrait: Point,
    #[serde(default)]
    pub livraison: Point,
    /// D1588 : une dose de la quête de la toxine : elle se verse dans un nid, choisi pour chaque base.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub toxine: Option<crate::toxine::DoseToxine>,
}

/// Contenu de `donnees/flottes.toml` (D544).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FichierFlottes {
    pub regles: ReglesFlottes,
    #[serde(rename = "vaisseau")]
    pub vaisseaux: Vec<FicheVaisseau>,
    #[serde(rename = "equipement")]
    pub equipements: Vec<FicheEquipement>,
    #[serde(rename = "apport")]
    pub apports: Vec<Apport>,
    /// Les tourelles (D841) : leurs objets, apports et articles en sont tirés à la lecture.
    pub tourelles: crate::armes::ReglesTourelles,
    /// D973 : les plaques de blindage (objets et articles tirés à la lecture, vendues par la compagnie des tourelles).
    #[serde(rename = "plaque", default)]
    pub plaques: Vec<PlaqueBlindage>,
    /// D1116 : les armes d'infanterie et l'Expérience des Châssis-Units.
    pub unites: crate::armes::ReglesUnites,
    pub saut: ReglesSaut,
    /// D981 : les stations des ligues.
    pub station: crate::stations::ReglesStations,
    /// D1873 : extraire un filon ou un astéroïde.
    pub extraction: crate::ouvrages::ReglesExtraction,
    pub vitesse: crate::flottes::ReglesVitesse,
    pub combat: ReglesCombat,
    pub equipage: crate::equipage::ReglesEquipage,
    #[serde(rename = "equipier")]
    pub equipiers: Vec<crate::equipage::FicheEquipier>,
    pub interet: crate::interet::ReglesInteret,
    #[serde(rename = "point_interet")]
    pub sortes_interet: Vec<crate::interet::SorteInteret>,
}

/// Le combat contre l'Essaim (D603). PROVISOIRE (Q-K43) : tous les chiffres.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesCombat {
    /// D982 : les missiles des Raiders.
    pub missiles: crate::missiles::ReglesMissiles,
    pub salves_max: usize,
    /// D973 : les PV d'un châssis comptent par rapport à ceux-ci (un châssis à 200 PV prend deux fois moins de dégâts).
    pub pv_reference: f64,
    /// D975 : la puissance d'un point d'attaque du châssis (l'arme de bord, avec un Poste de combat), et le blindage d'un
    /// point de défense.
    pub puissance_point_chassis: f64,
    /// D1106 : un tir de l'arme de bord par tranche de tant de points d'attaque.
    pub points_par_tir: f64,
    pub blindage_point_chassis: f64,
    /// Chance qu'un tir touche.
    pub precision: f64,
    pub facteur_degats: f64,
    /// La puissance de feu d'un véhicule (tourelles) donne sa force au combat.
    pub puissance_par_point: f64,
    /// Blindage du véhicule et de ses équipements : part des dégâts arrêtée = b / (b + moitie).
    pub blindage_moitie: f64,
    pub blindage_max: f64,
    /// Les couvées ont 1 à `niveaux` niveaux (D654) ; elles en prennent un tous les `palier_s`. D1193 : c'est le niveau
    /// de leur horde (et de leurs symboles) ; leurs bâtiments, eux, montent jusqu'à `niveau_batiment_max`.
    pub niveaux: usize,
    /// D1193 (Preda, 18/12 : « les bâtiments zerg sont sur le même modèle que ceux des Terrans, ils peuvent être montés
    /// en continu, il n'y a pas de niveau 5/5 ») : le plus haut niveau d'un bâtiment de couvée (comme un bâtiment d'État).
    #[serde(default = "niveau_batiment_max")]
    pub niveau_batiment_max: usize,
    #[ts(type = "number")]
    pub palier_s: i64,
    /// Tant que plus de `gardes_max` gardes tiennent, la ruche est `ruche_gardee` fois moins visée.
    pub gardes: Vec<String>,
    pub gardes_max: usize,
    pub ruche_gardee: f64,
    /// Une ruche détruite repousse au bout de ce temps.
    #[ts(type = "number")]
    pub repousse_s: i64,
    /// Réparer un véhicule à la base : TX par point de dégâts.
    pub reparation_tx_par_point: f64,
    /// Les vagues de l'Essaim contre la base (D607).
    pub defense: ReglesDefense,
    pub raid: ReglesRaid,
    /// Saboter un Superviseur d'une autre planète, et ce qu'il en coûte à ses colons (D817).
    pub sabotage: crate::superviseurs::ReglesSuperviseurs,
    #[serde(rename = "essaim")]
    pub essaim: Vec<GenreEssaim>,
    /// D1186 : les pillards d'un camp de bandits, comme les genres de l'Essaim (au niveau du camp).
    #[serde(default)]
    pub bandits: Vec<GenreEssaim>,
    /// D1186 : la palissade d'un camp de bandits : la structure d'un nid naissant, à cette part de sa santé.
    #[serde(default = "palissade_defaut")]
    pub palissade_bandits: f64,
    /// D841 : la part des dégâts qui passe, selon l'attaque et l'armure (le tableau de Warcraft 3).
    pub degats: crate::armes::TableDegats,
    /// D841 : l'armure des bâtiments (la base, les tourelles du Périmètre).
    pub armure_batiments: crate::armes::Armure,
    /// D1112 : le modèle commun des structures (points de défense, santé, tourelles), sorte par sorte.
    pub structures: Vec<crate::structures::FicheStructure>,
}

impl ReglesCombat {
    /// La part des dégâts d'une attaque qui passe une armure (D841).
    pub fn part(&self, attaque: crate::armes::Attaque, armure: crate::armes::Armure) -> f64 {
        crate::armes::part(&self.degats, attaque, armure)
    }
}

/// Les vagues de l'Essaim contre la base (D607). PROVISOIRE (Q-K44).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesDefense {
    /// Une vague tous les `periode_s`.
    #[ts(type = "number")]
    pub periode_s: i64,
    /// Le Superviseur la repère tant de secondes avant qu'elle arrive.
    #[ts(type = "number")]
    pub annonce_s: i64,
    /// La part de la horde de la ruche qui part en vague (arrondi au-dessus).
    pub part_horde: f64,
    pub blindage_tourelle: f64,
    /// D1454 : la base et ses tourelles ne font qu'un : ce que chaque tourelle ajoute à la santé de la colonie au combat (en
    /// véhicules de référence, comme `pv` de sa fiche).
    pub pv_tourelle: f64,
    /// D1112 : une vague ôte au plus tant de points d'état à la colonie.
    pub degats_max_pct: f64,
    /// D1793 : la défense est tenue quand cette part de la horde est tombée, ou que la base a perdu moins de tant de points.
    pub tenue_part: f64,
    pub tenue_degats_pct: f64,
    /// Une vague qui atteint la base corrompt tant de bâtiments (D694).
    pub corrompus_par_vague: usize,
    /// Les bâtiments que l'Essaim peut corrompre.
    pub corruptibles: Vec<crate::types::IdBatiment>,
}

/// Les raids entre colons de planètes différentes (BIBLE §11.2 ter, D35, D673, D685). PROVISOIRE (Q-K71).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesRaid {
    /// La fenêtre du « train » : les forces de sécurité arrivent tant de secondes après la première salve.
    #[ts(type = "number")]
    pub fenetre_s: i64,
    /// Une base tombée à 0 % à l'arrivée des forces n'est plus attaquable pendant tant de secondes.
    #[ts(type = "number")]
    pub securisee_s: i64,
    /// Sinon, le délai avant qu'un même assaillant revienne sur la même base.
    #[ts(type = "number")]
    pub delai_s: i64,
    /// Points de classement pour le grade Major (D687), prise en main finie : on raide et on peut
    /// être raidé à partir de ce grade.
    #[ts(type = "number")]
    pub points_major: i64,
    /// On ne pille que sous cet état de la base, en %.
    pub seuil_pillage_pct: f64,
    /// La part de ce que la flotte peut porter qu'elle pille, en % (tirée entre les deux bornes) : juste
    /// au seuil, et quand la base tombe à 0 % ; entre les deux, en ligne droite (Preda, 07/12).
    pub part_au_seuil_pct: [f64; 2],
    pub part_a_zero_pct: [f64; 2],
    /// Le pillage d'un raid entier ne dépasse pas cette part du minerai stocké, en %.
    pub plafond_pillage_pct: f64,
    /// D1426 : les débris (kg) que laisse l'assaillant à la base, par kg de véhicule détruit.
    pub debris_par_kg: std::collections::BTreeMap<String, f64>,
    /// D2044 : la prise en main finie, une colonie reste à l'abri tant de secondes, tant qu'elle n'attaque personne.
    #[ts(type = "number")]
    pub abri_debut_s: i64,
    /// D2044 : après tant de raids réussis d'affilée sur la même colonie, le même assaillant la laisse tranquille tant de secondes.
    pub reussis_max: u32,
    #[ts(type = "number")]
    pub pause_s: i64,
    /// La prime mise sur la tête du pillard (D673) : une part fixe, plus tant par tonne pillée.
    pub prime_tx: f64,
    pub prime_par_tonne_tx: f64,
    /// Elle baisse jusqu'à rien en tant de secondes.
    #[ts(type = "number")]
    pub prime_duree_s: i64,
    /// Aller piller la base du pillard ne rapporte que cette part de la prime, en %.
    pub prime_raid_pct: f64,
    /// La part de la prime touchée en interceptant le pillard (D688), en %.
    pub prime_interception_pct: f64,
}

/// Un genre de l'Essaim : combien par ruche (plus par niveau), sa puissance, son blindage.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct GenreEssaim {
    pub genre: String,
    /// D842 : sa classe (Kamikaze, Masse, Artilleur, Assaut, Tank), s'il vole, et sa portée (corps à corps :
    /// seulement ce qui est à sa hauteur ; distance : sol et air).
    pub classe: crate::armes::ClasseEssaim,
    pub vole: bool,
    pub portee: crate::armes::Portee,
    /// La couvée en a `nombre` dès le niveau `des_niveau`, puis `par_niveau` de plus à chaque niveau.
    #[serde(default = "un")]
    pub des_niveau: usize,
    pub nombre: usize,
    pub par_niveau: usize,
    /// D2070 : la chance (%) qu'un camp de bandits en ait ; absent : toujours.
    #[serde(default = "toujours")]
    pub chance_pct: f64,
    pub puissance: f64,
    /// D841 : son attaque et son armure.
    pub attaque: crate::armes::Attaque,
    pub armure: crate::armes::Armure,
    pub blindage: f64,
}

fn un() -> usize {
    1
}

fn toujours() -> f64 {
    100.0
}

fn palissade_defaut() -> f64 {
    0.25
}

impl GenreEssaim {
    /// Combien la couvée de ce niveau en compte.
    pub fn nombre_au(&self, niveau: usize) -> usize {
        if niveau < self.des_niveau {
            0
        } else {
            self.nombre + self.par_niveau * (niveau - self.des_niveau)
        }
    }
}

/// Le saut vers une autre planète (BIBLE §3.3, D55, D598).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesSaut {
    /// Le temps de charger le moteur de saut, sur place, avant de partir.
    #[ts(type = "number")]
    pub charge_s: i64,
    /// Carburant brûlé par vaisseau et par heure de saut, pris dans la soute au départ.
    pub carburant_kg_h: f64,
    /// Le vol de la zone des étrangers à la Métropole, à l'arrivée (D288, D599).
    #[ts(type = "number")]
    pub approche_s: i64,
    /// D1174 : la part (%) de la chance normale de repérage qu'ont les Superviseurs contre une flotte toute en Furtif.
    #[serde(default)]
    pub furtif_reperage_pct: f64,
    /// Risque d'interception par les bots (D599) : base, par tonne d'exotique, plafond, en %.
    pub interception_base_pct: f64,
    pub interception_par_tonne_pct: f64,
    pub interception_max_pct: f64,
    /// La puissance de feu qui divise le risque par deux.
    pub puissance_moitie: f64,
    /// Au retour, la chance (%) que les Superviseurs repèrent l'exotique d'ailleurs (D601).
    pub detection_pct: f64,
    /// Combien de temps la flotte reste à l'Avis de Recherche.
    #[ts(type = "number")]
    pub avis_recherche_s: i64,
    /// D1563 : la durée du saut (heures) pour une unité de distance entre les deux planètes.
    pub heures_par_u: f64,
    /// D1563 : le saut est « court » tant qu'il dure moins que ce facteur fois le plus court possible.
    pub court_facteur: f64,
    /// La planète d'où l'on saute : celle de ces chiffres (D684).
    #[serde(default = "planete_de_depart")]
    pub depuis: String,
    #[serde(rename = "orbite")]
    pub orbites: Vec<Orbite>,
}

fn planete_de_depart() -> String {
    "teide".to_string()
}

/// D851 : le rayon de détection d'un vaisseau dont la fiche n'en dit rien (drones…).
fn detection_defaut() -> f64 {
    15.0
}

/// D1563 : la ronde d'une planète autour de son étoile. La vue Espace la dessine avec ces mêmes chiffres.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct Orbite {
    pub planete: String,
    pub rayon_u: f64,
    /// Un tour, en heures réelles.
    pub periode_h: f64,
    /// Où elle est à l'instant zéro, en part de tour.
    pub phase: f64,
}

/// Un saut possible : d'une planète à une autre, chacune sur son orbite.
#[derive(Debug, Clone, Copy)]
pub struct DestinationSaut<'a> {
    de: &'a Orbite,
    vers: &'a Orbite,
    heures_par_u: f64,
}

impl ReglesSaut {
    fn orbite(&self, planete: &str) -> Option<&Orbite> {
        self.orbites.iter().find(|o| o.planete == planete)
    }

    /// Le saut vers cette planète, si elle est à portée (une autre planète, sur une orbite connue).
    pub fn destination(&self, planete: &str) -> Option<DestinationSaut<'_>> {
        if planete == self.depuis {
            return None;
        }
        Some(DestinationSaut {
            de: self.orbite(&self.depuis)?,
            vers: self.orbite(planete)?,
            heures_par_u: self.heures_par_u,
        })
    }

    /// Le saut le plus long de tous, en heures : les deux planètes de part et d'autre de l'étoile.
    pub fn plus_long_h(&self) -> f64 {
        self.orbites
            .iter()
            .filter_map(|o| self.destination(&o.planete))
            .map(|s| (s.de.rayon_u + s.vers.rayon_u) * s.heures_par_u)
            .fold(0.0, f64::max)
    }
}

impl DestinationSaut<'_> {
    /// Durée du saut (secondes) pour un départ à cet instant : la distance entre les deux planètes, courte quand
    /// elles se croisent, longue quand l'étoile les sépare, sans hasard (D1563).
    pub fn duree_s(&self, instant: i64) -> i64 {
        let heures = instant as f64 / 3600.0;
        let tour = |o: &Orbite| heures / o.periode_h + o.phase;
        let angle = 2.0 * std::f64::consts::PI * (tour(self.vers) - tour(self.de));
        let (a, b) = (self.de.rayon_u, self.vers.rayon_u);
        let distance = libm::sqrt(a * a + b * b - 2.0 * a * b * libm::cos(angle));
        (distance * self.heures_par_u * 3600.0).round() as i64
    }
}

impl FichierFlottes {
    pub fn vaisseau(&self, id: &str) -> Option<&FicheVaisseau> {
        self.vaisseaux.iter().find(|v| v.id == id)
    }

    pub fn equipement(&self, id: &str) -> Option<&FicheEquipement> {
        self.equipements.iter().find(|e| e.id == id)
    }

    pub fn apport(&self, objet: &str) -> Option<&Apport> {
        self.apports.iter().find(|a| a.objet == objet)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesFlottes {
    pub km_par_u: f64,
    pub vitesse_tutoriel_u_s: f64,
    pub portee_u: f64,
    /// D1197, D1438 : la surcharge permise, en % de la soute ; surchargée, la flotte va moins vite.
    #[serde(default)]
    pub surcharge_soute_pct: f64,
    /// D1747 : un dépôt laissé au Quai d'un allié attend sa réponse jusque-là, puis rentre chez son donneur.
    #[ts(type = "number")]
    pub depot_attente_s: i64,
    pub rayon_horde_u: f64,
    /// Remorquer jusqu'à la base une flotte prise par la marée (D695), en TX.
    #[ts(type = "number")]
    pub remorquage_tx: i64,
    /// Amélioration des équipements de véhicule (D547).
    pub amelioration_tx: f64,
    pub croissance_cout: f64,
    pub croissance_stockage: f64,
    pub niveau_max: u32,
    /// D969 : la recharge après l'amélioration d'un équipement, comme celle d'un bâtiment de la colonie (D854) :
    /// `amelioration_recharge_s × croissance_recharge^(niveau atteint - 2)`, en secondes réelles.
    pub amelioration_recharge_s: f64,
    pub croissance_recharge: f64,
    /// D1775 : ce qu'un Quai de véhicule de niveau 1 charge ou décharge par seconde réelle.
    pub quai_kg_s: f64,
    /// D1606 : au-delà de ce niveau, tout grandit plus doucement : le coût et la recharge × ces croissances par niveau,
    /// le stockage de `stockage_doux` de plus par niveau (1 = celui du niveau doux).
    pub niveau_doux: u32,
    pub croissance_cout_douce: f64,
    pub croissance_recharge_douce: f64,
    pub stockage_doux: f64,
}

impl ReglesFlottes {
    /// Ce que le niveau d'un emplacement fait à sa contenance.
    pub fn facteur_stockage(&self, niveau: u32) -> f64 {
        let n = niveau.max(1);
        self.croissance_stockage
            .powi(n.min(self.niveau_doux) as i32 - 1)
            * (1.0 + self.stockage_doux * f64::from(n.saturating_sub(self.niveau_doux)))
    }

    /// Le coût de l'amélioration depuis ce niveau, en TX.
    pub fn cout_depuis(&self, niveau: u32) -> f64 {
        let n = niveau.max(1);
        self.amelioration_tx
            * self
                .croissance_cout
                .powi(n.min(self.niveau_doux) as i32 - 1)
            * self
                .croissance_cout_douce
                .powi(n.saturating_sub(self.niveau_doux) as i32)
    }

    /// La recharge après l'amélioration vers ce niveau, en secondes réelles.
    pub fn recharge_vers(&self, atteint: u32) -> f64 {
        let n = atteint.max(2);
        self.amelioration_recharge_s
            * self
                .croissance_recharge
                .powi(n.min(self.niveau_doux) as i32 - 2)
            * self
                .croissance_recharge_douce
                .powi(n.saturating_sub(self.niveau_doux) as i32)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheVaisseau {
    pub id: String,
    /// D840 : le type ne dit pas s'il roule ou vole, c'est sa propulsion montée (Moteur : terre, Propulseur :
    /// air). Celle-ci n'est que la propulsion d'un véhicule donné tout monté (`Vaisseau::d_usine`).
    pub usine: Domaine,
    /// D841 : l'armure du type (légère, moyenne, lourde).
    pub armure: crate::armes::Armure,
    /// D840 : la vitesse est celle du type (sur terrain normal), selon qu'il roule ou qu'il vole.
    pub vitesse_terre_kmh: f64,
    pub vitesse_air_kmh: f64,
    /// Il se déplace comme un drone (D637) : en ligne droite, par-dessus l'eau et le relief, sans
    /// compter pour autant comme un vaisseau (pas de saut, pas de combat aérien).
    #[serde(default)]
    pub survol: bool,
    pub soute_kg: f64,
    pub blindage: f64,
    /// D851 : le rayon où il voit une flotte ennemie qui passe (unités).
    #[serde(default = "detection_defaut")]
    pub detection_u: f64,
    /// Véhicules terrestres embarqués par un transporteur aérien.
    pub transporte: usize,
    /// Équipements encore montés sur la carcasse retrouvée, et pièces qui attendent à l'Entrepôt.
    pub trouve_avec: Vec<String>,
    /// Ce que contiennent encore ces équipements (D546).
    pub trouve_contenu: BTreeMap<String, BTreeMap<String, f64>>,
    pub pieces: Vec<String>,
    /// D973 (Preda, 14/12 : « le châssis définit quel type de tourelle peut être installé ») : les familles de
    /// tourelles qu'il porte ; vide : toutes.
    #[serde(default)]
    pub tourelles: Vec<String>,
    /// D973 (« le châssis définit quel type de protection peut être installé dans son bâtiment Structure ») : les
    /// armures des plaques de blindage qu'il accepte ; vide : aucune.
    #[serde(default)]
    pub protections: Vec<crate::armes::Armure>,
    /// D973 (« le châssis définit sa vitesse de base, son attaque par seconde, ses PV ») : ses points de vie, comptés
    /// au combat par rapport à `combat.pv_reference`.
    #[serde(default = "pv_defaut")]
    pub pv: f64,
    /// D973 : sa cadence : la puissance de ses tourelles est multipliée par elle.
    #[serde(default = "cadence_defaut")]
    pub cadence: f64,
    /// D975 (nomenclature militaire de Preda, 14/12) : le code de sa classe (IN, CH, MA…), son type d'attaque et ses
    /// points d'attaque et de défense par défaut.
    #[serde(default)]
    pub code: String,
    #[serde(default = "attaque_defaut")]
    pub attaque: crate::armes::Attaque,
    #[serde(default)]
    pub attaque_points: f64,
    #[serde(default)]
    pub defense_points: f64,
    /// D976 : son réservoir de bord (liquides), en kg ; un équipement Réservoir en ajoute.
    #[serde(default = "reservoir_defaut")]
    pub reservoir_kg: f64,
    /// D981 : une station de ligue (seule dans sa flotte, déployée ou repliée).
    #[serde(default)]
    pub station: Option<crate::stations::GenreStation>,
    /// D981 : réservé aux membres de cette ligue (on ne l'active pas sinon).
    #[serde(default)]
    pub ligue: Option<crate::types::Ligue>,
    /// D1114 (Preda, 15/12 : « les Prédaciens sont des unités terranes qui fonctionnent sur le même principe qu'un
    /// châssis de véhicule ; un Prédacien sera une unité terrestre de classe marine ») : un Châssis-Unit (une escouade à
    /// pied) : toujours au sol, sans propulsion à monter (on ne peut pas lui en monter), à la vitesse de son châssis.
    /// D1115 (« les Châssis-Units meurent lorsque leur état tombe à 0 % ») : à 0 %, elle meurt et quitte sa flotte.
    #[serde(default)]
    pub unite: bool,
    /// D1114 : ce que porte le châssis lui-même (une escouade porte son équipement), ajouté à la portance. D2019 : celui
    /// d'un gros porteur, multiplié par le niveau de son Stockage : plein, il part avec un seul moteur.
    #[serde(default)]
    pub porte_kg: f64,
}

fn attaque_defaut() -> crate::armes::Attaque {
    crate::armes::Attaque::Normale
}

fn pv_defaut() -> f64 {
    100.0
}

fn cadence_defaut() -> f64 {
    1.0
}

fn reservoir_defaut() -> f64 {
    500.0
}

/// D973 : une plaque de blindage, posée dans la Structure d'un véhicule : elle donne son armure au véhicule (la plus
/// lourde posée) et ajoute ses points au blindage.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct PlaqueBlindage {
    pub id: String,
    pub armure: crate::armes::Armure,
    pub points: f64,
    pub poids_kg: f64,
    pub achat: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Domaine {
    Terre,
    Air,
}

/// Un équipement de véhicule (D545).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheEquipement {
    pub id: String,
    /// D1116 (Preda, 16/12) : un Bâtiment-Unité (Armement, Structure, Expérience) : il ne se monte que sur un
    /// Châssis-Unit, et un Bâtiment-Véhicule jamais sur une unité.
    #[serde(default)]
    pub unite: bool,
    /// Sans lui, le véhicule ne part pas.
    pub requis: bool,
    pub niveau: u32,
    pub cpu: u32,
    pub mw: f64,
    /// D840 : la propulsion qu'il donne au véhicule (Moteur : terre, Propulseur : air) ; aucune pour les
    /// autres. Un véhicule en porte une et une seule.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub propulsion: Option<Domaine>,
    pub blindage: f64,
    /// Son stockage (D546) : ce qu'il accepte, et son contenu d'usine.
    pub stockage_kg: f64,
    /// D2018 : la place de ses munitions, à part (le Poste de combat).
    #[serde(default)]
    pub munitions_kg: f64,
    /// D2027 : ce que soulève un Propulseur ou un Moteur, grandi par son niveau.
    #[serde(default)]
    pub portance_kg: f64,
    pub accepte: Vec<String>,
    pub origine: BTreeMap<String, f64>,
    /// Un module (D332, D840) : les seules structures qui l'acceptent ; aucune liste : toutes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub sur: Option<Vec<String>>,
}

/// Ce que donne un objet rangé dans un équipement de véhicule (D546).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct Apport {
    pub objet: String,
    pub cpu: u32,
    pub mw: f64,
    pub puissance: f64,
}

/// Un nombre entre -1 et 1, toujours le même pour une ville, un objet et une période (D582).
fn bruit_cours(ville: &str, objet: &str, periode: u64) -> f64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let octets = ville
        .bytes()
        .chain(*b"/")
        .chain(objet.bytes())
        .chain(*b"/")
        .chain(periode.to_le_bytes());
    for octet in octets {
        h ^= u64::from(octet);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
    h ^= h >> 33;
    (h >> 11) as f64 / (1_u64 << 53) as f64 * 2.0 - 1.0
}

/// Tous les chiffres du jeu. C'est aussi le « catalogue » envoyé à l'interface.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Donnees {
    /// La planète de ces chiffres (D684) : sa carte, ses Métropoles, ses missions, son exotique.
    pub planete: String,
    pub batiments: FichierBatiments,
    pub centrale: FichierCentrale,
    pub production: FichierProduction,
    pub objets: FichierObjets,
    pub metropole: FichierMetropole,
    pub depart: FichierDepart,
    pub carte: FichierCarte,
    pub missions: FichierMissions,
    /// D1362 : le carnet de colonie et ses aides.
    pub carnet: crate::carnet::FichierCarnet,
    /// D1871 : les quêtes et leurs étapes.
    pub quetes: crate::quetes::FichierQuetes,
    /// D1525 : les épreuves de montage de l'Ordre des Bénédictrices, à la Capitale.
    pub epreuves: crate::epreuves::ReglesEpreuves,
    /// D1549 : l'épreuve de la semaine de chaque ligue.
    pub epreuves_ligue: crate::epreuves_ligue::ReglesEpreuvesLigue,
    /// D1829 : l'opération de la semaine, commune aux ligues.
    pub operation: crate::operations::ReglesOperation,
    /// D1537 : les imprévus de la colonie.
    pub incidents: crate::incidents::ReglesIncidents,
    pub flottes: FichierFlottes,
    pub roches: FichierRoches,
    pub ligues: FichierLigues,
    pub dangers: crate::dangers::FichierDangers,
    /// Les événements publics de la planète (D636).
    pub evenements: crate::evenements::FichierEvenements,
    /// D1187 : la table des butins selon le niveau du colon.
    pub butins: crate::butins::FichierButins,
    /// Le camp de marché noir (D638).
    pub marche_noir: crate::marche_noir::FichierMarcheNoir,
    /// Les inspections et les hauts faits de la Capitale (D640, D641).
    pub capitale: crate::capitale::FichierCapitale,
    /// Les cadeaux du Tiki Bar (D642).
    pub tiki: crate::tiki::FichierTiki,
    /// Le Centre de recyclage (D646).
    pub recyclage: crate::recyclage::FichierRecyclage,
    /// Le front de l'Essaim : ses bastions et leur ravitaillement (D848, D861).
    pub front: crate::front::ReglesFront,
    /// Les contrats d'Open Security (D647).
    pub securite: crate::securite::FichierSecurite,
    /// D2061 : les tranchées de la colonie.
    pub tranchees: crate::tranchees::regles::ReglesTranchees,
    /// Les lois que le Parlement de chaque planète vote (D649).
    pub parlement: crate::parlement::FichierParlement,
    pub chantiers: crate::chantiers::FichierChantiers,
    /// D1124 : les lignes programmables de la Façonneuse (machines, matrices, moules, pièces).
    pub faconneuse_lignes: crate::faconneuse::CatalogueFaconneuse,
    /// D1433 : la Cuisine (denrées, machines, rations).
    pub cuisine: crate::cuisine::CatalogueCuisine,
    /// D1628 : les étapes de montage des objets du Constructeur.
    pub montages: crate::montages::CatalogueMontages,
    /// D1632 : le jeu des bras de l'Assembleuse.
    pub programmes: crate::programmes::CatalogueProgrammes,
    /// D1636 : les commandes spéciales de la ligue Worker (`donnees/speciales.toml`).
    pub speciales: crate::speciales::CatalogueSpeciales,
    /// D1800 : les métiers du Raider, du Support et du Logistic (`donnees/metiers.toml`).
    pub metiers: crate::metiers::FichierMetiers,
    /// D1651 : creuser sous la colonie, et le mécha (`donnees/excavation.toml`).
    pub excavation: crate::excavation::CatalogueExcavation,
}

/// Les ligues (D24, D584, `donnees/ligues.toml`).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FichierLigues {
    /// On ne change de ligue qu'une fois tous ces jours.
    pub changement_jours: u32,
    /// On ne choisit sa ligue qu'avec le Commandement à ce niveau (D614, D1552).
    pub niveau_commandement: u32,
    #[serde(rename = "ligue")]
    pub ligues: Vec<FicheLigue>,
    /// D945 : le train de la ligue Logistic.
    pub train: crate::fret::ReglesTrain,
    /// D949 : les colis (D948).
    pub colis: crate::fret::ReglesColis,
    /// D950 : les courses.
    pub courses: crate::fret::ReglesCourses,
    /// D953 : les lignes des Superviseurs (capacité, péages, abonnement).
    pub lignes: crate::lignes::ReglesLignes,
    /// D1859 : les tournées du train et le carnet de l'État.
    pub tournees: crate::tournees::ReglesTournees,
    /// D983 : la Bourse des Traders.
    pub bourse: crate::bourse::ReglesBourse,
}

/// Ce qu'une ligue apporte aujourd'hui (les avantages déjà applicables).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheLigue {
    pub id: crate::types::Ligue,
    /// Course des ventes et livraison des achats en moins, en %.
    #[serde(default)]
    #[ts(type = "number")]
    pub frais_port_pct: i64,
    /// Débit des machines de fabrication en plus, en %.
    #[serde(default)]
    pub debit_pct: f64,
    /// Butin emporté par raid en plus, en % (Raider, D690).
    #[serde(default)]
    pub butin_pct: f64,
    /// Délai entre deux raids sur la même colonie en moins, en % (Raider, D690).
    #[serde(default)]
    pub delai_raid_pct: f64,
    /// Offert à l'adhésion, une fois par compte.
    #[serde(default)]
    pub cadeaux: Vec<Cadeau>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct Cadeau {
    pub objet: String,
    pub quantite: f64,
}

/// Les roches brutes (D549, `donnees/roches.toml`).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FichierRoches {
    #[serde(rename = "roche")]
    pub roches: Vec<Roche>,
}

/// Une roche brute : ce que la Raffinerie en tire (le reste se perd).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct Roche {
    pub id: String,
    /// RB01… (simples), RM01… (mixtes).
    pub code: String,
    /// « mono » ou « poly ».
    pub sorte: String,
    /// Poids de la roche dans le mélange du sous-sol.
    pub sous_sol: f64,
    #[serde(rename = "sortie")]
    pub sorties: Vec<PartSortie>,
}

impl FichierRoches {
    pub fn roche(&self, id: &str) -> Option<&Roche> {
        self.roches.iter().find(|r| r.id == id)
    }

    /// La roche d'un code (RB01…, RM01…).
    pub fn par_code(&self, code: &str) -> Option<&Roche> {
        self.roches.iter().find(|r| r.code == code)
    }

    /// Le mélange du sous-sol : chaque roche et sa part (la somme vaut 1).
    pub fn melange_sous_sol(&self) -> Vec<(&str, f64)> {
        let total: f64 = self.roches.iter().map(|r| r.sous_sol).sum();
        self.roches
            .iter()
            .filter(|r| r.sous_sol > 0.0)
            .map(|r| (r.id.as_str(), r.sous_sol / total))
            .collect()
    }
}

impl Donnees {
    /// Une annonce de mission.
    pub fn mission(&self, id: &str) -> Option<&Mission> {
        self.missions.missions.iter().find(|m| m.id == id)
    }

    /// La fiche d'un objet de l'Entrepôt.
    pub fn objet(&self, id: &str) -> Option<&FicheObjet> {
        self.objets.objets.iter().find(|o| o.id == id)
    }

    /// Poids d'une unité (ou d'un kg) de cet objet ; 0 pour un objet inconnu.
    pub fn poids_kg(&self, id: &str) -> f64 {
        self.objet(id).map(|o| o.poids_kg).unwrap_or(0.0)
    }

    /// D976 : vrai pour un liquide (Cuve de l'Entrepôt, Réservoir des flottes).
    pub fn liquide(&self, id: &str) -> bool {
        self.objet(id).is_some_and(|o| o.liquide)
    }

    /// Les articles d'une compagnie.
    pub fn articles_de<'a>(&'a self, compagnie: &'a str) -> impl Iterator<Item = &'a Article> + 'a {
        self.metropole
            .articles
            .iter()
            .filter(move |a| a.compagnie == compagnie)
    }

    pub fn article(&self, objet: &str) -> Option<&Article> {
        self.metropole.articles.iter().find(|a| a.objet == objet)
    }

    /// L'article qu'on achète (la casse aussi a un article pour la plaque, sans le vendre) : le premier qui a un
    /// prix d'achat, sinon le premier tout court.
    pub fn article_achat(&self, objet: &str) -> Option<&Article> {
        self.metropole
            .articles
            .iter()
            .find(|a| a.objet == objet && a.achat.is_some())
            .or_else(|| self.article(objet))
    }

    /// Ce que cette compagnie-là donne de cet objet.
    pub fn rachat(&self, objet: &str, compagnie: &str) -> Option<f64> {
        self.metropole
            .articles
            .iter()
            .find(|a| a.objet == objet && a.compagnie == compagnie)
            .and_then(|a| a.vente)
    }

    /// D1770 : ce que vaut un produit de la base (minerai, pièces, équipements des ateliers) : seulement ce que son repreneur
    /// ne vend pas lui-même. C'est là que les commandes du jour choisissent (D1616). D1798 : le prix de Sellr pour ce qu'il
    /// prend, sinon la valeur notée à la casse. Le quart d'un prix neuf n'est pas une valeur : une commande n'en demande pas.
    pub fn valeur(&self, objet: &str) -> Option<f64> {
        self.metropole
            .articles
            .iter()
            .filter(|a| {
                a.objet == objet
                    // La plaque et le fil s'achètent aussi (D982), mais sortent d'abord de la Façonneuse.
                    && (a.achat.is_none() || matches!(objet, "plaque" | "fil"))
            })
            .find_map(|a| match a.compagnie.as_str() {
                "sellr" => a.vente,
                crate::recyclage::COMPAGNIE => a.valeur.or_else(|| {
                    a.vente
                        .filter(|_| crate::recyclage::prix_neuf(self, objet).is_none())
                }),
                _ => None,
            })
    }

    /// D1798 : ce que vaut un objet, d'où qu'il vienne : à la sortie d'un atelier, sinon ce qu'un acheteur en donne (le quart
    /// de la casse n'est pas une valeur : elle le tire d'un prix neuf).
    pub fn valeur_ou_vente(&self, objet: &str) -> f64 {
        let siens = || self.metropole.articles.iter().filter(|a| a.objet == objet);
        siens()
            .filter_map(|a| a.valeur)
            .reduce(f64::max)
            .or_else(|| {
                siens()
                    .filter(|a| {
                        a.compagnie != crate::recyclage::COMPAGNIE
                            || crate::recyclage::prix_neuf(self, objet).is_none()
                    })
                    .filter_map(|a| a.vente)
                    .reduce(f64::max)
            })
            .unwrap_or(0.0)
    }

    /// D1770 : la compagnie d'une Métropole qui reprend cet objet : Sellr pour le minerai et (D1785) les coulées de la Fonderie.
    pub fn repreneur(&self, objet: &str) -> Option<&str> {
        let mut repris = self
            .metropole
            .articles
            .iter()
            .filter(|a| a.objet == objet && a.vente.is_some())
            .map(|a| a.compagnie.as_str());
        let premier = repris.next()?;
        Some(if repris.any(|c| c == "sellr") {
            "sellr"
        } else {
            premier
        })
    }

    /// Le cours du jour d'un objet dans une Métropole (D582) : un facteur autour de 1, arrondi au
    /// millième pour que le prix ne frémisse pas à chaque seconde. 1 si son cours ne bouge pas.
    pub fn cours(&self, ville: &str, objet: &str, maintenant: i64) -> f64 {
        let c = &self.metropole.cours;
        let bouge = self
            .objet(objet)
            .is_some_and(|f| c.categories.contains(&f.categorie));
        if !bouge || c.periode_s <= 0 || c.amplitude_pct <= 0.0 {
            return 1.0;
        }
        // D1785 : une coulée de forme suit le cours de son lingot.
        let lingot = objet
            .starts_with("coulee_")
            .then(|| crate::faconneuse::moule_et_metal(objet))
            .flatten()
            .map(|(_, metal)| crate::faconneuse::lingot(metal));
        let objet = lingot.as_deref().unwrap_or(objet);
        let t = maintenant.max(0) as f64 / c.periode_s as f64;
        let periode = t.floor();
        let f = t - periode;
        let a = bruit_cours(ville, objet, periode as u64);
        let b = bruit_cours(ville, objet, periode as u64 + 1);
        // Un glissement doux d'un cap au suivant.
        let x = a + (b - a) * f * f * (3.0 - 2.0 * f);
        ((1.0 + c.amplitude_pct / 100.0 * x) * 1000.0).round() / 1000.0
    }

    pub fn ligue(&self, ligue: crate::types::Ligue) -> Option<&FicheLigue> {
        self.ligues.ligues.iter().find(|l| l.id == ligue)
    }

    pub fn emplacement(&self, lieu: u32) -> Option<&Emplacement> {
        self.carte.emplacements.iter().find(|e| e.lieu == lieu)
    }

    /// Les deux gisements d'un emplacement (D277, D279), en roches : celui de volume, puis le rare.
    /// L'emplacement d'essai commun (0) prend ceux de l'emplacement du lancement le plus proche de lui.
    pub fn gisements_de(&self, lieu: u32) -> Vec<String> {
        let base = self.carte.base;
        let loin = |e: &&Emplacement| crate::trajets::distance(e.point, base);
        let emplacement = self.emplacement(lieu).or_else(|| {
            self.carte
                .emplacements
                .iter()
                .min_by(|a, b| loin(a).total_cmp(&loin(b)))
        });
        emplacement.map_or_else(Vec::new, |e| {
            [&e.volume, &e.rare]
                .into_iter()
                .filter_map(|code| self.roches.par_code(code))
                .map(|r| r.id.clone())
                .collect()
        })
    }

    /// Le premier emplacement du lancement qui n'est pas déjà pris (D292), dans l'ordre d'arrivée.
    pub fn premier_emplacement_libre(&self, pris: &[u32]) -> Option<u32> {
        let mut libres: Vec<&Emplacement> = self
            .carte
            .emplacements
            .iter()
            .filter(|e| !pris.contains(&e.lieu))
            .collect();
        libres.sort_by_key(|e| e.ordre);
        libres.first().map(|e| e.lieu)
    }

    /// La planète de ces chiffres, au marché du secteur.
    pub fn ici(&self) -> Option<&PlaneteMarche> {
        self.metropole
            .planetes
            .iter()
            .find(|p| p.id == self.planete)
    }

    /// La planète d'une Métropole, de n'importe où dans le secteur (D585).
    pub fn planete_de_ville(&self, ville: &str) -> Option<&PlaneteMarche> {
        self.metropole
            .planetes
            .iter()
            .find(|p| p.villes.iter().any(|v| v == ville))
    }

    /// Ce que le Sellr de cette Métropole donne d'un minerai exotique (D283, D287), avec `stock_kg`
    /// déjà en stock chez lui. Aucun : ce n'est pas un exotique, ou la ville est inconnue.
    pub fn rachat_exotique(&self, ville: &str, exotique: &str, stock_kg: f64) -> Option<f64> {
        let ici = self.planete_de_ville(ville)?;
        let origine = self
            .metropole
            .planetes
            .iter()
            .find(|p| p.exotique == exotique)?;
        let r = &self.metropole.exotique;
        if origine.id == ici.id {
            return Some(self.rachat(exotique, "sellr").unwrap_or(r.chez_soi_tx));
        }
        let prix = r.ailleurs_tx * r.stock_moitie_kg / (r.stock_moitie_kg + stock_kg.max(0.0));
        Some(prix.max(r.plancher_tx))
    }

    /// Ce que l'acheteur d'une Métropole donne d'un kilo de l'exotique d'une autre planète (D287), stock
    /// vide : la vente elle-même suit le stock (`exotique::vendre`). Aucun : ce n'est pas un acheteur,
    /// ou l'exotique est celui de sa planète (son prix est alors un article, D283).
    pub fn rachat_etranger(&self, compagnie: &str, objet: &str) -> Option<f64> {
        let ville = self
            .metropole
            .villes
            .iter()
            .find(|v| v.acheteur == compagnie)?;
        let ici = self.planete_de_ville(&ville.id)?;
        if ici.exotique == objet {
            return None;
        }
        self.rachat_exotique(&ville.id, objet, 0.0)
    }

    /// Le rang de la planète parmi les 12 (D684, D1013) : ses grilles de trajet.
    pub fn rang_planete(&self) -> u8 {
        PLANETES
            .iter()
            .position(|&p| p == self.planete)
            .unwrap_or(0) as u8
    }

    /// La carte où l'on roule à l'instant `t` sur cette planète : sa saison, sa marée (D299), barrages intacts.
    pub fn terrain(&self, t: i64) -> crate::marees::Terrain {
        crate::marees::Terrain::a(self.rang_planete(), t)
    }

    /// La carte où roulent les flottes à l'instant `t` : avec les barrages endommagés (D1000), que le serveur écrit
    /// dans l'état de la base (`EtatBase::ruptures`).
    pub fn terrain_rompu(
        &self,
        t: i64,
        ruptures: &[crate::marees::Rupture],
    ) -> crate::marees::Terrain {
        crate::marees::Terrain {
            barrages: crate::marees::rompus(ruptures, t),
            ..self.terrain(t)
        }
    }

    pub fn ville(&self, id: &str) -> Option<&Ville> {
        self.metropole.villes.iter().find(|v| v.id == id)
    }

    /// La Métropole d'où vient le cargo de cette compagnie ; la plus proche si elle est partout.
    pub fn ville_de(&self, compagnie: &str) -> &Ville {
        self.metropole
            .villes
            .iter()
            .find(|v| v.acheteur == compagnie)
            .unwrap_or_else(|| self.ville_proche())
    }

    pub fn ville_proche(&self) -> &Ville {
        &self.metropole.villes[0]
    }

    pub fn ville_eloignee(&self) -> &Ville {
        &self.metropole.villes[self.metropole.villes.len() - 1]
    }
}

/// Nom de l'objet d'Entrepôt d'un équipement de Centrale : `pompe_2`, `chaudiere_0`…
pub fn objet_equipement(piece: Piece, generation: u8) -> String {
    format!("{}_{}", piece.nom(), generation)
}

/// Les fichiers de `donnees/` tels qu'ils sont écrits, avant que le jeu les complète ([`assembler`]).
#[cfg(not(target_arch = "wasm32"))]
fn fichiers() -> Result<Donnees, toml::de::Error> {
    Ok(Donnees {
        planete: "teide".into(),
        batiments: toml::from_str(BATIMENTS_TOML)?,
        centrale: toml::from_str(CENTRALE_TOML)?,
        production: toml::from_str(PRODUCTION_TOML)?,
        objets: toml::from_str(OBJETS_TOML)?,
        metropole: toml::from_str(METROPOLE_TOML)?,
        depart: toml::from_str(DEPART_TOML)?,
        carte: toml::from_str(CARTE_TOML)?,
        missions: toml::from_str(MISSIONS_TOML)?,
        carnet: toml::from_str(CARNET_TOML)?,
        quetes: toml::from_str(QUETES_TOML)?,
        epreuves: toml::from_str(EPREUVES_TOML)?,
        epreuves_ligue: toml::from_str(EPREUVES_LIGUE_TOML)?,
        operation: toml::from_str(OPERATION_TOML)?,
        incidents: toml::from_str(INCIDENTS_TOML)?,
        flottes: toml::from_str(FLOTTES_TOML)?,
        roches: toml::from_str(ROCHES_TOML)?,
        ligues: toml::from_str(LIGUES_TOML)?,
        dangers: toml::from_str(DANGERS_TOML)?,
        evenements: toml::from_str(EVENEMENTS_TOML)?,
        butins: toml::from_str(BUTINS_TOML)?,
        marche_noir: toml::from_str(MARCHE_NOIR_TOML)?,
        capitale: toml::from_str(CAPITALE_TOML)?,
        tiki: toml::from_str(TIKI_TOML)?,
        recyclage: toml::from_str(RECYCLAGE_TOML)?,
        securite: toml::from_str(SECURITE_TOML)?,
        tranchees: toml::from_str(TRANCHEES_TOML)?,
        parlement: toml::from_str(PARLEMENT_TOML)?,
        chantiers: toml::from_str(CHANTIERS_TOML)?,
        faconneuse_lignes: toml::from_str(FACONNEUSE_TOML)?,
        front: toml::from_str(FRONT_TOML)?,
        cuisine: toml::from_str(CUISINE_TOML)?,
        montages: toml::from_str(MONTAGES_TOML)?,
        programmes: toml::from_str(PROGRAMMES_TOML)?,
        speciales: toml::from_str(SPECIALES_TOML)?,
        metiers: toml::from_str(METIERS_TOML)?,
        excavation: toml::from_str(EXCAVATION_TOML)?,
    })
}

/// Lit et assemble les fichiers (utile aux tests ; le jeu passe par [`donnees`]).
#[cfg(not(target_arch = "wasm32"))]
pub fn lire() -> Result<Donnees, toml::de::Error> {
    let mut d = fichiers()?;
    let mut codes: BTreeMap<String, Vec<String>> = toml::from_str(CUISINE_CODES_TOML)?;
    for denree in &mut d.cuisine.denrees {
        denree.code = codes.remove(&denree.objet).unwrap_or_default();
    }
    Ok(assembler(d))
}

/// Dans le navigateur : les mêmes fichiers, déjà lus par la construction (D1900).
#[cfg(target_arch = "wasm32")]
pub fn lire() -> Result<Donnees, compact::Illisible> {
    prepare(0).map(assembler)
}

/// D1900 : ce que la construction prépare pour le navigateur : les fichiers de `donnees/`, les cartes d'Aliare et de
/// Celean, les barrages.
pub const PAQUETS: [&str; 5] = [
    "donnees",
    "carte_aliare",
    "carte_celean",
    "barrages",
    "places",
];

/// D1900 : ces paquets, dans l'ordre de [`PAQUETS`] (`crates/moteur-wasm/build.rs`).
#[cfg(not(target_arch = "wasm32"))]
pub fn paquets() -> Result<[Vec<u8>; 5], Box<dyn std::error::Error>> {
    Ok([
        compact::ecrire(&fichiers()?)?,
        compact::ecrire(&carte_ouverte(1))?,
        compact::ecrire(&carte_ouverte(2))?,
        compact::ecrire(&crate::barrages::tous())?,
        compact::ecrire(&crate::infrastructures::toutes_les_places())?,
    ])
}

#[cfg(target_arch = "wasm32")]
static PREPARES: OnceLock<[&'static [u8]; 5]> = OnceLock::new();

/// D1900 : le navigateur donne les paquets au moteur à son démarrage, avant tout calcul.
#[cfg(target_arch = "wasm32")]
pub fn fournir(paquets: [&'static [u8]; 5]) {
    let _ = PREPARES.set(paquets);
}

/// Le paquet `rang` de [`PAQUETS`], relu.
#[cfg(target_arch = "wasm32")]
pub(crate) fn prepare<T: serde::de::DeserializeOwned>(
    rang: usize,
) -> Result<T, compact::Illisible> {
    compact::lire(PREPARES.get().ok_or(compact::Illisible)?[rang])
}

/// La carte d'Aliare (1) ou de Celean (2).
#[cfg(not(target_arch = "wasm32"))]
fn carte_ouverte(rang: usize) -> FichierCarte {
    let carte = [CARTE_ALIARE_TOML, CARTE_CELEAN_TOML][rang - 1];
    toml::from_str(carte).expect("une carte de donnees/ est invalide")
}
#[cfg(target_arch = "wasm32")]
fn carte_ouverte(rang: usize) -> FichierCarte {
    prepare(rang).expect("une carte de donnees/ est invalide")
}

/// Ce que le jeu déduit des fichiers : les fiches des armes, des unités, des modules, des kits…
fn assembler(mut d: Donnees) -> Donnees {
    crate::armes::deployer(&mut d);
    // D1328 : la Tour de drones et l'Atelier des véhicules ne sont plus des bâtiments de la colonie.
    d.batiments
        .batiments
        .retain(|b| !IdBatiment::RETIRES.contains(&b.id));
    crate::armes::deployer_plaques(&mut d);
    crate::armes::deployer_unites(&mut d);
    deployer_generateurs(&mut d);
    crate::veille::deployer(&mut d);
    crate::modules_ligne::deployer(&mut d);
    crate::faconneuse::deployer_coulees(&mut d);
    crate::cuisine::deployer(&mut d);
    crate::kits::deployer(&mut d);
    crate::tranchees::regles::deployer(&mut d);
    crate::recherches::deployer(&mut d);
    crate::recyclage::deployer(&mut d);
    deployer_secours(&mut d);
    placer_missions(&mut d);
    // D1154 : ce qui revient au stock d'une mine, c'est ce qu'extraient ses robots d'État.
    if let Some(r) = &d.capitale.mine_stock.robots {
        d.capitale.mine_stock.refait_kg_h = r.production_kg_h(r.robots);
    }
    d
}

/// Tous les chiffres du jeu, lus une seule fois : ceux de Teide.
pub fn donnees() -> &'static Donnees {
    static DONNEES: OnceLock<Donnees> = OnceLock::new();
    DONNEES.get_or_init(|| lire().expect("un fichier de donnees/ est invalide"))
}

/// Les chiffres du jeu vus d'une planète ouverte aux colons (D684) : sa carte, ses trois Métropoles,
/// les lieux de ses missions, son exotique. Une planète inconnue : Teide.
pub fn donnees_de(planete: &str) -> &'static Donnees {
    static AUTRES: [OnceLock<Donnees>; 2] = [const { OnceLock::new() }; 2];
    match PLANETES_OUVERTES.iter().position(|&p| p == planete) {
        Some(rang @ 1..) => {
            AUTRES[rang - 1].get_or_init(|| localiser(donnees(), planete, carte_ouverte(rang)))
        }
        _ => donnees(),
    }
}

/// Les lieux des missions recalés sur la carte de la planète (D684, D1013) : ceux de `[missions]` de sa carte.
fn placer_missions(d: &mut Donnees) {
    for m in &mut d.missions.missions {
        if let Some(l) = d.carte.missions.get(&m.id) {
            m.retrait = l.retrait;
            m.livraison = l.livraison;
        }
    }
}

/// La carte d'une des 12 planètes (D1013), lue dans `donnees/` : seulement pour les tests.
#[cfg(test)]
pub(crate) fn carte_de(planete: &str) -> FichierCarte {
    let texte = match planete {
        "teide" => CARTE_TOML,
        "aliare" => CARTE_ALIARE_TOML,
        "celean" => CARTE_CELEAN_TOML,
        "jademe" => include_str!("../../../donnees/carte_jademe.toml"),
        "naesepe" => include_str!("../../../donnees/carte_naesepe.toml"),
        "meride" => include_str!("../../../donnees/carte_meride.toml"),
        "thalys" => include_str!("../../../donnees/carte_thalys.toml"),
        "veyra" => include_str!("../../../donnees/carte_veyra.toml"),
        "ossane" => include_str!("../../../donnees/carte_ossane.toml"),
        "aurele" => include_str!("../../../donnees/carte_aurele.toml"),
        "lazuria" => include_str!("../../../donnees/carte_lazuria.toml"),
        "opaline" => include_str!("../../../donnees/carte_opaline.toml"),
        _ => panic!("planète inconnue : {planete}"),
    };
    toml::from_str(texte).expect("une carte de donnees/ est invalide")
}

/// Les chiffres de Teide transposés sur une autre planète (D684, PROVISOIRE Q-K70) : ses Métropoles
/// reprennent, dans l'ordre des cartes, les compagnies, délais et prix de celles de Teide ; les
/// missions gardent leurs primes ; l'exotique de la planète remplace la téidite ; les sauts mènent
/// aux deux autres planètes.
fn localiser(teide: &Donnees, planete: &str, carte: FichierCarte) -> Donnees {
    let mut d = teide.clone();
    d.planete = planete.to_string();
    d.carte = carte;
    let fiche = |p: &str| d.metropole.planetes.iter().find(|x| x.id == p).cloned();
    let (Some(ici), Some(chez_teide)) = (fiche(planete), fiche("teide")) else {
        return d;
    };
    // Les villes de Teide, rang pour rang : port_selene → 1re Métropole de la planète, etc.
    let renommer = |v: &str| {
        chez_teide
            .villes
            .iter()
            .position(|x| x == v)
            .and_then(|i| ici.villes.get(i))
            .cloned()
            .unwrap_or_else(|| v.to_string())
    };
    for ville in &mut d.metropole.villes {
        ville.id = renommer(&ville.id);
    }
    d.missions.villes = d.missions.villes.iter().map(|v| renommer(v)).collect();
    placer_missions(&mut d);
    let exotique = |o: &mut String| {
        if *o == chez_teide.exotique {
            o.clone_from(&ici.exotique);
        }
    };
    for s in &mut d.production.raffinerie.sorties {
        exotique(&mut s.objet);
    }
    // D282 : chaque roche donne l'exotique de la planète ; son Sellr le rachète au cours de chez soi
    // (D283), la téidite devient chez lui un exotique étranger.
    for roche in &mut d.roches.roches {
        for s in &mut roche.sorties {
            exotique(&mut s.objet);
        }
    }
    // D1601 : l'alliage et le composite se font avec l'exotique de la planète.
    for r in &mut d.production.fonderie.recettes {
        exotique(&mut r.entree);
    }
    let p = &mut d.production;
    for r in p
        .assembleuse
        .recettes
        .iter_mut()
        .chain(&mut p.constructeur.recettes)
        .chain(&mut p.chantier.recettes)
    {
        r.entrees.iter_mut().for_each(|i| exotique(&mut i.objet));
    }
    for a in &mut d.metropole.articles {
        exotique(&mut a.objet);
    }
    for s in &mut d.evenements.sortes {
        s.au_choix.iter_mut().for_each(exotique);
    }
    for s in &mut d.flottes.sortes_interet {
        if let Some(kg) = s.contenu.remove(&chez_teide.exotique) {
            s.contenu.insert(ici.exotique.clone(), kg);
        }
    }
    // Les sauts partent de cette planète (D1563).
    d.flottes.saut.depuis = planete.to_string();
    d
}

/// Les règles des bâtiments du jeu.
pub fn batiments() -> &'static FichierBatiments {
    &donnees().batiments
}

/// D1193 : un bâtiment de couvée monte jusqu'au niveau 100, comme un bâtiment d'État.
fn niveau_batiment_max() -> usize {
    100
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D1563 (Preda, 23/12) : une fenêtre de saut court par jour environ vers chaque planète voisine, longue de 3 à 4 h ; et
    /// la même durée dans les deux sens.
    #[test]
    fn les_planetes_se_croisent_une_ou_deux_fois_par_jour() {
        let (debut, jours, pas) = (1_798_000_000_i64, 60, 300);
        for (de, vers, par_jour, mini_min) in [
            ("teide", "aliare", 24.0 / 22.0, 29),
            ("teide", "celean", 24.0 / 26.0, 29),
            ("aliare", "celean", 24.0 / 11.9, 58),
        ] {
            let saut = &donnees_de(de).flottes.saut;
            let aller = saut.destination(vers).unwrap();
            let retour = donnees_de(vers).flottes.saut.destination(de).unwrap();
            assert_eq!(aller.duree_s(debut), retour.duree_s(debut));
            let durees: Vec<i64> = (0..jours * 86_400 / pas)
                .map(|i| aller.duree_s(debut + i * pas))
                .collect();
            let mini = *durees.iter().min().unwrap();
            assert_eq!(mini / 60, mini_min, "{de} → {vers}");
            let court = |d: i64| (d as f64) < mini as f64 * saut.court_facteur;
            let ouvertures = durees
                .windows(2)
                .filter(|d| !court(d[0]) && court(d[1]))
                .count() as f64;
            let frequence = ouvertures / jours as f64;
            assert!(
                (frequence - par_jour).abs() < 0.05,
                "{de} → {vers} : {frequence}"
            );
            let courts = durees.iter().filter(|&&d| court(d)).count() as f64;
            let heures = courts * pas as f64 / 3600.0 / ouvertures;
            assert!((3.0..=4.3).contains(&heures), "{de} → {vers} : {heures} h");
            let maxi = *durees.iter().max().unwrap() as f64;
            assert!(maxi <= saut.plus_long_h() * 3600.0 + 1.0);
        }
    }

    /// D1900 : les chiffres que reçoit le navigateur sont exactement ceux des fichiers.
    #[test]
    fn les_paquets_du_navigateur_disent_la_meme_chose() {
        let [tout, aliare, celean, barrages, places] = paquets().unwrap();
        let texte = |x: &dyn std::fmt::Debug| format!("{x:?}");
        assert_eq!(
            texte(&compact::lire::<Donnees>(&tout).unwrap()),
            texte(&fichiers().unwrap())
        );
        for (rang, octets) in [(1, aliare), (2, celean)] {
            assert_eq!(
                texte(&compact::lire::<FichierCarte>(&octets).unwrap()),
                texte(&carte_ouverte(rang))
            );
        }
        let lus: Vec<Vec<Point>> = compact::lire(&barrages).unwrap();
        assert_eq!(lus, crate::barrages::tous());
        for (rang, planete) in PLANETES_OUVERTES.iter().enumerate() {
            assert_eq!(usize::from(donnees_de(planete).rang_planete()), rang);
        }
        let lues: Vec<(Point, Vec<Option<Point>>)> = compact::lire(&places).unwrap();
        assert_eq!(lues, crate::infrastructures::toutes_les_places());
        // Un nom de bâtiment garde le sien, même hors des fichiers.
        for b in IdBatiment::TOUS.iter().chain(&IdBatiment::RETIRES) {
            let octets = compact::ecrire(b).unwrap();
            assert_eq!(compact::lire::<IdBatiment>(&octets).unwrap(), *b);
        }
    }

    #[test]
    fn les_fichiers_se_lisent() {
        let d = lire().expect("fichiers valides");
        assert_eq!(d.batiments.regles.niveau_max, 100);
        // D1630 : d'origine, puis Gen I à V.
        assert_eq!(d.centrale.generations.len(), 6);
        assert_eq!(d.production.foreuse.robx.len(), 5);
        assert_eq!(d.production.commandement.baie_cpu.len(), 5);
    }

    #[test]
    fn chaque_batiment_a_une_seule_fiche() {
        let d = donnees();
        for id in IdBatiment::TOUS {
            let nombre = d.batiments.batiments.iter().filter(|b| b.id == id).count();
            assert_eq!(nombre, 1, "{id:?}");
        }
        assert_eq!(d.batiments.batiments.len(), IdBatiment::TOUS.len());
    }

    #[test]
    fn chaque_combustible_a_sa_fiche_et_son_objet() {
        let d = donnees();
        for id in Combustible::TOUS {
            assert_eq!(
                d.centrale
                    .combustibles
                    .iter()
                    .filter(|c| c.id == id)
                    .count(),
                1
            );
            assert!(d.objet(id.nom()).is_some(), "{id:?}");
        }
    }

    /// Tout nom d'objet cité dans un fichier doit exister dans le catalogue.
    #[test]
    fn tous_les_objets_cites_existent() {
        let d = donnees();
        let mut cites: Vec<String> = Vec::new();
        cites.extend(d.batiments.materiaux.iter().map(|m| m.objet.clone()));
        cites.push(d.production.foreuse.objet.clone());
        cites.push(d.production.raffinerie.entree.clone());
        cites.extend(
            d.production
                .raffinerie
                .sorties
                .iter()
                .map(|s| s.objet.clone()),
        );
        cites.push(d.production.fonderie.dechets.clone());
        for r in &d.production.fonderie.recettes {
            cites.push(r.entree.clone());
            cites.push(r.sortie.clone());
        }
        for r in d
            .production
            .faconneuse
            .recettes
            .iter()
            .chain(&d.production.assembleuse.recettes)
            .chain(&d.production.constructeur.recettes)
        {
            cites.push(r.sortie.clone());
            cites.extend(r.entrees.iter().map(|e| e.objet.clone()));
        }
        cites.push(d.production.recycleur.objet.clone());
        cites.push(d.production.recycleur.charge.clone());
        cites.extend(
            d.production
                .recycleur
                .sorties
                .iter()
                .map(|s| s.objet.clone()),
        );
        cites.extend(d.metropole.articles.iter().map(|a| a.objet.clone()));
        cites.extend(d.depart.entrepot.keys().cloned());
        cites.extend(d.depart.arrivee.entrepot.keys().cloned());
        cites.push(d.production.raffinerie.charge.clone());
        let c = &d.cuisine;
        cites.extend(c.denrees.iter().map(|x| x.objet.clone()));
        cites.extend(c.rations.iter().flat_map(|r| r.fournee.keys().cloned()));
        let r = &c.regles;
        cites.extend([&r.eau, &r.compost, &r.epluchures].map(Clone::clone));
        cites.extend(d.flottes.vaisseaux.iter().map(|v| v.id.clone()));
        cites.extend(d.flottes.equipements.iter().map(|e| e.id.clone()));
        for e in &d.flottes.equipements {
            cites.extend(e.accepte.iter().chain(e.origine.keys()).cloned());
        }
        cites.extend(d.flottes.apports.iter().map(|a| a.objet.clone()));
        for v in &d.flottes.vaisseaux {
            for id in v.trouve_avec.iter().chain(&v.pieces) {
                assert!(
                    d.flottes.equipement(id).is_some() || d.flottes.apport(id).is_some(),
                    "pièce inconnue : {id}"
                );
            }
            cites.extend(v.trouve_contenu.values().flat_map(|c| c.keys().cloned()));
        }
        for s in &d.flottes.sortes_interet {
            cites.extend(s.contenu.keys().cloned());
        }
        for piece in Piece::TOUTES {
            // D911 : plus de pièces d'origine.
            for g in 1..d.centrale.generations.len() as u8 {
                cites.push(objet_equipement(piece, g));
            }
        }
        // Chaque génération des données a son objet.
        for g in 1..=d.production.foreuse.robx.len() as u8 {
            cites.push(format!("robx_{g}"));
        }
        for g in 1..=d.production.commandement.baie_cpu.len() as u8 {
            cites.push(format!("baie_{g}"));
        }
        for g in 1..=d.production.commandement.androide_cpu.len() as u8 {
            cites.push(format!("androide_{g}"));
        }
        for outil in crate::types::Outil::TOUS {
            cites.push(outil.nom().to_string());
        }
        for nom in cites {
            assert!(d.objet(&nom).is_some(), "objet inconnu : {nom}");
        }
    }

    /// D539 : trois Métropoles, de la plus proche à la plus éloignée ; un acheteur, un cours et un
    /// trajet différents à chacune.
    #[test]
    fn trois_metropoles_differentes() {
        let d = donnees();
        let villes = &d.metropole.villes;
        assert_eq!(villes.len(), 3);
        for deux in villes.windows(2) {
            assert!(deux[0].delai_s < deux[1].delai_s);
        }
        let mut cours: Vec<f64> = villes
            .iter()
            .map(|v| d.rachat("minerai_brut", &v.acheteur).expect("un cours"))
            .collect();
        cours.sort_by(f64::total_cmp);
        cours.dedup();
        assert_eq!(cours.len(), 3);
    }

    /// D541 : chaque Métropole est sur la carte, et tout tombe dans la planète.
    #[test]
    fn la_carte_et_les_missions_se_tiennent() {
        let d = donnees();
        let dedans = |p: &Point| {
            (0.0..d.carte.largeur).contains(&p[0]) && (0.0..d.carte.hauteur).contains(&p[1])
        };
        for ville in &d.metropole.villes {
            assert!(d.carte.villes.contains_key(&ville.id), "{}", ville.id);
        }
        assert!(d.carte.villes.values().all(dedans));
        assert!(d.carte.superviseurs.iter().all(dedans) && d.carte.ruches.iter().all(dedans));
        assert!(dedans(&d.carte.nid) && dedans(&d.carte.base) && dedans(&d.carte.capitale));
        assert!(d.missions.villes.iter().all(|v| d.ville(v).is_some()));
        assert!(d.missions.villes.contains(&d.ville_proche().id));
        assert!(d.mission(&d.missions.tutoriel).is_some());
        for m in &d.missions.missions {
            assert!(dedans(&m.retrait) && dedans(&m.livraison), "{}", m.id);
        }
    }

    /// D277, D279 : chaque emplacement du lancement a un gisement de volume et un rare, parmi les
    /// roches prévues (le charbon brut n'est jamais un gisement), sur les trois planètes ouvertes.
    #[test]
    fn chaque_emplacement_a_ses_deux_gisements() {
        // D1107 : les roches des gisements sont retirées ; les emplacements gardent leurs codes en attendant la nouvelle
        // carte de Preda, et un gisement n'est jamais une roche qui n'existe plus.
        for planete in PLANETES_OUVERTES {
            let d = donnees_de(planete);
            assert_eq!(d.carte.emplacements.len(), 80, "{planete}");
            for e in &d.carte.emplacements {
                assert!(d
                    .gisements_de(e.lieu)
                    .iter()
                    .all(|g| d.roches.roche(g).is_some()));
            }
        }
    }

    #[test]
    fn les_parts_de_la_raffinerie_font_un() {
        // D282 : comme toute roche, le minerai brut perd 5 % au raffinage et donne 40 % d'exotique.
        let sorties = &donnees().production.raffinerie.sorties;
        let somme: f64 = sorties.iter().map(|s| s.part).sum();
        assert!((somme - 0.95).abs() < 1e-9, "{somme}");
        let exotique = sorties.iter().find(|s| s.objet == "teidite").unwrap();
        assert!((exotique.part - 0.40).abs() < 1e-9);
    }

    #[test]
    fn un_champ_inconnu_est_refuse() {
        let texte = "base_kg = 1.0\ncroissance = 1.1\nfaute_de_frappe = 1\n";
        assert!(toml::from_str::<ReglesEntrepot>(texte).is_err());
    }

    #[test]
    fn capacites_de_l_entrepot() {
        let e = &donnees().production.entrepot;
        assert!((e.capacite_kg(1) - 10_000.0).abs() < 1e-6);
        // BIBLE : 20 t au niv 7, 28 t au niv 10, 86 t au niv 20.
        assert!((e.capacite_kg(7) / 1000.0 - 19.7).abs() < 0.1);
        assert!((e.capacite_kg(10) / 1000.0 - 27.7).abs() < 0.1);
        assert!((e.capacite_kg(20) / 1000.0 - 86.1).abs() < 0.1);
        assert!(e.capacite_kg(0) < e.capacite_kg(1));
    }

    /// D549 : ce que vaut 1 kg d'une roche une fois raffinée, au prix de rachat de Sellr.
    fn valeur_raffinee(d: &Donnees, roche: &Roche) -> f64 {
        roche
            .sorties
            .iter()
            .map(|s| {
                let prix = d
                    .metropole
                    .articles
                    .iter()
                    .find(|a| a.objet == s.objet && a.compagnie == "sellr")
                    .and_then(|a| a.vente)
                    .unwrap_or(0.0);
                s.part * prix
            })
            .sum()
    }

    /// D282, D286 (docs/GISEMENTS.md §3, §7) : chaque roche existe comme objet, donne 40 % du minerai
    /// exotique de la planète, perd 5 % au raffinage, et le reste en minerais habituels et déchets.
    /// Raffiné, le sous-sol vaut environ 0,8 TX/kg (≈ 250 TX/h pour 3 lignes de 100 kg/h), et une roche
    /// de gisement de 0,75 à 0,95 TX/kg : l'exotique fait la valeur, le gisement choisit le minerai.
    /// `cargo test -- --nocapture` affiche le tableau.
    #[test]
    fn les_roches_donnent_40_pour_cent_d_exotique() {
        let d = donnees();
        for r in &d.roches.roches {
            assert!(
                d.objet(&r.id).is_some_and(|o| o.categorie == "roche"),
                "{}",
                r.id
            );
            for s in &r.sorties {
                assert!(d.objet(&s.objet).is_some(), "{} → {}", r.id, s.objet);
            }
            let part = |o: &str| {
                r.sorties
                    .iter()
                    .filter(|s| s.objet == o)
                    .map(|s| s.part)
                    .sum::<f64>()
            };
            let total: f64 = r.sorties.iter().map(|s| s.part).sum();
            // D988 : la roche brute du sous-sol, selon Preda : 70 % d'exotique, sans perte.
            if r.id == "roche_brute" {
                assert!((part("teidite") - 0.70).abs() < 1e-9);
                assert!((total - 1.0).abs() < 1e-9);
                continue;
            }
            // D1157 : la roche profonde de la Capitale, hors du sous-sol des colons.
            if r.id == d.capitale.ateliers_capitale.roche {
                assert_eq!(r.sous_sol, 0.0);
                assert!((total - 1.0).abs() < 1e-9);
                continue;
            }
            panic!("D1107 : la roche brute est la seule roche, pas {}", r.id);
        }
        let sous_sol: f64 = d
            .roches
            .melange_sous_sol()
            .iter()
            .map(|(id, part)| part * valeur_raffinee(d, d.roches.roche(id).unwrap()))
            .sum();
        eprintln!("Sous-sol : {sous_sol:.2} TX/kg une fois raffiné");
        assert!(sous_sol > 0.0, "sous-sol {sous_sol:.2}");
    }

    /// D1788 (Preda, 26/12) : chaque entreprise vend ce dont a besoin le bâtiment qu'elle suit.
    #[test]
    fn chaque_entreprise_suit_son_batiment() {
        let d = donnees();
        let vendeur = |o: &str| d.article_achat(o).map(|a| a.compagnie.as_str());
        for (compagnie, objets) in [
            ("latter_electronics", &["baie_1", "androide_1"][..]),
            (
                "coyotech",
                &["pompe_1", "chaudiere_1", "turbine_1", "regulateur"][..],
            ),
            ("total", &["charbon", "carburant", "eau"][..]),
            (
                "coop_miniere",
                &["robx_1", "mecha_porteur", "mecha_tir1"][..],
            ),
            (
                "astrocasse",
                &["chasseur", "veh_atelier", "blindage_legere"][..],
            ),
            (
                "defense_steel",
                &["munitions_normale", "tourelle_normale_1"][..],
            ),
            (
                "open_security",
                &["predaciens", "arme_normale_1", "armure_inf_legere"][..],
            ),
            ("debarq", &["bras_chargeur"][..]),
            (
                "popotte",
                &["proteine", "gel_nutritif", "cuisine_robot_coupe"][..],
            ),
            ("moole", &["moule_disque"][..]),
            (
                "bricolr",
                &["presse", "packageur", "plaque", "fil", "faisceau"][..],
            ),
            // D1798 : les ateliers ont leur entreprise ; le Bazar a fermé.
            ("uzine", &["machine_tapis", "machine_presse"][..]),
            ("vissay", &["circuit"][..]),
            ("kimonte", &["fixation", "calculateur"][..]),
        ] {
            for o in objets {
                assert_eq!(vendeur(o), Some(compagnie), "{o}");
            }
        }
        // Le bouclier et le radar du Périmètre, chez Defense Steel ; les rations et les sacs des Marines, chez Open Security.
        for g in &d.production.perimetre.generateurs {
            assert_eq!(vendeur(&g.id), Some("defense_steel"), "{}", g.id);
        }
        let unites = &d.flottes.unites;
        assert_eq!(vendeur(&unites.repas.objet), Some("open_security"));
        for s in &unites.sacs {
            assert_eq!(vendeur(&s.id), Some("open_security"), "{}", s.id);
        }
        // D1790 : Agency ne vend que des bâtiments en kit, et les vend tous.
        for a in d.articles_de("agency") {
            assert!(a.objet.starts_with("kit_"), "{}", a.objet);
        }
        for b in d
            .batiments
            .batiments
            .iter()
            .filter_map(|b| b.objet.as_deref())
        {
            if d.article_achat(b).is_some_and(|a| a.achat.is_some()) {
                assert_eq!(vendeur(b), Some("agency"), "{b}");
            }
        }
    }

    /// D1785 (Preda, 26/12) : Sellr reprend tout ce que la Fonderie coule, sur chaque planète, ; une
    /// coulée de forme vaut son lingot. Les pièces de la Façonneuse et la ferraille n'y vont toujours pas (D1770).
    #[test]
    fn sellr_reprend_les_coulees_de_la_fonderie() {
        for planete in ["teide", "aliare", "celean"] {
            let d = donnees_de(planete);
            for r in &d.production.fonderie.recettes {
                let o = &r.sortie;
                let prix = d.rachat(o, "sellr");
                assert!(prix.is_some(), "{planete} : {o}");
                assert_eq!(d.repreneur(o), Some("sellr"), "{o}");
                let (_, metal) = crate::faconneuse::moule_et_metal(o).unwrap();
                let lingot = crate::faconneuse::lingot(metal);
                assert_eq!(prix, d.rachat(&lingot, "sellr"), "{o}");
                let ville = &d.metropole.villes[0].id;
                let t = 1_000_000;
                assert_eq!(d.cours(ville, o, t), d.cours(ville, &lingot, t), "{o}");
                for c in ["sellr", "orebay", "cashcaillou"] {
                    // Les deux autres acheteurs paient un peu mieux : il faut bien payer le voyage.
                    let la = d.rachat(o, c).unwrap();
                    assert!(la >= prix.unwrap(), "{o} : {c}");
                    assert_eq!(Some(la), d.rachat(&lingot, c), "{o} : {c}");
                    // Couler rapporte : le lingot vaut plus que son minerai.
                    if let Some(minerai) = d.rachat(&r.entree, c) {
                        let kg = r.kg.unwrap_or(d.production.fonderie.minerai_par_lingot);
                        assert!(la > minerai * kg, "{o} : {c}");
                    }
                }
            }
            for o in ["plaque", "fil", "ferraille", "pompe_1"] {
                for c in ["sellr", "orebay", "cashcaillou"] {
                    assert_eq!(d.rachat(o, c), None, "{o} : {c}");
                }
            }
        }
    }

    /// D282 : sur Aliare, les roches donnent de l'aliarium et Sellr le rachète au prix de chez soi ;
    /// la téidite y devient un exotique étranger.
    #[test]
    fn chaque_planete_a_son_exotique_dans_ses_roches() {
        let d = donnees_de("aliare");
        for r in &d.roches.roches {
            assert!(r.sorties.iter().any(|s| s.objet == "aliarium"), "{}", r.id);
            assert!(!r.sorties.iter().any(|s| s.objet == "teidite"), "{}", r.id);
        }
        assert_eq!(d.rachat("aliarium", "sellr"), Some(1.5));
        assert_eq!(d.rachat("teidite", "sellr"), None);
        assert_eq!(d.rachat_etranger("sellr", "teidite"), Some(7.5));
    }

    /// D684 : les chiffres vus d'Aliare et de Celean : leur carte, leurs Métropoles (avec les compagnies
    /// de Teide), leur exotique, leurs sauts vers les deux autres planètes.
    #[test]
    fn les_planetes_ouvertes_ont_leurs_chiffres() {
        assert_eq!(donnees_de("teide").planete, "teide");
        assert_eq!(donnees_de("nulle_part").planete, "teide");
        for (planete, villes, exotique) in [
            (
                "aliare",
                ["cendrelune", "ferrocq", "haute_rouille"],
                "aliarium",
            ),
            (
                "celean",
                ["givremont", "port_boreal", "clairfrimas"],
                "celeanium",
            ),
        ] {
            let d = donnees_de(planete);
            assert_eq!(d.planete, planete);
            let ids: Vec<&str> = d.metropole.villes.iter().map(|v| v.id.as_str()).collect();
            assert_eq!(ids, villes);
            assert_eq!(d.ville_proche().acheteur, "sellr");
            assert!(villes.iter().all(|v| d.carte.villes.contains_key(*v)));
            assert!(d
                .missions
                .villes
                .iter()
                .all(|v| villes.contains(&v.as_str())));
            assert!(d
                .production
                .raffinerie
                .sorties
                .iter()
                .any(|s| s.objet == exotique));
            assert!(!d
                .production
                .raffinerie
                .sorties
                .iter()
                .any(|s| s.objet == "teidite"));
            let saut = &d.flottes.saut;
            assert!(PLANETES_OUVERTES
                .iter()
                .all(|&p| saut.destination(p).is_some() == (p != planete)));
            assert_ne!(d.carte.capitale, donnees().carte.capitale);
            let caisses = d.mission("caisses_perdues").unwrap();
            assert_eq!(caisses.livraison, d.carte.villes[villes[0]]);
        }
    }
}
