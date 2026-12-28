//! La Centrale : équipements, combustibles, eau : une fonction par action, appelée par `appliquer` (`actions.rs`).

use super::*;

/// `Action::PoserEquipement`.
pub(super) fn poser_equipement(
    d: &Donnees,
    etat: &mut EtatBase,
    ligne: &usize,
    piece: &Piece,
    place: &usize,
    generation: &u8,
    maintenant: i64,
) -> Result<(), Refus> {
    let niveau = etat.niveau(IdBatiment::Centrale);
    if *generation as usize >= d.centrale.generations.len() {
        return Err(Refus::DemandeInvalide);
    }
    if *generation > d.centrale.generation_max(niveau) {
        return Err(Refus::GenerationTropHaute);
    }
    if *place >= d.centrale.emplacements_etage(niveau) {
        return Err(Refus::EmplacementInconnu);
    }
    ligne_libre(etat, *ligne, maintenant)?;
    prendre(etat, &objet_equipement(*piece, *generation), 1.0)?;
    let ligne = ligne_libre(etat, *ligne, maintenant)?;
    ligne.fin_installation = maintenant + d.centrale.installation_s;
    let etage = ligne.etage_mut(*piece);
    if etage.len() <= *place {
        etage.resize(*place + 1, None);
    }
    let ancien = etage[*place].replace(*generation);
    if let Some(ancien) = ancien {
        etat.ajouter(&objet_equipement(*piece, ancien), 1.0);
    }
    Ok(())
}

/// `Action::RetirerEquipement`.
pub(super) fn retirer_equipement(
    d: &Donnees,
    etat: &mut EtatBase,
    ligne: &usize,
    piece: &Piece,
    place: &usize,
    maintenant: i64,
) -> Result<(), Refus> {
    let ligne = ligne_libre(etat, *ligne, maintenant)?;
    let etage = ligne.etage_mut(*piece);
    let ancien = etage
        .get_mut(*place)
        .and_then(Option::take)
        .ok_or(Refus::EmplacementVide)?;
    while etage.last() == Some(&None) {
        etage.pop();
    }
    ligne.fin_installation = maintenant + d.centrale.installation_s;
    etat.ajouter(&objet_equipement(*piece, ancien), 1.0);
    Ok(())
}

/// `Action::AjouterCombustible`.
pub(super) fn ajouter_combustible(
    d: &Donnees,
    etat: &mut EtatBase,
    combustible: &Combustible,
    kg: &f64,
) -> Result<(), Refus> {
    if !quantite_valide(*kg) {
        return Err(Refus::QuantiteInvalide);
    }
    let capacite = d
        .centrale
        .capacite_stock_kg(etat.niveau(IdBatiment::Centrale));
    let place =
        capacite * (1.0 + d.batiments.regles.surcharge_blocage) - etat.centrale.stock_total_kg();
    if place <= EPSILON {
        return Err(Refus::StockPlein);
    }
    let en_stock = etat.stock(combustible.nom());
    if en_stock <= EPSILON {
        return Err(Refus::ObjetAbsent);
    }
    let quantite = kg.min(en_stock).min(place);
    etat.ajouter(combustible.nom(), -quantite);
    *etat.centrale.stock.entry(*combustible).or_insert(0.0) += quantite;
    Ok(())
}

/// `Action::ReglerPuissance`.
pub(super) fn regler_puissance(
    d: &Donnees,
    etat: &mut EtatBase,
    mode: &Mode,
    charge_pct: &u32,
    maintenant: i64,
) -> Result<(), Refus> {
    if *charge_pct > d.centrale.charge_max_pct {
        return Err(Refus::DemandeInvalide);
    }
    if maintenant < etat.centrale.fin_verrou {
        return Err(Refus::ReglageVerrouille);
    }
    if *mode == Mode::Auto && !etat.centrale.a_outil(Outil::Regulateur) {
        return Err(Refus::RegulateurRequis);
    }
    etat.centrale.mode = *mode;
    if *mode == Mode::Manuel {
        etat.centrale.charge_pct = *charge_pct;
    }
    etat.centrale.fin_verrou = maintenant + d.centrale.verrou_s;
    if etat.tutoriel == TUTO_REGLER_CHARGE {
        etat.tutoriel = TUTO_OUVRIR_ANNONCES;
    }
    Ok(())
}

/// `Action::ChoisirNappe`.
pub(super) fn choisir_nappe(
    d: &Donnees,
    etat: &mut EtatBase,
    ligne: &usize,
    nappe: &u8,
    maintenant: i64,
) -> Result<(), Refus> {
    let fiche = d
        .centrale
        .nappes
        .get(*nappe as usize)
        .ok_or(Refus::DemandeInvalide)?;
    // D988 : une nappe profonde attend sa recherche.
    if !crate::recherches::faite(etat, fiche.recherche.as_deref()) {
        return Err(Refus::RechercheRequise);
    }
    let l = etat
        .centrale
        .lignes
        .get_mut(*ligne)
        .ok_or(Refus::EmplacementInconnu)?;
    if l.nappe == *nappe {
        return Ok(());
    }
    // D917 : un délai avant de pouvoir changer de nouveau de nappe.
    if maintenant < l.nappe_fin {
        return Err(Refus::ReglageVerrouille);
    }
    l.nappe = *nappe;
    l.nappe_fin = maintenant + d.centrale.delai_nappe_s;
    Ok(())
}

/// `Action::CouperAbonnementEau`.
pub(super) fn couper_abonnement_eau(
    d: &Donnees,
    etat: &mut EtatBase,
    ligne: &usize,
    coupe: &bool,
    maintenant: i64,
) -> Result<(), Refus> {
    let l = etat
        .centrale
        .lignes
        .get_mut(*ligne)
        .ok_or(Refus::EmplacementInconnu)?;
    if l.abo_eau_coupe == *coupe {
        return Ok(());
    }
    // D932 (Q-K142) : Activé / Désactivé bloque l'abonnement eau de la ligne comme un changement de part.
    if maintenant < l.abo_eau_fin {
        return Err(Refus::ReglageVerrouille);
    }
    l.abo_eau_coupe = *coupe;
    l.abo_eau_fin = maintenant + d.centrale.delai_abonnement_s;
    Ok(())
}

/// `Action::ReparerCentrale`.
pub(super) fn reparer_centrale(d: &Donnees, etat: &mut EtatBase) -> Result<(), Refus> {
    let centrale = etat
        .batiments
        .get(&IdBatiment::Centrale)
        .ok_or(Refus::DemandeInvalide)?;
    let manque = (100.0 - centrale.integrite).ceil().max(0.0) as i64;
    if manque == 0 {
        return Err(Refus::RienAReparer);
    }
    let prix = manque * d.centrale.reparation_tx_par_pct;
    if etat.tx < prix {
        return Err(Refus::TxInsuffisants);
    }
    etat.tx -= prix;
    if let Some(centrale) = etat.batiments.get_mut(&IdBatiment::Centrale) {
        centrale.integrite = 100.0;
    }
    Ok(())
}

/// `Action::Charger`.
pub(super) fn charger(
    d: &Donnees,
    etat: &mut EtatBase,
    batiment: &IdBatiment,
    objet: &str,
    quantite: &f64,
) -> Result<(), Refus> {
    if !etat.connecte(*batiment) {
        return Err(Refus::DemandeInvalide);
    }
    if !accepte(d, *batiment, objet) {
        return Err(Refus::ObjetRefuse);
    }
    if *batiment == IdBatiment::LanceMissiles
        && !crate::missiles::colonie::a_sa_ligue(d, etat, objet)
    {
        return Err(Refus::LigueRequise);
    }
    if !demande(d, etat, *batiment, objet) {
        return Err(Refus::PlanRequis);
    }
    let fiche = d.objet(objet).ok_or(Refus::ObjetAbsent)?;
    if !quantite_valide(*quantite) || (!fiche.vrac && quantite.fract() != 0.0) {
        return Err(Refus::QuantiteInvalide);
    }
    // Pas plus que ce que le stockage du bâtiment accepte (D546).
    let place = stockage::place_kg(d, etat, *batiment);
    let mut combien = quantite.min(etat.stock(objet));
    if fiche.poids_kg > 0.0 {
        combien = combien.min(place / fiche.poids_kg);
    }
    if !fiche.vrac {
        combien = (combien + EPSILON).floor();
    }
    if combien <= EPSILON {
        return Err(if etat.stock(objet) <= EPSILON {
            Refus::ObjetAbsent
        } else {
            Refus::StockagePlein
        });
    }
    etat.ajouter(objet, -combien);
    etat.ajouter(&cle_dans(*batiment, objet), combien);
    if *batiment == IdBatiment::Raffinerie {
        // D1100 : une matière qui n'était plus chargée prend la fin de la file.
        let file = file_raffinerie(d, etat);
        etat.raffinerie.ordre.retain(|o| file.contains(o));
        if !etat.raffinerie.ordre.iter().any(|o| o == objet) {
            etat.raffinerie.ordre.push(objet.to_string());
        }
    }
    Ok(())
}
