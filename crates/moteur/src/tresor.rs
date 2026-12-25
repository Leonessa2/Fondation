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

#[cfg(test)]
mod tests {
    use super::*;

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
