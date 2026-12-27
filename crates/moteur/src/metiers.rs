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
    pub trader: MetierTrader,
}

/// Le métier du Trader (ses cours et sa Bourse sont dans `ligues.toml`).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct MetierTrader {
    /// D1865 : l'argent que des colons lui confient.
    pub placements: crate::placements::ReglesPlacements,
}

/// Le métier du Logistic.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct MetierLogistic {
    /// D1814 : le dépannage d'une flotte sur place.
    pub depannage: crate::depannages::ReglesDepannage,
    /// D1860 : les convois de l'État en panne.
    pub pannes: crate::pannes::ReglesPannes,
    /// D1861 : le contrat d'entretien.
    pub entretien: crate::entretiens::ReglesEntretien,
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
    /// D1844 : le vol de ses missiles longue distance.
    pub vol: crate::tirs::ReglesVol,
    pub mine: ReglesPillageMine,
    /// D1830 : l'éclaireur.
    pub eclaireur: crate::reconnaissances::ReglesEclaireur,
    /// D1837 : les détecteurs de radar.
    #[serde(rename = "detecteur")]
    pub detecteurs: Vec<crate::veille::DetecteurRadar>,
}

/// D1840 : la route qu'un Raider trace lui-même.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesRoute {
    /// Au plus tant de points de passage.
    pub etapes_max: usize,
}

/// D1804, D1844 : une salve du Lance-missiles.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesFrappe {
    /// Les missiles d'une salve, au niveau 0 du Lance-missiles.
    pub salve: usize,
    /// Un de plus tous ces niveaux.
    pub salve_tous_les: usize,
    /// Les PV de bouclier ôtés par point de puissance du missile.
    pub bouclier_par_puissance: f64,
}

/// D1805, D1822 : le pillage d'une mine ennemie : `kg` × points d'état ôtés dans la journée ^ `exposant`.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesPillageMine {
    /// L'exotique emporté pour le premier point d'état ôté dans la journée (kg).
    pub kg: f64,
    /// Sous 1 : chaque point de plus rapporte un peu moins.
    pub exposant: f64,
}

/// Le métier du Support.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct MetierSupport {
    /// D1810 : la prime de la ligue par point d'état ôté aux véhicules d'un pillard (TX).
    pub prime_par_point_tx: f64,
    /// D1839 : ses radars portent plus loin.
    pub radar: crate::veille::ReglesRadarSupport,
    pub plateforme: ReglesPlateforme,
    pub bastion: ReglesAppel,
    /// D1845 : ses missiles courte distance.
    pub tir: crate::tirs::ReglesTirCourt,
    /// D1862 : l'escorte des trains en tournée.
    pub escorte: crate::escortes::ReglesEscorte,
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
    /// D1794 : ce qu'elle voit d'elle-même, que son Radar multiplie.
    pub vue_u: f64,
}

/// D1813 : l'appel de la Capitale au secours d'un bastion.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesAppel {
    /// TX par point d'état épargné au bastion.
    pub tx_par_point: f64,
    /// D1823 : TX pour la première bête de plus tombée grâce à ce colon ; `tx_betes` × bêtes ^ `exposant` sur sa journée.
    pub tx_betes: f64,
    pub exposant: f64,
}

/// D1812 : une plateforme de surveillance : le Radar qu'une flotte a laissé là.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Plateforme {
    #[ts(type = "[number, number]")]
    pub point: Point,
    /// Son Radar (l'objet) : il multiplie sa vue.
    pub radar: String,
    #[ts(type = "number")]
    pub fin: i64,
    /// D1839 : son rayon, fixé à la pose ; aucun : posée avant D1839.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub rayon_u: Option<f64>,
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

/// L'allure de sa flotte `numero` (unités de carte par seconde).
pub fn vitesse_u_s(d: &Donnees, etat: &EtatBase, numero: usize) -> f64 {
    etat.flottes
        .get(numero)
        .map_or(1e-6, |f| f.vitesse_u_s(d, etat.tutoriel).max(1e-6))
}

/// D1822, D1823 : ce qu'un Raider ou un Support a déjà fait dans la journée (heure de Paris). Ses gains se comptent sur ce total : en
/// une flotte ou en cinq, en une attaque ou en trois, il gagne la même chose.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourneeMetier {
    #[ts(type = "number")]
    pub jour: i64,
    /// Les points d'état ôtés aux mines ennemies.
    #[serde(default)]
    pub points_mines: f64,
    /// Les bêtes de plus tombées aux bastions grâce à lui.
    #[serde(default)]
    pub betes: f64,
}

/// La journée en cours de ce colon ; neuve si la dernière est passée.
pub fn journee(etat: &EtatBase, instant: i64) -> JourneeMetier {
    let jour = crate::heure::jour(instant);
    etat.journee_metier
        .clone()
        .filter(|j| j.jour == jour)
        .unwrap_or(JourneeMetier {
            jour,
            ..Default::default()
        })
}

/// Le gain de `fait` de plus quand `deja` est fait : `gain` × total ^ `exposant`, moins ce qui est déjà payé.
fn degressif((gain, exposant): (f64, f64), deja: f64, fait: f64) -> f64 {
    let deja = deja.max(0.0);
    let total = deja + fait.max(0.0);
    if total <= 0.0 {
        return 0.0;
    }
    gain * (total.powf(exposant) - deja.powf(exposant))
}

/// D1822 : l'exotique (kg) que rapportent `ote_pct` points d'état ôtés à une mine, après `deja` points dans la journée.
pub fn butin_mine_kg(d: &Donnees, deja: f64, ote_pct: f64) -> f64 {
    let r = &d.metiers.raider.mine;
    degressif((r.kg, r.exposant), deja, ote_pct)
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
    let mut jour = journee(etat, instant);
    let flotte = etat.flottes.get_mut(numero)?;
    if flotte
        .vaisseaux
        .iter()
        .all(|v| v.degats_pct >= 100.0 - 1e-9)
    {
        return None;
    }
    let libre = (flotte.soute_max_kg(d) - flotte.fret_kg(d)).max(0.0);
    let kg = butin_mine_kg(d, jour.points_mines, ote_pct)
        .min(exotique_kg)
        .min(libre);
    if kg < 1.0 {
        return None;
    }
    jour.points_mines += ote_pct;
    let pris = kg / d.poids_kg(&objet).max(1e-9);
    *flotte.soute.entry(objet.clone()).or_insert(0.0) += pris;
    etat.journee_metier = Some(jour);
    // D1831 : son rapport de combat le dit.
    let rapport = etat.combats.last_mut().filter(|c| c.instant == instant);
    if let Some(structure) = rapport.and_then(|c| c.structure.as_mut()) {
        structure.pille = [(objet.clone(), pris)].into();
    }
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

/// D1824 : les points d'état perdus par les véhicules de `flotte` (son état avant le combat) dont la santé finale est donnée par
/// numéro, et qu'il faudra réparer. Une unité guérit toute seule : elle ne compte que si elle meurt.
pub fn points_a_reparer(
    d: &Donnees,
    flotte: &Flotte,
    santes: impl IntoIterator<Item = (usize, f64)>,
) -> f64 {
    santes
        .into_iter()
        .filter_map(|(i, sante)| {
            let v = flotte.vaisseaux.get(i)?;
            let perdu = ((1.0 - sante) * 100.0 - v.degats_pct).max(0.0);
            (!v.est_unite(d) || sante <= 1e-9).then_some(perdu)
        })
        .sum()
}

/// La santé finale des véhicules d'un camp, par numéro dans sa flotte.
pub(crate) fn santes_finales(combat: &Combat, camp: Camp) -> Vec<(usize, f64)> {
    let fin = combat.sante.last().cloned().unwrap_or_default();
    combat
        .unites
        .iter()
        .zip(fin)
        .filter(|(u, _)| u.camp == camp)
        .filter_map(|(u, h)| Some((u.vaisseau?, h)))
        .collect()
}

/// D1832 : la part des points d'état ôtés à l'attaquant que `pillard` (sa flotte avant le combat) devra réparer, de 0 à 1 : la
/// seule que la ligue Support paie. Ses unités blessées guérissent toutes seules.
pub fn part_a_reparer(d: &Donnees, pillard: &Flotte, combat: &Combat) -> f64 {
    let otes = points_otes(combat, Camp::Assaillant, None).0;
    if otes <= 0.0 {
        return 0.0;
    }
    let payes = points_a_reparer(d, pillard, santes_finales(combat, Camp::Assaillant));
    (payes / otes).clamp(0.0, 1.0)
}

/// Ce que coûte à la base de réparer ces points (TX), arrondi en dessous.
pub(crate) fn soin_tx(d: &Donnees, points: f64) -> i64 {
    (points.max(0.0) * d.flottes.combat.reparation_tx_par_point).floor() as i64
}

/// D1810 : la prime de la ligue Support pour ces points ôtés à un pillard ; rien aux autres ligues.
pub fn prime_defense(d: &Donnees, etat: &EtatBase, points: f64) -> i64 {
    if est(etat, Ligue::Support) {
        (points * d.metiers.support.prime_par_point_tx).floor() as i64
    } else {
        0
    }
}

/// D1810, D1811 : un Support vient d'intercepter `pillard` (sa flotte avant le combat). Sa ligue lui verse sa prime si le
/// pillard en voulait à la colonie d'un autre (`autrui`), avec ses réparations (D1824), et il reprend du butin même si le pillard s'échappe : la même part
/// que les points d'état qu'il lui a ôtés. Complète l'issue du combat, ne change rien d'autre.
pub fn servir(d: &Donnees, etat: &EtatBase, pillard: &Flotte, autrui: bool, combat: &mut Combat) {
    if !est(etat, Ligue::Support) {
        return;
    }
    let (points, debut) = points_otes(combat, Camp::Defenseur, None);
    let perdu = combat.flotte_detruite;
    // D1824 : payés seulement les points que le pillard devra réparer ; les siens, au prix de la base.
    let (prime, soin) = if autrui {
        let ote = points_a_reparer(d, pillard, santes_finales(combat, Camp::Defenseur));
        let perdu = etat.flottes.get(combat.flotte).map_or(0.0, |f| {
            points_a_reparer(d, f, santes_finales(combat, Camp::Assaillant))
        });
        (prime_defense(d, etat, ote), soin_tx(d, perdu))
    } else {
        (0, 0)
    };
    if let Some(issue) = combat.interception.as_mut() {
        issue.prime_ligue_tx = prime + soin;
        issue.soin_ligue_tx = soin;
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
/// Support lui verse sa prime, et les réparations des `perdus` points d'état qu'elle y a laissés (D1824). `part` : ce que
/// l'attaquant devra réparer des points ôtés (D1832, `part_a_reparer`). Rend les TX.
pub fn payer_renfort(
    d: &Donnees,
    etat: &mut EtatBase,
    combat: &Combat,
    (tireurs, perdus): (std::ops::Range<usize>, f64),
    (base, pillard): (&str, &str),
    part: f64,
) -> i64 {
    if !est(etat, Ligue::Support) {
        return 0;
    }
    let points = points_otes(combat, Camp::Assaillant, Some(tireurs)).0 * part;
    let soin = soin_tx(d, perdus);
    let tx = prime_defense(d, etat, points) + soin;
    if tx > 0 {
        etat.tx += tx;
        crate::transactions::relever(etat, combat.instant, "prime", None);
        crate::journal::noter(
            etat,
            combat.instant,
            crate::journal::Evenement::PrimeDefense {
                base: base.to_string(),
                pillard: pillard.to_string(),
                points,
                tx,
                soin,
            },
        );
    }
    tx
}

/// D1813 : ce que les flottes du Support ont apporté à un bastion attaqué : les points d'état qu'elles lui ont épargnés, et les
/// bêtes de plus tombées. `avec` et `sans` : les points perdus par le bastion et les bêtes encore debout, avec elles et sans
/// elles.
pub fn apport_soutien(avec: (f64, usize), sans: (f64, usize)) -> (f64, f64) {
    (
        (sans.0 - avec.0).max(0.0),
        sans.1.saturating_sub(avec.1) as f64,
    )
}

/// D1813 : ce que la Capitale paie à un colon (TX) pour ces points épargnés et ces bêtes. D1823 : ses premières bêtes de la
/// journée rapportent le plus (`deja` : celles d'avant) ; à plusieurs, chacun a les siennes.
pub fn prime_soutien(d: &Donnees, deja: f64, (points, betes): (f64, f64)) -> f64 {
    let r = &d.metiers.support.bastion;
    points * r.tx_par_point + degressif((r.tx_betes, r.exposant), deja, betes)
}

/// D1813 : la Capitale paie cette flotte du Support pour son soutien au bastion `nom` : sa part de l'apport, et les
/// réparations des `perdus` points d'état qu'elle y a laissés, au prix de la base. Rend les TX.
pub fn payer_soutien(
    d: &Donnees,
    etat: &mut EtatBase,
    nom: &str,
    (apport, perdus): ((f64, f64), f64),
    instant: i64,
) -> i64 {
    if !est(etat, Ligue::Support) {
        return 0;
    }
    let mut jour = journee(etat, instant);
    let soin = soin_tx(d, perdus);
    let tx = prime_soutien(d, jour.betes, apport).floor() as i64 + soin;
    if tx > 0 {
        jour.betes += apport.1;
        etat.journee_metier = Some(jour);
        etat.tx += tx;
        crate::transactions::relever(etat, instant, "prime", None);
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
    tx
}

/// Le rayon d'une plateforme : sa vue, multipliée par son Radar (D1794) et par sa ligue (D1839 : seul un Support en pose).
pub fn rayon_plateforme_u(d: &Donnees, p: &Plateforme) -> f64 {
    p.rayon_u.unwrap_or_else(|| {
        crate::dome::fiche_radar(d, &p.radar).map_or(0.0, |r| {
            d.metiers.support.plateforme.vue_u * r.vue_x * crate::veille::portee_au_niveau(d, 0)
        })
    })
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
    let portee = crate::veille::portee_x(d, etat);
    let flotte = crate::actions::flotte_arretee(etat, numero)?;
    let radar = d
        .production
        .perimetre
        .radars
        .iter()
        .filter(|r| flotte.soute.get(&r.id).copied().unwrap_or(0.0) >= 1.0 - 1e-9)
        .max_by(|a, b| a.vue_x.total_cmp(&b.vue_x))
        .ok_or(Refus::RadarManquant)?;
    let (radar, rayon_u) = (
        radar.id.clone(),
        d.metiers.support.plateforme.vue_u * radar.vue_x * portee,
    );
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
        rayon_u: Some(rayon_u),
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

    /// D1822, D1823 : une petite flotte gagne plus qu'avant (60 kg le point, 12 TX la bête), une très grosse pas davantage ; chaque
    /// point et chaque bête de plus rapportent encore. Couper sa flotte en morceaux ne rapporte rien.
    #[test]
    fn les_petites_flottes_gagnent_le_plus() {
        let d = donnees();
        let mine = |deja: f64, ote: f64| butin_mine_kg(d, deja, ote);
        assert_eq!(
            (mine(0.0, 0.0), mine(0.0, -3.0), mine(5.0, 0.0)),
            (0.0, 0.0, 0.0)
        );
        for p in [0.6, 2.5, 7.5, 20.0] {
            assert!(mine(0.0, p) > 60.0 * p, "{p}");
        }
        // D1831 : deux fois moins d'attaques par jour ; les deux règles se croisent vers 44 points, et non plus 29.
        assert!(mine(0.0, 60.0) < 60.0 * 60.0);
        assert!((0..60).all(|p| mine(f64::from(p), 1.0) > 0.0));
        assert!((mine(0.0, 2.0) + mine(2.0, 3.0) + mine(5.0, 1.0) - mine(0.0, 6.0)).abs() < 1e-6);
        let betes = |deja: f64, n: f64| prime_soutien(d, deja, (0.0, n));
        assert_eq!(betes(7.0, 0.0), 0.0);
        assert!(betes(0.0, 10.0) > 120.0 && betes(200.0, 1.0) > 12.0);
        assert!((betes(0.0, 10.0) + betes(10.0, 30.0) - betes(0.0, 40.0)).abs() < 1e-6);
        // Le bastion épargné compte au point ; une horde plus forte avec le Support que sans lui ne lui coûte rien.
        assert_eq!(apport_soutien((4.0, 5), (6.0, 9)), (2.0, 4.0));
        assert_eq!(apport_soutien((6.0, 9), (4.0, 5)), (0.0, 0.0));
        let r = &d.metiers.support.bastion;
        assert!((prime_soutien(d, 0.0, (2.0, 0.0)) - 2.0 * r.tx_par_point).abs() < 1e-6);
    }

    /// D1823 : la Capitale paie deux flottes d'un même Support comme une seule ; le lendemain, sa journée repart de zéro.
    #[test]
    fn la_journee_du_support_se_compte_en_tout() {
        let d = donnees();
        let paye = |hordes: &[(f64, i64)]| {
            let mut etat = EtatBase::neuve(0);
            etat.ligue = Some(Ligue::Support);
            let tx = etat.tx;
            for &(betes, t) in hordes {
                payer_soutien(d, &mut etat, "Bastion", ((0.0, betes), 10.0), t);
            }
            etat.tx - tx
        };
        let soin = soin_tx(d, 10.0);
        let une = paye(&[(40.0, 1_000)]) - soin;
        let deux = paye(&[(15.0, 1_000), (25.0, 1_000)]) - 2 * soin;
        assert!((une - deux).abs() <= 1, "{une} {deux}");
        assert_eq!(paye(&[(40.0, 1_000), (40.0, 200_000)]), 2 * (une + soin));
        let mut autre = EtatBase::neuve(0);
        let tx = autre.tx;
        payer_soutien(d, &mut autre, "Bastion", ((1.0, 9.0), 10.0), 1_000);
        assert_eq!((autre.tx, autre.journee_metier), (tx, None));
    }

    /// D1824 : la ligue ne paie que ce qui se répare : une unité blessée guérit seule, morte elle compte ; les dégâts d'avant
    /// le combat ne comptent pas.
    #[test]
    fn une_unite_blessee_ne_se_paie_pas() {
        let d = donnees();
        let mut f = Flotte::vide([0.0, 0.0]);
        f.vaisseaux = ["buggy", "predaciens", "predaciens"]
            .iter()
            .map(|m| Vaisseau::d_usine(d, m))
            .collect();
        f.vaisseaux[0].degats_pct = 10.0;
        let points = |santes: [f64; 3]| points_a_reparer(d, &f, santes.into_iter().enumerate());
        assert!((points([0.5, 0.5, 1.0]) - 40.0).abs() < 1e-9);
        assert!((points([0.9, 0.0, 1.0]) - 100.0).abs() < 1e-9);
        assert_eq!(points_a_reparer(d, &f, [(9, 0.0)]), 0.0);
        // D1832 : une flotte en renfort n'est payée que pour cette part-là de ce qu'elle ôte.
        let part = |fin: [f64; 3]| {
            let mut c = Combat::pour_essai(Vec::new());
            let unite = |i| crate::combat::UniteCombat {
                camp: Camp::Assaillant,
                genre: "tank".into(),
                vaisseau: Some(i),
                modele: None,
            };
            c.unites = (0..3).map(unite).collect();
            c.sante = vec![vec![0.9, 1.0, 1.0], fin.to_vec()];
            part_a_reparer(d, &f, &c)
        };
        assert!((part([0.5, 0.6, 1.0]) - 0.5).abs() < 1e-9);
        assert_eq!(part([0.9, 0.6, 0.2]), 0.0);
        assert_eq!(part([0.5, 0.0, 1.0]), 1.0);
        assert_eq!(part([0.9, 1.0, 1.0]), 0.0);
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
        assert!((kg - butin_mine_kg(d, 0.0, 5.0).min(libre)).abs() < 1e-6);
        assert_eq!(journee(&etat, 10).points_mines, 5.0);
        assert_eq!(journee(&etat, 200_000).points_mines, 0.0);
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
