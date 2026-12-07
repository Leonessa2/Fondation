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
}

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
    /// L'effet du chantier à ce niveau.
    pub fn effet(&self, niveau: u32) -> f64 {
        self.effet_base + self.effet_par_niveau * f64::from(niveau)
    }
}

/// Le niveau d'un chantier sur la planète du joueur.
pub fn niveau(etat: &EtatBase, id: &str) -> u32 {
    etat.chantiers.get(id).map_or(0, |a| a.niveau)
}

/// La chance (%) que les Superviseurs repèrent l'exotique d'ailleurs au retour d'une flotte (D601),
/// avec les radars de la planète.
pub fn detection_pct(d: &Donnees, etat: &EtatBase) -> f64 {
    d.chantiers
        .chantiers
        .iter()
        .find(|c| c.id == "radar")
        .map_or(d.flottes.saut.detection_pct, |c| {
            c.effet(niveau(etat, "radar"))
        })
}

/// La fin de la coupure de la fréquence de la planète à l'instant `t` (D812) : pendant un Blackout (D811),
/// tant que le Relais NNN blindé n'est pas bâti.
pub fn radio_coupee(d: &Donnees, niveau_relais: u32, t: i64) -> Option<i64> {
    let maintenue = d
        .chantiers
        .chantiers
        .iter()
        .find(|c| c.id == "relais")
        .is_some_and(|c| c.effet(niveau_relais) >= 1.0);
    if maintenue {
        return None;
    }
    crate::reseaux::blackout(d, t).map(|(_, fin)| fin)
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
) -> Result<(), Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    let fiche = d
        .chantiers
        .chantiers
        .iter()
        .find(|c| c.id == chantier)
        .ok_or(Refus::DemandeInvalide)?;
    if tx < 0 || !quantite.is_finite() || quantite < 0.0 || quantite.fract() != 0.0 {
        return Err(Refus::QuantiteInvalide);
    }
    let avancement = etat.chantiers.get(chantier).copied().unwrap_or_default();
    let besoin = fiche
        .niveaux
        .get(avancement.niveau as usize)
        .ok_or(Refus::NiveauMax)?;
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
        *a = Avancement {
            niveau: a.niveau + 1,
            tx: 0,
            quantite: 0.0,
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
        // On ne donne pas plus que ce qui manque.
        contribuer(d, &mut etat, &fiche.id, besoin.tx + 400, 0.0).unwrap();
        assert_eq!(etat.tx, 500);
        assert_eq!(etat.chantiers[&fiche.id].tx, besoin.tx);
        assert_eq!(
            contribuer(d, &mut etat, &fiche.id, 100, 0.0),
            Err(Refus::QuantiteInvalide)
        );
        contribuer(d, &mut etat, &fiche.id, 0, besoin.quantite).unwrap();
        assert_eq!(niveau(&etat, &fiche.id), 1);
        assert!(detection_pct(d, &etat) > avant);
        assert_eq!(etat.dons_chantiers.len(), 2);
        assert!(etat.dons_chantiers[0].points > 0);
        assert_eq!(
            contribuer(d, &mut etat, &fiche.id, 0, 1.5),
            Err(Refus::QuantiteInvalide)
        );
        assert_eq!(
            contribuer(d, &mut etat, "inconnu", 10, 0.0),
            Err(Refus::DemandeInvalide)
        );
    }

    /// D812 : pendant un Blackout, la fréquence est coupée, sauf avec le Relais NNN blindé.
    #[test]
    fn le_relais_garde_la_radio_pendant_le_blackout() {
        let d = donnees();
        let (debut, fin) = (0..400 * 86_400)
            .step_by(3_600)
            .find_map(|t| crate::reseaux::blackout(d, t))
            .expect("un blackout en 400 jours");
        assert_eq!(radio_coupee(d, 0, debut), Some(fin));
        assert_eq!(radio_coupee(d, 0, fin), None);
        assert_eq!(radio_coupee(d, 1, debut), None);
        let relais = d
            .chantiers
            .chantiers
            .iter()
            .find(|c| c.id == "relais")
            .unwrap();
        assert_eq!(relais.niveaux.len(), 1);
    }
}
