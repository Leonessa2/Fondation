//! La Centrale (BIBLE §8.7, D304, D316 à D323).
//!
//! Reproduit à l'identique le calcul du banc d'essai publié
//! (`maquettes/centrale-en-jeu/source/logic.js`, fonctions `calc`, `charge`, `usure`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::{FichierCentrale, Generation};
use crate::etat::{EtatCentrale, Ligne, EPSILON};
use crate::types::{Combustible, Mode, Outil, Piece};

/// Ce que fait une ligne à un instant donné. Chaque étage additionne ses pièces (D578). D905 : l'eau des pompes,
/// complétée par l'abonnement, passe dans les chaudières (au plus ce qu'elles chauffent), qui en font de la vapeur ;
/// les turbines se la partagent à parts égales, chacune au plus ce qu'elle prend.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalculLigne {
    /// Combustible brûlé par la première chaudière qui en a (aucun si le stock est vide).
    pub combustible: Option<Combustible>,
    /// Vrai si une chaudière de la ligne a besoin de combustible (toutes sauf celle d'origine).
    pub besoin_combustible: bool,
    /// Chaudières arrêtées faute d'un combustible qu'elles acceptent.
    pub chaudieres_a_sec: u32,
    /// Ce que les pompes peuvent donner, en m³/h (0 si elles sont arrêtées).
    pub pompe_m3h: f64,
    /// L'eau que les pompes donnent, en m³/h.
    pub eau_pompes_m3h: f64,
    /// D905 : l'eau de l'abonnement que reçoit la ligne, en m³/h.
    pub eau_reseau_m3h: f64,
    /// D906 : le gaz de l'abonnement que brûlent ses chaudières, en kg/h.
    pub gaz_reseau_kg_h: f64,
    /// L'eau que les chaudières peuvent chauffer, en m³/h (les chaudières à sec ne comptent pas).
    pub chaudiere_m3h: f64,
    /// L'eau chauffée, en m³/h.
    pub eau_m3h: f64,
    /// La vapeur que les chaudières feraient à pleine capacité, en t/h.
    pub vapeur_max_th: f64,
    /// La vapeur produite, en t/h.
    pub vapeur_th: f64,
    /// Ce que les turbines peuvent prendre, en t/h.
    pub turbine_th: f64,
    /// La vapeur que les turbines prennent, en t/h (le reste est perdu).
    pub vapeur_utilisee_th: f64,
    /// Charge effective des chaudières (eau chauffée / ce qu'elles peuvent chauffer).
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
    /// Le gaz de ville brûlé par heure (D697) : il arrive par le réseau, pas du stock.
    #[serde(default)]
    pub gaz_reseau_kg_h: f64,
    /// L'eau du réseau réellement tirée par heure (D860), en m³.
    #[serde(default)]
    pub eau_reseau_m3h: f64,
}

/// Ce que les réseaux de la Capitale apportent à la Centrale (D697).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Reseaux {
    /// L'électricité livrée à la base, en MW (compte dans le bilan, pas ici).
    pub mw: f64,
    /// D905 : l'eau de l'abonnement, en m³/h, à répartir entre les lignes qui l'utilisent.
    pub eau_m3h: f64,
    /// Le gaz de ville, pour les chaudières des lignes qui l'utilisent.
    pub gaz: bool,
    /// D905 : le gaz de ville de l'abonnement, en kg/h (moins quand la Capitale déleste, D864) ; au-delà, les
    /// chaudières prennent le gaz de la Centrale.
    pub gaz_kg_h: f64,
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
    gaz_de_ville: bool,
) -> Option<Combustible> {
    // D907 : combustible coupé, seul le gaz de l'abonnement.
    if ligne.combustible_coupe {
        return (gaz_de_ville && chaudiere >= regles.combustible(Combustible::Gaz).chaudiere_min)
            .then_some(Combustible::Gaz);
    }
    let ordre = ligne.priorites.as_ref().unwrap_or(&centrale.priorites);
    // D881 : réglées sur la Capitale, les chaudières qui acceptent le gaz brûlent le gaz de ville avant tout.
    if gaz_de_ville && chaudiere >= regles.combustible(Combustible::Gaz).chaudiere_min {
        return Some(Combustible::Gaz);
    }
    ordre.iter().copied().find(|&c| {
        (centrale.stock_de(c) > EPSILON || (gaz_de_ville && c == Combustible::Gaz))
            && chaudiere >= regles.combustible(c).chaudiere_min
    })
}

/// Le calcul de la Centrale pour une `charge` demandée (1.0 = 100 %) et un état (0 à 100 %).
pub fn calculer(
    regles: &FichierCentrale,
    centrale: &EtatCentrale,
    etat_pct: f64,
    charge: f64,
) -> CalculCentrale {
    calculer_avec(regles, centrale, etat_pct, charge, &Reseaux::default())
}

/// Comme [`calculer`], branchée aux réseaux de la Capitale (D697).
pub fn calculer_avec(
    regles: &FichierCentrale,
    centrale: &EtatCentrale,
    etat_pct: f64,
    charge: f64,
    reseaux: &Reseaux,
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
        gaz_reseau_kg_h: 0.0,
        eau_reseau_m3h: 0.0,
    };
    let generation = |g: u8| regles.generations.get(g as usize);
    // D907 : le gaz que l'abonnement donne vraiment à chaque ligne (sa part, moins si la Capitale déleste).
    let parts_gaz: f64 = centrale.lignes.iter().map(|l| l.abo_gaz_kg_h).sum();
    let gaz_servi = if parts_gaz > reseaux.gaz_kg_h.max(0.0) {
        reseaux.gaz_kg_h.max(0.0) / parts_gaz
    } else {
        1.0
    };

    // Chaque chaudière prend son combustible. Celle d'origine accepte les mêmes que la Gen I, mais s'en passe et
    // n'en brûle qu'une part (D535) ; les autres s'arrêtent sans (D317).
    struct Chaudiere {
        capacite: f64,
        vapeur_par_m3: f64,
        combustible: Option<Combustible>,
        part: f64,
    }
    struct Prepa<'a> {
        chaudieres: Vec<Chaudiere>,
        besoin: bool,
        a_sec: u32,
        chaudiere_m3h: f64,
        pompes: Vec<&'a Generation>,
        pompe_m3h: f64,
        pompe_brut: f64,
        eau_pompes: f64,
        voulu_eau: f64,
        gaz_reseau: bool,
    }
    // D905 : d'abord ce que chaque ligne demande d'eau et ce que ses pompes en donnent ; l'abonnement complète
    // celles qui l'utilisent, partagé entre elles.
    let prepas: Vec<Prepa> = centrale
        .lignes
        .iter()
        .map(|ligne| {
            // D906 : la ligne prend le gaz de l'abonnement si elle s'en est réservé une part.
            let gaz_reseau = reseaux.gaz && ligne.abo_gaz_kg_h > 0.0;
            let mut chaudieres = Vec::new();
            let (mut besoin, mut a_sec, mut chaudiere_m3h) = (false, 0, 0.0);
            for g in ligne.pieces(Piece::Chaudiere) {
                let Some(fiche) = generation(g) else { continue };
                let combustible = combustible_pour(regles, centrale, ligne, g.max(1), gaz_reseau);
                if g > 0 {
                    besoin = true;
                    if combustible.is_none() {
                        a_sec += 1;
                        continue;
                    }
                }
                chaudiere_m3h += fiche.chaudiere_m3h;
                chaudieres.push(Chaudiere {
                    capacite: fiche.chaudiere_m3h,
                    vapeur_par_m3: fiche.vapeur_par_m3,
                    combustible,
                    part: if g > 0 {
                        1.0
                    } else {
                        regles.origine_combustible_facteur
                    },
                });
            }
            let pompes: Vec<&Generation> = if ligne.pompes_arretees {
                Vec::new()
            } else {
                ligne.pieces(Piece::Pompe).filter_map(generation).collect()
            };
            let pompe_brut: f64 = pompes.iter().map(|g| g.pompe_m3h).sum();
            // D916 : les pompes ne tirent pas plus que le débit de la nappe où elles aspirent.
            let nappe = regles
                .nappes
                .get(ligne.nappe as usize)
                .map_or(f64::INFINITY, |n| n.debit_m3h);
            let pompe_m3h = pompe_brut.min(nappe);
            let mut demande = charge * chaudiere_m3h;
            // D907 : combustible coupé, les chaudières ne chauffent que l'eau que le gaz de l'abonnement permet.
            let au_gaz: f64 = chaudieres
                .iter()
                .filter(|c| c.combustible == Some(Combustible::Gaz))
                .map(|c| {
                    c.capacite * regles.combustible(Combustible::Gaz).kg_par_t * economie * c.part
                })
                .sum();
            if ligne.combustible_coupe && au_gaz > 0.0 && chaudiere_m3h > 0.0 {
                let gaz = ligne.abo_gaz_kg_h * gaz_servi;
                let charge_gaz =
                    libm::pow((gaz / au_gaz).max(0.0), 1.0 / regles.exposant_combustible);
                demande = demande.min(charge_gaz * chaudiere_m3h);
            }
            let eau_pompes = pompe_m3h.min(demande);
            Prepa {
                chaudieres,
                besoin,
                a_sec,
                chaudiere_m3h,
                pompes,
                pompe_m3h,
                pompe_brut,
                eau_pompes,
                // D906 : l'eau de l'abonnement complète les pompes, au plus la part réservée à la ligne.
                // D917 : l'abonnement eau désactivé pour la ligne ne donne rien.
                voulu_eau: if ligne.abo_eau_coupe {
                    0.0
                } else {
                    (demande - eau_pompes).min(ligne.abo_eau_m3h).max(0.0)
                },
                gaz_reseau,
            }
        })
        .collect();
    // Les parts réservées tiennent dans l'abonnement ; quand la Capitale déleste (D864), chacune baisse d'autant.
    let voulue: f64 = prepas.iter().map(|p| p.voulu_eau).sum();
    let servie = if voulue > reseaux.eau_m3h.max(0.0) {
        reseaux.eau_m3h.max(0.0) / voulue
    } else {
        1.0
    };
    let eau_reseau: Vec<f64> = prepas.iter().map(|p| p.voulu_eau * servie).collect();
    let mut gaz_lignes = 0.0;

    let mut gaz_demande = 0.0;
    for ((ligne, p), eau_reseau) in centrale.lignes.iter().zip(&prepas).zip(eau_reseau) {
        let mut gaz_ligne = 0.0;
        let eau_m3h = p.eau_pompes + eau_reseau;
        resultat.eau_reseau_m3h += eau_reseau;
        let charge_effective = if p.chaudiere_m3h > 0.0 {
            eau_m3h / p.chaudiere_m3h
        } else {
            0.0
        };
        // Chaque chaudière chauffe sa part de l'eau (selon ce qu'elle peut chauffer) et en fait de la vapeur.
        let mut combustible_kg_h = 0.0;
        let (mut vapeur_th, mut vapeur_max_th) = (0.0, 0.0);
        for chaudiere in &p.chaudieres {
            vapeur_max_th += chaudiere.capacite * chaudiere.vapeur_par_m3;
            vapeur_th += chaudiere.capacite * charge_effective * chaudiere.vapeur_par_m3;
            let Some(c) = chaudiere.combustible else {
                continue;
            };
            let kg_h = chaudiere.capacite
                * regles.combustible(c).kg_par_t
                * libm::pow(charge_effective, regles.exposant_combustible)
                * economie
                * chaudiere.part;
            if kg_h > 0.0 && p.gaz_reseau && c == Combustible::Gaz {
                gaz_ligne += kg_h;
            } else if kg_h > 0.0 {
                *resultat.combustibles_kg_h.entry(c).or_insert(0.0) += kg_h;
            }
            combustible_kg_h += kg_h;
        }
        // D906 : le gaz de l'abonnement, au plus la part réservée à la ligne ; au-delà, celui de la Centrale.
        let du_reseau = gaz_ligne.min(ligne.abo_gaz_kg_h);
        gaz_demande += du_reseau;
        gaz_lignes += gaz_ligne - du_reseau;
        // D905 : les turbines se partagent la vapeur à parts égales ; chacune en prend au plus sa capacité.
        let turbines: Vec<&Generation> = ligne
            .pieces(Piece::Turbine)
            .filter_map(generation)
            .collect();
        let turbine_th: f64 = turbines.iter().map(|g| g.turbine_th).sum();
        let part = if turbines.is_empty() {
            0.0
        } else {
            vapeur_th / turbines.len() as f64
        };
        let (mut mw, mut vapeur_utilisee_th) = (0.0, 0.0);
        for g in &turbines {
            let prise = part.min(g.turbine_th);
            vapeur_utilisee_th += prise;
            mw += prise * g.mw_par_th * etat;
        }
        // Chaque pompe consomme ses MW selon l'eau qu'elle donne (D578).
        let pompe_mw = if p.pompe_brut > 0.0 {
            p.pompes
                .iter()
                .map(|g| g.pompe_mw * p.eau_pompes / p.pompe_brut)
                .sum()
        } else {
            0.0
        };

        resultat.brut_mw += mw;
        resultat.pompes_mw += pompe_mw;
        resultat.charge_effective_max = resultat.charge_effective_max.max(charge_effective);
        resultat.lignes.push(CalculLigne {
            combustible: p.chaudieres.iter().find_map(|c| c.combustible),
            besoin_combustible: p.besoin,
            chaudieres_a_sec: p.a_sec,
            pompe_m3h: p.pompe_m3h,
            eau_pompes_m3h: p.eau_pompes,
            eau_reseau_m3h: eau_reseau,
            gaz_reseau_kg_h: du_reseau,
            chaudiere_m3h: p.chaudiere_m3h,
            eau_m3h,
            vapeur_max_th,
            vapeur_th,
            turbine_th,
            vapeur_utilisee_th,
            charge_effective,
            combustible_kg_h,
            mw,
            pompe_mw,
        });
    }
    // D905 : le gaz de ville vient de l'abonnement, jusqu'à sa quantité ; au-delà (ou quand la Capitale déleste,
    // D864), du gaz de la Centrale.
    resultat.gaz_reseau_kg_h = gaz_demande.min(reseaux.gaz_kg_h.max(0.0));
    let du_stock = gaz_demande - resultat.gaz_reseau_kg_h + gaz_lignes;
    if du_stock > 1e-9 {
        *resultat
            .combustibles_kg_h
            .entry(Combustible::Gaz)
            .or_insert(0.0) += du_stock;
    }
    resultat.net_mw = resultat.brut_mw - resultat.pompes_mw;
    resultat.combustible_kg_h = resultat.combustibles_kg_h.values().sum();
    resultat
}

/// D1543 : les heures avant qu'une chaudière s'arrête, au rythme actuel. Les combustibles brûlent l'un après l'autre, chacun
/// à son débit : un kilo de biomasse ne dure pas un kilo de charbon. Absent si rien ne brûle, ou si le gaz de ville suffit.
pub fn autonomie_h(
    regles: &FichierCentrale,
    centrale: &EtatCentrale,
    etat_pct: f64,
    charge: f64,
    reseaux: &Reseaux,
    calcul: &CalculCentrale,
) -> Option<f64> {
    if calcul.combustible_kg_h <= 0.0 {
        return None;
    }
    let a_sec = |c: &CalculCentrale| c.lignes.iter().map(|l| l.chaudieres_a_sec).sum::<u32>();
    let depart = a_sec(calcul);
    let mut centrale = centrale.clone();
    let mut calcul = calcul.clone();
    let mut heures = 0.0;
    // Chaque tour épuise au moins un combustible : il y en a peu.
    for _ in 0..=centrale.stock.len() {
        let mut dt = f64::INFINITY;
        for (c, &kg_h) in &calcul.combustibles_kg_h {
            if kg_h > 0.0 {
                dt = dt.min(centrale.stock_de(*c).max(0.0) / kg_h);
            }
        }
        if !dt.is_finite() {
            return None;
        }
        heures += dt;
        for (c, &kg_h) in &calcul.combustibles_kg_h {
            if let Some(kg) = centrale.stock.get_mut(c) {
                *kg -= kg_h * dt;
                if *kg <= EPSILON {
                    *kg = 0.0;
                }
            }
        }
        calcul = calculer_avec(regles, &centrale, etat_pct, charge, reseaux);
        if a_sec(&calcul) > depart || calcul.combustible_kg_h <= 0.0 {
            break;
        }
    }
    Some(heures)
}

/// La charge réellement appliquée (1.0 = 100 %).
///
/// MANUEL : la charge réglée. AUTO (avec le Régulateur posé) : la plus petite charge, au plus
/// 100 %, qui couvre la demande de la base et sa réserve de sécurité (D580).
pub fn charge_appliquee(
    regles: &FichierCentrale,
    centrale: &EtatCentrale,
    etat_pct: f64,
    demande_mw: f64,
) -> f64 {
    charge_appliquee_avec(regles, centrale, etat_pct, demande_mw, &Reseaux::default())
}

/// Comme [`charge_appliquee`], branchée aux réseaux de la Capitale (D697).
pub fn charge_appliquee_avec(
    regles: &FichierCentrale,
    centrale: &EtatCentrale,
    etat_pct: f64,
    demande_mw: f64,
    reseaux: &Reseaux,
) -> f64 {
    if centrale.mode != Mode::Auto || !centrale.a_outil(Outil::Regulateur) {
        return centrale.charge_pct as f64 / 100.0;
    }
    let demande_mw = demande_mw * (1.0 + regles.auto_reserve_pct / 100.0);
    if calculer_avec(regles, centrale, etat_pct, 1.0, reseaux).net_mw <= demande_mw {
        return 1.0;
    }
    let (mut bas, mut haut) = (0.0_f64, 1.0_f64);
    for _ in 0..30 {
        let milieu = (bas + haut) / 2.0;
        if calculer_avec(regles, centrale, etat_pct, milieu, reseaux).net_mw < demande_mw {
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
        centrale.lignes = vec![Ligne::simple(2, 2, 2), Ligne::simple(1, 2, 1)];
        // D916 : ces exemples pompent plus que la nappe de surface (50 m³/h) : nappe à 500 m (après recherche).
        for ligne in &mut centrale.lignes {
            ligne.nappe = 2;
        }
        centrale.stock.insert(Combustible::Charbon, 6000.0);
        centrale
    }

    /// D916 : les pompes ne tirent pas plus que leur nappe : deux pompes Gen I (80 m³/h) sur la nappe de surface (50).
    #[test]
    fn la_nappe_borne_les_pompes() {
        let regles = &donnees().centrale;
        let mut centrale = EtatBase::neuve(0).centrale;
        centrale.lignes[0] = Ligne {
            pompes: vec![Some(1), Some(1)],
            chaudieres: vec![Some(2)],
            turbines: vec![Some(2)],
            ..Ligne::default()
        };
        let calcul = calculer(regles, &centrale, 100.0, 1.0);
        assert_eq!(calcul.lignes[0].pompe_m3h, 50.0);
        assert!((calcul.lignes[0].eau_m3h - 50.0).abs() < 1e-9);
        // Les pompes tournent à 50 / 80 de leur capacité : autant de leur consommation.
        let mw = 2.0 * regles.generations[1].pompe_mw * 50.0 / 80.0;
        assert!((calcul.lignes[0].pompe_mw - mw).abs() < 1e-9);
    }

    /// D911 : la base neuve a une ligne Gen I : 78 MW nets à pleine charge, 160 kg de charbon par heure.
    #[test]
    fn ligne_de_depart() {
        let regles = &donnees().centrale;
        let centrale = EtatBase::neuve(0).centrale;
        let calcul = calculer(regles, &centrale, 100.0, 1.0);
        assert_eq!(calcul.brut_mw, 80.0);
        assert_eq!(calcul.net_mw, 78.0);
        assert!((calcul.combustible_kg_h - 160.0).abs() < 1e-9);
        assert_eq!(calcul.lignes[0].combustible, Some(Combustible::Charbon));
        assert!(calcul.lignes[0].besoin_combustible);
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
        // La ligne 2 est freinée par sa pompe (40 m³/h, 88 t/h de vapeur) et sa turbine (80 t/h) : 80 MW (D905).
        assert_eq!(calcul.lignes[1].eau_m3h, 40.0);
        assert!((calcul.lignes[1].vapeur_th - 88.0).abs() < 1e-9);
        assert_eq!(calcul.lignes[1].mw, 80.0);
    }

    /// BIBLE §8.7 : le combustible par tonne de vapeur vaut charge^0,3 (−10 % à 70 %).
    #[test]
    fn la_zone_econome() {
        let regles = &donnees().centrale;
        let mut centrale = centrale_niv6();
        centrale.lignes.truncate(1);
        let plein = calculer(regles, &centrale, 100.0, 1.0);
        let reduit = calculer(regles, &centrale, 100.0, 0.7);
        // D905 : par tonne de vapeur (à 100 %, la turbine en perd une part).
        let par_mw_plein = plein.combustible_kg_h / plein.lignes[0].vapeur_th;
        let par_mw_reduit = reduit.combustible_kg_h / reduit.lignes[0].vapeur_th;
        assert!((par_mw_reduit / par_mw_plein - 0.8985).abs() < 0.001);
    }

    /// D1543 : l'autonomie suit chaque combustible à son débit : ajouter du combustible ne la fait jamais baisser.
    #[test]
    fn l_autonomie_suit_chaque_combustible() {
        let regles = &donnees().centrale;
        let mut centrale = centrale_niv6();
        centrale.lignes.truncate(1);
        let heures = |centrale: &EtatCentrale| {
            let calcul = calculer(regles, centrale, 100.0, 1.0);
            autonomie_h(regles, centrale, 100.0, 1.0, &Reseaux::default(), &calcul)
        };
        centrale.stock = [(Combustible::Charbon, 400.0)].into();
        let charbon = heures(&centrale).unwrap();
        let debit = calculer(regles, &centrale, 100.0, 1.0).combustible_kg_h;
        assert!((charbon - 400.0 / debit).abs() < 1e-9);
        // De la biomasse en plus : sa part à elle s'ajoute, quel que soit l'ordre.
        centrale.stock.insert(Combustible::Biomasse, 150.0);
        for ordre in [
            [Combustible::Biomasse, Combustible::Charbon],
            [Combustible::Charbon, Combustible::Biomasse],
        ] {
            centrale.priorites = ordre.to_vec();
            let les_deux = heures(&centrale).unwrap();
            assert!(les_deux > charbon + 0.1, "{ordre:?} {les_deux} {charbon}");
        }
        centrale.stock.clear();
        assert_eq!(heures(&centrale), None);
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
            .all(|l| l.besoin_combustible && l.combustible.is_none() && l.chaudieres_a_sec == 1));
    }

    /// D578, D905 : 1 pompe Gen I (40 m³/h), 2 chaudières d'origine (2 × 20 m³/h, 88 t/h de vapeur) et 2 turbines
    /// d'origine (2 × 40 t/h) : chacune reçoit 44 t/h et en prend 40 ; 80 MW de turbines, 78 MW nets.
    #[test]
    fn une_ligne_en_etages() {
        let regles = &donnees().centrale;
        let mut centrale = EtatBase::neuve(0).centrale;
        centrale.lignes = vec![Ligne {
            pompes: vec![Some(1)],
            chaudieres: vec![Some(0), Some(0)],
            turbines: vec![Some(0), Some(0)],
            ..Ligne::default()
        }];
        let calcul = calculer(regles, &centrale, 100.0, 1.0);
        let ligne = &calcul.lignes[0];
        assert_eq!(
            (ligne.pompe_m3h, ligne.chaudiere_m3h, ligne.turbine_th),
            (40.0, 40.0, 80.0)
        );
        assert!((ligne.vapeur_th - 88.0).abs() < 1e-9);
        assert!((ligne.vapeur_utilisee_th - 80.0).abs() < 1e-9);
        assert!((calcul.brut_mw - 80.0).abs() < 1e-9);
        assert!((calcul.net_mw - 78.0).abs() < 1e-9);
        // Deux chaudières d'origine : deux fois la part de charbon de la ligne de départ (D535).
        assert!((calcul.combustible_kg_h - 16.0).abs() < 1e-9);
    }

    /// D578, D905 : un étage peut mêler les générations ; les turbines se partagent la vapeur à parts égales,
    /// chacune au plus sa capacité et à son rendement ; une chaudière sans combustible s'arrête seule.
    #[test]
    fn des_etages_de_generations_melees() {
        let regles = &donnees().centrale;
        let g = |n: usize| &regles.generations[n];
        let mut centrale = centrale_niv6();
        centrale.lignes = vec![Ligne {
            pompes: vec![Some(1), Some(1)],
            chaudieres: vec![Some(0), Some(0), Some(1)],
            turbines: vec![Some(2), None, Some(0)],
            nappe: 2,
            ..Ligne::default()
        }];
        let calcul = calculer(regles, &centrale, 100.0, 1.0);
        let ligne = &calcul.lignes[0];
        let eau = (2.0 * g(0).chaudiere_m3h + g(1).chaudiere_m3h).min(2.0 * g(1).pompe_m3h);
        assert_eq!(ligne.eau_m3h, eau);
        let vapeur =
            2.0 * g(0).chaudiere_m3h * g(0).vapeur_par_m3 + g(1).chaudiere_m3h * g(1).vapeur_par_m3;
        assert!((ligne.vapeur_th - vapeur).abs() < 1e-9);
        let part = vapeur / 2.0;
        let attendu =
            part.min(g(2).turbine_th) * g(2).mw_par_th + part.min(g(0).turbine_th) * g(0).mw_par_th;
        assert!(
            (ligne.mw - attendu).abs() < 1e-9,
            "{} ≠ {attendu}",
            ligne.mw
        );
        assert!(ligne.vapeur_utilisee_th < ligne.vapeur_th);
        assert!((ligne.pompe_mw - 2.0 * g(1).pompe_mw * eau / (2.0 * g(1).pompe_m3h)).abs() < 1e-9);
        // Sans charbon, la chaudière Gen I s'arrête ; celles d'origine tournent encore.
        centrale.stock.clear();
        let calcul = calculer(regles, &centrale, 100.0, 1.0);
        let ligne = &calcul.lignes[0];
        assert_eq!(ligne.chaudieres_a_sec, 1);
        assert_eq!(ligne.chaudiere_m3h, 2.0 * g(0).chaudiere_m3h);
        assert_eq!(ligne.eau_m3h, 2.0 * g(0).chaudiere_m3h);
    }

    #[test]
    fn le_nucleaire_demande_une_chaudiere_gen_2() {
        let regles = &donnees().centrale;
        let mut centrale = centrale_niv6();
        centrale.stock.clear();
        centrale.stock.insert(Combustible::Nucleaire, 5.0);
        // D904 : Gen. II au plus ; le nucléaire demande une chaudière Gen II (avant, Gen IV).
        for ligne in &mut centrale.lignes {
            for c in ligne.chaudieres.iter_mut().filter(|c| c.is_some()) {
                *c = Some(1);
            }
        }
        assert_eq!(calculer(regles, &centrale, 100.0, 1.0).net_mw, 0.0);
        centrale.lignes[0].chaudieres = vec![Some(2)];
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
        centrale.lignes[0].chaudieres = vec![Some(1)];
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
        // D580 : AUTO garde sa réserve au-dessus de la demande (10 %).
        let reserve = 100.0 * (1.0 + regles.auto_reserve_pct / 100.0);
        assert!((calcul.net_mw - reserve).abs() < 0.001, "{}", calcul.net_mw);
        // À la main, la même demande se couvre avec une charge plus basse : moins de combustible.
        let mut main = centrale.clone();
        main.mode = Mode::Manuel;
        main.charge_pct = (charge * 100.0).floor() as u32 - 5;
        let a_la_main = calculer(regles, &main, 100.0, main.charge_pct as f64 / 100.0);
        assert!(a_la_main.combustible_kg_h < calcul.combustible_kg_h);
        // Demande plus forte que la Centrale : plein régime, jamais de surcadençage en AUTO.
        assert_eq!(charge_appliquee(regles, &centrale, 100.0, 9_999.0), 1.0);
    }

    /// D535 : la chaudière d'origine brûle un peu de charbon, de plus en plus avec la charge, et
    /// continue de produire autant sans combustible.
    #[test]
    fn la_chaudiere_d_origine_brule_un_peu_de_combustible() {
        let regles = &donnees().centrale;
        // D911 : plus de pièces d'origine dans le jeu ; la règle reste éprouvée sur une ligne d'origine construite.
        let mut centrale = crate::etat::EtatBase::arrivee(0).centrale;
        centrale.lignes[0] = Ligne::simple(0, 0, 0);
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
