//! Les flottes en route : trajets, sauts, secours, attaques : une fonction par action, appelée par `appliquer` (`actions.rs`).

use super::*;

/// `Action::Deplacer`.
pub(super) fn deplacer(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
    x: &f64,
    y: &f64,
    maintenant: i64,
) -> Result<(), Refus> {
    if flotte_arretee(etat, *flotte).is_err_and(|refus| refus != Refus::FlotteEnRoute) {
        return Err(Refus::EmplacementVide);
    }
    // Pendant un saut ou en escale, la flotte n'est pas sur la carte de Teide (D598).
    if etat.flottes[*flotte].saut.is_some() {
        return Err(Refus::FlotteEnRoute);
    }
    etat.flottes[*flotte].depart_possible(d)?;
    // D959 : avec un colis à bord, elle ne va qu'à sa gare.
    if crate::fret::colis_retient(d, &etat.flottes[*flotte], [*x, *y]) {
        return Err(Refus::FlotteOccupee);
    }
    if etat.flottes[*flotte]
        .prise_par_la_maree(d, etat.tutoriel, &etat.ruptures, maintenant)
        .is_some()
    {
        return Err(Refus::PriseParLaMaree);
    }
    // D1129 : à sec, elle ne part pas.
    let mut trajet = flottes::trajet_ou_refus(d, etat, *flotte, [*x, *y], maintenant)?;
    match etat.tutoriel {
        TUTO_ALLER_MISSION => etat.tutoriel = TUTO_EN_ROUTE_MISSION,
        TUTO_PARTIR_LIVRER => {
            // Une horde est sur le chemin : le Buggy n'ira jamais jusqu'à elle.
            let total = trajets::longueur(&trajet.points);
            let rayon = d.flottes.regles.rayon_horde_u;
            etat.horde = Some(trajets::point_a(&trajet.points, total * 0.6));
            trajet.barrage = Some((total * 0.6 - rayon - 20.0).max(0.0));
            etat.tutoriel = TUTO_ARRETER;
        }
        TUTO_CONTOURNER => etat.tutoriel = TUTO_EN_ROUTE_VILLE,
        TUTO_RENTRER => {
            // L'équipe de maintenance a fini de réparer la base pendant le voyage.
            etat.degats_pct = 0.0;
            etat.commandement.reparation = false;
            // D1357 (Preda, 20/12 : « si tu penses que c'est un point noir de les enlever puis les remettre, on peut
            // éviter ; c'était pour apprendre au joueur à réparer sa base ») : la réparation reste à faire par le
            // joueur (étapes 16 et 17) ; l'équipe reste au Chantier (D1558).
            // D1369 : le temps du retour, le joueur raffine ce que les robots ont sorti.
            etat.ajouter("minerai_brut", d.depart.arrivee.raffinage_minerai);
            etat.tutoriel = TUTO_RAFFINER;
        }
        _ => {}
    }
    let flotte = &mut etat.flottes[*flotte];
    flotte.partir(trajet, maintenant);
    Ok(())
}

/// `Action::Sauter`.
pub(super) fn sauter(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
    ville: &str,
    maintenant: i64,
) -> Result<(), Refus> {
    let planete = d.planete_de_ville(ville).ok_or(Refus::DemandeInvalide)?;
    let destination = d
        .flottes
        .saut
        .destination(&planete.id)
        .ok_or(Refus::HorsDePortee)?;
    let choisie = flotte_arretee(etat, *flotte)?;
    // D959 : pas de saut avec un colis à porter en gare.
    if choisie.colis.is_some() {
        return Err(Refus::FlotteOccupee);
    }
    // D981 : une station reste sur sa planète.
    if crate::stations::station(d, choisie).is_some() {
        return Err(Refus::StationSansSaut);
    }
    // D993 (Preda : « Logistique : pas d'hyperespace, peut utiliser l'Iris »).
    if crate::infrastructures::sans_hyperespace(d, choisie) {
        return Err(Refus::SansHyperespace);
    }
    if !choisie.vole(d) {
        return Err(Refus::NeVolePas);
    }
    choisie.depart_possible(d)?;
    // D1775 : encore au Quai, elle saute quand il a fini.
    let maintenant = maintenant.max(choisie.fin_du_quai());
    let duree = destination.duree_s(maintenant);
    // On ne part qu'avec de quoi revenir : le retour, s'il partait dès l'arrivée.
    // Puis le vol depuis le point où elle se pose jusqu'à la Métropole (D852).
    let arrivee = maintenant + d.flottes.saut.charge_s + duree + d.flottes.saut.approche_s;
    let retour = choisie.carburant_saut_kg(d, destination.duree_s(arrivee));
    // D1152 (Q-K236 : « tous les véhicules terrans consomment du carburant ») : le vol d'approche aussi.
    let aller = duree + d.flottes.saut.approche_s;
    if choisie.carburant_a_bord(d, "carburant") + EPSILON
        < choisie.carburant_saut_kg(d, aller) + retour
    {
        return Err(Refus::CarburantInsuffisant);
    }
    bruler_carburant(d, choisie, aller)?;
    // D852 : elle se pose au hasard sur la planète (toujours au même point pour ce départ).
    let atterrissage =
        flottes::point_d_arrivee(d, ville, maintenant, *flotte).ok_or(Refus::DemandeInvalide)?;
    // D844 : en volant de là à la Métropole, les Superviseurs de la planète la repèrent peut-être ; elle peut
    // passer derrière le relief (D326). Seule une flotte repérée qui donne l'alerte risque l'interception par
    // les bots (D599). D1174 (Q-K84) : tout en Furtif, ils la repèrent aussi, mais avec une chance extrêmement
    // basse.
    let repere = approche_reperee(
        d,
        ville,
        atterrissage,
        (arrivee, maintenant + *flotte as i64),
        choisie.facteur_reperage(d),
    );
    let alerte = repere && choisie.alerte_si_reperee(d, &planete.id);
    let risque_pct = if alerte {
        choisie.risque_si_reperee(d, &planete.id)
    } else {
        0.0
    };
    choisie.interception = None;
    choisie.saut = Some(flottes::Saut {
        ville: ville.to_string(),
        depart: maintenant,
        arrivee,
        retour: false,
        alerte,
        risque_pct,
        resolu: false,
        zone: None,
        raid: None,
        pillage: None,
        iris: false,
    });
    Ok(())
}

/// `Action::DeposerSurvivants`.
pub(super) fn deposer_survivants(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
    maintenant: i64,
) -> Result<(), Refus> {
    let choisie = flotte_arretee(etat, *flotte)?;
    // D1178 (Preda, 18/12 : « ramener à la Métropole ou à la Capitale ») : la Capitale les reçoit aussi.
    if !d
        .carte
        .villes
        .values()
        .copied()
        .chain(std::iter::once(d.carte.capitale))
        // D1778 (Preda, 25/12) : et les Résidences de l'État.
        .chain(crate::infrastructures::residences(d))
        .any(|lieu| choisie.est_a(d, lieu))
    {
        return Err(Refus::PasSurPlace);
    }
    let n = choisie.soute.remove("survivant").unwrap_or(0.0).round() as i64;
    if n <= 0 {
        return Err(Refus::EmplacementVide);
    }
    choisie.survivants_avant = None;
    let prime = n * d.evenements.regles.prime_survivant_tx;
    crate::tresor::devoir(etat, "prime_point", prime);
    crate::capitale::accorder(d, etat, "bon_samaritain", maintenant);
    // D1139 : un sauvetage rapporte de la réputation.
    let gain = n * d.capitale.reputation.survivant;
    crate::capitale::reputation(etat, "survivants", gain, maintenant);
    let note = crate::journal::Evenement::Survivants {
        nombre: n as u32,
        prime_tx: prime,
    };
    crate::journal::noter(etat, maintenant, note);
    Ok(())
}

/// `Action::LivrerFugitif`.
pub(super) fn livrer_fugitif(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
    maintenant: i64,
) -> Result<(), Refus> {
    let choisie = flotte_arretee(etat, *flotte)?;
    let mut lieux = d.carte.villes.values().chain([&d.carte.capitale]);
    if !lieux.any(|lieu| choisie.est_a(d, *lieu)) {
        return Err(Refus::PasSurPlace);
    }
    let n = choisie.soute.remove(crate::ouvrages::FUGITIF);
    let n = n.unwrap_or(0.0).round() as i64;
    if n <= 0 {
        return Err(Refus::EmplacementVide);
    }
    let prime = n * d.evenements.regles.prime_fugitif_tx;
    crate::tresor::devoir(etat, "prime_point", prime);
    let note = crate::journal::Evenement::FugitifLivre { prime_tx: prime };
    crate::journal::noter(etat, maintenant, note);
    Ok(())
}

/// `Action::VendreEscale`.
pub(super) fn vendre_escale(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
    maintenant: i64,
) -> Result<(), Refus> {
    // D630 : une flotte arrêtée dans une Métropole de Teide vend sa soute à l'acheteur de la
    // ville, au cours du jour (D582) ; pas de cargo, donc pas de course ni de Quai.
    let ici = etat.flottes.get(*flotte).and_then(|f| {
        if f.vaisseaux.is_empty() || f.escale(maintenant).is_some() {
            return None;
        }
        d.carte
            .villes
            .iter()
            .find(|(_, lieu)| f.est_a(d, **lieu))
            .map(|(id, _)| id.clone())
    });
    if let Some(ville) = ici {
        // D829 : une Métropole sabotée à 0 % ne rachète plus rien.
        if etat
            .structures_hs
            .contains(&crate::superviseurs::metropole(&ville))
        {
            return Err(Refus::StructureHorsService);
        }
        let acheteur = d.ville(&ville).ok_or(Refus::PasSurPlace)?.acheteur.clone();
        let mut prix_du_jour = std::collections::BTreeMap::new();
        for objet in etat.flottes[*flotte].soute.keys() {
            if let Some(prix) = d.rachat(objet, &acheteur).filter(|_| objet != "carburant") {
                prix_du_jour.insert(
                    objet.clone(),
                    prix * cours_du_jour(d, etat, &ville, objet, maintenant),
                );
            }
        }
        if prix_du_jour.is_empty() {
            return Err(Refus::PasRachete);
        }
        let soute = &mut etat.flottes[*flotte].soute;
        let mut valeur = 0.0;
        let mut dechets = 0.0;
        for (objet, prix) in &prix_du_jour {
            let q = soute.remove(objet).unwrap_or(0.0);
            valeur += q * prix;
            dechets += crate::capitale::dechets_attendus(d, objet, q);
        }
        // D658 : ces ventes à Teide laissent supposer des déchets.
        etat.dechets_attendus_kg += dechets;
        let brut_tx = (valeur + 1e-9).floor() as i64;
        // D985 : une part de la vente rembourse les prêts.
        let taxe_tx = brut_tx * d.metropole.regles.taxe_pct / 100;
        etat.tx += crate::prets::sur_vente(d, etat, brut_tx - taxe_tx, maintenant);
        crate::tresor::percevoir(etat, taxe_tx);
        return Ok(());
    }
    let (choisie, ville) = flotte_en_escale(etat, *flotte, maintenant)?;
    let soute = choisie.soute.clone();
    // L'exotique étranger au cours du stock de la Métropole (D287), qu'il fait monter ; celui de
    // la planète à son prix fixe (D283) ; le reste à son prix chez Sellr, au cours du jour de la
    // ville. Pas de cargo : pas de course.
    let mut valeur = 0.0;
    let mut vendus = Vec::new();
    for (objet, &quantite) in &soute {
        if objet == "carburant" {
            continue;
        }
        let v =
            crate::exotique::vendre(d, etat, &ville, objet, quantite, maintenant).or_else(|| {
                d.rachat_exotique(&ville, objet, 0.0)
                    .or_else(|| {
                        d.rachat(objet, "sellr")
                            .map(|p| p * d.cours(&ville, objet, maintenant))
                    })
                    .map(|p| p * quantite)
            });
        if let Some(v) = v {
            valeur += v;
            vendus.push(objet.clone());
        }
    }
    if vendus.is_empty() {
        return Err(Refus::PasRachete);
    }
    for objet in vendus {
        etat.flottes[*flotte].soute.remove(&objet);
    }
    let brut_tx = (valeur + 1e-9).floor() as i64;
    // D985 : une part de la vente rembourse les prêts.
    let taxe_tx = brut_tx * d.metropole.regles.taxe_pct / 100;
    etat.tx += crate::prets::sur_vente(d, etat, brut_tx - taxe_tx, maintenant);
    crate::tresor::percevoir(etat, taxe_tx);
    Ok(())
}

/// `Action::Attaquer`.
pub(super) fn attaquer(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
    ruche: &usize,
    maintenant: i64,
) -> Result<(), Refus> {
    let lieu = crate::combat::lieu_ruche(d, etat, *ruche).ok_or(Refus::DemandeInvalide)?;
    if crate::combat::repousse(d, etat, *ruche, maintenant) {
        return Err(Refus::RucheDetruite);
    }
    let choisie = flotte_arretee(etat, *flotte)?;
    if !choisie.est_a(d, lieu) {
        return Err(Refus::PasSurPlace);
    }
    crate::combat::prete_a_tirer(d, choisie)?;
    crate::combat::livrer(d, etat, *flotte, *ruche, maintenant);
    Ok(())
}

/// `Action::AllerAttaquer`.
pub(super) fn aller_attaquer(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
    ruche: &usize,
    maintenant: i64,
) -> Result<(), Refus> {
    let lieu = crate::combat::lieu_ruche(d, etat, *ruche).ok_or(Refus::DemandeInvalide)?;
    if crate::combat::repousse(d, etat, *ruche, maintenant) {
        return Err(Refus::RucheDetruite);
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
    trajet.attaque = Some(*ruche);
    let flotte = &mut etat.flottes[*flotte];
    flotte.partir(trajet, maintenant);
    Ok(())
}

/// `Action::Remorquer`.
pub(super) fn remorquer(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
    maintenant: i64,
) -> Result<(), Refus> {
    let base = etat.position(d);
    let f = etat
        .flottes
        .get(*flotte)
        .filter(|f| !f.vaisseaux.is_empty())
        .ok_or(Refus::EmplacementVide)?;
    // D1129 : prise par la marée, ou à sec (pas assez de carburant pour rentrer) ; D2035 : ou en panne.
    let prise = f
        .prise_par_la_maree(d, etat.tutoriel, &etat.ruptures, maintenant)
        .is_some();
    if !prise
        && (f.trajet.is_some()
            || f.saut.is_some()
            || f.est_a(d, base)
            || !(f.en_panne(d) || flottes::a_sec_pour(d, etat, *flotte, base, maintenant)))
    {
        return Err(Refus::PasPrise);
    }
    let prix = d.flottes.regles.remorquage_tx;
    if etat.tx < prix {
        return Err(Refus::TxInsuffisants);
    }
    etat.tx -= prix;
    let f = &mut etat.flottes[*flotte];
    f.arreter(maintenant);
    f.position = base;
    // D1129 (Preda, Q-K188 : « Galérien automatique pour une flotte bloquée ») : à sec, remorquée.
    if !prise {
        crate::capitale::accorder(d, etat, "galerien", maintenant);
    }
    Ok(())
}

/// `Action::ReparerVehicules`.
pub(super) fn reparer_vehicules(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
) -> Result<(), Refus> {
    let base = etat.position(d);
    let points: f64 = {
        let choisie = flotte_arretee(etat, *flotte)?;
        if !choisie.est_a(d, base) {
            return Err(Refus::PasSurPlace);
        }
        choisie.vaisseaux.iter().map(|v| v.degats_pct).sum()
    };
    if points <= 0.0 {
        return Err(Refus::RienAReparer);
    }
    let cout = (points * d.flottes.combat.reparation_tx_par_point - 1e-9).ceil() as i64;
    if etat.tx < cout {
        return Err(Refus::TxInsuffisants);
    }
    etat.tx -= cout;
    for v in &mut etat.flottes[*flotte].vaisseaux {
        v.degats_pct = 0.0;
    }
    Ok(())
}

/// `Action::RentrerSaut`.
pub(super) fn rentrer_saut(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
    maintenant: i64,
) -> Result<(), Refus> {
    let (choisie, ville) = flotte_en_escale(etat, *flotte, maintenant)?;
    // D992 : venue par l'Iris sans voler, elle rentre par l'Iris.
    if !choisie.vole(d) {
        return Err(Refus::NeVolePas);
    }
    // D993 : un Logistique non plus.
    if crate::infrastructures::sans_hyperespace(d, choisie) {
        return Err(Refus::SansHyperespace);
    }
    let planete = d.planete_de_ville(&ville).ok_or(Refus::DemandeInvalide)?;
    let destination = d
        .flottes
        .saut
        .destination(&planete.id)
        .ok_or(Refus::HorsDePortee)?;
    choisie.depart_possible(d)?;
    let maintenant = maintenant.max(choisie.fin_du_quai());
    let duree = destination.duree_s(maintenant);
    bruler_carburant(d, choisie, duree)?;
    choisie.saut = Some(flottes::Saut {
        ville,
        depart: maintenant,
        arrivee: maintenant + d.flottes.saut.charge_s + duree,
        retour: true,
        alerte: false,
        risque_pct: 0.0,
        resolu: true,
        zone: None,
        raid: None,
        pillage: None,
        iris: false,
    });
    Ok(())
}

/// `Action::Arreter`.
pub(super) fn arreter(etat: &mut EtatBase, flotte: &usize, maintenant: i64) -> Result<(), Refus> {
    let flotte = etat
        .flottes
        .get_mut(*flotte)
        .filter(|f| f.trajet.is_some())
        .ok_or(Refus::DemandeInvalide)?;
    if flotte.en_escorte() {
        return Err(Refus::FlotteOccupee);
    }
    flotte.arreter(maintenant);
    if etat.tutoriel == TUTO_ARRETER {
        etat.tutoriel = TUTO_CONTOURNER;
    }
    Ok(())
}

/// `Action::Recuperer`.
pub(super) fn recuperer(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
    maintenant: i64,
) -> Result<(), Refus> {
    let mission = etat
        .mission
        .as_ref()
        .and_then(|id| crate::missions::trouver(d, etat, id, maintenant));
    let mission = mission.ok_or(Refus::DemandeInvalide)?;
    // PROVISOIRE : les missions plus dures demandent des combats, pas encore écrits (D1347 : marquées avant).
    if mission.niveau > d.missions.niveau_jouable && mission.toxine.is_none() {
        return Err(Refus::MissionTropDure);
    }
    let flotte = flotte_sur_place(d, etat, *flotte, mission.retrait)?;
    if flotte.mission.is_some() {
        return Err(Refus::DemandeInvalide);
    }
    // D1438 : une flotte pleine prend quand même la caisse, en surcharge.
    if flotte.fret_kg(d) + mission.poids_kg > flotte.soute_limite_kg(d) + EPSILON {
        return Err(Refus::SoutePleine);
    }
    flotte.mission = Some(mission.id.clone());
    if etat.tutoriel == TUTO_RECUPERER {
        etat.tutoriel = TUTO_PARTIR_LIVRER;
    }
    Ok(())
}

/// `Action::Livrer`.
pub(super) fn livrer(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
    maintenant: i64,
) -> Result<(), Refus> {
    let portee = flotte_arretee(etat, *flotte)?.mission.clone();
    let mission = portee
        .and_then(|id| crate::missions::trouver(d, etat, &id, maintenant))
        .ok_or(Refus::DemandeInvalide)?;
    // D1588 : une dose de toxine : versée dans le nid, elle réveille une horde ; l'étape n'est faite qu'une fois
    // cette horde repoussée.
    if let Some(dose) = &mission.toxine {
        flotte_sur_place(d, etat, *flotte, mission.livraison)?;
        match crate::toxine::empeche(d, etat, dose, maintenant) {
            Some(crate::toxine::EmpecheToxine::Attaque) => return Err(Refus::HordeDejaLa),
            Some(crate::toxine::EmpecheToxine::Repos) => return Err(Refus::ToxineRepos),
            None => {}
        }
        let ruche = crate::toxine::nid(d, etat, dose, maintenant).ok_or(Refus::DemandeInvalide)?;
        etat.flottes[*flotte].mission = None;
        if etat.mission.as_ref() == Some(&mission.id) {
            etat.mission = None;
        }
        etat.toxine = crate::toxine::EtatToxine {
            nid: None,
            versee: Some(crate::toxine::DoseVersee {
                mission: mission.id.clone(),
                ruche,
                le: maintenant,
            }),
            le: Some(maintenant),
        };
        return Ok(());
    }
    flotte_sur_place(d, etat, *flotte, mission.livraison)?.mission = None;
    crate::tresor::devoir(etat, "prime_point", mission.prime_tx);
    // D1435 : pendant la prise en main seulement, droit à la Centrale.
    if etat.tutoriel < TUTO_LIBRE {
        etat.ranger_centrale(d, "charbon", mission.charbon_kg);
    } else {
        etat.ajouter("charbon", mission.charbon_kg);
    }
    etat.missions_faites.push(mission.id.clone());
    if etat.mission.as_ref() == Some(&mission.id) {
        etat.mission = None;
    }
    if etat.tutoriel == TUTO_LIVRER {
        crate::choix::livrer(d, etat);
        etat.tutoriel = TUTO_ACHETER_CARBURANT;
    }
    Ok(())
}

/// `Action::AcheterSurPlace`.
pub(super) fn acheter_sur_place(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
    objet: &str,
    quantite: &f64,
    maintenant: i64,
) -> Result<(), Refus> {
    let fiche = d.objet(objet).ok_or(Refus::PasEnVente)?;
    let article = d.article_achat(objet).filter(|a| a.achat.is_some());
    let prix = article.and_then(|a| a.achat);
    if article.is_some_and(|a| !a.ouvert_a(etat.ligue)) {
        return Err(Refus::ReserveLigue);
    }
    if let Some(a) = article {
        a.encore_vendu(etat)?;
    }
    if !quantite_valide(*quantite) || (!fiche.vrac && quantite.fract() != 0.0) {
        return Err(Refus::QuantiteInvalide);
    }
    // La ville où la flotte est arrêtée : son cours du jour (D582). Pas de livraison, mais
    // la taxe sur les combustibles reste due.
    let escale = etat
        .flottes
        .get(*flotte)
        .and_then(|f| f.escale(maintenant))
        .map(str::to_string);
    let en_escale = escale.is_some();
    let ici = if let Some(ville) = escale {
        ville
    } else {
        let choisie = flotte_arretee(etat, *flotte)?;
        d.carte
            .villes
            .iter()
            .find(|(_, lieu)| choisie.est_a(d, **lieu))
            .map(|(id, _)| id.clone())
            .ok_or(Refus::PasSurPlace)?
    };
    // Sans article en vente : l'exotique de la planète, seulement pour une flotte venue
    // d'ailleurs, en escale dans une de ses Métropoles (D601).
    let unitaire = match prix {
        Some(prix) => prix * cours_du_jour(d, etat, &ici, objet, maintenant),
        None if en_escale
            && d.planete_de_ville(&ici)
                .is_some_and(|p| p.exotique == *objet) =>
        {
            d.metropole.exotique.achat_chez_soi_tx
        }
        None => return Err(Refus::PasEnVente),
    };
    let montant = prix_achat(*quantite, unitaire);
    // D649 : une flotte d'une autre planète, aux compagnies de celle-ci : la loi de son Parlement.
    let planete_ici = d.planete_de_ville(&ici).map(|p| p.id.clone());
    let taxe_parlement = match (&planete_ici, prix.is_some() && en_escale) {
        (Some(p), true) => {
            let lois = crate::parlement::lois_de(etat, p);
            if !lois.traders_ouverts {
                return Err(Refus::TradersInterdits);
            }
            montant * i64::from(lois.taxe_traders_pct) / 100
        }
        _ => 0,
    };
    let taxe = if fiche.categorie == "combustible" {
        taxe_combustible(d, etat, montant)
    } else {
        0
    };
    let cout = montant + taxe_parlement + taxe;
    if etat.tx < cout {
        return Err(Refus::TxInsuffisants);
    }
    let recrues = recrues_voulues(d, objet, *quantite);
    verifier_recrues(etat, recrues)?;
    let choisie = etat
        .flottes
        .get_mut(*flotte)
        .ok_or(Refus::EmplacementVide)?;
    let poids = quantite * fiche.poids_kg;
    if !choisie.a_la_place(d, objet, poids) {
        return Err(if fiche.liquide {
            Refus::ReservoirPlein
        } else {
            Refus::SoutePleine
        });
    }
    *choisie.soute.entry(objet.to_string()).or_insert(0.0) += quantite;
    if recrues > 0.0 {
        etat.ajouter(&crate::caserne::cle(), -recrues);
    }
    etat.tx -= cout;
    crate::tresor::percevoir(etat, taxe);
    if let Some(p) = planete_ici {
        crate::parlement::verser(etat, &p, taxe_parlement);
    }
    if etat.tutoriel == TUTO_ACHETER_CARBURANT {
        etat.tutoriel = TUTO_RENTRER;
    }
    Ok(())
}

/// `Action::RecupererInteret`.
pub(super) fn recuperer_interet(
    d: &Donnees,
    etat: &mut EtatBase,
    flotte: &usize,
    numero: &u32,
    maintenant: i64,
) -> Result<(), Refus> {
    let rang = etat
        .points_interet
        .iter()
        .position(|p| p.numero == *numero)
        .ok_or(Refus::DemandeInvalide)?;
    let mut point = etat.points_interet[rang].clone();
    // D1133 : un autre colon a déjà ramassé le trésor de cette tempête.
    if point
        .tempete
        .as_ref()
        .is_some_and(|t| etat.tresors_pris.contains(t))
    {
        return Err(Refus::InteretPerdu);
    }
    // D1870, D1878 : un camp perdu reste à prendre, un moment.
    if crate::appels::recuperer(d, etat, *flotte, &mut point)? {
        etat.points_interet.retain(|p| p.numero != *numero);
        crate::quetes::point_pris(d, etat, &point, maintenant);
    } else {
        // D1873 : un filon garde ce qui n'en est pas sorti.
        etat.points_interet[rang] = point;
    }
    Ok(())
}
