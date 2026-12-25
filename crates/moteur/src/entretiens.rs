//! D1861 (plan du Logistic, « oui » de Preda le 25/12) : le contrat d'entretien.
//!
//! Un colon prend un Logistic de sa planète pour une semaine. À chaque retour à la base, ses flottes sont réparées et
//! ravitaillées sans un clic, depuis l'Entrepôt du Logistic, au tarif du dépannage (D1814). Il paie plus cher qu'en réparant
//! lui-même : c'est le prix du confort. Rien n'est créé : les TX passent de l'un à l'autre, les plaques sont usées. Le contrat
//! finit seul, il ne se renouvelle pas.
//!
//! Le serveur tient les contrats et appelle [`entretenir`] ; une flotte n'y a droit qu'une fois par sortie.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::depannages::{besoins, servir, BesoinsDepannage};
use crate::donnees::Donnees;
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::flottes::Flotte;
use crate::metiers::est;
use crate::types::{IdBatiment, Ligue};

/// `metiers.toml [logistic.entretien]`.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesEntretien {
    /// La durée d'un contrat.
    #[ts(type = "number")]
    pub jours: i64,
    /// Les clients d'un Logistic, et un de plus tous les tant de niveaux de sa Gare.
    pub clients: u32,
    pub clients_tous_les: u32,
}

/// Combien de clients ce Logistic peut avoir ; aucun s'il n'a pas de Gare ou plus la ligue.
pub fn clients_max(d: &Donnees, etat: &EtatBase) -> usize {
    if etat.tutoriel < TUTO_LIBRE
        || !est(etat, Ligue::Logistic)
        || !etat.installes.contains(&IdBatiment::Gare)
    {
        return 0;
    }
    let r = &d.metiers.logistic.entretien;
    (r.clients + etat.niveau(IdBatiment::Gare) / r.clients_tous_les.max(1)) as usize
}

/// `Action::OuvrirEntretien` : il prend de nouveaux clients, ou n'en prend plus (les contrats en cours vont à leur fin).
pub fn ouvrir(etat: &mut EtatBase, oui: bool) -> Result<(), Refus> {
    if oui && !est(etat, Ligue::Logistic) {
        return Err(Refus::LigueRequise);
    }
    if oui && !etat.installes.contains(&IdBatiment::Gare) {
        return Err(Refus::DemandeInvalide);
    }
    etat.entretien_ouvert = oui;
    Ok(())
}

/// Le client signe : ses flottes déjà à la base ont droit à leur entretien tout de suite.
pub fn signer(etat: &mut EtatBase) {
    for f in &mut etat.flottes {
        f.sortie |= !f.vaisseaux.is_empty();
    }
}

fn a_entretenir(d: &Donnees, client: &EtatBase, f: &Flotte) -> bool {
    f.sortie && !f.vaisseaux.is_empty() && f.est_a(d, client.position(d))
}

/// Ce qu'attendent encore les flottes rentrées de ce client ; rien si elles sont prêtes.
pub fn attend(d: &Donnees, client: &EtatBase) -> Option<BesoinsDepannage> {
    let mut somme = BesoinsDepannage::default();
    for f in client.flottes.iter().filter(|f| a_entretenir(d, client, f)) {
        let b = besoins(d, f);
        somme.points += b.points;
        somme.carburant += b.carburant;
        somme.tx += b.tx;
        for (m, q) in b.munitions {
            *somme.munitions.entry(m).or_insert(0.0) += q;
        }
    }
    (!somme.aucun()).then_some(somme)
}

/// Remet en état les flottes rentrées du client avec ce que le Logistic a en stock. Une flotte prête, ou qui a reçu tout ce
/// qu'il avait, attend sa prochaine sortie ; s'il n'avait rien pour elle, elle garde son tour. Vrai si quelque chose a changé.
pub fn entretenir(
    d: &Donnees,
    (logistic, nom): (&mut EtatBase, &str),
    (client, base): (&mut EtatBase, &str),
    instant: i64,
) -> bool {
    if clients_max(d, logistic) == 0 {
        return false;
    }
    let mut change = false;
    for flotte in 0..client.flottes.len() {
        if !a_entretenir(d, client, &client.flottes[flotte]) {
            continue;
        }
        let f = &mut client.flottes[flotte];
        if besoins(d, f).aucun() {
            f.sortie = false;
            change = true;
            continue;
        }
        let Some(fait) = servir(d, &mut logistic.entrepot, f, client.tx) else {
            continue;
        };
        f.sortie = !besoins(d, f).aucun();
        change = true;
        client.tx -= fait.tx;
        let chez_lui = client.calcule_le;
        crate::transactions::relever(client, chez_lui, "entretien", None);
        logistic.tx += fait.tx;
        crate::transactions::relever(logistic, instant, "entretien", None);
        crate::journal::noter(
            logistic,
            instant,
            crate::journal::Evenement::EntretienMene {
                base: base.to_string(),
                fait: fait.clone(),
            },
        );
        crate::journal::noter(
            client,
            instant,
            crate::journal::Evenement::EntretienRecu {
                flotte,
                logistic: nom.to_string(),
                fait,
            },
        );
    }
    change
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::depannages::{CARBURANT, PLAQUE};
    use crate::donnees::donnees;
    use crate::flottes::Vaisseau;

    const T0: i64 = 1_800_000_000;

    fn deux() -> (EtatBase, EtatBase) {
        let d = donnees();
        let base = |ligue| {
            let mut e = EtatBase::neuve(T0);
            e.tutoriel = TUTO_LIBRE;
            e.ligue = Some(ligue);
            e.tx = 10_000;
            e.entrepot.clear();
            e
        };
        let mut logistic = base(Ligue::Logistic);
        logistic.installes.push(IdBatiment::Gare);
        logistic.entrepot.insert(PLAQUE.into(), 10.0);
        logistic.entrepot.insert(CARBURANT.into(), 5_000.0);
        let mut client = base(Ligue::Raider);
        let mut f = Flotte::vide(client.position(d));
        let mut v = Vaisseau::d_usine(d, "buggy");
        v.degats_pct = 60.0;
        f.vaisseaux.push(v);
        f.sortie = true;
        client.flottes = vec![f];
        (logistic, client)
    }

    #[test]
    fn au_retour_la_flotte_est_prete_et_rien_n_est_cree() {
        let d = donnees();
        let (mut l, mut c) = deux();
        let avant = l.tx + c.tx;
        let voulu = attend(d, &c).unwrap();
        assert!(entretenir(d, (&mut l, "L"), (&mut c, "C"), T0));
        assert_eq!(l.tx + c.tx, avant);
        assert_eq!(l.tx, 10_000 + voulu.tx);
        assert_eq!(l.entrepot[PLAQUE], 8.0);
        assert!(besoins(d, &c.flottes[0]).aucun() && !c.flottes[0].sortie);
        // Une fois par sortie : abîmée à la base ou sa soute vidée, elle ne repasse pas à la caisse.
        c.flottes[0].soute.clear();
        assert!(!entretenir(d, (&mut l, "L"), (&mut c, "C"), T0));
        assert!(attend(d, &c).is_none());
    }

    #[test]
    fn sans_stock_elle_garde_son_tour() {
        let d = donnees();
        let (mut l, mut c) = deux();
        l.entrepot.clear();
        assert!(!entretenir(d, (&mut l, "L"), (&mut c, "C"), T0));
        assert!(c.flottes[0].sortie && attend(d, &c).is_some());
        l.entrepot.insert(PLAQUE.into(), 1.0);
        assert!(entretenir(d, (&mut l, "L"), (&mut c, "C"), T0));
        assert_eq!(c.flottes[0].vaisseaux[0].degats_pct, 30.0);
        assert!(c.flottes[0].sortie);
    }

    #[test]
    fn en_route_ou_sans_ligue_rien_ne_se_fait() {
        let d = donnees();
        let (mut l, mut c) = deux();
        c.flottes[0].position[0] += 500.0;
        assert!(!entretenir(d, (&mut l, "L"), (&mut c, "C"), T0));
        c.flottes[0].position[0] -= 500.0;
        l.ligue = Some(Ligue::Trader);
        assert_eq!(clients_max(d, &l), 0);
        assert!(!entretenir(d, (&mut l, "L"), (&mut c, "C"), T0));
    }
}
