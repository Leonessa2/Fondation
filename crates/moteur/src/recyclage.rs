//! Le Centre de recyclage (BIBLE §8.4 et §9.2, D646) : il rachète l'occasion (vaisseaux, véhicules,
//! robots, équipements) à une part du prix neuf, payée tout de suite, collecte gratuite ; et revend ce
//! que les colons lui ont cédé, d'occasion, à toute la planète, livré par cargo. Le stock d'occasion
//! est gardé par le serveur.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::{self, Refus};
use crate::donnees::Donnees;
use crate::etat::{Commande, EtatBase, TUTO_LIBRE};

/// L'identifiant du Centre de recyclage (les cargos de ses ventes).
pub const COMPAGNIE: &str = "recyclage";

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FichierRecyclage {
    pub rachat_pct: u32,
    pub revente_pct: u32,
    pub categories: Vec<String>,
    /// L'enlèvement légal des déchets (D664) : ce prix par kg, plus la course pour ceux de l'Entrepôt.
    pub enlevement_kg_tx: f64,
    /// Ce qu'il enlève (D750 : les déchets, pas la ferraille).
    pub enleve: Vec<String>,
}

/// Le prix neuf d'un objet : le plus haut des enseignes qui le vendent.
pub fn prix_neuf(d: &Donnees, objet: &str) -> Option<f64> {
    d.metropole
        .articles
        .iter()
        .filter(|a| a.objet == objet)
        .filter_map(|a| a.achat)
        .reduce(f64::max)
}

/// Vrai si le Centre prend cet objet.
pub fn reprend(d: &Donnees, objet: &str) -> bool {
    d.objet(objet)
        .is_some_and(|f| !f.vrac && d.recyclage.categories.contains(&f.categorie))
        && prix_neuf(d, objet).is_some()
}

/// Céder au Centre : l'objet quitte l'Entrepôt, le colon touche sa part du prix neuf moins la taxe
/// de l'Imperium. Renvoie ce qu'il touche.
pub fn ceder(d: &Donnees, etat: &mut EtatBase, objet: &str, quantite: f64) -> Result<i64, Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    if !reprend(d, objet) {
        return Err(Refus::PasRachete);
    }
    if !actions::quantite_valide(quantite) || quantite.fract() != 0.0 {
        return Err(Refus::QuantiteInvalide);
    }
    actions::prendre(etat, objet, quantite)?;
    let prix = prix_neuf(d, objet).unwrap_or(0.0);
    let montant = (prix * quantite * f64::from(d.recyclage.rachat_pct) / 100.0).floor() as i64;
    let net = montant - montant * d.metropole.regles.taxe_pct / 100;
    etat.tx += net;
    Ok(net)
}

/// Le prix d'occasion de cette quantité.
pub fn prix_occasion(d: &Donnees, objet: &str, quantite: f64) -> Option<i64> {
    let prix = prix_neuf(d, objet)?;
    Some(
        (prix * quantite * f64::from(d.recyclage.revente_pct) / 100.0)
            .ceil()
            .max(1.0) as i64,
    )
}

/// Acheter d'occasion : payé à la commande, livré par cargo depuis la Métropole favorite.
pub fn acheter(
    d: &Donnees,
    etat: &mut EtatBase,
    objet: &str,
    quantite: f64,
    instant: i64,
) -> Result<i64, Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    if !reprend(d, objet) {
        return Err(Refus::PasEnVente);
    }
    if !actions::quantite_valide(quantite) || quantite.fract() != 0.0 {
        return Err(Refus::QuantiteInvalide);
    }
    let prix = prix_occasion(d, objet, quantite).ok_or(Refus::PasEnVente)?;
    if etat.tx < prix {
        return Err(Refus::TxInsuffisants);
    }
    if etat.commandes.len() >= etat.quais(d) {
        return Err(Refus::QuaisOccupes);
    }
    let poids = d.objet(objet).map_or(0.0, |f| f.poids_kg);
    let poids_apres = etat.poids_entrepot_kg(d) + etat.poids_attendu_kg(d) + quantite * poids;
    if poids_apres > actions::limite_entrepot_kg(d, etat) + 1e-6 {
        return Err(Refus::EntrepotPlein);
    }
    etat.tx -= prix;
    let ville = d.ville(&etat.metropole).unwrap_or_else(|| d.ville_proche());
    etat.commandes.push(Commande {
        compagnie: COMPAGNIE.to_string(),
        objet: objet.to_string(),
        quantite,
        brut_tx: prix,
        course_tx: 0,
        taxe_tx: 0,
        net_tx: 0,
        decote_tx: 0,
        scripte: false,
        depart: instant,
        arrivee: instant + ville.delai_s,
        achat: true,
        lignes: Vec::new(),
    });
    Ok(prix)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    #[test]
    fn le_centre_rachete_puis_revend_d_occasion() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tx = 0;
        etat.ajouter("robx_1", 2.0);
        assert!(!reprend(d, "minerai_brut"));
        assert_eq!(
            ceder(d, &mut etat, "minerai_brut", 1.0),
            Err(Refus::PasRachete)
        );
        let neuf = prix_neuf(d, "robx_1").unwrap();
        let net = ceder(d, &mut etat, "robx_1", 2.0).unwrap();
        let montant = (neuf * 2.0 * f64::from(d.recyclage.rachat_pct) / 100.0).floor() as i64;
        assert_eq!(net, montant - montant * d.metropole.regles.taxe_pct / 100);
        assert_eq!(etat.tx, net);
        assert_eq!(etat.stock("robx_1"), 0.0);
        etat.tx = 10_000;
        etat.commandes.clear();
        let prix = acheter(d, &mut etat, "robx_1", 1.0, 10).unwrap();
        assert!(prix < neuf as i64);
        assert_eq!(etat.commandes.last().unwrap().compagnie, COMPAGNIE);
    }
}
