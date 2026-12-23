//! D1800 (Preda, 23/12) : les métiers de trois ligues, chacun avec ses règles (`donnees/metiers.toml`).
//!
//! - **Raider**, « l'offensif du groupe » : des flottes un peu plus grosses (D1801), l'exotique d'abord (D1802), une route
//!   qui évite les Superviseurs (D1803, `routes`), des missiles contre les boucliers et les renforts (D1804, `frappes`), le
//!   pillage des mines ennemies (D1805).
//! - **Support**, « au contraire un défenseur » : une prime par point ôté à un pillard (D1810), la marchandise volée reprise
//!   même s'il s'échappe (D1811), des plateformes de surveillance (D1812), l'appel de la Capitale (D1813).
//! - **Logistic** : il répare et ravitaille sur place les flottes des voisins (D1814, `depannages`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::combat::{Camp, Combat};
use crate::donnees::{Donnees, Point};
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::flottes::Flotte;
use crate::types::Ligue;

/// Les règles des métiers (`donnees/metiers.toml`).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FichierMetiers {
    pub raider: MetierRaider,
    pub support: MetierSupport,
    pub logistic: MetierLogistic,
}

/// Le métier du Logistic.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct MetierLogistic {
    /// D1814 : le dépannage d'une flotte sur place.
    pub depannage: crate::depannages::ReglesDepannage,
}

/// Le métier du Raider.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct MetierRaider {
    /// D1801 : véhicules en flotte en plus des places du Spatioport, en % (arrondi au-dessus).
    pub vehicules_pct: f64,
    /// D1802 : il pille d'abord l'exotique de la planète.
    pub exotique_d_abord: bool,
    pub route: ReglesRoute,
    pub frappe: ReglesFrappe,
    pub mine: ReglesPillageMine,
}

/// D1803 : la route discrète.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesRoute {
    /// Au plus tant de fois la route directe.
    pub detour_max: f64,
    /// Ce que coûte en longueur chaque unité sous les yeux d'un Superviseur.
    pub en_vue: f64,
    /// Ce qu'il reste de la chance de repérage de chaque Superviseur (%).
    pub reperage_pct: f64,
    /// Son allure (% de l'allure de la flotte).
    pub allure_pct: f64,
}

/// D1804 : la frappe du Lance-missiles sur une colonie d'une autre planète.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesFrappe {
    /// Les missiles d'une salve, au niveau 0 du Lance-missiles.
    pub salve: usize,
    /// Un de plus tous ces niveaux.
    pub salve_tous_les: usize,
    /// Le temps entre deux salves (secondes réelles).
    #[ts(type = "number")]
    pub recharge_s: i64,
    /// Les PV de bouclier ôtés par point de puissance du missile.
    pub bouclier_par_puissance: f64,
}

/// D1805 : le pillage d'une mine ennemie.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesPillageMine {
    /// L'exotique emporté par point d'état ôté à la mine (kg).
    pub kg_par_point: f64,
}

/// Le métier du Support.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct MetierSupport {
    /// D1810 : la prime de la ligue par point d'état ôté aux véhicules d'un pillard (TX).
    pub prime_par_point_tx: f64,
    pub plateforme: ReglesPlateforme,
    pub bastion: ReglesAppel,
}

/// D1812 : les plateformes de surveillance.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesPlateforme {
    /// Au plus tant à la fois.
    pub nombre_max: usize,
    /// Le temps qu'elle tient (secondes réelles).
    #[ts(type = "number")]
    pub duree_s: i64,
}

/// D1813 : l'appel de la Capitale au secours d'un bastion.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesAppel {
    /// TX par point d'état épargné au bastion.
    pub tx_par_point: f64,
    /// TX par bête de plus tombée grâce au soutien.
    pub tx_par_bete: f64,
}

/// D1812 : une plateforme de surveillance : le Radar qu'une flotte a laissé là.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Plateforme {
    #[ts(type = "[number, number]")]
    pub point: Point,
    /// Son Radar (l'objet) : il donne son rayon.
    pub radar: String,
    #[ts(type = "number")]
    pub fin: i64,
}

/// Vrai si ce colon est de cette ligue.
pub fn est(etat: &EtatBase, ligue: Ligue) -> bool {
    etat.ligue == Some(ligue)
}

/// D1801 : les véhicules qu'un colon peut avoir en flotte : les places de son Spatioport, et un peu plus s'il est Raider.
pub fn vehicules_max(d: &Donnees, etat: &EtatBase, places: usize) -> usize {
    if est(etat, Ligue::Raider) {
        places + (places as f64 * d.metiers.raider.vehicules_pct / 100.0).ceil() as usize
    } else {
        places
    }
}

/// D1803 : la part de son allure que garde une flotte sur la route discrète.
pub fn allure_discrete(d: &Donnees) -> f64 {
    (d.metiers.raider.route.allure_pct / 100.0).clamp(0.05, 1.0)
}

/// L'allure de sa flotte `numero` (unités de carte par seconde).
pub fn vitesse_u_s(d: &Donnees, etat: &EtatBase, numero: usize) -> f64 {
    etat.flottes
        .get(numero)
        .map_or(1e-6, |f| f.vitesse_u_s(d, etat.tutoriel).max(1e-6))
}

/// D1805 (Preda : le Raider « va s'en prendre aux infrastructures de la planète ennemie », « il fait son beurre en vendant
/// du minerai exotique ») : sa flotte `numero` vient d'ôter `ote_pct` points d'état à une mine de la planète de `ici`, qui
/// a encore `exotique_kg` d'exotique en stock ; elle en charge ce qui tient. Rend l'exotique et ce qu'elle a pris (kg).
#[allow(clippy::too_many_arguments)]
pub fn piller_mine(
    d: &Donnees,
    ici: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    mine: &str,
    ote_pct: f64,
    exotique_kg: f64,
    instant: i64,
) -> Option<(String, f64)> {
    if !est(etat, Ligue::Raider) {
        return None;
    }
    let objet = ici.ici()?.exotique.clone();
    let flotte = etat.flottes.get_mut(numero)?;
    if flotte
        .vaisseaux
        .iter()
        .all(|v| v.degats_pct >= 100.0 - 1e-9)
    {
        return None;
    }
    let libre = (flotte.soute_max_kg(d) - flotte.fret_kg(d)).max(0.0);
    let kg = (ote_pct.max(0.0) * d.metiers.raider.mine.kg_par_point)
        .min(exotique_kg)
        .min(libre);
    if kg < 1.0 {
        return None;
    }
    *flotte.soute.entry(objet.clone()).or_insert(0.0) += kg / d.poids_kg(&objet).max(1e-9);
    crate::journal::noter(
        etat,
        instant,
        crate::journal::Evenement::MinePillee {
            flotte: numero,
            mine: mine.to_string(),
            objet: objet.clone(),
            kg,
        },
    );
    Some((objet, kg))
}

/// La part d'exotique de la roche d'une mine : ce qu'un pillard peut y trouver, et ce que la mine perd de roche.
pub fn part_exotique(ici: &Donnees, roche: &str) -> f64 {
    let Some(exotique) = ici.ici().map(|p| p.exotique.as_str()) else {
        return 0.0;
    };
    ici.roches
        .roches
        .iter()
        .find(|r| r.id == roche)
        .and_then(|r| r.sorties.iter().find(|s| s.objet == exotique))
        .map_or(0.0, |s| s.part)
}

/// Les points d'état perdus par les véhicules du camp `vise` pendant ce combat (100 par véhicule), et ce qu'ils en avaient au
/// début. `tireurs` : seulement la part due à ces unités, au prorata de leurs tirs ; aucun : tout.
pub fn points_otes(
    combat: &Combat,
    vise: Camp,
    tireurs: Option<std::ops::Range<usize>>,
) -> (f64, f64) {
    let (Some(avant), Some(apres)) = (combat.sante.first(), combat.sante.last()) else {
        return (0.0, 0.0);
    };
    let vehicules: Vec<usize> = (0..combat.unites.len())
        .filter(|&k| combat.unites[k].camp == vise && combat.unites[k].vaisseau.is_some())
        .collect();
    let total: f64 = vehicules
        .iter()
        .map(|&k| (avant[k] - apres[k]).max(0.0) * 100.0)
        .sum();
    let debut: f64 = vehicules.iter().map(|&k| avant[k] * 100.0).sum();
    let Some(tireurs) = tireurs else {
        return (total, debut);
    };
    let (mut miens, mut tous) = (0.0, 0.0);
    for t in combat.salves.iter().flatten() {
        if combat.unites.get(t.vers).is_some_and(|u| u.camp == vise) {
            tous += t.degats;
            if tireurs.contains(&t.de) {
                miens += t.degats;
            }
        }
    }
    (
        if tous > 0.0 {
            total * miens / tous
        } else {
            0.0
        },
        debut,
    )
}

/// D1810 : la prime de la ligue Support pour ces points ôtés à un pillard ; rien aux autres ligues.
fn prime_defense(d: &Donnees, etat: &EtatBase, points: f64) -> i64 {
    if est(etat, Ligue::Support) {
        (points * d.metiers.support.prime_par_point_tx).floor() as i64
    } else {
        0
    }
}

/// D1810, D1811 : un Support vient d'intercepter `pillard` (sa flotte avant le combat). Sa ligue lui verse sa prime si le
/// pillard en voulait à la colonie d'un autre (`autrui`), et il reprend du butin même si le pillard s'échappe : la même part
/// que les points d'état qu'il lui a ôtés. Complète l'issue du combat, ne change rien d'autre.
pub fn servir(d: &Donnees, etat: &EtatBase, pillard: &Flotte, autrui: bool, combat: &mut Combat) {
    if !est(etat, Ligue::Support) {
        return;
    }
    let (points, debut) = points_otes(combat, Camp::Defenseur, None);
    let perdu = combat.flotte_detruite;
    let prime = if autrui {
        prime_defense(d, etat, points)
    } else {
        0
    };
    if let Some(issue) = combat.interception.as_mut() {
        issue.prime_ligue_tx = prime;
        if !perdu && !issue.pillard_detruit && debut > 0.0 {
            issue.repris = crate::interceptions::butin_lache(pillard)
                .into_iter()
                .map(|(o, q)| (o, q * (points / debut).min(1.0)))
                .filter(|(_, q)| *q > 1e-9)
                .collect();
        }
    }
}

/// D1810 : une flotte de ce colon, en renfort chez `base`, y a combattu un pillard : ses unités sont `tireurs`. La ligue
/// Support lui verse sa prime. Rend les TX.
pub fn payer_renfort(
    d: &Donnees,
    etat: &mut EtatBase,
    combat: &Combat,
    tireurs: std::ops::Range<usize>,
    (base, pillard): (&str, &str),
) -> i64 {
    let (points, _) = points_otes(combat, Camp::Assaillant, Some(tireurs));
    let tx = prime_defense(d, etat, points);
    if tx > 0 {
        etat.tx += tx;
        crate::journal::noter(
            etat,
            combat.instant,
            crate::journal::Evenement::PrimeDefense {
                base: base.to_string(),
                pillard: pillard.to_string(),
                points,
                tx,
            },
        );
    }
    tx
}

/// D1813 : ce que vaut le soutien des flottes du Support à un bastion attaqué (TX) : les points d'état qu'il lui a épargnés, et
/// les bêtes de plus tombées. `avec` et `sans` : les points perdus par le bastion et les bêtes encore debout, avec elles et
/// sans elles.
pub fn valeur_soutien(d: &Donnees, avec: (f64, usize), sans: (f64, usize)) -> f64 {
    let r = &d.metiers.support.bastion;
    (sans.0 - avec.0).max(0.0) * r.tx_par_point
        + sans.1.saturating_sub(avec.1) as f64 * r.tx_par_bete
}

/// D1813 : la Capitale paie cette flotte du Support pour son soutien au bastion `nom` : sa part de la prime (`tx`), et les
/// réparations des `points` d'état qu'elle y a perdus, au prix de la base.
pub fn payer_soutien(
    d: &Donnees,
    etat: &mut EtatBase,
    nom: &str,
    (tx, points): (f64, f64),
    instant: i64,
) {
    let soin = (points.max(0.0) * d.flottes.combat.reparation_tx_par_point).floor() as i64;
    let tx = tx.floor() as i64 + soin;
    if tx > 0 && est(etat, Ligue::Support) {
        etat.tx += tx;
        crate::journal::noter(
            etat,
            instant,
            crate::journal::Evenement::PrimeBastion {
                bastion: nom.to_string(),
                tx,
                soin,
            },
        );
    }
}

/// Le rayon d'une plateforme : celui de son Radar.
pub fn rayon_plateforme_u(d: &Donnees, p: &Plateforme) -> f64 {
    d.production
        .perimetre
        .radars
        .iter()
        .find(|r| r.id == p.radar)
        .map_or(0.0, |r| r.rayon_u)
}

/// D1812 : cet endroit est à moins d'un demi-rayon de la plateforme : une autre n'y verrait presque rien de plus.
fn surveille(d: &Donnees, p: &Plateforme, ici: Point) -> bool {
    crate::trajets::distance(p.point, ici) < (rayon_plateforme_u(d, p) / 2.0).max(1.0)
}

/// D1812 : la flotte `numero` laisse là où elle est arrêtée un Radar de sa soute (le meilleur) : une plateforme de
/// surveillance. Tout pillard qui passe dans son rayon est vu par toute la planète.
pub fn poser_plateforme(
    d: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    maintenant: i64,
) -> Result<(), Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    if !est(etat, Ligue::Support) {
        return Err(Refus::LigueRequise);
    }
    etat.plateformes.retain(|p| p.fin > maintenant);
    if etat.plateformes.len() >= d.metiers.support.plateforme.nombre_max {
        return Err(Refus::PlateformesMax);
    }
    let ici = crate::actions::flotte_arretee(etat, numero)?.position;
    if etat.plateformes.iter().any(|p| surveille(d, p, ici)) {
        return Err(Refus::DejaSurveille);
    }
    let flotte = crate::actions::flotte_arretee(etat, numero)?;
    let radar = d
        .production
        .perimetre
        .radars
        .iter()
        .filter(|r| flotte.soute.get(&r.id).copied().unwrap_or(0.0) >= 1.0 - 1e-9)
        .max_by(|a, b| a.rayon_u.total_cmp(&b.rayon_u))
        .map(|r| r.id.clone())
        .ok_or(Refus::RadarManquant)?;
    if let Some(q) = flotte.soute.get_mut(&radar) {
        *q -= 1.0;
        if *q <= 1e-9 {
            flotte.soute.remove(&radar);
        }
    }
    etat.plateformes.push(Plateforme {
        point: ici,
        radar,
        fin: maintenant + d.metiers.support.plateforme.duree_s,
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::{donnees, donnees_de};
    use crate::flottes::{Flotte, Vaisseau};

    /// D1801 : un Raider a un peu plus de véhicules en flotte ; les autres, autant que de places.
    #[test]
    fn le_raider_a_un_peu_plus_de_vehicules() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        assert_eq!(vehicules_max(d, &etat, 4), 4);
        etat.ligue = Some(Ligue::Raider);
        assert_eq!(vehicules_max(d, &etat, 2), 3);
        assert_eq!(vehicules_max(d, &etat, 4), 5);
        assert_eq!(vehicules_max(d, &etat, 12), 15);
        etat.ligue = Some(Ligue::Support);
        assert_eq!(vehicules_max(d, &etat, 4), 4);
    }

    /// D1812 : une plateforme de surveillance : un Radar de la soute, trois au plus, sept jours ; elle voit le pillard qui
    /// passe dans son rayon, et le garde en vue.
    #[test]
    fn une_plateforme_surveille() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_FINI;
        let point = [1_000.0, 1_000.0];
        let mut f = Flotte::vide(point);
        f.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        etat.flottes = vec![f];
        let poser = |etat: &mut EtatBase, t: i64| poser_plateforme(d, etat, 0, t);
        assert_eq!(poser(&mut etat, 0), Err(Refus::LigueRequise));
        etat.ligue = Some(Ligue::Support);
        assert_eq!(poser(&mut etat, 0), Err(Refus::RadarManquant));
        etat.flottes[0]
            .soute
            .insert("radar_perimetre_1".into(), 5.0);
        poser(&mut etat, 0).unwrap();
        assert_eq!(etat.flottes[0].soute["radar_perimetre_1"], 4.0);
        let p = etat.plateformes[0].clone();
        assert_eq!((p.point, p.fin), (point, 604_800));
        let rayon = rayon_plateforme_u(d, &p);
        assert!(rayon > 0.0);
        let raid = |y: f64| crate::raids::RaidEnRoute {
            point: [2_000.0, y],
            depart: 0,
            arrivee: 1_000,
            ..crate::raids::RaidEnRoute::vide()
        };
        let vu = |y: f64, t: i64| {
            crate::raids::vu_par_plateforme(d, &etat.plateformes, [500.0, y], &raid(y), t)
        };
        assert!(vu(1_000.0 + rayon * 0.5, 1_000));
        assert!(!vu(1_000.0 + rayon * 0.5, 10), "pas encore passé");
        assert!(!vu(1_000.0 + rayon * 2.0, 1_000));
        // Ni deux fois au même endroit, ni trop près.
        assert_eq!(poser(&mut etat, 10), Err(Refus::DejaSurveille));
        etat.flottes[0].position[0] += rayon * 0.4;
        assert_eq!(poser(&mut etat, 10), Err(Refus::DejaSurveille));
        for _ in 0..2 {
            etat.flottes[0].position[0] += rayon;
            poser(&mut etat, 10).unwrap();
        }
        etat.flottes[0].position[0] += rayon;
        assert_eq!(poser(&mut etat, 20), Err(Refus::PlateformesMax));
        poser(&mut etat, 604_801).unwrap();
        assert_eq!(etat.plateformes.len(), 3);
    }

    /// D1810 : deux joueurs d'accord y perdent : la prime reste sous le prix de la réparation.
    #[test]
    fn la_prime_reste_sous_la_reparation() {
        let d = donnees();
        assert!(d.metiers.support.prime_par_point_tx < d.flottes.combat.reparation_tx_par_point);
    }

    /// D1805 : la mine pillée donne l'exotique de sa planète, au plus ce qu'elle a et ce qui tient en soute ; seulement
    /// au Raider.
    #[test]
    fn une_mine_se_pille() {
        let (d, ici) = (donnees(), donnees_de("aliare"));
        assert!(part_exotique(ici, "roche_brute") > 0.5);
        let mut etat = EtatBase::neuve(0);
        let mut f = Flotte::vide([0.0, 0.0]);
        f.vaisseaux.push(Vaisseau::d_usine(d, "bombardier"));
        etat.flottes = vec![f];
        let piller = |etat: &mut EtatBase, ote: f64, stock: f64| {
            piller_mine(d, ici, etat, 0, "mine_ferrifere", ote, stock, 10)
        };
        assert_eq!(piller(&mut etat, 10.0, 1e6), None);
        etat.ligue = Some(Ligue::Raider);
        let (objet, kg) = piller(&mut etat, 5.0, 1e6).unwrap();
        let libre = etat.flottes[0].soute_max_kg(d);
        assert_eq!(objet, "aliarium");
        assert!((kg - (5.0 * d.metiers.raider.mine.kg_par_point).min(libre)).abs() < 1e-6);
        assert!(piller(&mut etat, 100.0, 30.0).is_none_or(|(_, kg)| kg <= 30.0));
        piller(&mut etat, 100.0, 1e6);
        assert!(etat.flottes[0].fret_kg(d) <= libre + 1e-6);
        assert_eq!(piller(&mut etat, 100.0, 1e6), None);
    }

    /// D1805 : ce que rapporte l'attaque d'une mine ennemie, par flotte : points ôtés, exotique, TX, réparation.
    #[test]
    #[ignore = "banc de mesure"]
    fn banc_pillage_d_une_mine() {
        let (d, ici) = (donnees(), donnees_de("aliare"));
        let mine = crate::infrastructures::attaquables(ici).next().unwrap();
        let cible = crate::infrastructures::cible_infra(ici, &mine.id).unwrap();
        for (modele, tourelle) in [
            ("bombardier", "tourelle_siege_1"),
            ("bombardier", "tourelle_siege_2"),
            ("cuirasse", "tourelle_siege_1"),
        ] {
            for n in [2usize, 4, 8, 12, 16] {
                let mut v = Vaisseau::d_usine(d, modele);
                for e in ["veh_combat", "veh_structure"] {
                    v.equipements.push(e.into());
                }
                v.contenus
                    .insert("veh_combat".into(), [(tourelle.to_string(), 1.0)].into());
                let mut f = Flotte::vide([0.0, 0.0]);
                f.vaisseaux = vec![v; n];
                f.soute.insert("munitions_siege".into(), 5_000.0);
                let (ote, santes, _) = crate::combat::infrastructure(d, &f, &cible, (1_000, 0));
                f.soute.clear();
                let mut etat = EtatBase::neuve(0);
                etat.ligue = Some(Ligue::Raider);
                etat.flottes = vec![f];
                let kg = piller_mine(d, ici, &mut etat, 0, &mine.id, ote, 14_000.0, 10)
                    .map_or(0.0, |p| p.1);
                let soin = santes.iter().map(|&(_, h)| (1.0 - h) * 100.0).sum::<f64>()
                    * d.flottes.combat.reparation_tx_par_point;
                let tx = kg * 7.5 * 10_000.0 / (10_000.0 + kg);
                println!("{modele} {tourelle} x{n} : −{ote:.1} %, {kg:.0} kg, {tx:.0} TX, soin {soin:.0} TX");
            }
        }
    }
}
