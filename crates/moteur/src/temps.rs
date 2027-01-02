//! Le temps qui passe : [`avancer`] amène une base de sa dernière date connue à « maintenant ».
//!
//! Pas de boucle à la seconde (PLAN-RUST §0.4). Entre deux « points de rupture », tous les
//! débits sont constants ([`crate::bilan`]) : on calcule quand arrive le prochain point de rupture
//! (un stock vide, un combustible épuisé, l'Entrepôt qui franchit un seuil…), on saute jusque-là,
//! on recalcule, et on recommence. Le résultat est le même que la durée soit parcourue d'un seul
//! coup ou en mille morceaux, joueur connecté ou non.

use crate::bilan::{self, Bilan};
use crate::donnees::Donnees;
use crate::etat::{EtatBase, EPSILON};
use crate::types::IdBatiment;

/// Pas maximal pendant un surcadençage : l'usure fait baisser l'état en continu, on la suit
/// par petits pas (comme le banc d'essai, qui avance par pas de 3 minutes au plus).
const PAS_USURE_H: f64 = 0.05;
/// Pas minimal, pour toujours avancer.
const PAS_MIN_H: f64 = 1e-9;
/// Garde-fou : nombre maximal de morceaux pour un seul appel.
const MORCEAUX_MAX: u32 = 200_000;

/// Fait avancer la base jusqu'à `maintenant` (secondes). Ne fait rien si l'état est déjà plus récent.
pub fn avancer(etat: &mut EtatBase, maintenant: i64) {
    avancer_avec(etat.donnees(), etat, maintenant);
}

pub fn avancer_avec(d: &Donnees, etat: &mut EtatBase, maintenant: i64) {
    // D1768 : ce qui a changé sans se dire (un versement du serveur), puis ce que le temps a coûté ou rapporté.
    let present = maintenant >= etat.calcule_le;
    if present {
        crate::transactions::relever(etat, maintenant, "divers", None);
    }
    avancer_tout(d, etat, maintenant);
    if present {
        crate::transactions::relever(etat, maintenant, "divers", None);
    }
    // D1424 : chaque véhicule porte ce qu'il a reçu.
    for f in &mut etat.flottes {
        f.ranger(d);
    }
}

fn avancer_tout(d: &Donnees, etat: &mut EtatBase, maintenant: i64) {
    etat.mettre_a_jour();
    // D1844 : les missiles arrivés rendent leur emplacement de flotte (le serveur joue leur frappe).
    crate::tirs::liberer(etat, maintenant, None);
    // D1850 : les dividendes de ses actions, et celles qui arrivent sur une autre planète.
    crate::bourse::avancer(d, etat, etat.calcule_le, maintenant);
    // D1873 : les filons extraits, les réparations finies.
    crate::ouvrages::avancer(d, etat, maintenant);
    // D1859 : le train en tournée livre et se fait payer, gare après gare.
    crate::tournees::avancer(etat, maintenant);
    // D1862 : les escortes : attaques subies, parts touchées, retours.
    crate::escortes::avancer(d, etat, maintenant);
    // D1861 : une flotte sortie de la base aura droit à son entretien au retour.
    for f in &mut etat.flottes {
        f.sortie |= f.trajet.is_some() || f.saut.is_some();
    }
    // D1338 : la Caserne a formé ses recrues.
    crate::caserne::former(d, etat, etat.calcule_le, maintenant);
    // D952 : les flottes parties piller un train ont rencontré le train.
    crate::pillages::rentrer(d, etat, maintenant);
    // D959 : les flottes qui portent un colis l'ont déposé en gare (ou perdu).
    crate::fret::suivre_colis(d, etat, maintenant);
    // D876 : le palier du programme d'aide atteint, la Capitale prévient (le préavis court à partir d'ici).
    crate::reseaux::verifier_aide(d, etat, maintenant.max(etat.calcule_le));
    // La saison change le lundi (D632) : le Canal Radio annonce celle qui commence.
    let depuis = etat.calcule_le;
    let saison = crate::saisons::saison(maintenant);
    if maintenant > depuis
        && etat.tutoriel >= crate::etat::TUTO_LIBRE
        && crate::saisons::saison(depuis) != saison
    {
        let debut = crate::saisons::fin_saison(maintenant) - crate::saisons::SEMAINE_S;
        crate::journal::noter(etat, debut, crate::journal::Evenement::Saison { saison });
    }
    // La Tempête solaire (D815) : le Canal Radio annonce la dernière qui a commencé.
    if maintenant > depuis && etat.tutoriel >= crate::etat::TUTO_LIBRE {
        if let Some(&(debut, fin)) = crate::dangers::solaires_entre(d, depuis, maintenant)
            .iter()
            .filter(|&&(debut, _)| debut > depuis && debut <= maintenant)
            .max_by_key(|&&(debut, _)| debut)
        {
            crate::journal::noter(
                etat,
                debut,
                crate::journal::Evenement::TempeteSolaire { fin },
            );
        }
    }
    // D1131 : le sol vibre sous la flotte qu'un ver va chasser.
    if maintenant > depuis && etat.tutoriel >= crate::etat::TUTO_LIBRE {
        for (quand, flotte) in crate::vers::vibrations(d, etat, depuis, maintenant) {
            crate::journal::noter(
                etat,
                quand,
                crate::journal::Evenement::Vibrations { flotte },
            );
        }
    }
    // D1130 : la météo annonce le Blackout la veille (24 h avant son début).
    if maintenant > depuis && etat.tutoriel >= crate::etat::TUTO_LIBRE {
        let veille = 86_400;
        for (debut, fin) in crate::reseaux::blackouts_entre(d, depuis + veille, maintenant + veille)
        {
            crate::journal::noter(
                etat,
                debut - veille,
                crate::journal::Evenement::BlackoutAnnonce { debut, fin },
            );
        }
    }
    // Le Blackout (D811) : le Canal Radio annonce le dernier qui a commencé.
    if maintenant > depuis && etat.tutoriel >= crate::etat::TUTO_LIBRE {
        if let Some(&(debut, fin)) = crate::reseaux::blackouts_entre(d, depuis, maintenant).last() {
            let abonne = crate::reseaux::alimente(d, etat, "electricite", debut)
                || crate::reseaux::alimente(d, etat, "gaz", debut);
            crate::journal::noter(
                etat,
                debut,
                crate::journal::Evenement::Blackout { fin, abonne },
            );
        }
    }
    // Les camps de marché noir (D638) : découverts en passant, le long des chemins pas encore effacés.
    if maintenant > depuis && etat.tutoriel >= crate::etat::TUTO_LIBRE {
        crate::marche_noir::reperer(d, etat, depuis, maintenant);
        // Les inspections de la base par la Capitale (D657, D658).
        crate::capitale::controler(d, etat, depuis, maintenant);
    }
    // Les événements publics (D636) : le Canal Radio annonce ceux qui ont commencé et durent encore.
    if maintenant > depuis && etat.tutoriel >= crate::etat::TUTO_LIBRE {
        for b in crate::evenements::actifs(d, &etat.activite.clone(), maintenant) {
            if b.debut > depuis && b.id.ends_with("-0") {
                let note = crate::journal::Evenement::Annonce {
                    sorte: b.sorte,
                    point: b.centre,
                };
                crate::journal::noter(etat, b.debut, note);
            }
        }
    }
    // Les commandes des Métropoles (D289) : publiées le lundi, remplies à 80 %.
    if maintenant > depuis && etat.tutoriel >= crate::etat::TUTO_LIBRE {
        crate::commandes_metropoles::annoncer(d, etat, depuis, maintenant);
    }
    // La marée change (D299) : le Canal Radio annonce la dernière, pas toutes celles d'une longue absence.
    if maintenant > depuis
        && etat.tutoriel >= crate::etat::TUTO_LIBRE
        && crate::marees::fin_maree(depuis) <= maintenant
    {
        let maree = crate::marees::maree(maintenant);
        let debut = crate::marees::debut_maree(maintenant);
        let ev = crate::journal::Evenement::Maree {
            haute: maree != crate::marees::Maree::Mi,
            maree: Some(maree),
        };
        crate::journal::noter(etat, debut, ev);
        // D695 : les flottes arrêtées que la mer a recouvertes à ce changement.
        for rang in 0..etat.flottes.len() {
            let flotte = &etat.flottes[rang];
            let arretee = flotte
                .trajet
                .as_ref()
                .is_none_or(|t| t.fin().is_some_and(|f| f < debut));
            if let Some(liberation) = flotte
                .prise_par_la_maree(d, etat.tutoriel, &etat.ruptures, debut)
                .filter(|_| arretee)
            {
                let ev = crate::journal::Evenement::PriseParLaMaree {
                    flotte: rang,
                    liberation,
                };
                crate::journal::noter(etat, debut, ev);
            }
        }
    }
    if maintenant > etat.calcule_le {
        // L'équipage arrive à la fin de la prise en main (D609).
        crate::equipage::accueillir(d, etat, etat.calcule_le);
    }
    // D1651 : une recherche de profondeur lancée avant l'Excavation à creuser reçoit son étage.
    crate::excavation::ouvrir_chantier(d, etat, etat.calcule_le);
    // On s'arrête à chaque arrivée de cargo : le paiement tombe à cet instant-là (D529). Et à
    // l'arrivée d'une vague de l'Essaim : ses dégâts comptent dès cet instant (D607).
    loop {
        let cargo = etat
            .commandes
            .iter()
            .filter(|c| !c.scripte)
            .map(|c| c.arrivee)
            .filter(|&arrivee| arrivee <= maintenant)
            .min();
        let vague = etat
            .vague
            .as_ref()
            .map(|v| v.arrivee)
            .filter(|&arrivee| arrivee <= maintenant);
        // D644 : avec le plein automatique de LePlein, on regarde la Centrale toutes les heures.
        let plein = crate::leplein::actif(etat, etat.calcule_le)
            .then(|| (etat.calcule_le.div_euclid(3600) + 1) * 3600)
            .filter(|&h| h <= maintenant);
        // D860 : les factures des réseaux, chaque jour et à la fin d'un abonnement.
        let facture = crate::reseaux::prochaine_facture(d, etat).filter(|&f| f <= maintenant);
        // D986 : la fin d'une location (les ROBX loués quittent la Foreuse, l'équipe quitte le Chantier).
        // D988 : la fin d'une recherche (une profondeur s'ouvre).
        let location = crate::locations::prochaine_fin(etat)
            .into_iter()
            .chain(crate::recherches::prochaine_fin(etat))
            .min()
            .filter(|&f| f <= maintenant);
        // D1420 : une flotte et une horde se croisent.
        let premier = [cargo, vague, plein, facture, location]
            .into_iter()
            .flatten()
            .min();
        if let Some(r) =
            crate::rencontres::prochaine(d, etat, premier.unwrap_or(maintenant).min(maintenant))
        {
            let t = r.0.max(etat.calcule_le);
            avancer_sans_cargo(d, etat, t);
            etat.arriver(d, t);
            crate::rencontres::jouer(d, etat, r);
            continue;
        }
        // D1180 : la colonie devient abandonnée : on s'arrête à cette heure, elle cesse ensuite de se réparer.
        let abandon =
            crate::abandon::debut(d, etat).filter(|&a| a > etat.calcule_le && a <= maintenant);
        if let Some(a) = abandon.filter(|&a| {
            cargo.is_none_or(|c| a <= c)
                && vague.is_none_or(|v| a <= v)
                && plein.is_none_or(|p| a <= p)
                && facture.is_none_or(|x| a <= x)
                && location.is_none_or(|l| a <= l)
        }) {
            avancer_sans_cargo(d, etat, a);
            etat.arriver(d, a);
            continue;
        }
        if let Some(f) = location.filter(|&f| {
            cargo.is_none_or(|c| f <= c)
                && vague.is_none_or(|v| f <= v)
                && plein.is_none_or(|p| f <= p)
                && facture.is_none_or(|x| f <= x)
        }) {
            let f = f.max(etat.calcule_le);
            avancer_sans_cargo(d, etat, f);
            etat.arriver(d, f);
            crate::locations::expirer(etat, f);
            crate::recherches::finir(d, etat, f);
            continue;
        }
        if let Some(f) = facture.filter(|&f| {
            cargo.is_none_or(|c| f <= c)
                && vague.is_none_or(|v| f <= v)
                && plein.is_none_or(|p| f <= p)
        }) {
            let f = f.max(etat.calcule_le);
            avancer_sans_cargo(d, etat, f);
            etat.arriver(d, f);
            crate::reseaux::facturer(d, etat, f);
            continue;
        }
        match (cargo, vague) {
            (Some(c), v) if v.is_none_or(|v| c <= v) && plein.is_none_or(|p| c <= p) => {
                avancer_sans_cargo(d, etat, c);
                etat.livrer(d, c);
            }
            (_, Some(v)) if plein.is_none_or(|p| v <= p) => {
                avancer_sans_cargo(d, etat, v);
                etat.arriver(d, v);
                crate::combat::arrivee_vague(d, etat);
            }
            _ => match plein {
                Some(p) => {
                    avancer_sans_cargo(d, etat, p);
                    etat.arriver(d, p);
                    crate::leplein::verifier(d, etat, p);
                }
                None => break,
            },
        }
    }
    avancer_sans_cargo(d, etat, maintenant);
    etat.arriver(d, maintenant);
    crate::leplein::verifier(d, etat, maintenant);
    // La forme de l'équipage est écrite à cette heure (D609).
    crate::equipage::regler_tous(d, etat, maintenant);
    crate::interet::expirer(etat, maintenant);
    // D1870 : les camps et les sauvetages de ce colon.
    crate::appels::naitre(d, etat, depuis, maintenant);
    // D1433 : les denrées de l'Entrepôt vieillissent.
    crate::cuisine::conserver(d, etat, maintenant);
    // D1651 : ce qui attend au pied du monte-charge entre à l'Entrepôt.
    crate::excavation::verser(d, etat);
    // D1616 : les commandes du jour des Workers.
    crate::commandes_jour::publier(d, etat, maintenant);
    // D1636 : et leurs commandes spéciales, chaque semaine.
    crate::speciales::publier(d, etat, maintenant);
    if maintenant > depuis && etat.tutoriel >= crate::etat::TUTO_LIBRE {
        crate::stockage::alerter(d, etat, maintenant);
    }
}

fn avancer_sans_cargo(d: &Donnees, etat: &mut EtatBase, maintenant: i64) {
    if maintenant <= etat.calcule_le {
        return;
    }
    let mut reste_h = (maintenant - etat.calcule_le) as f64 / 3600.0;
    let mut morceaux = 0;
    // D1623 : ce que le colon vient de commander ou de livrer se met au travail tout de suite, pas au pas suivant.
    crate::ateliers::suivre(d, etat);
    while reste_h > 0.0 && morceaux < MORCEAUX_MAX {
        let bilan = bilan::calculer_avec(d, etat);
        let pas = prochain_pas(d, etat, &bilan).min(reste_h);
        // D1539 : un stockage presque plein s'annonce à l'heure où il l'est devenu, pas à celle du calcul.
        let ici = maintenant - (reste_h * 3600.0).round() as i64;
        let avant = crate::stockage::a_surveiller(d, etat, ici);
        appliquer(d, etat, &bilan, pas);
        crate::stockage::franchis(d, etat, &avant, ici, pas);
        // D974 : le bouclier se recharge.
        crate::dome::recharger(d, etat, pas);
        // D2061 : les Robx creusent les tranchées et montent les pièges.
        crate::tranchees::chantier::avancer(d, etat, pas);
        // D943 : les modules de ligne vident l'Excavation et ravitaillent la Centrale.
        crate::modules_ligne::agir(d, etat);
        // D1607 : la file des ateliers avance, leur bras range et recharge.
        crate::ateliers::suivre(d, etat);
        reste_h -= pas;
        // D1433 : les fournées de la Cuisine.
        let instant = maintenant - (reste_h * 3600.0).round() as i64;
        crate::cuisine::cuire(d, etat, bilan.regime_cuisine, pas, instant);
        morceaux += 1;
    }
    let depuis = std::mem::replace(&mut etat.calcule_le, maintenant);
    // D1431 : les unités ont marché (leurs rations, leur état), ou guéri.
    crate::rations::avancer(d, etat, depuis, maintenant);
    reparer_a_la_base(d, etat, depuis, maintenant);
}

/// D2016 (Preda, 28/12 : « les flottes qui sont à la base se réparent comme la colonie, et s'il y a des ROBX au Chantier,
/// Maintenance, elles profitent de la même cadence ») : ce qu'un véhicule regagne à la base, en points par heure.
pub fn reparation_vehicules(d: &Donnees, etat: &EtatBase) -> f64 {
    let seule = reparation_seule(d, etat);
    if seule <= 0.0 {
        return 0.0;
    }
    seule + etat.commandement.maintenance.len() as f64 * d.production.commandement.maintenance_pct_h
}

/// D2016 : les véhicules du Spatioport et ceux des flottes arrêtées à la base, depuis leur arrivée. Les unités ont leurs
/// soins à elles (D1431).
fn reparer_a_la_base(d: &Donnees, etat: &mut EtatBase, depuis: i64, t: i64) {
    let cadence = reparation_vehicules(d, etat);
    if cadence <= 0.0 {
        return;
    }
    let remettre = |vaisseaux: &mut Vec<crate::flottes::Vaisseau>, de: i64| {
        let gain = cadence * (t - de).max(0) as f64 / 3600.0;
        for v in vaisseaux.iter_mut().filter(|v| v.degats_pct > 0.0) {
            if !v.est_unite(d) {
                v.degats_pct = (v.degats_pct - gain).max(0.0);
            }
        }
    };
    remettre(&mut etat.hangar, depuis);
    let base = etat.position(d);
    for f in &mut etat.flottes {
        let arrivee = match &f.trajet {
            None => Some(depuis),
            Some(trajet) => trajet.fin().filter(|&fin| fin <= t),
        };
        let ici = f.saut.is_none()
            && crate::trajets::distance(f.position_a(t), base) <= d.flottes.regles.portee_u;
        if let (true, Some(de)) = (ici, arrivee) {
            remettre(&mut f.vaisseaux, de.max(depuis));
        }
    }
}

/// Seuils de poids d'un stock : à 100 %, 110 %, 120 %… de la capacité, le malus de surcharge change ;
/// au dernier (130 %), plus rien n'entre.
fn seuils(d: &Donnees, capacite_kg: f64) -> Vec<f64> {
    let regles = &d.batiments.regles;
    let nombre = (regles.surcharge_blocage / regles.surcharge_tranche).round() as u32;
    (0..=nombre)
        .map(|k| capacite_kg * (1.0 + regles.surcharge_tranche * k as f64))
        .collect()
}

/// Temps (heures) avant qu'une quantité qui varie de `debit` par heure franchisse son prochain seuil.
fn avant_seuil(quantite: f64, debit: f64, seuils: &[f64]) -> Option<f64> {
    if debit > 0.0 {
        seuils
            .iter()
            .find(|&&s| s > quantite + 1e-9)
            .map(|s| (s - quantite) / debit)
    } else if debit < 0.0 {
        seuils
            .iter()
            .rev()
            .find(|&&s| s < quantite - 1e-9)
            .map(|s| (quantite - s) / -debit)
    } else {
        None
    }
}

/// Durée (heures) pendant laquelle le bilan reste valable.
fn prochain_pas(d: &Donnees, etat: &EtatBase, bilan: &Bilan) -> f64 {
    let mut pas = f64::INFINITY;
    let mut plus_tot = |t: f64| {
        if t.is_finite() && t < pas {
            pas = t;
        }
    };
    // Un abonnement aux réseaux de la Capitale prend fin (D697) ; les bonus d'une victoire à l'Effort
    // de Guerre commencent ou finissent (D800).
    for fin in crate::reseaux::fins(d, etat)
        .into_iter()
        .chain(crate::effort::bornes(etat))
        .filter(|&t| t > etat.calcule_le)
    {
        plus_tot((fin - etat.calcule_le) as f64 / 3600.0);
    }
    // D943 : un module de ligne a à agir.
    if let Some(t) = crate::modules_ligne::prochain(d, etat, bilan) {
        plus_tot(t);
    }
    // D1611 : un atelier attend des matières.
    if let Some(t) = crate::ateliers::prochain(d, etat) {
        plus_tot(t);
    }
    // D1433 : une série de la Cuisine finit.
    if let Some(t) = crate::cuisine::prochaine_h(etat, bilan.regime_cuisine) {
        plus_tot(t);
    }
    // Un stock de l'Entrepôt se vide.
    for (objet, &debit) in &bilan.debits {
        let stock = etat.stock(objet);
        if debit < 0.0 && stock > EPSILON {
            plus_tot(stock / -debit);
        }
    }
    // Le stockage d'un bâtiment de production se remplit (D572) : le Recycleur, qui se sert dans
    // l'Entrepôt, s'arrête à ce moment-là.
    // D887 : l'Excavation aussi, qui range ce qu'elle fore dans son stockage.
    // D1414 : et tout stockage qui déborde, ou va déborder, change l'état de son bâtiment à chaque tranche.
    for id in IdBatiment::TOUS
        .into_iter()
        .filter(|id| !matches!(id, IdBatiment::Entrepot | IdBatiment::Centrale))
    {
        // D1475 : l'Entrée et la Sortie d'un bâtiment qui transforme se remplissent chacune de leur côté.
        let mut cotes: Vec<(Option<crate::stockage::Partie>, f64)> = Vec::new();
        for (cle, &debit) in &bilan.debits {
            let objet = crate::etat::objet_dans(id, cle)
                .map(str::to_string)
                .or_else(|| {
                    (id == IdBatiment::Recycleur && cle == &d.production.recycleur.charge)
                        .then(|| d.production.recycleur.objet.clone())
                })
                .or_else(|| {
                    (id == IdBatiment::Raffinerie && cle == &d.production.raffinerie.charge)
                        .then(|| d.production.raffinerie.entree.clone())
                });
            if let Some(objet) = objet {
                let partie = crate::stockage::partie_de(d, etat, id, &objet);
                let kg_h = debit * d.poids_kg(&objet);
                match cotes.iter_mut().find(|(p, _)| *p == partie) {
                    Some((_, total)) => *total += kg_h,
                    None => cotes.push((partie, kg_h)),
                }
            }
        }
        cotes.retain(|(_, kg_h)| kg_h.abs() > 1e-12);
        if cotes.is_empty() {
            continue;
        }
        let Some(s) = crate::stockage::stockage(d, etat, id) else {
            continue;
        };
        for (partie, kg_h) in cotes {
            let (capacite_kg, poids_kg) = match (partie, &s.entree, &s.sortie) {
                (Some(crate::stockage::Partie::Entree), Some(c), _)
                | (Some(crate::stockage::Partie::Sortie), _, Some(c)) => {
                    (c.capacite_kg, c.poids_kg)
                }
                _ => (s.capacite_kg, s.poids_kg),
            };
            let place = capacite_kg - poids_kg;
            if kg_h > 0.0 && place > 1e-6 {
                plus_tot(place / kg_h);
            } else if place < -1e-6 {
                // Au-delà des seuils communs, le malus continue : une tranche à la fois.
                let tranche = capacite_kg * d.batiments.regles.surcharge_tranche;
                let rang = -place / tranche;
                let reste = if kg_h > 0.0 {
                    (rang + 1e-6).floor() + 1.0 - rang
                } else {
                    rang - ((rang - 1e-6).ceil() - 1.0)
                };
                plus_tot(reste * tranche / kg_h.abs());
            }
        }
    }
    // L'Entrepôt franchit un seuil de surcharge.
    if let Some(t) = avant_seuil(
        bilan.entrepot_kg,
        bilan.entrepot_kg_h,
        &seuils(d, bilan.entrepot_capacite_kg),
    ) {
        plus_tot(t);
    }
    // Un combustible s'épuise.
    for (combustible, &kg_h) in &bilan.centrale.combustibles_kg_h {
        let stock = etat.centrale.stock_de(*combustible);
        if kg_h > 0.0 && stock > EPSILON {
            plus_tot(stock / kg_h);
        }
    }
    // Le stock de combustible repasse sous un seuil de surcharge.
    if let Some(t) = avant_seuil(
        bilan.stock_combustible_kg,
        -bilan.centrale.combustible_kg_h,
        &seuils(d, bilan.capacite_combustible_kg),
    ) {
        plus_tot(t);
    }
    // Surcadençage : l'intégrité baisse en continu.
    if bilan.usure_pct_h > 0.0 {
        plus_tot(PAS_USURE_H);
        let integrite = etat.integrite(IdBatiment::Centrale);
        let seuil = d.centrale.etat_min_surcadence_pct + bilan.surcharge_centrale_pct;
        if integrite > seuil {
            plus_tot((integrite - seuil) / bilan.usure_pct_h);
        }
    }

    // D879 : la réparation lente s'arrête pile à 0 % de dégâts.
    let seule = reparation_seule(d, etat);
    if etat.degats_pct > 0.0 && seule > 0.0 {
        plus_tot(etat.degats_pct / seule);
    }

    // L'équipe de maintenance remonte l'état en continu : on le suit à petits pas.
    if maintenance_au_travail(etat) {
        plus_tot(PAS_USURE_H);
    }

    // Un rien au-delà du point de rupture, pour le franchir franchement malgré les arrondis.
    (pas * (1.0 + 1e-12)).max(PAS_MIN_H)
}

/// Applique les débits du bilan pendant `pas` heures.
/// D879 : la réparation lente, en points par heure. Pas pendant la prise en main, dont le scénario
/// compte les dégâts (99 %, puis 25 % après Repair…).
fn reparation_seule(d: &Donnees, etat: &EtatBase) -> f64 {
    // D1180 : abandonnée, elle ne se répare plus seule.
    if etat.tutoriel >= crate::etat::TUTO_LIBRE
        && !crate::abandon::abandonnee(d, etat, etat.calcule_le)
    {
        d.production.commandement.reparation_seule_pct_h
    } else {
        0.0
    }
}

/// Vrai si des robots de maintenance ont encore quelque chose à réparer. D1558 : en jeu libre, l'équipe du
/// Chantier s'y met toute seule ; l'ordre ne sert qu'à la prise en main.
fn maintenance_au_travail(etat: &EtatBase) -> bool {
    (etat.commandement.reparation || etat.tutoriel >= crate::etat::TUTO_LIBRE)
        && !etat.commandement.maintenance.is_empty()
        && (etat.degats_pct > 0.0 || etat.a_purger().is_some())
}

/// Ce qui compte comme fabriqué pour le classement des Workers (D802) : les pièces et les équipements
/// qui sortent de la Façonneuse et du Chantier.
fn fabrique(d: &Donnees, cle: &str) -> bool {
    let Some((batiment, objet)) = cle.split_once(':') else {
        return false;
    };
    let atelier = [IdBatiment::Faconneuse, IdBatiment::Chantier]
        .iter()
        .any(|b| b.cle() == batiment);
    atelier
        && d.objet(objet)
            .is_some_and(|f| matches!(f.categorie.as_str(), "piece" | "equipement"))
}

fn appliquer(d: &Donnees, etat: &mut EtatBase, bilan: &Bilan, pas: f64) {
    // D1180 : abandonnée, son équipe de maintenance ne travaille plus.
    if maintenance_au_travail(etat) && !crate::abandon::abandonnee(d, etat, etat.calcule_le) {
        // D880 : la purge d'un bâtiment pris par l'Essaim reste lente ; les dégâts vont bien plus vite. D1127 : les dégâts
        // d'abord, la désinfection ensuite.
        let c = &d.production.commandement;
        let vitesse = if etat.degats_pct <= 0.0 && etat.a_purger().is_some() {
            c.purge_pct_h
        } else {
            c.maintenance_pct_h
        };
        let gain = etat.commandement.maintenance.len() as f64 * vitesse * pas;
        let pris = etat.a_purger();
        etat.entretenir(gain);
        // D1748 : État des lieux, un bâtiment rendu par l'Essaim.
        if pris.is_some_and(|id| !etat.corrompu(id)) {
            crate::capitale::accorder(d, etat, "etat_des_lieux", etat.calcule_le);
        }
        if etat.degats_pct <= 0.0 && etat.a_purger().is_none() {
            etat.commandement.reparation = false;
        }
    }
    // D879 : sans personne, la base se répare toute seule, très lentement.
    etat.reparer(reparation_seule(d, etat) * pas);
    // D981 : les stations radar déployées réparent les flottes arrimées.
    crate::stations::reparer(d, etat, pas);
    crate::reseaux::consommer(etat, &bilan.reseau_conso, pas);
    for (objet, &debit) in &bilan.debits {
        etat.ajouter(objet, debit * pas);
        // D802 : les pièces et équipements sortis des machines, pour le classement des Workers.
        if debit > 0.0 && fabrique(d, objet) {
            etat.pieces_fabriquees += debit * pas;
        }
    }
    // D802 : les heures de couverture des flottes en poste chez un voisin (classement des Supports).
    let postes = etat
        .flottes
        .iter()
        .filter(|f| f.couverture.as_ref().is_some_and(|c| f.est_a(d, c.point)))
        .count();
    etat.couverture_h += postes as f64 * pas;
    for (combustible, &kg_h) in &bilan.centrale.combustibles_kg_h {
        let reste = etat.centrale.stock_de(*combustible) - kg_h * pas;
        if reste <= 1e-6 {
            etat.centrale.stock.remove(combustible);
        } else {
            etat.centrale.stock.insert(*combustible, reste);
        }
    }
    if bilan.usure_pct_h > 0.0 {
        if let Some(centrale) = etat.batiments.get_mut(&IdBatiment::Centrale) {
            centrale.integrite = (centrale.integrite - bilan.usure_pct_h * pas).max(0.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;
    use crate::etat::{cle_dans, Ligne};
    use crate::types::Combustible;

    const HEURE: i64 = 3600;
    const JOUR: i64 = 24 * HEURE;

    fn raffine(objet: &str) -> String {
        cle_dans(IdBatiment::Raffinerie, objet)
    }

    fn proche(a: f64, b: f64, tolerance: f64) -> bool {
        (a - b).abs() <= tolerance
    }

    #[test]
    fn une_heure_de_base_neuve() {
        let mut etat = EtatBase::neuve(0);
        etat.ajouter("minerai_charge", 50.0);
        avancer(&mut etat, HEURE);
        assert_eq!(etat.calcule_le, HEURE);
        // Un ROBX Gen I au niveau 0 et la grande vis (D1880) : 72 kg de roches du sous-sol (D549) ; les 50 kg chargés dans la Raffinerie
        // sont traités ; minerais et scories restent dans son stockage (D572).
        assert!(proche(etat.stock(&raffine("teidite")), 20.0, 1e-6));
        assert!(proche(etat.stock(&raffine("ferrite")), 2.0, 1e-6));
        assert!(proche(etat.stock(&raffine("cuprite")), 1.1, 1e-6));
        assert!(proche(etat.stock(&raffine("scories")), 22.4, 1e-6));
        assert_eq!(etat.stock("ferrite"), 0.0);
        let roches: f64 = crate::donnees::donnees()
            .roches
            .roches
            .iter()
            .map(|r| etat.stock(&crate::etat::cle_dans(IdBatiment::Foreuse, &r.id)))
            .sum();
        // D887 : dans le stockage de l'Excavation.
        assert!(proche(roches, 72.0, 1e-6));
        assert!(proche(etat.stock("scories"), 0.0, 1e-6));
        // D911 : la ligne Gen I à pleine charge brûle 160 kg/h.
        assert!(proche(
            etat.centrale.stock_de(Combustible::Charbon),
            840.0,
            1e-6
        ));
    }

    #[test]
    fn avancer_dans_le_passe_ne_change_rien() {
        let mut etat = EtatBase::neuve(5_000);
        let avant = etat.clone();
        avancer(&mut etat, 1_000);
        assert_eq!(etat, avant);
    }

    #[test]
    fn la_base_se_repare_toute_seule_en_cinq_heures() {
        // D880 : 20 points par heure sans personne (100 % en 5 h) ; un robot de maintenance en ajoute 20.
        let mut seule = EtatBase::neuve(0);
        seule.tutoriel = crate::etat::TUTO_FINI;
        seule.degats_pct = 100.0;
        let mut robots = seule.clone();
        robots.commandement.maintenance = vec![1];
        robots.commandement.reparation = true;
        avancer(&mut seule, 9_000);
        avancer(&mut robots, 3_600);
        assert!(proche(seule.degats_pct, 50.0, 1e-6), "{}", seule.degats_pct);
        assert!(
            proche(robots.degats_pct, 60.0, 1e-6),
            "{}",
            robots.degats_pct
        );
        // Elle s'arrête à 0 % au bout de 5 h, sans aller en dessous.
        avancer(&mut seule, 5 * 3_600);
        assert_eq!(seule.degats_pct, 0.0);
    }

    /// D1124, D1126 : une ligne de la Façonneuse rend deux barres par lingot dès le départ (plus de chauffe), et le
    /// résultat ne dépend pas de la façon d'avancer le temps.
    #[test]
    fn la_faconneuse_produit_sans_chauffe() {
        let d = crate::donnees::donnees();
        let mut depart = base_active();
        depart.tutoriel = crate::etat::TUTO_LIBRE;
        depart.installes.push(IdBatiment::Faconneuse);
        if let Some(b) = depart.batiments.get_mut(&IdBatiment::Faconneuse) {
            b.niveau = b.niveau.max(1);
        }
        depart.ajouter(&cle_dans(IdBatiment::Faconneuse, "lingot_fer"), 100_000.0);
        let barres = crate::faconneuse::exemple("barres_g1").unwrap();
        crate::faconneuse::sauvegarder(d, &mut depart, 0, &barres).unwrap();
        depart.faconneuse.recette = Some("ligne:0".into());
        let pieces = |e: &EtatBase| e.stock(&cle_dans(IdBatiment::Faconneuse, "barre"));
        let lingots =
            |e: &EtatBase| 100_000.0 - e.stock(&cle_dans(IdBatiment::Faconneuse, "lingot_fer"));
        // Dès la première demi-heure, deux barres par lingot.
        let mut debut = depart.clone();
        avancer(&mut debut, HEURE / 2);
        assert!(lingots(&debut) > 0.0);
        let rendement = pieces(&debut) / 2.0 / lingots(&debut);
        assert!((rendement - 1.0).abs() < 1e-6, "{rendement}");
        // D'un coup ou par petits pas : la même production.
        let mut par_pas = depart.clone();
        for t in (60..=(4 * HEURE)).step_by(60) {
            avancer(&mut par_pas, t);
        }
        let mut d_un_coup = depart.clone();
        avancer(&mut d_un_coup, 4 * HEURE);
        assert!((pieces(&par_pas) - pieces(&d_un_coup)).abs() < 1e-3);
    }

    /// Une base variée : une ligne Gen I au charbon, la Fonderie en marche.
    fn base_active() -> EtatBase {
        let mut etat = EtatBase::neuve(0);
        etat.batiments
            .get_mut(&IdBatiment::Centrale)
            .unwrap()
            .niveau = 1;
        etat.centrale.lignes[0] = Ligne::simple(1, 1, 1);
        etat.foreuse.robots = vec![1];
        etat.fonderie.recette = Some("lingot_fer".into());
        // D1124 : la Façonneuse produit avec la ligne du tuto.
        let barres = crate::faconneuse::exemple("barres_g1").unwrap();
        if let Some(b) = etat.batiments.get_mut(&IdBatiment::Faconneuse) {
            b.niveau = b.niveau.max(1);
        }
        crate::faconneuse::sauvegarder(crate::donnees::donnees(), &mut etat, 0, &barres).unwrap();
        etat.faconneuse.recette = Some("ligne:0".into());
        // La Fonderie fond ce qu'on a chargé dans son stockage (D572).
        etat.ajouter(&cle_dans(IdBatiment::Fonderie, "ferrite"), 40.0);
        etat.ajouter("minerai_charge", 1_000.0);
        etat
    }

    /// Compare trois façons de parcourir 30 jours : d'un coup, heure par heure, et par pas de
    /// 7 secondes pendant une heure puis d'un coup. Tolérance : un gramme.
    fn trente_jours(depart: &EtatBase) -> EtatBase {
        // La production seule : pas de vague de l'Essaim pendant l'épreuve (D607).
        let mut depart = depart.clone();
        depart.vague = Some(crate::combat::Vague {
            ruche: 0,
            arrivee: i64::MAX,
            unites: Vec::new(),
            aerienne: false,
            tutoriel: false,
            toxine: None,
            depuis: None,
        });
        let depart = &depart;
        let mut d_un_coup = depart.clone();
        avancer(&mut d_un_coup, 30 * JOUR);

        let mut par_heures = depart.clone();
        for heure in 1..=(30 * 24) {
            avancer(&mut par_heures, heure * HEURE);
        }

        let mut par_secondes_puis_jours = depart.clone();
        for seconde in (7..=3_600).step_by(7) {
            avancer(&mut par_secondes_puis_jours, seconde);
        }
        avancer(&mut par_secondes_puis_jours, 30 * JOUR);

        for autre in [&par_heures, &par_secondes_puis_jours] {
            assert_eq!(
                d_un_coup.entrepot.keys().collect::<Vec<_>>(),
                autre.entrepot.keys().collect::<Vec<_>>()
            );
            for (objet, quantite) in &d_un_coup.entrepot {
                assert!(
                    proche(*quantite, autre.stock(objet), 1e-3),
                    "{objet} : {quantite} contre {}",
                    autre.stock(objet)
                );
            }
            assert_eq!(d_un_coup.centrale.stock, autre.centrale.stock);
        }
        d_un_coup
    }

    /// PLAN-RUST §8 : 30 jours d'un coup = 30 × 24 pas d'une heure. Ici le charbon (1 t,
    /// 160 kg/h) s'épuise au bout de 6 h 15 : la ligne s'arrête et la base avec elle.
    #[test]
    fn trente_jours_avec_panne_de_combustible() {
        let fin = trente_jours(&base_active());
        assert!(fin.centrale.stock.is_empty());
        assert!(proche(
            fin.stock(&raffine("cuprite")),
            6.25 * 132.0 * 0.022,
            1e-3
        ));
    }

    /// Même épreuve avec la ligne d'origine (qui se passe de combustible, en déficit : la base tourne au
    /// prorata, sans fin) : l'Entrepôt finit plein à 130 % et la Foreuse s'arrête.
    #[test]
    /// D887 : l'Excavation range ce qu'elle fore dans son stockage ; plein, elle s'arrête jusqu'à ce que
    /// le joueur le vide vers l'Entrepôt.
    fn trente_jours_jusqu_au_stockage_de_l_excavation_plein() {
        let mut depart = base_active();
        depart.centrale.lignes[0] = Ligne::simple(0, 0, 0);
        let mut fin = trente_jours(&depart);
        let d = donnees();
        let capacite = crate::stockage::capacite_kg(d, &fin, IdBatiment::Foreuse);
        let place = crate::stockage::place_kg(d, &fin, IdBatiment::Foreuse);
        assert!(place.abs() < 1.0, "{place} sur {capacite}");
        let bilan = bilan::calculer(&fin);
        assert_eq!(
            bilan.machines[&IdBatiment::Foreuse].frein,
            Some(crate::bilan::Frein::StockagePlein)
        );
        let avant = fin.poids_entrepot_kg(d);
        let instant = fin.calcule_le;
        crate::actions::jouer(&mut fin, &crate::actions::Action::ViderForeuse, instant).unwrap();
        assert!(fin.poids_entrepot_kg(d) > avant + capacite * 0.99);
        assert!(crate::stockage::place_kg(d, &fin, IdBatiment::Foreuse) > capacite * 0.99);
    }

    /// D1539 : l'heure de l'annonce « stockage presque plein » ne dépend pas du moment où l'on regarde. Avant, l'écran, qui
    /// recalcule la base chaque seconde depuis la même sauvegarde, la redisait chaque seconde.
    #[test]
    fn un_stockage_presque_plein_s_annonce_a_son_heure() {
        let d = donnees();
        let mut depart = base_active();
        depart.tutoriel = crate::etat::TUTO_LIBRE;
        depart.centrale.lignes[0] = Ligne::simple(0, 0, 0);
        let annonces = |jours: i64, s: i64| {
            let mut e = depart.clone();
            let t = e.calcule_le + jours * 86_400 + s;
            avancer(&mut e, t);
            e.journal
                .iter()
                .filter(|m| {
                    matches!(
                        m.quoi,
                        crate::journal::Evenement::StockagePresquePlein {
                            batiment: IdBatiment::Foreuse,
                            ..
                        }
                    )
                })
                .map(|m| m.instant)
                .collect::<Vec<_>>()
        };
        let vues = annonces(10, 0);
        assert_eq!(vues.len(), 1, "l'Excavation se remplit une fois");
        assert_eq!(vues, annonces(10, 1));
        assert_eq!(vues, annonces(10, 3_607));
        // À cette heure-là, elle est bien à 90 %.
        let mut e = depart.clone();
        avancer(&mut e, vues[0]);
        let part = crate::stockage::stockage(d, &e, IdBatiment::Foreuse)
            .unwrap()
            .remplissage();
        assert!(
            proche(part, crate::stockage::ALERTE_STOCKAGE, 0.01),
            "{part}"
        );
    }

    #[test]
    fn le_combustible_s_epuise_puis_la_ligne_s_arrete() {
        let mut etat = base_active();
        let bilan = bilan::calculer(&etat);
        // Ligne Gen I à 100 % : 40 t/h × 4 kg = 160 kg/h de charbon, 78 MW nets.
        assert!(proche(bilan.centrale.combustible_kg_h, 160.0, 1e-9));
        assert!(proche(bilan.centrale.net_mw, 78.0, 1e-9));
        assert!(proche(bilan.autonomie_h.unwrap(), 6.25, 1e-9));

        avancer(&mut etat, 6 * HEURE);
        assert!(proche(
            etat.centrale.stock_de(Combustible::Charbon),
            40.0,
            1e-6
        ));
        let production_6h = etat.stock(&raffine("cuprite"));
        // La Raffinerie de niveau 0 traite 132 kg/h : 2,2 % en cuprite (D282).
        assert!(proche(production_6h, 6.0 * 132.0 * 0.022, 1e-6));

        avancer(&mut etat, 7 * HEURE);
        assert!(etat.centrale.stock.is_empty());
        let bilan = bilan::calculer(&etat);
        assert_eq!(bilan.centrale.net_mw, 0.0);
        assert_eq!(bilan.alimentation, 0.0);
        // Un quart d'heure de production en plus, pas davantage.
        assert!(proche(
            etat.stock(&raffine("cuprite")),
            6.25 * 132.0 * 0.022,
            1e-6
        ));
        avancer(&mut etat, 100 * HEURE);
        assert!(proche(
            etat.stock(&raffine("cuprite")),
            6.25 * 132.0 * 0.022,
            1e-6
        ));
    }

    #[test]
    fn une_entree_qui_manque_freine_la_machine() {
        let mut etat = base_active();
        // 40 kg de ferrite chargés dans la Fonderie (88 kg/h au niveau 0) et aucun à l'Entrepôt ; la Raffinerie garde
        // ses minerais dans son stockage (D572) : une fois les 40 kg fondus, la Fonderie attend. D1148 : 32 kg de minerai
        // par lingot de 16 kg, rangé à l'Entrepôt.
        etat.faconneuse.recette = None;
        etat.entrepot.remove("ferrite");
        let avant = etat.stock("lingot_fer");
        avancer(&mut etat, 4 * HEURE);
        let fonderie = |objet: &str| cle_dans(IdBatiment::Fonderie, objet);
        assert_eq!(etat.stock(&fonderie("ferrite")), 0.0);
        assert!(proche(etat.stock("lingot_fer") - avant, 1.25, 1e-6));
        assert_eq!(
            bilan::calculer(&etat).machines[&IdBatiment::Fonderie].frein,
            Some(crate::bilan::Frein::EntreeManquante)
        );
    }

    #[test]
    fn la_fonderie_s_arrete_au_nombre_commande() {
        let mut etat = base_active();
        etat.faconneuse.recette = None;
        // D1148 : le minerai est pris à l'Entrepôt ; 15 lingots = 480 kg.
        etat.ajouter("ferrite", 1_000.0);
        let avant = etat.stock("lingot_fer");
        crate::actions::jouer(
            &mut etat,
            &crate::actions::Action::ChoisirRecette {
                batiment: IdBatiment::Fonderie,
                recette: Some("lingot_fer".into()),
                quantite: Some(15),
            },
            0,
        )
        .unwrap();
        avancer(&mut etat, 10 * HEURE);
        let lingots = etat.stock("lingot_fer") - avant;
        assert!(proche(lingots, 15.0, 1e-6), "{lingots}");
        assert_eq!(
            bilan::calculer(&etat).machines[&IdBatiment::Fonderie].frein,
            Some(crate::bilan::Frein::CommandeFinie)
        );
    }

    #[test]
    fn le_surcadencage_use_la_centrale_jusqu_a_50_pour_cent() {
        let mut etat = base_active();
        etat.centrale.lignes[0].pompes = vec![Some(2)];
        etat.centrale.lignes[0].turbines = vec![Some(2)];
        // D916 : une pompe Gen II (64 m³/h) dépasse la nappe de surface : nappe à 500 m.
        etat.centrale.lignes[0].nappe = 2;
        etat.centrale.charge_pct = 150;
        etat.centrale.stock.insert(Combustible::Charbon, 50_000.0);
        etat.batiments
            .get_mut(&IdBatiment::Centrale)
            .unwrap()
            .niveau = 50;
        let bilan = bilan::calculer(&etat);
        assert!(proche(bilan.usure_pct_h, 3.5355, 1e-3));
        avancer(&mut etat, 10 * HEURE);
        assert!(proche(
            etat.integrite(IdBatiment::Centrale),
            100.0 - 35.355,
            0.01
        ));
        // Sous 50 % le surcadençage est refusé : l'usure s'arrête là.
        avancer(&mut etat, 100 * HEURE);
        let integrite = etat.integrite(IdBatiment::Centrale);
        assert!(integrite <= 50.0 && integrite > 49.8, "{integrite}");
        assert_eq!(bilan::calculer(&etat).usure_pct_h, 0.0);
    }
}
