//! La production : Raffinerie, Recycleur, Façonneuse, fusion : une fonction par action, appelée par `appliquer` (`actions.rs`).

use super::*;

/// `Action::ChargerRaffinerie`.
pub(super) fn charger_raffinerie(d: &Donnees, etat: &mut EtatBase, kg: &f64) -> Result<(), Refus> {
    let regles = &d.production.raffinerie;
    if !etat.connecte(IdBatiment::Raffinerie) {
        return Err(Refus::DemandeInvalide);
    }
    if !quantite_valide(*kg) {
        return Err(Refus::QuantiteInvalide);
    }
    if etat.stock(&regles.entree) <= EPSILON {
        return Err(Refus::ObjetAbsent);
    }
    // Pas plus que ce que son stockage accepte (D546).
    let place = stockage::place_kg(d, etat, IdBatiment::Raffinerie);
    let quantite = kg.min(etat.stock(&regles.entree)).min(place);
    if quantite <= EPSILON {
        return Err(Refus::StockagePlein);
    }
    etat.ajouter(&regles.entree, -quantite);
    if etat.tutoriel == TUTO_RAFFINER {
        // Le premier lot sort tout de suite : le joueur voit ce que la machine donne.
        for sortie in &regles.sorties {
            etat.ajouter(&sortie.objet, quantite * sortie.part);
        }
        // D855 : le Recycleur s'achète à la Capitale ; ses étapes ont quitté la prise en main.
        etat.tutoriel = TUTO_DECHARGER;
    } else {
        etat.ajouter(&regles.charge, quantite);
    }
    Ok(())
}

/// `Action::ChargerRecycleur`.
pub(super) fn charger_recycleur(d: &Donnees, etat: &mut EtatBase, kg: &f64) -> Result<(), Refus> {
    let regles = &d.production.recycleur;
    if !etat.connecte(IdBatiment::Recycleur) {
        return Err(Refus::DemandeInvalide);
    }
    if !quantite_valide(*kg) {
        return Err(Refus::QuantiteInvalide);
    }
    if etat.stock(&regles.objet) <= EPSILON {
        return Err(Refus::ObjetAbsent);
    }
    // Pas plus que ce que son stockage accepte (D546) : c'est autant de place rendue à
    // l'Entrepôt.
    let place = stockage::place_kg(d, etat, IdBatiment::Recycleur);
    let quantite = kg.min(etat.stock(&regles.objet)).min(place);
    if quantite <= EPSILON {
        return Err(Refus::StockagePlein);
    }
    etat.ajouter(&regles.objet, -quantite);
    etat.ajouter(&regles.charge, quantite);
    Ok(())
}

/// `Action::RecyclageAuto`.
pub(super) fn recyclage_auto(d: &Donnees, etat: &mut EtatBase, actif: &bool) -> Result<(), Refus> {
    if !etat.connecte(IdBatiment::Recycleur) {
        return Err(Refus::DemandeInvalide);
    }
    if *actif && !etat.module_pose(IdBatiment::Recycleur, &d.production.recycleur.module_auto) {
        return Err(Refus::ModuleRequis);
    }
    etat.recycleur.auto = *actif;
    Ok(())
}

/// `Action::ChargerMinerai`.
pub(super) fn charger_minerai(
    d: &Donnees,
    etat: &mut EtatBase,
    maintenant: i64,
) -> Result<(), Refus> {
    let roches: Vec<(String, f64)> = etat
        .entrepot
        .iter()
        .filter(|(o, &q)| {
            q > EPSILON
                && d.objet(o).is_some_and(|f| f.categorie == "roche")
                && accepte(d, IdBatiment::Raffinerie, o)
        })
        .map(|(o, &q)| (o.clone(), q))
        .collect();
    if roches.is_empty() {
        return Err(Refus::ObjetAbsent);
    }
    let mut charge = false;
    for (objet, quantite) in roches {
        let une = Action::Charger {
            batiment: IdBatiment::Raffinerie,
            objet,
            quantite,
        };
        match appliquer(d, etat, &une, maintenant) {
            Ok(()) => charge = true,
            Err(Refus::StockagePlein) => break,
            Err(refus) => return Err(refus),
        }
    }
    if charge {
        Ok(())
    } else {
        Err(Refus::StockagePlein)
    }
}

/// `Action::Vider`.
pub(super) fn vider(
    d: &Donnees,
    etat: &mut EtatBase,
    batiment: &IdBatiment,
    partie: &Option<stockage::Partie>,
    seul: Option<&str>,
) -> Result<(), Refus> {
    let mut rendu = false;
    // D1475 : l'Entrée ou la Sortie seule.
    let garde = |etat: &EtatBase, objet: &str| {
        // D2024 (Preda, 28/12 : « il faut que je puisse retirer un type de munition précis du Périmètre »).
        seul.is_some_and(|s| s != objet)
            || partie.is_some_and(|p| stockage::partie_de(d, etat, *batiment, objet) != Some(p))
    };
    let cles: Vec<String> = etat.entrepot.keys().cloned().collect();
    for cle in cles {
        let objet = match objet_dans(*batiment, &cle) {
            Some(objet) => objet.to_string(),
            None => continue,
        };
        if garde(etat, &objet) {
            continue;
        }
        let quantite = etat.stock(&cle);
        etat.entrepot.remove(&cle);
        etat.ajouter(&objet, quantite);
        rendu = true;
    }
    if seul.is_some() {
        return if rendu {
            Ok(())
        } else {
            Err(Refus::ObjetAbsent)
        };
    }
    // Ce qu'on chargeait avant D572 (minerai brut, scories) revient aussi.
    let anciens = match batiment {
        IdBatiment::Raffinerie => Some((
            &d.production.raffinerie.charge,
            &d.production.raffinerie.entree,
        )),
        IdBatiment::Recycleur => Some((
            &d.production.recycleur.charge,
            &d.production.recycleur.objet,
        )),
        _ => None,
    };
    // D887 : l'Excavation rend aussi le minerai brut de la prise en main.
    if *batiment == IdBatiment::Foreuse && etat.foreuse.stock > EPSILON {
        let minerai = etat.foreuse.stock;
        etat.foreuse.stock = 0.0;
        etat.ajouter(&d.production.foreuse.objet, minerai);
        rendu = true;
    }
    if let Some((charge, objet)) = anciens {
        let quantite = etat.stock(charge);
        if quantite > EPSILON && *partie != Some(stockage::Partie::Sortie) {
            etat.entrepot.remove(charge);
            etat.ajouter(objet, quantite);
            rendu = true;
        }
    }
    if rendu {
        Ok(())
    } else {
        Err(Refus::EmplacementVide)
    }
}

/// `Action::Fusionner`.
pub(super) fn fusionner(
    d: &Donnees,
    etat: &mut EtatBase,
    objet: &str,
    fois: &u32,
) -> Result<(), Refus> {
    let regles = &d.production.fusionneur;
    let fb = IdBatiment::Fusionneur;
    if !etat.connecte(fb) || *fois == 0 || *fois > 1000 {
        return Err(Refus::DemandeInvalide);
    }
    let (racine, generation) = generation_de(objet).ok_or(Refus::ObjetRefuse)?;
    let vers = generation + regles.saut;
    if vers > regles.generation_max {
        return Err(Refus::GenerationTropHaute);
    }
    let resultat = format!("{racine}_{vers}");
    if d.objet(&resultat).is_none() {
        return Err(Refus::ObjetRefuse);
    }
    let besoin = f64::from(regles.nombre(generation) * fois);
    let cle = cle_dans(fb, objet);
    if etat.stock(&cle) + EPSILON < besoin {
        return Err(Refus::MateriauxInsuffisants);
    }
    etat.ajouter(&cle, -besoin);
    etat.ajouter(&cle_dans(fb, &resultat), f64::from(*fois));
    Ok(())
}

/// `Action::ChoisirPlanFusion`.
pub(super) fn choisir_plan_fusion(
    d: &Donnees,
    etat: &mut EtatBase,
    objet: &str,
) -> Result<(), Refus> {
    let regles = &d.production.fusionneur;
    if !etat.connecte(IdBatiment::Fusionneur) {
        return Err(Refus::DemandeInvalide);
    }
    let (racine, generation) = generation_de(objet).ok_or(Refus::ObjetRefuse)?;
    let vers = generation + regles.saut;
    if vers > regles.generation_max {
        return Err(Refus::GenerationTropHaute);
    }
    if d.objet(objet).is_none() || d.objet(&format!("{racine}_{vers}")).is_none() {
        return Err(Refus::ObjetRefuse);
    }
    etat.plan_fusion = Some(objet.to_string());
    Ok(())
}

/// `Action::ChoisirRecette`.
pub(super) fn choisir_recette(
    d: &Donnees,
    etat: &mut EtatBase,
    batiment: &IdBatiment,
    recette: &Option<String>,
    quantite: &Option<u32>,
) -> Result<(), Refus> {
    let p = &d.production;
    let connue = |id: &String| match batiment {
        IdBatiment::Fonderie => p.fonderie.recettes.iter().any(|r| &r.id == id),
        IdBatiment::Faconneuse => {
            p.faconneuse.recettes.iter().any(|r| &r.id == id)
                || crate::faconneuse::ligne(etat, id).is_some()
        }
        IdBatiment::Chantier => p.chantier.recettes.iter().any(|r| &r.id == id),
        IdBatiment::Assembleuse => p.assembleuse.recettes.iter().any(|r| &r.id == id),
        IdBatiment::Constructeur => p.constructeur.recettes.iter().any(|r| &r.id == id),
        _ => false,
    };
    if let Some(id) = recette {
        if !connue(id) {
            return Err(Refus::RecetteInconnue);
        }
    }
    // D1144 : couler dans un autre moule que le lingot demande d'avoir ce moule.
    if *batiment == IdBatiment::Fonderie {
        let moule = recette
            .as_ref()
            .and_then(|id| p.fonderie.recettes.iter().find(|r| &r.id == id))
            .and_then(|r| r.moule.clone());
        if moule.is_some_and(|m| !crate::faconneuse::moule_possede(etat, &m)) {
            return Err(Refus::ObjetAbsent);
        }
    }
    if *batiment == IdBatiment::Chantier {
        let module = recette
            .as_ref()
            .and_then(|id| p.chantier.recettes.iter().find(|r| &r.id == id))
            .and_then(|r| r.module.clone());
        if module.is_some_and(|m| !etat.module_pose(IdBatiment::Chantier, &m)) {
            return Err(Refus::ModuleRequis);
        }
    }
    // D862 : les munitions, aux Workers seulement.
    let ligue = recette.as_ref().and_then(|id| match batiment {
        IdBatiment::Faconneuse => p.faconneuse.recettes.iter().find(|r| &r.id == id),
        IdBatiment::Chantier => p.chantier.recettes.iter().find(|r| &r.id == id),
        IdBatiment::Assembleuse => p.assembleuse.recettes.iter().find(|r| &r.id == id),
        IdBatiment::Constructeur => p.constructeur.recettes.iter().find(|r| &r.id == id),
        _ => None,
    });
    if let Some(l) = ligue.and_then(|r| r.ligue) {
        if etat.ligue != Some(l) {
            return Err(Refus::LigueRequise);
        }
    }
    // D1603 : les objets complexes attendent que l'atelier ait le niveau.
    if ligue
        .and_then(|r| r.niveau)
        .is_some_and(|n| etat.niveau(*batiment) < n)
    {
        return Err(Refus::AtelierTropBas);
    }
    if quantite.is_some_and(|q| q == 0 || q > 1_000_000) {
        return Err(Refus::QuantiteInvalide);
    }
    let machine = match batiment {
        IdBatiment::Fonderie => &mut etat.fonderie,
        IdBatiment::Faconneuse => &mut etat.faconneuse,
        IdBatiment::Chantier => &mut etat.chantier,
        IdBatiment::Assembleuse => &mut etat.assembleuse,
        IdBatiment::Constructeur => &mut etat.constructeur,
        _ => return Err(Refus::DemandeInvalide),
    };
    machine.recette = recette.clone();
    machine.quantite = if recette.is_some() { *quantite } else { None };
    // Le compteur de ce qui reste à fabriquer repart du nombre commandé.
    let cle = cle_commande(*batiment);
    let reste = machine.quantite.map_or(0.0, f64::from);
    etat.entrepot.remove(&cle);
    if reste > 0.0 {
        etat.entrepot.insert(cle, reste);
    }
    // D1183 : une ligne qui devient la principale ne tourne plus en parallèle.
    if *batiment == IdBatiment::Faconneuse {
        if let Some(id) = recette {
            etat.faconneuse_paralleles
                .retain(|m| m.recette.as_ref() != Some(id));
            etat.entrepot
                .remove(&crate::faconneuse::cle_commande_ligne(id));
        }
    }
    Ok(())
}

/// `Action::FaireTournerLigne`.
pub(super) fn faire_tourner_ligne(
    etat: &mut EtatBase,
    ligne: &u8,
    marche: &bool,
    quantite: &Option<u32>,
) -> Result<(), Refus> {
    let id = format!("{}{ligne}", crate::faconneuse::PREFIXE);
    if *marche {
        if crate::faconneuse::ligne(etat, &id).is_none() {
            return Err(Refus::RecetteInconnue);
        }
        if etat.faconneuse.recette.as_deref() == Some(id.as_str()) {
            return Err(Refus::DemandeInvalide);
        }
        if quantite.is_some_and(|q| q == 0 || q > 1_000_000) {
            return Err(Refus::QuantiteInvalide);
        }
    }
    let cle = crate::faconneuse::cle_commande_ligne(&id);
    etat.faconneuse_paralleles
        .retain(|m| m.recette.as_deref() != Some(id.as_str()));
    etat.entrepot.remove(&cle);
    if *marche {
        etat.faconneuse_paralleles.push(EtatRecette {
            recette: Some(id),
            quantite: *quantite,
            ..EtatRecette::default()
        });
        if let Some(q) = quantite {
            etat.entrepot.insert(cle, f64::from(*q));
        }
    }
    Ok(())
}
