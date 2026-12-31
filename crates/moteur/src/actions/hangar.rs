//! Les véhicules : flottes, équipements, soutes, réservoirs : une fonction par action, appelée par `appliquer` (`actions.rs`).

use super::*;

/// `Action::ActiverVaisseau`.
pub(super) fn activer_vaisseau(d: &Donnees, etat: &mut EtatBase, objet: &str) -> Result<(), Refus> {
    if !d.objet(objet).is_some_and(|fiche| fiche.est_vaisseau()) {
        return Err(Refus::DemandeInvalide);
    }
    // D981 : un véhicule de ligue (une station) ne sert qu'à ses membres.
    if let Some(ligue) = d.flottes.vaisseau(objet).and_then(|f| f.ligue) {
        if etat.ligue != Some(ligue) {
            return Err(Refus::LigueRequise);
        }
    }
    if etat.hangar.len() >= places_hangar(d, etat) {
        return Err(Refus::PlusDePlace);
    }
    prendre(etat, objet, 1.0)?;
    // D1116 : une unité est formée avec ses Bâtiments-Unités, et son Expérience reçoit « Recrue » ; D1417 : le
    // reste est vide, on la monte ensuite.
    let forme = if d.flottes.vaisseau(objet).is_some_and(|f| f.unite) {
        Vaisseau::recrue(d, objet)
    } else {
        Vaisseau::carcasse(objet)
    };
    etat.hangar.push(forme);
    // D1136 (Preda, Q-K188 : « Prem's au premier qui réalise la première création d'un type de châssis ») :
    // mettre en service un véhicule de ce type, une première possible sur la planète. PROVISOIRE (Q-K217) : au
    // Constructeur quand les châssis s'y feront.
    etat.premieres.push(format!("chassis:{objet}"));
    Ok(())
}

/// `Action::DesactiverVaisseau`.
pub(super) fn desactiver_vaisseau(
    d: &Donnees,
    etat: &mut EtatBase,
    position: &usize,
) -> Result<(), Refus> {
    if *position >= etat.hangar.len() {
        return Err(Refus::EmplacementInconnu);
    }
    // D1116 : une unité formée ne se range pas en pièces à l'Entrepôt.
    if etat.hangar[*position].est_unite(d) {
        return Err(Refus::DemandeInvalide);
    }
    // La carcasse et ses équipements se rangent séparément.
    let vaisseau = etat.hangar.remove(*position);
    for objet in std::iter::once(&vaisseau.modele).chain(&vaisseau.equipements) {
        etat.ajouter(objet, 1.0);
    }
    for (objet, quantite) in vaisseau.contenus.values().flatten() {
        etat.ajouter(objet, *quantite);
    }
    verifier_entrepot(d, etat)?;
    Ok(())
}

/// `Action::FormerFlotte`.
pub(super) fn former_flotte(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
    position: &usize,
) -> Result<(), Refus> {
    // D951 : sans le dernier emplacement si le train est en service.
    let nombre = crate::fret::emplacements_flottes(d, etat);
    if *flotte >= nombre {
        return Err(Refus::EmplacementInconnu);
    }
    if *position >= etat.hangar.len() {
        return Err(Refus::EmplacementVide);
    }
    if vaisseaux_en_flotte(etat) >= crate::metiers::vehicules_max(d, etat, places_hangar(d, etat)) {
        return Err(Refus::PlusDePlace);
    }
    let base = etat.position(d);
    while etat.flottes.len() <= *flotte {
        etat.flottes.push(Flotte::vide(base));
    }
    let choisie = &etat.flottes[*flotte];
    if choisie.tir.is_some() {
        return Err(Refus::EmplacementOccupe);
    }
    if choisie.vaisseaux.is_empty() {
        etat.flottes[*flotte] = Flotte::vide(base);
    } else if !choisie.est_a(d, base) {
        return Err(Refus::PasSurPlace);
    }
    let vaisseau = etat.hangar.remove(*position);
    etat.flottes[*flotte].vaisseaux.push(vaisseau);
    if !flottes::melange_possible(d, &etat.flottes[*flotte].vaisseaux) {
        return Err(Refus::FlotteMixte);
    }
    if etat.tutoriel == TUTO_FORMER_FLOTTE {
        etat.tutoriel = TUTO_CHARGER_PIECES;
    }
    Ok(())
}

/// `Action::RendreVaisseau`.
pub(super) fn rendre_vaisseau(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
    position: &usize,
) -> Result<(), Refus> {
    if etat.hangar.len() >= places_hangar(d, etat) {
        return Err(Refus::PlusDePlace);
    }
    let choisie = {
        let base = etat.position(d);
        flotte_sur_place(d, etat, *flotte, base)?
    };
    // D959 : une flotte qui porte un colis ne se défait pas.
    if choisie.colis.is_some() {
        return Err(Refus::FlotteOccupee);
    }
    if *position >= choisie.vaisseaux.len() {
        return Err(Refus::EmplacementInconnu);
    }
    let mut vaisseau = choisie.vaisseaux.remove(*position);
    // D1424 : ce qu'il portait passe aux autres ; D1475 : le reste, à l'Entrepôt.
    vaisseau.soute.clear();
    if !flottes::melange_possible(d, &choisie.vaisseaux) {
        return Err(Refus::FlotteMixte);
    }
    etat.hangar.push(vaisseau);
    decharger_le_trop(d, etat, *flotte)
}

/// `Action::EchangerVaisseau`.
pub(super) fn echanger_vaisseau(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
    position: &usize,
    hangar: &usize,
) -> Result<(), Refus> {
    if *hangar >= etat.hangar.len() {
        return Err(Refus::EmplacementVide);
    }
    let base = etat.position(d);
    let choisie = flotte_sur_place(d, etat, *flotte, base)?;
    if choisie.colis.is_some() || choisie.mission.is_some() {
        return Err(Refus::FlotteOccupee);
    }
    if *position >= choisie.vaisseaux.len() {
        return Err(Refus::EmplacementInconnu);
    }
    std::mem::swap(
        &mut etat.flottes[*flotte].vaisseaux[*position],
        &mut etat.hangar[*hangar],
    );
    etat.hangar[*hangar].soute.clear();
    if !flottes::melange_possible(d, &etat.flottes[*flotte].vaisseaux) {
        return Err(Refus::FlotteMixte);
    }
    decharger_le_trop(d, etat, *flotte)
}

/// `Action::ChargerSoute`.
pub(super) fn charger_soute(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
    objet: &str,
    quantite: &f64,
    position: &Option<usize>,
) -> Result<(), Refus> {
    let fiche = d.objet(objet).ok_or(Refus::DemandeInvalide)?;
    // Un véhicule ne voyage pas en pièce détachée, ni l'IA du joueur.
    if fiche.est_vaisseau()
        || matches!(fiche.categorie.as_str(), "ia" | "machine")
        || !etat.connecte(IdBatiment::Quai)
    {
        return Err(Refus::DemandeInvalide);
    }
    if !quantite_valide(*quantite) || (!fiche.vrac && quantite.fract() != 0.0) {
        return Err(Refus::QuantiteInvalide);
    }
    {
        let base = etat.position(d);
        flotte_sur_place(d, etat, *flotte, base)?
    };
    prendre(etat, objet, *quantite)?;
    let choisie = &mut etat.flottes[*flotte];
    if let Some(p) = position {
        choisie.charger_vehicule(d, *p, objet, *quantite)?;
        pieces_chargees(d, etat);
        return Ok(());
    }
    *choisie.soute.entry(objet.to_string()).or_insert(0.0) += quantite;
    // D1197, D1438 : la soute se surcharge jusqu'à une limite (la flotte va moins vite) ; le Réservoir, jamais.
    choisie.debordee(d)?;
    pieces_chargees(d, etat);
    Ok(())
}

/// `Action::MonterEquipement`.
pub(super) fn monter_equipement(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
    position: &usize,
    objet: &str,
) -> Result<(), Refus> {
    let choisie = flotte_arretee(etat, *flotte)?;
    let vaisseau = choisie
        .vaisseaux
        .get(*position)
        .ok_or(Refus::EmplacementInconnu)?;
    if let Some(fiche) = d.flottes.equipement(objet) {
        if vaisseau.equipements.iter().any(|o| o == objet) {
            return Err(Refus::DejaMonte);
        }
        // D840 : une seule propulsion, Moteur ou Propulseur ; D1114 : aucune sur une escouade à pied.
        let unite = d
            .flottes
            .vaisseau(&vaisseau.modele)
            .is_some_and(|f| f.unite);
        // D1116 : un Bâtiment-Unité ne va que sur une unité, un Bâtiment-Véhicule jamais sur une unité.
        if fiche.unite != unite {
            return Err(Refus::DemandeInvalide);
        }
        if fiche.propulsion.is_some() && (unite || vaisseau.domaine(d).is_some()) {
            return Err(Refus::PropulsionMontee);
        }
        // D332 : un module ne se pose que sur certaines structures (la cuve).
        if fiche
            .sur
            .as_ref()
            .is_some_and(|sur| !sur.contains(&vaisseau.modele))
        {
            return Err(Refus::ModuleIncompatible);
        }
        prendre_en_soute(choisie, objet)?;
        choisie.vaisseaux[*position]
            .equipements
            .push(objet.to_string());
    } else {
        // Ce qui fait marcher un équipement se range dans son stockage (D546). D1417 : à la base, l'équipement
        // d'une unité vient aussi de l'Entrepôt (nue, elle n'a pas de sac où le mettre).
        let en_soute = choisie
            .soute
            .get(objet)
            .is_some_and(|q| *q >= 1.0 - EPSILON);
        if !en_soute && choisie.vaisseaux[*position].est_unite(d) {
            let base = etat.position(d);
            flotte_sur_place(d, etat, *flotte, base).map_err(|_| Refus::ObjetAbsent)?;
            prendre(etat, objet, 1.0)?;
        } else {
            prendre_en_soute(choisie, objet)?;
        }
        etat.flottes[*flotte].vaisseaux[*position].ranger(d, objet)?;
    }
    if etat.tutoriel == TUTO_MONTER && etat.flottes[*flotte].prete(d) {
        etat.tutoriel = TUTO_ALLER_MISSION;
    }
    Ok(())
}

/// `Action::DemonterEquipement`.
pub(super) fn demonter_equipement(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
    position: &usize,
    objet: &str,
) -> Result<(), Refus> {
    let choisie = flotte_arretee(etat, *flotte)?;
    let vaisseau = choisie
        .vaisseaux
        .get_mut(*position)
        .ok_or(Refus::EmplacementInconnu)?;
    // D1116 : un Bâtiment-Unité fait partie de l'unité : il ne se démonte pas.
    if d.flottes.equipement(objet).is_some_and(|e| e.unite) {
        return Err(Refus::DemandeInvalide);
    }
    let rang = vaisseau.equipements.iter().position(|e| e == objet);
    vaisseau.equipements.remove(rang.ok_or(Refus::ObjetAbsent)?);
    // Ce qu'il contenait part avec lui dans la soute.
    let contenu = vaisseau.vider(objet);
    for (o, q) in contenu {
        *choisie.soute.entry(o).or_insert(0.0) += q;
    }
    *choisie.soute.entry(objet.to_string()).or_insert(0.0) += 1.0;
    choisie.debordee(d)?;
    Ok(())
}

/// `Action::AmeliorerEquipement`.
pub(super) fn ameliorer_equipement(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
    position: &usize,
    equipement: &str,
    maintenant: i64,
) -> Result<(), Refus> {
    let tx = etat.tx;
    let tutoriel = etat.tutoriel;
    // D979 : l'Atelier (et non plus le Chantier) accélère les améliorations des véhicules. D1328 : l'Atelier n'est
    // plus un bâtiment de la colonie ; c'est le Spatioport qui les accélère. PROVISOIRE (Q-K324).
    let atelier = if etat.connecte(IdBatiment::Spatioport) {
        f64::from(etat.niveau(IdBatiment::Spatioport))
    } else {
        0.0
    };
    let vitesse_chantier =
        (1.0 + atelier * d.batiments.regles.atelier_vitesse_par_niveau).max(1e-9);
    let choisie = {
        let base = etat.position(d);
        flotte_sur_place(d, etat, *flotte, base)?
    };
    let vaisseau = choisie
        .vaisseaux
        .get_mut(*position)
        .ok_or(Refus::EmplacementInconnu)?;
    // D1417 : la soute d'une unité est son Sac.
    let soute = equipement == flottes::SOUTE && !vaisseau.est_unite(d);
    if !soute && !vaisseau.equipements.iter().any(|o| o == equipement) {
        return Err(Refus::ObjetAbsent);
    }
    let niveau = vaisseau.niveau(d, equipement);
    // Sans stockage, rien à améliorer ; D1775 : sauf le Quai, qui charge et décharge plus vite.
    let sans_stockage = equipement != flottes::QUAI
        && d.flottes
            .equipement(equipement)
            .is_some_and(|e| e.stockage_kg <= 0.0);
    if sans_stockage || niveau >= d.flottes.regles.niveau_max {
        return Err(Refus::NiveauMax);
    }
    // D969 : une recharge entre deux améliorations, comme les bâtiments de la colonie.
    if vaisseau
        .recharges
        .get(equipement)
        .is_some_and(|&fin| maintenant < fin)
    {
        return Err(Refus::RechargeEnCours);
    }
    let cout = vaisseau.cout_amelioration(d, equipement);
    if tx < cout {
        return Err(Refus::TxInsuffisants);
    }
    // D971 (Preda, Q-K171) : pendant la prise en main, seul le passage du niveau 0 au niveau 1 est
    // immédiat, comme pour la colonie ; ensuite, la recharge s'applique toujours.
    let recharge = if tutoriel < TUTO_LIBRE && niveau == 0 {
        0
    } else {
        (vaisseau.recharge_amelioration_s(d, equipement) / vitesse_chantier).round() as i64
    };
    vaisseau.niveaux.insert(equipement.to_string(), niveau + 1);
    vaisseau.recharges.retain(|_, &mut fin| fin > maintenant);
    if recharge > 0 {
        vaisseau
            .recharges
            .insert(equipement.to_string(), maintenant + recharge);
    }
    etat.tx -= cout;
    Ok(())
}

/// `Action::RetirerContenu`.
pub(super) fn retirer_contenu(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
    position: &usize,
    equipement: &str,
    objet: &str,
) -> Result<(), Refus> {
    let choisie = flotte_arretee(etat, *flotte)?;
    let vaisseau = choisie
        .vaisseaux
        .get_mut(*position)
        .ok_or(Refus::EmplacementInconnu)?;
    vaisseau.sortir(equipement, objet)?;
    // D1417 : à la base, l'équipement d'une unité retourne à l'Entrepôt.
    let unite = vaisseau.est_unite(d);
    let base = etat.position(d);
    if unite && etat.flottes[*flotte].est_a(d, base) {
        etat.flottes[*flotte].debordee(d)?;
        etat.ajouter(objet, 1.0);
        return Ok(());
    }
    let choisie = &mut etat.flottes[*flotte];
    *choisie.soute.entry(objet.to_string()).or_insert(0.0) += 1.0;
    choisie.debordee(d)?;
    Ok(())
}

/// `Action::TransfererContenu`.
pub(super) fn transferer_contenu(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
    position: &usize,
    equipement: &str,
    objet: &str,
    vers: &usize,
) -> Result<(), Refus> {
    let choisie = flotte_arretee(etat, *flotte)?;
    if position == vers {
        return Err(Refus::DemandeInvalide);
    }
    if *position >= choisie.vaisseaux.len() || *vers >= choisie.vaisseaux.len() {
        return Err(Refus::EmplacementInconnu);
    }
    choisie.vaisseaux[*position].sortir(equipement, objet)?;
    choisie.vaisseaux[*vers].ranger(d, objet)
}

/// `Action::RepartirChargement`.
pub(super) fn repartir_chargement(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
    actif: &bool,
    maintenant: i64,
) -> Result<(), Refus> {
    let rang = *flotte;
    let f = etat.flottes.get_mut(rang).ok_or(Refus::DemandeInvalide)?;
    f.repartir = *actif;
    let en_route = f.saut.is_none()
        && !f.en_escorte()
        && f.trajet
            .as_ref()
            .is_some_and(|t| t.barrage.is_none() && t.arrivee > maintenant);
    if en_route {
        let ancien = f.trajet.clone().unwrap_or_else(|| unreachable!());
        let but = ancien.points.last().map_or([0.0, 0.0], |p| [p[0], p[1]]);
        // Le carburant pas encore brûlé revient d'abord dans la soute.
        let mut essai = etat.clone();
        essai.flottes[rang].arreter(maintenant);
        if let Some(mut trajet) = flottes::preparer(d, &essai, rang, but, maintenant) {
            trajet.attaque = ancien.attaque;
            essai.flottes[rang].partir(trajet, maintenant);
            etat.flottes[rang] = essai.flottes.swap_remove(rang);
        }
    }
    Ok(())
}

/// D2017 (Preda, 28/12 : « un bouton qui me propose de refaire le plein complet ») : ce que l'Entrepôt mettrait dans cette
/// flotte arrêtée à la base : du carburant plein la Cuve, les munitions de ses armes plein le Poste de combat (de quoi tirer
/// `plein_combats` combats pour une unité, dans son sac), et `plein_rations` rations par unité qui marche. Le véhicule qui
/// les reçoit ; aucun : la flotte se les partage.
pub fn plein_complet(
    d: &Donnees,
    etat: &EtatBase,
    flotte: usize,
) -> Vec<(Option<usize>, String, f64)> {
    let mut pris = Vec::new();
    let Some(f) = etat.flottes.get(flotte) else {
        return pris;
    };
    if f.vaisseaux.is_empty() || !f.est_a(d, etat.position(d)) {
        return pris;
    }
    let carburants = &d.flottes.vitesse.carburants;
    if let Some(objet) = carburants
        .iter()
        .map(|c| &c.objet)
        .find(|o| etat.stock(o) > EPSILON)
    {
        let place = (f.reservoir_max_kg(d) - f.liquides_kg(d)).max(0.0);
        let q = etat
            .stock(objet)
            .min(place / d.poids_kg(objet).max(1e-9))
            .floor();
        if q >= 1.0 {
            pris.push((None, objet.clone(), q));
        }
    }
    let regles = &d.flottes.unites;
    let commune = f.repartir || f.vaisseaux.len() < 2;
    let groupes: Vec<(Option<usize>, Vec<usize>)> = if commune {
        vec![(None, (0..f.vaisseaux.len()).collect())]
    } else {
        (0..f.vaisseaux.len()).map(|n| (Some(n), vec![n])).collect()
    };
    let a_pied = !f.vole(d);
    let mut stocks: std::collections::BTreeMap<String, f64> = std::collections::BTreeMap::new();
    for (qui, rangs) in groupes {
        let mut voulu: std::collections::BTreeMap<String, f64> = std::collections::BTreeMap::new();
        let mut poste = 0.0;
        let mut unites = 0;
        for v in rangs.iter().map(|&n| &f.vaisseaux[n]) {
            let mut tire: std::collections::BTreeMap<String, f64> =
                std::collections::BTreeMap::new();
            for (objet, q) in v.contenus.values().flatten() {
                if let Some((munition, kg)) = crate::combat::munition_de(d, objet) {
                    *tire.entry(munition).or_insert(0.0) += kg * q;
                }
            }
            let place = v.munitions_max_kg(d);
            poste += place;
            let unite = v.est_unite(d);
            unites += usize::from(unite);
            let total: f64 = tire.values().sum();
            for (munition, kg) in tire {
                let q = if unite {
                    kg * regles.plein_combats
                } else {
                    place * kg / total
                };
                *voulu.entry(munition).or_insert(0.0) += q;
            }
        }
        let (a_bord, au_poste, mut sac) = match qui {
            None => (
                &f.soute,
                f.munitions_au_poste_kg(d),
                f.soute_max_kg(d) - f.fret_kg(d),
            ),
            Some(n) => {
                let v = &f.vaisseaux[n];
                (
                    &v.soute,
                    v.munitions_au_poste_kg(d),
                    v.soute_max_kg(d) - v.fret_kg(d),
                )
            }
        };
        let mut poste = (poste - au_poste).max(0.0);
        let mut prendre = |objet: &str, manque: f64, place: f64| {
            let reste = stocks
                .entry(objet.to_string())
                .or_insert_with(|| etat.stock(objet));
            let q = (manque.min(*reste).min(place / d.poids_kg(objet).max(1e-9)) + 1e-6).floor();
            if q < 1.0 {
                return 0.0;
            }
            *reste -= q;
            pris.push((qui, objet.to_string(), q));
            q
        };
        for (munition, q) in voulu {
            let manque = q - a_bord.get(&munition).copied().unwrap_or(0.0);
            let place = if unites > 0 {
                poste + sac.max(0.0)
            } else {
                poste
            };
            let kg = prendre(&munition, manque, place) * d.poids_kg(&munition);
            sac -= (kg - poste).max(0.0);
            poste = (poste - kg).max(0.0);
        }
        if a_pied && unites > 0 {
            let mut manque = regles.plein_rations * unites as f64
                - regles
                    .repas
                    .aliments()
                    .map(|(o, _)| a_bord.get(o).copied().unwrap_or(0.0))
                    .sum::<f64>();
            for (objet, _) in regles.repas.aliments() {
                let q = prendre(objet, manque, sac.max(0.0));
                manque -= q;
                sac -= q * d.poids_kg(objet);
            }
        }
    }
    pris
}

/// `Action::RemplirReservoir` : D2017, le plein complet.
pub(super) fn remplir_reservoir(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
) -> Result<(), Refus> {
    let base = etat.position(d);
    flotte_sur_place(d, etat, *flotte, base)?;
    etat.flottes[*flotte].ranger(d);
    let pris = plein_complet(d, etat, *flotte);
    if pris.is_empty() {
        return Err(Refus::ReservoirPlein);
    }
    for (vehicule, objet, quantite) in pris {
        prendre(etat, &objet, quantite)?;
        let choisie = &mut etat.flottes[*flotte];
        match vehicule {
            Some(n) => choisie.charger_vehicule(d, n, &objet, quantite)?,
            None => *choisie.soute.entry(objet).or_insert(0.0) += quantite,
        }
    }
    Ok(())
}

/// D2038 (audit du 29/12, points 9 et 11 : armer le Fox se devinait, une douzaine de clics) : les pièces de sa soute et de
/// l'Entrepôt qui manquent à ce véhicule, dans l'ordre où elles se montent : les équipements indispensables, sa propulsion et
/// son moteur, une arme s'il n'en a pas, puis le pilote et les cellules qu'il faut. L'arme attend si elle le clouait au sol.
/// Rien : il ne manque rien, il n'y a rien pour lui, ou il n'est pas à la base.
pub fn pieces_utiles(d: &Donnees, etat: &EtatBase, flotte: usize, position: usize) -> Vec<String> {
    let Some(f) = etat.flottes.get(flotte) else {
        return Vec::new();
    };
    let Some(v) = f.vaisseaux.get(position) else {
        return Vec::new();
    };
    if v.est_unite(d) || f.trajet.is_some() || !f.est_a(d, etat.position(d)) {
        return Vec::new();
    }
    let mut stock = etat.entrepot.clone();
    for (objet, q) in &f.soute {
        *stock.entry(objet.clone()).or_insert(0.0) += q;
    }
    let arme = Choix::faire(d, v, stock.clone(), true);
    if arme.v.fonctionne(d).is_ok() {
        return arme.pieces;
    }
    Choix::faire(d, v, stock, false).pieces
}

/// Les pièces prises dans un stock, et le véhicule une fois monté.
struct Choix {
    stock: std::collections::BTreeMap<String, f64>,
    v: Vaisseau,
    pieces: Vec<String>,
}

impl Choix {
    fn faire(
        d: &Donnees,
        v: &Vaisseau,
        stock: std::collections::BTreeMap<String, f64>,
        armer: bool,
    ) -> Choix {
        let mut c = Choix {
            stock,
            v: v.clone(),
            pieces: Vec::new(),
        };
        for e in d.flottes.equipements.iter().filter(|e| e.requis) {
            if !c.v.equipements.contains(&e.id) {
                c.prendre(d, &e.id);
            }
        }
        c.propulser(d);
        if armer && !c.v.arme(d) {
            c.armer(d);
        }
        c.alimenter(d);
        c
    }

    fn prendre(&mut self, d: &Donnees, objet: &str) -> bool {
        if !self.stock.get(objet).is_some_and(|q| *q >= 1.0 - EPSILON) {
            return false;
        }
        if d.flottes.equipement(objet).is_some() {
            self.v.equipements.push(objet.to_string());
        } else if self.v.ranger(d, objet).is_err() {
            return false;
        }
        *self.stock.get_mut(objet).unwrap() -= 1.0;
        self.pieces.push(objet.to_string());
        true
    }

    /// Sa propulsion, celle d'usine de son type d'abord, et le moteur qui va dedans.
    fn propulser(&mut self, d: &Donnees) {
        if self.v.domaine(d).is_none() {
            let usine = d.flottes.vaisseau(&self.v.modele).map(|f| f.usine);
            let mut choix: Vec<_> = d
                .flottes
                .equipements
                .iter()
                .filter(|e| e.propulsion.is_some() && !e.unite)
                .collect();
            choix.sort_by_key(|e| e.propulsion != usine);
            let _ = choix.iter().any(|e| self.prendre(d, &e.id));
        }
        if self.v.sans_moteur(d) {
            let moteurs: Vec<String> = self
                .v
                .equipements
                .iter()
                .filter_map(|e| d.flottes.equipement(e))
                .filter(|e| e.propulsion.is_some())
                .flat_map(|e| e.accepte.clone())
                .collect();
            let _ = moteurs.iter().any(|m| self.prendre(d, m));
        }
    }

    /// Sa meilleure tourelle, et le Poste de combat qui la porte ; pas de Poste sans tourelle.
    fn armer(&mut self, d: &Donnees) {
        let Some(poste) = d
            .flottes
            .equipements
            .iter()
            .find(|e| e.munitions_kg > 0.0 && !e.unite)
        else {
            return;
        };
        let mut armes: Vec<_> = d
            .flottes
            .apports
            .iter()
            .filter(|a| a.puissance > 0.0 && self.v.porte(d, &a.objet))
            .collect();
        armes.sort_by(|a, b| b.puissance.total_cmp(&a.puissance));
        let avant = (self.stock.clone(), self.v.clone(), self.pieces.len());
        let monte = self.v.equipements.contains(&poste.id) || self.prendre(d, &poste.id);
        if !monte || !armes.iter().any(|a| self.prendre(d, &a.objet)) {
            (self.stock, self.v) = (avant.0, avant.1);
            self.pieces.truncate(avant.2);
        }
    }

    /// Les cellules d'énergie et le pilote qu'il lui faut : le plus modeste qui suffit. D2076 : jamais un équipier, c'est le
    /// colon qui choisit où monte Savanah ; ce geste l'installait en silence, et un autre véhicule se mettait à cartographier.
    fn alimenter(&mut self, d: &Donnees) {
        let mut cellules: Vec<_> = d.flottes.apports.iter().filter(|a| a.mw > 0.0).collect();
        cellules.sort_by(|a, b| b.mw.total_cmp(&a.mw));
        while self.v.apports(d).mw + 1e-9 < self.v.besoins(d).1
            && cellules.iter().any(|a| self.prendre(d, &a.objet))
        {}
        let equipier = |o: &str| d.flottes.equipiers.iter().any(|e| e.id == o);
        let mut pilotes: Vec<_> = d
            .flottes
            .apports
            .iter()
            .filter(|a| a.cpu > 0 && !equipier(&a.objet))
            .collect();
        while self.v.apports(d).cpu < self.v.besoins(d).0 {
            let manque = self.v.besoins(d).0 - self.v.apports(d).cpu;
            pilotes.sort_by_key(|a| {
                let juste = if a.cpu >= manque { a.cpu } else { 1000 - a.cpu };
                (a.cpu < manque, juste)
            });
            if !pilotes.iter().any(|a| self.prendre(d, &a.objet)) {
                break;
            }
        }
    }
}

/// `Action::EquiperVehicule`.
pub(super) fn equiper_vehicule(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: usize,
    position: usize,
) -> Result<(), Refus> {
    let base = etat.position(d);
    flotte_sur_place(d, etat, flotte, base)?;
    let pieces = pieces_utiles(d, etat, flotte, position);
    // La prise en main monte le Fox pas à pas.
    if etat.tutoriel < TUTO_LIBRE || pieces.is_empty() {
        return Err(Refus::ObjetAbsent);
    }
    for objet in pieces {
        if prendre_en_soute(&mut etat.flottes[flotte], &objet).is_err() {
            prendre(etat, &objet, 1.0)?;
        }
        let v = &mut etat.flottes[flotte].vaisseaux[position];
        if d.flottes.equipement(&objet).is_some() {
            v.equipements.push(objet);
        } else {
            v.ranger(d, &objet)?;
        }
    }
    match remplir_reservoir(d, etat, &flotte) {
        Err(Refus::ReservoirPlein) => Ok(()),
        fait => fait,
    }
}

/// `Action::RenommerVaisseau`.
pub(super) fn renommer_vaisseau(
    etat: &mut EtatBase,
    flotte: &usize,
    position: &usize,
    nom: &str,
) -> Result<(), Refus> {
    let nom: String = nom.chars().filter(|c| !c.is_control()).collect();
    let nom = nom.trim();
    if nom.chars().count() > NOM_VAISSEAU_MAX {
        return Err(Refus::DemandeInvalide);
    }
    let vaisseau = etat
        .flottes
        .get_mut(*flotte)
        .and_then(|f| f.vaisseaux.get_mut(*position))
        .ok_or(Refus::DemandeInvalide)?;
    vaisseau.nom = (!nom.is_empty()).then(|| nom.to_string());
    Ok(())
}

/// `Action::PasserStock`.
pub(super) fn passer_stock(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
    de: &usize,
    vers: &usize,
    objet: &str,
    quantite: &f64,
) -> Result<(), Refus> {
    let fiche = d.objet(objet).ok_or(Refus::DemandeInvalide)?;
    if !quantite_valide(*quantite) || (!fiche.vrac && quantite.fract() != 0.0) {
        return Err(Refus::QuantiteInvalide);
    }
    let choisie = etat
        .flottes
        .get_mut(*flotte)
        .ok_or(Refus::EmplacementVide)?;
    if choisie.trajet.is_some() || choisie.colis.is_some() {
        return Err(Refus::FlotteOccupee);
    }
    choisie.passer(d, *de, *vers, objet, *quantite)
}

/// `Action::DechargerObjet`.
pub(super) fn decharger_objet(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
    objet: &str,
    quantite: &f64,
    position: &Option<usize>,
) -> Result<(), Refus> {
    if !etat.connecte(IdBatiment::Quai) {
        return Err(Refus::DemandeInvalide);
    }
    let base = etat.position(d);
    flotte_sur_place(d, etat, *flotte, base)?;
    sortir_de_soute(d, etat, *flotte, *position, objet, *quantite)?;
    // À la Cuve pour un liquide, à l'Entrepôt pour le reste.
    etat.ajouter(objet, *quantite);
    // D1450 : l'Entrepôt prend toujours, en surcharge ; la Cuve, elle, ne déborde pas.
    if d.liquide(objet) {
        verifier_cuve(d, etat)?;
    }
    Ok(())
}

/// `Action::Decharger`.
pub(super) fn decharger(d: &Donnees, etat: &mut EtatBase, flotte: &usize) -> Result<(), Refus> {
    let tutoriel = etat.tutoriel;
    let choisie = {
        let base = etat.position(d);
        flotte_sur_place(d, etat, *flotte, base)?
    };
    if choisie.soute.is_empty() {
        return Err(Refus::EmplacementVide);
    }
    // Les survivants (D636) restent à bord : on les ramène dans une Métropole. D976 : hors prise en main, les
    // liquides restent au Réservoir (on les vide à part) ; D2018 : les munitions du Poste de combat aussi.
    let au_poste = choisie.munitions_au_poste(d);
    let garde =
        |objet: &str| flottes::passager(objet) || (tutoriel >= TUTO_LIBRE && d.liquide(objet));
    let (gardes, soute): (
        std::collections::BTreeMap<String, f64>,
        std::collections::BTreeMap<String, f64>,
    ) = std::mem::take(&mut choisie.soute)
        .into_iter()
        .partition(|(objet, _)| garde(objet));
    choisie.soute = gardes;
    let mut soute = soute;
    if tutoriel >= TUTO_LIBRE {
        for (objet, quantite) in au_poste {
            let trop = soute.remove(&objet).unwrap_or(0.0) - quantite;
            if trop > 1e-6 {
                soute.insert(objet.clone(), trop);
            }
            choisie.soute.insert(objet, quantite);
        }
    }
    if soute.is_empty() {
        return Err(Refus::EmplacementVide);
    }
    // D1307 : pendant la prise en main, son carburant va à la Centrale (après, les liquides restent à bord).
    // D1435 : ensuite, tout va à l'Entrepôt ; le joueur ravitaille sa Centrale lui-même.
    for (objet, quantite) in soute {
        if tutoriel < TUTO_LIBRE {
            etat.ranger_centrale(d, &objet, quantite);
        } else {
            etat.ajouter(&objet, quantite);
        }
    }
    // D1450 (Preda, 21/12 : « on doit pouvoir décharger à la base même si ça la surcharge ») : pas de limite ; l'état de
    // l'Entrepôt baisse avec sa surcharge, et celui de la colonie avec lui (bilan).
    if etat.tutoriel == TUTO_DECHARGER {
        etat.tutoriel = TUTO_RELANCER_PERIMETRE;
    }
    Ok(())
}
