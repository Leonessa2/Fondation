//! Les petits types partagés par tout le moteur (et, tels quels, par l'interface).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Les ligues (BIBLE §10, D24) ; D944 : Logistic, la cinquième.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Ligue {
    Raider,
    Trader,
    Worker,
    Support,
    /// D944 (Preda, 11/12 : « Trader finance, Worker crée, Logistique amène, Support protège, Raider attaque ») : le
    /// train des gares des Superviseurs.
    Logistic,
}

/// Les 17 bâtiments communs d'une base (BIBLE §5.4.2 ; D979 : l'Atelier des véhicules ; D983 : la Bourse ; D1142 : le
/// Constructeur).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum IdBatiment {
    Commandement,
    Centrale,
    TourDrones,
    Entrepot,
    Quai,
    Spatioport,
    Foreuse,
    Raffinerie,
    Fonderie,
    Faconneuse,
    /// D1149 : le troisième maillon de la chaîne ; ses recettes (maquette de l'atelier) se font comme à un atelier, en
    /// attendant le mini-jeu des bras.
    Assembleuse,
    /// D1142 (Lot 21, D1220) : le dernier maillon de la chaîne (Fonderie › Façonneuse › Assembleuse › Constructeur) ; son
    /// mini-jeu n'est pas encore défini (Q-ING73) : il ne produit rien.
    Constructeur,
    /// L'ancien Atelier (D546).
    Chantier,
    /// D1332 (Preda, 20/12 : « le Labo permet de choisir la recherche qu'on veut faire, et d'y réunir les composants
    /// nécessaires pour lancer le projet dans le Chantier ») : les recherches se choisissent au Labo.
    Labo,
    /// D979 (Preda, N1 : « Atelier, comme le Chantier mais pour les véhicules ») : il accélère les améliorations des
    /// équipements des véhicules. Sa clé n'est pas « atelier », l'ancien nom du Chantier.
    AtelierVehicules,
    Fusionneur,
    Recycleur,
    /// D983 (Preda, N4) : la Bourse des Traders (actions des compagnies, indices des planètes).
    Bourse,
    Perimetre,
    /// D1333 (Preda, 20/12, liste des Bâtiments-Terran) : la Caserne de la colonie (en kit) ; elle formera les humains
    /// des Châssis-Units-Terran (lot S9).
    Caserne,
    /// D1333 : le Radar de la colonie, réservé aux Logisticiens (en kit).
    Radar,
    /// D1333 : la Gare de la colonie, réservée aux Logisticiens (en kit).
    Gare,
    /// D1333 : le Lance-missiles de la colonie, réservé aux Raiders (en kit).
    LanceMissiles,
    /// D1433 : la Cuisine des rations, réservée aux Workers (en kit).
    Cuisine,
}

impl IdBatiment {
    /// Le nom court du bâtiment, celui des adresses et des fichiers : « raffinerie », « tour_drones ».
    pub fn cle(self) -> &'static str {
        match self {
            IdBatiment::Commandement => "commandement",
            IdBatiment::Centrale => "centrale",
            IdBatiment::TourDrones => "tour_drones",
            IdBatiment::Entrepot => "entrepot",
            IdBatiment::Quai => "quai",
            IdBatiment::Spatioport => "spatioport",
            IdBatiment::Foreuse => "foreuse",
            IdBatiment::Raffinerie => "raffinerie",
            IdBatiment::Fonderie => "fonderie",
            IdBatiment::Faconneuse => "faconneuse",
            IdBatiment::Assembleuse => "assembleuse",
            IdBatiment::Constructeur => "constructeur",
            IdBatiment::Chantier => "chantier",
            IdBatiment::Labo => "labo",
            IdBatiment::AtelierVehicules => "atelier_vehicules",
            IdBatiment::Fusionneur => "fusionneur",
            IdBatiment::Recycleur => "recycleur",
            IdBatiment::Bourse => "bourse",
            IdBatiment::Perimetre => "perimetre",
            IdBatiment::Caserne => "caserne",
            IdBatiment::Radar => "radar",
            IdBatiment::Gare => "gare",
            IdBatiment::LanceMissiles => "lance_missiles",
            IdBatiment::Cuisine => "cuisine",
        }
    }

    /// Les bâtiments de la colonie. D1328 (Preda, 20/12) : la Tour de drones et l'Atelier des véhicules n'en sont plus
    /// ([`IdBatiment::RETIRES`]).
    pub const TOUS: [IdBatiment; 22] = [
        IdBatiment::Commandement,
        IdBatiment::Centrale,
        IdBatiment::Entrepot,
        IdBatiment::Quai,
        IdBatiment::Spatioport,
        IdBatiment::Foreuse,
        IdBatiment::Raffinerie,
        IdBatiment::Fonderie,
        IdBatiment::Faconneuse,
        IdBatiment::Assembleuse,
        IdBatiment::Constructeur,
        IdBatiment::Chantier,
        IdBatiment::Labo,
        IdBatiment::Fusionneur,
        IdBatiment::Recycleur,
        IdBatiment::Bourse,
        IdBatiment::Perimetre,
        IdBatiment::Caserne,
        IdBatiment::Radar,
        IdBatiment::Gare,
        IdBatiment::LanceMissiles,
        IdBatiment::Cuisine,
    ];

    /// D1328 : les bâtiments retirés de la colonie. Leurs noms se lisent encore (bases d'avant), le moteur les en retire
    /// (`EtatBase::retirer_tour_et_atelier`).
    pub const RETIRES: [IdBatiment; 2] = [IdBatiment::TourDrones, IdBatiment::AtelierVehicules];
}

/// Lecture d'un nom de bâtiment : « atelier » est l'ancien nom du Chantier (D546).
impl<'de> Deserialize<'de> for IdBatiment {
    fn deserialize<D: serde::Deserializer<'de>>(lecteur: D) -> Result<IdBatiment, D::Error> {
        #[derive(Deserialize)]
        #[serde(rename_all = "snake_case")]
        enum Lu {
            Commandement,
            Centrale,
            TourDrones,
            Entrepot,
            Quai,
            Spatioport,
            Foreuse,
            Raffinerie,
            Fonderie,
            Faconneuse,
            Assembleuse,
            Constructeur,
            #[serde(alias = "atelier")]
            Chantier,
            Labo,
            AtelierVehicules,
            Fusionneur,
            Recycleur,
            Bourse,
            Perimetre,
            Caserne,
            Radar,
            Gare,
            LanceMissiles,
            Cuisine,
        }
        Ok(match Lu::deserialize(lecteur)? {
            Lu::Commandement => IdBatiment::Commandement,
            Lu::Centrale => IdBatiment::Centrale,
            Lu::TourDrones => IdBatiment::TourDrones,
            Lu::Entrepot => IdBatiment::Entrepot,
            Lu::Quai => IdBatiment::Quai,
            Lu::Spatioport => IdBatiment::Spatioport,
            Lu::Foreuse => IdBatiment::Foreuse,
            Lu::Raffinerie => IdBatiment::Raffinerie,
            Lu::Fonderie => IdBatiment::Fonderie,
            Lu::Faconneuse => IdBatiment::Faconneuse,
            Lu::Assembleuse => IdBatiment::Assembleuse,
            Lu::Constructeur => IdBatiment::Constructeur,
            Lu::Chantier => IdBatiment::Chantier,
            Lu::Labo => IdBatiment::Labo,
            Lu::AtelierVehicules => IdBatiment::AtelierVehicules,
            Lu::Fusionneur => IdBatiment::Fusionneur,
            Lu::Recycleur => IdBatiment::Recycleur,
            Lu::Bourse => IdBatiment::Bourse,
            Lu::Perimetre => IdBatiment::Perimetre,
            Lu::Caserne => IdBatiment::Caserne,
            Lu::Radar => IdBatiment::Radar,
            Lu::Gare => IdBatiment::Gare,
            Lu::LanceMissiles => IdBatiment::LanceMissiles,
            Lu::Cuisine => IdBatiment::Cuisine,
        })
    }
}

/// Les combustibles de la Centrale (BIBLE §8.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Combustible {
    Biomasse,
    Charbon,
    Gaz,
    Carburant,
    Nucleaire,
}

impl Combustible {
    pub const TOUS: [Combustible; 5] = [
        Combustible::Biomasse,
        Combustible::Charbon,
        Combustible::Gaz,
        Combustible::Carburant,
        Combustible::Nucleaire,
    ];

    /// Nom de l'objet d'Entrepôt correspondant.
    pub fn nom(self) -> &'static str {
        match self {
            Combustible::Biomasse => "biomasse",
            Combustible::Charbon => "charbon",
            Combustible::Gaz => "gaz",
            Combustible::Carburant => "carburant",
            Combustible::Nucleaire => "nucleaire",
        }
    }
}

/// Les trois équipements d'une ligne de Centrale.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Piece {
    Pompe,
    Chaudiere,
    Turbine,
}

impl Piece {
    pub const TOUTES: [Piece; 3] = [Piece::Pompe, Piece::Chaudiere, Piece::Turbine];

    pub fn nom(self) -> &'static str {
        match self {
            Piece::Pompe => "pompe",
            Piece::Chaudiere => "chaudiere",
            Piece::Turbine => "turbine",
        }
    }
}

/// Les outils de la Centrale (D322). Un seul de chaque compte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Outil {
    Regulateur,
    Economiseur,
    Refroidisseur,
}

impl Outil {
    pub const TOUS: [Outil; 3] = [Outil::Regulateur, Outil::Economiseur, Outil::Refroidisseur];

    /// Nom de l'objet d'Entrepôt correspondant.
    pub fn nom(self) -> &'static str {
        match self {
            Outil::Regulateur => "regulateur",
            Outil::Economiseur => "economiseur",
            Outil::Refroidisseur => "refroidisseur",
        }
    }
}

/// Mode de puissance de la Centrale (D323).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Manuel,
    Auto,
}
