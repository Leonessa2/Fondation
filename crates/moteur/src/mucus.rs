//! Le Mortier Mucus (BIBLE §14 « un ver crache du mucus sur le dôme des bases : fonctionnement réduit », D814) :
//! tant qu'un ver de la carte (le danger « vers », D615) est à portée d'une base, il lui crache du mucus sur
//! le dôme et toute sa production baisse. Le chantier planétaire des Dômes anti-mucus (maquette « Capitale ·
//! Chantiers ») réduit la perte pour toutes les bases de la planète.

use crate::dangers::Danger;
use crate::donnees::{Donnees, Point};
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::trajets;

/// Vrai si ce danger crache sur une base à cet endroit.
fn a_portee(d: &Donnees, base: Point, g: &Danger) -> bool {
    d.dangers
        .sorte(&g.sorte)
        .is_some_and(|s| s.mortier_u > 0.0 && trajets::distance(base, g.point) <= s.mortier_u)
}

/// Les crachats sur la base qui durent à un moment de [`de`, `a`] : (début, fin).
pub fn mortiers_entre(d: &Donnees, etat: &EtatBase, de: i64, a: i64) -> Vec<(i64, i64)> {
    if etat.tutoriel < TUTO_LIBRE {
        return Vec::new();
    }
    let base = etat.position(d);
    crate::dangers::entre(d, de, a)
        .into_iter()
        .filter(|g| a_portee(d, base, g))
        .map(|g| (g.debut, g.fin))
        .collect()
}

/// Le crachat en cours sur la base à l'instant `t` : sa fin (la plus tardive s'il y en a plusieurs).
pub fn mortier(d: &Donnees, etat: &EtatBase, t: i64) -> Option<i64> {
    mortiers_entre(d, etat, t, t)
        .into_iter()
        .filter(|&(debut, fin)| debut <= t && t < fin)
        .map(|(_, fin)| fin)
        .max()
}

/// La production perdue (%) pendant un crachat, selon les Dômes anti-mucus de la planète.
pub fn perte_pct(d: &Donnees, etat: &EtatBase) -> f64 {
    d.chantiers
        .chantiers
        .iter()
        .find(|c| c.id == "dome")
        .map_or(0.0, |c| {
            c.effet(crate::chantiers::niveau(etat, "dome"))
                .clamp(0.0, 100.0)
        })
}

/// Le facteur de production de la base au début du pas de calcul : 1 sans crachat.
pub fn facteur(d: &Donnees, etat: &EtatBase) -> f64 {
    if mortier(d, etat, etat.calcule_le).is_some() {
        1.0 - perte_pct(d, etat) / 100.0
    } else {
        1.0
    }
}

/// Les débuts et fins de crachat du jour à venir, pour que le temps s'y arrête.
pub fn bornes(d: &Donnees, etat: &EtatBase) -> Vec<i64> {
    let t = etat.calcule_le;
    mortiers_entre(d, etat, t, t + 86_400)
        .into_iter()
        .flat_map(|(debut, fin)| [debut, fin])
        .filter(|&b| b > t)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    /// Une base neuve posée près d'un ver, à l'heure où il est là.
    fn pres_d_un_ver() -> (EtatBase, Danger) {
        let d = donnees();
        let portee = d.dangers.sorte("vers").unwrap().mortier_u;
        let (g, lieu) = (0..4000)
            .map(|i| 1_000_000 + i * 21_600)
            .flat_map(|t| crate::dangers::actifs(d, t))
            .filter(|g| g.sorte == "vers")
            .find_map(|g| {
                let e = d
                    .carte
                    .emplacements
                    .iter()
                    .find(|e| trajets::distance(e.point, g.point) <= portee)?;
                Some((g.clone(), e.lieu))
            })
            .expect("un ver près d'un emplacement");
        let mut etat = EtatBase::neuve(g.debut);
        etat.tutoriel = TUTO_LIBRE;
        etat.emplacement = lieu;
        (etat, g)
    }

    /// D814 : un ver à portée crache sur la base ; sa production baisse de 60 %, de 35 % avec le dôme.
    #[test]
    fn le_ver_crache_sur_le_dome() {
        let d = donnees();
        let (mut etat, g) = pres_d_un_ver();
        assert_eq!(mortier(d, &etat, g.debut), Some(g.fin));
        assert!((facteur(d, &etat) - 0.4).abs() < 1e-9);
        assert!(bornes(
            d,
            &EtatBase {
                calcule_le: g.debut - 10,
                ..etat.clone()
            }
        )
        .contains(&g.debut));
        etat.chantiers.insert(
            "dome".into(),
            crate::chantiers::Avancement {
                niveau: 1,
                tx: 0,
                quantite: 0.0,
            },
        );
        assert!((facteur(d, &etat) - 0.65).abs() < 1e-9);
        etat.calcule_le = g.fin;
        assert_eq!(facteur(d, &etat), 1.0);
        // Pendant la prise en main, rien.
        etat.calcule_le = g.debut;
        etat.tutoriel = 0;
        assert_eq!(facteur(d, &etat), 1.0);
    }
}
