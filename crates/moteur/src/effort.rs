//! L'Effort de Guerre (BIBLE §13, D699), première version : la course aux drapeaux entre les planètes du
//! système. La semaine va du mardi 0 h au lundi 23:59 (temps universel). Chaque colon Major reçoit son
//! drapeau ; un raid réussi en prend un à la colonie raidée — d'abord le sien, s'il y est, sinon celui de
//! la colonie (de sa planète) — au plus un par planète d'origine. Le drapeau pris voyage dans la soute de
//! la flotte jusqu'à sa base ; si elle tombe à 0 % en chemin, il rentre chez son colon. À la clôture,
//! la planète dont les colons détiennent le plus de drapeaux gagne ; un drapeau d'un autre colon gardé
//! jusqu'au bout rapporte un Flag Point. Le serveur tient les drapeaux (ils lient plusieurs bases) ; le
//! moteur dit les règles.

use crate::donnees::Donnees;
use crate::etat::EtatBase;
use crate::saisons::{fin_saison, numero_semaine};

const JOUR_S: i64 = 86_400;

/// Le numéro de la semaine de l'Effort de Guerre à l'instant `t` (elle s'ouvre le mardi).
pub fn semaine(t: i64) -> i64 {
    numero_semaine(t - JOUR_S)
}

/// La clôture de la semaine de `t` : le lundi soir, à minuit.
pub fn cloture(t: i64) -> i64 {
    fin_saison(t - JOUR_S) + JOUR_S
}

/// Un drapeau, pour la règle de prise : le colon à qui il appartient et sa planète d'origine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drapeau {
    pub colon: String,
    pub origine: String,
}

/// Le drapeau qu'un raid réussi prend parmi `chez_cible` (ceux que la colonie détient, à sa base) :
/// le drapeau du voleur s'il y est ; sinon celui de la colonie elle-même. Jamais un second drapeau d'une
/// planète d'origine dont le voleur en a déjà un (`au_voleur` : à sa base et dans ses soutes).
pub fn a_prendre(
    chez_cible: &[Drapeau],
    voleur: &str,
    cible: &str,
    au_voleur: &[Drapeau],
) -> Option<usize> {
    let libre = |d: &Drapeau| !au_voleur.iter().any(|a| a.origine == d.origine);
    chez_cible
        .iter()
        .position(|d| d.colon == voleur && libre(d))
        .or_else(|| chez_cible.iter().position(|d| d.colon == cible && libre(d)))
}

/// Où en est la flotte `n` qui porte des drapeaux : partie (elle n'existe plus), tombée à 0 %, rentrée
/// à la base (arrêtée sur place, ni en route ni en saut), ou encore en chemin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Porteuse {
    Partie,
    Tombee,
    Rentree,
    EnChemin,
}

pub fn porteuse(d: &Donnees, etat: &EtatBase, n: usize) -> Porteuse {
    let Some(f) = etat.flottes.get(n) else {
        return Porteuse::Partie;
    };
    if f.vaisseaux.is_empty() {
        return Porteuse::Partie;
    }
    if f.vaisseaux.iter().all(|v| v.degats_pct >= 100.0 - 1e-9) {
        return Porteuse::Tombee;
    }
    let base = etat.position(d);
    let arretee = f.saut.is_none()
        && f.trajet
            .as_ref()
            .is_none_or(|t| t.fin().is_some_and(|fin| fin <= etat.calcule_le));
    if arretee && f.position == base {
        Porteuse::Rentree
    } else {
        Porteuse::EnChemin
    }
}

/// Ce qu'une semaine close donne à chaque planète : ses drapeaux (détenus à la base par ses colons)
/// et la gagnante (la plus haute, seule en tête ; à égalité, personne).
pub fn gagnante(scores: &[(String, u32)]) -> Option<String> {
    let max = scores.iter().map(|s| s.1).max()?;
    let en_tete: Vec<&(String, u32)> = scores.iter().filter(|s| s.1 == max).collect();
    (max > 0 && en_tete.len() == 1).then(|| en_tete[0].0.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dr(colon: &str, origine: &str) -> Drapeau {
        Drapeau {
            colon: colon.into(),
            origine: origine.into(),
        }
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

    #[test]
    fn un_raid_prend_d_abord_le_sien() {
        // La colonie de Teide détient son drapeau et celui du voleur, d'Aliare.
        let chez = [dr("Hélia", "teide"), dr("Korvin", "aliare")];
        assert_eq!(a_prendre(&chez, "Korvin", "Hélia", &[]), Some(1));
        // Le voleur a déjà le sien : il prend celui de la colonie.
        let chez = [dr("Hélia", "teide")];
        assert_eq!(
            a_prendre(&chez, "Korvin", "Hélia", &[dr("Korvin", "aliare")]),
            Some(0)
        );
        // Il a déjà un drapeau de Teide : rien.
        assert_eq!(
            a_prendre(&chez, "Korvin", "Hélia", &[dr("Lysandre", "teide")]),
            None
        );
        // La colonie n'a plus son drapeau, et celui d'un tiers ne se prend pas.
        let chez = [dr("Vasco", "celean")];
        assert_eq!(a_prendre(&chez, "Korvin", "Hélia", &[]), None);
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

    #[test]
    fn la_flotte_qui_rentre_depose_les_drapeaux() {
        let d = crate::donnees::donnees();
        let mut etat = EtatBase::neuve(0);
        let base = etat.position(d);
        let mut f = crate::flottes::Flotte::vide(base);
        f.vaisseaux.push(crate::flottes::Vaisseau {
            modele: "buggy".into(),
            equipements: vec![],
            degats_pct: 0.0,
            contenus: Default::default(),
            niveaux: Default::default(),
        });
        etat.flottes.clear();
        etat.flottes.push(f);
        assert_eq!(porteuse(d, &etat, 0), Porteuse::Rentree);
        assert_eq!(porteuse(d, &etat, 3), Porteuse::Partie);
        etat.flottes[0].position[0] += 50.0;
        assert_eq!(porteuse(d, &etat, 0), Porteuse::EnChemin);
        etat.flottes[0].tomber(d, base);
        assert_eq!(porteuse(d, &etat, 0), Porteuse::Tombee);
    }
}
