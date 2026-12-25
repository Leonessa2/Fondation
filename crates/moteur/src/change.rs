//! Les monnaies et le bureau de change (D987 ; Preda, 14/12, R10 : « la monnaie fixe de référence est le Px, les
//! monnaies de chaque planète fluctuent » ; réponse : un bureau de change dans chaque Capitale, avec des frais ; les
//! Traders changent moins cher dans leur Bourse).
//!
//! Chaque planète a ses TX ; le colon tient ceux de sa planète (`tx`, ce que toute l'interface appelle « TX ») et, à
//! part, des TX d'autres planètes et des Px (`devises`). Le TX d'une planète vaut un peu plus ou un peu moins d'un Px
//! selon le jour (D1850 : le marché commun, [`crate::cotations`]) ; le Px ne bouge jamais. Les actions d'une autre
//! planète se paient dans sa monnaie.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::{Donnees, PLANETES_OUVERTES};
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::types::{IdBatiment, Ligue};

/// La monnaie de référence, fixe.
pub const PX: &str = "px";

/// Les règles du change. PROVISOIRE (Q-K185) : tous les chiffres.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesChange {
    /// Les frais du bureau de change de la Capitale, en % de ce qui est changé.
    pub frais_pct: f64,
    /// Ceux de la Bourse d'un Trader.
    pub frais_bourse_pct: f64,
    /// D1850 : l'écart habituel d'un TX avec le Px (en %), et le temps (heures) où il en perd la moitié.
    pub ecart_pct: f64,
    pub demi_h: f64,
}

/// Une monnaie connue : le Px ou une planète ouverte.
pub fn connue(monnaie: &str) -> bool {
    monnaie == PX || PLANETES_OUVERTES.contains(&monnaie)
}

/// Ce que vaut une unité de cette monnaie, en Px, à la dernière cloche (le Px : 1).
pub fn taux(etat: &EtatBase, monnaie: &str) -> f64 {
    let k = crate::cotations::cle(monnaie, crate::cotations::MONNAIE);
    etat.marche.cotes.get(&k).copied().unwrap_or(1.0)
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
pub fn recu(etat: &EtatBase, de: &str, vers: &str, montant: i64, frais: f64) -> i64 {
    let px = montant as f64 * taux(etat, de);
    (px / taux(etat, vers) * (1.0 - frais / 100.0) + 1e-9).floor() as i64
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
    let obtenu = recu(etat, de, vers, montant, frais);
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

pub fn vue(d: &Donnees, etat: &EtatBase) -> VueChange {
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
        let t = taux(etat, m);
        let k = crate::cotations::cle(m, crate::cotations::MONNAIE);
        let hier = etat.marche.hier.get(&k).copied().unwrap_or(1.0);
        taux_.insert(m.clone(), t);
        variations.insert(m.clone(), (t / hier - 1.0) * 100.0);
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
    fn le_px_est_fixe_les_tx_suivent_le_marche() {
        let mut etat = colon();
        assert_eq!(taux(&etat, "aliare"), 1.0);
        let k = crate::cotations::cle("aliare", crate::cotations::MONNAIE);
        etat.marche.cotes.insert(k, 1.05);
        assert_eq!((taux(&etat, PX), taux(&etat, "aliare")), (1.0, 1.05));
        assert_eq!(recu(&etat, "aliare", PX, 1_000, 0.0), 1_050);
    }

    #[test]
    fn changer_coute_des_frais_moins_a_la_bourse() {
        let d = donnees();
        let mut etat = colon();
        let planete = etat.planete.clone();
        changer(d, &mut etat, &planete, PX, 1_000, false, T).unwrap();
        assert_eq!(etat.tx, 9_000);
        let px = solde(&etat, PX);
        let attendu = recu(&etat, &planete, PX, 1_000, d.capitale.change.frais_pct);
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
        let capitale = recu(
            &etat,
            &planete,
            "aliare",
            1_000,
            d.capitale.change.frais_pct,
        );
        changer(d, &mut etat, &planete, "aliare", 1_000, true, T).unwrap();
        assert!(solde(&etat, "aliare") > capitale);
        assert_eq!(
            changer(d, &mut etat, "aliare", "aliare", 1, false, T),
            Err(Refus::DemandeInvalide)
        );
    }
}
