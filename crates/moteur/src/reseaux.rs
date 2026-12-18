//! Les réseaux de la Capitale (D697, D860) : électricité, eau et gaz de ville.
//! Le confort contre la marge (idée principale du jeu) : brancher sa Centrale au réseau évite de la régler et de
//! la ravitailler, mais revient bien plus cher que de produire soi-même. D860 (idée de Jonathan) : le colon paie
//! la **création** de l'abonnement, son **renouvellement** chaque semaine, et sa **consommation** chaque jour.
//! Pour ne pas flouer la Capitale, il paie d'avance le maximum qu'il peut tirer en un jour ; le lendemain, le
//! **trop-perçu** est déduit de la nouvelle avance. Une taxe s'ajoute à la consommation. L'abonnement se range
//! parmi les contrats (`contrats`, clé `reseau_<id>`) ; son compte du jour dans `EtatBase::reseaux`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::donnees::Donnees;
use crate::energie::Reseaux;
use crate::etat::{EtatBase, TUTO_ALLUMER_CENTRALE, TUTO_LIBRE, TUTO_OUVRIR_ANNONCES};
use crate::journal::{noter, Evenement};
use crate::types::{Combustible, Piece};

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheReseau {
    pub id: String,
    /// Le prix d'une unité consommée, hors taxe : le MWh d'électricité, le m³ d'eau, le kg de gaz (D860).
    pub tx_unite: f64,
    /// L'électricité que le réseau peut livrer à la base, en MW.
    #[serde(default)]
    pub mw: f64,
    /// D905 : l'eau de l'abonnement, en m³/h, répartie entre les lignes qui l'utilisent.
    #[serde(default)]
    pub m3h: f64,
    /// D905 : le gaz de ville de l'abonnement, en kg/h, pour les chaudières des lignes qui l'utilisent.
    #[serde(default)]
    pub kg_h: f64,
}

/// Les règles communes des abonnements (D860).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesReseaux {
    /// La taxe sur la consommation, en %.
    #[ts(type = "number")]
    pub taxe_pct: i64,
    /// La création coûte ce nombre de jours de consommation maximale, hors taxe.
    pub creation_jours: f64,
    /// Le renouvellement, en % de la création.
    #[ts(type = "number")]
    pub renouvellement_pct: i64,
    /// La durée d'un abonnement (créé ou renouvelé), en secondes.
    #[ts(type = "number")]
    pub duree_s: i64,
    /// Une facture tous les tant de secondes (un jour).
    #[ts(type = "number")]
    pub facture_s: i64,
    /// D875 : les réseaux que la Capitale offre au colon dès qu'il y branche sa Centrale, pendant la prise en main.
    #[serde(default)]
    pub offerts: Vec<String>,
    /// D876 : le préavis entre l'annonce de la sortie du programme d'aide et la fin du cadeau, en secondes.
    #[serde(default)]
    #[ts(type = "number")]
    pub preavis_aide_s: i64,
    /// D1191 : ce qui court (abonnement, contrat, location) ne se renouvelle que dans ses dernières secondes.
    #[serde(default)]
    #[ts(type = "number")]
    pub renouveler_avant_s: i64,
}

/// D1191 (Jonathan, 18/12) : ce qui court jusqu'à `fin` peut-il être renouvelé à `maintenant` ? Seulement dans ses
/// dernières secondes (`renouveler_avant_s`), et jamais pendant la prise en main. Ce qui ne court plus se reprend.
pub fn renouvelable(d: &Donnees, etat: &EtatBase, fin: i64, maintenant: i64) -> Result<(), Refus> {
    if fin <= maintenant {
        return Ok(());
    }
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    if fin - maintenant > d.capitale.regles_reseaux.renouveler_avant_s {
        return Err(Refus::RenouvellementTropTot);
    }
    Ok(())
}

/// Le compte du jour d'un abonnement (D860).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CompteReseau {
    /// L'avance payée à la dernière facture, taxe comprise.
    #[ts(type = "number")]
    pub avance_tx: i64,
    /// Ce qui a été consommé depuis (MWh, m³ ou kg).
    pub conso: f64,
    /// L'instant de la dernière facture.
    #[ts(type = "number")]
    pub depuis: i64,
}

/// Le Blackout (BIBLE §14, D811) : un jour sur quelques-uns, les structures énergétiques de la Capitale
/// tombent quelques heures.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesBlackout {
    pub chance_pct: f64,
    #[ts(type = "number")]
    pub duree_s: i64,
}

/// Le Blackout du jour `jour` (jours depuis l'origine, temps universel) sur la planète, s'il y en a un :
/// (début, fin).
fn blackout_du_jour(d: &Donnees, jour: i64) -> Option<(i64, i64)> {
    let r = &d.capitale.blackout;
    let cle = format!("blackout-{}", d.planete);
    if crate::flottes::tirage(jour, &cle, 0) >= r.chance_pct {
        return None;
    }
    let debut = jour * 86_400 + (crate::flottes::tirage(jour, &cle, 1) / 100.0 * 86_400.0) as i64;
    Some((debut, debut + r.duree_s))
}

/// Le Blackout en cours à l'instant `t` : (début, fin).
pub fn blackout(d: &Donnees, t: i64) -> Option<(i64, i64)> {
    let jour = t.div_euclid(86_400);
    let plus_long = d.capitale.blackout.duree_s.div_euclid(86_400) + 1;
    (jour - plus_long..=jour)
        .rev()
        .filter_map(|j| blackout_du_jour(d, j))
        .find(|&(debut, fin)| debut <= t && t < fin)
}

/// Les Blackouts qui commencent dans (`de`, `a`].
pub fn blackouts_entre(d: &Donnees, de: i64, a: i64) -> Vec<(i64, i64)> {
    (de.div_euclid(86_400)..=a.div_euclid(86_400))
        .filter_map(|j| blackout_du_jour(d, j))
        .filter(|&(debut, _)| debut > de && debut <= a)
        .collect()
}

/// D1191 : les abonnements que la prise en main fait prendre à la Régie, avec le prêt de départ.
pub const ABONNEMENTS_TUTO: [&str; 3] = ["electricite", "eau", "gaz"];

/// La clé de l'abonnement parmi les contrats.
pub fn cle(id: &str) -> String {
    format!("reseau_{id}")
}

/// Vrai si l'abonnement à ce réseau court à cet instant. D1191 : on s'abonne dès la visite de la Capitale de la prise
/// en main.
pub fn actif(etat: &EtatBase, id: &str, instant: i64) -> bool {
    etat.tutoriel >= TUTO_OUVRIR_ANNONCES && etat.contrat_actif(&cle(id), instant)
}

/// D875, D876 : vrai si la Capitale offre ce réseau à la base à cet instant : le programme d'aide aux nouveaux
/// colons, de la Centrale branchée (prise en main) jusqu'à sa sortie. Gratuit : rien n'est compté ni facturé.
pub fn offert(d: &Donnees, etat: &EtatBase, id: &str, instant: i64) -> bool {
    d.capitale.regles_reseaux.offerts.iter().any(|o| o == id)
        && etat.tutoriel > TUTO_ALLUMER_CENTRALE
        && etat.sortie_aide.is_none_or(|fin| instant < fin)
}

/// D876 : le colon atteint le palier voté au Parlement (`Lois::aide_nouveaux_points`, en points de classement en
/// attendant les grades) : la Capitale le prévient qu'il sort du programme d'aide ; le cadeau finit après le
/// préavis, et pour toujours, même si le Parlement relève ensuite le palier.
pub fn verifier_aide(d: &Donnees, etat: &mut EtatBase, instant: i64) {
    if etat.sortie_aide.is_some() || etat.tutoriel < TUTO_LIBRE {
        return;
    }
    let seuil = crate::parlement::lois_de(etat, &etat.planete).aide_nouveaux_points;
    if crate::vue::points(etat) < i64::from(seuil) {
        return;
    }
    let fin = instant + d.capitale.regles_reseaux.preavis_aide_s;
    etat.sortie_aide = Some(fin);
    noter(
        etat,
        instant,
        Evenement::FinAideNouveaux { fin, points: seuil },
    );
}

/// Vrai si ce réseau alimente la base à cet instant : abonnement ou cadeau de la Capitale (D875).
pub fn alimente(d: &Donnees, etat: &EtatBase, id: &str, instant: i64) -> bool {
    actif(etat, id, instant) || offert(d, etat, id, instant)
}

/// La fin du cadeau de la Capitale (D876), quand elle est à venir : le temps s'y arrête.
pub fn fin_offerte(etat: &EtatBase) -> Option<i64> {
    etat.sortie_aide.filter(|&fin| fin > etat.calcule_le)
}

/// L'eau que peuvent chauffer les chaudières installées, en m³/h (celles d'origine comprises).
pub fn chaudieres_m3h(d: &Donnees, etat: &EtatBase) -> f64 {
    etat.centrale
        .lignes
        .iter()
        .flat_map(|l| l.pieces(Piece::Chaudiere))
        .filter_map(|g| d.centrale.generations.get(g as usize))
        .map(|g| g.chaudiere_m3h)
        .sum()
}

/// D906 : ce que les lignes de la Centrale se sont réservé de l'abonnement (« eau » en m³/h, « gaz » en kg/h).
pub fn alloue(etat: &EtatBase, id: &str) -> f64 {
    etat.centrale
        .lignes
        .iter()
        .map(|l| match id {
            "eau" => l.abo_eau_m3h,
            "gaz" => l.abo_gaz_kg_h,
            _ => 0.0,
        })
        .sum()
}

/// D906 : réserver à une ligne une part de l'abonnement à l'eau ou au gaz, au plus ce que les autres lignes
/// laissent ; 0 la retire. Sans abonnement, seul 0 est accepté.
pub fn allouer(
    d: &Donnees,
    etat: &mut EtatBase,
    ligne: usize,
    id: &str,
    quantite: f64,
    instant: i64,
) -> Result<(), Refus> {
    let fiche = fiche(d, id).ok_or(Refus::DemandeInvalide)?;
    let capacite = match id {
        "eau" => fiche.m3h,
        "gaz" => fiche.kg_h,
        _ => return Err(Refus::DemandeInvalide),
    };
    if !quantite.is_finite() || etat.centrale.lignes.get(ligne).is_none() {
        return Err(Refus::DemandeInvalide);
    }
    if quantite > 0.0 && !alimente(d, etat, id, instant) {
        return Err(Refus::DemandeInvalide);
    }
    let l = &etat.centrale.lignes[ligne];
    let sienne = if id == "eau" {
        l.abo_eau_m3h
    } else {
        l.abo_gaz_kg_h
    };
    let libre = (capacite - (alloue(etat, id) - sienne)).max(0.0);
    let q = quantite.clamp(0.0, libre);
    let l = &mut etat.centrale.lignes[ligne];
    if id == "eau" {
        // D917 : la part d'eau d'une ligne ne se change pas de nouveau avant la fin de l'attente.
        if (q - l.abo_eau_m3h).abs() < 1e-9 {
            return Ok(());
        }
        if instant < l.abo_eau_fin {
            return Err(Refus::ReglageVerrouille);
        }
        l.abo_eau_m3h = q;
        l.abo_eau_fin = instant + d.centrale.delai_abonnement_s;
    } else {
        l.abo_gaz_kg_h = q;
    }
    Ok(())
}

fn fiche<'a>(d: &'a Donnees, id: &str) -> Option<&'a FicheReseau> {
    d.capitale.reseaux.iter().find(|r| r.id == id)
}

/// Le plus que la base peut tirer de ce réseau en une heure : les MW livrés, l'eau de toutes ses lignes, le gaz
/// de toutes ses chaudières à pleine charge.
pub fn capacite_h(d: &Donnees, etat: &EtatBase, fiche: &FicheReseau) -> f64 {
    match fiche.id.as_str() {
        "electricite" => fiche.mw,
        "eau" => fiche.m3h,
        "gaz" => fiche
            .kg_h
            .min(chaudieres_m3h(d, etat) * d.centrale.combustible(Combustible::Gaz).kg_par_t),
        _ => 0.0,
    }
}

/// Le prix d'une consommation, taxe comprise, arrondi au TX supérieur.
pub fn cout_tx(d: &Donnees, fiche: &FicheReseau, conso: f64) -> i64 {
    let taxe = 1.0 + d.capitale.regles_reseaux.taxe_pct as f64 / 100.0;
    (conso.max(0.0) * fiche.tx_unite * taxe - 1e-9)
        .ceil()
        .max(0.0) as i64
}

/// L'avance d'une facture : le plus que la base peut consommer d'ici la suivante, taxe comprise.
pub fn avance_tx(d: &Donnees, etat: &EtatBase, fiche: &FicheReseau) -> i64 {
    let heures = d.capitale.regles_reseaux.facture_s as f64 / 3600.0;
    cout_tx(d, fiche, capacite_h(d, etat, fiche) * heures)
}

/// La création de l'abonnement : quelques jours de consommation maximale, hors taxe.
pub fn creation_tx(d: &Donnees, etat: &EtatBase, fiche: &FicheReseau) -> i64 {
    let r = &d.capitale.regles_reseaux;
    let jour = capacite_h(d, etat, fiche) * r.facture_s as f64 / 3600.0;
    (jour * fiche.tx_unite * r.creation_jours).ceil() as i64
}

/// Le renouvellement d'une semaine.
pub fn renouvellement_tx(d: &Donnees, etat: &EtatBase, fiche: &FicheReseau) -> i64 {
    creation_tx(d, etat, fiche) * d.capitale.regles_reseaux.renouvellement_pct / 100
}

/// Ce que coûte le bouton de la Régie à cet instant : renouveler si l'abonnement court, sinon le créer et payer
/// l'avance du premier jour.
pub fn prix(d: &Donnees, etat: &EtatBase, fiche: &FicheReseau, maintenant: i64) -> i64 {
    if actif(etat, &fiche.id, maintenant) {
        renouvellement_tx(d, etat, fiche)
    } else {
        creation_tx(d, etat, fiche) + avance_tx(d, etat, fiche)
    }
}

/// S'abonner (création et première avance), ou renouveler pour une semaine.
pub fn abonner(d: &Donnees, etat: &mut EtatBase, id: &str, maintenant: i64) -> Result<(), Refus> {
    if etat.tutoriel < TUTO_OUVRIR_ANNONCES {
        return Err(Refus::DemandeInvalide);
    }
    let fiche = fiche(d, id).ok_or(Refus::DemandeInvalide)?;
    if actif(etat, id, maintenant) {
        renouvelable(
            d,
            etat,
            etat.contrats.get(&cle(id)).copied().unwrap_or(0),
            maintenant,
        )?;
    }
    // Un compte resté ouvert d'un abonnement fini se solde d'abord.
    facturer(d, etat, maintenant);
    let prix = prix(d, etat, fiche, maintenant);
    if etat.tx < prix {
        return Err(Refus::TxInsuffisants);
    }
    etat.tx -= prix;
    // D1191 (Jonathan, 18/12 : la prise en main fait prendre les abonnements avec le prêt de départ) : s'abonner, c'est
    // quitter le programme d'aide aux nouveaux colons, tout de suite et pour toujours ; ce qu'on consomme se paie.
    if etat.sortie_aide.is_none_or(|fin| fin > maintenant) {
        etat.sortie_aide = Some(maintenant);
    }
    let duree = d.capitale.regles_reseaux.duree_s;
    if actif(etat, id, maintenant) {
        *etat.contrats.entry(cle(id)).or_insert(maintenant) += duree;
    } else {
        etat.contrats.insert(cle(id), maintenant + duree);
        let avance_tx = avance_tx(d, etat, fiche);
        etat.reseaux.insert(
            id.to_string(),
            CompteReseau {
                avance_tx,
                conso: 0.0,
                depuis: maintenant,
            },
        );
    }
    Ok(())
}

/// La prochaine facture à faire : la fin du jour d'un compte, ou la fin d'un abonnement.
pub fn prochaine_facture(d: &Donnees, etat: &EtatBase) -> Option<i64> {
    let jour = d.capitale.regles_reseaux.facture_s;
    etat.reseaux
        .iter()
        .map(|(id, c)| {
            let fin = etat.contrats.get(&cle(id)).copied().unwrap_or(c.depuis);
            (c.depuis + jour).min(fin)
        })
        .min()
}

/// Fait les factures dues à `instant` (D860) : la consommation se paie sur l'avance de la veille, le
/// trop-perçu revient en déduction de l'avance du jour. Sans de quoi payer l'avance, le réseau est coupé ;
/// à la fin de l'abonnement, le trop-perçu est rendu.
pub fn facturer(d: &Donnees, etat: &mut EtatBase, instant: i64) {
    let jour = d.capitale.regles_reseaux.facture_s;
    let ids: Vec<String> = etat.reseaux.keys().cloned().collect();
    for id in ids {
        let compte = etat.reseaux[&id].clone();
        let fin_contrat = etat
            .contrats
            .get(&cle(&id))
            .copied()
            .unwrap_or(compte.depuis);
        if compte.depuis + jour > instant && fin_contrat > instant {
            continue;
        }
        let Some(fiche) = fiche(d, &id) else {
            etat.reseaux.remove(&id);
            continue;
        };
        let cout = cout_tx(d, fiche, compte.conso);
        let reste = compte.avance_tx - cout;
        let fin = fin_contrat <= instant;
        let avance = if fin { 0 } else { avance_tx(d, etat, fiche) };
        let coupe = !fin && etat.tx + reste < avance;
        if fin || coupe {
            etat.tx += reste;
            etat.reseaux.remove(&id);
            if coupe {
                etat.contrats.remove(&cle(&id));
            }
        } else {
            etat.tx += reste - avance;
            etat.reseaux.insert(
                id.clone(),
                CompteReseau {
                    avance_tx: avance,
                    conso: 0.0,
                    depuis: instant,
                },
            );
        }
        let note = Evenement::FactureReseau {
            reseau: id,
            conso: compte.conso,
            cout_tx: cout,
            rendu_tx: reste,
            avance_tx: if fin { 0 } else { avance },
            coupe,
            fin,
        };
        noter(etat, instant, note);
    }
}

/// Compte la consommation d'un pas de temps (D860).
pub fn consommer(
    etat: &mut EtatBase,
    conso_h: &std::collections::BTreeMap<String, f64>,
    pas_h: f64,
) {
    for (id, &q) in conso_h {
        if let Some(c) = etat.reseaux.get_mut(id) {
            c.conso += q * pas_h;
        }
    }
}

/// La part de sa demande que la Capitale fournit à cet abonné (D864) : moins de 1 quand elle déleste.
pub fn part(etat: &EtatBase, id: &str) -> f64 {
    etat.parts_reseaux
        .get(id)
        .copied()
        .unwrap_or(1.0)
        .clamp(0.0, 1.0)
}

/// Ce que les réseaux apportent à la Centrale à cet instant. Le Blackout (D811) ne coupe pas les abonnés :
/// l'abonnement garantit une production stable pour sa période (Jonathan, Q-K86). Mais la Capitale sert d'abord ses
/// bastions : si sa production ne suffit pas, chaque abonné n'en reçoit qu'une part (D864).
pub fn branches(d: &Donnees, etat: &EtatBase, instant: i64) -> Reseaux {
    let mut r = Reseaux::default();
    for fiche in &d.capitale.reseaux {
        if !alimente(d, etat, &fiche.id, instant) {
            continue;
        }
        // Le cadeau de la Capitale (D875) est servi en entier.
        let p = if offert(d, etat, &fiche.id, instant) {
            1.0
        } else {
            part(etat, &fiche.id)
        };
        match fiche.id.as_str() {
            "electricite" => r.mw += fiche.mw * p,
            "eau" => r.eau_m3h += fiche.m3h * p,
            "gaz" if p > 0.0 => {
                r.gaz = true;
                r.gaz_kg_h = fiche.kg_h * p;
            }
            _ => {}
        }
    }
    r
}

/// Les fins d'abonnement à venir, pour que le temps s'y arrête.
pub fn fins(d: &Donnees, etat: &EtatBase) -> Vec<i64> {
    d.capitale
        .reseaux
        .iter()
        .filter_map(|r| etat.contrats.get(&cle(&r.id)).copied())
        .chain(fin_offerte(etat))
        .filter(|&fin| fin > etat.calcule_le)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;
    use crate::etat::TUTO_FINI;
    use crate::types::Combustible;

    /// D906 : chaque ligne se réserve une part de l'abonnement à l'eau ou au gaz, au plus ce que les autres laissent ;
    /// sans abonnement, rien. L'eau de l'abonnement complète les pompes ; pompes arrêtées, elle seule.
    #[test]
    fn la_centrale_se_partage_les_abonnements() {
        use crate::actions::{jouer_avec, Action};
        use crate::energie::calculer_avec;
        let d = donnees();
        let mut etat = EtatBase::neuve_avec(d, 0);
        etat.tutoriel = TUTO_FINI;
        etat.centrale.stock.insert(Combustible::Charbon, 500.0);
        let allouer = |reseau: &str, quantite: f64| Action::AllouerAbonnement {
            ligne: 0,
            reseau: reseau.into(),
            quantite,
        };
        // Sans abonnement : refusé.
        assert!(jouer_avec(d, &mut etat, &allouer("gaz", 10.0), 0).is_err());
        for id in ["eau", "gaz"] {
            etat.contrats.insert(cle(id), 1_000_000);
        }
        // Au plus ce que permet l'abonnement.
        jouer_avec(d, &mut etat, &allouer("gaz", 1e6), 0).unwrap();
        assert_eq!(
            etat.centrale.lignes[0].abo_gaz_kg_h,
            fiche(d, "gaz").unwrap().kg_h
        );
        jouer_avec(d, &mut etat, &allouer("eau", 30.0), 0).unwrap();
        assert_eq!(alloue(&etat, "eau"), 30.0);
        let calcul = |etat: &EtatBase| {
            calculer_avec(
                &d.centrale,
                &etat.centrale,
                100.0,
                1.0,
                &branches(d, etat, 0),
            )
        };
        // Les pompes suffisent : l'eau de l'abonnement ne sert pas ; le gaz de l'abonnement avant le charbon.
        let c = calcul(&etat);
        assert!(c.pompes_mw > 0.0);
        assert_eq!(c.eau_reseau_m3h, 0.0);
        assert_eq!(c.lignes[0].combustible, Some(Combustible::Gaz));
        assert!(c.gaz_reseau_kg_h > 0.0);
        // Pompes arrêtées : l'eau de l'abonnement seule, au plus la part de la ligne.
        let arret = |arretees| Action::ArreterPompes { ligne: 0, arretees };
        jouer_avec(d, &mut etat, &arret(true), 0).unwrap();
        let c = calcul(&etat);
        assert_eq!(c.pompes_mw, 0.0);
        let chaudieres = c.lignes[0].chaudiere_m3h;
        assert!((c.eau_reseau_m3h - chaudieres.min(30.0)).abs() < 1e-9);
        // D917 : la part d'eau ne se change pas de nouveau avant la fin du délai.
        assert_eq!(
            jouer_avec(d, &mut etat, &allouer("eau", 5.0), 0),
            Err(Refus::ReglageVerrouille)
        );
        let apres = d.centrale.delai_abonnement_s;
        jouer_avec(d, &mut etat, &allouer("eau", 5.0), apres).unwrap();
        assert!((calcul(&etat).eau_reseau_m3h - 5.0_f64.min(chaudieres)).abs() < 1e-9);
        // Sans part de gaz, la chaudière brûle le charbon chargé.
        jouer_avec(d, &mut etat, &arret(false), 0).unwrap();
        jouer_avec(d, &mut etat, &allouer("gaz", 0.0), 0).unwrap();
        let c = calcul(&etat);
        assert_eq!(c.gaz_reseau_kg_h, 0.0);
        assert_eq!(c.lignes[0].combustible, Some(Combustible::Charbon));
    }

    /// D811 : le Blackout, le même pour toute la planète ; il ne coupe pas les abonnés (Q-K86).
    #[test]
    fn le_blackout_epargne_les_abonnes() {
        let d = donnees();
        let (debut, fin) = (0..400)
            .find_map(|j| blackout_du_jour(d, j))
            .expect("un blackout en 400 jours");
        assert_eq!(fin - debut, d.capitale.blackout.duree_s);
        assert_eq!(blackout(d, debut), Some((debut, fin)));
        assert_eq!(blackout(d, fin - 1), Some((debut, fin)));
        assert_ne!(blackout(d, fin), Some((debut, fin)));
        assert_eq!(blackouts_entre(d, debut - 1, debut), vec![(debut, fin)]);
        // Environ chance_pct jours sur 100.
        let n = (0..1000).filter_map(|j| blackout_du_jour(d, j)).count();
        assert!((60..=200).contains(&n), "{n}");
        let mut etat = EtatBase::neuve_avec(d, 0);
        etat.tutoriel = TUTO_FINI;
        for id in ["electricite", "eau", "gaz"] {
            etat.contrats.insert(cle(id), fin + 1);
        }
        let r = branches(d, &etat, debut);
        assert!(r.mw > 0.0);
        assert!(r.gaz);
        assert!(r.eau_m3h > 0.0);
        // D1130 : la veille, la météo l'annonce au Canal Radio.
        let mut veille = EtatBase::neuve_avec(d, debut - 86_400 - 10);
        veille.tutoriel = TUTO_FINI;
        crate::temps::avancer_avec(d, &mut veille, debut - 86_400 + 10);
        assert!(veille.journal.iter().any(|m| m.instant == debut - 86_400
            && matches!(m.quoi, crate::journal::Evenement::BlackoutAnnonce { debut: b, fin: f } if b == debut && f == fin)));
    }

    /// D697, D860 : brancher la base au réseau soulage la Centrale ; on paie la création, l'avance du jour, puis
    /// chaque jour la consommation, le trop-perçu revenant sur l'avance suivante.
    #[test]
    fn les_reseaux_de_la_capitale() {
        let d = donnees();
        let r = &d.capitale.regles_reseaux;
        let mut etat = EtatBase::neuve_avec(d, 0);
        etat.tutoriel = TUTO_FINI;
        let avant = crate::bilan::calculer_avec(d, &etat);
        etat.tx = 100_000;
        let fiche = fiche(d, "electricite").unwrap().clone();
        let creation = creation_tx(d, &etat, &fiche);
        let avance = avance_tx(d, &etat, &fiche);
        assert!(creation > 0 && avance > creation);
        abonner(d, &mut etat, "electricite", 0).unwrap();
        assert_eq!(etat.tx, 100_000 - creation - avance);
        assert_eq!(etat.contrats[&cle("electricite")], r.duree_s);
        let apres = crate::bilan::calculer_avec(d, &etat);
        assert_eq!(apres.reseau_mw, fiche.mw);
        assert!(apres.alimentation >= avant.alimentation);
        let tire_h = apres
            .reseau_conso
            .get("electricite")
            .copied()
            .unwrap_or(0.0);
        assert!(tire_h > 0.0 && tire_h <= fiche.mw + 1e-9);
        // Un jour passe : la consommation se paie sur l'avance, le trop-perçu revient.
        let tx = etat.tx;
        crate::temps::avancer_avec(d, &mut etat, r.facture_s);
        let facture = etat
            .journal
            .iter()
            .rev()
            .find_map(|m| match &m.quoi {
                Evenement::FactureReseau {
                    cout_tx,
                    rendu_tx,
                    avance_tx,
                    coupe,
                    ..
                } => Some((*cout_tx, *rendu_tx, *avance_tx, *coupe)),
                _ => None,
            })
            .expect("une facture");
        let (cout, rendu, avance2, coupe) = facture;
        assert!(!coupe);
        assert!(cout > 0 && cout <= avance, "{cout} / {avance}");
        assert_eq!(rendu, avance - cout);
        assert_eq!(etat.tx, tx + rendu - avance2);
        assert_eq!(etat.reseaux["electricite"].depuis, r.facture_s);
        // D1191 : pas de renouvellement loin de la fin.
        assert_eq!(
            abonner(d, &mut etat, "electricite", r.facture_s),
            Err(Refus::RenouvellementTropTot)
        );
        // Renouveler ajoute une semaine, à moitié prix de la création (ici, avec une fenêtre d'une semaine).
        let mut large = d.clone();
        large.capitale.regles_reseaux.renouveler_avant_s = r.duree_s;
        let tx = etat.tx;
        abonner(&large, &mut etat, "electricite", r.facture_s).unwrap();
        assert_eq!(etat.tx, tx - renouvellement_tx(d, &etat, &fiche));
        assert_eq!(etat.contrats[&cle("electricite")], 2 * r.duree_s);
        // Sans de quoi payer l'avance, le réseau est coupé.
        etat.tx = 0;
        crate::temps::avancer_avec(d, &mut etat, 2 * r.facture_s);
        assert!(!actif(&etat, "electricite", 2 * r.facture_s));
        assert!(!etat.reseaux.contains_key("electricite"));
        assert_eq!(crate::bilan::calculer_avec(d, &etat).reseau_mw, 0.0);
        assert_eq!(
            abonner(d, &mut etat, "inconnu", 0),
            Err(Refus::DemandeInvalide)
        );
        assert_eq!(
            abonner(d, &mut etat, "eau", 2 * r.facture_s),
            Err(Refus::TxInsuffisants)
        );
    }

    /// D1191 : ce qui court ne se renouvelle que dans ses dernières heures, et jamais pendant la prise en main.
    #[test]
    fn on_ne_renouvelle_qu_a_l_approche_de_la_fin() {
        let d = donnees();
        let r = &d.capitale.regles_reseaux;
        let mut etat = EtatBase::neuve_avec(d, 0);
        etat.tutoriel = TUTO_LIBRE;
        etat.tx = 1_000_000;
        abonner(d, &mut etat, "eau", 0).unwrap();
        let fin = r.duree_s;
        assert_eq!(
            abonner(d, &mut etat, "eau", fin - r.renouveler_avant_s - 1),
            Err(Refus::RenouvellementTropTot)
        );
        abonner(d, &mut etat, "eau", fin - r.renouveler_avant_s).unwrap();
        assert_eq!(etat.contrats[&cle("eau")], fin + r.duree_s);
        // Pendant la prise en main : le premier abonnement oui, le renouvellement non.
        etat.tutoriel = TUTO_OUVRIR_ANNONCES;
        abonner(d, &mut etat, "electricite", 0).unwrap();
        assert_eq!(
            abonner(d, &mut etat, "electricite", fin - 10),
            Err(Refus::DemandeInvalide)
        );
        // Les contrats et les locations suivent la même règle.
        assert_eq!(renouvelable(d, &etat, 0, 5), Ok(()));
        etat.tutoriel = TUTO_LIBRE;
        assert_eq!(
            renouvelable(d, &etat, 5 + r.renouveler_avant_s + 1, 5),
            Err(Refus::RenouvellementTropTot)
        );
    }

    /// D860 : à la fin de l'abonnement, le trop-perçu est rendu.
    #[test]
    fn la_fin_rend_le_trop_percu() {
        let d = donnees();
        let r = &d.capitale.regles_reseaux;
        let mut etat = EtatBase::neuve_avec(d, 0);
        etat.tutoriel = TUTO_FINI;
        etat.tx = 100_000;
        abonner(d, &mut etat, "eau", 0).unwrap();
        crate::temps::avancer_avec(d, &mut etat, r.duree_s + 10);
        assert!(etat.reseaux.is_empty());
        assert!(!actif(&etat, "eau", r.duree_s + 10));
        let fins = etat
            .journal
            .iter()
            .filter(|m| matches!(m.quoi, Evenement::FactureReseau { fin: true, .. }))
            .count();
        assert_eq!(fins, 1);
    }

    /// D697 : le gaz de ville fait tourner les chaudières sans stock, et ne se retire pas du stock.
    /// D907 : combustible coupé, les chaudières ne prennent que le gaz de l'abonnement, au plus la part de la ligne ;
    /// sans part, elles s'arrêtent, même avec du charbon chargé.
    #[test]
    fn la_ligne_coupe_son_combustible() {
        use crate::etat::Ligne;
        let d = donnees();
        let mut centrale = EtatBase::neuve_avec(d, 0).centrale;
        centrale.stock.insert(Combustible::Charbon, 500.0);
        centrale.lignes = vec![Ligne::simple(1, 1, 1)];
        let gaz = Reseaux {
            gaz: true,
            gaz_kg_h: 300.0,
            ..Reseaux::default()
        };
        let calcul = |c: &crate::etat::EtatCentrale| {
            crate::energie::calculer_avec(&d.centrale, c, 100.0, 1.0, &gaz)
        };
        // Ouvert, sans part de gaz : le charbon.
        let ouvert = calcul(&centrale);
        assert_eq!(ouvert.lignes[0].combustible, Some(Combustible::Charbon));
        assert!(ouvert.lignes[0].mw > 0.0);
        // Coupé, sans part : la chaudière s'arrête.
        centrale.lignes[0].combustible_coupe = true;
        let coupe = calcul(&centrale);
        assert_eq!(coupe.lignes[0].chaudieres_a_sec, 1);
        assert_eq!(coupe.lignes[0].mw, 0.0);
        assert_eq!(coupe.combustibles_kg_h.get(&Combustible::Charbon), None);
        // Coupé, avec une petite part de gaz : la ligne tourne au rythme de ce gaz, sans rien prendre au stock.
        centrale.lignes[0].abo_gaz_kg_h = 6.0;
        let peu = calcul(&centrale);
        assert_eq!(peu.lignes[0].combustible, Some(Combustible::Gaz));
        assert!((peu.gaz_reseau_kg_h - 6.0).abs() < 1e-6);
        assert!(
            peu.combustibles_kg_h.is_empty(),
            "{:?}",
            peu.combustibles_kg_h
        );
        assert!(peu.lignes[0].mw > 0.0 && peu.lignes[0].mw < ouvert.lignes[0].mw);
        assert!(peu.lignes[0].eau_m3h < peu.lignes[0].chaudiere_m3h);
    }

    /// D917 : l'abonnement eau désactivé pour une ligne ne lui donne rien ; sa part reste réservée.
    #[test]
    fn l_abonnement_eau_se_desactive() {
        use crate::etat::Ligne;
        let d = donnees();
        let mut centrale = EtatBase::neuve_avec(d, 0).centrale;
        centrale.stock.insert(Combustible::Charbon, 500.0);
        centrale.lignes = vec![Ligne::simple(1, 1, 1)];
        centrale.lignes[0].pompes_arretees = true;
        centrale.lignes[0].abo_eau_m3h = 20.0;
        let eau = Reseaux {
            eau_m3h: 50.0,
            ..Reseaux::default()
        };
        let calcul = |c: &crate::etat::EtatCentrale| {
            crate::energie::calculer_avec(&d.centrale, c, 100.0, 1.0, &eau)
        };
        assert!((calcul(&centrale).lignes[0].eau_reseau_m3h - 20.0).abs() < 1e-9);
        centrale.lignes[0].abo_eau_coupe = true;
        assert_eq!(calcul(&centrale).lignes[0].eau_reseau_m3h, 0.0);
        assert_eq!(centrale.lignes[0].abo_eau_m3h, 20.0);
    }

    #[test]
    fn le_gaz_de_ville() {
        let d = donnees();
        let mut etat = EtatBase::neuve_avec(d, 0);
        etat.tutoriel = TUTO_FINI;
        etat.centrale.stock.clear();
        etat.centrale.priorites = vec![Combustible::Gaz];
        for l in &mut etat.centrale.lignes {
            l.priorites = None;
            l.abo_gaz_kg_h = 1_000.0;
        }
        let r = Reseaux {
            gaz: true,
            gaz_kg_h: 1_000.0,
            ..Reseaux::default()
        };
        let sans = crate::energie::calculer(&d.centrale, &etat.centrale, 100.0, 1.0);
        let avec = crate::energie::calculer_avec(&d.centrale, &etat.centrale, 100.0, 1.0, &r);
        assert!(avec.gaz_reseau_kg_h >= 0.0);
        assert_eq!(avec.combustibles_kg_h.get(&Combustible::Gaz), None);
        assert!(avec.net_mw >= sans.net_mw);
        // D905 : au-delà de l'abonnement, le gaz se prend au stock de la Centrale.
        let peu = Reseaux {
            gaz: true,
            gaz_kg_h: avec.gaz_reseau_kg_h / 2.0,
            ..Reseaux::default()
        };
        let moitie = crate::energie::calculer_avec(&d.centrale, &etat.centrale, 100.0, 1.0, &peu);
        let stock = moitie
            .combustibles_kg_h
            .get(&Combustible::Gaz)
            .copied()
            .unwrap_or(0.0);
        assert!((stock - avec.gaz_reseau_kg_h / 2.0).abs() < 1e-9, "{stock}");
    }

    /// D905, D906 (Jonathan, 11/12) : l'eau de l'abonnement complète les pompes des lignes, selon la part réservée à
    /// chacune. Son exemple : une pompe Gen I par ligne, quatre chaudières qui en manquent ; l'abonnement les complète.
    #[test]
    fn l_eau_de_l_abonnement_complete_les_lignes() {
        use crate::etat::Ligne;
        let d = donnees();
        let mut centrale = EtatBase::neuve_avec(d, 0).centrale;
        let ligne = Ligne {
            pompes: vec![Some(1)],
            chaudieres: vec![Some(0); 4],
            turbines: vec![Some(1), Some(1)],
            abo_eau_m3h: 25.0,
            ..Ligne::default()
        };
        centrale.lignes = vec![ligne.clone(), ligne];
        let g = |n: usize| &d.centrale.generations[n];
        let sans = crate::energie::calculer(&d.centrale, &centrale, 100.0, 1.0);
        // Sans abonnement : chaque ligne n'a que l'eau de sa pompe.
        assert_eq!(sans.lignes[0].eau_m3h, g(1).pompe_m3h);
        let manque = 4.0 * g(0).chaudiere_m3h - g(1).pompe_m3h;
        assert!(manque > 0.0);
        // L'abonnement donne 50 m³/h ; chaque ligne s'en est réservé 25, au plus ce qui lui manque.
        let eau = Reseaux {
            eau_m3h: 50.0,
            ..Reseaux::default()
        };
        let avec = crate::energie::calculer_avec(&d.centrale, &centrale, 100.0, 1.0, &eau);
        let part = manque.min(25.0);
        for l in &avec.lignes {
            assert!((l.eau_reseau_m3h - part).abs() < 1e-9);
            assert!((l.eau_m3h - g(1).pompe_m3h - part).abs() < 1e-9);
        }
        assert!(avec.net_mw > sans.net_mw);
        // Une ligne sans part n'en reçoit rien ; la Capitale qui déleste baisse chaque part d'autant.
        centrale.lignes[1].abo_eau_m3h = 0.0;
        let une = crate::energie::calculer_avec(&d.centrale, &centrale, 100.0, 1.0, &eau);
        assert_eq!(une.lignes[1].eau_reseau_m3h, 0.0);
        assert!((une.lignes[0].eau_reseau_m3h - part).abs() < 1e-9);
        let peu = Reseaux {
            eau_m3h: part / 2.0,
            ..Reseaux::default()
        };
        let delestee = crate::energie::calculer_avec(&d.centrale, &centrale, 100.0, 1.0, &peu);
        assert!((delestee.lignes[0].eau_reseau_m3h - part / 2.0).abs() < 1e-9);
    }

    /// D875, D876 : le programme d'aide aux nouveaux colons. La Capitale offre son électricité et son eau dès que la
    /// Centrale y est branchée (rien n'est compté, pas de gaz), jusqu'au palier voté au Parlement ; le colon est
    /// prévenu, le cadeau s'arrête après le préavis, et pour toujours.
    #[test]
    fn le_programme_d_aide_aux_nouveaux() {
        use crate::etat::{TUTO_ACTIVER_QUAI, TUTO_ALLUMER_CENTRALE};
        use crate::parlement::AIDE_NOUVEAUX_DEFAUT;
        let d = donnees();
        let elec = fiche(d, "electricite").unwrap().mw;
        let mut etat = EtatBase::arrivee_avec(d, 0);
        etat.tutoriel = TUTO_ALLUMER_CENTRALE;
        assert_eq!(branches(d, &etat, 0).mw, 0.0);
        etat.tutoriel = TUTO_ACTIVER_QUAI;
        let r = branches(d, &etat, 0);
        assert_eq!(r.mw, elec);
        assert!(r.eau_m3h > 0.0);
        assert!(!r.gaz);
        assert!(crate::bilan::calculer_avec(d, &etat)
            .reseau_conso
            .is_empty());
        // Une base d'avant le scénario n'est pas dans le programme.
        assert_eq!(branches(d, &EtatBase::neuve_avec(d, 0), 0).mw, 0.0);
        // D1191 : la prise en main jouée fait prendre les trois abonnements avec le prêt de départ : la base a quitté le
        // programme, ses réseaux se paient.
        let (mut fini, t) = crate::actions::prise_en_main_jouee(&d.planete, 1_000).unwrap();
        assert!(fini.pret_depart);
        for reseau in ABONNEMENTS_TUTO {
            assert!(actif(&fini, reseau, t), "{reseau}");
        }
        assert!(fini.sortie_aide.is_some_and(|fin| fin <= t));
        assert!(!offert(d, &fini, "electricite", t));
        assert!(fini.tx >= 0);
        // Sans abonnement : toujours dans le programme, sous le palier.
        fini.sortie_aide = None;
        fini.contrats.retain(|cle, _| !cle.starts_with("reseau_"));
        fini.reseaux.clear();
        assert!(crate::vue::points(&fini) < i64::from(AIDE_NOUVEAUX_DEFAUT));
        verifier_aide(d, &mut fini, t);
        assert_eq!(fini.sortie_aide, None);
        assert_eq!(branches(d, &fini, t + 30 * 86_400).mw, elec);
        // Le palier atteint : prévenu, encore servi pendant le préavis, puis plus rien.
        fini.batiments
            .get_mut(&crate::types::IdBatiment::Commandement)
            .unwrap()
            .niveau = 30;
        assert!(crate::vue::points(&fini) >= i64::from(AIDE_NOUVEAUX_DEFAUT));
        verifier_aide(d, &mut fini, t);
        let fin = t + d.capitale.regles_reseaux.preavis_aide_s;
        assert_eq!(fini.sortie_aide, Some(fin));
        assert!(fini
            .journal
            .iter()
            .any(|e| matches!(e.quoi, Evenement::FinAideNouveaux { fin: f, .. } if f == fin)));
        assert_eq!(branches(d, &fini, fin - 1).mw, elec);
        assert_eq!(branches(d, &fini, fin).mw, 0.0);
        assert!(fins(d, &fini).contains(&fin));
        // Pour toujours : on ne repasse pas sous le palier.
        fini.batiments
            .get_mut(&crate::types::IdBatiment::Commandement)
            .unwrap()
            .niveau = 1;
        verifier_aide(d, &mut fini, fin + 10);
        assert_eq!(branches(d, &fini, fin + 10).mw, 0.0);
    }
}
