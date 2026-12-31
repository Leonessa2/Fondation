//! La couverture d'un allié (BIBLE §11.3, D60, D689).
//!
//! Un colon envoie une flotte armée chez un autre colon de sa planète ; arrivée, elle y reste en
//! couverture et défend sa base si un pillard la raide (D685). Le moteur fait partir la flotte, dit
//! si elle est en poste, l'ajoute aux défenseurs du raid et lui applique ses blessures ; le serveur
//! tient la liste des couvertures de chaque base.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::combat::{self, Camp, Combat};
use crate::donnees::{Donnees, Point};
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::flottes::Flotte;

/// Une flotte partie couvrir la base d'un autre colon de sa planète (D689).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Couverture {
    /// L'identifiant de la base couverte (tenu par le serveur).
    pub base: String,
    /// Son nom, pour l'afficher.
    pub nom: String,
    /// Où elle est.
    #[ts(type = "[number, number]")]
    pub point: Point,
    /// La flotte a combattu en renfort pendant cette couverture : la prime Support est doublée (D804).
    #[serde(default)]
    pub combattu: bool,
    /// D1122 : un soutien d'une structure de la planète (`base` : `bastion:N`, `superviseur:N`, `metropole:ID`,
    /// `capitale`) plutôt que la base d'un colon.
    #[serde(default)]
    pub structure: bool,
}

/// Une flotte en couverture qui a défendu une base pendant un raid (D689), dans l'issue du raid.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Renfort {
    /// La base du colon qui couvre, et sa flotte.
    pub base: String,
    pub flotte: usize,
    /// Ses véhicules au combat, dans l'ordre de ses unités « tank » (après celles du défenseur).
    pub vaisseaux: Vec<usize>,
}

/// La flotte `numero` part couvrir une base ; rend son heure d'arrivée.
pub fn partir(
    d: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    couverture: Couverture,
    maintenant: i64,
) -> Result<i64, Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    let flotte = etat
        .flottes
        .get(numero)
        .filter(|f| !f.vaisseaux.is_empty())
        .ok_or(Refus::EmplacementVide)?;
    if flotte.saut.is_some() {
        return Err(Refus::PasSurPlace);
    }
    combat::prete_a_tirer(d, flotte)?;
    flotte.depart_possible(d)?;
    let trajet = crate::flottes::trajet_ou_refus(d, etat, numero, couverture.point, maintenant)?;
    if trajet.maree.is_some() {
        return Err(Refus::LieuInaccessible);
    }
    let arrivee = trajet.arrivee;
    let flotte = &mut etat.flottes[numero];
    flotte.partir(trajet, maintenant);
    flotte.couverture = Some(couverture);
    Ok(arrivee)
}

/// Vrai si la flotte est arrivée chez la base `base` et la couvre.
pub fn en_poste(d: &Donnees, flotte: &Flotte, base: &str) -> bool {
    flotte
        .couverture
        .as_ref()
        .is_some_and(|c| c.base == base && flotte.est_a(d, c.point))
}

/// La flotte en couverture a défendu la base pendant le raid : ses blessures, à 0 % rapatriée chez
/// elle (D40), et le Canal Radio. `part` : ce que le pillard devra réparer de ses points perdus (D1832).
pub fn defendre(
    d: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    combat: &Combat,
    rang: usize,
    part: f64,
) {
    let Some(issue) = &combat.raid else {
        return;
    };
    let Some(renfort) = issue.renforts.get(rang) else {
        return;
    };
    let avant = issue.defenseurs.len()
        + issue.renforts[..rang]
            .iter()
            .map(|r| r.vaisseaux.len())
            .sum::<usize>();
    let fin = combat.sante.last().cloned().unwrap_or_default();
    let sante: Vec<f64> = combat
        .unites
        .iter()
        .zip(&fin)
        .filter(|(u, _)| u.camp == Camp::Defenseur && u.genre == "tank")
        .map(|(_, &h)| h)
        .skip(avant)
        .take(renfort.vaisseaux.len())
        .collect();
    let base = etat.position(d);
    let Some(flotte) = etat.flottes.get_mut(numero) else {
        return;
    };
    // D1824 : ce qu'il lui faudra réparer.
    let perdus = crate::metiers::points_a_reparer(
        d,
        flotte,
        renfort.vaisseaux.iter().copied().zip(sante.iter().copied()),
    );
    // D2077 : ses véhicules ont tiré leurs munitions.
    let unites = combat.unites.iter().enumerate();
    let unites = unites.filter(|(_, u)| u.camp == Camp::Defenseur && u.genre == "tank");
    let rangs = unites.map(|(j, _)| j).skip(avant);
    let siens: Vec<(usize, usize)> = renfort.vaisseaux.iter().copied().zip(rangs).collect();
    combat::consommer_unites(d, flotte, combat, &siens);
    for (&i, h) in renfort.vaisseaux.iter().zip(&sante) {
        if let Some(v) = flotte.vaisseaux.get_mut(i) {
            v.degats_pct = ((1.0 - h) * 100.0).clamp(0.0, 100.0);
        }
    }
    let detruite = !sante.is_empty() && sante.iter().all(|&h| h <= 1e-9);
    if let Some(c) = flotte.couverture.as_mut() {
        c.combattu = true;
    }
    if detruite {
        flotte.tomber(d, base);
    }
    // D1810 : la prime de la ligue Support, pour ce que cette flotte-là a ôté au pillard.
    if let Some(premiere) = combat
        .unites
        .iter()
        .enumerate()
        .filter(|(_, u)| u.camp == Camp::Defenseur && u.genre == "tank")
        .map(|(k, _)| k)
        .nth(avant)
    {
        crate::metiers::payer_renfort(
            d,
            etat,
            combat,
            (premiere..premiere + renfort.vaisseaux.len(), perdus),
            (&issue.cible, &issue.attaquant),
            part,
        );
    }
    let raconte = crate::journal::Evenement::CouvertureCombat {
        flotte: numero,
        base: issue.cible.clone(),
        attaquant: issue.attaquant.clone(),
        repousse: combat.flotte_detruite,
        flotte_detruite: detruite,
    };
    crate::journal::noter(etat, combat.instant, raconte);
    // D1115 : ses unités à 0 % meurent.
    etat.enterrer(d, combat.instant);
}

/// D1122 : une structure de la planète `ici` qu'une flotte de colon peut soutenir (un bastion `bastion:N`, un
/// Superviseur, une Métropole, la Capitale) : son nom et sa position.
pub fn structure(ici: &Donnees, id: &str) -> Option<(String, Point)> {
    if let Some(n) = crate::front::bastion_de(id) {
        let f = ici.carte.bastions.get(n)?;
        return Some((format!("Bastion {}", f.nom), f.point));
    }
    let rang = crate::superviseurs::rang_de(ici, id)?;
    let (_, point) = crate::superviseurs::structures(ici).into_iter().nth(rang)?;
    let nom = if rang < ici.carte.superviseurs.len() {
        format!("Superviseur {}", rang + 1)
    } else if id == crate::superviseurs::CAPITALE {
        "Capitale".to_string()
    } else {
        id.to_string()
    };
    Some((nom, point))
}

/// D1122 : vrai si la flotte est en soutien de la structure `id` et sur place.
pub fn en_soutien(d: &Donnees, flotte: &Flotte, id: &str) -> bool {
    flotte
        .couverture
        .as_ref()
        .is_some_and(|c| c.structure && c.base == id && flotte.est_a(d, c.point))
}

/// D1828 : la flotte `numero`, en soutien d'une structure (`combat.structure`), s'est battue contre une flotte d'une autre
/// planète : ses véhicules sont les unités `rangs` du combat. Elle garde ses dégâts et de quoi revoir le combat ; la ligue
/// Support paie comme pour la colonie d'un voisin (D1810, D1824). `epargnes` : les points que sa présence a épargnés à la
/// structure ; `part` : ce que l'attaquant devra réparer de ses points perdus (D1832). Rend les points qu'elle a ôtés aux
/// véhicules de l'attaquant.
pub fn defendre_structure(
    d: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    combat: &Combat,
    rangs: std::ops::Range<usize>,
    (attaquant, origine): (&str, &str),
    (epargnes, part): (f64, f64),
) -> f64 {
    let (Some(structure), Some(flotte)) = (&combat.structure, etat.flottes.get(numero)) else {
        return 0.0;
    };
    let fin = combat.sante.last().cloned().unwrap_or_default();
    let santes: Vec<(usize, f64)> = rangs
        .clone()
        .filter_map(|k| Some((combat.unites.get(k)?.vaisseau?, *fin.get(k)?)))
        .collect();
    let perdus = crate::metiers::points_a_reparer(d, flotte, santes.iter().copied());
    let otes = crate::metiers::points_otes(combat, Camp::Assaillant, Some(rangs.clone())).0;
    let prime_tx = crate::metiers::payer_renfort(
        d,
        etat,
        combat,
        (rangs.clone(), perdus),
        (&structure.cible, attaquant),
        part,
    );
    let vue = combat::VuDuSoutien {
        attaquant: attaquant.to_string(),
        origine: origine.to_string(),
        premier: rangs.start,
        nombre: rangs.len(),
        otes,
        epargnes,
        prime_tx,
        horde: None,
    };
    combat::garder_soutien(etat, numero, combat, vue);
    if let Some(flotte) = etat.flottes.get_mut(numero) {
        let siens = rangs.filter_map(|k| Some((combat.unites.get(k)?.vaisseau?, k)));
        combat::consommer_unites(d, flotte, combat, &siens.collect::<Vec<_>>());
    }
    accuser(
        d,
        etat,
        numero,
        &santes,
        (&structure.cible, attaquant, combat.flotte_detruite),
        combat.instant,
    );
    otes
}

/// D1122 : la flotte `numero`, en soutien de la structure `nom`, s'est battue contre `attaquant` : ses véhicules gardent
/// leurs dégâts (`santes` : santé finale par numéro), à 0 % elle est rapatriée chez elle ; son journal le dit. D2077 : ils y ont
/// tiré leurs munitions.
pub fn blesser(
    d: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    santes: &[(usize, f64)],
    quoi: (&str, &str, bool),
    instant: i64,
) {
    if let Some(flotte) = etat.flottes.get_mut(numero) {
        let rangs: Vec<usize> = santes.iter().map(|(i, _)| *i).collect();
        combat::depenser_munitions(d, flotte, &rangs);
    }
    accuser(d, etat, numero, santes, quoi, instant);
}

/// Les dégâts, le retour à 0 % et le journal d'une flotte en soutien, ses munitions déjà comptées.
fn accuser(
    d: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    santes: &[(usize, f64)],
    (nom, attaquant, repousse): (&str, &str, bool),
    instant: i64,
) {
    let base = etat.position(d);
    let Some(flotte) = etat.flottes.get_mut(numero) else {
        return;
    };
    for &(i, h) in santes {
        if let Some(v) = flotte.vaisseaux.get_mut(i) {
            v.degats_pct = ((1.0 - h) * 100.0).clamp(v.degats_pct, 100.0);
        }
    }
    let detruite = !santes.is_empty() && santes.iter().all(|&(_, h)| h <= 1e-9);
    if let Some(c) = flotte.couverture.as_mut() {
        c.combattu = true;
    }
    if detruite {
        flotte.tomber(d, base);
    }
    let raconte = crate::journal::Evenement::CouvertureCombat {
        flotte: numero,
        base: nom.to_string(),
        attaquant: attaquant.to_string(),
        repousse,
        flotte_detruite: detruite,
    };
    crate::journal::noter(etat, instant, raconte);
    etat.enterrer(d, instant);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::donnees;
    use crate::etat::{EtatBase, TUTO_FINI};
    use crate::flottes::Vaisseau;

    fn buggy(d: &Donnees, tourelles: f64) -> Vaisseau {
        let mut v = Vaisseau::d_usine(d, "buggy");
        for (e, objet, n) in [
            ("veh_poste", "ia_bord", 1.0),
            ("veh_generateur", "cellule_energie", 3.0),
            ("veh_moteur", "moteur_m4", 1.0),
            ("veh_combat", crate::armes::VIEUX_STOCK, tourelles),
        ] {
            if !v.equipements.iter().any(|x| x == e) {
                v.equipements.push(e.into());
            }
            v.contenus.insert(e.into(), [(objet.to_string(), n)].into());
        }
        v
    }

    fn colon(d: &Donnees, tourelles: f64) -> EtatBase {
        let mut e = EtatBase::neuve_avec(d, 0);
        e.tutoriel = TUTO_FINI;
        let mut f = Flotte::vide(e.position(d));
        // D1129 : à sec, une flotte ne part pas.
        f.soute.insert("carburant".into(), 200.0);
        f.vaisseaux.push(buggy(d, tourelles));
        f.vaisseaux.push(buggy(d, tourelles));
        f.soute.insert("munitions_magique".into(), 1_000.0);
        e.flottes = vec![f];
        e
    }

    fn chez(d: &Donnees) -> Couverture {
        let point = d
            .carte
            .emplacements
            .iter()
            .map(|e| e.point)
            .find(|p| *p != EtatBase::neuve_avec(d, 0).position(d));
        Couverture {
            base: "voisine".into(),
            nom: "Avant-poste de Vera".into(),
            point: point.unwrap_or(d.carte.base),
            combattu: false,
            structure: false,
        }
    }

    #[test]
    fn la_flotte_part_couvrir_et_s_y_poste() {
        let d = donnees();
        let mut e = colon(d, 3.0);
        let c = chez(d);
        let arrivee = partir(d, &mut e, 0, c.clone(), 10).unwrap();
        assert!(arrivee > 10);
        assert!(
            !en_poste(d, &e.flottes[0], "voisine"),
            "en route, pas encore en poste"
        );
        crate::temps::avancer_avec(d, &mut e, arrivee + 1);
        assert!(en_poste(d, &e.flottes[0], "voisine"));
        assert!(!en_poste(d, &e.flottes[0], "ailleurs"));
        // D802 : les heures en poste comptent pour le classement des Supports.
        let avant = e.couverture_h;
        crate::temps::avancer_avec(d, &mut e, arrivee + 1 + 7200);
        assert!((e.couverture_h - avant - 2.0).abs() < 1e-6);
        // Un autre ordre met fin à la couverture.
        e.flottes[0].arreter(arrivee + 4 * 3600 + 2);
        assert!(e.flottes[0].couverture.is_none());
    }

    #[test]
    fn sans_arme_on_ne_couvre_pas() {
        let d = donnees();
        let mut e = colon(d, 0.0);
        for v in &mut e.flottes[0].vaisseaux {
            v.contenus.remove("veh_combat");
            v.equipements.retain(|x| x != "veh_combat");
        }
        assert_eq!(partir(d, &mut e, 0, chez(d), 10), Err(Refus::SansArme));
        let mut e = colon(d, 3.0);
        e.tutoriel = 0;
        assert_eq!(
            partir(d, &mut e, 0, chez(d), 10),
            Err(Refus::DemandeInvalide)
        );
    }

    #[test]
    fn le_renfort_defend_la_base_raidee() {
        let d = donnees();
        let mut couvreur = colon(d, 3.0);
        let c = chez(d);
        let arrivee = partir(d, &mut couvreur, 0, c.clone(), 10).unwrap();
        crate::temps::avancer_avec(d, &mut couvreur, arrivee + 1);
        // Le pillard : un Buggy peu armé ; la cible : une base neuve, sans flotte.
        let mut pillard = colon(d, 1.0);
        pillard.flottes[0].vaisseaux.truncate(1);
        let mut cible = EtatBase::neuve_avec(d, 0);
        cible.tutoriel = TUTO_FINI;
        cible.flottes.clear();
        let seul = crate::raids::jouer(
            d,
            &pillard.flottes[0],
            0,
            &cible,
            1e9,
            arrivee + 2,
            &[],
            0.0,
        );
        let renforts = [("Avant-poste d'Ilsa".to_string(), 0, &couvreur.flottes[0])];
        let aide = crate::raids::jouer(
            d,
            &pillard.flottes[0],
            0,
            &cible,
            1e9,
            arrivee + 2,
            &renforts,
            0.0,
        );
        let issue = aide.raid.as_ref().unwrap();
        assert_eq!(issue.renforts.len(), 1);
        assert_eq!(issue.renforts[0].vaisseaux, vec![0, 1]);
        let tanks = |c: &Combat| {
            c.unites
                .iter()
                .filter(|u| u.camp == Camp::Defenseur && u.genre == "tank")
                .count()
        };
        assert_eq!(tanks(&aide), tanks(&seul) + 2);
        // Avec le renfort, la base s'en sort mieux et le pillard tombe.
        assert!(issue.base_apres_pct >= seul.raid.as_ref().unwrap().base_apres_pct);
        assert!(aide.flotte_detruite);
        let avant = couvreur.flottes[0].soute["munitions_magique"];
        defendre(d, &mut couvreur, 0, &aide, 0, 1.0);
        // D2077 : ses deux Fox y ont tiré leurs munitions.
        assert!(couvreur.flottes[0].soute["munitions_magique"] < avant);
        // Les badges gagnés viennent après (D1748).
        let badge = |m: &&crate::journal::Message| {
            !matches!(m.quoi, crate::journal::Evenement::HautFait { .. })
        };
        let dernier = couvreur.journal.iter().rev().find(badge).unwrap();
        assert!(matches!(
            &dernier.quoi,
            crate::journal::Evenement::CouvertureCombat { repousse: true, .. }
        ));
    }
}
