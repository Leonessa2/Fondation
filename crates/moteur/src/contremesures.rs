//! D1817 (Preda, 23/12 : « les missiles contre-mesure vont disparaître du Lance-missiles ; on va ajouter un système
//! contre-mesure dans les Périmètres, semblable au bouclier, qui doit être ravitaillé avec des missiles contre-mesure pour
//! fonctionner ; ils se déclencheront quand des missiles de Raider attaqueront ») : le système contre-mesure du Périmètre.
//! Il a son propre magasin, à part des munitions des tourelles. Armé et chargé, il part de lui-même : chaque missile d'un
//! Raider qui arrive, sur le bouclier ou sur les flottes en renfort, lui fait tirer un missile contre-mesure ; D1821 : ceux
//! qu'une flotte porte jusqu'à la colonie aussi. Les structures de l'État ont le leur (`contremesures_etat.rs`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::combat::{Camp, Combat, Tir, UniteCombat};
use crate::donnees::Donnees;
use crate::etat::{EtatBase, EPSILON, TUTO_LIBRE};
use crate::missiles::ReglesMissiles;
use crate::types::IdBatiment;

/// `production.toml [perimetre.contremesures]`. PROVISOIRE : tous les chiffres.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesContremesures {
    /// Les missiles que tient le magasin, et un de plus tous ces niveaux du Périmètre.
    pub places: usize,
    pub places_tous_les: u32,
    /// Ce qu'il consomme, armé et chargé (MW).
    pub mw: f64,
}

/// Les missiles que tient son magasin.
pub fn places(d: &Donnees, etat: &EtatBase) -> usize {
    let r = &d.production.perimetre.contremesures;
    r.places + (etat.niveau(IdBatiment::Perimetre) / r.places_tous_les.max(1)) as usize
}

/// Les missiles contre-mesure chargés.
pub fn charges(etat: &EtatBase) -> usize {
    etat.contremesures
        .values()
        .map(|q| q.floor().max(0.0) as usize)
        .sum()
}

/// Il partirait à la prochaine attaque : armé, chargé, le Périmètre en service et pas pris par l'Essaim.
pub fn pret(etat: &EtatBase) -> bool {
    !etat.contremesures_coupees
        && charges(etat) > 0
        && etat.connecte(IdBatiment::Perimetre)
        && !etat.corrompu(IdBatiment::Perimetre)
}

/// Ce qu'il consomme (MW).
pub fn mw(d: &Donnees, etat: &EtatBase) -> f64 {
    if etat.contremesures_coupees || charges(etat) == 0 {
        0.0
    } else {
        d.production.perimetre.contremesures.mw
    }
}

/// La chance (0 à 1) qu'un missile contre-mesure de génération `contre` arrête un missile de génération `missile`.
pub fn chance(d: &Donnees, contre: u8, missile: u8) -> f64 {
    let m = &d.flottes.combat.missiles;
    (m.interception_pct + (f64::from(contre) - f64::from(missile)) * m.ecart_pct).clamp(0.0, 100.0)
        / 100.0
}

/// Un missile arrive : le système en tire un des siens, la plus haute génération d'abord. Rend sa génération.
pub fn riposter(d: &Donnees, etat: &mut EtatBase) -> Option<u8> {
    if !pret(etat) {
        return None;
    }
    sortir(&d.flottes.combat.missiles, &mut etat.contremesures)
}

/// Les missiles contre-mesure entiers de ce stock.
pub fn total(m: &ReglesMissiles, stock: &BTreeMap<String, f64>) -> usize {
    generations(m, stock).len()
}

/// Leurs générations, dans l'ordre où ils partent : la plus haute d'abord.
pub fn generations(m: &ReglesMissiles, stock: &BTreeMap<String, f64>) -> Vec<u8> {
    let mut gens = Vec::new();
    for (g, objet) in m.contremesures.iter().enumerate().rev() {
        let n = stock.get(objet).copied().unwrap_or(0.0).floor().max(0.0) as usize;
        gens.extend(std::iter::repeat_n(g as u8 + 1, n));
    }
    gens
}

/// Le premier à partir quitte le stock ; rend sa génération.
pub fn sortir(m: &ReglesMissiles, stock: &mut BTreeMap<String, f64>) -> Option<u8> {
    let g = *generations(m, stock).first()?;
    oter(stock, &m.contremesures[usize::from(g) - 1], 1.0);
    Some(g)
}

/// Ceux que la colonie ou la structure attaquée (l'unité « bat » du défenseur) a tirés dans un combat, contre les missiles
/// d'une flotte.
pub(crate) fn tirees(unites: &[UniteCombat], salves: &[Vec<Tir>]) -> usize {
    let bat = unites
        .iter()
        .position(|u| u.camp == Camp::Defenseur && u.genre == "bat");
    salves
        .iter()
        .flatten()
        .filter(|t| t.contremesure.is_some() && t.contremesure == bat)
        .count()
}

/// D1821 : après un raid sur la colonie : ceux que son système a tirés quittent son magasin.
pub fn depenser(d: &Donnees, etat: &mut EtatBase, combat: &Combat) {
    for _ in 0..tirees(&combat.unites, &combat.salves) {
        sortir(&d.flottes.combat.missiles, &mut etat.contremesures);
    }
}

fn oter(stock: &mut BTreeMap<String, f64>, objet: &str, n: f64) {
    if let Some(q) = stock.get_mut(objet) {
        *q -= n;
        if *q <= EPSILON {
            stock.remove(objet);
        }
    }
}

/// `Action::ChargerContremesures` : de l'Entrepôt au magasin, au plus `quantite`, selon la place.
pub fn charger(
    d: &Donnees,
    etat: &mut EtatBase,
    objet: &str,
    quantite: usize,
) -> Result<(), Refus> {
    let connu = d
        .flottes
        .combat
        .missiles
        .contremesures
        .iter()
        .any(|o| o == objet);
    if etat.tutoriel < TUTO_LIBRE || !connu || !etat.connecte(IdBatiment::Perimetre) {
        return Err(Refus::DemandeInvalide);
    }
    let place = places(d, etat).saturating_sub(charges(etat));
    if place == 0 {
        return Err(Refus::StockagePlein);
    }
    let n = quantite
        .min(place)
        .min(etat.stock(objet).floor().max(0.0) as usize);
    if n == 0 {
        return Err(Refus::ObjetAbsent);
    }
    etat.ajouter(objet, -(n as f64));
    *etat.contremesures.entry(objet.to_string()).or_insert(0.0) += n as f64;
    Ok(())
}

/// `Action::RetirerContremesures` : du magasin à l'Entrepôt.
pub fn retirer(etat: &mut EtatBase, objet: &str, quantite: usize) -> Result<(), Refus> {
    let la = etat.contremesures.get(objet).copied().unwrap_or(0.0);
    let n = (quantite as f64).min(la.floor());
    if n < 1.0 {
        return Err(Refus::ObjetAbsent);
    }
    oter(&mut etat.contremesures, objet, n);
    etat.ajouter(objet, n);
    Ok(())
}

/// D1818 : ce que le Lance-missiles d'une base d'avant tenait de contre-mesures passe au Périmètre, tant qu'il y a de la
/// place ; le reste va à l'Entrepôt. À chaque lecture : rien à faire une fois passé.
pub fn quitter_le_lance_missiles(d: &Donnees, etat: &mut EtatBase) {
    for objet in d.flottes.combat.missiles.contremesures.iter().rev() {
        let cle = crate::etat::cle_dans(IdBatiment::LanceMissiles, objet);
        let q = etat.stock(&cle);
        if q <= EPSILON {
            continue;
        }
        etat.ajouter(&cle, -q);
        etat.ajouter(objet, q);
        // Plein, ou pas encore en service : tout reste à l'Entrepôt.
        let _ = charger(d, etat, objet, q.floor() as usize);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{jouer_avec, Action};
    use crate::donnees::donnees;
    use crate::etat::TUTO_FINI;

    fn base(d: &Donnees, stock: &[f64]) -> EtatBase {
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = TUTO_FINI;
        for (objet, n) in d.flottes.combat.missiles.contremesures.iter().zip(stock) {
            etat.ajouter(objet, *n);
        }
        etat
    }

    /// D1817 : le magasin se charge depuis l'Entrepôt jusqu'à ses places, et se vide de même.
    #[test]
    fn le_magasin_se_charge_et_se_vide() {
        let d = donnees();
        let cm = &d.flottes.combat.missiles.contremesures;
        let mut etat = base(d, &[100.0, 2.0]);
        let max = places(d, &etat);
        let charger = |objet: &str, quantite| Action::ChargerContremesures {
            objet: objet.into(),
            quantite,
        };
        jouer_avec(d, &mut etat, &charger(&cm[1], 2), 0).unwrap();
        jouer_avec(d, &mut etat, &charger(&cm[0], 1_000), 0).unwrap();
        assert_eq!(charges(&etat), max);
        assert_eq!(etat.stock(&cm[0]), 100.0 - (max - 2) as f64);
        assert_eq!(
            jouer_avec(d, &mut etat, &charger(&cm[0], 1), 0),
            Err(Refus::StockagePlein)
        );
        let retirer = Action::RetirerContremesures {
            objet: cm[0].clone(),
            quantite: 1_000,
        };
        jouer_avec(d, &mut etat, &retirer, 0).unwrap();
        assert_eq!((charges(&etat), etat.stock(&cm[0])), (2, 100.0));
        assert_eq!(
            jouer_avec(d, &mut etat, &charger("missile_assaut_1", 1), 0),
            Err(Refus::DemandeInvalide)
        );
        // Plus haut, le Périmètre en tient davantage.
        etat.batiments
            .get_mut(&IdBatiment::Perimetre)
            .unwrap()
            .niveau += 2 * d.production.perimetre.contremesures.places_tous_les;
        assert!(places(d, &etat) >= max + 2);
    }

    /// Il ne tire et ne consomme qu'armé et chargé, la plus haute génération d'abord.
    #[test]
    fn il_ne_part_qu_arme_et_charge() {
        let d = donnees();
        let cm = &d.flottes.combat.missiles.contremesures;
        let mut etat = base(d, &[]);
        assert_eq!((mw(d, &etat), riposter(d, &mut etat)), (0.0, None));
        etat.contremesures = [(cm[0].clone(), 1.0), (cm[1].clone(), 1.0)].into();
        assert_eq!(mw(d, &etat), d.production.perimetre.contremesures.mw);
        let couper = |actif| Action::ArmerContremesures { actif };
        jouer_avec(d, &mut etat, &couper(false), 0).unwrap();
        assert_eq!((mw(d, &etat), riposter(d, &mut etat)), (0.0, None));
        jouer_avec(d, &mut etat, &couper(true), 0).unwrap();
        assert_eq!(riposter(d, &mut etat), Some(2));
        assert_eq!(riposter(d, &mut etat), Some(1));
        assert_eq!(riposter(d, &mut etat), None);
        assert!(etat.contremesures.is_empty());
        // Une contre-mesure Gen I arrête moins souvent un missile Gen II.
        assert!(chance(d, 1, 2) < chance(d, 1, 1) && chance(d, 1, 1) < chance(d, 2, 1));
    }

    /// D1818 : les contre-mesures d'un Lance-missiles d'avant passent au Périmètre, le surplus à l'Entrepôt.
    #[test]
    fn le_lance_missiles_rend_ses_contre_mesures() {
        let d = donnees();
        let cm = &d.flottes.combat.missiles.contremesures;
        let mut etat = base(d, &[]);
        let max = places(d, &etat);
        let cle = crate::etat::cle_dans(IdBatiment::LanceMissiles, &cm[0]);
        etat.ajouter(&cle, max as f64 + 3.0);
        quitter_le_lance_missiles(d, &mut etat);
        assert_eq!(etat.stock(&cle), 0.0);
        assert_eq!((charges(&etat), etat.stock(&cm[0])), (max, 3.0));
        assert!(!crate::missiles::colonie::accepte(d, &cm[0]));
    }
}
