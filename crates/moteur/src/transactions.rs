//! D1768 (Preda, 25/12 : « TX doit m'amener sur ma page historique transaction ») : le relevé des TX de la base. Chaque
//! mouvement est noté par l'écart du solde depuis le dernier relevé : rien ne peut manquer, seul un motif oublié s'écrit
//! « divers ».

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::etat::EtatBase;

/// Les derniers mouvements gardés.
pub const MOUVEMENTS_MAX: usize = 60;
/// Deux mouvements de même motif et de même objet, à moins de tant de secondes, tiennent en une ligne.
const REGROUPE_S: i64 = 60;

/// Un gain (`tx` positif) ou une dépense.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Transaction {
    #[ts(type = "number")]
    pub instant: i64,
    /// Le motif : le nom de l'action jouée, ou ce qui est arrivé (« vente », « reseau », « amende »…).
    pub motif: String,
    /// L'objet concerné, s'il y en a un.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub objet: Option<String>,
    #[ts(type = "number")]
    pub tx: i64,
    /// Le solde après.
    #[ts(type = "number")]
    pub solde: i64,
}

/// Note ce que le solde a bougé depuis le dernier relevé. Le tout premier relevé d'une base ne fait que retenir son solde.
pub fn relever(etat: &mut EtatBase, instant: i64, motif: &str, objet: Option<&str>) {
    let solde = etat.tx;
    let tx = solde - etat.solde_releve.replace(solde).unwrap_or(solde);
    if tx == 0 {
        return;
    }
    if let Some(t) = etat.transactions.last_mut().filter(|t| {
        t.motif == motif
            && t.objet.as_deref() == objet
            && (t.tx > 0) == (tx > 0)
            && (instant - t.instant).abs() < REGROUPE_S
    }) {
        t.instant = instant;
        t.tx += tx;
        t.solde = solde;
        return;
    }
    etat.transactions.push(Transaction {
        instant,
        motif: motif.to_string(),
        objet: objet.map(str::to_string),
        tx,
        solde,
    });
    let trop = etat.transactions.len().saturating_sub(MOUVEMENTS_MAX);
    etat.transactions.drain(..trop);
}

/// Ce qu'une action a coûté ou rapporté : son nom, et l'objet qu'elle nomme.
pub fn relever_action(etat: &mut EtatBase, action: &crate::actions::Action, instant: i64) {
    if etat.solde_releve == Some(etat.tx) {
        return;
    }
    let ecrite = serde_json::to_value(action).unwrap_or_default();
    let mot = |cle: &str| ecrite.get(cle).and_then(|v| v.as_str()).map(str::to_string);
    let motif = mot("type").unwrap_or_else(|| "divers".to_string());
    let objet = mot("objet").or_else(|| mot("batiment"));
    relever(etat, instant, &motif, objet.as_deref());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_releve_suit_le_solde() {
        let mut e = EtatBase::neuve(0);
        e.tx = 1_000;
        relever(&mut e, 0, "divers", None);
        assert!(
            e.transactions.is_empty(),
            "le premier relevé retient le solde"
        );
        e.tx -= 200;
        relever(&mut e, 10, "acheter", Some("vis"));
        e.tx -= 50;
        relever(&mut e, 20, "acheter", Some("vis"));
        e.tx += 500;
        relever(&mut e, 30, "vente", None);
        let lus: Vec<_> = e
            .transactions
            .iter()
            .map(|t| (t.motif.as_str(), t.tx, t.solde))
            .collect();
        assert_eq!(lus, [("acheter", -250, 750), ("vente", 500, 1_250)]);
        relever(&mut e, 40, "divers", None);
        assert_eq!(e.transactions.len(), 2, "rien n'a bougé");
        for i in 0..200 {
            e.tx += 1;
            relever(&mut e, 1_000 + i * 100, "vente", None);
        }
        assert_eq!(e.transactions.len(), MOUVEMENTS_MAX);
        assert_eq!(e.transactions.last().unwrap().solde, e.tx);
    }

    #[test]
    fn une_action_dit_son_motif() {
        let d = crate::donnees::donnees();
        let mut e = EtatBase::neuve(0);
        e.tutoriel = crate::etat::TUTO_LIBRE;
        e.tx = 100_000;
        let achat = crate::actions::Action::Acheter {
            objet: "carburant".into(),
            quantite: 10.0,
            ville: None,
        };
        let avant = e.tx;
        crate::actions::jouer_avec(d, &mut e, &achat, 60).unwrap();
        let t = e.transactions.last().expect("l'achat est au relevé");
        assert_eq!(
            (t.motif.as_str(), t.objet.as_deref()),
            ("acheter", Some("carburant"))
        );
        assert_eq!(t.tx, e.tx - avant);
        assert_eq!(
            e.transactions.iter().map(|t| t.tx).sum::<i64>(),
            e.tx - avant
        );
    }
}
