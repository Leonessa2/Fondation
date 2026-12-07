//! Les trajets au sol : le meilleur chemin d'un point à un autre de la carte (D544).
//!
//! La carte officielle (conversation Cartes) est découpée en cases de 10 unités : normales, lentes
//! (montagne, haut-fond : 2,5 fois plus longues) ou infranchissables (eau profonde, marais). La
//! planète fait le tour : sortir d'un côté, c'est rentrer de l'autre. Tout est compté en nombres
//! entiers, pour que le serveur et le navigateur trouvent exactement le même chemin.

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::sync::OnceLock;

use crate::donnees::Point;
use crate::marees::Terrain;

/// Les grilles des planètes ouvertes (D684 : Teide, Aliare, Celean), une par saison (D632), à marée basse
/// puis haute (D633), écrites par `outils/grille-carte.mjs`.
const GRILLES: [&[u8]; 24] = [
    include_bytes!("../../../donnees/grille_teide_printemps.bin"),
    include_bytes!("../../../donnees/grille_teide_printemps_maree.bin"),
    include_bytes!("../../../donnees/grille_teide_ete.bin"),
    include_bytes!("../../../donnees/grille_teide_ete_maree.bin"),
    include_bytes!("../../../donnees/grille_teide_automne.bin"),
    include_bytes!("../../../donnees/grille_teide_automne_maree.bin"),
    include_bytes!("../../../donnees/grille_teide_hiver.bin"),
    include_bytes!("../../../donnees/grille_teide_hiver_maree.bin"),
    include_bytes!("../../../donnees/grille_aliare_printemps.bin"),
    include_bytes!("../../../donnees/grille_aliare_printemps_maree.bin"),
    include_bytes!("../../../donnees/grille_aliare_ete.bin"),
    include_bytes!("../../../donnees/grille_aliare_ete_maree.bin"),
    include_bytes!("../../../donnees/grille_aliare_automne.bin"),
    include_bytes!("../../../donnees/grille_aliare_automne_maree.bin"),
    include_bytes!("../../../donnees/grille_aliare_hiver.bin"),
    include_bytes!("../../../donnees/grille_aliare_hiver_maree.bin"),
    include_bytes!("../../../donnees/grille_celean_printemps.bin"),
    include_bytes!("../../../donnees/grille_celean_printemps_maree.bin"),
    include_bytes!("../../../donnees/grille_celean_ete.bin"),
    include_bytes!("../../../donnees/grille_celean_ete_maree.bin"),
    include_bytes!("../../../donnees/grille_celean_automne.bin"),
    include_bytes!("../../../donnees/grille_celean_automne_maree.bin"),
    include_bytes!("../../../donnees/grille_celean_hiver.bin"),
    include_bytes!("../../../donnees/grille_celean_hiver_maree.bin"),
];
const LARGEUR: i32 = 480;
const HAUTEUR: i32 = 300;
const CASE_U: f64 = 10.0;
/// Coût d'un pas entre deux cases normales (poids 2 chacune), tout droit puis en diagonale.
const DROIT: u32 = 25_000;
const DIAGONALE: u32 = 35_355;
const COUT_PAR_U: f64 = 10_000.0;

/// Un chemin : des points `[x, y, coût depuis le départ]`. Le coût est la distance en unités sur
/// terrain normal. Les points peuvent dépasser les bords de la carte (elle fait le tour).
pub type Chemin = Vec<[f64; 3]>;

/// Le poids de chaque case sur cette carte : 0 = infranchissable, 2 = normale, 5 = lente.
fn grille(terrain: Terrain) -> &'static Vec<u8> {
    static CASES: [OnceLock<Vec<u8>>; 24] = [const { OnceLock::new() }; 24];
    let rang = terrain.rang();
    CASES[rang].get_or_init(|| {
        let mut cases = Vec::with_capacity((LARGEUR * HAUTEUR) as usize);
        for octet in GRILLES[rang] {
            let poids = [0, 2, 5, 0][(octet >> 6) as usize];
            cases.extend(std::iter::repeat_n(poids, (octet & 63) as usize));
        }
        cases
    })
}

fn case_de(p: Point) -> (i32, i32) {
    (
        ((p[0] / CASE_U).floor() as i32).rem_euclid(LARGEUR),
        ((p[1] / CASE_U).floor() as i32).rem_euclid(HAUTEUR),
    )
}

fn numero(x: i32, y: i32) -> usize {
    (y.rem_euclid(HAUTEUR) * LARGEUR + x.rem_euclid(LARGEUR)) as usize
}

/// Ramène un point dans les limites de la carte.
pub fn ramener(p: Point) -> Point {
    let (l, h) = (f64::from(LARGEUR) * CASE_U, f64::from(HAUTEUR) * CASE_U);
    [p[0].rem_euclid(l), p[1].rem_euclid(h)]
}

/// Distance à vol d'oiseau, au plus court (la planète fait le tour).
pub fn distance(a: Point, b: Point) -> f64 {
    let ecart = |a: f64, b: f64, taille: f64| {
        let e = (a - b).abs().rem_euclid(taille);
        e.min(taille - e)
    };
    let x = ecart(a[0], b[0], f64::from(LARGEUR) * CASE_U);
    let y = ecart(a[1], b[1], f64::from(HAUTEUR) * CASE_U);
    (x * x + y * y).sqrt()
}

/// Vrai si un véhicule terrestre peut se trouver là, sur cette carte (saison et marée).
pub fn praticable(p: Point, terrain: Terrain) -> bool {
    let (x, y) = case_de(p);
    grille(terrain)[numero(x, y)] > 0
}

/// Les terres d'un seul tenant sur cette carte : chaque case praticable porte le numéro de son
/// morceau (de proche en proche, sans diagonale), 0 pour l'eau et la roche. Calculé une fois.
fn morceaux(terrain: Terrain) -> &'static Vec<u32> {
    static MORCEAUX: [OnceLock<Vec<u32>>; 24] = [const { OnceLock::new() }; 24];
    MORCEAUX[terrain.rang()].get_or_init(|| {
        let grille = grille(terrain);
        let mut numeros = vec![0u32; grille.len()];
        let mut suivant = 0;
        let mut pile = Vec::new();
        for depart in 0..grille.len() {
            if grille[depart] == 0 || numeros[depart] != 0 {
                continue;
            }
            suivant += 1;
            numeros[depart] = suivant;
            pile.push(depart);
            while let Some(i) = pile.pop() {
                let (x, y) = ((i as i32) % LARGEUR, (i as i32) / LARGEUR);
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let j = numero(x + dx, y + dy);
                    if grille[j] > 0 && numeros[j] == 0 {
                        numeros[j] = suivant;
                        pile.push(j);
                    }
                }
            }
        }
        numeros
    })
}

/// Vrai si un véhicule au sol peut aller de `a` à `b` sur cette carte (même morceau de terre).
pub fn relies(a: Point, b: Point, terrain: Terrain) -> bool {
    let m = morceaux(terrain);
    let (ax, ay) = case_de(a);
    let (bx, by) = case_de(b);
    let (i, j) = (m[numero(ax, ay)], m[numero(bx, by)]);
    i != 0 && i == j
}

/// Le centre de la case praticable la plus proche (à 30 cases au plus) : une flotte que la saison a
/// laissée sur une case devenue infranchissable (l'eau a monté) en repart (D632).
fn plus_proche_praticable(p: Point, terrain: Terrain) -> Option<Point> {
    let (cx, cy) = case_de(p);
    let grille = grille(terrain);
    (1..=30).find_map(|r: i32| {
        let mut meilleure: Option<(f64, Point)> = None;
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.abs() != r && dy.abs() != r {
                    continue;
                }
                if grille[numero(cx + dx, cy + dy)] == 0 {
                    continue;
                }
                let centre = [
                    (f64::from(cx + dx) + 0.5) * CASE_U,
                    (f64::from(cy + dy) + 0.5) * CASE_U,
                ];
                let ecart = distance(p, ramener(centre));
                if meilleure.is_none_or(|(e, _)| ecart < e) {
                    meilleure = Some((ecart, centre));
                }
            }
        }
        meilleure.map(|(_, c)| c)
    })
}

const PAS: [(i32, i32); 8] = [
    (1, 0),
    (0, 1),
    (-1, 0),
    (0, -1),
    (1, 1),
    (-1, 1),
    (-1, -1),
    (1, -1),
];

/// Le meilleur chemin au sol, en passant à plus de `rayon` unités de chaque danger (sauf ceux qui
/// couvrent déjà le départ ou l'arrivée). Aucun si l'endroit est inaccessible.
pub fn chercher(
    depart: Point,
    arrivee: Point,
    dangers: &[Point],
    rayon: f64,
    terrain: Terrain,
) -> Option<Chemin> {
    let obstacles: Vec<(Point, f64)> = dangers.iter().map(|&p| (p, rayon)).collect();
    chercher_autour(depart, arrivee, &obstacles, terrain)
}

/// Comme [`chercher`], chaque obstacle avec son rayon (la horde, les dangers infranchissables, D615).
pub fn chercher_autour(
    depart: Point,
    arrivee: Point,
    obstacles: &[(Point, f64)],
    terrain: Terrain,
) -> Option<Chemin> {
    let dangers: Vec<(Point, f64)> = obstacles
        .iter()
        .copied()
        .filter(|&(d, r)| distance(d, depart) > r && distance(d, arrivee) > r)
        .collect();
    // Partie d'une case que la saison ou la marée a fermée : on rejoint d'abord la terre la plus proche.
    if !praticable(depart, terrain) {
        let terre = plus_proche_praticable(depart, terrain)?;
        let saut = distance(depart, terre);
        let brut = case_par_case(terre, arrivee, &dangers, terrain)?;
        let mut chemin = vec![[depart[0], depart[1], 0.0]];
        chemin.extend(
            lisser(&brut, &dangers, terrain)
                .into_iter()
                .map(|[x, y, c]| [x, y, c + saut]),
        );
        return Some(chemin);
    }
    let brut = case_par_case(depart, arrivee, &dangers, terrain)?;
    Some(lisser(&brut, &dangers, terrain))
}

/// Le chemin par les airs (D637) : tout droit, au plus court (la planète fait le tour), en
/// contournant seulement les obstacles donnés (la horde, le cyclone) par un point de passage à
/// côté de chacun. Toujours possible : l'eau et le relief ne comptent pas.
pub fn voler(depart: Point, arrivee: Point, obstacles: &[(Point, f64)]) -> Chemin {
    let (l, h) = taille();
    // L'arrivée déroulée du côté le plus proche du départ.
    let proche = |a: f64, b: f64, taille: f64| {
        let e = (b - a).rem_euclid(taille);
        if e > taille / 2.0 {
            a + e - taille
        } else {
            a + e
        }
    };
    let bout = [
        proche(depart[0], arrivee[0], l),
        proche(depart[1], arrivee[1], h),
    ];
    let genants: Vec<(Point, f64)> = obstacles
        .iter()
        .copied()
        .filter(|&(c, r)| distance(c, depart) > r && distance(c, arrivee) > r)
        .collect();
    let mut points = vec![depart];
    contourner(depart, bout, &genants, 4, &mut points);
    let mut chemin: Chemin = Vec::with_capacity(points.len());
    let mut cout = 0.0;
    for (rang, p) in points.iter().enumerate() {
        if rang > 0 {
            let a = points[rang - 1];
            cout += ((p[0] - a[0]).powi(2) + (p[1] - a[1]).powi(2)).sqrt();
        }
        chemin.push([p[0], p[1], cout]);
    }
    if chemin.len() == 1 {
        chemin.push([bout[0], bout[1], 0.0]);
    }
    chemin
}

/// Ajoute les points de `a` (exclu) à `b` (inclus), en passant à côté du premier obstacle coupé.
fn contourner(a: Point, b: Point, obstacles: &[(Point, f64)], reste: u8, points: &mut Vec<Point>) {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let long2 = dx * dx + dy * dy;
    // Le premier obstacle que coupe le segment, avec le point du segment le plus proche de lui.
    let coupe = obstacles
        .iter()
        .filter_map(|&(c, r)| {
            // Le centre, ramené au tour de la planète le plus proche du segment.
            let (l, h) = taille();
            let centre = [
                a[0] + dx / 2.0 + ((c[0] - a[0] - dx / 2.0 + l / 2.0).rem_euclid(l) - l / 2.0),
                a[1] + dy / 2.0 + ((c[1] - a[1] - dy / 2.0 + h / 2.0).rem_euclid(h) - h / 2.0),
            ];
            let t = if long2 > 0.0 {
                (((centre[0] - a[0]) * dx + (centre[1] - a[1]) * dy) / long2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let p = [a[0] + dx * t, a[1] + dy * t];
            let ecart = ((p[0] - centre[0]).powi(2) + (p[1] - centre[1]).powi(2)).sqrt();
            (ecart < r).then_some((t, centre, r, p, ecart))
        })
        .min_by(|x, y| x.0.total_cmp(&y.0));
    let Some((_, centre, r, p, ecart)) = coupe.filter(|_| reste > 0) else {
        points.push(b);
        return;
    };
    // Le côté de l'obstacle où passe déjà la ligne (ou la gauche, si elle passe en plein centre).
    let (ux, uy) = if ecart > 1e-6 {
        ((p[0] - centre[0]) / ecart, (p[1] - centre[1]) / ecart)
    } else {
        let n = long2.sqrt().max(1e-6);
        (-dy / n, dx / n)
    };
    let marge = r * 1.25 + 5.0;
    let passage = [centre[0] + ux * marge, centre[1] + uy * marge];
    contourner(a, passage, obstacles, reste - 1, points);
    contourner(passage, b, obstacles, reste - 1, points);
}

/// La taille de la carte, en unités.
pub fn taille() -> (f64, f64) {
    (f64::from(LARGEUR) * CASE_U, f64::from(HAUTEUR) * CASE_U)
}

/// Remplace les zigzags d'une case à l'autre par des lignes droites, là où le terrain est normal.
fn lisser(brut: &Chemin, dangers: &[(Point, f64)], terrain: Terrain) -> Chemin {
    let droite = |a: [f64; 3], b: [f64; 3]| {
        let (x, y) = (b[0] - a[0], b[1] - a[1]);
        let longueur = (x * x + y * y).sqrt();
        let pas = (longueur / 2.5).ceil() as u32;
        let libre = (0..=pas).all(|k| {
            let part = f64::from(k) / f64::from(pas.max(1));
            let p = [a[0] + x * part, a[1] + y * part];
            let (cx, cy) = case_de(p);
            grille(terrain)[numero(cx, cy)] == 2 && dangers.iter().all(|&(d, r)| distance(d, p) > r)
        });
        libre.then_some(longueur)
    };
    let mut lisse: Chemin = vec![brut[0]];
    let mut ici = 0;
    while ici + 1 < brut.len() {
        let depuis = lisse[lisse.len() - 1][2];
        let (la, longueur) = (ici + 2..brut.len())
            .rev()
            .find_map(|la| Some((la, droite(brut[ici], brut[la])?)))
            .unwrap_or((ici + 1, brut[ici + 1][2] - brut[ici][2]));
        lisse.push([brut[la][0], brut[la][1], depuis + longueur]);
        ici = la;
    }
    lisse
}

fn case_par_case(
    depart: Point,
    arrivee: Point,
    dangers: &[(Point, f64)],
    terrain: Terrain,
) -> Option<Chemin> {
    let grille = grille(terrain);
    if !praticable(depart, terrain) || !praticable(arrivee, terrain) {
        return None;
    }
    let passe = |x: i32, y: i32| {
        let centre = [
            (f64::from(x.rem_euclid(LARGEUR)) + 0.5) * CASE_U,
            (f64::from(y.rem_euclid(HAUTEUR)) + 0.5) * CASE_U,
        ];
        grille[numero(x, y)] > 0 && dangers.iter().all(|&(d, r)| distance(d, centre) > r)
    };
    let (dx, dy) = case_de(depart);
    let (ax, ay) = case_de(arrivee);
    let but = numero(ax, ay);
    // Le moins que le reste du chemin puisse coûter.
    let reste = |x: i32, y: i32| {
        let ex = (x.rem_euclid(LARGEUR) - ax).abs();
        let ey = (y.rem_euclid(HAUTEUR) - ay).abs();
        let ex = ex.min(LARGEUR - ex) as u32;
        let ey = ey.min(HAUTEUR - ey) as u32;
        4 * (DROIT * ex.abs_diff(ey) + DIAGONALE * ex.min(ey))
    };

    let mut couts = vec![u32::MAX; grille.len()];
    let mut venu_de = vec![u8::MAX; grille.len()];
    let mut file = BinaryHeap::new();
    couts[numero(dx, dy)] = 0;
    file.push(Reverse((reste(dx, dy), numero(dx, dy))));
    while let Some(Reverse((estime, ici))) = file.pop() {
        if ici == but {
            break;
        }
        let (x, y) = (ici as i32 % LARGEUR, ici as i32 / LARGEUR);
        let cout = couts[ici];
        if estime > cout + reste(x, y) {
            continue;
        }
        for (rang, (px, py)) in PAS.into_iter().enumerate() {
            let (vx, vy) = (x + px, y + py);
            if !passe(vx, vy) {
                continue;
            }
            // Une diagonale ne coupe pas le coin d'une case infranchissable.
            let diagonale = px != 0 && py != 0;
            if diagonale && (!passe(x + px, y) || !passe(x, y + py)) {
                continue;
            }
            let la = numero(vx, vy);
            let pas = if diagonale { DIAGONALE } else { DROIT };
            let nouveau = cout + pas * u32::from(grille[ici] + grille[la]);
            if nouveau < couts[la] {
                couts[la] = nouveau;
                venu_de[la] = rang as u8;
                file.push(Reverse((nouveau + reste(vx, vy), la)));
            }
        }
    }
    if couts[but] == u32::MAX {
        return None;
    }

    // On remonte de l'arrivée au départ, puis on déroule dans l'autre sens.
    let mut pas = Vec::new();
    let (mut x, mut y) = (ax, ay);
    while (x, y) != (dx, dy) {
        let (px, py) = PAS[venu_de[numero(x, y)] as usize];
        pas.push((px, py, couts[numero(x, y)]));
        (x, y) = ((x - px).rem_euclid(LARGEUR), (y - py).rem_euclid(HAUTEUR));
    }
    pas.reverse();
    let mut chemin: Chemin = vec![[depart[0], depart[1], 0.0]];
    let (mut x, mut y) = (dx, dy);
    for (rang, &(px, py, cout)) in pas.iter().enumerate() {
        (x, y) = (x + px, y + py);
        let cout_u = f64::from(cout) / COUT_PAR_U;
        if rang + 1 == pas.len() {
            // Le dernier point est exactement la destination (déroulée au-delà du bord s'il le faut).
            let bout = ramener(arrivee);
            let tour = |c: i32, taille: i32| f64::from(c.div_euclid(taille) * taille) * CASE_U;
            chemin.push([
                bout[0] + tour(x, LARGEUR),
                bout[1] + tour(y, HAUTEUR),
                cout_u,
            ]);
            break;
        }
        // Même direction, même allure : pas besoin d'un point de plus.
        let suivant = pas[rang + 1];
        let avant = if rang == 0 { 0 } else { pas[rang - 1].2 };
        // (Sauf au départ et à l'arrivée, qui ne sont pas au milieu de leur case.)
        let bout = rang == 0 || rang + 2 == pas.len();
        if !bout && (suivant.0, suivant.1) == (px, py) && suivant.2 - cout == cout - avant {
            continue;
        }
        chemin.push([
            (f64::from(x) + 0.5) * CASE_U,
            (f64::from(y) + 0.5) * CASE_U,
            cout_u,
        ]);
    }
    if chemin.len() == 1 {
        // Départ et arrivée dans la même case.
        let fin = ramener(arrivee);
        chemin.push([fin[0], fin[1], distance(depart, arrivee)]);
    }
    Some(chemin)
}

/// Longueur du chemin, en unités de terrain normal.
pub fn longueur(chemin: &Chemin) -> f64 {
    chemin.last().map_or(0.0, |p| p[2])
}

/// Où l'on est après avoir parcouru `cout` unités du chemin.
pub fn point_a(chemin: &Chemin, cout: f64) -> Point {
    let Some(&dernier) = chemin.last() else {
        return [0.0, 0.0];
    };
    for deux in chemin.windows(2) {
        let (a, b) = (deux[0], deux[1]);
        if cout < b[2] {
            let part = ((cout - a[2]) / (b[2] - a[2])).max(0.0);
            return ramener([a[0] + (b[0] - a[0]) * part, a[1] + (b[1] - a[1]) * part]);
        }
    }
    ramener([dernier[0], dernier[1]])
}

#[cfg(test)]
mod tests_vol {
    use super::*;

    #[test]
    fn un_drone_vole_tout_droit_et_contourne_le_cyclone() {
        let (l, _) = taille();
        // Tout droit, même au-dessus de la mer.
        let droit = voler([100.0, 100.0], [400.0, 500.0], &[]);
        assert_eq!(droit.len(), 2);
        assert!((longueur(&droit) - 500.0).abs() < 1e-6);
        // Au plus court, par le bord de la carte.
        let tour = voler([10.0, 100.0], [l - 10.0, 100.0], &[]);
        assert!((longueur(&tour) - 20.0).abs() < 1e-6);
        // Un obstacle sur la ligne : on passe à côté, sans y entrer.
        let cyclone = ([250.0, 300.0], 40.0);
        let detour = voler([100.0, 100.0], [400.0, 500.0], &[cyclone]);
        assert!(detour.len() > 2);
        assert!(longueur(&detour) > 500.0);
        for k in 0..=200 {
            let p = point_a(&detour, longueur(&detour) * f64::from(k) / 200.0);
            assert!(
                distance(p, cyclone.0) >= cyclone.1 - 1e-6,
                "dans le cyclone en {p:?}"
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;
    use crate::saisons::Saison;

    const ETE: Terrain = Terrain {
        planete: 0,
        saison: Saison::Ete,
        maree: false,
    };
    const PRINTEMPS: Terrain = Terrain {
        planete: 0,
        saison: Saison::Printemps,
        maree: false,
    };
    /// Les huit cartes : chaque saison (D632), à marée basse et haute (D633).
    fn toutes() -> Vec<Terrain> {
        [
            Saison::Printemps,
            Saison::Ete,
            Saison::Automne,
            Saison::Hiver,
        ]
        .into_iter()
        .flat_map(|saison| {
            [false, true].map(|maree| Terrain {
                planete: 0,
                saison,
                maree,
            })
        })
        .collect()
    }

    #[test]
    fn la_grille_est_complete() {
        for s in toutes() {
            assert_eq!(grille(s).len(), (LARGEUR * HAUTEUR) as usize);
        }
    }

    /// Des trajets de référence de la conversation Cartes (`cartes-jeu/teide/essais.json`, été sans marée).
    #[test]
    fn les_trajets_de_reference() {
        const ESSAIS: &[(Point, Point, f64)] = &[
            ([4042.8, 776.0], [962.0, 947.8], 2425.7),
            ([3332.0, 784.2], [568.1, 373.2], 2304.8),
            ([1524.6, 774.4], [1454.1, 2991.9], 970.8),
            ([4617.3, 2152.3], [1095.2, 1331.6], 2699.3),
            ([2124.0, 1202.1], [82.8, 1745.7], 2964.9),
            ([4497.6, 1112.4], [4758.0, 1608.5], 760.1),
            ([2083.0, 1847.3], [2482.2, 2223.0], 690.1),
            ([3404.6, 797.7], [2157.5, 2567.2], 2323.1),
            ([634.5, 1206.3], [3136.0, 497.8], 3082.0),
            ([832.2, 1136.6], [963.0, 485.7], 771.6),
            ([2396.0, 1892.4], [462.5, 1385.2], 2199.2),
            ([1455.1, 876.2], [1953.6, 2026.1], 1472.7),
        ];
        for &(de, vers, attendu) in ESSAIS {
            let chemin = case_par_case(de, vers, &[], ETE).expect("accessible");
            let trouve = longueur(&chemin);
            assert!(
                (trouve - attendu).abs() < 0.5,
                "{trouve} au lieu de {attendu}"
            );
        }
    }

    /// D632 : une flotte restée sur une case que la saison a noyée rejoint la terre la plus proche.
    #[test]
    fn une_flotte_noyee_par_la_saison_repart() {
        let noyee = (0..LARGEUR * HAUTEUR)
            .find(|&i| grille(ETE)[i as usize] > 0 && grille(PRINTEMPS)[i as usize] == 0)
            .expect("une case que le printemps noie");
        let ici = [
            f64::from(noyee % LARGEUR) * CASE_U + 5.0,
            f64::from(noyee / LARGEUR) * CASE_U + 5.0,
        ];
        let base = donnees().carte.base;
        let chemin = chercher(ici, base, &[], 0.0, PRINTEMPS).expect("elle repart");
        assert_eq!([chemin[0][0], chemin[0][1]], ici);
        assert!(chemin[1][2] > 0.0);
    }

    /// D633 : la marée haute ferme des cases et en ouvre d'autres, à chaque saison.
    #[test]
    fn la_maree_ouvre_et_ferme_des_routes() {
        for t in toutes().into_iter().filter(|t| !t.maree) {
            let basse = grille(t);
            let haute = grille(Terrain { maree: true, ..t });
            let fermees = (0..basse.len())
                .filter(|&i| basse[i] > 0 && haute[i] == 0)
                .count();
            let ouvertes = (0..basse.len())
                .filter(|&i| basse[i] == 0 && haute[i] > 0)
                .count();
            assert!(
                fermees > 1000 && ouvertes > 1000,
                "{t:?} {fermees} {ouvertes}"
            );
        }
    }

    #[test]
    fn l_eau_profonde_est_inaccessible() {
        let mer = (0..LARGEUR * HAUTEUR)
            .find(|&i| grille(ETE)[i as usize] == 0)
            .unwrap();
        let mer = [
            f64::from(mer % LARGEUR) * CASE_U + 5.0,
            f64::from(mer / LARGEUR) * CASE_U + 5.0,
        ];
        assert_eq!(chercher(donnees().carte.base, mer, &[], 0.0, ETE), None);
    }

    /// D555 : chaque gisement s'atteint par la terre depuis la base.
    #[test]
    fn les_gisements_s_atteignent_depuis_la_base() {
        let d = donnees();
        // D632 : au printemps et en automne, l'eau en recouvre quelques-uns (9 cas sur la carte de
        // Teide) ; on y revient une autre semaine. En été et en hiver, tous s'atteignent.
        let mut fermes = Vec::new();
        for s in [ETE, Terrain::basse(0, Saison::Hiver)] {
            for g in &d.carte.gisements {
                if chercher(d.carte.base, g.point, &[], 0.0, s).is_none() {
                    fermes.push(format!("{} {s:?}", g.roche));
                }
            }
        }
        assert!(fermes.is_empty(), "{fermes:?}");
    }

    /// D292 : chaque emplacement du lancement est sur la terre ferme et rejoint par la terre sa
    /// Métropole de rattachement ; ceux du premier territoire atteignent aussi les caisses de la
    /// prise en main, qui sont au même endroit pour tout le monde (D583, PROVISOIRE).
    #[test]
    fn les_emplacements_du_lancement_sont_habitables() {
        let d = donnees();
        assert_eq!(d.carte.emplacements.len(), 80);
        let caisses = d.mission(&d.missions.tutoriel).unwrap().retrait;
        let villes: Vec<Point> = d
            .metropole
            .villes
            .iter()
            .map(|v| d.carte.villes[&v.id])
            .collect();
        // D632, D633 : dans les quatre saisons, à marée basse et haute.
        for s in toutes() {
            for e in &d.carte.emplacements {
                assert!(praticable(e.point, s), "{} {s:?}", e.lieu);
                let ville = villes[usize::from(e.metropole) - 1];
                assert!(
                    chercher(e.point, ville, &[], 0.0, s).is_some(),
                    "{} {s:?}",
                    e.lieu
                );
                if e.metropole == 1 {
                    let ok = chercher(e.point, caisses, &[], 0.0, s).is_some();
                    assert!(ok, "{} {s:?}", e.lieu);
                }
            }
        }
        // Les premiers arrivés s'installent dans le territoire de la Métropole 1.
        assert_eq!(
            d.emplacement(d.premier_emplacement_libre(&[]).unwrap())
                .unwrap()
                .metropole,
            1
        );
    }

    #[test]
    fn un_danger_se_contourne() {
        let d = donnees();
        let m = d.mission(&d.missions.tutoriel).unwrap();
        let direct = chercher(m.retrait, m.livraison, &[], 0.0, ETE).unwrap();
        let horde = point_a(&direct, longueur(&direct) * 0.5);
        let rayon = d.flottes.regles.rayon_horde_u;
        let detour = chercher(m.retrait, m.livraison, &[horde], rayon, ETE).unwrap();
        assert!(longueur(&detour) > longueur(&direct));
        for pas in 0..=200 {
            let p = point_a(&detour, longueur(&detour) * f64::from(pas) / 200.0);
            assert!(distance(p, horde) > rayon - 10.0);
        }
    }

    /// D684 : sur Aliare et Celean aussi, chaque emplacement du lancement rejoint sa Métropole dans
    /// les huit états de la carte ; ceux du premier territoire atteignent les caisses de la prise en
    /// main ; les gisements et les lieux des missions s'atteignent depuis la base.
    #[test]
    fn les_autres_planetes_sont_habitables() {
        for planete in ["aliare", "celean"] {
            let d = crate::donnees::donnees_de(planete);
            let r = d.rang_planete();
            assert!(r > 0);
            assert_eq!(d.carte.emplacements.len(), 80, "{planete}");
            let caisses = d.mission(&d.missions.tutoriel).unwrap().retrait;
            let villes: Vec<Point> = d
                .metropole
                .villes
                .iter()
                .map(|v| d.carte.villes[&v.id])
                .collect();
            let terrains: Vec<Terrain> = toutes()
                .into_iter()
                .map(|t| Terrain { planete: r, ..t })
                .collect();
            for &s in &terrains {
                for e in &d.carte.emplacements {
                    assert!(praticable(e.point, s), "{planete} {} {s:?}", e.lieu);
                    let ville = villes[usize::from(e.metropole) - 1];
                    assert!(
                        chercher(e.point, ville, &[], 0.0, s).is_some(),
                        "{planete} {}",
                        e.lieu
                    );
                    if e.metropole == 1 {
                        let ok = chercher(e.point, caisses, &[], 0.0, s).is_some();
                        assert!(ok, "{planete} {} {s:?}", e.lieu);
                    }
                }
            }
            let ete = Terrain::basse(r, Saison::Ete);
            for g in &d.carte.gisements {
                assert!(
                    chercher(d.carte.base, g.point, &[], 0.0, ete).is_some(),
                    "{planete} {}",
                    g.roche
                );
            }
            for m in &d.missions.missions {
                for p in [m.retrait, m.livraison] {
                    let ok = d.carte.ruches.contains(&p)
                        || chercher(d.carte.base, p, &[], 0.0, ete).is_some();
                    assert!(ok, "{planete} {}", m.id);
                }
            }
        }
    }
}
