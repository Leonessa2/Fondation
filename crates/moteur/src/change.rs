//! Les monnaies et le bureau de change (D987 ; Jonathan, 14/12, R10 : « la monnaie fixe de référence est le Px, les
//! monnaies de chaque planète fluctuent » ; réponse : un bureau de change dans chaque Capitale, avec des frais ; les
//! Traders changent moins cher dans leur Bourse).
//!
//! Chaque planète a ses TX ; le colon tient ceux de sa planète (`tx`, ce que toute l'interface appelle « TX ») et, à
//! part, des TX d'autres planètes et des Px (`devises`). Le TX d'une planète vaut un peu plus ou un peu moins d'un Px
//! selon le jour (une marche lente, la même pour tous, rappelée vers 1) ; le Px ne bouge jamais. Les actions d'une
//! autre planète se paient dans sa monnaie.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::{Donnees, PLANETES_OUVERTES};
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::types::{IdBatiment, Ligue};

/// La monnaie de référence, fixe.
pub const PX: &str = "px";
const JOUR_S: i64 = 86_400;

/// Les règles du change. PROVISOIRE (Q-K185) : tous les chiffres.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesChange {
    /// Les frais du bureau de change de la Capitale, en % de ce qui est changé.
    pub frais_pct: f64,
    /// Ceux de la Bourse d'un Trader.
    pub frais_bourse_pct: f64,
    /// Le plus qu'un TX s'écarte en un jour, en %.
    pub volatilite_pct: f64,
    /// La part de l'écart qui revient chaque jour vers 1 Px.
    pub rappel: f64,
}

/// Une monnaie connue : le Px ou une planète ouverte.
pub fn connue(monnaie: &str) -> bool {
    monnaie == PX || PLANETES_OUVERTES.contains(&monnaie)
}

fn ecart(r: &ReglesChange, planete: &str, jour: i64) -> f64 {
    let mut x = 0.0;
    for j in 0..jour.max(0) {
        x = (1.0 - r.rappel) * x
            + r.volatilite_pct / 100.0 * crate::bourse::tirage(planete, "monnaie", j);
    }
    x
}

/// Ce que vaut une unité de cette monnaie, en Px, à cet instant (le Px : 1).
pub fn taux(d: &Donnees, monnaie: &str, instant: i64) -> f64 {
    if monnaie == PX {
        return 1.0;
    }
    let r = &d.capitale.change;
    let depuis = (instant - d.ligues.bourse.epoque).max(0);
    let jour = depuis / JOUR_S;
    let part = (depuis % JOUR_S) as f64 / JOUR_S as f64;
    let a = ecart(r, monnaie, jour);
    let b = (1.0 - r.rappel) * a
        + r.volatilite_pct / 100.0 * crate::bourse::tirage(monnaie, "monnaie", jour);
    (a + (b - a) * part).exp()
}

/// Ce que le colon tient de cette monnaie (celle de sa planète : ses TX).
pub fn solde(etat: &EtatBase, monnaie: &str) -> i64 {
    if monnaie == etat.planete {
        etat.tx
    } else {
        etat.devises.get(monnaie).copied().unwrap_or(0)
    }
}

/// Ajoute (ou retire, si négatif) `montant` de cette monnaie.
pub fn crediter(etat: &mut EtatBase, monnaie: &str, montant: i64) {
    if monnaie == etat.planete {
        etat.tx += montant;
    } else {
        let v = etat.devises.entry(monnaie.to_string()).or_insert(0);
        *v += montant;
        if *v == 0 {
            etat.devises.remove(monnaie);
        }
    }
}

/// Retire `montant` de cette monnaie, s'il y en a assez.
pub fn debiter(etat: &mut EtatBase, monnaie: &str, montant: i64) -> Result<(), Refus> {
    if solde(etat, monnaie) < montant {
        return Err(Refus::TxInsuffisants);
    }
    crediter(etat, monnaie, -montant);
    Ok(())
}

/// Les frais du change pour ce colon : ceux de la Capitale, ou ceux de sa Bourse s'il est Trader et la demande.
pub fn frais_pct(d: &Donnees, etat: &EtatBase, bourse: bool) -> Result<f64, Refus> {
    let r = &d.capitale.change;
    if !bourse {
        return Ok(r.frais_pct);
    }
    if etat.ligue != Some(Ligue::Trader) {
        return Err(Refus::LigueRequise);
    }
    if !etat.installe(IdBatiment::Bourse) || !etat.connecte(IdBatiment::Bourse) {
        return Err(Refus::PasInstalle);
    }
    Ok(r.frais_bourse_pct)
}

/// Ce que `montant` de `de` donne en `vers`, frais déduits.
pub fn recu(d: &Donnees, de: &str, vers: &str, montant: i64, frais: f64, instant: i64) -> i64 {
    let px = montant as f64 * taux(d, de, instant);
    (px / taux(d, vers, instant) * (1.0 - frais / 100.0) + 1e-9).floor() as i64
}

/// Changer `montant` de la monnaie `de` en `vers`, à la Capitale ou (Trader) à sa Bourse.
pub fn changer(
    d: &Donnees,
    etat: &mut EtatBase,
    de: &str,
    vers: &str,
    montant: i64,
    bourse: bool,
    instant: i64,
) -> Result<(), Refus> {
    if etat.tutoriel < TUTO_LIBRE || de == vers || !connue(de) || !connue(vers) {
        return Err(Refus::DemandeInvalide);
    }
    if montant <= 0 {
        return Err(Refus::QuantiteInvalide);
    }
    let frais = frais_pct(d, etat, bourse)?;
    let obtenu = recu(d, de, vers, montant, frais, instant);
    if obtenu <= 0 {
        return Err(Refus::QuantiteInvalide);
    }
    debiter(etat, de, montant)?;
    crediter(etat, vers, obtenu);
    if bourse {
        // D996 : à l'historique de la Bourse.
        crate::bourse::noter(
            d,
            etat,
            crate::bourse::GesteBourse {
                planete: de.to_string(),
                compagnie: vers.to_string(),
                nombre: obtenu as f64,
                frais_tx: (montant as f64 * frais / 100.0).round() as i64,
                ..crate::bourse::GesteBourse::simple(
                    instant,
                    crate::bourse::GenreGeste::Change,
                    montant,
                )
            },
        );
    }
    Ok(())
}

/// Ce que montre le bureau de change.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VueChange {
    /// La monnaie du colon d'abord, puis celles des autres planètes ouvertes, puis le Px.
    pub monnaies: Vec<String>,
    /// Ce que vaut une unité de chaque monnaie, en Px.
    pub taux: BTreeMap<String, f64>,
    /// L'écart de chaque taux avec il y a 24 h, en %.
    pub variations: BTreeMap<String, f64>,
    pub frais_pct: f64,
    /// Les frais à sa Bourse (un Trader qui en a une).
    #[ts(optional)]
    pub frais_bourse_pct: Option<f64>,
}

pub fn vue(d: &Donnees, etat: &EtatBase, instant: i64) -> VueChange {
    let mut monnaies = vec![etat.planete.clone()];
    monnaies.extend(
        PLANETES_OUVERTES
            .iter()
            .filter(|p| **p != etat.planete)
            .map(|p| p.to_string()),
    );
    monnaies.push(PX.to_string());
    let mut taux_ = BTreeMap::new();
    let mut variations = BTreeMap::new();
    for m in &monnaies {
        let t = taux(d, m, instant);
        taux_.insert(m.clone(), t);
        variations.insert(m.clone(), (t / taux(d, m, instant - JOUR_S) - 1.0) * 100.0);
    }
    VueChange {
        monnaies,
        taux: taux_,
        variations,
        frais_pct: d.capitale.change.frais_pct,
        frais_bourse_pct: frais_pct(d, etat, true).ok(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    const T: i64 = 1_797_206_400;

    fn colon() -> EtatBase {
        let mut etat = EtatBase::neuve(T);
        etat.tutoriel = TUTO_LIBRE;
        etat.tx = 10_000;
        etat
    }

    #[test]
    fn le_px_est_fixe_les_tx_bougent_un_peu() {
        let d = donnees();
        assert_eq!(taux(d, PX, T), 1.0);
        let r = &d.capitale.change;
        let mut bouge = false;
        for k in 0..30 {
            let t = taux(d, "teide", T + k * JOUR_S);
            assert!((t - 1.0).abs() < 0.25, "{t}");
            let hier = taux(d, "teide", T + (k - 1) * JOUR_S);
            assert!((t / hier - 1.0).abs() <= r.volatilite_pct / 100.0 * 1.1 + 0.01);
            bouge |= (t - 1.0).abs() > 1e-6;
        }
        assert!(bouge);
    }

    #[test]
    fn changer_coute_des_frais_moins_a_la_bourse() {
        let d = donnees();
        let mut etat = colon();
        let planete = etat.planete.clone();
        changer(d, &mut etat, &planete, PX, 1_000, false, T).unwrap();
        assert_eq!(etat.tx, 9_000);
        let px = solde(&etat, PX);
        let attendu = recu(d, &planete, PX, 1_000, d.capitale.change.frais_pct, T);
        assert_eq!(px, attendu);
        // Retour : on y perd les frais deux fois.
        changer(d, &mut etat, PX, &planete, px, false, T).unwrap();
        assert!(etat.tx < 10_000 && etat.tx > 9_800);
        assert_eq!(solde(&etat, PX), 0);
        // La Bourse : Trader seulement.
        assert_eq!(
            changer(d, &mut etat, &planete, "aliare", 100, true, T),
            Err(Refus::LigueRequise)
        );
        etat.ligue = Some(Ligue::Trader);
        etat.installes.push(IdBatiment::Bourse);
        let capitale = recu(d, &planete, "aliare", 1_000, d.capitale.change.frais_pct, T);
        changer(d, &mut etat, &planete, "aliare", 1_000, true, T).unwrap();
        assert!(solde(&etat, "aliare") > capitale);
        assert_eq!(
            changer(d, &mut etat, "aliare", "aliare", 1, false, T),
            Err(Refus::DemandeInvalide)
        );
    }
}
