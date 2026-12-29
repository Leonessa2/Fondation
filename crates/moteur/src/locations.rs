//! Les locations de la Métropole (D986), fermées par D2022 (Preda, 28/12 : « tu peux retirer la location partout, en la
//! remplaçant par de vrais achats du matériel ») : les ROBX s'achètent à la Coop Minière, les tourelles chez Defense Steel. Ce
//! module ne fait plus que mener à leur fin celles qui couraient : des ROBX sur la Foreuse, des tourelles au Périmètre, une
//! équipe d'Agency au Chantier.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::etat::EtatBase;

/// Ce que l'équipe d'Agency fait gagner au Chantier.
const EQUIPE_PCT: f64 = 50.0;

/// Ce qui est loué.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "genre", rename_all = "snake_case")]
pub enum Loue {
    Robot {
        generation: u8,
    },
    Tourelle {
        objet: String,
    },
    /// L'équipe d'Agency au Chantier.
    Equipe,
}

/// Une location en cours.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Location {
    pub loue: Loue,
    pub nombre: u32,
    #[ts(type = "number")]
    pub fin: i64,
}

/// Les ROBX loués de cette génération, encore en location.
pub fn robots_loues(etat: &EtatBase, generation: u8) -> u32 {
    etat.locations
        .iter()
        .filter(|l| l.loue == Loue::Robot { generation })
        .map(|l| l.nombre)
        .sum()
}

/// Les tourelles louées qui tiennent le Périmètre à cet instant.
pub fn tourelles(etat: &EtatBase, instant: i64) -> Vec<String> {
    let mut v = Vec::new();
    for l in etat.locations.iter().filter(|l| l.fin > instant) {
        if let Loue::Tourelle { objet } = &l.loue {
            v.extend(std::iter::repeat_n(objet.clone(), l.nombre as usize));
        }
    }
    v
}

/// Le gain de l'équipe d'Agency au Chantier à cet instant (1 sans équipe).
pub fn facteur_chantier(etat: &EtatBase, instant: i64) -> f64 {
    let la = etat
        .locations
        .iter()
        .any(|l| l.loue == Loue::Equipe && l.fin > instant);
    if la {
        1.0 + EQUIPE_PCT / 100.0
    } else {
        1.0
    }
}

/// La prochaine fin de location (le temps s'y arrête : la Foreuse ou le Chantier changent de cadence).
pub fn prochaine_fin(etat: &EtatBase) -> Option<i64> {
    etat.locations.iter().map(|l| l.fin).min()
}

/// Les locations finies à cet instant : les ROBX loués quittent la Foreuse, au milieu de leur travail.
pub fn expirer(etat: &mut EtatBase, instant: i64) {
    let (finies, restent): (Vec<Location>, Vec<Location>) = std::mem::take(&mut etat.locations)
        .into_iter()
        .partition(|l| l.fin <= instant);
    etat.locations = restent;
    for l in finies {
        if let Loue::Robot { generation } = l.loue {
            for _ in 0..l.nombre {
                if let Some(i) = etat.foreuse.robots.iter().rposition(|&g| g == generation) {
                    etat.foreuse.robots.remove(i);
                }
            }
        }
        crate::journal::noter(
            etat,
            l.fin,
            crate::journal::Evenement::LocationFinie {
                loue: l.loue,
                nombre: l.nombre,
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{jouer_avec, Action, Refus};
    use crate::donnees::donnees;
    use crate::etat::TUTO_LIBRE;

    const T: i64 = 1_797_206_400;

    /// D2022 : une location d'avant court jusqu'à sa fin, puis s'en va.
    #[test]
    fn une_location_en_cours_va_a_sa_fin() {
        let d = donnees();
        let mut etat = EtatBase::neuve(T);
        etat.tutoriel = TUTO_LIBRE;
        etat.foreuse.robots = vec![1];
        let fin = T + 7200;
        let tourelle = "tourelle_normale_1".to_string();
        for (loue, nombre) in [
            (Loue::Robot { generation: 1 }, 1),
            (Loue::Tourelle { objet: tourelle }, 2),
            (Loue::Equipe, 1),
        ] {
            etat.locations.push(Location { loue, nombre, fin });
        }
        let retirer = Action::RetirerRobot { position: 0 };
        assert_eq!(
            jouer_avec(d, &mut etat, &retirer, T + 10),
            Err(Refus::RobotLoue)
        );
        assert_eq!(tourelles(&etat, T + 10).len(), 2);
        assert_eq!(facteur_chantier(&etat, T + 10), 1.5);
        crate::temps::avancer_avec(d, &mut etat, fin + 60);
        assert!(etat.foreuse.robots.is_empty());
        assert!(etat.locations.is_empty());
        assert!(tourelles(&etat, fin + 60).is_empty());
    }
}
