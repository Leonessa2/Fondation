//! Le Tiki Bar (BIBLE §9.2, D642) : on y offre un cadeau à un autre colon de la planète — badge rose
//! « fleurs », chaton, alcool, poupée maudite. L'expéditeur paie ; le destinataire le reçoit dans son
//! dossier, et le Canal Radio prévient l'un et l'autre.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::Donnees;
use crate::etat::EtatBase;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FichierTiki {
    pub regles: ReglesTiki,
    /// D1101, D1102 : PredaMillion, la loterie commune à toutes les planètes.
    pub predamillion: crate::loterie::ReglesLoterie,
    #[serde(rename = "cadeau")]
    pub cadeaux: Vec<FicheCadeau>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheCadeau {
    pub id: String,
    #[ts(type = "number")]
    pub prix_tx: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesTiki {
    /// Le délai avant de recevoir à nouveau le même cadeau de la même personne (D660).
    #[ts(type = "number")]
    pub delai_s: i64,
    /// D741, D742 : heures d'ouverture, heure réelle (de `ouvre_h` à `ferme_h`, le lendemain), et le décalage
    /// de cette heure sur UTC.
    pub ouvre_h: i64,
    pub ferme_h: i64,
    pub decalage_h: i64,
}

/// D741 : le Tiki Bar est-il ouvert à cet instant réel (secondes depuis 1970, UTC) ? Le serveur le vérifie avant
/// `offrir`, à l'heure réelle et non à l'horloge de la base.
pub fn ouvert(d: &Donnees, instant: i64) -> bool {
    let r = &d.tiki.regles;
    let h = (instant + r.decalage_h * 3600).rem_euclid(86_400) / 3600;
    if r.ouvre_h <= r.ferme_h {
        (r.ouvre_h..r.ferme_h).contains(&h)
    } else {
        h >= r.ouvre_h || h < r.ferme_h
    }
}

/// Vrai si le destinataire a reçu ce cadeau de cet expéditeur il y a moins du délai (D660) :
/// `instant` est l'heure du destinataire.
pub fn trop_tot(
    d: &Donnees,
    destinataire: &EtatBase,
    cadeau: &str,
    de: &str,
    instant: i64,
) -> bool {
    destinataire
        .cadeaux
        .iter()
        .any(|c| c.id == cadeau && c.de == de && instant - c.instant < d.tiki.regles.delai_s)
}

/// Un cadeau reçu : de qui (le nom de sa base), et quand.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CadeauRecu {
    pub id: String,
    pub de: String,
    #[ts(type = "number")]
    pub instant: i64,
}

/// L'expéditeur paie le cadeau ; le Canal Radio le note.
pub fn offrir(
    d: &Donnees,
    etat: &mut EtatBase,
    cadeau: &str,
    a: &str,
    instant: i64,
) -> Result<(), Refus> {
    if etat.tutoriel < crate::etat::TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    let fiche = d
        .tiki
        .cadeaux
        .iter()
        .find(|c| c.id == cadeau)
        .ok_or(Refus::PasEnVente)?;
    if etat.tx < fiche.prix_tx {
        return Err(Refus::TxInsuffisants);
    }
    etat.tx -= fiche.prix_tx;
    let note = crate::journal::Evenement::CadeauOffert {
        cadeau: cadeau.to_string(),
        a: a.to_string(),
    };
    crate::journal::noter(etat, instant, note);
    Ok(())
}

/// Le destinataire reçoit le cadeau (les 50 derniers sont gardés).
pub fn recevoir(etat: &mut EtatBase, cadeau: &str, de: &str, instant: i64) {
    etat.cadeaux.push(CadeauRecu {
        id: cadeau.to_string(),
        de: de.to_string(),
        instant,
    });
    etat.cadeaux_total = etat.cadeaux_total.saturating_add(1);
    let trop = etat.cadeaux.len().saturating_sub(50);
    etat.cadeaux.drain(..trop);
    let note = crate::journal::Evenement::CadeauRecu {
        cadeau: cadeau.to_string(),
        de: de.to_string(),
    };
    crate::journal::noter(etat, instant, note);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    #[test]
    fn un_cadeau_se_paie_et_se_recoit() {
        let d = donnees();
        let mut moi = EtatBase::neuve(0);
        let mut autre = EtatBase::neuve(0);
        moi.tutoriel = 0;
        assert_eq!(
            offrir(d, &mut moi, "chaton", "Avant-poste de Varek", 10),
            Err(Refus::DemandeInvalide)
        );
        moi.tutoriel = crate::etat::TUTO_LIBRE;
        moi.tx = 1_000;
        let prix = d
            .tiki
            .cadeaux
            .iter()
            .find(|c| c.id == "chaton")
            .unwrap()
            .prix_tx;
        offrir(d, &mut moi, "chaton", "Avant-poste de Varek", 10).unwrap();
        assert_eq!(moi.tx, 1_000 - prix);
        assert_eq!(
            offrir(d, &mut moi, "licorne", "Avant-poste de Varek", 10),
            Err(Refus::PasEnVente)
        );
        // D741 : ouvert de 20 h à 2 h, heure de Paris en hiver (le serveur le vérifie à l'heure réelle).
        // 19 h UTC = 20 h, 0 h UTC = 1 h : ouvert ; 1 h UTC = 2 h : fermé.
        assert!(ouvert(d, 19 * 3600) && ouvert(d, 0) && !ouvert(d, 3600));
        assert!(!trop_tot(d, &autre, "chaton", "Avant-poste de Helia", 10));
        recevoir(&mut autre, "chaton", "Avant-poste de Helia", 10);
        assert_eq!(autre.cadeaux.len(), 1);
        // Le même cadeau de la même personne : pas avant le délai (D660) ; un autre, oui.
        assert!(trop_tot(d, &autre, "chaton", "Avant-poste de Helia", 20));
        assert!(!trop_tot(d, &autre, "fleurs", "Avant-poste de Helia", 20));
        assert!(!trop_tot(d, &autre, "chaton", "Avant-poste de Varek", 20));
        assert!(!trop_tot(
            d,
            &autre,
            "chaton",
            "Avant-poste de Helia",
            10 + d.tiki.regles.delai_s
        ));
        assert_eq!(autre.cadeaux[0].de, "Avant-poste de Helia");
    }
}
