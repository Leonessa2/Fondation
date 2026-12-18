//! Les locations des enseignes de la Métropole (D986 ; Jonathan, 14/12, N8 : « SellR : loue robot minier » ; « Open
//! Security : loue des tourelles » ; « Agency : loue des robots ouvriers à la mission pour tâche chantier ou up
//! bâtiment » ; « la location fait expirer le robot minier en cessant tout travail en cours » ; D963 : une **durée**,
//! pas une fin au changement de saison).
//!
//! - Sellr : des ROBX posés tout de suite sur la Foreuse, rendus à la fin (ils ne se retirent pas avant).
//! - Open Security : des tourelles qui tiennent le Périmètre avec les siennes, armées par l'enseigne, sans y prendre de
//!   place.
//! - Agency : une équipe d'ouvriers, à la mission : elle écourte l'attente d'un bâtiment qui vient d'être amélioré, ou
//!   fait tourner le Chantier plus vite pendant quelques heures.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::Donnees;
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::types::IdBatiment;

const JOUR_S: i64 = 86_400;

/// Un ROBX que Sellr loue.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct RobotLoue {
    pub generation: u8,
    #[ts(type = "number")]
    pub prix_jour_tx: i64,
}

/// Une tourelle qu'Open Security loue.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct TourelleLouee {
    pub objet: String,
    #[ts(type = "number")]
    pub prix_jour_tx: i64,
}

/// Les règles des locations. PROVISOIRE (Q-K184) : tous les chiffres.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesLocations {
    /// Les durées proposées, en jours réels (une saison = 7).
    pub durees_j: Vec<u32>,
    #[serde(rename = "robot")]
    pub robots: Vec<RobotLoue>,
    #[serde(rename = "tourelle")]
    pub tourelles: Vec<TourelleLouee>,
    /// Le plus de tourelles louées à la fois.
    pub tourelles_max: u32,
    /// L'équipe d'Agency sur un bâtiment : elle retire tant de % de l'attente qui reste ; son prix : base + par niveau
    /// du bâtiment.
    pub equipe_pct: f64,
    #[ts(type = "number")]
    pub equipe_tx: i64,
    #[ts(type = "number")]
    pub equipe_par_niveau_tx: i64,
    /// L'équipe d'Agency au Chantier : tant d'heures, le Chantier fabrique plus vite de tant de %.
    pub equipe_chantier_h: f64,
    pub equipe_chantier_pct: f64,
    #[ts(type = "number")]
    pub equipe_chantier_tx: i64,
    /// D994 : un robot ouvrier loué pour une recherche au Chantier, le temps qu'elle dure.
    #[ts(type = "number")]
    pub ouvrier_recherche_tx: i64,
}

/// Ce qui est loué.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "genre", rename_all = "snake_case")]
pub enum Loue {
    Robot {
        generation: u8,
    },
    Tourelle {
        objet: String,
    },
    /// L'équipe d'Agency au Chantier.
    Equipe,
}

/// Une location en cours.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Location {
    pub loue: Loue,
    pub nombre: u32,
    #[ts(type = "number")]
    pub fin: i64,
}

fn regles(d: &Donnees) -> &ReglesLocations {
    &d.metropole.locations
}

fn jours(d: &Donnees, duree: usize) -> Result<u32, Refus> {
    regles(d)
        .durees_j
        .get(duree)
        .copied()
        .ok_or(Refus::DemandeInvalide)
}

fn payer(etat: &mut EtatBase, prix: i64) -> Result<(), Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    if etat.tx < prix {
        return Err(Refus::TxInsuffisants);
    }
    etat.tx -= prix;
    Ok(())
}

/// D1191 : la fin la plus lointaine des locations de cette chose (0 s'il n'y en a pas).
pub fn fin_location(etat: &EtatBase, loue: &Loue) -> i64 {
    etat.locations
        .iter()
        .filter(|l| &l.loue == loue)
        .map(|l| l.fin)
        .max()
        .unwrap_or(0)
}

/// Les ROBX loués de cette génération, encore en location.
pub fn robots_loues(etat: &EtatBase, generation: u8) -> u32 {
    etat.locations
        .iter()
        .filter(|l| l.loue == Loue::Robot { generation })
        .map(|l| l.nombre)
        .sum()
}

/// Les tourelles louées qui tiennent le Périmètre à cet instant.
pub fn tourelles(etat: &EtatBase, instant: i64) -> Vec<String> {
    let mut v = Vec::new();
    for l in etat.locations.iter().filter(|l| l.fin > instant) {
        if let Loue::Tourelle { objet } = &l.loue {
            v.extend(std::iter::repeat_n(objet.clone(), l.nombre as usize));
        }
    }
    v
}

/// Le gain de l'équipe d'Agency au Chantier à cet instant (1 sans équipe).
pub fn facteur_chantier(d: &Donnees, etat: &EtatBase, instant: i64) -> f64 {
    let la = etat
        .locations
        .iter()
        .any(|l| l.loue == Loue::Equipe && l.fin > instant);
    if la {
        1.0 + regles(d).equipe_chantier_pct / 100.0
    } else {
        1.0
    }
}

/// Sellr : louer `nombre` ROBX de cette génération, posés tout de suite sur la Foreuse.
pub fn louer_robots(
    d: &Donnees,
    etat: &mut EtatBase,
    generation: u8,
    nombre: u32,
    duree: usize,
    instant: i64,
) -> Result<(), Refus> {
    let fiche = regles(d)
        .robots
        .iter()
        .find(|r| r.generation == generation)
        .ok_or(Refus::PasEnVente)?;
    let j = jours(d, duree)?;
    if nombre == 0 {
        return Err(Refus::QuantiteInvalide);
    }
    let places = d
        .production
        .foreuse
        .places_robots(etat.niveau(IdBatiment::Foreuse));
    if etat.foreuse.robots.len() + nombre as usize > places {
        return Err(Refus::PlusDePlace);
    }
    // D1191 : relouer ce qui est déjà loué, c'est renouveler : seulement à l'approche de la fin.
    let loue = Loue::Robot { generation };
    crate::reseaux::renouvelable(d, etat, fin_location(etat, &loue), instant)?;
    payer(etat, fiche.prix_jour_tx * i64::from(j) * i64::from(nombre))?;
    etat.foreuse
        .robots
        .extend(std::iter::repeat_n(generation, nombre as usize));
    etat.locations.push(Location {
        loue: Loue::Robot { generation },
        nombre,
        fin: instant + i64::from(j) * JOUR_S,
    });
    Ok(())
}

/// Open Security : louer `nombre` tourelles.
pub fn louer_tourelles(
    d: &Donnees,
    etat: &mut EtatBase,
    objet: &str,
    nombre: u32,
    duree: usize,
    instant: i64,
) -> Result<(), Refus> {
    let r = regles(d);
    let fiche = r
        .tourelles
        .iter()
        .find(|t| t.objet == objet)
        .ok_or(Refus::PasEnVente)?;
    let j = jours(d, duree)?;
    if nombre == 0 {
        return Err(Refus::QuantiteInvalide);
    }
    if tourelles(etat, instant).len() + nombre as usize > r.tourelles_max as usize {
        return Err(Refus::PlusDePlace);
    }
    // D1191 : relouer ce qui est déjà loué, c'est renouveler : seulement à l'approche de la fin.
    let loue = Loue::Tourelle {
        objet: objet.to_string(),
    };
    crate::reseaux::renouvelable(d, etat, fin_location(etat, &loue), instant)?;
    payer(etat, fiche.prix_jour_tx * i64::from(j) * i64::from(nombre))?;
    etat.locations.push(Location {
        loue: Loue::Tourelle {
            objet: objet.to_string(),
        },
        nombre,
        fin: instant + i64::from(j) * JOUR_S,
    });
    Ok(())
}

/// Le prix de l'équipe d'Agency sur ce bâtiment.
pub fn prix_equipe(d: &Donnees, etat: &EtatBase, batiment: IdBatiment) -> i64 {
    let r = regles(d);
    r.equipe_tx + r.equipe_par_niveau_tx * i64::from(etat.niveau(batiment))
}

/// Agency : une équipe sur un bâtiment qui attend après une amélioration ; elle retire une part de l'attente.
pub fn equipe_batiment(
    d: &Donnees,
    etat: &mut EtatBase,
    batiment: IdBatiment,
    instant: i64,
) -> Result<(), Refus> {
    let reste = etat
        .batiments
        .get(&batiment)
        .map_or(0, |b| b.fin_recharge - instant);
    if reste <= 0 {
        return Err(Refus::DemandeInvalide);
    }
    payer(etat, prix_equipe(d, etat, batiment))?;
    let gagne = (reste as f64 * regles(d).equipe_pct / 100.0).round() as i64;
    if let Some(b) = etat.batiments.get_mut(&batiment) {
        b.fin_recharge -= gagne;
    }
    Ok(())
}

/// Agency : une équipe au Chantier pendant quelques heures (une seule à la fois).
pub fn equipe_chantier(d: &Donnees, etat: &mut EtatBase, instant: i64) -> Result<(), Refus> {
    if !etat.installe(IdBatiment::Chantier) {
        return Err(Refus::PasInstalle);
    }
    if facteur_chantier(d, etat, instant) > 1.0 {
        return Err(Refus::DejaFait);
    }
    let r = regles(d);
    payer(etat, r.equipe_chantier_tx)?;
    etat.locations.push(Location {
        loue: Loue::Equipe,
        nombre: 1,
        fin: instant + (r.equipe_chantier_h * 3600.0).round() as i64,
    });
    Ok(())
}

/// La prochaine fin de location (le temps s'y arrête : la Foreuse ou le Chantier changent de cadence).
pub fn prochaine_fin(etat: &EtatBase) -> Option<i64> {
    etat.locations.iter().map(|l| l.fin).min()
}

/// Les locations finies à cet instant : les ROBX loués quittent la Foreuse, au milieu de leur travail.
pub fn expirer(etat: &mut EtatBase, instant: i64) {
    let (finies, restent): (Vec<Location>, Vec<Location>) = std::mem::take(&mut etat.locations)
        .into_iter()
        .partition(|l| l.fin <= instant);
    etat.locations = restent;
    for l in finies {
        if let Loue::Robot { generation } = l.loue {
            for _ in 0..l.nombre {
                if let Some(i) = etat.foreuse.robots.iter().rposition(|&g| g == generation) {
                    etat.foreuse.robots.remove(i);
                }
            }
        }
        crate::journal::noter(
            etat,
            l.fin,
            crate::journal::Evenement::LocationFinie {
                loue: l.loue,
                nombre: l.nombre,
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{jouer_avec, Action};
    use crate::donnees::donnees;

    const T: i64 = 1_797_206_400;

    fn colon() -> EtatBase {
        let mut etat = EtatBase::neuve(T);
        etat.tutoriel = TUTO_LIBRE;
        etat.tx = 100_000;
        etat
    }

    #[test]
    fn les_robx_loues_travaillent_puis_s_en_vont() {
        let d = donnees();
        let mut etat = colon();
        // Ses propres ROBX se retirent toujours ; ici, seul le ROBX loué est posé.
        etat.foreuse.robots.clear();
        let avant = etat.foreuse.robots.len();
        let prix = regles(d).robots[0].prix_jour_tx * i64::from(regles(d).durees_j[0]);
        jouer_avec(
            d,
            &mut etat,
            &Action::LouerRobots {
                generation: 1,
                nombre: 1,
                duree: 0,
            },
            T,
        )
        .unwrap();
        assert_eq!(etat.foreuse.robots.len(), avant + 1);
        assert_eq!(etat.tx, 100_000 - prix);
        // Un ROBX loué ne se retire pas.
        let dernier = etat.foreuse.robots.len() - 1;
        assert_eq!(
            jouer_avec(
                d,
                &mut etat,
                &Action::RetirerRobot { position: dernier },
                T + 10
            ),
            Err(Refus::RobotLoue)
        );
        let fin = etat.locations[0].fin;
        crate::temps::avancer_avec(d, &mut etat, fin + 60);
        assert_eq!(etat.foreuse.robots.len(), avant);
        assert!(etat.locations.is_empty());
    }

    #[test]
    fn les_tourelles_louees_defendent_jusqu_a_la_fin() {
        let d = donnees();
        let mut etat = colon();
        let objet = regles(d).tourelles[0].objet.clone();
        louer_tourelles(d, &mut etat, &objet, 2, 0, T).unwrap();
        assert_eq!(tourelles(&etat, T + 1).len(), 2);
        let max = regles(d).tourelles_max;
        assert_eq!(
            louer_tourelles(d, &mut etat, &objet, max, 0, T),
            Err(Refus::PlusDePlace)
        );
        let fin = etat.locations[0].fin;
        assert!(tourelles(&etat, fin).is_empty());
    }

    #[test]
    fn l_equipe_d_agency_ecourte_l_attente() {
        let d = donnees();
        let mut etat = colon();
        assert_eq!(
            equipe_batiment(d, &mut etat, IdBatiment::Foreuse, T),
            Err(Refus::DemandeInvalide)
        );
        etat.batiments
            .get_mut(&IdBatiment::Foreuse)
            .unwrap()
            .fin_recharge = T + 10_000;
        equipe_batiment(d, &mut etat, IdBatiment::Foreuse, T).unwrap();
        let reste = etat.batiments[&IdBatiment::Foreuse].fin_recharge - T;
        let attendu = 10_000 - (10_000.0 * regles(d).equipe_pct / 100.0).round() as i64;
        assert_eq!(reste, attendu);
    }
}
