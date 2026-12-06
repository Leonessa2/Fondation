//! L'équipage (BIBLE §7, D54, D609) : Graham et Charly, au poste de navigation d'un véhicule.
//!
//! Chaque équipier a une compétence qu'on allume ou coupe. Allumée, elle agit pendant les trajets
//! de sa flotte et la fatigue ; à 0 % elle s'éteint jusqu'au repos à la base. La forme n'est
//! écrite qu'aux changements de situation (départ, arrivée, action du joueur) : entre deux, elle se
//! déduit de l'heure, comme la position d'une flotte.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::donnees::Donnees;
use crate::etat::{EtatBase, TUTO_LIBRE};
use crate::flottes::Trajet;
use crate::trajets;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum Competence {
    /// Toute la flotte roule plus vite.
    Navigation,
    /// Les gisements proches du chemin sont prospectés au passage (D555).
    Cartographie,
}

/// Un équipier possible (`donnees/flottes.toml`).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct FicheEquipier {
    pub id: String,
    pub competence: Competence,
}

/// PROVISOIRE (Q-K45) : tous les chiffres.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ReglesEquipage {
    pub vitesse_pct: f64,
    pub fatigue_navigation_pct_h: f64,
    pub fatigue_cartographie_pct_h: f64,
    pub repos_pct_h: f64,
    pub rayon_cartographie_u: f64,
    /// Ceux qui rejoignent le joueur à la fin de la prise en main.
    pub arrivee: Vec<String>,
}

impl ReglesEquipage {
    /// Points de forme perdus par seconde de route, compétence allumée.
    pub fn fatigue_s(&self, competence: Competence) -> f64 {
        let h = match competence {
            Competence::Navigation => self.fatigue_navigation_pct_h,
            Competence::Cartographie => self.fatigue_cartographie_pct_h,
        };
        h / 3600.0
    }
}

/// Un équipier du joueur : sa forme (0 à 100) à l'instant `le`, et sa compétence allumée ou non.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Equipier {
    pub forme: f64,
    #[ts(type = "number")]
    pub le: i64,
    pub actif: bool,
}

/// Un équipier qui travaille pendant un trajet : sa forme au départ, et l'heure où il s'épuise
/// (ou l'arrivée, s'il tient jusque-là).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Effort {
    pub equipier: String,
    pub competence: Competence,
    pub forme: f64,
    #[ts(type = "number")]
    pub fin: i64,
    /// Le chemin déjà cartographié, en unités (D611).
    #[serde(default)]
    pub fait_u: f64,
    /// Ce qu'il a trouvé pendant ce trajet : chaque trouvaille use sa forme (D631).
    #[serde(default)]
    pub trouvailles: u32,
}

/// Où se trouve un équipier : dans une flotte (au poste d'un véhicule, ou en soute), sinon à la base.
pub fn flotte_de(etat: &EtatBase, id: &str) -> Option<(usize, bool)> {
    let present = |q: Option<&f64>| q.is_some_and(|q| *q > 0.5);
    etat.flottes.iter().enumerate().find_map(|(rang, f)| {
        let au_poste = f.vaisseaux.iter().any(|v| {
            v.equipements
                .iter()
                .any(|e| present(v.contenus.get(e).and_then(|c| c.get(id))))
        });
        if au_poste {
            Some((rang, true))
        } else if present(f.soute.get(id)) {
            Some((rang, false))
        } else {
            None
        }
    })
}

enum Situation {
    /// Il travaille pendant le trajet de sa flotte, parti à cette heure.
    Route(Effort, i64),
    /// À la base : il se repose.
    Repos,
    /// Ailleurs (flotte arrêtée loin de la base, en saut, ou sur la route sans travailler).
    Ailleurs,
}

fn situation(d: &Donnees, etat: &EtatBase, id: &str) -> Situation {
    let Some((rang, _)) = flotte_de(etat, id) else {
        return Situation::Repos;
    };
    let flotte = &etat.flottes[rang];
    if let Some(trajet) = &flotte.trajet {
        return match trajet.equipe.iter().find(|e| e.equipier == id) {
            Some(effort) => Situation::Route(effort.clone(), trajet.depart),
            None => Situation::Ailleurs,
        };
    }
    if flotte.saut.is_none() && flotte.est_a(d, etat.position(d)) {
        Situation::Repos
    } else {
        Situation::Ailleurs
    }
}

/// Ce qu'on sait d'un équipier ; celui qu'on n'a pas encore (ou plus) est en pleine forme.
pub fn equipier(etat: &EtatBase, id: &str) -> Equipier {
    etat.equipage.get(id).cloned().unwrap_or(Equipier {
        forme: 100.0,
        le: etat.calcule_le,
        actif: true,
    })
}

/// La forme d'un équipier à l'instant `t` (au moins sa dernière mise à jour).
pub fn forme_a(d: &Donnees, etat: &EtatBase, id: &str, t: i64) -> f64 {
    let r = &d.flottes.equipage;
    let e = equipier(etat, id);
    match situation(d, etat, id) {
        Situation::Route(effort, depart) => {
            let duree = (t.min(effort.fin) - depart).max(0) as f64;
            let trouvailles = d.flottes.interet.fatigue_pct * f64::from(effort.trouvailles);
            (effort.forme - r.fatigue_s(effort.competence) * duree - trouvailles).max(0.0)
        }
        Situation::Repos => {
            (e.forme + r.repos_pct_h / 3600.0 * (t - e.le).max(0) as f64).min(100.0)
        }
        Situation::Ailleurs => e.forme,
    }
}

/// Écrit la forme d'un équipier à l'instant `t` ; la cartographie prospecte ce qu'elle a longé.
pub fn regler(d: &Donnees, etat: &mut EtatBase, id: &str, t: i64) {
    if !etat.equipage.contains_key(id) {
        return;
    }
    if let Situation::Route(effort, _) = situation(d, etat, id) {
        if effort.competence == Competence::Cartographie {
            let rang = flotte_de(etat, id).map(|(r, _)| r);
            let trajet = rang.and_then(|r| etat.flottes[r].trajet.clone());
            let dispo = forme_a(d, etat, id, t);
            if let (Some(rang), Some(trajet)) = (rang, trajet) {
                let jusqu_a = trajet.parcouru(t.min(effort.fin) as f64);
                // Épuisée, Charly ne prospecte plus (D631).
                if dispo > 0.0 {
                    cartographier(d, etat, &trajet, jusqu_a, id, t);
                }
                // Les points d'intérêt (D611) : seulement sur le chemin pas encore cartographié.
                if jusqu_a > effort.fait_u {
                    let n = crate::interet::reperer(
                        d,
                        etat,
                        &trajet,
                        (effort.fait_u, jusqu_a),
                        rang,
                        id,
                        dispo,
                        t,
                    );
                    let suivi = etat.flottes[rang].trajet.as_mut();
                    if let Some(e) =
                        suivi.and_then(|t| t.equipe.iter_mut().find(|e| e.equipier == id))
                    {
                        e.fait_u = jusqu_a;
                        e.trouvailles += n;
                    }
                }
            }
        }
    }
    let forme = forme_a(d, etat, id, t);
    if let Some(e) = etat.equipage.get_mut(id) {
        if t >= e.le {
            e.forme = forme;
            e.le = t;
        }
    }
}

/// Règle tout l'équipage à l'instant `t`.
pub fn regler_tous(d: &Donnees, etat: &mut EtatBase, t: i64) {
    let ids: Vec<String> = etat.equipage.keys().cloned().collect();
    for id in ids {
        regler(d, etat, &id, t);
    }
}

/// Règle les équipiers d'une flotte (avant qu'elle change de situation).
pub fn regler_flotte(d: &Donnees, etat: &mut EtatBase, flotte: usize, t: i64) {
    let ids: Vec<String> = etat
        .equipage
        .keys()
        .filter(|id| flotte_de(etat, id).is_some_and(|(r, _)| r == flotte))
        .cloned()
        .collect();
    for id in ids {
        regler(d, etat, &id, t);
    }
}

/// Les gisements à portée du chemin, sur ses `jusqu_a` premières unités, sont prospectés.
fn cartographier(
    d: &Donnees,
    etat: &mut EtatBase,
    trajet: &Trajet,
    jusqu_a: f64,
    equipier: &str,
    t: i64,
) {
    let rayon = d.flottes.equipage.rayon_cartographie_u;
    let pas = (rayon / 3.0).max(1.0);
    let mut parcours: f64 = 0.0;
    loop {
        let ici = trajets::point_a(&trajet.points, parcours.min(jusqu_a));
        for g in &d.carte.gisements {
            if trajets::distance(ici, g.point) <= rayon
                && !etat.foreuse.gisements.contains(&g.roche)
            {
                etat.foreuse.gisements.push(g.roche.clone());
                let repere = crate::journal::Evenement::Gisement {
                    roche: g.roche.clone(),
                    equipier: equipier.to_string(),
                };
                crate::journal::noter(etat, t, repere);
            }
        }
        if parcours >= jusqu_a {
            break;
        }
        parcours += pas;
    }
}

/// Ceux qui travailleront pendant le trajet que la flotte commence à l'instant `t` : au poste,
/// compétence allumée, pas épuisés. Aucun pendant la prise en main.
pub fn equipe_au_depart(d: &Donnees, etat: &EtatBase, flotte: usize, t: i64) -> Vec<Effort> {
    if etat.tutoriel < TUTO_LIBRE {
        return Vec::new();
    }
    d.flottes
        .equipiers
        .iter()
        .filter(|f| etat.equipage.get(&f.id).is_some_and(|e| e.actif))
        .filter(|f| flotte_de(etat, &f.id) == Some((flotte, true)))
        .filter_map(|f| {
            let forme = forme_a(d, etat, &f.id, t);
            (forme > 0.0).then(|| Effort {
                equipier: f.id.clone(),
                competence: f.competence,
                forme,
                fin: t,
                fait_u: 0.0,
                trouvailles: 0,
            })
        })
        .collect()
}

/// Graham et Charly rejoignent le joueur à la fin de la prise en main : ils attendent dans
/// l'Entrepôt qu'on les place au poste d'un véhicule. PROVISOIRE (Q-K45) : en attendant les chapitres.
pub fn accueillir(d: &Donnees, etat: &mut EtatBase, t: i64) {
    if etat.tutoriel < TUTO_LIBRE || !etat.equipage.is_empty() {
        return;
    }
    crate::journal::noter(etat, t, crate::journal::Evenement::Equipage);
    for id in &d.flottes.equipage.arrivee {
        etat.ajouter(id, 1.0);
        etat.equipage.insert(
            id.clone(),
            Equipier {
                forme: 100.0,
                le: t,
                actif: true,
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{jouer, Action};
    use crate::donnees::donnees;
    use crate::flottes::{Flotte, Vaisseau};

    const T0: i64 = 1_000_000;
    /// Près du gisement de chalcopyrite, sans être dessus.
    const PRES_CHALCOPYRITE: [f64; 2] = [2365.0, 2655.0];

    /// Une base après la prise en main, un Buggy à la base avec cet équipier au poste.
    fn avec(id: &str, actif: bool) -> EtatBase {
        let d = donnees();
        let mut etat = EtatBase::neuve(T0);
        etat.tutoriel = TUTO_LIBRE;
        let mut flotte = Flotte::vide(etat.position(d));
        let mut v = Vaisseau::d_usine(d, "buggy");
        v.contenus
            .get_mut("veh_poste")
            .unwrap()
            .insert(id.into(), 1.0);
        flotte.vaisseaux.push(v);
        etat.flottes.push(flotte);
        etat.equipage.insert(
            id.into(),
            Equipier {
                forme: 100.0,
                le: T0,
                actif,
            },
        );
        etat
    }

    fn aller(etat: &mut EtatBase, but: [f64; 2], t: i64) -> i64 {
        let action = Action::Deplacer {
            flotte: 0,
            x: but[0],
            y: but[1],
        };
        jouer(etat, &action, t).unwrap();
        etat.flottes[0].trajet.as_ref().unwrap().arrivee
    }

    #[test]
    fn graham_fait_rouler_plus_vite_et_se_fatigue() {
        let d = donnees();
        let mut avec_graham = avec("graham", true);
        let mut sans = avec("graham", false);
        let vite = aller(&mut avec_graham, PRES_CHALCOPYRITE, T0) - T0;
        let lent = aller(&mut sans, PRES_CHALCOPYRITE, T0) - T0;
        let rapport = lent as f64 / vite as f64;
        assert!((rapport - 1.107).abs() < 0.01, "{vite} s contre {lent} s");
        // Arrivé : il a perdu ses points par heure de route (60, D633) ; coupé, il n'a rien perdu.
        let t = T0 + lent + 10;
        crate::temps::avancer_avec(d, &mut avec_graham, t);
        crate::temps::avancer_avec(d, &mut sans, t);
        let perdu = d.flottes.equipage.fatigue_navigation_pct_h * vite as f64 / 3600.0;
        let forme = avec_graham.equipage["graham"].forme;
        assert!((forme - (100.0 - perdu)).abs() < 0.01, "{forme}");
        assert_eq!(sans.equipage["graham"].forme, 100.0);
        // Loin de la base, il ne se repose pas ; de retour, il reprend 25 points par heure.
        crate::temps::avancer_avec(d, &mut avec_graham, t + 7200);
        assert_eq!(avec_graham.equipage["graham"].forme, forme);
        let base = avec_graham.position(d);
        let retour = aller(&mut avec_graham, base, t + 7200);
        crate::temps::avancer_avec(d, &mut avec_graham, retour + 3600);
        assert!((avec_graham.equipage["graham"].forme - 100.0).abs() < 1e-9);
    }

    #[test]
    fn graham_epuise_en_route_ralentit() {
        let d = donnees();
        let mut etat = avec("graham", true);
        let mut sans = avec("graham", false);
        // 1 point de forme : 1 minute de pilotage (60 points par heure, D633), moins que le trajet.
        etat.equipage.get_mut("graham").unwrap().forme = 1.0;
        let arrivee = aller(&mut etat, PRES_CHALCOPYRITE, T0);
        let lent = aller(&mut sans, PRES_CHALCOPYRITE, T0);
        let trajet = etat.flottes[0].trajet.clone().unwrap();
        let [heure, distance] = trajet.elan.expect("il s'épuise en route");
        assert_eq!(heure, (T0 + 60) as f64);
        assert!(arrivee < lent);
        // La position suit : plus vite d'abord, puis la vitesse normale.
        assert!((trajet.parcouru(heure) - distance).abs() < 1e-6);
        let total = trajets::longueur(&trajet.points);
        assert!((trajet.parcouru(arrivee as f64) - total).abs() < 1e-6);
        crate::temps::avancer_avec(d, &mut etat, arrivee + 1);
        assert_eq!(etat.equipage["graham"].forme, 0.0);
        // Épuisé : il ne pilote plus au départ suivant.
        assert!(equipe_au_depart(d, &etat, 0, arrivee + 1).is_empty());
    }

    #[test]
    fn charly_prospecte_les_gisements_qu_elle_longe() {
        let d = donnees();
        for actif in [true, false] {
            let mut etat = avec("charly", actif);
            let arrivee = aller(&mut etat, PRES_CHALCOPYRITE, T0);
            assert!(!etat.foreuse.gisements.contains(&"chalcopyrite".to_string()));
            crate::temps::avancer_avec(d, &mut etat, arrivee + 1);
            assert_eq!(
                etat.foreuse.gisements.contains(&"chalcopyrite".to_string()),
                actif
            );
        }
    }

    #[test]
    fn couper_graham_en_route_ralentit_la_flotte() {
        let mut etat = avec("graham", true);
        let arrivee = aller(&mut etat, PRES_CHALCOPYRITE, T0);
        let milieu = T0 + (arrivee - T0) / 2;
        let couper = Action::Equipage {
            equipier: "graham".into(),
            actif: false,
        };
        jouer(&mut etat, &couper, milieu).unwrap();
        let trajet = etat.flottes[0].trajet.as_ref().unwrap();
        assert!(trajet.arrivee > arrivee);
        assert!(trajet.equipe.is_empty());
    }

    #[test]
    fn l_equipage_arrive_apres_la_prise_en_main() {
        let d = donnees();
        let mut etat = EtatBase::neuve(T0);
        etat.tutoriel = 0;
        crate::temps::avancer_avec(d, &mut etat, T0 + 10);
        assert!(etat.equipage.is_empty());
        etat.tutoriel = TUTO_LIBRE;
        crate::temps::avancer_avec(d, &mut etat, T0 + 20);
        assert_eq!(etat.stock("graham"), 1.0);
        assert_eq!(etat.stock("charly"), 1.0);
        assert!(etat.equipage["charly"].actif);
    }
}
