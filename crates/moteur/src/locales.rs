//! D1856 (Preda, 24/12 : « il y a beaucoup d'entreprises dans la Métropole, et elles varient d'une Métropole à l'autre, ainsi que
//! sur chaque planète ») : les petites compagnies. Chaque Métropole en a une, cotée sur sa seule planète.
//!
//! Les grandes compagnies reviennent toujours vers leur prix : la patience y suffit. Une petite n'y revient pas. Elle suit son
//! élan, qui dure quelques jours, et finit rachetée (ses actionnaires touchent une prime) ou en faillite (ils perdent presque
//! tout) ; une autre ouvre alors dans la même ville. Elle ne verse rien, son marché est étroit, et une attaque près de sa
//! Métropole la fait baisser.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::{donnees_de, Donnees, PLANETES_OUVERTES};

/// Les règles des petites compagnies. PROVISOIRE (Q-K362) : tous les chiffres.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesLocales {
    /// Le prix d'une action le jour où la compagnie ouvre.
    pub prix: f64,
    /// Son hasard d'un jour, et son élan (écart habituel, en % par jour), qui perd sa moitié en tant d'heures.
    pub pas_pct: f64,
    pub elan_pct: f64,
    pub elan_demi_h: f64,
    /// Elle fait faillite quand elle a perdu tant de % ; elle est rachetée quand elle en a gagné tant.
    pub faillite_pct: f64,
    pub rachat_pct: f64,
    /// Passé ces seuils, la Bourse la dit fragile, ou convoitée.
    pub fragile_pct: f64,
    pub convoitee_pct: f64,
    /// Ce que la faillite rend de son dernier cours, et ce que le rachat y ajoute (%).
    pub liquidation_pct: f64,
    pub prime_pct: f64,
    /// La profondeur de son marché, à côté d'une grande : un ordre y pèse d'autant plus.
    pub profondeur: f64,
    /// Une attaque près de sa Métropole : la chance qu'elle en souffre, et de combien (%).
    pub fait_chance: f64,
    pub fait_min_pct: f64,
    pub fait_max_pct: f64,
    /// Les nouvelles écrites pour elles, par sens.
    pub sujets: usize,
}

/// Où en est la compagnie d'une Métropole.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Affaire {
    /// Combien d'autres l'ont précédée dans sa ville.
    pub numero: u32,
    /// Sa valeur (logarithme), et son élan par jour.
    pub x: f64,
    pub elan: f64,
}

/// Une compagnie qui n'est plus cotée : ce qu'elle a rendu à ses actionnaires.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Fin {
    #[ts(type = "number")]
    pub le: i64,
    pub faillite: bool,
    /// Ce que chaque action a payé, rapporté à son prix d'ouverture.
    pub cote: f64,
}

/// L'état d'une petite compagnie, tel que la Bourse le dit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Tension {
    Fragile,
    Convoitee,
}

/// Les compagnies finies que chaque base garde en mémoire (plusieurs mois) ; plus anciennes, elles rendent [`OUBLIEE`].
pub const FINIES_MAX: usize = 80;
pub const OUBLIEE: f64 = 0.5;

/// L'identifiant de la `numero`-ième compagnie d'une ville.
pub fn id(ville: &str, numero: u32) -> String {
    format!("{ville}.{numero}")
}

/// La ville d'une petite compagnie (None : c'en est une grande).
pub fn ville(compagnie: &str) -> Option<&str> {
    compagnie.split_once('.').map(|(v, _)| v)
}

/// Les villes des planètes ouvertes, avec leur planète.
pub fn villes(d: &Donnees) -> impl Iterator<Item = (&str, &str)> {
    let planetes = d.metropole.planetes.iter();
    planetes
        .filter(|p| PLANETES_OUVERTES.contains(&p.id.as_str()))
        .flat_map(|p| p.villes.iter().map(|v| (p.id.as_str(), v.as_str())))
}

/// Ce que la Bourse dit d'une compagnie à cette cote.
pub fn tension(r: &ReglesLocales, cote: f64) -> Option<Tension> {
    if cote <= 1.0 - r.fragile_pct / 100.0 {
        Some(Tension::Fragile)
    } else if cote >= 1.0 + r.convoitee_pct / 100.0 {
        Some(Tension::Convoitee)
    } else {
        None
    }
}

/// La Métropole touchée par un fait de la planète : elle-même, ou la plus proche de la structure attaquée.
pub fn ville_touchee(planete: &str, genre: &str, cible: &str) -> Option<String> {
    let ici = donnees_de(planete);
    let lieu = match genre {
        "sabotage" | "missiles" => {
            if let Some(v) = cible.strip_prefix("metropole:") {
                return Some(v.to_string());
            }
            // L'infrastructure de l'État est à la Capitale : elle touche les grandes compagnies.
            let toutes = crate::superviseurs::structures(ici);
            let touchee = toutes.into_iter().find(|(s, _)| s == cible);
            touchee
                .filter(|(s, _)| s != crate::superviseurs::CAPITALE)?
                .1
        }
        "bastion_tombe" => ici.carte.bastions.iter().find(|b| b.nom == cible)?.point,
        _ => return None,
    };
    crate::regions::metropole_proche(ici, lieu)
}

/// Les affaires en cours, par ville, et celles qui sont finies.
pub type Affaires = BTreeMap<String, Affaire>;
pub type Finies = BTreeMap<String, Fin>;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    #[test]
    fn une_attaque_touche_la_metropole_la_plus_proche() {
        let d = donnees();
        let villes: Vec<(&str, &str)> = villes(d).collect();
        assert_eq!(villes.len(), 9);
        for (planete, ville) in &villes {
            let cible = crate::superviseurs::metropole(ville);
            let touchee = ville_touchee(planete, "sabotage", &cible);
            assert_eq!(touchee.as_deref(), Some(*ville));
        }
        for planete in PLANETES_OUVERTES {
            let siennes = |v: &str| villes.contains(&(planete, v));
            for rang in 0..donnees_de(planete).carte.superviseurs.len() {
                let cible = format!("superviseur:{rang}");
                assert!(siennes(
                    &ville_touchee(planete, "missiles", &cible).unwrap()
                ));
            }
            for b in &donnees_de(planete).carte.bastions {
                assert!(siennes(
                    &ville_touchee(planete, "bastion_tombe", &b.nom).unwrap()
                ));
            }
            assert_eq!(ville_touchee(planete, "sabotage", "capitale"), None);
            assert_eq!(
                ville_touchee(planete, "sabotage", "infra:arsenal_capitale"),
                None
            );
            assert_eq!(ville_touchee(planete, "raid", ""), None);
        }
    }
}
