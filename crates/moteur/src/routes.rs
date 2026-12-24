//! D1803 (Preda, 23/12 : le Raider « va chercher à s'infiltrer sans se faire repérer par les Superviseurs ») : la route
//! discrète d'un raid. Elle contourne ce que les Superviseurs voient (D326 : leur rayon, moins ce que cachent les
//! montagnes et, au sol, la forêt dense), quitte à être plus longue ; elle ne sait rien des plateformes du Support.

use std::cmp::Reverse;
use std::collections::{BTreeSet, BinaryHeap};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::{Donnees, Point};
use crate::raids::RaidEnRoute;
use crate::superviseurs::{self, EtatSuperviseur, ReglesSuperviseurs};
use crate::trajets;

/// Une route possible pour un raid.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RouteRaid {
    /// Ses points de passage, de l'escale (exclue) à la colonie (exclue) ; aucun : tout droit.
    #[ts(type = "Array<[number, number]>")]
    pub detour: Vec<Point>,
    pub longueur_u: f64,
    /// Les Superviseurs qui la voient passer.
    pub superviseurs: usize,
    /// La chance d'être repéré par l'un d'eux au moins (%).
    pub chance_pct: f64,
}

const CASE_U: f64 = 10.0;

/// Ce que regarde un trajet : qui le voit, à quel instant, de quelle flotte.
pub struct Regards<'a> {
    pub ici: &'a Donnees,
    pub radar: &'a ReglesSuperviseurs,
    pub etats: &'a [EtatSuperviseur],
    /// La flotte vole.
    pub vole: bool,
    pub instant: i64,
}

impl Regards<'_> {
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
        if superviseurs::cachee_au_sol(self.ici, point, self.vole, self.instant) {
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

    /// La route directe de `depuis` à `vers`, avec ce qu'elle risque.
    pub fn directe(&self, depuis: Point, vers: Point) -> RouteRaid {
        self.mesurer(depuis, vers, Vec::new(), 1.0)
    }

    /// La route de `depuis` à `vers` par `detour`, avec ce qu'elle risque ; `part` : ce qui reste de la chance de chaque
    /// Superviseur.
    fn mesurer(&self, depuis: Point, vers: Point, detour: Vec<Point>, part: f64) -> RouteRaid {
        let raid = RaidEnRoute {
            point: vers,
            detour,
            ..RaidEnRoute::vide()
        };
        let chemin = raid.chemin(depuis);
        let longueur = trajets::longueur(&chemin);
        let pas = (longueur / CASE_U).ceil().max(1.0) as usize;
        let mut vus = BTreeSet::new();
        for k in 0..=pas {
            vus.extend(self.voyants(trajets::point_a(&chemin, longueur * k as f64 / pas as f64)));
        }
        let passe: f64 = vus
            .iter()
            .map(|&rang| 1.0 - (self.radar.chance_de(rang) * part / 100.0).clamp(0.0, 1.0))
            .product();
        RouteRaid {
            detour: raid.detour,
            longueur_u: longueur,
            superviseurs: vus.len(),
            chance_pct: (1.0 - passe) * 100.0,
        }
    }

    /// La route la plus discrète, en silence, au plus `detour_max` fois la route directe ; tout droit en silence si aucun
    /// détour ne fait mieux.
    pub fn discrete(&self, depuis: Point, vers: Point) -> RouteRaid {
        let r = &self.ici.metiers.raider.route;
        let part = (r.reperage_pct / 100.0).clamp(0.0, 1.0);
        let directe = self.mesurer(depuis, vers, Vec::new(), part);
        if directe.superviseurs == 0 {
            return directe;
        }
        let vues = self.cases_vues();
        let mut poids = r.en_vue;
        let mut meilleure = directe.clone();
        for _ in 0..4 {
            let detour = chercher(depuis, vers, &vues, poids);
            let route = self.mesurer(depuis, vers, detour, part);
            if route.longueur_u <= directe.longueur_u * r.detour_max
                && route.chance_pct < meilleure.chance_pct - 1e-9
            {
                meilleure = route;
                break;
            }
            poids /= 2.5;
        }
        meilleure
    }

    /// D1837 : la route la plus discrète qui passe par `etape`, le couloir que le Raider a choisi sur sa carte ; aucune si elle
    /// ferait plus de `detour_max` fois la route directe.
    pub fn discrete_par(&self, depuis: Point, etape: Point, vers: Point) -> Option<RouteRaid> {
        let r = &self.ici.metiers.raider.route;
        let part = (r.reperage_pct / 100.0).clamp(0.0, 1.0);
        let max = self.mesurer(depuis, vers, Vec::new(), part).longueur_u * r.detour_max;
        let etape = trajets::ramener(etape);
        let vues = self.cases_vues();
        let mut poids = r.en_vue;
        let mut routes = Vec::new();
        for _ in 0..4 {
            let mut detour = chercher(depuis, etape, &vues, poids);
            detour.push(etape);
            detour.extend(chercher(etape, vers, &vues, poids));
            routes.push(self.mesurer(depuis, vers, detour, part));
            poids /= 2.5;
        }
        routes.push(self.mesurer(depuis, vers, vec![etape], part));
        routes
            .into_iter()
            .filter(|route| route.longueur_u <= max)
            .min_by(|a, b| {
                (a.chance_pct, a.longueur_u)
                    .partial_cmp(&(b.chance_pct, b.longueur_u))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
    }

    /// Pour chaque case de 1 km, combien de Superviseurs y voient la flotte.
    fn cases_vues(&self) -> Vec<u8> {
        let (cx, cy) = grille();
        let mut vues = vec![0u8; cx * cy];
        for y in 0..cy {
            for x in 0..cx {
                vues[y * cx + x] = self.voyants(centre(x, y)).len().min(255) as u8;
            }
        }
        vues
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

/// Le chemin le moins coûteux de case en case : sa longueur, et `poids` fois ce qui en est vu. Rend ses points de passage.
fn chercher(depuis: Point, vers: Point, vues: &[u8], poids: f64) -> Vec<Point> {
    let (l, h) = trajets::taille();
    let (cx, cy) = ((l / CASE_U) as i64, (h / CASE_U) as i64);
    let case = |p: Point| {
        let p = trajets::ramener(p);
        (((p[1] / CASE_U) as i64).min(cy - 1) * cx + ((p[0] / CASE_U) as i64).min(cx - 1)) as usize
    };
    let (depart, arrivee) = (case(depuis), case(vers));
    let prix = |i: usize| 1.0 + poids * f64::from(vues[i]);
    let mut cout = vec![u64::MAX; vues.len()];
    let mut vient = vec![usize::MAX; vues.len()];
    let mut file = BinaryHeap::new();
    cout[depart] = 0;
    file.push(Reverse((0u64, depart)));
    while let Some(Reverse((c, i))) = file.pop() {
        if i == arrivee {
            break;
        }
        if c > cout[i] {
            continue;
        }
        let (x, y) = (i as i64 % cx, i as i64 / cx);
        for (dx, dy) in [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ] {
            let j = ((y + dy).rem_euclid(cy) * cx + (x + dx).rem_euclid(cx)) as usize;
            let pas = if dx != 0 && dy != 0 { 1414.0 } else { 1000.0 };
            let neuf = c + (pas * (prix(i) + prix(j)) / 2.0) as u64;
            if neuf < cout[j] {
                cout[j] = neuf;
                vient[j] = i;
                file.push(Reverse((neuf, j)));
            }
        }
    }
    let mut points = Vec::new();
    let mut i = vient[arrivee];
    while i != usize::MAX && i != depart {
        points.push(centre((i as i64 % cx) as usize, (i as i64 / cx) as usize));
        i = vient[i];
    }
    points.reverse();
    lisser(depuis, vers, points, &|p| prix(case(p)))
}

/// Garde le moins de points possible sans que la route coûte plus cher.
fn lisser(
    depuis: Point,
    vers: Point,
    points: Vec<Point>,
    prix: &dyn Fn(Point) -> f64,
) -> Vec<Point> {
    const FENETRE: usize = 160;
    let mut tous = vec![depuis];
    tous.extend(points);
    tous.push(vers);
    let segment = |a: Point, b: Point| -> f64 {
        let [dx, dy] = trajets::ecart(a, b);
        let longueur = dx.hypot(dy);
        let n = (longueur / (CASE_U / 2.0)).ceil().max(1.0);
        (0..=n as usize)
            .map(|k| {
                let t = k as f64 / n;
                prix([a[0] + dx * t, a[1] + dy * t])
            })
            .sum::<f64>()
            / (n + 1.0)
            * longueur
    };
    let mut cumul = vec![0.0];
    for deux in tous.windows(2) {
        cumul.push(cumul[cumul.len() - 1] + segment(deux[0], deux[1]));
    }
    let mut gardes = Vec::new();
    let mut i = 0;
    while i + 1 < tous.len() {
        let bout = (i + FENETRE).min(tous.len() - 1);
        let j = (i + 2..=bout)
            .rev()
            .step_by(3)
            .find(|&j| segment(tous[i], tous[j]) <= (cumul[j] - cumul[i]) * 1.01 + 1e-6)
            .unwrap_or(i + 1);
        if j + 1 < tous.len() {
            let p = trajets::ramener(tous[j]);
            gardes.push([(p[0] * 10.0).round() / 10.0, (p[1] * 10.0).round() / 10.0]);
        }
        i = j;
    }
    gardes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees_de;

    fn regards(planete: &str, vole: bool) -> Regards<'static> {
        let ici = donnees_de(planete);
        Regards {
            ici,
            radar: &ici.flottes.combat.sabotage,
            etats: &[],
            vole,
            instant: 1_797_206_400,
        }
    }

    /// D1803 : d'une Métropole aux emplacements des colonies, la route discrète n'est jamais plus vue ni trop longue, et
    /// elle sert souvent.
    #[test]
    fn la_route_discrete_evite_les_superviseurs() {
        let mut mieux = 0;
        let mut essais = 0;
        for planete in ["teide", "aliare"] {
            let r = regards(planete, true);
            let detour_max = r.ici.metiers.raider.route.detour_max;
            for ville in r.ici.carte.villes.values().take(2) {
                for e in r.ici.carte.emplacements.iter().step_by(9).take(4) {
                    let directe = r.directe(*ville, e.point);
                    let discrete = r.discrete(*ville, e.point);
                    essais += 1;
                    assert!(discrete.chance_pct <= directe.chance_pct + 1e-9);
                    assert!(discrete.longueur_u <= directe.longueur_u * detour_max + 1e-6);
                    assert!(discrete.detour.len() < 60, "{}", discrete.detour.len());
                    if directe.superviseurs > 0 {
                        assert!(discrete.chance_pct < directe.chance_pct);
                    }
                    if !discrete.detour.is_empty() {
                        mieux += 1;
                        assert!(discrete.longueur_u >= directe.longueur_u - 1e-6);
                    }
                }
            }
        }
        assert!(mieux * 2 >= essais, "{mieux} sur {essais}");
    }

    /// D1837 : par un couloir choisi, la route y passe vraiment, reste dans la limite, et un passage trop loin est refusé.
    #[test]
    fn la_route_passe_par_le_couloir_choisi() {
        let r = regards("aliare", true);
        let ville = *r.ici.carte.villes.values().next().unwrap();
        let but = r.ici.carte.emplacements[12].point;
        let directe = r.directe(ville, but);
        let [dx, dy] = trajets::ecart(ville, but);
        let etape = trajets::ramener([
            ville[0] + dx / 2.0 - dy * 0.3,
            ville[1] + dy / 2.0 + dx * 0.3,
        ]);
        let route = r.discrete_par(ville, etape, but).unwrap();
        assert!(route.detour.contains(&etape));
        assert!(
            route.longueur_u <= directe.longueur_u * r.ici.metiers.raider.route.detour_max + 1e-6
        );
        assert!(route.longueur_u >= directe.longueur_u);
        // Un but tout proche ne vaut pas le tour de la planète.
        let pres = trajets::ramener([ville[0] + 60.0, ville[1]]);
        let loin = trajets::ramener([ville[0] + 1_500.0, ville[1] + 900.0]);
        assert_eq!(r.discrete_par(ville, loin, pres), None);
    }

    /// La flotte suit ses points de passage, à l'aller comme au retour.
    #[test]
    fn la_flotte_suit_le_detour() {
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
