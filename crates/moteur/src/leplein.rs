//! LePlein (ex-Total, BIBLE §9.2, D644) : l'abonnement « plein automatique ». Tant qu'il court et
//! qu'un combustible est choisi, LePlein surveille la réserve de la colonie (la Centrale, et ce combustible à
//! l'Entrepôt ou à la Cuve) : sous `seuil_pct` de la capacité de la Centrale, il livre de quoi la remplir, par
//! cargo (un Quai occupé), sans frais de livraison. D1435 : la livraison va à l'Entrepôt ou à la Cuve ; c'est au
//! joueur de ravitailler sa Centrale. Il paie le combustible et la taxe de l'Imperium à la commande. Une seule livraison de LePlein à la fois.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::Donnees;
use crate::etat::{Commande, EtatBase};
use crate::types::{Combustible, IdBatiment};

/// L'identifiant interne de LePlein (l'ancien Total, D548).
pub const COMPAGNIE: &str = "total";

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesPlein {
    #[ts(type = "number")]
    pub contrat_tx: i64,
    pub contrat_jours: u32,
    /// Sous ce pourcentage de la capacité de la Centrale (réserve comprise, D1435), LePlein livre.
    pub seuil_pct: u32,
}

/// Prendre ou prolonger l'abonnement : la durée s'ajoute à la fin de celui en cours.
pub fn souscrire(d: &Donnees, etat: &mut EtatBase, maintenant: i64) -> Result<(), Refus> {
    let regles = &d.metropole.leplein;
    if etat.tutoriel < crate::etat::TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    crate::reseaux::renouvelable(
        d,
        etat,
        etat.contrats.get(COMPAGNIE).copied().unwrap_or(0),
        maintenant,
    )?;
    if etat.tx < regles.contrat_tx {
        return Err(Refus::TxInsuffisants);
    }
    etat.tx -= regles.contrat_tx;
    let fin = etat
        .contrats
        .get(COMPAGNIE)
        .copied()
        .unwrap_or(0)
        .max(maintenant);
    etat.contrats.insert(
        COMPAGNIE.to_string(),
        fin + i64::from(regles.contrat_jours) * 86_400,
    );
    verifier(d, etat, maintenant);
    Ok(())
}

/// Choisir le combustible du plein (aucun : on arrête de surveiller la Centrale).
pub fn choisir(
    d: &Donnees,
    etat: &mut EtatBase,
    combustible: Option<&str>,
    maintenant: i64,
) -> Result<(), Refus> {
    if let Some(c) = combustible {
        let vendu = d
            .articles_de(COMPAGNIE)
            .any(|a| a.objet == c && a.achat.is_some());
        if !vendu || !Combustible::TOUS.iter().any(|x| x.nom() == c) {
            return Err(Refus::PasEnVente);
        }
    }
    etat.plein = combustible.map(str::to_string);
    verifier(d, etat, maintenant);
    Ok(())
}

/// Vrai si LePlein surveille la Centrale à cet instant.
pub fn actif(etat: &EtatBase, instant: i64) -> bool {
    etat.plein.is_some() && etat.contrat_actif(COMPAGNIE, instant)
}

/// Fait le plein de la Centrale si son stock est passé sous le seuil. Rien si une livraison de
/// LePlein est déjà en route, si tous les Quais sont pris, ou si les TX manquent pour 1 kg.
pub fn verifier(d: &Donnees, etat: &mut EtatBase, instant: i64) {
    if !actif(etat, instant) {
        return;
    }
    if etat
        .commandes
        .iter()
        .any(|c| c.achat && c.compagnie == COMPAGNIE)
    {
        return;
    }
    let capacite = d
        .centrale
        .capacite_stock_kg(etat.niveau(IdBatiment::Centrale));
    let Some(objet) = etat.plein.clone() else {
        return;
    };
    let stock = etat.centrale.stock_total_kg() + etat.stock(&objet);
    if stock >= capacite * f64::from(d.metropole.leplein.seuil_pct) / 100.0 {
        return;
    }
    if etat.commandes.len() >= etat.quais(d) {
        return;
    }
    let Some(prix) = d
        .articles_de(COMPAGNIE)
        .find(|a| a.objet == objet)
        .and_then(|a| a.achat)
    else {
        return;
    };
    let ville = d.ville(&etat.metropole).unwrap_or_else(|| d.ville_proche());
    let prix_kg = prix * crate::actions::cours_du_jour(d, etat, &ville.id, &objet, instant);
    let cout = |q: f64| {
        let montant = crate::actions::prix_achat(q, prix_kg);
        (montant, crate::actions::taxe_combustible(d, etat, montant))
    };
    // De quoi remplir la Centrale, ou ce que la place et les TX permettent.
    let mut quantite = (capacite - stock)
        .min(crate::actions::place_libre_kg(d, etat, &objet))
        .floor();
    if quantite < 1.0 {
        return;
    }
    let (m, t) = cout(quantite);
    if m + t > etat.tx {
        quantite = (quantite * etat.tx as f64 / (m + t) as f64).floor();
    }
    while quantite >= 1.0 && {
        let (m, t) = cout(quantite);
        m + t > etat.tx
    } {
        quantite -= 1.0;
    }
    if quantite < 1.0 {
        return;
    }
    let (montant, taxe) = cout(quantite);
    etat.tx -= montant + taxe;
    crate::tresor::percevoir(etat, taxe);
    crate::transactions::relever(etat, instant, "plein_automatique", Some(&objet));
    let delai = ville.delai_s;
    etat.commandes.push(Commande {
        compagnie: COMPAGNIE.to_string(),
        objet: objet.clone(),
        quantite,
        brut_tx: montant,
        course_tx: 0,
        taxe_tx: taxe,
        net_tx: 0,
        decote_tx: 0,
        scripte: false,
        depart: instant,
        arrivee: instant + delai,
        achat: true,
        lignes: Vec::new(),
        plein: true,
    });
    crate::journal::noter(
        etat,
        instant,
        crate::journal::Evenement::PleinAutomatique { objet, quantite },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    #[test]
    fn le_plein_automatique_remplit_la_centrale() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tx = 5_000;
        etat.centrale.stock.clear();
        // Sans abonnement, choisir un combustible ne commande rien.
        choisir(d, &mut etat, Some("charbon"), 10).unwrap();
        assert!(etat.commandes.is_empty());
        assert_eq!(
            choisir(d, &mut etat, Some("minerai_brut"), 10),
            Err(Refus::PasEnVente)
        );
        souscrire(d, &mut etat, 10).unwrap();
        assert_eq!(etat.contrats[COMPAGNIE], 10 + 7 * 86_400);
        let commande = etat
            .commandes
            .iter()
            .find(|c| c.compagnie == COMPAGNIE)
            .expect("le plein est commandé");
        assert_eq!(commande.objet, "charbon");
        assert_eq!(commande.course_tx, 0);
        let capacite = d
            .centrale
            .capacite_stock_kg(etat.niveau(IdBatiment::Centrale));
        assert_eq!(commande.quantite, capacite.floor());
        // Une seule livraison à la fois.
        let avant = etat.commandes.len();
        verifier(d, &mut etat, 20);
        assert_eq!(etat.commandes.len(), avant);
        // Arrêter le plein.
        choisir(d, &mut etat, None, 30).unwrap();
        assert!(!actif(&etat, 30));
    }

    /// Le temps qui passe : LePlein regarde la Centrale toutes les heures.
    #[test]
    fn le_plein_se_declenche_pendant_l_absence() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.tx = 5_000;
        let capacite = d
            .centrale
            .capacite_stock_kg(etat.niveau(IdBatiment::Centrale));
        etat.centrale.stock.clear();
        etat.centrale.stock.insert(Combustible::TOUS[0], capacite);
        let t0 = etat.calcule_le;
        souscrire(d, &mut etat, t0).unwrap();
        choisir(d, &mut etat, Some("carburant"), t0).unwrap();
        assert!(etat.commandes.iter().all(|c| c.compagnie != COMPAGNIE));
        etat.centrale.stock.clear();
        crate::temps::avancer_avec(d, &mut etat, t0 + 2 * 3600);
        assert!(etat
            .journal
            .iter()
            .any(|n| matches!(n.quoi, crate::journal::Evenement::PleinAutomatique { .. })));
    }

    /// D1307 : le carburant acheté (à l'Enseigne de LePlein ou ailleurs) va à la Cuve de la base, même si la Centrale a de
    /// la place. D1435 : le plein automatique aussi, et le charbon à l'Entrepôt.
    #[test]
    fn le_carburant_achete_va_a_la_cuve() {
        let d = donnees();
        let mut etat = EtatBase::neuve(0);
        etat.centrale.stock.clear();
        let cargo = |plein: bool| Commande {
            compagnie: COMPAGNIE.to_string(),
            objet: "carburant".into(),
            quantite: 50.0,
            brut_tx: 0,
            course_tx: 0,
            taxe_tx: 0,
            net_tx: 0,
            decote_tx: 0,
            scripte: false,
            depart: 0,
            arrivee: 1,
            achat: true,
            lignes: Vec::new(),
            plein,
        };
        etat.commandes.push(cargo(false));
        assert_eq!(etat.cuve_attendue_kg(d), 50.0);
        etat.livrer(d, 1);
        assert_eq!(etat.stock("carburant"), 50.0);
        assert_eq!(etat.centrale.stock_de(Combustible::Carburant), 0.0);
        etat.commandes.push(cargo(true));
        assert_eq!(etat.cuve_attendue_kg(d), 50.0);
        etat.livrer(d, 2);
        assert_eq!(etat.stock("carburant"), 100.0);
        assert_eq!(etat.centrale.stock_total_kg(), 0.0);
        // Ce que la livraison a mis à la Cuve compte : LePlein ne recommande pas.
        etat.tx = 5_000;
        etat.contrats.insert(COMPAGNIE.into(), 1_000_000);
        etat.ajouter("charbon", 1e9);
        choisir(d, &mut etat, Some("charbon"), 3).unwrap();
        assert!(etat.commandes.is_empty());
    }
}
