//! Les raids entre colons de planètes différentes (BIBLE §11.2 ter, D35, D673, D685).
//!
//! Une flotte terrestre armée, en escale dans une Métropole d'une autre planète (D598), part raider
//! une colonie de cette planète. Arrivée, elle se bat contre les défenses de la base : tourelles du
//! Périmètre, gardes d'Open Security, véhicules des flottes arrêtées à la base. La base y perd de son
//! état ; sous un seuil, la flotte pille du minerai brut ou raffiné (jamais de TX), au plus ce que le
//! « train » laisse (une part du minerai stocké pour tout le raid). Le serveur tient le train (la
//! fenêtre avant l'arrivée des forces de sécurité), la sécurisation et les primes (D673) : ce module
//! ne fait que les calculs et leurs effets sur chacune des deux bases.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::actions::Refus;
use crate::combat::{self, Camp, Cible, Combat, Hasard, Profil, UniteCombat};
use crate::donnees::{Donnees, Point, ReglesRaid};
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::trajets;

/// Le Superviseur qui repère le pillard (D605, D808) : le plus proche de la Métropole d'où il part,
/// là où les radars le voient entrer sur la route. `None` si la carte n'en a pas.
pub fn superviseur_qui_repere(ici: &Donnees, depuis: Point) -> Option<usize> {
    ici.carte
        .superviseurs
        .iter()
        .enumerate()
        .min_by(|a, b| trajets::distance(*a.1, depuis).total_cmp(&trajets::distance(*b.1, depuis)))
        .map(|(i, _)| i)
}

/// L'alerte du Superviseur à la colonie visée (D605, D808) : un pillard d'une autre planète vient la
/// raider ; `arrivee` à l'heure de la colonie.
#[allow(clippy::too_many_arguments)]
pub fn alerter_cible(
    ici: &Donnees,
    cible: &mut EtatBase,
    pillard: &str,
    planete: &str,
    vehicules: usize,
    depuis: Point,
    arrivee: i64,
    instant: i64,
) {
    let Some(superviseur) = superviseur_qui_repere(ici, depuis) else {
        return;
    };
    crate::journal::noter(
        cible,
        instant,
        crate::journal::Evenement::AlerteSuperviseur {
            superviseur,
            pillard: pillard.to_string(),
            planete: planete.to_string(),
            vehicules,
            arrivee,
        },
    );
}

/// Une flotte partie de son escale raider une colonie (D685).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RaidEnRoute {
    /// L'identifiant de la base visée (tenu par le serveur).
    pub base: String,
    /// Son nom, pour l'afficher.
    pub nom: String,
    #[ts(type = "[number, number]")]
    pub point: Point,
    #[ts(type = "number")]
    pub depart: i64,
    #[ts(type = "number")]
    pub arrivee: i64,
    /// L'instant où la flotte a fait demi-tour (D693, D43) : elle rentre à son escale, au même pas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub demi_tour: Option<i64>,
}

impl RaidEnRoute {
    /// L'heure où le raid finit : à la colonie, ou de retour à l'escale après un demi-tour.
    pub fn fin(&self) -> i64 {
        self.demi_tour.map_or(self.arrivee, |t| 2 * t - self.depart)
    }
}

/// L'issue d'un raid (D685), dans le compte rendu du combat que reçoivent les deux colons.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IssueRaid {
    /// Le nom de la base de l'assaillant.
    pub attaquant: String,
    /// Le nom de la base attaquée.
    pub cible: String,
    /// La planète de la base attaquée.
    pub planete: String,
    /// L'état de la base avant et après le combat, en %.
    pub base_avant_pct: f64,
    pub base_apres_pct: f64,
    /// Ce que l'assaillant a pillé.
    pub pille: BTreeMap<String, f64>,
    /// La base est tombée à 0 % : les forces de sécurité la sécurisent (D35).
    pub tombee: bool,
    /// Les véhicules du défenseur au combat (flotte, véhicule), dans l'ordre de ses unités « tank ».
    #[serde(default)]
    pub defenseurs: Vec<(usize, usize)>,
    /// Les flottes d'autres colons en couverture chez lui (D689), après ses propres véhicules.
    #[serde(default)]
    pub renforts: Vec<crate::couvertures::Renfort>,
    /// La prime touchée par l'assaillant pour avoir raidé un pillard (D673), en TX.
    #[serde(default)]
    #[ts(type = "number")]
    pub prime_tx: i64,
}

/// Ce qu'un raid peut piller : le minerai brut ou raffiné (D35), pas les déchets ni les lingots.
/// PROVISOIRE (Q-K71).
pub fn pillable(d: &Donnees, objet: &str) -> bool {
    d.objet(objet)
        .is_some_and(|o| o.categorie == "roche" || o.categorie == "ressource")
        && !matches!(objet, "scories" | "ferraille")
        && !objet.starts_with("lingot_")
}

/// Le minerai que la base a en stock, en kg.
pub fn minerai_stocke_kg(d: &Donnees, etat: &EtatBase) -> f64 {
    etat.entrepot
        .iter()
        .filter(|(objet, _)| pillable(d, objet))
        .map(|(objet, quantite)| quantite * d.poids_kg(objet))
        .sum()
}

/// L'état de la base face à un raid, en % : ce que les dégâts généraux lui laissent.
pub fn etat_base_pct(etat: &EtatBase) -> f64 {
    (100.0 - etat.degats_pct).clamp(0.0, 100.0)
}

/// La prime mise sur la tête d'un pillard pour ce raid (D673).
pub fn prime(r: &ReglesRaid, pille_kg: f64) -> f64 {
    r.prime_tx + r.prime_par_tonne_tx * pille_kg / 1000.0
}

/// Ce qu'il reste d'une prime posée à `pose` : elle baisse jusqu'à rien (D673).
pub fn prime_restante(r: &ReglesRaid, prime_tx: f64, pose: i64, maintenant: i64) -> f64 {
    let ecoule = (maintenant - pose).max(0) as f64;
    let duree = r.prime_duree_s.max(1) as f64;
    (prime_tx * (1.0 - ecoule / duree)).max(0.0)
}

/// Envoie la flotte `numero`, en escale sur la planète de `ici`, raider la base `base` (au point
/// `point` de cette planète). Rend l'instant de son arrivée.
#[allow(clippy::too_many_arguments)]
pub fn partir(
    d: &Donnees,
    ici: &Donnees,
    etat: &mut EtatBase,
    numero: usize,
    base: &str,
    nom: &str,
    point: Point,
    maintenant: i64,
) -> Result<i64, Refus> {
    if etat.tutoriel < TUTO_LIBRE {
        return Err(Refus::DemandeInvalide);
    }
    let tutoriel = etat.tutoriel;
    let flotte = etat
        .flottes
        .get_mut(numero)
        .filter(|f| !f.vaisseaux.is_empty())
        .ok_or(Refus::EmplacementVide)?;
    let ville = flotte
        .escale(maintenant)
        .ok_or(Refus::PasSurPlace)?
        .to_string();
    if d.planete_de_ville(&ville).map(|p| p.id.as_str()) != Some(ici.planete.as_str()) {
        return Err(Refus::PasSurPlace);
    }
    if combat::combattants(d, flotte).is_empty() {
        return Err(Refus::SansArme);
    }
    let depuis = ici.carte.villes.get(&ville).copied().unwrap_or(point);
    let vitesse = flotte.vitesse_u_s(d, tutoriel).max(1e-6);
    let arrivee = maintenant + (trajets::distance(depuis, point) / vitesse).ceil() as i64;
    let saut = flotte.saut.as_mut().ok_or(Refus::PasSurPlace)?;
    saut.raid = Some(RaidEnRoute {
        base: base.to_string(),
        nom: nom.to_string(),
        point,
        depart: maintenant,
        arrivee,
        demi_tour: None,
    });
    Ok(arrivee)
}

/// Le pillard fait demi-tour (D693, D43) : la flotte `numero`, en route vers sa colonie, rentre à son
/// escale au même pas. Rend l'heure de son retour. Un poursuivant qui arrive au point de rencontre
/// avant ce retour le rattrape quand même (le serveur compare les deux heures).
pub fn demi_tour(etat: &mut EtatBase, numero: usize, maintenant: i64) -> Result<i64, Refus> {
    let raid = etat
        .flottes
        .get_mut(numero)
        .and_then(|f| f.saut.as_mut())
        .and_then(|s| s.raid.as_mut())
        .filter(|r| r.demi_tour.is_none() && r.depart <= maintenant && maintenant < r.arrivee)
        .ok_or(Refus::DemandeInvalide)?;
    raid.demi_tour = Some(maintenant);
    let retour = raid.fin();
    let raconte = crate::journal::Evenement::DemiTour {
        flotte: numero,
        cible: raid.nom.clone(),
        retour,
    };
    crate::journal::noter(etat, maintenant, raconte);
    Ok(retour)
}

/// La flotte qui a fait demi-tour est de retour à son escale (D693) : plus de raid.
pub fn rentrer(etat: &mut EtatBase, numero: usize) {
    if let Some(saut) = etat.flottes.get_mut(numero).and_then(|f| f.saut.as_mut()) {
        saut.raid = None;
    }
}

/// Joue le raid de la flotte `numero` de l'assaillant contre la base `cible`, telle qu'elle est à
/// `instant` ; ne change rien. `ici` : les chiffres de la planète de la cible. `plafond_kg` : ce que
/// le train laisse encore piller. `renforts` : les flottes d'autres colons en couverture à la base
/// (nom de leur base, numéro, flotte), qui la défendent aussi (D689). `butin_pct` : le butin en plus
/// de l'assaillant (Raider, D690).
#[allow(clippy::too_many_arguments)]
pub fn jouer(
    ici: &Donnees,
    flotte: &crate::flottes::Flotte,
    numero: usize,
    cible: &EtatBase,
    plafond_kg: f64,
    instant: i64,
    renforts: &[(String, usize, &crate::flottes::Flotte)],
    butin_pct: f64,
) -> Combat {
    let d = ici;
    let r = &d.flottes.combat;
    let mut unites = Vec::new();
    let mut profils: Vec<Profil> = Vec::new();
    let mut sante = Vec::new();
    for i in combat::combattants(d, flotte) {
        let v = &flotte.vaisseaux[i];
        unites.push(UniteCombat {
            camp: Camp::Assaillant,
            genre: "tank".into(),
            vaisseau: Some(i),
        });
        profils.push(combat::profil_vehicule(d, v));
        sante.push(1.0 - v.degats_pct.clamp(0.0, 100.0) / 100.0);
    }
    let base_tourelle = d.flottes.apport("tourelle_0").map_or(0.0, |a| a.puissance);
    for &g in &cible.tourelles {
        let puissance = d
            .flottes
            .apport(&format!("tourelle_{g}"))
            .map_or(base_tourelle * (1.0 + f64::from(g)), |a| a.puissance);
        unites.push(UniteCombat {
            camp: Camp::Defenseur,
            genre: "tour".into(),
            vaisseau: None,
        });
        profils.push(Profil {
            puissance: puissance * r.puissance_par_point,
            blindage: r.defense.blindage_tourelle,
        });
        sante.push(1.0);
    }
    let garde = &d.securite.garde;
    for _ in 0..crate::securite::en_poste(cible, instant) {
        unites.push(UniteCombat {
            camp: Camp::Defenseur,
            genre: "garde".into(),
            vaisseau: None,
        });
        profils.push(Profil {
            puissance: garde.puissance * r.puissance_par_point,
            blindage: garde.blindage,
        });
        sante.push(1.0);
    }
    // Les flottes du colon arrêtées à sa base la défendent (BIBLE §11.2 : flotte de couverture).
    let chez_lui = cible.position(d);
    let mut defenseurs = Vec::new();
    for (f, defense) in cible.flottes.iter().enumerate() {
        if !defense.est_a(d, chez_lui) {
            continue;
        }
        for i in combat::combattants(d, defense) {
            let v = &defense.vaisseaux[i];
            unites.push(UniteCombat {
                camp: Camp::Defenseur,
                genre: "tank".into(),
                vaisseau: None,
            });
            profils.push(combat::profil_vehicule(d, v));
            sante.push(1.0 - v.degats_pct.clamp(0.0, 100.0) / 100.0);
            defenseurs.push((f, i));
        }
    }
    let mut aides = Vec::new();
    for (base, f, renfort) in renforts {
        let vaisseaux = combat::combattants(d, renfort);
        for &i in &vaisseaux {
            let v = &renfort.vaisseaux[i];
            unites.push(UniteCombat {
                camp: Camp::Defenseur,
                genre: "tank".into(),
                vaisseau: None,
            });
            profils.push(combat::profil_vehicule(d, v));
            sante.push(1.0 - v.degats_pct.clamp(0.0, 100.0) / 100.0);
        }
        if !vaisseaux.is_empty() {
            aides.push(crate::couvertures::Renfort {
                base: base.clone(),
                flotte: *f,
                vaisseaux,
            });
        }
    }
    let avant = etat_base_pct(cible) / 100.0;
    unites.push(UniteCombat {
        camp: Camp::Defenseur,
        genre: "bat".into(),
        vaisseau: None,
    });
    profils.push(Profil {
        puissance: 0.0,
        blindage: r.raid.blindage_base,
    });
    sante.push(avant);
    let gardes = ["tour".to_string(), "garde".to_string()];
    let regle = Cible {
        genre: "bat",
        gardes: &gardes,
        gardes_max: 0,
    };
    let meteo = crate::dangers::meteo(d, cible.position(d), instant);
    let (sante, salves) = combat::echanger(
        d,
        &unites,
        &profils,
        sante,
        &regle,
        Hasard::nouveau(instant, 0x7a1d, numero),
        meteo.as_ref(),
    );
    let fin = sante.last().cloned().unwrap_or_default();
    let reste = fin.last().copied().unwrap_or(avant);
    // Le bouclier dôme allumé (D627) : la base ne perd qu'une part de ce qu'on lui fait.
    let part = if cible.bouclier {
        d.production.perimetre.bouclier_degats
    } else {
        1.0
    };
    let apres = (avant - (avant - reste).max(0.0) * part).clamp(0.0, 1.0);
    let flotte_detruite = !combat::debout(&unites, &fin, Camp::Assaillant);
    let mut pille = BTreeMap::new();
    if !flotte_detruite && apres * 100.0 <= r.raid.seuil_pillage_pct + 1e-9 {
        // La flotte pille selon son état et la place qui reste dans sa soute.
        let etats: Vec<f64> = unites
            .iter()
            .zip(&fin)
            .filter(|(u, _)| u.camp == Camp::Assaillant)
            .map(|(_, &h)| h)
            .collect();
        let etat_flotte = etats.iter().sum::<f64>() / etats.len().max(1) as f64;
        // Plus la base est à terre, plus on emporte : de part_au_seuil_pct juste au seuil à
        // part_a_zero_pct quand elle tombe, tiré entre les deux bornes.
        let x = ((r.raid.seuil_pillage_pct - apres * 100.0) / r.raid.seuil_pillage_pct.max(1e-9))
            .clamp(0.0, 1.0);
        let borne = |i: usize| {
            r.raid.part_au_seuil_pct[i]
                + (r.raid.part_a_zero_pct[i] - r.raid.part_au_seuil_pct[i]) * x
        };
        let tirage = Hasard::nouveau(instant, 0x91e, numero).suivant();
        let portee =
            (borne(0) + (borne(1) - borne(0)) * tirage) / 100.0 * (1.0 + butin_pct / 100.0);
        // Jamais plus que la place libre, même avec le butin du Raider (D690).
        let libre = (flotte.soute_max_kg(d) - flotte.soute_kg(d)).max(0.0);
        let place = (libre * etat_flotte * portee).min(libre);
        let total = minerai_stocke_kg(d, cible);
        let kg = place.min(plafond_kg.max(0.0)).min(total);
        if kg > 1e-6 && total > 0.0 {
            let part = kg / total;
            for (objet, &quantite) in &cible.entrepot {
                if pillable(d, objet) && quantite > 0.0 {
                    pille.insert(objet.clone(), quantite * part);
                }
            }
        }
    }
    Combat {
        instant,
        ruche: 0,
        niveau: 0,
        flotte: numero,
        unites,
        sante,
        salves,
        ruche_detruite: false,
        lieu: Some(chez_lui),
        flotte_detruite,
        defense: None,
        raid: Some(IssueRaid {
            attaquant: String::new(),
            cible: String::new(),
            planete: d.planete.clone(),
            base_avant_pct: avant * 100.0,
            base_apres_pct: apres * 100.0,
            pille,
            tombee: apres <= 1e-9,
            defenseurs,
            renforts: aides,
            prime_tx: 0,
        }),
        interception: None,
        meteo,
    }
}

/// Le kg d'un pillage.
pub fn kg_pille(d: &Donnees, pille: &BTreeMap<String, f64>) -> f64 {
    pille.iter().map(|(o, q)| q * d.poids_kg(o)).sum()
}

fn garder(etat: &mut EtatBase, combat: &Combat) {
    etat.combats.push(combat.clone());
    let trop = etat.combats.len().saturating_sub(5);
    etat.combats.drain(..trop);
}

/// La base attaquée subit le raid : son état, le minerai pillé, ses défenseurs blessés.
pub fn subir(d: &Donnees, etat: &mut EtatBase, combat: &Combat) {
    let Some(issue) = &combat.raid else {
        return;
    };
    etat.degats_pct = (100.0 - issue.base_apres_pct).clamp(0.0, 100.0);
    for (objet, quantite) in &issue.pille {
        let pris = quantite.min(etat.stock(objet));
        etat.ajouter(objet, -pris);
    }
    let fin = combat.sante.last().cloned().unwrap_or_default();
    let blesses = combat
        .unites
        .iter()
        .zip(&fin)
        .filter(|(u, _)| u.camp == Camp::Defenseur && u.genre == "tank")
        .map(|(_, &h)| h);
    for (&(f, i), h) in issue.defenseurs.iter().zip(blesses) {
        if let Some(v) = etat
            .flottes
            .get_mut(f)
            .and_then(|fl| fl.vaisseaux.get_mut(i))
        {
            v.degats_pct = ((1.0 - h) * 100.0).clamp(0.0, 100.0);
        }
    }
    let raconte = crate::journal::Evenement::RaidSubi {
        attaquant: issue.attaquant.clone(),
        base_pct: issue.base_apres_pct,
        pille_kg: kg_pille(d, &issue.pille),
    };
    crate::journal::noter(etat, combat.instant, raconte);
    garder(etat, combat);
}

/// La flotte de l'assaillant revient de son raid : blessée, chargée de son pillage, de retour en
/// escale ; à 0 %, sa soute perdue, elle est rapatriée à la base (D40).
pub fn mener(d: &Donnees, etat: &mut EtatBase, numero: usize, combat: &Combat) {
    let Some(issue) = &combat.raid else {
        return;
    };
    let base = etat.position(d);
    let Some(flotte) = etat.flottes.get_mut(numero) else {
        return;
    };
    let fin = combat.sante.last().cloned().unwrap_or_default();
    for (u, h) in combat.unites.iter().zip(&fin) {
        if let (Camp::Assaillant, Some(i)) = (u.camp, u.vaisseau) {
            if let Some(v) = flotte.vaisseaux.get_mut(i) {
                v.degats_pct = ((1.0 - h) * 100.0).clamp(0.0, 100.0);
            }
        }
    }
    if combat.flotte_detruite {
        flotte.tomber(d, base);
        flotte.saut = None;
    } else {
        for (objet, quantite) in &issue.pille {
            *flotte.soute.entry(objet.clone()).or_insert(0.0) += quantite;
        }
        if let Some(saut) = flotte.saut.as_mut() {
            saut.raid = None;
        }
    }
    etat.tx += issue.prime_tx;
    let raconte = crate::journal::Evenement::RaidMene {
        flotte: numero,
        cible: issue.cible.clone(),
        pille_kg: kg_pille(d, &issue.pille),
        flotte_detruite: combat.flotte_detruite,
        prime_tx: issue.prime_tx,
    };
    crate::journal::noter(etat, combat.instant, raconte);
    garder(etat, combat);
}

/// Arrivée, la flotte trouve la base hors d'atteinte (sécurisée, protégée, partie) : elle revient
/// en escale sans combattre.
pub fn annuler(etat: &mut EtatBase, numero: usize, instant: i64) {
    let Some(flotte) = etat.flottes.get_mut(numero) else {
        return;
    };
    let Some(raid) = flotte.saut.as_mut().and_then(|s| s.raid.take()) else {
        return;
    };
    let raconte = crate::journal::Evenement::RaidAnnule {
        flotte: numero,
        cible: raid.nom,
    };
    crate::journal::noter(etat, instant, raconte);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donnees::{donnees, donnees_de};
    use crate::flottes::{Flotte, Saut, Vaisseau};

    #[test]
    fn le_superviseur_donne_l_alerte() {
        let ici = donnees_de("aliare");
        let s = ici.carte.superviseurs[1];
        // Le plus proche de la Métropole de départ.
        assert_eq!(superviseur_qui_repere(ici, [s[0] + 1.0, s[1]]), Some(1));
        let mut cible = EtatBase::neuve(0);
        alerter_cible(ici, &mut cible, "Vera", "teide", 3, s, 900, 100);
        let dernier = cible.journal.last().expect("une alerte");
        assert_eq!(dernier.instant, 100);
        assert_eq!(
            dernier.quoi,
            crate::journal::Evenement::AlerteSuperviseur {
                superviseur: 1,
                pillard: "Vera".into(),
                planete: "teide".into(),
                vehicules: 3,
                arrivee: 900,
            }
        );
    }

    /// Une flotte de `n` véhicules armés, en escale à Cendrelune (Aliare).
    fn raiders(n: usize, tourelles: usize) -> Flotte {
        let d = donnees();
        let mut f = Flotte::vide([0.0, 0.0]);
        for _ in 0..n {
            let mut v = Vaisseau::d_usine(d, "buggy");
            v.equipements.push("veh_combat".into());
            v.contenus.insert(
                "veh_combat".into(),
                [("tourelle_0".to_string(), tourelles as f64)].into(),
            );
            f.vaisseaux.push(v);
        }
        f.saut = Some(Saut {
            ville: "cendrelune".into(),
            depart: 0,
            arrivee: 10,
            retour: false,
            alerte: false,
            risque_pct: 0.0,
            resolu: true,
            raid: None,
        });
        f
    }

    fn cible() -> EtatBase {
        let mut etat = EtatBase::arrivee_sur("aliare", 1_000);
        etat.tutoriel = TUTO_LIBRE;
        etat.degats_pct = 0.0;
        etat.ajouter("ferrite", 2_000.0);
        etat.ajouter("aliarium", 500.0);
        etat.ajouter("scories", 300.0);
        etat
    }

    #[test]
    fn on_pille_le_minerai_pas_les_dechets() {
        let d = donnees();
        assert!(pillable(d, "ferrite"));
        assert!(pillable(d, "minerai_brut"));
        assert!(!pillable(d, "scories"));
        assert!(!pillable(d, "lingot_fer"));
        assert!(!pillable(d, "charbon"));
    }

    #[test]
    fn un_raid_entame_la_base_et_pille_sous_le_seuil() {
        let ici = donnees_de("aliare");
        let mut base = cible();
        // Une base sans défense, déjà bien abîmée.
        base.degats_pct = 70.0;
        let flotte = raiders(3, 2);
        let combat = jouer(ici, &flotte, 0, &base, 1_000.0, 5_000, &[], 0.0);
        let issue = combat.raid.clone().unwrap();
        assert!(!combat.flotte_detruite);
        assert!(issue.base_apres_pct < issue.base_avant_pct);
        assert!(issue.base_apres_pct <= ici.flottes.combat.raid.seuil_pillage_pct);
        let kg = kg_pille(ici, &issue.pille);
        assert!(kg > 0.0 && kg <= 1_000.0 + 1e-6);
        assert!(!issue.pille.contains_key("scories"));
        // Le même raid se rejoue à l'identique.
        assert_eq!(
            jouer(ici, &flotte, 0, &base, 1_000.0, 5_000, &[], 0.0),
            combat
        );
        // La base le subit, l'assaillant l'emporte.
        let ferrite = base.stock("ferrite");
        subir(ici, &mut base, &combat);
        assert!(base.stock("ferrite") < ferrite);
        assert!((base.degats_pct - (100.0 - issue.base_apres_pct)).abs() < 1e-9);
        let mut assaillant = EtatBase::neuve(1_000);
        assaillant.flottes.push(flotte);
        mener(donnees(), &mut assaillant, 0, &combat);
        let soute: f64 = assaillant.flottes[0].soute.values().sum();
        assert!(soute > 0.0);
        assert!(assaillant.flottes[0].escale(5_000).is_some());
    }

    #[test]
    fn on_emporte_plus_quand_la_base_tombe() {
        let ici = donnees_de("aliare");
        let r = &ici.flottes.combat.raid;
        let flotte = raiders(1, 1);
        let porte = flotte.soute_max_kg(ici);
        let kg_apres = |degats: f64| {
            let mut base = cible();
            base.degats_pct = degats;
            base.ajouter("ferrite", 1_000_000.0);
            let issue = jouer(ici, &flotte, 0, &base, 1e12, 5_000, &[], 0.0)
                .raid
                .unwrap();
            (issue.base_apres_pct, kg_pille(ici, &issue.pille))
        };
        // Juste sous le seuil : une petite part de ce que la flotte peut porter.
        let (apres, peu) = kg_apres(100.0 - r.seuil_pillage_pct + 0.5);
        assert!(apres > 15.0, "la base reste près du seuil : {apres}");
        assert!(peu > 0.0 && peu <= porte * 0.4, "{peu} sur {porte}");
        // La base tombe à 0 % : presque tout ce qu'elle peut porter.
        let (apres, beaucoup) = kg_apres(99.5);
        assert!(apres <= 1e-9);
        assert!(
            beaucoup >= porte * r.part_a_zero_pct[0] / 100.0 - 1e-6,
            "{beaucoup} sur {porte}"
        );
        assert!(beaucoup > peu * 2.0);
    }

    #[test]
    fn le_raider_emporte_plus_de_butin() {
        let ici = donnees_de("aliare");
        let r = &ici.flottes.combat.raid;
        let flotte = raiders(1, 1);
        let mut base = cible();
        base.degats_pct = 100.0 - r.seuil_pillage_pct + 0.5;
        base.ajouter("ferrite", 1_000_000.0);
        let kg = |base: &EtatBase, butin: f64| {
            let issue = jouer(ici, &flotte, 0, base, 1e12, 5_000, &[], butin)
                .raid
                .unwrap();
            kg_pille(ici, &issue.pille)
        };
        let (simple, raider) = (kg(&base, 0.0), kg(&base, 15.0));
        assert!(simple > 0.0);
        assert!((raider / simple - 1.15).abs() < 1e-6, "{simple} → {raider}");
        // Jamais plus que la soute.
        base.degats_pct = 99.5;
        assert!(kg(&base, 1_000.0) <= flotte.soute_max_kg(ici) + 1e-6);
    }

    #[test]
    fn une_base_intacte_ne_se_pille_pas_d_un_coup() {
        let ici = donnees_de("aliare");
        let base = cible();
        let combat = jouer(ici, &raiders(1, 1), 0, &base, 10_000.0, 5_000, &[], 0.0);
        let issue = combat.raid.unwrap();
        assert!(issue.base_apres_pct > ici.flottes.combat.raid.seuil_pillage_pct);
        assert!(issue.pille.is_empty());
    }

    #[test]
    fn les_tourelles_et_les_flottes_a_la_base_defendent() {
        let ici = donnees_de("aliare");
        let mut base = cible();
        let nue = jouer(ici, &raiders(2, 1), 0, &base, 0.0, 7_000, &[], 0.0)
            .raid
            .unwrap();
        base.tourelles = vec![2, 2, 2, 2];
        let point = base.position(ici);
        let mut garde = raiders(2, 2);
        garde.saut = None;
        garde.position = point;
        base.flottes.push(garde);
        let combat = jouer(ici, &raiders(2, 1), 0, &base, 0.0, 7_000, &[], 0.0);
        let defendue = combat.raid.clone().unwrap();
        assert_eq!(defendue.defenseurs.len(), 2);
        assert!(defendue.base_apres_pct > nue.base_apres_pct);
        subir(ici, &mut base, &combat);
        assert!(base.flottes[0].vaisseaux.iter().any(|v| v.degats_pct > 0.0));
    }

    #[test]
    fn partir_d_une_escale_seulement() {
        let d = donnees();
        let ici = donnees_de("aliare");
        let mut etat = EtatBase::neuve(1_000);
        etat.tutoriel = TUTO_LIBRE;
        etat.flottes.push(raiders(1, 1));
        let point = [1_000.0, 1_000.0];
        let arrivee = partir(d, ici, &mut etat, 0, "b1", "Cible", point, 100).unwrap();
        assert!(arrivee > 100);
        assert!(etat.flottes[0].escale(100).is_none());
        // Déjà en route : on ne repart pas.
        assert_eq!(
            partir(d, ici, &mut etat, 0, "b1", "Cible", point, 100),
            Err(Refus::PasSurPlace)
        );
        annuler(&mut etat, 0, arrivee);
        assert!(etat.flottes[0].escale(arrivee).is_some());
        // Le demi-tour (D693) : le retour prend le temps déjà roulé ; une seule fois, et pas à l'arrivée.
        let arrivee = partir(d, ici, &mut etat, 0, "b1", "Cible", point, 200).unwrap();
        assert_eq!(
            demi_tour(&mut etat, 0, arrivee),
            Err(Refus::DemandeInvalide)
        );
        assert_eq!(demi_tour(&mut etat, 0, 230), Ok(260));
        assert_eq!(demi_tour(&mut etat, 0, 240), Err(Refus::DemandeInvalide));
        assert!(etat.journal.iter().any(|m| matches!(
            m.quoi,
            crate::journal::Evenement::DemiTour { retour: 260, .. }
        )));
        assert!(etat.flottes[0].escale(250).is_none());
        rentrer(&mut etat, 0);
        assert!(etat.flottes[0].escale(260).is_some());
        // Celean n'est pas la planète de l'escale.
        assert_eq!(
            partir(
                d,
                donnees_de("celean"),
                &mut etat,
                0,
                "b1",
                "Cible",
                point,
                100
            ),
            Err(Refus::PasSurPlace)
        );
    }

    #[test]
    fn equilibre_des_raids() {
        let ici = donnees_de("aliare");
        for (n, t, tours) in [
            (1, 1, 0),
            (2, 2, 0),
            (3, 2, 0),
            (2, 2, 2),
            (3, 2, 4),
            (5, 2, 4),
        ] {
            let mut base = cible();
            base.tourelles = vec![1; tours];
            let mut moy = 0.0;
            let mut detruites = 0;
            for k in 0..20 {
                let c = jouer(
                    ici,
                    &raiders(n, t),
                    0,
                    &base,
                    0.0,
                    1_000 + k * 7919,
                    &[],
                    0.0,
                );
                let i = c.raid.unwrap();
                moy += i.base_avant_pct - i.base_apres_pct;
                detruites += usize::from(c.flotte_detruite);
            }
            println!("{n} x {t} contre {tours} tourelles : base -{:.1} %, flottes perdues {detruites}/20", moy / 20.0);
        }
    }

    #[test]
    fn la_prime_baisse_jusqu_a_rien() {
        let r = &donnees().flottes.combat.raid;
        let p = prime(r, 2_000.0);
        assert!((p - (r.prime_tx + 2.0 * r.prime_par_tonne_tx)).abs() < 1e-9);
        assert_eq!(prime_restante(r, p, 0, 0), p);
        assert!(prime_restante(r, p, 0, r.prime_duree_s / 2) < p);
        assert_eq!(prime_restante(r, p, 0, r.prime_duree_s), 0.0);
    }
}
