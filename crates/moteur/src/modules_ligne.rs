//! D943 : les modules de ligne et les plans de Gen II des Workers.
//!
//! - Preda (Q-K145) : « il doit être posé dans une ligne de l'Excavation, il utilise des CPU, genre 2, il vide quand
//!   le stockage de l'Excavation atteint 85 % » : le module de vidage.
//! - Preda (Q-K139) : « le module de ravitaillement est par ligne, on peut lui donner un seuil ou une quantité
//!   définie, il utilise 2 CPU » : sous son seuil (en % de la capacité de la Centrale), il remplit le stock de combustible
//!   de la Centrale depuis l'Entrepôt, jusqu'à pleine capacité, ou d'une quantité fixe si le colon l'a réglée.
//! - Preda (Q-K135) : « le plan est un consommable, on ne peut en produire qu'un par plan ; plaques + fil + 3 Gen I » :
//!   chaque équipement à Gen I et Gen II a son plan, vendu en Métropole aux Workers ; la Façonneuse en fait une Gen II.
//!
//! Les modules se fabriquent à la Façonneuse (ligue Worker) et se revendent au Comptoir (D645).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::bilan::Bilan;
use crate::donnees::{Article, Donnees, FicheObjet, Ingredient, RecetteFaconneuse};
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::types::{Combustible, IdBatiment, Ligue};

/// Le réglage d'un module de ravitaillement (D943).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct Ravitaillement {
    /// Sous ce stock (en % de la capacité de la Centrale), le module ravitaille.
    pub seuil_pct: f64,
    /// Ce qu'il apporte à chaque fois (kg) ; aucun : jusqu'à pleine capacité.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub quantite_kg: Option<f64>,
}

/// Le plan de Gen II d'un équipement (« robx » → « plan_robx »).
pub fn plan(racine: &str) -> String {
    format!("plan_{racine}")
}

/// Les équipements qui ont une Gen I et une Gen II.
fn a_deux_generations(d: &Donnees) -> Vec<String> {
    d.objets
        .objets
        .iter()
        .filter_map(|o| o.id.strip_suffix("_1"))
        .filter(|racine| {
            let gen2 = format!("{racine}_2");
            // D1602 : une Gen II qui a sa recette (les missiles, les contre-mesures) n'a pas besoin de plan.
            let directe = d
                .production
                .assembleuse
                .recettes
                .iter()
                .any(|r| r.sortie == gen2);
            d.objet(&gen2).is_some() && !directe
        })
        .map(str::to_string)
        .collect()
}

/// Ajoute aux données les plans de Gen II : leur objet, leur article en Métropole (aux Workers, chez la compagnie de
/// la Gen I) et leur recette à la Façonneuse.
pub fn deployer(d: &mut Donnees) {
    let r = d.production.assembleuse.plans.clone();
    for racine in a_deux_generations(d) {
        let id = plan(&racine);
        let gen1 = format!("{racine}_1");
        d.objets.objets.push(FicheObjet {
            id: id.clone(),
            categorie: "plan".into(),
            vrac: false,
            poids_kg: 0.1,
            liquide: false,
        });
        if let Some(a) = d.article(&gen1).cloned() {
            d.metropole.articles.push(Article {
                objet: id.clone(),
                compagnie: a.compagnie,
                ligue: Some(Ligue::Worker),
                aussi: Vec::new(),
                achat: a.achat.map(|p| (p * r.prix_pct / 100.0).round()),
                vente: None,
                valeur: None,
                secours: false,
            });
        }
        let ingredient = |objet: &str, quantite: f64| Ingredient {
            objet: objet.into(),
            quantite,
        };
        d.production.assembleuse.recettes.push(RecetteFaconneuse {
            id: id.clone(),
            sortie: format!("{racine}_2"),
            quantite: 1.0,
            entrees: vec![
                ingredient(&id, 1.0),
                ingredient(&gen1, r.gen1),
                ingredient("plaque", r.plaques),
                ingredient("faisceau", r.faisceaux),
            ],
            module: None,
            ligue: Some(Ligue::Worker),
            dechets: Vec::new(),
            duree: None,
            niveau: None,
            rayon: Some("plans".into()),
        });
    }
}

/// Le CPU qu'occupent les modules posés.
pub fn cpu(d: &Donnees, etat: &EtatBase) -> u32 {
    let n = etat.foreuse.vidages.len()
        + etat
            .centrale
            .lignes
            .iter()
            .filter(|l| l.ravitaillement.is_some())
            .count();
    // D1548 : et les modules de tir du Périmètre.
    n as u32 * d.production.modules_ligne.cpu
        + etat.modules_tir.len() as u32 * d.production.perimetre.module_cpu
}

/// Le module qui se pose dans les lignes de ce bâtiment.
fn objet_de(d: &Donnees, batiment: IdBatiment) -> Result<&str, Refus> {
    let r = &d.production.modules_ligne;
    match batiment {
        IdBatiment::Foreuse => Ok(&r.vidage),
        IdBatiment::Centrale => Ok(&r.ravitaillement),
        _ => Err(Refus::DemandeInvalide),
    }
}

/// Poser un module de l'Entrepôt dans une ligne de l'Excavation ou de la Centrale.
pub fn poser(
    d: &Donnees,
    etat: &mut EtatBase,
    batiment: IdBatiment,
    ligne: usize,
) -> Result<(), Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    let objet = objet_de(d, batiment)?.to_string();
    let libre = crate::bilan::cpu_total(d, etat).saturating_sub(crate::bilan::cpu_utilise(d, etat));
    match batiment {
        IdBatiment::Foreuse => {
            if ligne
                >= d.production
                    .foreuse
                    .lignes(etat.niveau(IdBatiment::Foreuse))
            {
                return Err(Refus::DemandeInvalide);
            }
            if etat.foreuse.vidages.contains(&ligne) {
                return Err(Refus::DemandeInvalide);
            }
        }
        _ => {
            let l = etat
                .centrale
                .lignes
                .get(ligne)
                .ok_or(Refus::DemandeInvalide)?;
            if l.ravitaillement.is_some() {
                return Err(Refus::DemandeInvalide);
            }
        }
    }
    if libre < d.production.modules_ligne.cpu {
        return Err(Refus::CpuInsuffisant);
    }
    if etat.stock(&objet) + 1e-9 < 1.0 {
        return Err(Refus::ObjetAbsent);
    }
    etat.ajouter(&objet, -1.0);
    if batiment == IdBatiment::Foreuse {
        etat.foreuse.vidages.push(ligne);
        etat.foreuse.vidages.sort_unstable();
    } else {
        etat.centrale.lignes[ligne].ravitaillement = Some(Ravitaillement {
            seuil_pct: d.production.modules_ligne.seuil_pct,
            quantite_kg: None,
        });
    }
    Ok(())
}

/// Retirer le module d'une ligne : il revient à l'Entrepôt.
pub fn retirer(
    d: &Donnees,
    etat: &mut EtatBase,
    batiment: IdBatiment,
    ligne: usize,
) -> Result<(), Refus> {
    let objet = objet_de(d, batiment)?.to_string();
    let pose = if batiment == IdBatiment::Foreuse {
        let avant = etat.foreuse.vidages.len();
        etat.foreuse.vidages.retain(|&l| l != ligne);
        etat.foreuse.vidages.len() < avant
    } else {
        etat.centrale
            .lignes
            .get_mut(ligne)
            .and_then(|l| l.ravitaillement.take())
            .is_some()
    };
    if !pose {
        return Err(Refus::EmplacementVide);
    }
    etat.ajouter(&objet, 1.0);
    Ok(())
}

/// Régler le module de ravitaillement d'une ligne de la Centrale.
pub fn regler(
    etat: &mut EtatBase,
    ligne: usize,
    seuil_pct: f64,
    quantite_kg: Option<f64>,
) -> Result<(), Refus> {
    if !(0.0..=100.0).contains(&seuil_pct)
        || quantite_kg.is_some_and(|q| !q.is_finite() || q <= 0.0)
    {
        return Err(Refus::QuantiteInvalide);
    }
    let module = etat
        .centrale
        .lignes
        .get_mut(ligne)
        .and_then(|l| l.ravitaillement.as_mut())
        .ok_or(Refus::EmplacementVide)?;
    module.seuil_pct = seuil_pct;
    module.quantite_kg = quantite_kg;
    Ok(())
}

/// Le combustible que ravitaille la ligne : le premier de son ordre (ou de l'ordre général) qu'a l'Entrepôt.
/// D1307 : le module prend à l'Entrepôt, pas à la Cuve : un liquide (le carburant) y reste pour les véhicules ; on le met
/// à la Centrale à la main, ou par le plein automatique de LePlein.
fn combustible_de(d: &Donnees, etat: &EtatBase, ligne: usize) -> Option<Combustible> {
    let l = etat.centrale.lignes.get(ligne)?;
    let ordre = l.priorites.as_ref().unwrap_or(&etat.centrale.priorites);
    ordre
        .iter()
        .copied()
        .find(|c| !d.liquide(c.nom()) && etat.stock(c.nom()) > 1e-9)
}

/// Le seuil (kg) de vidage du stockage de l'Excavation.
fn seuil_vidage(d: &Donnees, etat: &EtatBase) -> f64 {
    crate::stockage::capacite_kg(d, etat, IdBatiment::Foreuse)
        * d.production.modules_ligne.vidage_pct
        / 100.0
}

/// Ce qu'il y a dans le stockage de l'Excavation (kg).
fn stockage_excavation(d: &Donnees, etat: &EtatBase) -> f64 {
    crate::stockage::capacite_kg(d, etat, IdBatiment::Foreuse)
        - crate::stockage::place_kg(d, etat, IdBatiment::Foreuse)
}

/// Les modules agissent : l'Excavation pleine à `vidage_pct` se vide dans l'Entrepôt (ce qui y tient) ; un stock de
/// combustible sous son seuil est ravitaillé depuis l'Entrepôt.
pub fn agir(d: &Donnees, etat: &mut EtatBase) {
    if etat.tutoriel < TUTO_LIBRE {
        return;
    }
    if !etat.foreuse.vidages.is_empty()
        && etat.connecte(IdBatiment::Foreuse)
        && stockage_excavation(d, etat) >= seuil_vidage(d, etat) - 1e-6
    {
        vider(d, etat);
    }
    for ligne in 0..etat.centrale.lignes.len() {
        let Some(module) = etat.centrale.lignes[ligne].ravitaillement.clone() else {
            continue;
        };
        if !etat.connecte(IdBatiment::Centrale) {
            break;
        }
        let Some(c) = combustible_de(d, etat, ligne) else {
            continue;
        };
        let capacite = d
            .centrale
            .capacite_stock_kg(etat.niveau(IdBatiment::Centrale));
        if etat.centrale.stock_de(c) > capacite * module.seuil_pct / 100.0 + 1e-6 {
            continue;
        }
        let place = (capacite - etat.centrale.stock_total_kg()).max(0.0);
        let quantite = module
            .quantite_kg
            .unwrap_or(place)
            .min(place)
            .min(etat.stock(c.nom()));
        if quantite > 1e-9 {
            etat.ajouter(c.nom(), -quantite);
            *etat.centrale.stock.entry(c).or_insert(0.0) += quantite;
        }
    }
}

/// Vide le stockage de l'Excavation dans l'Entrepôt, autant qu'il y tient (jusqu'à sa surcharge de blocage).
fn vider(d: &Donnees, etat: &mut EtatBase) {
    let limite = crate::stockage::capacite_kg(d, etat, IdBatiment::Entrepot)
        * (1.0 + d.batiments.regles.surcharge_blocage);
    let mut place = (limite - etat.poids_entrepot_kg(d)).max(0.0);
    let cles: Vec<String> = etat
        .entrepot
        .keys()
        .filter(|cle| crate::etat::objet_dans(IdBatiment::Foreuse, cle).is_some())
        .cloned()
        .collect();
    for cle in cles {
        let objet = crate::etat::objet_dans(IdBatiment::Foreuse, &cle)
            .unwrap_or_default()
            .to_string();
        let poids = d.poids_kg(&objet).max(1e-9);
        let quantite = etat.stock(&cle).min(place / poids);
        if quantite <= 1e-9 {
            continue;
        }
        etat.ajouter(&cle, -quantite);
        etat.ajouter(&objet, quantite);
        place -= quantite * poids;
    }
    let minerai = etat
        .foreuse
        .stock
        .min(place / d.poids_kg("minerai_brut").max(1e-9));
    if minerai > 1e-9 {
        etat.foreuse.stock -= minerai;
        etat.ajouter("minerai_brut", minerai);
    }
}

/// Dans combien d'heures un module aura à agir (le temps s'y arrête) : l'Excavation atteint son seuil de vidage, un
/// combustible ravitaillé descend à son seuil.
pub fn prochain(d: &Donnees, etat: &EtatBase, bilan: &Bilan) -> Option<f64> {
    if etat.tutoriel < TUTO_LIBRE {
        return None;
    }
    let mut pas = f64::INFINITY;
    if !etat.foreuse.vidages.is_empty() {
        let kg_h: f64 = bilan
            .debits
            .iter()
            .filter_map(|(cle, &debit)| {
                crate::etat::objet_dans(IdBatiment::Foreuse, cle).map(|o| debit * d.poids_kg(o))
            })
            .sum();
        let reste = seuil_vidage(d, etat) - stockage_excavation(d, etat);
        if kg_h > 1e-12 && reste > 1e-6 {
            pas = pas.min(reste / kg_h);
        }
    }
    let capacite = d
        .centrale
        .capacite_stock_kg(etat.niveau(IdBatiment::Centrale));
    for (ligne, l) in etat.centrale.lignes.iter().enumerate() {
        let Some(module) = &l.ravitaillement else {
            continue;
        };
        let Some(c) = combustible_de(d, etat, ligne) else {
            continue;
        };
        let kg_h = bilan
            .centrale
            .combustibles_kg_h
            .get(&c)
            .copied()
            .unwrap_or(0.0);
        let reste = etat.centrale.stock_de(c) - capacite * module.seuil_pct / 100.0;
        if kg_h > 1e-12 && reste > 1e-6 {
            pas = pas.min(reste / kg_h);
        }
    }
    pas.is_finite().then_some(pas)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;
    use crate::etat::TUTO_FINI;

    fn base_libre() -> EtatBase {
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = TUTO_FINI;
        etat
    }

    /// D943 : chaque équipement à deux générations a son plan, vendu aux Workers, et sa recette de Gen II.
    #[test]
    fn les_plans_de_gen_2() {
        let d = donnees();
        let recette = d
            .production
            .assembleuse
            .recettes
            .iter()
            .find(|r| r.id == "plan_robx")
            .expect("le plan du ROBX");
        assert_eq!(recette.sortie, "robx_2");
        assert_eq!(recette.ligue, Some(Ligue::Worker));
        assert!(recette
            .entrees
            .iter()
            .any(|i| i.objet == "robx_1" && i.quantite == 3.0));
        let article = d.article("plan_robx").expect("en Métropole");
        assert_eq!(article.ligue, Some(Ligue::Worker));
        assert!(d.objet("plan_tourelle_magique").is_some());
    }

    /// D943 : le module de vidage occupe 2 CPU et vide l'Excavation à 85 % ; la Centrale ravitaillée tient tout du long.
    #[test]
    fn le_module_de_vidage_vide_l_excavation() {
        let d = donnees();
        let mut etat = base_libre();
        // De quoi faire tourner les robots avec deux modules posés.
        etat.commandement.personnel.push(0);
        etat.ajouter("module_vidage", 1.0);
        etat.ajouter("module_ravitaillement", 1.0);
        etat.ajouter("charbon", 20_000.0);
        let avant = crate::bilan::cpu_utilise(d, &etat);
        poser(d, &mut etat, IdBatiment::Foreuse, 0).unwrap();
        poser(d, &mut etat, IdBatiment::Centrale, 0).unwrap();
        assert_eq!(etat.foreuse.vidages, vec![0]);
        assert_eq!(cpu(d, &etat), 4);
        assert_eq!(crate::bilan::cpu_utilise(d, &etat), avant + 4);
        let capacite = crate::stockage::capacite_kg(d, &etat, IdBatiment::Foreuse);
        crate::temps::avancer_avec(d, &mut etat, 3 * 86_400);
        // L'Excavation ne s'est jamais arrêtée pleine : son stockage reste sous 85 %, le reste est à l'Entrepôt.
        assert!(stockage_excavation(d, &etat) < capacite * 0.86);
        let sorti: f64 = d.roches.roches.iter().map(|r| etat.stock(&r.id)).sum();
        assert!(
            sorti > capacite,
            "{sorti} kg vidés pour {capacite} kg de stockage"
        );
        retirer(d, &mut etat, IdBatiment::Foreuse, 0).unwrap();
        assert!(etat.foreuse.vidages.is_empty());
        assert_eq!(etat.stock("module_vidage"), 1.0);
        assert!(retirer(d, &mut etat, IdBatiment::Foreuse, 0).is_err());
    }

    /// D943 : le module de ravitaillement remplit la Centrale depuis l'Entrepôt sous son seuil, d'une quantité fixe.
    #[test]
    fn le_module_de_ravitaillement_remplit_la_centrale() {
        let d = donnees();
        let mut etat = base_libre();
        etat.ajouter("module_ravitaillement", 1.0);
        etat.ajouter("charbon", 10_000.0);
        poser(d, &mut etat, IdBatiment::Centrale, 0).unwrap();
        regler(&mut etat, 0, 30.0, Some(400.0)).unwrap();
        // 1 t au départ, 160 kg/h : sous 300 kg après 4 h 22, puis 400 kg à chaque fois.
        crate::temps::avancer_avec(d, &mut etat, 6 * 3600);
        assert!((etat.centrale.stock_de(Combustible::Charbon) - 440.0).abs() < 1e-6);
        assert!((etat.stock("charbon") - 9_600.0).abs() < 1e-6);
        crate::temps::avancer_avec(d, &mut etat, 30 * 3600);
        // 30 h à 160 kg/h : la Centrale (1 t) n'a jamais manqué de charbon, l'Entrepôt l'a fourni.
        assert!(etat.centrale.stock_de(Combustible::Charbon) > 0.0);
        assert!(etat.stock("charbon") < 10_000.0 - 3_000.0);
        assert!(regler(&mut etat, 1, 30.0, None).is_err());
        assert!(regler(&mut etat, 0, 130.0, None).is_err());
    }

    /// D1307 : le module ne prend pas le carburant de la Cuve (gardé pour les véhicules), même sans autre combustible.
    #[test]
    fn le_module_laisse_le_carburant_a_la_cuve() {
        let d = donnees();
        let mut etat = base_libre();
        etat.ajouter("module_ravitaillement", 1.0);
        poser(d, &mut etat, IdBatiment::Centrale, 0).unwrap();
        etat.centrale.stock.clear();
        etat.ajouter("carburant", 500.0);
        crate::temps::avancer_avec(d, &mut etat, 3600);
        assert_eq!(etat.stock("carburant"), 500.0);
        assert_eq!(etat.centrale.stock_de(Combustible::Carburant), 0.0);
    }
}
