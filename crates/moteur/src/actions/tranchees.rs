//! D2061 : les ordres du chantier des tranchées ; les règles sont dans `tranchees/chantier.rs`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::Refus;
use crate::donnees::Donnees;
use crate::etat::EtatBase;
use crate::tranchees::chantier::{self, Metier, TravailBunker};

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
    /// `metier` : ce dont il s'occupe d'abord (creuser, sans précision).
    Affecter {
        generation: u8,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        metier: Option<Metier>,
    },
    Rappeler {
        generation: u8,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        metier: Option<Metier>,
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
    /// D2082 : un piège à fabriquer par les Robx du Chantier, ou y renoncer.
    FabriquerPiege {
        objet: String,
    },
    RenoncerPiege {
        rang: usize,
    },
    /// D2089 : réveiller le terrier de la prochaine mine : une vague en sort.
    Reveiller,
}

/// `Action::Tranchees`.
pub(super) fn ordonner(
    d: &Donnees,
    etat: &mut EtatBase,
    ordre: &OrdreTranchees,
    maintenant: i64,
) -> Result<(), Refus> {
    use OrdreTranchees::*;
    match ordre {
        Reveiller => crate::tranchees::terriers::reveiller(d, etat, maintenant),
        FabriquerPiege { objet } => chantier::fabriquer_piege(d, etat, objet),
        RenoncerPiege { rang } => chantier::renoncer_piege(d, etat, *rang),
        Prevoir {
            piece,
            r,
            c,
            courte,
        } => chantier::prevoir(d, etat, piece, *r, *c, *courte),
        Bunker { c } => chantier::prevoir_bunker(d, etat, *c),
        Oublier { c } => chantier::oublier(d, etat, *c),
        Affecter { generation, metier } => chantier::affecter(d, etat, *generation, *metier),
        Rappeler { generation, metier } => chantier::rappeler(etat, *generation, *metier),
        PoserPiege { objet, c, autre } => chantier::poser_piege(d, etat, objet, *c, *autre),
        RetirerPiege { c, lieu } => chantier::retirer_piege(d, etat, *c, lieu),
        TravaillerBunker { c, travail } => chantier::travailler_bunker(d, etat, *c, *travail),
        Poster {
            flotte,
            vaisseau,
            poste,
        } => chantier::poster(d, etat, *flotte, *vaisseau, poste.as_deref()),
        PlacerTourelle { tourelle, place } => {
            chantier::placer_tourelle(d, etat, *tourelle, place.as_deref())
        }
    }
}
