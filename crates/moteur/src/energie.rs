//! La Centrale (BIBLE §8.7, D304, D316 à D323).
//!
//! Reproduit à l'identique le calcul du banc d'essai publié
//! (`maquettes/centrale-en-jeu/source/logic.js`, fonctions `calc`, `charge`, `usure`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::FichierCentrale;
use crate::etat::{EtatCentrale, Ligne, EPSILON};
use crate::types::{Combustible, Mode, Outil};

/// Ce que fait une ligne à un instant donné.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalculLigne {
    /// Combustible brûlé par la chaudière (aucun si le stock est vide).
    pub combustible: Option<Combustible>,
    /// Vrai si la chaudière a besoin de combustible (toutes sauf celle d'origine).
    pub besoin_combustible: bool,
    /// Capacités des trois équipements (0 si la case est vide ou la chaudière sans combustible).
    pub pompe_m3h: f64,
    pub chaudiere_th: f64,
    pub turbine_th: f64,
    /// Vapeur réellement produite (t/h) = eau pompée (m³/h).
    pub vapeur_th: f64,
    /// Charge effective de la chaudière (vapeur / capacité).
    pub charge_effective: f64,
    pub combustible_kg_h: f64,
    pub mw: f64,
    pub pompe_mw: f64,
}

/// Ce que fait la Centrale à un instant donné, pour une charge demandée.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalculCentrale {
    pub lignes: Vec<CalculLigne>,
    /// MW sortis des turbines.
    pub brut_mw: f64,
    /// MW consommés par les pompes.
    pub pompes_mw: f64,
    /// MW nets = brut − pompes : ce que reçoit la base.
    pub net_mw: f64,
    /// Combustible brûlé par heure, par combustible.
    pub combustibles_kg_h: BTreeMap<Combustible, f64>,
    pub combustible_kg_h: f64,
    /// La plus forte charge effective parmi les lignes (au-delà de 1 : surcadençage).
    pub charge_effective_max: f64,
}

/// Malus de surcharge d'un stock, en points d'état (D305) : −10 % par tranche de 10 % en trop.
pub fn surcharge_pct(stock_kg: f64, capacite_kg: f64, tranche: f64, malus_pct: f64) -> f64 {
    if capacite_kg <= 0.0 || stock_kg <= capacite_kg {
        return 0.0;
    }
    malus_pct * ((stock_kg / capacite_kg - 1.0) / tranche - 1e-9).ceil()
}

/// Premier combustible de la liste de la ligne (à défaut, des réglages généraux) qui est en stock et que cette chaudière accepte.
fn combustible_pour(
    regles: &FichierCentrale,
    centrale: &EtatCentrale,
    ligne: &Ligne,
    chaudiere: u8,
) -> Option<Combustible> {
    let ordre = ligne.priorites.as_ref().unwrap_or(&centrale.priorites);
    ordre.iter().copied().find(|&c| {
        centrale.stock_de(c) > EPSILON && chaudiere >= regles.combustible(c).chaudiere_min
    })
}

/// Le calcul de la Centrale pour une `charge` demandée (1.0 = 100 %) et un état (0 à 100 %).
pub fn calculer(
    regles: &FichierCentrale,
    centrale: &EtatCentrale,
    etat_pct: f64,
    charge: f64,
) -> CalculCentrale {
    let etat = (etat_pct / 100.0).clamp(0.0, 1.0);
    let charge_max = if etat_pct < regles.etat_min_surcadence_pct {
        1.0
    } else {
        regles.charge_max_pct as f64 / 100.0
    };
    let charge = charge.clamp(0.0, charge_max);
    let economie = if centrale.a_outil(Outil::Economiseur) {
        regles.economiseur_facteur
    } else {
        1.0
    };

    let mut resultat = CalculCentrale {
        lignes: Vec::with_capacity(centrale.lignes.len()),
        brut_mw: 0.0,
        pompes_mw: 0.0,
        net_mw: 0.0,
        combustibles_kg_h: BTreeMap::new(),
        combustible_kg_h: 0.0,
        charge_effective_max: 0.0,
    };
    let generation = |g: u8| regles.generations.get(g as usize);

    for ligne in &centrale.lignes {
        let besoin = matches!(ligne.chaudiere, Some(g) if g > 0);
        // La chaudière d'origine accepte les mêmes combustibles que la Gen I, mais s'en passe (D535).
        let combustible = ligne
            .chaudiere
            .and_then(|g| combustible_pour(regles, centrale, ligne, g.max(1)));
        let part = if besoin {
            1.0
        } else {
            regles.origine_combustible_facteur
        };
        let capacite_chaudiere = ligne
            .chaudiere
            .and_then(generation)
            .map(|g| g.chaudiere_th)
            .unwrap_or(0.0);
        // Une chaudière qui a besoin de combustible et n'en a pas ne produit rien.
        let chaudiere_th = if besoin && combustible.is_none() {
            0.0
        } else {
            capacite_chaudiere
        };
        let pompe = ligne.pompe.and_then(generation);
        let pompe_m3h = pompe.map(|g| g.pompe_m3h).unwrap_or(0.0);
        let turbine = ligne.turbine.and_then(generation);
        let turbine_th = turbine.map(|g| g.turbine_th).unwrap_or(0.0);

        let vapeur_th = (charge * chaudiere_th).min(pompe_m3h).min(turbine_th);
        let charge_effective = if chaudiere_th > 0.0 {
            vapeur_th / chaudiere_th
        } else {
            0.0
        };
        let combustible_kg_h = match combustible {
            Some(c) => {
                capacite_chaudiere
                    * regles.combustible(c).kg_par_t
                    * libm::pow(charge_effective, regles.exposant_combustible)
                    * economie
                    * part
            }
            None => 0.0,
        };
        let mw = turbine
            .map(|g| vapeur_th * g.mw_par_th * etat)
            .unwrap_or(0.0);
        let pompe_mw = match pompe {
            Some(g) if pompe_m3h > 0.0 => g.pompe_mw * vapeur_th / pompe_m3h,
            _ => 0.0,
        };

        if let Some(c) = combustible {
            if combustible_kg_h > 0.0 {
                *resultat.combustibles_kg_h.entry(c).or_insert(0.0) += combustible_kg_h;
            }
        }
        resultat.brut_mw += mw;
        resultat.pompes_mw += pompe_mw;
        resultat.charge_effective_max = resultat.charge_effective_max.max(charge_effective);
        resultat.lignes.push(CalculLigne {
            combustible,
            besoin_combustible: besoin,
            pompe_m3h,
            chaudiere_th,
            turbine_th,
            vapeur_th,
            charge_effective,
            combustible_kg_h,
            mw,
            pompe_mw,
        });
    }
    resultat.net_mw = resultat.brut_mw - resultat.pompes_mw;
    resultat.combustible_kg_h = resultat.combustibles_kg_h.values().sum();
    resultat
}

/// La charge réellement appliquée (1.0 = 100 %).
///
/// MANUEL : la charge réglée. AUTO (avec le Régulateur posé) : la plus petite charge, au plus
/// 100 %, qui couvre la demande de la base.
pub fn charge_appliquee(
    regles: &FichierCentrale,
    centrale: &EtatCentrale,
    etat_pct: f64,
    demande_mw: f64,
) -> f64 {
    if centrale.mode != Mode::Auto || !centrale.a_outil(Outil::Regulateur) {
        return centrale.charge_pct as f64 / 100.0;
    }
    if calculer(regles, centrale, etat_pct, 1.0).net_mw <= demande_mw {
        return 1.0;
    }
    let (mut bas, mut haut) = (0.0_f64, 1.0_f64);
    for _ in 0..30 {
        let milieu = (bas + haut) / 2.0;
        if calculer(regles, centrale, etat_pct, milieu).net_mw < demande_mw {
            bas = milieu;
        } else {
            haut = milieu;
        }
    }
    haut
}

/// Usure du surcadençage, en points d'intégrité par heure : 10 × (charge effective − 1)^1,5.
pub fn usure_pct_h(
    regles: &FichierCentrale,
    centrale: &EtatCentrale,
    calcul: &CalculCentrale,
) -> f64 {
    if calcul.charge_effective_max <= 1.0 {
        return 0.0;
    }
    let refroidissement = if centrale.a_outil(Outil::Refroidisseur) {
        regles.refroidisseur_facteur
    } else {
        1.0
    };
    regles.usure_coef
        * libm::pow(calcul.charge_effective_max - 1.0, regles.usure_exposant)
        * refroidissement
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;
    use crate::etat::EtatBase;

    fn centrale_niv6() -> EtatCentrale {
        let mut centrale = EtatBase::neuve(0).centrale;
        centrale.lignes = vec![
            Ligne {
                pompe: Some(2),
                chaudiere: Some(2),
                turbine: Some(2),
                ..Ligne::default()
            },
            Ligne {
                pompe: Some(1),
                chaudiere: Some(2),
                turbine: Some(1),
                ..Ligne::default()
            },
        ];
        centrale.stock.insert(Combustible::Charbon, 6000.0);
        centrale
    }

    /// PLAN-RUST §8 : Centrale niv 0, base neuve : 39 MW nets. D535 : un peu de charbon brûlé.
    #[test]
    fn ligne_d_origine() {
        let regles = &donnees().centrale;
        let centrale = EtatBase::neuve(0).centrale;
        let calcul = calculer(regles, &centrale, 100.0, 1.0);
        assert_eq!(calcul.brut_mw, 40.0);
        assert_eq!(calcul.net_mw, 39.0);
        assert!((calcul.combustible_kg_h - 8.0).abs() < 1e-9);
        assert_eq!(calcul.lignes[0].combustible, Some(Combustible::Charbon));
        assert!(!calcul.lignes[0].besoin_combustible);
    }

    /// PLAN-RUST §8 et BIBLE §8.7 : niv 6, lignes (II, II, II) + (I, II, I), charbon, 100 % :
    /// ≈ 216 MW nets, ≈ 395 kg de charbon par heure.
    #[test]
    fn exemple_de_la_bible_niveau_6() {
        let regles = &donnees().centrale;
        let calcul = calculer(regles, &centrale_niv6(), 100.0, 1.0);
        assert!((calcul.net_mw - 215.8).abs() < 0.01, "{}", calcul.net_mw);
        assert!(
            (calcul.combustible_kg_h - 395.0).abs() < 0.5,
            "{}",
            calcul.combustible_kg_h
        );
        // La ligne 2 est freinée par sa pompe et sa turbine : 40 t/h.
        assert_eq!(calcul.lignes[1].vapeur_th, 40.0);
        assert_eq!(calcul.lignes[1].mw, 80.0);
    }

    /// BIBLE §8.7 : le combustible par MW vaut charge^0,3 (−10 % à 70 %).
    #[test]
    fn la_zone_econome() {
        let regles = &donnees().centrale;
        let mut centrale = centrale_niv6();
        centrale.lignes.truncate(1);
        let plein = calculer(regles, &centrale, 100.0, 1.0);
        let reduit = calculer(regles, &centrale, 100.0, 0.7);
        let par_mw_plein = plein.combustible_kg_h / plein.brut_mw;
        let par_mw_reduit = reduit.combustible_kg_h / reduit.brut_mw;
        assert!((par_mw_reduit / par_mw_plein - 0.8985).abs() < 0.001);
    }

    #[test]
    fn sans_combustible_la_ligne_s_arrete() {
        let regles = &donnees().centrale;
        let mut centrale = centrale_niv6();
        centrale.stock.clear();
        let calcul = calculer(regles, &centrale, 100.0, 1.0);
        assert_eq!(calcul.net_mw, 0.0);
        assert!(calcul
            .lignes
            .iter()
            .all(|l| l.besoin_combustible && l.combustible.is_none()));
    }

    #[test]
    fn le_nucleaire_demande_une_chaudiere_gen_4() {
        let regles = &donnees().centrale;
        let mut centrale = centrale_niv6();
        centrale.stock.clear();
        centrale.stock.insert(Combustible::Nucleaire, 5.0);
        assert_eq!(calculer(regles, &centrale, 100.0, 1.0).net_mw, 0.0);
        centrale.lignes[0].chaudiere = Some(4);
        let calcul = calculer(regles, &centrale, 100.0, 1.0);
        assert_eq!(calcul.lignes[0].combustible, Some(Combustible::Nucleaire));
    }

    /// BIBLE §8.7 : usure 110 % → 0,3 %/h · 125 % → 1,25 %/h · 150 % → 3,5 %/h ; refusé sous 50 % d'état.
    #[test]
    fn surcadencage_et_usure() {
        let regles = &donnees().centrale;
        let mut centrale = centrale_niv6();
        centrale.lignes.truncate(1);
        // La pompe et la turbine Gen II plafonnent la ligne : il faut une chaudière plus petite
        // qu'elles pour surcadencer. Ici chaudière Gen I (40 t/h) entre pompe et turbine Gen II (64).
        centrale.lignes[0].chaudiere = Some(1);
        for (charge, attendu) in [(1.1, 0.316), (1.25, 1.25), (1.5, 3.536)] {
            let calcul = calculer(regles, &centrale, 100.0, charge);
            assert!((calcul.charge_effective_max - charge).abs() < 1e-9);
            let usure = usure_pct_h(regles, &centrale, &calcul);
            assert!((usure - attendu).abs() < 0.01, "{charge} → {usure}");
        }
        let calcul = calculer(regles, &centrale, 49.0, 1.5);
        assert!((calcul.charge_effective_max - 1.0).abs() < 1e-9);
        centrale.outils = vec![Some(Outil::Refroidisseur)];
        let calcul = calculer(regles, &centrale, 100.0, 1.25);
        assert!((usure_pct_h(regles, &centrale, &calcul) - 0.625).abs() < 0.001);
    }

    #[test]
    fn le_mode_auto_suit_la_demande() {
        let regles = &donnees().centrale;
        let mut centrale = centrale_niv6();
        centrale.mode = Mode::Auto;
        // Sans Régulateur, AUTO n'a pas d'effet : c'est la charge réglée qui compte.
        assert_eq!(charge_appliquee(regles, &centrale, 100.0, 100.0), 1.0);
        centrale.outils = vec![Some(Outil::Regulateur)];
        let charge = charge_appliquee(regles, &centrale, 100.0, 100.0);
        let calcul = calculer(regles, &centrale, 100.0, charge);
        assert!(charge < 1.0);
        assert!((calcul.net_mw - 100.0).abs() < 0.001, "{}", calcul.net_mw);
        // Demande plus forte que la Centrale : plein régime, jamais de surcadençage en AUTO.
        assert_eq!(charge_appliquee(regles, &centrale, 100.0, 9_999.0), 1.0);
    }

    /// D535 : la chaudière d'origine brûle un peu de charbon, de plus en plus avec la charge, et
    /// continue de produire autant sans combustible.
    #[test]
    fn la_chaudiere_d_origine_brule_un_peu_de_combustible() {
        let regles = &donnees().centrale;
        let mut centrale = crate::etat::EtatBase::arrivee(0).centrale;
        centrale.stock.insert(Combustible::Charbon, 400.0);
        let a = |centrale: &EtatCentrale, charge| calculer(regles, centrale, 100.0, charge);
        let (moitie, trois_quarts) = (a(&centrale, 0.5), a(&centrale, 0.75));
        assert!((moitie.combustible_kg_h - 3.25).abs() < 0.01);
        assert!((trois_quarts.combustible_kg_h - 5.50).abs() < 0.01);
        centrale.stock.clear();
        let vide = a(&centrale, 0.75);
        assert_eq!(vide.combustible_kg_h, 0.0);
        assert_eq!(vide.net_mw, trois_quarts.net_mw);
    }

    #[test]
    fn malus_de_surcharge() {
        assert_eq!(surcharge_pct(1000.0, 1000.0, 0.1, 10.0), 0.0);
        assert_eq!(surcharge_pct(1001.0, 1000.0, 0.1, 10.0), 10.0);
        assert_eq!(surcharge_pct(1100.0, 1000.0, 0.1, 10.0), 10.0);
        assert_eq!(surcharge_pct(1101.0, 1000.0, 0.1, 10.0), 20.0);
        assert_eq!(surcharge_pct(1300.0, 1000.0, 0.1, 10.0), 30.0);
    }
}
