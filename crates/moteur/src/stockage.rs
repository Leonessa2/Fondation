//! Les stockages des bâtiments (D546) : chacun reçoit les objets qui lui sont destinés (robots,
//! personnel, tourelles, minerai…), jusqu'à sa capacité. L'Entrepôt prend tout ; le Quai et le
//! Spatioport n'en ont pas.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::{accepte, demande, generation_de, Refus};
use crate::donnees::Donnees;
use crate::etat::{objet_dans, EtatBase, EPSILON};
use crate::types::IdBatiment;

/// Ce qu'un bâtiment contient, et combien il peut en contenir.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Stockage {
    /// Objet → quantité (kg si vrac, sinon unités).
    pub contenu: BTreeMap<String, f64>,
    pub poids_kg: f64,
    pub capacite_kg: f64,
    /// D1475 : un bâtiment qui transforme a deux stockages, chacun de la capacité du bâtiment ; `poids_kg` et
    /// `capacite_kg` sont alors leur somme.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub entree: Option<Compartiment>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub sortie: Option<Compartiment>,
}

/// D1475 (Preda, 21/12 : « il faudrait un stockage Entrée et un stockage Sortie, l'un doit être ravitaillé et l'autre
/// vidé ») : l'un des deux stockages d'un bâtiment qui transforme.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Compartiment {
    pub contenu: BTreeMap<String, f64>,
    pub poids_kg: f64,
    pub capacite_kg: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Partie {
    Entree,
    Sortie,
}

impl Stockage {
    /// La part remplie, celle du plus plein des deux s'il a une Entrée et une Sortie (1 : plein).
    pub fn remplissage(&self) -> f64 {
        match (&self.entree, &self.sortie) {
            (Some(e), Some(s)) => f64::max(e.poids_kg / e.capacite_kg, s.poids_kg / s.capacite_kg),
            _ => self.poids_kg / self.capacite_kg,
        }
    }
}

/// D1475 : où va cet objet dans ce bâtiment ; rien s'il n'a qu'un stockage. Une matière que le bâtiment prend est à
/// l'Entrée, sauf s'il la fabrique et que le plan choisi ne s'en sert pas.
pub fn partie_de(d: &Donnees, etat: &EtatBase, id: IdBatiment, objet: &str) -> Option<Partie> {
    let p = &d.production;
    let entre = match id {
        // Le charbon sort d'une roche, et n'entre que si on l'a chargé (il est dans la file).
        IdBatiment::Raffinerie => p
            .raffinerie
            .traite(&d.roches, &etat.raffinerie.ordre, objet)
            .is_some(),
        IdBatiment::Recycleur => accepte(d, id, objet),
        // D1630 : une Gen II sort du Fusionneur, ou y entre : c'est le plan choisi qui le dit.
        IdBatiment::Fusionneur => match &etat.plan_fusion {
            Some(plan) => objet == plan,
            None => generation_de(objet).is_some_and(|(_, g)| g <= p.fusionneur.saut),
        },
        IdBatiment::Faconneuse => accepte(d, id, objet),
        IdBatiment::Assembleuse => entre_en_atelier(d, etat, id, &p.assembleuse.recettes, objet),
        IdBatiment::Constructeur => entre_en_atelier(d, etat, id, &p.constructeur.recettes, objet),
        IdBatiment::Chantier => entre_en_atelier(d, etat, id, &p.chantier.recettes, objet),
        _ => return None,
    };
    Some(if entre {
        Partie::Entree
    } else {
        Partie::Sortie
    })
}

fn entre_en_atelier(
    d: &Donnees,
    etat: &EtatBase,
    id: IdBatiment,
    recettes: &[crate::donnees::RecetteFaconneuse],
    objet: &str,
) -> bool {
    accepte(d, id, objet)
        && (demande(d, etat, id, objet) || !recettes.iter().any(|r| r.sortie == objet))
}

/// Capacité du stockage d'un bâtiment à son niveau actuel (0 : il n'en a pas).
pub fn capacite_kg(d: &Donnees, etat: &EtatBase, id: IdBatiment) -> f64 {
    let niveau = etat.niveau(id);
    match id {
        IdBatiment::Entrepot => d.production.entrepot.capacite_kg(niveau),
        IdBatiment::Centrale => d.centrale.capacite_stock_kg(niveau),
        _ => d
            .batiments
            .fiche(id)
            .stockage_kg(&d.batiments.regles, niveau),
    }
}

/// D917 (Preda) : une notification quand le stockage d'un bâtiment arrive à 90 % de sa capacité. Une seule fois :
/// le bâtiment est retenu jusqu'à redescendre sous 85 %. D1623 : avec une Entrée et une Sortie, seule la Sortie bloque
/// (une Entrée pleine a de quoi travailler) ; et un Bras chargeur la vide sans qu'on le demande.
pub const ALERTE_STOCKAGE: f64 = 0.9;
const REARME_STOCKAGE: f64 = 0.85;

/// D1539 : au début d'un pas de temps : ce qui a débordé d'un coup (une livraison) s'annonce à cette heure, et on retient le
/// remplissage des autres, pour savoir quand ils passent l'alerte pendant le pas.
pub(crate) fn a_surveiller(
    d: &Donnees,
    etat: &mut EtatBase,
    instant: i64,
) -> Vec<(IdBatiment, f64)> {
    if etat.tutoriel < crate::etat::TUTO_LIBRE {
        return Vec::new();
    }
    alerter(d, etat, instant);
    IdBatiment::TOUS
        .into_iter()
        .filter(|b| *b != IdBatiment::Centrale && !etat.stockages_alertes.contains(b))
        .filter_map(|b| Some((b, stockage(d, etat, b)?.remplissage())))
        .collect()
}

/// D1539 : après un pas de `pas_h` heures commencé à `debut` : les stockages qui ont passé l'alerte, à l'heure où ils l'ont
/// passée (ils se remplissent régulièrement pendant un pas).
pub(crate) fn franchis(
    d: &Donnees,
    etat: &mut EtatBase,
    avant: &[(IdBatiment, f64)],
    debut: i64,
    pas_h: f64,
) {
    for &(id, hier) in avant {
        let Some(part) = stockage(d, etat, id).map(|s| s.remplissage()) else {
            continue;
        };
        if part < ALERTE_STOCKAGE || part <= hier {
            continue;
        }
        let quand = pas_h * ((ALERTE_STOCKAGE - hier) / (part - hier)).clamp(0.0, 1.0);
        etat.stockages_alertes.push(id);
        let quoi = crate::journal::Evenement::StockagePresquePlein {
            batiment: id,
            pct: (ALERTE_STOCKAGE * 100.0).round(),
        };
        crate::journal::noter(etat, debut + (quand * 3600.0).round() as i64, quoi);
    }
}

/// D1543 : ce que l'ordre du joueur vient lui-même de remplir (il charge la Raffinerie) ne s'annonce pas : il le sait.
pub(crate) fn deja_su(d: &Donnees, avant: &EtatBase, etat: &mut EtatBase) {
    for id in IdBatiment::TOUS {
        if id == IdBatiment::Centrale || etat.stockages_alertes.contains(&id) {
            continue;
        }
        let part = |e: &EtatBase| stockage(d, e, id).map_or(0.0, |s| s.remplissage());
        let apres = part(etat);
        if apres >= ALERTE_STOCKAGE && part(avant) < ALERTE_STOCKAGE {
            etat.stockages_alertes.push(id);
        }
    }
}

pub fn alerter(d: &Donnees, etat: &mut EtatBase, instant: i64) {
    // La Centrale n'en est pas : son stockage de combustible, le joueur le remplit lui-même.
    for id in IdBatiment::TOUS
        .into_iter()
        .filter(|&b| b != IdBatiment::Centrale)
    {
        let Some(s) = stockage(d, etat, id) else {
            continue;
        };
        let part = match (&s.entree, &s.sortie) {
            (Some(_), Some(sortie)) => sortie.poids_kg / sortie.capacite_kg,
            _ => s.remplissage(),
        };
        let deja = etat.stockages_alertes.contains(&id);
        if part >= ALERTE_STOCKAGE && !deja && !crate::ateliers::equipe(d, etat, id) {
            etat.stockages_alertes.push(id);
            let quoi = crate::journal::Evenement::StockagePresquePlein {
                batiment: id,
                pct: (part * 100.0).floor(),
            };
            crate::journal::noter(etat, instant, quoi);
        } else if part < REARME_STOCKAGE && deja {
            etat.stockages_alertes.retain(|&b| b != id);
        }
    }
}

/// Ce que contient un bâtiment.
pub fn contenu(d: &Donnees, etat: &EtatBase, id: IdBatiment) -> BTreeMap<String, f64> {
    let mut contenu = BTreeMap::new();
    let mut mettre = |objet: String, quantite: f64| {
        if quantite > EPSILON {
            *contenu.entry(objet).or_insert(0.0) += quantite;
        }
    };
    match id {
        IdBatiment::Entrepot => {
            for (objet, quantite) in &etat.entrepot {
                if d.objet(objet).is_some_and(|o| o.categorie != "machine")
                    && !etat.range_a_la_fonderie(objet)
                {
                    mettre(objet.clone(), *quantite);
                }
            }
        }
        IdBatiment::Centrale => {
            for (combustible, kg) in &etat.centrale.stock {
                mettre(combustible.nom().to_string(), *kg);
            }
        }
        // Les unités au travail (personnel, IA, baies, robots, tourelles) ne comptent pas dans le
        // stockage (D548) : elles occupent leurs places, pas les kg.
        IdBatiment::Foreuse => {
            mettre(d.production.foreuse.objet.clone(), etat.foreuse.stock);
        }
        IdBatiment::Raffinerie => {
            let r = &d.production.raffinerie;
            mettre(r.entree.clone(), etat.stock(&r.charge));
        }
        // Les scories qu'on lui a données (D552).
        IdBatiment::Recycleur => {
            let r = &d.production.recycleur;
            mettre(r.objet.clone(), etat.stock(&r.charge));
        }
        _ => {}
    }
    // Ce qu'on a chargé dans le bâtiment et ce qu'il a fabriqué (D572).
    if !matches!(id, IdBatiment::Entrepot | IdBatiment::Centrale) {
        for (cle, quantite) in &etat.entrepot {
            if let Some(objet) = objet_dans(id, cle) {
                mettre(objet.to_string(), *quantite);
            }
        }
    }
    contenu
}

/// Le stockage d'un bâtiment ; aucun s'il n'en a pas.
pub fn stockage(d: &Donnees, etat: &EtatBase, id: IdBatiment) -> Option<Stockage> {
    let capacite_kg = capacite_kg(d, etat, id);
    if capacite_kg <= 0.0 {
        return None;
    }
    let contenu = contenu(d, etat, id);
    // D976 : à l'Entrepôt, les liquides sont dans la Cuve.
    let poids_kg = contenu
        .iter()
        .filter(|(o, _)| id != IdBatiment::Entrepot || !d.liquide(o))
        .map(|(o, q)| q * d.poids_kg(o))
        .sum();
    // D1475 : l'Entrée et la Sortie d'un bâtiment qui transforme.
    let cote = |partie: Partie| {
        partie_de(d, etat, id, "")?;
        let contenu: BTreeMap<String, f64> = contenu
            .iter()
            .filter(|(o, _)| partie_de(d, etat, id, o) == Some(partie))
            .map(|(o, q)| (o.clone(), *q))
            .collect();
        let poids_kg = contenu.iter().map(|(o, q)| q * d.poids_kg(o)).sum();
        Some(Compartiment {
            contenu,
            poids_kg,
            capacite_kg,
        })
    };
    let (entree, sortie) = (cote(Partie::Entree), cote(Partie::Sortie));
    let nombre = if entree.is_some() { 2.0 } else { 1.0 };
    Some(Stockage {
        contenu,
        poids_kg,
        capacite_kg: capacite_kg * nombre,
        entree,
        sortie,
    })
}

/// Place encore libre dans le stockage d'un bâtiment, en kg ; D1475 : dans son Entrée s'il en a une.
pub fn place_kg(d: &Donnees, etat: &EtatBase, id: IdBatiment) -> f64 {
    stockage(d, etat, id).map_or(0.0, |s| match &s.entree {
        Some(e) => (e.capacite_kg - e.poids_kg).max(0.0),
        None => (s.capacite_kg - s.poids_kg).max(0.0),
    })
}

/// D1475 : la place libre dans sa Sortie (dans son stockage s'il n'en a qu'un).
pub fn place_sortie_kg(d: &Donnees, etat: &EtatBase, id: IdBatiment) -> f64 {
    stockage(d, etat, id).map_or(0.0, |s| match &s.sortie {
        Some(e) => (e.capacite_kg - e.poids_kg).max(0.0),
        None => (s.capacite_kg - s.poids_kg).max(0.0),
    })
}

/// Refuse si le bâtiment contient plus que son stockage ne permet.
pub fn verifier(d: &Donnees, etat: &EtatBase, id: IdBatiment) -> Result<(), Refus> {
    match stockage(d, etat, id) {
        Some(s) if s.remplissage() > 1.0 + 1e-9 => Err(Refus::StockagePlein),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    #[test]
    fn chaque_batiment_a_son_stockage_sauf_le_quai_le_spatioport_et_le_commandement() {
        let d = donnees();
        let etat = EtatBase::neuve(0);
        for id in IdBatiment::TOUS {
            // D881 : le Commandement n'a que des emplacements (opérateurs, modules).
            let attendu = !matches!(
                id,
                IdBatiment::Quai
                    | IdBatiment::Spatioport
                    | IdBatiment::Commandement
                    | IdBatiment::Bourse
                    // D1333 : les nouveaux bâtiments de la colonie n'ont pas encore de stockage.
                    | IdBatiment::Caserne
                    | IdBatiment::Radar
                    | IdBatiment::Gare
                    // D1433 : la Cuisine puise dans l'Entrepôt.
                    | IdBatiment::Cuisine
            );
            assert_eq!(stockage(d, &etat, id).is_some(), attendu, "{id:?}");
        }
    }

    #[test]
    fn le_minerai_charge_compte_pour_la_raffinerie_pas_pour_l_entrepot() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.ajouter("minerai_charge", 300.0);
        let r = stockage(d, &etat, IdBatiment::Raffinerie).unwrap();
        assert!((r.poids_kg - 300.0).abs() < 1e-9);
        let e = stockage(d, &etat, IdBatiment::Entrepot).unwrap();
        assert!(!e.contenu.contains_key("minerai_charge"));
        assert!((e.poids_kg - etat.poids_entrepot_kg(d)).abs() < 1e-9);
    }

    /// D2012 : les moules du colon attendent à la Fonderie ; sans elle, ils pèsent à l'Entrepôt.
    #[test]
    fn les_moules_sont_ranges_a_la_fonderie() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.installes.retain(|b| *b != IdBatiment::Fonderie);
        let vide = etat.poids_entrepot_kg(d);
        etat.ajouter("moule_disque", 1.0);
        assert!((etat.poids_entrepot_kg(d) - vide - d.poids_kg("moule_disque")).abs() < 1e-9);
        let e = stockage(d, &etat, IdBatiment::Entrepot).unwrap();
        assert!(e.contenu.contains_key("moule_disque"));

        etat.installes.push(IdBatiment::Fonderie);
        assert!((etat.poids_entrepot_kg(d) - vide).abs() < 1e-9);
        let e = stockage(d, &etat, IdBatiment::Entrepot).unwrap();
        assert!(!e.contenu.contains_key("moule_disque"));
        assert!((e.poids_kg - etat.poids_entrepot_kg(d)).abs() < 1e-9);
        assert!(crate::faconneuse::moule_possede(&etat, "disque"));
        // Un Entrepôt plein n'empêche pas d'en acheter un.
        etat.ajouter("roche_brute", 1e6);
        assert!(crate::actions::place_commande(d, &etat, &[("moule_carre", 40.0)]).is_ok());
        assert!(crate::actions::place_commande(d, &etat, &[("plaque", 40.0)]).is_err());
    }

    /// D1475 : la Raffinerie a une Entrée et une Sortie ; chacune se vide seule, et la Sortie pleine l'arrête.
    #[test]
    fn l_entree_et_la_sortie_de_la_raffinerie() {
        use crate::actions::{jouer_avec, Action};
        use crate::etat::cle_dans;
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_FINI;
        let r = IdBatiment::Raffinerie;
        let cap = capacite_kg(d, &etat, r);
        etat.ajouter(&cle_dans(r, "roche_brute"), 100.0);
        etat.ajouter(&cle_dans(r, "ferrite"), cap);
        let s = stockage(d, &etat, r).unwrap();
        let (e, o) = (s.entree.clone().unwrap(), s.sortie.clone().unwrap());
        assert_eq!(e.contenu.keys().collect::<Vec<_>>(), ["roche_brute"]);
        assert_eq!(o.contenu.keys().collect::<Vec<_>>(), ["ferrite"]);
        assert!((s.capacite_kg - 2.0 * cap).abs() < 1e-9);
        assert!((place_kg(d, &etat, r) - (cap - 100.0)).abs() < 1e-6);
        let m = |etat: &EtatBase| crate::bilan::calculer(etat).machines[&r].clone();
        assert_eq!(m(&etat).frein, Some(crate::bilan::Frein::StockagePlein));
        let vider = |partie| Action::Vider {
            batiment: r,
            partie,
            objet: None,
        };
        jouer_avec(d, &mut etat, &vider(Some(Partie::Sortie)), 0).unwrap();
        assert_eq!(etat.stock(&cle_dans(r, "ferrite")), 0.0);
        assert_eq!(etat.stock(&cle_dans(r, "roche_brute")), 100.0);
        assert!(m(&etat).debit_h > 0.0);
        jouer_avec(d, &mut etat, &vider(Some(Partie::Entree)), 0).unwrap();
        assert_eq!(etat.stock("roche_brute"), 100.0);
    }

    /// D917 : à 90 % de sa capacité, le stockage d'un bâtiment est annoncé une fois au Canal Radio ; de nouveau
    /// seulement après être redescendu sous 85 %.
    #[test]
    fn le_stockage_presque_plein_s_annonce() {
        use crate::journal::Evenement;
        let d = crate::donnees::donnees();
        let mut etat = EtatBase::neuve_avec(d, 0);
        let cap = capacite_kg(d, &etat, IdBatiment::Entrepot);
        let objet = "ferrite";
        let kg = d.poids_kg(objet);
        let annonces = |e: &EtatBase| {
            e.journal
                .iter()
                .filter(|m| {
                    matches!(
                        m.quoi,
                        Evenement::StockagePresquePlein {
                            batiment: IdBatiment::Entrepot,
                            ..
                        }
                    )
                })
                .count()
        };
        let avant = stockage(d, &etat, IdBatiment::Entrepot).unwrap().poids_kg;
        etat.ajouter(objet, (cap * 0.95 - avant) / kg);
        alerter(d, &mut etat, 10);
        alerter(d, &mut etat, 20);
        assert_eq!(annonces(&etat), 1);
        let q = etat.stock(objet);
        etat.ajouter(objet, -q * 0.5);
        alerter(d, &mut etat, 30);
        assert!(etat.stockages_alertes.is_empty());
        etat.ajouter(objet, q * 0.5);
        alerter(d, &mut etat, 40);
        assert_eq!(annonces(&etat), 2);
    }

    /// D1623 : une Entrée pleine ne s'annonce pas, une Sortie pleine si ; avec un Bras chargeur, rien.
    #[test]
    fn seule_la_sortie_pleine_s_annonce() {
        let d = crate::donnees::donnees();
        let id = IdBatiment::Raffinerie;
        let annonce = |objet: &str, bras: bool| {
            let mut etat = EtatBase::neuve_avec(d, 0);
            if bras {
                let module = d.production.file_ateliers.bras.clone();
                etat.modules.entry(id).or_default().push(module);
            }
            let cap = capacite_kg(d, &etat, id);
            etat.ajouter(
                &crate::etat::cle_dans(id, objet),
                cap * 0.95 / d.poids_kg(objet),
            );
            alerter(d, &mut etat, 10);
            etat.stockages_alertes.contains(&id)
        };
        assert!(!annonce("roche_brute", false));
        assert!(annonce("ferrite", false));
        assert!(!annonce("ferrite", true));
    }
}
