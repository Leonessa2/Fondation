//! Les choix du joueur pendant la prise en main (D1365) : le premier dès que le courant revient (D2005), le dernier face à
//! la horde. Les options et leurs effets sont dans `donnees/depart.toml`. Un choix qu'on ne fait pas ne bloque rien : la partie suit son cours
//! sans son effet.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::{places_commandement_libres, Refus};
use crate::donnees::Donnees;
use crate::etat::EtatBase;
use crate::types::IdBatiment;

/// Ce qu'une réponse apporte, ou coûte.
#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct OptionChoix {
    pub id: String,
    #[serde(default)]
    #[ts(type = "number")]
    pub tx: i64,
    #[serde(default)]
    pub objets: BTreeMap<String, f64>,
    /// Versé à la livraison de la première mission, et non tout de suite.
    #[serde(default)]
    pub a_la_livraison: bool,
    /// D2005 : posés aussitôt (les androïdes à leur poste, le générateur dans le Dôme) : le joueur voit l'effet tout de suite.
    #[serde(default)]
    pub pose: bool,
    /// Le bâtiment que le joueur remet à neuf en premier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub retape: Option<IdBatiment>,
    /// Les dégâts que prennent les véhicules de la première flotte.
    #[serde(default)]
    pub degats_pct: f64,
}

/// Une question posée au joueur, aux étapes données de la prise en main.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct Choix {
    pub id: String,
    pub etapes: Vec<u8>,
    pub option: Vec<OptionChoix>,
}

/// Le choix que l'étape en cours pose encore au joueur.
pub fn ouvert<'a>(d: &'a Donnees, etat: &EtatBase) -> Option<&'a Choix> {
    d.depart
        .choix
        .iter()
        .find(|c| c.etapes.contains(&etat.tutoriel) && !etat.choix.contains_key(&c.id))
}

/// Les options déjà retenues par le joueur.
fn retenues<'a>(d: &'a Donnees, etat: &EtatBase) -> Vec<&'a OptionChoix> {
    d.depart
        .choix
        .iter()
        .filter_map(|c| {
            let retenue = etat.choix.get(&c.id)?;
            c.option.iter().find(|o| o.id == *retenue)
        })
        .collect()
}

/// Le bâtiment à remettre à neuf en premier : celui du joueur, sinon l'Excavation.
pub fn a_retaper(d: &Donnees, etat: &EtatBase) -> IdBatiment {
    retenues(d, etat)
        .iter()
        .find_map(|o| o.retape)
        .unwrap_or(IdBatiment::Foreuse)
}

fn verser(d: &Donnees, etat: &mut EtatBase, option: &OptionChoix) {
    etat.tx += option.tx;
    for (objet, quantite) in &option.objets {
        etat.ajouter(objet, *quantite);
        while option.pose && etat.stock(objet) >= 1.0 && poser(d, etat, objet) {
            etat.ajouter(objet, -1.0);
        }
    }
}

/// D2005 : pose un androïde au Commandement ou un générateur dans le Dôme ; faux s'il n'a pas de place.
fn poser(d: &Donnees, etat: &mut EtatBase, objet: &str) -> bool {
    if crate::dome::generateur(d, objet).is_some() {
        let place = etat.dome.len() < crate::dome::places(d, etat);
        if place {
            etat.dome.push(objet.to_string());
        }
        return place;
    }
    let generation = objet.strip_prefix("androide_").and_then(|g| g.parse().ok());
    match generation {
        Some(g) if places_commandement_libres(d, etat) > 0 => {
            etat.commandement.personnel.push(g);
            true
        }
        _ => false,
    }
}

/// Le joueur répond : son choix est noté, et son effet joué (sauf ce qui attend la livraison).
pub fn choisir(d: &Donnees, etat: &mut EtatBase, choix: &str, option: &str) -> Result<(), Refus> {
    let pose = ouvert(d, etat)
        .filter(|c| c.id == choix)
        .ok_or(Refus::DemandeInvalide)?;
    let retenue = pose
        .option
        .iter()
        .find(|o| o.id == option)
        .ok_or(Refus::DemandeInvalide)?;
    etat.choix.insert(pose.id.clone(), retenue.id.clone());
    if !retenue.a_la_livraison {
        verser(d, etat, retenue);
    }
    if retenue.degats_pct > 0.0 {
        for v in etat
            .flottes
            .iter_mut()
            .take(1)
            .flat_map(|f| &mut f.vaisseaux)
        {
            v.degats_pct = (v.degats_pct + retenue.degats_pct).min(90.0);
        }
    }
    Ok(())
}

/// La première mission est livrée : ce que les choix promettaient est versé.
pub fn livrer(d: &Donnees, etat: &mut EtatBase) {
    let promis: Vec<OptionChoix> = retenues(d, etat)
        .into_iter()
        .filter(|o| o.a_la_livraison)
        .cloned()
        .collect();
    for option in &promis {
        verser(d, etat, option);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{jouer_avec, prise_en_main_choisie, Action};
    use crate::donnees::donnees_de;

    const T0: i64 = 1_797_206_400;

    /// Chaque option de chaque choix, sur les trois planètes ouvertes : la prise en main va au bout, avec son effet.
    #[test]
    fn chaque_choix_mene_au_jeu_libre() {
        for planete in ["teide", "aliare", "celean"] {
            let d = donnees_de(planete);
            let max = d.depart.choix.iter().map(|c| c.option.len()).max().unwrap();
            for rang in 0..max {
                let (etat, _) = prise_en_main_choisie(planete, T0, rang).unwrap();
                assert_eq!(etat.choix.len(), d.depart.choix.len(), "{planete} {rang}");
                let retape = a_retaper(d, &etat);
                assert!(etat.niveau(retape) >= 1, "{planete} {rang} {retape:?}");
                let fox = etat.flottes[0].vaisseaux[0].degats_pct;
                assert_eq!(fox > 0.0, etat.choix["horde"] == "ras");
            }
        }
    }

    /// Aucune récompense ne dort : chacune se pose dès la sortie de la prise en main.
    #[test]
    fn chaque_recompense_sert_tout_de_suite() {
        let d = donnees_de("teide");
        let sortie = |rang| prise_en_main_choisie("teide", T0, rang).unwrap();
        // Rang 0 : le poste des opérateurs, l'Excavation, la prime. Rang 1 : l'armurerie, le Quai, le robot.
        let (etat, _) = sortie(0);
        // D2005 : les androïdes sont à leur poste, rien ne dort à l'Entrepôt.
        assert_eq!(etat.commandement.personnel, vec![1, 1]);
        assert_eq!(etat.stock("androide_1"), 0.0);
        // D1557 : retapée, l'Excavation fait creuser son robot plus vite.
        let foreuse = &d.production.foreuse;
        assert!(
            foreuse.facteur_niveau(&d.production.niveaux, 1)
                > foreuse.facteur_niveau(&d.production.niveaux, 0)
        );
        let (etat, _) = sortie(1);
        assert_eq!(etat.quais(d), 2);
        assert!(etat.stock("robx_1") >= 1.0);
        assert_eq!(etat.dome, vec!["gen_bouclier_1"; 2]);
        assert_eq!(etat.stock("gen_bouclier_1"), 0.0);
    }

    /// Un choix ne se fait qu'à son étape, une seule fois ; ce qui est promis tombe à la livraison.
    #[test]
    fn un_choix_ne_se_fait_qu_une_fois() {
        let d = donnees_de("teide");
        let mut etat = EtatBase::arrivee_avec(d, T0);
        let choisir = |choix: &str, option: &str| Action::Choisir {
            choix: choix.into(),
            option: option.into(),
        };
        assert!(jouer_avec(d, &mut etat, &choisir("piste", "reserve"), T0).is_err());
        etat.tutoriel = crate::etat::TUTO_OUVRIR_METROPOLE;
        assert!(jouer_avec(d, &mut etat, &choisir("piste", "autre"), T0).is_err());
        jouer_avec(d, &mut etat, &choisir("piste", "reserve"), T0).unwrap();
        assert!(etat.stock("plaque") >= 4.0);
        assert!(jouer_avec(d, &mut etat, &choisir("piste", "calcul"), T0).is_err());

        etat.tutoriel = 22;
        let avant = etat.tx;
        jouer_avec(d, &mut etat, &choisir("paiement", "prime"), T0).unwrap();
        assert_eq!(etat.tx, avant);
        livrer(d, &mut etat);
        assert_eq!(etat.tx, avant + 300);
    }
}
