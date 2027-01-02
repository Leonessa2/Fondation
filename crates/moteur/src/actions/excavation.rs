//! L'Excavation : robots, outils, baies, sources : une fonction par action, appelée par `appliquer` (`actions.rs`).

use super::*;

/// `Action::ViderForeuse`.
pub(super) fn vider_foreuse(etat: &mut EtatBase) -> Result<(), Refus> {
    // D887 : les roches forées en jeu libre sortent aussi.
    let cles: Vec<String> = etat
        .entrepot
        .keys()
        .filter(|cle| objet_dans(IdBatiment::Foreuse, cle).is_some())
        .cloned()
        .collect();
    if etat.foreuse.stock <= EPSILON && cles.is_empty() {
        return Err(Refus::DemandeInvalide);
    }
    for cle in cles {
        let objet = objet_dans(IdBatiment::Foreuse, &cle)
            .unwrap_or_default()
            .to_string();
        let quantite = etat.stock(&cle);
        etat.entrepot.remove(&cle);
        etat.ajouter(&objet, quantite);
    }
    let minerai = etat.foreuse.stock;
    etat.foreuse.stock = 0.0;
    if minerai > EPSILON {
        etat.ajouter("minerai_brut", minerai);
    }
    Ok(())
}

/// `Action::PoserOutil`.
pub(super) fn poser_outil(
    d: &Donnees,
    etat: &mut EtatBase,
    emplacement: &usize,
    outil: &Outil,
) -> Result<(), Refus> {
    if *emplacement >= etat.centrale.outils.len() {
        return Err(Refus::EmplacementInconnu);
    }
    if etat.centrale.a_outil(*outil) {
        return Err(Refus::OutilDejaPose);
    }
    prendre(etat, outil.nom(), 1.0)?;
    let charge_avant = charge_actuelle(d, etat);
    let ancien = etat.centrale.outils[*emplacement].replace(*outil);
    if let Some(ancien) = ancien {
        etat.ajouter(ancien.nom(), 1.0);
        if ancien == Outil::Regulateur {
            quitter_auto(etat, charge_avant);
        }
    }
    Ok(())
}

/// `Action::RetirerOutil`.
pub(super) fn retirer_outil(
    d: &Donnees,
    etat: &mut EtatBase,
    emplacement: &usize,
) -> Result<(), Refus> {
    let charge_avant = charge_actuelle(d, etat);
    let case = etat
        .centrale
        .outils
        .get_mut(*emplacement)
        .ok_or(Refus::EmplacementInconnu)?;
    let ancien = case.take().ok_or(Refus::EmplacementVide)?;
    etat.ajouter(ancien.nom(), 1.0);
    if ancien == Outil::Regulateur {
        quitter_auto(etat, charge_avant);
    }
    Ok(())
}

/// `Action::PoserRobot`.
pub(super) fn poser_robot(d: &Donnees, etat: &mut EtatBase, generation: &u8) -> Result<(), Refus> {
    if d.production.foreuse.robx(*generation).is_none() {
        return Err(Refus::DemandeInvalide);
    }
    // Pendant la prise en main, les robots ne se posent qu'à l'étape prévue.
    if etat.tutoriel < TUTO_POSER_ROBOTS {
        return Err(Refus::DemandeInvalide);
    }
    // D2089 : une ligne dont le terrier n'est pas vidé ne reçoit personne.
    let places = crate::tranchees::terriers::places_robots(d, etat);
    if places == 0 {
        return Err(Refus::Terrier);
    }
    // D1630 : plus de place, il prend celle du plus ancien (un robot loué reste où il est).
    let remplace = if etat.foreuse.robots.len() < places {
        None
    } else {
        let loues = |g| crate::locations::robots_loues(etat, g) as usize;
        Some(plus_ancien(&etat.foreuse.robots, *generation, loues).ok_or(Refus::PlusDePlace)?)
    };
    prendre(etat, &format!("robx_{generation}"), 1.0)?;
    if let Some(i) = remplace {
        let ancien = std::mem::replace(&mut etat.foreuse.robots[i], *generation);
        etat.ajouter(&format!("robx_{ancien}"), 1.0);
    } else {
        etat.foreuse.robots.push(*generation);
    }
    Ok(())
}

/// `Action::ChoisirSource`.
pub(super) fn choisir_source(
    d: &Donnees,
    etat: &mut EtatBase,
    ligne: &usize,
    source: &str,
    profondeur: &Option<u32>,
    maintenant: i64,
) -> Result<(), Refus> {
    let regles = &d.production.foreuse;
    if *ligne >= regles.lignes(etat.niveau(IdBatiment::Foreuse)) {
        return Err(Refus::EmplacementInconnu);
    }
    if source != SOUS_SOL {
        if d.roches.roche(source).is_none() {
            return Err(Refus::DemandeInvalide);
        }
        // Les deux gisements de la base s'ouvrent à la fin de la prise en main (D279).
        if !etat.foreuse.gisements.iter().any(|o| o == source) || etat.tutoriel < TUTO_LIBRE {
            return Err(Refus::SourceFermee);
        }
    }
    // D993 : la profondeur choisie doit exister pour cette source et être ouverte par les recherches.
    let niveaux = crate::recherches::niveaux(d, source);
    let m = match profondeur {
        Some(m) => {
            let n = niveaux
                .iter()
                .find(|n| n.m == *m)
                .ok_or(Refus::DemandeInvalide)?;
            if !crate::recherches::ouverte(etat, source, n, *ligne) {
                return Err(Refus::RechercheRequise);
            }
            *m
        }
        None => niveaux.iter().map(|n| n.m).min().unwrap_or(0),
    };
    let defaut = SOUS_SOL.to_string();
    let pareille = etat.foreuse.sources.get(*ligne).unwrap_or(&defaut) == source
        && crate::recherches::m_ligne(d, etat, *ligne) == m;
    if pareille {
        return Ok(());
    }
    let profondeurs = &mut etat.foreuse.profondeurs;
    if profondeurs.len() <= *ligne {
        profondeurs.resize(*ligne + 1, 0);
    }
    let ancienne = profondeurs[*ligne];
    profondeurs[*ligne] = m;
    let sources = &mut etat.foreuse.sources;
    // D838 : après un changement, la ligne attend avant d'en changer encore.
    let changements = &mut etat.foreuse.changements;
    if changements.get(*ligne).is_some_and(|&fin| maintenant < fin) {
        etat.foreuse.profondeurs[*ligne] = ancienne;
        return Err(Refus::SourceTropTot);
    }
    if sources.len() <= *ligne {
        sources.resize(*ligne + 1, defaut);
    }
    sources[*ligne] = source.to_string();
    if changements.len() <= *ligne {
        changements.resize(*ligne + 1, 0);
    }
    changements[*ligne] = maintenant + regles.delai_source_s;
    Ok(())
}

/// `Action::RepartirProfondeurs`.
pub(super) fn repartir_profondeurs(
    d: &Donnees,
    etat: &mut EtatBase,
    maintenant: i64,
) -> Result<(), Refus> {
    let choix = crate::recherches::repartition(d, etat, maintenant);
    if choix.is_empty() {
        return Err(Refus::DemandeInvalide);
    }
    for (ligne, m) in choix {
        let choisir = Action::ChoisirSource {
            ligne,
            source: SOUS_SOL.to_string(),
            profondeur: Some(m),
        };
        appliquer(d, etat, &choisir, maintenant)?;
    }
    Ok(())
}

/// `Action::RetirerRobot`.
pub(super) fn retirer_robot(etat: &mut EtatBase, position: &usize) -> Result<(), Refus> {
    if *position >= etat.foreuse.robots.len() {
        return Err(Refus::EmplacementInconnu);
    }
    // D986 : les ROBX loués restent jusqu'à la fin de leur location.
    let generation = etat.foreuse.robots[*position];
    let poses = etat
        .foreuse
        .robots
        .iter()
        .filter(|&&g| g == generation)
        .count();
    if poses as u32 <= crate::locations::robots_loues(etat, generation) {
        return Err(Refus::RobotLoue);
    }
    etat.foreuse.robots.remove(*position);
    etat.ajouter(&format!("robx_{generation}"), 1.0);
    Ok(())
}

/// `Action::PoserBaie`.
pub(super) fn poser_baie(d: &Donnees, etat: &mut EtatBase, generation: &u8) -> Result<(), Refus> {
    if d.production.commandement.cpu_baie(*generation) == 0 {
        return Err(Refus::DemandeInvalide);
    }
    // D1630 : plus de place, elle prend celle de la plus ancienne. Sans cela, un Commandement plein ne pouvait plus
    // s'améliorer : retirer une baie était refusé, faute de processeurs.
    let remplace = if places_commandement_libres(d, etat) > 0 {
        None
    } else {
        Some(plus_ancien(&etat.commandement.baies, *generation, |_| 0).ok_or(Refus::PlusDePlace)?)
    };
    prendre(etat, &format!("baie_{generation}"), 1.0)?;
    if let Some(i) = remplace {
        let ancienne = std::mem::replace(&mut etat.commandement.baies[i], *generation);
        etat.ajouter(&format!("baie_{ancienne}"), 1.0);
    } else {
        etat.commandement.baies.push(*generation);
    }
    Ok(())
}

/// `Action::RetirerBaie`.
pub(super) fn retirer_baie(
    d: &Donnees,
    etat: &mut EtatBase,
    position: &usize,
) -> Result<(), Refus> {
    if *position >= etat.commandement.baies.len() {
        return Err(Refus::EmplacementInconnu);
    }
    let generation = etat.commandement.baies[*position];
    let cpu_apres = bilan::cpu_total(d, etat) - d.production.commandement.cpu_baie(generation);
    if cpu_apres < bilan::cpu_utilise(d, etat) {
        return Err(Refus::CpuInsuffisant);
    }
    etat.commandement.baies.remove(*position);
    etat.ajouter(&format!("baie_{generation}"), 1.0);
    Ok(())
}
