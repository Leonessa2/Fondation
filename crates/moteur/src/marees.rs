//! Les marées (D299, D1013) : chaque saison, la mer monte d'un côté de la planète pendant qu'elle
//! descend de l'autre, en miroir. Trois temps, donc trois cartes par saison : marée haute du côté A,
//! équilibre (« mi »), marée haute du côté B. Le cycle validé dure 24 h : 9 h de marée A, 3 h de
//! montée (équilibre), 9 h de marée B, 3 h d'équilibre (`docs/ARCHI-MOTEUR-CARTES.md` §4). Les 9 h
//! fixes laissent jouer de longues sessions sur une carte stable. À chaque changement, les trajets
//! en cours se recalculent (`flottes::suivre_la_maree`).
//!
//! Les barrages (D299, D1000, D1004) : un barrage endommagé fait monter son canal et ses cours d'eau,
//! et déborder les rivières qu'ils rejoignent ; la carte de l'état courant est alors remplacée, case par
//! case, par sa grille de rupture. Il est comme neuf la saison suivante (D1000).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::saisons::{saison, Saison};

/// Un cycle complet, en secondes (24 h).
pub const CYCLE_S: i64 = 86_400;
/// Une marée haute d'un côté, fixe (9 h).
pub const PLEINE_S: i64 = 32_400;
/// Le passage d'un côté à l'autre : la carte d'équilibre (3 h).
pub const MONTEE_S: i64 = 10_800;
/// Le lundi 23 novembre 2026 à 0 h (temps universel) : une marée haute du côté A commence.
const ORIGINE: i64 = 1_795_392_000;
/// Le début de chaque temps dans le cycle : A, équilibre, B, équilibre.
const TEMPS: [(i64, Maree); 4] = [
    (0, Maree::A),
    (PLEINE_S, Maree::Mi),
    (PLEINE_S + MONTEE_S, Maree::B),
    (2 * PLEINE_S + MONTEE_S, Maree::Mi),
];

/// Les trois temps de la marée (D299).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "lowercase")]
pub enum Maree {
    /// Marée haute du côté A (l'autre côté est bas).
    A,
    /// Équilibre : la mer à mi-hauteur des deux côtés.
    Mi,
    /// Marée haute du côté B.
    B,
}

impl Maree {
    pub const TOUTES: [Maree; 3] = [Maree::A, Maree::Mi, Maree::B];

    /// Son rang parmi les trois cartes d'une saison.
    pub fn rang(self) -> usize {
        match self {
            Maree::A => 0,
            Maree::Mi => 1,
            Maree::B => 2,
        }
    }
}

/// Où l'on en est dans le cycle, et le temps en cours.
fn dans_le_cycle(t: i64) -> (i64, usize) {
    let dans = (t - ORIGINE).rem_euclid(CYCLE_S);
    let rang = TEMPS
        .iter()
        .rposition(|&(debut, _)| debut <= dans)
        .unwrap_or(0);
    (dans, rang)
}

/// Le temps de la marée à l'instant `t`.
pub fn maree(t: i64) -> Maree {
    TEMPS[dans_le_cycle(t).1].1
}

/// Vrai si la mer est haute d'un côté (marée A ou B), faux à l'équilibre.
pub fn haute(t: i64) -> bool {
    maree(t) != Maree::Mi
}

/// L'instant où la mer change : la fin du temps en cours.
pub fn fin_maree(t: i64) -> i64 {
    let (dans, rang) = dans_le_cycle(t);
    let fin = TEMPS.get(rang + 1).map_or(CYCLE_S, |&(debut, _)| debut);
    t - dans + fin
}

/// L'instant où le temps en cours a commencé.
pub fn debut_maree(t: i64) -> i64 {
    let (dans, rang) = dans_le_cycle(t);
    t - dans + TEMPS[rang].0
}

/// D918 : le numéro du temps de marée en cours, un de plus à chaque changement (quatre par cycle).
pub fn numero(t: i64) -> i64 {
    (t - ORIGINE).div_euclid(CYCLE_S) * TEMPS.len() as i64 + dans_le_cycle(t).1 as i64
}

/// D918 : le début et la fin du temps de marée numéro `n`.
pub fn bornes(n: i64) -> (i64, i64) {
    let quatre = TEMPS.len() as i64;
    let base = ORIGINE + n.div_euclid(quatre) * CYCLE_S;
    let rang = n.rem_euclid(quatre) as usize;
    let fin = TEMPS.get(rang + 1).map_or(CYCLE_S, |&(debut, _)| debut);
    (base + TEMPS[rang].0, base + fin)
}

/// Un barrage endommagé (D1000) : son numéro sur la carte (1 à 3, D1004), de quand à quand.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Rupture {
    pub barrage: u8,
    #[ts(type = "number")]
    pub debut: i64,
    #[ts(type = "number")]
    pub fin: i64,
}

/// Les barrages endommagés à l'instant `t` : un bit par barrage (bit 0 = barrage 1).
pub fn rompus(ruptures: &[Rupture], t: i64) -> u8 {
    ruptures
        .iter()
        .filter(|r| (1..=8).contains(&r.barrage) && r.debut <= t && t < r.fin)
        .fold(0, |m, r| m | 1 << (r.barrage - 1))
}

/// Le prochain instant après `t` où un barrage cède ou est réparé.
pub fn prochaine_rupture(ruptures: &[Rupture], t: i64) -> Option<i64> {
    ruptures
        .iter()
        .flat_map(|r| [r.debut, r.fin])
        .filter(|&c| c > t)
        .min()
}

/// La carte où l'on roule : celle de la saison (D632), à ce temps de la marée (D299), avec ses
/// barrages endommagés (D1000).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Terrain {
    /// La planète (D684) : son rang parmi `donnees::PLANETES`, 0 pour Teide.
    pub planete: u8,
    pub saison: Saison,
    pub maree: Maree,
    /// Les barrages endommagés, un bit par barrage.
    pub barrages: u8,
}

impl Terrain {
    /// La carte de l'instant `t`, barrages intacts.
    pub fn a(planete: u8, t: i64) -> Terrain {
        Terrain {
            planete,
            saison: saison(t),
            maree: maree(t),
            barrages: 0,
        }
    }

    /// La carte d'une saison, à l'équilibre de la marée, barrages intacts.
    pub fn mi(planete: u8, saison: Saison) -> Terrain {
        Terrain {
            planete,
            saison,
            maree: Maree::Mi,
            barrages: 0,
        }
    }

    /// Ses 12 cartes : chaque saison, à chaque temps de la marée (D299).
    pub fn toutes(planete: u8) -> Vec<Terrain> {
        Saison::TOUTES
            .into_iter()
            .flat_map(|saison| {
                Maree::TOUTES.map(|maree| Terrain {
                    planete,
                    saison,
                    maree,
                    barrages: 0,
                })
            })
            .collect()
    }

    /// Son rang parmi les 12 cartes d'une planète : la saison, puis la marée.
    pub fn etat(self) -> usize {
        self.saison.rang() * 3 + self.maree.rang()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_mer_monte_d_un_cote_puis_de_l_autre() {
        assert_eq!(maree(ORIGINE), Maree::A);
        assert_eq!(maree(ORIGINE + PLEINE_S - 1), Maree::A);
        assert_eq!(maree(ORIGINE + PLEINE_S), Maree::Mi);
        assert_eq!(maree(ORIGINE + PLEINE_S + MONTEE_S), Maree::B);
        assert_eq!(maree(ORIGINE + 2 * PLEINE_S + MONTEE_S), Maree::Mi);
        assert_eq!(maree(ORIGINE + CYCLE_S), Maree::A);
        assert_eq!(maree(ORIGINE - 1), Maree::Mi);
        assert!(haute(ORIGINE) && !haute(ORIGINE + PLEINE_S));
        // 24 h en tout : 9 h de chaque côté, deux fois 3 h d'équilibre.
        assert_eq!(2 * PLEINE_S + 2 * MONTEE_S, CYCLE_S);
        assert_eq!(fin_maree(ORIGINE + 10), ORIGINE + PLEINE_S);
        assert_eq!(fin_maree(ORIGINE + PLEINE_S), ORIGINE + PLEINE_S + MONTEE_S);
        assert_eq!(fin_maree(ORIGINE - 1), ORIGINE);
        assert_eq!(debut_maree(ORIGINE + PLEINE_S + 5), ORIGINE + PLEINE_S);
        assert_eq!(debut_maree(ORIGINE - 1), ORIGINE - MONTEE_S);
        for t in (0..CYCLE_S).step_by(997).map(|k| ORIGINE + k) {
            assert!(debut_maree(t) <= t && t < fin_maree(t));
            assert_eq!(maree(debut_maree(t)), maree(t));
            assert_ne!(maree(fin_maree(t)), maree(t));
        }
    }

    #[test]
    fn un_barrage_rompu_tient_jusqu_a_sa_fin() {
        let r = [
            Rupture {
                barrage: 2,
                debut: 100,
                fin: 200,
            },
            Rupture {
                barrage: 3,
                debut: 150,
                fin: 300,
            },
        ];
        assert_eq!(rompus(&r, 99), 0);
        assert_eq!(rompus(&r, 100), 0b010);
        assert_eq!(rompus(&r, 160), 0b110);
        assert_eq!(rompus(&r, 200), 0b100);
        assert_eq!(prochaine_rupture(&r, 120), Some(150));
        assert_eq!(prochaine_rupture(&r, 300), None);
    }
}
