//! Le Comptoir (BIBLE §8.4 et §9.2, D645) : des objets à prix fixe entre colons de la planète. Le
//! vendeur met en vente depuis l'Entrepôt (l'objet le quitte aussitôt), à un prix total d'au moins
//! 1 TX ; il peut retirer son annonce tant que personne ne l'a prise. L'acheteur paie à la commande
//! et reçoit l'objet par cargo, un Quai occupé, comme un achat aux compagnies ; le vendeur touche le
//! prix moins la taxe de l'Imperium, et moins la taxe des Superviseurs si le Parlement l'a votée (D807) :
//! celle-ci va au Trésor public de la planète. Les annonces sont gardées par le serveur.

use crate::actions::{self, Refus};
use crate::donnees::Donnees;
use crate::etat::{Commande, EtatBase, TUTO_LIBRE};

/// L'identifiant du Comptoir (les cargos de ses ventes).
pub const COMPAGNIE: &str = "comptoir";
/// Annonces d'un même colon en même temps.
pub const ANNONCES_MAX: usize = 20;

/// Le Comptoir est un marché surveillé (D664) : on n'y vend ni humains (ni l'équipage) ni contrebande
/// (les articles interdits du marché noir).
pub fn interdit(d: &Donnees, objet: &str) -> bool {
    crate::flottes::imperdable(d, objet)
        || d.marche_noir
            .articles
            .iter()
            .any(|a| a.prohibe && a.objet == objet)
}

/// La livraison d'un achat au Comptoir (D664) : la course de la Métropole favorite, moins les frais
/// de port de la ligue (Trader).
pub fn livraison(d: &Donnees, etat: &EtatBase) -> i64 {
    let ville = d.ville(&etat.metropole).unwrap_or_else(|| d.ville_proche());
    actions::frais_port(d, etat, ville.course_tx)
}

/// Met en vente : l'objet quitte l'Entrepôt.
pub fn mettre_en_vente(
    d: &Donnees,
    etat: &mut EtatBase,
    objet: &str,
    quantite: f64,
    prix_tx: i64,
) -> Result<(), Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    d.objet(objet).ok_or(Refus::PasEnVente)?;
    if interdit(d, objet) {
        return Err(Refus::InterditAuComptoir);
    }
    // D964 : des unités entières, le vrac en kg entiers, comme une vente aux compagnies ; les miettes qu'une vente à
    // Sellr laisse à l'Entrepôt ne se revendent pas ici.
    if !actions::quantite_valide(quantite) || quantite < 1.0 || quantite.fract() != 0.0 {
        return Err(Refus::QuantiteInvalide);
    }
    if !(1..=1_000_000_000).contains(&prix_tx) {
        return Err(Refus::DemandeInvalide);
    }
    actions::prendre(etat, objet, quantite)
}

/// Une annonce retirée : l'objet revient à l'Entrepôt.
pub fn reprendre(etat: &mut EtatBase, objet: &str, quantite: f64) {
    etat.ajouter(objet, quantite);
}

/// L'acheteur paie le prix et la livraison (D664) ; l'objet arrive par cargo, depuis sa Métropole
/// favorite.
pub fn acheter(
    d: &Donnees,
    etat: &mut EtatBase,
    objet: &str,
    quantite: f64,
    prix_tx: i64,
    instant: i64,
) -> Result<(), Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    let fiche = d.objet(objet).ok_or(Refus::PasEnVente)?;
    let course_tx = livraison(d, etat);
    if etat.tx < prix_tx + course_tx {
        return Err(Refus::TxInsuffisants);
    }
    if etat.commandes.len() >= etat.quais(d) {
        return Err(Refus::QuaisOccupes);
    }
    // D1307 : un liquide prend place à la Cuve, le reste à l'Entrepôt.
    actions::place_commande(d, etat, &[(objet, quantite * fiche.poids_kg)])?;
    etat.tx -= prix_tx + course_tx;
    let ville = d.ville(&etat.metropole).unwrap_or_else(|| d.ville_proche());
    etat.commandes.push(Commande {
        compagnie: COMPAGNIE.to_string(),
        objet: objet.to_string(),
        quantite,
        brut_tx: prix_tx,
        course_tx,
        taxe_tx: 0,
        net_tx: 0,
        decote_tx: 0,
        scripte: false,
        depart: instant,
        arrivee: instant + ville.delai_s,
        achat: true,
        plein: false,
        lignes: Vec::new(),
    });
    Ok(())
}

/// La taxe des Superviseurs sur une vente (D807, maquette L-12) : la loi de la planète, en pour mille,
/// arrondie à la baisse (une petite vente peut n'en rien payer).
pub fn taxe_superviseurs(etat: &EtatBase, prix_tx: i64) -> i64 {
    let pm = crate::parlement::lois_de(etat, &etat.planete).taxe_superviseurs_pm;
    prix_tx * i64::from(pm) / 1000
}

/// Le vendeur touche le prix moins la taxe de l'Imperium et celle des Superviseurs (toutes deux au Trésor public) ;
/// le Canal Radio le prévient.
pub fn encaisser(
    d: &Donnees,
    etat: &mut EtatBase,
    objet: &str,
    quantite: f64,
    prix_tx: i64,
    acheteur: &str,
    instant: i64,
) -> i64 {
    let superviseurs = taxe_superviseurs(etat, prix_tx);
    let taxe = prix_tx * d.metropole.regles.taxe_pct / 100;
    let net_tx = prix_tx - taxe - superviseurs;
    // D985 : une part de la vente rembourse les prêts.
    etat.tx += crate::prets::sur_vente(d, etat, net_tx, instant);
    crate::transactions::relever(etat, instant, "vente", Some(objet));
    let planete = etat.planete.clone();
    crate::parlement::verser(etat, &planete, superviseurs + taxe);
    crate::journal::noter(
        etat,
        instant,
        crate::journal::Evenement::VenteComptoir {
            objet: objet.to_string(),
            quantite,
            net_tx,
            acheteur: acheteur.to_string(),
        },
    );
    net_tx
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;

    #[test]
    fn une_annonce_passe_du_vendeur_a_l_acheteur() {
        let d = donnees();
        let mut vendeur = EtatBase::neuve(0);
        let mut acheteur = EtatBase::neuve(0);
        vendeur.ajouter("plaque", 40.0);
        assert_eq!(
            mettre_en_vente(d, &mut vendeur, "plaque", 41.0, 100),
            Err(Refus::ObjetAbsent)
        );
        assert_eq!(
            mettre_en_vente(d, &mut vendeur, "plaque", 40.0, 0),
            Err(Refus::DemandeInvalide)
        );
        assert_eq!(
            mettre_en_vente(d, &mut vendeur, "plaque", 2.5, 100),
            Err(Refus::QuantiteInvalide)
        );
        mettre_en_vente(d, &mut vendeur, "plaque", 40.0, 100).unwrap();
        assert_eq!(vendeur.stock("plaque"), 0.0);
        acheteur.tx = 1_000;
        acheteur.commandes.clear();
        acheter(d, &mut acheteur, "plaque", 40.0, 100, 10).unwrap();
        let course = livraison(d, &acheteur);
        assert!(course > 0);
        assert_eq!(acheteur.tx, 900 - course);
        assert_eq!(acheteur.commandes.last().unwrap().course_tx, course);
        assert_eq!(acheteur.commandes.last().unwrap().compagnie, COMPAGNIE);
        let tx = vendeur.tx;
        let net = encaisser(
            d,
            &mut vendeur,
            "plaque",
            40.0,
            100,
            "Avant-poste de Varek",
            10,
        );
        assert_eq!(net, 100 - 100 * d.metropole.regles.taxe_pct / 100);
        assert_eq!(vendeur.tx, tx + net);
        // Retirer une annonce rend l'objet.
        reprendre(&mut vendeur, "plaque", 3.0);
        assert_eq!(vendeur.stock("plaque"), 3.0);
        // Ni humains ni contrebande (D664).
        vendeur.ajouter("aliarium", 10.0);
        assert_eq!(
            mettre_en_vente(d, &mut vendeur, "aliarium", 10.0, 100),
            Err(Refus::InterditAuComptoir)
        );
        assert_eq!(vendeur.stock("aliarium"), 10.0);
        assert!(interdit(d, "graham") && interdit(d, "humain") && !interdit(d, "plaque"));
    }

    /// D964 : les miettes qu'une vente à Sellr laisse à l'Entrepôt (moins d'1 kg) ne se revendent pas au Comptoir.
    #[test]
    fn le_vrac_se_vend_en_kg_entiers() {
        let d = donnees();
        let mut vendeur = EtatBase::neuve(0);
        vendeur.tutoriel = crate::etat::TUTO_LIBRE;
        vendeur.ajouter("minerai_brut", 0.6);
        assert_eq!(
            mettre_en_vente(d, &mut vendeur, "minerai_brut", 0.6, 10),
            Err(Refus::QuantiteInvalide)
        );
        vendeur.ajouter("minerai_brut", 2.0);
        assert_eq!(
            mettre_en_vente(d, &mut vendeur, "minerai_brut", 1.5, 10),
            Err(Refus::QuantiteInvalide)
        );
        mettre_en_vente(d, &mut vendeur, "minerai_brut", 2.0, 10).unwrap();
        assert!((vendeur.stock("minerai_brut") - 0.6).abs() < 1e-9);
    }

    #[test]
    fn la_taxe_des_superviseurs_va_au_tresor() {
        let d = donnees();
        let mut vendeur = EtatBase::neuve(0);
        let planete = vendeur.planete.clone();
        vendeur.lois.insert(
            planete.clone(),
            crate::parlement::Lois {
                taxe_superviseurs_pm: 5,
                ..Default::default()
            },
        );
        let tx = vendeur.tx;
        let net = encaisser(d, &mut vendeur, "plaque", 40.0, 1_000, "Varek", 10);
        assert_eq!(net, 1_000 - 10 * d.metropole.regles.taxe_pct - 5);
        assert_eq!(vendeur.tx, tx + net);
        // D2034 : avec la taxe de l'Imperium.
        let recu = 10 * d.metropole.regles.taxe_pct + 5;
        assert_eq!(vendeur.taxes_tresor.get(&planete), Some(&recu));
        // Une petite vente n'en paie rien.
        assert_eq!(taxe_superviseurs(&vendeur, 150), 0);
    }
}
