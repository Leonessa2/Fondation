//! Le Parlement de chaque planète (BIBLE §12.3, D23, D290, D649), première version. Une session par
//! semaine, du lundi au dimanche (temps universel, comme les saisons) : J1–J3 débat, J4–J6 vote
//! (modifiable jusqu'à la clôture), J7 promulgation. Les lois en jeu sont celles de
//! `donnees/parlement.toml` ; une loi change si le quorum est atteint, sinon la règle reste. Le serveur
//! garde les votes, promulgue, tient le Trésor public, et écrit les lois en vigueur dans chaque base
//! avant ses actions. Les taxes votées payées par le joueur attendent dans `taxes_tresor` que le serveur
//! les verse au Trésor de leur planète.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::Donnees;
use crate::etat::EtatBase;
use crate::saisons::{fin_saison, numero_semaine, SEMAINE_S};

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FichierParlement {
    pub quorum_pct: u32,
    #[serde(rename = "loi")]
    pub lois: Vec<FicheLoi>,
    /// L'Ambassade et les aides publiques qu'elle règle (D650).
    pub ambassade: crate::ambassade::ReglesAmbassade,
    #[serde(rename = "aide")]
    pub aides: Vec<crate::ambassade::FicheAide>,
}

/// Une loi votée : ses options (des valeurs), et celle qui vaut tant que rien n'a été voté.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheLoi {
    pub id: String,
    pub options: Vec<u32>,
    pub defaut: usize,
}

/// Les lois en vigueur sur une planète.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Lois {
    pub taxe_exotique_pct: u32,
    pub traders_ouverts: bool,
    pub taxe_traders_pct: u32,
}

impl Default for Lois {
    fn default() -> Self {
        Lois {
            taxe_exotique_pct: 0,
            traders_ouverts: true,
            taxe_traders_pct: 0,
        }
    }
}

/// Les lois qui découlent des options en vigueur (`choix` : loi → rang de l'option ; une loi absente
/// garde son option par défaut).
pub fn lois(d: &Donnees, choix: &BTreeMap<String, usize>) -> Lois {
    let valeur = |id: &str| {
        d.parlement
            .lois
            .iter()
            .find(|l| l.id == id)
            .and_then(|l| l.options.get(choix.get(id).copied().unwrap_or(l.defaut)))
            .copied()
    };
    let mut lois = Lois::default();
    if let Some(v) = valeur("taxe_exotique") {
        lois.taxe_exotique_pct = v;
    }
    if let Some(v) = valeur("traders_etrangers") {
        lois.traders_ouverts = v != 0;
    }
    if let Some(v) = valeur("taxe_traders") {
        lois.taxe_traders_pct = v;
    }
    lois
}

/// Les lois d'une planète, telles que le serveur les a écrites dans la base.
pub fn lois_de(etat: &EtatBase, planete: &str) -> Lois {
    etat.lois.get(planete).copied().unwrap_or_default()
}

/// Une taxe votée, payée : elle attend d'être versée au Trésor public de sa planète.
pub fn verser(etat: &mut EtatBase, planete: &str, tx: i64) {
    if tx > 0 {
        *etat.taxes_tresor.entry(planete.to_string()).or_insert(0) += tx;
    }
}

/// Le numéro de la session à l'instant `t` (une par semaine).
pub fn session(t: i64) -> i64 {
    numero_semaine(t)
}

/// Le début de la session (lundi 0 h).
pub fn debut_session(t: i64) -> i64 {
    fin_saison(t) - SEMAINE_S
}

/// Le jour de la session, de 0 (J1) à 6 (J7).
pub fn jour(t: i64) -> u32 {
    ((t - debut_session(t)) / 86_400).clamp(0, 6) as u32
}

/// Vrai pendant les jours de vote (J4 à J6).
pub fn vote_ouvert(t: i64) -> bool {
    (3..=5).contains(&jour(t))
}

/// La clôture du vote de la session de `t` (fin de J6).
pub fn cloture(t: i64) -> i64 {
    debut_session(t) + 6 * 86_400
}

/// Les voix qu'il faut pour qu'une loi change : `quorum_pct` des colons actifs, au moins une.
pub fn quorum(d: &Donnees, actifs: u32) -> u32 {
    (actifs * d.parlement.quorum_pct).div_ceil(100).max(1)
}

/// L'option adoptée : la plus votée si le quorum est atteint ; sinon, ou à égalité en tête, celle en
/// vigueur reste.
pub fn adoptee(d: &Donnees, voix: &[u32], en_vigueur: usize, actifs: u32) -> usize {
    let total: u32 = voix.iter().sum();
    if total < quorum(d, actifs) {
        return en_vigueur;
    }
    let max = voix.iter().copied().max().unwrap_or(0);
    let en_tete: Vec<usize> = (0..voix.len()).filter(|&i| voix[i] == max).collect();
    if en_tete.len() == 1 {
        en_tete[0]
    } else {
        en_vigueur
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    #[test]
    fn une_loi_change_seulement_avec_le_quorum() {
        let d = donnees();
        // 10 colons actifs, quorum 30 % : 3 voix.
        assert_eq!(quorum(d, 10), 3);
        assert_eq!(adoptee(d, &[0, 2, 0], 0, 10), 0);
        assert_eq!(adoptee(d, &[1, 2, 0], 0, 10), 1);
        // À égalité en tête, la règle reste.
        assert_eq!(adoptee(d, &[2, 2, 0], 2, 10), 2);
        let choix = BTreeMap::from([
            ("taxe_exotique".to_string(), 2),
            ("traders_etrangers".to_string(), 1),
        ]);
        let l = lois(d, &choix);
        assert_eq!(l.taxe_exotique_pct, 10);
        assert!(!l.traders_ouverts);
        assert_eq!(lois(d, &BTreeMap::new()), Lois::default());
    }

    #[test]
    fn la_session_suit_la_semaine() {
        let lundi = debut_session(1_796_000_000);
        assert_eq!(jour(lundi), 0);
        assert!(!vote_ouvert(lundi + 2 * 86_400));
        assert!(vote_ouvert(lundi + 3 * 86_400));
        assert!(vote_ouvert(lundi + 6 * 86_400 - 1));
        assert!(!vote_ouvert(lundi + 6 * 86_400));
        assert_eq!(session(lundi + 7 * 86_400), session(lundi) + 1);
    }

    /// D290 : vendre de l'exotique étranger rapporte moins, la taxe attend le Trésor.
    #[test]
    fn la_taxe_sur_l_exotique_etranger_va_au_tresor() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        etat.commandes.clear();
        etat.ajouter("aliarium", 100.0);
        let choix = BTreeMap::from([("taxe_exotique".to_string(), 4)]);
        etat.lois.insert("teide".to_string(), lois(d, &choix));
        let vendre = crate::actions::Action::Vendre {
            objet: "aliarium".into(),
            compagnie: "sellr".into(),
            quantite: 100.0,
        };
        let t = etat.calcule_le;
        crate::actions::jouer_avec(d, &mut etat, &vendre, t).unwrap();
        assert!(etat.taxes_tresor.get("teide").copied().unwrap_or(0) > 0);
    }
}
