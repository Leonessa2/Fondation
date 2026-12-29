//! D2052 : les vacances. Un colon qui s'absente le dit : sa colonie n'est ni abandonnée (D1180) ni attaquée par un autre joueur
//! jusqu'à son retour, au plus tard à la date choisie. L'Essaim, lui, ne prend pas de vacances. En échange, rien ne se commande
//! avant de rentrer, et on ne repart pas tout de suite après.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::Donnees;
use crate::etat::{EtatBase, TUTO_LIBRE};

const JOUR: i64 = 86_400;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesVacances {
    /// La durée, en jours.
    #[ts(type = "number")]
    pub jours_min: i64,
    #[ts(type = "number")]
    pub jours_max: i64,
    /// Entre un retour et le départ suivant.
    #[ts(type = "number")]
    pub entre_deux_s: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Vacances {
    #[ts(type = "number")]
    pub debut: i64,
    /// Le retour prévu, ou l'heure où le colon est rentré.
    #[ts(type = "number")]
    pub fin: i64,
}

/// Le retour prévu, tant que le colon est parti.
pub fn en_cours(etat: &EtatBase, instant: i64) -> Option<i64> {
    etat.vacances.map(|v| v.fin).filter(|&fin| instant < fin)
}

pub fn partir(d: &Donnees, etat: &mut EtatBase, jours: i64, instant: i64) -> Result<(), Refus> {
    let r = &d.metropole.peuplement.vacances;
    if etat.tutoriel < TUTO_LIBRE || !(r.jours_min..=r.jours_max).contains(&jours) {
        return Err(Refus::DemandeInvalide);
    }
    if etat
        .vacances
        .is_some_and(|v| instant < v.fin + r.entre_deux_s)
    {
        return Err(Refus::VacancesTropTot);
    }
    let dehors = |f: &crate::flottes::Flotte| {
        f.tir.is_some()
            || !f.vaisseaux.is_empty() && !f.est_a(d, etat.position(d))
            || f.trajet.is_some()
            || f.saut.is_some()
    };
    if etat.flottes.iter().any(dehors) {
        return Err(Refus::FlottesDehors);
    }
    etat.vacances = Some(Vacances {
        debut: instant,
        fin: instant + jours * JOUR,
    });
    Ok(())
}

/// Le colon est rentré plus tôt.
pub fn rentrer(etat: &mut EtatBase, instant: i64) {
    if let Some(v) = etat.vacances.as_mut() {
        v.fin = v.fin.min(instant);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{jouer, Action};
    use crate::donnees::donnees;
    use crate::flottes::{Flotte, Vaisseau};

    #[test]
    fn partir_puis_rentrer() {
        let d = donnees();
        let r = &d.metropole.peuplement.vacances;
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = TUTO_LIBRE;
        etat.vu_le = 1_000;
        for jours in [0, r.jours_min - 1, r.jours_max + 1] {
            assert_eq!(
                jouer(&mut etat, &Action::PartirEnVacances { jours }, 1_000),
                Err(Refus::DemandeInvalide)
            );
        }
        // Une flotte loin de la base : pas de départ.
        let mut flotte = Flotte::vide([1.0, 1.0]);
        flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        etat.flottes.push(flotte);
        let partir = Action::PartirEnVacances { jours: r.jours_max };
        assert_eq!(jouer(&mut etat, &partir, 1_000), Err(Refus::FlottesDehors));
        etat.flottes.clear();
        jouer(&mut etat, &partir, 1_000).unwrap();
        let fin = 1_000 + r.jours_max * JOUR;
        assert_eq!(en_cours(&etat, 2_000), Some(fin));

        // Ni commande, ni abandon jusqu'au retour.
        assert_eq!(
            jouer(&mut etat, &Action::ViderForeuse, 2_000),
            Err(Refus::EnVacances)
        );
        assert!(!crate::abandon::abandonnee(d, &etat, fin - 1));
        assert!(!crate::abandon::delaissee(d, &etat, fin - 1));
        assert!(crate::abandon::abandonnee(d, &etat, fin));

        jouer(&mut etat, &Action::RentrerDeVacances, 5_000).unwrap();
        assert_eq!(en_cours(&etat, 5_000), None);
        assert_eq!(
            jouer(&mut etat, &partir, 6_000),
            Err(Refus::VacancesTropTot)
        );
        jouer(&mut etat, &partir, 5_000 + r.entre_deux_s).unwrap();
    }
}
