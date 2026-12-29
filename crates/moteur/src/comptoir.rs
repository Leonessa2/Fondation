//! Le Comptoir (BIBLE §8.4 et §9.2, D645) : des objets à prix fixe entre colons de la planète. Le
//! vendeur met en vente depuis l'Entrepôt (l'objet le quitte aussitôt), à un prix total d'au moins
//! 1 TX, entre 0,2 et 5 fois ce que vaut l'objet ; il peut retirer son annonce tant que personne ne l'a prise. L'acheteur paie à la commande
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

/// Ce que vaut l'objet, au moins et au plus : à la vente et neuf. Sans prix nulle part : ses matières, s'il se monte à
/// l'Assembleuse, sinon son poids (1 TX le kilo, et 100 TX au moins pour ce qui se compte à l'unité).
fn valeurs(d: &Donnees, objet: &str) -> Option<(f64, f64)> {
    let vente = Some(d.valeur_ou_vente(objet)).filter(|v| *v > 0.0);
    let neuf = crate::recyclage::prix_neuf(d, objet).filter(|v| *v > 0.0);
    if let Some(v) = vente.or(neuf) {
        let n = neuf.unwrap_or(v);
        return Some((v.min(n), v.max(n)));
    }
    let recettes = &d.production.assembleuse.recettes;
    if let Some(r) = recettes.iter().find(|r| r.sortie == objet) {
        let mut total = (0.0, 0.0);
        for e in &r.entrees {
            let (bas, haut) = valeurs(d, &e.objet)?;
            total.0 += bas * e.quantite / r.quantite;
            total.1 += haut * e.quantite / r.quantite;
        }
        return Some(total);
    }
    let fiche = d.objet(objet)?;
    let v = if fiche.vrac {
        1.0
    } else {
        fiche.poids_kg.max(100.0)
    };
    Some((v, v))
}

/// Le prix total le plus bas et le plus haut qu'on peut demander pour cette quantité, autour de ce que vaut l'objet.
pub fn bornes(d: &Donnees, objet: &str, quantite: f64) -> Option<(i64, i64)> {
    let (bas, haut) = valeurs(d, objet)?;
    let [min, max] = d.metropole.regles.comptoir_prix;
    let min = ((bas * min * quantite - 1e-9).ceil() as i64).max(1);
    let max = (haut * max * quantite + 1e-9).floor() as i64;
    Some((min, max.max(min)))
}

/// D2054 : les mêmes bornes pour une unité (un kilo de vrac), dans une monnaie dont une unité vaut `1 / cours` TX : l'étal d'une station.
pub fn bornes_unite(d: &Donnees, objet: &str, cours: f64) -> Option<(f64, f64)> {
    let (bas, haut) = valeurs(d, objet)?;
    let [min, max] = d.metropole.regles.comptoir_prix;
    let min = ((bas * min * cours * 100.0 - 1e-6).ceil() / 100.0).max(0.01);
    let max = (haut * max * cours * 100.0 + 1e-6).floor() / 100.0;
    Some((min, max.max(min)))
}

/// D2055 : ce que vaut une unité, au plus bas (TX) ; ce qui n'a de prix nulle part se compte à son poids.
pub fn valeur(d: &Donnees, objet: &str) -> f64 {
    valeurs(d, objet).map_or(0.0, |(bas, _)| bas)
}

/// D2055 : le prix honnête le plus proche de celui demandé, entre ce qu'on tire de l'objet et ce qu'il coûte neuf.
pub fn prix_juste(d: &Donnees, objet: &str, quantite: f64, prix_tx: f64) -> f64 {
    valeurs(d, objet).map_or(prix_tx, |(bas, haut)| {
        prix_tx.clamp(bas * quantite, haut * quantite)
    })
}

fn verifier_prix(d: &Donnees, objet: &str, quantite: f64, prix_tx: i64) -> Result<(), Refus> {
    let (min, max) = bornes(d, objet, quantite).ok_or(Refus::PasEnVente)?;
    if (min..=max).contains(&prix_tx) {
        Ok(())
    } else {
        Err(Refus::PrixHorsBornes)
    }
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
    verifier_prix(d, objet, quantite, prix_tx)?;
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
    // Une annonce d'avant les bornes ne s'achète plus : son vendeur la retire.
    verifier_prix(d, objet, quantite, prix_tx)?;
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
            mettre_en_vente(d, &mut vendeur, "plaque", 41.0, 4_000),
            Err(Refus::ObjetAbsent)
        );
        assert_eq!(
            mettre_en_vente(d, &mut vendeur, "plaque", 40.0, 0),
            Err(Refus::PrixHorsBornes)
        );
        assert_eq!(
            mettre_en_vente(d, &mut vendeur, "plaque", 2.5, 250),
            Err(Refus::QuantiteInvalide)
        );
        mettre_en_vente(d, &mut vendeur, "plaque", 40.0, 4_000).unwrap();
        assert_eq!(vendeur.stock("plaque"), 0.0);
        acheteur.tx = 10_000;
        acheteur.commandes.clear();
        acheter(d, &mut acheteur, "plaque", 40.0, 4_000, 10).unwrap();
        let course = livraison(d, &acheteur);
        assert!(course > 0);
        assert_eq!(acheteur.tx, 6_000 - course);
        assert_eq!(acheteur.commandes.last().unwrap().course_tx, course);
        assert_eq!(acheteur.commandes.last().unwrap().compagnie, COMPAGNIE);
        let tx = vendeur.tx;
        let net = encaisser(
            d,
            &mut vendeur,
            "plaque",
            40.0,
            4_000,
            "Avant-poste de Varek",
            10,
        );
        assert_eq!(net, 4_000 - 4_000 * d.metropole.regles.taxe_pct / 100);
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

    /// Un second compte n'enrichit pas le premier : ni objet donné, ni prix de fou.
    #[test]
    fn le_prix_suit_ce_que_vaut_l_objet() {
        let d = donnees();
        let mut vendeur = EtatBase::neuve(0);
        vendeur.ajouter("plaque", 40.0);
        let (min, max) = bornes(d, "plaque", 40.0).unwrap();
        assert!(
            100 < min && min < 4_000 && 4_000 < max && max < 100_000,
            "{min} {max}"
        );
        for prix in [min - 1, max + 1, 1_000_000_000] {
            assert_eq!(
                mettre_en_vente(d, &mut vendeur, "plaque", 40.0, prix),
                Err(Refus::PrixHorsBornes)
            );
        }
        assert_eq!(vendeur.stock("plaque"), 40.0);
        let mut acheteur = EtatBase::neuve(0);
        acheteur.tx = 2_000_000_000;
        assert_eq!(
            acheter(d, &mut acheteur, "plaque", 40.0, 1_000_000_000, 10),
            Err(Refus::PrixHorsBornes),
            "une vieille annonce"
        );
        mettre_en_vente(d, &mut vendeur, "plaque", 40.0, max).unwrap();
        // Ce qui n'a de prix nulle part se vend encore ; un missile vaut ses matières.
        for o in d.objets.objets.iter().filter(|o| !interdit(d, &o.id)) {
            let (min, max) = bornes(d, &o.id, 1.0).unwrap();
            assert!(min <= max, "{}", o.id);
        }
        assert_eq!(bornes(d, "fraises", 10.0), Some((2, 50)));
        let (min, max) = bornes(d, "missile_assaut_1", 1.0).unwrap();
        assert!(min > 20 && max > 500, "{min} {max}");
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
        mettre_en_vente(d, &mut vendeur, "minerai_brut", 2.0, 1).unwrap();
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
