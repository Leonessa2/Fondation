//! D1844 (Preda, 24/12 : « une flotte ne peut pas envoyer de missiles ; les missiles Raider doivent être envoyés depuis le
//! bâtiment lance-missiles ») : une salve en vol. Elle part du Lance-missiles de la colonie, prend un emplacement de flotte
//! jusqu'à son arrivée, et ne se commande plus une fois lancée.
//! - Longue distance, au Raider : par l'hyperespace jusqu'à une autre planète, puis au-dessus de sa surface jusqu'à la cible
//!   (une colonie, une structure de l'État) ; ou droit sur une couvée de sa planète.
//! - D1845, courte distance, au Support : sur sa planète seulement, plus rapide ; elle va à la rencontre de missiles, d'une
//!   flotte ennemie ou d'une horde qui arrivent.
//!
//! Le serveur tient les salves en vol et joue leur arrivée (`frappes.rs` pour la longue distance).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::combat::Hasard;
use crate::donnees::{Donnees, Point};
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::flottes::{tirage, Flotte};
use crate::frappes;
use crate::missiles::colonie;
use crate::trajets;
use crate::types::{IdBatiment, Ligue};

/// `metiers.toml [raider.vol]`. PROVISOIRE (Q-K358) : tous les chiffres.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesVol {
    /// Son temps en hyperespace, en part du saut d'une flotte au même moment.
    pub saut_part: f64,
    /// À quelle distance de sa cible elle entre sur la planète (unités), et à quelle vitesse elle la survole.
    pub approche_u: f64,
    pub vitesse_u_s: f64,
}

/// `metiers.toml [support.tir]`. PROVISOIRE (Q-K358) : tous les chiffres.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesTirCourt {
    pub vitesse_u_s: f64,
    /// Sa portée au niveau 0 du Lance-missiles, et ce qu'un niveau y ajoute (unités).
    pub portee_u: f64,
    pub portee_par_niveau_u: f64,
    /// La part de ses points de dégâts qu'encaisse un véhicule d'une flotte en route (0 à 1).
    pub flotte_part: f64,
    /// Contre une horde, un missile en abat plusieurs : ses points de dégâts comptent tant de fois.
    pub souffle: f64,
    /// Ce que la ligue Support paie par missile ennemi abattu, selon sa génération (TX).
    #[ts(type = "Array<number>")]
    pub prime_missile_tx: Vec<i64>,
}

/// Ce que vise une salve courte distance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum ContreTir {
    Missiles,
    Flotte,
    Horde,
}

/// Une salve en vol, dans l'emplacement de flotte qu'elle occupe.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "TirEnVol")]
pub struct Tir {
    /// Son numéro (tenu par le serveur).
    #[ts(type = "number")]
    pub id: i64,
    /// Courte distance (D1845) ; sinon longue.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<bool>", optional)]
    pub courte: bool,
    /// La planète où elle arrive, et ce qu'elle vise : le nom d'une colonie, l'identifiant d'une structure, une couvée
    /// (`couvee:12`), le nom d'un pillard, ou rien (une horde).
    pub planete: String,
    pub cible: String,
    pub generation: u8,
    pub nombre: usize,
    #[ts(type = "number")]
    pub depart: i64,
    /// L'heure où elle entre sur la planète visée. Avant : en hyperespace ; une courte distance : encore sur sa rampe.
    #[ts(type = "number")]
    pub entree: i64,
    #[ts(type = "number")]
    pub arrivee: i64,
    /// D'où elle vient sur cette planète, et où elle frappe.
    #[ts(type = "[number, number]")]
    pub depuis: Point,
    #[ts(type = "[number, number]")]
    pub point: Point,
}

impl Tir {
    /// Où elle est sur la planète ; rien avant qu'elle y entre.
    pub fn position(&self, instant: i64) -> Option<Point> {
        (instant >= self.entree).then(|| {
            position(
                self.depuis,
                self.point,
                (self.entree, self.arrivee),
                instant,
            )
        })
    }
}

/// Où est une salve partie de `depuis` à `entree`, attendue à `point` à `arrivee`.
pub fn position(depuis: Point, point: Point, (entree, arrivee): (i64, i64), instant: i64) -> Point {
    let part = (instant - entree) as f64 / (arrivee - entree).max(1) as f64;
    let e = trajets::ecart(depuis, point);
    let part = part.clamp(0.0, 1.0);
    trajets::ramener([depuis[0] + e[0] * part, depuis[1] + e[1] * part])
}

/// Les missiles d'une salve, au niveau du Lance-missiles : les mêmes pour les deux portées.
pub fn par_salve(d: &Donnees, etat: &EtatBase) -> usize {
    frappes::missiles_par_salve(d, etat)
}

/// La portée des missiles courte distance (unités).
pub fn portee_u(d: &Donnees, etat: &EtatBase) -> f64 {
    let r = &d.metiers.support.tir;
    r.portee_u + r.portee_par_niveau_u * f64::from(etat.niveau(IdBatiment::LanceMissiles))
}

/// Une salve prête à partir : l'emplacement qu'elle prendra, sa génération et ses missiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Salve {
    pub emplacement: usize,
    pub generation: u8,
    pub nombre: usize,
}

/// Ce qu'il faut pour tirer : la ligue, le Lance-missiles, des missiles de la génération choisie (aucune : la plus haute
/// chargée) et un emplacement de flotte libre.
pub fn preparer(
    d: &Donnees,
    etat: &EtatBase,
    courte: bool,
    generation: Option<u8>,
) -> Result<Salve, Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    let ligue = if courte {
        Ligue::Support
    } else {
        Ligue::Raider
    };
    if etat.ligue != Some(ligue) {
        return Err(Refus::LigueRequise);
    }
    if !etat.connecte(IdBatiment::LanceMissiles) {
        return Err(Refus::LanceMissilesRequis);
    }
    let charges = colonie::de_generation(d, etat, courte, generation);
    let generation = *charges.first().ok_or(Refus::MissileManquant)?;
    let emplacement = (0..crate::fret::emplacements_flottes(d, etat))
        .find(|&k| etat.flottes.get(k).is_none_or(Flotte::libre))
        .ok_or(Refus::AucunEmplacement)?;
    Ok(Salve {
        emplacement,
        generation,
        nombre: charges.len().min(par_salve(d, etat)),
    })
}

/// La salve part : ses missiles quittent le silo, et son emplacement est pris.
pub fn lancer(d: &Donnees, etat: &mut EtatBase, salve: Salve, tir: Tir) {
    colonie::sortir(d, etat, tir.courte, (salve.generation, salve.nombre));
    let base = etat.position(d);
    while etat.flottes.len() <= salve.emplacement {
        etat.flottes.push(Flotte::vide(base));
    }
    etat.flottes[salve.emplacement] = Flotte::vide(base);
    etat.flottes[salve.emplacement].tir = Some(tir);
}

/// Les salves arrivées, ou abattues (`perdue`), rendent leur emplacement.
pub fn liberer(etat: &mut EtatBase, instant: i64, perdue: Option<i64>) {
    for f in &mut etat.flottes {
        if f.tir
            .as_ref()
            .is_some_and(|t| t.arrivee <= instant || Some(t.id) == perdue)
        {
            f.tir = None;
        }
    }
}

/// Le vol d'une salve longue distance vers `point`, sur la planète de `ici` : l'heure où elle y entre, d'où, et l'heure où
/// elle frappe. `graine` : pour que son point d'entrée ne se devine pas.
pub fn trajet(
    d: &Donnees,
    ici: &Donnees,
    base: Point,
    point: Point,
    (instant, graine): (i64, &str),
) -> Result<(i64, Point, i64), Refus> {
    let r = &d.metiers.raider.vol;
    if ici.planete == d.planete {
        // Sur sa planète, elle part droit du silo.
        let vol = trajets::distance(base, point) / r.vitesse_u_s;
        return Ok((instant, base, instant + vol.ceil().max(1.0) as i64));
    }
    let saut = d
        .flottes
        .saut
        .destination(&ici.planete)
        .ok_or(Refus::DemandeInvalide)?;
    let entree = instant + (saut.duree_s(instant) as f64 * r.saut_part).round() as i64;
    let angle = tirage(instant, graine, 7) / 100.0 * 2.0 * std::f64::consts::PI;
    let depuis = trajets::ramener([
        point[0] + r.approche_u * libm::cos(angle),
        point[1] + r.approche_u * libm::sin(angle),
    ]);
    let vol = (r.approche_u / r.vitesse_u_s).ceil() as i64;
    Ok((entree, depuis, entree + vol))
}

/// Où une salve courte distance partie de `base` rejoint une cible : le point et l'heure, le plus tôt possible après
/// `instant` et avant `fin`. `ou` : où est la cible à une heure ; rien tant qu'elle n'est pas sur la planète. Elle part alors
/// à `heure − distance ÷ vitesse`. Aucun : hors de portée, ou trop tard.
pub fn rencontre(
    base: Point,
    (vitesse_u_s, portee_u): (f64, f64),
    (instant, fin): (i64, i64),
    ou: impl Fn(i64) -> Option<Point>,
) -> Option<(Point, i64)> {
    (instant + 1..fin).find_map(|t| {
        let p = ou(t)?;
        let loin = trajets::distance(base, p);
        (loin <= portee_u && loin / vitesse_u_s <= (t - instant) as f64).then_some((p, t))
    })
}

/// L'heure où elle quitte sa rampe pour être au point `p` à l'heure `quand`.
pub fn decollage(base: Point, vitesse_u_s: f64, (p, quand): (Point, i64)) -> i64 {
    quand - (trajets::distance(base, p) / vitesse_u_s).ceil() as i64
}

/// `n` missiles courte distance de génération `g` contre `ennemis` missiles de génération `autre` : combien ils en abattent.
pub fn contre_missiles(
    d: &Donnees,
    (g, n): (u8, usize),
    (autre, ennemis): (u8, usize),
    instant: i64,
) -> usize {
    let mut hasard = Hasard::nouveau(instant, 0xc0de, n);
    let chance = crate::contremesures::chance(d, g, autre);
    let mut abattus = 0;
    for _ in 0..n {
        if abattus < ennemis && hasard.suivant() < chance {
            abattus += 1;
        }
    }
    abattus
}

/// `n` missiles courte distance de génération `g` sur une flotte ennemie : chacun frappe son véhicule le plus solide, sans
/// jamais le mettre hors de combat. Rend les points d'état ôtés.
pub fn contre_flotte(d: &Donnees, (g, n): (u8, usize), flotte: &mut Flotte) -> f64 {
    let mut points = 0.0;
    for _ in 0..n {
        let Some((_, i)) = frappes::plus_solide(d, &[&mut *flotte], false) else {
            break;
        };
        let part = d.metiers.support.tir.flotte_part;
        points += frappes::toucher(d, &mut flotte.vaisseaux[i], g, part);
    }
    points
}

/// `n` missiles courte distance de génération `g` sur une horde : chacun tombe là où elle est la plus nombreuse. Rend ses
/// unités encore debout.
pub fn contre_horde(
    d: &Donnees,
    (g, n): (u8, usize),
    unites: &[(String, usize)],
) -> Vec<(String, usize)> {
    let r = &d.flottes.combat;
    let mut restent = unites.to_vec();
    // Ce qui n'a pas suffi à abattre une unité entière compte pour le missile suivant.
    let mut elan = 0.0;
    for _ in 0..n {
        elan += frappes::puissance(d, g)
            * r.facteur_degats
            * r.puissance_par_point
            * d.metiers.support.tir.souffle;
        while let Some((genre, nombre)) = restent.iter_mut().max_by_key(|x| x.1) {
            let p = crate::combat::profil_essaim(d, genre);
            let part = r.part(r.missiles.attaque, p.armure) * (1.0 - p.blindage);
            let coute = p.pv / part.max(1e-6);
            if *nombre == 0 || elan < coute {
                break;
            }
            elan -= coute;
            *nombre -= 1;
        }
    }
    restent.retain(|(_, n)| *n > 0);
    restent
}

/// Ce que la ligue Support paie pour ces missiles ennemis abattus.
pub fn prime_missiles(d: &Donnees, etat: &EtatBase, (g, abattus): (u8, usize)) -> i64 {
    if !crate::metiers::est(etat, Ligue::Support) {
        return 0;
    }
    let r = &d.metiers.support.tir;
    r.prime_missile_tx
        .get(usize::from(g).saturating_sub(1))
        .copied()
        .unwrap_or(0)
        * abattus as i64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::{donnees, donnees_de};
    use crate::etat::TUTO_FINI;
    use crate::flottes::Vaisseau;

    fn colon(ligue: Ligue, missiles: f64) -> EtatBase {
        let d = donnees();
        let m = &d.flottes.combat.missiles;
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = TUTO_FINI;
        etat.ligue = Some(ligue);
        let objet = match ligue {
            Ligue::Support => &m.courte[0],
            _ => &m.assaut[0],
        };
        if missiles > 0.0 {
            etat.ajouter(&format!("lance_missiles:{objet}"), missiles);
        }
        etat.flottes.clear();
        etat
    }

    fn tir(id: i64, courte: bool, arrivee: i64) -> Tir {
        Tir {
            id,
            courte,
            planete: "aliare".into(),
            cible: "x".into(),
            generation: 1,
            nombre: 4,
            depart: 0,
            entree: arrivee / 2,
            arrivee,
            depuis: [100.0, 100.0],
            point: [200.0, 100.0],
        }
    }

    /// Une salve prend un emplacement de flotte jusqu'à son arrivée ; tous pris, plus rien ne part, et aucune flotte ne se
    /// forme dans le sien.
    #[test]
    fn une_salve_prend_un_emplacement_de_flotte() {
        let d = donnees();
        let mut etat = colon(Ligue::Raider, 40.0);
        let places = crate::fret::emplacements_flottes(d, &etat);
        for k in 0..places {
            let s = preparer(d, &etat, false, None).unwrap();
            assert_eq!((s.emplacement, s.nombre), (k, par_salve(d, &etat)));
            lancer(d, &mut etat, s, tir(k as i64, false, 1000));
        }
        assert_eq!(
            preparer(d, &etat, false, None),
            Err(Refus::AucunEmplacement)
        );
        assert_eq!(
            colonie::arsenal(d, &etat).len(),
            40 - places * par_salve(d, &etat)
        );
        etat.hangar = vec![Vaisseau::d_usine(d, "buggy")];
        let former = crate::actions::Action::FormerFlotte {
            flotte: 0,
            position: 0,
        };
        assert_eq!(
            crate::actions::jouer_avec(d, &mut etat, &former, 10),
            Err(Refus::EmplacementOccupe)
        );
        // Abattue, puis arrivées.
        liberer(&mut etat, 20, Some(0));
        assert_eq!(preparer(d, &etat, false, None).unwrap().emplacement, 0);
        crate::temps::avancer_avec(d, &mut etat, 1000);
        assert!(etat.flottes.iter().all(Flotte::libre));
    }

    /// La longue distance est au Raider, la courte au Support ; sans missile de cette portée, rien ne part.
    #[test]
    fn chaque_ligue_a_sa_portee() {
        let d = donnees();
        assert!(preparer(d, &colon(Ligue::Support, 4.0), true, None).is_ok());
        for (ligue, courte) in [(Ligue::Raider, true), (Ligue::Support, false)] {
            assert_eq!(
                preparer(d, &colon(ligue, 4.0), courte, None),
                Err(Refus::LigueRequise)
            );
        }
        let vide = colon(Ligue::Raider, 0.0);
        assert_eq!(preparer(d, &vide, false, None), Err(Refus::MissileManquant));
        assert_eq!(
            preparer(d, &colon(Ligue::Raider, 4.0), false, Some(2)),
            Err(Refus::MissileManquant)
        );
    }

    /// Bien plus vite qu'une flotte : l'hyperespace, puis quelques minutes au-dessus de la planète.
    #[test]
    fn le_vol_d_une_salve() {
        let (d, ici) = (donnees(), donnees_de("aliare"));
        let saut = d.flottes.saut.destination("aliare").unwrap().duree_s(5_000);
        let but = [50.0, 2_950.0];
        let (entree, depuis, arrivee) = trajet(d, ici, [0.0, 0.0], but, (5_000, "cible")).unwrap();
        let r = &d.metiers.raider.vol;
        assert!(entree > 5_000 && ((entree - 5_000) as f64) < saut as f64 * 0.5);
        assert!((trajets::distance(depuis, but) - r.approche_u).abs() < 1e-6);
        assert_eq!(
            arrivee - entree,
            (r.approche_u / r.vitesse_u_s).ceil() as i64
        );
        // Elle est nulle part sur la planète avant d'y entrer, puis va droit au but, par le bord de la carte s'il le faut.
        let mut t = tir(1, false, arrivee);
        (t.entree, t.depuis, t.point) = (entree, depuis, but);
        assert_eq!(t.position(entree - 1), None);
        assert!(trajets::distance(t.position(entree).unwrap(), depuis) < 1e-6);
        assert!(trajets::distance(t.position(arrivee).unwrap(), but) < 1e-6);
        let milieu = t.position((entree + arrivee) / 2).unwrap();
        assert!((trajets::distance(milieu, but) - r.approche_u / 2.0).abs() < r.vitesse_u_s);
        // Sur sa planète : droit du silo.
        let (e, de, _) = trajet(d, d, [10.0, 10.0], [410.0, 10.0], (5_000, "nid")).unwrap();
        assert_eq!((e, de), (5_000, [10.0, 10.0]));
    }

    /// La courte distance va au-devant de sa cible, plus vite qu'elle ; hors de portée ou trop tard, elle ne part pas.
    #[test]
    fn une_courte_distance_va_a_la_rencontre() {
        let d = donnees();
        let r = &d.metiers.support.tir;
        assert!(r.vitesse_u_s > d.metiers.raider.vol.vitesse_u_s);
        let base = [1_000.0, 1_000.0];
        let portee = portee_u(d, &colon(Ligue::Support, 0.0));
        // Un pillard qui passe à 200 u de la base, à 2 u/s.
        let ou = |t: i64| Some([400.0 + 2.0 * t as f64, 1_200.0]);
        let (p, quand) = rencontre(base, (r.vitesse_u_s, portee), (0, 600), ou).unwrap();
        assert_eq!(Some(p), ou(quand));
        let part = decollage(base, r.vitesse_u_s, (p, quand));
        assert!((0..quand).contains(&part), "{part} {quand}");
        assert!(rencontre(base, (r.vitesse_u_s, 100.0), (0, 600), ou).is_none());
        assert!(rencontre(base, (r.vitesse_u_s, portee), (0, 20), ou).is_none());
        // Une salve encore en hyperespace : le tir attend sur sa rampe qu'elle entre à portée.
        let tard = |t: i64| (t >= 3_000).then_some([1_300.0, 1_000.0]);
        let vu = rencontre(base, (r.vitesse_u_s, portee), (0, 3_300), tard).unwrap();
        assert_eq!(vu.1, 3_000);
        assert!(decollage(base, r.vitesse_u_s, vu) > 2_900);
    }

    /// Ce que fait une salve courte distance : la plupart des missiles d'une salve de même génération, une flotte entamée
    /// mais jamais détruite, une horde éclaircie.
    #[test]
    fn ce_que_fait_une_courte_distance() {
        let d = donnees();
        let total: usize = (0..200)
            .map(|t| contre_missiles(d, (1, 4), (1, 4), t))
            .sum();
        assert!((420..540).contains(&total), "{total}");
        assert!((0..50).all(|t| contre_missiles(d, (2, 4), (1, 1), t) <= 1));
        let mut f = Flotte::vide([0.0, 0.0]);
        for _ in 0..2 {
            f.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        }
        contre_flotte(d, (2, 200), &mut f);
        assert!(f
            .vaisseaux
            .iter()
            .all(|v| (v.degats_pct - 95.0).abs() < 1e-9));
        for modele in ["buggy", "chasseur", "maraudeur", "cuirasse", "bombardier"] {
            let mut f = Flotte::vide([0.0, 0.0]);
            for _ in 0..6 {
                f.vaisseaux.push(Vaisseau::d_usine(d, modele));
            }
            println!(
                "{modele} : {:.0} points par missile",
                contre_flotte(d, (1, 1), &mut f)
            );
        }
        let horde = vec![("gru".to_string(), 30), ("beh".to_string(), 2)];
        let un = contre_horde(d, (1, 4), &horde);
        let deux = contre_horde(d, (2, 4), &horde);
        let n = crate::hordes::total;
        println!("horde de 32 : {} puis {}", n(&un), n(&deux));
        assert!(n(&un) < 32 && n(&deux) < n(&un) && n(&deux) > 0);
        assert!(contre_horde(d, (2, 400), &horde).is_empty());
    }
}
