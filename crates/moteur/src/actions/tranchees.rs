//! D2061 : les ordres du chantier des tranchées ; les règles sont dans `tranchees/chantier.rs`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::Refus;
use crate::donnees::Donnees;
use crate::etat::EtatBase;
use crate::tranchees::chantier::{self, TravailBunker};

/// Un ordre donné depuis l'écran de la défense.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "ordre", rename_all = "snake_case")]
pub enum OrdreTranchees {
    /// Prévoir une pièce de la main ; `courte` : la longue, raccourcie pour joindre deux tranchées.
    Prevoir {
        piece: String,
        r: u8,
        c: usize,
        #[serde(default)]
        courte: bool,
    },
    Bunker {
        c: usize,
    },
    /// Une pièce prévue ne se creusera plus.
    Oublier {
        c: usize,
    },
    Relancer,
    Affecter {
        generation: u8,
    },
    Rappeler {
        generation: u8,
    },
    PoserPiege {
        objet: String,
        c: usize,
        #[serde(default)]
        autre: bool,
    },
    RetirerPiege {
        c: usize,
        lieu: String,
    },
    TravaillerBunker {
        c: usize,
        travail: Option<TravailBunker>,
    },
    Poster {
        flotte: usize,
        vaisseau: usize,
        poste: Option<String>,
    },
    PlacerTourelle {
        tourelle: usize,
        place: Option<String>,
    },
}

/// `Action::Tranchees`.
pub(super) fn ordonner(
    d: &Donnees,
    etat: &mut EtatBase,
    ordre: &OrdreTranchees,
) -> Result<(), Refus> {
    use OrdreTranchees::*;
    match ordre {
        Prevoir {
            piece,
            r,
            c,
            courte,
        } => chantier::prevoir(d, etat, piece, *r, *c, *courte),
        Bunker { c } => chantier::prevoir_bunker(d, etat, *c),
        Oublier { c } => chantier::oublier(d, etat, *c),
        Relancer => chantier::relancer(d, etat),
        Affecter { generation } => chantier::affecter(d, etat, *generation),
        Rappeler { generation } => chantier::rappeler(etat, *generation),
        PoserPiege { objet, c, autre } => chantier::poser_piege(etat, objet, *c, *autre),
        RetirerPiege { c, lieu } => chantier::retirer_piege(etat, *c, lieu),
        TravaillerBunker { c, travail } => chantier::travailler_bunker(d, etat, *c, *travail),
        Poster {
            flotte,
            vaisseau,
            poste,
        } => chantier::poster(d, etat, *flotte, *vaisseau, poste.as_deref()),
        PlacerTourelle { tourelle, place } => {
            chantier::placer_tourelle(etat, *tourelle, place.as_deref())
        }
    }
}
