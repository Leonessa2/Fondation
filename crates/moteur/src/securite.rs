//! Open Security (BIBLE §9.2, D647) : des contrats de défense temporaire. Pendant le contrat, des
//! gardes tiennent le Périmètre avec les tourelles quand une vague de l'Essaim arrive ; ils se
//! battent comme elles et protègent la base. Signer pendant un contrat en cours prolonge sa fin et
//! garde le plus grand nombre de gardes des deux.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::Donnees;
use crate::etat::{EtatBase, TUTO_LIBRE};

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FichierSecurite {
    pub garde: FicheGarde,
    #[serde(rename = "contrat")]
    pub contrats: Vec<ContratSecurite>,
}

/// Un garde au combat.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheGarde {
    pub puissance: f64,
    pub blindage: f64,
    /// D841 : son arme, son armure, ce qu'il vise.
    pub attaque: crate::armes::Attaque,
    pub armure: crate::armes::Armure,
    pub contre: Vec<crate::armes::Contre>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ContratSecurite {
    pub id: String,
    #[ts(type = "number")]
    pub prix_tx: i64,
    pub duree_h: u32,
    pub gardes: u32,
}

/// Les gardes en poste, jusqu'à `fin`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Gardes {
    pub gardes: u32,
    #[ts(type = "number")]
    pub fin: i64,
}

/// Les gardes en poste à cet instant (0 sans contrat en cours).
pub fn en_poste(etat: &EtatBase, instant: i64) -> u32 {
    etat.securite
        .filter(|g| g.fin > instant)
        .map_or(0, |g| g.gardes)
}

/// Signer (ou prolonger) un contrat.
pub fn signer(d: &Donnees, etat: &mut EtatBase, contrat: &str, instant: i64) -> Result<(), Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    let fiche = d
        .securite
        .contrats
        .iter()
        .find(|c| c.id == contrat)
        .ok_or(Refus::PasEnVente)?;
    crate::reseaux::renouvelable(d, etat, etat.securite.map_or(0, |g| g.fin), instant)?;
    if etat.tx < fiche.prix_tx {
        return Err(Refus::TxInsuffisants);
    }
    etat.tx -= fiche.prix_tx;
    let deja = en_poste(etat, instant);
    let fin = etat.securite.map_or(instant, |g| g.fin).max(instant);
    etat.securite = Some(Gardes {
        gardes: deja.max(fiche.gardes),
        fin: fin + i64::from(fiche.duree_h) * 3600,
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    #[test]
    fn un_contrat_poste_des_gardes_pour_un_temps() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tx = 5_000;
        assert_eq!(en_poste(&etat, 0), 0);
        assert_eq!(signer(d, &mut etat, "armee", 0), Err(Refus::PasEnVente));
        let escouade = d
            .securite
            .contrats
            .iter()
            .find(|c| c.id == "escouade")
            .unwrap();
        let patrouille = d
            .securite
            .contrats
            .iter()
            .find(|c| c.id == "patrouille")
            .unwrap();
        signer(d, &mut etat, "escouade", 0).unwrap();
        assert_eq!(en_poste(&etat, 10), escouade.gardes);
        // Prolonger avec un contrat plus petit garde les gardes et allonge la fin.
        // D1191 : seulement à l'approche de la fin.
        assert_eq!(
            signer(d, &mut etat, "patrouille", 10),
            Err(Refus::RenouvellementTropTot)
        );
        signer(
            d,
            &mut etat,
            "patrouille",
            i64::from(escouade.duree_h) * 3600 - 3600,
        )
        .unwrap();
        let g = etat.securite.unwrap();
        assert_eq!(g.gardes, escouade.gardes.max(patrouille.gardes));
        assert_eq!(
            g.fin,
            i64::from(escouade.duree_h + patrouille.duree_h) * 3600
        );
        assert_eq!(en_poste(&etat, g.fin), 0);
    }

    /// Les gardes se battent avec les tourelles contre une vague.
    #[test]
    fn les_gardes_rejoignent_la_defense() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tx = 5_000;
        let sans = crate::combat::jouer_vague(d, &etat, 0, 100);
        signer(d, &mut etat, "garnison", 0).unwrap();
        let avec = crate::combat::jouer_vague(d, &etat, 0, 100);
        let gardes = avec.unites.iter().filter(|u| u.genre == "garde").count();
        assert_eq!(gardes as u32, en_poste(&etat, 100));
        assert_eq!(avec.unites.len(), sans.unites.len() + gardes);
    }
}
