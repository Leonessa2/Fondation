//! Les points d'intérêt (D611) : épaves, conteneurs perdus, cristaux, repérés en route par la
//! cartographie de Charly. N'importe quelle flotte arrêtée dessus peut les récupérer : leur contenu
//! va dans sa soute. Ils disparaissent au bout de quelques jours.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::{Donnees, Point};
use crate::etat::EtatBase;
use crate::flottes::{tirage, Trajet};
use crate::trajets;

/// PROVISOIRE (Q-K46) : tous les chiffres.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesInteret {
    /// Tous les `pas_u` de chemin cartographié, une chance sur `chance_pct` d'en repérer un.
    pub pas_u: f64,
    pub chance_pct: f64,
    /// À cette distance du chemin, au plus.
    pub ecart_u: f64,
    /// Combien de temps il reste là, compté de la fin du trajet où on le repère.
    #[ts(type = "number")]
    pub duree_s: i64,
    /// Au-delà, on n'en repère plus.
    pub max: usize,
}

/// Une sorte de point d'intérêt, et ce qu'on y récupère.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct SorteInteret {
    pub id: String,
    pub contenu: BTreeMap<String, f64>,
}

/// Un point d'intérêt sur la carte.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PointInteret {
    pub numero: u32,
    pub sorte: String,
    pub point: Point,
    /// L'équipier qui l'a repéré.
    pub equipier: String,
    #[ts(type = "number")]
    pub expire: i64,
}

/// Les points de contrôle franchis entre `avant` et `apres` unités de chemin (flotte `flotte`) : à chacun, un tirage
/// (toujours le même pour un même trajet) décide si l'équipier repère quelque chose.
pub fn reperer(
    d: &Donnees,
    etat: &mut EtatBase,
    trajet: &Trajet,
    (avant, apres): (f64, f64),
    flotte: usize,
    equipier: &str,
    t: i64,
) {
    let r = &d.flottes.interet;
    if d.flottes.sortes_interet.is_empty() || r.pas_u <= 0.0 {
        return;
    }
    let premier = (avant / r.pas_u).floor() as usize + 1;
    let dernier = (apres / r.pas_u).floor() as usize;
    for k in premier..=dernier {
        if etat.points_interet.len() >= r.max {
            return;
        }
        let graine = format!("{equipier}:interet");
        if tirage(trajet.depart, &graine, 3 * k) >= r.chance_pct {
            continue;
        }
        let le_long = k as f64 * r.pas_u;
        let ici = trajets::point_a(&trajet.points, le_long);
        let plus_loin = trajets::point_a(&trajet.points, le_long + 1.0);
        let (dx, dy) = (plus_loin[0] - ici[0], plus_loin[1] - ici[1]);
        let norme = (dx * dx + dy * dy).sqrt().max(1e-9);
        let cote = if tirage(trajet.depart, &graine, 3 * k + 1) < 50.0 {
            1.0
        } else {
            -1.0
        };
        let ecart = r.ecart_u * (0.4 + tirage(trajet.depart, &graine, 3 * k + 2) / 166.0) * cote;
        let a_cote = trajets::ramener([ici[0] - dy / norme * ecart, ici[1] + dx / norme * ecart]);
        let point = if trajets::praticable(a_cote) {
            a_cote
        } else {
            ici
        };
        let sortes = &d.flottes.sortes_interet;
        let rang = (tirage(trajet.depart, &format!("{equipier}:sorte"), k) / 100.0
            * sortes.len() as f64) as usize;
        let rang = rang.min(sortes.len() - 1);
        let sorte = sortes[rang].id.clone();
        etat.points_interet_vus += 1;
        etat.points_interet.push(PointInteret {
            numero: etat.points_interet_vus,
            sorte: sorte.clone(),
            point,
            equipier: equipier.to_string(),
            expire: trajet.arrivee + r.duree_s,
        });
        let repere = crate::journal::Evenement::PointInteret {
            sorte,
            equipier: equipier.to_string(),
            flotte,
            point,
        };
        crate::journal::noter(etat, t, repere);
    }
}

/// Les points d'intérêt dont le temps est passé disparaissent.
pub fn expirer(etat: &mut EtatBase, maintenant: i64) {
    etat.points_interet.retain(|p| p.expire > maintenant);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{jouer, Action, Refus};
    use crate::donnees::donnees;
    use crate::equipage::Equipier;
    use crate::etat::TUTO_LIBRE;
    use crate::flottes::{Flotte, Vaisseau};

    const T0: i64 = 1_000_000;

    fn avec_charly() -> EtatBase {
        let d = donnees();
        let mut etat = EtatBase::neuve(T0);
        etat.tutoriel = TUTO_LIBRE;
        let mut flotte = Flotte::vide(etat.position(d));
        let mut v = Vaisseau::d_usine(d, "buggy");
        v.contenus
            .get_mut("veh_poste")
            .unwrap()
            .insert("charly".into(), 1.0);
        flotte.vaisseaux.push(v);
        etat.flottes.push(flotte);
        etat.equipage.insert(
            "charly".into(),
            Equipier {
                forme: 100.0,
                le: T0,
                actif: true,
            },
        );
        etat
    }

    /// Un long trajet : assez de points de contrôle pour en repérer.
    fn long_trajet(etat: &mut EtatBase) -> i64 {
        let d = donnees();
        let base = etat.position(d);
        let loin = d
            .carte
            .gisements
            .iter()
            .map(|g| g.point)
            .max_by(|a, b| trajets::distance(base, *a).total_cmp(&trajets::distance(base, *b)))
            .unwrap();
        let action = Action::Deplacer {
            flotte: 0,
            x: loin[0],
            y: loin[1],
        };
        jouer(etat, &action, T0).unwrap();
        etat.flottes[0].trajet.as_ref().unwrap().arrivee
    }

    #[test]
    fn charly_repere_des_points_d_interet_toujours_les_memes() {
        let d = donnees();
        let mut une_fois = avec_charly();
        let arrivee = long_trajet(&mut une_fois);
        crate::temps::avancer_avec(d, &mut une_fois, arrivee + 1);
        assert!(!une_fois.points_interet.is_empty());
        assert!(une_fois.points_interet.len() <= d.flottes.interet.max);
        // Réglé en plusieurs fois, le même trajet donne les mêmes points.
        let mut par_morceaux = avec_charly();
        long_trajet(&mut par_morceaux);
        for t in (T0..arrivee).step_by(97) {
            crate::temps::avancer_avec(d, &mut par_morceaux, t);
        }
        crate::temps::avancer_avec(d, &mut par_morceaux, arrivee + 1);
        assert_eq!(une_fois.points_interet, par_morceaux.points_interet);
        let notes = une_fois
            .journal
            .iter()
            .filter(|m| matches!(m.quoi, crate::journal::Evenement::PointInteret { .. }))
            .count();
        assert_eq!(notes, une_fois.points_interet.len());
        // Ils disparaissent avec le temps.
        crate::temps::avancer_avec(d, &mut une_fois, arrivee + d.flottes.interet.duree_s + 1);
        assert!(une_fois.points_interet.is_empty());
    }

    #[test]
    fn sans_cartographie_rien_n_est_repere() {
        let d = donnees();
        let mut etat = avec_charly();
        etat.equipage.get_mut("charly").unwrap().actif = false;
        let arrivee = long_trajet(&mut etat);
        crate::temps::avancer_avec(d, &mut etat, arrivee + 1);
        assert!(etat.points_interet.is_empty());
    }

    #[test]
    fn une_flotte_sur_place_recupere_le_contenu() {
        let d = donnees();
        let mut etat = avec_charly();
        let base = etat.position(d);
        let point = [base[0] + 200.0, base[1]];
        etat.points_interet.push(PointInteret {
            numero: 1,
            sorte: "epave".into(),
            point,
            equipier: "charly".into(),
            expire: T0 + 1000,
        });
        let recuperer = Action::RecupererInteret {
            flotte: 0,
            numero: 1,
        };
        assert_eq!(jouer(&mut etat, &recuperer, T0), Err(Refus::PasSurPlace));
        etat.flottes[0].position = point;
        jouer(&mut etat, &recuperer, T0).unwrap();
        assert!(etat.points_interet.is_empty());
        let sorte = d.flottes.sortes_interet.iter().find(|s| s.id == "epave");
        for (objet, quantite) in &sorte.unwrap().contenu {
            assert_eq!(etat.flottes[0].soute.get(objet), Some(quantite));
        }
        assert_eq!(
            jouer(&mut etat, &recuperer, T0),
            Err(Refus::DemandeInvalide)
        );
    }
}
