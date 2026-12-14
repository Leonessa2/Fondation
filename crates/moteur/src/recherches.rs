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
/// Les profondeurs d'une source : celles du sous-sol, ou celles d'un gisement.
pub fn niveaux<'a>(d: &'a Donnees, source: &str) -> &'a [Profondeur] {
    let p = &d.production.foreuse.profondeur;
    if source == SOUS_SOL {
        &p.sous_sol
    } else {
        &p.gisement
    }
}

/// D993 (Jonathan : « dans ma ligne je dois choisir ce que je veux excaver, puis à quelle profondeur, selon ce que
/// j'ai débloqué ») : la profondeur où creuse une ligne : celle choisie si elle est ouverte, sinon la moins profonde.
pub fn profondeur_ligne<'a>(
    d: &'a Donnees,
    etat: &EtatBase,
    ligne: usize,
) -> Option<&'a Profondeur> {
    let source = etat
        .foreuse
        .sources
        .get(ligne)
        .map_or(SOUS_SOL, String::as_str);
    let niveaux = niveaux(d, source);
    let voulue = etat.foreuse.profondeurs.get(ligne).copied();
    niveaux
        .iter()
        .find(|n| Some(n.m) == voulue && faite(etat, n.recherche.as_deref()))
        .or_else(|| niveaux.iter().min_by_key(|n| n.m))
}

/// La profondeur d'une ligne, en m (0 sans profondeur décrite).
pub fn m_ligne(d: &Donnees, etat: &EtatBase, ligne: usize) -> u32 {
    profondeur_ligne(d, etat, ligne).map_or(0, |n| n.m)
}

/// Le plafond d'une profondeur, en kg par heure, partagé par toutes les lignes qui y creusent la même source.
pub fn plafond_kg_h(d: &Donnees, n: &Profondeur) -> f64 {
    n.plafond_m3h * d.production.foreuse.profondeur.kg_par_m3
}

/// Les roches que donne le sous-sol à cette profondeur, et leur part (vide : le mélange d'avant, `roches.toml`).
pub fn melange_sous_sol(n: &Profondeur) -> Vec<(String, f64)> {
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
        let plafond = plafond_kg_h(d, &niveaux(d, SOUS_SOL)[0]);
        let foreuse = &bilan.machines[&IdBatiment::Foreuse];
        assert!(foreuse.debit_h <= plafond + 1e-9, "{}", foreuse.debit_h);
        assert_eq!(foreuse.frein, Some(Frein::Plafond));
        let brute = cle_dans(IdBatiment::Foreuse, "roche_brute");
        assert!(bilan.debits.get(&brute).copied().unwrap_or(0.0) > 0.0);
        let hematite = cle_dans(IdBatiment::Foreuse, "hematite");
        assert!(!bilan.debits.contains_key(&hematite));
        // D993 : −100 m se choisit ligne par ligne, et seulement après la recherche.
        let creuser = Action::ChoisirSource {
            ligne: 0,
            source: SOUS_SOL.into(),
            profondeur: Some(100),
        };
        assert_eq!(
            jouer_avec(d, &mut etat, &creuser, T),
            Err(Refus::RechercheRequise)
        );
        etat.recherches.insert("sous_sol_100m".into());
        // La recherche seule ne change rien : la ligne reste à −50 m.
        let bilan = calculer_avec(d, &etat);
        assert!(bilan.machines[&IdBatiment::Foreuse].debit_h <= plafond + 1e-9);
        jouer_avec(d, &mut etat, &creuser, T).unwrap();
        assert_eq!(m_ligne(d, &etat, 0), 100);
        // À −100 m, son plafond à elle (le double) et d'autres roches.
        let bilan = calculer_avec(d, &etat);
        assert!(bilan.machines[&IdBatiment::Foreuse].debit_h > plafond + 1.0);
        assert!(bilan.debits.contains_key(&hematite));
        // D993 : un seul délai (5 min) pour la source et la profondeur.
        let remonter = Action::ChoisirSource {
            ligne: 0,
            source: SOUS_SOL.into(),
            profondeur: Some(50),
        };
        assert_eq!(
            jouer_avec(d, &mut etat, &remonter, T + 10),
            Err(Refus::SourceTropTot)
        );
        assert_eq!(m_ligne(d, &etat, 0), 100);
        let delai = d.production.foreuse.delai_source_s;
        jouer_avec(d, &mut etat, &remonter, T + delai).unwrap();
        assert_eq!(m_ligne(d, &etat, 0), 50);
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
