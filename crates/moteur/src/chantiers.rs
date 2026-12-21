//! Les chantiers planétaires de la Capitale (BIBLE §12.1, D23, D224, D651), première version. Les colons
//! d'une planète les financent ensemble, en TX et en pièces de leur Entrepôt ; chaque niveau atteint
//! améliore toute la planète. Chaque don rapporte des points de **civisme** (badge et classement).
//! Premier chantier : les **radars des Superviseurs**, qui repèrent mieux les cargaisons étrangères au
//! retour des flottes (D601). Le serveur tient l'avancement de chaque planète et l'écrit dans la base
//! avant chaque action ; les dons faits pendant l'action attendent dans `dons_chantiers` qu'il les
//! compte.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::Donnees;
use crate::etat::{EtatBase, TUTO_LIBRE};

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FichierChantiers {
    /// Points de civisme pour 100 TX donnés (une pièce compte pour son prix de rachat chez Sellr).
    pub points_par_100_tx: i64,
    /// D1427 : les travaux d'un projet de région financé, en secondes réelles : son niveau ne compte qu'après.
    #[ts(type = "number")]
    pub travaux_s: i64,
    #[serde(rename = "chantier")]
    pub chantiers: Vec<FicheChantier>,
}

/// Un chantier : la pièce qu'il demande, ce que gagne la planète à chaque niveau, et ses niveaux.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheChantier {
    pub id: String,
    pub objet: String,
    /// La valeur de l'effet sans chantier, et ce qu'ajoute chaque niveau.
    pub effet_base: f64,
    pub effet_par_niveau: f64,
    /// Un **projet** (D828) plutôt qu'un chantier : chaque fois qu'il est financé, il agit pendant tant de
    /// secondes, puis on le finance à nouveau (ses niveaux reviennent en boucle).
    #[serde(default)]
    #[ts(type = "number | null")]
    pub projet_s: Option<i64>,
    /// D936 : un chantier par région (`regions.rs`) : chaque région a son avancement, sous la clé `{id}@{région}`.
    #[serde(default)]
    pub par_region: bool,
    /// D937 : un chantier par région qui n'existe pas dans la région de la Capitale (le Port des Métropoles).
    #[serde(default)]
    pub sans_capitale: bool,
    /// D1138 : un bâtiment des villes (Port, Remparts) : il se monte ville par ville, pas Superviseur par Superviseur.
    #[serde(default)]
    pub par_ville: bool,
    #[serde(rename = "niveau")]
    pub niveaux: Vec<NiveauChantier>,
}

/// Ce qu'il faut réunir pour passer un niveau.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct NiveauChantier {
    #[ts(type = "number")]
    pub tx: i64,
    pub quantite: f64,
}

/// L'avancement d'un chantier sur une planète : le niveau atteint, et ce qui est déjà réuni pour le
/// suivant.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Avancement {
    pub niveau: u32,
    #[ts(type = "number")]
    pub tx: i64,
    pub quantite: f64,
    /// Un projet (D828) : il agit jusqu'à cet instant.
    #[serde(default)]
    #[ts(type = "number | null")]
    pub actif_jusqu_a: Option<i64>,
    /// D1427 : un projet de région financé est en travaux jusqu'à cet instant réel (le serveur le tient).
    #[serde(default)]
    #[ts(type = "number | null")]
    pub travaux_fin: Option<i64>,
}

/// D936 : le bâtiment Radar des Superviseurs, monté région par région par les projets de la Capitale.
pub const RADAR: &str = "radar";

/// Le projet de la Capitale qui actionne les Superviseurs pour repousser les vers (D828).
pub const REPOUSSER_VERS: &str = "repousse_vers";

/// Un don fait pendant l'action, que le serveur ajoute à l'avancement de la planète.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Don {
    pub chantier: String,
    /// Le niveau que le don finance.
    pub niveau: u32,
    #[ts(type = "number")]
    pub tx: i64,
    pub quantite: f64,
    #[ts(type = "number")]
    pub points: i64,
}

impl FicheChantier {
    /// D936, D937 : les régions où ce chantier se finance (aucune pour un chantier de toute la planète).
    pub fn regions(&self, d: &Donnees) -> Vec<String> {
        if !self.par_region {
            return Vec::new();
        }
        if !self.par_ville {
            return crate::regions::regions(d);
        }
        crate::regions::villes(d)
            .into_iter()
            .filter(|r| !(self.sans_capitale && r == crate::regions::CAPITALE))
            .collect()
    }

    /// L'effet du chantier à ce niveau.
    pub fn effet(&self, niveau: u32) -> f64 {
        self.effet_base + self.effet_par_niveau * f64::from(niveau)
    }

    /// Ce qu'il faut réunir pour passer ce niveau (un projet revient en boucle sur ses niveaux).
    pub fn besoin(&self, niveau: u32) -> Option<&NiveauChantier> {
        match self.projet_s {
            Some(_) if !self.niveaux.is_empty() => {
                self.niveaux.get(niveau as usize % self.niveaux.len())
            }
            _ => self.niveaux.get(niveau as usize),
        }
    }
}

/// La fin du projet `id` de la planète, s'il agit encore à l'instant `t` (D828).
pub fn actif_jusqu_a(etat: &EtatBase, id: &str, t: i64) -> Option<i64> {
    etat.chantiers
        .get(id)
        .and_then(|a| a.actif_jusqu_a)
        .filter(|&fin| fin > t)
}

/// Jusqu'à quand les Superviseurs repoussent les vers de leur rayon (D828), sans s'occuper de l'heure.
pub fn vers_repousses(etat: &EtatBase) -> Option<i64> {
    etat.chantiers
        .get(REPOUSSER_VERS)
        .and_then(|a| a.actif_jusqu_a)
}

/// Le niveau d'un chantier sur la planète du joueur.
pub fn niveau(etat: &EtatBase, id: &str) -> u32 {
    etat.chantiers.get(id).map_or(0, |a| a.niveau)
}

/// La chance (%) que les Superviseurs repèrent l'exotique d'ailleurs au retour d'une flotte (D601),
/// avec les Radars de la région de la base (D936).
pub fn detection_pct(d: &Donnees, etat: &EtatBase) -> f64 {
    let region = crate::regions::de_point(d, etat.position(d));
    d.chantiers
        .chantiers
        .iter()
        .find(|c| c.id == RADAR)
        .map_or(d.flottes.saut.detection_pct, |c| {
            c.effet(niveau(etat, &crate::regions::cle(RADAR, &region)))
        })
}

/// Les points de civisme d'un don.
pub fn points(d: &Donnees, objet: &str, tx: i64, quantite: f64) -> i64 {
    let prix = d.article(objet).and_then(|a| a.vente).unwrap_or(0.0);
    let valeur = tx + (quantite * prix).round() as i64;
    valeur * d.chantiers.points_par_100_tx / 100
}

/// Donne au chantier ce qu'il lui manque encore pour son prochain niveau, au plus : des TX, des pièces
/// de l'Entrepôt, ou les deux.
pub fn contribuer(
    d: &Donnees,
    etat: &mut EtatBase,
    chantier: &str,
    tx: i64,
    quantite: f64,
    maintenant: i64,
) -> Result<(), Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    // D829 : la Capitale sabotée à 0 % ferme ses chantiers.
    if etat.structures_hs.contains(crate::superviseurs::CAPITALE) {
        return Err(Refus::StructureHorsService);
    }
    // D936 : `radar@port_selene` : le chantier par région `radar`, dans la région de Port-Sélène.
    let (id, region) = crate::regions::decouper(chantier);
    let fiche = d
        .chantiers
        .chantiers
        .iter()
        .find(|c| c.id == id)
        .ok_or(Refus::DemandeInvalide)?;
    let region_connue = region.is_some_and(|r| fiche.regions(d).iter().any(|x| x == r));
    if fiche.par_region != region_connue || (!fiche.par_region && region.is_some()) {
        return Err(Refus::DemandeInvalide);
    }
    if tx < 0 || !quantite.is_finite() || quantite < 0.0 || quantite.fract() != 0.0 {
        return Err(Refus::QuantiteInvalide);
    }
    let avancement = etat.chantiers.get(chantier).copied().unwrap_or_default();
    if avancement.travaux_fin.is_some() {
        return Err(Refus::TravauxEnCours);
    }
    let besoin = fiche.besoin(avancement.niveau).ok_or(Refus::NiveauMax)?;
    let tx = tx.min(besoin.tx - avancement.tx).max(0);
    let quantite = quantite.min(besoin.quantite - avancement.quantite).max(0.0);
    if tx == 0 && quantite == 0.0 {
        return Err(Refus::QuantiteInvalide);
    }
    if etat.tx < tx {
        return Err(Refus::TxInsuffisants);
    }
    if etat.stock(&fiche.objet) + 1e-9 < quantite {
        return Err(Refus::MateriauxInsuffisants);
    }
    etat.tx -= tx;
    etat.ajouter(&fiche.objet, -quantite);
    let a = etat.chantiers.entry(chantier.to_string()).or_default();
    a.tx += tx;
    a.quantite += quantite;
    if a.tx >= besoin.tx && a.quantite >= besoin.quantite - 1e-9 {
        // Un projet financé agit tout de suite, à la suite de ce qui reste de la fois d'avant.
        let actif_jusqu_a = match fiche.projet_s {
            Some(s) => Some(a.actif_jusqu_a.unwrap_or(0).max(maintenant) + s),
            None => a.actif_jusqu_a,
        };
        // D1427 : un projet de région passe d'abord par ses travaux ; son niveau compte à leur fin.
        let travaux = fiche.par_region && d.chantiers.travaux_s > 0;
        *a = Avancement {
            niveau: a.niveau + u32::from(!travaux),
            tx: 0,
            quantite: 0.0,
            actif_jusqu_a,
            travaux_fin: travaux.then_some(maintenant + d.chantiers.travaux_s),
        };
    }
    etat.dons_chantiers.push(Don {
        chantier: chantier.to_string(),
        niveau: avancement.niveau,
        tx,
        quantite,
        points: points(d, &fiche.objet, tx, quantite),
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    #[test]
    fn un_don_fait_avancer_le_chantier_jusqu_au_niveau_suivant() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = TUTO_LIBRE;
        let fiche = d
            .chantiers
            .chantiers
            .iter()
            .find(|c| c.id == "radar")
            .unwrap();
        let besoin = fiche.niveaux[0].clone();
        etat.tx = besoin.tx + 500;
        etat.ajouter(&fiche.objet, besoin.quantite + 10.0);
        let avant = detection_pct(d, &etat);
        assert_eq!(avant, d.flottes.saut.detection_pct);
        // D936 : le Radar se monte région par région ; sans région (ou une région inconnue), refusé.
        assert!(fiche.par_region);
        let region = crate::regions::de_point(d, etat.position(d));
        let ailleurs = crate::regions::regions(d)
            .into_iter()
            .find(|r| r != &region)
            .unwrap();
        for faux in ["radar", "radar@nulle_part"] {
            assert_eq!(
                contribuer(d, &mut etat, faux, 10, 0.0, 0),
                Err(Refus::DemandeInvalide)
            );
        }
        let cle = crate::regions::cle(&fiche.id, &region);
        // On ne donne pas plus que ce qui manque.
        contribuer(d, &mut etat, &cle, besoin.tx + 400, 0.0, 0).unwrap();
        assert_eq!(etat.tx, 500);
        assert_eq!(etat.chantiers[&cle].tx, besoin.tx);
        assert_eq!(
            contribuer(d, &mut etat, &cle, 100, 0.0, 0),
            Err(Refus::QuantiteInvalide)
        );
        contribuer(d, &mut etat, &cle, 0, besoin.quantite, 0).unwrap();
        // D1427 : financé, il passe par 24 h de travaux : son niveau attend, et on ne le finance plus.
        assert_eq!(niveau(&etat, &cle), 0);
        assert_eq!(
            etat.chantiers[&cle].travaux_fin,
            Some(d.chantiers.travaux_s)
        );
        assert_eq!(
            contribuer(d, &mut etat, &cle, 100, 0.0, 0),
            Err(Refus::TravauxEnCours)
        );
        // Un projet dans une autre région ne change rien à la détection de la base.
        etat.chantiers.remove(&cle);
        etat.chantiers.insert(
            crate::regions::cle(&fiche.id, &ailleurs),
            Avancement {
                niveau: 3,
                ..Avancement::default()
            },
        );
        assert_eq!(detection_pct(d, &etat), avant);
        etat.chantiers.insert(
            cle.clone(),
            Avancement {
                niveau: 1,
                ..Avancement::default()
            },
        );
        assert_eq!(etat.dons_chantiers.len(), 2);
        assert!(etat.dons_chantiers[0].points > 0);
        assert_eq!(
            contribuer(d, &mut etat, &cle, 0, 1.5, 0),
            Err(Refus::QuantiteInvalide)
        );
        assert_eq!(
            contribuer(d, &mut etat, "inconnu", 10, 0.0, 0),
            Err(Refus::DemandeInvalide)
        );
    }

    /// D828 : le projet qui repousse les vers agit un temps chaque fois qu'il est financé, puis revient.
    #[test]
    fn le_projet_des_vers_revient_a_chaque_financement() {
        let d = donnees();
        let fiche = d
            .chantiers
            .chantiers
            .iter()
            .find(|c| c.id == REPOUSSER_VERS)
            .unwrap();
        let duree = fiche.projet_s.unwrap();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = TUTO_LIBRE;
        etat.tx = 10_000_000;
        etat.ajouter(&fiche.objet, 100_000.0);
        assert_eq!(actif_jusqu_a(&etat, REPOUSSER_VERS, 1000), None);
        let besoin = fiche.besoin(0).unwrap().clone();
        contribuer(
            d,
            &mut etat,
            REPOUSSER_VERS,
            besoin.tx,
            besoin.quantite,
            1000,
        )
        .unwrap();
        assert_eq!(
            actif_jusqu_a(&etat, REPOUSSER_VERS, 1000),
            Some(1000 + duree)
        );
        assert_eq!(actif_jusqu_a(&etat, REPOUSSER_VERS, 1000 + duree), None);
        // Financé encore avant la fin : il agit à la suite.
        let n = fiche.niveaux.len() as u32;
        for k in 1..=n {
            let b = fiche.besoin(k).unwrap().clone();
            contribuer(d, &mut etat, REPOUSSER_VERS, b.tx, b.quantite, 2000).unwrap();
        }
        assert_eq!(
            vers_repousses(&etat),
            Some(1000 + duree * (i64::from(n) + 1))
        );
    }
}
