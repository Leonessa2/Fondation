//! L'interception des pillards (BIBLE §11.2 quater, D40, D43, D673, D688).
//!
//! Un colon d'une autre planète part de son escale raider une base de chez nous (D685) : les radars
//! de la planète le repèrent, et un colon d'ici peut lui couper la route avec une flotte armée. Le
//! moteur cherche où la rattraper (le premier point de la route du pillard que la flotte atteint
//! avant lui), joue le combat à la rencontre et en tire les effets sur chacune des deux flottes. Le
//! serveur tient les interceptions en cours, les primes et l'ordre des combats.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::combat::{self, Camp, Cible, Combat, Hasard, Profil, UniteCombat};
use crate::donnees::{Donnees, Point};
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::flottes::{Flotte, Trajet};
use crate::raids::RaidEnRoute;
use crate::trajets::{self, Chemin};

/// Une flotte partie couper la route d'un pillard (D688).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Poursuite {
    /// Le raid visé (tenu par le serveur).
    #[ts(type = "number")]
    pub raid: i64,
    /// La base du pillard, et sa planète.
    pub pillard: String,
    pub planete: String,
    /// La base qu'il va raider.
    pub cible: String,
    /// Où et quand la flotte le rencontre.
    #[ts(type = "[number, number]")]
    pub point: Point,
    #[ts(type = "number")]
    pub rencontre: i64,
    /// Vrai : c'est une embuscade (D691) qui l'attend, pas une poursuite.
    #[serde(default)]
    pub embuscade: bool,
}

/// Une flotte en embuscade (D691, D52) : là où elle attend.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Embuscade {
    #[ts(type = "[number, number]")]
    pub point: Point,
}

/// L'issue d'une interception (D688), dans le compte rendu que reçoivent les deux colons.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IssueInterception {
    /// La base du colon qui intercepte.
    pub intercepteur: String,
    /// La base du pillard, sa planète, et la flotte interceptée.
    pub pillard: String,
    pub planete_pillard: String,
    pub flotte_pillard: usize,
    /// La base que le pillard allait raider.
    pub cible: String,
    /// La planète où a lieu l'interception.
    pub planete: String,
    /// Le pillard est tombé à 0 % : rapatrié, soute perdue, pas de raid (D40).
    pub pillard_detruit: bool,
    /// La prime touchée par l'intercepteur (D673), en TX.
    #[ts(type = "number")]
    pub prime_tx: i64,
    /// Vrai : le pillard est tombé dans une embuscade (D691).
    #[serde(default)]
    pub embuscade: bool,
    /// D1173 (Preda, 17/12, Q-K216 : « le minerai repris au pillard va à l'intercepteur ») : mis à 0 % sur le chemin
    /// du retour, le pillard lâche ce qu'il avait volé ; l'intercepteur le prend dans sa soute (ce qui tient).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[ts(as = "Option<BTreeMap<String, f64>>", optional)]
    pub repris: BTreeMap<String, f64>,
    /// D1831 : le pillard rentrait déjà, chargé de ce qu'il avait pris à la cible.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<bool>", optional)]
    pub charge: bool,
    /// D1810 : la prime de la ligue Support, par point ôté au pillard (TX), réparations comprises (D1824).
    #[serde(default)]
    #[ts(type = "number")]
    pub prime_ligue_tx: i64,
    /// D1824 : dont les réparations de ses véhicules (TX).
    #[serde(default)]
    #[ts(type = "number")]
    pub soin_ligue_tx: i64,
}

/// D1173 : ce que le pillard abattu lâche : le minerai volé qu'il rapporte encore (au plus ce qui est dans sa soute).
pub(crate) fn butin_lache(pillard: &Flotte) -> BTreeMap<String, f64> {
    let Some(raid) = pillard.saut.as_ref().and_then(|s| s.raid.as_ref()) else {
        return BTreeMap::new();
    };
    if !raid.charge {
        return BTreeMap::new();
    }
    raid.pille
        .iter()
        .map(|(o, q)| {
            (
                o.clone(),
                q.min(pillard.soute.get(o).copied().unwrap_or(0.0)),
            )
        })
        .filter(|(_, q)| *q > 1e-9)
        .collect()
}

/// D1173 : l'intercepteur charge le minerai repris, dans la place libre de sa soute ; le reste est perdu. Rend ce qu'il a
/// pris.
fn reprendre(
    d: &Donnees,
    flotte: &mut Flotte,
    repris: &BTreeMap<String, f64>,
) -> BTreeMap<String, f64> {
    let mut libre = (flotte.soute_max_kg(d) - flotte.fret_kg(d)).max(0.0);
    let mut pris = BTreeMap::new();
    for (objet, q) in repris {
        let poids = d.poids_kg(objet).max(1e-9);
        let n = q.min(libre / poids);
        if n > 1e-9 {
            *flotte.soute.entry(objet.clone()).or_insert(0.0) += n;
            libre -= n * poids;
            pris.insert(objet.clone(), n);
        }
    }
    pris
}

/// Les points où l'on cherche à rattraper le pillard, le long de sa route.
const ESSAIS: usize = 24;

/// La route d'un raid, de la Métropole d'escale (`depuis`) à la base visée : tout droit, ou par son détour (D1803).
pub fn route(depuis: Point, raid: &RaidEnRoute) -> Chemin {
    raid.chemin(depuis)
}

/// Où est le pillard à cet instant.
pub fn position(chemin: &Chemin, raid: &RaidEnRoute, instant: i64) -> Point {
    let total = trajets::longueur(chemin);
    let part = (instant - raid.depart) as f64 / (raid.arrivee - raid.depart).max(1) as f64;
    trajets::point_a(chemin, total * part.clamp(0.0, 1.0))
}

/// D1135 : le tronçon où l'on peut rattraper le pillard : l'aller jusqu'à la base, ou le retour chargé jusqu'à l'escale.
fn troncon(raid: &RaidEnRoute) -> (i64, i64) {
    match raid.demi_tour {
        Some(t) if raid.charge => (t, raid.fin()),
        _ => (raid.depart, raid.arrivee),
    }
}

/// Où est le pillard à cet instant, à l'aller comme au retour chargé (D1135).
fn position_sur(chemin: &Chemin, depuis: Point, raid: &RaidEnRoute, instant: i64) -> Point {
    if raid.charge {
        raid.position(depuis, instant)
    } else {
        position(chemin, raid, instant)
    }
}

/// Cherche où la flotte `numero` peut rattraper le pillard : le premier point de sa route qu'elle
/// atteint avant lui, avant qu'il n'arrive à la base visée. Rend le trajet, le point et l'heure de
/// la rencontre ; aucun si elle arrive trop tard partout.
pub fn rencontre(
    d: &Donnees,
    etat: &EtatBase,
    numero: usize,
    depuis: Point,
    raid: &RaidEnRoute,
    maintenant: i64,
) -> Result<Option<(Trajet, Point, i64)>, Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    let flotte = etat
        .flottes
        .get(numero)
        .filter(|f| !f.vaisseaux.is_empty())
        .ok_or(Refus::EmplacementVide)?;
    if flotte.saut.is_some() {
        return Err(Refus::PasSurPlace);
    }
    if combat::combattants(d, flotte).is_empty() {
        return Err(Refus::SansArme);
    }
    // Un pillard qui a fait demi-tour (D693) ne se poursuit plus : il rentre. D1135 : celui qui rentre chargé de son
    // raid, si, jusqu'à son escale.
    let (de, a) = troncon(raid);
    if a <= maintenant || (raid.demi_tour.is_some() && !raid.charge) {
        return Ok(None);
    }
    let chemin = route(depuis, raid);
    let debut = maintenant.max(de);
    for k in 1..ESSAIS {
        // L'heure où le pillard passe à ce point : avant son arrivée (à la base, ou à l'escale), jamais là.
        let quand = debut + (a - debut) * k as i64 / ESSAIS as i64;
        if quand <= maintenant {
            continue;
        }
        let point = position_sur(&chemin, depuis, raid, quand);
        let Some(trajet) = crate::flottes::preparer(d, etat, numero, point, maintenant)
            .filter(|t| t.maree.is_none())
        else {
            continue;
        };
        if trajet.arrivee <= quand {
            return Ok(Some((trajet, point, quand)));
        }
    }
    Ok(None)
}

/// La flotte `numero` part se mettre en embuscade au point voulu (D691, D52) ; rend son heure
/// d'arrivée (maintenant si elle y est déjà).
pub fn embusquer(
    d: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    point: Point,
    maintenant: i64,
) -> Result<i64, Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    let flotte = etat
        .flottes
        .get(numero)
        .filter(|f| !f.vaisseaux.is_empty())
        .ok_or(Refus::EmplacementVide)?;
    if flotte.saut.is_some() {
        return Err(Refus::PasSurPlace);
    }
    if combat::combattants(d, flotte).is_empty() {
        return Err(Refus::SansArme);
    }
    flotte.depart_possible(d)?;
    let deja = flotte.position_a(maintenant);
    let arrivee = if trajets::distance(deja, point) <= d.flottes.regles.portee_u {
        etat.flottes[numero].arreter(maintenant);
        maintenant
    } else {
        let trajet = crate::flottes::trajet_ou_refus(d, etat, numero, point, maintenant)?;
        if trajet.maree.is_some() {
            return Err(Refus::LieuInaccessible);
        }
        let arrivee = trajet.arrivee;
        etat.flottes[numero].partir(trajet, maintenant);
        arrivee
    };
    etat.flottes[numero].embuscade = Some(Embuscade { point });
    // D1748.
    crate::capitale::accorder(d, etat, "derriere_le_buisson", maintenant);
    Ok(arrivee)
}

/// Les points de la route du pillard où l'on regarde s'il passe près de l'embuscade.
const GUET: usize = 48;

/// Si la route du raid passe à portée de la flotte en embuscade, une fois qu'elle y est : où et
/// quand elle l'engage. Aucune si elle n'est pas en embuscade, déjà sur une autre proie, ou si le
/// pillard passe trop loin ou trop tôt.
pub fn guet(
    d: &Donnees,
    flotte: &Flotte,
    depuis: Point,
    raid: &RaidEnRoute,
    maintenant: i64,
) -> Option<(Point, i64)> {
    let e = flotte.embuscade.as_ref()?;
    if flotte.saut.is_some()
        || flotte
            .poursuite
            .as_ref()
            .is_some_and(|p| p.rencontre > maintenant)
        || (raid.demi_tour.is_some() && !raid.charge)
    {
        return None;
    }
    let prete = flotte.trajet.as_ref().map_or(maintenant, |t| t.arrivee);
    let chemin = route(depuis, raid);
    let rayon = d.flottes.combat.raid.rayon_embuscade_u;
    let (de, a) = troncon(raid);
    (1..GUET)
        .map(|k| de + (a - de) * k as i64 / GUET as i64)
        .filter(|&quand| quand > prete.max(maintenant))
        .find(|&quand| {
            trajets::distance(position_sur(&chemin, depuis, raid, quand), e.point) <= rayon
        })
        .map(|quand| (e.point, quand))
}

/// La flotte part couper la route du pillard.
pub fn partir(
    etat: &mut EtatBase,
    numero: usize,
    trajet: Trajet,
    poursuite: Poursuite,
    maintenant: i64,
) {
    if let Some(flotte) = etat.flottes.get_mut(numero) {
        flotte.partir(trajet, maintenant);
        flotte.poursuite = Some(poursuite);
    }
}

/// Vrai si la flotte est au rendez-vous de sa poursuite du raid `raid`.
pub fn au_rendez_vous(d: &Donnees, flotte: &Flotte, raid: i64) -> bool {
    flotte.poursuite.as_ref().is_some_and(|p| {
        p.raid == raid
            && flotte
                .trajet
                .as_ref()
                .is_none_or(|t| t.arrivee <= p.rencontre)
            && trajets::distance(flotte.position_a(p.rencontre), p.point)
                <= d.flottes.regles.portee_u
    })
}

/// Joue l'interception : la flotte `numero` de l'intercepteur attaque la flotte `numero_pillard` du
/// pillard ; ne change rien.
pub fn jouer(
    d: &Donnees,
    flotte: &Flotte,
    numero: usize,
    pillard: &Flotte,
    numero_pillard: usize,
    instant: i64,
) -> Combat {
    let mut unites = Vec::new();
    let mut profils: Vec<Profil> = Vec::new();
    let mut sante = Vec::new();
    for (camp, f) in [(Camp::Assaillant, flotte), (Camp::Defenseur, pillard)] {
        let mut soute = f.reserve();
        for i in combat::combattants(d, f) {
            let v = &f.vaisseaux[i];
            unites.push(UniteCombat {
                camp,
                genre: "tank".into(),
                vaisseau: Some(i),
                modele: Some(v.modele.clone()),
            });
            profils.push(soute.profil(d, v));
            sante.push(1.0 - v.degats_pct.clamp(0.0, 100.0) / 100.0);
        }
    }
    let regle = Cible {
        genre: "tank",
        gardes: &[],
        gardes_max: 0,
    };
    let lieu = flotte.poursuite.as_ref().map(|p| p.point);
    let meteo = crate::dangers::meteo(
        d,
        lieu.unwrap_or_else(|| flotte.position_a(instant)),
        instant,
    );
    let (sante, salves) = combat::echanger(
        d,
        &unites,
        &profils,
        sante,
        &regle,
        Hasard::nouveau(instant, 0x1c7 + numero_pillard, numero),
        meteo.as_ref(),
    );
    let fin = sante.last().cloned().unwrap_or_default();
    let flotte_detruite = !combat::debout(&unites, &fin, Camp::Assaillant);
    let pillard_detruit = !combat::debout(&unites, &fin, Camp::Defenseur);
    Combat {
        train: None,
        horde: None,
        structure: None,
        instant,
        ruche: 0,
        niveau: 0,
        flotte: numero,
        unites,
        sante,
        salves,
        ruche_detruite: false,
        lieu,
        flotte_detruite,
        defense: None,
        raid: None,
        interception: Some(IssueInterception {
            intercepteur: String::new(),
            pillard: String::new(),
            planete_pillard: String::new(),
            flotte_pillard: numero_pillard,
            cible: String::new(),
            planete: d.planete.clone(),
            pillard_detruit,
            prime_tx: 0,
            embuscade: flotte.poursuite.as_ref().is_some_and(|p| p.embuscade),
            prime_ligue_tx: 0,
            soin_ligue_tx: 0,
            repris: if pillard_detruit && !flotte_detruite {
                butin_lache(pillard)
            } else {
                BTreeMap::new()
            },
            charge: pillard
                .saut
                .as_ref()
                .and_then(|s| s.raid.as_ref())
                .is_some_and(|r| r.charge),
        }),
        meteo,
        modeles: Vec::new(),
    }
}

/// Vrai si le pillard a perdu de son état dans ce combat.
pub fn touche(combat: &Combat) -> bool {
    let (Some(avant), Some(apres)) = (combat.sante.first(), combat.sante.last()) else {
        return false;
    };
    combat
        .unites
        .iter()
        .enumerate()
        .any(|(k, u)| u.camp == Camp::Defenseur && apres[k] < avant[k] - 1e-9)
}

/// Les dégâts du combat sur les véhicules d'un camp.
pub(crate) fn blesser(flotte: &mut Flotte, combat: &Combat, camp: Camp) {
    let fin = combat.sante.last().cloned().unwrap_or_default();
    for (u, h) in combat.unites.iter().zip(&fin) {
        if let (true, Some(i)) = (u.camp == camp, u.vaisseau) {
            if let Some(v) = flotte.vaisseaux.get_mut(i) {
                v.degats_pct = ((1.0 - h) * 100.0).clamp(0.0, 100.0);
            }
        }
    }
}

fn garder(d: &Donnees, etat: &mut EtatBase, combat: &Combat, camp: Camp) {
    combat::garder(d, etat, combat.clone(), camp);
}

/// L'intercepteur après le combat : sa flotte blessée reste au point de rencontre ; à 0 %, elle est
/// rapatriée (D40). La prime touchée s'ajoute à ses TX.
pub fn mener(d: &Donnees, etat: &mut EtatBase, numero: usize, combat: &Combat) {
    let Some(issue) = &combat.interception else {
        return;
    };
    let base = etat.position(d);
    let mut repris = BTreeMap::new();
    if let Some(flotte) = etat.flottes.get_mut(numero) {
        combat::consommer(d, flotte, combat, Camp::Assaillant);
        blesser(flotte, combat, Camp::Assaillant);
        flotte.poursuite = None;
        if combat.flotte_detruite {
            flotte.tomber(d, base);
        } else {
            repris = reprendre(d, flotte, &issue.repris);
        }
    }
    etat.tx += issue.prime_tx + issue.prime_ligue_tx;
    crate::transactions::relever(etat, combat.instant, "prime", None);
    // D1139 : arrêter un pillard (le toucher, ou le mettre à 0 %) rapporte de la réputation.
    if !combat.flotte_detruite && (issue.pillard_detruit || touche(combat)) {
        let gain = d.capitale.reputation.interception;
        crate::capitale::reputation(etat, "interception", gain, combat.instant);
    }
    let raconte = crate::journal::Evenement::InterceptionMenee {
        flotte: numero,
        pillard: issue.pillard.clone(),
        pillard_detruit: issue.pillard_detruit,
        flotte_detruite: combat.flotte_detruite,
        prime_tx: issue.prime_tx,
        prime_ligue_tx: issue.prime_ligue_tx,
        soin_ligue_tx: issue.soin_ligue_tx,
        repris: repris.clone(),
        charge: issue.charge,
    };
    crate::journal::noter(etat, combat.instant, raconte);
    // Son rapport dit ce qu'il a vraiment chargé (D1831), pas ce que le pillard a laissé.
    let mut garde = combat.clone();
    if let Some(issue) = garde.interception.as_mut() {
        issue.repris = repris;
    }
    garder(d, etat, &garde, Camp::Assaillant);
}

/// Le pillard après le combat : ses véhicules blessés continuent vers la base visée ; à 0 %, la
/// flotte perd sa soute et elle est rapatriée, sans raid (D40).
pub fn subir(d: &Donnees, etat: &mut EtatBase, combat: &Combat) {
    let Some(issue) = &combat.interception else {
        return;
    };
    let base = etat.position(d);
    let numero = issue.flotte_pillard;
    if let Some(flotte) = etat.flottes.get_mut(numero) {
        blesser(flotte, combat, Camp::Defenseur);
        if issue.pillard_detruit {
            flotte.tomber(d, base);
            flotte.saut = None;
        } else {
            // D1811 : un Support lui a repris une part de son butin.
            for (objet, q) in &issue.repris {
                if let Some(reste) = flotte.soute.get_mut(objet) {
                    *reste = (*reste - q).max(0.0);
                }
                if let Some(raid) = flotte.saut.as_mut().and_then(|s| s.raid.as_mut()) {
                    if let Some(reste) = raid.pille.get_mut(objet) {
                        *reste = (*reste - q).max(0.0);
                    }
                }
            }
            flotte.soute.retain(|_, q| *q > 1e-9);
        }
    }
    let raconte = crate::journal::Evenement::Interceptee {
        flotte: numero,
        intercepteur: issue.intercepteur.clone(),
        cible: issue.cible.clone(),
        flotte_detruite: issue.pillard_detruit,
        charge: issue.charge,
    };
    crate::journal::noter(etat, combat.instant, raconte);
    garder(d, etat, combat, Camp::Defenseur);
}

/// Le pillard poursuivi par la flotte `numero` a fait demi-tour à temps (D693) : la poursuite
/// s'arrête là où en est la flotte (une embuscade reste tendue), et le Canal Radio le dit.
pub fn semee(etat: &mut EtatBase, numero: usize, pillard: &str, instant: i64) {
    let Some(flotte) = etat.flottes.get_mut(numero) else {
        return;
    };
    flotte.poursuite = None;
    let raconte = crate::journal::Evenement::PillardEchappe {
        flotte: numero,
        pillard: pillard.to_string(),
    };
    crate::journal::noter(etat, instant, raconte);
}

/// L'alerte d'interception (D43, D692) : si la flotte `numero` du pillard porte un radar de bord, le
/// Canal Radio la prévient qu'`intercepteur` la prend en chasse et de l'heure de la rencontre. Rend
/// vrai si l'alerte est donnée ; sans radar, le pillard découvre l'interception au rapport de combat.
pub fn alerter(
    etat: &mut EtatBase,
    numero: usize,
    intercepteur: &str,
    (rencontre, embuscade): (i64, bool),
    instant: i64,
) -> bool {
    if !etat.flottes.get(numero).is_some_and(Flotte::detecte) {
        return false;
    }
    let alerte = crate::journal::Evenement::Poursuivie {
        flotte: numero,
        intercepteur: intercepteur.to_string(),
        rencontre,
        embuscade,
    };
    crate::journal::noter(etat, instant, alerte);
    true
}

/// La base visée apprend qu'un colon a coupé la route du pillard.
pub fn prevenir(etat: &mut EtatBase, combat: &Combat) {
    let Some(issue) = &combat.interception else {
        return;
    };
    let raconte = crate::journal::Evenement::RaidIntercepte {
        intercepteur: issue.intercepteur.clone(),
        pillard: issue.pillard.clone(),
        pillard_detruit: issue.pillard_detruit,
        charge: issue.charge,
    };
    crate::journal::noter(etat, combat.instant, raconte);
}

#[cfg(test)]
mod tests_embuscade {
    use super::*;
    use crate::donnees::donnees_de;
    use crate::etat::TUTO_FINI;
    use crate::flottes::Vaisseau;

    pub(super) fn armee(d: &Donnees) -> EtatBase {
        let mut e = EtatBase::neuve_avec(d, 0);
        e.tutoriel = TUTO_FINI;
        let mut v = Vaisseau::d_usine(d, "buggy");
        for (eq, objet, n) in [
            ("veh_poste", "ia_bord", 1.0),
            ("veh_generateur", "cellule_energie", 3.0),
            ("veh_moteur", "moteur_m4", 1.0),
            ("veh_combat", crate::armes::VIEUX_STOCK, 2.0),
        ] {
            if !v.equipements.iter().any(|x| x == eq) {
                v.equipements.push(eq.into());
            }
            v.contenus
                .insert(eq.into(), [(objet.to_string(), n)].into());
        }
        let mut f = Flotte::vide(e.position(d));
        // D1129 : à sec, une flotte ne part pas.
        f.soute.insert("carburant".into(), 200.0);
        f.vaisseaux.push(v);
        f.soute.insert("munitions_magique".into(), 1_000.0);
        e.flottes = vec![f];
        e
    }

    pub(super) fn raid(depuis: Point, vers: Point) -> RaidEnRoute {
        let _ = depuis;
        RaidEnRoute {
            base: "cible".into(),
            nom: "Avant-poste de Vera".into(),
            point: vers,
            depart: 1_000,
            arrivee: 1_000 + 4_800,
            demi_tour: None,
            charge: false,
            pille: Default::default(),
            detour: Vec::new(),
            eclaireur: false,
        }
    }

    #[test]
    fn l_embuscade_engage_le_pillard_qui_passe() {
        let d = donnees_de("teide");
        let mut e = armee(d);
        let ici = e.position(d);
        let depuis = [ici[0] - 400.0, ici[1]];
        let vers = [ici[0] + 400.0, ici[1]];
        // Sur place : pas de trajet, en embuscade tout de suite.
        assert_eq!(embusquer(d, &mut e, 0, ici, 900), Ok(900));
        assert_eq!(e.hauts_faits[0].id, "derriere_le_buisson");
        let r = raid(depuis, vers);
        let (point, quand) =
            guet(d, &e.flottes[0], depuis, &r, 900).expect("le pillard passe à portée");
        assert_eq!(point, ici);
        assert!(quand > r.depart && quand < r.arrivee);
        // Un pillard qui fait demi-tour ne passera plus (D693).
        let mut rentre = r.clone();
        rentre.demi_tour = Some(1_200);
        assert!(guet(d, &e.flottes[0], depuis, &rentre, 900).is_none());
        // D1135 : celui qui rentre chargé de son raid, si : on l'attend sur le chemin du retour.
        let mut charge = r.clone();
        charge.depart = 1_000 - 4_800;
        charge.arrivee = 1_000;
        charge.demi_tour = Some(1_000);
        charge.charge = true;
        let (_, quand) = guet(d, &e.flottes[0], depuis, &charge, 900).expect("il repasse");
        assert!(quand > 1_000 && quand < charge.fin());
        // Une route loin de là ne passe pas à portée.
        let loin = raid(
            [ici[0] - 400.0, ici[1] + 800.0],
            [ici[0] + 400.0, ici[1] + 800.0],
        );
        assert!(guet(
            d,
            &e.flottes[0],
            [ici[0] - 400.0, ici[1] + 800.0],
            &loin,
            900
        )
        .is_none());
        // Un autre ordre lève l'embuscade.
        e.flottes[0].arreter(950);
        assert!(guet(d, &e.flottes[0], depuis, &r, 950).is_none());
    }

    #[test]
    fn le_radar_previent_le_pillard_pris_en_chasse() {
        let d = donnees_de("teide");
        let mut e = armee(d);
        // Sans radar : rien au journal, il le découvrira au rapport (D43).
        let avant = e.journal.len();
        assert!(!alerter(&mut e, 0, "Vera", (5_000, false), 1_200));
        assert_eq!(e.journal.len(), avant);
        // Avec le radar de bord : le Canal Radio dit qui, et quand (D692).
        let v = &mut e.flottes[0].vaisseaux[0];
        v.equipements.push(crate::flottes::RADAR.into());
        assert!(!e.flottes[0].detecte());
        let v = &mut e.flottes[0].vaisseaux[0];
        v.contenus.insert(
            crate::flottes::RADAR.into(),
            [(crate::flottes::OBJET_RADAR.to_string(), 1.0)].into(),
        );
        assert!(e.flottes[0].vaisseaux[0].fonctionne(d).is_ok());
        assert!(alerter(&mut e, 0, "Vera", (5_000, true), 1_200));
        // D1748 : puis Clignotant, son badge.
        let dernier = e.journal.iter().rev().nth(1).expect("une alerte");
        assert_eq!(dernier.instant, 1_200);
        assert_eq!(e.hauts_faits.last().unwrap().id, "clignotant");
        assert_eq!(
            dernier.quoi,
            crate::journal::Evenement::Poursuivie {
                flotte: 0,
                intercepteur: "Vera".into(),
                rencontre: 5_000,
                embuscade: true,
            }
        );
        // Une flotte qui n'existe pas n'a pas de radar.
        assert!(!alerter(&mut e, 3, "Vera", (5_000, false), 1_200));
    }

    #[test]
    fn sans_arme_pas_d_embuscade() {
        let d = donnees_de("teide");
        let mut e = armee(d);
        e.flottes[0].vaisseaux[0].contenus.remove("veh_combat");
        e.flottes[0].vaisseaux[0]
            .equipements
            .retain(|x| x != "veh_combat");
        let ici = e.position(d);
        assert_eq!(embusquer(d, &mut e, 0, ici, 900), Err(Refus::SansArme));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees_de;
    use crate::flottes::Vaisseau;

    /// Un Buggy complet, armé de `tourelles` tourelles.
    fn buggy(d: &Donnees, tourelles: usize) -> Vaisseau {
        let mut v = Vaisseau::d_usine(d, "buggy");
        for (e, objet, n) in [
            ("veh_poste", "ia_bord", 1.0),
            ("veh_generateur", "cellule_energie", 3.0),
            ("veh_moteur", "moteur_m4", 1.0),
            ("veh_combat", crate::armes::VIEUX_STOCK, tourelles as f64),
        ] {
            if !v.equipements.iter().any(|x| x == e) {
                v.equipements.push(e.into());
            }
            v.contenus.insert(e.into(), [(objet.to_string(), n)].into());
        }
        v
    }

    /// Une colonie d'Aliare avec une flotte armée garée chez elle, et le raid qui la vise.
    fn situation(tourelles: usize) -> (EtatBase, Point, RaidEnRoute) {
        let d = donnees_de("aliare");
        let mut etat = EtatBase::arrivee_sur("aliare", 1_000);
        etat.tutoriel = TUTO_LIBRE;
        let chez_lui = etat.position(d);
        let mut f = Flotte::vide(chez_lui);
        // D1129 : à sec, une flotte ne part pas.
        f.soute.insert("carburant".into(), 200.0);
        for _ in 0..3 {
            f.vaisseaux.push(buggy(d, tourelles));
        }
        f.soute.insert("munitions_magique".into(), 100.0);
        etat.flottes = vec![f];
        let depuis = d.carte.villes["cendrelune"];
        let raid = RaidEnRoute {
            base: "b".into(),
            nom: "Avant-poste de Cible".into(),
            point: chez_lui,
            depart: 1_000,
            arrivee: 1_000 + 600,
            demi_tour: None,
            charge: false,
            pille: Default::default(),
            detour: Vec::new(),
            eclaireur: false,
        };
        (etat, depuis, raid)
    }

    #[test]
    fn on_rattrape_le_pillard_avant_sa_cible() {
        let d = donnees_de("aliare");
        let (mut etat, depuis, raid) = situation(2);
        assert_eq!(etat.flottes[0].depart_possible(d), Ok(()));
        let (trajet, point, quand) = rencontre(d, &etat, 0, depuis, &raid, 1_000)
            .unwrap()
            .expect("garée sur sa route, la flotte le rattrape");
        assert!(quand > 1_000 && quand < raid.arrivee);
        assert!(trajet.arrivee <= quand);
        // Le point est bien sur la route du pillard, là où il passe à cette heure.
        let chemin = route(depuis, &raid);
        assert!(trajets::distance(position(&chemin, &raid, quand), point) < 1e-6);
        let poursuite = Poursuite {
            raid: 7,
            pillard: "Avant-poste de Pillard".into(),
            planete: "teide".into(),
            cible: raid.nom.clone(),
            point,
            rencontre: quand,
            embuscade: false,
        };
        partir(&mut etat, 0, trajet, poursuite, 1_000);
        assert!(au_rendez_vous(d, &etat.flottes[0], 7));
        assert!(!au_rendez_vous(d, &etat.flottes[0], 8));
        // Un autre ordre abandonne la poursuite.
        etat.flottes[0].arreter(1_001);
        assert!(etat.flottes[0].poursuite.is_none());
    }

    #[test]
    fn trop_tard_on_ne_le_rattrape_plus() {
        let d = donnees_de("aliare");
        let (etat, depuis, raid) = situation(2);
        assert_eq!(
            rencontre(d, &etat, 0, depuis, &raid, raid.arrivee - 1).unwrap(),
            None
        );
        assert_eq!(
            rencontre(d, &etat, 0, depuis, &raid, raid.arrivee).unwrap(),
            None
        );
        // Une flotte sans arme (ni tourelle, ni Poste de combat pour l'arme de bord, D975) ne part pas.
        let (mut sans, depuis, raid) = situation(0);
        for v in &mut sans.flottes[0].vaisseaux {
            v.contenus.remove("veh_combat");
            v.equipements.retain(|e| e != "veh_combat");
        }
        assert_eq!(
            rencontre(d, &sans, 0, depuis, &raid, 1_000),
            Err(Refus::SansArme)
        );
    }

    /// D1173 (Preda, 17/12, Q-K216 : « le minerai repris au pillard va à l'intercepteur ») : le pillard abattu sur le
    /// chemin du retour lâche le minerai volé qu'il porte encore ; l'intercepteur en prend ce qui tient dans sa soute.
    #[test]
    fn le_minerai_repris_au_pillard_va_a_l_intercepteur() {
        let d = donnees_de("teide");
        let mut pillard = Flotte::vide([0.0, 0.0]);
        let mut r = super::tests_embuscade::raid([0.0, 0.0], [100.0, 0.0]);
        r.pille.insert("ferrite".into(), 300.0);
        r.pille.insert("cuprite".into(), 40.0);
        pillard.saut = Some(crate::flottes::Saut {
            ville: "cendrelune".into(),
            depart: 0,
            arrivee: 10,
            retour: false,
            alerte: false,
            risque_pct: 0.0,
            resolu: true,
            zone: None,
            raid: Some(r),
            pillage: None,
            iris: false,
        });
        pillard.soute.insert("ferrite".into(), 200.0);
        pillard.soute.insert("munitions_magique".into(), 20.0);
        // À l'aller, il n'a rien volé : rien à reprendre.
        assert!(butin_lache(&pillard).is_empty());
        // Au retour chargé : ce qu'il a volé et porte encore (la cuprite est déjà partie).
        pillard.saut.as_mut().unwrap().raid.as_mut().unwrap().charge = true;
        let lache = butin_lache(&pillard);
        assert_eq!(lache, [("ferrite".to_string(), 200.0)].into());
        // L'intercepteur le charge, dans la place libre de sa soute ; le reste est perdu.
        let mut e = super::tests_embuscade::armee(d);
        let flotte = &mut e.flottes[0];
        flotte.soute.remove("munitions_magique");
        let libre = flotte.soute_max_kg(d) - flotte.fret_kg(d);
        let pris = reprendre(d, flotte, &lache);
        let kg: f64 = pris.iter().map(|(o, q)| q * d.poids_kg(o)).sum();
        assert!(kg > 0.0 && kg <= libre + 1e-6, "{kg} / {libre}");
        assert_eq!(
            flotte.soute.get("ferrite").copied(),
            pris.get("ferrite").copied()
        );
        let beaucoup = [("ferrite".to_string(), 1e9)].into();
        reprendre(d, flotte, &beaucoup);
        assert!((flotte.fret_kg(d) - flotte.soute_max_kg(d)).abs() < 1e-6);
    }

    /// D1810, D1811 : un Support blesse un pillard qui rentre chargé : sa ligue paie chaque point ôté, et il reprend la même
    /// part du butin ; ce que le pillard perd, c'est ce que l'intercepteur a repris.
    #[test]
    fn un_support_touche_sa_prime_et_reprend_du_butin() {
        let d = donnees_de("aliare");
        let (mut ici, _, raid) = situation(3);
        let teide = crate::donnees::donnees();
        let mut pillard = EtatBase::neuve(1_000);
        let mut f = Flotte::vide([0.0, 0.0]);
        for _ in 0..6 {
            f.vaisseaux.push(buggy(teide, 3));
        }
        let mut charge = raid.clone();
        charge.charge = true;
        charge.pille.insert("ferrite".into(), 20.0);
        f.saut = Some(crate::flottes::Saut {
            ville: "cendrelune".into(),
            depart: 0,
            arrivee: 10,
            retour: false,
            alerte: false,
            risque_pct: 0.0,
            resolu: true,
            zone: None,
            raid: Some(charge),
            pillage: None,
            iris: false,
        });
        f.soute.insert("ferrite".into(), 20.0);
        pillard.flottes.push(f);
        let fl = pillard.flottes[0].clone();
        let mut combat = jouer(d, &ici.flottes[0], 0, &fl, 0, 1_300);
        crate::metiers::servir(d, &ici, &fl, true, &mut combat);
        let issue = combat.interception.clone().unwrap();
        assert_eq!((issue.prime_ligue_tx, issue.repris.len()), (0, 0));
        ici.ligue = Some(crate::types::Ligue::Support);
        crate::metiers::servir(d, &ici, &fl, true, &mut combat);
        let (points, debut) = crate::metiers::points_otes(&combat, Camp::Defenseur, None);
        assert!(
            points > 0.0 && (debut - 600.0).abs() < 1e-6,
            "{points} / {debut}"
        );
        let issue = combat.interception.clone().unwrap();
        // D1824 : avec les réparations de ses véhicules, au prix de la base.
        assert!(issue.soin_ligue_tx > 0);
        assert_eq!(
            issue.prime_ligue_tx - issue.soin_ligue_tx,
            (points * d.metiers.support.prime_par_point_tx).floor() as i64
        );
        assert!(!issue.pillard_detruit);
        // Le chasseur est tombé : la prime reste, le butin non. Debout, il en reprendrait sa part.
        if combat.flotte_detruite {
            assert!(issue.repris.is_empty());
            combat.flotte_detruite = false;
            crate::metiers::servir(d, &ici, &fl, true, &mut combat);
        }
        let repris = combat.interception.as_ref().unwrap().repris["ferrite"];
        assert!((repris - 20.0 * points / debut).abs() < 1e-9);
        let tx = ici.tx;
        mener(d, &mut ici, 0, &combat);
        assert_eq!(ici.tx, tx + issue.prime_ligue_tx);
        subir(teide, &mut pillard, &combat);
        assert!((pillard.flottes[0].soute["ferrite"] - (20.0 - repris)).abs() < 1e-9);
        // Sa propre colonie visée : il se défend, la ligue ne paie pas.
        crate::metiers::servir(d, &ici, &fl, false, &mut combat);
        assert_eq!(combat.interception.as_ref().unwrap().prime_ligue_tx, 0);
    }

    #[test]
    fn l_interception_blesse_le_pillard_et_paie_la_prime() {
        let d = donnees_de("aliare");
        let (mut ici, _, raid) = situation(3);
        ici.flottes[0].poursuite = Some(Poursuite {
            raid: 7,
            pillard: "Avant-poste de Pillard".into(),
            planete: "teide".into(),
            cible: raid.nom.clone(),
            point: raid.point,
            rencontre: 1_300,
            embuscade: false,
        });
        // Le pillard : un seul Buggy, peu armé, en route vers la colonie.
        let teide = crate::donnees::donnees();
        let mut pillard = EtatBase::neuve(1_000);
        let mut f = Flotte::vide([0.0, 0.0]);
        f.vaisseaux.push(buggy(teide, 1));
        f.saut = Some(crate::flottes::Saut {
            ville: "cendrelune".into(),
            depart: 0,
            arrivee: 10,
            retour: false,
            alerte: false,
            risque_pct: 0.0,
            resolu: true,
            zone: None,
            raid: Some(raid.clone()),
            pillage: None,
            iris: false,
        });
        f.soute.insert("ferrite".into(), 50.0);
        f.soute.insert("munitions_magique".into(), 20.0);
        pillard.flottes.push(f);
        let mut combat = jouer(d, &ici.flottes[0], 0, &pillard.flottes[0], 0, 1_300);
        assert!(touche(&combat));
        assert_eq!(combat.lieu, Some(raid.point));
        // Le même combat se rejoue à l'identique.
        assert_eq!(
            jouer(d, &ici.flottes[0], 0, &pillard.flottes[0], 0, 1_300),
            combat
        );
        let issue = combat.interception.as_mut().unwrap();
        issue.prime_tx = 120;
        let detruit = issue.pillard_detruit;
        let tx = ici.tx;
        mener(d, &mut ici, 0, &combat);
        assert_eq!(ici.tx, tx + 120);
        assert!(ici.flottes[0].poursuite.is_none());
        subir(teide, &mut pillard, &combat);
        let f = &pillard.flottes[0];
        assert!(f.vaisseaux[0].degats_pct > 0.0);
        if detruit {
            assert!(f.saut.is_none() && f.soute.is_empty());
        } else {
            assert!(f.saut.as_ref().unwrap().raid.is_some());
        }
        prevenir(&mut ici, &combat);
        // D1748 : le pillard tombé, À votre santé suit le message ; D1749 : la prime a déjà valu Mercenaire.
        let sauve = usize::from(detruit);
        assert_eq!(ici.hauts_faits.len(), 1 + sauve);
        assert!(matches!(
            ici.journal.iter().rev().nth(sauve).unwrap().quoi,
            crate::journal::Evenement::RaidIntercepte { .. }
        ));
    }
}
