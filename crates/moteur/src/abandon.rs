//! D1180 (Jonathan, 18/12, Q-K274 : « pour être positionné sur la planète il faut avoir fini le tuto ; si le joueur passe
//! 7 jours AFK, sa base ne se répare plus toute seule, elle peut être attaquée par les membres de sa planète ; quand elle
//! sera à 0 %, elle peut être détruite, retirée de la planète et pillée. Si le joueur revient plus tard, il pourra
//! réinstaller sa base sur un emplacement libre de la planète et retrouver sa base comme elle était avant qu'elle soit
//! détruite ») : les colonies abandonnées.
//!
//! - `EtatBase.vu_le` : la dernière action du colon (le serveur l'écrit à chacune) ; 0 : inconnue, jamais abandonnée.
//! - Abandonnée `abandon_s` après (`metropole.toml [peuplement]`), une fois la prise en main finie : plus de réparation
//!   lente ni d'équipe de maintenance.
//! - Un colon de sa planète l'attaque avec une flotte armée arrêtée sur elle (le combat des raids, `raids::jouer`) ; à
//!   0 %, elle est détruite (`detruite_le`), retirée de la planète (son emplacement est libéré) et pillée.
//! - À son retour, le colon la réinstalle sur un emplacement libre : tout y est comme avant, sauf ce qui a été pillé.

use crate::combat::{Camp, Combat};
use crate::donnees::Donnees;
use crate::etat::{EtatBase, TUTO_LIBRE};

/// L'heure où la base devient abandonnée (aucune : son colon n'a jamais été vu, ou la prise en main n'est pas finie).
pub fn debut(d: &Donnees, etat: &EtatBase) -> Option<i64> {
    (etat.tutoriel >= TUTO_LIBRE && etat.vu_le > 0)
        .then(|| etat.vu_le + d.metropole.peuplement.abandon_s.max(1))
}

/// La base est-elle abandonnée à l'instant `t` ?
pub fn abandonnee(d: &Donnees, etat: &EtatBase, t: i64) -> bool {
    etat.detruite_le.is_none() && debut(d, etat).is_some_and(|a| t >= a)
}

/// La flotte `numero` de l'assaillant, arrêtée sur la colonie, a combattu (`raids::jouer`) : elle garde ses dégâts et
/// prend le pillage dans sa soute ; à 0 %, sa soute perdue, elle est rapatriée à sa base.
pub fn mener(d: &Donnees, etat: &mut EtatBase, numero: usize, combat: &Combat, cible: &str) {
    let Some(issue) = &combat.raid else {
        return;
    };
    let base = etat.position(d);
    let Some(flotte) = etat.flottes.get_mut(numero) else {
        return;
    };
    let fin = combat.sante.last().cloned().unwrap_or_default();
    crate::combat::consommer(d, flotte, combat, Camp::Assaillant);
    for (u, h) in combat.unites.iter().zip(&fin) {
        if let (Camp::Assaillant, Some(i)) = (u.camp, u.vaisseau) {
            if let Some(v) = flotte.vaisseaux.get_mut(i) {
                v.degats_pct = ((1.0 - h) * 100.0).clamp(0.0, 100.0);
            }
        }
    }
    if combat.flotte_detruite {
        flotte.tomber(d, base);
    } else {
        for (objet, quantite) in &issue.pille {
            *flotte.soute.entry(objet.clone()).or_insert(0.0) += quantite;
        }
    }
    let raconte = crate::journal::Evenement::AbandonneeAttaquee {
        flotte: numero,
        cible: cible.to_string(),
        base_pct: issue.base_apres_pct,
        pille_kg: crate::raids::kg_pille(d, &issue.pille),
        flotte_detruite: combat.flotte_detruite,
        detruite: issue.tombee && !combat.flotte_detruite,
    };
    crate::journal::noter(etat, combat.instant, raconte);
    crate::combat::garder(d, etat, combat.clone(), Camp::Assaillant);
}

/// La colonie tombée à 0 % est détruite : retirée de la planète (son emplacement est libéré).
pub fn detruire(etat: &mut EtatBase, t: i64) {
    etat.detruite_le = Some(t);
    etat.emplacement = 0;
}

/// Le colon revenu réinstalle sa base sur l'emplacement `emplacement` : tout y est comme avant, sauf ce qui a été pillé ;
/// ses dégâts sont réparés pendant le déménagement.
pub fn reinstaller(etat: &mut EtatBase, emplacement: u32, t: i64) {
    let Some(perdue_le) = etat.detruite_le.take() else {
        return;
    };
    etat.emplacement = emplacement;
    etat.degats_pct = 0.0;
    etat.vu_le = t;
    let d = etat.donnees();
    let ici = etat.position(d);
    for f in &mut etat.flottes {
        if f.trajet.is_none() && f.saut.is_none() {
            f.position = ici;
        }
    }
    crate::journal::noter(
        etat,
        t,
        crate::journal::Evenement::Reinstallee { perdue_le },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;
    use crate::flottes::{Flotte, Vaisseau};

    fn libre() -> EtatBase {
        let mut etat = EtatBase::neuve(0);
        etat.tutoriel = TUTO_LIBRE;
        etat
    }

    #[test]
    fn une_base_est_abandonnee_au_bout_de_sept_jours() {
        let d = donnees();
        let mut etat = libre();
        assert!(
            !abandonnee(d, &etat, 100 * 86_400),
            "jamais vue : jamais abandonnée"
        );
        etat.vu_le = 1_000;
        let a = d.metropole.peuplement.abandon_s;
        assert_eq!(a, 7 * 86_400);
        assert!(!abandonnee(d, &etat, 1_000 + a - 1));
        assert!(abandonnee(d, &etat, 1_000 + a));
        etat.tutoriel = 0;
        assert!(
            !abandonnee(d, &etat, 1_000 + a),
            "en prise en main : pas sur la planète"
        );
    }

    /// Abandonnée, la base ne se répare plus seule.
    #[test]
    fn une_base_abandonnee_ne_se_repare_plus() {
        let d = donnees();
        let mut etat = libre();
        etat.calcule_le = 0;
        etat.vu_le = 1;
        etat.degats_pct = 50.0;
        let a = d.metropole.peuplement.abandon_s;
        crate::temps::avancer_avec(d, &mut etat, a + 1);
        let a_l_abandon = etat.degats_pct;
        assert!(a_l_abandon < 50.0, "elle s'est réparée avant");
        crate::temps::avancer_avec(d, &mut etat, a + 3 * 86_400);
        assert!(
            (etat.degats_pct - a_l_abandon).abs() < 1e-6,
            "{} {a_l_abandon}",
            etat.degats_pct
        );
    }

    /// Détruite, elle quitte la planète ; réinstallée, elle retrouve tout, sauf le pillage, et ses flottes au repos la
    /// suivent.
    #[test]
    fn une_base_detruite_se_reinstalle() {
        let d = donnees();
        let mut etat = libre();
        etat.emplacement = 3;
        etat.degats_pct = 100.0;
        let mut flotte = Flotte::vide(etat.position(d));
        flotte.vaisseaux.push(Vaisseau::d_usine(d, "buggy"));
        etat.flottes.push(flotte);
        let niveau = etat.niveau_base();
        detruire(&mut etat, 500);
        assert_eq!((etat.emplacement, etat.detruite_le), (0, Some(500)));
        assert!(!abandonnee(d, &etat, 10_000_000));
        reinstaller(&mut etat, 7, 900);
        assert_eq!(
            (etat.emplacement, etat.detruite_le, etat.vu_le),
            (7, None, 900)
        );
        assert_eq!(etat.degats_pct, 0.0);
        assert_eq!(etat.niveau_base(), niveau);
        let ici = etat.position(d);
        assert!(etat.flottes.iter().all(|f| f.est_a(d, ici)));
    }
}
