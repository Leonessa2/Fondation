//! Le calendrier du jeu (D831 ; Jonathan, 08/12 : « chaque semaine on change de saison, donc 7 jours réels = 90 jours
//! de jeu » ; « il faut qu'on parle en mètres et km, des échelles réalistes »). Le temps du jeu va 90/7 ≈ 12,86 fois
//! plus vite que le temps réel : une journée de jeu dure 1 h 52 réelles, une saison (90 jours) une semaine réelle,
//! une année (360 jours) quatre semaines. Les durées des données restent en secondes réelles ; seuls l'affichage et
//! les vitesses (km/h de jeu) passent par ce facteur. Les distances : 1 u = 100 m (`km_par_u = 0.1`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::saisons::{Saison, PRINTEMPS_0, SEMAINE_S};

/// Secondes de jeu par seconde réelle : 90 jours de jeu pour 7 jours réels.
pub const JEU_PAR_REEL: f64 = 90.0 / 7.0;
/// Jours de jeu par saison.
pub const JOURS_PAR_SAISON: u32 = 90;

/// La date du jeu : saison, jour de la saison (1 à 90), heure et minute de jeu, année (1 pour la première).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DateJeu {
    #[ts(type = "number")]
    pub annee: i64,
    pub saison: Saison,
    pub jour: u32,
    pub heure: u32,
    pub minute: u32,
}

/// La date du jeu à l'instant réel `t` (secondes).
pub fn date(t: i64) -> DateJeu {
    let depuis = t - PRINTEMPS_0;
    let semaine = depuis.div_euclid(SEMAINE_S);
    let dans = depuis.rem_euclid(SEMAINE_S) as f64 * JEU_PAR_REEL;
    let jour = ((dans / 86_400.0).floor() as u32).min(JOURS_PAR_SAISON - 1);
    let reste = (dans - f64::from(jour) * 86_400.0).max(0.0);
    DateJeu {
        annee: semaine.div_euclid(4) + 1,
        saison: crate::saisons::saison(t),
        jour: jour + 1,
        heure: ((reste / 3600.0).floor() as u32).min(23),
        minute: (((reste % 3600.0) / 60.0).floor() as u32).min(59),
    }
}

/// Une durée réelle (secondes), en secondes de jeu.
pub fn en_jeu(secondes_reelles: f64) -> f64 {
    secondes_reelles * JEU_PAR_REEL
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D831 : une saison = 90 jours de jeu = 7 jours réels ; un jour de jeu = 1 h 52 réelles.
    #[test]
    fn sept_jours_reels_font_une_saison_de_90_jours() {
        let debut = date(PRINTEMPS_0);
        assert_eq!(
            (debut.annee, debut.saison, debut.jour, debut.heure),
            (1, Saison::Printemps, 1, 0)
        );
        let un_jour = date(PRINTEMPS_0 + 6720);
        assert_eq!((un_jour.jour, un_jour.heure), (2, 0));
        let fin = date(PRINTEMPS_0 + SEMAINE_S - 1);
        assert_eq!(
            (fin.saison, fin.jour, fin.heure),
            (Saison::Printemps, 90, 23)
        );
        let ete = date(PRINTEMPS_0 + SEMAINE_S);
        assert_eq!((ete.saison, ete.jour), (Saison::Ete, 1));
        assert_eq!(date(PRINTEMPS_0 + 4 * SEMAINE_S).annee, 2);
        assert!((en_jeu(7.0 * 86_400.0) - 90.0 * 86_400.0).abs() < 1e-6);
    }
}
