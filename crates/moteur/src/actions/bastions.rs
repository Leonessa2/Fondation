//! Les bastions : ravitailler, déposer, nettoyer : une fonction par action, appelée par `appliquer` (`actions.rs`).

use super::*;

/// `Action::RavitaillerBastion`.
pub(super) fn ravitailler_bastion(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
    bastion: &usize,
    maintenant: i64,
) -> Result<(), Refus> {
    let fiche = d
        .carte
        .bastions
        .get(*bastion)
        .ok_or(Refus::DemandeInvalide)?;
    let lieu = fiche.point;
    if !flotte_arretee(etat, *flotte)?.est_a(d, lieu) {
        return Err(Refus::PasSurPlace);
    }
    crate::front::livrer(
        d,
        etat,
        *flotte,
        *bastion,
        crate::front::Voie::Moi,
        lieu,
        maintenant,
    )
}

/// `Action::DeposerBastion`.
pub(super) fn deposer_bastion(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
    bastion: &usize,
    maintenant: i64,
) -> Result<(), Refus> {
    if d.carte.bastions.get(*bastion).is_none() {
        return Err(Refus::DemandeInvalide);
    }
    let choisie = flotte_arretee(etat, *flotte)?;
    let ici = d
        .carte
        .superviseurs
        .iter()
        .copied()
        .find(|&s| choisie.est_a(d, s))
        .ok_or(Refus::PasSurPlace)?;
    crate::front::livrer(
        d,
        etat,
        *flotte,
        *bastion,
        crate::front::Voie::Superviseur,
        ici,
        maintenant,
    )
}

/// `Action::AllerRavitailler`.
pub(super) fn aller_ravitailler(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
    bastion: &usize,
    voie: &crate::front::Voie,
    maintenant: i64,
) -> Result<(), Refus> {
    let choisie = etat.flottes.get(*flotte).ok_or(Refus::DemandeInvalide)?;
    if choisie.vaisseaux.is_empty() {
        return Err(Refus::EmplacementVide);
    }
    if choisie.saut.is_some() {
        return Err(Refus::FlotteEnRoute);
    }
    let porte = ["munitions_normale", "carburant", "plaque"]
        .iter()
        .any(|o| choisie.soute.get(*o).is_some_and(|&n| n > 0.0));
    if !porte {
        return Err(Refus::ObjetAbsent);
    }
    // D1436 : seulement le carburant de son retour : rien à livrer.
    let reserve = crate::front::reserve_retour(d, d.front.bastion(*bastion), choisie);
    if ["munitions_normale", "plaque"]
        .iter()
        .all(|o| choisie.soute.get(*o).is_none_or(|&n| n <= 0.0))
        && choisie.soute.get("carburant").copied().unwrap_or(0.0) <= reserve
    {
        return Err(Refus::ReserveRetour);
    }
    choisie.depart_possible(d)?;
    if choisie
        .prise_par_la_maree(d, etat.tutoriel, &etat.ruptures, maintenant)
        .is_some()
    {
        return Err(Refus::PriseParLaMaree);
    }
    let depuis = choisie.position_a(maintenant);
    let but =
        crate::front::destination(d, depuis, *bastion, *voie).ok_or(Refus::DemandeInvalide)?;
    let mut trajet = flottes::trajet_ou_refus(d, etat, *flotte, but, maintenant)?;
    trajet.front = Some(crate::flottes::MissionFront {
        bastion: *bastion,
        voie: *voie,
        nettoyer: false,
    });
    etat.flottes[*flotte].partir(trajet, maintenant);
    Ok(())
}

/// `Action::NettoyerBastion`.
pub(super) fn nettoyer_bastion(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
    bastion: &usize,
    maintenant: i64,
) -> Result<(), Refus> {
    let lieu = d
        .carte
        .bastions
        .get(*bastion)
        .ok_or(Refus::DemandeInvalide)?
        .point;
    if !flotte_arretee(etat, *flotte)?.est_a(d, lieu) {
        return Err(Refus::PasSurPlace);
    }
    crate::front::nettoyer(d, etat, *flotte, *bastion, maintenant)
}

/// `Action::AllerNettoyer`.
pub(super) fn aller_nettoyer(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
    bastion: &usize,
    maintenant: i64,
) -> Result<(), Refus> {
    let lieu = d
        .carte
        .bastions
        .get(*bastion)
        .ok_or(Refus::DemandeInvalide)?
        .point;
    if !crate::front::connu(d, etat, *bastion, maintenant).infecte() {
        return Err(Refus::BastionSain);
    }
    let choisie = etat.flottes.get(*flotte).ok_or(Refus::DemandeInvalide)?;
    if choisie.saut.is_some() {
        return Err(Refus::FlotteEnRoute);
    }
    crate::combat::prete_a_tirer(d, choisie)?;
    choisie.depart_possible(d)?;
    if choisie
        .prise_par_la_maree(d, etat.tutoriel, &etat.ruptures, maintenant)
        .is_some()
    {
        return Err(Refus::PriseParLaMaree);
    }
    let mut trajet = flottes::trajet_ou_refus(d, etat, *flotte, lieu, maintenant)?;
    trajet.front = Some(crate::flottes::MissionFront {
        bastion: *bastion,
        voie: crate::front::Voie::Moi,
        nettoyer: true,
    });
    etat.flottes[*flotte].partir(trajet, maintenant);
    Ok(())
}
