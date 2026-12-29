//! Le peuplement des systèmes (D1141, Preda, 16/12, Q-K128 : « les 9 autres planètes ne seront disponibles que quand
//! les 3 premières seront complètes » ; « complètes en termes de joueurs : il faut que les 3 planètes soient pleines pour
//! qu'on bascule sur un nouveau système »). Une planète accueille au plus `colons_max` colons ; les systèmes s'ouvrent
//! l'un après l'autre : le système ouvert est le premier dont une planète n'est pas pleine. Un nouveau colon ne s'installe
//! que sur une planète du système ouvert, pas pleine, et déjà dans le jeu (`PLANETES_OUVERTES`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::PLANETES_OUVERTES;

/// Le bloc `[peuplement]` de `metropole.toml`.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesPeuplement {
    /// Les colons qu'une planète accueille au plus.
    pub colons_max: u32,
    /// Les systèmes, dans l'ordre où ils s'ouvrent : leurs planètes.
    pub systemes: Vec<Vec<String>>,
    /// D1180 : une colonie dont le colon n'a rien fait depuis tant de secondes est abandonnée.
    #[ts(type = "number")]
    pub abandon_s: i64,
    pub vacances: crate::vacances::ReglesVacances,
    /// D1188 (Q-K280) : les débris (kg) qu'on pille en plus en détruisant une colonie abandonnée, par niveau de sa base.
    #[serde(default)]
    pub debris_par_niveau: std::collections::BTreeMap<String, f64>,
}

impl ReglesPeuplement {
    /// Le rang du système d'une planète.
    pub fn systeme_de(&self, planete: &str) -> Option<usize> {
        self.systemes
            .iter()
            .position(|s| s.iter().any(|p| p == planete))
    }

    /// Vrai si la planète a atteint son plafond de colons.
    pub fn pleine(&self, colons: u32) -> bool {
        colons >= self.colons_max
    }

    /// Le système ouvert : le premier dont une planète n'est pas pleine (aucun si tous le sont).
    pub fn systeme_ouvert(&self, colons: impl Fn(&str) -> u32) -> Option<usize> {
        self.systemes
            .iter()
            .position(|s| s.iter().any(|p| !self.pleine(colons(p))))
    }

    /// Les planètes où un nouveau colon peut s'installer : celles du système ouvert qui ne sont pas pleines et qui
    /// sont déjà dans le jeu. Vide : le serveur est complet (le système suivant n'est pas encore dans le jeu).
    pub fn accueillantes(&self, colons: impl Fn(&str) -> u32) -> Vec<String> {
        let Some(rang) = self.systeme_ouvert(&colons) else {
            return Vec::new();
        };
        self.systemes[rang]
            .iter()
            .filter(|p| !self.pleine(colons(p)) && PLANETES_OUVERTES.contains(&p.as_str()))
            .cloned()
            .collect()
    }

    /// La planète d'un nouveau colon qui n'a rien choisi : la moins peuplée des planètes accueillantes (à égalité, la
    /// première du système).
    pub fn arrivee(&self, colons: impl Fn(&str) -> u32) -> Option<String> {
        self.accueillantes(&colons)
            .into_iter()
            .min_by_key(|p| colons(p))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::{donnees, donnees_de, PLANETES};
    use std::collections::BTreeMap;

    /// Autant de colons que de places sur la carte : jamais deux colonies au même endroit.
    #[test]
    fn chaque_colon_a_sa_place() {
        for p in PLANETES_OUVERTES {
            let places = donnees_de(p).carte.emplacements.len();
            let max = donnees().metropole.peuplement.colons_max as usize;
            assert!(max <= places, "{p} : {max} colons, {places} places");
        }
    }

    #[test]
    fn les_systemes_s_ouvrent_quand_les_trois_planetes_sont_pleines() {
        let r = &donnees().metropole.peuplement;
        // Les douze planètes, chacune dans un seul système de trois ; le premier est celui du jeu.
        let toutes: Vec<&String> = r.systemes.iter().flatten().collect();
        assert_eq!(toutes.len(), PLANETES.len());
        for p in PLANETES {
            assert_eq!(toutes.iter().filter(|q| q.as_str() == p).count(), 1, "{p}");
        }
        assert!(r.systemes.iter().all(|s| s.len() == 3));
        assert_eq!(r.systemes[0], PLANETES_OUVERTES.map(String::from).to_vec());

        let mut colons: BTreeMap<String, u32> = BTreeMap::new();
        fn n(c: &BTreeMap<String, u32>) -> impl Fn(&str) -> u32 + '_ {
            move |p| c.get(p).copied().unwrap_or(0)
        }
        // Personne : le premier système, la première planète.
        assert_eq!(r.systeme_ouvert(n(&colons)), Some(0));
        assert_eq!(r.arrivee(n(&colons)).as_deref(), Some("teide"));
        // La moins peuplée d'abord.
        colons.insert("teide".into(), 10);
        colons.insert("aliare".into(), 4);
        colons.insert("celean".into(), 7);
        assert_eq!(r.arrivee(n(&colons)).as_deref(), Some("aliare"));
        // Une planète pleine n'accueille plus personne.
        colons.insert("aliare".into(), r.colons_max);
        assert!(!r.accueillantes(n(&colons)).contains(&"aliare".to_string()));
        assert_eq!(r.arrivee(n(&colons)).as_deref(), Some("celean"));
        // Les trois pleines : on bascule sur le système suivant, pas encore dans le jeu : complet.
        for p in PLANETES_OUVERTES {
            colons.insert(p.into(), r.colons_max);
        }
        assert_eq!(r.systeme_ouvert(n(&colons)), Some(1));
        assert!(r.accueillantes(n(&colons)).is_empty());
        assert_eq!(r.arrivee(n(&colons)), None);
        assert_eq!(r.systeme_de("celean"), Some(0));
        assert_eq!(r.systeme_de(&r.systemes[1][0]), Some(1));
    }
}
