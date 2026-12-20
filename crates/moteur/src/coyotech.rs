//! CoyoTech (BIBLE §9.2 et §11.1, D648) : des drones d'espionnage et d'exploration, achetés à son
//! enseigne puis lancés depuis elle, un par envoi.
//! - Le drone d'**espionnage** survole la base d'un autre colon de la planète et rapporte une estimation
//!   de ses défenses (tourelles, gardes, bouclier, flottes, puissance à ±15 %). Il peut être repéré :
//!   20 % de chances, plus 10 % par niveau de la Tour de drones de la cible (90 % au plus) ; la cible
//!   apprend alors d'où il venait.
//! - Le drone d'**exploration** n'a pas de rôle pour l'instant (D279 : plus de gisements à trouver sur
//!   la carte) ; CoyoTech ne le vend plus.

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
    /// D841 : les tourelles posées (leurs objets).
    pub tourelles: Vec<String>,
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
    let tourelles: f64 = cible
        .tourelles
        .iter()
        .filter_map(|id| d.flottes.apport(id))
        .map(|a| a.puissance)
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
    // D1328 : la Tour de drones n'est plus ; c'est le Périmètre qui repère le drone. PROVISOIRE (Q-K324).
    let chance = (20 + 10 * cible.niveau(IdBatiment::Perimetre)).min(90);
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
        cible.tourelles = vec![
            crate::armes::VIEUX_STOCK.into(),
            "tourelle_percante_3".into(),
        ];
        let rapport = espionner(d, &mut moi, &cible, "Avant-poste de Varek", 10).unwrap();
        assert_eq!(rapport.tourelles, cible.tourelles);
        let vraie = puissance_defense(d, &cible, 10);
        assert!((rapport.puissance - vraie).abs() <= vraie * 0.15 + 10.0);
        assert_eq!(moi.stock(DRONE_ESPION), 0.0);
        assert_eq!(moi.espionnages.len(), 1);
    }
}
