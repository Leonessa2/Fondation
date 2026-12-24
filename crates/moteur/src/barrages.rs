//! Les barrages de l'État (D299, D1000, D1004 ; D1458, Preda, 21/12 : « il faut mettre les infrastructures Barrage sur la
//! carte, avec leurs conséquences quand ils sont abîmés ») : trois par planète, des infrastructures avec leur fiche.
//!
//! - Seuls des colons d'une autre planète les abîment (D1000) : une flotte en escale, avec une charge de brèche du marché
//!   noir dans sa soute (elle est consommée au départ). Ni les hordes ni les dangers.
//! - Sous `RUPTURE_PCT` % d'état, il cède : son canal et ses cours d'eau montent, les rivières qu'ils rejoignent débordent,
//!   et tous les trajets au sol de la planète roulent sur la carte de crue (`marees::Rupture`, D893, D942).
//! - Il ne se répare pas seul : les colons de la planète lui donnent des plaques ; à 100 %, l'eau redescend. Sinon, la
//!   saison suivante, il est comme neuf (D1000).

#[cfg(not(target_arch = "wasm32"))]
use std::collections::BTreeMap;
use std::sync::OnceLock;

use crate::actions::Refus;
#[cfg(not(target_arch = "wasm32"))]
use crate::donnees::PLANETES;
use crate::donnees::{Donnees, Point};
use crate::etat::EtatBase;
use crate::marees::Rupture;
use crate::superviseurs::{CibleInfra, Coup};

/// `donnees/barrages.toml` : planète → ses barrages.
#[cfg(not(target_arch = "wasm32"))]
fn fichier() -> BTreeMap<String, Vec<Point>> {
    toml::from_str(include_str!("../../../donnees/barrages.toml"))
        .expect("donnees/barrages.toml est invalide")
}

/// Le début de l'identifiant d'un barrage (`barrage_1` à `barrage_3`).
const PREFIXE: &str = "barrage_";
/// La sorte d'un barrage parmi les infrastructures de la carte.
pub const SORTE: &str = "barrage";
/// Sous cet état, le barrage cède. PROVISOIRE.
pub const RUPTURE_PCT: f64 = 50.0;
/// Ce qu'il faut dans la soute pour l'attaquer, et ce que la charge lui ôte en plus du combat. PROVISOIRE.
pub const CHARGE: &str = "charge_breche";
pub const CHARGE_PCT: f64 = 25.0;

pub fn id(numero: u8) -> String {
    format!("{PREFIXE}{numero}")
}

/// Le numéro (1 à 3) du barrage `id` de la planète ; aucun si ce n'en est pas un.
pub fn numero(d: &Donnees, id: &str) -> Option<u8> {
    let n: u8 = id.strip_prefix(PREFIXE)?.parse().ok()?;
    (n >= 1 && usize::from(n) <= points(d).len()).then_some(n)
}

/// Où sont les barrages de la planète : la terre toujours joignable la plus proche de chacun (il est au bord de l'eau).
#[cfg(not(target_arch = "wasm32"))]
pub fn points(d: &Donnees) -> &'static [Point] {
    static PLACES: [OnceLock<Vec<Point>>; PLANETES.len()] =
        [const { OnceLock::new() }; PLANETES.len()];
    PLACES[usize::from(d.rang_planete())].get_or_init(|| {
        let toutes = fichier();
        let terrains = crate::marees::Terrain::toutes(d.rang_planete());
        toutes
            .get(&d.planete)
            .into_iter()
            .flatten()
            .map(|&p| terre(p, d.carte.capitale, &terrains))
            .collect()
    })
}

/// D1902 : ceux des planètes ouvertes, que la construction cherche une fois pour tous les navigateurs.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn tous() -> Vec<Vec<Point>> {
    crate::donnees::PLANETES_OUVERTES
        .iter()
        .map(|p| points(crate::donnees::donnees_de(p)).to_vec())
        .collect()
}
#[cfg(target_arch = "wasm32")]
pub fn points(d: &Donnees) -> &'static [Point] {
    static PLACES: OnceLock<Vec<Vec<Point>>> = OnceLock::new();
    PLACES
        .get_or_init(|| crate::donnees::prepare(3).expect("les barrages sont prêts"))
        .get(usize::from(d.rang_planete()))
        .map_or(&[], Vec::as_slice)
}

#[cfg(not(target_arch = "wasm32"))]
fn terre(p: Point, capitale: Point, terrains: &[crate::marees::Terrain]) -> Point {
    let (largeur, hauteur) = crate::trajets::taille();
    for r in 0..=30i32 {
        let mut meilleur: Option<(f64, Point)> = None;
        for dx in -r..=r {
            for dy in -r..=r {
                if dx.abs() != r && dy.abs() != r {
                    continue;
                }
                let q = [
                    (p[0] + f64::from(dx) * 10.0).rem_euclid(largeur),
                    (p[1] + f64::from(dy) * 10.0).rem_euclid(hauteur),
                ];
                let ecart = f64::from(dx * dx + dy * dy);
                if meilleur.is_none_or(|(e, _)| ecart < e)
                    && terrains
                        .iter()
                        .all(|t| crate::trajets::relies(q, capitale, *t))
                {
                    meilleur = Some((ecart, q));
                }
            }
        }
        if let Some((_, q)) = meilleur {
            return q;
        }
    }
    p
}

pub fn point(d: &Donnees, id: &str) -> Option<Point> {
    points(d).get(usize::from(numero(d, id)?) - 1).copied()
}

/// Ses coups dans l'ordre, jusqu'à `t`, de la saison de `t` seulement (la saison d'avant ne compte plus).
fn de_la_saison(coups: &[Coup], t: i64) -> Vec<Coup> {
    let fin = crate::saisons::fin_saison(t);
    let mut recus: Vec<Coup> = coups
        .iter()
        .filter(|c| c.instant <= t && crate::saisons::fin_saison(c.instant) == fin)
        .copied()
        .collect();
    recus.sort_by_key(|c| c.instant);
    recus
}

fn apres(pct: f64, c: &Coup) -> f64 {
    match c.soin_pct() {
        Some(p) => (pct + p).min(100.0),
        None if c.desinfecte() => pct,
        None => (pct - c.degats_pct).max(0.0),
    }
}

/// L'état (en %) d'un barrage à l'instant `t`, d'après les coups et les plaques reçus cette saison.
pub fn etat(coups: &[Coup], t: i64) -> f64 {
    de_la_saison(coups, t).iter().fold(100.0, apres)
}

/// Les crues du barrage `numero` d'après ses coups jusqu'à `t` : de l'instant où il cède à celui où il est refait à neuf,
/// ou à la fin de la saison.
pub fn ruptures(numero: u8, coups: &[Coup], t: i64) -> Vec<Rupture> {
    let mut recus: Vec<Coup> = coups.iter().filter(|c| c.instant <= t).copied().collect();
    recus.sort_by_key(|c| c.instant);
    let mut liste: Vec<Rupture> = Vec::new();
    let mut pct = 100.0;
    let mut saison = i64::MIN;
    for c in &recus {
        let fin = crate::saisons::fin_saison(c.instant);
        if fin != saison {
            (pct, saison) = (100.0, fin);
        }
        pct = apres(pct, c);
        let ouverte = liste.last().is_some_and(|r| r.fin > c.instant);
        if pct < RUPTURE_PCT && !ouverte {
            liste.push(Rupture {
                barrage: numero,
                debut: c.instant,
                fin,
            });
        } else if ouverte && pct >= 100.0 - 1e-6 {
            if let Some(r) = liste.last_mut() {
                r.fin = c.instant;
            }
        }
    }
    liste
}

/// La flotte `numero`, en escale sur la planète de `ici`, part attaquer le barrage `id` (D1000 : « bien défendu, il faut un
/// objet spécial du marché noir ») : sa charge de brèche part avec elle. Rend l'arrivée et les points qu'elle lui ôtera.
pub fn attaquer(
    d: &Donnees,
    ici: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    id: &str,
    cible: &CibleInfra,
    maintenant: i64,
) -> Result<(i64, f64), Refus> {
    let place = point(ici, id).ok_or(Refus::DemandeInvalide)?;
    let porte = etat
        .flottes
        .get(numero)
        .and_then(|f| f.soute.get(CHARGE).copied())
        .unwrap_or(0.0);
    if porte < 1.0 {
        return Err(Refus::ChargeRequise);
    }
    let vise = crate::infrastructures::cible(id);
    let (arrivee, degats) =
        crate::infrastructures::attaquer(d, ici, etat, numero, (&vise, place), cible, maintenant)?;
    if let Some(f) = etat.flottes.get_mut(numero) {
        let reste = porte - 1.0;
        if reste < 1e-9 {
            f.soute.remove(CHARGE);
        } else {
            f.soute.insert(CHARGE.to_string(), reste);
        }
    }
    Ok((arrivee, avec_charge(ici, id, degats)))
}

/// Les points ôtés au barrage `id` par une attaque, sa charge de brèche comprise : repoussée sans rien lui faire, la flotte ne
/// la pose pas. Une autre infrastructure : les mêmes points.
pub fn avec_charge(ici: &Donnees, id: &str, degats: f64) -> f64 {
    let pose = if degats > 1e-9 && numero(ici, id).is_some() {
        CHARGE_PCT
    } else {
        0.0
    };
    (degats + pose).min(100.0)
}

/// D1827 : la flotte a fait demi-tour avant le barrage `id` : sa charge de brèche est toujours à bord.
pub fn reprendre_charge(ici: &Donnees, etat: &mut EtatBase, flotte: usize, id: &str) {
    if numero(ici, id).is_none() {
        return;
    }
    if let Some(f) = etat.flottes.get_mut(flotte) {
        *f.soute.entry(CHARGE.to_string()).or_insert(0.0) += 1.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::{donnees_de, PLANETES_OUVERTES};

    const T: i64 = 1_797_206_400;

    fn coup(instant: i64, degats_pct: f64) -> Coup {
        Coup {
            instant,
            degats_pct,
        }
    }

    /// Trois barrages par planète, sur une terre joignable toute l'année, autant que de grilles de crue ; la crue de chacun
    /// change la carte près de lui.
    #[test]
    fn trois_barrages_par_planete() {
        for p in PLANETES_OUVERTES {
            let d = donnees_de(p);
            assert_eq!(points(d).len(), 3, "{p}");
            assert_eq!(crate::trajets::barrages(d.rang_planete()), 3);
            for n in 1..=3u8 {
                let ici = point(d, &id(n)).unwrap();
                for t in crate::marees::Terrain::toutes(d.rang_planete()) {
                    assert!(crate::trajets::relies(ici, d.carte.capitale, t), "{p} {n}");
                }
                assert_eq!(numero(d, &id(n)), Some(n));
            }
            assert_eq!(numero(d, "barrage_4"), None);
            assert_eq!(numero(d, "mine_legere"), None);
        }
    }

    /// Sa crue inonde des cases en toute saison, et jamais aucune tant qu'il tient ; elle passe près de lui.
    #[test]
    fn sa_crue_inonde_la_carte() {
        let d = donnees_de("teide");
        for t in crate::marees::Terrain::toutes(0) {
            assert!(crate::trajets::crue(t).is_empty());
            for n in 1..=3u8 {
                let cases = crate::trajets::crue(crate::marees::Terrain {
                    barrages: 1 << (n - 1),
                    ..t
                });
                let ici = points(d)[usize::from(n) - 1];
                let inondees: Vec<f64> = cases
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| **c != 0)
                    .map(|(i, _)| {
                        let p = [(i % 480) as f64 * 10.0 + 5.0, (i / 480) as f64 * 10.0 + 5.0];
                        crate::trajets::distance(p, ici)
                    })
                    .collect();
                assert!(inondees.len() > 50, "{n} : {}", inondees.len());
                assert!(inondees.iter().any(|e| *e < 120.0), "barrage {n}");
            }
        }
    }

    /// Il cède sous la moitié, reste rompu (il ne se répare pas seul), l'eau redescend quand il est refait ; sinon, à la fin
    /// de la saison.
    #[test]
    fn il_cede_puis_se_refait() {
        let fin = crate::saisons::fin_saison(T);
        let mut c = vec![coup(T, 30.0)];
        assert_eq!(etat(&c, T + 10), 70.0);
        assert!(ruptures(1, &c, T + 10).is_empty());
        c.push(coup(T + 100, 30.0));
        assert_eq!(etat(&c, T + 80_000), 40.0);
        let r = ruptures(2, &c, T + 200);
        assert_eq!(
            (r.len(), r[0].barrage, r[0].debut, r[0].fin),
            (1, 2, T + 100, fin)
        );
        c.push(Coup::soin(T + 300, 40.0));
        assert_eq!(
            ruptures(2, &c, T + 400)[0].fin,
            fin,
            "à 80 %, il fuit encore"
        );
        c.push(Coup::soin(T + 500, 30.0));
        assert_eq!(ruptures(2, &c, T + 600)[0].fin, T + 500);
        assert_eq!(etat(&c, T + 600), 100.0);
        assert_eq!(
            etat(&[coup(T, 90.0)], fin + 1),
            100.0,
            "neuf la saison suivante"
        );
    }
}
