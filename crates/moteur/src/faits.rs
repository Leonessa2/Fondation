//! Les faits d'armes du dossier militaire (D1436) : ce que le colon a mené et gagné depuis le début. Les combats gardés
//! pour le replay ne sont que les cinq derniers : ces comptes, eux, ne s'effacent pas.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::combat::{Camp, Combat};
use crate::etat::EtatBase;
use crate::journal::Evenement;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(default)]
pub struct FaitsArmes {
    /// Les raids menés contre une autre colonie.
    pub raids: u32,
    /// Les combats gagnés, de toute sorte.
    pub victoires: u32,
    /// Les pillards dont il a coupé la route.
    pub interceptions: u32,
    /// Les vagues de l'Essaim repoussées à la base (pas la démonstration de la prise en main).
    pub vagues: u32,
}

/// Vrai si `camp`, le camp du joueur, a gagné ce combat.
pub(crate) fn gagne(combat: &Combat, camp: Camp) -> bool {
    if let Some(d) = &combat.defense {
        return d.repoussee;
    }
    if camp == Camp::Defenseur {
        return combat.flotte_detruite;
    }
    if combat.flotte_detruite {
        return false;
    }
    if let Some(r) = &combat.raid {
        return r.tombee || r.pille.values().any(|&kg| kg > 1e-6);
    }
    if let Some(i) = &combat.interception {
        return i.pillard_detruit;
    }
    if let Some(t) = &combat.train {
        return t.pille;
    }
    if let Some(h) = &combat.horde {
        return h.aneantie;
    }
    combat.ruche_detruite
}

/// D1749 : vrai si `camp`, le camp du joueur, a perdu ce combat (ni l'un ni l'autre : personne n'est tombé).
pub(crate) fn perdu(combat: &Combat, camp: Camp) -> bool {
    if let Some(d) = &combat.defense {
        return !d.repoussee;
    }
    if camp == Camp::Assaillant {
        return combat.flotte_detruite;
    }
    let raid = combat.raid.as_ref();
    raid.is_some_and(|r| r.tombee || r.pille.values().any(|&kg| kg > 1e-6))
        || combat
            .interception
            .as_ref()
            .is_some_and(|i| i.pillard_detruit)
        || combat.train.as_ref().is_some_and(|t| t.pille)
}

/// Compte un combat qui vient de finir.
pub fn compter(etat: &mut EtatBase, combat: &Combat, camp: Camp) {
    if combat.defense.as_ref().is_some_and(|d| d.tutoriel) {
        return;
    }
    let mut f = etat.faits_armes.unwrap_or_default();
    let gagne = gagne(combat, camp);
    f.victoires += u32::from(gagne);
    f.vagues += u32::from(gagne && combat.defense.is_some());
    if camp == Camp::Assaillant {
        f.raids += u32::from(combat.raid.is_some());
        f.interceptions += u32::from(combat.interception.is_some());
    }
    etat.faits_armes = Some(f);
}

/// Une base d'avant ces comptes : on reprend ce que son journal raconte encore, une seule fois.
pub fn reprendre(etat: &mut EtatBase) {
    if etat.faits_armes.is_some() {
        return;
    }
    let mut f = FaitsArmes::default();
    for m in &etat.journal {
        match &m.quoi {
            Evenement::RaidMene {
                flotte_detruite,
                pille_kg,
                ..
            } => {
                f.raids += 1;
                f.victoires += u32::from(!flotte_detruite && *pille_kg > 1e-6);
            }
            Evenement::InterceptionMenee {
                pillard_detruit,
                flotte_detruite,
                ..
            } => {
                f.interceptions += 1;
                f.victoires += u32::from(*pillard_detruit && !flotte_detruite);
            }
            Evenement::Vague {
                repoussee: true, ..
            } => {
                f.vagues += 1;
                f.victoires += 1;
            }
            Evenement::Combat {
                ruche_detruite: true,
                flotte_detruite: false,
                ..
            }
            | Evenement::RencontreHorde {
                reste: 0,
                flotte_detruite: false,
                ..
            } => f.victoires += 1,
            _ => {}
        }
    }
    // La démonstration de la prise en main est aussi au journal.
    let demonstration = etat.combats.iter().any(|c| {
        c.defense
            .as_ref()
            .is_some_and(|d| d.tutoriel && d.repoussee)
    });
    if demonstration && f.vagues > 0 {
        f.vagues -= 1;
        f.victoires -= 1;
    }
    etat.faits_armes = Some(f);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal::noter;

    #[test]
    fn une_ancienne_base_reprend_son_journal_une_seule_fois() {
        let mut etat = EtatBase::neuve(0);
        etat.faits_armes = None;
        for repoussee in [true, false] {
            noter(
                &mut etat,
                10,
                Evenement::Vague {
                    repoussee,
                    degats_pct: 0.0,
                    corrompus: Vec::new(),
                    biomasse_kg: 0.0,
                },
            );
        }
        etat.mettre_a_jour();
        let attendu = FaitsArmes {
            vagues: 1,
            victoires: 1,
            ..Default::default()
        };
        assert_eq!(etat.faits_armes, Some(attendu));
        etat.mettre_a_jour();
        assert_eq!(etat.faits_armes, Some(attendu));
    }
}
