//! Les saisons des planètes (D632) : elles changent chaque semaine, le lundi à 0 h (temps
//! universel), dans l'ordre printemps, été, automne, hiver. Chaque saison a sa carte : l'eau monte
//! ou gèle, des marais et des fourrés s'ouvrent ou se ferment (conversation Cartes, D174, D190).
//! Un changement de saison tombe toujours avec un changement de marée (le lundi à 0 h, une marée A
//! commence) : les trajets en cours se recalculent alors sur la nouvelle carte (D299, `flottes::suivre_la_maree`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Saison {
    Printemps,
    Ete,
    Automne,
    Hiver,
}

/// Une semaine, en secondes.
pub const SEMAINE_S: i64 = 604_800;
/// Le lundi 23 novembre 2026 à 0 h (temps universel) : un printemps commence. PROVISOIRE (Q-K47).
pub(crate) const PRINTEMPS_0: i64 = 1_795_392_000;
const ORDRE: [Saison; 4] = [
    Saison::Printemps,
    Saison::Ete,
    Saison::Automne,
    Saison::Hiver,
];

impl Saison {
    pub const TOUTES: [Saison; 4] = ORDRE;

    /// Son rang : 0 au printemps, 3 en hiver.
    pub fn rang(self) -> usize {
        ORDRE.iter().position(|&s| s == self).unwrap_or(0)
    }

    /// Celle qui vient après.
    pub fn suivante(self) -> Saison {
        ORDRE[(self.rang() + 1) % ORDRE.len()]
    }
}

/// La saison à l'instant `t` (secondes).
pub fn saison(t: i64) -> Saison {
    let semaine = (t - PRINTEMPS_0).div_euclid(SEMAINE_S);
    ORDRE[semaine.rem_euclid(ORDRE.len() as i64) as usize]
}

/// L'instant où commence la saison suivante.
/// Le numéro de la semaine de `t` : 1 pour celle du premier printemps (D649, sessions du Parlement).
pub fn numero_semaine(t: i64) -> i64 {
    (t - PRINTEMPS_0).div_euclid(SEMAINE_S) + 1
}

pub fn fin_saison(t: i64) -> i64 {
    PRINTEMPS_0 + ((t - PRINTEMPS_0).div_euclid(SEMAINE_S) + 1) * SEMAINE_S
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_saison_change_chaque_lundi() {
        // Le lundi 30 novembre 2026 : l'été ; le 7 décembre : l'automne ; puis l'hiver, le printemps.
        let lundi = PRINTEMPS_0 + SEMAINE_S;
        assert_eq!(saison(lundi), Saison::Ete);
        assert_eq!(saison(lundi + SEMAINE_S - 1), Saison::Ete);
        assert_eq!(saison(lundi + SEMAINE_S), Saison::Automne);
        assert_eq!(saison(lundi + 2 * SEMAINE_S), Saison::Hiver);
        assert_eq!(saison(lundi + 3 * SEMAINE_S), Saison::Printemps);
        assert_eq!(saison(PRINTEMPS_0 - 1), Saison::Hiver);
        assert_eq!(fin_saison(lundi + 10), lundi + SEMAINE_S);
        assert_eq!(Saison::Hiver.suivante(), Saison::Printemps);
    }
}
