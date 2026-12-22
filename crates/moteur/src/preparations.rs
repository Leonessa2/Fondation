//! D1625 : préparer une amélioration. Les matériaux d'un bâtiment (des lingots, des plaques, du fil) sont aussi ce que les
//! ateliers consomment : sans rien pour les retenir, ils partaient dans la commande suivante avant que le colon n'ait pu s'en
//! servir. D'un geste, le colon les met de côté : la base les retient dès qu'ils arrivent à l'Entrepôt, avant tout atelier, et
//! lance ce qui manque. L'amélioration reste à lancer par lui, quand tout est là.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::{cout_amelioration, Materiau, Refus};
use crate::donnees::Donnees;
use crate::etat::EtatBase;
use crate::types::IdBatiment;

/// Ce qui est mis de côté pour le prochain niveau d'un bâtiment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Preparation {
    pub batiment: IdBatiment,
    pub mis: BTreeMap<String, f64>,
    /// Le colon a été prévenu que tout est là.
    #[serde(default)]
    pub annoncee: bool,
}

/// Ce que cette préparation a mis de côté de cet objet.
pub fn mis(etat: &EtatBase, batiment: IdBatiment, objet: &str) -> f64 {
    let p = etat.preparations.iter().find(|p| p.batiment == batiment);
    p.and_then(|p| p.mis.get(objet)).copied().unwrap_or(0.0)
}

/// Ce qu'il manque encore à cette préparation.
fn manque(d: &Donnees, etat: &EtatBase, p: &Preparation) -> Vec<Materiau> {
    let vise = etat.niveau(p.batiment) + 1;
    let materiaux = cout_amelioration(d, p.batiment, vise).map_or(Vec::new(), |c| c.materiaux);
    materiaux
        .into_iter()
        .map(|m| Materiau {
            quantite: m.quantite - p.mis.get(&m.objet).copied().unwrap_or(0.0),
            objet: m.objet,
        })
        .filter(|m| m.quantite > 1e-6)
        .collect()
}

/// Ce que toutes les préparations prendront encore à l'Entrepôt.
pub fn attendu(d: &Donnees, etat: &EtatBase) -> BTreeMap<String, f64> {
    let mut total = BTreeMap::new();
    for m in etat.preparations.iter().flat_map(|p| manque(d, etat, p)) {
        *total.entry(m.objet).or_default() += m.quantite;
    }
    total
}

/// Ce qu'on peut prendre de cet objet sans rien casser : tout, si la base sait le refaire ; sinon (une pièce pas encore au
/// carnet) seulement ce qu'aucun atelier n'attend. La dernière plaque peut être celle de la machine qui fera les suivantes.
fn libre(d: &Donnees, etat: &EtatBase, objet: &str) -> f64 {
    let stock = etat.stock(objet);
    let piece = d.faconneuse_lignes.piece(objet).is_some();
    if !piece || etat.plans_faconneuse.contains_key(objet) {
        return stock;
    }
    let promis = crate::chaine::attendu_des_ateliers(d, etat);
    (stock - promis.get(objet).copied().unwrap_or(0.0)).max(0.0)
}

/// Met de côté ce que l'Entrepôt a, dans l'ordre où le colon les a demandées ; prévient quand tout est là.
pub fn servir(d: &Donnees, etat: &mut EtatBase) {
    for i in 0..etat.preparations.len() {
        let encore = manque(d, etat, &etat.preparations[i]);
        let mut complet = true;
        for m in encore {
            let pris = libre(d, etat, &m.objet).min(m.quantite);
            complet &= pris >= m.quantite - 1e-6;
            if pris > 1e-9 {
                etat.ajouter(&m.objet, -pris);
                *etat.preparations[i].mis.entry(m.objet).or_default() += pris;
            }
        }
        if complet && !etat.preparations[i].annoncee {
            etat.preparations[i].annoncee = true;
            let batiment = etat.preparations[i].batiment;
            let quand = etat.calcule_le;
            crate::journal::noter(
                etat,
                quand,
                crate::journal::Evenement::PreparationFinie { batiment },
            );
        }
    }
}

/// Prépare le prochain niveau de ce bâtiment, et lance ce que les ateliers savent faire de ce qui manque.
pub fn preparer(
    d: &Donnees,
    etat: &mut EtatBase,
    batiment: IdBatiment,
    maintenant: i64,
) -> Result<(), Refus> {
    if !etat.connecte(batiment) || etat.tutoriel < crate::etat::TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    if etat.preparations.iter().any(|p| p.batiment == batiment) {
        return Err(Refus::DemandeInvalide);
    }
    let vise = etat.niveau(batiment) + 1;
    let cout = cout_amelioration(d, batiment, vise).ok_or(Refus::NiveauMax)?;
    if cout.materiaux.is_empty() {
        return Err(Refus::DemandeInvalide);
    }
    etat.preparations.push(Preparation {
        batiment,
        mis: BTreeMap::new(),
        annoncee: false,
    });
    servir(d, etat);
    // Une file pleine ou un plan manquant ne gêne que la fabrication : la mise de côté, elle, est prise.
    let mut essai = etat.clone();
    if crate::chaine::completer(d, &mut essai, maintenant).is_ok() {
        *etat = essai;
    }
    Ok(())
}

/// Rend à l'Entrepôt ce qui était de côté, et oublie la préparation.
pub fn rendre(etat: &mut EtatBase, batiment: IdBatiment) -> bool {
    let Some(i) = etat
        .preparations
        .iter()
        .position(|p| p.batiment == batiment)
    else {
        return false;
    };
    for (objet, q) in etat.preparations.remove(i).mis {
        etat.ajouter(&objet, q);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{jouer_avec, Action};
    use crate::ateliers::tests::{attendre, chaine};
    use crate::donnees::donnees;

    /// Les lingots de l'amélioration ne partent plus dans la commande de la Façonneuse, et le colon est prévenu.
    #[test]
    fn les_lingots_de_cote_restent_de_cote() {
        let d = donnees();
        let raff = IdBatiment::Raffinerie;
        for prepare in [false, true] {
            let mut etat = chaine(&[("ferrite", 2000.0)]);
            etat.tx = 100_000;
            etat.batiments.get_mut(&raff).unwrap().niveau = 3;
            let t = etat.calcule_le;
            let vise = cout_amelioration(d, raff, 4).unwrap();
            assert!(vise.materiaux.iter().any(|m| m.objet == "lingot_fer"));
            // Une grosse commande qui avale tous les lingots.
            let commande = Action::LancerChaine {
                batiment: IdBatiment::Faconneuse,
                recette: "barre:fer".into(),
                quantite: 400,
            };
            jouer_avec(d, &mut etat, &commande, t).unwrap();
            if prepare {
                jouer_avec(
                    d,
                    &mut etat,
                    &Action::PreparerAmelioration { batiment: raff },
                    t,
                )
                .unwrap();
                assert!(attendu(d, &etat).contains_key("lingot_fer"));
            }
            attendre(&mut etat, 1);
            let t = etat.calcule_le;
            let ameliorer = Action::Ameliorer { batiment: raff };
            let fait = jouer_avec(d, &mut etat, &ameliorer, t);
            assert_eq!(fait.is_ok(), prepare, "{fait:?}");
            assert!(etat.preparations.is_empty());
        }
    }

    /// La dernière plaque d'un colon qui ne sait pas encore en faire reste à la machine qui l'attend.
    #[test]
    fn une_piece_promise_qu_on_ne_sait_pas_refaire_ne_part_pas() {
        let d = donnees();
        let raff = IdBatiment::Raffinerie;
        let mut etat = chaine(&[("plaque", 1.0), ("lingot_fer", 20.0)]);
        etat.plans_faconneuse.remove("plaque");
        etat.batiments.get_mut(&raff).unwrap().niveau = 5;
        let t = etat.calcule_le;
        let matrice = Action::LancerAtelier {
            batiment: IdBatiment::Assembleuse,
            recette: "matrice_formeuse".into(),
            quantite: 1,
            ensuite: true,
        };
        jouer_avec(d, &mut etat, &matrice, t).unwrap();
        jouer_avec(
            d,
            &mut etat,
            &Action::PreparerAmelioration { batiment: raff },
            t,
        )
        .unwrap();
        assert_eq!(mis(&etat, raff, "plaque"), 0.0);
        assert!(mis(&etat, raff, "lingot_fer") > 0.0);
        assert!(!etat.preparations[0].annoncee);
    }

    /// Changer d'avis rend tout ; une préparation ne se double pas.
    #[test]
    fn renoncer_rend_les_materiaux() {
        let d = donnees();
        let raff = IdBatiment::Raffinerie;
        let mut etat = chaine(&[("lingot_fer", 50.0)]);
        etat.batiments.get_mut(&raff).unwrap().niveau = 3;
        let t = etat.calcule_le;
        let preparer = Action::PreparerAmelioration { batiment: raff };
        jouer_avec(d, &mut etat, &preparer, t).unwrap();
        assert!(etat.stock("lingot_fer") < 50.0);
        assert!(etat.preparations[0].annoncee);
        assert!(jouer_avec(d, &mut etat, &preparer, t).is_err());
        let renoncer = Action::AbandonnerPreparation { batiment: raff };
        jouer_avec(d, &mut etat, &renoncer, t).unwrap();
        assert_eq!(etat.stock("lingot_fer"), 50.0);
        assert!(etat.preparations.is_empty());
    }
}
