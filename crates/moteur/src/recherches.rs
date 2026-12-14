//! Les recherches et la profondeur (D988 ; Jonathan, 14/12, R12 : « le Sous-sol peut être exploité à différentes
//! profondeurs ; le Sous-sol à −50 m permet d'en extraire jusqu'à 50 m³/h ; on peut faire des recherches pour descendre
//! plus bas (−100 m, qui offrira une ou deux autres roches brutes) ; les gisements aussi : surface 50 m³/h, −50 m
//! 100 m³/h » ; réponse : le système par profondeur est pour la pompe et la foreuse).
//!
//! Une recherche se paie et dure un moment ; une seule à la fois. Elle ouvre une nappe plus profonde aux pompes de la
//! Centrale (D916), ou une profondeur de plus au sous-sol ou aux gisements de l'Excavation. L'Excavation travaille
//! toujours à la plus grande profondeur ouverte : chaque source a un plafond (m³/h), au-delà duquel les ROBX de plus
//! ne servent à rien.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::{Donnees, SOUS_SOL};
use crate::etat::{EtatBase, TUTO_LIBRE};

/// Une recherche.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheRecherche {
    pub id: String,
    #[ts(type = "number")]
    pub prix_tx: i64,
    /// Sa durée, en secondes réelles.
    #[ts(type = "number")]
    pub duree_s: i64,
    /// Celle qu'il faut avoir finie avant.
    #[serde(default)]
    #[ts(optional)]
    pub avant: Option<String>,
}

/// Une profondeur d'une source de l'Excavation.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct Profondeur {
    /// En mètres sous la surface.
    pub m: u32,
    /// Le plus qu'on en tire, en m³ par heure.
    pub plafond_m3h: f64,
    /// La recherche qui l'ouvre (aucune : ouverte d'emblée).
    #[serde(default)]
    #[ts(optional)]
    pub recherche: Option<String>,
    /// Le sous-sol seulement : les roches qu'il donne à cette profondeur, et leur part.
    #[serde(default)]
    pub roches: BTreeMap<String, f64>,
}

/// Les profondeurs de l'Excavation. PROVISOIRE (Q-K186).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesProfondeur {
    /// Un ROBX Gen I tire 10 m³/h (Jonathan) pour ses 25 kg/h : tant de kg de roche par m³.
    pub kg_par_m3: f64,
    pub sous_sol: Vec<Profondeur>,
    pub gisement: Vec<Profondeur>,
}

/// La recherche en cours.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RechercheEnCours {
    pub id: String,
    #[ts(type = "number")]
    pub fin: i64,
}

fn fiche<'a>(d: &'a Donnees, id: &str) -> Option<&'a FicheRecherche> {
    d.production.recherche.iter().find(|r| r.id == id)
}

/// La recherche est finie (ou il n'en faut pas).
pub fn faite(etat: &EtatBase, recherche: Option<&str>) -> bool {
    recherche.is_none_or(|r| etat.recherches.contains(r))
}

/// Lancer une recherche.
pub fn lancer(d: &Donnees, etat: &mut EtatBase, id: &str, instant: i64) -> Result<(), Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    let f = fiche(d, id).ok_or(Refus::DemandeInvalide)?;
    if etat.recherches.contains(id) {
        return Err(Refus::DejaInstalle);
    }
    if etat.recherche.is_some() {
        return Err(Refus::RechercheEnCours);
    }
    if !faite(etat, f.avant.as_deref()) {
        return Err(Refus::RechercheRequise);
    }
    if etat.tx < f.prix_tx {
        return Err(Refus::TxInsuffisants);
    }
    etat.tx -= f.prix_tx;
    etat.recherche = Some(RechercheEnCours {
        id: id.to_string(),
        fin: instant + f.duree_s,
    });
    Ok(())
}

/// La fin de la recherche en cours (le temps s'y arrête : une profondeur s'ouvre).
pub fn prochaine_fin(etat: &EtatBase) -> Option<i64> {
    etat.recherche.as_ref().map(|r| r.fin)
}

/// La recherche finie à cet instant.
pub fn finir(etat: &mut EtatBase, instant: i64) {
    let Some(r) = etat.recherche.take_if(|r| r.fin <= instant) else {
        return;
    };
    etat.recherches.insert(r.id.clone());
    crate::journal::noter(
        etat,
        r.fin,
        crate::journal::Evenement::RechercheFinie { recherche: r.id },
    );
}

/// La profondeur où travaille une source : la plus grande ouverte.
pub fn profondeur<'a>(d: &'a Donnees, etat: &EtatBase, source: &str) -> Option<&'a Profondeur> {
    let p = &d.production.foreuse.profondeur;
    let niveaux = if source == SOUS_SOL {
        &p.sous_sol
    } else {
        &p.gisement
    };
    niveaux
        .iter()
        .filter(|n| faite(etat, n.recherche.as_deref()))
        .max_by_key(|n| n.m)
}

/// Le plafond d'une source, en kg par heure (aucun : pas de profondeur décrite).
pub fn plafond_kg_h(d: &Donnees, etat: &EtatBase, source: &str) -> Option<f64> {
    profondeur(d, etat, source).map(|n| n.plafond_m3h * d.production.foreuse.profondeur.kg_par_m3)
}

/// Les roches que donne le sous-sol, et leur part (vide : le mélange d'avant, `roches.toml`).
pub fn melange_sous_sol(d: &Donnees, etat: &EtatBase) -> Vec<(String, f64)> {
    let Some(n) = profondeur(d, etat, SOUS_SOL) else {
        return Vec::new();
    };
    let total: f64 = n.roches.values().sum();
    if total <= 0.0 {
        return Vec::new();
    }
    n.roches
        .iter()
        .map(|(r, q)| (r.clone(), q / total))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{jouer_avec, Action};
    use crate::bilan::{calculer_avec, Frein};
    use crate::donnees::donnees;
    use crate::etat::cle_dans;
    use crate::types::IdBatiment;

    const T: i64 = 1_797_206_400;

    fn colon() -> EtatBase {
        let mut etat = EtatBase::neuve(T);
        etat.tutoriel = TUTO_LIBRE;
        etat.tx = 100_000;
        etat
    }

    #[test]
    fn le_sous_sol_a_50_m_donne_la_roche_brute_jusqu_a_son_plafond() {
        let d = donnees();
        let mut etat = colon();
        // Six ROBX Gen I (150 kg/h) et la baie qui leur donne du CPU : plus que les 50 m³/h du sous-sol à −50 m.
        etat.foreuse.robots = vec![1; 6];
        etat.commandement.baies.push(1);
        let bilan = calculer_avec(d, &etat);
        let plafond = plafond_kg_h(d, &etat, SOUS_SOL).unwrap();
        let foreuse = &bilan.machines[&IdBatiment::Foreuse];
        assert!(foreuse.debit_h <= plafond + 1e-9, "{}", foreuse.debit_h);
        assert_eq!(foreuse.frein, Some(Frein::Plafond));
        let brute = cle_dans(IdBatiment::Foreuse, "roche_brute");
        assert!(bilan.debits.get(&brute).copied().unwrap_or(0.0) > 0.0);
        assert!(!bilan
            .debits
            .contains_key(&cle_dans(IdBatiment::Foreuse, "hematite")));
        // À −100 m, le plafond double et d'autres roches viennent.
        etat.recherches.insert("sous_sol_100m".into());
        let bilan = calculer_avec(d, &etat);
        assert!(bilan.machines[&IdBatiment::Foreuse].debit_h > plafond + 1.0);
        assert!(bilan
            .debits
            .contains_key(&cle_dans(IdBatiment::Foreuse, "hematite")));
    }

    #[test]
    fn une_recherche_se_paie_dure_et_ouvre_la_nappe() {
        let d = donnees();
        let mut etat = colon();
        let choisir = Action::ChoisirNappe { ligne: 0, nappe: 1 };
        assert_eq!(
            jouer_avec(d, &mut etat, &choisir, T),
            Err(Refus::RechercheRequise)
        );
        // La seconde nappe profonde attend la première.
        let profonde = Action::Rechercher {
            recherche: "nappe_a_500m".into(),
        };
        assert_eq!(
            jouer_avec(d, &mut etat, &profonde, T),
            Err(Refus::RechercheRequise)
        );
        let recherche = Action::Rechercher {
            recherche: "nappe_a_50m".into(),
        };
        jouer_avec(d, &mut etat, &recherche, T).unwrap();
        let f = fiche(d, "nappe_a_50m").unwrap();
        assert_eq!(etat.tx, 100_000 - f.prix_tx);
        // Une à la fois.
        let autre = Action::Rechercher {
            recherche: "gisement_50m".into(),
        };
        assert_eq!(
            jouer_avec(d, &mut etat, &autre, T + 1),
            Err(Refus::RechercheEnCours)
        );
        crate::temps::avancer_avec(d, &mut etat, T + f.duree_s + 10);
        assert!(etat.recherches.contains("nappe_a_50m"));
        assert!(etat.recherche.is_none());
        jouer_avec(d, &mut etat, &choisir, T + f.duree_s + 20).unwrap();
        assert_eq!(etat.centrale.lignes[0].nappe, 1);
    }
}
