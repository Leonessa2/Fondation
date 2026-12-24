//! D1803, D1840 (Preda, 23/12 : le Raider « va chercher à s'infiltrer sans se faire repérer par les Superviseurs » ; 24/12 :
//! « pas d'automatisme », « qu'il ajuste lui-même sa navigation ») : ce que risque la route qu'un Raider a tracée. Rien ne la
//! cherche à sa place : il pose ses points de passage, et le module détecteur (`veille.rs`) lui montre où on le verrait.

use std::collections::BTreeMap;

use crate::dangers::Couvert;
use crate::donnees::{Donnees, Point};
use crate::raids::RaidEnRoute;
use crate::superviseurs::{self, EtatSuperviseur, ReglesSuperviseurs};
use crate::trajets;

const CASE_U: f64 = 10.0;

/// Ce que risque une route.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Risque {
    /// La chance d'être repéré par un Superviseur au moins (%), sur ce qu'on en connaît.
    pub chance_pct: f64,
    /// Vrai si toute la route est connue.
    pub entier: bool,
}

/// Ce que regarde un trajet : qui le voit, à quel instant, de quelle flotte.
pub struct Regards<'a> {
    pub ici: &'a Donnees,
    pub radar: &'a ReglesSuperviseurs,
    pub etats: &'a [EtatSuperviseur],
    /// La flotte vole.
    pub vole: bool,
    pub instant: i64,
    /// D1841 : le brouillard, les tempêtes, les aurores de cet instant.
    couverts: Vec<Couvert>,
}

impl<'a> Regards<'a> {
    pub fn nouveau(
        ici: &'a Donnees,
        radar: &'a ReglesSuperviseurs,
        etats: &'a [EtatSuperviseur],
        vole: bool,
        instant: i64,
    ) -> Self {
        Regards {
            ici,
            radar,
            etats,
            vole,
            instant,
            couverts: crate::dangers::couverts(ici, instant, instant),
        }
    }

    /// D1837 : la chance (%) d'être repéré à ce point par l'un des Superviseurs qui le voient ; 0 si aucun ne le voit.
    pub(crate) fn chance_en(&self, point: Point) -> f64 {
        let passe: f64 = self
            .voyants(point)
            .into_iter()
            .map(|rang| 1.0 - (self.radar.chance_de(rang) / 100.0).clamp(0.0, 1.0))
            .product();
        (1.0 - passe) * 100.0
    }

    /// Les Superviseurs en service qui voient ce point.
    fn voyants(&self, point: Point) -> Vec<usize> {
        if superviseurs::cachee(self.ici, point, self.vole, self.instant, &self.couverts) {
            return Vec::new();
        }
        superviseurs::couvrent(self.ici, self.radar, point)
            .into_iter()
            .filter(|&rang| {
                !self
                    .etats
                    .get(rang)
                    .is_some_and(EtatSuperviseur::hors_service)
                    && superviseurs::voit(self.ici, rang, point, self.vole)
            })
            .collect()
    }

    /// Ce que risque la route de `depuis` à `vers` par ces étapes ; `connu` : les points dont on sait qui les voit.
    pub fn risque(
        &self,
        depuis: Point,
        etapes: &[Point],
        vers: Point,
        connu: &dyn Fn(Point) -> bool,
    ) -> Risque {
        let chemin = RaidEnRoute {
            point: vers,
            detour: etapes.to_vec(),
            ..RaidEnRoute::vide()
        }
        .chemin(depuis);
        let longueur = trajets::longueur(&chemin);
        let pas = (longueur / CASE_U).ceil().max(1.0) as usize;
        let fait = longueur / pas as f64;
        let mut vues: BTreeMap<usize, f64> = BTreeMap::new();
        let mut entier = true;
        for k in 1..=pas {
            let p = trajets::point_a(&chemin, fait * k as f64);
            if !connu(p) {
                entier = false;
                continue;
            }
            for rang in self.voyants(p) {
                *vues.entry(rang).or_default() += fait;
            }
        }
        let passe: f64 = vues
            .iter()
            .map(|(&rang, &vu)| {
                1.0 - (self.radar.chance_de(rang) * self.radar.part_vue(vu) / 100.0).clamp(0.0, 1.0)
            })
            .product();
        Risque {
            chance_pct: (1.0 - passe) * 100.0,
            entier,
        }
    }
}

/// Les colonnes et les lignes de cases de 1 km.
pub(crate) fn grille() -> (usize, usize) {
    let (l, h) = trajets::taille();
    ((l / CASE_U) as usize, (h / CASE_U) as usize)
}

pub(crate) fn centre(x: usize, y: usize) -> Point {
    [(x as f64 + 0.5) * CASE_U, (y as f64 + 0.5) * CASE_U]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees_de;

    const T: i64 = 1_797_206_400;

    /// D1840, D1842 : contourner un Superviseur risque moins que le traverser, raser son bord aussi ; ce qu'on ne connaît pas ne
    /// compte pas, et se dit.
    #[test]
    fn un_detour_risque_moins() {
        let ici = donnees_de("aliare");
        let radar = &ici.flottes.combat.sabotage;
        let r = Regards::nouveau(ici, radar, &[], true, T);
        let tout = |_: Point| true;
        let s = ici.carte.superviseurs[0];
        let de = trajets::ramener([s[0] - 300.0, s[1]]);
        let vers = trajets::ramener([s[0] + 300.0, s[1]]);
        let droit = r.risque(de, &[], vers, &tout);
        assert!(droit.entier && droit.chance_pct >= radar.reperage_pct - 1e-9);
        // Un petit bout de chemin sous ses yeux : une partie de sa chance seulement.
        let court = r.risque(de, &[], trajets::ramener([de[0] + 60.0, de[1]]), &tout);
        assert!(
            court.chance_pct < droit.chance_pct,
            "{court:?} contre {droit:?}"
        );
        let rien = r.risque(de, &[], vers, &|_| false);
        assert_eq!(
            rien,
            Risque {
                chance_pct: 0.0,
                entier: false
            }
        );
    }

    /// D1840 : ce que la carte annonce est ce que tirent les Superviseurs : sur beaucoup de passages, la même part est repérée.
    #[test]
    fn le_risque_annonce_est_le_vrai() {
        let ici = donnees_de("teide");
        let radar = &ici.flottes.combat.sabotage;
        for vole in [false, true] {
            let r = Regards::nouveau(ici, radar, &[], vole, T);
            let depuis = *ici.carte.villes.values().next().unwrap();
            let vers = ici.carte.emplacements[40].point;
            let etape = trajets::ramener([depuis[0] + 200.0, depuis[1] - 150.0]);
            let annonce = r.risque(depuis, &[etape], vers, &|_| true).chance_pct;
            let raid = RaidEnRoute {
                point: vers,
                detour: vec![etape],
                depart: T,
                arrivee: T + 3_000,
                ..RaidEnRoute::vide()
            };
            let longueur = trajets::longueur(&raid.chemin(depuis));
            let pas_s = (3_000.0 * CASE_U / longueur).ceil() as i64;
            let essais = 4_000;
            let vus = (0..essais)
                .filter(|&g| {
                    superviseurs::reperage(
                        ici,
                        radar,
                        T,
                        T + 3_000,
                        pas_s,
                        vole,
                        g,
                        &[],
                        &r.couverts,
                        |t| raid.position(depuis, t),
                    )
                    .is_some()
                })
                .count();
            let vrai = 100.0 * vus as f64 / essais as f64;
            assert!(
                (vrai - annonce).abs() < 4.0,
                "annoncé {annonce}, vrai {vrai}"
            );
        }
    }

    /// D1841 : sous un brouillard, une flotte au sol n'est plus vue ; une flotte en vol passe au-dessus. L'aurore fait l'inverse.
    #[test]
    fn le_temps_qu_il_fait_cache_les_flottes() {
        let ici = donnees_de("teide");
        let radar = &ici.flottes.combat.sabotage;
        let (mut sol, mut air) = (0, 0);
        for h in 0..400 {
            let t = T + h * 21_600;
            for g in crate::dangers::actifs(ici, t) {
                let s = ici.dangers.sorte(&g.sorte).unwrap();
                for (vole, rayon) in [(false, s.couvert_sol_u), (true, s.couvert_air_u)] {
                    let nus: Vec<Couvert> = Vec::new();
                    let vue =
                        |c: &[Couvert]| superviseurs::detecte(ici, radar, g.point, vole, t, &[], c);
                    if !vue(&nus) {
                        continue;
                    }
                    let couverts = crate::dangers::couverts(ici, t, t);
                    if rayon > 0.0 {
                        assert!(!vue(&couverts), "{} {vole}", g.sorte);
                        if vole {
                            air += 1;
                        } else {
                            sol += 1;
                        }
                    }
                }
            }
        }
        assert!(sol > 20 && air > 20, "{sol} {air}");
        let b = ici.dangers.sorte("brouillard").unwrap();
        assert!(b.couvert_sol_u > 0.0 && b.couvert_air_u == 0.0);
        let a = ici.dangers.sorte("aurore").unwrap();
        assert!(a.couvert_air_u > 0.0 && a.couvert_sol_u == 0.0);
    }

    /// La flotte suit ses points de passage, à l'aller comme au retour.
    #[test]
    fn la_flotte_suit_ses_etapes() {
        let mut raid = RaidEnRoute {
            point: [300.0, 100.0],
            detour: vec![[100.0, 200.0], [300.0, 200.0]],
            depart: 0,
            arrivee: 400,
            ..RaidEnRoute::vide()
        };
        let depuis = [100.0, 100.0];
        assert_eq!(raid.position(depuis, 100), [100.0, 200.0]);
        assert_eq!(raid.position(depuis, 200), [200.0, 200.0]);
        raid.demi_tour = Some(200);
        assert_eq!(raid.position(depuis, 300), [100.0, 200.0]);
    }
}
