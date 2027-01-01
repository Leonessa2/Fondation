//! Les bâtiments de la colonie : niveaux, réparations, modules, robots, androïdes : une fonction par action, appelée par `appliquer` (`actions.rs`).

use super::*;

/// `Action::CommanderRepair`.
pub(super) fn commander_repair(
    d: &Donnees,
    etat: &mut EtatBase,
    points: &u32,
    maintenant: i64,
) -> Result<(), Refus> {
    // Pendant la prise en main, Repair ne se commande qu'à l'étape prévue.
    if etat.tutoriel < TUTO_LIBRE && etat.tutoriel != TUTO_COMMANDER_REPAIR {
        return Err(Refus::DemandeInvalide);
    }
    if etat.degats_pct <= 0.0 {
        return Err(Refus::RienAReparer);
    }
    if *points == 0 || f64::from(*points) > etat.degats_pct.ceil() {
        return Err(Refus::QuantiteInvalide);
    }
    if etat.commandes.len() >= etat.quais(d) {
        return Err(Refus::QuaisOccupes);
    }
    let niveau = etat.niveau_base();
    let prix = prix_repair(d, niveau, *points);
    if etat.tx < prix {
        return Err(Refus::TxInsuffisants);
    }
    etat.tx -= prix;
    // D859 : les travaux durent selon le niveau de la base ; pas pendant la prise en main.
    let travaux = if etat.tutoriel < TUTO_LIBRE {
        0
    } else {
        duree_repair(d, niveau, *points)
    };
    let delai = delai_cargo(d, etat, "repair") + travaux;
    etat.commandes.push(Commande {
        compagnie: "repair".to_string(),
        objet: "reparation".to_string(),
        quantite: f64::from(*points),
        brut_tx: prix,
        course_tx: 0,
        taxe_tx: 0,
        net_tx: 0,
        decote_tx: 0,
        depart: maintenant,
        arrivee: maintenant + delai,
        scripte: etat.tutoriel < TUTO_LIBRE,
        achat: false,
        plein: false,
        lignes: Vec::new(),
    });
    if etat.tutoriel == TUTO_COMMANDER_REPAIR {
        etat.tutoriel = TUTO_RELANCER_FOREUSE;
    }
    Ok(())
}

/// `Action::AffecterMaintenance`.
pub(super) fn affecter_maintenance(
    d: &Donnees,
    etat: &mut EtatBase,
    generation: &Option<u8>,
) -> Result<(), Refus> {
    let generation = generation.unwrap_or(1);
    if etat.tutoriel < TUTO_AFFECTER_MAINTENANCE || d.production.foreuse.robx(generation).is_none()
    {
        return Err(Refus::DemandeInvalide);
    }
    let regles = &d.production.chantier;
    if etat.commandement.maintenance.len()
        >= regles.places_robots(etat.niveau(IdBatiment::Chantier))
    {
        return Err(Refus::PlusDePlace);
    }
    prendre(etat, &format!("robx_{generation}"), 1.0)?;
    etat.commandement.maintenance.push(generation);
    Ok(())
}

/// `Action::InstallerBatiment`.
pub(super) fn installer_batiment(
    d: &Donnees,
    etat: &mut EtatBase,
    objet: &str,
) -> Result<(), Refus> {
    let id = d
        .batiments
        .installe_par(objet)
        .ok_or(Refus::PasInstallable)?;
    if etat.installes.contains(&id) {
        return Err(Refus::DejaInstalle);
    }
    if etat.stock(objet) < 1.0 - EPSILON {
        return Err(Refus::ObjetAbsent);
    }
    let (prises, total) = etat.places_batiments(d);
    if prises >= total {
        return Err(Refus::PlusDePlace);
    }
    etat.ajouter(objet, -1.0);
    etat.installes.push(id);
    Ok(())
}

/// `Action::DesinstallerBatiment`.
pub(super) fn desinstaller_batiment(
    d: &Donnees,
    etat: &mut EtatBase,
    batiment: &IdBatiment,
) -> Result<(), Refus> {
    let objet = d
        .batiments
        .fiche(*batiment)
        .objet
        .clone()
        .ok_or(Refus::PasInstallable)?;
    if !etat.installes.contains(batiment) {
        return Err(Refus::PasInstalle);
    }
    if etat.niveau(*batiment) > 0 {
        return Err(Refus::NiveauPasZero);
    }
    if !stockage::contenu(d, etat, *batiment).is_empty()
        || etat.modules.get(batiment).is_some_and(|m| !m.is_empty())
    {
        return Err(Refus::BatimentPasVide);
    }
    crate::preparations::rendre(etat, *batiment);
    etat.installes.retain(|b| b != batiment);
    etat.ajouter(&objet, 1.0);
    Ok(())
}

/// `Action::Ameliorer`.
pub(super) fn ameliorer(
    d: &Donnees,
    etat: &mut EtatBase,
    batiment: &IdBatiment,
    maintenant: i64,
) -> Result<(), Refus> {
    if !etat.connecte(*batiment) || etat.tutoriel < TUTO_RETAPER {
        return Err(Refus::DemandeInvalide);
    }
    let cout = peut_ameliorer(d, etat, *batiment, maintenant)?;
    etat.tx -= cout.tx;
    // D2034 : la Capitale vend les niveaux ; c'est la première recette du Trésor.
    crate::tresor::percevoir(etat, cout.tx);
    crate::preparations::rendre(etat, *batiment);
    for m in &cout.materiaux {
        etat.ajouter(&m.objet, -m.quantite);
    }
    let b = etat
        .batiments
        .get_mut(batiment)
        .ok_or(Refus::DemandeInvalide)?;
    b.niveau += 1;
    b.fin_recharge = maintenant + cout.recharge_s;
    ajuster_emplacements(d, etat);
    Ok(())
}

/// `Action::Retrograder`.
pub(super) fn retrograder(
    d: &Donnees,
    etat: &mut EtatBase,
    batiment: &IdBatiment,
    maintenant: i64,
) -> Result<(), Refus> {
    let actuel = etat
        .batiments
        .get(batiment)
        .ok_or(Refus::DemandeInvalide)?
        .clone();
    if actuel.niveau == 0 {
        return Err(Refus::NiveauMin);
    }
    if maintenant < actuel.fin_recharge {
        return Err(Refus::RechargeEnCours);
    }
    let nouveau = actuel.niveau - 1;
    verifier_retrogradation(d, etat, *batiment, nouveau)?;
    let fiche = d.batiments.fiche(*batiment);
    let rendu = batiments::remboursement_retrogradation(fiche.base_tx, actuel.niveau)
        .ok_or(Refus::DemandeInvalide)? as i64;
    let recharge = batiments::recharge_secondes(actuel.niveau, fiche.recharge)
        .ok_or(Refus::DemandeInvalide)? as f64
        * d.batiments.regles.part_recharge_retrogradation;
    crate::tresor::devoir(etat, "retrograder", rendu);
    let b = etat
        .batiments
        .get_mut(batiment)
        .ok_or(Refus::DemandeInvalide)?;
    b.niveau = nouveau;
    b.fin_recharge = maintenant + recharge.round() as i64;
    ajuster_emplacements(d, etat);
    Ok(())
}

/// `Action::RetirerAndroide`.
pub(super) fn retirer_androide(
    d: &Donnees,
    etat: &mut EtatBase,
    position: &usize,
) -> Result<(), Refus> {
    let generation = *etat
        .commandement
        .personnel
        .get(*position)
        .ok_or(Refus::EmplacementInconnu)?;
    // Les humains ne se rangent pas à l'Entrepôt.
    if generation == 0 {
        return Err(Refus::DemandeInvalide);
    }
    let cpu_apres = bilan::cpu_total(d, etat) - d.production.commandement.cpu(generation);
    if cpu_apres < bilan::cpu_utilise(d, etat) {
        return Err(Refus::CpuInsuffisant);
    }
    etat.commandement.personnel.remove(*position);
    etat.ajouter(&format!("androide_{generation}"), 1.0);
    Ok(())
}

/// `Action::JeterObjet`.
pub(super) fn jeter_objet(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
    objet: &str,
    quantite: &f64,
    position: &Option<usize>,
    maintenant: i64,
) -> Result<(), Refus> {
    if etat.tutoriel < TUTO_LIBRE || flottes::imperdable(d, objet) {
        return Err(Refus::DemandeInvalide);
    }
    // D640 : des déchets jetés à la base ou en ville, non ; dans la nature, cela se sait.
    let dechet = d.capitale.inspection.dechets.iter().any(|o| o == objet);
    if dechet && !crate::capitale::dans_la_nature(d, etat, *flotte) {
        return Err(Refus::DemandeInvalide);
    }
    sortir_de_soute(d, etat, *flotte, *position, objet, *quantite)?;
    if dechet {
        crate::capitale::accorder(d, etat, "pollueur", maintenant);
    }
    Ok(())
}

/// `Action::Equipage`.
pub(super) fn equipage(
    d: &Donnees,
    etat: &mut EtatBase,
    equipier: &str,
    actif: &bool,
    maintenant: i64,
) -> Result<(), Refus> {
    let e = etat
        .equipage
        .get_mut(equipier)
        .ok_or(Refus::DemandeInvalide)?;
    e.actif = *actif;
    let en_route = crate::equipage::flotte_de(etat, equipier)
        .map(|(rang, _)| rang)
        .filter(|&rang| {
            let f = &etat.flottes[rang];
            f.saut.is_none()
                && f.trajet
                    .as_ref()
                    .is_some_and(|t| t.barrage.is_none() && t.arrivee > maintenant)
        });
    if let Some(rang) = en_route {
        let ancien = etat.flottes[rang]
            .trajet
            .clone()
            .unwrap_or_else(|| unreachable!());
        let but = ancien.points.last().map_or([0.0, 0.0], |p| [p[0], p[1]]);
        if let Some(mut trajet) = flottes::preparer_en_route(d, etat, rang, but, maintenant) {
            trajet.attaque = ancien.attaque;
            let flotte = &mut etat.flottes[rang];
            flotte.partir(trajet, maintenant);
        }
    }
    Ok(())
}

/// `Action::PoserGenerateur`.
pub(super) fn poser_generateur(d: &Donnees, etat: &mut EtatBase, objet: &str) -> Result<(), Refus> {
    if !etat.connecte(IdBatiment::Perimetre) {
        return Err(Refus::DemandeInvalide);
    }
    if crate::dome::generateur(d, objet).is_none() {
        return Err(Refus::DemandeInvalide);
    }
    if etat.dome.len() >= crate::dome::places(d, etat) {
        return Err(Refus::PlusDePlace);
    }
    crate::perimetre::prendre(etat, objet, 1.0)?;
    etat.dome.push(objet.to_string());
    Ok(())
}

/// `Action::PoserRadar`. D2083 (Preda, 01/01 : « le radar va partir dans le Commandement »).
pub(super) fn poser_radar(d: &Donnees, etat: &mut EtatBase, objet: &str) -> Result<(), Refus> {
    if !etat.connecte(IdBatiment::Commandement) {
        return Err(Refus::DemandeInvalide);
    }
    if crate::dome::fiche_radar(d, objet).is_none() {
        return Err(Refus::DemandeInvalide);
    }
    prendre(etat, objet, 1.0)?;
    if let Some(ancien) = etat.radar_perimetre.replace(objet.to_string()) {
        etat.ajouter(&ancien, 1.0);
    }
    Ok(())
}

/// `Action::PoserModule`.
pub(super) fn poser_module(
    d: &Donnees,
    etat: &mut EtatBase,
    batiment: &IdBatiment,
    objet: &str,
) -> Result<(), Refus> {
    let places = places_modules(d, etat, *batiment);
    if !module_pour(d, *batiment, objet) {
        return Err(Refus::ObjetRefuse);
    }
    if etat.module_pose(*batiment, objet) {
        return Err(Refus::DejaMonte);
    }
    if etat.modules.get(batiment).map_or(0, Vec::len) >= places {
        return Err(Refus::PlusDePlace);
    }
    prendre(etat, objet, 1.0)?;
    etat.modules
        .entry(*batiment)
        .or_default()
        .push(objet.to_string());
    Ok(())
}

/// `Action::RetirerModule`.
pub(super) fn retirer_module(
    d: &Donnees,
    etat: &mut EtatBase,
    batiment: &IdBatiment,
    objet: &str,
) -> Result<(), Refus> {
    let liste = etat
        .modules
        .get_mut(batiment)
        .ok_or(Refus::EmplacementVide)?;
    let position = liste
        .iter()
        .position(|m| m == objet)
        .ok_or(Refus::EmplacementVide)?;
    liste.remove(position);
    if liste.is_empty() {
        etat.modules.remove(batiment);
    }
    if *batiment == IdBatiment::Recycleur && *objet == d.production.recycleur.module_auto {
        etat.recycleur.auto = false;
    }
    etat.ajouter(objet, 1.0);
    Ok(())
}
