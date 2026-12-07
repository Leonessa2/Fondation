//! Les marées de Teide (D633) : la mer monte et descend sur un cycle de 12 h 25, dont 6 h 12 de
//! marée haute. La carte de marée haute ouvre des routes (des gués, des bancs découverts ailleurs)
//! et en ferme d'autres. L'Essaim ne traverse pas l'eau : une vague qui arriverait à marée haute
//! attend la marée basse. Le cycle ne tombe pas à la même heure d'un jour à l'autre.
//! PROVISOIRE (Q-K49) : la durée du cycle et de la marée haute.

use crate::saisons::{saison, Saison};

/// Un cycle complet, en secondes (12 h 25).
pub const CYCLE_S: i64 = 44_700;
/// Combien de temps la mer reste haute, au début de chaque cycle (6 h 12 min 30 s).
pub const HAUTE_S: i64 = 22_350;
/// Le lundi 23 novembre 2026 à 0 h (temps universel) : une marée haute commence.
const ORIGINE: i64 = 1_795_392_000;

/// Vrai si la mer est haute à l'instant `t`.
pub fn haute(t: i64) -> bool {
    (t - ORIGINE).rem_euclid(CYCLE_S) < HAUTE_S
}

/// L'instant où la mer change : la fin de la marée haute ou de la marée basse en cours.
pub fn fin_maree(t: i64) -> i64 {
    let dans = (t - ORIGINE).rem_euclid(CYCLE_S);
    t - dans + if dans < HAUTE_S { HAUTE_S } else { CYCLE_S }
}

/// La carte où l'on roule : celle de la saison (D632), à marée haute ou basse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Terrain {
    /// La planète (D684) : son rang parmi `PLANETES_OUVERTES`, 0 pour Teide.
    pub planete: u8,
    pub saison: Saison,
    pub maree: bool,
}

impl Terrain {
    /// La carte de l'instant `t`.
    pub fn a(planete: u8, t: i64) -> Terrain {
        Terrain {
            planete,
            saison: saison(t),
            maree: haute(t),
        }
    }

    /// La carte d'une saison, à marée basse.
    pub fn basse(planete: u8, saison: Saison) -> Terrain {
        Terrain {
            planete,
            saison,
            maree: false,
        }
    }

    /// Son rang parmi les huit cartes : la saison, puis la marée.
    pub fn rang(self) -> usize {
        usize::from(self.planete) * 8 + self.saison.rang() * 2 + usize::from(self.maree)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_mer_monte_et_descend() {
        assert!(haute(ORIGINE));
        assert!(haute(ORIGINE + HAUTE_S - 1));
        assert!(!haute(ORIGINE + HAUTE_S));
        assert!(haute(ORIGINE + CYCLE_S));
        assert_eq!(fin_maree(ORIGINE + 10), ORIGINE + HAUTE_S);
        assert_eq!(fin_maree(ORIGINE + HAUTE_S), ORIGINE + CYCLE_S);
        // Un jour plus tard, la marée haute ne commence pas à la même heure.
        assert_ne!(haute(ORIGINE + 86_400 + HAUTE_S), haute(ORIGINE + HAUTE_S));
    }
}
