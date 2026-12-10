//! Les petits types partagés par tout le moteur (et, tels quels, par l'interface).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Les quatre ligues (BIBLE §10, D24).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Ligue {
    Raider,
    Trader,
    Worker,
    Support,
}

/// Les 14 bâtiments communs d'une base (BIBLE §5.4.2).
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
    /// L'ancien Atelier (D546).
    Chantier,
    Fusionneur,
    Recycleur,
    Perimetre,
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
            IdBatiment::Chantier => "chantier",
            IdBatiment::Fusionneur => "fusionneur",
            IdBatiment::Recycleur => "recycleur",
            IdBatiment::Perimetre => "perimetre",
        }
    }

    pub const TOUS: [IdBatiment; 14] = [
        IdBatiment::Commandement,
        IdBatiment::Centrale,
        IdBatiment::TourDrones,
        IdBatiment::Entrepot,
        IdBatiment::Quai,
        IdBatiment::Spatioport,
        IdBatiment::Foreuse,
        IdBatiment::Raffinerie,
        IdBatiment::Fonderie,
        IdBatiment::Faconneuse,
        IdBatiment::Chantier,
        IdBatiment::Fusionneur,
        IdBatiment::Recycleur,
        IdBatiment::Perimetre,
    ];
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
            #[serde(alias = "atelier")]
            Chantier,
            Fusionneur,
            Recycleur,
            Perimetre,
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
            Lu::Chantier => IdBatiment::Chantier,
            Lu::Fusionneur => IdBatiment::Fusionneur,
            Lu::Recycleur => IdBatiment::Recycleur,
            Lu::Perimetre => IdBatiment::Perimetre,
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

/// D881 : d'où les pompes de la Centrale tirent leur eau. Capitale : le réseau d'eau, s'il alimente la base
/// (abonnement ou programme d'aide) ; sinon, ou en Forage, les pompes forent elles-mêmes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum SourceEau {
    Forage,
    #[default]
    Capitale,
}

/// D881 : ce que brûlent les chaudières de la Centrale. Capitale : le gaz de ville, si l'abonnement au gaz court ;
/// sinon, ou en Entrepôt, le combustible chargé dans la Centrale, dans l'ordre des priorités.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum SourceChaudieres {
    Entrepot,
    #[default]
    Capitale,
}

/// Mode de puissance de la Centrale (D323).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Manuel,
    Auto,
}
