//! CoyoTech (BIBLE §9.2 et §11.1, D648) : des drones d'espionnage et d'exploration, achetés à son
//! enseigne puis lancés depuis elle, un par envoi.
//! - Le drone d'**espionnage** survole la base d'un autre colon de la planète et rapporte une estimation
//!   de ses défenses (tourelles, gardes, bouclier, flottes, puissance à ±15 %). Il peut être repéré :
//!   20 % de chances, plus 10 % par niveau de la Tour de drones de la cible (90 % au plus) ; la cible
//!   apprend alors d'où il venait.
//! - Le drone d'**exploration** trouve le gisement inconnu le plus proche de la base, comme si une
//!   flotte l'avait prospecté.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::{self, Refus};
use crate::donnees::Donnees;
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::types::IdBatiment;

pub const DRONE_ESPION: &str = "drone_espion";
pub const DRONE_EXPLO: &str = "drone_explo";

/// Ce que le drone d'espionnage a vu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RapportEspion {
    pub cible: String,
    #[ts(type = "number")]
    pub instant: i64,
    /// La génération de chaque tourelle posée au Périmètre.
    pub tourelles: Vec<u8>,
    pub gardes: u32,
    pub bouclier: bool,
    pub flottes: u32,
    /// La puissance de la défense, estimée à ±15 % près.
    pub puissance: f64,
    /// Vrai si la cible a repéré le drone.
    pub repere: bool,
}

/// La puissance réelle de la défense de cette base à cet instant (tourelles et gardes).
fn puissance_defense(d: &Donnees, cible: &EtatBase, instant: i64) -> f64 {
    let base_tourelle = d.flottes.apport("tourelle_0").map_or(0.0, |a| a.puissance);
    let tourelles: f64 = cible
        .tourelles
        .iter()
        .map(|&g| {
            d.flottes
                .apport(&format!("tourelle_{g}"))
                .map_or(base_tourelle * (1.0 + f64::from(g)), |a| a.puissance)
        })
        .sum();
    let gardes = f64::from(crate::securite::en_poste(cible, instant)) * d.securite.garde.puissance;
    tourelles + gardes
}

/// Envoie un drone d'espionnage sur `cible` (la base `nom_cible`) : il quitte l'Entrepôt, son rapport
/// est gardé (les 10 derniers) et le Canal Radio le note. Rend le rapport.
pub fn espionner(
    d: &Donnees,
    moi: &mut EtatBase,
    cible: &EtatBase,
    nom_cible: &str,
    instant: i64,
) -> Result<RapportEspion, Refus> {
    if moi.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    actions::prendre(moi, DRONE_ESPION, 1.0)?;
    let ecart = 0.85 + crate::flottes::tirage(instant, nom_cible, 1) / 100.0 * 0.3;
    let puissance = (puissance_defense(d, cible, instant) * ecart / 10.0).round() * 10.0;
    let chance = (20 + 10 * cible.niveau(IdBatiment::TourDrones)).min(90);
    let repere = crate::flottes::tirage(instant, nom_cible, 2) < f64::from(chance);
    let rapport = RapportEspion {
        cible: nom_cible.to_string(),
        instant,
        tourelles: cible.tourelles.clone(),
        gardes: crate::securite::en_poste(cible, instant),
        bouclier: cible.bouclier,
        flottes: cible.flottes.len() as u32,
        puissance,
        repere,
    };
    moi.espionnages.push(rapport.clone());
    let trop = moi.espionnages.len().saturating_sub(10);
    moi.espionnages.drain(..trop);
    crate::journal::noter(
        moi,
        instant,
        crate::journal::Evenement::Espionnage {
            cible: nom_cible.to_string(),
        },
    );
    Ok(rapport)
}

/// La cible a repéré le drone : le Canal Radio lui dit d'où il venait.
pub fn reperer(cible: &mut EtatBase, de: &str, instant: i64) {
    crate::journal::noter(
        cible,
        instant,
        crate::journal::Evenement::DroneRepere { de: de.to_string() },
    );
}

/// Lance un drone d'exploration : il trouve le gisement inconnu le plus proche de la base.
pub fn explorer(d: &Donnees, etat: &mut EtatBase, instant: i64) -> Result<(), Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    let base = etat.position(d);
    let trouve = d
        .carte
        .gisements
        .iter()
        .filter(|g| !etat.foreuse.gisements.contains(&g.roche))
        .map(|g| (g, crate::trajets::distance(base, g.point)))
        .min_by(|a, b| a.1.total_cmp(&b.1));
    let (gisement, distance) = trouve.ok_or(Refus::RienAExplorer)?;
    actions::prendre(etat, DRONE_EXPLO, 1.0)?;
    let roche = gisement.roche.clone();
    etat.foreuse.gisements.push(roche.clone());
    crate::journal::noter(
        etat,
        instant,
        crate::journal::Evenement::Exploration {
            roche,
            distance_km: (distance * d.flottes.regles.km_par_u * 10.0).round() / 10.0,
        },
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    #[test]
    fn le_drone_d_espionnage_rapporte_les_defenses() {
        let d = donnees();
        let mut moi = EtatBase::neuve(0);
        let mut cible = EtatBase::neuve(0);
        assert_eq!(
            espionner(d, &mut moi, &cible, "Avant-poste de Varek", 10),
            Err(Refus::ObjetAbsent)
        );
        moi.ajouter(DRONE_ESPION, 1.0);
        cible.tourelles = vec![0, 3];
        let rapport = espionner(d, &mut moi, &cible, "Avant-poste de Varek", 10).unwrap();
        assert_eq!(rapport.tourelles, vec![0, 3]);
        let vraie = puissance_defense(d, &cible, 10);
        assert!((rapport.puissance - vraie).abs() <= vraie * 0.15 + 10.0);
        assert_eq!(moi.stock(DRONE_ESPION), 0.0);
        assert_eq!(moi.espionnages.len(), 1);
    }

    #[test]
    fn le_drone_d_exploration_trouve_le_gisement_le_plus_proche() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.ajouter(DRONE_EXPLO, 1.0);
        let connus = etat.foreuse.gisements.len();
        explorer(d, &mut etat, 10).unwrap();
        assert_eq!(etat.foreuse.gisements.len(), connus + 1);
        assert_eq!(explorer(d, &mut etat, 10), Err(Refus::ObjetAbsent));
    }
}
