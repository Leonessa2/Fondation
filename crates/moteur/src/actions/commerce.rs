//! Le commerce : achats, ventes, contrats, ordres : une fonction par action, appelée par `appliquer` (`actions.rs`).

use super::*;

/// `Action::Acheter`.
pub(super) fn acheter(
    d: &Donnees,
    etat: &mut EtatBase,
    objet: &str,
    quantite: &f64,
    ville: &Option<String>,
    maintenant: i64,
) -> Result<(), Refus> {
    let fiche = d.objet(objet).ok_or(Refus::PasEnVente)?;
    let article = d.article_achat(objet).ok_or(Refus::PasEnVente)?;
    let prix = article.achat.ok_or(Refus::PasEnVente)?;
    if !article.ouvert_a(etat.ligue) {
        return Err(Refus::ReserveLigue);
    }
    if !quantite_valide(*quantite) || (!fiche.vrac && quantite.fract() != 0.0) {
        return Err(Refus::QuantiteInvalide);
    }
    // Les combustibles se font livrer : un camion à payer (D544), moins cher pour un Trader.
    let livraison = if fiche.categorie == "combustible" {
        frais_port(d, etat, d.metropole.regles.livraison_tx)
    } else {
        0
    };
    // Le cargo part de la Métropole où l'on achète (la favorite par défaut) : les enseignes
    // sont les mêmes partout, au cours du jour de la ville (D582).
    let ville = ville
        .as_deref()
        .or(Some(etat.metropole.as_str()))
        .and_then(|v| d.ville(v))
        .unwrap_or_else(|| d.ville_proche());
    let montant = prix_achat(
        *quantite,
        prix * cours_du_jour(d, etat, &ville.id, objet, maintenant),
    );
    let taxe = if fiche.categorie == "combustible" {
        taxe_combustible(d, etat, montant)
    } else {
        0
    };
    let cout = montant + taxe + livraison;
    if etat.tx < cout {
        return Err(Refus::TxInsuffisants);
    }
    // D553 : la marchandise arrive par cargo, un Quai occupé ; on lui garde sa place.
    if etat.commandes.len() >= etat.quais(d) {
        return Err(Refus::QuaisOccupes);
    }
    // D1338 : une unité terrane se forme avec les recrues de la Caserne.
    let recrues = if crate::caserne::demande_recrues(d, objet) {
        quantite * crate::caserne::par_unite(d)
    } else {
        0.0
    };
    if crate::caserne::recrues(etat) < recrues - EPSILON {
        return Err(Refus::RecruesManquantes);
    }
    place_commande(d, etat, &[(objet, quantite * fiche.poids_kg)])?;
    if recrues > 0.0 {
        etat.ajouter(&crate::caserne::cle(), -recrues);
    }
    etat.tx -= cout;
    crate::tresor::percevoir(etat, taxe);
    let delai = if etat.tutoriel < TUTO_LIBRE {
        ville.delai_tutoriel_s
    } else {
        ville.delai_s
    };
    etat.commandes.push(Commande {
        compagnie: article.compagnie.clone(),
        objet: objet.to_string(),
        quantite: *quantite,
        brut_tx: montant,
        course_tx: livraison,
        taxe_tx: taxe,
        net_tx: 0,
        decote_tx: 0,
        scripte: false,
        depart: maintenant,
        arrivee: maintenant + delai,
        achat: true,
        plein: false,
        lignes: Vec::new(),
    });
    Ok(())
}

/// `Action::SouscrireContrat`.
pub(super) fn souscrire_contrat(
    d: &Donnees,
    etat: &mut EtatBase,
    compagnie: &str,
    maintenant: i64,
) -> Result<(), Refus> {
    let ville = d
        .metropole
        .villes
        .iter()
        .find(|v| v.acheteur == compagnie)
        .ok_or(Refus::DemandeInvalide)?;
    abonnement_permis(etat, etat.contrat_actif(compagnie, maintenant))?;
    crate::reseaux::renouvelable(
        d,
        etat,
        etat.contrats.get(compagnie).copied().unwrap_or(0),
        maintenant,
    )?;
    if etat.tx < ville.contrat_tx {
        return Err(Refus::TxInsuffisants);
    }
    etat.tx -= ville.contrat_tx;
    // Prolonger ajoute la durée à la fin du contrat en cours.
    let fin = etat
        .contrats
        .get(compagnie)
        .copied()
        .unwrap_or(0)
        .max(maintenant);
    etat.contrats.insert(
        compagnie.to_string(),
        fin + i64::from(ville.contrat_jours) * 86_400,
    );
    Ok(())
}

/// `Action::Vendre`.
pub(super) fn vendre(
    d: &Donnees,
    etat: &mut EtatBase,
    objet: &str,
    quantite: &f64,
    compagnie: &str,
    maintenant: i64,
) -> Result<(), Refus> {
    let article = Materiau {
        objet: objet.to_string(),
        quantite: *quantite,
    };
    super::vendre(
        d,
        etat,
        compagnie,
        std::slice::from_ref(&article),
        maintenant,
    )
}
