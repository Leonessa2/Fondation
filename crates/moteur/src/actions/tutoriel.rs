//! La prise en main et les missions : une fonction par action, appelée par `appliquer` (`actions.rs`).

use super::*;

/// `Action::PasserTutoriel`.
pub(super) fn passer_tutoriel(
    d: &Donnees,
    etat: &mut EtatBase,
    maintenant: i64,
) -> Result<(), Refus> {
    // L'IA s'installe d'office si le joueur ne l'avait pas encore transférée.
    if etat.tutoriel == TUTO_TRANSFERER_IA {
        etat.ajouter("hexatag", -1.0);
        etat.installer_ia(d);
    }
    if etat.tutoriel < TUTO_REVENDRE {
        etat.metropole = d.ville_proche().id.clone();
    }
    etat.livrer_scriptes(d);
    let etape = etat.tutoriel;
    // Et le joueur a ce que la suite lui aurait donné (D544).
    if etat.tutoriel <= TUTO_ACTIVER_SPATIOPORT {
        donner_buggy(d, etat);
    }
    if etat.tutoriel <= TUTO_RELANCER_PERIMETRE {
        etat.ajouter(crate::armes::VIEUX_STOCK, d.depart.arrivee.tourelles);
        etat.ajouter(
            &cle_dans(IdBatiment::Perimetre, "munitions_magique"),
            d.depart.arrivee.munitions_magique_kg,
        );
    }
    etat.horde = None;
    for trajet in etat.flottes.iter_mut().filter_map(|f| f.trajet.as_mut()) {
        trajet.barrage = None;
    }
    etat.recycleur.auto = true;
    etat.tutoriel = TUTO_FINI;
    if etape < TUTO_LIBRE {
        finir_d_office(d, etat, maintenant);
    }
    Ok(())
}

/// `Action::Visiter`.
pub(super) fn visiter(d: &Donnees, etat: &mut EtatBase, lieu: &LieuVisite) -> Result<(), Refus> {
    // Sans effet hors de l'étape qui l'attend : ouvrir une page n'est jamais une faute.
    let suite = match (etat.tutoriel, lieu) {
        (TUTO_OUVRIR_CENTRALE, LieuVisite::Centrale) => Some(TUTO_ALLUMER_CENTRALE),
        (TUTO_OUVRIR_ENTREPOT, LieuVisite::Entrepot) => Some(TUTO_OUVRIR_METROPOLE),
        (TUTO_OUVRIR_METROPOLE, LieuVisite::Metropole) => Some(TUTO_VENDRE_MINERAI),
        (TUTO_OUVRIR_RADIO, LieuVisite::Radio) => Some(TUTO_FERMER_RADIO),
        // D1345 : l’IA montre le Canal Radio sans le faire ouvrir ; « Compris » vaut le canal refermé.
        (TUTO_OUVRIR_RADIO | TUTO_FERMER_RADIO, LieuVisite::RadioFermee) => {
            // Le cargo de l'acheteur se pose à ce moment-là.
            etat.livrer_scriptes(d);
            Some(TUTO_COMMANDER_REPAIR)
        }
        (TUTO_VOIR_ROBOTS, LieuVisite::Entrepot) => Some(TUTO_POSER_ROBOTS),
        (TUTO_OUVRIR_PLANETE, LieuVisite::Planete) => Some(TUTO_DECOUVRIR_CARTE),
        (TUTO_DECOUVRIR_CARTE, LieuVisite::RepereMission) => Some(TUTO_ACTIVER_SPATIOPORT),
        _ => None,
    };
    if let Some(etape) = suite {
        etat.tutoriel = etape;
    }
    Ok(())
}

/// `Action::Relancer`.
pub(super) fn relancer(
    d: &Donnees,
    etat: &mut EtatBase,
    batiment: &IdBatiment,
) -> Result<(), Refus> {
    let suite = match (etat.tutoriel, batiment) {
        (TUTO_REBRANCHER_COMMANDEMENT, IdBatiment::Commandement) => TUTO_ACTIVER_QUAI,
        (TUTO_ACTIVER_QUAI, IdBatiment::Quai) => TUTO_OUVRIR_ENTREPOT,
        // D2090 : l'Excavation tourne avec sa Vis de forage ; les mines des Robx sont dehors, tenues par l'Essaim. Repair
        // arrive aussitôt. Les étapes 12 à 15 ne servent plus qu'aux bases déjà arrêtées là.
        (TUTO_RELANCER_FOREUSE, IdBatiment::Foreuse) => {
            etat.livrer_scriptes(d);
            TUTO_AFFECTER_MAINTENANCE
        }
        (TUTO_ACTIVER_SPATIOPORT, IdBatiment::Spatioport) => {
            donner_buggy(d, etat);
            TUTO_FORMER_FLOTTE
        }
        (TUTO_RELANCER_PERIMETRE, IdBatiment::Perimetre) => {
            etat.ajouter(crate::armes::VIEUX_STOCK, d.depart.arrivee.tourelles);
            etat.ajouter(
                &cle_dans(IdBatiment::Perimetre, "munitions_magique"),
                d.depart.arrivee.munitions_magique_kg,
            );
            TUTO_POSER_TOURELLES
        }
        _ => return Err(Refus::DemandeInvalide),
    };
    etat.tutoriel = suite;
    Ok(())
}

/// `Action::RejoindreLigue`.
pub(super) fn rejoindre_ligue(
    d: &Donnees,
    etat: &mut EtatBase,
    ligue: &Ligue,
    maintenant: i64,
) -> Result<(), Refus> {
    let fiche = d.ligue(*ligue).ok_or(Refus::DemandeInvalide)?;
    if etat.ligue == Some(*ligue) {
        return Err(Refus::DemandeInvalide);
    }
    if etat.niveau(IdBatiment::Commandement) < d.ligues.niveau_commandement {
        return Err(Refus::LiguePasEncore);
    }
    let delai = i64::from(d.ligues.changement_jours) * 86_400;
    if etat.ligue.is_some() && maintenant < etat.ligue_depuis + delai {
        return Err(Refus::LigueTropTot);
    }
    etat.ligue = Some(*ligue);
    etat.ligue_depuis = maintenant;
    // D1146 : les bâtiments de l'ancienne ligue s'endorment, ceux de la nouvelle se réveillent.
    crate::sommeil::appliquer(d, etat);
    // Les cadeaux d'adhésion : une fois par compte et par ligue (D24).
    if !etat.cadeaux_ligue.contains(ligue) {
        etat.cadeaux_ligue.push(*ligue);
        for c in &fiche.cadeaux {
            etat.ajouter(&c.objet, c.quantite);
        }
    }
    Ok(())
}

/// `Action::SuivreMission`.
pub(super) fn suivre_mission(
    d: &Donnees,
    etat: &mut EtatBase,
    mission: &str,
    maintenant: i64,
) -> Result<(), Refus> {
    let mission = d.mission(mission).ok_or(Refus::DemandeInvalide)?;
    if etat.missions_faites.contains(&mission.id) {
        return Err(Refus::MissionDejaFaite);
    }
    // D1347 (Kewop, 20/12 : « j'aurais aimé être prévenu avant d'envoyer mon Fox ») : une mission pas encore
    // jouable ne se marque pas ; on l'apprenait au chargement, sur place.
    if mission.niveau > d.missions.niveau_jouable && mission.toxine.is_none() {
        return Err(Refus::MissionTropDure);
    }
    // D1588 : la dose du moment seulement, une fois la prise en main finie ; son nid ne change plus en route.
    if let Some(dose) = &mission.toxine {
        if etat.tutoriel < TUTO_LIBRE
            || crate::toxine::du_moment(d, etat).is_none_or(|m| m.id != mission.id)
        {
            return Err(Refus::DemandeInvalide);
        }
        // Sans dose à bord, le nid se choisit à nouveau : celui d'avant a pu grandir ou tomber.
        if !etat
            .flottes
            .iter()
            .any(|f| f.mission.as_ref() == Some(&mission.id))
        {
            etat.toxine.nid = None;
        }
        etat.toxine.nid = crate::toxine::nid(d, etat, dose, maintenant);
    }
    etat.mission = Some(mission.id.clone());
    if etat.tutoriel == TUTO_OUVRIR_ANNONCES {
        etat.tutoriel = TUTO_OUVRIR_PLANETE;
    }
    Ok(())
}
