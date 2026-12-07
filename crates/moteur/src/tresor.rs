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

/// La prime Support (D804) : les heures de couverture en attente, au taux voté, payées par le Trésor
/// de la planète. Caisse vide ou trop courte : ce qui manque est perdu. Appelée par le serveur après
/// l'action, la base à l'heure.
pub fn payer_prime_support(etat: &mut EtatBase, instant: i64) {
    let taux = crate::parlement::lois_de(etat, &etat.planete).prime_support_tx_h;
    if taux == 0 {
        etat.prime_support_h = 0.0;
        return;
    }
    let du = etat.prime_support_h * f64::from(taux);
    let entier = du.floor() as i64;
    if entier <= 0 {
        return;
    }
    let caisse = (etat.caisse.tresor_tx - etat.caisse.verse_tx).max(0);
    let tx = entier.min(caisse);
    // Payée en entier : le reste d'un TX attend ; sinon tout part.
    etat.prime_support_h = if tx == entier {
        (du - entier as f64) / f64::from(taux)
    } else {
        0.0
    };
    if tx <= 0 {
        return;
    }
    etat.tx += tx;
    etat.caisse.verse_tx += tx;
    noter(
        etat,
        instant,
        Evenement::AidePublique {
            aide: "prime_support".into(),
            tx,
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D804 : la prime Support se paie au taux voté, dans la limite du Trésor ; le reste est perdu.
    #[test]
    fn la_prime_support_se_paie_sur_le_tresor() {
        let mut etat = EtatBase::neuve(0);
        let planete = etat.planete.clone();
        etat.prime_support_h = 2.5;
        // Pas de loi : pas de prime, et les heures partent.
        payer_prime_support(&mut etat, 10);
        assert_eq!(etat.prime_support_h, 0.0);
        let lois = crate::parlement::Lois {
            prime_support_tx_h: 40,
            ..Default::default()
        };
        etat.lois.insert(planete, lois);
        etat.prime_support_h = 2.51;
        etat.caisse.tresor_tx = 1000;
        let avant = etat.tx;
        payer_prime_support(&mut etat, 10);
        assert_eq!(etat.tx - avant, 100);
        assert_eq!(etat.caisse.verse_tx, 100);
        assert!(
            (etat.prime_support_h - 0.01).abs() < 1e-9,
            "le reste d'un TX attend"
        );
        // Caisse trop courte : elle paie ce qu'elle a, le reste est perdu.
        etat.prime_support_h = 30.0;
        payer_prime_support(&mut etat, 20);
        assert_eq!(etat.tx - avant, 1000);
        assert_eq!(etat.prime_support_h, 0.0);
    }
}
