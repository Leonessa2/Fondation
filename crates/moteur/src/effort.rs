//! La semaine des épreuves de ligue (D1549, `epreuves_ligue.rs`), à la place de la guerre des drapeaux (BIBLE §13, D699) : du mardi
//! 0 h au lundi 23:59 (temps universel). La planète dont les colons ont le plus d'étoiles gagne la semaine ; chaque Trésor reçoit sa
//! somme (D1422). Le serveur tient les étoiles (elles lient plusieurs bases) ; le moteur dit les règles.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::Donnees;
use crate::etat::EtatBase;
use crate::saisons::{fin_saison, numero_semaine, SEMAINE_S};

const JOUR_S: i64 = 86_400;

/// Le numéro de la semaine de l'Effort de Guerre à l'instant `t` (elle s'ouvre le mardi).
pub fn semaine(t: i64) -> i64 {
    numero_semaine(t - JOUR_S)
}

/// La clôture de la semaine de `t` : le lundi soir, à minuit.
pub fn cloture(t: i64) -> i64 {
    fin_saison(t - JOUR_S) + JOUR_S
}

/// Les bonus de la planète gagnante (D800, `donnees/capitale.toml`).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesEffort {
    /// Leur durée, depuis la clôture.
    #[ts(type = "number")]
    pub bonus_s: i64,
    /// Extraction en plus à la Foreuse, en %.
    pub extraction_pct: f64,
    /// Rachat du minerai exotique en plus, en %.
    pub exotique_pct: f64,
    /// D1422 : ce que reçoit le Trésor public de chaque planète à la clôture, de la première à la dernière.
    #[ts(type = "Array<number>")]
    pub gains_tx: Vec<i64>,
}

/// La victoire de la planète du colon à l'Effort de Guerre (D800) : la semaine gagnée, et quand ses
/// bonus commencent et finissent. Le serveur l'écrit dans la base avant chaque action.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Victoire {
    #[ts(type = "number")]
    pub semaine: i64,
    #[ts(type = "number")]
    pub debut: i64,
    #[ts(type = "number")]
    pub fin: i64,
}

/// La victoire de la semaine close juste avant `t`, tant que ses bonus durent.
pub fn victoire_a(d: &Donnees, t: i64) -> Option<Victoire> {
    let debut = cloture(t) - SEMAINE_S;
    let fin = debut + d.capitale.effort.bonus_s;
    (t < fin).then_some(Victoire {
        semaine: semaine(t) - 1,
        debut,
        fin,
    })
}

/// Vrai si les bonus de la victoire s'appliquent à l'instant `t`.
pub fn bonus_actif(etat: &EtatBase, t: i64) -> bool {
    etat.victoire.is_some_and(|v| v.debut <= t && t < v.fin)
}

/// Le facteur d'extraction de la Foreuse, au début du pas de calcul (D800).
pub fn facteur_extraction(d: &Donnees, etat: &EtatBase) -> f64 {
    if bonus_actif(etat, etat.calcule_le) {
        1.0 + d.capitale.effort.extraction_pct / 100.0
    } else {
        1.0
    }
}

/// Le facteur de rachat d'un objet (D800) : le minerai exotique se vend plus cher pendant la victoire.
pub fn facteur_rachat(d: &Donnees, etat: &EtatBase, objet: &str, t: i64) -> f64 {
    let exotique = d.metropole.planetes.iter().any(|p| p.exotique == objet);
    if exotique && bonus_actif(etat, t) {
        1.0 + d.capitale.effort.exotique_pct / 100.0
    } else {
        1.0
    }
}

/// Les instants où la victoire commence et finit, pour que le calcul s'y arrête.
pub fn bornes(etat: &EtatBase) -> Vec<i64> {
    etat.victoire.map_or(Vec::new(), |v| vec![v.debut, v.fin])
}

/// La gagnante d'une semaine : la planète qui a le plus d'étoiles, seule en tête ; à égalité, personne.
pub fn gagnante(scores: &[(String, u32)]) -> Option<String> {
    let max = scores.iter().map(|s| s.1).max()?;
    let en_tete: Vec<&(String, u32)> = scores.iter().filter(|s| s.1 == max).collect();
    (max > 0 && en_tete.len() == 1).then(|| en_tete[0].0.clone())
}

/// D1422 : ce que chaque planète reçoit de l'Imperium à la clôture, selon son rang. À égalité, les planètes se partagent
/// les sommes de leurs rangs ; si personne n'a d'étoile, la semaine n'a pas été jouée : rien.
pub fn gains(d: &Donnees, scores: &[(String, u32)]) -> Vec<(String, i64)> {
    if scores.iter().all(|s| s.1 == 0) {
        return Vec::new();
    }
    let sommes = &d.capitale.effort.gains_tx;
    scores
        .iter()
        .map(|(planete, n)| {
            let devant = scores.iter().filter(|s| s.1 > *n).count();
            let egales = scores.iter().filter(|s| s.1 == *n).count();
            let total: i64 = sommes.iter().skip(devant).take(egales).sum();
            (planete.clone(), total / egales as i64)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_planete_recoit_selon_son_rang() {
        let d = crate::donnees::donnees();
        let s = |a, b, c| {
            let l = [("teide", a), ("aliare", b), ("celean", c)];
            gains(d, &l.map(|(p, n)| (p.to_string(), n)))
                .into_iter()
                .map(|g| g.1)
                .collect::<Vec<_>>()
        };
        assert_eq!(s(2, 5, 0), [6_000, 10_000, 4_000]);
        assert_eq!(s(3, 3, 1), [8_000, 8_000, 4_000]);
        assert_eq!(s(1, 0, 0), [10_000, 5_000, 5_000]);
        assert_eq!(s(0, 0, 0), Vec::<i64>::new());
    }

    #[test]
    fn la_semaine_va_du_mardi_au_lundi() {
        // Lundi 23 novembre 2026, 0 h : encore la semaine d'avant.
        let lundi = 1_795_392_000;
        let mardi = lundi + JOUR_S;
        assert_eq!(semaine(lundi), semaine(mardi) - 1);
        assert_eq!(semaine(mardi), semaine(lundi + 7 * JOUR_S));
        assert_eq!(cloture(mardi), mardi + 7 * JOUR_S);
        assert_eq!(cloture(lundi + 7 * JOUR_S), mardi + 7 * JOUR_S);
    }

    /// D800 : la planète gagnante extrait plus et vend son exotique plus cher, jusqu'au jeudi soir. D859 : les
    /// bonus sont à 0 dans les données (retirés, idée gardée) ; le test les remet à 10 % et 8 %.
    #[test]
    fn la_victoire_donne_ses_bonus_jusqu_au_jeudi() {
        let mut donnees = crate::donnees::donnees().clone();
        donnees.capitale.effort.extraction_pct = 10.0;
        donnees.capitale.effort.exotique_pct = 8.0;
        let d = &donnees;
        let mardi = 1_795_392_000 + 8 * JOUR_S;
        let v = victoire_a(d, mardi + 3600).unwrap();
        assert_eq!(v.debut, mardi);
        assert_eq!(v.fin, mardi + 3 * JOUR_S);
        assert_eq!(v.semaine, semaine(mardi) - 1);
        assert_eq!(victoire_a(d, mardi + 3 * JOUR_S), None);
        let mut etat = EtatBase::neuve(mardi + 3600);
        assert_eq!(facteur_extraction(d, &etat), 1.0);
        etat.victoire = Some(v);
        assert!((facteur_extraction(d, &etat) - 1.1).abs() < 1e-9);
        assert!((facteur_rachat(d, &etat, "teidite", mardi + 3600) - 1.08).abs() < 1e-9);
        assert_eq!(facteur_rachat(d, &etat, "ferrite", mardi + 3600), 1.0);
        assert_eq!(facteur_rachat(d, &etat, "teidite", v.fin), 1.0);
    }

    /// D859 : avec les données du jeu, la victoire ne donne plus de bonus.
    #[test]
    fn la_victoire_ne_donne_plus_de_bonus() {
        let d = crate::donnees::donnees();
        let mardi = 1_795_392_000 + 8 * JOUR_S;
        let mut etat = EtatBase::neuve(mardi + 3600);
        etat.victoire = victoire_a(d, mardi + 3600);
        assert_eq!(facteur_extraction(d, &etat), 1.0);
        assert_eq!(facteur_rachat(d, &etat, "teidite", mardi + 3600), 1.0);
    }

    #[test]
    fn la_planete_seule_en_tete_gagne() {
        let s = |t, a, c| {
            vec![
                ("teide".into(), t),
                ("aliare".into(), a),
                ("celean".into(), c),
            ]
        };
        assert_eq!(gagnante(&s(14, 11, 3)), Some("teide".into()));
        assert_eq!(gagnante(&s(4, 4, 1)), None);
        assert_eq!(gagnante(&s(0, 0, 0)), None);
    }
}
