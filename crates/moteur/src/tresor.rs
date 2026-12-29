//! Le Trésor public de chaque planète (D649) et ce qu'il paie. Les taxes votées au Parlement le
//! remplissent ; il paie la prime Support (D804). Pas d'Ambassade ni d'aides publiques (D824) : toute
//! la politique passe par les votes du Parlement. Le serveur écrit ce que le Trésor peut payer dans
//! la base avant l'action, et le débite après de ce qui a été versé.

use crate::etat::EtatBase;
use crate::journal::{noter, Evenement};

/// Ce que le Trésor de la planète peut payer pendant l'action, et ce qui a été versé. Jamais
/// enregistré.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Caisse {
    pub tresor_tx: i64,
    pub verse_tx: i64,
}

/// D751 : un pillard est « en série » à partir de ce nombre de vols sans être arrêté. PROVISOIRE.
pub const PRIME_SUPPORT_SERIE: usize = 3;

/// La prime Support (D750, D751, D858) : le colon qui intercepte un pillard en série touche le montant voté,
/// payé par le Trésor de la planète ; caisse trop courte, elle paie ce qu'elle a. Rend ce qui a été versé.
/// Appelée par le serveur à l'interception, avec la caisse de la planète dans la base.
pub fn payer_prime_support(etat: &mut EtatBase, montant: u32, instant: i64) -> i64 {
    let caisse = (etat.caisse.tresor_tx - etat.caisse.verse_tx).max(0);
    let tx = i64::from(montant).min(caisse);
    if tx <= 0 {
        return 0;
    }
    etat.tx += tx;
    crate::transactions::relever(etat, instant, "prime", None);
    etat.caisse.verse_tx += tx;
    noter(
        etat,
        instant,
        Evenement::AidePublique {
            aide: "prime_support".into(),
            tx,
        },
    );
    tx
}

/// D2034 : ce qu'un colon paie à l'État (niveaux de bâtiment, taxe de l'Imperium, amendes, réseaux, péages) va au Trésor de sa planète.
pub fn percevoir(etat: &mut EtatBase, tx: i64) {
    let planete = etat.planete.clone();
    crate::parlement::verser(etat, &planete, tx);
}

/// D2034 : une prime gagnée. Le Trésor la paie dès qu'il le peut (`regler`) : rien ne sort de nulle part, et rien n'est perdu
/// quand la caisse est vide. Pendant la prise en main, elle fait partie de la dotation de départ : versée tout de suite, pour
/// que le nouveau colon ne reste jamais bloqué.
pub fn devoir(etat: &mut EtatBase, motif: &str, tx: i64) {
    if tx <= 0 {
        return;
    }
    if etat.tutoriel < crate::etat::TUTO_LIBRE {
        etat.tx += tx;
    } else {
        *etat.primes_dues.entry(motif.to_string()).or_insert(0) += tx;
    }
}

/// D2034 : le Trésor paie les primes dues avec ce qu'il a (`etat.caisse`) ; le reste attend. Rend ce qui a été versé.
pub fn regler(etat: &mut EtatBase, instant: i64) -> i64 {
    let mut verse = 0;
    for (motif, du) in std::mem::take(&mut etat.primes_dues) {
        let tx = du.min((etat.caisse.tresor_tx - etat.caisse.verse_tx).max(0));
        if tx > 0 {
            // Ce qui a bougé avant garde son motif.
            crate::transactions::relever(etat, instant, "divers", None);
            etat.tx += tx;
            crate::transactions::relever(etat, instant, &motif, None);
            etat.caisse.verse_tx += tx;
            verse += tx;
        }
        if du > tx {
            etat.primes_dues.insert(motif, du - tx);
        }
    }
    verse
}

#[cfg(test)]
pub(crate) fn tout_regler(etat: &mut EtatBase) {
    etat.caisse.tresor_tx = i64::MAX / 2;
    regler(etat, etat.calcule_le);
    etat.caisse = Caisse::default();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D2034 : caisse courte, le colon touche ce qu'il y a et le reste attend ; en prise en main, tout de suite.
    #[test]
    fn les_primes_attendent_que_le_tresor_puisse_payer() {
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = 0;
        let avant = etat.tx;
        devoir(&mut etat, "prime", 50);
        assert_eq!((etat.tx - avant, etat.primes_dues.len()), (50, 0));
        etat.tutoriel = crate::etat::TUTO_LIBRE;
        devoir(&mut etat, "prime_point", 250);
        assert_eq!(regler(&mut etat, 10), 0, "caisse vide");
        assert_eq!(etat.primes_dues["prime_point"], 250, "rien n'est perdu");
        etat.caisse.tresor_tx = 100;
        assert_eq!(regler(&mut etat, 20), 100);
        assert_eq!(
            (etat.tx - avant, etat.primes_dues["prime_point"]),
            (150, 150)
        );
        etat.caisse = Caisse {
            tresor_tx: 1_000,
            verse_tx: 0,
        };
        assert_eq!(regler(&mut etat, 30), 150);
        assert_eq!((etat.tx - avant, etat.caisse.verse_tx), (300, 150));
        assert!(etat.primes_dues.is_empty());
    }

    /// D751 : la prime Support se paie au montant voté, dans la limite du Trésor.
    #[test]
    fn la_prime_support_se_paie_sur_le_tresor() {
        let mut etat = EtatBase::neuve(0);
        let avant = etat.tx;
        assert_eq!(payer_prime_support(&mut etat, 150, 10), 0, "caisse vide");
        etat.caisse.tresor_tx = 1000;
        assert_eq!(payer_prime_support(&mut etat, 0, 10), 0, "pas de loi");
        assert_eq!(payer_prime_support(&mut etat, 150, 10), 150);
        assert_eq!(etat.caisse.verse_tx, 150);
        etat.caisse.tresor_tx = 200;
        assert_eq!(payer_prime_support(&mut etat, 150, 20), 50, "ce qui reste");
        assert_eq!(etat.tx - avant, 200);
    }
}
