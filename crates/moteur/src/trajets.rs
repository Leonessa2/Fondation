//! Les trajets au sol : le meilleur chemin d'un point à un autre de la carte (D544).
//!
//! La carte officielle (conversation Cartes) est découpée en cases de 10 unités : normales, lentes
//! (montagne, haut-fond : 2,5 fois plus longues) ou infranchissables (eau profonde, marais). La
//! planète fait le tour : sortir d'un côté, c'est rentrer de l'autre. Tout est compté en nombres
//! entiers, pour que le serveur et le navigateur trouvent exactement le même chemin.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::sync::{Mutex, OnceLock, PoisonError};

use crate::donnees::Point;
use crate::marees::Terrain;

/// Les cartes des planètes ouvertes (D684 : Teide, Aliare, Celean), écrites par `outils/grille-carte.mjs` depuis le
/// paquet à 12 états des Cartes (D1013) : les 12 grilles de passage (D299), les ruptures des barrages (D1004), les
/// forêts denses des saisons (D1002).
const PAQUETS: [&[u8]; 3] = [
    include_bytes!("../../../donnees/grilles_teide.bin"),
    include_bytes!("../../../donnees/grilles_aliare.bin"),
    include_bytes!("../../../donnees/grilles_celean.bin"),
];
/// Les neuf autres planètes (pas encore ouvertes aux colons) : seulement pour les tests, pas dans le jeu.
#[cfg(test)]
const AUTRES_PAQUETS: [&[u8]; 9] = [
    include_bytes!("../../../donnees/grilles_jademe.bin"),
    include_bytes!("../../../donnees/grilles_naesepe.bin"),
    include_bytes!("../../../donnees/grilles_meride.bin"),
    include_bytes!("../../../donnees/grilles_thalys.bin"),
    include_bytes!("../../../donnees/grilles_veyra.bin"),
    include_bytes!("../../../donnees/grilles_ossane.bin"),
    include_bytes!("../../../donnees/grilles_aurele.bin"),
    include_bytes!("../../../donnees/grilles_lazuria.bin"),
    include_bytes!("../../../donnees/grilles_opaline.bin"),
];
const LARGEUR: i32 = 480;
const HAUTEUR: i32 = 300;
const CASE_U: f64 = 10.0;
/// Le poids d'une case : normale, lente (×2,5), puis les mêmes dans la forêt dense de la saison, où les troupes au
/// sol vont 0,8 fois moins vite (D1010, PROVISOIRE Q-K127) : leur poids est divisé par 0,8.
const NORMALE: u8 = 8;
const LENTE: u8 = 20;
const NORMALE_FORET: u8 = 10;
const LENTE_FORET: u8 = 25;
/// Coût d'un pas entre deux cases normales (poids 8 chacune), tout droit puis en diagonale (×1,4142).
const DROIT: u32 = 25_000;
const DIAGONALE: u32 = 35_355;
const COUT_PAR_U: f64 = 40_000.0;

/// Un chemin : des points `[x, y, coût depuis le départ]`. Le coût est la distance en unités sur
/// terrain normal. Les points peuvent dépasser les bords de la carte (elle fait le tour).
pub type Chemin = Vec<[f64; 3]>;

/// Le paquet d'une planète, découpé en blocs de suites de cases (format de `outils/grille-carte.mjs`).
struct Paquet {
    /// Les 12 grilles : saison par saison, marée A, mi, B.
    etats: Vec<&'static [u8]>,
    /// Pour chaque barrage, les 12 grilles de rupture (3 = case inchangée).
    ruptures: Vec<Vec<&'static [u8]>>,
    /// Les 4 forêts denses, une par saison.
    forets: Vec<&'static [u8]>,
    /// D1795 : les montagnes (1 un flanc, 2 une haute montagne), en toute saison.
    montagnes: &'static [u8],
}

fn octets(planete: u8) -> &'static [u8] {
    #[cfg(test)]
    if let Some(autre) = usize::from(planete).checked_sub(3) {
        return AUTRES_PAQUETS[autre.min(8)];
    }
    PAQUETS[usize::from(planete).min(2)]
}

fn paquet(planete: u8) -> &'static Paquet {
    static PAQUETS_LUS: [OnceLock<Paquet>; 12] = [const { OnceLock::new() }; 12];
    PAQUETS_LUS[usize::from(planete).min(11)].get_or_init(|| {
        let tout = octets(planete);
        assert!(tout.starts_with(b"FGR1"), "paquet de carte illisible");
        let barrages = usize::from(tout[4]);
        let mut i = 5;
        let mut bloc = || {
            let n = u32::from_le_bytes([tout[i], tout[i + 1], tout[i + 2], tout[i + 3]]) as usize;
            let b = &tout[i + 4..i + 4 + n];
            i += 4 + n;
            b
        };
        let etats = (0..12).map(|_| bloc()).collect();
        let ruptures = (0..barrages)
            .map(|_| (0..12).map(|_| bloc()).collect())
            .collect();
        let forets = (0..4).map(|_| bloc()).collect();
        let montagnes = bloc();
        Paquet {
            etats,
            ruptures,
            forets,
            montagnes,
        }
    })
}

/// Les cases d'un bloc, une valeur par case.
fn decoder(bloc: &[u8]) -> Vec<u8> {
    let mut cases = Vec::with_capacity((LARGEUR * HAUTEUR) as usize);
    let mut i = 0;
    while i < bloc.len() {
        let sorte = bloc[i] >> 6;
        let mut n = usize::from(bloc[i] & 63);
        i += 1;
        if n == 0 {
            n = usize::from(bloc[i]) << 8 | usize::from(bloc[i + 1]);
            i += 2;
        }
        cases.extend(std::iter::repeat_n(sorte, n));
    }
    cases
}

/// Une carte calculée une fois, gardée pour toute la vie du programme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Cle {
    planete: u8,
    etat: usize,
    barrages: u8,
    foret: bool,
}

impl Cle {
    fn de(terrain: Terrain, foret: bool) -> Cle {
        Cle {
            planete: terrain.planete,
            etat: terrain.etat(),
            barrages: terrain.barrages,
            foret,
        }
    }
}

type Cache = OnceLock<Mutex<HashMap<Cle, &'static Vec<u8>>>>;

fn retenir(cache: &'static Cache, cle: Cle, calcul: impl FnOnce() -> Vec<u8>) -> &'static Vec<u8> {
    let table = cache.get_or_init(Default::default);
    if let Some(&deja) = table
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&cle)
    {
        return deja;
    }
    let calcule: &'static Vec<u8> = Box::leak(Box::new(calcul()));
    let mut garde = table.lock().unwrap_or_else(PoisonError::into_inner);
    garde.entry(cle).or_insert(calcule);
    garde[&cle]
}

/// La sorte de chaque case sur cette carte (0 = infranchissable, 1 = normale, 2 = lente) : la grille de l'état
/// courant, puis les grilles de rupture des barrages endommagés (D299, D1005).
fn sortes(terrain: Terrain) -> &'static Vec<u8> {
    static SORTES: Cache = OnceLock::new();
    retenir(&SORTES, Cle::de(terrain, false), || {
        let p = paquet(terrain.planete);
        let mut cases = decoder(p.etats[terrain.etat()]);
        for (n, ruptures) in p.ruptures.iter().enumerate() {
            if terrain.barrages & (1 << n) != 0 {
                for (case, r) in cases.iter_mut().zip(decoder(ruptures[terrain.etat()])) {
                    if r != 3 {
                        *case = r;
                    }
                }
            }
        }
        cases
    })
}

/// La forêt dense de la saison (D1002) : 1 sur les cases qu'elle couvre.
fn foret(terrain: Terrain) -> &'static Vec<u8> {
    static FORETS: Cache = OnceLock::new();
    let cle = Cle {
        planete: terrain.planete,
        etat: terrain.saison.rang(),
        barrages: 0,
        foret: true,
    };
    retenir(&FORETS, cle, || {
        decoder(paquet(terrain.planete).forets[terrain.saison.rang()])
    })
}

/// Le poids de chaque case sur cette carte (0 = infranchissable), forêt dense de la saison comprise si `avec_foret`.
fn poids_de(terrain: Terrain, avec_foret: bool) -> &'static Vec<u8> {
    static POIDS: Cache = OnceLock::new();
    retenir(&POIDS, Cle::de(terrain, avec_foret), || {
        let bois = avec_foret.then(|| foret(terrain));
        sortes(terrain)
            .iter()
            .enumerate()
            .map(|(i, &sorte)| {
                let dense = bois.is_some_and(|b| b[i] == 1);
                match (sorte, dense) {
                    (1, false) => NORMALE,
                    (1, true) => NORMALE_FORET,
                    (2, false) => LENTE,
                    (2, true) => LENTE_FORET,
                    _ => 0,
                }
            })
            .collect()
    })
}

/// Le nombre de barrages de la planète (D1004 : 3).
pub fn barrages(planete: u8) -> u8 {
    u8::try_from(paquet(planete).ruptures.len()).unwrap_or(0)
}

/// Le poids de chaque case pour les troupes au sol (forêt dense comprise).
fn grille(terrain: Terrain) -> &'static Vec<u8> {
    poids_de(terrain, true)
}

/// D1002, D1010 : vrai si `p` est dans la forêt dense de la saison (cachée aux radars au sol, plus lente).
pub fn dans_la_foret(p: Point, terrain: Terrain) -> bool {
    let (x, y) = case_de(p);
    foret(terrain)[numero(x, y)] == 1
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

/// L'écart de `b` à `a` par le plus court chemin (la carte boucle), en u.
pub fn ecart(a: Point, b: Point) -> Point {
    let axe = |a: f64, b: f64, taille: f64| {
        let e = (b - a).rem_euclid(taille);
        if e > taille / 2.0 {
            e - taille
        } else {
            e
        }
    };
    [
        axe(a[0], b[0], f64::from(LARGEUR) * CASE_U),
        axe(a[1], b[1], f64::from(HAUTEUR) * CASE_U),
    ]
}

/// Vrai si un véhicule terrestre peut se trouver là, sur cette carte (saison et marée).
pub fn praticable(p: Point, terrain: Terrain) -> bool {
    let (x, y) = case_de(p);
    sortes(terrain)[numero(x, y)] > 0
}

/// Les terres d'un seul tenant sur cette carte : chaque case praticable porte le numéro de son
/// morceau (de proche en proche, sans diagonale), 0 pour l'eau et la roche. Calculé une fois.
fn morceaux(terrain: Terrain) -> &'static Vec<u32> {
    static MORCEAUX: OnceLock<Mutex<HashMap<Cle, &'static Vec<u32>>>> = OnceLock::new();
    let cle = Cle::de(terrain, false);
    let table = MORCEAUX.get_or_init(Default::default);
    if let Some(&deja) = table
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&cle)
    {
        return deja;
    }
    let calcule: &'static Vec<u32> = Box::leak(Box::new({
        let grille = sortes(terrain);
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
    }));
    let mut garde = table.lock().unwrap_or_else(PoisonError::into_inner);
    garde.entry(cle).or_insert(calcule);
    garde[&cle]
}

/// Vrai si un véhicule au sol peut aller de `a` à `b` sur cette carte (même morceau de terre).
pub fn relies(a: Point, b: Point, terrain: Terrain) -> bool {
    let m = morceaux(terrain);
    let (ax, ay) = case_de(a);
    let (bx, by) = case_de(b);
    let (i, j) = (m[numero(ax, ay)], m[numero(bx, by)]);
    i != 0 && i == j
}

/// D966 : les cases qu'un véhicule au sol peut atteindre en partant de `depuis` (son morceau de terre ; la terre la plus
/// proche s'il est dans l'eau), un octet par case (1 : atteignable), ligne après ligne, `LARGEUR` × `HAUTEUR` ; vide si
/// aucune terre n'est proche. L'écran « Se déplacer » grise le reste.
pub fn cases_atteignables(depuis: Point, terrain: Terrain) -> Vec<u8> {
    let depart = if praticable(depuis, terrain) {
        Some(depuis)
    } else {
        plus_proche_praticable(depuis, terrain)
    };
    let Some(p) = depart else {
        return Vec::new();
    };
    let m = morceaux(terrain);
    let (x, y) = case_de(p);
    let n = m[numero(x, y)];
    m.iter().map(|&k| u8::from(k != 0 && k == n)).collect()
}

/// D1458 : ce que la crue des barrages rompus change à la carte, un octet par case : 0 rien, 1 inondée mais franchissable
/// (lente), 2 fermée ; vide sans barrage rompu.
pub fn crue(terrain: Terrain) -> Vec<u8> {
    if terrain.barrages == 0 {
        return Vec::new();
    }
    let avant = sortes(Terrain {
        barrages: 0,
        ..terrain
    });
    avant
        .iter()
        .zip(sortes(terrain))
        .map(|(a, b)| match (a == b, *b) {
            (true, _) => 0,
            (false, 0) => 2,
            _ => 1,
        })
        .collect()
}

/// Comme [`relies`], en partant et en arrivant à la terre la plus proche quand l'un des deux points est dans l'eau
/// (une couvée née d'un nid, D683).
pub fn atteignable(a: Point, b: Point, terrain: Terrain) -> bool {
    let terre = |p: Point| {
        if praticable(p, terrain) {
            Some(p)
        } else {
            plus_proche_praticable(p, terrain)
        }
    };
    match (terre(a), terre(b)) {
        (Some(a), Some(b)) => relies(a, b, terrain),
        _ => false,
    }
}

/// Le centre de la case praticable la plus proche (à 30 cases au plus) : une flotte que la saison a
/// laissée sur une case devenue infranchissable (l'eau a monté) en repart (D632).
fn plus_proche_praticable(p: Point, terrain: Terrain) -> Option<Point> {
    let (cx, cy) = case_de(p);
    let grille = sortes(terrain);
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
        let brut = case_par_case(terre, arrivee, &dangers, grille(terrain))?;
        let mut chemin = vec![[depart[0], depart[1], 0.0]];
        chemin.extend(
            lisser(&brut, &dangers, terrain)
                .into_iter()
                .map(|[x, y, c]| [x, y, c + saut]),
        );
        return Some(chemin);
    }
    let brut = case_par_case(depart, arrivee, &dangers, grille(terrain))?;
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

/// D1795 : les montagnes d'une planète, une valeur par case.
fn montagnes(planete: u8) -> &'static [u8] {
    static CARTES: [OnceLock<Vec<u8>>; 12] = [const { OnceLock::new() }; 12];
    CARTES[usize::from(planete).min(11)].get_or_init(|| decoder(paquet(planete).montagnes))
}

/// D1795 : cet endroit est une montagne.
pub fn dans_la_montagne(p: Point, planete: u8) -> bool {
    let (x, y) = case_de(p);
    montagnes(planete)[numero(x, y)] > 0
}

/// D1795 : une terre à deux cases au plus de l'eau (une case fermée qui n'est pas une montagne).
pub fn sur_la_rive(p: Point, terrain: Terrain) -> bool {
    let (x, y) = case_de(p);
    let (sol, monts) = (sortes(terrain), montagnes(terrain.planete));
    sol[numero(x, y)] > 0
        && (-2..=2).any(|dy| {
            (-2..=2).any(|dx| {
                let i = numero(x + dx, y + dy);
                sol[i] == 0 && monts[i] == 0
            })
        })
}

/// D1795 (Preda, 27/12 : « les hordes aériennes ne sont pas soumises au problème de déplacement terrestre, il n'y a que les
/// montagnes qui les empêchent d'aller en ligne droite ») : le chemin d'une horde volante. Ni la mer, ni la forêt, ni la marée
/// ne comptent ; elle contourne les montagnes, et n'en franchit une que si elle n'a pas d'autre passage (sa couvée ou sa cible
/// y est).
pub fn survoler(depart: Point, arrivee: Point, planete: u8) -> Chemin {
    static CARTES: [OnceLock<Vec<u8>>; 12] = [const { OnceLock::new() }; 12];
    /// Ce que coûte une case de montagne : elle vaut un détour de quinze cases.
    const SOMMET: u8 = 15 * NORMALE;
    let grille = CARTES[usize::from(planete).min(11)].get_or_init(|| {
        montagnes(planete)
            .iter()
            .map(|&m| if m > 0 { SOMMET } else { NORMALE })
            .collect()
    });
    let Some(brut) = case_par_case(depart, arrivee, &[], grille) else {
        return voler(depart, arrivee, &[]);
    };
    // Tous ses points sont à la même allure : la longueur du chemin est la distance.
    let mut chemin = lisser_sur(&brut, &[], grille);
    let mut cout = 0.0;
    for i in 1..chemin.len() {
        let (a, b) = (chemin[i - 1], chemin[i]);
        cout += ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
        chemin[i][2] = cout;
    }
    chemin
}

/// La taille de la carte, en unités.
pub fn taille() -> (f64, f64) {
    (f64::from(LARGEUR) * CASE_U, f64::from(HAUTEUR) * CASE_U)
}

/// Remplace les zigzags d'une case à l'autre par des lignes droites, là où le terrain est normal.
fn lisser(brut: &Chemin, dangers: &[(Point, f64)], terrain: Terrain) -> Chemin {
    lisser_sur(brut, dangers, grille(terrain))
}

fn lisser_sur(brut: &Chemin, dangers: &[(Point, f64)], grille: &[u8]) -> Chemin {
    let droite = |a: [f64; 3], b: [f64; 3]| {
        let (x, y) = (b[0] - a[0], b[1] - a[1]);
        let longueur = (x * x + y * y).sqrt();
        let pas = (longueur / 2.5).ceil() as u32;
        let libre = (0..=pas).all(|k| {
            let part = f64::from(k) / f64::from(pas.max(1));
            let p = [a[0] + x * part, a[1] + y * part];
            let (cx, cy) = case_de(p);
            grille[numero(cx, cy)] == NORMALE && dangers.iter().all(|&(d, r)| distance(d, p) > r)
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
    grille: &[u8],
) -> Option<Chemin> {
    let ouverte = |p: Point| {
        let (x, y) = case_de(p);
        grille[numero(x, y)] > 0
    };
    if !ouverte(depart) || !ouverte(arrivee) {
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
        2 * u32::from(NORMALE) * (DROIT * ex.abs_diff(ey) + DIAGONALE * ex.min(ey))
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
            let nouveau = cout + pas * (u32::from(grille[ici]) + u32::from(grille[la]));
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
/// D2092 : d'où l'on débouche au bout de ce chemin : le point où il en reste encore deux kilomètres.
pub fn venue(chemin: &Chemin) -> Option<Point> {
    const RESTE: f64 = 20.0;
    let fin = chemin.last()?;
    let loin = |p: &[f64; 3]| (p[0] - fin[0]).hypot(p[1] - fin[1]);
    let i = chemin.iter().rposition(|p| loin(p) >= RESTE);
    let Some(i) = i.filter(|i| i + 1 < chemin.len()) else {
        return chemin
            .first()
            .filter(|p| loin(p) > 1e-6)
            .map(|p| [p[0], p[1]]);
    };
    // Entre ce point et le suivant, là où il reste juste cette distance.
    let (a, b) = (chemin[i], chemin[i + 1]);
    let k = ((loin(&a) - RESTE) / (loin(&a) - loin(&b)).max(1e-9)).clamp(0.0, 1.0);
    Some([a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k])
}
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

    /// D1795 : une horde volante va tout droit par-dessus la mer, et contourne les montagnes ; partie d'un sommet, elle en
    /// redescend.
    #[test]
    fn une_horde_volante_ne_craint_que_les_montagnes() {
        let traverse = |c: &Chemin, planete: u8| {
            (0..=400)
                .filter(|k| {
                    let p = point_a(c, longueur(c) * f64::from(*k) / 400.0);
                    dans_la_montagne(p, planete)
                })
                .count()
        };
        let mut droits = 0;
        let mut detours = 0;
        for planete in 0..3 {
            for (de, vers) in [
                ([300.0, 400.0], [1_900.0, 2_300.0]),
                ([4_500.0, 200.0], [600.0, 2_700.0]),
                ([2_400.0, 300.0], [2_500.0, 1_700.0]),
                ([1_200.0, 2_800.0], [3_900.0, 1_000.0]),
            ] {
                let tout_droit = voler(de, vers, &[]);
                let c = survoler(de, vers, planete);
                assert!(longueur(&c) >= longueur(&tout_droit) - 1.0);
                assert!(longueur(&c) < 1.6 * longueur(&tout_droit) + 100.0);
                if traverse(&tout_droit, planete) == 0 {
                    assert!(longueur(&c) < longueur(&tout_droit) + 1.0);
                    droits += 1;
                } else {
                    assert!(traverse(&c, planete) <= traverse(&tout_droit, planete));
                    detours += 1;
                }
                let bout = point_a(&c, longueur(&c));
                assert!(distance(bout, vers) < 1.0, "{bout:?} {vers:?}");
            }
        }
        assert!(detours > 0, "{droits} tout droit, {detours} détours");
    }
    use std::collections::BTreeMap;

    use crate::donnees::{donnees, PLANETES};
    use crate::marees::Maree;
    use crate::saisons::Saison;

    const ETE: Terrain = Terrain {
        planete: 0,
        saison: Saison::Ete,
        maree: Maree::Mi,
        barrages: 0,
    };
    const PRINTEMPS: Terrain = Terrain {
        planete: 0,
        saison: Saison::Printemps,
        maree: Maree::Mi,
        barrages: 0,
    };
    /// Les 12 cartes de Teide : chaque saison (D632), à chaque temps de la marée (D299).
    fn toutes() -> Vec<Terrain> {
        Terrain::toutes(0)
    }

    fn rang(planete: &str) -> u8 {
        PLANETES.iter().position(|&p| p == planete).unwrap() as u8
    }

    /// D1013 : les paquets des 12 planètes se lisent en entier : 12 grilles, 3 barrages, 4 forêts.
    /// D966 : les cases atteignables sont celles du morceau de terre du départ, et rien d'autre.
    #[test]
    fn les_cases_atteignables_suivent_les_morceaux() {
        let grille = sortes(ETE);
        let depart = (0..grille.len())
            .find(|&i| grille[i] > 0)
            .map(|i| {
                let (x, y) = ((i as i32) % LARGEUR, (i as i32) / LARGEUR);
                [f64::from(x) * CASE_U + 5.0, f64::from(y) * CASE_U + 5.0]
            })
            .unwrap();
        let cases = cases_atteignables(depart, ETE);
        assert_eq!(cases.len(), (LARGEUR * HAUTEUR) as usize);
        assert_eq!(cases[numero(case_de(depart).0, case_de(depart).1)], 1);
        for (i, &c) in cases.iter().enumerate() {
            if grille[i] == 0 {
                assert_eq!(c, 0, "eau atteignable en {i}");
            }
        }
        let ailleurs = (0..grille.len()).find(|&i| grille[i] > 0 && cases[i] == 0);
        if let Some(i) = ailleurs {
            let p = [
                f64::from((i as i32) % LARGEUR) * CASE_U + 5.0,
                f64::from((i as i32) / LARGEUR) * CASE_U + 5.0,
            ];
            assert!(!relies(depart, p, ETE));
        }
    }

    #[test]
    fn les_paquets_sont_complets() {
        let n = (LARGEUR * HAUTEUR) as usize;
        for planete in 0..12 {
            let p = paquet(planete);
            assert_eq!(p.etats.len(), 12);
            assert_eq!(p.ruptures.len(), 3, "{}", PLANETES[usize::from(planete)]);
            assert_eq!(p.forets.len(), 4);
            for bloc in p
                .etats
                .iter()
                .chain(p.ruptures.iter().flatten())
                .chain(&p.forets)
            {
                assert_eq!(decoder(bloc).len(), n);
            }
        }
        for s in toutes() {
            assert_eq!(grille(s).len(), n);
        }
    }

    /// D1013 : les 100 trajets de référence de chaque planète (`cartes-jeu/<planète>/essais.json`, copiés par
    /// `outils/grille-carte.mjs` dans `donnees/essais_cartes.json`), calculés par les Cartes sur les grilles sans la
    /// forêt : le jeu trouve les mêmes coûts.
    #[test]
    fn les_trajets_de_reference() {
        /// L'état (`printemps_mi`…), le départ, l'arrivée, la longueur attendue.
        type Essai = (String, f64, f64, f64, f64, f64);
        let essais: BTreeMap<String, Vec<Essai>> =
            serde_json::from_str(include_str!("../../../donnees/essais_cartes.json")).unwrap();
        assert_eq!(essais.len(), 12);
        for (planete, liste) in &essais {
            assert_eq!(liste.len(), 100, "{planete}");
            for (etat, x1, y1, x2, y2, attendu) in liste {
                let (saison, maree) = etat.split_once('_').unwrap();
                let saison = Saison::TOUTES
                    .into_iter()
                    .find(|s| format!("{s:?}").to_lowercase() == saison)
                    .unwrap();
                let maree = match maree {
                    "A" => Maree::A,
                    "B" => Maree::B,
                    _ => Maree::Mi,
                };
                let terrain = Terrain {
                    planete: rang(planete),
                    saison,
                    maree,
                    barrages: 0,
                };
                let chemin = case_par_case([*x1, *y1], [*x2, *y2], &[], poids_de(terrain, false))
                    .unwrap_or_else(|| panic!("{planete} {etat} : inaccessible"));
                let trouve = longueur(&chemin);
                assert!(
                    (trouve - attendu).abs() < 0.5,
                    "{planete} {etat} : {trouve} au lieu de {attendu}"
                );
            }
        }
    }

    /// D1002, D1010 : la forêt dense de la saison ralentit les troupes au sol (vitesse × 0,8) ; elle change
    /// à chaque saison.
    #[test]
    fn la_foret_dense_ralentit() {
        let bois = foret(ETE);
        let i = (0..bois.len())
            .find(|&i| bois[i] == 1 && sortes(ETE)[i] == 1)
            .expect("une forêt d'été sur terrain normal");
        let p = [
            f64::from(i as i32 % LARGEUR) * CASE_U + 5.0,
            f64::from(i as i32 / LARGEUR) * CASE_U + 5.0,
        ];
        assert!(dans_la_foret(p, ETE));
        assert_eq!(grille(ETE)[i], NORMALE_FORET);
        assert_eq!(poids_de(ETE, false)[i], NORMALE);
        assert!((f64::from(NORMALE) / f64::from(NORMALE_FORET) - 0.8).abs() < 1e-9);
        assert!((f64::from(LENTE) / f64::from(LENTE_FORET) - 0.8).abs() < 1e-9);
        assert_ne!(foret(ETE), foret(PRINTEMPS));
        // Un pas dans la forêt coûte 1,25 fois plus.
        let voisin = [p[0] + 10.0, p[1]];
        if bois[numero(case_de(voisin).0, case_de(voisin).1)] == 1 && praticable(voisin, ETE) {
            let c = case_par_case(p, voisin, &[], grille(ETE)).unwrap();
            assert!((longueur(&c) - 12.5).abs() < 1e-6);
        }
    }

    /// D299, D1004 : un barrage endommagé remplace la carte de l'état courant, case par case, par sa grille de
    /// rupture ; les autres cases ne changent pas. Deux barrages : les deux ruptures.
    #[test]
    fn un_barrage_rompu_change_la_carte() {
        for t in toutes() {
            let intacte = sortes(t);
            let mut changees = Vec::new();
            for n in 0..3 {
                let rompue = sortes(Terrain {
                    barrages: 1 << n,
                    ..t
                });
                let diff: Vec<usize> = (0..intacte.len())
                    .filter(|&i| intacte[i] != rompue[i])
                    .collect();
                assert!(!diff.is_empty(), "{t:?} barrage {}", n + 1);
                changees.push(diff);
            }
            let deux = sortes(Terrain {
                barrages: 0b011,
                ..t
            });
            for &i in changees[0].iter().chain(&changees[1]) {
                assert_ne!(deux[i], intacte[i]);
            }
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

    /// D298, D299 : d'une marée haute à l'autre (A et B), des cases ferment et d'autres ouvrent, à chaque saison.
    #[test]
    fn la_maree_ouvre_et_ferme_des_routes() {
        for saison in Saison::TOUTES {
            let a = sortes(Terrain {
                maree: Maree::A,
                ..Terrain::mi(0, saison)
            });
            let b = sortes(Terrain {
                maree: Maree::B,
                ..Terrain::mi(0, saison)
            });
            let fermees = (0..a.len()).filter(|&i| a[i] > 0 && b[i] == 0).count();
            let ouvertes = (0..a.len()).filter(|&i| a[i] == 0 && b[i] > 0).count();
            assert!(
                fermees > 1000 && ouvertes > 1000,
                "{saison:?} {fermees} {ouvertes}"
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
        // La prise en main se joue à l'équilibre de la marée (D299).
        for saison in Saison::TOUTES {
            let s = Terrain::mi(0, saison);
            for e in d.carte.emplacements.iter().filter(|e| e.metropole == 1) {
                assert!(relies(e.point, caisses, s), "{} {s:?}", e.lieu);
            }
        }
        // Les 12 états (D299) : chacun rejoint sa Métropole par la terre.
        for s in toutes() {
            for e in &d.carte.emplacements {
                assert!(praticable(e.point, s), "{} {s:?}", e.lieu);
                let ville = villes[usize::from(e.metropole) - 1];
                assert!(relies(e.point, ville, s), "{} {s:?}", e.lieu);
            }
        }
        let e = &d.carte.emplacements[0];
        let ville = villes[usize::from(e.metropole) - 1];
        assert!(chercher(e.point, ville, &[], 0.0, ETE).is_some());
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

    /// D1012, D1013 : sur les 12 planètes, chaque emplacement du lancement, la Capitale et les bastions sont sur la
    /// terre reliée à leur Métropole dans les 12 états, et encore quand un barrage cède.
    #[test]
    fn les_douze_planetes_sont_habitables() {
        for planete in PLANETES {
            let carte = crate::donnees::carte_de(planete);
            assert_eq!(carte.emplacements.len(), 80, "{planete}");
            let villes: Vec<Point> = carte.villes.values().copied().collect();
            assert_eq!(villes.len(), 3, "{planete}");
            let r = rang(planete);
            for t in Terrain::toutes(r) {
                for barrages in [0, 1, 2, 4] {
                    let s = Terrain { barrages, ..t };
                    let premiere = villes[0];
                    for &v in villes.iter().chain([&carte.capitale]) {
                        assert!(relies(v, premiere, s), "{planete} {s:?} ville {v:?}");
                    }
                    for e in &carte.emplacements {
                        assert!(relies(e.point, premiere, s), "{planete} {} {s:?}", e.lieu);
                    }
                }
            }
        }
    }

    /// D684 : sur Aliare et Celean aussi, ceux du premier territoire atteignent les caisses de la prise
    /// en main ; les gisements et les lieux des missions s'atteignent depuis la base.
    #[test]
    fn les_autres_planetes_sont_habitables() {
        for planete in ["aliare", "celean"] {
            let d = crate::donnees::donnees_de(planete);
            let r = d.rang_planete();
            assert!(r > 0);
            assert_eq!(d.carte.emplacements.len(), 80, "{planete}");
            let caisses = d.mission(&d.missions.tutoriel).unwrap().retrait;
            for saison in Saison::TOUTES {
                let s = Terrain::mi(r, saison);
                for e in d.carte.emplacements.iter().filter(|e| e.metropole == 1) {
                    assert!(relies(e.point, caisses, s), "{planete} {} {s:?}", e.lieu);
                }
            }
            let ete = Terrain::mi(r, Saison::Ete);
            for m in &crate::missions::toutes(d, &crate::etat::EtatBase::neuve_avec(d, 0), 0) {
                for p in [m.retrait, m.livraison] {
                    let ok = d.carte.ruches.contains(&p)
                        || chercher(d.carte.base, p, &[], 0.0, ete).is_some();
                    assert!(ok, "{planete} {}", m.id);
                }
            }
        }
    }
}
